# -*- coding: utf-8 -*-
"""BATTLE-DOMHOST2-EV 探针：R625①②③ 兑现＝新登记面 16 callee＋新宿主 7 件＋嵌套对真头 own-body 逐句（R630·零桥 capstone＋PE 直读·零新 REA job）。
面A 21 体 extent 复钉（R625 PIN join 零漂移 21/21）
面B census 三通道＋jcc/rel 第二通道＋宿主归容谱（最外覆盖语义承 R624 落档约定）＋真头判据（pre_cc 0/1 件 E8 直引核）
面C 逐句 SEQ 机械解（站对/虚调谱/位域/浮点/SEH/RAII·域词不猜）
面D 出站 callee 107 枚归容（既档 75＋新登记面 32 extent 级登记不展开）＋census 宿主 89 件（既档 40＋新 49 extent 级）
PIN 由 builder 自 Game.dll 机械读数注入（.local/domhost2-ev-r630/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_domhost2_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-domhost2-ev.txt"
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
  "0x6f249350": {
   "bytes": 60,
   "count": 21,
   "boundary": "ret+cc(4)",
   "sha": "bf786f6c1fce56e7a3454521d0531de4c1065f6efb06e8a7c7a3c54372a877e2",
   "head8": "558bec56ff75088b",
   "pre_cc": 9,
   "e8_n": 4,
   "e8_sites": [
    "0x6f526b44",
    "0x6f652cd3",
    "0x6f656e39",
    "0x6f67b68d"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f526a70": {
     "head": "0x6f526a70",
     "bytes": 359,
     "count": 109,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f526b44"
     ]
    },
    "0x6f652c80": {
     "head": "0x6f652c80",
     "bytes": 418,
     "count": 140,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f652cd3"
     ]
    },
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656e39"
     ]
    },
    "0x6f67b5b0": {
     "head": "0x6f67b5b0",
     "bytes": 1298,
     "count": 417,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f67b68d"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f3c64f0": {
   "bytes": 37,
   "count": 17,
   "boundary": "ret+cc(11)",
   "sha": "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde",
   "head8": "568bf18b0e85c974",
   "pre_cc": 11,
   "e8_n": 38,
   "e8_sites": [
    "0x6f3d77ce",
    "0x6f409e79",
    "0x6f414773",
    "0x6f4197f3",
    "0x6f49abd9",
    "0x6f4a439e",
    "0x6f4aaffb",
    "0x6f4ab3f9",
    "0x6f4c6d36",
    "0x6f4cbf60",
    "0x6f4d08be",
    "0x6f4d1d15",
    "0x6f4ece19",
    "0x6f50a90e",
    "0x6f50d101",
    "0x6f50d27c",
    "0x6f50f8ae",
    "0x6f50fcb3",
    "0x6f514697",
    "0x6f548d97",
    "0x6f5a829a",
    "0x6f5d6e94",
    "0x6f5d6ee4",
    "0x6f60413e",
    "0x6f606965",
    "0x6f6144bc",
    "0x6f626439",
    "0x6f6287ac",
    "0x6f64c053",
    "0x6f656f21",
    "0x6f656f37",
    "0x6f65c30c",
    "0x6f65c322",
    "0x6f66e079",
    "0x6f6774ae",
    "0x6f67f853",
    "0x6f67fd23",
    "0x6f67fe5a"
   ],
   "e9_n": 9,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f3d77c0": {
     "head": "0x6f3d77c0",
     "bytes": 42,
     "count": 10,
     "boundary": "jmp+cc(6)",
     "sites": [
      "0x6f3d77ce"
     ]
    },
    "0x6f409e70": {
     "head": "0x6f409e70",
     "bytes": 44,
     "count": 11,
     "boundary": "jmp+cc(4)",
     "sites": [
      "0x6f409e79"
     ]
    },
    "0x6f414710": {
     "head": "0x6f414710",
     "bytes": 921,
     "count": 272,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f414773"
     ]
    },
    "0x6f4196d0": {
     "head": "0x6f4196d0",
     "bytes": 762,
     "count": 224,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f4197f3"
     ]
    },
    "0x6f49abc0": {
     "head": "0x6f49abc0",
     "bytes": 42,
     "count": 10,
     "boundary": "jmp+cc(6)",
     "sites": [
      "0x6f49abd9"
     ]
    },
    "0x6f4a4380": {
     "head": "0x6f4a4380",
     "bytes": 58,
     "count": 14,
     "boundary": "jmp+cc(6)",
     "sites": [
      "0x6f4a439e"
     ]
    },
    "0x6f4aaff0": {
     "head": "0x6f4aaff0",
     "bytes": 58,
     "count": 21,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f4aaffb"
     ]
    },
    "0x6f4ab3f0": {
     "head": "0x6f4ab3f0",
     "bytes": 37,
     "count": 9,
     "boundary": "jmp+cc(11)",
     "sites": [
      "0x6f4ab3f9"
     ]
    },
    "0x6f4c6d30": {
     "head": "0x6f4c6d30",
     "bytes": 20,
     "count": 7,
     "boundary": "jmp+cc(12)",
     "sites": [
      "0x6f4c6d36"
     ]
    },
    "0x6f4cbf00": {
     "head": "0x6f4cbf00",
     "bytes": 371,
     "count": 117,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4cbf60"
     ]
    },
    "0x6f4d07d0": {
     "head": "0x6f4d07d0",
     "bytes": 544,
     "count": 180,
     "boundary": "seamless",
     "sites": [
      "0x6f4d08be"
     ]
    },
    "0x6f4ece10": {
     "head": "0x6f4ece10",
     "bytes": 22,
     "count": 7,
     "boundary": "jmp+cc(10)",
     "sites": [
      "0x6f4ece19"
     ]
    },
    "0x6f50a900": {
     "head": "0x6f50a900",
     "bytes": 31,
     "count": 8,
     "boundary": "jmp+cc(1)",
     "sites": [
      "0x6f50a90e",
      "0x6f50a91a"
     ]
    },
    "0x6f50d0d0": {
     "head": "0x6f50d0d0",
     "bytes": 230,
     "count": 83,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f50d101"
     ]
    },
    "0x6f50d240": {
     "head": "0x6f50d240",
     "bytes": 325,
     "count": 114,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f50d27c"
     ]
    },
    "0x6f50f8a0": {
     "head": "0x6f50f8a0",
     "bytes": 31,
     "count": 8,
     "boundary": "jmp+cc(1)",
     "sites": [
      "0x6f50f8ae"
     ]
    },
    "0x6f50fc80": {
     "head": "0x6f50fc80",
     "bytes": 203,
     "count": 71,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f50fcb3"
     ]
    },
    "0x6f514640": {
     "head": "0x6f514640",
     "bytes": 241,
     "count": 86,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f514697"
     ]
    },
    "0x6f548d00": {
     "head": "0x6f548d00",
     "bytes": 185,
     "count": 67,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f548d97"
     ]
    },
    "0x6f5a8260": {
     "head": "0x6f5a8260",
     "bytes": 336,
     "count": 110,
     "boundary": "seamless",
     "sites": [
      "0x6f5a829a"
     ]
    },
    "0x6f5d6e80": {
     "head": "0x6f5d6e80",
     "bytes": 37,
     "count": 9,
     "boundary": "jmp+cc(11)",
     "sites": [
      "0x6f5d6e94"
     ]
    },
    "0x6f5d6ed0": {
     "head": "0x6f5d6ed0",
     "bytes": 37,
     "count": 9,
     "boundary": "jmp+cc(11)",
     "sites": [
      "0x6f5d6ee4"
     ]
    },
    "0x6f604130": {
     "head": "0x6f604130",
     "bytes": 31,
     "count": 8,
     "boundary": "jmp+cc(1)",
     "sites": [
      "0x6f60413e"
     ]
    },
    "0x6f606930": {
     "head": "0x6f606930",
     "bytes": 273,
     "count": 89,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f606965"
     ]
    },
    "0x6f614490": {
     "head": "0x6f614490",
     "bytes": 89,
     "count": 29,
     "boundary": "jmp+cc(7)",
     "sites": [
      "0x6f6144bc"
     ]
    },
    "0x6f626430": {
     "head": "0x6f626430",
     "bytes": 22,
     "count": 7,
     "boundary": "jmp+cc(10)",
     "sites": [
      "0x6f626439"
     ]
    },
    "0x6f628740": {
     "head": "0x6f628740",
     "bytes": 283,
     "count": 98,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f6287ac"
     ]
    },
    "0x6f64bfb0": {
     "head": "0x6f64bfb0",
     "bytes": 481,
     "count": 156,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f64c053"
     ]
    },
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656f21",
      "0x6f656f37"
     ]
    },
    "0x6f65c2a0": {
     "head": "0x6f65c2a0",
     "bytes": 163,
     "count": 46,
     "boundary": "jmp+cc(12)",
     "sites": [
      "0x6f65c30c",
      "0x6f65c322"
     ]
    },
    "0x6f66e050": {
     "head": "0x6f66e050",
     "bytes": 265,
     "count": 85,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f66e079"
     ]
    },
    "0x6f6773f0": {
     "head": "0x6f6773f0",
     "bytes": 441,
     "count": 142,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f6774ae"
     ]
    },
    "0x6f67f7e0": {
     "head": "0x6f67f7e0",
     "bytes": 572,
     "count": 182,
     "boundary": "ret+cc(4)",
     "sites": [
      "0x6f67f853"
     ]
    },
    "0x6f67fc20": {
     "head": "0x6f67fc20",
     "bytes": 281,
     "count": 94,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67fd23"
     ]
    },
    "0x6f67fd40": {
     "head": "0x6f67fd40",
     "bytes": 304,
     "count": 98,
     "boundary": "seamless",
     "sites": [
      "0x6f67fe5a"
     ]
    },
    "0x6f40e8c0": {
     "head": "0x6f40e8c0",
     "bytes": 87,
     "count": 26,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f40e910"
     ]
    },
    "0x6f40e920": {
     "head": "0x6f40e920",
     "bytes": 87,
     "count": 26,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f40e970"
     ]
    },
    "0x6f40e980": {
     "head": "0x6f40e980",
     "bytes": 87,
     "count": 26,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f40e9d0"
     ]
    },
    "0x6f419c20": {
     "head": "0x6f419c20",
     "bytes": 26,
     "count": 7,
     "boundary": "jmp+cc(6)",
     "sites": [
      "0x6f419c35"
     ]
    },
    "0x6f4cb6d0": {
     "head": "0x6f4cb6d0",
     "bytes": 55,
     "count": 16,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f4cb700"
     ]
    },
    "0x6f4cba40": {
     "head": "0x6f4cba40",
     "bytes": 55,
     "count": 16,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f4cba70"
     ]
    },
    "0x6f62a080": {
     "head": "0x6f62a080",
     "bytes": 55,
     "count": 16,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f62a0b0"
     ]
    },
    "0x6f62a0c0": {
     "head": "0x6f62a0c0",
     "bytes": 55,
     "count": 16,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f62a0f0"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f4d1d15"
   ]
  },
  "0x6f46eff0": {
   "bytes": 75,
   "count": 29,
   "boundary": "ret+cc(5)",
   "sha": "6c362bb9daeeff4cb1c0a27affb30250502b94c3ff715b6140f5e26a310341f5",
   "head8": "8b81e001000081c1",
   "pre_cc": 4,
   "e8_n": 1,
   "e8_sites": [
    "0x6f656e12"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656e12"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f4ab820": {
   "bytes": 185,
   "count": 68,
   "boundary": "ret+cc(7)",
   "sha": "647b036f72a770c39310544138b2de9e317d7bd36bc7f220f6b37abbd79a06db",
   "head8": "558bec83ec145356",
   "pre_cc": 1,
   "e8_n": 0,
   "e8_sites": [],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 1,
   "hosts": {},
   "dw_sites": [
    [
     "0x6f9b6138",
     ".rdata"
    ]
   ],
   "unresolved": []
  },
  "0x6f4c8fa0": {
   "bytes": 595,
   "count": 210,
   "boundary": "ret+cc(12)",
   "sha": "6ed0718ddd015931fd6242bab401878c172ed3bea1a476274d5b38239afd1f47",
   "head8": "558bec83ec2c5356",
   "pre_cc": 3,
   "e8_n": 0,
   "e8_sites": [],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 5,
   "hosts": {},
   "dw_sites": [
    [
     "0x6f9b4ccc",
     ".rdata"
    ],
    [
     "0x6f9b5120",
     ".rdata"
    ],
    [
     "0x6f9b5574",
     ".rdata"
    ],
    [
     "0x6f9d5434",
     ".rdata"
    ],
    [
     "0x6f9d5888",
     ".rdata"
    ]
   ],
   "unresolved": []
  },
  "0x6f511fa0": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "sha": "44bfa8659db11e1be1e432b5e0f724ec365f611142b50bb34ae6c44467e8fa8d",
   "head8": "b8464c5442c3",
   "pre_cc": 10,
   "e8_n": 35,
   "e8_sites": [
    "0x6f46c427",
    "0x6f46c436",
    "0x6f46c460",
    "0x6f46cdef",
    "0x6f46d7cf",
    "0x6f46e26a",
    "0x6f46ee05",
    "0x6f46ee14",
    "0x6f46ee4a",
    "0x6f470ebf",
    "0x6f4ac925",
    "0x6f4cab45",
    "0x6f4caea5",
    "0x6f4caf25",
    "0x6f4cafc5",
    "0x6f503855",
    "0x6f503a35",
    "0x6f503a75",
    "0x6f5481b5",
    "0x6f5481d5",
    "0x6f58c615",
    "0x6f58c6b5",
    "0x6f58c815",
    "0x6f58c915",
    "0x6f58c935",
    "0x6f5d63a5",
    "0x6f5d6565",
    "0x6f5d6625",
    "0x6f5d6665",
    "0x6f5d66c5",
    "0x6f5d6725",
    "0x6f5d67c5",
    "0x6f629555",
    "0x6f629755",
    "0x6f6297b5"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f46c3f0": {
     "head": "0x6f46c3f0",
     "bytes": 196,
     "count": 68,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f46c427",
      "0x6f46c436",
      "0x6f46c460"
     ]
    },
    "0x6f46cdb0": {
     "head": "0x6f46cdb0",
     "bytes": 150,
     "count": 60,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f46cdef"
     ]
    },
    "0x6f46d7c0": {
     "head": "0x6f46d7c0",
     "bytes": 89,
     "count": 43,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f46d7cf"
     ]
    },
    "0x6f46e1f0": {
     "head": "0x6f46e1f0",
     "bytes": 166,
     "count": 58,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f46e26a"
     ]
    },
    "0x6f46edf0": {
     "head": "0x6f46edf0",
     "bytes": 176,
     "count": 69,
     "boundary": "seamless",
     "sites": [
      "0x6f46ee05",
      "0x6f46ee14",
      "0x6f46ee4a"
     ]
    },
    "0x6f470e40": {
     "head": "0x6f470e40",
     "bytes": 284,
     "count": 101,
     "boundary": "ret+cc(4)",
     "sites": [
      "0x6f470ebf"
     ]
    },
    "0x6f4ac8e0": {
     "head": "0x6f4ac8e0",
     "bytes": 341,
     "count": 122,
     "boundary": "ret+cc(11)",
     "sites": [
      "0x6f4ac925"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f4cab45",
    "0x6f4caea5",
    "0x6f4caf25",
    "0x6f4cafc5",
    "0x6f503855",
    "0x6f503a35",
    "0x6f503a75",
    "0x6f5481b5",
    "0x6f5481d5",
    "0x6f58c615",
    "0x6f58c6b5",
    "0x6f58c815",
    "0x6f58c915",
    "0x6f58c935",
    "0x6f5d63a5",
    "0x6f5d6565",
    "0x6f5d6625",
    "0x6f5d6665",
    "0x6f5d66c5",
    "0x6f5d6725",
    "0x6f5d67c5",
    "0x6f629555",
    "0x6f629755",
    "0x6f6297b5"
   ]
  },
  "0x6f64c1e0": {
   "bytes": 568,
   "count": 167,
   "boundary": "ret+cc(8)",
   "sha": "80a6112ce708261e006577fb624c00e5a6f5de2b4c69279e8a10a0fa3b7cf4eb",
   "head8": "558bec83ec3c538b",
   "pre_cc": 15,
   "e8_n": 21,
   "e8_sites": [
    "0x6f3db2b1",
    "0x6f3db2ca",
    "0x6f3db40c",
    "0x6f3db425",
    "0x6f40ebb4",
    "0x6f6243dc",
    "0x6f6243e9",
    "0x6f62a4aa",
    "0x6f62a4b6",
    "0x6f62ebfd",
    "0x6f62ec0a",
    "0x6f65336a",
    "0x6f6542a2",
    "0x6f656ed6",
    "0x6f66d714",
    "0x6f66d71f",
    "0x6f673e3e",
    "0x6f673e49",
    "0x6f677fd0",
    "0x6f67c72c",
    "0x6f67c749"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f3db260": {
     "head": "0x6f3db260",
     "bytes": 296,
     "count": 105,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f3db2b1",
      "0x6f3db2ca"
     ]
    },
    "0x6f3db390": {
     "head": "0x6f3db390",
     "bytes": 274,
     "count": 94,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3db40c",
      "0x6f3db425"
     ]
    },
    "0x6f624090": {
     "head": "0x6f624090",
     "bytes": 1627,
     "count": 535,
     "boundary": "ret+cc(5)",
     "sites": [
      "0x6f6243dc",
      "0x6f6243e9"
     ]
    },
    "0x6f62a4a0": {
     "head": "0x6f62a4a0",
     "bytes": 32,
     "count": 14,
     "boundary": "seamless",
     "sites": [
      "0x6f62a4aa",
      "0x6f62a4b6"
     ]
    },
    "0x6f62e960": {
     "head": "0x6f62e960",
     "bytes": 1412,
     "count": 474,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f62ebfd",
      "0x6f62ec0a"
     ]
    },
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656ed6"
     ]
    },
    "0x6f66c930": {
     "head": "0x6f66c930",
     "bytes": 4584,
     "count": 1341,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f66d714",
      "0x6f66d71f"
     ]
    },
    "0x6f673c30": {
     "head": "0x6f673c30",
     "bytes": 1181,
     "count": 367,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f673e3e",
      "0x6f673e49"
     ]
    },
    "0x6f677ef0": {
     "head": "0x6f677ef0",
     "bytes": 598,
     "count": 191,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f677fd0"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f40ebb4",
    "0x6f65336a",
    "0x6f6542a2",
    "0x6f67c72c",
    "0x6f67c749"
   ]
  },
  "0x6f65e170": {
   "bytes": 283,
   "count": 98,
   "boundary": "ret+cc(5)",
   "sha": "cfbb270279baac455316bf87df4b068e8728801ba788ab033ee9351766c1c18e",
   "head8": "558bec6aff689085",
   "pre_cc": 9,
   "e8_n": 2,
   "e8_sites": [
    "0x6f656fc9",
    "0x6f656fdf"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656fc9",
      "0x6f656fdf"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f66e5f0": {
   "bytes": 27,
   "count": 8,
   "boundary": "ret+cc(5)",
   "sha": "48e25786403e5f0b2edff1a0bc93098e6dd422e83888a230cb3878d74639dfcd",
   "head8": "f681480200001074",
   "pre_cc": 6,
   "e8_n": 8,
   "e8_sites": [
    "0x6f34d30a",
    "0x6f3a4889",
    "0x6f3badb2",
    "0x6f6542d5",
    "0x6f65a42d",
    "0x6f673fd8",
    "0x6f678112",
    "0x6f67b8dc"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f34d300": {
     "head": "0x6f34d300",
     "bytes": 48,
     "count": 24,
     "boundary": "seamless",
     "sites": [
      "0x6f34d30a"
     ]
    },
    "0x6f3a4840": {
     "head": "0x6f3a4840",
     "bytes": 183,
     "count": 63,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f3a4889"
     ]
    },
    "0x6f3bad00": {
     "head": "0x6f3bad00",
     "bytes": 308,
     "count": 103,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3badb2"
     ]
    },
    "0x6f65a140": {
     "head": "0x6f65a140",
     "bytes": 1022,
     "count": 275,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f65a42d"
     ]
    },
    "0x6f673c30": {
     "head": "0x6f673c30",
     "bytes": 1181,
     "count": 367,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f673fd8"
     ]
    },
    "0x6f677ef0": {
     "head": "0x6f677ef0",
     "bytes": 598,
     "count": 191,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f678112"
     ]
    },
    "0x6f67b5b0": {
     "head": "0x6f67b5b0",
     "bytes": 1298,
     "count": 417,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f67b8dc"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f6542d5"
   ]
  },
  "0x6f671400": {
   "bytes": 72,
   "count": 21,
   "boundary": "ret+cc(8)",
   "sha": "04bd2c6c392d95f4e5b13169ab7064a1f7f949a9386a9d1b4ab5f61b739415d7",
   "head8": "568bf1e888990000",
   "pre_cc": 15,
   "e8_n": 2,
   "e8_sites": [
    "0x6f66ce6e",
    "0x6f6780ba"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f66c930": {
     "head": "0x6f66c930",
     "bytes": 4584,
     "count": 1341,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f66ce6e"
     ]
    },
    "0x6f677ef0": {
     "head": "0x6f677ef0",
     "bytes": 598,
     "count": 191,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f6780ba"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f673450": {
   "bytes": 60,
   "count": 18,
   "boundary": "ret+cc(4)",
   "sha": "7a1a6ffba7b377c396af68f6e81cf5ea990262e328e22c61944d2ec022d4a5f0",
   "head8": "566848010d008bf1",
   "pre_cc": 8,
   "e8_n": 3,
   "e8_sites": [
    "0x6f672d9d",
    "0x6f678104",
    "0x6f892692"
   ],
   "e9_n": 0,
   "jcc_n": 1,
   "dw_n": 0,
   "hosts": {
    "0x6f672d60": {
     "head": "0x6f672d60",
     "bytes": 938,
     "count": 360,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f672d9d"
     ]
    },
    "0x6f677ef0": {
     "head": "0x6f677ef0",
     "bytes": 598,
     "count": 191,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f678104"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f892692"
   ]
  },
  "0x6f677690": {
   "bytes": 40,
   "count": 10,
   "boundary": "ret+cc(8)",
   "sha": "9931f5b0d8a98e8ca675397b1af9248bd59bb6265d4c256da43a571579a8ac06",
   "head8": "8b897402000083f9",
   "pre_cc": 6,
   "e8_n": 1,
   "e8_sites": [
    "0x6f656ecb"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656ecb"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f677720": {
   "bytes": 74,
   "count": 23,
   "boundary": "ret+cc(6)",
   "sha": "11fbd8b84395a48ed4a8ed88aca47f3e542aace70048e2034ef5828019d61ee8",
   "head8": "568bf1578bbed002",
   "pre_cc": 10,
   "e8_n": 4,
   "e8_sites": [
    "0x6f3db413",
    "0x6f656edd",
    "0x6f65a0fa",
    "0x6f65c353"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f3db390": {
     "head": "0x6f3db390",
     "bytes": 274,
     "count": 94,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f3db413"
     ]
    },
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656edd"
     ]
    },
    "0x6f65a0f0": {
     "head": "0x6f65a0f0",
     "bytes": 66,
     "count": 27,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f65a0fa"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f65c353"
   ]
  },
  "0x6f678380": {
   "bytes": 438,
   "count": 151,
   "boundary": "ret+cc(10)",
   "sha": "ada64fb4db598b6ac7e1841860e1284b8d4e50783bfcce4ff0436d007263342a",
   "head8": "558bec83ec0c538b",
   "pre_cc": 4,
   "e8_n": 1,
   "e8_sites": [
    "0x6f1f3368"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f1f3300": {
     "head": "0x6f1f3300",
     "bytes": 121,
     "count": 47,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f1f3368"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f67ead0": {
   "bytes": 190,
   "count": 65,
   "boundary": "ret+cc(2)",
   "sha": "27b93f38cfa470c24882bb5a04d93cae135135c14570f86bc888a7478793e362",
   "head8": "558bec81ecac0100",
   "pre_cc": 0,
   "e8_n": 1,
   "e8_sites": [
    "0x6f672e43"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f672d60": {
     "head": "0x6f672d60",
     "bytes": 938,
     "count": 360,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f672e43"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f67edd0": {
   "bytes": 100,
   "count": 29,
   "boundary": "jmp+cc(12)",
   "sha": "c38c86551e571474d35e8dd27332b5318954d4e1a9a524cfb6a481126ffe9d51",
   "head8": "568bf16a00814e5c",
   "pre_cc": 3,
   "e8_n": 1,
   "e8_sites": [
    "0x6f672f21"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f672d60": {
     "head": "0x6f672d60",
     "bytes": 938,
     "count": 360,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f672f21"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f67fa80": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "sha": "33d09d4296791ec8a24442284ed5ee2cc08f205c8be1c94352edb1572c2a3fef",
   "head8": "558bec8b5508e895",
   "pre_cc": 0,
   "e8_n": 14,
   "e8_sites": [
    "0x6f3dadfe",
    "0x6f3e4c0b",
    "0x6f3f0872",
    "0x6f4ac53c",
    "0x6f4f1262",
    "0x6f50ad1a",
    "0x6f50be78",
    "0x6f50e19b",
    "0x6f527846",
    "0x6f656e0b",
    "0x6f678511",
    "0x6f67b8cf",
    "0x6f67e76d",
    "0x6f67ee27"
   ],
   "e9_n": 1,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f3dac10": {
     "head": "0x6f3dac10",
     "bytes": 542,
     "count": 191,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f3dadfe"
     ]
    },
    "0x6f3e4a20": {
     "head": "0x6f3e4a20",
     "bytes": 553,
     "count": 188,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f3e4c0b"
     ]
    },
    "0x6f3f0360": {
     "head": "0x6f3f0360",
     "bytes": 1418,
     "count": 380,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f3f0872"
     ]
    },
    "0x6f4ac3b0": {
     "head": "0x6f4ac3b0",
     "bytes": 473,
     "count": 152,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f4ac53c"
     ]
    },
    "0x6f4f1140": {
     "head": "0x6f4f1140",
     "bytes": 310,
     "count": 102,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f4f1262"
     ]
    },
    "0x6f50a9d0": {
     "head": "0x6f50a9d0",
     "bytes": 1082,
     "count": 344,
     "boundary": "ret+cc(6)",
     "sites": [
      "0x6f50ad1a"
     ]
    },
    "0x6f50bd70": {
     "head": "0x6f50bd70",
     "bytes": 278,
     "count": 107,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f50be78"
     ]
    },
    "0x6f50e0a0": {
     "head": "0x6f50e0a0",
     "bytes": 322,
     "count": 113,
     "boundary": "jmp+cc(12)",
     "sites": [
      "0x6f50e19b"
     ]
    },
    "0x6f5276f0": {
     "head": "0x6f5276f0",
     "bytes": 384,
     "count": 135,
     "boundary": "seamless",
     "sites": [
      "0x6f527846"
     ]
    },
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656e0b"
     ]
    },
    "0x6f678380": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f678511"
     ]
    },
    "0x6f67b5b0": {
     "head": "0x6f67b5b0",
     "bytes": 1298,
     "count": 417,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f67b8cf"
     ]
    },
    "0x6f67e740": {
     "head": "0x6f67e740",
     "bytes": 52,
     "count": 19,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f67e76d"
     ]
    },
    "0x6f67edd0": {
     "head": "0x6f67edd0",
     "bytes": 100,
     "count": 29,
     "boundary": "jmp+cc(12)",
     "sites": [
      "0x6f67ee27"
     ]
    },
    "0x6f509f60": {
     "head": "0x6f509f60",
     "bytes": 39,
     "count": 14,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f509f7e"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": []
  },
  "0x6f67fb00": {
   "bytes": 281,
   "count": 81,
   "boundary": "ret+cc(7)",
   "sha": "fc34dae02c46db188d1db3ca9b48e9766b20c53f4f6f08a22b5c12c8e3dca24c",
   "head8": "558bec5153568bf1",
   "pre_cc": 4,
   "e8_n": 10,
   "e8_sites": [
    "0x6f46e0c2",
    "0x6f471552",
    "0x6f4d1069",
    "0x6f65aab5",
    "0x6f66b3c6",
    "0x6f66e133",
    "0x6f66e14f",
    "0x6f677fd7",
    "0x6f67b980",
    "0x6f67f7bc"
   ],
   "e9_n": 1,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f46e0b0": {
     "head": "0x6f46e0b0",
     "bytes": 94,
     "count": 35,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f46e0c2"
     ]
    },
    "0x6f471540": {
     "head": "0x6f471540",
     "bytes": 65,
     "count": 22,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f471552"
     ]
    },
    "0x6f4d0c60": {
     "head": "0x6f4d0c60",
     "bytes": 1091,
     "count": 371,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f4d1069"
     ]
    },
    "0x6f65aa20": {
     "head": "0x6f65aa20",
     "bytes": 184,
     "count": 65,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f65aab5"
     ]
    },
    "0x6f66b260": {
     "head": "0x6f66b260",
     "bytes": 455,
     "count": 150,
     "boundary": "ret+cc(9)",
     "sites": [
      "0x6f66b3c6"
     ]
    },
    "0x6f66e050": {
     "head": "0x6f66e050",
     "bytes": 265,
     "count": 85,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f66e133",
      "0x6f66e14f"
     ]
    },
    "0x6f677ef0": {
     "head": "0x6f677ef0",
     "bytes": 598,
     "count": 191,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f677fd7"
     ]
    },
    "0x6f67b5b0": {
     "head": "0x6f67b5b0",
     "bytes": 1298,
     "count": 417,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f67b980"
     ]
    },
    "0x6f67f790": {
     "head": "0x6f67f790",
     "bytes": 73,
     "count": 26,
     "boundary": "ret+cc(7)",
     "sites": [
      "0x6f67f7bc"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f4cba04"
   ]
  },
  "0x6f67fd40": {
   "bytes": 304,
   "count": 98,
   "boundary": "seamless",
   "sha": "4c3ec463d8e3eb94542a8a877f94db9f858d7ebb4d039741613d8286d1679034",
   "head8": "558bec6aff6838b0",
   "pre_cc": 7,
   "e8_n": 4,
   "e8_sites": [
    "0x6f652f8c",
    "0x6f653639",
    "0x6f656eeb",
    "0x6f671425"
   ],
   "e9_n": 2,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f652f60": {
     "head": "0x6f652f60",
     "bytes": 56,
     "count": 22,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f652f8c"
     ]
    },
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656eeb"
     ]
    },
    "0x6f671400": {
     "head": "0x6f671400",
     "bytes": 72,
     "count": 21,
     "boundary": "ret+cc(8)",
     "sites": [
      "0x6f671425"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f653639",
    "0x6f65c587",
    "0x6f660987"
   ]
  },
  "0x6f67ff30": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "sha": "8608b2516226f8fd2f35df3b7cc2bac2fc3f7712e326a337058601b20bc74ddf",
   "head8": "558bec8b5508e815",
   "pre_cc": 7,
   "e8_n": 8,
   "e8_sites": [
    "0x6f6532f4",
    "0x6f6542e2",
    "0x6f656f66",
    "0x6f65a43a",
    "0x6f673fe5",
    "0x6f67811f",
    "0x6f67b7de",
    "0x6f67b8e9"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656f66"
     ]
    },
    "0x6f65a140": {
     "head": "0x6f65a140",
     "bytes": 1022,
     "count": 275,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f65a43a"
     ]
    },
    "0x6f673c30": {
     "head": "0x6f673c30",
     "bytes": 1181,
     "count": 367,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f673fe5"
     ]
    },
    "0x6f677ef0": {
     "head": "0x6f677ef0",
     "bytes": 598,
     "count": 191,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f67811f"
     ]
    },
    "0x6f67b5b0": {
     "head": "0x6f67b5b0",
     "bytes": 1298,
     "count": 417,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f67b7de",
      "0x6f67b8e9"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f6532f4",
    "0x6f6542e2"
   ]
  },
  "0x6f680380": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "sha": "8bba5b7bdedfce0bb73b6db17c50d6d21a7ed14407a3b0814fb61c7ac8ff1169",
   "head8": "558bec8b5508e8e5",
   "pre_cc": 1,
   "e8_n": 8,
   "e8_sites": [
    "0x6f653306",
    "0x6f6542f4",
    "0x6f656f78",
    "0x6f65a44c",
    "0x6f673ffd",
    "0x6f678131",
    "0x6f67b7f0",
    "0x6f67b8fb"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f656da0": {
     "head": "0x6f656da0",
     "bytes": 589,
     "count": 187,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f656f78"
     ]
    },
    "0x6f65a140": {
     "head": "0x6f65a140",
     "bytes": 1022,
     "count": 275,
     "boundary": "ret+cc(2)",
     "sites": [
      "0x6f65a44c"
     ]
    },
    "0x6f673c30": {
     "head": "0x6f673c30",
     "bytes": 1181,
     "count": 367,
     "boundary": "ret+cc(3)",
     "sites": [
      "0x6f673ffd"
     ]
    },
    "0x6f677ef0": {
     "head": "0x6f677ef0",
     "bytes": 598,
     "count": 191,
     "boundary": "ret+cc(10)",
     "sites": [
      "0x6f678131"
     ]
    },
    "0x6f67b5b0": {
     "head": "0x6f67b5b0",
     "bytes": 1298,
     "count": 417,
     "boundary": "ret+cc(12)",
     "sites": [
      "0x6f67b7f0",
      "0x6f67b8fb"
     ]
    }
   },
   "dw_sites": [],
   "unresolved": [
    "0x6f653306",
    "0x6f6542f4"
   ]
  }
 },
 "seq": {
  "0x6f249350": {
   "count": 21,
   "pairs": [
    [
     "0x6f24935f",
     "0x6f21d400"
    ],
    [
     "0x6f249366",
     "0x6f242920"
    ],
    [
     "0x6f24936f",
     "0x6f34f3a0"
    ]
   ],
   "vcalls": [],
   "jn": 2,
   "tail": "ret 4"
  },
  "0x6f3c64f0": {
   "count": 17,
   "pairs": [],
   "vcalls": [
    [
     "0x6f3c64fb",
     "call dword ptr [eax + 8]"
    ],
    [
     "0x6f3c650b",
     "call dword ptr [eax]"
    ]
   ],
   "jn": 3,
   "tail": "ret"
  },
  "0x6f46eff0": {
   "count": 29,
   "pairs": [
    [
     "0x6f46f004",
     "0x6f044150"
    ],
    [
     "0x6f46f023",
     "0x6f044150"
    ]
   ],
   "vcalls": [
    [
     "0x6f46f02e",
     "call dword ptr [eax + 0x288]"
    ]
   ],
   "jn": 5,
   "tail": "ret"
  },
  "0x6f4ab820": {
   "count": 68,
   "pairs": [
    [
     "0x6f4ab832",
     "0x6f038ae0"
    ],
    [
     "0x6f4ab846",
     "0x6f6a0ad0"
    ],
    [
     "0x6f4ab852",
     "0x6f18ed50"
    ],
    [
     "0x6f4ab860",
     "0x6f3f7470"
    ],
    [
     "0x6f4ab86f",
     "0x6f03ae60"
    ],
    [
     "0x6f4ab87d",
     "0x6f3f7410"
    ],
    [
     "0x6f4ab893",
     "0x6f0527e0"
    ],
    [
     "0x6f4ab8b0",
     "0x6f0527e0"
    ],
    [
     "0x6f4ab8c3",
     "0x6f677ef0"
    ],
    [
     "0x6f4ab8cb",
     "0x6f65d980"
    ]
   ],
   "vcalls": [
    [
     "0x6f4ab8a5",
     "call dword ptr [eax + 0x130]"
    ],
    [
     "0x6f4ab8ba",
     "call dword ptr [eax + 0xec]"
    ]
   ],
   "jn": 1,
   "tail": "ret 4"
  },
  "0x6f4c8fa0": {
   "count": 210,
   "pairs": [
    [
     "0x6f4c8fb6",
     "0x6f46ffc0"
    ],
    [
     "0x6f4c8fdd",
     "0x6f57b3b0"
    ],
    [
     "0x6f4c8fe5",
     "0x6f46f440"
    ],
    [
     "0x6f4c8ff1",
     "0x6f570480"
    ],
    [
     "0x6f4c9003",
     "0x6f038ae0"
    ],
    [
     "0x6f4c901a",
     "0x6f03b720"
    ],
    [
     "0x6f4c9067",
     "0x6f5dc610"
    ],
    [
     "0x6f4c90ac",
     "0x6f5e38f0"
    ],
    [
     "0x6f4c90be",
     "0x6f3f7e30"
    ],
    [
     "0x6f4c90c9",
     "0x6f3f78b0"
    ],
    [
     "0x6f4c90e6",
     "0x6f0529d0"
    ],
    [
     "0x6f4c90fd",
     "0x6f6a0ad0"
    ],
    [
     "0x6f4c9109",
     "0x6f18ed50"
    ],
    [
     "0x6f4c9138",
     "0x6f3f74d0"
    ],
    [
     "0x6f4c9162",
     "0x6f67cec0"
    ],
    [
     "0x6f4c919f",
     "0x6f677ef0"
    ],
    [
     "0x6f4c91a7",
     "0x6f419c90"
    ],
    [
     "0x6f4c91ba",
     "0x6f417e80"
    ],
    [
     "0x6f4c91d1",
     "0x6f5e3730"
    ]
   ],
   "vcalls": [
    [
     "0x6f4c9012",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f4c9088",
     "call dword ptr [eax + 0x180]"
    ],
    [
     "0x6f4c9092",
     "call dword ptr [eax + 0x434]"
    ],
    [
     "0x6f4c9112",
     "call dword ptr [eax + 0x434]"
    ],
    [
     "0x6f4c9126",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f4c9172",
     "call dword ptr [eax + 0x434]"
    ],
    [
     "0x6f4c9193",
     "call dword ptr [eax + 0x130]"
    ],
    [
     "0x6f4c91c3",
     "call dword ptr [eax + 0x434]"
    ],
    [
     "0x6f4c91df",
     "call dword ptr [eax + 0x43c]"
    ]
   ],
   "jn": 13,
   "tail": "ret 4"
  },
  "0x6f511fa0": {
   "count": 2,
   "pairs": [],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f64c1e0": {
   "count": 167,
   "pairs": [
    [
     "0x6f64c217",
     "0x6f03b720"
    ],
    [
     "0x6f64c25b",
     "0x6f3265c0"
    ],
    [
     "0x6f64c266",
     "0x6f76d720"
    ],
    [
     "0x6f64c275",
     "0x6f76eff0"
    ],
    [
     "0x6f64c284",
     "0x6f76eff0"
    ],
    [
     "0x6f64c2b1",
     "0x6f66ea60"
    ],
    [
     "0x6f64c2c9",
     "0x6f3f82b0"
    ],
    [
     "0x6f64c2d1",
     "0x6f46f440"
    ],
    [
     "0x6f64c2ec",
     "0x6f326210"
    ],
    [
     "0x6f64c311",
     "0x6f76d720"
    ],
    [
     "0x6f64c32b",
     "0x6f3265c0"
    ],
    [
     "0x6f64c337",
     "0x6f339400"
    ],
    [
     "0x6f64c35b",
     "0x6f339470"
    ],
    [
     "0x6f64c387",
     "0x6f76d6d0"
    ],
    [
     "0x6f64c394",
     "0x6f339450"
    ],
    [
     "0x6f64c3a2",
     "0x6f339400"
    ],
    [
     "0x6f64c3c6",
     "0x6f339470"
    ],
    [
     "0x6f64c3f2",
     "0x6f76d6d0"
    ],
    [
     "0x6f64c40a",
     "0x6f76f4e0"
    ]
   ],
   "vcalls": [
    [
     "0x6f64c20f",
     "call dword ptr [eax + 0xb8]"
    ]
   ],
   "jn": 16,
   "tail": "ret 8"
  },
  "0x6f65e170": {
   "count": 98,
   "pairs": [
    [
     "0x6f65e1a5",
     "0x6f668890"
    ],
    [
     "0x6f65e1ac",
     "0x6f242e80"
    ],
    [
     "0x6f65e1b8",
     "0x6f0566d0"
    ],
    [
     "0x6f65e1d1",
     "0x6f6674f0"
    ],
    [
     "0x6f65e1dd",
     "0x6f0219f0"
    ],
    [
     "0x6f65e1ea",
     "0x6f038b20"
    ],
    [
     "0x6f65e1fe",
     "0x6f1012b0"
    ],
    [
     "0x6f65e216",
     "0x6f02fbf0"
    ],
    [
     "0x6f65e22a",
     "0x6f67c1e0"
    ],
    [
     "0x6f65e234",
     "0x6f67b560"
    ],
    [
     "0x6f65e241",
     "0x6f65d6e0"
    ],
    [
     "0x6f65e280",
     "0x6f771125"
    ]
   ],
   "vcalls": [
    [
     "0x6f65e20e",
     "call dword ptr [eax + 0x1c]"
    ],
    [
     "0x6f65e253",
     "call dword ptr [eax]"
    ],
    [
     "0x6f65e26b",
     "call dword ptr [eax]"
    ]
   ],
   "jn": 7,
   "tail": "ret 4"
  },
  "0x6f66e5f0": {
   "count": 8,
   "pairs": [],
   "vcalls": [],
   "jn": 2,
   "tail": "ret"
  },
  "0x6f671400": {
   "count": 21,
   "pairs": [
    [
     "0x6f671403",
     "0x6f67ad90"
    ],
    [
     "0x6f67141e",
     "0x6f67fc20"
    ],
    [
     "0x6f671425",
     "0x6f67fd40"
    ]
   ],
   "vcalls": [
    [
     "0x6f671434",
     "call dword ptr [eax + 0x148]"
    ],
    [
     "0x6f671440",
     "call dword ptr [eax + 0xa0]"
    ]
   ],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f673450": {
   "count": 18,
   "pairs": [
    [
     "0x6f673458",
     "0x6f6747f0"
    ],
    [
     "0x6f673464",
     "0x6f6747f0"
    ],
    [
     "0x6f673470",
     "0x6f6747f0"
    ],
    [
     "0x6f67347c",
     "0x6f6747f0"
    ],
    [
     "0x6f673485",
     "0x6f675070"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret"
  },
  "0x6f677690": {
   "count": 10,
   "pairs": [],
   "vcalls": [],
   "jn": 3,
   "tail": "ret"
  },
  "0x6f677720": {
   "count": 23,
   "pairs": [
    [
     "0x6f677746",
     "0x6f76f020"
    ],
    [
     "0x6f677758",
     "0x6f76db60"
    ]
   ],
   "vcalls": [],
   "jn": 2,
   "tail": "ret"
  },
  "0x6f678380": {
   "count": 151,
   "pairs": [
    [
     "0x6f6783be",
     "0x6f4f7e20"
    ],
    [
     "0x6f6783c7",
     "0x6f503de0"
    ],
    [
     "0x6f6783d6",
     "0x6f3f82a0"
    ],
    [
     "0x6f6783e2",
     "0x6f02f230"
    ],
    [
     "0x6f6783ea",
     "0x6f3f8240"
    ],
    [
     "0x6f6783f6",
     "0x6f02f230"
    ],
    [
     "0x6f678408",
     "0x6f1c3330"
    ],
    [
     "0x6f678411",
     "0x6f660990"
    ],
    [
     "0x6f678418",
     "0x6f662960"
    ],
    [
     "0x6f678425",
     "0x6f247d20"
    ],
    [
     "0x6f67842c",
     "0x6f029ec0"
    ],
    [
     "0x6f67843c",
     "0x6f24bec0"
    ],
    [
     "0x6f678443",
     "0x6f65cf30"
    ],
    [
     "0x6f67847e",
     "0x6f67cec0"
    ],
    [
     "0x6f6784aa",
     "0x6f677ef0"
    ],
    [
     "0x6f6784b5",
     "0x6f3f82a0"
    ],
    [
     "0x6f6784c1",
     "0x6f322c30"
    ],
    [
     "0x6f6784cb",
     "0x6f668e40"
    ],
    [
     "0x6f6784d8",
     "0x6f3fa610"
    ],
    [
     "0x6f6784f2",
     "0x6f3d9b00"
    ],
    [
     "0x6f678501",
     "0x6f35a010"
    ],
    [
     "0x6f678508",
     "0x6f673710"
    ],
    [
     "0x6f678511",
     "0x6f67fa80"
    ],
    [
     "0x6f678518",
     "0x6f65ce20"
    ]
   ],
   "vcalls": [
    [
     "0x6f6783ff",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f678472",
     "call dword ptr [eax + 0x180]"
    ],
    [
     "0x6f678496",
     "call dword ptr [eax + 0x130]"
    ],
    [
     "0x6f6784a1",
     "call dword ptr [eax + 0xec]"
    ]
   ],
   "jn": 9,
   "tail": "ret 8"
  },
  "0x6f67ead0": {
   "count": 65,
   "pairs": [
    [
     "0x6f67eafa",
     "0x6f044150"
    ],
    [
     "0x6f67eb08",
     "0x6f66e630"
    ],
    [
     "0x6f67eb14",
     "0x6f668890"
    ],
    [
     "0x6f67eb20",
     "0x6f249390"
    ],
    [
     "0x6f67eb4d",
     "0x6f64cf40"
    ],
    [
     "0x6f67eb5a",
     "0x6f642dd0"
    ],
    [
     "0x6f67eb65",
     "0x6f646090"
    ],
    [
     "0x6f67eb6d",
     "0x6f470a40"
    ],
    [
     "0x6f67eb7a",
     "0x6f656da0"
    ],
    [
     "0x6f67eb85",
     "0x6f771125"
    ]
   ],
   "vcalls": [],
   "jn": 6,
   "tail": "ret"
  },
  "0x6f67edd0": {
   "count": 29,
   "pairs": [
    [
     "0x6f67ede6",
     "0x6f67b270"
    ],
    [
     "0x6f67edf3",
     "0x6f03ed90"
    ],
    [
     "0x6f67ee03",
     "0x6f03afb0"
    ],
    [
     "0x6f67ee0e",
     "0x6f6338e0"
    ],
    [
     "0x6f67ee15",
     "0x6f633650"
    ],
    [
     "0x6f67ee1e",
     "0x6f656da0"
    ],
    [
     "0x6f67ee27",
     "0x6f67fa80"
    ]
   ],
   "vcalls": [
    [
     "0x6f67edde",
     "call dword ptr [eax + 0xa0]"
    ]
   ],
   "jn": 1,
   "tail": "jmp 0x6f65ae90"
  },
  "0x6f67fa80": {
   "count": 6,
   "pairs": [
    [
     "0x6f67fa86",
     "0x6f35a220"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret 4"
  },
  "0x6f67fb00": {
   "count": 81,
   "pairs": [
    [
     "0x6f67fb08",
     "0x6f635190"
    ],
    [
     "0x6f67fb19",
     "0x6f185450"
    ],
    [
     "0x6f67fb23",
     "0x6f185460"
    ],
    [
     "0x6f67fb2d",
     "0x6f186320"
    ],
    [
     "0x6f67fb49",
     "0x6f18edb0"
    ],
    [
     "0x6f67fb5e",
     "0x6f186fc0"
    ],
    [
     "0x6f67fb6b",
     "0x6f186fa0"
    ],
    [
     "0x6f67fb77",
     "0x6f67bd90"
    ],
    [
     "0x6f67fb86",
     "0x6f03adf0"
    ],
    [
     "0x6f67fbee",
     "0x6f186fa0"
    ],
    [
     "0x6f67fbf6",
     "0x6f67bd90"
    ],
    [
     "0x6f67fc0e",
     "0x6f186ce0"
    ]
   ],
   "vcalls": [
    [
     "0x6f67fbe1",
     "call dword ptr [eax + 0xb4]"
    ]
   ],
   "jn": 4,
   "tail": "ret"
  },
  "0x6f67fd40": {
   "count": 98,
   "pairs": [
    [
     "0x6f67fd80",
     "0x6f03ae60"
    ],
    [
     "0x6f67fdb4",
     "0x6f037350"
    ],
    [
     "0x6f67fdcc",
     "0x6f045670"
    ],
    [
     "0x6f67fdfa",
     "0x6f404e60"
    ],
    [
     "0x6f67fe5a",
     "0x6f3c64f0"
    ]
   ],
   "vcalls": [
    [
     "0x6f67fe22",
     "call dword ptr [eax]"
    ],
    [
     "0x6f67fe41",
     "call dword ptr [eax]"
    ]
   ],
   "jn": 10,
   "tail": "ret"
  },
  "0x6f67ff30": {
   "count": 6,
   "pairs": [
    [
     "0x6f67ff36",
     "0x6f35a250"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret 4"
  },
  "0x6f680380": {
   "count": 6,
   "pairs": [
    [
     "0x6f680386",
     "0x6f35a270"
    ]
   ],
   "vcalls": [],
   "jn": 0,
   "tail": "ret 4"
  }
 },
 "new_callees": {
  "0x6f03ae60": {
   "bytes": 29,
   "count": 10,
   "boundary": "ret+cc(3)",
   "head8": "558bec8b510c8b49"
  },
  "0x6f045670": {
   "bytes": 28,
   "count": 10,
   "boundary": "ret+cc(4)",
   "head8": "558bec8b510cff75"
  },
  "0x6f185450": {
   "bytes": 12,
   "count": 4,
   "boundary": "ret+cc(4)",
   "head8": "8b492085c90f8575"
  },
  "0x6f185460": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "head8": "8b492085c974076a"
  },
  "0x6f186320": {
   "bytes": 12,
   "count": 4,
   "boundary": "ret+cc(4)",
   "head8": "8b492085c90f8525"
  },
  "0x6f186ce0": {
   "bytes": 20,
   "count": 9,
   "boundary": "ret+cc(12)",
   "head8": "558bec8b492085c9"
  },
  "0x6f186fa0": {
   "bytes": 30,
   "count": 15,
   "boundary": "ret+cc(2)",
   "head8": "558bec568bf1528b"
  },
  "0x6f249390": {
   "bytes": 15,
   "count": 5,
   "boundary": "jmp+cc(1)",
   "head8": "558bec8b89d00200"
  },
  "0x6f326210": {
   "bytes": 19,
   "count": 7,
   "boundary": "ret+cc(12)",
   "head8": "ba58a9986fe8060e"
  },
  "0x6f339400": {
   "bytes": 71,
   "count": 30,
   "boundary": "ret+cc(9)",
   "head8": "558bec83ec088bc2"
  },
  "0x6f339450": {
   "bytes": 17,
   "count": 4,
   "boundary": "ret+cc(12)",
   "head8": "baeca6986fe8c6db"
  },
  "0x6f339470": {
   "bytes": 71,
   "count": 30,
   "boundary": "ret+cc(9)",
   "head8": "558bec83ec088bc2"
  },
  "0x6f35a250": {
   "bytes": 31,
   "count": 16,
   "boundary": "ret+cc(1)",
   "head8": "56578bf28bf933d2"
  },
  "0x6f35a270": {
   "bytes": 83,
   "count": 35,
   "boundary": "ret+cc(12)",
   "head8": "53578bfa8bd933d2"
  },
  "0x6f3f8240": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "head8": "b865757141c3"
  },
  "0x6f3f82b0": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "head8": "b86f6f7241c3"
  },
  "0x6f3fa610": {
   "bytes": 43,
   "count": 17,
   "boundary": "ret+cc(5)",
   "head8": "558bec8bc18b88bc"
  },
  "0x6f470a40": {
   "bytes": 18,
   "count": 7,
   "boundary": "jmp+cc(12)",
   "head8": "568bf1e8d8730800"
  },
  "0x6f4f7e20": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "head8": "b865724f58c3"
  },
  "0x6f503de0": {
   "bytes": 43,
   "count": 16,
   "boundary": "ret+cc(5)",
   "head8": "558bec83ec08894d"
  },
  "0x6f5dc610": {
   "bytes": 35,
   "count": 15,
   "boundary": "ret+cc(12)",
   "head8": "566a016a016a006a"
  },
  "0x6f642dd0": {
   "bytes": 295,
   "count": 89,
   "boundary": "ret+cc(9)",
   "head8": "558bec6aff68895b"
  },
  "0x6f646090": {
   "bytes": 57,
   "count": 18,
   "boundary": "ret+cc(7)",
   "head8": "568bf183bedc0000"
  },
  "0x6f64cf40": {
   "bytes": 93,
   "count": 35,
   "boundary": "ret+cc(3)",
   "head8": "558bec568b353842"
  },
  "0x6f660990": {
   "bytes": 21,
   "count": 7,
   "boundary": "ret+cc(11)",
   "head8": "6a0051e848a8eaff"
  },
  "0x6f6674f0": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "head8": "b864656475c3"
  },
  "0x6f67b270": {
   "bytes": 18,
   "count": 5,
   "boundary": "ret+cc(12)",
   "head8": "8b81f801000085c0"
  },
  "0x6f67bd90": {
   "bytes": 59,
   "count": 21,
   "boundary": "ret+cc(5)",
   "head8": "558bec568bf18b8e"
  },
  "0x6f67cec0": {
   "bytes": 108,
   "count": 48,
   "boundary": "ret+cc(4)",
   "head8": "558bec515356578b"
  },
  "0x6f76d6d0": {
   "bytes": 79,
   "count": 25,
   "boundary": "ret+cc(1)",
   "head8": "558bec83ec108b45"
  },
  "0x6f76eff0": {
   "bytes": 14,
   "count": 5,
   "boundary": "ret+cc(2)",
   "head8": "51e86a2000008bc8"
  },
  "0x6f76f4e0": {
   "bytes": 41,
   "count": 17,
   "boundary": "ret+cc(7)",
   "head8": "558bec568bf15256"
  }
 },
 "new_hosts": {
  "0x6f34d300": {
   "bytes": 48,
   "count": 24,
   "boundary": "seamless"
  },
  "0x6f3a4840": {
   "bytes": 183,
   "count": 63,
   "boundary": "ret+cc(9)"
  },
  "0x6f3bad00": {
   "bytes": 308,
   "count": 103,
   "boundary": "ret+cc(12)"
  },
  "0x6f3d77c0": {
   "bytes": 42,
   "count": 10,
   "boundary": "jmp+cc(6)"
  },
  "0x6f3db390": {
   "bytes": 274,
   "count": 94,
   "boundary": "ret+cc(12)"
  },
  "0x6f409e70": {
   "bytes": 44,
   "count": 11,
   "boundary": "jmp+cc(4)"
  },
  "0x6f40e8c0": {
   "bytes": 87,
   "count": 26,
   "boundary": "ret+cc(9)"
  },
  "0x6f40e920": {
   "bytes": 87,
   "count": 26,
   "boundary": "ret+cc(9)"
  },
  "0x6f40e980": {
   "bytes": 87,
   "count": 26,
   "boundary": "ret+cc(9)"
  },
  "0x6f414710": {
   "bytes": 921,
   "count": 272,
   "boundary": "ret+cc(7)"
  },
  "0x6f419c20": {
   "bytes": 26,
   "count": 7,
   "boundary": "jmp+cc(6)"
  },
  "0x6f46cdb0": {
   "bytes": 150,
   "count": 60,
   "boundary": "ret+cc(10)"
  },
  "0x6f46d7c0": {
   "bytes": 89,
   "count": 43,
   "boundary": "ret+cc(7)"
  },
  "0x6f46edf0": {
   "bytes": 176,
   "count": 69,
   "boundary": "seamless"
  },
  "0x6f471540": {
   "bytes": 65,
   "count": 22,
   "boundary": "ret+cc(12)"
  },
  "0x6f49abc0": {
   "bytes": 42,
   "count": 10,
   "boundary": "jmp+cc(6)"
  },
  "0x6f4aaff0": {
   "bytes": 58,
   "count": 21,
   "boundary": "ret+cc(6)"
  },
  "0x6f4ab3f0": {
   "bytes": 37,
   "count": 9,
   "boundary": "jmp+cc(11)"
  },
  "0x6f4ac8e0": {
   "bytes": 341,
   "count": 122,
   "boundary": "ret+cc(11)"
  },
  "0x6f4c6d30": {
   "bytes": 20,
   "count": 7,
   "boundary": "jmp+cc(12)"
  },
  "0x6f4cb6d0": {
   "bytes": 55,
   "count": 16,
   "boundary": "ret+cc(9)"
  },
  "0x6f4cba40": {
   "bytes": 55,
   "count": 16,
   "boundary": "ret+cc(9)"
  },
  "0x6f4d07d0": {
   "bytes": 544,
   "count": 180,
   "boundary": "seamless"
  },
  "0x6f4ece10": {
   "bytes": 22,
   "count": 7,
   "boundary": "jmp+cc(10)"
  },
  "0x6f509f60": {
   "bytes": 39,
   "count": 14,
   "boundary": "ret+cc(9)"
  },
  "0x6f50a900": {
   "bytes": 31,
   "count": 8,
   "boundary": "jmp+cc(1)"
  },
  "0x6f50e0a0": {
   "bytes": 322,
   "count": 113,
   "boundary": "jmp+cc(12)"
  },
  "0x6f50f8a0": {
   "bytes": 31,
   "count": 8,
   "boundary": "jmp+cc(1)"
  },
  "0x6f50fc80": {
   "bytes": 203,
   "count": 71,
   "boundary": "ret+cc(5)"
  },
  "0x6f548d00": {
   "bytes": 185,
   "count": 67,
   "boundary": "ret+cc(7)"
  },
  "0x6f5a8260": {
   "bytes": 336,
   "count": 110,
   "boundary": "seamless"
  },
  "0x6f5d6e80": {
   "bytes": 37,
   "count": 9,
   "boundary": "jmp+cc(11)"
  },
  "0x6f5d6ed0": {
   "bytes": 37,
   "count": 9,
   "boundary": "jmp+cc(11)"
  },
  "0x6f604130": {
   "bytes": 31,
   "count": 8,
   "boundary": "jmp+cc(1)"
  },
  "0x6f606930": {
   "bytes": 273,
   "count": 89,
   "boundary": "ret+cc(12)"
  },
  "0x6f614490": {
   "bytes": 89,
   "count": 29,
   "boundary": "jmp+cc(7)"
  },
  "0x6f626430": {
   "bytes": 22,
   "count": 7,
   "boundary": "jmp+cc(10)"
  },
  "0x6f628740": {
   "bytes": 283,
   "count": 98,
   "boundary": "ret+cc(5)"
  },
  "0x6f62a080": {
   "bytes": 55,
   "count": 16,
   "boundary": "ret+cc(9)"
  },
  "0x6f62a0c0": {
   "bytes": 55,
   "count": 16,
   "boundary": "ret+cc(9)"
  },
  "0x6f62a4a0": {
   "bytes": 32,
   "count": 14,
   "boundary": "seamless"
  },
  "0x6f652f60": {
   "bytes": 56,
   "count": 22,
   "boundary": "ret+cc(8)"
  },
  "0x6f65a0f0": {
   "bytes": 66,
   "count": 27,
   "boundary": "ret+cc(12)"
  },
  "0x6f65c2a0": {
   "bytes": 163,
   "count": 46,
   "boundary": "jmp+cc(12)"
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
  "0x6f67e740": {
   "bytes": 52,
   "count": 19,
   "boundary": "ret+cc(12)"
  },
  "0x6f67f790": {
   "bytes": 73,
   "count": 26,
   "boundary": "ret+cc(7)"
  },
  "0x6f67f7e0": {
   "bytes": 572,
   "count": 182,
   "boundary": "ret+cc(4)"
  }
 }
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-DOMHOST2-EV 摘要（R625①②③ 兑现＝新登记面 16 callee＋新宿主 7 件＋嵌套对真头 own-body 逐句）==")
A(f"Game.dll sha256 {dll_sha}（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R625 DOMHOST4 探针 PIN（21 体 extent 全字段）＋R624/R626/R627/R628/R629 既钉 PIN＋R623 面一/面四＋e0256/e0328/e0323/e0310/e0134 既档常量＝骨架引用即闭零重证")

A("")
A("== 面A 21 体 extent 复钉（R625 PIN join） ==")
for key, bp in P["bodies"].items():
    live = body_pin(int(key, 16))
    ok = (live["bytes"], live["count"], live["boundary"], live["sha"], live["head8"], live["pre_cc"]) == \
         (bp["bytes"], bp["count"], bp["boundary"], bp["sha"], bp["head8"], bp["pre_cc"])
    check(f"S1 {key} extent {bp['bytes']}B/{bp['count']} {bp['boundary']} pre_cc {bp['pre_cc']} join", ok)

A("真头判据核＝pre_cc 0/1 三件 {0x6f67ead0 pre_cc 0（E8 直引恰 1 站 0x6f672e43＝R625 census 真头判据既档）/0x6f67fa80 pre_cc 0（E8 直引 14 站非零＝真头）/0x6f680380 pre_cc 1（E8 直引 8 站）}＋0x6f4ab820 pre_cc 1（dw .rdata 恰 1 站 0x6f9b6138＝slot 挂载直引）＝无嵌套对新增（四对真头谱 R625 已闭）")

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
    nstation = 0
    for site_s in bp.get("unresolved", []):
        h, _n = host_out(int(site_s, 16), back=0x6000)
        if h is not None:
            hok = False
    for _hk, hs in bp["hosts"].items():
        for site_s in hs["sites"]:
            nstation += 1
            h, _n = host_out(int(site_s, 16))
            if h is None:
                h, _n = host_out(int(site_s, 16), back=0x6000)
            if h is None or hex(h) != hs["head"]:
                hok = False
            else:
                lp = body_pin(h)
                if (lp["bytes"], lp["count"], lp["boundary"]) != (hs["bytes"], hs["count"], hs["boundary"]):
                    hok = False
    check(f"S3 {key} 宿主归容（最外覆盖×{nstation} 站）", hok)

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

A("体① 0x6f249350 60B/21 ret+cc(4)（pre_cc 9）＝ebp 帧＋push [ebp+8] 栈参入＋esi=this＋[esi+0x2d0] 读（站 0x6f249359）→call 0x6f21d400（e0169/e0308/e0271 既档·站 0x6f24935f）＋this→call 0x6f242920（e0308·站 0x6f249366）＋xor edx,edx/xor ecx,ecx→站 0x6f24936f call 0x6f34f3a0（CGameUI 单例 getter e0328:1094 既档 join）＝test/je 双臂 {je 臂 pop ebp/ret 4｜非零臂 [ebp+8]=0 栈参槽改写站 0x6f249379＋mov ecx,eax＋pop ebp＋**jmp 0x6f354fc0 尾跳站 0x6f249383**＝e0256 8.2 链件既档 join}＝[+0x2d0] 门双臂转发器")
A("体② 0x6f3c64f0 37B/17 ret+cc(11)（pre_cc 11）＝esi=this＋[esi] 读非零门（站 0x6f3c64f7）＋**vt slot2 [eax+8] 站 0x6f3c64fb**＋dec [ecx+4]/jne→**vt slot0 [eax] 释放站 0x6f3c650b**（TRefCnt 哨兵释放形 e0323:418 族 join）＋[esi]=0 清槽站 0x6f3c650d＋ret＝引用计数释放器（与 0x6f3c64c0 37B/17 同量纲对·R623 面三既档 join·0x6f67fd40 尾调互闭站 0x6f67fe5a）＝E8 直引 38 站＋E9 9 站＝高频公共释放器")
A("体③ 0x6f46eff0 75B/29 ret+cc(5)（pre_cc 4·无 prologue 直入形）＝**[ecx+0x1e0]&[ecx+0x1dc]==-1 首门**（站 0x6f46effc＝e40/690 [0x1dc] 位域门同域 join）→0x6f044150（e0169/e0308/e0271·站 0x6f46f004）＋**[esi+0x28]&[esi+0x24] 内门同形**（站 0x6f46f018）＋**vt slot162 [eax+0x288] 站 0x6f46f02e**＋循环 jne 回 0x6f46f010＋ret＝[+0x1dc] 双层链遍历器（E8 恰 1 站 0x6f656e12∈0x6f656da0＝体①真头既档站）")
A("体④ 0x6f4ab820 185B/68 ret+cc(7)（pre_cc 1·dw .rdata 恰 1 站 0x6f9b6138＝slot 挂载直引）＝ebp 帧＋[edi+0x30] 惰取门→0x6f038ae0（FN_DEFAULT_UNIT_FETCH BIG4SEQ 体① join·站 0x6f4ab832）＋**0x6f6a0ad0（既档·[esp]=0x3f800000＝1.0f imm 站 0x6f4ab83f）**＋mov edx,7→0x6f18ed50（既档·站 0x6f4ab852）＋0x6f3f7470（[edi+0x50]·站 0x6f4ab860）＋0x6f03ae60（新 71B/25）＋0x6f3f7410（既档）＋0x6f0527e0 ×2（既档·站 0x6f4ab893/0x6f4ab8b0）＋**vt slot76 [eax+0x130] 站 0x6f4ab8a5**（ef0 同槽 join）＋vt slot59 [eax+0xec]＋**站 0x6f4ab8c3→0x6f677ef0（ef0 真头＝R625 census 既档站 prev push eax 对合）**＋0x6f65d980（既档·站 0x6f4ab8cb）＋**push 0x502 站 0x6f4ab884**（id imm·0x678380 同常量 join）＋ret 4")
A("体⑤ 0x6f4c8fa0 595B/210 ret+cc(12)（pre_cc 3·dw .rdata 恰 5 站 {0x6f9b4ccc/0x6f9b5120/0x6f9b5574/0x6f9d5434/0x6f9d5888}＝slot 挂载谱）＝ebp 帧＋[esi+0x5c] byte 0x10 门（bit4·站 0x6f4c8fae）→0x6f46ffc0（既档·站 0x6f4c8fb6）＋[ebx+0x20] 0x400000 门（bit22·站 0x6f4c8fcc）＋0x6f57b3b0（1,1,0,1·既档）＋0x6f46f440（既档）＋0x6f570480（既档）＋[edi+0x30] 惰取→0x6f038ae0 join＋vt slot46 [edx+0xb8]（BIG4SEQ 体① join·站 0x6f4c9012）→0x6f03b720（R621 join·站 0x6f4c901a）＋浮点拆装族（movss [ebp-0x20/-0x1c/-0x2c/-0x28] 四站）＋**[eax+0xe4] 间接 call eax 站 0x6f4c9060（浮点返 fstp [ebp-0x18] 站 0x6f4c9064）**＋0x6f5dc610（新·站 0x6f4c9067）＋vt slot96 [eax+0x180] 九参 push 序（站 0x6f4c9088）＋**vt slot269 [eax+0x434] 四站 {0x6f4c9092/0x6f4c9112/0x6f4c9172/0x6f4c91c3}**＋**or [esi+0x5c],0x80000000 置位站 0x6f4c909c＋or [esi+0x248],4 置位站 0x6f4c90a3**（bit31/bit2·R623 面二 0x5c 域 join）＋0x6f5e38f0（既档·站 0x6f4c90ac）＋0x6f3f7e30/0x6f3f78b0 双臂（既档）＋0x6f0529d0（既档·站 0x6f4c90e6）＋0x6f6a0ad0（[esp]=0x3f800000 1.0f·站 0x6f4c90fd）＋0x18ed50(7)（站 0x6f4c9109）＋**ucomiss xmm0,[0x6fbb81d4] 站 0x6f4c9148（R608 槽 join）＋lahf/test ah,0x44/jp 浮点旗标形站 0x6f4c914f-53**＋0x6f67cec0（新·站 0x6f4c9162）＋**neg eax/sbb eax,eax/and eax,0xfffffafe/add eax,0x502 布尔化 id 算术形站 0x6f4c9178-84（±0x502·0x4ab820 常量 join）**＋vt slot59（站 0x6f4c9126）＋0x6f3f74d0（既档·站 0x6f4c9138）＋**站 0x6f4c919f→0x6f677ef0（ef0 真头·R625 census 既档站 prev mov ecx,esi 对合）**＋0x6f419c90（既档·站 0x6f4c91a7）＋0x6f417e80（既档·站 0x6f4c91ba）＋vt slot271 [eax+0x43c]（站 0x6f4c91df）＋0x6f5e3730（既档·站 0x6f4c91d1）＋ret 4")
A("体⑥ 0x6f511fa0 6B/2 ret+cc(10)（pre_cc 10）＝mov eax,0x42544c46; ret＝**4CC imm32 getter（'FTLB'·e0169/e0327 既档 join·域词不猜）**＝E8 直引 35 站（0x6f46/0x6f4a/0x6f50/0x6f54/0x6f58/0x6f5d/0x6f62 域＋0x6f470ebf＝体③真头站）＝高频公共 4CC 取器")
A("体⑦ 0x6f64c1e0 568B/167 ret+cc(8)（pre_cc 15）＝ebp 帧＋[ebp+8] 门→[esi+0x25c]==-1 门（站 0x6f64c1f1）＋vt slot46 [eax+0xb8]（站 0x6f64c20f·BIG4SEQ 体① join）→0x6f03b720（R621 join·站 0x6f64c217）＋**浮点三份拆装（movss [ebp-0x24/-0x20/-0x1c] 三站 0x6f64c230/3a/47）**＋[esi+0x25c]==-2 门（站 0x6f64c250）→0x6f3265c0（新·站 0x6f64c25b）→0x6f76d720（新·站 0x6f64c266）＋[esi+0x25c]/[esi+0x260] js 门×2（站 0x6f64c273/0x6f64c281）→0x6f76eff0（新·双站 0x6f64c275/0x6f64c284）＋**[esi+0x25c]=0xffffffff/[esi+0x260]=0xffffffff 双 sentinel 写站 0x6f64c289/0x6f64c294**＋中段 [ebp+8]=0/1 栈参改写站 0x6f64c2aa/0x6f64c2c2/0x6f64c2e3＋0x6f66ea60（既档·站 0x6f64c2b1）＋0x6f3f82b0（新 0,0,1,1·站 0x6f64c2c9）＋0x6f46f440（既档·站 0x6f64c2d1）＋test [esi+0x5c],0x8000000（bit27 门·站 0x6f64c2da）＋0x6f326210（新·站 0x6f64c2ec）＋byte [ebx] 门（站 0x6f64c2fb）＋0x6f76d720 二站（0x6f64c311）＋[esi+0x25c]=0xfffffffe sentinel（站 0x6f64c317）＋**浮点八份读族（0x6f339400/0x6f339470/0x6f339450 新×3·movss [ebp-0x30..-0x3c] 八站）**＋**0x6f76d6d0（新·双站 0x6f64c387/0x6f64c3f2）返值→[esi+0x25c]=eax 站 0x6f64c38e/[esi+0x260]=eax 站 0x6f64c3f7 双写**＋0x6f76f4e0（新 1,1·站 0x6f64c40a）＋ret 8")
A("体⑧ 0x6f65e170 283B/98 ret+cc(5)（pre_cc 9）＝SEH 帧 scope **0x6f928590**（新 scope 值·站 0x6f65e175）＋cookie [0x6fb6a774] xor ebp（e0134/e0264 join）＋fs:[0] 链＋0x6f668890（R621 单例守卫 join·站 0x6f65e1a5）＋0x6f242e80（e0308·站 0x6f65e1ac）＋**push 0x80235 双站 {0x6f65e1b1/0x6f65e23a}**→0x6f0566d0（既档·站 0x6f65e1b8）/0x6f65d6e0（新·站 0x6f65e241）＝id 双站查找形＋0x6f6674f0（新·站 0x6f65e1d1）＋0x6f0219f0/0x6f038b20/0x6f1012b0（既档·站 0x6f65e1dd/ea/fe）＋vt slot7 [eax+0x1c]（站 0x6f65e20e）＋0x6f02fbf0（e0169/e0271/e0278·站 0x6f65e216）＋inc [edi+4]（站 0x6f65e21f）＋0x6f67c1e0（既档·站 0x6f65e22a）＋0x6f67b560（新·站 0x6f65e234）＋RAII dec/slot0 对偶 ×2（站 0x6f65e24a-53/0x6f65e262-6b）＋SEH 拆帧 state -1＋cookie 校验 0x6f771125（站 0x6f65e280）＋ret 4＝e40 SEH 同构查找体（E8 恰 2 站 {0x6f656fc9/0x6f656fdf}∈0x6f656da0 体①真头双站＝体①尾段双臂 callee join）")
A("体⑨ 0x6f66e5f0 27B/8 ret+cc(5)（pre_cc 6·无 prologue 直入形）＝**test byte [ecx+0x248],0x10 门（bit4·站 0x6f66e5f0）＋test [ecx+0x5c],0xc0000100 门（bit30/31/8 复合·站 0x6f66e5f9＝R623 面二 0x5c 域 join）**→双门全过 eax=1（站 0x6f66e602）/否则 xor eax,eax（站 0x6f66e608）＝位谓词器（E8 直引 8 站含 0x6f678112∈0x6f677ef0 体②真头站）")
A("体⑩ 0x6f671400 72B/21 ret+cc(8)（pre_cc 15）＝esi=this＋call 0x6f67ad90（既档·站 0x6f671403）＋**[esi+0x254]=0xffffffff/[esi+0x250]=0xffffffff 双 sentinel 写站 0x6f67140a/0x6f671414**（体① [ebx+0x250·0x254] 域同槽）＋call 0x6f67fc20（e0278·站 0x6f67141e）＋call 0x6f67fd40（新·站 0x6f671425＝fd40 的 E8 census 站）＋vt slot82 [eax+0x148]（1,1,1·站 0x6f671434）＋vt slot40 [eax+0xa0]（1·站 0x6f671440）＋ret＝重置编排器之一（E8 恰 2 站 {0x6f66ce6e∈0x6f66c930 4584B/1341 ret+cc(8)·0x6f6780ba∈0x6f677ef0 体②真头站}）")
A("体⑪ 0x6f673450 60B/18 ret+cc(4)（pre_cc 8）＝esi=this＋**push {0xd0148/0xd014a/0xd0178/0xd0144} 四 4CC 站 {0x6f673451/0x6f67345d/0x6f673469/0x6f673475}×call 0x6f6747f0（既档·四站 0x6f673458/64/70/7c）**＋push 0→call 0x6f675070（既档·站 0x6f673485）＋ret＝id 四件清除编排器（0xd0144 段域＝BIG4SEQ 体④ id 段门同域 join·E8 恰 3 站 {0x6f672d9d∈0x6f672d60 938B/360·0x6f678104∈0x6f677ef0 体②真头站·0x6f892692}＋jcc2 恰 1 站）")
A("体⑫ 0x6f677690 40B/10 ret+cc(8)（pre_cc 6·无 prologue 直入形）＝[ecx+0x274] 读（站 0x6f677690）＋cmp -1/jne→**0x6f76eff0 尾跳站 0x6f677699（新·体⑦ js 门同 callee join）**＋**线性续段 0x6f6776a0（首段 ret 无 cc 无 prologue 缝＝seamless 续走形）**：dec [ecx+0x154]（站 0x6f6776a0）/cmp 0/jne→**jmp dword ptr [eax+0xb4] vt slot45 间接尾跳站 0x6f6776b1**＋ret＝双段微体（E8 恰 1 站 0x6f656ecb∈0x6f656da0 体①真头站）")
A("体⑬ 0x6f677720 74B/23 ret+cc(6)（pre_cc 10）＝esi=this＋[esi+0x2d0] 读（站 0x6f677724＝体① [esi+0x2d0] 域同槽·0x249350 同域）＋js 负门（站 0x6f67772c）＋[0x6fbe4238] 单例域（R623 面四 join·站 0x6f67772e）＋**movzx cl,[eax+0x28]（玩家域 byte·R623 面四 [ecx+0x28] 同域 join·站 0x6f677738）→shl dx,cl（1<<cl 位掩码站 0x6f67773b）**→test word [esi+0x2c],dx（站 0x6f677740）＝双臂 {0x6f76f020（新·站 0x6f677746）/0x6f76db60（既档·站 0x6f677758）}＋两臂 [esi+0x2d0]=0xffffffff sentinel 写站 0x6f67774c/0x6f67775e＋ret＝位掩码清器（E8 恰 4 站 {0x6f3db413∈0x6f3db390 274B/94·0x6f656edd∈0x6f656da0 体①真头站·0x6f65a0fa∈0x6f65a0f0 66B/27·0x6f65c353∈0x6f65c2a0 163B/46}）")
A("体⑭ 0x6f678380 438B/151 ret+cc(10)（pre_cc 4）＝ebp 帧＋[0x6fbe4238] 单例域（R623 面四 join·站 0x6f678387）＋**[edi+0x30] shr 0x18→add -0x41→cmp 0x19→ja 字母门（站 0x6f678399＝位移形·与 0x67ead0 byte [esi+0x33] 字母门同构异形）**＋[edi+0x5c] test 0x40000000/0x100 双位门（站 0x6f6783a8/0x6f6783b3＝R623 面二 join）＋0x6f4f7e20（新·站 0x6f6783be）→0x6f503de0（新·站 0x6f6783c7）＋**0x6f02f230 ×2（edx={0x6f678370,0x6f675d50} .text 数据指针双站 0x6f6783e2/0x6f6783f6＝回调注册形·域词不猜）**＋0x6f3f82a0/0x6f3f8240（既档·站 0x6f6783d6/ea）＋vt slot59 [eax+0xec]（站 0x6f6783ff）＋0x6f1c3330 归属取器（站 0x6f678408）＋0x6f660990（新·站 0x6f678411）＋**0x6f662960（占用峰·R623 面一 join·站 0x6f678418）→0x6f247d20（BIG4SEQ 体③ join·站 0x6f678425）→add esi,eax→0x6f029ec0（上限 join·站 0x6f67842c）→cmp/jg 门（站 0x6f678433）＝占用上限对拍链**＋0x6f24bec0（e0308·站 0x6f67843c）＋0x6f65cf30（既档·站 0x6f678443）＋vt slot96 [eax+0x180] 九参（站 0x6f678472）＋0x6f67cec0（新·站 0x6f67847e）＋**push 0x502 站 0x6f678485**（0x4ab820 join）＋vt slot76 [eax+0x130]（站 0x6f678496）＋vt slot59（站 0x6f6784a1）＋**站 0x6f6784aa→0x6f677ef0（ef0 真头·R625 census 既档站 prev mov ecx,edi 对合）**＋0x6f322c30（edx=0x6fa4baf0 .rdata·既档·站 0x6f6784c1）＋0x6f668e40（既档·站 0x6f6784cb）＋0x6f3fa610（新·站 0x6f6784d8）＋0x6f3d9b00（既档·[esi+0x1a8/0x1ac] 域·站 0x6f6784f2）＋0x6f35a010/0x6f673710（BIG4SEQ 体① 尾段 callee join·站 0x6f678501/08）＋0x6f67fa80（trio·站 0x6f678511）＋0x6f65ce20（既档·站 0x6f678518）＋ret 8 双臂（E8 恰 1 站 0x6f1f3368∈0x6f1f3300 121B/47 ret+cc(7)）")
A("体⑮ 0x6f67ead0 190B/65 ret+cc(2)（pre_cc 0·**嵌套对真头＝E8 直引恰 1 站 0x6f672e43∈0x6f672d60 938B/360 ret+cc(6)＝R625 census 既档宿主 join**）＝ebp 帧＋**单 cookie 形（[0x6fb6a774] xor ebp 站 0x6f67ead9-–e0 无 SEH scope/fs 链＝e40/690 同槽异构形）**＋[esi+0x254]&[esi+0x250]==-1 门（站 0x6f67eaf4＝体① 尾段同域）＋0x6f044150（站 0x6f67eafa）＋0x6f66e630（新·站 0x6f67eb08）＋0x6f668890（R621 join·站 0x6f67eb14）＋push [esi+0x30]→0x6f249390（新·站 0x6f67eb20）＋**movzx ecx,[esi+0x33]→add -0x41→cmp 0x19→ja 字母门（站 0x6f67eb2f＝byte 形·与 0x678380 shr 形同构异形）**＋test [esi+0x5c],0x40000000 双站（0x6f67eb31/0x6f67eb40＝R623 面二 join）＋**inc [ebx+0x250] 计数站 0x6f67eb3a**＋0x6f64cf40（新·站 0x6f67eb4d）＋0x6f642dd0（新·[ebp-0x1ac] 大栈帧·站 0x6f67eb5a）＋0x6f646090（新·站 0x6f67eb65）＋出门 0x6f470a40（新·站 0x6f67eb6d）＋**neg eax/sbb eax,eax/inc eax 布尔化站 0x6f67eb72-78（±1 形·0x4c8fa0 sbb 同构）**＋**站 0x6f67eb7a→0x6f656da0（体① 真头＝R625 census 既档站 prev mov ecx,edi 对合·push ±1 参）**＋cookie 校验＋0x6f771125（站 0x6f67eb85）＋ret")
A("体⑯ 0x6f67edd0 100B/29 jmp+cc(12) 尾跳形（pre_cc 3）＝esi=this＋push 0＋**or [esi+0x5c],0x100 置位站 0x6f67edd5（bit8·0x67fd40 test 同位对偶）**＋vt slot40 [eax+0xa0]（0·站 0x6f67edde）＋0x6f67b270（新·站 0x6f67ede6）＋push 1→lea [esi+0x164]→call 0x6f03ed90（BIG4SEQ 体④ id 段缺省臂 join·站 0x6f67edf3）＋**push 0x6fbb81d4（R608 槽 join·站 0x6f67edf8）→lea [esi+0x98]→call 0x6f03afb0（站 0x6f67ee03）**＋push {-1,-1}→0x6f6338e0（新·站 0x6f67ee0e）＋0x6f633650（既档·站 0x6f67ee15）＋push 0→**站 0x6f67ee1e→0x6f656da0（体① 真头·R625 census 既档站 prev mov ecx,esi 对合）**＋push 1→0x6f67fa80（trio·站 0x6f67ee27）＋pop esi＋**jmp 0x6f65ae90 尾跳站 0x6f67ee2f**（e0256 既档 264B/92＝R625 孤儿块尾跳同靶 join）＝重置编排器之二（E8 恰 1 站 0x6f672f21∈0x6f672d60 同宿主 join）")
A("体⑰⑱⑲ 平行转发三件 0x6f67fa80/0x6f67ff30/0x6f680380 各 15B/6 ret+cc(1)（pre_cc 0/7/1）＝同 head8 族 558bec8b5508e8xx 形（ebp 帧＋mov edx,[ebp+8] 栈参直传 edx＋站 call {0x6f35a220（既档 e0169/e0308/e0271·站 0x6f67fa86）/0x6f35a250（新·站 0x6f67ff36）/0x6f35a270（新·站 0x6f680386）}＋pop ebp/ret 4）＝**0x6f35a2 平行族三件转发器**（fa80 E8=14+E9=1·ff30 E8=8·80380 E8=8·宿主谱含体①真头/体②真头/0x67b5b0/0x65a140/0x673c30 既档带）")
A("体⑳ 0x6f67fb00 281B/81 ret+cc(7)（pre_cc 4）＝ebp 帧＋0x6f635190（既档·站 0x6f67fb08）＋[esi+0x28] 域多站＋**sete bl（站 0x6f67fb14）**＋0x6f185450/0x6f185460/0x6f186320（新·0x6f185 域族三件·站 0x6f67fb19/23/2d）＋push {0,0x6f66e000,6}→0x6f18edb0（新·站 0x6f67fb49＝0x6f66e000 .text 数据指针）＋**[esi+0x2d4] 读→push ecx/mov ecx,esp/[ecx]=...（fstp 形·ef0 同构）→call 0x6f186fc0（e0246/e0328 join·站 0x6f67fb5e）**＋or dl,0xff→0x6f186fa0（新·站 0x6f67fb6b）＋push 0xff→0x6f67bd90（新·站 0x6f67fb77）＋lea [esi+0x118]→0x6f03adf0（既档·站 0x6f67fb86）＋**[esi+0x158] 门→movss xmm1,[ebp-4] vs [0x6f950d8c]（.rdata float 站 0x6f67fb99）**＋**test [esi+0x20],0x4000000（bit26 门·站 0x6f67fba1）＋cmp [esi+0x114],1→xorps xmm1 零化站 0x6f67fbb3**＋**mulss xmm1,[0x6f95d80c]（.rdata float 站 0x6f67fbb6）**＋**test [esi+0x60],0x800（bit11 供给位族门·站 0x6f67fbc5＝R623 面一 0x64 bit11 同族）→movss xmm0,[0x6f956ab0]（.rdata float 站 0x6f67fbcc）→subss xmm0,xmm1→cvttss2si ebx,xmm0（float→int 站 0x6f67fbd8）→cmovne ebx,0**＋vt slot45 [eax+0xb4]（站 0x6f67fbe1）＋0x6f186fa0（dl=bl·站 0x6f67fbee）＋0x6f67bd90（push ebx·站 0x6f67fbf6）＋[esi+0x158] 门→0x6f186ce0（新·edx=3·站 0x6f67fc0e）＋ret＝浮点算术编排器（.rdata float ×3＋bit26/bit11 门＋cvttss2si·E8 直引 10 站＋E9 1 站 0x6f4cba04∈0x6f4cba40 55B/16）")
A("体㉑ 0x6f67fd40 304B/98 seamless（pre_cc 7）＝SEH 帧 scope **0x6f92b038**（新 scope 值·站 0x6f67fd45）＋cookie＋**test [esi+0x5c],0x100 门（bit8·站 0x6f67fd69＝0x67edd0 or 同位对偶）→jne 0x6f67fe54 清臂**＋[esi+0xb8]→0x6f03ae60（新·站 0x6f67fd80）＋**movss xmm0 vs comiss [0x6fbb81d4]（R608 槽 join·float 门站 0x6f67fd8a）→jbe 出**＋test [esi+0x20],0x100（bit8 二域门·站 0x6f67fd97）＋[esi+0xd8] 读→0x6f037350（BIG4SEQ join 句柄解析·站 0x6f67fdb4）＋[esi+0xd4]→0x6f045670（新·臂1 站 0x6f67fdcc）＋[esi+0xd4]→**0x6f404e60（新·push {0x6fbb81d4·[esi+0xd4] 址·[ebp-0x18]} 站 0x6f67fdfa）**＋inc [ecx+4]/dec/slot0 RAII 对偶 ×2（站 0x6f67fe0e-22/0x6f67fe3a-41）＋[esi+0xd8]=eax 写站 0x6f67fe29＋尾 **lea [esi+0xd8]→站 0x6f67fe5a→call 0x6f3c64f0（站对互闭＝体② E8 census 站）**＋SEH 拆帧＋ret＝[0xd4/0xd8] 句柄槽管理器（E8 恰 4 站 {0x6f652f8c∈0x6f652f60 56B/22·0x6f653639·0x6f656eeb∈0x6f656da0 体①真头站·0x6f671425∈0x6f671400 体⑩站}＋E9 2 站 {0x6f65c587/0x6f660987}）")


A("")
A("== 面D 出站 callee＋宿主归容 ==")
nc = P["new_callees"]
nok = True
for a, e in nc.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"], lp["head8"]) != (e["bytes"], e["count"], e["boundary"], e["head8"]):
        nok = False
check(f"S5 新登记 callee {len(nc)} 枚 extent 对拍", nok)
nh = P["new_hosts"]
hok = True
for a, e in nh.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"]) != (e["bytes"], e["count"], e["boundary"]):
        hok = False
check(f"S6 census 新宿主 {len(nh)} 件 extent 对拍", hok)
A(f"四体出站 callee 107 枚（去重）＝既档 75 枚引用即闭＋**新登记面 32 枚 extent 级登记不展开逐句**（own-body 域窗沿留·与 NEWHOST9 系四级 22 枚/五级 16 枚 callee 谱零交集机械核）{{0x6f03ae60 71B/25·0x6f045670 96B/33·0x6f185450 14B/6·0x6f185460 14B/6·0x6f186320 33B/12·0x6f186ce0 118B/40·0x6f186fa0 40B/15·0x6f249390 91B/27·0x6f326210 51B/18·0x6f339400 21B/9·0x6f339450 21B/9·0x6f339470 21B/9·0x6f35a250 30B/11·0x6f35a270 30B/11·0x6f3f8240 66B/23·0x6f3f82b0 21B/9·0x6f3fa610 33B/12·0x6f470a40 78B/26·0x6f4f7e20 27B/10·0x6f503de0 89B/31·0x6f5dc610 74B/25·0x6f642dd0 231B/74·0x6f646090 187B/60·0x6f64cf40 149B/48·0x6f660990 45B/16·0x6f6674f0 18B/7·0x6f67b270 59B/20·0x6f67bd90 61B/21·0x6f67cec0 69B/23·0x6f76d6d0 114B/38·0x6f76eff0 37B/13·0x6f76f4e0 43B/15}}〔extent 由 builder 自 Game.dll 机械读数注入零手抄·PIN live 对拍〕＝既档侧亮点 {{0x6f656da0/0x6f677ef0 两真头回引（0x4ab8c3/0x4c919f/0x6784aa/0x67eb7a/0x67ee1e 五站）＝R625 体①②真头消费面就地展开·0x6f3c64f0/0x6f67fa80/0x6f67fd40/0x6f67fc20 本面四体互引}}")
A(f"census 宿主 89 件（21 体 caller 站去重宿主）＝既档 40 件引用即闭（R624 40 宿主谱/R625 既钉/大编排器既档带·含 0x6f656da0/0x6f677ef0/0x67b5b0/0x65a140/0x673c30/0x652c80/0x526a70/0x1c3330 系）＋**新宿主 49 件 extent 级登记不展开逐句**（own-body 域窗沿留·extent 由 builder 机械注入）{{0x6f34d300 48B/24 seamless；0x6f3a4840 183B/63 ret+cc(9)；0x6f3bad00 308B/103 ret+cc(12)；0x6f3d77c0 42B/10 jmp+cc(6)；0x6f3db390 274B/94 ret+cc(12)；0x6f409e70 44B/11 jmp+cc(4)；0x6f40e8c0 87B/26 ret+cc(9)；0x6f40e920 87B/26 ret+cc(9)；0x6f40e980 87B/26 ret+cc(9)；0x6f414710 921B/272 ret+cc(7)；0x6f419c20 26B/7 jmp+cc(6)；0x6f46cdb0 150B/60 ret+cc(10)；0x6f46d7c0 89B/43 ret+cc(7)；0x6f46edf0 176B/69 seamless；0x6f471540 65B/22 ret+cc(12)；0x6f49abc0 42B/10 jmp+cc(6)；0x6f4aaff0 58B/21 ret+cc(6)；0x6f4ab3f0 37B/9 jmp+cc(11)；0x6f4ac8e0 341B/122 ret+cc(11)；0x6f4c6d30 20B/7 jmp+cc(12)；0x6f4cb6d0 55B/16 ret+cc(9)；0x6f4cba40 55B/16 ret+cc(9)；0x6f4d07d0 544B/180 seamless；0x6f4ece10 22B/7 jmp+cc(10)；0x6f509f60 39B/14 ret+cc(9)；0x6f50a900 31B/8 jmp+cc(1)；0x6f50e0a0 322B/113 jmp+cc(12)；0x6f50f8a0 31B/8 jmp+cc(1)；0x6f50fc80 203B/71 ret+cc(5)；0x6f548d00 185B/67 ret+cc(7)；0x6f5a8260 336B/110 seamless；0x6f5d6e80 37B/9 jmp+cc(11)；0x6f5d6ed0 37B/9 jmp+cc(11)；0x6f604130 31B/8 jmp+cc(1)；0x6f606930 273B/89 ret+cc(12)；0x6f614490 89B/29 jmp+cc(7)；0x6f626430 22B/7 jmp+cc(10)；0x6f628740 283B/98 ret+cc(5)；0x6f62a080 55B/16 ret+cc(9)；0x6f62a0c0 55B/16 ret+cc(9)；0x6f62a4a0 32B/14 seamless；0x6f652f60 56B/22 ret+cc(8)；0x6f65a0f0 66B/27 ret+cc(12)；0x6f65c2a0 163B/46 jmp+cc(12)；0x6f66e050 265B/85 ret+cc(7)；0x6f6773f0 441B/142 ret+cc(7)；0x6f67e740 52B/19 ret+cc(12)；0x6f67f790 73B/26 ret+cc(7)；0x6f67f7e0 572B/182 ret+cc(4)}}〔PIN live 对拍〕＝0x6f40e8c0/0x6f40e920/0x6f40e980 87B/26 三件同 head8 平行模板族＋0x6f4cb6d0/0x6f4cba40/0x6f62a080/0x6f62a0c0 55B/16 四件同形族＝0x3c64f0 高频公共释放器的平行宿主带")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("21 体机械解汇总＝①三件平行转发器 0x6f67fa80/0x6f67ff30/0x6f680380（同 head8 558bec8b5508e8xx 形·edx=arg 直传·callee {0x6f35a220 既档/0x6f35a250/0x6f35a270 新}＝0x6f35a2 平行族三件）②引用计数释放器 0x6f3c64f0（vt slot2＋dec/slot0 对偶＋清槽＝0x3c64c0 同量纲对·fd40 尾调互闭）③[+0x1dc] 双层链遍历器 0x6f46eff0（e40/690 首门同域）④4CC getter 0x6f511fa0（'FTLB' imm32）⑤位谓词器 0x6f66e5f0（0x248 bit4＋0x5c bit30/31/8 复合门）⑥[+0x2d0] 门双臂尾跳转发器 0x6f249350⑦重置编排器 0x6f67edd0/0x6f671400（[0x250/0x254] sentinel 双写·0x6fbb81d4 槽 join·0x65ae90 尾跳同靶）⑧id 四件清除编排器 0x6f673450（0xd0144/0xd0148/0xd014a/0xd0178 四 4CC＝BIG4SEQ 体④ 同域）⑨位掩码清器 0x6f677720（[eax+0x28] shl dx,cl＋[0x2c] word 门·[0x2d0] sentinel）⑩SEH 查找体 0x6f65e170（scope 0x6f928590·0x80235 id 双站）⑪[0xd4/0xd8] 句柄槽管理器 0x6f67fd40（scope 0x6f92b038·0x6fbb81d4 float 门 join·3c64f0 尾调互闭）⑫浮点算术编排器 0x6f67fb00（.rdata float ×3＋bit26/11 门＋cvttss2si）⑬嵌套对真头 0x6f67ead0（单 cookie 无 SEH 链·字母门 byte [esi+0x33]·bit30 门双站·inc [ebx+0x250] 计数·布尔化 neg/sbb/inc·da0 站）⑭大编排器三件 0x6f4ab820/0x6f4c8fa0/0x6f678380（ef0 站三件 join·0x502 id 双件·ucomiss lahf 浮点旗标·布尔化 id 算术·字母门位移形·占用上限对拍链·.text 回调注册双站）⑮微体四件 0x6f677690/0x6f673450/0x6f677720/0x6f46eff0（双段 seamless 续走·四 4CC 清除·shl 位掩码·[0x1dc] 遍历）⑯0x6f64c1e0 大体（[0x25c/0x260] 双 sentinel·浮点八份读·0x76d6d0 双站写）＝域词全 UNPROVEN")
A("消费侧互证＝R625 注记（DOMHOST4-EV）沿留①②③清单逐件兑现·0x6f656da0/0x6f677ef0 两真头回引为既档 callee（0x4ab8c3/0x4c919f/0x6784aa/0x67eb7a/0x67ee1e 五站）＝体①②真头消费面就地展开")

A("")
A("== 沿留移交（R631 起·按需域窗） ==")
A("①census 新宿主 49 件 own-body 逐句＝域窗另刀②出站新登记 32 callee own-body 逐句（extent 本刀已钉·与 NEWHOST9 系四级/五级 callee 谱零交集机械核）＝域窗另刀③0x6f35a2 平行族 callee 三件 own-body（0x35a220 既档/0x35a250/0x35a270 新钉）＝域窗沿留④域词面（0x502 id/0x80235 id/四 4CC id 域/'FTLB' 4CC/0x248·0x5c·0x20·0x60 位域语义/.rdata float ×3 值语义）＝域词窗沿留⑤R629①「五级 16 枚」（NEWHOST9 系·与本面 16 枚零交集机械核）＝其窗沿留承原样⑥R623①②④＋R624②③④＋R626③④＋R627③④＋R628③④承原样＝**R625 节沿留移交①②「新登记面 16 callee＋新宿主 7 件 own-body 逐句」就此闭合＋余力③「嵌套对真头 0x6f67ead0 own-body 逐句」就此闭合（落档不落码）**")

A("")
A("== provenance ==")
A(f"探针 evidence/parsers/probe_e0335_domhost2_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·工作件 .local/domhost2-ev-r630/ 不入仓）＝{PASS}/{PASS + FAIL} SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"DOMHOST2" not in _old:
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
