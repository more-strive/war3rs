# probe_e0124_firstscreen_corpus.py v1 — E-0124 G2 首屏契约·语料面（零桥，本地解析）
# 号位注记：先拟 e0123 前缀，被并行窗 E-0123（四屏槽3 语义刀，fc58a35）先落库占用，让号取 E-0124；
#          文件循 E-0045/E-114 先例按新号重命名，无仓外暂存。
# 任务：G2 三问的语料侧定案——
#   ① 首屏 FrameDef 名（E-0008c：Title/Loading/MainMenuFrame）→ 语料中的顶层帧定义对表：
#     MainMenu.fdf 顶层是否 "MainMenuFrame"、Loading.fdf 顶层是否 "Loading"、
#     "Title" 顶层帧是否存在于全 66 档（E-0064 摘要称 Title 屏无槽55 覆写=无 FDF 装载，此处语料复核）。
#   ② GlueSpriteLayer{Background,TopLeft,TopRight,Center}（E-0004/E-0002 字符串面）是否在
#     FDF 语料中定义（预期不在——代码建帧面）；首屏引用的贴图/模型路径逐条与四档在档性
#     （E-0042 口径复跑，限 MainMenu.fdf/Loading.fdf 两档）。
#   ③ 首屏 FDF 的 SetPoint 用量（E-0097 文法面在语料全域的实例化输入）。
#   ④ E-0064 槽55 MainMenu 名单 ↔ MainMenu.fdf 帧名对表（勘误候选：MainMenuLogo/RealmSelectOK）。
# 前置：E-0006 双表解密 + E-0007 文件密钥/扇区加密链 + E-0042 注释剥离/键取值口径。
# 复用：probe_e0042_uidref.Mpq / strip_block_comments / first_quoted / ARCHIVES。
# 用法: python -X utf8 probe_e0124_firstscreen_corpus.py <安装根目录> <输出摘要.txt>
import hashlib
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq, strip_block_comments, first_quoted, ARCHIVES

WAR3_MPQ_SHA256 = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c"  # E-0006/E-0042 基准档
SPRITE_LAYER_NAMES = [
    "GlueSpriteLayerBackground",
    "GlueSpriteLayerTopLeft",
    "GlueSpriteLayerTopRight",
    "GlueSpriteLayerCenter",
]
SCREEN_TARGETS = {
    "UI\\FrameDef\\Glue\\MainMenu.fdf": "MainMenuFrame",
    "UI\\FrameDef\\Glue\\Loading.fdf": "Loading",
}

FRAME_RE = re.compile(r'^\s*Frame\s+"([^"]+)"\s+"([^"]+)"')
SETPOINT_RE = re.compile(r'\bSetPoint\s+')


def scan_frames(text):
    """逐行事件流：Frame 声明（depth 在行首计）+ 每行括号增量。返回 (声明列表, 括号平衡)。"""
    decls = []  # (depth, type, name, line_no)
    depth = 0
    balanced = True
    for i, line in enumerate(text.splitlines(), 1):
        m = FRAME_RE.match(line)
        if m:
            decls.append((depth, m.group(1), m.group(2), i))
        for ch in line:
            if ch == '{':
                depth += 1
            elif ch == '}':
                depth -= 1
                if depth < 0:
                    balanced = False
                    depth = 0
    if depth != 0:
        balanced = False
    return decls, balanced


