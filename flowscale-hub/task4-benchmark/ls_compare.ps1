# FlowScale vs Lossless Scaling, matched settings (LSFG3-style Fixed x2, flow 100%, Performance size,
# sync Off, no FPS overlay, DXGI capture), 71 + 60 FPS fixture, interleaved rounds, PresentMon ETW (one UAC prompt).
# Lossless Scaling settings are backed up first and restored exactly at the end.
param([int]$Rounds = 3)
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$ls = "D:\SteamLibrary\steamapps\common\Lossless Scaling\LosslessScaling.exe"
$xml = "$env:LOCALAPPDATA\Lossless Scaling\Settings.xml"
$pm = "D:\flowscale-tools\presentmon\PresentMon-2.6.0-x64.exe"
$root = "D:\flowscale-task4-evidence\ls-compare-$(Get-Date -Format yyyyMMdd-HHmmss)"
New-Item -ItemType Directory -Force $root | Out-Null
Copy-Item $xml "$root\Settings.xml.backup"
$lsProc = $null
try {
    Get-Process LosslessScaling, flowscale -ErrorAction SilentlyContinue | Stop-Process -Force
    $s = [IO.File]::ReadAllText($xml)
    foreach ($kv in @{ LSFG3Mode1 = "FIXED"; LSFG3Multiplier = "2"; LSFGFlowScale = "100"; LSFGSize = "PERFORMANCE";
                       FrameGeneration = "LSFG3"; ScalingType = "Off"; SyncMode = "OFF"; GsyncSupport = "false";
                       DrawFps = "false"; CaptureApi = "DXGI"; AutoScale = "false" }.GetEnumerator()) {
        $s = [regex]::Replace($s, "<$($kv.Key)>[^<]*</$($kv.Key)>", "<$($kv.Key)>$($kv.Value)</$($kv.Key)>")
    }
    [IO.File]::WriteAllText($xml, $s)

    # Elevated PresentMon collector (UAC). collect.ps1 waits for "$root\capture-done".
    Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList "-ExecutionPolicy Bypass -File `"$PSScriptRoot\collect.ps1`" -PresentMon `"$pm`" -Directory `"$root`""
    $deadline = (Get-Date).AddSeconds(60)
    while (-not (Test-Path "$root\collector-ready")) {
        if ((Test-Path "$root\collector-error.txt") -or (Get-Date) -gt $deadline) { throw "PresentMon did not start (UAC declined?)" }
        Start-Sleep -Milliseconds 250
    }

    $lsProc = Start-Process $ls -PassThru -WindowStyle Minimized
    Start-Sleep 6
    foreach ($round in 1..$Rounds) {
        $order = if ($round % 2) { "Dxgi", "Lossless" } else { "Lossless", "Dxgi" }
        foreach ($v in $order) {
            python run.py D:\flowscale-task4-evidence\fg-fixture.exe D:\flowscale\target\release\flowscale.exe "$root\$($v.ToLower())-$round" `
                --rounds 1 --fps 71 60 --backends $v --lsfg-size Performance --sync Off --ls-pid $lsProc.Id
        }
    }
} finally {
    Set-Content "$root\capture-done" "done"
    if ($lsProc -and -not $lsProc.HasExited) { $lsProc.CloseMainWindow() | Out-Null; if (-not $lsProc.WaitForExit(5000)) { $lsProc.Kill() } }
    Start-Sleep 1
    Copy-Item "$root\Settings.xml.backup" $xml -Force
    "Lossless Scaling settings restored: $((Get-FileHash $xml).Hash -eq (Get-FileHash "$root\Settings.xml.backup").Hash)"
    $deadline = (Get-Date).AddSeconds(30)
    while (-not (Test-Path "$root\collector-finished") -and (Get-Date) -lt $deadline) { Start-Sleep 1 }
}
foreach ($d in Get-ChildItem $root -Directory) { python summarize.py $d.FullName "$root\etw.csv" | Out-File -Append -Encoding utf8 "$root\summary.jsonl" }
"DONE -> $root"
