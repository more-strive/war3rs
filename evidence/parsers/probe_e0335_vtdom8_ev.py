# -*- coding: utf-8 -*-
"""BATTLE-VTDOM8-EV 探针：R647＝R646 节沿留①②打包＝中体 5 件逐句全录＋大件 4 件 own-body 逐句（R647·零桥 capstone＋PE 直读·零新 REA job）。
面① 中体 5 件全 SEQ live==PIN（0x6f02a160/0x6f02b2a0/0x6f214a20/0x6f2b0070/0x6f7022b0·60+62+55+63+40=280 条）
面② 大件 4 件全 SEQ live==PIN（0x6f02aaf0/0x6f02ac00/0x6f324d80/0x6f324f20·82+103+125+125=435 条）
面③ 叙事段级机读关键站（逐件 narratives）
面④ 承档引用 containment
PIN 由 builder 自 Game.dll 机械读数注入（.local/vtdom-ev-r640/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_vtdom8_ev.py [--write|--check]
"""
import hashlib
import json
import os
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-vtdom8-ev.txt"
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


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "mid": [
  "0x6f02a160",
  "0x6f02b2a0",
  "0x6f214a20",
  "0x6f2b0070",
  "0x6f7022b0"
 ],
 "big": [
  "0x6f02aaf0",
  "0x6f02ac00",
  "0x6f324d80",
  "0x6f324f20"
 ],
 "extents": {
  "0x6f02a160": {
   "bytes": 142,
   "count": 60,
   "boundary": "ret+cc(2)",
   "sha": "d6fead23debc79e599d8bf83f95c981100c7f96fc2afc4c59b95f3b2b99b20f6",
   "head8": "558bec83ec085356",
   "pre_cc": 15
  },
  "0x6f02b2a0": {
   "bytes": 129,
   "count": 62,
   "boundary": "ret+cc(12)",
   "sha": "53401533b0187f3270a0668625b8ae431b06d863efd33650b294375887952707",
   "head8": "558bec515356578b",
   "pre_cc": 6
  },
  "0x6f214a20": {
   "bytes": 154,
   "count": 55,
   "boundary": "ret+cc(6)",
   "sha": "3d49bf7a7bac645db352687f444225a0607e152700b1020405dd7aed97a7fe2a",
   "head8": "558bec81ec080100",
   "pre_cc": 10
  },
  "0x6f2b0070": {
   "bytes": 152,
   "count": 63,
   "boundary": "ret+cc(8)",
   "sha": "b8374bd74a7b1e8848aeefb95cf5108aeb43345631e101f639aab40ef648e8ae",
   "head8": "558bec51538b5d08",
   "pre_cc": 5
  },
  "0x6f7022b0": {
   "bytes": 106,
   "count": 40,
   "boundary": "ret+cc(6)",
   "sha": "b34a9c2ab741b4fe8712a948117164c277afdc84609896fa0ef723ab2b04c429",
   "head8": "558bec83ec085356",
   "pre_cc": 10
  },
  "0x6f02aaf0": {
   "bytes": 272,
   "count": 82,
   "boundary": "seamless",
   "sha": "7991a9c6a609ad012c502f8e806e4820687ecf75f3db2d38180ada63ea04bbbc",
   "head8": "558bec83ec08f30f",
   "pre_cc": 0
  },
  "0x6f02ac00": {
   "bytes": 357,
   "count": 103,
   "boundary": "ret+cc(11)",
   "sha": "156c67342fe4b44ad44a8b7f677684ee86c651577335a7b1021fdd6b222c68ea",
   "head8": "538bd983fb0a7204",
   "pre_cc": 0
  },
  "0x6f324d80": {
   "bytes": 363,
   "count": 125,
   "boundary": "ret+cc(5)",
   "sha": "98cca1fdf2a1ca355041522dde5f0aa78bb60b6c4571f6909b61c344abfb4b52",
   "head8": "558bec81ec140100",
   "pre_cc": 11
  },
  "0x6f324f20": {
   "bytes": 363,
   "count": 125,
   "boundary": "ret+cc(5)",
   "sha": "4ba6d48e341cc307aa263086fe0ac3abfb808b279b8702246cbfecd8718c1a92",
   "head8": "558bec81ec140100",
   "pre_cc": 1
  }
 },
 "seqs": {
  "0x6f02a160": [
   [
    "0x6f02a160",
    "push ebp"
   ],
   [
    "0x6f02a161",
    "mov ebp, esp"
   ],
   [
    "0x6f02a163",
    "sub esp, 8"
   ],
   [
    "0x6f02a166",
    "push ebx"
   ],
   [
    "0x6f02a167",
    "push esi"
   ],
   [
    "0x6f02a168",
    "push edi"
   ],
   [
    "0x6f02a169",
    "mov edi, ecx"
   ],
   [
    "0x6f02a16b",
    "mov esi, edx"
   ],
   [
    "0x6f02a16d",
    "mov ecx, 0xd"
   ],
   [
    "0x6f02a172",
    "call 0x6f04efb0"
   ],
   [
    "0x6f02a177",
    "mov dword ptr [ebp - 8], eax"
   ],
   [
    "0x6f02a17a",
    "call 0x6f021fb0"
   ],
   [
    "0x6f02a17f",
    "mov ebx, eax"
   ],
   [
    "0x6f02a181",
    "cmp dword ptr [ebx + 4], 0"
   ],
   [
    "0x6f02a185",
    "jne 0x6f02a18d"
   ],
   [
    "0x6f02a187",
    "cmp dword ptr [ebx + 8], 0"
   ],
   [
    "0x6f02a18b",
    "je 0x6f02a1af"
   ],
   [
    "0x6f02a18d",
    "push esi"
   ],
   [
    "0x6f02a18e",
    "push edi"
   ],
   [
    "0x6f02a18f",
    "mov ecx, ebx"
   ],
   [
    "0x6f02a191",
    "call 0x6f022250"
   ],
   [
    "0x6f02a196",
    "test eax, eax"
   ],
   [
    "0x6f02a198",
    "je 0x6f02a1af"
   ],
   [
    "0x6f02a19a",
    "push dword ptr [ebp + 8]"
   ],
   [
    "0x6f02a19d",
    "mov ecx, ebx"
   ],
   [
    "0x6f02a19f",
    "push esi"
   ],
   [
    "0x6f02a1a0",
    "push edi"
   ],
   [
    "0x6f02a1a1",
    "call 0x6f022080"
   ],
   [
    "0x6f02a1a6",
    "pop edi"
   ],
   [
    "0x6f02a1a7",
    "pop esi"
   ],
   [
    "0x6f02a1a8",
    "pop ebx"
   ],
   [
    "0x6f02a1a9",
    "mov esp, ebp"
   ],
   [
    "0x6f02a1ab",
    "pop ebp"
   ],
   [
    "0x6f02a1ac",
    "ret 4"
   ],
   [
    "0x6f02a1af",
    "mov ebx, dword ptr [ebp - 8]"
   ],
   [
    "0x6f02a1b2",
    "mov dword ptr [ebp - 4], 0"
   ],
   [
    "0x6f02a1b9",
    "mov ecx, dword ptr [ebx + 4]"
   ],
   [
    "0x6f02a1bc",
    "test ecx, ecx"
   ],
   [
    "0x6f02a1be",
    "je 0x6f02a1d1"
   ],
   [
    "0x6f02a1c0",
    "push esi"
   ],
   [
    "0x6f02a1c1",
    "mov edx, edi"
   ],
   [
    "0x6f02a1c3",
    "call 0x6f18b1a0"
   ],
   [
    "0x6f02a1c8",
    "test eax, eax"
   ],
   [
    "0x6f02a1ca",
    "je 0x6f02a1d1"
   ],
   [
    "0x6f02a1cc",
    "mov ecx, dword ptr [ebx + 4]"
   ],
   [
    "0x6f02a1cf",
    "jmp 0x6f02a1d3"
   ],
   [
    "0x6f02a1d1",
    "mov ecx, dword ptr [ebx]"
   ],
   [
    "0x6f02a1d3",
    "push dword ptr [ebp + 8]"
   ],
   [
    "0x6f02a1d6",
    "lea eax, [ebp - 4]"
   ],
   [
    "0x6f02a1d9",
    "mov edx, edi"
   ],
   [
    "0x6f02a1db",
    "push eax"
   ],
   [
    "0x6f02a1dc",
    "push esi"
   ],
   [
    "0x6f02a1dd",
    "call 0x6f18aff0"
   ],
   [
    "0x6f02a1e2",
    "mov eax, dword ptr [ebp - 4]"
   ],
   [
    "0x6f02a1e5",
    "pop edi"
   ],
   [
    "0x6f02a1e6",
    "pop esi"
   ],
   [
    "0x6f02a1e7",
    "pop ebx"
   ],
   [
    "0x6f02a1e8",
    "mov esp, ebp"
   ],
   [
    "0x6f02a1ea",
    "pop ebp"
   ],
   [
    "0x6f02a1eb",
    "ret 4"
   ]
  ],
  "0x6f02b2a0": [
   [
    "0x6f02b2a0",
    "push ebp"
   ],
   [
    "0x6f02b2a1",
    "mov ebp, esp"
   ],
   [
    "0x6f02b2a3",
    "push ecx"
   ],
   [
    "0x6f02b2a4",
    "push ebx"
   ],
   [
    "0x6f02b2a5",
    "push esi"
   ],
   [
    "0x6f02b2a6",
    "push edi"
   ],
   [
    "0x6f02b2a7",
    "mov edi, ecx"
   ],
   [
    "0x6f02b2a9",
    "mov esi, edx"
   ],
   [
    "0x6f02b2ab",
    "mov ecx, 0xd"
   ],
   [
    "0x6f02b2b0",
    "call 0x6f04efb0"
   ],
   [
    "0x6f02b2b5",
    "mov dword ptr [ebp - 4], eax"
   ],
   [
    "0x6f02b2b8",
    "call 0x6f021fb0"
   ],
   [
    "0x6f02b2bd",
    "mov ebx, eax"
   ],
   [
    "0x6f02b2bf",
    "cmp dword ptr [ebx + 4], 0"
   ],
   [
    "0x6f02b2c3",
    "jne 0x6f02b2cb"
   ],
   [
    "0x6f02b2c5",
    "cmp dword ptr [ebx + 8], 0"
   ],
   [
    "0x6f02b2c9",
    "je 0x6f02b2e8"
   ],
   [
    "0x6f02b2cb",
    "push esi"
   ],
   [
    "0x6f02b2cc",
    "push edi"
   ],
   [
    "0x6f02b2cd",
    "mov ecx, ebx"
   ],
   [
    "0x6f02b2cf",
    "call 0x6f022250"
   ],
   [
    "0x6f02b2d4",
    "test eax, eax"
   ],
   [
    "0x6f02b2d6",
    "je 0x6f02b2e8"
   ],
   [
    "0x6f02b2d8",
    "push esi"
   ],
   [
    "0x6f02b2d9",
    "push edi"
   ],
   [
    "0x6f02b2da",
    "mov ecx, ebx"
   ],
   [
    "0x6f02b2dc",
    "call 0x6f022450"
   ],
   [
    "0x6f02b2e1",
    "pop edi"
   ],
   [
    "0x6f02b2e2",
    "pop esi"
   ],
   [
    "0x6f02b2e3",
    "pop ebx"
   ],
   [
    "0x6f02b2e4",
    "mov esp, ebp"
   ],
   [
    "0x6f02b2e6",
    "pop ebp"
   ],
   [
    "0x6f02b2e7",
    "ret"
   ],
   [
    "0x6f02b2e8",
    "mov ebx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f02b2eb",
    "mov ecx, dword ptr [ebx + 4]"
   ],
   [
    "0x6f02b2ee",
    "test ecx, ecx"
   ],
   [
    "0x6f02b2f0",
    "je 0x6f02b310"
   ],
   [
    "0x6f02b2f2",
    "push esi"
   ],
   [
    "0x6f02b2f3",
    "mov edx, edi"
   ],
   [
    "0x6f02b2f5",
    "call 0x6f18b1a0"
   ],
   [
    "0x6f02b2fa",
    "test eax, eax"
   ],
   [
    "0x6f02b2fc",
    "je 0x6f02b310"
   ],
   [
    "0x6f02b2fe",
    "mov ecx, dword ptr [ebx + 4]"
   ],
   [
    "0x6f02b301",
    "mov edx, edi"
   ],
   [
    "0x6f02b303",
    "push esi"
   ],
   [
    "0x6f02b304",
    "call 0x6f18afa0"
   ],
   [
    "0x6f02b309",
    "pop edi"
   ],
   [
    "0x6f02b30a",
    "pop esi"
   ],
   [
    "0x6f02b30b",
    "pop ebx"
   ],
   [
    "0x6f02b30c",
    "mov esp, ebp"
   ],
   [
    "0x6f02b30e",
    "pop ebp"
   ],
   [
    "0x6f02b30f",
    "ret"
   ],
   [
    "0x6f02b310",
    "mov ecx, dword ptr [ebx]"
   ],
   [
    "0x6f02b312",
    "mov edx, edi"
   ],
   [
    "0x6f02b314",
    "push esi"
   ],
   [
    "0x6f02b315",
    "call 0x6f18afa0"
   ],
   [
    "0x6f02b31a",
    "pop edi"
   ],
   [
    "0x6f02b31b",
    "pop esi"
   ],
   [
    "0x6f02b31c",
    "pop ebx"
   ],
   [
    "0x6f02b31d",
    "mov esp, ebp"
   ],
   [
    "0x6f02b31f",
    "pop ebp"
   ],
   [
    "0x6f02b320",
    "ret"
   ]
  ],
  "0x6f214a20": [
   [
    "0x6f214a20",
    "push ebp"
   ],
   [
    "0x6f214a21",
    "mov ebp, esp"
   ],
   [
    "0x6f214a23",
    "sub esp, 0x108"
   ],
   [
    "0x6f214a29",
    "mov eax, dword ptr [0x6fb6a774]"
   ],
   [
    "0x6f214a2e",
    "xor eax, ebp"
   ],
   [
    "0x6f214a30",
    "mov dword ptr [ebp - 4], eax"
   ],
   [
    "0x6f214a33",
    "push edi"
   ],
   [
    "0x6f214a34",
    "mov edi, ecx"
   ],
   [
    "0x6f214a36",
    "cmp dword ptr [edi + 0x484], 0"
   ],
   [
    "0x6f214a3d",
    "jne 0x6f214a50"
   ],
   [
    "0x6f214a3f",
    "xor eax, eax"
   ],
   [
    "0x6f214a41",
    "pop edi"
   ],
   [
    "0x6f214a42",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f214a45",
    "xor ecx, ebp"
   ],
   [
    "0x6f214a47",
    "call 0x6f771125"
   ],
   [
    "0x6f214a4c",
    "mov esp, ebp"
   ],
   [
    "0x6f214a4e",
    "pop ebp"
   ],
   [
    "0x6f214a4f",
    "ret"
   ],
   [
    "0x6f214a50",
    "push esi"
   ],
   [
    "0x6f214a51",
    "xor esi, esi"
   ],
   [
    "0x6f214a53",
    "push esi"
   ],
   [
    "0x6f214a54",
    "push 0x104"
   ],
   [
    "0x6f214a59",
    "lea eax, [ebp - 0x108]"
   ],
   [
    "0x6f214a5f",
    "mov ecx, edi"
   ],
   [
    "0x6f214a61",
    "push eax"
   ],
   [
    "0x6f214a62",
    "call 0x6f215470"
   ],
   [
    "0x6f214a67",
    "mov ecx, dword ptr [edi + 0x484]"
   ],
   [
    "0x6f214a6d",
    "lea edx, [ebp - 0x108]"
   ],
   [
    "0x6f214a73",
    "call 0x6f18b240"
   ],
   [
    "0x6f214a78",
    "test eax, eax"
   ],
   [
    "0x6f214a7a",
    "jne 0x6f214a92"
   ],
   [
    "0x6f214a7c",
    "inc esi"
   ],
   [
    "0x6f214a7d",
    "cmp esi, 2"
   ],
   [
    "0x6f214a80",
    "jb 0x6f214a53"
   ],
   [
    "0x6f214a82",
    "pop esi"
   ],
   [
    "0x6f214a83",
    "pop edi"
   ],
   [
    "0x6f214a84",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f214a87",
    "xor ecx, ebp"
   ],
   [
    "0x6f214a89",
    "call 0x6f771125"
   ],
   [
    "0x6f214a8e",
    "mov esp, ebp"
   ],
   [
    "0x6f214a90",
    "pop ebp"
   ],
   [
    "0x6f214a91",
    "ret"
   ],
   [
    "0x6f214a92",
    "mov ecx, dword ptr [edi + 0x484]"
   ],
   [
    "0x6f214a98",
    "lea edx, [ebp - 0x108]"
   ],
   [
    "0x6f214a9e",
    "push 0"
   ],
   [
    "0x6f214aa0",
    "push 0x6f96fc38"
   ],
   [
    "0x6f214aa5",
    "call 0x6f18b190"
   ],
   [
    "0x6f214aaa",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f214aad",
    "pop esi"
   ],
   [
    "0x6f214aae",
    "xor ecx, ebp"
   ],
   [
    "0x6f214ab0",
    "pop edi"
   ],
   [
    "0x6f214ab1",
    "call 0x6f771125"
   ],
   [
    "0x6f214ab6",
    "mov esp, ebp"
   ],
   [
    "0x6f214ab8",
    "pop ebp"
   ],
   [
    "0x6f214ab9",
    "ret"
   ]
  ],
  "0x6f2b0070": [
   [
    "0x6f2b0070",
    "push ebp"
   ],
   [
    "0x6f2b0071",
    "mov ebp, esp"
   ],
   [
    "0x6f2b0073",
    "push ecx"
   ],
   [
    "0x6f2b0074",
    "push ebx"
   ],
   [
    "0x6f2b0075",
    "mov ebx, dword ptr [ebp + 8]"
   ],
   [
    "0x6f2b0078",
    "mov eax, ecx"
   ],
   [
    "0x6f2b007a",
    "mov dword ptr [ebp - 4], eax"
   ],
   [
    "0x6f2b007d",
    "test ebx, ebx"
   ],
   [
    "0x6f2b007f",
    "je 0x6f2b00ff"
   ],
   [
    "0x6f2b0081",
    "cmp byte ptr [ebx], 0"
   ],
   [
    "0x6f2b0084",
    "je 0x6f2b00ff"
   ],
   [
    "0x6f2b0086",
    "mov ecx, dword ptr [eax + 0x408]"
   ],
   [
    "0x6f2b008c",
    "mov edx, 0x6f96fc8c"
   ],
   [
    "0x6f2b0091",
    "push esi"
   ],
   [
    "0x6f2b0092",
    "push edi"
   ],
   [
    "0x6f2b0093",
    "push 0x6f96fc94"
   ],
   [
    "0x6f2b0098",
    "call 0x6f18afa0"
   ],
   [
    "0x6f2b009d",
    "xor edi, edi"
   ],
   [
    "0x6f2b009f",
    "mov dword ptr [ebp + 8], eax"
   ],
   [
    "0x6f2b00a2",
    "xor esi, esi"
   ],
   [
    "0x6f2b00a4",
    "test eax, eax"
   ],
   [
    "0x6f2b00a6",
    "je 0x6f2b00e9"
   ],
   [
    "0x6f2b00a8",
    "jmp 0x6f2b00b0"
   ],
   [
    "0x6f2b00aa",
    "lea ebx, [ebx]"
   ],
   [
    "0x6f2b00b0",
    "mov eax, dword ptr [ebp - 4]"
   ],
   [
    "0x6f2b00b3",
    "mov edx, 0x6f96fc8c"
   ],
   [
    "0x6f2b00b8",
    "push esi"
   ],
   [
    "0x6f2b00b9",
    "push 0x6f96fc94"
   ],
   [
    "0x6f2b00be",
    "mov ecx, dword ptr [eax + 0x408]"
   ],
   [
    "0x6f2b00c4",
    "call 0x6f18b190"
   ],
   [
    "0x6f2b00c9",
    "test eax, eax"
   ],
   [
    "0x6f2b00cb",
    "je 0x6f2b00e3"
   ],
   [
    "0x6f2b00cd",
    "cmp byte ptr [eax], 0"
   ],
   [
    "0x6f2b00d0",
    "je 0x6f2b00e3"
   ],
   [
    "0x6f2b00d2",
    "push 0x7fffffff"
   ],
   [
    "0x6f2b00d7",
    "push eax"
   ],
   [
    "0x6f2b00d8",
    "push ebx"
   ],
   [
    "0x6f2b00d9",
    "call 0x6f120682"
   ],
   [
    "0x6f2b00de",
    "test eax, eax"
   ],
   [
    "0x6f2b00e0",
    "je 0x6f2b00f4"
   ],
   [
    "0x6f2b00e2",
    "inc edi"
   ],
   [
    "0x6f2b00e3",
    "inc esi"
   ],
   [
    "0x6f2b00e4",
    "cmp esi, dword ptr [ebp + 8]"
   ],
   [
    "0x6f2b00e7",
    "jb 0x6f2b00b0"
   ],
   [
    "0x6f2b00e9",
    "pop edi"
   ],
   [
    "0x6f2b00ea",
    "pop esi"
   ],
   [
    "0x6f2b00eb",
    "xor eax, eax"
   ],
   [
    "0x6f2b00ed",
    "pop ebx"
   ],
   [
    "0x6f2b00ee",
    "mov esp, ebp"
   ],
   [
    "0x6f2b00f0",
    "pop ebp"
   ],
   [
    "0x6f2b00f1",
    "ret 4"
   ],
   [
    "0x6f2b00f4",
    "mov eax, edi"
   ],
   [
    "0x6f2b00f6",
    "pop edi"
   ],
   [
    "0x6f2b00f7",
    "pop esi"
   ],
   [
    "0x6f2b00f8",
    "pop ebx"
   ],
   [
    "0x6f2b00f9",
    "mov esp, ebp"
   ],
   [
    "0x6f2b00fb",
    "pop ebp"
   ],
   [
    "0x6f2b00fc",
    "ret 4"
   ],
   [
    "0x6f2b00ff",
    "xor eax, eax"
   ],
   [
    "0x6f2b0101",
    "pop ebx"
   ],
   [
    "0x6f2b0102",
    "mov esp, ebp"
   ],
   [
    "0x6f2b0104",
    "pop ebp"
   ],
   [
    "0x6f2b0105",
    "ret 4"
   ]
  ],
  "0x6f7022b0": [
   [
    "0x6f7022b0",
    "push ebp"
   ],
   [
    "0x6f7022b1",
    "mov ebp, esp"
   ],
   [
    "0x6f7022b3",
    "sub esp, 8"
   ],
   [
    "0x6f7022b6",
    "push ebx"
   ],
   [
    "0x6f7022b7",
    "push esi"
   ],
   [
    "0x6f7022b8",
    "mov esi, dword ptr [ebp + 0xc]"
   ],
   [
    "0x6f7022bb",
    "mov ebx, edx"
   ],
   [
    "0x6f7022bd",
    "push edi"
   ],
   [
    "0x6f7022be",
    "mov edi, dword ptr [ebp + 8]"
   ],
   [
    "0x6f7022c1",
    "mov edx, edi"
   ],
   [
    "0x6f7022c3",
    "mov dword ptr [ebp - 4], ecx"
   ],
   [
    "0x6f7022c6",
    "mov ecx, ebx"
   ],
   [
    "0x6f7022c8",
    "push esi"
   ],
   [
    "0x6f7022c9",
    "call 0x6f701dd0"
   ],
   [
    "0x6f7022ce",
    "lea eax, [esi + 1]"
   ],
   [
    "0x6f7022d1",
    "mov edx, edi"
   ],
   [
    "0x6f7022d3",
    "fstp dword ptr [ebp + 0xc]"
   ],
   [
    "0x6f7022d6",
    "push eax"
   ],
   [
    "0x6f7022d7",
    "mov ecx, ebx"
   ],
   [
    "0x6f7022d9",
    "call 0x6f701dd0"
   ],
   [
    "0x6f7022de",
    "lea eax, [esi + 2]"
   ],
   [
    "0x6f7022e1",
    "mov edx, edi"
   ],
   [
    "0x6f7022e3",
    "fstp dword ptr [ebp + 8]"
   ],
   [
    "0x6f7022e6",
    "push eax"
   ],
   [
    "0x6f7022e7",
    "mov ecx, ebx"
   ],
   [
    "0x6f7022e9",
    "call 0x6f701dd0"
   ],
   [
    "0x6f7022ee",
    "mov eax, dword ptr [ebp - 4]"
   ],
   [
    "0x6f7022f1",
    "movss xmm0, dword ptr [ebp + 0xc]"
   ],
   [
    "0x6f7022f6",
    "pop edi"
   ],
   [
    "0x6f7022f7",
    "fstp dword ptr [ebp - 8]"
   ],
   [
    "0x6f7022fa",
    "movss dword ptr [eax], xmm0"
   ],
   [
    "0x6f7022fe",
    "movss xmm0, dword ptr [ebp + 8]"
   ],
   [
    "0x6f702303",
    "movss dword ptr [eax + 4], xmm0"
   ],
   [
    "0x6f702308",
    "movss xmm0, dword ptr [ebp - 8]"
   ],
   [
    "0x6f70230d",
    "pop esi"
   ],
   [
    "0x6f70230e",
    "movss dword ptr [eax + 8], xmm0"
   ],
   [
    "0x6f702313",
    "pop ebx"
   ],
   [
    "0x6f702314",
    "mov esp, ebp"
   ],
   [
    "0x6f702316",
    "pop ebp"
   ],
   [
    "0x6f702317",
    "ret 8"
   ]
  ],
  "0x6f02aaf0": [
   [
    "0x6f02aaf0",
    "push ebp"
   ],
   [
    "0x6f02aaf1",
    "mov ebp, esp"
   ],
   [
    "0x6f02aaf3",
    "sub esp, 8"
   ],
   [
    "0x6f02aaf6",
    "movss xmm0, dword ptr [0x6fbb8160]"
   ],
   [
    "0x6f02aafe",
    "mov eax, 9"
   ],
   [
    "0x6f02ab03",
    "push ebx"
   ],
   [
    "0x6f02ab04",
    "mov ebx, edx"
   ],
   [
    "0x6f02ab06",
    "cmp ebx, 0xa"
   ],
   [
    "0x6f02ab09",
    "push esi"
   ],
   [
    "0x6f02ab0a",
    "cmovae ebx, eax"
   ],
   [
    "0x6f02ab0d",
    "mov esi, ecx"
   ],
   [
    "0x6f02ab0f",
    "ucomiss xmm0, dword ptr [0x6fbb81d0]"
   ],
   [
    "0x6f02ab16",
    "mov dword ptr [ebp - 4], esi"
   ],
   [
    "0x6f02ab19",
    "lahf"
   ],
   [
    "0x6f02ab1a",
    "test ah, 0x44"
   ],
   [
    "0x6f02ab1d",
    "jp 0x6f02abef"
   ],
   [
    "0x6f02ab23",
    "push edi"
   ],
   [
    "0x6f02ab24",
    "call 0x6f021fb0"
   ],
   [
    "0x6f02ab29",
    "mov edi, eax"
   ],
   [
    "0x6f02ab2b",
    "cmp dword ptr [edi + 4], 0"
   ],
   [
    "0x6f02ab2f",
    "jne 0x6f02ab37"
   ],
   [
    "0x6f02ab31",
    "cmp dword ptr [edi + 8], 0"
   ],
   [
    "0x6f02ab35",
    "je 0x6f02ab8a"
   ],
   [
    "0x6f02ab37",
    "push 0x6f951f7c"
   ],
   [
    "0x6f02ab3c",
    "push 0x6f951b14"
   ],
   [
    "0x6f02ab41",
    "mov ecx, edi"
   ],
   [
    "0x6f02ab43",
    "call 0x6f022250"
   ],
   [
    "0x6f02ab48",
    "test eax, eax"
   ],
   [
    "0x6f02ab4a",
    "je 0x6f02ab8a"
   ],
   [
    "0x6f02ab4c",
    "xor esi, esi"
   ],
   [
    "0x6f02ab4e",
    "mov edi, edi"
   ],
   [
    "0x6f02ab50",
    "push esi"
   ],
   [
    "0x6f02ab51",
    "push 0x6f951f7c"
   ],
   [
    "0x6f02ab56",
    "push 0x6f951b14"
   ],
   [
    "0x6f02ab5b",
    "lea eax, [ebp - 8]"
   ],
   [
    "0x6f02ab5e",
    "mov ecx, edi"
   ],
   [
    "0x6f02ab60",
    "push eax"
   ],
   [
    "0x6f02ab61",
    "call 0x6f0221d0"
   ],
   [
    "0x6f02ab66",
    "mov eax, dword ptr [eax]"
   ],
   [
    "0x6f02ab68",
    "mov dword ptr [esi*4 + 0x6fbb8160], eax"
   ],
   [
    "0x6f02ab6f",
    "inc esi"
   ],
   [
    "0x6f02ab70",
    "cmp esi, 0xa"
   ],
   [
    "0x6f02ab73",
    "jl 0x6f02ab50"
   ],
   [
    "0x6f02ab75",
    "mov esi, dword ptr [ebp - 4]"
   ],
   [
    "0x6f02ab78",
    "mov eax, dword ptr [ebx*4 + 0x6fbb8160]"
   ],
   [
    "0x6f02ab7f",
    "pop edi"
   ],
   [
    "0x6f02ab80",
    "mov dword ptr [esi], eax"
   ],
   [
    "0x6f02ab82",
    "mov eax, esi"
   ],
   [
    "0x6f02ab84",
    "pop esi"
   ],
   [
    "0x6f02ab85",
    "pop ebx"
   ],
   [
    "0x6f02ab86",
    "mov esp, ebp"
   ],
   [
    "0x6f02ab88",
    "pop ebp"
   ],
   [
    "0x6f02ab89",
    "ret"
   ],
   [
    "0x6f02ab8a",
    "mov eax, dword ptr [0x6fbb8110]"
   ],
   [
    "0x6f02ab8f",
    "mov dword ptr [0x6fbb8160], eax"
   ],
   [
    "0x6f02ab94",
    "mov eax, dword ptr [0x6fbb8114]"
   ],
   [
    "0x6f02ab99",
    "mov dword ptr [0x6fbb8164], eax"
   ],
   [
    "0x6f02ab9e",
    "mov eax, dword ptr [0x6fbb8118]"
   ],
   [
    "0x6f02aba3",
    "mov dword ptr [0x6fbb8168], eax"
   ],
   [
    "0x6f02aba8",
    "mov eax, dword ptr [0x6fbb811c]"
   ],
   [
    "0x6f02abad",
    "mov dword ptr [0x6fbb816c], eax"
   ],
   [
    "0x6f02abb2",
    "mov eax, dword ptr [0x6fbb8120]"
   ],
   [
    "0x6f02abb7",
    "mov dword ptr [0x6fbb8170], eax"
   ],
   [
    "0x6f02abbc",
    "mov eax, dword ptr [0x6fbb8124]"
   ],
   [
    "0x6f02abc1",
    "mov dword ptr [0x6fbb8174], eax"
   ],
   [
    "0x6f02abc6",
    "mov eax, dword ptr [0x6fbb8128]"
   ],
   [
    "0x6f02abcb",
    "mov dword ptr [0x6fbb8178], eax"
   ],
   [
    "0x6f02abd0",
    "mov eax, dword ptr [0x6fbb812c]"
   ],
   [
    "0x6f02abd5",
    "mov dword ptr [0x6fbb817c], eax"
   ],
   [
    "0x6f02abda",
    "mov eax, dword ptr [0x6fbb8130]"
   ],
   [
    "0x6f02abdf",
    "mov dword ptr [0x6fbb8180], eax"
   ],
   [
    "0x6f02abe4",
    "mov eax, dword ptr [0x6fbb8134]"
   ],
   [
    "0x6f02abe9",
    "mov dword ptr [0x6fbb8184], eax"
   ],
   [
    "0x6f02abee",
    "pop edi"
   ],
   [
    "0x6f02abef",
    "mov eax, dword ptr [ebx*4 + 0x6fbb8160]"
   ],
   [
    "0x6f02abf6",
    "mov dword ptr [esi], eax"
   ],
   [
    "0x6f02abf8",
    "mov eax, esi"
   ],
   [
    "0x6f02abfa",
    "pop esi"
   ],
   [
    "0x6f02abfb",
    "pop ebx"
   ],
   [
    "0x6f02abfc",
    "mov esp, ebp"
   ],
   [
    "0x6f02abfe",
    "pop ebp"
   ],
   [
    "0x6f02abff",
    "ret"
   ]
  ],
  "0x6f02ac00": [
   [
    "0x6f02ac00",
    "push ebx"
   ],
   [
    "0x6f02ac01",
    "mov ebx, ecx"
   ],
   [
    "0x6f02ac03",
    "cmp ebx, 0xa"
   ],
   [
    "0x6f02ac06",
    "jb 0x6f02ac0c"
   ],
   [
    "0x6f02ac08",
    "xor eax, eax"
   ],
   [
    "0x6f02ac0a",
    "pop ebx"
   ],
   [
    "0x6f02ac0b",
    "ret"
   ],
   [
    "0x6f02ac0c",
    "cmp dword ptr [0x6fb59310], -1"
   ],
   [
    "0x6f02ac13",
    "jne 0x6f02ad5c"
   ],
   [
    "0x6f02ac19",
    "push edi"
   ],
   [
    "0x6f02ac1a",
    "call 0x6f021fb0"
   ],
   [
    "0x6f02ac1f",
    "mov edi, eax"
   ],
   [
    "0x6f02ac21",
    "cmp dword ptr [edi + 4], 0"
   ],
   [
    "0x6f02ac25",
    "jne 0x6f02ac2d"
   ],
   [
    "0x6f02ac27",
    "cmp dword ptr [edi + 8], 0"
   ],
   [
    "0x6f02ac2b",
    "je 0x6f02ac6f"
   ],
   [
    "0x6f02ac2d",
    "push 0x6f951f60"
   ],
   [
    "0x6f02ac32",
    "push 0x6f951b14"
   ],
   [
    "0x6f02ac37",
    "mov ecx, edi"
   ],
   [
    "0x6f02ac39",
    "call 0x6f022250"
   ],
   [
    "0x6f02ac3e",
    "test eax, eax"
   ],
   [
    "0x6f02ac40",
    "je 0x6f02ac6f"
   ],
   [
    "0x6f02ac42",
    "push esi"
   ],
   [
    "0x6f02ac43",
    "xor esi, esi"
   ],
   [
    "0x6f02ac45",
    "push esi"
   ],
   [
    "0x6f02ac46",
    "push 0x6f951f60"
   ],
   [
    "0x6f02ac4b",
    "push 0x6f951b14"
   ],
   [
    "0x6f02ac50",
    "mov ecx, edi"
   ],
   [
    "0x6f02ac52",
    "call 0x6f022080"
   ],
   [
    "0x6f02ac57",
    "mov dword ptr [esi*4 + 0x6fb59310], eax"
   ],
   [
    "0x6f02ac5e",
    "inc esi"
   ],
   [
    "0x6f02ac5f",
    "cmp esi, 0xa"
   ],
   [
    "0x6f02ac62",
    "jl 0x6f02ac45"
   ],
   [
    "0x6f02ac64",
    "mov eax, dword ptr [ebx*4 + 0x6fb59310]"
   ],
   [
    "0x6f02ac6b",
    "pop esi"
   ],
   [
    "0x6f02ac6c",
    "pop edi"
   ],
   [
    "0x6f02ac6d",
    "pop ebx"
   ],
   [
    "0x6f02ac6e",
    "ret"
   ],
   [
    "0x6f02ac6f",
    "mov ecx, dword ptr [0x6fb592f0]"
   ],
   [
    "0x6f02ac75",
    "xor eax, eax"
   ],
   [
    "0x6f02ac77",
    "cmp ecx, 1"
   ],
   [
    "0x6f02ac7a",
    "pop edi"
   ],
   [
    "0x6f02ac7b",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02ac7e",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02ac81",
    "mov eax, dword ptr [eax*8 + 0x6f951e40]"
   ],
   [
    "0x6f02ac88",
    "mov dword ptr [0x6fb59310], eax"
   ],
   [
    "0x6f02ac8d",
    "xor eax, eax"
   ],
   [
    "0x6f02ac8f",
    "cmp ecx, 1"
   ],
   [
    "0x6f02ac92",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02ac95",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02ac98",
    "mov eax, dword ptr [eax*8 + 0x6f951e44]"
   ],
   [
    "0x6f02ac9f",
    "mov dword ptr [0x6fb59314], eax"
   ],
   [
    "0x6f02aca4",
    "xor eax, eax"
   ],
   [
    "0x6f02aca6",
    "cmp ecx, 1"
   ],
   [
    "0x6f02aca9",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02acac",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02acaf",
    "mov eax, dword ptr [eax*8 + 0x6f951e48]"
   ],
   [
    "0x6f02acb6",
    "mov dword ptr [0x6fb59318], eax"
   ],
   [
    "0x6f02acbb",
    "xor eax, eax"
   ],
   [
    "0x6f02acbd",
    "cmp ecx, 1"
   ],
   [
    "0x6f02acc0",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02acc3",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02acc6",
    "mov eax, dword ptr [eax*8 + 0x6f951e4c]"
   ],
   [
    "0x6f02accd",
    "mov dword ptr [0x6fb5931c], eax"
   ],
   [
    "0x6f02acd2",
    "xor eax, eax"
   ],
   [
    "0x6f02acd4",
    "cmp ecx, 1"
   ],
   [
    "0x6f02acd7",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02acda",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02acdd",
    "mov eax, dword ptr [eax*8 + 0x6f951e50]"
   ],
   [
    "0x6f02ace4",
    "mov dword ptr [0x6fb59320], eax"
   ],
   [
    "0x6f02ace9",
    "xor eax, eax"
   ],
   [
    "0x6f02aceb",
    "cmp ecx, 1"
   ],
   [
    "0x6f02acee",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02acf1",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02acf4",
    "mov eax, dword ptr [eax*8 + 0x6f951e54]"
   ],
   [
    "0x6f02acfb",
    "mov dword ptr [0x6fb59324], eax"
   ],
   [
    "0x6f02ad00",
    "xor eax, eax"
   ],
   [
    "0x6f02ad02",
    "cmp ecx, 1"
   ],
   [
    "0x6f02ad05",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02ad08",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02ad0b",
    "mov eax, dword ptr [eax*8 + 0x6f951e58]"
   ],
   [
    "0x6f02ad12",
    "mov dword ptr [0x6fb59328], eax"
   ],
   [
    "0x6f02ad17",
    "xor eax, eax"
   ],
   [
    "0x6f02ad19",
    "cmp ecx, 1"
   ],
   [
    "0x6f02ad1c",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02ad1f",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02ad22",
    "mov eax, dword ptr [eax*8 + 0x6f951e5c]"
   ],
   [
    "0x6f02ad29",
    "mov dword ptr [0x6fb5932c], eax"
   ],
   [
    "0x6f02ad2e",
    "xor eax, eax"
   ],
   [
    "0x6f02ad30",
    "cmp ecx, 1"
   ],
   [
    "0x6f02ad33",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02ad36",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02ad39",
    "mov eax, dword ptr [eax*8 + 0x6f951e60]"
   ],
   [
    "0x6f02ad40",
    "mov dword ptr [0x6fb59330], eax"
   ],
   [
    "0x6f02ad45",
    "xor eax, eax"
   ],
   [
    "0x6f02ad47",
    "cmp ecx, 1"
   ],
   [
    "0x6f02ad4a",
    "cmovbe eax, ecx"
   ],
   [
    "0x6f02ad4d",
    "lea eax, [eax + eax*4]"
   ],
   [
    "0x6f02ad50",
    "mov eax, dword ptr [eax*8 + 0x6f951e64]"
   ],
   [
    "0x6f02ad57",
    "mov dword ptr [0x6fb59334], eax"
   ],
   [
    "0x6f02ad5c",
    "mov eax, dword ptr [ebx*4 + 0x6fb59310]"
   ],
   [
    "0x6f02ad63",
    "pop ebx"
   ],
   [
    "0x6f02ad64",
    "ret"
   ]
  ],
  "0x6f324d80": [
   [
    "0x6f324d80",
    "push ebp"
   ],
   [
    "0x6f324d81",
    "mov ebp, esp"
   ],
   [
    "0x6f324d83",
    "sub esp, 0x114"
   ],
   [
    "0x6f324d89",
    "mov eax, dword ptr [0x6fb6a774]"
   ],
   [
    "0x6f324d8e",
    "xor eax, ebp"
   ],
   [
    "0x6f324d90",
    "mov dword ptr [ebp - 4], eax"
   ],
   [
    "0x6f324d93",
    "push ebx"
   ],
   [
    "0x6f324d94",
    "push esi"
   ],
   [
    "0x6f324d95",
    "mov esi, dword ptr [ebp + 8]"
   ],
   [
    "0x6f324d98",
    "push edi"
   ],
   [
    "0x6f324d99",
    "mov edi, dword ptr [ebp + 0xc]"
   ],
   [
    "0x6f324d9c",
    "mov dword ptr [ebp - 0x110], ecx"
   ],
   [
    "0x6f324da2",
    "call 0x6f021fb0"
   ],
   [
    "0x6f324da7",
    "mov ebx, eax"
   ],
   [
    "0x6f324da9",
    "push edi"
   ],
   [
    "0x6f324daa",
    "push esi"
   ],
   [
    "0x6f324dab",
    "mov ecx, ebx"
   ],
   [
    "0x6f324dad",
    "call 0x6f022250"
   ],
   [
    "0x6f324db2",
    "test eax, eax"
   ],
   [
    "0x6f324db4",
    "je 0x6f324dd5"
   ],
   [
    "0x6f324db6",
    "push dword ptr [ebp + 0x10]"
   ],
   [
    "0x6f324db9",
    "mov ecx, ebx"
   ],
   [
    "0x6f324dbb",
    "push edi"
   ],
   [
    "0x6f324dbc",
    "push esi"
   ],
   [
    "0x6f324dbd",
    "call 0x6f022010"
   ],
   [
    "0x6f324dc2",
    "pop edi"
   ],
   [
    "0x6f324dc3",
    "pop esi"
   ],
   [
    "0x6f324dc4",
    "pop ebx"
   ],
   [
    "0x6f324dc5",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f324dc8",
    "xor ecx, ebp"
   ],
   [
    "0x6f324dca",
    "call 0x6f771125"
   ],
   [
    "0x6f324dcf",
    "mov esp, ebp"
   ],
   [
    "0x6f324dd1",
    "pop ebp"
   ],
   [
    "0x6f324dd2",
    "ret 0xc"
   ],
   [
    "0x6f324dd5",
    "call 0x6f68ea50"
   ],
   [
    "0x6f324dda",
    "mov ebx, dword ptr [ebp + 0x10]"
   ],
   [
    "0x6f324ddd",
    "mov ecx, eax"
   ],
   [
    "0x6f324ddf",
    "push ebx"
   ],
   [
    "0x6f324de0",
    "push edi"
   ],
   [
    "0x6f324de1",
    "push esi"
   ],
   [
    "0x6f324de2",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324de8",
    "call 0x6f696500"
   ],
   [
    "0x6f324ded",
    "test eax, eax"
   ],
   [
    "0x6f324def",
    "je 0x6f324e26"
   ],
   [
    "0x6f324df1",
    "mov ecx, dword ptr [ebp - 0x110]"
   ],
   [
    "0x6f324df7",
    "push dword ptr [ecx + 4]"
   ],
   [
    "0x6f324dfa",
    "mov ecx, dword ptr [ebp - 0x10c]"
   ],
   [
    "0x6f324e00",
    "call 0x6f697ea0"
   ],
   [
    "0x6f324e05",
    "mov ecx, dword ptr [ebp - 0x10c]"
   ],
   [
    "0x6f324e0b",
    "push ebx"
   ],
   [
    "0x6f324e0c",
    "push edi"
   ],
   [
    "0x6f324e0d",
    "push esi"
   ],
   [
    "0x6f324e0e",
    "call 0x6f690a80"
   ],
   [
    "0x6f324e13",
    "pop edi"
   ],
   [
    "0x6f324e14",
    "pop esi"
   ],
   [
    "0x6f324e15",
    "pop ebx"
   ],
   [
    "0x6f324e16",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f324e19",
    "xor ecx, ebp"
   ],
   [
    "0x6f324e1b",
    "call 0x6f771125"
   ],
   [
    "0x6f324e20",
    "mov esp, ebp"
   ],
   [
    "0x6f324e22",
    "pop ebp"
   ],
   [
    "0x6f324e23",
    "ret 0xc"
   ],
   [
    "0x6f324e26",
    "call 0x6f68eae0"
   ],
   [
    "0x6f324e2b",
    "push ebx"
   ],
   [
    "0x6f324e2c",
    "push edi"
   ],
   [
    "0x6f324e2d",
    "push esi"
   ],
   [
    "0x6f324e2e",
    "mov ecx, eax"
   ],
   [
    "0x6f324e30",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324e36",
    "call 0x6f696500"
   ],
   [
    "0x6f324e3b",
    "test eax, eax"
   ],
   [
    "0x6f324e3d",
    "jne 0x6f324df1"
   ],
   [
    "0x6f324e3f",
    "call 0x6f68ec90"
   ],
   [
    "0x6f324e44",
    "push ebx"
   ],
   [
    "0x6f324e45",
    "push edi"
   ],
   [
    "0x6f324e46",
    "push esi"
   ],
   [
    "0x6f324e47",
    "mov ecx, eax"
   ],
   [
    "0x6f324e49",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324e4f",
    "call 0x6f696500"
   ],
   [
    "0x6f324e54",
    "test eax, eax"
   ],
   [
    "0x6f324e56",
    "jne 0x6f324df1"
   ],
   [
    "0x6f324e58",
    "call 0x6f68ec00"
   ],
   [
    "0x6f324e5d",
    "push ebx"
   ],
   [
    "0x6f324e5e",
    "push edi"
   ],
   [
    "0x6f324e5f",
    "push esi"
   ],
   [
    "0x6f324e60",
    "mov ecx, eax"
   ],
   [
    "0x6f324e62",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324e68",
    "call 0x6f696500"
   ],
   [
    "0x6f324e6d",
    "test eax, eax"
   ],
   [
    "0x6f324e6f",
    "jne 0x6f324df1"
   ],
   [
    "0x6f324e71",
    "call 0x6f68ed20"
   ],
   [
    "0x6f324e76",
    "push ebx"
   ],
   [
    "0x6f324e77",
    "push edi"
   ],
   [
    "0x6f324e78",
    "push esi"
   ],
   [
    "0x6f324e79",
    "mov ecx, eax"
   ],
   [
    "0x6f324e7b",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324e81",
    "call 0x6f696500"
   ],
   [
    "0x6f324e86",
    "mov ecx, dword ptr [ebp - 0x110]"
   ],
   [
    "0x6f324e8c",
    "test eax, eax"
   ],
   [
    "0x6f324e8e",
    "jne 0x6f324df7"
   ],
   [
    "0x6f324e94",
    "push 0x104"
   ],
   [
    "0x6f324e99",
    "lea eax, [ebp - 0x108]"
   ],
   [
    "0x6f324e9f",
    "push eax"
   ],
   [
    "0x6f324ea0",
    "push esi"
   ],
   [
    "0x6f324ea1",
    "call 0x6f321030"
   ],
   [
    "0x6f324ea6",
    "test eax, eax"
   ],
   [
    "0x6f324ea8",
    "mov dword ptr [ebp - 0x114], 0"
   ],
   [
    "0x6f324eb2",
    "push ebx"
   ],
   [
    "0x6f324eb3",
    "lea eax, [ebp - 0x114]"
   ],
   [
    "0x6f324eb9",
    "push eax"
   ],
   [
    "0x6f324eba",
    "mov eax, dword ptr [ebp - 0x110]"
   ],
   [
    "0x6f324ec0",
    "lea edx, [ebp - 0x108]"
   ],
   [
    "0x6f324ec6",
    "cmove edx, esi"
   ],
   [
    "0x6f324ec9",
    "push edi"
   ],
   [
    "0x6f324eca",
    "mov ecx, dword ptr [eax + 4]"
   ],
   [
    "0x6f324ecd",
    "call 0x6f18b030"
   ],
   [
    "0x6f324ed2",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f324ed5",
    "fld dword ptr [ebp - 0x114]"
   ],
   [
    "0x6f324edb",
    "xor ecx, ebp"
   ],
   [
    "0x6f324edd",
    "pop edi"
   ],
   [
    "0x6f324ede",
    "pop esi"
   ],
   [
    "0x6f324edf",
    "pop ebx"
   ],
   [
    "0x6f324ee0",
    "call 0x6f771125"
   ],
   [
    "0x6f324ee5",
    "mov esp, ebp"
   ],
   [
    "0x6f324ee7",
    "pop ebp"
   ],
   [
    "0x6f324ee8",
    "ret 0xc"
   ]
  ],
  "0x6f324f20": [
   [
    "0x6f324f20",
    "push ebp"
   ],
   [
    "0x6f324f21",
    "mov ebp, esp"
   ],
   [
    "0x6f324f23",
    "sub esp, 0x114"
   ],
   [
    "0x6f324f29",
    "mov eax, dword ptr [0x6fb6a774]"
   ],
   [
    "0x6f324f2e",
    "xor eax, ebp"
   ],
   [
    "0x6f324f30",
    "mov dword ptr [ebp - 4], eax"
   ],
   [
    "0x6f324f33",
    "push ebx"
   ],
   [
    "0x6f324f34",
    "push esi"
   ],
   [
    "0x6f324f35",
    "mov esi, dword ptr [ebp + 8]"
   ],
   [
    "0x6f324f38",
    "push edi"
   ],
   [
    "0x6f324f39",
    "mov edi, dword ptr [ebp + 0xc]"
   ],
   [
    "0x6f324f3c",
    "mov dword ptr [ebp - 0x110], ecx"
   ],
   [
    "0x6f324f42",
    "call 0x6f021fb0"
   ],
   [
    "0x6f324f47",
    "mov ebx, eax"
   ],
   [
    "0x6f324f49",
    "push edi"
   ],
   [
    "0x6f324f4a",
    "push esi"
   ],
   [
    "0x6f324f4b",
    "mov ecx, ebx"
   ],
   [
    "0x6f324f4d",
    "call 0x6f022250"
   ],
   [
    "0x6f324f52",
    "test eax, eax"
   ],
   [
    "0x6f324f54",
    "je 0x6f324f75"
   ],
   [
    "0x6f324f56",
    "push dword ptr [ebp + 0x10]"
   ],
   [
    "0x6f324f59",
    "mov ecx, ebx"
   ],
   [
    "0x6f324f5b",
    "push edi"
   ],
   [
    "0x6f324f5c",
    "push esi"
   ],
   [
    "0x6f324f5d",
    "call 0x6f022080"
   ],
   [
    "0x6f324f62",
    "pop edi"
   ],
   [
    "0x6f324f63",
    "pop esi"
   ],
   [
    "0x6f324f64",
    "pop ebx"
   ],
   [
    "0x6f324f65",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f324f68",
    "xor ecx, ebp"
   ],
   [
    "0x6f324f6a",
    "call 0x6f771125"
   ],
   [
    "0x6f324f6f",
    "mov esp, ebp"
   ],
   [
    "0x6f324f71",
    "pop ebp"
   ],
   [
    "0x6f324f72",
    "ret 0xc"
   ],
   [
    "0x6f324f75",
    "call 0x6f68ea50"
   ],
   [
    "0x6f324f7a",
    "mov ebx, dword ptr [ebp + 0x10]"
   ],
   [
    "0x6f324f7d",
    "mov ecx, eax"
   ],
   [
    "0x6f324f7f",
    "push ebx"
   ],
   [
    "0x6f324f80",
    "push edi"
   ],
   [
    "0x6f324f81",
    "push esi"
   ],
   [
    "0x6f324f82",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324f88",
    "call 0x6f696500"
   ],
   [
    "0x6f324f8d",
    "test eax, eax"
   ],
   [
    "0x6f324f8f",
    "je 0x6f324fc6"
   ],
   [
    "0x6f324f91",
    "mov ecx, dword ptr [ebp - 0x110]"
   ],
   [
    "0x6f324f97",
    "push dword ptr [ecx + 4]"
   ],
   [
    "0x6f324f9a",
    "mov ecx, dword ptr [ebp - 0x10c]"
   ],
   [
    "0x6f324fa0",
    "call 0x6f697ea0"
   ],
   [
    "0x6f324fa5",
    "mov ecx, dword ptr [ebp - 0x10c]"
   ],
   [
    "0x6f324fab",
    "push ebx"
   ],
   [
    "0x6f324fac",
    "push edi"
   ],
   [
    "0x6f324fad",
    "push esi"
   ],
   [
    "0x6f324fae",
    "call 0x6f690aa0"
   ],
   [
    "0x6f324fb3",
    "pop edi"
   ],
   [
    "0x6f324fb4",
    "pop esi"
   ],
   [
    "0x6f324fb5",
    "pop ebx"
   ],
   [
    "0x6f324fb6",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f324fb9",
    "xor ecx, ebp"
   ],
   [
    "0x6f324fbb",
    "call 0x6f771125"
   ],
   [
    "0x6f324fc0",
    "mov esp, ebp"
   ],
   [
    "0x6f324fc2",
    "pop ebp"
   ],
   [
    "0x6f324fc3",
    "ret 0xc"
   ],
   [
    "0x6f324fc6",
    "call 0x6f68eae0"
   ],
   [
    "0x6f324fcb",
    "push ebx"
   ],
   [
    "0x6f324fcc",
    "push edi"
   ],
   [
    "0x6f324fcd",
    "push esi"
   ],
   [
    "0x6f324fce",
    "mov ecx, eax"
   ],
   [
    "0x6f324fd0",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324fd6",
    "call 0x6f696500"
   ],
   [
    "0x6f324fdb",
    "test eax, eax"
   ],
   [
    "0x6f324fdd",
    "jne 0x6f324f91"
   ],
   [
    "0x6f324fdf",
    "call 0x6f68ec90"
   ],
   [
    "0x6f324fe4",
    "push ebx"
   ],
   [
    "0x6f324fe5",
    "push edi"
   ],
   [
    "0x6f324fe6",
    "push esi"
   ],
   [
    "0x6f324fe7",
    "mov ecx, eax"
   ],
   [
    "0x6f324fe9",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f324fef",
    "call 0x6f696500"
   ],
   [
    "0x6f324ff4",
    "test eax, eax"
   ],
   [
    "0x6f324ff6",
    "jne 0x6f324f91"
   ],
   [
    "0x6f324ff8",
    "call 0x6f68ec00"
   ],
   [
    "0x6f324ffd",
    "push ebx"
   ],
   [
    "0x6f324ffe",
    "push edi"
   ],
   [
    "0x6f324fff",
    "push esi"
   ],
   [
    "0x6f325000",
    "mov ecx, eax"
   ],
   [
    "0x6f325002",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f325008",
    "call 0x6f696500"
   ],
   [
    "0x6f32500d",
    "test eax, eax"
   ],
   [
    "0x6f32500f",
    "jne 0x6f324f91"
   ],
   [
    "0x6f325011",
    "call 0x6f68ed20"
   ],
   [
    "0x6f325016",
    "push ebx"
   ],
   [
    "0x6f325017",
    "push edi"
   ],
   [
    "0x6f325018",
    "push esi"
   ],
   [
    "0x6f325019",
    "mov ecx, eax"
   ],
   [
    "0x6f32501b",
    "mov dword ptr [ebp - 0x10c], eax"
   ],
   [
    "0x6f325021",
    "call 0x6f696500"
   ],
   [
    "0x6f325026",
    "mov ecx, dword ptr [ebp - 0x110]"
   ],
   [
    "0x6f32502c",
    "test eax, eax"
   ],
   [
    "0x6f32502e",
    "jne 0x6f324f97"
   ],
   [
    "0x6f325034",
    "push 0x104"
   ],
   [
    "0x6f325039",
    "lea eax, [ebp - 0x108]"
   ],
   [
    "0x6f32503f",
    "push eax"
   ],
   [
    "0x6f325040",
    "push esi"
   ],
   [
    "0x6f325041",
    "call 0x6f321030"
   ],
   [
    "0x6f325046",
    "test eax, eax"
   ],
   [
    "0x6f325048",
    "mov dword ptr [ebp - 0x114], 0"
   ],
   [
    "0x6f325052",
    "push ebx"
   ],
   [
    "0x6f325053",
    "lea eax, [ebp - 0x114]"
   ],
   [
    "0x6f325059",
    "push eax"
   ],
   [
    "0x6f32505a",
    "mov eax, dword ptr [ebp - 0x110]"
   ],
   [
    "0x6f325060",
    "lea edx, [ebp - 0x108]"
   ],
   [
    "0x6f325066",
    "cmove edx, esi"
   ],
   [
    "0x6f325069",
    "push edi"
   ],
   [
    "0x6f32506a",
    "mov ecx, dword ptr [eax + 4]"
   ],
   [
    "0x6f32506d",
    "call 0x6f18aff0"
   ],
   [
    "0x6f325072",
    "mov ecx, dword ptr [ebp - 4]"
   ],
   [
    "0x6f325075",
    "mov eax, dword ptr [ebp - 0x114]"
   ],
   [
    "0x6f32507b",
    "xor ecx, ebp"
   ],
   [
    "0x6f32507d",
    "pop edi"
   ],
   [
    "0x6f32507e",
    "pop esi"
   ],
   [
    "0x6f32507f",
    "pop ebx"
   ],
   [
    "0x6f325080",
    "call 0x6f771125"
   ],
   [
    "0x6f325085",
    "mov esp, ebp"
   ],
   [
    "0x6f325087",
    "pop ebp"
   ],
   [
    "0x6f325088",
    "ret 0xc"
   ]
  ]
 },
 "calls": {
  "0x6f02a160": [
   [
    "0x6f02a172",
    "0x6f04efb0"
   ],
   [
    "0x6f02a17a",
    "0x6f021fb0"
   ],
   [
    "0x6f02a191",
    "0x6f022250"
   ],
   [
    "0x6f02a1a1",
    "0x6f022080"
   ],
   [
    "0x6f02a1c3",
    "0x6f18b1a0"
   ],
   [
    "0x6f02a1dd",
    "0x6f18aff0"
   ]
  ],
  "0x6f02b2a0": [
   [
    "0x6f02b2b0",
    "0x6f04efb0"
   ],
   [
    "0x6f02b2b8",
    "0x6f021fb0"
   ],
   [
    "0x6f02b2cf",
    "0x6f022250"
   ],
   [
    "0x6f02b2dc",
    "0x6f022450"
   ],
   [
    "0x6f02b2f5",
    "0x6f18b1a0"
   ],
   [
    "0x6f02b304",
    "0x6f18afa0"
   ],
   [
    "0x6f02b315",
    "0x6f18afa0"
   ]
  ],
  "0x6f214a20": [
   [
    "0x6f214a47",
    "0x6f771125"
   ],
   [
    "0x6f214a62",
    "0x6f215470"
   ],
   [
    "0x6f214a73",
    "0x6f18b240"
   ],
   [
    "0x6f214a89",
    "0x6f771125"
   ],
   [
    "0x6f214aa5",
    "0x6f18b190"
   ],
   [
    "0x6f214ab1",
    "0x6f771125"
   ]
  ],
  "0x6f2b0070": [
   [
    "0x6f2b0098",
    "0x6f18afa0"
   ],
   [
    "0x6f2b00c4",
    "0x6f18b190"
   ],
   [
    "0x6f2b00d9",
    "0x6f120682"
   ]
  ],
  "0x6f7022b0": [
   [
    "0x6f7022c9",
    "0x6f701dd0"
   ],
   [
    "0x6f7022d9",
    "0x6f701dd0"
   ],
   [
    "0x6f7022e9",
    "0x6f701dd0"
   ]
  ],
  "0x6f02aaf0": [
   [
    "0x6f02ab24",
    "0x6f021fb0"
   ],
   [
    "0x6f02ab43",
    "0x6f022250"
   ],
   [
    "0x6f02ab61",
    "0x6f0221d0"
   ]
  ],
  "0x6f02ac00": [
   [
    "0x6f02ac1a",
    "0x6f021fb0"
   ],
   [
    "0x6f02ac39",
    "0x6f022250"
   ],
   [
    "0x6f02ac52",
    "0x6f022080"
   ]
  ],
  "0x6f324d80": [
   [
    "0x6f324da2",
    "0x6f021fb0"
   ],
   [
    "0x6f324dad",
    "0x6f022250"
   ],
   [
    "0x6f324dbd",
    "0x6f022010"
   ],
   [
    "0x6f324dca",
    "0x6f771125"
   ],
   [
    "0x6f324dd5",
    "0x6f68ea50"
   ],
   [
    "0x6f324de8",
    "0x6f696500"
   ],
   [
    "0x6f324e00",
    "0x6f697ea0"
   ],
   [
    "0x6f324e0e",
    "0x6f690a80"
   ],
   [
    "0x6f324e1b",
    "0x6f771125"
   ],
   [
    "0x6f324e26",
    "0x6f68eae0"
   ],
   [
    "0x6f324e36",
    "0x6f696500"
   ],
   [
    "0x6f324e3f",
    "0x6f68ec90"
   ],
   [
    "0x6f324e4f",
    "0x6f696500"
   ],
   [
    "0x6f324e58",
    "0x6f68ec00"
   ],
   [
    "0x6f324e68",
    "0x6f696500"
   ],
   [
    "0x6f324e71",
    "0x6f68ed20"
   ],
   [
    "0x6f324e81",
    "0x6f696500"
   ],
   [
    "0x6f324ea1",
    "0x6f321030"
   ],
   [
    "0x6f324ecd",
    "0x6f18b030"
   ],
   [
    "0x6f324ee0",
    "0x6f771125"
   ]
  ],
  "0x6f324f20": [
   [
    "0x6f324f42",
    "0x6f021fb0"
   ],
   [
    "0x6f324f4d",
    "0x6f022250"
   ],
   [
    "0x6f324f5d",
    "0x6f022080"
   ],
   [
    "0x6f324f6a",
    "0x6f771125"
   ],
   [
    "0x6f324f75",
    "0x6f68ea50"
   ],
   [
    "0x6f324f88",
    "0x6f696500"
   ],
   [
    "0x6f324fa0",
    "0x6f697ea0"
   ],
   [
    "0x6f324fae",
    "0x6f690aa0"
   ],
   [
    "0x6f324fbb",
    "0x6f771125"
   ],
   [
    "0x6f324fc6",
    "0x6f68eae0"
   ],
   [
    "0x6f324fd6",
    "0x6f696500"
   ],
   [
    "0x6f324fdf",
    "0x6f68ec90"
   ],
   [
    "0x6f324fef",
    "0x6f696500"
   ],
   [
    "0x6f324ff8",
    "0x6f68ec00"
   ],
   [
    "0x6f325008",
    "0x6f696500"
   ],
   [
    "0x6f325011",
    "0x6f68ed20"
   ],
   [
    "0x6f325021",
    "0x6f696500"
   ],
   [
    "0x6f325041",
    "0x6f321030"
   ],
   [
    "0x6f32506d",
    "0x6f18aff0"
   ],
   [
    "0x6f325080",
    "0x6f771125"
   ]
  ]
 },
 "doc_needles": [
  [
   "docs/evidence/e0334.md",
   "16 宿主族中 14 个读壳穷尽普查"
  ],
  [
   "docs/evidence/e0333.md",
   "0x6f0221d0"
  ],
  [
   "docs/evidence/e0337.md",
   "CMiscCustom 单例"
  ],
  [
   "docs/evidence/e0134.md",
   "6f18b190=文件系统句柄查询"
  ],
  [
   "docs/evidence/e0191.md",
   "FUN_6f18b190(\"OpenCinematic\",2)"
  ],
  [
   "docs/evidence/e0302.md",
   "0x6f120682＝`jmp [0x6f94e6b4]`＝**Storm.dll!Ordinal_509**"
  ],
  [
   "evidence/summaries/hudbd-backdrop-skin.txt",
   "查询链 FUN_6f325090"
  ],
  [
   "evidence/summaries/e0310-e0309-e0308-e0247-closure.txt",
   "0x6f326450 ProfileMgr_FindRecord"
  ],
  [
   "docs/evidence/e0333.md",
   "call 0x6f021fb0"
  ],
  [
   "docs/evidence/e0223.md",
   "FUN_6f021fb0` 管理器"
  ]
 ]
}''')

lines = []


def A(s):
    lines.append(s)


check("S0 目标哈希（PIN.dll_sha vs live）", dll_sha == P["dll_sha"])
check("S0 PE 头 image base", base == 0x6F000000)

A("== BATTLE-VTDOM8-EV 摘要（R647＝R646 节沿留①②打包＝中体 5 件逐句全录＋大件 4 件 own-body 逐句）==")
A("Game.dll sha256 " + dll_sha + "（动前实跑一致）＝零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates")
A("join 基准＝R646 VTDOM7-EV PIN（10 件 extent/census/出站谱机读提取零手抄）＋E-0334（16 宿主族既档）＋E-0134/E-0191（0x6f18b190 caller 语境）＋E-0223/E-0264/E-0333/E-0337（0x6f02 读壳族既档）＋e0310 closure（0x6f326450 系既档）＝骨架引用即闭零重证·业务语义不猜")

A("")
A("== 面① 中体 5 件全 SEQ live==PIN ==")
mid_ok = True
for key in P["mid"]:
    bp = body_pin(int(key, 16))
    seq = [[hex(a), t] for a, s, t in bp["ins"]]
    ok = seq == P["seqs"][key]
    mid_ok = mid_ok and ok
    ext = {f: bp[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
    pe = {k: P["extents"][key][k] for k in ext}
    ok_ext = ext == pe
    check(f"S1 {key} {P['extents'][key]['bytes']}B/{P['extents'][key]['count']} 全 SEQ {len(seq)} 条 live==PIN", ok and ok_ext)
check("S1 中体 5 件逐句全录全过", mid_ok)
A("中体 5 件全 SEQ live==PIN 逐位恒等＝280 条全录（60+62+55+63+40）＝extent 零漂移 join R646 PIN＝逐句叙事见面③")

A("")
A("== 面② 大件 4 件全 SEQ live==PIN ==")
big_ok = True
for key in P["big"]:
    bp = body_pin(int(key, 16))
    seq = [[hex(a), t] for a, s, t in bp["ins"]]
    ok = seq == P["seqs"][key]
    big_ok = big_ok and ok
    ext = {f: bp[f] for f in ("bytes", "count", "boundary", "sha", "head8", "pre_cc")}
    pe = {k: P["extents"][key][k] for k in ext}
    ok_ext = ext == pe
    check(f"S2 {key} {P['extents'][key]['bytes']}B/{P['extents'][key]['count']} 全 SEQ {len(seq)} 条 live==PIN", ok and ok_ext)
check("S2 大件 4 件逐句全录全过", big_ok)
A("大件 4 件全 SEQ live==PIN 逐位恒等＝435 条全录（82+103+125+125）＝extent 零漂移 join R646 PIN＝逐句叙事见面④")

A("")
A("== 面③ 中体逐件叙事 ==")
A("**0x6f02a160 142B/60＝CustomSkin 优先域 int 取值变体**＝序言（sub esp,8/callee-save×3/edi=ecx=域对象·esi=edx=键串）＝域查臂 {mov ecx,0xd→call 0x6f04efb0 TLS 0xd→call 0x6f021fb0 管理器→cmp [ebx+4]/[ebx+8] 双零门→call 0x6f022250(ecx=域对象,edi=节,esi=键) 域查→test/je miss→push [ebp+8]/push esi/edi→call 0x6f022080 int 取值→ret 4}＝偏好臂 {mov ebx,[ebp-8] TLS 会话→[ebx+4] 非零→call 0x6f18b1a0 偏好查→test/je fallback→0x6f18aff0 偏好取值→返}＝fallback {call 0x6f18aff0(ecx=[ebx],edx=edi,esi=键,out=[ebp-4])}＝双出口 ret 4（域 int 值/偏好 int 值）＝E-0337 双源取值叙事同族承（0x6f022080 int 取值·0x6f18b1a0/0x6f18aff0 偏好读）＝E-0334 16 宿主族同带承")
A("**0x6f02b2a0 129B/62＝同族取值变体二（022450 形）**＝序言同构（edi=ecx/esi=edx）＝域查臂 {TLS→mgr→双零门→022250→命中→call 0x6f022450（取值·hudbd 查询链既档语境承）→ret}＝偏好臂 {[ebx+4] 门→0x6f18b1a0 查→0x6f18afa0 取值→ret｜fallback [ebx]→0x6f18afa0→ret}＝2 出口 ret＝022450 取值变体（R645 面①既档语境承）＝业务语义 UNPROVEN")
A("**0x6f214a20 154B/55＝0x6f18b190 节读宿主一＝重试环域读体**＝GS cookie 序言（[0x6fb6a774] xor ebp）＝[edi+0x484]==0 门（站 0x6f214a36）→空返臂 GS→ret＝重试环 {esi 0..2→push esi(0)/push 0x104/lea eax,[ebp-0x108]→call 0x6f215470（站 0x6f214a62）→mov ecx,[edi+0x484]→call 0x6f18b240（站 0x6f214a73）→test eax→jne 命中→inc esi/cmp 2/jb 回环}＝命中臂 {mov ecx,[edi+0x484]→lea edx,[ebp-0x108]→push 0→**push 0x6f96fc38（节键名串指针）→call 0x6f18b190（站 0x6f214aa5·E-0191 节读语境承）**→GS check→ret}＝GS check×3 全站（0x6f214a47/0x6f214a89/0x6f214ab1·crates FN_GS_CHECK 单源 join）＝0x6f96fc38 节键名串＝域键 UNPROVEN（不猜）")
A("**0x6f2b0070 152B/63＝strnicmp 查找宿主二＝批量匹配计数器**＝序言（ebx=[ebp+8]=键串·ecx=eax=域对象 [ebp-4]）＝null/空串门（test ebx→je 空返/cmp byte [ebx],0→je）＝前置 {mov ecx,[eax+0x408]→mov edx,0x6f96fc8c→push 0x6f96fc94→call 0x6f18afa0（站 0x6f2b0098）→[ebp+8]=eax 返值}＝环 {esi 0..[ebp+8]→mov ecx,[eax+0x408]→call 0x6f18b190（站 0x6f2b00c4·E-0191 语境承）→test/je→cmp byte [eax],0/je→**push 0x7fffffff/push eax/push ebx→call 0x6f120682（站 0x6f2b00d9＝Storm!509 strnicmp·E-0302 既档承）**→test/je→inc edi（匹配计数）}＝命中返 edi/miss 返 0＝业务语义（批量匹配计数的调用语境）UNPROVEN")
A("**0x6f7022b0 106B/40＝三连 float 读取写入器**＝序言（esi=[ebp+0xc]＝索引/ebx=edx＝容器基/edi=[ebp+8]）＝三连 call 0x6f701dd0（站 0x6f7022c9/d9/e9·edx=edi 容器/push esi·esi+1·esi+2＝连续索引/fstp float 返回×3）＝**movss [eax]/[eax+4]/[eax+8] 三写**（eax=[ebp-4]＝ecx 目标·float ×3 from [ebp+0xc]/[ebp+8]/[ebp-8]）＝ret 8（2 栈参清栈）＝三 float 值写入形（业务语义＝向量三分量写入 UNPROVEN·不猜）")

A("")
A("== 面④ 大件逐件叙事 ==")
A("**0x6f02aaf0 272B/82＝float[10] 表读出器（无 cookie 裸 ret 形）**＝序言（ebx=edx 索引→cmp 0xa→cmovae 9＝索引钳制）＝**ucomiss xmm0/[0x6fbb81d0]→jp 快路**（[0x6fbb8160] 已装＝float 表基）＝已装臂 {call 0x6f021fb0→mgr→双零门→**022250(节 0x6f951b14/键 0x6f951f7c)→命中→0221d0 十元环**（esi 0..9→push esi/push 键/节→0221d0→mov [esi*4+0x6fbb8160]＝**float 十元装填**）→返 [ebx*4+0x6fbb8160]}＝miss 臂 {[0x6fbb8110..34]→[0x6fbb8160..84] **十元 BSS 缺省拷**（mov eax,[src]→mov [dst]×10）→返 [ebx*4+0x6fbb8160]}＝2 出口 ret＝0221d0 十元装填＝E-0333『0x6f0221d0 十元装填循环→工作缓存 0x6fbb8138→[ebx*4+缓存] 取行』同族承（本件缓存 0x6fbb8160）＝节/键串 VA {0x6f951b14/0x6f951f7c}＝域键 UNPROVEN")
A("**0x6f02ac00 357B/103＝int[10] 表读出器（push ebx 起手裸 ret 形）**＝ebx=ecx 索引→cmp 0xa→jb/ret（越界返 0）＝**[0x6fb59310]==-1 门**（站 0x6f02ac0c→jne 已装）＝已装臂 {call 0x6f021fb0→mgr→双零门→022250(节 0x6f951b14/键 0x6f951f60)→命中→**022080 十元环**（esi 0..9→022080→mov [esi*4+0x6fb59310]＝int 十元装填）→返 [ebx*4+0x6fb59310]}＝miss 臂 {[0x6fb592f0] 计数门→cmp 1/cmovbe→**cmovbe+lea [eax+eax*4]＋[eax*8+0x6f951e40..50] 五对拷→[0x6fb59310..20]**＝BSS 缺省五对拷（每对 [eax*8+VA]→[0x6fb593XX]）→返}＝2 出口 ret＝E-0334 读原语族同族承＝节/键串 VA {0x6f951b14/0x6f951f60}＝域键 UNPROVEN")
A("**0x6f324d80 363B/125＝五 getter 回退链变体一（同构对 0x6f3251f0 系）**＝序言 cookie＋callee-save 三参寄存器装载（VTDOM4 五段叙事同族）＝域查前置（call 0x6f323b90＝CustomSkin 域门读）→域查臂 {0x6f022250 域查→命中→**call 0x6f022010（取值·差异对 A·vs f20 用 022080）**→GS check→ret 0xc}＝miss 回环 {call 0x6f021fb0→二查 022250→jne 回环}＝五 getter 回退链 {call 0x6f68ea50（CAbilityCustomData getter）→call 0x6f696500（null 守卫门）→**call 0x6f697ea0（setter·R635 census 站 0x6f324e00 承）→call 0x6f690a80（查·差异对 B·vs f20 用 690aa0）**→call 0x6f68eae0→0x6f696500→0x6f68ec90→0x6f696500→0x6f68ec00→0x6f696500→0x6f68ed20→0x6f696500→**call 0x6f321030（格式回落）→call 0x6f18b030（兜底·差异对 C·vs f20 用 18aff0）**→GS check→ret 0xc}＝R635 setter census 十站承 join（0x6f324e00∈d80）＝业务语义 UNPROVEN")
A("**0x6f324f20 363B/125＝同构变体二（差异三对反形）**＝序言/callees 谱机械合（R646 S4 差集断言承）＝域查臂 {**call 0x6f022080（差异对 A 反形）**→GS→ret}＝五 getter 回退链 {0x6f68ea50→0x6f696500→0x6f697ea0→**call 0x6f690aa0（差异对 B 反形）**→0x6f68eae0→…→0x6f321030→**call 0x6f18aff0（差异对 C 反形）**→GS→ret}＝R635 setter census 十站承 join（0x6f324fa0∈f20）＝E-0294 六 getter 表第 6/7 查询变体语境承＝业务语义 UNPROVEN")

A("")
A("== 承档引用 containment（运行期逐条机读） ==")
for rel, nd in P["doc_needles"]:
    d = open(ROOT + "/" + rel, "rb").read().decode("utf-8")
    check(f"S3 承档 {rel} ⊃ {nd[:44]}…", nd in d)

A("")
A("== 沿留移交（R648 起·按需域窗） ==")
A("①中体/大件业务语义（数字性判定/float 表/int 表/五 getter 回退链的调用语境）＝UNPROVEN 承（域词不猜·另刀）②0x6f022160/0x6f022250 全 caller 谱＝menu 线挂账承不自取③两体运行期入口通道他机承原样④R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R646 节沿留①②就此闭合（中体 5 件 280 条全录＋大件 4 件 435 条全录＝715 条逐位恒等·落档不落码）**")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_vtdom8_ev.py（builder .local/vtdom-ev-r640/ recon7→facts7→gen_probe8 自 Game.dll 机械读数注入零手抄·不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"VTDOM8" not in _old:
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
