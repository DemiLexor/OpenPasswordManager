<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <b>简体中文</b> ·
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
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword：一款本地、开源的密码管理器" src="../brand/banner.png" width="100%">

<p align="center">
  <b>你的密码，留在你自己的电脑上。加密、开源，无需账号，无需订阅。</b><br>
  密码、一次性验证码、通行密钥、银行卡、笔记和 SSH 密钥都存放在同一个密码库中，除非你允许，它永远不会离开你的电脑。<br>
  使用 Rust 编写。可在浏览器中自动填充，支持 Windows Hello 解锁，并能安全地与家人或团队共享。
</p>

<p align="center"><sub>开发者： <b>CloudBird Technologies</b> · 维护者： <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 重秘密</h3>主密码 + 128 位 Secret Key（秘密密钥）<br><sub>缺少任何一个，被盗的密码库文件都毫无用处</sub></td>
    <td align="center" width="25%"><h3>100%</h3>磁盘数据全部加密<br><sub>标题、网址、标签和密码库名称也不例外</sub></td>
    <td align="center" width="25%"><h3>0</h3>需要的服务器或账号<br><sub>同步采用端到端加密</sub></td>
    <td align="center" width="25%"><h3>90</h3>项端到端测试<br><sub>在真实的 Chrome 和真实的终端中运行</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="下载量" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 和 11，x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="使用 Rust 编写" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT 许可证" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="下载 Windows 版（x64）" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI 安装包" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Chrome 扩展" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="从源代码构建" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>适用于 Windows 10 和 11 的安装程序，无需管理员权限。MSI 安装包供需要批量部署软件的 IT 部门使用。<br>Chrome 扩展适用于 Chrome、Edge、Brave 及其他 Chromium 内核浏览器；其商店页面正在接受 Google 审核。</sub>
</p>

> [!NOTE]
> **应用界面提供英文和西班牙文**（**Settings › General › Language**，即“设置 › 常规 › 语言”）；本页面提供 24 种语言版本。
> 首次运行时，Windows SmartScreen 可能会提示“Windows 已保护你的电脑”，因为该应用暂未进行代码签名：请点击
> **更多信息**，然后点击**仍要运行**。

## 0.2.0 版本新功能

