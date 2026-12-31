<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.pl.md">Polski</a> ·
  <b>Nederlands</b> ·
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

<img alt="OpenPassword: een lokale, open-source wachtwoordmanager" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Je wachtwoorden, op je eigen computer. Versleuteld, open source, zonder account en zonder abonnement.</b><br>
  Wachtwoorden, eenmalige codes, passkeys, kaarten, notities en SSH-sleutels in één kluis die je pc nooit verlaat, tenzij jij dat wilt.<br>
  Geschreven in Rust. Vult in je browser in, ontgrendelt met Windows Hello en deelt veilig met je gezin of team.
</p>

<p align="center"><sub>Ontwikkeld door <b>CloudBird Technologies</b> · onderhouden door <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 geheimen</h3>hoofdwachtwoord + 128-bits Secret Key<br><sub>een gestolen kluisbestand is zonder beide waardeloos</sub></td>
    <td align="center" width="25%"><h3>100%</h3>versleuteld op schijf<br><sub>ook titels, URL's, tags en kluisnamen</sub></td>
    <td align="center" width="25%"><h3>0</h3>servers of accounts nodig<br><sub>synchronisatie is end-to-end versleuteld</sub></td>
    <td align="center" width="25%"><h3>90</h3>end-to-endtests<br><sub>in echte Chrome en echte terminals</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Nieuwste versie" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 en 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Geschreven in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT-licentie" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Downloaden voor Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI-pakket" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Chrome-extensie" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Zelf bouwen vanaf de broncode" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Een installatieprogramma voor Windows 10 en 11, zonder beheerdersrechten. Het MSI-pakket is bedoeld voor IT-afdelingen die software uitrollen.<br>De Chrome-extensie werkt in Chrome, Edge, Brave en andere Chromium-browsers; de vermelding in de store wordt nog door Google beoordeeld.</sub>
</p>

> [!NOTE]
> **De app is beschikbaar in het Engels en Spaans** (Settings › General › Language); deze pagina is beschikbaar in 24 talen.
> Windows SmartScreen kan de eerste keer "Windows protected your PC" (Uw pc is beschermd door Windows) melden, omdat de app nog geen codehandtekening heeft: klik
> op **Meer info** en daarna op **Toch uitvoeren**.

## Nieuw in 0.2.0

