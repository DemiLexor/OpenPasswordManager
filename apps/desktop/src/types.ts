export type Category =
  | 'login' | 'secure_note' | 'credit_card' | 'identity' | 'passport' | 'driver_license'
  | 'ssh_key' | 'api_credential' | 'crypto_wallet' | 'email_account' | 'software_license'
  | 'membership' | 'wifi' | 'server' | 'database' | 'medical_record' | 'insurance'
  | 'investment_account' | 'reward_program' | 'social_security' | 'outdoor_license' | 'document' | 'bank_account';

export type FieldKind =
  | 'text' | 'password' | 'concealed' | 'url' | 'email' | 'phone' | 'date' | 'otp' | 'multiline_text';

export interface Field {
  id: string;
  label: string;
  kind: FieldKind;
  value: string;
}

export interface PasswordHistoryEntry {
  password: string;
  changed_at: number;
}

export interface ItemData {
  title: string;
  category: Category;
  username: string | null;
  password: string | null;
  urls: string[];
  otp: string | null;
  notes: string | null;
  fields: Field[];
  tags: string[];
  favorite: boolean;
  archived: boolean;
  password_changed_at: number | null;
  password_history: PasswordHistoryEntry[];
  /** Files stored encrypted in the vault (metadata only; keys never reach the UI). */
  attachments?: Attachment[];
  /** WebAuthn credential; the private key never reaches the UI. */
  passkey?: Passkey | null;
}

export interface Attachment {
  id: string;
  name: string;
  size: number;
  mime: string | null;
  createdAt: number;
}

export interface Passkey {
  rpId: string;
  credentialId: string;
  userHandle: string;
  userName: string | null;
  keyFormat: string;
  createdAt: number | null;
  counter: number | null;
}

export interface Item {
  id: string;
  vaultId: string;
  createdAt: number;
  updatedAt: number;
  revision: number;
  data: ItemData;
}

/** Redacted item used in lists: secrets are never sent in bulk. */
export interface ItemSummary {
  id: string;
  vaultId: string;
  createdAt: number;
  updatedAt: number;
  title: string;
  category: Category;
  username: string | null;
  urls: string[];
  tags: string[];
  favorite: boolean;
  archived: boolean;
  hasPassword: boolean;
  hasOtp: boolean;
}

export interface WatchtowerReport {
  score: number;
  weak: string[];
  reused: string[];
  insecure: string[];
  old: string[];
  twoFactor: string[];
  passkeys: string[];
}

export interface ScanReport {
  checkedAt: number;
  breached: { id: string; count: number }[];
  checked: number;
  failed: number;
  compromised: { id: string; title: string; domain: string; breachDate: string; pwnCount: number }[];
  sitesChecked: boolean;
  emails: { email: string; breaches: { name: string; title: string; breachDate: string; passwords: boolean }[]; items: string[] }[];
  emailsChecked: number;
  emailsFailed: number;
}

export type RecoveryStatus = 'none' | 'active' | 'damaged';

export interface AccountInfo {
  secretKeyHint: string | null;
  recovery: RecoveryStatus;
}

export type PassEncryptOp =
  | 'bcrypt' | 'argon2id' | 'sha256' | 'sha512' | 'sha1' | 'md5' | 'verify' | 'hmac_sha256'
  | 'base64_encode' | 'base64_decode' | 'hex_encode' | 'hex_decode'
  | 'aes_gcm_encrypt' | 'aes_gcm_decrypt' | 'aes_cbc_encrypt' | 'aes_cbc_decrypt';

export interface VaultData {
  name: string;
  icon: string | null;
  safe_for_travel: boolean;
  group?: GroupLink | null;
}

export type GroupKind = 'family' | 'work' | 'friends' | 'other';
export type GroupRole = 'owner' | 'member' | 'viewer';

export interface GroupLink {
  kind: GroupKind;
  folder: string;
  role: GroupRole;
  epoch: number;
}

