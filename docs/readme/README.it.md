<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Italiano</b> ·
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

<img alt="OpenPassword: un gestore di password locale e open source" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Le tue password, sul tuo computer. Cifrate, open source, senza account e senza abbonamento.</b><br>
  Password, codici monouso, passkey, carte, note e chiavi SSH in un'unica cassaforte che non lascia mai il tuo PC, a meno che non sia tu a deciderlo.<br>
  Scritto in Rust. Compila i moduli nel browser, si sblocca con Windows Hello e si condivide in sicurezza con la famiglia o il team.
</p>

<p align="center"><sub>Sviluppato da <b>CloudBird Technologies</b> · mantenuto da <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 segreti</h3>password principale + Secret Key a 128 bit<br><sub>un file della cassaforte rubato è inutile senza entrambi</sub></td>
    <td align="center" width="25%"><h3>100%</h3>cifrato su disco<br><sub>anche titoli, URL, tag e nomi delle casseforti</sub></td>
    <td align="center" width="25%"><h3>0</h3>server o account necessari<br><sub>la sincronizzazione è cifrata end-to-end</sub></td>
    <td align="center" width="25%"><h3>90</h3>test end-to-end<br><sub>in un vero Chrome e in veri terminali</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Ultima versione" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Download" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 e 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Scritto in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licenza MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Scarica per Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Pacchetto MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Estensione per Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compila dai sorgenti" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un programma di installazione per Windows 10 e 11, senza bisogno di diritti di amministratore. L'MSI è pensato per i reparti IT che distribuiscono software.<br>L'estensione per Chrome funziona con Chrome, Edge, Brave e gli altri browser Chromium; la sua scheda sullo store è in revisione da parte di Google.</sub>
</p>

> [!NOTE]
> **L'app è disponibile in inglese e spagnolo** (Settings › General › Language); questa pagina è disponibile in 24 lingue.
> La prima volta Windows SmartScreen potrebbe mostrare "PC protetto da Windows", perché l'app non ha ancora una firma digitale: fai clic su
> **Ulteriori informazioni**, poi su **Esegui comunque**.

## Novità della versione 0.2.0

- **L'estensione per il browser sta arrivando sul [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (in revisione da parte di Google), con un nuovo aspetto e l'icona di OpenPassword ovunque.
- **Generatore di password nell'estensione**: password casuale o PIN, lunghezza, numeri e simboli, una barra di robustezza e **Fill** (Compila) per inserirla direttamente nella pagina.
- **Compila anche i campi e-mail e nome utente isolati**: il primo passaggio di un accesso, le pagine di reimpostazione della password e i campi riconoscibili solo dalla loro etichetta.
- **Salva i nuovi account sui siti moderni** che gestiscono registrazione o accesso con JavaScript; se una password cambia, propone **Update** (Aggiorna) o **Save as new** (Salva come nuovo).
- **"Accedi con Google, Facebook, Apple, Microsoft, GitHub…"**: OpenPassword ricorda i siti in cui lo usi e preme quel pulsante per te.
- Una sezione **Informazioni** nelle impostazioni, con CloudBird Technologies come editore.

La 0.1.0 è stata la prima versione pubblica: una cassaforte cifrata sul tuo PC, Windows Hello, condivisione e gruppi, Watchtower, Modalità Viaggio, strumenti per sviluppatori e importazione da 1Password, Bitwarden, browser, KeePass e LastPass.

L'elenco completo è in [CHANGELOG.md](../../CHANGELOG.md).

## Screenshot

