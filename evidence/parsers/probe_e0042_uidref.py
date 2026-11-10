# probe_e0042_uidref.py v3 — E-0042 UI 资源引用闭包（零桥，本地解析）
# v3 修订：`//` 行注释里出现 `/*` 会误开块注释（见 strip_block_comments 文档）。
# v2 修订：语料含 `/* … */` 块注释（如 BattleNetChatPanel.fdf 内整段被注掉的按钮定义），
#   v1 只跳 `//` 行注释，把块注释内的引用也算进清单（585 → 559）。v2 加**引号感知**的
#   块注释剥离，两侧（本探针行扫描 / Rust AST）一致。该差异由 Rust 侧 AST 抽取先行发现。
# 前置：E-0006 双表解密（复用 probe_e0006_decrypt.Crypt）+ E-0007 文件密钥/扇区加密链；
#       FDF 语料面 E-0007/E-0010（FrameDef.toc 63 名单 + 3 模板档 = 66）。
# 口径（本探针 = 与 Rust 侧 AST 抽取互证的**第二实现**）：
#   * 引用键只取语料实测出现的 13 个：IncludeFile / BackgroundArt / Backdrop{Background,
#     TopFile,BottomFile,LeftFile,RightFile,CornerFile,EdgeFile} / HighlightAlphaFile /
#     File（Texture 模板内的贴图名）/ FrameFont / Font。其余键一概不收。
#   * 取值规则为「行首键 + 其后第一个引号值」——与 FDF 语料的单行属性写法一致；
#     路径类 = 值含反斜杠；名字类 = 值不含反斜杠（**不当路径探档**，E-0042 未决②）。
#   * 在档性按覆盖序 war3.mpq → War3x.mpq → War3xLocal.mpq → War3Patch.mpq 逐档哈希查找
#     （E-0003/E-0006 hash 三型 + 线性探测；MPQ 名字哈希大小写不敏感）。
#   * `.mdl` 缺失时只记「同名 .mdx 在档」这一现象（variant 列），**不据此断言原版做替换**。
# 用法: python -X utf8 probe_e0042_uidref.py <安装根目录> <输出摘要.txt>
import os
import struct
import sys
import zlib

sys.path.insert(0, __file__.rsplit("\\", 1)[0])
from probe_e0006_decrypt import Crypt
from probe_e0007_fdf import base_name

ARCHIVE_POS = 0
ARCHIVES = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
TEMPLATE_DOCS = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
]
TEXTURE_KEYS = [
    "BackdropBackground",
    "BackdropBottomFile",
    "BackdropCornerFile",
    "BackdropEdgeFile",
    "BackdropLeftFile",
    "BackdropRightFile",
    "BackdropTopFile",
    "HighlightAlphaFile",
    "File",
]
ALL_KEYS = ["IncludeFile", "BackgroundArt"] + TEXTURE_KEYS + ["FrameFont", "Font"]


class Mpq:
    def __init__(self, path):
        self.f = open(path, "rb")
        self.f.seek(0)
        _, _, _, _, shift, hpos, bpos, hs, _bc = struct.unpack("<4sIIHHIIII", self.f.read(0x20))
        self.sector = 0x200 << shift
        self.hs = hs
        self.c = Crypt()
        self.f.seek(hpos)
        self.hb = bytearray(self.f.read(hs * 16))
        self.c.decrypt(self.hb, self.c.hash_string(b"(hash table)", 3))
        self.f.seek(bpos)
        self.bb = bytearray(self.f.read(_bc * 16))
        self.c.decrypt(self.bb, self.c.hash_string(b"(block table)", 3))

    def find(self, name):
        nb = name.encode("ascii")
        c = self.c
        n0, n1, n2 = (c.hash_string(nb, t) for t in (0, 1, 2))
        idx = n0 & (self.hs - 1)
        start = idx
        while True:
            e1, e2, _lp, bi = struct.unpack_from("<4I", self.hb, idx * 16)
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                return bi
            idx = (idx + 1) & (self.hs - 1)
            if idx == start:
                return None

    def read(self, name):
        bi = self.find(name)
        if bi is None:
            return None
        off, d4, d8, fl = struct.unpack_from("<4I", self.bb, bi * 16)
        if fl & 0xFF00 == 0:
            self.f.seek(off)
            return self.f.read(d8)
        n = (d8 + self.sector - 1) // self.sector
        key = self.c.hash_string(base_name(name).encode("ascii"), 3)
        if fl & 0x20000:
            key = (((off - ARCHIVE_POS) + key) ^ d8) & 0xFFFFFFFF
        self.f.seek(off)
        raw = bytearray(self.f.read(d4))
        tbl = raw[: 4 * (n + 1)]
        if fl & 0x10000:
            self.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), tbl)
        out = bytearray()
        for k in range(n):
            data = bytes(raw[table[k] : table[k + 1]])
            if fl & 0x10000:
                data = bytearray(data)
                self.c.decrypt(data, (key + k) & 0xFFFFFFFF)
            real = self.sector if k != n - 1 else (d8 & (self.sector - 1) or self.sector)
            if len(data) == real:
                out += data
                continue
            if data[0] == 0x02:
                out += zlib.decompress(bytes(data[1:]))
            else:
                return None
        return bytes(out) if len(out) == d8 else None


def first_quoted(line):
    """行首键 + 其后第一个引号值；整行既有前缀键也含注释时不取。"""
    s = line.lstrip(" \t")
    if s.startswith("//"):
        return None, None
    i = 0
    while i < len(s) and (s[i].isalnum() or s[i] == "_"):
        i += 1
    if i == 0:
        return None, None
    key = s[:i]
    rest = s[i:]
    q = rest.find('"')
    if q < 0:
        return None, None
    r = rest.find('"', q + 1)
    if r < 0:
        return None, None
    return key, rest[q + 1 : r]


