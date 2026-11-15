# -*- coding: utf-8 -*-
"""E-0235 MDL 内层读体+装载链探针（probe_e0235_reader_face.py）v1

输入：evidence/raw/ 两份本批原始输出（e235q-mdl-readers 18 体 / e235r-mdl-readers2 14 体）。
输出：evidence/summaries/e0235-reader-face.txt（确定性，双跑同哈希）。
断言：gen-object 核布局/键轨道模板三态/九节尾字段序/装载链分派与扩展名改写/
id 表登记域/未知子块跳段语义——失败即非零退出。
控制台打印一律 ASCII（GBK 纪律）。
"""
import json
import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.normpath(os.path.join(HERE, "..", "raw"))
OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0235-reader-face.txt"))

FILES = {
    "q": "out-20261115105056-e235q-mdl-readers-adbi.json",
    "r": "out-20261115105436-e235r-mdl-readers2-6hip.json",
}
SUBJECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

PASS = []
FAIL = []


def check(name, cond):
    (PASS if cond else FAIL).append(name)


def load_pseudocode(key):
    d = json.load(open(os.path.join(RAW, FILES[key]), encoding="utf-8"))
    bodies = {}
    subject_ok = False
    for r in d["results"]:
        j = json.loads(r["result"]["content"][0]["text"])
        if "result" in j and "sha256" in j["result"]:
            subject_ok = j["result"]["sha256"] == SUBJECT_SHA
            continue
        nr = j.get("normalized_result")
        if nr is None:
            continue
        for it in nr["items"]:
            bodies[it["address"]] = it.get("pseudocode") or ""
    return bodies, subject_ok


