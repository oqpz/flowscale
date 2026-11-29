param(
    [Parameter(Mandatory=$true)][string]$PresentMon,
    [Parameter(Mandatory=$true)][string]$Directory
)
$ErrorActionPreference = 'Stop'
$Directory = (Resolve-Path -LiteralPath $Directory).Path
if ((Get-FileHash -LiteralPath $PresentMon).Hash -ne 'B2A706BC6AD475749E3B7E3409263AA1E6906D45BDCF993F6DBC0F660188F1AF') {
    throw 'PresentMon 2.6.0 checksum mismatch'
}
$session = 'FlowScaleFG_' + [Guid]::NewGuid().ToString('N')
$collector = $null
try {
    $arguments = "--session_name $session --timed 3600 --terminate_after_timed --output_file `"$Directory\etw.csv`" --no_console_stats --qpc_time --process_name fg-fixture.exe --process_name flowscale.exe --process_name LosslessScaling.exe"
    $collector = Start-Process -FilePath $PresentMon -ArgumentList $arguments -WindowStyle Hidden -PassThru
    $deadline = (Get-Date).AddSeconds(10)
    do {
        if ($collector.HasExited -or (Get-Date) -gt $deadline) {
            throw 'PresentMon failed to start its trace session'
        }
        & logman query $session -ets *> $null
        $active = $LASTEXITCODE -eq 0
        Start-Sleep -Milliseconds 100
    } while (!$active)
    Set-Content -LiteralPath "$Directory\collector-ready" -Value $session
    while (!(Test-Path -LiteralPath "$Directory\capture-done")) {
        if ($collector.HasExited) { throw 'PresentMon exited before the runner finished' }
        Start-Sleep -Milliseconds 250
    }
} catch {
    $_.Exception.Message | Set-Content -LiteralPath "$Directory\collector-error.txt"
} finally {
    if ($collector -and !$collector.HasExited) {
        & logman stop $session -ets *> "$Directory\collector-stop.log"
        if (!$collector.WaitForExit(10000)) {
            Stop-Process -Id $collector.Id
            'Collector required forced termination' | Set-Content -LiteralPath "$Directory\collector-error.txt"
        }
    }
    Set-Content -LiteralPath "$Directory\collector-finished" -Value 'stopped'
}
