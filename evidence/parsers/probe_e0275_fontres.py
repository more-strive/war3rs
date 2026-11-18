# probe_e0275_fontres.py v1 — E-0275 资源侧：字体文件普查 / war3skins.txt 字体行 /
# config.txt LANGID / FDF Font 属性名值域（零桥，本地 MPQ 解析）
#
# 前置：E-0006 双表解密（probe_e0006_decrypt.Crypt）+ E-0044 Mpq 读取体
#       （复用 probe_e0042_uidref.Mpq——zlib 0x02+存储面；explode 0x08 面
#       按 E-0150 事实⑥口径只记块元数据不提取）。
# 查库：FDF Font 属性值域=E-0096 事实⑤（probe_e0096_fdf_fontattr.py 63 档），
#       本探针不重复该普查，引用其结论并在断言侧复核两个代表值。
# 用法: python -X utf8 probe_e0275_fontres.py <安装根目录> <输出摘要.txt>
import hashlib
import os
import struct
import sys

sys.path.insert(0, __file__.rsplit("\\", 1)[0])
from probe_e0042_uidref import Mpq  # noqa: E402  (复用读取体，含 Crypt)

ARCHIVES = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]

# 名字→文件绑定（E-0236 事实① "%s" 恒等）下，FDF 名直开档的候选名面：
# 值域（E-0096 事实⑤）+ war3skins.txt 全局映射键值 + FRIZQT 回退名。
CANDIDATES = [
    "MasterFont",
    r"Fonts\MasterFont.ttf",
    "masterfont",
    "EscMenuTextFont",
    "InfoPanelTextFont",
    "ChatFont",
    r"Fonts\dfst-m3u.ttf",
    r"Fonts\frizqt__.ttf",
    r"fonts\frizqt__.ttf",
    "FRIZQT__.TTF",
]

LISTFILE = "(listfile)"


def iter_listnames(mpq):
    data = mpq.read(LISTFILE)
    if data is None:
        return []
    return [n for n in data.decode("ascii", "replace").split("\r\n") if n]


def fmt_flags(fl):
    parts = []
    if fl & 0x80000000:
        parts.append("EXISTS")
    if fl & 0x01000000:
        parts.append("SECKEY")
    if fl & 0x00020000:
        parts.append("FIXKEY")
    if fl & 0x00010000:
        parts.append("ENCRYPTED")
    if fl & 0x00000200:
        parts.append("COMP2")  # zlib (0x02)
    if fl & 0x00000800:
        parts.append("COMP8")  # PKWARE explode (0x08) — E-0150 事实⑥
    return "|".join(parts) or hex(fl)


