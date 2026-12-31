import { useEffect, useRef, useState } from 'react';
import { Check, Copy, FileUp, Hash, KeyRound, LoaderCircle, Shield } from 'lucide-react';
import { api, errorMessage } from '../api';
import { useI18n } from '../i18n';
import type { PassEncryptOp } from '../types';
import { showToast } from './common';

type Mode = PassEncryptOp | 'file_base64' | 'file_sha256';

const GROUPS: [string, Mode[]][] = [
  ['peGroupHash', ['bcrypt', 'argon2id', 'sha256', 'sha512', 'sha1', 'md5']],
  ['peGroupVerify', ['verify']],
  ['peGroupEncrypt', ['aes_gcm_encrypt', 'aes_gcm_decrypt', 'aes_cbc_encrypt', 'aes_cbc_decrypt']],
  ['peGroupEncode', ['base64_encode', 'base64_decode', 'hex_encode', 'hex_decode', 'hmac_sha256']],
  ['peGroupFiles', ['file_base64', 'file_sha256']],
];

/** Modes whose output changes on every run (random salt): not recomputed on each keystroke. */
const RANDOM: Mode[] = ['bcrypt', 'argon2id', 'aes_gcm_encrypt', 'aes_cbc_encrypt'];
const SLOW: Mode[] = ['bcrypt', 'argon2id', 'aes_gcm_encrypt', 'aes_gcm_decrypt', 'verify'];
const MAX_FILE = 10 * 1024 * 1024;

