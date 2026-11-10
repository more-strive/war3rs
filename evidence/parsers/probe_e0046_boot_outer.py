#!/usr/bin/env python3
"""E-0046：War3.exe 外层启动序的本地取证（零桥）。

三个已登记未决的收口刀：
  ① PE 入口 RVA 0x45ab 的启动序与 0x4469 的宿主关系（是否 WinMain 等价物）；
  ② blizzard.ax 指纹生成链 0x27b0/0x2610/0x26d0（侦察显示 MD5 常量）；
  ③ 全局 0x46C214（GameMain 返回值存放处，E-0034）的消费方。

做法：解析 PE + 导入面；复用 E-0033 `Pe` 与 E-0035 解码器（只读 import）；
本探针自带三类扩展形态（fs: 段前缀 / rep 串操作 / shld+shrd），不动共用文件。
宿主函数定界用「向后扫 `55 8b ec` 候选 + 前向线性解码验证覆盖目标」，
验证失败（ret/不可解码/超限）即弃候选，不猜。

输出：evidence/summaries/e0046-war3-boot-outer.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
import parse_e0035_gamemain as base  # noqa: E402  (decode_one 带 66/f2/f3 前缀)
import parse_e0034_war3load as o34  # noqa: E402  (modrm 助手)

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0046-war3-boot-outer.txt"

EXE = CORPUS / "War3.exe"

# E-0034 已录的桩内 20 字节常量（摘要登记值，本探针复核用）
STUB_CONST = bytes.fromhex("ad904e774c0d785cf2f33bd7c9d325e86afcee de".replace(" ", ""))

# SHA-1 公开常数（仅作二进制比对期望值，不作为本档结论来源）：
# 五字初始化 + 80 轮 K 常量（0x27b0 五连 mov 立即数已侦察在案）
SHA1_INIT = (0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0)
SHA1_K = (0x5a827999, 0x6ed9eba1, 0x8f1bbcdc, 0xca62c1d6)

SEG_PREFICES = {0x64: "fs:", 0x3E: "ds:", 0x26: "es:", 0x2E: "cs:", 0x36: "ss:", 0xF0: "lock "}
REP_OPS = {0xA4: "movsb", 0xA5: "movsd", 0xAA: "stosb", 0xAB: "stosd",
           0xA6: "cmpsb", 0xA7: "cmpsd", 0xAE: "scasb", 0xAF: "scasd",
           0xAC: "lodsb", 0xAD: "lodsd"}
REP_KIND = {0xF2: "repne", 0xF3: "rep"}


class Undecodable46(Exception):
    pass


def decode_one46(b, i, va):
    """解码器并集（E-0035 → E-0034 回退）+ 本刀扩展（fs 前缀 / rep 串 / shld-shrd）。"""
    if b[i] in SEG_PREFICES:
        seg = SEG_PREFICES[b[i]]
        _n, mnem, args = decode_one46(b, i + 1, va + 1)
        if seg == "lock ":
            return _n + 1, "lock " + mnem, args
        if "[" in args:
            args = args.replace("[", seg + "[", 1)
        return _n + 1, mnem, args
    if b[i] in (0xF2, 0xF3) and b[i + 1] in REP_OPS:
        return 2, REP_KIND[b[i]], REP_OPS[b[i + 1]]
    if b[i] in (0x04, 0x0C, 0x14, 0x1C, 0x24, 0x2C, 0x34, 0x3C):
        name = {0x04: "add", 0x0C: "or", 0x14: "adc", 0x1C: "sbb",
                0x24: "and", 0x2C: "sub", 0x34: "xor", 0x3C: "cmp"}[b[i]]
        return 2, name, "al, 0x%x" % b[i + 1]
    if b[i] in (0x86, 0x87):                        # xchg r/m, r
        n, mod, rm, reg = o34.modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = o34.modrm_parts(b, i + 1)
        dst = o34.REGS[rm] if mod == 3 else o34.render_mem(
            mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        r_operand = o34.BYTE_REGS[reg] if b[i] == 0x86 else o34.REGS[reg]
        return 1 + n, "xchg", "%s, %s" % (dst, r_operand)
    if b[i] == 0x0F and b[i + 1] in (0xB0, 0xB1):   # cmpxchg r/m, r
        n, mod, rm, reg = o34.modrm_len(b, i + 2)
        _n, mod2, reg2, rm2, disp2 = o34.modrm_parts(b, i + 2)
        dst = o34.REGS[rm] if mod == 3 else o34.render_mem(
            mod2, rm2, disp2, b[i + 3] if mod2 != 3 and rm2 == 4 else None)
        w = b[i + 1] & 1
        return 2 + n, "cmpxchg", "%s, %s" % (dst, o34.BYTE_REGS[reg] if w == 0 else o34.REGS[reg])
    if b[i] == 0x0F and b[i + 1] in (0xA4, 0xA5, 0xAC, 0xAD):
        op = b[i + 1]
        n, mod, rm, reg = o34.modrm_len(b, i + 2)
        _n, mod2, reg2, rm2, disp2 = o34.modrm_parts(b, i + 2)
        dst = o34.REGS[rm] if mod == 3 else o34.render_mem(
            mod2, rm2, disp2, b[i + 3] if mod2 != 3 and rm2 == 4 else None)
        name = ("shld" if op in (0xA4, 0xA5) else "shrd")
        if op in (0xA4, 0xAC):
            cnt = "0x%x" % b[i + 2 + n]
            return 2 + n + 1, name, "%s, %s, %s" % (dst, o34.REGS[reg], cnt)
        return 2 + n, name, "%s, %s, cl" % (dst, o34.REGS[reg])
    # ALU r/m,r 族通用补齐（E-0035/E-0034 均缺 0x00/0x01/0x02/0x08..0x3A 的 d=0 形）
    op = b[i]
    if op < 0x40 and (op & 7) in (0, 1, 2):
        name = {0: "add", 1: "or", 2: "adc", 3: "sbb",
                4: "and", 5: "sub", 6: "xor", 7: "cmp"}[op >> 3]
        w = op & 1
        d = (op >> 1) & 1
        n, mod, rm, reg = o34.modrm_len(b, i + 1)
        _n, mod2, reg2, rm2, disp2 = o34.modrm_parts(b, i + 1)
        mem = o34.render_mem(mod2, rm2, disp2, b[i + 2] if mod2 != 3 and rm2 == 4 else None)
        rm_operand = o34.REGS[rm] if mod == 3 else mem
        r_operand = o34.BYTE_REGS[reg] if w == 0 else o34.REGS[reg]
        left, right = (rm_operand, r_operand) if d == 0 else (r_operand, rm_operand)
        return 1 + n, name, "%s, %s" % (left, right)
    try:
        return base.decode_one(b, i, va)
    except base.Undecodable:
        pass
    try:
        return o34.decode_one(b, i, va)
    except o34.Undecodable as e:
        raise Undecodable46("opcode 0x%02x @0x%x: %s" % (b[i], va, e))


def verify_covers(blob, vaddr, start_rva, target_rva, limit=3000):
    """从 start_rva 线性解码，验证能在遇 ret 前覆盖 target_rva。失败返回 (False, 原因)。"""
    i = start_rva - vaddr
    count = 0
    while count < limit:
        va = vaddr + i
        if va == target_rva:
            return True, "覆盖"
        try:
            n, mnem, args = decode_one46(blob, i, va)
        except (Undecodable46, base.Undecodable, o34.Undecodable) as e:
            return False, "Undecodable@0x%x: %s" % (vaddr + i, e)
        i += n
        if mnem == "ret":
            return False, "ret@0x%x 先于目标" % (vaddr + i - n)
        if mnem == "jmp" and args in base.REGS:
            return False, "jmp %s@0x%x 先于目标" % (args, vaddr + i - n)
        count += 1
    return False, "超限 %d 条" % limit


def find_host(blob, vaddr, target_rva, max_back=0x8000, extra_candidates=()):
    """宿主函数定界：先试显式候选（如入口点），再向后找 `55 8b ec` 候选，
    前向线性解码验证覆盖 target。返回 (起点, 原因)。"""
    for extra in extra_candidates:
        ok, why = verify_covers(blob, vaddr, extra, target_rva)
        print("    [find_host 显式候选 @0x%x -> %s]" % (extra, why), file=sys.stderr)
        if ok:
            return extra, "显式候选覆盖验证通过"
    p = target_rva - vaddr
    tried = 0
    # 「ret 后边界」候选：目标前 0x40 字节内，凡紧跟 C3 之后的字节位都是
    # jmp 进入型函数起点候选（CRT 退出路径常见非标准起始），逐个验证。
    lo = max(0, target_rva - vaddr - 0x40)
    for q in range(target_rva - vaddr - 1, lo, -1):
        if blob[q - 1] == 0xC3:
            ok, why = verify_covers(blob, vaddr, vaddr + q, target_rva)
            print("    [find_host ret边界候选 @0x%x -> %s]" % (vaddr + q, why), file=sys.stderr)
            if ok:
                return vaddr + q, "ret后边界候选覆盖验证通过"
    while p > 0 and tried < 400:
        idx = blob.rfind(b"\x55\x8b\xec", 0, p)
        if idx < 0:
            return None, "无候选"
        tried += 1
        ok, why = verify_covers(blob, vaddr, vaddr + idx, target_rva)
        print("    [find_host 候选 %d @0x%x -> %s]" % (tried, vaddr + idx, why), file=sys.stderr)
        if ok:
            return vaddr + idx, "候选%d 覆盖验证通过" % tried
        p = idx
    return None, "候选尽"


def decode_to_end(blob, vaddr, start_rva, limit=4000, first_ret=False):
    """线性解码到 ret+CC 填充（函数尾）或超限。first_ret=True 则到首个 ret 即停。
    返回 (指令列表, 结束rva, 截断?)。"""
    out = []
    i = start_rva - vaddr
    while len(out) < limit:
        va = vaddr + i
        try:
            n, mnem, args = decode_one46(blob, i, va)
        except (Undecodable46, base.Undecodable, o34.Undecodable):
            return out, vaddr + i, "Undecodable@0x%x" % va
        out.append((va, blob[i:i + n].hex(" "), mnem, args))
        i += n
        if mnem == "ret" and (first_ret or i >= len(blob) or blob[i] == 0xCC):
            return out, vaddr + i, None if first_ret else None
        if i >= len(blob):
            return out, vaddr + i, "节尾"
    return out, vaddr + i, "超限 %d 条" % limit


def find_e8_callers(blob, vaddr, target_rva):
    callers, pos = [], 0
    while True:
        p = blob.find(b"\xe8", pos)
        if p < 0:
            return callers
        pos = p + 1
        if p + 5 > len(blob):
            return callers
        rel = struct.unpack_from("<i", blob, p + 1)[0]
        if vaddr + p + 5 + rel == target_rva:
            callers.append(vaddr + p)


def main():
    raw = EXE.read_bytes()
    pe = Pe(EXE)
    vaddr, raddr, rsize = pe.text_span()
    blob = pe.data[raddr:raddr + rsize]
    image_base = pe.image_base
    entry_rva = struct.unpack_from("<I", pe.data, pe.opt + 16)[0]

    # 导入槽名表（全部），供注解
    slot_names = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            slot_names[slot] = ("%s!#%d" % (dll, k)) if kind == "ord" else ("%s!%s" % (dll, k))

    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    emit("# E-0046 War3.exe 外层启动序取证（probe_e0046_boot_outer.py 确定性重生成）")
    emit("# 身份：长度=%d sha256=%s" % (len(raw), hashlib.sha256(raw).hexdigest()))
    emit("# image_base=0x%x EntryPoint_RVA=0x%x 节=%d .text va=0x%x rsize=0x%x"
         % (image_base, entry_rva, pe.nsec, vaddr, rsize))
    for name, secv, secspan, secra, secrs in pe.sections:
        emit("#   %-8s va=0x%x span=0x%x ra=0x%x rsz=0x%x" % (name, secv, secspan, secra, secrs))
    emit()

    def annotate(mnem, args):
        if args.startswith("[0x") and args.endswith("]"):
            va = int(args[3:-1], 16)
            return ("  ; %s" % slot_names[va]) if va in slot_names else ""
        if args.startswith(("fs:[0x",)):
            return "  ; TEB" if args.startswith("fs:[0x18]") or args.startswith("fs:[0x30]") else ""
        if args in base.REGS or args.startswith(("rep", "repne", "fs:", "cs:", "ds:")):
            return ""
        if not args.startswith("0x"):
            return ""
        va = int(args.split(",")[0], 16) if "," in args and args.split(",")[0].startswith("0x") else int(args, 16)
        if va in slot_names:
            return "  ; %s" % slot_names[va]
        rva = va - image_base
        if 0 < rva < len(pe.data):
            try:
                s = pe.cstr(rva)
            except Exception:
                return ""
            if 3 <= len(s) <= 60 and all(32 <= ord(c) < 127 for c in s):
                try:
                    if pe.data[pe.off(rva) - 1] == 0:
                        return '  ; "%s"' % s
                except Exception:
                    pass
        return ""

    def dump_func(title, start_rva, stop=None, limit=4000):
        emit("## %s（RVA 0x%x 起）" % (title, start_rva))
        insts, end_rva, why = decode_to_end(blob, vaddr, start_rva, limit)
        for va, r, mnem, args in insts:
            mark = ""
            if stop and va == stop:
                mark = "   ; <<<< 目标"
            emit("  %06x  %-26s %-8s %s%s%s" % (va, r, mnem, args, annotate(mnem, args), mark))
        emit("  [结束 0x%s%s]" % (hex(end_rva)[2:], "；停止=%s" % why if why else "（ret+CC）"))
        emit()
        return insts, end_rva

    # ── ① 入口序 ────────────────────────────────────────────────
    emit("## ① 入口序（EntryPoint RVA 0x%x）" % entry_rva)
    entry_insts, entry_end, entry_why = decode_to_end(blob, vaddr, entry_rva)
    inner_calls = []
    for va, _r, mnem, args in entry_insts:
        if mnem == "call" and args.startswith("0x"):
            t = int(args, 16)
            if vaddr <= t < vaddr + rsize:
                inner_calls.append((va, t))
    for va, r, mnem, args in entry_insts[:80]:
        emit("  %06x  %-26s %-8s %s%s" % (va, r, mnem, args, annotate(mnem, args)))
    if len(entry_insts) > 80:
        emit("  …（其余 %d 条同规则）" % (len(entry_insts) - 80))
    emit("  [入口线性解码 %d 条，至 0x%x%s]" % (len(entry_insts), entry_end,
         "；停止=%s" % entry_why if entry_why else "（ret+CC）"))
    emit()
    emit("### 入口直接内部调用（E8，RVA 域）")
    for va, t in inner_calls:
        emit("  call@0x%x → 0x%x" % (va, t))
    emit()
    for va, t in inner_calls:
        dump_func("入口被调函数 0x%x" % t, t)

    # ── ② 0x46d5 宿主定界 ───────────────────────────────────────
    emit("## ② 含 E-0034 调用点 0x46d5 的宿主函数定界")
    host, why = find_host(blob, vaddr, 0x46d5, extra_candidates=(entry_rva,))
    emit("  宿主起点=%s（%s）" % (hex(host) if host else "未定", why))
    if host:
        # 反向核对：0x4469 小包装与宿主的关系
        ok4469, why4469 = verify_covers(blob, vaddr, 0x4469, 0x46d5)
        emit("  0x4469 前向覆盖 0x46d5？=%s（%s）——E-0034「以 0x4469 为序」表述核验"
             % (ok4469, why4469))
        emit()
        dump_func("宿主函数全反汇编（含 0x46d5 装载桩调用）", host, stop=0x46d5)
        # 宿主尾：0x46d5 之后到 ret
        emit("### 0x46d5 之后续行（到函数尾）")
        insts, end_rva, w = decode_to_end(blob, vaddr, 0x46d5)
        for va, r, mnem, args in insts:
            emit("  %06x  %-26s %-8s %s%s" % (va, r, mnem, args, annotate(mnem, args)))
        emit("  [结束 0x%s%s]" % (hex(end_rva)[2:], "；停止=%s" % w if w else "（ret+CC）"))
        emit()
        # 退出路径：0x472c ret 之后的 jmp 进入段（0x472d 起，到首个 ret）
        emit("### 退出路径 0x472d 起（jmp 进入段，到首个 ret）")
        e2, end2, w2 = decode_to_end(blob, vaddr, 0x472d, first_ret=True)
        for va, r, mnem, args in e2:
            emit("  %06x  %-26s %-8s %s%s" % (va, r, mnem, args, annotate(mnem, args)))
        emit("  [结束 0x%s%s]" % (hex(end2)[2:], "；停止=%s" % w2 if w2 else "（首个 ret）"))
        emit()

    # ── ③ 指纹链 ────────────────────────────────────────────────
    emit("## ③ blizzard.ax 指纹生成链 0x27b0/0x2610/0x26d0")
    dump_func("0x27b0（侦察：立即数写 0x67452301/0xefcdab89/0xfedc…）", 0x27b0)
    dump_func("0x2610（侦察：shld/shr 3 位轮转形态）", 0x2610)
    dump_func("0x26d0（侦察：/GS cookie 形态 prologue）", 0x26d0)
    # SHA-1 五常量断言：0x27b0 解码流里的立即数
    fn27b0, _end, _w = decode_to_end(blob, vaddr, 0x27b0)
    got_init = []
    for i in fn27b0:
        if i[2] == "mov" and ", 0x" in i[3]:
            v = int(i[3].split(", 0x")[1], 16)
            if v in SHA1_INIT:
                got_init.append(v)
    emit("  SHA-1 Init 五常量（0x67452301/0xefcdab89/0x98badcfe/0x10325476/0xc3d2e1f0）"
         "在 0x27b0 立即数：%s" % (["0x%08x" % v for v in got_init] or "无"))
    emit("  摘要长度判据：SHA-1=20B（对齐桩内 20 字节常量）；MD5=16B（四个字）——以常量个数为据")
    emit()
    # SHA-1 K 常量定位（表或立即数）
    k_hits = {}
    for k in SHA1_K:
        pat = struct.pack("<I", k)
        pos = 0
        hits = []
        while True:
            p = blob.find(pat, pos)
            if p < 0:
                break
            pos = p + 1
            hits.append(vaddr + p)  # 命中处 RVA（立即数起点）
        k_hits[k] = hits
    emit("  SHA-1 K 常量在 .text 内的 dword 命中：")
    for k in SHA1_K:
        hs = k_hits[k]
        emit("    0x%08x：%d 处 %s" % (k, len(hs),
             ", ".join("0x%x" % h for h in hs[:12]) + ("…" if len(hs) > 12 else "")))
    # K 常量表（连续 4 项 K0..K3）检测
    table_rvas = []
    for k0 in SHA1_K:
        pat = struct.pack("<IIII", SHA1_K[0], SHA1_K[1], SHA1_K[2], SHA1_K[3])
        p = blob.find(pat)
        while p >= 0:
            table_rvas.append(vaddr + p)
            p = blob.find(pat, p + 1)
    emit("  K 常量四连表（K0..K3 相邻）：RVA=%s" % (["0x%x" % r for r in table_rvas] or "无（立即数内联）"))
    emit()
    # E8 调用方普查
    for fn in (0x27b0, 0x2610, 0x26d0):
        callers = find_e8_callers(blob, vaddr, fn)
        emit("  0x%x 的 E8 调用方（%d 处）：%s" % (fn, len(callers),
             ", ".join("0x%x" % c for c in callers) or "无"))
    emit()
    # 调用方宿主解码（指纹装配线）
    seen_hosts = []
    for fn in (0x27b0, 0x2610, 0x26d0):
        for c in find_e8_callers(blob, vaddr, fn):
            h, hw = find_host(blob, vaddr, c)
            if h and h not in seen_hosts:
                seen_hosts.append(h)
    for h in seen_hosts:
        dump_func("指纹链调用方宿主 0x%x（全反汇编）" % h, h)
    # 指纹输入构建器：桩 0x22e5 调 0x4336，产物指针/长度进 Update（[ebp-0x90]/[ebp-0x94]）
    dump_func("指纹输入构建器 0x4336（桩 0x22e5 调用，产物→Update）", 0x4336)

    # ── ④ 0x46C214 引用普查 ─────────────────────────────────────
    GVA = 0x46C214          # E-0034 已证的 VA（image_base 0x400000 + RVA 0x6C214）
    GRVA = GVA - image_base
    emit("## ④ 全局 VA 0x%x（RVA 0x%x）引用普查" % (GVA, GRVA))
    # .data 段文件后备核验（RVA 域）
    for name, sv, span, ra, rs in pe.sections:
        if name == ".data":
            backed_end = sv + rs
            emit("  .data 文件后备止于 RVA 0x%x；RVA 0x%x 有文件后备=%s"
                 % (backed_end, GRVA, GRVA < backed_end))
    pat = struct.pack("<I", GVA)
    hits, pos = [], 0
    while True:
        p = blob.find(pat, pos)
        if p < 0:
            break
        pos = p + 1
        hits.append(vaddr + p)   # 命中处 RVA（即操作数起点）
    ACC = {0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D}
    classified, unclass = [], []
    for h in hits:
        prev = blob[h - vaddr - 1]
        prev2 = blob[h - vaddr - 2: h - vaddr]
        start = None
        if prev in (0xA1, 0xA3, 0x68) or 0xB8 <= prev <= 0xBF or prev in ACC:
            start = h - 1
            shape = "opcode %02x" % prev
        elif prev2[0] in (0xC7,) and prev2[1] == 0x05:
            start = h - 2
            shape = "c7 05 [m],imm32"
        elif prev2[0] in (0x8B, 0x89, 0x8A, 0x88, 0x85, 0x84, 0x31, 0x33, 0x03, 0x2B, 0x3B, 0x23, 0x39, 0x3A) and prev2[1] & 0xC7 == 0x05:
            start = h - 2
            shape = "%02x %02x r,[m] / [m],r" % (prev2[0], prev2[1])
        elif prev2 == b"\xff\x35":
            start = h - 2
            shape = "ff 35 push [m]"
        else:
            unclass.append((h, prev, prev2))
        if start is not None:
            classified.append((start, h, shape))
    emit("  命中 %d 处：已分类 %d，未分类 %d" % (len(hits), len(classified), len(unclass)))
    for h, prev, prev2 in unclass:
        emit("    未分类 命中@0x%x 前字节 %s %s" % (h, prev2.hex(" "), "%02x" % prev))
    for start, h, shape in classified:
        host, hw = find_host(blob, vaddr, start, extra_candidates=(entry_rva,))
        emit("  引用 0x%x（形态 %s）宿主=%s（%s）" % (start, shape,
             hex(host) if host else "未定", hw))
    emit()
    for start, h, shape in classified:
        host, _ = find_host(blob, vaddr, start, extra_candidates=(entry_rva,))
        if host:
            emit("### 引用宿主窗口 0x%x（宿主 0x%x）" % (start, host))
            insts, end_rva, w = decode_to_end(blob, vaddr, host)
            lo = max(0, [i for i, x in enumerate(insts) if x[0] == start][0] - 4)
            for va, r, mnem, args in insts[lo:lo + 10]:
                mark = "   ; <<<< 引用" if va == start else ""
                emit("  %06x  %-26s %-8s %s%s%s" % (va, r, mnem, args, annotate(mnem, args), mark))
            emit("  [宿主 %d 条，至 0x%s%s]" % (len(insts), hex(end_rva)[2:],
                 "；停止=%s" % w if w else ""))
            emit()

    # ── ⑤ 自校验 ────────────────────────────────────────────────
    emit("## ⑤ 自校验")
    ok46, why46 = verify_covers(blob, vaddr, 0x2280, 0x23ca)
    emit("  E-0034 桩复验：0x2280 前向覆盖 0x23ca（call eax）=%s（%s）" % (ok46, why46))
    # 桩内 20 字节常量：从桩的 c7 45/c7 85 [ebp-x], imm32 写入提取（按栈地址序拼装）
    stub_insts, _e, _w2 = decode_to_end(blob, vaddr, 0x2280)
    writes = []
    for va, raw, mnem, args in stub_insts:
        if mnem == "mov" and args.startswith("[ebp-") and ", 0x" in args:
            try:
                br = args[1:args.index("]")]          # 形如 "ebp-0x18"
                if "-" in br:
                    disp = -int(br.split("-")[1], 16)
                else:
                    disp = int(br.split("+")[1], 16)
                imm = int(args.split(", 0x")[1], 16)
                writes.append((disp, imm, va))
            except (ValueError, IndexError):
                pass
    writes.sort()  # disp 升序 = 栈地址升序 = 常量字节序
    extracted = b"".join(struct.pack("<I", imm) for _d, imm, _v in writes)
    emit("  桩内 [ebp-x],imm32 常量写入 %d 处（%s）→ 提取 %d 字节：%s"
         % (len(writes), ", ".join("0x%x" % v for _d, _i, v in writes),
            len(extracted), extracted.hex(" ")))
    emit("  与 E-0034 登记值一致=%s（登记值 %s）"
         % (extracted == STUB_CONST, STUB_CONST.hex(" ")))
    # E-0034 登记序（0x22af→0x22d8 = [ebp-0x18]→[ebp-0x08]）= 内存升序 = 提取序
    emit("  与 E-0034 登记值逐字节一致=%s（登记序=写入序 0x22af→0x22d8=内存升序）"
         % (extracted == STUB_CONST))
    # 桩内比较循环（0x2343..0x2352 为指针间接：[ecx]=常量 vs [edx]=摘要，esi=0x10 递减）
    cmps = [(va, args) for va, _r, mnem, args in stub_insts if mnem == "cmp"]
    emit("  桩内全部 cmp 指令 %d 处（0x2343 比较循环为指针间接 [ecx] vs [edx]）：" % len(cmps))
    for va, args in cmps:
        emit("    0x%x  cmp %s" % (va, args))
    # 真档校验：blizzard.ax 的标准 SHA-1 摘要 vs 桩内 20 字节常量（内存序）
    ax = EXE.parent / "blizzard.ax"
    if ax.is_file():
        ax_raw = ax.read_bytes()
        ax_digest = hashlib.sha1(ax_raw).digest()
        emit("  真档校验：blizzard.ax len=%d sha256=%s"
             % (len(ax_raw), hashlib.sha256(ax_raw).hexdigest()))
        emit("    sha1(blizzard.ax)=%s" % ax_digest.hex())
        emit("    摘要==桩常量 20 字节（内存序）=%s；前 16 字节（比较循环覆盖域）=%s"
             % (ax_digest == extracted, ax_digest[:16] == extracted[:16]))
    else:
        emit("  真档校验：安装目录无 blizzard.ax（跳过）")
    emit("  本探针解码异常未吞：verify/宿主失败原因均随行输出")
    emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("-> %s" % OUT)


if __name__ == "__main__":
    main()
