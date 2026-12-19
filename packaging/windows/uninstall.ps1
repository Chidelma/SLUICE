#Requires -RunAsAdministrator
param(
    [string]$InstallFolder = "$env:ProgramFiles\Sluice",
    [string]$DataFolder = "$env:ProgramData\Sluice",
    [switch]$RemoveSettings
)
$ErrorActionPreference = 'Stop'

function Get-ServiceName { 'Sluice' }

function Remove-SluiceService {
    $service = Get-Service (Get-ServiceName) -ErrorAction SilentlyContinue
    if (-not $service) { return }
    Stop-Service (Get-ServiceName) -Force
    sc.exe delete (Get-ServiceName) | Out-Null
    Start-Sleep -Seconds 2
}

function Remove-Settings {
    if (-not $RemoveSettings) { return }
    Remove-Item -Recurse -Force $DataFolder -ErrorAction SilentlyContinue
}

function Uninstall-Sluice {
    Remove-SluiceService
    Set-Location $env:SystemRoot
    Remove-Item -Recurse -Force $InstallFolder -ErrorAction SilentlyContinue
    Remove-Settings
    Write-Output 'Sluice is removed.'
}

Uninstall-Sluice
