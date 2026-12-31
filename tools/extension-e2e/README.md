# Browser extension end-to-end test

Drives real Chrome (`--remote-debugging-pipe` + `Extensions.loadUnpacked`) with the
extension, against a QA build of the desktop app with its own data folder, and checks:
pairing (code shown on both sides), inline menu fill (mouse and keyboard), site matching,
refusal of other sites' logins, closed shadow root, save/update prompts, two-step sign-in,
SPA forms, generator, TOTP, passkeys (create and sign in on `http://localhost:8765/passkey`,
signature verified by the page, other origins refused), badge, copy through the app, locked vault, revocation, and
"app closed → Open OpenPassword".

```powershell
$env:OP_APP_IDENTIFIER='com.cloudbird.openpassword.qa'
cd apps/desktop; npx tauri build --debug --no-bundle --config '{\"identifier\":\"com.cloudbird.openpassword.qa\"}'
cd ../..; powershell -File tools/extension-e2e/run.ps1          # add "headful" to watch
```

It uses the clipboard once (cleared afterwards) and removes the QA data folder and the
QA native-host registration when it finishes. Windows only for now.

`tools/dev-e2e/run.ps1` does the same for the developer tools (`cargo build -p opw` first):
`opw` reads/run/inject with approve/deny in the app, and the SSH agent with Windows
OpenSSH (`ssh-add -L`, `ssh-keygen -Y sign` + verification).
