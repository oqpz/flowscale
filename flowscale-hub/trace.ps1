# Records a per-frame FlowScale output trace, then digests it into the collapse episodes.
#   .\flowscale-hub\trace.ps1            # start FlowScale with tracing (fresh trace file)
#   .\flowscale-hub\trace.ps1 -Analyze   # after playing: write + print traces\trace_digest.md
param([switch]$Analyze)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent
$TraceDir = Join-Path $PSScriptRoot "traces"
$Trace = Join-Path $TraceDir "output_trace.log"
$Digest = Join-Path $TraceDir "trace_digest.md"

if ($Analyze) {
    if (-not (Test-Path $Trace)) { throw "No trace at $Trace - start with .\flowscale-hub\trace.ps1 first." }
    python (Join-Path $PSScriptRoot "trace_digest.py") $Trace | Set-Content -Encoding utf8 $Digest
    Get-Content $Digest
    return
}

Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $TraceDir | Out-Null
Remove-Item $Trace -ErrorAction SilentlyContinue
# The engine reads this when a scaling session starts and appends one line per capture/fg/wait/present/drop.
$env:FLOWSCALE_OUTPUT_TRACE = $Trace
Start-Process (Join-Path $RepoRoot "target\release\flowscale.exe")
Write-Host "FlowScale started with tracing -> $Trace"
Write-Host "Play until a collapse happens (note the time), stop scaling, then run: .\flowscale-hub\trace.ps1 -Analyze"
