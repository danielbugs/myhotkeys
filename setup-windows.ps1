param(
    [switch]$InstallBuildTools,
    [switch]$Build
)

$ErrorActionPreference = 'Stop'

function Find-VsDevCmd {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $vswhere)) { return $null }

    $vsPath = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (-not $vsPath) { return $null }
    $candidate = Join-Path $vsPath 'Common7\Tools\VsDevCmd.bat'
    if (Test-Path -LiteralPath $candidate) { return $candidate }
    return $null
}

Write-Host 'Checking Rust toolchain...'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Cargo was not found. Install Rust from https://rustup.rs/, open a new PowerShell window, then rerun this script.'
}
rustup show

$vsDevCmd = Find-VsDevCmd
if (-not $vsDevCmd -and $InstallBuildTools) {
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw 'winget was not found. Install Microsoft App Installer, or install Visual Studio Build Tools manually with the Desktop development with C++ workload.'
    }

    Write-Host 'Installing Visual Studio Build Tools and the C++ build tools workload. Windows may ask for administrator approval.'
    winget install --exact --id Microsoft.VisualStudio.2022.BuildTools --source winget `
        --override '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended' `
        --accept-package-agreements --accept-source-agreements
    if ($LASTEXITCODE -ne 0) { throw "Build Tools installation failed with exit code $LASTEXITCODE." }
    $vsDevCmd = Find-VsDevCmd
}

if (-not $vsDevCmd) {
    Write-Host ''
    Write-Host 'The MSVC linker (link.exe) is not installed or was not detected.' -ForegroundColor Yellow
    Write-Host 'Run this script with -InstallBuildTools to install it through winget, or install Visual Studio Build Tools with the Desktop development with C++ workload.'
    exit 2
}

Write-Host "Found Visual Studio environment: $vsDevCmd"
if ($Build) {
    $projectDir = $PSScriptRoot
    $command = "call `"$vsDevCmd`" -arch=x64 -host_arch=x64 && cd /d `"$projectDir`" && cargo run"
    & $env:ComSpec /d /s /c $command
    exit $LASTEXITCODE
}

Write-Host 'Prerequisites are ready. To build and run with the MSVC environment loaded, use:'
Write-Host '  .\setup-windows.ps1 -Build'
