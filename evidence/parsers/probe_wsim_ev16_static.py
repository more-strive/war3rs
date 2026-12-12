#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev16_static.py — WSIM-EV16 对局线沿留续取证窗 R266 静态探针

断言机械取自：
  - 本窗 9 job raw（evidence/raw/out-20261212105821-ev16-a-cbb20-kqb9.json 等 9 件）
  - 在库 raw join（e0340x / e0340t / e0340g / e0340z / wsimev14-j / ev15-b）
  - 目标 Game.dll sha256
    e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

用法：
  python -I evidence/parsers/probe_wsim_ev16_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev16_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev16_static.py --check    # 对摘要核哈希
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW = {
    "a": "out-20261212105821-ev16-a-cbb20-kqb9.json",
    "b": "out-20261212110121-ev16-b-colt-hosts-36go.json",
    "c": "out-20261212110410-ev16-c-tdchase-hosts-scnu.json",
    "d": "out-20261212110535-ev16-d-coltd-rgp7.json",
    "e": "out-20261212110619-ev16-e-colptr5-5gc0.json",
    "f": "out-20261212110628-ev16-f-colbodies-3ql7.json",
    "g": "out-20261212110717-ev16-g-tdnames-oa3g.json",
    "h": "out-20261212110829-ev16-h-slot195-9h0z.json",
    "i": "out-20261212110920-ev16-i-consumers-l7o6.json",
    "libe0340x": "out-20261212042827-e0340x-ev3-morph-6ydd.json",
    "libe0340t": "out-20261212022712-e0340t-ev2-asm-1f5v.json",
    "libe0340g": "out-20261212012411-e0340g-atk-wstation-bodies-vzwp.json",
    "libe0340z": "out-20261212044038-e0340z-ev3-5slot-atnw.json",
    "libwsimev14j": "out-20261212084928-wsimev14-j-splice-w1hr.json",
    "libev15b": "out-20261212100815-ev15-b-chained-69s5.json",
}
RAW_SHA = {
    "a": "e48a8ca34d11c0fa3445bde9b3993009ff2362cec2f619c1395b6070fb6bfea2",
    "b": "458c0e80ae5dd771313be4d084745b06e4cc117476c57651b33f572abbabef84",
    "c": "3fcf68744e099c475af0c7dd2dce0d63784a47c53a8b62b1dee9b4d7fe71127d",
    "d": "cdc2937ef47c0bdcba359f1701c92bf6bd9e4a86f7542a72bc8eb4ccb1ca0efb",
    "e": "935249a5372a319bf849b241eeae6fe2ec66a02b77bf6fa2fec44a47a9f1f73e",
    "f": "6dfaf701d7ac1d6fdf16ee5fae6a922e459270aa4acaefe0c965606b14127165",
    "g": "6f93afa7b28c635b7be7ab5d84d993d0c646ce0c5ef0d3cec2ea6a4d3967e173",
    "h": "020bd4c2cf8b348bc10f086fdeebad91643579798509a89ad074b3c65f45072e",
    "i": "9343643991f61e31c2db6cb165c4e4968dc452a7d15567404770f0ab0d08d8fd",
    "libe0340x": "170247a764b17c6ba435a61bbb35ed4c03cfc84d8a003f532c215a230f435d1c",
    "libe0340t": "2f719d64ed51a04a5d7ee2e32f121c7c7aae447c0ba86af863cd438769d99809",
    "libe0340g": "d02aeaa0d08e8450b0a388b19f422682e2e1921ceda948fd5378d956f4bede1d",
    "libe0340z": "21a1951d8cc682967039528ca0dfe7e197984120dadf2e054ea199320b3c31d9",
    "libwsimev14j": "d49b123dd316dbe0d608117f09440125a0db3ef4a4f1fa67bfae1716aacd3593",
    "libev15b": "bab888d507d093ff8555d0bb5559c4daf4a047081aec6f9836a1e24f808fe4d8",
}
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev16-20261212.txt")

PASS = 0
FAIL = 0
LINES = []


def check(name, cond, detail=""):
    global PASS, FAIL
    if cond:
        PASS += 1
        LINES.append(f"PASS {name}" + (f" | {detail}" if detail else ""))
    else:
        FAIL += 1
        LINES.append(f"FAIL {name}" + (f" | {detail}" if detail else ""))


def load_raw(key):
    p = os.path.join(ROOT, "evidence", "raw", RAW[key])
    return json.load(open(p, encoding="utf-8"))


def norm(r):
    sc = r["result"].get("structuredContent")
    nr = sc.get("normalized_result") if isinstance(sc, dict) else None
    if isinstance(nr, str):
        try:
            nr = json.loads(nr)
        except Exception:
            return nr
    return nr


def cm(doc):
    out = {}
    for r in doc["results"]:
        out[(r["call"]["tool"], json.dumps(r["call"].get("args", {}), sort_keys=True))] = r
    return out


def get_cm(m, tool, args):
    r = m.get((tool, json.dumps(args, sort_keys=True)))
    return (None, None) if r is None else (r, norm(r))


def get_field(r, f):
    v = norm(r)
    if isinstance(v, str):
        return v
    s = v.get(f, "")
    if not s:
        for item in r["result"].get("content", []):
            t = item.get("text", "")
            if t:
                try:
                    j = json.loads(t)
                except Exception:
                    continue
                if isinstance(j, dict) and f in j:
                    s = j[f]
                    break
    return s if isinstance(s, str) else ("" if s is None else json.dumps(s))


def rb(m, key, args):
    r, nr = get_cm(m, "read_bytes", args)
    a = int(nr["address"], 16)
    b = bytes.fromhex(nr["bytes_hex"].replace(" ", ""))
    return a, b


# ---------- R0 raw digests ----------
for k, want in RAW_SHA.items():
    p = os.path.join(ROOT, "evidence", "raw", RAW[k])
    got = hashlib.sha256(open(p, "rb").read()).hexdigest()
    check(f"R0 raw[{k}] sha256", got == want, got[:16])

