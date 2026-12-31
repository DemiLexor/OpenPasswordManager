<p align="center">
  <a href="../../README.md">English</a> ·
  <b>Español</b> ·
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
  <a href="README.he.md">עברית</a>
</p>

<img alt="OpenPassword: un gestor de contraseñas local y de código abierto" src="../brand/banner.png" width="100%">

<p align="center">
  <b>Tus contraseñas, en tu computadora. Cifradas, de código abierto, sin cuenta y sin suscripción.</b><br>
  Contraseñas, códigos de un solo uso, llaves de acceso, tarjetas, notas y claves SSH en una sola bóveda que nunca sale de tu PC a menos que tú lo decidas.<br>
  Escrito en Rust. Rellena formularios en tu navegador, se desbloquea con Windows Hello y comparte de forma segura con tu familia o tu equipo.
</p>

<p align="center"><sub>Desarrollado por <b>CloudBird Technologies</b> · mantenido por <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2 secretos</h3>contraseña maestra + Secret Key (clave secreta) de 128 bits<br><sub>un archivo de bóveda robado no sirve de nada sin ambos</sub></td>
    <td align="center" width="25%"><h3>100%</h3>cifrado en disco<br><sub>también títulos, URL, etiquetas y nombres de bóvedas</sub></td>
    <td align="center" width="25%"><h3>0</h3>servidores o cuentas necesarios<br><sub>la sincronización está cifrada de extremo a extremo</sub></td>
    <td align="center" width="25%"><h3>79</h3>pruebas de extremo a extremo<br><sub>en Chrome real y en terminales reales</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/DemiLexor/OpenPasswordManager?label=download&labelColor=232326&color=0a6cff"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases"><img alt="Descargas" src="https://img.shields.io/github/downloads/DemiLexor/OpenPasswordManager/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 y 11, x64" src="https://img.shields.io/badge/Windows_10_|_11-x64-3d3d44?labelColor=232326">
  <img alt="Escrito en Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe"><img alt="Descargar para Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-0A6CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi"><img alt="Paquete MSI" src="https://img.shields.io/badge/MSI_package-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compilar desde el código fuente" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un instalador para Windows 10 y 11 que no necesita permisos de administrador. El MSI es para los departamentos de TI que distribuyen software.</sub>
</p>

> [!NOTE]
> **La app está disponible en inglés y en español** (Ajustes › General › Idioma); esta página está disponible en 24 idiomas.
> Es posible que Windows SmartScreen muestre "Windows protegió tu PC" la primera vez, porque la app todavía no tiene firma de código: haz clic en
> **Más información** y luego en **Ejecutar de todas formas**.

## Novedades de la versión 0.1.0

La primera versión pública:

- **Una bóveda cifrada en tu PC**: inicios de sesión, códigos de un solo uso (TOTP), llaves de acceso, tarjetas de crédito, cuentas bancarias, identidades, notas seguras, Wi-Fi, servidores, claves SSH y archivos adjuntos, en tantas bóvedas como quieras.
- **Extensión del navegador** para Chrome y Edge: rellena inicios de sesión y códigos de un solo uso desde un menú dentro del campo, ofrece guardar o actualizar contraseñas, genera contraseñas seguras y **crea y usa llaves de acceso**.
- **Windows Hello**: desbloquea con tu rostro, tu huella digital o tu PIN, con una clave que vive en el chip TPM de la PC.
- **Compartir**: envía elementos a cualquier persona con un código, o sellados para un contacto, y crea **grupos** (familia, trabajo, amigos) que se mantienen sincronizados a través de una carpeta que ya compartes (OneDrive, Google Drive, Dropbox…).
- **Watchtower**: contraseñas débiles, repetidas y antiguas, contraseñas filtradas (verificadas con k-anonimato), sitios web comprometidos y direcciones de correo expuestas.
- **Modo viaje**: las bóvedas que no necesitas durante un viaje se eliminan de la computadora y vuelven con un código de un solo uso.
- **Herramientas para desarrolladores**: un agente SSH para Git y OpenSSH, y la herramienta de línea de comandos `opw` para usar secretos en scripts sin escribirlos.
- **Importación** desde 1Password (también directamente desde tu cuenta), Bitwarden, Chrome, Edge, Brave, Firefox, Safari, KeePass y LastPass.

La lista completa está en [CHANGELOG.md](../../CHANGELOG.md).

## Capturas de pantalla

