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
  <b>ไทย</b> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: โปรแกรมจัดการรหัสผ่านแบบโลคัลและโอเพนซอร์ส" src="../brand/banner.png" width="100%">

<p align="center">
  <b>รหัสผ่านของคุณ อยู่บนคอมพิวเตอร์ของคุณ เข้ารหัส เป็นโอเพนซอร์ส ไม่ต้องมีบัญชีและไม่ต้องสมัครสมาชิก</b><br>
  รหัสผ่าน รหัสใช้ครั้งเดียว พาสคีย์ บัตร โน้ต และคีย์ SSH รวมอยู่ในห้องนิรภัยเดียว ซึ่งจะไม่ออกจาก PC ของคุณเลยหากคุณไม่อนุญาต<br>
  เขียนด้วย Rust กรอกข้อมูลในเบราว์เซอร์ให้อัตโนมัติ ปลดล็อกด้วย Windows Hello และแชร์ให้ครอบครัวหรือทีมของคุณได้อย่างปลอดภัย
</p>

<p align="center"><sub>พัฒนาโดย <b>CloudBird Technologies</b> · ดูแลโดย <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 ความลับ</h3>รหัสผ่านหลัก + Secret Key ขนาด 128 บิต<br><sub>ไฟล์ห้องนิรภัยที่ถูกขโมยไปจะไร้ประโยชน์หากไม่มีทั้งสองอย่าง</sub></td>
    <td align="center" width="25%"><h3>100%</h3>เข้ารหัสบนดิสก์<br><sub>รวมถึงชื่อรายการ URL แท็ก และชื่อห้องนิรภัย</sub></td>
    <td align="center" width="25%"><h3>0</h3>เซิร์ฟเวอร์หรือบัญชีที่ต้องใช้<br><sub>การซิงค์เข้ารหัสแบบต้นทางถึงปลายทาง</sub></td>
    <td align="center" width="25%"><h3>79</h3>การทดสอบแบบ end-to-end<br><sub>บน Chrome จริงและเทอร์มินัลจริง</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="เวอร์ชันล่าสุด" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="จำนวนดาวน์โหลด" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 และ 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="เขียนด้วย Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="สัญญาอนุญาต MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="ดาวน์โหลดสำหรับ Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="แพ็กเกจ MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="บิลด์จากซอร์สโค้ด" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>ตัวติดตั้งสำหรับ Windows 10 และ 11 ไม่ต้องใช้สิทธิ์ผู้ดูแลระบบ ส่วน MSI มีไว้สำหรับฝ่ายไอทีที่ต้องติดตั้งซอฟต์แวร์ให้ทั้งองค์กร</sub>
</p>

> [!NOTE]
> **แอปมีให้ใช้งานเป็นภาษาอังกฤษและภาษาสเปน** (Settings › General › Language) ส่วนหน้านี้มีให้อ่านถึง 24 ภาษา
> ในครั้งแรก Windows SmartScreen อาจแสดงข้อความ "Windows protected your PC" เนื่องจากแอปยังไม่ได้ลงนามรหัส (code-signed): ให้คลิก
> **More info** แล้วคลิก **Run anyway**

## มีอะไรใหม่ในเวอร์ชัน 0.1.0

รุ่นเผยแพร่สาธารณะรุ่นแรก:

- **ห้องนิรภัยที่เข้ารหัสบน PC ของคุณ**: ข้อมูลเข้าสู่ระบบ รหัสใช้ครั้งเดียว (TOTP) พาสคีย์ บัตรเครดิต บัญชีธนาคาร ข้อมูลประจำตัว โน้ตที่ปลอดภัย Wi-Fi เซิร์ฟเวอร์ คีย์ SSH และไฟล์แนบ สร้างห้องนิรภัยได้มากเท่าที่ต้องการ
- **ส่วนขยายเบราว์เซอร์** สำหรับ Chrome และ Edge: กรอกข้อมูลเข้าสู่ระบบและรหัสใช้ครั้งเดียวจากเมนูภายในช่องกรอก เสนอให้บันทึกหรืออัปเดตรหัสผ่าน สร้างรหัสผ่านที่รัดกุม และ**สร้างและใช้พาสคีย์**ได้
- **Windows Hello**: ปลดล็อกด้วยใบหน้า ลายนิ้วมือ หรือ PIN โดยใช้คีย์ที่เก็บอยู่ในชิป TPM ของ PC
- **การแชร์**: ส่งรายการให้ใครก็ได้พร้อมรหัส หรือปิดผนึกให้เฉพาะผู้ติดต่อคนใดคนหนึ่ง และสร้าง**กลุ่ม** (ครอบครัว ที่ทำงาน เพื่อน) ที่ซิงค์กันผ่านโฟลเดอร์ที่คุณแชร์อยู่แล้ว (OneDrive, Google Drive, Dropbox…)
- **Watchtower**: รหัสผ่านที่อ่อนแอ ใช้ซ้ำ และเก่า รหัสผ่านที่รั่วไหล (ตรวจสอบด้วย k-anonymity) เว็บไซต์ที่ถูกเจาะ และที่อยู่อีเมลที่ถูกเปิดเผย
- **โหมดเดินทาง**: ห้องนิรภัยที่ไม่จำเป็นระหว่างการเดินทางจะถูกนำออกจากคอมพิวเตอร์ และกลับมาได้ด้วยรหัสใช้ครั้งเดียว
- **เครื่องมือสำหรับนักพัฒนา**: SSH agent สำหรับ Git และ OpenSSH และเครื่องมือบรรทัดคำสั่ง `opw` สำหรับใช้ข้อมูลลับในสคริปต์โดยไม่ต้องเขียนลงไปตรง ๆ
- **นำเข้า**จาก 1Password (รวมถึงนำเข้าจากบัญชีของคุณโดยตรง), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass และ LastPass

