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
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <b>עברית</b>
</p>

<div dir="rtl">

<img alt="OpenPassword: מנהל סיסמאות מקומי בקוד פתוח" src="../brand/banner.png" width="100%">

<p align="center">
  <b>הסיסמאות שלך, במחשב שלך. מוצפנות, בקוד פתוח, בלי חשבון ובלי מנוי.</b><br>
  סיסמאות, קודים חד־פעמיים, מפתחות גישה, כרטיסים, פתקים ומפתחות SSH בכספת אחת שלעולם לא יוצאת מהמחשב שלך, אלא אם תחליט אחרת.<br>
  כתוב ב־Rust. ממלא פרטים בדפדפן, נפתח עם Windows Hello ומאפשר שיתוף בטוח עם המשפחה או הצוות.
</p>

<p align="center"><sub>פותח על ידי <b>CloudBird Technologies</b> · מתוחזק על ידי <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 סודות</h3>סיסמה ראשית + Secret Key של 128 ביט<br><sub>קובץ כספת גנוב חסר ערך בלי שניהם</sub></td>
    <td align="center" width="25%"><h3>100%</h3>מוצפן בדיסק<br><sub>כולל כותרות, כתובות URL, תגיות ושמות כספות</sub></td>
    <td align="center" width="25%"><h3>0</h3>שרתים או חשבונות נדרשים<br><sub>הסנכרון מוצפן מקצה לקצה</sub></td>
    <td align="center" width="25%"><h3>79</h3>בדיקות מקצה לקצה<br><sub>ב־Chrome אמיתי ובמסופים אמיתיים</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="הגרסה האחרונה" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="הורדות" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 ו־11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="כתוב ב־Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="רישיון MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="הורדה ל־Windows ‏(x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="חבילת MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="בנייה מקוד המקור" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>תוכנת התקנה ל־Windows 10 ו־11, ללא צורך בהרשאות מנהל. חבילת ה־MSI מיועדת למחלקות IT שפורסות תוכנה.</sub>
</p>

> [!NOTE]
> **האפליקציה זמינה באנגלית ובספרדית** (Settings › General › Language); הדף הזה זמין ב־24 שפות.
> ייתכן ש־Windows SmartScreen יציג בפעם הראשונה את ההודעה "Windows protected your PC" (‏Windows הגן על המחשב שלך), כי האפליקציה עדיין לא חתומה דיגיטלית: לחץ
> על **מידע נוסף** ואז על **הפעל בכל מקרה**.

## מה חדש בגרסה 0.1.0

הגרסה הציבורית הראשונה:

- **כספת מוצפנת במחשב שלך**: פרטי התחברות, קודים חד־פעמיים (TOTP), מפתחות גישה (passkeys), כרטיסי אשראי, חשבונות בנק, זהויות, פתקים מאובטחים, Wi-Fi, שרתים, מפתחות SSH וקבצים מצורפים, בכמה כספות שתרצה.
- **תוסף דפדפן** ל־Chrome ול־Edge: ממלא פרטי התחברות וקודים חד־פעמיים מתפריט בתוך השדה, מציע לשמור או לעדכן סיסמאות, מייצר סיסמאות חזקות, ו**יוצר מפתחות גישה ומשתמש בהם**.
- **Windows Hello**: פתיחה בזיהוי פנים, בטביעת אצבע או ב־PIN, עם מפתח ששמור בשבב ה־TPM של המחשב.
- **שיתוף**: שלח פריטים לכל אחד עם קוד, או חתומים לאיש קשר מסוים, וצור **קבוצות** (משפחה, עבודה, חברים) שנשארות מסונכרנות דרך תיקייה שאתה כבר משתף (OneDrive, Google Drive, Dropbox…).
- **Watchtower**: סיסמאות חלשות, ממוחזרות וישנות, סיסמאות שדלפו (נבדקות בשיטת k-anonymity), אתרים שנפרצו וכתובות דוא"ל שנחשפו.
- **מצב נסיעה**: כספות שאינך צריך בנסיעה מוסרות מהמחשב וחוזרות עם קוד חד־פעמי.
- **כלים למפתחים**: סוכן SSH ל־Git ול־OpenSSH, וכלי שורת הפקודה `opw` לשימוש בסודות בסקריפטים בלי לכתוב אותם.
- **ייבוא** מ־1Password (גם ישירות מהחשבון שלך), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass ו־LastPass.

הרשימה המלאה נמצאת ב־[CHANGELOG.md](../../CHANGELOG.md).

## צילומי מסך

