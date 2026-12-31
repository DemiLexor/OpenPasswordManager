import { useEffect, useState } from 'react';
import { Copy, Eye, EyeOff, KeyRound, LifeBuoy, Printer, QrCode, RefreshCcw, ShieldAlert, Trash2, UserRound } from 'lucide-react';
import { api, errorCode } from '../api';
import { useI18n } from '../i18n';
import type { AccountInfo, Settings } from '../types';
import { Modal, showToast } from './common';
import { createPortal } from 'react-dom';

interface Props {
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  onChangePassword: () => void;
  onEmergencyKit: () => void;
  onNewSecretKey: () => void;
}

/** Account card: local profile, Secret Key, setup code and recovery code. */
export function AccountSection({ settings, update, onChangePassword, onEmergencyKit, onNewSecretKey }: Props) {
  const { t } = useI18n();
  const [info, setInfo] = useState<AccountInfo | null>(null);
  const [dialog, setDialog] = useState<'profile' | 'copy' | 'qr' | 'recovery' | 'removeRecovery' | null>(null);
  const [qr, setQr] = useState<string | null>(null);
  const refresh = () => api.accountInfo().then(setInfo).catch(() => {});
  useEffect(() => { refresh(); }, []);

  const name = settings.profileName || t.profileDefaultName;
  const masked = info?.secretKeyHint ? `${info.secretKeyHint}-•••••-•••••-•••••-••••••` : t.secretKeyNotSaved;

  return (
    <div className="settings-section">
      <h4>{t.account}</h4>
      <div className="account-grid">
        <div className="card profile-card">
          <Avatar settings={settings} size={76} />
          <div className="profile-name">{name}</div>
          {settings.profileEmail && <div className="muted small">{settings.profileEmail}</div>}
          <button className="btn primary block" onClick={() => setDialog('profile')}>{t.editDetails}</button>
          <div className="profile-actions">
            <button onClick={onChangePassword}>{t.changeMasterPassword}</button>
            <button onClick={onNewSecretKey}>{t.newSecretKey}</button>
            <button className="danger" onClick={async () => {
              await api.forgetSecretKey().then(() => { showToast(t.done); refresh(); }).catch(() => showToast(t.error));
            }}>{t.forgetSecretKey}</button>
          </div>
        </div>

        <div className="account-side">
          <div className="card key-card">
            <div className="grow" style={{ minWidth: 0 }}>
              <div className="field-label">SECRET KEY</div>
              <div className="mono key-mask">{masked}</div>
            </div>
            <button className="btn" onClick={onEmergencyKit} disabled={!info?.secretKeyHint}><Eye size={14} /> {t.show}</button>
            <button className="btn" onClick={() => setDialog('copy')} disabled={!info?.secretKeyHint}><Copy size={14} /> {t.copy}</button>
          </div>

          <div className="card key-card">
            <QrCode size={20} className="muted" />
            <div className="grow">
              <div style={{ fontWeight: 600 }}>{t.setupCode}</div>
              <div className="muted small">{t.setupCodeNote}</div>
            </div>
            {qr ? (
              <button className="btn" onClick={() => setQr(null)}><EyeOff size={14} /> {t.hide}</button>
            ) : (
              <button className="btn" onClick={() => setDialog('qr')} disabled={!info?.secretKeyHint}><QrCode size={14} /> {t.show}</button>
            )}
          </div>
          {qr && <div className="qr-box" dangerouslySetInnerHTML={{ __html: qr }} />}

          <div className="card key-card">
            <Printer size={20} className="muted" />
            <div className="grow">
              <div style={{ fontWeight: 600 }}>{t.emergencyKit}</div>
              <div className="muted small">{t.emergencyKitNote}</div>
            </div>
            <button className="btn primary" onClick={onEmergencyKit}><Printer size={14} /> {t.saveKit}</button>
          </div>

          <div className={`card recovery-card${info?.recovery === 'active' ? ' ok' : ''}`}>
            <div className="row" style={{ alignItems: 'flex-start', gap: 12 }}>
              {info?.recovery === 'damaged' ? <ShieldAlert size={20} color="var(--danger)" /> : <LifeBuoy size={20} color="var(--accent)" />}
              <div className="grow">
                <div style={{ fontWeight: 650 }}>{info?.recovery === 'active' ? t.recoveryActiveTitle : t.recoveryTitle}</div>
                <div className="muted small" style={{ lineHeight: 1.5, marginTop: 2 }}>
                  {info?.recovery === 'damaged' ? t.recoveryDamaged : info?.recovery === 'active' ? t.recoveryActiveText : t.recoveryText}
                </div>
              </div>
            </div>
            <div className="row" style={{ gap: 8, marginTop: 12 }}>
              <button className="btn" onClick={() => setDialog('recovery')}>
                {info?.recovery === 'none' ? <><LifeBuoy size={14} /> {t.recoverySetup}</> : <><RefreshCcw size={14} /> {t.recoveryRegenerate}</>}
              </button>
              {info?.recovery !== 'none' && info && (
                <button className="btn danger" onClick={() => setDialog('removeRecovery')}><Trash2 size={14} /> {t.remove}</button>
              )}
            </div>
          </div>
        </div>
      </div>

      {dialog === 'profile' && <ProfileDialog settings={settings} update={update} onClose={() => setDialog(null)} />}
      {dialog === 'copy' && (
        <PasswordPrompt title={t.copySecretKey} action={t.copy} onClose={() => setDialog(null)}
          run={async (pw) => { await api.copySecretKey(pw); showToast(t.copied); }} />
      )}
      {dialog === 'qr' && (
        <PasswordPrompt title={t.setupCode} text={t.setupCodeWarn} action={t.show} onClose={() => setDialog(null)}
          run={async (pw) => setQr(await api.setupCode(pw))} />
      )}
      {dialog === 'recovery' && <RecoveryDialog onClose={() => { setDialog(null); refresh(); }} />}
      {dialog === 'removeRecovery' && (
        <PasswordPrompt title={t.recoveryRemoveTitle} text={t.recoveryRemoveText} action={t.remove} danger onClose={() => setDialog(null)}
          run={async (pw) => { await api.recoveryRemove(pw); showToast(t.done); refresh(); }} />
      )}
    </div>
  );
}

