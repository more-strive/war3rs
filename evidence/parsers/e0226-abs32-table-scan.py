#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0226 零桥探针 A：abs32 表位扫描（字形带② 六主+四辅动态调用机制 + ⑤ 宿主
vtable 归型锚 + ⑥ 五连成员表位）。

输入：Game.dll（本地字节直读，sha256 门 e04d1716…7b09d0c3a）。
方法（循 probe_e0222_vtable_slots.py 已校准 PE/RTTI 口径）：
  1. PE32 节表手工解析，VA<->file offset 映射；
  2. 对每个目标函数 VA 做全文件 LE u32 扫描（abs32 位=文件中的绝对地址字节），
     逐命中报告 file_off/VA/节名；
  3. .rdata/.data 命中做 vtable 形状判定：向低址按 4B 步进回扫连续「指向
     .text 的 dword」段起点=表首，base-4 读 RTTI Complete Object Locator
     （Game.dll 口径=绝对 VA 形，校准对 e0083 COL 0x6fa6f0f4→TD 0x6fb7d214），
     COL+4=this 调整量、COL+0xC=TypeDescriptor、TD+0x8=类名 ".?AV..."；
     slot=(hit-base)/4。
  4. .text 命中=绝对立即数操作数（push fn/mov imm 注册形），按节如实报告。
