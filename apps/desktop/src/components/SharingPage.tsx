import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  Briefcase, Copy, FileInput, FolderOpen, Heart, House, LogOut, Plus, RefreshCw, ShieldCheck, Trash2, TriangleAlert, UserPlus, Users,
} from 'lucide-react';
import { api, errorCode, errorMessage } from '../api';
import { useI18n } from '../i18n';
import type { ContactView, GroupKind, GroupPreview, GroupRole, GroupView, SharePreview, SharingMe, Vault } from '../types';
import { askConfirm, formatDate, Modal, showToast } from './common';

type T = ReturnType<typeof useI18n>['t'];

export const GROUP_KINDS: GroupKind[] = ['family', 'work', 'friends', 'other'];

export function GroupKindIcon({ kind, size = 16 }: { kind: GroupKind; size?: number }) {
  if (kind === 'family') return <House size={size} />;
  if (kind === 'work') return <Briefcase size={size} />;
  if (kind === 'friends') return <Heart size={size} />;
  return <Users size={size} />;
}

export function kindLabel(t: T, kind: GroupKind) {
  return { family: t.groupFamily, work: t.groupWork, friends: t.groupFriends, other: t.groupOther }[kind];
}

export function roleLabel(t: T, role: GroupRole) {
  return { owner: t.roleOwner, member: t.roleMember, viewer: t.roleViewer }[role];
}

/** Turns backend errors about sharing into readable text. */
export function sharingError(t: T, e: unknown): string {
  const code = errorCode(e);
  const msg = errorMessage(e);
  if (code === 'invalid_credentials') return t.shareWrongCode;
  if (code === 'integrity') return t.shareTampered;
  if (msg.includes('expired')) return t.shareExpired;
  if (msg.includes('someone else')) return t.shareNotForYou;
  if (msg.includes('not an OpenPassword share')) return t.shareNotPackage;
  if (msg.includes('contact card')) return t.contactBadCard;
  if (msg.includes('own card')) return t.contactOwnCard;
  if (msg.includes('read-only group')) return t.groupReadOnly;
  if (msg.includes('no OpenPassword group')) return t.groupNoFolder;
  if (msg.includes('not invited')) return t.groupNotInvited;
  if (msg.includes('only the group owner')) return t.groupOwnerOnly;
  if (msg.includes('last vault')) return t.groupLastVault;
  return msg;
}

function SafetyCode({ code }: { code: string }) {
  return <div className="safety-code mono">{code}</div>;
}

