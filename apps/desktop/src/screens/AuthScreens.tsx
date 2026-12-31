import { useEffect, useState } from 'react';
import appIcon from '../assets/icon.png';
import { DatabaseBackup, Fingerprint, KeyRound, LockKeyhole, Printer, Smartphone } from 'lucide-react';
import { api, errorCode, errorMessage } from '../api';
import { useI18n } from '../i18n';
import { askConfirm, Modal, showToast, StrengthMeter } from '../components/common';
import { RecoveryCodeView } from '../components/AccountSection';
import { EmergencyKit } from '../components/EmergencyKit';
import { ChromeBar } from '../components/WindowControls';

function RestoreButton({ onRestored, confirmFirst }: { onRestored: () => void; confirmFirst: boolean }) {
  const { t } = useI18n();
  const restore = async () => {
    if (confirmFirst && !(await askConfirm(t.restoreConfirm))) return;
    try {
      if (await api.restoreBackup()) {
        showToast(t.restored);
        onRestored();
      }
    } catch {
      showToast(t.error);
    }
  };
  return (
    <button type="button" className="btn plain" style={{ alignSelf: 'center' }} onClick={restore}>
      <DatabaseBackup size={14} /> {t.restoreBackup}
    </button>
  );
}

function Shell({ children, onSubmit }: { children: React.ReactNode; onSubmit?: (e: React.FormEvent) => void }) {
  return (
    <div className="auth">
      <ChromeBar />
      {onSubmit ? <form className="auth-card" onSubmit={onSubmit}>{children}</form> : <div className="auth-card">{children}</div>}
    </div>
  );
}

function Hero({ icon, title, subtitle }: { icon: React.ReactNode; title: string; subtitle?: string }) {
  return (
    <div className="hero">
      {typeof icon === 'object' && icon && (icon as React.ReactElement).type === 'img' ? icon : <div className="app-icon">{icon}</div>}
      <h1>{title}</h1>
      {subtitle && <p className="muted small">{subtitle}</p>}
    </div>
  );
}

export function SetupScreen({ onDone }: { onDone: () => void }) {
  const { t } = useI18n();
  const [pw, setPw] = useState('');
  const [confirm, setConfirm] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [secretKey, setSecretKey] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [joining, setJoining] = useState(false);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (pw.length < 10) return setError(t.passwordTooShort);
    if (pw !== confirm) return setError(t.passwordsDontMatch);
    setBusy(true);
    setError('');
    try {
      const r = await api.createAccount(pw);
      setPw('');
      setConfirm('');
      setSecretKey(r.secretKey);
    } catch {
      setError(t.error);
    }
    setBusy(false);
  };

  if (secretKey) {
    return (
      <Shell>
        <Hero icon={<KeyRound size={34} />} title={t.secretKeyTitle} />
        <p className="muted" style={{ textAlign: 'center' }}>{t.secretKeyIntro}</p>
        <div className="secret-key-box">{secretKey}</div>
        <EmergencyKit secretKey={secretKey} />
        <button className="btn" onClick={() => window.print()}><Printer size={15} /> {t.printKit}</button>
        <label className="check-row">
          <input type="checkbox" checked={saved} onChange={(e) => setSaved(e.target.checked)} /> {t.savedIt}
        </label>
        <button className="btn primary block" disabled={!saved} onClick={() => { setSecretKey(null); onDone(); }}>{t.continue}</button>
      </Shell>
    );
  }

  if (joining) return <JoinAccount onDone={onDone} onBack={() => setJoining(false)} />;

  return (
    <Shell onSubmit={submit}>
      <Hero icon={<img className="hero-icon" src={appIcon} alt="" />} title={t.setupTitle} subtitle={t.appTagline} />
      <p className="muted" style={{ textAlign: 'center', fontSize: 13 }}>{t.setupIntro}</p>
      <div>
        <label>{t.masterPassword}</label>
        <input type="password" autoFocus autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} />
        <StrengthMeter password={pw} />
      </div>
      <div>
        <label>{t.confirmPassword}</label>
        <input type="password" autoComplete="off" value={confirm} onChange={(e) => setConfirm(e.target.value)} />
      </div>
      {error && <div className="error-text">{error}</div>}
      <button className="btn primary block" disabled={busy || !pw}>{busy ? t.creating : t.createVault}</button>
      <button type="button" className="btn plain" style={{ alignSelf: 'center' }} onClick={() => setJoining(true)}>
        <Smartphone size={14} /> {t.joinExisting}
      </button>
      <RestoreButton onRestored={onDone} confirmFirst={false} />
    </Shell>
  );
}

