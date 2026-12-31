import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { Copy, KeyRound, Plus, ShieldCheck, Terminal } from 'lucide-react';
import { api } from '../api';
import { useI18n } from '../i18n';
import type { DevStatus, Settings, SshStatus } from '../types';
import { Modal, showToast } from './common';

/** Settings › Developer: SSH agent and the `opw` command-line tool. */
export function DeveloperSection({ settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void }) {
  const { t } = useI18n();
  const [ssh, setSsh] = useState<SshStatus | null>(null);
  const [dev, setDev] = useState<DevStatus | null>(null);
  const [newKey, setNewKey] = useState<string | null>(null);
  const refresh = () => {
    api.sshStatus().then(setSsh).catch(() => {});
    api.devStatus().then(setDev).catch(() => {});
  };
  useEffect(() => { refresh(); const id = setTimeout(refresh, 800); return () => clearTimeout(id); }, [settings.sshAgent, settings.cliIntegration]);

  const copy = (text: string) => api.copySecret(text).then(() => showToast(t.copied)).catch(() => {});

  return (
    <div className="settings-section">
      <h4>{t.devTitle}</h4>
      <div className="settings-group">
        <label className="setting-row" style={{ margin: 0, color: 'var(--text)', fontSize: 13.5, fontWeight: 400 }}>
          <span className="grow"><KeyRound size={14} style={{ verticalAlign: -2, marginRight: 6 }} />{t.sshAgent}
            <div className="muted small">{t.sshAgentNote}</div>
          </span>
          <input type="checkbox" className="switch" checked={settings.sshAgent} onChange={(e) => update({ sshAgent: e.target.checked })} />
        </label>
        {settings.sshAgent && ssh?.error === 'in_use' && <div className="setting-note notice warn">{t.sshAgentInUse}</div>}
        {settings.sshAgent && ssh?.error === 'failed' && <div className="setting-note notice warn">{t.sshAgentFailed}</div>}
        {settings.sshAgent && ssh?.running && <div className="setting-note">{t.sshAgentRunning}</div>}
        {ssh?.keys.map((k) => (
          <div className="setting-row" key={k.id}>
            <span className="grow" style={{ minWidth: 0 }}>
              {k.title}
              <div className="muted small mono" style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{k.fingerprint}</div>
            </span>
            <button className="btn" title={t.sshCopyPublic} onClick={() => copy(k.publicKey)}><Copy size={14} /> {t.sshPublicKey}</button>
          </div>
        ))}
        {!!ssh?.unreadable.length && <div className="setting-note">{t.sshUnreadable.replace('{v}', ssh.unreadable.join(', '))}</div>}
        <div className="setting-row">
          <span className="grow muted small">{ssh?.keys.length ? '' : t.sshNoKeys}</span>
          <button className="btn" onClick={() => setNewKey('')}><Plus size={14} /> {t.sshGenerate}</button>
        </div>

        <label className="setting-row" style={{ margin: 0, color: 'var(--text)', fontSize: 13.5, fontWeight: 400 }}>
          <span className="grow"><Terminal size={14} style={{ verticalAlign: -2, marginRight: 6 }} />{t.cliTitle}
            <div className="muted small">{t.cliNote}</div>
          </span>
          <input type="checkbox" className="switch" checked={settings.cliIntegration} onChange={(e) => update({ cliIntegration: e.target.checked })} />
        </label>
        {settings.cliIntegration && (
          <div className="setting-note">
            {dev?.cliPath ? <>{t.cliPath}: <span className="mono" style={{ wordBreak: 'break-all' }}>{dev.cliPath}</span>{' '}
              <button className="btn plain small" onClick={() => copy(dev.cliPath!)}><Copy size={12} /></button></> : t.cliMissing}
            <pre className="mono small cli-examples">{`opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start      # .env: DB_PASSWORD=opw://Work/DB/password
opw inject -i config.tpl -o config.yml    # {{ opw://Work/API/token }}
opw item list --vault Personal`}</pre>
          </div>
        )}
        <div className="setting-row">
          <span>{t.devApproval}</span>
          <select value={settings.devApprovalMinutes} onChange={(e) => update({ devApprovalMinutes: Number(e.target.value) })}>
            <option value={0}>{t.devApprovalAlways}</option>
            {[1, 5, 10, 30, 60, 240].map((m) => <option key={m} value={m}>{m} {t.minutes}</option>)}
          </select>
        </div>
      </div>
      {newKey !== null && (
        <Modal small onClose={() => setNewKey(null)}>
          <form className="stack" onSubmit={async (e) => {
            e.preventDefault();
            try {
              const pub = await api.sshGenerateKey(newKey);
              await api.copySecret(pub);
              showToast(t.sshGenerated);
              setNewKey(null);
              refresh();
            } catch { showToast(t.error); }
          }}>
            <h3 style={{ margin: 0 }}>{t.sshGenerate}</h3>
            <p className="muted small" style={{ margin: 0 }}>{t.sshGenerateText}</p>
            <input autoFocus placeholder={t.sshKeyName} value={newKey} onChange={(e) => setNewKey(e.target.value)} />
            <div className="modal-actions">
              <button type="button" className="btn" onClick={() => setNewKey(null)}>{t.cancel}</button>
              <button className="btn primary" disabled={!newKey.trim()}>{t.sshGenerate}</button>
            </div>
          </form>
        </Modal>
      )}
    </div>
  );
}

interface DevRequest { id: string; kind: 'ssh' | 'cli'; exe: string; pid: number; parent: string; target: string; minutes: number }

/** Global: a terminal (ssh, git, opw) asks to use the vault. */
export function DevAccessPrompt() {
  const { t } = useI18n();
  const [req, setReq] = useState<DevRequest | null>(null);
  useEffect(() => {
    const a = listen<DevRequest>('dev-access-request', (e) => setReq(e.payload));
    const b = listen<{ id: string }>('dev-access-closed', (e) => setReq((r) => (r?.id === e.payload.id ? null : r)));
    return () => { a.then((f) => f()); b.then((f) => f()); };
  }, []);
  if (!req) return null;
  const answer = (approve: boolean) => { api.devAccessRespond(req.id, approve).catch(() => {}); setReq(null); };
  const who = `${req.exe || '?'}${req.parent ? ` (${req.parent})` : ''}`;
  return (
    <Modal small onClose={() => answer(false)}>
      <div className="stack">
        <h3 className="row" style={{ gap: 8 }}><ShieldCheck size={20} /> {req.kind === 'ssh' ? t.devSshTitle : t.devCliTitle}</h3>
        <p className="small" style={{ lineHeight: 1.5 }}>
          {(req.kind === 'ssh' ? t.devSshText : t.devCliText).replace('{who}', who).replace('{target}', req.target)}
        </p>
        <p className="muted small">{req.minutes > 0 ? t.devRemember.replace('{m}', String(req.minutes)) : t.devEveryTime}</p>
        <div className="modal-actions">
          <button className="btn" onClick={() => answer(false)}>{t.browserDeny}</button>
          <button className="btn primary" onClick={() => answer(true)}>{t.browserAllow}</button>
        </div>
      </div>
    </Modal>
  );
}
