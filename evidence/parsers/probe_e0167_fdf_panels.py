# probe_e0167_fdf_panels.py v1 — E-0167 FDF 面板树抽取（A1 OptionsMenu.fdf + A2 EscMenu*.fdf）
# 从 War3Patch.mpq（E-0130 定案的四个档有效源）抽取四 FDF，sha256 对 E-0130 锚核验后
# 解析帧树：顶层 Frame 语句 + 逐深度子帧名/型/序（定义序=FUN_6f09ef40 创建序，E-0070 装配族）。
# 纯读、确定性输出；python -I 双跑同哈希。
# 用法: python -I probe_e0167_fdf_panels.py <War3Patch.mpq> <out.txt>
import hashlib
import re
import struct
import sys
import zlib

sys.path.insert(0, __file__.rsplit("\\", 1)[0])
from probe_e0006_decrypt import Crypt

ARCHIVE_POS = 0

E0130_ANCHORS = {  # E-0130 有效源档 sha256（size|sha256）
    "UI\\FrameDef\\Glue\\OptionsMenu.fdf": (27371, "9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85"),
    "UI\\FrameDef\\UI\\EscMenuMainPanel.fdf": (12135, "867070f699d3612e14d60b8dcfafccf3fdc9811b07f60e4223e96f27d44f6754"),
    "UI\\FrameDef\\UI\\EscMenuOptionsPanel.fdf": (28826, "50800656634111843bf0d1aa4c59c7f296914c8279a592ff8367b6a9b0812659"),
    "UI\\FrameDef\\UI\\EscMenuSaveGamePanel.fdf": (8028, "17f03b83046add9e8f6958c001a918250b99795a2a6debcf923506269d823b46"),
}


def base_name(name):
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1:]
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1:]
    return p


class Archive:
    """与 probe_e0007_fdf.py v1 抽取核心等价（E-0006/7 规则）。"""

    def __init__(self, path):
        self.f = open(path, "rb")
        self.f.seek(0)
        hdr = self.f.read(0x20)
        _, _, _, _, self.shift, hpos, bpos, self.hs, self.bc = struct.unpack(
            "<4sIIHHIIII", hdr)
        self.sector = 0x200 << self.shift
        self.c = Crypt()
        self.f.seek(hpos)
        self.hb = bytearray(self.f.read(self.hs * 16))
        self.c.decrypt(self.hb, self.c.hash_string(b"(hash table)", 3))
        self.f.seek(bpos)
        self.bb = bytearray(self.f.read(self.bc * 16))
        self.c.decrypt(self.bb, self.c.hash_string(b"(block table)", 3))

    def find(self, name_b):
        c = self.c
        n0, n1, n2 = (c.hash_string(name_b, t) for t in (0, 1, 2))
        idx = n0 & (self.hs - 1)
        start = idx
        while True:
            e1, e2, lp, bi = struct.unpack_from("<4I", self.hb, idx * 16)
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                return bi
            idx = (idx + 1) & (self.hs - 1)
            if idx == start:
                return None

    def read_file(self, name):
        c = self.c
        bi = self.find(name.encode("ascii"))
        if bi is None:
            return None
        off, d4, d8, fl = struct.unpack_from("<4I", self.bb, bi * 16)
        if fl & 0xFF00 == 0:
            self.f.seek(off)
            return bytes(self.f.read(d8))
        sector = self.sector
        n = (d8 + sector - 1) // sector
        key = c.hash_string(base_name(name).encode("ascii"), 3)
        if fl & 0x20000:
            key = (((off - ARCHIVE_POS) + key) ^ d8) & 0xFFFFFFFF
        self.f.seek(off)
        raw = bytearray(self.f.read(d4))
        tr = raw[: 4 * (n + 1)]
        if fl & 0x10000:
            c.decrypt(tr, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), tr)
        out = bytearray()
        for k in range(n):
            data = bytearray(raw[table[k]: table[k + 1]])
            if fl & 0x10000:
                c.decrypt(data, (key + k) & 0xFFFFFFFF)
            real = sector
            if k == n - 1:
                tail = d8 & (sector - 1)
                if tail:
                    real = tail
            if len(data) == real:
                out += data
            else:
                out += zlib.decompress(bytes(data[1:]))
        return bytes(out)


