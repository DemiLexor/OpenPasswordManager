# Runs the browser-extension end-to-end test against an isolated QA build of the app.
# Never touches the real vault: the QA build uses the identifier com.cloudbird.openpassword.qa.
# Prerequisite (once per code change):
#   $env:OP_APP_IDENTIFIER='com.cloudbird.openpassword.qa'
#   cd apps/desktop; npx tauri build --debug --no-bundle --config '{\"identifier\":\"com.cloudbird.openpassword.qa\"}'
$ErrorActionPreference = 'Stop'
$root = Resolve-Path "$PSScriptRoot\..\.."
$exe = Join-Path $root 'target\debug\openpassword-desktop.exe'
$qa = Join-Path $env:LOCALAPPDATA 'com.cloudbird.openpassword.qa'
function Stop-QaApp { Get-Process openpassword-desktop -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force; Start-Sleep 1 }

Stop-QaApp
Remove-Item -Recurse -Force $qa -ErrorAction SilentlyContinue
$server = Start-Process node -ArgumentList 'server.js' -WorkingDirectory $PSScriptRoot -PassThru -WindowStyle Hidden
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9333'
Start-Process $exe
try {
  for ($i = 0; $i -lt 60; $i++) { try { Invoke-WebRequest http://127.0.0.1:9333/json -UseBasicParsing -TimeoutSec 1 | Out-Null; break } catch { Start-Sleep -Milliseconds 500 } }
  Start-Sleep 3
  for ($i = 0; $i -lt 5; $i++) { $o = node "$PSScriptRoot\setup-app.js" 8765 2>&1; if ("$o" -match 'items:') { break }; Start-Sleep 2 }
  Start-Sleep 2
  node "$PSScriptRoot\e2e.js" (Join-Path $root 'apps\extension') $args[0]
} finally {
  Stop-QaApp
  Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
  Remove-Item -Recurse -Force $qa -ErrorAction SilentlyContinue
  # The QA app registered the native host under the same name; remove that registration.
  foreach ($b in 'Google\Chrome', 'Microsoft\Edge', 'Chromium') {
    $k = "HKCU:\Software\$b\NativeMessagingHosts\com.cloudbird.openpassword"
    if ((Get-ItemProperty $k -ErrorAction SilentlyContinue).'(default)' -like "$qa*") { Remove-Item $k -Force }
  }
}
