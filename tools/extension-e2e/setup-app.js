const { appPage, evalIn, sleep } = require('./cdp.js');
(async () => {
  const c = await appPage();
  const inv = (cmd, args = {}) => evalIn(c, `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);
  const st = await inv('status');
  console.log('state:', st.state);
  if (st.state === 'empty') {
    const r = await inv('create_account', { masterPassword: 'qa-master-password-1234' });
    console.log('account created, SK len', r.secretKey.length);
    require('fs').writeFileSync(require('path').join(require('os').tmpdir(), 'op-e2e-qa-sk.txt'), r.secretKey);
  }
  const s = await inv('get_settings');
  await inv('set_settings', { settings: { ...s, browserIntegration: true } });
  const vaults = await inv('list_vaults');
  const port = process.argv[2];
  const items = await inv('list_items');
  if (!items.length) {
    await inv('create_item', { vaultId: vaults[0].id, data: { category: 'login', title: 'QA Site', username: 'ana@example.com', password: 'S3cret-QA-pass!', urls: [`http://127.0.0.1:${port}`], fields: [], tags: [] } });
    await inv('create_item', { vaultId: vaults[0].id, data: { category: 'login', title: 'TOTP Site', username: 'otp-user', password: 'x', otp: 'otpauth://totp/QA?secret=JBSWY3DPEHPK3PXP', urls: [`http://127.0.0.1:${port}/otp`], fields: [], tags: [] } });
    await inv('create_item', { vaultId: vaults[0].id, data: { category: 'login', title: 'Other site', username: 'bob', password: 'nope', urls: ['https://example.org'], fields: [], tags: [] } });
  }
  console.log('items:', (await inv('list_items')).map((i) => i.title));
  await evalIn(c, 'location.reload()').catch(() => {});
  c.close();
})().catch((e) => { console.error('ERR', e.message); process.exit(1); });
