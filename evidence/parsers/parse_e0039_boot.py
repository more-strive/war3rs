#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0039：`GameMain` 门控体 `0x27fb0` 全解 + Storm 命令行选项族（零桥，纯本地解码）。

E-0035 把 `GameMain` 定成薄包装，只留下两个坑：`0x27fb0` 里「四条 init 与三条检查」
的逐项分工，和 `0x28064` 之后的主运行段。本条把 `0x27fb0` 一直到 `0x280d3`
**线性解完**（73 条指令 292 字节，终止于 `CC` 填充，无缺口），并在过程中撞出一条
主线：**Storm.dll 里有一族「命令行选项」API**，启动流程全靠它读 `-datadir` /
`-loadfile` / `-opengl` / `-window` 这类开关。

做法（全部本地、零桥）：
  1. 在 E-0035 的解码器之上补 `0x80`/`0x3D`/`0xA0..0xA3`/`0x0f 0x95`/`64`(fs:) 等
     本函数实际出现的形态——仍守「未覆盖字节即报错，不跳字节」的纪律；
  2. 逐阶段归属 34 处 `call`：门控（事件对象）/ 注册命名（Storm 567·565·460·469·568）/
     初始化与四道闸 / 失败收尾 / 主运行段 11 步；
  3. 四道闸各自下探一层：归档闸 `0x20e20`（Allow Local Files + `-datadir` → 开档表）、
     版本闸 `0x29470`（`-classic` + `-loadfile` 的 `.w3g` → ROC/TFT 标志）、
     渲染闸 `0x27e20`（注册表 Gfx 三项 + 命令行 fullscreen/window/swtnl/opengl/d3d）、
     末闸 `0x272a0`（`0x29ab0` + `GetSystemDefaultUILanguage` 中文三支）；
  4. 把 Storm 472/474/476/479 四个序号各自反汇编：476=注册选项表、479=解析
     `GetCommandLineA()`、472=取整数、474=取字符串——这条链解释了 `0x475a0/0x475b0`
     这两个一行包装，也给出「安装根」「回放文件」的真实来源。

坑（本条踩到）：
  * `66 A1` 是 `mov ax, moffs32`：moffs 的宽度只由**地址宽度**决定（4 字节），
    操作数前缀只改寄存器名，长度仍是 6 字节；按「1+操作数宽度」算会切在指令中间，
    后续全部错位（于是把 `6a 00` 读成 `sbb eax, 0x6a6f95`）。
  * `64 A1 00 00 00 00` 是 `mov eax, fs:[0]`（SEH 链），`64` 是段前缀，不影响长度。
  * 门控体里 `lea ecx, [eax+5]`（`0x28054`/`0x29486`）在 `eax==0` / `eax==0xff` 时
    分别得到 5 与 0x104——两个值都是**退出码实参**，不是「错误码表下标」。