รายการทั้งหมดอยู่ใน [CHANGELOG.md](../../CHANGELOG.md)

## ภาพหน้าจอ

| | |
|---|---|
| ![หน้าต่างหลัก](../screenshots/main.png) **รายการทั้งหมดของคุณ** พร้อมการค้นหา รายการโปรด และแท็ก | ![โหมดมืด](../screenshots/dark.png) **โหมดมืด** รหัสใช้ครั้งเดียว และพาสคีย์ |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: คะแนนความปลอดภัยและการตรวจจับข้อมูลรั่วไหล | ![การแชร์](../screenshots/sharing.png) **การแชร์**: ผู้ติดต่อและกลุ่มครอบครัวหรือที่ทำงาน |
| ![รายการใหม่](../screenshots/new-item.png) **รายการใหม่** พร้อมตัวสร้างรหัสผ่าน | ![การตั้งค่า](../screenshots/settings.png) **การตั้งค่า**: ความปลอดภัย การซิงค์ เบราว์เซอร์ นักพัฒนา |
| ![ปลดล็อก](../screenshots/unlock.png) **ปลดล็อก**ด้วยรหัสผ่านหลักหรือ Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: แฮชและการเข้ารหัสสำหรับนักพัฒนา |

## ความสามารถ

- **ห้องนิรภัย** รายการทุกประเภท ฟิลด์กำหนดเอง แท็ก รายการโปรด คลังเก็บถาวร ประวัติรหัสผ่าน ไฟล์แนบสูงสุด 25 MB หลายห้องนิรภัย และการสำรองข้อมูลรายวันแบบเข้ารหัสที่ทำสำเนาไปยังไดรฟ์ที่สองได้ด้วย
- **เบราว์เซอร์** เมนูภายในช่องเข้าสู่ระบบ การกรอกด้วยแป้นพิมพ์ (<kbd>Alt</kbd>+<kbd>↓</kbd>) ข้อความเสนอให้บันทึกและอัปเดต การลงชื่อเข้าใช้แบบสองขั้นตอน ตัวสร้างรหัสผ่านสำหรับฟอร์มสมัครสมาชิก รหัสใช้ครั้งเดียว พาสคีย์ และป้ายแสดงข้อมูลเข้าสู่ระบบของเว็บไซต์ปัจจุบัน ส่วนขยายจะสื่อสารกับแอปบน PC ของคุณเองเท่านั้น
- **การปลดล็อก** รหัสผ่านหลักร่วมกับ Secret Key, Windows Hello, ล็อกอัตโนมัติเมื่อไม่มีการใช้งาน เมื่อกด <kbd>Win</kbd>+<kbd>L</kbd> เมื่อเข้าสู่โหมดสลีป และ (หากเลือก) เมื่อย่อหน้าต่าง ข้อมูลลับที่คัดลอกจะไม่ถูกเก็บในประวัติคลิปบอร์ดและจะถูกล้างโดยอัตโนมัติ
- **การแชร์** การ์ดผู้ติดต่อพร้อมรหัสความปลอดภัยสำหรับเทียบกันต่อหน้า แพ็กเกจ `.opshare` ที่กำหนดวันหมดอายุได้ และกลุ่มที่มีสมาชิกแบบ "can edit" และ "read only" เมื่อนำใครออก คีย์ของกลุ่มจะถูกเปลี่ยน
- **การซิงค์** ระหว่างอุปกรณ์ของคุณในเครือข่ายเดียวกัน เข้ารหัสแบบต้นทางถึงปลายทางและไม่ต้องใช้เซิร์ฟเวอร์ใด ๆ กู้คืนได้จากอุปกรณ์ใดก็ได้ที่ซิงค์ไว้
- **Watchtower** คะแนนความปลอดภัย การตรวจสอบข้อมูลรั่วไหลที่ไม่เคยส่งรหัสผ่านของคุณออกไป เว็บไซต์ที่ถูกเจาะ การครอบคลุมของ 2FA และพาสคีย์ และการตรวจสอบรายวันแบบเลือกเปิดได้
- **โหมดเดินทาง** ทำเครื่องหมายห้องนิรภัยที่ปลอดภัยสำหรับพกไประหว่างเดินทาง ส่วนที่เหลือจะออกจาก PC จนกว่าคุณจะกลับมา
- **นักพัฒนา** SSH agent (คีย์ไม่เคยออกจากห้องนิรภัย และแต่ละเทอร์มินัลต้องได้รับอนุมัติในแอป), `opw read`, `opw run`, `opw inject`, การอ้างอิง `op://` จาก 1Password และ PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES)

