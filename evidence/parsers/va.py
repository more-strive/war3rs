"""本地 PE 内存视图：VA -> 字节 / 指针表。用法：
  python va.py <va> [len]         hexdump
  python va.py <va> --ptrs [n]    按 dword 解析为指针，标注落在 .text 的
"""
import struct
import sys

PATH = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
blob = open(PATH, "rb").read()
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, image_base + vaddr, vsize, raddr, rsize))


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            o = ra + (va - sva)
            return name, blob[o:o + n]
    raise SystemExit("VA 不在任何段: %08x" % va)


def where(v):
    for name, sva, vsz, ra, rs in secs:
        if sva <= v < sva + max(vsz, rs):
            return name
    return "?"


va = int(sys.argv[1], 16)
if "--ptrs" in sys.argv:
    n = int(sys.argv[sys.argv.index("--ptrs") + 1]) if len(sys.argv) > sys.argv.index("--ptrs") + 1 else 16
    name, b = read(va, n * 4)
    print("[%s] %08x 指针表 (%d):" % (name, va, n))
    for i in range(n):
        v = struct.unpack_from("<I", b, i * 4)[0]
        print("  +%03x  %08x  %s" % (i * 4, v, where(v)))
else:
    ln = int(sys.argv[2]) if len(sys.argv) > 2 else 128
    name, b = read(va, ln)
    print("[%s] %08x len=%d" % (name, va, ln))
    for i in range(0, len(b), 16):
        c = b[i:i + 16]
        print("%08x  %-47s  %s" % (va + i, c.hex(" "),
                                   "".join(chr(x) if 32 <= x < 127 else "." for x in c)))
