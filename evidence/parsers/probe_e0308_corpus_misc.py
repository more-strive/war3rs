# probe_e0308_corpus_misc.py v1 — PLAT-EV1 平台轨零桥语料探针（E-0308 增补；零 War3.exe、零 REA 桥、语料只读）
#
# 目标（任务书②；E-0308 HEROMISC-W2 裁决注记 W2-④）：把 W2 裁决窗的本地诊断读数按「探针＋摘要
# 双跑同哈希」口径登记入证据库，闭合沿留④「war3mapMisc.txt 作为独立文件存在于安装 MPQ 的
# 引擎可见性面」的语料半边：
#   A. 安装四档（生效覆盖序 War3Patch(8)>War3xLocal(3)>War3x(1)>war3(0)，E-0003/E-0044）：
#      按名哈希查 war3campaignMisc.txt / war3mapMisc.txt（MISSING=哈希未命中；ENTRY-HIT=命中但本读体
#      不解码）＋ (listfile) 全名目扫（大小写不敏感子串 war3mapmisc/war3campaignmisc，覆盖任意路径变体）。
#      E-0130 已证四档无名存量恰各 2 块=(listfile)/(attributes)，故「哈希未命中∧listfile 零名目」
#      ＝该档不存在该名（双通道负结论）。
#   B. E-0130 覆盖序清单对账：清单（evidence/summaries/e0130-mpq-effective.txt，union 17493 名）内
#      两目标名零行；清单各档 sha256 行与实算对拍；Units\MiscGame.txt 胜出行对拍（正控）。
#   C. 战役图容器聚合（Maps\Campaign\）：档内图容器逐个开内 MPQ 查两名；war3mapMisc.txt 命中者
#      登记 size/sha256/载荷首 256B（+4 地图域真档样本=W2-⑤ 交后续写码窗）。
#   D. DemoCampaign.w3n（War3x.mpq 档内唯一 .w3n）内档字典查两名＋war3campaign.w3f 正控。
#   E. 磁盘 DotA v6.83d.w3x 容器查两名。
# 机制面（可见性=引擎可达性）登记见 E-0039 增补（probe_e0039_cmdline_472.py §E：FUN_6f048c10 未命中支
# Storm!279 archive=NULL 全链检索），本探针只证语料半边。
# 档读取器 = evidence/parsers/probe_e0130_mpq_effective.Arch（E-0130 独立第二实现，零桥）。
# 提取切片落仓外 %TEMP%\plat_ev1_corpus\（游戏资产不入库）。
# 用法: python -I probe_e0308_corpus_misc.py
# 输出确定性（固定名表+全表排序，无时间戳；双跑同 sha256）。

import hashlib
import os
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0130_mpq_effective import Arch, FLAG_EXISTS  # noqa: E402

REPO = os.path.dirname(os.path.dirname(HERE))
CORPUS = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
MANIFEST = os.path.join(REPO, "evidence", "summaries", "e0130-mpq-effective.txt")
DOTA = os.path.join(REPO, "testdata", "DotA v6.83d.w3x")

