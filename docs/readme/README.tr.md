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
  <b>Türkçe</b> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: yerel ve açık kaynaklı bir parola yöneticisi" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Parolalarınız, kendi bilgisayarınızda. Şifreli, açık kaynaklı; hesap yok, abonelik yok.</b><br>
  Parolalar, tek kullanımlık kodlar, geçiş anahtarları, kartlar, notlar ve SSH anahtarları; siz istemedikçe bilgisayarınızdan asla çıkmayan tek bir kasada.<br>
  Rust ile yazıldı. Tarayıcınızda otomatik doldurur, Windows Hello ile kilidi açılır ve ailenizle ya da ekibinizle güvenle paylaşım yapar.
</p>

<p align="center"><sub>Geliştiren: <b>CloudBird Technologies</b> · bakımcı: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 sır</h3>ana parola + 128 bit Secret Key<br><sub>çalınan bir kasa dosyası ikisi olmadan işe yaramaz</sub></td>
    <td align="center" width="25%"><h3>%100</h3>diskte şifreli<br><sub>başlıklar, URL'ler, etiketler ve kasa adları da</sub></td>
    <td align="center" width="25%"><h3>0</h3>sunucu ya da hesap gerekmez<br><sub>eşitleme uçtan uca şifrelidir</sub></td>
    <td align="center" width="25%"><h3>79</h3>uçtan uca test<br><sub>gerçek Chrome'da ve gerçek terminallerde</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Son sürüm" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="İndirmeler" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 ve 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Rust ile yazıldı" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT lisansı" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Windows için indir (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI paketi" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Kaynak koddan derle" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 ve 11 için bir yükleyici; yönetici hakları gerekmez. MSI, yazılım dağıtan BT departmanları içindir.</sub>
</p>

> [!NOTE]
> **Uygulama İngilizce ve İspanyolca olarak sunulmaktadır** (Settings › General › Language); bu sayfa 24 dilde mevcuttur.
> Uygulama henüz kod imzalı olmadığından Windows SmartScreen ilk seferde "Windows protected your PC" (Windows bilgisayarınızı korudu) uyarısı verebilir:
> **Ek bilgi**'ye, ardından **Yine de çalıştır**'a tıklayın.

## 0.1.0 sürümündeki yenilikler

İlk herkese açık sürüm:

- **Bilgisayarınızda şifreli bir kasa**: oturum açma bilgileri, tek kullanımlık kodlar (TOTP), geçiş anahtarları, kredi kartları, banka hesapları, kimlikler, güvenli notlar, Wi-Fi, sunucular, SSH anahtarları ve dosya ekleri; istediğiniz kadar kasada.
- Chrome ve Edge için **tarayıcı uzantısı**: oturum açma bilgilerini ve tek kullanımlık kodları alanın içindeki bir menüden doldurur, parolaları kaydetmeyi veya güncellemeyi önerir, güçlü parolalar üretir ve **geçiş anahtarları oluşturup kullanır**.
- **Windows Hello**: yüzünüz, parmak iziniz ya da PIN'inizle, bilgisayarın TPM yongasında duran bir anahtarla kilidi açın.
- **Paylaşım**: öğeleri bir kodla herkese ya da bir kişiye mühürlü olarak gönderin; zaten paylaştığınız bir klasör (OneDrive, Google Drive, Dropbox…) üzerinden eşitlenmiş kalan **gruplar** (aile, iş, arkadaşlar) oluşturun.
- **Watchtower**: zayıf, tekrar kullanılan ve eski parolalar, sızdırılmış parolalar (k-anonimlik ile denetlenir), ele geçirilmiş web siteleri ve açığa çıkmış e-posta adresleri.
- **Seyahat Modu**: seyahatte ihtiyacınız olmayan kasalar bilgisayardan kaldırılır ve tek kullanımlık bir kodla geri gelir.
- **Geliştirici araçları**: Git ve OpenSSH için bir SSH ajanı ve sırları bir yere yazmadan betiklerde kullanmanızı sağlayan `opw` komut satırı aracı.
- 1Password (doğrudan hesabınızdan da), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass ve LastPass'ten **içe aktarma**.

Tam liste [CHANGELOG.md](../../CHANGELOG.md) dosyasında.

## Ekran görüntüleri

