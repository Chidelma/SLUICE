param([ValidateSet('win-x64', 'win-arm64')][string]$Runtime = 'win-arm64')

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Get-TargetDirectory {
    param([string]$Root)
    if ($env:CARGO_TARGET_DIR) { return $env:CARGO_TARGET_DIR }
    Join-Path $Root 'target'
}

function Get-ReleaseVersion {
    param([string]$Root)
    if ($env:SLUICE_VERSION) { return $env:SLUICE_VERSION }
    $line = Select-String -Path (Join-Path $Root 'Cargo.toml') -Pattern '^version = "(.+)"' | Select-Object -First 1
    $line.Matches[0].Groups[1].Value
}

function Get-NumericVersion {
    param([string]$Version)
    $parts = ($Version -split '-')[0] -split '\.'
    ($parts | ForEach-Object { [int]$_ }) -join '.'
}

function Get-PlatformName {
    param([string]$Runtime)
    @{ 'win-x64' = 'x64'; 'win-arm64' = 'ARM64' }[$Runtime]
}

function Assert-BundledRuntime {
    param([string]$Folder)
    $runtime = Join-Path $Folder 'coreclr.dll'
    if (-not (Test-Path $runtime)) {
        Write-Output "The package has no .NET runtime ($runtime is missing), so it would not start on a PC without .NET."
        $global:LASTEXITCODE = 1
    }
}

function Invoke-WindowsPackage {
    $root = Split-Path -Parent $PSScriptRoot
    Set-Location $root
    $version = Get-ReleaseVersion $root
    $numeric = Get-NumericVersion $version
    $platform = Get-PlatformName $Runtime
    $library = Join-Path (Get-TargetDirectory $root) 'release\sluice_ffi.dll'
    $publish = Join-Path $root 'dist\windows\Sluice'
    $archive = Join-Path $root "dist\Sluice-v$version-$Runtime.zip"
    Remove-Item -Recurse -Force $publish, $archive -ErrorAction SilentlyContinue
    Invoke-Step 'bridge' { powershell -ExecutionPolicy Bypass -File scripts\windows-bridge.ps1 }
    Invoke-Step 'release-library' { cargo build -p sluice-ffi --release --locked }
    Invoke-Step 'publish' { dotnet publish apps\windows\Sluice\Sluice.csproj -c Release -r $Runtime --self-contained "-p:Platform=$platform" "-p:SluiceNativeLibrary=$library" "-p:Version=$numeric" "-p:InformationalVersion=$version" -o $publish }
    Invoke-Step 'self-contained' { Assert-BundledRuntime $publish }
    Invoke-Step 'license' { Copy-Item LICENSE (Join-Path $publish 'LICENSE.txt') }
    Invoke-Step 'archive' { Compress-Archive -Path "$publish\*" -DestinationPath $archive }
    Get-Item $archive | Format-List Name, Length
}

Invoke-WindowsPackage
