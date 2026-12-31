import { useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Minus, Plus, X } from 'lucide-react';
import { useI18n } from '../i18n';

/** macOS-style window buttons for the custom (undecorated) title bar. */
export function TrafficLights() {
  const { t } = useI18n();
  const w = getCurrentWindow();
  return (
    <div className="traffic">
      <button className="close" title={t.close} aria-label={t.close} onClick={() => w.close()}><X size={8} strokeWidth={3.5} /></button>
      <button className="min" title={t.minimize} aria-label={t.minimize} onClick={() => w.minimize()}><Minus size={8} strokeWidth={3.5} /></button>
      <button className="max" title={t.maximize} aria-label={t.maximize} onClick={() => w.toggleMaximize()}><Plus size={8} strokeWidth={3.5} /></button>
    </div>
  );
}

/** Draggable strip with the window buttons, for full-screen layouts (auth screens). */
export function ChromeBar() {
  return (
    <div className="chrome-bar" data-tauri-drag-region>
      <TrafficLights />
    </div>
  );
}

/** Greys out the traffic lights when the window loses focus, like macOS. */
export function useWindowFocusClass() {
  useEffect(() => {
    const un = getCurrentWindow().onFocusChanged(({ payload }) => document.body.classList.toggle('blurred', !payload));
    return () => { un.then((f) => f()); };
  }, []);
}
