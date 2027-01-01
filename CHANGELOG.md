# Changelog

OpenPassword is developed by CloudBird Technologies.

## 0.2.1 — 2026-12-31

- Settings › Browser extension: the extension is now installed from the Chrome Web Store (**Get the extension**
  button). The "Developer mode / Load unpacked" steps and the extension folder are gone, and the installer no longer
  ships that folder.
- Security: `zbus` 5.19.3 (RUSTSEC-2026-0752, Linux D-Bus deadlock).

## 0.2.0 — 2026-12-31

### Browser extension 0.2.0 (submitted to the Chrome Web Store)
- New password generator in the popup: random password or PIN, length slider, numbers and symbols switches, strength bar,
  digits and symbols coloured, and **Fill** to put it straight into the page's password field (and its confirmation).
  Preferences are remembered.
- The inline menu previews the suggested strong password before you use it.
- The fill button now appears in lone e-mail / username fields too (first step of a sign-in, password reset), found
  also by their label, placeholder or aria-label.
- New accounts are offered for saving on sites that sign in or sign up with JavaScript (no form submit, any button
  text). A changed password offers **Update** or **Save as new**.
- "Sign in with Google, Facebook, Apple, Microsoft, GitHub…": after you use it on a site, OpenPassword offers to remember
  it, and the menu and popup can then press that site's button for you.
- The OpenPassword icon now appears in the field button, the menu, the save prompt and the passkey card.
- Store-ready manifest: no `tabs` permission (fewer warnings), icons with the store's padding, name and description in 23 languages, homepage link.
- `tools/package-extension.ps1` builds the store zip; `docs/chrome-web-store/` has the listing text, privacy answers and images.

### Desktop
- The native-messaging host accepts the Chrome Web Store extension (`gdfhhgijdnbjbjgjjidbamhiehiedhnj`) besides the copy installed with the app.
- "Sign in with …" logins: stored without a password, shown as *Sign in with Google* in the app.
- The native-messaging host accepts generator options (type, length, numbers, symbols), clamped to safe ranges.
- The installer shows the OpenPassword icon; publisher is CloudBird Technologies.

## 0.1.0 — 2026-12-31

The first public release.

### Vault
- Encrypted vault on your PC: master password + 128-bit Secret Key (Argon2id, 256 MiB), XChaCha20-Poly1305 for every record, integrity manifest.
- Logins, one-time codes (TOTP), passkeys, cards, bank accounts, identities, secure notes, Wi-Fi, servers, SSH keys and more; custom fields, tags, favourites, archive and password history.
- Encrypted file attachments (up to 25 MB each).
- Several vaults; encrypted daily backups, mirrored to a second drive if you like; restore and recovery code.
- Auto-lock on inactivity, Windows lock, sleep and (optionally) minimise; secrets kept out of clipboard history.
- English and Spanish interface, light and dark mode.

### Unlock
- Windows Hello (face, fingerprint or PIN) with a TPM-backed key; the master password is asked again every 14 days.

### Browser
- Chrome and Edge extension: inline menu, keyboard filling, save and update prompts, two-step sign-ins, generator, one-time codes and a badge with the site's logins.
- Passkeys: create them on websites and sign in with them; passkey autofill.

### Sharing
- Contact cards with safety codes.
- `.opshare` packages protected by a code or sealed to a contact, signed and with optional expiry.
- Groups (family, work, friends, other) synced through a shared folder, with editors and read-only members; removing someone re-keys the group.

### Sync and travel
- Sync between your devices on the local network, end-to-end encrypted, no server.
- Revoking a lost device (Secret Key, Account Key and Vault Key rotation).
- Travel Mode: vaults that aren't safe for travel are removed from the PC and come back with a one-time return code or from another device.

### Watchtower
- Security score; weak, reused and old passwords; breached passwords (k-anonymity); compromised websites; exposed e-mail addresses (opt-in); optional daily check.

### Developer tools
- SSH agent for Windows OpenSSH and Git, with per-terminal approval.
- `opw` command-line tool: `read`, `run`, `inject`, `item`, `totp`, `generate`; `opw://` and 1Password `op://` references.
- PassEncrypt: bcrypt, Argon2id, SHA, HMAC, Base64/hex, AES-GCM/CBC.

### Import and export
- 1Password (`.1pux`, CSV and straight from your account), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass/KeePassXC and LastPass.
- Encrypted `.opexport` files and CSV export.
