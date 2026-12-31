// Toolbar popup: connection state, pairing, and the logins for the current site.

const es = (navigator.language || 'es').startsWith('es');
const T = es ? {
  notInstalled: 'OpenPassword no está conectado',
  notInstalledText: 'Instala la app de escritorio de OpenPassword y activa «Integración con el navegador» en Ajustes. Después vuelve a abrir esta ventana.',
  notRunning: 'OpenPassword no está abierto', notRunningText: 'Abre la app de escritorio para usar tus contraseñas.', open: 'Abrir OpenPassword',
  pair: 'Conectar con OpenPassword', pairText: 'Vincula esta extensión con la app de escritorio. Te pediremos confirmar un código en la app.',
  pairStart: 'Conectar', pairWait: 'Comprueba que la app muestra este mismo código y pulsa «Permitir»:',
  pairDenied: 'La conexión fue rechazada o caducó.', pairLocked: 'Desbloquea OpenPassword para conectar la extensión.',
  locked: 'OpenPassword está bloqueado', lockedText: 'Desbloquéalo en la app para rellenar contraseñas.', unlock: 'Desbloquear',
  empty: 'Aún no hay bóveda', emptyText: 'Crea tu cuenta en la app de OpenPassword.',
  noSite: 'Abre una página web para ver sus inicios de sesión.', none: 'No hay inicios de sesión guardados para este sitio.',
  fill: 'Rellenar', copyUser: 'Copiar usuario', copyPass: 'Copiar contraseña', copyTotp: 'Copiar código 2FA',
  copied: 'Copiado', copiedSecret: 'Copiado · se borrará del portapapeles automáticamente', generate: 'Generar', newPassword: 'Contraseña segura', disconnect: 'Desconectar', disconnectQ: '¿Desconectar esta extensión de OpenPassword?',
  error: 'Algo salió mal', retry: 'Reintentar', shortcut: 'Atajo: Ctrl+Shift+L', fillFailed: 'No se encontraron campos de inicio de sesión en la página.',
  generator: 'Generador de contraseñas', copy: 'Copiar', fillPw: 'Rellenar', type: 'Tipo', random: 'Contraseña aleatoria', pin: 'PIN',
  chars: 'Caracteres', digits: 'Números', numbers: 'Dígitos', symbols: 'Símbolos', noPwField: 'No hay un campo de contraseña en esta página.',
  logins: 'Inicios de sesión', options: 'Opciones', by: 'por CloudBird Technologies', signIn: 'Entrar', withProvider: (p) => `Con ${p}`,
} : {
  notInstalled: 'OpenPassword is not connected',
  notInstalledText: 'Install the OpenPassword desktop app and enable “Browser integration” in Settings. Then open this window again.',
  notRunning: 'OpenPassword is not open', notRunningText: 'Open the desktop app to use your passwords.', open: 'Open OpenPassword',
  pair: 'Connect to OpenPassword', pairText: 'Link this extension with the desktop app. You will confirm a code in the app.',
  pairStart: 'Connect', pairWait: 'Check that the app shows this same code and click “Allow”:',
  pairDenied: 'The connection was rejected or expired.', pairLocked: 'Unlock OpenPassword to connect the extension.',
  locked: 'OpenPassword is locked', lockedText: 'Unlock it in the app to fill passwords.', unlock: 'Unlock',
  empty: 'No vault yet', emptyText: 'Create your account in the OpenPassword app.',
  noSite: 'Open a web page to see its logins.', none: 'No saved logins for this site.',
  fill: 'Fill', copyUser: 'Copy username', copyPass: 'Copy password', copyTotp: 'Copy 2FA code',
  copied: 'Copied', copiedSecret: 'Copied · it will be cleared from the clipboard automatically', generate: 'Generate', newPassword: 'Strong password', disconnect: 'Disconnect', disconnectQ: 'Disconnect this extension from OpenPassword?',
  error: 'Something went wrong', retry: 'Retry', shortcut: 'Shortcut: Ctrl+Shift+L', fillFailed: 'No login fields were found on the page.',
  generator: 'Password generator', copy: 'Copy', fillPw: 'Fill', type: 'Type', random: 'Random password', pin: 'PIN',
  chars: 'Characters', digits: 'Numbers', numbers: 'Digits', symbols: 'Symbols', noPwField: 'There is no password field on this page.',
  logins: 'Logins', options: 'Options', by: 'by CloudBird Technologies', signIn: 'Sign in', withProvider: (p) => `With ${p}`,
};
document.documentElement.lang = es ? 'es' : 'en';

