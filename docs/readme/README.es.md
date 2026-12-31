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
    <td align="center" width="25%"><h3>90</h3>pruebas de extremo a extremo<br><sub>en Chrome real y en terminales reales</sub></td>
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
  <a href="https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj"><img alt="Extensión para Chrome" src="https://img.shields.io/badge/Chrome_extension-232326?style=for-the-badge&logo=googlechrome&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compilar desde el código fuente" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un instalador para Windows 10 y 11 que no necesita permisos de administrador. El MSI es para los departamentos de TI que distribuyen software.<br>La extensión funciona en Chrome, Edge, Brave y otros navegadores Chromium; su ficha en la tienda está en revisión por parte de Google.</sub>
</p>

> [!NOTE]
> **La app está disponible en inglés y en español** (Ajustes › General › Idioma); esta página está disponible en 24 idiomas.
> Es posible que Windows SmartScreen muestre "Windows protegió tu PC" la primera vez, porque la app todavía no tiene firma de código: haz clic en
> **Más información** y luego en **Ejecutar de todas formas**.

## Novedades de la versión 0.2.0

- **La extensión del navegador va camino a la [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)** (en revisión por Google), con un diseño nuevo y el ícono de OpenPassword en todas partes.
- **Generador de contraseñas en la extensión**: contraseña aleatoria o PIN, longitud, números y símbolos, barra de seguridad y **Rellenar** para ponerla directo en la página.
- **Rellena también campos sueltos de correo o usuario**: el primer paso de un inicio de sesión, páginas para restablecer la contraseña y campos que solo se reconocen por su etiqueta.
- **Guarda cuentas nuevas en sitios modernos** que registran o inician sesión con JavaScript; si cambiaste la contraseña te ofrece **Actualizar** o **Guardar como nueva**.
- **«Iniciar sesión con Google, Facebook, Apple, Microsoft, GitHub…»**: OpenPassword recuerda los sitios donde lo usas y pulsa ese botón por ti.
- Una sección **Acerca de** en Ajustes, y CloudBird Technologies como editor.

La 0.1.0 fue la primera versión pública: bóveda cifrada en tu PC, Windows Hello, compartir y grupos, Watchtower, Modo viaje, herramientas para desarrolladores e importación desde 1Password, Bitwarden, navegadores, KeePass y LastPass.

La lista completa está en [CHANGELOG.md](../../CHANGELOG.md).

## Capturas de pantalla

| | |
|---|---|
| ![Ventana principal](../screenshots/main.png) **Todos tus elementos** con búsqueda, favoritos y etiquetas | ![Modo oscuro](../screenshots/dark.png) **Modo oscuro**, códigos de un solo uso y llaves de acceso |
| ![Watchtower](../screenshots/watchtower.png) **Watchtower**: puntuación de seguridad y detección de filtraciones | ![Compartir](../screenshots/sharing.png) **Compartir**: contactos y grupos familiares o de trabajo |
| ![Nuevo elemento](../screenshots/new-item.png) **Nuevo elemento** con el generador de contraseñas | ![Ajustes](../screenshots/settings.png) **Ajustes**: seguridad, sincronización, navegador, desarrolladores |
| ![Desbloqueo](../screenshots/unlock.png) **Desbloquea** con tu contraseña maestra o con Windows Hello | ![PassEncrypt](../screenshots/passencrypt.png) **PassEncrypt**: hashes y cifrado para desarrolladores |

## Extensión del navegador

La extensión de OpenPassword rellena tus inicios de sesión, llaves de acceso (passkeys) y códigos de un solo uso en **Chrome, Edge, Brave** y otros navegadores Chromium, y guarda los nuevos. Funciona junto con la app de escritorio: tu bóveda nunca sale de tu PC.

| | |
|---|---|
| ![Inicia sesión con un clic](../chrome-web-store/images/es/1-autofill.png) **Un clic para entrar**: el botón de OpenPassword aparece dentro de los campos de inicio de sesión | ![Generador de contraseñas](../chrome-web-store/images/es/2-generator.png) **Contraseñas seguras** con el generador de la barra |
| ![Passkeys](../chrome-web-store/images/es/3-passkeys.png) **Passkeys**: créalas e inicia sesión sin contraseña | ![Ventana de la barra](../chrome-web-store/images/es/4-popup.png) **Las cuentas del sitio** en la barra: rellena o copia |
| ![Aviso para guardar](../chrome-web-store/images/es/5-private.png) **Guarda las cuentas nuevas** si aceptas, y actualiza las contraseñas que cambias | |

<a id="install-and-connect-it"></a>

### Instalarla y conectarla

