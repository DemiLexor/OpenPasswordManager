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
  <b>Polski</b> ·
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

<img alt="OpenPassword: lokalny menedżer haseł o otwartym kodzie źródłowym" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Twoje hasła na Twoim komputerze. Zaszyfrowane, open source, bez konta i bez subskrypcji.</b><br>
  Hasła, kody jednorazowe, klucze dostępu, karty, notatki i klucze SSH w jednym sejfie, który nigdy nie opuszcza Twojego komputera, chyba że sam o tym zdecydujesz.<br>
  Napisany w Rust. Wypełnia formularze w przeglądarce, odblokowuje się przez Windows Hello i pozwala bezpiecznie udostępniać dane rodzinie lub zespołowi.
</p>

<p align="center"><sub>Tworzone przez <b>CloudBird Technologies</b> · utrzymywane przez <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 sekrety</h3>hasło główne + 128-bitowy Secret Key<br><sub>skradziony plik sejfu jest bezużyteczny bez obu</sub></td>
    <td align="center" width="25%"><h3>100%</h3>zaszyfrowane na dysku<br><sub>również tytuły, adresy URL, tagi i nazwy sejfów</sub></td>
    <td align="center" width="25%"><h3>0</h3>potrzebnych serwerów i kont<br><sub>synchronizacja jest szyfrowana end-to-end</sub></td>
    <td align="center" width="25%"><h3>79</h3>testy end-to-end<br><sub>w prawdziwym Chrome i prawdziwych terminalach</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Najnowsza wersja" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Pobrania" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 i 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Napisany w Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licencja MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Pobierz dla Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Pakiet MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Kompilacja ze źródeł" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Instalator dla Windows 10 i 11, bez potrzeby uprawnień administratora. Pakiet MSI jest przeznaczony dla działów IT wdrażających oprogramowanie.</sub>
</p>

> [!NOTE]
> **Aplikacja jest dostępna po angielsku i hiszpańsku** (Settings › General › Language); ta strona jest dostępna w 24 językach.
> Przy pierwszym uruchomieniu Windows SmartScreen może wyświetlić komunikat „System Windows ochronił ten komputer”, ponieważ aplikacja nie ma jeszcze podpisu cyfrowego: kliknij
> **Więcej informacji**, a potem **Uruchom mimo to**.

## Co nowego w wersji 0.1.0

Pierwsze publiczne wydanie:

- **Zaszyfrowany sejf na Twoim komputerze**: dane logowania, kody jednorazowe (TOTP), klucze dostępu (passkeys), karty kredytowe, konta bankowe, tożsamości, bezpieczne notatki, Wi-Fi, serwery, klucze SSH i załączniki, w dowolnej liczbie sejfów.
- **Rozszerzenie przeglądarki** dla Chrome i Edge: wypełnia dane logowania i kody jednorazowe z menu wewnątrz pola, proponuje zapisanie lub aktualizację haseł, generuje silne hasła oraz **tworzy i używa kluczy dostępu**.
- **Windows Hello**: odblokowanie twarzą, odciskiem palca lub kodem PIN, za pomocą klucza przechowywanego w układzie TPM komputera.
- **Udostępnianie**: wysyłaj elementy komukolwiek za pomocą kodu lub zapieczętowane dla konkretnego kontaktu i twórz **grupy** (rodzina, praca, znajomi), które synchronizują się przez folder, który już udostępniasz (OneDrive, Google Drive, Dropbox…).
- **Watchtower**: słabe, powtarzane i stare hasła, hasła z wycieków (sprawdzane z k-anonimowością), przejęte strony internetowe i ujawnione adresy e-mail.
- **Tryb podróży**: sejfy, których nie potrzebujesz w podróży, są usuwane z komputera i wracają po podaniu kodu jednorazowego.
- **Narzędzia dla programistów**: agent SSH dla Git i OpenSSH oraz narzędzie wiersza poleceń `opw`, które pozwala używać sekretów w skryptach bez zapisywania ich jawnym tekstem.
- **Import** z 1Password (także bezpośrednio z Twojego konta), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass i LastPass.

Pełna lista znajduje się w [CHANGELOG.md](../../CHANGELOG.md).

## Zrzuty ekranu

