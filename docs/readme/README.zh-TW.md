<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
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

<img alt="OpenPassword：一款本機、開放原始碼的密碼管理工具" src="../brand/banner.png" width="100%">

<p align="center">
  <b>你的密碼，留在你自己的電腦上。加密、開放原始碼，不需帳號，也不需訂閱。</b><br>
  密碼、一次性驗證碼、通行金鑰、卡片、筆記和 SSH 金鑰全都放在同一個保險庫裡，除非你同意，否則它永遠不會離開你的電腦。<br>
  以 Rust 撰寫。能在瀏覽器中自動填入、透過 Windows Hello 解鎖，並安全地與家人或團隊分享。
</p>

<p align="center"><sub>開發者： <b>CloudBird Technologies</b> · 維護者： <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 道秘密</h3>主密碼 + 128 位元 Secret Key（祕密金鑰）<br><sub>少了任何一個，被偷走的保險庫檔案都毫無用處</sub></td>
    <td align="center" width="25%"><h3>100%</h3>磁碟上的資料全部加密<br><sub>標題、網址、標籤和保險庫名稱也一樣</sub></td>
    <td align="center" width="25%"><h3>0</h3>需要的伺服器或帳號<br><sub>同步採用端對端加密</sub></td>
    <td align="center" width="25%"><h3>90</h3>項端對端測試<br><sub>在真實的 Chrome 與真實的終端機中執行</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="下載次數" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 與 11，x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="以 Rust 撰寫" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT 授權" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="下載 Windows 版（x64）" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI 套件" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Chrome 擴充功能" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="從原始碼建置" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>適用於 Windows 10 與 11 的安裝程式，不需要系統管理員權限。MSI 套件則是給需要大量部署軟體的 IT 部門使用。<br>Chrome 擴充功能適用於 Chrome、Edge、Brave 及其他 Chromium 瀏覽器；商店頁面正在接受 Google 審查。</sub>
</p>

> [!NOTE]
> **應用程式介面提供英文與西班牙文**（**Settings › General › Language**，即「設定 › 一般 › 語言」）；本頁面提供 24 種語言版本。
> 第一次執行時，Windows SmartScreen 可能會顯示「Windows 已保護您的電腦」，因為這個應用程式尚未進行程式碼簽署：請點選
> **其他資訊**，再點選**仍要執行**。

## 0.2.0 版的新功能

