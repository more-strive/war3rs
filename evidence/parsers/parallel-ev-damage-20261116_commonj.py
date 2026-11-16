# -*- coding: utf-8 -*-
# parallel-ev-damage-20261116_commonj.py — E-0240 语料探针（零桥，纯原版文件读）
# 目的：从 testdata MPQ 覆盖序抽 scripts\common.j，钉 UnitDamagePoint/UnitDamageTarget/
#       SetUnitState/GetUnitState/KillUnit 的 native 声明原文（参数名=原版文件证据，
#       补全 REA 体级只给参数位号的缺口）。
# 复用：probe_e0006_decrypt.Crypt + probe_e0130 的 Arch 开档/双表解密语义（E-0093 镜像）。
# 用法: python -I parallel-ev-damage-20261116_commonj.py <安装目录> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, os, struct, sys, zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0006_decrypt import Crypt

FREE = 0xFFFFFFFF
DELETED = 0xFFFFFFFE
FLAG_IMPLODE = 0x100
FLAG_COMPRESS = 0x200
FLAG_ENCRYPTED = 0x10000
FLAG_FIX_KEY = 0x20000
FLAG_SINGLE_UNIT = 0x1000000
FLAG_EXISTS = 0x80000000

CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]


def find(arch, name):
    c = arch["crypt"]
    n1 = c.hash_string(name, 1)
    n2 = c.hash_string(name, 2)
    mask = arch["hash_size"] - 1
    idx = c.hash_string(name, 0) & mask
    start = idx
    while True:
        e1, e2, lp, bi = arch["hash"][idx]
        if bi == FREE:
            return None
        if bi != DELETED and e1 == n1 and e2 == n2:
            return bi
        idx = (idx + 1) & mask
        if idx == start:
            return None


def read_file(arch, bi, name):
    pos, csize, fsize, flags = arch["blocks"][bi]
    if not (flags & FLAG_EXISTS):
        return None
    f = arch["f"]
    f.seek(pos)
    raw = f.read(csize)
    # 文件密钥=基名（e0130:164 先例；全路径密钥是初版错误）
    base = name[name.rfind(b"\\") + 1:] if b"\\" in name else name
    key = arch["crypt"].hash_string(base, 3)
    if flags & (FLAG_IMPLODE | FLAG_COMPRESS) == 0 and not (flags & FLAG_ENCRYPTED):
        return raw[:fsize]
    if flags & FLAG_SINGLE_UNIT:
        data = bytearray(raw)
        if flags & FLAG_ENCRYPTED:
            arch["crypt"].decrypt(data, key)
        data = bytes(data)
    else:
        sector = arch["sector"]
        n = (fsize + sector - 1) // sector
        tbl = 4 * (n + 1)
        # 偏移表双形态自适应：明文（首项==表长）或 (key-1) 加密（e0130:184 形态）
        hdr_plain = struct.unpack_from("<%dI" % (n + 1), raw[:tbl])
        hdr = None
        if hdr_plain[0] == tbl and hdr_plain[n] == csize:
            hdr = hdr_plain  # 明文表
        else:
            hdrb = bytearray(raw[:tbl])
            arch["crypt"].decrypt(hdrb, (key - 1) & 0xFFFFFFFF)
            cand = struct.unpack_from("<%dI" % (n + 1), bytes(hdrb))
            if cand[0] == tbl and cand[n] == csize:
                hdr = cand
        if hdr is None:
            return None
        data = b""
        # 扇区偏移=块数据区起点（含表自身）的绝对偏移，非剥表相对体
        for i in range(n):
            sc = hdr[i]
            ec = hdr[i + 1] - sc
            chunk = raw[sc:sc + ec]
            if len(chunk) != sector and (fsize - len(data)) > len(chunk):
                if chunk[:1] == b"\x00":  # explode 槽——本探针不展开（common.j 预期 zlib/明文）
                    return None
                if chunk[:1] == b"\x02":  # zlib 标记字节（WC3 压缩扇区惯例）
                    chunk = chunk[1:]
                chunk = zlib.decompress(chunk)
            data += chunk
    return data[:fsize]


def main():
    inst, out = sys.argv[1], sys.argv[2]
    lines = []
    target = b"scripts\\common.j"
    hit = None
    for mpq in CHAIN:
        p = os.path.join(inst, mpq)
        if not os.path.isfile(p):
            continue
        f = open(p, "rb")
        head = f.read(0x20)
        magic, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", head)
        assert magic == b"MPQ\x1a", p
        c = Crypt()
        f.seek(hpos)
        hb = bytearray(f.read(hs * 16))
        c.decrypt(hb, c.hash_string(b"(hash table)", 3))
        hh = [struct.unpack_from("<4I", hb, i * 16) for i in range(hs)]
        f.seek(bpos)
        bb = bytearray(f.read(bc * 16))
        c.decrypt(bb, c.hash_string(b"(block table)", 3))
        bl = [struct.unpack_from("<4I", bb, i * 16) for i in range(bc)]
        arch = {"f": f, "crypt": c, "hash": hh, "blocks": bl, "hash_size": hs,
                "sector": 0x200 << (shift & 0x1F)}
        bi = find(arch, target)
        lines.append("%s: %s" % (mpq, "HIT block=%d" % bi if bi is not None else "miss"))
        if bi is not None and hit is None:
            data = read_file(arch, bi, target)
            if data is not None:
                hit = (mpq, data)
            else:
                lines[-1] += " (读取失败：非 zlib/明文槽)"
    if hit is None:
        lines.append("RESULT: no-extractable-hit")
        open(out, "w", encoding="utf-8").write("\n".join(lines))
        print("\n".join(lines))
        return
    mpq, data = hit
    sha = hashlib.sha256(data).hexdigest()
    lines.append("source=%s path=scripts\\common.j size=%d sha256=%s" % (mpq, len(data), sha))
    text = data.decode("utf-8", errors="replace")
    keys = ["UnitDamagePoint", "UnitDamageTarget", "SetUnitState", "GetUnitState",
            "GetWidgetLife", "SetWidgetLife", "KillUnit", "UnitApplyTimedLife"]
    for ln in text.splitlines():
        s = ln.strip()
        if any(("native " in s or "constant native" in s) and k in s for k in keys):
            lines.append("DECL: " + s)
    open(out, "w", encoding="utf-8").write("\n".join(lines))
    print("\n".join(lines))


if __name__ == "__main__":
    main()
