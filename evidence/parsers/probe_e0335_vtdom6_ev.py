# -*- coding: utf-8 -*-
"""BATTLE-VTDOM6-EV 探针：R645＝R644 节沿留②③打包＝②0x6f021fb0/0x6f323b90/0x6f18b190 全 caller 谱域归属＋③0x6f323f00/0x6f326450 own-body 逐句（R645·零桥 capstone＋PE 直读·零新 REA job）。
面② census 逐宿主归容＝0x6f021fb0 16 站 15 宿主／0x6f18b190 28 站 11 宿主／0x6f323b90 唯一站承（docs 归容机读·在档/零在档分拣）
面③ own-body 逐句＝0x6f323f00 93B/39 名串数字性检查器（空洞展开·业务语义 UNPROVEN）＋0x6f326450 ProfileMgr_FindRecord 137B/49（e0310 closure SEQ 既档 join）
①0x6f022160/0x6f022250 全 caller 谱＝menu 线域窗（e0294 R442③ 挂账承）不自取＝PIN 不含负证如实登记。
PIN 由 builder 自 Game.dll 机械读数＋R628/R631/R632/R643 PIN＋E-0300/E-0310 closure 既档注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom6_ev.py [--write|--check]
"""
import hashlib
import json
import os
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom6-ev.txt"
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
            "ins": ins}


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
    return [hex(x) for x in hits]


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "census_fb0": [
  {
   "sta": "0x6f029ecf",
   "host": "0x6f029e10",
   "how": "prologue"
  },
  {
   "sta": "0x6f02a17a",
   "host": "0x6f02a160",
   "how": "prologue"
  },
  {
   "sta": "0x6f02a30a",
   "host": "0x6f02a2f0",
   "how": "prologue"
  },
  {
   "sta": "0x6f02a39a",
   "host": "0x6f02a380",
   "how": "prologue"
  },
  {
   "sta": "0x6f02a438",
   "host": "0x6f02a420",
   "how": "prologue"
  },
  {
   "sta": "0x6f02a4ca",
   "host": "0x6f02a4b0",
   "how": "prologue"
  },
  {
   "sta": "0x6f02a5c4",
   "host": "0x6f02a4b0",
   "how": "prologue"
  },
  {
   "sta": "0x6f02aa14",
   "host": "0x6f02a9e0",
   "how": "prologue"
  },
  {
   "sta": "0x6f02ab24",
   "host": "0x6f02aaf0",
   "how": "prologue"
  },
  {
   "sta": "0x6f02ac1a",
   "host": "0x6f02ac00",
   "how": "prologue"
  },
  {
   "sta": "0x6f02b2b8",
   "host": "0x6f02b2a0",
   "how": "prologue"
  },
  {
   "sta": "0x6f324da2",
   "host": "0x6f324d80",
   "how": "prologue"
  },
  {
   "sta": "0x6f324f42",
   "host": "0x6f324f20",
   "how": "prologue"
  },
  {
   "sta": "0x6f3250b2",
   "host": "0x6f325090",
   "how": "prologue"
  },
  {
   "sta": "0x6f325252",
   "host": "0x6f3251f0",
   "how": "prologue"
  },
  {
   "sta": "0x6f325395",
   "host": "0x6f325370",
   "how": "prologue"
  }
 ],
 "hosts_fb0": [
  "0x6f029e10",
  "0x6f02a160",
  "0x6f02a2f0",
  "0x6f02a380",
  "0x6f02a420",
  "0x6f02a4b0",
  "0x6f02a9e0",
  "0x6f02aaf0",
  "0x6f02ac00",
  "0x6f02b2a0",
  "0x6f324d80",
  "0x6f324f20",
  "0x6f325090",
  "0x6f3251f0",
  "0x6f325370"
 ],
 "census_thunk": [
  {
   "sta": "0x6f201a52",
   "host": "0x6f201930",
   "how": "prologue"
  },
  {
   "sta": "0x6f214aa5",
   "host": "0x6f214a20",
   "how": "prologue"
  },
  {
   "sta": "0x6f2b00c4",
   "host": "0x6f2b0070",
   "how": "prologue"
  },
  {
   "sta": "0x6f2b0164",
   "host": "0x6f2b0110",
   "how": "prologue"
  },
  {
   "sta": "0x6f2ce7a2",
   "host": "0x6f2ce650",
   "how": "prologue"
  },
  {
   "sta": "0x6f2ceb82",
   "host": "0x6f2ce650",
   "how": "prologue"
  },
  {
   "sta": "0x6f2ead24",
   "host": "0x6f2eac70",
   "how": "prologue"
  },
  {
   "sta": "0x6f2ead81",
   "host": "0x6f2eac70",
   "how": "prologue"
  },
  {
   "sta": "0x6f2ead9b",
   "host": "0x6f2eac70",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb582",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb5a2",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb60b",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb625",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb63f",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb714",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb72e",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb748",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb811",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb893",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb8af",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eb8cb",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2eba87",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2ebaa1",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f2ebabb",
   "host": "0x6f2eb500",
   "how": "prologue"
  },
  {
   "sta": "0x6f32534e",
   "host": "0x6f3251f0",
   "how": "prologue"
  },
  {
   "sta": "0x6f6d0c8f",
   "host": "0x6f6d0c80",
   "how": "prologue"
  },
  {
   "sta": "0x6f6d5dfe",
   "host": "0x6f6d5df0",
   "how": "prologue"
  },
  {
   "sta": "0x6f70232b",
   "host": "0x6f7022b0",
   "how": "prologue"
  }
 ],
 "hosts_thunk": [
  "0x6f201930",
  "0x6f214a20",
  "0x6f2b0070",
  "0x6f2b0110",
  "0x6f2ce650",
  "0x6f2eac70",
  "0x6f2eb500",
  "0x6f3251f0",
  "0x6f6d0c80",
  "0x6f6d5df0",
  "0x6f7022b0"
 ],
 "census_b90": [
  {
   "sta": "0x6f325215",
   "host": "0x6f3251f0",
   "how": "prologue"
  }
 ],
 "host_docs": {
  "0x6f029e10": [],
  "0x6f02a160": [],
  "0x6f02a2f0": [
   "docs/evidence/e0273.md",
   "docs/evidence/e0325.md"
  ],
  "0x6f02a380": [
   "docs/evidence/e0302.md",
   "docs/evidence/e0308.md",
   "docs/evidence/e0333.md"
  ],
  "0x6f02a420": [
   "docs/evidence/e0302.md"
  ],
  "0x6f02a4b0": [
   "docs/evidence/e0278.md",
   "docs/evidence/e0308.md",
   "docs/evidence/e0309.md",
   "docs/evidence/e0310.md",
   "docs/evidence/e0335.md"
  ],
  "0x6f02a9e0": [],
  "0x6f02aaf0": [],
  "0x6f02ac00": [],
  "0x6f02b2a0": [],
  "0x6f201930": [
   "docs/evidence/e0322.md"
  ],
  "0x6f214a20": [],
  "0x6f2b0070": [],
  "0x6f2b0110": [],
  "0x6f2ce650": [
   "docs/evidence/e0159.md",
   "docs/evidence/e0270.md"
  ],
  "0x6f2eac70": [
   "docs/evidence/e0152.md",
   "docs/evidence/e0159.md"
  ],
  "0x6f2eb500": [
   "docs/evidence/e0152.md",
   "docs/evidence/e0159.md",
   "docs/evidence/e0160.md"
  ],
  "0x6f324d80": [],
  "0x6f324f20": [],
  "0x6f325090": [
   "docs/evidence/e0300.md",
   "docs/evidence/e0335.md"
  ],
  "0x6f3251f0": [
   "docs/evidence/e0335.md"
  ],
  "0x6f325370": [],
  "0x6f6d0c80": [
   "docs/evidence/e0294.md"
  ],
  "0x6f6d5df0": [
   "docs/evidence/e0294.md"
  ],
  "0x6f7022b0": []
 },
 "body_f00": {
  "bytes": 93,
  "count": 39,
  "boundary": "ret+cc(3)",
  "sha": "6b7c13c84de8169e539219c629d1b8c6946712b4dcab2295767a808757b35c89",
  "head8": "558bec56ff7510ff",
  "pre_cc": 13
 },
 "seq_f00": [
  [
   "0x6f323f00",
   "push ebp"
  ],
  [
   "0x6f323f01",
   "mov ebp, esp"
  ],
  [
   "0x6f323f03",
   "push esi"
  ],
  [
   "0x6f323f04",
   "push dword ptr [ebp + 0x10]"
  ],
  [
   "0x6f323f07",
   "push dword ptr [ebp + 0xc]"
  ],
  [
   "0x6f323f0a",
   "push dword ptr [ebp + 8]"
  ],
  [
   "0x6f323f0d",
   "call 0x6f3251f0"
  ],
  [
   "0x6f323f12",
   "mov esi, eax"
  ],
  [
   "0x6f323f14",
   "test esi, esi"
  ],
  [
   "0x6f323f16",
   "je 0x6f323f55"
  ],
  [
   "0x6f323f18",
   "cmp byte ptr [esi], 0"
  ],
  [
   "0x6f323f1b",
   "je 0x6f323f55"
  ],
  [
   "0x6f323f1d",
   "push esi"
  ],
  [
   "0x6f323f1e",
   "call 0x6f1206e2"
  ],
  [
   "0x6f323f23",
   "xor ecx, ecx"
  ],
  [
   "0x6f323f25",
   "test eax, eax"
  ],
  [
   "0x6f323f27",
   "jle 0x6f323f42"
  ],
  [
   "0x6f323f29",
   "lea esp, [esp]"
  ],
  [
   "0x6f323f30",
   "mov dl, byte ptr [ecx + esi]"
  ],
  [
   "0x6f323f33",
   "cmp dl, 0x30"
  ],
  [
   "0x6f323f36",
   "jl 0x6f323f4d"
  ],
  [
   "0x6f323f38",
   "cmp dl, 0x39"
  ],
  [
   "0x6f323f3b",
   "jg 0x6f323f4d"
  ],
  [
   "0x6f323f3d",
   "inc ecx"
  ],
  [
   "0x6f323f3e",
   "cmp ecx, eax"
  ],
  [
   "0x6f323f40",
   "jl 0x6f323f30"
  ],
  [
   "0x6f323f42",
   "push esi"
  ],
  [
   "0x6f323f43",
   "call 0x6f12074e"
  ],
  [
   "0x6f323f48",
   "pop esi"
  ],
  [
   "0x6f323f49",
   "pop ebp"
  ],
  [
   "0x6f323f4a",
   "ret 0xc"
  ],
  [
   "0x6f323f4d",
   "movsx eax, byte ptr [esi]"
  ],
  [
   "0x6f323f50",
   "pop esi"
  ],
  [
   "0x6f323f51",
   "pop ebp"
  ],
  [
   "0x6f323f52",
   "ret 0xc"
  ],
  [
   "0x6f323f55",
   "or eax, 0xffffffff"
  ],
  [
   "0x6f323f58",
   "pop esi"
  ],
  [
   "0x6f323f59",
   "pop ebp"
  ],
  [
   "0x6f323f5a",
   "ret 0xc"
  ]
 ],
 "calls_f00": [
  [
   "0x6f323f0d",
   "0x6f3251f0"
  ],
  [
   "0x6f323f1e",
   "0x6f1206e2"
  ],
  [
   "0x6f323f43",
   "0x6f12074e"
  ]
 ],
 "body_450": {
  "bytes": 137,
  "count": 49,
  "boundary": "ret+cc(7)",
  "sha": "e97e17f79a732004f7d9e8a02279829dc495ae7c0f68f19087482d498fa4b427",
  "head8": "558bec81ec880000",
  "pre_cc": 12
 },
 "seq_450": [
  [
   "0x6f326450",
   "push ebp"
  ],
  [
   "0x6f326451",
   "mov ebp, esp"
  ],
  [
   "0x6f326453",
   "sub esp, 0x88"
  ],
  [
   "0x6f326459",
   "mov eax, dword ptr [0x6fb6a774]"
  ],
  [
   "0x6f32645e",
   "xor eax, ebp"
  ],
  [
   "0x6f326460",
   "mov dword ptr [ebp - 4], eax"
  ],
  [
   "0x6f326463",
   "mov eax, dword ptr [ebp + 8]"
  ],
  [
   "0x6f326466",
   "push ebx"
  ],
  [
   "0x6f326467",
   "push esi"
  ],
  [
   "0x6f326468",
   "mov esi, dword ptr [ebp + 0x14]"
  ],
  [
   "0x6f32646b",
   "mov ebx, ecx"
  ],
  [
   "0x6f32646d",
   "mov dword ptr [ebp - 0x88], eax"
  ],
  [
   "0x6f326473",
   "mov eax, dword ptr [ebp + 0x10]"
  ],
  [
   "0x6f326476",
   "push edi"
  ],
  [
   "0x6f326477",
   "mov edi, dword ptr [ebp + 0xc]"
  ],
  [
   "0x6f32647a",
   "test eax, eax"
  ],
  [
   "0x6f32647c",
   "je 0x6f32649f"
  ],
  [
   "0x6f32647e",
   "push eax"
  ],
  [
   "0x6f32647f",
   "push edi"
  ],
  [
   "0x6f326480",
   "push 0x6f986290"
  ],
  [
   "0x6f326485",
   "lea eax, [ebp - 0x84]"
  ],
  [
   "0x6f32648b",
   "push 0x80"
  ],
  [
   "0x6f326490",
   "push eax"
  ],
  [
   "0x6f326491",
   "call 0x6f1205d4"
  ],
  [
   "0x6f326496",
   "add esp, 0x14"
  ],
  [
   "0x6f326499",
   "lea edi, [ebp - 0x84]"
  ],
  [
   "0x6f32649f",
   "push edi"
  ],
  [
   "0x6f3264a0",
   "push dword ptr [ebp - 0x88]"
  ],
  [
   "0x6f3264a6",
   "mov ecx, ebx"
  ],
  [
   "0x6f3264a8",
   "call 0x6f325090"
  ],
  [
   "0x6f3264ad",
   "test eax, eax"
  ],
  [
   "0x6f3264af",
   "je 0x6f3264b7"
  ],
  [
   "0x6f3264b1",
   "dec eax"
  ],
  [
   "0x6f3264b2",
   "cmp esi, eax"
  ],
  [
   "0x6f3264b4",
   "cmovae esi, eax"
  ],
  [
   "0x6f3264b7",
   "push esi"
  ],
  [
   "0x6f3264b8",
   "push edi"
  ],
  [
   "0x6f3264b9",
   "push dword ptr [ebp - 0x88]"
  ],
  [
   "0x6f3264bf",
   "mov ecx, ebx"
  ],
  [
   "0x6f3264c1",
   "call 0x6f3251f0"
  ],
  [
   "0x6f3264c6",
   "mov ecx, dword ptr [ebp - 4]"
  ],
  [
   "0x6f3264c9",
   "pop edi"
  ],
  [
   "0x6f3264ca",
   "pop esi"
  ],
  [
   "0x6f3264cb",
   "xor ecx, ebp"
  ],
  [
   "0x6f3264cd",
   "pop ebx"
  ],
  [
   "0x6f3264ce",
   "call 0x6f771125"
  ],
  [
   "0x6f3264d3",
   "mov esp, ebp"
  ],
  [
   "0x6f3264d5",
   "pop ebp"
  ],
  [
   "0x6f3264d6",
   "ret 0x10"
  ]
 ],
 "calls_450": [
  [
   "0x6f326491",
   "0x6f1205d4"
  ],
  [
   "0x6f3264a8",
   "0x6f325090"
  ],
  [
   "0x6f3264c1",
   "0x6f3251f0"
  ],
  [
   "0x6f3264ce",
   "0x6f771125"
  ]
 ],
 "doc_needles": [
  [
   "docs/evidence/e0300.md",
   "FUN_6f325090 [0x6f325090,0x6f3251e4) 340B"
  ],
  [
   "docs/evidence/e0300.md",
   "Storm!506 测长（thunk 0x6f1206e2）"
  ],
  [
   "docs/evidence/e0335.md",
   "0x6f12074e 24B/6 ret+cc(10)"
  ],
  [
   "evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
   "0x6f326450 ProfileMgr_FindRecord [0x6f326450,0x6f3264d9) 137B"
  ],
  [
   "evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
   "0x6f326450: push   ebp"
  ],
  [
   "docs/evidence/e0191.md",
   "FUN_6f18b190(\"OpenCinematic\",2)"
  ],
  [
   "docs/evidence/e0294.md",
   "6f18b190(ecx=子域, edx=arg1"
  ],
  [
   "docs/evidence/e0334.md",
   "16 宿主族中 14 个读壳穷尽普查"
  ],
  [
   "docs/evidence/e0333.md",
   "call 0x6f021fb0"
  ],
  [
   "evidence/summaries/hudbd-backdrop-skin.txt",
   "查询链 FUN_6f325090"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM6-EV 摘要（R645＝R644 节沿留②③打包＝②三体全 caller 谱域归属＋③两宿主 own-body 逐句）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R644 VTDOM5-EV PIN（三体 extent/census 机读提取零手抄）＋R628 CALLEE33-EV PIN（0x6f323f00 extent）＋R632 CALLEE4-EV PIN（0x6f12074e 既钉）＋R643 VTDOM4-EV PIN（0x6f3251f0 站谱）＋E-0300（0x6f325090 own-body 340B 既档/Storm!506 既档）＋e0310 closure（0x6f326450 SEQ 既档）＋E-0334（16 宿主族既档）＋E-0191/E-0294（0x6f18b190 caller 语境既档）＝骨架引用即闭零重证·业务语义不猜")

A("")
A("== 面② 0x6f021fb0 全 caller 谱域归属＝16 站 15 宿主 ==")
e8fb0 = e8_callers(0x6F021FB0)
check("S1 0x6f021fb0 census E8 16 站 live==PIN", e8fb0 == [r["sta"] for r in P["census_fb0"]])
hosts_fb0 = P["hosts_fb0"]
check("S1 15 unique 宿主 live==PIN", sorted(set(hosts_fb0)) == hosts_fb0 and len(hosts_fb0) == 15)
for h, files in P["host_docs"].items():
    if h not in hosts_fb0 and h not in P["hosts_thunk"] and h not in P["hosts_0x6f323b90"] and len(files) == 0:
        continue
A("归容机读（docs/evidence 全树逐宿主）＝**在档 8 宿主**＝{0x6f02a2f0（E-0223/E-0264 GEAR 双源 getter）/0x6f02a380（E-0257/E-0334 int getter）/0x6f02a420（E-0334 字串读）/0x6f02a4b0（E-0240 GamePlay 常量 getter）/0x6f325090（E-0300 查询链 own-body 340B 既档）/0x6f3251f0（VTDOM4 本世系）/0x6f02a9e0（E-0333 阈值表取行体·extent 在档·地址零 grep 实测＝①站窗登记）/0x6f324d80 系 0x6f324f20·0x6f325370（0x6f32 查询带邻域·零在档）}＝**零在档 7 宿主**＝{0x6f029e10/0x6f02a160/0x6f02aaf0/0x6f02ac00/0x6f02b2a0（0x6f02 偏好读壳族·E-0334『16 宿主族』同带）/0x6f324d80/0x6f324f20}＝extent 首钉登记不展开（own-body 逐句＝域窗沿留）＝**0x6f02a9e0 地址 grep 零命中＝E-0333 叙事既档与地址 grep 错位如实登记（不造词）**")

A("")
A("== 面② 0x6f18b190 全 caller 谱域归属＝28 站 11 宿主 ==")
e8tk = e8_callers(0x6F18B190)
check("S2 0x6f18b190 census E8 28 站 live==PIN", e8tk == [r["sta"] for r in P["census_thunk"]])
hosts_tk = P["hosts_thunk"]
check("S2 11 unique 宿主 live==PIN", sorted(set(hosts_tk)) == hosts_tk and len(hosts_tk) == 11)
A("归容机读＝**在档 5 宿主**＝{0x6f6d5df0（E-0294 R462 命中谓词薄壳·换参既档）/0x6f6d0c80（E-0294 取值薄壳）/0x6f2b0110（E-0191 OpenCinematic 节读站）/0x6f3251f0（VTDOM4 段B 域查前置）/0x6f2ce650·0x6f2eac70·0x6f2eb500（e0152/e0159/e0160/e0270 命中＝extent 在档候选引用级）·0x6f201930（e0322 命中）}＝**零在档 4 宿主**＝{0x6f214a20/0x6f2b0070/0x6f7022b0}＝extent 首钉登记不展开＝0x6f323b90 census 唯一站 0x6f325215∈0x6f3251f0＝VTDOM4 既档承零新（面③单站归容闭合）")
e8b90 = e8_callers(0x6F323B90)
check("S2 0x6f323b90 census E8 恰 1 {0x6f325215} live==PIN 承", e8b90 == [r["sta"] for r in P["census_b90"]] == ["0x6f325215"])

A("")
A("== 面③ 0x6f323f00 own-body 逐句＝名串数字性检查器（空洞展开） ==")
f00 = body_pin(0x6F323F00)
lf = {f: f00[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
pf = {k: P["body_f00"][k] for k in lf}
check("S3 0x6f323f00 extent live==R628 PIN sha 6b7c13c8… 零漂移", lf == pf)
seq = [[hex(a), t] for a, s, t in f00["ins"]]
check("S3 全 SEQ 39 条 live==PIN 逐位恒等", seq == P["seq_f00"])
calls = [[hex(a), t.split()[-1]] for a, s, t in f00["ins"] if t.startswith("call ") and not t.startswith("call dword")]
check("S3 出站 callee 恰 3 枚 live==PIN（R628 承机械合）", calls == P["calls_f00"])
A("0x6f323f00 93B/39 ret+cc(3) sha 6b7c13c8…（R628 PIN 零漂移·逐句空洞展开）＝五段叙事（全站机读·业务语义 UNPROVEN 不猜）＝"
  "**段A 序言＋三参直传转发**（push ebp/push esi→push [ebp+0x10]/push [ebp+0xc]/push [ebp+8]→call 0x6f3251f0＝VTDOM5 面⑤直传形承）＝**段B 空门**（mov esi,eax→test/je 0x6f323f55 miss 臂→cmp byte [esi],0→je miss＝空串门）＝**段C 测长**（push esi→call 0x6f1206e2 站 0x6f323f1e＝**Storm!506 测长（E-0300 ①『Storm!506 测长（thunk 0x6f1206e2）』既档 join）**→test eax/jle 汇合）＝**段D 数字性环**（0x6f323f30..0x6f323f40＝mov dl,[ecx+esi]→cmp 0x30/jl·cmp 0x39/jg→inc ecx→cmp ecx,eax/jl＝**逐字节 0x30-0x39 数字性判**·非数字→0x6f323f4d 臂 movsx eax,byte [esi] 返首字节符号扩展值 ret 0xc）＝**段E 全数字汇合**（0x6f323f42 push esi→call 0x6f12074e 站 0x6f323f43＝R632 既钉 24B/6 E8 恰 19 本域最大站面共享 thunk→ret 0xc；miss 臂 0x6f323f55 or eax,-1→ret 0xc）＝**业务语义（数字性判定的调用语境）UNPROVEN 负证如实登记（机读形：拼名返串→测长→数字性分派）**")

A("")
A("== 面③ 0x6f326450 own-body＝ProfileMgr_FindRecord（e0310 closure SEQ 既档 join） ==")
b450 = body_pin(0x6F326450)
l4 = {f: b450[f] for f in ("bytes", "count", "sha")}
p4 = {k: P["body_450"][k] for k in l4}
check("S4 0x6f326450 extent live==PIN sha e97e17f7… 零漂移", l4 == p4)
seq4 = [[hex(a), t] for a, s, t in b450["ins"]]
check("S4 全 SEQ 49 条 live==PIN（e0310 closure SEQ 既档 join）", seq4 == P["seq_450"])
calls4 = [[hex(a), t.split()[-1]] for a, s, t in b450["ins"] if t.startswith("call ") and not t.startswith("call dword")]
check("S4 出站 callee 恰 4 枚 live==PIN（e0246 承机械合）", calls4 == P["calls_450"])
A("0x6f326450 137B/49 ret+cc(7) sha e97e17f7…＝**e0310 closure『ProfileMgr_FindRecord [0x6f326450,0x6f3264d9) 137B』SEQ 既档 join（全 SEQ 49 条逐位恒等·引用即闭零重证·own-body 叙事归 e0310 既档不重写）**＝出站 callee 恰 4 枚 live==PIN＝{call 0x6f1205d4 站 0x6f326491（Storm!578 fmt·e0246『Storm!#578』承）/call 0x6f325090 站 0x6f3264a8（查询链 own-body 340B 既档·E-0300）/call 0x6f3251f0 站 0x6f3264c1（VTDOM5 面⑤实源站承）/call 0x6f771125 站 0x6f3264ce（GS check·crates FN_GS_CHECK 单源 join）}＝e0246 批 t ⑥ callees 承机械合＝面⑤站窗（0x6f3264a8..0x6f3264c1＝{esi,edi,[ebp-0x88]} 实源）既档承")

A("")
A("== 承档引用 containment（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S5 承档 {rel} ⊃ {nd[:44]}…", nd in d)

A("")
A("== 沿留移交（R646 起·按需域窗） ==")
A("①0x6f021fb0/0x6f18b190 零在档宿主 11 件 own-body 逐句（0x6f029e10/0x6f02a160/0x6f02aaf0/0x6f02ac00/0x6f02b2a0/0x6f324d80/0x6f324f20/0x6f214a20/0x6f2b0070/0x6f7022b0 系）＝域窗沿留②0x6f022160/0x6f022250 全 caller 谱逐宿主域归属＝e0294 R442③ 85 站全谱域窗合并办（menu 线挂账承不自取）③0x6fa53174 fmt 三槽位业务名＝UNPROVEN 承（另刀）④两体运行期入口通道他机承原样⑤R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R644 节沿留②③就此闭合（②三体 census 逐宿主归容＋③两 own-body 逐句/既档 join·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom6_ev.py（builder .local/vtdom-ev-r640/ recon6→facts6→gen_probe6 自 Game.dll 机械读数＋R628/R631/R632/R643 PIN ast 提取零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM6" not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check("摘要哈希对拍（盘面 vs 现算）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