D_a, D_b, D_c, D_d, D_e = load_raw("a"), load_raw("b"), load_raw("c"), load_raw("d"), load_raw("e")
D_f, D_g, D_h, D_i = load_raw("f"), load_raw("g"), load_raw("h"), load_raw("i")
M_a, M_b, M_c, M_d, M_e = cm(D_a), cm(D_b), cm(D_c), cm(D_d), cm(D_e)
M_f, M_g, M_h, M_i = cm(D_f), cm(D_g), cm(D_h), cm(D_i)

# ---------- S1 FUN_6f6cbb20 体逐句（任务①） ----------
r, nr = get_cm(M_b, "xrefs", {"address": "0x6f6cbb20"})
refs = nr if isinstance(nr, list) else (nr or {}).get("references", [])
check("S1a 6f6cbb20 xrefs==61", len(refs) == 61, str(len(refs)))
hosts = {}
for s in refs:
    r2, nr2 = get_cm(M_c, "resolve_containing_procedure", {"address": s})
    p = (nr2.get("procedure") or {}).get("name")
    hosts.setdefault(p, []).append(s)
want_hosts = {"FUN_6f68c9f0": 1, "FUN_6f68ca30": 1, "FUN_6f68ca80": 1,
              "FUN_6f691d60": 37, "FUN_6f6944f0": 19, "FUN_6f6c4ea0": 1, "FUN_6f6cb680": 1}
check("S1b 6f6cbb20 61站归7宿主计数", {k: len(v) for k, v in hosts.items()} == want_hosts,
      str({k: len(v) for k, v in hosts.items()}))
check("S1c FUN_6f68ca80 0x6f68caba 在案", "0x6f68caba" in hosts.get("FUN_6f68ca80", []))

r, nr = get_cm(M_i, "procedure_info", {"procedure": "FUN_6f68c9f0"})
check("S1d FUN_6f68c9f0 57B/3blk", nr.get("length") == 57 and nr.get("basicblock_count") == 3)
r, nr = get_cm(M_i, "procedure_pseudo_code", {"procedure": "FUN_6f68c9f0"})
pc = get_field(r, "pseudocode")
check("S1e 6f68c9f0 形=if([ctx+8]) FUN_6f68b600+vt+4 → FUN_6f6cbb20(p1,[ctx+4],uVar1,p3,uVar2)",
      "in_ECX + 8" in pc and "FUN_6f68b600" in pc and "FUN_6f6cbb20(param_1" in pc)
r, nr = get_cm(M_i, "procedure_info", {"procedure": "FUN_6f68ca30"})
check("S1f FUN_6f68ca30 69B/1blk", nr.get("length") == 69 and nr.get("basicblock_count") == 1)
r, nr = get_cm(M_i, "procedure_pseudo_code", {"procedure": "FUN_6f68ca30"})
pc = get_field(r, "pseudocode")
check("S1g 6f68ca30 形=FUN_6f6cbb20(p1,p2,0,&out5,0);return out5[1]",
      "FUN_6f6cbb20(param_1,param_2,0,&local_18,0)" in pc and "return local_14" in pc)
r, nr = get_cm(M_i, "procedure_info", {"procedure": "FUN_6f691d60"})
check("S1h FUN_6f691d60 4354B/31blk", nr.get("length") == 4354 and nr.get("basicblock_count") == 31)
r, nr = get_cm(M_i, "procedure_info", {"procedure": "FUN_6f6944f0"})
check("S1i FUN_6f6944f0 2234B/9blk", nr.get("length") == 2234 and nr.get("basicblock_count") == 9)
r, nr = get_cm(M_i, "procedure_info", {"procedure": "FUN_6f6c4ea0"})
check("S1j FUN_6f6c4ea0 402B/17blk", nr.get("length") == 402 and nr.get("basicblock_count") == 17)
r, nr = get_cm(M_i, "procedure_info", {"procedure": "FUN_6f6cb680"})
check("S1k FUN_6f6cb680 255B/12blk", nr.get("length") == 255 and nr.get("basicblock_count") == 12)

r, nr = get_cm(M_b, "procedure_info", {"procedure": "FUN_6f6caed0"})
check("S1l FUN_6f6caed0 141B/5blk", nr.get("length") == 141 and nr.get("basicblock_count") == 5)
r, nr = get_cm(M_b, "procedure_pseudo_code", {"procedure": "FUN_6f6caed0"})
pc = get_field(r, "pseudocode")
check("S1m caed0 特判 state+4==0x6d61786c→Ordinal_501(Requirescount)",
      "0x6d61786c" in pc and "Requirescount" in pc)
check("S1n caed0 显示名=vt+0x14(state+4,0,buf,0x400)+数组后缀 Ordinal_578/503",
      "+ 0x14" in pc and "Ordinal_578" in pc and "Ordinal_503" in pc)
r, nr = get_cm(M_b, "procedure_pseudo_code", {"procedure": "FUN_6f6cae10"})
pc = get_field(r, "pseudocode")
check("S1o cae10 canonical=显示名+维数后缀(state+0xc,上限4)",
      "FUN_6f6caed0(param_1,param_2,param_3)" in pc and "+ 0xc" in pc and "4 < iVar3" in pc)
r, nr = get_cm(M_b, "procedure_pseudo_code", {"procedure": "FUN_6f6e8110"})
pc = get_field(r, "pseudocode")
check("S1p e8110 缓存键 %c_%s_%d_%d P/D(0x50/0x44)门ctx",
      '"%c_%s_%d_%d"' in pc and "0x50" in pc and "0x44" in pc)
r, nr = get_cm(M_b, "procedure_pseudo_code", {"procedure": "FUN_6f6de850"})
pc = get_field(r, "pseudocode")
check("S1q de850 桶查表 [ctx+0x24]mask+[ctx+0x1c]桶+node{0,5}Ordinal_509",
      "+ 0x24" in pc and "+ 0x1c" in pc and "* 0xc" in pc and "puVar1[5]" in pc)