def strip_comments(text):
    out = []
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if ch == '"':
            out.append(ch)
            i += 1
            while i < n:
                out.append(text[i])
                if text[i] == "\\" and i + 1 < n:
                    out.append(text[i + 1])
                    i += 2
                    continue
                if text[i] == '"':
                    i += 1
                    break
                i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] != "\n":
                i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "*":
            i += 2
            while i + 1 < n and not (text[i] == "*" and text[i + 1] == "/"):
                i += 1
            i += 2
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def tokenize(text):
    # 引号感知切词（E-0009 同法）
    toks = []
    i = 0
    n = len(text)
    cur = []
    while i < n:
        ch = text[i]
        if ch == '"':
            j = i + 1
            buf = ['"']
            while j < n:
                buf.append(text[j])
                if text[j] == "\\" and j + 1 < n:
                    buf.append(text[j + 1])
                    j += 2
                    continue
                if text[j] == '"':
                    j += 1
                    break
                j += 1
            toks.append("".join(buf))
            i = j
            continue
        if ch in "{}(),":
            if cur:
                toks.append("".join(cur))
                cur = []
            toks.append(ch)
            i += 1
            continue
        if ch.isspace():
            if cur:
                toks.append("".join(cur))
                cur = []
            i += 1
            continue
        cur.append(ch)
        i += 1
    if cur:
        toks.append("".join(cur))
    return toks


def parse_frames(toks):
    """返回帧树节点列表：(depth, ftype, name, parent_path, seq)；只走 Frame 语句（含 INHERITS）。
    Frame 型帧文法：Frame <TYPE> <name> [INHERITS ...] { ... }（E-0009 顶层/嵌套两形）。"""
    frames = []
    i = 0
    n = len(toks)
    depth = 0
    stack = []  # (name, seq_at_level)
    seq = 0
    while i < n:
        t = toks[i]
        if t == "Frame" and i + 2 < n:
            ftype = toks[i + 1].strip('"')
            name = toks[i + 2].strip('"')
            parent = stack[-1] if stack else None
            frames.append((len(stack), ftype, name, parent, seq))
            seq += 1
            # 前进到语句块 '{' 或末尾
            j = i + 3
            while j < n and toks[j] not in ("{",):
                j += 1
            # 若该 Frame 语句无块（罕见），继续
            i = j
            continue
        if t == "{":
            stack.append(frames[-1][2] if frames else "?")
            i += 1
            continue
        if t == "}":
            if stack:
                stack.pop()
            i += 1
            continue
        i += 1
    return frames


def main(mpq, out):
    ar = Archive(mpq)
    lines = []
    lines.append("E-0167 FDF 面板树（源=War3Patch.mpq，E-0130 有效源；sha256 逐档对锚核验）")
    ok_all = True
    for path, (size, sha) in E0130_ANCHORS.items():
        data = ar.read_file(path)
        if data is None:
            lines.append("== %s : MPQ 未命中!!" % path)
            ok_all = False
            continue
        got = hashlib.sha256(data).hexdigest()
        ok = (len(data) == size and got == sha)
        ok_all = ok_all and ok
        lines.append("== %s (%dB sha256 %s) 锚核验=%s" % (path, len(data), got, "过" if ok else "不过!!"))
        text = strip_comments(data.decode("latin-1"))
        toks = tokenize(text)
        frames = parse_frames(toks)
        for depth, ftype, name, parent, seq in frames:
            lines.append("  seq%-3d depth%d %-14s %-40s parent=%s" % (seq, depth, ftype, name, parent))
    lines.append("锚核验总判=%s" % ("全过" if ok_all else "有不过——证据不成立"))
    open(out, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
