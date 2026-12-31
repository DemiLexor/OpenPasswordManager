// Content script: finds login fields, shows the OpenPassword button/menu inside them,
// fills on a USER click (never automatically on page load) and offers to save new
// passwords. All UI lives in a closed shadow root; only trusted (real user) events
// are accepted, and only visible fields are ever filled.

(() => {
  if (window.__openpasswordLoaded) return;
  window.__openpasswordLoaded = true;

  const isTop = window === window.top;
  const lang = (navigator.language || 'es').startsWith('es') ? 'es' : 'en';
  const T = {
    es: {
      fill: 'Rellenar con OpenPassword', none: 'No hay inicios de sesión guardados para este sitio.',
      locked: 'OpenPassword está bloqueado', unlock: 'Desbloquear', notRunning: 'OpenPassword no está abierto', open: 'Abrir OpenPassword',
      unpaired: 'Conecta la extensión: haz clic en su icono en la barra del navegador.', generate: 'Generar contraseña segura',
      saveNew: (u) => `¿Guardar la contraseña${u ? ` de ${u}` : ''} en OpenPassword?`,
      saveChanged: (t) => `¿Actualizar la contraseña de «${t}» en OpenPassword?`,
      save: 'Guardar', update: 'Actualizar', notNow: 'Ahora no', saved: 'Guardado en OpenPassword', error: 'No se pudo completar',
      notInstalled: 'Instala OpenPassword y activa la integración con el navegador.', code: 'Código', insecure: 'Sitio sin HTTPS',
    },
    en: {
      fill: 'Fill with OpenPassword', none: 'No saved logins for this site.',
      locked: 'OpenPassword is locked', unlock: 'Unlock', notRunning: 'OpenPassword is not open', open: 'Open OpenPassword',
      unpaired: 'Connect the extension: click its icon in the browser toolbar.', generate: 'Generate a strong password',
      saveNew: (u) => `Save the password${u ? ` for ${u}` : ''} in OpenPassword?`,
      saveChanged: (t) => `Update the password of “${t}” in OpenPassword?`,
      save: 'Save', update: 'Update', notNow: 'Not now', saved: 'Saved in OpenPassword', error: 'Could not complete',
      notInstalled: 'Install OpenPassword and enable the browser integration.', code: 'Code', insecure: 'Site without HTTPS',
    },
  }[lang];

  const send = (msg) => new Promise((resolve) => {
    try {
      chrome.runtime.sendMessage(msg, (r) => resolve(chrome.runtime.lastError ? { ok: false, code: 'internal' } : r));
    } catch { resolve({ ok: false, code: 'internal' }); }
  });

  // ------------------------------------------------------------ field detection

  const TEXTY = new Set(['text', 'email', 'tel', '']);
  const OTP_RE = /(one.?time|otp|totp|2fa|mfa|two.?factor|verification.?code|auth.?code|security.?code|token)/i;

  function isVisible(el) {
    if (!el.isConnected || el.disabled || el.readOnly) return false;
    const r = el.getBoundingClientRect();
    if (r.width < 20 || r.height < 10) return false;
    const st = getComputedStyle(el);
    return st.visibility !== 'hidden' && st.display !== 'none' && Number(st.opacity) > 0.1;
  }
  const isPassword = (el) => el instanceof HTMLInputElement && el.type === 'password';
  const isOtp = (el) => el instanceof HTMLInputElement && TEXTY.has(el.type) && (
    el.autocomplete === 'one-time-code' || OTP_RE.test(`${el.name} ${el.id} ${el.placeholder} ${el.getAttribute('aria-label') || ''}`)) && !isUsernameHint(el);
  function isUsernameHint(el) {
    return /username|email/.test(el.autocomplete) || el.type === 'email' || /user|login|email|correo|usuario|account/i.test(`${el.name} ${el.id}`);
  }
  const scope = (el) => el.form || el.closest('form, [role=form], [role=dialog], main, body') || document.body;
  const inputs = (root) => [...root.querySelectorAll('input')].filter(isVisible);

  /** { username, passwords[] } around a field. */
  function loginFields(el) {
    const all = inputs(scope(el));
    const passwords = all.filter(isPassword);
    const firstPw = passwords[0];
    let username = null;
    const candidates = all.filter((i) => TEXTY.has(i.type) && !isOtp(i));
    if (firstPw) {
      const before = candidates.filter((i) => i.compareDocumentPosition(firstPw) & Node.DOCUMENT_POSITION_FOLLOWING);
      username = before.reverse().find(isUsernameHint) || before[0] || null;
    } else {
      username = candidates.find(isUsernameHint) || (isUsernameHint(el) ? el : null);
    }
    return { username, passwords };
  }
  const isNewPassword = (el) => isPassword(el) && (el.autocomplete === 'new-password' || inputs(scope(el)).filter(isPassword).length >= 2);
  const isLoginField = (el) => el instanceof HTMLInputElement && isVisible(el) &&
    (isPassword(el) || isOtp(el) || (TEXTY.has(el.type) && isUsernameHint(el) && loginFields(el).passwords.length > 0));

  function setValue(el, value) {
    if (!el || !isVisible(el)) return;
    el.focus({ preventScroll: true });
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, inputType: 'insertReplacementText', data: value }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  }

  // ------------------------------------------------------------ UI (closed shadow root)

  const host = document.createElement('openpassword-ui');
  const root = host.attachShadow({ mode: 'closed' });
  root.innerHTML = `<style>
    :host { all: initial; }
    * { box-sizing: border-box; font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif; }
    .btn { position: fixed; z-index: 2147483646; width: 24px; height: 24px; border: 0; border-radius: 6px; padding: 0; cursor: pointer;
      background: #0a6cff url("data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%2024%2024%22%20fill%3D%22none%22%20stroke%3D%22%23fff%22%20stroke-width%3D%222.2%22%20stroke-linecap%3D%22round%22%20stroke-linejoin%3D%22round%22%3E%3Ccircle%20cx%3D%228%22%20cy%3D%2215%22%20r%3D%224%22%2F%3E%3Cpath%20d%3D%22M10.8%2012.2%2020%203m-3%203%203%203m-6%200%202%202%22%2F%3E%3C%2Fsvg%3E") center/15px no-repeat; box-shadow: 0 1px 3px rgba(0,0,0,.3); }
    .menu, .bar { position: fixed; z-index: 2147483647; background: #fff; color: #1d1d1f; border-radius: 12px; font-size: 13px;
      box-shadow: 0 10px 34px rgba(0,0,0,.22), 0 0 0 1px rgba(0,0,0,.06); overflow: hidden; }
    .menu { width: 300px; max-height: 340px; overflow-y: auto; padding: 6px; }
    .head { display: flex; align-items: center; gap: 8px; padding: 6px 8px 8px; font-weight: 600; font-size: 12px; color: #6e6e73; }
    .head .logo { width: 16px; height: 16px; border-radius: 4px; background: #0a6cff url("data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%2024%2024%22%20fill%3D%22none%22%20stroke%3D%22%23fff%22%20stroke-width%3D%222.2%22%20stroke-linecap%3D%22round%22%20stroke-linejoin%3D%22round%22%3E%3Ccircle%20cx%3D%228%22%20cy%3D%2215%22%20r%3D%224%22%2F%3E%3Cpath%20d%3D%22M10.8%2012.2%2020%203m-3%203%203%203m-6%200%202%202%22%2F%3E%3C%2Fsvg%3E") center/11px no-repeat; }
    .item { display: flex; align-items: center; gap: 10px; width: 100%; border: 0; background: none; text-align: left; padding: 8px; border-radius: 8px; cursor: pointer; color: inherit; font-size: 13px; }
    .item:hover, .item:focus { background: rgba(10,108,255,.1); outline: none; }
    .av { width: 28px; height: 28px; border-radius: 7px; background: #0a6cff; color: #fff; display: flex; align-items: center; justify-content: center; font-weight: 600; flex-shrink: 0; }
    .t { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .s { color: #6e6e73; font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .grow { flex: 1; min-width: 0; }
    .note { padding: 10px; color: #6e6e73; line-height: 1.45; }
    .act { color: #0a6cff; font-weight: 600; }
    .bar { top: 14px; right: 14px; width: 360px; padding: 14px 16px; }
    .bar p { margin: 0 0 12px; line-height: 1.45; font-weight: 500; }
    .row { display: flex; gap: 8px; justify-content: flex-end; }
    .b { border: 0; border-radius: 8px; padding: 7px 14px; font-weight: 600; cursor: pointer; font-size: 13px; background: #f0f0f3; color: #1d1d1f; }
    .b.p { background: #0a6cff; color: #fff; }
    @media (prefers-color-scheme: dark) {
      .menu, .bar { background: #2c2c2f; color: #f5f5f7; box-shadow: 0 10px 34px rgba(0,0,0,.5), 0 0 0 1px rgba(255,255,255,.08); }
      .s, .note, .head { color: #a1a1a6; } .b { background: #3a3a3d; color: #f5f5f7; } .item:hover, .item:focus { background: rgba(59,139,255,.2); }
    }
  </style>`;
  let mounted = false;
  const mount = () => { if (!mounted) { document.documentElement.appendChild(host); mounted = true; } };

  let button = null, menu = null, current = null;
  const trusted = (fn) => (e) => { if (!e.isTrusted) return; e.preventDefault(); e.stopPropagation(); fn(e); };

  function place(el, target, below) {
    const r = target.getBoundingClientRect();
    if (below) {
      el.style.top = `${Math.min(r.bottom + 4, innerHeight - 20)}px`;
      el.style.left = `${Math.max(4, Math.min(r.left, innerWidth - 304))}px`;
    } else {
      el.style.top = `${r.top + (r.height - 24) / 2}px`;
      el.style.left = `${r.right - 28}px`;
    }
  }

  function closeMenu() { menu?.remove(); menu = null; }
  function hideButton() { button?.remove(); button = null; }

  function showButton(field) {
    current = field;
    mount();
    if (!button) {
      button = document.createElement('button');
      button.className = 'btn';
      button.title = T.fill;
      button.addEventListener('mousedown', (e) => e.preventDefault());
      button.addEventListener('click', trusted(() => (menu ? closeMenu() : openMenu())));
      root.appendChild(button);
    }
    place(button, field, false);
  }

  const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };

  async function openMenu() {
    if (!current) return;
    closeMenu();
    menu = el('div', 'menu');
    const head = el('div', 'head');
    head.append(el('div', 'logo'), document.createTextNode('OpenPassword'));
    menu.append(head);
    root.appendChild(menu);
    place(menu, current, true);
    const field = current;
    const r = await send({ type: 'logins' });
    if (!menu) return;
    const data = r?.ok ? r.data : { state: r?.code || 'not_running', logins: [] };
    if (data.state === 'unpaired') menu.append(el('div', 'note', T.unpaired));
    else if (data.state === 'not_installed') menu.append(el('div', 'note', T.notInstalled));
    else if (data.state !== 'unlocked') {
      const b = el('button', 'item');
      const txt = el('div', 'grow');
      txt.append(el('div', 't', data.state === 'locked' ? T.locked : T.notRunning), el('div', 's act', data.state === 'locked' ? T.unlock : T.open));
      b.append(txt);
      b.addEventListener('click', trusted(async () => { closeMenu(); await send({ type: 'open' }); }));
      menu.append(b);
    } else {
      if (location.protocol === 'http:') menu.append(el('div', 'note', `⚠ ${T.insecure}`));
      for (const l of data.logins) {
        const b = el('button', 'item');
        const av = el('div', 'av', (`${l.title || ''} ${l.username || ''}`.match(/\p{L}/u)?.[0] || '•').toUpperCase());
        const txt = el('div', 'grow');
        txt.append(el('div', 't', l.title), el('div', 's', l.username || l.vault || ''));
        b.append(av, txt);
        b.addEventListener('click', trusted(() => { closeMenu(); fill(l.id, field); }));
        menu.append(b);
      }
      if (!data.logins.length) menu.append(el('div', 'note', T.none));
      if (isNewPassword(field) || (isPassword(field) && !data.logins.length)) {
        const g = el('button', 'item');
        g.append(el('div', 'av', '✦'), el('div', 'grow t act', T.generate));
        g.addEventListener('click', trusted(async () => {
          closeMenu();
          const p = await send({ type: 'generate' });
          if (!p?.ok) return;
          for (const pw of inputs(scope(field)).filter(isPassword)) setValue(pw, p.data.password);
        }));
        menu.append(g);
      }
    }
    menu.querySelector('button')?.focus();
  }

  /** Fills the login `item` into the form around `field` (or the first login form). */
  async function fill(item, field) {
    const target = field && isVisible(field) ? field : [...document.querySelectorAll('input[type=password]')].find(isVisible)
      || [...document.querySelectorAll('input')].find((i) => isVisible(i) && isOtp(i));
    if (!target) return false;
    if (isOtp(target)) {
      const r = await send({ type: 'totp', item });
      if (r?.ok) setValue(target, r.data.code);
      return !!r?.ok;
    }
    const r = await send({ type: 'credential', item });
    if (!r?.ok) return false;
    const { username, passwords } = loginFields(target);
    if (username && r.data.username) setValue(username, r.data.username);
    else if (!passwords.length && TEXTY.has(target.type) && r.data.username) setValue(target, r.data.username); // username-only step
    if (passwords[0]) setValue(passwords[0], r.data.password);
    const otp = inputs(scope(target)).find(isOtp);
    if (otp && r.data.totp) setValue(otp, r.data.totp.code);
    (passwords[0] || target).focus({ preventScroll: true });
    return true;
  }

  // ------------------------------------------------------------ events

  document.addEventListener('focusin', (e) => {
    const t = e.composedPath()[0];
    if (t === host) return;
    if (t instanceof HTMLInputElement && isLoginField(t)) showButton(t);
    else if (!menu) hideButton();
  }, true);
  document.addEventListener('mousedown', (e) => {
    if (e.composedPath().includes(host)) return;
    closeMenu();
  }, true);
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { closeMenu(); return; }
    if (e.key === 'ArrowDown' && e.altKey && e.isTrusted && current && document.activeElement === current) { e.preventDefault(); openMenu(); }
  }, true);
  const reposition = () => {
    if (current && button) {
      if (!isVisible(current)) { hideButton(); closeMenu(); return; }
      place(button, current, false);
      if (menu) place(menu, current, true);
    }
  };
  addEventListener('scroll', reposition, true);
  addEventListener('resize', reposition);

  // Messages from the extension (popup click / keyboard shortcut → fill this item).
  chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
    if (sender.id !== chrome.runtime.id) return false;
    if (msg.type === 'fill') {
      const focused = document.activeElement instanceof HTMLInputElement && isLoginField(document.activeElement) ? document.activeElement : null;
      const hasFields = focused || [...document.querySelectorAll('input')].some((i) => isVisible(i) && (isPassword(i) || isOtp(i)));
      // Frames without login fields stay silent so the frame that has them answers.
      if (!hasFields) return false;
      fill(msg.item, focused).then((ok) => sendResponse(ok));
      return true;
    }
    if (msg.type === 'show-save' && isTop) showSaveBar();
    return false;
  });

  // ------------------------------------------------------------ save new passwords

  let lastCandidate = 0;
  function capture(form) {
    const pw = inputs(form || document.body).filter(isPassword).find((p) => p.value);
    if (!pw) {
      // Username-only step of a two-step sign-in: remember it for the password page.
      const user = inputs(form || document.body).find((i) => TEXTY.has(i.type) && isUsernameHint(i) && !isOtp(i) && i.value.trim());
      if (user && !inputs(form || document.body).some(isPassword)) send({ type: 'username-step', username: user.value.trim() });
      return;
    }
    if (Date.now() - lastCandidate < 2000) return;
    // Sign-up / change forms: the new password is the last filled one.
    const filled = inputs(scope(pw)).filter((p) => isPassword(p) && p.value);
    const password = (filled.length >= 2 ? filled[filled.length - 1] : pw).value;
    const { username } = loginFields(pw);
    lastCandidate = Date.now();
    send({ type: 'candidate', username: username?.value?.trim() || '', password });
  }
  // Only real user actions count, so a page can't trigger save prompts by itself.
  document.addEventListener('submit', (e) => { if (e.isTrusted && e.target instanceof HTMLFormElement) capture(e.target); }, true);
  document.addEventListener('click', (e) => {
    if (!e.isTrusted) return;
    const b = e.target instanceof Element && e.target.closest('button, input[type=submit], [role=button]');
    if (b && /log.?in|sign.?in|iniciar|entrar|acceder|continu|submit|next|siguiente|guardar|save|register|registr|crear/i.test(`${b.textContent} ${b.value || ''} ${b.id} ${b.className}`)) {
      capture(b.closest('form') || scope(b));
    }
  }, true);
  document.addEventListener('keydown', (e) => {
    if (e.isTrusted && e.key === 'Enter' && e.target instanceof HTMLInputElement && e.target.value && (isPassword(e.target) || isUsernameHint(e.target))) capture(scope(e.target));
  }, true);

  async function showSaveBar() {
    const r = await send({ type: 'pending-save' });
    if (!r?.ok || !r.data) return;
    mount();
    root.querySelector('.bar')?.remove();
    const bar = el('div', 'bar');
    const p = el('p', null, r.data.status === 'changed' ? T.saveChanged(r.data.title) : T.saveNew(r.data.username));
    const row = el('div', 'row');
    const no = el('button', 'b', T.notNow);
    const yes = el('button', 'b p', r.data.status === 'changed' ? T.update : T.save);
    no.addEventListener('click', trusted(() => { bar.remove(); send({ type: 'save-decision', save: false }); }));
    yes.addEventListener('click', trusted(async () => {
      yes.disabled = true;
      const res = await send({ type: 'save-decision', save: true });
      p.textContent = res?.ok ? `✓ ${T.saved}` : T.error;
      row.remove();
      setTimeout(() => bar.remove(), 1800);
    }));
    row.append(no, yes);
    bar.append(p, row);
    root.appendChild(bar);
    setTimeout(() => bar.isConnected && bar.remove(), 60000);
  }
  if (isTop) setTimeout(showSaveBar, 600);
})();