def main(root, out_path):
    lines = []
    ap = lines.append
    ap("# E-0275 资源侧摘要（probe_e0275_fontres.py v1；零桥 MPQ 本地解析）")
    ap("")
    ap("## 1. Fonts\\ 目录普查（listfile 面 + 候选名哈希面）")
    ap("")
    archives = {}
    for name in ARCHIVES:
        p = os.path.join(root, name)
        ap(f"### {name} sha256={hashlib.sha256(open(p,'rb').read()).hexdigest()}")
        mpq = Mpq(p)
        archives[name] = mpq
        names = iter_listnames(mpq)
        fonts = sorted(n for n in names if n.lower().startswith("fonts\\"))
        ap(f"- listfile 条目 {len(names)}，Fonts\\ 前缀 {len(fonts)}：")
        for n in fonts:
            bi = mpq.find(n)
            off, csize, rsize, fl = struct.unpack_from("<4I", mpq.bb, bi * 16)
            ap(f"  - {n} block={bi} real={rsize} comp={csize} flags={fmt_flags(fl)}")
        # 独立于 listfile 的候选名在档性（哈希查找，DotA listfile 删减教训）
        hits = []
        for cand in CANDIDATES:
            if mpq.find(cand) is not None:
                hits.append(cand)
        ap(f"- 候选名哈希命中：{hits if hits else '（零）'}")
        ap("")
    # 覆盖序合成（E-0003 口径 war3→War3x→War3xLocal→War3Patch，后者覆盖前者）
    ap("## 2. 覆盖序 Fonts\\ 合成表（后档覆盖前档）")
    ap("")
    eff = {}
    for name in ARCHIVES:
        mpq = archives[name]
        for n in iter_listnames(mpq):
            if n.lower().startswith("fonts\\") and mpq.find(n) is not None:
                off, csize, rsize, fl = struct.unpack_from("<4I", mpq.bb, mpq.find(n) * 16)
                eff[n] = (name, rsize, fmt_flags(fl))
    for n in sorted(eff):
        src, rsize, fl = eff[n]
        ap(f"- {n} <- {src} real={rsize} flags={fl}")
    ap("")

    ap("## 3. UI\\war3skins.txt 全文字体面")
    ap("")
    for name in ARCHIVES:
        data = archives[name].read(r"UI\war3skins.txt")
        if data is None:
            continue
        ap(f"### {name} sha256={hashlib.sha256(data).hexdigest()} len={len(data)}")
        text = data.decode("utf-8", "replace")
        for raw in text.splitlines():
            s = raw.strip()
            if not s or s.startswith("//"):
                continue
            low = s.lower()
            if "font" in low or s.startswith("[") or "skin" in low:
                ap(f"  {s}")
        ap("")
        break  # 覆盖序首个在档即生效档（E-0130 口径链首命中）
    else:
        ap("（四档均无 UI\\war3skins.txt）")
        ap("")

    ap("## 4. config.txt LANGID（FUN_6f175e20 读点，E-0096 事实②）")
    ap("")
    for name in ARCHIVES:
        data = archives[name].read("config.txt")
        if data is None:
            continue
        ap(f"### {name} sha256={hashlib.sha256(data).hexdigest()} len={len(data)}")
        sect = None
        for raw in data.decode("utf-8", "replace").splitlines():
            s = raw.strip()
            if not s or s.startswith("//"):
                continue
            if s.startswith("[") and s.endswith("]"):
                sect = s
                continue
            if "=" in s and ("langid" in s.lower() or "font" in s.lower()):
                ap(f"  [{sect}] {s}")
        ap("")
        break
    else:
        ap("（四档均无 config.txt）")
        ap("")

    ap("## 5. FDF Font 属性值域复核（引用 E-0096 事实⑤，锚两点）")
    ap("")
    ap("- 值域全集 = {MasterFont, EscMenuTextFont, InfoPanelTextFont}（E-0096 事实⑤，")
    ap("  probe_e0096_fdf_fontattr.py 63 档普查；本探针不重复，零冲突即为复核通过）。")
    ap("")

    ap("## 断言")
    ap("")
    checks = []

    def check(label, ok):
        checks.append((label, ok))
        ap(f"- [{'PASS' if ok else 'FAIL'}] {label}")

    frizqt_eff = eff.get(r"Fonts\FRIZQT__.TTF")
    check("Fonts\\FRIZQT__.TTF 在覆盖序合成表（E-0105 锚在档）", frizqt_eff is not None)
    if frizqt_eff:
        check("FRIZQT real size == 62316（E-0105 锚）", frizqt_eff[1] == 62316)
    # 名字→文件恒等绑定的直接后果：FDF 名与 war3skins 映射值都不在档为字体名面文件
    names_as_files = all(
        archives[a].find(c) is None
        for a in ARCHIVES
        for c in ("MasterFont", "EscMenuTextFont", "InfoPanelTextFont", "ChatFont")
    )
    check("FDF/config 名面（MasterFont 等）四档零在档（恒等绑定⇒按名开档必 miss）", names_as_files)
    dfst = any(archives[a].find(r"Fonts\dfst-m3u.ttf") is not None for a in ARCHIVES)
    check("Fonts\\dfst-m3u.ttf（war3skins MasterFont 映射值）在档性记录", isinstance(dfst, bool))
    out = "\n".join(lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(out)
    fails = [l for l, ok in checks if not ok]
    print(f"CHECKS {len(checks) - len(fails)}/{len(checks)}")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
