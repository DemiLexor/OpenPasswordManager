import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import appIcon from '../assets/icon.png';
import { DatabaseBackup, FileDown, FileUp, FolderOpen, Printer, Trash2 } from 'lucide-react';
import { VaultAvatar } from '../categories';
import { api, entropyBits, errorCode } from '../api';
import { useI18n } from '../i18n';
import type { BackupsInfo, Settings, Vault } from '../types';
import { askConfirm, formatDate, Modal, showToast, StrengthMeter } from './common';
import { EmergencyKit } from './EmergencyKit';
import { ImportDialog } from './ImportDialog';
import { DevicesSection } from './DevicesSection';
import { BrowserSection } from './BrowserSection';
import { AccountSection } from './AccountSection';
import { RevokeDialog } from './RevokeDialogs';
import { HelloRow } from './HelloRow';
import { TravelSection } from './TravelSection';
import { DeveloperSection } from './DeveloperSection';

interface Props {
  settings: Settings;
  onSettings: (s: Settings) => void;
  onVaultsChanged: () => void;
}

export function SettingsPage({ settings, onSettings, onVaultsChanged: notifyParent }: Props) {
  const { t, lang } = useI18n();
  const [dialog, setDialog] = useState<'password' | 'secret' | 'import' | 'export' | 'revoke' | null>(null);
  const [backups, setBackups] = useState<BackupsInfo | null>(null);
  // Includes vaults hidden by travel mode, so they can be managed here.
  const [vaults, setVaults] = useState<Vault[]>([]);
  const onVaultsChanged = () => { api.listAllVaults().then(setVaults).catch(() => {}); notifyParent(); };
  useEffect(() => { api.backupsInfo().then(setBackups).catch(() => {}); api.listAllVaults().then(setVaults).catch(() => {}); }, []);

  const update = (patch: Partial<Settings>) => {
    const next = { ...settings, ...patch };
    api.setSettings(next).then(() => onSettings(next)).catch(() => showToast(t.error));
  };

  const renameVault = async (v: Vault, name: string) => {
    if (!name.trim() || name === v.data.name) return;
    await api.updateVault(v.id, { ...v.data, name: name.trim() });
    onVaultsChanged();
  };

  const Toggle = ({ label, k }: { label: string; k: 'lockOnSystemLock' | 'lockOnMinimize' | 'screenProtection' | 'autoBackup' | 'siteIcons' }) => (
    <label className="setting-row" style={{ margin: 0, color: 'var(--text)', fontSize: 13.5, fontWeight: 400 }}>
      <span>{label}</span>
      <input type="checkbox" className="switch" checked={settings[k]} onChange={(e) => update({ [k]: e.target.checked })} />
    </label>
  );
  const appearances: [Settings['appearance'], string][] = [
    ['system', t.appearanceSystem], ['light', t.appearanceLight], ['dark', t.appearanceDark],
  ];

  return (
    <div className="page">
      <div className="page-inner wide">
        <AccountSection settings={settings} update={update} onChangePassword={() => setDialog('password')}
          onEmergencyKit={() => setDialog('secret')} onNewSecretKey={() => setDialog('revoke')} />

        <div className="settings-section">
          <h4>{t.general}</h4>
          <div className="settings-group">
            <div className="setting-row">
              <span>{t.appearance}</span>
              <div className="segmented">
                {appearances.map(([v, label]) => (
                  <button key={v} className={settings.appearance === v ? 'on' : ''} onClick={() => update({ appearance: v })}>{label}</button>
                ))}
              </div>
            </div>
            <div className="setting-row">
              <span>{t.language}</span>
              <select value={settings.language} onChange={(e) => update({ language: e.target.value as Settings['language'] })}>
                <option value="es">Español</option>
                <option value="en">English</option>
              </select>
            </div>
            <Toggle label={t.siteIcons} k="siteIcons" />
          </div>
          <div className="setting-note">{t.siteIconsNote}</div>
        </div>

        <div className="settings-section">
          <h4>{t.security}</h4>
          <div className="settings-group">
            <div className="setting-row">
              <span>{t.autoLock}</span>
              <select value={settings.autoLockMinutes} onChange={(e) => update({ autoLockMinutes: Number(e.target.value) })}>
                {[1, 2, 5, 10, 15, 30, 60].map((m) => <option key={m} value={m}>{m} {t.minutes}</option>)}
                <option value={0}>{t.never}</option>
              </select>
            </div>
            <div className="setting-row">
              <span>{t.clipboardClear}</span>
              <select value={settings.clipboardClearSeconds} onChange={(e) => update({ clipboardClearSeconds: Number(e.target.value) })}>
                {[10, 20, 30, 60, 90, 120].map((s) => <option key={s} value={s}>{s} {t.seconds}</option>)}
                <option value={0}>{t.never}</option>
              </select>
            </div>
            <HelloRow />
            <Toggle label={t.lockOnSystemLock} k="lockOnSystemLock" />
            <Toggle label={t.lockOnMinimize} k="lockOnMinimize" />
            <Toggle label={t.screenProtection} k="screenProtection" />
          </div>
        </div>

        <div className="settings-section">
          <h4>{t.importExport}</h4>
          <div className="settings-group">
            <div className="setting-note">{t.importIntro}</div>
            <div className="setting-row">
              <span>{t.importTitle}</span>
              <button className="btn" onClick={() => setDialog('import')}><FileUp size={14} /> {t.importStart}</button>
            </div>
            <div className="setting-row">
              <span>{t.exportTitle}</span>
              <button className="btn" onClick={() => setDialog('export')}><FileDown size={14} /> {t.exportStart}</button>
            </div>
          </div>
        </div>

        <TravelSection onChanged={() => { onVaultsChanged(); api.getSettings().then(onSettings).catch(() => {}); }} />

        <BrowserSection settings={settings} update={update} />

        <DeveloperSection settings={settings} update={update} />

        <DevicesSection settings={settings} update={update} />

        <div className="settings-section">
          <h4>{t.backup}</h4>
          <div className="settings-group">
            <Toggle label={t.autoBackup} k="autoBackup" />
            {backups && (
              <div className="setting-note">
                {t.lastBackup}: {backups.latest ? formatDate(backups.latest, lang) : '—'} ({backups.count})<br />
                {t.backupsLocation}: {backups.dir}<br />
                {t.backupNote}
              </div>
            )}
            <div className="setting-row">
              <span className="grow">
                {t.backupMirror}
                <div className="muted small" style={{ wordBreak: 'break-all' }}>{settings.backupMirror || t.backupMirrorNone}</div>
              </span>
              {settings.backupMirror && <button className="btn" onClick={() => update({ backupMirror: '' })}>{t.remove}</button>}
              <button className="btn" onClick={() => api.pickBackupMirror().then((dir) => { if (dir) { update({ backupMirror: dir }); showToast(t.backupDone); } }).catch(() => showToast(t.backupMirrorFailed))}>
                <FolderOpen size={14} /> {t.chooseFolder}
              </button>
            </div>
            <div className="setting-note">{t.recoveryNote}</div>
            <div className="setting-row">
              <span>{t.backupNow}</span>
              <button className="btn" onClick={() => api.backupNow().then((ok) => ok && showToast(t.backupDone)).catch(() => showToast(t.error))}>
                <DatabaseBackup size={14} /> {t.backupNow}
              </button>
            </div>
          </div>
        </div>

        <div className="settings-section">
          <h4>{t.vaults}</h4>
          <div className="settings-group">
            {vaults.map((v) => (
              <div className="setting-row" key={v.id}>
                <VaultAvatar name={v.data.name} />
                <input defaultValue={v.data.name} className="grow" style={{ border: 'none', background: 'transparent', padding: '4px 0', boxShadow: 'none' }}
                  onBlur={(e) => renameVault(v, e.target.value)} onKeyDown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
                <label className="check-row" style={{ alignItems: 'center', whiteSpace: 'nowrap', fontSize: 12.5 }}>
                  <input type="checkbox" checked={v.data.safe_for_travel}
                    onChange={(e) => api.updateVault(v.id, { ...v.data, safe_for_travel: e.target.checked }).then(onVaultsChanged)} />
                  {t.safeForTravel}
                </label>
                <button className="icon-btn" style={{ color: 'var(--danger)' }} title={t.delete} disabled={vaults.length <= 1} onClick={async () => {
                  if (await askConfirm(t.confirmDeleteVault)) {
                    await api.deleteVault(v.id).catch(() => showToast(t.error));
                    onVaultsChanged();
                  }
                }}><Trash2 size={15} /></button>
              </div>
            ))}
          </div>
        </div>

        <AboutSection />

        {dialog === 'password' && <ChangePasswordDialog onClose={() => setDialog(null)} />}
        {dialog === 'secret' && <RevealSecretKeyDialog onClose={() => setDialog(null)} />}
        {dialog === 'import' && <ImportDialog vaults={vaults} onClose={() => setDialog(null)} onImported={onVaultsChanged} />}
        {dialog === 'export' && <ExportDialog onClose={() => setDialog(null)} />}
        {dialog === 'revoke' && <RevokeDialog onClose={() => setDialog(null)} />}
        <p className="small" style={{ color: 'var(--text-3)', textAlign: 'center', marginTop: 8 }}>{t.shortcuts}</p>
      </div>
    </div>
  );
}

