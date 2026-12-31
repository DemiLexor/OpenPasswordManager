// Service worker: the only part of the extension that talks to the app.
//
// Rules enforced here:
// * Content scripts can only ask about THEIR OWN frame: the URL comes from Chrome
//   (`sender.url`), never from the page. The app checks it matches the login again.
// * Credentials are only fetched after a user action (inline menu click, popup,
//   keyboard shortcut) and are sent only to the frame that asked.
// * Pending "save this password?" data lives in chrome.storage.session (memory only,
//   not readable by content scripts).

import { bridge, BridgeError } from './bridge.js';

const POPUP = chrome.runtime.getURL('popup.html');

chrome.storage.session.setAccessLevel?.({ accessLevel: 'TRUSTED_CONTEXTS' });

function isWebUrl(u) {
  return typeof u === 'string' && /^https?:\/\//i.test(u);
}

function errCode(e) {
  return e instanceof BridgeError ? e.code : 'internal';
}

async function safe(fn) {
  try {
    return { ok: true, data: await fn() };
  } catch (e) {
    return { ok: false, code: errCode(e) };
  }
}

async function activeTab() {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  return tab;
}

function deviceName() {
  const ua = navigator.userAgentData;
  const brand = ua?.brands?.find((b) => !/Not.?A.?Brand|Chromium/i.test(b.brand))?.brand || 'Chrome';
  return `${brand} · ${ua?.platform || 'Windows'}`;
}

// ---------------------------------------------------------------- save prompts

const PENDING_TTL = 3 * 60 * 1000;

/** Approximate site (eTLD+1) for matching a login redirect; the app re-checks with the PSL. */
function siteKey(host) {
  const parts = host.toLowerCase().split('.');
  const take = parts.length > 2 && parts[parts.length - 2].length <= 3 && parts[parts.length - 1].length === 2 ? 3 : 2;
  return parts.slice(-take).join('.');
}

async function setPending(tabId, data) {
  await chrome.storage.session.set({ [`pending:${tabId}`]: { ...data, at: Date.now() } });
}
async function takePending(tabId, url, remove) {
  const key = `pending:${tabId}`;
  const p = (await chrome.storage.session.get(key))[key];
  if (!p) return null;
  if (Date.now() - p.at > PENDING_TTL) { await chrome.storage.session.remove(key); return null; }
  if (siteKey(new URL(p.url).hostname) !== siteKey(new URL(url).hostname)) return null;
  if (remove) await chrome.storage.session.remove(key);
  return p;
}
async function takeUsername(tabId, url) {
  const key = `user:${tabId}`;
  const u = (await chrome.storage.session.get(key))[key];
  if (!u || Date.now() - u.at > PENDING_TTL || siteKey(new URL(u.url).hostname) !== siteKey(new URL(url).hostname)) return null;
  return u.username;
}
chrome.tabs.onRemoved.addListener(async (tabId) => {
  chrome.storage.session.remove([`pending:${tabId}`, `user:${tabId}`, `social:${tabId}`]);
  badges.delete(tabId);
  // A sign-in popup (Google, Facebook…) opened by a tab closed: offer to save in that tab.
  const all = await chrome.storage.session.get(null);
  for (const [k, v] of Object.entries(all)) {
    if (k.startsWith('social:') && v.popup === tabId) setTimeout(() => offerSocial(Number(k.slice(7))), 1500);
  }
});

// ---------------------------------------------------------------- "sign in with Google/…"

const PROVIDERS = ['Google', 'Facebook', 'Apple', 'Microsoft', 'GitHub', 'X', 'Discord', 'LinkedIn', 'Amazon', 'Steam', 'Twitch',
  'Epic Games', 'PlayStation', 'Xbox', 'Yahoo', 'GitLab', 'Slack'];
// The providers' own sites: their sign-in pages are never "a site you use with Google".
const PROVIDER_SITES = new Set(['google.com', 'facebook.com', 'apple.com', 'microsoft.com', 'live.com', 'microsoftonline.com', 'github.com',
  'twitter.com', 'x.com', 'discord.com', 'linkedin.com', 'amazon.com', 'steampowered.com', 'steamcommunity.com', 'twitch.tv', 'epicgames.com',
  'playstation.com', 'xbox.com', 'yahoo.com', 'gitlab.com', 'slack.com']);
const SOCIAL_TTL = 5 * 60 * 1000;
const hostOf = (u) => { try { return new URL(u).hostname; } catch { return ''; } };

async function getSocial(tabId) {
  const key = `social:${tabId}`;
  const p = (await chrome.storage.session.get(key))[key];
  if (p && Date.now() - p.at > SOCIAL_TTL) { await chrome.storage.session.remove(key); return null; }
  return p || null;
}

