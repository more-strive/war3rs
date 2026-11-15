# -*- coding: utf-8 -*-
"""E-0234⑦ kerning 对差值表字节钉定探针（2026-11-15 消费刀）。

直读原档 Game.dll（E-0234 基线同档）`.rdata` DAT_6f95d6a0 36 字节，
断言：节表映射（非平映射）、36 字节十六进制、三条目 {key1,key2,value}
解码=数字 '1'(0x31)/小写 'l'(0x6c) 相邻对 +1.0；与 rust 承载表
（crates/war3/src/font/markup.rs KERN_PAIR_TABLE_E0234）逐条目同值。

用法：python -I evidence/parsers/probe_e0234_kerntable.py
退出码 0=全过（双跑同输出纪律）。
"""
import hashlib
import os
import struct
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
DLL = os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
VA = 0x6F95D6A0
EXPECT_HEX = (
    "31000000310000000000803f"
    "310000006c0000000000803f"
    "6c000000310000000000803f"
)

CHECKS = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    print(("PASS" if cond else "FAIL") + f": {name} {detail}")


def main():
    data = open(DLL, "rb").read()
    check("digest", hashlib.sha256(data).hexdigest() == DIGEST, "Game.dll sha256")
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    check("pe_sig", data[e_lfanew:e_lfanew + 4] == b"PE\x00\x00", "PE 头")
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    opt_size = struct.unpack_from("<H", data, coff + 16)[0]
    opt = coff + 20
    image_base = struct.unpack_from("<I", data, opt + 28)[0]
    check("image_base", image_base == 0x6F000000, hex(image_base))
    rva = VA - image_base
    off = None
    sec_name = None
    for i in range(nsec):
        s = opt + opt_size + i * 40
        name = data[s:s + 8].rstrip(b"\x00").decode("ascii", "replace")
        vsize, vaddr, rawsize, rawptr = struct.unpack_from("<IIII", data, s + 8)
        if vaddr <= rva < vaddr + max(vsize, rawsize):
            off = rawptr + (rva - vaddr)
            sec_name = name
            break
    check("section_mapped", off is not None and sec_name == ".rdata",
          f"sec={sec_name} off={hex(off) if off else None}")
    blob = data[off:off + 36]
    check("bytes36", blob.hex() == EXPECT_HEX, blob.hex())
    entries = [struct.unpack_from("<IIf", blob, i * 12) for i in range(3)]
    expect = [(0x31, 0x31, 1.0), (0x31, 0x6C, 1.0), (0x6C, 0x31, 1.0)]
    for i, (got, want) in enumerate(zip(entries, expect)):
        check(f"entry{i}", got == want, f"{got!r} vs {want!r}")
    # rust 承载表对合（源码字面量直读）。
    src = open(
        os.path.join(HERE, "..", "..", "crates", "war3", "src", "font", "markup.rs"),
        encoding="utf-8",
    ).read()
    for a, b in ((0x31, 0x31), (0x31, 0x6C), (0x6C, 0x31)):
        needle = f"(0x{a:x}, 0x{b:x}, 1.0)".lower()
        check(f"rust_table_{a:x}_{b:x}", needle in src.lower(), needle)
    ok = all(c for _, c, _ in CHECKS)
    print(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
