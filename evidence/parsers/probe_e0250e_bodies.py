# probe_e0250e_bodies.py -- 零桥「函数体/vtable/字段写站」转录（v1，2026-11-26 B1 取证窗，E-0250 增补四）
#   复用 probe_e0250e_cells.py 的 PE/导入/定界/函数范围代码（importlib 同目录加载），提供：
#     --dump VA...        函数体线性转录到函数末（规则同 probe_e0250e_cells.func_range），call/jmp 目标注解
#     --vt LO HI          [LO,HI) 当作 dword 表逐项列出：值、是否 .text 指针、MSVC RTTI 完整对象定位器
#                         （vftable−4 → COL{sig,offset,cdOffset,pTypeDescriptor,pClassDescriptor} → 类型名串）
#     --vtslots LO HI BLO BHI  [LO,HI) 内所有指向 [BLO,BHI) 的 dword，按「连续 .text 指针段」归并为
#                         vtable 候选并解析 COL 类名
#     --fieldscan LO HI D...        [LO,HI) 内每个函数里「内存写操作数位移∈{D}」的站点（基址寄存器、无变址）
#     --fieldscan-any LO HI D...    同上但不限写态（读+写），每站标 R/W
#     --vcall SLOT                  全 .text 字节级枚举 call/jmp dword ptr [reg+SLOT]（modrm mod=10）
#     --words VA N                  自 VA 起 N 个 dword（按节映射；附 IEEE f32 解释仅供参考）
#     --same REF VA...              归一化同构比对（REF 与各 VA：地址→相对偏移、跳转→相对偏移、绝对立即数→ABS）
#     --band LO HI                  整带线性转录（fn=函数入口标注）
#   只读盘面文件；不碰共享桥；不启动/不 attach 任何进程。输出确定性。
# 用法：python -I probe_e0250e_bodies.py <Game.dll> --dump 0xVA [0xVA ...] [--vt LO HI]
#          [--vtslots LO HI BLO BHI] [--fieldscan LO HI 0xD [0xD ...]] [--fieldscan-any LO HI 0xD ...]
#          [--vcall 0xSLOT] [--words 0xVA N] [--same 0xREF 0xVA ...] [--band 0xLO 0xHI]
import importlib.util
import re
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_MEM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")  # LF 输出：重定向产物的哈希跨机一致

