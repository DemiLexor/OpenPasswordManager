// Encrypted channel to the OpenPassword desktop app.
//
// Transport: Chrome Native Messaging → OpenPassword.exe (host mode) → running app.
// Security: X25519 key agreement at pairing (the user compares a 6-digit code in the
// app and approves), HKDF-SHA256 → AES-256-GCM key, kept as a NON-extractable
// CryptoKey in IndexedDB. Every request carries a timestamp and a random nonce; the
// app rejects stale or replayed messages. AAD binds direction and pairing id.

const HOST = 'com.cloudbird.openpassword';
const enc = new TextEncoder();
const dec = new TextDecoder();

const b64 = (bytes) => btoa(String.fromCharCode(...new Uint8Array(bytes)));
const unb64 = (s) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));

// ---------------------------------------------------------------- storage (IndexedDB)

function db() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open('openpassword', 1);
    req.onupgradeneeded = () => req.result.createObjectStore('kv');
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}
async function kv(mode, fn) {
  const d = await db();
  return new Promise((resolve, reject) => {
    const tx = d.transaction('kv', mode);
    const r = fn(tx.objectStore('kv'));
    tx.oncomplete = () => resolve(r?.result);
    tx.onerror = () => reject(tx.error);
  });
}
const getPairing = () => kv('readonly', (s) => s.get('pairing'));
const setPairing = (p) => kv('readwrite', (s) => s.put(p, 'pairing'));
const clearPairing = () => kv('readwrite', (s) => s.delete('pairing'));

// ---------------------------------------------------------------- crypto

/** Same derivation as `browser::pairing_secrets` in the app. */
async function derive(privateKey, extPub, appPub) {
  const appKey = await crypto.subtle.importKey('raw', appPub, { name: 'X25519' }, true, []);
  const shared = await crypto.subtle.deriveBits({ name: 'X25519', public: appKey }, privateKey, 256);
  const salt = new Uint8Array([...extPub, ...appPub]);
  const base = await crypto.subtle.importKey('raw', shared, 'HKDF', false, ['deriveKey']);
  const key = await crypto.subtle.deriveKey(
    { name: 'HKDF', hash: 'SHA-256', salt, info: enc.encode('openpassword/v1/browser') },
    base, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt'],
  );
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', new Uint8Array([...enc.encode('op-browser-code'), ...extPub, ...appPub])));
  const n = (((digest[0] << 24) >>> 0) + (digest[1] << 16) + (digest[2] << 8) + digest[3]) % 1_000_000;
  const code = `${String(Math.floor(n / 1000)).padStart(3, '0')}-${String(n % 1000).padStart(3, '0')}`;
  return { key, code };
}

const aad = (pairing, dir) => enc.encode(`op-browser/v1|${dir}|${pairing}`);

// ---------------------------------------------------------------- bridge

export class BridgeError extends Error {
  constructor(code) { super(code); this.code = code; }
}

class Bridge {
  port = null;
  waiters = [];          // { match(msg) -> bool, resolve, reject, timer }
  queue = Promise.resolve();
  nextId = 1;
  lastError = null;

  ensurePort() {
    if (this.port) return this.port;
    try {
      this.port = chrome.runtime.connectNative(HOST);
    } catch {
      throw new BridgeError('not_installed');
    }
    this.port.onMessage.addListener((msg) => this.onMessage(msg));
    this.port.onDisconnect.addListener(() => {
      const err = chrome.runtime.lastError?.message || '';
      this.lastError = /not found|forbidden|not allowed/i.test(err) ? 'not_installed' : 'not_running';
      this.port = null;
      for (const w of this.waiters.splice(0)) { clearTimeout(w.timer); w.reject(new BridgeError(this.lastError)); }
    });
    return this.port;
  }

  onMessage(msg) {
    if (msg?.type === 'disconnected') {
      for (const w of this.waiters.splice(0)) { clearTimeout(w.timer); w.reject(new BridgeError('not_running')); }
      return;
    }
    const i = this.waiters.findIndex((w) => w.match(msg));
    if (i >= 0) {
      const [w] = this.waiters.splice(i, 1);
      clearTimeout(w.timer);
      w.resolve(msg);
    }
  }