- **De browserextensie is onderweg naar de [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (in beoordeling bij Google), met een nieuw uiterlijk en overal het OpenPassword-pictogram.
- **Wachtwoordgenerator in de extensie**: willekeurig wachtwoord of pincode, lengte, cijfers en symbolen, een sterktebalk en **Fill** (Invullen) om het meteen in de pagina te zetten.
- **Vult ook losse e-mail- en gebruikersnaamvelden in**: de eerste stap van een aanmelding, pagina's om je wachtwoord te herstellen en velden die alleen aan hun label te herkennen zijn.
- **Slaat nieuwe accounts op bij moderne sites** die met JavaScript registreren of aanmelden; bij een gewijzigd wachtwoord krijg je **Update** (Bijwerken) of **Save as new** (Opslaan als nieuw).
- **"Inloggen met Google, Facebook, Apple, Microsoft, GitHub…"**: OpenPassword onthoudt de sites waar je dat gebruikt en drukt die knop voor je in.
- Een onderdeel **About** (Over) in de instellingen, en CloudBird Technologies als uitgever.

0.1.0 was de eerste openbare release: een versleutelde kluis op je pc, Windows Hello, delen en groepen, Watchtower, Reismodus, ontwikkelaarstools en importeren uit 1Password, Bitwarden, browsers, KeePass en LastPass.

De volledige lijst staat in [CHANGELOG.md](../../CHANGELOG.md).

## Schermafbeeldingen

| | |
|---|---|
| ![Hoofdvenster](../screenshots/main.png) **Al je items** met zoeken, favorieten en tags | ![Donkere modus](../screenshots/dark.png) **Donkere modus**, eenmalige codes en passkeys |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: beveiligingsscore en lekdetectie | ![Delen](../screenshots/sharing.png) **Delen**: contactpersonen en gezins- of werkgroepen |
| ![Nieuw item](../screenshots/new-item.png) **Nieuw item** met de wachtwoordgenerator | ![Instellingen](../screenshots/settings.png) **Instellingen**: beveiliging, synchronisatie, browser, ontwikkelaar |
| ![Ontgrendelen](../screenshots/unlock.png) **Ontgrendelen** met je hoofdwachtwoord of Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hashes en versleuteling voor ontwikkelaars |

## Browserextensie

De OpenPassword-extensie vult je logins, passkeys en eenmalige codes in in **Chrome, Edge, Brave** en andere Chromium-browsers, en slaat nieuwe op. Hij werkt samen met de desktop-app: je kluis verlaat je pc nooit.

| | |
|---|---|
| ![Inloggen met één klik](../chrome-web-store/images/en/1-autofill.png) **Eén klik om in te loggen**: de OpenPassword-knop verschijnt in loginvelden | ![Wachtwoordgenerator](../chrome-web-store/images/en/2-generator.png) **Sterke wachtwoorden** met de generator in de werkbalk |
| ![Passkeys](../chrome-web-store/images/en/3-passkeys.png) **Passkeys**: maak ze aan en log in zonder wachtwoord | ![Werkbalkpop-up](../chrome-web-store/images/en/4-popup.png) **De logins voor deze site** in de werkbalk: invullen of kopiëren |
| ![Melding om op te slaan](../chrome-web-store/images/en/5-private.png) **Slaat nieuwe logins op** als je dat goedvindt, en werkt gewijzigde wachtwoorden bij | |

<a id="install-and-connect-it"></a>

### Installeren en verbinden

1. Installeer de [OpenPassword-app](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) en maak je kluis aan.
2. Open in de app **Settings › Browser extension** (Instellingen › Browserextensie) en zet **Chrome and Edge integration** aan.
3. Voeg de extensie toe vanuit de **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge en Brave kunnen hem daar ook installeren.
   Tot Google de beoordeling heeft afgerond, gebruik je de kopie die bij de app zit: druk op **Open folder** (Map openen) op diezelfde instellingenpagina, ga naar `chrome://extensions`, zet de **Ontwikkelaarsmodus** aan, kies **Uitgepakte extensie laden** en selecteer de map.
4. Klik op het OpenPassword-pictogram in de werkbalk (zet het vast met het puzzelstukje) en druk op **Connect** (Verbinden). De app toont een code: als die in beide hetzelfde is, druk je in de app op **Allow** (Toestaan).

Klaar. Het pictogram toont hoeveel logins je hebt voor de site waar je bent, of een hangslot 🔒 zolang de app vergrendeld is.

### Gebruiken

- **Een login invullen:** klik in een veld voor gebruikersnaam, e-mail of wachtwoord en druk op de OpenPassword-knop erin, of druk op <kbd>Alt</kbd>+<kbd>↓</kbd>, en kies het account. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> vult meteen de beste overeenkomst in.
- **Tweestapscodes:** in een veld voor een eenmalige code vult het menu de huidige code in; als je een login invult, wordt de code ook ingevuld als de pagina erom vraagt.
- **Nieuwe accounts:** in een registratieformulier stelt het menu een sterk wachtwoord voor. Als je een formulier verstuurt met een nieuw of gewijzigd wachtwoord, vraagt OpenPassword **Save** (Opslaan), **Update** (Bijwerken) of **Save as new** (Opslaan als nieuw).
- **"Inloggen met Google/Facebook/…":** nadat je het op een site hebt gebruikt, biedt OpenPassword aan dat te onthouden. De volgende keer toont het menu *Sign in with Google* en drukt het de knop van de site voor je in.
- **Passkeys:** als een site vraagt een passkey te maken of te gebruiken, biedt OpenPassword aan hem in je kluis op te slaan of je ermee aan te melden. *Use another method* (Andere methode gebruiken) geeft het door aan de browser.
- **Werkbalkpop-up:** de logins voor deze site (invullen, gebruikersnaam, wachtwoord of 2FA-code kopiëren) en de wachtwoordgenerator. Gekopieerde geheimen worden automatisch van het klembord gewist.

### Hoe het werkt

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- De extensie heeft **geen eigen wachtwoorden** en praat met **geen enkele server**. Hij vraagt het aan de app op je pc, via Chrome native messaging, over een kanaal dat end-to-end versleuteld is en gekoppeld met de code die je hebt bevestigd.
- Logins worden alleen aangeboden op de site waar ze bij horen (hetzelfde registreerbare domein; `https`-logins nooit op `http`). Het adres van de site komt van de browser, nooit van de pagina, en de app controleert het nog een keer.
- Er wordt niets ingevuld als een pagina laadt: alleen na je klik, de sneltoets of de pop-up. De knoppen zitten in een gesloten shadow root die pagina's niet kunnen lezen of aanklikken.
- Trek een browser op elk moment in via **Settings › Browser extension**.

Details staan in [docs/SECURITY.md](../SECURITY.md) en [PRIVACY.md](../../PRIVACY.md).

## Wat het doet

- **Kluis.** Items van elk type, aangepaste velden, tags, favorieten, archief, wachtwoordgeschiedenis, bijlagen tot 25 MB, meerdere kluizen en een versleutelde dagelijkse back-up die ook naar een tweede schijf kan worden gespiegeld.
- **Browser.** Een menu in loginvelden, invullen met het toetsenbord (<kbd>Alt</kbd>+<kbd>↓</kbd>), meldingen om op te slaan en bij te werken, aanmelden in twee stappen, een generator voor registratieformulieren, eenmalige codes, passkeys en een badge met de logins voor de huidige site. Hij praat alleen met de app op je eigen pc.
- **Ontgrendelen.** Hoofdwachtwoord plus Secret Key, Windows Hello, automatisch vergrendelen bij inactiviteit, bij <kbd>Win</kbd>+<kbd>L</kbd>, bij slaapstand en (optioneel) bij minimaliseren. Gekopieerde geheimen blijven buiten de klembordgeschiedenis en worden automatisch gewist.
- **Delen.** Contactkaarten met een veiligheidscode om persoonlijk te vergelijken, `.opshare`-pakketten die kunnen verlopen, en groepen met leden die "mogen bewerken" of "alleen lezen". Als je iemand verwijdert, verandert de sleutel van de groep.
- **Synchronisatie.** Tussen je apparaten op hetzelfde netwerk, end-to-end versleuteld en zonder server; herstel vanaf elk gesynchroniseerd apparaat.
- **Watchtower.** Een beveiligingsscore, lekcontroles die je wachtwoorden nooit versturen, gehackte websites, dekking van 2FA en passkeys, en een optionele dagelijkse controle.
- **Reismodus.** Markeer de kluizen die veilig mee op reis kunnen; de rest verlaat de pc tot je terug bent.
- **Ontwikkelaars.** SSH-agent (sleutels verlaten de kluis nooit, elke terminal wordt in de app goedgekeurd), `opw read`, `opw run`, `opw inject`, `op://`-verwijzingen uit 1Password en PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Ontwikkelaarstools in 30 seconden</b></summary>

Zet ze aan via **Settings › Developer** (Instellingen › Ontwikkelaar). De eerste keer dat een terminal om een geheim vraagt, vraagt OpenPassword je om toestemming.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Beveiliging

- **Argon2id** (256 MiB) maakt van je hoofdwachtwoord en de **Secret Key** (geheime sleutel) de sleutel die je account opent; de Secret Key wordt op je pc aangemaakt en bewaard in Windows Referentiebeheer en in je afdrukbare Emergency Kit (noodpakket).
- Elk record wordt versleuteld met **XChaCha20-Poly1305** en aan zijn plaats gebonden, zodat records niet ongemerkt kunnen worden verwisseld of teruggedraaid; een integriteitsmanifest betrapt bestanden die buiten de app zijn bewerkt.
- Het venster draait onder een strikte Content-Security-Policy, zonder netwerktoegang en zonder toegang tot bestanden; sleutels worden uit het geheugen gewist zodra de kluis vergrendelt.
- Delen, groepen en synchronisatie zijn **end-to-end versleuteld** en ondertekend. Wie de bestanden opslaat (een cloudmap, je netwerk) ziet alleen versleutelde gegevens.

Het volledige ontwerp, inclusief waartegen OpenPassword je niet kan beschermen, staat in [docs/SECURITY.md](../SECURITY.md).

## Installeren

**Installatieprogramma:** download [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) en voer het uit. Het installeert alleen voor jouw gebruiker, vraagt dus geen beheerdersrechten, en zet OpenPassword in het menu Start. Verwijder het via **Instellingen → Apps**, net als elke andere app. Voor uitrol binnen bedrijven is er ook een [MSI-pakket](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

De eerste keer dat je het opent, maakt OpenPassword je kluis en je **Secret Key** aan. Druk de Emergency Kit af of sla hem op: zonder het hoofdwachtwoord en de Secret Key kan niemand, zelfs jij niet, de kluis openen.

**Browserextensie:** zie [Installeren en verbinden](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), of de kopie die bij de app zit.

Je hebt Windows 10 of 11 (64-bits) nodig met de WebView2-runtime, die beide al bevatten. De kluis staat in `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Zelf bouwen vanaf de broncode

Je hebt [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 of nieuwer en de Visual Studio C++-buildtools nodig.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

De browsertests besturen een echte Chrome tegen een testkopie van de app: zie [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Projectindeling</b></summary>

| Map | Wat erin zit |
|---|---|
| `crates/op-core` | Versleuteling, het kluisbestand, synchronisatierecords, delen, groepen, Reismodus, passkeys, SSH, importeren, TOTP en de generator, met tests |
| `crates/op-1password` | Rechtstreeks importeren vanuit een 1Password-account |
| `apps/desktop/src-tauri` | De Rust-kant van de app: opdrachten, Windows Hello, sleutelhanger, klembord, automatisch vergrendelen, LAN-synchronisatie, browserbrug, SSH-agent, CLI-server |
| `apps/desktop/src` | De interface (React + TypeScript) |
| `apps/extension` | De Chrome/Edge-extensie (Manifest V3, gewoon JavaScript, geen buildstap) |
| `apps/cli` | De opdrachtregeltool `opw` |
| `tools` | End-to-endtests voor de browser en de ontwikkelaarstools, en een exporttool voor de oude OpenPassword-server |

</details>

## Roadmap

- [ ] Synchronisatie via een cloudmap tussen je eigen apparaten
- [ ] Zelf gehoste zero-knowledge-synchronisatieserver
- [ ] Apps voor Android en iOS
- [x] Extensie in de Chrome Web Store (in beoordeling)
- [ ] Edge Add-ons en Firefox
- [ ] Versies voor macOS en Linux
- [ ] Noodtoegang
- [ ] Releases met codehandtekening en automatische updates

## Bijdragen

Bugmeldingen, ideeën en pull requests zijn welkom: zie [CONTRIBUTING.md](../../CONTRIBUTING.md). Meld beveiligingsproblemen alsjeblieft privé, zoals beschreven in [SECURITY.md](../../SECURITY.md).

## Privacy

OpenPassword heeft geen telemetrie en geen account. Het gaat alleen online voor dingen die je kunt zien en uitzetten: websitepictogrammen, de controle op gelekte wachtwoorden (alleen de eerste 5 tekens van een hash verlaten je pc), de openbare lijst met gehackte websites en, als je die aanzet, de controle op gelekte e-mailadressen. Zie het [privacybeleid](../../PRIVACY.md).

## Licentie

[MIT](../../LICENSE) © DemiLexor · ontwikkeld door CloudBird Technologies. De naam, het logo en het pictogram van OpenPassword staan in [`docs/brand/`](../brand).
