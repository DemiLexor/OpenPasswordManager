import { listen } from '@tauri-apps/api/event';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Archive, ArrowDownAZ, ChevronDown, ClockArrowDown, Hash, KeyRound, LayoutGrid, Lock, Plus, Search,
  Settings as SettingsIcon, ShieldCheck, Star, TriangleAlert, Users,
} from 'lucide-react';
import { api } from '../api';
import { colorFor, ItemIcon, VaultAvatar } from '../categories';
import { categoryLabels, useI18n } from '../i18n';
import type { Category, Filter, Item, ItemData, ItemSummary, Settings, Vault } from '../types';
import { Modal, showToast } from '../components/common';
import { ItemDetail } from '../components/ItemDetail';
import { ItemForm } from '../components/ItemForm';
import { SettingsPage } from '../components/SettingsPage';
import { Watchtower } from '../components/Watchtower';
import { PassEncrypt } from '../components/PassEncrypt';
import { GroupKindIcon, SharingPage } from '../components/SharingPage';
import { alertsFor, initScan, resetScan, useScan } from '../scan';
import { TrafficLights } from '../components/WindowControls';
import appIcon from '../assets/icon.png';

interface Props {
  settings: Settings;
  integrityWarning: boolean;
  onSettings: (s: Settings) => void;
  onIntegrityAck: () => void;
  onLock: () => void;
}

type Sort = 'name' | 'recent';

function isTyping() {
  const el = document.activeElement;
  return el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement || el instanceof HTMLSelectElement;
}