| | |
|---|---|
| ![החלון הראשי](../screenshots/main.png) **כל הפריטים שלך** עם חיפוש, מועדפים ותגיות | ![מצב כהה](../screenshots/dark.png) **מצב כהה**, קודים חד־פעמיים ומפתחות גישה |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: ציון אבטחה וזיהוי דליפות | ![שיתוף](../screenshots/sharing.png) **שיתוף**: אנשי קשר וקבוצות משפחה או עבודה |
| ![פריט חדש](../screenshots/new-item.png) **פריט חדש** עם מחולל הסיסמאות | ![הגדרות](../screenshots/settings.png) **הגדרות**: אבטחה, סנכרון, דפדפן, מפתחים |
| ![פתיחה](../screenshots/unlock.png) **פתיחה** עם הסיסמה הראשית או Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: גיבובים (hash) והצפנה למפתחים |

## מה הוא עושה

- **כספת.** פריטים מכל הסוגים, שדות מותאמים אישית, תגיות, מועדפים, ארכיון, היסטוריית סיסמאות, קבצים מצורפים עד 25 MB, כמה כספות וגיבוי יומי מוצפן שאפשר גם לשקף לכונן שני.
- **דפדפן.** תפריט בתוך שדות ההתחברות, מילוי מהמקלדת (<kbd>Alt</kbd>+<kbd>↓</kbd>), הצעות לשמירה ולעדכון, התחברות בשני שלבים, מחולל לטופסי הרשמה, קודים חד־פעמיים, מפתחות גישה ותג שמציג את פרטי ההתחברות לאתר הנוכחי. הוא מדבר רק עם האפליקציה שבמחשב שלך.
- **פתיחה.** סיסמה ראשית יחד עם Secret Key, ‏Windows Hello, נעילה אוטומטית בזמן חוסר פעילות, ב־<kbd>Win</kbd>+<kbd>L</kbd>, במעבר למצב שינה ו(לבחירתך) במזעור. סודות שהועתקו לא נשמרים בהיסטוריית הלוח ונמחקים אוטומטית.
- **שיתוף.** כרטיסי אנשי קשר עם קוד בטיחות להשוואה פנים אל פנים, חבילות `.opshare` שיכולות לפוג, וקבוצות עם חברים בהרשאת "עריכה" או "קריאה בלבד". הסרה של מישהו מחליפה את מפתח הקבוצה.
- **סנכרון.** בין המכשירים שלך באותה רשת, מוצפן מקצה לקצה ובלי שום שרת; שחזור מכל מכשיר מסונכרן.
- **Watchtower.** ציון אבטחה, בדיקות דליפה שלעולם לא שולחות את הסיסמאות שלך, אתרים שנפרצו, כיסוי של אימות דו־שלבי (2FA) ומפתחות גישה, ובדיקה יומית אופציונלית.
- **מצב נסיעה.** סמן את הכספות שבטוח לנסוע איתן; השאר עוזבות את המחשב עד שתחזור.
- **מפתחים.** סוכן SSH (המפתחות לעולם לא יוצאים מהכספת, וכל מסוף מאושר באפליקציה), `opw read`, `opw run`, `opw inject`, הפניות `op://` מ־1Password ו־PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

</div>

<details>
<summary dir="rtl"><b>כלים למפתחים ב־30 שניות</b></summary>

<div dir="rtl">

הפעל אותם ב־**Settings › Developer** (הגדרות › מפתחים). בפעם הראשונה שמסוף מבקש סוד, OpenPassword יבקש ממך לאשר זאת.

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

## אבטחה

- **Argon2id** ‏(256 MiB) הופך את הסיסמה הראשית ואת ה־**Secret Key** (המפתח הסודי) למפתח שפותח את החשבון שלך; ה־Secret Key נוצר במחשב שלך ונשמר במנהל האישורים של Windows וב־Emergency Kit (ערכת החירום) שאפשר להדפיס.
- כל רשומה מוצפנת ב־**XChaCha20-Poly1305** וקשורה למקומה, כך שאי אפשר להחליף רשומות או להחזיר אותן לגרסה קודמת בלי שזה יתגלה; מניפסט שלמות מזהה קבצים שנערכו מחוץ לאפליקציה.
- החלון רץ תחת Content-Security-Policy מחמירה, בלי גישה לרשת ובלי גישה לקבצים; המפתחות נמחקים מהזיכרון כשהכספת ננעלת.
- שיתוף, קבוצות וסנכרון **מוצפנים מקצה לקצה** וחתומים. מי שמאחסן את הקבצים (תיקיית ענן, הרשת שלך) רואה רק טקסט מוצפן.

התכנון המלא, כולל ממה OpenPassword לא יכול להגן עליך, נמצא ב־[docs/SECURITY.md](../SECURITY.md).

