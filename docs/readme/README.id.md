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
  <b>Bahasa Indonesia</b> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: pengelola kata sandi lokal dan sumber terbuka" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Kata sandi Anda, di komputer Anda. Terenkripsi, sumber terbuka, tanpa akun dan tanpa langganan.</b><br>
  Kata sandi, kode sekali pakai, passkey, kartu, catatan, dan kunci SSH dalam satu brankas yang tidak pernah meninggalkan PC Anda kecuali Anda menghendakinya.<br>
  Ditulis dengan Rust. Mengisi otomatis di browser Anda, dibuka dengan Windows Hello, dan berbagi dengan aman bersama keluarga atau tim Anda.
</p>

<p align="center"><sub>Dikembangkan oleh <b>CloudBird Technologies</b> · dikelola oleh <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 rahasia</h3>kata sandi utama + Secret Key 128-bit<br><sub>file brankas yang dicuri tidak berguna tanpa keduanya</sub></td>
    <td align="center" width="25%"><h3>100%</h3>terenkripsi di disk<br><sub>termasuk judul, URL, tag, dan nama brankas</sub></td>
    <td align="center" width="25%"><h3>0</h3>server atau akun yang dibutuhkan<br><sub>sinkronisasi terenkripsi ujung ke ujung</sub></td>
    <td align="center" width="25%"><h3>90</h3>pengujian ujung ke ujung<br><sub>di Chrome sungguhan dan terminal sungguhan</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Versi terbaru" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Unduhan" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 dan 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Ditulis dengan Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Lisensi MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Unduh untuk Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Paket MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Ekstensi Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Build dari kode sumber" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Penginstal untuk Windows 10 dan 11, tanpa perlu hak administrator. MSI ditujukan bagi departemen TI yang mendistribusikan perangkat lunak.<br>Ekstensi Chrome berfungsi di Chrome, Edge, Brave, dan browser Chromium lainnya; halamannya di toko sedang ditinjau oleh Google.</sub>
</p>

> [!NOTE]
> **Aplikasi ini tersedia dalam bahasa Inggris dan Spanyol** (Settings › General › Language); halaman ini tersedia dalam 24 bahasa.
> Saat pertama kali dijalankan, Windows SmartScreen mungkin menampilkan "Windows protected your PC", karena aplikasi ini belum ditandatangani secara digital: klik
> **More info**, lalu **Run anyway**.

## Yang baru di 0.2.0

