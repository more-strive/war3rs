# probe v1  2026-11-10  E-0019 realms.ini / bnserver-WAR3.ini 抽取与键名交叉验证
# 前置：E-0006 双表解密 + E-0007 文件密钥/扇区加密链（复用 probe_e0006_decrypt.Crypt
#       与 probe_e0007_fdf.py 的 find/read_file 算法，节选内联）。
# 交叉锚（E-0019 REA 定案）：VER/ZONE/ENU 键、"%d" 数字节名、AUGATEWAY 结构。
# 用法: python -I probe_e19c_realms.py <war3.mpq> <输出摘要.txt>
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
            return None, "MISSING", None
        off, d4, d8, fl = struct.unpack_from("<4I", bb, bi * 16)
        if fl & 0xFF00 == 0:
            f.seek(off)
            return f.read(d8), fl, bi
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
            if table[k + 1] <= table[k]:
                return None, "EMPTY_SECTOR%d" % k, bi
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
                return None, "MARKER_%#x" % m, bi
        return bytes(out), fl, bi

    out = ["E-0019 realms/bnserver 抽取（probe_e19c_realms.py v1）",
           "war3.mpq sha256: %s" % h, ""]
    for name in ["BattleNet\\bnserver-WAR3.ini", "realms.ini",
                 "BNServer\\BNServer.ini"]:
        data, fl, bi = read_file(name)
        out.append("== %r -> %s" % (name, "MISSING" if data is None else "%dB flags=%#x block=%d" % (len(data), fl, bi)))
        if data is None:
            out.append("   err: %s" % fl)
            continue
        sha = hashlib.sha256(data).hexdigest()
        out.append("   sha256 %s" % sha)
        text = data.decode("utf-8", "replace")
        lines = text.splitlines()
        out.append("   行数 %d；前 25 行：" % len(lines))
        for ln in lines[:25]:
            out.append("   | %s" % ln)
        # 键名交叉：VER/ZONE/ENU 与数字节名
        keys = set()
        sects = []
        for ln in lines:
            ln = ln.strip()
            if ln.startswith("[") and ln.endswith("]"):
                sects.append(ln[1:-1])
            elif "=" in ln:
                keys.add(ln.split("=", 1)[0].strip().upper())
        out.append("   节名样本: %s" % sects[:12])
        out.append("   键名集: %s" % sorted(keys))
        out.append("   交叉: VER in 键=%s ZONE in 键=%s ENU in 键=%s 数字节名存在=%s" % (
            "VER" in keys, "ZONE" in keys, "ENU" in keys,
            any(s.isdigit() for s in sects)))
        out.append("")
        # 不落盘整文件：realms/bnserver 属原版资产，仅摘要保留分析性摘录与哈希
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    print("written %s" % dst)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
