# Chrome Web Store listing

Everything needed to publish the OpenPassword extension, developed by **CloudBird Technologies**.

## 1. Build the package

```powershell
powershell -ExecutionPolicy Bypass -File tools/package-extension.ps1
# → dist/openpassword-extension-<version>.zip  (manifest without "key")
```

The store refuses the manifest `key` on a new item and gives the extension its own id. The desktop app's
native-messaging host only accepts the extension ids listed in `EXTENSION_IDS`
(`apps/desktop/src-tauri/src/browser.rs`). Publish in this order:

1. Developer dashboard → **New item** → upload the zip and **save it as a draft**. Don't submit it yet.
2. Copy the item id (32 letters) from the dashboard and add it to `EXTENSION_IDS`. Keep the existing id: it belongs
   to the unpacked development copy (`apps/extension`, fixed by the manifest `key`).
3. Publish a desktop release with that change, so the reviewer can connect the extension.
4. Fill in the listing (below) and **submit for review**.

To regenerate the images: `node tools/store-assets/render.js`. It renders the real popup, inline menu, passkey and save
prompts against sample data.

## 2. Store listing

| Field | Value |
|---|---|
| Publisher / developer name | CloudBird Technologies |
| Category | Productivity → Tools |
| Language | English (default), Spanish (+ 21 more in `_locales` for name/description) |
| Homepage | https://github.com/DemiLexor/OpenPasswordManager |
| Support | https://github.com/DemiLexor/OpenPasswordManager/issues |
| Privacy policy | https://github.com/DemiLexor/OpenPasswordManager/blob/main/PRIVACY.md |
| Store icon | `apps/extension/icons/icon128.png` (96 px artwork, 16 px transparent padding) |
| Screenshots (1280×800) | `images/<lang>/1-autofill.png` … `5-private.png` |
| Small promo tile (440×280) | `images/<lang>/promo-small-440x280.png` |
| Marquee (1400×560) | `images/<lang>/promo-marquee-1400x560.png` |

### Description — English

> **OpenPassword – free, open-source password manager. Your vault stays on your PC.**
>
> The OpenPassword extension fills your logins and passkeys in Chrome and Edge. It works together with the OpenPassword
> desktop app for Windows, where your vault is stored encrypted on your own computer. There is no cloud account, no tracking and no ads.
>
> **What it does**
> • Sign in with one click: OpenPassword spots the sign-in form and offers the accounts saved for that site. Nothing is filled until you click.
> • Strong passwords in one click: choose the length, numbers and symbols, or a PIN, then fill the field.
> • Passkeys: create and use passkeys stored in OpenPassword on sites that support them.
> • Two-factor codes: fills the current one-time code (TOTP) for you.
> • Saves new logins and updates changed passwords when you agree, also on sites that sign in with JavaScript.
> • Remembers the sites where you use "Sign in with Google, Facebook, Apple, Microsoft…", and presses that button for you.
> • Toolbar popup with this site's logins: fill, or copy the username, password or 2FA code. The clipboard clears itself.
> • Keyboard shortcut Ctrl+Shift+L.
>
> **Private by design**
> • The extension talks only to the OpenPassword app on the same computer, through Chrome native messaging. The channel
>   is end-to-end encrypted and paired with a code that you confirm in the app.
> • Secrets are fetched only after you act, and only for the site that is open. Its address comes from the browser,
>   never from the page.
> • Its buttons live in a closed shadow root that web pages can neither read nor click.
> • Open source (MIT): https://github.com/DemiLexor/OpenPasswordManager
>
> **Requires** the free OpenPassword desktop app for Windows:
> https://github.com/DemiLexor/OpenPasswordManager/releases/latest
>
> Developed by CloudBird Technologies.

### Descripción — Español

