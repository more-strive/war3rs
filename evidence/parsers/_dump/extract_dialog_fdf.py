# 一次性侦查脚本（不入仓纪律外的临时件；本文件在 _dump/ 未跟踪区）：
# 从 war3.mpq 抽 DialogWar3.fdf 供本窗人工核对帧名/结构。
import sys, os, struct, zlib

sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..")))
from probe_e0006_decrypt import Crypt

MPQ = sys.argv[1] if len(sys.argv) > 1 else r"testdata/WarcraftIIIFrozenThrone/war3.mpq"
SEP = chr(92)  # backslash


def base_name(name: str) -> str:
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1 :]
    i = p.rfind(SEP)
    if i >= 0:
        p = p[i + 1 :]
    return p


def main():
    c = Crypt()
    f = open(MPQ, "rb")
    hdr = f.read(0x20)
    _, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", hdr)
    sector = 0x200 << shift
    f.seek(hpos)
    hb = bytearray(f.read(hs * 16))
    c.decrypt(hb, c.hash_string(b"(hash table)", 3))
    f.seek(bpos)
    bb = bytearray(f.read(bc * 16))
    c.decrypt(bb, c.hash_string(b"(block table)", 3))

    def find(name_b):
        n0, n1, n2 = (c.hash_string(name_b, t) for t in (0, 1, 2))
        idx = n0 & (hs - 1)
        start = idx
        while True:
            e1, e2, lp, bi = struct.unpack_from("<4I", hb, idx * 16)
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                return bi
            idx = (idx + 1) & (hs - 1)
            if idx == start:
                return None

    def read_file(name):
        bi = find(name.encode("ascii"))
        if bi is None:
            return None
        off, d4, d8, fl = struct.unpack_from("<4I", bb, bi * 16)
        if fl & 0xFF00 == 0:
            f.seek(off)
            return f.read(d8)
        n = (d8 + sector - 1) // sector
        key = c.hash_string(base_name(name).encode("ascii"), 3)
        if fl & 0x20000:
            key = (((off - 0) + key) ^ d8) & 0xFFFFFFFF
        f.seek(off)
        raw = bytearray(f.read(d4))
        tr = raw[: 4 * (n + 1)]
        if fl & 0x10000:
            c.decrypt(tr, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), tr)
        out = bytearray()
        for k in range(n):
            data = bytes(raw[table[k] : table[k + 1]])
            if fl & 0x10000:
                data = bytearray(data)
                c.decrypt(data, (key + k) & 0xFFFFFFFF)
            real = sector
            if k == n - 1:
                tail = d8 & (sector - 1)
                if tail:
                    real = tail
            if len(data) == real:
                out += data
                continue
            marker = data[0]
            if marker == 0x02:
                out += zlib.decompress(bytes(data[1:]))
            else:
                raise RuntimeError("marker %x" % marker)
        return bytes(out)

    data = read_file(r"UI" + SEP + "FrameDef" + SEP + "Glue" + SEP + "DialogWar3.fdf")
    print("len", len(data))
    out = os.path.join(os.path.dirname(__file__), "DialogWar3.fdf.txt")
    open(out, "wb").write(data)
    print("wrote", out)


main()
