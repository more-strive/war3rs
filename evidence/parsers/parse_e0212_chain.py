# parse_e0212_chain.py v2 — E-0212 装载链/串面摘要生成器（零桥机械提取，raw 为准）
#
# v1：raw a..i 九份；v2 增补 raw j（chainup2：FUN_6f2d7c70/FUN_6f2848d0 体+启动族 callers）。
# 输入：evidence/raw/out-20261112*-e0212{a..j}-*.json（10 份）
# 输出：evidence/summaries/e0212-loadchain.txt（确定性；双跑同哈希）
# 内容：①war3map 串普查全表 ②串→xref 站→containing procedure 归属表 ③callers/callees 图
#       ④关键体伪码全文/摘录（小体全文，大体头段；raw 为完整权威）
# 用法: python -I parse_e0212_chain.py

import json
import os
import hashlib

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.normpath(os.path.join(HERE, "..", "raw"))
DST = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0212-loadchain.txt"))

RAWS = [
    ("a-loadchain-strings", "out-20261112080219-e0212a-loadchain-strings-ndke.json"),
    ("b-xrefs-consumers", "out-20261112081123-e0212b-xrefs-consumers-9254.json"),
    ("c-consumers", "out-20261112081450-e0212c-consumers-v30q.json"),
    ("d-batch1", "out-20261112081645-e0212d-batch1-h04k.json"),
    ("e-batch2", "out-20261112082014-e0212e-batch2-5jec.json"),
    ("f-mapopen", "out-20261112082435-e0212f-mapopen-6amq.json"),
    ("g-fmt", "out-20261112082436-e0212g-fmt-ynpf.json"),
    ("h-walkers", "out-20261112083348-e0212h-walkers-47qo.json"),
    ("i-chainup", "out-20261112083545-e0212i-chainup-0a5k.json"),
    ("j-chainup2", "out-20261112090953-e0212j-chainup2-gskv.json"),
]


