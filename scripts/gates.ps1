$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Invoke-Gates {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    Invoke-Step 'fmt' { cargo fmt --all --check }
    Invoke-Step 'clippy' { cargo clippy --workspace --all-targets --locked -- -D warnings }
    Invoke-Step 'test' { cargo nextest run --workspace --locked --no-fail-fast }
    $env:RUSTDOCFLAGS = '-D warnings'
    Invoke-Step 'doc' { cargo doc --workspace --no-deps --locked }
}

Invoke-Gates
