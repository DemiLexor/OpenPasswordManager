import { useState } from 'react';
import { ChevronDown, CircleMinus, Eye, EyeOff, Plus, WandSparkles, X } from 'lucide-react';
import { CATEGORIES, ItemIcon, VaultAvatar } from '../categories';
import { categoryLabels, useI18n } from '../i18n';
import type { Field, FieldKind, Item, ItemData, Vault } from '../types';
import { emptyItem } from '../types';
import { Modal, StrengthMeter } from './common';
import { OtpCode } from './OtpCode';
import { PasswordGenerator } from './PasswordGenerator';

const FIELD_KINDS: FieldKind[] = ['text', 'password', 'concealed', 'url', 'email', 'phone', 'date', 'otp', 'multiline_text'];

interface Props {
  item: Item | null;
  vaults: Vault[];
  defaultVaultId: string;
  onSave: (vaultId: string, data: ItemData) => Promise<void>;
  onClose: () => void;
}

export function ItemForm({ item, vaults, defaultVaultId, onSave, onClose }: Props) {
  const { t, lang } = useI18n();
  const [data, setData] = useState<ItemData>(() => (item ? structuredClone(item.data) : { ...emptyItem(), urls: [''] }));
  const [vaultId, setVaultId] = useState(item?.vaultId ?? defaultVaultId);
  const [tagsText, setTagsText] = useState(data.tags.join(', '));
  const [showGen, setShowGen] = useState(false);
  const [revealPw, setRevealPw] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  const set = <K extends keyof ItemData>(k: K, v: ItemData[K]) => setData((d) => ({ ...d, [k]: v }));
  const opt = (v: string) => (v.trim() === '' ? null : v);
  const setField = (i: number, patch: Partial<Field>) =>
    set('fields', data.fields.map((f, j) => (j === i ? { ...f, ...patch } : f)));
  const vault = vaults.find((v) => v.id === vaultId);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!data.title.trim()) return;
    setSaving(true);
    setError('');
    try {
      const tags = [...new Set(tagsText.split(',').map((s) => s.trim()).filter(Boolean))];
      const urls = data.urls.map((u) => u.trim()).filter(Boolean);
      const fields = data.fields.filter((f) => f.label.trim() || f.value.trim());
      await onSave(vaultId, { ...data, title: data.title.trim(), tags, urls, fields });
    } catch {
      setError(t.error);
      setSaving(false);
    }
  };

  return (
    <Modal onClose={onClose} className="sheet">
      <form onSubmit={submit} style={{ display: 'contents' }}>
        <div className="sheet-head">
          <span />
          <h3>{item ? t.edit : t.newItem}</h3>
          <button type="button" className="icon-btn" title={t.cancel} onClick={onClose}><X size={17} /></button>
        </div>

        <div className="sheet-body">
          <div className="title-row">
            <div className="icon-picker" title={t.category}>
              <ItemIcon category={data.category} title={data.title} size="lg" />
              <span className="chev-badge"><ChevronDown size={13} strokeWidth={2.6} /></span>
              <select value={data.category} aria-label={t.category} onChange={(e) => set('category', e.target.value as ItemData['category'])}>
                {CATEGORIES.map((c) => <option key={c.id} value={c.id}>{categoryLabels[lang][c.id]}</option>)}
              </select>
            </div>
            <input className="title-input" autoFocus required placeholder={t.titlePlaceholder} value={data.title}
              onChange={(e) => set('title', e.target.value)} autoComplete="off" />
          </div>

          <div className="group">
            <div className="group-row">
              <div className="grow">
                <div className="gl">{t.username}</div>
                <input value={data.username ?? ''} placeholder={t.username} onChange={(e) => set('username', opt(e.target.value))} autoComplete="off" spellCheck={false} />
              </div>
            </div>
            <div className="group-row">
              <div className="grow">
                <div className="gl">{t.password}</div>
                <input className="mono" type={revealPw ? 'text' : 'password'} value={data.password ?? ''} placeholder={t.password}
                  onChange={(e) => set('password', opt(e.target.value))} autoComplete="new-password" spellCheck={false} />
                <StrengthMeter password={data.password ?? ''} />
              </div>
              <button type="button" className="icon-btn" title={revealPw ? t.hide : t.show} onClick={() => setRevealPw(!revealPw)}>
                {revealPw ? <EyeOff size={16} /> : <Eye size={16} />}
              </button>
              <button type="button" className="icon-btn" title={t.generator} onClick={() => setShowGen(!showGen)}
                style={showGen ? { color: 'var(--accent)' } : undefined}>
                <WandSparkles size={16} />
              </button>
            </div>
            <div className="group-row">
              <div className="grow">
                <div className="gl">{t.oneTimePassword}</div>
                <input className="mono" value={data.otp ?? ''} placeholder={t.otpHint} onChange={(e) => set('otp', opt(e.target.value))}
                  autoComplete="off" spellCheck={false} />
                {data.otp && <div style={{ marginTop: 6 }}><OtpCode secret={data.otp} /></div>}
              </div>
            </div>
          </div>
          {showGen && <PasswordGenerator onUse={(pw) => { set('password', pw); setShowGen(false); setRevealPw(true); }} />}

          <div className="group">
            {data.urls.map((u, i) => (
              <div className="group-row" key={i}>
                <div className="grow">
                  <div className="gl">{t.website}</div>
                  <input value={u} placeholder="https://example.com" autoComplete="off" spellCheck={false}
                    onChange={(e) => set('urls', data.urls.map((x, j) => (j === i ? e.target.value : x)))} />
                </div>
                <button type="button" className="icon-btn" style={{ color: 'var(--danger)' }} title={t.delete}
                  onClick={() => set('urls', data.urls.filter((_, j) => j !== i))}><CircleMinus size={17} /></button>
              </div>
            ))}
            <button type="button" className="group-add" onClick={() => set('urls', [...data.urls, ''])}>
              <Plus size={15} /> {t.addAnotherSite}
            </button>
          </div>

          <div className="group">
            {data.fields.map((f, i) => (
              <div className="group-row" key={f.id}>
                <div className="grow">
                  <div className="gl">
                    <input className="gl-input" placeholder={t.fieldLabel} autoComplete="off" value={f.label}
                      onChange={(e) => setField(i, { label: e.target.value })} />
                    <select className="kind-select" value={f.kind} onChange={(e) => setField(i, { kind: e.target.value as FieldKind })}>
                      {FIELD_KINDS.map((k) => <option key={k} value={k}>{k.replace('_', ' ')}</option>)}
                    </select>
                  </div>
                  {f.kind === 'multiline_text' ? (
                    <textarea value={f.value} onChange={(e) => setField(i, { value: e.target.value })} spellCheck={false} />
                  ) : (
                    <input className={f.kind === 'password' || f.kind === 'concealed' || f.kind === 'otp' ? 'mono' : undefined}
                      type={f.kind === 'password' || f.kind === 'concealed' ? 'password' : 'text'} value={f.value}
                      onChange={(e) => setField(i, { value: e.target.value })} autoComplete="new-password" spellCheck={false} />
                  )}
                </div>
                <button type="button" className="icon-btn" style={{ color: 'var(--danger)' }} title={t.delete}
                  onClick={() => set('fields', data.fields.filter((_, j) => j !== i))}><CircleMinus size={17} /></button>
              </div>
            ))}
            <button type="button" className="group-add"
              onClick={() => set('fields', [...data.fields, { id: crypto.randomUUID(), label: '', kind: 'text', value: '' }])}>
              <Plus size={15} /> {t.addMore}
            </button>
          </div>

          <div className="group">
            <div className="group-row">
              <div className="grow">
                <div className="gl">{t.notes}</div>
                <textarea value={data.notes ?? ''} placeholder={t.notesPlaceholder} onChange={(e) => set('notes', opt(e.target.value))}
                  autoComplete="off" spellCheck={false} />
              </div>
            </div>
          </div>

          <div className="group">
            <div className="group-row">
              <div className="grow">
                <div className="gl">{t.tagsLabel} <span style={{ color: 'var(--text-3)', fontWeight: 400 }}>· {t.tagsHint}</span></div>
                <input value={tagsText} placeholder={t.tagsPlaceholder} onChange={(e) => setTagsText(e.target.value)} autoComplete="off" />
              </div>
            </div>
          </div>
          {error && <div className="error-text">{error}</div>}
        </div>

        <div className="sheet-foot">
          <span className="spacer" />
          <div className="row" style={{ position: 'relative' }}>
            {vault && <span style={{ position: 'absolute', left: 6, pointerEvents: 'none', display: 'flex' }}><VaultAvatar name={vault.data.name} /></span>}
            <select value={vaultId} onChange={(e) => setVaultId(e.target.value)} disabled={!!item} title={t.vault}
              style={{ width: 'auto', minWidth: 150, height: 30, padding: '0 30px 0 32px' }}>
              {vaults.map((v) => <option key={v.id} value={v.id}>{v.data.name}</option>)}
            </select>
          </div>
          <button type="submit" className="btn primary" disabled={saving || !data.title.trim()}>{t.save}</button>
        </div>
      </form>
    </Modal>
  );
}
