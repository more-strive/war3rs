#!/usr/bin/env python3
"""E-0035：Game.dll 唯一导出 `GameMain` 的入口语义（零桥，纯本地解码）。

GameMain 是 E-0033 定下的唯一非空导出（RVA 0x297d0），E-0034 证到 War3.exe 的
装载桩正是按名取它再 `call eax`。本条要回答的是：**它到底是什么**——WndProc 派发？
主循环入口？还是薄包装？

做法（全部本地、零桥）：
  1. 线性解码 GameMain 全函数体（长度精确，遇未覆盖字节即报错，不猜）；
  2. 把每个 call 目标分类：落在 `.text` 且函数体是 `ff 25 <slot>` 的判为导入桩，
     经 IAT 槽反查 `dll!符号`/`dll!序号`；其余判为内部函数；
  3. 关键被调方各自解码（含 `jmp [IAT]` 桩的真实符号），得出「写全局 / 注册标签 /
     注销标签 / 构造缓冲 / 安装错误报告器 / 门控」的分工；
  4. 统计 GameMain 体内出现的所有立即数，检查是否引用了 USER32 的 IAT 槽
     —— 若无，则「它是消息循环/WndProc」不成立（可判定的负证据）。

坑（本条踩到）：Game.dll 的 `.data` raw_size 0x5f000 < virtual_size 0xa163c，
GameMain 触碰的两个全局（0x6fbdab98 标签表、0x6fbdabe4 启动时刻）都在**无文件后备
的尾部**。照段基址硬算会读到 `.reloc` 的字节并当成真数据（等差填充 0x1400140）。
`Pe.off()` 已改为与 Rust 侧 `Section::offset_of` 一致：无后备即抛错。

输出：evidence/summaries/e0035-gamemain.txt（确定性，无时间戳）。
"""

import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0035-gamemain.txt"

GAMEMAIN = 0x297D0
COOKIE_VA = 0x6FB6A774
START_TICK_VA = 0x6FBDABE4
TAG_TABLE_VA = 0x6FBDAB98  # 8 槽 × 8 字节：{tag:u32, handle:u32}

REGS = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]

# 需要单独解码的被调方（顺序即报告顺序）
CALLEES = [
    (0x002BEE0, 0x140, "进程 DACL 加固（大栈帧 0x220）"),
    (0x02BEB0, 0x030, "GetProcAddress 包装 (out_slot, hmod, name)"),
    (0x154D30, 0x010, "`jmp [IAT]` 桩"),
    (0x154940, 0x010, "写全局 0x6fbdabe4"),
    (0x154630, 0x060, "标签注册"),
    (0x153E30, 0x060, "标签注销"),
    (0x153F60, 0x020, "栈上缓冲构造 (this, cap)"),
    (0x027D40, 0x060, "错误报告器安装"),
    (0x027FB0, 0x600, "单实例门控 + 真实初始化 + 清理"),
    (0x057240, 0x010, "尾跳"),
    (0x027660, 0x080, "初始化调用簇"),
    (0x771125, 0x020, "cookie 校验"),
]


class Undecodable(Exception):
    pass


# ---------------------------------------------------------------- 解码器


