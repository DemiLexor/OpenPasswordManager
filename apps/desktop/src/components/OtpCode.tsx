import { useEffect, useRef, useState } from 'react';
import { api } from '../api';
import { useI18n } from '../i18n';

/** Live TOTP code with a countdown ring. The code is computed on the Rust side. */
export function OtpCode({ secret, onCode }: { secret: string; onCode?: (code: string) => void }) {
  const { t } = useI18n();
  const [state, setState] = useState<{ code: string; remaining: number; period: number } | null>(null);
  const [invalid, setInvalid] = useState(false);
  const onCodeRef = useRef(onCode);
  onCodeRef.current = onCode;

  useEffect(() => {
    let alive = true;
    const tick = () =>
      api.totpCode(secret)
        .then((r) => { if (alive) { setState(r); setInvalid(false); onCodeRef.current?.(r.code); } })
        .catch(() => alive && setInvalid(true));
    tick();
    const id = setInterval(tick, 1000);
    return () => { alive = false; clearInterval(id); };
  }, [secret]);

  if (invalid) return <span className="error-text">{t.invalidOtp}</span>;
  if (!state) return <span className="otp-code muted">––– –––</span>;
  const pct = state.remaining / state.period;
  const r = 6, c = 2 * Math.PI * r;
  const half = Math.ceil(state.code.length / 2);
  const urgent = state.remaining <= 5;
  return (
    <div className="otp">
      <span className="otp-code" style={urgent ? { color: 'var(--danger)' } : undefined}>
        {state.code.slice(0, half)}<span className="dot">•</span>{state.code.slice(half)}
      </span>
      <span className="otp-timer">
        <svg width="16" height="16" viewBox="0 0 16 16">
          <circle cx="8" cy="8" r={r} stroke="var(--separator)" strokeWidth="2.5" fill="none" />
          <circle cx="8" cy="8" r={r} stroke={urgent ? 'var(--danger)' : 'var(--success)'} strokeWidth="2.5" fill="none"
            strokeDasharray={c} strokeDashoffset={c * (1 - pct)} transform="rotate(-90 8 8)" strokeLinecap="round"
            style={{ transition: 'stroke-dashoffset 1s linear' }} />
        </svg>
        {state.remaining}
      </span>
    </div>
  );
}
