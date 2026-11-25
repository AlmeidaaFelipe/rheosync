# Baixa o instalador do WinFsp (embutido no instalador do Rheosync; Drive Virtual depende dele).
# Binário não vai pro repo. Versão e SHA256 fixos: o download é recusado se o hash não bater.
# Licença: GPLv3 + exceção FLOSS, que permite redistribuir o instalador sem modificação.
$ErrorActionPreference = "Stop"
$version = "2.2.26323"
$sha256 = "36ce01f9eedbbe6842b7fb4bedc79d7d4f71983e8aceb6877b46a07b331c7e19"
$dest = Join-Path $PSScriptRoot "..\src-tauri\binaries"
New-Item -ItemType Directory $dest -Force | Out-Null
$msi = Join-Path $dest "winfsp.msi"
Invoke-WebRequest "https://github.com/winfsp/winfsp/releases/download/v2.2/winfsp-$version.msi" -OutFile $msi
if ((Get-FileHash $msi -Algorithm SHA256).Hash -ne $sha256) { Remove-Item $msi; throw "SHA256 do WinFsp não confere" }
Write-Host "WinFsp $version em $msi"
