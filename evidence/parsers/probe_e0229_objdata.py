#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0229_objdata.py v1 — E-0229 面2/面3 补刀双源探针（取证班刀F 续窗，2026-11-13）。

消费桥 raw×3（job d/e/f，subject 逐份钉哈希 e04d1716…）：
  §R  raw d/e/f 逐结果 subject 断言 + isError 计数
  §D1 对象数据类型描述符表（0x6fa4dde8 七记录 stride 0x28）字节解码——E-0211 未决⑧ 定性
  §D2 扩展名 getter 七体（含 .w3t/.w3h 双 .rdata 字面钉定）
  §D3 HM3W 魔数四 .text 站 + 读门 FUN_6f6f0e30/写翼族（E-0212 未决② 定谳）
  §D4 w3f 解析核 FUN_6f706cb0（E-0212 未决⑩ 定谳）
  §D5 七数据库标准带 ctor（SLK 名+键列+vtable 名）
  §D6 war3map 自定义对象消费环（FUN_6f6958a0→FUN_6f6955f0 工厂→走查壳→回调分发）
  §D7 SLK/.db 域补体（FUN_6f17bdf0/6f17cdd0/6f6c5900/6f6c5880/6f6c0790/6f048c10 callers）
  §D8 FUN_6f17c020 装载失败面汇编钉定