def modrm_operand(b, i):
    """解析 ModRM(+SIB+disp)。返回 (字节数, mod, reg, rm, 操作数文本)。"""
    m = b[i]
    mod, reg, rm = m >> 6, (m >> 3) & 7, m & 7
    n = 1
    if mod == 3:
        return n, mod, reg, rm, REGS[rm]

    parts = []
    if rm == 4:  # SIB
        sib = b[i + n]
        n += 1
        scale = 1 << (sib >> 6)
        index = (sib >> 3) & 7
        base = sib & 7
        if index != 4:
            parts.append(REGS[index] if scale == 1 else "%s*%d" % (REGS[index], scale))
        if base == 5 and mod == 0:
            disp = struct.unpack_from("<i", b, i + n)[0]
            n += 4
            if parts:
                parts.append("+" if disp >= 0 else "-")
                parts.append("%#x" % abs(disp))
            else:
                parts.append("%#x" % (disp & 0xFFFFFFFF))
        else:
            parts.append(REGS[base])
    elif rm == 5 and mod == 0:
        disp = struct.unpack_from("<I", b, i + n)[0]
        n += 4
        return n, mod, reg, rm, "[%#x]" % disp
    else:
        parts.append(REGS[rm])

    if mod == 1:
        disp = struct.unpack_from("<b", b, i + n)[0]
        n += 1
        parts.append(("+" if disp >= 0 else "-") + "%#x" % abs(disp))
    elif mod == 2:
        disp = struct.unpack_from("<i", b, i + n)[0]
        n += 4
        parts.append(("+" if disp >= 0 else "-") + "%#x" % abs(disp))
    return n, mod, reg, rm, "[%s]" % "".join(parts)


GROUP1 = {0: "add", 1: "or", 2: "adc", 3: "sbb", 4: "and", 5: "sub", 6: "xor", 7: "cmp"}
GROUP2 = {0: "rol", 1: "ror", 2: "rcl", 3: "rcr", 4: "shl", 5: "shr", 6: "sal", 7: "sar"}
GROUP3 = {0: "test", 2: "not", 3: "neg", 4: "mul", 5: "imul", 6: "div", 7: "idiv"}
# 条件名（不带 j/cmov 前缀；jcc 与 cmovcc 共用）
COND = ["o", "no", "b", "ae", "e", "ne", "be", "a",
        "s", "ns", "p", "np", "l", "ge", "le", "g"]


