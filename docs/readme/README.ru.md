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
    <td align="center" width="25%"><h3>79</h3>сквозных теста<br><sub>в настоящем Chrome и настоящих терминалах</sub></td>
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
  <a href="#build-from-source"><img alt="Сборка из исходного кода" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Установщик для Windows 10 и 11, права администратора не нужны. MSI предназначен для ИТ-отделов, которые развёртывают программы.</sub>
</p>

> [!NOTE]
> **Приложение доступно на английском и испанском языках** (Settings › General › Language); эта страница доступна на 24 языках.
> При первом запуске Windows SmartScreen может показать сообщение «Система Windows защитила ваш компьютер», потому что у приложения пока нет цифровой подписи: нажмите
> **Подробнее**, а затем **Выполнить в любом случае**.

## Что нового в версии 0.1.0

Первый публичный выпуск:

- **Зашифрованное хранилище на вашем ПК**: логины, одноразовые коды (TOTP), ключи доступа (passkeys), банковские карты, банковские счета, личные данные, защищённые заметки, Wi-Fi, серверы, SSH-ключи и вложения — в любом количестве хранилищ.
- **Расширение для браузера** Chrome и Edge: заполняет логины и одноразовые коды из меню прямо в поле, предлагает сохранить или обновить пароли, генерирует надёжные пароли, а также **создаёт и использует ключи доступа**.
- **Windows Hello**: разблокировка по лицу, отпечатку пальца или PIN-коду с помощью ключа, который хранится в TPM-чипе компьютера.
- **Общий доступ**: отправляйте элементы кому угодно по коду или в запечатанном виде конкретному контакту и создавайте **группы** (семья, работа, друзья), которые синхронизируются через папку, которой вы уже делитесь (OneDrive, Google Drive, Dropbox…).
- **Watchtower**: слабые, повторяющиеся и старые пароли, утёкшие пароли (проверка с k-анонимностью), взломанные сайты и раскрытые адреса электронной почты.
- **Режим путешествия**: хранилища, которые не нужны в поездке, удаляются с компьютера и возвращаются по одноразовому коду.
- **Инструменты для разработчиков**: SSH-агент для Git и OpenSSH и утилита командной строки `opw`, позволяющая использовать секреты в скриптах, не записывая их.
- **Импорт** из 1Password (в том числе напрямую из вашей учётной записи), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass и LastPass.

Полный список изменений — в [CHANGELOG.md](../../CHANGELOG.md).

## Скриншоты

| | |
|---|---|
| ![Главное окно](../screenshots/main.png) **Все ваши элементы** с поиском, избранным и метками | ![Тёмная тема](../screenshots/dark.png) **Тёмная тема**, одноразовые коды и ключи доступа |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: оценка безопасности и обнаружение утечек | ![Общий доступ](../screenshots/sharing.png) **Общий доступ**: контакты, семейные и рабочие группы |
| ![Новый элемент](../screenshots/new-item.png) **Новый элемент** с генератором паролей | ![Настройки](../screenshots/settings.png) **Настройки**: безопасность, синхронизация, браузер, разработчик |
| ![Разблокировка](../screenshots/unlock.png) **Разблокировка** мастер-паролем или через Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: хеши и шифрование для разработчиков |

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

**Расширение для браузера:** в **Settings › Browser extension** включите *Chrome and Edge integration* (интеграция с Chrome и Edge) и нажмите *Open folder* (Открыть папку). Перейдите на `chrome://extensions` (или `edge://extensions`), включите **Режим разработчика**, выберите **Загрузить распакованное расширение** и укажите эту папку. Затем щёлкните значок OpenPassword на панели инструментов, нажмите **Connect** (Подключить) и убедитесь, что код совпадает с кодом в приложении.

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
- [ ] Расширение в Chrome Web Store и Edge Add-ons; Firefox
- [ ] Сборки для macOS и Linux
- [ ] Экстренный доступ
- [ ] Выпуски с цифровой подписью и автоматические обновления

## Участие в разработке

Сообщения об ошибках, идеи и pull request'ы приветствуются: см. [CONTRIBUTING.md](../../CONTRIBUTING.md). О проблемах безопасности, пожалуйста, сообщайте конфиденциально, как описано в [SECURITY.md](../../SECURITY.md).

## Конфиденциальность

В OpenPassword нет телеметрии и учётной записи. Приложение выходит в сеть только для того, что вы можете видеть и отключить: значки сайтов, проверка утёкших паролей (ваш ПК покидают только первые 5 символов хеша), публичный список взломанных сайтов и, если вы её включите, проверка раскрытых адресов электронной почты. См. [политику конфиденциальности](../../PRIVACY.md).

## Лицензия

[MIT](../../LICENSE) © DemiLexor · разработчик: CloudBird Technologies. Название, логотип и значок OpenPassword находятся в [`docs/brand/`](../brand).
