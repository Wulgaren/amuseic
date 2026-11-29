#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Builds a self-contained portable Windows bundle for Amuseic containing
    AMuseic.exe, amuseic-auth-helper.exe, Qt 6 runtime DLLs/QML modules
    (via windeployqt), and optional ONNX Runtime / DirectML DLLs, plus a zip archive.
#>

param(
    [ValidateSet("release", "debug")]
    [string]$Profile = "release",
    [switch]$NoZip
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $RootDir

$BundleDir = Join-Path $RootDir "target\AMuseic-windows"
$ZipPath   = Join-Path $RootDir "target\AMuseic-windows.zip"

Write-Host "==> Building amuseic-app and amuseic-auth-helper ($Profile)..." -ForegroundColor Cyan
$cargoArgs = @("build")
if ($Profile -eq "release") {
    $cargoArgs += "--release"
}
$cargoArgs += @("-p", "amuseic-app", "-p", "amuseic-auth-helper")
& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$BinDir    = Join-Path $RootDir "target\$Profile"
$AppBin    = Join-Path $BinDir "AMuseic.exe"
$HelperBin = Join-Path $BinDir "amuseic-auth-helper.exe"

if (-not (Test-Path -LiteralPath $AppBin -PathType Leaf)) {
    throw "Expected main binary at $AppBin"
}
if (-not (Test-Path -LiteralPath $HelperBin -PathType Leaf)) {
    throw "Expected auth helper binary at $HelperBin"
}

Write-Host "==> Assembling $BundleDir..." -ForegroundColor Cyan
if (Test-Path -LiteralPath $BundleDir) {
    Remove-Item -LiteralPath $BundleDir -Recurse -Force
}
New-Item -ItemType Directory -Path $BundleDir -Force | Out-Null

Copy-Item -LiteralPath $AppBin    -Destination (Join-Path $BundleDir "AMuseic.exe")
Copy-Item -LiteralPath $HelperBin -Destination (Join-Path $BundleDir "amuseic-auth-helper.exe")

# Copy any ONNX Runtime / DirectML / companion DLLs emitted next to the binaries
foreach ($searchDir in @($BinDir, (Join-Path $BinDir "deps"))) {
    if (-not (Test-Path -LiteralPath $searchDir -PathType Container)) { continue }
    foreach ($pattern in @("onnxruntime*.dll", "DirectML.dll", "WebView2Loader.dll")) {
        Get-ChildItem -Path $searchDir -Filter $pattern -File -ErrorAction SilentlyContinue | ForEach-Object {
            Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $BundleDir $_.Name) -Force
        }
    }
}

# Locate windeployqt from QMAKE or PATH
$WindeployQt = $null
if (-not [string]::IsNullOrWhiteSpace($env:QMAKE) -and (Test-Path -LiteralPath $env:QMAKE -PathType Leaf)) {
    $qtBins = (& $env:QMAKE -query QT_HOST_BINS 2>$null | Out-String).Trim()
    if (-not [string]::IsNullOrWhiteSpace($qtBins)) {
        $cand = Join-Path $qtBins "windeployqt.exe"
        if (Test-Path -LiteralPath $cand -PathType Leaf) { $WindeployQt = $cand }
    }
    if (-not $WindeployQt) {
        $cand = Join-Path (Split-Path -Parent $env:QMAKE) "windeployqt.exe"
        if (Test-Path -LiteralPath $cand -PathType Leaf) { $WindeployQt = $cand }
    }
}
if (-not $WindeployQt) {
    $cmd = Get-Command windeployqt.exe -ErrorAction SilentlyContinue
    if ($cmd) { $WindeployQt = $cmd.Source }
}

if ($WindeployQt) {
    Write-Host "==> Deploying Qt 6 runtime with $WindeployQt..." -ForegroundColor Cyan
    $deployArgs = @(
        "--qmldir", (Join-Path $RootDir "crates\amuseic-app\qml"),
        "--qmldir", (Join-Path $RootDir "crates\amuseic-lyrics\qml"),
        "--no-compiler-runtime",
        "--no-translations"
    )
    if ($Profile -eq "release") {
        $deployArgs += "--release"
    } else {
        $deployArgs += "--debug"
    }
    $deployArgs += (Join-Path $BundleDir "AMuseic.exe")
    & $WindeployQt @deployArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} else {
    Write-Warning "windeployqt.exe not found; Qt 6 DLLs were not bundled. Set QMAKE or add Qt bin/ to PATH."
}

if (-not $NoZip) {
    Write-Host "==> Creating portable archive $ZipPath..." -ForegroundColor Cyan
    if (Test-Path -LiteralPath $ZipPath) {
        Remove-Item -LiteralPath $ZipPath -Force
    }
    Compress-Archive -Path (Join-Path $BundleDir "*") -DestinationPath $ZipPath -CompressionLevel Optimal
    Write-Host "==> Done! Launch: $BundleDir\AMuseic.exe (archive: $ZipPath)" -ForegroundColor Green
} else {
    Write-Host "==> Done! Launch: $BundleDir\AMuseic.exe" -ForegroundColor Green
}