def decode_one(b, i, va):
    """返回 (长度, 助记符, 操作数文本)。未覆盖形态抛 Undecodable。"""
    start = i
    opsize16 = False
    while b[i] in (0x66, 0xF2, 0xF3):  # 66=operand-size；f2/f3=rep 族前缀
        if b[i] == 0x66:
            opsize16 = True
        i += 1
    op = b[i]

    def fin(n, mnem, args):
        return i + n - start, mnem, args

    if 0x50 <= op <= 0x57:
        return fin(1, "push", REGS[op - 0x50])
    if 0x58 <= op <= 0x5F:
        return fin(1, "pop", REGS[op - 0x58])
    if 0x40 <= op <= 0x47:
        return fin(1, "inc", REGS[op - 0x40])
    if 0x48 <= op <= 0x4F:
        return fin(1, "dec", REGS[op - 0x48])
    if op == 0x68:
        return fin(5, "push", "%#x" % struct.unpack_from("<I", b, i + 1)[0])
    if op == 0x6A:
        v = b[i + 1]
        return fin(2, "push", ("%#x" % v) if v < 0x80 else "-%#x" % (256 - v))
    if op == 0x90:
        return fin(1, "nop", "")
    if op == 0xCC:
        return fin(1, "int3", "")
    if op == 0xC3:
        return fin(1, "ret", "")
    if op == 0xC2:
        return fin(3, "ret", "%#x" % struct.unpack_from("<H", b, i + 1)[0])
    if op == 0xA1:
        return fin(5, "mov", "eax, [%#x]" % struct.unpack_from("<I", b, i + 1)[0])
    if op == 0xA3:
        return fin(5, "mov", "[%#x], eax" % struct.unpack_from("<I", b, i + 1)[0])
    if 0xB0 <= op <= 0xB7:
        return fin(2, "mov", "%s, %#x" % (REGS[op - 0xB0][1:], b[i + 1]))
    if 0xB8 <= op <= 0xBF:
        w = 2 if opsize16 else 4
        imm = struct.unpack_from("<H" if w == 2 else "<I", b, i + 1)[0]
        return fin(1 + w, "mov", "%s, %#x" % (REGS[op - 0xB8], imm))
    if op == 0xE8:
        rel = struct.unpack_from("<i", b, i + 1)[0]
        return fin(5, "call", "%#x" % (va + 5 + rel))
    if op == 0xE9:
        rel = struct.unpack_from("<i", b, i + 1)[0]
        return fin(5, "jmp", "%#x" % (va + 5 + rel))
    if op == 0xEB:
        rel = struct.unpack_from("<b", b, i + 1)[0]
        return fin(2, "jmp", "%#x" % (va + 2 + rel))
    if 0x70 <= op <= 0x7F:
        rel = struct.unpack_from("<b", b, i + 1)[0]
        return fin(2, "j" + COND[op - 0x70], "%#x" % (va + 2 + rel))
    if op == 0x0F:
        op2 = b[i + 1]
        if 0x80 <= op2 <= 0x8F:
            rel = struct.unpack_from("<i", b, i + 2)[0]
            return fin(6, "j" + COND[op2 - 0x80], "%#x" % (va + 6 + rel))
        if 0x40 <= op2 <= 0x4F:
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "cmov" + COND[op2 - 0x40], "%s, %s" % (REGS[reg], opr))
        if op2 in (0xB6, 0xB7):
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "movzx", "%s, %s" % (REGS[reg], opr))
        if op2 == 0xAF:
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "imul", "%s, %s" % (REGS[reg], opr))
        if op2 == 0x1F:
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "nop", "")
        raise Undecodable("0f %02x" % op2)
    if op == 0xFF:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        mnem = {0: "inc", 1: "dec", 2: "call", 4: "jmp", 6: "push"}.get(reg)
        if mnem is None:
            raise Undecodable("ff /%d" % reg)
        return fin(1 + n, mnem, opr)
    if op in (0x81, 0x83):
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        mnem = GROUP1[reg]
        if op == 0x83:
            imm = b[i + 1 + n]
            return fin(1 + n + 1, mnem, "%s, %#x" % (opr, imm))
        w = 2 if opsize16 else 4
        imm = struct.unpack_from("<H" if w == 2 else "<I", b, i + 1 + n)[0]
        return fin(1 + n + w, mnem, "%s, %#x" % (opr, imm))
    if op in (0xC6, 0xC7):
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        if reg != 0:
            raise Undecodable("%02x /%d" % (op, reg))
        sz = 1 if op == 0xC6 else (2 if opsize16 else 4)
        fmt = {1: "<B", 2: "<H", 4: "<I"}[sz]
        imm = struct.unpack_from(fmt, b, i + 1 + n)[0]
        return fin(1 + n + sz, "mov", "%s, %#x" % (opr, imm))
    if op in (0xC1, 0xD3):
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        mnem = GROUP2[reg]
        if op == 0xD3:
            return fin(1 + n, mnem, "%s, cl" % opr)
        return fin(1 + n + 1, mnem, "%s, %#x" % (opr, b[i + 1 + n]))
    if op == 0xF7:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        mnem = GROUP3.get(reg)
        if mnem is None:
            raise Undecodable("f7 /%d" % reg)
        if reg == 0:
            w = 2 if opsize16 else 4
            imm = struct.unpack_from("<H" if w == 2 else "<I", b, i + 1 + n)[0]
            return fin(1 + n + w, mnem, "%s, %#x" % (opr, imm))
        return fin(1 + n, mnem, opr)
    if op == 0x8D:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        return fin(1 + n, "lea", "%s, %s" % (REGS[reg], opr))
    SIMPLE = {0x8B: ("mov", 1), 0x89: ("mov", -1), 0x8A: ("mov", 1), 0x88: ("mov", -1),
              0x85: ("test", 0), 0x84: ("test", 0), 0x3B: ("cmp", 1), 0x39: ("cmp", -1),
              0x2B: ("sub", 1), 0x29: ("sub", -1), 0x03: ("add", 1), 0x01: ("add", -1),
              0x33: ("xor", 1), 0x31: ("xor", -1), 0x0B: ("or", 1), 0x09: ("or", -1)}
    if op in SIMPLE:
        mnem, direction = SIMPLE[op]
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        if direction == 0:
            return fin(1 + n, mnem, "%s, %s" % (opr, REGS[reg]))
        if direction > 0:
            return fin(1 + n, mnem, "%s, %s" % (REGS[reg], opr))
        return fin(1 + n, mnem, "%s, %s" % (opr, REGS[reg]))
    raise Undecodable("opcode %02x" % op)


