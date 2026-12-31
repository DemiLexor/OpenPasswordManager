<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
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

<img alt="OpenPassword：ローカルで動くオープンソースのパスワードマネージャー" src="../brand/banner.png" width="100%">

<p align="center">
  <b>あなたのパスワードは、あなたのパソコンに。暗号化され、オープンソースで、アカウントもサブスクリプションも不要です。</b><br>
  パスワード、ワンタイムコード、パスキー、カード、メモ、SSH 鍵をひとつの保管庫にまとめて管理。あなたが許可しない限り、PC の外に出ることはありません。<br>
  Rust で開発。ブラウザーで自動入力し、Windows Hello でロックを解除し、家族やチームと安全に共有できます。
</p>

<p align="center"><sub>開発: <b>CloudBird Technologies</b> · メンテナー: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 つの秘密</h3>マスターパスワード + 128 ビットの Secret Key（シークレットキー）<br><sub>両方がそろわなければ、盗まれた保管庫ファイルは役に立ちません</sub></td>
    <td align="center" width="25%"><h3>100%</h3>ディスク上で暗号化<br><sub>タイトル、URL、タグ、保管庫名も含めて</sub></td>
    <td align="center" width="25%"><h3>0</h3>必要なサーバーやアカウント<br><sub>同期はエンドツーエンドで暗号化</sub></td>
    <td align="center" width="25%"><h3>79</h3>件のエンドツーエンドテスト<br><sub>本物の Chrome と本物のターミナルで実行</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="最新バージョン" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="ダウンロード数" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 / 11、x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Rust 製" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT ライセンス" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Windows 版をダウンロード（x64）" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI パッケージ" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="ソースからビルド" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 / 11 用のインストーラーで、管理者権限は不要です。MSI はソフトウェアを配布する IT 部門向けです。</sub>
</p>

> [!NOTE]
> **アプリは英語とスペイン語に対応しています**（**Settings › General › Language**＝設定 › 一般 › 言語）。このページは 24 の言語で読めます。
> アプリにはまだコード署名がないため、初回起動時に Windows SmartScreen が「Windows によって PC が保護されました」と表示することがあります。その場合は
> **詳細情報** をクリックし、**実行** をクリックしてください。

## 0.1.0 の新機能

最初の公開リリースです。

- **PC 上の暗号化された保管庫**：ログイン情報、ワンタイムコード（TOTP）、パスキー、クレジットカード、銀行口座、個人情報、セキュアメモ、Wi-Fi、サーバー、SSH 鍵、添付ファイルを、好きなだけ多くの保管庫に保存できます。
- Chrome と Edge 向けの**ブラウザー拡張機能**：入力欄の中のメニューからログイン情報とワンタイムコードを入力し、パスワードの保存や更新を提案し、強力なパスワードを生成し、**パスキーの作成と利用**にも対応します。
- **Windows Hello**：顔、指紋、PIN でロックを解除。鍵は PC の TPM チップに保存されます。
- **共有**：コードを使って誰にでもアイテムを送ったり、連絡先宛てに封をして送ったりできます。また、すでに共有しているフォルダー（OneDrive、Google Drive、Dropbox など）を通じて同期される**グループ**（家族、仕事、友人）も作成できます。
- **Watchtower**：弱いパスワード、使い回しのパスワード、古いパスワード、漏洩したパスワード（k-匿名性で確認）、侵害されたウェブサイト、流出したメールアドレスを検出します。
- **トラベルモード**：旅行中に不要な保管庫はパソコンから削除され、ワンタイムコードで元に戻せます。
- **開発者ツール**：Git と OpenSSH 用の SSH エージェントと、シークレットを書き出さずにスクリプトで使える `opw` コマンドラインツール。
- **インポート**：1Password（アカウントから直接も可）、Bitwarden、Chrome、Edge、Brave、Firefox、Safari、KeePass、LastPass から取り込めます。

すべての変更点は [CHANGELOG.md](../../CHANGELOG.md) をご覧ください。

## スクリーンショット

