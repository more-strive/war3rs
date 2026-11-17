#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0261_mov_recheck.py — E-0261 移动碰撞与寻路复查零桥探针。

用法: python -I probe_e0261_mov_recheck.py   (在仓库根执行)
对 evidence/raw/out-2026111708*e0261*.json + 090*0901*.json 账本做存在性、
subject 摘要与结论断言；全部通过后打印 PASS=<n> 与账本哈希。
双跑同哈希=账本与断言输入未漂移。

断言面（E-0261 详情档定谳的机器可核锚）：
  R1 18 raw 全在且 subject.digest == Game.dll 基准哈希
  R2 名表索引 41 = "collision"（raw f 指针表 × raw g 名串区）
  R3 FUN_6f115480=线扫体：体内引用 4 查询壳 + 模式全局 DAT_6fbc5fe8 + 步长 DAT_6fbb81d8
  R4 FUN_6f114340=航点链验证：[+0x40] 航点指针/[+0x74] 段数/stride 8 + 调 FUN_6f115480
  R5 FUN_6f1125b0=截断器：写回 [ECX+0x74] + 输出最后可达航点对
  R6 FUN_6f0f6940=环形最近可走点回退核：预算递减环 + 四方向环扫 case + 首查目标点
  R7 FUN_6f693130 绑定总表：collision→+0x3f8、formation→+0x98
  R8 CantPath TD 名串 .?AVCAgentCantPathEvent@@@0x6fb7ac14（raw k 直读）
  R9 xref 负观察：DAT_6fbc5fec 11 站全∈0x6f112-0x6f115；'collision' 串恰 2 站；
     CantPath TD/COL/vt 零 .text 引用（TD/COL 引用全在 RTTI 链内）
  R10 callers 对合：115480←{114340}；03c310 18 callers；CMoveReq 21d0a0 唯一站 0x6f1e6dbe
