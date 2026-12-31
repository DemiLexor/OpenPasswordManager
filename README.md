<p align="center">
  <b>English</b> ·
  <a href="docs/readme/README.es.md">Español</a> ·
  <a href="docs/readme/README.zh-CN.md">简体中文</a> ·
  <a href="docs/readme/README.zh-TW.md">繁體中文</a> ·
  <a href="docs/readme/README.ja.md">日本語</a> ·
  <a href="docs/readme/README.ko.md">한국어</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.it.md">Italiano</a> ·
  <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> ·
  <a href="docs/readme/README.ru.md">Русский</a> ·
  <a href="docs/readme/README.uk.md">Українська</a> ·
  <a href="docs/readme/README.pl.md">Polski</a> ·
  <a href="docs/readme/README.nl.md">Nederlands</a> ·
  <a href="docs/readme/README.tr.md">Türkçe</a> ·
  <a href="docs/readme/README.ar.md">العربية</a> ·
  <a href="docs/readme/README.fa.md">فارسی</a> ·
  <a href="docs/readme/README.hi.md">हिंदी</a> ·
  <a href="docs/readme/README.id.md">Bahasa Indonesia</a> ·
  <a href="docs/readme/README.vi.md">Tiếng Việt</a> ·
  <a href="docs/readme/README.th.md">ไทย</a> ·
  <a href="docs/readme/README.sv.md">Svenska</a> ·
  <a href="docs/readme/README.he.md">עברית</a>
</p>

<img alt="OpenPassword: a local and open-source password manager" src="docs/brand/banner.png" width="100%">

<p align="center">
  <b>Your passwords, on your computer. Encrypted, open source, no account and no subscription.</b><br>
  Passwords, one-time codes, passkeys, cards, notes and SSH keys in one vault that never leaves your PC unless you say so.<br>
  Written in Rust. Fills in your browser, unlocks with Windows Hello and shares safely with your family or team.
</p>

<p align="center"><sub>Developed by <b>CloudBird Technologies</b> · maintained by <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 secrets</h3>master password + 128-bit Secret Key<br><sub>a stolen vault file is useless without both</sub></td>
    <td align="center" width="25%"><h3>100%</h3>encrypted on disk<br><sub>titles, URLs, tags and vault names too</sub></td>
    <td align="center" width="25%"><h3>0</h3>servers or accounts needed<br><sub>sync is end-to-end encrypted</sub></td>
    <td align="center" width="25%"><h3>79</h3>end-to-end checks<br><sub>in real Chrome and real terminals</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Latest version" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 and 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Download for Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI package" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Build from source" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>An installer for Windows 10 and 11, no administrator rights needed. The MSI is for IT departments that deploy software.</sub>
</p>

> [!NOTE]
> **The app is available in English and Spanish** (Settings › General › Language); this page is available in 24 languages.
> Windows SmartScreen may say "Windows protected your PC" the first time, because the app isn't code-signed yet: click
> **More info**, then **Run anyway**.

## What's new in 0.1.0

The first public release:

- **An encrypted vault on your PC**: logins, one-time codes (TOTP), passkeys, credit cards, bank accounts, identities, secure notes, Wi-Fi, servers, SSH keys and file attachments, in as many vaults as you like.
- **Browser extension** for Chrome and Edge: fills logins and one-time codes from a menu inside the field, offers to save or update passwords, generates strong ones and **creates and uses passkeys**.
- **Windows Hello**: unlock with your face, fingerprint or PIN, with a key that lives in the PC's TPM chip.
- **Sharing**: send items to anyone with a code, or sealed to a contact, and create **groups** (family, work, friends) that stay in sync through a folder you already share (OneDrive, Google Drive, Dropbox…).
- **Watchtower**: weak, reused and old passwords, breached passwords (checked with k-anonymity), compromised websites and exposed e-mail addresses.
- **Travel Mode**: vaults you don't need on a trip are removed from the computer and come back with a one-time code.
- **Developer tools**: an SSH agent for Git and OpenSSH, and the `opw` command-line tool to use secrets in scripts without writing them down.
- **Import** from 1Password (also straight from your account), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass and LastPass.

The full list is in [CHANGELOG.md](CHANGELOG.md).

## Screenshots

| | |
|---|---|
| ![Main window](docs/screenshots/main.png) **All your items** with search, favourites and tags | ![Dark mode](docs/screenshots/dark.png) **Dark mode**, one-time codes and passkeys |
| ![Watchtower](docs/screenshots/watchtower.png) **Watchtower**: security score and breach detection | ![Sharing](docs/screenshots/sharing.png) **Sharing**: contacts and family or work groups |
| ![New item](docs/screenshots/new-item.png) **New item** with the password generator | ![Settings](docs/screenshots/settings.png) **Settings**: security, sync, browser, developer |
| ![Unlock](docs/screenshots/unlock.png) **Unlock** with your master password or Windows Hello | ![PassEncrypt](docs/screenshots/passencrypt.png) **PassEncrypt**: hashes and encryption for developers |

## What it does