/** Readable site name for prompts: registrable domain, or the host for IPs / localhost. */
const siteLabel = (u) => { const h = hostOf(u).replace(/^www\./, ''); return /^[\d.]+$|^\[|^localhost$/.test(h) ? h : siteKey(h); };

/**
 * After a social sign-in, when the tab is back on the same site: should we ask to
 * remember it? Marks the pending entry ready (once) and returns it.
 */
async function socialReady(tabId, url) {
  const p = await getSocial(tabId);
  if (!p || !isWebUrl(url) || siteKey(hostOf(url)) !== siteKey(hostOf(p.url))) return null;
  if (p.ready) return p;
  const no = `socialNo:${siteKey(hostOf(p.url))}|${p.provider}`;
  if ((await chrome.storage.session.get(no))[no]) return null;
  const status = await bridge.status();
  if (!status.paired || status.state !== 'unlocked') return null;
  const r = await safe(() => bridge.request('logins', { url }));
  if (!r.ok || r.data.logins.some((l) => l.social === p.provider)) { await chrome.storage.session.remove(`social:${tabId}`); return null; }
  const ready = { ...p, ready: true };
  await chrome.storage.session.set({ [`social:${tabId}`]: ready });
  return ready;
}

/** The tab is back on the site after a social sign-in: ask whether to remember it. */
async function offerSocial(tabId) {
  const tab = await chrome.tabs.get(tabId).catch(() => null);
  const p = tab && (await getSocial(tabId));
  if (!p || p.ready) return;
  if (await socialReady(tabId, tab.url)) chrome.tabs.sendMessage(tabId, { type: 'show-save' }, { frameId: 0 }).catch(() => {});
}

chrome.tabs.onCreated.addListener(async (tab) => {
  if (tab.openerTabId === undefined) return;
  const p = await getSocial(tab.openerTabId);
  if (p && !p.ready && Date.now() - p.at < 60_000) await chrome.storage.session.set({ [`social:${tab.openerTabId}`]: { ...p, popup: tab.id } });
});
chrome.tabs.onUpdated.addListener(async (tabId, info, tab) => {
  if (!info.url && info.status !== 'complete') return;
  const p = await getSocial(tabId);
  if (!p || p.ready || !isWebUrl(tab.url)) return;
  const sameSite = siteKey(hostOf(tab.url)) === siteKey(hostOf(p.url));
  if (!sameSite && !p.left) await chrome.storage.session.set({ [`social:${tabId}`]: { ...p, left: true } });
  else if (sameSite && p.left && info.status === 'complete') offerSocial(tabId);
});

// ---------------------------------------------------------------- content script API

async function fromContent(msg, sender) {
  const url = sender.url;
  const tabId = sender.tab?.id;
  if (!isWebUrl(url) || tabId === undefined) throw new BridgeError('bad_url');
  switch (msg.type) {
    case 'logins': {
      scheduleBadge();
      const status = await bridge.status();
      if (!status.paired) return { state: 'unpaired', logins: [] };
      if (status.state !== 'unlocked') return { state: status.state, logins: [] };
      const r = await bridge.request('logins', { url });
      return { state: 'unlocked', logins: r.logins };
    }
    case 'credential':
      return bridge.request('fill', { url, item: msg.item });
    case 'totp':
      return bridge.request('totp', { url, item: msg.item });
    case 'generate':
      return bridge.request('generate', { generator: genOptions((await chrome.storage.local.get('generator')).generator) });
    case 'open':
      await bridge.launch();
      return bridge.request('open').catch(() => null);
    case 'username-step': {
      // First step of a two-step sign-in (username page, password on the next page).
      const username = String(msg.username || '').trim().slice(0, 512);
      if (username) await chrome.storage.session.set({ [`user:${tabId}`]: { url, username, at: Date.now() } });
      return null;
    }
    case 'candidate': {
      // A login form was submitted with these values.
      if (!msg.password || msg.password.length > 1024) return null;
      let username = String(msg.username || '').trim().slice(0, 512);
      if (!username) username = (await takeUsername(tabId, url)) || '';
      const status = await bridge.status();
      if (!status.paired || status.state !== 'unlocked') return null;
      const r = await bridge.request('check', { url, username, password: msg.password });
      if (r.status === 'same') return null;
      await setPending(tabId, { url, username, password: msg.password, status: r.status, item: r.item || null, title: r.title || '' });
      chrome.tabs.sendMessage(tabId, { type: 'show-save' }, { frameId: 0 }).catch(() => {});
      return null;
    }
    case 'pending-save': {
      if (sender.frameId !== 0) return null;
      const p = await takePending(tabId, url, false);
      if (p) return { username: p.username, status: p.status, title: p.title };
      // Back from a social sign-in in this tab (page reloaded on the site): ask now.
      const s = await getSocial(tabId);
      if (!s || (!s.ready && !s.left)) return null;
      const ready = await socialReady(tabId, url);
      return ready && { kind: 'social', provider: ready.provider, site: siteLabel(url) };
    }
    case 'save-decision': {
      if (sender.frameId !== 0) return null;
      const p = await takePending(tabId, url, true);
      if (p) {
        if (!msg.save) return null;
        // "Save as new" keeps the existing login and adds another one.
        const item = msg.asNew ? undefined : p.item || undefined;
        return bridge.request('save', { url: p.url, username: p.username, password: p.password, item, title: '' });
      }
      const s = await getSocial(tabId);
      await chrome.storage.session.remove(`social:${tabId}`);
      // "Not now" is remembered until the browser closes, so it doesn't ask on every sign-in.
      if (s?.ready && !msg.save) await chrome.storage.session.set({ [`socialNo:${siteKey(hostOf(s.url))}|${s.provider}`]: true });
      if (!s?.ready || !msg.save || siteKey(hostOf(s.url)) !== siteKey(hostOf(url))) return null;
      return bridge.request('save_social', { url, field: s.provider, username: '' });
    }
    case 'social-click': {
      // Any frame (Google's button lives in its own iframe); the site is the TAB's.
      const provider = PROVIDERS.includes(msg.provider) ? msg.provider : null;
      const tabUrl = sender.tab?.url;
      if (!provider || !isWebUrl(tabUrl) || PROVIDER_SITES.has(siteKey(hostOf(tabUrl)))) return null;
      await chrome.storage.session.set({ [`social:${tabId}`]: { url: tabUrl, provider, at: Date.now(), left: false, popup: null, ready: false } });
      return null;
    }
    case 'social-done':
      // The button went away without leaving the page (FedCM prompt, in-page popup).
      setTimeout(() => offerSocial(tabId), 1200);
      return null;
    // Passkeys (top frame only; requests come from passkeys.js after a user click).
    case 'passkey-state': {
      if (sender.frameId !== 0) throw new BridgeError('forbidden');
      const status = await bridge.status();
      return status.paired ? status.state : status.state === 'unlocked' || status.state === 'locked' ? 'unpaired' : status.state;
    }
    case 'passkey-list': {
      if (sender.frameId !== 0) throw new BridgeError('forbidden');
      const status = await bridge.status();
      if (!status.paired || status.state !== 'unlocked') return { state: status.paired ? status.state : 'unpaired', passkeys: [] };
      const r = await bridge.request('passkeys', { url, rpId: String(msg.rpId || ''), allow: strList(msg.allow) });
      return { state: 'unlocked', passkeys: r.passkeys };
    }
    case 'passkey-assert':
      if (sender.frameId !== 0) throw new BridgeError('forbidden');
      return bridge.request('passkey_get', { url, item: msg.item, rpId: String(msg.rpId || ''), challenge: String(msg.challenge || ''), allow: strList(msg.allow) });
    case 'passkey-create': {
      if (sender.frameId !== 0) throw new BridgeError('forbidden');
      const rpId = String(msg.rpId || '');
      const exclude = strList(msg.exclude);
      if (exclude.length) {
        const r = await bridge.request('passkeys', { url, rpId, allow: exclude });
        if (r.passkeys.length) throw new BridgeError('exists');
      }
      return bridge.request('passkey_create', {
        url, rpId, challenge: String(msg.challenge || ''), userHandle: String(msg.userHandle || ''),
        username: String(msg.userName || ''), title: String(msg.rpName || ''),
      });
    }
    default:
      throw new BridgeError('unknown');
  }
}

/** Generator options from the popup / inline menu, reduced to known keys (the app clamps). */
function genOptions(o) {
  if (!o || typeof o !== 'object') return undefined;
  return {
    kind: o.kind === 'pin' ? 'pin' : 'random',
    length: Number.isInteger(o.length) ? o.length : 0,
    digits: o.digits !== false,
    symbols: o.symbols !== false,
  };
}

const strList = (v) => (Array.isArray(v) ? v : []).filter((x) => typeof x === 'string').slice(0, 64);

// ---------------------------------------------------------------- popup API

async function fromPopup(msg) {
  switch (msg.type) {
    case 'state': {
      scheduleBadge();
      const tab = await activeTab();
      const status = await bridge.status();
      let logins = [];
      if (status.paired && status.state === 'unlocked' && isWebUrl(tab?.url)) {
        logins = (await bridge.request('logins', { url: tab.url }).catch(() => ({ logins: [] }))).logins;
      }
      return { ...status, url: isWebUrl(tab?.url) ? tab.url : null, logins };
    }
    case 'pair':
      return bridge.pair(deviceName(), (code) => chrome.runtime.sendMessage({ type: 'pair-code', code }).catch(() => {}));
    case 'unpair':
      return bridge.unpair();
    case 'launch':
      await bridge.launch();
      return bridge.request('open').catch(() => null);
    case 'fill': {
      const tab = await activeTab();
      if (!tab?.id || !isWebUrl(tab.url)) throw new BridgeError('bad_url');
      const social = PROVIDERS.includes(msg.social) ? msg.social : undefined;
      const filled = await chrome.tabs.sendMessage(tab.id, { type: 'fill', item: msg.item, social }).catch(() => false);
      if (!filled) throw new BridgeError('no_fields');
      return null;
    }
    case 'copy': {
      // The APP copies (auto-cleared, kept out of clipboard history); the secret never
      // reaches the popup. The app checks the item belongs to the active tab's site.
      const tab = await activeTab();
      if (!isWebUrl(tab?.url)) throw new BridgeError('bad_url');
      if (!['username', 'password', 'totp'].includes(msg.field)) throw new BridgeError('bad_request');
      await bridge.request('copy', { url: tab.url, item: msg.item, field: msg.field });
      return null;
    }
    case 'generate':
      return (await bridge.request('generate', { generator: genOptions(msg.options) })).password;
    case 'fill-password': {
      // A password the user just generated in the popup → the active tab's password field.
      const tab = await activeTab();
      if (!tab?.id || !isWebUrl(tab.url)) throw new BridgeError('bad_url');
      if (typeof msg.password !== 'string' || !msg.password || msg.password.length > 256) throw new BridgeError('bad_request');
      const filled = await chrome.tabs.sendMessage(tab.id, { type: 'fill-password', password: msg.password }).catch(() => false);
      if (!filled) throw new BridgeError('no_fields');
      return null;
    }
    default:
      throw new BridgeError('unknown');
  }
}

chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (sender.id !== chrome.runtime.id) return false;
  if (['pair', 'unpair', 'launch', 'save-decision'].includes(msg.type)) setTimeout(scheduleBadge, 1500);
  const fromExtensionPage = !sender.tab && typeof sender.url === 'string' && sender.url.startsWith(POPUP);
  const handler = fromExtensionPage ? fromPopup(msg) : sender.tab ? fromContent(msg, sender) : Promise.reject(new BridgeError('forbidden'));
  Promise.resolve(handler).then((data) => sendResponse({ ok: true, data }), (e) => sendResponse({ ok: false, code: errCode(e) }));
  return true;
});