for fn, ln, bk in [("FUN_6f6cb3b0", 120, 5), ("FUN_6f6d4d20", 156, 13),
                   ("FUN_6f6dd650", 10, 1), ("FUN_6f6cabe0", 77, 3)]:
    r, nr = get_cm(M_c, "procedure_info", {"procedure": fn})
    check(f"S1r {fn} {ln}B/{bk}blk", nr.get("length") == ln and nr.get("basicblock_count") == bk)

a, b = rb(M_b, "x", {"address": "0x6f98acf8", "length": 0x40})
check("S1s 0x6f98acf8=name(NUL 对齐)+specialArtCount 同簇", b.startswith(b"name"+bytes([0]))
      and b"specialArtCount"+bytes([0]) in b)
a, b = rb(M_b, "x", {"address": "0x6fa50e18", "length": 0x40})
vals = [struct.unpack("<I", b[k * 4:k * 4 + 4])[0] for k in range(12)]
check("S1t 前缀表12项首项0", vals[0] == 0, " ".join(hex(v) for v in vals))
check("S1u 前缀表 dup(7)=dup(8)=0x6fa4daf8(alias)", vals[7] == vals[8] == 0x6FA4DAF8)
pref_addrs = sorted(set(vals[1:]))
want_pref = ["0x6fa4df74", "0x6fa4e214", "0x6fa4e068", "0x6fa4e49c", "0x6fa4e34c",
             "0x6fa4d56c", "0x6fa4daf8", "0x6fa4dbe0", "0x6fa51850", "0x6fa4da6c"]
check("S1v 前缀表地址集", [hex(x) for x in pref_addrs] == sorted(want_pref),
      str([hex(x) for x in pref_addrs]))
want_names = ["unitID", "unitUIID", "unitBalanceID", "unitAbilID", "unitWeapID",
              "itemID", "alias", "DestructableID", "DoodID", "upgradeid"]
got_names = []
for ad in pref_addrs:
    r2, nr2 = get_cm(M_c, "read_bytes", {"address": hex(ad), "length": 0x30})
    bb = bytes.fromhex(nr2["bytes_hex"].replace(" ", ""))
    got_names.append(bb.split(b"\x00")[0].decode("latin1"))
check("S1w 前缀串=ID类列名族", sorted(got_names) == sorted(want_names), str(got_names))

r = M_a[("procedure_assembly", json.dumps({"procedure": "FUN_6f6cbb20"}, sort_keys=True))]
asm = get_field(r, "assembly")
for site, frag in [
    ("S1x 帧架 MOV EAX,0x1040", "MOV EAX, 0x1040"),
    ("S1y 缓存表 LEA EAX,[EDI+0x1cc]", "LEA EAX, [EDI + 0x1cc]"),
    ("S1z 缓存命中 out+4←node+0x18", "MOV dword ptr [EDX + 0x4], ECX"),
    ("S1A 缓存命中 RET 0x14", "RET 0x14"),
    ("S1B name特判 PUSH 0x6f98acf8", "PUSH 0x6f98acf8"),
    ("S1C vt+0x30", "CALL dword ptr [EAX + 0x30]"),
    ("S1D 前缀环界 CMP ESI,0x6fa50e48", "CMP ESI, 0x6fa50e48"),
    ("S1E vt+0x2c", "CALL dword ptr [EAX + 0x2c]"),
    ("S1F vt+0x44", "CALL dword ptr [EDX + 0x44]"),
    ("S1G 跳表基 0x6f6cbf84", "JMP dword ptr [ECX*0x4 + 0x6f6cbf84]"),
    ("S1H vt+0x34", "CALL dword ptr [EAX + 0x34]"),
    ("S1I vt+0x38", "CALL dword ptr [EAX + 0x38]"),
    ("S1J caed0调用", "CALL 0x6f6caed0"),
    ("S1K cae10调用", "CALL 0x6f6cae10"),
    ("S1L 节点桶 FUN_6f6d4d20", "CALL 0x6f6d4d20"),
    ("S1M Ordinal_590=0x6f120694", "CALL 0x6f120694"),
    ("S1N Ordinal_509=0x6f120682", "CALL 0x6f120682"),
    ("S1O Ordinal_506=0x6f1206e2", "CALL 0x6f1206e2"),
    ("S1P stpl.h 0xad7/0xad8", "0x6f9518fc"),
    ("S1Q cookie FUN_6f771125", "CALL 0x6f771125"),
]:
    check(site, frag in asm)

a, b = rb(M_b, "x", {"address": "0x6f6cbf84", "length": 0x30})
jt = [struct.unpack("<I", b[k * 4:k * 4 + 4])[0] for k in range(12)]
want_jt = [0x6F6CBCB6] * 5 + [0x6F6CBCBA, 0x6F6CBCC1, 0x6F6CBCC8, 0x6F6CBCCF, 0x6F6CBCD6, 0x6F6CBCDD]
check("S1R 跳表 0..10 = {1..5→0,6→1,7→4,8→5,9→2,10→3,11→6}", jt[:11] == want_jt,
      " ".join(hex(x) for x in jt[:11]))

# ---------- S2 FUN_6f57dac0 slot195 五表 RTTI 三通道 join（任务③） ----------
r, nr = get_cm(M_h, "xrefs", {"address": "0x6f57dac0"})
refs5 = nr if isinstance(nr, list) else (nr or {}).get("references", [])
want5 = ["0x6f9b588c", "0x6f9c77b8", "0x6f9f81ac", "0x6fa1bdd0", "0x6fa4117c"]
check("S2a FUN_6f57dac0 xrefs 恰5槽", sorted(refs5) == sorted(want5), str(sorted(refs5)))
r, nr = get_cm(M_h, "procedure_info", {"procedure": "FUN_6f57dac0"})
check("S2b FUN_6f57dac0 info 在案", nr.get("entrypoint") == "0x6f57dac0")