<details>
<summary><b>เครื่องมือนักพัฒนาใน 30 วินาที</b></summary>

เปิดใช้งานได้ใน **Settings › Developer** (การตั้งค่า › นักพัฒนา) ครั้งแรกที่เทอร์มินัลขอข้อมูลลับ OpenPassword จะขอให้คุณอนุญาตก่อน

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## ความปลอดภัย

- **Argon2id** (256 MiB) แปลงรหัสผ่านหลักและ **Secret Key** (คีย์ลับ) ของคุณให้เป็นคีย์ที่ใช้เปิดบัญชี โดย Secret Key จะถูกสร้างขึ้นบน PC ของคุณ และเก็บไว้ใน Windows Credential Manager และใน Emergency Kit (ชุดฉุกเฉิน) ที่คุณพิมพ์ออกมาได้
- ทุกเรคคอร์ดถูกเข้ารหัสด้วย **XChaCha20-Poly1305** และผูกไว้กับตำแหน่งของตัวเอง จึงไม่สามารถสลับหรือย้อนกลับเรคคอร์ดได้โดยไม่มีใครสังเกต และมีรายการตรวจสอบความสมบูรณ์ (integrity manifest) ที่จับไฟล์ซึ่งถูกแก้ไขจากภายนอกแอปได้
- หน้าต่างแอปทำงานภายใต้ Content-Security-Policy ที่เข้มงวด ไม่มีสิทธิ์เข้าถึงเครือข่ายและไม่มีสิทธิ์เข้าถึงไฟล์ และคีย์จะถูกลบออกจากหน่วยความจำเมื่อห้องนิรภัยถูกล็อก
- การแชร์ กลุ่ม และการซิงค์ล้วน**เข้ารหัสแบบต้นทางถึงปลายทาง**และมีการลงนาม ผู้ที่เก็บไฟล์ (โฟลเดอร์คลาวด์ หรือเครือข่ายของคุณ) จะเห็นเพียงข้อมูลที่เข้ารหัสแล้วเท่านั้น

การออกแบบทั้งหมด รวมถึงสิ่งที่ OpenPassword ไม่สามารถปกป้องคุณได้ อยู่ใน [docs/SECURITY.md](../SECURITY.md)

## การติดตั้ง

**ตัวติดตั้ง:** ดาวน์โหลด [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) แล้วเรียกใช้ โปรแกรมจะติดตั้งให้เฉพาะผู้ใช้ของคุณ จึงไม่ขอสิทธิ์ผู้ดูแลระบบ และจะเพิ่ม OpenPassword ลงในเมนู Start ถอนการติดตั้งได้จาก **การตั้งค่า → แอป** เช่นเดียวกับแอปอื่น ๆ สำหรับการติดตั้งในองค์กรยังมี[แพ็กเกจ MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi) ให้ด้วย

เมื่อเปิดครั้งแรก OpenPassword จะสร้างห้องนิรภัยและ **Secret Key** ของคุณ โปรดพิมพ์หรือบันทึก Emergency Kit ไว้ เพราะหากไม่มีรหัสผ่านหลักและ Secret Key จะไม่มีใครเปิดห้องนิรภัยได้ แม้แต่ตัวคุณเอง

**ส่วนขยายเบราว์เซอร์:** ใน **Settings › Browser extension** (การตั้งค่า › ส่วนขยายเบราว์เซอร์) ให้เปิด *Chrome and Edge integration* แล้วกด *Open folder* (เปิดโฟลเดอร์) ไปที่ `chrome://extensions` (หรือ `edge://extensions`) เปิด **Developer mode** (โหมดนักพัฒนาซอฟต์แวร์) เลือก **Load unpacked** (โหลดส่วนขยายที่แตกไฟล์แล้ว) และเลือกโฟลเดอร์นั้น จากนั้นคลิกไอคอน OpenPassword บนแถบเครื่องมือ กด **Connect** (เชื่อมต่อ) แล้วตรวจสอบว่ารหัสตรงกับรหัสที่แสดงในแอป