## התקנה

**תוכנת התקנה:** הורד את [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) והפעל אותו. הוא מותקן רק עבור המשתמש שלך, ולכן לא מבקש הרשאות מנהל, ומוסיף את OpenPassword לתפריט התחל. אפשר להסיר אותו דרך **הגדרות ← אפליקציות** כמו כל אפליקציה אחרת. לפריסה בארגונים יש גם [חבילת MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

בפעם הראשונה שתפתח אותו, OpenPassword ייצור את הכספת שלך ואת ה־**Secret Key** שלך. הדפס או שמור את ה־Emergency Kit: בלי הסיסמה הראשית וה־Secret Key אף אחד, אפילו לא אתה, יכול לפתוח את הכספת.

**תוסף הדפדפן:** ב־**Settings › Browser extension** (הגדרות › תוסף דפדפן) הפעל את *Chrome and Edge integration* ולחץ על *Open folder* (פתיחת תיקייה). עבור אל `chrome://extensions` (או `edge://extensions`), הפעל את **מצב מפתח**, בחר **טעינת פריט לא ארוז** ובחר בתיקייה הזו. לאחר מכן לחץ על סמל OpenPassword בסרגל הכלים, לחץ על **Connect** (התחברות) ובדוק שהקוד זהה לקוד שמופיע באפליקציה.

נדרש Windows 10 או 11 (‏64 ביט) עם סביבת הריצה WebView2, שכבר כלולה בשניהם. הכספת נשמרת ב־`%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### בנייה מקוד המקור

צריך [Rust](https://rustup.rs) (גרסת stable), [Node.js](https://nodejs.org) 20 ומעלה וכלי הבנייה של Visual Studio C++‎.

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

בדיקות הדפדפן מפעילות Chrome אמיתי מול עותק בדיקה של האפליקציה: ראה [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>מבנה הפרויקט</b></summary>

| תיקייה | מה יש בה |
|---|---|
| `crates/op-core` | הצפנה, קובץ הכספת, רשומות סנכרון, שיתוף, קבוצות, מצב נסיעה, מפתחות גישה, SSH, ייבוא, TOTP והמחולל, כולל בדיקות |
| `crates/op-1password` | ייבוא ישיר מחשבון 1Password |
| `apps/desktop/src-tauri` | צד ה־Rust של האפליקציה: פקודות, Windows Hello, מחזיק מפתחות, לוח, נעילה אוטומטית, סנכרון ברשת המקומית, גשר לדפדפן, סוכן SSH, שרת CLI |
| `apps/desktop/src` | הממשק (React + TypeScript) |
| `apps/extension` | התוסף ל־Chrome/Edge ‏(Manifest V3, JavaScript פשוט, בלי שלב בנייה) |
| `apps/cli` | כלי שורת הפקודה `opw` |
| `tools` | בדיקות מקצה לקצה לדפדפן ולכלים למפתחים, וכלי ייצוא לשרת OpenPassword הישן |

</details>

## מפת דרכים

- [ ] סנכרון דרך תיקיית ענן בין המכשירים שלך
- [ ] שרת סנכרון באירוח עצמי ללא ידיעה (zero-knowledge)
- [ ] אפליקציות ל־Android ול־iOS
- [ ] התוסף בחנות האינטרנט של Chrome וב־Edge Add-ons; ‏Firefox
- [ ] גרסאות ל־macOS ול־Linux
- [ ] גישת חירום
- [ ] גרסאות חתומות דיגיטלית ועדכונים אוטומטיים

## תרומה לפרויקט

דיווחי באגים, רעיונות ובקשות משיכה (pull requests) יתקבלו בברכה: ראה [CONTRIBUTING.md](../../CONTRIBUTING.md). נא לדווח על בעיות אבטחה באופן פרטי, כמתואר ב־[SECURITY.md](../../SECURITY.md).

## פרטיות

ב־OpenPassword אין טלמטריה ואין חשבון. הוא מתחבר לאינטרנט רק לדברים שאתה יכול לראות ולכבות: סמלי אתרים, בדיקת סיסמאות שדלפו (רק 5 התווים הראשונים של גיבוב יוצאים מהמחשב שלך), הרשימה הציבורית של אתרים שנפרצו, ואם תפעיל אותה, בדיקת כתובות דוא"ל שנחשפו. ראה את [מדיניות הפרטיות](../../PRIVACY.md).

## רישיון

[MIT](../../LICENSE) © DemiLexor · פותח על ידי CloudBird Technologies. השם, הלוגו והסמל של OpenPassword נמצאים ב־[`docs/brand/`](../brand).

</div>
