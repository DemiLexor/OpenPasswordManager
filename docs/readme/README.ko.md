<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>한국어</b> ·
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

<img alt="OpenPassword: 로컬에서 동작하는 오픈 소스 비밀번호 관리자" src="../brand/banner.png" width="100%">

<p align="center">
  <b>내 비밀번호는 내 컴퓨터에. 암호화되고, 오픈 소스이며, 계정도 구독도 필요 없습니다.</b><br>
  비밀번호, 일회용 코드, 패스키, 카드, 메모, SSH 키를 하나의 보관함에 담고, 직접 허락하지 않는 한 PC 밖으로 나가지 않습니다.<br>
  Rust로 작성되었습니다. 브라우저에서 자동으로 입력하고, Windows Hello로 잠금을 해제하며, 가족이나 팀과 안전하게 공유할 수 있습니다.
</p>

<p align="center"><sub>개발: <b>CloudBird Technologies</b> · 관리: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2개의 비밀</h3>마스터 비밀번호 + 128비트 Secret Key(비밀 키)<br><sub>둘 다 없으면 도난당한 보관함 파일은 쓸모가 없습니다</sub></td>
    <td align="center" width="25%"><h3>100%</h3>디스크에 암호화되어 저장<br><sub>제목, URL, 태그, 보관함 이름까지</sub></td>
    <td align="center" width="25%"><h3>0</h3>필요한 서버나 계정<br><sub>동기화는 종단 간 암호화</sub></td>
    <td align="center" width="25%"><h3>90</h3>개의 종단 간 테스트<br><sub>실제 Chrome과 실제 터미널에서 실행</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="최신 버전" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="다운로드 수" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 및 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Rust로 작성" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT 라이선스" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Windows용 다운로드 (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="MSI 패키지" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Chrome 확장 프로그램" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="소스에서 빌드" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 및 11용 설치 프로그램으로, 관리자 권한이 필요 없습니다. MSI는 소프트웨어를 배포하는 IT 부서를 위한 것입니다.<br>Chrome 확장 프로그램은 Chrome, Edge, Brave 및 기타 Chromium 브라우저에서 작동하며, 스토어 등록은 현재 Google의 심사 중입니다.</sub>
</p>

> [!NOTE]
> **앱은 영어와 스페인어로 제공됩니다**(**Settings › General › Language**, 설정 › 일반 › 언어). 이 페이지는 24개 언어로 제공됩니다.
> 앱에 아직 코드 서명이 없어서, 처음 실행할 때 Windows SmartScreen에 "Windows의 PC 보호" 메시지가 나타날 수 있습니다. 이 경우
> **추가 정보**를 클릭한 다음 **실행**을 클릭하세요.

## 0.2.0의 새로운 기능

- **브라우저 확장 프로그램이 곧 [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)에 출시됩니다**(Google 심사 중). 새로운 디자인과 함께 모든 곳에 OpenPassword 아이콘이 적용되었습니다.
- **확장 프로그램 안의 비밀번호 생성기**: 무작위 비밀번호 또는 PIN, 길이, 숫자와 기호, 강도 표시줄을 제공하며, **Fill**(채우기)을 누르면 페이지에 바로 입력됩니다.
- **이메일이나 사용자 이름만 있는 입력란도 채웁니다**: 로그인의 첫 단계, 비밀번호 재설정 페이지, 레이블로만 알 수 있는 입력란까지.
- JavaScript로 가입하거나 로그인하는 **최신 사이트에서도 새 계정을 저장**합니다. 비밀번호가 바뀌면 **Update**(업데이트) 또는 **Save as new**(새로 저장)를 제안합니다.
- **"Google, Facebook, Apple, Microsoft, GitHub…로 로그인"**: OpenPassword가 이 방식을 사용하는 사이트를 기억했다가 그 버튼을 대신 눌러 줍니다.
- 설정에 **정보** 섹션이 추가되었고, 게시자는 CloudBird Technologies입니다.

0.1.0은 첫 번째 공개 릴리스였습니다. PC 안의 암호화된 보관함, Windows Hello, 공유와 그룹, Watchtower, 여행 모드, 개발자 도구, 그리고 1Password, Bitwarden, 브라우저, KeePass, LastPass에서 가져오기를 제공합니다.

전체 목록은 [CHANGELOG.md](../../CHANGELOG.md)에 있습니다.

## 스크린샷

| | |
|---|---|
| ![메인 창](../screenshots/main.png) 검색, 즐겨찾기, 태그를 지원하는 **모든 항목** | ![다크 모드](../screenshots/dark.png) **다크 모드**, 일회용 코드와 패스키 |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: 보안 점수와 유출 감지 | ![공유](../screenshots/sharing.png) **공유**: 연락처와 가족 또는 직장 그룹 |
| ![새 항목](../screenshots/new-item.png) 비밀번호 생성기가 포함된 **새 항목** | ![설정](../screenshots/settings.png) **설정**: 보안, 동기화, 브라우저, 개발자 |
| ![잠금 해제](../screenshots/unlock.png) 마스터 비밀번호 또는 Windows Hello로 **잠금 해제** | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: 개발자를 위한 해시와 암호화 |

## 브라우저 확장 프로그램

OpenPassword 확장 프로그램은 **Chrome, Edge, Brave** 및 기타 Chromium 브라우저에서 로그인, 패스키, 일회용 코드를 채우고 새 로그인을 저장합니다. 데스크톱 앱과 함께 작동하므로 보관함은 절대 내 PC를 떠나지 않습니다.

| | |
|---|---|
| ![한 번의 클릭으로 로그인](../chrome-web-store/images/en/1-autofill.png) **한 번의 클릭으로 로그인**: 로그인 입력란 안에 OpenPassword 버튼이 나타납니다 | ![비밀번호 생성기](../chrome-web-store/images/en/2-generator.png) 도구 모음의 생성기로 만드는 **강력한 비밀번호** |
| ![패스키](../chrome-web-store/images/en/3-passkeys.png) **패스키**: 패스키를 만들고 비밀번호 없이 로그인 | ![도구 모음 팝업](../chrome-web-store/images/en/4-popup.png) 도구 모음에서 보는 **이 사이트의 로그인**: 채우기 또는 복사 |
| ![저장 알림](../chrome-web-store/images/en/5-private.png) 동의하면 **새 로그인을 저장**하고, 바뀐 비밀번호를 업데이트 | |

<a id="install-and-connect-it"></a>

### 설치 및 연결

1. [OpenPassword 앱](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe)을 설치하고 보관함을 만드세요.
2. 앱에서 **Settings › Browser extension**(설정 › 브라우저 확장 프로그램)을 열고 **Chrome and Edge integration**(Chrome 및 Edge 연동)을 켜세요.
3. **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**에서 확장 프로그램을 추가하세요. Edge와 Brave에서도 그곳에서 설치할 수 있습니다.
   Google의 심사가 끝나기 전까지는 앱에 포함된 사본을 사용하세요. 같은 설정 페이지에서 **Open folder**(폴더 열기)를 누르고, `chrome://extensions`로 이동해 **개발자 모드**를 켠 뒤, **압축해제된 확장 프로그램을 로드합니다**를 선택하고 그 폴더를 고르세요.
4. 도구 모음의 OpenPassword 아이콘을 클릭하고(퍼즐 아이콘으로 고정할 수 있습니다) **Connect**(연결)를 누르세요. 앱에 코드가 표시됩니다. 양쪽 코드가 같으면 앱에서 **Allow**(허용)를 누르세요.

이것으로 끝입니다. 아이콘에는 현재 사이트에 저장된 로그인 수가 표시되고, 앱이 잠겨 있는 동안에는 자물쇠 🔒가 표시됩니다.

### 사용 방법

- **로그인 채우기:** 사용자 이름, 이메일 또는 비밀번호 입력란을 클릭하고 그 안의 OpenPassword 버튼을 누르거나 <kbd>Alt</kbd>+<kbd>↓</kbd>를 누른 다음, 계정을 선택하세요. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd>을 누르면 가장 잘 맞는 로그인을 바로 채웁니다.
- **2단계 인증 코드:** 일회용 코드 입력란에서는 메뉴가 현재 코드를 채웁니다. 로그인을 채울 때 페이지가 요구하면 코드도 함께 채워집니다.
- **새 계정:** 회원 가입 양식에서는 메뉴가 강력한 비밀번호를 제안합니다. 새 비밀번호나 바뀐 비밀번호가 있는 양식을 제출하면 OpenPassword가 **Save**(저장), **Update**(업데이트) 또는 **Save as new**(새로 저장) 중 무엇을 할지 묻습니다.
- **"Google/Facebook/…로 로그인":** 어떤 사이트에서 이 방식을 사용하면 OpenPassword가 기억할지 묻습니다. 다음번에는 메뉴에 *Sign in with Google*(Google로 로그인)이 표시되고, 사이트의 버튼을 대신 눌러 줍니다.
- **패스키:** 사이트가 패스키를 만들거나 사용하라고 요청하면, OpenPassword가 보관함에 저장하거나 그 패스키로 로그인하도록 제안합니다. *Use another method*(다른 방법 사용)를 선택하면 브라우저에 넘깁니다.
- **도구 모음 팝업:** 이 사이트의 로그인(채우기, 사용자 이름·비밀번호·2FA 코드 복사)과 비밀번호 생성기. 복사한 비밀 정보는 클립보드에서 자동으로 지워집니다.

### 작동 방식

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- 확장 프로그램은 **자체적으로 비밀번호를 갖고 있지 않으며** **어떤 서버와도** 통신하지 않습니다. Chrome 네이티브 메시징을 통해 내 PC의 앱에 요청하며, 이 채널은 종단 간 암호화되고 내가 확인한 코드로 페어링되어 있습니다.
- 로그인은 해당 사이트에서만 제안됩니다(같은 등록 가능 도메인이어야 하며, `https` 로그인은 `http`에서 절대 사용되지 않음). 사이트 주소는 페이지가 아니라 브라우저에서 가져오며, 앱이 다시 한번 확인합니다.
- 페이지가 로드될 때는 아무것도 채우지 않습니다. 클릭, 단축키 또는 팝업을 사용한 뒤에만 채웁니다. 버튼은 페이지가 읽거나 클릭할 수 없는 닫힌 shadow root 안에 있습니다.
- 언제든지 **Settings › Browser extension**(설정 › 브라우저 확장 프로그램)에서 브라우저의 연결을 해제할 수 있습니다.

자세한 내용은 [docs/SECURITY.md](../SECURITY.md)와 [PRIVACY.md](../../PRIVACY.md)에 있습니다.

## 주요 기능

- **보관함.** 모든 종류의 항목, 사용자 지정 필드, 태그, 즐겨찾기, 보관(아카이브), 비밀번호 기록, 최대 25MB의 첨부 파일, 여러 개의 보관함, 그리고 두 번째 드라이브에도 미러링할 수 있는 암호화된 일일 백업.
- **브라우저.** 로그인 입력란 안의 메뉴, 키보드 입력(<kbd>Alt</kbd>+<kbd>↓</kbd>), 저장 및 업데이트 알림, 2단계 로그인, 회원 가입 양식용 생성기, 일회용 코드, 패스키, 그리고 현재 사이트의 로그인을 보여 주는 배지. 오직 내 PC의 앱과만 통신합니다.
- **잠금 해제.** 마스터 비밀번호와 Secret Key, Windows Hello, 일정 시간 미사용 시, <kbd>Win</kbd>+<kbd>L</kbd> 입력 시, 절전 시, 그리고 (선택 사항으로) 최소화 시 자동 잠금. 복사한 비밀 정보는 클립보드 기록에 남지 않고 자동으로 지워집니다.
- **공유.** 직접 만나 비교할 수 있는 보안 코드가 있는 연락처 카드, 만료 기한을 둘 수 있는 `.opshare` 패키지, 그리고 "편집 가능"과 "읽기 전용" 구성원이 있는 그룹. 누군가를 내보내면 그룹의 키가 바뀝니다.
- **동기화.** 같은 네트워크에 있는 내 기기 간에 종단 간 암호화로, 서버 없이 동기화합니다. 동기화된 어느 기기에서든 복구할 수 있습니다.
- **Watchtower.** 보안 점수, 비밀번호를 절대 보내지 않는 유출 확인, 침해된 웹사이트, 2단계 인증(2FA)과 패스키 적용 현황, 그리고 선택 사항인 일일 점검.
- **여행 모드.** 가지고 다녀도 안전한 보관함을 표시하세요. 나머지는 돌아올 때까지 PC에서 사라집니다.
- **개발자.** SSH 에이전트(키는 보관함을 떠나지 않으며, 각 터미널은 앱에서 승인), `opw read`, `opw run`, `opw inject`, 1Password의 `op://` 참조, 그리고 PassEncrypt(bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>30초 만에 알아보는 개발자 도구</b></summary>

**Settings › Developer**(설정 › 개발자)에서 켜세요. 터미널이 처음으로 비밀 정보를 요청하면 OpenPassword가 허용할지 묻습니다.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## 보안

- **Argon2id**(256 MiB)가 마스터 비밀번호와 **Secret Key**를 계정을 여는 키로 변환합니다. Secret Key는 내 PC에서 생성되며, Windows 자격 증명 관리자와 인쇄할 수 있는 Emergency Kit(비상 키트)에 보관됩니다.
- 모든 레코드는 **XChaCha20-Poly1305**로 암호화되고 제자리에 묶여 있어, 아무도 모르게 레코드를 바꿔치기하거나 이전 상태로 되돌릴 수 없습니다. 무결성 매니페스트는 앱 밖에서 수정된 파일을 잡아냅니다.
- 창은 엄격한 Content-Security-Policy 아래에서 네트워크 접근도, 파일 접근도 없이 실행됩니다. 보관함이 잠기면 키는 메모리에서 지워집니다.
- 공유, 그룹, 동기화는 **종단 간 암호화**되고 서명됩니다. 파일을 보관하는 쪽(클라우드 폴더, 내 네트워크)은 암호문만 볼 수 있습니다.

OpenPassword가 막을 수 없는 부분까지 포함한 전체 설계는 [docs/SECURITY.md](../SECURITY.md)에 있습니다.

## 설치

**설치 프로그램:** [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe)를 다운로드해 실행하세요. 현재 사용자에게만 설치되므로 관리자 권한을 요구하지 않으며, 시작 메뉴에 OpenPassword가 추가됩니다. 다른 앱처럼 **설정 → 앱**에서 제거할 수 있습니다. 기업 배포를 위한 [MSI 패키지](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi)도 있습니다.

처음 실행하면 OpenPassword가 보관함과 **Secret Key**를 만듭니다. Emergency Kit를 인쇄하거나 저장하세요. 마스터 비밀번호와 Secret Key가 없으면 누구도, 심지어 나 자신도 보관함을 열 수 없습니다.

**브라우저 확장 프로그램:** [설치 및 연결](#install-and-connect-it)을 참고하세요. [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)에서 설치하거나 앱에 포함된 사본을 사용할 수 있습니다.

WebView2 런타임이 있는 Windows 10 또는 11(64비트)이 필요하며, 두 버전 모두 이미 포함하고 있습니다. 보관함은 `%LOCALAPPDATA%\com.cloudbird.openpassword`에 저장됩니다.

<a id="build-from-source"></a>

### 소스에서 빌드

[Rust](https://rustup.rs)(stable), [Node.js](https://nodejs.org) 20 이상, Visual Studio C++ 빌드 도구가 필요합니다.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

브라우저 테스트는 실제 Chrome을 앱의 테스트용 사본에 연결해 조작합니다. [tools/extension-e2e](../../tools/extension-e2e/README.md)를 참고하세요.

<details>
<summary><b>프로젝트 구조</b></summary>

| 폴더 | 내용 |
|---|---|
| `crates/op-core` | 암호화, 보관함 파일, 동기화 레코드, 공유, 그룹, 여행 모드, 패스키, SSH, 가져오기, TOTP, 생성기 및 테스트 |
| `crates/op-1password` | 1Password 계정에서 직접 가져오기 |
| `apps/desktop/src-tauri` | 앱의 Rust 부분: 명령, Windows Hello, 키체인, 클립보드, 자동 잠금, LAN 동기화, 브라우저 브리지, SSH 에이전트, CLI 서버 |
| `apps/desktop/src` | 인터페이스(React + TypeScript) |
| `apps/extension` | Chrome/Edge 확장 프로그램(Manifest V3, 순수 JavaScript, 빌드 단계 없음) |
| `apps/cli` | `opw` 명령줄 도구 |
| `tools` | 브라우저와 개발자 도구의 종단 간 테스트, 그리고 이전 OpenPassword 서버용 내보내기 도구 |

</details>

## 로드맵

- [ ] 내 기기 간에 클라우드 폴더를 통한 동기화
- [ ] 자체 호스팅 가능한 제로 지식 동기화 서버
- [ ] Android 및 iOS 앱
- [x] Chrome Web Store에 확장 프로그램 출시(심사 중)
- [ ] Edge 추가 기능 및 Firefox
- [ ] macOS 및 Linux 빌드
- [ ] 비상 접근
- [ ] 코드 서명된 릴리스와 자동 업데이트

## 기여하기

버그 신고, 아이디어, 풀 리퀘스트를 환영합니다. [CONTRIBUTING.md](../../CONTRIBUTING.md)를 참고하세요. 보안 문제는 [SECURITY.md](../../SECURITY.md)에 설명된 대로 비공개로 신고해 주세요.

## 개인정보 보호

OpenPassword에는 원격 측정(텔레메트리)도 계정도 없습니다. 인터넷에 연결하는 것은 직접 확인하고 끌 수 있는 기능뿐입니다. 웹사이트 아이콘, 유출된 비밀번호 확인(해시의 앞 5글자만 PC 밖으로 나갑니다), 유출된 웹사이트의 공개 목록, 그리고 켰을 경우 노출된 이메일 확인입니다. [개인정보 처리방침](../../PRIVACY.md)을 참고하세요.

## 라이선스

[MIT](../../LICENSE) © DemiLexor · 개발: CloudBird Technologies. OpenPassword의 이름, 로고, 아이콘은 [`docs/brand/`](../brand)에 있습니다.
