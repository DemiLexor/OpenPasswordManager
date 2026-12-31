<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <b>Deutsch</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: ein lokaler Open-Source-Passwortmanager" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Deine Passwörter, auf deinem Computer. Verschlüsselt, Open Source, ohne Konto und ohne Abo.</b><br>
  Passwörter, Einmalcodes, Passkeys, Karten, Notizen und SSH-Schlüssel in einem Tresor, der deinen PC nur verlässt, wenn du es willst.<br>
  Geschrieben in Rust. Füllt im Browser aus, entsperrt mit Windows Hello und teilt sicher mit deiner Familie oder deinem Team.
</p>

<p align="center"><sub>Entwickelt von <b>CloudBird Technologies</b> · gepflegt von <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 Geheimnisse</h3>Master-Passwort + 128-Bit-Secret-Key (geheimer Schlüssel)<br><sub>eine gestohlene Tresordatei ist ohne beides wertlos</sub></td>
    <td align="center" width="25%"><h3>100 %</h3>verschlüsselt auf der Festplatte<br><sub>auch Titel, URLs, Tags und Tresornamen</sub></td>
    <td align="center" width="25%"><h3>0</h3>Server oder Konten nötig<br><sub>die Synchronisierung ist Ende-zu-Ende-verschlüsselt</sub></td>
    <td align="center" width="25%"><h3>90</h3>End-to-End-Tests<br><sub>in echtem Chrome und echten Terminals</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Neueste Version" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 und 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Geschrieben in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT-Lizenz" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Für Windows herunterladen (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI-Paket" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Chrome-Erweiterung" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Aus dem Quellcode bauen" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Ein Installer für Windows 10 und 11, ohne Administratorrechte. Das MSI-Paket ist für IT-Abteilungen gedacht, die Software verteilen.<br>Die Chrome-Erweiterung funktioniert mit Chrome, Edge, Brave und anderen Chromium-Browsern; ihr Store-Eintrag wird gerade von Google geprüft.</sub>
</p>

> [!NOTE]
> **Die App gibt es auf Englisch und Spanisch** (**Settings › General › Language**, also Einstellungen › Allgemein › Sprache); diese Seite gibt es in 24 Sprachen.
> Windows SmartScreen meldet beim ersten Start eventuell „Der Computer wurde durch Windows geschützt“, weil die App noch nicht codesigniert ist: Klicke auf
> **Weitere Informationen** und dann auf **Trotzdem ausführen**.

## Neu in 0.2.0

- **Die Browser-Erweiterung ist auf dem Weg in den [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (in der Prüfung bei Google), mit neuem Look und überall dem OpenPassword-Symbol.
- **Passwortgenerator in der Erweiterung**: zufälliges Passwort oder PIN, Länge, Ziffern und Sonderzeichen, eine Stärkeanzeige und **Fill** (Ausfüllen), um es direkt in die Seite einzutragen.
- **Füllt auch einzelne E-Mail- und Benutzernamenfelder aus**: den ersten Schritt einer Anmeldung, Seiten zum Zurücksetzen des Passworts und Felder, die nur an ihrer Beschriftung erkennbar sind.
- **Speichert neue Konten auf modernen Websites**, die sich per JavaScript registrieren oder anmelden; bei einem geänderten Passwort gibt es **Update** (Aktualisieren) oder **Save as new** (Als neu speichern).
- **„Mit Google, Facebook, Apple, Microsoft, GitHub … anmelden“**: OpenPassword merkt sich die Websites, auf denen du das nutzt, und drückt den Knopf für dich.
- Ein Bereich **Über** in den Einstellungen und CloudBird Technologies als Herausgeber.

0.1.0 war die erste öffentliche Version: ein verschlüsselter Tresor auf deinem PC, Windows Hello, Teilen und Gruppen, Watchtower, Reisemodus, Entwicklerwerkzeuge und Importe aus 1Password, Bitwarden, Browsern, KeePass und LastPass.

Die vollständige Liste steht in [CHANGELOG.md](../../CHANGELOG.md).

## Screenshots

| | |
|---|---|
| ![Hauptfenster](../screenshots/main.png) **Alle deine Einträge** mit Suche, Favoriten und Tags | ![Dunkler Modus](../screenshots/dark.png) **Dunkler Modus**, Einmalcodes und Passkeys |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: Sicherheitsbewertung und Leak-Erkennung | ![Teilen](../screenshots/sharing.png) **Teilen**: Kontakte sowie Familien- oder Arbeitsgruppen |
| ![Neuer Eintrag](../screenshots/new-item.png) **Neuer Eintrag** mit dem Passwortgenerator | ![Einstellungen](../screenshots/settings.png) **Einstellungen**: Sicherheit, Synchronisierung, Browser, Entwickler |
| ![Entsperren](../screenshots/unlock.png) **Entsperren** mit deinem Master-Passwort oder Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: Hashes und Verschlüsselung für Entwickler |

## Browser-Erweiterung

Die OpenPassword-Erweiterung füllt deine Logins, Passkeys und Einmalcodes in **Chrome, Edge, Brave** und anderen Chromium-Browsern aus und speichert neue. Sie arbeitet mit der Desktop-App zusammen: Dein Tresor verlässt nie deinen PC.

| | |
|---|---|
| ![Mit einem Klick anmelden](../chrome-web-store/images/en/1-autofill.png) **Ein Klick zum Anmelden**: Der OpenPassword-Knopf erscheint direkt in Login-Feldern | ![Passwortgenerator](../chrome-web-store/images/en/2-generator.png) **Starke Passwörter** mit dem Generator in der Symbolleiste |
| ![Passkeys](../chrome-web-store/images/en/3-passkeys.png) **Passkeys**: erstellen und ohne Passwort anmelden | ![Popup in der Symbolleiste](../chrome-web-store/images/en/4-popup.png) **Die Logins dieser Website** in der Symbolleiste: ausfüllen oder kopieren |
| ![Speicherabfrage](../chrome-web-store/images/en/5-private.png) **Speichert neue Logins**, wenn du zustimmst, und aktualisiert geänderte Passwörter | |

<a id="install-and-connect-it"></a>

### Installieren und verbinden

1. Installiere die [OpenPassword-App](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) und erstelle deinen Tresor.
2. Öffne in der App **Settings › Browser extension** (Einstellungen › Browser-Erweiterung) und aktiviere **Chrome and Edge integration** (Chrome- und Edge-Integration).
3. Füge die Erweiterung aus dem **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** hinzu. Edge und Brave können sie ebenfalls von dort installieren.
   Bis Google die Prüfung abgeschlossen hat, nutze die Kopie, die mit der App kommt: Klicke auf derselben Einstellungsseite auf **Open folder** (Ordner öffnen), rufe `chrome://extensions` auf, aktiviere den **Entwicklermodus**, wähle **Entpackte Erweiterung laden** und dann diesen Ordner.
4. Klicke auf das OpenPassword-Symbol in der Symbolleiste (anheften kannst du es über das Puzzle-Symbol) und dann auf **Connect** (Verbinden). Die App zeigt einen Code: Wenn er auf beiden Seiten gleich ist, klicke in der App auf **Allow** (Zulassen).

Das war's. Das Symbol zeigt, wie viele Logins du für die aktuelle Website hast, oder ein Schloss 🔒, solange die App gesperrt ist.

### So benutzt du sie

- **Login ausfüllen:** Klicke in ein Feld für Benutzername, E-Mail oder Passwort und drücke den OpenPassword-Knopf darin oder <kbd>Alt</kbd>+<kbd>↓</kbd>, dann wähle das Konto. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> füllt sofort den besten Treffer aus.
- **Zwei-Faktor-Codes:** In einem Feld für Einmalcodes füllt das Menü den aktuellen Code aus; wenn du einen Login ausfüllst, wird auch der Code eingetragen, falls die Seite danach fragt.
- **Neue Konten:** In einem Registrierungsformular schlägt das Menü ein starkes Passwort vor. Wenn du ein Formular mit einem neuen oder geänderten Passwort abschickst, fragt OpenPassword **Save** (Speichern), **Update** (Aktualisieren) oder **Save as new** (Als neu speichern).
- **„Mit Google/Facebook/… anmelden“:** Nachdem du das auf einer Website genutzt hast, bietet OpenPassword an, es sich zu merken. Beim nächsten Mal zeigt das Menü *Sign in with Google* (Mit Google anmelden) und drückt den Knopf der Website für dich.
- **Passkeys:** Wenn eine Website einen Passkey erstellen oder verwenden möchte, bietet OpenPassword an, ihn in deinem Tresor zu speichern oder dich damit anzumelden. *Use another method* (Andere Methode verwenden) übergibt an den Browser.
- **Popup in der Symbolleiste:** die Logins dieser Website (ausfüllen, Benutzername, Passwort oder 2FA-Code kopieren) und der Passwortgenerator. Kopierte Geheimnisse werden automatisch aus der Zwischenablage gelöscht.

### So funktioniert es

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- Die Erweiterung hat **keine eigenen Passwörter** und spricht mit **keinem Server**. Sie fragt die App auf deinem PC über Chrome Native Messaging, über einen Kanal, der Ende-zu-Ende-verschlüsselt und mit dem von dir bestätigten Code gekoppelt ist.
- Logins werden nur auf der Website angeboten, zu der sie gehören (dieselbe registrierbare Domain, `https`-Logins nie auf `http`). Die Adresse der Website kommt vom Browser, nie von der Seite, und die App prüft sie noch einmal.
- Beim Laden einer Seite wird nichts ausgefüllt: erst nach deinem Klick, dem Tastenkürzel oder über das Popup. Die Knöpfe liegen in einem geschlossenen Shadow Root, den Seiten weder lesen noch anklicken können.
- Unter **Settings › Browser extension** (Einstellungen › Browser-Erweiterung) kannst du einem Browser jederzeit den Zugriff entziehen.

Details stehen in [docs/SECURITY.md](../SECURITY.md) und [PRIVACY.md](../../PRIVACY.md).

## Was es kann

- **Tresor.** Einträge jeder Art, benutzerdefinierte Felder, Tags, Favoriten, Archiv, Passwortverlauf, Anhänge bis 25 MB, mehrere Tresore und ein verschlüsseltes tägliches Backup, das sich auch auf ein zweites Laufwerk spiegeln lässt.
- **Browser.** Ein Menü in Login-Feldern, Ausfüllen per Tastatur (<kbd>Alt</kbd>+<kbd>↓</kbd>), Nachfragen zum Speichern und Aktualisieren, zweistufige Anmeldungen, ein Generator für Registrierungsformulare, Einmalcodes, Passkeys und ein Badge mit den Logins für die aktuelle Website. Die Erweiterung spricht ausschließlich mit der App auf deinem eigenen PC.
- **Entsperren.** Master-Passwort plus Secret Key, Windows Hello, automatische Sperre bei Inaktivität, bei <kbd>Win</kbd>+<kbd>L</kbd>, im Energiesparmodus und (optional) beim Minimieren. Kopierte Geheimnisse landen nicht im Zwischenablageverlauf und werden automatisch gelöscht.
- **Teilen.** Kontaktkarten mit einem Sicherheitscode zum persönlichen Abgleich, `.opshare`-Pakete mit optionalem Ablaufdatum und Gruppen mit Mitgliedern, die „bearbeiten dürfen“ oder „nur lesen“. Wird jemand entfernt, ändert sich der Schlüssel der Gruppe.
- **Synchronisierung.** Zwischen deinen Geräten im selben Netzwerk, Ende-zu-Ende-verschlüsselt und ganz ohne Server; Wiederherstellung von jedem synchronisierten Gerät aus.
- **Watchtower.** Eine Sicherheitsbewertung, Leak-Prüfungen, die deine Passwörter nie übertragen, kompromittierte Websites, Abdeckung mit 2FA und Passkeys sowie eine optionale tägliche Prüfung.
- **Reisemodus.** Markiere die Tresore, mit denen du sicher reisen kannst; der Rest verlässt den PC, bis du zurück bist.
- **Entwickler.** SSH-Agent (Schlüssel verlassen den Tresor nie, jedes Terminal wird in der App freigegeben), `opw read`, `opw run`, `opw inject`, `op://`-Referenzen aus 1Password und PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Entwicklerwerkzeuge in 30 Sekunden</b></summary>

Aktiviere sie unter **Settings › Developer** (Einstellungen › Entwickler). Wenn ein Terminal zum ersten Mal ein Geheimnis anfordert, bittet OpenPassword dich um Erlaubnis.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Sicherheit

- **Argon2id** (256 MiB) macht aus deinem Master-Passwort und dem **Secret Key** den Schlüssel, der dein Konto öffnet; der Secret Key wird auf deinem PC erzeugt und in der Windows-Anmeldeinformationsverwaltung sowie in deinem druckbaren Emergency Kit (Notfall-Kit) aufbewahrt.
- Jeder Datensatz wird mit **XChaCha20-Poly1305** verschlüsselt und an seinen Platz gebunden, sodass Datensätze nicht unbemerkt vertauscht oder zurückgesetzt werden können; ein Integritätsmanifest erkennt Dateien, die außerhalb der App bearbeitet wurden.
- Das Fenster läuft unter einer strengen Content-Security-Policy, ohne Netzwerkzugriff und ohne Zugriff auf Dateien; Schlüssel werden aus dem Speicher gelöscht, sobald der Tresor gesperrt wird.
- Teilen, Gruppen und Synchronisierung sind **Ende-zu-Ende-verschlüsselt** und signiert. Wer die Dateien speichert (ein Cloud-Ordner, dein Netzwerk), sieht nur Chiffretext.

Das gesamte Design, einschließlich dessen, wovor OpenPassword dich nicht schützen kann, steht in [docs/SECURITY.md](../SECURITY.md).

## Installation

**Installer:** Lade [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) herunter und führe die Datei aus. Sie installiert nur für deinen Benutzer, fragt daher nicht nach Administratorrechten und fügt OpenPassword dem Startmenü hinzu. Entfernen lässt sich die App wie jede andere unter **Einstellungen → Apps**. Für die Verteilung in Unternehmen gibt es außerdem ein [MSI-Paket](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Beim ersten Öffnen erstellt OpenPassword deinen Tresor und deinen **Secret Key**. Drucke oder speichere das Emergency Kit: Ohne Master-Passwort und Secret Key kann niemand, nicht einmal du, den Tresor öffnen.

**Browser-Erweiterung:** siehe [Installieren und verbinden](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj) oder die Kopie, die mit der App kommt.

Benötigt wird Windows 10 oder 11 (64 Bit) mit der WebView2-Laufzeit, die beide bereits mitbringen. Der Tresor liegt in `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Aus dem Quellcode bauen

Du brauchst [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 oder neuer und die Visual Studio C++-Buildtools.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Die Browser-Tests steuern ein echtes Chrome gegen eine Testkopie der App: siehe [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Projektstruktur</b></summary>

| Ordner | Inhalt |
|---|---|
| `crates/op-core` | Verschlüsselung, die Tresordatei, Sync-Datensätze, Teilen, Gruppen, Reisemodus, Passkeys, SSH, Importe, TOTP und der Generator, mit Tests |
| `crates/op-1password` | Direkter Import aus einem 1Password-Konto |
| `apps/desktop/src-tauri` | Die Rust-Seite der App: Befehle, Windows Hello, Schlüsselbund, Zwischenablage, automatische Sperre, LAN-Synchronisierung, Browser-Brücke, SSH-Agent, CLI-Server |
| `apps/desktop/src` | Die Oberfläche (React + TypeScript) |
| `apps/extension` | Die Chrome/Edge-Erweiterung (Manifest V3, reines JavaScript, kein Build-Schritt) |
| `apps/cli` | Das Kommandozeilenwerkzeug `opw` |
| `tools` | End-to-End-Tests für Browser und Entwicklerwerkzeuge sowie ein Exporter für den alten OpenPassword-Server |

</details>

## Roadmap

- [ ] Synchronisierung über einen Cloud-Ordner zwischen deinen eigenen Geräten
- [ ] Selbst gehosteter Zero-Knowledge-Sync-Server
- [ ] Apps für Android und iOS
- [x] Erweiterung im Chrome Web Store (in Prüfung)
- [ ] Edge-Add-ons und Firefox
- [ ] Builds für macOS und Linux
- [ ] Notfallzugriff
- [ ] Codesignierte Versionen und automatische Updates

## Mitwirken

Fehlerberichte, Ideen und Pull-Requests sind willkommen: siehe [CONTRIBUTING.md](../../CONTRIBUTING.md). Sicherheitsprobleme melde bitte vertraulich, wie in [SECURITY.md](../../SECURITY.md) beschrieben.

## Datenschutz

OpenPassword hat keine Telemetrie und kein Konto. Online geht die App nur für Dinge, die du sehen und abschalten kannst: Website-Symbole, die Prüfung auf geleakte Passwörter (nur die ersten 5 Zeichen eines Hashes verlassen deinen PC), die öffentliche Liste geleakter Websites und, falls aktiviert, die Prüfung offengelegter E-Mail-Adressen. Siehe die [Datenschutzerklärung](../../PRIVACY.md).

## Lizenz

[MIT](../../LICENSE) © DemiLexor · entwickelt von CloudBird Technologies. Name, Logo und Symbol von OpenPassword befinden sich in [`docs/brand/`](../brand).
