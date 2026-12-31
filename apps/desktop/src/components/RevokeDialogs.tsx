import { useState } from 'react';
import { Printer } from 'lucide-react';
import { api, errorCode, errorMessage } from '../api';
import { useI18n } from '../i18n';
import { Modal, StrengthMeter } from './common';
import { EmergencyKit } from './EmergencyKit';

/** Revokes every other device by rotating all account keys (lost or stolen device). */
export function RevokeDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const [pw, setPw] = useState('');
  const [changePw, setChangePw] = useState(false);
  const [newPw, setNewPw] = useState('');
  const [confirm, setConfirm] = useState('');
  const [ack, setAck] = useState(false);
  const [needSk, setNeedSk] = useState(false);
  const [sk, setSk] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [secretKey, setSecretKey] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);

  const newOk = !changePw || (newPw.length >= 10 && newPw === confirm);
  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      setSecretKey(await api.rotateKeys(pw, changePw ? newPw : null, needSk ? sk : null));
      setPw(''); setNewPw(''); setConfirm(''); setSk('');
    } catch (err) {
      const code = errorCode(err);
      if (code === 'secret_key_required') setNeedSk(true);
      setError(code === 'invalid_credentials' ? t.invalidCredentials : code === 'secret_key_required' ? t.secretKeyNeeded
        : code === 'invalid_secret_key' ? t.invalidSecretKey
        : errorMessage(err).includes('travel mode') ? t.travelRotateBlocked : errorMessage(err));
    }
    setBusy(false);
  };

  if (secretKey) {
    return (
      <Modal onClose={() => saved && onClose()}>
        <h3>{t.revokeDoneTitle}</h3>
        <div className="stack">
          <p className="muted">{t.revokeDoneText}</p>
          <div className="secret-key-box">{secretKey}</div>
          <EmergencyKit secretKey={secretKey} />
          <button className="btn" onClick={() => window.print()}><Printer size={15} /> {t.printKit}</button>
          <ol className="steps">
            <li>{t.revokeNext1}</li>
            <li>{t.revokeNext2}</li>
            <li>{t.revokeNext3}</li>
          </ol>
          <label className="check-row">
            <input type="checkbox" checked={saved} onChange={(e) => setSaved(e.target.checked)} /> {t.savedIt}
          </label>
          <div className="modal-actions"><button className="btn primary" disabled={!saved} onClick={onClose}>{t.done}</button></div>
        </div>
      </Modal>
    );
  }
  return (
    <Modal onClose={busy ? () => {} : onClose}>
      <h3>{t.revokeTitle}</h3>
      <form className="stack" onSubmit={submit}>
        <p className="muted">{t.revokeIntro}</p>
        <ul className="steps">
          <li>{t.revokeWhat1}</li>
          <li>{t.revokeWhat2}</li>
          <li>{t.revokeWhat3}</li>
        </ul>
        <div className="notice warn small">{t.revokeSyncFirst}</div>
        <div>
          <label>{t.masterPassword}</label>
          <input type="password" autoFocus autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} />
        </div>
        {needSk && (
          <div>
            <label>{t.secretKey}</label>
            <input className="mono" autoComplete="off" spellCheck={false} placeholder="A3-XXXXXX-…" value={sk} onChange={(e) => setSk(e.target.value)} />
          </div>
        )}
        <label className="row" style={{ gap: 8 }}>
          <input type="checkbox" checked={changePw} onChange={(e) => setChangePw(e.target.checked)} /> {t.revokeAlsoPassword}
        </label>
        {changePw && (
          <>
            <div>
              <label>{t.newPassword}</label>
              <input type="password" autoComplete="new-password" value={newPw} onChange={(e) => setNewPw(e.target.value)} />
              <StrengthMeter password={newPw} />
            </div>
            <div>
              <label>{t.confirmPassword}</label>
              <input type="password" autoComplete="new-password" value={confirm} onChange={(e) => setConfirm(e.target.value)} />
            </div>
          </>
        )}
        <label className="row" style={{ gap: 8 }}>
          <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} /> {t.revokeAck}
        </label>
        {busy && <div className="muted small">{t.revokeBusy}</div>}
        {error && <div className="error-text">{error}</div>}
        <div className="modal-actions">
          <button type="button" className="btn" onClick={onClose} disabled={busy}>{t.cancel}</button>
          <button className="btn danger" disabled={busy || !pw || !ack || !newOk}>{t.revokeButton}</button>
        </div>
      </form>
    </Modal>
  );
}

/** Trusted device after the keys were rotated on another device: re-join, keeping offline edits. */
export function RejoinDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const [code, setCode] = useState('');
  const [peer, setPeer] = useState<string | null>(null);
  const [pw, setPw] = useState('');
  const [sk, setSk] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [merged, setMerged] = useState<number | null>(null);

  const errors: Record<string, string> = {
    pair_bad_code: t.pairBadCode,
    pair_wrong_code: t.pairWrongCode,
    pair_no_device: t.pairNoDevice,
    pair_other_account: t.pairOtherAccount,
    invalid_credentials: t.invalidCredentials,
    invalid_secret_key: t.invalidSecretKey,
  };
  const run = (f: () => Promise<void>) => async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try { await f(); } catch (err) { setError(errors[errorCode(err)] ?? errorMessage(err)); }
    setBusy(false);
  };

  return (
    <Modal onClose={busy ? () => {} : onClose}>
      <h3>{t.rejoinTitle}</h3>
      {merged !== null ? (
        <div className="stack">
          <div className="notice">{t.rejoinDone.replace('{n}', String(merged))}</div>
          <div className="modal-actions"><button className="btn primary" onClick={onClose}>{t.done}</button></div>
        </div>
      ) : !peer ? (
        <form className="stack" onSubmit={run(async () => setPeer(await api.rejoinStart(code)))}>
          <p className="muted">{t.rejoinIntro}</p>
          <div>
            <label>{t.pairingCode}</label>
            <input className="mono pair-input" autoFocus inputMode="numeric" placeholder="123-456-789" value={code} onChange={(e) => setCode(e.target.value)} />
          </div>
          {busy && <div className="muted small">{t.searchingDevice}</div>}
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose} disabled={busy}>{t.cancel}</button>
            <button className="btn primary" disabled={busy || code.replace(/\D/g, '').length !== 9}>{t.connect}</button>
          </div>
        </form>
      ) : (
        <form className="stack" onSubmit={run(async () => { setMerged(await api.rejoinFinish(pw, sk)); setPw(''); })}>
          <p className="muted">{t.connectedTo.replace('{name}', peer)} {t.rejoinUnlockText}</p>
          <div>
            <label>{t.masterPassword}</label>
            <input type="password" autoFocus autoComplete="off" value={pw} onChange={(e) => setPw(e.target.value)} />
          </div>
          <div>
            <label>{t.newSecretKey}</label>
            <input className="mono" autoComplete="off" spellCheck={false} placeholder="A3-XXXXXX-…" value={sk} onChange={(e) => setSk(e.target.value)} />
          </div>
          {busy && <div className="muted small">{t.unlocking}</div>}
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose} disabled={busy}>{t.cancel}</button>
            <button className="btn primary" disabled={busy || !pw || !sk}>{t.rejoinButton}</button>
          </div>
        </form>
      )}
    </Modal>
  );
}