ต้องใช้ Windows 10 หรือ 11 (64 บิต) ที่มี WebView2 runtime ซึ่งมีมาให้แล้วในทั้งสองเวอร์ชัน ห้องนิรภัยจะเก็บอยู่ที่ `%LOCALAPPDATA%\com.cloudbird.openpassword`

<a id="build-from-source"></a>

### บิลด์จากซอร์สโค้ด

คุณต้องมี [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 ขึ้นไป และ Visual Studio C++ build tools

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

การทดสอบเบราว์เซอร์จะควบคุม Chrome จริงให้ทำงานกับแอปฉบับทดสอบ: ดู [tools/extension-e2e](../../tools/extension-e2e/README.md)

<details>
<summary><b>โครงสร้างโปรเจกต์</b></summary>

| โฟลเดอร์ | สิ่งที่อยู่ข้างใน |
|---|---|
| `crates/op-core` | การเข้ารหัส ไฟล์ห้องนิรภัย เรคคอร์ดการซิงค์ การแชร์ กลุ่ม โหมดเดินทาง พาสคีย์ SSH การนำเข้า TOTP และตัวสร้างรหัสผ่าน พร้อมการทดสอบ |
| `crates/op-1password` | การนำเข้าโดยตรงจากบัญชี 1Password |
| `apps/desktop/src-tauri` | ส่วน Rust ของแอป: คำสั่ง, Windows Hello, keychain, คลิปบอร์ด, ล็อกอัตโนมัติ, ซิงค์ผ่าน LAN, สะพานเชื่อมเบราว์เซอร์, SSH agent, เซิร์ฟเวอร์ CLI |
| `apps/desktop/src` | ส่วนติดต่อผู้ใช้ (React + TypeScript) |
| `apps/extension` | ส่วนขยาย Chrome/Edge (Manifest V3, JavaScript ล้วน, ไม่มีขั้นตอนบิลด์) |
| `apps/cli` | เครื่องมือบรรทัดคำสั่ง `opw` |
| `tools` | การทดสอบแบบ end-to-end สำหรับเบราว์เซอร์และเครื่องมือนักพัฒนา และเครื่องมือส่งออกข้อมูลสำหรับเซิร์ฟเวอร์ OpenPassword รุ่นเก่า |

</details>

## แผนงาน

- [ ] ซิงค์ผ่านโฟลเดอร์คลาวด์ระหว่างอุปกรณ์ของคุณเอง
- [ ] เซิร์ฟเวอร์ซิงค์แบบ zero-knowledge ที่โฮสต์เองได้
- [ ] แอป Android และ iOS
- [ ] ส่วนขยายใน Chrome Web Store และ Edge Add-ons; Firefox
- [ ] บิลด์สำหรับ macOS และ Linux
- [ ] การเข้าถึงในกรณีฉุกเฉิน
- [ ] รุ่นเผยแพร่ที่ลงนามรหัสและการอัปเดตอัตโนมัติ

## การมีส่วนร่วม

ยินดีต้อนรับรายงานบั๊ก ไอเดีย และ pull request: ดู [CONTRIBUTING.md](../../CONTRIBUTING.md) โปรดรายงานปัญหาด้านความปลอดภัยแบบส่วนตัวตามที่อธิบายไว้ใน [SECURITY.md](../../SECURITY.md)

## ความเป็นส่วนตัว

OpenPassword ไม่มีการเก็บข้อมูลการใช้งาน (telemetry) และไม่ต้องมีบัญชี แอปจะออนไลน์เฉพาะสำหรับสิ่งที่คุณมองเห็นและปิดได้เท่านั้น ได้แก่ ไอคอนเว็บไซต์ การตรวจสอบรหัสผ่านที่รั่วไหล (มีเพียง 5 อักขระแรกของแฮชเท่านั้นที่ออกจาก PC ของคุณ) รายชื่อสาธารณะของเว็บไซต์ที่ถูกเจาะ และหากคุณเปิดใช้งาน ก็จะมีการตรวจสอบอีเมลที่ถูกเปิดเผย ดู[นโยบายความเป็นส่วนตัว](../../PRIVACY.md)

## สัญญาอนุญาต

[MIT](../../LICENSE) © DemiLexor · พัฒนาโดย CloudBird Technologies ชื่อ โลโก้ และไอคอนของ OpenPassword อยู่ใน [`docs/brand/`](../brand)
