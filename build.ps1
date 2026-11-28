#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Amuseic build helper for Windows.
    Auto-discovers Rust and Qt 6 (qmake / qmake6) so contributors can build,
    test, run, and bundle the app without manually hunting for Qt paths.

.EXAMPLE
    .\build.ps1 doctor
    .\build.ps1 build --release
    .\build.ps1 run
    .\build.ps1 test
    .\build.ps1 bundle --release
#>

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $RootDir

$env:CARGO_INCREMENTAL = "0"

$Profile = "debug"
$Cmd = "build"
$ExtraArgs = [System.Collections.Generic.List[string]]::new()

$parsingPassthrough = $false
for ($i = 0; $i -lt $args.Count; $i++) {
    $arg = [string]$args[$i]
    if ($parsingPassthrough) {
        $ExtraArgs.Add($arg)
        continue
    }
    switch ($arg) {
        { $_ -in @("build", "run", "test", "check", "bundle", "doctor", "help") } {
            $Cmd = $arg
        }
        "--release" { $Profile = "release" }
        "--debug"   { $Profile = "debug" }
        "-h"        { $Cmd = "help" }
        "--help"    { $Cmd = "help" }
        "--"        { $parsingPassthrough = $true }
        default     { $ExtraArgs.Add($arg) }
    }
}

function Write-Info([string]$Msg) { Write-Host "==> $Msg" -ForegroundColor Cyan }
function Write-Ok([string]$Msg)   { Write-Host "[ok] $Msg" -ForegroundColor Green }
function Write-Warn([string]$Msg) { Write-Host "[warn] $Msg" -ForegroundColor Yellow }
function Stop-WithError([string]$Msg) {
    Write-Host "[error] $Msg" -ForegroundColor Red
    exit 1
}

function Show-Usage {
    @"
Amuseic Build Helper (Windows)

Usage:
  .\build.ps1 [command] [options] [-- <app-args>...]

Commands:
  build       Build amuseic-app and amuseic-auth-helper (default)
  run         Build and launch amuseic-app
  test        Run unit tests across all Rust workspace crates
  check       Run cargo check (and qmllint if installed)
  bundle      Build a distributable Windows bundle (via scripts/bundle-windows.ps1)
  doctor      Verify Rust, Qt 6 (qmake), and C++ toolchain prerequisites
  help        Show this help message

Options:
  --release   Build with --release optimizations
  --debug     Build with debug profile (default)
  -h, --help  Show this help message

Environment:
  QMAKE       Override path to Qt 6 qmake.exe / qmake6.exe (auto-detected if unset)
  QSB_PATH    Override path to Qt Shader Baker qsb.exe (auto-detected if unset)

Examples:
  .\build.ps1 doctor
  .\build.ps1 build --release
  .\build.ps1 run
  .\build.ps1 test
  .\build.ps1 bundle --release
"@
}

if ($Cmd -eq "help") {
    Show-Usage
    exit 0
}

function Test-Qt6Qmake([string]$Candidate) {
    if ([string]::IsNullOrWhiteSpace($Candidate) -or -not (Test-Path -LiteralPath $Candidate -PathType Leaf)) {
        return $false
    }
    try {
        $ver = & $Candidate --version 2>$null | Out-String
        return ($ver -match "Qt version 6\.")
    } catch {
        return $false
    }
}

function Find-Qmake6 {
    if (-not [string]::IsNullOrWhiteSpace($env:QMAKE)) {
        if (Test-Qt6Qmake $env:QMAKE) {
            return $env:QMAKE
        }
        Stop-WithError "QMAKE is set to '$($env:QMAKE)', but it is not a valid Qt 6 qmake executable."
    }

    $candidates = [System.Collections.Generic.List[string]]::new()
    foreach ($name in @("qmake6.exe", "qmake.exe")) {
        $cmdInfo = Get-Command $name -ErrorAction SilentlyContinue
        if ($cmdInfo) { $candidates.Add($cmdInfo.Source) }
    }

    foreach ($qtRoot in @("C:\Qt", (Join-Path $env:USERPROFILE "Qt"))) {
        if (Test-Path -LiteralPath $qtRoot -PathType Container) {
            $found = Get-ChildItem -Path $qtRoot -Directory -Filter "6.*" -ErrorAction SilentlyContinue |
                Sort-Object Name -Descending
            foreach ($verDir in $found) {
                $kits = Get-ChildItem -Path $verDir.FullName -Directory -ErrorAction SilentlyContinue |
                    Where-Object { $_.Name -match "msvc|mingw|llvm" } |
                    Sort-Object Name -Descending
                foreach ($kit in $kits) {
                    foreach ($exe in @("qmake6.exe", "qmake.exe")) {
                        $p = Join-Path (Join-Path $kit.FullName "bin") $exe
                        if (Test-Path -LiteralPath $p -PathType Leaf) {
                            $candidates.Add($p)
                        }
                    }
                }
            }
        }
    }

    foreach ($extra in @(
        "C:\msys64\ucrt64\bin\qmake6.exe",
        "C:\msys64\mingw64\bin\qmake6.exe",
        "C:\msys64\clang64\bin\qmake6.exe"
    )) {
        if (Test-Path -LiteralPath $extra -PathType Leaf) {
            $candidates.Add($extra)
        }
    }

    foreach ($c in $candidates) {
        if (Test-Qt6Qmake $c) {
            return $c
        }
    }
    return $null
}

