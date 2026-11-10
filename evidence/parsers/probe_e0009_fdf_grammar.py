# probe_e0009_fdf_grammar.py v1 — E-0009 FDF 文法语料归纳（63 文件全量 + 3 模板档闭包）
# 抽取核心复刻 probe_e0007_fdf.py v1（E-0007 已登记），并以三文件 sha256 锚断言等价。
# 两遍解析：63 语料文件全统计；3 个 .toc 名单外模板档（IncludeFile 图指认）只记定义。
# 递归下降归纳：顶层语句形态 / Frame 类型 / 属性与旗标（分上下文）/ 模板与帧名定义、
# INHERITS 引用交叉核对 / IncludeFile 图 / 无法归形 token 序列（文法缺口证据）。
# 仅为语料事实，完整文法以 Game.dll FrameDef 解析器 REA 证据为准。
# 用法: python -X utf8 probe_e0009_fdf_grammar.py <war3.mpq> <输出.txt>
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
        p = p[i + 1 :]
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1 :]
    return p


class Archive:
    """与 probe_e0007_fdf.py v1 抽取核心等价（E-0006/7 规则）。"""

    def __init__(self, path):
        self.f = open(path, "rb")
        self.f.seek(0)
        hdr = self.f.read(0x20)
        _, _, _, _, self.shift, hpos, bpos, self.hs, self.bc = struct.unpack(
            "<4sIIHHIIII", hdr
        )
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
            data = bytearray(raw[table[k] : table[k + 1]])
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
    # 引号感知：字符串内的 // 与 /* 不作注释（语料实证：值含 "http：//www.battle.net"）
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
        elif ch == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] not in "\r\n":
                i += 1
        elif ch == "/" and i + 1 < n and text[i + 1] == "*":
            i += 2
            while i + 1 < n and not (text[i] == "*" and text[i + 1] == "/"):
                i += 1
            i += 2
        else:
            out.append(ch)
            i += 1
    return "".join(out)


def tokenize(text):
    toks = []
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if ch in " \t\r\n":
            i += 1
        elif ch == '"':
            j = i + 1
            buf = []
            while j < n and text[j] != '"':
                if text[j] == "\\" and j + 1 < n:
                    buf.append(text[j : j + 2])
                    j += 2
                else:
                    buf.append(text[j])
                    j += 1
            toks.append(("STR", "".join(buf)))
            i = j + 1
        elif ch.isalpha() or ch == "_":
            j = i
            while j < n and (text[j].isalnum() or text[j] == "_"):
                j += 1
            toks.append(("ID", text[i:j]))
            i = j
        elif ch == "-" or ch.isdigit():
            j = i
            while j < n and (text[j].isalnum() or text[j] in "-."):
                j += 1
            toks.append(("NUM", text[i:j]))
            i = j
        elif ch in "{},":
            toks.append((ch, ch))
            i += 1
        else:
            toks.append(("?", ch))
            i += 1
    return toks


class Grammar:
    def __init__(self):
        self.top_forms = {}
        self.frame_types = {}
        self.props = {}
        self.tpl_def = {}  # 模板/帧名 -> (定义文件, 形态)
        self.tpl_ref = {}
        self.includes = []
        self.stringlist_entries = 0
        self.gaps = []

    def note_prop(self, ctx, name, shape):
        self.props.setdefault((ctx, name), set()).add(shape)


def parse_inherits(toks, i, g, fname):
    """解析 [INHERITS [WITHCHILDREN] STR]；返回 (i, 模板名|None)。"""
    if i < len(toks) and toks[i] == ("ID", "INHERITS"):
        i += 1
        wc = False
        if i < len(toks) and toks[i] == ("ID", "WITHCHILDREN"):
            i += 1
            wc = True
        if i < len(toks) and toks[i][0] == "STR":
            tpl = toks[i][1]
            i += 1
            g.tpl_ref.setdefault(tpl, set()).add(fname + ("+WC" if wc else ""))
            return i, tpl
        g.gaps.append((fname, "INHERITS 无串", "", toks[i : i + 3]))
    return i, None