/** New device: pair with a device that already has the account, then unlock it. */
function JoinAccount({ onDone, onBack }: { onDone: () => void; onBack: () => void }) {
  const { t } = useI18n();
  const [code, setCode] = useState('');
  const [peer, setPeer] = useState<string | null>(null);
  const [pw, setPw] = useState('');
  const [sk, setSk] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const errors: Record<string, string> = {
    pair_bad_code: t.pairBadCode,
    pair_wrong_code: t.pairWrongCode,
    pair_no_device: t.pairNoDevice,
    invalid_credentials: t.invalidCredentials,
    invalid_secret_key: t.invalidSecretKey,
  };

  const connect = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      setPeer(await api.pairingJoin(code));
    } catch (err) {
      setError(errors[errorCode(err)] ?? errorMessage(err));
    }
    setBusy(false);
  };

  const finish = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      await api.pairingFinish(pw, sk);
      setPw('');
      onDone();
    } catch (err) {
      setError(errors[errorCode(err)] ?? errorMessage(err));
      setBusy(false);
    }
  };

  if (!peer) {
    return (
      <Shell onSubmit={connect}>
        <Hero icon={<Smartphone size={34} />} title={t.joinTitle} />
        <ol className="steps">
          <li>{t.joinStep1}</li>
          <li>{t.joinStep2}</li>
        </ol>
        <div>
          <label>{t.pairingCode}</label>
          <input className="mono pair-input" autoFocus inputMode="numeric" placeholder="123-456-789" value={code} onChange={(e) => setCode(e.target.value)} />
        </div>
        {busy && <div className="muted small">{t.searchingDevice}</div>}
        {error && <div className="error-text">{error}</div>}
        <button className="btn primary block" disabled={busy || code.replace(/\D/g, '').length !== 9}>{t.connect}</button>
        <button type="button" className="btn plain" style={{ alignSelf: 'center' }} onClick={onBack} disabled={busy}>{t.back}</button>
      </Shell>
    );
  }
  return (
    <Shell onSubmit={finish}>
      <Hero icon={<LockKeyhole size={34} />} title={t.joinUnlockTitle} subtitle={t.connectedTo.replace('{name}', peer)} />
      <p className="muted small" style={{ textAlign: 'center' }}>{t.joinUnlockText}</p>
      <div>
        <label>{t.masterPassword}</label>
        <input type="password" autoFocus autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} />
      </div>
      <div>
        <label>{t.secretKey}</label>
        <input className="mono" autoComplete="off" spellCheck={false} placeholder="A3-XXXXXX-…" value={sk} onChange={(e) => setSk(e.target.value)} />
      </div>
      {busy && <div className="muted small">{t.unlocking}</div>}
      {error && <div className="error-text">{error}</div>}
      <button className="btn primary block" disabled={busy || !pw || !sk}>{t.unlock}</button>
    </Shell>
  );
}

export function UnlockScreen({ remembersSecretKey, onUnlocked, onRestored }: { remembersSecretKey: boolean; onUnlocked: () => void; onRestored: () => void }) {
  const { t } = useI18n();
  const [pw, setPw] = useState('');
  const [sk, setSk] = useState('');
  const [needSk, setNeedSk] = useState(!remembersSecretKey);
  const [remember, setRemember] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [canRecover, setCanRecover] = useState(false);
  const [recovering, setRecovering] = useState(false);
  const [hello, setHello] = useState<{ enabled: boolean; due: boolean }>({ enabled: false, due: false });
  useEffect(() => { api.recoveryAvailable().then(setCanRecover).catch(() => {}); }, []);

  const unlockHello = async () => {
    setBusy(true);
    setError('');
    try {
      await api.unlockHello();
      onUnlocked();
    } catch (err) {
      const code = errorCode(err);
      if (code === 'hello_invalid' || code === 'hello_off') {
        setHello({ enabled: false, due: false });
        setError(t.helloInvalid);
      } else if (code === 'hello_password_due') {
        setHello({ enabled: true, due: true });
      } else if (code === 'throttled') {
        setError(t.throttled.replace('{s}', errorMessage(err)));
      } else if (code !== 'hello_canceled') {
        setError(t.helloFailed);
      }
      setBusy(false);
    }
  };

  // Offer Windows Hello right away, like the system sign-in screen.
  useEffect(() => {
    api.helloStatus().then((h) => {
      setHello({ enabled: h.enabled && h.available, due: h.passwordDue });
      if (h.enabled && h.available && !h.passwordDue) unlockHello();
    }).catch(() => {});
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      await api.unlock(pw, needSk ? sk : null, remember);
      setPw('');
      setSk('');
      onUnlocked();
    } catch (err) {
      const code = errorCode(err);
      if (code === 'secret_key_required') {
        setNeedSk(true);
        setError(t.secretKeyNeeded);
      } else if (code === 'invalid_secret_key') {
        setError(t.invalidSecretKey);
      } else if (code === 'throttled') {
        setError(t.throttled.replace('{s}', errorMessage(err)));
      } else if (code === 'invalid_credentials') {
        setError(t.invalidCredentials);
      } else {
        setError(t.error);
      }
      setBusy(false);
    }
  };

  return (
    <>
    <Shell onSubmit={submit}>
      <Hero icon={<img className="hero-icon" src={appIcon} alt="" />} title={t.unlockTitle} subtitle="OpenPassword" />
      <input type="password" autoFocus autoComplete="off" placeholder={t.masterPassword} aria-label={t.masterPassword}
        value={pw} onChange={(e) => setPw(e.target.value)} style={{ height: 40, fontSize: 14 }} />
      {needSk && (
        <>
          <div>
            <label>{t.secretKey}</label>
            <input className="mono" placeholder="OP1-XXXXX-XXXXX-XXXXX-XXXXX-XXXXXX" value={sk}
              onChange={(e) => setSk(e.target.value)} spellCheck={false} autoComplete="off" />
          </div>
          <label className="check-row">
            <input type="checkbox" checked={remember} onChange={(e) => setRemember(e.target.checked)} /> {t.rememberSecretKey}
          </label>
        </>
      )}
      {error && <div className="error-text" style={{ textAlign: 'center' }}>{error}</div>}
      <button className="btn primary block" disabled={busy || !pw || (needSk && !sk)}>{busy ? t.unlocking : t.unlock}</button>
      {hello.enabled && !hello.due && (
        <button type="button" className="btn block" disabled={busy} onClick={unlockHello}>
          <Fingerprint size={16} /> {t.helloUnlock}
        </button>
      )}
      {hello.enabled && hello.due && <div className="muted small" style={{ textAlign: 'center' }}>{t.helloPasswordDue}</div>}
      {canRecover && (
        <button type="button" className="btn plain" style={{ alignSelf: 'center' }} onClick={() => setRecovering(true)}>{t.forgotPassword}</button>
      )}
      <RestoreButton onRestored={onRestored} confirmFirst />
    </Shell>
    {recovering && <RecoverDialog onClose={() => setRecovering(false)} onUnlocked={onUnlocked} />}
    </>
  );
}

