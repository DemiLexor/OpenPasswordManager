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
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <b>Svenska</b> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: en lokal lösenordshanterare med öppen källkod" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Dina lösenord, på din dator. Krypterade, öppen källkod, inget konto och ingen prenumeration.</b><br>
  Lösenord, engångskoder, passkeys, kort, anteckningar och SSH-nycklar i ett och samma valv som aldrig lämnar din dator om du inte vill.<br>
  Skrivet i Rust. Fyller i åt dig i webbläsaren, låses upp med Windows Hello och delar säkert med familjen eller teamet.
</p>

<p align="center"><sub>Utvecklat av <b>CloudBird Technologies</b> · underhålls av <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 hemligheter</h3>huvudlösenord + 128-bitars Secret Key<br><sub>en stulen valvfil är värdelös utan båda</sub></td>
    <td align="center" width="25%"><h3>100 %</h3>krypterat på disken<br><sub>även titlar, webbadresser, taggar och valvnamn</sub></td>
    <td align="center" width="25%"><h3>0</h3>servrar eller konton behövs<br><sub>synkroniseringen är end-to-end-krypterad</sub></td>
    <td align="center" width="25%"><h3>79</h3>end-to-end-tester<br><sub>i riktig Chrome och riktiga terminaler</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Senaste versionen" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Nedladdningar" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 och 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Skrivet i Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT-licens" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Ladda ned för Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI-paket" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Bygg från källkod" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Ett installationsprogram för Windows 10 och 11, inga administratörsrättigheter krävs. MSI-paketet är till för IT-avdelningar som distribuerar programvara.</sub>
</p>

> [!NOTE]
> **Appen finns på engelska och spanska** (Settings › General › Language); den här sidan finns på 24 språk.
> Windows SmartScreen kan första gången visa "Windows protected your PC" (Windows skyddade datorn), eftersom appen ännu inte är kodsignerad: klicka
> på **Mer information** och sedan på **Kör ändå**.

## Nytt i 0.1.0

Den första offentliga versionen:

- **Ett krypterat valv på din dator**: inloggningar, engångskoder (TOTP), passkeys, kreditkort, bankkonton, identiteter, säkra anteckningar, wifi, servrar, SSH-nycklar och bifogade filer, i så många valv du vill.
- **Webbläsartillägg** för Chrome och Edge: fyller i inloggningar och engångskoder från en meny i fältet, erbjuder att spara eller uppdatera lösenord, genererar starka lösenord och **skapar och använder passkeys**.
- **Windows Hello**: lås upp med ansikte, fingeravtryck eller PIN-kod, med en nyckel som finns i datorns TPM-krets.
- **Delning**: skicka objekt till vem som helst med en kod, eller förseglade till en kontakt, och skapa **grupper** (familj, jobb, vänner) som hålls synkroniserade via en mapp du redan delar (OneDrive, Google Drive, Dropbox…).
- **Watchtower**: svaga, återanvända och gamla lösenord, läckta lösenord (kontrollerade med k-anonymitet), komprometterade webbplatser och exponerade e-postadresser.
- **Reseläge**: valv du inte behöver på resan tas bort från datorn och kommer tillbaka med en engångskod.
- **Utvecklarverktyg**: en SSH-agent för Git och OpenSSH, och kommandoradsverktyget `opw` för att använda hemligheter i skript utan att skriva ned dem.
- **Import** från 1Password (även direkt från ditt konto), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass och LastPass.

Hela listan finns i [CHANGELOG.md](../../CHANGELOG.md).

## Skärmbilder

| | |
|---|---|
| ![Huvudfönster](../screenshots/main.png) **Alla dina objekt** med sökning, favoriter och taggar | ![Mörkt läge](../screenshots/dark.png) **Mörkt läge**, engångskoder och passkeys |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: säkerhetspoäng och upptäckt av dataläckor | ![Delning](../screenshots/sharing.png) **Delning**: kontakter och familje- eller jobbgrupper |
| ![Nytt objekt](../screenshots/new-item.png) **Nytt objekt** med lösenordsgeneratorn | ![Inställningar](../screenshots/settings.png) **Inställningar**: säkerhet, synkronisering, webbläsare, utvecklare |
| ![Lås upp](../screenshots/unlock.png) **Lås upp** med ditt huvudlösenord eller Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hashar och kryptering för utvecklare |

## Vad den gör

- **Valv.** Objekt av alla slag, egna fält, taggar, favoriter, arkiv, lösenordshistorik, bilagor på upp till 25 MB, flera valv och en krypterad daglig säkerhetskopia som även kan speglas till en andra disk.
- **Webbläsare.** En meny i inloggningsfälten, ifyllning med tangentbordet (<kbd>Alt</kbd>+<kbd>↓</kbd>), frågor om att spara och uppdatera, inloggning i två steg, en generator för registreringsformulär, engångskoder, passkeys och en bricka med inloggningarna för den aktuella webbplatsen. Den pratar bara med appen på din egen dator.
- **Upplåsning.** Huvudlösenord plus Secret Key, Windows Hello, automatisk låsning vid inaktivitet, vid <kbd>Win</kbd>+<kbd>L</kbd>, vid viloläge och (om du vill) vid minimering. Kopierade hemligheter hålls utanför urklippshistoriken och rensas automatiskt.
- **Delning.** Kontaktkort med en säkerhetskod att jämföra öga mot öga, `.opshare`-paket som kan upphöra att gälla och grupper med medlemmar som "kan redigera" eller har "endast läsbehörighet". Tar du bort någon byts gruppens nyckel ut.
- **Synkronisering.** Mellan dina enheter i samma nätverk, end-to-end-krypterad och utan någon server; återställning från vilken synkroniserad enhet som helst.
- **Watchtower.** En säkerhetspoäng, läckkontroller som aldrig skickar dina lösenord, komprometterade webbplatser, täckning för 2FA och passkeys samt en valfri daglig kontroll.
- **Reseläge.** Markera de valv som är säkra att resa med; resten lämnar datorn tills du är tillbaka.
- **Utvecklare.** SSH-agent (nycklarna lämnar aldrig valvet, varje terminal godkänns i appen), `opw read`, `opw run`, `opw inject`, `op://`-referenser från 1Password samt PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Utvecklarverktyg på 30 sekunder</b></summary>

