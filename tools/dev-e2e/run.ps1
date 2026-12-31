# Smoke test of `opw` and the SSH agent against an isolated QA build of the app
# (identifier com.cloudbird.openpassword.qa; build it as in tools/extension-e2e/README.md,
# plus `cargo build -p opw`). Needs the Windows "OpenSSH Authentication Agent" service stopped
# and the regular OpenPassword app closed or with its developer tools off (same pipe names).
$ErrorActionPreference = 'Stop'
$root = Resolve-Path "$PSScriptRoot\..\.."
$exe = Join-Path $root 'target\debug\openpassword-desktop.exe'
$opw = Join-Path $root 'target\debug\opw.exe'
$qa = Join-Path $env:LOCALAPPDATA 'com.cloudbird.openpassword.qa'
function Stop-QaApp { Get-Process openpassword-desktop -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force; Start-Sleep 1 }
Stop-QaApp
Remove-Item -Recurse -Force $qa -ErrorAction SilentlyContinue
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9333'
Start-Process $exe
try {
  for ($i = 0; $i -lt 60; $i++) { try { Invoke-WebRequest http://127.0.0.1:9333/json -UseBasicParsing -TimeoutSec 1 | Out-Null; break } catch { Start-Sleep -Milliseconds 500 } }
  Start-Sleep 4
  node "$PSScriptRoot\smoke.js" $opw
} finally {
  Stop-QaApp
  Remove-Item -Recurse -Force $qa -ErrorAction SilentlyContinue
}