export function SharingPage({ vaults, onVaultsChanged }: { vaults: Vault[]; onVaultsChanged: () => void }) {
  const { t, lang } = useI18n();
  const [me, setMe] = useState<SharingMe | null>(null);
  const [contacts, setContacts] = useState<ContactView[]>([]);
  const [groups, setGroups] = useState<GroupView[]>([]);
  const [adding, setAdding] = useState(false);
  const [creating, setCreating] = useState(false);
  const [inviting, setInviting] = useState<GroupView | null>(null);
  const [joining, setJoining] = useState<GroupPreview | null>(null);
  const [receiving, setReceiving] = useState<SharePreview | null>(null);
  const [busy, setBusy] = useState(false);

  const refresh = () => {
    api.sharingMe().then(setMe).catch(() => {});
    api.contactsList().then(setContacts).catch(() => {});
    api.groupsList().then(setGroups).catch(() => {});
  };
  useEffect(() => {
    refresh();
    const un = listen('vault-synced', refresh);
    return () => { un.then((f) => f()); };
  }, []);

  const fail = (e: unknown) => showToast(sharingError(t, e));
  const copy = (text: string) => api.copySecret(text).then(() => showToast(t.copied)).catch(() => {});
  const changed = () => { refresh(); onVaultsChanged(); };

  const inspect = async () => {
    try {
      const p = await api.groupInspect();
      if (p) setJoining(p);
    } catch (e) { fail(e); }
  };
  const syncNow = async () => {
    setBusy(true);
    try {
      const n = await api.groupSyncNow();
      showToast(n ? t.groupSynced.replace('{n}', String(n)) : t.groupUpToDate);
      changed();
    } catch (e) { fail(e); } finally { setBusy(false); }
  };
  const openFile = async () => {
    try {
      const p = await api.sharePick();
      if (p) setReceiving(p);
    } catch (e) { fail(e); }
  };

  return (
    <div className="page">
      <div className="page-inner wide">
        <p className="muted small" style={{ marginTop: 0, marginBottom: 18 }}>{t.sharingIntro}</p>

        <div className="settings-section">
          <h4>{t.myCard}</h4>
          <div className="settings-group">
            <div className="setting-row">
              <span className="grow" style={{ minWidth: 0 }}>
                {me?.name ?? '…'}
                <div className="muted small mono ellipsis">{me?.card}</div>
              </span>
              <button className="btn" disabled={!me} onClick={() => me && copy(me.card)}><Copy size={14} /> {t.copyCard}</button>
            </div>
            <div className="setting-note">{t.myCardNote}</div>
          </div>
        </div>

        <div className="settings-section">
          <h4>{t.contacts}</h4>
          <div className="settings-group">
            {contacts.map((c) => (
              <div className="setting-row" key={c.fingerprint}>
                <span className="grow" style={{ minWidth: 0 }}>
                  {c.name}
                  <div className="muted small mono">{c.safetyCode}</div>
                </span>
                <span className="muted small">{formatDate(c.added, lang)}</span>
                <button className="icon-btn" title={t.delete} onClick={async () => {
                  if (!(await askConfirm(t.contactRemoveConfirm.replace('{n}', c.name)))) return;
                  api.contactRemove(c.fingerprint).then(refresh).catch(fail);
                }}><Trash2 size={15} /></button>
              </div>
            ))}
            <div className="setting-row">
              <span className="grow muted small">{contacts.length ? t.contactsNote : t.contactsEmpty}</span>
              <button className="btn" onClick={() => setAdding(true)}><UserPlus size={14} /> {t.contactAdd}</button>
            </div>
          </div>
        </div>

        <div className="settings-section">
          <h4>{t.groups}</h4>
          {groups.map((g) => (
            <div className="settings-group group-card" key={g.vaultId}>
              <div className="setting-row">
                <span className="group-icon"><GroupKindIcon kind={g.kind} /></span>
                <span className="grow" style={{ minWidth: 0 }}>
                  <b>{g.name}</b> <span className="badge">{kindLabel(t, g.kind)}</span> <span className="badge">{roleLabel(t, g.role)}</span>
                  <div className="muted small ellipsis" title={g.folder}><FolderOpen size={11} style={{ verticalAlign: -1 }} /> {g.folder}</div>
                </span>
                {g.role === 'owner' && <button className="btn" onClick={() => setInviting(g)}><UserPlus size={14} /> {t.groupAddMember}</button>}
                <button className="icon-btn" title={t.groupLeave} onClick={async () => {
                  if (!(await askConfirm(g.role === 'owner' ? t.groupLeaveOwnerConfirm : t.groupLeaveConfirm))) return;
                  api.groupLeave(g.vaultId).then(changed).catch(fail);
                }}><LogOut size={15} /></button>
              </div>
              {!g.folderOk && <div className="setting-note notice warn"><TriangleAlert size={13} style={{ verticalAlign: -2 }} /> {t.groupFolderMissing}</div>}
              {g.members.map((m) => (
                <div className="setting-row member-row" key={m.fingerprint}>
                  <span className="grow">{m.name}{m.fingerprint === me?.fingerprint && <span className="muted"> ({t.you})</span>}</span>
                  {g.role === 'owner' && m.role !== 'owner' ? (
                    <>
                      <select value={m.role} onChange={(e) => api.groupSetMember(g.vaultId, m.fingerprint, e.target.value as GroupRole).then(refresh).catch(fail)}>
                        <option value="member">{t.roleMember}</option>
                        <option value="viewer">{t.roleViewer}</option>
                      </select>
                      <button className="icon-btn" title={t.groupRemoveMember} onClick={async () => {
                        if (!(await askConfirm(t.groupRemoveConfirm.replace('{n}', m.name)))) return;
                        setBusy(true);
                        api.groupRemoveMember(g.vaultId, m.fingerprint).then(refresh).catch(fail).finally(() => setBusy(false));
                      }}><Trash2 size={15} /></button>
                    </>
                  ) : <span className="muted small">{roleLabel(t, m.role)}</span>}
                </div>
              ))}
            </div>
          ))}
          <div className="settings-group">
            <div className="setting-row">
              <span className="grow muted small">{groups.length ? t.groupsNote : t.groupsEmpty}</span>
              {groups.length > 0 && <button className="btn" disabled={busy} onClick={syncNow}><RefreshCw size={14} /> {t.groupSyncNow}</button>}
              <button className="btn" onClick={inspect}><FolderOpen size={14} /> {t.groupJoin}</button>
              <button className="btn primary" onClick={() => setCreating(true)}><Plus size={14} /> {t.groupCreate}</button>
            </div>
          </div>
        </div>

        <div className="settings-section">
          <h4>{t.receiveTitle}</h4>
          <div className="settings-group">
            <div className="setting-row">
              <span className="grow muted small">{t.receiveNote}</span>
              <button className="btn" onClick={openFile}><FileInput size={14} /> {t.receiveOpen}</button>
            </div>
          </div>
        </div>
      </div>

      {adding && <AddContactDialog onClose={() => setAdding(false)} onAdded={() => { setAdding(false); refresh(); }} />}
      {creating && <CreateGroupDialog onClose={() => setCreating(false)} onCreated={() => { setCreating(false); changed(); }} />}
      {inviting && (
        <InviteDialog group={inviting} contacts={contacts} onClose={() => setInviting(null)}
          onDone={() => { setInviting(null); refresh(); }} />
      )}
      {joining && <JoinDialog preview={joining} myCard={me?.card ?? ''} onClose={() => setJoining(null)} onJoined={() => { setJoining(null); changed(); }} />}
      {receiving && <ReceiveDialog preview={receiving} vaults={vaults} onClose={() => setReceiving(null)} onDone={() => { setReceiving(null); onVaultsChanged(); }} />}
    </div>
  );
}