const REPO_URL = 'https://github.com/DemiLexor/OpenPasswordManager';

function AboutSection() {
  const { t } = useI18n();
  const [version, setVersion] = useState('');
  useEffect(() => { getVersion().then(setVersion).catch(() => setVersion('')); }, []);
  return (
    <div className="settings-section">
      <h4>{t.about}</h4>
      <div className="settings-group">
        <div className="setting-row about-row">
          <img src={appIcon} alt="" width={40} height={40} />
          <div className="grow">
            <div style={{ fontWeight: 600 }}>OpenPassword{version && <span className="small" style={{ fontWeight: 400, color: 'var(--text-2)' }}> · {t.aboutVersion} {version}</span>}</div>
            <div className="small" style={{ color: 'var(--text-2)' }}>{t.aboutDeveloper}</div>
            <div className="small" style={{ color: 'var(--text-3)' }}>{t.aboutLicense} · {t.aboutSource}: <span style={{ userSelect: 'text' }}>{REPO_URL.replace('https://', '')}</span></div>
          </div>
        </div>
      </div>
    </div>
  );
}

function ChangePasswordDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const [cur, setCur] = useState('');
  const [next, setNext] = useState('');
  const [confirm, setConfirm] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (next.length < 10) return setError(t.passwordTooShort);
    if (next !== confirm) return setError(t.passwordsDontMatch);
    setBusy(true);
    try {
      await api.changeMasterPassword(cur, next);
      showToast(t.passwordChanged);
      onClose();
    } catch (err) {
      setError(errorCode(err) === 'invalid_credentials' ? t.invalidCredentials : t.error);
      setBusy(false);
    }
  };

  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={submit}>
        <h3>{t.changeMasterPassword}</h3>
        <div><label>{t.currentPassword}</label><input type="password" autoFocus autoComplete="off" value={cur} onChange={(e) => setCur(e.target.value)} /></div>
        <div><label>{t.newPassword}</label><input type="password" autoComplete="off" value={next} onChange={(e) => setNext(e.target.value)} /><StrengthMeter password={next} /></div>
        <div><label>{t.confirmPassword}</label><input type="password" autoComplete="off" value={confirm} onChange={(e) => setConfirm(e.target.value)} /></div>
        {error && <div className="error-text">{error}</div>}
        <div className="modal-actions">
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className="btn primary" disabled={busy || !cur || !next}>{busy ? t.creating : t.save}</button>
        </div>
      </form>
    </Modal>
  );
}

function RevealSecretKeyDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const [pw, setPw] = useState('');
  const [key, setKey] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      setKey(await api.revealSecretKey(pw));
      setPw('');
    } catch (err) {
      setError(errorCode(err) === 'invalid_credentials' ? t.invalidCredentials : t.error);
    }
    setBusy(false);
  };

  return (
    <Modal small onClose={onClose}>
      <h3>{t.emergencyKit}</h3>
      {key ? (
        <div className="stack">
          <div className="secret-key-box">{key}</div>
          <EmergencyKit secretKey={key} />
          <div className="modal-actions">
            <button className="btn" onClick={() => window.print()}><Printer size={14} /> {t.printKit}</button>
            <button className="btn primary" onClick={onClose}>{t.done}</button>
          </div>
        </div>
      ) : (
        <form className="stack" onSubmit={submit}>
          <div><label>{t.masterPassword}</label><input type="password" autoFocus autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} /></div>
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
            <button className="btn primary" disabled={busy || !pw}>{busy ? t.unlocking : t.revealSecretKey}</button>
          </div>
        </form>
      )}
    </Modal>
  );
}

/** Mirrors `secure_export::check_export_password` in the core. */
function exportPasswordOk(pw: string): boolean {
  const chars = [...pw];
  const distinct = new Set(chars).size;
  const bits = Math.min(entropyBits(pw), chars.length * Math.log2(Math.max(distinct, 1)));
  return chars.length >= 14 && distinct >= 8 && bits >= 75;
}

