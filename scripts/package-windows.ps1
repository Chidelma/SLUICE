$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Get-WebFolder {
    if ($env:SLUICE_WEB) { return $env:SLUICE_WEB }
    'web\dist\web'
}

function Get-TargetFolder {
    if ($env:CARGO_TARGET_DIR) { return $env:CARGO_TARGET_DIR }
    'target'
}

function Get-Architecture {
    @{ 'ARM64' = 'arm64'; 'AMD64' = 'x64' }[$env:PROCESSOR_ARCHITECTURE]
}

function Get-Version {
    (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
}

function Test-WebPage {
    if (Test-Path (Join-Path (Get-WebFolder) 'index.html')) { return }
    throw "no web page in $(Get-WebFolder): build it with scripts/gates-web.sh or set SLUICE_WEB"
}

function New-Package {
    $stage = Join-Path (Get-TargetFolder) 'package\Sluice'
    Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $stage | Out-Null
    Copy-Item (Join-Path (Get-TargetFolder) 'release\sluice-server.exe') $stage
    Copy-Item -Recurse (Get-WebFolder) (Join-Path $stage 'web')
    Copy-Item packaging\windows\install.ps1, packaging\windows\uninstall.ps1, LICENSE $stage
    $zip = Join-Path (Get-TargetFolder) "package\sluice-$(Get-Version)-windows-$(Get-Architecture).zip"
    Compress-Archive -Force -Path $stage -DestinationPath $zip
    Write-Output $zip
}

function Invoke-Package {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    Invoke-Step 'package-web' { Test-WebPage }
    Invoke-Step 'package-build' { cargo build --release --locked -p sluice-server }
    Invoke-Step 'package-zip' { New-Package }
}

Invoke-Package
