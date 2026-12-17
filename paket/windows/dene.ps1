# Kurulumu dener: kurar, dosyalara ve Başlat menüsüne bakar, programı açar, kaldırır.
#   dene.ps1 -Msi <dosya>   (yönetici olarak; yalnız deneme makinesinde)
param([Parameter(Mandatory)] [string] $Msi)
$ErrorActionPreference = 'Stop'
$Msi = (Resolve-Path $Msi).Path
function Kur([string] $ne) {
  $p = Start-Process msiexec -ArgumentList "$ne `"$Msi`" /qn /norestart /l*v kurulum.log" -Wait -PassThru
  if ($p.ExitCode -ne 0) { Get-Content kurulum.log -Tail 60; throw "msiexec ${ne}: $($p.ExitCode)" }
}
Kur '/i'
$K = Join-Path $env:ProgramFiles 'MailCraft Ceviri'
foreach ($ad in 'mailcraft.exe', 'mailcraft-cli.exe', 'mailcraft-ceviri.exe', 'mailcraft-dikte.exe', 'mailcraft-modeller.exe', 'ATTRIBUTION.md', 'UCUNCU-TARAF.md', 'LICENSE-MIT', 'LICENSE-APACHE') {
  if (-not (Test-Path (Join-Path $K $ad))) { throw "kurulmadı: $ad" }
}
$Kisayol = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\MailCraft Çeviri.lnk'
if (-not (Test-Path $Kisayol)) { throw 'Başlat menüsünde yok' }
& (Join-Path $K 'mailcraft-cli.exe') --version
$p = Start-Process (Join-Path $K 'mailcraft.exe') '--sample' -PassThru
Start-Sleep 20
if ($p.HasExited) { throw "program kapandı: $($p.ExitCode)" }
$p | Stop-Process -Force
$p.WaitForExit()
Kur '/x'
if (Test-Path (Join-Path $K 'mailcraft.exe')) { throw 'kaldırılmadı' }
if (Test-Path $Kisayol) { throw 'kısayol kaldı' }
'Kurulum, açılış ve kaldırma tamam.'
