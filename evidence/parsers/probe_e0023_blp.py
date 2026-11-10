# probe v1  2026-11-10  E-0023 BLP 头部真档抽样（G3 前置）
# 前置：E-0006 双表解密 + E-0007 文件密钥/扇区加密链；read_file 骨架逐行复用
#       probe_e19c_realms.py（同 Crypt/哈希/扇区表/标记分发路径，已真档验证）。
# 交叉锚（E-0023 REA 定案）：this+0xc=格式类型（1=palette/DXT、2=JPEG 分支）、
#   this+0x14=宽、this+0x18=高、mip 偏移/长度表 @ 对象 +0x24/+0x64。
# 本探针在文件侧抽样 BLP 头：magic/type/flags/w/h/picType/subType/mips/
#   mipOffset[16]/mipLength[16]/paletteLen，与 REA 对象布局对照。
# 用法: python -I probe_e0023_blp.py <MPQ> <输出摘要.txt> [listfile]（第四参=listfile 时按档内清单抽样）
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


SAMPLES = [
    "UI\\Widgets\\Glues\\GlueScreen-Checkbox-Checked.blp",
    "UI\\Widgets\\Glues\\GlueScreen-Checkbox-Unchecked.blp",
    "war3mapPreview.blp",
    "ReplaceableTextures\\TeamColor\\Team00\\Team00-based.blp",
    "ReplaceableTextures\\Cliff\\Cliff0.blp",
    "war3Import\\placeholder.blp",
    "Textures\\DemonHunter.blp",
    "UI\\Glues\\ScoreScreen\\scorescreen-bracket-01.blp",
]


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

    out = ["E-0023 BLP 头部抽样（probe_e0023_blp.py v1）",
           "war3.mpq sha256: %s" % h, "sector=0x%x hash=%d block=%d" % (sector, hs, bc), ""]
    type_hist = {}

    # listfile 模式：抽档内 (listfile) 全量 .blp 清单，按清单抽样
    names = SAMPLES
    if len(sys.argv) > 3 and sys.argv[3] == "listfile":
        lf, _, _ = read_file("(listfile)")
        if lf is None:
            out.append("(listfile) 不可读")
            open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
            print("\n".join(out))
            return
        entries = [x.decode("ascii", "ignore") for x in lf.split(b"\r\n") if x.lower().endswith(b".blp")]
        out.append("(listfile) .blp 总数: %d" % len(entries))
        picks = []
        seen_prefix = set()
        for e in entries:  # 按目录前缀多样性取前 16 个
            pfx = "\\".join(e.split("\\")[:-1])
            if pfx not in seen_prefix:
                seen_prefix.add(pfx)
                picks.append(e)
            if len(picks) >= 16:
                break
        names = picks
    for name in names:
        data, fl, bi = read_file(name)
        if data is None or len(data) < 0x100:
            out.append("== %s -> %s" % (name, fl))
            out.append("")
            continue
        magic, typ, flags, w, hgt, pic, sub, mips = struct.unpack_from("<4s7I", data, 0)
        offs = struct.unpack_from("<16I", data, 0x20)
        lens = struct.unpack_from("<16I", data, 0x60)
        pal = struct.unpack_from("<I", data, 0xA0)[0]
        type_hist[typ] = type_hist.get(typ, 0) + 1
        out.append("== %s (%d B flags=%#x block=%d sha256=%s)" % (
            name, len(data), fl, bi, hashlib.sha256(data).hexdigest()[:16]))
        out.append("   magic=%r type=%d flags=0x%x w=%d h=%d picType=%d subType=%d mips=%d palLen=0x%x"
                   % (magic, typ, flags, w, hgt, pic, sub, mips, pal))
        out.append("   mip0 off=0x%x len=0x%x | mip1 off=0x%x len=0x%x | mip15 off=0x%x len=0x%x"
                   % (offs[0], lens[0], offs[1], lens[1], offs[15], lens[15]))
        out.append("   mip0 首字节: %s" % data[offs[0]:offs[0] + 12].hex())
        out.append("   头 64B: %s" % data[:64].hex())
        out.append("")
    out.append("类型分布: %s" % type_hist)
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
