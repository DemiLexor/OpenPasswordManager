#!/usr/bin/env node
// Exports all vaults and items from a legacy OpenPassword server (Next.js version)
// into a JSON file that the new desktop app can import (Settings → Import).
//
// Usage (Node 18+):
//   OP_URL=https://passwords.example.com OP_API_KEY=op_xxx node tools/export-legacy.mjs legacy.json
//
// Create the API key in the legacy app (Settings → API keys). The output file
// contains your passwords UNENCRYPTED: import it right away and delete it.

import { writeFileSync } from 'node:fs';

const base = (process.env.OP_URL || '').replace(/\/+$/, '');
const key = process.env.OP_API_KEY || '';
const out = process.argv[2] || 'openpassword-legacy-export.json';

if (!base || !key) {
  console.error('Set OP_URL and OP_API_KEY environment variables.');
  process.exit(1);
}
if (!base.startsWith('https://') && !/^http:\/\/(localhost|127\.0\.0\.1)(:\d+)?$/.test(base)) {
  console.error('Refusing to send your API key over plain HTTP. Use https:// (or localhost).');
  process.exit(1);
}

async function get(path) {
  const res = await fetch(base + path, { headers: { Authorization: `Bearer ${key}` } });
  if (!res.ok) throw new Error(`${path}: HTTP ${res.status}`);
  const body = await res.json();
  return body.data ?? body;
}

const vaults = await get('/api/vaults?all=true');
const items = await get('/api/items');
writeFileSync(
  out,
  JSON.stringify({ format: 'openpassword-legacy', vaults: vaults.map((v) => ({ id: v.id, name: v.name })), items }, null, 2),
  { mode: 0o600 },
);
console.log(`Exported ${items.length} items from ${vaults.length} vaults to ${out}`);
console.log('This file is NOT encrypted. Import it into OpenPassword and delete it.');
