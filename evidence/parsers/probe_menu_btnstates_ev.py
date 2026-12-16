"""MENU-BTNSTATES-EV（菜单台账 R427 取证）零桥探针：菜单按钮交互态显示链。

面定谳（消费 E-0255 增补一/二·E-0169③·E-0209②·E-0325 增补十二·E-0334⑥·E-0083）：
  S1 按钮族三表 slot34/35/64/65/66 槽值（PE 直读）
  S2/S3 CGlueButtonWar3 slot34/35 体级＝悬停进出驱动 tooltip 链（非高亮面——负结论定谳）
  S4 tooltip 显示/隐匿 helper 两体（0x6f29f460/0x6f292290）
  S5 CButtonFrame 槽65 高亮子帧惰性建体（child0 [+0x1b0]/child1 [+0x1b4]＝CHighlightFrame 填满宿主）
  S6 槽66 FUN_6f0bf4f0 选面体全形（能力位 0x10/0x40 高亮两子帧门＋0x20 四态背板选板）
  S7 ButtonPushedTextOffset def 链（t8 handler→SET2 def+0x19c/0x1a0＋offset 字典三桩）
  S8 负结论：t8/t29 E8 零 caller（跳表派发）＋def+0x19c/0x1a0 全 .text 零读站（菜单侧运行期消费站未定位＝沿留）
  S9 语料面：EscMenuTemplates.fdf 五绑定/Style/Offset＋war3skins [Default] 九键＋war3.mpq 贴图在场性

零桥：只读盘面 Game.dll 字节（capstone＋原始字节钉）；不启动任何进程、不 attach、
不触 REA 桥、零视觉判读。命令：
  python -I evidence/parsers/probe_menu_btnstates_ev.py <Game.dll> [--war3 <War3.exe>]
      [--patchmpq <War3Patch.mpq>] [--war3mpq <war3.mpq>] [--write|--check]
语料段缺 MPQ 实参时 SKIP（身份段仍全跑）。
"""
import argparse
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "menu-btnstates-ev-20261216.txt")

DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

PASS = []
FAILS = []
SUM = []


