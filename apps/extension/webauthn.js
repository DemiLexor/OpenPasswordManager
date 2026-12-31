// Runs in the PAGE's world (MAIN) at document_start in the top frame only.
// Wraps navigator.credentials.create/get so passkeys can be created in and used from
// OpenPassword. It holds no secrets and no extension API: it only forwards the
// request to the extension's isolated script (passkeys.js) with window.postMessage
// and turns the answer into a PublicKeyCredential. Every decision (which site, which
// passkey, the user's click) is taken outside the page. When OpenPassword has nothing
// to offer, or the user picks "another method", the browser's own WebAuthn runs.

(() => {
  if (window.top !== window || !navigator.credentials || window.__openpasswordWebauthn) return;
  Object.defineProperty(window, '__openpasswordWebauthn', { value: true });

  const CH = 'openpassword-webauthn';
  const nativeGet = navigator.credentials.get.bind(navigator.credentials);
  const nativeCreate = navigator.credentials.create.bind(navigator.credentials);

  const bytes = (v) => v instanceof ArrayBuffer ? new Uint8Array(v) : ArrayBuffer.isView(v) ? new Uint8Array(v.buffer, v.byteOffset, v.byteLength) : null;
  const b64u = (v) => {
    const b = bytes(v);
    if (!b) return '';
    let s = '';
    for (let i = 0; i < b.length; i++) s += String.fromCharCode(b[i]);
    return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  };
  const unb64u = (s) => {
    const t = atob(String(s).replace(/-/g, '+').replace(/_/g, '/'));
    const out = new Uint8Array(t.length);
    for (let i = 0; i < t.length; i++) out[i] = t.charCodeAt(i);
    return out.buffer;
  };

  let seq = 0;
  const waiting = new Map();
  window.addEventListener('message', (e) => {
    if (e.source !== window || !e.data || e.data.ch !== CH || e.data.dir !== 'to-page') return;
    const w = waiting.get(e.data.id);
    if (w) { waiting.delete(e.data.id); w(e.data); }
  });

  function ask(kind, payload, signal) {
    return new Promise((resolve) => {
      const id = `${Date.now()}-${++seq}-${Math.random().toString(36).slice(2)}`;
      waiting.set(id, resolve);
      window.postMessage({ ch: CH, dir: 'to-ext', id, kind, payload }, window.location.origin);
      signal?.addEventListener('abort', () => {
        window.postMessage({ ch: CH, dir: 'to-ext', id, kind: 'abort' }, window.location.origin);
        const w = waiting.get(id);
        if (w) { waiting.delete(id); w({ result: 'aborted' }); }
      }, { once: true });
    });
  }

  const err = (name, msg) => new DOMException(msg || name, name);

  function credential(r, kind, extensions) {
    const rawId = unb64u(r.credentialId);
    const clientDataJSON = unb64u(r.clientDataJson);
    const authData = unb64u(r.authenticatorData);
    let response;
    if (kind === 'get') {
      response = {
        clientDataJSON, authenticatorData: authData, signature: unb64u(r.signature),
        userHandle: r.userHandle ? unb64u(r.userHandle) : null, attestationObject: null,
      };
      Object.setPrototypeOf(response, AuthenticatorAssertionResponse.prototype);
    } else {
      const publicKey = unb64u(r.publicKey);
      response = {
        clientDataJSON, attestationObject: unb64u(r.attestationObject),
        getTransports: () => ['internal', 'hybrid'],
        getAuthenticatorData: () => authData,
        getPublicKey: () => publicKey,
        getPublicKeyAlgorithm: () => r.publicKeyAlgorithm,
      };
      Object.setPrototypeOf(response, AuthenticatorAttestationResponse.prototype);
    }
    const ext = {};
    if (extensions?.credProps) ext.credProps = { rk: true };
    const cred = {
      id: r.credentialId, rawId, type: 'public-key', response, authenticatorAttachment: 'platform',
      getClientExtensionResults: () => ext,
      toJSON: () => ({
        id: r.credentialId, rawId: r.credentialId, type: 'public-key', authenticatorAttachment: 'platform', clientExtensionResults: ext,
        response: kind === 'get'
          ? { clientDataJSON: r.clientDataJson, authenticatorData: r.authenticatorData, signature: r.signature, userHandle: r.userHandle || undefined }
          : { clientDataJSON: r.clientDataJson, attestationObject: r.attestationObject, authenticatorData: r.authenticatorData,
              transports: ['internal', 'hybrid'], publicKey: r.publicKey, publicKeyAlgorithm: r.publicKeyAlgorithm },
      }),
    };
    Object.setPrototypeOf(cred, PublicKeyCredential.prototype);
    return cred;
  }

  navigator.credentials.get = async function get(options) {
    const pk = options?.publicKey;
    if (!pk || !bytes(pk.challenge)) return nativeGet(options);
    const conditional = options.mediation === 'conditional';
    const payload = {
      rpId: pk.rpId || location.hostname,
      challenge: b64u(pk.challenge),
      allow: (pk.allowCredentials || []).map((c) => b64u(c.id)).filter(Boolean),
      conditional,
    };
    if (conditional) {
      // Passkey autofill: the browser keeps its own request open; OpenPassword offers
      // its passkeys alongside, and whichever the user picks first wins.
      const ctrl = new AbortController();
      options.signal?.addEventListener('abort', () => ctrl.abort(options.signal.reason), { once: true });
      const ours = ask('get', payload, ctrl.signal).then((a) => {
        if (a.result === 'ok') return credential(a.data, 'get', pk.extensions);
        return new Promise(() => {}); // nothing from us: let the browser answer
      });
      const theirs = nativeGet({ ...options, signal: ctrl.signal });
      try {
        return await Promise.race([ours, theirs]);
      } finally {
        ctrl.abort();
      }
    }
    const a = await ask('get', payload, options.signal);
    if (a.result === 'ok') return credential(a.data, 'get', pk.extensions);
    if (a.result === 'fallback') return nativeGet(options);
    if (a.result === 'aborted') throw err('AbortError', 'The operation was aborted.');
    throw err('NotAllowedError', 'The operation either timed out or was not allowed.');
  };

  navigator.credentials.create = async function create(options) {
    const pk = options?.publicKey;
    if (!pk || !bytes(pk.challenge) || !pk.user || !bytes(pk.user.id)) return nativeCreate(options);
    const es256 = (pk.pubKeyCredParams || []).some((p) => p.type === 'public-key' && p.alg === -7);
    const platformOk = pk.authenticatorSelection?.authenticatorAttachment !== 'cross-platform';
    if (!es256 || !platformOk) return nativeCreate(options);
    const a = await ask('create', {
      rpId: pk.rp?.id || location.hostname,
      rpName: String(pk.rp?.name || ''),
      userHandle: b64u(pk.user.id),
      userName: String(pk.user.name || pk.user.displayName || ''),
      challenge: b64u(pk.challenge),
      exclude: (pk.excludeCredentials || []).map((c) => b64u(c.id)).filter(Boolean),
    }, options.signal);
    if (a.result === 'ok') return credential(a.data, 'create', pk.extensions);
    if (a.result === 'fallback') return nativeCreate(options);
    if (a.result === 'exists') throw err('InvalidStateError', 'A passkey for this account already exists.');
    if (a.result === 'aborted') throw err('AbortError', 'The operation was aborted.');
    throw err('NotAllowedError', 'The operation either timed out or was not allowed.');
  };
})();
