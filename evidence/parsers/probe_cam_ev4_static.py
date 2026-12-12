# -*- coding: utf-8 -*-
"""CAM-EV4（2026-12-12 相机域沿留续取证窗，battle 台账 R267）静态探针：零桥 Capstone＋字节普查。

覆盖（任务书八面中静态可闭合面；⑦㊁ 滚轮三数维持=他机动态、⑦㊂ 视图管理器维持=UI 域窗）：
  T1 相机带写/读普查（+0x4bc/+0x4c/+0x468/+0x4ac/+0x4c0/权重带 +0x570..+0x590）
  T2 槽读体甄别（FUN_6f343150/FUN_6f3431c0/0x6f342890＝HCAMERA [cam+0x34] slot 7/8）
  T3 FUN_6f341a70 边界投影维持核（CAM-EV3 ⑤ 转录复核）
  T4 全局静态初值（0x6fa53908=2、0x6fa5390c=500.0f 落 .rdata；wrap/平滑常量）
  T5 RNG 词流（FUN_6f199400 4 车道 rol 混合＋FUN_6f1ae7e0 种子式＋0x6f964e48 词表）
  T6 HLISTENER/HCAMERA 注册站 slot 表（FUN_6f346850/FUN_6f346730/FUN_6f346130/FUN_6f342db0）
  T7 FUN_6f342020 tick 面序（钳制站/噪声/提交壳/平滑尾）
  T8 FloatModifier 与载体对象 vtable 成员
  T9 类名/分配标签（FloatProp.cpp:0x77/0x10、HCAMERA 0x170、HLISTENER 0x70）
  T10 ⑤ 到期面（FUN_6f11f280 [entry+4] 门＋FUN_6f109f60 复位三写）
  T11 记录同步链（FUN_6f13f240 阵列重建→slot7/8；FUN_6f77c2f0→FUN_6f77c560 轨迹施加→slot7/8/6）
  T12 GetCamera* natives 体级 join（在档 VA 零桥复核）

用法：
  python -I evidence/parsers/probe_cam_ev4_static.py          # 打印并自检
  python -I evidence/parsers/probe_cam_ev4_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_cam_ev4_static.py --check  # 校验盘面摘要字节一致
只读盘面 Game.dll；零 REA job、零 crates/ 触碰、零 War3.exe 启动/attach、零视觉判读。
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import PeImage, GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "cam-ev4-static.txt")

RESULTS = []


def check(name, ok, detail=""):
    RESULTS.append((name, bool(ok), detail))


def sec_name(pe, va):
    for name, sva, vsize, raw, rsize in pe.secs:
        if sva <= va < sva + min(vsize, rsize):
            return name
    return None


def off2va(pe, off):
    for _, sva, vsize, raw, rsize in pe.secs:
        if raw <= off < raw + rsize:
            return sva + (off - raw)
    return None


def disasm_fn(pe, va, cap=0x800):
    """segmented linear disasm: resume after each ret/int3 (fall-through blocks),
    skip CC padding, stop at cap. Keeps instruction boundaries at segment starts."""
    off = pe.va2off(va)
    out = []
    pos = 0
    while pos < cap:
        stop = pos
        for ins in pe.md.disasm(pe.data[off + pos : off + cap], va + pos):
            out.append(ins)
            stop = ins.address - va + ins.size - off
            if ins.mnemonic in ("ret", "int3"):
                break
            if pe.data[ins.address - va + off + ins.size - 1] == 0xCC:
                stop = ins.address - va + ins.size - off
                break
        if stop <= pos:
            stop = pos + 1  # no decode progress (data region): skip one byte
        pos = stop
        while pos < cap and pe.data[off + pos] == 0xCC:
            pos += 1
    return out


def disasm_range(pe, va, size):
    """fixed-size linear transcription (no early stop at ret; stop on int3/CC only)."""
    off = pe.va2off(va)
    out = []
    for ins in pe.md.disasm(pe.data[off : off + size], va):
        out.append(ins)
        if pe.data[ins.address - va + off + ins.size - 1] == 0xCC:
            break
    return out


def disasm_census(pe, va, cap=0x800):
    """census walker: stop at first ret/int3/CC (per-function, no fall-through resume)."""
    off = pe.va2off(va)
    out = []
    for ins in pe.md.disasm(pe.data[off : off + cap], va):
        out.append(ins)
        b = pe.data[ins.address - va + off]
        if ins.mnemonic == "ret" or ins.mnemonic == "int3" or b == 0xCC:
            break
    return out


def fn_text(ins_list):
    return "\n".join("%s %s" % (i.mnemonic, i.op_str) for i in ins_list)


MEM_RE = re.compile(r"\[([^\]]+)\]")


def mem_disps(ins):
    """yield (disp:int, expr:str) for every memory operand of an instruction."""
    for m in MEM_RE.finditer(ins.op_str):
        expr = m.group(1).strip()
        low = expr.lower()
        if low.startswith("esp") or low.startswith("ebp") or low.startswith("rsp") or low.startswith("rbp"):
            continue  # stack-frame locals, not object fields
        mm = re.search(r"([+-]?\s*0x[0-9a-fA]+|[+-]?\s*\d+)$", expr)
        if not mm:
            continue
        try:
            disp = int(mm.group(1).replace(" ", ""), 0)
        except ValueError:
            continue
        yield disp, expr


WRITE_MNEMS = {"mov", "movss", "movq", "movd", "movups", "movntq"}


def band_census(pe, lo, hi, targets):
    """CC-padded entry walk over [lo,hi); classify mem-operand hits.

    returns (dict target -> list of (fn, ins_va, mnem, op, side) side in W/R/L(lea), entry count)
    """
    starts = []
    o0 = pe.va2off(lo)
    o1 = pe.va2off(hi)
    data = pe.data
    i = o0
    while i < o1 - 3:
        if data[i] == 0x55 and data[i + 1] == 0x8B and data[i + 2] == 0xEC and (
            i == o0 or data[i - 1] == 0xCC
        ):
            va = off2va(pe, i)
            if va is not None:
                starts.append(va)
        i += 1
    hits = {t: [] for t in targets}
    for idx, s in enumerate(starts):
        e = starts[idx + 1] if idx + 1 < len(starts) else hi
        for ins in disasm_census(pe, s, cap=max(0x40, min(e - s, 0x1800))):
            mnem = ins.mnemonic
            for disp, _expr in mem_disps(ins):
                if disp in targets:
                    if mnem in WRITE_MNEMS and ins.op_str.find("[") < ins.op_str.find(","):
                        side = "W"
                    elif mnem == "lea":
                        side = "L"
                    else:
                        side = "R"
                    hits[disp].append((s, ins.address, mnem, ins.op_str, side))
    return hits, len(starts)


def u32(pe, va):
    return struct.unpack_from("<I", pe.data, pe.va2off(va))[0]


def f32(pe, va):
    return struct.unpack_from("<f", pe.data, pe.va2off(va))[0]



def main():
    pe = PeImage(os.path.join(ROOT, GAME_DLL_REL))
    check("game.dll sha256", pe.sha256 == EXPECTED_GAME_SHA256, pe.sha256)

    # ---- T1 相机带普查 ----
    BAND_LO, BAND_HI = 0x6F33FDD0, 0x6F350000
    targets = {0x4BC, 0x4C, 0x468, 0x4AC, 0x4C0, 0x570, 0x574, 0x578, 0x57C,
               0x580, 0x584, 0x588, 0x58C, 0x590}
    hits, nent = band_census(pe, BAND_LO, BAND_HI, targets)
    check("T1 band entries walked", nent > 200, "entries=%d" % nent)

    def station_set(t, side, mnems=None):
        return sorted(a for (fn, a, m, op, s) in hits[t] if s == side and (mnems is None or m in mnems))

    w4bc = station_set(0x4BC, "W")
    check("T1 +0x4bc 写站恰一=FUN_6f345c80 尾(0x6f345e45)", w4bc == [0x6F345E45], "%s" % [hex(x) for x in w4bc])
    check("T1 +0x4bc 读站=FUN_6f344d80(0x6f344da1)", 0x6F344DA1 in station_set(0x4BC, "R"),
          "%s" % [hex(x) for x in station_set(0x4BC, "R")])

    w4c = station_set(0x4C, "W")
    check("T1 +0x4c 写站=ctor 清零(0x6f33fe82)+FUN_6f345e70 arg5(0x6f345ee8)",
          w4c == [0x6F33FE82, 0x6F345EE8], "%s" % [hex(x) for x in w4c])
    check("T1 +0x4c 门读站=FUN_6f341f10(0x6f341f22)", 0x6F341F22 in station_set(0x4C, "R"),
          "%s" % [hex(x) for x in station_set(0x4C, "R")])

    w468 = station_set(0x468, "W")
    check("T1 +0x468 imm 写站=ctor vt(0x6f340501)+dtor TRefCnt(0x6f3409dd)",
          w468 == [0x6F340501, 0x6F3409DD], "%s" % [hex(x) for x in w468])
    l468 = station_set(0x468, "L")
    check("T1 +0x468 lea 站含 FUN_6f341f10 尾(0x6f341fe5)+快照(0x6f341a2e)+缺省(0x6f342ced)",
          {0x6F341FE5, 0x6F341A2E, 0x6F342CED} <= set(l468), "%s" % [hex(x) for x in l468])

    w4ac = station_set(0x4AC, "W")
    check("T1 +0x4ac imm 写站=ctor vt(0x6f3405a1)+dtor(0x6f3409d3)",
          w4ac == [0x6F3405A1, 0x6F3409D3], "%s" % [hex(x) for x in w4ac])
    l4ac = station_set(0x4AC, "L")
    check("T1 +0x4ac lea 站=rotate 核心(0x6f345cd9)+缺省(0x6f342d22)+复位(0x6f343578)+朝向(0x6f344d96)+tick 合成(0x6f342d22 附近由 T7 覆盖 0x6f3420ac)",
          {0x6F345CD9, 0x6F342D22, 0x6F343578, 0x6F344D96} <= set(l4ac), "%s" % [hex(x) for x in l4ac])

    w4c0 = station_set(0x4C0, "W")
    check("T1 +0x4c0 写站=ctor 清零(0x6f3405ab)+核心清/挂(0x6f345d85/0x6f345e13)",
          {0x6F3405AB, 0x6F345D85, 0x6F345E13} <= set(w4c0), "%s" % [hex(x) for x in w4c0])

    # 权重带：ctor 预置 1.0f 前奏＋FUN_6f343460 常量重写（movss 源=.rdata 0x6fa53910/14/18）
    ctor = [x for (fn, x, m, op, s) in hits[0x570] if s == "W" and fn == 0x6F33FDD0]
    check("T1 权重带 ctor 站 0x6f340767(+0x570=1.0f)", ctor == [0x6F340767], "%s" % [hex(x) for x in ctor])
    band_tail = disasm_range(pe, 0x6F3435F4, 0xA0)
    tail_txt = fn_text(band_tail)
    seq_expect = [("0x58c", "0x6fa53914"), ("0x584", "0x6fa53914"), ("0x574", "0x6fa53914"),
                  ("0x57c", "0x6fa53914"), ("0x590", "0x6fa53910"), ("0x578", "0x6fa53910"),
                  ("0x588", "0x6fa53910"), ("0x570", "0x6fa53910"), ("0x580", "0x6fa53918")]
    idx = 0
    for off_str, src in seq_expect:
        pair = "movss xmm0, dword ptr [%s]" % src
        j = tail_txt.find(pair, idx)
        k = tail_txt.find("movss dword ptr [esi + %s], xmm0" % off_str, j + 1 if j >= 0 else 0)
        check("T1 权重带尾 +0x%s ← [%s] movss 对" % (off_str, src), j >= 0 and k > j, "")
        if j >= 0 and k > j:
            idx = k
    b346 = fn_text(disasm_fn(pe, 0x6F343460))
    check("T1 FUN_6f343460 1.0f/0 前奏 imm", "[esi + 0x570], 0x3f800000" in b346 and "[esi + 0x58c], 0" in b346, "")

    # ---- T2 槽读体 ----
    for va, slot in ((0x6F343150, 7), (0x6F3431C0, 8), (0x6F342890, 8)):
        t = fn_text(disasm_fn(pe, va))
        check("T2 FUN_%08x 读 HCAMERA [ecx+0x34] slot=%d" % (va, slot),
              ("dword ptr [ecx + 0x34]" in t) and (("mov edx, %d" % slot) in t) and ("0x6f18ea90" in t),
              t.split("\n")[2] if t else "none")

    # ---- T3 FUN_6f341a70 维持核（定长转录：体内中段 ret 后续跑，func_end 低估实证）----
    body = fn_text(disasm_range(pe, 0x6F341A70, 0x1F4))
    for anchor in ("+ 0x528]", "+ 0x52c]", "+ 0x534]", "+ 0x538]", "+ 0x540]", "+ 0x544]",
                   "+ 0x4d0]", "+ 0x4d8]", "+ 0x4cc]", "+ 0x4d4]",
                   "+ 0x54c]", "+ 0x550]", "+ 0x558]", "+ 0x55c]",
                   "+ 0x564]", "+ 0x568]",
                   "0x6fa5390c", "0x6f76fab0", "0x6fa53908", "lea ebx, [ecx + 0x570]",
                   "0xaaaaaaab", "mulss xmm0, dword ptr [0x6fa5390c]",
                   "cmp edi, 9", "divss xmm0, xmm5", "fmul", "add ebx, 4",
                   "movss dword ptr [esi + 8], xmm0",
                   "addss xmm0, dword ptr [esi]", "addss xmm0, dword ptr [esi + 4]"):
        check("T3 0x6f341a70 锚 %s" % anchor, anchor in body, "")
    check("T3 0x6f341a70 ret 8", "ret 8" in body, "")
    for dead in ("+ 0x530]", "+ 0x53c]", "+ 0x548]"):
        check("T3 ×z 臂 %s 零字节引用（z≡0 编译消去）" % dead, dead not in body, "")

    # ---- T4 全局静态初值 ----
    check("T4 [0x6fa53908]=2 落 .rdata", u32(pe, 0x6FA53908) == 2 and sec_name(pe, 0x6FA53908) == ".rdata",
          "%s/%s" % (u32(pe, 0x6FA53908), sec_name(pe, 0x6FA53908)))
    check("T4 [0x6fa5390c]=500.0f 落 .rdata", f32(pe, 0x6FA5390C) == 500.0 and sec_name(pe, 0x6FA5390C) == ".rdata",
          "%r/%s" % (f32(pe, 0x6FA5390C), sec_name(pe, 0x6FA5390C)))
    check("T4 [0x6fa53910]=2.0f（权重角）", f32(pe, 0x6FA53910) == 2.0, "%r" % f32(pe, 0x6FA53910))
    check("T4 [0x6fa53914]=3.0f（权重边）", f32(pe, 0x6FA53914) == 3.0, "%r" % f32(pe, 0x6FA53914))
    check("T4 [0x6fa53918]=2.0f（权重中心）", f32(pe, 0x6FA53918) == 2.0, "%r" % f32(pe, 0x6FA53918))
    check("T4 wrap 2π [0x6fb5945c]", abs(f32(pe, 0x6FB5945C) - 6.2831855) < 1e-5, "%r" % f32(pe, 0x6FB5945C))
    check("T4 wrap 1/(2π) [0x6fb59440]", abs(f32(pe, 0x6FB59440) - 0.15915494) < 1e-5, "%r" % f32(pe, 0x6FB59440))
    check("T4 平滑域 [0x6fb69704]=1000.0f 静态预置", f32(pe, 0x6FB69704) == 1000.0, "%r" % f32(pe, 0x6FB69704))

    # ---- T5 RNG 词流 ----
    tbl = [u32(pe, 0x6F964E48 + 4 * i) for i in range(64)]
    tbl_hex = " ".join("%08x" % v for v in tbl)
    check("T5 词表 64 dword 头", tbl[0] == 0x9927148E and tbl[1] == 0x08C7AAFD and tbl[63] == 0xEA31D600,
          tbl_hex[:48] + "…")
    rng = fn_text(disasm_fn(pe, 0x6F199400))
    for anchor in ("mov edx, dword ptr [eax + 4]", "movzx edi, dl",
                   "shr edx, 0x10", "shr esi, 8", "shr ecx, 0x18",
                   "sub edx, 0xc", "add edx, 0xd4",
                   "sub ecx, 4", "add ecx, 0xbc",
                   "sub esi, 0x18", "add esi, 0xec",
                   "sub edi, 0x1c", "add edi, 0xf4",
                   "rol ebx, 1", "rol dword ptr [ebp - 4], 2", "rol eax, 3",
                   "+ 0x6f964e48]"):
        check("T5 FUN_6f199400 %s" % anchor, anchor in rng, "")
    seed = fn_text(disasm_fn(pe, 0x6F1AE7E0))
    for anchor in ("0x22b63cbf", "0x4325c53f", "0x3521cfb3", "0xae4c415d",
                   "imul eax, edx, 0x3b", "imul eax, edx, 0x3d", "imul eax, eax, 0x35",
                   "shl esi, 0xa", "shl ecx, 2", "shl ecx, 0x12", "shl eax, 0x1a",
                   "shl eax, 4", "mov dword ptr [ebx], edi", "mov dword ptr [ebx + 4], esi"):
        check("T5 FUN_6f1ae7e0 %s" % anchor, anchor in seed, "")

    # ---- T6 HLISTENER/HCAMERA 注册站 slot 表 ----
    m850 = fn_text(disasm_fn(pe, 0x6F346850, cap=0x140))
    stations_850 = [
        ("mov edx, 8", "push 0x6f342020", "mov ecx, dword ptr [esi + 0x40]"),
        ("xor edx, edx", "push 0x6f02f430", "lea eax, [esi + 0x174]"),
        ("mov edx, 1", "push 0x6f02f430", "lea eax, [esi + 0xfc]"),
        ("mov edx, 3", "push 0x6f02f430", "lea eax, [esi + 0x12c]"),
        ("mov edx, 2", "push 0x6f341ea0", "push esi"),
        ("mov edx, 4", "push 0x6f02f430", "lea eax, [esi + 0x144]"),
        ("mov edx, 5", "push 0x6f02f430", "lea eax, [esi + 0x18c]"),
        ("mov edx, 6", "push 0x6f344d80", "lea eax, [esi + 0x15c]"),
        ("mov edx, 7", "push 0x6f341f10", "0xbf800000"),
    ]
    for i, (a, b, c) in enumerate(stations_850):
        check("T6 FUN_6f346850 站%d (%s / %s)" % (i, a, b), a in m850 and b in m850 and c in m850, "")
    check("T6 FUN_6f346850 容器=[cam+0x40] 全站", m850.count("[esi + 0x40]") >= 9, "%d" % m850.count("[esi + 0x40]"))
    check("T6 FUN_6f346850 mode2 换臂门", "cmp dword ptr [esi + 0x38], 2" in m850, "")

    m730 = fn_text(disasm_fn(pe, 0x6F346730, cap=0x120))
    check("T6 FUN_6f346730 清 [cam+0x40] slot8(slot edx=8)", "mov edx, 8" in m730 and "push 0" in m730, "")
    check("T6 FUN_6f346730 清站含 edx=7 与 edx=6", "mov edx, 7" in m730 and "mov edx, 6" in m730, "")
    check("T6 FUN_6f346730 [cam+0x5c] slot1←FUN_6f341d10",
          "mov edx, 1" in m730 and "push 0x6f341d10" in m730 and "[esi + 0x5c]" in m730, "")
    check("T6 FUN_6f346730 [cam+0x5c] slot4←FUN_6f341c70 (eb80)",
          "mov edx, 4" in m730 and "push 0x6f341c70" in m730 and "0x6f18eb80" in m730, "")

    sh = fn_text(disasm_fn(pe, 0x6F346130))
    check("T6 FUN_6f346130 提交壳=[cam+0x3c] slot0 FUN_6f18ec20",
          "[ecx + 0x3c]" in sh and "xor edx, edx" in sh and "0x6f18ec20" in sh, sh.replace("\n", " | ")[:120])

    m2db0 = fn_text(disasm_fn(pe, 0x6F342DB0, cap=0x160))
    check("T6 FUN_6f342db0 HCAMERA slot7/8 清站", "mov edx, 8" in m2db0 and "mov edx, 7" in m2db0
          and "0x6f18ecb0" in m2db0 and "[esi + 0x40]" in m2db0, "")

    # ---- T7 FUN_6f342020 tick 面序 ----
    tick = fn_text(disasm_fn(pe, 0x6F342020, cap=0x700))
    seq = ["0x6f03b720", "0x6f666d50", "0x6f045740", "0x6f1a93f0", "0x6f341a70",
           "0x6f03adf0", "0x6f03b630", "0x6f8811e0", "0x6f346130"]
    for anchor in seq:
        check("T7 FUN_6f342020 调 %s" % anchor, anchor in tick, "")
    check("T7 rotate 合成读 +0x4ac (lea ecx,[edi+0x4ac]→FUN_6f045740)",
          "lea ecx, [edi + 0x4ac]" in tick, "")
    check("T7 rotate 合成中心/偏移读 0x488/0x494 族",
          all(x in tick for x in ("[edi + 0x488]", "[edi + 0x498]", "[edi + 0x494]")), "")
    check("T7 边界钳站 0x6f3421ee (call 0x6f341a70)", "call 0x6f341a70" in tick, "")
    check("T7 param 盖戳 [ecx+0x5a0]", "[edi + 0x5a0]" in tick or "[ecx + 0x5a0]" in tick, "")
    check("T7 锁定偏移仅跟随支 +0x50..+0x58", all(x in tick for x in ("[edi + 0x50]", "[edi + 0x54]", "[edi + 0x58]")), "")
    check("T7 噪声门 [edi+0x1e4]/vertOnly 0x1e8/θ 0x244/mag 0x2dc/z=min",
          all(x in tick for x in ("[edi + 0x1e4]", "[edi + 0x1e8]", "[edi + 0x244]", "[edi + 0x2dc]")), "")
    check("T7 平滑尾守卫+模板 movss init (0x6fbe634c 门→[0x6fb69704] 族)",
          all(x in tick for x in ("cmp dword ptr [0x6fbe634c]", "movss dword ptr [0x6fb69704]",
                                  "movss dword ptr [0x6fb69708]", "movss dword ptr [0x6fb6970c]",
                                  "0x6f951eb4", "call 0x6f0e3510", "call 0x6f771f7a")), "")
    check("T7 平滑模板值 0x6f951eb4..ec4 = 1000.0/0.8/0.15/10.0/1.5",
          f32(pe, 0x6F951EB4) == 1000.0 and abs(f32(pe, 0x6F951EB8) - 0.8) < 1e-6
          and abs(f32(pe, 0x6F951EBC) - 0.15) < 1e-6 and f32(pe, 0x6F951EC0) == 10.0
          and abs(f32(pe, 0x6F951EC4) - 1.5) < 1e-6,
          "%r %r %r %r %r" % (f32(pe, 0x6F951EB4), f32(pe, 0x6F951EB8), f32(pe, 0x6F951EBC),
                              f32(pe, 0x6F951EC0), f32(pe, 0x6F951EC4)))

    # ---- T8 FloatModifier 与载体 vtable ----
    vts = {
        0x6F952910: [0x6F031FB0, 0x6F03ABC0, 0x6F043E10, 0x6F043D80, 0x6F043E40, 0x6F043E60],
        0x6F98B2CC: [0x6F031FB0, 0x6F340F40, 0x6F043E10, 0x6F043D80, 0x6F043E40, 0x6F043E60, 0x6F0457D0],
        0x6F98B2EC: [0x6F031FB0, 0x6F340FA0, 0x6F043E10, 0x6F043D80, 0x6F043E40, 0x6F043E60, 0x6F03F380],
        0x6F95214C: [0x6F031FB0, 0x6F02EEA0, 0x6FA6B534, 0x6F02EDE0],
    }
    for vt, expect in vts.items():
        got = [u32(pe, vt + 4 * i) for i in range(len(expect))]
        check("T8 vtable 0x%08x 成员" % vt, got == expect, " ".join("%08x" % g for g in got))

    # ---- T9 类名/分配标签 ----
    fmod = fn_text(disasm_fn(pe, 0x6F03AF40))
    sprop = pe.cstr(u32_addr := 0x6F952930)
    check("T9 FUN_6f03af40 分配标签 FloatProp.cpp:0x77 0x10 字节",
          sprop == "FloatProp.cpp" and "push 0x77" in fmod and "push 0x10" in fmod
          and "push 0x6f952930" in fmod and "call 0x6f120628" in fmod, "str=%r" % sprop)
    check("T9 FUN_6f03af40 FloatModifier::vftable 安装 0x6f952910",
          "mov dword ptr [esi], 0x6f952910" in fmod and "call 0x6f0454d0" in fmod, "")
    hc = fn_text(disasm_fn(pe, 0x6F18FAE0))
    s_hcam = pe.cstr(0x6F964AB8)
    check("T9 HCAMERA 容器 ctor 0x170",
          s_hcam == "HCAMERA" and "push 0x170" in hc and "push 0x6f964ab8" in hc, "str=%r" % s_hcam)
    hl = fn_text(disasm_fn(pe, 0x6F8784F0))
    s_hlis = pe.cstr(0x6FA67A88)
    check("T9 HLISTENER 容器 ctor 0x70",
          s_hlis == "HLISTENER" and "push 0x70" in hl and "push 0x6fa67a88" in hl, "str=%r" % s_hlis)

    # ---- T10 ⑤ 到期面 ----
    adv = fn_text(disasm_fn(pe, 0x6F11F280))
    check("T10 FUN_6f11f280 到期门 comiss [entry+4] jae 提前返回",
          "comiss xmm0, dword ptr [eax + 4]" in adv and "jae" in adv, "")
    check("T10 FUN_6f11f280 脏旗/最小步/计数/观察者",
          all(x in adv for x in ("or dword ptr [eax + 0x10], 0x10000",
                                 "movss xmm0, dword ptr [0x6fb59394]",
                                 "inc dword ptr [edi + 0x50]", "call 0x6f10aa60",
                                 "call 0x6f108da0", "test byte ptr [ecx + 0x12], 1")), "")
    rst = fn_text(disasm_fn(pe, 0x6F109F60))
    check("T10 FUN_6f109f60 复位三写 (+0x44=0.0f/+0x48=-1/+0x4c=0)",
          all(x in rst for x in ("call 0x6f1a76f0", "mov eax, dword ptr [0x6fbb81d4]",
                                 "[esi + 0x44], eax", "[esi + 0x48], 0xffffffff",
                                 "[esi + 0x4c], 0")), "")
    rel = fn_text(disasm_fn(pe, 0x6F346FF0, cap=0x500))
    check("T10 FUN_6f346ff0 +0x4c0 句柄释放尾站(代际 entry+0x18==handle[3]→vt+8→清 0)",
          "+ 0x4c0]" in rel and "0x18" in rel, "")

    # ---- T11 记录同步链 ----
    sync = fn_text(disasm_fn(pe, 0x6F13F240, cap=0x300))
    check("T11 FUN_6f13f240 世界相机计数/数组 [ebx+0x4548]/[ebx+0x454c]",
          "[ebx + 0x4548]" in sync and "[ebx + 0x454c]" in sync and "add edi, 0x60" in sync, "")
    check("T11 FUN_6f13f240 stride 0x35 dwords (lea edi,[edi+0xd4])", "[edi + 0xd4]" in sync, "")
    walk = fn_text(disasm_fn(pe, 0x6F77C2F0))
    check("T11 FUN_6f77c2f0 相机步进 0xdc→FUN_6f77c560",
          "add ebx, 0xdc" in walk and "call 0x6f77c560" in walk, "")
    trk = fn_text(disasm_fn(pe, 0x6F77C560, cap=0x200))
    check("T11 FUN_6f77c560 轨迹采样 0x6f77a940/0x6f77d3d0 + slot7/8 写站",
          "0x6f77a940" in trk and "0x6f77d3d0" in trk and "0x6f18ec20" in trk and "0x6f18ed50" in trk, "")
    check("T11 FUN_6f77c560 slot7 站 0x6f77c626 / slot8 站 0x6f77c6ad (mov edx,7/8)",
          "mov edx, 7" in trk and "mov edx, 8" in trk, "")

    # ---- T12 natives 体级 join ----
    for va, rdr in ((0x6F1E1930, "0x6f343150"), (0x6F1E1AE0, "0x6f3431c0")):
        t = fn_text(disasm_fn(pe, va))
        check("T12 native 0x%08x 链→%s" % (va, rdr),
              all(x in t for x in ("0x6f34f3a0", "0x6f34da20", rdr)), "")

    npass = sum(1 for _, ok, _ in RESULTS if ok)
    nfail = sum(1 for _, ok, _ in RESULTS if not ok)
    lines = []
    lines.append("CAM-EV4 静态探针（2026-12-12，battle 台账 R267） Game.dll sha256=%s" % pe.sha256)
    lines.append("")
    for name, ok, detail in RESULTS:
        lines.append("  [%s] %s%s" % ("PASS" if ok else "FAIL", name, ("  — %s" % detail) if detail else ""))
    lines.append("")
    lines.append("T5 词表 0x6f964e48 前 64 dword：")
    lines.append("  " + tbl_hex)
    lines.append("")
    lines.append("[Summary] PASS=%d FAIL=%d" % (npass, nfail))
    summary = "\n".join(lines) + "\n"

    print(summary)
    if nfail:
        print("FAIL>0, refusing to write summary")
        return
    if len(sys.argv) > 1 and sys.argv[1] == "--write":
        with open(os.path.join(ROOT, SUMMARY_REL), "w", encoding="utf-8", newline="\n") as f:
            f.write(summary)
        digest = hashlib.sha256(summary.encode("utf-8")).hexdigest()
        print("summary written: %s sha256=%s" % (SUMMARY_REL, digest))
    elif len(sys.argv) > 1 and sys.argv[1] == "--check":
        path = os.path.join(ROOT, SUMMARY_REL)
        disk = open(path, "rb").read().decode("utf-8")
        same = disk == summary
        print("--check:", "IDENTICAL" if same else "MISMATCH")
        sys.exit(0 if same else 1)


if __name__ == "__main__":
    main()
