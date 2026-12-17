function Invoke-Step {
    param([string]$Name, [scriptblock]$Command)
    Write-Output "=== $Name $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
    $global:LASTEXITCODE = 0
    & $Command
    $status = $LASTEXITCODE
    Write-Output "=== $Name rc=$status"
    if ($status -ne 0) { exit $status }
}

function Assert-Success {
    param([string]$What)
    if ($LASTEXITCODE -ne 0) { throw "$What failed with exit code $LASTEXITCODE" }
}

