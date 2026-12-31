import { useCallback, useEffect, useState } from 'react';
import { Copy, RefreshCw } from 'lucide-react';
import { api } from '../api';
import { useI18n } from '../i18n';
import type { GeneratorOptions } from '../types';
import { showToast, StrengthMeter } from './common';

export function PasswordGenerator({ onUse }: { onUse?: (pw: string) => void }) {
  const { t } = useI18n();
  const [opts, setOpts] = useState<GeneratorOptions>({
    length: 20, lowercase: true, uppercase: true, digits: true, symbols: true, avoid_ambiguous: false,
  });
  const [pw, setPw] = useState('');

  const regen = useCallback(() => {
    api.generatePassword(opts).then(setPw).catch(() => setPw(''));
  }, [opts]);
  useEffect(regen, [regen]);

  const toggle = (k: keyof GeneratorOptions) => setOpts((o) => {
    const next = { ...o, [k]: !o[k] };
    return next.lowercase || next.uppercase || next.digits || next.symbols ? next : o;
  });

  return (
    <div className="popover stack">
      <div className="row">
        <div className="grow mono" style={{ fontSize: 16, wordBreak: 'break-all', userSelect: 'text', lineHeight: 1.45 }}>{pw}</div>
        <button type="button" className="icon-btn" title={t.regenerate} onClick={regen}><RefreshCw size={16} /></button>
        <button type="button" className="icon-btn" title={t.copy}
          onClick={() => api.copySecret(pw).then(() => showToast(t.copied))}><Copy size={16} /></button>
      </div>
      <StrengthMeter password={pw} />
      <div>
        <label>{t.length}: {opts.length}</label>
        <input type="range" min={8} max={64} value={opts.length}
          onChange={(e) => setOpts({ ...opts, length: Number(e.target.value) })} />
      </div>
      <div className="grid2">
        {(['lowercase', 'uppercase', 'digits', 'symbols'] as const).map((k) => (
          <label key={k} className="check-row">
            <input type="checkbox" checked={opts[k]} onChange={() => toggle(k)} /> {t[k]}
          </label>
        ))}
        <label className="check-row">
          <input type="checkbox" checked={opts.avoid_ambiguous} onChange={() => toggle('avoid_ambiguous')} /> {t.avoidAmbiguous}
        </label>
      </div>
      {onUse && <button type="button" className="btn primary" onClick={() => onUse(pw)}>{t.usePassword}</button>}
    </div>
  );
}
