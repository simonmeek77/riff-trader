# Builds the signed Windows installer and publishes it as a GitHub release, so installed copies
# offer "Update ready · Restart". Run from app/ after bumping the version (see the README).
#   powershell -File scripts\release.ps1            build and publish
#   powershell -File scripts\release.ps1 -NoPublish build only (the files land in the staging folder)
# The update-signing key stays outside the project: %USERPROFILE%\.tauri\riff-trader-updater.key
param([switch]$NoPublish, [string]$Notes = '')
$ErrorActionPreference = 'Stop'
$app = Split-Path -Parent $PSScriptRoot
Set-Location $app

$key = Join-Path $env:USERPROFILE '.tauri\riff-trader-updater.key'
if (-not (Test-Path $key)) { throw "No update-signing key at $key. Restore it from the backup; a new key can't update installed copies." }
$ver = (Get-Content -Raw src-tauri\tauri.conf.json | ConvertFrom-Json).version
$tag = "v$ver"

$env:TAURI_SIGNING_PRIVATE_KEY = $key
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ''
try { npx tauri build; if ($LASTEXITCODE) { throw "tauri build failed ($LASTEXITCODE)" } }
finally { Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue }

$nsis = 'src-tauri\target\release\bundle\nsis'
$exe = Get-ChildItem $nsis -Filter "*_${ver}_x64-setup.exe" | Select-Object -First 1
$sig = Get-Item "$($exe.FullName).sig"
# GitHub turns spaces in asset names into dots, so stage them under a plain name
$stage = Join-Path $app 'src-tauri\target\release\updates'
New-Item -ItemType Directory -Force $stage | Out-Null
$name = "RiffTrader_${ver}_x64-setup.exe"
Copy-Item $exe.FullName (Join-Path $stage $name) -Force
$latest = [ordered]@{
  version = $ver
  notes = $(if ($Notes) { $Notes } else { "Riff Trader $ver" })
  pub_date = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  platforms = [ordered]@{
    'windows-x86_64' = [ordered]@{
      signature = (Get-Content -Raw $sig.FullName).Trim()
      url = "https://github.com/simonmeek77/riff-trader/releases/download/$tag/$name"
    }
  }
}
[IO.File]::WriteAllText((Join-Path $stage 'latest.json'), ($latest | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))
Write-Host "Built $name and latest.json in $stage"

if ($NoPublish) { return }
gh release create $tag (Join-Path $stage $name) (Join-Path $stage 'latest.json') --repo simonmeek77/riff-trader --title "Riff Trader $ver" --notes $latest.notes
if ($LASTEXITCODE) { throw "gh release create failed ($LASTEXITCODE)" }
Write-Host "Published ${tag}: installed copies will offer the update when they next open."
