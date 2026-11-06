#!/usr/bin/env bash
# 从私有 Release（testdata-v1）拉齐本地 testdata/ 语料并按清单校验 sha256。
#
# 前置（一次性）：
#   macOS:   brew install gh && gh auth login
#   Windows: winget install GitHub.cli && gh auth login
# 用法：仓库根目录执行  bash scripts/fetch-testdata.sh
# 幂等：已存在且校验通过的文件自动跳过；中断后重跑即断点续拉。
set -euo pipefail

REPO=more-strive/war3rs
RELEASE=testdata-v1
ROOT=$(cd "$(dirname "$0")/.." && pwd)
TD="$ROOT/testdata"
MANIFEST="$ROOT/scripts/testdata-manifest.sha256"

command -v gh >/dev/null 2>&1 || { echo "缺 gh 命令，先安装并登录（见文件头注释）"; exit 1; }
gh auth status >/dev/null 2>&1 || { echo "gh 未登录，先 gh auth login"; exit 1; }

# macOS 无 sha256sum 时退到自带的 shasum
sum256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

mkdir -p "$TD/WarcraftIIIFrozenThrone"

fetched=0 skipped=0
while read -r hash path; do
  case "$hash" in '' | '#'*) continue ;; esac
  if [ -f "$TD/$path" ] && [ "$(sum256 "$TD/$path")" = "$hash" ]; then
    echo "✔ 已就绪（跳过）：$path"
    skipped=$((skipped + 1))
    continue
  fi
  # GitHub 资产名不吃空格（上传/改名均被归一为点号），资产名 = 本地名空格换点
  asset=$(basename "$path" | tr ' ' '.')
  dir="$TD/$(dirname "$path")"
  mkdir -p "$dir"
  echo "↓ 拉取 $asset → $path ..."
  gh release download "$RELEASE" --repo "$REPO" --pattern "$asset" --dir "$dir" --clobber
  # gh 按资产名落盘；本地名带空格时归位（-f 顺带清掉残留旧文件）
  if [ "$dir/$asset" != "$TD/$path" ]; then mv -f "$dir/$asset" "$TD/$path"; fi
  [ "$(sum256 "$TD/$path")" = "$hash" ] || { echo "✘ 校验失败：$path"; exit 1; }
  echo "✔ 校验通过：$path"
  fetched=$((fetched + 1))
done < "$MANIFEST"

echo "完成：新拉 $fetched 个，跳过 $skipped 个。"
