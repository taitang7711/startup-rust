$ErrorActionPreference = 'Stop'
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$Release = Join-Path $ProjectRoot 'target\release'
$OutDir = Join-Path $ProjectRoot '2026-12-08-msi-release'
$InstallerDir = Join-Path $ProjectRoot 'installer'

$MainExe = Join-Path $Release 'startup-rust.exe'
$RunnerExe = Join-Path $Release 'startup-runner.exe'
$Icon = Join-Path $ProjectRoot 'assets\app.ico'
$Wxs = Join-Path $InstallerDir 'Product.wxs'

foreach ($f in @($MainExe, $RunnerExe, $Icon, $Wxs)) {
    if (-not (Test-Path $f)) { throw "Thieu file: $f" }
}

Write-Host '[1/4] cargo build --release ...'
Push-Location $ProjectRoot
try { cargo build --release; if ($LASTEXITCODE -ne 0) { throw "cargo build that bail: $LASTEXITCODE" } }
finally { Pop-Location }

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Msi = Join-Path $OutDir 'StartupManager-1.0.0-x64.msi'

Write-Host '[2/4] wix build MSI ...'
& wix build $Wxs -platform x64 -d "MainExePath=$MainExe" -d "RunnerExePath=$RunnerExe" -d "IconPath=$Icon" -o $Msi
if ($LASTEXITCODE -ne 0) { throw "wix build that bail: $LASTEXITCODE" }

Write-Host '[3/4] dong goi ZIP portable ...'
$PortableStaging = Join-Path $OutDir 'portable-staging'
New-Item -ItemType Directory -Force -Path $PortableStaging | Out-Null
Copy-Item $MainExe $PortableStaging -Force
Copy-Item $RunnerExe $PortableStaging -Force
$Zip = Join-Path $OutDir 'StartupManager-1.0.0-portable.zip'
if (Test-Path $Zip) { Remove-Item $Zip -Force }
Compress-Archive -Path (Join-Path $PortableStaging '*') -DestinationPath $Zip -CompressionLevel Optimal
Remove-Item $PortableStaging -Recurse -Force

Write-Host '[4/4] tinh SHA-256 ...'
$hashes = @()
foreach ($f in @($Msi, $Zip)) {
    $h = (Get-FileHash -Algorithm SHA256 $f).Hash
    $hashes += "$h  $([System.IO.Path]::GetFileName($f))"
}
($hashes -join [Environment]::NewLine) | Set-Content -Path (Join-Path $OutDir 'SHA256SUMS.txt') -Encoding UTF8

Get-ChildItem $OutDir | Select-Object Name, Length, LastWriteTime | Format-Table -AutoSize | Out-String -Width 200
Write-Host 'HOAN TAT.'