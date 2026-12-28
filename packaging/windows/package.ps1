# Packs a release build for Windows into dist\: an installer, an .msi and a .zip.
# Needs Inno Setup 6, and WiX 3.14 in the folder that WIX_TOOLS names.
#
#   packaging\windows\package.ps1 0.1.0 x86_64
param([Parameter(Mandatory)][string]$Version, [Parameter(Mandatory)][ValidateSet("x86_64", "arm64")][string]$Arch)
$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot\..\.."

function Run([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program ended with $LASTEXITCODE" }
}

New-Item -ItemType Directory -Force dist, target\windows | Out-Null
Copy-Item target\release\kubers.exe, target\release\kubersw.exe, packaging\windows\kubers.ico target\windows
Copy-Item LICENSE target\windows\LICENSE.txt
Copy-Item vendor\README.md target\windows\THIRD-PARTY.md
# They tell kubers-update what installs the next version. The .zip has none,
# for nothing does.
Set-Content -NoNewline -Path target\setup-kind -Value setup
Set-Content -NoNewline -Path target\msi-kind -Value msi

$inno = "${env:ProgramFiles(x86)}\Inno Setup 6\iscc.exe"
Run $inno @("/Q", "/DVersion=$Version", "/DArch=$Arch", "packaging\windows\kubers.iss")

$processor = if ($Arch -eq "arm64") { "arm64" } else { "x64" }
Run "$env:WIX_TOOLS\candle.exe" @("-nologo", "-arch", $processor, "-dVersion=$Version", "-out", "target\kubers.wixobj", "packaging\windows\kubers.wxs")
Run "$env:WIX_TOOLS\light.exe" @("-nologo", "-spdb", "-out", "dist\kubers-$Version-$Arch.msi", "target\kubers.wixobj")

Compress-Archive -Force -Path target\windows\* -DestinationPath "dist\kubers-$Version-$Arch-windows.zip"

Get-ChildItem dist | ForEach-Object {
    if ($_.Length -lt 1000000) { throw "$($_.Name) is too small to have kubers in it" }
}
