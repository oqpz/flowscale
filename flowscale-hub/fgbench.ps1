# Frame-gen quality bench (exact ground truth). Freezes the current D:\flowscale crates into an isolated tree,
# builds the bench against it, runs fg_orbit (Roblox baseplate orbit), fg_ship (task4 "space ship"),
# fg_spikes (flat stud pan), fg_quality (pillars/HUD), fg_real (CS2 frames), fg_breakdown, then writes
# fgbench\<stamp>\summary.json and compares it to fgbench\baseline.json (fgbench_compare.py).
# Usage: fgbench.ps1 [-Baseline] [-Label <text>] [-Source <repo root to benchmark, default D:\flowscale>]
param([switch]$Baseline, [string]$Label = "", [string]$Source = "D:\flowscale", [string[]]$Only = @(), [string]$Ref = "")
$ErrorActionPreference = "Continue"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$Hub = $PSScriptRoot
$stamp = Get-Date -Format yyyyMMdd-HHmmss
# Parallel runs started in the same second must not share a result dir.
while (Test-Path (Join-Path $Hub "fgbench\$stamp")) { Start-Sleep -Milliseconds 1100; $stamp = Get-Date -Format yyyyMMdd-HHmmss }
$dir = Join-Path $Hub "fgbench\$stamp"
New-Item -ItemType Directory -Force $dir | Out-Null
# Scratch dirs per source tree, so concurrent runs on different trees cannot overwrite each other.
$leaf = (Split-Path $Source -Leaf) -replace "[^A-Za-z0-9_-]", "_"; $tree = "D:\flowscale-ab\fgbench-tree-$leaf"; $bench = "D:\flowscale-ab\fgbench-bench-$leaf"
$src = "C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench"

Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
# Freeze sources (workspace root + crates) so edits in progress cannot leak into a run.
New-Item -ItemType Directory -Force $tree | Out-Null
foreach ($f in "Cargo.toml", "Cargo.lock") { Copy-Item "$Source\$f" $tree -Force }
robocopy "$Source\crates" "$tree\crates" /MIR /XD target /NFL /NDL /NJH /NJS /NP | Out-Null
robocopy "$Source\apps" "$tree\apps" /MIR /XD target node_modules /NFL /NDL /NJH /NJS /NP | Out-Null
robocopy "$Source\assets" "$tree\assets" /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
Get-ChildItem "$tree\crates" -Recurse -File | ForEach-Object { $_.LastWriteTime = Get-Date }
robocopy $src $bench /MIR /XD target /NFL /NDL /NJH /NJS /NP | Out-Null
$crates = ($tree -replace '\\', '/') + '/crates'
(Get-Content "$src\Cargo.toml") -replace 'D:/flowscale/crates', $crates | Set-Content "$bench\Cargo.toml"
if (-not (Select-String -Path "$bench\Cargo.toml" -SimpleMatch $crates -Quiet)) { "BENCH NOT REDIRECTED to $crates"; exit 1 }
$hash = (Get-FileHash "$tree\crates\flowscale-gpu\shaders\frame_interp.hlsl").Hash.Substring(0, 12)
"label=$Label source=$Source interp_hash=$hash stamp=$stamp" | Out-File -Encoding utf8 "$dir\meta.txt"

Push-Location $bench
cargo build --release --bins *> "$dir\build.log"
if ($LASTEXITCODE -ne 0) { Pop-Location; "BUILD FAILED, see $dir\build.log"; exit 1 }
$bins = if ($Only) { $Only -split "," } else { "fg_orbit", "fg_ship", "fg_spikes", "fg_quality", "fg_real", "fg_breakdown", "fg_menu" }
foreach ($b in $bins) {
    if (-not (Test-Path ".\target\release\$b.exe")) { Pop-Location; "NO BENCH BIN $b"; exit 1 }
    "=== $b"
    & ".\target\release\$b.exe" *> "$dir\$b.log"
}
# Roblox mouse flick (yaw 0 -> 12 -> 0 deg/frame, avatar moves with pitch): fast-motion + avatar-edge gate.
if ($bins -contains "fg_orbit") {
    "=== fg_flick"
    $env:ORBIT_FLICK = "12"; & ".\target\release\fg_orbit.exe" *> "$dir\fg_flick.log"; Remove-Item Env:ORBIT_FLICK
}
Pop-Location
# -Ref <stamp>: also report regressions vs that accepted run (REFREG lines).
python "$Hub\fgbench_compare.py" $dir $(if ($Baseline) { "--baseline" }) $(if ($Ref) { "--ref"; "$Hub\fgbench\$Ref" })
exit $LASTEXITCODE
