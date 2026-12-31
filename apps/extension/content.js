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
      saveAsNew: 'Guardar como nueva', withProvider: (p) => `Inicia sesión con ${p}`,
      saveSocial: (site, p) => `¿Guardar en OpenPassword que inicias sesión en ${site} con ${p}?`,
      socialHint: (p) => `Pulsa el botón «Continuar con ${p}» de la página.`,
    },
    en: {
      fill: 'Fill with OpenPassword', none: 'No saved logins for this site.',
      locked: 'OpenPassword is locked', unlock: 'Unlock', notRunning: 'OpenPassword is not open', open: 'Open OpenPassword',
      unpaired: 'Connect the extension: click its icon in the browser toolbar.', generate: 'Generate a strong password',
      saveNew: (u) => `Save the password${u ? ` for ${u}` : ''} in OpenPassword?`,
      saveChanged: (t) => `Update the password of “${t}” in OpenPassword?`,
      save: 'Save', update: 'Update', notNow: 'Not now', saved: 'Saved in OpenPassword', error: 'Could not complete',
      notInstalled: 'Install OpenPassword and enable the browser integration.', code: 'Code', insecure: 'Site without HTTPS',
      saveAsNew: 'Save as new', withProvider: (p) => `Sign in with ${p}`,
      saveSocial: (site, p) => `Save in OpenPassword that you sign in to ${site} with ${p}?`,
      socialHint: (p) => `Use the page's “Continue with ${p}” button.`,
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
  const USER_NAME_RE = /user|login|e-?mail|correo|usuario|account|identifier|signin|logon|phone/i;
  const USER_LABEL_RE = /e-?mail|correo|usuario|user ?name|nombre de usuario|log ?in|identifi|cuenta|account|tel[eé]fono o|phone or/i;
  const SEARCH_RE = /search|buscar|query|^q$|filter|filtro|coupon|cup[oó]n|promo/i;
  /** Visible text describing a field: its <label>, aria-label(ledby) and placeholder. */
  function labelText(el) {
    const by = (el.getAttribute('aria-labelledby') || '').split(/\s+/).filter(Boolean).map((id) => el.getRootNode().getElementById?.(id)?.textContent || '');
    return [...(el.labels ? [...el.labels].map((l) => l.textContent) : []), el.getAttribute('aria-label') || '', el.placeholder || '', ...by].join(' ').slice(0, 300);
  }
  function isUsernameHint(el) {
    if (el.type === 'search' || el.getAttribute('role') === 'searchbox' || SEARCH_RE.test(`${el.name} ${el.id}`)) return false;
    return /username|email|webauthn/.test(el.autocomplete) || el.type === 'email' ||
      USER_NAME_RE.test(`${el.name} ${el.id}`) || USER_LABEL_RE.test(labelText(el));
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
  // Username / e-mail fields count even alone (first step of a sign-in, password reset).
  const isLoginField = (el) => el instanceof HTMLInputElement && isVisible(el) &&
    (isPassword(el) || isOtp(el) || (TEXTY.has(el.type) && isUsernameHint(el)));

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
      background: transparent url("data:image/png;base64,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") center/20px no-repeat; }
    .btn:hover { background-color: rgba(10,108,255,.12); }
    .menu, .bar { position: fixed; z-index: 2147483647; background: #fff; color: #1d1d1f; border-radius: 12px; font-size: 13px;
      box-shadow: 0 10px 34px rgba(0,0,0,.22), 0 0 0 1px rgba(0,0,0,.06); overflow: hidden; }
    .menu { width: 300px; max-height: 340px; overflow-y: auto; padding: 6px; }
    .head { display: flex; align-items: center; gap: 8px; padding: 6px 8px 8px; font-weight: 600; font-size: 12px; color: #6e6e73; }
    .head .logo { width: 16px; height: 16px; background: url("data:image/png;base64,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") center/16px no-repeat; }
    .item { display: flex; align-items: center; gap: 10px; width: 100%; border: 0; background: none; text-align: left; padding: 8px; border-radius: 8px; cursor: pointer; color: inherit; font-size: 13px; }
    .item:hover, .item:focus { background: rgba(10,108,255,.1); outline: none; }
    .av { width: 28px; height: 28px; border-radius: 7px; background: #0a6cff; color: #fff; display: flex; align-items: center; justify-content: center; font-weight: 600; flex-shrink: 0; }
    .t { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .s { color: #6e6e73; font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .grow { flex: 1; min-width: 0; }
    .note { padding: 10px; color: #6e6e73; line-height: 1.45; }
    .act { color: #0a6cff; font-weight: 600; }
    .bar { top: 14px; right: 14px; width: 360px; padding: 14px 16px; }
    .bar-head { padding: 0 0 8px; }
    .bar p { margin: 0 0 12px; line-height: 1.45; font-weight: 500; }
    .row { display: flex; gap: 8px; justify-content: flex-end; }
    .b { border: 0; border-radius: 8px; padding: 7px 14px; font-weight: 600; cursor: pointer; font-size: 13px; background: #f0f0f3; color: #1d1d1f; }
    .b.p { background: #0a6cff; color: #fff; }
    .pw, .pw span { font: 12px/1.5 "Cascadia Mono", Consolas, ui-monospace, monospace; }
    .pw { color: #1d1d1f; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 2px; }
    .pw .dg { color: #0a6cff; } .pw .sy { color: #d1345b; }
    .av.social { background: #fff; color: #1d1d1f; box-shadow: inset 0 0 0 1px rgba(0,0,0,.15); }
    .gen-av { background: linear-gradient(135deg, #3b8bff, #0a6cff); }
    @media (prefers-color-scheme: dark) {
      .menu, .bar { background: #2c2c2f; color: #f5f5f7; box-shadow: 0 10px 34px rgba(0,0,0,.5), 0 0 0 1px rgba(255,255,255,.08); }
      .pw { color: #f5f5f7; } .pw .dg { color: #64a2ff; } .pw .sy { color: #ff6b8a; }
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
        const av = el('div', l.social ? 'av social' : 'av', (`${l.social || l.title || ''} ${l.username || ''}`.match(/\p{L}/u)?.[0] || '•').toUpperCase());
        const txt = el('div', 'grow');
        txt.append(el('div', 't', l.title), el('div', 's', l.social ? [T.withProvider(l.social), l.username].filter(Boolean).join(' · ') : l.username || l.vault || ''));
        b.append(av, txt);
        b.addEventListener('click', trusted(() => {
          if (l.social) {
            if (clickSocial(l.social)) closeMenu();
            else { txt.lastChild.textContent = T.socialHint(l.social); }
            return;
          }
          closeMenu();
          fill(l.id, field);
        }));
        menu.append(b);
      }
      if (!data.logins.length) menu.append(el('div', 'note', T.none));
      if (isNewPassword(field) || (isPassword(field) && !data.logins.length)) {
        const g = el('button', 'item gen');
        const txt = el('div', 'grow');
        txt.append(el('div', 't act', T.generate));
        g.append(el('div', 'av gen-av', '✦'), txt);
        menu.append(g);
        const p = await send({ type: 'generate' });
        if (!menu || !p?.ok) { g.remove(); return; }
        const password = p.data.password;
        txt.append(colored(password));
        g.addEventListener('click', trusted(() => { closeMenu(); fillNewPassword(field, password); }));
      }
    }
    menu.querySelector('button')?.focus();
  }

  /**
   * Puts a new password in `field` and the confirmation fields after it. Fields marked
   * autocomplete="new-password" win; a "current password" field before it is left alone.
   */
  function fillNewPassword(field, password) {
    const all = inputs(scope(field)).filter(isPassword);
    const marked = all.filter((p) => p.autocomplete === 'new-password');
    const targets = marked.includes(field) ? marked : all.slice(Math.max(0, all.indexOf(field)));
    for (const pw of targets.length ? targets : [field]) setValue(pw, password);
    field.focus({ preventScroll: true });
  }

  /** Best password field for a generated password when none is focused. */
  function newPasswordTarget() {
    const visible = [...document.querySelectorAll('input[type=password]')].filter(isVisible);
    const marked = visible.find((p) => p.autocomplete === 'new-password');
    if (marked) return marked;
    const group = visible.length ? inputs(scope(visible[0])).filter(isPassword) : [];
    return group.length >= 3 ? group[1] : visible[0];
  }

  /** Password shown with digits and symbols coloured (text nodes only, never HTML). */
  function colored(pw) {
    const out = el('div', 'pw');
    for (const ch of pw) out.append(el('span', /\d/.test(ch) ? 'dg' : /[^\p{L}]/u.test(ch) ? 'sy' : null, ch));
    return out;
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
    if (msg.type === 'fill' && typeof msg.social === 'string') {
      // A "sign in with …" login: press the page's own button (frames without it stay silent).
      if (!clickSocial(msg.social)) return false;
      sendResponse(true);
      return false;
    }
    if (msg.type === 'fill') {
      const focused = document.activeElement instanceof HTMLInputElement && isLoginField(document.activeElement) ? document.activeElement : null;
      const hasFields = focused || [...document.querySelectorAll('input')].some(isLoginField);
      // Frames without login fields stay silent so the frame that has them answers.
      if (!hasFields) return false;
      fill(msg.item, focused).then((ok) => sendResponse(ok));
      return true;
    }
    if (msg.type === 'fill-password' && typeof msg.password === 'string') {
      // Generated in the popup: the focused password field (and its confirmation), else the
      // first visible sign-up / change form. Frames without password fields stay silent.
      const focused = isPassword(document.activeElement) && isVisible(document.activeElement) ? document.activeElement : null;
      const target = focused || newPasswordTarget();
      if (!target) return false;
      fillNewPassword(target, msg.password);
      sendResponse(true);
      return false;
    }
    if (msg.type === 'show-save' && isTop) showSaveBar();
    return false;
  });

  // ------------------------------------------------------------ save new passwords

  const SUBMIT_RE = /log.?in|log.?on|sign.?in|sign.?up|iniciar|inicia|entrar|ingres|acceder|continu|submit|next|siguiente|guardar|save|register|registr|crear|create|join|[uú]nete|unirse|get.?started|comenzar|empezar|enviar|send|confirm|aceptar|accept|done|listo|finish|terminar|update|actualizar|change|cambiar|reset|restablecer/i;

  /** What the user typed in the form around `root`: a login, or just a username step. */
  function snapshot(root) {
    const all = inputs(root || document.body);
    const pws = all.filter((p) => isPassword(p) && p.value);
    if (!pws.length) {
      const user = all.find((i) => TEXTY.has(i.type) && isUsernameHint(i) && !isOtp(i) && i.value.trim());
      return user && !all.some(isPassword) ? { usernameOnly: user.value.trim() } : null;
    }
    // Sign-up / change forms: the new password is the last filled one.
    const filled = inputs(scope(pws[0])).filter((p) => isPassword(p) && p.value);
    const password = (filled.length >= 2 ? filled[filled.length - 1] : pws[0]).value;
    const { username } = loginFields(pws[0]);
    return { username: username?.value?.trim() || '', password, field: pws[0] };
  }

  const sent = new Set();
  function commit(snap) {
    if (!snap) return;
    if (snap.usernameOnly) { send({ type: 'username-step', username: snap.usernameOnly }); return; }
    if (snap.password.length > 1024) return;
    const key = `${snap.username}\n${snap.password}`;
    if (sent.has(key)) return;
    sent.add(key);
    send({ type: 'candidate', username: snap.username, password: snap.password });
  }

  // Snapshot taken at the user's last submit-like action. Sites that sign in with
  // JavaScript (no form submit, buttons with any text) are caught when the form goes away
  // or the page is left shortly after that action.
  let armed = null;
  function arm(root, now) {
    const snap = snapshot(root);
    if (!snap) return;
    if (now) { commit(snap); return; }
    if (snap.usernameOnly) return;
    armed = { snap, at: Date.now() };
    for (const ms of [800, 2000, 4500]) {
      setTimeout(() => {
        if (armed?.snap === snap && !isVisible(snap.field)) { commit(snap); armed = null; }
      }, ms);
    }
  }

  // Only real user actions count, so a page can't trigger save prompts by itself.
  document.addEventListener('submit', (e) => { if (e.isTrusted && e.target instanceof HTMLFormElement) arm(e.target, true); }, true);
  document.addEventListener('click', (e) => {
    if (!e.isTrusted || e.composedPath().includes(host)) return;
    const t = e.composedPath()[0];
    const b = t instanceof Element && t.closest('button, input[type=submit], input[type=button], [role=button], a');
    if (!b) return;
    const root = b.closest('form') || scope(b);
    const label = `${b.textContent} ${b.value || ''} ${b.id} ${typeof b.className === 'string' ? b.className : ''} ${b.getAttribute('aria-label') || ''}`;
    arm(root, b.type === 'submit' || SUBMIT_RE.test(label));
    const provider = socialProvider(b);
    if (provider) socialClicked(provider, b);
  }, true);
  document.addEventListener('keydown', (e) => {
    const t = e.composedPath()[0];
    if (e.isTrusted && e.key === 'Enter' && t instanceof HTMLInputElement && t.value && (isPassword(t) || isUsernameHint(t))) arm(scope(t), true);
  }, true);
  addEventListener('pagehide', () => {
    if (armed && Date.now() - armed.at < 10000) commit(armed.snap);
  });

  // ------------------------------------------------------------ "sign in with Google/…"

  const PROVIDERS = [
    ['Google', /google/i], ['Facebook', /facebook/i], ['Apple', /\bapple\b/i], ['Microsoft', /microsoft|outlook\.com|\blive\.com/i],
    ['GitHub', /github/i], ['X', /twitter|\bx\.com\b|(with|con) x\b/i], ['Discord', /discord/i], ['LinkedIn', /linkedin/i],
    ['Amazon', /amazon/i], ['Steam', /steam/i], ['Twitch', /twitch/i], ['Epic Games', /epic ?games/i], ['PlayStation', /playstation|\bpsn\b/i],
    ['Xbox', /xbox/i], ['Yahoo', /yahoo/i], ['GitLab', /gitlab/i], ['Slack', /slack/i],
  ];
  const SOCIAL_VERB = /continu|sign|log|iniciar|inicia|entrar|ingres|acceder|registr|conect|connect|with\b|\bcon\b|via|using|usar|auth|sso/i;
  const SOCIAL_META = /social|oauth|sso|provider|connect|login|signin|sign-in|auth|idp/i;
  const OAUTH_HREF = /accounts\.google\.com|facebook\.com\/.*(oauth|login)|appleid\.apple\.com|login\.(microsoftonline|live)\.com|github\.com\/login|discord\.com\/(api\/)?oauth2|(twitter|x)\.com\/(i\/)?oauth|linkedin\.com\/oauth|amazon\.com\/ap\/oa|steamcommunity\.com\/openid|id\.twitch\.tv|epicgames\.com\/id|gitlab\.com\/oauth|slack\.com\/(openid|oauth)/i;

  /** Identity provider behind a "Continue with …" button, or null. */
  function socialProvider(el) {
    const b = el.closest('button, a, [role=button], [role=link], [data-provider]');
    if (!b) return null;
    const alt = [...b.querySelectorAll('img[alt], svg title')].map((i) => i.alt || i.textContent || '').join(' ');
    const text = `${b.innerText || ''} ${b.getAttribute('aria-label') || ''} ${b.title || ''} ${alt}`.replace(/\s+/g, ' ').trim().slice(0, 200);
    const href = b.getAttribute('href') || b.getAttribute('formaction') || '';
    const meta = `${b.id} ${typeof b.className === 'string' ? b.className : ''} ${b.getAttribute('data-provider') || ''} ${b.name || ''} ${b.value || ''} ${href}`.slice(0, 500);
    if (text.length > 80) return null; // a paragraph, not a button
    for (const [name, re] of PROVIDERS) {
      if (re.test(href) && OAUTH_HREF.test(href)) return name;
      if (re.test(text) && (SOCIAL_VERB.test(text) || text.length <= 16)) return name;
      if (re.test(meta) && SOCIAL_META.test(meta)) return name;
    }
    return null;
  }

  // After a social click: tell the worker, and report when the button goes away (the
  // site signed the user in without leaving the page, e.g. Google's FedCM prompt).
  let socialWatch = null;
  function socialClicked(provider, button) {
    send({ type: 'social-click', provider });
    clearInterval(socialWatch);
    let n = 0;
    socialWatch = setInterval(() => {
      if (++n > 90) { clearInterval(socialWatch); return; }
      if (!button.isConnected || !shown(button)) { clearInterval(socialWatch); send({ type: 'social-done' }); }
    }, 1000);
  }
  function shown(el) {
    const r = el.getBoundingClientRect();
    if (r.width < 4 || r.height < 4) return false;
    const st = getComputedStyle(el);
    return st.visibility !== 'hidden' && st.display !== 'none' && Number(st.opacity) > 0.1;
  }
  /** Clicks this page's "Continue with `provider`" button. */
  function clickSocial(provider) {
    const b = [...document.querySelectorAll('button, a, [role=button], [role=link], [data-provider]')]
      .find((el) => shown(el) && socialProvider(el) === provider);
    if (!b) return false;
    b.click();
    return true;
  }

  async function showSaveBar() {
    const r = await send({ type: 'pending-save' });
    if (!r?.ok || !r.data) return;
    mount();
    root.querySelector('.bar')?.remove();
    const bar = el('div', 'bar');
    const head = el('div', 'head bar-head');
    head.append(el('div', 'logo'), document.createTextNode('OpenPassword'));
    bar.append(head);
    const d = r.data;
    const p = el('p', null, d.kind === 'social' ? T.saveSocial(d.site, d.provider) : d.status === 'changed' ? T.saveChanged(d.title) : T.saveNew(d.username));
    const row = el('div', 'row');
    const no = el('button', 'b', T.notNow);
    const decide = (extra) => trusted(async (e) => {
      for (const b of row.querySelectorAll('button')) b.disabled = true;
      const res = await send({ type: 'save-decision', save: true, ...extra });
      p.textContent = res?.ok ? `✓ ${T.saved}` : T.error;
      row.remove();
      setTimeout(() => bar.remove(), 1800);
    });
    const yes = el('button', 'b p', d.status === 'changed' ? T.update : T.save);
    no.addEventListener('click', trusted(() => { bar.remove(); send({ type: 'save-decision', save: false }); }));
    yes.addEventListener('click', decide({}));
    if (d.status === 'changed') {
      // Same username, new password: replace it, or keep both (another account).
      const asNew = el('button', 'b', T.saveAsNew);
      asNew.addEventListener('click', decide({ asNew: true }));
      row.append(asNew);
    }
    row.prepend(no);
    row.append(yes);
    bar.append(p, row);
    root.appendChild(bar);
    setTimeout(() => bar.isConnected && bar.remove(), 60000);
  }
  if (isTop) setTimeout(showSaveBar, 600);
})();
