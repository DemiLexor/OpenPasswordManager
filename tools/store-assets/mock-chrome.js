// Stand-in for the extension APIs so the REAL popup / content scripts can be rendered
// for Chrome Web Store screenshots without the desktop app. Sample data only.
(() => {
  const es = (navigator.language || '').startsWith('es');
  const L = (a, b) => (es ? a : b);
  const LOGINS = [
    { id: 'a1', title: 'Nimbus', username: 'ana.garcia@example.com', vault: L('Personal', 'Personal'), hasTotp: true, exact: true },
    { id: 'a2', title: L('Nimbus (trabajo)', 'Nimbus (work)'), username: 'ana@northpeak.example', vault: L('Trabajo', 'Work'), hasTotp: false, exact: true },
    { id: 'a3', title: L('Nimbus · Familia', 'Nimbus · Family'), username: 'familia.garcia@example.com', vault: L('Familia', 'Family'), hasTotp: false, exact: true },
  ];
  const scene = new URLSearchParams(location.search).get('scene') || '';
  const store = { generator: scene === 'generator' ? { kind: 'random', length: 20, digits: true, symbols: true, open: true } : undefined };

  // Same character sets as the app (op-core generator), CSPRNG.
  function generate(o = {}) {
    const pin = o.kind === 'pin';
    const len = o.length || (pin ? 6 : 20);
    const sets = pin ? ['0123456789'] : ['abcdefghijkmnpqrstuvwxyz', 'ABCDEFGHJKLMNPQRSTUVWXYZ', ...(o.digits !== false ? ['23456789'] : []), ...(o.symbols !== false ? ['!@#$%^&*-_=+?'] : [])];
    const pool = sets.join('');
    const r = (n) => crypto.getRandomValues(new Uint32Array(1))[0] % n;
    const out = sets.map((s) => s[r(s.length)]);
    while (out.length < len) out.push(pool[r(pool.length)]);
    for (let i = out.length - 1; i > 0; i--) { const j = r(i + 1); [out[i], out[j]] = [out[j], out[i]]; }
    return out.join('');
  }

  const answer = (msg) => {
    switch (msg.type) {
      case 'state': return { state: 'unlocked', paired: true, url: 'https://nimbus.example/login', logins: LOGINS };
      case 'logins': return { state: 'unlocked', logins: LOGINS };
      case 'generate': return msg.options ? generate(msg.options) : { password: generate(store.generator) };
      case 'pending-save': return scene !== 'save' ? null : { username: 'ana.garcia@example.com', status: 'new', title: '' };
      case 'passkey-state': return 'unlocked';
      case 'passkey-list': return { state: 'unlocked', passkeys: [{ id: 'p1', username: 'ana.garcia@example.com', title: 'Nimbus' }] };
      default: return null;
    }
  };
  window.chrome = {
    runtime: {
      id: 'demo',
      lastError: undefined,
      sendMessage(msg, cb) {
        const p = new Promise((res) => setTimeout(() => res({ ok: true, data: answer(msg) }), 30));
        if (cb) p.then(cb);
        return p;
      },
      onMessage: { addListener() {} },
      getURL: (p) => `/ext/${p}`,
    },
    storage: {
      local: {
        get: async (k) => ({ [k]: store[k] }),
        set: async (o) => Object.assign(store, o),
        remove: async (k) => { delete store[k]; },
      },
    },
  };
})();
