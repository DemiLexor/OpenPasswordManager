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
    <td align="center" width="25%"><h3>90</h3>end-to-end checks<br><sub>in real Chrome and real terminals</sub></td>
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
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Chrome extension" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Build from source" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>An installer for Windows 10 and 11, no administrator rights needed. The MSI is for IT departments that deploy software.<br>The Chrome extension works with Chrome, Edge, Brave and other Chromium browsers; its store listing is in Google's review.</sub>
</p>

> [!NOTE]
> **The app is available in English and Spanish** (Settings › General › Language); this page is available in 24 languages.
> Windows SmartScreen may say "Windows protected your PC" the first time, because the app isn't code-signed yet: click
> **More info**, then **Run anyway**.

## What's new in 0.2.0

- **The browser extension is on its way to the [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (in Google's review), with a new look and the OpenPassword icon everywhere.
- **Password generator in the extension**: random password or PIN, length, numbers and symbols, a strength bar, and **Fill** to put it straight into the page.
- **Fills lone e-mail and username fields** too: the first step of a sign-in, password-reset pages and fields known only by their label.
- **Saves new accounts on modern sites** that sign up or sign in with JavaScript; a changed password offers **Update** or **Save as new**.
- **"Sign in with Google, Facebook, Apple, Microsoft, GitHub…"**: OpenPassword remembers the sites where you use it and presses that button for you.
- An **About** section in Settings, and CloudBird Technologies as the publisher.

0.1.0 was the first public release: an encrypted vault on your PC, Windows Hello, sharing and groups, Watchtower, Travel Mode, developer tools and imports from 1Password, Bitwarden, browsers, KeePass and LastPass.

The full list is in [CHANGELOG.md](CHANGELOG.md).

## Screenshots

| | |
|---|---|
| ![Main window](docs/screenshots/main.png) **All your items** with search, favourites and tags | ![Dark mode](docs/screenshots/dark.png) **Dark mode**, one-time codes and passkeys |
| ![Watchtower](docs/screenshots/watchtower.png) **Watchtower**: security score and breach detection | ![Sharing](docs/screenshots/sharing.png) **Sharing**: contacts and family or work groups |
| ![New item](docs/screenshots/new-item.png) **New item** with the password generator | ![Settings](docs/screenshots/settings.png) **Settings**: security, sync, browser, developer |
| ![Unlock](docs/screenshots/unlock.png) **Unlock** with your master password or Windows Hello | ![PassEncrypt](docs/screenshots/passencrypt.png) **PassEncrypt**: hashes and encryption for developers |

## Browser extension

The OpenPassword extension fills your logins, passkeys and one-time codes in **Chrome, Edge, Brave** and other Chromium browsers, and saves the new ones. It works together with the desktop app: your vault never leaves your PC.

| | |
|---|---|
| ![Sign in with one click](docs/chrome-web-store/images/en/1-autofill.png) **One click to sign in**: the OpenPassword button appears inside login fields | ![Password generator](docs/chrome-web-store/images/en/2-generator.png) **Strong passwords** with the generator in the toolbar |
| ![Passkeys](docs/chrome-web-store/images/en/3-passkeys.png) **Passkeys**: create them and sign in without a password | ![Toolbar popup](docs/chrome-web-store/images/en/4-popup.png) **This site's logins** in the toolbar: fill or copy |
| ![Save prompt](docs/chrome-web-store/images/en/5-private.png) **Saves new logins** when you agree, and updates changed passwords | |

<a id="install-and-connect-it"></a>

### Install and connect it

1. Install the [OpenPassword app](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) and create your vault.
2. In the app, open **Settings › Browser extension** and turn on **Chrome and Edge integration**.
3. Add the extension from the **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge and Brave can install it from there too.
   Until Google finishes reviewing it, use the copy that comes with the app: press **Open folder** in that same settings page, go to `chrome://extensions`, turn on **Developer mode**, choose **Load unpacked** and pick the folder.
4. Click the OpenPassword icon in the toolbar (pin it with the puzzle icon) and press **Connect**. The app shows a code: if it's the same in both, press **Allow** in the app.

That's it. The icon shows how many logins you have for the site you're on, or a padlock 🔒 while the app is locked.

### Using it

- **Fill a login:** click a username, e-mail or password field and press the OpenPassword button inside it, or press <kbd>Alt</kbd>+<kbd>↓</kbd>, then choose the account. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> fills the best match straight away.
- **Two-factor codes:** in a one-time-code field the menu fills the current code; when you fill a login, the code is filled too if the page asks for it.
- **New accounts:** in a sign-up form the menu suggests a strong password. When you submit a form with a new or changed password, OpenPassword asks **Save**, **Update** or **Save as new**.
- **"Sign in with Google/Facebook/…":** after you use it on a site, OpenPassword offers to remember it. Next time the menu shows *Sign in with Google* and presses the site's button for you.
- **Passkeys:** when a site asks to create or use a passkey, OpenPassword offers to save it in your vault or sign you in with it. *Use another method* hands over to the browser.
- **Toolbar popup:** this site's logins (fill, copy username, password or 2FA code) and the password generator. Copied secrets are cleared from the clipboard automatically.

### How it works

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- The extension has **no passwords of its own** and talks to **no server**. It asks the app on your PC, through Chrome native messaging, over a channel that is end-to-end encrypted and paired with the code you confirmed.
- Logins are only offered on the site they belong to (same registrable domain, `https` logins never on `http`). The site's address comes from the browser, never from the page, and the app checks it again.
- Nothing is filled when a page loads: only after your click, the shortcut or the popup. Its buttons live in a closed shadow root that pages can't read or click.
- Revoke a browser at any time in **Settings › Browser extension**.

Details are in [docs/SECURITY.md](docs/SECURITY.md) and [PRIVACY.md](PRIVACY.md).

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

**Browser extension:** see [Install and connect it](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), or the copy that comes with the app.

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
- [x] Extension in the Chrome Web Store (in review)
- [ ] Edge Add-ons and Firefox
- [ ] macOS and Linux builds
- [ ] Emergency access
- [ ] Code-signed releases and automatic updates

## Contributing

Bug reports, ideas and pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Please report security issues privately as described in [SECURITY.md](SECURITY.md).

## Privacy

OpenPassword has no telemetry and no account. It only goes online for what you can see and switch off: website icons, the breached-password check (only the first 5 characters of a hash leave your PC), the public list of breached websites and, if you turn it on, the exposed e-mail check. See the [privacy policy](PRIVACY.md).

## License

[MIT](LICENSE) © DemiLexor · developed by CloudBird Technologies. The OpenPassword name, logo and icon are in [`docs/brand/`](docs/brand).
