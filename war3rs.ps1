param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('test', 'build', 'package')]
    [string]$Command
)

# 原生调用纪律：PowerShell 5.1 会把 cargo 写往 stderr 的进度行包成 ErrorRecord，
# 在 $ErrorActionPreference='Stop' 下即终止脚本（cargo 的 Compiling/Finished 全走 stderr，
# 2026-11-10 E-0028 工具注记已报备）。故只在原生调用期间降为 'Continue'，
# 成败一律由 $LASTEXITCODE 判定：不吞错、不改退出码、不跳过任何失败。
$ErrorActionPreference = 'Continue'
Push-Location $PSScriptRoot
try {
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not $cargo) { Write-Error 'cargo 不在 PATH'; exit 127 }
    switch ($Command) {
        'test' { & $cargo.Source test --workspace }
        'build' { & $cargo.Source build --workspace --release }
        'package' {
            throw '尚无经 REA 与资源解析重新验收的独立游戏入口，不能生成游戏成品包。见 docs/PROJECT.md P4。'
        }
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