| | |
|---|---|
| ![Ventana principal](../screenshots/main.png) **Todos tus elementos** con búsqueda, favoritos y etiquetas | ![Modo oscuro](../screenshots/dark.png) **Modo oscuro**, códigos de un solo uso y llaves de acceso |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: puntuación de seguridad y detección de filtraciones | ![Compartir](../screenshots/sharing.png) **Compartir**: contactos y grupos familiares o de trabajo |
| ![Nuevo elemento](../screenshots/new-item.png) **Nuevo elemento** con el generador de contraseñas | ![Ajustes](../screenshots/settings.png) **Ajustes**: seguridad, sincronización, navegador, desarrolladores |
| ![Desbloqueo](../screenshots/unlock.png) **Desbloquea** con tu contraseña maestra o con Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hashes y cifrado para desarrolladores |

## Qué hace

- **Bóveda.** Elementos de todo tipo, campos personalizados, etiquetas, favoritos, archivo, historial de contraseñas, adjuntos de hasta 25 MB, varias bóvedas y una copia de seguridad diaria cifrada que también puede replicarse en una segunda unidad.
- **Navegador.** Un menú dentro de los campos de inicio de sesión, relleno con el teclado (<kbd>Alt</kbd>+<kbd>↓</kbd>), avisos para guardar y actualizar, inicios de sesión en dos pasos, un generador para formularios de registro, códigos de un solo uso, llaves de acceso y una insignia con los inicios de sesión del sitio actual. Solo se comunica con la app de tu propia PC.
- **Desbloqueo.** Contraseña maestra más Secret Key, Windows Hello, bloqueo automático por inactividad, con <kbd>Win</kbd>+<kbd>L</kbd>, al suspender y (opcionalmente) al minimizar. Los secretos copiados se mantienen fuera del historial del portapapeles y se borran automáticamente.
- **Compartir.** Tarjetas de contacto con un código de seguridad para comparar en persona, paquetes `.opshare` que pueden caducar y grupos con miembros que "pueden editar" o de "solo lectura". Al quitar a alguien, cambia la clave del grupo.
- **Sincronización.** Entre tus dispositivos en la misma red, cifrada de extremo a extremo y sin ningún servidor; recuperación desde cualquier dispositivo sincronizado.
- **Watchtower.** Una puntuación de seguridad, verificaciones de filtraciones que nunca envían tus contraseñas, sitios web comprometidos, cobertura de 2FA y de llaves de acceso, y una verificación diaria opcional.
- **Modo viaje.** Marca las bóvedas con las que es seguro viajar; el resto sale de la PC hasta que regreses.
- **Desarrolladores.** Agente SSH (las claves nunca salen de la bóveda y cada terminal se aprueba en la app), `opw read`, `opw run`, `opw inject`, referencias `op://` de 1Password y PassEncrypt (bcrypt, Argon2id, SHA, HMAC, AES).

<details>
<summary><b>Herramientas para desarrolladores en 30 segundos</b></summary>

Actívalas en **Ajustes › Desarrolladores**. La primera vez que una terminal pide un secreto, OpenPassword te pide que lo permitas.

```powershell
opw read "opw://Personal/GitHub/password"
opw run --env-file .env -- npm start       # .env: DB_PASSWORD=opw://Work/Database/password
opw inject -i config.tpl -o config.yml     # {{ opw://Work/API/token }}
opw item list --vault Personal
ssh -T git@github.com                       # signed by the key stored in your vault
```

</details>

## Seguridad

- **Argon2id** (256 MiB) convierte tu contraseña maestra y la **Secret Key** en la clave que abre tu cuenta; la Secret Key se crea en tu PC y se guarda en el Administrador de credenciales de Windows y en tu Emergency Kit (kit de emergencia) imprimible.
- Cada registro se cifra con **XChaCha20-Poly1305** y queda vinculado a su lugar, de modo que no se pueden intercambiar ni revertir registros sin que se note; un manifiesto de integridad detecta los archivos editados fuera de la app.
- La ventana se ejecuta con una Content-Security-Policy estricta, sin acceso a la red ni a los archivos; las claves se borran de la memoria cuando la bóveda se bloquea.
- Compartir, los grupos y la sincronización están **cifrados de extremo a extremo** y firmados. Quien almacene los archivos (una carpeta en la nube, tu red) solo ve texto cifrado.

Todo el diseño, incluido aquello de lo que OpenPassword no puede protegerte, está en [docs/SECURITY.md](../SECURITY.md).

