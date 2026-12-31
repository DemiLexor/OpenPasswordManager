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
    <td align="center" width="25%"><h3>79</h3>tests de bout en bout<br><sub>dans un vrai Chrome et de vrais terminaux</sub></td>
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
  <a href="#build-from-source"><img alt="Compiler depuis les sources" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un programme d'installation pour Windows 10 et 11, sans droits d'administrateur. Le MSI est destiné aux services informatiques qui déploient des logiciels.</sub>
</p>

> [!NOTE]
> **L'application est disponible en anglais et en espagnol** (Settings › General › Language) ; cette page est disponible en 24 langues.
> Windows SmartScreen peut afficher « Windows a protégé votre ordinateur » la première fois, car l'application n'est pas encore signée : cliquez sur
> **Informations complémentaires**, puis sur **Exécuter quand même**.

## Nouveautés de la version 0.1.0

La première version publique :

- **Un coffre chiffré sur votre PC** : identifiants, codes à usage unique (TOTP), clés d'accès (passkeys), cartes bancaires, comptes bancaires, identités, notes sécurisées, Wi-Fi, serveurs, clés SSH et pièces jointes, dans autant de coffres que vous le souhaitez.
- **Extension de navigateur** pour Chrome et Edge : remplit les identifiants et les codes à usage unique depuis un menu intégré au champ, propose d'enregistrer ou de mettre à jour les mots de passe, en génère de robustes et **crée et utilise des clés d'accès**.
- **Windows Hello** : déverrouillez avec votre visage, votre empreinte digitale ou votre code PIN, grâce à une clé conservée dans la puce TPM du PC.
- **Partage** : envoyez des éléments à n'importe qui avec un code, ou scellés pour un contact, et créez des **groupes** (famille, travail, amis) qui restent synchronisés via un dossier que vous partagez déjà (OneDrive, Google Drive, Dropbox…).
- **Watchtower** : mots de passe faibles, réutilisés ou anciens, mots de passe divulgués (vérifiés par k-anonymat), sites web compromis et adresses e-mail exposées.
- **Mode Voyage** : les coffres dont vous n'avez pas besoin en déplacement sont retirés de l'ordinateur et reviennent grâce à un code à usage unique.
- **Outils pour développeurs** : un agent SSH pour Git et OpenSSH, et l'outil en ligne de commande `opw` pour utiliser des secrets dans des scripts sans les écrire en clair.
- **Importation** depuis 1Password (y compris directement depuis votre compte), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass et LastPass.

La liste complète se trouve dans [CHANGELOG.md](../../CHANGELOG.md).

## Captures d'écran

| | |
|---|---|
| ![Fenêtre principale](../screenshots/main.png) **Tous vos éléments** avec recherche, favoris et étiquettes | ![Mode sombre](../screenshots/dark.png) **Mode sombre**, codes à usage unique et clés d'accès |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower** : score de sécurité et détection des fuites | ![Partage](../screenshots/sharing.png) **Partage** : contacts et groupes familiaux ou professionnels |
| ![Nouvel élément](../screenshots/new-item.png) **Nouvel élément** avec le générateur de mots de passe | ![Paramètres](../screenshots/settings.png) **Paramètres** : sécurité, synchronisation, navigateur, développeur |
| ![Déverrouillage](../screenshots/unlock.png) **Déverrouillage** avec votre mot de passe principal ou Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt** : hachages et chiffrement pour les développeurs |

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

**Extension de navigateur :** dans **Settings › Browser extension**, activez *Chrome and Edge integration* (intégration Chrome et Edge) et appuyez sur *Open folder* (Ouvrir le dossier). Allez sur `chrome://extensions` (ou `edge://extensions`), activez le **Mode développeur**, choisissez **Charger l'extension non empaquetée** et sélectionnez ce dossier. Cliquez ensuite sur l'icône OpenPassword dans la barre d'outils, appuyez sur **Connect** (Connecter) et vérifiez que le code correspond à celui affiché dans l'application.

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
- [ ] Extension sur le Chrome Web Store et Edge Add-ons ; Firefox
- [ ] Versions macOS et Linux
- [ ] Accès d'urgence
- [ ] Versions signées et mises à jour automatiques

## Contribuer

Les rapports de bugs, les idées et les pull requests sont les bienvenus : voir [CONTRIBUTING.md](../../CONTRIBUTING.md). Merci de signaler les problèmes de sécurité en privé, comme décrit dans [SECURITY.md](../../SECURITY.md).

## Confidentialité

OpenPassword n'a ni télémétrie ni compte. Il ne se connecte à Internet que pour ce que vous pouvez voir et désactiver : les icônes des sites web, la vérification des mots de passe divulgués (seuls les 5 premiers caractères d'un hachage quittent votre PC), la liste publique des sites web ayant subi une fuite et, si vous l'activez, la vérification des adresses e-mail exposées. Consultez la [politique de confidentialité](../../PRIVACY.md).

## Licence

[MIT](../../LICENSE) © DemiLexor · développé par CloudBird Technologies. Le nom, le logo et l'icône d'OpenPassword se trouvent dans [`docs/brand/`](../brand).