type ExportMode = 'password' | 'account' | 'csv';

function ExportDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const [mode, setMode] = useState<ExportMode>('password');
  const [exportPw, setExportPw] = useState('');
  const [confirmPw, setConfirmPw] = useState('');
  const [typed, setTyped] = useState('');
  const [pw, setPw] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const generate = async () => {
    const p = await api.generatePassword({ length: 24, lowercase: true, uppercase: true, digits: true, symbols: true, avoid_ambiguous: true });
    setExportPw(p);
    setConfirmPw(p);
  };

  const ready =
    !!pw &&
    (mode === 'account' ||
      (mode === 'password' && exportPasswordOk(exportPw) && exportPw === confirmPw) ||
      (mode === 'csv' && typed.trim().toUpperCase() === t.exportConfirmWord));

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!ready) return;
    setBusy(true);
    setError('');
    try {
      const done = mode === 'csv' ? await api.exportCsv(pw) : await api.exportEncrypted(pw, mode, mode === 'password' ? exportPw : null);
      if (done) {
        showToast(t.exported);
        onClose();
        return;
      }
    } catch (err) {
      const code = errorCode(err);
      setError(code === 'invalid_credentials' ? t.invalidCredentials : code === 'export_password_weak' ? t.exportPwWeak : t.error);
    }
    setBusy(false);
  };

  const modes: [ExportMode, string][] = [['password', t.exportModePassword], ['account', t.exportModeAccount], ['csv', t.exportModeCsv]];
  return (
    <Modal onClose={onClose}>
      <form className="stack" onSubmit={submit}>
        <h3>{t.exportTitle}</h3>
        <div className="segmented wide">
          {modes.map(([m, label]) => (
            <button type="button" key={m} className={mode === m ? 'on' : ''} onClick={() => { setMode(m); setError(''); }}>{label}</button>
          ))}
        </div>
        {mode === 'password' && (
          <>
            <p className="muted small" style={{ lineHeight: 1.5 }}>{t.exportPasswordIntro}</p>
            <div>
              <label>{t.exportPassword}</label>
              <div className="row">
                <input type="password" className="grow" autoComplete="new-password" value={exportPw} onChange={(e) => setExportPw(e.target.value)} />
                <button type="button" className="btn" onClick={generate}>{t.generate}</button>
              </div>
              <StrengthMeter password={exportPw} />
              {exportPw && !exportPasswordOk(exportPw) && <div className="error-text small">{t.exportPwWeak}</div>}
            </div>
            <div>
              <label>{t.confirmPassword}</label>
              <input type="password" autoComplete="new-password" value={confirmPw} onChange={(e) => setConfirmPw(e.target.value)} />
              {confirmPw && confirmPw !== exportPw && <div className="error-text small">{t.passwordsDontMatch}</div>}
            </div>
            <div className="notice warn small">{t.exportPasswordWarn}</div>
          </>
        )}
        {mode === 'account' && <p className="notice small">{t.exportAccountIntro}</p>}
        {mode === 'csv' && (
          <>
            <p className="notice danger">{t.exportWarning}</p>
            <div>
              <label>{t.exportTypeToConfirm.replace('{word}', t.exportConfirmWord)}</label>
              <input value={typed} onChange={(e) => setTyped(e.target.value)} autoComplete="off" />
            </div>
          </>
        )}
        <div><label>{t.masterPassword}</label><input type="password" autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} /></div>
        {busy && <div className="muted small">{t.exportWorking}</div>}
        {error && <div className="error-text">{error}</div>}
        <div className="modal-actions">
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className={mode === 'csv' ? 'btn danger' : 'btn primary'} disabled={busy || !ready}>{t.exportNow}</button>
        </div>
      </form>
    </Modal>
  );
}