// ---------------------------------------------------------------- toolbar badge

// Number of saved logins for the active tab, only while paired and unlocked. Updated on
// tab switches and finished loads (debounced); the URL is only ever sent to the app.
const badges = new Map();
let badgeTimer = null;

async function updateBadge() {
  const tab = await activeTab().catch(() => null);
  if (!tab?.id) return;
  let text = '';
  if (isWebUrl(tab.url)) {
    const status = await bridge.status();
    if (status.paired && status.state === 'unlocked') {
      const r = await safe(() => bridge.request('logins', { url: tab.url }));
      const n = r.ok ? r.data.logins.length : 0;
      text = n ? String(Math.min(n, 99)) : '';
    } else if (status.paired && status.state === 'locked') {
      text = '🔒';
    }
  }
  if (badges.get(tab.id) === text) return;
  badges.set(tab.id, text);
  await chrome.action.setBadgeBackgroundColor({ color: '#0a6cff', tabId: tab.id }).catch(() => {});
  await chrome.action.setBadgeText({ text, tabId: tab.id }).catch(() => {});
}
function scheduleBadge() {
  clearTimeout(badgeTimer);
  badgeTimer = setTimeout(() => updateBadge().catch(() => {}), 400);
}
chrome.tabs.onActivated.addListener(scheduleBadge);
chrome.tabs.onUpdated.addListener((tabId, info, tab) => {
  // Chrome resets per-tab badges on navigation.
  if (info.status === 'loading') badges.delete(tabId);
  if (info.status === 'complete' && tab.active) scheduleBadge();
});
chrome.windows.onFocusChanged.addListener(scheduleBadge);

// ---------------------------------------------------------------- keyboard shortcut

chrome.commands.onCommand.addListener(async (command) => {
  if (command !== 'fill-login') return;
  const tab = await activeTab();
  if (!tab?.id || !isWebUrl(tab.url)) return;
  const r = await safe(() => bridge.request('logins', { url: tab.url }));
  if (!r.ok) {
    if (r.code === 'locked') await safe(() => bridge.request('open'));
    return;
  }
  const best = r.data.logins[0];
  if (best) chrome.tabs.sendMessage(tab.id, { type: 'fill', item: best.id, social: best.social }).catch(() => {});
});
