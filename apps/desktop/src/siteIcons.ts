import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

// In-memory cache of website icons (data: URLs) for the unlocked session. The
// backend keeps the encrypted on-disk cache and does the actual fetching.
const cache = new Map<string, string | null>();
const waiting = new Map<string, ((v: string | null) => void)[]>();
const queue: string[] = [];
let active = 0;
const MAX_PARALLEL = 4;

export function clearIconCache() {
  cache.clear();
}

function pump() {
  while (active < MAX_PARALLEL && queue.length) {
    const url = queue.shift()!;
    active++;
    invoke<{ dataUrl: string | null }>('site_icon', { url })
      .then((r) => r.dataUrl)
      .catch(() => null)
      .then((v) => {
        cache.set(url, v);
        for (const cb of waiting.get(url) ?? []) cb(v);
        waiting.delete(url);
        active--;
        pump();
      });
  }
}

/** Icon for the first URL of a login, or null (then the monogram is shown). */
export function useSiteIcon(url: string | undefined): string | null {
  const key = url?.trim() ?? '';
  const [icon, setIcon] = useState<string | null>(() => cache.get(key) ?? null);
  useEffect(() => {
    if (!key) { setIcon(null); return; }
    if (cache.has(key)) { setIcon(cache.get(key)!); return; }
    setIcon(null);
    let live = true;
    const cb = (v: string | null) => { if (live) setIcon(v); };
    if (waiting.has(key)) waiting.get(key)!.push(cb);
    else { waiting.set(key, [cb]); queue.push(key); pump(); }
    return () => { live = false; };
  }, [key]);
  return icon;
}
