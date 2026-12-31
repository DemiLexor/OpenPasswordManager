# Builds the Chrome Web Store package: dist/openpassword-extension-<version>.zip
#
# The source manifest keeps a "key" so the unpacked extension shipped with the app has a
# fixed id (allowed by the native-messaging host). The Web Store refuses "key" on a new
# item and assigns its own id, so it is removed here. After the first upload, add the
# store id to EXTENSION_IDS in apps/desktop/src-tauri/src/browser.rs.
#
#   powershell -ExecutionPolicy Bypass -File tools/package-extension.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem

$root = Split-Path -Parent $PSScriptRoot
$src = Join-Path $root 'apps/extension'
$manifestText = [IO.File]::ReadAllText((Join-Path $src 'manifest.json'))
$version = ($manifestText | ConvertFrom-Json).version
$storeManifest = [regex]::Replace($manifestText, '(?m)^\s*"key":\s*"[^"]*",\r?\n', '')
if ($storeManifest -match '"key"') { throw 'could not strip "key" from the manifest' }
$null = $storeManifest | ConvertFrom-Json   # still valid JSON

$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null
$zipPath = Join-Path $dist "openpassword-extension-$version.zip"
if (Test-Path $zipPath) { Remove-Item $zipPath }

# Entry names with forward slashes (Compress-Archive on Windows PowerShell writes "\",
# which the Web Store rejects).
$zip = [IO.Compression.ZipFile]::Open($zipPath, 'Create')
try {
  Get-ChildItem $src -Recurse -File | Where-Object { $_.Name -notmatch '^\.|\.md$' } | ForEach-Object {
    $rel = $_.FullName.Substring($src.Length + 1).Replace('\', '/')
    $entry = $zip.CreateEntry($rel, [IO.Compression.CompressionLevel]::Optimal)
    $out = $entry.Open()
    try {
      if ($rel -eq 'manifest.json') { $bytes = [Text.UTF8Encoding]::new($false).GetBytes($storeManifest) }
      else { $bytes = [IO.File]::ReadAllBytes($_.FullName) }
      $out.Write($bytes, 0, $bytes.Length)
    } finally { $out.Dispose() }
  }
} finally { $zip.Dispose() }

$size = [math]::Round((Get-Item $zipPath).Length / 1KB)
Write-Host "Chrome Web Store package: $zipPath ($size KB, version $version, without ""key"")"
