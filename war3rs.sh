#!/usr/bin/env bash
# war3rs.ps1 的 macOS/Linux 等价入口：同款三命令，行为一一对应
#   test    → cargo test --workspace
#   build   → cargo build --workspace --release
#   package → 拒绝出包（与 ps1 同理由：无经重新验收的独立游戏入口，见 docs/PROJECT.md P4）
# 脚本职责仅限：切到仓库根、检查 cargo 在 PATH、原样转发 cargo 退出码（exec）。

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
    *)
        echo "用法: $0 {test|build|package}" >&2
        exit 2
        ;;
esac
