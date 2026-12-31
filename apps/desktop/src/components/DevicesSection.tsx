import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { KeyRound, Laptop, Link2, RefreshCw, ShieldOff, Smartphone, Wifi } from 'lucide-react';
import { api } from '../api';
import { useI18n } from '../i18n';
import type { LanStatus, Settings } from '../types';
import { formatDate, Modal, showToast } from './common';
import { RejoinDialog, RevokeDialog } from './RevokeDialogs';

/** Settings section: sync with this account's other devices on the local network. */
export function DevicesSection({ settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void }) {
  const { t, lang } = useI18n();
  const [status, setStatus] = useState<LanStatus | null>(null);
  const [adding, setAdding] = useState(false);
  const [dialog, setDialog] = useState<'revoke' | 'rejoin' | null>(null);

  const refresh = () => api.lanStatus().then(setStatus).catch(() => {});
  useEffect(() => {
    refresh();
    const timer = setInterval(refresh, 3000);
    const un = listen('lan-status', refresh);
    return () => { clearInterval(timer); un.then((f) => f()); };
  }, []);

  return (
    <div className="settings-section">
      <h4>{t.lanSync}</h4>
      <div className="settings-group">
        <label className="setting-row" style={{ margin: 0, color: 'var(--text)', fontSize: 13.5, fontWeight: 400 }}>
          <span>{t.lanSyncToggle}</span>
          <input type="checkbox" className="switch" checked={settings.lanSync} onChange={(e) => update({ lanSync: e.target.checked })} />
        </label>
        <div className="setting-note">{t.lanSyncNote}</div>
        <div className="setting-row">
          <span className="device-row"><Laptop size={16} /> <span>{status?.deviceName ?? '—'} <span className="muted small">({t.thisDevice})</span></span></span>
          {settings.lanSync && (
            <button className="btn" onClick={() => api.lanSyncNow().then(() => showToast(t.syncing)).catch(() => showToast(t.error))}>
              <RefreshCw size={14} /> {t.syncNow}
            </button>
          )}
        </div>
        {status?.peers.map((p) => (
          <div className="setting-row" key={p.name}>
            <span className="device-row"><Wifi size={16} /> <span>{p.name}</span></span>
            <span className={p.error ? 'error-text small' : 'muted small'}>
              {p.error ? t.deviceUnreachable : p.lastSync ? `${t.lastSynced}: ${formatDate(p.lastSync, lang)}` : t.waiting}
            </span>
          </div>
        ))}
        {settings.lanSync && status && status.peers.length === 0 && <div className="setting-note">{t.noDevicesYet}</div>}
        <div className="setting-row">
          <span>{t.addDevice}</span>
          <button className="btn" onClick={() => setAdding(true)}><Smartphone size={14} /> {t.addDevice}…</button>
        </div>
      </div>
      <h4 style={{ marginTop: 22 }}>{t.revokeSection}</h4>
      <div className="settings-group">
        <div className="setting-row">
          <span className="device-row"><ShieldOff size={16} /> <span>{t.revokeTitle}</span></span>
          <button className="btn danger" onClick={() => setDialog('revoke')}><KeyRound size={14} /> {t.revokeOpen}</button>
        </div>
        <div className="setting-note">{t.revokeNote}</div>
        <div className="setting-row">
          <span className="device-row"><Link2 size={16} /> <span>{t.rejoinTitle}</span></span>
          <button className="btn" onClick={() => setDialog('rejoin')}>{t.rejoinOpen}</button>
        </div>
        <div className="setting-note">{t.rejoinNote}</div>
      </div>
      {dialog === 'revoke' && <RevokeDialog onClose={() => { setDialog(null); refresh(); }} />}
      {dialog === 'rejoin' && <RejoinDialog onClose={() => { setDialog(null); refresh(); }} />}
      {adding && <AddDeviceDialog onClose={() => { api.pairingCancel().catch(() => {}); setAdding(false); refresh(); }} />}
    </div>
  );
}

function AddDeviceDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const [code, setCode] = useState<string | null>(null);
  const [left, setLeft] = useState(300);
  const [state, setState] = useState<'waiting' | 'done' | 'failed' | 'error'>('waiting');
  const [joined, setJoined] = useState('');

  useEffect(() => {
    api.pairingStart().then(setCode).catch(() => setState('error'));
    const a = listen<string>('pairing-done', (e) => { setJoined(e.payload); setState('done'); });
    const b = listen('pairing-failed', () => setState('failed'));
    return () => { a.then((f) => f()); b.then((f) => f()); };
  }, []);
  useEffect(() => {
    if (state !== 'waiting' || !code) return;
    const timer = setInterval(() => setLeft((l) => Math.max(0, l - 1)), 1000);
    return () => clearInterval(timer);
  }, [state, code]);

  return (
    <Modal onClose={onClose}>
      <h3>{t.addDevice}</h3>
      {state === 'done' ? (
        <div className="stack">
          <div className="notice">{t.pairingDone.replace('{name}', joined)}</div>
          <div className="modal-actions"><button className="btn primary" onClick={onClose}>{t.done}</button></div>
        </div>
      ) : (
        <div className="stack">
          <ol className="steps">
            <li>{t.pairStep1}</li>
            <li>{t.pairStep2}</li>
            <li>{t.pairStep3}</li>
          </ol>
          {state === 'error' && <div className="error-text">{t.lanUnavailable}</div>}
          {state === 'failed' && <div className="error-text">{t.pairingFailed}</div>}
          {code && state === 'waiting' && left > 0 && (
            <>
              <div className="pair-code">{code}</div>
              <div className="muted small" style={{ textAlign: 'center' }}>{t.codeExpires.replace('{s}', `${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`)}</div>
            </>
          )}
          {(left === 0 || state === 'failed') && (
            <button className="btn" onClick={() => { setState('waiting'); setLeft(300); api.pairingStart().then(setCode).catch(() => setState('error')); }}>{t.newCode}</button>
          )}
          <div className="notice warn small">{t.pairSecurityNote}</div>
          <div className="modal-actions"><button className="btn" onClick={onClose}>{t.cancel}</button></div>
        </div>
      )}
    </Modal>
  );
}