| | |
|---|---|
| ![Okno główne](../screenshots/main.png) **Wszystkie Twoje elementy** z wyszukiwaniem, ulubionymi i tagami | ![Tryb ciemny](../screenshots/dark.png) **Tryb ciemny**, kody jednorazowe i klucze dostępu |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: wynik bezpieczeństwa i wykrywanie wycieków | ![Udostępnianie](../screenshots/sharing.png) **Udostępnianie**: kontakty oraz grupy rodzinne i służbowe |
| ![Nowy element](../screenshots/new-item.png) **Nowy element** z generatorem haseł | ![Ustawienia](../screenshots/settings.png) **Ustawienia**: bezpieczeństwo, synchronizacja, przeglądarka, programista |
| ![Odblokowanie](../screenshots/unlock.png) **Odblokowanie** hasłem głównym lub przez Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: skróty i szyfrowanie dla programistów |

## Co potrafi

- **Sejf.** Elementy każdego rodzaju, pola niestandardowe, tagi, ulubione, archiwum, historia haseł, załączniki do 25 MB, wiele sejfów i codzienna zaszyfrowana kopia zapasowa, którą można też powielać na drugim dysku.
- **Przeglądarka.** Menu w polach logowania, wypełnianie z klawiatury (<kbd>Alt</kbd>+<kbd>↓</kbd>), propozycje zapisania i aktualizacji, logowanie dwuetapowe, generator do formularzy rejestracji, kody jednorazowe, klucze dostępu i plakietka z danymi logowania do bieżącej strony. Rozszerzenie komunikuje się wyłącznie z aplikacją na Twoim własnym komputerze.
- **Odblokowanie.** Hasło główne plus Secret Key, Windows Hello, automatyczna blokada po bezczynności, po <kbd>Win</kbd>+<kbd>L</kbd>, przy uśpieniu i (opcjonalnie) przy minimalizacji. Skopiowane sekrety nie trafiają do historii schowka i są automatycznie usuwane.
- **Udostępnianie.** Wizytówki kontaktów z kodem bezpieczeństwa do porównania osobiście, pakiety `.opshare`, które mogą wygasać, oraz grupy z członkami „może edytować” i „tylko do odczytu”. Usunięcie kogoś zmienia klucz grupy.
- **Synchronizacja.** Między Twoimi urządzeniami w tej samej sieci, szyfrowana end-to-end i bez żadnego serwera; odzyskiwanie z dowolnego zsynchronizowanego urządzenia.
- **Watchtower.** Wynik bezpieczeństwa, sprawdzanie wycieków, które nigdy nie wysyła Twoich haseł, przejęte strony, pokrycie 2FA i kluczami dostępu oraz opcjonalne codzienne sprawdzanie.
- **Tryb podróży.** Oznacz sejfy, z którymi można bezpiecznie podróżować; pozostałe opuszczą komputer do Twojego powrotu.
- **Programiści.** Agent SSH (klucze nigdy nie opuszczają sejfu, każdy terminal jest zatwierdzany w aplikacji), `opw read`, `opw run`, `opw inject`, odwołania `op://` z 1Password oraz PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Narzędzia dla programistów w 30 sekund</b></summary>

Włącz je w **Settings › Developer** (Ustawienia › Programista). Gdy terminal po raz pierwszy poprosi o sekret, OpenPassword poprosi Cię o zgodę.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Bezpieczeństwo

- **Argon2id** (256 MiB) przekształca Twoje hasło główne i **Secret Key** (klucz tajny) w klucz otwierający Twoje konto; Secret Key jest tworzony na Twoim komputerze i przechowywany w Menedżerze poświadczeń Windows oraz w Twoim Emergency Kit (zestawie awaryjnym) do wydrukowania.
- Każdy rekord jest szyfrowany algorytmem **XChaCha20-Poly1305** i powiązany ze swoim miejscem, więc rekordów nie da się niepostrzeżenie zamienić ani przywrócić do wcześniejszej wersji; manifest integralności wykrywa pliki zmienione poza aplikacją.
- Okno działa pod ścisłą polityką Content-Security-Policy, bez dostępu do sieci i do plików; klucze są usuwane z pamięci, gdy sejf się blokuje.
- Udostępnianie, grupy i synchronizacja są **szyfrowane end-to-end** i podpisane. Ten, kto przechowuje pliki (folder w chmurze, Twoja sieć), widzi tylko szyfrogram.

