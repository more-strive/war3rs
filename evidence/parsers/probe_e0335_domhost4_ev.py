# -*- coding: utf-8 -*-
"""BATTLE-DOMHOST4-EV 探针：R623 节沿留移交③兑现＝新归容宿主四件 own-body 逐句（R625·零桥 capstone＋PE 直读·零新 REA job）。
面A 四体 extent 复钉＝DOMAINW 子界 da4/ef4 PIN join＋勘正真头 da0/ef0（嵌套对 census 直引判据·R281 ba50/bae0 同谱反向）＋e40/690 既钉 join 零漂移
面B census 三通道＋jcc/rel 第二通道＋宿主归容谱（10 站·最外覆盖语义承 NEWHOST9 R624 落档约定）＋嵌套对第二例（ead0/4a20）定谳＋孤儿块 0x6f67e780
面C wrapper 对 0x6f1fb050/0x6f1fb270 guard 形＋resolver 0x6f1d1550
面D 四体逐句 SEQ 机械解（站对/虚调谱/位域双臂/浮点门/RAII 对偶/SEH 帧）
PIN 由 builder 自 Game.dll 机械读数注入（.local/domhost4-ev-r625/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_domhost4_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-domhost4-ev.txt"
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
            site = sva + idx
            if site + 5 + rel == target:
                hits.append(site)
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
            site = sva + idx
            if site + 5 + rel == target:
                hits.append(site)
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
                site = sva + idx
                if site + 2 + rel == target:
                    hits.append(site)
                pos = idx + 1
        pos = 0
        while True:
            idx = blob.find(b"\x0f", pos)
            if idx < 0 or idx + 6 > rs:
                break
            if 0x80 <= blob[idx + 1] <= 0x8F:
                rel = int.from_bytes(blob[idx + 2: idx + 6], "little", signed=True)
                site = sva + idx
                if site + 6 + rel == target:
                    hits.append(site)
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
            hits.append(sva + idx)
            pos = idx + 1
    return hits


def branch_sites(target):
    """入跳 census：E9/rel8 jcc+jmp EB/jcc32 全通道。"""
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
            idx = blob.find(b"\xe9", pos)
            if idx < 0 or idx + 5 > rs:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            s2 = sva + idx
            if s2 + 5 + rel == target:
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


def host_out(site, back=0x3000):
    """最外覆盖语义（NEWHOST9 R624 落档约定）：回扫窗内所有包含 walk 中取最小头。"""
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
  "da4": {
   "head": "0x6f656da4",
   "bytes": 585,
   "count": 184,
   "boundary": "ret+cc(3)",
   "sha": "bfe6351e65234d6d52a90637134d762d75061fb0051b59fc865f05bb09dcb81b",
   "head8": "538bd956578b03ff",
   "pre_cc": 0
  },
  "ef4": {
   "head": "0x6f677ef4",
   "bytes": 594,
   "count": 188,
   "boundary": "ret+cc(10)",
   "sha": "a34a00ebabc2d1ff91088766a7a2034fd8c441a25acf52f74e5a69d244368d0f",
   "head8": "538bd956578b03ff",
   "pre_cc": 0
  },
  "da0": {
   "head": "0x6f656da0",
   "bytes": 589,
   "count": 187,
   "boundary": "ret+cc(3)",
   "sha": "cfb1aa9038b6ad8376745de42a8c9687d65e2d8078375237a40bd460bbe77f21",
   "head8": "558bec51538bd956",
   "pre_cc": 15
  },
  "ef0": {
   "head": "0x6f677ef0",
   "bytes": 598,
   "count": 191,
   "boundary": "ret+cc(10)",
   "sha": "8ca2b91bb9cf395c4f399a0e19ee43cd646baf3d6a2a290c4c3e8bc5726ef870",
   "head8": "558bec51538bd956",
   "pre_cc": 8
  },
  "e40": {
   "head": "0x6f470e40",
   "bytes": 284,
   "count": 101,
   "boundary": "ret+cc(4)",
   "sha": "aa39b6527b15406b3e900a9842b65759e21d9df98e8dc0e89f952efc81616367",
   "head8": "558bec6aff685050",
   "pre_cc": 14
  },
  "b690": {
   "head": "0x6f471690",
   "bytes": 247,
   "count": 95,
   "boundary": "ret+cc(9)",
   "sha": "d4ad434d7f9c9da9b2df2902e0cc4cdf8a3e6f688a5dbba649c43f64a35ce07c",
   "head8": "558bec6aff68b050",
   "pre_cc": 8
  }
 },
 "census": {
  "da0": {
   "e8_n": 3,
   "e8_sites": [
    "0x6f67e79e",
    "0x6f67eb7a",
    "0x6f67ee1e"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f67e79e": {
     "head": "0x6f67e780",
     "bytes": 44,
     "count": 16,
     "boundary": "jmp+cc(4)",
     "note": "孤儿块 0x6f67e780",
     "how": "orphan"
    },
    "0x6f67eb7a": {
     "head": "0x6f67ead0",
     "bytes": 190,
     "count": 65,
     "boundary": "ret+cc(2)",
     "note": "嵌套对真头 E8 直引恰 1 站 0x6f672e43·子界 0x6f67eae3 171B/59 三通道零",
     "how": "outermost"
    },
    "0x6f67ee1e": {
     "head": "0x6f67edd0",
     "bytes": 100,
     "count": 29,
     "boundary": "jmp+cc(12)",
     "note": "jmp+cc(12) 尾跳形",
     "how": "outermost"
    }
   }
  },
  "ef0": {
   "e8_n": 7,
   "e8_sites": [
    "0x6f3dadde",
    "0x6f3e4bca",
    "0x6f3f083a",
    "0x6f4ab8c3",
    "0x6f4c919f",
    "0x6f4f1210",
    "0x6f6784aa"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f3dadde": {
     "head": "0x6f3dac10",
     "bytes": 542,
     "count": 191,
     "boundary": "ret+cc(2)",
     "note": "NEWHOST9 R624 落档 join",
     "how": "outermost"
    },
    "0x6f3e4bca": {
     "head": "0x6f3e4a20",
     "bytes": 553,
     "count": 188,
     "boundary": "ret+cc(7)",
     "note": "嵌套对真头 E8 直引恰 1 站 0x6f407b16·子界 0x6f3e4a26 547B/185 三通道零·R624 既钉 extent join",
     "how": "outermost"
    },
    "0x6f3f083a": {
     "head": "0x6f3f0360",
     "bytes": 1418,
     "count": 380,
     "boundary": "ret+cc(6)",
     "note": "NEWHOST9 R624 落档 join",
     "how": "outermost"
    },
    "0x6f4ab8c3": {
     "head": "0x6f4ab820",
     "bytes": 185,
     "count": 68,
     "boundary": "ret+cc(7)",
     "note": "",
     "how": "outermost"
    },
    "0x6f4c919f": {
     "head": "0x6f4c8fa0",
     "bytes": 595,
     "count": 210,
     "boundary": "ret+cc(12)",
     "note": "",
     "how": "outermost"
    },
    "0x6f4f1210": {
     "head": "0x6f4f1140",
     "bytes": 310,
     "count": 102,
     "boundary": "ret+cc(10)",
     "note": "R623 面一 e0340 具名七既档 join",
     "how": "outermost"
    },
    "0x6f6784aa": {
     "head": "0x6f678380",
     "bytes": 438,
     "count": 151,
     "boundary": "ret+cc(10)",
     "note": "",
     "how": "outermost"
    }
   }
  },
  "e40": {
   "e8_n": 1,
   "e8_sites": [
    "0x6f1fb064"
   ],
   "e9_n": 0,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f1fb064": {
     "head": "0x6f1fb050",
     "bytes": 27,
     "count": 11,
     "boundary": "ret+cc(5)",
     "note": "guard wrapper",
     "how": "outermost"
    }
   }
  },
  "b690": {
   "e8_n": 0,
   "e8_sites": [],
   "e9_n": 1,
   "jcc_n": 0,
   "dw_n": 0,
   "hosts": {
    "0x6f1fb282": {
     "head": "0x6f1fb210",
     "bytes": 121,
     "count": 50,
     "boundary": "ret+cc(7)",
     "note": "guard wrapper 尾跳形 E9",
     "how": "outermost"
    }
   }
  }
 },
 "orphan": {
  "bytes": 44,
  "count": 16,
  "boundary": "jmp+cc(4)",
  "seq": [
   [
    "0x6f67e780",
    "push esi"
   ],
   [
    "0x6f67e781",
    "mov esi, dword ptr [0x6fbe4238]"
   ],
   [
    "0x6f67e787",
    "push edi"
   ],
   [
    "0x6f67e788",
    "mov edi, ecx"
   ],
   [
    "0x6f67e78a",
    "mov eax, dword ptr [edi]"
   ],
   [
    "0x6f67e78c",
    "call dword ptr [eax + 0xec]"
   ],
   [
    "0x6f67e792",
    "push eax"
   ],
   [
    "0x6f67e793",
    "mov ecx, esi"
   ],
   [
    "0x6f67e795",
    "call 0x6f1c3330"
   ],
   [
    "0x6f67e79a",
    "push 1"
   ],
   [
    "0x6f67e79c",
    "mov ecx, edi"
   ],
   [
    "0x6f67e79e",
    "call 0x6f656da0"
   ],
   [
    "0x6f67e7a3",
    "mov ecx, edi"
   ],
   [
    "0x6f67e7a5",
    "pop edi"
   ],
   [
    "0x6f67e7a6",
    "pop esi"
   ],
   [
    "0x6f67e7a7",
    "jmp 0x6f65ddf0"
   ]
  ],
  "tail_sha": "1cc6cc024fd37f1bdb633648ba10a0f12b5cf97d421c35a7ce3df50b0db7e876",
  "tail_bytes": 264,
  "tail_count": 92
 },
 "wrappers": {
  "w050": {
   "bytes": 27,
   "count": 11,
   "boundary": "ret+cc(5)",
   "seq": [
    [
     "0x6f1fb050",
     "push ebp"
    ],
    [
     "0x6f1fb051",
     "mov ebp, esp"
    ],
    [
     "0x6f1fb053",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f1fb056",
     "call 0x6f1d1550"
    ],
    [
     "0x6f1fb05b",
     "test eax, eax"
    ],
    [
     "0x6f1fb05d",
     "je 0x6f1fb069"
    ],
    [
     "0x6f1fb05f",
     "push dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f1fb062",
     "mov ecx, eax"
    ],
    [
     "0x6f1fb064",
     "call 0x6f470e40"
    ],
    [
     "0x6f1fb069",
     "pop ebp"
    ],
    [
     "0x6f1fb06a",
     "ret"
    ]
   ]
  },
  "w270": {
   "bytes": 25,
   "count": 11,
   "boundary": "ret+cc(7)",
   "seq": [
    [
     "0x6f1fb270",
     "push ebp"
    ],
    [
     "0x6f1fb271",
     "mov ebp, esp"
    ],
    [
     "0x6f1fb273",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f1fb276",
     "call 0x6f1d1550"
    ],
    [
     "0x6f1fb27b",
     "test eax, eax"
    ],
    [
     "0x6f1fb27d",
     "je 0x6f1fb287"
    ],
    [
     "0x6f1fb27f",
     "mov ecx, eax"
    ],
    [
     "0x6f1fb281",
     "pop ebp"
    ],
    [
     "0x6f1fb282",
     "jmp 0x6f471690"
    ],
    [
     "0x6f1fb287",
     "pop ebp"
    ],
    [
     "0x6f1fb288",
     "ret"
    ]
   ]
  },
  "resolver": {
   "bytes": 310,
   "count": 112,
   "boundary": "ret+cc(10)",
   "sha": "b89f93004aadffbe086a9ed3d7fea955e057c3c0a1f5d209a4c22d620d344170"
  }
 },
 "seq": {
  "da0": {
   "head": "0x6f656da0",
   "count": 187,
   "pairs": [
    [
     "0x6f656db3",
     "0x6f358af0"
    ],
    [
     "0x6f656ddd",
     "0x6f4713d0"
    ],
    [
     "0x6f656df5",
     "0x6f1c3330"
    ],
    [
     "0x6f656e02",
     "0x6f24bec0"
    ],
    [
     "0x6f656e0b",
     "0x6f67fa80"
    ],
    [
     "0x6f656e12",
     "0x6f46eff0"
    ],
    [
     "0x6f656e25",
     "0x6f23e630"
    ],
    [
     "0x6f656e39",
     "0x6f249350"
    ],
    [
     "0x6f656e4e",
     "0x6f662900"
    ],
    [
     "0x6f656e5c",
     "0x6f039860"
    ],
    [
     "0x6f656e66",
     "0x6f039900"
    ],
    [
     "0x6f656e76",
     "0x6f039860"
    ],
    [
     "0x6f656e9b",
     "0x6f662960"
    ],
    [
     "0x6f656ea5",
     "0x6f23dac0"
    ],
    [
     "0x6f656ebb",
     "0x6f46f180"
    ],
    [
     "0x6f656ec4",
     "0x6f6776c0"
    ],
    [
     "0x6f656ecb",
     "0x6f677690"
    ],
    [
     "0x6f656ed6",
     "0x6f64c1e0"
    ],
    [
     "0x6f656edd",
     "0x6f677720"
    ],
    [
     "0x6f656ee4",
     "0x6f67fc20"
    ],
    [
     "0x6f656eeb",
     "0x6f67fd40"
    ],
    [
     "0x6f656ef6",
     "0x6f3c64c0"
    ],
    [
     "0x6f656f16",
     "0x6f03afb0"
    ],
    [
     "0x6f656f21",
     "0x6f3c64f0"
    ],
    [
     "0x6f656f2c",
     "0x6f3c64c0"
    ],
    [
     "0x6f656f37",
     "0x6f3c64f0"
    ],
    [
     "0x6f656f46",
     "0x6f0434f0"
    ],
    [
     "0x6f656f66",
     "0x6f67ff30"
    ],
    [
     "0x6f656f78",
     "0x6f680380"
    ],
    [
     "0x6f656f81",
     "0x6f66ea60"
    ],
    [
     "0x6f656f9a",
     "0x6f233bc0"
    ],
    [
     "0x6f656fc9",
     "0x6f65e170"
    ],
    [
     "0x6f656fd7",
     "0x6f044150"
    ],
    [
     "0x6f656fdf",
     "0x6f65e170"
    ]
   ],
   "vcalls": [
    [
     "0x6f656dab",
     "call dword ptr [eax + 0x98]"
    ],
    [
     "0x6f656dc3",
     "call dword ptr [eax + 0x1cc]"
    ],
    [
     "0x6f656dec",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f656f53",
     "call dword ptr [eax + 0x14c]"
    ],
    [
     "0x6f656fa5",
     "call dword ptr [eax + 0xa0]"
    ]
   ],
   "jn": 11,
   "tail": "ret 4"
  },
  "ef0": {
   "head": "0x6f677ef0",
   "count": 191,
   "pairs": [
    [
     "0x6f677f10",
     "0x6f67b5b0"
    ],
    [
     "0x6f677f1e",
     "0x6f1c3330"
    ],
    [
     "0x6f677f36",
     "0x6f245300"
    ],
    [
     "0x6f677f48",
     "0x6f23ddd0"
    ],
    [
     "0x6f677f5e",
     "0x6f662960"
    ],
    [
     "0x6f677f66",
     "0x6f23dac0"
    ],
    [
     "0x6f677f7f",
     "0x6f662900"
    ],
    [
     "0x6f677f8b",
     "0x6f039860"
    ],
    [
     "0x6f677f95",
     "0x6f039900"
    ],
    [
     "0x6f677fa5",
     "0x6f039860"
    ],
    [
     "0x6f677fd0",
     "0x6f64c1e0"
    ],
    [
     "0x6f677fd7",
     "0x6f67fb00"
    ],
    [
     "0x6f677fe0",
     "0x6f6776c0"
    ],
    [
     "0x6f678000",
     "0x6f03ed90"
    ],
    [
     "0x6f67800e",
     "0x6f46e570"
    ],
    [
     "0x6f67803a",
     "0x6f186fc0"
    ],
    [
     "0x6f678053",
     "0x6f0528b0"
    ],
    [
     "0x6f6780b3",
     "0x6f03afb0"
    ],
    [
     "0x6f6780ba",
     "0x6f671400"
    ],
    [
     "0x6f6780c9",
     "0x6f46f180"
    ],
    [
     "0x6f6780d0",
     "0x6f633860"
    ],
    [
     "0x6f6780d9",
     "0x6f6608c0"
    ],
    [
     "0x6f6780e4",
     "0x6f67ef60"
    ],
    [
     "0x6f6780f2",
     "0x6f673b30"
    ],
    [
     "0x6f6780f9",
     "0x6f67ef60"
    ],
    [
     "0x6f678104",
     "0x6f673450"
    ],
    [
     "0x6f67810b",
     "0x6f6607d0"
    ],
    [
     "0x6f678112",
     "0x6f66e5f0"
    ],
    [
     "0x6f67811f",
     "0x6f67ff30"
    ],
    [
     "0x6f678131",
     "0x6f680380"
    ],
    [
     "0x6f678138",
     "0x6f88e130"
    ]
   ],
   "vcalls": [
    [
     "0x6f677efb",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f677fc4",
     "call dword ptr [eax + 0x80]"
    ],
    [
     "0x6f677ff2",
     "call dword ptr [eax + 0xa0]"
    ],
    [
     "0x6f678078",
     "call dword ptr [eax + 0x130]"
    ],
    [
     "0x6f6780a4",
     "call dword ptr [eax + 0x124]"
    ]
   ],
   "jn": 13,
   "tail": "ret 0x14"
  },
  "e40": {
   "head": "0x6f470e40",
   "count": 101,
   "pairs": [
    [
     "0x6f470e8d",
     "0x6f044150"
    ],
    [
     "0x6f470eb3",
     "0x6f044150"
    ],
    [
     "0x6f470ebf",
     "0x6f511fa0"
    ],
    [
     "0x6f470ed1",
     "0x6f02fbf0"
    ],
    [
     "0x6f470f2d",
     "0x6f358950"
    ]
   ],
   "vcalls": [
    [
     "0x6f470eca",
     "call dword ptr [edx + 0x1c]"
    ],
    [
     "0x6f470ef1",
     "call dword ptr [eax]"
    ],
    [
     "0x6f470f11",
     "call dword ptr [eax + 0xe8]"
    ],
    [
     "0x6f470f19",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f470f46",
     "call dword ptr [eax]"
    ]
   ],
   "jn": 18,
   "tail": "ret 4",
   "nop": "0x6f470e9a"
  },
  "b690": {
   "head": "0x6f471690",
   "count": 95,
   "pairs": [
    [
     "0x6f4716d9",
     "0x6f044150"
    ],
    [
     "0x6f4716f5",
     "0x6f044150"
    ],
    [
     "0x6f471701",
     "0x6f3f8310"
    ],
    [
     "0x6f471713",
     "0x6f02fbf0"
    ],
    [
     "0x6f47174b",
     "0x6f3da2a0"
    ],
    [
     "0x6f47175a",
     "0x6f358950"
    ]
   ],
   "vcalls": [
    [
     "0x6f47170c",
     "call dword ptr [edx + 0x1c]"
    ],
    [
     "0x6f471733",
     "call dword ptr [eax]"
    ],
    [
     "0x6f471773",
     "call dword ptr [eax]"
    ]
   ],
   "jn": 16,
   "tail": "ret"
  }
 },
 "stations": {
  "0x6f1fb064": {
   "prev": [
    "0x6f1fb062",
    "mov ecx, eax"
   ],
   "after8": "5dc3cccccccccc55",
   "host": "0x6f1fb050"
  },
  "0x6f1fb282": {
   "prev": [
    "0x6f1fb281",
    "pop ebp"
   ],
   "after8": "5dc3cccccccccccc",
   "host": "0x6f1fb210"
  },
  "0x6f3dadde": {
   "prev": [
    "0x6f3daddc",
    "mov ecx, edi"
   ],
   "after8": "578bcbe8a5ee0300",
   "host": "0x6f3dac10"
  },
  "0x6f3e4bca": {
   "prev": [
    "0x6f3e4bc8",
    "mov ecx, edi"
   ],
   "after8": "8b4df88b336a00ff",
   "host": "0x6f3e4a20"
  },
  "0x6f3f083a": {
   "prev": [
    "0x6f3f0838",
    "mov ecx, esi"
   ],
   "after8": "568bcbe849940200",
   "host": "0x6f3f0360"
  },
  "0x6f470f2d": {
   "prev": [
    "0x6f470f2a",
    "mov ecx, dword ptr [ebp - 0x18]"
   ],
   "after8": "c745fcffffffff85",
   "host": "0x6f470e40"
  },
  "0x6f47175a": {
   "prev": [
    "0x6f471757",
    "mov ecx, dword ptr [ebp - 0x18]"
   ],
   "after8": "c745fcffffffff85",
   "host": "0x6f471690"
  },
  "0x6f4ab8c3": {
   "prev": [
    "0x6f4ab8c1",
    "mov ecx, esi"
   ],
   "after8": "568bcbe8b0201b00",
   "host": "0x6f4ab820"
  },
  "0x6f4c919f": {
   "prev": [
    "0x6f4c919d",
    "mov ecx, esi"
   ],
   "after8": "568bcfe8e40af5ff",
   "host": "0x6f4c8fa0"
  },
  "0x6f4f1210": {
   "prev": [
    "0x6f4f120e",
    "mov ecx, esi"
   ],
   "after8": "8b4e30e843171700",
   "host": "0x6f4f1140"
  },
  "0x6f656ea5": {
   "prev": [
    "0x6f656ea4",
    "push eax"
   ],
   "after8": "816364fffcffff6a",
   "host": "0x6f656da0"
  },
  "0x6f677f66": {
   "prev": [
    "0x6f677f64",
    "mov ecx, edi"
   ],
   "after8": "814b64000300008b",
   "host": "0x6f677ef0"
  },
  "0x6f6784aa": {
   "prev": [
    "0x6f6784a8",
    "mov ecx, edi"
   ],
   "after8": "837d0c007458e8e6",
   "host": "0x6f678380"
  },
  "0x6f67e79e": {
   "prev": [
    "0x6f67e79c",
    "mov ecx, edi"
   ],
   "after8": "8bcf5f5ee944f6fd",
   "host": "0x6f67e780"
  },
  "0x6f67eb7a": {
   "prev": [
    "0x6f67eb79",
    "push eax"
   ],
   "after8": "8b4dfc33cd5ee89b",
   "host": "0x6f67ead0"
  },
  "0x6f67ee1e": {
   "prev": [
    "0x6f67ee1c",
    "mov ecx, esi"
   ],
   "after8": "6a018bcee8540c00",
   "host": "0x6f67edd0"
  }
 },
 "new_callees": {
  "0x6f249350": {
   "bytes": 60,
   "count": 21,
   "boundary": "ret+cc(4)",
   "head8": "558bec56ff75088b"
  },
  "0x6f3c64f0": {
   "bytes": 37,
   "count": 17,
   "boundary": "ret+cc(11)",
   "head8": "568bf18b0e85c974"
  },
  "0x6f46eff0": {
   "bytes": 75,
   "count": 29,
   "boundary": "ret+cc(5)",
   "head8": "8b81e001000081c1"
  },
  "0x6f511fa0": {
   "bytes": 6,
   "count": 2,
   "boundary": "ret+cc(10)",
   "head8": "b8464c5442c3"
  },
  "0x6f64c1e0": {
   "bytes": 568,
   "count": 167,
   "boundary": "ret+cc(8)",
   "head8": "558bec83ec3c538b"
  },
  "0x6f65e170": {
   "bytes": 283,
   "count": 98,
   "boundary": "ret+cc(5)",
   "head8": "558bec6aff689085"
  },
  "0x6f66e5f0": {
   "bytes": 27,
   "count": 8,
   "boundary": "ret+cc(5)",
   "head8": "f681480200001074"
  },
  "0x6f671400": {
   "bytes": 72,
   "count": 21,
   "boundary": "ret+cc(8)",
   "head8": "568bf1e888990000"
  },
  "0x6f673450": {
   "bytes": 60,
   "count": 18,
   "boundary": "ret+cc(4)",
   "head8": "566848010d008bf1"
  },
  "0x6f677690": {
   "bytes": 40,
   "count": 10,
   "boundary": "ret+cc(8)",
   "head8": "8b897402000083f9"
  },
  "0x6f677720": {
   "bytes": 74,
   "count": 23,
   "boundary": "ret+cc(6)",
   "head8": "568bf1578bbed002"
  },
  "0x6f67fa80": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "head8": "558bec8b5508e895"
  },
  "0x6f67fb00": {
   "bytes": 281,
   "count": 81,
   "boundary": "ret+cc(7)",
   "head8": "558bec5153568bf1"
  },
  "0x6f67fd40": {
   "bytes": 304,
   "count": 98,
   "boundary": "seamless",
   "head8": "558bec6aff6838b0"
  },
  "0x6f67ff30": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "head8": "558bec8b5508e815"
  },
  "0x6f680380": {
   "bytes": 15,
   "count": 6,
   "boundary": "ret+cc(1)",
   "head8": "558bec8b5508e8e5"
  }
 },
 "new_hosts": {
  "0x6f4ab820": {
   "bytes": 185,
   "count": 68,
   "boundary": "ret+cc(7)"
  },
  "0x6f4c8fa0": {
   "bytes": 595,
   "count": 210,
   "boundary": "ret+cc(12)"
  },
  "0x6f678380": {
   "bytes": 438,
   "count": 151,
   "boundary": "ret+cc(10)"
  },
  "0x6f67ead0": {
   "bytes": 190,
   "count": 65,
   "boundary": "ret+cc(2)"
  },
  "0x6f67edd0": {
   "bytes": 100,
   "count": 29,
   "boundary": "jmp+cc(12)"
  },
  "0x6f1fb050": {
   "bytes": 27,
   "count": 11,
   "boundary": "ret+cc(5)"
  },
  "0x6f1fb270": {
   "bytes": 25,
   "count": 11,
   "boundary": "ret+cc(7)"
  }
 }
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-DOMHOST4-EV 摘要（R623 节沿留移交③兑现＝新归容宿主四件 own-body 逐句）==")
A(f"Game.dll sha256 {dll_sha}（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝DOMAINW fc8297169 探针 PIN（子界 da4/ef4 extent＋四既档站）＋R623 注记十四面一/面四＋NEWHOST9 a9e308d14/b96839bfe R624（最外覆盖宿主语义·0x6f3dac10/0x6f3f0360 宿主 extent 既落档）＋R621/R608 既档 join＝骨架引用即闭零重证")

A("")
A("== 面A 四体 extent 复钉＋嵌套对勘正（R281 ba50/bae0 同谱反向）==")
for key, tag in (("da4", "DOMAINW 子界 0x6f656da4"), ("ef4", "DOMAINW 子界 0x6f677ef4"),
                 ("da0", "勘正真头 0x6f656da0"), ("ef0", "勘正真头 0x6f677ef0"),
                 ("e40", "既钉 0x6f470e40"), ("b690", "既钉 0x6f471690")):
    p = P["bodies"][key]
    live = body_pin(int(p["head"], 16))
    ok = (live["bytes"], live["count"], live["boundary"], live["sha"], live["head8"], live["pre_cc"]) == \
         (p["bytes"], p["count"], p["boundary"], p["sha"], p["head8"], p["pre_cc"])
    check(f"S1 {tag} extent {p['bytes']}B/{p['count']} {p['boundary']} pre_cc {p['pre_cc']} join", ok)
    A(f"{tag}＝{p['bytes']}B/{p['count']} {p['boundary']} sha {p['sha'][:16]}… head8 {p['head8']} pre_cc {p['pre_cc']}")

A("嵌套对勘正＝DOMAINW 既钉子界 da4/ef4（DOMAINW PIN join 零漂移）＝真头 da0/ef0 的 offset-4 内点子走（前一字节 0x51 非 cc·53 8b d9 ebx-thiscall 序列恰落 ebp 帧 prologue 后第 4 字节＝backward scan 最近 prologue 语义机械结果）＝真头判据＝pre_cc cc 墙 15/8＋E8 直引非零 vs 子界三通道全零＝机械 extent 两读法并立（[0x6f656da0,0x6f656fea) ⊃ [0x6f656da4,0x6f656fea) 同尾 ret+cc(3)；[0x6f677ef0,0x6f678143) ⊃ [0x6f677ef4,0x6f678143) 同尾 ret+cc(10)）＝DOMAINW 原文不回改归其归属窗")

A("")
A("== 面B census 三通道＋宿主归容谱（10 站·最外覆盖语义） ==")
for key, tag in (("da0", "0x6f656da0"), ("ef0", "0x6f677ef0"), ("e40", "0x6f470e40"), ("b690", "0x6f471690")):
    cp = P["census"][key]
    head = int(tag, 16)
    e8 = e8_callers(head)
    e9 = e9_callers(head)
    j2 = jcc_sites(head)
    dw = dword_sites(head)
    check(f"S2 {tag} E8 {cp['e8_n']} 站", len(e8) == cp["e8_n"] and [hex(s) for s in e8] == cp["e8_sites"])
    check(f"S2 {tag} E9/jcc2/dw {cp['e9_n']}/{cp['jcc_n']}/{cp['dw_n']}", len(e9) == cp["e9_n"] and len(j2) == cp["jcc_n"] and len(dw) == cp["dw_n"])
    hosts = P["census"][key]["hosts"]
    hok = True
    for site_s, hs in hosts.items():
        if hs.get("how") == "orphan":
            continue
        h, n = host_out(int(site_s, 16))
        if h is None or hex(h) != hs["head"]:
            hok = False
        else:
            lp = body_pin(h)
            if (lp["bytes"], lp["count"], lp["boundary"]) != (hs["bytes"], hs["count"], hs["boundary"]):
                hok = False
    check(f"S2 {tag} 宿主归容（最外覆盖×{len(hosts)} 站）", hok)
    for site_s, hs in hosts.items():
        A(f"  站 {site_s}→{hs['head']} {hs['bytes']}B/{hs['count']} {hs['boundary']}{'〔' + hs['note'] + '〕' if hs.get('note') else ''}")

A("嵌套对第二例＝0x6f67ead0（190B/65 ret+cc(2)·E8 直引恰 1 站 0x6f672e43＝真头）⊃ 子界 0x6f67eae3（171B/59 ret+cc(2)·三通道全零）／0x6f3e4a20（553B/188 ret+cc(7)·E8 直引恰 1 站 0x6f407b16＝真头）⊃ 子界 0x6f3e4a26（547B/185 ret+cc(7)·三通道全零）＝与 da0/da4·ef0/ef4 同构族（ ebx-thiscall 序列内点假头形·四对全谱）")

A("")
A("== 面B2 孤儿块 0x6f67e780（无静态入口块） ==")
op = P["orphan"]
oins, (ost, oen), onote = walk(0x6F67E780)
check("S3 孤儿块 extent 44B/16 jmp+cc(4)", (oen - ost, len(oins), onote) == (op["bytes"], op["count"], op["boundary"]))
check("S3 孤儿块前墙 12cc", rd(0x6F67E774, 12) == b"\xcc" * 12)
check("S3 孤儿块入跳 census 全零（E9/jcc32/rel8）", len(branch_sites(0x6F67E780)) == 0)
check("S3 孤儿块 SEQ 16 条逐条恒等", [[hex(a), t] for a, s, t in oins] == op["seq"])
check("S3 孤儿块尾跳靶 0x6f65ddf0 extent join", body_pin(0x6F65DDF0)["sha"] == op["tail_sha"])
A(f"孤儿块 [0x6f67e780,0x6f67e7ac) {op['bytes']}B/{op['count']} {op['boundary']}＝无 prologue 起点（前墙 12cc）＋入跳三通道全零＝无静态入口块（R623 面三死码岛同谱）＝SEQ：push esi/mov esi,[0x6fbe4238]（CGameUI 单例域＝R623 面四既档 join）/push edi/mov edi,ecx/mov eax,[edi]/vt slot59 [eax+0xec]/push eax/mov ecx,esi/call 0x6f1c3330（归属取器既档）/push 1/mov ecx,edi/站 0x6f67e79e→0x6f656da0/mov ecx,edi/pop edi/pop esi/jmp 0x6f65ddf0（e0256 既档 {op['tail_bytes']}B/{op['tail_count']} ret+cc(8)）＝尾跳闭块")

A("")
A("== 面C wrapper 对＋resolver ==")
wp = P["wrappers"]
for key, head in (("w050", 0x6F1FB050), ("w270", 0x6F1FB270)):
    ins, (st, en), note = walk(head)
    check(f"S4 {key} SEQ {wp[key]['count']} 条逐条恒等", [[hex(a), t] for a, s, t in ins] == wp[key]["seq"])
lp = body_pin(0x6F1D1550)
check("S4 resolver 0x6f1d1550 extent join（e0310/e0309 既档）", (lp["bytes"], lp["count"], lp["boundary"], lp["sha"]) ==
      (wp["resolver"]["bytes"], wp["resolver"]["count"], wp["resolver"]["boundary"], wp["resolver"]["sha"]))
A(f"wrapper 对＝0x6f1fb050 {wp['w050']['bytes']}B/{wp['w050']['count']} ret+cc(5)（guard：mov ecx,[ebp+8]→call 0x6f1d1550→test/je→push [ebp+0xc]/mov ecx,eax→call 0x6f470e40 站 0x6f1fb064→pop ebp/ret）＋0x6f1fb270 {wp['w270']['bytes']}B/{wp['w270']['count']} ret+cc(7)（同 guard 形·分岔 mov ecx,eax→pop ebp→jmp 0x6f471690 站 0x6f1fb282＝E9 尾跳形）＝同 head8 558bec8b4d08e8xx 平行模板族·resolver 0x6f1d1550 {wp['resolver']['bytes']}B/{wp['resolver']['count']} ret+cc(10)（e0310/e0309 既档 join）")

A("")
A("== 面D 四体逐句 SEQ 机械解 ==")
for key, tag in (("da0", "0x6f656da0"), ("ef0", "0x6f677ef0"), ("e40", "0x6f470e40"), ("b690", "0x6f471690")):
    sp = P["seq"][key]
    head = int(sp["head"], 16)
    ins, (st, en), note = walk(head)
    pairs = [[hex(a), t.split()[1]] for a, s, t in ins if t.startswith("call 0x")]
    vcs = [[hex(a), t] for a, s, t in ins if t.startswith("call dword ptr")]
    jn = sum(1 for a, s, t in ins if t.split()[0] in ("jo", "jno", "jb", "jae", "je", "jne", "jbe", "ja", "js", "jns", "jp", "jnp", "jl", "jge", "jle", "jg", "jmp"))
    check(f"S5 {tag} ins {sp['count']} 条", len(ins) == sp["count"])
    check(f"S5 {tag} E8 站对 {len(sp['pairs'])} 全量对拍", pairs == sp["pairs"])
    check(f"S5 {tag} 虚调站 {len(sp['vcalls'])} 全量对拍", vcs == sp["vcalls"])
    ok5 = jn == sp["jn"] and ins[-1][2] == sp["tail"]
    if "nop" in sp:
        ok5 = ok5 and [hex(a) for a, s, t in ins if t == "lea ebx, [ebx]"] == [sp["nop"]]
    check(f"S5 {tag} jcc/jmp {sp['jn']} 条·尾条 '{sp['tail']}'·nop {sp.get('nop')}", ok5)

A("体① 0x6f656da0（187 条·勘正真头）＝序言 7 条（push ebp/mov ebp,esp/push ecx/push ebx/mov ebx,ecx＝ebx thiscall/push esi/push edi）＝vt slot 谱 5 站 {[eax+0x98] 0x6f656dab·[eax+0x1cc] 0x6f656dc3（push 0/0xffff）·[eax+0xec] 0x656dec·[eax+0x14c] 0x656f53（push 1/0）·[eax+0xa0] 0x656fa5（push 0）}＝[ebx+0x64] 位域清族四臂 {test al,8→push 0/push [ebx+0x30]/call 0x6f23e630（e0256 既档）/and ~0x8；test al,0x10→push [ebx+0x30]/call 0x6f249350（新登记 60B/21）/and ~0x10；test 0x800→供给峰内联臂（call 0x6f662900→sub edi,-0x80→neg→0x6f039860→add→push→0x6f039900→[owner+0x248] 读→0x6f039860→cmp/jbe→[edi+0x248]=eax max 写→and ~0x800＝R623 面一 0x6f526a70 供给臂同形双 join）；test 0x200→占用 wrapper 臂（call 0x6f662960→neg→push→站 0x6f656ea5 call 0x6f23dac0（R623 既档站·prev push eax 站窗对合）→and ~0x200）}＝连呼带 {0x6f46f180(0,0,1,1)·0x6f6776c0(0x1a)·0x6f677690（新 40B/10）·0x6f64c1e0(0,0)（新 568B/167）·0x6f677720（新 74B/23）·0x6f67fc20（e0278 既档）·0x6f67fd40（新 304B/98 seamless）}＝[ebx+0xa8]→0x6f3c64c0＋cmp [ebx+0x114],0＋cmovle eax/0x6fbb81d4 双 BSS 槽选择（R608 槽既档 join·0x6fbb81d8 e0250/e0287 既档）→[ebx+0x118]→0x6f03afb0＋[ebx+0x128]→0x6f3c64f0（新 37B/17＝与 0x6f3c64c0 37B/17 同量纲对）＋[ebx+0x12c]→0x6f3c64c0＋[ebx+0x224]→0x6f3c64f0＝and [ebx+0x5c],0xffff3fff（bit14/15 清）＋[ebx+0x7c]→0x6f0434f0＝[ebx+0x248] byte 位门 {0x10→push 1/0x6f67ff30·0x40→push 1/0x6f680380}＝15B/6 ret+cc(1) 平行模板族（0x67fa80/0x67ff30/0x680380 三件同 head8 558bec8b5508e8xx 形）＝0x6f66ea60→test→[0x6fbe4238] 单例域（R623 面四既档 join）→[ecx+0x34]→push ebx→0x6f233bc0（e0324 既档）＝尾段 cmp [ebp+8],0→je 尾 ret＋[ebx+0x254]&[ebx+0x250]==-1 分岔双臂同 callee 0x6f65e170（新 283B/98）{==-1: xor eax/push / !=-1: 0x6f044150/push eax}＝pop edi/esi/ebx/mov esp,ebp/pop ebp/ret 4×2 退出臂")
A("体② 0x6f677ef0（191 条·勘正真头）＝序言同族 7 条＝vt slot 谱 6 站 {[eax+0xec] 0x6f677efb·[eax+0x80] 0x6f677fc4·[eax+0xa0] 0x6f677ff2（push 1）·[eax+0x8c] 0x6f678026（间接 call eax·push 1/0x200/4＝BIG4SEQ 体② slot35 同槽 join）·[eax+0x130] 0x6f678078·[eax+0x124] 0x6f6780a4}＝0x6f67b5b0（e0340 转移体既档 1298B/417）条件站 0x6f677f10（slot59 返值≠[ebp+8] 门→push [ebp+0x18]/1）＝[ebx+0x58]→[0x6fbe4238] 单例域→0x6f1c3330 归属取器→edi=owner·[ebp+8] 槽复用＝[ebp+0x14] 位域 or 置位族（与体① and 清族对偶）{test al,4→push 1/push [ebx+0x30]/call 0x6f245300（e0256）/jmp；test al,2→call 0x6f23ddd0（e0328）；or [ebx+0x64],0x12；test 0x100→call 0x6f662960→push→站 0x6f677f66 call 0x6f23dac0（R623 既档站·prev push eax）→or 0x300；test 0x400→call 0x6f662900→sub edi,-0x80→0x6f039860→add→0x6f039900→[owner+0x248]→0x6f039860→cmp/max→[eax+0x248]=ecx·or 0xc00＝供给 max 内联同形第三例}＝0x6f64c1e0(0,1)＋0x6f67fb00（新 281B/81）＋0x6f6776c0(0x1b)＝and [ebx+0x5c] 三站 {0xfffffeff bit8/0xffffd3ff bit9+10/0xfffffffb bit2}＝[ebx+0x164]+push 0→0x6f03ed90（BIG4SEQ 体④ id 段缺省臂同 callee join）＋0x6f46e570（e0278）＝浮点站 {[ebx+0x2d4]→fstp st(0) 浮点丢弃站（BIG4SEQ 体②同形）→push ecx/mov ecx,esp/[ecx]=[ebx+0x2d4]/mov ecx,[ebx+0x28]→0x6f186fc0（e0246/e0328）；[ebp+0xc]→[ebp-4]→0x6f0528b0（e0211/e0278/e0231）；movss xmm0,[0x6fb59398]（e0264/e0211 既档 float）＋and eax,0x7fffffff abs 形＋comiss/jbe；movss [ebp-4] vs [0x6fb593ec]（e0254/e0278）＋cmovbe}＝0x6f03afb0([ebx+0xb8],[ebp+0x10])＋0x6f671400（新 72B/21）＋0x6f46f180(0,0,0,1)＝体① 参数 (0,0,1,1) 差形＋0x6f633860（e0278）＋0x6f6608c0(0)＝while 循环 {call 0x6f67ef60（e0278）/test eax,eax/je 出＋lea ecx,[ecx] 2B nop 站 0x6f6780ed＋call 0x6f673b30（e0278）＋call 0x6f67ef60/test/jne 回 0x6f6780f0}＝0x6f673450（新 60B/18）＋0x6f6607d0（e0278）＋0x6f66e5f0（新 27B/8）＝{0x6f67ff30 push 0·0x6f680380 push 0}＝体① 同 callee push 1 对偶＋0x6f88e130（e0278 250B）＝ret 0x14（5 栈参清栈）")
A("体③ 0x6f470e40（101 条·既钉 join 零漂移）＝SEH 帧 {push -1/push 0x6f8f5050（scope 值·新登记）/fs:[0] 链/sub esp,0xc/ebx/esi/edi/cookie [0x6fb6a774] xor ebp（e0134/e0264 既档 join＝BIG4SEQ 体③ 同 cookie 槽）/lea [ebp-0xc]/fs:[0] 写}＝[ebp-0x18]=ecx(this)/esi=0＝首门 lea ecx,[eax+0x1dc]＋位域门 {([ecx+4]&[ecx])== -1 出}→call 0x6f044150（e0169/e0308/e0271）→test 出＝6B nop lea ebx,[ebx] 站 0x6f470e9a＝内层循环 [eax+0x24] 门→0x6f044150 二站→[ebp-0x10] 存＝call 0x6f511fa0（新 6B thunk b8464c5442c3＝mov eax,0x42544c46＝e0169/e0327 4CC dword 既档 join·域词不猜）＋vt slot7 [edx+0x1c] 站 0x6f470eca＋call 0x6f02fbf0（e0169/e0271/e0278）＝RAII 引用计数对偶 {dec [esi+4]/jne→vt slot0 [eax] 释放站 0x6f470ef1＋inc [ebx+4]（BIG4SEQ 体③ 对偶同形）}＝vt 分岔 cmp [ebp+8],0 {[eax+0xe8] 站 0x6f470f11/[eax+0xec] 站 0x6f470f19}＝循环尾 [ebp-0x10] test/jne 回 0x6f470ea0＝出循环站 0x6f470f2d→0x6f358950（R623 面四既档·prev mov ecx,[ebp-0x18] 站窗对合）＝SEH 拆帧 state -1＋尾 dec/slot0＋fs:[0] 恢复＋ret 4")
A("体④ 0x6f471690（95 条·既钉 join 零漂移）＝SEH 帧 {scope 0x6f8f50b0（新登记·＝体③ scope+0x60 平行表项）·同 cookie 槽 0x6fb6a774}＝同构 [eax+0x1dc] 首门→0x6f044150→[eax+0x24] 内门→0x6f044150＝差件①thunk＝call 0x6f3f8310（e0310 既档 6B/2 ret+cc(10)）vs 体③ 0x6f511fa0＝同 vt slot7/0x6f02fbf0/RAII 对偶＝差件②无 vt 分岔＝单 callee 0x6f3da2a0（e0310 93B/3）站 0x6f47174b＝循环尾 jne 回 0x6f4716e2＝出循环站 0x6f47175a→0x6f358950（prev mov ecx,[ebp-0x18]＝体③ 同文）＝差件③ret 裸（vs 体③ ret 4）＝SEH 帧循环体对（平行模板形·差三件 {thunk/vt 分岔/ret 形}）")

A("")
A("== 面E 站窗机读（4 既档站＋12 caller 站） ==")
for skey, sp in P["stations"].items():
    site = int(skey, 16)
    hins, (hst, hen), _hn = walk(int(sp["host"], 16))
    idx = next(i for i, (a, s, t) in enumerate(hins) if a == site)
    ok = [hex(hins[idx - 1][0]), hins[idx - 1][2]] == sp["prev"] and rd(site + 5, 8).hex() == sp["after8"] and hst <= site < hen
    check(f"S6 站窗 {skey} host {sp['host']} prev '{sp['prev'][1]}'", ok)
A("既档四站 prev/after16 对合 {0x6f656ea5 prev push eax after16 816364fffcffff6a00…/0x6f677f66 prev mov ecx,edi after16 814b6400030000…/0x6f470f2d prev mov ecx,[ebp-0x18] after16 c745fcffffffff85f6…/0x6f47175a prev mov ecx,[ebp-0x18] after16 c745fcffffffff85f6…＝体③/体④ aftermath 同文}＝caller 站 prev 族 {mov ecx,edi×4/mov ecx,esi×5/push eax×1}")

A("")
A("== 面F 出站 callee 归容＋新登记面 ==")
nc = P["new_callees"]
nok = True
for a, e in nc.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"], lp["head8"]) != (e["bytes"], e["count"], e["boundary"], e["head8"]):
        nok = False
check(f"S7 新登记面 {len(nc)} 枚 extent 对拍", nok)
nh = P["new_hosts"]
hok = True
for a, e in nh.items():
    lp = body_pin(int(a, 16))
    if (lp["bytes"], lp["count"], lp["boundary"]) != (e["bytes"], e["count"], e["boundary"]):
        hok = False
check(f"S7 新宿主 {len(nh)} 件 extent 对拍", hok)
A(f"四体 unique callee 52 枚＝既档 36 枚引用即闭 {{0x6f02fbf0 e0169/e0271/e0278·0x6f039860 e0246/e0257·0x6f039900 e0256/e0318/e0231·0x6f03afb0 e0231/e0256/e0247·0x6f03ed90 e0247/e0335·0x6f0434f0 e0278/e0231/e0246·0x6f044150 e0169/e0308/e0271·0x6f0528b0 e0211/e0278/e0231·0x6f186fc0 e0246/e0328·0x6f1c3330 e0287/e0246/e0313·0x6f233bc0 e0324·0x6f23dac0 R623 既档·0x6f23ddd0 e0328·0x6f23e630 e0256·0x6f245300 e0256·0x6f24bec0 e0308·0x6f358950 R623 面四·0x6f358af0 e0213·0x6f3c64c0 e0335·0x6f3da2a0 e0310·0x6f3f8310 e0310·0x6f46e570 e0278·0x6f46f180 e0310/e0335·0x6f4713d0 e0318·0x6f633860 e0278·0x6f6607d0 e0278/e0247/e0328·0x6f6608c0 e0278·0x6f662900 R623 面一·0x6f662960 R623 面一·0x6f66ea60 e0278/e0223/e0213·0x6f673b30 e0278/e0335·0x6f6776c0 e0318/e0310/e0335·0x6f67b5b0 e0278/e0335·0x6f67ef60 e0278·0x6f67fc20 e0278·0x6f88e130 e0278}}＋新登记面 16 枚 extent 级登记不展开逐句（own-body 域窗沿留）{{0x6f249350 60B/21·0x6f3c64f0 37B/17·0x6f46eff0 75B/29·0x6f511fa0 6B/2·0x6f64c1e0 568B/167·0x6f65e170 283B/98·0x6f66e5f0 27B/8·0x6f671400 72B/21·0x6f673450 60B/18·0x6f677690 40B/10·0x6f677720 74B/23·0x6f67fa80 15B/6·0x6f67fb00 281B/81·0x6f67fd40 304B/98 seamless·0x6f67ff30 15B/6·0x6f680380 15B/6}}＝新宿主 7 件 extent 级 {{0x6f4ab820 185B/68·0x6f4c8fa0 595B/210·0x6f678380 438B/151·0x6f67ead0 190B/65·0x6f67edd0 100B/29 jmp+cc(12)·0x6f1fb050 27B/11·0x6f1fb270 25B/11}}＋既档宿主四件 join {{0x6f3dac10 542B/191＝NEWHOST9 R624 落档·0x6f3f0360 1418B/380＝NEWHOST9 R624 落档·0x6f3e4a20 553B/188＝NEWHOST9 R624 落档（本窗补 census 真头判据层·own-body 段级 HOST40 R626 join）·0x6f4f1140 310B/102＝R623 面一 e0340 具名七}}")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("四件身份/归属汇总＝①体①体②＝CPlayerWar3 域峰值/置位对偶双体（体① [ebx+0x64] 位域清族四臂含供给 max 内联＋占用 wrapper 0x6f23dac0＝R623 面一 0x6f526a70 族体同形第二/第三例·体② or 置位族与体① and 清族对偶·域词 UNPROVEN 不猜）②体③体④＝SEH 帧循环体对（[0x6f8f5050]/[0x6f8f50b0] scope 平行表项·尾调 0x6f358950＝R623 面四 CGameUI 刷新尾 caller 全谱闭第二/三 caller·域词 UNPROVEN）③勘正两件＝DOMAINW 子界 da4/ef4→真头 da0/ef0（census 直引判据·原文不回改）④新登记面 16 callee＋8 宿主 extent 级＋孤儿块 1 件＝域窗沿留")
A("消费侧互证＝R623 注记十四面一 15 站→12 宿主谱（0x6f656da4/0x6f677ef4 归容既钉）＋面四 0x6f358950 E8 caller 恰 2 {0x6f470f2d∈0x6f470e40/0x6f47175a∈0x6f471690}＝本窗逐句展开承其 PIN 零漂移")

A("")
A("== 沿留移交（R626 起·按需域窗） ==")
A("①新登记面 16 callee own-body 逐句＝域窗另刀②新宿主 7 件 own-body 逐句＝域窗另刀③嵌套对真头 0x6f67ead0 own-body 逐句（extent 本刀已钉·0x6f3e4a20 own-body 段级已由 HOST40 R626 join）＝域窗另刀④体①/体②域词面（[ebx+0x64] 位域语义/[ebx+0x250·0x254] 域/0x42544c46 4CC 语义）＝域词窗沿留⑤孤儿块运行期入口通道＝他机承原样⑥R624 沿留②③④（①已由 HOST40 R626 闭合）＋R623 沿留①②④（本刀③已闭合）承原样＝**R623 节沿留移交③「新归容宿主四件 own-body 逐句」就此闭合（勘正两件＋四体逐句＋census 三通道＋宿主谱最外覆盖＋孤儿块落档不落码）**")

A("")
A("== provenance ==")
A(f"探针 evidence/parsers/probe_e0335_domhost4_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·工作件 .local/domhost4-ev-r625/ 不入仓）＝{PASS}/{PASS + FAIL} SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"DOMHOST4" not in _old:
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