export interface SharingMe { name: string; card: string; fingerprint: string }
export interface ContactView { name: string; fingerprint: string; safetyCode: string; added: number; card: string }
export interface GroupMember { name: string; fingerprint: string; role: GroupRole; ed25519: string }
export interface GroupView {
  vaultId: string; name: string; kind: GroupKind; folder: string; role: GroupRole;
  owner: GroupMember; members: GroupMember[]; folderOk: boolean;
}
export interface GroupPreview {
  name: string; kind: GroupKind; owner: GroupMember; members: GroupMember[];
  invited: boolean; alreadyJoined: boolean; safetyCode: string | null;
}
export interface SharePreview {
  needsCode: boolean; titles: string[]; from: string | null; fromContact: boolean;
  safetyCode: string | null; expires: number | null;
}
export interface ShareResult { code: string | null; path: string }

export interface Vault {
  id: string;
  createdAt: number;
  updatedAt: number;
  revision: number;
  data: VaultData;
}

export interface Settings {
  autoLockMinutes: number;
  clipboardClearSeconds: number;
  language: 'es' | 'en';
  appearance: 'system' | 'light' | 'dark';
  travelMode: boolean;
  screenProtection: boolean;
  lockOnMinimize: boolean;
  lockOnSystemLock: boolean;
  autoBackup: boolean;
  siteIcons: boolean;
  lanSync: boolean;
  backupMirror: string;
  breachAutoCheck: boolean;
  breachEmails: boolean;
  profileName: string;
  profileEmail: string;
  profileAvatar: string;
  browserIntegration: boolean;
  sshAgent: boolean;
  cliIntegration: boolean;
  devApprovalMinutes: number;
}

export interface BrowserPairing {
  id: string;
  name: string;
  createdAt: number;
  lastUsed: number;
}

export interface BrowserStatus {
  enabled: boolean;
  pairings: BrowserPairing[];
  extensionDir: string | null;
}

export interface ImportPreview {
  fileName: string;
  format: string;
  total: number;
  duplicates: number;
  skipped: number;
  warnings: string[];
  folders: string[];
  sample: string[];
}

export type OnePasswordStep = { status: 'needTotp' } | { status: 'preview'; preview: ImportPreview };

export interface ImportResult {
  imported: number;
  duplicatesSkipped: number;
  vaultsCreated: number;
  attachmentsAdded: number;
  sourceDeleted: boolean;
}

export interface BackupsInfo {
  dir: string;
  count: number;
  latest: number | null;
}

export interface Status {
  state: 'empty' | 'locked' | 'unlocked' | 'busy';
  remembersSecretKey: boolean;
  integrityWarning: boolean;
  settings: Settings;
}

export interface GeneratorOptions {
  length: number;
  lowercase: boolean;
  uppercase: boolean;
  digits: boolean;
  symbols: boolean;
  avoid_ambiguous: boolean;
}

export interface CmdError {
  code: string;
  message: string;
}

export type Filter =
  | { type: 'all' }
  | { type: 'favorites' }
  | { type: 'archived' }
  | { type: 'vault'; id: string }
  | { type: 'tag'; name: string }
  | { type: 'ids'; ids: string[]; label: string }
  | { type: 'watchtower' }
  | { type: 'passencrypt' }
  | { type: 'sharing' }
  | { type: 'settings' };

export function emptyItem(category: Category = 'login'): ItemData {
  return {
    title: '', category, username: null, password: null, urls: [], otp: null, notes: null,
    fields: [], tags: [], favorite: false, archived: false, password_changed_at: null, password_history: [],
  };
}

export interface LanStatus {
  running: boolean;
  deviceName: string;
  lastSync: number | null;
  peers: { name: string; lastSync: number | null; error: string | null }[];
  pairingCode: string | null;
  pairingExpiresIn: number | null;
}

export interface HelloStatus {
  available: boolean;
  enabled: boolean;
  passwordDue: boolean;
  maxDays: number;
}

export interface TravelStatus {
  active: boolean;
  since: number | null;
  hiddenVaults: number;
  toHide: string[];
  capsuleOnDevice: boolean;
}

export interface SshStatus {
  enabled: boolean;
  running: boolean;
  error: 'in_use' | 'failed' | null;
  keys: { id: string; title: string; publicKey: string; fingerprint: string }[];
  unreadable: string[];
}

export interface DevStatus {
  cliRunning: boolean;
  cliPath: string | null;
}
