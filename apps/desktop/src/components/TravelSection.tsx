import { useEffect, useState } from 'react';
import { Copy, Plane, Printer } from 'lucide-react';
import { createPortal } from 'react-dom';
import { api, errorCode } from '../api';
import { useI18n } from '../i18n';
import type { TravelStatus } from '../types';
import { formatDate, Modal, showToast } from './common';

/** Settings › Travel Mode: vaults not marked safe for travel leave this device. */
export function TravelSection({ onChanged }: { onChanged: () => void }) {
  const { t, lang } = useI18n();
  const [status, setStatus] = useState<TravelStatus | null>(null);
  const [dialog, setDialog] = useState<'enable' | 'disable' | null>(null);
  const refresh = () => api.travelStatus().then(setStatus).catch(() => {});
  useEffect(() => { refresh(); }, []);
  if (!status) return null;
  const done = () => { setDialog(null); refresh(); onChanged(); };

  return (
    <div className="settings-section">
      <h4>{t.travelTitle}</h4>
      <div className="settings-group">
        <div className="setting-row">
          <span className="grow">
            <Plane size={14} style={{ verticalAlign: -2, marginRight: 6 }} />
            {status.active ? t.travelOnSince.replace('{d}', formatDate(status.since ?? 0, lang)) : t.travelOff}
            <div className="muted small">
              {status.active ? t.travelHiddenCount.replace('{n}', String(status.hiddenVaults))
                : status.toHide.length ? t.travelWillHide.replace('{v}', status.toHide.join(', ')) : t.travelNothingToHide}
            </div>
          </span>
          {status.active
            ? <button className="btn" onClick={() => setDialog('disable')}>{t.travelDisable}</button>
            : <button className="btn primary" disabled={!status.toHide.length} onClick={() => setDialog('enable')}>{t.travelEnable}</button>}
        </div>
        <div className="setting-note">{t.travelNote}</div>
      </div>
      {dialog === 'enable' && <EnableDialog status={status} onClose={() => setDialog(null)} onDone={done} />}
      {dialog === 'disable' && <DisableDialog status={status} onClose={() => setDialog(null)} onDone={done} />}
    </div>
  );
}

function EnableDialog({ status, onClose, onDone }: { status: TravelStatus; onClose: () => void; onDone: () => void }) {
  const { t } = useI18n();
  const [pw, setPw] = useState('');
  const [keep, setKeep] = useState(true);
  const [copy, setCopy] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [result, setResult] = useState<{ code: string; hiddenItems: number; savedCopy: string | null } | null>(null);
  const [saved, setSaved] = useState(false);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true); setError('');
    try {
      const r = await api.travelEnable(pw, keep, copy);
      setPw('');
      setResult(r);
    } catch (err) {
      const c = errorCode(err);
      if (c !== 'canceled') setError(c === 'invalid_credentials' ? t.invalidCredentials : t.error);
    }
    setBusy(false);
  };

  if (result) {
    return (
      <Modal onClose={() => {}}>
        <h3>{t.travelEnabledTitle}</h3>
        <div className="stack">
          <p className="small">{t.travelEnabledText.replace('{n}', String(result.hiddenItems))}</p>
          {result.savedCopy && <p className="muted small" style={{ wordBreak: 'break-all' }}>{t.travelCopySaved}: {result.savedCopy}</p>}
          <p className="notice warn small">{t.travelCodeSave}</p>
          <div className="secret-key-box">{result.code}</div>
          {createPortal(
            <div className="print-only">
              <h1>OpenPassword — {t.travelCode}</h1>
              <p style={{ marginTop: 12 }}>{t.travelCodePrint}</p>
              <div className="kit-key">{result.code}</div>
              <p style={{ marginTop: 32, fontSize: 12 }}>{new Date().toLocaleDateString()}</p>
            </div>,
            document.body,
          )}
          <div className="row" style={{ gap: 8 }}>
            <button type="button" className="btn" onClick={() => api.copySecret(result.code).then(() => showToast(t.copied))}><Copy size={14} /> {t.copy}</button>
            <button type="button" className="btn" onClick={() => window.print()}><Printer size={14} /> {t.print}</button>
          </div>
          <label className="check-row small"><input type="checkbox" checked={saved} onChange={(e) => setSaved(e.target.checked)} /> {t.travelCodeSaved}</label>
          <div className="modal-actions"><button className="btn primary" disabled={!saved} onClick={onDone}>{t.done}</button></div>
        </div>
      </Modal>
    );
  }

  return (
    <Modal onClose={() => !busy && onClose()}>
      <h3>{t.travelEnable}</h3>
      <form className="stack" onSubmit={submit}>
        <p className="small">{t.travelEnableText}</p>
        <ul className="small" style={{ margin: 0 }}>{status.toHide.map((v) => <li key={v}>{v}</li>)}</ul>
        <label className="check-row small"><input type="checkbox" checked={keep} onChange={(e) => setKeep(e.target.checked)} /> {t.travelKeepLocal}</label>
        <label className="check-row small"><input type="checkbox" checked={copy} onChange={(e) => setCopy(e.target.checked)} /> {t.travelSaveCopy}</label>
        {!keep && !copy && <p className="notice warn small">{t.travelOnlyDevices}</p>}
        <p className="notice small">{t.travelBackupsNote}</p>
        <input type="password" autoFocus autoComplete="off" placeholder={t.masterPassword} value={pw} onChange={(e) => setPw(e.target.value)} />
        {error && <div className="error-text">{error}</div>}
        <div className="modal-actions">
          <button type="button" className="btn" disabled={busy} onClick={onClose}>{t.cancel}</button>
          <button className="btn primary" disabled={busy || !pw}>{busy ? t.working : t.travelEnable}</button>
        </div>
      </form>
    </Modal>
  );
}

function DisableDialog({ status, onClose, onDone }: { status: TravelStatus; onClose: () => void; onDone: () => void }) {
  const { t } = useI18n();
  const [code, setCode] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const run = async (withCode: boolean, pickFile: boolean) => {
    setBusy(true); setError('');
    try {
      const n = await api.travelDisable(withCode ? code : null, pickFile);
      showToast(withCode ? t.travelRestored.replace('{n}', String(n)) : t.travelFromDevicesDone);
      onDone();
    } catch (err) {
      const c = errorCode(err);
      if (c !== 'canceled') setError(c === 'invalid_credentials' ? t.travelWrongCode : c === 'travel_no_capsule' ? t.travelNoCapsule : t.error);
    }
    setBusy(false);
  };

  return (
    <Modal onClose={() => !busy && onClose()}>
      <h3>{t.travelDisable}</h3>
      <div className="stack">
        <p className="small">{t.travelDisableText}</p>
        <input className="mono" placeholder="OPT-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX" value={code} spellCheck={false} autoComplete="off"
          onChange={(e) => setCode(e.target.value)} />
        {error && <div className="error-text">{error}</div>}
        <div className="row" style={{ gap: 8, flexWrap: 'wrap' }}>
          {status.capsuleOnDevice && <button className="btn primary" disabled={busy || !code} onClick={() => run(true, false)}>{t.travelRestoreHere}</button>}
          <button className="btn" disabled={busy || !code} onClick={() => run(true, true)}>{t.travelRestoreFile}</button>
        </div>
        <hr />
        <p className="muted small">{t.travelFromDevicesText}</p>
        <div className="modal-actions">
          <button type="button" className="btn" disabled={busy} onClick={onClose}>{t.cancel}</button>
          <button className="btn" disabled={busy} onClick={() => run(false, false)}>{t.travelFromDevices}</button>
        </div>
      </div>
    </Modal>
  );
}
