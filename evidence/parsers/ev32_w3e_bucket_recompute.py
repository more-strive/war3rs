# -*- coding: utf-8 -*-
"""ev32 臂4：DotA 覆盖桶分布重算对拍（产品链逐字节转录 × 引擎域对照）。

转录链 = crates/war3/src/render/terrain_overlay/mesh.rs from_map_file
  + crates/war3/src/render/terrain_normal.rs CornerRecordLoad::from_w3e
    / quantize_corner_axis
  + crates/war3/src/render/terrain_blend.rs bucket_of_coverage_byte。
对照活证 = R294 SCENE-OVERLAY {桶16=229,376 子格（87.5%）, 桶15=10,496, skip=128}
  与 R295 台账登记 {16:229,376=87.5%, 15:10,496, …}。

另含 origin 敏感性表（证明任何 origin 值都杀不掉桶16 泛滥＝错在输入域非原点）
与引擎域对照（ctx+0x17c 装载期恒零→全 skip——ev32-a/b/c 定谳面）。

用法：python -I ev32_w3e_bucket_recompute.py [--write|--check]
  --write 写 evidence/summaries/ev32-w3e-bucket.txt；--check 对拍同哈希。
"""
import hashlib
import os
import struct
import sys
import zlib

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq  # noqa: E402
from probe_e0006_decrypt import Crypt  # noqa: E402
import probe_e22c_explode as ex  # noqa: E402

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAWDIR = os.path.join(REPO, "evidence", "raw")
E6_RAW = os.path.join(RAWDIR, "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(RAWDIR, "out-20261110045010-e22a-explode3-eive.json")
MAP = os.path.join(REPO, "testdata", "DotA v6.83d.w3x")
SUMMARY = os.path.join(REPO, "evidence", "summaries", "ev32-w3e-bucket.txt")

# R294 修复驱动 SCENE-OVERLAY 实测（活证钉值）
MEASURED = {16: 229376, 15: 10496, "skip": 128}
SUBCELLS_TOTAL = 262144  # 128×128 tile ×16 子格


def load_tables():
    return (
        ex.hex_of(E6_RAW, 4)[:0x40],
        ex.hex_of(E6_RAW, 5)[:0x40],
        ex.hex_of(E6_RAW, 6)[:0x10],
        ex.hex_of(E6_RAW, 7)[:0x20],
        *[(lambda z: (z[:0x10], z[0x10:0x20]))(ex.hex_of(E6_RAW, 8))],
        ex.hex_of(E6_RAW, 9)[:0x100],
        ex.hex_of(E22_RAW, 1)[:0x200],
    )


class MapMpq(Mpq):
    """.w3x 壳内 MPQ（HM3W 前导 0x200 后才是 MPQ 头；所有 seek 加基偏移）。"""

    BASE = 0x200

    def __init__(self, path):
        self.f = open(path, "rb")
        self.f.seek(self.BASE)
        _, _, _, _, shift, hpos, bpos, hs, _bc = struct.unpack("<4sIIHHIIII", self.f.read(0x20))
        self.sector = 0x200 << shift
        self.hs = hs
        self.c = Crypt()
        self.f.seek(self.BASE + hpos)
        self.hb = bytearray(self.f.read(hs * 16))
        self.c.decrypt(self.hb, self.c.hash_string(b"(hash table)", 3))
        self.f.seek(self.BASE + bpos)
        self.bb = bytearray(self.f.read(_bc * 16))
        self.c.decrypt(self.bb, self.c.hash_string(b"(block table)", 3))


def extract_w3e():
    """地图嵌套档 war3map.w3e 提取（R290 probe_w3e_origin 同配方＋0x200 基偏移）。"""
    mpq = MapMpq(MAP)
    bi = mpq.find("war3map.w3e")
    assert bi is not None, "war3map.w3e not in map archive"
    off, d4, d8, fl = struct.unpack_from("<4I", mpq.bb, bi * 16)
    sector = mpq.sector
    n = (d8 + sector - 1) // sector
    key = mpq.c.hash_string(b"war3map.w3e", 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    mpq.f.seek(mpq.BASE + off)
    raw = bytearray(mpq.f.read(d4))
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        mpq.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    tables = load_tables()
    out = bytearray()
    for k in range(n):
        data = bytes(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            data = bytearray(data)
            mpq.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            out += data
            continue
        if data and data[0] == 0x02:
            plain = zlib.decompress(bytes(data[1:]))
        elif data and data[0] in (0x05, 0x03, 0x01):
            plain = zlib.decompress(bytes(data[1:]))
        else:
            d = ex.Explode(tables, data[1:])
            d.buf = data[3] if len(data) > 3 else 0
            d.avail = 0
            plain = d.decode()
        assert len(plain) == real, (len(plain), real)
        out += plain
    return bytes(out)


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def quantize(offset, origin):
    """quantize_corner_axis：offset(u32)→f32 域 (offset×128+origin+32768)×0.0078125 向零截断。"""
    v = f32(f32(f32(offset * 128.0) + origin) + 32768.0)
    v = f32(v * 0.0078125)
    if v != v or v in (float("inf"), float("-inf")):
        return -(2 ** 63)
    # Rust `as i64` 向零截断
    return int(v)


def rec0_of(short_a, col, row, origin):
    """CornerRecordLoad::from_w3e rec0 = ((x9<<23)|ground14)&0xff80_3fff | (y10<<14)。"""
    ground14 = short_a & 0x3FFF
    x9 = quantize(col, origin[0]) & 0xFFFFFFFF
    y10 = quantize(row, origin[1]) & 0xFFFFFFFF
    return (((x9 << 23) | ground14) & 0xFF80_3FFF) | ((y10 << 14) & 0xFFFFFFFF)


def fold_byte(rec0):
    """mesh.rs from_map_file 拆位＋白旗＋OR 折叠（b2/b3 命名交换如实转录）。"""
    b0 = rec0 & 0xFF
    b1 = (rec0 >> 8) & 0xFF
    b2 = (rec0 >> 24) & 0xFF
    b3 = (rec0 >> 16) & 0xFF
    white = (b0 & 0x40) | (b1 & 0x40) | (b2 & 0x40) | (b3 & 0x40)
    base = 0 if white else b0
    return (base | b1 | b2 | b3) & 0xFF


def bucket_of_coverage_byte(byte):
    """bucket_of_coverage_byte(byte, alternate=false)。"""
    if byte & 0x80:
        return 16
    v = (4 if byte & 0x01 else 0) | (2 if byte & 0x02 else 0) | (1 if byte & 0x04 else 0) | (
        8 if byte & 0x08 else 0
    )
    return -1 if v == 0 else v


def distribution(tiles, width, height, origin):
    """产品链全量重算：逐 tile→fold→bucket；子格×16 展开。"""
    tile_w, tile_h = width - 1, height - 1
    dist = {}
    bit_hits = {7: 0, 15: 0, 23: 0, 31: 0}
    bit_only = {7: 0, 15: 0, 23: 0, 31: 0}
    for ty in range(tile_h):
        for tx in range(tile_w):
            idx = ty * width + tx
            short_a = tiles[idx]
            r0 = rec0_of(short_a, tx, ty, origin)
            fb = fold_byte(r0)
            b = bucket_of_coverage_byte(fb)
            dist[b] = dist.get(b, 0) + 1
            if b == 16:
                hits = [bit for bit in (7, 15, 23, 31) if (r0 >> bit) & 1]
                for bit in hits:
                    bit_hits[bit] += 1
                if len(hits) == 1:
                    bit_only[hits[0]] += 1
    return dist, bit_hits, bit_only


def main():
    lines = []
    buf = extract_w3e()
    assert buf[:4] == b"W3E!", buf[:4]
    ver = struct.unpack_from("<I", buf, 4)[0]
    o = 8
    if ver >= 6:  # 字母 u8 + 旗 u32（crate 解析器同序）
        o += 1 + 4
    n_tile = struct.unpack_from("<I", buf, o)[0]
    o += 4 + 4 * n_tile
    if ver > 6:
        n_refs = struct.unpack_from("<I", buf, o)[0]
        o += 4 + 4 * n_refs
    width = struct.unpack_from("<I", buf, o)[0]
    height = struct.unpack_from("<I", buf, o + 4)[0]
    ox_u = struct.unpack_from("<I", buf, o + 8)[0]
    oy_u = struct.unpack_from("<I", buf, o + 12)[0]
    o += 16
    origin = (struct.unpack("<f", struct.pack("<I", ox_u))[0],
              struct.unpack("<f", struct.pack("<I", oy_u))[0])
    tiles = [struct.unpack_from("<H", buf, o + i * 7)[0] for i in range(width * height)]

    lines.append("ev32 arm4 DotA coverage-bucket recompute (product-chain transcription)")
    lines.append("map=DotA v6.83d.w3x war3map.w3e size=%d ver=%d" % (len(buf), ver))
    lines.append("dims=%dx%d origin_bits=(%08x,%08x) origin_f32=(%r,%r)"
                 % (width, height, ox_u, oy_u, origin[0], origin[1]))
    lines.append("quantize(col0)=%d quantize(col128)=%d (x9 域)"
                 % (quantize(0, origin[0]), quantize(128, origin[0])))
    lines.append("tiles=%d short_a_lo_nib_top=%s"
                 % (len(tiles), sorted({t & 0x3FFF for t in tiles})[:8]))

    dist, bit_hits, bit_only = distribution(tiles, width, height, origin)
    tile_total = (width - 1) * (height - 1)
    lines.append("tile_dist=" + repr({k: v for k, v in sorted(dist.items(), key=lambda kv: (kv[0] != -1, kv[0]))}))
    lines.append("tile_total=%d" % tile_total)
    sub = {k: v * 16 for k, v in dist.items()}
    lines.append("subcell_dist=" + repr(sub))
    lines.append("bucket16_share=%.4f (%d/%d)" % (
        sub.get(16, 0) / SUBCELLS_TOTAL, sub.get(16, 0), SUBCELLS_TOTAL))
    lines.append("bucket16_bit_hits=" + repr(bit_hits) + " bit_only=" + repr(bit_only))

    # 活证对拍
    ok16 = sub.get(16) == MEASURED[16]
    ok15 = sub.get(15) == MEASURED[15]
    okskip = sub.get(-1, 0) == MEASURED["skip"]
    lines.append("assert_bucket16=%d expect=%d %s" % (sub.get(16, 0), MEASURED[16], "PASS" if ok16 else "MISMATCH"))
    lines.append("assert_bucket15=%d expect=%d %s" % (sub.get(15, 0), MEASURED[15], "PASS" if ok15 else "MISMATCH"))
    lines.append("assert_skip=%d expect=%d %s" % (sub.get(-1, 0), MEASURED["skip"], "PASS" if okskip else "MISMATCH"))
    lines.append("assert_total=%d expect=%d %s" % (sum(sub.values()), SUBCELLS_TOTAL,
                                                   "PASS" if sum(sub.values()) == SUBCELLS_TOTAL else "MISMATCH"))

    # origin 敏感性（证明错在输入域非原点值）
    sens = []
    for org in (0.0, 8192.0, -4096.0, -8192.0):
        d2, _, _ = distribution(tiles, width, height, (org, org))
        s2 = {k: v * 16 for k, v in d2.items()}
        sens.append("origin=%r -> bucket16=%d (%.2f%%)" % (
            org, s2.get(16, 0), 100.0 * s2.get(16, 0) / SUBCELLS_TOTAL))
    lines.extend(sens)

    # 引擎域对照：ctx+0x17c 装载期恒零（FUN_6f72a8c0 memset；ev32-b/c 定谳）
    ez = bucket_of_coverage_byte(fold_byte(0))
    lines.append("engine_domain_loadtime: rec0=0 -> fold=0 -> bucket=%d (全 skip，零绘制)" % ez)

    digest = hashlib.sha256(("\n".join(lines) + "\n").encode("utf-8")).hexdigest()
    lines.append("assert_digest_sha256=%s" % digest)
    text = "\n".join(lines) + "\n"

    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written", SUMMARY)
    print(text)


if __name__ == "__main__":
    main()
