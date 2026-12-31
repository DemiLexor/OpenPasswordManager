import { useState } from 'react';
import { Archive, ArrowRightLeft, Copy, Download, Ellipsis, Eye, EyeOff, Fingerprint, History, Paperclip, Pencil, Share2, ShieldAlert, Star, Trash2 } from 'lucide-react';
import { api, entropyBits, errorMessage } from '../api';
import { ItemIcon, VaultAvatar } from '../categories';
import { categoryLabels, useI18n } from '../i18n';
import type { Item, Vault } from '../types';
import type { ItemAlerts } from '../scan';
import { askConfirm, formatDate, Modal, showToast } from './common';
import { OtpCode } from './OtpCode';
import { ShareDialog } from './SharingPage';

interface Props {
  item: Item;
  vaults: Vault[];
  onEdit: () => void;
  onToggle: (key: 'favorite' | 'archived') => void;
  onMove: (vaultId: string) => void;
  onDelete: () => void;
  onChanged: (item: Item) => void;
  alerts?: ItemAlerts | null;
}

function AlertBanner({ alerts }: { alerts: ItemAlerts }) {
  const { t, lang } = useI18n();
  const nf = new Intl.NumberFormat(lang);
  return (
    <div className="item-alert">
      <ShieldAlert size={18} />
      <div className="grow">
        {alerts.breachCount !== null && <div><b>{t.alertBreached}</b> {t.alertBreachedText(nf.format(alerts.breachCount))}</div>}
        {alerts.site && <div><b>{t.alertSite}</b> {t.alertSiteText(alerts.site.title, alerts.site.breachDate)}</div>}
        {alerts.emails.map((e) => <div key={e.email}><b>{t.alertEmail}</b> {t.alertEmailText(e.email, e.breaches.length)}</div>)}
      </div>
    </div>
  );
}

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(n < 10 * 1024 ? 1 : 0)} KB`;
  return `${(n / 1024 / 1024).toFixed(1)} MB`;
}

function Attachments({ item, onChanged }: { item: Item; onChanged: (item: Item) => void }) {
  const { t } = useI18n();
  const [busy, setBusy] = useState(false);
  const files = item.data.attachments ?? [];
  const run = async (f: () => Promise<void>) => {
    if (busy) return;
    setBusy(true);
    try { await f(); } catch (e) { showToast(errorMessage(e)); } finally { setBusy(false); }
  };
  const add = () => run(async () => {
    const it = await api.attachmentAdd(item.id);
    if (it) { onChanged(it); showToast(t.attachmentAdded); }
  });
  const save = (id: string) => run(async () => { if (await api.attachmentSave(item.id, id)) showToast(t.attachmentSaved); });
  const remove = (id: string, name: string) => run(async () => {
    if (await askConfirm(t.attachmentConfirmDelete.replace('{name}', name))) onChanged(await api.attachmentRemove(item.id, id));
  });
  return (
    <div className="card attachments">
      <div className="field-row">
        <div className="grow"><div className="field-label">{t.attachments}</div></div>
        <button className="btn plain" disabled={busy} onClick={add}><Paperclip size={14} /> {t.attachmentAdd}</button>
      </div>
      {files.map((f) => (
        <div className="field-row" key={f.id}>
          <Paperclip size={16} className="muted" />
          <div className="grow" style={{ minWidth: 0 }}>
            <div className="field-value ellipsis" title={f.name}>{f.name}</div>
            <div className="field-hint">{formatBytes(f.size)}</div>
          </div>
          <div className="field-actions">
            <button className="icon-btn" title={t.attachmentSave} disabled={busy} onClick={() => save(f.id)}><Download size={16} /></button>
            <button className="icon-btn" title={t.delete} disabled={busy} onClick={() => remove(f.id, f.name)}><Trash2 size={16} /></button>
          </div>
        </div>
      ))}
    </div>
  );
}

/** `https://` muted, host highlighted, rest normal — makes look-alike domains easier to spot. */
function UrlValue({ url }: { url: string }) {
  const m = url.match(/^([a-z][a-z0-9+.-]*:\/\/)?([^/?#]*)(.*)$/i);
  if (!m) return <>{url}</>;
  return (
    <>
      <span className="muted">{m[1] ?? ''}</span>
      <span className="link-host">{m[2]}</span>
      <span className="muted">{m[3]}</span>
    </>
  );
}

function Strength({ password }: { password: string }) {
  const { t } = useI18n();
  const bits = entropyBits(password);
  const [label, color] =
    bits < 40 ? [t.strengthWeak, 'var(--danger)'] :
    bits < 60 ? [t.strengthFair, 'var(--warning)'] :
    bits < 90 ? [t.strengthStrong, 'var(--success)'] : [t.strengthFantastic, 'var(--success)'];
  return (
    <span className="strength-badge">{label}<span className="strength-ring" style={{ color }} /></span>
  );
}

function Row({ label, value, secret, mono, url, extra, onCopy }: {
  label: string; value: string; secret?: boolean; mono?: boolean; url?: boolean; extra?: React.ReactNode; onCopy?: () => void;
}) {
  const { t } = useI18n();
  const [shown, setShown] = useState(false);
  const hidden = secret && !shown;
  const copy = onCopy ?? (() => api.copySecret(value).then(() => showToast(t.copied)));
  return (
    <div className="field-row">
      <div className="grow">
        <div className="field-label">{label}</div>
        <div className={`field-value${mono || (secret && shown) ? ' mono' : ''}${hidden ? ' secret' : ''}`}>
          {hidden ? '••••••••••••' : url ? <UrlValue url={value} /> : value}
        </div>
      </div>
      {extra}
      <div className="field-actions">
        {secret && (
          <button className="icon-btn" title={shown ? t.hide : t.show} onClick={() => setShown(!shown)}>
            {shown ? <EyeOff size={16} /> : <Eye size={16} />}
          </button>
        )}
        <button className="icon-btn" title={t.copy} onClick={copy}><Copy size={16} /></button>
      </div>
    </div>
  );
}

export function ItemDetail({ item, vaults, onEdit, onToggle, onMove, onDelete, onChanged, alerts }: Props) {
  const { t, lang } = useI18n();
  const [menu, setMenu] = useState(false);
  const [moving, setMoving] = useState(false);
  const [history, setHistory] = useState(false);
  const [sharing, setSharing] = useState(false);
  const [otpCode, setOtpCode] = useState('');
  const d = item.data;
  const vault = vaults.find((v) => v.id === item.vaultId);
  const secretKinds = new Set(['password', 'concealed']);
  const hasMain = d.username || d.password || d.otp || d.urls.length > 0;
  const readOnly = vault?.data.group?.role === 'viewer';

  return (
    <>
      <div className="detail-bar">
        {vault && <span className="vault-chip"><VaultAvatar name={vault.data.name} /><span className="ellipsis">{vault.data.name}</span>{readOnly && <span className="badge">{t.readOnly}</span>}</span>}
        <span className="spacer" />
        {!readOnly && <button className="icon-btn" title={d.favorite ? t.unfavorite : t.favorite} onClick={() => onToggle('favorite')}>
          <Star size={17} fill={d.favorite ? 'var(--star)' : 'none'} color={d.favorite ? 'var(--star)' : 'currentColor'} />
        </button>}
        <button className="icon-btn" title={t.share} onClick={() => setSharing(true)}><Share2 size={16} /></button>
        {!readOnly && <button className="btn" onClick={onEdit}><Pencil size={14} /> {t.edit}</button>}
        <div style={{ position: 'relative' }}>
          <button className="icon-btn" onClick={() => setMenu(!menu)}><Ellipsis size={18} /></button>
          {menu && (
            <>
              <div style={{ position: 'fixed', inset: 0, zIndex: 19 }} onClick={() => setMenu(false)} />
              <div className="menu">
                {!readOnly && <button onClick={() => { setMenu(false); onToggle('archived'); }}><Archive size={15} /> {d.archived ? t.unarchive : t.archive}</button>}
                {!readOnly && vaults.length > 1 && <button onClick={() => { setMenu(false); setMoving(true); }}><ArrowRightLeft size={15} /> {t.moveTo}</button>}
                {d.password_history.length > 0 && <button onClick={() => { setMenu(false); setHistory(true); }}><History size={15} /> {t.passwordHistory}</button>}
                {!readOnly && <hr />}
                {!readOnly && <button className="danger" onClick={() => { setMenu(false); askConfirm(t.confirmDelete).then((ok) => ok && onDelete()); }}>
                  <Trash2 size={15} /> {t.delete}
                </button>}
                {readOnly && <div className="muted small" style={{ padding: '6px 10px' }}>{t.groupReadOnly}</div>}
              </div>
            </>
          )}
        </div>
      </div>

      <div className="detail">
        <div className="detail-hero">
          <ItemIcon category={d.category} title={d.title} url={d.urls[0]} size="lg" />
          <div className="grow">
            <h2>{d.title}</h2>
            <div className="sub">{categoryLabels[lang][d.category]}</div>
          </div>
        </div>

        {alerts && <AlertBanner alerts={alerts} />}

        {hasMain && (
          <div className="card">
            {d.username && <Row label={t.username} value={d.username} />}
            {d.password && <Row label={t.password} value={d.password} secret extra={<Strength password={d.password} />} />}
            {d.otp && (
              <div className="field-row">
                <div className="grow">
                  <div className="field-label">{t.oneTimePassword}</div>
                  <OtpCode secret={d.otp} onCode={setOtpCode} />
                </div>
                <div className="field-actions">
                  <button className="icon-btn" title={t.copy} onClick={() => api.copySecret(otpCode).then(() => showToast(t.copied))}><Copy size={16} /></button>
                </div>
              </div>
            )}
          </div>
        )}

        {d.urls.length > 0 && (
          <div className="card">
            {d.urls.map((u, i) => <Row key={i} label={d.urls.length > 1 ? `${t.website} ${i + 1}` : t.website} value={u} url />)}
          </div>
        )}

        {d.fields.length > 0 && (
          <div className="card">
            {d.fields.map((f) =>
              f.kind === 'otp' ? (
                <div className="field-row" key={f.id}>
                  <div className="grow"><div className="field-label">{f.label}</div><OtpCode secret={f.value} /></div>
                </div>
              ) : (
                <Row key={f.id} label={f.label === 'Sign in with' ? t.signInWith : f.label || f.kind} value={f.value} secret={secretKinds.has(f.kind)} url={f.kind === 'url'} />
              ),
            )}
          </div>
        )}

        {d.passkey && (
          <div className="card">
            <div className="field-row">
              <Fingerprint size={18} className="muted" />
              <div className="grow">
                <div className="field-label">{t.passkey}</div>
                <div className="field-value">{d.passkey.rpId}{d.passkey.userName ? ` · ${d.passkey.userName}` : ''}</div>
                <div className="field-hint">{t.passkeyNote}</div>
              </div>
            </div>
          </div>
        )}

        {d.notes && <div className="card"><Row label={t.notes} value={d.notes} /></div>}

        <Attachments item={item} onChanged={onChanged} />

        {d.tags.length > 0 && (
          <div style={{ margin: '4px 0 6px' }}>
            {d.tags.map((tg) => <span key={tg} className="tag">{tg}</span>)}
          </div>
        )}
        <div className="meta">
          {t.modified}: {formatDate(item.updatedAt, lang)}<br />
          {t.created}: {formatDate(item.createdAt, lang)}
        </div>
      </div>

      {moving && (
        <Modal small onClose={() => setMoving(false)}>
          <h3>{t.moveTo}</h3>
          <div className="card">
            {vaults.filter((v) => v.id !== item.vaultId && v.data.group?.role !== 'viewer').map((v) => (
              <button key={v.id} className="field-row" style={{ width: '100%', minHeight: 46 }} onClick={() => { setMoving(false); onMove(v.id); }}>
                <VaultAvatar name={v.data.name} /> <span className="grow" style={{ textAlign: 'left' }}>{v.data.name}</span>
              </button>
            ))}
          </div>
        </Modal>
      )}
      {sharing && <ShareDialog itemId={item.id} title={d.title} onClose={() => setSharing(false)} />}
      {history && (
        <Modal small onClose={() => setHistory(false)}>
          <h3>{t.passwordHistory}</h3>
          <div className="card">
            {d.password_history.map((h, i) => (
              <Row key={i} label={formatDate(h.changed_at, lang)} value={h.password} secret />
            ))}
          </div>
          <div className="modal-actions"><button className="btn" onClick={() => setHistory(false)}>{t.done}</button></div>
        </Modal>
      )}
    </>
  );
}