const view = document.getElementById('view');
const menuBtn = document.getElementById('menu');

const send = (msg) => new Promise((resolve) => {
  chrome.runtime.sendMessage(msg, (r) => resolve(chrome.runtime.lastError ? { ok: false, code: 'internal' } : r));
});

function h(tag, attrs = {}, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === 'onclick') e.addEventListener('click', v);
    else if (k === 'class') e.className = v;
    else if (v !== undefined && v !== null && v !== false) e.setAttribute(k, v === true ? '' : v);
  }
  for (const c of children.flat()) if (c !== null && c !== undefined && c !== false) e.append(c);
  return e;
}
const show = (...nodes) => view.replaceChildren(...nodes);

// Static SVG icons (lucide-style); constant strings, never page data.
const ICONS = {
  user: '<circle cx="12" cy="8" r="4"/><path d="M4 21v-1a6 6 0 0 1 6-6h4a6 6 0 0 1 6 6v1"/>',
  key: '<circle cx="7.5" cy="15.5" r="4.5"/><path d="m10.7 12.3 9.8-9.8M17 6l3 3M14 9l2 2"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  refresh: '<path d="M21 12a9 9 0 1 1-3-6.7L21 8"/><path d="M21 3v5h-5"/>',
  copy: '<rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15V5a2 2 0 0 1 2-2h10"/>',
  chevron: '<path d="m6 9 6 6 6-6"/>',
  sparkle: '<path d="M12 3v4M12 17v4M3 12h4M17 12h4M6.3 6.3l2.5 2.5M15.2 15.2l2.5 2.5M6.3 17.7l2.5-2.5M15.2 8.8l2.5-2.5"/>',
};
function icon(name) {
  const span = document.createElement('span');
  span.className = 'svg';
  span.innerHTML = `<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICONS[name]}</svg>`;
  return span;
}

// While the app is closed or locked, re-check every 2 s (for up to 3 minutes) so the
// popup updates by itself once the user opens or unlocks OpenPassword.
let watchTimer = null, watchUntil = 0;
function watch(on) {
  clearTimeout(watchTimer);
  if (!on) { watchUntil = 0; return; }
  if (!watchUntil) watchUntil = Date.now() + 180_000;
  if (Date.now() < watchUntil) watchTimer = setTimeout(() => render(true), 2000);
}

function toast(text) {
  document.querySelector('.toast')?.remove();
  const t = h('div', { class: 'toast' }, text);
  document.body.append(t);
  setTimeout(() => t.remove(), 2200);
}

async function copy(text) {
  await navigator.clipboard.writeText(text);
  toast(T.copied);
}

function message(title, text, action) {
  show(h('h2', {}, title), h('p', {}, text), action || '');
}

// ------------------------------------------------------------ views

let lastKey = '';
async function render(quiet = false) {
  const r = await send({ type: 'state' });
  // Background re-checks only repaint when something changed (keeps focus/selection).
  const key = r?.ok ? `${r.data.state}|${r.data.paired}|${r.data.logins.map((l) => l.id).join()}` : 'err';
  watch(r?.ok && ['not_running', 'locked', 'empty'].includes(r.data.state));
  if (quiet && key === lastKey) return;
  lastKey = key;
  menuBtn.hidden = true;
  if (!r?.ok) {
    message(T.error, r?.code || '', h('button', { class: 'btn block', onclick: render }, T.retry));
    return;
  }
  const s = r.data;
  document.getElementById('site').textContent = s.url ? new URL(s.url).hostname : '';
  if (s.state === 'not_installed') return message(T.notInstalled, T.notInstalledText);
  if (s.state === 'not_running') return message(T.notRunning, T.notRunningText, launchButton());
  if (!s.paired) return pairView(s);
  menuBtn.hidden = false;
  if (s.state === 'empty') return message(T.empty, T.emptyText, launchButton(T.open));
  if (s.state === 'locked') return message(T.locked, T.lockedText, launchButton(T.unlock));
  return loginsView(s);
}

function launchButton(label = T.open) {
  return h('button', {
    class: 'btn primary block',
    onclick: async (e) => { e.currentTarget.disabled = true; await send({ type: 'launch' }); setTimeout(() => render(true), 1500); },
  }, label);
}