## Instalación

**Instalador:** descarga [OpenPassword-Setup-x64.exe](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) y ejecútalo. Se instala solo para tu usuario, así que no pide permisos de administrador, y agrega OpenPassword al menú Inicio. Desinstálalo desde **Configuración → Aplicaciones** como cualquier otra app. Para implementaciones en empresas también hay un [paquete MSI](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-x64.msi).

La primera vez que lo abres, OpenPassword crea tu bóveda y tu **Secret Key**. Imprime o guarda el Emergency Kit: sin la contraseña maestra y la Secret Key nadie, ni siquiera tú, puede abrir la bóveda.

**Extensión del navegador:** en **Ajustes › Extensión del navegador** activa *Integración con Chrome y Edge* y pulsa *Abrir carpeta*. Ve a `chrome://extensions` (o `edge://extensions`), activa el **Modo de desarrollador**, elige **Cargar descomprimida** y selecciona esa carpeta. Luego haz clic en el ícono de OpenPassword en la barra de herramientas, pulsa **Conectar** y comprueba que el código coincida con el de la app.

Necesita Windows 10 u 11 (64 bits) con el entorno de ejecución WebView2, que ambos ya incluyen. La bóveda se guarda en `%LOCALAPPDATA%\com.cloudbird.openpassword`.

<a id="build-from-source"></a>

### Compilar desde el código fuente

Necesitas [Rust](https://rustup.rs) (estable), [Node.js](https://nodejs.org) 20 o posterior y las herramientas de compilación de C++ de Visual Studio.

```
git clone https://github.com/DemiLexor/OpenPasswordManager
cd OpenPasswordManager
cargo test --workspace                 # core, app and CLI tests
cd apps/desktop
npm install
npx tauri dev                          # run the app with hot reload
npm run release                        # → target\release\bundle\ (NSIS installer and MSI, with opw.exe)
```

Las pruebas del navegador controlan un Chrome real contra una copia de prueba de la app: consulta [tools/extension-e2e](../../tools/extension-e2e/README.md).

<details>
<summary><b>Estructura del proyecto</b></summary>

| Carpeta | Qué contiene |
|---|---|
| `crates/op-core` | Cifrado, el archivo de la bóveda, registros de sincronización, compartir, grupos, Modo viaje, llaves de acceso, SSH, importaciones, TOTP y el generador, con pruebas |
| `crates/op-1password` | Importación directa desde una cuenta de 1Password |
| `apps/desktop/src-tauri` | La parte en Rust de la app: comandos, Windows Hello, llavero, portapapeles, bloqueo automático, sincronización en LAN, puente con el navegador, agente SSH, servidor de la CLI |
| `apps/desktop/src` | La interfaz (React + TypeScript) |
| `apps/extension` | La extensión para Chrome/Edge (Manifest V3, JavaScript puro, sin paso de compilación) |
| `apps/cli` | La herramienta de línea de comandos `opw` |
| `tools` | Pruebas de extremo a extremo del navegador y de las herramientas para desarrolladores, y un exportador para el antiguo servidor de OpenPassword |

</details>

## Hoja de ruta

- [ ] Sincronización a través de una carpeta en la nube entre tus propios dispositivos
- [ ] Servidor de sincronización autoalojado de conocimiento cero
- [ ] Apps para Android e iOS
- [ ] Extensión en Chrome Web Store y en Complementos de Edge; Firefox
- [ ] Versiones para macOS y Linux
- [ ] Acceso de emergencia
- [ ] Versiones con firma de código y actualizaciones automáticas

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos: consulta [CONTRIBUTING.md](../../CONTRIBUTING.md). Reporta los problemas de seguridad de forma privada, como se describe en [SECURITY.md](../../SECURITY.md).

## Privacidad

OpenPassword no tiene telemetría ni cuenta. Solo se conecta a internet para lo que puedes ver y desactivar: los íconos de los sitios web, la verificación de contraseñas filtradas (solo los primeros 5 caracteres de un hash salen de tu PC), la lista pública de sitios web filtrados y, si la activas, la verificación de correos expuestos. Consulta la [política de privacidad](../../PRIVACY.md).

## Licencia

[MIT](../../LICENSE) © DemiLexor · desarrollado por CloudBird Technologies. El nombre, el logotipo y el ícono de OpenPassword están en [`docs/brand/`](../brand).
