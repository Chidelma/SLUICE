$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Get-TargetDirectory {
    param([string]$Root)
    if ($env:CARGO_TARGET_DIR) { return $env:CARGO_TARGET_DIR }
    Join-Path $Root 'target'
}

function Invoke-WindowsBridge {
    $root = Split-Path -Parent $PSScriptRoot
    Set-Location $root
    $library = Join-Path (Get-TargetDirectory $root) 'debug\sluice_ffi.dll'
    $output = Join-Path $root 'apps\windows\SluiceBridge\Generated'
    cargo build -p sluice-ffi --locked
    Assert-Success 'cargo build of sluice-ffi'
    Remove-Item -Recurse -Force $output -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force (Join-Path $output 'native') | Out-Null
    cargo run --locked --manifest-path tools\uniffi-bindgen-cs\Cargo.toml -- --library $library --out-dir $output --config crates\sluice-ffi\uniffi.toml
    Assert-Success 'uniffi-bindgen-cs'
    Copy-Item $library (Join-Path $output 'native\sluice_ffi.dll')
}

Invoke-WindowsBridge
