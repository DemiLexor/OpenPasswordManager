// Isolated content script (top frame, document_start): receives the WebAuthn requests
// forwarded by webauthn.js and asks the user, in a closed shadow root that the page
// can neither read nor click (only trusted events count), whether to use or save an
// OpenPassword passkey. The site's origin is taken by the background worker from
// Chrome (sender.url), and the app checks the relying party against it again.

(() => {
  if (window.top !== window || window.__openpasswordPasskeys) return;
  window.__openpasswordPasskeys = true;

  const CH = 'openpassword-webauthn';
  const lang = (navigator.language || 'es').startsWith('es') ? 'es' : 'en';
  const T = {
    es: {
      signIn: (s) => `Iniciar sesión en ${s} con una passkey`, save: (s) => `¿Guardar una passkey para ${s} en OpenPassword?`,
      saveBtn: 'Guardar en OpenPassword', other: 'Usar otro método', cancel: 'Cancelar', locked: 'OpenPassword está bloqueado.',
      unlock: 'Desbloquear', waiting: 'Desbloquea OpenPassword para continuar…', saved: 'Passkey guardada en OpenPassword',
      failed: 'No se pudo usar la passkey', account: 'Cuenta', passkey: 'Passkey', exists: 'Ya tienes una passkey para esta cuenta en OpenPassword.',
    },
    en: {
      signIn: (s) => `Sign in to ${s} with a passkey`, save: (s) => `Save a passkey for ${s} in OpenPassword?`,
      saveBtn: 'Save in OpenPassword', other: 'Use another method', cancel: 'Cancel', locked: 'OpenPassword is locked.',
      unlock: 'Unlock', waiting: 'Unlock OpenPassword to continue…', saved: 'Passkey saved in OpenPassword',
      failed: 'The passkey could not be used', account: 'Account', passkey: 'Passkey', exists: 'You already have a passkey for this account in OpenPassword.',
    },
  }[lang];

  const send = (msg) => new Promise((resolve) => {
    try {
      chrome.runtime.sendMessage(msg, (r) => resolve(chrome.runtime.lastError ? { ok: false, code: 'internal' } : r));
    } catch { resolve({ ok: false, code: 'internal' }); }
  });
  const reply = (id, result, data) => window.postMessage({ ch: CH, dir: 'to-page', id, result, data }, window.location.origin);

  // ------------------------------------------------------------ UI

  let host = null, root = null, card = null, active = null;
  function ui() {
    if (host) return;
    host = document.createElement('openpassword-passkey');
    root = host.attachShadow({ mode: 'closed' });
    root.innerHTML = `<style>
      :host { all: initial; }
      * { box-sizing: border-box; font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif; }
      .card { position: fixed; top: 14px; right: 14px; z-index: 2147483647; width: 360px; background: #fff; color: #1d1d1f; border-radius: 14px;
        box-shadow: 0 12px 38px rgba(0,0,0,.25), 0 0 0 1px rgba(0,0,0,.06); padding: 14px 16px; font-size: 13px; }
      .head { display: flex; align-items: center; gap: 8px; font-weight: 600; font-size: 12px; color: #6e6e73; margin-bottom: 8px; }
      .logo { width: 18px; height: 18px; border-radius: 5px; background: #0a6cff url("data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%2024%2024%22%20fill%3D%22none%22%20stroke%3D%22%23fff%22%20stroke-width%3D%222.2%22%20stroke-linecap%3D%22round%22%20stroke-linejoin%3D%22round%22%3E%3Ccircle%20cx%3D%228%22%20cy%3D%2215%22%20r%3D%224%22%2F%3E%3Cpath%20d%3D%22M10.8%2012.2%2020%203m-3%203%203%203m-6%200%202%202%22%2F%3E%3C%2Fsvg%3E") center/12px no-repeat; }
      p { margin: 0 0 10px; font-weight: 600; font-size: 14px; line-height: 1.4; }
      .item { display: flex; align-items: center; gap: 10px; width: 100%; border: 0; background: #f5f5f7; text-align: left; padding: 9px 10px; border-radius: 10px; cursor: pointer; color: inherit; font-size: 13px; margin-bottom: 6px; }
      .item:hover, .item:focus { background: rgba(10,108,255,.12); outline: none; }
      .av { width: 30px; height: 30px; border-radius: 8px; background: #0a6cff; color: #fff; display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
      .t { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
      .s { color: #6e6e73; font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
      .grow { flex: 1; min-width: 0; }
      .row { display: flex; gap: 8px; justify-content: flex-end; margin-top: 8px; flex-wrap: wrap; }
      .b { border: 0; border-radius: 8px; padding: 7px 12px; font-weight: 600; cursor: pointer; font-size: 13px; background: #f0f0f3; color: #1d1d1f; }
      .b.p { background: #0a6cff; color: #fff; }
      .note { color: #6e6e73; line-height: 1.45; margin: 0 0 8px; font-weight: 400; font-size: 13px; }
      @media (prefers-color-scheme: dark) {
        .card { background: #2c2c2f; color: #f5f5f7; box-shadow: 0 12px 38px rgba(0,0,0,.55), 0 0 0 1px rgba(255,255,255,.08); }
        .item { background: #3a3a3d; } .s, .note, .head { color: #a1a1a6; } .b { background: #3a3a3d; color: #f5f5f7; }
      }
    </style>`;
  }
  const KEY_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="15" r="4"/><path d="M10.8 12.2 20 3m-3 3 3 3m-6 0 2 2"/></svg>';

  function close() {
    card?.remove();
    card = null;
    active = null;
  }
  function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }
  const trusted = (fn) => (e) => { if (!e.isTrusted) return; e.preventDefault(); e.stopPropagation(); fn(e); };
  function button(label, primary, fn) {
    const b = el('button', primary ? 'b p' : 'b', label);
    b.addEventListener('click', trusted(fn));
    return b;
  }
  function show(build) {
    ui();
    if (!host.isConnected) document.documentElement.appendChild(host);
    card?.remove();
    card = el('div', 'card');
    const head = el('div', 'head');
    head.append(el('span', 'logo'), el('span', null, 'OpenPassword'));
    card.append(head);
    build(card);
    root.append(card);
  }
  const site = (rpId) => rpId || location.hostname;

  // ------------------------------------------------------------ flows

  /** Waits (up to 2 min) until the vault is unlocked, showing a "locked" card. */
  function waitUnlocked(id, onReady, onCancel) {
    let timer = null, tries = 0;
    const stop = () => { clearInterval(timer); timer = null; };
    show((c) => {
      c.append(el('p', null, T.locked));
      const note = el('div', 'note', '');
      const row = el('div', 'row');
      row.append(
        button(T.other, false, () => { stop(); onCancel('fallback'); }),
        button(T.unlock, true, async () => {
          note.textContent = T.waiting;
          await send({ type: 'open' });
          stop();
          timer = setInterval(async () => {
            if (active?.id !== id) return stop();
            if (++tries > 120) { stop(); return onCancel('fallback'); }
            const r = await send({ type: 'passkey-state' });
            if (r?.ok && r.data === 'unlocked') { stop(); onReady(); }
          }, 1000);
        }),
      );
      c.append(note, row);
    });
  }

  async function handleGet(id, p) {
    const r = await send({ type: 'passkey-list', rpId: p.rpId, allow: p.allow });
    if (active?.id !== id) return;
    if (!r?.ok) { close(); return reply(id, p.conditional ? 'none' : 'fallback'); }
    const { state, passkeys } = r.data;
    if (state === 'locked' && !p.conditional) {
      return waitUnlocked(id, () => handleGet(id, p), (res) => { close(); reply(id, res); });
    }
    if (state !== 'unlocked' || !passkeys.length) { close(); return reply(id, p.conditional ? 'none' : 'fallback'); }
    show((c) => {
      c.append(el('p', null, T.signIn(site(p.rpId))));
      for (const k of passkeys) {
        const it = el('button', 'item');
        const av = el('span', 'av');
        av.innerHTML = KEY_SVG;
        const txt = el('span', 'grow');
        txt.append(el('div', 't', k.username || k.title), el('div', 's', `${T.passkey} · ${k.title}`));
        it.append(av, txt);
        it.addEventListener('click', trusted(async () => {
          const a = await send({ type: 'passkey-assert', item: k.id, rpId: p.rpId, challenge: p.challenge, allow: p.allow });
          if (active?.id !== id) return;
          close();
          if (a?.ok) reply(id, 'ok', a.data);
          else reply(id, p.conditional ? 'none' : 'error');
        }));
        c.append(it);
      }
      const row = el('div', 'row');
      if (p.conditional) row.append(button(T.cancel, false, () => { close(); reply(id, 'none'); }));
      else row.append(button(T.other, false, () => { close(); reply(id, 'fallback'); }), button(T.cancel, false, () => { close(); reply(id, 'cancel'); }));
      c.append(row);
    });
  }

  async function handleCreate(id, p) {
    const r = await send({ type: 'passkey-state' });
    if (active?.id !== id) return;
    if (!r?.ok || r.data === 'unpaired' || r.data === 'not_running' || r.data === 'not_installed' || r.data === 'empty') {
      close();
      return reply(id, 'fallback');
    }
    if (r.data !== 'unlocked') return waitUnlocked(id, () => handleCreate(id, p), (res) => { close(); reply(id, res); });
    show((c) => {
      c.append(el('p', null, T.save(site(p.rpId))));
      if (p.userName) c.append(el('div', 'note', `${T.account}: ${p.userName}`));
      const row = el('div', 'row');
      row.append(
        button(T.other, false, () => { close(); reply(id, 'fallback'); }),
        button(T.saveBtn, true, async () => {
          const a = await send({ type: 'passkey-create', ...p });
          if (active?.id !== id) return;
          close();
          if (a?.ok) reply(id, 'ok', a.data);
          else reply(id, a?.code === 'exists' ? 'exists' : 'error');
        }),
      );
      c.append(row);
    });
  }

  window.addEventListener('message', (e) => {
    if (e.source !== window || !e.data || e.data.ch !== CH || e.data.dir !== 'to-ext') return;
    const { id, kind, payload } = e.data;
    if (typeof id !== 'string') return;
    if (kind === 'abort') {
      if (active?.id === id) close();
      return;
    }
    if (kind !== 'get' && kind !== 'create') return;
    const p = sanitize(payload);
    if (!p) return reply(id, 'error');
    // One prompt at a time; a newer request replaces an older one.
    if (active) reply(active.id, active.conditional ? 'none' : 'cancel');
    active = { id, conditional: !!p.conditional };
    (kind === 'get' ? handleGet : handleCreate)(id, p);
  });

  const str = (v, max) => typeof v === 'string' && v.length <= max ? v : null;
  function sanitize(p) {
    if (!p || typeof p !== 'object') return null;
    const out = {
      rpId: str(p.rpId, 253), challenge: str(p.challenge, 1024),
      allow: Array.isArray(p.allow) ? p.allow.filter((a) => str(a, 1400)).slice(0, 64) : [],
      exclude: Array.isArray(p.exclude) ? p.exclude.filter((a) => str(a, 1400)).slice(0, 64) : [],
      conditional: p.conditional === true,
      rpName: str(p.rpName ?? '', 200) ?? '', userHandle: str(p.userHandle ?? '', 128) ?? '', userName: str(p.userName ?? '', 256) ?? '',
    };
    return out.rpId && out.challenge ? out : null;
  }
})();
