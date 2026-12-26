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
            # 里程碑预览包＝跨相位客户端 game_client（2026-12-11 用户令：由主菜单
            # 预览 menu_preview 改挂，出包配方先例 .zcode/plans/pack-gameclient-20261211.md；
            # PROJECT「里程碑打包」条款 2026-11-12 定案；实现 docs/P4_PACK_RESEARCH.md
            # §7 设计）：产物=重建程序+自述清单，范围=跨相位客户端·非成品。
            # 使用说明.txt 属逐包手写叙事，本命令不触碰。
            # 成败一律由 $LASTEXITCODE 判定（E-0028 纪律，
            # 不吞错、不改退出码、不跳过任何失败）。
            Invoke-Cargo @('build', '--release', '-p', 'war3', '--features', 'render fontraster win32', '--bin', 'game_client')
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
            $exe = Join-Path $targetDir 'release\game_client.exe'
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
            # 自述清单（§7③）+可复现双跑对比（§7④）：双跑口径=同源码提交、
            # 同构建条件连续两跑（P4_PACK_RESEARCH §7④/消费注记1）。健康基准至少
            # 需要与当前提交同源的有效 SHA-256（64 位十六进制）；同提交但缺 sha256
            # 或非法值属损坏基准——明示拒绝并保留入场产物/清单字节，绝不输出
            # result=match。异提交=当前提交自己的首跑基准。候选校验通过前不触碰
            # 已发布产物（先校验、后发布；失配时上一跑产物+清单字节保持可核对）。
            $dist = Join-Path $PSScriptRoot 'dist\game-client'
            $manifest = Join-Path $dist 'manifest.txt'
            $publishedExe = Join-Path $dist 'game_client.exe'
            function Get-PackManifestField([string[]]$Lines, [string]$Key) {
                foreach ($line in $Lines) {
                    if ("$line" -like "$Key=*") { return "$line".Substring($Key.Length + 1).Trim() }
                }
                return ''
            }
            $prevHash = ''
            $prevCommit = ''
            if (Test-Path -LiteralPath $manifest -PathType Leaf) {
                $prevLines = @(Get-Content -LiteralPath $manifest)
                $prevHash = Get-PackManifestField $prevLines 'sha256'
                $prevCommit = Get-PackManifestField $prevLines 'source-commit'
            }
            $sameCommit = ($prevCommit -and "$prevCommit" -eq $commit)
            if ($sameCommit) {
                if ($prevHash -notmatch '^[0-9a-fA-F]{64}$') {
                    Write-Error "package-milestone: damaged manifest baseline (source-commit=$commit, sha256='$prevHash' is missing or not a 64-hex SHA-256); published artifacts left untouched"
                    exit 1
                }
                $prevHash = $prevHash.ToLowerInvariant()
                if ($prevHash -ne $hash) {
                    Write-Error "package-milestone: double-run hash mismatch previous=$prevHash current=$hash (source-commit=$commit); published artifacts left untouched"
                    exit 1
                }
            }
            New-Item -ItemType Directory -Force -Path $dist | Out-Null
            # 发布事务：先落暂存候选并核对暂存哈希，再备份旧产物，最后两步移动并
            # 回读校验。任一步失败都回滚到旧产物并响红，绝不留下「新候选+旧清单」
            # 的伪成功产物。
            $token = [guid]::NewGuid().ToString('N')
            $stageExe = Join-Path $dist ("game_client.exe.stage." + $token)
            $stageManifest = Join-Path $dist ("manifest.txt.stage." + $token)
            $bakExe = Join-Path $dist ("game_client.exe.bak." + $token)
            $bakManifest = Join-Path $dist ("manifest.txt.bak." + $token)
            function Remove-PackFile([string]$Path) {
                # 只删普通文件：目录不是本事务的产物，交给其创建方处理。
                if (Test-Path -LiteralPath $Path -PathType Leaf) {
                    try { Remove-Item -LiteralPath $Path -Force -ErrorAction Stop } catch { }
                }
            }
            function Restore-PackFile([string]$Published, [string]$Backup) {
                # 回滚逐步隔离：任一步失败不影响其余步骤（绝不半途放弃回滚）。
                try {
                    if (Test-Path -LiteralPath $Backup -PathType Leaf) {
                        Move-Item -LiteralPath $Backup -Destination $Published -Force -ErrorAction Stop
                    }
                    else {
                        Remove-PackFile $Published
                    }
                } catch { }
            }
            try {
                Copy-Item -LiteralPath $exe -Destination $stageExe -Force -ErrorAction Stop
                $stageHash = (Get-FileHash -LiteralPath $stageExe -Algorithm SHA256).Hash.ToLowerInvariant()
                if ($stageHash -ne $hash) { throw "staged candidate hash mismatch: $stageHash != $hash" }
                $lines = @(
                    'name=war3rs-game-client'
                    'scope=跨相位客户端（菜单相位→装载→世界入口）·非成品（P4 成品走 package 入口）'
                    'artifact=game_client.exe'
                    "sha256=$hash"
                    'build-profile=release'
                    'features=render, fontraster, win32'
                    "source-commit=$commit"
                )
                Set-Content -LiteralPath $stageManifest -Value $lines -Encoding UTF8 -ErrorAction Stop
                if (Test-Path -LiteralPath $publishedExe -PathType Leaf) {
                    Copy-Item -LiteralPath $publishedExe -Destination $bakExe -Force -ErrorAction Stop
                }
                if (Test-Path -LiteralPath $manifest -PathType Leaf) {
                    Copy-Item -LiteralPath $manifest -Destination $bakManifest -Force -ErrorAction Stop
                }
                Move-Item -LiteralPath $stageExe -Destination $publishedExe -Force -ErrorAction Stop
                Move-Item -LiteralPath $stageManifest -Destination $manifest -Force -ErrorAction Stop
                # 发布后回读：清单须可解析、sha256 等于实际产物、来源提交一致。
                if (-not (Test-Path -LiteralPath $manifest -PathType Leaf) -or
                    -not (Test-Path -LiteralPath $publishedExe -PathType Leaf)) {
                    throw 'published artifact or manifest missing'
                }
                $verifyHash = $null
                $verifyCommit = $null
                foreach ($line in Get-Content -LiteralPath $manifest -ErrorAction Stop) {
                    if ("$line" -like 'sha256=*') { $verifyHash = "$line".Substring(7).Trim() }
                    elseif ("$line" -like 'source-commit=*') { $verifyCommit = "$line".Substring(14).Trim() }
                }
                $actualHash = (Get-FileHash -LiteralPath $publishedExe -Algorithm SHA256).Hash.ToLowerInvariant()
                if ($verifyHash -notmatch '^[0-9a-fA-F]{64}$' -or
                    $verifyHash.ToLowerInvariant() -ne $actualHash -or $verifyCommit -ne $commit) {
                    throw "published pair inconsistent: manifest=$verifyHash/$verifyCommit artifact=$actualHash/$commit"
                }
            }
            catch {
                Restore-PackFile $manifest $bakManifest
                Restore-PackFile $publishedExe $bakExe
                Remove-PackFile $stageExe
                Remove-PackFile $stageManifest
                Remove-PackFile $bakManifest
                Remove-PackFile $bakExe
                Write-Error "package-milestone: publish failed: $_"
                exit 1
            }
            Remove-PackFile $bakExe
            Remove-PackFile $bakManifest
            if ($sameCommit) {
                Write-Output "REPRO previous=$prevHash current=$hash result=match"
            }
            else {
                if ($prevCommit) { Write-Output "REPRO baseline-reset previous-commit=$prevCommit current-commit=$commit (new source baseline)" }
                Write-Output "REPRO first-run sha256=$hash (run package-milestone again to verify reproducibility)"
            }
        }
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
