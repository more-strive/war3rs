# probe_e279_unit_slk.py v1 — E-0279 单位音效 SoundInfo SLK 形态探针（零桥，纯语料）
#
# 面向：UI\SoundInfo\UnitAckSounds.slk（War3Patch.mpq 胜出档，383604B，
# sha256 1b9c0d2c…，E-0130 主清单行）——引擎内表 0x6f988698 指针数组/
# CSoundManagerI.cpp（E-0279 raw）指向的数据源。产出：
#   [A] 文件头 30 行原样（SLK 文法形态）
#   [B] Peasant 锚行（PeasantDeath/What/Pissed 等单位音效标签→文件映射形态）
#   [C] 列首行（表头）+ 行数计数
# 确定性输出（无时间戳）；双跑同 sha256。
#
# 用法: python -I probe_e279_unit_slk.py [语料目录] [输出]

import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch  # 单档视图+read_file 镜像（E-0130）

TARGET = b"UI\\SoundInfo\\UnitAckSounds.slk"


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
        "..", "..", "testdata", "WarcraftIIIFrozenThrone")
    out_path = sys.argv[2] if len(sys.argv) > 2 else "e279-unit-slk.txt"
    arch = Arch("War3Patch.mpq", 8, os.path.join(root, "War3Patch.mpq"))
    data, err = arch.read_file(TARGET)
    lines = []
    lines.append("file=%s bytes=%d sha256=%s err=%s" % (
        TARGET.decode(), -1 if data is None else len(data),
        hashlib.sha256(data).hexdigest() if data is not None else "-", err))
    if data is None:
        write(out_path, lines)
        return
    text = data.decode("latin-1")
    rows = text.split("\n")
    # [A] 头 30 行
    lines.append("[A] head-30")
    lines.extend(rows[:30])
    # [B] Peasant 锚行
    lines.append("[B] peasant-rows")
    for i, r in enumerate(rows):
        if "easant" in r and ("Death" in r or "What" in r or "Pissed" in r or "Yes" in r or "Ready" in r or "Warcry" in r):
            lines.append("line %d: %s" % (i, r.rstrip("\r")))
    # [C] 计数与表头
    lines.append("[C] counts rows=%d" % len(rows))
    for r in rows[:6]:
        if r.startswith("C;X1"):
            lines.append("header: %s" % r.rstrip("\r"))
            break
    # [D] Flags 列值普查（X9，表头行除外）+ 单变体行计数
    import collections
    flags = collections.Counter()
    single = 0
    multi = 0
    for r in rows:
        if r.startswith("C;X9;") and not r.startswith("C;X9;Y1;"):
            v = r.split('K"', 1)[1].rstrip('"\r\n') if 'K"' in r else r
            flags[v] += 1
        if r.startswith("C;X2;") and 'K"' in r and not r.startswith("C;X2;Y1"):
            n = r.split('K"', 1)[1].rstrip('"\r\n').count(",") + 1
            if n == 1:
                single += 1
            else:
                multi += 1
    lines.append("[D] flags-census")
    for v, c in flags.most_common():
        lines.append("  %d %r" % (c, v))
    lines.append("variant-count single=%d multi=%d" % (single, multi))
    write(out_path, lines)


def write(path, lines):
    body = "\n".join(lines) + "\n"
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print("wrote %s sha256=%s" % (path, hashlib.sha256(body.encode()).hexdigest()))


if __name__ == "__main__":
    main()