_spec = importlib.util.spec_from_file_location("cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)


def rtti(img, vft):
    """vft 处若是 MSVC vftable（vft−4 指向完整对象定位器），返回 COL 摘要与类型名；否则返回 None。
    COL（x86）：+0 signature(0) +4 offset +8 cdOffset +0xC pTypeDescriptor +0x10 pClassHierarchyDescriptor；
    TypeDescriptor：+0 vftable +4 spare +8 名串内联（.?AV…@@，以 NUL 结尾）。"""
    if img.va2off(vft - 4) is None:
        return None
    prev = img.words(vft - 4, 1)[0]
    if img.va2off(prev) is None:
        return None
    sig, off, cd, ptd, pcd = img.words(prev, 5)
    if sig != 0 or img.va2off(ptd) is None or img.va2off(ptd + 8) is None:
        return None
    o = img.va2off(ptd + 8)
    name = img.data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    if not name.startswith(".?A"):
        return None
    return {"col": prev, "offset": off, "cd": cd, "td": ptd, "chd": pcd, "name": name}


def looks_fn(img, va):
    """va 像 x86 函数入口：在 .text 内、偶地址，且（是 E8 直接调用目标集合里的地址，或其前一字节是
    INT3/RET 填充）。用于把 vtable 段与紧跟其后的类名字串分开——名串字节会落进 .text 地址范围，
    单看「值在 .text 内」会把它误当成末尾一槽。纯虚函数（从不被直接 call）靠前一字节判据。"""
    if not img.in_text(va) or (va & 1):
        return False
    o = img.va2off(va)
    if o is None:
        return False
    return va in img.call_targets or img.data[o - 1] in (0xCC, 0xC3)


def main():
    args = sys.argv[2:]
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    img = C.Img(sys.argv[1])
    W = print
    W("probe_e0250e_bodies v1（零桥 capstone %s；只读盘面文件；定界/函数范围同 probe_e0250e_cells）" % capstone.__version__)
    W("Game.dll sha256 %s" % img.sha256)
    i = 0
    while i < len(args):
        a = args[i]
        if a == "--dump":
            i += 1
            while i < len(args) and args[i].startswith("0x"):
                va = int(args[i], 16)
                i += 1
                end = img.off2va(img.func_end_off(va))
                W("\n==== 函数体 0x%08x..0x%08x ====" % (va, end))
                n = 0
                for g in img.iter_func(va, 20000, detail=False):
                    if g.address >= end:
                        break
                    note = ""
                    if g.mnemonic in ("call", "jmp"):
                        note = "   ; →%s" % img.call_target(g)
                    imm = ""
                    if g.mnemonic == "mov" and g.op_str.startswith("dword ptr [") and ", 0x" in g.op_str:
                        v = int(g.op_str.split(", 0x")[1], 16)
                        r = rtti(img, v)
                        if r:
                            imm = "   ; vftable %s" % r["name"]
                    W("0x%08x: %-6s %s%s%s" % (g.address, g.mnemonic, g.op_str, note, imm))
                    n += 1
                W("-- %d 条" % n)
        elif a == "--vt":
            lo, hi = int(args[i + 1], 16), int(args[i + 2], 16)
            i += 3
            W("\n==== dword 表 [0x%08x,0x%08x) ====" % (lo, hi))
            for v in range(lo, hi, 4):
                w = img.words(v, 1)[0]
                kind = ".text" if img.in_text(w) else ("非 .text" if w else "NULL")
                if img.in_text(w) and not looks_fn(img, w):
                    kind += "（不像函数入口：按数据处理——vtable 段末常紧跟类名字串，其字节会落进 .text 范围）"
                W("  0x%08x: 0x%08x  %s" % (v, w, kind))
        elif a == "--vtslots":
            lo, hi, blo, bhi = (int(x, 16) for x in args[i + 1:i + 5])
            i += 5

            def is_fnptr(w):  # 并段规则：值落在 .text 地址范围内（是否真为函数入口另槽标注）
                return img.in_text(w)

            W("\n==== [0x%08x,0x%08x) 内指向 [0x%08x,0x%08x) 的 dword → 连续 .text 指针段 ====" % (lo, hi, blo, bhi))
            hits = []
            for v in range(lo, hi, 4):
                if img.va2off(v) is None:
                    continue
                w = img.words(v, 1)[0]
                if blo <= w < bhi and is_fnptr(w):
                    hits.append(v)
            runs = []
            for v in hits:
                # 向前/向后把「连续 .text 函数指针」并成一段
                s = v
                while img.va2off(s - 4) is not None and is_fnptr(img.words(s - 4, 1)[0]):
                    s -= 4
                e = v + 4
                while img.va2off(e) is not None and is_fnptr(img.words(e, 1)[0]):
                    e += 4
                if (s, e) not in runs:
                    runs.append((s, e))
            for s, e in sorted(runs):
                n_in = sum(1 for v in hits if s <= v < e)
                r = rtti(img, s)
                W("  段 [0x%08x,0x%08x) 共 %d 槽，落带内 %d 槽；RTTI=%s" % (
                    s, e, (e - s) // 4, n_in,
                    ("%s（COL 0x%08x offset=0x%x this 偏移=0x%x TD 0x%08x CHD 0x%08x）" % (
                        r["name"], r["col"], r["offset"], r["cd"], r["td"], r["chd"])) if r else "无 COL"))
                for v in range(s, e, 4):
                    w = img.words(v, 1)[0]
                    mark = " ←带内" if blo <= w < bhi else ""
                    if not looks_fn(img, w):
                        mark += "  ?非典型入口（既非直接 call 目标、前一字节也非 INT3/RET：多为紧跟表后的类名字串；" \
                                "纯虚函数也会落此标注，须人工判别）"
                    W("    +0x%03x 0x%08x: 0x%08x%s" % (v - s, v, w, mark))
        elif a in ("--fieldscan", "--fieldscan-any"):
            lo, hi = int(args[i + 1], 16), int(args[i + 2], 16)
            writes_only = a == "--fieldscan"
            i += 3
            disps = set()
            while i < len(args) and args[i].startswith("0x"):
                disps.add(int(args[i], 0))
                i += 1
            W("\n==== 字段%s站扫描：函数入口∈[0x%08x,0x%08x)，内存操作数位移∈{%s} ====" % (
                "写" if writes_only else "访问（读+写）", lo, hi,
                ",".join("0x%x" % d for d in sorted(disps))))
            # 整带单次线性扫描：自带内首个锚点起一路解码到带末（ret/jmp/int3 都可解码，不必按函数切段——
            # 按「函数末」切段会在尾部 jmp 跳进无填充邻函数时越界，把后面的函数整段跳过）；
            # 解码中断（内联数据等）时在下一个锚点重同步。函数标签取扫描窗口的边界规则（entry_before）。
            lo_off, hi_off = img.va2off(lo), img.va2off(hi)
            starts = sorted(x for x in img.anchors if lo_off <= x < hi_off)
            cnt, segs, resync, k, pos_off = 0, 0, 0, 0, (starts[0] if starts else hi_off)
            while pos_off < hi_off:
                img.sweep(pos_off, hi_off)
                st = img.sweeps[pos_off]
                for va, size, mn, tgt in st["ins"]:
                    if not (lo <= va < hi):
                        continue
                    g = img.decode(va, 16)
                    if g is None or g.size != size:
                        continue
                    for op in g.operands:
                        if op.type == X86_OP_MEM and op.mem.index == 0 and op.mem.disp in disps \
                                and op.mem.base != 0 and g.reg_name(op.mem.base) not in ("ebp", "esp") \
                                and (not writes_only or (op.access & capstone.CS_AC_WRITE)):
                            W("  fn=0x%08x  0x%08x: %-6s %s   [%s]" % (
                                img.entry_label(pos_off, va), va, g.mnemonic, g.op_str,
                                "W" if op.access & capstone.CS_AC_WRITE else "R"))
                            cnt += 1
                segs += 1
                if not st["failed"]:
                    break
                while k < len(starts) and starts[k] <= st["pos"]:
                    k += 1
                if k >= len(starts):
                    break
                pos_off = starts[k]
                resync += 1
            W("-- 站点 %d 处（扫描段 %d，重同步 %d 次，带内锚点 %d 个）" % (cnt, segs, resync, len(starts)))
        elif a == "--same":
            ref = int(args[i + 1], 16)
            others = []
            i += 2
            while i < len(args) and args[i].startswith("0x"):
                others.append(int(args[i], 16))
                i += 1

            def nbody(va):
                """归一化函数体：地址→相对入口偏移；跳转目标→相对偏移 REL±n；其余 8 位十六进制
                立即数（绝对地址）→ABS；位移与短立即数保留。"""
                out = []
                end = img.off2va(img.func_end_off(va))
                for g in img.iter_func(va, 20000, detail=False):
                    if g.address >= end:
                        break
                    ops = g.op_str.split("   ;")[0].strip()
                    rel = g.address - va
                    if g.mnemonic[:1] == "j" and re.fullmatch(r"0x[0-9a-f]{8}", ops):
                        out.append("%04x %s REL%+d" % (rel, g.mnemonic, int(ops, 16) - va - rel))
                    else:
                        out.append("%04x %s %s" % (rel, g.mnemonic, re.sub(r"0x[0-9a-f]{8}", "ABS", ops)))
                return out

            rb = nbody(ref)
            W("\n==== 归一化同构比对：基准 0x%08x（%d 条）====" % (ref, len(rb)))
            for o in others:
                ob = nbody(o)
                nd = sum(1 for x, y in zip(rb, ob) if x != y) + abs(len(rb) - len(ob))
                W("  0x%08x：%d 条，归一化后不同 %d 条" % (o, len(ob), nd))
                for k, (x, y) in enumerate(zip(rb, ob)):
                    if x != y:
                        W("    #%d 基准[%s]  本体[%s]" % (k, x, y))
            W("  各体 call 目标表（绝对目标在归一化里记作 ABS，模板间差异在此体现）：")
            for o in [ref] + others:
                end = img.off2va(img.func_end_off(o))
                cs = ["#%d→%s" % (k, g.op_str) for k, g in enumerate(
                    [g for g in img.iter_func(o, 20000, detail=False) if g.address < end])
                    if g.mnemonic == "call"]
                W("    0x%08x: %s" % (o, " ".join(cs)))
        elif a == "--band":
            lo, hi = int(args[i + 1], 16), int(args[i + 2], 16)
            i += 3
            lo_off, hi_off = img.va2off(lo), img.va2off(hi)
            starts = sorted(x for x in img.anchors if lo_off <= x < hi_off)
            W("\n==== 整带线性转录 [0x%08x,0x%08x)（fn=函数入口标注，同 probe_e0250e_cells.entry_label）====" % (lo, hi))
            k, pos_off, resync = 0, (starts[0] if starts else hi_off), 0
            n = 0
            while pos_off < hi_off:
                img.sweep(pos_off, hi_off)
                st = img.sweeps[pos_off]
                for va, size, mn, tgt in st["ins"]:
                    if not (lo <= va < hi):
                        continue
                    g = img.decode(va, 16)
                    if g is None or g.size != size:
                        continue
                    note = ""
                    if g.mnemonic in ("call", "jmp"):
                        note = "   ; →%s" % img.call_target(g)
                    W("fn=0x%08x  0x%08x: %-6s %s%s" % (img.entry_label(pos_off, va), g.address, g.mnemonic, g.op_str, note))
                    n += 1
                if not st["failed"]:
                    break
                while k < len(starts) and starts[k] <= st["pos"]:
                    k += 1
                if k >= len(starts):
                    break
                pos_off = starts[k]
                resync += 1
            W("-- %d 条（重同步 %d 次）" % (n, resync))
        elif a == "--words":
            va, n = int(args[i + 1], 16), int(args[i + 2], 0)
            i += 3
            import struct as _s
            W("\n==== 常量/表 0x%08x 起 %d 字（按节映射读取；f32 按 IEEE 解释仅供参考）====" % (va, n))
            for k in range(0, n, 4):
                ws = img.words(va + 4 * k, min(4, n - k))
                W("  0x%08x: %s   %s" % (
                    va + 4 * k, " ".join("%08x" % x for x in ws),
                    " ".join("%-13.9g" % _s.unpack("<f", _s.pack("<I", x))[0] for x in ws)))
        elif a == "--vcall":
            slot = int(args[i + 1], 16)
            i += 2
            W("\n==== 虚调用站扫描：call/jmp dword ptr [reg+0x%x]（modrm mod=10、reg=010/100）====" % slot)
            tb = img.data[img.traw:img.traw + img.tn]
            j = tb.find(b"\xff")
            n = 0
            while j >= 0:
                m = tb[j + 1] if j + 1 < len(tb) else 0
                if (m >> 6) == 2 and ((m >> 3) & 7) in (2, 4) and j + 6 <= len(tb) \
                        and struct.unpack_from("<I", tb, j + 2)[0] == slot:
                    va = img.tva + j
                    ins = img.decode(va)
                    if ins is not None:
                        ent = img.entry_before(img.anchors[max(0, bisect.bisect_left(img.anchors, img.traw + j) - 1)], va) \
                            if False else None
                        W("  0x%08x: %-5s %s" % (va, ins.mnemonic, ins.op_str))
                        n += 1
                j = tb.find(b"\xff", j + 1)
            W("-- 站点 %d 处（字节级候选，函数归属须另行定界）" % n)
        else:
            i += 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
