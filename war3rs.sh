#!/usr/bin/env bash
# war3rs.ps1 的 macOS/Linux 等价入口：同款四命令，行为一一对应
#   test              → cargo test --workspace
#   build             → cargo build --workspace --release
#   package           → 拒绝出包（与 ps1 同理由：无经重新验收的独立游戏入口，见 docs/PROJECT.md P4）
#   package-milestone → 里程碑预览包＝跨相位客户端 game_client（2026-12-11 用户令
#                       由主菜单预览 menu_preview 改挂；PROJECT「里程碑打包」条款
#                       2026-11-12 定案；实现 docs/P4_PACK_RESEARCH.md §7 设计，
#                       与 ps1 行为一一对应：
#                       release 构建→产物 SHA-256→黑名单断言→自述清单→双跑可复现对比）
# 脚本职责仅限：切到仓库根、检查 cargo 在 PATH、原样转发 cargo 退出码。

set -uo pipefail
cd "$(dirname "$0")" || exit 1

if ! command -v cargo >/dev/null 2>&1; then
    echo 'cargo 不在 PATH' >&2
    exit 127
fi

case "${1:-}" in
    test)    exec cargo test --workspace ;;
    build)   exec cargo build --workspace --release ;;
    package)
        echo '尚无经 REA 与资源解析重新验收的独立游戏入口，不能生成游戏成品包。见 docs/PROJECT.md P4。' >&2
        exit 1
        ;;
    package-milestone)
        cargo build --release -p war3 --features "render fontraster win32" --bin game_client
        rc=$?
        if [ "$rc" -ne 0 ]; then
            echo "package-milestone: cargo build failed (exit=$rc)" >&2
            exit "$rc"
        fi
        # 产物路径随 cargo 实际 target 目录解析（与 ps1 同修，2026-11-25）：配置钉
        # target-dir 之后写死 target/release 会拷到旧产物并报假 REPRO match。
        if ! td=$(cargo metadata --format-version 1 --no-deps 2>/dev/null \
             | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p' | sed 's/\\\\/\\/g'); then
            echo 'package-milestone: cargo metadata failed' >&2
            exit 125
        fi
        if [ -z "$td" ]; then
            echo 'package-milestone: target_directory unresolved' >&2
            exit 125
        fi
        exe=''
        for cand in "$td/release/game_client.exe" "$td/release/game_client"; do
            if [ -f "$cand" ]; then exe="$cand"; break; fi
        done
        if [ -z "$exe" ]; then
            echo "package-milestone: artifact missing ($td/release/game_client[.exe])" >&2
            exit 1
        fi
        if command -v sha256sum >/dev/null 2>&1; then
            hash_tool=sha256sum
        elif command -v shasum >/dev/null 2>&1; then
            hash_tool=shasum
        else
            echo 'package-milestone: sha256sum/shasum not found' >&2
            exit 127
        fi
        hash_file() {
            if [ "$hash_tool" = sha256sum ]; then
                sha256sum "$1" | cut -d' ' -f1
            else
                shasum -a 256 "$1" | cut -d' ' -f1
            fi
        }
        hash=$(hash_file "$exe")
        if [ -z "$hash" ]; then
            echo 'package-milestone: hash computation failed' >&2
            exit 1
        fi
        commit=$(git rev-parse HEAD) || { echo 'package-milestone: git rev-parse HEAD failed' >&2; exit 1; }
        # 黑名单断言（§7③）：dist/ 内不得出现原版资产族——违反即失败退出，不静默剔除。
        violations=$(find dist -type f 2>/dev/null | while IFS= read -r f; do
            base=${f##*/}
            ext=$(printf '%s' "${base##*.}" | tr '[:upper:]' '[:lower:]')
            case "$ext" in
                mpq|w3x|w3m|w3g|blp|tga|dds|png|jpg|jpeg|mdx|mdl|wav|mp3) echo "$f" ;;
            esac
            case "$base" in
                War3.exe|Game.dll|Storm.dll) echo "$f" ;;
            esac
        done)
        if [ -n "$violations" ]; then
            printf 'package-milestone: blacklist violation: %s\n' $violations >&2
            exit 1
        fi
        # 自述清单（§7③）+可复现双跑对比（§7④）：双跑口径=同源码提交、同构建
        # 条件连续两跑（P4_PACK_RESEARCH §7④/消费注记1）。健康基准至少需要与
        # 当前提交同源的有效 SHA-256（64 位十六进制）；同提交但缺 sha256/非法值
        # 属损坏基准——明示拒绝并保留入场产物/清单字节，绝不输出 result=match。
        # 异提交=当前提交自己的首跑基准。候选校验通过前不触碰已发布产物，失配
        # 时旧产物+清单字节保持可核对（与 war3rs.ps1 同口径）。
        manifest_field() {
            grep -m1 "^$1=" "$2" 2>/dev/null | cut -d= -f2- | tr -d '\r' | sed 's/^[[:space:]]*//;s/[[:space:]]*$//'
        }
        manifest_dir=dist/game-client
        manifest_file="$manifest_dir/manifest.txt"
        published_exe="$manifest_dir/game_client.exe"
        prev=''
        prev_commit=''
        if [ -f "$manifest_file" ]; then
            prev=$(manifest_field sha256 "$manifest_file")
            prev_commit=$(manifest_field source-commit "$manifest_file")
        fi
        same_commit=0
        if [ -n "$prev_commit" ] && [ "$prev_commit" = "$commit" ]; then same_commit=1; fi
        if [ "$same_commit" -eq 1 ]; then
            if ! printf '%s' "$prev" | grep -Eq '^[0-9a-fA-F]{64}$'; then
                echo "package-milestone: damaged manifest baseline (source-commit=$commit, sha256='$prev' is missing or not a 64-hex SHA-256); published artifacts left untouched" >&2
                exit 1
            fi
            prev=$(printf '%s' "$prev" | tr '[:upper:]' '[:lower:]')
            if [ "$prev" != "$hash" ]; then
                echo "package-milestone: double-run hash mismatch previous=$prev current=$hash (source-commit=$commit); published artifacts left untouched" >&2
                exit 1
            fi
        fi
        mkdir -p "$manifest_dir"
        # 发布事务：先落暂存候选并核对暂存哈希，再备份旧产物，最后两步移动并回读
        # 校验。任一步失败都回滚到旧产物并响红，绝不留下「新候选+旧清单」伪成功产物。
        token="$$-$(date +%s 2>/dev/null || echo 0)"
        stage_exe="$manifest_dir/game_client.exe.stage.$token"
        stage_manifest="$manifest_dir/manifest.txt.stage.$token"
        bak_exe="$manifest_dir/game_client.exe.bak.$token"
        bak_manifest="$manifest_dir/manifest.txt.bak.$token"
        cleanup_pack() {
            rm -f "$stage_exe" "$stage_manifest" "$bak_exe" "$bak_manifest"
        }
        restore_pack() {
            # 只处理普通文件：目录不是本事务的产物，也避免误删他人目录。
            if [ -f "$bak_manifest" ]; then mv -f "$bak_manifest" "$manifest_file"; elif [ -f "$manifest_file" ]; then rm -f "$manifest_file"; fi
            if [ -f "$bak_exe" ]; then mv -f "$bak_exe" "$published_exe"; elif [ -f "$published_exe" ]; then rm -f "$published_exe"; fi
            cleanup_pack
        }
        fail_pack() {
            echo "package-milestone: publish failed: $1" >&2
            restore_pack
            exit 1
        }
        cp "$exe" "$stage_exe" || fail_pack "staging artifact copy failed"
        stage_hash=$(hash_file "$stage_exe")
        [ "$stage_hash" = "$hash" ] || fail_pack "staged candidate hash mismatch: $stage_hash != $hash"
        printf 'name=war3rs-game-client\nscope=跨相位客户端（菜单相位→装载→世界入口）·非成品（P4 成品走 package 入口）\nartifact=game_client.exe\nsha256=%s\nbuild-profile=release\nfeatures=render, fontraster, win32\nsource-commit=%s\n' \
            "$hash" "$commit" > "$stage_manifest" || fail_pack "staging manifest write failed"
        if [ -f "$published_exe" ]; then cp "$published_exe" "$bak_exe" || fail_pack "artifact backup failed"; fi
        if [ -f "$manifest_file" ]; then cp "$manifest_file" "$bak_manifest" || fail_pack "manifest backup failed"; fi
        mv -f "$stage_exe" "$published_exe" || fail_pack "artifact publish failed"
        mv -f "$stage_manifest" "$manifest_file" || fail_pack "manifest publish failed"
        # 发布后回读：清单须可解析、sha256 等于实际产物、来源提交一致。
        [ -f "$manifest_file" ] && [ -f "$published_exe" ] || fail_pack "published artifact or manifest missing"
        vhash=$(manifest_field sha256 "$manifest_file")
        vcommit=$(manifest_field source-commit "$manifest_file")
        actual=$(hash_file "$published_exe")
        vhash_lc=$(printf '%s' "$vhash" | tr '[:upper:]' '[:lower:]')
        if ! printf '%s' "$vhash" | grep -Eq '^[0-9a-fA-F]{64}$' || [ "$vhash_lc" != "$actual" ] || [ "$vcommit" != "$commit" ]; then
            fail_pack "published pair inconsistent: manifest=$vhash/$vcommit artifact=$actual/$commit"
        fi
        cleanup_pack
        if [ "$same_commit" -eq 1 ]; then
            echo "REPRO previous=$prev current=$hash result=match"
        else
            if [ -n "$prev_commit" ]; then echo "REPRO baseline-reset previous-commit=$prev_commit current-commit=$commit (new source baseline)"; fi
            echo "REPRO first-run sha256=$hash (run package-milestone again to verify reproducibility)"
        fi
        ;;
    *)
        echo "用法: $0 {test|build|package|package-milestone}" >&2
        exit 2
        ;;
esac