| | |
|---|---|
| ![メインウィンドウ](../screenshots/main.png) 検索、お気に入り、タグに対応した**すべてのアイテム** | ![ダークモード](../screenshots/dark.png) **ダークモード**、ワンタイムコードとパスキー |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**：セキュリティスコアと漏洩検出 | ![共有](../screenshots/sharing.png) **共有**：連絡先と家族・仕事のグループ |
| ![新規アイテム](../screenshots/new-item.png) パスワード生成機能付きの**新規アイテム** | ![設定](../screenshots/settings.png) **設定**：セキュリティ、同期、ブラウザー、開発者 |
| ![ロック解除](../screenshots/unlock.png) マスターパスワードまたは Windows Hello で**ロック解除** | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**：開発者向けのハッシュと暗号化 |

## できること

- **保管庫。** あらゆる種類のアイテム、カスタムフィールド、タグ、お気に入り、アーカイブ、パスワード履歴、最大 25 MB の添付ファイル、複数の保管庫、そして 2 台目のドライブにもミラーできる暗号化された毎日のバックアップ。
- **ブラウザー。** ログイン欄の中のメニュー、キーボードでの入力（<kbd>Alt</kbd>+<kbd>↓</kbd>）、保存・更新の確認、2 段階のサインイン、登録フォーム用のパスワード生成、ワンタイムコード、パスキー、そして現在のサイトのログイン情報を示すバッジ。通信相手はあなたの PC 上のアプリだけです。
- **ロック解除。** マスターパスワードと Secret Key、Windows Hello、一定時間操作がないとき、<kbd>Win</kbd>+<kbd>L</kbd> を押したとき、スリープ時、（必要に応じて）最小化時の自動ロック。コピーしたシークレットはクリップボードの履歴に残らず、自動的に消去されます。
- **共有。** 対面で照合できる安全コード付きの連絡先カード、有効期限を設定できる `.opshare` パッケージ、そして「編集可能」と「閲覧のみ」のメンバーを持つグループ。メンバーを外すと、グループの鍵が変更されます。
- **同期。** 同じネットワーク上にあるあなたのデバイス間で、エンドツーエンドで暗号化し、サーバーを一切使わずに同期。同期済みのどのデバイスからでも復元できます。
- **Watchtower。** セキュリティスコア、パスワードを送信しない漏洩チェック、侵害されたウェブサイト、2 要素認証（2FA）とパスキーの対応状況、そしてオプションの毎日のチェック。
- **トラベルモード。** 旅行に持って行っても安全な保管庫に印を付けると、それ以外は帰ってくるまで PC から外されます。
- **開発者向け。** SSH エージェント（鍵は保管庫から出ず、ターミナルごとにアプリで承認）、`opw read`、`opw run`、`opw inject`、1Password の `op://` 参照、そして PassEncrypt（bcrypt、Argon2id、SHA、HMAC、AES）。

<details>
<summary><b>30 秒でわかる開発者ツール</b></summary>

**Settings › Developer**（設定 › 開発者）で有効にします。ターミナルが初めてシークレットを要求したとき、OpenPassword が許可するかどうかを確認します。

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## セキュリティ

- **Argon2id**（256 MiB）が、マスターパスワードと **Secret Key** から、アカウントを開く鍵を生成します。Secret Key はあなたの PC 上で作成され、Windows 資格情報マネージャーと、印刷できる Emergency Kit（緊急キット）に保存されます。
- すべてのレコードは **XChaCha20-Poly1305** で暗号化され、保存場所に結び付けられているため、気付かれずにレコードを入れ替えたり古い状態に戻したりすることはできません。整合性マニフェストにより、アプリの外で編集されたファイルも検出します。
- ウィンドウは厳格な Content-Security-Policy のもとで、ネットワークにもファイルにもアクセスできない状態で動作します。保管庫がロックされると、鍵はメモリから消去されます。
- 共有、グループ、同期は**エンドツーエンドで暗号化**され、署名されています。ファイルを保存する側（クラウドフォルダーやあなたのネットワーク）に見えるのは暗号文だけです。

OpenPassword が防げないことも含めた設計の全体は [docs/SECURITY.md](../SECURITY.md) にあります。

## インストール