- **浏览器扩展即将上架 [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**（正在接受 Google 审核），焕然一新的外观，各处都换上了 OpenPassword 图标。
- **扩展内置密码生成器**：随机密码或 PIN 码，可设置长度、数字和符号，带强度条，点击 **Fill**（填充）即可直接填入页面。
- **也能填充单独的电子邮件和用户名输入框**：例如登录的第一步、密码重置页面，以及只能通过标签识别的输入框。
- **在现代网站上保存新账号**，即使网站使用 JavaScript 注册或登录；密码变更时会提供 **Update**（更新）或 **Save as new**（另存为新项目）。
- **“使用 Google、Facebook、Apple、Microsoft、GitHub……登录”**：OpenPassword 会记住你在哪些网站使用这种方式，并替你点击对应按钮。
- 设置中新增**关于**部分，发布者为 CloudBird Technologies。

0.1.0 是首个公开版本：电脑上的加密密码库、Windows Hello、共享和群组、Watchtower、旅行模式、开发者工具，以及从 1Password、Bitwarden、浏览器、KeePass 和 LastPass 导入。

完整列表见 [CHANGELOG.md](../../CHANGELOG.md)。

## 截图

| | |
|---|---|
| ![主窗口](../screenshots/main.png) **所有项目**，支持搜索、收藏和标签 | ![深色模式](../screenshots/dark.png) **深色模式**、一次性验证码和通行密钥 |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**：安全评分与泄露检测 | ![共享](../screenshots/sharing.png) **共享**：联系人以及家庭或工作群组 |
| ![新建项目](../screenshots/new-item.png) **新建项目**，内置密码生成器 | ![设置](../screenshots/settings.png) **设置**：安全、同步、浏览器、开发者 |
| ![解锁](../screenshots/unlock.png) 使用主密码或 Windows Hello **解锁** | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**：面向开发者的哈希与加密工具 |

## 浏览器扩展

OpenPassword 扩展可在 **Chrome、Edge、Brave** 及其他 Chromium 内核浏览器中填充你的登录信息、通行密钥和一次性验证码，并保存新的登录信息。它与桌面应用协同工作：你的密码库永远不会离开你的电脑。

| | |
|---|---|
| ![一键登录](../chrome-web-store/images/en/1-autofill.png) **一键登录**：OpenPassword 按钮会出现在登录输入框内 | ![密码生成器](../chrome-web-store/images/en/2-generator.png) 使用工具栏中的生成器创建**高强度密码** |
| ![通行密钥](../chrome-web-store/images/en/3-passkeys.png) **通行密钥**：创建通行密钥，无需密码即可登录 | ![工具栏弹出窗口](../chrome-web-store/images/en/4-popup.png) 工具栏中显示**当前网站的登录信息**：填充或复制 |
| ![保存提示](../chrome-web-store/images/en/5-private.png) 经你同意后**保存新的登录信息**，并更新已更改的密码 | |

<a id="install-and-connect-it"></a>

### 安装并连接

1. 安装 [OpenPassword 应用](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe)并创建你的密码库。
2. 在应用中打开 **Settings › Browser extension**（设置 › 浏览器扩展），开启 **Chrome and Edge integration**（Chrome 和 Edge 集成）。
3. 从 **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** 添加扩展。Edge 和 Brave 也可以从那里安装。
   在 Google 完成审核之前，请使用应用自带的副本：在同一设置页面中点击 **Open folder**（打开文件夹），打开 `chrome://extensions`，开启**开发者模式**，选择**加载已解压的扩展程序**并选中该文件夹。
4. 点击工具栏中的 OpenPassword 图标（可通过拼图图标将其固定），然后点击 **Connect**（连接）。应用会显示一个代码：如果两边的代码一致，请在应用中点击 **Allow**（允许）。

就这么简单。图标会显示你在当前网站拥有的登录信息数量；应用锁定时则显示挂锁 🔒。

### 使用方法

- **填充登录信息：** 点击用户名、电子邮件或密码输入框，然后点击框内的 OpenPassword 按钮，或按 <kbd>Alt</kbd>+<kbd>↓</kbd>，再选择账号。<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> 会立即填充最匹配的登录信息。
- **两步验证码：** 在一次性验证码输入框中，菜单会填充当前的验证码；填充登录信息时，如果页面要求，验证码也会一并填入。
- **新账号：** 在注册表单中，菜单会推荐一个高强度密码。当你提交包含新密码或已更改密码的表单时，OpenPassword 会询问 **Save**（保存）、**Update**（更新）或 **Save as new**（另存为新项目）。
- **“使用 Google/Facebook/……登录”：** 你在某个网站上使用这种方式后，OpenPassword 会提出记住它。下次菜单会显示 *Sign in with Google*（使用 Google 登录），并替你点击网站上的按钮。
- **通行密钥：** 当网站要求创建或使用通行密钥时，OpenPassword 会提出将其保存到你的密码库，或用它为你登录。*Use another method*（使用其他方式）会交由浏览器处理。
- **工具栏弹出窗口：** 当前网站的登录信息（填充、复制用户名、密码或两步验证码）以及密码生成器。复制的机密信息会自动从剪贴板中清除。

### 工作原理

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- 扩展**自身不保存任何密码**，也**不与任何服务器**通信。它通过 Chrome 原生消息传递（native messaging）向你电脑上的应用请求数据，所用通道采用端到端加密，并通过你确认过的代码完成配对。
- 登录信息只会在其所属的网站上提供（相同的可注册域名，`https` 登录信息绝不会用于 `http`）。网站地址来自浏览器而非页面，并且应用会再次核对。
- 页面加载时不会填充任何内容：只有在你点击、使用快捷键或弹出窗口之后才会填充。扩展的按钮位于封闭的 shadow root 中，页面无法读取或点击。
- 你可以随时在 **Settings › Browser extension**（设置 › 浏览器扩展）中撤销某个浏览器的授权。

详情请参阅 [docs/SECURITY.md](../SECURITY.md) 和 [PRIVACY.md](../../PRIVACY.md)。

## 功能一览

- **密码库。** 支持各类项目、自定义字段、标签、收藏、归档、密码历史、最大 25 MB 的附件、多个密码库，以及每日加密备份（还可同步镜像到第二块磁盘）。
- **浏览器。** 登录输入框内的菜单、键盘填充（<kbd>Alt</kbd>+<kbd>↓</kbd>）、保存和更新提示、两步登录、注册表单密码生成器、一次性验证码、通行密钥，以及显示当前网站登录信息数量的徽标。它只与你本机上的应用通信。
- **解锁。** 主密码加 Secret Key、Windows Hello，以及在闲置、按下 <kbd>Win</kbd>+<kbd>L</kbd>、睡眠和（可选）最小化时自动锁定。复制的机密信息不会进入剪贴板历史记录，并会被自动清除。
- **共享。** 带有安全码的联系人卡片（可当面核对）、可设置过期时间的 `.opshare` 包，以及成员分为“可编辑”和“只读”的群组。移除成员时会更换群组密钥。
- **同步。** 在同一网络内的设备之间同步，全程端到端加密，无需任何服务器；可从任意已同步的设备恢复。
- **Watchtower。** 安全评分、绝不发送你密码的泄露检查、已被入侵的网站、两步验证（2FA）和通行密钥覆盖情况，以及可选的每日检查。
- **旅行模式。** 标记可以安全随身携带的密码库；其余密码库会离开电脑，直到你回来。
- **开发者。** SSH 代理（密钥永不离开密码库，每个终端都需在应用中批准）、`opw read`、`opw run`、`opw inject`、兼容 1Password 的 `op://` 引用，以及 PassEncrypt（bcrypt、Argon2id、SHA、HMAC、AES）。

<details>
<summary><b>30 秒了解开发者工具</b></summary>

在 **Settings › Developer**（设置 › 开发者）中开启。终端首次请求机密信息时，OpenPassword 会请你确认是否允许。

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## 安全

- **Argon2id**（256 MiB）将你的主密码和 **Secret Key** 转换为打开账号的密钥；Secret Key 在你的电脑上生成，保存在 Windows 凭据管理器以及可打印的 Emergency Kit（应急工具包）中。
- 每条记录都使用 **XChaCha20-Poly1305** 加密并与其位置绑定，因此记录无法在不被察觉的情况下被调换或回滚；完整性清单可发现在应用之外被修改的文件。
- 应用窗口在严格的内容安全策略（Content-Security-Policy）下运行，无网络访问权限，也无法访问文件；密码库锁定时，密钥会从内存中清除。
- 共享、群组和同步均采用**端到端加密**并经过签名。存储这些文件的一方（云文件夹、你的网络）只能看到密文。

完整的设计说明，包括 OpenPassword 无法防护的情况，请参阅 [docs/SECURITY.md](../SECURITY.md)。

## 安装

**安装程序：** 下载 [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) 并运行。它只为当前用户安装，因此不需要管理员权限，并会将 OpenPassword 添加到“开始”菜单。卸载方式与其他应用相同，在**设置 → 应用**中移除即可。面向企业部署，另提供 [MSI 安装包](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi)。

首次打开时，OpenPassword 会创建你的密码库和 **Secret Key**。请打印或保存 Emergency Kit：没有主密码和 Secret Key，任何人（包括你自己）都无法打开密码库。

**浏览器扩展：** 请参阅[安装并连接](#install-and-connect-it)：可从 [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj) 安装，或使用应用自带的副本。

需要 Windows 10 或 11（64 位）及 WebView2 运行时，两个系统均已自带。密码库位于 `%LOCALAPPDATA%\com.cloudbird.openpassword`。

<a id="build-from-source"></a>

### 从源代码构建

你需要 [Rust](https://rustup.rs)（stable 版）、[Node.js](https://nodejs.org) 20 或更高版本，以及 Visual Studio C++ 生成工具。

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

浏览器测试会驱动真实的 Chrome，针对应用的测试副本运行：详见 [tools/extension-e2e](../../tools/extension-e2e/README.md)。

<details>
<summary><b>项目结构</b></summary>

| 文件夹 | 内容 |
|---|---|
| `crates/op-core` | 加密、密码库文件、同步记录、共享、群组、旅行模式、通行密钥、SSH、导入、TOTP 和生成器，附带测试 |
| `crates/op-1password` | 从 1Password 账号直接导入 |
| `apps/desktop/src-tauri` | 应用的 Rust 部分：命令、Windows Hello、钥匙串、剪贴板、自动锁定、局域网同步、浏览器桥接、SSH 代理、CLI 服务器 |
| `apps/desktop/src` | 用户界面（React + TypeScript） |
| `apps/extension` | Chrome/Edge 扩展（Manifest V3，纯 JavaScript，无需构建步骤） |
| `apps/cli` | `opw` 命令行工具 |
| `tools` | 浏览器和开发者工具的端到端测试，以及旧版 OpenPassword 服务器的导出工具 |

</details>

## 路线图

- [ ] 通过云文件夹在你自己的设备之间同步
- [ ] 可自托管的零知识同步服务器
- [ ] Android 和 iOS 应用
- [x] 上架 Chrome Web Store（审核中）
- [ ] Edge 加载项和 Firefox
- [ ] macOS 和 Linux 版本
- [ ] 紧急访问
- [ ] 代码签名的发布版本和自动更新

## 参与贡献

欢迎提交错误报告、想法和拉取请求：请参阅 [CONTRIBUTING.md](../../CONTRIBUTING.md)。如发现安全问题，请按照 [SECURITY.md](../../SECURITY.md) 中的说明私下报告。

## 隐私

OpenPassword 没有遥测，也不需要账号。它只会为你能看到并可以关闭的功能联网：网站图标、泄露密码检查（只有哈希值的前 5 个字符会离开你的电脑）、公开的已泄露网站列表，以及（如果你开启）已泄露电子邮件检查。请参阅[隐私政策](../../PRIVACY.md)。

## 许可证

[MIT](../../LICENSE) © DemiLexor · 开发者： CloudBird Technologies。OpenPassword 的名称、标志和图标位于 [`docs/brand/`](../brand)。
