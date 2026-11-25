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

    # 多窗并发防卡顿（2026-11-16 工程配置刀 B）：cargo 全链（rustc/link.exe/
    # 测试进程，优先级子进程继承）以 BelowNormal 运行——CPU 满载时前台/UI 让路。
    # E-0028 纪律不变：退出码经 $p.ExitCode 原样写回 $LASTEXITCODE，不吞错、
    # 不改退出码、不跳过任何失败。坑注：Start-Process -ArgumentList 不自动加
    # 引号，含空格实参（如 --features 的值）必须显式包引号（Quote-CargoArg）。
    function Quote-CargoArg([string]$Arg) {
        if ($Arg -match '\s') { return '"{0}"' -f $Arg } else { return $Arg }
    }
    function Invoke-Cargo {
        param([string[]]$CargoArgs)
        $p = Start-Process -FilePath $cargo.Source -ArgumentList ($CargoArgs | ForEach-Object { Quote-CargoArg $_ }) -NoNewWindow -PassThru
        if (-not $p) { Write-Error "Invoke-Cargo: 启动失败: $($cargo.Source)"; $script:LASTEXITCODE = 127; return }
        # PS 5.1 坑：-PassThru 不带 -Wait 时进程对象不保留句柄，退出后 ExitCode
        # 读出为空（实测吞掉 cargo 真实 101 变假绿 0）——启动后立刻摸 Handle 保住。
        $null = $p.Handle
        # 优先级设置与极快退出存在竞态，失败不影响成败判定（仅影响让路效果）。
        try { $p.PriorityClass = 'BelowNormal' } catch { }
        $p.WaitForExit()
        $rc = $p.ExitCode
        # E-0028 纪律：退出码不可读=响红（125），绝不静默当 0（假绿比失败更危险）。
        if ($rc -isnot [int]) { Write-Error "Invoke-Cargo: 退出码不可读: $($cargo.Source) $($CargoArgs -join ' ')"; $rc = 125 }
        $script:LASTEXITCODE = $rc
    }
    switch ($Command) {
        'test' { Invoke-Cargo @('test', '--workspace') }
        'build' { Invoke-Cargo @('build', '--workspace', '--release') }
        'package' {
            throw '尚无经 REA 与资源解析重新验收的独立游戏入口，不能生成游戏成品包。见 docs/PROJECT.md P4。'
        }
        'package-milestone' {
            # 主菜单预览包（PROJECT「里程碑打包」条款 2026-11-12 定案；实现
            # docs/P4_PACK_RESEARCH.md §7 设计）：产物=重建程序+自述清单，
            # 范围=主菜单预览·非成品。成败一律由 $LASTEXITCODE 判定（E-0028 纪律，
            # 不吞错、不改退出码、不跳过任何失败）。
            Invoke-Cargo @('build', '--release', '-p', 'war3', '--features', 'render fontraster win32', '--bin', 'menu_preview')
            if ($LASTEXITCODE -ne 0) { Write-Error "package-milestone: cargo build failed (exit=$LASTEXITCODE)"; exit $LASTEXITCODE }
            # 产物路径随 cargo 实际 target 目录解析（2026-11-25 修）：`.cargo/config.toml`
            # 钉 target-dir 之后，写死 target\release 会拷到旧产物并报假 REPRO match
            # （菜单台账第 42 轮）。cargo metadata 认 CARGO_TARGET_DIR 与配置，不写死目录名。
            # 临时切 UTF-8 解码，防非 ASCII 仓库路径被控制台代码页改坏。
            $prevEnc = [Console]::OutputEncoding
            try {
                [Console]::OutputEncoding = [Text.Encoding]::UTF8
                $meta = & $cargo.Source metadata --format-version 1 --no-deps
                $metaExit = $LASTEXITCODE
            } finally {
                [Console]::OutputEncoding = $prevEnc
            }
            if ($metaExit -ne 0 -or -not "$meta") { Write-Error "package-milestone: cargo metadata failed (exit=$metaExit)"; exit 125 }
            $targetDir = ($meta -join '') | ConvertFrom-Json | Select-Object -ExpandProperty target_directory
            if (-not "$targetDir") { Write-Error 'package-milestone: target_directory unresolved'; exit 125 }
            $exe = Join-Path $targetDir 'release\menu_preview.exe'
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
                'features=render, fontraster, win32'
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
