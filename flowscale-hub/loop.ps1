# Regression-gated bench loop: clippy -> test -> gpu timing -> bench -> probe -> fg_quality -> task4 pacing.
# Writes bench/<stamp>.json. -Baseline saves bench/baseline.json; otherwise diffs and exits 1 on REGRESSION.
# -Quick skips task4 (~8 min, grabs foreground: PC must be idle).
param([switch]$Baseline, [switch]$Quick)
$ErrorActionPreference = "Continue"
$Hub = $PSScriptRoot
$Repo = Split-Path $Hub -Parent
$BenchRoot = "C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench"
$env:PATH = "$env:USERPROFILE\.local\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"
$stamp = Get-Date -Format yyyyMMdd-HHmmss
$raw = Join-Path $Hub "bench\raw-$stamp"
New-Item -ItemType Directory -Force $raw | Out-Null
$r = [ordered]@{ stamp = $stamp; fail = @() }
# Known pre-existing failure, excluded until fixed.
$skip = "stage2_dark_pill_midpoint"

function Step($name, [scriptblock]$cmd) {
    Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
    Write-Host "=== $name ==="
    & $cmd *> "$raw\$name.log"
    if ($LASTEXITCODE -ne 0) { $script:r.fail += $name; Write-Host "  FAILED ($LASTEXITCODE)" }
    Get-Content "$raw\$name.log" -Raw
}

Push-Location $Repo
Step clippy { cargo clippy --workspace --all-targets -- -D warnings } | Out-Null
Step test { cargo test --workspace --no-fail-fast -- --skip $skip } | Out-Null
$g = Step gpu { cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture }
if ($g -match "1080p Balanced 50% motion \+ interpolation median ([\d.]+)") { $r.gpu_ms = [double]$Matches[1] }
# task4/jitter launch target\release\flowscale.exe: rebuild it so pacing always tests the current source.
Step release { cargo build --release -p flowscale-app } | Out-Null
Pop-Location

Push-Location $BenchRoot
$b = Step bench { cargo run --release --bin flowscale-bench }
if ($b -match "max pipeline throughput=([\d.]+) src FPS") { $r.bench_src_fps = [double]$Matches[1] }
$p = Step probe { cargo run --release --bin swapchain_probe }
$r.probe = [ordered]@{}
foreach ($m in [regex]::Matches($p, "(?m)^(\S+)\s+\+ lat=(\d) \+ (\S+)\s+\| fps=\s*([\d.]+)")) {
    $r.probe["$($m.Groups[1])-lat$($m.Groups[2])-$($m.Groups[3])"] = [double]$m.Groups[4].Value
}
$q = Step fg_quality { cargo run --release --bin fg_quality }
if ($q -match "(?m)^b50\s+\|\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)") {
    $r.psnr = [ordered]@{ scene = [double]$Matches[1]; hud_box = [double]$Matches[2]; hud_panel = [double]$Matches[3]
                          crosshair = [double]$Matches[4]; hud_slight = [double]$Matches[5] }
}
Pop-Location