CHAIN = [("War3Patch.mpq", 8), ("War3xLocal.mpq", 3), ("War3x.mpq", 1), ("war3.mpq", 0)]
ARCH_SHA = {
    "War3Patch.mpq": "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f",
    "War3xLocal.mpq": "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e",
    "War3x.mpq": "511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da",
    "war3.mpq": "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c",
}
TARGETS = [b"war3campaignMisc.txt", b"war3mapMisc.txt"]
STEMS = ["war3mapmisc", "war3campaignmisc"]
MISCGAME = b"Units\\MiscGame.txt"
MISCGAME_SHA = "2228cf869991d6ec5133e6115c3457903c2f0da9f0d70acc3d2518fe91e5f5bf"
W3N_DICT = [
    b"(listfile)", b"(attributes)", b"(signature)",
    b"war3campaign.w3f", b"war3campaign.wts", b"war3campaignSkin.txt",
    b"war3campaignMisc.txt", b"war3campaignImported\\*",
    b"war3map.w3i", b"war3mapMisc.txt", b"war3map.j", b"war3mapSkin.txt",
    b"war3map.w3e", b"war3map.doo", b"war3mapUnits.doo", b"war3map.shd", b"war3mapMap.blp",
]
# E-0308 W2 裁决注记附带读数钉值（+4 地图域真档样本）
MAP_PINS = {
    (72, "4f5b191bae43c21ae215e3fd34ae65bc9f32d65c100c90fd8e9f253762ec7cbf"): 10,
    (72, "4824aa689e3ebdfd07c5aaca13fa73108f71e55a5e8a46a99929dd50350d9057"): 1,
    (92, "fe8d9c43f050415ef36f28b9b7c417dea60be6724a3b45e6fb747edeb41ce124"): 1,
}
CAMPAIGN_COUNTS = {"War3Patch.mpq": 56, "war3.mpq": 44}
DOTA_SHA = "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
DOTA_MISC_SHA = "75d1a959a5ca1469df1531eb3837f1b5abc61f2fb031bcc4d61d7a3068a55ab8"
W3N_SHA = "c37e59f3bdf821e47e3337708a8f1afa2547bc24d959fdbd6ecf235a8afa976b"
W3F_SHA = "1c4f7e7024e3461fa46428cb9e281036ba23c789a91a065a13fd6dad22367727"


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def read_listfile(arc):
    data, err = arc.read_file(b"(listfile)")
    if data is None:
        return None, err
    names = []
    for raw in data.replace(b"\r\n", b"\n").split(b"\n"):
        n = raw.strip(b"\x00 \t\r")
        if n:
            names.append(n.decode("latin-1"))
    return names, None


def lookup(arc, name):
    """(state, size, sha256|err)：state ∈ {PRESENT, ENTRY-HIT, MISSING}。"""
    if arc.find_neutral(name) is None:
        return ("MISSING", None, None)
    data, err = arc.read_file(name)
    if data is None:
        return ("ENTRY-HIT", None, err)
    return ("PRESENT", len(data), sha256_bytes(data))


def fmt(res):
    state, size, extra = res
    if state == "PRESENT":
        return "PRESENT size=%d sha256=%s" % (size, extra)
    if state == "ENTRY-HIT":
        return "ENTRY-HIT（哈希命中、本读体不解码：%s）" % extra
    return "MISSING（哈希未命中）"


def open_inner(blob, tag, tmp):
    mpq_off = blob.find(b"MPQ\x1a")
    if mpq_off < 0:
        return None, mpq_off
    sliced = os.path.join(tmp, "c__%s.mpq" % tag)
    with open(sliced, "wb") as f:
        f.write(blob[mpq_off:])
    return Arch("inner-" + tag, 0, sliced), mpq_off


def exists_count(arc):
    return sum(1 for (_o, _d, _r, fl) in arc.blocks if fl & FLAG_EXISTS)


