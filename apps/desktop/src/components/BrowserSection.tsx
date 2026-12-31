import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { Copy, FolderOpen, Globe, ShieldCheck, Trash2 } from 'lucide-react';
import { api } from '../api';
import { useI18n } from '../i18n';
import type { BrowserStatus, Settings } from '../types';
import { askConfirm, formatDate, Modal, showToast } from './common';

/** Settings section: the Chrome/Edge extension (native messaging bridge). */
export function BrowserSection({ settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void }) {
  const { t, lang } = useI18n();
  const [status, setStatus] = useState<BrowserStatus | null>(null);

  const refresh = () => api.browserStatus().then(setStatus).catch(() => {});
  useEffect(() => {
    refresh();
    const un = listen('browser-pair-closed', () => setTimeout(refresh, 300));
    return () => { un.then((f) => f()); };
  }, [settings.browserIntegration]);

  const revoke = async (id: string, name: string) => {
    if (!(await askConfirm(t.browserRevokeConfirm.replace('{name}', name)))) return;
    await api.browserRevoke(id).catch(() => showToast(t.error));
    refresh();
  };

  return (
    <div className="settings-section">
      <h4>{t.browserSection}</h4>
      <div className="settings-group">
        <label className="setting-row" style={{ margin: 0, color: 'var(--text)', fontSize: 13.5, fontWeight: 400 }}>
          <span>{t.browserToggle}</span>
          <input type="checkbox" className="switch" checked={settings.browserIntegration}
            onChange={(e) => update({ browserIntegration: e.target.checked })} />
        </label>
        <div className="setting-note">{t.browserNote}</div>
        {settings.browserIntegration && (
          <>
            <div className="setting-note">
              <strong>{t.browserInstallTitle}</strong>
              <ol className="browser-steps">
                <li>{t.browserStep1}</li>
                <li>{t.browserStep2}</li>
                <li>{t.browserStep3}</li>
                <li>{t.browserStep4}</li>
              </ol>
            </div>
            <div className="setting-row">
              <span className="grow">
                {t.browserFolder}
                <div className="muted small" style={{ wordBreak: 'break-all' }}>{status?.extensionDir ?? t.browserFolderMissing}</div>
              </span>
              {status?.extensionDir && (
                <>
                  <button className="btn" onClick={() => navigator.clipboard.writeText(status.extensionDir!).then(() => showToast(t.browserPathCopied))}>
                    <Copy size={14} />
                  </button>
                  <button className="btn" onClick={() => api.browserOpenExtensionDir().catch(() => showToast(t.error))}>
                    <FolderOpen size={14} /> {t.browserOpenFolder}
                  </button>
                </>
              )}
            </div>
            <div className="setting-row">
              <span className="grow">{t.browserPairings}</span>
            </div>
            {status?.pairings.length === 0 && <div className="setting-note">{t.browserNoPairings}</div>}
            {status?.pairings.map((p) => (
              <div className="setting-row" key={p.id}>
                <span className="device-row">
                  <Globe size={16} />
                  <span>
                    {p.name}
                    <div className="muted small">
                      {t.browserPairedOn}: {formatDate(p.createdAt, lang)}
                      {p.lastUsed > 0 && <> · {t.browserLastUsed}: {formatDate(p.lastUsed, lang)}</>}
                    </div>
                  </span>
                </span>
                <button className="icon-btn" style={{ color: 'var(--danger)' }} title={t.browserRevoke} onClick={() => revoke(p.id, p.name)}>
                  <Trash2 size={15} />
                </button>
              </div>
            ))}
          </>
        )}
      </div>
    </div>
  );
}

interface PairRequest { requestId: string; name: string; code: string }

/** Global: asks the user to approve a browser extension that wants to connect. */
export function BrowserPairPrompt() {
  const { t } = useI18n();
  const [req, setReq] = useState<PairRequest | null>(null);

  useEffect(() => {
    const a = listen<PairRequest>('browser-pair-request', (e) => setReq(e.payload));
    const b = listen<{ requestId: string }>('browser-pair-closed', (e) => setReq((r) => (r?.requestId === e.payload.requestId ? null : r)));
    return () => { a.then((f) => f()); b.then((f) => f()); };
  }, []);

  if (!req) return null;
  const answer = (approve: boolean) => {
    api.browserPairRespond(req.requestId, approve).catch(() => {});
    if (approve) showToast(t.browserPaired);
    setReq(null);
  };
  return (
    <Modal small onClose={() => answer(false)}>
      <div className="stack">
        <h3 className="row" style={{ gap: 8 }}><ShieldCheck size={20} /> {t.browserPairTitle}</h3>
        <p className="muted small" style={{ lineHeight: 1.5 }}>{t.browserPairText.replace('{name}', req.name)}</p>
        <div className="pair-code">{req.code}</div>
        <div className="notice warn small">{t.browserPairWarn}</div>
        <div className="modal-actions">
          <button className="btn" onClick={() => answer(false)}>{t.browserDeny}</button>
          <button className="btn primary" autoFocus={false} onClick={() => answer(true)}>{t.browserAllow}</button>
        </div>
      </div>
    </Modal>
  );
}