function pairView(s) {
  const err = h('p', { class: 'err', hidden: true });
  const start = h('button', { class: 'btn primary block', onclick: doPair }, T.pairStart);
  show(h('h2', {}, T.pair), h('p', {}, s.state === 'locked' ? T.pairLocked : T.pairText), start, err);
  if (s.state !== 'unlocked') start.disabled = true;

  async function doPair() {
    start.disabled = true;
    err.hidden = true;
    const r = await send({ type: 'pair' });
    if (r?.ok) return render();
    err.textContent = r?.code === 'locked' ? T.pairLocked : T.pairDenied;
    err.hidden = false;
    start.disabled = false;
    view.querySelector('.code')?.remove();
    view.querySelector('.wait')?.remove();
  }
}

chrome.runtime.onMessage.addListener((msg, sender) => {
  if (sender.id !== chrome.runtime.id || msg.type !== 'pair-code' || typeof msg.code !== 'string') return;
  view.querySelector('.code')?.remove();
  view.querySelector('.wait')?.remove();
  const btn = view.querySelector('.btn.primary');
  const wait = h('p', { class: 'wait' }, T.pairWait);
  const code = h('div', { class: 'code' }, msg.code);
  if (btn) btn.before(wait, code); else view.append(wait, code);
});

function loginsView(s) {
  const nodes = [];
  if (!s.url) nodes.push(h('p', { class: 'empty' }, T.noSite));
  else if (!s.logins.length) nodes.push(h('p', { class: 'empty' }, T.none));
  else {
    nodes.push(h('div', { class: 'section' }, T.logins));
    nodes.push(h('div', { class: 'list' }, s.logins.map(loginRow)));
  }
  nodes.push(generatorCard(!!s.url));
  nodes.push(h('div', { class: 'footer' }, h('span', { class: 'small' }, T.shortcut), h('span', { class: 'small' }, T.by)));
  show(...nodes);
}

// ------------------------------------------------------------ password generator

const GEN_DEFAULTS = { kind: 'random', length: 20, digits: true, symbols: true, open: false };

/** Password with digits and symbols coloured; built from text nodes only. */
function colored(pw) {
  const out = h('output', { class: 'pw' });
  for (const ch of pw) out.append(h('span', { class: /\d/.test(ch) ? 'dg' : /[^\p{L}]/u.test(ch) ? 'sy' : undefined }, ch));
  return out;
}

function toggle(label, checked, onchange) {
  const input = h('input', { type: 'checkbox', role: 'switch', checked });
  input.addEventListener('change', () => onchange(input.checked));
  return h('label', { class: 'opt' }, h('span', {}, label), h('span', { class: 'switch' }, input, h('span', { class: 'knob' })));
}

