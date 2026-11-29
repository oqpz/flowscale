# Can the NVIDIA app recorder (Alt+F9) see frame-generation overlays? Runs FlowScale or Lossless Scaling on the
# fg_ab_quality fixture, toggles NVIDIA recording, prints the newest video path.
param([ValidateSet("flowscale", "lossless")][string]$App = "flowscale", [int]$Seconds = 20)
$ErrorActionPreference = "Stop"
$fixture = "D:\flowscale\fg-ab-quality-bench\target\release\fg_ab_quality.exe"
$xml = "$env:LOCALAPPDATA\Lossless Scaling\Settings.xml"
Add-Type -Namespace W -Name K -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, System.UIntPtr e);'
function Send-Keys([byte[]]$keys) { foreach ($k in $keys) { [W.K]::keybd_event($k,0,0,[UIntPtr]::Zero) }; [array]::Reverse($keys); foreach ($k in $keys) { [W.K]::keybd_event($k,0,2,[UIntPtr]::Zero) } }
$root = "D:\flowscale-task4-evidence\record-$App-$(Get-Date -Format yyyyMMdd-HHmmss)"; New-Item -ItemType Directory -Force $root | Out-Null
$start = Get-Date
$lsProc = $null; $fsProc = $null
if ($App -eq "lossless") { Copy-Item $xml "$root\Settings.xml.backup" }
try {
    Get-Process LosslessScaling, flowscale -ErrorAction SilentlyContinue | Stop-Process -Force
    if ($App -eq "flowscale") {
        $appdata = "$root\fs-appdata"; New-Item -ItemType Directory -Force "$appdata\FlowScale" | Out-Null
        @{ profiles = @(@{ id = "default" }, @{ id = "fixture"; title = "Fixture"; path = $fixture; auto_scale = $true;
             frame_generation = "Lsfg3"; lsfg3_mode = "Fixed"; lsfg3_multiplier = 2; lsfg_flow_scale = 100; lsfg_size = "Performance";
             capture_api = "Dxgi"; scaling_type = "Off"; clip_cursor = $false; draw_fps = $false; hdr_support = $false;
             gsync_support = $false; sync_mode = "Off" }); close_to_tray = $false; start_minimized = $true } |
            ConvertTo-Json -Depth 5 | Out-File -Encoding utf8 "$appdata\FlowScale\settings.json"
        $old = $env:LOCALAPPDATA; $env:LOCALAPPDATA = $appdata; $fsProc = Start-Process "D:\flowscale\target\release\flowscale.exe" -PassThru; $env:LOCALAPPDATA = $old
        Start-Sleep 3
    } else {
        $s = [IO.File]::ReadAllText($xml)
        foreach ($kv in @{ LSFG3Mode1 = "FIXED"; LSFG3Multiplier = "2"; LSFGFlowScale = "100"; LSFGSize = "PERFORMANCE";
                           FrameGeneration = "LSFG3"; ScalingType = "Off"; SyncMode = "OFF"; GsyncSupport = "false";
                           DrawFps = "false"; CaptureApi = "DXGI"; AutoScale = "false" }.GetEnumerator()) {
            $s = [regex]::Replace($s, "<$($kv.Key)>[^<]*</$($kv.Key)>", "<$($kv.Key)>$($kv.Value)</$($kv.Key)>")
        }
        [IO.File]::WriteAllText($xml, $s)
        $lsProc = Start-Process "D:\SteamLibrary\steamapps\common\Lossless Scaling\LosslessScaling.exe" -PassThru -WindowStyle Minimized; Start-Sleep 6
    }
    $fx = Start-Process $fixture -ArgumentList "30 $Seconds `"$root\fixture.json`"" -PassThru
    Start-Sleep 1.5
    if ($App -eq "lossless") { Send-Keys 0x11,0x12,0x53 }   # Ctrl+Alt+S
    Start-Sleep 3.5
    Send-Keys 0x12,0x78                                     # Alt+F9 start recording
    Start-Sleep ($Seconds - 10)
    Send-Keys 0x12,0x78                                     # Alt+F9 stop
    $fx.WaitForExit()
} finally {
    if ($fsProc) { Stop-Process -Id $fsProc.Id -Force -ErrorAction SilentlyContinue }
    if ($lsProc -and -not $lsProc.HasExited) { $lsProc.CloseMainWindow() | Out-Null; if (-not $lsProc.WaitForExit(5000)) { $lsProc.Kill() } }
    if ($App -eq "lossless") { Start-Sleep 1; Copy-Item "$root\Settings.xml.backup" $xml -Force; "LS settings restored: $((Get-FileHash $xml).Hash -eq (Get-FileHash "$root\Settings.xml.backup").Hash)" }
}
Start-Sleep 4
$video = Get-ChildItem "$env:USERPROFILE\Videos" -Recurse -Include *.mp4 -ErrorAction SilentlyContinue | Where-Object LastWriteTime -gt $start | Sort-Object LastWriteTime | Select-Object -Last 1
"VIDEO: $($video.FullName)"
"ROOT: $root"
