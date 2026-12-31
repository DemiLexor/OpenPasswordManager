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
    <td align="center" width="25%"><h3>90</h3>наскрізні тести<br><sub>у справжньому Chrome і справжніх терміналах</sub></td>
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
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Розширення для Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Збирання з вихідного коду" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Інсталятор для Windows 10 і 11, права адміністратора не потрібні. MSI призначений для ІТ-відділів, які розгортають програмне забезпечення.<br>Розширення для Chrome працює в Chrome, Edge, Brave та інших браузерах на основі Chromium; його сторінка в магазині зараз на перевірці в Google.</sub>
</p>

> [!NOTE]
> **Застосунок доступний англійською та іспанською мовами** (Settings › General › Language); ця сторінка доступна 24 мовами.
> Під час першого запуску Windows SmartScreen може показати повідомлення «Windows захистила ваш ПК», бо застосунок поки що не має цифрового підпису: натисніть
> **Докладніше**, а потім **Усе одно запустити**.

## Що нового у версії 0.2.0

- **Розширення для браузера готується до публікації в [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (на перевірці в Google), з новим оформленням і значком OpenPassword усюди.
- **Генератор паролів у розширенні**: випадковий пароль або PIN-код, довжина, цифри й символи, індикатор надійності та кнопка **Fill** (Заповнити), щоб одразу вставити його на сторінку.
- **Заповнює й окремі поля електронної пошти та імені користувача**: перший крок входу, сторінки скидання пароля та поля, які можна розпізнати лише за підписом.
- **Зберігає нові облікові записи на сучасних сайтах**, де реєстрація або вхід відбуваються через JavaScript; у разі зміни пароля пропонується **Update** (Оновити) або **Save as new** (Зберегти як новий).
- **«Увійти через Google, Facebook, Apple, Microsoft, GitHub…»**: OpenPassword запам'ятовує сайти, де ви так входите, і натискає цю кнопку за вас.
- Розділ **About** (Про програму) в налаштуваннях і CloudBird Technologies як видавець.

Версія 0.1.0 була першим публічним випуском: зашифроване сховище на вашому ПК, Windows Hello, спільний доступ і групи, Watchtower, режим подорожі, інструменти для розробників та імпорт з 1Password, Bitwarden, браузерів, KeePass і LastPass.

Повний перелік змін — у [CHANGELOG.md](../../CHANGELOG.md).

## Знімки екрана

| | |
|---|---|
| ![Головне вікно](../screenshots/main.png) **Усі ваші елементи** з пошуком, обраним і мітками | ![Темна тема](../screenshots/dark.png) **Темна тема**, одноразові коди та ключі доступу |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: оцінка безпеки та виявлення витоків | ![Спільний доступ](../screenshots/sharing.png) **Спільний доступ**: контакти, родинні й робочі групи |
| ![Новий елемент](../screenshots/new-item.png) **Новий елемент** із генератором паролів | ![Налаштування](../screenshots/settings.png) **Налаштування**: безпека, синхронізація, браузер, розробник |
| ![Розблокування](../screenshots/unlock.png) **Розблокування** головним паролем або через Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: хеші та шифрування для розробників |

## Розширення для браузера

Розширення OpenPassword заповнює ваші логіни, ключі доступу й одноразові коди в **Chrome, Edge, Brave** та інших браузерах на основі Chromium, а також зберігає нові. Воно працює разом із настільним застосунком: ваше сховище ніколи не залишає ваш ПК.

| | |
|---|---|
| ![Вхід в один клік](../chrome-web-store/images/en/1-autofill.png) **Вхід в один клік**: кнопка OpenPassword з'являється просто в полях входу | ![Генератор паролів](../chrome-web-store/images/en/2-generator.png) **Надійні паролі** з генератором на панелі інструментів |
| ![Ключі доступу](../chrome-web-store/images/en/3-passkeys.png) **Ключі доступу**: створюйте їх і входьте без пароля | ![Спливне вікно на панелі інструментів](../chrome-web-store/images/en/4-popup.png) **Логіни для цього сайту** на панелі інструментів: заповнити або скопіювати |
| ![Пропозиція зберегти](../chrome-web-store/images/en/5-private.png) **Зберігає нові логіни** за вашою згодою й оновлює змінені паролі | |

<a id="install-and-connect-it"></a>

### Встановлення та підключення

1. Встановіть [застосунок OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) і створіть сховище.
2. У застосунку відкрийте **Settings › Browser extension** (Налаштування › Розширення для браузера) й увімкніть **Chrome and Edge integration** (інтеграція з Chrome і Edge).
3. Додайте розширення з **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge і Brave також можуть установити його звідти.
   Доки Google не завершить перевірку, використовуйте копію, що постачається разом із застосунком: натисніть **Open folder** (Відкрити папку) на тій самій сторінці налаштувань, перейдіть на `chrome://extensions`, увімкніть **Режим розробника**, виберіть **Завантажити розпаковане розширення** і вкажіть цю папку.
4. Клацніть значок OpenPassword на панелі інструментів (закріпіть його через значок пазла) і натисніть **Connect** (Підключити). Застосунок покаже код: якщо він однаковий в обох місцях, натисніть **Allow** (Дозволити) в застосунку.

Готово. Значок показує, скільки у вас логінів для відкритого сайту, або замок 🔒, доки застосунок заблоковано.

### Використання

- **Заповнити логін:** клацніть поле імені користувача, електронної пошти або пароля й натисніть кнопку OpenPassword у ньому або натисніть <kbd>Alt</kbd>+<kbd>↓</kbd>, потім виберіть обліковий запис. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> одразу заповнює найвідповідніший варіант.
- **Коди двофакторної автентифікації:** у полі одноразового коду меню заповнює поточний код; під час заповнення логіна код теж підставляється, якщо сторінка його запитує.
- **Нові облікові записи:** у формі реєстрації меню пропонує надійний пароль. Коли ви надсилаєте форму з новим або зміненим паролем, OpenPassword пропонує **Save** (Зберегти), **Update** (Оновити) або **Save as new** (Зберегти як новий).
- **«Увійти через Google/Facebook/…»:** після того як ви скористаєтеся цим на сайті, OpenPassword запропонує це запам'ятати. Наступного разу меню покаже *Sign in with Google* і натисне кнопку сайту за вас.
- **Ключі доступу:** коли сайт просить створити або використати ключ доступу, OpenPassword пропонує зберегти його у сховищі або виконати вхід із ним. *Use another method* (Використати інший спосіб) передає керування браузеру.
- **Спливне вікно на панелі інструментів:** логіни для цього сайту (заповнити, скопіювати ім'я користувача, пароль або код 2FA) і генератор паролів. Скопійовані секрети автоматично стираються з буфера обміну.

### Як це працює

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- Розширення **не має власних паролів** і **не звертається до жодного сервера**. Воно запитує застосунок на вашому ПК через Chrome native messaging каналом із наскрізним шифруванням, пов'язаним за допомогою підтвердженого вами коду.
- Логіни пропонуються лише на тому сайті, якому вони належать (той самий реєстрований домен; логіни `https` ніколи не пропонуються на `http`). Адреса сайту береться з браузера, а не зі сторінки, і застосунок перевіряє її ще раз.
- Під час завантаження сторінки нічого не заповнюється: лише після вашого клацання, сполучення клавіш або через спливне вікно. Кнопки розширення розташовані в закритому shadow root, який сторінки не можуть ні прочитати, ні натиснути.
- Відкликати доступ браузера можна будь-коли в **Settings › Browser extension**.

Подробиці — у [docs/SECURITY.md](../SECURITY.md) та [PRIVACY.md](../../PRIVACY.md).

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

**Розширення для браузера:** див. [Встановлення та підключення](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj) або копія, що постачається разом із застосунком.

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
- [x] Розширення в Chrome Web Store (на перевірці)
- [ ] Edge Add-ons та Firefox
- [ ] Збірки для macOS і Linux
- [ ] Екстрений доступ
- [ ] Випуски з цифровим підписом та автоматичні оновлення

## Участь у розробці

Повідомлення про помилки, ідеї та pull request'и вітаються: див. [CONTRIBUTING.md](../../CONTRIBUTING.md). Про проблеми безпеки, будь ласка, повідомляйте конфіденційно, як описано в [SECURITY.md](../../SECURITY.md).

## Конфіденційність

В OpenPassword немає телеметрії та облікового запису. Застосунок виходить у мережу лише для того, що ви можете бачити й вимкнути: значки сайтів, перевірка паролів із витоків (ваш ПК залишають лише перші 5 символів хешу), публічний список зламаних сайтів і, якщо ви її ввімкнете, перевірка розкритих адрес електронної пошти. Див. [політику конфіденційності](../../PRIVACY.md).

## Ліцензія

[MIT](../../LICENSE) © DemiLexor · розробник: CloudBird Technologies. Назва, логотип і значок OpenPassword розміщено в [`docs/brand/`](../brand).
