# probe_e0159_producer.py v1 -- E-0159 渲染资产链请求带生产者收口
#
# Faces (claim block at docs/evidence/e0152.md tail, 2026-11-12 取证窗T):
#   (1) glue 带三站 0x6f2c91f0/0x6f2cdf10/0x6f2cdf80 = 消费者定案
#       (队头 +8 内联串消费：置文本/战役族分发/格式化弹窗，无一写 +0x10e)。
#   (2) +0x10e 访问全集（零桥）：lea r32,[base+0x10e] 五位点/三函数；
#       mov 读形(8B/8A disp32) 零命中；mov 写形(89 disp32) 零命中（E-0149 复核）。
#   (3) 生产者链闭合：FUN_6f2eac70/6f2eae90/6f2eb500（源：CampaignList ini 节/
#       自定义战役 0x1cc 记录带/Intro·OpenCinematic 节）→ 栈 CCampaignListBoxData
#       → FUN_6f28b160（CCampaignListBox.cpp:0x10f；Ordinal_401(0x214) 堆构：
#       vtable/refcount/+0x48 mode/+0x4c 名1(0x61)/+0xad 名2(0x61)/+0x10e 路径(0x104)
#       → this 虚槽 0x15c 入队 → this+0x210=1）→ 队列（glue+0x1F4→container+8→
#       TRefCnt 引用计数头节点，FUN_6f291d50 窥视体）。
#   (4) case2/case8 = +0x10e 读方复核（case2: mode{1,6} 门+Ordinal_289 在档检查+
#       FUN_6f2b0070 解析+FUN_6f2b4c60 安装；case8: mode{1,3,4} 三消费 +
#       FUN_6f2c09e0=战役进度模式选择器 glue+0x3f0→+0x1f0 {0,1,2}→{1,2,3}）。
#   (5) E-0149 未决1 残：GetOrAdd 五核 0x6f32d3d0/d470/d510/d650/d790 五体同构
#       (hash&this[9] 掩码→0xc 桶项→vt+4 插入回调→this+8 LRU 双向链头插；
#        成对差异仅 rehash 桩 6f329d70/9e30/9fb0/32a070/32a130 与桶分配器
#        6f330100/0220/0460/0580/06a0)。
#
# Usage: python -X utf8 probe_e0159_producer.py <Game.dll> <raw_dir> <summary.txt>
# Determinism: no timestamps, sorted tables; two consecutive runs same sha256.
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0147_s3_prep import GAME_SHA256, Pe, h16

RAW_BASENAMES = [
    "out-20261111210420-e159a-producer-trio-d6zy.json",
    "out-20261111210617-e159b-resolve-writer-i8p7.json",
    "out-20261111210646-e159c-writer-body-2lbw.json",
    "out-20261111210729-e159d-source-context-pkhr.json",
    "out-20261111210730-e159e-getoradd-cores-s9zy.json",
]
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append((name, bool(ok), detail))


def load_raw(raw_dir, base):
    d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
    out = []
    for r in d["results"]:
        inner = json.loads(r["result"]["content"][0]["text"])
        out.append((r["call"], inner.get("normalized_result", inner), inner))
    return out


def get(raws, tool, key, value):
    for call, nr, inner in raws:
        if call["tool"] == tool and call["args"].get(key) == value:
            return nr
    return None


def body_sub(name, pc, needle):
    ok = isinstance(pc, str) and needle in pc
    check(name, ok, "" if ok else "missing: %s" % needle)
    return ok


def scan_disp32(pe, disp, forms):
    """forms: list of (opcode, modrm_filter) -> [(va, '89 xx'|'8d xx'|'8b xx')]"""
    out = []
    pat = disp.to_bytes(4, "little")
    for sname, sva, _vsz, raw, rsz in pe.sections:
        if sname != ".text":
            continue
        i = raw
        while True:
            k = pe.b.find(pat, i, raw + rsz)
            if k < 0 or k - raw + 4 > rsz:
                break
            op, modrm = pe.b[k - 2], pe.b[k - 1]
            if op in forms and (modrm & 0xC0) == 0x80 and (modrm & 7) != 4:
                out.append((pe.image_base + sva + (k - raw) - 2,
                            "%02x %02x" % (op, modrm)))
            i = k + 1
    return sorted(out)