def parse_block(toks, i, g, fname, ctx, stats=True):
    """解析 { ... }；返回 (i, 条目数)。stats=False 时只记缺口（模板档遍历）。"""
    assert toks[i] == ("{", "{")
    i += 1
    entries = 0
    while i < len(toks) and toks[i] != ("}", "}"):
        kind, val = toks[i]
        if kind == "ID":
            # 命名层容器：Layer STR { ... }（SimpleInfoPanel/ReplayPanel 实证）
            if (
                val == "Layer"
                and i + 2 < len(toks)
                and toks[i + 1][0] == "STR"
                and toks[i + 2] == ("{", "{")
            ):
                i += 2
                i, _ = parse_block(toks, i, g, fname, ctx + "/Layer", stats)
                entries += 1
                continue
            # 嵌套元素：Frame STR STR [inherits] block | Texture/String [STR] [inherits] block
            if val in ("Frame", "Texture", "String") and i + 1 < len(toks):
                nk, nv = toks[i + 1]
                if (
                    val == "Frame"
                    and nk == "STR"
                    and i + 2 < len(toks)
                    and toks[i + 2][0] == "STR"
                ):
                    if stats:
                        g.frame_types[nv] = g.frame_types.get(nv, 0) + 1
                    i += 3
                    i, _ = parse_inherits(toks, i, g, fname)
                    if i < len(toks) and toks[i] == ("{", "{"):
                        i, _ = parse_block(toks, i, g, fname, ctx + "/Frame", stats)
                    entries += 1
                    continue
                if val in ("Texture", "String"):
                    i += 1
                    if nk == "STR":
                        i += 1
                    i, _ = parse_inherits(toks, i, g, fname)
                    if i < len(toks) and toks[i] == ("{", "{"):
                        i, _ = parse_block(toks, i, g, fname, ctx + "/" + val, stats)
                    entries += 1
                    continue
            # 普通属性/旗标：ID 值列表，值间与句尾均以 , 分隔（SetPoint 多值实证）
            shape = []
            j = i + 1
            while j < len(toks):
                if toks[j][0] == ",":
                    j += 1
                    if j >= len(toks) or toks[j][0] in ("ID", "}", "{"):
                        break
                    continue
                if toks[j][0] in ("}", "{"):
                    break
                shape.append(toks[j][0])
                j += 1
            if j < len(toks) and toks[j] == ("{", "{"):
                g.gaps.append((fname, "属性带块", ctx, toks[i : i + 6]))
                i, _ = parse_block(toks, j, g, fname, ctx, stats)
            else:
                if stats:
                    g.note_prop(ctx, val, " ".join(shape) if shape else "FLAG")
                i = j
            entries += 1
            continue
        if kind == "STR":
            g.stringlist_entries += 1
            i += 1
            if i < len(toks) and toks[i] == (",", ","):
                i += 1
            continue
        g.gaps.append((fname, "块内非常规 token", ctx, toks[i : i + 3]))
        i += 1
    return i + 1, entries


def parse_document(name, g, a, stats=True):
    """解析一份 .fdf；返回原始字节。"""
    data = a.read_file(name)
    assert data is not None, name
    toks = tokenize(strip_comments(data.decode("utf-8-sig", errors="replace")))
    i = 0
    while i < len(toks):
        kind, val = toks[i]
        if kind != "ID":
            if kind != "?":
                g.gaps.append((name, "顶层非 ID", "", toks[i : i + 2]))
            i += 1
            continue
        if val == "IncludeFile" and i + 1 < len(toks) and toks[i + 1][0] == "STR":
            g.includes.append((name, toks[i + 1][1]))
            if stats:
                g.top_forms["IncludeFile STR"] = g.top_forms.get("IncludeFile STR", 0) + 1
            i += 2
            if i < len(toks) and toks[i] == (",", ","):
                i += 1
            continue
        if (
            val == "Frame"
            and i + 2 < len(toks)
            and toks[i + 1][0] == "STR"
            and toks[i + 2][0] == "STR"
        ):
            ft, frame_name = toks[i + 1][1], toks[i + 2][1]
            if stats:
                g.frame_types[ft] = g.frame_types.get(ft, 0) + 1
            g.tpl_def.setdefault(frame_name, (name, "Frame " + ft))
            i += 3
            i, _ = parse_inherits(toks, i, g, name)
            if i < len(toks) and toks[i] == ("{", "{"):
                i, _ = parse_block(toks, i, g, name, "Frame", stats)
            if stats:
                g.top_forms["Frame STR STR [inherits] block"] = (
                    g.top_forms.get("Frame STR STR [inherits] block", 0) + 1
                )
            continue
        if val in ("Texture", "String") and i + 1 < len(toks) and toks[i + 1][0] == "STR":
            g.tpl_def.setdefault(toks[i + 1][1], (name, val))
            i += 2
            i, _ = parse_inherits(toks, i, g, name)
            if i < len(toks) and toks[i] == ("{", "{"):
                i, _ = parse_block(toks, i, g, name, val, stats)
            if stats:
                g.top_forms[val + " STR [inherits] block"] = (
                    g.top_forms.get(val + " STR [inherits] block", 0) + 1
                )
            continue
        if val == "StringList":
            i += 1
            if i < len(toks) and toks[i] == ("{", "{"):
                i += 1
                while i < len(toks) and toks[i] != ("}", "}"):
                    if toks[i][0] == "ID":
                        ent = toks[i][1]
                        i += 1
                        shape = []
                        while i < len(toks) and toks[i][0] not in (",", "}"):
                            shape.append(toks[i][0])
                            i += 1
                        if stats:
                            g.note_prop("StringList", ent, " ".join(shape[:2]))
                        g.stringlist_entries += 1
                    else:
                        g.gaps.append((name, "StringList 非条目", "", toks[i : i + 2]))
                        i += 1
                    if i < len(toks) and toks[i] == (",", ","):
                        i += 1
                i += 1
            if stats:
                g.top_forms["StringList block"] = g.top_forms.get("StringList block", 0) + 1
            continue
        g.gaps.append((name, "顶层未知语句", "", toks[i : i + 4]))
        i += 1
    return data


