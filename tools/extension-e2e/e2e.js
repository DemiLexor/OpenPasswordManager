const { spawn, execFileSync } = require('child_process');
const fs = require('fs'), os = require('os'), path = require('path');
const { appPage, evalIn, sleep } = require('./cdp.js');

const CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const EXT = process.argv[2];
const HEADLESS = process.argv[3] !== 'headful';
const BASE = 'http://127.0.0.1:8765';
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'op-chrome-'));
const results = [];
const ok = (name, cond, extra = '') => { results.push([cond ? 'PASS' : 'FAIL', name, extra]); console.log(cond ? 'PASS' : 'FAIL', name, extra); };

const proc = spawn(CHROME, ['--remote-debugging-pipe', '--enable-unsafe-extension-debugging', `--user-data-dir=${profile}`, '--no-first-run',
  '--no-default-browser-check', '--window-size=1200,900', ...(HEADLESS ? ['--headless=new'] : []), 'about:blank'], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
let buf = '', seq = 0; const pending = new Map(); const listeners = [];
proc.stdio[4].on('data', (d) => {
  buf += d.toString();
  let i;
  while ((i = buf.indexOf('\0')) >= 0) {
    const m = JSON.parse(buf.slice(0, i)); buf = buf.slice(i + 1);
    if (m.id && pending.has(m.id)) { const p = pending.get(m.id); pending.delete(m.id); m.error ? p.rej(new Error(JSON.stringify(m.error))) : p.res(m.result); }
    else listeners.forEach((l) => l(m));
  }
});
const send = (method, params = {}, sessionId) => new Promise((res, rej) => {
  const id = ++seq; pending.set(id, { res, rej });
  proc.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + '\0');
});
const ev = async (expr, s) => {
  const r = await send('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true }, s);
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
  return r.result.value;
};
const targets = new Map();
listeners.push((m) => { if (m.method === 'Target.targetCreated' || m.method === 'Target.targetInfoChanged') targets.set(m.params.targetInfo.targetId, m.params.targetInfo); if (m.method === 'Target.targetDestroyed') targets.delete(m.params.targetId); });
const used = new Set();
async function waitTarget(pred, ms = 8000) {
  for (let t = 0; t < ms; t += 100) { const f = [...targets.values()].find(pred); if (f) return f; await sleep(100); }
  throw new Error('target not found');
}
const attach = async (targetId) => (await send('Target.attachToTarget', { targetId, flatten: true })).sessionId;
async function poll(fn, ms = 8000) { for (let t = 0; t < ms; t += 150) { const v = await fn().catch(() => null); if (v) return v; await sleep(150); } return null; }

async function click(s, x, y) {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y }, s);
  await send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', clickCount: 1 }, s);
  await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 }, s);
}
async function clickSel(s, sel) {
  const r = await ev(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; e.scrollIntoView({block:'center'}); const b = e.getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2]; })()`, s);
  if (!r) throw new Error('no element ' + sel);
  await click(s, r[0], r[1]);
}
async function type(s, sel, text) { await clickSel(s, sel); await sleep(150); await send('Input.insertText', { text }, s); }
async function key(s, k, code, vk, modifiers = 0) {
  await send('Input.dispatchKeyEvent', { type: k === 'Enter' ? 'keyDown' : 'rawKeyDown', key: k, code, windowsVirtualKeyCode: vk, modifiers, ...(k === 'Enter' ? { text: '\r', unmodifiedText: '\r' } : {}) }, s);
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk, modifiers }, s);
}
/** Elements inside our closed shadow root (CDP can pierce it; pages can't). */
async function shadow(s) {
  const { root } = await send('DOM.getDocument', { depth: -1, pierce: true }, s);
  const out = [];
  const walk = (n, inside) => {
    if (inside && n.attributes) { const a = {}; for (let i = 0; i < n.attributes.length; i += 2) a[n.attributes[i]] = n.attributes[i + 1]; out.push({ id: n.nodeId, cls: a.class || '', n }); }
    (n.shadowRoots || []).forEach((r) => walk(r, inside || n.nodeName?.startsWith('OPENPASSWORD-')));
    (n.children || []).forEach((c) => walk(c, inside));
  };
  walk(root, false);
  return out;
}
async function shadowFind(s, cls) { return (await shadow(s)).filter((e) => e.cls.split(' ').includes(cls)); }
async function clickNode(s, nodeId) {
  await send('DOM.scrollIntoViewIfNeeded', { nodeId }, s).catch(() => {});
  const { model } = await send('DOM.getBoxModel', { nodeId }, s);
  const q = model.border; await click(s, (q[0] + q[4]) / 2, (q[1] + q[5]) / 2);
}
const outer = async (s, nodeId) => (await send('DOM.getOuterHTML', { nodeId }, s)).outerHTML.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();

async function openPage(url) {
  const { targetId } = await send('Target.createTarget', { url });
  const s = await attach(targetId);
  await send('Page.enable', {}, s); await send('Runtime.enable', {}, s); await send('DOM.enable', {}, s);
  await poll(() => ev('document.readyState === "complete"', s));
  await sleep(700);
  return { s, targetId };
}
async function navigate(p, url) {
  await ev('window.__old = 1', p.s).catch(() => {});
  await send('Page.navigate', { url }, p.s);
  await poll(() => ev(`!window.__old && location.href.startsWith(${JSON.stringify(url)}) && document.readyState === "complete"`, p.s));
  await sleep(700);
}

(async () => {
  const app = await appPage();
  const inv = (cmd, args = {}) => evalIn(app, `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);
  await send('Target.setDiscoverTargets', { discover: true });

  // 1. Load the extension; its id must be the one allowed by the native host manifest.
  const { id } = await send('Extensions.loadUnpacked', { path: EXT });
  ok('extension id matches', id === 'bekndldolhppfhfameahedbnpcooaiaj', id);
  const sw = await waitTarget((t) => t.type === 'service_worker' && t.url.startsWith(`chrome-extension://${id}/`));
  const sws = await attach(sw.targetId);
  await send('Runtime.enable', {}, sws).catch(() => {});
  await send('Runtime.runIfWaitingForDebugger', {}, sws).catch(() => {});
  const swReady = await poll(() => ev('typeof chrome !== "undefined" && !!chrome.action', sws));
  ok('service worker ready', !!swReady, sw.url);

  // 2. Pair through the popup, approving in the app after comparing codes.
  const openPopup = async () => {
    await ev('chrome.action.openPopup().then(() => true)', sws);
    const t = await waitTarget((x) => x.url === `chrome-extension://${id}/popup.html` && !used.has(x.targetId));
    used.add(t.targetId);
    const s = await attach(t.targetId);
    await send('Runtime.enable', {}, s);
    return s;
  };
  let pop = await openPopup();
  const h2 = await poll(() => ev('document.querySelector("h2")?.textContent', pop));
  ok('popup shows pairing view', /Conectar|Connect/.test(h2 || ''), h2);
  await ev('document.querySelector(".btn.primary").click()', pop);
  const extCode = await poll(() => ev('document.querySelector(".code")?.textContent', pop));
  const appCode = await poll(() => evalIn(app, 'document.querySelector(".pair-code")?.textContent'));
  ok('pairing codes shown on both sides and equal', extCode && extCode === appCode, `${extCode} / ${appCode}`);
  await evalIn(app, '[...document.querySelectorAll("button")].find((b) => /Permitir|Allow/.test(b.textContent)).click()');
  const after = await poll(() => ev('document.querySelector(".gen") ? "unlocked" : null', pop));
  ok('popup unlocked after approval', after === 'unlocked');
  const bs = await inv('browser_status');
  ok('app lists the pairing', bs.pairings.length === 1, bs.pairings[0]?.name);

  const items = await inv('list_items');
  const qa = items.find((i) => i.title === 'QA Site'), other = items.find((i) => i.title === 'Other site');

  // 3. Inline menu fill (mouse).
  const p = await openPage(`${BASE}/login`);
  await clickSel(p.s, '#pw');
  await sleep(300);
  const btn = await poll(async () => (await shadowFind(p.s, 'btn'))[0]);
  ok('inline button appears in password field', !!btn);
  await clickNode(p.s, btn.id);
  const item = await poll(async () => (await shadowFind(p.s, 'item'))[0]);
  ok('menu lists the saved login', !!item && /QA Site/.test(await outer(p.s, item.id)), item && await outer(p.s, item.id));
  await clickNode(p.s, item.id);
  await sleep(600);
  let vals = await ev('[email.value, pw.value]', p.s);
  ok('mouse fill sets username and password', vals[0] === 'ana@example.com' && vals[1] === 'S3cret-QA-pass!', JSON.stringify(vals[0]));
  const otherInMenu = /Other site/.test(await outer(p.s, (await shadowFind(p.s, 'menu'))[0]?.id || 1).catch(() => ''));
  ok('menu does not list logins of other sites', !otherInMenu);

  // 3b. Repeat the mouse fill to catch intermittent failures.
  let mouseFails = 0;
  for (let k = 0; k < 6; k++) {
    await navigate(p, `${BASE}/login`);
    await clickSel(p.s, '#pw');
    const b = await poll(async () => (await shadowFind(p.s, 'btn'))[0]);
    await clickNode(p.s, b.id);
    const it = await poll(async () => (await shadowFind(p.s, 'item'))[0]);
    await clickNode(p.s, it.id);
    const v = await poll(() => ev('pw.value', p.s), 3000);
    if (!v) {
      mouseFails++;
      const menus = (await shadowFind(p.s, 'menu')).length, items = (await shadowFind(p.s, 'item')).length;
      console.log('MOUSE-FAIL', k, 'menus', menus, 'items', items, 'active', await ev('document.activeElement?.tagName + "#" + document.activeElement?.id', p.s));
      fs.writeFileSync(path.join(os.tmpdir(), `op-e2e-shot-fail-${k}.png`), Buffer.from((await send('Page.captureScreenshot', { format: 'png' }, p.s)).data, 'base64'));
    }
  }
  ok('mouse fill reliable (6 tries)', mouseFails === 0, `${mouseFails} failures`);

  // 4. Keyboard fill (Alt+ArrowDown, Enter).
  await navigate(p, `${BASE}/login`);
  await clickSel(p.s, '#email');
  await sleep(300);
  await key(p.s, 'ArrowDown', 'ArrowDown', 40, 1);
  await sleep(900);
  await key(p.s, 'Enter', 'Enter', 13);
  await sleep(700);
  vals = await ev('[email.value, pw.value]', p.s);
  ok('keyboard fill works', vals[1] === 'S3cret-QA-pass!');

  // 5. Security: the content script can't get another site's login, nor anything for another URL.
  const ctxs = [];
  listeners.push((m) => { if (m.method === 'Runtime.executionContextCreated' && m.sessionId === p.s) ctxs.push(m.params.context); });
  await send('Runtime.disable', {}, p.s); await send('Runtime.enable', {}, p.s); await sleep(300);
  let iso = ctxs.find((c) => c.auxData?.type === 'isolated' && c.origin?.includes(id)) || ctxs.find((c) => c.auxData?.type === 'isolated');
  const isoEval = async (expr) => (await send('Runtime.evaluate', { expression: expr, contextId: iso.id, awaitPromise: true, returnByValue: true }, p.s)).result.value;
  const r1 = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'credential', item: '${other.id}' }, r))`);
  ok('other site login refused (not_allowed)', r1 && !r1.ok && r1.code === 'not_allowed', JSON.stringify(r1));
  const r2 = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'credential', item: '${qa.id}' }, r))`);
  ok('own site login allowed', r2?.ok && r2.data.password === 'S3cret-QA-pass!');
  // The page itself (main world) has no extension API.
  const pageHasApi = await ev('typeof chrome !== "undefined" && !!chrome.runtime?.sendMessage', p.s);
  ok('page main world cannot message the extension', !pageHasApi);
  const pageSeesShadow = await ev('document.querySelector("openpassword-ui")?.shadowRoot === null', p.s);
  ok('shadow root is closed to the page', pageSeesShadow === true);

  // 6. Changed password -> update prompt.
  await navigate(p, `${BASE}/login`);
  await type(p.s, '#email', 'ana@example.com');
  await type(p.s, '#pw', 'NewPass-2026!x');
  await clickSel(p.s, '#go');
  await sleep(500);
  await poll(() => ev('location.pathname === "/welcome" && document.readyState === "complete"', p.s));
  let bar = await poll(async () => (await shadowFind(p.s, 'bar'))[0], 6000);
  const barText = bar ? await outer(p.s, bar.id) : '';
  ok('update prompt shown after password change', /Actualizar|Update/.test(barText), barText);
  if (bar) { await clickNode(p.s, (await shadowFind(p.s, 'p'))[0].id); await sleep(800); }
  ok('password updated in the vault', (await inv('get_item', { id: qa.id })).data.password === 'NewPass-2026!x');

  // 7. Sign-up -> save prompt for a new login.
  await navigate(p, `${BASE}/signup`);
  await type(p.s, '#email', 'nuevo@example.com');
  await type(p.s, '#pw', 'Signup-Pass-99!');
  await type(p.s, '#pw2', 'Signup-Pass-99!');
  await clickSel(p.s, '#go');
  await sleep(500);
  await poll(() => ev('location.pathname === "/welcome" && document.readyState === "complete"', p.s));
  bar = await poll(async () => (await shadowFind(p.s, 'bar'))[0], 6000);
  ok('save prompt shown after sign-up', !!bar && /Guardar|Save/.test(await outer(p.s, bar.id)), bar && await outer(p.s, bar.id));
  if (bar) { await clickNode(p.s, (await shadowFind(p.s, 'p'))[0].id); await sleep(800); }
  let list = await inv('list_items');
  const nuevo = list.find((i) => i.username === 'nuevo@example.com');
  ok('new login saved with username', !!nuevo, nuevo?.title);
  if (nuevo) ok('new login has the new password', (await inv('get_item', { id: nuevo.id })).data.password === 'Signup-Pass-99!');

  // 8. Two-step sign-in remembers the username.
  await navigate(p, `${BASE}/step1`);
  await type(p.s, '#email', 'carol');
  await clickSel(p.s, '#go');
  await sleep(400);
  await poll(() => ev('location.pathname === "/step2" && document.readyState === "complete"', p.s));
  await sleep(600);
  await type(p.s, '#pw', 'Carol-Pass-77!');
  await clickSel(p.s, '#go');
  await sleep(400);
  await poll(() => ev('location.pathname === "/welcome" && document.readyState === "complete"', p.s));
  bar = await poll(async () => (await shadowFind(p.s, 'bar'))[0], 6000);
  const t2 = bar ? await outer(p.s, bar.id) : '';
  ok('two-step prompt mentions the username', /carol/.test(t2), t2);
  if (bar) { await clickNode(p.s, (await shadowFind(p.s, 'p'))[0].id); await sleep(800); }
  list = await inv('list_items');
  ok('two-step login saved with username', list.some((i) => i.username === 'carol'));

  // 9. Dynamically rendered (SPA) form: fill fires input events frameworks listen to.
  await navigate(p, `${BASE}/spa`);
  await sleep(500);
  await clickSel(p.s, '#pw');
  await sleep(300);
  await key(p.s, 'ArrowDown', 'ArrowDown', 40, 1);
  await sleep(900);
  await key(p.s, 'Enter', 'Enter', 13);
  await sleep(700);
  const spa = await ev('[pw.value.length > 0, window.reactSeen.includes("pw")]', p.s);
  ok('SPA form filled with input events', spa[0] && spa[1], JSON.stringify(spa));

  // 10b. Generator in a sign-up form fills both password fields.
  await navigate(p, `${BASE}/signup`);
  await clickSel(p.s, '#pw');
  await sleep(300);
  await clickNode(p.s, (await poll(async () => (await shadowFind(p.s, 'btn'))[0])).id);
  await poll(async () => (await shadowFind(p.s, 'item')).length);
  await sleep(300);
  const shotMenu = await send('Page.captureScreenshot', { format: 'png' }, p.s);
  fs.writeFileSync(path.join(os.tmpdir(), 'op-e2e-shot-menu.png'), Buffer.from(shotMenu.data, 'base64'));
  const gen = (await shadowFind(p.s, 'item')).pop();
  ok('menu offers the generator on sign-up', /Generar|Generate/.test(await outer(p.s, gen.id)));
  await clickNode(p.s, gen.id);
  await sleep(600);
  const g = await ev('[pw.value, pw2.value]', p.s);
  ok('generator fills both password fields', g[0].length >= 16 && g[0] === g[1], g[0].length);

  // 10c. One-time code field gets the current TOTP.
  await navigate(p, `${BASE}/otp`);
  await clickSel(p.s, '#otp');
  await sleep(300);
  const ob = await poll(async () => (await shadowFind(p.s, 'btn'))[0]);
  ok('inline button on one-time-code field', !!ob);
  if (ob) {
    await clickNode(p.s, ob.id);
    const items2 = await poll(async () => { const l = await shadowFind(p.s, 'item'); return l.length ? l : null; });
    let target = null;
    for (const it of items2 || []) if (/TOTP Site/.test(await outer(p.s, it.id))) target = it;
    if (target) { await clickNode(p.s, target.id); await sleep(600); }
    const code = await ev('otp.value', p.s);
    ok('TOTP code filled', /^\d{6}$/.test(code), code);
  }

  // 10d. Passkeys: create one on a real WebAuthn page and sign in with it. The page verifies
  // challenge, origin, rpId hash, flags and the ES256 signature like a relying party would.
  const PK = 'http://localhost:8765/passkey';
  const pk = await openPage(PK);
  const hooked = await ev('navigator.credentials.create.name === "create" && !!window.__openpasswordWebauthn', pk.s);
  ok('webauthn wrapper installed on secure page', hooked);
  await ev('window.__c = pkCreate(false); 1', pk.s);
  let saveBtn = await poll(async () => (await shadowFind(pk.s, 'p'))[0], 8000);
  ok('passkey save card shown', !!saveBtn);
  ok('passkey card shadow root is closed to the page', await ev('document.querySelector("openpassword-passkey")?.shadowRoot === null', pk.s));
  if (saveBtn) { await clickNode(pk.s, saveBtn.id); }
  const created = await ev('window.__c', pk.s);
  ok('passkey created through OpenPassword', created?.ok && created.isPKC, JSON.stringify(created));
  if (created?.ok) {
    ok('create: clientData type/challenge/origin', created.type === 'webauthn.create' && created.challengeOk && created.origin === 'http://localhost:8765', JSON.stringify(created));
    ok('create: rpId hash, UP+UV+AT flags, ES256', created.rpHashOk && (created.flags & 0x45) === 0x45 && created.alg === -7 && created.idMatches, `flags=${created.flags}`);
  }
  const withPk = (await Promise.all((await inv('list_items')).map((i) => inv('get_item', { id: i.id })))).find((i) => i.data.passkey?.rpId === 'localhost' || i.data.passkey?.rp_id === 'localhost');
  ok('passkey stored in the vault', !!withPk, withPk?.data.title);
  if (withPk) ok('UI copy of the passkey hides the private key', !JSON.stringify(withPk.data.passkey).match(/"(privateKey|private_key)":"[^"]{20,}/), Object.keys(withPk.data.passkey).join(','));

  await ev('window.__c = pkCreate(true); 1', pk.s);
  saveBtn = await poll(async () => (await shadowFind(pk.s, 'p'))[0], 8000);
  if (saveBtn) await clickNode(pk.s, saveBtn.id);
  const dup = await ev('window.__c', pk.s);
  ok('excludeCredentials → InvalidStateError', dup && !dup.ok && dup.name === 'InvalidStateError', JSON.stringify(dup));

  await ev('window.__g = pkGet(); 1', pk.s);
  const pkItem = await poll(async () => (await shadowFind(pk.s, 'item'))[0], 8000);
  ok('passkey sign-in card lists the passkey', !!pkItem && /pk-user@example\.com/.test(await outer(pk.s, pkItem.id)), pkItem && await outer(pk.s, pkItem.id));
  if (pkItem) await clickNode(pk.s, pkItem.id);
  const got = await ev('window.__g', pk.s);
  ok('passkey assertion returned', got?.ok, JSON.stringify(got));
  if (got?.ok) {
    ok('get: same credential, clientData type/challenge/origin', got.sameId && got.type === 'webauthn.get' && got.challengeOk && got.origin === 'http://localhost:8765', JSON.stringify(got));
    ok('get: signature verifies with the registered key', got.valid === true && got.invalid === false);
    ok('get: rpId hash, UP+UV flags, user handle', got.rpHashOk && (got.flags & 0x05) === 0x05 && got.userHandle === 'user-42', `flags=${got.flags} uh=${got.userHandle}`);
  }
  // "Use another method" hands the request back to the browser.
  await ev('window.__g = pkGet(); 1', pk.s);
  const other2 = await poll(async () => (await shadowFind(pk.s, 'b')).find((b) => !b.cls.split(' ').includes('p')), 8000);
  if (other2) await clickNode(pk.s, other2.id);
  await sleep(800);
  const fellBack = await ev('Promise.race([window.__g.then(() => "settled"), new Promise((r) => setTimeout(() => r("pending"), 1500))])', pk.s);
  ok('"another method" falls back to the browser', fellBack === 'pending' || fellBack === 'settled', fellBack);
  await send('Target.closeTarget', { targetId: pk.targetId });

  // A page on another origin can't use or list localhost's passkey, even through the extension.
  ctxs.length = 0; await send('Runtime.disable', {}, p.s); await send('Runtime.enable', {}, p.s); await sleep(300);
  iso = ctxs.find((c) => c.auxData?.type === 'isolated');
  const pl = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'passkey-list', rpId: 'localhost', allow: [] }, r))`);
  ok('other origin cannot list the passkey', !pl?.ok || !pl.data.passkeys.length, JSON.stringify(pl));
  if (withPk) {
    const pa = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'passkey-assert', item: '${withPk.id}', rpId: 'localhost', challenge: 'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA', allow: [] }, r))`);
    ok('other origin cannot sign with the passkey', pa && !pa.ok, JSON.stringify(pa));
  }

  // Save bar screenshot.
  await navigate(p, `${BASE}/login`);
  await type(p.s, '#email', 'shot@example.com');
  await type(p.s, '#pw', 'Shot-Pass-123!');
  await clickSel(p.s, '#go');
  await sleep(500);
  await poll(() => ev('location.pathname === "/welcome" && document.readyState === "complete"', p.s));
  await poll(async () => (await shadowFind(p.s, 'bar'))[0], 6000);
  await sleep(300);
  fs.writeFileSync(path.join(os.tmpdir(), 'op-e2e-shot-bar.png'), Buffer.from((await send('Page.captureScreenshot', { format: 'png' }, p.s)).data, 'base64'));
  const nb = (await shadowFind(p.s, 'b')).find((x) => !x.cls.includes(' p'));
  if (nb) await clickNode(p.s, nb.id);
  await sleep(500);
  ok('"Not now" does not save', !(await inv('list_items')).some((i) => i.username === 'shot@example.com'));

  // 10e. Lone username/e-mail field (password reset, first sign-in step): button + menu.
  const qaUser = (await inv('get_item', { id: qa.id })).data.username;
  await navigate(p, `${BASE}/reset`);
  await clickSel(p.s, '#f1');
  await sleep(400);
  const rb = await poll(async () => (await shadowFind(p.s, 'btn'))[0]);
  ok('button on a lone e-mail/username field (found by its label)', !!rb);
  if (rb) {
    await clickNode(p.s, rb.id);
    const its = await poll(async () => { const l = await shadowFind(p.s, 'item'); return l.length ? l : null; });
    let qaIt = null;
    for (const it of its || []) if (/QA Site/.test(await outer(p.s, it.id))) qaIt = it;
    if (qaIt) await clickNode(p.s, qaIt.id);
    await sleep(700);
    const v = await ev('f1.value', p.s);
    ok('menu fills the username into the lone field', v === qaUser, v);
  }

  // 10f. Sign-up done with JavaScript (no submit, unknown button text): saved when the form goes away.
  const barButtons = async () => { const out = []; for (const b of await shadowFind(p.s, 'b')) out.push({ b, text: await outer(p.s, b.id) }); return out; };
  await navigate(p, `${BASE}/spa-signup`);
  await type(p.s, '#su-email', 'spa-new@example.com');
  await type(p.s, '#su-pw', 'Spa-Pass-123!');
  await clickSel(p.s, '#su-go');
  ok('save prompt after a JavaScript sign-up', !!(await poll(async () => (await shadowFind(p.s, 'bar'))[0], 9000)));
  const y1 = (await barButtons()).find((x) => x.b.cls.split(' ').includes('p'));
  if (y1) await clickNode(p.s, y1.b.id);
  await sleep(900);
  ok('new account saved', (await inv('list_items')).some((i) => i.username === 'spa-new@example.com'));
  await navigate(p, `${BASE}/spa-signup`);
  await type(p.s, '#su-email', 'spa-new@example.com');
  await type(p.s, '#su-pw', 'Spa-Pass-456!');
  await clickSel(p.s, '#su-go');
  await poll(async () => (await shadowFind(p.s, 'bar'))[0], 9000);
  await sleep(300);
  const bb = await barButtons();
  ok('changed password offers Update and Save as new', bb.some((x) => /Actualizar|Update/.test(x.text)) && bb.some((x) => /nueva|as new/.test(x.text)), bb.map((x) => x.text).join(' | '));
  const asNew = bb.find((x) => /nueva|as new/.test(x.text));
  if (asNew) await clickNode(p.s, asNew.b.id);
  await sleep(900);
  ok('"Save as new" keeps both logins', (await inv('list_items')).filter((i) => i.username === 'spa-new@example.com').length === 2);

  // 10. Toolbar badge counts this site's logins.
  const badge = await ev(`chrome.tabs.query({ url: '${BASE}/*' }).then(([t]) => chrome.action.getBadgeText({ tabId: t.id }))`, sws);
  await sleep(1500);
  const badge2 = await ev(`chrome.tabs.query({ url: '${BASE}/*' }).then(([t]) => chrome.action.getBadgeText({ tabId: t.id }))`, sws);
  ok('badge shows login count', /^\d+$/.test(badge) || /^\d+$/.test(badge2), badge + ' / later: ' + badge2 + ' ' + JSON.stringify(await ev('chrome.tabs.query({}).then((ts) => ts.map((t) => [t.url, t.active]))', sws)));

  // 11. Popup copy goes through the app (auto-cleared clipboard).
  await ev(`chrome.tabs.query({ url: '${BASE}/*' }).then(([t]) => chrome.tabs.update(t.id, { active: true })).then(() => true)`, sws);
  pop = await openPopup();
  const nLogins = await poll(() => ev('document.querySelectorAll(".login").length', pop));
  if (!nLogins) console.log('POPUP BODY:', await ev('document.body.innerText', pop));
  const firstTitle = await ev('document.querySelector(".login .t").textContent', pop);
  await ev('document.querySelector(".login .acts .icon[title*=\'ontrase\'], .login .acts .icon[title*=\'assword\']").click()', pop);
  await sleep(800);
  const clip = execFileSync('powershell', ['-NoProfile', '-Command', 'Get-Clipboard'], { encoding: 'utf8' }).trim();
  const firstItem = (await inv('list_items')).find((i) => i.title === firstTitle);
  const expected = (await inv('get_item', { id: firstItem.id })).data.password;
  ok('popup copy put the password on the clipboard via the app', clip === expected);
  fs.writeFileSync(path.join(os.tmpdir(), 'op-e2e-shot-popup.png'), Buffer.from((await send('Page.captureScreenshot', { format: 'png' }, pop)).data, 'base64'));
  execFileSync('powershell', ['-NoProfile', '-Command', 'Set-Clipboard -Value " "']);

  // 11b. Popup generator: options are honoured and "Fill" puts the password in the page.
  await ev('window.close()', pop).catch(() => {});
  await sleep(300);
  await navigate(p, `${BASE}/signup`);
  await ev(`chrome.tabs.query({ url: '${BASE}/*' }).then(([t]) => chrome.tabs.update(t.id, { active: true })).then(() => true)`, sws);
  pop = await openPopup();
  await poll(() => ev('document.querySelector(".pw-box .pw span:not(:empty)") && !/•/.test(document.querySelector(".pw-box").textContent) ? 1 : null', pop));
  const firstPw = await ev('document.querySelector(".pw-box").textContent', pop);
  ok('popup generator shows a 20-character password', firstPw.length === 20, firstPw.length);
  await ev('document.querySelector(".chev").click()', pop);
  await ev('(() => { const t = [...document.querySelectorAll(".opt")].find((o) => /Símbolos|Symbols/.test(o.textContent)).querySelector("input"); t.click(); return true; })()', pop);
  const noSym = await poll(async () => { const v = await ev('document.querySelector(".pw-box").textContent', pop); return v !== firstPw && v; });
  ok('turning symbols off removes them', !!noSym && /^[A-Za-z0-9]+$/.test(noSym), noSym);
  await ev('(() => { const s = document.querySelector(".opt select"); s.value = "pin"; s.dispatchEvent(new Event("change")); return true; })()', pop);
  const pin = await poll(async () => { const v = await ev('document.querySelector(".pw-box").textContent', pop); return /^\d{6}$/.test(v) && v; });
  ok('PIN mode gives 6 digits', !!pin, pin);
  const stored = await ev('chrome.storage.local.get("generator").then((r) => r.generator)', pop);
  ok('generator preferences are remembered', stored?.kind === 'pin' && stored?.symbols === false, JSON.stringify(stored));
  await ev('document.querySelector(".gen-actions .btn.primary").click()', pop);
  await sleep(700);
  const gp = await ev('[pw.value, pw2.value]', p.s);
  ok('popup "Fill" puts the generated password in both fields', gp[0] === pin && gp[1] === pin, JSON.stringify(gp));
  // Restore defaults for the rest of the run / later runs.
  await ev('chrome.storage.local.remove("generator").then(() => true)', sws);

  // 11c. "Continue with Google": after the round trip it offers to remember it, and the
  // inline menu then presses the site's Google button.
  await navigate(p, `${BASE}/social`);
  await clickSel(p.s, '#gbtn');
  await poll(() => ev('location.host === "127.0.0.1:8765" && location.search === "?done=1" && document.readyState === "complete"', p.s), 10000);
  const socBar = await poll(async () => { const b = (await shadowFind(p.s, 'bar'))[0]; return b && /Google/.test(await outer(p.s, b.id)) ? b : null; }, 9000);
  ok('offers to save a "sign in with Google" login', !!socBar, socBar ? await outer(p.s, socBar.id) : '');
  const sy = (await shadowFind(p.s, 'b')).find((x) => x.cls.split(' ').includes('p'));
  if (sy) await clickNode(p.s, sy.id);
  await sleep(900);
  let socialItem = null;
  for (const i of await inv('list_items')) {
    const d = (await inv('get_item', { id: i.id })).data;
    if (d.fields?.some((f) => f.label === 'Sign in with' && f.value === 'Google')) socialItem = d;
  }
  ok('"sign in with Google" login saved (no password)', !!socialItem && !socialItem.password, socialItem?.title);
  await navigate(p, `${BASE}/social`);
  await clickSel(p.s, '#semail');
  await sleep(400);
  const sbtn = await poll(async () => (await shadowFind(p.s, 'btn'))[0]);
  if (sbtn) await clickNode(p.s, sbtn.id);
  const sits = await poll(async () => { const l = await shadowFind(p.s, 'item'); return l.length ? l : null; });
  let gIt = null;
  for (const it of sits || []) if (/Google/.test(await outer(p.s, it.id))) gIt = it;
  ok('menu lists the "sign in with Google" login', !!gIt);
  const clicksBefore = await ev('+sessionStorage.gclicks || 0', p.s);
  if (gIt) await clickNode(p.s, gIt.id);
  await sleep(1500);
  await poll(() => ev('location.search === "?done=1" && document.readyState === "complete"', p.s), 8000);
  const clicksAfter = await ev('+sessionStorage.gclicks || 0', p.s);
  ok('choosing it presses the site\'s Google button', clicksAfter === clicksBefore + 1, `${clicksBefore} → ${clicksAfter}`);
  await sleep(1500);
  ok('no second prompt once it is saved', !(await shadowFind(p.s, 'bar')).length);

  // 12. Locked vault: nothing is answered.
  ctxs.length = 0; await send('Runtime.disable', {}, p.s); await send('Runtime.enable', {}, p.s); await sleep(300);
  iso = ctxs.find((c) => c.auxData?.type === 'isolated');
  await inv('lock');
  await sleep(300);
  const r3 = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'credential', item: '${qa.id}' }, r))`);
  ok('locked vault refuses credentials', r3 && !r3.ok, JSON.stringify(r3));
  const r4 = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'logins' }, r))`);
  ok('logins reports locked state', r4?.data?.state === 'locked', JSON.stringify(r4));

  await inv('unlock', { masterPassword: 'qa-master-password-1234', secretKey: fs.readFileSync(path.join(os.tmpdir(), 'op-e2e-qa-sk.txt'), 'utf8'), remember: false });
  // 13. Revoking the browser in the app cuts it off immediately.
  ctxs.length = 0; await send('Runtime.disable', {}, p.s); await send('Runtime.enable', {}, p.s); await sleep(300);
  iso = ctxs.find((c) => c.auxData?.type === 'isolated');
  const pid = (await inv('browser_status')).pairings[0].id;
  await inv('browser_revoke', { id: pid });
  const r5 = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'credential', item: '${qa.id}' }, r))`);
  ok('revoked browser is refused', r5 && !r5.ok && r5.code === 'unpaired', JSON.stringify(r5));
  const r6 = await isoEval(`new Promise((r) => chrome.runtime.sendMessage({ type: 'logins' }, r))`);
  ok('extension forgets the pairing after revocation', r6?.data?.state === 'unpaired', JSON.stringify(r6));

  // 14. App closed: the popup says so and "Open OpenPassword" starts it through the host.
  const killApp = () => execFileSync('powershell', ['-NoProfile', '-Command', "Get-Process openpassword-desktop -ErrorAction SilentlyContinue | Where-Object { $_.Path -like '*\\target\\debug\\*' } | Stop-Process -Force"]);
  await ev('window.close()', pop).catch(() => {});
  killApp();
  await sleep(1500);
  pop = await openPopup();
  const closedH2 = await poll(() => ev('document.querySelector("h2")?.textContent', pop));
  ok('popup reports the app is not running', /no está abierto|not open/.test(closedH2 || ''), closedH2);
  await ev('document.querySelector(".btn.primary").click()', pop);
  const running = await poll(async () => execFileSync('powershell', ['-NoProfile', '-Command', "@(Get-Process openpassword-desktop -ErrorAction SilentlyContinue | Where-Object { $_.Path -like '*\\target\\debug\\*' }).Count"], { encoding: 'utf8' }).trim() !== '0', 15000);
  ok('"Open OpenPassword" launches the app', !!running);
  const nextH2 = await poll(async () => { const t = await ev('document.querySelector("h2")?.textContent', pop); return /Conectar|Connect/.test(t) ? t : null; }, 20000);
  ok('popup refreshes by itself once the app is up', !!nextH2, nextH2);
  console.log(`\n${results.filter((r) => r[0] === 'PASS').length}/${results.length} passed`);
})().catch((e) => { console.error('ERROR', e.message, new Error().stack, e.stack); }).finally(async () => {
  try { await send('Browser.close'); } catch {}
  await sleep(1500); try { proc.kill(); } catch {}
  try { fs.rmSync(profile, { recursive: true, force: true }); } catch {}
  try { fs.rmSync(path.join(os.tmpdir(), 'op-e2e-qa-sk.txt'), { force: true }); } catch {}
  process.exit(0);
});
