# probe_e0006_decrypt.py v2 — E-0006 双表解密本地验证探针
# 算法转录自 Storm.dll f8f519cf… REA 反汇编证据：
#   crypt 表初始化 FUN_1501fae0(0x100001)：0x500 个 u32，5 行×256，
#     v=(v*125+3)%0x2aaaab 两步合并 (hi<<16)|lo
#   HashString FUN_1501fa60：seed1=0x7fed7fed seed2=0xeeeeeeee
#     seed1=(seed1+seed2)^table[type*256+toupper(c)]; seed2=c+seed1+seed2*33+3
#   Decrypt FUN_1501f500（汇编钉死）：ch=0xeeeeeeee 起
#     ch+=table[0x400+(key&0xff)]; d^=ch+key; ch=ch*33+3+d;
#     key=(key>>11)|((~key<<21)+0x11111111)   ← NOT 在 SHL 前
#   装载 FUN_15020af0：hash 表 hash_size<<4 字节键 "(hash table)"(type 3)；
#     block 表 block_count<<4 字节键 "(block table)"(type 3)
#   查找 FUN_15020940：name1/2=HashString(name,1/2) idx=HashString(name,0)&(hash_size-1) 线性探测
# 用法: python -X utf8 probe_e0006_decrypt.py <war3.mpq> <查询名>...
import struct
import sys

MASK = 0xFFFFFFFF


class Crypt:
    def __init__(self):
        self.table = [0] * 0x500
        v = 0x100001
        for i in range(0x100):
            v = (v * 125 + 3) % 0x2AAAAB
            v2 = (v * 125 + 3) % 0x2AAAAB
            self.table[i + 0x000] = ((v << 16) | (v2 & 0xFFFF)) & MASK
            v3 = (v2 * 125 + 3) % 0x2AAAAB
            v4 = (v3 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x100] = ((v3 << 16) | (v4 & 0xFFFF)) & MASK
            v5 = (v4 * 125 + 3) % 0x2AAAAB
            v6 = (v5 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x200] = ((v5 << 16) | (v6 & 0xFFFF)) & MASK
            v7 = (v6 * 125 + 3) % 0x2AAAAB
            v8 = (v7 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x300] = ((v7 << 16) | (v8 & 0xFFFF)) & MASK
            v9 = (v8 * 125 + 3) % 0x2AAAAB
            v10 = (v9 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x400] = ((v9 << 16) | (v10 & 0xFFFF)) & MASK
            v = v10

    def hash_string(self, s: bytes, typ: int) -> int:
        s1, s2 = 0x7FED7FED, 0xEEEEEEEE
        for ch in s:
            if ch == 0:
                break
            c = ch
            if ord("a") <= c <= ord("z"):  # toupper：CRT toupper，ASCII 域
                c -= 0x20
            s1 = ((s1 + s2) ^ self.table[typ * 0x100 + c]) & MASK
            s2 = (c + s1 + s2 * 33 + 3) & MASK
        return s1

    def decrypt(self, data: bytearray, key: int) -> bytearray:
        ch = 0xEEEEEEEE
        n = len(data) >> 2
        for i in range(n):
            ch = (ch + self.table[0x400 + (key & 0xFF)]) & MASK
            d = struct.unpack_from("<I", data, i * 4)[0]
            d = (d ^ ((ch + key) & MASK)) & MASK
            struct.pack_into("<I", data, i * 4, d)
            ch = (ch * 33 + 3 + d) & MASK
            key = ((key >> 11) | (((~key & MASK) << 21) + 0x11111111) & MASK) & MASK
        return data


