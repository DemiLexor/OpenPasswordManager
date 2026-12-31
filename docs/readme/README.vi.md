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
  <b>Tiếng Việt</b> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: trình quản lý mật khẩu cục bộ và mã nguồn mở" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Mật khẩu của bạn, trên máy tính của bạn. Được mã hóa, mã nguồn mở, không cần tài khoản và không thu phí định kỳ.</b><br>
  Mật khẩu, mã dùng một lần, khóa truy cập (passkey), thẻ, ghi chú và khóa SSH trong cùng một kho, không bao giờ rời khỏi PC của bạn trừ khi bạn cho phép.<br>
  Viết bằng Rust. Tự động điền trong trình duyệt, mở khóa bằng Windows Hello và chia sẻ an toàn với gia đình hoặc nhóm của bạn.
</p>

<p align="center"><sub>Phát triển bởi <b>CloudBird Technologies</b> · duy trì bởi <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 bí mật</h3>mật khẩu chính + Secret Key 128 bit<br><sub>tệp kho bị đánh cắp sẽ vô dụng nếu thiếu một trong hai</sub></td>
    <td align="center" width="25%"><h3>100%</h3>được mã hóa trên ổ đĩa<br><sub>kể cả tiêu đề, URL, thẻ và tên kho</sub></td>
    <td align="center" width="25%"><h3>0</h3>máy chủ hay tài khoản cần thiết<br><sub>đồng bộ được mã hóa đầu cuối</sub></td>
    <td align="center" width="25%"><h3>90</h3>bài kiểm thử đầu cuối<br><sub>trên Chrome thật và terminal thật</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Phiên bản mới nhất" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Lượt tải xuống" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 và 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Viết bằng Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Giấy phép MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Tải xuống cho Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Gói MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Tiện ích Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Biên dịch từ mã nguồn" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Trình cài đặt cho Windows 10 và 11, không cần quyền quản trị viên. Gói MSI dành cho bộ phận IT triển khai phần mềm.<br>Tiện ích Chrome hoạt động với Chrome, Edge, Brave và các trình duyệt Chromium khác; trang của tiện ích trên cửa hàng đang được Google xét duyệt.</sub>
</p>

> [!NOTE]
> **Ứng dụng có sẵn bằng tiếng Anh và tiếng Tây Ban Nha** (Settings › General › Language); trang này có sẵn bằng 24 ngôn ngữ.
> Lần đầu chạy, Windows SmartScreen có thể hiện thông báo "Windows protected your PC" vì ứng dụng chưa được ký mã: hãy nhấp
> **More info**, rồi chọn **Run anyway**.

## Có gì mới trong 0.2.0