function AddContactDialog({ onClose, onAdded }: { onClose: () => void; onAdded: () => void }) {
  const { t } = useI18n();
  const [card, setCard] = useState('');
  const [preview, setPreview] = useState<ContactView | null>(null);
  const [name, setName] = useState('');
  const [error, setError] = useState('');
  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={async (e) => {
        e.preventDefault();
        setError('');
        try {
          if (!preview) {
            const p = await api.contactPreview(card.trim());
            setPreview(p);
            setName(p.name);
          } else {
            await api.contactAdd(card.trim(), name);
            showToast(t.contactAdded);
            onAdded();
          }
        } catch (err) { setError(sharingError(t, err)); }
      }}>
        <h3 style={{ margin: 0 }}>{t.contactAdd}</h3>
        {!preview ? (
          <>
            <p className="muted small" style={{ margin: 0 }}>{t.contactPaste}</p>
            <textarea className="mono" rows={4} value={card} autoFocus spellCheck={false} placeholder="OPID1-…"
              onChange={(e) => setCard(e.target.value)} />
          </>
        ) : (
          <>
            <label className="field-label">{t.contactName}</label>
            <input value={name} onChange={(e) => setName(e.target.value)} maxLength={64} />
            <label className="field-label"><ShieldCheck size={13} style={{ verticalAlign: -2 }} /> {t.safetyCode}</label>
            <SafetyCode code={preview.safetyCode} />
            <p className="muted small" style={{ margin: 0 }}>{t.safetyCodeNote}</p>
          </>
        )}
        {error && <div className="notice warn small">{error}</div>}
        <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className="btn primary" disabled={!card.trim()}>{preview ? t.contactSave : t.continue}</button>
        </div>
      </form>
    </Modal>
  );
}

