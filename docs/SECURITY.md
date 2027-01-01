# OpenPassword — Security design

OpenPassword is **local-first and zero-knowledge**. Secrets are encrypted on the
user's device before touching disk or network. A future self-hosted sync server
will only ever store opaque ciphertext.

## Reporting a vulnerability

Please do **not** open a public issue. Use GitHub's private vulnerability reporting
("Security" tab → "Report a vulnerability") on the repository. We aim to respond
within 72 hours and to publish a fix and advisory once users can update.

## Threat model

| Attacker | Example | Protected? |
|---|---|---|
| Steals or copies the vault file | stolen laptop disk, cloud-synced folder, backup leak | **Yes** — needs master password **and** 128-bit Secret Key |
| Edits the vault file | tampering, row deletion, rollback of an entry | **Detected** — per-row AEAD + integrity manifest, red warning on unlock |
| Supplies a crafted file | malicious "backup" to restore, malicious CSV/JSON to import | **Yes** — schema allow-list, SQLite defensive mode, size limits, strict parsing |
| Script injection in the UI | malicious item title/URL | **Mitigated** — React escaping, strict CSP, navigation & new windows blocked, no plugins exposed |
| Other user / domain admin | roaming profiles copying AppData and credentials | **Yes** — vault in Local AppData, Secret Key stored with *Local* persistence |
| Shoulder surfing / screen capture | screen sharing, screenshot tools | **Optional** — "hide from screenshots" setting; secrets masked by default |
| Walk-up access to an unlocked PC | user left the desk | **Mitigated** — auto-lock (inactivity, Win+L, sleep, minimise) |
| Forced unlock at a border or checkpoint | "unlock your laptop" | **Mitigated** — Travel Mode removes the chosen vaults from the device (not just hides them) |
| Someone at the PC tries Windows Hello | relative, colleague | **Yes** — needs the user's face/fingerprint/PIN on the TPM; master password required again every 14 days |
| Another local program talks to the SSH agent or `opw` | malicious script in a terminal | **Mitigated** — each terminal is approved in the app, pipes are owner-only and refuse remote clients |
| A group's shared folder is read or modified | cloud provider, other folder users | **Yes** — contents encrypted with the group key, every file signed; non-members learn only sizes and timestamps |
| Malware running as the user **while unlocked** | keylogger, memory scraper | **No** — no password manager can fully defend against this (see limitations) |

## Secrets held by the user

| Secret | Where it lives | Purpose |
|---|---|---|
| Master password | User's memory only | Memorable factor |
| Secret Key (128-bit, `OP1-XXXXX-…`) | OS keychain (Local persistence) + printed Emergency Kit | High-entropy factor; makes offline brute force infeasible even with weak master passwords |

Neither is ever sent to any server.

## Cryptography

```
pw_key  = Argon2id(NFKC(master_password), salt, m=256 MiB, t=3, p=4)
sk_key  = HKDF-SHA256(salt, SecretKey, "openpassword/v1/secret-key")
KEK     = HKDF-SHA256(salt, pw_key || sk_key, "openpassword/v1/kek")

KEK         ──wraps──► Account Key (random 256-bit)
Account Key ──wraps──► Vault Key (random 256-bit, one per vault)
Vault Key   ──encrypts► vault metadata and every item
File Key    ──encrypts► one attached file (random 256-bit, stored inside its item)
Account Key ──HKDF──► manifest key (HMAC-SHA256 over all rows)
Account Key ──encrypts► app security settings
```

* AEAD: **XChaCha20-Poly1305**, random 192-bit nonce per encryption, envelope
  version byte authenticated.
* Every ciphertext is bound by **associated data** to its context
  (`op/v1/item|<vault>|<item>` …): rows cannot be swapped or moved undetected.
* **Integrity manifest**: an HMAC over every row (ids, revisions, deletion flags and
  ciphertext) updated atomically with each write. Detects rows deleted, rolled back
  to an older valid version or injected by editing the file.
* KDF parameters are validated against a **minimum** (no downgrade) and a
  **maximum** (no memory-exhaustion DoS from a crafted header).
* Master password minimum: 10 characters (enforced in the core, not just the UI).
* Unlock attempts are throttled with exponential back-off after 3 failures.
* All randomness from the OS CSPRNG (`getrandom`); password generation uses
  unbiased rejection sampling.

