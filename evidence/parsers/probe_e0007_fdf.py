# probe_e0007_fdf.py v1 — E-0007 FrameDef FDF 语料面全量抽取探针
# 前置：E-0006 双表解密（probe_e0006_decrypt.Crypt 复用）。
# 新增证据（Storm.dll f8f519cf…，raw out-…e7-filekey{,2,3}-*.json）：
#   文件密钥 FUN_15022d20（序号 268）：
#     base = 名中最后一个 ':' 之后、再最后一个 '\' 之后（FUN_1503a610=strrchr 语义，
#             汇编 CMOVZ 保留最后命中实证）
#     key  = HashString(base, 3)
#     若 block.flags & 0x20000：key = ((block.offset - archive_pos) + key) ^ real_size
#     （archive_pos = 归档记录+0x130 = "MPQ\x1a" 所在档内偏移；war3.mpq=0）
#   扇区表（flags&0x10000）：n*4+4 字节整表解密，键 = file_key - 1（FUN_1501fbe0）
#   扇区数据（flags&0x10000）：每扇区解密，键 = file_key + 扇区号，长度 = 盘上长 & ~3
#   解密先于标记分发；标记 0x02 = zlib 1.1.3
#   扇区数 n = ceil(real/sector)（FUN_15022d20 SFile.cpp:0x122e 同式）
# 用法: python -X utf8 probe_e0007_fdf.py <war3.mpq> <输出摘要.txt>
import hashlib
import struct
import sys
import zlib

sys.path.insert(0, __file__.rsplit("\\", 1)[0])
from probe_e0006_decrypt import Crypt

ARCHIVE_POS = 0  # war3.mpq magic 在档首（E-0006 §四）


def base_name(name: str) -> str:
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1 :]
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1 :]
    return p


def main(mpq_path, out_txt):
    f = open(mpq_path, "rb")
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
        tbl_region = raw[: 4 * (n + 1)]
        if fl & 0x10000:
            c.decrypt(tbl_region, (key - 1) & 0xFFFFFFFF)  # 表区副本解密（n*4+4 已 4 对齐）
        table = struct.unpack("<%dI" % (n + 1), tbl_region)
        out = bytearray()
        markers = set()
        for k in range(n):
            if table[k + 1] <= table[k]:
                return None, "EMPTY_SECTOR%d table0=%#x" % (k, table[0]), bi
            data = bytes(raw[table[k] : table[k + 1]])
            if fl & 0x10000:
                data = bytearray(data)
                c.decrypt(data, (key + k) & 0xFFFFFFFF)  # 长度 & ~3 由 chunks_exact 天然满足
            real = sector
            if k == n - 1:
                tail = d8 & (sector - 1)
                if tail:
                    real = tail
            if len(data) == real:
                out += data
                markers.add(0)
                continue
            marker = data[0]
            markers.add(marker)
            if marker == 0x02:
                out += zlib.decompress(bytes(data[1:]))
            else:
                return None, "MARKER_%#x" % marker, bi
        if len(out) != d8:
            return None, "LEN %d!=%d" % (len(out), d8), bi
        return bytes(out), fl, bi

    # .toc 名单（E-0006 §五）
    f.seek(0x1209EA4C)
    t0, t1 = struct.unpack("<II", f.read(8))
    f.seek(0x1209EA4C + t0)
    sec = f.read(t1 - t0)
    names = zlib.decompress(sec[1:]).decode("ascii").splitlines()

    rows = []
    ok = fail = 0
    total = 0
    flagset = {}
    for name in names:
        try:
            data, fl, bi = read_file(name)
        except Exception as e:  # 逐文件失败记录，不中断语料面
            fail += 1
            rows.append((name, -1, "FAIL:EXC " + repr(e), "", "", ""))
            continue
        if data is None:
            fail += 1
            rows.append((name, bi if bi is not None else -1, "FAIL:" + str(fl), "", "", ""))
            continue
        ok += 1
        total += len(data)
        flagset[fl] = flagset.get(fl, 0) + 1
        head = data[:40].split(b"\r")[0].split(b"\n")[0].decode("ascii", "replace")
        rows.append(
            (
                name,
                bi,
                "%#010x" % fl,
                str(len(data)),
                hashlib.sha256(data).hexdigest()[:12],
                head,
            )
        )
    lines = [
        "# E-0007 FrameDef FDF 语料面（war3.mpq 0516a94a…，63 名单全量抽取）",
        "# 生成: evidence/parsers/probe_e0007_fdf.py v1；规则证据 E-0006+E-0007（文件密钥/扇区加密）",
        "# 抽取成功 %d/%d；flags 分布 %s；总实长 %d B" % (ok, ok + fail, {hex(k): v for k, v in flagset.items()}, total),
        "# name\\tblock\\tflags\\treal\\tsha256(前12)\\t首行",
    ]
    for r in rows:
        lines.append("\t".join(str(x) for x in r))
    open(out_txt, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print(lines[2])
    for r in rows[:6]:
        print(r)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
