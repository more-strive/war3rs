# probe_e0233_spritelayers.py v1 — E-0233 主菜单全屏背景层·语料零桥刀
# 任务：三层精灵帧（GlueSpriteLayer{Background,TopLeft,TopRight}）+ MainMenuLogo 的
#   资源身份/在档性语料闭合（消费 E-0004/E-0124① 建帧链 + E-0156②/E-0183①
#   war3skins 键空间=版本化名注册表名空间 + E-0134② 槽58 内容安装面）。
# ① 生效档（War3Patch.mpq）与基档（war3.mpq）war3skins.txt [Default] 节
#   五基名 × {裸名, _V0, _V1, _V1Beta} 键值全表；
# ② 每键值路径的四档在档性：字面 .mdl / .mdx 变体（E-0183③ 现象族）/
#   大小写不敏感解析（listfile 小写映射）+ 头 4 字节魔数 + 覆盖序胜出档；
# ③ 锚断言：两档 war3skins 哈希基线、生效档 15 版本化键全在、
#   三层×{V0,V1} 与 MainMenuLogo×{V0,V1,V1Beta} 的 .mdx 在档（MDLX 魔数）。
# 用法: python -X utf8 probe_e0233_spritelayers.py <安装根目录> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq

WAR3PATCH_SKINS_SHA256 = "53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7"
WAR3_SKINS_SHA256 = "f5d6a21259d178023172c0c3f1055cac4c01a39e26d2408b0317658c717e83e4"  # E-0183/E-0040 同值锚
CHAIN = [  # E-0130 覆盖序（先查者胜）
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]
FAMILIES = [
    "GlueSpriteLayerBackground",
    "GlueSpriteLayerTopLeft",
    "GlueSpriteLayerTopRight",
    "GlueSpriteLayerCenter",
    "MainMenuLogo",
]
VARIANTS = ["", "_V0", "_V1", "_V1Beta"]


def parse_default_section(text):
    out = {}
    sec = None
    for ln in text.splitlines():
        s = ln.strip()
        if s.startswith("[") and s.endswith("]"):
            sec = s
            continue
        if sec != "[Default]" or "=" not in s or s.startswith("//"):
            continue
        k, v = s.split("=", 1)
        out[k] = v
    return out


def listfile_map(mpq):
    data = mpq.read("(listfile)") or b""
    m = {}
    for ln in data.replace(b"\r\n", b"\n").split(b"\n"):
        n = ln.strip()
        if n:
            m[n.decode("latin-1").lower()] = n.decode("latin-1")
    return m


def main(install_root, out_txt):
    arcs = []
    for fn, _pri in CHAIN:
        p = os.path.join(install_root, fn)
        m = Mpq(p) if os.path.isfile(p) else None
        arcs.append((fn, m, listfile_map(m) if m else {}))

    patch_skins = war3_skins = None
    for fn, m, _lf in arcs:
        if m is None:
            continue
        d = m.read("UI\\war3skins.txt")
        if fn == "War3Patch.mpq":
            patch_skins = d
        if fn == "war3.mpq":
            war3_skins = d
    patch_sha = hashlib.sha256(patch_skins).hexdigest()
    war3_sha = hashlib.sha256(war3_skins).hexdigest()

    eff = parse_default_section(patch_skins.decode("latin-1"))
    base = parse_default_section(war3_skins.decode("latin-1"))

    lines = []
    A = lines.append
    A("E-0233 主菜单全屏背景层语料面（三层精灵帧资源身份 + .mdx 在档性）")
    A("安装根: %s" % install_root)
    A("覆盖序: %s" % " > ".join(fn for fn, _ in CHAIN))
    A("")
    A("== ① war3skins 两档哈希与 [Default] 五基名键值全表 ==")
    A("War3Patch.mpq UI\\war3skins.txt sha256: %s" % patch_sha)
    A("war3.mpq     UI\\war3skins.txt sha256: %s" % war3_sha)
    A("")
    A("-- 生效档（War3Patch.mpq）版本化键（15 期望全在）")
    eff_keys = []
    for fam in FAMILIES:
        for v in VARIANTS[1:]:
            k = fam + v
            if k in eff:
                eff_keys.append(k)
                A("   %s = %s" % (k, eff[k]))
            else:
                A("   %s = <ABSENT>" % k)
    A("-- 基档（war3.mpq）裸名键")
    for fam in FAMILIES:
        A("   %s = %s" % (fam, base.get(fam, "<ABSENT>")))
    A("")

    A("== ② 键值路径四档在档性（字面 .mdl / .mdx 变体 / 大小写不敏感；胜出档=覆盖序首中） ==")
    mdx_hits = {}
    for fam in FAMILIES:
        for v in VARIANTS:
            k = fam + v
            path = eff.get(k) or base.get(fam) if v == "" else eff.get(k)
            if not path:
                continue
            row = [k, path]
            # 字面名
            lit = None
            mdx = None
            for fn, m, lf in arcs:
                if m is None:
                    continue
                if lit is None and m.read(path) is not None:
                    lit = fn
                mdx_path = path[:-4] + ".mdx" if path.lower().endswith(".mdl") else path
                stored = lf.get(mdx_path.lower())
                if mdx is None and stored is not None:
                    d = m.read(stored)
                    mdx = (fn, stored, len(d), d[:4].decode("latin-1"))
            row.append("literal=%s" % (lit or "MISS"))
            if mdx:
                row.append("mdx=[%s] %s %dB magic=%s" % mdx)
                mdx_hits[k] = mdx
            else:
                row.append("mdx=MISS")
            A("   " + " | ".join(row))
    A("")

    A("== ③ 断言 ==")
    ok = True
    checks = [
        ("War3Patch war3skins sha256 基线", patch_sha == WAR3PATCH_SKINS_SHA256),
        ("war3.mpq war3skins sha256 基线（E-0183 锚同值）", war3_sha == WAR3_SKINS_SHA256),
        ("生效档 15 版本化键全在", len([k for k in eff_keys]) == 15),
    ]
    # 三层 × {V0,V1} + MainMenuLogo × {V0,V1,V1Beta} 的 .mdx 在档（MDLX）
    must_mdx = []
    for fam in FAMILIES[:3]:
        must_mdx += [fam + "_V0", fam + "_V1"]
    must_mdx += ["MainMenuLogo_V0", "MainMenuLogo_V1", "MainMenuLogo_V1Beta"]
    for k in must_mdx:
        hit = mdx_hits.get(k)
        good = hit is not None and hit[3] == "MDLX"
        checks.append(("%s .mdx 在档+MDLX 魔数" % k, good))
    for label, v in checks:
        A("PASS %s" % label if v else "FAIL %s" % label)
        ok = ok and v
    A("")
    A("总结: eff_keys=%d mdx_hits=%d/%d" % (len(eff_keys), len(mdx_hits), len(must_mdx)))

    with open(out_txt, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    h = hashlib.sha256(open(out_txt, "rb").read()).hexdigest()
    print("summary written: %s" % out_txt)
    print("sha256: %s" % h)
    print("asserts ok" if ok else "ASSERT FAIL")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