### Attached files and passkeys

* Each attached file gets its **own random 256-bit key**, kept in the item's metadata
  (which is itself encrypted with the Vault Key). The file contents are a separate row in
  the `files` table, encrypted with XChaCha20-Poly1305 and bound by AAD to
  `op/v1/file|<account>|<file>`; the plaintext is padded to 4 KiB blocks so the stored
  size only reveals the size class. Limits: 25 MB per file, 50 files per item.
* Moving an item between vaults or rotating keys does not touch the file rows: the
  per-file key travels with the item and is re-encrypted with it.
* File rows are covered by the integrity manifest (format 3): deleting or replacing an
  attachment outside the app is detected on unlock.
* Deleting an item or vault leaves tombstones for its files (contents erased, deletion
  propagated by sync).
* **Passkeys** (WebAuthn credentials created through the browser extension or imported from
  1Password or Bitwarden) are stored in the item, private key included, under the Vault Key.
  See "Passkeys in the browser" below for how they are used.
* File keys and passkey private keys **never reach the UI**: the item sent to the
  window is a redacted copy, and edits from the UI keep the stored values. Files are
  decrypted only when the user saves a copy (written atomically to the chosen path).

### Watchtower

* Weak passwords: character-class entropy **and zxcvbn** (common passwords, dictionary
  words, keyboard patterns, dates, l33t, and words taken from the item's own title,
  username and website). Runs in Rust; the UI only receives item ids.
* Breach results (item ids, counts, breached-site names, exposed addresses) are cached
  **encrypted** with an Account-Key-bound AAD (`cache:` rows, not synced, dropped on key
  rotation). An alert disappears once the item's password is changed.

### PassEncrypt (developer tools)

Hashing (bcrypt, Argon2id PHC, SHA-2, SHA-1/MD5 for legacy), bcrypt/Argon2 verification,
HMAC, Base64/hex and AES run in Rust on the device; nothing typed there is stored or
sent. AES-256-GCM uses an Argon2id-derived key and an authenticated `OPENC1:` format.
AES-256-CBC "Salted__" (OpenSSL / CryptoJS, MD5 key derivation) exists only to read and
write data from the old web version and is labelled as weak.

### Local profile and setup code

The profile name, e-mail and photo are stored inside the encrypted settings (photo
limited to a 300 KB image data URL). The setup QR code (account id + Secret Key, for a
future mobile app) and copying the Secret Key both require re-entering the master
password; copies go through the auto-clearing, history-excluded clipboard.

## On disk

| File | Content |
|---|---|
| `%LOCALAPPDATA%\com.cloudbird.openpassword\vault.opvault` | SQLite. In clear only: random ids, timestamps, revision counters, deletion flags, KDF params, salt. **Everything else is encrypted** (titles, usernames, URLs, tags, notes, TOTP secrets, vault names, security settings). |
| `…\backups\auto-*.opvault` | Encrypted daily snapshots (last 10). Purged and recreated when the master password changes, so a leaked old password cannot open them. |
| `…\settings.json` | UI language only. |
| Windows Credential Manager `OpenPassword / secret-key:<id>` | Secret Key, Local persistence (does not roam). |

SQLite runs with `secure_delete`, in-memory temp store, **defensive mode**,
untrusted schema, triggers and views disabled, and an allow-list check of all
schema objects on open.

## Desktop app (Tauri 2)

* **Least privilege**: the webview capability set is `core:default` only — no
  filesystem, shell, HTTP, opener or dialog access. File pickers are opened from Rust.
* **Strict CSP**: `default-src 'self'`, no remote scripts, `connect-src` limited to
  IPC, `object-src 'none'`, `frame-ancestors 'none'`; prototypes frozen.
* **Navigation lock**: the webview may only load the bundled UI; new windows denied.
* **Incognito webview** plus native WebView2 settings: general autofill and password
  autosave disabled, no status bar; in release builds DevTools, the browser context
  menu and browser shortcuts (reload, print, inspect) are disabled.
* **Redacted listings**: lists and search receive no passwords, OTP secrets, notes,
  concealed fields or history. Full secrets are fetched one item at a time when
  opened; Watchtower analysis runs in Rust and returns only ids.
* **Travel Mode removes data from the device** (see below); the backend refuses key
  rotation while it is on.
