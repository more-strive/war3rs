#!/usr/bin/env python3
"""E-0223 零桥探针：CSimpleTexture 族 vtable 定位与槽表直读（断言式，双跑同哈希）。

输入：冻结 Game.dll（sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a，
e0002 基准）。
方法（MSVC RTTI 正向解码，与 probe_e0222_vtable_slots.py 反向法同源；COL 解码校准对
e0083 COL 0x6fa6f0f4→TD 0x6fb7d214=.?AVCDialogEvent@@）：
  1. 手工解析 PE32 节表，建 VA<->file offset 映射；
  2. .rdata/.data 搜类名 TD 串（".?AV<cls>@@"）→ TD VA = 串 VA - 8；
  3. TD 指针站 s（=COL+0xC）→ COL 候选 = s-0xC，校验 sig==0 ∧ *(COL+0xC)==TD，
     adj=*(COL+4)（this 调整量，0xb4=次基子对象）；
  4. COL 的 .rdata/.data 引用站 t → vtable base = t+4；槽表 = base 起连续 .text 指针；
  5. 断言输出（确定性序）。
只读，不写任何文件；stdout 供 evidence/summaries/e0223-*.txt 登记与消费断言。
"""
import struct
import sys
import hashlib

DLL = sys.argv[1] if len(sys.argv) > 1 else (
    r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
)

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 类名 → 断言锚（无则只记录不断言）
ASSERTS = {
    "CSimpleTexture": {
        "td": 0x6FB7D820, "cols": {0x6FA6FEC4: 0},
        "vtables": {
            0x6F95CDC4: {"adj": 0, "nslots": 14,
                         "slots": {0: 0x6F0C0730, 1: 0x6F0BD240, 2: 0x6F0BFF90,
                                   3: 0x6F0BD920, 4: 0x6F0BCE10, 13: 0x6F0C0190}},
        },
    },
    "CSimpleFrame": {
        "td": 0x6FB7D580, "cols": {0x6FA6F984: 0},
        "vtables": {
            0x6F95C8A4: {"adj": 0, "nslots": 27,
                         "slots": {0: 0x6F0B99C0, 1: 0x6F0BD240, 2: 0x6F0B9250}},
        },
    },
    "CSimpleFontString": {
        "td": 0x6FB7D840, "cols": {0x6FA6FF14: 0},
        "vtables": {
            0x6F95CE00: {"adj": 0, "nslots": 14,
                         "slots": {0: 0x6F0C06B0, 1: 0x6F0BD240, 2: 0x6F0BFF60,
                                   5: 0x6F0C0D90}},
        },
    },
    "CBackdropFrame": {
        "td": 0x6FB7D0C0, "cols": {0x6FA6ECAC: 0, 0x6FA6ED0C: 0xB4},
        "vtables": {
            0x6F95AC3C: {"adj": 0, "nslots": 62,
                         "slots": {0: 0x6F031FB0, 9: 0x6F099210, 10: 0x6F0A4480,
                                   11: 0x6F0A4C90, 12: 0x6F0A4450}},
            0x6F95AD38: {"adj": 0xB4, "nslots": 9,
                         "slots": {1: 0x6F0A43C0, 4: 0x6F0BCE10}},
        },
    },
    "CFrame": {
        "td": 0x6FB7CF98, "cols": {0x6FA6EB34: 0, 0x6FA6EB48: 0xB4},
        "vtables": {
            0x6F95A760: {"adj": 0, "nslots": 57,
                         "slots": {9: 0x6F099210, 10: 0x6F0A22B0, 11: 0x6F0A2300,
                                   12: 0x6F09BAC0, 13: 0x6F0A2270, 46: 0x6F0A20F0,
                                   47: 0x6F0A1F80, 54: 0x6F0A1870}},
            0x6F95A848: {"adj": 0xB4, "nslots": 9,
                         "slots": {1: 0x6F0BD240, 3: 0x6F0A2730}},
        },
    },
    "CLayoutFrame": {
        "td": 0x6FB7CFB0, "cols": {0x6FA6FC00: 0},
        "vtables": {
            0x6F95CB54: {"adj": 0, "nslots": 9,
                         "slots": {0: 0x6F0BD310, 1: 0x6F0BD240, 3: 0x6F0BD920}},
        },
    },
}


