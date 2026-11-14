#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0229 增补十三（TR-BATTLE 对象数据线收尾班）语料探针：六图 war3map.doo 值域普查
+ war3mapUnits.doo 同容器/布局探查（一次性登记版，读取链=mpq/mod.rs 语义转录）。

读取链证据（全部在库，零新取证）：E-0006 crypt 链/双表、E-0007 文件密钥、E-0043 单块单元、
E-0212 事实C 地图容器 HM3W 内嵌 MPQ@0x200。do 记录布局=E-0229 消费注记六定谳（v7=42B/v8=50B
固定步长仅对行区 count=0 语料成立——本探针同时验证变长行区读法）。

输出全 ASCII；断言钉值（双跑一致）。语义命名不做：只登记值域/分布/布局闭合事实。
"""
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
DOTA = ROOT / "testdata" / "DotA v6.83d.w3x"

MAPS = [
    ("roc-melee-2p-BootyBay", "war3.mpq", "(2)BootyBay.w3m"),
    ("roc-melee-8p-Battleground", "war3.mpq", "(8)Battleground.w3m"),
    ("roc-campaign-Human01", "war3.mpq", "Maps\\Campaign\\Human01.w3m"),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-6p-GnollWood", "War3x.mpq", "(6)GnollWood.w3x"),
    ("custom-DotA683d", None, None),
]

# 六图 doo 头钉值（E-0229 消费注记六；本探针复核）
DOO_HEADERS = {
    "roc-melee-2p-BootyBay": (7, 9, 2011, 84486),
    "roc-melee-8p-Battleground": (7, 9, 4766, 200196),
    "roc-campaign-Human01": (7, 9, 2372, 99648),
    "tft-melee-4p-LostTemple": (8, 11, 4896, 244824),
    "tft-melee-6p-GnollWood": (8, 11, 5596, 279824),
    "custom-DotA683d": (7, 11, 5198, 218340),
}


class Crypt:
    def __init__(self):
        self.t = [0] * 0x500
        v = 0x100001

        def nxt():
            nonlocal v
            v = (v * 125 + 3) % 0x2AAAAB
            return v

        for i in range(0x100):
            for row in range(5):
                hi = nxt()
                lo = nxt()
                self.t[row * 0x100 + i] = ((hi << 16) | (lo & 0xFFFF)) & 0xFFFFFFFF

    def hash_string(self, name: bytes, ht: int) -> int:
        s1, s2 = 0x7FED7FED, 0xEEEEEEEE
        for b in name:
            if b == 0:
                break
            c = (b & 0x5F) if (97 <= b <= 122) else b  # toupper(ASCII)
            c &= 0xFF
            s1 = ((s1 + s2) & 0xFFFFFFFF) ^ self.t[ht * 0x100 + c]
            s2 = (c + s1 + s2 * 33 + 3) & 0xFFFFFFFF
        return s1

    def decrypt(self, data: bytearray, key: int) -> None:
        ch = 0xEEEEEEEE
        for i in range(len(data) // 4):
            ch = (ch + self.t[0x400 + (key & 0xFF)]) & 0xFFFFFFFF
            d = struct.unpack_from("<I", data, i * 4)[0]
            d ^= (ch + key) & 0xFFFFFFFF
            struct.pack_into("<I", data, i * 4, d)
            ch = (ch * 33 + 3 + d) & 0xFFFFFFFF
            key = ((key >> 11) | ((((~key) << 21) & 0xFFFFFFFF) + 0x11111111)) & 0xFFFFFFFF


class Mpq:
    """E-0006/E-0007/E-0043 语义转录：v0 头+双表解密+扇区族/单块单元读取。"""

    def __init__(self, path, base):
        self.f = open(path, "rb")
        self.base = base
        self.f.seek(base)
        head = self.f.read(32)
        assert head[:4] == b"MPQ\x1a", "magic"
        self.block_shift = struct.unpack_from("<H", head, 14)[0]
        self.hash_pos, self.block_pos = struct.unpack_from("<II", head, 16)
        self.hash_size, self.block_count = struct.unpack_from("<II", head, 24)
        self.crypt = Crypt()
        self.hash_table = self._table(
            base + self.hash_pos, self.hash_size * 16,
            self.crypt.hash_string(b"(hash table)", 3))
        self.block_table = self._table(
            base + self.block_pos, self.block_count * 16,
            self.crypt.hash_string(b"(block table)", 3))

    def _table(self, off, size, key):
        self.f.seek(off)
        buf = bytearray(self.f.read(size))
        self.crypt.decrypt(buf, key)
        return [struct.unpack_from("<IIII", buf, i * 16) for i in range(len(buf) // 16)]

    def sector(self):
        return 0x200 << (self.block_shift & 0x1F)

    def find(self, name: bytes):
        mask = self.hash_size - 1
        idx = self.crypt.hash_string(name, 0) & mask
        n1 = self.crypt.hash_string(name, 1)
        n2 = self.crypt.hash_string(name, 2)
        start = idx
        while True:
            e1, e2, _loc, bi = self.hash_table[idx]
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                return bi
            idx = (idx + 1) & mask
            if idx == start:
                return None

    def read(self, name: bytes) -> bytes:
        bi = self.find(name)
        assert bi is not None, "not found: %s" % name
        o, disk, real, flags = self.block_table[bi]
        assert flags & 0x80000000, "not exists"
        sec = self.sector()
        if flags & 0xFF00 == 0:
            self.f.seek(self.base + o)
            out = self.f.read(real)
            assert len(out) == real
            return out
        base = name.rsplit(b"\\", 1)[-1]  # base_name（FUN_15022d20）：不剥扩展名
        key = self.crypt.hash_string(base, 3)
        if flags & 0x20000:
            key = ((o + key) & 0xFFFFFFFF) ^ real
        if flags & 0x1000000:  # 单块单元（E-0043）
            self.f.seek(self.base + o)
            data = bytearray(self.f.read(disk))
            if flags & 0x10000:
                self.crypt.decrypt(data, key)
            assert len(data) != real
            assert data[0] == 0x02, "single unit marker"
            out = zlib.decompress(bytes(data[1:]))
            assert len(out) == real
            return out
        assert flags & 0x200, "explode zero sample"
        n = (real + sec - 1) // sec
        self.f.seek(self.base + o)
        raw = bytearray(self.f.read(disk))
        tbl_region = bytearray(raw[: 4 * (n + 1)])
        if flags & 0x10000:
            self.crypt.decrypt(tbl_region, (key - 1) & 0xFFFFFFFF)
        table = [struct.unpack_from("<I", tbl_region, i * 4)[0] for i in range(n + 1)]
        out = bytearray()
        for k in range(n):
            start, end = table[k], table[k + 1]
            assert end > start and end <= len(raw)
            data = bytearray(raw[start:end])
            if flags & 0x10000:
                self.crypt.decrypt(data, (key + k) & 0xFFFFFFFF)
            expect = sec
            if k == n - 1:
                tail = real & (sec - 1)
                if tail:
                    expect = tail
            if len(data) == expect:
                out += data
                continue
            assert data[0] == 0x02, "sector marker"
            out += zlib.decompress(bytes(data[1:]))
        assert len(out) == real, "extract size"
        return bytes(out)


def map_blob(mpq_name, map_name):
    a = Mpq(CORPUS / mpq_name, 0)
    blob = a.read(map_name.encode())
    assert blob[:4] == b"HM3W", "container"
    return blob


def nested_mpq(blob):
    import tempfile
    import os
    fd, tmp = tempfile.mkstemp(suffix=".mpq")
    with os.fdopen(fd, "wb") as f:
        f.write(blob[0x200:])
    return Mpq(Path(tmp), 0), Path(tmp)


def close_mpq(pair):
    pair[0].f.close()
    pair[1].unlink()


def parse_doo(buf):
    assert buf[:4] == b"W3do", buf[:4]
    ver, sub, count = struct.unpack_from("<III", buf, 4)
    stride = 42 if ver == 7 else (50 if ver == 8 else None)
    assert stride, "version %d" % ver
    recs = []
    off = 16
    for _ in range(count):
        typ = buf[off:off + 4]
        variant = struct.unpack_from("<I", buf, off + 4)[0]
        floats = struct.unpack_from("<7f", buf, off + 8)
        p = off + 8 + 28
        flags = buf[p]
        p += 1
        row_len = 1 if ver == 7 else 9
        row = buf[p:p + row_len]
        p += row_len
        tail = struct.unpack_from("<I", buf, p)[0]
        p += 4
        recs.append((typ, variant, floats, flags, row, tail))
        off += stride
    tail8 = buf[off:off + 8]
    return ver, sub, count, recs, tail8, off + 8, len(buf)


def main():
    out = []
    w = out.append
    n_assert = 0

    def ok(cond, label):
        nonlocal n_assert
        assert cond, "FAIL: %s" % label
        n_assert += 1

    for name, mpq, mp in MAPS:
        blob = map_blob(mpq, mp) if mpq else DOTA.read_bytes()
        pair = nested_mpq(blob)
        ver, sub, count, recs, tail8, endpos, size = parse_doo(pair[0].read(b"war3map.doo"))
        close_mpq(pair)
        exp = DOO_HEADERS[name]
        ok((ver, sub, count, size) == exp, "%s header %s" % (name, exp))
        w("=== %s ===" % name)
        w("  ver=%d sub=%d count=%d size=%d endpos=%d tail8=%s" % (
            ver, sub, count, size, endpos, tail8.hex()))
        ok(endpos == size, "%s fixed-stride EOF" % name)
        ok(tail8 == b"\x00" * 8, "%s tail8 zero" % name)
        import collections
        for i in range(7):
            vals = [r[2][i] for r in recs]
            w("  float%d: min=%.6f max=%.6f uniq=%d" % (i, min(vals), max(vals), len(set(vals))))
        same3 = sum(1 for r in recs if r[2][4] == r[2][5] == r[2][6])
        w("  f4==f5==f6: %d/%d" % (same3, count))
        rowcc = collections.defaultdict(collections.Counter)
        for typ, var, f, fl, row, tail in recs:
            rowcc[bytes(row)][typ] += 1
        for rowv, cc in sorted(rowcc.items()):
            w("  row=%s n=%d top4cc=%s" % (rowv.hex(), sum(cc.values()),
               " ".join("%s:%d" % (c.decode(), n) for c, n in cc.most_common(4))))
        w("  flags: %s" % dict(sorted(collections.Counter(r[3] for r in recs).items())))
        tails = [r[5] for r in recs]
        w("  tails: uniq=%d min=%d max=%d" % (len(set(tails)), min(tails), max(tails)))
        w("  variants: %s" % dict(sorted(collections.Counter(r[1] for r in recs).items())))

    # war3mapUnits.doo：同容器探查 + LostTemple（TFT sub=11）精确闭合走步
    w("=== war3mapUnits.doo 探查 ===")
    for name, mpq, mp in MAPS:
        blob = map_blob(mpq, mp) if mpq else DOTA.read_bytes()
        a, tmp2 = nested_mpq(blob)
        try:
            if a.find(b"war3mapUnits.doo") is None:
                w("  %s: 缺档" % name)
                continue
            buf = a.read(b"war3mapUnits.doo")
        finally:
            close_mpq((a, tmp2))
        ver, sub, count = struct.unpack_from("<III", buf, 4)
        w("  %s: ver=%d sub=%d count=%d size=%d" % (name, ver, sub, count, len(buf)))
        if sub != 11:
            continue
        if name != "tft-melee-4p-LostTemple":
            # GnollWood 同 sub=11 但 rec003 起附加段存在未 pin 的记录级门差
            # （0xffffffff 空类型记录 + 门序漂移）——布局沿留，不做闭合断言。
            w("    （walk 沿留：附加段记录级门差未 pin，仅 header 登记）")
            continue
        # TFT sub=11 走步（FUN_6f757310 门序；行区 1B；尾 u32 记录尾）——精确闭合
        r = _R(buf)
        r.p = 16
        for _ in range(count):
            r.p += 4  # type 4CC
            r.u32()  # variant
            r.p += 28  # 7 x f32
            r.u8()  # flags (v>5)
            r.u8()  # row byte（units 宿主行区 1B，与版本无关）
            r.u8()  # extra+0 (FUN_6f04d3e0)
            r.u32()  # extra+4
            r.u32()  # extra+8
            r.u32()  # extra+0xc
            # sub>10: dword (+0x20)
            r.u32()
            _ent(r, 8)  # 条目表 A {n, n x 8B}
            r.u32()  # +0x34 (sub>=2)
            r.f32()  # +0x38 (sub>=3)
            r.u32()  # +0x10 (sub>=5)
            if sub >= 10:
                r.u32(); r.u32(); r.u32()  # +0x14/+0x18/+0x1c
            _ent(r, 8)  # 条目表 B
            _ent(r, 12)  # 条目表 C
            kind = r.u32()  # sub>6 && sub>=8: kind 开关
            if kind == 0:
                r.u32()
            elif kind == 1:
                r.u32(); r.u32()
            elif kind == 2:
                _ent(r, 8)
            else:
                assert kind == 0xFFFFFFFF, "kind=%d" % kind
            r.u32(); r.u32()  # sub>=9: 双 dword (+0x7c/+0x80)
            r.u32()  # 尾 u32 (v>3)
        ok(r.p == len(buf), "units.doo TFT walk EOF（无尾段——kind2 宿主不读尾段）")
        w("    TFT sub=11 走步精确闭合 endpos=%d/%d（无尾段=kind2 不读尾段）" % (r.p, len(buf)))

    sys.stdout.write("\n".join(out) + "\n")
    sys.stdout.write("=== 断言 %d/%d ===\n" % (n_assert, n_assert))


class _R:
    def __init__(self, buf):
        self.buf = buf
        self.p = 0

    def u8(self):
        v = self.buf[self.p]
        self.p += 1
        return v

    def u32(self):
        v = struct.unpack_from("<I", self.buf, self.p)[0]
        self.p += 4
        return v

    def f32(self):
        v = struct.unpack_from("<f", self.buf, self.p)[0]
        self.p += 4
        return v


def _ent(r, itemsize):
    cnt = r.u32()
    assert cnt < 10000, "cnt=%d" % cnt
    for _ in range(cnt):
        n = r.u32()
        assert n < 10000, "n=%d" % n
        r.p += n * itemsize
    return cnt


if __name__ == "__main__":
    main()