用法: python -I probe_e0229_objdata.py <repo根> <输出摘要.txt>
"""
import hashlib
import json
import os
import struct
import sys

REPO = sys.argv[1] if len(sys.argv) > 1 else r"E:\MigratedData\WorkCode\CodeGame\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0229-objdata-hm3w-w3f.txt")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = {
    "d": os.path.join(REPO, "evidence", "raw", "out-20261113124226-e0229d-w3h-w3f-hm3w-8ah6.json"),
    "e": os.path.join(REPO, "evidence", "raw", "out-20261113124636-e0229e-hm3w-descriptor-wuae.json"),
    "f": os.path.join(REPO, "evidence", "raw", "out-20261113125424-e0229f-consumer-loop-5y99.json"),
}

L = []
P = F = 0


def emit(s=""):
    L.append(s)


def ok(cond, label):
    global P, F
    if cond:
        P += 1
    else:
        F += 1
        emit("!! FAIL: " + label)


def load_raw(key):
    with open(RAWS[key], "rb") as fh:
        data = fh.read()
    return json.loads(data.decode("utf-8")), hashlib.sha256(data).hexdigest()


def nr_of(res):
    txt = "".join(ct["text"] for ct in res["result"]["content"]
                  if ct.get("type") == "text")
    j = json.loads(txt)
    return j.get("normalized_result"), bool(j.get("isError", False)), txt


def body_of(nr, addr):
    for it in nr.get("items", []):
        if it.get("address", "").lower() == addr:
            return it.get("pseudocode") or ""
    return None


def main():
    raws = {}
    emit("A. target Game.dll sha256 " + GAME_SHA)
    for k in ("d", "e", "f"):
        d, sha = load_raw(k)
        raws[k] = d
        emit("R. raw[%s] %s sha256 %s" % (k, os.path.basename(RAWS[k]), sha))
    # ---- §R subject digest gate + isError census (across all three raws)
    err_total = 0
    subj_ok = 0
    for k in ("d", "e", "f"):
        for i, r in enumerate(raws[k]["results"]):
            nr, err, txt = nr_of(r)
            if err:
                err_total += 1
                emit("R. isError raw[%s]#%d %s %s" % (
                    k, i, r["call"]["tool"], json.dumps(r["call"]["args"])[:70]))
            # subject digest pin (full content JSON carries subject.digest)
            if GAME_SHA in txt:
                subj_ok += 1
    emit("R. subject digest gate: %d/%d results pinned; isError total %d" % (
        subj_ok, sum(len(raws[k]["results"]) for k in ("d", "e", "f")), err_total))
    ok(subj_ok >= sum(len(raws[k]["results"]) for k in ("d", "e", "f")) - err_total,
       "subject digest pinned on every non-error result")
    ok(err_total == 0, "zero isError across raw d/e/f")

    # ---- §D1 descriptor table (E-0211 open item 8 closure)
    emit("")
    emit("== §D1 object-data descriptor table @0x6fa4dde8 (7 records, stride 0x28) ==")
    nrd, _, _ = nr_of(raws["d"]["results"][9])       # read_bytes 0x6fa4ddc0 len 448
    nre, _, _ = nr_of(raws["e"]["results"][5])       # read_bytes 0x6fa4de90 len 256
    mem = {}
    for a, nr in ((0x6FA4DDC0, nrd), (0x6FA4DE90, nre)):
        b = bytes.fromhex(nr["bytes_hex"])
        assert int(nr["address"], 16) == a
        for i, byte in enumerate(b):
            mem[a + i] = byte
    lo = min(mem)
    blob = bytes(mem[x] for x in range(lo, max(mem) + 1))

    def dw(addr):
        return struct.unpack("<I", blob[addr - lo:addr - lo + 4])[0]

    # strings present
    for s, va in ((b".w3t\x00", 0x6FA4DE38), (b".w3h\x00", 0x6FA4DE90),
                  (b"CacheAbilityData\x00", 0x6FA4DDD4),
                  (b"Units\\AbilityData\x00", 0x6FA4DF60)):
        ok(blob[va - lo:va - lo + len(s)] == s,
           "string %r @0x%08x" % (s[:-1].decode(), va))
    # record table: 7 records of 0x28B; getter-returned ext strings occupy
    # 8B slots interleaved after record 1 (.w3t) and record 3 (.w3h)
    BASES = [0x6FA4DDE8, 0x6FA4DE10, 0x6FA4DE40, 0x6FA4DE68,
             0x6FA4DE98, 0x6FA4DEC0, 0x6FA4DEE8]
    ok(BASES[1] - BASES[0] == 0x28 and BASES[2] - BASES[1] == 0x30
       and BASES[3] - BASES[2] == 0x28 and BASES[4] - BASES[3] == 0x30,
       "record stride 0x28 with two 8B string slots")
    GETTERS = [0x6F68C970, 0x6F68C960, 0x6F68C920, 0x6F68C930,
               0x6F68C980, 0x6F68C940, 0x6F68C950]
    EXTS = [".w3u", ".w3t", ".w3a", ".w3h", ".w3q", ".w3b", ".w3d"]
    emit("   rec#  base      +0x00(COL)  +0x04(ctor)  +0x14(getter)  ext")
    for k in range(7):
        base = BASES[k]
        col, ctor, getter = dw(base), dw(base + 4), dw(base + 0x14)
        ok(getter == GETTERS[k], "record %d getter slot @0x%08x" % (k, base + 0x14))
        ok(0x6FAC7100 <= col <= 0x6FAC7400, "record %d +0x00 in COL band" % k)
        ok(0x6F001000 <= ctor < 0x6F94E000, "record %d +0x04 in .text" % k)
        emit("   %-5d 0x%08x 0x%08x 0x%08x    0x%08x  %s" % (
            k, base, col, ctor, getter, EXTS[k]))
    ok(dw(BASES[0] + 8) == 0x6F696100, "record0 +0x08 slot fn (return 0)")
    ok(dw(BASES[3] + 0x1c) == 0x6F696260,
       "record3(.w3h) +0x1c = FUN_6f696260 (return 5)")
    emit("   record layout: +0x00 COL ptr / +0x04 ctor / +0x08 fn / +0x0c,+0x10 WEUtilities")
    emit("   lazy-singleton thunks / +0x14 ext getter / +0x18..+0x24 aux fns")
    # R4 thunks == decompiled thunk bodies
    nrd5, _, _ = nr_of(raws["d"]["results"][5])
    t1 = body_of(nrd5, "0x6f695c70") or ""
    t2 = body_of(nrd5, "0x6f696160") or ""
    ok("DAT_6fbed4b8" in t1 and "FUN_6f700c20" in t1, "thunk 0x6f695c70 -> 6f700c20/DAT_6fbed4b8")
    ok("DAT_6fbed498" in t2 and "FUN_6f700b90" in t2, "thunk 0x6f696160 -> 6f700b90/DAT_6fbed498")

    # ---- §D2 getters
    emit("")
    emit("== §D2 extension getter bodies (decompile-confirmed) ==")
    # 0x6f68c920 (.w3a) body is cited from E-0211 job-c (already in library)
    GETTER_DAT = {0x6F68C970: "DAT_6f965e70", 0x6F68C960: "DAT_6fa4de38",
                  0x6F68C930: "DAT_6fa4de90",
                  0x6F68C980: "DAT_6f965e90", 0x6F68C940: "DAT_6f965e78",
                  0x6F68C950: "DAT_6f965e80"}
    rawa = json.load(open(os.path.join(
        REPO, "evidence", "raw", "out-20261113120327-e0229a-discovery-wp92.json"),
        encoding="utf-8"))
    srcs = [(raws["d"], 5), (raws["f"], 0), (rawa, 16)]
    for fn, dat in sorted(GETTER_DAT.items()):
        pc = None
        for raw, idx in srcs:
            nr, _, _ = nr_of(raw["results"][idx])
            pc = body_of(nr, "0x%08x" % fn)
            if pc:
                break
        ok(pc is not None and ("return &" + dat) in pc,
           "getter 0x%08x returns &%s" % (fn, dat))
        emit("   0x%08x -> &%s" % (fn, dat))
    rawa = json.load(open(os.path.join(
        REPO, "evidence", "raw", "out-20261113120327-e0229a-discovery-wp92.json"),
        encoding="utf-8"))
    nra, _, _ = nr_of(rawa["results"][17])   # callers 0x6f68c920 (raw a)
    nra2, _, _ = nr_of(rawa["results"][18])  # callers 0x6f68c940
    ok(json.dumps(nra) == "[]" and json.dumps(nra2) == "[]",
       "getter procedure_callers empty (table-mediated calls)")

    # ---- §D3 HM3W
    emit("")
    emit("== §D3 HM3W magic (0x57334d48) — four .text immediate sites ==")
    nrs, _, _ = nr_of(raws["d"]["results"][13])   # search_strings
    ok(json.dumps(nrs) == "[]", "search_strings HM3W empty (no literal)")
    nrb, _, _ = nr_of(raws["d"]["results"][14])   # search_bytes
    sites = {m["address"]: m["procedure"]["address"]
             for m in nrb["matches"]}
    want = {"0x6f6ec5d7": "0x6f6ec5c0", "0x6f6f0d37": "0x6f6f0d20",
            "0x6f6f0e42": "0x6f6f0e30", "0x6f6f1023": "0x6f6f1020"}
    for a, p in want.items():
        ok(sites.get(a) == p, "HM3W site %s in %s" % (a, p))
    ok(len(nrb["matches"]) == 4, "exactly 4 HM3W .text sites")
    emit("   sites: " + ", ".join("%s<=%s" % (v, k) for k, v in sorted(want.items())))
    nre0, _, _ = nr_of(raws["e"]["results"][0])
    b_camp, b_map, b_read, b_write = (body_of(nre0, "0x6f6ec5c0"),
                                      body_of(nre0, "0x6f6f0d20"),
                                      body_of(nre0, "0x6f6f0e30"),
                                      body_of(nre0, "0x6f6f1020"))
    ok(b_read and "0x57334d48" in b_read and "local_8 == 0" in b_read
       and "0x6d" in b_read and "return 1" in b_read and "return 0" in b_read,
       "FUN_6f6f0e30 = HM3W reader gate")
    ok(b_map and "0x440" in b_map and "0x84" in b_map and "== 1" in b_map,
       "FUN_6f6f0d20 = w3i-side writer (flags +0x440, player stride 0x84)")
    ok(b_camp and "0x408" in b_camp, "FUN_6f6ec5c0 = w3f-side writer (+0x408)")
    ok(b_write and "0x57334d48" in b_write and "0x74" in b_write and "0x78" in b_write,
       "FUN_6f6f1020 = HM3W writer wing")
    emit("   reader  FUN_6f6f0e30: d490 magic==0x57334d48 -> d490 gate(@4 must 0)")
    emit("            -> dcb0(+4,max 0x6d) -> d490(+0x74) -> d460(+0x78); ret 1/0")
    emit("   writer  FUN_6f6f0d20 (from w3i ctx): name=+8 cstr0x6d; +0x74=w3i flags(+0x440);")
    emit("            +0x78 = count of player slots ([4]==1, stride 0x84, arr +0x3888)")
    emit("   writer  FUN_6f6ec5c0 (from w3f ctx): +0x74=w3f +0x408; +0x78=1")
    emit("   writer  FUN_6f6f1020 (save-back): e110 magic, e110 0, ea50 name,")
    emit("            e110 +0x74, e0b0 +0x78")
    for i, fn, want_caller in ((1, "0x6f6ec5c0", ["0x6f6f1060"]),
                               (2, "0x6f6f0d20", ["0x6f6f1060"]),
                               (3, "0x6f6f0e30", ["0x6f6f0e90"]),
                               (4, "0x6f6f1020", ["0x6f6f1060"])):
        nr, _, _ = nr_of(raws["e"]["results"][i])
        ok(json.dumps(nr) == json.dumps(want_caller),
           "callers of %s == %s" % (fn, want_caller))
    emit("   callers: 6f6ec5c0/6f6f0d20/6f6f1020 <- FUN_6f6f1060 (mount orchestrator);")
    emit("            6f6f0e30 <- FUN_6f6f0e90 (nested mount, Ordinal_291 0x7c-byte read)")

    # ---- §D4 w3f core
    emit("")
    emit("== §D4 w3f parse core FUN_6f706cb0 (E-0212 open item 10) ==")
    nrd10, _, _ = nr_of(raws["d"]["results"][10])
    w3f = body_of(nrd10, "0x6f706cb0")
    for anchor in ("local_10 < 2", "0x6d", "0x31", "0x61", "0x301", "0x104",
                   "0x1cc", "0x220", "0xffffffff", "0x720", "0x734"):
        ok(anchor in w3f, "w3f body contains " + anchor)
    nrd11, _, _ = nr_of(raws["d"]["results"][11])
    nrd12, _, _ = nr_of(raws["d"]["results"][12])
    ok(json.dumps(nrd12) == '["0x6f707130"]', "w3f core caller == FUN_6f707130")
    callee_set = set(nrd11)
    ok({"0x6f04d3b0", "0x6f04d460", "0x6f04d490", "0x6f04d4f0",
        "0x6f04d520", "0x6f04dcb0"} <= callee_set, "w3f reader primitive callees")
    emit("   stream: d490 gen (>=2 -> ret 0); gen==0/1 fixed field stream into ctx:")
    emit("   +0/+4 u32, +8 cstr 0x6d, +0x75 cstr 0x31, +0xa6 cstr 0x61, +0x107 cstr 0x301,")
    emit("   +0x408/+0x40c u32, +0x410/+0x514 cstr 0x104, +0x618 u32, +0x61c cstr 0x104;")
    emit("   gen==0: +0x720=-1,+0x734=0 hard default; gen==1: +0x720 d460,")
    emit("   +0x724/+0x728/+0x72c d520, +0x730 d4f0, +0x734 d460;")
    emit("   tier param_1>0: count u32 -> array stride 0x1cc {u32,cstr0x61,cstr0x61,cstr0x104};")
    emit("   tier >1: count u32 -> FUN_6f1bbd70 + array stride 0x220 {1B(d3b0),cstr0x104};")
    emit("   ret 1 ok / 0 format-gate fail; ctx arrays +0x73c/+0x740/+0x744/+0x748..+0x750")

    # ---- §D5 standard DB ctor band
    emit("")
    emit("== §D5 standard data band — 7 databases (SLK base + key column) ==")
    rawb = json.load(open(os.path.join(
        REPO, "evidence", "raw", "out-20261113121745-e0229b-bodies-cwz4.json"),
        encoding="utf-8"))
    nrb9, _, _ = nr_of(rawb["results"][9])
    nre11, _, _ = nr_of(raws["e"]["results"][11])
    DBS = [
        ("0x6f6c0380", "CUnitDB", nrb9, "Units\\UnitUI", "unitUIID",
         ["Units\\UnitData", "Units\\UnitBalance", "Units\\UnitAbilities", "Units\\UnitWeapons"]),
        ("0x6f6bf400", "CAbilityDB", nrb9, "Units\\AbilityData", "alias", []),
        ("0x6f6bf500", "CBuffDB", nre11, "Units\\AbilityBuffData", "alias", []),
        ("0x6f6bf810", "CDestructableDB", nre11, "Units\\DestructableData", "DestructableID", []),
        ("0x6f6bf8f0", "CDoodadDB", nre11, "Doodads\\Doodads", "doodID", []),
        ("0x6f6bfae0", "CItemDB", nre11, "Units\\ItemData", "itemID", []),
        ("0x6f6c04e0", "CUpgradeDB", nrb9, "Units\\UpgradeData", "upgradeid", []),
    ]
    def esc(x):  # Ghidra pseudocode literals carry doubled backslashes
        return x.replace(chr(92), chr(92) * 2)
    for fn, vt, nr, slk, key, aux in DBS:
        pc = body_of(nr, fn)
        ok(pc is not None and esc(slk) in pc and key in pc
           and (vt + "::vftable") in pc,
           "%s ctor %s (%s,%s)" % (vt, fn, slk, key))
        for a in aux:
            ok(esc(a) in pc, "CUnitDB aux SLK " + a)
        emit("   %-16s %-12s base=%-26s key=%s" % (vt, fn, '"' + slk + '"', key))
    nrf0b, _, _ = nr_of(raws["f"]["results"][0])
    buffm = body_of(nrf0b, "0x6f6bf580")
    ok(buffm and esc("Units\\AbilityBuffMetaData") in buffm
       and "CBuffMetaDB::vftable" in buffm,
       "CBuffMetaDB ctor 0x6f6bf580")
    emit("   CBuffMetaDB       0x6f6bf580  base=\"Units\\AbilityBuffMetaData\" (meta table)")
    emit("   chain: FUN_6f6c0790(slk,key) -> CWEDatabase ctor FUN_6f6c0670")
    emit("          (+4 db=FUN_6f17c020 load; +0x11c key HDBFIELD=FUN_6f17bdf0)")
    emit("          -> CWEDatabaseCustom vtable + flags +0x1cc..0x1ec")
    nrd0, _, _ = nr_of(raws["d"]["results"][0])
    for fn, anchor in (("0x6f6c5900", "0x108"), ("0x6f6c5880", "0x6c"),
                       ("0x6f17bdf0", "HDBFIELD"), ("0x6f17cdd0", "0xc")):
        pc = body_of(nrd0, fn)
        ok(pc and anchor in pc, "%s contains %s" % (fn, anchor))
    emit("   FUN_6f6c5900(slk): append aux db (entry stride 0x108 {+0 db,+4 name 260B};")
    emit("            cnt +0x10c idx +0x110 arr +0x114 gran +0x118; +0x198 flag=1)")
    emit("   FUN_6f6c5880(field,kind): append field accessor (entry stride 0x6c")
    emit("            {+0 accessor,+4 kind,+8 name 100B}; cnt +0x188 idx +0x18c arr +0x190)")
    emit("   accessor ctor FUN_6f6ce7d0: 578 sprintf(buf,\"%s%s\",field,dbname@+8)")
    emit("            -> FUN_6f7029f0 -> FUN_6f17bdf0 (get-or-create HDBFIELD)")

    # ---- §D6 consumer loop
    emit("")
    emit("== §D6 war3map custom-object consumer loop ==")
    nrf0, _, _ = nr_of(raws["f"]["results"][0])
    fac = body_of(nrf0, "0x6f6955f0")
    CASES = ["CCustomUnitData", "CCustomItemData", "CCustomDestructableData",
             "CCustomDoodadData", "CCustomAbilityData", "CCustomBuffData",
             "CCustomUpgradeData"]
    for i, vt in enumerate(CASES):
        ok(fac and (vt + "::vftable") in fac, "factory case %d = %s" % (i, vt))
    ok(fac and "CCustomData.cpp" in fac and "0x8c" in fac,
       "factory alloc 0x8C, source CCustomData.cpp:0xb3..")
    disp = body_of(nrf0, "0x6f6e8520")
    ok(disp and "FUN_6f6e2c20" in disp and "FUN_6f6d7460" in disp,
       "FUN_6f6e8520 dispatcher (EDX!=0 -> 6f6e2c20 else 6f6d7460)")
    for i, fn, want in ((1, "0x6f6955f0", ["0x6f6958a0"]),
                        (2, "0x6f6e8520", []),
                        (3, "0x6f6bf580", ["0x6f700c20"])):
        nr, _, _ = nr_of(raws["f"]["results"][i])
        ok(json.dumps(nr) == json.dumps(want), "callers %s == %s" % (fn, want))
    emit("   FUN_6f6958a0 (\"war3map\"@0x6f6958b6, E-0212 A5) -> FUN_6f6955f0 type factory:")
    emit("     switch(*(ctx+4)): 0=CCustomUnitData 1=CCustomItemData 2=CCustomDestructableData")
    emit("     3=CCustomDoodadData 4=CCustomAbilityData 5=CCustomBuffData 6=CCustomUpgradeData")
    emit("     (alloc 0x8C + FUN_6f6bf790 base init); factory also drives walk shell")
    emit("     FUN_6f6d7e50 (vt+0x10(FUN_6f6e8520)) -> FUN_6f702d60 walk engine;")
    emit("     callback FUN_6f6e8520: parse phase / apply phase by EDX")
    emit("   walk shells + callers (raw a): 6f6f19a0<-6f6ee3d0(cb 6f709ae0);")
    emit("     6f6fdfd0<-6f287640(cb 6f707d50,flag 1); 6f756c00<-6f76e800(cb 6f75e870);")
    emit("     6f6d7e50<-6f6955f0(cb 6f6e8520)")

    # ---- §D7 SLK/.db extras
    emit("")
    emit("== §D7 SLK/.db domain extras (job d) ==")
    bdf0 = body_of(nrd0, "0x6f17bdf0")
    ok(bdf0 and "FUN_6f17d6b0" in bdf0 and "HDBFIELD" in bdf0 and "0xffffffff" in bdf0,
       "FUN_6f17bdf0 = get-or-create anonymous HDBFIELD (id -1)")
    f048 = body_of(nrd0, "0x6f048c10")
    ok(f048 and "Ordinal_279" in f048 and "FUN_6f04a770" in f048,
       "FUN_6f048c10 = file load primitive (Storm 279 face)")
    nr4, _, _ = nr_of(raws["d"]["results"][4])
    callers048 = json.dumps(nr4)
    for c in ("0x6f17c020", "0x6f1c0710", "0x6f1ccd70"):
        ok(c in callers048, "FUN_6f048c10 caller " + c)
    emit("   FUN_6f048c10 callers (10): " + ", ".join(nr4))
    nrd1, _, _ = nr_of(raws["d"]["results"][1])
    emit("   FUN_6f17bdf0 callers (17+): " + ", ".join(nr4 if False else nrd1))

    # ---- §D8 failure face assembly
    emit("")
    emit("== §D8 FUN_6f17c020 load-failure face (assembly, raw d#15) ==")
    nrd15, _, _ = nr_of(raws["d"]["results"][15])
    asm = nrd15 if isinstance(nrd15, str) else nrd15.get("assembly", "")
    for anchor in ("CALL 0x6f048c10", "TEST EAX, EAX", "JZ 0x6f17c131",
                   "MOV EDX, 0x6f9644cc", "CALL 0x6f04f1c0",
                   "PUSH 0x64", "PUSH 0x68", "CALL 0x6f17ac40", "CALL 0x6f17aa40"):
        ok(anchor in asm, "asm anchor " + anchor)
    emit("   0x6f17c09b CALL FUN_6f048c10 -> TEST EAX,EAX -> JZ 0x6f17c131:")
    emit("   fail path skips ctor/cleanup-registration, falls to epilogue with EAX=0;")
    emit("   success: ESI=ctor result (FUN_6f17ac40 SLK 0x64B / FUN_6f17aa40 .db 0x68B,")
    emit("   alloc tag \"HDATABASE\"@0x6f9644cc), FUN_6f17cb90 fixup + FUN_6f04f1c0")
    emit("   registration, EAX = registered handle; alloc-fail: XOR ESI,ESI -> handle 0")

    emit("")
    emit("== §X key pseudocode excerpts (verbatim from raw d/e/f) ==")
    emit("---- FUN_6f6f0e30 (HM3W reader gate, raw e#0) ----")
    for ln in (b_read or "").splitlines():
        if ln.strip():
            emit("   " + ln.rstrip())
    emit("---- FUN_6f6e8520 (walk callback dispatcher, raw f#0) ----")
    for ln in (disp or "").splitlines():
        if ln.strip():
            emit("   " + ln.rstrip())
    emit("---- FUN_6f6955f0 factory switch (vtable lines only, raw f#0) ----")
    for ln in (fac or "").splitlines():
        if "::vftable" in ln or ln.strip().startswith("case") or "switch" in ln:
            emit("   " + ln.strip())
    emit("---- FUN_6f17c020 selector+load gate (pseudocode head, raw b#0) ----")
    pcb = body_of(nrb9, "0x6f68ea50")  # placeholder guard: raw b#0 not loaded here
    rawb0 = json.load(open(os.path.join(
        REPO, "evidence", "raw", "out-20261113121745-e0229b-bodies-cwz4.json"),
        encoding="utf-8"))
    nrb0, _, _ = nr_of(rawb0["results"][0])
    pcb = body_of(nrb0, "0x6f17c020")
    for ln in (pcb or "").splitlines():
        if any(k in ln for k in ("DAT_6f9645", "FUN_6f048c10", "FUN_6f17ac40",
                                 "FUN_6f17aa40", "Ordinal_401", "0x64", "0x68")):
            emit("   " + ln.strip())
    emit("")
    emit("-- asserts %d/%d --" % (P, P + F))
    with open(OUT, "wb") as fh:
        fh.write("\n".join(L).encode("utf-8") + b"\n")
    print("PASS=%d FAIL=%d" % (P, F))
    print("summary sha256 " + hashlib.sha256(
        "\n".join(L).encode("utf-8")).hexdigest())
    return 0 if F == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