function CreateGroupDialog({ onClose, onCreated }: { onClose: () => void; onCreated: () => void }) {
  const { t } = useI18n();
  const [name, setName] = useState('');
  const [kind, setKind] = useState<GroupKind>('family');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={async (e) => {
        e.preventDefault();
        setError('');
        setBusy(true);
        try {
          const g = await api.groupCreate(name.trim(), kind);
          if (g) { showToast(t.groupCreated); onCreated(); }
        } catch (err) { setError(sharingError(t, err)); } finally { setBusy(false); }
      }}>
        <h3 style={{ margin: 0 }}>{t.groupCreate}</h3>
        <label className="field-label">{t.groupName}</label>
        <input value={name} onChange={(e) => setName(e.target.value)} autoFocus maxLength={64} placeholder={t.groupNamePlaceholder} />
        <label className="field-label">{t.groupKind}</label>
        <div className="segmented">
          {GROUP_KINDS.map((k) => (
            <button type="button" key={k} className={kind === k ? 'on' : ''} onClick={() => setKind(k)}>
              <GroupKindIcon kind={k} size={13} /> {kindLabel(t, k)}
            </button>
          ))}
        </div>
        <p className="muted small" style={{ margin: 0 }}>{t.groupFolderNote}</p>
        {error && <div className="notice warn small">{error}</div>}
        <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className="btn primary" disabled={!name.trim() || busy}><FolderOpen size={14} /> {t.groupPickFolder}</button>
        </div>
      </form>
    </Modal>
  );
}

function InviteDialog({ group, contacts, onClose, onDone }: { group: GroupView; contacts: ContactView[]; onClose: () => void; onDone: () => void }) {
  const { t } = useI18n();
  const available = contacts.filter((c) => !group.members.some((m) => m.fingerprint === c.fingerprint));
  const [fp, setFp] = useState(available[0]?.fingerprint ?? '');
  const [role, setRole] = useState<GroupRole>('member');
  const [error, setError] = useState('');
  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={async (e) => {
        e.preventDefault();
        try {
          await api.groupSetMember(group.vaultId, fp, role);
          showToast(t.groupMemberAdded);
          onDone();
        } catch (err) { setError(sharingError(t, err)); }
      }}>
        <h3 style={{ margin: 0 }}>{t.groupAddMember} · {group.name}</h3>
        {available.length === 0 ? (
          <p className="muted small" style={{ margin: 0 }}>{t.groupNoContacts}</p>
        ) : (
          <>
            <label className="field-label">{t.contact}</label>
            <select value={fp} onChange={(e) => setFp(e.target.value)}>
              {available.map((c) => <option key={c.fingerprint} value={c.fingerprint}>{c.name}</option>)}
            </select>
            <label className="field-label">{t.groupRole}</label>
            <div className="segmented">
              <button type="button" className={role === 'member' ? 'on' : ''} onClick={() => setRole('member')}>{t.roleMember}</button>
              <button type="button" className={role === 'viewer' ? 'on' : ''} onClick={() => setRole('viewer')}>{t.roleViewer}</button>
            </div>
            <p className="muted small" style={{ margin: 0 }}>{role === 'member' ? t.roleMemberNote : t.roleViewerNote}</p>
            <p className="muted small" style={{ margin: 0 }}>{t.groupInviteNote}</p>
          </>
        )}
        {error && <div className="notice warn small">{error}</div>}
        <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className="btn primary" disabled={!fp}>{t.groupAddMember}</button>
        </div>
      </form>
    </Modal>
  );
}

