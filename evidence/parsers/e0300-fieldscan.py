#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-fieldscan.py — 查库工具（零桥只读）：对 evidence/raw 在档伪码按地址带做
「结构偏移写方」扫描（结构偏移没有 xref，只能扫伪码）。

版本: v1 2026-11-23（E-0300 增补三取证窗）
用法:
  python -I e0300-fieldscan.py <band_lo> <band_hi> <disp_hex> [...]
    例: python -I e0300-fieldscan.py 0x6f710000 0x6f760000 0x4c 0x4d
  只报告「写」形态（= / |= / &= / ^=），读形态不报；同一函数同一形态只报一次。
  局限: Ghidra 伪码对 EBP 相对局部同样渲染成 +0xNN，命中后须看 asm 区分栈局部与结构字段。
"""
import importlib.util
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("e0300_rawindex", HERE / "e0300-rawindex.py")
ri = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ri)

WRITE_RE = re.compile(
    r"\*\((ushort|short|byte|undefined1|uint|int|undefined4|undefined2|word|dword|char) \*\)"
    r"\(([^;\n]*?\+ (0x[0-9a-f]+))\)(\s*\|=?|\s*&=?|\s*\^=?|\s*=)"
)


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    lo, hi = int(sys.argv[1], 16), int(sys.argv[2], 16)
    disps = {int(d, 16) for d in sys.argv[3:]}
    ri.scan()
    seen = set()
    rows = []
    for a, es in ri.INDEX.items():
        try:
            v = int(a, 16)
        except ValueError:
            continue
        if not (lo <= v < hi):
            continue
        ps = [e for e in es if e["kind"] == "pseudo"]
        if not ps:
            continue
        try:
            body = ri.load_body(a, max(ps, key=lambda e: e["size"]))
        except Exception:
            continue
        for m in WRITE_RE.finditer(body):
            if int(m.group(3), 16) not in disps:
                continue
            op = m.group(4).strip()
            if op.startswith("="):
                op = "="
            key = (a, m.group(1), m.group(3), op)
            if key in seen:
                continue
            seen.add(key)
            ctx = body[max(0, m.start() - 50):m.end() + 45].replace("\n", " ")
            rows.append((a, m.group(1), m.group(3), op, ctx))
    for r in sorted(rows):
        print(f"{r[0]} {r[1]} +{r[2]} {r[3]} | {r[4][:140]}")
    print(f"total {len(rows)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