def sha256_file(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def loadnr(p):
    d = json.load(open(p, "rb"))
    for e in d["results"]:
        text = e["result"]["content"][0]["text"]
        try:
            nr = json.loads(text).get("normalized_result")
        except Exception:
            nr = None
        yield e["call"], nr


def main():
    out = []
    A = out.append
    A("E-0212 装载链与 war3map.* 串面摘要（parse_e0212_chain.py v1，9 raw 机械提取；raw 为权威）")
    A("目标 Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
    A("")
    A("== raw 血缘 ==")
    for tag, fn in RAWS:
        p = os.path.join(RAW, fn)
        A("  %s  %s  sha256=%s" % (tag, fn, sha256_file(p)))
    A("")

    data = {}
    for tag, fn in RAWS:
        data[tag] = list(loadnr(os.path.join(RAW, fn)))

    # ---- ① 串普查（raw a） ----
    A("== ① search_strings 串普查（raw a；Ghidra 串清单） ==")
    for call, nr in data["a-loadchain-strings"]:
        if call["tool"] != "search_strings":
            continue
        pat = call["args"]["pattern"]
        A("  pattern=%r 命中=%d" % (pat, len(nr or [])))
        for row in nr or []:
            A("    %s %r" % (row.get("address"), row.get("value")))
    A("  附（零桥字节扫描，probe_e0212_mapscan.py）：Game.dll .rdata 扩展名表簇与派生名，见 §② 表前注。")
    A("")

    # ---- ② xref→归属（raw b+c） ----
    A("== ② 串/表→xref 站→containing procedure（raw b xrefs + raw c resolve） ==")
    resolve = {}
    for call, nr in data["c-consumers"]:
        if call["tool"] == "resolve_containing_procedure" and nr:
            q = nr.get("query_address")
            pr = nr.get("procedure") or {}
            resolve[q] = (pr.get("name"), pr.get("address"))
    for call, nr in data["b-xrefs-consumers"]:
        if call["tool"] != "xrefs":
            continue
        addr = call["args"]["address"]
        rows = nr or []
        A("  xrefs %s → %d 站" % (addr, len(rows)))
        for r in rows:
            fn, fa = resolve.get(r, ("<未解析>", "-"))
            A("    %s  ∈ %s(%s)" % (r, fn, fa))
    A("")

    # ---- ③ callers/callees 图（raw a/d/e/f/h/i） ----
    A("== ③ callers/callees 图（多 raw 合并；procedure_callers/callees 原值） ==")
    for tag in ("a-loadchain-strings", "d-batch1", "e-batch2", "f-mapopen", "h-walkers", "i-chainup", "j-chainup2"):
        for call, nr in data[tag]:
            if call["tool"] in ("procedure_callers", "procedure_callees"):
                A("  [%s] %s %s → %s" % (tag, call["tool"], call["args"].get("procedure"), nr))
    A("")

    # ---- ④ 关键体伪码（raw d/e/f/g/h/i batch_decompile items） ----
    def dump_body(tag, want, mode="full"):
        for call, nr in data[tag]:
            if call["tool"] != "batch_decompile":
                continue
            for it in (nr or {}).get("items", []):
                addr = it["procedure"]["address"]
                if addr in want:
                    pc = it["pseudocode"] or ""
                    A("  ---- %s %s（%s，%d 字符） ----" % (addr, it["procedure"]["name"], mode, len(pc)))
                    if mode == "full":
                        A(pc.rstrip())
                    else:
                        n = {"head": 2600}.get(mode, 2600)
                        A(pc[:n].rstrip())
                        A("  …（截断，全文见 raw %s）" % tag)
                    A("")

    A("== ④ 关键体伪码（raw d/e/f/g/h/i；全文权威=对应 raw） ==")
    A("  [raw d] FUN_6f2876a0（-loadfile 地图支入口）/FUN_6f022420（war3campaign|war3map 前缀注册）/FUN_6f1c07e0（8 扩展编排 A）/FUN_6f1cce00（8 扩展编排 B）")
    dump_body("d-batch1", {"0x6f2876a0", "0x6f022420", "0x6f1c07e0", "0x6f1cce00"})
    A("  [raw e] FUN_6f1c0710（单扩展 rotate<<3 哈希 worker，全文）/FUN_6f1ccd70（单扩展 SHA-1 worker，全文）")
    dump_body("e-batch2", {"0x6f1c0710", "0x6f1ccd70"})
    A("  [raw e] FUN_6f287510（地图支真身编排，全文）")
    dump_body("e-batch2", {"0x6f287510"})
    A("  [raw f] FUN_6f6d7e70（war3map/war3campaign 串表装载+解析状态机，全文）/FUN_6f6f0e90（嵌套挂载 Storm268/291，全文）/FUN_6f6f0de0+FUN_6f6ec610（.w3i 走查壳，全文）/FUN_6f702cd0（.w3m/.w3x 尾缀判定，全文）")
    dump_body("f-mapopen", {"0x6f6d7e70", "0x6f6f0e90", "0x6f6f0de0", "0x6f6ec610", "0x6f702cd0"})
    A("  [raw f] FUN_6f6f1060（地图/战役 MPQ 开档-挂载-串表-w3i 编排，头段摘录）")
    dump_body("e-batch2", set(), "head")  # no-op 保护
    dump_body("f-mapopen", set(), "head")  # no-op 保护
    for call, nr in data["e-batch2"]:
        if call["tool"] == "batch_decompile":
            for it in (nr or {}).get("items", []):
                if it["procedure"]["address"] == "0x6f6f1060":
                    A("  ---- 0x6f6f1060 FUN_6f6f1060（头段摘录，%d 字符） ----" % len(it["pseudocode"]))
                    A(it["pseudocode"][:3300].rstrip())
                    A("  …（截断，全文见 raw e-batch2）")
                    A("")
    A("  [raw h] FUN_6f702d60（war3map.* 走查引擎 Storm288/289/279/281+WEUtilities.cpp:0x982，全文）/FUN_6f7032a0（变体）/FUN_6f709f70+FUN_6f707130（.w3i 回调）/FUN_6f22f710（剥扩展+附加串）/FUN_6f0222d0（CMiscCustom 皮肤域装载）")
    dump_body("h-walkers", {"0x6f702d60", "0x6f7032a0", "0x6f709f70", "0x6f707130", "0x6f22f710", "0x6f0222d0"})
    A("  [raw i] FUN_6f1c60a0（装载核：双校验+串表+common.j/blizzard.j+旗标折叠，全文）/FUN_6f2850c0（会话请求登记，全文）/FUN_6f743bf0（.w3e 回调，全文）")
    dump_body("i-chainup", {"0x6f1c60a0", "0x6f2850c0", "0x6f743bf0"})
    A("  [raw j] FUN_6f2d7c70（-loadfile 消费上游 wrapper，全文）/FUN_6f2848d0（游戏启动体：失败锚 289 缺档→vt+0xd4 支；成功支双校验→SetScreen→FUN_6f1c5bb0(&0x80000)，全文）")
    dump_body("j-chainup2", {"0x6f2d7c70", "0x6f2848d0"})
    A("  [raw i] FUN_6f708620（w3i 版本门构造器，头段摘录——版本门 0x19、字段流）")
    for call, nr in data["i-chainup"]:
        if call["tool"] == "batch_decompile":
            for it in (nr or {}).get("items", []):
                if it["procedure"]["address"] == "0x6f708620":
                    A("  ---- 0x6f708620 FUN_6f708620（头段摘录，%d 字符） ----" % len(it["pseudocode"]))
                    A(it["pseudocode"][:4800].rstrip())
                    A("  …（截断，全文见 raw i-chainup）")
                    A("")
    A("  [raw g] FUN_6f76e960（世界初始化：war3map+ext→地形走查→旗标→回调带，头段摘录）/FUN_6f6e90d0（Map.tga/Preview.tga 派生）")
    for call, nr in data["g-fmt"]:
        if call["tool"] == "batch_decompile":
            for it in (nr or {}).get("items", []):
                if it["procedure"]["address"] in ("0x6f76e960", "0x6f6e90d0"):
                    A("  ---- %s %s（头段摘录，%d 字符） ----" % (
                        it["procedure"]["address"], it["procedure"]["name"], len(it["pseudocode"])))
                    A(it["pseudocode"][:3000].rstrip())
                    A("  …（截断，全文见 raw g-fmt）")
                    A("")
    A("")

    text = "\n".join(out) + "\n"
    with open(DST, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("E-0212 chain 摘要完成: %s 行数=%d sha256=%s" % (
        DST, len(out), hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