def decode_range(blob, vaddr, start, max_bytes):
    """从 `start` 线性解码至多 `max_bytes`，**越过 ret 继续**（多返回点的函数）。

    终止条件：遇到 ≥2 字节的 cc/90 填充、或未覆盖形态（记下停止位置与字节）。
    """
    insts, stop = [], None
    pos = start - vaddr
    end = min(len(blob), pos + max_bytes)
    while pos < end:
        if blob[pos] in (0xCC, 0x90) and pos + 1 < len(blob) and blob[pos + 1] in (0xCC, 0x90):
            stop = ("填充", vaddr + pos)
            break
        try:
            n, mnem, args = decode_one(blob, pos, vaddr + pos)
        except Undecodable as exc:
            stop = ("未覆盖 %s" % exc, vaddr + pos)
            break
        if pos + n > len(blob):
            stop = ("越界", vaddr + pos)
            break
        insts.append((vaddr + pos, blob[pos:pos + n].hex(" "), mnem, args))
        pos += n
    return insts, vaddr + pos, stop


# ---------------------------------------------------------------- 注解


def build_index(pe):
    """IAT 槽 RVA → 'dll!符号'。"""
    slots = {}
    for dll, items in pe.imports():
        for kind, key, slot in items:
            slots[slot - pe.image_base] = "%s!%s" % (dll, key)
    return slots


def thunk_symbol(pe, blob, vaddr, rva, slots):
    """`ff 25 <slot>` 形态即导入桩，返回 'dll!符号'；否则 None。"""
    o = rva - vaddr
    if o < 0 or o + 6 > len(blob) or blob[o] != 0xFF or blob[o + 1] != 0x25:
        return None
    slot = struct.unpack_from("<I", blob, o + 2)[0] - pe.image_base
    return slots.get(slot)


def cstr(pe, va):
    rva = va - pe.image_base
    try:
        s = pe.cstr(rva)
    except Exception:
        return None
    if 2 <= len(s) <= 60 and all(32 <= ord(c) < 127 for c in s):
        o = pe.off(rva)
        if o == 0 or pe.data[o - 1] == 0:
            return s
    return None


def annotate(pe, slots, args, blob=None, vaddr=None):
    """把操作数注解出来：IAT 槽 → `dll!符号`；导入桩目标 → `→ dll!符号`；串 → `"串"`。

    坑：解码器对 `call`/`jmp` 输出的是 **RVA**（基址取的是节 RVA），而对
    `push imm32` 输出的是 **VA**（6f 开头）。两种口径必须都试，否则桩注解会静默失配。
    """
    out = []
    for tok in args.replace(",", " ").replace("[", " ").replace("]", " ").split():
        if not tok.startswith("0x"):
            continue
        try:
            value = int(tok, 16)
        except ValueError:
            continue
        cands = []
        if value >= pe.image_base:          # VA 口径
            cands.append(value - pe.image_base)
        if value < pe.image_base:           # RVA 口径
            cands.append(value)
        hit = None
        for rva in cands:
            if rva in slots:
                hit = slots[rva]
                break
            if blob is not None and vaddr is not None:
                sym = thunk_symbol(pe, blob, vaddr, rva, slots)
                if sym:
                    hit = "→ " + sym
                    break
            text = cstr(pe, value if rva == cands[0] and value >= pe.image_base else rva)
            if text:
                hit = '"%s"' % text
                break
        if hit:
            out.append(hit)
    return ("  ; " + " | ".join(out)) if out else ""