- **Ekstensi browser sedang menuju [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (sedang ditinjau oleh Google), dengan tampilan baru dan ikon OpenPassword di mana-mana.
- **Pembuat kata sandi di ekstensi**: kata sandi acak atau PIN, panjang, angka, dan simbol, bilah kekuatan, serta **Fill** (Isi) untuk langsung memasukkannya ke halaman.
- **Mengisi kolom e-mail dan nama pengguna yang berdiri sendiri** juga: langkah pertama login, halaman reset kata sandi, dan kolom yang hanya dikenali dari labelnya.
- **Menyimpan akun baru di situs modern** yang mendaftar atau login dengan JavaScript; kata sandi yang berubah menawarkan **Update** (Perbarui) atau **Save as new** (Simpan sebagai baru).
- **"Masuk dengan Google, Facebook, Apple, Microsoft, GitHub…"**: OpenPassword mengingat situs tempat Anda menggunakannya dan menekan tombol tersebut untuk Anda.
- Bagian **About** (Tentang) di Pengaturan, dan CloudBird Technologies sebagai penerbit.

0.1.0 adalah rilis publik pertama: brankas terenkripsi di PC Anda, Windows Hello, berbagi dan grup, Watchtower, Mode Perjalanan, alat pengembang, dan impor dari 1Password, Bitwarden, browser, KeePass, dan LastPass.

Daftar lengkapnya ada di [CHANGELOG.md](../../CHANGELOG.md).

## Tangkapan layar

| | |
|---|---|
| ![Jendela utama](../screenshots/main.png) **Semua item Anda** dengan pencarian, favorit, dan tag | ![Mode gelap](../screenshots/dark.png) **Mode gelap**, kode sekali pakai, dan passkey |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: skor keamanan dan deteksi kebocoran | ![Berbagi](../screenshots/sharing.png) **Berbagi**: kontak serta grup keluarga atau kantor |
| ![Item baru](../screenshots/new-item.png) **Item baru** dengan pembuat kata sandi | ![Pengaturan](../screenshots/settings.png) **Pengaturan**: keamanan, sinkronisasi, browser, pengembang |
| ![Buka kunci](../screenshots/unlock.png) **Buka kunci** dengan kata sandi utama atau Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hash dan enkripsi untuk pengembang |

## Ekstensi browser

Ekstensi OpenPassword mengisi login, passkey, dan kode sekali pakai Anda di **Chrome, Edge, Brave** dan browser Chromium lainnya, serta menyimpan yang baru. Ekstensi ini bekerja bersama aplikasi desktop: brankas Anda tidak pernah meninggalkan PC Anda.

| | |
|---|---|
| ![Masuk dengan satu klik](../chrome-web-store/images/en/1-autofill.png) **Satu klik untuk masuk**: tombol OpenPassword muncul di dalam kolom login | ![Pembuat kata sandi](../chrome-web-store/images/en/2-generator.png) **Kata sandi kuat** dengan pembuat kata sandi di bilah alat |
| ![Passkey](../chrome-web-store/images/en/3-passkeys.png) **Passkey**: buat dan masuk tanpa kata sandi | ![Popup bilah alat](../chrome-web-store/images/en/4-popup.png) **Login untuk situs ini** di bilah alat: isi atau salin |
| ![Tawaran simpan](../chrome-web-store/images/en/5-private.png) **Menyimpan login baru** saat Anda setuju, dan memperbarui kata sandi yang berubah | |

<a id="install-and-connect-it"></a>

### Memasang dan menghubungkannya

1. Pasang [aplikasi OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) dan buat brankas Anda.
2. Di aplikasi, buka **Settings › Browser extension** (Pengaturan › Ekstensi browser) lalu aktifkan **Chrome and Edge integration** (Integrasi Chrome dan Edge).
3. Tambahkan ekstensi dari **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge dan Brave juga bisa memasangnya dari sana.
   Sampai Google selesai meninjaunya, gunakan salinan yang disertakan bersama aplikasi: tekan **Open folder** (Buka folder) di halaman pengaturan yang sama, buka `chrome://extensions`, aktifkan **Mode developer**, pilih **Muat yang belum dibuka** lalu pilih folder tersebut.
4. Klik ikon OpenPassword di bilah alat (sematkan dengan ikon puzzle) lalu tekan **Connect** (Hubungkan). Aplikasi menampilkan sebuah kode: jika kodenya sama di keduanya, tekan **Allow** (Izinkan) di aplikasi.

Selesai. Ikon menampilkan berapa banyak login yang Anda miliki untuk situs yang sedang dibuka, atau gembok 🔒 saat aplikasi terkunci.

### Cara menggunakannya

- **Mengisi login:** klik kolom nama pengguna, e-mail, atau kata sandi lalu tekan tombol OpenPassword di dalamnya, atau tekan <kbd>Alt</kbd>+<kbd>↓</kbd>, lalu pilih akunnya. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> langsung mengisi kecocokan terbaik.
- **Kode dua faktor:** di kolom kode sekali pakai, menu mengisi kode saat ini; saat Anda mengisi login, kodenya juga diisi jika halaman memintanya.
- **Akun baru:** di formulir pendaftaran, menu menyarankan kata sandi yang kuat. Saat Anda mengirim formulir dengan kata sandi baru atau yang berubah, OpenPassword menanyakan **Save** (Simpan), **Update** (Perbarui), atau **Save as new** (Simpan sebagai baru).
- **"Masuk dengan Google/Facebook/…":** setelah Anda menggunakannya di sebuah situs, OpenPassword menawarkan untuk mengingatnya. Lain kali menu menampilkan *Sign in with Google* dan menekan tombol situs itu untuk Anda.
- **Passkey:** saat sebuah situs meminta untuk membuat atau menggunakan passkey, OpenPassword menawarkan untuk menyimpannya di brankas Anda atau membuat Anda masuk dengannya. *Use another method* (Gunakan metode lain) menyerahkannya ke browser.
- **Popup bilah alat:** login untuk situs ini (isi, salin nama pengguna, kata sandi, atau kode 2FA) dan pembuat kata sandi. Rahasia yang disalin dihapus dari clipboard secara otomatis.

### Cara kerjanya

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- Ekstensi ini **tidak menyimpan kata sandi sendiri** dan **tidak berkomunikasi dengan server mana pun**. Ia bertanya kepada aplikasi di PC Anda, melalui Chrome native messaging, lewat saluran yang terenkripsi ujung ke ujung dan dipasangkan dengan kode yang Anda konfirmasi.
- Login hanya ditawarkan di situs pemiliknya (domain terdaftar yang sama, login `https` tidak pernah di `http`). Alamat situs berasal dari browser, tidak pernah dari halaman, dan aplikasi memeriksanya lagi.
- Tidak ada yang diisi saat halaman dimuat: hanya setelah klik Anda, pintasan, atau popup. Tombol-tombolnya berada di closed shadow root yang tidak bisa dibaca atau diklik oleh halaman.
- Cabut akses sebuah browser kapan saja di **Settings › Browser extension**.

Detailnya ada di [docs/SECURITY.md](../SECURITY.md) dan [PRIVACY.md](../../PRIVACY.md).

## Apa yang dilakukannya

- **Brankas.** Item segala jenis, kolom kustom, tag, favorit, arsip, riwayat kata sandi, lampiran hingga 25 MB, beberapa brankas, dan cadangan harian terenkripsi yang juga bisa dicerminkan ke drive kedua.
- **Browser.** Menu di dalam kolom login, pengisian lewat keyboard (<kbd>Alt</kbd>+<kbd>↓</kbd>), tawaran simpan dan perbarui, login dua langkah, pembuat kata sandi untuk formulir pendaftaran, kode sekali pakai, passkey, dan lencana berisi login untuk situs yang sedang dibuka. Ekstensi ini hanya berkomunikasi dengan aplikasi di PC Anda sendiri.
- **Buka kunci.** Kata sandi utama plus Secret Key, Windows Hello, kunci otomatis saat tidak aktif, saat <kbd>Win</kbd>+<kbd>L</kbd>, saat sleep, dan (opsional) saat diminimalkan. Rahasia yang disalin tidak masuk ke riwayat clipboard dan dihapus secara otomatis.
- **Berbagi.** Kartu kontak dengan kode keamanan untuk dicocokkan secara langsung, paket `.opshare` yang bisa kedaluwarsa, dan grup dengan anggota "can edit" dan "read only". Mengeluarkan seseorang akan mengganti kunci grup.
- **Sinkronisasi.** Antarperangkat Anda di jaringan yang sama, terenkripsi ujung ke ujung dan tanpa server apa pun; pemulihan dari perangkat mana pun yang tersinkron.
- **Watchtower.** Skor keamanan, pemeriksaan kebocoran yang tidak pernah mengirim kata sandi Anda, situs web yang dibobol, cakupan 2FA dan passkey, serta pemeriksaan harian opsional.
- **Mode Perjalanan.** Tandai brankas yang aman dibawa bepergian; sisanya meninggalkan PC sampai Anda kembali.
- **Pengembang.** Agen SSH (kunci tidak pernah keluar dari brankas, setiap terminal disetujui di aplikasi), `opw read`, `opw run`, `opw inject`, referensi `op://` dari 1Password, dan PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Alat pengembang dalam 30 detik</b></summary>

Aktifkan di **Settings › Developer** (Pengaturan › Pengembang). Saat pertama kali sebuah terminal meminta rahasia, OpenPassword akan meminta izin Anda.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Keamanan

- **Argon2id** (256 MiB) mengubah kata sandi utama dan **Secret Key** (Kunci Rahasia) Anda menjadi kunci yang membuka akun Anda; Secret Key dibuat di PC Anda dan disimpan di Windows Credential Manager serta di Emergency Kit (Kit Darurat) yang dapat Anda cetak.
- Setiap rekaman dienkripsi dengan **XChaCha20-Poly1305** dan terikat pada tempatnya, sehingga rekaman tidak bisa ditukar atau dikembalikan ke versi lama tanpa ketahuan; manifes integritas mendeteksi file yang diedit di luar aplikasi.
- Jendela aplikasi berjalan di bawah Content-Security-Policy yang ketat, tanpa akses jaringan dan tanpa akses ke file; kunci dihapus dari memori saat brankas terkunci.
- Berbagi, grup, dan sinkronisasi **terenkripsi ujung ke ujung** dan ditandatangani. Siapa pun yang menyimpan file-filenya (folder cloud, jaringan Anda) hanya melihat ciphertext.

Seluruh desainnya, termasuk hal-hal yang tidak dapat dilindungi oleh OpenPassword, ada di [docs/SECURITY.md](../SECURITY.md).

## Instalasi

**Penginstal:** unduh [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) lalu jalankan. Penginstal ini hanya memasang untuk pengguna Anda, jadi tidak meminta hak administrator, dan menambahkan OpenPassword ke menu Start. Hapus melalui **Pengaturan → Aplikasi** seperti aplikasi lainnya. Untuk distribusi di perusahaan juga tersedia [paket MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Saat pertama kali dibuka, OpenPassword membuat brankas dan **Secret Key** Anda. Cetak atau simpan Emergency Kit: tanpa kata sandi utama dan Secret Key, tidak ada seorang pun, bahkan Anda sendiri, yang bisa membuka brankas.

**Ekstensi browser:** lihat [Memasang dan menghubungkannya](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), atau salinan yang disertakan bersama aplikasi.

Diperlukan Windows 10 atau 11 (64-bit) dengan runtime WebView2, yang sudah tersedia di keduanya. Brankas disimpan di `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Build dari kode sumber

Anda memerlukan [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 atau lebih baru, dan Visual Studio C++ build tools.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Pengujian browser menjalankan Chrome sungguhan terhadap salinan uji aplikasi: lihat [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Struktur proyek</b></summary>

| Folder | Isinya |
|---|---|
| `crates/op-core` | Enkripsi, file brankas, rekaman sinkronisasi, berbagi, grup, Mode Perjalanan, passkey, SSH, impor, TOTP, dan pembuat kata sandi, beserta pengujiannya |
| `crates/op-1password` | Impor langsung dari akun 1Password |
| `apps/desktop/src-tauri` | Sisi Rust aplikasi: perintah, Windows Hello, keychain, clipboard, kunci otomatis, sinkronisasi LAN, jembatan browser, agen SSH, server CLI |
| `apps/desktop/src` | Antarmuka (React + TypeScript) |
| `apps/extension` | Ekstensi Chrome/Edge (Manifest V3, JavaScript murni, tanpa tahap build) |
| `apps/cli` | Alat baris perintah `opw` |
| `tools` | Pengujian ujung ke ujung untuk browser dan alat pengembang, serta pengekspor untuk server OpenPassword lama |

</details>

## Peta jalan

- [ ] Sinkronisasi melalui folder cloud antarperangkat Anda sendiri
- [ ] Server sinkronisasi zero-knowledge yang di-host sendiri
- [ ] Aplikasi Android dan iOS
- [x] Ekstensi di Chrome Web Store (sedang ditinjau)
- [ ] Edge Add-ons dan Firefox
- [ ] Build untuk macOS dan Linux
- [ ] Akses darurat
- [ ] Rilis yang ditandatangani secara digital dan pembaruan otomatis

## Berkontribusi

Laporan bug, ide, dan pull request sangat diterima: lihat [CONTRIBUTING.md](../../CONTRIBUTING.md). Harap laporkan masalah keamanan secara pribadi seperti yang dijelaskan di [SECURITY.md](../../SECURITY.md).

## Privasi

OpenPassword tidak memiliki telemetri dan tidak memerlukan akun. Aplikasi ini hanya terhubung ke internet untuk hal-hal yang bisa Anda lihat dan matikan: ikon situs web, pemeriksaan kata sandi yang bocor (hanya 5 karakter pertama dari sebuah hash yang keluar dari PC Anda), daftar publik situs web yang dibobol, dan, jika Anda mengaktifkannya, pemeriksaan e-mail yang terekspos. Lihat [kebijakan privasi](../../PRIVACY.md).

## Lisensi

[MIT](../../LICENSE) © DemiLexor · dikembangkan oleh CloudBird Technologies. Nama, logo, dan ikon OpenPassword ada di [`docs/brand/`](../brand).
