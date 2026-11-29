param(
    [ValidateSet("clippy", "test", "gpu", "bench", "probe", "sim", "ui", "release", "all")]
    [string]$Mode = "test"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
$BenchRoot = "C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\flowscale-bench"
$env:PATH = "$env:USERPROFILE\.local\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"

function Ensure-Stopped {
    Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
}

function Invoke-Step([string]$Title, [scriptblock]$Action) {
    Write-Host "=== $Title ==="
    & $Action
    if ($LASTEXITCODE -ne 0) {
        throw "$Title failed with exit code $LASTEXITCODE"
    }
}

Push-Location $RepoRoot
try {
    if ($Mode -in @("clippy", "all")) {
        Invoke-Step "Cargo Clippy" { cargo clippy --workspace --all-targets -- -D warnings }
    }
    if ($Mode -in @("test", "all")) {
        Ensure-Stopped
        Invoke-Step "Workspace Tests" { cargo test --workspace --no-fail-fast }
    }
    if ($Mode -in @("gpu", "all")) {
        Ensure-Stopped
        Invoke-Step "GPU Release Tests" { cargo test -p flowscale-gpu --release }
        Invoke-Step "1080p Balanced 50% Release Timing" {
            cargo test -p flowscale-gpu --release balanced_1080p_motion_interp_timing -- --ignored --nocapture
        }
    }
    if ($Mode -in @("bench", "all")) {
        Ensure-Stopped
        Invoke-Step "flowscale-bench" {
            Push-Location $BenchRoot
            try { cargo run --release --bin flowscale-bench } finally { Pop-Location }
        }
    }
    if ($Mode -in @("probe", "all")) {
        Ensure-Stopped
        Invoke-Step "swapchain_probe" {
            Push-Location $BenchRoot
            try { cargo run --release --bin swapchain_probe } finally { Pop-Location }
        }
    }
    if ($Mode -in @("sim", "all")) {
        Ensure-Stopped
        Invoke-Step "fg_session_sim (fake game: steady -> loading -> menu -> back -> rejoin)" {
            Push-Location $BenchRoot
            try { cargo run --release --bin fg_session_sim } finally { Pop-Location }
        }
    }
    if ($Mode -in @("ui", "all")) {
        Invoke-Step "UI Typecheck & Build" {
            Push-Location (Join-Path $RepoRoot "apps\flowscale-ui")
            try {
                npx tsc --noEmit
                if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
                npm run build
            } finally {
                Pop-Location
            }
        }
    }
    if ($Mode -in @("release", "all")) {
        Ensure-Stopped
        Invoke-Step "Release Build" { cargo build --release --workspace }
    }
} finally {
    Pop-Location
}