| | |
|---|---|
| ![Finestra principale](../screenshots/main.png) **Tutti i tuoi elementi** con ricerca, preferiti e tag | ![Modalità scura](../screenshots/dark.png) **Modalità scura**, codici monouso e passkey |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: punteggio di sicurezza e rilevamento delle violazioni | ![Condivisione](../screenshots/sharing.png) **Condivisione**: contatti e gruppi di famiglia o di lavoro |
| ![Nuovo elemento](../screenshots/new-item.png) **Nuovo elemento** con il generatore di password | ![Impostazioni](../screenshots/settings.png) **Impostazioni**: sicurezza, sincronizzazione, browser, sviluppatore |
| ![Sblocco](../screenshots/unlock.png) **Sblocco** con la password principale o Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hash e cifratura per sviluppatori |

## Estensione per il browser

L'estensione di OpenPassword compila accessi, passkey e codici monouso in **Chrome, Edge, Brave** e negli altri browser Chromium, e salva quelli nuovi. Funziona insieme all'app desktop: la tua cassaforte non lascia mai il tuo PC.

| | |
|---|---|
| ![Accesso con un clic](../chrome-web-store/images/en/1-autofill.png) **Un clic per accedere**: il pulsante di OpenPassword compare all'interno dei campi di accesso | ![Generatore di password](../chrome-web-store/images/en/2-generator.png) **Password robuste** con il generatore nella barra degli strumenti |
| ![Passkey](../chrome-web-store/images/en/3-passkeys.png) **Passkey**: creale e accedi senza password | ![Popup della barra degli strumenti](../chrome-web-store/images/en/4-popup.png) **Gli accessi di questo sito** nella barra degli strumenti: compila o copia |
| ![Richiesta di salvataggio](../chrome-web-store/images/en/5-private.png) **Salva i nuovi accessi** quando sei d'accordo e aggiorna le password cambiate | |

<a id="install-and-connect-it"></a>

### Installarla e collegarla

1. Installa l'[app OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) e crea la tua cassaforte.
2. Nell'app, apri **Settings › Browser extension** (Impostazioni › Estensione per il browser) e attiva **Chrome and Edge integration** (integrazione con Chrome ed Edge).
3. Aggiungi l'estensione dal **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Anche Edge e Brave possono installarla da lì.
   Finché Google non ha terminato la revisione, usa la copia inclusa nell'app: premi **Open folder** (Apri cartella) nella stessa pagina delle impostazioni, vai su `chrome://extensions`, attiva la **Modalità sviluppatore**, scegli **Carica estensione non pacchettizzata** e seleziona la cartella.
4. Fai clic sull'icona di OpenPassword nella barra degli strumenti (fissala con l'icona del puzzle) e premi **Connect** (Connetti). L'app mostra un codice: se è uguale in entrambi, premi **Allow** (Consenti) nell'app.

Fatto. L'icona mostra quanti accessi hai per il sito in cui ti trovi, oppure un lucchetto 🔒 mentre l'app è bloccata.

### Come si usa

- **Compilare un accesso:** fai clic su un campo nome utente, e-mail o password e premi il pulsante di OpenPassword al suo interno, oppure premi <kbd>Alt</kbd>+<kbd>↓</kbd>, poi scegli l'account. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> compila subito la corrispondenza migliore.
- **Codici a due fattori:** in un campo per codice monouso il menu compila il codice attuale; quando compili un accesso, viene compilato anche il codice se la pagina lo chiede.
- **Nuovi account:** in un modulo di registrazione il menu suggerisce una password robusta. Quando invii un modulo con una password nuova o cambiata, OpenPassword chiede **Save** (Salva), **Update** (Aggiorna) o **Save as new** (Salva come nuovo).
- **"Accedi con Google/Facebook/…":** dopo che lo hai usato su un sito, OpenPassword propone di ricordarlo. La volta successiva il menu mostra *Sign in with Google* (Accedi con Google) e preme il pulsante del sito per te.
- **Passkey:** quando un sito chiede di creare o usare una passkey, OpenPassword propone di salvarla nella tua cassaforte o di farti accedere con essa. *Use another method* (Usa un altro metodo) passa la mano al browser.
- **Popup della barra degli strumenti:** gli accessi di questo sito (compila, copia nome utente, password o codice 2FA) e il generatore di password. I segreti copiati vengono cancellati automaticamente dagli appunti.