def main():
    q, q_subj = load_pseudocode("q")
    r, r_subj = load_pseudocode("r")
    lines = []
    A = lines.append

    check("q subject sha == baseline", q_subj)
    check("r subject sha == baseline", r_subj)

    # ---- gen-object core (FUN_6f81d7b0) ----
    g = q.get("0x6f81d7b0", "")
    check("gen fixed header 0x60 counter", "0x60 < uVar2" in g and "(int)param_1 + 4" in g)
    check("gen name string 0x50", "FUN_6f8ae9d0(in_ECX,0x50)" in g)
    check("gen object/parent/flags ids +0x50/+0x54/+0x58",
          "(in_ECX + 0x50) = uVar3" in g and "(in_ECX + 0x54) = uVar3" in g
          and "(in_ECX + 0x58) = uVar3" in g)
    check("gen KGSC->6f81bc30", "0x4353474b" in g and "FUN_6f81bc30(&param_1)" in g)
    check("gen KGTR->6f81bd40", "0x5254474b" in g and "FUN_6f81bd40(&param_1)" in g)
    check("gen KGRT->6f81bb20", "0x5452474b" in g and "FUN_6f81bb20(&param_1)" in g)
    check("gen unknown -> 6f81e7f0", "FUN_6f81e7f0()" in g)
    check("gen error strings", "Could not read scale keys in gen object" in g
          and "Could not read rot keys in gen object" in g
          and "Genobject keys" in g)

    # ---- key-track template trio ----
    for addr, name, dim, sizes, stride in [
        ("0x6f81bb20", "KGRT rot", 4, (0x14, 0x34), 0xD),
        ("0x6f81bc30", "KGSC scale", 3, (0x10, 0x28), 10),
        ("0x6f81bd40", "KGTR trans", 3, (0x10, 0x28), 10),
    ]:
        b = q.get(addr, "")
        check("%s count/lineType/globalSeqId" % name,
              "(in_ECX + 0x10) = uVar3" in b and "(in_ECX + 0x14) = uVar3" in b)
        check("%s dim %d values" % (name, dim),
              ("FUN_6f81d760(%d,param_1)" % dim) in b)
        check("%s sizes %s" % (name, sizes),
              ("iVar5 = 0x%x;" % sizes[0]) in b and ("iVar5 = 0x%x;" % sizes[1]) in b)
        check("%s stride %s dwords" % (name, stride),
              ("puVar6 = puVar6 + 0x%x;" % stride) in b
              or ("puVar6 = puVar6 + %d;" % stride) in b)

    # ---- node tails ----
    lite = q.get("0x6f831740", "")
    check("LITE version gate 699", "699 < param_3" in lite)
    check("LITE KLAI/KLBI intensity->fd50", "0x49414c4b" in lite and "0x49424c4b" in lite)
    check("LITE KLAC/KLBC color->ab80", "0x43414c4b" in lite and "0x43424c4b" in lite)
    check("LITE KLAE/KLAS atten->fc40", "0x45414c4b" in lite and "0x53414c4b" in lite)
    check("LITE KLAV visibility->6dc0", "0x56414c4b" in lite and "FUN_6f826dc0(&local_8)" in lite)

    ribb = q.get("0x6f83b440", "")
    check("RIBB KRHA/KRHB/KRAL float keys", "0x4148524b" in ribb and "0x4248524b" in ribb
          and "0x4c41524b" in ribb)
    check("RIBB KRCO color keys", "0x4f43524b" in ribb)
    check("RIBB KRTX texslot keys", "0x5854524b" in ribb and "FUN_6f83a360(&local_8)" in ribb)

    pre2 = q.get("0x6f836840", "")
    check("PRE2 KP2E/KP2L/KP2G float keys", "0x4532504b" in pre2 and "0x4c32504b" in pre2
          and "0x4732504b" in pre2)
    check("PRE2 byte reader 6f8ae860", "FUN_6f8ae860()" in pre2)

    geoa = q.get("0x6f82bd70", "")
    check("GEOA no gen-object (direct tail)", "FUN_6f81d7b0" not in geoa)
    check("GEOA KGAC/KGAO", "0x4341474b" in geoa and "0x4f41474b" in geoa)

    atch = q.get("0x6f832ad0", "")
    check("ATCH gen + path 0x104 + KATV", "FUN_6f8ae9d0(in_EDX + 0xa4,0x104)" in atch
          and "0x5654414b" in atch)

    prem = q.get("0x6f834630", "")
    check("PREM gen + path 0x104 + KPE family", "FUN_6f8ae9d0(in_EDX + 0x114,0x104)" in prem
          and "0x4545504b" in prem and "0x4c45504b" in prem)

    mtls = q.get("0x6f828d40", "")
    check("MTLS LYRS sub-block", "0x5359414c" in mtls)
    check("MTLS layer stride 0x48", "* 0x48" in mtls)
    check("MTLS layer default 2/1.0f", "puVar6[0xf] = 2" in mtls and "puVar6[0x11] = 0x3f800000" in mtls)

    geos = q.get("0x6f82dc70", "")
    check("GEOS array-family + fixed tail", "FUN_6f82de30(param_1,&local_8)" in geos
          and "FUN_6f82bd00(&local_8)" in geos and "FUN_6f82be60" in geos)

    cams = q.get("0x6f837b10", "")
    check("CAMS name 0x50 + vec3/3f/vec3 tail", "FUN_6f8ae9d0(in_EDX,0x50)" in cams
          and "FUN_6f8ae940(in_EDX + 0x50,3)" in cams and "FUN_6f8ae940(in_EDX + 0x98,3)" in cams)
    check("CAMS KCTR/KTTR trans keys", "0x5254434b" in cams and "0x5254544b" in cams)
    check("CAMS KCRL roll / KCSV visibility", "0x4c52434b" in cams and "0x5356434b" in cams)

    kevt = q.get("0x6f838740", "")
    check("KEVT frames-only (no lineType values)",
          "(in_ECX + 0x14) = uVar2" in kevt and "FUN_6f81d760" not in kevt)

    ksek = q.get("0x6f83c930", "")
    check("KSEK int value dim via 6f81d9a0", "FUN_6f81d9a0(1,param_1)" in ksek)

    # ---- misc / loader chain ----
    skip = q.get("0x6f81e7f0", "")
    check("unknown-skip: read len, skip len-4 clamped",
          "iVar1 - 4U" in skip and "FUN_6f8ae880(uVar3)" in skip)

    idt = q.get("0x6f81d900", "")
    check("id-table: cap/count/array +0x2504/+0x2508/+0x250c",
          "0x2504" in idt and "0x2508" in idt and "0x250c" in idt)
    check("id-table entry = index|typeId", "param_1 | param_2" in idt)

    loader = q.get("0x6f81ab30", "")
    check("loader dispatch: binary 6f819a80 / text 6f81ad30",
          "FUN_6f819a80(param_1,param_2)" in loader and "FUN_6f81ad30(param_2)" in loader)
    check("loader .mdl rewrite writes 0x78 'x'", "= 0x78" in loader)
    check("loader ext probe 6f819e50", "FUN_6f819e50" in loader)

    # ---- batch r ----
    layer = r.get("0x6f828c60", "")
    check("layer KMTA/KMTF sub-blocks", "0x41544d4b" in layer and "0x46544d4b" in layer)
    check("layer error TexLayer", "TexLayer" in layer)

    arr = r.get("0x6f82de30", "")
    check("geoset array table @0x6fb77fc8 8 entries",
          ("0x6fb77fc8" in arr or "6fb77fc8" in arr) and "iVar4 = 8" in arr)
    check("array family five readers",
          "FUN_6f82dbf0" in arr and "FUN_6f82bff0" in arr and "FUN_6f82aa30" in arr
          and "FUN_6f82a980" in arr and "FUN_6f82a8d0" in arr)

    grp = r.get("0x6f82bd00", "")
    check("geoset groups stride 0x1c (f32+vec3+vec3)",
          "iVar2 = iVar2 + 0x1c" in grp)

    uvas = r.get("0x6f82be60", "")
    check("UVAS tag + row reader 6f82b7f0", "0x53415655" in uvas and "FUN_6f82b7f0(param_2)" in uvas)
    check("UVAS shrink RTTI C2Vector anchor", "AVC2Vector_NTempest" in uvas)

    for addr, name in [("0x6f81d760", "float primitive"), ("0x6f81d9a0", "int primitive")]:
        b = r.get(addr, "")
        check("%s dim loop" % name, "param_1 * 4" in b and "param_1 = param_1 + -1" in b)

    for addr, name, dim in [
        ("0x6f82ab80", "color keys", 3), ("0x6f833320", "float keys", 1),
        ("0x6f826dc0", "visibility keys", 1), ("0x6f83a360", "texslot keys", 1),
        ("0x6f82fc40", "atten keys", 1), ("0x6f82fd50", "intensity keys", 1),
    ]:
        b = r.get(addr, "")
        check("%s same track template dim %d" % (name, dim),
              ("FUN_6f81d760(%d,param_1)" % dim) in b or ("FUN_6f81d9a0(%d,param_1)" % dim) in b)

    text = r.get("0x6f81ad30", "")
    check("text loader loop line/statement pair",
          "FUN_6f81f010" in text and "FUN_6f81b050" in text)
    check("text loader finalize 6f81dd60", "FUN_6f81dd60()" in text)

    disc = r.get("0x6f819e50", "")
    check("ext probe: MD case-insens (.&0xdf), L->0, X->1, else 2",
          "0xdf" in disc and "== 0x4c" in disc and "== 0x4d" in disc
          and "== 0x58" in disc and "return 2" in disc)

    # ---- summary ----
    A("E-0235 MDL reader-face probe v1 (deterministic)")
    A("subject: Game.dll sha256=%s" % SUBJECT_SHA)
    A("raw q=%s" % FILES["q"])
    A("raw r=%s" % FILES["r"])
    A("")
    A("gen-object core 0x6f81d7b0: [len u32][name 0x50][objId][parentId][flags]")
    A("  + KGSC/KGTR/KGRT sub-blocks; fixed header 0x60; overrun err 'Genobject keys'")
    A("key-track template: [count][lineType][globalSeqId] frames={time,dim*float[,2*tan]}")
    A("  KGRT dim4 size 0x14/0x34 stride 0xd; KGSC/KGTR dim3 0x10/0x28 stride 10")
    A("node tails: LITE(v>699 ambient gate)/RIBB/PRE2(byte reads)/GEOA(no gen)/ATCH/PREM")
    A("MTLS: [size u32][renderflags u32][LYRS{count, layers 0x48 stride}]")
    A("GEOS: arrays via table@0x6fb77fc8 + fixed tail + groups 0x1c + UVAS rows")
    A("CAMS: name 0x50 + pos vec3 + 3f + target vec3 + KCTR/KTTR/KCRL/KCSV")
    A("KEVT: frames-only track; KSEK: int-value track; specialized dim1/dim3 family")
    A("loader 6f81ab30: ext probe 6f819e50 (.mdl->0/.mdx->1/other->2);")
    A("  .mdl tail rewrite 'x' -> open .mdx, fallback restore+reopen; 1=binary 0=text")
    A("text path 6f81ad30: line fetch 6f81f010 + statement 6f81b050 loop + finalize")
    A("unknown sub-block skip 6f81e7f0: read len, advance len-4 clamped")
    A("id-table 6f81d900: entries index|typeId @ model+0x250c, count +0x2508 cap +0x2504")
    A("")
    A("asserts: PASS %d / FAIL %d" % (len(PASS), len(FAIL)))
    if FAIL:
        A("FAILED:")
        for f in FAIL:
            A("  - %s" % f)
    text_out = "\n".join(lines) + "\n"
    open(OUT, "w", encoding="utf-8", newline="\n").write(text_out)
    print("PASS %d FAIL %d sha256=%s" % (
        len(PASS), len(FAIL), hashlib.sha256(text_out.encode("utf-8")).hexdigest()))
    return 1 if FAIL else 0


if __name__ == "__main__":
    sys.exit(main())