/** Unlock with the recovery code: new master password, then new Secret Key and recovery code. */
function RecoverDialog({ onClose, onUnlocked }: { onClose: () => void; onUnlocked: () => void }) {
  const { t } = useI18n();
  const [code, setCode] = useState('');
  const [pw, setPw] = useState('');
  const [confirm, setConfirm] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [done, setDone] = useState<{ secretKey: string; recoveryCode: string } | null>(null);
  const [step, setStep] = useState<'key' | 'code'>('key');

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (pw.length < 10) return setError(t.passwordTooShort);
    if (pw !== confirm) return setError(t.passwordsDontMatch);
    setBusy(true); setError('');
    try {
      setDone(await api.recoverAccount(code, pw));
      setPw(''); setConfirm(''); setCode('');
    } catch (err) {
      const c = errorCode(err);
      setError(c === 'throttled' ? t.throttled.replace('{s}', errorMessage(err)) : c === 'invalid_credentials' ? t.recoveryWrongCode : t.error);
      setBusy(false);
    }
  };

  return (
    <Modal small onClose={() => !done && onClose()}>
      <h3>{t.recoverTitle}</h3>
      {!done ? (
        <form className="stack" onSubmit={submit}>
          <p className="muted small" style={{ margin: 0, lineHeight: 1.5 }}>{t.recoverIntro}</p>
          <div><label>{t.recoveryCode}</label>
            <input className="mono" autoFocus placeholder="OPR-XXXX-XXXX-…" value={code} onChange={(e) => setCode(e.target.value)} spellCheck={false} autoComplete="off" /></div>
          <div><label>{t.newPassword}</label><input type="password" autoComplete="new-password" value={pw} onChange={(e) => setPw(e.target.value)} /><StrengthMeter password={pw} /></div>
          <div><label>{t.confirmPassword}</label><input type="password" autoComplete="new-password" value={confirm} onChange={(e) => setConfirm(e.target.value)} /></div>
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
            <button className="btn primary" disabled={busy || !code || !pw}>{busy ? t.unlocking : t.recoverNow}</button>
          </div>
        </form>
      ) : step === 'key' ? (
        <div className="stack">
          <p className="notice warn small">{t.recoverNewKey}</p>
          <div className="secret-key-box">{done.secretKey}</div>
          <EmergencyKit secretKey={done.secretKey} />
          <div className="modal-actions">
            <button className="btn" onClick={() => window.print()}><Printer size={14} /> {t.printKit}</button>
            <button className="btn primary" onClick={() => setStep('code')}>{t.next}</button>
          </div>
        </div>
      ) : (
        <RecoveryCodeView code={done.recoveryCode} onDone={() => { onClose(); onUnlocked(); }} />
      )}
    </Modal>
  );
}
