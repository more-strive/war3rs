#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0037：War3.exe 启动自注册安装根（InstallPath/GamePath）的零桥取证。

做法：纯本地 PE 解析 + 长度精确的 x86 子集线性解码（复用 E-0034 解码器）。
覆盖 War3.exe 函数 RVA 0x2150 的**两条分支**：

  * 入口 0x2150 → 首个 ret（空模块路径早退）
  * 条件跳转目标 0x21a8 → 正常写入路径（首个 ret 之后，需单独解码）

并解析：GetModuleFileNameA 包装 0x30c0、strcpy_s/Storm#570/Storm#425 槽位、
字符串常量 VA、三二进制字符串交叉核对、启动顺序（与 E-0034 装载桩同函数）。

输出：evidence/summaries/e0037-war3-installroot.txt（确定性，无时间戳）。
纪律：只读 testdata 基准语料；不猜未覆盖字节，遇未知操作码即失败。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe              # noqa: E402
from parse_e0034_war3load import decode_function, Undecodable  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0037-war3-installroot.txt"

FUNC_RVA = 0x2150
HELPER_RVA = 0x30C0
SLOTS_WANTED = (0x45C264, 0x45C28C, 0x45C38C, 0x45C394)
STRINGS_WANTED = ("InstallPath", "GamePath", "Warcraft III")
CROSS_STRINGS = (b"InstallPath", b"GamePath", b"Warcraft III",
                 b"Software\\Blizzard Entertainment", b"Software\\Battle.net")


def slot_labels(pe):
    """IAT 槽 VA → 'DLL!name' / 'DLL!#序号'。"""
    out = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            out[slot] = "%s!%s" % (dll, k) if kind == "name" else "%s!#%d" % (dll, k)
    return out


def printable_cstr(pe, va, limit=64):
    """VA 指向可打印 NUL 结尾串则返回，否则 None。"""
    rva = va - pe.image_base
    try:
        o = pe.off(rva)
    except ValueError:
        return None
    e = pe.data.find(b"\0", o, o + limit)
    if e < 0:
        return None
    raw = pe.data[o:e]
    if not raw or any(c < 0x20 or c > 0x7E for c in raw):
        return None
    return raw.decode("latin1")


def thunk_slot(pe, target_rva):
    """目标 RVA 若是 `FF 25 <abs32>` 桩，返回槽 VA。"""
    try:
        o = pe.off(target_rva)
    except ValueError:
        return None
    if pe.data[o:o + 2] != b"\xff\x25":
        return None
    return struct.unpack_from("<I", pe.data, o + 2)[0]


def is_cookie_check(pe, target_rva):
    """目标 RVA 是否为 MSVC __security_check_cookie 形态：
    cmp ecx,[__security_cookie]; jne; rep ret。"""
    try:
        o = pe.off(target_rva)
    except ValueError:
        return False
    if pe.data[o:o + 2] != b"\x3b\x0d":
        return False
    imm = struct.unpack_from("<I", pe.data, o + 2)[0]
    return (imm >= pe.image_base
            and pe.data[o + 6:o + 10] == b"\x75\x02\xf3\xc3")


def annotate(pe, slots, mnem, args):
    """把导入槽/字符串/自有桩注释到指令尾部（字节事实，不含推断）。"""
    note = ""
    if args.startswith("[0x") and args.endswith("]") and ", " not in args:
        va = int(args[3:-1], 16)
        if va in slots:
            note = slots[va]
    elif args.startswith("0x") and ", " not in args:
        val = int(args, 16)
        if val >= pe.image_base:
            # 字符串常量 / IAT 槽一律是绝对 VA
            if val in slots:
                note = slots[val]
            else:
                s = printable_cstr(pe, val)
                if s is not None:
                    note = repr(s)
        elif mnem in ("call", "jmp"):
            # 代码目标在解码器里是 RVA
            if val == HELPER_RVA:
                note = "helper 0x30c0 (GetModuleFileNameA 包装)"
            elif is_cookie_check(pe, val):
                note = "cookie-check 形态（cmp ecx,[__security_cookie]）"
            else:
                tslot = thunk_slot(pe, val)
                if tslot is not None:
                    note = "thunk->%s" % slots.get(tslot, "IAT 0x%x" % tslot)
                else:
                    note = "RVA 0x%x" % val
    return ("  ; " + note) if note else ""


def emit_function(emit, pe, blob, vaddr, start_rva, title):
    emit("### %s（RVA 0x%x..）" % (title, start_rva))
    slots = slot_labels(pe)
    insts, end_rva = decode_function(blob, vaddr, start_rva)
    for va, raw, mnem, args in insts:
        text = ("%s %s" % (mnem, args)).strip()
        emit("  %06x  %-24s %-22s%s"
             % (va, raw, text, annotate(pe, slots, mnem, args)))
    emit("  # 共 %d 条，止于 0x%x ret" % (len(insts), end_rva - 1))
    emit()
    return insts


