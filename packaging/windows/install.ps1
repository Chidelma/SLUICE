#Requires -RunAsAdministrator
param(
    [string]$InstallFolder = "$env:ProgramFiles\Sluice",
    [string]$DataFolder = "$env:ProgramData\Sluice"
)
$ErrorActionPreference = 'Stop'

function Get-ServiceName { 'Sluice' }

function Get-ServiceAccount { "NT SERVICE\$(Get-ServiceName)" }

function Remove-OldService {
    $service = Get-Service (Get-ServiceName) -ErrorAction SilentlyContinue
    if (-not $service) { return }
    Stop-Service (Get-ServiceName) -Force
    sc.exe delete (Get-ServiceName) | Out-Null
    Start-Sleep -Seconds 2
}

function Copy-Program {
    New-Item -ItemType Directory -Force $InstallFolder | Out-Null
    Copy-Item -Force (Join-Path $PSScriptRoot 'sluice-server.exe') $InstallFolder
    Remove-Item -Recurse -Force (Join-Path $InstallFolder 'web') -ErrorAction SilentlyContinue
    Copy-Item -Recurse (Join-Path $PSScriptRoot 'web') $InstallFolder
    Copy-Item -Force (Join-Path $PSScriptRoot 'uninstall.ps1') $InstallFolder
}

function New-Settings {
    New-Item -ItemType Directory -Force $DataFolder | Out-Null
    $settings = Join-Path $DataFolder 'server.json'
    if (Test-Path $settings) { return }
    Set-Content -Path $settings -Encoding ascii -Value "{`r`n  `"shared_drives`": []`r`n}"
}

function Register-SluiceService {
    $program = Join-Path $InstallFolder 'sluice-server.exe'
    $command = "`"$program`" --service --web `"$InstallFolder\web`" --config `"$DataFolder\server.json`""
    New-Service -Name (Get-ServiceName) -BinaryPathName $command -DisplayName 'Sluice' -StartupType Automatic `
        -Description 'Shows the drives of this computer in a web browser and over S3.' | Out-Null
    sc.exe config (Get-ServiceName) obj= (Get-ServiceAccount) | Out-Null
    sc.exe failure (Get-ServiceName) reset= 86400 actions= restart/5000/restart/5000/restart/60000 | Out-Null
}

function Protect-Folders {
    $account = Get-ServiceAccount
    icacls $DataFolder /inheritance:r /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' "${account}:(OI)(CI)M" | Out-Null
    icacls $InstallFolder /grant "${account}:(OI)(CI)RX" | Out-Null
}

function Install-Sluice {
    Remove-OldService
    Copy-Program
    New-Settings
    Register-SluiceService
    Protect-Folders
    Start-Service (Get-ServiceName)
    Write-Output "Sluice is installed and running. Settings: $DataFolder\server.json"
}

Install-Sluice
