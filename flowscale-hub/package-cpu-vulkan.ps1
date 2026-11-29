param(
    [Parameter(Mandatory=$true)][string]$Source,
    [Parameter(Mandatory=$true)][string]$RuntimeDll,
    [string]$Destination = (Join-Path (Split-Path $PSScriptRoot -Parent) 'dist\FlowScale')
)
$ErrorActionPreference = 'Stop'
$expectedRevision = '708e9e77773860bbb2ad9bb2d61b451de4b84e31'
$Source = (Resolve-Path -LiteralPath $Source).Path
$RuntimeDll = (Resolve-Path -LiteralPath $RuntimeDll).Path
$revision = (& git -C $Source rev-parse HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or $revision -ne $expectedRevision) {
    throw "SwiftShader source must be pinned to $expectedRevision"
}
$repo = Split-Path $PSScriptRoot -Parent
$exe = Join-Path $repo 'target\release\flowscale.exe'
if (!(Test-Path -LiteralPath $exe)) { throw 'Build the workspace release first' }
$runtime = Join-Path $Destination 'runtime\cpu-vulkan'
[void][IO.Directory]::CreateDirectory($runtime)
Copy-Item -LiteralPath $exe -Destination (Join-Path $Destination 'flowscale.exe') -Force
Copy-Item -LiteralPath $RuntimeDll -Destination (Join-Path $runtime 'vk_swiftshader.dll') -Force
Copy-Item -LiteralPath (Join-Path $Source 'LICENSE.txt') -Destination (Join-Path $runtime 'LICENSE-SwiftShader.txt') -Force
Get-ChildItem -LiteralPath $Source -Recurse -File | Where-Object {
    $_.Name -match '^(LICENSE|COPYING|NOTICE)(\.|$|-)' -and $_.FullName -notmatch '\\.git\\'
} | ForEach-Object {
    $relative = $_.FullName.Substring($Source.Length + 1)
    $output = Join-Path (Join-Path $runtime 'notices') $relative
    [void][IO.Directory]::CreateDirectory((Split-Path $output))
    Copy-Item -LiteralPath $_.FullName -Destination $output -Force
}
@{
    source = 'https://swiftshader.googlesource.com/SwiftShader'
    revision = $revision
    backend = 'Subzero'
    sha256 = (Get-FileHash -LiteralPath (Join-Path $runtime 'vk_swiftshader.dll')).Hash
    executable_sha256 = (Get-FileHash -LiteralPath (Join-Path $Destination 'flowscale.exe')).Hash
} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $runtime 'manifest.json') -Encoding UTF8
if ((Get-FileHash -LiteralPath $RuntimeDll).Hash -ne (Get-FileHash -LiteralPath (Join-Path $runtime 'vk_swiftshader.dll')).Hash) {
    throw 'Packaged CPU runtime checksum mismatch'
}
Write-Output "Packaged FlowScale and CPU Vulkan runtime in $Destination"
