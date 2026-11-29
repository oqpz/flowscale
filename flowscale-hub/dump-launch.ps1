# Restarts flowscale.exe (elevated) with F8 real-frame dumps enabled.
# Each F8 press saves the next 4 captured frames to D:\flowscale-dumps\<stamp>\dump{N}_{0..3}_WxH.bgra.
param([string]$Exe = "$PSScriptRoot\..\target\release\flowscale.exe")

$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    ).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $admin) {
    Start-Process powershell -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -Exe `"$Exe`""
    exit
}

Stop-Process -Name flowscale -Force -ErrorAction SilentlyContinue
$dir = "D:\flowscale-dumps\" + (Get-Date -Format 'yyyyMMdd-HHmmss')
New-Item -ItemType Directory -Force $dir | Out-Null
$env:FLOWSCALE_FRAME_DUMP_DIR = $dir
$env:FLOWSCALE_FRAME_DUMP_F8 = "1"
Start-Process (Resolve-Path $Exe)
Write-Host "FlowScale started. Press F8 to dump 4 frames -> $dir"
