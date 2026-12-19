$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Get-TargetFolder {
    if ($env:CARGO_TARGET_DIR) { return $env:CARGO_TARGET_DIR }
    'target'
}

function Get-CheckFolder { Join-Path $env:TEMP 'sluice-package-check' }

function Expand-Package {
    $zip = Get-ChildItem (Join-Path (Get-TargetFolder) 'package\sluice-*-windows-*.zip') | Select-Object -First 1
    Remove-Item -Recurse -Force (Get-CheckFolder) -ErrorAction SilentlyContinue
    Expand-Archive $zip.FullName (Get-CheckFolder)
}

function Install-Package {
    Expand-Package
    & powershell -ExecutionPolicy Bypass -File (Join-Path (Get-CheckFolder) 'Sluice\install.ps1')
    Assert-Success 'install.ps1'
}

function Assert-Equal {
    param([string]$Found, [string]$Expected, [string]$What)
    if ($Found -ne $Expected) { throw "$What is '$Found', expected '$Expected'" }
}

function Test-Service {
    $service = Get-CimInstance Win32_Service -Filter "Name='Sluice'"
    Assert-Equal $service.StartName 'NT SERVICE\Sluice' 'the service account'
    Assert-Equal $service.StartMode 'Auto' 'the start mode'
    Assert-Equal $service.State 'Running' 'the service state'
}

function Test-Page {
    foreach ($try in 1..30) {
        try {
            $answer = Invoke-WebRequest -UseBasicParsing -TimeoutSec 2 http://127.0.0.1:8080/api/drives
            if ($answer.StatusCode -eq 200) { return }
        } catch { Start-Sleep -Seconds 1 }
    }
    throw 'the installed server did not answer on 127.0.0.1:8080'
}

function Get-Readers {
    param([string]$Path)
    (Get-Acl $Path).Access | ForEach-Object { $_.IdentityReference.Value }
}

function Test-Settings {
    $folder = "$env:ProgramData\Sluice"
    $probe = Join-Path $folder 'probe.txt'
    Set-Content -Path $probe -Value 'probe'
    $readers = (Get-Readers $folder) + (Get-Readers $probe)
    Remove-Item $probe
    if ($readers -contains 'BUILTIN\Users') { throw 'Users can read the Sluice settings folder' }
    if (-not ($readers -contains 'NT SERVICE\Sluice')) { throw 'the service account cannot use the settings folder' }
}

function Test-Stop {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    Stop-Service Sluice
    Assert-Equal (Get-Service Sluice).Status 'Stopped' 'the state after a stop'
    if ($watch.Elapsed.TotalSeconds -gt 20) { throw "the stop took $($watch.Elapsed.TotalSeconds) s" }
    if (Test-Path "$env:ProgramData\Sluice\server.log") { Get-Content "$env:ProgramData\Sluice\server.log" }
}

function Remove-Package {
    & powershell -ExecutionPolicy Bypass -File "$env:ProgramFiles\Sluice\uninstall.ps1" -RemoveSettings
    Assert-Success 'uninstall.ps1'
}

function Test-Removed {
    if (Get-Service Sluice -ErrorAction SilentlyContinue) { throw 'the service is still registered' }
    if (Test-Path "$env:ProgramFiles\Sluice") { throw 'the program folder is still there' }
    if (Test-Path "$env:ProgramData\Sluice") { throw 'the settings folder is still there' }
}

function Invoke-Check {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    Invoke-Step 'package-install' { Install-Package }
    Invoke-Step 'package-service' { Test-Service }
    Invoke-Step 'package-run' { Test-Page }
    Invoke-Step 'package-settings' { Test-Settings }
    Invoke-Step 'package-stop' { Test-Stop }
    Invoke-Step 'package-uninstall' { Remove-Package }
    Invoke-Step 'package-removed' { Test-Removed }
}

Invoke-Check