输出：evidence/summaries/e0039-boot.txt（确定性，无时间戳）。
"""

import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0035_gamemain import (  # noqa: E402
    CORPUS, Pe, annotate, build_index, cstr, ret_paths, thunk_symbol, Undecodable,
    REGS, GROUP1, GROUP2, GROUP3, COND, modrm_operand, decode_one as base_decode_one,
)

OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0039-boot.txt"

GATE = 0x27FB0          # 门控体起点（E-0035 未决项的本体）
GATE_END = 0x280D4      # 终止于 CC 填充
RUN_START = 0x28064     # 主运行段起点
CMDLINE_TABLE_VA = 0x6F952B30
CMDLINE_TABLE_N = 9
STORM_ORDINALS = [(472, 0x11E70), (474, 0x11EE0), (476, 0x12120), (479, 0x12100)]

# 需要下探一层的被调方（顺序即报告顺序）
CALLEES = [
    (0x155890, 0x040, "单实例检测：CreateEventA + ERROR_ALREADY_EXISTS"),
    (0x155880, 0x020, "建具名事件（真占用）"),
    (0x2B490, 0x040, "WARCRAFT_III_OK 事件信号"),
    (0x277C0, 0x140, "致命退出：消息 + 退出码"),
    (0x475A0, 0x030, "Storm!472 一行包装（取整数选项）"),
    (0x475B0, 0x030, "Storm!474 一行包装（取字符串选项）"),
    (0x475D0, 0x030, "Storm!476 注册选项表 + Storm!479 解析命令行"),
    (0x27DD0, 0x060, "语言/回放：-gametype 数值 + -loadfile 串"),
    (0x23E00, 0x050, "偏好单例（0x50 字节）"),
    (0x24BF0, 0x160, "偏好按选择器装载（0x4f / 0x50 / 其他）"),
    (0x20E20, 0x150, "归档闸：Allow Local Files + -datadir + 开档表"),
    (0x29470, 0x0C0, "版本闸：-classic + -loadfile(.w3g) → ROC/TFT"),
    (0x27E20, 0x160, "渲染闸：Gfx 三项注册表 + 命令行后端开关"),
    (0x272A0, 0x040, "末闸：0x29ab0 + GetSystemDefaultUILanguage"),
    (0x29AB0, 0x0C0, "末闸前置：DataStore 读取 + 两字段比较"),
    (0x156330, 0x060, "GetSystemDefaultUILanguage（动态解析）"),
    (0x29930, 0x040, "版本探测：0/1/0xff"),
    (0x49720, 0x090, "地图预览名注册（表 0x6fbb8474）"),
    (0x48DA0, 0x080, "FileCache\\ 前缀 + 枚举 *.pre"),
    (0x4B850, 0x050, "构造 \"FileCache\\%s\" 路径"),
    (0x155010, 0x070, "计时源初始化：W32\\Time.cpp + CpuTicksPerSecond"),
    (0x48B20, 0x020, "全局 0x6fbb8430 写入守卫"),
    (0x57210, 0x020, "回调表注册：jmp 0x5df90"),
    (0x57B70, 0x020, "全局回调指针：jmp 0x59ba0"),
    (0x59BA0, 0x020, "写 0x6fbb88ec / 0x6fbb88f0"),
    (0x27700, 0x080, "回调之一：16 连 init"),
    (0x29530, 0x010, "回调之一：jmp 0x3594a0"),
    (0x2B490, 0x010, ""),
    (0x28B50, 0x100, "收尾：渲染初始化 + 偏好 0x48/0x10..0x14"),
]


# ---------------------------------------------------------------- 解码（E-0035 之上扩展）


def ext_decode_one(b, i, va):
    """只补本函数实际出现的形态；仍不覆盖即抛 Undecodable。"""
    start = i
    opsize16 = False
    while b[i] in (0x66, 0xF2, 0xF3):
        if b[i] == 0x66:
            opsize16 = True
        i += 1
    op = b[i]

    def fin(n, mnem, args):
        return i + n - start, mnem, args

    if op == 0x64:                       # fs: 段前缀（SEH 链），不影响长度
        n, m, a = decode_one(b, i + 1, va)
        return i + 1 + n - start, m, a
    if op in (0x3D, 0x05, 0x25, 0x2D, 0x35, 0x0D, 0x15, 0x1D):
        imm = struct.unpack_from("<I", b, i + 1)[0]
        mnem = {0x3D: "cmp", 0x05: "add", 0x25: "and", 0x2D: "sub",
                0x35: "xor", 0x0D: "or", 0x15: "adc", 0x1D: "sbb"}[op]
        return fin(5, mnem, "eax, %#x" % imm)
    if op in (0xA0, 0xA1, 0xA2, 0xA3):
        # moffs 宽度只由地址宽度决定（4 字节）；操作数前缀只改寄存器名
        imm = struct.unpack_from("<I", b, i + 1)[0]
        reg = "al" if op in (0xA0, 0xA3) else "eax"
        if op in (0xA0, 0xA1):
            return fin(5, "mov", "%s, [%#x]" % (reg, imm))
        return fin(5, "mov", "[%#x], %s" % (imm, reg))
    if op in (0xA8, 0xA9):
        w = 1 if op == 0xA8 else 4
        imm = struct.unpack_from("<B" if w == 1 else "<I", b, i + 1)[0]
        return fin(1 + w, "test", ("al, %#x" % imm) if w == 1 else ("eax, %#x" % imm))
    if op == 0x80:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        return fin(1 + n + 1, GROUP1[reg], "%s, %#x" % (opr, b[i + 1 + n]))
    if op == 0xFE:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        return fin(1 + n, {0: "inc", 1: "dec"}[reg], opr)
    if op in (0x86, 0x87):
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        return fin(1 + n, "xchg", "%s, %s" % (opr, REGS[reg]))
    if op in (0xD0, 0xD1, 0xD2):
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        return fin(1 + n, GROUP2[reg], "%s, %s" % (opr, "1" if op != 0xD2 else "cl"))
    if op == 0xD3:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        return fin(1 + n, GROUP2[reg], "%s, cl" % opr)
    if op == 0xF6:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        mnem = GROUP3.get(reg)
        if mnem is None:
            raise Undecodable("f6 /%d" % reg)
        if reg == 0:
            return fin(1 + n + 1, mnem, "%s, %#x" % (opr, b[i + 1 + n]))
        return fin(1 + n, mnem, opr)
    if op in (0x69, 0x6B):
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        w = 1 if op == 0x6B else (2 if opsize16 else 4)
        imm = struct.unpack_from({1: "<B", 2: "<H", 4: "<I"}[w], b, i + 1 + n)[0]
        return fin(1 + n + w, "imul", "%s, %s, %#x" % (REGS[reg], opr, imm))
    if op == 0x8F:
        n, mod, reg, rm, opr = modrm_operand(b, i + 1)
        return fin(1 + n, "pop", opr)
    if op == 0x0F:
        op2 = b[i + 1]
        if op2 in (0x94, 0x95):
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "set" + ("e" if op2 == 0x94 else "ne"), opr)
        if op2 in (0x6F, 0x7F):
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "movq",
                       ("mm%d, %s" % (reg, opr)) if op2 == 0x6F else ("%s, mm%d" % (opr, reg)))
        if op2 in (0x57, 0x54, 0x28, 0x29, 0x11, 0x10, 0xC6):
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "sse_%02x" % op2, "xmm%d, %s" % (reg, opr))
        if op2 == 0xAF:
            n, mod, reg, rm, opr = modrm_operand(b, i + 2)
            return fin(2 + n, "imul", "%s, %s" % (REGS[reg], opr))
    raise Undecodable("opcode %02x" % op)


def decode_one(b, i, va):
    try:
        return base_decode_one(b, i, va)
    except Undecodable:
        return ext_decode_one(b, i, va)


def decode_range(blob, vaddr, start, max_bytes):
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


# ---------------------------------------------------------------- 归属


def phase_of(rva):
    if rva < 0x27FCD:
        return "门控"
    if rva < 0x28013:
        return "注册命名"
    if rva < 0x2805C:
        return "初始化/四道闸"
    if rva < 0x28064:
        return "失败收尾"
    return "主运行段"


def imm_operands(insts):
    """从指令流里抽立即数操作数：(指令 RVA, 角色, 值)。

    只认本函数实际出现的承载方式：`push imm`、`mov reg, imm32`、`lea reg,[imm32]`、
    `mov [imm32], imm32`。角色足以决定「这个立即数是被压栈 / 装进哪个寄存器」。
    """
    out = []
    for va, raw, mnem, args in insts:
        b = bytes.fromhex(raw)
        i = 0
        while i < len(b) and b[i] in (0x66, 0xF2, 0xF3, 0x64):
            i += 1
        op = b[i]
        if op == 0x68:
            out.append((va, "push", struct.unpack_from("<I", b, i + 1)[0]))
        elif op == 0x6A:
            v = b[i + 1]
            out.append((va, "push", v))
        elif 0xB8 <= op <= 0xBF:
            out.append((va, "mov:%s" % REGS[op - 0xB8],
                        struct.unpack_from("<I", b, i + 1)[0]))
        elif op == 0x8D and b[i + 1] == 0x05:      # lea reg,[imm32]
            out.append((va, "lea:%s" % REGS[(b[i + 1] >> 3) & 7],
                        struct.unpack_from("<I", b, i + 2)[0]))
        elif op == 0x8D and (b[i + 1] >> 6) == 1 and (b[i + 1] & 7) == 0:
            # lea reg,[eax+disp8]：`0x28054` / `0x29486` 用它算退出码（eax 已知时才有值）
            out.append((va, "lea:%s:[eax+disp]" % REGS[(b[i + 1] >> 3) & 7], b[i + 2]))
        elif op == 0xC7 and b[i + 1] in (0x05,):
            out.append((va, "store", struct.unpack_from("<I", b, i + 2)[0]))
    return out


def va_text(pe, value):
    """立即数若是 .rdata/.data 里的可读串，返回串；否则 None。"""
    if value < pe.image_base:
        return None
    try:
        s = pe.cstr(value - pe.image_base)
    except Exception:
        return None
    o = pe.off(value - pe.image_base)
    if o > 0 and pe.data[o - 1] != 0:
        return None
    if 1 <= len(s) <= 64 and all(32 <= ord(ch) < 127 for ch in s):
        return s
    return None


def imm_before(insts, call_rva, role):
    """紧邻 `call call_rva` 之前（中间只允许 `push imm` 之外的无关指令）取某角色的立即数。"""
    for idx, (va, _raw, mnem, _args) in enumerate(insts):
        if va == call_rva:
            for j in range(idx - 1, max(-1, idx - 6), -1):
                for (iva, irole, ival) in imm_operands([insts[j]]):
                    if irole == role:
                        return ival
            return None
    return None


# ---------------------------------------------------------------- 主流程


def main():
    lines = []

    def emit(text=""):
        lines.append(text)

    pe = Pe(CORPUS / "Game.dll")
    vaddr, raddr, rsize = pe.text_span()
    blob = pe.data[raddr:raddr + rsize]
    slots = build_index(pe)

    emit("# E-0039 `GameMain` 门控体 `0x27fb0` 全解 + Storm 命令行选项族（零桥，纯本地解码）")
    emit()
    emit("目标：Game.dll  %d 字节  image_base %#x" % (len(pe.data), pe.image_base))
    emit("段表（名 / VA / virtual_size / raw_pointer / raw_size）：")
    for name, va, span, rp, rs in pe.sections:
        flag = "  ← 尾部 0x%x 字节无文件后备" % (span - rs) if span > rs else ""
        emit("  %-8s %#010x %#09x %#010x %#09x%s" % (name, va, span, rp, rs, flag))
    emit()

    # ---- 1) 门控体全反汇编
    insts, end_rva, stop = decode_range(blob, vaddr, GATE, 0x400)
    emit("## 门控体 %#x..%#x（%d 条指令 / %d 字节；终止：%s @ %#x）"
         % (GATE, end_rva, len(insts), end_rva - GATE, stop[0], stop[1]))
    for va, raw, mnem, args in insts:
        emit("  %06x  %-26s %-7s %s%s" % (va, raw, mnem, args,
                                          annotate(pe, slots, args, blob, vaddr)))
    emit()

    # ---- 2) 出口
    paths = ret_paths(insts)
    emit("## 出口（%d 处 `ret`，全部 `ret`（无立即数）→ 无栈参数）" % len(paths))
    for rva, imm, value in paths:
        emit("  %#x  ret %s → eax = %s" % (rva, imm or "", value))
    emit()

    # ---- 3) 调用序 + 阶段
    calls = [(va, args) for va, _r, m, args in insts if m == "call"]
    emit("## 调用序（%d 处直接 call，按阶段归属）" % len(calls))
    for idx, (va, arg) in enumerate(calls):
        tgt = int(arg, 16)
        sym = thunk_symbol(pe, blob, vaddr, tgt, slots)
        emit("  [%2d] %-12s %06x → %#x   %s"
             % (idx, phase_of(va), va, tgt, sym or "内部"))
    emit()

    # ---- 4) 三条路径的分工
    emit("## 三条出口路径")
    emit("  ① 已在运行（%#x 为真）：`%#x` 置 WARCRAFT_III_OK 事件 → `%#x(0)` → eax=0"
         % (0x155890, 0x2B490, 0x277C0))
    emit("  ② 初始化失败：四道闸任一失败 → `%#x` 清理 → `%#x` 致命退出 → eax=0"
         % (0x27660, 0x277C0))
    emit("  ③ 正常跑完：主运行段 11 步 → `%#x` 置 OK 事件 → `%#x` 渲染初始化 → eax=1"
         % (0x2B490, 0x28B50))
    emit()

    # ---- 5) Storm 命令行选项族
    emit("## Storm 命令行选项族（476=注册 479=解析 472=取整数 474=取字符串）")
    st = Pe(CORPUS / "Storm.dll")
    svaddr, sraddr, ssize = st.text_span()
    sblob = st.data[sraddr:sraddr + ssize]
    sslots = build_index(st)
    for ordv, rva in STORM_ORDINALS:
        sinsts, send, sstop = decode_range(sblob, svaddr, rva, 0x120)
        emit()
        emit("### Storm!%d  RVA %#x（%d 条；终止：%s）" % (ordv, rva, len(sinsts), sstop[0]))
        for va, raw, mnem, args in sinsts:
            emit("  %06x  %-24s %-7s %s%s" % (va, raw, mnem, args,
                                              annotate(st, sslots, args, sblob, svaddr)))
    emit()
    emit("## 选项表 %#x（%d 项 × 16B `{flags:u32, index:u32, name:char*, pad:u32}`）"
         % (CMDLINE_TABLE_VA, CMDLINE_TABLE_N))
    emit("  `flags=0x20000` 的三项带值，其余是布尔开关。")
    for i in range(CMDLINE_TABLE_N):
        o = pe.off(CMDLINE_TABLE_VA - pe.image_base + i * 16)
        flags, idx, nptr, pad = struct.unpack_from("<IIII", pe.data, o)
        name = pe.cstr(nptr - pe.image_base) if pe.image_base < nptr < 0x6FC00000 else "?"
        emit("  [%d] flags=%#010x index=%d name=%-9r pad=%#x" % (i, flags, idx, name, pad))
    emit()
    emit("  包装：`%#x`=`Storm!472(ecx)`（返回 int）、`%#x`=`Storm!474(ecx, 0x6fbb8328, 0x104)`"
         "（返回内置缓冲）。所有 `0x475a0(n)` / `0x475b0(n)` 的 n 都是本表 index。"
         % (0x475A0, 0x475B0))
    emit()

    # ---- 6) 四道闸
    emit("## 四道闸（各自下探一层）")
    for rva, span, note in CALLEES:
        if not note:
            continue
        sym = thunk_symbol(pe, blob, vaddr, rva, slots)
        emit()
        emit("### %#x  %s" % (rva, note))
        if sym:
            emit("  `ff 25` 导入桩 → **%s**" % sym)
            continue
        cinsts, cend, cstop = decode_range(blob, vaddr, rva, span)
        if not cinsts:
            emit("  <解不出：%s>" % (cstop[0] if cstop else "?"))
            continue
        for va, raw, mnem, args in cinsts:
            emit("  %06x  %-26s %-7s %s%s" % (va, raw, mnem, args,
                                              annotate(pe, slots, args, blob, vaddr)))
        if cstop:
            emit("  …终止：%s @ %#x" % (cstop[0], cstop[1]))
        cpaths = ret_paths(cinsts)
        if cpaths:
            emit("  ret 出口 %d 处：%s" % (
                len(cpaths), "；".join("%#x(→eax=%s)" % (q[0], q[2]) for q in cpaths)))
    emit()

    # ---- 7) 关键立即数落地
    emit("## 关键立即数（门控体内）")
    imms = imm_operands(insts)
    for va, role, value in imms:
        txt = va_text(pe, value)
        if txt is None and not (0x6F000000 <= value < 0x6FC00000):
            continue
        where = ""
        if value >= pe.image_base:
            rva = value - pe.image_base
            if vaddr <= rva < vaddr + rsize:
                where = "→ .text %#x" % rva
            elif txt:
                where = '→ "%s"' % txt
            else:
                where = "→ 数据 %#x" % rva
        emit("  %06x  %-8s %#010x %s" % (va, role, value, where))
    emit()

    # ---- 8) 主运行段
    emit("## 主运行段 %#x..%#x" % (RUN_START, GATE_END))
    run_calls = [(va, a) for va, a in calls if va >= RUN_START]
    emit("  %d 处 call；末尾 `mov eax, 1; ret`。" % len(run_calls))
    for idx, (va, arg) in enumerate(run_calls, 1):
        tgt = int(arg, 16)
        sym = thunk_symbol(pe, blob, vaddr, tgt, slots)
        emit("  %2d. %06x → %#x   %s" % (idx, va, tgt, sym or "内部"))
    emit("  地图预览资源名：")
    for va, arg in run_calls:
        tgt = int(arg, 16)
        if tgt != 0x49720:
            continue
        name = imm_before(insts, va, "mov:ecx")
        emit("    %06x  call 0x49720  之前 mov ecx, %#x  %s"
             % (va, name, ('"%s"' % va_text(pe, name)) if name and va_text(pe, name) else ""))
    emit("  注册的函数指针（.text 内）：")
    for va, role, value in imms:
        if value < pe.image_base:
            continue
        rva = value - pe.image_base
        if vaddr <= rva < vaddr + rsize and va >= 0x28064:
            emit("    %06x  %-8s %#010x → .text %#x" % (va, role, value, rva))
    emit("  偏好选择器：`push %#x` 紧跟 `call 0x24bf0` → selector=0x50（全量）"
         % (imm_before(insts, 0x28026, "push") or 0))
    emit("  致命退出码实参（`call 0x277c0` 之前 `ecx` 的取值）：")
    for site, note in ((0x27FC5, "`xor ecx,ecx`"), (0x28057, "`lea ecx,[eax+5]`，eax=0")):
        v = imm_before(insts, site, "mov:ecx")
        if v is not None:
            emit("    %06x  ecx = %#x（%s）" % (site, v, note))
            continue
        d = None
        for j, (va, _r, m, _a) in enumerate(insts):
            if va == site:
                for k in range(j - 1, max(-1, j - 4), -1):
                    for (iva, irole, ival) in imm_operands([insts[k]]):
                        if irole.endswith("[eax+disp]"):
                            d = ival
                break
        emit("    %06x  ecx = eax+%#x → %#x（%s）"
             % (site, d if d is not None else 0, d if d is not None else 0, note)
             if d is not None else "    %06x  ecx = 0x0（%s）" % (site, note))
    emit()

    # ---- 9) 结论
    emit("## 结论")
    emit("  1. 门控体是**单实例事件门 + 命名注册 + 初始化四道闸 + 主运行段**，三条出口")
    emit("     `0x27fcc`/`0x28063` 归 0，`0x280d3` 归 1——与 E-0035 的 `test eax,eax; je` 对上。")
    emit("  2. 单实例用**具名事件**（`CreateEventA(NULL,TRUE,FALSE,name)`），不是互斥体；")
    emit("     `%s` 是名字，`ERROR_ALREADY_EXISTS` 分支只做「置 OK 事件 + 退出 0」。"
         % '"Warcraft III Game Application"')
    emit("  3. 第二实例信号的事件名是 `WARCRAFT_III_OK`（`%#x` 里 `OpenEventA`→`SetEvent`→"
         "`CloseHandle`），启动成功时（`%#x`）也置一次——外部启动器据此判定「游戏起来了」。"
         % (0x2B490, 0x280C4))
    emit("  4. 偏好：`%#x` 建 0x50 字节单例，`%#x(store, 0x50)` 按 All 选择器全量装载——"
         "E-0032/E-0036 的 `0x4f`/`0x50` 语义在真档调用点得到证实（含逐类型 `Storm!422`/`423` "
         "分派与 `0x25930`/`0x25a70` 回存）。" % (0x23E00, 0x24BF0))
    emit("  5. **Storm 命令行选项族**：`Storm!476(9, table)` 注册 9 项开关、`Storm!479` 解析 "
         "`GetCommandLineA`、`Storm!472` 取整数、`Storm!474` 取字符串；`0x475a0/0x475b0` "
         "是两个一行包装。九项依次为 d3d/opengl/swtnl/classic/datadir/loadfile/gametype/"
         "fullscreen/window，其中后三项带值（flags 0x20000）。")
    emit("  6. 由此，四道闸的真实含义：")
    emit("     · 归档闸 `%#x`：读注册表 `Allow Local Files` → 允许则取 `-datadir` 交给 "
         "`Storm!270`（设 base path），再按开档表 `0x6fb59000`/`0x6fb59008` 开 4 档 + "
         "`War3Patch.mpq`（索引 8），失败即 `%#x(3)`。" % (0x20E20, 0x277C0))
    emit("     · 版本闸 `%#x`：`%#x` 探测版本 0/1/0xff；`-classic` 且 `-loadfile` 以 `.w3g` "
         "结尾则解析回放头，魔数 `0x57415233`(\"3RAW\") 决定 `0x6fb592f0`（0=ROC）——"
         "即 E-0008 里那个「ROC/TFT 开关」的来源。" % (0x29470, 0x29930))
    emit("     · 渲染闸 `%#x`：注册表 `Gfx Fullscreen`/`Gfx SwTNL`/`Gfx OpenGL` 打底，"
         "命令行 `-fullscreen`/`-window`/`-swtnl`/`-opengl`/`-d3d` 覆盖，`%#x` 建渲染设备 "
         "并落 `0x6fbb80d8`。" % (0x27E20, 0xE2F70))
    emit("     · 末闸 `%#x`：`%#x` 为真时要求 `GetSystemDefaultUILanguage()` ∈ "
         "{0x0804,0x1004,0x0c04}（简中/新加坡/繁中），否则 `%#x(5)`。"
         % (0x272A0, 0x29AB0, 0x277C0))
    emit("  7. 主运行段 12 处 call：清场（`0x4f0d0`/`0x52b40`）→ 模式位（`0x48b20`）→ 枚举 `FileCache\\*.pre`"
         "（`0x48da0`）→ 注册 `war3mapMap.blp`/`.tga`（`0x49720`×2）→ 一次性 init 组"
         "（`0x57390`）→ 回调表 `0x57210(1, 0x6f027700, 0x6f0280e0, 1, 3)` → 全局回调指针"
         "（`0x57b70(0x6f029530, 0)`）→ `0x2fbe0` → 置 OK 事件 → 渲染初始化（`0x28b50`）→ 返回 1。")
    emit("  8. `0x6f0280e0` 正是 E-0010 定位的 FrameDef 装载链入口（Engine.cpp:0x1e1）——"
         "该链属于**启动注册的回调**，不是无条件执行；`0x6f027700` 是另一回调（16 连 init），"
         "`0x6f029530` 经 `0x59ba0` 落到全局对 `0x6fbb88ec`/`0x6fbb88f0`；"
         "注册命名段另把 `0x6f029090`/`0x6f0291f0` 交给 Storm!469/568（应用级回调）。")
    emit()
    emit("## 未决")
    emit("  · Storm 序号 460/469/565/567/568 的内部语义（只知是注册名/版本/回调）；")
    emit("  · `0x155010` 与 `0x155830(0x32)` 写 `0x6fbdac04`（`.data` 无后备尾部）的用途；")
    emit("  · `0x29ab0` 读的 DataStore 具体是哪个文件/键（`+0x00` 字段 == 0x13 的语义）；")
    emit("  · `0x57210` 五参的真实签名（`jmp 0x5df90`，参数 (1, 0x6f027700, 0x6f0280e0, 1, 3)）；")
    emit("  · `0x48da0` 枚举 `*.pre` 的消费者（`.pre` 是什么档，未证）。")
    emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines[-40:]))
    print("\n-> %s" % OUT)


if __name__ == "__main__":
    main()
