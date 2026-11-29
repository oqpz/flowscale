# Frame-gen quality bench (exact ground truth). Freezes the current D:\flowscale crates into an isolated tree,
# builds the bench against it, runs fg_orbit (Roblox baseplate orbit), fg_ship (task4 "space ship"),
# fg_spikes (flat stud pan), fg_quality (pillars/HUD), fg_real (CS2 frames), fg_breakdown, then writes
# fgbench\<stamp>\summary.json and compares it to fgbench\baseline.json (fgbench_compare.py).
# Usage: fgbench.ps1 [-Baseline] [-Label <text>] [-Source <repo root to benchmark, default D:\flowscale>]
param([switch]$Baseline, [string]$Label = "", [string]$Source = "D:\flowscale")
$ErrorActionPreference = "Continue"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$Hub = $PSScriptRoot
$stamp = Get-Date -Format yyyyMMdd-HHmmss
$dir = Join-Path $Hub "fgbench\$stamp"
New-Item -ItemType Directory -Force $dir | Out-Null
$tree = "D:\flowscale\target\fgbench-s1\tree"
$bench = "D:\flowscale\target\fgbench-s1\bench"
$src = "C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench"

Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
# Workspace-local destinations are required by the active write sandbox.
foreach ($target in @($tree, $bench)) {
    $resolved = [IO.Path]::GetFullPath($target)
    if (-not $resolved.StartsWith('D:\flowscale\target\fgbench-s1\', [StringComparison]::OrdinalIgnoreCase)) { throw "Unsafe bench destination" }
    if ((Test-Path $target) -and ((Get-Item $target).Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Bench destination is a link" }
}
# Freeze sources (workspace root + crates) so edits in progress cannot leak into a run.
New-Item -ItemType Directory -Force $tree | Out-Null
foreach ($f in "Cargo.toml", "Cargo.lock") { Copy-Item "$Source\$f" $tree -Force }
robocopy "$Source\crates" "$tree\crates" /MIR /R:0 /W:0 /XD target /NFL /NDL /NJH /NJS /NP | Out-Null
robocopy "$Source\apps" "$tree\apps" /MIR /R:0 /W:0 /XD target node_modules /NFL /NDL /NJH /NJS /NP | Out-Null
robocopy "$Source\assets" "$tree\assets" /MIR /R:0 /W:0 /NFL /NDL /NJH /NJS /NP | Out-Null
Get-ChildItem "$tree\crates" -Recurse -File | ForEach-Object { $_.LastWriteTime = Get-Date }
robocopy $src $bench /MIR /R:0 /W:0 /XD target /NFL /NDL /NJH /NJS /NP | Out-Null
$crates = ($tree -replace '\\', '/') + '/crates'
(Get-Content "$src\Cargo.toml") -replace 'D:/flowscale/crates', $crates | Set-Content "$bench\Cargo.toml"
Add-Content "$bench\Cargo.toml" "`n[workspace]"
if (-not (Select-String -Path "$bench\Cargo.toml" -SimpleMatch $crates -Quiet)) { "BENCH NOT REDIRECTED to $crates"; exit 1 }
$hash = (Get-FileHash "$tree\crates\flowscale-gpu\shaders\frame_interp.hlsl").Hash.Substring(0, 12)
"label=$Label source=$Source interp_hash=$hash stamp=$stamp" | Out-File -Encoding utf8 "$dir\meta.txt"

Get-FileHash "$tree\crates\flowscale-gpu\shaders\motion_est.hlsl", "$tree\crates\flowscale-gpu\shaders\motion_smooth.hlsl", "$tree\crates\flowscale-gpu\src\lib.rs", "$Hub\fgbench\baseline.json" | Format-List | Out-File -Encoding utf8 "$dir\source-hashes.txt"
Push-Location $bench
cargo build --release --bins *> "$dir\build.log"
if ($LASTEXITCODE -ne 0) { Pop-Location; "BUILD FAILED, see $dir\build.log"; exit 1 }
foreach ($b in "fg_orbit", "fg_ship", "fg_spikes", "fg_quality", "fg_real", "fg_breakdown") {
    "=== $b"
    & ".\target\release\$b.exe" *> "$dir\$b.log"
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw "$b failed with code $LASTEXITCODE" }
}
Pop-Location
python "$Hub\fgbench_compare.py" $dir $(if ($Baseline) { "--baseline" })
$compareExit = $LASTEXITCODE
$expected = (Get-Content "$Hub\fgbench\baseline.json" -Raw | ConvertFrom-Json).PSObject.Properties.Name
$actual = (Get-Content "$dir\summary.json" -Raw | ConvertFrom-Json).PSObject.Properties.Name
if (@(Compare-Object $expected $actual).Count -ne 0) { throw "Metric key set differs from frozen baseline" }
exit $compareExit