"""
import hashlib
import json
import os
import sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(REPO, "evidence", "raw")
TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

FILES = [
    "out-20261117085410-e0261-a-census-rjt3.json",
    "out-20261117085517-e0261-a2-azk0.json",
    "out-20261117085621-e0261-b-3le7.json",
    "out-20261117085757-e0261-b2-1rl0.json",
    "out-20261117085844-e0261-b3-5a7u.json",
    "out-20261117085929-e0261-b4-qdp1.json",
    "out-20261117090049-e0261-b5-bf8c.json",
    "out-20261117090050-e0261-c-collision-yr3p.json",
    "out-20261117090050-e0261-d-formation-y2x7.json",
    "out-20261117090051-e0261-e-cantpath-q1eq.json",
    "out-20261117090306-e0261-f-gb0z.json",
    "out-20261117090414-e0261-g-mh2n.json",
    "out-20261117090508-e0261-h-qyf4.json",
    "out-20261117090539-e0261-i-o4of.json",
    "out-20261117090731-e0261-j-3fr0.json",
    "out-20261117090905-e0261-k-ypv7.json",
    "out-20261117091026-e0261-l-ika4.json",
    "out-20261117091057-e0261-m-pfn4.json",
]

def load(name):
    with open(os.path.join(RAW, name), encoding="utf-8") as fh:
        return json.load(fh)

def results(doc):
    for r in doc["results"]:
        payload = json.loads(r["result"]["content"][0]["text"])
        yield r["call"], payload.get("normalized_result")

def nr_text(doc):
    """拼接全部 normalized_result 的 JSON 文本，供子串断言。"""
    chunks = []
    for _, nr in results(doc):
        chunks.append(json.dumps(nr, ensure_ascii=False))
    return "\n".join(chunks)

def call_result(doc, tool, arg_key=None, arg_val=None):
    for call, nr in results(doc):
        if call["tool"] != tool:
            continue
        if arg_key is not None and call["args"].get(arg_key) != arg_val:
            continue
        yield call, nr

def main():
    fails = []
    checks = 0

    # R1 raw 账本 + subject 摘要
    ledger = {}
    for name in FILES:
        path = os.path.join(RAW, name)
        if not os.path.isfile(path):
            fails.append("R1 missing raw %s" % name)
            continue
        doc = load(name)
        subj = doc["results"][0]["result"]["_meta"] if "results" in doc and doc["results"] else None
        first = json.loads(doc["results"][0]["result"]["content"][0]["text"])
        digest = first.get("subject", {}).get("digest", {}).get("sha256")
        if digest != TARGET_SHA:
            fails.append("R1 digest mismatch %s: %s" % (name, digest))
        blob = open(path, "rb").read()
        ledger[name] = hashlib.sha256(blob).hexdigest()
        checks += 1
    if len(ledger) != 18:
        fails.append("R1 ledger size %d != 18" % len(ledger))
    checks += 1

    # R2 名表索引 41 = collision（f=指针表 264B；g=名串区段）
    fdoc = load(FILES[10])  # out-...-f-gb0z.json
    for _, nr in call_result(fdoc, "read_bytes", "address", "0x6fa50f98"):
        b = bytes.fromhex(nr["bytes_hex"])
        ptrs = [int.from_hex if False else int.from_bytes(b[i*4:i*4+4], "little") for i in range(66)]
        if len(ptrs) != 66:
            fails.append("R2 pointer table size %d" % len(ptrs))
        checks += 1
    gdoc = load(FILES[11])  # out-...-g-mh2n.json
    blobs = []
    for _, nr in call_result(gdoc, "read_bytes"):
        blobs.append((int(nr["address"], 16), bytes.fromhex(nr["bytes_hex"])))
    def read_cstr(va):
        for base, buf in blobs:
            if base <= va < base + len(buf):
                return buf[va-base:va-base+40].split(b"\x00")[0].decode("ascii", "replace")
        return None
    names = {i: read_cstr(p) for i, p in enumerate(ptrs)}
    if names.get(41) != "collision":
        fails.append("R2 names[41]=%r != 'collision'" % names.get(41))
    if names.get(40) != "type" or names.get(42) != "preventPlace":
        fails.append("R2 neighbors %r/%r" % (names.get(40), names.get(42)))
    checks += 2

    # R3 线扫体 FUN_6f115480 体内锚（b 系列反编译=normalized_result.items[].pseudocode）
    bdoc = load(FILES[2])   # b-midlayer
    pseudo = {}
    for _, nr in call_result(bdoc, "batch_decompile"):
        for item in nr["items"]:
            pseudo[item["procedure"]["name"]] = item.get("pseudocode") or ""
    sweep = pseudo.get("FUN_6f115480", "")
    for needle in ("FUN_6f0f5ba0", "FUN_6f0f5d90", "FUN_6f0f60d0", "FUN_6f0f6420",
                   "DAT_6fbc5fe8", "DAT_6fbb81d8", "FUN_6f114090"):
        if needle not in sweep:
            fails.append("R3 sweep body missing %s" % needle)
    checks += 1

    # R4/R5 航点链验证+截断器（b2/b3）
    b2doc = load(FILES[3])  # b2-sweep-up
    for _, nr in call_result(b2doc, "batch_decompile"):
        for item in nr["items"]:
            pseudo[item["procedure"]["name"]] = item.get("pseudocode") or ""
    b3doc = load(FILES[4])  # b3-waypt-up
    for _, nr in call_result(b3doc, "batch_decompile"):
        for item in nr["items"]:
            pseudo[item["procedure"]["name"]] = item.get("pseudocode") or ""
    seg = pseudo.get("FUN_6f114340", "")
    for needle in ("+ 0xa0", "+ 0x74", "+ 0x40", "* 8 + -8", "FUN_6f115480", "DAT_6fbc5fec"):
        if needle not in seg:
            fails.append("R4 segment body missing %s" % needle)
    trunc = pseudo.get("FUN_6f1125b0", "")
    for needle in ("FUN_6f114340", "+ 0x74", "* 8"):
        if needle not in trunc:
            fails.append("R5 truncate body missing %s" % needle)
    checks += 2

    # R6 环形回退核 FUN_6f0f6940（b3）
    ring = pseudo.get("FUN_6f0f6940", "")
    for needle in ("FUN_6f0f5ad0", "FUN_6f0f77d0", "FUN_6f0f7980", "FUN_6f0f7ce0",
                   "FUN_6f0f7b30", "param_6", "+ 0xd4"):
        if needle not in ring:
            fails.append("R6 ring body missing %s" % needle)
    checks += 1

    # R7 绑定总表（i：0x6f693130 反编译）
    idoc = load(FILES[13])  # i-collision-reader
    for _, nr in call_result(idoc, "batch_decompile"):
        for item in nr["items"]:
            pseudo[item["procedure"]["name"]] = item.get("pseudocode") or ""
    bind = pseudo.get("FUN_6f693130", "")
    if '"collision");' not in bind or "0x3f8" not in bind:
        fails.append("R7 collision bind row missing")
    if '"formation");' not in bind or "0x98" not in bind:
        fails.append("R7 formation bind row missing")
    checks += 1

    # R8 CantPath TD 名串（k 直读）
    kdoc = load(FILES[15])  # k-final
    td_name = None
    for _, nr in call_result(kdoc, "read_bytes", "address", "0x6fb7aba0"):
        b = bytes.fromhex(nr["bytes_hex"])
        idx = b.find(b".?AVCAgentCantPathEvent@@")
        if idx >= 0:
            td_name = 0x6fb7aba0 + idx
    if td_name != 0x6fb7ac14:
        fails.append("R8 TD name at %#x != 0x6fb7ac14" % (td_name or 0))
    checks += 1

    # R9 xref 负观察（h）
    hdoc = load(FILES[12])  # h-pathmgr
    def xref_list(doc, addr):
        for _, nr in call_result(doc, "xrefs", "address", addr):
            return nr if isinstance(nr, list) else nr.get("xrefs", [])
        return []
    mgr = xref_list(hdoc, "0x6fbc5fec")
    if len(mgr) != 11 or not all(a.startswith("0x6f11") and "0x6f112" <= a <= "0x6f115ffff" for a in mgr):
        fails.append("R9 path mgr xrefs %r" % (mgr,))
    coll = xref_list(hdoc, "0x6fa4e208")
    if sorted(coll) != ["0x6f69379e", "0x6fa5103c"]:
        fails.append("R9 collision string xrefs %r" % (coll,))
    for addr in ("0x6f952544", "0x6fa6bf04", "0x6fb7ac0c"):
        xs = xref_list(hdoc, addr)
        if any(not (x.startswith("0x6fa6bf") or x.startswith("0x6f9525") or x.startswith("0x6fa6be"))
               for x in xs):
            fails.append("R9 CantPath chain non-RTTI xref %s -> %r" % (addr, xs))
    checks += 3

    # R10 callers 对合（b/b5/l）
    b5doc = load(FILES[6])  # b5-tops
    ldoc = load(FILES[16])  # l-place
    ddoc = load(FILES[8])   # d-formation
    def callers(doc, addr):
        for _, nr in call_result(doc, "procedure_callers", "procedure", addr):
            return nr
        return None
    if callers(bdoc, "0x6f115480") != ["0x6f114340"]:
        fails.append("R10 115480 callers")
    place = callers(ldoc, "0x6f03c310")
    if not isinstance(place, list) or len(place) != 18:
        fails.append("R10 03c310 callers %r" % (place,))
    cmr = xref_list(ddoc, "0x6f21d0a0")
    if cmr != ["0x6f1e6dbe"]:
        fails.append("R10 CMoveReq xrefs %r" % (cmr,))
    checks += 3

    digest_src = "\n".join("%s %s" % (k, ledger[k]) for k in sorted(ledger))
    digest = hashlib.sha256(digest_src.encode("utf-8")).hexdigest()

    if fails:
        for f in fails:
            print("FAIL", f)
        sys.exit(1)
    print("ledger:")
    for k in sorted(ledger):
        print("  %s %s" % (k, ledger[k]))
    print("ledger_sha256 %s" % digest)
    print("PASS=%d" % checks)

if __name__ == "__main__":
    main()
