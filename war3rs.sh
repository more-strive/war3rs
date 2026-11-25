#!/usr/bin/env bash
# war3rs.ps1 的 macOS/Linux 等价入口：同款四命令，行为一一对应
#   test              → cargo test --workspace
#   build             → cargo build --workspace --release
#   package           → 拒绝出包（与 ps1 同理由：无经重新验收的独立游戏入口，见 docs/PROJECT.md P4）
#   package-milestone → 主菜单预览包（PROJECT「里程碑打包」条款 2026-11-12 定案；
#                       实现 docs/P4_PACK_RESEARCH.md §7 设计，与 ps1 行为一一对应：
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
        cargo build --release -p war3 --features "render fontraster win32" --bin menu_preview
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
        for cand in "$td/release/menu_preview.exe" "$td/release/menu_preview"; do
            if [ -f "$cand" ]; then exe="$cand"; break; fi
        done
        if [ -z "$exe" ]; then
            echo "package-milestone: artifact missing ($td/release/menu_preview[.exe])" >&2
            exit 1
        fi
        if command -v sha256sum >/dev/null 2>&1; then
            hash=$(sha256sum "$exe" | cut -d' ' -f1)
        elif command -v shasum >/dev/null 2>&1; then
            hash=$(shasum -a 256 "$exe" | cut -d' ' -f1)
        else
            echo 'package-milestone: sha256sum/shasum not found' >&2
            exit 127
        fi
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
        # 自述清单（§7③）+可复现双跑对比（§7④）：先读上一跑哈希，再落新产物。
        mkdir -p dist/menu-preview
        prev=''
        if [ -f dist/menu-preview/manifest.txt ]; then
            prev=$(grep '^sha256=' dist/menu-preview/manifest.txt | head -n 1 | cut -d= -f2)
        fi
        cp "$exe" dist/menu-preview/menu_preview.exe
        printf 'name=war3rs-menu-preview\nscope=主菜单预览·非成品（P4 成品走 package 入口）\nartifact=menu_preview.exe\nsha256=%s\nbuild-profile=release\nfeatures=render, fontraster\nsource-commit=%s\n' \
            "$hash" "$commit" > dist/menu-preview/manifest.txt
        if [ -n "$prev" ]; then
            if [ "$prev" = "$hash" ]; then
                echo "REPRO previous=$prev current=$hash result=match"
            else
                echo "package-milestone: double-run hash mismatch previous=$prev current=$hash" >&2
                exit 1
            fi
        else
            echo "REPRO first-run sha256=$hash (run package-milestone again to verify reproducibility)"
        fi
        ;;
    *)
        echo "用法: $0 {test|build|package|package-milestone}" >&2
        exit 2
        ;;
esac
