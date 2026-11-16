#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""parallel-ev-statesource-20261116 零桥扫描：VariableEvent/GameStateEvent 源侧。

输入：Game.dll 本地字节直读（sha256 门 e04d1716…7b09d0c3a）。
方法（循 e0226-abs32-table-scan.py 已校准 PE 口径）：
  1. PE32 节表手工解析，VA<->file offset 映射；
  2. 扫 .text 内 disp32 0x000028A0/0x00002898（VM Instance 双回调域读点），按前导
     操作码分类（8B=MOV r32,[reg+d32]、FF=间接 call/jmp 形等）；
  3. 扫全文件 imm32 0x00080268（GameState 事件固定键）复核 af..ai 十站清单；
  4. E8/E9 rel32 全 .text 扫描：目标=安装体 0x6f7e38c0/0x6f7e38e0、回调B 0x6f269860、
     名查体 0x6f26b810（后两者预期零命中=间接可达负观察）；
  5. 解释器 FUN_6f7f1a20 体域（0x6f7f1a20..+3693B，e0211j-e procedure_info 在档）
     内的 0x28A0/0x2898 读点：−112..+16 字节窗 hex 转储供人工 asm 解码。
只读；stdout 双跑同哈希（本档登记值见摘要头部）。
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

INTERP_ENTRY = 0x6F7F1A20
INTERP_LEN = 3693  # e0211j-e procedure_info（160 基本块）

CALL_TARGETS = {
    0x6F7E38C0: "installer_2898",
    0x6F7E38E0: "installer_28a0",
    0x6F269860: "callbackB",
    0x6F26B810: "namelookup",
}


def main():
    data = open(DLL, "rb").read()
    digest = hashlib.sha256(data).hexdigest()
    print("# parallel-ev-statesource-20261116 zero-bridge scan")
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
    print("# image_base=%08X" % image_base)

    def sec_of_off(o):
        for name, sva, vsize, raddr, rsize in secs:
            if raddr <= o < raddr + rsize:
                return name, sva + (o - raddr)
        return None, None

    text = None
    for name, sva, vsize, raddr, rsize in secs:
        if name == ".text":
            text = (sva, vsize, raddr, rsize)
    tva, tvsize, traddr, trsize = text
    print("# .text VA=%08X..%08X" % (tva, tva + tvsize))

    # --- scan 1/2: disp32 0x28A0 / 0x2898 in .text ---
    for tag, val in (("disp32_0x28a0", 0x000028A0), ("disp32_0x2898", 0x00002898)):
        needle = struct.pack("<I", val)
        hits = []
        start = traddr
        end = traddr + trsize
        i = data.find(needle, start, end)
        while i >= 0:
            secname, va = sec_of_off(i)
            prev = data[i - 1]
            prev2 = data[i - 2]
            prev3 = data[i - 3]
            kind = "other"
            if prev == 0x8B:
                kind = "mov_r32_reg_d32_8B"
            elif prev == 0x89:
                kind = "mov_regd32_r32_89"
            elif prev == 0xFF:
                kind = "grp5_FF"
            elif prev == 0x39 or prev == 0x3B:
                kind = "cmp"
            elif prev == 0xC7:
                kind = "mov_imm_to_regd32_C7"
            hits.append((va, prev3, prev2, prev, kind))
            i = data.find(needle, i + 1, end)
        print("[scan:%s] .text hits=%d" % (tag, len(hits)))
        for va, p3, p2, p1, kind in hits:
            in_interp = INTERP_ENTRY <= va < INTERP_ENTRY + INTERP_LEN
            print("  %08X prev=%02X %02X %02X %-22s%s" % (
                va, p3, p2, p1, kind, "  <IN-INTERP>" if in_interp else ""))

    # --- scan 3: imm32 0x00080268 all file ---
    needle = struct.pack("<I", 0x00080268)
    print("[scan:imm32_0x80268] all-file hits:")
    i = data.find(needle)
    while i >= 0:
        secname, va = sec_of_off(i)
        p1 = data[i - 1]
        p2 = data[i - 2]
        kind = "other"
        if p2 in (0x81, 0x83, 0x80, 0x82, 0x88, 0x8A, 0x8B, 0x89, 0xC7, 0x68, 0xA1):
            kind = "op/%02X" % p2
        print("  off=%08X sec=%s va=%s prev=%02X %02X %s" % (
            i, secname, ("%08X" % va) if va else "?", p2, p1, kind))
        i = data.find(needle, i + 1)

    # --- scan 4: E8/E9 rel32 to targets ---
    print("[scan:e8e9] call/jmp targets:")
    for tgt, label in sorted(CALL_TARGETS.items()):
        # brute walk every offset, check op E8/E9 and target
        sites = []
        for off in range(traddr, traddr + trsize - 5):
            op = data[off]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", data, off + 1)[0]
                secname, va = sec_of_off(off)
                if va + 5 + rel == tgt:
                    sites.append((va, "call" if op == 0xE8 else "jmp"))
        print("  %s %08X hits=%d %s" % (label, tgt, len(sites), sites))

    # --- scan 5: hex windows for interp-internal sites ---
    print("[scan:interp-windows]")
    needle_a0 = struct.pack("<I", 0x000028A0)
    needle_98 = struct.pack("<I", 0x00002898)
    for needle, tag in ((needle_a0, "28a0"), (needle_98, "2898")):
        i = data.find(needle, traddr, traddr + trsize)
        while i >= 0:
            secname, va = sec_of_off(i)
            if INTERP_ENTRY <= va < INTERP_ENTRY + INTERP_LEN:
                lo = max(traddr, i - 112)
                print("  -- site %08X (%s) window %08X..%08X" % (va, tag, lo, i + 16))
                for row in range(lo, min(i + 16, traddr + trsize), 16):
                    chunk = data[row:row + 16]
                    hexs = " ".join("%02X" % b for b in chunk)
                    asc = "".join(chr(b) if 32 <= b < 127 else "." for b in chunk)
                    secname2, va2 = sec_of_off(row)
                    print("    %08X  %-47s  %s" % (va2, hexs, asc))
            i = data.find(needle, i + 1, traddr + trsize)


if __name__ == "__main__":
    main()