| | |
|---|---|
| ![Ana pencere](../screenshots/main.png) Arama, favoriler ve etiketlerle **tüm öğeleriniz** | ![Karanlık mod](../screenshots/dark.png) **Karanlık mod**, tek kullanımlık kodlar ve geçiş anahtarları |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: güvenlik puanı ve sızıntı tespiti | ![Paylaşım](../screenshots/sharing.png) **Paylaşım**: kişiler ve aile ya da iş grupları |
| ![Yeni öğe](../screenshots/new-item.png) Parola üreticisiyle **yeni öğe** | ![Ayarlar](../screenshots/settings.png) **Ayarlar**: güvenlik, eşitleme, tarayıcı, geliştirici |
| ![Kilidi aç](../screenshots/unlock.png) Ana parolanız veya Windows Hello ile **kilidi açın** | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: geliştiriciler için özetler (hash) ve şifreleme |

## Neler yapar

- **Kasa.** Her türden öğe, özel alanlar, etiketler, favoriler, arşiv, parola geçmişi, 25 MB'a kadar ekler, birden çok kasa ve ikinci bir sürücüye de yansıtılabilen şifreli günlük yedek.
- **Tarayıcı.** Oturum açma alanlarının içinde bir menü, klavyeyle doldurma (<kbd>Alt</kbd>+<kbd>↓</kbd>), kaydetme ve güncelleme önerileri, iki adımlı oturum açma, kayıt formları için bir üretici, tek kullanımlık kodlar, geçiş anahtarları ve geçerli sitenin oturum açma bilgilerini gösteren bir rozet. Yalnızca kendi bilgisayarınızdaki uygulamayla konuşur.
- **Kilit açma.** Ana parola artı Secret Key, Windows Hello; hareketsizlikte, <kbd>Win</kbd>+<kbd>L</kbd> ile, uykuya geçişte ve (isteğe bağlı olarak) simge durumuna küçültmede otomatik kilit. Kopyalanan sırlar pano geçmişinin dışında tutulur ve otomatik olarak temizlenir.
- **Paylaşım.** Yüz yüze karşılaştırmak için güvenlik kodlu kişi kartları, süresi dolabilen `.opshare` paketleri ve "düzenleyebilir" ile "salt okunur" üyeli gruplar. Birini çıkarmak grubun anahtarını değiştirir.
- **Eşitleme.** Aynı ağdaki cihazlarınız arasında, uçtan uca şifreli ve hiçbir sunucu olmadan; eşitlenmiş herhangi bir cihazdan kurtarma.
- **Watchtower.** Bir güvenlik puanı, parolalarınızı asla göndermeyen sızıntı denetimleri, ele geçirilmiş web siteleri, 2FA ve geçiş anahtarı kapsamı ve isteğe bağlı günlük denetim.
- **Seyahat Modu.** Yanınızda taşımak için güvenli olan kasaları işaretleyin; geri kalanlar siz dönene kadar bilgisayardan ayrılır.
- **Geliştiriciler.** SSH ajanı (anahtarlar kasadan asla çıkmaz, her terminal uygulamada onaylanır), `opw read`, `opw run`, `opw inject`, 1Password'den `op://` başvuruları ve PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>30 saniyede geliştirici araçları</b></summary>

Bunları **Settings › Developer** (Ayarlar › Geliştirici) bölümünden açın. Bir terminal ilk kez bir sır istediğinde OpenPassword izin vermenizi ister.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Güvenlik

- **Argon2id** (256 MiB), ana parolanızı ve **Secret Key**'i (Gizli Anahtar) hesabınızı açan anahtara dönüştürür; Secret Key bilgisayarınızda oluşturulur, Windows Kimlik Bilgileri Yöneticisi'nde ve yazdırılabilir Emergency Kit'inizde (Acil Durum Kiti) saklanır.
- Her kayıt **XChaCha20-Poly1305** ile şifrelenir ve kendi yerine bağlanır; böylece kayıtlar fark edilmeden değiştirilemez ya da eski haline döndürülemez. Bir bütünlük manifestosu, uygulama dışında düzenlenmiş dosyaları yakalar.
- Pencere, ağ erişimi ve dosya erişimi olmadan katı bir Content-Security-Policy altında çalışır; kasa kilitlendiğinde anahtarlar bellekten silinir.
- Paylaşım, gruplar ve eşitleme **uçtan uca şifreli** ve imzalıdır. Dosyaları kim saklarsa saklasın (bir bulut klasörü, ağınız) yalnızca şifreli metin görür.

OpenPassword'ün sizi neye karşı koruyamadığı da dahil olmak üzere tüm tasarım [docs/SECURITY.md](../SECURITY.md) dosyasındadır.

## Kurulum

