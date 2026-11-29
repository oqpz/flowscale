# Image-quality A/B: FlowScale vs Lossless Scaling on fg_ab_quality (30 FPS scene, x2, matched settings).
# LS settings backed up + restored. FlowScale uses an isolated LOCALAPPDATA profile.
param([int]$Rounds = 3, [int]$Seconds = 20, [int]$Fps = 30, [string[]]$Order)
$ErrorActionPreference = "Stop"
$fixture = "D:\flowscale\fg-ab-quality-bench\target\release\fg_ab_quality.exe"
$fs = "D:\flowscale\target\release\flowscale.exe"
$ls = "D:\SteamLibrary\steamapps\common\Lossless Scaling\LosslessScaling.exe"
$xml = "$env:LOCALAPPDATA\Lossless Scaling\Settings.xml"
$root = "D:\flowscale-task4-evidence\ab-quality-$(Get-Date -Format yyyyMMdd-HHmmss)"
New-Item -ItemType Directory -Force $root | Out-Null
Copy-Item $xml "$root\Settings.xml.backup"
Add-Type -Namespace W -Name K -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, System.UIntPtr e);'
function Send-LsHotkey { foreach ($k in @(@(0x11,0),@(0x12,0),@(0x53,0),@(0x53,2),@(0x12,2),@(0x11,2))) { [W.K]::keybd_event($k[0],0,$k[1],[UIntPtr]::Zero) } }

# Isolated FlowScale profile (same fields as run.py).
$appdata = "$root\fs-appdata"; New-Item -ItemType Directory -Force "$appdata\FlowScale" | Out-Null
@{ profiles = @(@{ id = "default" }, @{ id = "fixture"; title = "Fixture"; path = $fixture; auto_scale = $true;
     frame_generation = "Lsfg3"; lsfg3_mode = "Fixed"; lsfg3_multiplier = 2; lsfg_flow_scale = 100; lsfg_size = "Performance";
     capture_api = "Dxgi"; scaling_type = "Off"; clip_cursor = $false; draw_fps = $false; hdr_support = $false;
     gsync_support = $false; sync_mode = "Off" }); close_to_tray = $false; start_minimized = $true } |
    ConvertTo-Json -Depth 5 | Out-File -Encoding utf8 "$appdata\FlowScale\settings.json"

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
    foreach ($round in 1..$Rounds) {
        foreach ($v in $(if ($Order) { $Order } elseif ($round % 2) { "flowscale", "lossless" } else { "lossless", "flowscale" })) {
            $out = "$root\$v-$round.json"
            if ($v -eq "flowscale") {
                $old = $env:LOCALAPPDATA; $env:LOCALAPPDATA = $appdata
                $app = Start-Process $fs -PassThru; $env:LOCALAPPDATA = $old
                Start-Sleep 3
                Start-Process $fixture -ArgumentList "$Fps $Seconds `"$out`"" -Wait
                Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue
            } else {
                $lsProc = Start-Process $ls -PassThru -WindowStyle Minimized; Start-Sleep 6
                $fx = Start-Process $fixture -ArgumentList "$Fps $Seconds `"$out`"" -PassThru
                Start-Sleep 1.5; Send-LsHotkey; $fx.WaitForExit()
                $lsProc.CloseMainWindow() | Out-Null; if (-not $lsProc.WaitForExit(5000)) { $lsProc.Kill() }; $lsProc = $null
            }
            "$v-$round done"
        }
    }
} finally {
    Get-Process flowscale -ErrorAction SilentlyContinue | Stop-Process -Force
    if ($lsProc -and -not $lsProc.HasExited) { $lsProc.Kill() }
    Start-Sleep 1
    Copy-Item "$root\Settings.xml.backup" $xml -Force
    "Lossless Scaling settings restored: $((Get-FileHash $xml).Hash -eq (Get-FileHash "$root\Settings.xml.backup").Hash)"
}
"DONE -> $root"
