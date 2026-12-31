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
    <td align="center" width="25%"><h3>90</h3>end-to-end-tester<br><sub>i riktig Chrome och riktiga terminaler</sub></td>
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
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Chrome-tillägg" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Bygg från källkod" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Ett installationsprogram för Windows 10 och 11, inga administratörsrättigheter krävs. MSI-paketet är till för IT-avdelningar som distribuerar programvara.<br>Chrome-tillägget fungerar i Chrome, Edge, Brave och andra Chromium-webbläsare; sidan i butiken granskas fortfarande av Google.</sub>
</p>

> [!NOTE]
> **Appen finns på engelska och spanska** (Settings › General › Language); den här sidan finns på 24 språk.
> Windows SmartScreen kan första gången visa "Windows protected your PC" (Windows skyddade datorn), eftersom appen ännu inte är kodsignerad: klicka
> på **Mer information** och sedan på **Kör ändå**.

## Nytt i 0.2.0

- **Webbläsartillägget är på väg till [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (granskas av Google), med ett nytt utseende och OpenPassword-ikonen överallt.
- **Lösenordsgenerator i tillägget**: slumpat lösenord eller PIN-kod, längd, siffror och symboler, en styrkemätare och **Fill** (Fyll i) för att sätta in det direkt på sidan.
- **Fyller även i ensamma fält för e-post och användarnamn**: första steget i en inloggning, sidor för återställning av lösenord och fält som bara känns igen på sin etikett.
- **Sparar nya konton på moderna webbplatser** som registrerar eller loggar in med JavaScript; ett ändrat lösenord ger valen **Update** (Uppdatera) eller **Save as new** (Spara som nytt).
- **"Logga in med Google, Facebook, Apple, Microsoft, GitHub…"**: OpenPassword kommer ihåg webbplatserna där du använder det och trycker på den knappen åt dig.
- En **About**-del (Om) i inställningarna, och CloudBird Technologies som utgivare.

0.1.0 var den första offentliga versionen: ett krypterat valv på din dator, Windows Hello, delning och grupper, Watchtower, Reseläge, utvecklarverktyg och import från 1Password, Bitwarden, webbläsare, KeePass och LastPass.

Hela listan finns i [CHANGELOG.md](../../CHANGELOG.md).

## Skärmbilder

| | |
|---|---|
| ![Huvudfönster](../screenshots/main.png) **Alla dina objekt** med sökning, favoriter och taggar | ![Mörkt läge](../screenshots/dark.png) **Mörkt läge**, engångskoder och passkeys |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: säkerhetspoäng och upptäckt av dataläckor | ![Delning](../screenshots/sharing.png) **Delning**: kontakter och familje- eller jobbgrupper |
| ![Nytt objekt](../screenshots/new-item.png) **Nytt objekt** med lösenordsgeneratorn | ![Inställningar](../screenshots/settings.png) **Inställningar**: säkerhet, synkronisering, webbläsare, utvecklare |
| ![Lås upp](../screenshots/unlock.png) **Lås upp** med ditt huvudlösenord eller Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hashar och kryptering för utvecklare |

## Webbläsartillägg

OpenPassword-tillägget fyller i dina inloggningar, passkeys och engångskoder i **Chrome, Edge, Brave** och andra Chromium-webbläsare, och sparar nya. Det arbetar tillsammans med skrivbordsappen: ditt valv lämnar aldrig din dator.

| | |
|---|---|
| ![Logga in med ett klick](../chrome-web-store/images/en/1-autofill.png) **Ett klick för att logga in**: OpenPassword-knappen visas i inloggningsfälten | ![Lösenordsgenerator](../chrome-web-store/images/en/2-generator.png) **Starka lösenord** med generatorn i verktygsfältet |
| ![Passkeys](../chrome-web-store/images/en/3-passkeys.png) **Passkeys**: skapa dem och logga in utan lösenord | ![Popup i verktygsfältet](../chrome-web-store/images/en/4-popup.png) **Den här webbplatsens inloggningar** i verktygsfältet: fyll i eller kopiera |
| ![Fråga om att spara](../chrome-web-store/images/en/5-private.png) **Sparar nya inloggningar** när du godkänner, och uppdaterar ändrade lösenord | |

<a id="install-and-connect-it"></a>

### Installera och anslut

1. Installera [OpenPassword-appen](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) och skapa ditt valv.
2. Öppna **Settings › Browser extension** (Inställningar › Webbläsartillägg) i appen och slå på **Chrome and Edge integration**.
3. Lägg till tillägget från **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge och Brave kan också installera det därifrån.
   Tills Google har granskat klart använder du kopian som följer med appen: tryck på **Open folder** (Öppna mapp) på samma inställningssida, gå till `chrome://extensions`, slå på **Utvecklarläge**, välj **Läs in okomprimerat tillägg** och välj mappen.
4. Klicka på OpenPassword-ikonen i verktygsfältet (fäst den med pusselikonen) och tryck på **Connect** (Anslut). Appen visar en kod: om den är densamma på båda ställena trycker du på **Allow** (Tillåt) i appen.

Klart. Ikonen visar hur många inloggningar du har för webbplatsen du är på, eller ett hänglås 🔒 medan appen är låst.

### Använda det

- **Fyll i en inloggning:** klicka i ett fält för användarnamn, e-post eller lösenord och tryck på OpenPassword-knappen i det, eller tryck på <kbd>Alt</kbd>+<kbd>↓</kbd>, och välj sedan kontot. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> fyller i den bästa träffen direkt.
- **Tvåfaktorskoder:** i ett fält för engångskod fyller menyn i den aktuella koden; när du fyller i en inloggning fylls koden också i om sidan ber om den.
- **Nya konton:** i ett registreringsformulär föreslår menyn ett starkt lösenord. När du skickar ett formulär med ett nytt eller ändrat lösenord frågar OpenPassword **Save** (Spara), **Update** (Uppdatera) eller **Save as new** (Spara som nytt).
- **"Logga in med Google/Facebook/…":** när du har använt det på en webbplats erbjuder OpenPassword att komma ihåg det. Nästa gång visar menyn *Sign in with Google* och trycker på webbplatsens knapp åt dig.
- **Passkeys:** när en webbplats vill skapa eller använda en passkey erbjuder OpenPassword att spara den i ditt valv eller logga in dig med den. *Use another method* (Använd en annan metod) lämnar över till webbläsaren.
- **Popup i verktygsfältet:** den här webbplatsens inloggningar (fyll i, kopiera användarnamn, lösenord eller 2FA-kod) och lösenordsgeneratorn. Kopierade hemligheter rensas automatiskt från urklipp.

### Så fungerar det

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- Tillägget har **inga egna lösenord** och pratar med **ingen server**. Det frågar appen på din dator, via Chrome native messaging, över en kanal som är end-to-end-krypterad och parkopplad med koden du bekräftade.
- Inloggningar erbjuds bara på den webbplats de hör till (samma registrerbara domän; `https`-inloggningar aldrig på `http`). Webbplatsens adress kommer från webbläsaren, aldrig från sidan, och appen kontrollerar den en gång till.
- Inget fylls i när en sida laddas: bara efter ditt klick, kortkommandot eller popupen. Knapparna finns i en stängd shadow root som sidor inte kan läsa eller klicka på.
- Återkalla en webbläsare när som helst under **Settings › Browser extension**.

Detaljerna finns i [docs/SECURITY.md](../SECURITY.md) och [PRIVACY.md](../../PRIVACY.md).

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

**Webbläsartillägg:** se [Installera och anslut](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), eller kopian som följer med appen.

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
- [x] Tillägget i Chrome Web Store (granskas)
- [ ] Edge Add-ons och Firefox
- [ ] Versioner för macOS och Linux
- [ ] Nödåtkomst
- [ ] Kodsignerade versioner och automatiska uppdateringar

## Bidra

Felrapporter, idéer och pull requests är välkomna: se [CONTRIBUTING.md](../../CONTRIBUTING.md). Rapportera säkerhetsproblem privat enligt beskrivningen i [SECURITY.md](../../SECURITY.md).

## Integritet

OpenPassword har ingen telemetri och inget konto. Den går bara ut på nätet för sådant du kan se och stänga av: webbplatsikoner, kontrollen av läckta lösenord (bara de första 5 tecknen av en hash lämnar din dator), den offentliga listan över komprometterade webbplatser och, om du slår på den, kontrollen av exponerade e-postadresser. Se [integritetspolicyn](../../PRIVACY.md).

## Licens

[MIT](../../LICENSE) © DemiLexor · utvecklat av CloudBird Technologies. Namnet, logotypen och ikonen för OpenPassword finns i [`docs/brand/`](../brand).