def main(install_root, out_txt):
    lines = []
    # 基准档身份核验（E-0006 口径：全文件 sha256）
    base_path = os.path.join(install_root, "war3.mpq")
    h = hashlib.sha256()
    with open(base_path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    mpq_sha = h.hexdigest()
    lines.append("# E-0124 G2 首屏契约·语料面（probe_e0124_firstscreen_corpus.py v1；零桥本地解析；让号注记见脚源头注释）")
    lines.append("Game 语料基准: war3.mpq sha256=%s（期望 %s） match=%s" % (mpq_sha, WAR3_MPQ_SHA256, mpq_sha == WAR3_MPQ_SHA256))
    lines.append("")

    base = Mpq(base_path)
    toc = base.read("UI\\FrameDef\\FrameDef.toc")
    names = toc.decode("ascii").split()
    docs = {}
    for name in names:
        data = base.read(name)
        if data is None:
            raise SystemExit("语料抽取失败: %s" % name)
        docs[name] = strip_block_comments(data.decode("utf-8", "replace"))

    # ① 全 63 档顶层帧（depth==0）名册 + "Title"/SpriteLayer 名检索
    top_level = {}          # name -> (file, type)
    all_frames = {}         # file -> [(depth, type, name)]
    title_hits = []
    layer_hits = []
    setpoint_total = 0
    for name in names:
        text = docs[name]
        decls, balanced = scan_frames(text)
        all_frames[name] = decls
        if not balanced:
            lines.append("# WARN 括号不平衡: %s" % name)
        setpoint_total += len(SETPOINT_RE.findall(text))
        for depth, ftype, fname, _ln in decls:
            if depth == 0:
                top_level.setdefault(fname, (name, ftype))
            if fname == "Title":
                title_hits.append((name, depth, ftype, fname))
        for needle in SPRITE_LAYER_NAMES:
            if needle in text:
                layer_hits.append((name, needle))

    lines.append("== ① 全 %d 档顶层帧名册（FrameDef.toc 63；depth==0 Frame 声明）==" % len(names))
    lines.append("顶层帧总数: %d；去重名数: %d" % (
        sum(1 for d in all_frames.values() for dd, _t, _n, _l in d if dd == 0),
        len(top_level)))
    lines.append("SetPoint 出现总次数（%d 档）: %d（E-0097 全量 1031 口径互证）" % (len(names), setpoint_total))
    lines.append("'Title' 帧名（任意深度）命中: %s" % ("无——Title 屏无 FDF 装载与 E-0064 摘要一致" if not title_hits else repr(title_hits)))
    lines.append("GlueSpriteLayer 系名在 %d 档命中: %s" % (len(names), "无——三层帧=代码建帧面，非 FDF 定义（E-0004 代码命名面独立成立）" if not layer_hits else repr(layer_hits)))
    lines.append("")
    lines.append("[top-level frames] # name\tfile\ttype")
    for fname in sorted(top_level):
        f, t = top_level[fname]
        lines.append("%s\t%s\t%s" % (fname, f, t))
    lines.append("")

    # ② 首屏两档：帧树（全深度）+ 引用键值 + 路径在档性
    mpqs = [(a, Mpq(os.path.join(install_root, a))) for a in ARCHIVES]

    def presence(p):
        hit = next((a for a, m in mpqs if m.find(p) is not None), None)
        if hit is None and p.lower().endswith(".mdl"):
            alt = p[:-4] + ".mdx"
            hit = next((a for a, m in mpqs if m.find(alt) is not None), None)
            return ("variant", hit or "-", alt if hit else "-")
        return ("exact" if hit else "missing", hit or "-", "-")

    for doc, expect_top in SCREEN_TARGETS.items():
        text = docs[doc]
        decls, balanced = scan_frames(text)
        top = [(t, n, ln) for d, t, n, ln in decls if d == 0]
        lines.append("== ② %s（期望顶层帧 %s；括号平衡=%s）==" % (doc, expect_top, balanced))
        lines.append("顶层帧: %s" % ("; ".join("%s \"%s\"@L%d" % (t, n, ln) for t, n, ln in top)))
        total = len(decls)
        by_depth = {}
        for d, _t, _n, _ln in decls:
            by_depth[d] = by_depth.get(d, 0) + 1
        lines.append("帧声明总数: %d；深度分布: %s" % (total, dict(sorted(by_depth.items()))))
        lines.append("[frame tree] # depth\ttype\tname\tline")
        for d, t, n, ln in decls:
            lines.append("%d\t%s\t%s\t%d" % (d, t, n, ln))
        lines.append("[refs] # line\tkey\tvalue\tstate\tarchive\talt")
        refs = {}
        for i, line in enumerate(text.splitlines(), 1):
            key, value = first_quoted(line)
            if key in ("IncludeFile", "BackgroundArt", "File", "FrameFont", "Font",
                       "BackdropBackground", "BackdropEdgeFile", "BackdropTopFile",
                       "BackdropBottomFile", "BackdropLeftFile", "BackdropRightFile",
                       "BackdropCornerFile", "HighlightAlphaFile"):
                refs.setdefault((key, value), i)
        for (key, value), ln in sorted(refs.items(), key=lambda kv: kv[1]):
            if key in ("FrameFont", "Font"):
                lines.append("L%d\t%s\t\"%s\"\tfont-name\t-" % (ln, key, value))
                continue
            if key == "IncludeFile" or "\\" in value:
                st, arch, alt = presence(value)
            else:
                st, arch, alt = ("name", "-", "-")  # 名字类不当路径探档（E-0042 口径）
            lines.append("L%d\t%s\t\"%s\"\t%s\t%s\t%s" % (ln, key, value, st, arch, alt))
        lines.append("")

    # ③ E-0064 槽55 MainMenu 名单 ↔ MainMenu.fdf 帧名对表（全深度帧名）
    slot55_names = ["SinglePlayerButton", "BattleNetButton", "OptionsButton", "CreditsButton",
                    "ExitButton", "LocalAreaNetworkButton", "MainMenuLogo",
                    "RealmSelectOK", "RealmSelectCancelButton"]
    lines.append("== ③ E-0064 槽55 MainMenu 名单（e0064-screen-overrides.txt 摘要转录）↔ MainMenu.fdf 帧名对表 ==")
    for n in slot55_names:
        hit = [(d, t) for d, t, fn, _ln in all_frames["UI\\FrameDef\\Glue\\MainMenu.fdf"] if fn == n]
        lines.append("%s: %s" % (n, ("Frame %s depth%d" % (hit[0][1], hit[0][0])) if hit else "MISS"))
    lines.append("# 勘误候选依据：raw e64a 体内 MainMenuLogo 经 Ordinal_578(\"%s_V%d\") 版本化后走 FUN_6f324ad0（非")
    lines.append("# FUN_6f2c3840 帧名查找族），与 FDF SPRITE \"WarCraftIIILogo\"（BackgroundArt=.mdl）不同名不同查——")
    lines.append("# MainMenuLogo_V{0,1} 待 E-0124 桥侧定案（模型名查找/循环帧族语义）；RealmSelectOK 系摘要转写缩名，")
    lines.append("# FDF 实名 RealmSelectOKButton/RealmSelectCancelButton（体 REALM 面待 E-0124 raw 逐行核）。")
    lines.append("")

    text_out = "\n".join(lines)
    with open(out_txt, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text_out)
    for line in lines[:12]:
        print(line)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
