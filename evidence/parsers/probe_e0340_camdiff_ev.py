# -*- coding: utf-8 -*-
"""BATTLE-CASTDIFF-EV 探针：FUN_6f346440/FUN_6f344420 两瞬移面 own-body 全 SEQ＋逐位对拍＋caller 谱（R586）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-castdiff-ev-r586/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0340_camdiff_ev.py [--write|--check]
"""
import difflib
import hashlib
import json
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0340-camdiff-ev.txt"
SUMMARY_TAG = "CAMDIFF-EV"
PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))
tsec = [x for x in secs if x[0] == ".text"][0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
traw = data[toff : toff + trsize]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (
    b"\x55\x8b\xec",
    b"\x56\x8b\xf1",
    b"\x53\x8b\xd9",
    b"\x56\x8b\xf2",
    b"\x8b\x4c\x24",
    b"\x6a\xff\x68",
)


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def starts_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def walk(va, maxb=16384):
    off0 = toff + (va - tva)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        hx = data[cur : cur + it.size].hex()
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip(), hx))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            if starts_prologue(nxt):
                note = f"{it.mnemonic}+prologue"
                break
            j = cur
            seamless = False
            probe = 0
            while probe < 24:
                if starts_prologue(data[j : j + 12]):
                    seamless = True
                    break
                if data[j] == 0xCC:
                    break
                probe += 1
                j += 1
            if seamless:
                note = f"{it.mnemonic}+seamless-prologue"
                break
    return ins, (va, va + (cur - off0)), note


def cond_targets_in_body(ins, s, e):
    bad = []
    for a, n, t, hx in ins:
        m = t.split(" ")[0]
        if m == "jmp":
            continue
        if m.startswith("j"):
            mm = re.match(r"0x([0-9a-f]+)$", t.split(" ")[-1])
            if mm:
                tgt = int(mm.group(1), 16)
                if not (s <= tgt < e):
                    bad.append((hex(a), t))
    return bad


ABS_RE = re.compile(r"0x[0-9a-f]{6,8}")


def norm(text):
    return ABS_RE.sub("@", text)


def abs_targets(text):
    return [int(x, 16) for x in ABS_RE.findall(text)]


def analyze_body(va):
    ins, ext, note = walk(va)
    s, e = ext
    return {
        "va": va,
        "start_hex": hex(s),
        "end_hex": hex(e),
        "bytes": e - s,
        "count": len(ins),
        "sha": hashlib.sha256(data[v2o(s) : v2o(e)]).hexdigest(),
        "head_hex": data[v2o(s) : v2o(s) + 16].hex(),
        "boundary": note,
        "cond_out": cond_targets_in_body(ins, s, e),
        "seq": [
            {"i": i, "addr": hex(a), "size": n, "text": t, "hex": hx}
            for i, (a, n, t, hx) in enumerate(ins)
        ],
        "tail_after": data[v2o(e) : v2o(e) + 8].hex(),
    }


def classify(pan, pos):
    sm = difflib.SequenceMatcher(a=[x["text"] for x in pan], b=[x["text"] for x in pos], autojunk=False)
    raw_pairs = []
    for blk in sm.get_matching_blocks():
        for k in range(blk.size):
            raw_pairs.append((blk.a + k, blk.b + k))
    raw_pairs.sort()
    sm2 = difflib.SequenceMatcher(a=[norm(x["text"]) for x in pan], b=[norm(x["text"]) for x in pos], autojunk=False)
    norm_pairs = []
    for blk in sm2.get_matching_blocks():
        for k in range(blk.size):
            norm_pairs.append((blk.a + k, blk.b + k))
    norm_pairs.sort()
    raw_set = set(raw_pairs)
    cls = {"raw_pairs": raw_pairs, "ident_bytes": [], "same_callee": [], "call_noise": []}
    for ai, bi in raw_pairs:
        cls["ident_bytes"].append((ai, bi))
    pan_calls = [(int(s["addr"], 16), abs_targets(s["text"])[0]) for s in pan if s["text"].startswith("call 0x")]
    pos_calls = [(int(s["addr"], 16), abs_targets(s["text"])[0]) for s in pos if s["text"].startswith("call 0x")]
    pos_by_tgt = {}
    for i, t in pos_calls:
        pos_by_tgt.setdefault(t, []).append(i)
    for i, t in pan_calls:
        for bi in pos_by_tgt.get(t, []):
            cls["same_callee"].append((i, bi, hex(t)))
    for ai, bi in norm_pairs:
        if (ai, bi) in raw_set:
            continue
        ta, tb = pan[ai], pos[bi]
        if ta["text"].startswith("call ") and tb["text"].startswith("call "):
            cls["call_noise"].append((ai, bi, ta["text"], tb["text"]))
    return cls, pan_calls, pos_calls


def callee_spec(seq):
    direct = []
    indirect = []
    for s in seq:
        if s["text"].startswith("call 0x"):
            direct.append([s["addr"], s["text"].split(" ")[1]])
        elif s["text"].startswith("call dword"):
            indirect.append(s["addr"])
    return {"direct": direct, "indirect": indirect}


IDX = {}
p = 0
while True:
    j = traw.find(b"\xe8", p)
    k = traw.find(b"\xe9", p)
    cands = [x for x in (j, k) if x >= 0]
    if not cands:
        break
    i = min(cands)
    p = i + 1
    if i + 5 > len(traw):
        continue
    site = tva + i
    tgt = (site + 5 + int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)) & 0xFFFFFFFF
    IDX.setdefault(tgt, []).append((site, traw[i]))


def e8c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE8)


def e9c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE9)


def is_termin_before(k):
    if k < 1:
        return False
    if data[k - 1] == 0xCC or data[k - 1] == 0xC3:
        return True
    if k >= 3 and data[k - 3] == 0xC2:
        return True
    if data[k - 1] == 0xE9 or (k >= 2 and data[k - 2] == 0xEB):
        return True
    return False


def verify(cand, site):
    ins, ext, note = walk(cand)
    s, e = ext
    if s <= site < e:
        return {"host": cand, "extent": [hex(s), hex(e)], "bytes": e - s, "boundary": note}
    return None


def host_of(site):
    k = toff + (site - tva)
    back = 0
    while k > toff and back < 0x20000:
        if is_termin_before(k) and starts_prologue(data[k : k + 12]):
            cand = tva + (k - toff)
            r = verify(cand, site)
            if r:
                return r
        k -= 1
        back += 1
    return None


def dword_refs(va, names=(".text", ".rdata", ".data")):
    pat = struct.pack("<I", va)
    res, start = [], 0
    while True:
        j = data.find(pat, start)
        if j < 0:
            break
        for nm, sva, v, rawo, rs in secs:
            if rawo <= j < rawo + rs and nm in names:
                res.append([nm, hex(sva + (j - rawo))])
                break
        start = j + 1
    return res