function Show-QtInstallHint {
    Write-Host ""
    Write-Host "Qt 6 (qmake.exe) was not found. Install Qt 6.7+ for Windows:" -ForegroundColor Yellow
    Write-Host "  1. Use the Qt Online Installer (or aqtinstall) with Qt 6.7+ (MSVC 2022 64-bit),"
    Write-Host "     including Qt Multimedia, Qt SVG, and Qt Shader Tools."
    Write-Host "  2. Or set `$env:QMAKE = 'C:\Qt\6.8.x\msvc2022_64\bin\qmake.exe' and re-run."
}

function Require-Rust {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Stop-WithError "cargo not found. Install Rust via https://rustup.rs"
    }
    if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) {
        Stop-WithError "rustc not found. Install Rust via https://rustup.rs"
    }
}

function Require-Qt {
    $qmake = Find-Qmake6
    if (-not $qmake) {
        Show-QtInstallHint
        exit 1
    }
    $env:QMAKE = $qmake
    $qtBinDir = Split-Path -Parent $qmake
    if ($env:PATH -notlike "*$qtBinDir*") {
        $env:PATH = "$qtBinDir;$env:PATH"
    }
}

function Invoke-Doctor {
    Write-Info "Checking Amuseic build prerequisites (Windows)..."
    if (Get-Command rustc -ErrorAction SilentlyContinue) {
        Write-Ok "rustc: $(& rustc --version)"
    } else {
        Write-Warn "rustc not found (install from https://rustup.rs)"
    }
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Ok "cargo: $(& cargo --version)"
    } else {
        Write-Warn "cargo not found"
    }

    $qmake = Find-Qmake6
    if ($qmake) {
        $qver = ((& $qmake --version) -join " ") -replace "\s+", " "
        Write-Ok "Qt 6 qmake: $qmake ($qver)"
        $qtBin = Split-Path -Parent $qmake
        $qsb = Join-Path $qtBin "qsb.exe"
        if (Test-Path -LiteralPath $qsb -PathType Leaf) {
            Write-Ok "qsb: $qsb"
        } else {
            Write-Warn "qsb.exe not found in $qtBin (install Qt Shader Tools or set QSB_PATH)"
        }
        $windeploy = Join-Path $qtBin "windeployqt.exe"
        if (Test-Path -LiteralPath $windeploy -PathType Leaf) {
            Write-Ok "windeployqt: $windeploy"
        } else {
            Write-Warn "windeployqt.exe not found in $qtBin (needed for .\build.ps1 bundle)"
        }
    } else {
        Write-Warn "Qt 6 qmake not found"
        Show-QtInstallHint
    }

    if (Get-Command cl.exe -ErrorAction SilentlyContinue) {
        Write-Ok "C++ compiler: cl.exe (MSVC)"
    } elseif (Get-Command clang++ -ErrorAction SilentlyContinue) {
        Write-Ok "C++ compiler: $((& clang++ --version)[0])"
    } elseif (Get-Command g++ -ErrorAction SilentlyContinue) {
        Write-Ok "C++ compiler: $((& g++ --version)[0])"
    } else {
        Write-Warn "No C++ compiler found on PATH (launch from 'Developer PowerShell for VS' or install Visual Studio Build Tools)"
    }
}

function Invoke-Test {
    Require-Rust
    Write-Info "Running workspace unit tests..."
    $cargoArgs = @("test", "-p", "amuseic-core", "-p", "amuseic-api", "-p", "amuseic-lyrics", "-p", "amuseic-musickit", "-p", "amuseic-playback") + $ExtraArgs
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Ok "All workspace unit tests passed."
}

function Invoke-Check {
    Require-Rust
    Require-Qt
    Write-Info "Running cargo check (QMAKE=$($env:QMAKE))..."
    & cargo check -p amuseic-app -p amuseic-auth-helper
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    if (Get-Command qmllint -ErrorAction SilentlyContinue) {
        Write-Info "Running qmllint on QML files..."
        & qmllint crates/amuseic-app/qml/Main.qml (Get-ChildItem crates/amuseic-app/qml/pages/*.qml) (Get-ChildItem crates/amuseic-app/qml/components/*.qml) 2>$null
    }
    Write-Ok "Check completed."
}

function Invoke-Build {
    Require-Rust
    Require-Qt
    $cargoArgs = @("build")
    if ($Profile -eq "release") { $cargoArgs += "--release" }
    $cargoArgs += @("-p", "amuseic-app", "-p", "amuseic-auth-helper")
    $cargoArgs += $ExtraArgs
    Write-Info "Building Amuseic ($Profile, QMAKE=$($env:QMAKE))..."
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Ok "Build succeeded -> target\$Profile\Amuseic.exe"
}

function Invoke-Run {
    Require-Rust
    Require-Qt
    $helperArgs = @("build")
    $runArgs = @("run")
    if ($Profile -eq "release") {
        $helperArgs += "--release"
        $runArgs += "--release"
    }
    $helperArgs += @("-p", "amuseic-auth-helper")
    $runArgs += @("-p", "amuseic-app", "--")
    $runArgs += $ExtraArgs

    Write-Info "Building auth helper and running Amuseic ($Profile, QMAKE=$($env:QMAKE))..."
    & cargo @helperArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo @runArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

function Invoke-Bundle {
    Require-Rust
    Require-Qt
    Write-Info "Running scripts\bundle-windows.ps1 ($Profile)..."
    & (Join-Path $RootDir "scripts\bundle-windows.ps1") -Profile $Profile
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

switch ($Cmd) {
    "doctor" { Invoke-Doctor }
    "test"   { Invoke-Test }
    "check"  { Invoke-Check }
    "build"  { Invoke-Build }
    "run"    { Invoke-Run }
    "bundle" { Invoke-Bundle }
}