export function Avatar({ settings, size }: { settings: Settings; size: number }) {
  const initials = (settings.profileName || '').trim().split(/\s+/).map((w) => [...w][0] ?? '').join('').slice(0, 2).toUpperCase();
  return settings.profileAvatar ? (
    <img className="avatar" src={settings.profileAvatar} width={size} height={size} alt="" />
  ) : (
    <div className="avatar" style={{ width: size, height: size, fontSize: size * 0.38 }}>{initials || <UserRound size={size * 0.5} />}</div>
  );
}

/** Resizes a picked image to a small square JPEG data URL (kept encrypted in the vault). */
function resizeImage(file: File, px = 192): Promise<string> {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
      const c = document.createElement('canvas');
      c.width = c.height = px;
      const s = Math.min(img.width, img.height);
      c.getContext('2d')!.drawImage(img, (img.width - s) / 2, (img.height - s) / 2, s, s, 0, 0, px, px);
      URL.revokeObjectURL(url);
      resolve(c.toDataURL('image/jpeg', 0.85));
    };
    img.onerror = () => { URL.revokeObjectURL(url); reject(new Error('image')); };
    img.src = url;
  });
}

function ProfileDialog({ settings, update, onClose }: { settings: Settings; update: Props['update']; onClose: () => void }) {
  const { t } = useI18n();
  const [name, setName] = useState(settings.profileName);
  const [email, setEmail] = useState(settings.profileEmail);
  const [avatar, setAvatar] = useState(settings.profileAvatar);
  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={(e) => { e.preventDefault(); update({ profileName: name, profileEmail: email, profileAvatar: avatar }); onClose(); }}>
        <h3>{t.editDetails}</h3>
        <div className="row" style={{ gap: 14 }}>
          <Avatar settings={{ ...settings, profileName: name, profileAvatar: avatar }} size={64} />
          <div className="stack" style={{ gap: 6 }}>
            <label className="btn" style={{ cursor: 'pointer', margin: 0 }}>
              {t.changePhoto}
              <input type="file" accept="image/png,image/jpeg,image/webp" hidden onChange={(e) => {
                const f = e.target.files?.[0];
                if (f) resizeImage(f).then(setAvatar).catch(() => showToast(t.error));
              }} />
            </label>
            {avatar && <button type="button" className="btn plain" onClick={() => setAvatar('')}>{t.remove}</button>}
          </div>
        </div>
        <div><label>{t.profileName}</label><input value={name} maxLength={64} onChange={(e) => setName(e.target.value)} autoFocus /></div>
        <div><label>{t.profileEmail}</label><input type="email" value={email} maxLength={254} onChange={(e) => setEmail(e.target.value)} /></div>
        <p className="muted small" style={{ margin: 0 }}>{t.profileNote}</p>
        <div className="modal-actions">
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className="btn primary">{t.save}</button>
        </div>
      </form>
    </Modal>
  );
}