export function VaultScreen({ settings, integrityWarning, onSettings, onIntegrityAck, onLock }: Props) {
  const { t, lang } = useI18n();
  // Visible vaults (travel mode is enforced by the backend).
  const [vaults, setVaults] = useState<Vault[]>([]);
  // Redacted summaries: no secrets are kept in bulk on the UI side.
  const [items, setItems] = useState<ItemSummary[]>([]);
  const [filter, setFilter] = useState<Filter>({ type: 'all' });
  const [category, setCategory] = useState<Category | 'all'>('all');
  const [sort, setSort] = useState<Sort>('name');
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [selected, setSelected] = useState<Item | null>(null);
  const [query, setQuery] = useState('');
  const [editing, setEditing] = useState<Item | 'new' | null>(null);
  const [newVault, setNewVault] = useState<string | null>(null);
  const [collapsed, setCollapsed] = useState<{ vaults: boolean; tags: boolean }>({ vaults: false, tags: false });
  const searchRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);

  const reload = useCallback(async () => {
    try {
      const [v, i] = await Promise.all([api.listVaults(), api.listItems()]);
      setVaults(v);
      setItems(i);
    } catch {
      onLock();
    }
  }, [onLock]);
  useEffect(() => { reload(); }, [reload, settings.travelMode]);
  const scan = useScan();
  useEffect(() => { initScan(settings); return () => resetScan(); }, []); // eslint-disable-line react-hooks/exhaustive-deps
  // Another device changed something (LAN sync): refresh the lists.
  useEffect(() => {
    const un = listen('vault-synced', () => { reload(); });
    return () => { un.then((f) => f()); };
  }, [reload]);

  const selectedSummary = items.find((i) => i.id === selectedId) ?? null;
  // Fetch the full (decrypted) item only for the one being viewed.
  useEffect(() => {
    if (!selectedSummary) { setSelected(null); return; }
    let alive = true;
    api.getItem(selectedSummary.id).then((it) => alive && setSelected(it)).catch(() => alive && setSelected(null));
    return () => { alive = false; };
  }, [selectedSummary?.id, selectedSummary?.updatedAt]); // eslint-disable-line react-hooks/exhaustive-deps

  const tags = useMemo(() => [...new Set(items.flatMap((i) => i.tags))].sort((a, b) => a.localeCompare(b)), [items]);

  // Items in the current sidebar scope (before category / search).
  const scoped = useMemo(() => {
    switch (filter.type) {
      case 'favorites': return items.filter((i) => i.favorite && !i.archived);
      case 'archived': return items.filter((i) => i.archived);
      case 'vault': return items.filter((i) => i.vaultId === filter.id && !i.archived);
      case 'tag': return items.filter((i) => i.tags.includes(filter.name) && !i.archived);
      case 'ids': return items.filter((i) => filter.ids.includes(i.id));
      default: return items.filter((i) => !i.archived);
    }
  }, [items, filter]);

  const categoriesInScope = useMemo(() => {
    const counts = new Map<Category, number>();
    scoped.forEach((i) => counts.set(i.category, (counts.get(i.category) ?? 0) + 1));
    return [...counts.entries()].sort((a, b) => categoryLabels[lang][a[0]].localeCompare(categoryLabels[lang][b[0]]));
  }, [scoped, lang]);

  const visible = useMemo(() => {
    let list = category === 'all' ? scoped : scoped.filter((i) => i.category === category);
    const q = query.trim().toLowerCase();
    if (q) list = list.filter((i) => [i.title, i.username ?? '', ...i.urls, ...i.tags].some((s) => s.toLowerCase().includes(q)));
    return [...list].sort((a, b) => (sort === 'name' ? a.title.localeCompare(b.title, lang) : b.updatedAt - a.updatedAt));
  }, [scoped, category, query, sort, lang]);

  // Group headers (A, B, C…) when sorted by name.
  const groups = useMemo(() => {
    if (sort !== 'name' || query.trim()) return [{ key: '', items: visible }];
    const out: { key: string; items: ItemSummary[] }[] = [];
    for (const it of visible) {
      const ch = [...it.title.trim()][0]?.toLocaleUpperCase(lang) ?? '#';
      const key = /\p{L}/u.test(ch) ? ch.normalize('NFD')[0] : '#';
      if (out.at(-1)?.key !== key) out.push({ key, items: [] });
      out.at(-1)!.items.push(it);
    }
    return out;
  }, [visible, sort, query, lang]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (document.querySelector('.overlay')) return;
      if ((e.ctrlKey || e.metaKey) && !e.altKey) {
        const k = e.key.toLowerCase();
        if (k === 'l') { e.preventDefault(); onLock(); }
        else if (k === 'f') {
          e.preventDefault();
          setFilter((f) => (f.type === 'watchtower' || f.type === 'settings' || f.type === 'passencrypt' ? { type: 'all' } : f));
          setTimeout(() => searchRef.current?.focus(), 0);
        } else if (k === 'n') { e.preventDefault(); if (vaults.some((v) => v.data.group?.role !== 'viewer')) setEditing('new'); }
        return;
      }
      // ↑ / ↓ move through the list (also from the search field).
      if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && (!isTyping() || document.activeElement === searchRef.current)) {
        if (!visible.length) return;
        e.preventDefault();
        const idx = visible.findIndex((i) => i.id === selectedId);
        const next = e.key === 'ArrowDown' ? Math.min(visible.length - 1, idx + 1) : Math.max(0, idx - 1);
        setSelectedId(visible[next].id);
        listRef.current?.querySelector(`[data-id="${visible[next].id}"]`)?.scrollIntoView({ block: 'nearest' });
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onLock, visible, selectedId, vaults]);

  const writableVaults = vaults.filter((v) => v.data.group?.role !== 'viewer');
  const defaultVault = filter.type === 'vault' && writableVaults.some((v) => v.id === filter.id) ? filter.id : writableVaults[0]?.id ?? '';
  const replaceItem = (it: ItemSummary) => setItems((all) => [it, ...all.filter((x) => x.id !== it.id)]);

  const save = async (vaultId: string, data: ItemData) => {
    const it = editing && editing !== 'new' ? await api.updateItem(editing.id, data) : await api.createItem(vaultId, data);
    replaceItem(it);
    setSelectedId(it.id);
    setEditing(null);
    showToast(t.saved);
  };

  const nav = (f: Filter) => { setFilter(f); setQuery(''); setCategory('all'); };
  const isActive = (f: Filter) => JSON.stringify(f) === JSON.stringify(filter);
  const NavItem = ({ f, icon, label, count }: { f: Filter; icon: React.ReactNode; label: string; count?: number }) => (
    <button className={`nav-item${isActive(f) ? ' active' : ''}`} onClick={() => nav(f)}>
      {icon}<span className="grow ellipsis">{label}</span>
      {count !== undefined && count > 0 && <span className="count">{count}</span>}
    </button>
  );
  const Section = ({ id, label, onAdd }: { id: 'vaults' | 'tags'; label: string; onAdd?: () => void }) => (
    <div className={`sidebar-section${collapsed[id] ? ' collapsed' : ''}`}>
      <button className="row" style={{ gap: 4 }} onClick={() => setCollapsed((c) => ({ ...c, [id]: !c[id] }))}>
        <ChevronDown size={12} className="chev" strokeWidth={2.6} /> {label}
      </button>
      {onAdd && <button className="icon-btn add" title={t.newVault} onClick={onAdd}><Plus size={14} /></button>}
    </div>
  );

  const showList = filter.type !== 'watchtower' && filter.type !== 'settings' && filter.type !== 'passencrypt' && filter.type !== 'sharing';
  const scopeTitle =
    filter.type === 'watchtower' ? t.watchtower :
    filter.type === 'passencrypt' ? 'PassEncrypt' :
    filter.type === 'sharing' ? t.sharing :
    filter.type === 'settings' ? t.settings : '';

  return (
    <div className="app column">
      {integrityWarning && (
        <div className="banner danger">
          <TriangleAlert size={18} />
          <div className="grow"><b>{t.integrityTitle}.</b> {t.integrityText}</div>
          <button className="btn" onClick={onIntegrityAck}>{t.integrityAck}</button>
        </div>
      )}
      <div className="app" style={{ flex: 1, minHeight: 0 }}>
        <aside className="sidebar">
          <div className="sidebar-top" data-tauri-drag-region><TrafficLights /></div>
          <div className="brand" data-tauri-drag-region>
            <img className="brand-icon" src={appIcon} alt="" /> OpenPassword
          </div>
          <nav className="sidebar-nav">
            <NavItem f={{ type: 'all' }} icon={<LayoutGrid size={17} />} label={t.allItems} count={items.filter((i) => !i.archived).length} />
            <NavItem f={{ type: 'favorites' }} icon={<Star size={17} />} label={t.favorites} count={items.filter((i) => i.favorite && !i.archived).length} />
            <NavItem f={{ type: 'watchtower' }} icon={<ShieldCheck size={17} />} label={t.watchtower}
              count={scan.report ? new Set([...scan.report.breached.map((b) => b.id), ...scan.report.compromised.map((c) => c.id)]).size : undefined} />
            <NavItem f={{ type: 'passencrypt' }} icon={<Hash size={17} />} label="PassEncrypt" />
            <NavItem f={{ type: 'sharing' }} icon={<Users size={17} />} label={t.sharing} />

            <Section id="vaults" label={t.vaults} onAdd={() => setNewVault('')} />
            {!collapsed.vaults && vaults.map((v) => (
              <NavItem key={v.id} f={{ type: 'vault', id: v.id }} icon={v.data.group ? <span className="vault-avatar group"><GroupKindIcon kind={v.data.group.kind} size={12} /></span> : <VaultAvatar name={v.data.name} />} label={v.data.name}
                count={items.filter((i) => i.vaultId === v.id && !i.archived).length} />
            ))}

            {tags.length > 0 && <Section id="tags" label={t.tags} />}
            {!collapsed.tags && tags.map((tg) => (
              <NavItem key={tg} f={{ type: 'tag', name: tg }} icon={<span className="nav-dot" style={{ background: colorFor(tg) }} />} label={tg} />
            ))}
          </nav>
          <div className="sidebar-footer">
            <NavItem f={{ type: 'archived' }} icon={<Archive size={17} />} label={t.archived} />
            <NavItem f={{ type: 'settings' }} icon={<SettingsIcon size={17} />} label={t.settings} />
          </div>
        </aside>

        <main className="main">
          <div className="toolbar" data-tauri-drag-region>
            {showList ? (
              <div className="search">
                <Search size={15} />
                <input ref={searchRef} placeholder={t.search} value={query} onChange={(e) => setQuery(e.target.value)}
                  onKeyDown={(e) => e.key === 'Escape' && setQuery('')} autoComplete="off" spellCheck={false} />
                {!query && <kbd>Ctrl F</kbd>}
              </div>
            ) : (
              <h1>{scopeTitle}</h1>
            )}
            <div className="drag-fill" data-tauri-drag-region />
            <button className="icon-btn lg" title={`${t.lock} (Ctrl+L)`} onClick={onLock}><Lock size={17} /></button>
            <button className="btn primary" onClick={() => setEditing('new')} disabled={!writableVaults.length} title="Ctrl+N">
              <Plus size={16} strokeWidth={2.4} /> {t.newItem}
            </button>
          </div>

          <div className="content">
            {filter.type === 'watchtower' && (
              <Watchtower items={items} settings={settings} onSettings={onSettings}
                onShow={(ids, label) => { nav({ type: 'ids', ids, label }); setSelectedId(ids[0] ?? null); }} />
            )}
            {filter.type === 'passencrypt' && <PassEncrypt />}
            {filter.type === 'sharing' && <SharingPage vaults={vaults} onVaultsChanged={reload} />}
            {filter.type === 'settings' && <SettingsPage settings={settings} onSettings={onSettings} onVaultsChanged={reload} />}

            {showList && (
              <>
                <section className="list-pane">
                  <div className="list-header">
                    <select className="cat-select" value={category} onChange={(e) => setCategory(e.target.value as Category | 'all')}>
                      <option value="all">{t.allCategories}</option>
                      {categoriesInScope.map(([c, n]) => <option key={c} value={c}>{categoryLabels[lang][c]} ({n})</option>)}
                    </select>
                    <span className="spacer" />
                    <button className="icon-btn" title={sort === 'name' ? t.sortByRecent : t.sortByName}
                      onClick={() => setSort(sort === 'name' ? 'recent' : 'name')}>
                      {sort === 'name' ? <ArrowDownAZ size={17} /> : <ClockArrowDown size={17} />}
                    </button>
                  </div>
                  {filter.type === 'ids' && <div className="list-caption">{filter.label}</div>}
                  <div className="list" ref={listRef}>
                    {visible.length === 0 && (
                      <div className="empty">{query.trim() ? `${t.noResults} “${query.trim()}”` : t.noItems}</div>
                    )}
                    {groups.map((g) => (
                      <div key={g.key || 'all'}>
                        {g.key && <div className="list-group">{g.key}</div>}
                        {g.items.map((i) => (
                          <div key={i.id} data-id={i.id} className={`list-item${i.id === selectedId ? ' active' : ''}`}
                            onClick={() => setSelectedId(i.id)} onDoubleClick={() => selected?.id === i.id && setEditing(selected)}>
                            <ItemIcon category={i.category} title={i.title} url={i.urls[0]} />
                            <div className="grow">
                              <div className="title">{i.title}</div>
                              <div className="subtitle">{i.username || i.urls[0] || categoryLabels[lang][i.category]}</div>
                            </div>
                            {i.favorite && <Star size={13} className="star" fill="currentColor" />}
                          </div>
                        ))}
                      </div>
                    ))}
                  </div>
                </section>
                <section className="detail-pane">
                  {selected ? (
                    <ItemDetail
                      key={selected.id}
                      item={selected}
                      vaults={vaults}
                      onEdit={() => setEditing(selected)}
                      onChanged={setSelected}
                      alerts={alertsFor(scan.report, selected)}
                      onToggle={async (k) => replaceItem(await api.setItemFlags(selected.id, { [k]: !selected.data[k] }))}
                      onMove={async (vid) => replaceItem(await api.moveItem(selected.id, vid))}
                      onDelete={async () => {
                        await api.deleteItem(selected.id);
                        setItems((all) => all.filter((x) => x.id !== selected.id));
                        setSelectedId(null);
                      }}
                    />
                  ) : items.length === 0 ? (
                    <div className="empty-state">
                      <div className="ghost"><KeyRound size={38} /></div>
                      <h3>{t.emptyVaultTitle}</h3>
                      <p>{t.emptyVaultText}</p>
                      <div className="row" style={{ marginTop: 8 }}>
                        <button className="btn" onClick={() => nav({ type: 'settings' })}>{t.importTitle}</button>
                        <button className="btn primary" onClick={() => setEditing('new')}><Plus size={15} /> {t.newItem}</button>
                      </div>
                    </div>
                  ) : (
                    <div className="empty-state">
                      <div className="ghost"><LayoutGrid size={34} /></div>
                      <p>{t.selectItem}</p>
                      <p className="small" style={{ color: 'var(--text-3)' }}>{visible.length} {t.itemsCount}</p>
                    </div>
                  )}
                </section>
              </>
            )}
          </div>
        </main>
      </div>

      {editing && (
        <ItemForm item={editing === 'new' ? null : editing} vaults={writableVaults} defaultVaultId={defaultVault}
          onSave={save} onClose={() => setEditing(null)} />
      )}

      {newVault !== null && (
        <Modal small onClose={() => setNewVault(null)}>
          <form onSubmit={async (e) => {
            e.preventDefault();
            if (!newVault.trim()) return;
            const v = await api.createVault({ name: newVault.trim(), icon: null, safe_for_travel: false });
            setNewVault(null);
            await reload();
            nav({ type: 'vault', id: v.id });
          }}>
            <h3>{t.newVault}</h3>
            <label>{t.vaultName}</label>
            <input autoFocus value={newVault} onChange={(e) => setNewVault(e.target.value)} autoComplete="off" />
            <div className="modal-actions">
              <button type="button" className="btn" onClick={() => setNewVault(null)}>{t.cancel}</button>
              <button className="btn primary" disabled={!newVault.trim()}>{t.save}</button>
            </div>
          </form>
        </Modal>
      )}
    </div>
  );
}
