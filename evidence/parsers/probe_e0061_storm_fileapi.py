#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0061 附：Storm 281/280 内部体本地零桥解码（E-0058 未决①收口）。

目标：Storm.dll 内部 0x150226b0（序号 281 前向器的真身，七参+前置 0）
与 0x1502be40（序号 280 的释放内部体，(h, 0x15043788, 0x1404, 0)）。
两函数预期为文件系统/句柄族（0x22xxx 区邻近 E-0044/E-0048 档案链）。

零桥纪律：不投共享队列。复用 probe_e0058_storm_ordinals 的基建
（Pe/iat_names/decode_union——import 即得，其模块级补丁幂等）。
cfg 走查 + IAT 注解；大函数线性兜底（cfg 断于间接跳转时）。

输出：evidence/summaries/e0061-storm-fileapi.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
import probe_e0058_storm_ordinals as e58                 # noqa: E402  (iat_names + decode_union 已挂)

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
import probe_e0038_storm_registry as p                   # noqa: E402  (cfg；decode_one 已被 e58 替换)

OUT = []
FAIL = []
CHECKS = [0]


def check(cond, msg):
    CHECKS[0] += 1
    if not cond:
        FAIL.append(msg)
        OUT.append("  [FAIL] %s" % msg)


def emit(s=""):
    OUT.append(s)


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    storm = Pe(CORPUS / "Storm.dll")
    sha = hashlib.sha256(storm.data).hexdigest()
    emit("# E-0061 附：Storm 281/280 内部体（零桥）")
    emit("# probe_e0061_storm_fileapi.py v1，确定性重生成，无时间戳。")
    emit("")
    check(sha == STORM_SHA, "Storm.dll sha256 不符")
    name, vaddr, span, raddr, rsize = storm.sections[0]
    blob = storm.data[raddr:raddr + rsize]
    sv = storm.image_base + vaddr
    B = storm.image_base
    IAT = e58.iat_names(storm)
    emit("  身份 OK；.text rva=0x%x+0x%x；导入 IAT %d 项" % (vaddr, span, len(IAT)))

    rva_dd, _sz = storm.dir(0)
    o = storm.off(rva_dd)
    _fl, _td, _mj, _mn, _nr, base_ord, nfunc, _nname, afunc, _an, _ao = \
        struct.unpack_from("<IIHHIIIIIII", storm.data, o)
    funcs = []
    for i in range(nfunc):
        frva = struct.unpack_from("<I", storm.data, storm.off(afunc) + 4 * i)[0]
        if frva:
            funcs.append(frva)
    sorted_rvas = sorted(funcs)

    for label, rva in (("281 内部体", 0x226B0), ("280 内部体", 0x2BE40)):
        succs = [r for r in sorted_rvas if r > rva][:3] or [rva + 0x800]
        emit("## %s @ RVA 0x%x" % (label, rva))
        best = None
        for nxt in succs:
            end = min(nxt, rva + 0x4000)
            d = p.cfg(blob, sv, B + rva, B + end, limit=2500)
            rows = sorted(d)
            best = (d, rows, end)
            if rows and any(d[va][1] in ("ret", "jmp") for va in rows[-4:]):
                break
        d, rows, end = best
        emit("  cfg 窗 0x%x..0x%x，指令 %d" % (rva, end, len(rows)))
        for va in rows:
            raw, m, a = d[va]
            extra = ""
            if m == "call" and a.startswith("[0x"):
                t = int(a[1:-1], 16)
                if t in IAT:
                    extra = "  ; IAT→%s" % IAT[t]
            emit("  %06x  %-18s %-8s %s%s" % (va - B, raw, m, a, extra))
        calls = {}
        for va in rows:
            raw, m, a = d[va]
            if m == "call":
                calls[a] = calls.get(a, 0) + 1
        emit("  -- 调用面：%s" % (" ".join("%s×%d" % kv for kv in sorted(calls.items())) or "（零）"))
        check(bool(rows), "%s 解码为空" % label)
        emit("")

    # 0x15043788 串（280 的第二实参）
    o2 = storm.off(0x43788)
    s = storm.data[o2:storm.data.index(b"\x00", o2)]
    emit("  0x15043788 串 = %r（%dB）" % (s.decode("latin1"), len(s)))
    check(len(s) > 0, "0x15043788 空串")

    emit("")
    emit("## 复现")
    emit("  python evidence/parsers/probe_e0061_storm_fileapi.py"
         " > evidence/summaries/e0061-storm-fileapi.txt")
    emit("")


if __name__ == "__main__":
    main()
    text = "\n".join(OUT) + "\n"
    if FAIL:
        text += "# FAIL %d 项（见 [FAIL] 行），断言共 %d 项\n" % (len(FAIL), CHECKS[0])
    else:
        text += "# 断言 %d/%d 全部通过\n" % (CHECKS[0], CHECKS[0])
    sys.stdout.write(text)
    sys.exit(1 if FAIL else 0)
