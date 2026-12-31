import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { FileUp, KeyRound } from 'lucide-react';
import { api, errorCode, errorMessage } from '../api';
import { useI18n } from '../i18n';
import type { ImportPreview, ImportResult, Vault } from '../types';
import { Modal } from './common';

/** The core reports warnings in English; translate the known ones. */
function translateWarning(w: string, lang: string): string {
  if (lang !== 'es') return w;
  const rules: [RegExp, string][] = [
    [/^(\d+) attachment\(s\) can't be downloaded by the direct import: .*$/, '$1 archivo(s) adjunto(s) no se pueden descargar con la conexión directa: exporta un .1pux desde la app de 1Password e impórtalo para añadirlos a estos mismos elementos'],
    [/^(\d+) attachment\(s\) were not found in the export and were not imported$/, '$1 archivo(s) adjunto(s) no venían en la exportación y se omitieron'],
    [/^(\d+) attachment\(s\) larger than 25 MB were not imported$/, '$1 archivo(s) adjunto(s) de más de 25 MB se omitieron'],
    [/^(\d+) passkey\(s\) were exported without their private key and were not imported$/, '$1 llave(s) de acceso (passkeys) venían sin su clave privada y se omitieron'],
    [/^(.*): a passkey without its key could not be imported$/, '$1: la llave de acceso (passkey) venía sin su clave y se omitió'],
    [/^(\d+) item\(s\) could not be decrypted and were skipped$/, '$1 elemento(s) no se pudieron descifrar y se omitieron'],
    [/^(\d+) passkey\(s\) from the legacy server cannot be migrated and were skipped$/, '$1 llave(s) de acceso del servidor antiguo no se pueden migrar y se omitieron'],
    [/^row (\d+): /, 'fila $1: '],
  ];
  for (const [re, to] of rules) if (re.test(w)) return w.replace(re, to);
  return w;
}

export function ImportDialog({ vaults, onClose, onImported }: { vaults: Vault[]; onClose: () => void; onImported: () => void }) {
  const { t, lang } = useI18n();
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [result, setResult] = useState<ImportResult | null>(null);
  const [target, setTarget] = useState(vaults[0]?.id ?? '');
  const [foldersAsVaults, setFoldersAsVaults] = useState(true);
  const [skipDup, setSkipDup] = useState(true);
  const [deleteSource, setDeleteSource] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [mode, setMode] = useState<'choose' | 'op' | 'totp'>('choose');
  const [needsPw, setNeedsPw] = useState<string | null>(null);
  const [exportPw, setExportPw] = useState('');
  const [op, setOp] = useState({ email: '', address: 'my.1password.com', secretKey: '', password: '' });
  const [totp, setTotp] = useState('');
  const [progress, setProgress] = useState<{ stage: string; done: number; total: number; items: number } | null>(null);

  useEffect(() => {
    const un = listen<{ stage: string; done: number; total: number; items: number }>('onepassword-progress', (e) => setProgress(e.payload));
    return () => { un.then((f) => f()); };
  }, []);

  const progressView = (
    <div className="progress-box">
      <div className="stage">
        {!progress || progress.stage === 'signin' ? t.opStageSignin
          : progress.stage === 'keys' ? t.opStageKeys
          : progress.stage === 'vaults' ? t.opStageVaults(progress.done, progress.total, progress.items)
          : t.opStagePreparing}
      </div>
      {progress?.stage === 'vaults' && progress.total > 0
        ? <div className="progress"><div style={{ width: `${Math.round((progress.done / progress.total) * 100)}%` }} /></div>
        : <div className="progress indeterminate"><div /></div>}
      <div className="muted small">{t.opKeepOpen}</div>
    </div>
  );

  const close = () => {
    if (busy) return; // never abandon an import half-way
    if (preview && !result) api.importCancel().catch(() => {});
    if (mode === 'totp') api.onePasswordCancel().catch(() => {});
    onClose();
  };

  const opError = (e: unknown) => {
    const map: Record<string, string> = {
      op_invalid_credentials: t.opInvalidCredentials,
      op_invalid_secret_key: t.opInvalidSecretKey,
      op_invalid_address: t.opInvalidAddress,
      op_invalid_totp: t.opInvalidTotp,
      op_sso_unsupported: t.opSsoUnsupported,
      op_network: t.opNetwork,
    };
    setError(map[errorCode(e)] ?? errorMessage(e));
  };

  const signIn = async () => {
    setError('');
    setProgress(null);
    setBusy(true);
    try {
      const step = await api.onePasswordSignIn(op.email, op.address, op.secretKey, op.password);
      setOp((o) => ({ ...o, password: '' }));
      if (step.status === 'needTotp') setMode('totp');
      else setPreview(step.preview);
    } catch (e) {
      opError(e);
    }
    setBusy(false);
  };

  const sendTotp = async () => {
    setError('');
    setProgress(null);
    setBusy(true);
    try {
      const step = await api.onePasswordTotp(totp);
      if (step.status === 'preview') setPreview(step.preview);
    } catch (e) {
      if (errorCode(e) !== 'op_invalid_totp') setMode('op');
      opError(e);
    }
    setTotp('');
    setBusy(false);
  };

  const pick = async () => {
    setError('');
    setBusy(true);
    try {
      const p = await api.importPick();
      if (p) setPreview(p);
    } catch (e) {
      const code = errorCode(e);
      if (code === 'export_password_required') setNeedsPw(errorMessage(e));
      else setError(code === 'export_other_account' ? t.exportOtherAccount : errorMessage(e));
    }
    setBusy(false);
  };

  const openExport = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError('');
    try {
      setPreview(await api.importExportPassword(exportPw));
      setNeedsPw(null);
    } catch (err) {
      setError(errorCode(err) === 'invalid_credentials' ? t.exportWrongPassword : errorMessage(err));
    }
    setExportPw('');
    setBusy(false);
  };

  const commit = async () => {
    setBusy(true);
    setError('');
    try {
      setResult(await api.importCommit(target, foldersAsVaults && preview!.folders.length > 0, skipDup, deleteSource));
      onImported();
    } catch (e) {
      setError(errorMessage(e));
    }
    setBusy(false);
  };

  const check = (checked: boolean, set: (v: boolean) => void, label: string) => (
    <label className="check-row">
      <input type="checkbox" checked={checked} onChange={(e) => set(e.target.checked)} /> <span>{label}</span>
    </label>
  );

  return (
    <Modal onClose={close}>
      <h3>{t.importTitle}</h3>
      {result ? (
        <div className="stack">
          <div className="card" style={{ padding: 16, marginBottom: 0 }}>
            <div><b>{t.importDone}</b></div>
            <div className="muted" style={{ marginTop: 8 }}>
              {t.imported}: {result.imported} · {t.duplicatesFound}: {result.duplicatesSkipped} · {t.vaultsCreated}: {result.vaultsCreated}{result.attachmentsAdded > 0 && <> · {t.attachments}: {result.attachmentsAdded}</>}
            </div>
          </div>
          {mode === 'choose' && (
            <div className={result.sourceDeleted ? 'muted small' : 'error-text'}>
              {result.sourceDeleted ? t.sourceDeletedNote : t.sourceKeptNote}
            </div>
          )}
          <div className="modal-actions"><button className="btn primary" onClick={onClose}>{t.done}</button></div>
        </div>
      ) : !preview && needsPw ? (
        <form className="stack" onSubmit={openExport}>
          <p className="muted">{t.exportEnterPassword.replace('{file}', needsPw)}</p>
          <input type="password" autoFocus autoComplete="off" value={exportPw} onChange={(e) => setExportPw(e.target.value)} />
          {busy && <div className="muted small">{t.decrypting}</div>}
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={() => { setNeedsPw(null); setError(''); }} disabled={busy}>{t.back}</button>
            <button type="submit" className="btn primary" disabled={busy || !exportPw}>{t.open}</button>
          </div>
        </form>
      ) : !preview && mode === 'choose' ? (
        <div className="stack">
          <button className="import-method" onClick={() => { setError(''); setMode('op'); }}>
            <KeyRound size={20} />
            <span><b>{t.opDirectTitle}</b><small>{t.opDirectText}</small></span>
          </button>
          <button className="import-method" onClick={pick} disabled={busy}>
            <FileUp size={20} />
            <span><b>{t.chooseFile}</b><small>{t.importIntro}</small></span>
          </button>
          <p className="muted small">{t.importLegacyHint}</p>
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions"><button className="btn" onClick={close}>{t.cancel}</button></div>
        </div>
      ) : !preview && mode === 'op' ? (
        busy ? progressView : <form className="stack" onSubmit={(e) => { e.preventDefault(); signIn(); }}>
          <p className="muted small" style={{ lineHeight: 1.5 }}>{t.opPrivacy}</p>
          <div><label>{t.opEmail}</label><input type="email" autoFocus value={op.email} onChange={(e) => setOp({ ...op, email: e.target.value })} /></div>
          <div><label>{t.opAddress}</label><input value={op.address} onChange={(e) => setOp({ ...op, address: e.target.value })} /></div>
          <div><label>{t.opSecretKey}</label><input className="mono" placeholder="A3-XXXXXX-XXXXXX-XXXXX-XXXXX-XXXXX-XXXXX" value={op.secretKey} onChange={(e) => setOp({ ...op, secretKey: e.target.value })} autoComplete="off" spellCheck={false} /></div>
          <div><label>{t.opPassword}</label><input type="password" value={op.password} onChange={(e) => setOp({ ...op, password: e.target.value })} autoComplete="off" /></div>
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={() => setMode('choose')} disabled={busy}>{t.back}</button>
            <button type="submit" className="btn primary" disabled={busy || !op.email || !op.secretKey || !op.password}>{t.opSignIn}</button>
          </div>
        </form>
      ) : !preview ? (
        busy ? progressView : <form className="stack" onSubmit={(e) => { e.preventDefault(); sendTotp(); }}>
          <p className="muted">{t.opTotpText}</p>
          <input className="mono" autoFocus inputMode="numeric" maxLength={8} value={totp} onChange={(e) => setTotp(e.target.value)} placeholder="123456" />
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button type="button" className="btn" onClick={close} disabled={busy}>{t.cancel}</button>
            <button type="submit" className="btn primary" disabled={busy || totp.replace(/\D/g, '').length < 6}>{t.opVerify}</button>
          </div>
        </form>
      ) : (
        <div className="stack">
          <p className="muted small">{t.importReview}</p>
          <div className="card" style={{ marginBottom: 0 }}>
            <div className="field-row static"><div className="grow muted">{preview.fileName}</div></div>
            <div className="field-row static"><div className="grow">{t.detectedFormat}</div><b>{preview.format}</b></div>
            <div className="field-row static"><div className="grow">{t.itemsFound}</div><b>{preview.total}</b></div>
            <div className="field-row static"><div className="grow">{t.duplicatesFound}</div><b>{preview.duplicates}</b></div>
            {preview.skipped > 0 && <div className="field-row static"><div className="grow">{t.skippedRows}</div><b>{preview.skipped}</b></div>}
            {preview.folders.length > 0 && (
              <div className="field-row static"><div className="grow">{t.folders}</div><b>{preview.folders.length}</b></div>
            )}
          </div>
          {preview.folders.length > 0 && (
            <div className="folder-chips">{preview.folders.map((f) => <span key={f}>{f}</span>)}</div>
          )}
          {preview.sample.length > 0 && <div className="small muted">{preview.sample.join(' · ')}{preview.total > preview.sample.length ? ' …' : ''}</div>}
          {preview.warnings.length > 0 && (
            <div className="notice warn">
              <b>{t.warnings}:</b>
              <ul style={{ marginLeft: 18, marginTop: 4 }}>{preview.warnings.map((w, i) => <li key={i}>{translateWarning(w, lang)}</li>)}</ul>
            </div>
          )}
          <div>
            <label>{t.targetVault}</label>
            <select value={target} onChange={(e) => setTarget(e.target.value)}>
              {vaults.map((v) => <option key={v.id} value={v.id}>{v.data.name}</option>)}
            </select>
          </div>
          {preview.folders.length > 0 && check(foldersAsVaults, setFoldersAsVaults, t.foldersAsVaults)}
          {check(skipDup, setSkipDup, t.skipDuplicates)}
          {mode === 'choose' && check(deleteSource, setDeleteSource, t.deleteSource)}
          {busy && <div className="muted small">{t.importing}</div>}
          {error && <div className="error-text">{error}</div>}
          <div className="modal-actions">
            <button className="btn" onClick={close} disabled={busy}>{t.cancel}</button>
            <button className="btn primary" onClick={commit} disabled={busy || preview.total === 0}>
              {busy ? t.importing : t.importCount(skipDup ? preview.total - preview.duplicates : preview.total)}
            </button>
          </div>
        </div>
      )}
    </Modal>
  );
}