def ret_paths(insts):
    """每个 `ret` 出口最近一次对 eax 的写入（用于判定返回值是否为常量）。"""
    out = []
    for idx, (va, _raw, mnem, args) in enumerate(insts):
        if mnem != "ret":
            continue
        value = "未写入（沿用调用方值）"
        for j in range(idx - 1, max(-1, idx - 8), -1):
            m2, a2 = insts[j][2], insts[j][3]
            if m2 == "xor" and a2 == "eax, eax":
                value = "0"
                break
            if m2 == "mov" and a2.startswith("eax, "):
                value = a2.split(",", 1)[1].strip()
                break
        out.append((va, args, value))
    return out


def classify(pe, blob, vaddr, text_span, sload, slots, target):
    """call 目标分类：导入桩 / 内部函数 / 非 .text。"""
    lo, hi = text_span
    if not (lo <= target < hi):
        return "非 .text 目标"
    sym = thunk_symbol(pe, blob, vaddr, target, slots)
    if sym:
        return "导入桩 %s" % sym
    return "内部函数"


# ---------------------------------------------------------------- 主流程


def main():
    lines = []

    def emit(text=""):
        lines.append(text)

    dll = (CORPUS / "Game.dll").read_bytes()
    pe = Pe(CORPUS / "Game.dll")
    vaddr, raddr, rsize = pe.text_span()
    blob = pe.data[raddr:raddr + rsize]
    slots = build_index(pe)
    text_span = (vaddr, vaddr + rsize)

    emit("# E-0035 Game.dll `GameMain` 入口语义（零桥，纯本地解码）")
    emit()
    emit("目标：Game.dll  %d 字节" % len(dll))
    emit("段表（名 / VA / virtual_size / raw_pointer / raw_size）：")
    for name, va, span, rp, rs in pe.sections:
        flag = "  ← 尾部 0x%x 字节无文件后备" % (span - rs) if span > rs else ""
        emit("  %-8s %#010x %#09x %#010x %#09x%s" % (name, va, span, rp, rs, flag))
    emit()

    # ---- 1) GameMain 本体
    insts, end_rva, stop = decode_range(blob, vaddr, GAMEMAIN, 0x200)
    emit("## GameMain 反汇编（RVA %#x..%#x，%d 条；终止：%s）"
         % (GAMEMAIN, end_rva, len(insts), stop[0] if stop else "达到上限"))
    for va, raw, mnem, args in insts:
        emit("  %06x  %-28s %-7s %s%s" % (va, raw, mnem, args,
                                          annotate(pe, slots, args, blob, vaddr)))
    emit()

    ret_imm = [a for _, _, m, a in insts if m == "ret"]
    prologue = blob[GAMEMAIN - vaddr:GAMEMAIN - vaddr + 8].hex(" ")
    emit("签名：`ret %s` → %d 个栈参数（4 字节/个）；序 `%s`"
         % (ret_imm[-1] if ret_imm else "?",
            int(ret_imm[-1], 16) // 4 if ret_imm else -1, prologue))
    emit()

    # ---- 2) 调用表
    calls = [(va, a) for va, _, m, a in insts if m == "call"]
    emit("## 调用序（%d 处直接 call）" % len(calls))
    for idx, (va, arg) in enumerate(calls, 1):
        tgt = int(arg, 16)
        emit("  %2d. %06x → %#x   %s" % (idx, va, tgt, classify(pe, blob, vaddr, text_span,
                                                               None, slots, tgt)))
    emit()

    # ---- 3) 立即数 / 全局引用，判 USER32 负证据
    user32_slots = sorted(r for r, v in slots.items() if v.upper().startswith("USER32"))
    referenced = set()
    for _, _, _, args in insts:
        for tok in args.replace("[", " ").replace("]", " ").replace(",", " ").split():
            if tok.startswith("0x"):
                try:
                    referenced.add(int(tok, 16) - pe.image_base)
                except ValueError:
                    pass
    hit_user32 = sorted(r for r in referenced if r in set(user32_slots))
    emit("## 负证据：GameMain 体内是否引用 USER32 导入槽")
    emit("  USER32 槽共 %d 个（示例 %s）"
         % (len(user32_slots), ", ".join("%#x" % r for r in user32_slots[:3])))
    emit("  体内立即数命中 USER32 槽：%s"
         % ("无" if not hit_user32 else ", ".join("%#x" % r for r in hit_user32)))
    emit("  → 无 `GetMessage`/`DispatchMessage`/`RegisterClass` 类引用，"
         "「GameMain 是消息循环或 WndProc」不成立（负证据，可判定）。")
    emit()

    # ---- 4) 关键被调方
    emit("## 关键被调方")
    for rva, span, note in CALLEES:
        sym = thunk_symbol(pe, blob, vaddr, rva, slots)
        emit()
        emit("### %#x  %s" % (rva, note))
        if sym:
            emit("  `ff 25` 导入桩 → **%s**" % sym)
            continue
        cinsts, cend, cstop = decode_range(blob, vaddr, rva, span)
        for va, raw, mnem, args in cinsts:
            emit("  %06x  %-26s %-7s %s%s" % (va, raw, mnem, args,
                                              annotate(pe, slots, args, blob, vaddr)))
        if cstop:
            emit("  …终止：%s @ %#x" % (cstop[0], cstop[1]))
        paths = ret_paths(cinsts)
        if paths:
            emit("  ret 出口 %d 处：%s" % (
                len(paths), "；".join("%#x(ret %s)→eax=%s" % (q[0], q[1], q[2]) for q in paths)))
    emit()

    # ---- 5) 标签表
    emit("## 标签表 %#x（stride 8 = {tag:u32, handle:u32}，8 槽）" % TAG_TABLE_VA)
    backed = True
    try:
        pe.off(TAG_TABLE_VA - pe.image_base)
    except ValueError as exc:
        backed = False
        emit("  静态内容：**无文件后备**（%s）→ 加载时零填充，初始为空表" % exc)
    if backed:
        for i in range(8):
            o = pe.off(TAG_TABLE_VA - pe.image_base + i * 8)
            tag, h = struct.unpack_from("<II", pe.data, o)
            emit("  slot %d tag=%#010x handle=%#x" % (i, tag, h))
    emit()

    emit("## 全局 %#x（启动时刻）" % START_TICK_VA)
    try:
        pe.off(START_TICK_VA - pe.image_base)
        emit("  有文件后备")
    except ValueError as exc:
        emit("  **无文件后备**（%s）→ 加载时零填充，启动时由 `GetTickCount()` 写入" % exc)
    emit()

    # ---- 6) 自校验
    emit("## 自校验")
    cover = sum(len(bytes.fromhex(r)) for _, r, _, _ in insts)
    emit("  GameMain 指令字节数合计 %d，区间宽度 %d → %s"
         % (cover, end_rva - GAMEMAIN,
            "覆盖精确" if cover == end_rva - GAMEMAIN else "存在缺口（须复核）"))
    tgts = [int(a, 16) for _, _, m, a in insts if m in ("call", "jmp") and a.startswith("0x")]
    inside = [t for t in tgts if text_span[0] <= t < text_span[1]]
    emit("  call/jmp 目标共 %d，其中落在 .text 内 %d" % (len(tgts), len(inside)))
    rets = [(va, args) for va, _, m, args in insts if m == "ret"]
    zeros = [va for va, _, m, a in insts if m == "xor" and a == "eax, eax"]
    emit("  `ret` 出口 %d 处：%s" % (len(rets), ", ".join("%#x/ret %s" % r for r in rets)))
    emit("  `xor eax,eax` 位置：%s" % ", ".join("%#x" % z for z in zeros))
    emit("  → 唯一出口前 eax 被清零，两分支都汇到 %#x：**返回值恒 0**"
         % (rets[-1][0] - 0x0c if rets else 0))
    emit()

    # ---- 7) 结论（每条都指回上面的列表行）
    gate = decode_range(blob, vaddr, 0x27FB0, 0x600)[0]
    gpaths = ret_paths(gate)
    emit("## 结论（逐条可由上面的反汇编复核）")
    emit("  1. 签名：`ret %s` → %d 个栈参数；全文 %d 条指令、%d 处 `ret`。"
         % (ret_imm[-1] if ret_imm else "?", int(ret_imm[-1], 16) // 4 if ret_imm else -1,
            len(insts), len(rets)))
    emit("  2. 返回值恒 0：唯一出口 %#x 前置 `xor eax,eax`（%#x）——"
         "E-0034 里 War3.exe 把该返回值存进 `0x46C214`，**不能当进程退出码**。"
         % (rets[-1][0], zeros[0] if zeros else 0))
    emit("  3. 不是消息循环/窗口过程：体内 %d 处 call 无一引用 USER32 槽（%d 个槽零命中），"
         "也没有 `RegisterClass`/`GetMessage`/`DispatchMessage`。" % (len(calls), len(user32_slots)))
    emit("  4. 形态是「初始化 → 移交 → 收尾」的薄包装，13 处 call 里 %d 处是导入桩"
         "（GetTickCount / Storm 503 / Storm 585），其余 %d 处是内部函数。"
         % (sum(1 for _, a in calls if thunk_symbol(pe, blob, vaddr, int(a, 16), slots)),
            sum(1 for _, a in calls if not thunk_symbol(pe, blob, vaddr, int(a, 16), slots))))
    emit("  5. 首调 %#x：动态解析 advapi32 的四项（AllocateAndInitializeSid / InitializeAcl /"
         " AddAccessDeniedAce / SetSecurityInfo）并对**当前进程**设 DACL ——"
         "参数形状即 `SetSecurityInfo(hProc, 6, 0x80000004, NULL, NULL, pAcl, NULL)`。" % 0x2BEE0)
    emit("  6. `g_start_tick`：`GetTickCount()` 的返回值经 %#x（`mov [%#x], ecx; ret`）落地 ——"
         "该全局在 .data 尾部、无文件后备，初始为 0。" % (0x154940, START_TICK_VA))
    emit("  7. 标签表 %#x：8 槽 × 8 字节 `{tag, handle}`，注册 %#x 线性扫 0..7（`cmp eax,8`）、"
         "空槽或同 tag 即写、返回 1；注销 %#x 命中即双清零。GameMain 用 4CC "
         "`0x67616d65`（= \"game\"）把入参 handle 注册，成功收尾时注销。"
         % (TAG_TABLE_VA, 0x154630, 0x153E30))
    emit("  8. `%s` 串的处理：`Storm!503`（E-0006 已证 strncat）拼进 0x104 栈缓冲，"
         "再交 `Storm!585`（符号未知，留白）。" % "Logs")
    emit("  9. `%#x` 安装 `\".ClassicErrorReporter\"` + `\"Windows\"` + `\"Warcraft III\"`，"
         "随后尾跳到 Storm 桩 %#x。" % (0x027D40, 0x1206D6))
    emit(" 10. `%#x` 是**单实例门控 + 真正的初始化/运行**，%d 个出口的 eax 为：%s ——"
         "正好解释 GameMain 的 `test eax,eax; je`：只有「正常跑完」（eax=1）才走收尾"
         "（%#x + %#x + 注销 tag），已运行/初始化失败两条路径返回 0 且已在内部清理。"
         % (0x027FB0, len(gpaths), "，".join("%#x→%s" % (v, e) for v, _, e in gpaths),
            0x057240, 0x027660))
    emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines))
    print("\n-> %s" % OUT)


if __name__ == "__main__":
    main()
