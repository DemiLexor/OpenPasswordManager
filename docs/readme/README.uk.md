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
  <b>Українська</b> ·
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

<img alt="OpenPassword: локальний менеджер паролів з відкритим кодом" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Ваші паролі — на вашому комп'ютері. Зашифровані, з відкритим кодом, без облікового запису й без передплати.</b><br>
  Паролі, одноразові коди, ключі доступу, картки, нотатки та SSH-ключі в одному сховищі, яке ніколи не залишає ваш ПК, якщо ви самі цього не вирішите.<br>
  Написаний на Rust. Заповнює форми в браузері, розблоковується через Windows Hello та дає змогу безпечно ділитися даними з родиною чи командою.
</p>

<p align="center"><sub>Розробник: <b>CloudBird Technologies</b> · супровід: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 секрети</h3>головний пароль + 128-бітний Secret Key<br><sub>викрадений файл сховища марний без обох</sub></td>
    <td align="center" width="25%"><h3>100%</h3>зашифровано на диску<br><sub>зокрема заголовки, URL-адреси, мітки й назви сховищ</sub></td>
    <td align="center" width="25%"><h3>0</h3>серверів чи облікових записів не потрібно<br><sub>синхронізація з наскрізним шифруванням</sub></td>
    <td align="center" width="25%"><h3>79</h3>наскрізні тести<br><sub>у справжньому Chrome і справжніх терміналах</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Остання версія" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Завантаження" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 і 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Написаний на Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Ліцензія MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Завантажити для Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Пакет MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Збирання з вихідного коду" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Інсталятор для Windows 10 і 11, права адміністратора не потрібні. MSI призначений для ІТ-відділів, які розгортають програмне забезпечення.</sub>
</p>

> [!NOTE]
> **Застосунок доступний англійською та іспанською мовами** (Settings › General › Language); ця сторінка доступна 24 мовами.
> Під час першого запуску Windows SmartScreen може показати повідомлення «Windows захистила ваш ПК», бо застосунок поки що не має цифрового підпису: натисніть
> **Докладніше**, а потім **Усе одно запустити**.

## Що нового у версії 0.1.0

Перший публічний випуск:

- **Зашифроване сховище на вашому ПК**: логіни, одноразові коди (TOTP), ключі доступу (passkeys), кредитні картки, банківські рахунки, особисті дані, захищені нотатки, Wi-Fi, сервери, SSH-ключі та вкладення — у будь-якій кількості сховищ.
- **Розширення для браузера** Chrome і Edge: заповнює логіни й одноразові коди з меню просто в полі, пропонує зберегти чи оновити паролі, генерує надійні паролі, а також **створює та використовує ключі доступу**.
- **Windows Hello**: розблокування обличчям, відбитком пальця або PIN-кодом за допомогою ключа, що зберігається в TPM-чипі комп'ютера.
- **Спільний доступ**: надсилайте елементи будь-кому за кодом або в запечатаному вигляді певному контакту та створюйте **групи** (родина, робота, друзі), які синхронізуються через папку, якою ви вже ділитеся (OneDrive, Google Drive, Dropbox…).
- **Watchtower**: слабкі, повторювані та старі паролі, паролі з витоків (перевірка з k-анонімністю), зламані сайти та розкриті адреси електронної пошти.
- **Режим подорожі**: сховища, які не потрібні в поїздці, видаляються з комп'ютера й повертаються за одноразовим кодом.
- **Інструменти для розробників**: SSH-агент для Git і OpenSSH та утиліта командного рядка `opw`, що дає змогу використовувати секрети у скриптах, не записуючи їх.
- **Імпорт** з 1Password (зокрема безпосередньо з вашого облікового запису), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass і LastPass.

Повний перелік змін — у [CHANGELOG.md](../../CHANGELOG.md).

## Знімки екрана

| | |
|---|---|
| ![Головне вікно](../screenshots/main.png) **Усі ваші елементи** з пошуком, обраним і мітками | ![Темна тема](../screenshots/dark.png) **Темна тема**, одноразові коди та ключі доступу |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: оцінка безпеки та виявлення витоків | ![Спільний доступ](../screenshots/sharing.png) **Спільний доступ**: контакти, родинні й робочі групи |
| ![Новий елемент](../screenshots/new-item.png) **Новий елемент** із генератором паролів | ![Налаштування](../screenshots/settings.png) **Налаштування**: безпека, синхронізація, браузер, розробник |
| ![Розблокування](../screenshots/unlock.png) **Розблокування** головним паролем або через Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: хеші та шифрування для розробників |

## Можливості

- **Сховище.** Елементи будь-яких типів, власні поля, мітки, обране, архів, історія паролів, вкладення до 25 МБ, кілька сховищ і щоденна зашифрована резервна копія, яку також можна дублювати на другий диск.
- **Браузер.** Меню в полях входу, заповнення з клавіатури (<kbd>Alt</kbd>+<kbd>↓</kbd>), пропозиції зберегти й оновити пароль, двоетапний вхід, генератор для форм реєстрації, одноразові коди, ключі доступу та значок із логінами для поточного сайту. Розширення спілкується лише із застосунком на вашому власному ПК.
- **Розблокування.** Головний пароль плюс Secret Key, Windows Hello, автоблокування в разі бездіяльності, за <kbd>Win</kbd>+<kbd>L</kbd>, під час переходу в режим сну та (за бажанням) під час згортання вікна. Скопійовані секрети не потрапляють до журналу буфера обміну й автоматично стираються.
- **Спільний доступ.** Картки контактів із кодом безпеки для звіряння під час особистої зустрічі, пакети `.opshare` з можливим терміном дії та групи з учасниками «може редагувати» й «лише читання». Якщо когось вилучити, ключ групи змінюється.
- **Синхронізація.** Між вашими пристроями в одній мережі, з наскрізним шифруванням і без жодного сервера; відновлення з будь-якого синхронізованого пристрою.
- **Watchtower.** Оцінка безпеки, перевірка витоків, яка ніколи не надсилає ваших паролів, зламані сайти, покриття 2FA і ключами доступу, а також необов'язкова щоденна перевірка.
- **Режим подорожі.** Позначте сховища, які безпечно брати в дорогу; решта залишить ПК до вашого повернення.
- **Розробникам.** SSH-агент (ключі ніколи не залишають сховище, кожен термінал підтверджується в застосунку), `opw read`, `opw run`, `opw inject`, посилання `op://` з 1Password і PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Інструменти для розробників за 30 секунд</b></summary>

