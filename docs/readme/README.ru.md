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
  <b>Русский</b> ·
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

<img alt="OpenPassword: локальный менеджер паролей с открытым исходным кодом" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Ваши пароли — на вашем компьютере. Зашифрованы, с открытым исходным кодом, без учётной записи и без подписки.</b><br>
  Пароли, одноразовые коды, ключи доступа, карты, заметки и SSH-ключи в одном хранилище, которое никогда не покидает ваш ПК без вашего решения.<br>
  Написан на Rust. Заполняет формы в браузере, разблокируется через Windows Hello и позволяет безопасно делиться данными с семьёй или командой.
</p>

<p align="center"><sub>Разработчик: <b>CloudBird Technologies</b> · сопровождает <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 секрета</h3>мастер-пароль + 128-битный Secret Key<br><sub>украденный файл хранилища бесполезен без обоих</sub></td>
    <td align="center" width="25%"><h3>100%</h3>зашифровано на диске<br><sub>включая заголовки, URL-адреса, метки и названия хранилищ</sub></td>
    <td align="center" width="25%"><h3>0</h3>серверов или учётных записей не нужно<br><sub>синхронизация со сквозным шифрованием</sub></td>
    <td align="center" width="25%"><h3>90</h3>сквозных теста<br><sub>в настоящем Chrome и настоящих терминалах</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Последняя версия" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Загрузки" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 и 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Написан на Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Лицензия MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Скачать для Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Пакет MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Расширение для Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Сборка из исходного кода" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Установщик для Windows 10 и 11, права администратора не нужны. MSI предназначен для ИТ-отделов, которые развёртывают программы.<br>Расширение для Chrome работает в Chrome, Edge, Brave и других браузерах на базе Chromium; его страница в магазине сейчас на проверке у Google.</sub>
</p>

> [!NOTE]
> **Приложение доступно на английском и испанском языках** (Settings › General › Language); эта страница доступна на 24 языках.
> При первом запуске Windows SmartScreen может показать сообщение «Система Windows защитила ваш компьютер», потому что у приложения пока нет цифровой подписи: нажмите
> **Подробнее**, а затем **Выполнить в любом случае**.

## Что нового в версии 0.2.0