1. Instala la [app de OpenPassword](https://github.com/DemiLexor/OpenPasswordManager/releases/latest/download/OpenPassword-Setup-x64.exe) y crea tu bóveda.
2. En la app, abre **Ajustes › Extensión del navegador** y activa **Integración con Chrome y Edge**.
3. Agrega la extensión desde la **[Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj)**. Edge y Brave también pueden instalarla desde ahí.
   Mientras Google termina de revisarla, usa la copia que viene con la app: pulsa **Abrir carpeta** en esa misma página de ajustes, ve a `chrome://extensions`, activa el **Modo de desarrollador**, elige **Cargar descomprimida** y selecciona la carpeta.
4. Haz clic en el ícono de OpenPassword en la barra (fíjalo con el ícono de la pieza de rompecabezas) y pulsa **Conectar**. La app muestra un código: si es el mismo en los dos, pulsa **Permitir** en la app.

Listo. El ícono muestra cuántas cuentas tienes para el sitio en el que estás, o un candado 🔒 mientras la app está bloqueada.

### Cómo se usa

- **Rellenar una cuenta:** haz clic en un campo de usuario, correo o contraseña y pulsa el botón de OpenPassword que aparece dentro, o pulsa <kbd>Alt</kbd>+<kbd>↓</kbd>, y elige la cuenta. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> rellena directamente la mejor coincidencia.
- **Códigos de dos factores:** en un campo de código de un solo uso el menú rellena el código del momento; al rellenar una cuenta, también se rellena el código si la página lo pide.
- **Cuentas nuevas:** en un formulario de registro el menú sugiere una contraseña segura. Cuando envías un formulario con una contraseña nueva o cambiada, OpenPassword pregunta **Guardar**, **Actualizar** o **Guardar como nueva**.
- **«Iniciar sesión con Google/Facebook/…»:** después de usarlo en un sitio, OpenPassword te ofrece recordarlo. La próxima vez el menú muestra *Inicia sesión con Google* y pulsa el botón del sitio por ti.
- **Passkeys:** cuando un sitio pide crear o usar una passkey, OpenPassword ofrece guardarla en tu bóveda o iniciar sesión con ella. *Usar otro método* se lo deja al navegador.
- **Ventana de la barra:** las cuentas del sitio (rellenar, copiar usuario, contraseña o código 2FA) y el generador de contraseñas. Lo que copias se borra solo del portapapeles.

### Cómo funciona

```
 web page ──► extension (content script) ──► extension (service worker) ══► OpenPassword app ──► encrypted vault
                 closed shadow root            Chrome native messaging        on the same PC
                 trusted clicks only           end-to-end encrypted, paired
```

- La extensión **no guarda contraseñas propias** y **no habla con ningún servidor**. Se las pide a la app de tu PC mediante native messaging de Chrome, por un canal cifrado de extremo a extremo y vinculado con el código que confirmaste.
- Las cuentas solo se ofrecen en el sitio al que pertenecen (mismo dominio registrable; las cuentas `https` nunca en `http`). La dirección del sitio la da el navegador, nunca la página, y la app la vuelve a comprobar.
- No se rellena nada al cargar una página: solo después de tu clic, el atajo o la ventana de la barra. Sus botones viven en un shadow root cerrado que las páginas no pueden leer ni pulsar.
- Puedes revocar un navegador cuando quieras en **Ajustes › Extensión del navegador**.

Los detalles están en [docs/SECURITY.md](../SECURITY.md) y [PRIVACY.md](../../PRIVACY.md).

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

**Extensión del navegador:** consulta [Instalarla y conectarla](#install-and-connect-it): [Chrome Web Store](https://chromewebstore.google.com/detail/gdfhhgijdnbjbjgjjidbamhiehiedhnj), o la copia que viene con la app.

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
- [x] Extensión en la Chrome Web Store (en revisión)
- [ ] Complementos de Edge y Firefox
- [ ] Versiones para macOS y Linux
- [ ] Acceso de emergencia
- [ ] Versiones con firma de código y actualizaciones automáticas

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos: consulta [CONTRIBUTING.md](../../CONTRIBUTING.md). Reporta los problemas de seguridad de forma privada, como se describe en [SECURITY.md](../../SECURITY.md).

## Privacidad

OpenPassword no tiene telemetría ni cuenta. Solo se conecta a internet para lo que puedes ver y desactivar: los íconos de los sitios web, la verificación de contraseñas filtradas (solo los primeros 5 caracteres de un hash salen de tu PC), la lista pública de sitios web filtrados y, si la activas, la verificación de correos expuestos. Consulta la [política de privacidad](../../PRIVACY.md).

## Licencia

[MIT](../../LICENSE) © DemiLexor · desarrollado por CloudBird Technologies. El nombre, el logotipo y el ícono de OpenPassword están en [`docs/brand/`](../brand).
