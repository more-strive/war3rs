# 一次性侦查（_dump 未跟踪区）：DialogWar3.fdf 在各 MPQ 档的存在性+哈希对拍
# （生效档链口径=E-0130 覆盖序 [8,3,1,0]；E-0243 生效档三分只覆盖扩屏九页，
#  DialogWar3.fdf 档位未登记——本脚本核对刀1装载档位）。
import hashlib
import os
import struct
import sys
import zlib

sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..")))
from probe_e0006_decrypt import Crypt

SEP = chr(92)
NAME = "UI" + SEP + "FrameDef" + SEP + "Glue" + SEP + "DialogWar3.fdf"


def base_name(name: str) -> str:
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1 :]
    i = p.rfind(SEP)
    if i >= 0:
        p = p[i + 1 :]
    return p


def open_archive(path):
    c = Crypt()
    f = open(path, "rb")
    hdr = f.read(0x20)
    magic, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", hdr)
    sector = 0x200 << shift
    f.seek(hpos)
    hb = bytearray(f.read(hs * 16))
    c.decrypt(hb, c.hash_string(b"(hash table)", 3))
    f.seek(bpos)
    bb = bytearray(f.read(bc * 16))
    c.decrypt(bb, c.hash_string(b"(block table)", 3))
    return c, f, hb, bb, hs, sector


def read_file(c, f, hb, bb, hs, sector, name):
    n0, n1, n2 = (c.hash_string(name.encode("ascii"), t) for t in (0, 1, 2))
    idx = n0 & (hs - 1)
    start = idx
    while True:
        e1, e2, lp, bi = struct.unpack_from("<4I", hb, idx * 16)
        if bi == 0xFFFFFFFF:
            return None
        if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
            break
        idx = (idx + 1) & (hs - 1)
        if idx == start:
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


def main(install):
    for mpq in ["war3.mpq", "war3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"]:
        p = os.path.join(install, mpq)
        if not os.path.exists(p):
            print(f"{mpq}: 缺档")
            continue
        try:
            c, f, hb, bb, hs, sector = open_archive(p)
            data = read_file(c, f, hb, bb, hs, sector, NAME)
        except Exception as e:
            print(f"{mpq}: 读取异常 {e!r}")
            continue
        if data is None:
            print(f"{mpq}: 不含 {NAME}")
        else:
            print(f"{mpq}: 含 {NAME} len={len(data)} sha256={hashlib.sha256(data).hexdigest()}")


main(sys.argv[1] if len(sys.argv) > 1 else r"testdata/WarcraftIIIFrozenThrone")