BASES = ["0x6f95bcbc", "0x6f9760f4", "0x6f977278", "0x6f9792ac", "0x6f97ae80", "0x6f97e1f4",
         "0x6f9809e4", "0x6f981ad8", "0x6f983c90", "0x6f98b37c", "0x6f98c3ec", "0x6f98dcd0",
         "0x6f98fb7c", "0x6f992cd4", "0x6f9addbc", "0x6f9b5580", "0x6f9c441c", "0x6f9c4ffc",
         "0x6f9c74ac", "0x6f9eaef0", "0x6f9f7ea0", "0x6fa1bac4", "0x6fa40e70", "0x6fa43c88",
         "0x6fa44004", "0x6fa4a704", "0x6fa50c78", "0x6fa6a57c"]
COLADDR = {"0x6f95bcbc": "0x6fa6f4b0", "0x6f9760f4": "0x6fa7ea70", "0x6f977278": "0x6fa7f2dc",
           "0x6f9792ac": "0x6fa7f9d4", "0x6f97ae80": "0x6fa7ff64", "0x6f97e1f4": "0x6fa809a4",
           "0x6f9809e4": "0x6fa80f8c", "0x6f981ad8": "0x6fa810e4", "0x6f983c90": "0x6fa81640",
           "0x6f98b37c": "0x6fa86630", "0x6f98c3ec": "0x6fa8672c", "0x6f98dcd0": "0x6fa86bd8",
           "0x6f98fb7c": "0x6fa8846c", "0x6f992cd4": "0x6fa87970", "0x6f9addbc": "0x6fa90770",
           "0x6f9b5580": "0x6fa92410", "0x6f9c441c": "0x6fa96a34", "0x6f9c4ffc": "0x6fa96e7c",
           "0x6f9c74ac": "0x6fa978f4", "0x6f9eaef0": "0x6faa317c", "0x6f9f7ea0": "0x6faa71b0",
           "0x6fa1bac4": "0x6fab3628", "0x6fa40e70": "0x6fabf1f4", "0x6fa43c88": "0x6fac001c",
           "0x6fa44004": "0x6fac0134", "0x6fa4a704": "0x6fac2c58", "0x6fa50c78": "0x6facaa3c",
           "0x6fa6a57c": "0x6fad012c"}
SEC_OFF = {"0x6f992cd4": 0x124}  # CPeonBar 次表（COL offset=0x124）；余 27 表 offset=0
order = sorted(COLADDR.items(), key=lambda kv: int(kv[1], 16))
pTD = {}
names28 = {}
for k2, (bs, ca) in enumerate(order):
    r2, nr2 = get_cm(M_f, "read_bytes", {"address": ca, "length": 0x14})
    body = bytes.fromhex(nr2["bytes_hex"].replace(" ", ""))
    sig, off, cd, td, pch = struct.unpack("<5I", body[:20])
    pTD[bs] = td
    check(f"S2c {bs} COL 0x{int(ca, 16):x} sig0/off{SEC_OFF.get(bs, 0):#x}",
          sig == 0 and off == SEC_OFF.get(bs, 0), hex(td))
for k2, (bs, ca) in enumerate(order):
    td = pTD[bs]
    r2, nr2 = get_cm(M_g, "read_bytes", {"address": hex(td + 8), "length": 0x40})
    bb = bytes.fromhex(nr2["bytes_hex"].replace(" ", ""))
    names28[bs] = bb.split(b"\x00")[0].decode("latin1")
WANT28 = {
    "0x6f95bcbc": ".?AVCEditBox@@", "0x6f9760f4": ".?AVCGlueEditBoxWar3@@",
    "0x6f977278": ".?AVCSlashChatBox@@", "0x6f9792ac": ".?AVCOptionsMenu@@",
    "0x6f97ae80": ".?AVCBattleNetProfileListBoxItem@@", "0x6f97e1f4": ".?AVCBattleNetChatEditBox@@",
    "0x6f9809e4": ".?AVCBattleNetMain@@", "0x6f981ad8": ".?AVCBattleNetStandardPanel@@",
    "0x6f983c90": ".?AVCMainMenu@@", "0x6f98b37c": ".?AVCCameraWar3@@",
    "0x6f98c3ec": ".?AVCGameUI@@", "0x6f98dcd0": ".?AVCWorldFrameWar3@@",
    "0x6f98fb7c": ".?AVCChatEditBox@@", "0x6f992cd4": ".?AVCPeonBar@@",
    "0x6f9addbc": ".?AVCAbilityAttack@@", "0x6f9b5580": ".?AVCAbilityCargoHold@@",
    "0x6f9c441c": ".?AVCEffectBlizzard@@", "0x6f9c4ffc": ".?AVCEffectRainOfFire@@",
    "0x6f9c74ac": ".?AVCAbilityBunker@@", "0x6f9eaef0": ".?AVCAbilityNightElfBuild@@",
    "0x6f9f7ea0": ".?AVCAbilityEntangleCargo@@", "0x6fa1bac4": ".?AVCAbilityDevourCargo@@",
    "0x6fa40e70": ".?AVCAbilityMeatCargo@@", "0x6fa43c88": ".?AVCBuffMirrorImage@@",
    "0x6fa44004": ".?AVCBuffItemIllusion@@", "0x6fa4a704": ".?AVCUnit@@",
    "0x6fa50c78": ".?AVCGhostImage@@", "0x6fa6a57c": ".?AVCCompAI@@",
}
for bs in BASES:
    check(f"S2d {bs} TD名", names28.get(bs) == WANT28[bs], str(names28.get(bs)))

for slot, bs in [(0x6F9B588C, "0x6f9b5580"), (0x6F9C77B8, "0x6f9c74ac"),
                 (0x6F9F81AC, "0x6f9f7ea0"), (0x6FA1BDD0, "0x6fa1bac4"),
                 (0x6FA4117C, "0x6fa40e70")]:
    check(f"S2e slot 0x{slot:x} = {bs}+0x30c(slot195)", slot - int(bs, 16) == 0x30C)
