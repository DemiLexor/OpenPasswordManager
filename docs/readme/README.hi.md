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
  <b>हिंदी</b> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: एक लोकल और ओपन-सोर्स पासवर्ड मैनेजर" src="../brand/banner.png" width="100%">

<p align="center">
  <b>आपके पासवर्ड, आपके कंप्यूटर पर। एन्क्रिप्टेड, ओपन सोर्स, न कोई अकाउंट, न कोई सब्सक्रिप्शन।</b><br>
  पासवर्ड, वन-टाइम कोड, पासकी, कार्ड, नोट्स और SSH कुंजियाँ, सब एक ही वॉल्ट में, जो आपकी मर्ज़ी के बिना कभी आपके PC से बाहर नहीं जाता।<br>
  Rust में लिखा गया। आपके ब्राउज़र में अपने-आप भरता है, Windows Hello से खुलता है और आपके परिवार या टीम के साथ सुरक्षित रूप से शेयर करता है।
</p>

<p align="center"><sub>विकसित: <b>CloudBird Technologies</b> · अनुरक्षक: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 रहस्य</h3>मास्टर पासवर्ड + 128-बिट Secret Key<br><sub>चोरी हुई वॉल्ट फ़ाइल दोनों के बिना बेकार है</sub></td>
    <td align="center" width="25%"><h3>100%</h3>डिस्क पर एन्क्रिप्टेड<br><sub>शीर्षक, URL, टैग और वॉल्ट के नाम भी</sub></td>
    <td align="center" width="25%"><h3>0</h3>सर्वर या अकाउंट की ज़रूरत<br><sub>सिंक एंड-टू-एंड एन्क्रिप्टेड है</sub></td>
    <td align="center" width="25%"><h3>79</h3>एंड-टू-एंड जाँचें<br><sub>असली Chrome और असली टर्मिनल में</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="नवीनतम संस्करण" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="डाउनलोड" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 और 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Rust में लिखा गया" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT लाइसेंस" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Windows (x64) के लिए डाउनलोड करें" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI पैकेज" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="सोर्स से बिल्ड करें" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 और 11 के लिए इंस्टॉलर, एडमिनिस्ट्रेटर अधिकारों की ज़रूरत नहीं। MSI उन IT विभागों के लिए है जो सॉफ़्टवेयर डिप्लॉय करते हैं।</sub>
</p>

> [!NOTE]
> **ऐप अंग्रेज़ी और स्पैनिश में उपलब्ध है** (Settings › General › Language); यह पेज 24 भाषाओं में उपलब्ध है।
> पहली बार Windows SmartScreen "Windows protected your PC" दिखा सकता है, क्योंकि ऐप अभी कोड-साइन नहीं है: पहले
> **More info** पर क्लिक करें, फिर **Run anyway** पर।

## 0.1.0 में नया क्या है

पहली सार्वजनिक रिलीज़:

- **आपके PC पर एक एन्क्रिप्टेड वॉल्ट**: लॉगिन, वन-टाइम कोड (TOTP), पासकी, क्रेडिट कार्ड, बैंक खाते, पहचान, सुरक्षित नोट्स, Wi-Fi, सर्वर, SSH कुंजियाँ और फ़ाइल अटैचमेंट, जितने चाहें उतने वॉल्ट में।
- Chrome और Edge के लिए **ब्राउज़र एक्सटेंशन**: फ़ील्ड के अंदर के मेनू से लॉगिन और वन-टाइम कोड भरता है, पासवर्ड सेव या अपडेट करने का सुझाव देता है, मज़बूत पासवर्ड बनाता है और **पासकी बनाता और इस्तेमाल करता है**।
- **Windows Hello**: अपने चेहरे, फ़िंगरप्रिंट या PIN से अनलॉक करें, ऐसी कुंजी के साथ जो PC की TPM चिप में रहती है।
- **शेयरिंग**: किसी को भी कोड के साथ आइटम भेजें, या किसी संपर्क के लिए सील करके, और ऐसे **समूह** (परिवार, काम, दोस्त) बनाएँ जो उस फ़ोल्डर के ज़रिए सिंक रहते हैं जिसे आप पहले से शेयर करते हैं (OneDrive, Google Drive, Dropbox…)।
- **Watchtower**: कमज़ोर, दोबारा इस्तेमाल किए गए और पुराने पासवर्ड, लीक हुए पासवर्ड (k-anonymity से जाँचे गए), हैक हुई वेबसाइटें और उजागर ई-मेल पते।
- **ट्रैवल मोड**: जिन वॉल्ट की यात्रा में ज़रूरत नहीं, वे कंप्यूटर से हटा दिए जाते हैं और एक वन-टाइम कोड से वापस आ जाते हैं।
- **डेवलपर टूल**: Git और OpenSSH के लिए एक SSH एजेंट, और `opw` कमांड-लाइन टूल, जिससे स्क्रिप्ट में सीक्रेट बिना लिखे इस्तेमाल किए जा सकते हैं।
- 1Password (सीधे आपके अकाउंट से भी), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass और LastPass से **इंपोर्ट**।