- **瀏覽器擴充功能即將上架 [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**（正在接受 Google 審查），換上全新外觀，各處都改用 OpenPassword 圖示。
- **擴充功能內建密碼產生器**：隨機密碼或 PIN 碼，可設定長度、數字和符號，附強度列，按下 **Fill**（填入）即可直接填入頁面。
- **也能填入單獨的電子郵件和使用者名稱欄位**：例如登入的第一步、重設密碼頁面，以及只能從標籤辨識的欄位。
- **在現代網站上儲存新帳號**，即使網站用 JavaScript 註冊或登入；密碼變更時會提供 **Update**（更新）或 **Save as new**（另存為新項目）。
- **「使用 Google、Facebook、Apple、Microsoft、GitHub… 登入」**：OpenPassword 會記住你在哪些網站使用這種方式，並替你按下那個按鈕。
- 設定中新增**關於**區塊，發行者為 CloudBird Technologies。

0.1.0 是第一個公開版本：電腦上的加密保險庫、Windows Hello、分享與群組、Watchtower、旅行模式、開發者工具，以及從 1Password、Bitwarden、瀏覽器、KeePass 和 LastPass 匯入。

完整清單請見 [CHANGELOG.md](../../CHANGELOG.md)。

## 螢幕截圖

| | |
|---|---|
| ![主視窗](../screenshots/main.png) **所有項目**，支援搜尋、我的最愛和標籤 | ![深色模式](../screenshots/dark.png) **深色模式**、一次性驗證碼和通行金鑰 |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**：安全評分與外洩偵測 | ![分享](../screenshots/sharing.png) **分享**：聯絡人以及家庭或工作群組 |
| ![新增項目](../screenshots/new-item.png) **新增項目**，內建密碼產生器 | ![設定](../screenshots/settings.png) **設定**：安全性、同步、瀏覽器、開發者 |
| ![解鎖](../screenshots/unlock.png) 用主密碼或 Windows Hello **解鎖** | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**：給開發者的雜湊與加密工具 |

## 瀏覽器擴充功能

OpenPassword 擴充功能可在 **Chrome、Edge、Brave** 及其他 Chromium 瀏覽器中填入你的登入資訊、通行金鑰和一次性驗證碼，並儲存新的登入資訊。它與桌面應用程式搭配運作：你的保險庫永遠不會離開你的電腦。

| | |
|---|---|
| ![一鍵登入](../chrome-web-store/images/en/1-autofill.png) **一鍵登入**：OpenPassword 按鈕會出現在登入欄位內 | ![密碼產生器](../chrome-web-store/images/en/2-generator.png) 用工具列中的產生器建立**高強度密碼** |
| ![通行金鑰](../chrome-web-store/images/en/3-passkeys.png) **通行金鑰**：建立通行金鑰，不用密碼就能登入 | ![工具列彈出視窗](../chrome-web-store/images/en/4-popup.png) 工具列中顯示**這個網站的登入資訊**：填入或複製 |
| ![儲存提示](../chrome-web-store/images/en/5-private.png) 經你同意後**儲存新的登入資訊**，並更新已變更的密碼 | |

<a id="install-and-connect-it"></a>

### 安裝並連線

1. 安裝 [OpenPassword 應用程式](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe)並建立你的保險庫。
2. 在應用程式中開啟 **Settings › Browser extension**（設定 › 瀏覽器擴充功能），並開啟 **Chrome and Edge integration**（Chrome 與 Edge 整合）。
3. 從 **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** 加入擴充功能。Edge 和 Brave 也能從那裡安裝。
   在 Google 完成審查之前，請使用應用程式隨附的副本：在同一個設定頁面中按下 **Open folder**（開啟資料夾），前往 `chrome://extensions`，開啟**開發人員模式**，選擇**載入未封裝項目**並選取該資料夾。
4. 點選工具列上的 OpenPassword 圖示（可用拼圖圖示將它釘選），然後按下 **Connect**（連線）。應用程式會顯示一組代碼：如果兩邊相同，請在應用程式中按下 **Allow**（允許）。

就這樣。圖示會顯示你在目前網站有幾筆登入資訊；應用程式鎖定時則顯示鎖頭 🔒。

### 使用方式

- **填入登入資訊：** 點選使用者名稱、電子郵件或密碼欄位，再按下欄位內的 OpenPassword 按鈕，或按 <kbd>Alt</kbd>+<kbd>↓</kbd>，然後選擇帳號。<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> 會立即填入最符合的登入資訊。
- **兩步驟驗證碼：** 在一次性驗證碼欄位中，選單會填入目前的驗證碼；填入登入資訊時，如果頁面要求，驗證碼也會一併填入。
- **新帳號：** 在註冊表單中，選單會建議一組高強度密碼。當你送出含有新密碼或已變更密碼的表單時，OpenPassword 會詢問 **Save**（儲存）、**Update**（更新）或 **Save as new**（另存為新項目）。
- **「使用 Google/Facebook/… 登入」：** 你在某個網站使用過這種方式後，OpenPassword 會詢問是否記住。下次選單會顯示 *Sign in with Google*（使用 Google 登入），並替你按下網站上的按鈕。
- **通行金鑰：** 當網站要求建立或使用通行金鑰時，OpenPassword 會提議將它儲存在你的保險庫中，或用它幫你登入。*Use another method*（使用其他方式）會交給瀏覽器處理。
- **工具列彈出視窗：** 這個網站的登入資訊（填入、複製使用者名稱、密碼或 2FA 驗證碼）以及密碼產生器。複製的機密資料會自動從剪貼簿中清除。

### 運作方式

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- 擴充功能**本身不存放任何密碼**，也**不與任何伺服器**通訊。它透過 Chrome 原生訊息傳遞（native messaging）向你電腦上的應用程式詢問，所用的通道採端對端加密，並以你確認過的代碼完成配對。
- 登入資訊只會在其所屬的網站上提供（相同的可註冊網域，`https` 的登入資訊絕不會用在 `http` 上）。網站位址來自瀏覽器而非頁面，應用程式還會再檢查一次。
- 頁面載入時不會填入任何內容：只有在你點選、使用快速鍵或彈出視窗之後才會填入。它的按鈕位於封閉的 shadow root 中，頁面無法讀取或點選。
- 你隨時可以在 **Settings › Browser extension**（設定 › 瀏覽器擴充功能）中撤銷某個瀏覽器。

詳細資訊請見 [docs/SECURITY.md](../SECURITY.md) 和 [PRIVACY.md](../../PRIVACY.md)。

## 功能介紹

- **保險庫。** 各種類型的項目、自訂欄位、標籤、我的最愛、封存、密碼歷程記錄、最大 25 MB 的附件、多個保險庫，以及每日加密備份（還能同步鏡像到第二顆磁碟）。
- **瀏覽器。** 登入欄位內的選單、鍵盤填入（<kbd>Alt</kbd>+<kbd>↓</kbd>）、儲存與更新提示、兩階段登入、註冊表單的密碼產生器、一次性驗證碼、通行金鑰，以及顯示目前網站登入資訊的徽章。它只會與你自己電腦上的應用程式溝通。
- **解鎖。** 主密碼加上 Secret Key、Windows Hello，以及在閒置、按下 <kbd>Win</kbd>+<kbd>L</kbd>、睡眠和（可選）最小化時自動鎖定。複製的機密資料不會留在剪貼簿歷程記錄中，並會自動清除。
- **分享。** 附有安全碼、可當面核對的聯絡人卡片，可設定到期的 `.opshare` 套件，以及成員分為「可編輯」與「唯讀」的群組。移除成員時會更換群組金鑰。
- **同步。** 在同一個網路中的裝置之間同步，全程端對端加密，不需要任何伺服器；可從任何已同步的裝置復原。
- **Watchtower。** 安全評分、絕不傳送你密碼的外洩檢查、遭入侵的網站、兩步驟驗證（2FA）與通行金鑰的涵蓋情形，以及可選的每日檢查。
- **旅行模式。** 標記可以安全帶著出門的保險庫；其餘的保險庫會離開電腦，直到你回來為止。
- **開發者。** SSH 代理程式（金鑰永遠不會離開保險庫，每個終端機都需在應用程式中核准）、`opw read`、`opw run`、`opw inject`、相容 1Password 的 `op://` 參照，以及 PassEncrypt（bcrypt、Argon2id、SHA、HMAC、AES）。

<details>
<summary><b>30 秒認識開發者工具</b></summary>

在 **Settings › Developer**（設定 › 開發者）中開啟。終端機第一次要求機密資料時，OpenPassword 會請你確認是否允許。

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## 安全性

- **Argon2id**（256 MiB）會將你的主密碼和 **Secret Key** 轉換成開啟帳號的金鑰；Secret Key 在你的電腦上產生，並儲存在 Windows 認證管理員以及可列印的 Emergency Kit（緊急應變套件）中。
- 每一筆記錄都以 **XChaCha20-Poly1305** 加密並與其位置綁定，因此記錄無法在不被察覺的情況下被調換或回溯；完整性清單能偵測到在應用程式之外被修改的檔案。
- 應用程式視窗在嚴格的內容安全性原則（Content-Security-Policy）下執行，沒有網路存取權，也無法存取檔案；保險庫鎖定時，金鑰會從記憶體中清除。
- 分享、群組和同步都採用**端對端加密**並經過簽署。存放這些檔案的一方（雲端資料夾、你的網路）只看得到密文。

完整的設計說明，包括 OpenPassword 無法保護你的情況，請見 [docs/SECURITY.md](../SECURITY.md)。

## 安裝

**安裝程式：** 下載 [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) 並執行。它只會為你的使用者帳戶安裝，因此不會要求系統管理員權限，並會把 OpenPassword 加入「開始」功能表。要移除時，和其他應用程式一樣到**設定 → 應用程式**中解除安裝即可。企業部署另有 [MSI 套件](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi)可用。

第一次開啟時，OpenPassword 會建立你的保險庫和 **Secret Key**。請列印或儲存 Emergency Kit：沒有主密碼和 Secret Key，任何人（包括你自己）都無法開啟保險庫。

**瀏覽器擴充功能：** 請見[安裝並連線](#install-and-connect-it)：可從 [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj) 安裝，或使用應用程式隨附的副本。

需要 Windows 10 或 11（64 位元）及 WebView2 執行階段，兩者皆已內建。保險庫位於 `%LOCALAPPDATA%\com.cloudbird.openpassword`。

<a id="build-from-source"></a>

### 從原始碼建置

你需要 [Rust](https://rustup.rs)（stable 版）、[Node.js](https://nodejs.org) 20 或更新版本，以及 Visual Studio C++ 建置工具。

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

瀏覽器測試會操控真實的 Chrome，針對應用程式的測試副本執行：請見 [tools/extension-e2e](../../tools/extension-e2e/README.md)。

<details>
<summary><b>專案結構</b></summary>

| 資料夾 | 內容 |
|---|---|
| `crates/op-core` | 加密、保險庫檔案、同步記錄、分享、群組、旅行模式、通行金鑰、SSH、匯入、TOTP 和產生器，附測試 |
| `crates/op-1password` | 從 1Password 帳號直接匯入 |
| `apps/desktop/src-tauri` | 應用程式的 Rust 端：命令、Windows Hello、鑰匙圈、剪貼簿、自動鎖定、區域網路同步、瀏覽器橋接、SSH 代理程式、CLI 伺服器 |
| `apps/desktop/src` | 使用者介面（React + TypeScript） |
| `apps/extension` | Chrome/Edge 擴充功能（Manifest V3、純 JavaScript，不需建置步驟） |
| `apps/cli` | `opw` 命令列工具 |
| `tools` | 瀏覽器與開發者工具的端對端測試，以及舊版 OpenPassword 伺服器的匯出工具 |

</details>

## 開發藍圖

- [ ] 透過雲端資料夾在你自己的裝置之間同步
- [ ] 可自行架設的零知識同步伺服器
- [ ] Android 與 iOS 應用程式
- [x] 在 Chrome Web Store 上架（審查中）
- [ ] Edge 附加元件與 Firefox
- [ ] macOS 與 Linux 版本
- [ ] 緊急存取
- [ ] 經程式碼簽署的版本與自動更新

## 參與貢獻

歡迎回報錯誤、提出想法和發送 Pull Request：請見 [CONTRIBUTING.md](../../CONTRIBUTING.md)。若發現安全性問題，請依照 [SECURITY.md](../../SECURITY.md) 中的說明私下回報。

## 隱私權

OpenPassword 沒有遙測，也不需要帳號。它只會為了你看得到、也能關閉的功能連上網路：網站圖示、外洩密碼檢查（只有雜湊值的前 5 個字元會離開你的電腦）、公開的外洩網站清單，以及（若你開啟）外洩電子郵件檢查。請見[隱私權政策](../../PRIVACY.md)。

## 授權

[MIT](../../LICENSE) © DemiLexor · 開發者： CloudBird Technologies。OpenPassword 的名稱、標誌和圖示位於 [`docs/brand/`](../brand)。