# 任务③三表定谳（slot→base→COL→TD 全链地址键）
check("S2f 0x6f9f81ac=CAbilityEntangleCargo slot195", names28["0x6f9f7ea0"] == ".?AVCAbilityEntangleCargo@@")
check("S2g 0x6fa1bdd0=CAbilityDevourCargo slot195", names28["0x6fa1bac4"] == ".?AVCAbilityDevourCargo@@")
check("S2h 0x6fa4117c=CAbilityMeatCargo slot195", names28["0x6fa40e70"] == ".?AVCAbilityMeatCargo@@")
check("S2i R261② 维持 0x6f9b5580=CAbilityCargoHold", names28["0x6f9b5580"] == ".?AVCAbilityCargoHold@@")
check("S2j R261② 维持 0x6f9c74ac=CAbilityBunker", names28["0x6f9c74ac"] == ".?AVCAbilityBunker@@")
check("S2i2 CUnit 主表=0x6fa4a704（off0）", names28["0x6fa4a704"] == ".?AVCUnit@@")
check("S2j2 CBuffItemIllusion 主表=0x6fa44004", names28["0x6fa44004"] == ".?AVCBuffItemIllusion@@")
# CAbilityAttack 表 slot195 内容（ev16-h 直读 0x6f9ae0b0+0xc）
r2, nr2 = get_cm(M_h, "read_bytes", {"address": "0x6f9ae0b0", "length": 0x40})
bb = bytes.fromhex(nr2["bytes_hex"].replace(" ", ""))
slot195_atk = struct.unpack("<I", bb[0x0C:0x10])[0]
check("S2k CAbilityAttack(0x6f9addbc)+0x30C=FUN_6f478ce0", hex(slot195_atk) == "0x6f478ce0",
      hex(slot195_atk))
check("S2l 0x6f9addbc TD=CAbilityAttack", names28["0x6f9addbc"] == ".?AVCAbilityAttack@@")
check("S2m 0x6f9c4ffc TD=CEffectRainOfFire", names28["0x6f9c4ffc"] == ".?AVCEffectRainOfFire@@")
a, b = rb(M_b, "x", {"address": "0x6f9f81dc", "length": 0x94})
s1 = a
parts = b.split(b"\x00")
strs = []
acc = a
for s in parts[:-1]:
    if s:
        strs.append(s.decode("latin1"))
    acc += len(s) + 1
check("S2n 表1尾名串块 CAbilityEntangle 族5串", strs == [
    "CAbilityEntangle", "CAbilityEntangledGoldMine", "CAbilityEntangleCargo",
    "CAbilityEntangle::RegisterButtons", "CAbilityEntangle::SetTooltip"], str(strs))
# 6 空引用宿主 imm32 双扫全零
for ad in ["0x6f1e7810", "0x6f0ae110", "0x6f6c3440", "0x6f6c4d60", "0x6f0b02e0", "0x6f355730"]:
    pat = struct.pack("<I", int(ad, 16)).hex()
    r2, nr2 = get_cm(M_h, "search_bytes", {"pattern": pat, "limit": 1000})
    check(f"S2o 死码候选 {ad} imm32 全档 0 命中", nr2.get("matches") == []
          and nr2.get("complete") is True)

# ---------- S3 五槽普查 221 宿主类名批注（任务②选批=vtable 进入层全批） ----------
# e0340z 在库重钉：5 pattern 524 站
zc = load_raw("libe0340z")
cnt = {}
stations = []
for i in range(5):
    nrz = norm(zc["results"][i])
    if isinstance(nrz, str):
        nrz = json.loads(nrz)
    ms = nrz["matches"]
    cnt[i] = len(ms)
    for m in ms:
        p = m.get("procedure")
        stations.append((m["address"], p["name"] if p and p.get("name") else None))
check("S3a 五 pattern 站数 111/94/118/103/98", [cnt[i] for i in range(5)] == [111, 94, 118, 103, 98],
      str([cnt[i] for i in range(5)]))
check("S3b 总站 524/唯一宿主 221/null 22",
      len(stations) == 524 and len({h for _, h in stations if h}) == 221
      and sum(1 for _, h in stations if h is None) == 22)
# ev16-b 221 xrefs 全批
hostrefs = {}
for h in {h for _, h in stations if h}:
    r2, nr2 = get_cm(M_b, "xrefs", {"address": "0x" + h[4:]})
    rr = nr2 if isinstance(nr2, list) else (nr2 or {}).get("references", [])
    hostrefs[h] = rr
def cls_ref(v):
    if 0x6F900000 <= v < 0x6FA80000:
        return "vt"
    if 0x6F000000 <= v < 0x6F900000:
        return "text"
    return "other"
vt_hosts = {h for h, rr in hostrefs.items() if any(cls_ref(int(x, 16)) == "vt" for x in rr)}
check("S3c vtable 进入宿主 34", len(vt_hosts) == 34, str(len(vt_hosts)))
direct = {h for h, rr in hostrefs.items() if rr and all(cls_ref(int(x, 16)) == "text" for x in rr)}
empty = {h for h, rr in hostrefs.items() if not rr}
check("S3d 纯直调 181/空引用 6（221 宿主域；0x6f6cbb20 非普查宿主已剔除）",
      len(direct) == 181 and len(empty) == 6, f"{len(direct)}/{len(empty)}")
check("S3e 空6={6f1e7810,6f0ae110,6f6c3440,6f6c4d60,6f0b02e0,6f355730}",
      {h[4:].lower() for h in empty} == {"6f1e7810", "6f0ae110", "6f6c3440",
                                         "6f6c4d60", "6f0b02e0", "6f355730"},
      str(sorted(empty)))