- **Расширение для браузера готовится к публикации в [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (на проверке у Google), с новым оформлением и значком OpenPassword повсюду.
- **Генератор паролей в расширении**: случайный пароль или PIN-код, длина, цифры и символы, индикатор надёжности и кнопка **Fill** (Заполнить), чтобы сразу вставить его на страницу.
- **Заполняет и отдельные поля электронной почты и имени пользователя**: первый шаг входа, страницы сброса пароля и поля, которые можно опознать только по подписи.
- **Сохраняет новые учётные записи на современных сайтах**, где регистрация или вход выполняются через JavaScript; при смене пароля предлагается **Update** (Обновить) или **Save as new** (Сохранить как новый).
- **«Войти через Google, Facebook, Apple, Microsoft, GitHub…»**: OpenPassword запоминает сайты, где вы так входите, и нажимает эту кнопку за вас.
- Раздел **About** (О программе) в настройках и CloudBird Technologies в качестве издателя.

Версия 0.1.0 была первым публичным выпуском: зашифрованное хранилище на вашем ПК, Windows Hello, общий доступ и группы, Watchtower, режим путешествия, инструменты для разработчиков и импорт из 1Password, Bitwarden, браузеров, KeePass и LastPass.

Полный список изменений — в [CHANGELOG.md](../../CHANGELOG.md).

## Скриншоты

| | |
|---|---|
| ![Главное окно](../screenshots/main.png) **Все ваши элементы** с поиском, избранным и метками | ![Тёмная тема](../screenshots/dark.png) **Тёмная тема**, одноразовые коды и ключи доступа |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: оценка безопасности и обнаружение утечек | ![Общий доступ](../screenshots/sharing.png) **Общий доступ**: контакты, семейные и рабочие группы |
| ![Новый элемент](../screenshots/new-item.png) **Новый элемент** с генератором паролей | ![Настройки](../screenshots/settings.png) **Настройки**: безопасность, синхронизация, браузер, разработчик |
| ![Разблокировка](../screenshots/unlock.png) **Разблокировка** мастер-паролем или через Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: хеши и шифрование для разработчиков |

## Расширение для браузера

Расширение OpenPassword заполняет ваши логины, ключи доступа и одноразовые коды в **Chrome, Edge, Brave** и других браузерах на базе Chromium, а также сохраняет новые. Оно работает вместе с настольным приложением: ваше хранилище никогда не покидает ваш ПК.

| | |
|---|---|
| ![Вход в один клик](../chrome-web-store/images/en/1-autofill.png) **Вход в один клик**: кнопка OpenPassword появляется прямо в полях входа | ![Генератор паролей](../chrome-web-store/images/en/2-generator.png) **Надёжные пароли** с генератором на панели инструментов |
| ![Ключи доступа](../chrome-web-store/images/en/3-passkeys.png) **Ключи доступа**: создавайте их и входите без пароля | ![Всплывающее окно на панели инструментов](../chrome-web-store/images/en/4-popup.png) **Логины для этого сайта** на панели инструментов: заполнить или скопировать |
| ![Предложение сохранить](../chrome-web-store/images/en/5-private.png) **Сохраняет новые логины** с вашего согласия и обновляет изменённые пароли | |

<a id="install-and-connect-it"></a>

### Установка и подключение

1. Установите [приложение OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) и создайте хранилище.
2. В приложении откройте **Settings › Browser extension** (Настройки › Расширение для браузера) и включите **Chrome and Edge integration** (интеграция с Chrome и Edge).
3. Добавьте расширение из **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge и Brave тоже могут установить его оттуда.
   Пока Google не завершит проверку, используйте копию, которая поставляется вместе с приложением: нажмите **Open folder** (Открыть папку) на той же странице настроек, перейдите на `chrome://extensions`, включите **Режим разработчика**, выберите **Загрузить распакованное расширение** и укажите эту папку.
4. Щёлкните значок OpenPassword на панели инструментов (закрепите его через значок пазла) и нажмите **Connect** (Подключить). Приложение покажет код: если он совпадает в обоих местах, нажмите **Allow** (Разрешить) в приложении.

Готово. Значок показывает, сколько у вас логинов для открытого сайта, или замок 🔒, пока приложение заблокировано.

### Использование

- **Заполнить логин:** щёлкните поле имени пользователя, электронной почты или пароля и нажмите кнопку OpenPassword внутри него или нажмите <kbd>Alt</kbd>+<kbd>↓</kbd>, затем выберите учётную запись. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> сразу заполняет наиболее подходящий вариант.
- **Коды двухфакторной аутентификации:** в поле одноразового кода меню заполняет текущий код; при заполнении логина код тоже подставляется, если страница его запрашивает.
- **Новые учётные записи:** в форме регистрации меню предлагает надёжный пароль. Когда вы отправляете форму с новым или изменённым паролем, OpenPassword предлагает **Save** (Сохранить), **Update** (Обновить) или **Save as new** (Сохранить как новый).
- **«Войти через Google/Facebook/…»:** после того как вы воспользуетесь этим на сайте, OpenPassword предложит запомнить это. В следующий раз меню покажет *Sign in with Google* и нажмёт кнопку сайта за вас.
- **Ключи доступа:** когда сайт просит создать или использовать ключ доступа, OpenPassword предлагает сохранить его в хранилище или выполнить вход с ним. *Use another method* (Использовать другой способ) передаёт управление браузеру.
- **Всплывающее окно на панели инструментов:** логины для этого сайта (заполнить, скопировать имя пользователя, пароль или код 2FA) и генератор паролей. Скопированные секреты автоматически удаляются из буфера обмена.

### Как это работает

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- У расширения **нет собственных паролей**, и оно **не обращается ни к какому серверу**. Оно запрашивает приложение на вашем ПК через Chrome native messaging по каналу со сквозным шифрованием, сопряжённому с помощью подтверждённого вами кода.
- Логины предлагаются только на том сайте, которому они принадлежат (тот же регистрируемый домен; логины `https` никогда не предлагаются на `http`). Адрес сайта берётся из браузера, а не со страницы, и приложение проверяет его ещё раз.
- При загрузке страницы ничего не заполняется: только после вашего щелчка, сочетания клавиш или через всплывающее окно. Кнопки расширения находятся в закрытом shadow root, который страницы не могут ни прочитать, ни нажать.
- Отозвать доступ браузера можно в любой момент в **Settings › Browser extension**.

Подробности — в [docs/SECURITY.md](../SECURITY.md) и [PRIVACY.md](../../PRIVACY.md).

## Возможности

- **Хранилище.** Элементы любых типов, пользовательские поля, метки, избранное, архив, история паролей, вложения до 25 МБ, несколько хранилищ и ежедневная зашифрованная резервная копия, которую можно дублировать на второй диск.
- **Браузер.** Меню в полях входа, заполнение с клавиатуры (<kbd>Alt</kbd>+<kbd>↓</kbd>), предложения сохранить и обновить пароль, двухэтапный вход, генератор для форм регистрации, одноразовые коды, ключи доступа и значок с логинами для текущего сайта. Расширение общается только с приложением на вашем собственном ПК.
- **Разблокировка.** Мастер-пароль плюс Secret Key, Windows Hello, автоблокировка при бездействии, по <kbd>Win</kbd>+<kbd>L</kbd>, при переходе в спящий режим и (по желанию) при сворачивании окна. Скопированные секреты не попадают в журнал буфера обмена и удаляются автоматически.
- **Общий доступ.** Карточки контактов с кодом безопасности для сверки при личной встрече, пакеты `.opshare` с возможным сроком действия и группы с участниками «может редактировать» и «только чтение». При удалении участника ключ группы меняется.
- **Синхронизация.** Между вашими устройствами в одной сети, со сквозным шифрованием и без какого-либо сервера; восстановление с любого синхронизированного устройства.
- **Watchtower.** Оценка безопасности, проверка утечек без отправки ваших паролей, взломанные сайты, охват 2FA и ключами доступа, а также необязательная ежедневная проверка.
- **Режим путешествия.** Отметьте хранилища, которые безопасно брать с собой; остальные покинут ПК до вашего возвращения.
- **Разработчикам.** SSH-агент (ключи никогда не покидают хранилище, каждый терминал подтверждается в приложении), `opw read`, `opw run`, `opw inject`, ссылки `op://` из 1Password и PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Инструменты для разработчиков за 30 секунд</b></summary>

Включите их в **Settings › Developer** (Настройки › Разработчик). Когда терминал впервые запросит секрет, OpenPassword попросит вас разрешить это.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Безопасность

- **Argon2id** (256 МиБ) превращает ваш мастер-пароль и **Secret Key** (секретный ключ) в ключ, который открывает вашу учётную запись; Secret Key создаётся на вашем ПК и хранится в диспетчере учётных данных Windows и в вашем Emergency Kit (аварийном комплекте) для печати.
- Каждая запись шифруется с помощью **XChaCha20-Poly1305** и привязана к своему месту, поэтому записи нельзя незаметно подменить или откатить; манифест целостности выявляет файлы, изменённые вне приложения.
- Окно работает под строгой Content-Security-Policy, без доступа к сети и к файлам; ключи стираются из памяти, когда хранилище блокируется.
- Общий доступ, группы и синхронизация защищены **сквозным шифрованием** и подписаны. Тот, кто хранит файлы (облачная папка, ваша сеть), видит только шифротекст.

Полное описание архитектуры, включая то, от чего OpenPassword защитить не может, — в [docs/SECURITY.md](../SECURITY.md).

## Установка

**Установщик:** скачайте [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) и запустите его. Программа устанавливается только для вашего пользователя, поэтому не запрашивает права администратора, и добавляет OpenPassword в меню «Пуск». Удалить её можно в **Параметры → Приложения**, как любое другое приложение. Для развёртывания в компаниях есть также [пакет MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

При первом запуске OpenPassword создаёт ваше хранилище и ваш **Secret Key**. Распечатайте или сохраните Emergency Kit: без мастер-пароля и Secret Key никто, даже вы, не сможет открыть хранилище.

**Расширение для браузера:** см. [Установка и подключение](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj) или копия, которая поставляется вместе с приложением.

Требуется Windows 10 или 11 (64-бит) со средой выполнения WebView2, которая уже входит в обе системы. Хранилище находится в `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Сборка из исходного кода

Понадобятся [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) версии 20 или новее и инструменты сборки C++ для Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Браузерные тесты управляют настоящим Chrome, работающим с тестовой копией приложения: см. [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Структура проекта</b></summary>

| Папка | Содержимое |
|---|---|
| `crates/op-core` | Шифрование, файл хранилища, записи синхронизации, общий доступ, группы, режим путешествия, ключи доступа, SSH, импорт, TOTP и генератор, с тестами |
| `crates/op-1password` | Прямой импорт из учётной записи 1Password |
| `apps/desktop/src-tauri` | Часть приложения на Rust: команды, Windows Hello, связка ключей, буфер обмена, автоблокировка, синхронизация по LAN, мост для браузера, SSH-агент, сервер CLI |
| `apps/desktop/src` | Интерфейс (React + TypeScript) |
| `apps/extension` | Расширение для Chrome/Edge (Manifest V3, чистый JavaScript, без этапа сборки) |
| `apps/cli` | Утилита командной строки `opw` |
| `tools` | Сквозные тесты браузера и инструментов для разработчиков, а также экспортёр для старого сервера OpenPassword |

</details>

## Планы

- [ ] Синхронизация через облачную папку между вашими устройствами
- [ ] Собственный сервер синхронизации с нулевым разглашением
- [ ] Приложения для Android и iOS
- [x] Расширение в Chrome Web Store (на проверке)
- [ ] Edge Add-ons и Firefox
- [ ] Сборки для macOS и Linux
- [ ] Экстренный доступ
- [ ] Выпуски с цифровой подписью и автоматические обновления

## Участие в разработке

Сообщения об ошибках, идеи и pull request'ы приветствуются: см. [CONTRIBUTING.md](../../CONTRIBUTING.md). О проблемах безопасности, пожалуйста, сообщайте конфиденциально, как описано в [SECURITY.md](../../SECURITY.md).

## Конфиденциальность

В OpenPassword нет телеметрии и учётной записи. Приложение выходит в сеть только для того, что вы можете видеть и отключить: значки сайтов, проверка утёкших паролей (ваш ПК покидают только первые 5 символов хеша), публичный список взломанных сайтов и, если вы её включите, проверка раскрытых адресов электронной почты. См. [политику конфиденциальности](../../PRIVACY.md).

## Лицензия

[MIT](../../LICENSE) © DemiLexor · разработчик: CloudBird Technologies. Название, логотип и значок OpenPassword находятся в [`docs/brand/`](../brand).
