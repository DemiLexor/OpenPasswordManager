import { invoke } from '@tauri-apps/api/core';
import type {
  BackupsInfo, CmdError, GeneratorOptions, ImportPreview, ImportResult, Item, LanStatus, OnePasswordStep, ItemData, ItemSummary, Settings, Status, Vault,
  VaultData, WatchtowerReport, ScanReport, AccountInfo, PassEncryptOp, BrowserStatus, HelloStatus, TravelStatus, SshStatus, DevStatus,
  SharingMe, ContactView, GroupView, GroupPreview, SharePreview, ShareResult, GroupKind, GroupRole,
} from './types';

export const api = {
  status: () => invoke<Status>('status'),
  createAccount: (masterPassword: string) => invoke<{ secretKey: string }>('create_account', { masterPassword }),
  unlock: (masterPassword: string, secretKey: string | null, remember: boolean) =>
    invoke<void>('unlock', { masterPassword, secretKey, remember }),
  unlockHello: () => invoke<void>('unlock_hello'),
  helloStatus: () => invoke<HelloStatus>('hello_status'),
  helloEnable: (masterPassword: string) => invoke<void>('hello_enable', { masterPassword }),
  helloDisable: () => invoke<void>('hello_disable'),
  travelStatus: () => invoke<TravelStatus>('travel_status'),
  travelEnable: (masterPassword: string, keepOnDevice: boolean, saveCopy: boolean) =>
    invoke<{ code: string; hiddenVaults: number; hiddenItems: number; savedCopy: string | null }>('travel_enable', { masterPassword, keepOnDevice, saveCopy }),
  travelDisable: (code: string | null, pickFile: boolean) => invoke<number>('travel_disable', { code, pickFile }),
  sshStatus: () => invoke<SshStatus>('ssh_status'),
  sshGenerateKey: (title: string) => invoke<string>('ssh_generate_key', { title }),
  devStatus: () => invoke<DevStatus>('dev_status'),
  devAccessRespond: (id: string, approve: boolean) => invoke<void>('dev_access_respond', { id, approve }),
  sharingMe: () => invoke<SharingMe>('sharing_me'),
  contactsList: () => invoke<ContactView[]>('contacts_list'),
  contactPreview: (card: string) => invoke<ContactView>('contact_preview', { card }),
  contactAdd: (card: string, name: string | null) => invoke<ContactView>('contact_add', { card, name }),
  contactRemove: (fingerprint: string) => invoke<void>('contact_remove', { fingerprint }),
  shareItems: (items: string[], to: string | null, expiresDays: number) => invoke<ShareResult | null>('share_items', { items, to, expiresDays }),
  sharePick: () => invoke<SharePreview | null>('share_pick'),
  shareOpenCode: (code: string) => invoke<SharePreview>('share_open_code', { code }),
  shareImport: (vaultId: string) => invoke<number>('share_import', { vaultId }),
  groupsList: () => invoke<GroupView[]>('groups_list'),
  groupCreate: (name: string, kind: GroupKind) => invoke<GroupView | null>('group_create', { name, kind }),
  groupSetMember: (vaultId: string, fingerprint: string, role: GroupRole) => invoke<void>('group_set_member', { vaultId, fingerprint, role }),
  groupRemoveMember: (vaultId: string, fingerprint: string) => invoke<void>('group_remove_member', { vaultId, fingerprint }),
  groupInspect: () => invoke<GroupPreview | null>('group_inspect'),
  groupJoin: (owner: string) => invoke<GroupView>('group_join', { owner }),
  groupLeave: (vaultId: string) => invoke<void>('group_leave', { vaultId }),
  groupSyncNow: () => invoke<number>('group_sync_now'),
  lock: () => invoke<void>('lock'),
  activity: () => invoke<void>('activity'),
  forgetSecretKey: () => invoke<void>('forget_secret_key'),
  revealSecretKey: (masterPassword: string) => invoke<string>('reveal_secret_key', { masterPassword }),
  changeMasterPassword: (current: string, next: string) => invoke<void>('change_master_password', { current, new: next }),
  acknowledgeIntegrity: () => invoke<void>('acknowledge_integrity'),

  listVaults: () => invoke<Vault[]>('list_vaults'),
  listAllVaults: () => invoke<Vault[]>('list_all_vaults'),
  createVault: (data: VaultData) => invoke<Vault>('create_vault', { data }),
  updateVault: (id: string, data: VaultData) => invoke<void>('update_vault', { id, data }),
  deleteVault: (id: string) => invoke<void>('delete_vault', { id }),

  listItems: () => invoke<ItemSummary[]>('list_items'),
  getItem: (id: string) => invoke<Item>('get_item', { id }),
  createItem: (vaultId: string, data: ItemData) => invoke<ItemSummary>('create_item', { vaultId, data }),
  updateItem: (id: string, data: ItemData) => invoke<ItemSummary>('update_item', { id, data }),
  setItemFlags: (id: string, flags: { favorite?: boolean; archived?: boolean }) =>
    invoke<ItemSummary>('set_item_flags', { id, favorite: flags.favorite ?? null, archived: flags.archived ?? null }),
  moveItem: (id: string, vaultId: string) => invoke<ItemSummary>('move_item', { id, vaultId }),
  watchtowerReport: () => invoke<WatchtowerReport>('watchtower_report'),
  watchtowerScan: (includeEmails: boolean) => invoke<ScanReport>('watchtower_scan', { includeEmails }),
  watchtowerCached: () => invoke<ScanReport | null>('watchtower_cached'),
  passencrypt: (op: PassEncryptOp, input: string, key: string | null, cost: number | null) =>
    invoke<string>('passencrypt', { op, input, key, cost }),
  accountInfo: () => invoke<AccountInfo>('account_info'),
  copySecretKey: (masterPassword: string) => invoke<void>('copy_secret_key', { masterPassword }),
  setupCode: (masterPassword: string) => invoke<string>('setup_code', { masterPassword }),
  recoveryCreate: (masterPassword: string) => invoke<string>('recovery_create', { masterPassword }),
  recoveryRemove: (masterPassword: string) => invoke<void>('recovery_remove', { masterPassword }),
  recoveryAvailable: () => invoke<boolean>('recovery_available'),
  recoverAccount: (code: string, newPassword: string) =>
    invoke<{ secretKey: string; recoveryCode: string }>('recover_account', { code, newPassword }),
  deleteItem: (id: string) => invoke<void>('delete_item', { id }),
  attachmentAdd: (itemId: string) => invoke<Item | null>('attachment_add', { itemId }),
  attachmentSave: (itemId: string, fileId: string) => invoke<boolean>('attachment_save', { itemId, fileId }),
  attachmentRemove: (itemId: string, fileId: string) => invoke<Item>('attachment_remove', { itemId, fileId }),

  generatePassword: (options: GeneratorOptions) => invoke<string>('generate_password', { options }),
  totpCode: (secret: string) => invoke<{ code: string; remaining: number; period: number }>('totp_code', { secret }),
  copySecret: (text: string) => invoke<void>('copy_secret', { text }),
  getSettings: () => invoke<Settings>('get_settings'),
  setSettings: (settings: Settings) => invoke<void>('set_settings', { settings }),

  importPick: () => invoke<ImportPreview | null>('import_pick'),
  importCommit: (targetVault: string, foldersAsVaults: boolean, skipDuplicates: boolean, deleteSource: boolean) =>
    invoke<ImportResult>('import_commit', { targetVault, foldersAsVaults, skipDuplicates, deleteSource }),
  importCancel: () => invoke<void>('import_cancel'),
  onePasswordSignIn: (email: string, signInAddress: string, secretKey: string, password: string) =>
    invoke<OnePasswordStep>('onepassword_sign_in', { email, signInAddress, secretKey, password }),
  onePasswordTotp: (code: string) => invoke<OnePasswordStep>('onepassword_totp', { code }),
  onePasswordCancel: () => invoke<void>('onepassword_cancel'),

  exportEncrypted: (masterPassword: string, mode: 'password' | 'account', exportPassword: string | null) =>
    invoke<boolean>('export_encrypted', { masterPassword, mode, exportPassword }),
  importExportPassword: (password: string) => invoke<ImportPreview>('import_export_password', { password }),
  pickBackupMirror: () => invoke<string | null>('pick_backup_mirror'),
  lanStatus: () => invoke<LanStatus>('lan_status'),
  lanSyncNow: () => invoke<void>('lan_sync_now'),
  pairingStart: () => invoke<string>('pairing_start'),
  pairingCancel: () => invoke<void>('pairing_cancel'),
  pairingJoin: (code: string) => invoke<string>('pairing_join', { code }),
  pairingFinish: (masterPassword: string, secretKey: string) => invoke<void>('pairing_finish', { masterPassword, secretKey }),
  rotateKeys: (masterPassword: string, newPassword: string | null, secretKey: string | null) => invoke<string>('rotate_keys', { masterPassword, newPassword, secretKey }),
  rejoinStart: (code: string) => invoke<string>('rejoin_start', { code }),
  rejoinFinish: (masterPassword: string, secretKey: string) => invoke<number>('rejoin_finish', { masterPassword, secretKey }),
  exportCsv: (masterPassword: string) => invoke<boolean>('export_csv', { masterPassword }),
  backupNow: () => invoke<boolean>('backup_now'),
  restoreBackup: () => invoke<boolean>('restore_backup'),
  backupsInfo: () => invoke<BackupsInfo>('backups_info'),
  browserStatus: () => invoke<BrowserStatus>('browser_status'),
  browserPairRespond: (requestId: string, approve: boolean) => invoke<void>('browser_pair_respond', { requestId, approve }),
  browserRevoke: (id: string) => invoke<void>('browser_revoke', { id }),
  browserOpenExtensionDir: () => invoke<void>('browser_open_extension_dir'),
};

export function errorMessage(e: unknown): string {
  if (e && typeof e === 'object' && 'message' in e) return String((e as CmdError).message);
  return String(e);
}

export function errorCode(e: unknown): string {
  if (e && typeof e === 'object' && 'code' in e) return (e as CmdError).code;
  return 'internal';
}

/** Same estimate as the Rust core, computed locally to avoid an IPC call per keystroke. */
export function entropyBits(pw: string): number {
  if (!pw) return 0;
  let pool = 0;
  if (/[a-z]/.test(pw)) pool += 26;
  if (/[A-Z]/.test(pw)) pool += 26;
  if (/[0-9]/.test(pw)) pool += 10;
  if (/[^a-zA-Z0-9]/.test(pw)) pool += 33;
  return [...pw].length * Math.log2(pool);
}
