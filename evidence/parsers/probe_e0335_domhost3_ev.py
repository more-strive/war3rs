# -*- coding: utf-8 -*-
"""BATTLE-DOMHOST3-EV 探针：R630② 兑现＝出站新登记 32 callee own-body 逐句（R634·零桥 capstone＋PE 直读·零新 REA job）＋勘正段＝R630 摘要 CALLEE_LINE 32 枚 extent 手抄伪影机械 diff。
面A 32 体 extent 复钉（R630 PIN new_callees join 零漂移 32/32）
面B census 三通道＋宿主归容谱（163 宿主＝既档 56＋新 107 extent 级）
面C 逐句 SEQ 机械解（域词不猜）
面D 勘正段＝R630 摘要 CALLEE_LINE 32/32 手抄值 vs 机械真值逐枚 diff（builder 机械生成零手抄）
PIN 由 builder 自 Game.dll 机械读数注入（.local/domhost3-ev-r634/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_domhost3_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-domhost3-ev.txt"
R630_SUMMARY = ROOT + "/" + "evidence/summaries/e0335-domhost2-ev.txt"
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
nsec = int.from_bytes(data[e_lfanew + 6: e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20: e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28: e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k: k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    return None


def rd(va, n):
    o = v2o(va)
    return data[o: o + n] if o is not None else None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def walk(va, maxb=32768):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur: cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur: cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if any(data[j: j + 3] == p for p in PROLOGUES):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


def body_pin(head):
    ins, (st, en), note = walk(head)
    b = rd(st, en - st)
    pre = 0
    o = v2o(st) - 1
    while o >= 0 and data[o] == 0xCC:
        pre += 1
        o -= 1
    return {"bytes": en - st, "count": len(ins), "boundary": note,
            "sha": hashlib.sha256(b).hexdigest(), "head8": b[:8].hex(), "pre_cc": pre,
            "ins": [(a, s, t) for a, s, t in ins]}


def e8_callers(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(b"\xe8", pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            s2 = sva + idx
            if s2 + 5 + rel == target:
                hits.append(s2)
            pos = idx + 1
    return hits


def e9_callers(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(b"\xe9", pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            s2 = sva + idx
            if s2 + 5 + rel == target:
                hits.append(s2)
            pos = idx + 1
    return hits


def jcc_sites(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        for op in list(range(0x70, 0x80)) + [0xEB]:
            pos = 0
            while True:
                idx = blob.find(bytes([op]), pos)
                if idx < 0 or idx + 2 > rs:
                    break
                rel = int.from_bytes(blob[idx + 1: idx + 2], "little", signed=True)
                s2 = sva + idx
                if s2 + 2 + rel == target:
                    hits.append(s2)
                pos = idx + 1
        pos = 0
        while True:
            idx = blob.find(b"\x0f", pos)
            if idx < 0 or idx + 6 > rs:
                break
            if 0x80 <= blob[idx + 1] <= 0x8F:
                rel = int.from_bytes(blob[idx + 2: idx + 6], "little", signed=True)
                s2 = sva + idx
                if s2 + 6 + rel == target:
                    hits.append(s2)
            pos = idx + 1
    return hits


def dword_sites(val):
    needle = struct.pack("<I", val)
    hits = []
    for nm, sva, v, raw, rs in secs:
        blob = data[raw: raw + rs]
        pos = 0
        while True:
            idx = blob.find(needle, pos)
            if idx < 0:
                break
            hits.append((sva + idx, nm))
            pos = idx + 1
    return hits


def host_out(site, back=0x3000):
    o0 = v2o(site)
    cands = []
    for d in range(4, back):
        p = o0 - d
        if any(data[p: p + 3] == q for q in PROLOGUES):
            cand = site - d
            try:
                ins, (st, en), note = walk(cand)
            except Exception:
                continue
            if note in ("maxb", "decode-fail"):
                continue
            if st <= site < en:
                cands.append(cand)
    return (min(cands), len(cands)) if cands else (None, 0)


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "bodies": {
  "0x6f03ae60": {
   "bytes": 29,
   "count": 10,
   "boundary": "ret+cc(3)",
   "sha": "e0eb5d5f1b9fcadd6f6a983b9e54ae62849c938fdd1a033d9a9015aca4cfb48c",
   "head8": "558bec8b510c8b49",
   "pre_cc": 6,
   "e8_n": 87,
   "e8_sites": [
    "0x6f391e8e",
    "0x6f398f7c",
    "0x6f399073",
    "0x6f3b0f60",
    "0x6f3bbe6c",
    "0x6f3bbeff",
    "0x6f3bc11d",
    "0x6f3bcb3f",
    "0x6f3bcdef",
    "0x6f3bd3f0",
    "0x6f3da071",
    "0x6f3dad85",
    "0x6f3e17d2",
    "0x6f3e4b6b",
    "0x6f3f07c0",
    "0x6f404ddd",
    "0x6f49de08",
    "0x6f4a19cb",
    "0x6f4ab86f",
    "0x6f4be921",
    "0x6f4e62f5",
    "0x6f4e6bf3",
    "0x6f4e6c2b",
    "0x6f501170",
    "0x6f5026c9",
    "0x6f5040e5",
    "0x6f50da90",
    "0x6f525634",
    "0x6f52950c",
    "0x6f540d5f",
    "0x6f5484e1",
    "0x6f548681",
    "0x6f56b293",
    "0x6f586c4e",
    "0x6f586cb1",
    "0x6f5a8474",
    "0x6f5a8531",
    "0x6f5a8571",
    "0x6f5aab58",
    "0x6f5ac4ff",
    "0x6f5ac5d6",
    "0x6f5acbb7",
    "0x6f5acc7a",
    "0x6f5acfcc",
    "0x6f5acffb",
    "0x6f5cbaf6",
    "0x6f5cc3b5",
    "0x6f5dfc9d",
    "0x6f5e4f27",
    "0x6f5e558d",
    "0x6f5e55e8",
    "0x6f5e7626",
    "0x6f5eb13f",
    "0x6f5ec283",
    "0x6f5ecae1",
    "0x6f5ece5a",
    "0x6f5ef23f",
    "0x6f5f10b9",
    "0x6f5f2204",
    "0x6f60663d",
    "0x6f608a40",
    "0x6f608eba",
    "0x6f608f7d",
    "0x6f609021",
    "0x6f60dab0",
    "0x6f60dac1",
    "0x6f60e78c",
    "0x6f61c7f2",
    "0x6f620994",
    "0x6f6242b4",
    "0x6f62462e",
    "0x6f62466e",
    "0x6f62845e",
    "0x6f62fd29",
    "0x6f652fe8",
    "0x6f65302a",
    "0x6f653050",
    "0x6f65309a",
    "0x6f6530dd",
    "0x6f653102",
    "0x6f653423",
    "0x6f667b4c",
    "0x6f669b9f",
    "0x6f67fd80",
    "0x6f698f19",
    "0x6f8aa336",
    "0x6f8aa3b4"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f391e80": {
     "head": "0x6f391e80",
     "bytes": 40,
     "count": 14,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f391e8e"
     ]
    },
    "0x6f398f70": {
     "head": "0x6f398f70",
     "bytes": 24,
     "count": 8,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f398f7c"
     ]
    },
    "0x6f399060": {
     "head": "0x6f399060",
     "bytes": 95,
     "count": 36,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f399073"
     ]
    },
    "0x6f3b0ec0": {
     "head": "0x6f3b0ec0",
     "bytes": 337,
     "count": 96,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3b0f60"
     ]
    },
    "0x6f3bb8c0": {
     "head": "0x6f3bb8c0",
     "bytes": 1877,
     "count": 427,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f3bbe6c",
      "0x6f3bbeff"
     ]
    },
    "0x6f3bca10": {
     "head": "0x6f3bca10",
     "bytes": 610,
     "count": 179,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3bcb3f"
     ]
    },
    "0x6f3bcdd0": {
     "head": "0x6f3bcdd0",
     "bytes": 892,
     "count": 242,
     "boundary": "ret+cc(4)",
     "sites": [
      "0x6f3bcdef"
     ]
    },
    "0x6f3bd260": {
     "head": "0x6f3bd260",
     "bytes": 547,
     "count": 168,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3bd3f0"
     ]
    },
    "0x6f3d9fd0": {
     "head": "0x6f3d9fd0",
     "bytes": 305,
     "count": 97,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3da071"
     ]
    },
    "0x6f3dac10": {
     "head": "0x6f3dac10",
     "bytes": 542,
     "count": 191,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f3dad85"
     ]
    },
    "0x6f3e17a0": {
     "head": "0x6f3e17a0",
     "bytes": 123,
     "count": 43,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f3e17d2"
     ]
    },
    "0x6f3e4a20": {
     "head": "0x6f3e4a20",
     "bytes": 553,
     "count": 188,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f3e4b6b"
     ]
    },
    "0x6f3f0360": {
     "head": "0x6f3f0360",
     "bytes": 1418,
     "count": 380,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f3f07c0"
     ]
    },
    "0x6f404da0": {
     "head": "0x6f404da0",
     "bytes": 189,
     "count": 64,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f404ddd"
     ]
    },
    "0x6f49dd90": {
     "head": "0x6f49dd90",
     "bytes": 288,
     "count": 91,
     "boundary": "seamless",
     "sites": [
      "0x6f49de08"
     ]
    },
    "0x6f4a19b0": {
     "head": "0x6f4a19b0",
     "bytes": 67,
     "count": 25,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4a19cb"
     ]
    },
    "0x6f4ab820": {
     "head": "0x6f4ab820",
     "bytes": 185,
     "count": 68,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f4ab86f"
     ]
    },
    "0x6f4be810": {
     "head": "0x6f4be810",
     "bytes": 360,
     "count": 127,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f4be921"
     ]
    },
    "0x6f4e62b0": {
     "head": "0x6f4e62b0",
     "bytes": 147,
     "count": 55,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4e62f5"
     ]
    },
    "0x6f4e6b20": {
     "head": "0x6f4e6b20",
     "bytes": 648,
     "count": 240,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f4e6bf3",
      "0x6f4e6c2b"
     ]
    },
    "0x6f5010a0": {
     "head": "0x6f5010a0",
     "bytes": 290,
     "count": 98,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f501170"
     ]
    },
    "0x6f502610": {
     "head": "0x6f502610",
     "bytes": 291,
     "count": 101,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5026c9"
     ]
    },
    "0x6f504010": {
     "head": "0x6f504010",
     "bytes": 705,
     "count": 245,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5040e5"
     ]
    },
    "0x6f50d940": {
     "head": "0x6f50d940",
     "bytes": 999,
     "count": 319,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f50da90"
     ]
    },
    "0x6f5255d0": {
     "head": "0x6f5255d0",
     "bytes": 265,
     "count": 90,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f525634"
     ]
    },
    "0x6f529400": {
     "head": "0x6f529400",
     "bytes": 467,
     "count": 171,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f52950c"
     ]
    },
    "0x6f540d40": {
     "head": "0x6f540d40",
     "bytes": 89,
     "count": 32,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f540d5f"
     ]
    },
    "0x6f548490": {
     "head": "0x6f548490",
     "bytes": 189,
     "count": 71,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f5484e1"
     ]
    },
    "0x6f548630": {
     "head": "0x6f548630",
     "bytes": 216,
     "count": 78,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f548681"
     ]
    },
    "0x6f56b1f0": {
     "head": "0x6f56b1f0",
     "bytes": 258,
     "count": 86,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f56b293"
     ]
    },
    "0x6f586bd0": {
     "head": "0x6f586bd0",
     "bytes": 285,
     "count": 97,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f586c4e",
      "0x6f586cb1"
     ]
    },
    "0x6f5a83f0": {
     "head": "0x6f5a83f0",
     "bytes": 253,
     "count": 90,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f5a8474"
     ]
    },
    "0x6f5a84f0": {
     "head": "0x6f5a84f0",
     "bytes": 250,
     "count": 85,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f5a8531",
      "0x6f5a8571"
     ]
    },
    "0x6f5aab10": {
     "head": "0x6f5aab10",
     "bytes": 154,
     "count": 45,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f5aab58"
     ]
    },
    "0x6f5ac4d0": {
     "head": "0x6f5ac4d0",
     "bytes": 101,
     "count": 38,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f5ac4ff"
     ]
    },
    "0x6f5ac540": {
     "head": "0x6f5ac540",
     "bytes": 430,
     "count": 161,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f5ac5d6"
     ]
    },
    "0x6f5aca50": {
     "head": "0x6f5aca50",
     "bytes": 435,
     "count": 146,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5acbb7"
     ]
    },
    "0x6f5acc30": {
     "head": "0x6f5acc30",
     "bytes": 163,
     "count": 56,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5acc7a"
     ]
    },
    "0x6f5ace10": {
     "head": "0x6f5ace10",
     "bytes": 731,
     "count": 241,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f5acfcc",
      "0x6f5acffb"
     ]
    },
    "0x6f5cba70": {
     "head": "0x6f5cba70",
     "bytes": 323,
     "count": 112,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5cbaf6"
     ]
    },
    "0x6f5cc310": {
     "head": "0x6f5cc310",
     "bytes": 231,
     "count": 86,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f5cc3b5"
     ]
    },
    "0x6f5dfb50": {
     "head": "0x6f5dfb50",
     "bytes": 1944,
     "count": 604,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f5dfc9d"
     ]
    },
    "0x6f5e4ee0": {
     "head": "0x6f5e4ee0",
     "bytes": 228,
     "count": 79,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5e4f27"
     ]
    },
    "0x6f5e5460": {
     "head": "0x6f5e5460",
     "bytes": 674,
     "count": 207,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5e558d",
      "0x6f5e55e8"
     ]
    },
    "0x6f5e7530": {
     "head": "0x6f5e7530",
     "bytes": 311,
     "count": 100,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f5e7626"
     ]
    },
    "0x6f5eb100": {
     "head": "0x6f5eb100",
     "bytes": 105,
     "count": 41,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f5eb13f"
     ]
    },
    "0x6f5ec230": {
     "head": "0x6f5ec230",
     "bytes": 192,
     "count": 70,
     "boundary": "seamless",
     "sites": [
      "0x6f5ec283"
     ]
    },
    "0x6f5ec9a0": {
     "head": "0x6f5ec9a0",
     "bytes": 487,
     "count": 160,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f5ecae1"
     ]
    },
    "0x6f5ece20": {
     "head": "0x6f5ece20",
     "bytes": 178,
     "count": 64,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5ece5a"
     ]
    },
    "0x6f5ef090": {
     "head": "0x6f5ef090",
     "bytes": 513,
     "count": 167,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5ef23f"
     ]
    },
    "0x6f5f1040": {
     "head": "0x6f5f1040",
     "bytes": 179,
     "count": 62,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f5f10b9"
     ]
    },
    "0x6f5f2150": {
     "head": "0x6f5f2150",
     "bytes": 314,
     "count": 105,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f5f2204"
     ]
    },
    "0x6f606610": {
     "head": "0x6f606610",
     "bytes": 168,
     "count": 58,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f60663d"
     ]
    },
    "0x6f608a00": {
     "head": "0x6f608a00",
     "bytes": 98,
     "count": 34,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f608a40"
     ]
    },
    "0x6f608d60": {
     "head": "0x6f608d60",
     "bytes": 505,
     "count": 187,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f608eba"
     ]
    },
    "0x6f608f60": {
     "head": "0x6f608f60",
     "bytes": 67,
     "count": 23,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f608f7d"
     ]
    },
    "0x6f609010": {
     "head": "0x6f609010",
     "bytes": 59,
     "count": 21,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f609021"
     ]
    },
    "0x6f60d860": {
     "head": "0x6f60d860",
     "bytes": 694,
     "count": 247,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f60dab0",
      "0x6f60dac1"
     ]
    },
    "0x6f60e770": {
     "head": "0x6f60e770",
     "bytes": 66,
     "count": 22,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f60e78c"
     ]
    },
    "0x6f61c7d0": {
     "head": "0x6f61c7d0",
     "bytes": 126,
     "count": 45,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f61c7f2"
     ]
    },
    "0x6f620870": {
     "head": "0x6f620870",
     "bytes": 432,
     "count": 149,
     "boundary": "seamless",
     "sites": [
      "0x6f620994"
     ]
    },
    "0x6f624090": {
     "head": "0x6f624090",
     "bytes": 1627,
     "count": 535,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f6242b4",
      "0x6f62462e",
      "0x6f62466e"
     ]
    },
    "0x6f6283a0": {
     "head": "0x6f6283a0",
     "bytes": 824,
     "count": 273,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f62845e"
     ]
    },
    "0x6f62fbc0": {
     "head": "0x6f62fbc0",
     "bytes": 477,
     "count": 137,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f62fd29"
     ]
    },
    "0x6f652fa0": {
     "head": "0x6f652fa0",
     "bytes": 420,
     "count": 136,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f652fe8",
      "0x6f65302a",
      "0x6f653050",
      "0x6f65309a",
      "0x6f6530dd",
      "0x6f653102"
     ]
    },
    "0x6f667b40": {
     "head": "0x6f667b40",
     "bytes": 24,
     "count": 8,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f667b4c"
     ]
    },
    "0x6f669b40": {
     "head": "0x6f669b40",
     "bytes": 156,
     "count": 65,
     "boundary": "jmp+cc(4)",
     "sites": [
      "0x6f669b9f"
     ]
    },
    "0x6f67fd40": {
     "head": "0x6f67fd40",
     "bytes": 304,
     "count": 98,
     "boundary": "seamless",
     "sites": [
      "0x6f67fd80"
     ]
    },
    "0x6f698ed0": {
     "head": "0x6f698ed0",
     "bytes": 112,
     "count": 38,
     "boundary": "seamless",
     "sites": [
      "0x6f698f19"
     ]
    },
    "0x6f8aa1d0": {
     "head": "0x6f8aa1d0",
     "bytes": 809,
     "count": 265,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f8aa336",
      "0x6f8aa3b4"
     ]
    }
   },
   "unresolved": [
    "0x6f3bc11d",
    "0x6f653423"
   ]
  },
  "0x6f045670": {
   "bytes": 28,
   "count": 10,
   "boundary": "ret+cc(4)",
   "sha": "0e0967e685ef47d108d08b0b024a4acd7e0e18ccc40f7739d076295b965b5115",
   "head8": "558bec8b510cff75",
   "pre_cc": 4,
   "e8_n": 7,
   "e8_sites": [
    "0x6f0454ff",
    "0x6f3de229",
    "0x6f3de2b9",
    "0x6f3de3d8",
    "0x6f4cbe6e",
    "0x6f67fc91",
    "0x6f67fdcc"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f0454d0": {
     "head": "0x6f0454d0",
     "bytes": 125,
     "count": 44,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f0454ff"
     ]
    },
    "0x6f3de1e0": {
     "head": "0x6f3de1e0",
     "bytes": 130,
     "count": 44,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3de229"
     ]
    },
    "0x6f3de270": {
     "head": "0x6f3de270",
     "bytes": 130,
     "count": 44,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3de2b9"
     ]
    },
    "0x6f3de340": {
     "head": "0x6f3de340",
     "bytes": 166,
     "count": 58,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f3de3d8"
     ]
    },
    "0x6f4cbe10": {
     "head": "0x6f4cbe10",
     "bytes": 115,
     "count": 40,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4cbe6e"
     ]
    },
    "0x6f67fc20": {
     "head": "0x6f67fc20",
     "bytes": 281,
     "count": 94,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fc91"
     ]
    },
    "0x6f67fd40": {
     "head": "0x6f67fd40",
     "bytes": 304,
     "count": 98,
     "boundary": "seamless",
     "sites": [
      "0x6f67fdcc"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f185450": {
   "bytes": 12,
   "count": 4,
   "boundary": "ret+cc(4)",
   "sha": "9478a00d390d4ae1b8d30902c263cee8c10c693fb433db0c21d51d0892e8e508",
   "head8": "8b492085c90f8575",
   "pre_cc": 4,
   "e8_n": 12,
   "e8_sites": [
    "0x6f0a344e",
    "0x6f0a3bc1",
    "0x6f36336b",
    "0x6f36337d",
    "0x6f36338f",
    "0x6f3681cb",
    "0x6f3681d8",
    "0x6f3681e9",
    "0x6f6628d2",
    "0x6f67fb19",
    "0x6f680032",
    "0x6f6bc345"
   ],
   "e9_n": 1,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f0a3430": {
     "head": "0x6f0a3430",
     "bytes": 52,
     "count": 22,
     "boundary": "jmp+cc(12)",
     "sites": [
      "0x6f0a344e"
     ]
    },
    "0x6f0a3ba0": {
     "head": "0x6f0a3ba0",
     "bytes": 55,
     "count": 22,
     "boundary": "jmp+cc(9)",
     "sites": [
      "0x6f0a3bc1"
     ]
    },
    "0x6f363350": {
     "head": "0x6f363350",
     "bytes": 167,
     "count": 57,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f36336b",
      "0x6f36337d",
      "0x6f36338f"
     ]
    },
    "0x6f3681c0": {
     "head": "0x6f3681c0",
     "bytes": 552,
     "count": 190,
     "boundary": "jmp+cc(8)",
     "sites": [
      "0x6f3681cb",
      "0x6f3681d8",
      "0x6f3681e9"
     ]
    },
    "0x6f662870": {
     "head": "0x6f662870",
     "bytes": 125,
     "count": 52,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f6628d2"
     ]
    },
    "0x6f67fb00": {
     "head": "0x6f67fb00",
     "bytes": 281,
     "count": 81,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fb19"
     ]
    },
    "0x6f67ff40": {
     "head": "0x6f67ff40",
     "bytes": 269,
     "count": 93,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f680032"
     ]
    },
    "0x6f6bc300": {
     "head": "0x6f6bc300",
     "bytes": 152,
     "count": 51,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f6bc345"
     ]
    }
   },
   "unresolved": [
    "0x6f702bf5"
   ]
  },
  "0x6f185460": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "sha": "252ee5ae446b492a504e0bdca30da7bc5ea8f8025e68242bcfa99852d4a018eb",
   "head8": "8b492085c974076a",
   "pre_cc": 4,
   "e8_n": 8,
   "e8_sites": [
    "0x6f4cb9ea",
    "0x6f4d1044",
    "0x6f6628e1",
    "0x6f66e0c4",
    "0x6f677488",
    "0x6f67fb23",
    "0x6f680041",
    "0x6f6bc34f"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f4d0c60": {
     "head": "0x6f4d0c60",
     "bytes": 1091,
     "count": 371,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4d1044"
     ]
    },
    "0x6f662870": {
     "head": "0x6f662870",
     "bytes": 125,
     "count": 52,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f6628e1"
     ]
    },
    "0x6f66e050": {
     "head": "0x6f66e050",
     "bytes": 265,
     "count": 85,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f66e0c4"
     ]
    },
    "0x6f6773f0": {
     "head": "0x6f6773f0",
     "bytes": 441,
     "count": 142,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f677488"
     ]
    },
    "0x6f67fb00": {
     "head": "0x6f67fb00",
     "bytes": 281,
     "count": 81,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fb23"
     ]
    },
    "0x6f67ff40": {
     "head": "0x6f67ff40",
     "bytes": 269,
     "count": 93,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f680041"
     ]
    },
    "0x6f6bc300": {
     "head": "0x6f6bc300",
     "bytes": 152,
     "count": 51,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f6bc34f"
     ]
    }
   },
   "unresolved": [
    "0x6f4cb9ea"
   ]
  },
  "0x6f186320": {
   "bytes": 12,
   "count": 4,
   "boundary": "ret+cc(4)",
   "sha": "518eee5ac880f36968d57bfe4c4869e0d2b8b4bcb9b4ebf3d0703b1dd9d5d16a",
   "head8": "8b492085c90f8525",
   "pre_cc": 7,
   "e8_n": 2,
   "e8_sites": [
    "0x6f50a9ab",
    "0x6f67fb2d"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67fb00": {
     "head": "0x6f67fb00",
     "bytes": 281,
     "count": 81,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fb2d"
     ]
    }
   },
   "unresolved": [
    "0x6f50a9ab"
   ]
  },
  "0x6f186ce0": {
   "bytes": 20,
   "count": 9,
   "boundary": "ret+cc(12)",
   "sha": "578dfac1e97c09394f9efbb03d401ac518848fbe40d5aeb8bc2eebbc24f2b1d6",
   "head8": "558bec8b492085c9",
   "pre_cc": 8,
   "e8_n": 2,
   "e8_sites": [
    "0x6f50bbb2",
    "0x6f67fc0e"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f50bb70": {
     "head": "0x6f50bb70",
     "bytes": 179,
     "count": 64,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f50bbb2"
     ]
    },
    "0x6f67fb00": {
     "head": "0x6f67fb00",
     "bytes": 281,
     "count": 81,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fc0e"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f186fa0": {
   "bytes": 30,
   "count": 15,
   "boundary": "ret+cc(2)",
   "sha": "a7f84af127f78ec742dab7d6cc9f91b53e3f6ad234a1a73a502b87174e8716bf",
   "head8": "558bec568bf1528b",
   "pre_cc": 4,
   "e8_n": 15,
   "e8_sites": [
    "0x6f0a3ac2",
    "0x6f36363a",
    "0x6f3637eb",
    "0x6f3706b3",
    "0x6f3707f5",
    "0x6f3af8a3",
    "0x6f6367a2",
    "0x6f63de42",
    "0x6f67e94a",
    "0x6f67fa76",
    "0x6f67fb6b",
    "0x6f67fbee",
    "0x6f680018",
    "0x6f6a6d4c",
    "0x6f6bdc67"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f0a3a10": {
     "head": "0x6f0a3a10",
     "bytes": 293,
     "count": 97,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f0a3ac2"
     ]
    },
    "0x6f3634f0": {
     "head": "0x6f3634f0",
     "bytes": 351,
     "count": 96,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f36363a"
     ]
    },
    "0x6f363650": {
     "head": "0x6f363650",
     "bytes": 473,
     "count": 135,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f3637eb"
     ]
    },
    "0x6f3702a0": {
     "head": "0x6f3702a0",
     "bytes": 1573,
     "count": 493,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f3706b3",
      "0x6f3707f5"
     ]
    },
    "0x6f3af870": {
     "head": "0x6f3af870",
     "bytes": 67,
     "count": 25,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3af8a3"
     ]
    },
    "0x6f636700": {
     "head": "0x6f636700",
     "bytes": 172,
     "count": 55,
     "boundary": "ret+cc(4)",
     "sites": [
      "0x6f6367a2"
     ]
    },
    "0x6f63dd90": {
     "head": "0x6f63dd90",
     "bytes": 189,
     "count": 62,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f63de42"
     ]
    },
    "0x6f67e8c0": {
     "head": "0x6f67e8c0",
     "bytes": 268,
     "count": 83,
     "boundary": "ret+cc(4)",
     "sites": [
      "0x6f67e94a"
     ]
    },
    "0x6f67fa20": {
     "head": "0x6f67fa20",
     "bytes": 96,
     "count": 37,
     "boundary": "seamless",
     "sites": [
      "0x6f67fa76"
     ]
    },
    "0x6f67fb00": {
     "head": "0x6f67fb00",
     "bytes": 281,
     "count": 81,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fb6b",
      "0x6f67fbee"
     ]
    },
    "0x6f67ff40": {
     "head": "0x6f67ff40",
     "bytes": 269,
     "count": 93,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f680018"
     ]
    },
    "0x6f6a6a80": {
     "head": "0x6f6a6a80",
     "bytes": 727,
     "count": 213,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f6a6d4c"
     ]
    },
    "0x6f6bdbb0": {
     "head": "0x6f6bdbb0",
     "bytes": 196,
     "count": 68,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f6bdc67"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f249390": {
   "bytes": 15,
   "count": 5,
   "boundary": "jmp+cc(1)",
   "sha": "51a3134b916cb1f510aabb5f31289ecc97f85bac8b4a763c91a412584566620b",
   "head8": "558bec8b89d00200",
   "pre_cc": 4,
   "e8_n": 1,
   "e8_sites": [
    "0x6f67eb20"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67ead0": {
     "head": "0x6f67ead0",
     "bytes": 190,
     "count": 65,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f67eb20"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f326210": {
   "bytes": 19,
   "count": 7,
   "boundary": "ret+cc(12)",
   "sha": "1334ceda6d4ecb8d87dd49df7dfc8e88f8228aa3e4665ecc74f2c17929b544d3",
   "head8": "ba58a9986fe8060e",
   "pre_cc": 10,
   "e8_n": 2,
   "e8_sites": [
    "0x6f64c2ec",
    "0x6f6bd885"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c2ec"
     ]
    },
    "0x6f6bd850": {
     "head": "0x6f6bd850",
     "bytes": 438,
     "count": 129,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6bd885"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f339400": {
   "bytes": 71,
   "count": 30,
   "boundary": "ret+cc(9)",
   "sha": "5099df0336213b1e10c05421510794a54cc4454935fbde295611301701973ae7",
   "head8": "558bec83ec088bc2",
   "pre_cc": 6,
   "e8_n": 3,
   "e8_sites": [
    "0x6f64c337",
    "0x6f64c3a2",
    "0x6f6bd8b8"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c337",
      "0x6f64c3a2"
     ]
    },
    "0x6f6bd850": {
     "head": "0x6f6bd850",
     "bytes": 438,
     "count": 129,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6bd8b8"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f339450": {
   "bytes": 17,
   "count": 4,
   "boundary": "ret+cc(12)",
   "sha": "fa93412a051554a0afe8ecbb8fe3a6c185f2dad65a77901e3f4e06679145cb0d",
   "head8": "baeca6986fe8c6db",
   "pre_cc": 9,
   "e8_n": 1,
   "e8_sites": [
    "0x6f64c394"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c394"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f339470": {
   "bytes": 71,
   "count": 30,
   "boundary": "ret+cc(9)",
   "sha": "6a2f92f22095ec1a92809de1ac06b9a36ea9f97e7b9b89991b79df3a6d7138f8",
   "head8": "558bec83ec088bc2",
   "pre_cc": 15,
   "e8_n": 3,
   "e8_sites": [
    "0x6f64c35b",
    "0x6f64c3c6",
    "0x6f6bd8dd"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c35b",
      "0x6f64c3c6"
     ]
    },
    "0x6f6bd850": {
     "head": "0x6f6bd850",
     "bytes": 438,
     "count": 129,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6bd8dd"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f35a250": {
   "bytes": 31,
   "count": 16,
   "boundary": "ret+cc(1)",
   "sha": "b4e1270c7cf6db42b07730f05661bb708f1102c3b3d20ba4f06204fc301b2181",
   "head8": "56578bf28bf933d2",
   "pre_cc": 15,
   "e8_n": 1,
   "e8_sites": [
    "0x6f67ff36"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67ff30": {
     "head": "0x6f67ff30",
     "bytes": 15,
     "count": 6,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f67ff36"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f35a270": {
   "bytes": 83,
   "count": 35,
   "boundary": "ret+cc(12)",
   "sha": "bd4795c68fd5dca0023b37133398e72b85196c8b2f0cf716668f069787c543a4",
   "head8": "53578bfa8bd933d2",
   "pre_cc": 1,
   "e8_n": 1,
   "e8_sites": [
    "0x6f680386"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f680380": {
     "head": "0x6f680380",
     "bytes": 15,
     "count": 6,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f680386"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f3f8240": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "sha": "813a39a865c35997f138bd805af01fccbee848e75589b6084d59bdb6fdc508ee",
   "head8": "b865757141c3",
   "pre_cc": 10,
   "e8_n": 21,
   "e8_sites": [
    "0x6f37d5bf",
    "0x6f388cbf",
    "0x6f3a9fd2",
    "0x6f3ad225",
    "0x6f413c3d",
    "0x6f63eb47",
    "0x6f63eb56",
    "0x6f63eb80",
    "0x6f6529f6",
    "0x6f65380c",
    "0x6f657875",
    "0x6f657884",
    "0x6f6578ba",
    "0x6f66eb96",
    "0x6f6773ca",
    "0x6f6783ea",
    "0x6f89baba",
    "0x6f8a0000",
    "0x6f8a04b9",
    "0x6f8a10fc",
    "0x6f8a16c6"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f37d580": {
     "head": "0x6f37d580",
     "bytes": 150,
     "count": 60,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f37d5bf"
     ]
    },
    "0x6f388cb0": {
     "head": "0x6f388cb0",
     "bytes": 89,
     "count": 43,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f388cbf"
     ]
    },
    "0x6f3a9d20": {
     "head": "0x6f3a9d20",
     "bytes": 1317,
     "count": 444,
     "boundary": "jmp+cc(11)",
     "sites": [
      "0x6f3a9fd2"
     ]
    },
    "0x6f3ad030": {
     "head": "0x6f3ad030",
     "bytes": 1112,
     "count": 366,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f3ad225"
     ]
    },
    "0x6f413c20": {
     "head": "0x6f413c20",
     "bytes": 203,
     "count": 75,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f413c3d"
     ]
    },
    "0x6f63eb10": {
     "head": "0x6f63eb10",
     "bytes": 196,
     "count": 68,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f63eb47",
      "0x6f63eb56",
      "0x6f63eb80"
     ]
    },
    "0x6f657860": {
     "head": "0x6f657860",
     "bytes": 176,
     "count": 69,
     "boundary": "seamless",
     "sites": [
      "0x6f657875",
      "0x6f657884",
      "0x6f6578ba"
     ]
    },
    "0x6f6773b0": {
     "head": "0x6f6773b0",
     "bytes": 45,
     "count": 16,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f6773ca"
     ]
    },
    "0x6f678380": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6783ea"
     ]
    },
    "0x6f89ba40": {
     "head": "0x6f89ba40",
     "bytes": 372,
     "count": 135,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f89baba"
     ]
    },
    "0x6f89fef0": {
     "head": "0x6f89fef0",
     "bytes": 573,
     "count": 201,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f8a0000"
     ]
    },
    "0x6f8a0430": {
     "head": "0x6f8a0430",
     "bytes": 649,
     "count": 227,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f8a04b9"
     ]
    },
    "0x6f8a10b0": {
     "head": "0x6f8a10b0",
     "bytes": 423,
     "count": 152,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f8a10fc"
     ]
    },
    "0x6f8a1690": {
     "head": "0x6f8a1690",
     "bytes": 177,
     "count": 66,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f8a16c6"
     ]
    }
   },
   "unresolved": [
    "0x6f6529f6",
    "0x6f65380c",
    "0x6f66eb96"
   ]
  },
  "0x6f3f82b0": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "sha": "6b9573cb47faa01c1755d3cdd55bba9574b256c0bca8120db218d8ef4346c139",
   "head8": "b86f6f7241c3",
   "pre_cc": 10,
   "e8_n": 12,
   "e8_sites": [
    "0x6f42edf7",
    "0x6f42ee06",
    "0x6f42ee30",
    "0x6f43ff2f",
    "0x6f4514bf",
    "0x6f465495",
    "0x6f4654a4",
    "0x6f4654da",
    "0x6f64c2c9",
    "0x6f699120",
    "0x6f699330",
    "0x6f89839e"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f42edc0": {
     "head": "0x6f42edc0",
     "bytes": 196,
     "count": 68,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f42edf7",
      "0x6f42ee06",
      "0x6f42ee30"
     ]
    },
    "0x6f43fef0": {
     "head": "0x6f43fef0",
     "bytes": 150,
     "count": 60,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f43ff2f"
     ]
    },
    "0x6f4514b0": {
     "head": "0x6f4514b0",
     "bytes": 89,
     "count": 43,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f4514bf"
     ]
    },
    "0x6f465480": {
     "head": "0x6f465480",
     "bytes": 176,
     "count": 69,
     "boundary": "seamless",
     "sites": [
      "0x6f465495",
      "0x6f4654a4",
      "0x6f4654da"
     ]
    },
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c2c9"
     ]
    },
    "0x6f699110": {
     "head": "0x6f699110",
     "bytes": 99,
     "count": 41,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f699120"
     ]
    },
    "0x6f699320": {
     "head": "0x6f699320",
     "bytes": 99,
     "count": 41,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f699330"
     ]
    },
    "0x6f8981d0": {
     "head": "0x6f8981d0",
     "bytes": 629,
     "count": 205,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f89839e"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f3fa610": {
   "bytes": 43,
   "count": 17,
   "boundary": "ret+cc(5)",
   "sha": "19a7dcc6bfcb8e284e633cc8f3f617ff29e6680ac40b467c978f1b2fac8cf1e0",
   "head8": "558bec8bc18b88bc",
   "pre_cc": 13,
   "e8_n": 1,
   "e8_sites": [
    "0x6f6784d8"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f678380": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6784d8"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f470a40": {
   "bytes": 18,
   "count": 7,
   "boundary": "jmp+cc(12)",
   "sha": "3af3e53e7cfa95c83d366adac8c9015c051ebb98a09bf188c5e52278a0010e3e",
   "head8": "568bf1e8d8730800",
   "pre_cc": 7,
   "e8_n": 2,
   "e8_sites": [
    "0x6f67eb6d",
    "0x6f67eccc"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67ead0": {
     "head": "0x6f67ead0",
     "bytes": 190,
     "count": 65,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f67eb6d"
     ]
    },
    "0x6f67ecb0": {
     "head": "0x6f67ecb0",
     "bytes": 47,
     "count": 17,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f67eccc"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f4f7e20": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "sha": "9af69904c5fc9d1abae0e139565a91d7e62ead1b0c46bb67f73d6556ea944597",
   "head8": "b865724f58c3",
   "pre_cc": 10,
   "e8_n": 8,
   "e8_sites": [
    "0x6f470a43",
    "0x6f4d53cf",
    "0x6f4dec5f",
    "0x6f4ea635",
    "0x6f4fc363",
    "0x6f502659",
    "0x6f5413f8",
    "0x6f6783be"
   ],
   "e9_n": 1,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f4d5390": {
     "head": "0x6f4d5390",
     "bytes": 150,
     "count": 60,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f4d53cf"
     ]
    },
    "0x6f4dec50": {
     "head": "0x6f4dec50",
     "bytes": 89,
     "count": 43,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f4dec5f"
     ]
    },
    "0x6f4ea620": {
     "head": "0x6f4ea620",
     "bytes": 166,
     "count": 67,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f4ea635"
     ]
    },
    "0x6f4fc2b0": {
     "head": "0x6f4fc2b0",
     "bytes": 511,
     "count": 167,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f4fc363"
     ]
    },
    "0x6f502610": {
     "head": "0x6f502610",
     "bytes": 291,
     "count": 101,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f502659"
     ]
    },
    "0x6f5413d0": {
     "head": "0x6f5413d0",
     "bytes": 374,
     "count": 126,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f5413f8"
     ]
    },
    "0x6f678380": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6783be"
     ]
    }
   },
   "unresolved": [
    "0x6f470a43",
    "0x6f4f76b0"
   ]
  },
  "0x6f503de0": {
   "bytes": 43,
   "count": 16,
   "boundary": "ret+cc(5)",
   "sha": "7294bd9a514894623a3cd4ea74fd744544df822c61fbfdfd9bd1850e11cf3727",
   "head8": "558bec83ec08894d",
   "pre_cc": 12,
   "e8_n": 4,
   "e8_sites": [
    "0x6f4efff0",
    "0x6f4fc36c",
    "0x6f541401",
    "0x6f6783c7"
   ],
   "e9_n": 1,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f4effe0": {
     "head": "0x6f4effe0",
     "bytes": 25,
     "count": 9,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f4efff0"
     ]
    },
    "0x6f4fc2b0": {
     "head": "0x6f4fc2b0",
     "bytes": 511,
     "count": 167,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f4fc36c"
     ]
    },
    "0x6f5413d0": {
     "head": "0x6f5413d0",
     "bytes": 374,
     "count": 126,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f541401"
     ]
    },
    "0x6f678380": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6783c7"
     ]
    },
    "0x6f470a40": {
     "head": "0x6f470a40",
     "bytes": 18,
     "count": 7,
     "boundary": "jmp+cc(12)",
     "sites": [
      "0x6f470a4d"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f5dc610": {
   "bytes": 35,
   "count": 15,
   "boundary": "ret+cc(12)",
   "sha": "1c87326034cc0ee5b3592814f2939993f55cef0c06a941061f14a8f649769a5f",
   "head8": "566a016a016a006a",
   "pre_cc": 11,
   "e8_n": 4,
   "e8_sites": [
    "0x6f4ac124",
    "0x6f4c9067",
    "0x6f546ee9",
    "0x6f582426"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f4ac0e0": {
     "head": "0x6f4ac0e0",
     "bytes": 505,
     "count": 166,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f4ac124"
     ]
    },
    "0x6f4c8fa0": {
     "head": "0x6f4c8fa0",
     "bytes": 595,
     "count": 210,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4c9067"
     ]
    },
    "0x6f546ee0": {
     "head": "0x6f546ee0",
     "bytes": 57,
     "count": 22,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f546ee9"
     ]
    },
    "0x6f582330": {
     "head": "0x6f582330",
     "bytes": 722,
     "count": 255,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f582426"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f642dd0": {
   "bytes": 295,
   "count": 89,
   "boundary": "ret+cc(9)",
   "sha": "4fff414cba59196796587d44adfa62d6a5eb88d0506f64cae4711b32c53b4d47",
   "head8": "558bec6aff68895b",
   "pre_cc": 13,
   "e8_n": 1,
   "e8_sites": [
    "0x6f67eb5a"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67ead0": {
     "head": "0x6f67ead0",
     "bytes": 190,
     "count": 65,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f67eb5a"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f646090": {
   "bytes": 57,
   "count": 18,
   "boundary": "ret+cc(7)",
   "sha": "4a12e73efb533fc0c69db43fef67a7e73fdd27aac3f96e0580e3ebc546eccc2f",
   "head8": "568bf183bedc0000",
   "pre_cc": 9,
   "e8_n": 1,
   "e8_sites": [
    "0x6f67eb65"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67ead0": {
     "head": "0x6f67ead0",
     "bytes": 190,
     "count": 65,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f67eb65"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f64cf40": {
   "bytes": 93,
   "count": 35,
   "boundary": "ret+cc(3)",
   "sha": "1d97ba8b0ef0598a98bbf1d5e95cdd05e9363ff7d81b700fcf325aed91076a95",
   "head8": "558bec568b353842",
   "pre_cc": 14,
   "e8_n": 1,
   "e8_sites": [
    "0x6f67eb4d"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67ead0": {
     "head": "0x6f67ead0",
     "bytes": 190,
     "count": 65,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f67eb4d"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f660990": {
   "bytes": 21,
   "count": 7,
   "boundary": "ret+cc(11)",
   "sha": "39677e0fabf249a95309365f451c120a3e34a1351064bf2fd3cf578fa8b17101",
   "head8": "6a0051e848a8eaff",
   "pre_cc": 4,
   "e8_n": 1,
   "e8_sites": [
    "0x6f678411"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f678380": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f678411"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f6674f0": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "sha": "d3092fd5a8f21e5dfbc0849d87da8d35594c5de99e499f24e4cb408eaa5c5462",
   "head8": "b864656475c3",
   "pre_cc": 10,
   "e8_n": 4,
   "e8_sites": [
    "0x6f6401cf",
    "0x6f64849f",
    "0x6f658f25",
    "0x6f65e1d1"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f640190": {
     "head": "0x6f640190",
     "bytes": 150,
     "count": 60,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6401cf"
     ]
    },
    "0x6f648490": {
     "head": "0x6f648490",
     "bytes": 89,
     "count": 43,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f64849f"
     ]
    },
    "0x6f658f10": {
     "head": "0x6f658f10",
     "bytes": 166,
     "count": 67,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f658f25"
     ]
    },
    "0x6f65e170": {
     "head": "0x6f65e170",
     "bytes": 283,
     "count": 98,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f65e1d1"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f67b270": {
   "bytes": 18,
   "count": 5,
   "boundary": "ret+cc(12)",
   "sha": "1bf06866d786b0df78188a0002970bb9cbdcfc8a519f136b24a3f0111ffc8b6b",
   "head8": "8b81f801000085c0",
   "pre_cc": 8,
   "e8_n": 2,
   "e8_sites": [
    "0x6f678743",
    "0x6f67ede6"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f67edd0": {
     "head": "0x6f67edd0",
     "bytes": 100,
     "count": 29,
     "boundary": "jmp+cc(12)",
     "sites": [
      "0x6f67ede6"
     ]
    }
   },
   "unresolved": [
    "0x6f678743"
   ]
  },
  "0x6f67bd90": {
   "bytes": 59,
   "count": 21,
   "boundary": "ret+cc(5)",
   "sha": "c1938054cc8d379de3eb85079da5c6c3055d045e6e7a59d33f50700033b2f309",
   "head8": "558bec568bf18b8e",
   "pre_cc": 0,
   "e8_n": 3,
   "e8_sites": [
    "0x6f66e03b",
    "0x6f67fb77",
    "0x6f67fbf6"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f66e000": {
     "head": "0x6f66e000",
     "bytes": 72,
     "count": 25,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f66e03b"
     ]
    },
    "0x6f67fb00": {
     "head": "0x6f67fb00",
     "bytes": 281,
     "count": 81,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fb77",
      "0x6f67fbf6"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f67cec0": {
   "bytes": 108,
   "count": 48,
   "boundary": "ret+cc(4)",
   "sha": "acd11f1a963ad3cb474bd372a99087e22a34e83a17100b5b559df706ed86036e",
   "head8": "558bec515356578b",
   "pre_cc": 7,
   "e8_n": 8,
   "e8_sites": [
    "0x6f3dad5d",
    "0x6f3e4b43",
    "0x6f3f078f",
    "0x6f419029",
    "0x6f4c9162",
    "0x6f4ece49",
    "0x6f65af87",
    "0x6f67847e"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f3dac10": {
     "head": "0x6f3dac10",
     "bytes": 542,
     "count": 191,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f3dad5d"
     ]
    },
    "0x6f3e4a20": {
     "head": "0x6f3e4a20",
     "bytes": 553,
     "count": 188,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f3e4b43"
     ]
    },
    "0x6f3f0360": {
     "head": "0x6f3f0360",
     "bytes": 1418,
     "count": 380,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f3f078f"
     ]
    },
    "0x6f419020": {
     "head": "0x6f419020",
     "bytes": 21,
     "count": 8,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f419029"
     ]
    },
    "0x6f4c8fa0": {
     "head": "0x6f4c8fa0",
     "bytes": 595,
     "count": 210,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4c9162"
     ]
    },
    "0x6f4ece30": {
     "head": "0x6f4ece30",
     "bytes": 47,
     "count": 19,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f4ece49"
     ]
    },
    "0x6f65aea0": {
     "head": "0x6f65aea0",
     "bytes": 1086,
     "count": 338,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f65af87"
     ]
    },
    "0x6f678380": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f67847e"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f76d6d0": {
   "bytes": 79,
   "count": 25,
   "boundary": "ret+cc(1)",
   "sha": "86d282c80e2dddb0d23c0409703014b1e377d43ec0dc58d9341b26453719b5aa",
   "head8": "558bec83ec108b45",
   "pre_cc": 11,
   "e8_n": 4,
   "e8_sites": [
    "0x6f638d3e",
    "0x6f64c387",
    "0x6f64c3f2",
    "0x6f6bd927"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f638c20": {
     "head": "0x6f638c20",
     "bytes": 311,
     "count": 75,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f638d3e"
     ]
    },
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c387",
      "0x6f64c3f2"
     ]
    },
    "0x6f6bd850": {
     "head": "0x6f6bd850",
     "bytes": 438,
     "count": 129,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6bd927"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f76eff0": {
   "bytes": 14,
   "count": 5,
   "boundary": "ret+cc(2)",
   "sha": "ce1710a50d33389a2429b61156740d679ab7994af872454df67844bea8385501",
   "head8": "51e86a2000008bc8",
   "pre_cc": 6,
   "e8_n": 17,
   "e8_sites": [
    "0x6f367b61",
    "0x6f36ab37",
    "0x6f36ab97",
    "0x6f36d721",
    "0x6f36d8b3",
    "0x6f370325",
    "0x6f637150",
    "0x6f63715d",
    "0x6f638c48",
    "0x6f64c275",
    "0x6f64c284",
    "0x6f65c366",
    "0x6f677250",
    "0x6f677269",
    "0x6f6a3d7b",
    "0x6f6a3d94",
    "0x6f6bce89"
   ],
   "e9_n": 1,
   "jcc_n": 1,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f367b40": {
     "head": "0x6f367b40",
     "bytes": 293,
     "count": 79,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f367b61"
     ]
    },
    "0x6f36ab10": {
     "head": "0x6f36ab10",
     "bytes": 91,
     "count": 34,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f36ab37"
     ]
    },
    "0x6f36ab70": {
     "head": "0x6f36ab70",
     "bytes": 91,
     "count": 34,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f36ab97"
     ]
    },
    "0x6f36d700": {
     "head": "0x6f36d700",
     "bytes": 357,
     "count": 93,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f36d721"
     ]
    },
    "0x6f36d870": {
     "head": "0x6f36d870",
     "bytes": 297,
     "count": 82,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f36d8b3"
     ]
    },
    "0x6f3702a0": {
     "head": "0x6f3702a0",
     "bytes": 1573,
     "count": 493,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f370325"
     ]
    },
    "0x6f637140": {
     "head": "0x6f637140",
     "bytes": 45,
     "count": 15,
     "boundary": "jmp+cc(3)",
     "sites": [
      "0x6f637150",
      "0x6f63715d"
     ]
    },
    "0x6f638c20": {
     "head": "0x6f638c20",
     "bytes": 311,
     "count": 75,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f638c48"
     ]
    },
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c275",
      "0x6f64c284"
     ]
    },
    "0x6f65c350": {
     "head": "0x6f65c350",
     "bytes": 57,
     "count": 13,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f65c366"
     ]
    },
    "0x6f6771a0": {
     "head": "0x6f6771a0",
     "bytes": 312,
     "count": 111,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f677250",
      "0x6f677269"
     ]
    },
    "0x6f6a3bb0": {
     "head": "0x6f6a3bb0",
     "bytes": 602,
     "count": 167,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f6a3d7b",
      "0x6f6a3d94"
     ]
    },
    "0x6f6bcd80": {
     "head": "0x6f6bcd80",
     "bytes": 374,
     "count": 124,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6bce89"
     ]
    },
    "0x6f1df660": {
     "head": "0x6f1df660",
     "bytes": 19,
     "count": 9,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f1df66c"
     ]
    }
   },
   "unresolved": []
  },
  "0x6f76f4e0": {
   "bytes": 41,
   "count": 17,
   "boundary": "ret+cc(7)",
   "sha": "c6ff40557055cccfb09baab6fcd5c3795c5ed99a295eb3aa1f6e3d9ae2a6ff3c",
   "head8": "558bec568bf15256",
   "pre_cc": 5,
   "e8_n": 9,
   "e8_sites": [
    "0x6f1f59a1",
    "0x6f363f2f",
    "0x6f364342",
    "0x6f36d822",
    "0x6f64c40a",
    "0x6f67a433",
    "0x6f6801dc",
    "0x6f6801f7",
    "0x6f68020f"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "dw_sites": [],
   "hosts": {
    "0x6f1f5990": {
     "head": "0x6f1f5990",
     "bytes": 24,
     "count": 10,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f1f59a1"
     ]
    },
    "0x6f363d50": {
     "head": "0x6f363d50",
     "bytes": 970,
     "count": 265,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f363f2f"
     ]
    },
    "0x6f364120": {
     "head": "0x6f364120",
     "bytes": 1187,
     "count": 339,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f364342"
     ]
    },
    "0x6f36d700": {
     "head": "0x6f36d700",
     "bytes": 357,
     "count": 93,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f36d822"
     ]
    },
    "0x6f64c1e0": {
     "head": "0x6f64c1e0",
     "bytes": 568,
     "count": 167,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f64c40a"
     ]
    },
    "0x6f67a2e0": {
     "head": "0x6f67a2e0",
     "bytes": 1087,
     "count": 339,
     "boundary": "ret+cc(1)",
     "sites": [
      "0x6f67a433"
     ]
    },
    "0x6f680050": {
     "head": "0x6f680050",
     "bytes": 457,
     "count": 132,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f6801dc",
      "0x6f6801f7",
      "0x6f68020f"
     ]
    }
   },
   "unresolved": []
  }
 },
 "seq": {
  "0x6f03ae60": {
   "count": 10,
   "pairs": [
    [
     "0x6f03ae69",
     "0x6f037350"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret 4"
  },
  "0x6f045670": {
   "count": 10,
   "pairs": [
    [
     "0x6f04567c",
     "0x6f037350"
    ],
    [
     "0x6f045683",
     "0x6f10e600"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret 4"
  },
  "0x6f185450": {
   "count": 4,
   "pairs": [],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f185460": {
   "count": 6,
   "pairs": [
    [
     "0x6f185469",
     "0x6f1330e0"
    ]
   ],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f186320": {
   "count": 4,
   "pairs": [],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f186ce0": {
   "count": 9,
   "pairs": [],
   "vcalls": [],
   "jn": 2,
   "tail": "ret 4"
  },
  "0x6f186fa0": {
   "count": 15,
   "pairs": [],
   "vcalls": [
    [
     "0x6f186fa9",
     "call dword ptr [eax + 0x34]"
    ],
    [
     "0x6f186fb6",
     "call dword ptr [eax + 0x14]"
    ]
   ],
   "jn": 1,
   "tail": "ret 4"
  },
  "0x6f249390": {
   "count": 5,
   "pairs": [],
   "vcalls": [],
   "jn": 1,
   "tail": "jmp 0x6f21d430"
  },
  "0x6f326210": {
   "count": 7,
   "pairs": [
    [
     "0x6f326215",
     "0x6f327020"
    ]
   ],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f339400": {
   "count": 30,
   "pairs": [
    [
     "0x6f339412",
     "0x6f327020"
    ]
   ],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f339450": {
   "count": 4,
   "pairs": [
    [
     "0x6f339455",
     "0x6f327020"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f339470": {
   "count": 30,
   "pairs": [
    [
     "0x6f339482",
     "0x6f327020"
    ]
   ],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f35a250": {
   "count": 16,
   "pairs": [
    [
     "0x6f35a25a",
     "0x6f34f3a0"
    ],
    [
     "0x6f35a267",
     "0x6f3580f0"
    ]
   ],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f35a270": {
   "count": 35,
   "pairs": [
    [
     "0x6f35a27a",
     "0x6f34f3a0"
    ],
    [
     "0x6f35a286",
     "0x6f34da20"
    ],
    [
     "0x6f35a297",
     "0x6f037350"
    ],
    [
     "0x6f35a2ba",
     "0x6f3478a0"
    ]
   ],
   "vcalls": [],
   "jn": 5,
   "tail": "ret"
  },
  "0x6f3f8240": {
   "count": 2,
   "pairs": [],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f3f82b0": {
   "count": 2,
   "pairs": [],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f3fa610": {
   "count": 17,
   "pairs": [],
   "vcalls": [],
   "jn": 1,
   "tail": "ret 4"
  },
  "0x6f470a40": {
   "count": 7,
   "pairs": [
    [
     "0x6f470a43",
     "0x6f4f7e20"
    ]
   ],
   "vcalls": [],
   "jn": 1,
   "tail": "jmp 0x6f503de0"
  },
  "0x6f4f7e20": {
   "count": 2,
   "pairs": [],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f503de0": {
   "count": 16,
   "pairs": [
    [
     "0x6f503dff",
     "0x6f02f230"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f5dc610": {
   "count": 15,
   "pairs": [
    [
     "0x6f5dc620",
     "0x6f46f440"
    ],
    [
     "0x6f5dc62c",
     "0x6f471160"
    ]
   ],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f642dd0": {
   "count": 89,
   "pairs": [
    [
     "0x6f642e4c",
     "0x6f66e870"
    ],
    [
     "0x6f642e64",
     "0x6f66ea60"
    ],
    [
     "0x6f642e7d",
     "0x6f03b720"
    ],
    [
     "0x6f642ea9",
     "0x6f02a4b0"
    ],
    [
     "0x6f642ebc",
     "0x6f0527e0"
    ],
    [
     "0x6f642ec8",
     "0x6f50b1d0"
    ],
    [
     "0x6f642ed4",
     "0x6f02f230"
    ],
    [
     "0x6f642edc",
     "0x6f660630"
    ]
   ],
   "vcalls": [
    [
     "0x6f642e75",
     "call dword ptr [eax + 0xb8]"
    ],
    [
     "0x6f642e91",
     "call dword ptr [eax + 0xec]"
    ]
   ],
   "jn": 4,
   "tail": "ret 8"
  },
  "0x6f646090": {
   "count": 18,
   "pairs": [
    [
     "0x6f6460ab",
     "0x6f1205ce"
    ],
    [
     "0x6f6460c2",
     "0x6f1205ce"
    ]
   ],
   "vcalls": [],
   "jn": 2,
   "tail": "ret"
  },
  "0x6f64cf40": {
   "count": 35,
   "pairs": [
    [
     "0x6f64cf58",
     "0x6f1c3330"
    ],
    [
     "0x6f64cf63",
     "0x6f039860"
    ],
    [
     "0x6f64cf72",
     "0x6f680e70"
    ],
    [
     "0x6f64cf7a",
     "0x6f669d60"
    ],
    [
     "0x6f64cf92",
     "0x6f64cfa0"
    ]
   ],
   "vcalls": [
    [
     "0x6f64cf4f",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f64cf87",
     "call dword ptr [eax + 0xec]"
    ]
   ],
   "jn": 1,
   "tail": "ret 4"
  },
  "0x6f660990": {
   "count": 7,
   "pairs": [
    [
     "0x6f660993",
     "0x6f50b1e0"
    ],
    [
     "0x6f66099f",
     "0x6f02f230"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f6674f0": {
   "count": 2,
   "pairs": [],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f67b270": {
   "count": 5,
   "pairs": [],
   "vcalls": [],
   "jn": 1,
   "tail": "ret"
  },
  "0x6f67bd90": {
   "count": 21,
   "pairs": [
    [
     "0x6f67bdaf",
     "0x6f76f510"
    ],
    [
     "0x6f67bdc1",
     "0x6f76f510"
    ]
   ],
   "vcalls": [],
   "jn": 2,
   "tail": "ret 4"
  },
  "0x6f67cec0": {
   "count": 48,
   "pairs": [
    [
     "0x6f67cecf",
     "0x6f17a710"
    ]
   ],
   "vcalls": [],
   "jn": 5,
   "tail": "ret"
  },
  "0x6f76d6d0": {
   "count": 25,
   "pairs": [
    [
     "0x6f76d70d",
     "0x6f771060"
    ],
    [
     "0x6f76d714",
     "0x6f713250"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret 8"
  },
  "0x6f76eff0": {
   "count": 5,
   "pairs": [
    [
     "0x6f76eff1",
     "0x6f771060"
    ],
    [
     "0x6f76eff8",
     "0x6f736750"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f76f4e0": {
   "count": 17,
   "pairs": [
    [
     "0x6f76f4e8",
     "0x6f771060"
    ],
    [
     "0x6f76f4ef",
     "0x6f73c770"
    ],
    [
     "0x6f76f4f8",
     "0x6f771060"
    ],
    [
     "0x6f76f4ff",
     "0x6f73cbe0"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret 4"
  }
 },
 "new_callees": {
  "0x6f10e600": {
   "bytes": 92,
   "count": 37,
   "boundary": "ret+cc(4)",
   "head8": "558bec538bd98d4d"
  },
  "0x6f1330e0": {
   "bytes": 217,
   "count": 76,
   "boundary": "ret+cc(7)",
   "head8": "558bec6aff683097"
  },
  "0x6f3478a0": {
   "bytes": 193,
   "count": 72,
   "boundary": "ret+cc(12)",
   "head8": "558bec568b750857"
  },
  "0x6f3580f0": {
   "bytes": 48,
   "count": 19,
   "boundary": "seamless",
   "head8": "558bec578bf98b4d"
  },
  "0x6f50b1e0": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "head8": "b873696458c3"
  },
  "0x6f660630": {
   "bytes": 187,
   "count": 69,
   "boundary": "ret+cc(5)",
   "head8": "558bec83ec145357"
  },
  "0x6f669d60": {
   "bytes": 148,
   "count": 59,
   "boundary": "ret+cc(12)",
   "head8": "558bec83ec0c5356"
  },
  "0x6f680e70": {
   "bytes": 151,
   "count": 59,
   "boundary": "ret+cc(9)",
   "head8": "558bec83ec0c5356"
  },
  "0x6f736750": {
   "bytes": 66,
   "count": 21,
   "boundary": "ret+cc(12)",
   "head8": "558bec8b45085657"
  },
  "0x6f73c770": {
   "bytes": 70,
   "count": 18,
   "boundary": "ret+cc(10)",
   "head8": "558bec8b45088d14"
  },
  "0x6f73cbe0": {
   "bytes": 70,
   "count": 18,
   "boundary": "ret+cc(10)",
   "head8": "558bec8b45088d14"
  },
  "0x6f76f510": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "head8": "5251e8491b00008b"
  }
 },
 "new_hosts": {
  "0x6f363350": {
   "bytes": 167,
   "count": 57,
   "boundary": "ret+cc(9)"
  },
  "0x6f3634f0": {
   "bytes": 351,
   "count": 96,
   "boundary": "ret+cc(1)"
  },
  "0x6f363650": {
   "bytes": 473,
   "count": 135,
   "boundary": "ret+cc(7)"
  },
  "0x6f36ab10": {
   "bytes": 91,
   "count": 34,
   "boundary": "ret+cc(5)"
  },
  "0x6f36ab70": {
   "bytes": 91,
   "count": 34,
   "boundary": "ret+cc(5)"
  },
  "0x6f36d700": {
   "bytes": 357,
   "count": 93,
   "boundary": "ret+cc(11)"
  },
  "0x6f3702a0": {
   "bytes": 1573,
   "count": 493,
   "boundary": "ret+cc(11)"
  },
  "0x6f37d580": {
   "bytes": 150,
   "count": 60,
   "boundary": "ret+cc(10)"
  },
  "0x6f388cb0": {
   "bytes": 89,
   "count": 43,
   "boundary": "ret+cc(7)"
  },
  "0x6f398f70": {
   "bytes": 24,
   "count": 8,
   "boundary": "ret+cc(8)"
  },
  "0x6f399060": {
   "bytes": 95,
   "count": 36,
   "boundary": "ret+cc(1)"
  },
  "0x6f3ad030": {
   "bytes": 1112,
   "count": 366,
   "boundary": "ret+cc(8)"
  },
  "0x6f3af870": {
   "bytes": 67,
   "count": 25,
   "boundary": "ret+cc(12)"
  },
  "0x6f3b0ec0": {
   "bytes": 337,
   "count": 96,
   "boundary": "ret+cc(12)"
  },
  "0x6f3bb8c0": {
   "bytes": 1877,
   "count": 427,
   "boundary": "ret+cc(11)"
  },
  "0x6f3bca10": {
   "bytes": 610,
   "count": 179,
   "boundary": "ret+cc(12)"
  },
  "0x6f3bcdd0": {
   "bytes": 892,
   "count": 242,
   "boundary": "ret+cc(4)"
  },
  "0x6f3d9fd0": {
   "bytes": 305,
   "count": 97,
   "boundary": "ret+cc(12)"
  },
  "0x6f3de1e0": {
   "bytes": 130,
   "count": 44,
   "boundary": "ret+cc(12)"
  },
  "0x6f3de270": {
   "bytes": 130,
   "count": 44,
   "boundary": "ret+cc(12)"
  },
  "0x6f3de340": {
   "bytes": 166,
   "count": 58,
   "boundary": "ret+cc(10)"
  },
  "0x6f404da0": {
   "bytes": 189,
   "count": 64,
   "boundary": "ret+cc(3)"
  },
  "0x6f413c20": {
   "bytes": 203,
   "count": 75,
   "boundary": "ret+cc(5)"
  },
  "0x6f419020": {
   "bytes": 21,
   "count": 8,
   "boundary": "ret+cc(11)"
  },
  "0x6f42edc0": {
   "bytes": 196,
   "count": 68,
   "boundary": "ret+cc(12)"
  },
  "0x6f43fef0": {
   "bytes": 150,
   "count": 60,
   "boundary": "ret+cc(10)"
  },
  "0x6f4514b0": {
   "bytes": 89,
   "count": 43,
   "boundary": "ret+cc(7)"
  },
  "0x6f465480": {
   "bytes": 176,
   "count": 69,
   "boundary": "seamless"
  },
  "0x6f49dd90": {
   "bytes": 288,
   "count": 91,
   "boundary": "seamless"
  },
  "0x6f4ac0e0": {
   "bytes": 505,
   "count": 166,
   "boundary": "ret+cc(7)"
  },
  "0x6f4be810": {
   "bytes": 360,
   "count": 127,
   "boundary": "ret+cc(8)"
  },
  "0x6f4cbe10": {
   "bytes": 115,
   "count": 40,
   "boundary": "ret+cc(12)"
  },
  "0x6f4d5390": {
   "bytes": 150,
   "count": 60,
   "boundary": "ret+cc(10)"
  },
  "0x6f4dec50": {
   "bytes": 89,
   "count": 43,
   "boundary": "ret+cc(7)"
  },
  "0x6f4e62b0": {
   "bytes": 147,
   "count": 55,
   "boundary": "ret+cc(12)"
  },
  "0x6f4e6b20": {
   "bytes": 648,
   "count": 240,
   "boundary": "ret+cc(8)"
  },
  "0x6f4ea620": {
   "bytes": 166,
   "count": 67,
   "boundary": "ret+cc(10)"
  },
  "0x6f4ece30": {
   "bytes": 47,
   "count": 19,
   "boundary": "ret+cc(1)"
  },
  "0x6f4effe0": {
   "bytes": 25,
   "count": 9,
   "boundary": "ret+cc(7)"
  },
  "0x6f4fc2b0": {
   "bytes": 511,
   "count": 167,
   "boundary": "ret+cc(1)"
  },
  "0x6f5010a0": {
   "bytes": 290,
   "count": 98,
   "boundary": "ret+cc(12)"
  },
  "0x6f502610": {
   "bytes": 291,
   "count": 101,
   "boundary": "ret+cc(12)"
  },
  "0x6f504010": {
   "bytes": 705,
   "count": 245,
   "boundary": "ret+cc(12)"
  },
  "0x6f50bb70": {
   "bytes": 179,
   "count": 64,
   "boundary": "ret+cc(12)"
  },
  "0x6f50d940": {
   "bytes": 999,
   "count": 319,
   "boundary": "ret+cc(9)"
  },
  "0x6f5255d0": {
   "bytes": 265,
   "count": 90,
   "boundary": "ret+cc(7)"
  },
  "0x6f529400": {
   "bytes": 467,
   "count": 171,
   "boundary": "ret+cc(12)"
  },
  "0x6f540d40": {
   "bytes": 89,
   "count": 32,
   "boundary": "ret+cc(7)"
  },
  "0x6f5413d0": {
   "bytes": 374,
   "count": 126,
   "boundary": "ret+cc(10)"
  },
  "0x6f546ee0": {
   "bytes": 57,
   "count": 22,
   "boundary": "ret+cc(7)"
  },
  "0x6f548490": {
   "bytes": 189,
   "count": 71,
   "boundary": "ret+cc(3)"
  },
  "0x6f548630": {
   "bytes": 216,
   "count": 78,
   "boundary": "ret+cc(8)"
  },
  "0x6f56b1f0": {
   "bytes": 258,
   "count": 86,
   "boundary": "ret+cc(12)"
  },
  "0x6f586bd0": {
   "bytes": 285,
   "count": 97,
   "boundary": "ret+cc(3)"
  },
  "0x6f5a83f0": {
   "bytes": 253,
   "count": 90,
   "boundary": "ret+cc(3)"
  },
  "0x6f5a84f0": {
   "bytes": 250,
   "count": 85,
   "boundary": "ret+cc(6)"
  },
  "0x6f5ac4d0": {
   "bytes": 101,
   "count": 38,
   "boundary": "ret+cc(11)"
  },
  "0x6f5ac540": {
   "bytes": 430,
   "count": 161,
   "boundary": "ret+cc(2)"
  },
  "0x6f5aca50": {
   "bytes": 435,
   "count": 146,
   "boundary": "ret+cc(12)"
  },
  "0x6f5acc30": {
   "bytes": 163,
   "count": 56,
   "boundary": "ret+cc(12)"
  },
  "0x6f5ace10": {
   "bytes": 731,
   "count": 241,
   "boundary": "ret+cc(5)"
  },
  "0x6f5cba70": {
   "bytes": 323,
   "count": 112,
   "boundary": "ret+cc(12)"
  },
  "0x6f5cc310": {
   "bytes": 231,
   "count": 86,
   "boundary": "ret+cc(9)"
  },
  "0x6f5dfb50": {
   "bytes": 1944,
   "count": 604,
   "boundary": "ret+cc(8)"
  },
  "0x6f5e4ee0": {
   "bytes": 228,
   "count": 79,
   "boundary": "ret+cc(12)"
  },
  "0x6f5e5460": {
   "bytes": 674,
   "count": 207,
   "boundary": "ret+cc(12)"
  },
  "0x6f5e7530": {
   "bytes": 311,
   "count": 100,
   "boundary": "ret+cc(9)"
  },
  "0x6f5eb100": {
   "bytes": 105,
   "count": 41,
   "boundary": "ret+cc(7)"
  },
  "0x6f5ec230": {
   "bytes": 192,
   "count": 70,
   "boundary": "seamless"
  },
  "0x6f5ec9a0": {
   "bytes": 487,
   "count": 160,
   "boundary": "ret+cc(9)"
  },
  "0x6f5ece20": {
   "bytes": 178,
   "count": 64,
   "boundary": "ret+cc(12)"
  },
  "0x6f5ef090": {
   "bytes": 513,
   "count": 167,
   "boundary": "ret+cc(12)"
  },
  "0x6f5f1040": {
   "bytes": 179,
   "count": 62,
   "boundary": "ret+cc(12)"
  },
  "0x6f5f2150": {
   "bytes": 314,
   "count": 105,
   "boundary": "ret+cc(6)"
  },
  "0x6f606610": {
   "bytes": 168,
   "count": 58,
   "boundary": "ret+cc(8)"
  },
  "0x6f608a00": {
   "bytes": 98,
   "count": 34,
   "boundary": "ret+cc(12)"
  },
  "0x6f608d60": {
   "bytes": 505,
   "count": 187,
   "boundary": "ret+cc(7)"
  },
  "0x6f608f60": {
   "bytes": 67,
   "count": 23,
   "boundary": "ret+cc(12)"
  },
  "0x6f609010": {
   "bytes": 59,
   "count": 21,
   "boundary": "ret+cc(5)"
  },
  "0x6f60d860": {
   "bytes": 694,
   "count": 247,
   "boundary": "ret+cc(10)"
  },
  "0x6f60e770": {
   "bytes": 66,
   "count": 22,
   "boundary": "ret+cc(12)"
  },
  "0x6f61c7d0": {
   "bytes": 126,
   "count": 45,
   "boundary": "ret+cc(2)"
  },
  "0x6f620870": {
   "bytes": 432,
   "count": 149,
   "boundary": "seamless"
  },
  "0x6f6283a0": {
   "bytes": 824,
   "count": 273,
   "boundary": "ret+cc(8)"
  },
  "0x6f62fbc0": {
   "bytes": 477,
   "count": 137,
   "boundary": "ret+cc(3)"
  },
  "0x6f637140": {
   "bytes": 45,
   "count": 15,
   "boundary": "jmp+cc(3)"
  },
  "0x6f638c20": {
   "bytes": 311,
   "count": 75,
   "boundary": "ret+cc(9)"
  },
  "0x6f63dd90": {
   "bytes": 189,
   "count": 62,
   "boundary": "ret+cc(3)"
  },
  "0x6f63eb10": {
   "bytes": 196,
   "count": 68,
   "boundary": "ret+cc(12)"
  },
  "0x6f640190": {
   "bytes": 150,
   "count": 60,
   "boundary": "ret+cc(10)"
  },
  "0x6f648490": {
   "bytes": 89,
   "count": 43,
   "boundary": "ret+cc(7)"
  },
  "0x6f657860": {
   "bytes": 176,
   "count": 69,
   "boundary": "seamless"
  },
  "0x6f658f10": {
   "bytes": 166,
   "count": 67,
   "boundary": "ret+cc(10)"
  },
  "0x6f65c350": {
   "bytes": 57,
   "count": 13,
   "boundary": "ret+cc(7)"
  },
  "0x6f662870": {
   "bytes": 125,
   "count": 52,
   "boundary": "ret+cc(3)"
  },
  "0x6f66e050": {
   "bytes": 265,
   "count": 85,
   "boundary": "ret+cc(7)"
  },
  "0x6f6773f0": {
   "bytes": 441,
   "count": 142,
   "boundary": "ret+cc(7)"
  },
  "0x6f67e8c0": {
   "bytes": 268,
   "count": 83,
   "boundary": "ret+cc(4)"
  },
  "0x6f67ecb0": {
   "bytes": 47,
   "count": 17,
   "boundary": "ret+cc(1)"
  },
  "0x6f67fa20": {
   "bytes": 96,
   "count": 37,
   "boundary": "seamless"
  },
  "0x6f698ed0": {
   "bytes": 112,
   "count": 38,
   "boundary": "seamless"
  },
  "0x6f699110": {
   "bytes": 99,
   "count": 41,
   "boundary": "ret+cc(12)"
  },
  "0x6f699320": {
   "bytes": 99,
   "count": 41,
   "boundary": "ret+cc(12)"
  },
  "0x6f6a6a80": {
   "bytes": 727,
   "count": 213,
   "boundary": "ret+cc(9)"
  },
  "0x6f6bc300": {
   "bytes": 152,
   "count": 51,
   "boundary": "ret+cc(8)"
  },
  "0x6f6bdbb0": {
   "bytes": 196,
   "count": 68,
   "boundary": "ret+cc(12)"
  },
  "0x6f8a1690": {
   "bytes": 177,
   "count": 66,
   "boundary": "ret+cc(12)"
  }
 },
 "correction": [
  [
   "0x6f03ae60",
   [
    71,
    25
   ],
   [
    29,
    10
   ]
  ],
  [
   "0x6f045670",
   [
    96,
    33
   ],
   [
    28,
    10
   ]
  ],
  [
   "0x6f185450",
   [
    14,
    6
   ],
   [
    12,
    4
   ]
  ],
  [
   "0x6f185460",
   [
    14,
    6
   ],
   [
    15,
    6
   ]
  ],
  [
   "0x6f186320",
   [
    33,
    12
   ],
   [
    12,
    4
   ]
  ],
  [
   "0x6f186ce0",
   [
    118,
    40
   ],
   [
    20,
    9
   ]
  ],
  [
   "0x6f186fa0",
   [
    40,
    15
   ],
   [
    30,
    15
   ]
  ],
  [
   "0x6f249390",
   [
    91,
    27
   ],
   [
    15,
    5
   ]
  ],
  [
   "0x6f326210",
   [
    51,
    18
   ],
   [
    19,
    7
   ]
  ],
  [
   "0x6f339400",
   [
    21,
    9
   ],
   [
    71,
    30
   ]
  ],
  [
   "0x6f339450",
   [
    21,
    9
   ],
   [
    17,
    4
   ]
  ],
  [
   "0x6f339470",
   [
    21,
    9
   ],
   [
    71,
    30
   ]
  ],
  [
   "0x6f35a250",
   [
    30,
    11
   ],
   [
    31,
    16
   ]
  ],
  [
   "0x6f35a270",
   [
    30,
    11
   ],
   [
    83,
    35
   ]
  ],
  [
   "0x6f3f8240",
   [
    66,
    23
   ],
   [
    6,
    2
   ]
  ],
  [
   "0x6f3f82b0",
   [
    21,
    9
   ],
   [
    6,
    2
   ]
  ],
  [
   "0x6f3fa610",
   [
    33,
    12
   ],
   [
    43,
    17
   ]
  ],
  [
   "0x6f470a40",
   [
    78,
    26
   ],
   [
    18,
    7
   ]
  ],
  [
   "0x6f4f7e20",
   [
    27,
    10
   ],
   [
    6,
    2
   ]
  ],
  [
   "0x6f503de0",
   [
    89,
    31
   ],
   [
    43,
    16
   ]
  ],
  [
   "0x6f5dc610",
   [
    74,
    25
   ],
   [
    35,
    15
   ]
  ],
  [
   "0x6f642dd0",
   [
    231,
    74
   ],
   [
    295,
    89
   ]
  ],
  [
   "0x6f646090",
   [
    187,
    60
   ],
   [
    57,
    18
   ]
  ],
  [
   "0x6f64cf40",
   [
    149,
    48
   ],
   [
    93,
    35
   ]
  ],
  [
   "0x6f660990",
   [
    45,
    16
   ],
   [
    21,
    7
   ]
  ],
  [
   "0x6f6674f0",
   [
    18,
    7
   ],
   [
    6,
    2
   ]
  ],
  [
   "0x6f67b270",
   [
    59,
    20
   ],
   [
    18,
    5
   ]
  ],
  [
   "0x6f67bd90",
   [
    61,
    21
   ],
   [
    59,
    21
   ]
  ],
  [
   "0x6f67cec0",
   [
    69,
    23
   ],
   [
    108,
    48
   ]
  ],
  [
   "0x6f76d6d0",
   [
    114,
    38
   ],
   [
    79,
    25
   ]
  ],
  [
   "0x6f76eff0",
   [
    37,
    13
   ],
   [
    14,
    5
   ]
  ],
  [
   "0x6f76f4e0",
   [
    43,
    15
   ],
   [
    41,
    17
   ]
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-DOMHOST3-EV 摘要（R630② 兑现＝出站新登记 32 callee own-body 逐句＋勘正段）==")
A(f"Game.dll sha256 {dll_sha}（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R630 DOMHOST2 探针 PIN（new_callees 32 枚 extent/head8 全字段）＋R625/R624 既钉 PIN＋R628 CALLEE33 清单域簇既档（0x6f327020/0x6f326 系）＋e0134/e0256/e0328 既档常量＝骨架引用即闭零重证")

A("")
A("== 面A 32 体 extent 复钉（R630 PIN join） ==")
for key, bp in P["bodies"].items():
    live = body_pin(int(key, 16))
    ok = (live["bytes"], live["count"], live["boundary"], live["sha"], live["head8"], live["pre_cc"]) == \
         (bp["bytes"], bp["count"], bp["boundary"], bp["sha"], bp["head8"], bp["pre_cc"])
    check(f"S1 {key} extent {bp['bytes']}B/{bp['count']} {bp['boundary']} pre_cc {bp['pre_cc']} join", ok)

A("")
A("== 面B census 三通道＋宿主归容谱（最外覆盖语义） ==")
for key, bp in P["bodies"].items():
    live_e8 = e8_callers(int(key, 16))
    live_e9 = e9_callers(int(key, 16))
    live_j2 = jcc_sites(int(key, 16))
    live_dw = dword_sites(int(key, 16))
    check(f"S2 {key} E8 {bp['e8_n']} 站", len(live_e8) == bp["e8_n"] and [hex(s) for s in live_e8] == bp["e8_sites"])
    check(f"S2 {key} E9/jcc2/dw {bp['e9_n']}/{bp['jcc_n']}/{bp['dw_n']}", len(live_e9) == bp["e9_n"] and len(live_j2) == bp["jcc_n"] and len(live_dw) == bp["dw_n"])
    hok = True
    nst = 0
    for site_s in bp.get("unresolved", []):
        h, _n = host_out(int(site_s, 16), back=0x6000)
        if h is not None:
            hok = False
    for _hk, hs in bp["hosts"].items():
        for site_s in hs["sites"]:
            nst += 1
            h, _n = host_out(int(site_s, 16))
            if h is None:
                h, _n = host_out(int(site_s, 16), back=0x6000)
            if h is None or hex(h) != hs["head"]:
                hok = False
            else:
                lp = body_pin(h)
                if (lp["bytes"], lp["count"], lp["boundary"]) != (hs["bytes"], hs["count"], hs["boundary"]):
                    hok = False
    check(f"S3 {key} 宿主归容（最外覆盖×{nst} 站）", hok)

A("")
A("== 面C 逐句 SEQ 机械解（域词不猜·全站机读） ==")
for key, sp in P["seq"].items():
    head = int(key, 16)
    ins, (st, en), note = walk(head)
    pairs = [[hex(a), t.split()[1]] for a, s, t in ins if t.startswith("call 0x")]
    vcs = [[hex(a), t] for a, s, t in ins if t.startswith("call dword ptr")]
    jn = sum(1 for a, s, t in ins if t.split()[0] in
             ("jo", "jno", "jb", "jae", "je", "jne", "jbe", "ja", "js", "jns", "jp", "jnp", "jl", "jge", "jle", "jg", "jmp"))
    okc = len(ins) == sp["count"] and pairs == sp["pairs"] and vcs == sp["vcalls"] and jn == sp["jn"] and ins[-1][2] == sp["tail"]
    check(f"S4 {key} SEQ {sp['count']} 条·站对 {len(sp['pairs'])}·虚调 {len(sp['vcalls'])}·jcc {sp['jn']}·尾 '{sp['tail']}'", okc)

A("体① 4CC getter 五件系＝0x6f3f8240 6B/2 ret+cc(10)（mov eax,0x41717565; ret）·0x6f3f82b0 6B/2（mov eax,0x41726f6f）·0x6f4f7e20 6B/2（mov eax,0x584f7265）·0x6f6674f0 6B/2（mov eax,0x75646564）＝imm32 4CC 四件（域词不猜）·caller 谱 {0x6f3f8240 E8 恰 21/0x6f3f82b0 E8 恰 12/0x6f4f7e20 E8 恰 8＋E9 恰 1/0x6f6674f0 E8 恰 4}＝高频公共取器带")
A("体② 清单域取值器族四件（0x6f327020 清单域查找＝R628 CALLEE33 清单域簇既档 join）＝0x6f326210 19B/7 ret+cc(12)（mov edx,0x6f98a958→call 0x6f327020→[eax+0x4c] 返·E8 恰 2）＝0x6f339400 71B/30 ret+cc(9)（edx=0x6f98aa38→call 0x6f327020→零臂四槽零写 [esi]/[esi+4]/[ebp-8]/[ebp-4]｜非零臂 [ecx+0x80]/[ecx+0x84] 双 dword→[esi]/[esi+4] 写·返 esi·E8 恰 3）＝0x6f339470 71B/30 ret+cc(9)＝400 孪生体（edx=0x6f98aa48·slot {0x88/0x8c}＝与 400 slot {0x80/0x84} 差 8·head8 同文 558bec83ec088bc2·E8 恰 3）＝0x6f339450 17B/4 ret+cc(12)（edx=0x6f98a6ec→[eax+0x90]·E8 恰 1）＝四 key {0x6f98a958/0x6f98aa38/0x6f98a6ec/0x6f98aa48} .rdata 域词不猜")
A("体③ 0x185 域门转发微体四件＝0x6f185450 12B/4（[ecx+0x20] 门→jne 0x6f1331d0·E8 恰 12＋E9 恰 1）＝0x6f185460 15B/6（门→je＋push 1→call 0x6f1330e0·E8 恰 8）＝0x6f186320 12B/4（门→jne 0x6f134550·E8 恰 2）＝0x6f186ce0 20B/9 ret+cc(12)（门→jmp 0x6f134650 尾跳/ret 4 双臂·E8 恰 2）＝[ecx+0x20] 位门四靶 {0x6f1331d0/0x6f1330e0/0x6f134550/0x6f134650}＝0x133 域既档带（域词不猜）")
A("体④ 句柄域取值器对＝0x6f03ae60 29B/10 ret+cc(3)（[ecx+0xc]/[ecx+8]→call 0x6f037350 句柄解析 join→[eax+0x84]→[ebp+8] 写→ret 4·**E8 恰 87＝本刀最大站面**·宿主 70 件含未归容 2）＝0x6f045670 28B/10 ret+cc(4)（[ecx+0xc]/[ecx+8]＋push [ebp+8]→0x6f037350→call 0x6f10e600（新）·E8 恰 7）＝双件同构（edx/ecx 参数序一致）")
A("体⑤ 位门或写器＝0x6f67b270 18B/5 ret+cc(12)（[ecx+0x1f8] 读→test/je→**or [eax+0x20],0x100 置位站 0x6f67b27a**＝R630 or 置位族同形异槽（0x5c/0x248 vs 0x20）·E8 恰 2＋未归容 1）")
A("体⑥ 表索引取值器＝0x6f3fa610 43B/17 ret+cc(5)（[eax+0xbc] count 读＋test 门＋dec ecx＋[eax+0xc0] 表基＋cmp/cmovb edx 钳制＋[eax+edx*4] 表取·ret 4·E8 恰 1）＝count/table 双域索引形")
A("体⑦ 构造注册编排器＝0x6f642dd0 295B/89 ret+cc(9)＝SEH 帧 scope **0x6f925b89**（新 scope 值·非对齐形）＋cookie [0x6fb6a774] join＋fs:[0] 链＋**六槽零写 [edi+0x10/0x14/0x18/0xdc/0xe0/0xe4] 六站**＝构造器形＋esi=[ebp+0xc] 门→call 0x6f66e870（既档）＋cmp [0x6fbec27c],eax 全局槽门＋0x6f66ea60（既档）＋vt slot46 [eax+0xb8]→0x6f03b720（R621 join）＋[edi]/[edi+4] 双写＋vt slot59＋**push {0,0x6fa4adb8}/mov edx,0x6f951b14→call 0x6f02a4b0＋call 0x6f50b1d0→mov edx,0x6f66aa40→call 0x6f02f230＝四数据指针站 {0x6fa4adb8/0x6f951b14/0x6f66aa40·0x6f02a4b0/0x6f50b1d0/0x6f02f230 系}＝回调注册形（R630 体⑭ 同构 join）**＋0x6f0527e0（R625 join）＋0x6f660630（新）＋ret 8（E8 恰 1 站 0x6f67eb5a∈0x6f67ead0＝R630 体⑮ 站）")
A("体⑧ 清单域清理器＝0x6f646090 57B/18 ret+cc(7)（[esi+0xdc] 0x30 门→push {0,-2,0x6fb8d820,[esi+0xe4]}→call 0x6f1205ce＋[esi+0x10] 0x30 门二站→push {0,-2,0x6fb8d820,[esi+0x18]}→0x6f1205ce·0x6fb8d820 .rdata 双站·E8 恰 1）＝双域 0x30 界清理形")
A("体⑨ 单例查找器＝0x6f64cf40 93B/35 ret+cc(3)（[0x6fbe4238] 单例域 join＋vt slot59＋0x6f1c3330 归属取器 join→lea [eax+0xb0]→call 0x6f039860 join→test 门→0x6f680e70（新）→0x6f669d60（新）→[ebp+8] obj→vt slot59 二站→call 0x6f64cfa0（既档）·ret 4·E8 恰 1 站 0x6f67eb4d∈0x6f67ead0＝R630 体⑮ 站）")
A("体⑩ 'lga+' 门过滤转发器＝0x6f35a270 83B/35 ret+cc(12)（ebx=ecx/edi=edx＋xor edx,edx/xor ecx,ecx→call 0x6f34f3a0 CGameUI getter join→call 0x6f34da20（既档）→[esi+0x10]/[esi+0xc]→call 0x6f037350 句柄解析 join→**cmp [eax+0xc],0x2b61676c 'lga+' LE 门站 0x6f35a2a2（R621 面三模板 join）**→cmove ecx,eax→[ecx+0x20] 门→push {edi,ebx}→call 0x6f3478a0（新）·E8 恰 1）＝体⑪ 0x6f35a250 31B/16 ret+cc(1)（esi=edx/edi=ecx→0x6f34f3a0 join→push {esi,edi}→call 0x6f3580f0（新）·E8 恰 1∈0x6f67ff36＝R630 trio 站）＝0x35a2 平行族二/三件（0x6f35a220 30B/11 既档承 R630）")
A("体⑫ 0x76 域族三件＝0x6f76d6d0 79B/25 ret+cc(1)（浮点双份读 [eax]/[eax+4]→[ebp-8/-4]＋[edx]/[edx+4]→[ebp-0x10/-0xc]→call 0x6f771060→call 0x6f713250·ret 8·E8 恰 4）＝0x6f76eff0 14B/5 ret+cc(2)（push ecx→call 0x6f771060→call 0x6f736750·**E8 恰 17＋E9 恰 1＋jcc2 恰 1＝本刀第二站面**）＝0x6f76f4e0 41B/17 ret+cc(7)（push edx/esi→0x6f771060→call 0x6f73c770→push [ebp+8]/esi→0x6f771060→call 0x6f73cbe0＝双站对偶形·E8 恰 9）＝0x6f771060 既档 pivot＋四靶 {0x6f713250/0x6f736750/0x6f73c770/0x6f73cbe0} 既档带")
A("体⑬ 位掩码写字器＝0x6f67bd90 59B/21 ret+cc(5)（pre_cc 0·无 cc 墙直入形）＝[esi+0x25c] js 门→[ebp+8] 读→**movzx eax,al→shl eax,0x18 字节展开站 0x6f67bda9**→[ebp+8]=eax→call 0x6f76f510（新）→[esi+0x260] js 门二站→同参→0x6f76f510 二站＝双槽写字器（[0x25c/0x260]＝体⑦ 双 sentinel 域同槽 join·E8 恰 3）")
A("体⑭ [0x2d0] 门尾跳器＝0x6f249390 15B/5 jmp+cc(1)（[ecx+0x2d0] 读→pop ebp→**jmp 0x6f21d430 尾跳**＝R630 体① 0x6f21d400 同域 callee join·E8 恰 1）")
A("体⑮ 查找注册器对＝0x6f503de0 43B/16 ret+cc(5)（push {0,&local}→**mov edx,0x6f4f0d70 .text 数据指针→call 0x6f02f230**→[ebp-4] 返·E8 恰 4＋E9 恰 1）＝0x6f660990 21B/7 ret+cc(11)（push 0/push ecx→call 0x6f50b1e0（新）→**mov edx,0x6f677070 .text 数据指针→call 0x6f02f230**·E8 恰 1∈0x6f678411∈0x6f678380＝R630 体⑭ 站）＝双件同构（.text 回调注册形·R630 体⑭ join）")
A("体⑯ 4CC 门转发链＝0x6f470a40 18B/7 jmp+cc(12)（call 0x6f4f7e20 4CC getter→edx→pop esi→**jmp 0x6f503de0 尾跳**＝体⑮ join·E8 恰 2）＝4CC→查找注册链一环＝体⑰ 0x6f5dc610 35B/15 ret+cc(12)（**push 0x41677963 4CC 站 0x6f5dc619**→call 0x6f46f440 R621 join→test 门→call 0x6f471160（既档）·E8 恰 4）")


A("")
A("== 面D 勘正段＝R630 摘要 CALLEE_LINE 32 枚 extent 手抄伪影 ==")
diffs = P["correction"]
mw = 0
for a, landed, truth in diffs:
    m = __import__("re").search(__import__("re").escape(a) + r" (\d+)B/(\d+)", open(R630_SUMMARY, encoding="utf-8").read())
    ok = bool(m) and (int(m.group(1)), int(m.group(2))) == tuple(landed)
    if not ok:
        mw += 1
    check(f"S5 勘正 {a} 摘要值 {landed[0]}B/{landed[1]} 真值 {truth[0]}B/{truth[1]} 对拍", ok)
check(f"S5 勘正计数 {len(diffs)} 枚（全错实锤）", len(diffs) == 32 and mw == 0)
A(f"勘正判据＝R630 PIN new_callees 机械值（gen_probe body_pin 零手抄）vs R630 落档摘要 CALLEE_LINE 文本逐枚 diff＝**32/32 全错**（无一对）＝R630 面A S5 检查只验 PIN↔live 未验叙事↔PIN＝伪影根因＝叙事行手工编制时无机器源可抄＝值系误置他行非现场读数＝**R630 摘要不回改**（其探针 --check 哈希锁承原样）＝真值以本刀面A PIN/本摘要为准＝R630 注记/台账/front 三档无 extent 落文不受波及（仅摘要 CALLEE_LINE 单行带病）＝「extent 由 builder 零手抄」自述对本行失实如实登记")

A("")
A("== 面E 出站 callee＋宿主归容 ==")
nc = P["new_callees"]
nok = True
for a, e in nc.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"], lp["head8"]) != (e["bytes"], e["count"], e["boundary"], e["head8"]):
        nok = False
check(f"S6 本刀出站新登记 callee {len(nc)} 枚 extent 对拍", nok)
nh = P["new_hosts"]
hok = True
for a, e in nh.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"]) != (e["bytes"], e["count"], e["boundary"]):
        hok = False
check(f"S6 本刀 census 新宿主 {len(nh)} 件 extent 对拍", hok)
A(f"32 体出站 callee 去重 33 枚＝既档 21 枚引用即闭（0x6f327020 R628 清单域簇/0x6f037350 句柄解析/0x6f34f3a0/0x6f1c3330/0x6f66ea60/0x6f46f440/0x6f03b720/0x6f0527e0/0x6f02f230/0x6f771060/0x6f1205ce/0x6f66e870/0x6f34da20/0x6f471160/0x6f64cfa0/0x6f50b1d0/0x6f713250 系）＋**新登记面 12 枚 extent 级登记不展开逐句**（extent 由 builder 自 Game.dll 机械读数注入零手抄·PIN live 对拍·与 NEWHOST9 系八级 callee 谱零交集机械核）{{0x6f10e600 92B/37 ret+cc(4)；0x6f1330e0 217B/76 ret+cc(7)；0x6f3478a0 193B/72 ret+cc(12)；0x6f3580f0 48B/19 seamless；0x6f50b1e0 6B/2 ret+cc(10)；0x6f660630 187B/69 ret+cc(5)；0x6f669d60 148B/59 ret+cc(12)；0x6f680e70 151B/59 ret+cc(9)；0x6f736750 66B/21 ret+cc(12)；0x6f73c770 70B/18 ret+cc(10)；0x6f73cbe0 70B/18 ret+cc(10)；0x6f76f510 15B/6 ret+cc(1)}}")
A(f"32 体 census 宿主 unique 163 件＝既档 56 件引用即闭（R624 40 宿主谱/R630 49 件落档带/大编排器既档带）＋**新宿主 107 件 extent 级登记不展开逐句**（extent 由 builder 机械注入·PIN live 对拍）{{0x6f363350 167B/57 ret+cc(9)；0x6f3634f0 351B/96 ret+cc(1)；0x6f363650 473B/135 ret+cc(7)；0x6f36ab10 91B/34 ret+cc(5)；0x6f36ab70 91B/34 ret+cc(5)；0x6f36d700 357B/93 ret+cc(11)；0x6f3702a0 1573B/493 ret+cc(11)；0x6f37d580 150B/60 ret+cc(10)；0x6f388cb0 89B/43 ret+cc(7)；0x6f398f70 24B/8 ret+cc(8)；0x6f399060 95B/36 ret+cc(1)；0x6f3ad030 1112B/366 ret+cc(8)；0x6f3af870 67B/25 ret+cc(12)；0x6f3b0ec0 337B/96 ret+cc(12)；0x6f3bb8c0 1877B/427 ret+cc(11)；0x6f3bca10 610B/179 ret+cc(12)；0x6f3bcdd0 892B/242 ret+cc(4)；0x6f3d9fd0 305B/97 ret+cc(12)；0x6f3de1e0 130B/44 ret+cc(12)；0x6f3de270 130B/44 ret+cc(12)；0x6f3de340 166B/58 ret+cc(10)；0x6f404da0 189B/64 ret+cc(3)；0x6f413c20 203B/75 ret+cc(5)；0x6f419020 21B/8 ret+cc(11)；0x6f42edc0 196B/68 ret+cc(12)；0x6f43fef0 150B/60 ret+cc(10)；0x6f4514b0 89B/43 ret+cc(7)；0x6f465480 176B/69 seamless；0x6f49dd90 288B/91 seamless；0x6f4ac0e0 505B/166 ret+cc(7)；0x6f4be810 360B/127 ret+cc(8)；0x6f4cbe10 115B/40 ret+cc(12)；0x6f4d5390 150B/60 ret+cc(10)；0x6f4dec50 89B/43 ret+cc(7)；0x6f4e62b0 147B/55 ret+cc(12)；0x6f4e6b20 648B/240 ret+cc(8)；0x6f4ea620 166B/67 ret+cc(10)；0x6f4ece30 47B/19 ret+cc(1)；0x6f4effe0 25B/9 ret+cc(7)；0x6f4fc2b0 511B/167 ret+cc(1)；0x6f5010a0 290B/98 ret+cc(12)；0x6f502610 291B/101 ret+cc(12)；0x6f504010 705B/245 ret+cc(12)；0x6f50bb70 179B/64 ret+cc(12)；0x6f50d940 999B/319 ret+cc(9)；0x6f5255d0 265B/90 ret+cc(7)；0x6f529400 467B/171 ret+cc(12)；0x6f540d40 89B/32 ret+cc(7)；0x6f5413d0 374B/126 ret+cc(10)；0x6f546ee0 57B/22 ret+cc(7)；0x6f548490 189B/71 ret+cc(3)；0x6f548630 216B/78 ret+cc(8)；0x6f56b1f0 258B/86 ret+cc(12)；0x6f586bd0 285B/97 ret+cc(3)；0x6f5a83f0 253B/90 ret+cc(3)；0x6f5a84f0 250B/85 ret+cc(6)；0x6f5ac4d0 101B/38 ret+cc(11)；0x6f5ac540 430B/161 ret+cc(2)；0x6f5aca50 435B/146 ret+cc(12)；0x6f5acc30 163B/56 ret+cc(12)；0x6f5ace10 731B/241 ret+cc(5)；0x6f5cba70 323B/112 ret+cc(12)；0x6f5cc310 231B/86 ret+cc(9)；0x6f5dfb50 1944B/604 ret+cc(8)；0x6f5e4ee0 228B/79 ret+cc(12)；0x6f5e5460 674B/207 ret+cc(12)；0x6f5e7530 311B/100 ret+cc(9)；0x6f5eb100 105B/41 ret+cc(7)；0x6f5ec230 192B/70 seamless；0x6f5ec9a0 487B/160 ret+cc(9)；0x6f5ece20 178B/64 ret+cc(12)；0x6f5ef090 513B/167 ret+cc(12)；0x6f5f1040 179B/62 ret+cc(12)；0x6f5f2150 314B/105 ret+cc(6)；0x6f606610 168B/58 ret+cc(8)；0x6f608a00 98B/34 ret+cc(12)；0x6f608d60 505B/187 ret+cc(7)；0x6f608f60 67B/23 ret+cc(12)；0x6f609010 59B/21 ret+cc(5)；0x6f60d860 694B/247 ret+cc(10)；0x6f60e770 66B/22 ret+cc(12)；0x6f61c7d0 126B/45 ret+cc(2)；0x6f620870 432B/149 seamless；0x6f6283a0 824B/273 ret+cc(8)；0x6f62fbc0 477B/137 ret+cc(3)；0x6f637140 45B/15 jmp+cc(3)；0x6f638c20 311B/75 ret+cc(9)；0x6f63dd90 189B/62 ret+cc(3)；0x6f63eb10 196B/68 ret+cc(12)；0x6f640190 150B/60 ret+cc(10)；0x6f648490 89B/43 ret+cc(7)；0x6f657860 176B/69 seamless；0x6f658f10 166B/67 ret+cc(10)；0x6f65c350 57B/13 ret+cc(7)；0x6f662870 125B/52 ret+cc(3)；0x6f66e050 265B/85 ret+cc(7)；0x6f6773f0 441B/142 ret+cc(7)；0x6f67e8c0 268B/83 ret+cc(4)；0x6f67ecb0 47B/17 ret+cc(1)；0x6f67fa20 96B/37 seamless；0x6f698ed0 112B/38 seamless；0x6f699110 99B/41 ret+cc(12)；0x6f699320 99B/41 ret+cc(12)；0x6f6a6a80 727B/213 ret+cc(9)；0x6f6bc300 152B/51 ret+cc(8)；0x6f6bdbb0 196B/68 ret+cc(12)；0x6f8a1690 177B/66 ret+cc(12)}}〔未归容站 11 机读落 PIN 各体 unresolved〕")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("32 体机械解汇总＝①4CC imm32 getter 五件 0x6f3f8240/0x6f3f82b0/0x6f4f7e20/0x6674f0/0x511fa0 系（b8 imm32; ret 形·0x511fa0＝R630 已钉同族第五件不在本刀）②清单域取值器族 0x326210/0x339400/0x339450/0x339470（edx={0x6f98a958/0x6f98aa38/0x6f98a6ec/0x6f98aa48} .rdata key 四件→0x327020 清单域查找＝R628 CALLEE33 清单域簇 join·双 dword 对 [ecx+0x80/0x84] vs [ecx+0x88/0x8c] slot 差 8）③0x185 域门转发微体四件 0x185450/0x185460/0x186320/0x186ce0（[ecx+0x20] 门→{0x1331d0/0x1330e0/0x134550/0x134650} 四靶）④句柄域取值器对 0x03ae60/0x045670（[ecx+0xc]/[ecx+8]→0x037350 句柄解析 join·[eax+0x84] 返/0x10e600 转发）⑤位门或写器 0x67b270（[ecx+0x1f8]→or [eax+0x20],0x100＝R630 or 置位族同形异槽）⑥表索引取值器 0x3fa610（[eax+0xbc] count/[eax+0xc0] 表基＋dec/cmovb 钳制＋[eax+edx*4]）⑦构造注册编排器 0x642dd0（SEH scope 0x6f925b89 新·六槽零写 [edi+0x10/0x14/0x18/0xdc/0xe0/0xe4]·四数据指针站 {0x6fa4adb8/0x6f951b14/0x6f66aa40/0x6f02a4b0+0x50b1d0+0x02f230 系}）⑧清单域清理器 0x646090（[esi+0xdc/0x10] 0x30 门双站→0x1205ce(0x6fb8d820)）⑨单例查找器 0x64cf40（[0x6fbe4238] join→slot59→0x1c3330 join→[eax+0xb0]→0x039860 join→0x680e70/0x669d60/0x64cfa0 链）⑩'[[lga+]]' 门过滤转发器 0x35a270（cmp [eax+0xc],0x2b61676c＝R621 面三模板 join·cmove·[ecx+0x20] 门→0x3478a0）⑪0x35a2 平行族第二件 0x35a250（0x34f3a0 join→0x3580f0）⑫0x76 域族三件 0x76d6d0/0x76eff0/0x76f4e0（0x771060→{0x713250/0x736750/0x73c770/0x73cbe0} 系·浮点双份读 0x76d6d0·双站对偶 0x76f4e0）⑬位掩码写字器 0x67bd90（[esi+0x25c/0x260] 双槽 js 门·movzx/shl 0x18 字节展开→0x76f510）⑭[0x2d0] 门尾跳器 0x249390（jmp 0x21d430＝R630 体①同 callee join）⑮查找注册器对 0x503de0/0x660990（edx={0x6f4f0d70/0x6f677070} .text 数据指针→0x02f230＝R630 体⑭同构 join）⑯4CC 门转发链 0x470a40（0x4f7e20→jmp 0x503de0）⑰4CC 门调器 0x5dc610（push 0x41677963 4CC 站→0x46f440 R621 join→0x471160）＝域词全 UNPROVEN")
A("消费侧互证＝R630 注记（DOMHOST2-EV）沿留②清单逐件兑现·0x327020/0x326 系＝R628 CALLEE33 清单域簇既档 join·0x037350/0x34f3a0/0x1c3330/0x66ea60/0x46f440 既档公共件高频复用")

A("")
A("== 沿留移交（R635 起·按需域窗） ==")
A("①census 新宿主 107 件 own-body 逐句（R630① 49 件已落档为既档面·本刀 32 体 census 新增 107 件累计池）＝域窗另刀②出站新登记 12 callee own-body 逐句（extent 本刀已钉）＝域窗另刀③未归容站面（本刀 census 回扫零候选站机读落 PIN）＝域窗沿留④域词面（四 4CC imm32 值语义/清单域 key 四件 0x6f98xxxx/0x6f02f230 回调注册形/0x502·0x80235 id）＝域词窗沿留⑤NEW HOST9 系八级 3 枚（R635 其窗沿留）承原样⑥R630③④⑤承原样＝**R630 节沿留移交②「出站新登记 32 callee own-body 逐句」就此闭合（落档不落码）＋勘正段落档（R630 摘要 CALLEE_LINE 32/32 伪影）**")

A("")
A("== provenance ==")
A(f"探针 evidence/parsers/probe_e0335_domhost3_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·勘正 diff 自 R630 落档摘要机械生成·工作件 .local/domhost3-ev-r634/ 不入仓）＝{PASS}/{PASS + FAIL} SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"DOMHOST3" not in _old:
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