function JoinDialog({ preview, myCard, onClose, onJoined }: { preview: GroupPreview; myCard: string; onClose: () => void; onJoined: () => void }) {
  const { t } = useI18n();
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  return (
    <Modal small onClose={onClose}>
      <div className="stack">
        <h3 style={{ margin: 0 }}><GroupKindIcon kind={preview.kind} /> {preview.name}</h3>
        <div className="muted small">{kindLabel(t, preview.kind)} · {t.groupOwner}: <b>{preview.owner.name}</b></div>
        <div className="muted small">{preview.members.map((m) => m.name).join(', ')}</div>
        {preview.alreadyJoined ? (
          <div className="notice small">{t.groupAlreadyJoined}</div>
        ) : !preview.invited ? (
          <>
            <div className="notice warn small">{t.groupNotInvited}</div>
            <button className="btn" onClick={() => api.copySecret(myCard).then(() => showToast(t.copied))}><Copy size={14} /> {t.copyCard}</button>
          </>
        ) : (
          <>
            <label className="field-label"><ShieldCheck size={13} style={{ verticalAlign: -2 }} /> {t.safetyCode}</label>
            {preview.safetyCode && <SafetyCode code={preview.safetyCode} />}
            <p className="muted small" style={{ margin: 0 }}>{t.groupJoinSafety.replace('{n}', preview.owner.name)}</p>
          </>
        )}
        {error && <div className="notice warn small">{error}</div>}
        <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
          <button className="btn" onClick={onClose}>{t.cancel}</button>
          {preview.invited && !preview.alreadyJoined && (
            <button className="btn primary" disabled={busy} onClick={async () => {
              setBusy(true);
              try {
                await api.groupJoin(preview.owner.ed25519);
                showToast(t.groupJoined);
                onJoined();
              } catch (err) { setError(sharingError(t, err)); } finally { setBusy(false); }
            }}>{t.groupJoinConfirm}</button>
          )}
        </div>
      </div>
    </Modal>
  );
}

function ReceiveDialog({ preview: initial, vaults, onClose, onDone }: { preview: SharePreview; vaults: Vault[]; onClose: () => void; onDone: () => void }) {
  const { t, lang } = useI18n();
  const writable = vaults.filter((v) => v.data.group?.role !== 'viewer');
  const [preview, setPreview] = useState(initial);
  const [code, setCode] = useState('');
  const [vault, setVault] = useState(writable[0]?.id ?? '');
  const [error, setError] = useState('');
  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={async (e) => {
        e.preventDefault();
        setError('');
        try {
          if (preview.needsCode) {
            setPreview(await api.shareOpenCode(code.trim()));
          } else {
            const n = await api.shareImport(vault);
            showToast(t.receiveImported.replace('{n}', String(n)));
            onDone();
          }
        } catch (err) { setError(sharingError(t, err)); }
      }}>
        <h3 style={{ margin: 0 }}>{t.receiveTitle}</h3>
        {preview.needsCode ? (
          <>
            <p className="muted small" style={{ margin: 0 }}>{t.receiveCodeNote}</p>
            <input className="mono" value={code} onChange={(e) => setCode(e.target.value)} autoFocus placeholder="OPS-…" spellCheck={false} autoComplete="off" />
          </>
        ) : (
          <>
            <div className="small">
              {preview.from ? <>{t.receiveFrom} <b>{preview.from}</b>{' '}
                {preview.fromContact ? <span className="badge ok">{t.receiveKnown}</span> : <span className="badge warn">{t.receiveUnknown}</span>}</> : t.receiveAnonymous}
            </div>
            {preview.safetyCode && !preview.fromContact && (
              <>
                <SafetyCode code={preview.safetyCode} />
                <p className="muted small" style={{ margin: 0 }}>{t.receiveSafetyNote}</p>
              </>
            )}
            <ul className="small" style={{ margin: 0, paddingLeft: 18 }}>
              {preview.titles.slice(0, 12).map((ti, i) => <li key={i}>{ti || t.untitled}</li>)}
              {preview.titles.length > 12 && <li className="muted">+{preview.titles.length - 12}</li>}
            </ul>
            {preview.expires && <div className="muted small">{t.receiveExpires.replace('{d}', formatDate(preview.expires, lang))}</div>}
            <label className="field-label">{t.receiveInto}</label>
            <select value={vault} onChange={(e) => setVault(e.target.value)}>
              {writable.map((v) => <option key={v.id} value={v.id}>{v.data.name}</option>)}
            </select>
          </>
        )}
        {error && <div className="notice warn small">{error}</div>}
        <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className="btn primary" disabled={preview.needsCode ? !code.trim() : !vault}>{preview.needsCode ? t.continue : t.receiveImport}</button>
        </div>
      </form>
    </Modal>
  );
}