/** Developer tools restored from the original OpenPassword; everything runs locally in Rust. */
export function PassEncrypt() {
  const { t } = useI18n();
  const [mode, setMode] = useState<Mode>('bcrypt');
  const [input, setInput] = useState('');
  const [key, setKey] = useState('');
  const [cost, setCost] = useState(12);
  const [output, setOutput] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState(false);
  const seq = useRef(0);
  const isFile = mode === 'file_base64' || mode === 'file_sha256';
  const needsKey = ['hmac_sha256', 'aes_gcm_encrypt', 'aes_gcm_decrypt', 'aes_cbc_encrypt', 'aes_cbc_decrypt', 'verify'].includes(mode);
  const label = (m: Mode) => (t as unknown as Record<string, string>)[`pe_${m}`] ?? m;

  const compute = async () => {
    if (isFile) return;
    const id = ++seq.current;
    if (!input || (needsKey && !key)) { setOutput(''); setError(''); return; }
    setBusy(true);
    try {
      const out = await api.passencrypt(mode as PassEncryptOp, input, needsKey ? key : null, mode === 'bcrypt' ? cost : null);
      if (id !== seq.current) return;
      setOutput(mode === 'verify' ? (out === 'match' ? t.peMatch : t.peNoMatch) : out);
      setError('');
    } catch (e) {
      if (id !== seq.current) return;
      setOutput('');
      const code = errorMessage(e);
      setError((t as unknown as Record<string, string>)[`peErr_${code}`] ?? t.peErr_generic);
    } finally {
      if (id === seq.current) setBusy(false);
    }
  };

  // Deterministic modes update live (debounced); random/slow ones on demand.
  useEffect(() => {
    setOutput(''); setError('');
    if (isFile || RANDOM.includes(mode) || SLOW.includes(mode)) return;
    const h = setTimeout(compute, 150);
    return () => clearTimeout(h);
  }, [input, key, mode]); // eslint-disable-line react-hooks/exhaustive-deps

  const onFile = async (f: File | undefined) => {
    if (!f) return;
    if (f.size > MAX_FILE) { setError(t.peFileTooBig); return; }
    setBusy(true); setError('');
    const buf = await f.arrayBuffer();
    if (mode === 'file_sha256') {
      const d = new Uint8Array(await crypto.subtle.digest('SHA-256', buf));
      setOutput([...d].map((b) => b.toString(16).padStart(2, '0')).join(''));
    } else {
      const r = new FileReader();
      r.onload = () => { setOutput(String(r.result)); setBusy(false); };
      r.readAsDataURL(f);
      return;
    }
    setBusy(false);
  };

  const copy = () => {
    if (!output || mode === 'verify') return;
    api.copySecret(output).then(() => { setCopied(true); showToast(t.copied); setTimeout(() => setCopied(false), 1500); });
  };
  const manual = RANDOM.includes(mode) || SLOW.includes(mode);

  return (
    <div className="page">
      <div className="page-inner">
        <div className="pe-head">
          <div className="pe-icon"><Hash size={26} /></div>
          <div>
            <h2 style={{ margin: 0 }}>PassEncrypt</h2>
            <p className="muted small" style={{ margin: '4px 0 0', lineHeight: 1.5 }}>{t.peIntro}</p>
          </div>
        </div>

        <div className="card pe-card">
          <div className="pe-row">
            <div className="grow">
              <label>{t.peAlgorithm}</label>
              <select value={mode} onChange={(e) => { setMode(e.target.value as Mode); setOutput(''); }}>
                {GROUPS.map(([g, modes]) => (
                  <optgroup key={g} label={(t as unknown as Record<string, string>)[g]}>
                    {modes.map((m) => <option key={m} value={m}>{label(m)}</option>)}
                  </optgroup>
                ))}
              </select>
            </div>
            {mode === 'bcrypt' && (
              <div style={{ width: 140 }}>
                <label>{t.peCost}</label>
                <select value={cost} onChange={(e) => setCost(Number(e.target.value))}>
                  {[10, 11, 12, 13, 14].map((c) => <option key={c} value={c}>{c}</option>)}
                </select>
              </div>
            )}
            {needsKey && (
              <div className="grow">
                <label>{mode === 'verify' ? t.peHash : t.peKey}</label>
                <input type={mode === 'verify' ? 'text' : 'password'} value={key} onChange={(e) => setKey(e.target.value)} autoComplete="off" spellCheck={false}
                  placeholder={mode === 'verify' ? '$2b$12$… / $argon2id$…' : ''} />
              </div>
            )}
          </div>

          <div className="pe-section">
            <label className="row" style={{ gap: 6 }}><KeyRound size={14} /> {isFile ? t.peSelectFile : mode === 'verify' ? t.pePassword : t.peInput}</label>
            {isFile ? (
              <label className="pe-drop">
                <input type="file" onChange={(e) => onFile(e.target.files?.[0])} />
                <FileUp size={18} /> {t.peDrop}
              </label>
            ) : (
              <textarea value={input} onChange={(e) => setInput(e.target.value)} placeholder={t.pePlaceholder} spellCheck={false} autoComplete="off" />
            )}
            {manual && !isFile && (
              <div className="row" style={{ marginTop: 10 }}>
                <button className="btn primary" disabled={busy || !input || (needsKey && !key)} onClick={compute}>{t.peRun}</button>
              </div>
            )}
          </div>

          <div className="pe-section pe-out">
            <div className="row">
              <label className="row grow" style={{ gap: 6, margin: 0 }}>
                <Shield size={14} /> {t.peResult} {busy && <LoaderCircle size={14} className="spin" />}
              </label>
              {output && mode !== 'verify' && (
                <button className="btn" onClick={copy}>{copied ? <Check size={14} /> : <Copy size={14} />} {t.copy}</button>
              )}
            </div>
            <div className={`pe-output${error ? ' err' : ''}${mode === 'verify' && output ? (output === t.peMatch ? ' ok' : ' err') : ''}`}>
              {error || output || <span className="muted">{t.peWaiting}</span>}
            </div>
            <div className="muted small" style={{ marginTop: 10, lineHeight: 1.5 }}>
              {(t as unknown as Record<string, string>)[`peHelp_${mode}`] ?? ''}
            </div>
          </div>
        </div>
        <p className="muted small" style={{ textAlign: 'center' }}>{t.peLocal}</p>
      </div>
    </div>
  );
}