  /** Sends a frame and waits for the first reply accepted by `match`. */
  exchange(frame, match, timeoutMs = 15000) {
    return new Promise((resolve, reject) => {
      let port;
      try { port = this.ensurePort(); } catch (e) { reject(e); return; }
      const timer = setTimeout(() => {
        this.waiters = this.waiters.filter((w) => w.timer !== timer);
        reject(new BridgeError('timeout'));
      }, timeoutMs);
      this.waiters.push({ match, resolve, reject, timer });
      try { port.postMessage(frame); } catch { clearTimeout(timer); reject(new BridgeError('not_running')); }
    });
  }

  waitFor(match, timeoutMs) {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.waiters = this.waiters.filter((w) => w.timer !== timer);
        reject(new BridgeError('timeout'));
      }, timeoutMs);
      this.waiters.push({ match, resolve, reject, timer });
    });
  }

  /** { state: 'not_installed' | 'not_running' | 'locked' | 'unlocked' | 'empty', paired } */
  async status() {
    const paired = !!(await getPairing());
    try {
      const r = await this.exchange({ type: 'hello' }, (m) => m.type === 'hello', 5000);
      return { state: r.state, paired };
    } catch (e) {
      return { state: e.code === 'not_installed' ? 'not_installed' : 'not_running', paired };
    }
  }

  async launch() {
    await this.exchange({ type: 'launch' }, (m) => m.type === 'launched', 5000).catch(() => {});
  }

  /** Pairs with the app. `onCode(code)` is called when the code to compare is known. */
  async pair(name, onCode) {
    const keys = await crypto.subtle.generateKey({ name: 'X25519' }, false, ['deriveBits']);
    const extPub = new Uint8Array(await crypto.subtle.exportKey('raw', keys.publicKey));
    const pending = await this.exchange({ type: 'pair', pub: b64(extPub), name }, (m) => m.type === 'pair_pending' || m.type === 'pair_denied', 15000);
    if (pending.type === 'pair_denied') throw new BridgeError(pending.code || 'denied');
    const { key, code } = await derive(keys.privateKey, extPub, unb64(pending.pub));
    onCode?.(code);
    const done = await this.waitFor((m) => m.type === 'paired' || m.type === 'pair_denied', 130000);
    if (done.type !== 'paired') throw new BridgeError(done.code || 'denied');
    await setPairing({ id: done.pairing, key, createdAt: Date.now() });
    return code;
  }

  async unpair() {
    await this.request('unpair').catch(() => {});
    await clearPairing();
  }

  /** Encrypted request; serialized so plaintext error replies can't be confused. */
  request(cmd, params = {}) {
    const run = async () => {
      const p = await getPairing();
      if (!p) throw new BridgeError('unpaired');
      const id = this.nextId++;
      const nonce = crypto.getRandomValues(new Uint8Array(12));
      const plain = enc.encode(JSON.stringify({ id, ts: Date.now(), cmd, ...params }));
      const ct = await crypto.subtle.encrypt({ name: 'AES-GCM', iv: nonce, additionalData: aad(p.id, 'e2a') }, p.key, plain);
      const reply = await this.exchange(
        { type: 'msg', pairing: p.id, nonce: b64(nonce), ct: b64(ct) },
        (m) => (m.type === 'msg' && m.pairing === p.id) || m.type === 'error',
      );
      if (reply.type === 'error') {
        if (reply.code === 'unpaired') await clearPairing();
        throw new BridgeError(reply.code);
      }
      const out = await crypto.subtle.decrypt(
        { name: 'AES-GCM', iv: unb64(reply.nonce), additionalData: aad(p.id, 'a2e') }, p.key, unb64(reply.ct),
      ).catch(() => { throw new BridgeError('bad_message'); });
      const body = JSON.parse(dec.decode(out));
      if (body.id !== id) throw new BridgeError('bad_message');
      if (!body.ok) throw new BridgeError(body.code);
      return body.data;
    };
    const result = this.queue.then(run, run);
    this.queue = result.catch(() => {});
    return result;
  }
}

export const bridge = new Bridge();
