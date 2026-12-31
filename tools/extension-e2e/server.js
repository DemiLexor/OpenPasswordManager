const http = require('http');
const page = (title, body) => `<!doctype html><html><head><meta charset="utf-8"><title>${title}</title>
<style>body{font-family:sans-serif;padding:40px} input{display:block;width:320px;height:34px;margin:10px 0;font-size:15px} button{height:36px;padding:0 20px}</style></head><body>${body}</body></html>`;
const routes = {
  '/login': page('Login', `<h1>Iniciar sesión</h1><form action="/welcome" method="get"><input id="email" name="email" type="email" autocomplete="username" placeholder="Correo"><input id="pw" name="password" type="password" autocomplete="current-password" placeholder="Contraseña"><button id="go" type="submit">Iniciar sesión</button></form>`),
  '/signup': page('Signup', `<h1>Crear cuenta</h1><form action="/welcome" method="get"><input id="email" name="email" type="email" placeholder="Correo"><input id="pw" name="password" type="password" autocomplete="new-password" placeholder="Contraseña"><input id="pw2" name="password2" type="password" autocomplete="new-password" placeholder="Repite"><button id="go" type="submit">Crear cuenta</button></form>`),
  '/step1': page('Step 1', `<h1>Paso 1</h1><form action="/step2" method="get"><input id="email" name="username" type="text" autocomplete="username" placeholder="Usuario"><button id="go" type="submit">Siguiente</button></form>`),
  '/step2': page('Step 2', `<h1>Paso 2</h1><form action="/welcome" method="get"><input id="pw" name="p" type="password" placeholder="Contraseña"><button id="go" type="submit">Entrar</button></form>`),
  '/spa': page('SPA', `<h1>SPA</h1><div id="root"></div><script>setTimeout(()=>{document.getElementById('root').innerHTML='<div><input id="email" placeholder="email" name="user"><input id="pw" type="password"><button id="go" type="button">Sign in</button></div>';
  let v=''; const s=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set; window.reactSeen=[]; document.addEventListener('input',e=>window.reactSeen.push(e.target.id),true);},300)</script>`),
  '/otp': page('OTP', `<h1>Código</h1><form action="/welcome"><input id="otp" name="code" autocomplete="one-time-code" inputmode="numeric" placeholder="Código de 6 dígitos"><button id="go">Verificar</button></form>`),
  '/welcome': page('Welcome', `<h1>Bienvenido</h1>`),
  // Password reset / first sign-in step: one field, recognisable only by its label.
  '/reset': page('Reset', `<h1>Restablecer tu contraseña</h1><label for="f1">Correo electrónico o nombre de usuario</label><input id="f1" name="f1" type="text"><button id="go" type="button">Restablecer contraseña</button>`),
  // Sign-up done with JavaScript: no <form>, a button whose text says nothing, the form is replaced.
  '/spa-signup': page('SPA signup', `<h1>Únete</h1><div id="root"><input id="su-email" name="mail" type="email" placeholder="Correo"><input id="su-pw" type="password" autocomplete="new-password" placeholder="Contraseña"><button id="su-go" type="button">Vamos →</button></div>
    <script>document.getElementById('su-go').onclick = () => setTimeout(() => { document.getElementById('root').innerHTML = '<h2>¡Listo!</h2>'; }, 300);</script>`),
  // "Continue with Google": round trip through another site (localhost stands in for the provider).
  '/social': page('Social', `<h1>Entrar</h1><label for="semail">Correo</label><input id="semail" type="email"><button id="gbtn" type="button">Continuar con Google</button>
    <script>document.getElementById('gbtn').onclick = () => { sessionStorage.gclicks = (+sessionStorage.gclicks || 0) + 1; location.href = 'http://localhost:8765/oauth'; };</script>`),
  '/oauth': page('OAuth', `<h1>Proveedor</h1><script>setTimeout(() => { location.href = 'http://127.0.0.1:8765/social?done=1'; }, 500);</script>`),
  // WebAuthn needs a secure context and a domain rpId: open it as http://localhost:8765/passkey.
  // The page checks what a real relying party would: challenge, origin, rpId hash, flags and
  // the ES256 signature against the public key returned at registration.
  '/passkey': page('Passkey', `<h1>Passkeys</h1><script>
  const enc = new TextEncoder();
  const b64u = (b) => btoa(String.fromCharCode(...new Uint8Array(b))).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');
  const sha = async (b) => new Uint8Array(await crypto.subtle.digest('SHA-256', b));
  const eq = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);
  function derToRaw(der) {
    const d = new Uint8Array(der); let i = 2; const out = new Uint8Array(64);
    for (const off of [0, 32]) { i++; let len = d[i++]; let v = d.slice(i, i + len); i += len; while (v.length > 32 && v[0] === 0) v = v.slice(1); out.set(v, off + 32 - v.length); }
    return out;
  }
  window.state = {};
  window.pkCreate = async (exclude) => {
    const challenge = crypto.getRandomValues(new Uint8Array(32));
    try {
      const c = await navigator.credentials.create({ publicKey: {
        rp: { id: 'localhost', name: 'QA Passkeys' }, user: { id: enc.encode('user-42'), name: 'pk-user@example.com', displayName: 'PK User' },
        challenge, pubKeyCredParams: [{ type: 'public-key', alg: -7 }], authenticatorSelection: { residentKey: 'required', userVerification: 'preferred' },
        excludeCredentials: exclude ? [{ type: 'public-key', id: window.state.rawId }] : [] } });
      const cd = JSON.parse(new TextDecoder().decode(c.response.clientDataJSON));
      const ad = new Uint8Array(c.response.getAuthenticatorData());
      window.state = { rawId: c.rawId, id: c.id, spki: c.response.getPublicKey(), alg: c.response.getPublicKeyAlgorithm() };
      return { ok: true, isPKC: c instanceof PublicKeyCredential, type: cd.type, challengeOk: cd.challenge === b64u(challenge), origin: cd.origin,
        rpHashOk: eq(ad.slice(0, 32), await sha(enc.encode('localhost'))), flags: ad[32], alg: window.state.alg, idMatches: c.id === b64u(c.rawId) };
    } catch (e) { return { ok: false, name: e.name }; }
  };
  window.pkGet = async () => {
    const challenge = crypto.getRandomValues(new Uint8Array(32));
    try {
      const c = await navigator.credentials.get({ publicKey: { rpId: 'localhost', challenge, userVerification: 'preferred', allowCredentials: [] } });
      const r = c.response;
      const cd = JSON.parse(new TextDecoder().decode(r.clientDataJSON));
      const ad = new Uint8Array(r.authenticatorData);
      const key = await crypto.subtle.importKey('spki', window.state.spki, { name: 'ECDSA', namedCurve: 'P-256' }, false, ['verify']);
      const signed = new Uint8Array([...ad, ...(await sha(r.clientDataJSON))]);
      const valid = await crypto.subtle.verify({ name: 'ECDSA', hash: 'SHA-256' }, key, derToRaw(r.signature), signed);
      const tampered = new Uint8Array(signed); tampered[40] ^= 1;
      const invalid = await crypto.subtle.verify({ name: 'ECDSA', hash: 'SHA-256' }, key, derToRaw(r.signature), tampered);
      return { ok: true, sameId: c.id === window.state.id, type: cd.type, challengeOk: cd.challenge === b64u(challenge), origin: cd.origin,
        rpHashOk: eq(ad.slice(0, 32), await sha(enc.encode('localhost'))), flags: ad[32], valid, invalid,
        userHandle: r.userHandle ? new TextDecoder().decode(r.userHandle) : null };
    } catch (e) { return { ok: false, name: e.name, msg: String(e.message) }; }
  };
  </script>`),
};
http.createServer((req, res) => {
  const u = new URL(req.url, 'http://x');
  const body = routes[u.pathname];
  res.writeHead(body ? 200 : 404, { 'content-type': 'text/html; charset=utf-8' });
  res.end(body || 'not found');
}).listen(8765, '127.0.0.1', () => console.log('server up'));
