param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('test', 'build', 'package', 'package-milestone')]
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
        'package-milestone' {
            # 主菜单预览包（PROJECT「里程碑打包」条款 2026-11-12 定案；实现
            # docs/P4_PACK_RESEARCH.md §7 设计）：产物=重建程序+自述清单，
            # 范围=主菜单预览·非成品。成败一律由 $LASTEXITCODE 判定（E-0028 纪律，
            # 不吞错、不改退出码、不跳过任何失败）。
            & $cargo.Source build --release -p war3 --features "render fontraster" --bin menu_preview
            if ($LASTEXITCODE -ne 0) { Write-Error "package-milestone: cargo build failed (exit=$LASTEXITCODE)"; exit $LASTEXITCODE }
            $exe = Join-Path $PSScriptRoot 'target\release\menu_preview.exe'
            if (-not (Test-Path -LiteralPath $exe)) { Write-Error "package-milestone: artifact missing: $exe"; exit 1 }
            $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
            if (-not $hash) { Write-Error 'package-milestone: hash computation failed'; exit 1 }
            $commit = & git rev-parse HEAD
            if ($LASTEXITCODE -ne 0 -or -not "$commit") { Write-Error "package-milestone: git rev-parse HEAD failed (exit=$LASTEXITCODE)"; exit 1 }
            $commit = "$commit".Trim()
            # 黑名单断言（§7③）：dist/ 内不得出现原版资产族——违反即失败退出，
            # 不静默剔除（贴图/模型/音频/地图后缀族+原版三二进制名）。
            $distRoot = Join-Path $PSScriptRoot 'dist'
            $badExt = '.mpq','.w3x','.w3m','.w3g','.blp','.tga','.dds','.png','.jpg','.jpeg','.mdx','.mdl','.wav','.mp3'
            $badName = 'War3.exe','Game.dll','Storm.dll'
            if (Test-Path -LiteralPath $distRoot) {
                $violations = @()
                foreach ($f in Get-ChildItem -LiteralPath $distRoot -Recurse -File) {
                    if ($badExt -contains $f.Extension.ToLowerInvariant() -or $badName -contains $f.Name) { $violations += $f.FullName }
                }
                if ($violations.Count -gt 0) {
                    foreach ($v in $violations) { Write-Error "package-milestone: blacklist violation: $v" }
                    exit 1
                }
            }
            # 自述清单（§7③）+可复现双跑对比（§7④）：先读上一跑哈希，再落新产物。
            $dist = Join-Path $PSScriptRoot 'dist\menu-preview'
            New-Item -ItemType Directory -Force -Path $dist | Out-Null
            $manifest = Join-Path $dist 'manifest.txt'
            $prevHash = $null
            if (Test-Path -LiteralPath $manifest) {
                foreach ($line in Get-Content -LiteralPath $manifest) {
                    if ("$line" -like 'sha256=*') { $prevHash = "$line".Substring(7).Trim() }
                }
            }
            Copy-Item -LiteralPath $exe -Destination (Join-Path $dist 'menu_preview.exe') -Force
            $lines = @(
                'name=war3rs-menu-preview'
                'scope=主菜单预览·非成品（P4 成品走 package 入口）'
                'artifact=menu_preview.exe'
                "sha256=$hash"
                'build-profile=release'
                'features=render, fontraster'
                "source-commit=$commit"
            )
            Set-Content -LiteralPath $manifest -Value $lines -Encoding UTF8
            if ($prevHash) {
                if ($prevHash -eq $hash) {
                    Write-Output "REPRO previous=$prevHash current=$hash result=match"
                }
                else {
                    Write-Error "package-milestone: double-run hash mismatch previous=$prevHash current=$hash"
                    exit 1
                }
            }
            else {
                Write-Output "REPRO first-run sha256=$hash (run package-milestone again to verify reproducibility)"
            }
        }
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