Увімкніть їх у **Settings › Developer** (Налаштування › Розробник). Коли термінал уперше запитає секрет, OpenPassword попросить вас це дозволити.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Безпека

- **Argon2id** (256 МіБ) перетворює ваш головний пароль і **Secret Key** (секретний ключ) на ключ, що відкриває ваш обліковий запис; Secret Key створюється на вашому ПК і зберігається в диспетчері облікових даних Windows та у вашому Emergency Kit (аварійному наборі) для друку.
- Кожен запис шифрується за допомогою **XChaCha20-Poly1305** і прив'язаний до свого місця, тож записи неможливо непомітно підмінити чи відкотити; маніфест цілісності виявляє файли, змінені поза застосунком.
- Вікно працює під суворою Content-Security-Policy, без доступу до мережі та до файлів; ключі стираються з пам'яті, коли сховище блокується.
- Спільний доступ, групи й синхронізація захищені **наскрізним шифруванням** і підписані. Той, хто зберігає файли (хмарна папка, ваша мережа), бачить лише шифротекст.

Повний опис архітектури, зокрема того, від чого OpenPassword захистити не може, — у [docs/SECURITY.md](../SECURITY.md).

## Встановлення

**Інсталятор:** завантажте [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) і запустіть його. Програма встановлюється лише для вашого користувача, тому не запитує прав адміністратора, і додає OpenPassword до меню «Пуск». Видалити її можна в **Настройки → Програми**, як будь-який інший застосунок. Для корпоративного розгортання також є [пакет MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Під час першого запуску OpenPassword створює ваше сховище та ваш **Secret Key**. Роздрукуйте або збережіть Emergency Kit: без головного пароля й Secret Key ніхто, навіть ви, не зможе відкрити сховище.

**Розширення для браузера:** у **Settings › Browser extension** увімкніть *Chrome and Edge integration* (інтеграція з Chrome і Edge) та натисніть *Open folder* (Відкрити папку). Перейдіть на `chrome://extensions` (або `edge://extensions`), увімкніть **Режим розробника**, виберіть **Завантажити розпаковане розширення** і вкажіть цю папку. Потім клацніть значок OpenPassword на панелі інструментів, натисніть **Connect** (Підключити) й переконайтеся, що код збігається з кодом у застосунку.

Потрібна Windows 10 або 11 (64-біт) із середовищем виконання WebView2, яке вже входить до обох систем. Сховище розташоване в `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Збирання з вихідного коду

Знадобляться [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) версії 20 або новішої та інструменти збирання C++ для Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Браузерні тести керують справжнім Chrome, що працює з тестовою копією застосунку: див. [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Структура проєкту</b></summary>

| Папка | Вміст |
|---|---|
| `crates/op-core` | Шифрування, файл сховища, записи синхронізації, спільний доступ, групи, режим подорожі, ключі доступу, SSH, імпорт, TOTP і генератор, із тестами |
| `crates/op-1password` | Прямий імпорт з облікового запису 1Password |
| `apps/desktop/src-tauri` | Частина застосунку на Rust: команди, Windows Hello, зв'язка ключів, буфер обміну, автоблокування, синхронізація через LAN, міст для браузера, SSH-агент, сервер CLI |
| `apps/desktop/src` | Інтерфейс (React + TypeScript) |
| `apps/extension` | Розширення для Chrome/Edge (Manifest V3, чистий JavaScript, без етапу збирання) |
| `apps/cli` | Утиліта командного рядка `opw` |
| `tools` | Наскрізні тести браузера й інструментів для розробників, а також експортер для старого сервера OpenPassword |

</details>

## Плани

- [ ] Синхронізація через хмарну папку між вашими пристроями
- [ ] Власний сервер синхронізації з нульовим розголошенням
- [ ] Застосунки для Android та iOS
- [ ] Розширення в Chrome Web Store та Edge Add-ons; Firefox
- [ ] Збірки для macOS і Linux
- [ ] Екстрений доступ
- [ ] Випуски з цифровим підписом та автоматичні оновлення

## Участь у розробці

Повідомлення про помилки, ідеї та pull request'и вітаються: див. [CONTRIBUTING.md](../../CONTRIBUTING.md). Про проблеми безпеки, будь ласка, повідомляйте конфіденційно, як описано в [SECURITY.md](../../SECURITY.md).

## Конфіденційність

В OpenPassword немає телеметрії та облікового запису. Застосунок виходить у мережу лише для того, що ви можете бачити й вимкнути: значки сайтів, перевірка паролів із витоків (ваш ПК залишають лише перші 5 символів хешу), публічний список зламаних сайтів і, якщо ви її ввімкнете, перевірка розкритих адрес електронної пошти. Див. [політику конфіденційності](../../PRIVACY.md).

## Ліцензія

[MIT](../../LICENSE) © DemiLexor · розробник: CloudBird Technologies. Назва, логотип і значок OpenPassword розміщено в [`docs/brand/`](../brand).