def find_branch_target(insts, mnem_want):
    for va, _raw, mnem, args in insts:
        if mnem == mnem_want:
            return int(args, 16)
    raise SystemExit("未找到 %s 分支" % mnem_want)


def proc_start(blob, vaddr, call_rva):
    i = call_rva - vaddr
    while i > 0:
        if blob[i] == 0x55 and blob[i + 1] == 0x8B and blob[i + 2] == 0xEC:
            return vaddr + i
        i -= 1
    return None


def callers(blob, vaddr, target_rva):
    out = []
    for i in range(len(blob) - 5):
        if blob[i] == 0xE8:
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            if vaddr + i + 5 + rel == target_rva:
                out.append(vaddr + i)
    return out


def va_of_offset(pe, off):
    for name, sv, span, sraddr, rsize in pe.sections:
        if sraddr <= off < sraddr + rsize:
            return sv + off - sraddr, name
    return None, None


def main():
    exe = CORPUS / "War3.exe"
    pe = Pe(exe)
    vaddr, raddr, rsize = pe.text_span()
    blob = pe.data[raddr:raddr + rsize]
    slots = slot_labels(pe)
    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    ep = struct.unpack_from("<I", pe.data, pe.opt + 16)[0]
    emit("# E-0037 War3.exe 启动自注册安装根（probe_e0037_installroot.py 确定性重生成）")
    emit("# 目标 War3.exe sha256=%s（%dB）image_base=0x%x 节=%d"
         % (hashlib.sha256(pe.data).hexdigest(), len(pe.data), pe.image_base, pe.nsec))
    emit("# AddressOfEntryPoint RVA=0x%x VA=0x%x；.text va=0x%x rsize=0x%x"
         % (ep, ep + pe.image_base, vaddr, rsize))
    emit("# 方法：本地 PE + 线性解码（parse_e0034 解码器）；无 REA、无视觉推断。")
    emit()

    # 1) 关键槽与桩
    emit("## 关键 IAT 槽（War3.exe 导入表）")
    for va in SLOTS_WANTED:
        emit("  0x%08x → %s" % (va, slots.get(va, "<未导入>")))
    emit()
    emit("## 自有跳板（FF 25 <abs32>）")
    for rva in (0x4330, 0x433C):
        o = pe.off(rva)
        raw = pe.data[o:o + 6]
        tslot = struct.unpack_from("<I", raw, 2)[0]
        emit("  RVA 0x%x: %s → IAT 0x%x (%s)"
             % (rva, raw.hex(" "), tslot, slots.get(tslot, "<未知>")))
    emit()

    # 2) Storm 序号导出身份
    storm = Pe(CORPUS / "Storm.dll")
    sex = storm.exports()
    emit("## Storm.dll 目标序号导出（仅序号，无具名）")
    for o_ in (570, 425):
        frva, nm = sex["table"][o_]
        emit("  序号 %d rva=0x%06x va=0x%08x name=%s"
             % (o_, frva, frva + storm.image_base, nm or "<仅序号>"))
    emit()

    # 3) 字符串常量 + 跨二进制交叉核对
    emit("## War3.exe 字符串常量（NUL 结尾完整串；相邻前一字节非 NUL 时单列）")
    for s in STRINGS_WANTED:
        raw = s.encode("latin1")
        hits, subs, pos = [], [], 0
        while True:
            p = pe.data.find(raw, pos)
            if p < 0:
                break
            pos = p + 1
            terminated = p + len(raw) < len(pe.data) and pe.data[p + len(raw)] == 0
            (hits if terminated else subs).append(p)
        for p in hits:
            rva, sec = va_of_offset(pe, p)
            prev = pe.data[p - 1] if p > 0 else 0
            emit("  %-13s file=0x%x RVA=0x%x VA=0x%x (%s) 完整串%s"
                 % (repr(s), p, rva, rva + pe.image_base, sec,
                    "" if prev == 0 else "，前一字节=0x%02x（紧邻上一常量）" % prev))
        for p in subs:
            rva, sec = va_of_offset(pe, p)
            emit("  %-13s file=0x%x RVA=0x%x (%s) 子串（非 NUL 结尾）"
                 % (repr(s), p, rva, sec))
    emit()
    emit("## 跨二进制字符串核对（文件偏移计数）")
    emit("  # InstallPath/GamePath 只出现在启动壳；两个 DLL 均无，故路径写入方只有 War3.exe。")
    for name in ("War3.exe", "Game.dll", "Storm.dll"):
        p = Pe(CORPUS / name)
        row = []
        for s in CROSS_STRINGS:
            n, pos = 0, 0
            while True:
                q = p.data.find(s, pos)
                if q < 0:
                    break
                pos = q + 1
                n += 1
            row.append("%s=%d" % (s.decode("latin1").replace("\\", "\\\\"), n))
        emit("  %-10s %s" % (name, "  ".join(row)))
    emit()

    # 4) 函数两分支
    insts1 = emit_function(emit, pe, blob, vaddr, FUNC_RVA,
                           "0x2150 入口→首个 ret（空路径早退分支）")
    main_rva = find_branch_target(insts1, "jne")
    insts2 = emit_function(emit, pe, blob, vaddr, main_rva,
                           "0x%x 正常路径（写入 InstallPath/GamePath）" % main_rva)

    # 5) helper
    emit_function(emit, pe, blob, vaddr, HELPER_RVA,
                  "GetModuleFileNameA 包装 0x%x" % HELPER_RVA)

    # 6) 启动顺序：调用链 + E-0034 装载桩内 Game.dll 载入点
    emit("## 启动顺序（同一启动函数内）")
    caller_sites = callers(blob, vaddr, FUNC_RVA)
    for site in caller_sites:
        emit("  call 0x%x @RVA 0x%x（所属函数序 RVA 0x%x）"
             % (FUNC_RVA, site, proc_start(blob, vaddr, site)))
    game_va = None
    raw = b"Game.dll"
    pos = 0
    while True:
        p = pe.data.find(raw, pos)
        if p < 0:
            break
        pos = p + 1
        if pe.data[p - 1] == 0 and pe.data[p + len(raw)] == 0:
            rva, _sec = va_of_offset(pe, p)
            game_va = rva + pe.image_base
    if game_va is not None:
        pat = b"\x68" + struct.pack("<I", game_va)
        q = blob.find(pat)
        if q >= 0:
            push_rva = vaddr + q
            slot = struct.unpack_from("<I", blob, q + 7)[0]
            call_rva = vaddr + q + 5
            emit("  push \"Game.dll\" @RVA 0x%x；紧随 call [0x%x]=%s @RVA 0x%x"
                 % (push_rva, slot, slots.get(slot, "<未知>"), call_rva))
            if caller_sites and push_rva > caller_sites[0]:
                emit("  # 0x%x 的 call 0x%x 先于 Game.dll 载入点 0x%x："
                     % (caller_sites[0], FUNC_RVA, call_rva))
                emit("  # 启动壳在加载 Game.dll 之前完成 InstallPath/GamePath 写入。")
    emit()

    # 7) 观察与未决
    emit("## 指令事实（逐条可回溯上方反汇编）")
    emit("  * 0x2150 栈帧 0xc34；[ebp-0xc34] 为模块路径缓冲（0x618 字节）")
    emit("  * call 0x30c0 的包装体为 push edx; push ecx; push 0; call [GetModuleFileNameA]; ret")
    emit("    → GetModuleFileNameA(hModule=NULL, lpFilename=ecx, nSize=edx)，ANSI 路径")
    emit("  * call [strcpy_s] 形参为 (dest=[ebp-0x61c], size=0x618, src=[ebp-0xc34])")
    emit("  * cmp byte [ebp-0x61c],0 / jne 0x21a8：空串走早退，返回 0，不写注册表")
    emit("  * call Storm#570 前的现场：ecx=[ebp-0x61c]，dl=0x5c('\\\\')；返回值判空")
    emit("    - 返回空（未找到反斜杠）时 je 0x2198，返回 0，同样不写")
    emit("  * 非空时 mov byte [eax+1],0：保留最后一个反斜杠、截断其后内容")
    emit("  * 两次 call Storm#425 的压栈序均为：数据指针、0x4、值名、键 \"Warcraft III\"")
    emit("    - InstallPath ← 截断后的模块目录（含尾反斜杠）")
    emit("    - GamePath    ← [ebp-0xc34] 完整模块路径")
    emit("  * 两分支均以 __security_check_cookie 形态收尾（cmp ecx,[0x4690b8]）")
    emit()
    emit("## 未决项（不以下列猜测推进实现）")
    emit("  1. Storm#570 为仅序号导出，上游 API 名称未证；只确证 ecx=buf/dl=char/返回指针。")
    emit("  2. Storm#425 第三实参 0x4 的语义（类型/长度/标志）未逐参证实；E-0033 只定族为写字符串。")
    emit("  3. Game.dll 运行时是否/如何读取 InstallPath，仍待 REA（job-e37-installroot.json）闭合。")
    emit("  4. 本探针不覆盖 GetModuleFileNameA 失败/截断行为，也不推断路径规范化。")
    emit()

    text = "\n".join(lines) + "\n"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print("已写: %s" % OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