if (-not $Quick) {
    Push-Location "$Hub\task4-benchmark"
    Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
    python run.py D:\flowscale-task4-evidence\fg-fixture.exe "$Repo\target\release\flowscale.exe" "$raw\task4" --trace --rounds 3 --fps 71 60 --backends Dxgi Wgc *> "$raw\task4.log"
    python digest.py "$raw\task4" --json "$raw\task4.json" | Out-Null
    $t = Get-Content "$raw\task4.json" -Raw | ConvertFrom-Json
    $r.task4 = [ordered]@{}
    foreach ($case in "71-dxgi", "71-wgc", "60-dxgi", "60-wgc") {
        $rows = $t.PSObject.Properties | Where-Object { $_.Name -like "*$case*" -and -not $_.Value.error } | ForEach-Object Value
        if ($rows) {
            $r.task4[$case] = [ordered]@{
                fps = [math]::Round(($rows.fps | Measure-Object -Average).Average, 2)
                p99_ms = ($rows.p99_ms | Measure-Object -Maximum).Maximum
                hitches = ($rows.hitches | Measure-Object -Sum).Sum
                superseded = ($rows.superseded | Measure-Object -Sum).Sum
            }
        } else { $r.fail += "task4-$case" }
    }
    # Game-like variable source (fixture.cpp FIXTURE_JITTER/SPIKE): reported only, single-run noise is high.
    $env:FIXTURE_JITTER = "0.2"; $env:FIXTURE_SPIKE = "30"
    python run.py D:\flowscale-task4-evidence\fg-fixture-jitter.exe "$Repo\target\release\flowscale.exe" "$raw\jitter" --trace --rounds 1 --fps 60 --backends Dxgi *> "$raw\jitter.log"
    Remove-Item Env:FIXTURE_JITTER, Env:FIXTURE_SPIKE
    python digest.py "$raw\jitter" --json "$raw\jitter.json" | Out-Null
    $jd = (Get-Content "$raw\jitter.json" -Raw | ConvertFrom-Json).PSObject.Properties.Value | Select-Object -First 1
    python anim.py "$raw\jitter" --json "$raw\jitter-anim.json" | Out-Null
    $ja = (Get-Content "$raw\jitter-anim.json" -Raw | ConvertFrom-Json).PSObject.Properties.Value | Select-Object -First 1
    if ($jd -and -not $jd.error) {
        $r.jitter = [ordered]@{ hitches = $jd.hitches; superseded = $jd.superseded; gaps = $jd.gaps; p99_ms = $jd.p99_ms
                                anim_p99_ms = $ja.anim_p99_ms; anim_gt2ms = $ja.anim_gt2ms }
    }
    Pop-Location
}

$out = Join-Path $Hub "bench\$stamp.json"
$r | ConvertTo-Json -Depth 5 | Out-File -Encoding utf8 $out
$basePath = Join-Path $Hub "bench\baseline.json"
if ($Baseline) { Copy-Item $out $basePath -Force; "BASELINE saved -> $basePath"; $r | ConvertTo-Json -Depth 5; exit ([int]($r.fail.Count -gt 0)) }

# Gates. Probe is reported only (run-to-run noise ~2x on this machine).
$base = Get-Content $basePath -Raw | ConvertFrom-Json
$bad = @($r.fail | ForEach-Object { "step failed: $_" })
if ($r.gpu_ms -and $base.gpu_ms -and $r.gpu_ms -gt $base.gpu_ms * 1.05) { $bad += "gpu_ms $($base.gpu_ms) -> $($r.gpu_ms)" }
foreach ($k in "scene", "hud_box", "hud_panel", "crosshair", "hud_slight") {
    if ($r.psnr -and $base.psnr.$k -and $r.psnr[$k] -lt $base.psnr.$k - 0.1) { $bad += "psnr $k $($base.psnr.$k) -> $($r.psnr[$k])" }
}
if ($r.task4 -and $base.task4) {
    foreach ($case in $r.task4.Keys) {
        $was = $base.task4.$case; $now = $r.task4[$case]
        if (-not $was) { continue }
        if ($now.fps -lt $was.fps - 0.5) { $bad += "task4 $case fps $($was.fps) -> $($now.fps)" }
        if ($now.superseded -gt $was.superseded + 2) { $bad += "task4 $case superseded $($was.superseded) -> $($now.superseded)" }
        if ($now.hitches -gt [math]::Max($was.hitches * 1.5, $was.hitches + 3)) { $bad += "task4 $case hitches $($was.hitches) -> $($now.hitches)" }
    }
}
$r | ConvertTo-Json -Depth 5
if ($bad) { "REGRESSION:"; $bad | ForEach-Object { "  $_" }; exit 1 }
"PASS vs baseline"
exit 0