def main():
    out = []
    A = out.append
    A("PLAT-EV1 ② 安装 MPQ 语料面探针（probe_e0308_corpus_misc.py v1；E-0308 增补；零桥纯文件解析、语料只读）")
    A("语料根：testdata/WarcraftIIIFrozenThrone（生效覆盖序 War3Patch.mpq(8) > War3xLocal.mpq(3) > War3x.mpq(1) > war3.mpq(0)）")
    A("读体：probe_e0130_mpq_effective.Arch（E-0130 独立第二实现）；负结论双通道=按名哈希查＋(listfile) 全名目扫")
    A("（E-0130 已证四档无名存量恰各 2 块=(listfile)/(attributes)，哈希未命中∧listfile 零名目=该档不存在该名）")
    A("")
    checks = []

    def ck(name, cond, detail=""):
        checks.append((name, bool(cond)))
        A("[自检] %s = %s%s" % (name, "PASS" if cond else "FAIL", ("；" + detail) if detail else ""))

    tmp = os.path.join(tempfile.gettempdir(), "plat_ev1_corpus")
    os.makedirs(tmp, exist_ok=True)

    outer = {}
    A("== A. 安装四档：按名哈希查＋listfile 名目扫 ==")
    for label, key in CHAIN:
        arc = Arch(label, key, os.path.join(CORPUS, label))
        ck("A.%s sha256" % label, arc.sha256 == ARCH_SHA[label], arc.sha256)
        A("## 档 %s（key=%d）sha256=%s block=%d exists=%d" % (label, key, arc.sha256, arc.block_count, exists_count(arc)))
        for name in TARGETS:
            r = lookup(arc, name)
            A("  按名查 %-24s %s" % (name.decode(), fmt(r)))
        ck("A.%s 两目标名均 MISSING" % label,
           all(lookup(arc, n)[0] == "MISSING" for n in TARGETS))
        names, err = read_listfile(arc)
        if names is None:
            A("  (listfile) 读取失败：%s" % err)
            outer[label] = (arc, [], [])
            continue
        stem_hits = sorted(n for n in names if any(s in n.lower() for s in STEMS))
        A("  listfile 条目=%d；名目扫（war3mapmisc/war3campaignmisc 子串，大小写不敏感）命中=%d" % (len(names), len(stem_hits)))
        for n in stem_hits:
            A("    名目 %s" % n)
        ck("A.%s listfile 名目扫零命中" % label, not stem_hits)
        w3n = sorted(n for n in names if n.lower().endswith(".w3n"))
        maps_camp = sorted(n for n in names if n.lower().startswith("maps\\campaign\\"))
        A("  .w3n=%d；Maps\\Campaign\\=%d" % (len(w3n), len(maps_camp)))
        outer[label] = (arc, w3n, maps_camp)
        # 正控：Units\MiscGame.txt（哈希通道活证）
        r = lookup(arc, MISCGAME)
        A("  正控 Units\\MiscGame.txt %s" % fmt(r))
        if label == "War3Patch.mpq":
            ck("A.MiscGame 正控 War3Patch PRESENT 6145B",
               r[0] == "PRESENT" and r[1] == 6145 and r[2] == MISCGAME_SHA, "")
        elif label == "War3xLocal.mpq":
            ck("A.MiscGame 正控 War3xLocal ENTRY-HIT（explode，被键 8 覆盖）", r[0] == "ENTRY-HIT", str(r[2]))
    A("")

    A("== B. E-0130 覆盖序清单对账 ==")
    man = open(MANIFEST, encoding="utf-8").read()
    man_hits = sorted(set(l for l in man.splitlines() if any(s in l.lower() for s in STEMS)))
    A("清单 %s：名目行（war3mapmisc/war3campaignmisc 子串）命中=%d" % (os.path.relpath(MANIFEST, REPO), len(man_hits)))
    for l in man_hits:
        A("  %s" % l)
    ck("B.清单两目标名零行", not man_hits)
    union_lines = [l.strip() for l in man.splitlines() if "union" in l and "17493" in l]
    A("  union 锚行：%s" % ("；".join(union_lines) if union_lines else "(未找到)"))
    ck("B.清单 union=17493 锚在档", bool(union_lines))
    row = [l for l in man.splitlines() if l.startswith("Units\\MiscGame.txt|")]
    A("  MiscGame 胜出行：%s" % (row[0] if row else "(未找到)"))
    ck("B.清单 MiscGame 胜出行对拍", bool(row) and row[0] == "Units\\MiscGame.txt|War3Patch.mpq|exact|0x0|6145|" + MISCGAME_SHA, "")
    A("")

    A("== C. 战役图容器聚合（Maps\\Campaign\\ 档内图，逐个开内 MPQ） ==")
    payloads = {}
    for label, key in CHAIN:
        arc, _w3ns, maps_camp = outer[label]
        if label in CAMPAIGN_COUNTS:
            ck("C.%s Maps\\Campaign\\ 容器数=%d" % (label, CAMPAIGN_COUNTS[label]),
               len(maps_camp) == CAMPAIGN_COUNTS[label], "实数=%d" % len(maps_camp))
        agg = {"MISSING": 0, "ENTRY-HIT": 0, "PRESENT": 0}
        agg_c = {"MISSING": 0, "ENTRY-HIT": 0, "PRESENT": 0}
        for inner in maps_camp:
            blob, err = arc.read_file(inner.encode("latin-1"))
            if blob is None:
                A("容器 %s :: %s 读取失败：%s" % (label, inner, err))
                continue
            carc, _off = open_inner(blob, "map", tmp)
            if carc is None:
                A("容器 %s :: %s 无 MPQ 魔法" % (label, inner))
                continue
            rc = lookup(carc, b"war3campaignMisc.txt")
            rm = lookup(carc, b"war3mapMisc.txt")
            agg_c[rc[0]] += 1
            agg[rm[0]] += 1
            if rm[0] == "PRESENT":
                data, _ = carc.read_file(b"war3mapMisc.txt")
                payloads.setdefault((rm[1], rm[2]), []).append("%s::%s" % (label, inner))
            if rc[0] != "MISSING" or rm[0] == "PRESENT":
                A("容器 %s :: %s size=%d sha256=%s" % (label, inner, len(blob), sha256_bytes(blob)))
                A("   war3campaignMisc.txt %s" % fmt(rc))
                A("   war3mapMisc.txt %s" % fmt(rm))
            carc.close()
        A("## 战役图聚合 %s：Maps\\Campaign\\ 容器=%d；war3campaignMisc.txt MISSING/ENTRY-HIT/PRESENT=%d/%d/%d；"
          "war3mapMisc.txt=%d/%d/%d" % (label, len(maps_camp), agg_c["MISSING"], agg_c["ENTRY-HIT"], agg_c["PRESENT"],
                                        agg["MISSING"], agg["ENTRY-HIT"], agg["PRESENT"]))
        ck("C.%s war3campaignMisc 全 MISSING" % label, agg_c["PRESENT"] == 0 and agg_c["ENTRY-HIT"] == 0)
    dist = {}
    for (size, sha), owners in payloads.items():
        dist[(size, sha)] = len(owners)
    A("war3mapMisc.txt 命中分布：%s" % "; ".join("%dB/%s…×%d" % (k[0], k[1][:8], v) for k, v in sorted(dist.items())))
    ck("C.命中分布对拍 W2 钉值", dist == MAP_PINS, "")
    A("")
    A("## 命中的 war3mapMisc.txt 载荷（文本登记，≤256B；+4 地图域真档样本=W2-⑤）")
    for (size, sha), owners in sorted(payloads.items(), key=lambda kv: (kv[0][0], kv[0][1])):
        text = None
        for label, key in CHAIN:
            arc, _w, maps_camp = outer[label]
            for inner in maps_camp:
                if ("%s::%s" % (label, inner)) in owners:
                    blob, _ = arc.read_file(inner.encode("latin-1"))
                    carc, _off = open_inner(blob, "map", tmp)
                    data, _ = carc.read_file(b"war3mapMisc.txt")
                    carc.close()
                    text = data[:256].decode("latin-1")
                    break
            if text is not None:
                break
        A("  size=%d sha256=%s owners=%d" % (size, sha, len(owners)))
        for line in (text or "").splitlines():
            A("    | %s" % line)
    A("")

    A("== D. DemoCampaign.w3n（War3x.mpq 档内唯一 .w3n）内档 ==")
    arc = outer["War3x.mpq"][0]
    blob, err = arc.read_file(b"DemoCampaign.w3n")
    ck("D.DemoCampaign.w3n 可读", blob is not None, str(err))
    if blob is not None:
        ck("D.DemoCampaign.w3n sha256", sha256_bytes(blob) == W3N_SHA, "%d B" % len(blob))
        carc, off = open_inner(blob, "w3n", tmp)
        kind = "HM3W" if blob[:4] == b"HM3W" else repr(blob[:4])
        A("容器 DemoCampaign.w3n size=%d sha256=%s 头=%s MPQ@0x%x" % (len(blob), sha256_bytes(blob), kind, off))
        lf, _ = read_listfile(carc)
        A("  hash_slots=%d block=%d exists=%d listfile=%s" % (
            carc.hash_size, carc.block_count, exists_count(carc), "MISSING" if lf is None else str(len(lf))))
        for name in W3N_DICT:
            r = lookup(carc, name)
            A("  字典 %-26s %s" % (name.decode(), fmt(r)))
        ck("D.两目标名 MISSING",
           lookup(carc, b"war3campaignMisc.txt")[0] == "MISSING" and lookup(carc, b"war3mapMisc.txt")[0] == "MISSING")
        rf = lookup(carc, b"war3campaign.w3f")
        ck("D.正控 war3campaign.w3f PRESENT 303B", rf[0] == "PRESENT" and rf[1] == 303 and rf[2] == W3F_SHA, "")
        carc.close()
    A("")

    A("== E. 磁盘 DotA v6.83d.w3x ==")
    ck("E.DotA 在盘", os.path.exists(DOTA))
    if os.path.exists(DOTA):
        with open(DOTA, "rb") as f:
            blob = f.read()
        ck("E.DotA sha256", sha256_bytes(blob) == DOTA_SHA, "%d B" % len(blob))
        carc, off = open_inner(blob, "dota", tmp)
        A("磁盘 DotA v6.83d.w3x size=%d sha256=%s 头=%s MPQ@0x%x" % (len(blob), sha256_bytes(blob), repr(blob[:4]), off))
        for name in TARGETS:
            r = lookup(carc, name)
            A("  按名查 %-24s %s" % (name.decode(), fmt(r)))
        rm = lookup(carc, b"war3mapMisc.txt")
        ck("E.DotA war3mapMisc PRESENT 1758B", rm[0] == "PRESENT" and rm[1] == 1758 and rm[2] == DOTA_MISC_SHA, "")
        ck("E.DotA war3campaignMisc MISSING", lookup(carc, b"war3campaignMisc.txt")[0] == "MISSING")
        carc.close()
    A("")

    A("== F. 结论（登记面） ==")
    A("沿留④语料半边定谳（带界负结论）：war3mapMisc.txt/war3campaignMisc.txt 作为独立文件在安装四档内")
    A("零样本——三通道一致：①按名哈希查全 MISSING（哈希表覆盖全部条目，含 listfile 缺名者）；")
    A("②(listfile) 全名目扫零命中（任意路径变体）；③E-0130 覆盖序清单（union 17493 名+无名存量恰各 2 块）零行。")
    A("引擎可见性机制面（若存在即可达）：FUN_6f02a5a0/FUN_6f6d7d60→FUN_6f18b1d0(doc,path,0)→FUN_6f048c10")
    A("→FileCache 未命中→Storm!279 archive=NULL 全链检索（E-0232 事实⑪）——见 E-0039 增补 §E（PLAT-EV1 ①）。")
    A("+4 地图域真档样本（战役图容器内 war3mapMisc.txt）与 W2 裁决注记读数逐值对合（C 自检）；")
    A("war3campaignMisc.txt 语料零样本（+8 域对语料内一切对局恒空）维持 W2 裁决。")
    A("")

    bad = [n for n, ok in checks if not ok]
    A("== 自检汇总 ==")
    A("checks=%d pass=%d fail=%d" % (len(checks), len(checks) - len(bad), len(bad)))
    if bad:
        A("FAIL: " + ", ".join(bad))
        sys.stdout.write("\n".join(out) + "\n")
        sys.stdout.write("SUMMARY_SHA256=FAIL\n")
        return 1
    text = "\n".join(out) + "\n"
    sys.stdout.buffer.write(text.encode("utf-8"))
    sys.stdout.buffer.write(b"SUMMARY_SHA256=" + hashlib.sha256(text.encode("utf-8")).hexdigest().encode("ascii") + b"\n")
    return 0


if __name__ == "__main__":
    import io
    sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace", newline="\n")
    sys.exit(main())