def check(name, ok, detail=""):
    if ok:
        PASS.append(name)
    else:
        FAILS.append("%s %s" % (name, detail))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("game_dll")
    ap.add_argument("--war3", default=None)
    ap.add_argument("--patchmpq", default=None)
    ap.add_argument("--war3mpq", default=None)
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    data = open(args.game_dll, "rb").read()
    check("S0.game_dll_sha256", hashlib.sha256(data).hexdigest() == DLL_SHA)

    if args.war3:
        w = open(args.war3, "rb").read()
        check("S0.war3_exe_sha256", hashlib.sha256(w).hexdigest() == WAR3_SHA)
    else:
        SUM.append("S0: War3.exe 未给参，跳过启动壳哈希复算（登记面基准 487622df…5e0f2）")

    # ---- PE 映射 ----
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        nm = s[:8].rstrip(b"\0").decode()
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((nm, base + va, vsize, raw, rsize))

    def va2off(va):
        for nm, sva, vsize, raw, rsize in secs:
            if 0 <= va - sva < min(vsize, rsize):
                return raw + (va - sva)
        return None

    def rd(va, n):
        o = va2off(va)
        return None if o is None else data[o:o + n]

    def dw(va):
        b = rd(va, 4)
        return None if b is None else struct.unpack("<I", b)[0]

    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def body_walk(entry, cap=16384):
        off = va2off(entry)
        code = data[off:off + cap]
        ins = []
        for i in md.disasm(code, entry):
            ins.append((i.address, i.size, i.mnemonic, i.op_str))
            if i.mnemonic == "ret":
                k = i.address - entry + i.size
                nxt = code[k:k + 4]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
        return ins

    def extent(entry):
        ins = body_walk(entry)
        end = ins[-1][0] + ins[-1][1]
        pad = 0
        while rd(end + pad, 1) == b"\xcc":
            pad += 1
        return ins, end, pad

    def stations(ins, entry, pins):
        """pins: list of (offset_from_entry, mnemonic, op_str)"""
        by_a = {a - entry: (m, o) for a, _s, m, o in ins}
        for off, m, o in pins:
            got = by_a.get(off)
            check("site_0x%x" % (entry + off), got is not None and got[0] == m and got[1] == o,
                  "got=%r want=(%r,%r)" % (got, m, o))

    def disp32_stations(needle):
        """字节级 disp32 落点扫描（含包含指令解码——线性反汇编跳表脱锚坑的既档配方）。"""
        for nm, sva, vsize, raw, rsize in secs:
            if nm != ".text":
                continue
            buf = data[raw:raw + min(vsize, rsize)]
            pat = struct.pack("<I", needle)
            pos = 0
            out = []
            while True:
                pos = buf.find(pat, pos)
                if pos < 0:
                    break
                va = sva + pos
                for start in range(1, 9):
                    ins = list(md.disasm(data[va2off(va) - start:va2off(va) - start + 20], va - start))
                    if ins:
                        last = ins[-1]
                        if last.address <= va and last.address + last.size >= va + 4:
                            if "[" in last.op_str and "0x%x" % needle in last.op_str:
                                out.append((last.address, last.mnemonic, last.op_str))
                            break
                pos += 1
            return out
        return []

    # ---- S1 三表槽值 ----
    VT_CBF = 0x6F95B318
    VT_GBW = 0x6F975D40
    VT_GTB = 0x6F975E7C
    for tag, vt, slot, want in [
        ("cbf.s34", VT_CBF, 34, 0x6F0BEAC0), ("cbf.s35", VT_CBF, 35, 0x6F0BEB10),
        ("cbf.s64", VT_CBF, 64, 0x6F0BF350), ("cbf.s65", VT_CBF, 65, 0x6F0BE850),
        ("cbf.s66", VT_CBF, 66, 0x6F0AADD0),
        ("gbw.s34", VT_GBW, 34, 0x6F297190), ("gbw.s35", VT_GBW, 35, 0x6F2973C0),
        ("gtb.s34", VT_GTB, 34, 0x6F297250), ("gtb.s35", VT_GTB, 35, 0x6F297400),
    ]:
        got = dw(vt + 4 * slot)
        check("S1.%s" % tag, got == want, "got=0x%x want=0x%x" % (got or 0, want))
    SUM.append("S1: CButtonFrame s34/s35=0x6f0beac0/0x6f0beb10（E-0169③ join）"
               " CGlueButtonWar3=0x6f297190/0x6f2973c0 CGlueTextButtonWar3=0x6f297250/0x6f297400")

    # ---- S2 CGlueButtonWar3.slot34 体级（悬停进＝基座+tooltip 链）----
    ins, end, pad = extent(0x6F297190)
    check("S2.gbw_slot34_extent", (ins[0][0], end) == (0x6F297190, 0x6F2971B1),
          "got=(0x%x,0x%x)" % (ins[0][0], end))
    stations(ins, 0x6F297190, [
        (0x03, "call", "0x6f0beac0"),        # 基座 MouseEnter（域A 0x10+fire 0x40090066）
        (0x08, "mov", "edx, dword ptr [esi + 0x1e4]"),
        (0x12, "cmp", "byte ptr [edx], 0"),
        (0x1a, "jmp", "0x6f29f460"),          # tooltip 显示链（ecx=this, edx=名对象）
    ])
    SUM.append("S2: CGlueButtonWar3.slot34=[base 0x6f0beac0]→[this+0x1e4]名对象 byte[+0]空门→"
               "jmp 0x6f29f460(ecx=this,edx=名)＝悬停进驱动 tooltip 链·非高亮面（负结论定谳）")

    # ---- S3 CGlueButtonWar3.slot35 体级（悬停出＝基座+tooltip 隐）----
    ins, end, pad = extent(0x6F2973C0)
    stations(ins, 0x6F2973C0, [
        (0x03, "call", "0x6f0beb10"),         # 基座 MouseLeave
        (0x0b, "jmp", "0x6f292290"),          # tooltip 隐匿链（ecx=this）
    ])
    SUM.append("S3: CGlueButtonWar3.slot35=[base 0x6f0beb10]→jmp 0x6f292290＝悬停出驱动 tooltip 隐匿")

    # ---- S4 tooltip helpers ----
    ins, end, pad = extent(0x6F29F460)
    stations(ins, 0x6F29F460, [
        (0x34, "mov", "esi, dword ptr [0x6fbe5360]"),   # 全局 tip 单例惰性读
        (0x47, "push", "0x6f978320"),                    # alloc tag
        (0x4c, "push", "0x17c"),                         # tip 对象尺寸
        (0x6c, "call", "0x6f288840"),                    # CGlueToolTipWar3.cpp 单元 ctor（E-0325 增补十二① join）
        (0xac, "mov", "dword ptr [esi + 0x168], edi"),   # [tip+0x168]=this+0xb4 宿主
        (0xbf, "call", "0x6f0aa130"),                    # (tip+0x16c, 名对象) 设名
        (0xcc, "call", "dword ptr [eax + 0xe4]"),
        (0xda, "call", "dword ptr [eax + 0xd4]"),        # vt+0xd4 显
    ])
    ins, end, pad = extent(0x6F292290)
    stations(ins, 0x6F292290, [
        (0x02, "mov", "ecx, dword ptr [0x6fbe5360]"),
        (0x19, "cmp", "dword ptr [ecx + 0x168], eax"),   # 宿主匹配门
        (0x23, "jmp", "dword ptr [eax + 0xd0]"),         # vt+0xd0 隐
    ])
    SUM.append("S4: tooltip 显=0x6f29f460（[0x6fbe5360] 惰性 0x17c/ctor 0x6f288840；[tip+0x168]=this+0xb4；"
               "0x6f0aa130(tip+0x16c,名)→vt+0xe4→vt+0xd4）隐=0x6f292290（宿主匹配→vt+0xd0）")

    # ---- S5 槽65 高亮子帧惰性建体 ----
    ins, end, pad = extent(0x6F0BE850)
    check("S5.slot65_extent", (ins[0][0], end) == (0x6F0BE850, 0x6F0BEA1D),
          "got=(0x%x,0x%x)" % (ins[0][0], end))
    stations(ins, 0x6F0BE850, [
        (0x2a, "sub", "eax, 0"),                       # arg==0 → child0 支
        (0x3a, "cmp", "dword ptr [esi + 0x1b4], eax"),  # child1 惰性门 [+0x1b4]
        (0x47, "push", "0x327"),                        # 断言行（child1）
        (0x4c, "push", "0x6f95cd74"),                   # 断言名
        (0x51, "push", "0x2a4"),                        # CHighlightFrame 尺寸（e0225 工厂行 join）
        (0x56, "call", "0x6f120628"),                   # 具名池分配
        (0x76, "call", "0x6f0a66a0"),                   # CHighlightFrame ctor
        (0x6c, "push", "0x2616"),                       # 资源号
        (0xab, "mov", "dword ptr [esp], 0x3b83126f"),   # 0.09f
        (0xb2, "call", "0x6f0a6ea0"),                   # child setter
        (0xcc, "call", "0x6f0bd750"),                   # SetAllPoints 填满宿主（bd750(child+0xb4,this+0xb4,1)）
        (0xd9, "call", "dword ptr [eax + 0xd0]"),       # 建后即隐
    ])
    stations(body_walk(0x6F0BE95D), 0x6F0BE95D, [
        (0x00, "cmp", "dword ptr [esi + 0x1b0], 0"),   # child0 惰性门 [+0x1b0]
        (0x0f, "push", "0x31d"),                        # 断言行（child0）
        (0x6d, "mov", "dword ptr [esi + 0x1b0], edi"),
    ])
    SUM.append("S5: 槽65=高亮子帧取器惰性建体——child0=[+0x1b0]/child1=[+0x1b4] 同构 CHighlightFrame"
               "（0x2a4/ctor 0x6f0a66a0/资源 0x2616/0x6f0a6ea0(child,0.09f)→bd750 填满宿主→建后 vt+0xd0 隐）"
               "＋arg>1 返 0")

    # ---- S6 槽66 选面体全形 ----
    ins, end, pad = extent(0x6F0BF4F0)
    check("S6.slot66_extent", (ins[0][0], end) == (0x6F0BF4F0, 0x6F0BF73E),
          "got=(0x%x,0x%x)" % (ins[0][0], end))
    stations(ins, 0x6F0BF4F0, [
        (0x02, "push", "0x10"),                        # 能力位 0x10 门（child0=激活高亮）
        (0x06, "call", "0x6f0be380"),                   # [this+0x1cc] 能力字位测试
        (0x15, "call", "dword ptr [eax + 0x104]"),      # vt+0x104(0)=child0
        (0x1b, "push", "2"),                            # 域A bit1(0x2)=激活显示态
        (0x21, "call", "0x6f0be360"),                   # [this+0x1d4] 域A 位测试
        (0x2e, "call", "dword ptr [edx + 0xd4]"),       # 显
        (0x38, "call", "dword ptr [eax + 0xd0]"),       # 隐
        (0x3e, "push", "0x40"),                         # 能力位 0x40 门（child1=悬停高亮）
        (0x51, "call", "dword ptr [eax + 0x104]"),      # vt+0x104(1)=child1
        (0x57, "push", "1"),                            # 域A bit0(0x1)=enabled
        (0x66, "push", "0x10"),                         # 域A bit4(0x10)=悬停
        (0x77, "call", "dword ptr [eax + 0xd4]"),       # 显=enabled∧悬停
        (0x83, "call", "dword ptr [eax + 0xd0]"),       # 隐
        (0x89, "push", "0x20"),                         # 能力位 0x20 门（四态背板）
        (0xa9, "call", "0x6f0be5a0"),                   # 惰性四态预建（E-0209② join）
        (0xc8, "mov", "edi, dword ptr [esi + 0x1bc]"),  # enabled∧¬pushed
        (0xea, "mov", "edi, dword ptr [esi + 0x1c0]"),  # enabled∧pushed
        (0x10c, "mov", "edi, dword ptr [esi + 0x1c4]"),  # ¬enabled∧¬pushed
        (0x136, "mov", "edi, dword ptr [esi + 0x1c8]"),  # ¬enabled∧pushed
    ])
    ins, end, pad = extent(0x6F0BE360)
    stations(ins, 0x6F0BE360, [(0x03, "mov", "edx, dword ptr [ecx + 0x1d4]")])
    ins, end, pad = extent(0x6F0BE380)
    stations(ins, 0x6F0BE380, [(0x03, "mov", "edx, dword ptr [ecx + 0x1cc]")])
    SUM.append("S6: 槽66 FUN_6f0bf4f0=旗标字变化→选面体：能力字 [this+0x1cc] 位 0x10→child0 显=域A bit1(2 激活)；"
               "位 0x40→child1 显=域A bit0(1 enabled)∧bit4(0x10 悬停)＝悬停白光晕门；位 0x20→四态背板选板"
               "{enabled∧¬pushed→+0x1bc/enabled∧pushed→+0x1c0/¬enabled∧¬pushed→+0x1c4/¬enabled∧pushed→+0x1c8}"
               "（E-0255 增补一事实 join）＋域A=[+0x1d4]/能力字=[+0x1cc] 位测试原语两体钉")

    # ---- S7 ButtonPushedTextOffset def 链 ----
    ins, end, pad = extent(0x6F0841F0)
    check("S7.t8_extent", (ins[0][0], end) == (0x6F0841F0, 0x6F08425F),
          "got=(0x%x,0x%x)" % (ins[0][0], end))
    stations(ins, 0x6F0841F0, [
        (0x19, "call", "0x6f07f8b0"),                  # float 解析 ×2（第一式在 edx/栈参）
        (0x24, "call", "0x6f07f8b0"),
        (0x29, "push", "0x2c"),
        (0x5f, "call", "0x6f084260"),                   # SET2(ecx=帧对象, edx=对址)
    ])
    ins, end, pad = extent(0x6F084260)
    check("S7.set2_extent", (ins[0][0], end) == (0x6F084260, 0x6F08427B),
          "got=(0x%x,0x%x)" % (ins[0][0], end))
    stations(ins, 0x6F084260, [
        (0x08, "mov", "dword ptr [ecx + 0x19c], eax"),  # def+0x19c=x
        (0x11, "mov", "dword ptr [ecx + 0x1a0], eax"),  # def+0x1a0=y
    ])
    ins, end, pad = extent(0x6F08DBB0)
    stations(ins, 0x6F08DBB0, [
        (0x4c, "movss", "dword ptr [eax + 0x148], xmm0"),  # 另一 def 布局 +0x148/+0x14c（type29 域，归属沿留）
        (0x59, "movss", "dword ptr [eax + 0x14c], xmm0"),
    ])
    for tag, site, want in [("dict.19c", 0x6F06E0DE, "mov eax, 0x19c"),
                            ("dict.1a0", 0x6F06E10E, "mov eax, 0x1a0"),
                            ("dict.1cc", 0x6F06E31E, "mov eax, 0x1cc")]:
        o = va2off(site)
        ok = False
        if o is not None:
            got = list(md.disasm(data[o:o + 8], site))
            ok = bool(got) and got[0].mnemonic + " " + got[0].op_str == want
        check("S7.%s" % tag, ok, "want=%r" % want)
    SUM.append("S7: ButtonPushedTextOffset def 链＝t8 handler 0x6f0841f0（0x6f07f8b0 浮点解析×2→SET2 0x6f084260）"
               "→def+0x19c(x)/def+0x1a0(y)＝offset 字典 0x6f06d6d0 桩 {0x19c@0x6f06e0de,0x1a0@0x6f06e10e,0x1cc@0x6f06e31e}"
               "＋t29 0x6f08dbb0 另一 def 布局 [obj+0x148/0x14c]（type29 归属沿留）")

    # ---- S8 负结论（E8 caller 零＋读站零）----
    for target, tag in [(0x6F0841F0, "t8"), (0x6F08DBB0, "t29")]:
        n = 0
        for va in range(0x6F010000, 0x6F900000):
            o = va2off(va)
            if o is None:
                continue
            b = data[o]
            if b in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", data, o + 1)[0]
                if va + 5 + rel == target:
                    n += 1
        check("S8.%s_e8_callers_zero" % tag, n == 0, "got=%d" % n)
    ctor_ins = body_walk(0x6F0B2010)
    check("S8.ctb_ctor_ins", len(ctor_ins) == 65, "got=%d" % len(ctor_ins))
    ctor_ops = " | ".join(o for _a, _s, _m, o in ctor_ins)
    check("S8.ctb_ctor_no_19c_read", "0x19c" not in ctor_ops and "0x1a0" not in ctor_ops)
    r19c = disp32_stations(0x19C)
    r1a0 = disp32_stations(0x1A0)
    # 读站＝逗号后首 token 为内存操作数（源为内存）；写站＝目标为内存。
    reads = []
    for s in r19c + r1a0:
        tail = s[2].split(",", 1)[-1].strip()
        if tail.startswith("dword ptr [") or tail.startswith("xmmword ptr [") or tail.startswith("qword ptr ["):
            reads.append(s)
    ctb_band = [s for s in reads if 0x6F0B0000 <= s[0] < 0x6F0C0000]
    check("S8.menu_band_readers_zero", len(ctb_band) == 0,
          "got=%d %s" % (len(ctb_band), [hex(s[0]) for s in ctb_band[:4]]))
    SUM.append("S8: 负结论＝t8/t29 E8 直调零站（跳表派发）；CTextButtonFrame ctor 0x6f0b2010 65 条零 def+0x19c/0x1a0 读；"
               "全 .text disp32 0x19c/0x1a0 读站在 0x6f0b 按钮带零命中＝菜单侧运行期消费站未定位（沿留，登记不猜）")

    # ---- S9 语料面 ----
    corpus_pin = [
        ("EscMenuTemplates.fdf", r"UI\FRAMEDEF\UI\ESCMENUTEMPLATES.FDF",
         "89467e8c1905e0894e381195225c5b0d7c7258f900d7018582694ec8193a4ea7"),
        ("war3skins.txt", r"UI\war3skins.txt",
         "53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7"),
    ]
    blp_pin = [
        ("highlight", r"UI\Widgets\EscMenu\Human\human-options-button-highlight.blp",
         "7a3d1cc16d8d75d2b99097f41983a0b2feabf9e0a9db77fa758d48cd312eb9b7", 12107),
        ("background", r"UI\Widgets\EscMenu\Human\human-options-menu-background.blp",
         "2c6e5d612961a491d9477fa6961877a75450186fd07ba4256bfe5df613896e09", 175942),
        ("border_down", r"UI\Widgets\EscMenu\Human\human-options-button-border-down.blp",
         "cd3c709c2147602cb39b439a38cc18339a2cfd5c75c7de43b38eabf8446ccc73", 6650),
    ]
    if args.patchmpq and args.war3mpq:
        sys.path.insert(0, os.path.join(ROOT, "evidence", "parsers"))
        from probe_e0167_fdf_panels import Archive
        from probe_e0334_menu_text_fonts_emu import read_any, load_explode_tables
        tables = load_explode_tables()
        apq = Archive(args.patchmpq)
        blobs = {}
        for tag, arcname, want in corpus_pin:
            body, st = read_any(apq, arcname, tables)
            got = hashlib.sha256(body).hexdigest() if body else ""
            check("S9.patch.%s" % tag, got == want, "st=%s sha=%s" % (st, got[:16]))
            blobs[tag] = body
        fdf = blobs["EscMenuTemplates.fdf"].decode("utf-8", "replace")
        for frag in [
            'Frame "HIGHLIGHT" "EscMenuButtonMouseOverHighlightTemplate"',
            'HighlightAlphaFile "EscMenuButtonMouseOverHighlight"',
            'HighlightAlphaMode "ADD"',
            'Frame "GLUETEXTBUTTON" "EscMenuButtonTemplate"',
            'ControlStyle "AUTOTRACK|HIGHLIGHTONMOUSEOVER"',
            "ButtonPushedTextOffset 0.002f -0.002f",
            'ControlPushedBackdrop "ButtonPushedBackdropTemplate"',
            'Frame "BACKDROP" "EscMenuButtonPushedBackdropTemplate"',
            'BackdropBackground  "EscMenuButtonPushedBackground"',
            'ControlMouseOverHighlight "ButtonMouseOverHighlightTemplate"',
            'Frame "HIGHLIGHT" "ButtonMouseOverHighlightTemplate" INHERITS "EscMenuButtonMouseOverHighlightTemplate"',
        ]:
            check("S9.fdf.frag", frag in fdf, "miss=%r" % frag)
        skins = blobs["war3skins.txt"].decode("utf-8", "replace")
        sec = None
        default_keys = {}
        for line in skins.splitlines():
            line = line.strip()
            if line.startswith("[") and line.endswith("]"):
                sec = line[1:-1]
                continue
            if sec == "Default" and line.startswith("EscMenuButton") and "=" in line:
                k, v = line.split("=", 1)
                default_keys[k.strip()] = v.strip()
        for k, v in [
            ("EscMenuButtonBackground", r"UI\Widgets\EscMenu\Human\human-options-menu-background.blp"),
            ("EscMenuButtonBorder", r"UI\Widgets\EscMenu\Human\human-options-button-border-up.blp"),
            ("EscMenuButtonPushedBackground", r"UI\Widgets\EscMenu\Human\human-options-menu-background.blp"),
            ("EscMenuButtonPushedBorder", r"UI\Widgets\EscMenu\Human\human-options-button-border-down.blp"),
            ("EscMenuButtonDisabledBackground", r"UI\Widgets\EscMenu\Human\human-options-button-background-disabled.blp"),
            ("EscMenuButtonDisabledBorder", r"UI\Widgets\EscMenu\Human\human-options-button-border-up.blp"),
            ("EscMenuButtonDisabledPushedBackground", r"UI\Widgets\EscMenu\Human\human-options-button-background-disabled.blp"),
            ("EscMenuButtonDisabledPushedBorder", r"UI\Widgets\EscMenu\Human\human-options-button-border-down.blp"),
            ("EscMenuButtonMouseOverHighlight", r"UI\Widgets\EscMenu\Human\human-options-button-highlight.blp"),
        ]:
            check("S9.skins.%s" % k, default_keys.get(k) == v, "got=%r" % default_keys.get(k))
        wq = Archive(args.war3mpq)
        for tag, arcname, want, size in blp_pin:
            body, st = read_any(wq, arcname, tables)
            got = hashlib.sha256(body).hexdigest() if body else ""
            check("S9.war3mpq.%s" % tag, st != "absent" and got == want and len(body) == size,
                  "st=%s len=%s" % (st, len(body) if body else 0))
        SUM.append("S9: 语料面全钉＝EscMenuTemplates.fdf 16134B/89467e8c…93a4ea7（HIGHLIGHT 模板 ADD+五绑定+"
                   "ControlStyle AUTOTRACK|HIGHLIGHTONMOUSEOVER+ButtonPushedTextOffset 0.002f -0.002f）＋war3skins "
                   "[Default] 九键（EscMenuButtonMouseOverHighlight=human-options-button-highlight.blp 等）＋war3.mpq "
                   "三贴图在场（highlight 12107B/7a3d1cc1…2eb9b7·background 175942B·border-down 6650B）")
    else:
        SUM.append("S9: 语料段未给 --patchmpq/--war3mpq，SKIP（登记钉值见 e0255 增补节）")

    # ---- 汇总 ----
    total = len(PASS) + len(FAILS)
    SUM.insert(0, "PASS %d / FAIL %d / TOTAL %d" % (len(PASS), len(FAILS), total))
    lines = SUM + ["", "-- detail --"] + ["PASS " + p for p in PASS] + ["FAIL " + f for f in FAILS]
    out = "\n".join(lines) + "\n"
    digest = hashlib.sha256(out.encode("utf-8")).hexdigest()
    if args.write:
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("WROTE %s sha256=%s (%d PASS / %d FAIL)" % (SUMMARY, digest, len(PASS), len(FAILS)))
    else:
        print("PASS %d / FAIL %d  summary sha256=%s" % (len(PASS), len(FAILS), digest))
    if args.check:
        if os.path.exists(SUMMARY):
            old = open(SUMMARY, "rb").read().decode("utf-8")
            check("check.summary_identical", old == out)
        else:
            check("check.summary_exists", False, "missing %s" % SUMMARY)
    if FAILS:
        print("FAILS:")
        for f in FAILS:
            print("  " + f)
        sys.exit(1)


if __name__ == "__main__":
    main()
