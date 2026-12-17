# Derlenmiş programdan kurulum dosyası (msi) ve taşınabilir zip yapar.
#   paketle.ps1 -Surum 0.45.0 -Islemci x64 -Klasor <dosyaların klasörü> -Cikti <klasör> -Depo <sahip/ad>
# Gerekir: WiX 5 (dotnet tool install --global wix --version 5.0.2). Dosyalar imzasızdır.
param(
  [Parameter(Mandatory)] [string] $Surum,
  [Parameter(Mandatory)] [ValidateSet('x64', 'arm64')] [string] $Islemci,
  [Parameter(Mandatory)] [string] $Klasor,
  [Parameter(Mandatory)] [string] $Cikti,
  [Parameter(Mandatory)] [string] $Depo
)
$ErrorActionPreference = 'Stop'
$Kok = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Klasor = (Resolve-Path $Klasor).Path
New-Item -ItemType Directory -Force -Path $Cikti | Out-Null
$Cikti = (Resolve-Path $Cikti).Path

# Her program doğru işlemci için mi (x64 dosya arm64 diye dağıtılmasın)?
$Makine = if ($Islemci -eq 'x64') { 0x8664 } else { 0xAA64 }
foreach ($ad in 'mailcraft', 'mailcraft-cli', 'mailcraft-ceviri', 'mailcraft-dikte', 'mailcraft-modeller') {
  $b = [IO.File]::ReadAllBytes((Join-Path $Klasor "$ad.exe"))
  if ([BitConverter]::ToUInt16($b, [BitConverter]::ToInt32($b, 0x3C) + 4) -ne $Makine) { throw "$ad.exe $Islemci için değil" }
}

$Ad = "MailCraft-Ceviri-$Surum-windows-$Islemci"
$Msi = Join-Path $Cikti "$Ad.msi"
wix build (Join-Path $PSScriptRoot 'mailcraft-ceviri.wxs') (Join-Path $PSScriptRoot 'kurulum-penceresi.wxs') -arch $Islemci `
  -d "Version=$(($Surum -split '-')[0])" -d "DisplayVersion=$Surum" -d "BinDir=$Klasor" -d "Repo=$Depo" `
  -d "IconPath=$(Join-Path $Kok 'kaynak\assets\app-icon\mailcraft.ico')" -o $Msi
if ($LASTEXITCODE -ne 0) { throw "wix: $LASTEXITCODE" }
Remove-Item ([IO.Path]::ChangeExtension($Msi, '.wixpdb')) -Force -ErrorAction SilentlyContinue

# Taşınabilir: portable.txt yanındayken program her şeyi kendi klasöründe tutar.
$T = Join-Path ([IO.Path]::GetTempPath()) $Ad
Remove-Item $T -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $T | Out-Null
Copy-Item (Join-Path $Klasor '*') $T
Copy-Item (Join-Path $Kok 'kaynak\packaging\windows\portable.txt') $T
Compress-Archive -Path $T -DestinationPath (Join-Path $Cikti "$Ad-portable.zip") -Force
Get-ChildItem $Cikti | Format-Table Name, Length