Cały projekt, łącznie z tym, przed czym OpenPassword nie może Cię ochronić, opisano w [docs/SECURITY.md](../SECURITY.md).

## Instalacja

**Instalator:** pobierz [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) i uruchom go. Instaluje się tylko dla Twojego użytkownika, więc nie prosi o uprawnienia administratora, i dodaje OpenPassword do menu Start. Odinstalujesz go w **Ustawienia → Aplikacje** jak każdą inną aplikację. Do wdrożeń firmowych dostępny jest też [pakiet MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Przy pierwszym uruchomieniu OpenPassword tworzy Twój sejf i Twój **Secret Key**. Wydrukuj lub zapisz Emergency Kit: bez hasła głównego i Secret Key nikt, nawet Ty, nie otworzy sejfu.

**Rozszerzenie przeglądarki:** w **Settings › Browser extension** włącz *Chrome and Edge integration* (integracja z Chrome i Edge) i naciśnij *Open folder* (Otwórz folder). Przejdź do `chrome://extensions` (lub `edge://extensions`), włącz **Tryb dewelopera**, wybierz **Załaduj rozpakowane** i wskaż ten folder. Następnie kliknij ikonę OpenPassword na pasku narzędzi, naciśnij **Connect** (Połącz) i sprawdź, czy kod zgadza się z kodem w aplikacji.

Wymaga systemu Windows 10 lub 11 (64-bitowego) ze środowiskiem uruchomieniowym WebView2, które oba systemy już zawierają. Sejf znajduje się w `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Kompilacja ze źródeł

Potrzebujesz [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) w wersji 20 lub nowszej oraz narzędzi kompilacji C++ z Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Testy przeglądarki sterują prawdziwym Chrome działającym z testową kopią aplikacji: zobacz [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Struktura projektu</b></summary>

| Folder | Zawartość |
|---|---|
| `crates/op-core` | Szyfrowanie, plik sejfu, rekordy synchronizacji, udostępnianie, grupy, tryb podróży, klucze dostępu, SSH, importy, TOTP i generator, wraz z testami |
| `crates/op-1password` | Bezpośredni import z konta 1Password |
| `apps/desktop/src-tauri` | Część aplikacji w Rust: polecenia, Windows Hello, pęk kluczy, schowek, automatyczna blokada, synchronizacja w sieci LAN, most do przeglądarki, agent SSH, serwer CLI |
| `apps/desktop/src` | Interfejs (React + TypeScript) |
| `apps/extension` | Rozszerzenie Chrome/Edge (Manifest V3, czysty JavaScript, bez etapu budowania) |
| `apps/cli` | Narzędzie wiersza poleceń `opw` |
| `tools` | Testy end-to-end przeglądarki i narzędzi dla programistów oraz eksporter dla starego serwera OpenPassword |

</details>

## Plan rozwoju

- [ ] Synchronizacja przez folder w chmurze między Twoimi urządzeniami
- [ ] Samodzielnie hostowany serwer synchronizacji z wiedzą zerową
- [ ] Aplikacje na Androida i iOS
- [ ] Rozszerzenie w Chrome Web Store i Edge Add-ons; Firefox
- [ ] Wersje dla macOS i Linuksa
- [ ] Dostęp awaryjny
- [ ] Wydania z podpisem cyfrowym i automatyczne aktualizacje

## Współtworzenie

Zgłoszenia błędów, pomysły i pull requesty są mile widziane: zobacz [CONTRIBUTING.md](../../CONTRIBUTING.md). Problemy z bezpieczeństwem zgłaszaj prywatnie, zgodnie z opisem w [SECURITY.md](../../SECURITY.md).

## Prywatność

OpenPassword nie ma telemetrii ani konta. Łączy się z internetem tylko w sprawach, które widzisz i możesz wyłączyć: ikony stron internetowych, sprawdzanie haseł z wycieków (Twój komputer opuszcza tylko pierwsze 5 znaków skrótu), publiczna lista stron, z których wyciekły dane, oraz, jeśli je włączysz, sprawdzanie ujawnionych adresów e-mail. Zobacz [politykę prywatności](../../PRIVACY.md).

## Licencja

[MIT](../../LICENSE) © DemiLexor · tworzone przez CloudBird Technologies. Nazwa, logo i ikona OpenPassword znajdują się w [`docs/brand/`](../brand).