- **Tiện ích trình duyệt đang trên đường lên [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (đang được Google xét duyệt), với giao diện mới và biểu tượng OpenPassword ở khắp nơi.
- **Trình tạo mật khẩu ngay trong tiện ích**: mật khẩu ngẫu nhiên hoặc mã PIN, độ dài, chữ số và ký hiệu, thanh đo độ mạnh, và nút **Fill** (Điền) để đưa thẳng vào trang.
- **Điền cả những ô e-mail và tên người dùng đứng riêng**: bước đầu tiên của quá trình đăng nhập, trang đặt lại mật khẩu và những ô chỉ nhận biết được qua nhãn của chúng.
- **Lưu tài khoản mới trên các trang web hiện đại** đăng ký hoặc đăng nhập bằng JavaScript; khi mật khẩu thay đổi, tiện ích đề nghị **Update** (Cập nhật) hoặc **Save as new** (Lưu thành mục mới).
- **"Đăng nhập bằng Google, Facebook, Apple, Microsoft, GitHub…"**: OpenPassword ghi nhớ những trang bạn dùng cách này và nhấn nút đó thay cho bạn.
- Mục **About** (Giới thiệu) trong Cài đặt, và CloudBird Technologies là nhà phát hành.

0.1.0 là bản phát hành công khai đầu tiên: kho được mã hóa trên PC của bạn, Windows Hello, chia sẻ và nhóm, Watchtower, Chế độ Du lịch, công cụ cho nhà phát triển và nhập dữ liệu từ 1Password, Bitwarden, các trình duyệt, KeePass và LastPass.

Danh sách đầy đủ có trong [CHANGELOG.md](../../CHANGELOG.md).

## Ảnh chụp màn hình

| | |
|---|---|
| ![Cửa sổ chính](../screenshots/main.png) **Tất cả các mục của bạn** với tìm kiếm, mục yêu thích và thẻ | ![Chế độ tối](../screenshots/dark.png) **Chế độ tối**, mã dùng một lần và passkey |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: điểm bảo mật và phát hiện rò rỉ | ![Chia sẻ](../screenshots/sharing.png) **Chia sẻ**: liên hệ và nhóm gia đình hoặc công việc |
| ![Mục mới](../screenshots/new-item.png) **Mục mới** với trình tạo mật khẩu | ![Cài đặt](../screenshots/settings.png) **Cài đặt**: bảo mật, đồng bộ, trình duyệt, nhà phát triển |
| ![Mở khóa](../screenshots/unlock.png) **Mở khóa** bằng mật khẩu chính hoặc Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hàm băm và mã hóa cho nhà phát triển |

## Tiện ích trình duyệt

Tiện ích OpenPassword điền thông tin đăng nhập, passkey và mã dùng một lần của bạn trong **Chrome, Edge, Brave** và các trình duyệt Chromium khác, đồng thời lưu những thông tin mới. Tiện ích hoạt động cùng ứng dụng máy tính: kho của bạn không bao giờ rời khỏi PC.

| | |
|---|---|
| ![Đăng nhập chỉ với một cú nhấp](../chrome-web-store/images/en/1-autofill.png) **Một cú nhấp để đăng nhập**: nút OpenPassword xuất hiện ngay trong ô đăng nhập | ![Trình tạo mật khẩu](../chrome-web-store/images/en/2-generator.png) **Mật khẩu mạnh** với trình tạo mật khẩu trên thanh công cụ |
| ![Passkey](../chrome-web-store/images/en/3-passkeys.png) **Passkey**: tạo và đăng nhập không cần mật khẩu | ![Cửa sổ bật lên trên thanh công cụ](../chrome-web-store/images/en/4-popup.png) **Thông tin đăng nhập của trang này** trên thanh công cụ: điền hoặc sao chép |
| ![Lời nhắc lưu](../chrome-web-store/images/en/5-private.png) **Lưu thông tin đăng nhập mới** khi bạn đồng ý, và cập nhật mật khẩu đã thay đổi | |

<a id="install-and-connect-it"></a>

### Cài đặt và kết nối

1. Cài [ứng dụng OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) và tạo kho của bạn.
2. Trong ứng dụng, mở **Settings › Browser extension** (Cài đặt › Tiện ích trình duyệt) và bật **Chrome and Edge integration** (Tích hợp Chrome và Edge).
3. Thêm tiện ích từ **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge và Brave cũng có thể cài đặt từ đó.
   Cho đến khi Google xét duyệt xong, hãy dùng bản đi kèm ứng dụng: nhấn **Open folder** (Mở thư mục) ngay trên trang cài đặt đó, truy cập `chrome://extensions`, bật **Chế độ dành cho nhà phát triển**, chọn **Tải tiện ích đã giải nén** và chọn thư mục đó.
4. Nhấp vào biểu tượng OpenPassword trên thanh công cụ (ghim nó bằng biểu tượng mảnh ghép) và nhấn **Connect** (Kết nối). Ứng dụng hiển thị một mã: nếu mã giống nhau ở cả hai bên, hãy nhấn **Allow** (Cho phép) trong ứng dụng.

Vậy là xong. Biểu tượng cho biết bạn có bao nhiêu thông tin đăng nhập cho trang đang mở, hoặc hiện ổ khóa 🔒 khi ứng dụng đang khóa.

### Cách sử dụng

- **Điền thông tin đăng nhập:** nhấp vào ô tên người dùng, e-mail hoặc mật khẩu và nhấn nút OpenPassword bên trong, hoặc nhấn <kbd>Alt</kbd>+<kbd>↓</kbd>, rồi chọn tài khoản. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> điền ngay kết quả khớp nhất.
- **Mã xác thực hai yếu tố:** trong ô mã dùng một lần, menu điền mã hiện tại; khi bạn điền thông tin đăng nhập, mã cũng được điền nếu trang yêu cầu.
- **Tài khoản mới:** trong biểu mẫu đăng ký, menu gợi ý một mật khẩu mạnh. Khi bạn gửi biểu mẫu với mật khẩu mới hoặc đã thay đổi, OpenPassword hỏi **Save** (Lưu), **Update** (Cập nhật) hay **Save as new** (Lưu thành mục mới).
- **"Đăng nhập bằng Google/Facebook/…":** sau khi bạn dùng cách này trên một trang, OpenPassword đề nghị ghi nhớ. Lần sau menu sẽ hiện *Sign in with Google* và nhấn nút của trang thay cho bạn.
- **Passkey:** khi một trang yêu cầu tạo hoặc dùng passkey, OpenPassword đề nghị lưu nó vào kho của bạn hoặc đăng nhập cho bạn bằng nó. *Use another method* (Dùng phương thức khác) chuyển việc này cho trình duyệt.
- **Cửa sổ bật lên trên thanh công cụ:** thông tin đăng nhập của trang này (điền, sao chép tên người dùng, mật khẩu hoặc mã 2FA) và trình tạo mật khẩu. Bí mật đã sao chép được tự động xóa khỏi bảng nhớ tạm.

### Cách hoạt động

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- Tiện ích **không có mật khẩu riêng** và **không giao tiếp với máy chủ nào**. Nó hỏi ứng dụng trên PC của bạn, thông qua Chrome native messaging, qua một kênh được mã hóa đầu cuối và ghép đôi bằng mã bạn đã xác nhận.
- Thông tin đăng nhập chỉ được đề xuất trên đúng trang mà nó thuộc về (cùng tên miền có thể đăng ký, thông tin đăng nhập `https` không bao giờ dùng trên `http`). Địa chỉ trang lấy từ trình duyệt, không bao giờ từ trang web, và ứng dụng kiểm tra lại một lần nữa.
- Không có gì được điền khi trang tải: chỉ sau khi bạn nhấp, dùng phím tắt hoặc cửa sổ bật lên. Các nút của tiện ích nằm trong một closed shadow root mà trang web không thể đọc hay nhấp vào.
- Thu hồi quyền của một trình duyệt bất cứ lúc nào trong **Settings › Browser extension**.

Chi tiết có trong [docs/SECURITY.md](../SECURITY.md) và [PRIVACY.md](../../PRIVACY.md).

## Tính năng

- **Kho.** Đủ mọi loại mục, trường tùy chỉnh, thẻ, mục yêu thích, lưu trữ, lịch sử mật khẩu, tệp đính kèm đến 25 MB, nhiều kho và bản sao lưu hằng ngày được mã hóa, có thể sao chép thêm sang ổ đĩa thứ hai.
- **Trình duyệt.** Menu ngay trong ô đăng nhập, điền bằng bàn phím (<kbd>Alt</kbd>+<kbd>↓</kbd>), lời nhắc lưu và cập nhật, đăng nhập hai bước, trình tạo mật khẩu cho biểu mẫu đăng ký, mã dùng một lần, passkey và huy hiệu hiển thị thông tin đăng nhập của trang hiện tại. Tiện ích chỉ giao tiếp với ứng dụng trên chính PC của bạn.
- **Mở khóa.** Mật khẩu chính kèm Secret Key, Windows Hello, tự động khóa khi không hoạt động, khi nhấn <kbd>Win</kbd>+<kbd>L</kbd>, khi ngủ và (tùy chọn) khi thu nhỏ. Bí mật đã sao chép không bị lưu vào lịch sử bảng nhớ tạm và được tự động xóa.
- **Chia sẻ.** Thẻ liên hệ có mã an toàn để đối chiếu trực tiếp, gói `.opshare` có thể hết hạn, và nhóm với thành viên "can edit" và "read only". Khi xóa một người, khóa của nhóm sẽ được thay đổi.
- **Đồng bộ.** Giữa các thiết bị của bạn trong cùng mạng, mã hóa đầu cuối và không cần máy chủ nào; khôi phục từ bất kỳ thiết bị nào đã đồng bộ.
- **Watchtower.** Điểm bảo mật, kiểm tra rò rỉ mà không bao giờ gửi mật khẩu của bạn đi, trang web bị xâm phạm, mức độ phủ của 2FA và passkey, cùng tùy chọn kiểm tra hằng ngày.
- **Chế độ Du lịch.** Đánh dấu những kho an toàn để mang theo khi đi du lịch; số còn lại sẽ rời khỏi PC cho đến khi bạn trở về.
- **Nhà phát triển.** SSH agent (khóa không bao giờ rời khỏi kho, mỗi terminal phải được phê duyệt trong ứng dụng), `opw read`, `opw run`, `opw inject`, tham chiếu `op://` từ 1Password và PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Công cụ cho nhà phát triển trong 30 giây</b></summary>

Bật chúng trong **Settings › Developer** (Cài đặt › Nhà phát triển). Lần đầu một terminal yêu cầu bí mật, OpenPassword sẽ hỏi bạn có cho phép hay không.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Bảo mật

- **Argon2id** (256 MiB) biến mật khẩu chính và **Secret Key** (Khóa bí mật) của bạn thành khóa mở tài khoản; Secret Key được tạo trên PC của bạn và lưu trong Windows Credential Manager cũng như trong Emergency Kit (Bộ khẩn cấp) có thể in ra của bạn.
- Mỗi bản ghi được mã hóa bằng **XChaCha20-Poly1305** và gắn với vị trí của nó, nên không thể tráo đổi hay khôi phục về phiên bản cũ mà không bị phát hiện; một bản kê toàn vẹn sẽ phát hiện các tệp bị chỉnh sửa bên ngoài ứng dụng.
- Cửa sổ ứng dụng chạy dưới Content-Security-Policy nghiêm ngặt, không có quyền truy cập mạng và không có quyền truy cập tệp; khóa được xóa khỏi bộ nhớ khi kho bị khóa.
- Chia sẻ, nhóm và đồng bộ đều được **mã hóa đầu cuối** và ký số. Bên lưu trữ các tệp (thư mục đám mây, mạng của bạn) chỉ thấy bản mã.

Toàn bộ thiết kế, bao gồm cả những gì OpenPassword không thể bảo vệ bạn, có trong [docs/SECURITY.md](../SECURITY.md).

## Cài đặt

**Trình cài đặt:** tải [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) về và chạy. Nó chỉ cài cho người dùng của bạn nên không yêu cầu quyền quản trị viên, và thêm OpenPassword vào menu Start. Gỡ bỏ trong **Cài đặt → Ứng dụng** như mọi ứng dụng khác. Để triển khai trong doanh nghiệp còn có [gói MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Lần đầu mở, OpenPassword sẽ tạo kho và **Secret Key** của bạn. Hãy in hoặc lưu Emergency Kit: thiếu mật khẩu chính và Secret Key thì không ai, kể cả bạn, có thể mở được kho.

**Tiện ích trình duyệt:** xem [Cài đặt và kết nối](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), hoặc bản đi kèm ứng dụng.

Yêu cầu Windows 10 hoặc 11 (64 bit) có WebView2 runtime, vốn đã có sẵn trên cả hai. Kho được lưu tại `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Biên dịch từ mã nguồn

Bạn cần [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 trở lên và bộ công cụ build C++ của Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Các bài kiểm thử trình duyệt điều khiển một Chrome thật trên bản sao thử nghiệm của ứng dụng: xem [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Cấu trúc dự án</b></summary>

| Thư mục | Nội dung |
|---|---|
| `crates/op-core` | Mã hóa, tệp kho, bản ghi đồng bộ, chia sẻ, nhóm, Chế độ Du lịch, passkey, SSH, nhập dữ liệu, TOTP và trình tạo mật khẩu, kèm kiểm thử |
| `crates/op-1password` | Nhập trực tiếp từ tài khoản 1Password |
| `apps/desktop/src-tauri` | Phần Rust của ứng dụng: lệnh, Windows Hello, keychain, bảng nhớ tạm, tự động khóa, đồng bộ LAN, cầu nối trình duyệt, SSH agent, máy chủ CLI |
| `apps/desktop/src` | Giao diện (React + TypeScript) |
| `apps/extension` | Tiện ích Chrome/Edge (Manifest V3, JavaScript thuần, không cần bước build) |
| `apps/cli` | Công cụ dòng lệnh `opw` |
| `tools` | Kiểm thử đầu cuối cho trình duyệt và công cụ nhà phát triển, cùng công cụ xuất dữ liệu cho máy chủ OpenPassword cũ |

</details>

## Lộ trình

- [ ] Đồng bộ qua thư mục đám mây giữa các thiết bị của chính bạn
- [ ] Máy chủ đồng bộ zero-knowledge tự lưu trữ
- [ ] Ứng dụng Android và iOS
- [x] Tiện ích trên Chrome Web Store (đang xét duyệt)
- [ ] Edge Add-ons và Firefox
- [ ] Bản dựng cho macOS và Linux
- [ ] Truy cập khẩn cấp
- [ ] Bản phát hành được ký mã và cập nhật tự động

## Đóng góp

Chúng tôi hoan nghênh báo cáo lỗi, ý tưởng và pull request: xem [CONTRIBUTING.md](../../CONTRIBUTING.md). Vui lòng báo cáo các vấn đề bảo mật một cách riêng tư như hướng dẫn trong [SECURITY.md](../../SECURITY.md).

## Quyền riêng tư

OpenPassword không có telemetry và không cần tài khoản. Ứng dụng chỉ kết nối mạng cho những việc bạn có thể thấy và tắt: biểu tượng trang web, kiểm tra mật khẩu bị rò rỉ (chỉ 5 ký tự đầu của một hàm băm rời khỏi PC của bạn), danh sách công khai các trang web bị xâm phạm và, nếu bạn bật, kiểm tra e-mail bị lộ. Xem [chính sách quyền riêng tư](../../PRIVACY.md).

## Giấy phép

[MIT](../../LICENSE) © DemiLexor · phát triển bởi CloudBird Technologies. Tên, logo và biểu tượng OpenPassword nằm trong [`docs/brand/`](../brand).