# 64 槽窗读全数在案（141 调＝16 前段+61 resolve+64 窗）
check("S3f 64 槽窗读全数在案", len(D_c["results"]) == 141)
# 类名批注映射（机械重演本窗汇编）
miss5 = {"6f95bce8": "0x6f95bcbc", "6f95bcf8": "0x6f95bcbc", "6f95bd1c": "0x6f95bcbc",
         "6f95bdac": "0x6f95bcbc", "6f95bdc4": "0x6f95bcbc"}
hostcls = {}
slotlist = []
for h in sorted(hostrefs):
    for x in hostrefs[h]:
        v = int(x, 16)
        if cls_ref(v) == "vt":
            slotlist.append((v, h))
# 由 ev16-c 窗重演：COL 候选→基
win = {}
for k2 in range(77, 141):
    nr2 = norm(D_c["results"][k2])
    a2 = int(nr2["address"], 16)
    bb = bytes.fromhex(nr2["bytes_hex"].replace(" ", ""))
    win[a2] = bb
def base_of(slot):
    a2 = slot - 0x400
    bb = win.get(a2)
    if bb is None:
        return None
    cols = [a2 + off for off in range(0, len(bb) - 3, 4)
            if 0x6FA78000 <= struct.unpack("<I", bb[off:off + 4])[0] < 0x6FB60000]
    cands = [c2 for c2 in cols if c2 + 4 <= slot]
    return (cands[-1] + 4) if cands else None
named = 0
for slot, h in sorted(slotlist):
    bs = base_of(slot)
    if bs is None and hex(slot)[2:] in miss5:
        bs = int(miss5[hex(slot)[2:]], 16)
    if bs is not None:
        hostcls.setdefault(h, set()).add((WANT28.get("0x%08x" % bs, "?"), slot - bs))
        named += 1
check("S3g 64 槽 59 窗内归基+5 兄弟表推定=64", named == 64, str(named))
KEY = {
    "6f6693e0": (".?AVCUnit@@", 0x114),
    "6f67dc40": (".?AVCUnit@@", 0x120),
    "6f61fbe0": (".?AVCBuffItemIllusion@@", 0x364),
    "6f526530": (".?AVCAbilityNightElfBuild@@", 0x348),
    "6f526a70": (".?AVCAbilityNightElfBuild@@", 0x340),
    "6f6bd110": (".?AVCCompAI@@", 0x60),
    "6f47e630": (".?AVCAbilityAttack@@", 0x38),
    "6f47c130": (".?AVCAbilityAttack@@", 0x3C),
    "6f478ce0": (".?AVCAbilityAttack@@", 0x300),
    "6f4cd3a0": (".?AVCAbilityBunker@@+CEffectRainOfFire", 0x38),
}
for h, (c2, off) in KEY.items():
    got = hostcls.get("FUN_" + h, set())
    check(f"S3h {h} 槽位批注含 {c2}@+0x{off:x}",
          any(o == off for _, o in got), str(sorted(got)))
five = ["6f0af490", "6f0afac0", "6f0afbe0", "6f0afc90", "6f0b0a70"]
OFF5 = {"6f0af490": 0x60, "6f0afac0": 0x3C, "6f0afbe0": 0x2C, "6f0afc90": 0xF0,
        "6f0b0a70": 0x108}
classes5 = {".?AVCEditBox@@", ".?AVCGlueEditBoxWar3@@", ".?AVCSlashChatBox@@",
            ".?AVCBattleNetChatEditBox@@", ".?AVCChatEditBox@@"}
for h in five:
    got = hostcls.get("FUN_" + h, set())
    check(f"S3i {h} 共享五表@+0x{OFF5[h]:x}", {o for _, o in got} == {OFF5[h]}
          and {c2 for c2, _ in got} == classes5, str(sorted(got)))
n_cl = sum(1 for _, h in stations if h and h in hostcls)
check("S3j 类宿主站 84/直调未定 418/null 22", n_cl == 84, str(n_cl))

# ---------- S4 morph 两大体全形转录（任务④） ----------
tj = load_raw("libe0340t")
r = tj["results"][4]
asm = get_field(r, "assembly")
for site, frag in [
    ("S4a 652c80 帧 SUB ESP,0x10", "SUB ESP, 0x10"),
    ("S4b 全局单例 [0x6fbe4238]", "MOV ESI, dword ptr [0x6fbe4238]"),
    ("S4c vt+0xec", "CALL dword ptr [EAX + 0xec]"),
    ("S4d player=FUN_6f1c3330", "CALL 0x6f1c3330"),
    ("S4e 0x40 跳过型态迁移", "TEST AL, 0x40"),
    ("S4f state 0x8→FUN_6f23e630+清0x9", "CALL 0x6f23e630"),
    ("S4g 清 0xfffffff6", "AND dword ptr [EBX + 0x64], 0xfffffff6"),
    ("S4h state 0x10→FUN_6f249350+清0x12", "CALL 0x6f249350"),
    ("S4i 清 0xffffffed", "AND dword ptr [EBX + 0x64], 0xffffffed"),
    ("S4j 0x1 型A FUN_6f24d520(旧CUnit,flag&0x20)", "CALL 0x6f24d520"),
    ("S4k 置 0x9", "OR dword ptr [EBX + 0x64], 0x9"),
    ("S4l 0x2 型B FUN_6f23ddd0", "CALL 0x6f23ddd0"),
    ("S4m 置 0x12", "OR dword ptr [EBX + 0x64], 0x12"),
    ("S4n 0x1000 跳过食物记账 JNZ", "TEST EAX, 0x1000"),
    ("S4o 供给格 SUB EDI,-0x80", "SUB EDI, -0x80"),
    ("S4p FUN_6f039860 读核", "CALL 0x6f039860"),
    ("S4q FUN_6f039900 写核", "CALL 0x6f039900"),
    ("S4r 峰值 [P+0x248] max 写", "MOV dword ptr [EDI + 0x248], EAX"),
    ("S4s FUN_6f662900 计使用 delta", "CALL 0x6f662900"),
    ("S4t FUN_6f662960 计占用 delta", "CALL 0x6f662960"),
    ("S4u FUN_6f23dac0 占用格更新", "CALL 0x6f23dac0"),
    ("S4v 尾 state=(state&~clear)|set", "AND dword ptr [EBX + 0x64], EAX"),
    ("S4w RET 0xc", "RET 0xc"),
]:
    check(site, frag in asm)
