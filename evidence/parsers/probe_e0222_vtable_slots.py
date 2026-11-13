#!/usr/bin/env python3
"""E-0222 零桥探针：5 直调点（槽1 求值编排 FUN_6f0bd240 的纯 vtable 派发
caller）的 .rdata vtable 槽位归属 + MSVC RTTI 类名解码。

输入：冻结 Game.dll（sha256 e04d1716...7b09d0c3a，e0002 基准）。
方法：
  1. 手工解析 PE32 节表，建 VA->file offset 映射（.text/.rdata/_RDATA/.data）；
  2. 对每个槽位命中地址（REA search_bytes所得）向低址按 4 字节步进回扫，
     连续「指向 .text 的 dword」段起点 = vtable 函数表首；
  3. MSVC 布局校验：base-4 = RTTI Complete Object Locator 指针（.rdata 内）、
     base-8/base-0xC = 0；COL+0xC = TypeDescriptor RVA（image base 相对），
     TD+0x10 = 类名串（".?AV..."）；
  4. 输出 slot = (hit - base)/4 与类名。
只读，不写任何文件；输出供 evidence/summaries/e0222-*.txt 登记与
tests/layout_e0143.rs 断言使用。
"""
import struct
import sys

DLL = sys.argv[1] if len(sys.argv) > 1 else (
    r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
)

HITS = {
    0x6F0A43C0: [0x6F95ABE4, 0x6F95AD3C, 0x6F98FDBC],
    0x6F0A6C70: [0x6F95AEC0],
    0x6F0ADAD0: [0x6F95BC58],
    0x6F0B4D70: [0x6F95C5C4],
    0x6F0B6050: [0x6F95C728],
}

# RTTI Complete Object Locator（零桥直读 [base-4]；TD 指针=COL+0xC 存绝对 VA、
# 类名串=TD+0x8 起 ".?AV..."；COL+4=this 调整量）。与 e0083 摘要 COL 表法一致
# （校准对：COL 0x6fa6f0f4→TD 0x6fb7d214=.?AVCDialogEvent@@）。
COLS = {
    0x6F95ABE0: 0x6FA6EC98,
    0x6F95AD38: 0x6FA6ED0C,
    0x6F98FDB8: 0x6FA87FE4,
    0x6F95AEBC: 0x6FA6ED7C,
    0x6F95BC54: 0x6FA6F49C,
    0x6F95C5C0: 0x6FA6F888,
    0x6F95C724: 0x6FA6F900,
}

TEXT = (0x6F001000, 0x6F94DFFF)
RDATA = (0x6F94E000, 0x6FB583FF)


def main():
    data = open(DLL, "rb").read()
    import hashlib
    print("# file:", DLL)
    print("# sha256:", hashlib.sha256(data).hexdigest())

    # --- PE 解析 ---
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

    def cstr(va, maxlen=64):
        o = va2off(va)
        if o is None:
            return None
        end = data.find(b"\0", o, o + maxlen)
        return data[o:end].decode("ascii", "replace") if end > o else None

    def is_text_ptr(v):
        return v is not None and TEXT[0] <= v < TEXT[1]

    for fn, sites in HITS.items():
        print("\n== trigger FUN_%08x ==" % fn)
        for hit in sites:
            # 回扫：连续 .text 指针段
            base = hit
            while True:
                prev = rd32(base - 4)
                if is_text_ptr(prev):
                    base -= 4
                else:
                    break
            col = rd32(base - 4)
            slot = (hit - base) // 4
            adj = td = name = None
            if base in COLS:
                col = COLS[base]
                adj = rd32(col + 4)
                td = rd32(col + 0xC)
                name = cstr(td + 8) if td else None
            print(
                "  hit=%08X vtable_base=%08X slot=%d col=%s adj=%s td=%s name=%s"
                % (hit, base, slot, hex(col) if col else None, adj, hex(td) if td else None, name)
            )


if __name__ == "__main__":
    main()
