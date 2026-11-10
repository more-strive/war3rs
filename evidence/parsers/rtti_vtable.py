"""从 RTTI TypeDescriptor 反推 vtable：
  TD(va) -> 被 COL 引用 -> COL 被 vtable[-1] 引用 -> vtable
用法：python rtti_vtable.py 0x6fb7e4e0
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


def where(v):
    for name, sva, vsz, ra, rs in secs:
        if sva <= v < sva + max(vsz, rs):
            return name
    return "?"


def find_dword(val):
    out = []
    pat = struct.pack("<I", val)
    for name, sva, vsz, ra, rs in secs:
        data = blob[ra:ra + rs]
        start = 0
        while True:
            i = data.find(pat, start)
            if i < 0:
                break
            out.append(sva + i)
            start = i + 1
    return out


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + rs:
            o = ra + (va - sva)
            return blob[o:o + n]
    raise SystemExit("bad va %08x" % va)


td = int(sys.argv[1], 16)
print("TD  %08x  %s" % (td, read(td + 8, 48).split(b"\0")[0].decode("latin1", "replace")))
cols = [a for a in find_dword(td) if where(a - 12) in (".rdata", ".data")]
print("COL 候选:", [hex(a) for a in cols])
for col in cols:
    # COL: signature, offset, cdOffset, pTypeDescriptor, pClassDescriptor
    sig, off_, cdoff, ptd = struct.unpack_from("<IIII", read(col - 12, 16), 0)
    print("  COL %08x sig=%d td=%08x" % (col - 12, sig, ptd))
    for vtp in find_dword(col - 12):
        vt = vtp + 4
        n = 0
        b = read(vt, 256)
        print("    vtable @ %08x [%s]" % (vt, where(vt)))
        for i in range(0, 200, 4):
            f = struct.unpack_from("<I", b, i)[0]
            if where(f) != ".text":
                break
            print("      +%03x  %08x" % (i, f))
            n += 1
        print("      (%d 个函数槽)" % n)