> **OpenPassword: gestor de contraseñas libre y de código abierto. Tu bóveda se queda en tu PC.**
>
> La extensión de OpenPassword rellena tus inicios de sesión y passkeys en Chrome y Edge. Funciona junto con la app de
> escritorio de OpenPassword para Windows, que guarda tu bóveda cifrada en tu propia computadora. Sin cuenta en la nube, sin rastreo y sin anuncios.
>
> **Qué hace**
> • Inicia sesión con un clic: OpenPassword detecta el formulario y te ofrece las cuentas guardadas de ese sitio. No rellena nada hasta que haces clic.
> • Contraseñas seguras con un clic: elige longitud, números y símbolos, o un PIN, y rellena el campo.
> • Passkeys: crea y usa passkeys guardadas en OpenPassword en los sitios que las admiten.
> • Códigos de dos factores: rellena el código de un solo uso (TOTP) del momento.
> • Guarda inicios de sesión nuevos y actualiza las contraseñas que cambias, si aceptas, también en sitios que inician sesión con JavaScript.
> • Recuerda los sitios donde usas «Iniciar sesión con Google, Facebook, Apple, Microsoft…» y pulsa ese botón por ti.
> • Ventana en la barra con las cuentas del sitio: rellena, o copia el usuario, la contraseña o el código 2FA. El portapapeles se borra solo.
> • Atajo de teclado Ctrl+Shift+L.
>
> **Privada por diseño**
> • La extensión solo habla con la app de OpenPassword de la misma computadora, mediante native messaging de Chrome. El
>   canal va cifrado de extremo a extremo y se vincula con un código que confirmas en la app.
> • Los secretos solo se piden cuando tú actúas y solo para el sitio abierto. La dirección la da el navegador, nunca la página.
> • Sus botones viven en un shadow root cerrado que las páginas no pueden leer ni pulsar.
> • Código abierto (MIT): https://github.com/DemiLexor/OpenPasswordManager
>
> **Requiere** la app de escritorio gratuita de OpenPassword para Windows:
> https://github.com/DemiLexor/OpenPasswordManager/releases/latest
>
> Desarrollado por CloudBird Technologies.

## 3. Privacy practices tab

**Single purpose**

> Fill, generate and save the user's passwords and passkeys from the OpenPassword desktop app on the websites they visit.

**Permission justifications**

| Permission | Justification |
|---|---|
| `nativeMessaging` | The only way the extension talks to the OpenPassword desktop app on the same computer, where the encrypted vault lives. No server is involved. |
| `storage` | Keeps the pairing key with the desktop app and the password-generator preferences on this device. Pending "save this password?" data is held in session storage, in memory only. |
| Host permissions (`http://*/*`, `https://*/*`) | Needed to detect login, sign-up and one-time-code fields on any website the user signs in to, to show the fill button inside them, and to fill them when the user clicks. The site address is used only to pick that site's logins in the local app. |
| Content scripts on all sites | Same as above. The passkey script wraps `navigator.credentials` so passkeys stored in OpenPassword can be used. |

**Remote code:** No. All code is in the package; there is no `eval` and no remote script, and the CSP is `script-src 'self'`.

**Data usage**

- Data handled: *Authentication information* (passwords, passkeys, one-time codes) and *Website content* (the
  login form fields it fills).
- That data goes only to the OpenPassword app on the user's own computer. It is never sent to CloudBird Technologies or to anyone else.
- Certify all three: data is not sold to third parties, not used for unrelated purposes, and not used for
  creditworthiness or lending.

## 4. Test instructions for the reviewer

> The extension needs the free OpenPassword desktop app for Windows:
> https://github.com/DemiLexor/OpenPasswordManager/releases/latest (`OpenPassword-Setup-x64.exe`)
>
> 1. Install it, create a vault (any master password) and add a Login item for a test site.
> 2. In the app, open Settings › Browser extension and enable the Chrome and Edge integration.
> 3. Click the extension icon › Connect, check that both sides show the same code, then click Allow in the app.
> 4. Open the test site's sign-in page and click the OpenPassword button inside the username or password field.