### Come funziona

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- L'estensione **non ha password proprie** e non comunica con **nessun server**. Chiede all'app sul tuo PC, tramite il native messaging di Chrome, attraverso un canale cifrato end-to-end e associato con il codice che hai confermato.
- Gli accessi vengono proposti solo sul sito a cui appartengono (stesso dominio registrabile, accessi `https` mai su `http`). L'indirizzo del sito viene dal browser, mai dalla pagina, e l'app lo verifica di nuovo.
- Al caricamento di una pagina non viene compilato nulla: solo dopo il tuo clic, la scorciatoia o il popup. I suoi pulsanti si trovano in uno shadow root chiuso che le pagine non possono leggere né cliccare.
- Puoi revocare un browser in qualsiasi momento in **Settings › Browser extension** (Impostazioni › Estensione per il browser).

I dettagli sono in [docs/SECURITY.md](../SECURITY.md) e [PRIVACY.md](../../PRIVACY.md).

## Cosa fa

- **Cassaforte.** Elementi di ogni tipo, campi personalizzati, tag, preferiti, archivio, cronologia delle password, allegati fino a 25 MB, più casseforti e un backup giornaliero cifrato che può anche essere replicato su un secondo disco.
- **Browser.** Un menu nei campi di accesso, compilazione da tastiera (<kbd>Alt</kbd>+<kbd>↓</kbd>), richieste di salvataggio e aggiornamento, accessi in due passaggi, un generatore per i moduli di registrazione, codici monouso, passkey e un badge con gli accessi del sito corrente. Comunica soltanto con l'app sul tuo PC.
- **Sblocco.** Password principale più Secret Key, Windows Hello, blocco automatico per inattività, con <kbd>Win</kbd>+<kbd>L</kbd>, in sospensione e (facoltativamente) quando la finestra viene ridotta a icona. I segreti copiati restano fuori dalla cronologia degli appunti e vengono cancellati automaticamente.
- **Condivisione.** Schede contatto con un codice di sicurezza da confrontare di persona, pacchetti `.opshare` che possono scadere e gruppi con membri "può modificare" e "sola lettura". Rimuovere qualcuno cambia la chiave del gruppo.
- **Sincronizzazione.** Tra i tuoi dispositivi sulla stessa rete, cifrata end-to-end e senza alcun server; ripristino da qualsiasi dispositivo sincronizzato.
- **Watchtower.** Un punteggio di sicurezza, controlli delle violazioni che non inviano mai le tue password, siti web compromessi, copertura 2FA e passkey e un controllo giornaliero facoltativo.
- **Modalità Viaggio.** Segna le casseforti sicure da portare in viaggio; le altre lasciano il PC fino al tuo ritorno.
- **Sviluppatori.** Agente SSH (le chiavi non lasciano mai la cassaforte, ogni terminale viene approvato nell'app), `opw read`, `opw run`, `opw inject`, riferimenti `op://` di 1Password e PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Gli strumenti per sviluppatori in 30 secondi</b></summary>

Attivali in **Settings › Developer** (Impostazioni › Sviluppatore). La prima volta che un terminale chiede un segreto, OpenPassword ti chiede di autorizzarlo.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Sicurezza

- **Argon2id** (256 MiB) trasforma la password principale e la **Secret Key** (chiave segreta) nella chiave che apre il tuo account; la Secret Key viene creata sul tuo PC e conservata in Gestione credenziali di Windows e nel tuo Emergency Kit (kit di emergenza) stampabile.
- Ogni record è cifrato con **XChaCha20-Poly1305** e legato alla sua posizione, così i record non possono essere scambiati o riportati a una versione precedente senza che ce ne si accorga; un manifesto di integrità rileva i file modificati al di fuori dell'app.
- La finestra funziona con una Content-Security-Policy rigorosa, senza accesso alla rete né ai file; le chiavi vengono cancellate dalla memoria quando la cassaforte si blocca.
- Condivisione, gruppi e sincronizzazione sono **cifrati end-to-end** e firmati. Chi conserva i file (una cartella cloud, la tua rete) vede solo testo cifrato.

L'intero progetto, compreso ciò da cui OpenPassword non può proteggerti, è descritto in [docs/SECURITY.md](../SECURITY.md).

## Installazione

**Programma di installazione:** scarica [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) ed eseguilo. Si installa solo per il tuo utente, quindi non chiede diritti di amministratore, e aggiunge OpenPassword al menu Start. Puoi disinstallarlo da **Impostazioni → App** come qualsiasi altra app. Per le distribuzioni aziendali è disponibile anche un [pacchetto MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Al primo avvio, OpenPassword crea la tua cassaforte e la tua **Secret Key**. Stampa o salva l'Emergency Kit: senza la password principale e la Secret Key nessuno, nemmeno tu, può aprire la cassaforte.

**Estensione per il browser:** vedi [Installarla e collegarla](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), oppure la copia inclusa nell'app.

Richiede Windows 10 o 11 (64 bit) con il runtime WebView2, già incluso in entrambi. La cassaforte si trova in `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Compilare dai sorgenti

Servono [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 o successivo e gli strumenti di compilazione C++ di Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

I test del browser pilotano un vero Chrome su una copia di prova dell'app: vedi [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Struttura del progetto</b></summary>

| Cartella | Contenuto |
|---|---|
| `crates/op-core` | Cifratura, file della cassaforte, record di sincronizzazione, condivisione, gruppi, Modalità Viaggio, passkey, SSH, importazioni, TOTP e generatore, con i test |
| `crates/op-1password` | Importazione diretta da un account 1Password |
| `apps/desktop/src-tauri` | La parte Rust dell'app: comandi, Windows Hello, portachiavi, appunti, blocco automatico, sincronizzazione LAN, ponte con il browser, agente SSH, server CLI |
| `apps/desktop/src` | L'interfaccia (React + TypeScript) |
| `apps/extension` | L'estensione per Chrome/Edge (Manifest V3, JavaScript puro, nessuna fase di build) |
| `apps/cli` | Lo strumento da riga di comando `opw` |
| `tools` | Test end-to-end del browser e degli strumenti per sviluppatori e un esportatore per il vecchio server di OpenPassword |

</details>

## Roadmap

- [ ] Sincronizzazione tramite una cartella cloud tra i tuoi dispositivi
- [ ] Server di sincronizzazione self-hosted a conoscenza zero
- [ ] App per Android e iOS
- [x] Estensione sul Chrome Web Store (in revisione)
- [ ] Edge Add-ons e Firefox
- [ ] Build per macOS e Linux
- [ ] Accesso di emergenza
- [ ] Versioni firmate digitalmente e aggiornamenti automatici

## Contribuire

Segnalazioni di bug, idee e pull request sono benvenute: vedi [CONTRIBUTING.md](../../CONTRIBUTING.md). Segnala i problemi di sicurezza in privato, come descritto in [SECURITY.md](../../SECURITY.md).

## Privacy

OpenPassword non ha telemetria né account. Si collega a Internet solo per ciò che puoi vedere e disattivare: le icone dei siti web, il controllo delle password violate (solo i primi 5 caratteri di un hash lasciano il tuo PC), l'elenco pubblico dei siti web violati e, se lo attivi, il controllo degli indirizzi e-mail esposti. Consulta l'[informativa sulla privacy](../../PRIVACY.md).

## Licenza

[MIT](../../LICENSE) © DemiLexor · sviluppato da CloudBird Technologies. Il nome, il logo e l'icona di OpenPassword si trovano in [`docs/brand/`](../brand).