def main():
    data = open(DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    print("# file:", DLL)
    print("# sha256:", sha)
    assert sha == EXPECT_SHA, "hash gate fail: %s" % sha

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

    def va2off(va):
        for _, sva, vsize, raddr, rsize in secs:
            if sva <= va < sva + max(vsize, rsize):
                d = va - sva
                return raddr + d if d < rsize else None
        return None

    def rd32(va):
        o = va2off(va)
        return struct.unpack_from("<I", data, o)[0] if o is not None else None

    def cstr(va, maxlen=80):
        o = va2off(va)
        if o is None:
            return None
        end = data.find(b"\0", o, o + maxlen)
        return data[o:end].decode("ascii", "replace") if end > o else None

    def in_text(v):
        if v is None:
            return False
        for n, sva, vsize, _, _ in secs:
            if n == ".text" and sva <= v < sva + vsize:
                return True
        return False

    def scan_refs(value, secnames=(".rdata", ".data")):
        packed = struct.pack("<I", value)
        out = []
        for n, sva, vsize, raddr, rsize in secs:
            if n not in secnames:
                continue
            blob = data[raddr:raddr + rsize]
            j = 0
            while True:
                k = blob.find(packed, j)
                if k < 0:
                    break
                if k % 4 == 0:
                    out.append(sva + k)
                j = k + 1
        return out

    n_assert = 0
    for cls in sorted(ASSERTS):
        spec = ASSERTS[cls]
        pat = (".?AV" + cls + "@@").encode()
        i = data.find(pat)
        assert i > 0, "TD string not found: %s" % cls
        td_va = None
        for _, sva, vsize, raddr, rsize in secs:
            if raddr <= i < raddr + rsize:
                td_va = sva + (i - raddr) - 8
        assert td_va == spec["td"], "TD VA %s != %s" % (td_va, spec["td"])
        assert cstr(td_va + 8) == ".?AV" + cls + "@@"
        print("[ok] TD %s @ %08X" % (cls, td_va))
        n_assert += 2

        # COL：TD 指针站 -0xC
        found_cols = {}
        for site in scan_refs(td_va):
            col = site - 0xC
            if col % 4:
                continue
            if rd32(col) == 0 and rd32(col + 0xC) == td_va:
                adj = rd32(col + 4)
                found_cols[col] = adj
        for col, adj in sorted(spec["cols"].items()):
            assert col in found_cols, "COL %08X not found for %s" % (col, cls)
            assert found_cols[col] == adj, "COL %08X adj %s != %s" % (
                col, found_cols[col], adj)
            print("[ok] COL %s %08X adj=0x%X" % (cls, col, found_cols[col]))
            n_assert += 2

        # vtable：COL 引用站 +4
        vt_by_col = {}
        for col in found_cols:
            for site in scan_refs(col, (".rdata",)):
                base = site + 4
                if in_text(rd32(base)):
                    vt_by_col.setdefault(col, base)
        for base, vspec in sorted(spec["vtables"].items()):
            col_expect = [c for c, b in vt_by_col.items() if b == base]
            assert col_expect, "vtable %08X (%s): no COL backref" % (base, cls)
            col = col_expect[0]
            slots = []
            s = base
            while in_text(rd32(s)) and len(slots) < 128:
                slots.append(rd32(s))
                s += 4
            assert len(slots) == vspec["nslots"], (
                "vtable %08X slots %d != %d" % (base, len(slots), vspec["nslots"]))
            assert rd32(col + 4) == vspec["adj"], (
                "vtable %08X adj %s != %s" % (base, rd32(col + 4), vspec["adj"]))
            for idx, val in sorted(vspec["slots"].items()):
                assert slots[idx] == val, (
                    "vtable %08X slot[%d]=%08X != %08X" % (
                        base, idx, slots[idx], val))
            print("[ok] vtable %s %08X adj=0x%X slots=%d key=%s" % (
                cls, base, vspec["adj"], len(slots),
                {i: "%08X" % v for i, v in sorted(vspec["slots"].items())}))
            n_assert += 2 + len(vspec["slots"])
    print("\n== ALL PASS (%d asserts) ==" % n_assert)


if __name__ == "__main__":
    main()
