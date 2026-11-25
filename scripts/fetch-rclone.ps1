# Baixa o rclone para src-tauri/binaries (sidecar do Tauri). Binário não vai pro repo.
# Versão e SHA256 fixos: o download é recusado se o hash não bater.
# Pra atualizar: troque $version e o hash de https://downloads.rclone.org/<versão>/SHA256SUMS.
$ErrorActionPreference = "Stop"
$version = "v1.76.0"
$sha256 = "8b4fd2737ade4e70c057ef4a49deb7cffe94b0fb9d7587c189d149823f21a1dc"
$dest = Join-Path $PSScriptRoot "..\src-tauri\binaries"
New-Item -ItemType Directory $dest -Force | Out-Null
$tmp = Join-Path ([IO.Path]::GetTempPath()) "rclone-dl"
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $tmp | Out-Null
$zip = "$tmp\rclone.zip"
Invoke-WebRequest "https://downloads.rclone.org/$version/rclone-$version-windows-amd64.zip" -OutFile $zip
if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $sha256) { throw "SHA256 do rclone não confere" }
Expand-Archive $zip -DestinationPath $tmp
$exe = Get-ChildItem $tmp -Recurse -Filter rclone.exe | Select-Object -First 1
Copy-Item $exe.FullName (Join-Path $dest "rclone-x86_64-pc-windows-msvc.exe") -Force
Write-Host "rclone $version instalado em $dest"