**Yükleyici:** [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) dosyasını indirip çalıştırın. Yalnızca sizin kullanıcınız için kurulur, bu yüzden yönetici hakları istemez ve OpenPassword'ü Başlat menüsüne ekler. Diğer uygulamalar gibi **Ayarlar → Uygulamalar** bölümünden kaldırabilirsiniz. Kurumsal dağıtımlar için bir de [MSI paketi](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi) var.

İlk açtığınızda OpenPassword kasanızı ve **Secret Key**'inizi oluşturur. Emergency Kit'i yazdırın veya kaydedin: ana parola ve Secret Key olmadan hiç kimse, siz bile, kasayı açamaz.

**Tarayıcı uzantısı:** **Settings › Browser extension** (Ayarlar › Tarayıcı uzantısı) bölümünde *Chrome and Edge integration* seçeneğini açın ve *Open folder* (Klasörü aç) düğmesine basın. `chrome://extensions` (veya `edge://extensions`) adresine gidin, **Geliştirici modu**'nu açın, **Paketlenmemiş öğe yükle**'yi seçin ve o klasörü belirleyin. Ardından araç çubuğundaki OpenPassword simgesine tıklayın, **Connect** (Bağlan) düğmesine basın ve kodun uygulamadakiyle eşleştiğini kontrol edin.

Windows 10 veya 11 (64 bit) ve WebView2 çalışma zamanı gerekir; ikisinde de zaten bulunur. Kasa `%LOCALAPPDATA%\com.cloudbird.openpassword` konumunda durur.

<a id="build-from-source"></a>

### Kaynak koddan derleme

[Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 veya üzeri ve Visual Studio C++ derleme araçları gerekir.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Tarayıcı testleri, uygulamanın bir test kopyasına karşı gerçek bir Chrome'u yönetir: bkz. [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Proje yapısı</b></summary>

| Klasör | İçinde ne var |
|---|---|
| `crates/op-core` | Şifreleme, kasa dosyası, eşitleme kayıtları, paylaşım, gruplar, Seyahat Modu, geçiş anahtarları, SSH, içe aktarma, TOTP ve üretici; testleriyle birlikte |
| `crates/op-1password` | Bir 1Password hesabından doğrudan içe aktarma |
| `apps/desktop/src-tauri` | Uygulamanın Rust tarafı: komutlar, Windows Hello, anahtarlık, pano, otomatik kilit, LAN eşitleme, tarayıcı köprüsü, SSH ajanı, CLI sunucusu |
| `apps/desktop/src` | Arayüz (React + TypeScript) |
| `apps/extension` | Chrome/Edge uzantısı (Manifest V3, sade JavaScript, derleme adımı yok) |
| `apps/cli` | `opw` komut satırı aracı |
| `tools` | Tarayıcı ve geliştirici araçları için uçtan uca testler ve eski OpenPassword sunucusu için bir dışa aktarıcı |

</details>

## Yol haritası

- [ ] Kendi cihazlarınız arasında bir bulut klasörü üzerinden eşitleme
- [ ] Kendi sunucunuzda barındırılan, sıfır bilgili (zero-knowledge) eşitleme sunucusu
- [ ] Android ve iOS uygulamaları
- [ ] Chrome Web Mağazası ve Edge Eklentileri'nde uzantı; Firefox
- [ ] macOS ve Linux sürümleri
- [ ] Acil durum erişimi
- [ ] Kod imzalı sürümler ve otomatik güncellemeler

## Katkıda bulunma

Hata raporları, fikirler ve pull request'ler memnuniyetle karşılanır: bkz. [CONTRIBUTING.md](../../CONTRIBUTING.md). Güvenlik sorunlarını lütfen [SECURITY.md](../../SECURITY.md) dosyasında anlatıldığı gibi gizli olarak bildirin.

## Gizlilik

OpenPassword'de telemetri ve hesap yoktur. Yalnızca görebildiğiniz ve kapatabildiğiniz şeyler için internete bağlanır: web sitesi simgeleri, sızdırılmış parola denetimi (bilgisayarınızdan bir özetin yalnızca ilk 5 karakteri çıkar), ele geçirilmiş web sitelerinin herkese açık listesi ve açarsanız açığa çıkmış e-posta denetimi. Bkz. [gizlilik politikası](../../PRIVACY.md).

## Lisans

[MIT](../../LICENSE) © DemiLexor · geliştiren: CloudBird Technologies. OpenPassword adı, logosu ve simgesi [`docs/brand/`](../brand) klasöründedir.
