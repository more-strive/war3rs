# -*- coding: utf-8 -*-
"""BATTLE-SLOT5REG-EV 探针：R620③ 真身面＝Build/Train 族内未闭 callee own-body 体级（R621·转写偏差第四例登记·任务书面系 R105 旧节文案已被 R591/世系消费）。
24 空洞体全 SEQ＋9 族体 R607 committed PIN live join＋10 已闭 callee extent live join＋
9 类 vtable slot208/209 槽值 join＋二级 callee census 49 枚 docs extent 分区＋常量/门形断言。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-slot5reg-ev-r621/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_slot5reg_ev.py [--write|--check]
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
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-slot5reg-ev.txt"
R607_PROBE = ROOT + "/" + "evidence/parsers/probe_e0335_ovr340_ev.py"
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


def u32(va):
    o = v2o(va)
    return int.from_bytes(data[o: o + 4], "little")


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def walk(va, maxb=16384):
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


P = json.loads(r'''
{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "fam9": {
  "0x6f526920": {
   "start": "0x6f526920",
   "end": "0x6f5269c8",
   "bytes": 168,
   "count": 64,
   "boundary": "ret+cc(8)",
   "sha": "e7290f9aadfc18f6685431ab081fb8442970744cae79bfe34da1d745db0241c7",
   "head8": "558bec83ec185657",
   "seq": [
    [
     "0x6f526920",
     "push ebp"
    ],
    [
     "0x6f526921",
     "mov ebp, esp"
    ],
    [
     "0x6f526923",
     "sub esp, 0x18"
    ],
    [
     "0x6f526926",
     "push esi"
    ],
    [
     "0x6f526927",
     "push edi"
    ],
    [
     "0x6f526928",
     "mov edi, ecx"
    ],
    [
     "0x6f52692a",
     "mov ecx, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f52692d",
     "call 0x6f3fb400"
    ],
    [
     "0x6f526932",
     "mov esi, dword ptr [edi + 0x30]"
    ],
    [
     "0x6f526935",
     "test esi, esi"
    ],
    [
     "0x6f526937",
     "jne 0x6f526942"
    ],
    [
     "0x6f526939",
     "mov ecx, edi"
    ],
    [
     "0x6f52693b",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526940",
     "mov esi, eax"
    ],
    [
     "0x6f526942",
     "mov edx, dword ptr [esi]"
    ],
    [
     "0x6f526944",
     "lea eax, [ebp - 0x18]"
    ],
    [
     "0x6f526947",
     "push eax"
    ],
    [
     "0x6f526948",
     "mov ecx, esi"
    ],
    [
     "0x6f52694a",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f526950",
     "mov ecx, eax"
    ],
    [
     "0x6f526952",
     "call 0x6f03b720"
    ],
    [
     "0x6f526957",
     "mov eax, dword ptr [ebp - 0x18]"
    ],
    [
     "0x6f52695a",
     "lea ecx, [ebp - 8]"
    ],
    [
     "0x6f52695d",
     "push 0"
    ],
    [
     "0x6f52695f",
     "push -1"
    ],
    [
     "0x6f526961",
     "push 0"
    ],
    [
     "0x6f526963",
     "push 0"
    ],
    [
     "0x6f526965",
     "push 0"
    ],
    [
     "0x6f526967",
     "push -1"
    ],
    [
     "0x6f526969",
     "mov dword ptr [ebp - 0xc], eax"
    ],
    [
     "0x6f52696c",
     "mov eax, dword ptr [ebp - 0x14]"
    ],
    [
     "0x6f52696f",
     "push 1"
    ],
    [
     "0x6f526971",
     "mov dword ptr [ebp - 8], eax"
    ],
    [
     "0x6f526974",
     "mov eax, dword ptr [ebp - 0x10]"
    ],
    [
     "0x6f526977",
     "push 1"
    ],
    [
     "0x6f526979",
     "push ecx"
    ],
    [
     "0x6f52697a",
     "mov dword ptr [ebp - 4], eax"
    ],
    [
     "0x6f52697d",
     "lea ecx, [ebp - 0xc]"
    ],
    [
     "0x6f526980",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f526982",
     "push ecx"
    ],
    [
     "0x6f526983",
     "mov ecx, esi"
    ],
    [
     "0x6f526985",
     "call dword ptr [eax + 0x180]"
    ],
    [
     "0x6f52698b",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f52698d",
     "mov ecx, esi"
    ],
    [
     "0x6f52698f",
     "push 1"
    ],
    [
     "0x6f526991",
     "push 1"
    ],
    [
     "0x6f526993",
     "push 0"
    ],
    [
     "0x6f526995",
     "push 0"
    ],
    [
     "0x6f526997",
     "push 0x6fbb81d4"
    ],
    [
     "0x6f52699c",
     "push 0x6fbb81d4"
    ],
    [
     "0x6f5269a1",
     "push dword ptr [ebp + 8]"
    ],
    [
     "0x6f5269a4",
     "push 0"
    ],
    [
     "0x6f5269a6",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f5269ac",
     "mov edx, eax"
    ],
    [
     "0x6f5269ae",
     "mov ecx, 0xd0038"
    ],
    [
     "0x6f5269b3",
     "call 0x6f67e640"
    ],
    [
     "0x6f5269b8",
     "push eax"
    ],
    [
     "0x6f5269b9",
     "mov ecx, esi"
    ],
    [
     "0x6f5269bb",
     "call 0x6f674540"
    ],
    [
     "0x6f5269c0",
     "pop edi"
    ],
    [
     "0x6f5269c1",
     "pop esi"
    ],
    [
     "0x6f5269c2",
     "mov esp, ebp"
    ],
    [
     "0x6f5269c4",
     "pop ebp"
    ],
    [
     "0x6f5269c5",
     "ret 0xc"
    ]
   ],
   "calls": [
    [
     "0x6f52692d",
     "call 0x6f3fb400"
    ],
    [
     "0x6f52693b",
     "call 0x6f038ae0"
    ],
    [
     "0x6f52694a",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f526952",
     "call 0x6f03b720"
    ],
    [
     "0x6f526985",
     "call dword ptr [eax + 0x180]"
    ],
    [
     "0x6f5269a6",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f5269b3",
     "call 0x6f67e640"
    ],
    [
     "0x6f5269bb",
     "call 0x6f674540"
    ]
   ],
   "jumps": [],
   "role": "Build s340(Human)"
  },
  "0x6f5266e0": {
   "start": "0x6f5266e0",
   "end": "0x6f526734",
   "bytes": 84,
   "count": 28,
   "boundary": "ret+cc(12)",
   "sha": "d5a26e9797207caec8878e2ffe610994aa9c6cd8e101b9f7f927f99696d848d1",
   "head8": "558bec568bf1578b",
   "seq": [
    [
     "0x6f5266e0",
     "push ebp"
    ],
    [
     "0x6f5266e1",
     "mov ebp, esp"
    ],
    [
     "0x6f5266e3",
     "push esi"
    ],
    [
     "0x6f5266e4",
     "mov esi, ecx"
    ],
    [
     "0x6f5266e6",
     "push edi"
    ],
    [
     "0x6f5266e7",
     "mov edi, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f5266ea",
     "test edi, edi"
    ],
    [
     "0x6f5266ec",
     "jne 0x6f5266f5"
    ],
    [
     "0x6f5266ee",
     "call 0x6f038ae0"
    ],
    [
     "0x6f5266f3",
     "mov edi, eax"
    ],
    [
     "0x6f5266f5",
     "push 1"
    ],
    [
     "0x6f5266f7",
     "mov ecx, edi"
    ],
    [
     "0x6f5266f9",
     "call 0x6f471590"
    ],
    [
     "0x6f5266fe",
     "push 0"
    ],
    [
     "0x6f526700",
     "mov ecx, edi"
    ],
    [
     "0x6f526702",
     "call 0x6f470da0"
    ],
    [
     "0x6f526707",
     "mov ecx, esi"
    ],
    [
     "0x6f526709",
     "call 0x6f549670"
    ],
    [
     "0x6f52670e",
     "mov edx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f526711",
     "mov ecx, edi"
    ],
    [
     "0x6f526713",
     "push 0"
    ],
    [
     "0x6f526715",
     "call 0x6f41cfd0"
    ],
    [
     "0x6f52671a",
     "pop edi"
    ],
    [
     "0x6f52671b",
     "mov dword ptr [esi + 0xb4], 0xffffffff"
    ],
    [
     "0x6f526725",
     "mov dword ptr [esi + 0xb0], 0xffffffff"
    ],
    [
     "0x6f52672f",
     "pop esi"
    ],
    [
     "0x6f526730",
     "pop ebp"
    ],
    [
     "0x6f526731",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f5266ee",
     "call 0x6f038ae0"
    ],
    [
     "0x6f5266f9",
     "call 0x6f471590"
    ],
    [
     "0x6f526702",
     "call 0x6f470da0"
    ],
    [
     "0x6f526709",
     "call 0x6f549670"
    ],
    [
     "0x6f526715",
     "call 0x6f41cfd0"
    ]
   ],
   "jumps": [],
   "role": "Build s344(Neutral,Orc,Naga)"
  },
  "0x6f5269d0": {
   "start": "0x6f5269d0",
   "end": "0x6f526a6c",
   "bytes": 156,
   "count": 50,
   "boundary": "ret+cc(4)",
   "sha": "6b16a1bfc388afeef50f1150134624a908df5778c20347c30983ab29dfc0558a",
   "head8": "558bec568bf18b4d",
   "seq": [
    [
     "0x6f5269d0",
     "push ebp"
    ],
    [
     "0x6f5269d1",
     "mov ebp, esp"
    ],
    [
     "0x6f5269d3",
     "push esi"
    ],
    [
     "0x6f5269d4",
     "mov esi, ecx"
    ],
    [
     "0x6f5269d6",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f5269d9",
     "push edi"
    ],
    [
     "0x6f5269da",
     "test ecx, ecx"
    ],
    [
     "0x6f5269dc",
     "je 0x6f526a11"
    ],
    [
     "0x6f5269de",
     "mov edx, dword ptr [ecx + 0x10]"
    ],
    [
     "0x6f5269e1",
     "mov ecx, dword ptr [ecx + 0xc]"
    ],
    [
     "0x6f5269e4",
     "call 0x6f037350"
    ],
    [
     "0x6f5269e9",
     "test eax, eax"
    ],
    [
     "0x6f5269eb",
     "je 0x6f526a11"
    ],
    [
     "0x6f5269ed",
     "xor ecx, ecx"
    ],
    [
     "0x6f5269ef",
     "cmp dword ptr [eax + 0xc], 0x2b61676c"
    ],
    [
     "0x6f5269f6",
     "cmove ecx, eax"
    ],
    [
     "0x6f5269f9",
     "test ecx, ecx"
    ],
    [
     "0x6f5269fb",
     "je 0x6f526a11"
    ],
    [
     "0x6f5269fd",
     "mov eax, dword ptr [ecx + 0x14]"
    ],
    [
     "0x6f526a00",
     "mov dword ptr [esi + 0xb0], eax"
    ],
    [
     "0x6f526a06",
     "mov eax, dword ptr [ecx + 0x18]"
    ],
    [
     "0x6f526a09",
     "mov dword ptr [esi + 0xb4], eax"
    ],
    [
     "0x6f526a0f",
     "jmp 0x6f526a25"
    ],
    [
     "0x6f526a11",
     "mov dword ptr [esi + 0xb4], 0xffffffff"
    ],
    [
     "0x6f526a1b",
     "mov dword ptr [esi + 0xb0], 0xffffffff"
    ],
    [
     "0x6f526a25",
     "mov ecx, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f526a28",
     "push esi"
    ],
    [
     "0x6f526a29",
     "call 0x6f4126f0"
    ],
    [
     "0x6f526a2e",
     "mov edi, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f526a31",
     "test edi, edi"
    ],
    [
     "0x6f526a33",
     "jne 0x6f526a3e"
    ],
    [
     "0x6f526a35",
     "mov ecx, esi"
    ],
    [
     "0x6f526a37",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526a3c",
     "mov edi, eax"
    ],
    [
     "0x6f526a3e",
     "or dword ptr [esi + 0x20], 4"
    ],
    [
     "0x6f526a42",
     "mov ecx, edi"
    ],
    [
     "0x6f526a44",
     "and dword ptr [edi + 0x5c], 0xfffffffe"
    ],
    [
     "0x6f526a48",
     "call 0x6f66b660"
    ],
    [
     "0x6f526a4d",
     "mov ecx, esi"
    ],
    [
     "0x6f526a4f",
     "call 0x6f3e4860"
    ],
    [
     "0x6f526a54",
     "push 1"
    ],
    [
     "0x6f526a56",
     "mov ecx, edi"
    ],
    [
     "0x6f526a58",
     "call 0x6f470da0"
    ],
    [
     "0x6f526a5d",
     "push 1"
    ],
    [
     "0x6f526a5f",
     "mov ecx, edi"
    ],
    [
     "0x6f526a61",
     "call 0x6f46e110"
    ],
    [
     "0x6f526a66",
     "pop edi"
    ],
    [
     "0x6f526a67",
     "pop esi"
    ],
    [
     "0x6f526a68",
     "pop ebp"
    ],
    [
     "0x6f526a69",
     "ret 0xc"
    ]
   ],
   "calls": [
    [
     "0x6f5269e4",
     "call 0x6f037350"
    ],
    [
     "0x6f526a29",
     "call 0x6f4126f0"
    ],
    [
     "0x6f526a37",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526a48",
     "call 0x6f66b660"
    ],
    [
     "0x6f526a4f",
     "call 0x6f3e4860"
    ],
    [
     "0x6f526a58",
     "call 0x6f470da0"
    ],
    [
     "0x6f526a61",
     "call 0x6f46e110"
    ]
   ],
   "jumps": [
    [
     "0x6f526a0f",
     "jmp 0x6f526a25"
    ]
   ],
   "role": "Build s340(Neutral,Orc,Naga)"
  },
  "0x6f526740": {
   "start": "0x6f526740",
   "end": "0x6f526784",
   "bytes": 68,
   "count": 24,
   "boundary": "seamless",
   "sha": "4fc0443dc1d462309f57a2c7c702c3d05ba0e06f59970eda19f65a82ee8681f6",
   "head8": "568bf157816620ff",
   "seq": [
    [
     "0x6f526740",
     "push esi"
    ],
    [
     "0x6f526741",
     "mov esi, ecx"
    ],
    [
     "0x6f526743",
     "push edi"
    ],
    [
     "0x6f526744",
     "and dword ptr [esi + 0x20], 0xffffc3ff"
    ],
    [
     "0x6f52674b",
     "mov edi, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f52674e",
     "test edi, edi"
    ],
    [
     "0x6f526750",
     "jne 0x6f526759"
    ],
    [
     "0x6f526752",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526757",
     "mov edi, eax"
    ],
    [
     "0x6f526759",
     "push 1"
    ],
    [
     "0x6f52675b",
     "mov ecx, edi"
    ],
    [
     "0x6f52675d",
     "call 0x6f471590"
    ],
    [
     "0x6f526762",
     "push 0"
    ],
    [
     "0x6f526764",
     "mov ecx, edi"
    ],
    [
     "0x6f526766",
     "call 0x6f470da0"
    ],
    [
     "0x6f52676b",
     "test dword ptr [esi + 0x20], 0x200"
    ],
    [
     "0x6f526772",
     "je 0x6f526784"
    ],
    [
     "0x6f526774",
     "push 0"
    ],
    [
     "0x6f526776",
     "push 1"
    ],
    [
     "0x6f526778",
     "mov ecx, edi"
    ],
    [
     "0x6f52677a",
     "call 0x6f676f60"
    ],
    [
     "0x6f52677f",
     "pop edi"
    ],
    [
     "0x6f526780",
     "pop esi"
    ],
    [
     "0x6f526781",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f526752",
     "call 0x6f038ae0"
    ],
    [
     "0x6f52675d",
     "call 0x6f471590"
    ],
    [
     "0x6f526766",
     "call 0x6f470da0"
    ],
    [
     "0x6f52677a",
     "call 0x6f676f60"
    ]
   ],
   "jumps": [],
   "role": "Build s344(NightElf)"
  },
  "0x6f526a70": {
   "start": "0x6f526a70",
   "end": "0x6f526bd7",
   "bytes": 359,
   "count": 109,
   "boundary": "ret+cc(9)",
   "sha": "ae76e73a3c0ffba9df34d41145ed41101f56dc712cad3d9d0ea2196af71e0208",
   "head8": "558bec5356ff7510",
   "seq": [
    [
     "0x6f526a70",
     "push ebp"
    ],
    [
     "0x6f526a71",
     "mov ebp, esp"
    ],
    [
     "0x6f526a73",
     "push ebx"
    ],
    [
     "0x6f526a74",
     "push esi"
    ],
    [
     "0x6f526a75",
     "push dword ptr [ebp + 0x10]"
    ],
    [
     "0x6f526a78",
     "mov esi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f526a7b",
     "mov ebx, ecx"
    ],
    [
     "0x6f526a7d",
     "push dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f526a80",
     "push esi"
    ],
    [
     "0x6f526a81",
     "call 0x6f5269d0"
    ],
    [
     "0x6f526a86",
     "test byte ptr [esi + 0x248], 0x80"
    ],
    [
     "0x6f526a8d",
     "je 0x6f526acc"
    ],
    [
     "0x6f526a8f",
     "mov eax, dword ptr [ebx + 0x30]"
    ],
    [
     "0x6f526a92",
     "test eax, eax"
    ],
    [
     "0x6f526a94",
     "jne 0x6f526a9d"
    ],
    [
     "0x6f526a96",
     "mov ecx, ebx"
    ],
    [
     "0x6f526a98",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526a9d",
     "mov edx, dword ptr [eax]"
    ],
    [
     "0x6f526a9f",
     "mov ecx, eax"
    ],
    [
     "0x6f526aa1",
     "push 0"
    ],
    [
     "0x6f526aa3",
     "push 0xffff"
    ],
    [
     "0x6f526aa8",
     "call dword ptr [edx + 0x1cc]"
    ],
    [
     "0x6f526aae",
     "mov eax, dword ptr [ebx + 0x30]"
    ],
    [
     "0x6f526ab1",
     "test eax, eax"
    ],
    [
     "0x6f526ab3",
     "jne 0x6f526abc"
    ],
    [
     "0x6f526ab5",
     "mov ecx, ebx"
    ],
    [
     "0x6f526ab7",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526abc",
     "mov ecx, eax"
    ],
    [
     "0x6f526abe",
     "call 0x6f656750"
    ],
    [
     "0x6f526ac3",
     "or dword ptr [ebx + 0x20], 0x200"
    ],
    [
     "0x6f526aca",
     "jmp 0x6f526ad3"
    ],
    [
     "0x6f526acc",
     "and dword ptr [ebx + 0x20], 0xfffffdff"
    ],
    [
     "0x6f526ad3",
     "test dword ptr [ebx + 0x20], 0x200"
    ],
    [
     "0x6f526ada",
     "je 0x6f526bd1"
    ],
    [
     "0x6f526ae0",
     "push edi"
    ],
    [
     "0x6f526ae1",
     "mov edi, dword ptr [ebx + 0x30]"
    ],
    [
     "0x6f526ae4",
     "mov dword ptr [ebp + 0xc], edi"
    ],
    [
     "0x6f526ae7",
     "test edi, edi"
    ],
    [
     "0x6f526ae9",
     "jne 0x6f526af7"
    ],
    [
     "0x6f526aeb",
     "mov ecx, ebx"
    ],
    [
     "0x6f526aed",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526af2",
     "mov edi, eax"
    ],
    [
     "0x6f526af4",
     "mov dword ptr [ebp + 0xc], eax"
    ],
    [
     "0x6f526af7",
     "mov edx, dword ptr [edi]"
    ],
    [
     "0x6f526af9",
     "mov ecx, edi"
    ],
    [
     "0x6f526afb",
     "mov esi, dword ptr [0x6fbe4238]"
    ],
    [
     "0x6f526b01",
     "call dword ptr [edx + 0xec]"
    ],
    [
     "0x6f526b07",
     "push eax"
    ],
    [
     "0x6f526b08",
     "mov ecx, esi"
    ],
    [
     "0x6f526b0a",
     "call 0x6f1c3330"
    ],
    [
     "0x6f526b0f",
     "mov esi, eax"
    ],
    [
     "0x6f526b11",
     "mov eax, dword ptr [edi + 0x64]"
    ],
    [
     "0x6f526b14",
     "mov dword ptr [ebp + 0x10], esi"
    ],
    [
     "0x6f526b17",
     "test al, 8"
    ],
    [
     "0x6f526b19",
     "je 0x6f526b34"
    ],
    [
     "0x6f526b1b",
     "or dword ptr [ebx + 0x20], 0x400"
    ],
    [
     "0x6f526b22",
     "mov ecx, esi"
    ],
    [
     "0x6f526b24",
     "push 0"
    ],
    [
     "0x6f526b26",
     "push dword ptr [edi + 0x30]"
    ],
    [
     "0x6f526b29",
     "call 0x6f23e630"
    ],
    [
     "0x6f526b2e",
     "and dword ptr [edi + 0x64], 0xfffffff6"
    ],
    [
     "0x6f526b32",
     "jmp 0x6f526b4d"
    ],
    [
     "0x6f526b34",
     "test al, 0x10"
    ],
    [
     "0x6f526b36",
     "je 0x6f526b4d"
    ],
    [
     "0x6f526b38",
     "or dword ptr [ebx + 0x20], 0x800"
    ],
    [
     "0x6f526b3f",
     "mov ecx, esi"
    ],
    [
     "0x6f526b41",
     "push dword ptr [edi + 0x30]"
    ],
    [
     "0x6f526b44",
     "call 0x6f249350"
    ],
    [
     "0x6f526b49",
     "and dword ptr [edi + 0x64], 0xffffffed"
    ],
    [
     "0x6f526b4d",
     "test dword ptr [edi + 0x64], 0x800"
    ],
    [
     "0x6f526b54",
     "je 0x6f526ba7"
    ],
    [
     "0x6f526b56",
     "or dword ptr [ebx + 0x20], 0x2000"
    ],
    [
     "0x6f526b5d",
     "mov ecx, dword ptr [edi + 0x30]"
    ],
    [
     "0x6f526b60",
     "call 0x6f662900"
    ],
    [
     "0x6f526b65",
     "mov edi, dword ptr [ebp + 0x10]"
    ],
    [
     "0x6f526b68",
     "mov esi, eax"
    ],
    [
     "0x6f526b6a",
     "sub edi, -0x80"
    ],
    [
     "0x6f526b6d",
     "neg esi"
    ],
    [
     "0x6f526b6f",
     "mov ecx, edi"
    ],
    [
     "0x6f526b71",
     "call 0x6f039860"
    ],
    [
     "0x6f526b76",
     "add eax, esi"
    ],
    [
     "0x6f526b78",
     "mov ecx, edi"
    ],
    [
     "0x6f526b7a",
     "push eax"
    ],
    [
     "0x6f526b7b",
     "call 0x6f039900"
    ],
    [
     "0x6f526b80",
     "mov eax, dword ptr [ebp + 0x10]"
    ],
    [
     "0x6f526b83",
     "mov ecx, edi"
    ],
    [
     "0x6f526b85",
     "mov esi, dword ptr [eax + 0x248]"
    ],
    [
     "0x6f526b8b",
     "call 0x6f039860"
    ],
    [
     "0x6f526b90",
     "cmp eax, esi"
    ],
    [
     "0x6f526b92",
     "mov esi, dword ptr [ebp + 0x10]"
    ],
    [
     "0x6f526b95",
     "jbe 0x6f526b9d"
    ],
    [
     "0x6f526b97",
     "mov dword ptr [esi + 0x248], eax"
    ],
    [
     "0x6f526b9d",
     "mov edi, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f526ba0",
     "and dword ptr [edi + 0x64], 0xfffff3ff"
    ],
    [
     "0x6f526ba7",
     "test dword ptr [edi + 0x64], 0x200"
    ],
    [
     "0x6f526bae",
     "je 0x6f526bd0"
    ],
    [
     "0x6f526bb0",
     "or dword ptr [ebx + 0x20], 0x1000"
    ],
    [
     "0x6f526bb7",
     "mov ecx, dword ptr [edi + 0x30]"
    ],
    [
     "0x6f526bba",
     "call 0x6f662960"
    ],
    [
     "0x6f526bbf",
     "neg eax"
    ],
    [
     "0x6f526bc1",
     "mov ecx, esi"
    ],
    [
     "0x6f526bc3",
     "push eax"
    ],
    [
     "0x6f526bc4",
     "call 0x6f23dac0"
    ],
    [
     "0x6f526bc9",
     "and dword ptr [edi + 0x64], 0xfffffcff"
    ],
    [
     "0x6f526bd0",
     "pop edi"
    ],
    [
     "0x6f526bd1",
     "pop esi"
    ],
    [
     "0x6f526bd2",
     "pop ebx"
    ],
    [
     "0x6f526bd3",
     "pop ebp"
    ],
    [
     "0x6f526bd4",
     "ret 0xc"
    ]
   ],
   "calls": [
    [
     "0x6f526a81",
     "call 0x6f5269d0"
    ],
    [
     "0x6f526a98",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526aa8",
     "call dword ptr [edx + 0x1cc]"
    ],
    [
     "0x6f526ab7",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526abe",
     "call 0x6f656750"
    ],
    [
     "0x6f526aed",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526b01",
     "call dword ptr [edx + 0xec]"
    ],
    [
     "0x6f526b0a",
     "call 0x6f1c3330"
    ],
    [
     "0x6f526b29",
     "call 0x6f23e630"
    ],
    [
     "0x6f526b44",
     "call 0x6f249350"
    ],
    [
     "0x6f526b60",
     "call 0x6f662900"
    ],
    [
     "0x6f526b71",
     "call 0x6f039860"
    ],
    [
     "0x6f526b7b",
     "call 0x6f039900"
    ],
    [
     "0x6f526b8b",
     "call 0x6f039860"
    ],
    [
     "0x6f526bba",
     "call 0x6f662960"
    ],
    [
     "0x6f526bc4",
     "call 0x6f23dac0"
    ]
   ],
   "jumps": [
    [
     "0x6f526aca",
     "jmp 0x6f526ad3"
    ],
    [
     "0x6f526b32",
     "jmp 0x6f526b4d"
    ]
   ],
   "role": "Build s340(NightElf)"
  },
  "0x6f526790": {
   "start": "0x6f526790",
   "end": "0x6f52684f",
   "bytes": 191,
   "count": 74,
   "boundary": "ret+cc(1)",
   "sha": "dfdcacee401e2247c9d21e18971f2880833da4237d97da7c3e5fa29712dcf9ae",
   "head8": "558bec83ec185356",
   "seq": [
    [
     "0x6f526790",
     "push ebp"
    ],
    [
     "0x6f526791",
     "mov ebp, esp"
    ],
    [
     "0x6f526793",
     "sub esp, 0x18"
    ],
    [
     "0x6f526796",
     "push ebx"
    ],
    [
     "0x6f526797",
     "push esi"
    ],
    [
     "0x6f526798",
     "push edi"
    ],
    [
     "0x6f526799",
     "mov edi, ecx"
    ],
    [
     "0x6f52679b",
     "mov eax, dword ptr [edi + 0xb4]"
    ],
    [
     "0x6f5267a1",
     "lea ecx, [edi + 0xb0]"
    ],
    [
     "0x6f5267a7",
     "and eax, dword ptr [ecx]"
    ],
    [
     "0x6f5267a9",
     "cmp eax, -1"
    ],
    [
     "0x6f5267ac",
     "jne 0x6f5267b2"
    ],
    [
     "0x6f5267ae",
     "xor esi, esi"
    ],
    [
     "0x6f5267b0",
     "jmp 0x6f5267b9"
    ],
    [
     "0x6f5267b2",
     "call 0x6f044150"
    ],
    [
     "0x6f5267b7",
     "mov esi, eax"
    ],
    [
     "0x6f5267b9",
     "mov ebx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f5267bc",
     "mov ecx, ebx"
    ],
    [
     "0x6f5267be",
     "push 1"
    ],
    [
     "0x6f5267c0",
     "push 1"
    ],
    [
     "0x6f5267c2",
     "push 0"
    ],
    [
     "0x6f5267c4",
     "push 0"
    ],
    [
     "0x6f5267c6",
     "push 0x4162676d"
    ],
    [
     "0x6f5267cb",
     "call 0x6f46f440"
    ],
    [
     "0x6f5267d0",
     "test eax, eax"
    ],
    [
     "0x6f5267d2",
     "je 0x6f526846"
    ],
    [
     "0x6f5267d4",
     "cmp esi, ebx"
    ],
    [
     "0x6f5267d6",
     "jne 0x6f526846"
    ],
    [
     "0x6f5267d8",
     "mov esi, dword ptr [edi + 0x30]"
    ],
    [
     "0x6f5267db",
     "test esi, esi"
    ],
    [
     "0x6f5267dd",
     "jne 0x6f5267e8"
    ],
    [
     "0x6f5267df",
     "mov ecx, edi"
    ],
    [
     "0x6f5267e1",
     "call 0x6f038ae0"
    ],
    [
     "0x6f5267e6",
     "mov esi, eax"
    ],
    [
     "0x6f5267e8",
     "test byte ptr [esi + 0x5c], 4"
    ],
    [
     "0x6f5267ec",
     "jne 0x6f526846"
    ],
    [
     "0x6f5267ee",
     "mov edx, dword ptr [ebx]"
    ],
    [
     "0x6f5267f0",
     "lea eax, [ebp - 0x18]"
    ],
    [
     "0x6f5267f3",
     "push eax"
    ],
    [
     "0x6f5267f4",
     "mov ecx, ebx"
    ],
    [
     "0x6f5267f6",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f5267fc",
     "mov ecx, eax"
    ],
    [
     "0x6f5267fe",
     "call 0x6f03b720"
    ],
    [
     "0x6f526803",
     "mov eax, dword ptr [ebp - 0x18]"
    ],
    [
     "0x6f526806",
     "mov ecx, esi"
    ],
    [
     "0x6f526808",
     "push 1"
    ],
    [
     "0x6f52680a",
     "mov dword ptr [ebp - 0xc], eax"
    ],
    [
     "0x6f52680d",
     "mov eax, dword ptr [ebp - 0x14]"
    ],
    [
     "0x6f526810",
     "push 1"
    ],
    [
     "0x6f526812",
     "mov dword ptr [ebp - 8], eax"
    ],
    [
     "0x6f526815",
     "mov eax, dword ptr [ebp - 0x10]"
    ],
    [
     "0x6f526818",
     "push 0"
    ],
    [
     "0x6f52681a",
     "mov dword ptr [ebp - 4], eax"
    ],
    [
     "0x6f52681d",
     "lea eax, [ebp - 8]"
    ],
    [
     "0x6f526820",
     "push 0"
    ],
    [
     "0x6f526822",
     "push eax"
    ],
    [
     "0x6f526823",
     "lea eax, [ebp - 0xc]"
    ],
    [
     "0x6f526826",
     "push eax"
    ],
    [
     "0x6f526827",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f526829",
     "push ebx"
    ],
    [
     "0x6f52682a",
     "push 0"
    ],
    [
     "0x6f52682c",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f526832",
     "mov edx, eax"
    ],
    [
     "0x6f526834",
     "mov ecx, 0xd0032"
    ],
    [
     "0x6f526839",
     "call 0x6f67e640"
    ],
    [
     "0x6f52683e",
     "push eax"
    ],
    [
     "0x6f52683f",
     "mov ecx, esi"
    ],
    [
     "0x6f526841",
     "call 0x6f662bf0"
    ],
    [
     "0x6f526846",
     "pop edi"
    ],
    [
     "0x6f526847",
     "pop esi"
    ],
    [
     "0x6f526848",
     "pop ebx"
    ],
    [
     "0x6f526849",
     "mov esp, ebp"
    ],
    [
     "0x6f52684b",
     "pop ebp"
    ],
    [
     "0x6f52684c",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f5267b2",
     "call 0x6f044150"
    ],
    [
     "0x6f5267cb",
     "call 0x6f46f440"
    ],
    [
     "0x6f5267e1",
     "call 0x6f038ae0"
    ],
    [
     "0x6f5267f6",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f5267fe",
     "call 0x6f03b720"
    ],
    [
     "0x6f52682c",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f526839",
     "call 0x6f67e640"
    ],
    [
     "0x6f526841",
     "call 0x6f662bf0"
    ]
   ],
   "jumps": [
    [
     "0x6f5267b0",
     "jmp 0x6f5267b9"
    ]
   ],
   "role": "Build s344(Undead)"
  },
  "0x6f526be0": {
   "start": "0x6f526be0",
   "end": "0x6f526cf3",
   "bytes": 275,
   "count": 93,
   "boundary": "ret+cc(12)",
   "sha": "7e0b88eb7a50f1a48b8d9e81c566669fad90985682a70e7396613b019150d643",
   "head8": "558bec83ec18837d",
   "seq": [
    [
     "0x6f526be0",
     "push ebp"
    ],
    [
     "0x6f526be1",
     "mov ebp, esp"
    ],
    [
     "0x6f526be3",
     "sub esp, 0x18"
    ],
    [
     "0x6f526be6",
     "cmp dword ptr [ebp + 0x10], 0"
    ],
    [
     "0x6f526bea",
     "push esi"
    ],
    [
     "0x6f526beb",
     "push edi"
    ],
    [
     "0x6f526bec",
     "mov esi, ecx"
    ],
    [
     "0x6f526bee",
     "je 0x6f526c5c"
    ],
    [
     "0x6f526bf0",
     "mov edi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f526bf3",
     "mov ecx, edi"
    ],
    [
     "0x6f526bf5",
     "push 1"
    ],
    [
     "0x6f526bf7",
     "push 1"
    ],
    [
     "0x6f526bf9",
     "push 0"
    ],
    [
     "0x6f526bfb",
     "push 0"
    ],
    [
     "0x6f526bfd",
     "push 0x4162676d"
    ],
    [
     "0x6f526c02",
     "call 0x6f46f440"
    ],
    [
     "0x6f526c07",
     "push dword ptr [ebp + 0x10]"
    ],
    [
     "0x6f526c0a",
     "mov ecx, eax"
    ],
    [
     "0x6f526c0c",
     "call 0x6f4c7090"
    ],
    [
     "0x6f526c11",
     "test edi, edi"
    ],
    [
     "0x6f526c13",
     "je 0x6f526c48"
    ],
    [
     "0x6f526c15",
     "mov edx, dword ptr [edi + 0x10]"
    ],
    [
     "0x6f526c18",
     "mov ecx, dword ptr [edi + 0xc]"
    ],
    [
     "0x6f526c1b",
     "call 0x6f037350"
    ],
    [
     "0x6f526c20",
     "test eax, eax"
    ],
    [
     "0x6f526c22",
     "je 0x6f526c48"
    ],
    [
     "0x6f526c24",
     "xor ecx, ecx"
    ],
    [
     "0x6f526c26",
     "cmp dword ptr [eax + 0xc], 0x2b61676c"
    ],
    [
     "0x6f526c2d",
     "cmove ecx, eax"
    ],
    [
     "0x6f526c30",
     "test ecx, ecx"
    ],
    [
     "0x6f526c32",
     "je 0x6f526c48"
    ],
    [
     "0x6f526c34",
     "mov eax, dword ptr [ecx + 0x14]"
    ],
    [
     "0x6f526c37",
     "mov dword ptr [esi + 0xb0], eax"
    ],
    [
     "0x6f526c3d",
     "mov eax, dword ptr [ecx + 0x18]"
    ],
    [
     "0x6f526c40",
     "mov dword ptr [esi + 0xb4], eax"
    ],
    [
     "0x6f526c46",
     "jmp 0x6f526c5c"
    ],
    [
     "0x6f526c48",
     "mov dword ptr [esi + 0xb4], 0xffffffff"
    ],
    [
     "0x6f526c52",
     "mov dword ptr [esi + 0xb0], 0xffffffff"
    ],
    [
     "0x6f526c5c",
     "mov ecx, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f526c5f",
     "push esi"
    ],
    [
     "0x6f526c60",
     "call 0x6f4126f0"
    ],
    [
     "0x6f526c65",
     "mov edi, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f526c68",
     "test edi, edi"
    ],
    [
     "0x6f526c6a",
     "jne 0x6f526c75"
    ],
    [
     "0x6f526c6c",
     "mov ecx, esi"
    ],
    [
     "0x6f526c6e",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526c73",
     "mov edi, eax"
    ],
    [
     "0x6f526c75",
     "mov edx, dword ptr [edi]"
    ],
    [
     "0x6f526c77",
     "lea eax, [ebp - 0x18]"
    ],
    [
     "0x6f526c7a",
     "push eax"
    ],
    [
     "0x6f526c7b",
     "mov ecx, edi"
    ],
    [
     "0x6f526c7d",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f526c83",
     "mov ecx, eax"
    ],
    [
     "0x6f526c85",
     "call 0x6f03b720"
    ],
    [
     "0x6f526c8a",
     "mov eax, dword ptr [ebp - 0x18]"
    ],
    [
     "0x6f526c8d",
     "lea ecx, [ebp - 8]"
    ],
    [
     "0x6f526c90",
     "push 0"
    ],
    [
     "0x6f526c92",
     "push -1"
    ],
    [
     "0x6f526c94",
     "push 0"
    ],
    [
     "0x6f526c96",
     "push 0"
    ],
    [
     "0x6f526c98",
     "push 0"
    ],
    [
     "0x6f526c9a",
     "push -1"
    ],
    [
     "0x6f526c9c",
     "mov dword ptr [ebp - 0xc], eax"
    ],
    [
     "0x6f526c9f",
     "mov eax, dword ptr [ebp - 0x14]"
    ],
    [
     "0x6f526ca2",
     "push 1"
    ],
    [
     "0x6f526ca4",
     "mov dword ptr [ebp - 8], eax"
    ],
    [
     "0x6f526ca7",
     "mov eax, dword ptr [ebp - 0x10]"
    ],
    [
     "0x6f526caa",
     "push 1"
    ],
    [
     "0x6f526cac",
     "push ecx"
    ],
    [
     "0x6f526cad",
     "mov dword ptr [ebp - 4], eax"
    ],
    [
     "0x6f526cb0",
     "lea ecx, [ebp - 0xc]"
    ],
    [
     "0x6f526cb3",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f526cb5",
     "push ecx"
    ],
    [
     "0x6f526cb6",
     "mov ecx, edi"
    ],
    [
     "0x6f526cb8",
     "call dword ptr [eax + 0x180]"
    ],
    [
     "0x6f526cbe",
     "push 0x25"
    ],
    [
     "0x6f526cc0",
     "push 4"
    ],
    [
     "0x6f526cc2",
     "mov ecx, esi"
    ],
    [
     "0x6f526cc4",
     "call 0x6f408f50"
    ],
    [
     "0x6f526cc9",
     "and dword ptr [edi + 0x5c], 0xfffffffe"
    ],
    [
     "0x6f526ccd",
     "or dword ptr [esi + 0x20], 0x200"
    ],
    [
     "0x6f526cd4",
     "push ecx"
    ],
    [
     "0x6f526cd5",
     "mov dword ptr [esp], 0"
    ],
    [
     "0x6f526cdc",
     "mov ecx, edi"
    ],
    [
     "0x6f526cde",
     "push 0x6fbb81d8"
    ],
    [
     "0x6f526ce3",
     "call 0x6f67eee0"
    ],
    [
     "0x6f526ce8",
     "pop edi"
    ],
    [
     "0x6f526ce9",
     "pop esi"
    ],
    [
     "0x6f526cea",
     "mov esp, ebp"
    ],
    [
     "0x6f526cec",
     "pop ebp"
    ],
    [
     "0x6f526ced",
     "ret 0xc"
    ],
    [
     "0x6f526cf0",
     "xor eax, eax"
    ],
    [
     "0x6f526cf2",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f526c02",
     "call 0x6f46f440"
    ],
    [
     "0x6f526c0c",
     "call 0x6f4c7090"
    ],
    [
     "0x6f526c1b",
     "call 0x6f037350"
    ],
    [
     "0x6f526c60",
     "call 0x6f4126f0"
    ],
    [
     "0x6f526c6e",
     "call 0x6f038ae0"
    ],
    [
     "0x6f526c7d",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f526c85",
     "call 0x6f03b720"
    ],
    [
     "0x6f526cb8",
     "call dword ptr [eax + 0x180]"
    ],
    [
     "0x6f526cc4",
     "call 0x6f408f50"
    ],
    [
     "0x6f526ce3",
     "call 0x6f67eee0"
    ]
   ],
   "jumps": [
    [
     "0x6f526c46",
     "jmp 0x6f526c5c"
    ]
   ],
   "role": "Build s340(Undead)"
  },
  "0x6f4ff8e0": {
   "start": "0x6f4ff8e0",
   "end": "0x6f4ff953",
   "bytes": 115,
   "count": 39,
   "boundary": "ret+cc(12)",
   "sha": "aac5679b53a3608a32027fca436d498e4fd3e4e3c3dea7fbc06877419c215633",
   "head8": "558bec51538b5d08",
   "seq": [
    [
     "0x6f4ff8e0",
     "push ebp"
    ],
    [
     "0x6f4ff8e1",
     "mov ebp, esp"
    ],
    [
     "0x6f4ff8e3",
     "push ecx"
    ],
    [
     "0x6f4ff8e4",
     "push ebx"
    ],
    [
     "0x6f4ff8e5",
     "mov ebx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f4ff8e8",
     "push esi"
    ],
    [
     "0x6f4ff8e9",
     "push edi"
    ],
    [
     "0x6f4ff8ea",
     "mov edi, ecx"
    ],
    [
     "0x6f4ff8ec",
     "mov eax, dword ptr [edi + 0xc8]"
    ],
    [
     "0x6f4ff8f2",
     "mov dword ptr [ebp - 4], eax"
    ],
    [
     "0x6f4ff8f5",
     "lea esi, [eax - 1]"
    ],
    [
     "0x6f4ff8f8",
     "cmp ebx, esi"
    ],
    [
     "0x6f4ff8fa",
     "jge 0x6f4ff929"
    ],
    [
     "0x6f4ff8fc",
     "lea eax, [ebx + 0x11]"
    ],
    [
     "0x6f4ff8ff",
     "sub esi, ebx"
    ],
    [
     "0x6f4ff901",
     "lea eax, [eax + eax*2]"
    ],
    [
     "0x6f4ff904",
     "lea eax, [edi + eax*4]"
    ],
    [
     "0x6f4ff907",
     "jmp 0x6f4ff910"
    ],
    [
     "0x6f4ff909",
     "lea esp, [esp]"
    ],
    [
     "0x6f4ff910",
     "movq xmm0, qword ptr [eax + 0xc]"
    ],
    [
     "0x6f4ff915",
     "lea eax, [eax + 0xc]"
    ],
    [
     "0x6f4ff918",
     "movq qword ptr [eax - 0xc], xmm0"
    ],
    [
     "0x6f4ff91d",
     "mov ecx, dword ptr [eax + 8]"
    ],
    [
     "0x6f4ff920",
     "mov dword ptr [eax - 4], ecx"
    ],
    [
     "0x6f4ff923",
     "dec esi"
    ],
    [
     "0x6f4ff924",
     "jne 0x6f4ff910"
    ],
    [
     "0x6f4ff926",
     "mov eax, dword ptr [ebp - 4]"
    ],
    [
     "0x6f4ff929",
     "lea eax, [eax + eax*2]"
    ],
    [
     "0x6f4ff92c",
     "mov ecx, edi"
    ],
    [
     "0x6f4ff92e",
     "push ebx"
    ],
    [
     "0x6f4ff92f",
     "mov dword ptr [edi + eax*4 + 0xc4], 0xffffffff"
    ],
    [
     "0x6f4ff93a",
     "mov dword ptr [edi + eax*4 + 0xc0], 0xffffffff"
    ],
    [
     "0x6f4ff945",
     "call 0x6f5871d0"
    ],
    [
     "0x6f4ff94a",
     "pop edi"
    ],
    [
     "0x6f4ff94b",
     "pop esi"
    ],
    [
     "0x6f4ff94c",
     "pop ebx"
    ],
    [
     "0x6f4ff94d",
     "mov esp, ebp"
    ],
    [
     "0x6f4ff94f",
     "pop ebp"
    ],
    [
     "0x6f4ff950",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f4ff945",
     "call 0x6f5871d0"
    ]
   ],
   "jumps": [
    [
     "0x6f4ff907",
     "jmp 0x6f4ff910"
    ]
   ],
   "role": "Sacrifice s340 wrapper"
  },
  "0x6f4e92d0": {
   "start": "0x6f4e92d0",
   "end": "0x6f4e9354",
   "bytes": 132,
   "count": 44,
   "boundary": "jmp+cc(12)",
   "sha": "d3e8c7f7b09772860796c7dc1f4aa1ba9234d40d14d3dd02df061660cd91c239",
   "head8": "568bf18b86d00000",
   "seq": [
    [
     "0x6f4e92d0",
     "push esi"
    ],
    [
     "0x6f4e92d1",
     "mov esi, ecx"
    ],
    [
     "0x6f4e92d3",
     "mov eax, dword ptr [esi + 0xd0]"
    ],
    [
     "0x6f4e92d9",
     "lea ecx, [esi + 0xcc]"
    ],
    [
     "0x6f4e92df",
     "and eax, dword ptr [ecx]"
    ],
    [
     "0x6f4e92e1",
     "push edi"
    ],
    [
     "0x6f4e92e2",
     "cmp eax, -1"
    ],
    [
     "0x6f4e92e5",
     "jne 0x6f4e92eb"
    ],
    [
     "0x6f4e92e7",
     "xor edi, edi"
    ],
    [
     "0x6f4e92e9",
     "jmp 0x6f4e92f2"
    ],
    [
     "0x6f4e92eb",
     "call 0x6f044150"
    ],
    [
     "0x6f4e92f0",
     "mov edi, eax"
    ],
    [
     "0x6f4e92f2",
     "mov ecx, esi"
    ],
    [
     "0x6f4e92f4",
     "call 0x6f568130"
    ],
    [
     "0x6f4e92f9",
     "mov eax, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f4e92fc",
     "test eax, eax"
    ],
    [
     "0x6f4e92fe",
     "jne 0x6f4e9307"
    ],
    [
     "0x6f4e9300",
     "mov ecx, esi"
    ],
    [
     "0x6f4e9302",
     "call 0x6f038ae0"
    ],
    [
     "0x6f4e9307",
     "push 1"
    ],
    [
     "0x6f4e9309",
     "push 0x75736864"
    ],
    [
     "0x6f4e930e",
     "mov ecx, eax"
    ],
    [
     "0x6f4e9310",
     "call 0x6f668890"
    ],
    [
     "0x6f4e9315",
     "push eax"
    ],
    [
     "0x6f4e9316",
     "mov ecx, esi"
    ],
    [
     "0x6f4e9318",
     "call 0x6f5027d0"
    ],
    [
     "0x6f4e931d",
     "push 0"
    ],
    [
     "0x6f4e931f",
     "push esi"
    ],
    [
     "0x6f4e9320",
     "mov ecx, edi"
    ],
    [
     "0x6f4e9322",
     "call 0x6f635580"
    ],
    [
     "0x6f4e9327",
     "and dword ptr [edi + 0x5c], 0xfffffdff"
    ],
    [
     "0x6f4e932e",
     "or dword ptr [edi + 0x5c], 0x1000"
    ],
    [
     "0x6f4e9335",
     "mov eax, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f4e9338",
     "test eax, eax"
    ],
    [
     "0x6f4e933a",
     "jne 0x6f4e9343"
    ],
    [
     "0x6f4e933c",
     "mov ecx, esi"
    ],
    [
     "0x6f4e933e",
     "call 0x6f038ae0"
    ],
    [
     "0x6f4e9343",
     "push eax"
    ],
    [
     "0x6f4e9344",
     "mov ecx, edi"
    ],
    [
     "0x6f4e9346",
     "call 0x6f67b290"
    ],
    [
     "0x6f4e934b",
     "mov ecx, edi"
    ],
    [
     "0x6f4e934d",
     "pop edi"
    ],
    [
     "0x6f4e934e",
     "pop esi"
    ],
    [
     "0x6f4e934f",
     "jmp 0x6f65c480"
    ]
   ],
   "calls": [
    [
     "0x6f4e92eb",
     "call 0x6f044150"
    ],
    [
     "0x6f4e92f4",
     "call 0x6f568130"
    ],
    [
     "0x6f4e9302",
     "call 0x6f038ae0"
    ],
    [
     "0x6f4e9310",
     "call 0x6f668890"
    ],
    [
     "0x6f4e9318",
     "call 0x6f5027d0"
    ],
    [
     "0x6f4e9322",
     "call 0x6f635580"
    ],
    [
     "0x6f4e933e",
     "call 0x6f038ae0"
    ],
    [
     "0x6f4e9346",
     "call 0x6f67b290"
    ]
   ],
   "jumps": [
    [
     "0x6f4e92e9",
     "jmp 0x6f4e92f2"
    ],
    [
     "0x6f4e934f",
     "jmp 0x6f65c480"
    ]
   ],
   "role": "Sacrifice s344 wrapper"
  }
 },
 "open24": {
  "0x6f23dac0": {
   "start": "0x6f23dac0",
   "end": "0x6f23db04",
   "bytes": 68,
   "count": 23,
   "boundary": "ret+cc(12)",
   "sha": "66cae8fddc971e8da2c05a75b94394f15b8ef86f8800d133fd0f87654e612c2e",
   "head8": "558bec538bd95657",
   "seq": [
    [
     "0x6f23dac0",
     "push ebp"
    ],
    [
     "0x6f23dac1",
     "mov ebp, esp"
    ],
    [
     "0x6f23dac3",
     "push ebx"
    ],
    [
     "0x6f23dac4",
     "mov ebx, ecx"
    ],
    [
     "0x6f23dac6",
     "push esi"
    ],
    [
     "0x6f23dac7",
     "push edi"
    ],
    [
     "0x6f23dac8",
     "lea ecx, [ebx + 0x90]"
    ],
    [
     "0x6f23dace",
     "call 0x6f039860"
    ],
    [
     "0x6f23dad3",
     "add eax, dword ptr [ebp + 8]"
    ],
    [
     "0x6f23dad6",
     "lea ecx, [ebx + 0x90]"
    ],
    [
     "0x6f23dadc",
     "push eax"
    ],
    [
     "0x6f23dadd",
     "call 0x6f039900"
    ],
    [
     "0x6f23dae2",
     "mov esi, dword ptr [ebx + 0x24c]"
    ],
    [
     "0x6f23dae8",
     "lea ecx, [ebx + 0x90]"
    ],
    [
     "0x6f23daee",
     "call 0x6f039860"
    ],
    [
     "0x6f23daf3",
     "cmp eax, esi"
    ],
    [
     "0x6f23daf5",
     "jbe 0x6f23dafd"
    ],
    [
     "0x6f23daf7",
     "mov dword ptr [ebx + 0x24c], eax"
    ],
    [
     "0x6f23dafd",
     "pop edi"
    ],
    [
     "0x6f23dafe",
     "pop esi"
    ],
    [
     "0x6f23daff",
     "pop ebx"
    ],
    [
     "0x6f23db00",
     "pop ebp"
    ],
    [
     "0x6f23db01",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f23dace",
     "call 0x6f039860"
    ],
    [
     "0x6f23dadd",
     "call 0x6f039900"
    ],
    [
     "0x6f23daee",
     "call 0x6f039860"
    ]
   ],
   "jumps": []
  },
  "0x6f23e630": {
   "start": "0x6f23e630",
   "end": "0x6f23e669",
   "bytes": 57,
   "count": 21,
   "boundary": "ret+cc(7)",
   "sha": "4307a6de440d4eaa998790991b7fcb0222480a663b50b2396e3f14a1ef49ef1c",
   "head8": "558bec56ff750c8b",
   "seq": [
    [
     "0x6f23e630",
     "push ebp"
    ],
    [
     "0x6f23e631",
     "mov ebp, esp"
    ],
    [
     "0x6f23e633",
     "push esi"
    ],
    [
     "0x6f23e634",
     "push dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f23e637",
     "mov esi, ecx"
    ],
    [
     "0x6f23e639",
     "push dword ptr [ebp + 8]"
    ],
    [
     "0x6f23e63c",
     "mov ecx, dword ptr [esi + 0x2d0]"
    ],
    [
     "0x6f23e642",
     "call 0x6f20b240"
    ],
    [
     "0x6f23e647",
     "mov ecx, esi"
    ],
    [
     "0x6f23e649",
     "call 0x6f242920"
    ],
    [
     "0x6f23e64e",
     "xor edx, edx"
    ],
    [
     "0x6f23e650",
     "xor ecx, ecx"
    ],
    [
     "0x6f23e652",
     "call 0x6f34f3a0"
    ],
    [
     "0x6f23e657",
     "pop esi"
    ],
    [
     "0x6f23e658",
     "test eax, eax"
    ],
    [
     "0x6f23e65a",
     "je 0x6f23e665"
    ],
    [
     "0x6f23e65c",
     "push 0"
    ],
    [
     "0x6f23e65e",
     "mov ecx, eax"
    ],
    [
     "0x6f23e660",
     "call 0x6f354fc0"
    ],
    [
     "0x6f23e665",
     "pop ebp"
    ],
    [
     "0x6f23e666",
     "ret 8"
    ]
   ],
   "calls": [
    [
     "0x6f23e642",
     "call 0x6f20b240"
    ],
    [
     "0x6f23e649",
     "call 0x6f242920"
    ],
    [
     "0x6f23e652",
     "call 0x6f34f3a0"
    ],
    [
     "0x6f23e660",
     "call 0x6f354fc0"
    ]
   ],
   "jumps": []
  },
  "0x6f249350": {
   "start": "0x6f249350",
   "end": "0x6f24938c",
   "bytes": 60,
   "count": 21,
   "boundary": "ret+cc(4)",
   "sha": "bf786f6c1fce56e7a3454521d0531de4c1065f6efb06e8a7c7a3c54372a877e2",
   "head8": "558bec56ff75088b",
   "seq": [
    [
     "0x6f249350",
     "push ebp"
    ],
    [
     "0x6f249351",
     "mov ebp, esp"
    ],
    [
     "0x6f249353",
     "push esi"
    ],
    [
     "0x6f249354",
     "push dword ptr [ebp + 8]"
    ],
    [
     "0x6f249357",
     "mov esi, ecx"
    ],
    [
     "0x6f249359",
     "mov ecx, dword ptr [esi + 0x2d0]"
    ],
    [
     "0x6f24935f",
     "call 0x6f21d400"
    ],
    [
     "0x6f249364",
     "mov ecx, esi"
    ],
    [
     "0x6f249366",
     "call 0x6f242920"
    ],
    [
     "0x6f24936b",
     "xor edx, edx"
    ],
    [
     "0x6f24936d",
     "xor ecx, ecx"
    ],
    [
     "0x6f24936f",
     "call 0x6f34f3a0"
    ],
    [
     "0x6f249374",
     "pop esi"
    ],
    [
     "0x6f249375",
     "test eax, eax"
    ],
    [
     "0x6f249377",
     "je 0x6f249388"
    ],
    [
     "0x6f249379",
     "mov dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f249380",
     "mov ecx, eax"
    ],
    [
     "0x6f249382",
     "pop ebp"
    ],
    [
     "0x6f249383",
     "jmp 0x6f354fc0"
    ],
    [
     "0x6f249388",
     "pop ebp"
    ],
    [
     "0x6f249389",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f24935f",
     "call 0x6f21d400"
    ],
    [
     "0x6f249366",
     "call 0x6f242920"
    ],
    [
     "0x6f24936f",
     "call 0x6f34f3a0"
    ]
   ],
   "jumps": [
    [
     "0x6f249383",
     "jmp 0x6f354fc0"
    ]
   ]
  },
  "0x6f3e4860": {
   "start": "0x6f3e4860",
   "end": "0x6f3e4884",
   "bytes": 36,
   "count": 15,
   "boundary": "ret+cc(12)",
   "sha": "c986cb5c6cdf9adc5549dc82af16447d98a01b96672e966152b94a4de04a49c6",
   "head8": "568bf1e87842c5ff",
   "seq": [
    [
     "0x6f3e4860",
     "push esi"
    ],
    [
     "0x6f3e4861",
     "mov esi, ecx"
    ],
    [
     "0x6f3e4863",
     "call 0x6f038ae0"
    ],
    [
     "0x6f3e4868",
     "test eax, eax"
    ],
    [
     "0x6f3e486a",
     "je 0x6f3e4882"
    ],
    [
     "0x6f3e486c",
     "mov eax, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f3e486f",
     "test eax, eax"
    ],
    [
     "0x6f3e4871",
     "jne 0x6f3e487a"
    ],
    [
     "0x6f3e4873",
     "mov ecx, esi"
    ],
    [
     "0x6f3e4875",
     "call 0x6f038ae0"
    ],
    [
     "0x6f3e487a",
     "mov ecx, eax"
    ],
    [
     "0x6f3e487c",
     "pop esi"
    ],
    [
     "0x6f3e487d",
     "jmp 0x6f358950"
    ],
    [
     "0x6f3e4882",
     "pop esi"
    ],
    [
     "0x6f3e4883",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f3e4863",
     "call 0x6f038ae0"
    ],
    [
     "0x6f3e4875",
     "call 0x6f038ae0"
    ]
   ],
   "jumps": [
    [
     "0x6f3e487d",
     "jmp 0x6f358950"
    ]
   ]
  },
  "0x6f3fb400": {
   "start": "0x6f3fb400",
   "end": "0x6f3fb41f",
   "bytes": 31,
   "count": 6,
   "boundary": "ret+cc(1)",
   "sha": "06cd101e8b116cb6873a1f6ae88d45bf38c2bf54b05f542f456256b1fc0ef464",
   "head8": "c781c8000000ffff",
   "seq": [
    [
     "0x6f3fb400",
     "mov dword ptr [ecx + 0xc8], 0xffffffff"
    ],
    [
     "0x6f3fb40a",
     "mov dword ptr [ecx + 0xc4], 0xffffffff"
    ],
    [
     "0x6f3fb414",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f3fb416",
     "push 1"
    ],
    [
     "0x6f3fb418",
     "call dword ptr [eax + 0xbc]"
    ],
    [
     "0x6f3fb41e",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f3fb418",
     "call dword ptr [eax + 0xbc]"
    ]
   ],
   "jumps": []
  },
  "0x6f408f50": {
   "start": "0x6f408f50",
   "end": "0x6f408fa4",
   "bytes": 84,
   "count": 33,
   "boundary": "ret+cc(12)",
   "sha": "25d3e953289bc6ef9b5c58dee02006ba4e4484529732eb70863cf89adc1bd4f7",
   "head8": "558bec578b793085",
   "seq": [
    [
     "0x6f408f50",
     "push ebp"
    ],
    [
     "0x6f408f51",
     "mov ebp, esp"
    ],
    [
     "0x6f408f53",
     "push edi"
    ],
    [
     "0x6f408f54",
     "mov edi, dword ptr [ecx + 0x30]"
    ],
    [
     "0x6f408f57",
     "test edi, edi"
    ],
    [
     "0x6f408f59",
     "jne 0x6f408f62"
    ],
    [
     "0x6f408f5b",
     "call 0x6f038ae0"
    ],
    [
     "0x6f408f60",
     "mov edi, eax"
    ],
    [
     "0x6f408f62",
     "push dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f408f65",
     "mov ecx, edi"
    ],
    [
     "0x6f408f67",
     "call 0x6f64c440"
    ],
    [
     "0x6f408f6c",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f408f6e",
     "mov ecx, edi"
    ],
    [
     "0x6f408f70",
     "push 1"
    ],
    [
     "0x6f408f72",
     "push 0"
    ],
    [
     "0x6f408f74",
     "push dword ptr [ebp + 8]"
    ],
    [
     "0x6f408f77",
     "mov eax, dword ptr [eax + 0x8c]"
    ],
    [
     "0x6f408f7d",
     "call eax"
    ],
    [
     "0x6f408f7f",
     "push dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f408f82",
     "fstp st(0)"
    ],
    [
     "0x6f408f84",
     "mov ecx, edi"
    ],
    [
     "0x6f408f86",
     "call 0x6f6776c0"
    ],
    [
     "0x6f408f8b",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f408f8d",
     "mov ecx, edi"
    ],
    [
     "0x6f408f8f",
     "push 1"
    ],
    [
     "0x6f408f91",
     "push 0"
    ],
    [
     "0x6f408f93",
     "push 4"
    ],
    [
     "0x6f408f95",
     "mov eax, dword ptr [eax + 0x90]"
    ],
    [
     "0x6f408f9b",
     "call eax"
    ],
    [
     "0x6f408f9d",
     "fstp st(0)"
    ],
    [
     "0x6f408f9f",
     "pop edi"
    ],
    [
     "0x6f408fa0",
     "pop ebp"
    ],
    [
     "0x6f408fa1",
     "ret 8"
    ]
   ],
   "calls": [
    [
     "0x6f408f5b",
     "call 0x6f038ae0"
    ],
    [
     "0x6f408f67",
     "call 0x6f64c440"
    ],
    [
     "0x6f408f7d",
     "call eax"
    ],
    [
     "0x6f408f86",
     "call 0x6f6776c0"
    ],
    [
     "0x6f408f9b",
     "call eax"
    ]
   ],
   "jumps": []
  },
  "0x6f4126f0": {
   "start": "0x6f4126f0",
   "end": "0x6f41274c",
   "bytes": 92,
   "count": 29,
   "boundary": "ret+cc(4)",
   "sha": "9cdc46b653fb5358195340d871a1005904633ae335a24499417eb7dc1ece0d00",
   "head8": "558bec568bf18b4d",
   "seq": [
    [
     "0x6f4126f0",
     "push ebp"
    ],
    [
     "0x6f4126f1",
     "mov ebp, esp"
    ],
    [
     "0x6f4126f3",
     "push esi"
    ],
    [
     "0x6f4126f4",
     "mov esi, ecx"
    ],
    [
     "0x6f4126f6",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f4126f9",
     "test ecx, ecx"
    ],
    [
     "0x6f4126fb",
     "je 0x6f412733"
    ],
    [
     "0x6f4126fd",
     "mov edx, dword ptr [ecx + 0x10]"
    ],
    [
     "0x6f412700",
     "mov ecx, dword ptr [ecx + 0xc]"
    ],
    [
     "0x6f412703",
     "call 0x6f037350"
    ],
    [
     "0x6f412708",
     "test eax, eax"
    ],
    [
     "0x6f41270a",
     "je 0x6f412733"
    ],
    [
     "0x6f41270c",
     "xor ecx, ecx"
    ],
    [
     "0x6f41270e",
     "cmp dword ptr [eax + 0xc], 0x2b61676c"
    ],
    [
     "0x6f412715",
     "cmove ecx, eax"
    ],
    [
     "0x6f412718",
     "test ecx, ecx"
    ],
    [
     "0x6f41271a",
     "je 0x6f412733"
    ],
    [
     "0x6f41271c",
     "mov eax, dword ptr [ecx + 0x14]"
    ],
    [
     "0x6f41271f",
     "mov dword ptr [esi + 0xc4], eax"
    ],
    [
     "0x6f412725",
     "mov eax, dword ptr [ecx + 0x18]"
    ],
    [
     "0x6f412728",
     "mov dword ptr [esi + 0xc8], eax"
    ],
    [
     "0x6f41272e",
     "pop esi"
    ],
    [
     "0x6f41272f",
     "pop ebp"
    ],
    [
     "0x6f412730",
     "ret 4"
    ],
    [
     "0x6f412733",
     "mov dword ptr [esi + 0xc8], 0xffffffff"
    ],
    [
     "0x6f41273d",
     "mov dword ptr [esi + 0xc4], 0xffffffff"
    ],
    [
     "0x6f412747",
     "pop esi"
    ],
    [
     "0x6f412748",
     "pop ebp"
    ],
    [
     "0x6f412749",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f412703",
     "call 0x6f037350"
    ]
   ],
   "jumps": []
  },
  "0x6f41cfd0": {
   "start": "0x6f41cfd0",
   "end": "0x6f41d057",
   "bytes": 135,
   "count": 56,
   "boundary": "ret+cc(9)",
   "sha": "d99ca208814dc5b10a804a2a0ab0cec1a66df3716f9284a6ef4df214aa0b2b81",
   "head8": "558bec5356578bf2",
   "seq": [
    [
     "0x6f41cfd0",
     "push ebp"
    ],
    [
     "0x6f41cfd1",
     "mov ebp, esp"
    ],
    [
     "0x6f41cfd3",
     "push ebx"
    ],
    [
     "0x6f41cfd4",
     "push esi"
    ],
    [
     "0x6f41cfd5",
     "push edi"
    ],
    [
     "0x6f41cfd6",
     "mov esi, edx"
    ],
    [
     "0x6f41cfd8",
     "mov edi, ecx"
    ],
    [
     "0x6f41cfda",
     "mov ecx, esi"
    ],
    [
     "0x6f41cfdc",
     "call 0x6f6525d0"
    ],
    [
     "0x6f41cfe1",
     "mov ecx, esi"
    ],
    [
     "0x6f41cfe3",
     "mov ebx, eax"
    ],
    [
     "0x6f41cfe5",
     "call 0x6f6525f0"
    ],
    [
     "0x6f41cfea",
     "mov esi, eax"
    ],
    [
     "0x6f41cfec",
     "test ebx, ebx"
    ],
    [
     "0x6f41cfee",
     "jne 0x6f41cff4"
    ],
    [
     "0x6f41cff0",
     "test esi, esi"
    ],
    [
     "0x6f41cff2",
     "je 0x6f41d050"
    ],
    [
     "0x6f41cff4",
     "cmp dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f41cff8",
     "je 0x6f41d007"
    ],
    [
     "0x6f41cffa",
     "push 0"
    ],
    [
     "0x6f41cffc",
     "push 0"
    ],
    [
     "0x6f41cffe",
     "mov ecx, edi"
    ],
    [
     "0x6f41d000",
     "call 0x6f66a830"
    ],
    [
     "0x6f41d005",
     "jmp 0x6f41d02c"
    ],
    [
     "0x6f41d007",
     "mov eax, dword ptr [edi + 0x1a0]"
    ],
    [
     "0x6f41d00d",
     "lea ecx, [edi + 0x19c]"
    ],
    [
     "0x6f41d013",
     "and eax, dword ptr [ecx]"
    ],
    [
     "0x6f41d015",
     "cmp eax, -1"
    ],
    [
     "0x6f41d018",
     "jne 0x6f41d01e"
    ],
    [
     "0x6f41d01a",
     "xor ecx, ecx"
    ],
    [
     "0x6f41d01c",
     "jmp 0x6f41d025"
    ],
    [
     "0x6f41d01e",
     "call 0x6f044150"
    ],
    [
     "0x6f41d023",
     "mov ecx, eax"
    ],
    [
     "0x6f41d025",
     "xor eax, eax"
    ],
    [
     "0x6f41d027",
     "test ecx, ecx"
    ],
    [
     "0x6f41d029",
     "setne al"
    ],
    [
     "0x6f41d02c",
     "test eax, eax"
    ],
    [
     "0x6f41d02e",
     "jne 0x6f41d050"
    ],
    [
     "0x6f41d030",
     "push 1"
    ],
    [
     "0x6f41d032",
     "push 1"
    ],
    [
     "0x6f41d034",
     "push eax"
    ],
    [
     "0x6f41d035",
     "push 1"
    ],
    [
     "0x6f41d037",
     "push 0x41687272"
    ],
    [
     "0x6f41d03c",
     "mov ecx, edi"
    ],
    [
     "0x6f41d03e",
     "call 0x6f46f440"
    ],
    [
     "0x6f41d043",
     "test eax, eax"
    ],
    [
     "0x6f41d045",
     "je 0x6f41d050"
    ],
    [
     "0x6f41d047",
     "push esi"
    ],
    [
     "0x6f41d048",
     "push ebx"
    ],
    [
     "0x6f41d049",
     "mov ecx, eax"
    ],
    [
     "0x6f41d04b",
     "call 0x6f3daaa0"
    ],
    [
     "0x6f41d050",
     "pop edi"
    ],
    [
     "0x6f41d051",
     "pop esi"
    ],
    [
     "0x6f41d052",
     "pop ebx"
    ],
    [
     "0x6f41d053",
     "pop ebp"
    ],
    [
     "0x6f41d054",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f41cfdc",
     "call 0x6f6525d0"
    ],
    [
     "0x6f41cfe5",
     "call 0x6f6525f0"
    ],
    [
     "0x6f41d000",
     "call 0x6f66a830"
    ],
    [
     "0x6f41d01e",
     "call 0x6f044150"
    ],
    [
     "0x6f41d03e",
     "call 0x6f46f440"
    ],
    [
     "0x6f41d04b",
     "call 0x6f3daaa0"
    ]
   ],
   "jumps": [
    [
     "0x6f41d005",
     "jmp 0x6f41d02c"
    ],
    [
     "0x6f41d01c",
     "jmp 0x6f41d025"
    ]
   ]
  },
  "0x6f46e110": {
   "start": "0x6f46e110",
   "end": "0x6f46e14d",
   "bytes": 61,
   "count": 21,
   "boundary": "ret+cc(3)",
   "sha": "11f8a09432ba5bcafefe9be2d9af08b2322bb761d8d4318387c31acbaa58c0d5",
   "head8": "558bec568bf1ff86",
   "seq": [
    [
     "0x6f46e110",
     "push ebp"
    ],
    [
     "0x6f46e111",
     "mov ebp, esp"
    ],
    [
     "0x6f46e113",
     "push esi"
    ],
    [
     "0x6f46e114",
     "mov esi, ecx"
    ],
    [
     "0x6f46e116",
     "inc dword ptr [esi + 0xe8]"
    ],
    [
     "0x6f46e11c",
     "cmp dword ptr [esi + 0xe8], 1"
    ],
    [
     "0x6f46e123",
     "jne 0x6f46e148"
    ],
    [
     "0x6f46e125",
     "or dword ptr [esi + 0x20], 8"
    ],
    [
     "0x6f46e129",
     "cmp dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f46e12d",
     "je 0x6f46e138"
    ],
    [
     "0x6f46e12f",
     "push -1"
    ],
    [
     "0x6f46e131",
     "push -1"
    ],
    [
     "0x6f46e133",
     "call 0x6f6338e0"
    ],
    [
     "0x6f46e138",
     "mov ecx, esi"
    ],
    [
     "0x6f46e13a",
     "call 0x6f676600"
    ],
    [
     "0x6f46e13f",
     "push 1"
    ],
    [
     "0x6f46e141",
     "mov ecx, esi"
    ],
    [
     "0x6f46e143",
     "call 0x6f676610"
    ],
    [
     "0x6f46e148",
     "pop esi"
    ],
    [
     "0x6f46e149",
     "pop ebp"
    ],
    [
     "0x6f46e14a",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f46e133",
     "call 0x6f6338e0"
    ],
    [
     "0x6f46e13a",
     "call 0x6f676600"
    ],
    [
     "0x6f46e143",
     "call 0x6f676610"
    ]
   ],
   "jumps": []
  },
  "0x6f470da0": {
   "start": "0x6f470da0",
   "end": "0x6f470e32",
   "bytes": 146,
   "count": 56,
   "boundary": "ret+cc(12)",
   "sha": "abb281dda4bfd197b80bf8d48dedc62018cdd9f54c927a1d1861178565cb5239",
   "head8": "558bec8b81e00100",
   "seq": [
    [
     "0x6f470da0",
     "push ebp"
    ],
    [
     "0x6f470da1",
     "mov ebp, esp"
    ],
    [
     "0x6f470da3",
     "mov eax, dword ptr [ecx + 0x1e0]"
    ],
    [
     "0x6f470da9",
     "add ecx, 0x1dc"
    ],
    [
     "0x6f470daf",
     "and eax, dword ptr [ecx]"
    ],
    [
     "0x6f470db1",
     "cmp eax, -1"
    ],
    [
     "0x6f470db4",
     "je 0x6f470e2e"
    ],
    [
     "0x6f470db6",
     "push ebx"
    ],
    [
     "0x6f470db7",
     "call 0x6f044150"
    ],
    [
     "0x6f470dbc",
     "mov ebx, eax"
    ],
    [
     "0x6f470dbe",
     "test ebx, ebx"
    ],
    [
     "0x6f470dc0",
     "je 0x6f470e2d"
    ],
    [
     "0x6f470dc2",
     "push esi"
    ],
    [
     "0x6f470dc3",
     "push edi"
    ],
    [
     "0x6f470dc4",
     "mov eax, dword ptr [ebx + 0x28]"
    ],
    [
     "0x6f470dc7",
     "lea edi, [ebx + 0x24]"
    ],
    [
     "0x6f470dca",
     "and eax, dword ptr [edi]"
    ],
    [
     "0x6f470dcc",
     "mov esi, ebx"
    ],
    [
     "0x6f470dce",
     "cmp eax, -1"
    ],
    [
     "0x6f470dd1",
     "jne 0x6f470dd7"
    ],
    [
     "0x6f470dd3",
     "xor ebx, ebx"
    ],
    [
     "0x6f470dd5",
     "jmp 0x6f470de0"
    ],
    [
     "0x6f470dd7",
     "mov ecx, edi"
    ],
    [
     "0x6f470dd9",
     "call 0x6f044150"
    ],
    [
     "0x6f470dde",
     "mov ebx, eax"
    ],
    [
     "0x6f470de0",
     "mov eax, dword ptr [edi + 4]"
    ],
    [
     "0x6f470de3",
     "and eax, dword ptr [edi]"
    ],
    [
     "0x6f470de5",
     "cmp eax, -1"
    ],
    [
     "0x6f470de8",
     "je 0x6f470df1"
    ],
    [
     "0x6f470dea",
     "mov ecx, edi"
    ],
    [
     "0x6f470dec",
     "call 0x6f044150"
    ],
    [
     "0x6f470df1",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f470df3",
     "mov ecx, esi"
    ],
    [
     "0x6f470df5",
     "call dword ptr [eax + 0x1e0]"
    ],
    [
     "0x6f470dfb",
     "test eax, eax"
    ],
    [
     "0x6f470dfd",
     "jne 0x6f470e0d"
    ],
    [
     "0x6f470dff",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f470e01",
     "mov ecx, esi"
    ],
    [
     "0x6f470e03",
     "call dword ptr [eax + 0x1e4]"
    ],
    [
     "0x6f470e09",
     "test eax, eax"
    ],
    [
     "0x6f470e0b",
     "je 0x6f470e27"
    ],
    [
     "0x6f470e0d",
     "cmp dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f470e11",
     "mov ecx, esi"
    ],
    [
     "0x6f470e13",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f470e15",
     "push 1"
    ],
    [
     "0x6f470e17",
     "je 0x6f470e21"
    ],
    [
     "0x6f470e19",
     "call dword ptr [eax + 0xbc]"
    ],
    [
     "0x6f470e1f",
     "jmp 0x6f470e27"
    ],
    [
     "0x6f470e21",
     "call dword ptr [eax + 0xc0]"
    ],
    [
     "0x6f470e27",
     "test ebx, ebx"
    ],
    [
     "0x6f470e29",
     "jne 0x6f470dc4"
    ],
    [
     "0x6f470e2b",
     "pop edi"
    ],
    [
     "0x6f470e2c",
     "pop esi"
    ],
    [
     "0x6f470e2d",
     "pop ebx"
    ],
    [
     "0x6f470e2e",
     "pop ebp"
    ],
    [
     "0x6f470e2f",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f470db7",
     "call 0x6f044150"
    ],
    [
     "0x6f470dd9",
     "call 0x6f044150"
    ],
    [
     "0x6f470dec",
     "call 0x6f044150"
    ],
    [
     "0x6f470df5",
     "call dword ptr [eax + 0x1e0]"
    ],
    [
     "0x6f470e03",
     "call dword ptr [eax + 0x1e4]"
    ],
    [
     "0x6f470e19",
     "call dword ptr [eax + 0xbc]"
    ],
    [
     "0x6f470e21",
     "call dword ptr [eax + 0xc0]"
    ]
   ],
   "jumps": [
    [
     "0x6f470dd5",
     "jmp 0x6f470de0"
    ],
    [
     "0x6f470e1f",
     "jmp 0x6f470e27"
    ]
   ]
  },
  "0x6f471590": {
   "start": "0x6f471590",
   "end": "0x6f4715c9",
   "bytes": 57,
   "count": 19,
   "boundary": "ret+cc(7)",
   "sha": "66b5eb7b8359989624e6eb9c0de5bc3efbbbe2f9d0ec1f6a029f1a637de93425",
   "head8": "558bec568bf1ff8e",
   "seq": [
    [
     "0x6f471590",
     "push ebp"
    ],
    [
     "0x6f471591",
     "mov ebp, esp"
    ],
    [
     "0x6f471593",
     "push esi"
    ],
    [
     "0x6f471594",
     "mov esi, ecx"
    ],
    [
     "0x6f471596",
     "dec dword ptr [esi + 0xe8]"
    ],
    [
     "0x6f47159c",
     "cmp dword ptr [esi + 0xe8], 0"
    ],
    [
     "0x6f4715a3",
     "jne 0x6f4715c4"
    ],
    [
     "0x6f4715a5",
     "and dword ptr [esi + 0x20], 0xfffffff7"
    ],
    [
     "0x6f4715a9",
     "cmp dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f4715ad",
     "je 0x6f4715b4"
    ],
    [
     "0x6f4715af",
     "call 0x6f633980"
    ],
    [
     "0x6f4715b4",
     "mov ecx, esi"
    ],
    [
     "0x6f4715b6",
     "call 0x6f676600"
    ],
    [
     "0x6f4715bb",
     "push 1"
    ],
    [
     "0x6f4715bd",
     "mov ecx, esi"
    ],
    [
     "0x6f4715bf",
     "call 0x6f676610"
    ],
    [
     "0x6f4715c4",
     "pop esi"
    ],
    [
     "0x6f4715c5",
     "pop ebp"
    ],
    [
     "0x6f4715c6",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f4715af",
     "call 0x6f633980"
    ],
    [
     "0x6f4715b6",
     "call 0x6f676600"
    ],
    [
     "0x6f4715bf",
     "call 0x6f676610"
    ]
   ],
   "jumps": []
  },
  "0x6f4c7090": {
   "start": "0x6f4c7090",
   "end": "0x6f4c715c",
   "bytes": 204,
   "count": 71,
   "boundary": "ret+cc(4)",
   "sha": "7f354c5922935a489cd24191f883e5f7bb1d5cf5d2cfa2d51543c62303f8c917",
   "head8": "558bec56578b7d08",
   "seq": [
    [
     "0x6f4c7090",
     "push ebp"
    ],
    [
     "0x6f4c7091",
     "mov ebp, esp"
    ],
    [
     "0x6f4c7093",
     "push esi"
    ],
    [
     "0x6f4c7094",
     "push edi"
    ],
    [
     "0x6f4c7095",
     "mov edi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f4c7098",
     "mov esi, ecx"
    ],
    [
     "0x6f4c709a",
     "push 1"
    ],
    [
     "0x6f4c709c",
     "push 1"
    ],
    [
     "0x6f4c709e",
     "push 0"
    ],
    [
     "0x6f4c70a0",
     "push 0"
    ],
    [
     "0x6f4c70a2",
     "push 0x41676c64"
    ],
    [
     "0x6f4c70a7",
     "mov ecx, edi"
    ],
    [
     "0x6f4c70a9",
     "call 0x6f46f440"
    ],
    [
     "0x6f4c70ae",
     "mov dword ptr [ebp + 8], eax"
    ],
    [
     "0x6f4c70b1",
     "test eax, eax"
    ],
    [
     "0x6f4c70b3",
     "je 0x6f4c7156"
    ],
    [
     "0x6f4c70b9",
     "push ebx"
    ],
    [
     "0x6f4c70ba",
     "mov ebx, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f4c70bd",
     "test ebx, ebx"
    ],
    [
     "0x6f4c70bf",
     "jne 0x6f4c70cd"
    ],
    [
     "0x6f4c70c1",
     "mov ecx, esi"
    ],
    [
     "0x6f4c70c3",
     "call 0x6f038ae0"
    ],
    [
     "0x6f4c70c8",
     "mov ebx, eax"
    ],
    [
     "0x6f4c70ca",
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     "0x6f4c70cd",
     "mov ecx, eax"
    ],
    [
     "0x6f4c70cf",
     "call 0x6f5dbbb0"
    ],
    [
     "0x6f4c70d4",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f4c70d7",
     "push ebx"
    ],
    [
     "0x6f4c70d8",
     "call 0x6f4d0770"
    ],
    [
     "0x6f4c70dd",
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     "0x6f4c70e0",
     "push 1"
    ],
    [
     "0x6f4c70e2",
     "push esi"
    ],
    [
     "0x6f4c70e3",
     "mov ecx, dword ptr [eax + 0x6c]"
    ],
    [
     "0x6f4c70e6",
     "mov dword ptr [esi + 0x6c], ecx"
    ],
    [
     "0x6f4c70e9",
     "mov ecx, ebx"
    ],
    [
     "0x6f4c70eb",
     "call 0x6f635580"
    ],
    [
     "0x6f4c70f0",
     "pop ebx"
    ],
    [
     "0x6f4c70f1",
     "test edi, edi"
    ],
    [
     "0x6f4c70f3",
     "je 0x6f4c7137"
    ],
    [
     "0x6f4c70f5",
     "mov edx, dword ptr [edi + 0x10]"
    ],
    [
     "0x6f4c70f8",
     "mov ecx, dword ptr [edi + 0xc]"
    ],
    [
     "0x6f4c70fb",
     "call 0x6f037350"
    ],
    [
     "0x6f4c7100",
     "test eax, eax"
    ],
    [
     "0x6f4c7102",
     "je 0x6f4c7137"
    ],
    [
     "0x6f4c7104",
     "xor ecx, ecx"
    ],
    [
     "0x6f4c7106",
     "cmp dword ptr [eax + 0xc], 0x2b61676c"
    ],
    [
     "0x6f4c710d",
     "cmove ecx, eax"
    ],
    [
     "0x6f4c7110",
     "test ecx, ecx"
    ],
    [
     "0x6f4c7112",
     "je 0x6f4c7137"
    ],
    [
     "0x6f4c7114",
     "mov eax, dword ptr [ecx + 0x14]"
    ],
    [
     "0x6f4c7117",
     "mov dword ptr [esi + 0x84], eax"
    ],
    [
     "0x6f4c711d",
     "mov eax, dword ptr [ecx + 0x18]"
    ],
    [
     "0x6f4c7120",
     "mov ecx, edi"
    ],
    [
     "0x6f4c7122",
     "push -1"
    ],
    [
     "0x6f4c7124",
     "push -1"
    ],
    [
     "0x6f4c7126",
     "mov dword ptr [esi + 0x88], eax"
    ],
    [
     "0x6f4c712c",
     "call 0x6f6338e0"
    ],
    [
     "0x6f4c7131",
     "pop edi"
    ],
    [
     "0x6f4c7132",
     "pop esi"
    ],
    [
     "0x6f4c7133",
     "pop ebp"
    ],
    [
     "0x6f4c7134",
     "ret 4"
    ],
    [
     "0x6f4c7137",
     "push -1"
    ],
    [
     "0x6f4c7139",
     "push -1"
    ],
    [
     "0x6f4c713b",
     "mov ecx, edi"
    ],
    [
     "0x6f4c713d",
     "mov dword ptr [esi + 0x88], 0xffffffff"
    ],
    [
     "0x6f4c7147",
     "mov dword ptr [esi + 0x84], 0xffffffff"
    ],
    [
     "0x6f4c7151",
     "call 0x6f6338e0"
    ],
    [
     "0x6f4c7156",
     "pop edi"
    ],
    [
     "0x6f4c7157",
     "pop esi"
    ],
    [
     "0x6f4c7158",
     "pop ebp"
    ],
    [
     "0x6f4c7159",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f4c70a9",
     "call 0x6f46f440"
    ],
    [
     "0x6f4c70c3",
     "call 0x6f038ae0"
    ],
    [
     "0x6f4c70cf",
     "call 0x6f5dbbb0"
    ],
    [
     "0x6f4c70d8",
     "call 0x6f4d0770"
    ],
    [
     "0x6f4c70eb",
     "call 0x6f635580"
    ],
    [
     "0x6f4c70fb",
     "call 0x6f037350"
    ],
    [
     "0x6f4c712c",
     "call 0x6f6338e0"
    ],
    [
     "0x6f4c7151",
     "call 0x6f6338e0"
    ]
   ],
   "jumps": []
  },
  "0x6f5027d0": {
   "start": "0x6f5027d0",
   "end": "0x6f5027f0",
   "bytes": 32,
   "count": 12,
   "boundary": "seamless",
   "sha": "eef0ad2301f9f896052f03d150da73e98a53cf80bd3ee50781ab8f4b2d71eabe",
   "head8": "558bec8b4d0ce885",
   "seq": [
    [
     "0x6f5027d0",
     "push ebp"
    ],
    [
     "0x6f5027d1",
     "mov ebp, esp"
    ],
    [
     "0x6f5027d3",
     "mov ecx, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f5027d6",
     "call 0x6f662960"
    ],
    [
     "0x6f5027db",
     "cmp dword ptr [ebp + 0x10], 0"
    ],
    [
     "0x6f5027df",
     "jne 0x6f5027e3"
    ],
    [
     "0x6f5027e1",
     "neg eax"
    ],
    [
     "0x6f5027e3",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f5027e6",
     "push eax"
    ],
    [
     "0x6f5027e7",
     "call 0x6f23dac0"
    ],
    [
     "0x6f5027ec",
     "pop ebp"
    ],
    [
     "0x6f5027ed",
     "ret 0xc"
    ]
   ],
   "calls": [
    [
     "0x6f5027d6",
     "call 0x6f662960"
    ],
    [
     "0x6f5027e7",
     "call 0x6f23dac0"
    ]
   ],
   "jumps": []
  },
  "0x6f549670": {
   "start": "0x6f549670",
   "end": "0x6f54974d",
   "bytes": 221,
   "count": 82,
   "boundary": "ret+cc(3)",
   "sha": "e3e5212275a423127c2e97387d2512e416c00d3827f7f3c54c8767e21a7be9b1",
   "head8": "558bec83ec185657",
   "seq": [
    [
     "0x6f549670",
     "push ebp"
    ],
    [
     "0x6f549671",
     "mov ebp, esp"
    ],
    [
     "0x6f549673",
     "sub esp, 0x18"
    ],
    [
     "0x6f549676",
     "push esi"
    ],
    [
     "0x6f549677",
     "push edi"
    ],
    [
     "0x6f549678",
     "mov edi, ecx"
    ],
    [
     "0x6f54967a",
     "mov esi, dword ptr [edi + 0x30]"
    ],
    [
     "0x6f54967d",
     "test esi, esi"
    ],
    [
     "0x6f54967f",
     "jne 0x6f549688"
    ],
    [
     "0x6f549681",
     "call 0x6f038ae0"
    ],
    [
     "0x6f549686",
     "mov esi, eax"
    ],
    [
     "0x6f549688",
     "mov edx, dword ptr [esi]"
    ],
    [
     "0x6f54968a",
     "lea eax, [ebp - 0x18]"
    ],
    [
     "0x6f54968d",
     "push eax"
    ],
    [
     "0x6f54968e",
     "mov ecx, esi"
    ],
    [
     "0x6f549690",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f549696",
     "mov ecx, eax"
    ],
    [
     "0x6f549698",
     "call 0x6f03b720"
    ],
    [
     "0x6f54969d",
     "mov eax, dword ptr [ebp - 0x18]"
    ],
    [
     "0x6f5496a0",
     "mov ecx, esi"
    ],
    [
     "0x6f5496a2",
     "mov dword ptr [ebp - 0xc], eax"
    ],
    [
     "0x6f5496a5",
     "mov eax, dword ptr [ebp - 0x14]"
    ],
    [
     "0x6f5496a8",
     "mov dword ptr [ebp - 8], eax"
    ],
    [
     "0x6f5496ab",
     "mov eax, dword ptr [ebp - 0x10]"
    ],
    [
     "0x6f5496ae",
     "push 0"
    ],
    [
     "0x6f5496b0",
     "mov dword ptr [ebp - 4], eax"
    ],
    [
     "0x6f5496b3",
     "lea eax, [ebp - 0xc]"
    ],
    [
     "0x6f5496b6",
     "mov edx, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f5496b9",
     "push 0"
    ],
    [
     "0x6f5496bb",
     "push eax"
    ],
    [
     "0x6f5496bc",
     "call 0x6f650cb0"
    ],
    [
     "0x6f5496c1",
     "mov edx, dword ptr [esi]"
    ],
    [
     "0x6f5496c3",
     "xor ecx, ecx"
    ],
    [
     "0x6f5496c5",
     "push 0"
    ],
    [
     "0x6f5496c7",
     "push -1"
    ],
    [
     "0x6f5496c9",
     "push 0"
    ],
    [
     "0x6f5496cb",
     "push 0"
    ],
    [
     "0x6f5496cd",
     "push 0"
    ],
    [
     "0x6f5496cf",
     "push -1"
    ],
    [
     "0x6f5496d1",
     "test eax, eax"
    ],
    [
     "0x6f5496d3",
     "lea eax, [ebp - 8]"
    ],
    [
     "0x6f5496d6",
     "push 1"
    ],
    [
     "0x6f5496d8",
     "sete cl"
    ],
    [
     "0x6f5496db",
     "push ecx"
    ],
    [
     "0x6f5496dc",
     "push eax"
    ],
    [
     "0x6f5496dd",
     "lea eax, [ebp - 0xc]"
    ],
    [
     "0x6f5496e0",
     "mov ecx, esi"
    ],
    [
     "0x6f5496e2",
     "push eax"
    ],
    [
     "0x6f5496e3",
     "call dword ptr [edx + 0x180]"
    ],
    [
     "0x6f5496e9",
     "test dword ptr [edi + 0x20], 0x40000000"
    ],
    [
     "0x6f5496f0",
     "mov ecx, esi"
    ],
    [
     "0x6f5496f2",
     "je 0x6f549706"
    ],
    [
     "0x6f5496f4",
     "and dword ptr [edi + 0x20], 0xbfffffff"
    ],
    [
     "0x6f5496fb",
     "call 0x6f67eea0"
    ],
    [
     "0x6f549700",
     "and dword ptr [esi + 0x60], 0xffffffdf"
    ],
    [
     "0x6f549704",
     "jmp 0x6f549728"
    ],
    [
     "0x6f549706",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f549708",
     "call dword ptr [eax + 0x80]"
    ],
    [
     "0x6f54970e",
     "push 0"
    ],
    [
     "0x6f549710",
     "push 0"
    ],
    [
     "0x6f549712",
     "push 0"
    ],
    [
     "0x6f549714",
     "push 1"
    ],
    [
     "0x6f549716",
     "mov ecx, esi"
    ],
    [
     "0x6f549718",
     "call 0x6f46f180"
    ],
    [
     "0x6f54971d",
     "push 1"
    ],
    [
     "0x6f54971f",
     "push 1"
    ],
    [
     "0x6f549721",
     "mov ecx, edi"
    ],
    [
     "0x6f549723",
     "call 0x6f3e9fa0"
    ],
    [
     "0x6f549728",
     "test byte ptr [edi + 0x20], 4"
    ],
    [
     "0x6f54972c",
     "je 0x6f549747"
    ],
    [
     "0x6f54972e",
     "and dword ptr [edi + 0x20], 0xfffffffb"
    ],
    [
     "0x6f549732",
     "mov ecx, esi"
    ],
    [
     "0x6f549734",
     "call 0x6f65ae90"
    ],
    [
     "0x6f549739",
     "mov ecx, esi"
    ],
    [
     "0x6f54973b",
     "call 0x6f673b30"
    ],
    [
     "0x6f549740",
     "mov ecx, esi"
    ],
    [
     "0x6f549742",
     "call 0x6f6607d0"
    ],
    [
     "0x6f549747",
     "pop edi"
    ],
    [
     "0x6f549748",
     "pop esi"
    ],
    [
     "0x6f549749",
     "mov esp, ebp"
    ],
    [
     "0x6f54974b",
     "pop ebp"
    ],
    [
     "0x6f54974c",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f549681",
     "call 0x6f038ae0"
    ],
    [
     "0x6f549690",
     "call dword ptr [edx + 0xb8]"
    ],
    [
     "0x6f549698",
     "call 0x6f03b720"
    ],
    [
     "0x6f5496bc",
     "call 0x6f650cb0"
    ],
    [
     "0x6f5496e3",
     "call dword ptr [edx + 0x180]"
    ],
    [
     "0x6f5496fb",
     "call 0x6f67eea0"
    ],
    [
     "0x6f549708",
     "call dword ptr [eax + 0x80]"
    ],
    [
     "0x6f549718",
     "call 0x6f46f180"
    ],
    [
     "0x6f549723",
     "call 0x6f3e9fa0"
    ],
    [
     "0x6f549734",
     "call 0x6f65ae90"
    ],
    [
     "0x6f54973b",
     "call 0x6f673b30"
    ],
    [
     "0x6f549742",
     "call 0x6f6607d0"
    ]
   ],
   "jumps": [
    [
     "0x6f549704",
     "jmp 0x6f549728"
    ]
   ]
  },
  "0x6f635580": {
   "start": "0x6f635580",
   "end": "0x6f6355a8",
   "bytes": 40,
   "count": 14,
   "boundary": "ret+cc(8)",
   "sha": "1500ceac8eb3bed7bd302a4e3bb63672ab2e313a51e9eb3569d46d71f452667d",
   "head8": "558bec837d0c00ff",
   "seq": [
    [
     "0x6f635580",
     "push ebp"
    ],
    [
     "0x6f635581",
     "mov ebp, esp"
    ],
    [
     "0x6f635583",
     "cmp dword ptr [ebp + 0xc], 0"
    ],
    [
     "0x6f635587",
     "push dword ptr [ebp + 8]"
    ],
    [
     "0x6f63558a",
     "push 0xd01a0"
    ],
    [
     "0x6f63558f",
     "je 0x6f63559f"
    ],
    [
     "0x6f635591",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f635593",
     "push 0xd01a0"
    ],
    [
     "0x6f635598",
     "call dword ptr [eax + 8]"
    ],
    [
     "0x6f63559b",
     "pop ebp"
    ],
    [
     "0x6f63559c",
     "ret 8"
    ],
    [
     "0x6f63559f",
     "call 0x6f056e00"
    ],
    [
     "0x6f6355a4",
     "pop ebp"
    ],
    [
     "0x6f6355a5",
     "ret 8"
    ]
   ],
   "calls": [
    [
     "0x6f635598",
     "call dword ptr [eax + 8]"
    ],
    [
     "0x6f63559f",
     "call 0x6f056e00"
    ]
   ],
   "jumps": []
  },
  "0x6f656750": {
   "start": "0x6f656750",
   "end": "0x6f656871",
   "bytes": 289,
   "count": 87,
   "boundary": "ret+cc(12)",
   "sha": "f267cb107bd4e0fe0f9b88097597de3d837cb3161bdd6404ba0f51b49a53058f",
   "head8": "558bec6aff68f87c",
   "seq": [
    [
     "0x6f656750",
     "push ebp"
    ],
    [
     "0x6f656751",
     "mov ebp, esp"
    ],
    [
     "0x6f656753",
     "push -1"
    ],
    [
     "0x6f656755",
     "push 0x6f927cf8"
    ],
    [
     "0x6f65675a",
     "mov eax, dword ptr fs:[0]"
    ],
    [
     "0x6f656760",
     "push eax"
    ],
    [
     "0x6f656761",
     "sub esp, 0x10"
    ],
    [
     "0x6f656764",
     "push ebx"
    ],
    [
     "0x6f656765",
     "push esi"
    ],
    [
     "0x6f656766",
     "push edi"
    ],
    [
     "0x6f656767",
     "mov eax, dword ptr [0x6fb6a774]"
    ],
    [
     "0x6f65676c",
     "xor eax, ebp"
    ],
    [
     "0x6f65676e",
     "push eax"
    ],
    [
     "0x6f65676f",
     "lea eax, [ebp - 0xc]"
    ],
    [
     "0x6f656772",
     "mov dword ptr fs:[0], eax"
    ],
    [
     "0x6f656778",
     "mov ebx, ecx"
    ],
    [
     "0x6f65677a",
     "mov eax, dword ptr [ebx + 0x1a0]"
    ],
    [
     "0x6f656780",
     "lea esi, [ebx + 0x19c]"
    ],
    [
     "0x6f656786",
     "and eax, dword ptr [esi]"
    ],
    [
     "0x6f656788",
     "cmp eax, -1"
    ],
    [
     "0x6f65678b",
     "je 0x6f656817"
    ],
    [
     "0x6f656791",
     "mov ecx, esi"
    ],
    [
     "0x6f656793",
     "call 0x6f044150"
    ],
    [
     "0x6f656798",
     "test eax, eax"
    ],
    [
     "0x6f65679a",
     "je 0x6f656817"
    ],
    [
     "0x6f65679c",
     "lea ecx, [eax + 0x2c]"
    ],
    [
     "0x6f65679f",
     "mov eax, dword ptr [ecx + 4]"
    ],
    [
     "0x6f6567a2",
     "and eax, dword ptr [ecx]"
    ],
    [
     "0x6f6567a4",
     "cmp eax, -1"
    ],
    [
     "0x6f6567a7",
     "je 0x6f656817"
    ],
    [
     "0x6f6567a9",
     "call 0x6f044150"
    ],
    [
     "0x6f6567ae",
     "mov edi, eax"
    ],
    [
     "0x6f6567b0",
     "test edi, edi"
    ],
    [
     "0x6f6567b2",
     "je 0x6f656817"
    ],
    [
     "0x6f6567b4",
     "mov eax, dword ptr [edi + 0x30]"
    ],
    [
     "0x6f6567b7",
     "lea ecx, [edi + 0x2c]"
    ],
    [
     "0x6f6567ba",
     "and eax, dword ptr [ecx]"
    ],
    [
     "0x6f6567bc",
     "cmp eax, -1"
    ],
    [
     "0x6f6567bf",
     "jne 0x6f6567c5"
    ],
    [
     "0x6f6567c1",
     "xor esi, esi"
    ],
    [
     "0x6f6567c3",
     "jmp 0x6f6567cc"
    ],
    [
     "0x6f6567c5",
     "call 0x6f044150"
    ],
    [
     "0x6f6567ca",
     "mov esi, eax"
    ],
    [
     "0x6f6567cc",
     "mov dword ptr [ebp - 0x18], 0"
    ],
    [
     "0x6f6567d3",
     "mov dword ptr [ebp - 0x1c], 0x6f952160"
    ],
    [
     "0x6f6567da",
     "mov dword ptr [ebp - 0x14], 0xd02a6"
    ],
    [
     "0x6f6567e1",
     "mov edx, dword ptr [ebx]"
    ],
    [
     "0x6f6567e3",
     "lea eax, [ebp - 0x1c]"
    ],
    [
     "0x6f6567e6",
     "push eax"
    ],
    [
     "0x6f6567e7",
     "mov ecx, ebx"
    ],
    [
     "0x6f6567e9",
     "mov dword ptr [ebp - 4], 0"
    ],
    [
     "0x6f6567f0",
     "mov dword ptr [ebp - 0x10], edi"
    ],
    [
     "0x6f6567f3",
     "call dword ptr [edx + 0x10]"
    ],
    [
     "0x6f6567f6",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f6567f8",
     "mov ecx, edi"
    ],
    [
     "0x6f6567fa",
     "call dword ptr [eax + 0x5c]"
    ],
    [
     "0x6f6567fd",
     "mov dword ptr [ebp - 4], 0xffffffff"
    ],
    [
     "0x6f656804",
     "mov edi, esi"
    ],
    [
     "0x6f656806",
     "mov dword ptr [ebp - 0x1c], 0x6f95214c"
    ],
    [
     "0x6f65680d",
     "test esi, esi"
    ],
    [
     "0x6f65680f",
     "jne 0x6f6567b4"
    ],
    [
     "0x6f656811",
     "lea esi, [ebx + 0x19c]"
    ],
    [
     "0x6f656817",
     "movq xmm0, qword ptr [esi]"
    ],
    [
     "0x6f65681b",
     "mov dword ptr [ebx + 0x1b4], 0"
    ],
    [
     "0x6f656825",
     "movq qword ptr [ebx + 0x1a8], xmm0"
    ],
    [
     "0x6f65682d",
     "mov eax, dword ptr [esi + 8]"
    ],
    [
     "0x6f656830",
     "mov dword ptr [ebx + 0x1b0], eax"
    ],
    [
     "0x6f656836",
     "mov eax, dword ptr [esi + 4]"
    ],
    [
     "0x6f656839",
     "and eax, dword ptr [esi]"
    ],
    [
     "0x6f65683b",
     "cmp eax, -1"
    ],
    [
     "0x6f65683e",
     "je 0x6f65685f"
    ],
    [
     "0x6f656840",
     "mov ecx, esi"
    ],
    [
     "0x6f656842",
     "call 0x6f044150"
    ],
    [
     "0x6f656847",
     "test eax, eax"
    ],
    [
     "0x6f656849",
     "je 0x6f65685f"
    ],
    [
     "0x6f65684b",
     "mov dword ptr [eax + 0x30], 0xffffffff"
    ],
    [
     "0x6f656852",
     "mov dword ptr [eax + 0x2c], 0xffffffff"
    ],
    [
     "0x6f656859",
     "inc dword ptr [ebx + 0x1b4]"
    ],
    [
     "0x6f65685f",
     "mov ecx, dword ptr [ebp - 0xc]"
    ],
    [
     "0x6f656862",
     "mov dword ptr fs:[0], ecx"
    ],
    [
     "0x6f656869",
     "pop ecx"
    ],
    [
     "0x6f65686a",
     "pop edi"
    ],
    [
     "0x6f65686b",
     "pop esi"
    ],
    [
     "0x6f65686c",
     "pop ebx"
    ],
    [
     "0x6f65686d",
     "mov esp, ebp"
    ],
    [
     "0x6f65686f",
     "pop ebp"
    ],
    [
     "0x6f656870",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f656793",
     "call 0x6f044150"
    ],
    [
     "0x6f6567a9",
     "call 0x6f044150"
    ],
    [
     "0x6f6567c5",
     "call 0x6f044150"
    ],
    [
     "0x6f6567f3",
     "call dword ptr [edx + 0x10]"
    ],
    [
     "0x6f6567fa",
     "call dword ptr [eax + 0x5c]"
    ],
    [
     "0x6f656842",
     "call 0x6f044150"
    ]
   ],
   "jumps": [
    [
     "0x6f6567c3",
     "jmp 0x6f6567cc"
    ]
   ]
  },
  "0x6f662900": {
   "start": "0x6f662900",
   "end": "0x6f662959",
   "bytes": 89,
   "count": 40,
   "boundary": "ret+cc(7)",
   "sha": "c9222f9738f0aee2d02849438b5d66d91bfd118cfe12ae9e69eca6c855120502",
   "head8": "558bec5156894dfc",
   "seq": [
    [
     "0x6f662900",
     "push ebp"
    ],
    [
     "0x6f662901",
     "mov ebp, esp"
    ],
    [
     "0x6f662903",
     "push ecx"
    ],
    [
     "0x6f662904",
     "push esi"
    ],
    [
     "0x6f662905",
     "mov dword ptr [ebp - 4], ecx"
    ],
    [
     "0x6f662908",
     "lea ecx, [ebp - 4]"
    ],
    [
     "0x6f66290b",
     "push edi"
    ],
    [
     "0x6f66290c",
     "call 0x6f17a710"
    ],
    [
     "0x6f662911",
     "mov esi, eax"
    ],
    [
     "0x6f662913",
     "mov eax, dword ptr [0x6fbec494]"
    ],
    [
     "0x6f662918",
     "cmp eax, -1"
    ],
    [
     "0x6f66291b",
     "je 0x6f662948"
    ],
    [
     "0x6f66291d",
     "mov ecx, dword ptr [0x6fbec48c]"
    ],
    [
     "0x6f662923",
     "and eax, esi"
    ],
    [
     "0x6f662925",
     "lea edx, [eax + eax*2]"
    ],
    [
     "0x6f662928",
     "lea edi, [ecx + edx*4]"
    ],
    [
     "0x6f66292b",
     "mov ecx, dword ptr [edi + 8]"
    ],
    [
     "0x6f66292e",
     "test ecx, ecx"
    ],
    [
     "0x6f662930",
     "jle 0x6f662948"
    ],
    [
     "0x6f662932",
     "mov eax, dword ptr [ebp - 4]"
    ],
    [
     "0x6f662935",
     "cmp dword ptr [ecx], esi"
    ],
    [
     "0x6f662937",
     "jne 0x6f66293e"
    ],
    [
     "0x6f662939",
     "cmp dword ptr [ecx + 0x14], eax"
    ],
    [
     "0x6f66293c",
     "je 0x6f662950"
    ],
    [
     "0x6f66293e",
     "mov edx, dword ptr [edi]"
    ],
    [
     "0x6f662940",
     "mov ecx, dword ptr [edx + ecx + 4]"
    ],
    [
     "0x6f662944",
     "test ecx, ecx"
    ],
    [
     "0x6f662946",
     "jg 0x6f662935"
    ],
    [
     "0x6f662948",
     "pop edi"
    ],
    [
     "0x6f662949",
     "xor eax, eax"
    ],
    [
     "0x6f66294b",
     "pop esi"
    ],
    [
     "0x6f66294c",
     "mov esp, ebp"
    ],
    [
     "0x6f66294e",
     "pop ebp"
    ],
    [
     "0x6f66294f",
     "ret"
    ],
    [
     "0x6f662950",
     "mov eax, dword ptr [ecx + 0x60]"
    ],
    [
     "0x6f662953",
     "pop edi"
    ],
    [
     "0x6f662954",
     "pop esi"
    ],
    [
     "0x6f662955",
     "mov esp, ebp"
    ],
    [
     "0x6f662957",
     "pop ebp"
    ],
    [
     "0x6f662958",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f66290c",
     "call 0x6f17a710"
    ]
   ],
   "jumps": []
  },
  "0x6f662960": {
   "start": "0x6f662960",
   "end": "0x6f6629b9",
   "bytes": 89,
   "count": 40,
   "boundary": "ret+cc(7)",
   "sha": "d7987fb8b4cc53c960c707f50f4d2792b18387f7d206ee9dbb1464246c1c3620",
   "head8": "558bec5156894dfc",
   "seq": [
    [
     "0x6f662960",
     "push ebp"
    ],
    [
     "0x6f662961",
     "mov ebp, esp"
    ],
    [
     "0x6f662963",
     "push ecx"
    ],
    [
     "0x6f662964",
     "push esi"
    ],
    [
     "0x6f662965",
     "mov dword ptr [ebp - 4], ecx"
    ],
    [
     "0x6f662968",
     "lea ecx, [ebp - 4]"
    ],
    [
     "0x6f66296b",
     "push edi"
    ],
    [
     "0x6f66296c",
     "call 0x6f17a710"
    ],
    [
     "0x6f662971",
     "mov esi, eax"
    ],
    [
     "0x6f662973",
     "mov eax, dword ptr [0x6fbec494]"
    ],
    [
     "0x6f662978",
     "cmp eax, -1"
    ],
    [
     "0x6f66297b",
     "je 0x6f6629a8"
    ],
    [
     "0x6f66297d",
     "mov ecx, dword ptr [0x6fbec48c]"
    ],
    [
     "0x6f662983",
     "and eax, esi"
    ],
    [
     "0x6f662985",
     "lea edx, [eax + eax*2]"
    ],
    [
     "0x6f662988",
     "lea edi, [ecx + edx*4]"
    ],
    [
     "0x6f66298b",
     "mov ecx, dword ptr [edi + 8]"
    ],
    [
     "0x6f66298e",
     "test ecx, ecx"
    ],
    [
     "0x6f662990",
     "jle 0x6f6629a8"
    ],
    [
     "0x6f662992",
     "mov eax, dword ptr [ebp - 4]"
    ],
    [
     "0x6f662995",
     "cmp dword ptr [ecx], esi"
    ],
    [
     "0x6f662997",
     "jne 0x6f66299e"
    ],
    [
     "0x6f662999",
     "cmp dword ptr [ecx + 0x14], eax"
    ],
    [
     "0x6f66299c",
     "je 0x6f6629b0"
    ],
    [
     "0x6f66299e",
     "mov edx, dword ptr [edi]"
    ],
    [
     "0x6f6629a0",
     "mov ecx, dword ptr [edx + ecx + 4]"
    ],
    [
     "0x6f6629a4",
     "test ecx, ecx"
    ],
    [
     "0x6f6629a6",
     "jg 0x6f662995"
    ],
    [
     "0x6f6629a8",
     "pop edi"
    ],
    [
     "0x6f6629a9",
     "xor eax, eax"
    ],
    [
     "0x6f6629ab",
     "pop esi"
    ],
    [
     "0x6f6629ac",
     "mov esp, ebp"
    ],
    [
     "0x6f6629ae",
     "pop ebp"
    ],
    [
     "0x6f6629af",
     "ret"
    ],
    [
     "0x6f6629b0",
     "mov eax, dword ptr [ecx + 0x5c]"
    ],
    [
     "0x6f6629b3",
     "pop edi"
    ],
    [
     "0x6f6629b4",
     "pop esi"
    ],
    [
     "0x6f6629b5",
     "mov esp, ebp"
    ],
    [
     "0x6f6629b7",
     "pop ebp"
    ],
    [
     "0x6f6629b8",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f66296c",
     "call 0x6f17a710"
    ]
   ],
   "jumps": []
  },
  "0x6f668890": {
   "start": "0x6f668890",
   "end": "0x6f6688b1",
   "bytes": 33,
   "count": 14,
   "boundary": "ret+cc(12)",
   "sha": "8220829e1fe5a6d1eac1edb74559a6ff641bd9067cb7a0b1f5e50236745a29d3",
   "head8": "568b353842be6f85",
   "seq": [
    [
     "0x6f668890",
     "push esi"
    ],
    [
     "0x6f668891",
     "mov esi, dword ptr [0x6fbe4238]"
    ],
    [
     "0x6f668897",
     "test esi, esi"
    ],
    [
     "0x6f668899",
     "jne 0x6f66889f"
    ],
    [
     "0x6f66889b",
     "xor eax, eax"
    ],
    [
     "0x6f66889d",
     "pop esi"
    ],
    [
     "0x6f66889e",
     "ret"
    ],
    [
     "0x6f66889f",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f6688a1",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f6688a7",
     "push eax"
    ],
    [
     "0x6f6688a8",
     "mov ecx, esi"
    ],
    [
     "0x6f6688aa",
     "call 0x6f1c3330"
    ],
    [
     "0x6f6688af",
     "pop esi"
    ],
    [
     "0x6f6688b0",
     "ret"
    ]
   ],
   "calls": [
    [
     "0x6f6688a1",
     "call dword ptr [eax + 0xec]"
    ],
    [
     "0x6f6688aa",
     "call 0x6f1c3330"
    ]
   ],
   "jumps": []
  },
  "0x6f66b660": {
   "start": "0x6f66b660",
   "end": "0x6f66b66b",
   "bytes": 11,
   "count": 2,
   "boundary": "jmp+cc(5)",
   "sha": "e95d69b5c84b34e5b4a2903c105e8bfd18a9b231a98b6443ee8385402ad27ea0",
   "head8": "ff8198010000e9b5",
   "seq": [
    [
     "0x6f66b660",
     "inc dword ptr [ecx + 0x198]"
    ],
    [
     "0x6f66b666",
     "jmp 0x6f676620"
    ]
   ],
   "calls": [],
   "jumps": [
    [
     "0x6f66b666",
     "jmp 0x6f676620"
    ]
   ]
  },
  "0x6f674540": {
   "start": "0x6f674540",
   "end": "0x6f674647",
   "bytes": 263,
   "count": 77,
   "boundary": "jmp+cc(9)",
   "sha": "705835e50d2c4902e2d77caa060b0913d087a51f9da1842c616fd5d3b49afcbd",
   "head8": "558bec568bf1f746",
   "seq": [
    [
     "0x6f674540",
     "push ebp"
    ],
    [
     "0x6f674541",
     "mov ebp, esp"
    ],
    [
     "0x6f674543",
     "push esi"
    ],
    [
     "0x6f674544",
     "mov esi, ecx"
    ],
    [
     "0x6f674546",
     "test dword ptr [esi + 0x5c], 0x100"
    ],
    [
     "0x6f67454d",
     "jne 0x6f6745e7"
    ],
    [
     "0x6f674553",
     "cmp dword ptr [esi + 0x1b4], 0x1f4"
    ],
    [
     "0x6f67455d",
     "jg 0x6f6745e7"
    ],
    [
     "0x6f674563",
     "mov eax, dword ptr [esi + 0x1a0]"
    ],
    [
     "0x6f674569",
     "and eax, dword ptr [esi + 0x19c]"
    ],
    [
     "0x6f67456f",
     "push ebx"
    ],
    [
     "0x6f674570",
     "push edi"
    ],
    [
     "0x6f674571",
     "cmp eax, -1"
    ],
    [
     "0x6f674574",
     "jne 0x6f6745ec"
    ],
    [
     "0x6f674576",
     "xor ebx, ebx"
    ],
    [
     "0x6f674578",
     "mov edi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f67457b",
     "lea ecx, [esi + 0x19c]"
    ],
    [
     "0x6f674581",
     "push edi"
    ],
    [
     "0x6f674582",
     "call 0x6f206680"
    ],
    [
     "0x6f674587",
     "push ebx"
    ],
    [
     "0x6f674588",
     "mov ecx, edi"
    ],
    [
     "0x6f67458a",
     "call 0x6f67b410"
    ],
    [
     "0x6f67458f",
     "mov eax, dword ptr [esi + 0x1ac]"
    ],
    [
     "0x6f674595",
     "and eax, dword ptr [esi + 0x1a8]"
    ],
    [
     "0x6f67459b",
     "cmp eax, -1"
    ],
    [
     "0x6f67459e",
     "je 0x6f6745af"
    ],
    [
     "0x6f6745a0",
     "lea ecx, [esi + 0x1a8]"
    ],
    [
     "0x6f6745a6",
     "call 0x6f044150"
    ],
    [
     "0x6f6745ab",
     "test eax, eax"
    ],
    [
     "0x6f6745ad",
     "jne 0x6f6745bb"
    ],
    [
     "0x6f6745af",
     "push edi"
    ],
    [
     "0x6f6745b0",
     "lea ecx, [esi + 0x1a8]"
    ],
    [
     "0x6f6745b6",
     "call 0x6f206680"
    ],
    [
     "0x6f6745bb",
     "inc dword ptr [esi + 0x1b4]"
    ],
    [
     "0x6f6745c1",
     "lea ecx, [esi + 0x174]"
    ],
    [
     "0x6f6745c7",
     "mov eax, dword ptr [ecx + 4]"
    ],
    [
     "0x6f6745ca",
     "and eax, dword ptr [ecx]"
    ],
    [
     "0x6f6745cc",
     "cmp eax, -1"
    ],
    [
     "0x6f6745cf",
     "je 0x6f6745da"
    ],
    [
     "0x6f6745d1",
     "call 0x6f044150"
    ],
    [
     "0x6f6745d6",
     "test eax, eax"
    ],
    [
     "0x6f6745d8",
     "jne 0x6f6745e5"
    ],
    [
     "0x6f6745da",
     "push dword ptr [ebp + 0x10]"
    ],
    [
     "0x6f6745dd",
     "mov ecx, esi"
    ],
    [
     "0x6f6745df",
     "push edi"
    ],
    [
     "0x6f6745e0",
     "call 0x6f65d4b0"
    ],
    [
     "0x6f6745e5",
     "pop edi"
    ],
    [
     "0x6f6745e6",
     "pop ebx"
    ],
    [
     "0x6f6745e7",
     "pop esi"
    ],
    [
     "0x6f6745e8",
     "pop ebp"
    ],
    [
     "0x6f6745e9",
     "ret 0xc"
    ],
    [
     "0x6f6745ec",
     "lea ecx, [esi + 0x19c]"
    ],
    [
     "0x6f6745f2",
     "call 0x6f044150"
    ],
    [
     "0x6f6745f7",
     "mov ebx, eax"
    ],
    [
     "0x6f6745f9",
     "test ebx, ebx"
    ],
    [
     "0x6f6745fb",
     "je 0x6f674578"
    ],
    [
     "0x6f674601",
     "cmp dword ptr [ebp + 0xc], 0"
    ],
    [
     "0x6f674605",
     "je 0x6f674578"
    ],
    [
     "0x6f67460b",
     "mov ecx, dword ptr [ebx + 0x30]"
    ],
    [
     "0x6f67460e",
     "and ecx, dword ptr [ebx + 0x2c]"
    ],
    [
     "0x6f674611",
     "cmp ecx, -1"
    ],
    [
     "0x6f674614",
     "jne 0x6f67461f"
    ],
    [
     "0x6f674616",
     "mov dword ptr [ebp + 0xc], 0"
    ],
    [
     "0x6f67461d",
     "jmp 0x6f67462a"
    ],
    [
     "0x6f67461f",
     "lea ecx, [ebx + 0x2c]"
    ],
    [
     "0x6f674622",
     "call 0x6f044150"
    ],
    [
     "0x6f674627",
     "mov dword ptr [ebp + 0xc], eax"
    ],
    [
     "0x6f67462a",
     "mov edi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f67462d",
     "mov ecx, ebx"
    ],
    [
     "0x6f67462f",
     "push edi"
    ],
    [
     "0x6f674630",
     "call 0x6f67b410"
    ],
    [
     "0x6f674635",
     "mov ebx, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f674638",
     "mov ecx, edi"
    ],
    [
     "0x6f67463a",
     "push ebx"
    ],
    [
     "0x6f67463b",
     "call 0x6f67b410"
    ],
    [
     "0x6f674640",
     "test ebx, ebx"
    ],
    [
     "0x6f674642",
     "jmp 0x6f6745ad"
    ]
   ],
   "calls": [
    [
     "0x6f674582",
     "call 0x6f206680"
    ],
    [
     "0x6f67458a",
     "call 0x6f67b410"
    ],
    [
     "0x6f6745a6",
     "call 0x6f044150"
    ],
    [
     "0x6f6745b6",
     "call 0x6f206680"
    ],
    [
     "0x6f6745d1",
     "call 0x6f044150"
    ],
    [
     "0x6f6745e0",
     "call 0x6f65d4b0"
    ],
    [
     "0x6f6745f2",
     "call 0x6f044150"
    ],
    [
     "0x6f674622",
     "call 0x6f044150"
    ],
    [
     "0x6f674630",
     "call 0x6f67b410"
    ],
    [
     "0x6f67463b",
     "call 0x6f67b410"
    ]
   ],
   "jumps": [
    [
     "0x6f67461d",
     "jmp 0x6f67462a"
    ],
    [
     "0x6f674642",
     "jmp 0x6f6745ad"
    ]
   ]
  },
  "0x6f676f60": {
   "start": "0x6f676f60",
   "end": "0x6f676ff1",
   "bytes": 145,
   "count": 44,
   "boundary": "ret+cc(12)",
   "sha": "ae892474b5858c33a9602d71e6f4cff843b8c11c9e32c78d8600e61ab976bb84",
   "head8": "558bec568bf10fb6",
   "seq": [
    [
     "0x6f676f60",
     "push ebp"
    ],
    [
     "0x6f676f61",
     "mov ebp, esp"
    ],
    [
     "0x6f676f63",
     "push esi"
    ],
    [
     "0x6f676f64",
     "mov esi, ecx"
    ],
    [
     "0x6f676f66",
     "movzx eax, byte ptr [esi + 0x33]"
    ],
    [
     "0x6f676f6a",
     "add eax, -0x41"
    ],
    [
     "0x6f676f6d",
     "cmp eax, 0x19"
    ],
    [
     "0x6f676f70",
     "ja 0x6f676f80"
    ],
    [
     "0x6f676f72",
     "test dword ptr [esi + 0x5c], 0x40000000"
    ],
    [
     "0x6f676f79",
     "jne 0x6f676f80"
    ],
    [
     "0x6f676f7b",
     "call 0x6f6773b0"
    ],
    [
     "0x6f676f80",
     "mov ecx, esi"
    ],
    [
     "0x6f676f82",
     "call 0x6f655ee0"
    ],
    [
     "0x6f676f87",
     "mov ecx, esi"
    ],
    [
     "0x6f676f89",
     "call 0x6f66b660"
    ],
    [
     "0x6f676f8e",
     "cmp dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f676f92",
     "je 0x6f676fa0"
    ],
    [
     "0x6f676f94",
     "push 0xd015a"
    ],
    [
     "0x6f676f99",
     "mov ecx, esi"
    ],
    [
     "0x6f676f9b",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fa0",
     "push 0xd0164"
    ],
    [
     "0x6f676fa5",
     "mov ecx, esi"
    ],
    [
     "0x6f676fa7",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fac",
     "cmp dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f676fb0",
     "je 0x6f676fc4"
    ],
    [
     "0x6f676fb2",
     "cmp dword ptr [ebp + 0xc], 0"
    ],
    [
     "0x6f676fb6",
     "je 0x6f676fc4"
    ],
    [
     "0x6f676fb8",
     "push 0xd0156"
    ],
    [
     "0x6f676fbd",
     "mov ecx, esi"
    ],
    [
     "0x6f676fbf",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fc4",
     "push 0xd0178"
    ],
    [
     "0x6f676fc9",
     "mov ecx, esi"
    ],
    [
     "0x6f676fcb",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fd0",
     "push 0xd0144"
    ],
    [
     "0x6f676fd5",
     "mov ecx, esi"
    ],
    [
     "0x6f676fd7",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fdc",
     "push 0"
    ],
    [
     "0x6f676fde",
     "mov ecx, esi"
    ],
    [
     "0x6f676fe0",
     "call 0x6f675070"
    ],
    [
     "0x6f676fe5",
     "mov ecx, esi"
    ],
    [
     "0x6f676fe7",
     "call 0x6f6607d0"
    ],
    [
     "0x6f676fec",
     "pop esi"
    ],
    [
     "0x6f676fed",
     "pop ebp"
    ],
    [
     "0x6f676fee",
     "ret 8"
    ]
   ],
   "calls": [
    [
     "0x6f676f7b",
     "call 0x6f6773b0"
    ],
    [
     "0x6f676f82",
     "call 0x6f655ee0"
    ],
    [
     "0x6f676f89",
     "call 0x6f66b660"
    ],
    [
     "0x6f676f9b",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fa7",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fbf",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fcb",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fd7",
     "call 0x6f6747f0"
    ],
    [
     "0x6f676fe0",
     "call 0x6f675070"
    ],
    [
     "0x6f676fe7",
     "call 0x6f6607d0"
    ]
   ],
   "jumps": []
  },
  "0x6f67b290": {
   "start": "0x6f67b290",
   "end": "0x6f67b2ec",
   "bytes": 92,
   "count": 29,
   "boundary": "ret+cc(4)",
   "sha": "ccbfd74c2f2e5f9c4062e09d516685ab35125be306434e620ddc435bab933cc9",
   "head8": "558bec568bf18b4d",
   "seq": [
    [
     "0x6f67b290",
     "push ebp"
    ],
    [
     "0x6f67b291",
     "mov ebp, esp"
    ],
    [
     "0x6f67b293",
     "push esi"
    ],
    [
     "0x6f67b294",
     "mov esi, ecx"
    ],
    [
     "0x6f67b296",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f67b299",
     "test ecx, ecx"
    ],
    [
     "0x6f67b29b",
     "je 0x6f67b2d3"
    ],
    [
     "0x6f67b29d",
     "mov edx, dword ptr [ecx + 0x10]"
    ],
    [
     "0x6f67b2a0",
     "mov ecx, dword ptr [ecx + 0xc]"
    ],
    [
     "0x6f67b2a3",
     "call 0x6f037350"
    ],
    [
     "0x6f67b2a8",
     "test eax, eax"
    ],
    [
     "0x6f67b2aa",
     "je 0x6f67b2d3"
    ],
    [
     "0x6f67b2ac",
     "xor ecx, ecx"
    ],
    [
     "0x6f67b2ae",
     "cmp dword ptr [eax + 0xc], 0x2b61676c"
    ],
    [
     "0x6f67b2b5",
     "cmove ecx, eax"
    ],
    [
     "0x6f67b2b8",
     "test ecx, ecx"
    ],
    [
     "0x6f67b2ba",
     "je 0x6f67b2d3"
    ],
    [
     "0x6f67b2bc",
     "mov eax, dword ptr [ecx + 0x14]"
    ],
    [
     "0x6f67b2bf",
     "mov dword ptr [esi + 0x250], eax"
    ],
    [
     "0x6f67b2c5",
     "mov eax, dword ptr [ecx + 0x18]"
    ],
    [
     "0x6f67b2c8",
     "mov dword ptr [esi + 0x254], eax"
    ],
    [
     "0x6f67b2ce",
     "pop esi"
    ],
    [
     "0x6f67b2cf",
     "pop ebp"
    ],
    [
     "0x6f67b2d0",
     "ret 4"
    ],
    [
     "0x6f67b2d3",
     "mov dword ptr [esi + 0x254], 0xffffffff"
    ],
    [
     "0x6f67b2dd",
     "mov dword ptr [esi + 0x250], 0xffffffff"
    ],
    [
     "0x6f67b2e7",
     "pop esi"
    ],
    [
     "0x6f67b2e8",
     "pop ebp"
    ],
    [
     "0x6f67b2e9",
     "ret 4"
    ]
   ],
   "calls": [
    [
     "0x6f67b2a3",
     "call 0x6f037350"
    ]
   ],
   "jumps": []
  },
  "0x6f67eee0": {
   "start": "0x6f67eee0",
   "end": "0x6f67ef52",
   "bytes": 114,
   "count": 37,
   "boundary": "ret+cc(12)",
   "sha": "026dd7b07a83543bc1ac868b00adaa4ebf7abb0d437ba819859862e1d3235029",
   "head8": "558bec56578bf9e8",
   "seq": [
    [
     "0x6f67eee0",
     "push ebp"
    ],
    [
     "0x6f67eee1",
     "mov ebp, esp"
    ],
    [
     "0x6f67eee3",
     "push esi"
    ],
    [
     "0x6f67eee4",
     "push edi"
    ],
    [
     "0x6f67eee5",
     "mov edi, ecx"
    ],
    [
     "0x6f67eee7",
     "call 0x6f660a00"
    ],
    [
     "0x6f67eeec",
     "mov esi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f67eeef",
     "lea ecx, [edi + 0x180]"
    ],
    [
     "0x6f67eef5",
     "push 0"
    ],
    [
     "0x6f67eef7",
     "push 0"
    ],
    [
     "0x6f67eef9",
     "push edi"
    ],
    [
     "0x6f67eefa",
     "push 0xd019d"
    ],
    [
     "0x6f67eeff",
     "push esi"
    ],
    [
     "0x6f67ef00",
     "call 0x6f043700"
    ],
    [
     "0x6f67ef05",
     "movss xmm1, dword ptr [esi]"
    ],
    [
     "0x6f67ef09",
     "ucomiss xmm1, dword ptr [0x6fbb81d4]"
    ],
    [
     "0x6f67ef10",
     "lahf"
    ],
    [
     "0x6f67ef11",
     "test ah, 0x44"
    ],
    [
     "0x6f67ef14",
     "jnp 0x6f67ef4c"
    ],
    [
     "0x6f67ef16",
     "movss xmm0, dword ptr [ebp + 0xc]"
    ],
    [
     "0x6f67ef1b",
     "ucomiss xmm0, dword ptr [0x6f950d84]"
    ],
    [
     "0x6f67ef22",
     "lahf"
    ],
    [
     "0x6f67ef23",
     "test ah, 0x44"
    ],
    [
     "0x6f67ef26",
     "jnp 0x6f67ef4c"
    ],
    [
     "0x6f67ef28",
     "divss xmm0, xmm1"
    ],
    [
     "0x6f67ef2c",
     "push ecx"
    ],
    [
     "0x6f67ef2d",
     "mov ecx, edi"
    ],
    [
     "0x6f67ef2f",
     "movss dword ptr [esp], xmm0"
    ],
    [
     "0x6f67ef34",
     "call 0x6f6a0ad0"
    ],
    [
     "0x6f67ef39",
     "mov edx, 7"
    ],
    [
     "0x6f67ef3e",
     "mov ecx, eax"
    ],
    [
     "0x6f67ef40",
     "call 0x6f18ed50"
    ],
    [
     "0x6f67ef45",
     "or dword ptr [edi + 0x280], 0x40"
    ],
    [
     "0x6f67ef4c",
     "pop edi"
    ],
    [
     "0x6f67ef4d",
     "pop esi"
    ],
    [
     "0x6f67ef4e",
     "pop ebp"
    ],
    [
     "0x6f67ef4f",
     "ret 8"
    ]
   ],
   "calls": [
    [
     "0x6f67eee7",
     "call 0x6f660a00"
    ],
    [
     "0x6f67ef00",
     "call 0x6f043700"
    ],
    [
     "0x6f67ef34",
     "call 0x6f6a0ad0"
    ],
    [
     "0x6f67ef40",
     "call 0x6f18ed50"
    ]
   ],
   "jumps": []
  }
 },
 "closed10": {
  "0x6f037350": {
   "start": "0x6f037350",
   "end": "0x6f0373be",
   "bytes": 110,
   "count": 47,
   "boundary": "ret+cc(2)",
   "sha": "5c1839d5a77260ce08d058d5f901920b1c86ce0a045bc1a0c97e0f13039efcb4",
   "src": "e0278/e0318"
  },
  "0x6f038ae0": {
   "start": "0x6f038ae0",
   "end": "0x6f038b11",
   "bytes": 49,
   "count": 18,
   "boundary": "ret+cc(12)",
   "sha": "b26c7f2be5f850676a80574cb424ac288d4beca54f2298d713f9330887c07311",
   "src": "e0278/closureFN_DEFAULT_UNIT_FETCH"
  },
  "0x6f039860": {
   "start": "0x6f039860",
   "end": "0x6f03986f",
   "bytes": 15,
   "count": 5,
   "boundary": "ret+cc(1)",
   "sha": "471085d981fa57807bd1e27fc125d90cc14895e9070df472822583d7de1fc37a",
   "src": "e0318"
  },
  "0x6f039900": {
   "start": "0x6f039900",
   "end": "0x6f039925",
   "bytes": 37,
   "count": 14,
   "boundary": "ret+cc(11)",
   "sha": "18404dfe1eb0b821b26cd05fbadc681d6f8a70d86cfb268b6756bf6daafd6ba8",
   "src": "e0318"
  },
  "0x6f03b720": {
   "start": "0x6f03b720",
   "end": "0x6f03b748",
   "bytes": 40,
   "count": 13,
   "boundary": "ret+cc(8)",
   "sha": "2e76a0c10327a244d7e5e89a5a570faed2d471b55ab65f56d3f0733e7b1a9222",
   "src": "e0278/e0313"
  },
  "0x6f044150": {
   "start": "0x6f044150",
   "end": "0x6f04416b",
   "bytes": 27,
   "count": 11,
   "boundary": "ret+cc(5)",
   "sha": "8d8ddceb27044ae9fd7c8ffa88a7b0eb21c49ff8b6bdd46b2947edd6d11bae5d",
   "src": "e0313/e0318"
  },
  "0x6f1c3330": {
   "start": "0x6f1c3330",
   "end": "0x6f1c333e",
   "bytes": 14,
   "count": 6,
   "boundary": "ret+cc(2)",
   "sha": "89021ca73042b6810528ad3eb4ededeedf2374f31ad3ef94d12c33d227b2337f",
   "src": "e0278"
  },
  "0x6f46f440": {
   "start": "0x6f46f440",
   "end": "0x6f46f56c",
   "bytes": 300,
   "count": 108,
   "boundary": "ret+cc(4)",
   "sha": "fd6b2fca5a9564dc04c3f59a0fd52abd4cde61895c1a947826ec641a1fee3202",
   "src": "e0278/closure4CCgetter"
  },
  "0x6f662bf0": {
   "start": "0x6f662bf0",
   "end": "0x6f662cb5",
   "bytes": 197,
   "count": 71,
   "boundary": "ret+cc(11)",
   "sha": "c047711927928aeec1ada622eb2cb7db63955e2a79802494b85fb893f63937a6",
   "src": "closure/e0310close"
  },
  "0x6f67e640": {
   "start": "0x6f67e640",
   "end": "0x6f67e73c",
   "bytes": 252,
   "count": 87,
   "boundary": "ret+cc(4)",
   "sha": "44289fd202c5c5bd38883b55a0c950d8255c7563ddd2070da737140b36a016e5",
   "src": "closure/e0310close"
  }
 },
 "vtrows": {
  ".?AVCAbilityTrain@@": {
   "vt": "0x6f9d76c4",
   "s340": "0x6f5871d0",
   "s344": "0x6f568130"
  },
  ".?AVCAbilitySacrifice@@": {
   "vt": "0x6f9d7a24",
   "s340": "0x6f4ff8e0",
   "s344": "0x6f4e92d0"
  },
  ".?AVCAbilityBuild@@": {
   "vt": "0x6f9ea160",
   "s340": "0x6f526910",
   "s344": "0x6f5266d0"
  },
  ".?AVCAbilityHumanBuild@@": {
   "vt": "0x6f9ea828",
   "s340": "0x6f526920",
   "s344": "0x6f5266d0"
  },
  ".?AVCAbilityNightElfBuild@@": {
   "vt": "0x6f9eaef0",
   "s340": "0x6f526a70",
   "s344": "0x6f526740"
  },
  ".?AVCAbilityUndeadBuild@@": {
   "vt": "0x6f9eb254",
   "s340": "0x6f526be0",
   "s344": "0x6f526790"
  },
  ".?AVCAbilityNeutralBuild@@": {
   "vt": "0x6f9ea4c4",
   "s340": "0x6f5269d0",
   "s344": "0x6f5266e0"
  },
  ".?AVCAbilityOrcBuild@@": {
   "vt": "0x6f9eab8c",
   "s340": "0x6f5269d0",
   "s344": "0x6f5266e0"
  },
  ".?AVCAbilityNagaBuild@@": {
   "vt": "0x6f9eb5b8",
   "s340": "0x6f5269d0",
   "s344": "0x6f5266e0"
  }
 },
 "sec_census": {
  "n": 49,
  "targets": [
   "0x6f037350",
   "0x6f038ae0",
   "0x6f039860",
   "0x6f039900",
   "0x6f03b720",
   "0x6f043700",
   "0x6f044150",
   "0x6f056e00",
   "0x6f17a710",
   "0x6f18ed50",
   "0x6f1c3330",
   "0x6f206680",
   "0x6f20b240",
   "0x6f21d400",
   "0x6f23dac0",
   "0x6f242920",
   "0x6f34f3a0",
   "0x6f354fc0",
   "0x6f3daaa0",
   "0x6f3e9fa0",
   "0x6f46f180",
   "0x6f46f440",
   "0x6f4d0770",
   "0x6f5dbbb0",
   "0x6f6338e0",
   "0x6f633980",
   "0x6f635580",
   "0x6f64c440",
   "0x6f650cb0",
   "0x6f6525d0",
   "0x6f6525f0",
   "0x6f655ee0",
   "0x6f65ae90",
   "0x6f65d4b0",
   "0x6f6607d0",
   "0x6f660a00",
   "0x6f662960",
   "0x6f66a830",
   "0x6f66b660",
   "0x6f673b30",
   "0x6f6747f0",
   "0x6f675070",
   "0x6f676600",
   "0x6f676610",
   "0x6f6773b0",
   "0x6f6776c0",
   "0x6f67b410",
   "0x6f67eea0",
   "0x6f6a0ad0"
  ],
  "stations": {
   "0x6f039860": [
    [
     "0x6f23dac0",
     "0x6f23dace"
    ],
    [
     "0x6f23dac0",
     "0x6f23daee"
    ]
   ],
   "0x6f039900": [
    [
     "0x6f23dac0",
     "0x6f23dadd"
    ]
   ],
   "0x6f20b240": [
    [
     "0x6f23e630",
     "0x6f23e642"
    ]
   ],
   "0x6f242920": [
    [
     "0x6f23e630",
     "0x6f23e649"
    ],
    [
     "0x6f249350",
     "0x6f249366"
    ]
   ],
   "0x6f34f3a0": [
    [
     "0x6f23e630",
     "0x6f23e652"
    ],
    [
     "0x6f249350",
     "0x6f24936f"
    ]
   ],
   "0x6f354fc0": [
    [
     "0x6f23e630",
     "0x6f23e660"
    ]
   ],
   "0x6f21d400": [
    [
     "0x6f249350",
     "0x6f24935f"
    ]
   ],
   "0x6f038ae0": [
    [
     "0x6f3e4860",
     "0x6f3e4863"
    ],
    [
     "0x6f3e4860",
     "0x6f3e4875"
    ],
    [
     "0x6f408f50",
     "0x6f408f5b"
    ],
    [
     "0x6f4c7090",
     "0x6f4c70c3"
    ],
    [
     "0x6f549670",
     "0x6f549681"
    ]
   ],
   "0x6f64c440": [
    [
     "0x6f408f50",
     "0x6f408f67"
    ]
   ],
   "0x6f6776c0": [
    [
     "0x6f408f50",
     "0x6f408f86"
    ]
   ],
   "0x6f037350": [
    [
     "0x6f4126f0",
     "0x6f412703"
    ],
    [
     "0x6f4c7090",
     "0x6f4c70fb"
    ],
    [
     "0x6f67b290",
     "0x6f67b2a3"
    ]
   ],
   "0x6f6525d0": [
    [
     "0x6f41cfd0",
     "0x6f41cfdc"
    ]
   ],
   "0x6f6525f0": [
    [
     "0x6f41cfd0",
     "0x6f41cfe5"
    ]
   ],
   "0x6f66a830": [
    [
     "0x6f41cfd0",
     "0x6f41d000"
    ]
   ],
   "0x6f044150": [
    [
     "0x6f41cfd0",
     "0x6f41d01e"
    ],
    [
     "0x6f470da0",
     "0x6f470db7"
    ],
    [
     "0x6f470da0",
     "0x6f470dd9"
    ],
    [
     "0x6f470da0",
     "0x6f470dec"
    ],
    [
     "0x6f656750",
     "0x6f656793"
    ],
    [
     "0x6f656750",
     "0x6f6567a9"
    ],
    [
     "0x6f656750",
     "0x6f6567c5"
    ],
    [
     "0x6f656750",
     "0x6f656842"
    ],
    [
     "0x6f674540",
     "0x6f6745a6"
    ],
    [
     "0x6f674540",
     "0x6f6745d1"
    ],
    [
     "0x6f674540",
     "0x6f6745f2"
    ],
    [
     "0x6f674540",
     "0x6f674622"
    ]
   ],
   "0x6f46f440": [
    [
     "0x6f41cfd0",
     "0x6f41d03e"
    ],
    [
     "0x6f4c7090",
     "0x6f4c70a9"
    ]
   ],
   "0x6f3daaa0": [
    [
     "0x6f41cfd0",
     "0x6f41d04b"
    ]
   ],
   "0x6f6338e0": [
    [
     "0x6f46e110",
     "0x6f46e133"
    ],
    [
     "0x6f4c7090",
     "0x6f4c712c"
    ],
    [
     "0x6f4c7090",
     "0x6f4c7151"
    ]
   ],
   "0x6f676600": [
    [
     "0x6f46e110",
     "0x6f46e13a"
    ],
    [
     "0x6f471590",
     "0x6f4715b6"
    ]
   ],
   "0x6f676610": [
    [
     "0x6f46e110",
     "0x6f46e143"
    ],
    [
     "0x6f471590",
     "0x6f4715bf"
    ]
   ],
   "0x6f633980": [
    [
     "0x6f471590",
     "0x6f4715af"
    ]
   ],
   "0x6f5dbbb0": [
    [
     "0x6f4c7090",
     "0x6f4c70cf"
    ]
   ],
   "0x6f4d0770": [
    [
     "0x6f4c7090",
     "0x6f4c70d8"
    ]
   ],
   "0x6f635580": [
    [
     "0x6f4c7090",
     "0x6f4c70eb"
    ]
   ],
   "0x6f662960": [
    [
     "0x6f5027d0",
     "0x6f5027d6"
    ]
   ],
   "0x6f23dac0": [
    [
     "0x6f5027d0",
     "0x6f5027e7"
    ]
   ],
   "0x6f03b720": [
    [
     "0x6f549670",
     "0x6f549698"
    ]
   ],
   "0x6f650cb0": [
    [
     "0x6f549670",
     "0x6f5496bc"
    ]
   ],
   "0x6f67eea0": [
    [
     "0x6f549670",
     "0x6f5496fb"
    ]
   ],
   "0x6f46f180": [
    [
     "0x6f549670",
     "0x6f549718"
    ]
   ],
   "0x6f3e9fa0": [
    [
     "0x6f549670",
     "0x6f549723"
    ]
   ],
   "0x6f65ae90": [
    [
     "0x6f549670",
     "0x6f549734"
    ]
   ],
   "0x6f673b30": [
    [
     "0x6f549670",
     "0x6f54973b"
    ]
   ],
   "0x6f6607d0": [
    [
     "0x6f549670",
     "0x6f549742"
    ],
    [
     "0x6f676f60",
     "0x6f676fe7"
    ]
   ],
   "0x6f056e00": [
    [
     "0x6f635580",
     "0x6f63559f"
    ]
   ],
   "0x6f17a710": [
    [
     "0x6f662900",
     "0x6f66290c"
    ],
    [
     "0x6f662960",
     "0x6f66296c"
    ]
   ],
   "0x6f1c3330": [
    [
     "0x6f668890",
     "0x6f6688aa"
    ]
   ],
   "0x6f206680": [
    [
     "0x6f674540",
     "0x6f674582"
    ],
    [
     "0x6f674540",
     "0x6f6745b6"
    ]
   ],
   "0x6f67b410": [
    [
     "0x6f674540",
     "0x6f67458a"
    ],
    [
     "0x6f674540",
     "0x6f674630"
    ],
    [
     "0x6f674540",
     "0x6f67463b"
    ]
   ],
   "0x6f65d4b0": [
    [
     "0x6f674540",
     "0x6f6745e0"
    ]
   ],
   "0x6f6773b0": [
    [
     "0x6f676f60",
     "0x6f676f7b"
    ]
   ],
   "0x6f655ee0": [
    [
     "0x6f676f60",
     "0x6f676f82"
    ]
   ],
   "0x6f66b660": [
    [
     "0x6f676f60",
     "0x6f676f89"
    ]
   ],
   "0x6f6747f0": [
    [
     "0x6f676f60",
     "0x6f676f9b"
    ],
    [
     "0x6f676f60",
     "0x6f676fa7"
    ],
    [
     "0x6f676f60",
     "0x6f676fbf"
    ],
    [
     "0x6f676f60",
     "0x6f676fcb"
    ],
    [
     "0x6f676f60",
     "0x6f676fd7"
    ]
   ],
   "0x6f675070": [
    [
     "0x6f676f60",
     "0x6f676fe0"
    ]
   ],
   "0x6f660a00": [
    [
     "0x6f67eee0",
     "0x6f67eee7"
    ]
   ],
   "0x6f043700": [
    [
     "0x6f67eee0",
     "0x6f67ef00"
    ]
   ],
   "0x6f6a0ad0": [
    [
     "0x6f67eee0",
     "0x6f67ef34"
    ]
   ],
   "0x6f18ed50": [
    [
     "0x6f67eee0",
     "0x6f67ef40"
    ]
   ]
  }
 },
 "docs_partition": {
  "with_extent": [
   "0x6f037350",
   "0x6f038ae0",
   "0x6f039860",
   "0x6f039900",
   "0x6f03b720",
   "0x6f043700",
   "0x6f044150",
   "0x6f056e00",
   "0x6f17a710",
   "0x6f1c3330",
   "0x6f34f3a0",
   "0x6f354fc0",
   "0x6f3e9fa0",
   "0x6f46f440",
   "0x6f6607d0",
   "0x6f660a00",
   "0x6f673b30",
   "0x6f676600"
  ],
  "no_extent": [
   "0x6f18ed50",
   "0x6f206680",
   "0x6f20b240",
   "0x6f21d400",
   "0x6f23dac0",
   "0x6f242920",
   "0x6f3daaa0",
   "0x6f46f180",
   "0x6f4d0770",
   "0x6f5dbbb0",
   "0x6f6338e0",
   "0x6f633980",
   "0x6f635580",
   "0x6f64c440",
   "0x6f650cb0",
   "0x6f6525d0",
   "0x6f6525f0",
   "0x6f655ee0",
   "0x6f65ae90",
   "0x6f65d4b0",
   "0x6f662960",
   "0x6f66a830",
   "0x6f66b660",
   "0x6f6747f0",
   "0x6f675070",
   "0x6f676610",
   "0x6f6773b0",
   "0x6f6776c0",
   "0x6f67b410",
   "0x6f67eea0",
   "0x6f6a0ad0"
  ]
 },
 "consts": {
  "f_6f950d84_bytes": "00000000",
  "f_6f950d84_sec": ".rdata",
  "bss_6fbb81d4_mapped": false,
  "singleton_bytes": null,
  "gs_cookie": "0x6fb6a774",
  "seh_scope_656750": "0x6f927cf8",
  "col_cand_1": "0x6f952160",
  "col_cand_2": "0x6f95214c",
  "order_id_656750": "0xd02a6",
  "order_id_635580": "0xd01a0",
  "order_ids_676f60": [
   "0xd015a",
   "0xd0164",
   "0xd0156",
   "0xd0178",
   "0xd0144"
  ],
  "order_id_67eee0": "0xd019d",
  "tag_ahrr": "0x41687272",
  "tag_agld": "0x41676c64",
  "tag_lga": "0x2b61676c",
  "counter_cap": "0x1f4"
 },
 "open24_totals": {
  "bytes": 2449,
  "ins": 849
 },
 "summary_rel": "evidence/summaries/e0335-slot5reg-ev.txt",
 "r607_rel": "evidence/parsers/probe_e0335_ovr340_ev.py"
}
''')

lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("SLOT5REG G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝battle 台账 R621＝R620 节沿留移交③真身「Build/Train 族内未闭 callee 体级」兑现＝转写偏差第四例登记（任务书面面文案系 R105 旧节③「slot5 链各模式注册次序与 [0x6fbb9d8c] 常驻目标注册时机」＝已由 R591 INPUT-EV5「引用即闭＋静态链三层闭合」闭、其沿留由 R592–R600 世系逐项兑现＝零重复取证·按 SLOT5DEEP R593 转写偏差第三例配方按真身取面）")

# ---------- S1 R607 committed PIN live join（9 族体） ----------
A("")
A("== S1 族体 9 件 R607 committed PIN live join ==")
src607 = open(R607_PROBE, encoding="utf-8").read()
m607 = re.search(r"P = json.loads\(r'''(.*?)'''\)", src607, re.S)
check("S1 R607 committed PIN 载入（" + P["r607_rel"] + "）", m607 is not None)
P607 = json.loads(m607.group(1))
check("S1 R607 PIN dll sha join", P607["dll_sha"] == dll_sha)
check("S1 R607 families.build7＝7 体与 PIN fam9 键集 join", set(P607["families"]["build7"]) == set(k for k, v in P["fam9"].items() if v["role"].startswith("Build")))
for vh, pb in sorted(P["fam9"].items(), key=lambda kv: int(kv[0], 16)):
    va = int(vh, 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    seq = [[hex(a), t] for a, _, t in ins]
    r = P607["bodies"].get(vh)
    ok = (r is not None and hex(s) == pb["start"] and hex(e) == pb["end"]
          and e - s == pb["bytes"] and len(ins) == pb["count"] and sha == pb["sha"]
          and note == pb["boundary"] and seq == pb["seq"] and seq == r["seq"])
    check(f"S1 族体 {vh}（{pb['role']}）[{pb['start']},{pb['end']}) {pb['bytes']}B/{pb['count']} ins {pb['boundary']} 全 SEQ＋R607 PIN 双 join", ok)
    A(vh + "（" + pb["role"] + "）＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"][:16] + "… boundary=" + pb["boundary"] + "＝R607 committed PIN live join 零漂移")

# ---------- S2 族体站表 ----------
A("")
A("== S2 族体 call/jmp 站表 ==")
for vh, pb in sorted(P["fam9"].items(), key=lambda kv: int(kv[0], 16)):
    va = int(vh, 16)
    ins, ext, _ = walk(va)
    seq = [[hex(a), t] for a, _, t in ins]
    got_calls = [[a, t] for a, t in seq if t.startswith("call ")]
    got_jumps = [[a, t] for a, t in seq if t.startswith("jmp ")]
    ok = got_calls == pb["calls"] and got_jumps == pb["jumps"]
    check(f"S2 {vh} 站表（call {len(pb['calls'])}＋jmp {len(pb['jumps'])}）", ok)
    for a, t in pb["jumps"]:
        tgt = t.split()[-1]
        inside = int(pb["start"], 16) <= int(tgt, 16) < int(pb["end"], 16)
        if inside:
            check(f"S2 {vh} 体内 jmp 标签 {a}→{tgt}（站内分支标签非 callee）", inside)
        else:
            A("S2 注记 " + vh + " 外部尾跳 " + a + "→" + tgt + "（尾跳靶＝沿留/既档域）")

# ---------- S3 24 空洞体 own-body ----------
A("")
A("== S3 24 空洞体 own-body 全 SEQ（体级新钉） ==")
BOD = {}
for vh, pb in sorted(P["open24"].items(), key=lambda kv: int(kv[0], 16)):
    va = int(vh, 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    seq = [[hex(a), t] for a, _, t in ins]
    ok = (hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"]
          and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"]
          and seq == pb["seq"] and rd(s, 8).hex() == pb["head8"])
    check(f"S3 {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']} 全 SEQ", ok)
    BOD[vh] = seq
tot = P["open24_totals"]
got_tot = [sum(b["bytes"] for b in P["open24"].values()), sum(b["count"] for b in P["open24"].values())]
check(f"S3 24 体合计 {tot['bytes']}B/{tot['ins']} ins", got_tot == [tot["bytes"], tot["ins"]])

# ---------- S4 10 已闭 callee extent live join ----------
A("")
A("== S4 10 已闭 callee extent live join（引用即闭零重证） ==")
for vh, cb in sorted(P["closed10"].items(), key=lambda kv: int(kv[0], 16)):
    va = int(vh, 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    ok = (hex(s) == cb["start"] and hex(e) == cb["end"] and len(ins) == cb["count"]
          and note == cb["boundary"] and sha == cb["sha"])
    check(f"S4 {vh} [{cb['start']},{cb['end']}) {cb['bytes']}B/{cb['count']} ins {cb['boundary']}（{cb['src']}）live join", ok)

# ---------- S5 vtable slot208/209 槽值 join ----------
A("")
A("== S5 类 vtable slot208(+0x340)/slot209(+0x344) 槽值 join（census.rs CensusRow 值零重证） ==")
for cls, row in P["vtrows"].items():
    v = int(row["vt"], 16)
    check(f"S5 {cls} vt {row['vt']} s340={row['s340']} s344={row['s344']}", hex(u32(v + 0x340)) == row["s340"] and hex(u32(v + 0x344)) == row["s344"])

# ---------- S6 二级 callee census＋docs 分区 ----------
A("")
A("== S6 二级 callee census（24 体直调全集）＋docs extent 分区 ==")
got_sec = {}
for vh, seq in BOD.items():
    for a, t in seq:
        if t.startswith("call "):
            tgt = t.split()[-1]
            if re.match(r"^0x[0-9a-f]+$", tgt):
                got_sec.setdefault(tgt, []).append([vh, a])
got_list = sorted(got_sec, key=lambda x: int(x, 16))
check(f"S6 二级直调 callee 恰 {P['sec_census']['n']} distinct", got_list == P["sec_census"]["targets"])
check("S6 站表逐条恒等", {k: sorted(v) for k, v in got_sec.items()} == {k: sorted(v) for k, v in P["sec_census"]["stations"].items()})
import glob
corpus = {}
for pat in ("docs/evidence/*.md", "evidence/summaries/*.txt"):
    for p in glob.glob(ROOT + "/" + pat):
        corpus[p] = open(p, encoding="utf-8", errors="replace").read()
with_ext, no_ext = [], []
for t in got_list:
    pat = re.compile(r"\[0x" + t[2:] + r",\s*0x[0-9a-f]+\)")
    hit = any(pat.search(txt) for txt in corpus.values())
    (with_ext if hit else no_ext).append(t)
check(f"S6 docs extent 分区单调（PIN extent 在档 {len(P['docs_partition']['with_extent'])} 枚 ⊆ 现算 {len(with_ext)} 枚＝落档后只增不减）",
      set(P["docs_partition"]["with_extent"]).issubset(set(with_ext)))
A("二级直调 callee " + str(P["sec_census"]["n"]) + " 枚＝本窗落档前 docs extent 在档 " + str(len(P["docs_partition"]["with_extent"])) + " 枚（引用即闭 join）＋无 extent " + str(len(P["docs_partition"]["no_extent"])) + " 枚（其中 " + str(len(P["docs_partition"]["no_extent"])) + " 枚内 4 枚 0x6f23dac0/0x6f635580/0x6f662960/0x6f66b660 本窗 own-body 闭合·余 27 枚新登记面沿留·域窗按需）")

# ---------- S7 常量/门形断言 ----------
A("")
A("== S7 常量与门形（机读） ==")
C = P["consts"]
check("S7 .rdata [0x6f950d84]＝" + C["f_6f950d84_bytes"] + "（f32 0.0）节 " + C["f_6f950d84_sec"], rd(0x6F950D84, 4).hex() == C["f_6f950d84_bytes"] and C["f_6f950d84_sec"] == ".rdata")
check("S7 [0x6fbb81d4] 未映射（BSS 零槽＝R415 槽常量族既档）", C["bss_6fbb81d4_mapped"] is False and v2o(0x6FBB81D4) is None)
check("S7 'Ahrr' 门站（0x6f41cfd0 push 0x41687272＝BE 读形 Ahrr·0x6f46f440 getter ANbu 族谱 BE 序）", ["0x6f41d037", "push 0x41687272"] in BOD["0x6f41cfd0"])
check("S7 'Agld' 门站（0x6f4c7090 push 0x41676c64＝BE 读形 Agld）", ["0x6f4c70a2", "push 0x41676c64"] in BOD["0x6f4c7090"])
LGA_SITES = {"0x6f4126f0": "0x6f41270e", "0x6f4c7090": "0x6f4c7106", "0x6f67b290": "0x6f67b2ae"}
lga_bodies = [vh for vh, st in LGA_SITES.items() if [st, "cmp dword ptr [eax + 0xc], 0x2b61676c"] in BOD[vh]]
check("S7 'lga+' 门三体（0x6f4126f0/0x6f4c7090/0x6f67b290·内存字节序既档键族 e0213:733 join）", len(lga_bodies) == 3)
twin = BOD["0x6f662900"]
twin2 = BOD["0x6f662960"]
import re as _re
def _norm(seq):
    return [_re.sub(r"0x[0-9a-f]+", "A", t) for _, t in seq]
nt1, nt2 = _norm(twin[:40]), _norm(twin2[:40])
diffs = [i for i in range(40) if nt1[i] != nt2[i]]
check("S7 孪生对同构（地址归一 40 条恒等 diffs=[]）＋返值域行原文对偶（idx34 [ecx+0x60] vs [ecx+0x5c]）", diffs == [] and "[ecx + 0x60]" in twin[34][1] and "[ecx + 0x5c]" in twin2[34][1])
check("S7 孪生对返值域差（[ecx+0x60] vs [ecx+0x5c]）", ["0x6f662950", "mov eax, dword ptr [ecx + 0x60]"] in twin and ["0x6f6629b0", "mov eax, dword ptr [ecx + 0x5c]"] in twin2)
check("S7 孪生对桶寻址（[0x6fbec494] 门＋[0x6fbec48c] 基＋edx=eax+eax*2·12B stride＝e0340EV2 ③ join）", ["0x6f662913", "mov eax, dword ptr [0x6fbec494]"] in twin and ["0x6f66291d", "mov ecx, dword ptr [0x6fbec48c]"] in twin and ["0x6f662925", "lea edx, [eax + eax*2]"] in twin)
check("S7 668890 单例站（esi=[0x6fbe4238]·e0340:333 join）", ["0x6f668891", "mov esi, dword ptr [0x6fbe4238]"] in BOD["0x6f668890"])
check("S7 668890 vt slot59 站（call [eax+0xec]·e0213:653 join）", ["0x6f6688a1", "call dword ptr [eax + 0xec]"] in BOD["0x6f668890"])
check("S7 668890 归属取器站（call 0x6f1c3330）", ["0x6f6688aa", "call 0x6f1c3330"] in BOD["0x6f668890"])
check("S7 656750 SEH/GS（scope " + C["seh_scope_656750"] + "＋cookie " + C["gs_cookie"] + "＝e0278 既档 cookie join）", ["0x6f656755", "push 0x6f927cf8"] in BOD["0x6f656750"] and ["0x6f656767", "mov eax, dword ptr [0x6fb6a774]"] in BOD["0x6f656750"])
check("S7 656750 COL 候选帧双站（0x6f952160/0x6f95214c·归属沿留）＋id 0xd02a6", ["0x6f6567d3", "mov dword ptr [ebp - 0x1c], 0x6f952160"] in BOD["0x6f656750"] and ["0x6f656806", "mov dword ptr [ebp - 0x1c], 0x6f95214c"] in BOD["0x6f656750"] and ["0x6f6567da", "mov dword ptr [ebp - 0x14], 0xd02a6"] in BOD["0x6f656750"])
check("S7 635580 双站 id 0xd01a0＋vt slot2 走查形", ["0x6f63558a", "push 0xd01a0"] in BOD["0x6f635580"] and ["0x6f635593", "push 0xd01a0"] in BOD["0x6f635580"] and ["0x6f635598", "call dword ptr [eax + 8]"] in BOD["0x6f635580"])
ids676 = BOD["0x6f676f60"]
for oid, site in (("0xd015a", "0x6f676f94"), ("0xd0164", "0x6f676fa0"), ("0xd0156", "0x6f676fb8"), ("0xd0178", "0x6f676fc4"), ("0xd0144", "0x6f676fd0")):
    check(f"S7 676f60 订单 id {oid} 站 {site}→0x6f6747f0", [site, "push " + oid] in ids676)
check("S7 67eee0 门形（ucomiss×2＋lahf＋test ah,0x44＋jnp 双站）", ["0x6f67ef09", "ucomiss xmm1, dword ptr [0x6fbb81d4]"] in BOD["0x6f67eee0"] and ["0x6f67ef1b", "ucomiss xmm0, dword ptr [0x6f950d84]"] in BOD["0x6f67eee0"] and ["0x6f67ef28", "divss xmm0, xmm1"] in BOD["0x6f67eee0"])
check("S7 67eee0 id 0xd019d 站→0x6f043700", ["0x6f67eefa", "push 0xd019d"] in BOD["0x6f67eee0"])
check("S7 674540 计数上限门（[esi+0x1b4]>0x1f4）＋位门（[esi+0x5c]&0x100）", ["0x6f674553", "cmp dword ptr [esi + 0x1b4], 0x1f4"] in BOD["0x6f674540"] and ["0x6f674546", "test dword ptr [esi + 0x5c], 0x100"] in BOD["0x6f674540"])
check("S7 3e4860 尾跳站（jmp 0x6f358950）＋host 槽（[esi+0x30]）", ["0x6f3e487d", "jmp 0x6f358950"] in BOD["0x6f3e4860"] and ["0x6f3e486c", "mov eax, dword ptr [esi + 0x30]"] in BOD["0x6f3e4860"])
check("S7 3fb400 复位域站（[ecx+0xc8]/[ecx+0xc4]＝−1）与 4126f0 装载域对偶（[esi+0xc4]/[esi+0xc8]）", ["0x6f3fb400", "mov dword ptr [ecx + 0xc8], 0xffffffff"] in BOD["0x6f3fb400"] and ["0x6f41271f", "mov dword ptr [esi + 0xc4], eax"] in BOD["0x6f4126f0"])
check("S7 镜像对（46e110 inc [esi+0xe8] bit3 or 8／471590 dec＋and ~8）", ["0x6f46e116", "inc dword ptr [esi + 0xe8]"] in BOD["0x6f46e110"] and ["0x6f46e125", "or dword ptr [esi + 0x20], 8"] in BOD["0x6f46e110"] and ["0x6f471596", "dec dword ptr [esi + 0xe8]"] in BOD["0x6f471590"] and ["0x6f4715a5", "and dword ptr [esi + 0x20], 0xfffffff7"] in BOD["0x6f471590"])
check("S7 5027d0 三连（0x6f662960→neg 门→0x6f23dac0）", ["0x6f5027d6", "call 0x6f662960"] in BOD["0x6f5027d0"] and ["0x6f5027e1", "neg eax"] in BOD["0x6f5027d0"] and ["0x6f5027e7", "call 0x6f23dac0"] in BOD["0x6f5027d0"])
check("S7 66b660 递增垫（inc [ecx+0x198]→jmp 0x6f676620）", ["0x6f66b660", "inc dword ptr [ecx + 0x198]"] in BOD["0x6f66b660"] and ["0x6f66b666", "jmp 0x6f676620"] in BOD["0x6f66b660"])
w92 = P["fam9"]["0x6f4e92d0"]["seq"]
check("S7 4e92d0 wrapper 中段三 callee 站（0x6f668890/0x6f5027d0/0x6f635580）真字节 join", ["0x6f4e9310", "call 0x6f668890"] in w92 and ["0x6f4e9318", "call 0x6f5027d0"] in w92 and ["0x6f4e9322", "call 0x6f635580"] in w92)
check("S7 4e92d0 wrapper 尾段既档站 join（call 0x6f67b290／尾跳 0x6f65c480＝R608 面四既档）", ["0x6f4e9346", "call 0x6f67b290"] in w92 and ["0x6f4e934f", "jmp 0x6f65c480"] in w92)

# ---------- summary ----------

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("族面闭环＝Build 族 7 体（census families.build7·vtable slot208/209 槽值 9 类零重证 join）＋Sacrifice 两 wrapper（0x6f4ff8e0 单调 wrapper 直调恰 1=0x6f5871d0＝census join；0x6f4e92d0 尾段 0x6f568130＋尾跳 0x6f65c480＝R608 既档）＝族内 callee 全集 45 站靶＝体内 jmp 标签 7＋族内内链 0x6f5269d0（69 长体既档）＋四大体 0x6f568130/0x6f5871d0（R620② 沿留承原样）＋R608 已闭 0x6f65c480＋外部 callee 34 枚")
A("外部 callee 34 枚闭面谱＝extent 在档 10 枚（引用即闭 live join：0x6f037350 110B/47 双域句柄表解析〔e0278/e0318〕／0x6f038ae0 49B/18 FN_DEFAULT_UNIT_FETCH〔e0278·crates ability_button 单源〕／0x6f039860 15B/5 观察计数〔e0318〕／0x6f039900 37B/14〔e0318〕／0x6f03b720 40B/13 发射对域〔e0278/e0313〕／0x6f044150 27B/11 agile 解析原语〔e0313/e0318〕／0x6f1c3330 14B/6 FN_SLOT_RECORD_ACCESSOR〔e0278〕／0x6f46f440 300B/108 4CC getter〔closure〕／0x6f662bf0 197B/71 发射对域〔closure〕／0x6f67e640 252B/87 发射对域〔closure〕）＋空洞 24 枚（本窗 own-body 体级全 SEQ 新钉 " + str(P["open24_totals"]["bytes"]) + "B/" + str(P["open24_totals"]["ins"]) + " ins）")
A("模板族三例＝'lga+' 解析装载（0x6f037350 解析→imm32 0x2b61676c 门→[+0x14]/[+0x18] 双域装载）：0x6f4126f0→[esi+0xc4/c8]（与 0x6f3fb400 复位侧 -1 双域对偶＋slot47(1) 虚调）／0x6f4c7090→[esi+0x84/88]（前置 'Agld' 0x41676c64 BE 读形 getter＋0x6f5dbbb0/0x6f4d0770/0x6f635580 编排＋尾 0x6f6338e0(记录,-1,-1)）／0x6f67b290→[esi+0x250/254]（R608 面四站级既档真字节闭合）＝同模板三域差实例")
A("值取-峰值族＝0x6f662900/0x6f662960 同构孪生对（89B/40 逐位同形唯返值 [ecx+0x60]/[ecx+0x5c] 差·12B stride hash 桶寻址 [0x6fbec48c]+([0x6fbec494]&0x6f17a710 hash)*0xc＝e0340EV2 ③伪码→真字节 join 完全闭合·E-0247 勘误注记二 label 候选域词承档）→0x6f5027d0（值取→[ebp+0x10] 零旗 neg→0x6f23dac0）→0x6f23dac0（[this+0x90] 观察计数增量写回（0x6f039860/0x6f039900 既档对）＋[this+0x24c] 峰值域单调 max 更新＝e0340:643 FUN_6f40a980 record delta 形同族·对象身份域词 UNPROVEN 沿留）")
A("编排族＝0x6f549670 能力终止/释放编排（host 双域出参→0x6f03b720 发射对→vt slot96 大参批→bit30/bit2 双分支清理→0x6f673b30 任务栈弹出〔e0278 E1 既档〕→0x6f6607d0〔e0335 tailjump 既档〕）／0x6f41cfd0 fastcall 值取双读（0x6f6525d0/0x6f6525f0）＋门域 setne＋'Ahrr' 0x41687272 BE getter→0x6f3daaa0／0x6f470da0 门域 walk 链遍历＋per-节点双 vt 门（slot120/121）＋旗选 slot47/48 虚调／0x6f674540 双键表 [+0x19c]/[+0x1a8] 插入＋计数 [esi+0x1b4] 上限 0x1f4 门＋从属域 walk→0x6f65d4b0 尾调（e0335:207「E8 调用站恰 14」census 既档 join）")
A("镜像/垫件族＝0x6f46e110/0x6f471590 递增/递减镜像对（[esi+0xe8] 计数门＋[esi+0x20] bit3 or 8/and ~8＋0x6f6338e0/0x6f633980 变体＋0x6f676600 REFRESH_ARM thunk〔WSIM-W17 既档〕+0x6f676610(1) 刷新对）／0x6f66b660 递增垫（inc [ecx+0x198]→jmp 0x6f676620 共享尾）／0x6f668890 单例守卫→vt slot59→0x6f1c3330 归属取器三层 own-body 新钉（站级 e0213:653/e0340:333 既档 join·extent 本窗首钉）")
A("死亡分发域＝0x6f676f60 own-body 真字节闭合（e0264:283 权威面＋Ghidra 伪码 job g 既档·extent/SEQ PIN 本窗补钉）＝类名首字符 'A'-'Z' 域门＋[esi+0x5c] bit30 门→0x6f6773b0＋状态清理（0x6f655ee0/0x6f66b660）＋订单 id 五站 0x6747f0 {0xd015a 条件/0xd0164 无条件/0xd0156 双条件/0xd0178 无条件/0xd0144 无条件}＋0x675070(0)＋0x6607d0＝0x67eee0（0xd019d 事件→双 float ==0.0f 早退门〔[0x6fbb81d4] BSS 零槽 R415 既档＋[0x6f950d84] .rdata 0.0f 本窗机读〕→divss 商→0x6f6a0ad0→(·,7) 0x6f18ed50→[edi+0x280]|=0x40）＝0x6f635580 值门双通道记录投递（id 0xd01a0 双站·零臂 0x6f056e00〔e0278 既档〕/非零臂 vt slot2）／0x6f656750 SEH walk 链双 COL 候选（0x6f952160/0x6f95214c·归属沿留）键控注册＋订单 id 0xd02a6＋门域快照搬移＋节点双域 -1 复位")
A("Sacrifice→Train 链承接口＝0x6f4e92d0 wrapper 中段三 callee（0x6f668890 归属取器/0x6f5027d0 峰值 delta/0x6f635580 记录投递）本窗 own-body 闭合后 wrapper 全 callee 谱闭（R608 面四站级叙事的真字节承底）＝四大体 0x6f568130/0x6f5871d0 逐句＝R620② 沿留承原样")
A("")
A("== 沿留移交（R622 起·按需域窗） ==")
A("①二级 callee 本窗落档前无 extent 新登记面＝31 枚中减本窗已闭 4 枚（0x6f23dac0/0x6f635580/0x6f662960/0x6f66b660）＝余 27 枚（0x6f18ed50/0x6f206680/0x6f20b240/0x6f21d400/0x6f242920/0x6f3daaa0/0x6f46f180/0x6f4d0770/0x6f5dbbb0/0x6f6338e0/0x6f633980/0x6f64c440/0x6f650cb0/0x6f6525d0/0x6f6525f0/0x6f655ee0/0x6f65ae90/0x6f65d4b0/0x6f66a830/0x6f6747f0/0x6f675070/0x6f676610/0x6f6773b0/0x6f6776c0/0x6f67b410/0x6f67eea0/0x6f6a0ad0）＋尾跳靶 0x6f358950/0x6f676620＝域窗按需·登记不展开②四大体 0x6f568130/0x6f5871d0/0x6f3e0540/0x6f408360 逐句＝R620② 承原样③88 新登记 callee own-body 余量＝R620① 承原样④[+0x24c] 峰值域对象身份/0x6f952160·0x6f95214c COL 归属/'Ahrr'·'Agld' 业务名＝域词窗沿留⑤R607④⑤＋R601 沿留④⑤⑥承原样＝**R620 节沿留移交③「Build/Train 族内未闭 callee 体级」就此闭合（34 枚外部 callee 闭面谱定谳＋24 枚 own-body 全 SEQ " + str(P["open24_totals"]["bytes"]) + "B/" + str(P["open24_totals"]["ins"]) + " ins＋10 枚 extent live join 落档不落码）**")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_slot5reg_ev.py（builder gen_probe.py 自 Game.dll 机械读数注入·工作件 .local/battle-slot5reg-ev-r621/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"SLOT5REG" not in _old:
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
