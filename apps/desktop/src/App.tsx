import { clearIconCache } from './siteIcons';
import { useCallback, useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { api } from './api';
import { ConfirmHost, ToastHost } from './components/common';
import { dictionaries, I18nContext } from './i18n';
import { SetupScreen, UnlockScreen } from './screens/AuthScreens';
import { VaultScreen } from './screens/VaultScreen';
import { useWindowFocusClass } from './components/WindowControls';
import { BrowserPairPrompt } from './components/BrowserSection';
import { DevAccessPrompt } from './components/DeveloperSection';
import type { Settings, Status } from './types';

/** Resolves "system" against the OS preference and keeps <html data-theme> in sync. */
function useTheme(appearance: Settings['appearance'] | undefined) {
  useEffect(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const apply = () => {
      const dark = appearance === 'dark' || (appearance !== 'light' && mq.matches);
      document.documentElement.dataset.theme = dark ? 'dark' : 'light';
    };
    apply();
    mq.addEventListener('change', apply);
    return () => mq.removeEventListener('change', apply);
  }, [appearance]);
}

const ACTIVITY_PING_MS = 15_000;

export default function App() {
  const [status, setStatus] = useState<Status | null>(null);
  // Bumped on every lock so the unlocked tree (and all decrypted data in it) is unmounted.
  const [epoch, setEpoch] = useState(0);

  const refresh = useCallback(() => api.status().then(setStatus), []);
  useTheme(status?.settings.appearance);
  useWindowFocusClass();
  useEffect(() => { refresh(); }, [refresh]);
  // Icons reveal which sites are in the vault: forget them on every lock.
  useEffect(() => { clearIconCache(); }, [epoch]);

  const lock = useCallback(async () => {
    await api.lock().catch(() => {});
    setEpoch((e) => e + 1);
    await refresh();
  }, [refresh]);

  // Backend auto-lock notification.
  useEffect(() => {
    const un = listen('vault-locked', () => { setEpoch((e) => e + 1); refresh(); });
    return () => { un.then((f) => f()); };
  }, [refresh]);

  // Report user activity (throttled) so the backend postpones auto-lock.
  useEffect(() => {
    if (status?.state !== 'unlocked') return;
    let last = 0;
    const ping = () => {
      const now = Date.now();
      if (now - last > ACTIVITY_PING_MS) { last = now; api.activity().catch(() => {}); }
    };
    const events = ['mousemove', 'keydown', 'mousedown', 'wheel'] as const;
    events.forEach((e) => window.addEventListener(e, ping, { passive: true }));
    return () => events.forEach((e) => window.removeEventListener(e, ping));
  }, [status?.state]);

  // Disable the webview context menu (no "inspect", no "save image" on secrets).
  useEffect(() => {
    const h = (e: MouseEvent) => { if (!(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) e.preventDefault(); };
    window.addEventListener('contextmenu', h);
    return () => window.removeEventListener('contextmenu', h);
  }, []);

  const lang = status?.settings.language ?? 'es';
  const ctx = { t: dictionaries[lang], lang };

  return (
    <I18nContext.Provider value={ctx}>
      {status?.state === 'empty' && <SetupScreen onDone={refresh} />}
      {status?.state === 'locked' && <UnlockScreen key={epoch} remembersSecretKey={status.remembersSecretKey} onUnlocked={refresh}
          onRestored={() => { setEpoch((e) => e + 1); refresh(); }} />}
      {status?.state === 'unlocked' && (
        <VaultScreen key={epoch} settings={status.settings} integrityWarning={status.integrityWarning} onLock={lock}
          onIntegrityAck={() => api.acknowledgeIntegrity().then(refresh).catch(() => {})}
          onSettings={(settings) => setStatus((s) => (s ? { ...s, settings } : s))} />
      )}
      {status?.state === 'unlocked' && <BrowserPairPrompt />}
      {status?.state === 'unlocked' && <DevAccessPrompt />}
      <ToastHost />
      <ConfirmHost />
    </I18nContext.Provider>
  );
}