只读，不写文件；stdout 双跑同哈希入 e0226-abs32-table-scan.out。
目标名单来源：E-0176 事实①（六主+四辅）、E-0216 事实⑥（⑤宿主/⑥带）。
"""
import hashlib
import struct
import sys
import io
import os

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

DLL = os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# E-0176 事实① 六主（4 零直接 xref + 6f7078b0/6f707b40 带内 callers）
SIX_MAIN = [0x6F6EDA30, 0x6F6EDC20, 0x6F6EDD30, 0x6F6FD850, 0x6F7078B0, 0x6F707B40]
# E-0176 事实① 四辅体
FOUR_AUX = [0x6F6EDAF0, 0x6F6EDE80, 0x6F6FE860, 0x6F6EDBC0, 0x6F6EDBF0]
# E-0216 事实⑥：FUN_6f2b4fd0 三 caller 宿主（归型锚）
HOSTS_2B4FD0 = [0x6F2B3590, 0x6F2BD430]
# E-0176 事实③ 两支五连成员 + E-0216 已档 6f05e410/6f05e710（表位补扫）
FIVE_CHAIN = [0x6F05E110, 0x6F05AE80, 0x6F058A30, 0x6F056A10, 0x6F05A4A0,
              0x6F056A60, 0x6F058A50, 0x6F05B2A0, 0x6F05E410, 0x6F05E710]

GROUPS = [
    ("six_main", SIX_MAIN),
    ("four_aux", FOUR_AUX),
    ("hosts_2b4fd0", HOSTS_2B4FD0),
    ("five_chain", FIVE_CHAIN),
]

# 校准对（e0083/e0222 口径）：一个已知 COL->TD 对，防 RTTI 解码口径漂移
CALIB_COL = 0x6FA6F0F4
CALIB_TD = 0x6FB7D214
CALIB_NAME = ".?AVCDialogEvent@@"


def main():
    data = open(DLL, "rb").read()
    digest = hashlib.sha256(data).hexdigest()
    print("# E-0226 abs32 table-position scan")
    print("# file: %s" % DLL)
    print("# sha256: %s" % digest)
    assert digest == DLL_SHA256, "sha256 gate"

    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[e_lfanew:e_lfanew + 4] == b"PE\0\0"
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    opt_size = struct.unpack_from("<H", data, coff + 16)[0]
    image_base = struct.unpack_from("<I", data, coff + 20 + 28)[0]
    sec0 = coff + 20 + opt_size
    secs = []
    for i in range(nsec):
        off = sec0 + i * 40
        name = data[off:off + 8].rstrip(b"\0").decode()
        vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", data, off + 8)
        secs.append((name, image_base + vaddr, vsize, raddr, rsize))
    print("# image_base=%08X sections=%s" % (
        image_base, [(n, hex(va), hex(vs)) for n, va, vs, _, _ in secs]))

    def sec_of_off(o):
        for name, sva, vsize, raddr, rsize in secs:
            if raddr <= o < raddr + rsize:
                d = o - raddr
                return name, sva + d
        return None, None

    def va2off(va):
        for name, sva, vsize, raddr, rsize in secs:
            if sva <= va < sva + max(vsize, rsize):
                d = va - sva
                if d < rsize:
                    return raddr + d
                return None
        return None

    def rd32(va):
        o = va2off(va)
        if o is None:
            return None
        return struct.unpack_from("<I", data, o)[0]

    def cstr(va, maxlen=96):
        o = va2off(va)
        if o is None:
            return None
        end = data.find(b"\0", o, o + maxlen)
        return data[o:end].decode("ascii", "replace") if end > o else None

    # 节 VA 域（取 .text 实际节范围而非硬编码）
    text_range = None
    for name, sva, vsize, _, _ in secs:
        if name == ".text":
            text_range = (sva, sva + vsize)
    print("# .text range=%s" % (tuple(hex(x) for x in text_range),))

    def is_text_ptr(v):
        return v is not None and text_range[0] <= v < text_range[1]

    # RTTI 校准
    td_cal = rd32(CALIB_COL + 0xC)
    name_cal = cstr(td_cal + 8) if td_cal else None
    print("# RTTI calib COL %08X -> TD %s name %s" % (
        CALIB_COL, hex(td_cal) if td_cal else None, name_cal))
    assert td_cal == CALIB_TD and name_cal == CALIB_NAME, "RTTI decode calibration"

    def rtti_of(base):
        """base-4 -> COL -> (col_va, adj, td_va, name) 或 None。"""
        col = rd32(base - 4)
        if col is None or col == 0:
            return None
        o = va2off(col)
        if o is None:
            return None
        sig = rd32(col)
        adj = rd32(col + 4)
        td = rd32(col + 0xC)
        if sig != 0 or td is None:
            return None
        name = cstr(td + 8)
        if not name or not name.startswith(".?A"):
            return None
        return (col, adj, td, name)

    def backscan_table(hit):
        """连续 .text 指针段表首（向低址回扫；也向高址延展表尾）。"""
        base = hit
        while True:
            prev = rd32(base - 4)
            if is_text_ptr(prev):
                base -= 4
            else:
                break
        end = hit
        while True:
            nxt = rd32(end + 4)
            if is_text_ptr(nxt):
                end += 4
            else:
                break
        return base, end

    all_targets = {}
    for gname, lst in GROUPS:
        for va in lst:
            all_targets[va] = gname

    hits_total = 0
    summary_lines = []
    for gname, lst in GROUPS:
        print("\n== group %s ==" % gname)
        for fn in lst:
            pat = struct.pack("<I", fn)
            offs = []
            start = 0
            while True:
                i = data.find(pat, start)
                if i < 0:
                    break
                offs.append(i)
                start = i + 1
            hits_total += len(offs)
            tag = "FUN_%08x" % fn
            if not offs:
                print("  %s: abs32 hits = 0" % tag)
                summary_lines.append("%s %s hits=0" % (gname, tag))
                continue
            for o in offs:
                sec, va = sec_of_off(o)
                if sec is None:
                    print("  %s: off=%08X sec=UNMAPPED" % (tag, o))
                    summary_lines.append("%s %s off=%08X sec=UNMAPPED" % (gname, tag, o))
                    continue
                line = "%s %s off=%08X va=%08X sec=%s" % (gname, tag, o, va, sec)
                if sec in (".rdata", "_RDATA", ".data", ".srdata"):
                    base, end = backscan_table(va)
                    r = rtti_of(base)
                    slot = (va - base) // 4
                    if r:
                        line += " TABLE base=%08X end=%08X slot=%d col=%08X adj=%d td=%08X class=%s" % (
                            base, end, slot, r[0], r[1], r[2], r[3])
                    else:
                        colp = rd32(base - 4)
                        line += " TABLE base=%08X end=%08X slot=%d col=%s(non-RTTI)" % (
                            base, end, slot, hex(colp) if colp else "0")
                print("  " + line)
                summary_lines.append(line)

    print("\n# total abs32 hits=%d" % hits_total)

    # --- B. E8/E9 rel32 双口径（六主+四辅静态调用方全镜像核查） ---
    # 口径：file_off(i) 属 .text 时，src_va=.text_va+(i-.text_raddr)，
    # target=src_va+5+rel32。
    print("\n== rel32 (E8 call / E9 jmp) sweep: six_main + four_aux ==")
    tname, tva, tvsz, traddr, trsize = [s for s in secs if s[0] == ".text"][0]
    rel_sites = {}  # fn -> [(src_va, kind)]
    for i in range(traddr, min(traddr + trsize, len(data)) - 5):
        op = data[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", data, i + 1)[0]
            src_va = tva + (i - traddr)
            tgt = (src_va + 5 + rel) & 0xFFFFFFFF
            if tgt in all_targets:
                rel_sites.setdefault(tgt, []).append(
                    (src_va, "call" if op == 0xE8 else "jmp"))
    for gname, lst in (("six_main", SIX_MAIN), ("four_aux", FOUR_AUX)):
        for fn in lst:
            sites = rel_sites.get(fn, [])
            tag = "FUN_%08x" % fn
            print("  %s: E8/E9 sites=%s" % (tag, sites if sites else "0"))
            summary_lines.append("%s %s rel32=%s" % (
                gname, tag, ",".join("%08X:%s" % s for s in sites) if sites else "0"))

    # --- C. CLoading vtable 全槽 dump（0x6F9836D0 表首，本刀扫描新锚） ---
    print("\n== CLoading vtable dump (base 0x6F9836D0) ==")
    base, end = 0x6F9836D0, 0x6F9837B0
    slot = 0
    va = base
    while va <= end:
        v = rd32(va)
        mark = "  <-- FUN_6f2bd430" if v == 0x6F2BD430 else ""
        print("  slot%-3d %08X -> %s%s" % (slot, va, hex(v) if v else "0", mark))
        va += 4
        slot += 1

    # --- D. 0x6F1C5D88 站点字节上下文（FUN_6f2b3590 的 .text abs32 操作数） ---
    print("\n== code context around 0x6F1C5D88 ==")
    o = va2off(0x6F1C5D88)
    print("  bytes[-16..+12]: %s" % data[o - 16:o + 12].hex(" "))

    def call_target(site_off):
        rel = struct.unpack_from("<i", data, site_off + 1)[0]
        src_va = tva + (site_off - traddr)
        return src_va + 5 + rel

    # 邻域 E8 解码（-16..-1 与 +4..+11 窗口内逐字节找 E8）
    for j in range(o - 16, o):
        if data[j] == 0xE8:
            print("  E8@va=%08X -> %08X" % (tva + (j - traddr), call_target(j)))
    for j in range(o + 4, o + 12):
        if data[j] == 0xE8:
            print("  E8@va=%08X -> %08X" % (tva + (j - traddr), call_target(j)))
    # 指令形判定：0xBA=MOV EDX,imm32（操作数=本命中）
    print("  opcode@-1 = %02X (BA -> mov edx, FUN_6f2b3590)" % data[o - 1])

    # --- E. 导出表核查（六主+四辅+2b3590：Game.dll 序号导出面） ---
    print("\n== export table check ==")
    # IMAGE_DIRECTORY_ENTRY_EXPORT = data dir 0（opt header +96）
    exp_rva = struct.unpack_from("<I", data, coff + 20 + 96)[0]
    exp_off = va2off(image_base + exp_rva)
    nfuncs = struct.unpack_from("<I", data, exp_off + 20)[0]
    base_ordinal = struct.unpack_from("<I", data, exp_off + 16)[0]
    af_addr = struct.unpack_from("<I", data, exp_off + 28)[0]
    af_off = va2off(image_base + af_addr)
    exports = {}
    for i in range(nfuncs):
        va = struct.unpack_from("<I", data, af_off + i * 4)[0]
        if va:
            exports[image_base + va] = base_ordinal + i
    print("# exports=%d ordinal_base=%d" % (nfuncs, base_ordinal))
    # 单导出面如实打印（VA+序号）
    for va, ordinal in sorted(exports.items()):
        print("  export Ordinal_%d -> %08X" % (ordinal, va))
    checked = SIX_MAIN + FOUR_AUX + HOSTS_2B4FD0
    exported = 0
    for fn in checked:
        if fn in exports:
            exported += 1
            print("  FUN_%08x = Ordinal_%d" % (fn, exports[fn]))
    print("  exported members: %d/%d" % (exported, len(checked)))
    # 参考锚：已知序号（E-0046 401/403、e0176 465/470、e0222 578 等）核表可读性
    inv = {}
    for va, ordinal in exports.items():
        inv.setdefault(ordinal, va)
    for probe_ord in (289, 401, 403, 465, 470, 501, 503, 506, 509, 524, 537,
                      578, 590):
        if probe_ord in inv:
            print("  ref Ordinal_%d -> %08X" % (probe_ord, inv[probe_ord]))


if __name__ == "__main__":
    main()