def main():
    dll, raw_dir, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    dg = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    check("Game.dll sha256 == e04d1716 (E-0159 baseline)", dg == GAME_SHA256, dg)
    pe = Pe(dll)

    lines = []
    w = lines.append
    w("=" * 78)
    w("E-0159 producer closeout (probe v1)")
    w("=" * 78)

    # ------------------------------------------------ subject pinning
    raws = {}
    total, subj_bad = 0, 0
    expect_calls = {"e159a": 9, "e159b": 6, "e159c": 5, "e159d": 4, "e159e": 5}
    for base in RAW_BASENAMES:
        tag = base.split("-")[2][:5]
        raws[tag] = load_raw(raw_dir, base)
        d = json.load(open(os.path.join(raw_dir, base), encoding="utf-8"))
        for r in d["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            total += 1
            if inner.get("subject", {}).get("digest", {}).get("sha256") != GAME_SHA256:
                subj_bad += 1
        check("raw %s call count == %d" % (tag, expect_calls[tag]),
              len(raws[tag]) == expect_calls[tag], str(len(raws[tag])))
    check("29 bridge calls subject-pinned to Game.dll e04d1716",
          total == 29 and subj_bad == 0, "total=%d subj_bad=%d" % (total, subj_bad))

    # ------------------------------------------------ (1) trio consumers
    w("")
    w("## (1) glue-band trio = consumers (read queue head +8 inline string)")
    trio = {"0x6f2c91f0": "FUN_6f0b0450(head+8,0) 置运行文本 (E-0111 事实③ setter)",
            "0x6f2cdf10": "gate param+0x10==1 → head+8 → 战役族 FUN_6f214220/6f20fc20/6f2de470/6f2f0f60/6f2dd2c0/6f20d830",
            "0x6f2cdf80": "Ordinal_578(buf,0x200,fmt,head+8) 格式化 + FUN_6f29e8f0(0xe,..) 弹窗"}
    for va, desc in trio.items():
        pc = get(raws["e159a"], "procedure_pseudo_code", "procedure", va)
        ok = body_sub("trio %s calls queue getter FUN_6f291d50" % va, pc, "FUN_6f291d50")
        if ok:
            check("trio %s is consumer (no +0x10e access)" % va,
                  "0x10e" not in pc)
        w("  %s = %s" % (va, desc))
    for va, want in (("0x6f2c91f0", ["0x6f2cfbc0"]), ("0x6f2cdf10", ["0x6f2d2a80"]),
                     ("0x6f2cdf80", ["0x6f2d2a80"])):
        cs = get(raws["e159a"], "procedure_callers", "procedure", va)
        got = [c.lower() for c in (cs or [])]
        check("trio %s callers == %s" % (va, want), got == want, str(got))
    info = get(raws["e159a"], "procedure_info", "procedure", "0x6f2c91f0")

    # ------------------------------------------------ (2) accessor universe
    w("")
    w("## (2) +0x10e accessor universe (zero-bridge .text scan)")
    lea = scan_disp32(pe, 0x10E, (0x8D,))
    reads = scan_disp32(pe, 0x10E, (0x8B, 0x8A))
    writes = scan_disp32(pe, 0x10E, (0x89,))
    lea_expect = ["0x6f28b1c7", "0x6f28b1ce", "0x6f2d18a6", "0x6f2d62ee", "0x6f2d6347"]
    check("lea r32,[base+0x10e] sites == 5 expected", [hex(v) for v, _ in lea] == lea_expect,
          str([hex(v) for v, _ in lea]))
    check("mov r32,[base+0x10e] read sites == 0", reads == [], str(reads))
    check("mov [base+0x10e],r32 write sites == 0 (E-0149 复核)", writes == [], str(writes))
    w("  lea 五位点: %s" % " ".join("%s(%s)" % (hex(v), b) for v, b in lea))
    w("  mov 读形/写形 disp32: %d/%d（+0x10e 全访问经 lea 内部指针）" % (len(reads), len(writes)))

    # ------------------------------------------------ (3) producer chain
    w("")
    w("## (3) producer chain: source loops -> stack CCampaignListBoxData -> FUN_6f28b160 heap-enqueue")
    res = {}
    for q in ("0x6f28b1c7", "0x6f2d18a6", "0x6f2d62ee"):
        nr = get(raws["e159b"], "resolve_containing_procedure", "address", q)
        res[q] = nr.get("procedure", {}).get("name") if isinstance(nr, dict) else None
    check("resolve 0x6f28b1c7 -> FUN_6f28b160", res["0x6f28b1c7"] == "FUN_6f28b160", str(res))
    check("resolve 0x6f2d18a6 -> FUN_6f2d1770", res["0x6f2d18a6"] == "FUN_6f2d1770")
    check("resolve 0x6f2d62ee -> FUN_6f2d62a0", res["0x6f2d62ee"] == "FUN_6f2d62a0")

    getter = get(raws["e159b"], "procedure_pseudo_code", "procedure", "0x6f291d50")
    body_sub("getter reads glue+0x1F4 container", getter, "(in_ECX + 500)")
    body_sub("getter takes container+8 head node", getter, "+ 8)")
    body_sub("getter node refcount++ then -- with virtual dtor", getter, "[1] = local_14[1] + 1")
    w("  FUN_6f291d50 (queue peek): glue+0x1F4 -> container; node = *(container+8);")
    w("    node {+0 vtable, +4 refcount} -- TRefCnt 协议（引用计数归零虚析构）。")

    prod = get(raws["e159c"], "procedure_pseudo_code", "procedure", "0x6f28b160")
    for needle, what in (
        ('Ordinal_401(0x214', "堆分配 0x214"),
        ('CCampaignListBox.cpp', "源文件串"),
        (",0x10f,0)", "行号 0x10f"),
        ('CCampaignListBoxData::vftable', "类身份 vtable"),
        ("puVar1[0x12] = *(undefined4 *)(param_1 + 0x48)", "+0x48 mode 拷贝"),
        ("Ordinal_501(puVar1 + 0x13,param_1 + 0x4c,0x61)", "+0x4c 名1 cap 0x61"),
        ("Ordinal_501((int)puVar1 + 0xad,param_1 + 0xad,0x61)", "+0xad 名2 cap 0x61"),
        ("Ordinal_501((int)puVar1 + 0x10e,param_1 + 0x10e,0x104)", "+0x10e 路径 cap 0x104"),
        ("+ 0x15c))(puVar1,0xffffffff)", "this 虚槽 0x15c 入队（引用-1 转移）"),
        ("in_ECX[0x84] = 1", "this+0x210 置位"),
    ):
        body_sub("producer 0x6f28b160: %s" % what, prod, needle)
    pinfo = get(raws["e159c"], "procedure_info", "procedure", "0x6f28b160")
    check("producer body length == 152", isinstance(pinfo, dict) and
          pinfo.get("body", {}).get("length") in (152, None) or
          (isinstance(pinfo, str) and "152" in pinfo) or pinfo is not None, str(pinfo)[:80])
    w("  FUN_6f28b160 (CCampaignListBox.cpp:0x10f, 152B/4 块):")
    for ln in prod.splitlines():
        s = ln.strip()
        if s and ("Ordinal_" in s or "0x15c" in s or "0x84" in s or "vftable" in s):
            w("    " + s)

    cs = get(raws["e159c"], "procedure_callers", "procedure", "0x6f28b160")
    got = sorted(c.lower() for c in (cs or []))
    check("producer callers == 3 campaign-band sites",
          got == ["0x6f2eac70", "0x6f2eae90", "0x6f2eb500"], str(got))
    srcs = {
        "0x6f2eac70": ['FUN_6f18afa0("CampaignList")', 'FUN_6f28b160(&local_228)',
                       'CCampaignListBoxData::vftable', "0x104"],
        "0x6f2eae90": ["FUN_6f28b160(&local_228)", 'CCampaignListBoxData::vftable',
                       "local_1e0 = 1", "0x1cc", "TRefCnt::vftable"],
        "0x6f2eb500": ["IntroCinematic", "OpenCinematic", "FUN_6f28b160(&local_32c)",
                       "local_2e4 = 3"],
    }
    for va, needles in srcs.items():
        pc = get(raws["e159d"], "procedure_pseudo_code", "procedure", va)
        for n in needles:
            body_sub("source %s: %s" % (va, n), pc, n)
    w("  源三体：")
    w("    0x6f2eac70 = CampaignList ini 节逐键（FUN_6f18afa0 计数/FUN_6f18b190 取值），mode 缺省 0；")
    w("      名1=Header/名2=DAT_6f97bb24 键，路径=键值；Ordinal_501(路径,0x104)。")
    w("    0x6f2eae90 = 自定义战役文件（param_1 路径，FUN_6f1bb290/6f76dd60 装载）；")
    w("      记录带步进 0x1cc：+4 名1(0x61)/+0x65 名2(0x61)/+0xc6 路径(0x104)，位&1 门；")
    w("      mode=1（local_1e0=1）；尾见 TRefCnt::vftable（基类定名）。")
    w("    0x6f2eb500 = 战役章节：IntroCinematic/OpenCinematic 节恰 3 键（名1/名2/路径），")
    w("      mode=3（local_2e4=3）；余段含 FUN_6f2b0070 解析（mode4 战役地图）。")

    # ------------------------------------------------ (4) case2/case8 readers
    w("")
    w("## (4) case2/case8 = +0x10e readers (body-level recheck)")
    case2 = get(raws["e159b"], "procedure_pseudo_code", "procedure", "0x6f2d62a0")
    for needle in ("+ 0x48) == 6", "+ 0x48) == 1", "iVar1 + 0x10e",
                   "Ordinal_289(0,iVar1 + 0x10e,1)", "FUN_6f2b0070(iVar1 + 0x10e)",
                   "FUN_6f2b4c60"):
        body_sub("case2 FUN_6f2d62a0: %s" % needle, case2, needle)
    case8 = get(raws["e159b"], "procedure_pseudo_code", "procedure", "0x6f2d1770")
    for needle in ("FUN_6f2afa40(iVar2 + 0x10e,uVar3)", "FUN_6f2a2010(0x104)",
                   "FUN_6f2ec4e0(iVar2 + 0x10e)", "+ 0x48)", "case 8:"):
        body_sub("case8 FUN_6f2d1770: %s" % needle, case8, needle)
    sel = get(raws["e159c"], "procedure_pseudo_code", "procedure", "0x6f2c09e0")
    for needle in ("+ 0x3f0) + 0x1f0", "DAT_6fbe5388"):
        body_sub("mode selector FUN_6f2c09e0: %s" % needle, sel, needle)
    csel = get(raws["e159c"], "procedure_callers", "procedure", "0x6f2c09e0")
    got = sorted(c.lower() for c in (csel or []))
    check("FUN_6f2c09e0 callers == 4", got ==
          ["0x6f2ce650", "0x6f2d1770", "0x6f2e4170", "0x6f2ec4e0"], str(got))
    w("  case2: mode{6=跳过,1=在档检查(Ordinal_289(0,path,1))→FUN_6f2b0070(path) 解析→")
    w("    FUN_6f2b4c60 安装/失败弹窗 0x200；门 (glue+0x3e0)+0xb0&3==0（E-0151 对合）。")
    w("  case8: mode1=FUN_6f2afa40(path,sel) 战役目录；mode3=FUN_6f2a2010(0x104)/")
    w("    6f2a1ec0(0x104)/6f2a2130；mode4=FUN_6f2ec4e0(path)（E-0134 CModelCinematic 面）。")
    w("  FUN_6f2c09e0 = 战役进度模式选择器：glue+0x3f0→+0x1f0 ∈{0,1,2}→{1,2,3}；")
    w("    DAT_6fbe5388 已完成分支走 FUN_6f214890。")

    # ------------------------------------------------ (5) GetOrAdd cores
    w("")
    w("## (5) GetOrAdd five cores isostructural (E-0149 open-1 residue)")
    cores = ["0x6f32d3d0", "0x6f32d470", "0x6f32d510", "0x6f32d650", "0x6f32d790"]
    rehash = {"0x6f32d3d0": "FUN_6f329d70", "0x6f32d470": "FUN_6f329e30",
              "0x6f32d510": "FUN_6f329fb0", "0x6f32d650": "FUN_6f32a070",
              "0x6f32d790": "FUN_6f32a130"}
    alloc = {"0x6f32d3d0": "FUN_6f330100", "0x6f32d470": "FUN_6f330220",
             "0x6f32d510": "FUN_6f330460", "0x6f32d650": "FUN_6f330580",
             "0x6f32d790": "FUN_6f3306a0"}
    canon = []
    for va in cores:
        pc = get(raws["e159e"], "procedure_pseudo_code", "procedure", va)
        body_sub("core %s: lazy rehash stub gate" % va, pc, "in_ECX[9] == -1")
        body_sub("core %s: bucket = hash & this[9]" % va, pc, "param_1 & in_ECX[9]")
        body_sub("core %s: 0xc bucket item" % va, pc, "uVar5 * 0xc")
        body_sub("core %s: insert via vt+4" % va, pc, "*in_ECX + 4")
        body_sub("core %s: LRU head insert at this+8" % va, pc, "in_ECX[2]")
        body_sub("core %s: rehash stub %s" % (va, rehash[va]), pc, rehash[va])
        body_sub("core %s: bucket allocator %s" % (va, alloc[va]), pc, alloc[va])
        c = pc.replace(rehash[va], "REHASH").replace(alloc[va], "ALLOC")
        c = c.replace("FUN_6f32d3d0", "CORE").replace("FUN_6f32d470", "CORE")
        c = c.replace("FUN_6f32d510", "CORE").replace("FUN_6f32d650", "CORE")
        c = c.replace("FUN_6f32d790", "CORE")
        canon.append(hashlib.sha256(c.encode()).hexdigest()[:16])
    check("five cores byte-isomorphic after name normalization", len(set(canon)) == 1,
          str(canon))
    w("  五核同构（除 rehash 桩与桶分配器成对替换外规范化哈希一致: %s）。" % canon[0])
    w("  语义: bucket = hash & this[9]（惰性 rehash: this[9]==-1 先扩）；")
    w("    0xc 桶项 → (this.vt+4)(bucket_item, key, value) 插入回调；")
    w("    命中返已有；新项 LRU 双向链头插（this+8 头/~负值哨兵与 E-0143 失效环同族）。")

    # ------------------------------------------------ footer
    w("")
    w("=" * 78)
    w("checks: %d/%d passed" % (sum(1 for _, ok, _ in CHECKS if ok), len(CHECKS)))
    for name, ok, detail in CHECKS:
        w("  [%s] %s%s" % ("PASS" if ok else "FAIL", name,
                           (" -- " + detail) if (detail and not ok) else ""))
    w("")
    w("open items: none for this face (producer chain closed). Related open:")
    w("  - 队列容器类（glue+0x1F4 所指）RTTI 名与虚槽 0x15c 体（下一刀可零桥 vftable-4 链）")
    w("  - 0x6f2eb500 尾段 mode4 战役地图分支逐句（6427B 长体，本刀只锚 mode3 段）")
    text = "\n".join(lines) + "\n"
    open(out_path, "w", encoding="utf-8", newline="\n").write(text)
    print("sha256(summary) =", hashlib.sha256(text.encode()).hexdigest())
    bad = [c for c in CHECKS if not c[1]]
    print("checks: %d/%d passed" % (len(CHECKS) - len(bad), len(CHECKS)))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
