#!/usr/bin/env python3
"""E-0056：G1 渲染初始化链收尾（零桥本地线）。

E-0022 二轮后六项未决的收口刀：
  ① FUN_6f0e50a0 体（gamma 存值）；
  ② FUN_6f0e7750 的 param_1 换算源——E8 调用方扫描 + 调用点前实参装载解码；
  ③ FUN_6f0e3160 / FUN_6f0e3050 / FUN_6f155290 初始化链三环节体；
  ④ 消息循环拥有者——GetMessageA/PeekMessageA/DispatchMessageA IAT 槽引用扫描 + 宿主定界；
  ⑤ 0x6f95d96c 虚表整表与归属类（vtable 槽 → 表头 → [头-4]=COL → TypeDescriptor 名）；
  ⑥ GL 生僻常量对照公开 gl.h 值表（公开标准值仅作比对，命中标高置信，未命中留开）。

零桥纪律：解码器复用 E-0049 并集（probe_e0046_boot_outer）+ 本刀
decode_function 复用自 probe_e0054_inherits_delegates（本仓已入库模块）；
不改动共用文件。输出：evidence/summaries/e0056-render-tail.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
import probe_e0046_boot_outer as e46  # noqa: E402
from probe_e0054_inherits_delegates import (  # noqa: E402
    IMAGE_BASE, decode_function)
import parse_e0034_war3load as o34  # noqa: E402 (modrm 助手/REGS)

# ── 本刀解码扩展：SSE/前缀族 f3/f2/66 + 0F（E-0052 未决⑦缺口，仅收在本探针）──
SSE_NAMES = {  # op2 → (前缀 f3, 前缀 f2, 前缀 66) 助记符
    0x10: ("movss", "movsd", "movupd"), 0x11: ("movss", "movsd", "movupd"),
    0x28: ("movaps", "movapd", "movdqa"), 0x29: ("movaps", "movapd", "movdqa"),
    0x2A: ("cvtsi2ss", "cvtsi2sd", "cvtpd2dq"),
    0x2C: ("cvttss2si", "cvttsd2si", "cvttpd2dq"),
    0x2D: ("cvtss2si", "cvtsd2si", "cvtdq2pd"),
    0x5A: ("cvtss2sd", "cvtsd2ss", "cvtpd2ps"),
    0x58: ("addss", "addsd", "addpd"), 0x59: ("mulss", "mulsd", "mulpd"),
    0x5C: ("subss", "subsd", "subpd"), 0x5E: ("divss", "divsd", "divpd"),
    0x5F: ("maxss", "maxsd", "maxpd"), 0x5D: ("minss", "minsd", "minpd"),
    0x6E: ("movd", "movd", "movdq2q"), 0x7E: ("movq", "movq", "movd"),
    0xD6: ("movq2dq", "movdq2q", "movq"), 0xEF: ("pxor", "pxor", "pxor"),
    0x12: ("movsldup", "movlpd", "movlpd"), 0x16: ("movshdup", "movhpd", "movhpd"),
}
XMM = ["xmm%d" % i for i in range(8)]


def decode_one56(b, i, va):
    """E-0049 并集 + 本刀 SSE 前缀族（f3/f2/66+0F）。长度=3+modrm 恒准。"""
    if b[i] in (0xF3, 0xF2, 0x66) and b[i + 1] == 0x0F and b[i + 2] in SSE_NAMES:
        pre, op2 = b[i], b[i + 2]
        idx = {0xF3: 0, 0xF2: 1, 0x66: 2}[pre]
        name = SSE_NAMES[op2][idx]
        n, mod, rm, _reg = o34.modrm_len(b, i + 3)
        _n, mod2, reg2, rm2, disp2 = o34.modrm_parts(b, i + 3)
        gpr = op2 in (0x2C, 0x2D)  # cvttss2si/cvtss2si：目标为整数寄存器
        if mod == 3:
            src = o34.REGS[rm] if gpr else XMM[rm]
            dst = o34.REGS[reg2] if gpr else XMM[reg2]
            return 3 + n, name, "%s, %s" % (dst, src)
        mem = o34.render_mem(mod2, rm2, disp2,
                             b[i + 4] if mod2 != 3 and rm2 == 4 else None)
        if op2 in (0x11, 0x29):  # xmm → mem
            return 3 + n, name, "%s, %s" % (mem, XMM[reg2])
        dst = o34.REGS[reg2] if gpr else XMM[reg2]
        return 3 + n, name, "%s, %s" % (dst, mem)
    return _orig_decode_one46(b, i, va)


_orig_decode_one46 = e46.decode_one46
e46.decode_one46 = decode_one56  # 仅本进程内生效，不改共用文件；
# probe_e0054.decode_function 内部同样经 e46 模块对象属性调用，故同受补丁。

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0056-render-tail.txt"

FUNCS = [0x6F0E50A0, 0x6F0E3160, 0x6F0E3050, 0x6F155290]
GAMMA_SETTER = 0x6F0E7750
VT_SLOT = 0x6F95D96C
MSG_IMPORTS = ("GetMessageA", "PeekMessageA", "DispatchMessageA")

# 公开 gl.h（GL 1.1 标准头）常量值表——仅作比对期望，非本档结论来源。
GL_H = {
    0x0B44: "GL_CULL_FACE", 0x0B50: "GL_LIGHTING", 0x0B57: "GL_COLOR_MATERIAL",
    0x0B60: "GL_FOG", 0x0B62: "GL_FOG_DENSITY", 0x0B63: "GL_FOG_START",
    0x0B64: "GL_FOG_END", 0x0B65: "GL_FOG_MODE", 0x0B66: "GL_FOG_COLOR",
    0x0B71: "GL_DEPTH_TEST", 0x0C11: "GL_SCISSOR_TEST",
    0x0404: "GL_FRONT", 0x0405: "GL_BACK", 0x0408: "GL_FRONT_AND_BACK",
    0x1200: "GL_AMBIENT", 0x1201: "GL_DIFFUSE", 0x1202: "GL_SPECULAR",
    0x1203: "GL_POSITION", 0x1204: "GL_SPOT_DIRECTION",
    0x1207: "GL_CONSTANT_ATTENUATION", 0x1208: "GL_LINEAR_ATTENUATION",
    0x8037: "GL_POLYGON_OFFSET_FILL", 0x4000: "GL_LIGHT0",
    0x8074: "GL_VERTEX_ARRAY",
}
E0022_RARE = [0xB50, 0xB60, 0xB57, 0xB71, 0xC11, 0x8037, 0x404, 0x405]
E0022_FOG_LABELS = {0xB63: "DENSITY", 0xB64: "START", 0xB62: "END"}  # E-0022 登记标签


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    raw = DLL.read_bytes()
    pe = Pe(DLL)
    assert pe.image_base == IMAGE_BASE, hex(pe.image_base)
    tva_rva, tra, trs = pe.text_span()
    tva = IMAGE_BASE + tva_rva
    blob = pe.data[tra:tra + trs]
    text_lo, text_hi = tva, tva + len(blob)

    def u32va(va):
        return struct.unpack_from("<I", pe.data, pe.off(va - IMAGE_BASE))[0]

    def cstrva(va):
        off = pe.off(va - IMAGE_BASE)
        e = pe.data.index(b"\0", off)
        return pe.data[off:e].decode("latin1")

    def in_text(v):
        return text_lo <= v < text_hi

    slot_names = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            slot_names[slot] = ("%s!%s" % (dll.split('.')[0], k)
                                if kind == "name" else "%s!#%s" % (dll, k))

    def note(mnem, args):
        if args.startswith("[0x") and args.endswith("]"):
            va = int(args[3:-1], 16)
            return "  ; %s" % slot_names[va] if va in slot_names else ""
        if args.startswith("0x") and mnem in ("call", "jmp"):
            va = int(args, 16)
            return "  ; thunk %s" % slot_names[va] if va in slot_names else ""
        return ""

    lines = []
    def emit(s=""):
        lines.append(s)

    emit("# E-0056 G1 渲染初始化链收尾（probe_e0056_render_tail.py 确定性重生成）")
    emit("# 身份：Game.dll 长度=%d sha256=%s" % (len(raw), hashlib.sha256(raw).hexdigest()))
    emit("# .text va=0x%x rsize=0x%x；解码器=E-0049 并集（e46）；decode_function=E-0054 模块复用" % (tva, trs))
    emit()

    # ── ①③ 四体解码 ────────────────────────────────────────────
    bodies = {}
    for a in FUNCS:
        f = decode_function(blob, tva, a)
        bodies[a] = f
    emit("## ①③ 四体定界")
    emit()
    emit("| 入口 | 跨度 | 指令 | ret | 直接调用 | CC | 未解码 |")
    emit("|---|---|---|---|---|---|---|")
    for a in FUNCS:
        f = bodies[a]
        calls = [t for _, t in f["calls"]]
        emit("| 0x%08x | 0x%x..0x%x (%dB) | %d | %d | %s | %s | %d |" % (
            a, f["lo"], f["hi"], f["span"], len(f["instrs"]), len(f["rets"]),
            ",".join("0x%x" % c for c in calls) or "—",
            "Y" if f["cc_pad"] else "n", len(f["undecodable"])))
    emit()
    for a in FUNCS:
        f = bodies[a]
        emit("### FUN_%08x" % a)
        for _, why in f["undecodable"]:
            emit("  [未解码] %s" % why)
        for va in sorted(f["instrs"]):
            n, hx, mnem, args = f["instrs"][va]
            emit("  %08x  %-24s %-8s %s%s" % (va, hx, mnem, args, note(mnem, args)))
        if f["cc_pad"]:
            emit("  ; ret 后 CC 填充=函数尾证据")
        emit()

    # ── ② gamma setter 调用方与实参源 ──────────────────────────
    callers = e46.find_e8_callers(blob, tva_rva, GAMMA_SETTER - IMAGE_BASE)
    callers = [IMAGE_BASE + c for c in callers]
    emit("## ② FUN_6f0e7750 调用方（E8 直调扫描：%d 处——零直调）" % len(callers))
    emit()
    emit("零 E8 直调 + ⑤ 节证明 0x6f0e7750 即 vtable 0x6f95d960 槽 7：param_1 由虚调方")
    emit("（call [reg+0x1c] 形态）装载——静态间接调用点扫描噪声大，换算源留未决。")
    emit()
    for site in callers:
        host_rva, why = e46.find_host(blob, tva_rva, site - IMAGE_BASE)
        emit("- 调用点 0x%08x 宿主 %s（%s）" % (
            site, ("0x%08x" % (IMAGE_BASE + host_rva)) if host_rva else "?", why))
        if not host_rva:
            continue
        hf = decode_function(blob, tva, IMAGE_BASE + host_rva)
        seq = sorted(hf["instrs"])
        idx = [i for i, va in enumerate(seq) if va == site]
        if idx:
            lo = max(0, idx[0] - 8)
            for va in seq[lo:idx[0] + 1]:
                n, hx, mnem, args = hf["instrs"][va]
                emit("    %08x  %-8s %s" % (va, mnem, args))
        emit()
    emit()

    # ── ④ 消息循环 IAT 槽引用 ──────────────────────────────────
    emit("## ④ GetMessageA/PeekMessageA/DispatchMessageA 调用点（IAT 槽 FF15/FF25 扫描）")
    emit()
    slots = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            name = k if kind == "name" else "#%s" % k
            if name in MSG_IMPORTS:
                slots[name] = slot
    for name in MSG_IMPORTS:
        assert name in slots, name + " 不在导入表"
    for name, slot in sorted(slots.items(), key=lambda x: x[1]):
        emit("### %s IAT 槽 0x%08x" % (name, slot))
        pat_call = bytes([0xFF, 0x15]) + struct.pack("<I", slot)
        pat_jmp = bytes([0xFF, 0x25]) + struct.pack("<I", slot)
        hits = []
        for pat, kind in ((pat_call, "call"), (pat_jmp, "jmp")):
            pos = 0
            while True:
                i = blob.find(pat, pos)
                if i < 0:
                    break
                hits.append((tva + i, kind))
                pos = i + 1
        if not hits:
            emit("  （.text 无直接引用——经包装/间接）")
        for va, kind in hits:
            host_rva, why = e46.find_host(blob, tva_rva, va - IMAGE_BASE)
            emit("  %s 0x%08x 宿主 %s（%s）" % (
                kind, va, ("0x%08x" % (IMAGE_BASE + host_rva)) if host_rva else "?", why))
        emit()
    # 消息循环宿主全解
    ml = decode_function(blob, tva, 0x6F148960)
    emit("### 消息循环宿主 FUN_6f148960（PeekMessageA+GetMessageA 双泵，%d 指令）" % len(ml["instrs"]))
    for va in sorted(ml["instrs"]):
        n, hx, mnem, args = ml["instrs"][va]
        emit("  %08x  %-24s %-8s %s%s" % (va, hx, mnem, args, note(mnem, args)))
    emit()
    emit("### DispatchMessageA 站点 0x6f1533e3 上下文（宿主定界候选尽；前邻同参调用=TranslateMessageA@0x6f94e854）")
    doff = 0x6F1533E3 - tva
    emit("  字节回看 0x30：%s" % blob[doff - 0x30:doff + 6].hex(" "))
    emit("  泵形态：lea eax,[ebp-0x20]; push eax; call [TranslateMessageA]; lea eax,[ebp-0x20]; push eax; call [DispatchMessageA]")
    emit()
    emit()

    # ── ⑤ vtable 0x6f95d96c 归属 ───────────────────────────────
    emit("## ⑤ vtable 槽 0x%08x 整表与 RTTI 归属" % VT_SLOT)
    emit()
    off = VT_SLOT - IMAGE_BASE
    start = off
    for _ in range(0x100):  # 回扫上限 0x400B，防相邻表连环
        prev = u32va(IMAGE_BASE + start - 4)
        if in_text(prev):
            start -= 4
        else:
            break
    end = off
    while in_text(u32va(IMAGE_BASE + end)):
        end += 4
    slots_v = [u32va(IMAGE_BASE + v) for v in range(start, end, 4)]
    emit("表头 0x%08x（含 [头-4]=0x%08x），%d 槽，槽 0x%08x 为第 %d 槽" % (
        IMAGE_BASE + start, u32va(IMAGE_BASE + start - 4),
        len(slots_v), VT_SLOT, (VT_SLOT - IMAGE_BASE - start) // 4))

    def sec_name(va):
        r = va - IMAGE_BASE
        for name, sv, span, ra, rs in pe.sections:
            if sv <= r < sv + span:
                return name
        return None

    col_va = u32va(IMAGE_BASE + start - 4)
    col_name = None
    if sec_name(col_va) in (".rdata", ".data"):
        sig, off_, cd, td_rva, chd_rva = struct.unpack_from(
            "<IIIII", pe.data, pe.off(col_va - IMAGE_BASE))
        emit("COL@0x%08x：signature=0x%x（x86=0）offset=0x%x cdOffset=0x%x TD_RVA=0x%x CHD_RVA=0x%x" % (
            col_va, sig, off_, cd, td_rva, chd_rva))
        td_field = td_rva
        if not (0 < td_field < len(pe.data)):  # VA 形态（本档实测；E-0004 记 RVA——勘误候选）
            td_field = td_rva - IMAGE_BASE
        if sig == 0 and 0 < td_field < len(pe.data) and sec_name(IMAGE_BASE + td_field):
            try:
                td_va = IMAGE_BASE + td_field
                name = cstrva(td_va + 8)
                col_name = name
                emit("TypeDescriptor@0x%08x → 类名 = %s" % (td_va, name))
            except ValueError:
                emit("（TD 名串越节，归属未定）")
        else:
            emit("（COL 字段校验不过：sig≠0 或 TD_RVA 越节——归属未定）")
    else:
        emit("（[头-4]=0x%08x 非 .rdata/.data 指针，RTTI 归属未定）" % col_va)
    for i, v in enumerate(slots_v):
        mark = "  ← 0x6f95d96c（FUN_6f0e74e0 设备总装所在槽）" if IMAGE_BASE + start + 4 * i == VT_SLOT else ""
        emit("  槽%-3d 0x%08x%s" % (i, v, mark))
    emit()

    # ── ⑥ GL 常量对照 ─────────────────────────────────────────
    emit("## ⑥ E-0022 生僻 GL 原值 × 公开 gl.h 值表")
    emit()
    for v in E0022_RARE:
        emit("- 0x%x → %s" % (v, GL_H.get(v, "未命中（留开，不按行业常识命名）")))
    emit()
    emit("### 勘误候选：E-0022 雾参数标签 × gl.h 对照")
    for v, label in sorted(E0022_FOG_LABELS.items()):
        emit("- 0x%x：E-0022 标 %s；gl.h 为 %s" % (v, label, GL_H.get(v, "?")))
    emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("written:", OUT, len(lines), "lines")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