**インストーラー：** [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) をダウンロードして実行します。現在のユーザーだけにインストールされるため管理者権限は求められず、スタートメニューに OpenPassword が追加されます。削除するときは、ほかのアプリと同じく**設定 → アプリ**から行えます。企業での展開用に [MSI パッケージ](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi)も用意しています。

初めて起動すると、OpenPassword が保管庫と **Secret Key** を作成します。Emergency Kit を印刷または保存してください。マスターパスワードと Secret Key がなければ、あなた自身を含めて誰も保管庫を開けません。

**ブラウザー拡張機能：** **Settings › Browser extension**（設定 › ブラウザー拡張機能）で **Chrome and Edge integration**（Chrome と Edge の連携）をオンにし、**Open folder**（フォルダーを開く）を押します。`chrome://extensions`（または `edge://extensions`）を開いて**デベロッパー モード**をオンにし、**パッケージ化されていない拡張機能を読み込む**を選んでそのフォルダーを指定します。次にツールバーの OpenPassword アイコンをクリックして **Connect**（接続）を押し、表示されたコードがアプリのコードと一致することを確認します。

動作には Windows 10 または 11（64 ビット）と WebView2 ランタイムが必要ですが、どちらにも標準で含まれています。保管庫は `%LOCALAPPDATA%\com.cloudbird.openpassword` に保存されます。

<a id="build-from-source"></a>

### ソースからビルド

[Rust](https://rustup.rs)（stable）、[Node.js](https://nodejs.org) 20 以降、Visual Studio C++ ビルドツールが必要です。

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

ブラウザーのテストは、本物の Chrome をアプリのテスト用コピーに対して操作します。詳しくは [tools/extension-e2e](../../tools/extension-e2e/README.md) をご覧ください。

<details>
<summary><b>プロジェクト構成</b></summary>

| フォルダー | 内容 |
|---|---|
| `crates/op-core` | 暗号化、保管庫ファイル、同期レコード、共有、グループ、トラベルモード、パスキー、SSH、インポート、TOTP、パスワード生成（テスト付き） |
| `crates/op-1password` | 1Password アカウントからの直接インポート |
| `apps/desktop/src-tauri` | アプリの Rust 側：コマンド、Windows Hello、キーチェーン、クリップボード、自動ロック、LAN 同期、ブラウザーブリッジ、SSH エージェント、CLI サーバー |
| `apps/desktop/src` | インターフェース（React + TypeScript） |
| `apps/extension` | Chrome/Edge 拡張機能（Manifest V3、素の JavaScript、ビルド不要） |
| `apps/cli` | `opw` コマンドラインツール |
| `tools` | ブラウザーと開発者ツールのエンドツーエンドテスト、旧 OpenPassword サーバー用のエクスポーター |

</details>

## ロードマップ

- [ ] 自分のデバイス間でクラウドフォルダーを通じて同期
- [ ] セルフホスト型のゼロ知識同期サーバー
- [ ] Android アプリと iOS アプリ
- [ ] Chrome ウェブストアと Edge アドオンでの拡張機能公開、Firefox 対応
- [ ] macOS 版と Linux 版
- [ ] 緊急アクセス
- [ ] コード署名付きのリリースと自動アップデート

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。[CONTRIBUTING.md](../../CONTRIBUTING.md) をご覧ください。セキュリティ上の問題は、[SECURITY.md](../../SECURITY.md) に記載の方法で非公開で報告してください。

## プライバシー

OpenPassword にはテレメトリもアカウントもありません。インターネットに接続するのは、あなたが確認でき、オフにもできる機能のためだけです。ウェブサイトのアイコン、漏洩パスワードのチェック（PC の外に出るのはハッシュの先頭 5 文字だけ）、漏洩したウェブサイトの公開リスト、そしてオンにした場合の流出メールアドレスのチェックです。詳しくは[プライバシーポリシー](../../PRIVACY.md)をご覧ください。

## ライセンス

[MIT](../../LICENSE) © DemiLexor · 開発: CloudBird Technologies。OpenPassword の名称、ロゴ、アイコンは [`docs/brand/`](../brand) にあります。