export function PasswordPrompt({ title, text, action, danger, run, onClose }: {
  title: string; text?: string; action: string; danger?: boolean; run: (pw: string) => Promise<void>; onClose: () => void;
}) {
  const { t } = useI18n();
  const [pw, setPw] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={async (e) => {
        e.preventDefault();
        setBusy(true); setError('');
        try { await run(pw); onClose(); } catch (err) {
          setError(errorCode(err) === 'invalid_credentials' ? t.invalidCredentials : t.error);
          setBusy(false);
        }
      }}>
        <h3>{title}</h3>
        {text && <p className="muted small" style={{ margin: 0, lineHeight: 1.5 }}>{text}</p>}
        <div><label>{t.masterPassword}</label><input type="password" autoFocus autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} /></div>
        {error && <div className="error-text">{error}</div>}
        <div className="modal-actions">
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className={danger ? 'btn danger' : 'btn primary'} disabled={busy || !pw}>{busy ? t.unlocking : action}</button>
        </div>
      </form>
    </Modal>
  );
}

/** Shows a just-created recovery code once, with copy / print and a confirmation. */
export function RecoveryCodeView({ code, onDone }: { code: string; onDone: () => void }) {
  const { t } = useI18n();
  const [saved, setSaved] = useState(false);
  return (
    <div className="stack">
      <p className="notice warn small">{t.recoverySaveNow}</p>
      <div className="secret-key-box">{code}</div>
      {createPortal(
        <div className="print-only">
          <h1>OpenPassword — {t.recoveryCode}</h1>
          <p style={{ marginTop: 12 }}>{t.recoveryPrintText}</p>
          <div className="kit-key">{code}</div>
          <p style={{ marginTop: 32, fontSize: 12 }}>{new Date().toLocaleDateString()}</p>
        </div>,
        document.body,
      )}
      <div className="row" style={{ gap: 8 }}>
        <button type="button" className="btn" onClick={() => api.copySecret(code).then(() => showToast(t.copied))}><Copy size={14} /> {t.copy}</button>
        <button type="button" className="btn" onClick={() => window.print()}><Printer size={14} /> {t.print}</button>
      </div>
      <label className="check-row small"><input type="checkbox" checked={saved} onChange={(e) => setSaved(e.target.checked)} /> {t.recoverySavedConfirm}</label>
      <div className="modal-actions"><button className="btn primary" disabled={!saved} onClick={onDone}>{t.done}</button></div>
    </div>
  );
}

function RecoveryDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const [understood, setUnderstood] = useState(false);
  const [pw, setPw] = useState('');
  const [code, setCode] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  return (
    <Modal small onClose={() => !code && onClose()}>
      <h3><KeyRound size={18} style={{ verticalAlign: -3 }} /> {t.recoveryCode}</h3>
      {code ? <RecoveryCodeView code={code} onDone={onClose} /> : (
        <form className="stack" onSubmit={async (e) => {
          e.preventDefault();
          setBusy(true); setError('');
          try { setCode(await api.recoveryCreate(pw)); setPw(''); } catch (err) {
            setError(errorCode(err) === 'invalid_credentials' ? t.invalidCredentials : t.error);
          }
          setBusy(false);
        }}>
          <div className="notice small">
            <b>{t.recoveryImportant}</b>
            <ul style={{ margin: '6px 0 0', paddingLeft: 18, lineHeight: 1.6 }}>
              <li>{t.recoveryPoint1}</li>
              <li>{t.recoveryPoint2}</li>
              <li>{t.recoveryPoint3}</li>
            </ul>
          </div>
          <label className="check-row small"><input type="checkbox" checked={understood} onChange={(e) => setUnderstood(e.target.checked)} /> {t.recoveryUnderstand}</label>
          <div><label>{t.masterPassword}</label><input type="password" autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} /></div>
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
            <button className="btn primary" disabled={busy || !pw || !understood}>{busy ? t.unlocking : t.recoveryCreate}</button>
          </div>
        </form>
      )}
    </Modal>
  );
}
