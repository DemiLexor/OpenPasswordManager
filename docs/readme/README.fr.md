<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Français</b> ·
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

<img alt="OpenPassword : un gestionnaire de mots de passe local et open source" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Vos mots de passe, sur votre ordinateur. Chiffrés, open source, sans compte et sans abonnement.</b><br>
  Mots de passe, codes à usage unique, clés d'accès, cartes, notes et clés SSH réunis dans un coffre qui ne quitte jamais votre PC, sauf si vous le décidez.<br>
  Écrit en Rust. Remplit vos formulaires dans le navigateur, se déverrouille avec Windows Hello et se partage en toute sécurité avec votre famille ou votre équipe.
</p>

<p align="center"><sub>Développé par <b>CloudBird Technologies</b> · maintenu par <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 secrets</h3>mot de passe principal + Secret Key de 128 bits<br><sub>un fichier de coffre volé ne sert à rien sans les deux</sub></td>
    <td align="center" width="25%"><h3>100 %</h3>chiffré sur le disque<br><sub>titres, URL, étiquettes et noms de coffres compris</sub></td>
    <td align="center" width="25%"><h3>0</h3>serveur ou compte nécessaire<br><sub>la synchronisation est chiffrée de bout en bout</sub></td>
    <td align="center" width="25%"><h3>90</h3>tests de bout en bout<br><sub>dans un vrai Chrome et de vrais terminaux</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Dernière version" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Téléchargements" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 et 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Écrit en Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licence MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Télécharger pour Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Paquet MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Extension Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compiler depuis les sources" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un programme d'installation pour Windows 10 et 11, sans droits d'administrateur. Le MSI est destiné aux services informatiques qui déploient des logiciels.<br>L'extension Chrome fonctionne avec Chrome, Edge, Brave et les autres navigateurs Chromium ; sa fiche est en cours d'examen par Google.</sub>
</p>

> [!NOTE]
> **L'application est disponible en anglais et en espagnol** (Settings › General › Language) ; cette page est disponible en 24 langues.
> Windows SmartScreen peut afficher « Windows a protégé votre ordinateur » la première fois, car l'application n'est pas encore signée : cliquez sur
> **Informations complémentaires**, puis sur **Exécuter quand même**.

## Nouveautés de la version 0.2.0

- **L'extension de navigateur arrive sur le [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (en cours d'examen par Google), avec un nouveau look et l'icône OpenPassword partout.
- **Générateur de mots de passe dans l'extension** : mot de passe aléatoire ou code PIN, longueur, chiffres et symboles, une barre de robustesse, et **Fill** (Remplir) pour l'insérer directement dans la page.
- **Remplit aussi les champs e-mail et nom d'utilisateur isolés** : la première étape d'une connexion, les pages de réinitialisation de mot de passe et les champs reconnaissables uniquement par leur libellé.
- **Enregistre les nouveaux comptes sur les sites modernes** qui gèrent l'inscription ou la connexion en JavaScript ; un mot de passe modifié propose **Update** (Mettre à jour) ou **Save as new** (Enregistrer comme nouveau).
- **« Se connecter avec Google, Facebook, Apple, Microsoft, GitHub… »** : OpenPassword retient les sites où vous l'utilisez et appuie sur ce bouton pour vous.
- Une section **À propos** dans les paramètres, et CloudBird Technologies comme éditeur.

La version 0.1.0 était la première version publique : un coffre chiffré sur votre PC, Windows Hello, le partage et les groupes, Watchtower, le Mode Voyage, des outils pour développeurs et l'importation depuis 1Password, Bitwarden, les navigateurs, KeePass et LastPass.

La liste complète se trouve dans [CHANGELOG.md](../../CHANGELOG.md).

## Captures d'écran