function generatorCard(canFill) {
  const card = h('section', { class: 'card gen' });
  let opts = { ...GEN_DEFAULTS };
  let generated = '';
  const out = h('div', { class: 'pw-box' }, colored('••••••••••••••••••••'));
  const strength = h('div', { class: 'meter' }, h('span'));
  const optsBox = h('div', { class: 'opts' });
  const chevron = h('button', { class: 'icon chev', title: T.options, 'aria-expanded': 'false' }, icon('chevron'));

  const save = () => chrome.storage.local.set({ generator: opts });
  const regen = async () => {
    const r = await send({ type: 'generate', options: opts });
    if (!r?.ok) return;
    generated = r.data;
    out.replaceChildren(colored(generated));
    // Rough strength bar: bits = length × log2(pool).
    const pool = opts.kind === 'pin' ? 10 : 52 + (opts.digits ? 10 : 0) + (opts.symbols ? 25 : 0);
    const bits = generated.length * Math.log2(pool);
    const bar = strength.firstChild;
    bar.style.width = `${Math.min(100, (bits / 128) * 100)}%`;
    bar.className = bits >= 80 ? 'ok' : bits >= 50 ? 'mid' : 'low';
  };

  function renderOpts() {
    const pin = opts.kind === 'pin';
    const min = pin ? 4 : 8, max = pin ? 12 : 64;
    opts.length = Math.min(max, Math.max(min, opts.length));
    const num = h('input', { type: 'number', min, max, value: opts.length, class: 'num' });
    const range = h('input', { type: 'range', min, max, value: opts.length });
    const setLen = (v, from) => {
      const n = Math.min(max, Math.max(min, parseInt(v, 10) || min));
      opts.length = n;
      if (from !== range) range.value = n;
      if (from !== num) num.value = n;
      save(); regen();
    };
    range.addEventListener('input', () => setLen(range.value, range));
    num.addEventListener('change', () => setLen(num.value, num));
    const kind = h('select', {}, h('option', { value: 'random' }, T.random), h('option', { value: 'pin' }, T.pin));
    kind.value = opts.kind;
    kind.addEventListener('change', () => { opts.kind = kind.value; opts.length = kind.value === 'pin' ? 6 : 20; save(); renderOpts(); regen(); });
    optsBox.replaceChildren(
      h('label', { class: 'opt' }, h('span', {}, T.type), kind),
      h('div', { class: 'opt' }, h('span', {}, T.chars), h('div', { class: 'len' }, range, num)),
      pin ? '' : toggle(T.digits, opts.digits, (v) => { opts.digits = v; save(); regen(); }),
      pin ? '' : toggle(T.symbols, opts.symbols, (v) => { opts.symbols = v; save(); regen(); }),
    );
  }

  const setOpen = (open) => {
    opts.open = open;
    optsBox.hidden = !open;
    chevron.setAttribute('aria-expanded', String(open));
    chevron.classList.toggle('up', open);
  };
  chevron.addEventListener('click', () => { setOpen(!opts.open); save(); });

  const fillBtn = h('button', {
    class: 'btn primary sm',
    disabled: !canFill,
    onclick: async () => {
      if (!generated) return;
      const r = await send({ type: 'fill-password', password: generated });
      if (r?.ok) window.close(); else toast(T.noPwField);
    },
  }, T.fillPw);

  card.append(
    h('div', { class: 'card-head' }, h('span', { class: 'card-title' }, icon('sparkle'), T.generator), chevron),
    h('div', { class: 'gen-actions' },
      h('button', { class: 'btn sm', onclick: async () => { if (!generated) await regen(); if (generated) copy(generated); } }, icon('copy'), T.copy),
      h('button', { class: 'icon', title: T.generate, onclick: regen }, icon('refresh')),
      h('span', { class: 'grow' }),
      fillBtn),
    out, strength, optsBox);

  chrome.storage.local.get('generator').then(({ generator }) => {
    opts = { ...GEN_DEFAULTS, ...(generator && typeof generator === 'object' ? generator : {}) };
    renderOpts();
    setOpen(!!opts.open);
    regen();
  });
  return card;
}

/** First letter of the title (or username) for the avatar; IP titles have none. */
function initial(l) {
  const m = `${l.title || ''} ${l.username || ''}`.match(/\p{L}/u);
  return m ? m[0].toUpperCase() : '•';
}

function loginRow(l) {
  const act = (field) => async (e) => {
    e.stopPropagation();
    const r = await send({ type: 'copy', item: l.id, field });
    toast(r?.ok ? T.copiedSecret : T.error);
  };
  const sub = l.social ? [T.withProvider(l.social), l.username].filter(Boolean).join(' · ') : l.username || l.vault || '';
  return h('div', { class: 'login' },
    h('div', { class: l.social ? 'av social' : 'av' }, l.social ? l.social[0] : initial(l)),
    h('div', { class: 'grow' }, h('div', { class: 't' }, l.title), h('div', { class: 's' }, sub)),
    h('div', { class: 'acts' },
      l.username ? h('button', { class: 'icon', title: T.copyUser, onclick: act('username') }, icon('user')) : null,
      l.social ? null : h('button', { class: 'icon', title: T.copyPass, onclick: act('password') }, icon('key')),
      l.hasTotp ? h('button', { class: 'icon', title: T.copyTotp, onclick: act('totp') }, icon('clock')) : null),
    h('button', {
      class: 'fill',
      onclick: async () => {
        const r = await send({ type: 'fill', item: l.id, social: l.social });
        if (r?.ok) window.close(); else toast(T.fillFailed);
      },
    }, l.social ? T.signIn : T.fill));
}

menuBtn.title = T.disconnect;
menuBtn.addEventListener('click', async () => {
  if (!confirm(T.disconnectQ)) return;
  await send({ type: 'unpair' });
  render();
});

render();