पूरी सूची [CHANGELOG.md](../../CHANGELOG.md) में है।

## स्क्रीनशॉट

| | |
|---|---|
| ![मुख्य विंडो](../screenshots/main.png) **आपके सभी आइटम**, खोज, पसंदीदा और टैग के साथ | ![डार्क मोड](../screenshots/dark.png) **डार्क मोड**, वन-टाइम कोड और पासकी |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: सुरक्षा स्कोर और लीक की पहचान | ![शेयरिंग](../screenshots/sharing.png) **शेयरिंग**: संपर्क और परिवार या काम के समूह |
| ![नया आइटम](../screenshots/new-item.png) पासवर्ड जनरेटर के साथ **नया आइटम** | ![सेटिंग्स](../screenshots/settings.png) **सेटिंग्स**: सुरक्षा, सिंक, ब्राउज़र, डेवलपर |
| ![अनलॉक](../screenshots/unlock.png) मास्टर पासवर्ड या Windows Hello से **अनलॉक** | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: डेवलपर्स के लिए हैश और एन्क्रिप्शन |

## यह क्या करता है

- **वॉल्ट।** हर तरह के आइटम, कस्टम फ़ील्ड, टैग, पसंदीदा, आर्काइव, पासवर्ड इतिहास, 25 MB तक के अटैचमेंट, कई वॉल्ट और एक एन्क्रिप्टेड दैनिक बैकअप, जिसकी कॉपी दूसरी ड्राइव पर भी रखी जा सकती है।
- **ब्राउज़र।** लॉगिन फ़ील्ड के अंदर एक मेनू, कीबोर्ड से भरना (<kbd>Alt</kbd>+<kbd>↓</kbd>), सेव और अपडेट करने के सुझाव, दो-चरणों वाले साइन-इन, साइन-अप फ़ॉर्म के लिए जनरेटर, वन-टाइम कोड, पासकी और मौजूदा साइट के लॉगिन दिखाने वाला बैज। यह सिर्फ़ आपके अपने PC के ऐप से ही बात करता है।
- **अनलॉक।** मास्टर पासवर्ड और Secret Key, Windows Hello, निष्क्रियता पर, <kbd>Win</kbd>+<kbd>L</kbd> पर, स्लीप पर और (वैकल्पिक रूप से) मिनिमाइज़ करने पर अपने-आप लॉक। कॉपी किए गए सीक्रेट क्लिपबोर्ड इतिहास से बाहर रखे जाते हैं और अपने-आप मिटा दिए जाते हैं।
- **शेयरिंग।** आमने-सामने मिलान करने के लिए सुरक्षा कोड वाले संपर्क कार्ड, समय-सीमा वाले `.opshare` पैकेज, और "can edit" व "read only" सदस्यों वाले समूह। किसी को हटाने पर समूह की कुंजी बदल जाती है।
- **सिंक।** एक ही नेटवर्क पर आपके डिवाइसों के बीच, एंड-टू-एंड एन्क्रिप्टेड और बिना किसी सर्वर के; किसी भी सिंक किए गए डिवाइस से रिकवरी।
- **Watchtower।** एक सुरक्षा स्कोर, लीक की जाँच जो कभी आपके पासवर्ड नहीं भेजती, हैक हुई वेबसाइटें, 2FA और पासकी कवरेज, और एक वैकल्पिक दैनिक जाँच।
- **ट्रैवल मोड।** उन वॉल्ट को चिह्नित करें जिनके साथ यात्रा करना सुरक्षित है; बाकी आपके लौटने तक PC से हट जाते हैं।
- **डेवलपर।** SSH एजेंट (कुंजियाँ कभी वॉल्ट से बाहर नहीं जातीं, हर टर्मिनल को ऐप में मंज़ूरी दी जाती है), `opw read`, `opw run`, `opw inject`, 1Password के `op://` रेफ़रेंस और PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES)।

