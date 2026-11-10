param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('test', 'build', 'package')]
    [string]$Command
)

$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    switch ($Command) {
        'test' { & cargo test --workspace }
        'build' { & cargo build --workspace --release }
        'package' {
            throw '尚无经 REA 与资源解析重新验收的独立游戏入口，不能生成游戏成品包。见 docs/PROJECT.md P4。'
        }
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
