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
  <b>العربية</b> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<div dir="rtl">

<img alt="OpenPassword: مدير كلمات مرور محلي ومفتوح المصدر" src="../brand/banner.png" width="100%">

<p align="center">
  <b>كلمات مرورك على حاسوبك أنت. مشفّرة، مفتوحة المصدر، بلا حساب وبلا اشتراك.</b><br>
  كلمات المرور، والرموز لمرة واحدة، ومفاتيح المرور، والبطاقات، والملاحظات، ومفاتيح SSH في خزنة واحدة لا تغادر حاسوبك أبدًا إلا إذا قررت ذلك.<br>
  مكتوب بلغة Rust. يملأ البيانات في متصفحك، ويُفتح بـ Windows Hello، ويتيح المشاركة الآمنة مع عائلتك أو فريقك.
</p>

<p align="center"><sub>تطوير <b>CloudBird Technologies</b> · يشرف عليه <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>سرّان</h3>كلمة مرور رئيسية + Secret Key بطول 128 بت<br><sub>ملف الخزنة المسروق عديم الفائدة من دونهما معًا</sub></td>
    <td align="center" width="25%"><h3>100%</h3>مشفّر على القرص<br><sub>بما في ذلك العناوين والروابط والوسوم وأسماء الخزائن</sub></td>
    <td align="center" width="25%"><h3>0</h3>خوادم أو حسابات مطلوبة<br><sub>المزامنة مشفّرة تشفيرًا تامًا بين الطرفين</sub></td>
    <td align="center" width="25%"><h3>79</h3>اختبارًا شاملًا من البداية إلى النهاية<br><sub>في Chrome حقيقي وطرفيات حقيقية</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="أحدث إصدار" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="التنزيلات" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 و11، x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="مكتوب بلغة Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="ترخيص MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="تنزيل لنظام Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="حزمة MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="البناء من الشيفرة المصدرية" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>مثبّت لنظامي Windows 10 و11، دون الحاجة إلى صلاحيات المسؤول. حزمة MSI مخصّصة لأقسام تقنية المعلومات التي تنشر البرامج.</sub>
</p>

> [!NOTE]
> **التطبيق متاح بالإنجليزية والإسبانية** (Settings › General › Language)؛ وهذه الصفحة متاحة بـ 24 لغة.
> قد يعرض Windows SmartScreen في المرة الأولى رسالة "Windows protected your PC" (قام Windows بحماية الكمبيوتر)، لأن التطبيق غير موقَّع رقميًا بعد: انقر
> **مزيد من المعلومات**، ثم **تشغيل على أي حال**.

## الجديد في الإصدار 0.1.0

أول إصدار عام:

- **خزنة مشفّرة على حاسوبك**: بيانات تسجيل الدخول، والرموز لمرة واحدة (TOTP)، ومفاتيح المرور (passkeys)، وبطاقات الائتمان، والحسابات المصرفية، والهويات، والملاحظات الآمنة، وشبكات Wi-Fi، والخوادم، ومفاتيح SSH، والملفات المرفقة، في أي عدد تريده من الخزائن.
- **إضافة للمتصفح** لـ Chrome وEdge: تملأ بيانات تسجيل الدخول والرموز لمرة واحدة من قائمة داخل الحقل، وتعرض حفظ كلمات المرور أو تحديثها، وتولّد كلمات مرور قوية، و**تنشئ مفاتيح المرور وتستخدمها**.
- **Windows Hello**: افتح القفل بوجهك أو بصمة إصبعك أو رمز PIN، بمفتاح محفوظ في شريحة TPM في حاسوبك.
- **المشاركة**: أرسل العناصر إلى أي شخص برمز، أو مختومة لجهة اتصال، وأنشئ **مجموعات** (العائلة، العمل، الأصدقاء) تبقى متزامنة عبر مجلد تشاركه بالفعل (OneDrive، Google Drive، Dropbox…).
- **Watchtower**: كلمات المرور الضعيفة والمكررة والقديمة، وكلمات المرور المسرّبة (يُتحقَّق منها بأسلوب k-anonymity)، والمواقع المخترقة، وعناوين البريد الإلكتروني المكشوفة.
- **وضع السفر**: الخزائن التي لا تحتاج إليها في رحلتك تُزال من الحاسوب وتعود برمز لمرة واحدة.
- **أدوات المطوّرين**: وكيل SSH لـ Git وOpenSSH، وأداة سطر الأوامر `opw` لاستخدام الأسرار في السكربتات دون كتابتها.
- **الاستيراد** من 1Password (ومباشرة من حسابك أيضًا)، وBitwarden، وChrome، وEdge، وBrave، وFirefox، وSafari، وKeePass، وLastPass.

القائمة الكاملة موجودة في [CHANGELOG.md](../../CHANGELOG.md).

## لقطات الشاشة