Slå på dem under **Settings › Developer** (Inställningar › Utvecklare). Första gången en terminal ber om en hemlighet frågar OpenPassword om du vill tillåta det.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Säkerhet

- **Argon2id** (256 MiB) gör om ditt huvudlösenord och din **Secret Key** (hemliga nyckel) till nyckeln som öppnar ditt konto; Secret Key skapas på din dator och förvaras i Windows Autentiseringshanteraren och i ditt utskrivbara Emergency Kit (nödpaket).
- Varje post krypteras med **XChaCha20-Poly1305** och binds till sin plats, så att poster inte kan bytas ut eller rullas tillbaka obemärkt; ett integritetsmanifest upptäcker filer som redigerats utanför appen.
- Fönstret körs under en strikt Content-Security-Policy, utan nätverksåtkomst och utan åtkomst till filer; nycklarna raderas från minnet när valvet låses.
- Delning, grupper och synkronisering är **end-to-end-krypterade** och signerade. Den som lagrar filerna (en molnmapp, ditt nätverk) ser bara krypterad text.

Hela designen, inklusive vad OpenPassword inte kan skydda dig mot, finns i [docs/SECURITY.md](../SECURITY.md).

## Installation

**Installationsprogram:** ladda ned [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) och kör det. Det installeras bara för din användare, så det ber inte om administratörsrättigheter, och lägger till OpenPassword i Start-menyn. Ta bort det via **Inställningar → Appar** som vilken app som helst. För distribution i företag finns även ett [MSI-paket](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Första gången du öppnar det skapar OpenPassword ditt valv och din **Secret Key**. Skriv ut eller spara ditt Emergency Kit: utan huvudlösenordet och din Secret Key kan ingen, inte ens du, öppna valvet.

**Webbläsartillägg:** under **Settings › Browser extension** (Inställningar › Webbläsartillägg) slår du på *Chrome and Edge integration* och trycker på *Open folder* (Öppna mapp). Gå till `chrome://extensions` (eller `edge://extensions`), slå på **Utvecklarläge**, välj **Läs in okomprimerat tillägg** och välj den mappen. Klicka sedan på OpenPassword-ikonen i verktygsfältet, tryck på **Connect** (Anslut) och kontrollera att koden stämmer med den i appen.

Det kräver Windows 10 eller 11 (64-bitars) med WebView2-körningen, som båda redan har. Valvet ligger i `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Bygg från källkod

Du behöver [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 eller senare och byggverktygen för Visual Studio C++.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Webbläsartesterna styr en riktig Chrome mot en testkopia av appen: se [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Projektstruktur</b></summary>

| Mapp | Vad den innehåller |
|---|---|
| `crates/op-core` | Kryptering, valvfilen, synkroniseringsposter, delning, grupper, Reseläge, passkeys, SSH, import, TOTP och generatorn, med tester |
| `crates/op-1password` | Direktimport från ett 1Password-konto |
| `apps/desktop/src-tauri` | Appens Rust-del: kommandon, Windows Hello, nyckelring, urklipp, automatisk låsning, LAN-synkronisering, webbläsarbrygga, SSH-agent, CLI-server |
| `apps/desktop/src` | Gränssnittet (React + TypeScript) |
| `apps/extension` | Tillägget för Chrome/Edge (Manifest V3, ren JavaScript, inget byggsteg) |
| `apps/cli` | Kommandoradsverktyget `opw` |
| `tools` | End-to-end-tester för webbläsaren och utvecklarverktygen, och en exportör för den gamla OpenPassword-servern |

</details>

## Färdplan

- [ ] Synkronisering via en molnmapp mellan dina egna enheter
- [ ] Egenhostad synkroniseringsserver med nollkunskap (zero-knowledge)
- [ ] Appar för Android och iOS
- [ ] Tillägget i Chrome Web Store och Edge-tillägg; Firefox
- [ ] Versioner för macOS och Linux
- [ ] Nödåtkomst
- [ ] Kodsignerade versioner och automatiska uppdateringar

## Bidra

Felrapporter, idéer och pull requests är välkomna: se [CONTRIBUTING.md](../../CONTRIBUTING.md). Rapportera säkerhetsproblem privat enligt beskrivningen i [SECURITY.md](../../SECURITY.md).

## Integritet

OpenPassword har ingen telemetri och inget konto. Den går bara ut på nätet för sådant du kan se och stänga av: webbplatsikoner, kontrollen av läckta lösenord (bara de första 5 tecknen av en hash lämnar din dator), den offentliga listan över komprometterade webbplatser och, om du slår på den, kontrollen av exponerade e-postadresser. Se [integritetspolicyn](../../PRIVACY.md).

## Licens

[MIT](../../LICENSE) © DemiLexor · utvecklat av CloudBird Technologies. Namnet, logotypen och ikonen för OpenPassword finns i [`docs/brand/`](../brand).
