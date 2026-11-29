param(
    [Parameter(Mandatory=$true)][string]$Prompt,
    [string]$QuestionsJson = "",
    [int]$MaxTokens = 900,
    [switch]$ForceLocal
)

$ErrorActionPreference = "Stop"
$scratchKey = "C:\Users\garvana\.gemini\antigravity\brain\43b60308-de5a-4932-877d-d00c49b52dd0\scratch\.openrouter_key"
$apiKey = $env:OPENROUTER_API_KEY
if (-not $apiKey) { $apiKey = [Environment]::GetEnvironmentVariable("OPENROUTER_API_KEY", "User") }
if (-not $apiKey -and (Test-Path $scratchKey)) { $apiKey = (Get-Content $scratchKey -Raw).Trim() }

if ($apiKey -and -not $ForceLocal) {
    $headers = @{
        "Authorization" = "Bearer $apiKey"
        "Content-Type"  = "application/json"
        "HTTP-Referer"  = "https://flowscale.local"
        "X-Title"       = "FlowScale Deep Audit"
    }

    $questions = if ($QuestionsJson) {
        $QuestionsJson | ConvertFrom-Json
    } else {
        @{
            proceed = @{
                type = "noul"
                instructions = "Evaluate whether the proposed architectural decision or bug fix is sound, minimal, and free of regressions."
            }
        }
    }

    $body = @{
        model     = "perplexity/pplx-decider-flash-v1.3:free"
        state     = $Prompt
        questions = $questions
    } | ConvertTo-Json -Depth 10

    try {
        $resp = Invoke-RestMethod -Uri "https://openrouter.ai/api/alpha/decisions" -Method Post -Headers $headers -Body $body -TimeoutSec 45
        Write-Host "[DecisionModel: OpenRouter perplexity/pplx-decider-flash-v1.3:free]"
        $resp | ConvertTo-Json -Depth 10
        exit 0
    } catch {
        $errDetail = if ($_.ErrorDetails.Message) { $_.ErrorDetails.Message } else { $_.Exception.Message }
        Write-Warning "OpenRouter Decisions API failed ($errDetail); falling back to local jevk5-9b."
    }
}

$llama = "D:\Deskpet1\bin\llama-cuda\llama-completion.exe"
$model = "D:\Deskpet1\models\jevk5-9b-v0.3.3-Q5_K_M.gguf"
if (-not (Test-Path $llama) -or -not (Test-Path $model)) {
    throw "Neither OpenRouter Decisions API nor local jevk5-9b model is available."
}
Write-Host "[DecisionModel: Local jevk5-9b-v0.3.3-Q5_K_M]"
$fullPrompt = "<|im_start|>system`nYou are a precise Rust, Win32, DXGI, D3D11, HLSL, and React engineering decision model. Be concise and exact.<|im_end|>`n<|im_start|>user`n$Prompt<|im_end|>`n<|im_start|>assistant`n"
$tmpPrompt = Join-Path $env:TEMP "flowscale_dm_prompt.txt"
Set-Content -Path $tmpPrompt -Value $fullPrompt -NoNewline -Encoding UTF8
$ErrorActionPreference = "Continue"
& $llama -m $model -f $tmpPrompt -n $MaxTokens -ngl 99 -c 4096 --temp 0.2 --no-display-prompt -no-cnv -st --simple-io 2>$null
exit $LASTEXITCODE