def main(mpq_path, out_txt):
    a = Archive(mpq_path)
    toc = a.read_file("UI\\FrameDef\\FrameDef.toc")
    names = toc.decode("ascii").splitlines()
    anchors = {
        "UI\\FrameDef\\DateStrings.fdf": "8763854008e4",
        "UI\\FrameDef\\GlobalStrings.fdf": "2b586ca9b8c2",
        "UI\\FrameDef\\Glue\\DialogWar3.fdf": "b036b6b6ec2e",
    }
    g = Grammar()
    files = {}
    for name in names:
        files[name] = parse_document(name, g, a, stats=True)
    for name, h12 in anchors.items():
        got = hashlib.sha256(files[name]).hexdigest()[:12]
        assert got == h12, f"抽取等价断言失败 {name}: {got} != {h12}"

    # 语料外模板档（IncludeFile 图指认，.toc 名单外）；stats=False 只记定义与缺口
    tpl_files = [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ]
    tpl_info = []
    for nm in tpl_files:
        d = parse_document(nm, g, a, stats=False)
        tpl_info.append((nm, len(d), hashlib.sha256(d).hexdigest()[:12]))

    lines = [
        "# E-0009 FDF 文法语料归纳（63 文件全量 + 3 模板档闭包；war3.mpq 0516a94a…）",
        "# 生成: evidence/parsers/probe_e0009_fdf_grammar.py v1（抽取与 E-0007 三锚断言等价）",
        "# 递归下降归纳；完整文法以 Game.dll FrameDef 解析器 REA 证据为准",
        "",
        "## 顶层语句形态（63 语料文件）",
    ]
    for k, v in sorted(g.top_forms.items(), key=lambda kv: -kv[1]):
        lines.append(f"{k}\t{v}")
    lines += ["", "## Frame/嵌套元素类型名（%d 型）" % len(g.frame_types)]
    for k, v in sorted(g.frame_types.items(), key=lambda kv: -kv[1]):
        lines.append(f"{k}\t{v}")
    lines += ["", "## 属性/旗标（上下文名 -> 值形状，前若干）"]
    by_ctx = {}
    for (ctx, name), shapes in g.props.items():
        by_ctx.setdefault(ctx, {})[name] = sorted(shapes)[:4]
    for ctx in sorted(by_ctx):
        entries = by_ctx[ctx]
        lines.append(f"### {ctx}（{len(entries)} 名）")
        for name in sorted(entries):
            lines.append(f"{name}\t{' | '.join(entries[name])}")
    lines += [
        "",
        "## 模板/帧名定义（%d 名；63 文件+3 模板档的顶层 Frame 名与 Texture/String 名）"
        % len(g.tpl_def),
    ]
    for k in sorted(g.tpl_def):
        lines.append(f"{k}\t{g.tpl_def[k][0]}\t{g.tpl_def[k][1]}")
    lines += ["", "## INHERITS 引用（%d 名；+WC=WITHCHILDREN）" % len(g.tpl_ref)]
    for k in sorted(g.tpl_ref):
        defined = g.tpl_def.get(k, ("未解析", ""))[0]
        lines.append(f"{k}\t{defined}\t{','.join(sorted(g.tpl_ref[k])[:3])}")
    unclosed = sorted(k for k in g.tpl_ref if k not in g.tpl_def)
    lines += ["", "## 模板闭包（3 语料外模板档）"]
    for nm, sz, h in tpl_info:
        cnt = sum(1 for k, v in g.tpl_def.items() if v[0] == nm)
        lines.append(f"{nm}\t{sz}B\tsha256 {h}\t顶层定义 {cnt}")
    lines.append(
        f"引用 {len(g.tpl_ref)} 名，定义 {len(g.tpl_def)} 名，未闭合 {len(unclosed)}："
        + ",".join(unclosed[:20])
    )
    lines += ["", "## IncludeFile 图（%d 条）" % len(g.includes)]
    for src, dst in g.includes:
        lines.append(f"{src} -> {dst}")
    lines += ["", "## StringList 条目数", str(g.stringlist_entries)]
    lines += ["", "## 文法缺口（无法归形 token 序列，前 40）"]
    for gap in g.gaps[:40]:
        lines.append(repr(gap))
    lines.append(f"（共 {len(g.gaps)} 处）")
    open(out_txt, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print(
        "top_forms", len(g.top_forms),
        "frame_types", len(g.frame_types),
        "props", sum(len(v) for v in by_ctx.values()),
        "tpl_def", len(g.tpl_def),
        "tpl_ref", len(g.tpl_ref),
        "unclosed", len(unclosed),
        "includes", len(g.includes),
        "gaps", len(g.gaps),
    )


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
