# collect.ps1 - package one capture batch for transfer back to the repo (K2).
#
# Runs on the REMOTE (execution) machine only. ASCII-only source on purpose:
# the batch root may contain non-ASCII characters, so nothing is hardcoded here.
#
# Usage:
#   .\collect.ps1 -Batch D:\caps\k2cal-20261113 -Out k2cal-20261113.zip
#
# Output:
#   <Batch>\MANIFEST.txt   sha256 + size per bundle.json (sorted, LF, UTF-8 no BOM)
#   <Out>                  zip of the whole batch dir (must not exist yet)
#   printed sha256 of the zip
#
# Refuses to overwrite MANIFEST.txt or the zip: a rerun means a stale batch.
# See README.md sections 5/6 for what to send back.

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Batch,
    [Parameter(Mandatory = $true)][string]$Out
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $Batch -PathType Container)) {
    throw "batch dir not found: $Batch"
}
$Batch = (Resolve-Path -LiteralPath $Batch).Path

$dirs = Get-ChildItem -LiteralPath $Batch -Directory | Sort-Object Name
if (-not $dirs) {
    throw "no run directories under: $Batch"
}

$lines = New-Object System.Collections.Generic.List[string]
$ok = 0
foreach ($d in $dirs) {
    $b = Join-Path $d.FullName 'bundle.json'
    if (-not (Test-Path -LiteralPath $b -PathType Leaf)) {
        Write-Warning "skip (no bundle.json): $($d.Name)"
        continue
    }
    $h = (Get-FileHash -LiteralPath $b -Algorithm SHA256).Hash.ToLowerInvariant()
    $len = (Get-Item -LiteralPath $b).Length
    $lines.Add(("{0}  {1}  {2} B" -f $h, $d.Name, $len))
    $ok++
}
if ($ok -eq 0) {
    throw "no bundle.json found under any run dir: $Batch"
}

$manifest = Join-Path $Batch 'MANIFEST.txt'
if (Test-Path -LiteralPath $manifest) {
    throw "MANIFEST.txt already exists (stale batch?): $manifest"
}
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($manifest, ($lines -join "`n") + "`n", $utf8)

$outFull = [System.IO.Path]::GetFullPath($Out)
if (Test-Path -LiteralPath $outFull) {
    throw "zip already exists, refusing to overwrite: $outFull"
}
Compress-Archive -LiteralPath (Join-Path $Batch '*') -DestinationPath $outFull -CompressionLevel Optimal

$zipHash = (Get-FileHash -LiteralPath $outFull -Algorithm SHA256).Hash.ToLowerInvariant()
$zipLen = (Get-Item -LiteralPath $outFull).Length

Write-Output "runs packaged : $ok"
Write-Output "manifest      : $manifest"
Write-Output "zip           : $outFull ($zipLen B)"
Write-Output "zip sha256    : $zipHash"
Write-Output "send back     : the zip + this sha256 + notes on any skipped/aborted run"