* **Clipboard**: secrets are excluded from Win+V history and cloud clipboard,
  cleared after a configurable delay and on exit — only if still ours.
* **Auto-lock** in Rust: inactivity, Windows session lock, system suspend/resume,
  optional on minimise. On lock, keys are zeroized, pending imports discarded and
  the UI tree holding decrypted data is unmounted.
* **Re-authentication** required to reveal the Secret Key, export or change the
  master password.
* **Import/export**: 50 MB limit; the plaintext source file can be overwritten
  and deleted after import; CSV export neutralises spreadsheet formula injection
  in descriptive columns (credential columns stay byte-exact).
* **Restore** validates a private copy first and never deletes the current vault
  (it is moved to `backups\replaced-*.opvault`).
* **Single instance**: a second launch focuses the running window.
* Memory: keys, passwords and decrypted buffers use `zeroize`.

## Windows Hello

* Optional (Settings › Security). Enabling it needs the master password.
* `KeyCredentialManager` creates an RSA key **inside the TPM**, bound to the Windows
  account and unlocked only by Windows Hello (face, fingerprint or PIN). The app signs a
  random 32-byte challenge stored next to the vault; PKCS#1 v1.5 signatures are
  deterministic, so HKDF turns the signature into the same 256-bit device key every time.
* That device key seals the Account Key (XChaCha20-Poly1305, AAD bound to the account)
  in `hello.json`. Without the TPM key and the user's biometrics/PIN the file is useless;
  copying it to another PC does not work (the TPM key can't leave the machine).
* The master password is still asked **every 14 days** (and after a key rotation, which
  invalidates the sealed copy), so it isn't forgotten. That is a usability policy, not a
  cryptographic boundary.
* Disabling Windows Hello deletes the sealed copy and the TPM key.

## Travel Mode

* Vaults not marked "safe for travel" are **exported into an encrypted capsule and then
  deleted from the device**: rows are hard-deleted (no tombstones, so other devices keep
  their copy), followed by `VACUUM` and a WAL checkpoint; cached icons and local
  automatic backups that contain them are purged. Someone forcing an unlock sees only the
  travel-safe vaults, and there is nothing left on disk to recover.
* The capsule is sealed with a key derived (HKDF) from a 160-bit **return code**
  (`OPT-…`) shown once. The code is never stored. The capsule can stay on the device, be
  saved elsewhere (USB, cloud) or both; without the code it can't be opened.
* Coming back: capsule + code (records go through the normal sync merge, so edits made
  meanwhile survive), or simply sync from another device that still has the vaults.
* While Travel Mode is on, sync skips the removed vaults' records in both directions and
  key rotation is refused.

## Passkeys in the browser

* The extension wraps `navigator.credentials.create/get` in the page's main world. That
  wrapper holds no secrets and no extension API; it forwards the request to the isolated
  content script, which shows a card in a **closed shadow root** and acts only on
  **trusted clicks** (`isTrusted`). Top frame only.
* The background script answers only `frameId 0` and uses the URL Chrome reports for the
  sender, not the page's claim. The app checks that the `rpId` equals the page's host or a
  registrable parent of it (never a public suffix, per the PSL; no IP addresses) and that
  the passkey belongs to that `rpId` (and to `allowCredentials`, if given).
* The app signs (ES256, P-256) inside Rust; the private key never reaches the extension
  or the page. `clientDataJSON` is built by the app from the verified origin. Attestation
  is `none`; flags UP+UV+BE+BS (the vault unlock is the user verification).
* The E2E test creates a passkey on a real WebAuthn page and verifies the assertion's
  signature with WebCrypto, and checks another origin can neither list nor use it.

## Developer tools (SSH agent and `opw`)

* **SSH agent** (opt-in) on `\\.\pipe\openssh-ssh-agent`, so Windows OpenSSH, Git and
  VS Code use it unchanged. Only `REQUEST_IDENTITIES` and `SIGN_REQUEST` are implemented
  (no adding/removing keys, no locking protocol); RSA signatures require SHA-2, SHA-1 is
  refused. Private keys are decrypted only to sign. If the Windows ssh-agent service owns
  the pipe the app reports it and does not fight for it.
* **`opw` CLI** (opt-in) talks to the app over `\\.\pipe\openpassword-cli-<user>`
  (JSON lines). It never stores secrets; `opw run` masks injected values in the child's
  output.
* Both pipes: DACL `D:P(A;;GA;;;SY)(A;;GA;;;OW)` (SYSTEM + owner only) and
  `PIPE_REJECT_REMOTE_CLIENTS`. The client is identified with
  `GetNamedPipeClientProcessId` and its parent process (the terminal).
* **Approval in the app** for each new terminal (parent pid + its start time, so a
  recycled pid doesn't inherit it), remembered for a configurable time (default 10
  minutes, or "always ask") and forgotten when the vault locks. Listing public keys,
  `opw status` and `opw generate` need no approval. While locked the agent lists no keys,
  and requests bring up the window and wait (up to 90 s) for the user to unlock.
* Same-user malware could still wait for an approved terminal and send requests from
  it; approvals are deliberately per terminal and short-lived.

## Sharing and groups

* **Identity.** Each account has a random 32-byte seed, sealed with the Account Key and
  carried in the synced account header (re-sealed on key rotation). X25519 (encryption)
  and Ed25519 (signatures) keys are derived from it with HKDF.
* **Contact card** `OPID1-…`: public keys + name + checksum. Cards carry no secrets. A
  30-digit **safety code** (hash of both parties' keys) is shown on both sides to detect a
  swapped card; the UI asks to compare it in person or by phone.
* **One-off shares** (`.opshare`): items (without attachments, passkeys or history)
  encrypted either with a key derived from a 160-bit `OPS-…` code (sent separately) or
  sealed to a contact (ephemeral X25519 + HKDF + XChaCha20-Poly1305). Packages are signed
  by the sender, may expire, and are refused if the signature doesn't match. The
  recipient sees whether the sender is a verified contact before importing.
* **Groups** (family, work, friends…): a group is a vault whose Vault Key is the group
  key. Its shared folder (OneDrive, Google Drive, a NAS…) holds
  `group.json` (owner-signed manifest: epoch + member list encrypted with the group key),
  `keys/<member>.json` (the group key sealed to each member, owner-signed) and one
  `records/<member>-<device>.opsnap` per device (encrypted rows, signed by their author).
  Only signed files from current members are merged; **viewers' files are ignored**, so
  read-only is enforced by every member, not just by the viewer's app.
* Only the owner can change members. **Removing a member starts a new epoch with a new
  group key**, re-encrypted for the remaining members; the removed member can't read
  anything written afterwards (what they already saw may have been copied — the UI says
  so).
* The folder provider learns the number of members/devices, file sizes and timestamps,
  not names, items or member identities.

## Exports and backups

Design reviewed against Bitwarden's encrypted exports (account-restricted and
password-protected) and KeePass KDBX 4 (authenticated header, Argon2).

* **Encrypted export (`.opexport`, default)**, two modes:
  * *Password-protected*: Argon2id **256 MiB / 4 passes / 4 lanes** + HKDF →
    XChaCha20-Poly1305. There is no Secret Key in this mode, so the password is enforced
    (≥ 14 characters, ≥ 8 distinct, ≥ 75 bits estimated; the "Generate" button gives a
    random 24-character one).
  * *Account-restricted*: key = HKDF(Account Key sub-key, per-file salt); opens only in
    this account (master password + Secret Key).
  * The whole header (magic, version, mode, KDF parameters, salt, account id) is the
    AEAD's associated data: no downgrade or parameter tampering. KDF bounds are checked
    before deriving (no memory-exhaustion files).
  * Attached files and passkeys are included (file contents travel inside the
    encrypted payload, not their keys); maximum size 1 GiB.
  * The plaintext is padded to 32 KiB blocks (file size hides the item count); written
    atomically; the master password is re-checked before any export.
  * No "key check" value: the AEAD tag itself rejects a wrong password, and with a
    random 32-byte salt there's nothing to precompute.
* **CSV export** stays available for migrating to other managers but is never the
  default: it requires typing a confirmation word plus the master password, and
  neutralises spreadsheet formula injection.
* **Backups** (`.opvault`) are copies of the encrypted vault: they need the master
  password **and** the 128-bit Secret Key. Item and vault plaintexts are padded to
  256-byte blocks before encryption, so ciphertext sizes don't reveal password or note
  lengths.

## Network access

OpenPassword makes **no network connection** unless one of these features is used:

| Feature | Destination | What is sent |
|---|---|---|
| Website icons (on by default, can be turned off) | the login's own site, HTTPS only | a normal page/favicon request; public host names only (no IPs, `localhost`, `.local`…). Icons are cached encrypted in the vault (row key = HMAC of the host), re-checked after 30 days |
| Direct import from 1Password (explicit, per use) | `*.1password.com/.eu/.ca` only, HTTPS, no redirects | the user's 1Password sign-in (SRP: the password never leaves the device). Data is decrypted locally; the session is signed out; nothing is stored |
| LAN sync (off until enabled or a device is paired) | other devices **of the same account** on the local network | encrypted rows only (see below) |
| Compromised websites (Watchtower, same trigger as below) | `haveibeenpwned.com/api/v3/breaches`, HTTPS, no redirects | nothing: the public catalogue of breaches (~1 MB) is downloaded whole and matched against the logins' domains **locally**. A login is flagged when its site leaked passwords after the login's password was last changed |
| Exposed e-mail addresses (Watchtower, **opt-in** toggle, off by default) | `api.xposedornot.com`, HTTPS, no redirects | each distinct e-mail address found in usernames / e-mail fields (max 40, one per second). This is the only check that sends identifying data, which is why it is off by default and explained next to the toggle. Passwords are never sent |
| Breached-password check (Watchtower, when the user presses "Check now", or on unlock at most once a day if "Check automatically" is on — off by default) | `api.pwnedpasswords.com` (Have I Been Pwned), HTTPS, no redirects | the first **5 hex characters** of each password's SHA-1 (k-anonymity; identical passwords share one request) with `Add-Padding: true`. The service returns hundreds of suffixes per prefix; matching is done locally, so neither the password, its full hash nor the result leave the device |
| Browser extension (off until enabled in Settings) | `127.0.0.1` only (random port, loopback) | nothing leaves the computer; see "Browser extension" below |

### Direct import from 1Password

Re-implemented from the MIT-licensed `password-manager-access` library (see
`crates/op-1password/NOTICE`): SRP-6a (4096-bit group) + 2SKD (PBKDF2 + HKDF with the
Secret Key), every response decrypted with AES-256-GCM session keys, request MACs as the
official client does. It uses an **unofficial API** that may change. Accounts that sign in
with SSO or passkeys are not supported (TOTP two-step verification is). Passkeys are
imported with their private keys. Attached files are **not** downloaded by this path
(1Password's file service requires a signature scheme that isn't public); importing a
`.1pux` export afterwards adds the files to the same items without duplicating them.

### Browser extension (Chrome / Edge)

Folder `apps/extension` (Manifest V3, no remote code, strict CSP). It never talks to a
server: everything goes to the desktop app on the same computer.

```
extension ──Native Messaging──▶ OpenPassword.exe (host mode: relay only, no UI, no keys)
          ──127.0.0.1 TCP──▶ running app (vault)
```

* **Who may connect.** Chrome starts the host only for extension ids listed in the
  native-messaging manifest (written to the data folder and registered under `HKCU` only
  while the integration is enabled); the host re-checks the caller origin. The loopback
  listener requires a 256-bit random token read from a file in the user's profile, so
  other users of the computer can't use it.
* **End-to-end encryption, independent of the transport.** Pairing: X25519
  (WebCrypto ↔ x25519-dalek) → HKDF-SHA256 (salt = both public keys,
  info `openpassword/v1/browser`) → AES-256-GCM key. The extension keeps it as a
  **non-extractable** `CryptoKey` (IndexedDB); the app keeps it in the encrypted vault
  cache (Account Key), so it is unreadable while locked. AAD binds direction and pairing
  id (`op-browser/v1|e2a|<id>` / `a2e`); every request carries a timestamp (±2 min) and
  a random nonce that is rejected if seen again.
* **Pairing needs the user.** The vault must be unlocked and the user must click
  "Allow" in the app after checking that both sides show the same 6-digit code
  (SHA-256 of both public keys), which defeats a machine-in-the-middle on the relay.
  Up to 20 browsers; each can be disconnected in Settings.
* **What the app answers.** Nothing while locked. Logins are offered only for the
  **URL Chrome reports for the requesting frame** (`sender.url`, not page-supplied),
  matched with the Public Suffix List: same registrable domain, an `https` login is never
  offered on `http`, IPs/`localhost` need the exact host and port. The app re-checks the
  match for every fill/TOTP/copy/save request and rate-limits them (60/min per browser).
* **Copy from the popup** is done by the app, not the browser: the value is cleared after
  the configured delay and kept out of the Windows clipboard history, and the secret never
  reaches the popup.
* **Save prompts** only follow real (trusted) user actions; a page can't trigger one by
  script. A form submit, Enter, or a click on a submit-like button sends what was typed;
  for sign-ins done with JavaScript, a snapshot taken at the user's click is sent only if
  the password field then disappears (within ~5 s) or the page is left (within 10 s).
  Nothing is saved without the user pressing Save / Update / Save as new. In two-step
  sign-ins the username typed on the first page is kept in session memory (same tab and
  site, 3 minutes) to label the login saved on the second page.
* **"Sign in with Google/Facebook/…"** is recognised from a trusted click on the site's
  provider button. When the tab comes back to the same site, the user is asked whether to
  remember it; the app stores a Login with no password and a "Sign in with" field, only
  for providers on a fixed list and never for the providers' own sites. Choosing it later
  just presses the site's button. "Not now" is remembered until the browser closes.
* **Content scripts.** UI in a closed shadow root; credentials are requested only after
  a trusted (real) user click, the keyboard shortcut or the popup, never automatically on
  page load, and only filled into visible fields of the frame that asked. Pending
  "save this password?" data stays in `chrome.storage.session` (memory, not exposed to
  content scripts) for 3 minutes.
* **Limits.** A page running script in the same origin (XSS) can read what is filled
  into its own fields, as with any password manager. The toolbar badge (number of logins
  for the current site) is computed by the app from the tab URL, which never leaves the
  computer. The extension is installed from the Chrome Web Store (the unpacked copy in
  `apps/extension` is for development only). Remote ("server") mode is not
  implemented: it will reuse the same end-to-end channel once the sync server exists.
* **Tested end to end** in real Chrome against an isolated QA build (`tools/extension-e2e`).
### LAN sync

* **Same account only.** Every device unlocks the same Account Key with the master
  password + Secret Key. Sub-keys of it (HKDF) are used for: the mDNS discovery tag, the
  transport pre-shared key, and the per-record MAC.
* **Discovery** (mDNS `_openpassword._tcp`) advertises a random device id, the computer
  name and the discovery tag; other people on the network learn nothing else.
* **Channel**: Noise `NNpsk0_25519_ChaChaPoly_BLAKE2s`. Without the account key the
  handshake fails; traffic has forward secrecy.
* **Data**: only ciphertext rows travel. Each record carries an HMAC (Account-Key
  sub-key) over all its fields, and live rows must decrypt with the receiver's keys; one
  bad record rejects the whole batch. File rows can't be decrypted without their item, so
  they are authenticated by the MAC alone and size-checked. Records are sent in batches
  of about 24 MB so large attachments don't hit the message limit. A rogue device on the network can't read, inject,
  delete or roll back anything. Conflicts are resolved last-writer-wins on a hybrid
  logical clock; deletions travel as tombstones.
* **Pairing**: the existing device shows a 9-digit one-time code (5 minutes, **one
  attempt**). Both devices run SPAKE2 on it, so captured traffic can't be brute-forced
  offline. The new device receives the account header (Account Key still wrapped by
  password + Secret Key) and the encrypted rows, and must be unlocked with both. A
  master-password change propagates to the other devices as part of sync.

### Revoking a lost or stolen device (key rotation)

Settings → Devices → "Revoke devices" (requires the master password again):

* generates a **new Secret Key** (new Emergency Kit), optionally a new master password,
  a **new Account Key** and a **new Vault Key** for every vault, and re-encrypts every
  vault and item in one transaction (nothing is written if any row fails);
* every sync sub-key (discovery tag, Noise PSK, record MAC) derives from the Account Key,
  so the revoked device can no longer find, connect to, read from or write to the other
  devices, and its old Secret Key does not open the new header;
* old automatic backups (old keys) are destroyed and replaced; the icon cache is dropped;
* trusted devices **re-join** with a pairing code and the new Secret Key: they first
  receive the rotated rows, then merge in only their own *newer* offline edits (row
  versions are preserved by the rotation), re-encrypted with the new keys; the old file is
  replaced only once the new one is complete.

What rotation cannot undo: data the lost device already held stays readable to someone
who has that device **and** the old master password + Secret Key. Change the master
password during rotation if it may be known, then change the most important passwords.
* Sync runs only while the vault is unlocked and doesn't count as user activity (it
  never stops auto-lock); locking stops all networking.

