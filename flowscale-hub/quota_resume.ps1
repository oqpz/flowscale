# Runs one model brief (codex | agy). On a rate/usage limit, schedules a one-shot retry in 5 h
# (Task Scheduler, self-deleting) and returns exit 75 so the caller keeps working with the other model.
# Usage: quota_resume.ps1 -Model codex|agy -Brief <brief.txt> [-Out <report.md>] [-Simulate "<fake output>"]
param(
    [Parameter(Mandatory)][ValidateSet("codex", "agy")][string]$Model,
    [Parameter(Mandatory)][string]$Brief,
    [string]$Out = "",
    [string]$Simulate = ""
)
$ErrorActionPreference = "Continue"
$Hub = $PSScriptRoot
$Log = Join-Path $Hub "resume.log"
$Brief = (Resolve-Path $Brief).Path
if (-not $Out) { $Out = Join-Path $Hub "${Model}_report.md" }
$prompt = Get-Content -Raw $Brief

Set-Location (Split-Path $Hub -Parent)
$text = if ($Simulate) { $Simulate } elseif ($Model -eq "codex") {
    # Prompt via stdin: PowerShell 5 splits native args on embedded quotes.
    $prompt | codex exec -m $(if ($env:FLOWSCALE_CODEX_MODEL) { $env:FLOWSCALE_CODEX_MODEL } else { "gpt-6.1-sol" }) `
        -c "model_reasoning_effort=$(if ($env:FLOWSCALE_CODEX_EFFORT) { $env:FLOWSCALE_CODEX_EFFORT } else { 'xhigh' })" `
        --skip-git-repo-check --sandbox workspace-write - 2>&1 | Out-String
} else {
    # Prompt via stdin (same PowerShell 5 quote-splitting issue as codex).
    $prompt | agy --model $(if ($env:FLOWSCALE_AGY_MODEL) { $env:FLOWSCALE_AGY_MODEL } else { "gemini-4-neon-high" }) `
        --dangerously-skip-permissions 2>&1 | Out-String
}
$code = if ($Simulate) { 1 } else { $LASTEXITCODE }
$text | Out-File -Encoding utf8 $Out

# Only a failed CLI run counts: successful answers can mention "quota" or "429" in their content.
# Error traces quote this script's own path ("quota_resume.ps1"), which must not count as a limit message.
# Real limit errors are the last thing a CLI prints; earlier transcript text can mention "limit"/"quota" freely.
$tail = if ($text.Length -gt 1500) { $text.Substring($text.Length - 1500) } else { $text }
if ($code -ne 0 -and ($tail -replace "(?i)quota_resume\.ps1", "") -match "(?i)rate.?limit|usage limit|quota|429|too many requests|limit reached|resource.?exhausted") {
    $name = "FlowScaleResume-$Model"
    $at = (Get-Date).AddHours(5)
    $resume = Join-Path $Hub "resume-$Model.ps1"
    "Unregister-ScheduledTask -TaskName '$name' -Confirm:`$false`r`n& '$Hub\quota_resume.ps1' -Model $Model -Brief '$Brief' -Out '$Out'" |
        Out-File -Encoding utf8 $resume
    $action = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-ExecutionPolicy Bypass -NoProfile -File `"$resume`""
    Register-ScheduledTask -TaskName $name -Action $action -Trigger (New-ScheduledTaskTrigger -Once -At $at) -Force | Out-Null
    "$(Get-Date -Format s) $Model limited; resume scheduled $($at.ToString('s')) ($name)" | Add-Content $Log
    exit 75
}
"$(Get-Date -Format s) $Model ok -> $Out" | Add-Content $Log
exit 0
