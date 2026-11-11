# probe_e0134_versioned_assets.py v1 — E-0134 S1 前置补证·语料面（零桥，本地解析）
# 任务（E-0124 移交②的语料侧输入）：
#   ① 版本化名基名（Ordinal_578 "%s_V%d" 的 %s 侧：GlueSpriteLayer{Background,TopLeft,TopRight,Center}
#      /MainMenuLogo，E-0004/E-0124 桥面锚）在四档 (listfile) 的直接命中普查——
#      名形态（裸名/带路径/带扩展名）、所在档、覆盖序胜出、文件头 3 字节魔数
#      （对 e124b FUN_6f765130 分派表 SPL/FPT/SND/SPN/UBR 的真实语料对表）。
#   ② "_V<digit>" 后缀全量直方图（版本化资产族的语料规模）。
#   ③ 魔数分派族语料存在性：抽查 .ubr/.spl/.fpt/.spn 及 Glue 区文件的魔数分布。
# 前置：E-0006 双表解密 + E-0007 读写链（复用 probe_e0042_uidref.Mpq，逐档独立实例）。
# 覆盖序：E-0130 生效文件集口径（Patch 8 > XLocal 3 > X 1 > war3 0；本探针只查在档性
#          与胜出档，不复算内容哈希清单——那是 e0130 主清单的职责，此处仅引用其优先级序）。
# 用法: python -X utf8 probe_e0134_versioned_assets.py <安装根目录> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq

WAR3_MPQ_SHA256 = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c"  # E-0006/E-0042 基准档
CHAIN = [  # E-0130 覆盖序（先查者胜）
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]
BASE_NAMES = [
    "GlueSpriteLayerBackground",
    "GlueSpriteLayerTopLeft",
    "GlueSpriteLayerTopRight",
    "GlueSpriteLayerCenter",
    "MainMenuLogo",
]
MAGIC_NAMES = {"SPL": "sprite-list?", "FPT": "font-point?", "SND": "sound", "SPN": "sprite-num?", "UBR": "uber-sprite"}
VRE = re.compile(rb"_V(\d)$")


def read_listfile(mpq):
    data = mpq.read("(listfile)")
    if data is None:
        return []
    names = []
    for ln in data.replace(b"\r\n", b"\n").split(b"\n"):
        ln = ln.strip()
        if ln:
            names.append(ln)
    return names


def main(install_root, out_txt):
    arcs = []
    for fn, _pri in CHAIN:
        p = os.path.join(install_root, fn)
        if not os.path.isfile(p):
            arcs.append((fn, None, []))
            continue
        m = Mpq(p)
        arcs.append((fn, m, read_listfile(m)))
    war3_sha = hashlib.sha256(open(os.path.join(install_root, "war3.mpq"), "rb").read()).hexdigest()
    assert war3_sha == WAR3_MPQ_SHA256, "war3.mpq hash mismatch: %s" % war3_sha

    lines = []
    A = lines.append
    A("E-0134 版本化名资产语料面（四档 (listfile) 普查 + 魔数抽查）")
    A("安装根: %s" % install_root)
    A("war3.mpq sha256: %s (match=%s)" % (war3_sha, war3_sha == WAR3_MPQ_SHA256))
    A("覆盖序: %s" % " > ".join(fn for fn, _pri in CHAIN))
    A("")
    A("== ① 基名直接命中（每基名 → 四档逐档命中名单；空=零命中） ==")
    total_hits = 0
    magic_census = {}
    for base in BASE_NAMES:
        A("-- 基名 %s" % base)
        for fn, m, names in arcs:
            hits = sorted(n for n in names if base.encode("ascii") in n)
            if not hits:
                continue
            for h in hits:
                info = ""
                if m is not None:
                    bi = m.find(h.decode("ascii"))
                    if bi is not None:
                        off, d4, d8, fl = struct.unpack_from("<4I", m.bb, bi * 16)
                        data = m.read(h.decode("ascii"))
                        magic = data[:3] if data else b""
                        info = " size=%d magic=%s%s" % (
                            d8,
                            magic.decode("latin-1"),
                            " (%s)" % MAGIC_NAMES[magic.decode("latin-1")] if magic.decode("latin-1") in MAGIC_NAMES else "",
                        )
                        key = magic.decode("latin-1")
                        magic_census[(h.decode("ascii"), key)] = magic_census.get((h.decode("ascii"), key), 0) + 1
                A("   [%s] %s%s" % (fn, h.decode("ascii"), info))
                total_hits += 1
        # 零命中也如实记
    A("基名直接命中总数: %d" % total_hits)
    A("")

    A("== ② _V<digit> 后缀直方图（四档 (listfile) 合并去重，按名排序） ==")
    merged = {}
    for fn, _m, names in arcs:
        for n in names:
            merged[n] = fn  # 先到先得=覆盖序胜出档
    vnames = sorted(n for n in merged if VRE.search(n))
    by_digit = {}
    for n in vnames:
        d = VRE.search(n).group(1).decode()
        by_digit[d] = by_digit.get(d, 0) + 1
    A("_V 后缀文件总数（合并去重后）: %d" % len(vnames))
    A("逐尾号计数: %s" % " ".join("V%s=%d" % (d, by_digit[d]) for d in sorted(by_digit)))
    A("样本（前 40，含胜出档）:")
    for n in vnames[:40]:
        A("   [%s] %s" % (merged[n], n.decode("ascii")))
    A("")

    A("== ③ 魔数分派族语料抽查（Glue 区头 3 字节直方图，每档抽前 200 个非 BLP 文件） ==")
    for fn, m, names in arcs:
        if m is None:
            continue
        hist = {}
        probe = [n for n in sorted(names) if b"Glue" in n and not n.lower().endswith(b".blp") and not n.lower().endswith(b".fdf")][:200]
        for n in probe:
            data = m.read(n.decode("ascii"))
            if not data:
                continue
            k = data[:3].decode("latin-1")
            hist[k] = hist.get(k, 0) + 1
        top = " ".join("%s=%d" % (k, hist[k]) for k in sorted(hist, key=lambda x: -hist[x])[:12])
        A("[%s] 抽样 %d 个，头 3 字节直方图: %s" % (fn, len(probe), top))
    A("")

    A("== 断言 ==")
    ok = True
    checks = []
    checks.append(("war3.mpq 哈希过基线", war3_sha == WAR3_MPQ_SHA256))
    for label, v in checks:
        A("PASS %s" % label if v else "FAIL %s" % label)
        ok = ok and v
    A("")
    A("总结: total_hits=%d vnames=%d" % (total_hits, len(vnames)))

    with open(out_txt, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    h = hashlib.sha256(open(out_txt, "rb").read()).hexdigest()
    print("summary written: %s" % out_txt)
    print("sha256: %s" % h)
    print("asserts ok" if ok else "ASSERT FAIL")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
