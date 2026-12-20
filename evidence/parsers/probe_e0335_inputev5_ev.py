# -*- coding: utf-8 -*-
"""BATTLE-INPUTEV5 探针：R105 沿留③④⑤＝9d8c 注册时机静态链＋CUnitSet ctor 全清单与布局＋fire 终端观察者对 RTTI 全链与构造方五体（R591）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-camdeep-ev-r588/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_inputev4_ev.py [--write|--check]
"""
import hashlib
import json
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-inputev5-ev.txt"
SUMMARY_TAG = "INPUTEV5"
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
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9", b"\x56\x8b\xf2", b"\x8b\x4c\x24", b"\x6a\xff\x68")


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


def starts_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def walk(va, maxb=8192):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            if starts_prologue(nxt):
                note = "prologue"
                break
            j = cur
            seam = False
            for _ in range(24):
                if starts_prologue(data[j : j + 12]):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


IDX = {}
p = 0
while True:
    j = traw.find(b"\xe8", p)
    k = traw.find(b"\xe9", p)
    c = [x for x in (j, k) if x >= 0]
    if not c:
        break
    i = min(c)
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


def host_of(site):
    k = v2o(site)
    back = 0
    while k > v2o(tva) and back < 0x20000:
        if is_termin_before(k) and starts_prologue(data[k : k + 12]):
            cand = tva + (k - v2o(tva))
            ins, ext, _ = walk(cand)
            if ext[0] <= site < ext[1]:
                return {"host": cand, "extent": [hex(ext[0]), hex(ext[1])], "bytes": ext[1] - ext[0]}
        k -= 1
        back += 1
    return None


