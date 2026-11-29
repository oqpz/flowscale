# A/B: WGC pacing fix vs no fix, 71 FPS, 3 interleaved rounds (~5 min). Run from your own PowerShell window.
$ErrorActionPreference = 'Continue'
Set-Location $PSScriptRoot
$root = "D:\flowscale-task4-evidence\ab-$(Get-Date -Format yyyyMMdd-HHmmss)"
New-Item -ItemType Directory -Force $root | Out-Null
foreach ($round in 1..3) {
    foreach ($variant in 'fix', 'nofix') {
        Stop-Process -Name flowscale -ErrorAction SilentlyContinue
        python run.py D:\flowscale-task4-evidence\fg-fixture.exe "D:\flowscale-ab\$variant\flowscale.exe" "$root\$variant-$round" --trace --rounds 1 --fps 71 --backends Wgc
    }
}
"DONE -> $root"
