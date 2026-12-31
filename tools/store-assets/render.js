// Renders the Chrome Web Store images from the REAL extension UI (popup.html, content.js,
// passkeys.js) running against mock-chrome.js, then composes them into the store sizes.
//   node tools/store-assets/render.js          → docs/chrome-web-store/images/{en,es}/
const { spawn } = require('child_process');
const https = require('https'), { execFileSync } = require('child_process'), fs = require('fs'), os = require('os'), path = require('path');

const ROOT = path.resolve(__dirname, '../..');
const EXT = path.join(ROOT, 'apps/extension');
const OUT = path.join(ROOT, 'docs/chrome-web-store/images');
const RAW = path.join(os.tmpdir(), 'op-store-raw');
const CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const PORT = 8766, HOST = 'nimbus.example', BASE = `https://${HOST}:${PORT}`;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
fs.mkdirSync(RAW, { recursive: true });

const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.json': 'application/json' };
// Throw-away self-signed certificate so the demo site is https like a real one.
const key = path.join(RAW, 'demo-key.pem'), cert = path.join(RAW, 'demo-cert.pem');
execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '1', '-subj', `/CN=${HOST}`, '-keyout', key, '-out', cert], { stdio: 'ignore' });
const server = https.createServer({ key: fs.readFileSync(key), cert: fs.readFileSync(cert) }, (req, res) => {
  const u = new URL(req.url, BASE);
  let file;
  if (u.pathname.startsWith('/ext/')) file = path.join(EXT, u.pathname.slice(5));
  else if (u.pathname.startsWith('/out/raw/')) file = path.join(RAW, u.pathname.slice(9));
  else file = path.join(__dirname, u.pathname === '/' ? 'site.html' : u.pathname.slice(1));
  if (!file.startsWith(ROOT) && !file.startsWith(RAW)) { res.writeHead(403); return res.end(); }
  fs.readFile(file, (err, data) => {
    if (err) { res.writeHead(404); return res.end(); }
    if (u.pathname === '/ext/popup.html') {
      // The real popup with the API stand-in loaded first.
      data = Buffer.from(data.toString().replace('<head>', '<head><base href="/ext/"><script src="/mock-chrome.js"></script>'));
    }
    res.writeHead(200, { 'content-type': TYPES[path.extname(file)] || 'application/octet-stream', 'cache-control': 'no-store' });
    res.end(data);
  });
});

function chrome(lang) {
  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'op-store-chrome-'));
  const proc = spawn(CHROME, ['--remote-debugging-pipe', `--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check', '--headless=new',
    `--lang=${lang}`, `--host-resolver-rules=MAP ${HOST} 127.0.0.1`, '--ignore-certificate-errors',
    '--hide-scrollbars', '--force-color-profile=srgb', 'about:blank'], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
  let buf = '', seq = 0; const pending = new Map();
  proc.stdio[4].on('data', (d) => {
    buf += d.toString();
    let i;
    while ((i = buf.indexOf('\0')) >= 0) {
      const m = JSON.parse(buf.slice(0, i)); buf = buf.slice(i + 1);
      if (m.id && pending.has(m.id)) { const p = pending.get(m.id); pending.delete(m.id); m.error ? p.rej(new Error(JSON.stringify(m.error))) : p.res(m.result); }
    }
  });
  const send = (method, params = {}, sessionId) => new Promise((res, rej) => {
    const id = ++seq; pending.set(id, { res, rej });
    proc.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + '\0');
  });
  return { send, close: () => { proc.kill(); setTimeout(() => fs.rmSync(profile, { recursive: true, force: true }), 1500); } };
}

async function page(c, url, w, h, scale) {
  const { targetId } = await c.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId: s } = await c.send('Target.attachToTarget', { targetId, flatten: true });
  await c.send('Page.enable', {}, s);
  await c.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: scale, mobile: false }, s);
  await c.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }] }, s);
  await c.send('Page.navigate', { url }, s);
  await sleep(1200);
  const ev = async (expression) => (await c.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }, s)).result.value;
  const click = async (x, y) => {
    for (const type of ['mousePressed', 'mouseReleased']) await c.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }, s);
  };
  const shot = async (file, clip) => {
    const r = await c.send('Page.captureScreenshot', { format: 'png', ...(clip ? { clip: { ...clip, scale: 1 } } : {}) }, s);
    fs.writeFileSync(file, Buffer.from(r.data, 'base64'));
  };
  return { s, ev, click, shot, close: () => c.send('Target.closeTarget', { targetId }) };
}

const rect = (p, sel) => p.ev(`(() => { const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height }; })()`);

async function raw(c, lang) {
  const R = (n) => path.join(RAW, `${n}-${lang}.png`);
  // Site, untouched.
  let p = await page(c, `${BASE}/site.html`, 760, 560, 2);
  await p.shot(R('site-plain')); await p.close();
  // Inline menu: real click in the field, then on OpenPassword's button.
  p = await page(c, `${BASE}/site.html`, 760, 560, 2);
  const f = await rect(p, '#email');
  await p.click(f.x + 40, f.y + f.h / 2); await sleep(300);
  await p.click(f.x + f.w - 16, f.y + f.h / 2); await sleep(700);
  await p.shot(R('site-menu')); await p.close();
  // Passkey card.
  p = await page(c, `${BASE}/site.html?scene=passkey`, 760, 560, 2);
  await p.ev('askPasskey(), true'); await sleep(800);
  await p.shot(R('site-passkey')); await p.close();
  // Save prompt.
  p = await page(c, `${BASE}/site.html?scene=save`, 760, 560, 2);
  await sleep(1000);
  await p.shot(R('site-save')); await p.close();
  // Popup: logins and generator (cropped to the popup's own height).
  for (const [name, q] of [['popup-logins', ''], ['popup-generator', '?scene=generator']]) {
    p = await page(c, `${BASE}/ext/popup.html${q}`, 360, 900, 2);
    await sleep(600);
    if (name === 'popup-generator') await p.ev('document.querySelector(".list")?.remove(), document.querySelector(".section")?.remove(), true');
    const hgt = await p.ev('Math.ceil(document.body.getBoundingClientRect().height)');
    await p.shot(R(name), { x: 0, y: 0, width: 360, height: hgt }); await p.close();
  }
}

async function compose(c, lang) {
  const dir = path.join(OUT, lang);
  fs.mkdirSync(dir, { recursive: true });
  const jobs = [
    ['1-autofill', 'autofill', 1280, 800], ['2-generator', 'generator', 1280, 800], ['3-passkeys', 'passkeys', 1280, 800],
    ['4-popup', 'popup', 1280, 800], ['5-private', 'save', 1280, 800], ['promo-small-440x280', 'tile', 440, 280], ['promo-marquee-1400x560', 'marquee', 1400, 560],
  ];
  for (const [file, scene, w, h] of jobs) {
    const p = await page(c, `${BASE}/compose.html?scene=${scene}&lang=${lang}`, w, h, 1);
    await sleep(500);
    await p.shot(path.join(dir, `${file}.png`)); await p.close();
  }
}

(async () => {
  await new Promise((r) => server.listen(PORT, '127.0.0.1', r));
  for (const lang of ['en', 'es']) {
    const c = chrome(lang === 'es' ? 'es-ES' : 'en-US');
    await sleep(800);
    await raw(c, lang);
    await compose(c, lang);
    c.close();
  }
  server.close();
  for (const f of [key, cert]) fs.rmSync(f, { force: true });
  console.log('written to', OUT);
})().catch((e) => { console.error(e); process.exit(1); });
