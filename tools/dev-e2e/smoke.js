// Smoke test of the developer tools against the QA app: `opw` over the named pipe (with
// approvals in the app) and the SSH agent (Windows OpenSSH `ssh-add` / `ssh-keygen -Y`).
const { spawn } = require('child_process');
const fs = require('fs'), os = require('os'), path = require('path');
const { appPage, evalIn, sleep } = require('../extension-e2e/cdp.js');

const OPW = process.argv[2];
const SSH = 'C:/Windows/System32/OpenSSH';
const results = [];
const ok = (name, cond, extra = '') => { results.push(cond); console.log(cond ? 'PASS' : 'FAIL', name, extra); };
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'op-dev-'));

function run(cmd, args, opts = {}) {
  return new Promise((resolve) => {
    const p = spawn(cmd, args, { ...opts, windowsHide: true });
    let out = '', err = '';
    p.stdout.on('data', (d) => (out += d));
    p.stderr.on('data', (d) => (err += d));
    if (opts.input !== undefined) { p.stdin.end(opts.input); }
    p.on('close', (code) => resolve({ code, out, err }));
  });
}

(async () => {
  let app = await appPage();
  let inv = (cmd, args = {}) => evalIn(app, `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);
  // Answers the next approval prompt shown by the app (true = allow).
  const answerNext = async (allow) => {
    for (let i = 0; i < 100; i++) {
      const done = await evalIn(app, `(() => { const b = document.querySelectorAll('.modal-actions .btn'); if (b.length !== 2 || !/Terminal|terminal|SSH|ssh|OpenPassword/.test(document.querySelector('.modal')?.textContent || '')) return false; b[${allow ? 1 : 0}].click(); return true; })()`).catch(() => false);
      if (done) return true;
      await sleep(100);
    }
    return false;
  };

  if ((await inv('status')).state === 'empty') await inv('create_account', { masterPassword: 'qa-master-password-1234' });
  const vaults = await inv('list_vaults');
  const secret = 'Dev-Secret-9!x';
  await inv('create_item', { vaultId: vaults[0].id, data: { category: 'login', title: 'GitHub', username: 'qa-dev', password: secret, otp: 'otpauth://totp/QA?secret=JBSWY3DPEHPK3PXP', urls: ['https://github.com'], fields: [], tags: [] } });
  const s = await inv('get_settings');
  await inv('set_settings', { settings: { ...s, cliIntegration: true, sshAgent: true, devApprovalMinutes: 0 } });
  // The account was created over IPC: reload so the UI shows the unlocked vault (and the prompt).
  await evalIn(app, 'location.reload()').catch(() => {});
  app.close();
  await sleep(2500);
  app = await appPage();
  inv = (cmd, args = {}) => evalIn(app, `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);
  for (let i = 0; i < 50 && !(await evalIn(app, '!!document.querySelector(".sidebar")').catch(() => false)); i++) await sleep(200);

  // --- opw
  const st = await run(OPW, ['status']);
  ok('opw status talks to the app without approval', st.code === 0 && /unlocked|desbloque/i.test(st.out), st.out.trim() || st.err.trim());

  let p = run(OPW, ['read', 'opw://Personal/GitHub/password', '-n']);
  ok('approval prompt shown for a new terminal (deny)', await answerNext(false));
  let r = await p;
  ok('denied terminal gets nothing', r.code !== 0 && !r.out.includes(secret), r.err.trim());

  p = run(OPW, ['read', 'opw://Personal/GitHub/password', '-n']);
  ok('approval prompt shown again (allow)', await answerNext(true));
  r = await p;
  ok('opw read returns the secret', r.code === 0 && r.out === secret, r.err.trim());

  p = run(OPW, ['read', 'op://Personal/GitHub/one-time password?attribute=otp']);
  await answerNext(true);
  r = await p;
  ok('1Password-style reference with ?attribute=otp', r.code === 0 && /^\d{6}$/.test(r.out.trim()), r.out.trim() || r.err.trim());

  p = run(OPW, ['run', '--', process.execPath, '-e', `process.stdout.write(process.env.DB === ${JSON.stringify(secret)} ? 'match:' + process.env.DB : 'nomatch')`], { env: { ...process.env, DB: 'opw://Personal/GitHub/password' } });
  await answerNext(true);
  r = await p;
  ok('opw run injects the secret into the child env', r.code === 0 && r.out.startsWith('match:'), r.out);
  ok('opw run masks the secret in the output', !r.out.includes(secret), r.out);

  p = run(OPW, ['inject'], { input: 'user={{ opw://Personal/GitHub/username }}\n' });
  await answerNext(true);
  r = await p;
  ok('opw inject fills a template', r.out.trim() === 'user=qa-dev', r.out.trim() || r.err.trim());

  r = await run(OPW, ['generate', '--length', '24']);
  ok('opw generate works without approval', r.code === 0 && r.out.trim().length === 24);

  // --- SSH agent
  const pub = await inv('ssh_generate_key', { title: 'QA key' });
  ok('SSH key generated in the vault', /^ssh-ed25519 /.test(pub), pub.slice(0, 40));
  const ssh = await inv('ssh_status');
  ok('SSH agent running on the OpenSSH pipe', ssh.running && !ssh.error, JSON.stringify({ running: ssh.running, error: ssh.error }));
  r = await run(`${SSH}/ssh-add.exe`, ['-L']);
  ok('ssh-add -L lists the vault key (public only, no approval)', r.code === 0 && r.out.includes(pub.split(' ')[1]), r.err.trim());

  const pubFile = path.join(tmp, 'qa.pub'), data = path.join(tmp, 'data.txt');
  fs.writeFileSync(pubFile, pub + '\n');
  fs.writeFileSync(data, 'hello from the smoke test\n');
  p = run(`${SSH}/ssh-keygen.exe`, ['-Y', 'sign', '-f', pubFile, '-n', 'file', data]);
  ok('signing asks for approval (deny)', await answerNext(false));
  r = await p;
  ok('denied signature fails', r.code !== 0 && !fs.existsSync(data + '.sig'), r.err.trim().split('\n').pop());

  p = run(`${SSH}/ssh-keygen.exe`, ['-Y', 'sign', '-f', pubFile, '-n', 'file', data]);
  await answerNext(true);
  r = await p;
  ok('approved signature through the agent', r.code === 0 && fs.existsSync(data + '.sig'), r.err.trim().split('\n').pop());
  if (fs.existsSync(data + '.sig')) {
    r = await run(`${SSH}/ssh-keygen.exe`, ['-Y', 'check-novalidate', '-n', 'file', '-f', pubFile, '-s', data + '.sig'], { input: fs.readFileSync(data) });
    ok('signature verifies with the public key', r.code === 0, (r.out + r.err).trim());
  }

  // Locking stops everything.
  await inv('lock');
  r = await run(`${SSH}/ssh-add.exe`, ['-L']);
  ok('locked vault: agent lists no keys', !r.out.includes(pub.split(' ')[1]), (r.out + r.err).trim());
  r = await run(OPW, ['status']);
  ok('locked vault: opw status says locked', /locked|bloque/i.test(r.out + r.err), (r.out + r.err).trim());

  console.log(`\n${results.filter(Boolean).length}/${results.length} passed`);
  app.close();
})().catch((e) => console.error('ERROR', e.message)).finally(() => {
  fs.rmSync(tmp, { recursive: true, force: true });
  process.exit(0);
});
