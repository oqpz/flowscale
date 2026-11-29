# Blind phone-filmed A/B: random hidden order, segment A then B (30 s each), order saved to order.txt (not printed).
param([int]$Seconds = 30, [int]$Countdown = 30)
$order = if ((Get-Random -Maximum 2) -eq 0) { "flowscale", "lossless" } else { "lossless", "flowscale" }
$dir = "D:\flowscale-task4-evidence\phone-clips"; New-Item -ItemType Directory -Force $dir | Out-Null
"A=$($order[0]) B=$($order[1]) $(Get-Date -Format s)" | Out-File -Encoding utf8 "$dir\order.txt"
Start-Sleep $Countdown
& "$PSScriptRoot\ab_quality.ps1" -Rounds 1 -Seconds $Seconds -Order $order | Where-Object { $_ -notmatch "done$" }
"Segments finished (A first, then B)."