def strip_block_comments(text):
    """剥掉 /* … */ 与 // …（行尾）；两者都**引号感知**（串内的 `//`、`/*` 不是注释）。

    v3 修订：v2 只剥块注释，于是 `//` 行注释里出现的 `/*` 会误开块注释并吞掉后续真代码
    （LocalMultiplayerCreate.fdf 与 EscMenuMainPanel.fdf 共漏 5 条）。行注释必须与块注释
    同一趟状态机处理，顺序与 `crates/war3/src/fdf/lexer.rs` 的判定一致。
    """
    out = []
    i = 0
    n = len(text)
    in_str = False
    while i < n:
        ch = text[i]
        if in_str:
            out.append(ch)
            if ch == '"':
                in_str = False
            i += 1
            continue
        if ch == '"':
            in_str = True
            out.append(ch)
            i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] != "\n":
                i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "*":
            i += 2
            while i + 1 < n and not (text[i] == "*" and text[i + 1] == "/"):
                if text[i] == "\n":
                    out.append("\n")
                i += 1
            i += 2
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def main(install_root, out_txt):
    docs = {}
    stripped_files = []
    base = Mpq(os.path.join(install_root, "war3.mpq"))
    toc = base.read("UI\\FrameDef\\FrameDef.toc")
    names = toc.decode("ascii").split()
    for name in names + TEMPLATE_DOCS:
        data = base.read(name)
        if data is None:
            raise SystemExit("语料抽取失败: %s" % name)
        raw_text = data.decode("utf-8", "replace")
        clean = strip_block_comments(raw_text)
        if clean != raw_text:
            stripped_files.append(name)
        docs[name] = clean

    by_key = {k: {"occ": 0, "path": 0, "name": 0} for k in ALL_KEYS}
    path_refs = {}
    name_refs = {}
    fonts = set()
    includes = set()
    per_file = {}
    unclassified = 0

    for name in sorted(docs):
        for line in docs[name].splitlines():
            key, value = first_quoted(line)
            if key not in by_key:
                continue
            by_key[key]["occ"] += 1
            per_file[name] = per_file.get(name, 0) + 1
            if key in ("FrameFont", "Font"):
                fonts.add(value)
                continue
            if key == "IncludeFile":
                includes.add(value)
                continue
            is_path = "\\" in value
            by_key[key]["path" if is_path else "name"] += 1
            if is_path:
                path_refs.setdefault(value, []).append(name)
            else:
                name_refs.setdefault(value, []).append(name)
            if key == "BackgroundArt" and not is_path:
                unclassified += 1

    mpqs = [(a, Mpq(os.path.join(install_root, a))) for a in ARCHIVES]
    presence = []
    for p in sorted(path_refs):
        hit = next((a for a, m in mpqs if m.find(p) is not None), None)
        if hit is None and p.lower().endswith(".mdl"):
            alt = p[:-4] + ".mdx"
            hit = next((a for a, m in mpqs if m.find(alt) is not None), None)
            presence.append(("variant" if hit else "missing", hit or "-", p, alt if hit else "-"))
        else:
            presence.append(("exact" if hit else "missing", hit or "-", p, "-"))

    occ_path = sum(v["path"] for v in by_key.values())
    occ_name = sum(v["name"] for v in by_key.values())
    occ_font = by_key["FrameFont"]["occ"] + by_key["Font"]["occ"]
    lines = [
        "# E-0042 UI 资源引用闭包（FDF 66 档 = FrameDef.toc 63 + 模板档 3；零桥本地解析）",
        "# 生成: evidence/parsers/probe_e0042_uidref.py v3；确定性重生成、无时间戳",
        "# 口径: 剥 /* */ 与 // 注释（引号感知）后按「行首键 + 首个引号值」；路径类=含反斜杠；名字类=不含反斜杠（不当路径探档）",
        "# 键集合: " + " ".join(ALL_KEYS),
        "[summary]",
        "docs %d" % len(docs),
        "files_with_comments %d" % len(stripped_files),
        "files_with_refs %d" % len(per_file),
        "refs_total %d" % sum(v["occ"] for v in by_key.values()),
        "path_refs %d unique %d" % (occ_path, len(path_refs)),
        "name_refs %d unique %d" % (occ_name, len(name_refs)),
        "font_refs %d unique %d" % (occ_font, len(fonts)),
        "include_refs %d unique %d" % (by_key["IncludeFile"]["occ"], len(includes)),
        "unclassified %d" % unclassified,
        "[keys]",
        "# key\tocc\tpath\tname",
    ]
    for k in ALL_KEYS:
        v = by_key[k]
        lines.append("%s\t%d\t%d\t%d" % (k, v["occ"], v["path"], v["name"]))
    lines += ["[presence]", "# state\tarchive\tpath\tvariant"]
    for state, arch, p, alt in presence:
        lines.append("%s\t%s\t%s\t%s" % (state, arch, p, alt))
    lines += ["[names]", "# key\tname"]
    for n in sorted(name_refs):
        lines.append("name\t%s" % n)
    lines += ["[fonts]"]
    for f in sorted(fonts):
        lines.append(f)
    lines += ["[includes]"]
    for i in sorted(includes):
        lines.append(i)
    lines += ["[per-file]", "# fdf\treferenced_keys"]
    for name in sorted(per_file):
        lines.append("%s\t%d" % (name, per_file[name]))
    lines.append("")

    text = "\n".join(lines)
    with open(out_txt, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)
    for line in lines[:16]:
        print(line)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
