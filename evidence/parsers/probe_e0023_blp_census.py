# probe v1  2026-11-10  E-0023 BLP 格式普查：全档 .blp 头字段 @8/@20 直方图 + 逐值样本
# 前置：read_file 骨架复用 probe_e19c_realms.py / probe_e0023_blp.py（已真档验证路径）。
# 用法: python -I probe_e0023_blp_census.py <MPQ> <输出摘要.txt>
import hashlib
import struct
import sys
import zlib

sys.path.insert(0, __file__.rsplit("\\", 1)[0])
from probe_e0006_decrypt import Crypt

ARCHIVE_POS = 0


def base_name(name):
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1:]
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1:]
    return p


def main(mpq, dst):
    h = hashlib.sha256(open(mpq, "rb").read()).hexdigest()
    f = open(mpq, "rb")
    f.seek(0)
    hdr = f.read(0x20)
    _, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", hdr)
    sector = 0x200 << shift
    c = Crypt()
    f.seek(hpos)
    hb = bytearray(f.read(hs * 16))
    c.decrypt(hb, c.hash_string(b"(hash table)", 3))
    f.seek(bpos)
    bb = bytearray(f.read(bc * 16))
    c.decrypt(bb, c.hash_string(b"(block table)", 3))

    def find(nb):
        n0, n1, n2 = (c.hash_string(nb, t) for t in (0, 1, 2))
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
            return None, "MISSING"
        off, d4, d8, fl = struct.unpack_from("<4I", bb, bi * 16)
        if fl & 0xFF00 == 0:
            f.seek(off)
            return f.read(d8), fl
        n = (d8 + sector - 1) // sector
        key = c.hash_string(base_name(name).encode("ascii"), 3)
        if fl & 0x20000:
            key = (((off - ARCHIVE_POS) + key) ^ d8) & 0xFFFFFFFF
        f.seek(off)
        raw = bytearray(f.read(d4))
        tr = raw[: 4 * (n + 1)]
        if fl & 0x10000:
            c.decrypt(tr, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), tr)
        out = bytearray()
        for k in range(n):
            data = bytes(raw[table[k]: table[k + 1]])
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
            m = data[0]
            if m == 0x02:
                out += zlib.decompress(bytes(data[1:]))
            else:
                return None, "MARKER_%#x" % m
        return bytes(out), fl

    lf, _ = read_file("(listfile)")
    entries = [x.decode("ascii", "ignore") for x in lf.split(b"\r\n") if x.lower().endswith(b".blp")]
    hist8, hist20, hist_magic = {}, {}, {}
    pal_samples = []
    v20_seen = set()
    v20_samples = []
    errs = {}
    for e in entries:
        d, why = read_file(e)
        if d is None or len(d) < 0xA4:
            errs[repr(why)] = errs.get(repr(why), 0) + 1
            continue
        magic = d[:4]
        hist_magic[magic] = hist_magic.get(magic, 0) + 1
        v8 = struct.unpack_from("<I", d, 8)[0]
        v20 = struct.unpack_from("<I", d, 20)[0]
        hist8[v8] = hist8.get(v8, 0) + 1
        hist20[v20] = hist20.get(v20, 0) + 1
        if v8 == 1 and len(pal_samples) < 4:
            pal_samples.append((e, d))
        if v20 not in v20_seen and len(d) >= 160:
            v20_seen.add(v20)
            v20_samples.append((v20, e, d))

    out = ["E-0023 BLP 格式普查（probe_e0023_blp_census.py v1）",
           "MPQ sha256: %s" % h, ".blp 总数: %d（可读 %d）" % (len(entries), sum(hist_magic.values())),
           "读失败分布: %s" % errs,
           "magic 分布: %s" % {k.decode('latin1'): v for k, v in hist_magic.items()},
           "@8 分布: %s" % hist8, "@20 分布: %s" % hist20, ""]
    for v20, e, d in sorted(v20_samples):
        out.append("== @20=%d 首样本 %s (%d B)" % (v20, e, len(d)))
        out.append("   头 160B: %s" % d[:160].hex())
        out.append("   @0xA0 16B: %s" % d[0xA0:0xB0].hex())
        offs = struct.unpack_from("<16I", d, 0x20)
        lens = struct.unpack_from("<16I", d, 0x60)
        out.append("   mip0 off=0x%x len=0x%x | mip1 off=0x%x len=0x%x" % (offs[0], lens[0], offs[1], lens[1]))
        out.append("")
    for e, d in pal_samples:
        out.append("== @8==1 样本 %s (%d B)" % (e, len(d)))
        out.append("   头 160B: %s" % d[:160].hex())
        out.append("")
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
