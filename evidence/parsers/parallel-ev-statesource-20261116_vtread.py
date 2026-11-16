#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""parallel-ev-statesource-20261116 零桥扫描二：订阅类 vtable 定位+GetEventGameState 字节窗。

输入：Game.dll 本地字节直读（sha256 门）。方法：
  1. abs32 扫描（.rdata/.data）：FUN_6f25f8b0（Variable 订阅 notify 候选槽3）与
     FUN_6f25e560（Alliance/GameState 族槽3 体）→ 回扫连续 .text 指针段=vtable 首，
     base-4 读 RTTI COL→TD→类名（校准对 e0083：COL 0x6fa6f0f4→TD 0x6fb7d214）；
  2. 两 vtable 槽 0..31 dump（槽3/槽30/槽31 语义对位）；
  3. CGameVarChangedEvent vtable 定位：FUN_6f262710 是 TSHashTable ctor 非 vtable；
     改以 CGameState::vftable（FUN_6f262a60 内 imm32 — 零桥找 ctor 内 c7 01 <imm> 形）
     不做，仅 dump 已知 CVariableEventReg vt 0x6f9734e8 槽 0..31 对照；
  4. 0x6f1e22b0（GetEventGameState，Ghidra 无过程）96B 字节窗 hex 转储供人工解码。
只读；stdout 双跑同哈希。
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

NOTIFY_BODIES = [0x6F25F8B0, 0x6F25E560]
KNOWN_VTS = [("CVariableEventReg", 0x6F9734E8)]
CALIB_COL = 0x6FA6F0F4
CALIB_TD = 0x6FB7D214
CALIB_NAME = ".?AVCDialogEvent@@"
BYTE_WINDOWS = [
    (0x6F1E22B0, 96),   # GetEventGameState（Ghidra 无过程，手工解码）
    (0x6F1DB750, 16),   # ConvertFGameState（增补T 恒等族块内——验证恒等或 +N）
    (0x6F1DB7B0, 16),   # ConvertIGameState（同上）
    (0x6F262D6C, 32),   # 未定义区 imm32 0x80268 站点上下文
]


def main():
    data = open(DLL, "rb").read()
    digest = hashlib.sha256(data).hexdigest()
    print("# parallel-ev-statesource-20261116 zero-bridge vtread")
    print("# sha256: %s" % digest)
    assert digest == DLL_SHA256, "sha256 gate"

    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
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

    def sec_of_off(o):
        for name, sva, vsize, raddr, rsize in secs:
            if raddr <= o < raddr + rsize:
                return name, sva + (o - raddr)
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
        return struct.unpack_from("<I", data, o)[0] if o is not None else None

    def cstr(va, maxlen=96):
        o = va2off(va)
        if o is None:
            return None
        end = data.find(b"\0", o, o + maxlen)
        return data[o:end].decode("ascii", "replace") if end > o else None

    text = None
    rdata = None
    for name, sva, vsize, raddr, rsize in secs:
        if name == ".text":
            text = (sva, sva + vsize, raddr, raddr + rsize)
        if name == ".rdata":
            rdata = (sva, sva + vsize, raddr, raddr + rsize)
    print("# .text %08X..%08X .rdata %s" % (
        text[0], text[1], tuple(hex(x) for x in rdata)))

    def is_text(v):
        return v is not None and text[0] <= v < text[1]

    td_cal = rd32(CALIB_COL + 0xC)
    name_cal = cstr(td_cal + 8) if td_cal else None
    print("# RTTI calib: %08X -> TD %s name %s" % (
        CALIB_COL, hex(td_cal) if td_cal else None, name_cal))
    assert td_cal == CALIB_TD and name_cal == CALIB_NAME

    def rtti_of(base):
        col = rd32(base - 4)
        if not col:
            return None
        td = rd32(col + 0xC)
        if not td:
            return None
        return col, rd32(col + 4), td, cstr(td + 8)

    def find_vtables(target):
        """abs32 scan .rdata for target; back-scan to vtable base; report slots."""
        out = []
        needle = struct.pack("<I", target)
        i = data.find(needle, rdata[2], rdata[3])
        while i >= 0:
            secname, va = sec_of_off(i)
            # back-scan while previous dword is a .text ptr
            base = va
            while True:
                prev = rd32(base - 4)
                if is_text(prev):
                    base -= 4
                else:
                    break
            slot = (va - base) // 4
            rt = rtti_of(base)
            out.append((base, slot, rt))
            print("  hit %08X -> vt_base %08X slot %d rtti %s" % (
                va, base, slot, rt[3] if rt else None))
            i = data.find(needle, i + 1, rdata[3])
        return out

    def dump_vt(base, count=32):
        print("  -- vt %08X slots 0..%d" % (base, count - 1))
        for s in range(count):
            v = rd32(base + s * 4)
            print("    slot %2d +0x%02x : %s" % (s, s * 4, ("%08X" % v) if v else "None"))

    for t in NOTIFY_BODIES:
        print("[vt-hunt:%08X]" % t)
        vts = find_vtables(t)
        seen = set()
        for base, slot, rt in vts:
            if base in seen or slot != 3:
                continue
            seen.add(base)
            dump_vt(base, 32)

    for label, base in KNOWN_VTS:
        print("[known-vt:%s %08X]" % (label, base))
        rt = rtti_of(base)
        print("  rtti:", rt[3] if rt else None)
        dump_vt(base, 32)

    for va, n in BYTE_WINDOWS:
        print("[bytes:%08X +%d]" % (va, n))
        off = va2off(va)
        for row in range(0, n, 16):
            chunk = data[off + row:off + row + 16]
            print("  %08X  %s" % (va + row, " ".join("%02X" % b for b in chunk)))


if __name__ == "__main__":
    main()