<details>
<summary><b>30 सेकंड में डेवलपर टूल</b></summary>

इन्हें **Settings › Developer** (सेटिंग्स › डेवलपर) में चालू करें। जब कोई टर्मिनल पहली बार कोई सीक्रेट माँगता है, तो OpenPassword आपसे अनुमति माँगता है।

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## सुरक्षा

- **Argon2id** (256 MiB) आपके मास्टर पासवर्ड और **Secret Key** (गुप्त कुंजी) को उस कुंजी में बदलता है जो आपका अकाउंट खोलती है; Secret Key आपके PC पर बनती है और Windows Credential Manager में तथा आपकी प्रिंट करने योग्य Emergency Kit (आपातकालीन किट) में रखी जाती है।
- हर रिकॉर्ड **XChaCha20-Poly1305** से एन्क्रिप्ट होता है और अपनी जगह से बंधा होता है, ताकि रिकॉर्ड को बिना पता चले बदला या पुराने संस्करण पर लौटाया न जा सके; एक इंटीग्रिटी मैनिफ़ेस्ट ऐप के बाहर संपादित फ़ाइलों को पकड़ लेता है।
- विंडो एक सख़्त Content-Security-Policy के तहत चलती है, बिना नेटवर्क एक्सेस और बिना फ़ाइलों तक पहुँच के; वॉल्ट लॉक होने पर कुंजियाँ मेमोरी से मिटा दी जाती हैं।
- शेयरिंग, समूह और सिंक **एंड-टू-एंड एन्क्रिप्टेड** और साइन किए हुए हैं। जो भी फ़ाइलें स्टोर करता है (कोई क्लाउड फ़ोल्डर, आपका नेटवर्क), उसे सिर्फ़ सिफ़रटेक्स्ट दिखता है।

पूरा डिज़ाइन, जिसमें यह भी शामिल है कि OpenPassword आपको किन चीज़ों से नहीं बचा सकता, [docs/SECURITY.md](../SECURITY.md) में है।

## इंस्टॉल करें

**इंस्टॉलर:** [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) डाउनलोड करें और चलाएँ। यह सिर्फ़ आपके यूज़र के लिए इंस्टॉल होता है, इसलिए एडमिनिस्ट्रेटर अधिकार नहीं माँगता, और OpenPassword को Start मेनू में जोड़ देता है। इसे किसी भी दूसरे ऐप की तरह **सेटिंग्स → ऐप्स** से हटाएँ। कंपनियों में डिप्लॉयमेंट के लिए एक [MSI पैकेज](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi) भी है।

पहली बार खोलने पर OpenPassword आपका वॉल्ट और आपकी **Secret Key** बनाता है। Emergency Kit प्रिंट करें या सेव करें: मास्टर पासवर्ड और Secret Key के बिना कोई भी, यहाँ तक कि आप भी, वॉल्ट नहीं खोल सकता।

**ब्राउज़र एक्सटेंशन:** **Settings › Browser extension** (सेटिंग्स › ब्राउज़र एक्सटेंशन) में *Chrome and Edge integration* चालू करें और *Open folder* (फ़ोल्डर खोलें) दबाएँ। `chrome://extensions` (या `edge://extensions`) पर जाएँ, **Developer mode** (डेवलपर मोड) चालू करें, **Load unpacked** (अनपैक्ड लोड करें) चुनें और वही फ़ोल्डर चुनें। फिर टूलबार में OpenPassword आइकन पर क्लिक करें, **Connect** (कनेक्ट करें) दबाएँ और जाँचें कि कोड ऐप में दिख रहे कोड से मेल खाता है।

