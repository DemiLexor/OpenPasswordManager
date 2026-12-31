import { useEffect, useMemo, useState } from 'react';
import {
  Activity, BarChart3, ChevronRight, Clock, Fingerprint, Globe, KeyRound, Mail, Repeat, ServerCrash, ShieldAlert,
  ShieldCheck, type LucideIcon,
} from 'lucide-react';
import { api } from '../api';
import { ItemIcon } from '../categories';
import { categoryLabels, useI18n } from '../i18n';
import { runScan, useScan } from '../scan';
import type { Category, ItemSummary, Settings, WatchtowerReport } from '../types';
import { formatDate, showToast } from './common';

interface Props {
  items: ItemSummary[];
  settings: Settings;
  onSettings: (s: Settings) => void;
  onShow: (ids: string[], label: string) => void;
}

/** The analysis runs in Rust; the UI only receives item ids, never passwords. */
export function Watchtower({ items, settings, onSettings, onShow }: Props) {
  const { t } = useI18n();
  const [r, setR] = useState<WatchtowerReport | null>(null);
  useEffect(() => { api.watchtowerReport().then(setR).catch(() => setR(null)); }, []);
  if (!r) return <div className="page" />;

  const color = r.score >= 800 ? 'var(--success)' : r.score >= 500 ? 'var(--warning)' : 'var(--danger)';
  const metrics: [string, string, string[], boolean, LucideIcon][] = [
    [t.weakPasswords, t.weakPasswordsDesc, r.weak, true, KeyRound],
    [t.reusedPasswords, t.reusedPasswordsDesc, r.reused, true, Repeat],
    [t.insecureSites, t.insecureSitesDesc, r.insecure, true, Globe],
    [t.oldPasswords, t.oldPasswordsDesc, r.old, true, Clock],
    [t.with2fa, t.with2faDesc, r.twoFactor, false, ShieldCheck],
    [t.passkeysMetric, t.passkeysMetricDesc, r.passkeys ?? [], false, Fingerprint],
  ];
  const radius = 50, c = 2 * Math.PI * radius;
  return (
    <div className="page">
      <div className="page-inner wide">
        <div className="card score">
          <div className="score-ring">
            <svg width="116" height="116" viewBox="0 0 116 116">
              <circle cx="58" cy="58" r={radius} stroke="var(--field-bg)" strokeWidth="9" fill="none" />
              <circle cx="58" cy="58" r={radius} stroke={color} strokeWidth="9" fill="none" strokeLinecap="round"
                strokeDasharray={c} strokeDashoffset={c * (1 - r.score / 1000)} transform="rotate(-90 58 58)"
                style={{ transition: 'stroke-dashoffset .8s ease-out' }} />
            </svg>
            <div className="val"><span className="num" style={{ color }}>{r.score}</span><span className="small muted">/ 1000</span></div>
          </div>
          <div>
            <div style={{ fontWeight: 650, fontSize: 17 }}>{t.securityScore}</div>
            <div className="muted" style={{ marginTop: 4, lineHeight: 1.5 }}>{t.watchtowerIntro}</div>
          </div>
        </div>
        <div className="metrics">
          {metrics.map(([label, desc, ids, bad, Icon]) => {
            const n = new Set(ids).size;
            const alert = bad && n > 0;
            return (
              <button className="metric" key={label} disabled={n === 0} onClick={() => onShow([...new Set(ids)], label)}>
                <div className="mhead"><Icon size={16} color={alert ? 'var(--danger)' : !bad && n ? 'var(--success)' : undefined} /> {label}</div>
                <div className="row">
                  <span className="num" style={{ color: alert ? 'var(--danger)' : undefined }}>{n}</span>
                  <span className="spacer" />
                  {n > 0 && <span className="link row" style={{ gap: 2 }}>{t.showItems} <ChevronRight size={14} /></span>}
                </div>
                <div className="metric-desc">{desc}</div>
              </button>
            );
          })}
        </div>
        <BreachCenter settings={settings} onSettings={onSettings} onShow={onShow} />
        <Analytics items={items} onShow={onShow} />
      </div>
    </div>
  );
}