| | |
|---|---|
| ![النافذة الرئيسية](../screenshots/main.png) **كل عناصرك** مع البحث والمفضلة والوسوم | ![الوضع الداكن](../screenshots/dark.png) **الوضع الداكن**، والرموز لمرة واحدة ومفاتيح المرور |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: درجة الأمان واكتشاف التسريبات | ![المشاركة](../screenshots/sharing.png) **المشاركة**: جهات الاتصال ومجموعات العائلة أو العمل |
| ![عنصر جديد](../screenshots/new-item.png) **عنصر جديد** مع مولّد كلمات المرور | ![الإعدادات](../screenshots/settings.png) **الإعدادات**: الأمان، والمزامنة، والمتصفح، والمطوّر |
| ![فتح القفل](../screenshots/unlock.png) **افتح القفل** بكلمة مرورك الرئيسية أو Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: التجزئة والتشفير للمطوّرين |

## ما الذي يقدّمه

- **الخزنة.** عناصر من كل الأنواع، وحقول مخصّصة، ووسوم، ومفضلة، وأرشيف، وسجل كلمات المرور، ومرفقات حتى 25 ميغابايت، وعدة خزائن، ونسخة احتياطية يومية مشفّرة يمكن أيضًا نسخها إلى قرص ثانٍ.
- **المتصفح.** قائمة داخل حقول تسجيل الدخول، والملء بلوحة المفاتيح (<kbd>Alt</kbd>+<kbd>↓</kbd>)، واقتراحات الحفظ والتحديث، وتسجيل الدخول على خطوتين، ومولّد لنماذج التسجيل، والرموز لمرة واحدة، ومفاتيح المرور، وشارة تعرض بيانات تسجيل الدخول للموقع الحالي. لا يتواصل إلا مع التطبيق على حاسوبك أنت.
- **فتح القفل.** كلمة المرور الرئيسية مع Secret Key، وWindows Hello، والقفل التلقائي عند عدم النشاط، وعند <kbd>Win</kbd>+<kbd>L</kbd>، وعند السكون، و(اختياريًا) عند التصغير. تُستبعد الأسرار المنسوخة من سجل الحافظة وتُمسح تلقائيًا.
- **المشاركة.** بطاقات جهات اتصال برمز أمان للمقارنة وجهًا لوجه، وحزم `.opshare` يمكن أن تنتهي صلاحيتها، ومجموعات بأعضاء "يمكنهم التعديل" وأعضاء "للقراءة فقط". إزالة أي شخص تغيّر مفتاح المجموعة.
- **المزامنة.** بين أجهزتك على الشبكة نفسها، مشفّرة تشفيرًا تامًا بين الطرفين ودون أي خادم؛ والاسترداد ممكن من أي جهاز متزامن.
- **Watchtower.** درجة أمان، وفحوص تسريب لا ترسل كلمات مرورك أبدًا، والمواقع المخترقة، وتغطية المصادقة الثنائية (2FA) ومفاتيح المرور، وفحص يومي اختياري.
- **وضع السفر.** حدّد الخزائن الآمنة للسفر بها؛ أما البقية فتغادر الحاسوب حتى تعود.
- **المطوّرون.** وكيل SSH (المفاتيح لا تغادر الخزنة أبدًا، وكل طرفية تحتاج إلى موافقة في التطبيق)، و`opw read`، و`opw run`، و`opw inject`، ومراجع `op://` من 1Password، وPassEncrypt (bcrypt، Argon2id، SHA، HMAC، AES).

</div>

<details>
<summary dir="rtl"><b>أدوات المطوّرين في 30 ثانية</b></summary>

<div dir="rtl">

فعّلها من **Settings › Developer** (الإعدادات › المطوّر). في المرة الأولى التي تطلب فيها طرفية سرًّا، يطلب منك OpenPassword السماح بذلك.

</div>

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

<div dir="rtl">

## الأمان

- تحوّل خوارزمية **Argon2id** (256 ميبيبايت) كلمة مرورك الرئيسية و**Secret Key** (المفتاح السري) إلى المفتاح الذي يفتح حسابك؛ يُنشأ Secret Key على حاسوبك ويُحفظ في مدير بيانات الاعتماد في Windows وفي Emergency Kit (حقيبة الطوارئ) القابلة للطباعة.
- يُشفَّر كل سجل بـ **XChaCha20-Poly1305** ويُربط بموضعه، فلا يمكن تبديل السجلات أو إرجاعها إلى حالة سابقة دون أن يُلاحَظ ذلك؛ ويكشف بيان سلامة الملفات التي عُدِّلت خارج التطبيق.
- تعمل النافذة تحت سياسة Content-Security-Policy صارمة، دون وصول إلى الشبكة ودون وصول إلى الملفات؛ وتُمحى المفاتيح من الذاكرة عند قفل الخزنة.
- المشاركة والمجموعات والمزامنة **مشفّرة تشفيرًا تامًا بين الطرفين** وموقَّعة. ومن يخزّن الملفات (مجلد سحابي، أو شبكتك) لا يرى إلا نصًا مشفّرًا.