## Recovery without a server

1. Every synced device holds the full encrypted vault: any of them is a backup.
2. Daily encrypted automatic backups (last 10), optionally **mirrored to a second
   drive** (USB, external disk, NAS), plus manual backups; "Restore backup" on the start
   screen of a new computer.
3. All of these need the master password **and** Secret Key: keep the Emergency Kit
   printed. There is no recovery server.
4. **Recovery code** (optional, created by the user in Settings → Account). A 160-bit
   random code (`OPR-XXXX-…`) wraps the Account Key a second time:

   ```
   recovery_key = HKDF-SHA256(random salt, code, "openpassword/v1/recovery")
   wrapped      = XChaCha20-Poly1305(recovery_key, AAD "op/v1/recovery|<account>", Account Key)
   mac          = HMAC(Account-Key sub-key "op/v1/recovery-mac", salt || wrapped)
   ```

   * 160 bits can't be brute-forced, so no slow KDF is needed; attempts are still
     throttled like unlock.
   * The wrap travels in the account header (MAC'd sync record), so the same code works
     on every synced device. The MAC lets the app detect a wrap that was replaced
     outside the app ("damaged"), and recovery refuses a wrap not made by this account.
   * Using it consumes it: the user sets a new master password and gets a **new Secret
     Key and a new recovery code**; other devices adopt the new credentials via sync.
     Old automatic backups are replaced.
   * Creating, replacing or removing the code requires the master password. Rotating the
     keys (device revocation) removes it, because it wrapped the old Account Key.
   * Trade-off: whoever has the code **and** a copy of the vault file can open it. It
     must be kept offline (printed), never next to the vault or the master password.

## Supply chain

* `Cargo.lock` and `package-lock.json` are committed; CI uses `--locked` / `npm ci`.
* CI runs clippy with warnings as errors, tests on Windows/macOS/Linux,
  `cargo audit` (RustSec) and `npm audit`; Dependabot proposes updates weekly.

## Known limitations

* **Malware as the logged-in user while unlocked** can read the screen, keystrokes
  or process memory, and can query the Credential Manager. Keep the OS updated and
  use "forget Secret Key on this computer" on shared machines.
* JavaScript strings shown in the UI cannot be zeroized; they live until garbage
  collected (the UI is unmounted on lock to make them collectable).
* Windows may page memory to `pagefile.sys` or `hiberfil.sys`; enable BitLocker.
* **Whole-file rollback** to an older *consistent* copy (e.g. replacing the vault
  with an old backup) is not detectable locally; with LAN sync the newer rows come
  back from the other devices.
* **Revocation is forward-only**: after a key rotation a lost device can't sync or read
  new data, but the copy it already had remains protected only by the old master
  password + Secret Key (see "Revoking a lost or stolen device").
* The breached-password check reveals to Have I Been Pwned (and the network) that this
  IP is checking a set of 5-character hash prefixes; it only runs on demand.
* LAN sync: discovery needs multicast (some guest/enterprise Wi-Fi networks block it),
  and Windows Firewall asks for permission the first time.
* Saving a copy of an attachment writes it **unencrypted** to the chosen location (that
  is the point of saving it); OpenPassword cannot protect that copy.
* Exposed-address lookups reveal those e-mail addresses to XposedOrNot (opt-in).
* Passkeys created in OpenPassword live only in OpenPassword: sites that require a
  hardware security key (`cross-platform`) or an algorithm other than ES256 fall back to
  the browser's own WebAuthn.
* Groups sync through a folder the members share; OpenPassword does not create or manage
  that folder, and its provider can delete files (members keep their local copy).
* Windows Hello and the SSH agent / CLI pipes are Windows-only for now.
* Wiping the import source file cannot guarantee erasure on SSDs.
* Release binaries must be **code-signed** before public distribution (pending a
  code-signing certificate), and auto-update must verify signatures.
