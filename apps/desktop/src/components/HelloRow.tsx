import { useEffect, useState } from 'react';
import { Fingerprint } from 'lucide-react';
import { api, errorCode } from '../api';
import { useI18n } from '../i18n';
import type { HelloStatus } from '../types';
import { Modal, showToast } from './common';

/** Settings › Security: unlock with Windows Hello. */
export function HelloRow() {
  const { t } = useI18n();
  const [status, setStatus] = useState<HelloStatus | null>(null);
  const [asking, setAsking] = useState(false);
  const [pw, setPw] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const refresh = () => api.helloStatus().then(setStatus).catch(() => {});
  useEffect(() => { refresh(); }, []);
  if (!status) return null;

  const toggle = async (on: boolean) => {
    if (on) { setAsking(true); return; }
    await api.helloDisable().catch(() => {});
    showToast(t.helloDisabled);
    refresh();
  };

  const enable = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      await api.helloEnable(pw);
      setAsking(false);
      setPw('');
      showToast(t.helloEnabled);
      refresh();
    } catch (err) {
      const c = errorCode(err);
      setError(c === 'invalid_credentials' ? t.invalidCredentials : c === 'hello_canceled' ? t.helloCanceled
        : c === 'hello_unavailable' ? t.helloUnavailable : t.helloFailed);
    }
    setBusy(false);
  };

  return (
    <>
      <label className="setting-row" style={{ margin: 0, color: 'var(--text)', fontSize: 13.5, fontWeight: 400 }}>
        <span className="grow">
          <Fingerprint size={14} style={{ verticalAlign: -2, marginRight: 6 }} />{t.helloTitle}
          <div className="muted small">{status.available ? t.helloNote.replace('{d}', String(status.maxDays)) : t.helloUnavailable}</div>
        </span>
        <input type="checkbox" className="switch" disabled={!status.available && !status.enabled} checked={status.enabled}
          onChange={(e) => toggle(e.target.checked)} />
      </label>
      {asking && (
        <Modal small onClose={() => !busy && setAsking(false)}>
          <form onSubmit={enable} style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
            <h3 style={{ margin: 0 }}>{t.helloEnableTitle}</h3>
            <p className="muted small" style={{ margin: 0 }}>{t.helloEnableText}</p>
            <input type="password" autoFocus autoComplete="off" placeholder={t.masterPassword} value={pw} onChange={(e) => setPw(e.target.value)} />
            {error && <div className="error-text">{error}</div>}
            <div style={{ display: 'flex', gap: 8, justifyContent: 'flex-end' }}>
              <button type="button" className="btn" disabled={busy} onClick={() => setAsking(false)}>{t.cancel}</button>
              <button className="btn primary" disabled={busy || !pw}>{busy ? t.unlocking : t.helloEnableTitle}</button>
            </div>
          </form>
        </Modal>
      )}
    </>
  );
}