def rdf(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            b = data[raw + (va - sva) : raw + (va - sva) + 4]
            return struct.unpack("<f", b)[0]
    return None


R = {}
R["bodies"] = {"pan": analyze_body(0x6F344420), "pos": analyze_body(0x6F346440)}
R["paircls"], pan_calls, pos_calls = classify(R["bodies"]["pan"]["seq"], R["bodies"]["pos"]["seq"])
R["callee_spec"] = {"pan": callee_spec(R["bodies"]["pan"]["seq"]), "pos": callee_spec(R["bodies"]["pos"]["seq"])}
tset_pan = {t for _, t in pan_calls}
tset_pos = {t for _, t in pos_calls}
shared = sorted(tset_pan & tset_pos)
R["callee_spec"]["shared"] = [hex(t) for t in shared]
R["callee_spec"]["pan_only"] = [hex(t) for t in sorted(tset_pan - tset_pos)]
R["callee_spec"]["pos_only"] = [hex(t) for t in sorted(tset_pos - tset_pan)]
pan_by_tgt = {t: i for i, t in pan_calls}
pos_by_tgt = {t: i for i, t in pos_calls}
CROSSJOIN = {}
for t in shared:
    sites = e8c(t)
    CROSSJOIN[hex(t)] = {
        "census_n": len(sites),
        "census_contains_pan": pan_by_tgt[t] in sites,
        "census_contains_pos": pos_by_tgt[t] in sites,
    }
R["crossjoin"] = CROSSJOIN
R["consts"] = {
    "pan_speed_max": rdf(0x6F98B410),
    "pan_speed_min": rdf(0x6F951EA8),
    "pan_dist_eps": rdf(0x6F956678),
    "pan_recip_one": rdf(0x6F950D8C),
    "pos_thresh_backed": rdf(0x6FBB8288) is not None,
}
CALLERS = {}
for name, va in (("pan", 0x6F344420), ("pos", 0x6F346440)):
    e8 = e8c(va)
    e9 = e9c(va)
    CALLERS[name] = {
        "e8_sites": [hex(s) for s in e8],
        "e8_hosts": [host_of(s) for s in e8],
        "e9_sites": [hex(s) for s in e9],
        "dword": dword_refs(va),
    }
R["callers"] = CALLERS

P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "text": [
  "0x6f001000",
  "0x94ce9a"
 ],
 "bodies": {
  "pan": {
   "va": 1865696288,
   "start_hex": "0x6f344420",
   "end_hex": "0x6f34474e",
   "bytes": 814,
   "count": 213,
   "sha": "0ab064951b02c4f8cd50628e06db60d45bec434aa7075ea06aed8cfe2fd3c92c",
   "head_hex": "558bec83e4f86aff68808d8d6f64a100",
   "boundary": "ret+cc(2)",
   "cond_out": [],
   "seq": [
    {
     "i": 0,
     "addr": "0x6f344420",
     "size": 1,
     "text": "push ebp",
     "hex": "55"
    },
    {
     "i": 1,
     "addr": "0x6f344421",
     "size": 2,
     "text": "mov ebp, esp",
     "hex": "8bec"
    },
    {
     "i": 2,
     "addr": "0x6f344423",
     "size": 3,
     "text": "and esp, 0xfffffff8",
     "hex": "83e4f8"
    },
    {
     "i": 3,
     "addr": "0x6f344426",
     "size": 2,
     "text": "push -1",
     "hex": "6aff"
    },
    {
     "i": 4,
     "addr": "0x6f344428",
     "size": 5,
     "text": "push 0x6f8d8d80",
     "hex": "68808d8d6f"
    },
    {
     "i": 5,
     "addr": "0x6f34442d",
     "size": 6,
     "text": "mov eax, dword ptr fs:[0]",
     "hex": "64a100000000"
    },
    {
     "i": 6,
     "addr": "0x6f344433",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 7,
     "addr": "0x6f344434",
     "size": 3,
     "text": "sub esp, 0x44",
     "hex": "83ec44"
    },
    {
     "i": 8,
     "addr": "0x6f344437",
     "size": 1,
     "text": "push esi",
     "hex": "56"
    },
    {
     "i": 9,
     "addr": "0x6f344438",
     "size": 1,
     "text": "push edi",
     "hex": "57"
    },
    {
     "i": 10,
     "addr": "0x6f344439",
     "size": 5,
     "text": "mov eax, dword ptr [0x6fb6a774]",
     "hex": "a174a7b66f"
    },
    {
     "i": 11,
     "addr": "0x6f34443e",
     "size": 2,
     "text": "xor eax, esp",
     "hex": "33c4"
    },
    {
     "i": 12,
     "addr": "0x6f344440",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 13,
     "addr": "0x6f344441",
     "size": 4,
     "text": "lea eax, [esp + 0x50]",
     "hex": "8d442450"
    },
    {
     "i": 14,
     "addr": "0x6f344445",
     "size": 6,
     "text": "mov dword ptr fs:[0], eax",
     "hex": "64a300000000"
    },
    {
     "i": 15,
     "addr": "0x6f34444b",
     "size": 2,
     "text": "mov edi, ecx",
     "hex": "8bf9"
    },
    {
     "i": 16,
     "addr": "0x6f34444d",
     "size": 2,
     "text": "push 0",
     "hex": "6a00"
    },
    {
     "i": 17,
     "addr": "0x6f34444f",
     "size": 2,
     "text": "push 0",
     "hex": "6a00"
    },
    {
     "i": 18,
     "addr": "0x6f344451",
     "size": 3,
     "text": "sub esp, 8",
     "hex": "83ec08"
    },
    {
     "i": 19,
     "addr": "0x6f344454",
     "size": 8,
     "text": "mov dword ptr [esp + 4], 0",
     "hex": "c744240400000000"
    },
    {
     "i": 20,
     "addr": "0x6f34445c",
     "size": 7,
     "text": "mov dword ptr [esp], 0",
     "hex": "c7042400000000"
    },
    {
     "i": 21,
     "addr": "0x6f344463",
     "size": 2,
     "text": "push 0",
     "hex": "6a00"
    },
    {
     "i": 22,
     "addr": "0x6f344465",
     "size": 5,
     "text": "call 0x6f345e70",
     "hex": "e8061a0000"
    },
    {
     "i": 23,
     "addr": "0x6f34446a",
     "size": 2,
     "text": "push 0",
     "hex": "6a00"
    },
    {
     "i": 24,
     "addr": "0x6f34446c",
     "size": 2,
     "text": "mov ecx, edi",
     "hex": "8bcf"
    },
    {
     "i": 25,
     "addr": "0x6f34446e",
     "size": 5,
     "text": "call 0x6f347330",
     "hex": "e8bd2e0000"
    },
    {
     "i": 26,
     "addr": "0x6f344473",
     "size": 8,
     "text": "movss xmm0, dword ptr [0x6f98b410]",
     "hex": "f30f100510b4986f"
    },
    {
     "i": 27,
     "addr": "0x6f34447b",
     "size": 8,
     "text": "movss xmm1, dword ptr [0x6f951ea8]",
     "hex": "f30f100da81e956f"
    },
    {
     "i": 28,
     "addr": "0x6f344483",
     "size": 3,
     "text": "comiss xmm1, xmm0",
     "hex": "0f2fc8"
    },
    {
     "i": 29,
     "addr": "0x6f344486",
     "size": 6,
     "text": "movss dword ptr [esp + 0x18], xmm0",
     "hex": "f30f11442418"
    },
    {
     "i": 30,
     "addr": "0x6f34448c",
     "size": 2,
     "text": "ja 0x6f344494",
     "hex": "7706"
    },
    {
     "i": 31,
     "addr": "0x6f34448e",
     "size": 6,
     "text": "movss dword ptr [esp + 0x18], xmm1",
     "hex": "f30f114c2418"
    },
    {
     "i": 32,
     "addr": "0x6f344494",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 8]",
     "hex": "f30f104508"
    },
    {
     "i": 33,
     "addr": "0x6f344499",
     "size": 4,
     "text": "lea eax, [esp + 0x34]",
     "hex": "8d442434"
    },
    {
     "i": 34,
     "addr": "0x6f34449d",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 35,
     "addr": "0x6f34449e",
     "size": 6,
     "text": "movss dword ptr [esp + 0x38], xmm0",
     "hex": "f30f11442438"
    },
    {
     "i": 36,
     "addr": "0x6f3444a4",
     "size": 4,
     "text": "lea eax, [esp + 0x44]",
     "hex": "8d442444"
    },
    {
     "i": 37,
     "addr": "0x6f3444a8",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 0xc]",
     "hex": "f30f10450c"
    },
    {
     "i": 38,
     "addr": "0x6f3444ad",
     "size": 2,
     "text": "mov ecx, edi",
     "hex": "8bcf"
    },
    {
     "i": 39,
     "addr": "0x6f3444af",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 40,
     "addr": "0x6f3444b0",
     "size": 6,
     "text": "movss dword ptr [esp + 0x40], xmm0",
     "hex": "f30f11442440"
    },
    {
     "i": 41,
     "addr": "0x6f3444b6",
     "size": 8,
     "text": "mov dword ptr [esp + 0x44], 0",
     "hex": "c744244400000000"
    },
    {
     "i": 42,
     "addr": "0x6f3444be",
     "size": 5,
     "text": "call 0x6f341a70",
     "hex": "e8add5ffff"
    },
    {
     "i": 43,
     "addr": "0x6f3444c3",
     "size": 2,
     "text": "mov ecx, edi",
     "hex": "8bcf"
    },
    {
     "i": 44,
     "addr": "0x6f3444c5",
     "size": 5,
     "text": "call 0x6f346ff0",
     "hex": "e8262b0000"
    },
    {
     "i": 45,
     "addr": "0x6f3444ca",
     "size": 4,
     "text": "lea eax, [esp + 0x40]",
     "hex": "8d442440"
    },
    {
     "i": 46,
     "addr": "0x6f3444ce",
     "size": 6,
     "text": "lea esi, [edi + 0x1a4]",
     "hex": "8db7a4010000"
    },
    {
     "i": 47,
     "addr": "0x6f3444d4",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 48,
     "addr": "0x6f3444d5",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 49,
     "addr": "0x6f3444d7",
     "size": 5,
     "text": "call 0x6f03b720",
     "hex": "e84472cfff"
    },
    {
     "i": 50,
     "addr": "0x6f3444dc",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 8]",
     "hex": "f30f104508"
    },
    {
     "i": 51,
     "addr": "0x6f3444e1",
     "size": 5,
     "text": "movss xmm2, dword ptr [ebp + 0xc]",
     "hex": "f30f10550c"
    },
    {
     "i": 52,
     "addr": "0x6f3444e6",
     "size": 4,
     "text": "subss xmm0, dword ptr [eax]",
     "hex": "f30f5c00"
    },
    {
     "i": 53,
     "addr": "0x6f3444ea",
     "size": 5,
     "text": "subss xmm2, dword ptr [eax + 4]",
     "hex": "f30f5c5004"
    },
    {
     "i": 54,
     "addr": "0x6f3444ef",
     "size": 3,
     "text": "movaps xmm1, xmm0",
     "hex": "0f28c8"
    },
    {
     "i": 55,
     "addr": "0x6f3444f2",
     "size": 6,
     "text": "movss dword ptr [esp + 0x10], xmm0",
     "hex": "f30f11442410"
    },
    {
     "i": 56,
     "addr": "0x6f3444f8",
     "size": 4,
     "text": "mulss xmm1, xmm0",
     "hex": "f30f59c8"
    },
    {
     "i": 57,
     "addr": "0x6f3444fc",
     "size": 3,
     "text": "movaps xmm0, xmm2",
     "hex": "0f28c2"
    },
    {
     "i": 58,
     "addr": "0x6f3444ff",
     "size": 4,
     "text": "mulss xmm0, xmm2",
     "hex": "f30f59c2"
    },
    {
     "i": 59,
     "addr": "0x6f344503",
     "size": 6,
     "text": "movss dword ptr [esp + 0x14], xmm2",
     "hex": "f30f11542414"
    },
    {
     "i": 60,
     "addr": "0x6f344509",
     "size": 4,
     "text": "addss xmm1, xmm0",
     "hex": "f30f58c8"
    },
    {
     "i": 61,
     "addr": "0x6f34450d",
     "size": 3,
     "text": "xorps xmm0, xmm0",
     "hex": "0f57c0"
    },
    {
     "i": 62,
     "addr": "0x6f344510",
     "size": 4,
     "text": "cvtss2sd xmm0, xmm1",
     "hex": "f30f5ac1"
    },
    {
     "i": 63,
     "addr": "0x6f344514",
     "size": 5,
     "text": "call 0x6f771f7a",
     "hex": "e861da4200"
    },
    {
     "i": 64,
     "addr": "0x6f344519",
     "size": 3,
     "text": "xorps xmm2, xmm2",
     "hex": "0f57d2"
    },
    {
     "i": 65,
     "addr": "0x6f34451c",
     "size": 3,
     "text": "xorps xmm1, xmm1",
     "hex": "0f57c9"
    },
    {
     "i": 66,
     "addr": "0x6f34451f",
     "size": 4,
     "text": "cvtsd2ss xmm2, xmm0",
     "hex": "f20f5ad0"
    },
    {
     "i": 67,
     "addr": "0x6f344523",
     "size": 2,
     "text": "xor eax, eax",
     "hex": "33c0"
    },
    {
     "i": 68,
     "addr": "0x6f344525",
     "size": 3,
     "text": "movaps xmm0, xmm2",
     "hex": "0f28c2"
    },
    {
     "i": 69,
     "addr": "0x6f344528",
     "size": 4,
     "text": "subss xmm0, xmm1",
     "hex": "f30f5cc1"
    },
    {
     "i": 70,
     "addr": "0x6f34452c",
     "size": 3,
     "text": "xorps xmm1, xmm1",
     "hex": "0f57c9"
    },
    {
     "i": 71,
     "addr": "0x6f34452f",
     "size": 4,
     "text": "cvtss2sd xmm0, xmm0",
     "hex": "f30f5ac0"
    },
    {
     "i": 72,
     "addr": "0x6f344533",
     "size": 8,
     "text": "andpd xmm0, xmmword ptr [0x6f95a890]",
     "hex": "660f540590a8956f"
    },
    {
     "i": 73,
     "addr": "0x6f34453b",
     "size": 4,
     "text": "cvtsd2ss xmm1, xmm0",
     "hex": "f20f5ac8"
    },
    {
     "i": 74,
     "addr": "0x6f34453f",
     "size": 8,
     "text": "movss xmm0, dword ptr [0x6f956678]",
     "hex": "f30f10057866956f"
    },
    {
     "i": 75,
     "addr": "0x6f344547",
     "size": 3,
     "text": "comiss xmm0, xmm1",
     "hex": "0f2fc1"
    },
    {
     "i": 76,
     "addr": "0x6f34454a",
     "size": 3,
     "text": "seta al",
     "hex": "0f97c0"
    },
    {
     "i": 77,
     "addr": "0x6f34454d",
     "size": 2,
     "text": "test eax, eax",
     "hex": "85c0"
    },
    {
     "i": 78,
     "addr": "0x6f34454f",
     "size": 2,
     "text": "je 0x6f34459f",
     "hex": "744e"
    },
    {
     "i": 79,
     "addr": "0x6f344551",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 0xc]",
     "hex": "f30f10450c"
    },
    {
     "i": 80,
     "addr": "0x6f344556",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 81,
     "addr": "0x6f344558",
     "size": 6,
     "text": "movss dword ptr [esp + 0x18], xmm0",
     "hex": "f30f11442418"
    },
    {
     "i": 82,
     "addr": "0x6f34455e",
     "size": 4,
     "text": "mov eax, dword ptr [esp + 0x18]",
     "hex": "8b442418"
    },
    {
     "i": 83,
     "addr": "0x6f344562",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 8]",
     "hex": "f30f104508"
    },
    {
     "i": 84,
     "addr": "0x6f344567",
     "size": 4,
     "text": "mov dword ptr [esp + 0x38], eax",
     "hex": "89442438"
    },
    {
     "i": 85,
     "addr": "0x6f34456b",
     "size": 8,
     "text": "mov dword ptr [esp + 0x14], 0",
     "hex": "c744241400000000"
    },
    {
     "i": 86,
     "addr": "0x6f344573",
     "size": 4,
     "text": "mov eax, dword ptr [esp + 0x14]",
     "hex": "8b442414"
    },
    {
     "i": 87,
     "addr": "0x6f344577",
     "size": 4,
     "text": "mov dword ptr [esp + 0x3c], eax",
     "hex": "8944243c"
    },
    {
     "i": 88,
     "addr": "0x6f34457b",
     "size": 4,
     "text": "lea eax, [esp + 0x34]",
     "hex": "8d442434"
    },
    {
     "i": 89,
     "addr": "0x6f34457f",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 90,
     "addr": "0x6f344580",
     "size": 6,
     "text": "movss dword ptr [esp + 0x38], xmm0",
     "hex": "f30f11442438"
    },
    {
     "i": 91,
     "addr": "0x6f344586",
     "size": 5,
     "text": "call 0x6f03b630",
     "hex": "e8a570cfff"
    },
    {
     "i": 92,
     "addr": "0x6f34458b",
     "size": 4,
     "text": "mov ecx, dword ptr [esp + 0x50]",
     "hex": "8b4c2450"
    },
    {
     "i": 93,
     "addr": "0x6f34458f",
     "size": 7,
     "text": "mov dword ptr fs:[0], ecx",
     "hex": "64890d00000000"
    },
    {
     "i": 94,
     "addr": "0x6f344596",
     "size": 1,
     "text": "pop ecx",
     "hex": "59"
    },
    {
     "i": 95,
     "addr": "0x6f344597",
     "size": 1,
     "text": "pop edi",
     "hex": "5f"
    },
    {
     "i": 96,
     "addr": "0x6f344598",
     "size": 1,
     "text": "pop esi",
     "hex": "5e"
    },
    {
     "i": 97,
     "addr": "0x6f344599",
     "size": 2,
     "text": "mov esp, ebp",
     "hex": "8be5"
    },
    {
     "i": 98,
     "addr": "0x6f34459b",
     "size": 1,
     "text": "pop ebp",
     "hex": "5d"
    },
    {
     "i": 99,
     "addr": "0x6f34459c",
     "size": 3,
     "text": "ret 0x10",
     "hex": "c21000"
    },
    {
     "i": 100,
     "addr": "0x6f34459f",
     "size": 4,
     "text": "cmp dword ptr [ebp + 0x14], 0",
     "hex": "837d1400"
    },
    {
     "i": 101,
     "addr": "0x6f3445a3",
     "size": 6,
     "text": "divss xmm2, dword ptr [esp + 0x18]",
     "hex": "f30f5e542418"
    },
    {
     "i": 102,
     "addr": "0x6f3445a9",
     "size": 8,
     "text": "movss xmm0, dword ptr [0x6f950d8c]",
     "hex": "f30f10058c0d956f"
    },
    {
     "i": 103,
     "addr": "0x6f3445b1",
     "size": 4,
     "text": "divss xmm0, xmm2",
     "hex": "f30f5ec2"
    },
    {
     "i": 104,
     "addr": "0x6f3445b5",
     "size": 6,
     "text": "movss xmm1, dword ptr [esp + 0x10]",
     "hex": "f30f104c2410"
    },
    {
     "i": 105,
     "addr": "0x6f3445bb",
     "size": 6,
     "text": "movss xmm3, dword ptr [esp + 0x14]",
     "hex": "f30f105c2414"
    },
    {
     "i": 106,
     "addr": "0x6f3445c1",
     "size": 4,
     "text": "mulss xmm1, xmm0",
     "hex": "f30f59c8"
    },
    {
     "i": 107,
     "addr": "0x6f3445c5",
     "size": 4,
     "text": "mulss xmm3, xmm0",
     "hex": "f30f59d8"
    },
    {
     "i": 108,
     "addr": "0x6f3445c9",
     "size": 6,
     "text": "movss dword ptr [esp + 0x18], xmm2",
     "hex": "f30f11542418"
    },
    {
     "i": 109,
     "addr": "0x6f3445cf",
     "size": 6,
     "text": "movss dword ptr [esp + 0x20], xmm0",
     "hex": "f30f11442420"
    },
    {
     "i": 110,
     "addr": "0x6f3445d5",
     "size": 6,
     "text": "movss dword ptr [esp + 0x10], xmm1",
     "hex": "f30f114c2410"
    },
    {
     "i": 111,
     "addr": "0x6f3445db",
     "size": 6,
     "text": "movss dword ptr [esp + 0x14], xmm3",
     "hex": "f30f115c2414"
    },
    {
     "i": 112,
     "addr": "0x6f3445e1",
     "size": 6,
     "text": "je 0x6f3446c6",
     "hex": "0f84df000000"
    },
    {
     "i": 113,
     "addr": "0x6f3445e7",
     "size": 4,
     "text": "lea eax, [esp + 0x34]",
     "hex": "8d442434"
    },
    {
     "i": 114,
     "addr": "0x6f3445eb",
     "size": 2,
     "text": "mov ecx, edi",
     "hex": "8bcf"
    },
    {
     "i": 115,
     "addr": "0x6f3445ed",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 116,
     "addr": "0x6f3445ee",
     "size": 5,
     "text": "call 0x6f342890",
     "hex": "e89de2ffff"
    },
    {
     "i": 117,
     "addr": "0x6f3445f3",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 0x10]",
     "hex": "f30f104510"
    },
    {
     "i": 118,
     "addr": "0x6f3445f8",
     "size": 4,
     "text": "lea eax, [esp + 0x1c]",
     "hex": "8d44241c"
    },
    {
     "i": 119,
     "addr": "0x6f3445fc",
     "size": 3,
     "text": "xorps xmm1, xmm1",
     "hex": "0f57c9"
    },
    {
     "i": 120,
     "addr": "0x6f3445ff",
     "size": 6,
     "text": "lea ecx, [edi + 0x1d0]",
     "hex": "8d8fd0010000"
    },
    {
     "i": 121,
     "addr": "0x6f344605",
     "size": 4,
     "text": "addss xmm0, xmm1",
     "hex": "f30f58c1"
    },
    {
     "i": 122,
     "addr": "0x6f344609",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 123,
     "addr": "0x6f34460a",
     "size": 5,
     "text": "movss dword ptr [ebp + 0x10], xmm0",
     "hex": "f30f114510"
    },
    {
     "i": 124,
     "addr": "0x6f34460f",
     "size": 6,
     "text": "movss xmm0, dword ptr [esp + 0x40]",
     "hex": "f30f10442440"
    },
    {
     "i": 125,
     "addr": "0x6f344615",
     "size": 6,
     "text": "movss dword ptr [esp + 0x20], xmm0",
     "hex": "f30f11442420"
    },
    {
     "i": 126,
     "addr": "0x6f34461b",
     "size": 5,
     "text": "call 0x6f03afb0",
     "hex": "e89069cfff"
    },
    {
     "i": 127,
     "addr": "0x6f344620",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 0x10]",
     "hex": "f30f104510"
    },
    {
     "i": 128,
     "addr": "0x6f344625",
     "size": 4,
     "text": "lea eax, [esp + 0x20]",
     "hex": "8d442420"
    },
    {
     "i": 129,
     "addr": "0x6f344629",
     "size": 6,
     "text": "subss xmm0, dword ptr [esp + 0x3c]",
     "hex": "f30f5c44243c"
    },
    {
     "i": 130,
     "addr": "0x6f34462f",
     "size": 6,
     "text": "movss xmm1, dword ptr [esp + 0x18]",
     "hex": "f30f104c2418"
    },
    {
     "i": 131,
     "addr": "0x6f344635",
     "size": 6,
     "text": "lea ecx, [edi + 0x1d0]",
     "hex": "8d8fd0010000"
    },
    {
     "i": 132,
     "addr": "0x6f34463b",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 133,
     "addr": "0x6f34463c",
     "size": 4,
     "text": "lea eax, [esp + 0x20]",
     "hex": "8d442420"
    },
    {
     "i": 134,
     "addr": "0x6f344640",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 135,
     "addr": "0x6f344641",
     "size": 6,
     "text": "mulss xmm0, dword ptr [esp + 0x28]",
     "hex": "f30f59442428"
    },
    {
     "i": 136,
     "addr": "0x6f344647",
     "size": 4,
     "text": "lea eax, [esp + 0x2c]",
     "hex": "8d44242c"
    },
    {
     "i": 137,
     "addr": "0x6f34464b",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 138,
     "addr": "0x6f34464c",
     "size": 6,
     "text": "movss dword ptr [esp + 0x2c], xmm1",
     "hex": "f30f114c242c"
    },
    {
     "i": 139,
     "addr": "0x6f344652",
     "size": 6,
     "text": "movss dword ptr [esp + 0x28], xmm0",
     "hex": "f30f11442428"
    },
    {
     "i": 140,
     "addr": "0x6f344658",
     "size": 5,
     "text": "call 0x6f03af40",
     "hex": "e8e368cfff"
    },
    {
     "i": 141,
     "addr": "0x6f34465d",
     "size": 2,
     "text": "mov esi, eax",
     "hex": "8bf0"
    },
    {
     "i": 142,
     "addr": "0x6f34465f",
     "size": 2,
     "text": "mov ecx, dword ptr [esi]",
     "hex": "8b0e"
    },
    {
     "i": 143,
     "addr": "0x6f344661",
     "size": 8,
     "text": "mov dword ptr [esp + 0x58], 0",
     "hex": "c744245800000000"
    },
    {
     "i": 144,
     "addr": "0x6f344669",
     "size": 2,
     "text": "test ecx, ecx",
     "hex": "85c9"
    },
    {
     "i": 145,
     "addr": "0x6f34466b",
     "size": 2,
     "text": "je 0x6f344670",
     "hex": "7403"
    },
    {
     "i": 146,
     "addr": "0x6f34466d",
     "size": 3,
     "text": "inc dword ptr [ecx + 4]",
     "hex": "ff4104"
    },
    {
     "i": 147,
     "addr": "0x6f344670",
     "size": 6,
     "text": "mov ecx, dword ptr [edi + 0x1e0]",
     "hex": "8b8fe0010000"
    },
    {
     "i": 148,
     "addr": "0x6f344676",
     "size": 2,
     "text": "test ecx, ecx",
     "hex": "85c9"
    },
    {
     "i": 149,
     "addr": "0x6f344678",
     "size": 2,
     "text": "je 0x6f344683",
     "hex": "7409"
    },
    {
     "i": 150,
     "addr": "0x6f34467a",
     "size": 3,
     "text": "dec dword ptr [ecx + 4]",
     "hex": "ff4904"
    },
    {
     "i": 151,
     "addr": "0x6f34467d",
     "size": 2,
     "text": "jne 0x6f344683",
     "hex": "7504"
    },
    {
     "i": 152,
     "addr": "0x6f34467f",
     "size": 2,
     "text": "mov eax, dword ptr [ecx]",
     "hex": "8b01"
    },
    {
     "i": 153,
     "addr": "0x6f344681",
     "size": 2,
     "text": "call dword ptr [eax]",
     "hex": "ff10"
    },
    {
     "i": 154,
     "addr": "0x6f344683",
     "size": 4,
     "text": "mov ecx, dword ptr [esp + 0x24]",
     "hex": "8b4c2424"
    },
    {
     "i": 155,
     "addr": "0x6f344687",
     "size": 2,
     "text": "mov eax, dword ptr [esi]",
     "hex": "8b06"
    },
    {
     "i": 156,
     "addr": "0x6f344689",
     "size": 6,
     "text": "mov dword ptr [edi + 0x1e0], eax",
     "hex": "8987e0010000"
    },
    {
     "i": 157,
     "addr": "0x6f34468f",
     "size": 8,
     "text": "mov dword ptr [esp + 0x58], 0xffffffff",
     "hex": "c7442458ffffffff"
    },
    {
     "i": 158,
     "addr": "0x6f344697",
     "size": 2,
     "text": "test ecx, ecx",
     "hex": "85c9"
    },
    {
     "i": 159,
     "addr": "0x6f344699",
     "size": 2,
     "text": "je 0x6f3446a4",
     "hex": "7409"
    },
    {
     "i": 160,
     "addr": "0x6f34469b",
     "size": 3,
     "text": "dec dword ptr [ecx + 4]",
     "hex": "ff4904"
    },
    {
     "i": 161,
     "addr": "0x6f34469e",
     "size": 2,
     "text": "jne 0x6f3446a4",
     "hex": "7504"
    },
    {
     "i": 162,
     "addr": "0x6f3446a0",
     "size": 2,
     "text": "mov eax, dword ptr [ecx]",
     "hex": "8b01"
    },
    {
     "i": 163,
     "addr": "0x6f3446a2",
     "size": 2,
     "text": "call dword ptr [eax]",
     "hex": "ff10"
    },
    {
     "i": 164,
     "addr": "0x6f3446a4",
     "size": 6,
     "text": "movss xmm2, dword ptr [esp + 0x18]",
     "hex": "f30f10542418"
    },
    {
     "i": 165,
     "addr": "0x6f3446aa",
     "size": 6,
     "text": "lea esi, [edi + 0x1a4]",
     "hex": "8db7a4010000"
    },
    {
     "i": 166,
     "addr": "0x6f3446b0",
     "size": 6,
     "text": "movss xmm1, dword ptr [esp + 0x10]",
     "hex": "f30f104c2410"
    },
    {
     "i": 167,
     "addr": "0x6f3446b6",
     "size": 6,
     "text": "movss xmm3, dword ptr [esp + 0x14]",
     "hex": "f30f105c2414"
    },
    {
     "i": 168,
     "addr": "0x6f3446bc",
     "size": 10,
     "text": "mov dword ptr [edi + 0x1cc], 1",
     "hex": "c787cc01000001000000"
    },
    {
     "i": 169,
     "addr": "0x6f3446c6",
     "size": 4,
     "text": "lea eax, [esp + 0x10]",
     "hex": "8d442410"
    },
    {
     "i": 170,
     "addr": "0x6f3446ca",
     "size": 6,
     "text": "movss dword ptr [esp + 0x10], xmm2",
     "hex": "f30f11542410"
    },
    {
     "i": 171,
     "addr": "0x6f3446d0",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 172,
     "addr": "0x6f3446d1",
     "size": 4,
     "text": "lea eax, [esp + 0x2c]",
     "hex": "8d44242c"
    },
    {
     "i": 173,
     "addr": "0x6f3446d5",
     "size": 6,
     "text": "movss dword ptr [esp + 0x2c], xmm3",
     "hex": "f30f115c242c"
    },
    {
     "i": 174,
     "addr": "0x6f3446db",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 175,
     "addr": "0x6f3446dc",
     "size": 4,
     "text": "lea eax, [esp + 0x34]",
     "hex": "8d442434"
    },
    {
     "i": 176,
     "addr": "0x6f3446e0",
     "size": 6,
     "text": "movss dword ptr [esp + 0x34], xmm1",
     "hex": "f30f114c2434"
    },
    {
     "i": 177,
     "addr": "0x6f3446e6",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 178,
     "addr": "0x6f3446e7",
     "size": 4,
     "text": "lea eax, [esp + 0x3c]",
     "hex": "8d44243c"
    },
    {
     "i": 179,
     "addr": "0x6f3446eb",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 180,
     "addr": "0x6f3446ed",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 181,
     "addr": "0x6f3446ee",
     "size": 5,
     "text": "call 0x6f03e6e0",
     "hex": "e8ed9fcfff"
    },
    {
     "i": 182,
     "addr": "0x6f3446f3",
     "size": 2,
     "text": "mov esi, eax",
     "hex": "8bf0"
    },
    {
     "i": 183,
     "addr": "0x6f3446f5",
     "size": 2,
     "text": "mov ecx, dword ptr [esi]",
     "hex": "8b0e"
    },
    {
     "i": 184,
     "addr": "0x6f3446f7",
     "size": 8,
     "text": "mov dword ptr [esp + 0x58], 1",
     "hex": "c744245801000000"
    },
    {
     "i": 185,
     "addr": "0x6f3446ff",
     "size": 2,
     "text": "test ecx, ecx",
     "hex": "85c9"
    },
    {
     "i": 186,
     "addr": "0x6f344701",
     "size": 2,
     "text": "je 0x6f344706",
     "hex": "7403"
    },
    {
     "i": 187,
     "addr": "0x6f344703",
     "size": 3,
     "text": "inc dword ptr [ecx + 4]",
     "hex": "ff4104"
    },
    {
     "i": 188,
     "addr": "0x6f344706",
     "size": 6,
     "text": "mov ecx, dword ptr [edi + 0x464]",
     "hex": "8b8f64040000"
    },
    {
     "i": 189,
     "addr": "0x6f34470c",
     "size": 2,
     "text": "test ecx, ecx",
     "hex": "85c9"
    },
    {
     "i": 190,
     "addr": "0x6f34470e",
     "size": 2,
     "text": "je 0x6f344719",
     "hex": "7409"
    },
    {
     "i": 191,
     "addr": "0x6f344710",
     "size": 3,
     "text": "dec dword ptr [ecx + 4]",
     "hex": "ff4904"
    },
    {
     "i": 192,
     "addr": "0x6f344713",
     "size": 2,
     "text": "jne 0x6f344719",
     "hex": "7504"
    },
    {
     "i": 193,
     "addr": "0x6f344715",
     "size": 2,
     "text": "mov eax, dword ptr [ecx]",
     "hex": "8b01"
    },
    {
     "i": 194,
     "addr": "0x6f344717",
     "size": 2,
     "text": "call dword ptr [eax]",
     "hex": "ff10"
    },
    {
     "i": 195,
     "addr": "0x6f344719",
     "size": 4,
     "text": "mov ecx, dword ptr [esp + 0x30]",
     "hex": "8b4c2430"
    },
    {
     "i": 196,
     "addr": "0x6f34471d",
     "size": 2,
     "text": "mov eax, dword ptr [esi]",
     "hex": "8b06"
    },
    {
     "i": 197,
     "addr": "0x6f34471f",
     "size": 6,
     "text": "mov dword ptr [edi + 0x464], eax",
     "hex": "898764040000"
    },
    {
     "i": 198,
     "addr": "0x6f344725",
     "size": 8,
     "text": "mov dword ptr [esp + 0x58], 0xffffffff",
     "hex": "c7442458ffffffff"
    },
    {
     "i": 199,
     "addr": "0x6f34472d",
     "size": 2,
     "text": "test ecx, ecx",
     "hex": "85c9"
    },
    {
     "i": 200,
     "addr": "0x6f34472f",
     "size": 2,
     "text": "je 0x6f34473a",
     "hex": "7409"
    },
    {
     "i": 201,
     "addr": "0x6f344731",
     "size": 3,
     "text": "dec dword ptr [ecx + 4]",
     "hex": "ff4904"
    },
    {
     "i": 202,
     "addr": "0x6f344734",
     "size": 2,
     "text": "jne 0x6f34473a",
     "hex": "7504"
    },
    {
     "i": 203,
     "addr": "0x6f344736",
     "size": 2,
     "text": "mov eax, dword ptr [ecx]",
     "hex": "8b01"
    },
    {
     "i": 204,
     "addr": "0x6f344738",
     "size": 2,
     "text": "call dword ptr [eax]",
     "hex": "ff10"
    },
    {
     "i": 205,
     "addr": "0x6f34473a",
     "size": 4,
     "text": "mov ecx, dword ptr [esp + 0x50]",
     "hex": "8b4c2450"
    },
    {
     "i": 206,
     "addr": "0x6f34473e",
     "size": 7,
     "text": "mov dword ptr fs:[0], ecx",
     "hex": "64890d00000000"
    },
    {
     "i": 207,
     "addr": "0x6f344745",
     "size": 1,
     "text": "pop ecx",
     "hex": "59"
    },
    {
     "i": 208,
     "addr": "0x6f344746",
     "size": 1,
     "text": "pop edi",
     "hex": "5f"
    },
    {
     "i": 209,
     "addr": "0x6f344747",
     "size": 1,
     "text": "pop esi",
     "hex": "5e"
    },
    {
     "i": 210,
     "addr": "0x6f344748",
     "size": 2,
     "text": "mov esp, ebp",
     "hex": "8be5"
    },
    {
     "i": 211,
     "addr": "0x6f34474a",
     "size": 1,
     "text": "pop ebp",
     "hex": "5d"
    },
    {
     "i": 212,
     "addr": "0x6f34474b",
     "size": 3,
     "text": "ret 0x10",
     "hex": "c21000"
    }
   ],
   "last": "ret 0x10",
   "tail_after": "cccc558bec83e4f8"
  },
  "pos": {
   "va": 1865704512,
   "start_hex": "0x6f346440",
   "end_hex": "0x6f3465c0",
   "bytes": 384,
   "count": 121,
   "sha": "f4240d747c0fa355d279603fa8e0b079712043a7718302993fc50df5f1bea224",
   "head_hex": "558bec83ec4056578bf1e8c10d00008b",
   "boundary": "ret+prologue",
   "cond_out": [],
   "seq": [
    {
     "i": 0,
     "addr": "0x6f346440",
     "size": 1,
     "text": "push ebp",
     "hex": "55"
    },
    {
     "i": 1,
     "addr": "0x6f346441",
     "size": 2,
     "text": "mov ebp, esp",
     "hex": "8bec"
    },
    {
     "i": 2,
     "addr": "0x6f346443",
     "size": 3,
     "text": "sub esp, 0x40",
     "hex": "83ec40"
    },
    {
     "i": 3,
     "addr": "0x6f346446",
     "size": 1,
     "text": "push esi",
     "hex": "56"
    },
    {
     "i": 4,
     "addr": "0x6f346447",
     "size": 1,
     "text": "push edi",
     "hex": "57"
    },
    {
     "i": 5,
     "addr": "0x6f346448",
     "size": 2,
     "text": "mov esi, ecx",
     "hex": "8bf1"
    },
    {
     "i": 6,
     "addr": "0x6f34644a",
     "size": 5,
     "text": "call 0x6f347210",
     "hex": "e8c10d0000"
    },
    {
     "i": 7,
     "addr": "0x6f34644f",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 8,
     "addr": "0x6f346451",
     "size": 5,
     "text": "call 0x6f346ff0",
     "hex": "e89a0b0000"
    },
    {
     "i": 9,
     "addr": "0x6f346456",
     "size": 2,
     "text": "push 0",
     "hex": "6a00"
    },
    {
     "i": 10,
     "addr": "0x6f346458",
     "size": 2,
     "text": "push 0",
     "hex": "6a00"
    },
    {
     "i": 11,
     "addr": "0x6f34645a",
     "size": 3,
     "text": "sub esp, 8",
     "hex": "83ec08"
    },
    {
     "i": 12,
     "addr": "0x6f34645d",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 13,
     "addr": "0x6f34645f",
     "size": 8,
     "text": "mov dword ptr [esp + 4], 0",
     "hex": "c744240400000000"
    },
    {
     "i": 14,
     "addr": "0x6f346467",
     "size": 7,
     "text": "mov dword ptr [esp], 0",
     "hex": "c7042400000000"
    },
    {
     "i": 15,
     "addr": "0x6f34646e",
     "size": 2,
     "text": "push 0",
     "hex": "6a00"
    },
    {
     "i": 16,
     "addr": "0x6f346470",
     "size": 5,
     "text": "call 0x6f345e70",
     "hex": "e8fbf9ffff"
    },
    {
     "i": 17,
     "addr": "0x6f346475",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 8]",
     "hex": "f30f104508"
    },
    {
     "i": 18,
     "addr": "0x6f34647a",
     "size": 3,
     "text": "lea eax, [ebp - 0x28]",
     "hex": "8d45d8"
    },
    {
     "i": 19,
     "addr": "0x6f34647d",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 20,
     "addr": "0x6f34647e",
     "size": 5,
     "text": "movss dword ptr [ebp - 0x28], xmm0",
     "hex": "f30f1145d8"
    },
    {
     "i": 21,
     "addr": "0x6f346483",
     "size": 3,
     "text": "lea eax, [ebp - 0x40]",
     "hex": "8d45c0"
    },
    {
     "i": 22,
     "addr": "0x6f346486",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 0xc]",
     "hex": "f30f10450c"
    },
    {
     "i": 23,
     "addr": "0x6f34648b",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 24,
     "addr": "0x6f34648d",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 25,
     "addr": "0x6f34648e",
     "size": 5,
     "text": "movss dword ptr [ebp - 0x24], xmm0",
     "hex": "f30f1145dc"
    },
    {
     "i": 26,
     "addr": "0x6f346493",
     "size": 7,
     "text": "mov dword ptr [ebp - 0x20], 0",
     "hex": "c745e000000000"
    },
    {
     "i": 27,
     "addr": "0x6f34649a",
     "size": 5,
     "text": "call 0x6f341a70",
     "hex": "e8d1b5ffff"
    },
    {
     "i": 28,
     "addr": "0x6f34649f",
     "size": 3,
     "text": "lea eax, [ebp - 0x28]",
     "hex": "8d45d8"
    },
    {
     "i": 29,
     "addr": "0x6f3464a2",
     "size": 6,
     "text": "add esi, 0x1a4",
     "hex": "81c6a4010000"
    },
    {
     "i": 30,
     "addr": "0x6f3464a8",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 31,
     "addr": "0x6f3464a9",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 32,
     "addr": "0x6f3464ab",
     "size": 5,
     "text": "call 0x6f03b720",
     "hex": "e87052cfff"
    },
    {
     "i": 33,
     "addr": "0x6f3464b0",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp - 0x38]",
     "hex": "f30f1045c8"
    },
    {
     "i": 34,
     "addr": "0x6f3464b5",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 35,
     "addr": "0x6f3464b7",
     "size": 3,
     "text": "mov eax, dword ptr [ebp - 0x28]",
     "hex": "8b45d8"
    },
    {
     "i": 36,
     "addr": "0x6f3464ba",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x34], eax",
     "hex": "8945cc"
    },
    {
     "i": 37,
     "addr": "0x6f3464bd",
     "size": 3,
     "text": "mov eax, dword ptr [ebp - 0x24]",
     "hex": "8b45dc"
    },
    {
     "i": 38,
     "addr": "0x6f3464c0",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x30], eax",
     "hex": "8945d0"
    },
    {
     "i": 39,
     "addr": "0x6f3464c3",
     "size": 3,
     "text": "mov eax, dword ptr [ebp - 0x20]",
     "hex": "8b45e0"
    },
    {
     "i": 40,
     "addr": "0x6f3464c6",
     "size": 5,
     "text": "movss dword ptr [ebp + 0xc], xmm0",
     "hex": "f30f11450c"
    },
    {
     "i": 41,
     "addr": "0x6f3464cb",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp - 0x3c]",
     "hex": "f30f1045c4"
    },
    {
     "i": 42,
     "addr": "0x6f3464d0",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x2c], eax",
     "hex": "8945d4"
    },
    {
     "i": 43,
     "addr": "0x6f3464d3",
     "size": 5,
     "text": "movss dword ptr [ebp + 8], xmm0",
     "hex": "f30f114508"
    },
    {
     "i": 44,
     "addr": "0x6f3464d8",
     "size": 3,
     "text": "mov eax, dword ptr [ebp + 8]",
     "hex": "8b4508"
    },
    {
     "i": 45,
     "addr": "0x6f3464db",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp - 0x40]",
     "hex": "f30f1045c0"
    },
    {
     "i": 46,
     "addr": "0x6f3464e0",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x3c], eax",
     "hex": "8945c4"
    },
    {
     "i": 47,
     "addr": "0x6f3464e3",
     "size": 3,
     "text": "mov eax, dword ptr [ebp + 0xc]",
     "hex": "8b450c"
    },
    {
     "i": 48,
     "addr": "0x6f3464e6",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x38], eax",
     "hex": "8945c8"
    },
    {
     "i": 49,
     "addr": "0x6f3464e9",
     "size": 3,
     "text": "lea eax, [ebp - 0x40]",
     "hex": "8d45c0"
    },
    {
     "i": 50,
     "addr": "0x6f3464ec",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 51,
     "addr": "0x6f3464ed",
     "size": 5,
     "text": "movss dword ptr [ebp - 0x40], xmm0",
     "hex": "f30f1145c0"
    },
    {
     "i": 52,
     "addr": "0x6f3464f2",
     "size": 5,
     "text": "call 0x6f03b630",
     "hex": "e83951cfff"
    },
    {
     "i": 53,
     "addr": "0x6f3464f7",
     "size": 3,
     "text": "lea eax, [ebp - 0x40]",
     "hex": "8d45c0"
    },
    {
     "i": 54,
     "addr": "0x6f3464fa",
     "size": 2,
     "text": "mov ecx, esi",
     "hex": "8bce"
    },
    {
     "i": 55,
     "addr": "0x6f3464fc",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 56,
     "addr": "0x6f3464fd",
     "size": 5,
     "text": "call 0x6f03b720",
     "hex": "e81e52cfff"
    },
    {
     "i": 57,
     "addr": "0x6f346502",
     "size": 3,
     "text": "lea eax, [ebp - 0x38]",
     "hex": "8d45c8"
    },
    {
     "i": 58,
     "addr": "0x6f346505",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 59,
     "addr": "0x6f346506",
     "size": 3,
     "text": "lea edx, [ebp - 0x2c]",
     "hex": "8d55d4"
    },
    {
     "i": 60,
     "addr": "0x6f346509",
     "size": 3,
     "text": "lea ecx, [ebp - 4]",
     "hex": "8d4dfc"
    },
    {
     "i": 61,
     "addr": "0x6f34650c",
     "size": 5,
     "text": "call 0x6f0528b0",
     "hex": "e89fc3d0ff"
    },
    {
     "i": 62,
     "addr": "0x6f346511",
     "size": 2,
     "text": "mov edi, eax",
     "hex": "8bf8"
    },
    {
     "i": 63,
     "addr": "0x6f346513",
     "size": 3,
     "text": "lea edx, [ebp - 0x30]",
     "hex": "8d55d0"
    },
    {
     "i": 64,
     "addr": "0x6f346516",
     "size": 3,
     "text": "lea eax, [ebp - 0x3c]",
     "hex": "8d45c4"
    },
    {
     "i": 65,
     "addr": "0x6f346519",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 66,
     "addr": "0x6f34651a",
     "size": 3,
     "text": "lea ecx, [ebp - 8]",
     "hex": "8d4df8"
    },
    {
     "i": 67,
     "addr": "0x6f34651d",
     "size": 5,
     "text": "call 0x6f0528b0",
     "hex": "e88ec3d0ff"
    },
    {
     "i": 68,
     "addr": "0x6f346522",
     "size": 2,
     "text": "mov esi, eax",
     "hex": "8bf0"
    },
    {
     "i": 69,
     "addr": "0x6f346524",
     "size": 3,
     "text": "lea edx, [ebp - 0x34]",
     "hex": "8d55cc"
    },
    {
     "i": 70,
     "addr": "0x6f346527",
     "size": 3,
     "text": "lea eax, [ebp - 0x40]",
     "hex": "8d45c0"
    },
    {
     "i": 71,
     "addr": "0x6f34652a",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 72,
     "addr": "0x6f34652b",
     "size": 3,
     "text": "lea ecx, [ebp - 0xc]",
     "hex": "8d4df4"
    },
    {
     "i": 73,
     "addr": "0x6f34652e",
     "size": 5,
     "text": "call 0x6f0528b0",
     "hex": "e87dc3d0ff"
    },
    {
     "i": 74,
     "addr": "0x6f346533",
     "size": 2,
     "text": "mov ecx, dword ptr [eax]",
     "hex": "8b08"
    },
    {
     "i": 75,
     "addr": "0x6f346535",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x28], ecx",
     "hex": "894dd8"
    },
    {
     "i": 76,
     "addr": "0x6f346538",
     "size": 3,
     "text": "lea ecx, [ebp - 0x10]",
     "hex": "8d4df0"
    },
    {
     "i": 77,
     "addr": "0x6f34653b",
     "size": 2,
     "text": "mov eax, dword ptr [esi]",
     "hex": "8b06"
    },
    {
     "i": 78,
     "addr": "0x6f34653d",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x24], eax",
     "hex": "8945dc"
    },
    {
     "i": 79,
     "addr": "0x6f346540",
     "size": 2,
     "text": "mov eax, dword ptr [edi]",
     "hex": "8b07"
    },
    {
     "i": 80,
     "addr": "0x6f346542",
     "size": 3,
     "text": "mov dword ptr [ebp - 0x20], eax",
     "hex": "8945e0"
    },
    {
     "i": 81,
     "addr": "0x6f346545",
     "size": 3,
     "text": "lea eax, [ebp - 0x20]",
     "hex": "8d45e0"
    },
    {
     "i": 82,
     "addr": "0x6f346548",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 83,
     "addr": "0x6f346549",
     "size": 2,
     "text": "mov edx, eax",
     "hex": "8bd0"
    },
    {
     "i": 84,
     "addr": "0x6f34654b",
     "size": 5,
     "text": "call 0x6f0527e0",
     "hex": "e890c2d0ff"
    },
    {
     "i": 85,
     "addr": "0x6f346550",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 86,
     "addr": "0x6f346551",
     "size": 3,
     "text": "lea eax, [ebp - 0x24]",
     "hex": "8d45dc"
    },
    {
     "i": 87,
     "addr": "0x6f346554",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 88,
     "addr": "0x6f346555",
     "size": 2,
     "text": "mov edx, eax",
     "hex": "8bd0"
    },
    {
     "i": 89,
     "addr": "0x6f346557",
     "size": 3,
     "text": "lea ecx, [ebp - 0x14]",
     "hex": "8d4dec"
    },
    {
     "i": 90,
     "addr": "0x6f34655a",
     "size": 5,
     "text": "call 0x6f0527e0",
     "hex": "e881c2d0ff"
    },
    {
     "i": 91,
     "addr": "0x6f34655f",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 92,
     "addr": "0x6f346560",
     "size": 3,
     "text": "lea eax, [ebp - 0x28]",
     "hex": "8d45d8"
    },
    {
     "i": 93,
     "addr": "0x6f346563",
     "size": 1,
     "text": "push eax",
     "hex": "50"
    },
    {
     "i": 94,
     "addr": "0x6f346564",
     "size": 2,
     "text": "mov edx, eax",
     "hex": "8bd0"
    },
    {
     "i": 95,
     "addr": "0x6f346566",
     "size": 3,
     "text": "lea ecx, [ebp - 0x18]",
     "hex": "8d4de8"
    },
    {
     "i": 96,
     "addr": "0x6f346569",
     "size": 5,
     "text": "call 0x6f0527e0",
     "hex": "e872c2d0ff"
    },
    {
     "i": 97,
     "addr": "0x6f34656e",
     "size": 2,
     "text": "mov edx, eax",
     "hex": "8bd0"
    },
    {
     "i": 98,
     "addr": "0x6f346570",
     "size": 3,
     "text": "lea ecx, [ebp - 0x1c]",
     "hex": "8d4de4"
    },
    {
     "i": 99,
     "addr": "0x6f346573",
     "size": 5,
     "text": "call 0x6f0529d0",
     "hex": "e858c4d0ff"
    },
    {
     "i": 100,
     "addr": "0x6f346578",
     "size": 2,
     "text": "mov edx, eax",
     "hex": "8bd0"
    },
    {
     "i": 101,
     "addr": "0x6f34657a",
     "size": 3,
     "text": "lea ecx, [ebp + 8]",
     "hex": "8d4d08"
    },
    {
     "i": 102,
     "addr": "0x6f34657d",
     "size": 5,
     "text": "call 0x6f0529d0",
     "hex": "e84ec4d0ff"
    },
    {
     "i": 103,
     "addr": "0x6f346582",
     "size": 3,
     "text": "lea edx, [ebp + 8]",
     "hex": "8d5508"
    },
    {
     "i": 104,
     "addr": "0x6f346585",
     "size": 3,
     "text": "lea ecx, [ebp + 0xc]",
     "hex": "8d4d0c"
    },
    {
     "i": 105,
     "addr": "0x6f346588",
     "size": 5,
     "text": "call 0x6f054290",
     "hex": "e803ddd0ff"
    },
    {
     "i": 106,
     "addr": "0x6f34658d",
     "size": 5,
     "text": "movss xmm0, dword ptr [ebp + 0xc]",
     "hex": "f30f10450c"
    },
    {
     "i": 107,
     "addr": "0x6f346592",
     "size": 7,
     "text": "comiss xmm0, dword ptr [0x6fbb8288]",
     "hex": "0f2f058882bb6f"
    },
    {
     "i": 108,
     "addr": "0x6f346599",
     "size": 1,
     "text": "pop edi",
     "hex": "5f"
    },
    {
     "i": 109,
     "addr": "0x6f34659a",
     "size": 1,
     "text": "pop esi",
     "hex": "5e"
    },
    {
     "i": 110,
     "addr": "0x6f34659b",
     "size": 2,
     "text": "jbe 0x6f3465ba",
     "hex": "761d"
    },
    {
     "i": 111,
     "addr": "0x6f34659d",
     "size": 2,
     "text": "xor edx, edx",
     "hex": "33d2"
    },
    {
     "i": 112,
     "addr": "0x6f34659f",
     "size": 2,
     "text": "xor ecx, ecx",
     "hex": "33c9"
    },
    {
     "i": 113,
     "addr": "0x6f3465a1",
     "size": 5,
     "text": "call 0x6f34f3a0",
     "hex": "e8fa8d0000"
    },
    {
     "i": 114,
     "addr": "0x6f3465a6",
     "size": 2,
     "text": "test eax, eax",
     "hex": "85c0"
    },
    {
     "i": 115,
     "addr": "0x6f3465a8",
     "size": 2,
     "text": "je 0x6f3465ba",
     "hex": "7410"
    },
    {
     "i": 116,
     "addr": "0x6f3465aa",
     "size": 6,
     "text": "mov eax, dword ptr [eax + 0x3bc]",
     "hex": "8b80bc030000"
    },
    {
     "i": 117,
     "addr": "0x6f3465b0",
     "size": 10,
     "text": "mov dword ptr [eax + 0x38c], 1",
     "hex": "c7808c03000001000000"
    },
    {
     "i": 118,
     "addr": "0x6f3465ba",
     "size": 2,
     "text": "mov esp, ebp",
     "hex": "8be5"
    },
    {
     "i": 119,
     "addr": "0x6f3465bc",
     "size": 1,
     "text": "pop ebp",
     "hex": "5d"
    },
    {
     "i": 120,
     "addr": "0x6f3465bd",
     "size": 3,
     "text": "ret 8",
     "hex": "c20800"
    }
   ],
   "last": "ret 8",
   "tail_after": "558bec83ec10f30f"
  }
 },
 "paircls": {
  "raw_pairs": 24,
  "ident_bytes": [
   [
    0,
    0
   ],
   [
    1,
    1
   ],
   [
    8,
    3
   ],
   [
    9,
    4
   ],
   [
    16,
    9
   ],
   [
    17,
    10
   ],
   [
    18,
    11
   ],
   [
    19,
    13
   ],
   [
    20,
    14
   ],
   [
    21,
    15
   ],
   [
    22,
    16
   ],
   [
    32,
    17
   ],
   [
    34,
    19
   ],
   [
    37,
    22
   ],
   [
    39,
    24
   ],
   [
    42,
    27
   ],
   [
    47,
    30
   ],
   [
    48,
    31
   ],
   [
    49,
    32
   ],
   [
    79,
    106
   ],
   [
    95,
    108
   ],
   [
    96,
    109
   ],
   [
    97,
    118
   ],
   [
    98,
    119
   ]
  ],
  "same_callee": [
   [
    1865696357,
    1865704560,
    "0x6f345e70"
   ],
   [
    1865696446,
    1865704602,
    "0x6f341a70"
   ],
   [
    1865696453,
    1865704529,
    "0x6f346ff0"
   ],
   [
    1865696471,
    1865704619,
    "0x6f03b720"
   ],
   [
    1865696471,
    1865704701,
    "0x6f03b720"
   ],
   [
    1865696646,
    1865704690,
    "0x6f03b630"
   ]
  ],
  "call_noise": [
   [
    25,
    27,
    "call 0x6f347330",
    "call 0x6f341a70"
   ],
   [
    63,
    52,
    "call 0x6f771f7a",
    "call 0x6f03b630"
   ],
   [
    181,
    56,
    "call 0x6f03e6e0",
    "call 0x6f03b720"
   ]
  ]
 },
 "callee_spec": {
  "pan": {
   "direct": [
    [
     "0x6f344465",
     "0x6f345e70"
    ],
    [
     "0x6f34446e",
     "0x6f347330"
    ],
    [
     "0x6f3444be",
     "0x6f341a70"
    ],
    [
     "0x6f3444c5",
     "0x6f346ff0"
    ],
    [
     "0x6f3444d7",
     "0x6f03b720"
    ],
    [
     "0x6f344514",
     "0x6f771f7a"
    ],
    [
     "0x6f344586",
     "0x6f03b630"
    ],
    [
     "0x6f3445ee",
     "0x6f342890"
    ],
    [
     "0x6f34461b",
     "0x6f03afb0"
    ],
    [
     "0x6f344658",
     "0x6f03af40"
    ],
    [
     "0x6f3446ee",
     "0x6f03e6e0"
    ]
   ],
   "indirect": [
    "0x6f344681",
    "0x6f3446a2",
    "0x6f344717",
    "0x6f344738"
   ]
  },
  "pos": {
   "direct": [
    [
     "0x6f34644a",
     "0x6f347210"
    ],
    [
     "0x6f346451",
     "0x6f346ff0"
    ],
    [
     "0x6f346470",
     "0x6f345e70"
    ],
    [
     "0x6f34649a",
     "0x6f341a70"
    ],
    [
     "0x6f3464ab",
     "0x6f03b720"
    ],
    [
     "0x6f3464f2",
     "0x6f03b630"
    ],
    [
     "0x6f3464fd",
     "0x6f03b720"
    ],
    [
     "0x6f34650c",
     "0x6f0528b0"
    ],
    [
     "0x6f34651d",
     "0x6f0528b0"
    ],
    [
     "0x6f34652e",
     "0x6f0528b0"
    ],
    [
     "0x6f34654b",
     "0x6f0527e0"
    ],
    [
     "0x6f34655a",
     "0x6f0527e0"
    ],
    [
     "0x6f346569",
     "0x6f0527e0"
    ],
    [
     "0x6f346573",
     "0x6f0529d0"
    ],
    [
     "0x6f34657d",
     "0x6f0529d0"
    ],
    [
     "0x6f346588",
     "0x6f054290"
    ],
    [
     "0x6f3465a1",
     "0x6f34f3a0"
    ]
   ],
   "indirect": []
  },
  "shared": [
   "0x6f03b630",
   "0x6f03b720",
   "0x6f341a70",
   "0x6f345e70",
   "0x6f346ff0"
  ],
  "pan_only": [
   "0x6f03af40",
   "0x6f03afb0",
   "0x6f03e6e0",
   "0x6f342890",
   "0x6f347330",
   "0x6f771f7a"
  ],
  "pos_only": [
   "0x6f0527e0",
   "0x6f0528b0",
   "0x6f0529d0",
   "0x6f054290",
   "0x6f347210",
   "0x6f34f3a0"
  ]
 },
 "crossjoin": {
  "0x6f03b630": {
   "census_n": 14,
   "pan_site_hit": "0x6f344586",
   "pos_site_hit": "0x6f3464f2",
   "census_contains_pan": true,
   "census_contains_pos": true,
   "census_sites": [
    "0x6f1f7cc1",
    "0x6f1f7d21",
    "0x6f341e83",
    "0x6f342013",
    "0x6f3422dc",
    "0x6f344408",
    "0x6f344586",
    "0x6f344871",
    "0x6f344942",
    "0x6f344d0e",
    "0x6f3463f7",
    "0x6f3464f2",
    "0x6f472eca",
    "0x6f6bd264"
   ]
  },
  "0x6f03b720": {
   "census_n": 597,
   "pan_site_hit": "0x6f3444d7",
   "pos_site_hit": "0x6f3464fd",
   "census_contains_pan": true,
   "census_contains_pos": true,
   "census_sites": [
    "0x6f030875",
    "0x6f03df98",
    "0x6f042800",
    "0x6f1e1de8",
    "0x6f1e2076",
    "0x6f1e20b6",
    "0x6f1e2d2b",
    "0x6f1e2d6b",
    "0x6f1e62a6",
    "0x6f1e66db",
    "0x6f1e671b",
    "0x6f1e678b",
    "0x6f1e67cb",
    "0x6f1e8686",
    "0x6f1e8b46",
    "0x6f1e9271",
    "0x6f1e9762",
    "0x6f1e983d",
    "0x6f1f7c95",
    "0x6f1f7cf5",
    "0x6f1fa72b",
    "0x6f1fa7db",
    "0x6f21cf7c",
    "0x6f21d2a2",
    "0x6f22f366",
    "0x6f23178e",
    "0x6f233c0b",
    "0x6f25cafd",
    "0x6f27d831",
    "0x6f341d6e",
    "0x6f34206b",
    "0x6f3444d7",
    "0x6f344897",
    "0x6f345f55",
    "0x6f346039",
    "0x6f3464ab",
    "0x6f3464fd",
    "0x6f3613ed",
    "0x6f363d9e",
    "0x6f3648cd",
    "0x6f364907",
    "0x6f366adb",
    "0x6f36e07c",
    "0x6f36f6da",
    "0x6f36f98a",
    "0x6f36fd20",
    "0x6f3700aa",
    "0x6f370188",
    "0x6f371223",
    "0x6f37588f",
    "0x6f3a1752",
    "0x6f3a6d8e",
    "0x6f3d898f",
    "0x6f3d8cff",
    "0x6f3d8e8f",
    "0x6f3d9023",
    "0x6f3dab91",
    "0x6f3dac6e",
    "0x6f3de623",
    "0x6f3de6d4",
    "0x6f3dee9e",
    "0x6f3df739",
    "0x6f3e1875",
    "0x6f3e196f",
    "0x6f3e2f58",
    "0x6f3e47aa",
    "0x6f3e4a81",
    "0x6f3e7ea7",
    "0x6f3ea770",
    "0x6f3ea7ad",
    "0x6f3ea813",
    "0x6f3ea9b5",
    "0x6f3eae06",
    "0x6f3eaf85",
    "0x6f3eb2cf",
    "0x6f3eb4cd",
    "0x6f3eb542",
    "0x6f3eb65a",
    "0x6f3ec5bc",
    "0x6f3ec62a",
    "0x6f3ec7dc",
    "0x6f3ec91d",
    "0x6f3ec998",
    "0x6f3eca79",
    "0x6f3ed47d",
    "0x6f3ed74e",
    "0x6f3ed83e",
    "0x6f3ee0b5",
    "0x6f3ef8f0",
    "0x6f3efbe0",
    "0x6f3efd90",
    "0x6f3efe7f",
    "0x6f3efea0",
    "0x6f3f00e8",
    "0x6f3f019d",
    "0x6f3f0243",
    "0x6f3f05b7",
    "0x6f3f6a6e",
    "0x6f3f7d0f",
    "0x6f3fa0d1",
    "0x6f3fa16c",
    "0x6f3fa4be",
    "0x6f3fa7df",
    "0x6f3faa2a",
    "0x6f3fd4ff",
    "0x6f3fdaab",
    "0x6f3febf5",
    "0x6f3ff15b",
    "0x6f3ff6db",
    "0x6f40466e",
    "0x6f4066de",
    "0x6f407e56",
    "0x6f407e90",
    "0x6f4080f5",
    "0x6f408fe2",
    "0x6f409095",
    "0x6f409981",
    "0x6f409fa5",
    "0x6f40a147",
    "0x6f40c0d1",
    "0x6f40c27d",
    "0x6f40c6ef",
    "0x6f417a9f",
    "0x6f419065",
    "0x6f4196a8",
    "0x6f41a9b1",
    "0x6f41a9f8",
    "0x6f41ad60",
    "0x6f41b2a3",
    "0x6f41c0c2",
    "0x6f41c13c",
    "0x6f41c147",
    "0x6f41c245",
    "0x6f41c2bf",
    "0x6f41c2ca",
    "0x6f41c599",
    "0x6f41c5a4",
    "0x6f41c711",
    "0x6f41c7a5",
    "0x6f41c7b0",
    "0x6f41cae9",
    "0x6f41da6d",
    "0x6f41e1a1",
    "0x6f472940",
    "0x6f476e30",
    "0x6f47734c",
    "0x6f47744d",
    "0x6f4775b3",
    "0x6f4776d9",
    "0x6f477b36",
    "0x6f477cc0",
    "0x6f4781df",
    "0x6f47a1ff",
    "0x6f47a27e",
    "0x6f47b3fa",
    "0x6f47bcc4",
    "0x6f47e5c5",
    "0x6f47f17f",
    "0x6f47fc7b",
    "0x6f480d57",
    "0x6f48118d",
    "0x6f49c22a",
    "0x6f49c318",
    "0x6f49daa0",
    "0x6f4a0aac",
    "0x6f4a0cb9",
    "0x6f4a0db3",
    "0x6f4a12ef",
    "0x6f4a1623",
    "0x6f4a587b",
    "0x6f4aaec7",
    "0x6f4ab1ac",
    "0x6f4ab292",
    "0x6f4ab944",
    "0x6f4acb26",
    "0x6f4acf39",
    "0x6f4ae1e7",
    "0x6f4af66b",
    "0x6f4af9ce",
    "0x6f4aff35",
    "0x6f4bd34c",
    "0x6f4bdccc",
    "0x6f4bf2ed",
    "0x6f4bf458",
    "0x6f4c5423",
    "0x6f4c6ecc",
    "0x6f4c901a",
    "0x6f4d1181",
    "0x6f4d118c",
    "0x6f4d134c",
    "0x6f4d226e",
    "0x6f4e29a3",
    "0x6f4e447d",
    "0x6f4e44f5",
    "0x6f4e6026",
    "0x6f4e6196",
    "0x6f4eae22",
    "0x6f4ed119",
    "0x6f4ed7ef",
    "0x6f4eda3e",
    "0x6f4eda8e",
    "0x6f4edae1",
    "0x6f4edcd8",
    "0x6f4ede88",
    "0x6f4edf49",
    "0x6f4ee130",
    "0x6f4ee335",
    "0x6f4ee395",
    "0x6f4eef1a",
    "0x6f4ef299",
    "0x6f4ef44e",
    "0x6f4ef49e",
    "0x6f4ef4ee",
    "0x6f4ef84f",
    "0x6f4efbeb",
    "0x6f4f045a",
    "0x6f4f11af",
    "0x6f4f12de",
    "0x6f4fa0b7",
    "0x6f4fb26a",
    "0x6f4fc0ef",
    "0x6f4fc25d",
    "0x6f4fc396",
    "0x6f4fc536",
    "0x6f4fc60d",
    "0x6f4fc9e0",
    "0x6f50021b",
    "0x6f500dcc",
    "0x6f504561",
    "0x6f504711",
    "0x6f5234b1",
    "0x6f52351d",
    "0x6f5267fe",
    "0x6f526952",
    "0x6f526c85",
    "0x6f528d0c",
    "0x6f52b807",
    "0x6f52cea8",
    "0x6f52fb1b",
    "0x6f53038c",
    "0x6f530848",
    "0x6f5312b4",
    "0x6f532317",
    "0x6f53234d",
    "0x6f53257e",
    "0x6f532610",
    "0x6f5326f9",
    "0x6f532e3a",
    "0x6f53ccfa",
    "0x6f53cd66",
    "0x6f541431",
    "0x6f54145b",
    "0x6f546ea5",
    "0x6f549698",
    "0x6f54c457",
    "0x6f54ce0b",
    "0x6f54cf5b",
    "0x6f54d043",
    "0x6f54deaa",
    "0x6f54df72",
    "0x6f54e1b3",
    "0x6f54e217",
    "0x6f561ac8",
    "0x6f561f39",
    "0x6f562f2e",
    "0x6f563b8f",
    "0x6f563baa",
    "0x6f564bd8",
    "0x6f564d30",
    "0x6f567f70",
    "0x6f568162",
    "0x6f56d2b6",
    "0x6f56d362",
    "0x6f56d57f",
    "0x6f56da9e",
    "0x6f56dbb3",
    "0x6f56e1ad",
    "0x6f56e446",
    "0x6f56e5d6",
    "0x6f56ecd7",
    "0x6f56efb4",
    "0x6f56fdc1",
    "0x6f56ff8a",
    "0x6f570a34",
    "0x6f5711b9",
    "0x6f5717df",
    "0x6f571809",
    "0x6f571976",
    "0x6f572627",
    "0x6f5738df",
    "0x6f573906",
    "0x6f57d7f5",
    "0x6f57daef",
    "0x6f57dbaf",
    "0x6f57dd41",
    "0x6f57f6d8",
    "0x6f5807fd",
    "0x6f581a84",
    "0x6f58623a",
    "0x6f5863cc",
    "0x6f5877b0",
    "0x6f587da4",
    "0x6f587e8b",
    "0x6f5886f6",
    "0x6f58884b",
    "0x6f5891e4",
    "0x6f5898c6",
    "0x6f58fed7",
    "0x6f590912",
    "0x6f590f4b",
    "0x6f59186d",
    "0x6f5918c6",
    "0x6f591a97",
    "0x6f592042",
    "0x6f5b2ae6",
    "0x6f5b3d92",
    "0x6f5b69aa",
    "0x6f5b6a38",
    "0x6f5b770d",
    "0x6f5b8b5b",
    "0x6f5b94d8",
    "0x6f5b9768",
    "0x6f5ba168",
    "0x6f5bb5a2",
    "0x6f5bb5e3",
    "0x6f5bb617",
    "0x6f5bb7a3",
    "0x6f5bb7d7",
    "0x6f5bc534",
    "0x6f5bc5b3",
    "0x6f5bd15d",
    "0x6f5bd301",
    "0x6f5bd331",
    "0x6f5bd870",
    "0x6f5c8bd7",
    "0x6f5ca056",
    "0x6f5cb948",
    "0x6f5ccebe",
    "0x6f5cd17b",
    "0x6f5cd1cf",
    "0x6f5da9a2",
    "0x6f5dac72",
    "0x6f5dafac",
    "0x6f5dc478",
    "0x6f5ddf56",
    "0x6f5dec77",
    "0x6f5dec9f",
    "0x6f5dfe67",
    "0x6f5e011a",
    "0x6f5e0b50",
    "0x6f5e1f7d",
    "0x6f5e367c",
    "0x6f5e375d",
    "0x6f5e3822",
    "0x6f5e3b05",
    "0x6f5e3cb0",
    "0x6f5e3ea9",
    "0x6f5e4111",
    "0x6f5e4688",
    "0x6f5e53d8",
    "0x6f5e566f",
    "0x6f5e5734",
    "0x6f5e5ad5",
    "0x6f5e653c",
    "0x6f5e65f9",
    "0x6f5e683c",
    "0x6f5e69cb",
    "0x6f5e6c6b",
    "0x6f5e6dad",
    "0x6f5e6f31",
    "0x6f5e7c1d",
    "0x6f5e809f",
    "0x6f5e8168",
    "0x6f5e8208",
    "0x6f5e87a0",
    "0x6f5e8885",
    "0x6f5e8900",
    "0x6f5e9801",
    "0x6f5e9e73",
    "0x6f5ea2d1",
    "0x6f5ea972",
    "0x6f5eab6a",
    "0x6f5ead22",
    "0x6f5eb216",
    "0x6f5eb8a8",
    "0x6f5ebcaf",
    "0x6f5ebfde",
    "0x6f5ec0e5",
    "0x6f5ec48e",
    "0x6f5ec4ba",
    "0x6f5ecd9a",
    "0x6f5ed191",
    "0x6f5ed772",
    "0x6f5ed7f3",
    "0x6f5ede3a",
    "0x6f5ee49c",
    "0x6f5ee4c3",
    "0x6f5ef957",
    "0x6f5ef9f1",
    "0x6f5eff89",
    "0x6f5f196e",
    "0x6f5f1dca",
    "0x6f5f2c70",
    "0x6f5f2d25",
    "0x6f5f3236",
    "0x6f5f35b6",
    "0x6f607715",
    "0x6f60774b",
    "0x6f60ea7d",
    "0x6f60ef7a",
    "0x6f6114a9",
    "0x6f61171e",
    "0x6f61176e",
    "0x6f6117be",
    "0x6f611d88",
    "0x6f611df8",
    "0x6f612df3",
    "0x6f6130e1",
    "0x6f613102",
    "0x6f613725",
    "0x6f6151e9",
    "0x6f61d7ce",
    "0x6f61ee3e",
    "0x6f62020e",
    "0x6f620286",
    "0x6f623e40",
    "0x6f624765",
    "0x6f6247de",
    "0x6f6248c2",
    "0x6f62493b",
    "0x6f626117",
    "0x6f629bdb",
    "0x6f62a540",
    "0x6f62a5fa",
    "0x6f62a69a",
    "0x6f62dc8e",
    "0x6f62df03",
    "0x6f62df0f",
    "0x6f62dfc3",
    "0x6f62dfce",
    "0x6f62e1b9",
    "0x6f62e453",
    "0x6f62f151",
    "0x6f62fbf2",
    "0x6f62fca6",
    "0x6f63164d",
    "0x6f63198e",
    "0x6f632b0b",
    "0x6f632cb9",
    "0x6f632f1b",
    "0x6f632f96",
    "0x6f633544",
    "0x6f6339d2",
    "0x6f633dd6",
    "0x6f63438c",
    "0x6f6349b0",
    "0x6f634be7",
    "0x6f634c87",
    "0x6f634d22",
    "0x6f6357d9",
    "0x6f635b57",
    "0x6f6361f2",
    "0x6f63626f",
    "0x6f636674",
    "0x6f636717",
    "0x6f636ae4",
    "0x6f636df7",
    "0x6f638c9d",
    "0x6f639533",
    "0x6f63cc5c",
    "0x6f63cd8b",
    "0x6f63ddb5",
    "0x6f63de67",
    "0x6f642e7d",
    "0x6f64c217",
    "0x6f651013",
    "0x6f6520ec",
    "0x6f65aba6",
    "0x6f6611ca",
    "0x6f6625ab",
    "0x6f666d64",
    "0x6f669bf9",
    "0x6f66a485",
    "0x6f66a5dd",
    "0x6f66a5f3",
    "0x6f66aaef",
    "0x6f66d921",
    "0x6f66e26d",
    "0x6f672469",
    "0x6f673c7f",
    "0x6f6775d8",
    "0x6f677658",
    "0x6f67a3e6",
    "0x6f67c600",
    "0x6f67e877",
    "0x6f67fe9b",
    "0x6f685524",
    "0x6f68559d",
    "0x6f6a010c",
    "0x6f6a0127",
    "0x6f6a1fbe",
    "0x6f6a201e",
    "0x6f6a3c3f",
    "0x6f6a4394",
    "0x6f6a5a09",
    "0x6f6a6aa7",
    "0x6f6b0673",
    "0x6f6b0783",
    "0x6f6b0893",
    "0x6f6b1c05",
    "0x6f6b2001",
    "0x6f6b2617",
    "0x6f6b278b",
    "0x6f6b2d39",
    "0x6f6b2e5d",
    "0x6f6b46ee",
    "0x6f6b5079",
    "0x6f6b5d6f",
    "0x6f6b617f",
    "0x6f6b639f",
    "0x6f6b7219",
    "0x6f6b7240",
    "0x6f6b73b2",
    "0x6f6b743d",
    "0x6f6b74b9",
    "0x6f6bb74d",
    "0x6f6bcb11",
    "0x6f6bd89b",
    "0x6f6bd953",
    "0x6f6bdbfe",
    "0x6f76712f",
    "0x6f88ca55",
    "0x6f88df4d",
    "0x6f88f53d",
    "0x6f88f768",
    "0x6f88f7b4",
    "0x6f88f7d6",
    "0x6f88f861",
    "0x6f88f9ba",
    "0x6f8901dc",
    "0x6f890303",
    "0x6f890323",
    "0x6f890434",
    "0x6f89047e",
    "0x6f8904a8",
    "0x6f891c07",
    "0x6f8922ad",
    "0x6f894ddc",
    "0x6f894e03",
    "0x6f894f4b",
    "0x6f8954f7",
    "0x6f89818d",
    "0x6f898a9c",
    "0x6f898abd",
    "0x6f898bd4",
    "0x6f8999cd",
    "0x6f89a934",
    "0x6f89a949",
    "0x6f89b664",
    "0x6f89b8ad",
    "0x6f89defb",
    "0x6f89df1c",
    "0x6f89df3d",
    "0x6f89edfa",
    "0x6f89ef12",
    "0x6f89f7be",
    "0x6f8a19d6",
    "0x6f8a1a05",
    "0x6f8a3505",
    "0x6f8a43fc",
    "0x6f8a543c",
    "0x6f8a545d",
    "0x6f8a5c8d",
    "0x6f8a5cae",
    "0x6f8a5ccf",
    "0x6f8a5ebf",
    "0x6f8a6d03",
    "0x6f8a6e55",
    "0x6f8a6fb7",
    "0x6f8a7e46",
    "0x6f8a8558",
    "0x6f8a85dd",
    "0x6f8a8fab",
    "0x6f8a959b",
    "0x6f8a9633",
    "0x6f8a9e79",
    "0x6f8a9ffa",
    "0x6f8aaed1",
    "0x6f8ab95b",
    "0x6f8abb27",
    "0x6f8abc0e",
    "0x6f8ad0d3",
    "0x6f8ad1b8",
    "0x6f8ad32f",
    "0x6f8ad4c0",
    "0x6f8ad8c3",
    "0x6f8adbdb"
   ]
  },
  "0x6f341a70": {
   "census_n": 7,
   "pan_site_hit": "0x6f3444be",
   "pos_site_hit": "0x6f34649a",
   "census_contains_pan": true,
   "census_contains_pos": true,
   "census_sites": [
    "0x6f341dac",
    "0x6f3421ee",
    "0x6f3444be",
    "0x6f3447e5",
    "0x6f346277",
    "0x6f34649a",
    "0x6f37c5e3"
   ]
  },
  "0x6f345e70": {
   "census_n": 5,
   "pan_site_hit": "0x6f344465",
   "pos_site_hit": "0x6f346470",
   "census_contains_pan": true,
   "census_contains_pos": true,
   "census_sites": [
    "0x6f1f41f8",
    "0x6f1f4339",
    "0x6f344465",
    "0x6f344cca",
    "0x6f346470"
   ]
  },
  "0x6f346ff0": {
   "census_n": 4,
   "pan_site_hit": "0x6f3444c5",
   "pos_site_hit": "0x6f346451",
   "census_contains_pan": true,
   "census_contains_pos": true,
   "census_sites": [
    "0x6f3444c5",
    "0x6f3447fd",
    "0x6f346451",
    "0x6f346a6c"
   ]
  }
 },
 "consts": {
  "pan_speed_max": {
   "va": "0x6f98b410",
   "f": 4000.0
  },
  "pan_speed_min": {
   "va": "0x6f951ea8",
   "f": 3000.0
  },
  "pan_dist_eps": {
   "va": "0x6f956678",
   "f": 0.0010000000474974513
  },
  "pan_recip_one": {
   "va": "0x6f950d8c",
   "f": 1.0
  },
  "abs_mask": "0x6f95a890",
  "gs_cookie": "0x6fb6a774",
  "seh_scope": "0x6f8d8d80",
  "pos_thresh_global": {
   "va": "0x6fbb8288",
   "raw_backed": false
  }
 },
 "callers": {
  "pan": {
   "va_hex": "0x6f344420",
   "e8_sites": [
    "0x6f1f198c",
    "0x6f1f1aa3",
    "0x6f209fc8"
   ],
   "e9_sites": [],
   "e8_hosts": [
    {
     "host": 1864309072,
     "extent": [
      "0x6f1f1950",
      "0x6f1f1993"
     ],
     "bytes": 67,
     "boundary": "ret+cc(12)"
    },
    {
     "host": 1864309344,
     "extent": [
      "0x6f1f1a60",
      "0x6f1f1aaa"
     ],
     "bytes": 74,
     "boundary": "ret+cc(6)"
    },
    {
     "host": 1864408896,
     "extent": [
      "0x6f209f40",
      "0x6f20a30e"
     ],
     "bytes": 974,
     "boundary": "ret+cc(2)"
    }
   ],
   "e9_hosts": [],
   "dword": []
  },
  "pos": {
   "va_hex": "0x6f346440",
   "e8_sites": [
    "0x6f1f423a",
    "0x6f343dc0",
    "0x6f344250",
    "0x6f34dad6",
    "0x6f34db65",
    "0x6f37c611"
   ],
   "e9_sites": [],
   "e8_hosts": [
    {
     "host": 1864319488,
     "extent": [
      "0x6f1f4200",
      "0x6f1f4241"
     ],
     "bytes": 65,
     "boundary": "ret+cc(12)"
    },
    {
     "host": 1865694272,
     "extent": [
      "0x6f343c40",
      "0x6f343dcc"
     ],
     "bytes": 396,
     "boundary": "ret+cc(4)"
    },
    {
     "host": 1865694672,
     "extent": [
      "0x6f343dd0",
      "0x6f344413"
     ],
     "bytes": 1603,
     "boundary": "ret+cc(12)"
    },
    {
     "host": 1865734816,
     "extent": [
      "0x6f34daa0",
      "0x6f34dae0"
     ],
     "bytes": 64,
     "boundary": "ret+prologue"
    },
    {
     "host": 1865734880,
     "extent": [
      "0x6f34dae0",
      "0x6f34db72"
     ],
     "bytes": 146,
     "boundary": "ret+cc(12)"
    },
    {
     "host": 1865925920,
     "extent": [
      "0x6f37c520",
      "0x6f37c656"
     ],
     "bytes": 310,
     "boundary": "ret+cc(10)"
    }
   ],
   "e9_hosts": [],
   "dword": []
  }
 }
}''')

# ---------------- 自检（PIN 对拍） ----------------
Z = P

check("S0 dll sha256", dll_sha == Z["dll_sha"])
check("S0 .text 带", [hex(tva), hex(tvsize)] == Z["text"])

pan, pos = R["bodies"]["pan"], R["bodies"]["pos"]
P_pan, P_pos = Z["bodies"]["pan"], Z["bodies"]["pos"]
for nm, r, q in (("pan", pan, P_pan), ("pos", pos, P_pos)):
    check(f"S {nm} extent", [r["start_hex"], r["end_hex"]] == [q["start_hex"], q["end_hex"]])
    check(f"S {nm} bytes/count", [r["bytes"], r["count"]] == [q["bytes"], q["count"]])
    check(f"S {nm} sha", r["sha"] == q["sha"])
    check(f"S {nm} head_hex", r["head_hex"] == q["head_hex"])
    check(f"S {nm} boundary", r["boundary"] == q["boundary"])
    check(f"S {nm} tail_after", r["tail_after"] == q["tail_after"])
    check(f"S {nm} cond_out=0", len(r["cond_out"]) == 0 and len(q["cond_out"]) == 0)
    check(f"S {nm} seq 全同", [x["text"] for x in r["seq"]] == [x["text"] for x in q["seq"]])
check("S pos 384B＝e0313 既档 join", pos["bytes"] == 384)

pc = R["paircls"]
check("S pair raw_pairs", len(pc["raw_pairs"]) == Z["paircls"]["raw_pairs"])
check("S pair ident 全同", [[a, b] for a, b in pc["ident_bytes"]] == Z["paircls"]["ident_bytes"])
check("S pair same_callee 全同", [[a, b, t] for a, b, t in pc["same_callee"]] == Z["paircls"]["same_callee"])
check("S pair call_noise 计", len(pc["call_noise"]) == len(Z["paircls"]["call_noise"]))
check("S pair ident=24", len(pc["ident_bytes"]) == 24)
check("S pair same_callee=6", len(pc["same_callee"]) == 6)
check("S pair call_noise=3", len(pc["call_noise"]) == 3)

sp = R["callee_spec"]
check("S shared callee 集", sp["shared"] == Z["callee_spec"]["shared"])
check("S shared callee 数=5", len(sp["shared"]) == 5)
check("S pan_only", sp["pan_only"] == Z["callee_spec"]["pan_only"])
check("S pos_only", sp["pos_only"] == Z["callee_spec"]["pos_only"])
check("S pan direct 谱", sp["pan"]["direct"] == Z["callee_spec"]["pan"]["direct"])
check("S pan indirect=4(vt[0] 析构站)", len(sp["pan"]["indirect"]) == 4 and len(Z["callee_spec"]["pan"]["indirect"]) == 4)
check("S pos direct 谱", sp["pos"]["direct"] == Z["callee_spec"]["pos"]["direct"])
check("S pos indirect=0", len(sp["pos"]["indirect"]) == 0)

cj = R["crossjoin"]
for t in sp["shared"]:
    z = Z["crossjoin"][t]
    check(f"S crossjoin {t} census_n", cj[t]["census_n"] == z["census_n"])
    check(f"S crossjoin {t} pan/pos 站命中", cj[t]["census_contains_pan"] and cj[t]["census_contains_pos"])
check("S crossjoin 6f341a70 census=7（e0323:458 join）", cj["0x6f341a70"]["census_n"] == 7)
check("S crossjoin 6f345e70 census=5（e0323:426 join）", cj["0x6f345e70"]["census_n"] == 5)
check("S crossjoin 6f346ff0 census=4（e0323:417 join）", cj["0x6f346ff0"]["census_n"] == 4)

co = R["consts"]
check("S 常量 4000.0", co["pan_speed_max"] == 4000.0 and abs(Z["consts"]["pan_speed_max"]["f"] - 4000.0) < 1e-6)
check("S 常量 3000.0（e0323:56 min(4000,3000) join）", co["pan_speed_min"] == 3000.0 and abs(Z["consts"]["pan_speed_min"]["f"] - 3000.0) < 1e-6)
check("S 常量 0.001", abs(co["pan_dist_eps"] - 0.001) < 1e-6 and abs(Z["consts"]["pan_dist_eps"]["f"] - 0.001) < 1e-6)
check("S 常量 1.0", co["pan_recip_one"] == 1.0)
check("S pos 阈全局 BSS 非静态位", co["pos_thresh_backed"] is False and Z["consts"]["pos_thresh_global"]["raw_backed"] is False)

cp = R["callers"]["pan"]
Zp = Z["callers"]["pan"]
check("S pan E8 恰 3 站", cp["e8_sites"] == Zp["e8_sites"] and len(cp["e8_sites"]) == 3)
for i, h in enumerate(cp["e8_hosts"]):
    zh = Zp["e8_hosts"][i]
    same = h is not None and zh is not None and h["host"] == zh["host"] and h["extent"] == zh["extent"] and h["bytes"] == zh["bytes"]
    check(f"S pan E8[{i}] 宿主归容 {cp['e8_sites'][i]}", same)
check("S pan E9=0", cp["e9_sites"] == [] and Zp["e9_sites"] == [])
check("S pan dword=0", cp["dword"] == [] and Zp["dword"] == [])
check("S pan 宿主 join＝e0213:189（JASS 族两薄壳＋CameraSetup 核）",
      {h["host"] for h in cp["e8_hosts"] if h} == {0x6F1F1950, 0x6F1F1A60, 0x6F209F40})

cq = R["callers"]["pos"]
Zq = Z["callers"]["pos"]
check("S pos E8 恰 6 站（e0313 join）", cq["e8_sites"] == Zq["e8_sites"] and len(cq["e8_sites"]) == 6)
for i, h in enumerate(cq["e8_hosts"]):
    zh = Zq["e8_hosts"][i]
    same = h is not None and zh is not None and h["host"] == zh["host"] and h["extent"] == zh["extent"] and h["bytes"] == zh["bytes"]
    check(f"S pos E8[{i}] 宿主归容 {cq['e8_sites'][i]}", same)
check("S pos E9=0", cq["e9_sites"] == [] and Zq["e9_sites"] == [])
check("S pos dword=0", cq["dword"] == [] and Zq["dword"] == [])
check("S pos 宿主 join＝{e0253 native·e0313 模式域·e0340:564 双体·e0340:928 拖拽提交}",
      {h["host"] for h in cq["e8_hosts"] if h}
      == {0x6F1F4200, 0x6F343C40, 0x6F343DD0, 0x6F34DAA0, 0x6F34DAE0, 0x6F37C520})
check("S pos 宿主 extent join＝6f34daa0 64B（e0340:564）",
      cq["e8_hosts"][3] is not None and cq["e8_hosts"][3]["bytes"] == 64 and cq["e8_hosts"][3]["extent"] == ["0x6f34daa0", "0x6f34dae0"])
check("S pos 宿主 extent join＝6f34dae0 146B（e0340:564）",
      cq["e8_hosts"][4] is not None and cq["e8_hosts"][4]["bytes"] == 146 and cq["e8_hosts"][4]["extent"] == ["0x6f34dae0", "0x6f34db72"])
check("S pos 宿主 extent join＝6f37c520 310B（e0340:928）",
      cq["e8_hosts"][5] is not None and cq["e8_hosts"][5]["bytes"] == 310 and cq["e8_hosts"][5]["extent"] == ["0x6f37c520", "0x6f37c656"])
check("S pos 宿主新钉＝6f343c40 396B", cq["e8_hosts"][1] is not None and cq["e8_hosts"][1]["bytes"] == 396)
check("S pos 宿主 join＝6f343dd0（e0313 模式域体既档）", cq["e8_hosts"][2] is not None and cq["e8_hosts"][2]["host"] == 0x6F343DD0)

lines = []
A = lines.append
B = Z["bodies"]
C = Z["paircls"]
S = Z["callee_spec"]
K = Z["consts"]
L = Z["callers"]
A("evidence/summaries/e0340-camdiff-ev.txt -- BATTLE-CASTDIFF-EV R586 两瞬移面体级转录对拍（零桥 capstone＋PE 直读·零 REA job·builder 机读注入零手抄）")
A("")
A("== 两体真界 ==")
A("FUN_6f344420（产品承载 PanCameraTo 瞬移核·thiscall (x,y,z,withZ) ret 0x10）own-body [" + B["pan"]["start_hex"] + "," + B["pan"]["end_hex"] + ") " + str(B["pan"]["bytes"]) + "B/" + str(B["pan"]["count"]) + " 条 sha " + B["pan"]["sha"] + "＝尾 " + B["pan"]["boundary"] + "（cc 垫→0x6f344750 孪生 timed 核序言）·早退 ret@0x6f34459c（je 0x6f34454f→0x6f34459f 域内跳自证＝非体尾）·cond_out=0（条件跳全体内）")
A("FUN_6f346440（引擎跟随尾提交原语/SetCameraPosition 主写方·thiscall (x,y) ret 8）own-body [" + B["pos"]["start_hex"] + "," + B["pos"]["end_hex"] + ") " + str(B["pos"]["bytes"]) + "B/" + str(B["pos"]["count"]) + " 条 sha " + B["pos"]["sha"] + "＝尾 " + B["pos"]["boundary"] + "·bytes=384 与 e0313 既档 384B 恰合")
A("")
A("== 逐位对拍分类（差异位按指令下标） ==")
A("文本全同对（字节全同·共享骨架）＝" + str(len(C["ident_bytes"])) + " 位：" + " ".join(str(a) + "≡" + str(b) for a, b in C["ident_bytes"]))
A("同靶异站 call 对＝" + str(len(C["same_callee"])) + " 对：" + "；".join("pan[" + str(a) + "]≡pos[" + str(b) + "]→" + t for a, b, t in C["same_callee"]))
A("归一 call 互撞噪声对＝" + str(len(C["call_noise"])) + "（不计数为对齐）·rel32 位移伪差＝0 位（同靶绝对值全等·站间位移差非靶差）")
A("callee 谱交集（共享骨架 5 靶）＝{" + ",".join(S["shared"]) + "}")
A("pan-only callee＝{" + ",".join(S["pan_only"]) + "}（模式清除/sqrt/tween 族 6·vt[0] 析构站×4 间接）")
A("pos-only callee＝{" + ",".join(S["pos_only"]) + "}（软浮差链 6 原语/头调/CGameUI 门）")
A("")
A("== 共享 callee census 双侧站 join ==")
for t in S["shared"]:
    z = Z["crossjoin"][t]
    A(t + " E8 census=" + str(z["census_n"]) + " 站·含 pan 站 " + ("✓" if z["census_contains_pan"] else "✗") + "·含 pos 站 " + ("✓" if z["census_contains_pos"] else "✗"))
A("（6f341a70=7 站＝e0323:458 join·6f345e70=5 站＝e0323:426 join·6f346ff0=4 站＝e0323:417 join·三方既档全中）")
A("")
A("== 常量表（.rdata 机读） ==")
A("pan 速度域＝[0x6f98b410]=" + str(K["pan_speed_max"]["f"]) + " / [0x6f951ea8]=" + str(K["pan_speed_min"]["f"]) + "（comiss+ja@0x6f34448c＝min 选择＝e0323:56「定速 min(4000,3000)=3000.0 u/s」指令级坐实）·距离阈 [0x6f956678]=" + str(K["pan_dist_eps"]["f"]) + "·倒数 [0x6f950d8c]=" + str(K["pan_recip_one"]["f"]) + "·abs 掩码 0x6f95a890·GS cookie 0x6fb6a774（e0341 join）·SEH scope 0x6f8d8d80")
A("pos 位移阈全局 [0x6fbb8288]＝.data 段非静态位（raw 未承载＝BSS 形·e0313:1162 沿留「运行期值」承原样·静态不可读机证）")
A("")
A("== caller 谱（E8+E9+dword 三通道） ==")
A("FUN_6f344420：E8 恰 3 " + str(L["pan"]["e8_sites"]))
for i, s in enumerate(L["pan"]["e8_sites"]):
    h = L["pan"]["e8_hosts"][i]
    A("  站 " + s + " ∈宿主 " + str(h["host"]) + " [" + h["extent"][0] + "," + h["extent"][1] + ") " + str(h["bytes"]) + "B（" + h["boundary"] + "）")
A("  宿主身份 join＝0x6f1f1950/0x6f1f1a60（JASS PanCameraTo 族 native 薄壳·e0213:189）＋0x6f209f40（CameraSetup 应用核·e0213:189·本窗真界精化 974B）＝E9=0·dword=0（.text/.rdata/.data 三节）")
A("FUN_6f346440：E8 恰 6 " + str(L["pos"]["e8_sites"]))
for i, s in enumerate(L["pos"]["e8_sites"]):
    h = L["pos"]["e8_hosts"][i]
    A("  站 " + s + " ∈宿主 " + str(h["host"]) + " [" + h["extent"][0] + "," + h["extent"][1] + ") " + str(h["bytes"]) + "B（" + h["boundary"] + "）")
A("  宿主身份 join＝0x6f1f4200（SetCameraPosition native·e0253）＋0x6f343dd0（模式域体·e0313）＋0x6f34daa0 64B/0x6f34dae0 146B（e0340:564 PanCameraTo 核心 wrapper/跟随体·双向既档）＋0x6f37c520 310B（拖拽提交体·e0340:928）＋0x6f343c40 396B（本窗新钉宿主）＝E9=0·dword=0")
A("宿主归容配方＝终结者判据（前字节∈{cc 墙尾,c3,c2xx,e9,eb}）＋prologue 形双门——初版配方（序言形独门）三站偏移实证 {0x6f34daa3/0x6f209f47/0x6f343dd6}＝体内 56 8b f1 惯式伪入口；修后全数对合既档（勘正入档 lesson）")
A("")
A("== 语义归判（调用契约差异·业务名不发明） ==")
A("共同前段骨架＝FUN_6f345e70(0,0,0,0,0) 清 target controller→FUN_6f341a70 边界投影→FUN_6f346ff0 取消旧 pan tween（句柄释放·e0323:417 join）→FUN_6f03b720 现位 getter")
A("pan（FUN_6f344420·产品承载）＝dist=|target−current|→sqrt（0x6f771f7a）→|dist|<0.001 近支立即设位 FUN_6f03b630（站 0x6f344586）；否则 tween 支@0x6f34459f（dur=dist/speed·speed=min(4000,3000)=3000·方向归一·withZ 门 je 0x6f3446c6→z 支 FUN_6f342890/FUN_6f03afb0/FUN_6f03af40→[mgr+0x1e0] 槽换装＋[mgr+0x1cc]=1／主支 FUN_6f03e6e0→[mgr+0x464] 槽换装）＝速度型 tween 平移契约（R583 产品承载契约同形）")
A("pos（FUN_6f346440·引擎跟随尾提交原语）＝头调 FUN_6f347210＋FUN_6f346ff0＋FUN_6f345e70(0,0,0,0,0)→投影 {x,y,0}→FUN_6f03b630 单一路径立即设位（站 0x6f3464f2·无速度域无 tween 生成）→二次现位读（站 0x6f3464fd）→软浮差链 FUN_6f0528b0×3→FUN_6f0527e0×3→FUN_6f0529d0×2→FUN_6f054290→comiss [0x6fbb8288]（站 0x6f346592·e0313 join）→jbe 0x6f3465ba→FUN_6f34f3a0() CGameUI 门≠0→[[ui+0x3bc]+0x38c]=1 监听器脏旗（站 0x6f3465b0·e0313 join）＝立即落位＋位移超阈通知契约")
A("差异归判＝引擎跟随链两通道（FUN_6f34daa0 wrapper 站 0x6f34dad6/FUN_6f34dae0 跟随体站 0x6f34db65）皆投 FUN_6f346440＝无 tween 立即落位＋脏旗通知；产品 cam_follow.rs 承载投 FUN_6f344420＝定速 3000 tween 平移。两瞬移面差异就此体级闭合；R583「按契约承载不猜替换」裁定由本节证据支撑（替换决策归写码窗·本窗不裁·业务名不发明）")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0340_camdiff_ev.py（builder build_probe.py→facts.json 机械注入·工作件 .local/battle-castdiff-ev-r586/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and SUMMARY_TAG.encode("utf-8") not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
