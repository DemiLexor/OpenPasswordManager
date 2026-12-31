import { useSyncExternalStore } from 'react';
import { api } from './api';
import type { Item, ScanReport, Settings } from './types';

/** Last Watchtower online check, shared by Watchtower and the item details. */
type State = { report: ScanReport | null; running: boolean; error: boolean };
let state: State = { report: null, running: false, error: false };
const subs = new Set<() => void>();
const set = (patch: Partial<State>) => { state = { ...state, ...patch }; subs.forEach((f) => f()); };

export function useScan(): State {
  return useSyncExternalStore((f) => { subs.add(f); return () => subs.delete(f); }, () => state);
}

export async function runScan(includeEmails: boolean) {
  if (state.running) return;
  set({ running: true, error: false });
  try {
    set({ report: await api.watchtowerScan(includeEmails), running: false });
  } catch {
    set({ running: false, error: true });
  }
}

const DAY = 24 * 3600;

/** Loads the cached result; runs a new check if automatic checks are on and it's stale. */
export async function initScan(settings: Settings) {
  const cached = await api.watchtowerCached().catch(() => null);
  set({ report: cached, error: false });
  const stale = !cached || Date.now() / 1000 - cached.checkedAt > DAY;
  if (settings.breachAutoCheck && stale) runScan(settings.breachEmails);
}

export function resetScan() {
  set({ report: null, running: false, error: false });
}

export interface ItemAlerts {
  breachCount: number | null;
  site: ScanReport['compromised'][number] | null;
  emails: ScanReport['emails'];
}

/** Alerts for one item; a password changed after the check clears its alerts. */
export function alertsFor(report: ScanReport | null, item: Item): ItemAlerts | null {
  if (!report) return null;
  const changedAfter = (item.data.password_changed_at ?? 0) > report.checkedAt;
  const breachCount = changedAfter ? null : report.breached.find((b) => b.id === item.id)?.count ?? null;
  const site = changedAfter ? null : report.compromised.find((c) => c.id === item.id) ?? null;
  const emails = report.emails.filter((e) => e.items.includes(item.id));
  if (breachCount === null && !site && emails.length === 0) return null;
  return { breachCount, site, emails };
}
