import { useEffect, useState, type ReactNode } from 'react';
import { entropyBits } from '../api';
import { useI18n } from '../i18n';

export function Modal({ children, onClose, small, className }: { children: ReactNode; onClose: () => void; small?: boolean; className?: string }) {
  useEffect(() => {
    const h = (e: KeyboardEvent) => e.key === 'Escape' && onClose();
    window.addEventListener('keydown', h);
    return () => window.removeEventListener('keydown', h);
  }, [onClose]);
  return (
    <div className="overlay" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className={`modal${small ? ' sm' : ''}${className ? ` ${className}` : ''}`} role="dialog" aria-modal="true">{children}</div>
    </div>
  );
}

export function StrengthMeter({ password }: { password: string }) {
  const { t } = useI18n();
  if (!password) return null;
  const bits = entropyBits(password);
  const [label, color] =
    bits < 40 ? [t.strengthWeak, 'var(--danger)'] :
    bits < 60 ? [t.strengthFair, 'var(--warning)'] :
    bits < 90 ? [t.strengthStrong, 'var(--success)'] : [t.strengthVeryStrong, 'var(--success)'];
  return (
    <div>
      <div className="strength"><div style={{ width: `${Math.min(100, (bits / 110) * 100)}%`, background: color }} /></div>
      <div className="small muted" style={{ marginTop: 4 }}>{label} · {Math.round(bits)} bits</div>
    </div>
  );
}

let toastSetter: ((m: string | null) => void) | null = null;

export function showToast(message: string) {
  toastSetter?.(message);
}

export function ToastHost() {
  const [msg, setMsg] = useState<string | null>(null);
  useEffect(() => {
    toastSetter = setMsg;
    return () => { toastSetter = null; };
  }, []);
  useEffect(() => {
    if (!msg) return;
    const id = setTimeout(() => setMsg(null), 2600);
    return () => clearTimeout(id);
  }, [msg]);
  return msg ? <div className="toast">{msg}</div> : null;
}

export function formatDate(unix: number, lang: string) {
  return new Date(unix * 1000).toLocaleString(lang === 'en' ? 'en-US' : 'es-ES', { dateStyle: 'medium', timeStyle: 'short' });
}

let confirmSetter: ((req: { message: string; resolve: (ok: boolean) => void } | null) => void) | null = null;

/** Promise-based replacement for window.confirm(). */
export function askConfirm(message: string): Promise<boolean> {
  return new Promise((resolve) => {
    if (!confirmSetter) return resolve(false);
    confirmSetter({ message, resolve });
  });
}

export function ConfirmHost() {
  const { t } = useI18n();
  const [req, setReq] = useState<{ message: string; resolve: (ok: boolean) => void } | null>(null);
  useEffect(() => {
    confirmSetter = setReq;
    return () => { confirmSetter = null; };
  }, []);
  if (!req) return null;
  const answer = (ok: boolean) => { req.resolve(ok); setReq(null); };
  return (
    <Modal small onClose={() => answer(false)}>
      <p style={{ lineHeight: 1.5 }}>{req.message}</p>
      <div className="modal-actions">
        <button className="btn" onClick={() => answer(false)}>{t.cancel}</button>
        <button className="btn primary" autoFocus onClick={() => answer(true)}>{t.continue}</button>
      </div>
    </Modal>
  );
}