function BreachCenter({ settings, onSettings, onShow }: Omit<Props, 'items'>) {
  const { t, lang } = useI18n();
  const { report, running, error } = useScan();
  const update = (patch: Partial<Settings>) => {
    const next = { ...settings, ...patch };
    api.setSettings(next).then(() => onSettings(next)).catch(() => showToast(t.error));
  };
  const pwIds = report ? [...new Set(report.breached.map((b) => b.id))] : [];
  const siteIds = report ? report.compromised.map((c) => c.id) : [];
  const exposed = report?.emails ?? [];
  const totalAlerts = pwIds.length + siteIds.length + exposed.length;

  return (
    <div className="card breach-card">
      <div className="mhead">
        <ShieldAlert size={18} color={totalAlerts ? 'var(--danger)' : undefined} /> {t.breachCenter}
        <span className="spacer" />
        {report && <span className="muted small" style={{ fontWeight: 400 }}>{t.lastChecked}: {formatDate(report.checkedAt, lang)}</span>}
      </div>
      <p className="muted small">{t.breachCenterIntro}</p>

      {report && (
        <div className="breach-results">
          <BreachRow icon={KeyRound} title={t.breachTitle} n={pwIds.length} ok={t.breachNone}
            text={t.breachFound(pwIds.length)} onShow={() => onShow(pwIds, t.breachTitle)}
            note={report.failed > 0 ? t.breachPartial : undefined} />
          <BreachRow icon={ServerCrash} title={t.sitesTitle} n={siteIds.length} ok={report.sitesChecked ? t.sitesNone : t.sitesUnavailable}
            text={t.sitesFound(siteIds.length)} onShow={() => onShow(siteIds, t.sitesTitle)}>
            {report.compromised.slice(0, 6).map((c) => (
              <div key={c.id} className="breach-line"><b>{c.title}</b> <span className="muted">({c.domain})</span> · {t.breachedOn} {c.breachDate}</div>
            ))}
          </BreachRow>
          {settings.breachEmails || exposed.length > 0 || report.emailsChecked > 0 ? (
            <BreachRow icon={Mail} title={t.emailsTitle} n={exposed.length}
              ok={report.emailsChecked ? t.emailsNone(report.emailsChecked) : t.emailsNotChecked}
              text={t.emailsFound(exposed.length)} onShow={() => onShow([...new Set(exposed.flatMap((e) => e.items))], t.emailsTitle)}
              note={report.emailsFailed ? t.breachPartial : undefined}>
              {exposed.map((e) => (
                <div key={e.email} className="breach-line">
                  <b>{e.email}</b> — {e.breaches.length} {t.breachesWord}
                  <div className="chips">
                    {e.breaches.slice(0, 12).map((b) => (
                      <span key={b.name} className={`chip${b.passwords ? ' danger' : ''}`} title={b.breachDate}>{b.title}</span>
                    ))}
                    {e.breaches.length > 12 && <span className="chip">+{e.breaches.length - 12}</span>}
                  </div>
                </div>
              ))}
            </BreachRow>
          ) : null}
        </div>
      )}
      {error && <p className="small" style={{ color: 'var(--danger)' }}>{t.breachError}</p>}

      <div className="row" style={{ gap: 8, marginTop: 4 }}>
        <button className="btn primary" disabled={running} onClick={() => runScan(settings.breachEmails)}>
          {running ? t.breachChecking : t.breachCheck}
        </button>
        {running && settings.breachEmails && <span className="muted small">{t.emailsSlow}</span>}
      </div>
      <label className="check-row small">
        <input type="checkbox" className="switch" checked={settings.breachAutoCheck} onChange={(e) => update({ breachAutoCheck: e.target.checked })} />
        {t.breachAuto}
      </label>
      <label className="check-row small">
        <input type="checkbox" className="switch" checked={settings.breachEmails} onChange={(e) => update({ breachEmails: e.target.checked })} />
        <span>{t.breachEmailsToggle}<br /><span className="muted">{t.breachEmailsNote}</span></span>
      </label>
    </div>
  );
}

function BreachRow({ icon: Icon, title, n, ok, text, note, onShow, children }: {
  icon: LucideIcon; title: string; n: number; ok: string; text: string; note?: string; onShow: () => void; children?: React.ReactNode;
}) {
  const { t } = useI18n();
  return (
    <div className="breach-row">
      <Icon size={17} color={n ? 'var(--danger)' : 'var(--success)'} />
      <div className="grow">
        <div style={{ fontWeight: 600 }}>{title}</div>
        <div className="small" style={{ color: n ? 'var(--danger)' : 'var(--text-2)' }}>{n ? text : ok}</div>
        {note && <div className="muted small">{note}</div>}
        {n > 0 && children}
      </div>
      {n > 0 && <button className="btn" onClick={onShow}>{t.showItems} <ChevronRight size={14} /></button>}
    </div>
  );
}

const WEEKS = 26;
const DAY_MS = 86400000;