def main(mpq_path, queries):
    f = open(mpq_path, "rb")
    hdr = f.read(0x20)
    magic, hsize, asize, ver, shift, hpos, bpos, hsize_n, bcount = struct.unpack(
        "<4sIIHHIIII", hdr
    )
    print(
        f"magic={magic} header_size={hsize} archive_size={asize} ver={ver} shift={shift}"
    )
    print(
        f"hash_table_pos={hpos:#x} block_table_pos={bpos:#x} hash_size={hsize_n} block_count={bcount}"
    )
    assert magic == b"MPQ\x1a"
    c = Crypt()

    f.seek(hpos)
    hbuf = bytearray(f.read(hsize_n * 16))
    hkey = c.hash_string(b"(hash table)", 3)
    c.decrypt(hbuf, hkey)
    print(f"hash key={hkey:#x} first dwords: {[hex(x) for x in struct.unpack_from('<4I', hbuf, 0)]}")

    f.seek(bpos)
    bbuf = bytearray(f.read(bcount * 16))
    bkey = c.hash_string(b"(block table)", 3)
    c.decrypt(bbuf, bkey)
    print(f"block key={bkey:#x} first dwords: {[hex(x) for x in struct.unpack_from('<4I', bbuf, 0)]}")

    # 双表自洽性
    used = sum(
        1
        for i in range(hsize_n)
        if struct.unpack_from("<I", hbuf, i * 16 + 12)[0] != 0xFFFFFFFF
    )
    print(f"hash 非空槽位: {used}/{hsize_n}")
    flags_hist = {}
    bad_off = 0
    for i in range(bcount):
        off, sz4, sz8, fl = struct.unpack_from("<4I", bbuf, i * 16)
        flags_hist[fl & 0xFFFF03FF] = flags_hist.get(fl & 0xFFFF03FF, 0) + 1
        if off >= asize:
            bad_off += 1
    print(f"block 偏移越界条目: {bad_off}/{bcount}")
    top = sorted(flags_hist.items(), key=lambda kv: -kv[1])[:8]
    print("flags 分布(高位遮蔽):", [(hex(k), v) for k, v in top])

    # 查询文件
    for name in queries:
        nb = name.encode("ascii")
        n0 = c.hash_string(nb, 0)
        n1 = c.hash_string(nb, 1)
        n2 = c.hash_string(nb, 2)
        idx = n0 & (hsize_n - 1)
        start = idx
        found = None
        while True:
            e1, e2, lp, bi = struct.unpack_from("<4I", hbuf, idx * 16)
            if bi == 0xFFFFFFFF:
                break
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                found = (idx, lp, bi)
                break
            idx = (idx + 1) & (hsize_n - 1)
            if idx == start:
                break
        print(f"\n查询 {name}: hash0={n0:#x} idx0={idx:#x}", end=" ")
        if not found:
            print("=> 未命中")
            continue
        idx, lp, bi = found
        off, sz4, sz8, fl = struct.unpack_from("<4I", bbuf, bi * 16)
        print(f"=> 命中 slot={idx:#x} locale_platform={lp:#x} block#{bi}")
        print(f"   block: offset={off:#x} f4={sz4}({sz4:#x}) f8={sz8}({sz8:#x}) flags={fl:#010x}")
        f.seek(off)
        head = f.read(16)
        print(f"   数据头 16B: {head.hex()}")
        printable = sum(1 for b in head if 32 <= b < 127 or b in (9, 10, 13))
        print(f"   可打印比例: {printable}/16")
        # 单扇区 0x200 路径抽取（E-0006 §三：扇区表 + 标记 0x02=zlib）
        if (fl & 0xFF00) == 0x200 and sz8 <= 0x1000:
            f.seek(off)
            t0, t1 = struct.unpack("<II", f.read(8))
            f.seek(off + t0)
            sec = f.read(t1 - t0)
            print(f"   扇区表 [{t0:#x},{t1:#x}] 标记 {sec[0]:#x} 载荷 {len(sec)-1}B")
            if sec[0] == 0x02:
                import zlib

                out = zlib.decompress(sec[1:])
                import hashlib

                print(f"   zlib 解压: {len(out)}B sha256 {hashlib.sha256(out).hexdigest()}")
                lines = out.decode("ascii").splitlines()
                print(f"   行数 {len(lines)} 首行 {lines[0]!r} 末行 {lines[-1]!r}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