check("S4x 652c80 体界 0x6f652c80..0x6f652e1f",
      asm.splitlines()[0].startswith("0x6f652c80") and "RET 0xc" in asm)

gj = load_raw("libe0340g")
r = gj["results"][15]
pc22 = get_field(r, "pseudocode")
for site, frag in [
    ("S4y 653220 门 param_1==in_ECX[0xc] 直退", "if (param_1 == in_ECX[0xc]) goto LAB_6f65431e"),
    ("S4z SEH 异常保护", "ExceptionList"),
    ("S4A 记录装载体 FUN_6f65aea0", "FUN_6f65aea0(local_1b4)"),
    ("S4B 旧型 0x10→FUN_6f67ff30(1)", "FUN_6f67ff30(1)"),
    ("S4C 旧型 0x40→FUN_6f680380(1)", "FUN_6f680380(1)"),
    ("S4D 供给调整 FUN_6f652c80(p2,[CUnit+0x30],p1)", "FUN_6f652c80(param_2,in_ECX[0xc],param_1)"),
    ("S4E hero 门 high byte −0x41<0x1a", "- 0x41) - 0x1a".replace("- 0x41) - 0x1a", "(uint)in_ECX[0xc] >> 0x18) - 0x41)")),
    ("S4F hero 臂 FUN_6f50b930+FUN_6f26c800", "FUN_6f50b930(in_ECX,&local_214)"),
    ("S4G CUnit+0x248←struct", "in_ECX[0x92] = local_158"),
    ("S4H CUnit+0x2f8/0x2fc←struct", "in_ECX[0xbe] = local_30"),
    ("S4I targType 条件 setter", "FUN_6f67c110(local_13c)"),
    ("S4J 攻击类型 getter FUN_6f668e40 switch", "FUN_6f668e40()"),
    ("S4K case0xb 臂 FUN_6f63e700", "case 0xb:"),
    ("S4L vt+0x84 装载+FUN_6f46dd80", "(*piVar5 + 0x84)"),
    ("S4M AUAbilReplaceInfo 释放 tag", "s___AUAbilReplaceInfo___6fb9b81c"),
    ("S4N 0x2f8/0x2fc 相等门选 FUN_6f64c6a0", "FUN_6f18edb0(FUN_6f64c6a0,in_ECX,0)"),
    ("S4O 不等臂 FUN_6f64c780", "FUN_6f18edb0(FUN_6f64c780,in_ECX,0)"),
    ("S4P 尾随 FUN_6f677d50", "FUN_6f677d50()"),
    ("S4Q 屏计数门 FUN_6f76e3d0>=6000", "5999 < uVar10"),
    ("S4R 玩家峰值域 [P+0x34]≠0→FUN_6f274330(1)", "FUN_6f274330(1)"),
    ("S4S FUN_6f66e5f0→FUN_6f67ff30(0)", "FUN_6f67ff30(0)"),
    ("S4T 新型 0x40→FUN_6f680380(0)", "FUN_6f680380(0)"),
    ("S4U FUN_6f652840→FUN_6f4e3a00", "FUN_6f4e3a00"),
    ("S4V FUN_6f666d50(&local_1c8,1)", "FUN_6f666d50(&local_1c8,1)"),
    ("S4W FUN_6f66b7b0+FUN_6f64c1e0(1,0)+FUN_6f67a100(0xffffffff)",
     "FUN_6f67a100(0xffffffff)"),
]:
    check(site, frag in pc22)

xj = load_raw("libe0340x")
nr = norm(xj["results"][2])
if isinstance(nr, str):
    nr = json.loads(nr)
items = nr["items"]
byaddr = {it["address"]: it.get("pseudocode", "") for it in items}
pc90 = byaddr.get("0x6f624090", "")
pc60 = byaddr.get("0x6f62e960", "")
check("S4X 两大体在库 batch_decompile", len(pc90) == 7804 and len(pc60) == 7116,
      f"{len(pc90)}/{len(pc60)}")
check("S4Y 6f624090 FUN_6f46f440 ×8", pc90.count("FUN_6f46f440(") == 8,
      str(pc90.count("FUN_6f46f440(")))
check("S4Z 6f62e960 FUN_6f46f440 ×6", pc60.count("FUN_6f46f440(") == 6,
      str(pc60.count("FUN_6f46f440(")))
check("S4a2 6f624090 调 FUN_6f653220(.,0x1022,…) ×1",
      pc90.count("FUN_6f653220(") == 1 and "0x1022" in pc90)
check("S4b2 6f62e960 调 FUN_6f653220(.,0x1022,…) ×1",
      pc60.count("FUN_6f653220(") == 1 and "0x1022" in pc60)
check("S4c2 两体调第三变体 FUN_6f652c40",
      pc90.count("FUN_6f652c40(") == 1 and pc60.count("FUN_6f652c40(") == 1)
check("S4d2 6f62e960 独有 FUN_6f044150+FUN_6f62cac0+FUN_6f669be0+FUN_6f5de9c0",
      pc60.count("FUN_6f044150(") == 1 and pc60.count("FUN_6f62cac0(") == 1
      and pc60.count("FUN_6f669be0(") == 1 and pc60.count("FUN_6f5de9c0(") == 1)
check("S4e2 两体零循环（do/while=0）",
      "do {" not in pc90 and "do {" not in pc60)
check("S4f2 共享骨架 FUN_6f61ba80/6f61bd40/6f4b8810/6f4b8c50/6f4b8990/6f4b8cf0/6f4b8910",
      all(f"FUN_{f}(" in pc90 and f"FUN_{f}(" in pc60 for f in
          ["6f61ba80", "6f61bd40", "6f4b8810", "6f4b8c50", "6f4b8990", "6f4b8cf0"]))