function Analytics({ items, onShow }: { items: ItemSummary[]; onShow: (ids: string[], label: string) => void }) {
  const { t, lang } = useI18n();
  const live = useMemo(() => items.filter((i) => !i.archived), [items]);

  const heat = useMemo(() => {
    const today = new Date();
    today.setHours(0, 0, 0, 0);
    // Columns start on Monday so rows are weekdays.
    const end = today.getTime();
    const startDay = new Date(end - (WEEKS * 7 - 1) * DAY_MS);
    const offset = (startDay.getDay() + 6) % 7;
    const start = startDay.getTime() - offset * DAY_MS;
    const counts = new Map<number, number>();
    const bump = (unix: number) => {
      const d = new Date(unix * 1000);
      d.setHours(0, 0, 0, 0);
      if (d.getTime() >= start && d.getTime() <= end) counts.set(d.getTime(), (counts.get(d.getTime()) ?? 0) + 1);
    };
    live.forEach((i) => { bump(i.createdAt); if (i.updatedAt - i.createdAt > 60) bump(i.updatedAt); });
    const cols: { day: number; n: number }[][] = [];
    for (let day = start; day <= end; day += DAY_MS) {
      const idx = Math.floor((day - start) / DAY_MS / 7);
      (cols[idx] ??= []).push({ day, n: counts.get(day) ?? 0 });
    }
    const max = Math.max(1, ...counts.values());
    const total = [...counts.values()].reduce((a, b) => a + b, 0);
    return { cols, max, total };
  }, [live]);

  const top = (keyOf: (i: ItemSummary) => string | null) => {
    const m = new Map<string, string[]>();
    live.forEach((i) => { const k = keyOf(i); if (k) m.set(k, [...(m.get(k) ?? []), i.id]); });
    return [...m.entries()].sort((a, b) => b[1].length - a[1].length).slice(0, 6);
  };
  const domains = useMemo(() => top((i) => {
    const u = i.urls[0];
    if (!u) return null;
    const m = u.match(/^(?:[a-z][a-z0-9+.-]*:\/\/)?(?:[^@/]*@)?([^/:?#]+)/i);
    return m ? m[1].toLowerCase().replace(/^www\./, '') : null;
  }), [live]); // eslint-disable-line react-hooks/exhaustive-deps
  const emails = useMemo(() => top((i) => (i.username?.includes('@') ? i.username.trim().toLowerCase() : null)), [live]); // eslint-disable-line react-hooks/exhaustive-deps
  const cats = useMemo(() => {
    const m = new Map<Category, string[]>();
    live.forEach((i) => m.set(i.category, [...(m.get(i.category) ?? []), i.id]));
    return [...m.entries()].sort((a, b) => b[1].length - a[1].length);
  }, [live]);

  const level = (n: number) => (n === 0 ? 0 : Math.min(4, Math.ceil((n / heat.max) * 4)));
  const dayLabels = lang === 'es' ? ['Lun', '', 'Mié', '', 'Vie', '', ''] : ['Mon', '', 'Wed', '', 'Fri', '', ''];
  const fmt = (ms: number) => new Date(ms).toLocaleDateString(lang, { day: 'numeric', month: 'short' });

  return (
    <>
      <div className="section-head"><BarChart3 size={18} /> {t.analyticsTitle}</div>
      <div className="card analytics-card">
        <div className="mhead"><Activity size={16} /> {t.heatmapTitle} <span className="spacer" /><span className="muted small" style={{ fontWeight: 400 }}>{heat.total} {t.heatmapChanges}</span></div>
        <div className="heatmap">
          <div className="heat-days">{dayLabels.map((d, i) => <span key={i}>{d}</span>)}</div>
          <div className="heat-grid">
            {heat.cols.map((col, ci) => (
              <div key={ci} className="heat-col">
                {col.map((cell) => <span key={cell.day} className={`heat l${level(cell.n)}`} title={`${fmt(cell.day)}: ${cell.n}`} />)}
              </div>
            ))}
          </div>
        </div>
        <div className="heat-legend small muted">{t.heatmapLess} {[0, 1, 2, 3, 4].map((l) => <span key={l} className={`heat l${l}`} />)} {t.heatmapMore}</div>
      </div>
      <div className="analytics-grid">
        <BarList icon={Globe} title={t.topDomains} rows={domains} onShow={onShow} />
        <BarList icon={Mail} title={t.topEmails} rows={emails} onShow={onShow} />
      </div>
      <div className="card analytics-card">
        <div className="mhead">{t.byCategory}</div>
        <div className="cat-grid">
          {cats.map(([c, ids]) => (
            <button key={c} className="cat-tile" onClick={() => onShow(ids, categoryLabels[lang][c])}>
              <ItemIcon category={c} title={categoryLabels[lang][c]} />
              <div><div className="num">{ids.length}</div><div className="muted small">{categoryLabels[lang][c]}</div></div>
            </button>
          ))}
          {cats.length === 0 && <span className="muted small">{t.noData}</span>}
        </div>
      </div>
    </>
  );
}

function BarList({ icon: Icon, title, rows, onShow }: {
  icon: LucideIcon; title: string; rows: [string, string[]][]; onShow: (ids: string[], label: string) => void;
}) {
  const { t } = useI18n();
  const max = rows[0]?.[1].length ?? 1;
  return (
    <div className="card analytics-card">
      <div className="mhead"><Icon size={16} /> {title}</div>
      {rows.length === 0 && <span className="muted small">{t.noData}</span>}
      {rows.map(([k, ids]) => (
        <button key={k} className="bar-row" onClick={() => onShow(ids, k)}>
          <div className="row"><span className="ellipsis grow" style={{ textAlign: 'left' }}>{k}</span><span className="muted small">{ids.length} {ids.length === 1 ? t.accountWord : t.accountsWord}</span></div>
          <div className="bar"><span style={{ width: `${(ids.length / max) * 100}%` }} /></div>
        </button>
      ))}
    </div>
  );
}