/** Share one item: as a file + code (anyone) or sealed to a contact. */
export function ShareDialog({ itemId, title, onClose }: { itemId: string; title: string; onClose: () => void }) {
  const { t } = useI18n();
  const [contacts, setContacts] = useState<ContactView[]>([]);
  const [mode, setMode] = useState<'code' | 'contact'>('code');
  const [to, setTo] = useState('');
  const [days, setDays] = useState(7);
  const [result, setResult] = useState<{ code: string | null; path: string } | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    api.contactsList().then((c) => { setContacts(c); setTo(c[0]?.fingerprint ?? ''); }).catch(() => {});
  }, []);

  if (result) {
    return (
      <Modal small onClose={onClose}>
        <div className="stack">
          <h3 style={{ margin: 0 }}>{t.shareReady}</h3>
          <div className="muted small" style={{ wordBreak: 'break-all' }}>{result.path}</div>
          {result.code ? (
            <>
              <label className="field-label">{t.shareCode}</label>
              <div className="row" style={{ gap: 8 }}>
                <div className="safety-code mono grow">{result.code}</div>
                <button className="btn" onClick={() => api.copySecret(result.code!).then(() => showToast(t.copied))}><Copy size={14} /></button>
              </div>
              <p className="muted small" style={{ margin: 0 }}>{t.shareCodeNote}</p>
            </>
          ) : <p className="muted small" style={{ margin: 0 }}>{t.shareContactNote}</p>}
          <div className="row" style={{ justifyContent: 'flex-end' }}>
            <button className="btn primary" onClick={onClose}>{t.done}</button>
          </div>
        </div>
      </Modal>
    );
  }

  return (
    <Modal small onClose={onClose}>
      <form className="stack" onSubmit={async (e) => {
        e.preventDefault();
        setError('');
        setBusy(true);
        try {
          const r = await api.shareItems([itemId], mode === 'contact' ? to : null, days);
          if (r) setResult(r);
        } catch (err) { setError(sharingError(t, err)); } finally { setBusy(false); }
      }}>
        <h3 style={{ margin: 0 }}>{t.share} · {title}</h3>
        <div className="segmented">
          <button type="button" className={mode === 'code' ? 'on' : ''} onClick={() => setMode('code')}>{t.shareWithCode}</button>
          <button type="button" className={mode === 'contact' ? 'on' : ''} onClick={() => setMode('contact')}>{t.shareWithContact}</button>
        </div>
        {mode === 'code' ? (
          <p className="muted small" style={{ margin: 0 }}>{t.shareWithCodeNote}</p>
        ) : contacts.length ? (
          <select value={to} onChange={(e) => setTo(e.target.value)}>
            {contacts.map((c) => <option key={c.fingerprint} value={c.fingerprint}>{c.name}</option>)}
          </select>
        ) : <p className="muted small" style={{ margin: 0 }}>{t.shareNoContacts}</p>}
        <label className="field-label">{t.shareExpiry}</label>
        <select value={days} onChange={(e) => setDays(Number(e.target.value))}>
          {[1, 7, 30].map((d) => <option key={d} value={d}>{t.shareDays.replace('{n}', String(d))}</option>)}
          <option value={0}>{t.shareNever}</option>
        </select>
        <p className="muted small" style={{ margin: 0 }}>{t.shareCopyNote}</p>
        {error && <div className="notice warn small">{error}</div>}
        <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
          <button type="button" className="btn" onClick={onClose}>{t.cancel}</button>
          <button className="btn primary" disabled={busy || (mode === 'contact' && !to)}>{t.shareSave}</button>
        </div>
      </form>
    </Modal>
  );
}
