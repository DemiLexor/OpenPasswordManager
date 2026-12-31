// DEV-ONLY: fakes the Tauri backend with made-up data so the UI can be screenshotted
// headlessly. Query: ?screen=vault|unlock|setup&theme=light|dark&view=all|settings|watchtower&action=select|new
const q = new URLSearchParams(location.search);
const screen = q.get('screen') ?? 'vault';
const now = Math.floor(Date.now() / 1000);
const v1 = 'v-personal', v2 = 'v-work';
const EN = q.get('lang') === 'en';
const L = (es: string, en: string) => (EN ? en : es);
const settings = {
  autoLockMinutes: 5, clipboardClearSeconds: 30, language: q.get('lang') ?? 'es', appearance: q.get('theme') ?? 'light', travelMode: false,
  screenProtection: false, lockOnMinimize: false, lockOnSystemLock: true, autoBackup: true, siteIcons: true, lanSync: true, backupMirror: 'E:\\', breachAutoCheck: true, breachEmails: true, profileName: 'Ana García', profileEmail: 'ana@example.com', profileAvatar: '', browserIntegration: true, sshAgent: true, cliIntegration: true, devApprovalMinutes: 10,
};
const vaults = [
  { id: v1, createdAt: now, updatedAt: now, revision: 1, data: { name: 'Personal', icon: null, safe_for_travel: true } },
  { id: v2, createdAt: now, updatedAt: now, revision: 2, data: { name: L('Trabajo', 'Work'), icon: null, safe_for_travel: false } },
  { id: 'g1', createdAt: now, updatedAt: now, revision: 1, data: { name: L('Familia García', 'The Garcías'), icon: null, safe_for_travel: false, group: { kind: 'family', folder: 'x', role: 'owner', epoch: 1 } } },
];
const mk = (id: string, title: string, category: string, username: string | null, url: string | null, extra: Record<string, unknown> = {}) => ({
  id, vaultId: (extra.vaultId as string) ?? v1, createdAt: now - 86400 * 40, updatedAt: now - Math.floor(Math.random() * 86400 * 30),
  title, category, username, urls: url ? [url] : [], tags: (extra.tags as string[]) ?? [], favorite: !!extra.favorite,
  archived: false, hasPassword: true, hasOtp: !!extra.otp,
});
const items = [
  mk('1', 'Amazon', 'login', 'ana@example.com', 'https://www.amazon.es', { favorite: true, tags: [L('compras', 'shopping')] }),
  mk('2', 'Apple ID', 'login', 'ana@icloud.com', 'https://appleid.apple.com', { favorite: true }),
  mk('3', 'Banco Santander', 'bank_account', null, null),
  mk('4', 'Disney+', 'login', 'ana@example.com', 'https://disneyplus.com'),
  mk('5', 'GitHub', 'login', 'ana-dev', 'https://github.com/login', { otp: true, vaultId: v2, tags: ['dev'] }),
  mk('6', 'Gmail', 'email_account', 'ana@gmail.com', null),
  mk('7', 'Netflix', 'login', 'familia@example.com', 'https://netflix.com'),
  mk('8', L('Router de casa', 'Home router'), 'wifi', null, null),
  mk('9', L('Servidor VPS', 'VPS server'), 'server', 'root', null, { vaultId: v2, tags: ['dev'] }),
  mk('10', 'Slack', 'login', 'ana@empresa.com', 'https://empresa.slack.com', { vaultId: v2 }),
  mk('11', 'Visa', 'credit_card', '4012 •••• 1881', null),
  mk('12', L('Notas de viaje', 'Travel notes'), 'secure_note', null, null),
];
const full = (id: string) => {
  const s = items.find((i) => i.id === id)!;
  return {
    id, vaultId: s.vaultId, createdAt: s.createdAt, updatedAt: s.updatedAt, revision: 3,
    data: {
      title: s.title, category: s.category, username: s.username, password: 'x7#Kp9!vQ2m@Lr4$Zt8w', urls: s.urls,
      otp: s.hasOtp ? 'JBSWY3DPEHPK3PXP' : null, notes: L('Cuenta compartida con la familia. Renovar en marzo.', 'Shared with the family. Renew in March.'),
      fields: [{ id: 'f1', label: L('PIN de recuperación', 'Recovery PIN'), kind: 'concealed', value: '4821' }],
      tags: s.tags, favorite: s.favorite, archived: false, password_changed_at: now - 86400 * 20,
      password_history: [{ password: 'old', changed_at: now - 86400 * 90 }],
      attachments: id === '5' ? [
        { id: 'a1', name: 'codigos-recuperacion.txt', size: 412, mime: 'text/plain', createdAt: now },
        { id: 'a2', name: 'contrato-servicio.pdf', size: 1_284_000, mime: 'application/pdf', createdAt: now },
      ] : [],
      passkey: id === '5' ? { rpId: 'github.com', credentialId: 'Y3JlZA', userHandle: 'dQ', userName: 'ana-dev', keyFormat: 'jwk', createdAt: now, counter: 0 } : null,
    },
  };
};
const scanReport = {
  checkedAt: now - 3600, breached: [{ id: '4', count: 52310 }, { id: '7', count: 1203 }], checked: 12, failed: 0,
  compromised: [{ id: '2', title: 'Adobe', domain: 'adobe.com', breachDate: '2013-10-04', pwnCount: 152445165 }], sitesChecked: true,
  emails: [{ email: 'ana@example.com', items: ['1', '4'], breaches: [
    { name: 'LinkedIn', title: 'LinkedIn', breachDate: '2012-05-05', passwords: true },
    { name: 'Canva', title: 'Canva', breachDate: '2019-05-24', passwords: true },
    { name: 'Dropbox', title: 'Dropbox', breachDate: '2012-07-01', passwords: true },
    { name: 'Wattpad', title: 'Wattpad', breachDate: '2020-06-29', passwords: false },
  ] }], emailsChecked: 3, emailsFailed: 0,
};
const handlers: Record<string, (a: Record<string, unknown>) => unknown> = {
  status: () => ({ state: screen === 'vault' ? 'unlocked' : screen === 'unlock' ? 'locked' : 'empty', remembersSecretKey: true, integrityWarning: false, settings }),
  list_vaults: () => vaults, list_all_vaults: () => vaults, list_items: () => items,
  get_item: (a) => full(a.id as string),
  rotate_keys: () => 'A3-9KXQ2T-7HMV4P-RZ8WN3-6YBJ5C-2DFLQ8',
  rejoin_start: () => 'PC-SALA',
  watchtower_cached: () => scanReport,
  watchtower_scan: () => scanReport,
  browser_status: () => ({ enabled: true, extensionDir: 'C:\\Program Files\\OpenPassword\\extension', pairings: [{ id: 'p1', name: 'Chrome · Windows', createdAt: 1767000000, lastUsed: 1767100000 }] }),
  travel_status: () => ({ active: false, since: null, hiddenVaults: 0, toHide: [L('Trabajo', 'Work')], capsuleOnDevice: false }),
  ssh_status: () => ({ enabled: true, running: true, error: null, keys: [{ id: 'k1', title: L('GitHub portátil', 'GitHub laptop'), publicKey: 'ssh-ed25519 AAAAC3Nza… ana@laptop', fingerprint: 'SHA256:3b1Xk9…' }], unreadable: [] }),
  sharing_me: () => ({ name: 'Ana', card: 'OPID1-QF7KX2M4ZP9R8TLW3HVN6YBJ5CDGS2EQ7UK4MX9APR3TLW8HZN6VYBJ5', fingerprint: 'aa11' }),
  contacts_list: () => [
    { name: 'Luis', fingerprint: 'bb22', safetyCode: '48213 90571 22684 61937 05518 77420', added: 1766000000, card: 'OPID1-X' },
    { name: L('Marta (trabajo)', 'Marta (work)'), fingerprint: 'cc33', safetyCode: '11920 38475 66012 93847 20195 48261', added: 1766500000, card: 'OPID1-Y' },
  ],
  groups_list: () => [{
    vaultId: 'g1', name: L('Familia García', 'The Garcías'), kind: 'family', folder: 'C:\\Users\\ana\\OneDrive\\OpenPassword - Family (1a2b3c4d)', role: 'owner', folderOk: true,
    owner: { name: 'Ana', fingerprint: 'aa11', role: 'owner', ed25519: '00' },
    members: [
      { name: 'Ana', fingerprint: 'aa11', role: 'owner', ed25519: '00' },
      { name: 'Luis', fingerprint: 'bb22', role: 'member', ed25519: '01' },
    ],
  }],
  dev_status: () => ({ cliRunning: true, cliPath: 'C:\\Program Files\\OpenPassword\\opw.exe' }),
  hello_status: () => ({ available: true, enabled: true, passwordDue: false, maxDays: 14 }),
  unlock_hello: () => Promise.reject({ code: 'hello_canceled', message: 'canceled' }),
  account_info: () => ({ secretKeyHint: 'OP1-GS8TK', recovery: q.get('recovery') ?? 'none' }),
  recovery_available: () => true,
  setup_code: () => '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 21 21"><rect width="21" height="21" fill="#fff"/><path d="M1 1h7v7H1zM13 1h7v7h-7zM1 13h7v7H1z" fill="none" stroke="#000"/><path d="M3 3h3v3H3zM15 3h3v3h-3zM3 15h3v3H3zM10 2h1v4h-1zM10 10h4v1h-4zM13 13h2v2h-2zM17 16h2v3h-2zM10 15h2v4h-2z"/></svg>',
  passencrypt: (a) => a.op === 'bcrypt' ? '$2b$12$Kq9xVw3mB0pLz1sR7tYuOe8Hn2cJ4dF6gA5iE.wXyZvU1oTqLmNs' : 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad',
  watchtower_report: () => ({ score: 742, weak: ['4', '7'], reused: ['1', '4'], insecure: [], old: ['3'], twoFactor: ['5'], passkeys: ['5'] }),
  totp_code: () => ({ code: '311239', remaining: 19, period: 30 }),
  generate_password: () => 'q7$Vn2!xLp9#Rt4w&Ke8',
  // Placeholder "favicons" (simple shapes, not real logos) to check the icon layout.
  site_icon: (a) => {
    const colors: Record<string, string> = { amazon: '#ff9900', github: '#24292f', netflix: '#e50914', slack: '#4a154b' };
    const hit = Object.keys(colors).find((k) => String(a.url).includes(k));
    if (!hit) return { dataUrl: null };
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect x="3" y="3" width="26" height="26" rx="7" fill="${colors[hit]}"/><circle cx="16" cy="16" r="6" fill="#fff"/></svg>`;
    return { dataUrl: 'data:image/svg+xml;base64,' + btoa(svg) };
  },
  lan_status: () => ({ running: true, deviceName: 'PC-ESTUDIO', lastSync: now - 120, pairingCode: null, pairingExpiresIn: null,
    peers: [{ name: 'PORTATIL-ANA', lastSync: now - 120, error: null }, { name: 'PC-OFICINA', lastSync: now - 86400, error: 'unreachable' }] }),
  pairing_start: () => '482-913-075',
  backups_info: () => ({ dir: 'C:\\Users\\ana\\AppData\\Local\\com.cloudbird.openpassword\\backups', count: 4, latest: now - 3600 }),
};
(window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
  metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
  transformCallback: () => Math.floor(Math.random() * 1e9),
  invoke: async (cmd: string, args: Record<string, unknown>) => (handlers[cmd] ? handlers[cmd](args ?? {}) : null),
};

await import('../src/main');

const view = q.get('view');
const action = q.get('action');
const click = (sel: string, text?: string) => {
  const els = [...document.querySelectorAll<HTMLElement>(sel)];
  (text ? els.find((e) => e.textContent?.includes(text)) : els[0])?.click();
};
setTimeout(() => {
  if (view === 'settings') click('.nav-item', q.get('lang') === 'en' ? 'Settings' : 'Ajustes');
  if (view === 'watchtower') click('.nav-item', 'Watchtower');
  if (view === 'passencrypt') click('.nav-item', 'PassEncrypt');
  if (view === 'sharing') click('.nav-item', q.get('lang') === 'en' ? 'Sharing' : 'Compartir');
  if (action === 'share') setTimeout(() => click('.detail-bar .icon-btn[title="Compartir"]'), 300);
  if (action === 'newgroup') setTimeout(() => click('.btn.primary', 'Crear grupo'), 200);
  if (action === 'select' || action === 'new' || action === 'share') click('.list-item', q.get('item') ?? 'Amazon');
  if (action === 'new') setTimeout(() => click('.toolbar .btn.primary'), 150);
  if (action === 'pair') setTimeout(() => click('.setting-row button', 'Añadir dispositivo'), 150);
  if (action === 'join') setTimeout(() => click('.btn.plain', 'Ya uso'), 100);
  if (action === 'devices') setTimeout(() => document.querySelector('.device-row')?.scrollIntoView(), 150);
  if (action === 'revoke') setTimeout(() => click('.setting-row button', 'Revocar dispositivos'), 150);
  if (action === 'revoked') setTimeout(() => {
    click('.setting-row button', 'Revocar dispositivos');
    setTimeout(() => {
      const set = (el: HTMLInputElement | null, v: string | boolean) => {
        if (!el) return;
        const proto = Object.getPrototypeOf(el);
        const key = typeof v === 'boolean' ? 'checked' : 'value';
        Object.getOwnPropertyDescriptor(proto, key)!.set!.call(el, v);
        el.dispatchEvent(new Event(typeof v === 'boolean' ? 'click' : 'input', { bubbles: true }));
      };
      set(document.querySelector('.modal input[type=password]'), 'correct horse battery');
      const boxes = document.querySelectorAll<HTMLInputElement>('.modal input[type=checkbox]');
      boxes[boxes.length - 1]?.click();
      setTimeout(() => (document.querySelector('.modal .btn.danger') as HTMLButtonElement)?.click(), 100);
    }, 150);
  }, 150);
  if (action === 'rejoin') setTimeout(() => click('.setting-row button', 'Volver a vincular'), 150);
  if (action === 'export') setTimeout(() => click('.setting-row button', 'Exportar…'), 150);
  if (action === 'import') setTimeout(() => click('.setting-row button', 'Importar…'), 150);
  if (action === 'op') setTimeout(() => { click('.setting-row button', 'Importar…'); setTimeout(() => click('.import-method'), 150); }, 150);
}, 300);