def u32(va):
    o = v2o(va)
    return int.from_bytes(data[o : o + 4], "little")


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "bodies": {
  "reset_09be30": {
   "start": "0x6f09be30",
   "end": "0x6f09bf7b",
   "bytes": 331,
   "count": 78,
   "sha": "5d3058f77be346a29301fd5d72a8ea75dfaa453bdf37e8f79e59f8e1f70ac45b",
   "boundary": "ret+cc(5)",
   "seq": [
    [
     "0x6f09be30",
     "push ebp"
    ],
    [
     "0x6f09be31",
     "mov ebp, esp"
    ],
    [
     "0x6f09be33",
     "push ecx"
    ],
    [
     "0x6f09be34",
     "cmp dword ptr [0x6fb662e4], 0"
    ],
    [
     "0x6f09be3b",
     "je 0x6f09bf75"
    ],
    [
     "0x6f09be41",
     "movss xmm0, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f09be46",
     "movss dword ptr [0x6fbb9dcc], xmm0"
    ],
    [
     "0x6f09be4e",
     "movss xmm0, dword ptr [0x6fbb9e14]"
    ],
    [
     "0x6f09be56",
     "movss dword ptr [0x6fbb9dd0], xmm0"
    ],
    [
     "0x6f09be5e",
     "mov dword ptr [0x6fbb9df4], 0"
    ],
    [
     "0x6f09be68",
     "mov dword ptr [0x6fbb9df8], 0"
    ],
    [
     "0x6f09be72",
     "call 0x6f0bd6b0"
    ],
    [
     "0x6f09be77",
     "call 0x6f099150"
    ],
    [
     "0x6f09be7c",
     "movss xmm0, dword ptr [0x6fbb9e18]"
    ],
    [
     "0x6f09be84",
     "xorps xmm1, xmm1"
    ],
    [
     "0x6f09be87",
     "ucomiss xmm0, xmm1"
    ],
    [
     "0x6f09be8a",
     "lahf"
    ],
    [
     "0x6f09be8b",
     "test ah, 0x44"
    ],
    [
     "0x6f09be8e",
     "jp 0x6f09bf18"
    ],
    [
     "0x6f09be94",
     "mov ecx, dword ptr [0x6fbb9d88]"
    ],
    [
     "0x6f09be9a",
     "test ecx, ecx"
    ],
    [
     "0x6f09be9c",
     "je 0x6f09bf75"
    ],
    [
     "0x6f09bea2",
     "push ecx"
    ],
    [
     "0x6f09bea3",
     "lea eax, [ebp + 0xc]"
    ],
    [
     "0x6f09bea6",
     "mov dword ptr [esp], 0"
    ],
    [
     "0x6f09bead",
     "push eax"
    ],
    [
     "0x6f09beae",
     "mov dword ptr [ebp + 0xc], 0"
    ],
    [
     "0x6f09beb5",
     "call 0x6f098c20"
    ],
    [
     "0x6f09beba",
     "movss xmm1, dword ptr [0x6f950d8c]"
    ],
    [
     "0x6f09bec2",
     "xorps xmm0, xmm0"
    ],
    [
     "0x6f09bec5",
     "fstp dword ptr [ebp - 4]"
    ],
    [
     "0x6f09bec8",
     "movss xmm2, dword ptr [ebp - 4]"
    ],
    [
     "0x6f09becd",
     "ucomiss xmm2, xmm0"
    ],
    [
     "0x6f09bed0",
     "lahf"
    ],
    [
     "0x6f09bed1",
     "test ah, 0x44"
    ],
    [
     "0x6f09bed4",
     "jnp 0x6f09bee7"
    ],
    [
     "0x6f09bed6",
     "movaps xmm0, xmm1"
    ],
    [
     "0x6f09bed9",
     "divss xmm0, xmm2"
    ],
    [
     "0x6f09bedd",
     "movss dword ptr [0x6fbb9e1c], xmm0"
    ],
    [
     "0x6f09bee5",
     "jmp 0x6f09bef1"
    ],
    [
     "0x6f09bee7",
     "mov dword ptr [0x6fbb9e1c], 0"
    ],
    [
     "0x6f09bef1",
     "mov eax, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f09bef4",
     "movd xmm0, eax"
    ],
    [
     "0x6f09bef8",
     "cvtdq2pd xmm0, xmm0"
    ],
    [
     "0x6f09befc",
     "shr eax, 0x1f"
    ],
    [
     "0x6f09beff",
     "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"
    ],
    [
     "0x6f09bf08",
     "cvtpd2ps xmm0, xmm0"
    ],
    [
     "0x6f09bf0c",
     "divss xmm1, xmm0"
    ],
    [
     "0x6f09bf10",
     "movss dword ptr [0x6fbb9e18], xmm1"
    ],
    [
     "0x6f09bf18",
     "mov ecx, dword ptr [0x6fbb9d88]"
    ],
    [
     "0x6f09bf1e",
     "test ecx, ecx"
    ],
    [
     "0x6f09bf20",
     "je 0x6f09bf75"
    ],
    [
     "0x6f09bf22",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f09bf24",
     "push 0x6fbb9dcc"
    ],
    [
     "0x6f09bf29",
     "call dword ptr [eax + 0x24]"
    ],
    [
     "0x6f09bf2c",
     "mov ecx, dword ptr [0x6fbb9d88]"
    ],
    [
     "0x6f09bf32",
     "test ecx, ecx"
    ],
    [
     "0x6f09bf34",
     "je 0x6f09bf59"
    ],
    [
     "0x6f09bf36",
     "push 0x6fb66308"
    ],
    [
     "0x6f09bf3b",
     "call 0x6f0996e0"
    ],
    [
     "0x6f09bf40",
     "test eax, eax"
    ],
    [
     "0x6f09bf42",
     "je 0x6f09bf59"
    ],
    [
     "0x6f09bf44",
     "cmp dword ptr [0x6fbb9d8c], eax"
    ],
    [
     "0x6f09bf4a",
     "je 0x6f09bf75"
    ],
    [
     "0x6f09bf4c",
     "mov ecx, eax"
    ],
    [
     "0x6f09bf4e",
     "call 0x6f09cf40"
    ],
    [
     "0x6f09bf53",
     "mov esp, ebp"
    ],
    [
     "0x6f09bf55",
     "pop ebp"
    ],
    [
     "0x6f09bf56",
     "ret 8"
    ],
    [
     "0x6f09bf59",
     "mov ecx, dword ptr [0x6fbb9d8c]"
    ],
    [
     "0x6f09bf5f",
     "test ecx, ecx"
    ],
    [
     "0x6f09bf61",
     "je 0x6f09bf6b"
    ],
    [
     "0x6f09bf63",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f09bf65",
     "call dword ptr [eax + 0x8c]"
    ],
    [
     "0x6f09bf6b",
     "mov dword ptr [0x6fbb9d8c], 0"
    ],
    [
     "0x6f09bf75",
     "mov esp, ebp"
    ],
    [
     "0x6f09bf77",
     "pop ebp"
    ],
    [
     "0x6f09bf78",
     "ret 8"
    ]
   ]
  },
  "cus_ctor_201830": {
   "start": "0x6f201830",
   "end": "0x6f20185e",
   "bytes": 46,
   "count": 11,
   "sha": "27fa500f3e6029acc677016e09372d981e3a2c73bec5703f87ec99ad47c951c9",
   "boundary": "ret+cc(2)",
   "seq": [
    [
     "0x6f201830",
     "mov dword ptr [ecx], 0x6f970764"
    ],
    [
     "0x6f201836",
     "lea eax, [ecx + 8]"
    ],
    [
     "0x6f201839",
     "mov dword ptr [eax], 0"
    ],
    [
     "0x6f20183f",
     "mov dword ptr [eax + 4], 0"
    ],
    [
     "0x6f201846",
     "mov dword ptr [eax], eax"
    ],
    [
     "0x6f201848",
     "not eax"
    ],
    [
     "0x6f20184a",
     "mov dword ptr [ecx + 0xc], eax"
    ],
    [
     "0x6f20184d",
     "mov eax, ecx"
    ],
    [
     "0x6f20184f",
     "mov dword ptr [ecx + 4], 0"
    ],
    [
     "0x6f201856",
     "mov dword ptr [ecx + 0x10], 0"
    ],
    [
     "0x6f20185d",
     "ret"
    ]
   ]
  },
  "cus_dtor_26f3f0": {
   "start": "0x6f26f3f0",
   "end": "0x6f26f476",
   "bytes": 134,
   "count": 44,
   "sha": "a8540f7f4c2f277cd89852ee8f8838c74295519a5213dd088caa9fed212b0391",
   "boundary": "ret+cc(10)",
   "seq": [
    [
     "0x6f26f3f0",
     "push ebp"
    ],
    [
     "0x6f26f3f1",
     "mov ebp, esp"
    ],
    [
     "0x6f26f3f3",
     "push -1"
    ],
    [
     "0x6f26f3f5",
     "push 0x6f8ccdeb"
    ],
    [
     "0x6f26f3fa",
     "mov eax, dword ptr fs:[0]"
    ],
    [
     "0x6f26f400",
     "push eax"
    ],
    [
     "0x6f26f401",
     "push ecx"
    ],
    [
     "0x6f26f402",
     "push esi"
    ],
    [
     "0x6f26f403",
     "mov eax, dword ptr [0x6fb6a774]"
    ],
    [
     "0x6f26f408",
     "xor eax, ebp"
    ],
    [
     "0x6f26f40a",
     "push eax"
    ],
    [
     "0x6f26f40b",
     "lea eax, [ebp - 0xc]"
    ],
    [
     "0x6f26f40e",
     "mov dword ptr fs:[0], eax"
    ],
    [
     "0x6f26f414",
     "mov esi, ecx"
    ],
    [
     "0x6f26f416",
     "mov dword ptr [ebp - 0x10], esi"
    ],
    [
     "0x6f26f419",
     "mov dword ptr [esi], 0x6f970764"
    ],
    [
     "0x6f26f41f",
     "mov dword ptr [ebp - 4], 0"
    ],
    [
     "0x6f26f426",
     "call 0x6f271890"
    ],
    [
     "0x6f26f42b",
     "lea ecx, [esi + 4]"
    ],
    [
     "0x6f26f42e",
     "call 0x6f22e580"
    ],
    [
     "0x6f26f433",
     "mov edx, dword ptr [esi + 8]"
    ],
    [
     "0x6f26f436",
     "test edx, edx"
    ],
    [
     "0x6f26f438",
     "je 0x6f26f466"
    ],
    [
     "0x6f26f43a",
     "mov ecx, dword ptr [esi + 0xc]"
    ],
    [
     "0x6f26f43d",
     "test ecx, ecx"
    ],
    [
     "0x6f26f43f",
     "jg 0x6f26f445"
    ],
    [
     "0x6f26f441",
     "not ecx"
    ],
    [
     "0x6f26f443",
     "jmp 0x6f26f44d"
    ],
    [
     "0x6f26f445",
     "lea eax, [esi + 8]"
    ],
    [
     "0x6f26f448",
     "sub eax, dword ptr [edx + 4]"
    ],
    [
     "0x6f26f44b",
     "add ecx, eax"
    ],
    [
     "0x6f26f44d",
     "mov dword ptr [ecx], edx"
    ],
    [
     "0x6f26f44f",
     "mov ecx, dword ptr [esi + 8]"
    ],
    [
     "0x6f26f452",
     "mov eax, dword ptr [esi + 0xc]"
    ],
    [
     "0x6f26f455",
     "mov dword ptr [ecx + 4], eax"
    ],
    [
     "0x6f26f458",
     "mov dword ptr [esi + 8], 0"
    ],
    [
     "0x6f26f45f",
     "mov dword ptr [esi + 0xc], 0"
    ],
    [
     "0x6f26f466",
     "mov ecx, dword ptr [ebp - 0xc]"
    ],
    [
     "0x6f26f469",
     "mov dword ptr fs:[0], ecx"
    ],
    [
     "0x6f26f470",
     "pop ecx"
    ],
    [
     "0x6f26f471",
     "pop esi"
    ],
    [
     "0x6f26f472",
     "mov esp, ebp"
    ],
    [
     "0x6f26f474",
     "pop ebp"
    ],
    [
     "0x6f26f475",
     "ret"
    ]
   ]
  },
  "fire_slot4_304cb0": {
   "start": "0x6f304cb0",
   "end": "0x6f304cdb",
   "bytes": 43,
   "count": 18,
   "sha": "2eaf4f448f3e9865a08ca1936e8ed6627f177394b886831e3b8d77b780a7e7a2",
   "boundary": "ret+cc(5)",
   "seq": [
    [
     "0x6f304cb0",
     "push ebp"
    ],
    [
     "0x6f304cb1",
     "mov ebp, esp"
    ],
    [
     "0x6f304cb3",
     "push esi"
    ],
    [
     "0x6f304cb4",
     "mov esi, ecx"
    ],
    [
     "0x6f304cb6",
     "call 0x6f302e80"
    ],
    [
     "0x6f304cbb",
     "test byte ptr [ebp + 8], 1"
    ],
    [
     "0x6f304cbf",
     "je 0x6f304cd4"
    ],
    [
     "0x6f304cc1",
     "test esi, esi"
    ],
    [
     "0x6f304cc3",
     "je 0x6f304cd4"
    ],
    [
     "0x6f304cc5",
     "push 0"
    ],
    [
     "0x6f304cc7",
     "push -1"
    ],
    [
     "0x6f304cc9",
     "push 0x6f950b70"
    ],
    [
     "0x6f304cce",
     "push esi"
    ],
    [
     "0x6f304ccf",
     "call 0x6f1205ce"
    ],
    [
     "0x6f304cd4",
     "mov eax, esi"
    ],
    [
     "0x6f304cd6",
     "pop esi"
    ],
    [
     "0x6f304cd7",
     "pop ebp"
    ],
    [
     "0x6f304cd8",
     "ret 4"
    ]
   ]
  },
  "cb_slot4_0562e0": {
   "start": "0x6f0562e0",
   "end": "0x6f0562f3",
   "bytes": 19,
   "count": 9,
   "sha": "b9a27e37a72d86c88221eb246de89e28e4611cdd58ef5837f008cb3f28e984b4",
   "boundary": "ret+cc(12)",
   "seq": [
    [
     "0x6f0562e0",
     "push ebp"
    ],
    [
     "0x6f0562e1",
     "mov ebp, esp"
    ],
    [
     "0x6f0562e3",
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     "0x6f0562e6",
     "mov edx, dword ptr [ecx]"
    ],
    [
     "0x6f0562e8",
     "push eax"
    ],
    [
     "0x6f0562e9",
     "push dword ptr [eax + 8]"
    ],
    [
     "0x6f0562ec",
     "call dword ptr [edx + 0x14]"
    ],
    [
     "0x6f0562ef",
     "pop ebp"
    ],
    [
     "0x6f0562f0",
     "ret 4"
    ]
   ]
  },
  "selctor_26ed70": {
   "start": "0x6f26ed70",
   "end": "0x6f26ef32",
   "bytes": 450,
   "count": 89,
   "sha": "85dfdbf1061778561cd5d9f12605e21ddcf815d9b08f9bbdb7494466c89013c2",
   "boundary": "ret+cc(12)",
   "seq": [
    [
     "0x6f26ed70",
     "push ebp"
    ],
    [
     "0x6f26ed71",
     "mov ebp, esp"
    ],
    [
     "0x6f26ed73",
     "push -1"
    ],
    [
     "0x6f26ed75",
     "push 0x6f8ccc62"
    ],
    [
     "0x6f26ed7a",
     "mov eax, dword ptr fs:[0]"
    ],
    [
     "0x6f26ed80",
     "push eax"
    ],
    [
     "0x6f26ed81",
     "sub esp, 0x18"
    ],
    [
     "0x6f26ed84",
     "push esi"
    ],
    [
     "0x6f26ed85",
     "mov eax, dword ptr [0x6fb6a774]"
    ],
    [
     "0x6f26ed8a",
     "xor eax, ebp"
    ],
    [
     "0x6f26ed8c",
     "push eax"
    ],
    [
     "0x6f26ed8d",
     "lea eax, [ebp - 0xc]"
    ],
    [
     "0x6f26ed90",
     "mov dword ptr fs:[0], eax"
    ],
    [
     "0x6f26ed96",
     "mov esi, ecx"
    ],
    [
     "0x6f26ed98",
     "mov dword ptr [ebp - 0x10], esi"
    ],
    [
     "0x6f26ed9b",
     "lea eax, [esi + 8]"
    ],
    [
     "0x6f26ed9e",
     "mov dword ptr [eax], 0"
    ],
    [
     "0x6f26eda4",
     "mov dword ptr [eax + 4], 0"
    ],
    [
     "0x6f26edab",
     "mov dword ptr [eax], eax"
    ],
    [
     "0x6f26edad",
     "not eax"
    ],
    [
     "0x6f26edaf",
     "mov dword ptr [esi + 4], 0"
    ],
    [
     "0x6f26edb6",
     "mov dword ptr [esi + 0xc], eax"
    ],
    [
     "0x6f26edb9",
     "mov dword ptr [esi + 0x10], 0"
    ],
    [
     "0x6f26edc0",
     "push 0x6f26f3f0"
    ],
    [
     "0x6f26edc5",
     "push 0x6f201830"
    ],
    [
     "0x6f26edca",
     "push 0xa"
    ],
    [
     "0x6f26edcc",
     "push 0x14"
    ],
    [
     "0x6f26edce",
     "lea eax, [esi + 0x14]"
    ],
    [
     "0x6f26edd1",
     "mov dword ptr [ebp - 4], 0"
    ],
    [
     "0x6f26edd8",
     "push eax"
    ],
    [
     "0x6f26edd9",
     "mov dword ptr [esi], 0x6f974a08"
    ],
    [
     "0x6f26eddf",
     "call 0x6f771ab4"
    ],
    [
     "0x6f26ede4",
     "push 0x6f26f3f0"
    ],
    [
     "0x6f26ede9",
     "push 0x6f201830"
    ],
    [
     "0x6f26edee",
     "push 0xa"
    ],
    [
     "0x6f26edf0",
     "push 0x14"
    ],
    [
     "0x6f26edf2",
     "lea eax, [esi + 0xdc]"
    ],
    [
     "0x6f26edf8",
     "mov byte ptr [ebp - 4], 1"
    ],
    [
     "0x6f26edfc",
     "push eax"
    ],
    [
     "0x6f26edfd",
     "call 0x6f771ab4"
    ],
    [
     "0x6f26ee02",
     "mov dword ptr [esi + 0x1a4], 0"
    ],
    [
     "0x6f26ee0c",
     "mov dword ptr [esi + 0x1a8], 0"
    ],
    [
     "0x6f26ee16",
     "lea eax, [esi + 0x1b4]"
    ],
    [
     "0x6f26ee1c",
     "mov dword ptr [eax], 0"
    ],
    [
     "0x6f26ee22",
     "mov dword ptr [eax + 4], 0"
    ],
    [
     "0x6f26ee29",
     "mov dword ptr [eax], eax"
    ],
    [
     "0x6f26ee2b",
     "not eax"
    ],
    [
     "0x6f26ee2d",
     "mov dword ptr [esi + 0x1b0], 0"
    ],
    [
     "0x6f26ee37",
     "mov dword ptr [esi + 0x1b8], eax"
    ],
    [
     "0x6f26ee3d",
     "mov dword ptr [esi + 0x1bc], 0"
    ],
    [
     "0x6f26ee47",
     "lea eax, [esi + 0x1cc]"
    ],
    [
     "0x6f26ee4d",
     "mov dword ptr [esi + 0x1c0], 0"
    ],
    [
     "0x6f26ee57",
     "mov dword ptr [esi + 0x1c4], 0x6f970764"
    ],
    [
     "0x6f26ee61",
     "mov dword ptr [eax], 0"
    ],
    [
     "0x6f26ee67",
     "mov dword ptr [eax + 4], 0"
    ],
    [
     "0x6f26ee6e",
     "mov dword ptr [eax], eax"
    ],
    [
     "0x6f26ee70",
     "not eax"
    ],
    [
     "0x6f26ee72",
     "mov dword ptr [esi + 0x1c8], 0"
    ],
    [
     "0x6f26ee7c",
     "mov dword ptr [esi + 0x1d0], eax"
    ],
    [
     "0x6f26ee82",
     "mov dword ptr [esi + 0x1d4], 0"
    ],
    [
     "0x6f26ee8c",
     "mov dword ptr [esi + 0x1d8], 0"
    ],
    [
     "0x6f26ee96",
     "mov dword ptr [esi + 0x1e0], 0"
    ],
    [
     "0x6f26eea0",
     "mov dword ptr [esi + 0x1e4], 0"
    ],
    [
     "0x6f26eeaa",
     "mov dword ptr [esi + 0x1e8], 0x6f970764"
    ],
    [
     "0x6f26eeb4",
     "lea eax, [esi + 0x1f0]"
    ],
    [
     "0x6f26eeba",
     "mov dword ptr [eax], 0"
    ],
    [
     "0x6f26eec0",
     "mov dword ptr [eax + 4], 0"
    ],
    [
     "0x6f26eec7",
     "mov dword ptr [eax], eax"
    ],
    [
     "0x6f26eec9",
     "not eax"
    ],
    [
     "0x6f26eecb",
     "mov dword ptr [esi + 0x1f4], eax"
    ],
    [
     "0x6f26eed1",
     "lea eax, [esi + 0x200]"
    ],
    [
     "0x6f26eed7",
     "mov dword ptr [esi + 0x1ec], 0"
    ],
    [
     "0x6f26eee1",
     "mov dword ptr [esi + 0x1f8], 0"
    ],
    [
     "0x6f26eeeb",
     "mov dword ptr [eax], 0"
    ],
    [
     "0x6f26eef1",
     "mov dword ptr [eax + 4], 0"
    ],
    [
     "0x6f26eef8",
     "mov dword ptr [eax], eax"
    ],
    [
     "0x6f26eefa",
     "not eax"
    ],
    [
     "0x6f26eefc",
     "mov dword ptr [esi + 0x204], eax"
    ],
    [
     "0x6f26ef02",
     "mov eax, esi"
    ],
    [
     "0x6f26ef04",
     "mov dword ptr [esi + 0x1fc], 0"
    ],
    [
     "0x6f26ef0e",
     "mov dword ptr [esi + 0x208], 0"
    ],
    [
     "0x6f26ef18",
     "mov dword ptr [esi + 0x20c], 0"
    ],
    [
     "0x6f26ef22",
     "mov ecx, dword ptr [ebp - 0xc]"
    ],
    [
     "0x6f26ef25",
     "mov dword ptr fs:[0], ecx"
    ],
    [
     "0x6f26ef2c",
     "pop ecx"
    ],
    [
     "0x6f26ef2d",
     "pop esi"
    ],
    [
     "0x6f26ef2e",
     "mov esp, ebp"
    ],
    [
     "0x6f26ef30",
     "pop ebp"
    ],
    [
     "0x6f26ef31",
     "ret"
    ]
   ]
  }
 },
 "cus_refs": [
  {
   "site": "0x6f20072a",
   "text": "pop es",
   "host": "0x6f2006c0"
  },
  {
   "site": "0x6f201832",
   "text": "pop es",
   "host": null
  },
  {
   "site": "0x6f26e9ac",
   "text": "pop es",
   "host": "0x6f26e920"
  },
  {
   "site": "0x6f26ee5d",
   "text": "pop es",
   "host": "0x6f26ed70"
  },
  {
   "site": "0x6f26eeb0",
   "text": "pop es",
   "host": "0x6f26ed70"
  },
  {
   "site": "0x6f26ef53",
   "text": "pop es",
   "host": null
  },
  {
   "site": "0x6f26f41b",
   "text": "pop es",
   "host": "0x6f26f3f0"
  },
  {
   "site": "0x6f270387",
   "text": "pop es",
   "host": "0x6f2701c0"
  },
  {
   "site": "0x6f2703db",
   "text": "pop es",
   "host": "0x6f2701c0"
  },
  {
   "site": "0x6f270564",
   "text": "pop es",
   "host": "0x6f2701c0"
  },
  {
   "site": "0x6f2707f7",
   "text": "pop es",
   "host": "0x6f270630"
  },
  {
   "site": "0x6f27084b",
   "text": "pop es",
   "host": "0x6f270630"
  },
  {
   "site": "0x6f2709d4",
   "text": "pop es",
   "host": "0x6f270630"
  },
  {
   "site": "0x6f272f0b",
   "text": "pop es",
   "host": "0x6f272e10"
  },
  {
   "site": "0x6f27338a",
   "text": "pop es",
   "host": "0x6f273350"
  }
 ],
 "cus_refs_n": 15,
 "setter_09cf40": {
  "e8": [
   "0x6f09bf4e"
  ],
  "e9": [],
  "pairs": [
   {
    "site": "0x6f09bf4e",
    "host": "0x6f09be30",
    "bytes": 331
   }
  ]
 },
 "n9920_callers": [
  {
   "site": "0x6f1c2ce1",
   "host": null,
   "bytes": null
  },
  {
   "site": "0x6f2b5041",
   "host": "0x6f2b4fd0",
   "bytes": 167
  },
  {
   "site": "0x6f359ec4",
   "host": null,
   "bytes": null
  },
  {
   "site": "0x6f7033f3",
   "host": null,
   "bytes": null
  }
 ],
 "observers": {
  "CNetObserver": {
   "name": ".?AVCNetObserver@@",
   "name_va": "0x6fb8c428",
   "td": "0x6fb8c420",
   "col": "0x6fa85354",
   "vts": [
    "0x6f987010"
   ],
   "ctors": [
    {
     "vt": "0x6f987010",
     "site": "0x6f3020de",
     "text": "mov dword ptr [ebx], 0x6f987010",
     "host": "0x6f3020b0",
     "bytes": 148
    },
    {
     "vt": "0x6f987010",
     "site": "0x6f303ecd",
     "text": "mov dword ptr [ebx], 0x6f987010",
     "host": "0x6f303ea0",
     "bytes": 251
    }
   ],
   "slots": {
    "0x6f987010": [
     "0x6f306ba0",
     "0x6fa853ec",
     "0x6f30ca60",
     "0x6f30cba0",
     "0x6f304cb0",
     "0x6f3079b0"
    ]
   }
  },
  "CallbackObserver": {
   "name": ".?AVCallbackObserver@CNetObserver@@",
   "name_va": "0x6fb8c2fc",
   "td": "0x6fb8c2f4",
   "col": "0x6fa8539c",
   "vts": [
    "0x6f986ff4"
   ],
   "ctors": [
    {
     "vt": "0x6f986ff4",
     "site": "0x6f302468",
     "text": "mov dword ptr [esi], 0x6f986ff4",
     "host": "0x6f302460",
     "bytes": 46
    },
    {
     "vt": "0x6f986ff4",
     "site": "0x6f30c45d",
     "text": "mov dword ptr [esi], 0x6f986ff4",
     "host": "0x6f30c410",
     "bytes": 131
    },
    {
     "vt": "0x6f986ff4",
     "site": "0x6f311a2f",
     "text": "mov dword ptr [esi], 0x6f986ff4",
     "host": "0x6f3119c0",
     "bytes": 277
    }
   ],
   "slots": {
    "0x6f986ff4": [
     "0x6f031fb0",
     "0x6f306d70",
     "0x6f056af0",
     "0x6f30fee0",
     "0x6f0562e0",
     "0x6f056300"
    ]
   }
  }
 },
 "ctor_callers": {
  "0x6f3020b0": {
   "e8": [
    {
     "site": "0x6f30218a",
     "host": "0x6f302160"
    }
   ],
   "e9": []
  },
  "0x6f303ea0": {
   "e8": [
    {
     "site": "0x6f30402f",
     "host": "0x6f303fb0"
    },
    {
     "site": "0x6f306ba6",
     "host": "0x6f306ba0"
    }
   ],
   "e9": [
    {
     "site": "0x6f8d6893",
     "host": null
    },
    {
     "site": "0x6f8d6ad3",
     "host": null
    }
   ]
  },
  "0x6f302460": {
   "e8": [],
   "e9": []
  },
  "0x6f30c410": {
   "e8": [],
   "e9": []
  },
  "0x6f3119c0": {
   "e8": [
    {
     "site": "0x6f30ed4a",
     "host": "0x6f30ed20"
    }
   ],
   "e9": []
  }
 },
 "cus_vt_write": [
  {
   "site": "0x6f201830",
   "text": "mov dword ptr [ecx], 0x6f970764",
   "host": null,
   "bytes": null
  },
  {
   "site": "0x6f26ee57",
   "text": "mov dword ptr [esi + 0x1c4], 0x6f970764",
   "host": "0x6f26ed70",
   "bytes": 450
  },
  {
   "site": "0x6f26eeaa",
   "text": "mov dword ptr [esi + 0x1e8], 0x6f970764",
   "host": "0x6f26ed70",
   "bytes": 450
  },
  {
   "site": "0x6f26f419",
   "text": "mov dword ptr [esi], 0x6f970764",
   "host": "0x6f26f3f0",
   "bytes": 134
  }
 ]
}''')


lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("INPUTEV5 G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R105 沿留③④⑤（slot5/9d8c 时机静态残余／CUnitSet ctor 全清单与布局／fire 终端观察者对构造方与身份）")

# ---------- G1 六体 ----------
A("")
A("== G1 体界 ==")
BOD = {}
for name in ("reset_09be30", "cus_ctor_201830", "cus_dtor_26f3f0", "fire_slot4_304cb0", "cb_slot4_0562e0", "selctor_26ed70"):
    pb = P["bodies"][name]
    va = int(pb["start"], 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    seq = [[hex(a), t] for a, n, t in ins]
    ok = hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"] and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"] and seq == pb["seq"]
    check(f"G1 {name} {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']} 全 SEQ", ok)
    BOD[name] = seq
    A(name + "＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"])

# ---------- G2 CUnitSet ctor 全清单 ----------
A("")
A("== G2 CUnitSet ctor 全清单与布局（④） ==")
refs = P["cus_refs"]
got_refs = []
p2 = 0
while True:
    j = traw.find(struct.pack("<I", 0x6F970764), p2)
    if j < 0:
        break
    p2 = j + 1
    site = tva + j
    o = v2o(site)
    it = next(md.disasm(data[o : o + 16], site), None)
    h = host_of(site)
    got_refs.append({"site": hex(site), "text": f"{it.mnemonic} {it.op_str}".rstrip() if it else "?", "host": hex(h["host"]) if h else None})
check(f"G2 vt 0x6f970764 全镜像 imm32 引用恰 {P['cus_refs_n']} 站（e0335 Q5「写站 15」join）", got_refs == refs)
cw = P["cus_vt_write"]
got_c7 = []
p2 = 0
while True:
    j = traw.find(struct.pack("<I", 0x6F970764), p2)
    if j < 0:
        break
    p2 = j + 1
    for back in (2, 6):
        st = j - back
        if st < 0:
            continue
        if traw[st] == 0xC7:
            ok2 = (back == 2 and traw[st + 1] in (0x06, 0x07, 0x05, 0x03, 0x01)) or (back == 6 and (traw[st + 1] >> 6) == 2 and ((traw[st + 1] >> 3) & 7) == 0)
            if ok2:
                o = v2o(tva + st)
                it = next(md.disasm(data[o : o + 16], tva + st), None)
                h = host_of(tva + st)
                got_c7.append({"site": hex(tva + st), "text": f"{it.mnemonic} {it.op_str}".rstrip() if it else "?", "host": hex(h["host"]) if h else None, "bytes": h["bytes"] if h else None})
            break
check(f"G2 C7 vt 写站恰 {len(cw)}＝独立裸 ctor 0x6f201830＋CSelectionWar3 ctor 内嵌双实例 [+0x1c4]/[+0x1e8]＋重初始化形 0x6f26f419", got_c7 == cw)
ctor = BOD["cus_ctor_201830"]
check("G2 独立 ctor 布局（[+0]=vt 站 0x6f201830／+8 自环 mov [eax],eax／+0xc not−1／+4/+0x10 零）", ["0x6f201830", "mov dword ptr [ecx], 0x6f970764"] in ctor and ["0x6f201846", "mov dword ptr [eax], eax"] in ctor and ["0x6f20184a", "mov dword ptr [ecx + 0xc], eax"] in ctor and ["0x6f20184f", "mov dword ptr [ecx + 4], 0"] in ctor and ["0x6f201856", "mov dword ptr [ecx + 0x10], 0"] in ctor)
check("G2 cc 墙环绕裸入口（prev byte=cc＝非标序言族·host_of 拒＝机器信号）", rd(0x6F201830 - 1, 1) == b"\xcc")

# ---------- G3 9d8c 时机链（③静态残余） ----------
A("")
A("== G3 [0x6fbb9d8c] 注册时机静态链（③） ==")
sc = P["setter_09cf40"]["pairs"]
check("G3 setter FUN_6f09cf40 caller E8 恰 1＝0x6f09bf4e∈FUN_6f09be30（复位驱动体）", len(sc) == 1 and sc[0]["host"] == "0x6f09be30" and sc[0]["site"] == "0x6f09bf4e")
tb = BOD["reset_09be30"]
check("G3 09be30 门链（[0x6fb662e4] 门站＋9dcc 写站）", ["0x6f09be34", "cmp dword ptr [0x6fb662e4], 0"] in tb and ["0x6f09be46", "movss dword ptr [0x6fbb9dcc], xmm0"] in tb)
check("G3 setter 站体级（0x6f09bf4e call 0x6f09cf40）", ["0x6f09bf4e", "call 0x6f09cf40"] in tb)
n920 = P["n9920_callers"]
got920 = []
for s in e8c(0x6F099920):
    h = host_of(s)
    got920.append({"site": hex(s), "host": hex(h["host"]) if h else None, "bytes": h["bytes"] if h else None})
check("G3 FUN_6f099920 caller E8 恰 4（1 归容 0x6f2b4fd0 net 域 167B＋3 非标序言未归容登记）", got920 == n920)

# ---------- G4 观察者两链（⑤） ----------
A("")
A("== G4 fire 终端观察者对身份与构造方（⑤） ==")
for nm in ("CNetObserver", "CallbackObserver"):
    e = P["observers"][nm]
    td = int(e["td"], 16)
    cols = []
    for nm2, sva, v, raw, rs in secs:
        blob = data[raw : raw + rs]
        for patv in (struct.pack("<I", td), struct.pack("<I", td - base)):
            q = 0
            while True:
                jj = blob.find(patv, q)
                if jj < 0:
                    break
                q = jj + 1
                cols.append(sva + jj - 12)
    vcol = None
    for c in sorted(cols):
        sigb = rd(c, 4)
        if sigb and int.from_bytes(sigb, "little") in (0, 1):
            vcol = c
            break
    check(f"G4 {nm} TD {e['td']}（名 {e['name']}）→COL {e['col']}（sig0/1 唯一）", vcol is not None and hex(vcol) == e["col"])
    vts = set()
    if vcol:
        for nm2, sva, v, raw, rs in secs:
            blob = data[raw : raw + rs]
            q = 0
            while True:
                jj = blob.find(struct.pack("<I", vcol), q)
                if jj < 0:
                    break
                q = jj + 1
                vts.add(sva + jj + 4)
    check(f"G4 {nm} vt {e['vts']}（唯一）", [hex(x) for x in sorted(vts)] == e["vts"])
    slots = struct.unpack("<6I", rd(int(e["vts"][0], 16), 24))
    check(f"G4 {nm} vt slots[0..5]", [hex(x) for x in slots] == e["slots"][e["vts"][0]])
    ctors = []
    for vt in sorted(vts):
        pp = 0
        while True:
            j = traw.find(struct.pack("<I", vt), pp)
            if j < 0:
                break
            pp = j + 1
            for back in (2, 6):
                st = j - back
                if st < 0:
                    continue
                if traw[st] == 0xC7:
                    ok2 = (back == 2 and traw[st + 1] in (0x06, 0x07, 0x05, 0x03, 0x01)) or (back == 6 and (traw[st + 1] >> 6) == 2 and ((traw[st + 1] >> 3) & 7) == 0)
                    if ok2:
                        o = v2o(tva + st)
                        it = next(md.disasm(data[o : o + 16], tva + st), None)
                        h = host_of(tva + st)
                        ctors.append({"vt": hex(vt), "site": hex(tva + st), "text": f"{it.mnemonic} {it.op_str}".rstrip() if it else "?", "host": hex(h["host"]) if h else None, "bytes": h["bytes"] if h else None})
                    break
    check(f"G4 {nm} ctor 站恰 {len(e['ctors'])}", ctors == e["ctors"])

# ---------- G5 五构造体 caller 谱 ----------
cc = P["ctor_callers"]
got_cc = {}
for tgt in (0x6F3020B0, 0x6F303EA0, 0x6F302460, 0x6F30C410, 0x6F3119C0):
    res = []
    for s in e8c(tgt):
        h = host_of(s)
        res.append({"site": hex(s), "host": hex(h["host"]) if h else None})
    res9 = []
    for s in e9c(tgt):
        h = host_of(s)
        res9.append({"site": hex(s), "host": hex(h["host"]) if h else None})
    got_cc[hex(tgt)] = {"e8": res, "e9": res9}
check("G5 五构造体 caller 谱（3020b0←302160／303ea0←303fb0＋slot0 自族 306ba0＋E9 2／302460·30c410 零直调／3119c0←30ed20）", got_cc == cc)

# ---------- summary ----------
A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("③slot5 注册序＝EV3 12 站全表＋W2 键表容器落码既档闭（引用即闭·本窗零新增）；[0x6fbb9d8c] 常驻目标注册时机＝静态链三层闭合（FUN_6f099920（caller E8 恰 4＝{0x6f2b4fd0 net 域 167B 归容＋3 非标序言未归容登记}）→FUN_6f09be30（331B/78 复位驱动：[0x6fb662e4] 门→9dcc/9dd0 浮写→9df4/9df8 零清→双 call→9d88 门→setter 唯一 caller 站 0x6f09bf4e）→setter FUN_6f09cf40（e0335 既档 slot34/35 通知对）＝常驻目标身份＝沿留〔运行期调用序承原样〕）")
A("④CUnitSet＝全镜像 imm32 引用恰 15＝e0335 Q5「写站 15」join；C7 vt 写站恰 4＝ctor 全清单＝{独立裸 ctor FUN_6f201830 46B/11（cc 墙环绕·布局 [+0]=vt／+4=0／+8=自环链头 mov [eax],eax／+0xc=−1 not 形／+0x10=0）＋CSelectionWar3 ctor FUN_6f26ed70 450B/89（Q5 既档 join）内嵌双实例 [+0x1c4]/[+0x1e8]（站 0x6f26ee57/0x6f26eeaa）＋FUN_6f26f3f0 134B/44（vt 写站 0x6f26f419＝重初始化形·SEH+GS cookie 0x6fb6a774+slot3 调用+链释放＝Q5「dtor」定性复核对合）}＝R105④「CUnitSet 独立 ctor 全清单与布局」闭（全布局逐站读域＝沿留收窄至写站面已闭）")
A("⑤fire 终端观察者对＝RTTI 全链在档＝e0250:324「孤儿 RTTI 负观察」勘正候选坐实翻案（其窗 TD 值＝名串片段非 TD 基址·COL 扫描假阴）：CNetObserver（TD 0x6fb8c420 .?AVCNetObserver@@→COL 0x6fa85354→vt 0x6f987010 slots {slot0=0x6f306ba0（内 call 303ea0＝自族二次构造形）·slot4=fire 入口 FUN_6f304cb0 43B/18}）＋CallbackObserver@CNetObserver（TD 0x6fb8c2f4→COL 0x6fa8539c→vt 0x6f986ff4 slots {slot0=0x6f031fb0 TRefCnt·slot2=FUN_6f056af0＝e0335 EV3 既档注册体·slot5=FUN_6f056300＝EV3 既档 slot5 包装·slot4=FUN_6f0562e0 19B/9}）＝观察者对（逐发送者记录 +4/+0x10）类身份闭＝注册体系（EV3 既档）承载类即 CallbackObserver·fire 派发类即 CNetObserver")
A("构造方五体＝{FUN_6f3020b0（←唯一 caller FUN_6f302160）／FUN_6f303ea0（←FUN_6f303fb0＋CNetObserver slot0 306ba0 自族形＋E9 2）／FUN_6f302460（零直调＝表项驱动沿留）／FUN_6f30c410（零直调＝同）／FUN_6f3119c0（←FUN_6f30ed20）}＝R105⑤「观察者对构造方与身份」闭（挂接站 record+4/+0x10 写站＝沿留·候选会话构造族）")
A("")
A("== 沿留移交（R592 起·按需域窗） ==")
A("①常驻目标对象身份（9d8c 值域）＝②FUN_6f099920 三非标站归容（0x6f1c2ce1/0x6f359ec4/0x6f7033f3）③FUN_6f356480/302160/303fb0/30ed20 上溯（会话构造族·观察者挂接站 record+4/+0x10 写站）④CUnitSet 全布局读站域⑤302460/30c410 表项驱动通道⑥[vt+0x378] 槽体＝e0310 U-S7 维持⑦运行期件＝R585 UNPROVEN②③承原样（他机）")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_inputev5_ev.py（builder build_probe_ev5.py→pin_facts5.json＋recon7 机械注入·工作件 .local/battle-camdeep-ev-r588/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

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