- **Vault.** Items of every kind, custom fields, tags, favourites, archive, password history, attachments up to 25 MB, several vaults and an encrypted daily backup that can also be mirrored to a second drive.
- **Browser.** A menu inside login fields, keyboard filling (<kbd>Alt</kbd>+<kbd>↓</kbd>), save and update prompts, two-step sign-ins, a generator for sign-up forms, one-time codes, passkeys and a badge with the logins for the current site. It only ever talks to the app on your own PC.
- **Unlock.** Master password plus Secret Key, Windows Hello, auto-lock on inactivity, on <kbd>Win</kbd>+<kbd>L</kbd>, on sleep and (optionally) on minimise. Copied secrets are kept out of the clipboard history and cleared automatically.
- **Sharing.** Contact cards with a safety code to compare in person, `.opshare` packages that can expire, and groups with "can edit" and "read only" members. Removing someone changes the group's key.
- **Sync.** Between your devices on the same network, encrypted end to end and without any server; recovery from any synced device.
- **Watchtower.** A security score, breach checks that never send your passwords, compromised websites, 2FA and passkey coverage, and an optional daily check.
- **Travel Mode.** Mark the vaults that are safe to travel with; the rest leave the PC until you come back.
- **Developers.** SSH agent (keys never leave the vault, each terminal is approved in the app), `opw read`, `opw run`, `opw inject`, `op://` references from 1Password and PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Developer tools in 30 seconds</b></summary>

Turn them on in **Settings › Developer**. The first time a terminal asks for a secret, OpenPassword asks you to allow it.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Security

- **Argon2id** (256 MiB) turns your master password and the **Secret Key** into the key that opens your account; the Secret Key is created on your PC and kept in the Windows Credential Manager and in your printable Emergency Kit.
- Every record is encrypted with **XChaCha20-Poly1305** and bound to its place, so records can't be swapped or rolled back unnoticed; an integrity manifest catches files edited outside the app.
- The window runs under a strict Content-Security-Policy, without network access and without access to files; keys are wiped from memory when the vault locks.
- Sharing, groups and sync are **end-to-end encrypted** and signed. Whoever stores the files (a cloud folder, your network) only sees ciphertext.

The whole design, including what OpenPassword can't protect you from, is in [docs/SECURITY.md](docs/SECURITY.md).

## Install

**Installer:** download [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) and run it. It installs for your user only, so it doesn't ask for administrator rights, and adds OpenPassword to the Start menu. Remove it from **Settings → Apps** like any other app. For company deployments there is also an [MSI package](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

The first time you open it, OpenPassword creates your vault and your **Secret Key**. Print or save the Emergency Kit: without the master password and the Secret Key nobody, not even you, can open the vault.

**Browser extension:** in **Settings › Browser extension** turn on *Chrome and Edge integration* and press *Open folder*. Go to `chrome://extensions` (or `edge://extensions`), turn on **Developer mode**, choose **Load unpacked** and pick that folder. Then click the OpenPassword icon in the toolbar, press **Connect** and check that the code matches the one in the app.

It needs Windows 10 or 11 (64-bit) with the WebView2 runtime, which both already include. The vault lives in `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Build from source

You need [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 or newer and the Visual Studio C++ build tools.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

The browser tests drive a real Chrome against a test copy of the app: see [tools/extension-e2e](tools/extension-e2e/README.md).

<details>
<summary><b>Project layout</b></summary>

| Folder | What's in it |
|---|---|
| `crates/op-core` | Encryption, the vault file, sync records, sharing, groups, Travel Mode, passkeys, SSH, imports, TOTP and the generator, with tests |
| `crates/op-1password` | Direct import from a 1Password account |
| `apps/desktop/src-tauri` | The app's Rust side: commands, Windows Hello, keychain, clipboard, auto-lock, LAN sync, browser bridge, SSH agent, CLI server |
| `apps/desktop/src` | The interface (React + TypeScript) |
| `apps/extension` | The Chrome/Edge extension (Manifest V3, plain JavaScript, no build step); store listing in [`docs/chrome-web-store`](docs/chrome-web-store/README.md) |
| `apps/cli` | The `opw` command-line tool |
| `tools` | Browser and developer-tools end-to-end tests, Chrome Web Store packaging and images, and an exporter for the old OpenPassword server |

</details>

## Roadmap

- [ ] Sync through a cloud folder between your own devices
- [ ] Self-hosted zero-knowledge sync server
- [ ] Android and iOS apps
- [ ] Extension in the Chrome Web Store and Edge Add-ons; Firefox
- [ ] macOS and Linux builds
- [ ] Emergency access
- [ ] Code-signed releases and automatic updates

## Contributing

Bug reports, ideas and pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Please report security issues privately as described in [SECURITY.md](SECURITY.md).

## Privacy

OpenPassword has no telemetry and no account. It only goes online for what you can see and switch off: website icons, the breached-password check (only the first 5 characters of a hash leave your PC), the public list of breached websites and, if you turn it on, the exposed e-mail check. See the [privacy policy](PRIVACY.md).

## License

[MIT](LICENSE) © DemiLexor · developed by CloudBird Technologies. The OpenPassword name, logo and icon are in [`docs/brand/`](docs/brand).