التصميم الكامل، بما في ذلك ما لا يستطيع OpenPassword حمايتك منه، موجود في [docs/SECURITY.md](../SECURITY.md).

## التثبيت

**المثبّت:** نزّل [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) وشغّله. يُثبَّت لمستخدمك فقط، لذا لا يطلب صلاحيات المسؤول، ويضيف OpenPassword إلى قائمة ابدأ. يمكنك إزالته من **الإعدادات ← التطبيقات** كأي تطبيق آخر. وللنشر في الشركات تتوفر أيضًا [حزمة MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

في المرة الأولى التي تفتحه فيها، ينشئ OpenPassword خزنتك و**Secret Key** الخاص بك. اطبع Emergency Kit أو احفظها: فبدون كلمة المرور الرئيسية وSecret Key لا يستطيع أحد، ولا حتى أنت، فتح الخزنة.

**إضافة المتصفح:** في **Settings › Browser extension** (الإعدادات › إضافة المتصفح) فعّل *Chrome and Edge integration* واضغط *Open folder* (فتح المجلد). انتقل إلى `chrome://extensions` (أو `edge://extensions`)، وفعّل **وضع مطوّر البرامج**، واختر **تحميل إضافة غير مضغوطة** وحدّد ذلك المجلد. ثم انقر أيقونة OpenPassword في شريط الأدوات، واضغط **Connect** (اتصال) وتحقّق من أن الرمز يطابق الرمز الظاهر في التطبيق.

يتطلب Windows 10 أو 11 (64 بت) مع وقت تشغيل WebView2، وكلاهما يتضمنه مسبقًا. تُحفظ الخزنة في `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### البناء من الشيفرة المصدرية

تحتاج إلى [Rust](https://rustup.rs) (الإصدار المستقر)، و[Node.js](https://nodejs.org) 20 أو أحدث، وأدوات بناء C++‎ في Visual Studio.

</div>

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

<div dir="rtl">

تتحكم اختبارات المتصفح في Chrome حقيقي يعمل مقابل نسخة اختبارية من التطبيق: راجع [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>هيكل المشروع</b></summary>

| المجلد | محتواه |
|---|---|
| `crates/op-core` | التشفير، وملف الخزنة، وسجلات المزامنة، والمشاركة، والمجموعات، ووضع السفر، ومفاتيح المرور، وSSH، والاستيراد، وTOTP، والمولّد، مع الاختبارات |
| `crates/op-1password` | الاستيراد المباشر من حساب 1Password |
| `apps/desktop/src-tauri` | جانب Rust من التطبيق: الأوامر، وWindows Hello، وسلسلة المفاتيح، والحافظة، والقفل التلقائي، والمزامنة عبر الشبكة المحلية، وجسر المتصفح، ووكيل SSH، وخادم CLI |
| `apps/desktop/src` | الواجهة (React + TypeScript) |
| `apps/extension` | إضافة Chrome/Edge ‏(Manifest V3، وJavaScript عادية، دون خطوة بناء) |
| `apps/cli` | أداة سطر الأوامر `opw` |
| `tools` | اختبارات شاملة من البداية إلى النهاية للمتصفح وأدوات المطوّرين، وأداة تصدير لخادم OpenPassword القديم |

</details>

## خارطة الطريق

- [ ] المزامنة عبر مجلد سحابي بين أجهزتك الخاصة
- [ ] خادم مزامنة مستضاف ذاتيًا بمبدأ انعدام المعرفة (zero-knowledge)
- [ ] تطبيقات Android وiOS
- [ ] الإضافة في سوق Chrome الإلكتروني وإضافات Edge؛ وFirefox
- [ ] إصدارات macOS وLinux
- [ ] الوصول في حالات الطوارئ
- [ ] إصدارات موقَّعة رقميًا وتحديثات تلقائية

## المساهمة

تقارير الأخطاء والأفكار وطلبات الدمج (pull requests) مرحّب بها: راجع [CONTRIBUTING.md](../../CONTRIBUTING.md). يُرجى الإبلاغ عن المشكلات الأمنية بشكل خاص كما هو موضّح في [SECURITY.md](../../SECURITY.md).

## الخصوصية

لا يحتوي OpenPassword على أي قياس عن بُعد (telemetry) ولا يتطلب حسابًا. ولا يتصل بالإنترنت إلا لأمور يمكنك رؤيتها وإيقافها: أيقونات المواقع، وفحص كلمات المرور المسرّبة (لا يغادر حاسوبك إلا أول 5 أحرف من التجزئة)، والقائمة العامة للمواقع المخترقة، وفحص عناوين البريد الإلكتروني المكشوفة إذا فعّلته. راجع [سياسة الخصوصية](../../PRIVACY.md).

## الترخيص

[MIT](../../LICENSE) © DemiLexor · تطوير CloudBird Technologies. اسم OpenPassword وشعاره وأيقونته موجودة في [`docs/brand/`](../brand).

</div>