| | |
|---|---|
| ![Fenêtre principale](../screenshots/main.png) **Tous vos éléments** avec recherche, favoris et étiquettes | ![Mode sombre](../screenshots/dark.png) **Mode sombre**, codes à usage unique et clés d'accès |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower** : score de sécurité et détection des fuites | ![Partage](../screenshots/sharing.png) **Partage** : contacts et groupes familiaux ou professionnels |
| ![Nouvel élément](../screenshots/new-item.png) **Nouvel élément** avec le générateur de mots de passe | ![Paramètres](../screenshots/settings.png) **Paramètres** : sécurité, synchronisation, navigateur, développeur |
| ![Déverrouillage](../screenshots/unlock.png) **Déverrouillage** avec votre mot de passe principal ou Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt** : hachages et chiffrement pour les développeurs |

## Extension de navigateur

L'extension OpenPassword remplit vos identifiants, clés d'accès et codes à usage unique dans **Chrome, Edge, Brave** et les autres navigateurs Chromium, et enregistre les nouveaux. Elle fonctionne avec l'application de bureau : votre coffre ne quitte jamais votre PC.

| | |
|---|---|
| ![Connexion en un clic](../chrome-web-store/images/en/1-autofill.png) **Un clic pour se connecter** : le bouton OpenPassword apparaît dans les champs de connexion | ![Générateur de mots de passe](../chrome-web-store/images/en/2-generator.png) **Des mots de passe robustes** avec le générateur de la barre d'outils |
| ![Clés d'accès](../chrome-web-store/images/en/3-passkeys.png) **Clés d'accès** : créez-les et connectez-vous sans mot de passe | ![Fenêtre de la barre d'outils](../chrome-web-store/images/en/4-popup.png) **Les identifiants de ce site** dans la barre d'outils : remplir ou copier |
| ![Invite d'enregistrement](../chrome-web-store/images/en/5-private.png) **Enregistre les nouveaux identifiants** avec votre accord, et met à jour les mots de passe modifiés | |

<a id="install-and-connect-it"></a>

### Installer et connecter l'extension

1. Installez l'[application OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) et créez votre coffre.
2. Dans l'application, ouvrez **Settings › Browser extension** (Paramètres › Extension de navigateur) et activez **Chrome and Edge integration** (intégration Chrome et Edge).
3. Ajoutez l'extension depuis le **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge et Brave peuvent aussi l'installer depuis là.
   En attendant que Google termine son examen, utilisez la copie fournie avec l'application : appuyez sur **Open folder** (Ouvrir le dossier) dans cette même page de paramètres, allez sur `chrome://extensions`, activez le **Mode développeur**, choisissez **Charger l'extension non empaquetée** et sélectionnez le dossier.
4. Cliquez sur l'icône OpenPassword dans la barre d'outils (épinglez-la avec l'icône en forme de puzzle) et appuyez sur **Connect** (Connecter). L'application affiche un code : s'il est identique des deux côtés, appuyez sur **Allow** (Autoriser) dans l'application.

C'est tout. L'icône indique combien d'identifiants vous avez pour le site sur lequel vous êtes, ou un cadenas 🔒 tant que l'application est verrouillée.

### Utilisation

- **Remplir un identifiant :** cliquez dans un champ nom d'utilisateur, e-mail ou mot de passe et appuyez sur le bouton OpenPassword qui s'y trouve, ou sur <kbd>Alt</kbd>+<kbd>↓</kbd>, puis choisissez le compte. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> remplit immédiatement la meilleure correspondance.
- **Codes de double authentification :** dans un champ de code à usage unique, le menu remplit le code actuel ; lorsque vous remplissez un identifiant, le code est aussi rempli si la page le demande.
- **Nouveaux comptes :** dans un formulaire d'inscription, le menu suggère un mot de passe robuste. Lorsque vous envoyez un formulaire avec un mot de passe nouveau ou modifié, OpenPassword propose **Save** (Enregistrer), **Update** (Mettre à jour) ou **Save as new** (Enregistrer comme nouveau).
- **« Se connecter avec Google/Facebook/… » :** après l'avoir utilisé sur un site, OpenPassword propose de s'en souvenir. La fois suivante, le menu affiche *Sign in with Google* (Se connecter avec Google) et appuie sur le bouton du site pour vous.
- **Clés d'accès :** lorsqu'un site demande de créer ou d'utiliser une clé d'accès, OpenPassword propose de l'enregistrer dans votre coffre ou de vous connecter avec. *Use another method* (Utiliser une autre méthode) laisse la main au navigateur.
- **Fenêtre de la barre d'outils :** les identifiants de ce site (remplir, copier le nom d'utilisateur, le mot de passe ou le code 2FA) et le générateur de mots de passe. Les secrets copiés sont effacés automatiquement du presse-papiers.

### Fonctionnement

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- L'extension n'a **aucun mot de passe à elle** et ne communique avec **aucun serveur**. Elle interroge l'application sur votre PC via le native messaging de Chrome, par un canal chiffré de bout en bout et appairé avec le code que vous avez confirmé.
- Les identifiants ne sont proposés que sur le site auquel ils appartiennent (même domaine enregistrable, identifiants `https` jamais sur `http`). L'adresse du site provient du navigateur, jamais de la page, et l'application la vérifie à nouveau.
- Rien n'est rempli au chargement d'une page : seulement après votre clic, le raccourci ou la fenêtre de la barre d'outils. Ses boutons se trouvent dans un shadow root fermé que les pages ne peuvent ni lire ni cliquer.
- Révoquez un navigateur à tout moment dans **Settings › Browser extension** (Paramètres › Extension de navigateur).

Les détails se trouvent dans [docs/SECURITY.md](../SECURITY.md) et [PRIVACY.md](../../PRIVACY.md).

## Ce qu'il fait

- **Coffre.** Des éléments de tous types, champs personnalisés, étiquettes, favoris, archives, historique des mots de passe, pièces jointes jusqu'à 25 Mo, plusieurs coffres et une sauvegarde quotidienne chiffrée qui peut aussi être dupliquée sur un second disque.
- **Navigateur.** Un menu dans les champs de connexion, le remplissage au clavier (<kbd>Alt</kbd>+<kbd>↓</kbd>), des invites d'enregistrement et de mise à jour, les connexions en deux étapes, un générateur pour les formulaires d'inscription, les codes à usage unique, les clés d'accès et un badge indiquant les identifiants du site actuel. L'extension ne communique qu'avec l'application installée sur votre propre PC.
- **Déverrouillage.** Mot de passe principal plus Secret Key, Windows Hello, verrouillage automatique en cas d'inactivité, avec <kbd>Win</kbd>+<kbd>L</kbd>, à la mise en veille et (en option) à la réduction de la fenêtre. Les secrets copiés sont exclus de l'historique du presse-papiers et effacés automatiquement.
- **Partage.** Des fiches de contact avec un code de sécurité à comparer en personne, des paquets `.opshare` qui peuvent expirer, et des groupes avec des membres « peut modifier » et « lecture seule ». Retirer quelqu'un change la clé du groupe.
- **Synchronisation.** Entre vos appareils sur le même réseau, chiffrée de bout en bout et sans aucun serveur ; récupération possible depuis n'importe quel appareil synchronisé.
- **Watchtower.** Un score de sécurité, des vérifications de fuites qui n'envoient jamais vos mots de passe, les sites web compromis, la couverture 2FA et clés d'accès, et une vérification quotidienne facultative.
- **Mode Voyage.** Marquez les coffres qui peuvent voyager sans risque ; les autres quittent le PC jusqu'à votre retour.
- **Développeurs.** Agent SSH (les clés ne quittent jamais le coffre, chaque terminal est approuvé dans l'application), `opw read`, `opw run`, `opw inject`, les références `op://` de 1Password et PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Les outils pour développeurs en 30 secondes</b></summary>

Activez-les dans **Settings › Developer** (Paramètres › Développeur). La première fois qu'un terminal demande un secret, OpenPassword vous demande de l'autoriser.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Sécurité

- **Argon2id** (256 Mio) transforme votre mot de passe principal et la **Secret Key** (clé secrète) en la clé qui ouvre votre compte ; la Secret Key est créée sur votre PC et conservée dans le Gestionnaire d'identification de Windows ainsi que dans votre Emergency Kit (kit d'urgence) imprimable.
- Chaque enregistrement est chiffré avec **XChaCha20-Poly1305** et lié à son emplacement, de sorte qu'aucun enregistrement ne peut être échangé ou restauré à une version antérieure sans que cela se remarque ; un manifeste d'intégrité détecte les fichiers modifiés en dehors de l'application.
- La fenêtre fonctionne sous une Content-Security-Policy stricte, sans accès au réseau ni aux fichiers ; les clés sont effacées de la mémoire lorsque le coffre se verrouille.
- Le partage, les groupes et la synchronisation sont **chiffrés de bout en bout** et signés. Quiconque stocke les fichiers (un dossier cloud, votre réseau) ne voit que du texte chiffré.

L'ensemble de la conception, y compris ce contre quoi OpenPassword ne peut pas vous protéger, est décrit dans [docs/SECURITY.md](../SECURITY.md).

## Installation

**Programme d'installation :** téléchargez [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) et exécutez-le. Il s'installe uniquement pour votre utilisateur, ne demande donc pas de droits d'administrateur, et ajoute OpenPassword au menu Démarrer. Désinstallez-le depuis **Paramètres → Applications** comme n'importe quelle autre application. Pour les déploiements en entreprise, il existe aussi un [paquet MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

Au premier lancement, OpenPassword crée votre coffre et votre **Secret Key**. Imprimez ou enregistrez l'Emergency Kit : sans le mot de passe principal et la Secret Key, personne, pas même vous, ne peut ouvrir le coffre.

**Extension de navigateur :** voir [Installer et connecter l'extension](#install-and-connect-it) : [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), ou la copie fournie avec l'application.

Il faut Windows 10 ou 11 (64 bits) avec le runtime WebView2, que les deux incluent déjà. Le coffre se trouve dans `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Compiler depuis les sources

Il vous faut [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 ou plus récent et les outils de compilation C++ de Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Les tests du navigateur pilotent un vrai Chrome face à une copie de test de l'application : voir [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Structure du projet</b></summary>

| Dossier | Contenu |
|---|---|
| `crates/op-core` | Chiffrement, fichier du coffre, enregistrements de synchronisation, partage, groupes, Mode Voyage, clés d'accès, SSH, importations, TOTP et générateur, avec tests |
| `crates/op-1password` | Importation directe depuis un compte 1Password |
| `apps/desktop/src-tauri` | La partie Rust de l'application : commandes, Windows Hello, trousseau, presse-papiers, verrouillage automatique, synchronisation LAN, passerelle navigateur, agent SSH, serveur CLI |
| `apps/desktop/src` | L'interface (React + TypeScript) |
| `apps/extension` | L'extension Chrome/Edge (Manifest V3, JavaScript pur, sans étape de compilation) |
| `apps/cli` | L'outil en ligne de commande `opw` |
| `tools` | Tests de bout en bout du navigateur et des outils pour développeurs, et un exportateur pour l'ancien serveur OpenPassword |

</details>

## Feuille de route

- [ ] Synchronisation via un dossier cloud entre vos propres appareils
- [ ] Serveur de synchronisation auto-hébergé à connaissance nulle
- [ ] Applications Android et iOS
- [x] Extension sur le Chrome Web Store (en cours d'examen)
- [ ] Edge Add-ons et Firefox
- [ ] Versions macOS et Linux
- [ ] Accès d'urgence
- [ ] Versions signées et mises à jour automatiques

## Contribuer

Les rapports de bugs, les idées et les pull requests sont les bienvenus : voir [CONTRIBUTING.md](../../CONTRIBUTING.md). Merci de signaler les problèmes de sécurité en privé, comme décrit dans [SECURITY.md](../../SECURITY.md).

## Confidentialité

OpenPassword n'a ni télémétrie ni compte. Il ne se connecte à Internet que pour ce que vous pouvez voir et désactiver : les icônes des sites web, la vérification des mots de passe divulgués (seuls les 5 premiers caractères d'un hachage quittent votre PC), la liste publique des sites web ayant subi une fuite et, si vous l'activez, la vérification des adresses e-mail exposées. Consultez la [politique de confidentialité](../../PRIVACY.md).

## Licence

[MIT](../../LICENSE) © DemiLexor · développé par CloudBird Technologies. Le nom, le logo et l'icône d'OpenPassword se trouvent dans [`docs/brand/`](../brand).