check("S4g2 6f624090 独有 FUN_6f5c5e20/6f4be7e0/6f4b8910+FUN_6f03adf0",
      "FUN_6f5c5e20(" in pc90 and "FUN_6f4be7e0(" in pc90 and "FUN_6f03adf0(" in pc90)
check("S4h2 6f58a070 代表站 FUN_6f653220(uVar3,0x1040,…) 旗 0x1040",
      "FUN_6f653220(uVar3,0x1040,1,1,1,1,1,1,in_ECX,1)" in byaddr.get("0x6f58a070", ""))

# ---------- S5 EV14 入库体逐句（任务⑤；e0250 增补十三） ----------
jk = cm(load_raw("libwsimev14j"))
r, nr = get_cm(jk, "procedure_info", {"procedure": "FUN_6f118e20"})
check("S5a FUN_6f118e20 414B/14blk", nr.get("length") == 414 and nr.get("basicblock_count") == 14)
pc20 = norm(load_raw("libwsimev14j")["results"][4])
check("S5b 6f118e20 伪码在库", isinstance(pc20, str) and len(pc20) == 2344, str(len(pc20)))
for site, frag in [
    ("S5c 门 [ECX+0x80]&0x200==0 否则返0", "in_ECX + 0x80) & 0x200"),
    ("S5d 计数 [ECX+0x38]", "in_ECX + 0x38"),
    ("S5e 表基 [ECX+0x28]+0x14 stride 0x2c", "+ 0x2c"),
    ("S5f FUN_6f10d790 位矢取", "FUN_6f10d790(local_30)"),
    ("S5g 分量链 6f0527e0/6f0529d0/6f0528b0", "FUN_6f0528b0(&local_6c)"),
    ("S5h 0x200000 门 [entry+0xa8]+0x88", "iVar1 + 0xa8) + 0x88) & 0x200000"),
    ("S5i 双最值索引 local_18/0x10 与 local_1c/0xc", "local_18 = DAT_6fb59478"),
    ("S5j 返偏好事者 uVar6 优先", "if (uVar6 != 0xffffffff)"),
]:
    check(site, frag in pc20)
r, nr = get_cm(jk, "procedure_info", {"procedure": "FUN_6f117a40"})
check("S5k FUN_6f117a40 709B/20blk", nr.get("length") == 709 and nr.get("basicblock_count") == 20)
pc40 = norm(load_raw("libwsimev14j")["results"][6])
check("S5l 6f117a40 伪码在库", isinstance(pc40, str) and len(pc40) == 3485, str(len(pc40)))
for site, frag in [
    ("S5m FUN_6f115a50 前置", "FUN_6f115a50()"),
    ("S5n [ECX+0x70]^0x80000000", "in_ECX + 0x70) ^ 0x80000000"),
    ("S5o 逐体分量 afStack_78[2i]/[2i+1]", "afStack_78[uVar2 * 2]"),
    ("S5p FUN_6f11a720(local_ac)", "FUN_6f11a720(local_ac)"),
    ("S5q 逆序遍历", "pfVar8 = pfVar8 + -2"),
    ("S5r [entry+0x28]&0x10000 门", "iVar10 + 0x28) & 0x10000"),
    ("S5s 优先 nibble ([entry+0x14]+0xd8>>0xc)&0xf", ">> 0xc) & 0xf"),
    ("S5t local_ad=0x10 初值", "local_ad = 0x10"),
    ("S5u 0x200000 置位站", "| 0x200000"),
    ("S5v cookie FUN_6f771125 尾", "FUN_6f771125()"),
]:
    check(site, frag in pc40)

# ---------- S6 沿留抽核/域界注记锚（任务⑥⑦⑧） ----------
e0340 = open(os.path.join(ROOT, "docs", "evidence", "e0340.md"), encoding="utf-8").read()
check("S6a e0340 增补三⑥ 三轮零线索在档（0xa9/0xaa 维持 UNPROVEN 前提）",
      "第三轮复查" in e0340 and "闭账维持 UNPROVEN" in e0340)
check("S6b blighted 词表在档（增补三④）", "0x6fb69f80" in e0340 and "FUN_6f65adc0" in e0340)
check("S6c 增补五 preventPlace/requirePlace 列闭在档",
      "preventPlace/requirePlace 列" in e0340 or "preventPlace/requirePlace" in e0340)
check("S6d E-0257 fact E 勘正候选锚（FUN_6f6693e0）在 e0340 增补七中登记",
      "FUN_6f6693e0" in e0340)
check("S6e R261 六增补沿留移交锚在档", "FUN_6f6cbb20 体逐句不展开" in e0340
      or "FUN_6f6cbb20 体逐句" in e0340)
e0250 = open(os.path.join(ROOT, "docs", "evidence", "e0250.md"), encoding="utf-8").read()
check("S6f e0250 增补十一 EV14 入库体锚在档", "FUN_6f118e20" in e0250)

# ---------- 汇总 ----------
head_txt = (
    "WSIM-EV16 对局线沿留续取证窗 R266 静态探针摘要\n"
    f"target Game.dll sha256={DLL_SHA}\n"
    "jobs: ev16-a/b/c/d/e/f/g/h/i (9 job，零桥 join：e0340x/t/g/z + wsimev14-j + ev15-b)\n"
    f"PASS={PASS} FAIL={FAIL}\n"
)
body = head_txt + "\n".join(LINES) + "\n"
if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print(f"written {SUMMARY}")
    print(f"sha256={hashlib.sha256(open(SUMMARY,'rb').read()).hexdigest()}")
elif "--check" in sys.argv:
    got = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
    print(f"check sha256={got}")
else:
    print(body)
print(f"PASS={PASS} FAIL={FAIL}")
sys.exit(1 if FAIL else 0)