इसके लिए WebView2 रनटाइम के साथ Windows 10 या 11 (64-बिट) चाहिए, जो दोनों में पहले से शामिल है। वॉल्ट `%LOCALAPPDATA%\com.cloudbird.openpassword` में रहता है।

<a id="build-from-source"></a>

### सोर्स से बिल्ड करें

आपको [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 या नया और Visual Studio C++ बिल्ड टूल चाहिए।

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

ब्राउज़र टेस्ट ऐप की एक टेस्ट कॉपी पर असली Chrome चलाते हैं: देखें [tools/extension-e2e](../../tools/extension-e2e/README.md)।

<details>
<summary><b>प्रोजेक्ट की संरचना</b></summary>

| फ़ोल्डर | इसमें क्या है |
|---|---|
| `crates/op-core` | एन्क्रिप्शन, वॉल्ट फ़ाइल, सिंक रिकॉर्ड, शेयरिंग, समूह, ट्रैवल मोड, पासकी, SSH, इंपोर्ट, TOTP और जनरेटर, टेस्ट के साथ |
| `crates/op-1password` | 1Password अकाउंट से सीधा इंपोर्ट |
| `apps/desktop/src-tauri` | ऐप का Rust हिस्सा: कमांड, Windows Hello, कीचेन, क्लिपबोर्ड, ऑटो-लॉक, LAN सिंक, ब्राउज़र ब्रिज, SSH एजेंट, CLI सर्वर |
| `apps/desktop/src` | इंटरफ़ेस (React + TypeScript) |
| `apps/extension` | Chrome/Edge एक्सटेंशन (Manifest V3, सादा JavaScript, कोई बिल्ड चरण नहीं) |
| `apps/cli` | `opw` कमांड-लाइन टूल |
| `tools` | ब्राउज़र और डेवलपर टूल के एंड-टू-एंड टेस्ट, और पुराने OpenPassword सर्वर के लिए एक एक्सपोर्टर |

</details>

## रोडमैप

- [ ] आपके अपने डिवाइसों के बीच क्लाउड फ़ोल्डर के ज़रिए सिंक
- [ ] सेल्फ़-होस्टेड ज़ीरो-नॉलेज सिंक सर्वर
- [ ] Android और iOS ऐप
- [ ] Chrome Web Store और Edge Add-ons में एक्सटेंशन; Firefox
- [ ] macOS और Linux बिल्ड
- [ ] आपातकालीन एक्सेस
- [ ] कोड-साइन की गई रिलीज़ और ऑटोमैटिक अपडेट

## योगदान

बग रिपोर्ट, सुझाव और पुल रिक्वेस्ट का स्वागत है: देखें [CONTRIBUTING.md](../../CONTRIBUTING.md)। कृपया सुरक्षा से जुड़ी समस्याएँ निजी तौर पर रिपोर्ट करें, जैसा [SECURITY.md](../../SECURITY.md) में बताया गया है।

## गोपनीयता

OpenPassword में न कोई टेलीमेट्री है, न कोई अकाउंट। यह सिर्फ़ उन्हीं चीज़ों के लिए ऑनलाइन जाता है जिन्हें आप देख और बंद कर सकते हैं: वेबसाइट आइकन, लीक हुए पासवर्ड की जाँच (हैश के सिर्फ़ पहले 5 अक्षर आपके PC से बाहर जाते हैं), लीक हुई वेबसाइटों की सार्वजनिक सूची और, अगर आप चालू करें, तो उजागर ई-मेल की जाँच। [गोपनीयता नीति](../../PRIVACY.md) देखें।

## लाइसेंस

[MIT](../../LICENSE) © DemiLexor · विकसित: CloudBird Technologies। OpenPassword का नाम, लोगो और आइकन [`docs/brand/`](../brand) में हैं।
