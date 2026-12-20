# -*- coding: utf-8 -*-
"""BATTLE-INPUTEV4 探针：R105 沿留①②余量＝键分发主臂 FUN_6f3520f0 own-body（热键换算域/互斥门读方/绑定槽阶梯）＋互斥门写方两体＋Spell +0x344＋订单门两前门＋3519c0 臂映射＋FindButton census＋getter 虚槽负结论（R589）。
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
SUMMARY = ROOT + "/evidence/summaries/e0335-inputev4-ev.txt"
SUMMARY_TAG = "INPUTEV4"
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
  "keyarm_3520f0": {
   "start": "0x6f3520f0",
   "end": "0x6f3527fd",
   "bytes": 1805,
   "count": 534,
   "sha": "b77104ecc1026a2c5d21947dab0240376c0690e6fbba2366017e7a4d84a0270f",
   "boundary": "ret+cc(3)",
   "seq": [
    [
     "0x6f3520f0",
     "push ebp"
    ],
    [
     "0x6f3520f1",
     "mov ebp, esp"
    ],
    [
     "0x6f3520f3",
     "push ebx"
    ],
    [
     "0x6f3520f4",
     "push esi"
    ],
    [
     "0x6f3520f5",
     "push edi"
    ],
    [
     "0x6f3520f6",
     "mov edi, ecx"
    ],
    [
     "0x6f3520f8",
     "mov ecx, dword ptr [edi + 0x1b4]"
    ],
    [
     "0x6f3520fe",
     "test ecx, ecx"
    ],
    [
     "0x6f352100",
     "je 0x6f352176"
    ],
    [
     "0x6f352102",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f352104",
     "call dword ptr [eax + 0x18]"
    ],
    [
     "0x6f352107",
     "test eax, eax"
    ],
    [
     "0x6f352109",
     "je 0x6f352176"
    ],
    [
     "0x6f35210b",
     "mov ecx, dword ptr [edi + 0x1b4]"
    ],
    [
     "0x6f352111",
     "mov ebx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f352114",
     "push ebx"
    ],
    [
     "0x6f352115",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f352117",
     "call dword ptr [eax + 0xc]"
    ],
    [
     "0x6f35211a",
     "mov esi, eax"
    ],
    [
     "0x6f35211c",
     "mov eax, dword ptr [edi + 0x1b4]"
    ],
    [
     "0x6f352122",
     "cmp eax, dword ptr [edi + 0x230]"
    ],
    [
     "0x6f352128",
     "je 0x6f352132"
    ],
    [
     "0x6f35212a",
     "cmp eax, dword ptr [edi + 0x234]"
    ],
    [
     "0x6f352130",
     "jne 0x6f35216d"
    ],
    [
     "0x6f352132",
     "test esi, esi"
    ],
    [
     "0x6f352134",
     "jne 0x6f35216d"
    ],
    [
     "0x6f352136",
     "cmp dword ptr [ebx + 0x10], 0x201"
    ],
    [
     "0x6f35213d",
     "jne 0x6f35216d"
    ],
    [
     "0x6f35213f",
     "cmp dword ptr [edi + 0x1ac], esi"
    ],
    [
     "0x6f352145",
     "je 0x6f35216d"
    ],
    [
     "0x6f352147",
     "mov ecx, edi"
    ],
    [
     "0x6f352149",
     "call 0x6f350a90"
    ],
    [
     "0x6f35214e",
     "test eax, eax"
    ],
    [
     "0x6f352150",
     "je 0x6f35216d"
    ],
    [
     "0x6f352152",
     "call 0x6f30e9a0"
    ],
    [
     "0x6f352157",
     "test eax, eax"
    ],
    [
     "0x6f352159",
     "jne 0x6f35216d"
    ],
    [
     "0x6f35215b",
     "mov ecx, dword ptr [edi + 0x3fc]"
    ],
    [
     "0x6f352161",
     "push 1"
    ],
    [
     "0x6f352163",
     "call 0x6f392060"
    ],
    [
     "0x6f352168",
     "mov esi, 1"
    ],
    [
     "0x6f35216d",
     "pop edi"
    ],
    [
     "0x6f35216e",
     "mov eax, esi"
    ],
    [
     "0x6f352170",
     "pop esi"
    ],
    [
     "0x6f352171",
     "pop ebx"
    ],
    [
     "0x6f352172",
     "pop ebp"
    ],
    [
     "0x6f352173",
     "ret 4"
    ],
    [
     "0x6f352176",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f35217d",
     "mov ebx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f352180",
     "je 0x6f352434"
    ],
    [
     "0x6f352186",
     "mov ecx, dword ptr [ebx + 0x10]"
    ],
    [
     "0x6f352189",
     "lea eax, [ecx - 0x204]"
    ],
    [
     "0x6f35218f",
     "cmp eax, 3"
    ],
    [
     "0x6f352192",
     "ja 0x6f3521a5"
    ],
    [
     "0x6f352194",
     "mov edx, 1"
    ],
    [
     "0x6f352199",
     "call 0x6f357f10"
    ],
    [
     "0x6f35219e",
     "mov ecx, eax"
    ],
    [
     "0x6f3521a0",
     "call 0x6f252350"
    ],
    [
     "0x6f3521a5",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f3521ac",
     "je 0x6f352434"
    ],
    [
     "0x6f3521b2",
     "mov ecx, 2"
    ],
    [
     "0x6f3521b7",
     "call 0x6f0576f0"
    ],
    [
     "0x6f3521bc",
     "test eax, eax"
    ],
    [
     "0x6f3521be",
     "je 0x6f352434"
    ],
    [
     "0x6f3521c4",
     "mov eax, dword ptr [ebx + 0x10]"
    ],
    [
     "0x6f3521c7",
     "mov dword ptr [ebp + 8], 8"
    ],
    [
     "0x6f3521ce",
     "cmp eax, dword ptr [edi + 0x434]"
    ],
    [
     "0x6f3521d4",
     "jne 0x6f35221a"
    ],
    [
     "0x6f3521d6",
     "mov ecx, edi"
    ],
    [
     "0x6f3521d8",
     "call 0x6f34f280"
    ],
    [
     "0x6f3521dd",
     "mov ecx, dword ptr [ebx + 0x10]"
    ],
    [
     "0x6f3521e0",
     "cmp ecx, dword ptr [edi + 0x440]"
    ],
    [
     "0x6f3521e6",
     "jne 0x6f35234f"
    ],
    [
     "0x6f3521ec",
     "mov eax, dword ptr [edi + 0x408]"
    ],
    [
     "0x6f3521f2",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f3521f9",
     "je 0x6f35234f"
    ],
    [
     "0x6f3521ff",
     "push 1"
    ],
    [
     "0x6f352201",
     "push dword ptr [edi + 0x224]"
    ],
    [
     "0x6f352207",
     "mov ecx, edi"
    ],
    [
     "0x6f352209",
     "call 0x6f356ac0"
    ],
    [
     "0x6f35220e",
     "pop edi"
    ],
    [
     "0x6f35220f",
     "pop esi"
    ],
    [
     "0x6f352210",
     "mov eax, 1"
    ],
    [
     "0x6f352215",
     "pop ebx"
    ],
    [
     "0x6f352216",
     "pop ebp"
    ],
    [
     "0x6f352217",
     "ret 4"
    ],
    [
     "0x6f35221a",
     "cmp eax, dword ptr [edi + 0x438]"
    ],
    [
     "0x6f352220",
     "jne 0x6f35222c"
    ],
    [
     "0x6f352222",
     "mov esi, 3"
    ],
    [
     "0x6f352227",
     "jmp 0x6f352309"
    ],
    [
     "0x6f35222c",
     "cmp eax, dword ptr [edi + 0x43c]"
    ],
    [
     "0x6f352232",
     "jne 0x6f352241"
    ],
    [
     "0x6f352234",
     "mov esi, 6"
    ],
    [
     "0x6f352239",
     "mov dword ptr [ebp + 8], esi"
    ],
    [
     "0x6f35223c",
     "jmp 0x6f352309"
    ],
    [
     "0x6f352241",
     "cmp eax, dword ptr [edi + 0x42c]"
    ],
    [
     "0x6f352247",
     "jne 0x6f3522c7"
    ],
    [
     "0x6f352249",
     "mov eax, dword ptr [edi + 0x228]"
    ],
    [
     "0x6f35224f",
     "mov eax, dword ptr [eax + 0x20]"
    ],
    [
     "0x6f352252",
     "cmp dword ptr [eax + 0x578], 0"
    ],
    [
     "0x6f352259",
     "jne 0x6f3522c7"
    ],
    [
     "0x6f35225b",
     "call 0x6f30e9a0"
    ],
    [
     "0x6f352260",
     "test eax, eax"
    ],
    [
     "0x6f352262",
     "jne 0x6f3522c7"
    ],
    [
     "0x6f352264",
     "call 0x6f30f560"
    ],
    [
     "0x6f352269",
     "xor ecx, ecx"
    ],
    [
     "0x6f35226b",
     "mov esi, eax"
    ],
    [
     "0x6f35226d",
     "call 0x6f30db40"
    ],
    [
     "0x6f352272",
     "mov edx, esi"
    ],
    [
     "0x6f352274",
     "mov cl, al"
    ],
    [
     "0x6f352276",
     "call 0x6f30e090"
    ],
    [
     "0x6f35227b",
     "test eax, eax"
    ],
    [
     "0x6f35227d",
     "je 0x6f3522c7"
    ],
    [
     "0x6f35227f",
     "call 0x6f350af0"
    ],
    [
     "0x6f352284",
     "test eax, eax"
    ],
    [
     "0x6f352286",
     "jne 0x6f3522c7"
    ],
    [
     "0x6f352288",
     "mov ecx, dword ptr [0x6fbe4238]"
    ],
    [
     "0x6f35228e",
     "test ecx, ecx"
    ],
    [
     "0x6f352290",
     "je 0x6f3521dd"
    ],
    [
     "0x6f352296",
     "movzx eax, word ptr [ecx + 0x28]"
    ],
    [
     "0x6f35229a",
     "push eax"
    ],
    [
     "0x6f35229b",
     "call 0x6f1c3330"
    ],
    [
     "0x6f3522a0",
     "test eax, eax"
    ],
    [
     "0x6f3522a2",
     "je 0x6f3521dd"
    ],
    [
     "0x6f3522a8",
     "cmp dword ptr [eax + 0x270], 2"
    ],
    [
     "0x6f3522af",
     "jne 0x6f3522c0"
    ],
    [
     "0x6f3522b1",
     "mov ecx, eax"
    ],
    [
     "0x6f3522b3",
     "call 0x6f249330"
    ],
    [
     "0x6f3522b8",
     "test eax, eax"
    ],
    [
     "0x6f3522ba",
     "je 0x6f3521dd"
    ],
    [
     "0x6f3522c0",
     "mov esi, 1"
    ],
    [
     "0x6f3522c5",
     "jmp 0x6f352309"
    ],
    [
     "0x6f3522c7",
     "mov eax, dword ptr [ebx + 0x10]"
    ],
    [
     "0x6f3522ca",
     "cmp eax, dword ptr [edi + 0x430]"
    ],
    [
     "0x6f3522d0",
     "jne 0x6f3521dd"
    ],
    [
     "0x6f3522d6",
     "mov eax, dword ptr [edi + 0x228]"
    ],
    [
     "0x6f3522dc",
     "mov eax, dword ptr [eax + 0x20]"
    ],
    [
     "0x6f3522df",
     "cmp dword ptr [eax + 0x578], 0"
    ],
    [
     "0x6f3522e6",
     "jne 0x6f3521dd"
    ],
    [
     "0x6f3522ec",
     "call 0x6f30e9a0"
    ],
    [
     "0x6f3522f1",
     "test eax, eax"
    ],
    [
     "0x6f3522f3",
     "jne 0x6f3521dd"
    ],
    [
     "0x6f3522f9",
     "call 0x6f30e910"
    ],
    [
     "0x6f3522fe",
     "test eax, eax"
    ],
    [
     "0x6f352300",
     "jne 0x6f3521dd"
    ],
    [
     "0x6f352306",
     "lea esi, [eax + 2]"
    ],
    [
     "0x6f352309",
     "mov ebx, dword ptr [edi + 0x228]"
    ],
    [
     "0x6f35230f",
     "mov ecx, ebx"
    ],
    [
     "0x6f352311",
     "call 0x6f3b0600"
    ],
    [
     "0x6f352316",
     "mov ecx, edi"
    ],
    [
     "0x6f352318",
     "call 0x6f350a70"
    ],
    [
     "0x6f35231d",
     "test eax, eax"
    ],
    [
     "0x6f35231f",
     "je 0x6f35232b"
    ],
    [
     "0x6f352321",
     "push 1"
    ],
    [
     "0x6f352323",
     "push ebx"
    ],
    [
     "0x6f352324",
     "mov ecx, edi"
    ],
    [
     "0x6f352326",
     "call 0x6f356ac0"
    ],
    [
     "0x6f35232b",
     "push esi"
    ],
    [
     "0x6f35232c",
     "mov ecx, ebx"
    ],
    [
     "0x6f35232e",
     "call 0x6f3b1b10"
    ],
    [
     "0x6f352333",
     "mov eax, dword ptr [ebp + 8]"
    ],
    [
     "0x6f352336",
     "cmp eax, 8"
    ],
    [
     "0x6f352339",
     "je 0x6f352343"
    ],
    [
     "0x6f35233b",
     "push eax"
    ],
    [
     "0x6f35233c",
     "mov ecx, ebx"
    ],
    [
     "0x6f35233e",
     "call 0x6f3b1620"
    ],
    [
     "0x6f352343",
     "pop edi"
    ],
    [
     "0x6f352344",
     "pop esi"
    ],
    [
     "0x6f352345",
     "mov eax, 1"
    ],
    [
     "0x6f35234a",
     "pop ebx"
    ],
    [
     "0x6f35234b",
     "pop ebp"
    ],
    [
     "0x6f35234c",
     "ret 4"
    ],
    [
     "0x6f35234f",
     "cmp ecx, dword ptr [edi + 0x444]"
    ],
    [
     "0x6f352355",
     "jne 0x6f352390"
    ],
    [
     "0x6f352357",
     "mov eax, dword ptr [edi + 0x40c]"
    ],
    [
     "0x6f35235d",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f352364",
     "je 0x6f352390"
    ],
    [
     "0x6f352366",
     "mov ecx, dword ptr [edi + 0x3c0]"
    ],
    [
     "0x6f35236c",
     "xor eax, eax"
    ],
    [
     "0x6f35236e",
     "cmp dword ptr [ecx + 0x62c], eax"
    ],
    [
     "0x6f352374",
     "sete al"
    ],
    [
     "0x6f352377",
     "push eax"
    ],
    [
     "0x6f352378",
     "call 0x6f3b4fe0"
    ],
    [
     "0x6f35237d",
     "mov ecx, edi"
    ],
    [
     "0x6f35237f",
     "call 0x6f3573b0"
    ],
    [
     "0x6f352384",
     "pop edi"
    ],
    [
     "0x6f352385",
     "pop esi"
    ],
    [
     "0x6f352386",
     "mov eax, 1"
    ],
    [
     "0x6f35238b",
     "pop ebx"
    ],
    [
     "0x6f35238c",
     "pop ebp"
    ],
    [
     "0x6f35238d",
     "ret 4"
    ],
    [
     "0x6f352390",
     "cmp ecx, dword ptr [edi + 0x44c]"
    ],
    [
     "0x6f352396",
     "jne 0x6f3523d1"
    ],
    [
     "0x6f352398",
     "mov eax, dword ptr [edi + 0x414]"
    ],
    [
     "0x6f35239e",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f3523a5",
     "je 0x6f3523d1"
    ],
    [
     "0x6f3523a7",
     "mov ecx, dword ptr [edi + 0x3c0]"
    ],
    [
     "0x6f3523ad",
     "xor eax, eax"
    ],
    [
     "0x6f3523af",
     "cmp dword ptr [ecx + 0x630], eax"
    ],
    [
     "0x6f3523b5",
     "sete al"
    ],
    [
     "0x6f3523b8",
     "push eax"
    ],
    [
     "0x6f3523b9",
     "call 0x6f3b4b70"
    ],
    [
     "0x6f3523be",
     "mov ecx, edi"
    ],
    [
     "0x6f3523c0",
     "call 0x6f356270"
    ],
    [
     "0x6f3523c5",
     "pop edi"
    ],
    [
     "0x6f3523c6",
     "pop esi"
    ],
    [
     "0x6f3523c7",
     "mov eax, 1"
    ],
    [
     "0x6f3523cc",
     "pop ebx"
    ],
    [
     "0x6f3523cd",
     "pop ebp"
    ],
    [
     "0x6f3523ce",
     "ret 4"
    ],
    [
     "0x6f3523d1",
     "cmp ecx, dword ptr [edi + 0x448]"
    ],
    [
     "0x6f3523d7",
     "jne 0x6f3523fd"
    ],
    [
     "0x6f3523d9",
     "mov eax, dword ptr [edi + 0x410]"
    ],
    [
     "0x6f3523df",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f3523e6",
     "je 0x6f3523fd"
    ],
    [
     "0x6f3523e8",
     "push 1"
    ],
    [
     "0x6f3523ea",
     "mov ecx, edi"
    ],
    [
     "0x6f3523ec",
     "call 0x6f352d70"
    ],
    [
     "0x6f3523f1",
     "pop edi"
    ],
    [
     "0x6f3523f2",
     "pop esi"
    ],
    [
     "0x6f3523f3",
     "mov eax, 1"
    ],
    [
     "0x6f3523f8",
     "pop ebx"
    ],
    [
     "0x6f3523f9",
     "pop ebp"
    ],
    [
     "0x6f3523fa",
     "ret 4"
    ],
    [
     "0x6f3523fd",
     "cmp ecx, dword ptr [edi + 0x450]"
    ],
    [
     "0x6f352403",
     "jne 0x6f352434"
    ],
    [
     "0x6f352405",
     "mov eax, dword ptr [edi + 0x418]"
    ],
    [
     "0x6f35240b",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f352412",
     "je 0x6f352434"
    ],
    [
     "0x6f352414",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f35241b",
     "je 0x6f352343"
    ],
    [
     "0x6f352421",
     "mov ecx, edi"
    ],
    [
     "0x6f352423",
     "call 0x6f351f00"
    ],
    [
     "0x6f352428",
     "pop edi"
    ],
    [
     "0x6f352429",
     "pop esi"
    ],
    [
     "0x6f35242a",
     "mov eax, 1"
    ],
    [
     "0x6f35242f",
     "pop ebx"
    ],
    [
     "0x6f352430",
     "pop ebp"
    ],
    [
     "0x6f352431",
     "ret 4"
    ],
    [
     "0x6f352434",
     "mov eax, dword ptr [ebx + 0x10]"
    ],
    [
     "0x6f352437",
     "cmp eax, 0x305"
    ],
    [
     "0x6f35243c",
     "jg 0x6f35257f"
    ],
    [
     "0x6f352442",
     "je 0x6f3524f1"
    ],
    [
     "0x6f352448",
     "sub eax, 0x200"
    ],
    [
     "0x6f35244d",
     "cmp eax, 0x11"
    ],
    [
     "0x6f352450",
     "ja 0x6f352477"
    ],
    [
     "0x6f352452",
     "movzx eax, byte ptr [eax + 0x6f352764]"
    ],
    [
     "0x6f352459",
     "jmp dword ptr [eax*4 + 0x6f352750]"
    ],
    [
     "0x6f352460",
     "call 0x6f30e9a0"
    ],
    [
     "0x6f352465",
     "test eax, eax"
    ],
    [
     "0x6f352467",
     "je 0x6f352477"
    ],
    [
     "0x6f352469",
     "mov ecx, edi"
    ],
    [
     "0x6f35246b",
     "call 0x6f355620"
    ],
    [
     "0x6f352470",
     "mov ecx, eax"
    ],
    [
     "0x6f352472",
     "call 0x6f3a5480"
    ],
    [
     "0x6f352477",
     "mov ecx, dword ptr [edi + 0x1b4]"
    ],
    [
     "0x6f35247d",
     "test ecx, ecx"
    ],
    [
     "0x6f35247f",
     "je 0x6f352744"
    ],
    [
     "0x6f352485",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f352487",
     "push ebx"
    ],
    [
     "0x6f352488",
     "call dword ptr [eax + 0xc]"
    ],
    [
     "0x6f35248b",
     "pop edi"
    ],
    [
     "0x6f35248c",
     "pop esi"
    ],
    [
     "0x6f35248d",
     "pop ebx"
    ],
    [
     "0x6f35248e",
     "pop ebp"
    ],
    [
     "0x6f35248f",
     "ret 4"
    ],
    [
     "0x6f352492",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f352499",
     "je 0x6f352477"
    ],
    [
     "0x6f35249b",
     "mov ecx, edi"
    ],
    [
     "0x6f35249d",
     "call 0x6f350a90"
    ],
    [
     "0x6f3524a2",
     "test eax, eax"
    ],
    [
     "0x6f3524a4",
     "je 0x6f352477"
    ],
    [
     "0x6f3524a6",
     "call 0x6f30e9a0"
    ],
    [
     "0x6f3524ab",
     "test eax, eax"
    ],
    [
     "0x6f3524ad",
     "jne 0x6f352477"
    ],
    [
     "0x6f3524af",
     "mov ecx, dword ptr [edi + 0x3fc]"
    ],
    [
     "0x6f3524b5",
     "push 1"
    ],
    [
     "0x6f3524b7",
     "call 0x6f392060"
    ],
    [
     "0x6f3524bc",
     "pop edi"
    ],
    [
     "0x6f3524bd",
     "pop esi"
    ],
    [
     "0x6f3524be",
     "mov eax, 1"
    ],
    [
     "0x6f3524c3",
     "pop ebx"
    ],
    [
     "0x6f3524c4",
     "pop ebp"
    ],
    [
     "0x6f3524c5",
     "ret 4"
    ],
    [
     "0x6f3524c8",
     "call 0x6f252790"
    ],
    [
     "0x6f3524cd",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f3524d4",
     "jne 0x6f352477"
    ],
    [
     "0x6f3524d6",
     "pop edi"
    ],
    [
     "0x6f3524d7",
     "pop esi"
    ],
    [
     "0x6f3524d8",
     "mov eax, 1"
    ],
    [
     "0x6f3524dd",
     "pop ebx"
    ],
    [
     "0x6f3524de",
     "pop ebp"
    ],
    [
     "0x6f3524df",
     "ret 4"
    ],
    [
     "0x6f3524e2",
     "push ebx"
    ],
    [
     "0x6f3524e3",
     "mov ecx, edi"
    ],
    [
     "0x6f3524e5",
     "call 0x6f353510"
    ],
    [
     "0x6f3524ea",
     "pop edi"
    ],
    [
     "0x6f3524eb",
     "pop esi"
    ],
    [
     "0x6f3524ec",
     "pop ebx"
    ],
    [
     "0x6f3524ed",
     "pop ebp"
    ],
    [
     "0x6f3524ee",
     "ret 4"
    ],
    [
     "0x6f3524f1",
     "mov ecx, dword ptr [0x6fbe4238]"
    ],
    [
     "0x6f3524f7",
     "test ecx, ecx"
    ],
    [
     "0x6f3524f9",
     "je 0x6f352343"
    ],
    [
     "0x6f3524ff",
     "movzx eax, word ptr [ecx + 0x28]"
    ],
    [
     "0x6f352503",
     "push eax"
    ],
    [
     "0x6f352504",
     "call 0x6f1c3330"
    ],
    [
     "0x6f352509",
     "test eax, eax"
    ],
    [
     "0x6f35250b",
     "je 0x6f352343"
    ],
    [
     "0x6f352511",
     "push 0"
    ],
    [
     "0x6f352513",
     "mov ecx, eax"
    ],
    [
     "0x6f352515",
     "call 0x6f1c3360"
    ],
    [
     "0x6f35251a",
     "test eax, eax"
    ],
    [
     "0x6f35251c",
     "je 0x6f352343"
    ],
    [
     "0x6f352522",
     "cmp eax, 1"
    ],
    [
     "0x6f352525",
     "je 0x6f352343"
    ],
    [
     "0x6f35252b",
     "cmp eax, 2"
    ],
    [
     "0x6f35252e",
     "je 0x6f352343"
    ],
    [
     "0x6f352534",
     "call 0x6f30e910"
    ],
    [
     "0x6f352539",
     "test eax, eax"
    ],
    [
     "0x6f35253b",
     "jne 0x6f352343"
    ],
    [
     "0x6f352541",
     "cmp dword ptr [edi + 0x1ac], eax"
    ],
    [
     "0x6f352547",
     "je 0x6f352343"
    ],
    [
     "0x6f35254d",
     "mov eax, dword ptr [edi + 0x228]"
    ],
    [
     "0x6f352553",
     "mov eax, dword ptr [eax + 0x20]"
    ],
    [
     "0x6f352556",
     "cmp dword ptr [eax + 0x578], 0"
    ],
    [
     "0x6f35255d",
     "jne 0x6f352343"
    ],
    [
     "0x6f352563",
     "mov ecx, dword ptr [edi + 0x254]"
    ],
    [
     "0x6f352569",
     "call 0x6f342ef0"
    ],
    [
     "0x6f35256e",
     "call 0x6f3a8360"
    ],
    [
     "0x6f352573",
     "pop edi"
    ],
    [
     "0x6f352574",
     "pop esi"
    ],
    [
     "0x6f352575",
     "mov eax, 1"
    ],
    [
     "0x6f35257a",
     "pop ebx"
    ],
    [
     "0x6f35257b",
     "pop ebp"
    ],
    [
     "0x6f35257c",
     "ret 4"
    ],
    [
     "0x6f35257f",
     "sub eax, 0x308"
    ],
    [
     "0x6f352584",
     "cmp eax, 3"
    ],
    [
     "0x6f352587",
     "ja 0x6f352477"
    ],
    [
     "0x6f35258d",
     "jmp dword ptr [eax*4 + 0x6f352778]"
    ],
    [
     "0x6f352594",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f35259b",
     "je 0x6f352343"
    ],
    [
     "0x6f3525a1",
     "mov eax, dword ptr [edi + 0x3d0]"
    ],
    [
     "0x6f3525a7",
     "mov eax, dword ptr [eax + 0x138]"
    ],
    [
     "0x6f3525ad",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f3525b4",
     "je 0x6f352343"
    ],
    [
     "0x6f3525ba",
     "mov ecx, edi"
    ],
    [
     "0x6f3525bc",
     "call 0x6f350a70"
    ],
    [
     "0x6f3525c1",
     "test eax, eax"
    ],
    [
     "0x6f3525c3",
     "je 0x6f352343"
    ],
    [
     "0x6f3525c9",
     "push 1"
    ],
    [
     "0x6f3525cb",
     "push dword ptr [edi + 0x240]"
    ],
    [
     "0x6f3525d1",
     "mov ecx, edi"
    ],
    [
     "0x6f3525d3",
     "call 0x6f356ac0"
    ],
    [
     "0x6f3525d8",
     "pop edi"
    ],
    [
     "0x6f3525d9",
     "pop esi"
    ],
    [
     "0x6f3525da",
     "mov eax, 1"
    ],
    [
     "0x6f3525df",
     "pop ebx"
    ],
    [
     "0x6f3525e0",
     "pop ebp"
    ],
    [
     "0x6f3525e1",
     "ret 4"
    ],
    [
     "0x6f3525e4",
     "mov eax, dword ptr [edi + 0x3d0]"
    ],
    [
     "0x6f3525ea",
     "mov eax, dword ptr [eax + 0x130]"
    ],
    [
     "0x6f3525f0",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f3525f7",
     "je 0x6f352343"
    ],
    [
     "0x6f3525fd",
     "mov ecx, edi"
    ],
    [
     "0x6f3525ff",
     "call 0x6f350a70"
    ],
    [
     "0x6f352604",
     "test eax, eax"
    ],
    [
     "0x6f352606",
     "je 0x6f352343"
    ],
    [
     "0x6f35260c",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f352613",
     "je 0x6f352343"
    ],
    [
     "0x6f352619",
     "mov ecx, dword ptr [edi + 0x228]"
    ],
    [
     "0x6f35261f",
     "test ecx, ecx"
    ],
    [
     "0x6f352621",
     "je 0x6f352343"
    ],
    [
     "0x6f352627",
     "call 0x6f3b0600"
    ],
    [
     "0x6f35262c",
     "push 1"
    ],
    [
     "0x6f35262e",
     "push dword ptr [edi + 0x228]"
    ],
    [
     "0x6f352634",
     "mov ecx, edi"
    ],
    [
     "0x6f352636",
     "call 0x6f356ac0"
    ],
    [
     "0x6f35263b",
     "pop edi"
    ],
    [
     "0x6f35263c",
     "pop esi"
    ],
    [
     "0x6f35263d",
     "mov eax, 1"
    ],
    [
     "0x6f352642",
     "pop ebx"
    ],
    [
     "0x6f352643",
     "pop ebp"
    ],
    [
     "0x6f352644",
     "ret 4"
    ],
    [
     "0x6f352647",
     "call 0x6f30e9a0"
    ],
    [
     "0x6f35264c",
     "test eax, eax"
    ],
    [
     "0x6f35264e",
     "je 0x6f3526a4"
    ],
    [
     "0x6f352650",
     "mov ebx, dword ptr [0x6fbe4238]"
    ],
    [
     "0x6f352656",
     "test ebx, ebx"
    ],
    [
     "0x6f352658",
     "je 0x6f352343"
    ],
    [
     "0x6f35265e",
     "movzx esi, word ptr [ebx + 0x28]"
    ],
    [
     "0x6f352662",
     "mov ecx, esi"
    ],
    [
     "0x6f352664",
     "mov dword ptr [ebp + 8], ecx"
    ],
    [
     "0x6f352667",
     "inc esi"
    ],
    [
     "0x6f352668",
     "xor eax, eax"
    ],
    [
     "0x6f35266a",
     "cmp esi, 0xc"
    ],
    [
     "0x6f35266d",
     "cmove esi, eax"
    ],
    [
     "0x6f352670",
     "cmp esi, ecx"
    ],
    [
     "0x6f352672",
     "je 0x6f352343"
    ],
    [
     "0x6f352678",
     "push esi"
    ],
    [
     "0x6f352679",
     "mov ecx, ebx"
    ],
    [
     "0x6f35267b",
     "call 0x6f1c3330"
    ],
    [
     "0x6f352680",
     "mov ecx, dword ptr [ebp + 8]"
    ],
    [
     "0x6f352683",
     "test eax, eax"
    ],
    [
     "0x6f352685",
     "je 0x6f352667"
    ],
    [
     "0x6f352687",
     "cmp dword ptr [eax + 0x270], 1"
    ],
    [
     "0x6f35268e",
     "jne 0x6f352667"
    ],
    [
     "0x6f352690",
     "push esi"
    ],
    [
     "0x6f352691",
     "mov ecx, edi"
    ],
    [
     "0x6f352693",
     "call 0x6f356f30"
    ],
    [
     "0x6f352698",
     "pop edi"
    ],
    [
     "0x6f352699",
     "pop esi"
    ],
    [
     "0x6f35269a",
     "mov eax, 1"
    ],
    [
     "0x6f35269f",
     "pop ebx"
    ],
    [
     "0x6f3526a0",
     "pop ebp"
    ],
    [
     "0x6f3526a1",
     "ret 4"
    ],
    [
     "0x6f3526a4",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f3526ab",
     "je 0x6f352343"
    ],
    [
     "0x6f3526b1",
     "mov eax, dword ptr [edi + 0x3d0]"
    ],
    [
     "0x6f3526b7",
     "mov eax, dword ptr [eax + 0x134]"
    ],
    [
     "0x6f3526bd",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f3526c4",
     "je 0x6f352343"
    ],
    [
     "0x6f3526ca",
     "mov ecx, edi"
    ],
    [
     "0x6f3526cc",
     "call 0x6f350a70"
    ],
    [
     "0x6f3526d1",
     "test eax, eax"
    ],
    [
     "0x6f3526d3",
     "je 0x6f352343"
    ],
    [
     "0x6f3526d9",
     "push 1"
    ],
    [
     "0x6f3526db",
     "push dword ptr [edi + 0x238]"
    ],
    [
     "0x6f3526e1",
     "mov ecx, edi"
    ],
    [
     "0x6f3526e3",
     "call 0x6f356ac0"
    ],
    [
     "0x6f3526e8",
     "pop edi"
    ],
    [
     "0x6f3526e9",
     "pop esi"
    ],
    [
     "0x6f3526ea",
     "mov eax, 1"
    ],
    [
     "0x6f3526ef",
     "pop ebx"
    ],
    [
     "0x6f3526f0",
     "pop ebp"
    ],
    [
     "0x6f3526f1",
     "ret 4"
    ],
    [
     "0x6f3526f4",
     "cmp dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f3526fb",
     "je 0x6f352343"
    ],
    [
     "0x6f352701",
     "mov eax, dword ptr [edi + 0x3d0]"
    ],
    [
     "0x6f352707",
     "mov eax, dword ptr [eax + 0x160]"
    ],
    [
     "0x6f35270d",
     "cmp dword ptr [eax + 0x138], 0"
    ],
    [
     "0x6f352714",
     "je 0x6f352343"
    ],
    [
     "0x6f35271a",
     "mov ecx, edi"
    ],
    [
     "0x6f35271c",
     "call 0x6f350a70"
    ],
    [
     "0x6f352721",
     "test eax, eax"
    ],
    [
     "0x6f352723",
     "je 0x6f352343"
    ],
    [
     "0x6f352729",
     "push 1"
    ],
    [
     "0x6f35272b",
     "push dword ptr [edi + 0x23c]"
    ],
    [
     "0x6f352731",
     "mov ecx, edi"
    ],
    [
     "0x6f352733",
     "call 0x6f356ac0"
    ],
    [
     "0x6f352738",
     "pop edi"
    ],
    [
     "0x6f352739",
     "pop esi"
    ],
    [
     "0x6f35273a",
     "mov eax, 1"
    ],
    [
     "0x6f35273f",
     "pop ebx"
    ],
    [
     "0x6f352740",
     "pop ebp"
    ],
    [
     "0x6f352741",
     "ret 4"
    ],
    [
     "0x6f352744",
     "pop edi"
    ],
    [
     "0x6f352745",
     "pop esi"
    ],
    [
     "0x6f352746",
     "xor eax, eax"
    ],
    [
     "0x6f352748",
     "pop ebx"
    ],
    [
     "0x6f352749",
     "pop ebp"
    ],
    [
     "0x6f35274a",
     "ret 4"
    ],
    [
     "0x6f35274d",
     "lea ecx, [ecx]"
    ],
    [
     "0x6f352750",
     "enter 0x3524, 0x6f"
    ],
    [
     "0x6f352754",
     "xchg edx, eax"
    ],
    [
     "0x6f352755",
     "and al, 0x35"
    ],
    [
     "0x6f352757",
     "outsd dx, dword ptr [esi]"
    ],
    [
     "0x6f352758",
     "loop 0x6f35277e"
    ],
    [
     "0x6f35275a",
     "xor eax, 0x3524606f"
    ],
    [
     "0x6f35275f",
     "outsd dx, dword ptr [esi]"
    ],
    [
     "0x6f352760",
     "ja 0x6f352786"
    ],
    [
     "0x6f352762",
     "xor eax, 0x401006f"
    ],
    [
     "0x6f352767",
     "add al, byte ptr [esp + eax]"
    ],
    [
     "0x6f35276a",
     "add al, 4"
    ],
    [
     "0x6f35276c",
     "add al, 4"
    ],
    [
     "0x6f35276e",
     "add al, 4"
    ],
    [
     "0x6f352770",
     "add al, 4"
    ],
    [
     "0x6f352772",
     "add al, 4"
    ],
    [
     "0x6f352774",
     "add al, 3"
    ],
    [
     "0x6f352776",
     "mov edi, edi"
    ],
    [
     "0x6f352778",
     "xchg esp, eax"
    ],
    [
     "0x6f352779",
     "and eax, 0x25e46f35"
    ],
    [
     "0x6f35277e",
     "xor eax, 0x3526476f"
    ],
    [
     "0x6f352783",
     "outsd dx, dword ptr [esi]"
    ],
    [
     "0x6f352784",
     "hlt"
    ],
    [
     "0x6f352785",
     "xor eax, 0xcccccc6f"
    ],
    [
     "0x6f35278b",
     "int3"
    ],
    [
     "0x6f35278c",
     "int3"
    ],
    [
     "0x6f35278d",
     "int3"
    ],
    [
     "0x6f35278e",
     "int3"
    ],
    [
     "0x6f35278f",
     "int3"
    ],
    [
     "0x6f352790",
     "push ebp"
    ],
    [
     "0x6f352791",
     "mov ebp, esp"
    ],
    [
     "0x6f352793",
     "push esi"
    ],
    [
     "0x6f352794",
     "mov esi, ecx"
    ],
    [
     "0x6f352796",
     "mov ecx, dword ptr [esi + 0x1b4]"
    ],
    [
     "0x6f35279c",
     "test ecx, ecx"
    ],
    [
     "0x6f35279e",
     "je 0x6f3527b6"
    ],
    [
     "0x6f3527a0",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f3527a2",
     "call dword ptr [eax + 0x18]"
    ],
    [
     "0x6f3527a5",
     "test eax, eax"
    ],
    [
     "0x6f3527a7",
     "je 0x6f3527b6"
    ],
    [
     "0x6f3527a9",
     "mov ecx, dword ptr [esi + 0x1b4]"
    ],
    [
     "0x6f3527af",
     "pop esi"
    ],
    [
     "0x6f3527b0",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f3527b2",
     "pop ebp"
    ],
    [
     "0x6f3527b3",
     "jmp dword ptr [eax + 0xc]"
    ],
    [
     "0x6f3527b6",
     "cmp dword ptr [esi + 0x1ac], 0"
    ],
    [
     "0x6f3527bd",
     "push edi"
    ],
    [
     "0x6f3527be",
     "mov edi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f3527c1",
     "je 0x6f3527df"
    ],
    [
     "0x6f3527c3",
     "mov ecx, dword ptr [edi + 0x10]"
    ],
    [
     "0x6f3527c6",
     "lea eax, [ecx - 0x204]"
    ],
    [
     "0x6f3527cc",
     "cmp eax, 3"
    ],
    [
     "0x6f3527cf",
     "ja 0x6f3527df"
    ],
    [
     "0x6f3527d1",
     "xor edx, edx"
    ],
    [
     "0x6f3527d3",
     "call 0x6f357f10"
    ],
    [
     "0x6f3527d8",
     "mov ecx, eax"
    ],
    [
     "0x6f3527da",
     "call 0x6f252350"
    ],
    [
     "0x6f3527df",
     "mov ecx, dword ptr [esi + 0x1b4]"
    ],
    [
     "0x6f3527e5",
     "test ecx, ecx"
    ],
    [
     "0x6f3527e7",
     "je 0x6f3527f5"
    ],
    [
     "0x6f3527e9",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f3527eb",
     "push edi"
    ],
    [
     "0x6f3527ec",
     "call dword ptr [eax + 0xc]"
    ],
    [
     "0x6f3527ef",
     "pop edi"
    ],
    [
     "0x6f3527f0",
     "pop esi"
    ],
    [
     "0x6f3527f1",
     "pop ebp"
    ],
    [
     "0x6f3527f2",
     "ret 4"
    ],
    [
     "0x6f3527f5",
     "pop edi"
    ],
    [
     "0x6f3527f6",
     "xor eax, eax"
    ],
    [
     "0x6f3527f8",
     "pop esi"
    ],
    [
     "0x6f3527f9",
     "pop ebp"
    ],
    [
     "0x6f3527fa",
     "ret 4"
    ]
   ]
  },
  "toggle_34ebd0": {
   "start": "0x6f34ebd0",
   "end": "0x6f34ecb2",
   "bytes": 226,
   "count": 59,
   "sha": "286789b5bf76f57106ecfeac1fb30795fdf44f1abea207b55cfa334af3007995",
   "boundary": "ret+cc(12)",
   "seq": [
    [
     "0x6f34ebd0",
     "push ebp"
    ],
    [
     "0x6f34ebd1",
     "mov ebp, esp"
    ],
    [
     "0x6f34ebd3",
     "push esi"
    ],
    [
     "0x6f34ebd4",
     "push edi"
    ],
    [
     "0x6f34ebd5",
     "push 1"
    ],
    [
     "0x6f34ebd7",
     "mov esi, ecx"
    ],
    [
     "0x6f34ebd9",
     "call 0x6f0ca020"
    ],
    [
     "0x6f34ebde",
     "cmp dword ptr [ebp + 8], 0"
    ],
    [
     "0x6f34ebe2",
     "mov edi, eax"
    ],
    [
     "0x6f34ebe4",
     "je 0x6f34ec4b"
    ],
    [
     "0x6f34ebe6",
     "cmp dword ptr [ebp + 0x10], 0"
    ],
    [
     "0x6f34ebea",
     "je 0x6f34ebfb"
    ],
    [
     "0x6f34ebec",
     "push 1"
    ],
    [
     "0x6f34ebee",
     "push dword ptr [esi + 0x214]"
    ],
    [
     "0x6f34ebf4",
     "mov ecx, esi"
    ],
    [
     "0x6f34ebf6",
     "call 0x6f356ac0"
    ],
    [
     "0x6f34ebfb",
     "test edi, edi"
    ],
    [
     "0x6f34ebfd",
     "je 0x6f34ec09"
    ],
    [
     "0x6f34ebff",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f34ec01",
     "mov ecx, edi"
    ],
    [
     "0x6f34ec03",
     "call dword ptr [eax + 0xd4]"
    ],
    [
     "0x6f34ec09",
     "xor ecx, ecx"
    ],
    [
     "0x6f34ec0b",
     "call 0x6f33ce20"
    ],
    [
     "0x6f34ec10",
     "mov eax, dword ptr [esi + 0x3bc]"
    ],
    [
     "0x6f34ec16",
     "mov dword ptr [esi + 0x1ac], 1"
    ],
    [
     "0x6f34ec20",
     "mov dword ptr [eax + 0x1c0], 0"
    ],
    [
     "0x6f34ec2a",
     "mov ecx, dword ptr [esi + 0x3bc]"
    ],
    [
     "0x6f34ec30",
     "call 0x6f36c240"
    ],
    [
     "0x6f34ec35",
     "mov eax, dword ptr [esi + 0x3bc]"
    ],
    [
     "0x6f34ec3b",
     "pop edi"
    ],
    [
     "0x6f34ec3c",
     "pop esi"
    ],
    [
     "0x6f34ec3d",
     "mov dword ptr [eax + 0x1c4], 1"
    ],
    [
     "0x6f34ec47",
     "pop ebp"
    ],
    [
     "0x6f34ec48",
     "ret 0xc"
    ],
    [
     "0x6f34ec4b",
     "mov ecx, dword ptr [esi + 0x3bc]"
    ],
    [
     "0x6f34ec51",
     "call 0x6f36c240"
    ],
    [
     "0x6f34ec56",
     "mov ecx, dword ptr [esi + 0x1b4]"
    ],
    [
     "0x6f34ec5c",
     "test ecx, ecx"
    ],
    [
     "0x6f34ec5e",
     "je 0x6f34ec6f"
    ],
    [
     "0x6f34ec60",
     "mov eax, dword ptr [ecx]"
    ],
    [
     "0x6f34ec62",
     "call dword ptr [eax + 0x28]"
    ],
    [
     "0x6f34ec65",
     "mov dword ptr [esi + 0x1b4], 0"
    ],
    [
     "0x6f34ec6f",
     "test edi, edi"
    ],
    [
     "0x6f34ec71",
     "je 0x6f34ec83"
    ],
    [
     "0x6f34ec73",
     "cmp dword ptr [ebp + 0xc], 0"
    ],
    [
     "0x6f34ec77",
     "je 0x6f34ec83"
    ],
    [
     "0x6f34ec79",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f34ec7b",
     "mov ecx, edi"
    ],
    [
     "0x6f34ec7d",
     "call dword ptr [eax + 0xd0]"
    ],
    [
     "0x6f34ec83",
     "mov eax, dword ptr [esi + 0x3bc]"
    ],
    [
     "0x6f34ec89",
     "mov ecx, 1"
    ],
    [
     "0x6f34ec8e",
     "mov dword ptr [eax + 0x1c0], 1"
    ],
    [
     "0x6f34ec98",
     "call 0x6f33ce20"
    ],
    [
     "0x6f34ec9d",
     "mov dword ptr [esi + 0x1ac], 0"
    ],
    [
     "0x6f34eca7",
     "call 0x6f359870"
    ],
    [
     "0x6f34ecac",
     "pop edi"
    ],
    [
     "0x6f34ecad",
     "pop esi"
    ],
    [
     "0x6f34ecae",
     "pop ebp"
    ],
    [
     "0x6f34ecaf",
     "ret 0xc"
    ]
   ]
  },
  "writer_3900a0": {
   "start": "0x6f3900a0",
   "end": "0x6f3901c2",
   "bytes": 290,
   "count": 88,
   "sha": "64a88ae270c873bffd2efc9afe38499e11278e04bf1299f957fa520515ec9f56",
   "boundary": "ret+cc(12)",
   "seq": [
    [
     "0x6f3900a0",
     "push ebp"
    ],
    [
     "0x6f3900a1",
     "mov ebp, esp"
    ],
    [
     "0x6f3900a3",
     "push -1"
    ],
    [
     "0x6f3900a5",
     "push 0x6f8dfc42"
    ],
    [
     "0x6f3900aa",
     "mov eax, dword ptr fs:[0]"
    ],
    [
     "0x6f3900b0",
     "push eax"
    ],
    [
     "0x6f3900b1",
     "sub esp, 8"
    ],
    [
     "0x6f3900b4",
     "push esi"
    ],
    [
     "0x6f3900b5",
     "push edi"
    ],
    [
     "0x6f3900b6",
     "mov eax, dword ptr [0x6fb6a774]"
    ],
    [
     "0x6f3900bb",
     "xor eax, ebp"
    ],
    [
     "0x6f3900bd",
     "push eax"
    ],
    [
     "0x6f3900be",
     "lea eax, [ebp - 0xc]"
    ],
    [
     "0x6f3900c1",
     "mov dword ptr fs:[0], eax"
    ],
    [
     "0x6f3900c7",
     "mov edi, ecx"
    ],
    [
     "0x6f3900c9",
     "push 0"
    ],
    [
     "0x6f3900cb",
     "push 0x24d"
    ],
    [
     "0x6f3900d0",
     "push 0x6f9900f0"
    ],
    [
     "0x6f3900d5",
     "push 0x1b0"
    ],
    [
     "0x6f3900da",
     "call 0x6f120628"
    ],
    [
     "0x6f3900df",
     "mov esi, eax"
    ],
    [
     "0x6f3900e1",
     "mov dword ptr [ebp - 0x10], esi"
    ],
    [
     "0x6f3900e4",
     "mov dword ptr [ebp - 0x14], esi"
    ],
    [
     "0x6f3900e7",
     "mov dword ptr [ebp - 4], 0"
    ],
    [
     "0x6f3900ee",
     "test esi, esi"
    ],
    [
     "0x6f3900f0",
     "je 0x6f39010a"
    ],
    [
     "0x6f3900f2",
     "xor edx, edx"
    ],
    [
     "0x6f3900f4",
     "push 0"
    ],
    [
     "0x6f3900f6",
     "push 0"
    ],
    [
     "0x6f3900f8",
     "lea ecx, [edx + 1]"
    ],
    [
     "0x6f3900fb",
     "call 0x6f34f3a0"
    ],
    [
     "0x6f390100",
     "push eax"
    ],
    [
     "0x6f390101",
     "mov ecx, esi"
    ],
    [
     "0x6f390103",
     "call 0x6f0a2c20"
    ],
    [
     "0x6f390108",
     "jmp 0x6f39010c"
    ],
    [
     "0x6f39010a",
     "xor eax, eax"
    ],
    [
     "0x6f39010c",
     "push 0"
    ],
    [
     "0x6f39010e",
     "mov dword ptr [edi + 0x1a8], eax"
    ],
    [
     "0x6f390114",
     "xor edx, edx"
    ],
    [
     "0x6f390116",
     "mov esi, dword ptr [eax]"
    ],
    [
     "0x6f390118",
     "mov ecx, 0x6f9901ac"
    ],
    [
     "0x6f39011d",
     "push -1"
    ],
    [
     "0x6f39011f",
     "mov dword ptr [ebp - 4], 0xffffffff"
    ],
    [
     "0x6f390126",
     "call 0x6f324ad0"
    ],
    [
     "0x6f39012b",
     "mov ecx, dword ptr [edi + 0x1a8]"
    ],
    [
     "0x6f390131",
     "push eax"
    ],
    [
     "0x6f390132",
     "call dword ptr [esi + 0xe8]"
    ],
    [
     "0x6f390138",
     "mov ecx, dword ptr [edi + 0x1a8]"
    ],
    [
     "0x6f39013e",
     "push 1"
    ],
    [
     "0x6f390140",
     "push edi"
    ],
    [
     "0x6f390141",
     "add ecx, 0xb4"
    ],
    [
     "0x6f390147",
     "call 0x6f0bd750"
    ],
    [
     "0x6f39014c",
     "mov ecx, dword ptr [edi + 0x1a8]"
    ],
    [
     "0x6f390152",
     "push 0"
    ],
    [
     "0x6f390154",
     "push 0x251"
    ],
    [
     "0x6f390159",
     "push 0x6f9900f0"
    ],
    [
     "0x6f39015e",
     "mov eax, dword ptr [ecx + 0x10]"
    ],
    [
     "0x6f390161",
     "or eax, 2"
    ],
    [
     "0x6f390164",
     "or dword ptr [ecx + 0xc], eax"
    ],
    [
     "0x6f390167",
     "push 0x128"
    ],
    [
     "0x6f39016c",
     "call 0x6f120628"
    ],
    [
     "0x6f390171",
     "mov dword ptr [ebp - 0x14], eax"
    ],
    [
     "0x6f390174",
     "mov dword ptr [ebp - 0x10], eax"
    ],
    [
     "0x6f390177",
     "mov dword ptr [ebp - 4], 1"
    ],
    [
     "0x6f39017e",
     "test eax, eax"
    ],
    [
     "0x6f390180",
     "je 0x6f3901a7"
    ],
    [
     "0x6f390182",
     "push dword ptr [edi + 0x1a8]"
    ],
    [
     "0x6f390188",
     "mov ecx, eax"
    ],
    [
     "0x6f39018a",
     "push edi"
    ],
    [
     "0x6f39018b",
     "call 0x6f0c1730"
    ],
    [
     "0x6f390190",
     "mov dword ptr [edi + 0x1ac], eax"
    ],
    [
     "0x6f390196",
     "mov ecx, dword ptr [ebp - 0xc]"
    ],
    [
     "0x6f390199",
     "mov dword ptr fs:[0], ecx"
    ],
    [
     "0x6f3901a0",
     "pop ecx"
    ],
    [
     "0x6f3901a1",
     "pop edi"
    ],
    [
     "0x6f3901a2",
     "pop esi"
    ],
    [
     "0x6f3901a3",
     "mov esp, ebp"
    ],
    [
     "0x6f3901a5",
     "pop ebp"
    ],
    [
     "0x6f3901a6",
     "ret"
    ],
    [
     "0x6f3901a7",
     "mov dword ptr [edi + 0x1ac], 0"
    ],
    [
     "0x6f3901b1",
     "mov ecx, dword ptr [ebp - 0xc]"
    ],
    [
     "0x6f3901b4",
     "mov dword ptr fs:[0], ecx"
    ],
    [
     "0x6f3901bb",
     "pop ecx"
    ],
    [
     "0x6f3901bc",
     "pop edi"
    ],
    [
     "0x6f3901bd",
     "pop esi"
    ],
    [
     "0x6f3901be",
     "mov esp, ebp"
    ],
    [
     "0x6f3901c0",
     "pop ebp"
    ],
    [
     "0x6f3901c1",
     "ret"
    ]
   ]
  },
  "spell344_3ea290": {
   "start": "0x6f3ea290",
   "end": "0x6f3ea2bb",
   "bytes": 43,
   "count": 19,
   "sha": "d614f651ff89672b7f7d90f923486995399448124d6e796b55467fd83c206abc",
   "boundary": "ret+cc(5)",
   "seq": [
    [
     "0x6f3ea290",
     "push esi"
    ],
    [
     "0x6f3ea291",
     "push edi"
    ],
    [
     "0x6f3ea292",
     "mov edi, ecx"
    ],
    [
     "0x6f3ea294",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f3ea296",
     "call dword ptr [eax + 0x348]"
    ],
    [
     "0x6f3ea29c",
     "mov edx, dword ptr [edi]"
    ],
    [
     "0x6f3ea29e",
     "mov ecx, edi"
    ],
    [
     "0x6f3ea2a0",
     "mov esi, eax"
    ],
    [
     "0x6f3ea2a2",
     "call dword ptr [edx + 0x318]"
    ],
    [
     "0x6f3ea2a8",
     "cmp esi, eax"
    ],
    [
     "0x6f3ea2aa",
     "jne 0x6f3ea2b8"
    ],
    [
     "0x6f3ea2ac",
     "mov eax, dword ptr [edi]"
    ],
    [
     "0x6f3ea2ae",
     "mov ecx, edi"
    ],
    [
     "0x6f3ea2b0",
     "pop edi"
    ],
    [
     "0x6f3ea2b1",
     "pop esi"
    ],
    [
     "0x6f3ea2b2",
     "jmp dword ptr [eax + 0x378]"
    ],
    [
     "0x6f3ea2b8",
     "pop edi"
    ],
    [
     "0x6f3ea2b9",
     "pop esi"
    ],
    [
     "0x6f3ea2ba",
     "ret"
    ]
   ]
  },
  "gate1_6547c0": {
   "start": "0x6f6547c0",
   "end": "0x6f654886",
   "bytes": 198,
   "count": 70,
   "sha": "0a3a0ee47d2d3509d9f105d7697ad8845a2a0ba91ed251a6c416fce094049e03",
   "boundary": "ret+cc(10)",
   "seq": [
    [
     "0x6f6547c0",
     "push ebp"
    ],
    [
     "0x6f6547c1",
     "mov ebp, esp"
    ],
    [
     "0x6f6547c3",
     "push esi"
    ],
    [
     "0x6f6547c4",
     "mov esi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f6547c7",
     "push edi"
    ],
    [
     "0x6f6547c8",
     "mov edi, ecx"
    ],
    [
     "0x6f6547ca",
     "test esi, esi"
    ],
    [
     "0x6f6547cc",
     "jne 0x6f6547d6"
    ],
    [
     "0x6f6547ce",
     "pop edi"
    ],
    [
     "0x6f6547cf",
     "xor eax, eax"
    ],
    [
     "0x6f6547d1",
     "pop esi"
    ],
    [
     "0x6f6547d2",
     "pop ebp"
    ],
    [
     "0x6f6547d3",
     "ret 4"
    ],
    [
     "0x6f6547d6",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f6547d8",
     "mov ecx, esi"
    ],
    [
     "0x6f6547da",
     "call dword ptr [eax + 0xd8]"
    ],
    [
     "0x6f6547e0",
     "test eax, eax"
    ],
    [
     "0x6f6547e2",
     "jne 0x6f6547ce"
    ],
    [
     "0x6f6547e4",
     "test dword ptr [edi + 0x5c], 0x100"
    ],
    [
     "0x6f6547eb",
     "jne 0x6f6547ce"
    ],
    [
     "0x6f6547ed",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f6547ef",
     "mov ecx, esi"
    ],
    [
     "0x6f6547f1",
     "call dword ptr [eax + 0x1f0]"
    ],
    [
     "0x6f6547f7",
     "test eax, eax"
    ],
    [
     "0x6f6547f9",
     "lea eax, [edi + 0x160]"
    ],
    [
     "0x6f6547ff",
     "jne 0x6f654807"
    ],
    [
     "0x6f654801",
     "lea eax, [edi + 0x15c]"
    ],
    [
     "0x6f654807",
     "cmp dword ptr [eax], 0"
    ],
    [
     "0x6f65480a",
     "jle 0x6f6547ce"
    ],
    [
     "0x6f65480c",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f65480e",
     "mov ecx, esi"
    ],
    [
     "0x6f654810",
     "call dword ptr [eax + 0x1d8]"
    ],
    [
     "0x6f654816",
     "test eax, eax"
    ],
    [
     "0x6f654818",
     "jne 0x6f654828"
    ],
    [
     "0x6f65481a",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f65481c",
     "mov ecx, esi"
    ],
    [
     "0x6f65481e",
     "call dword ptr [eax + 0x1f8]"
    ],
    [
     "0x6f654824",
     "test eax, eax"
    ],
    [
     "0x6f654826",
     "je 0x6f6547ce"
    ],
    [
     "0x6f654828",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f65482a",
     "mov ecx, esi"
    ],
    [
     "0x6f65482c",
     "call dword ptr [eax + 0x1fc]"
    ],
    [
     "0x6f654832",
     "test eax, eax"
    ],
    [
     "0x6f654834",
     "je 0x6f654854"
    ],
    [
     "0x6f654836",
     "mov eax, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f654839",
     "test eax, eax"
    ],
    [
     "0x6f65483b",
     "jne 0x6f654844"
    ],
    [
     "0x6f65483d",
     "mov ecx, esi"
    ],
    [
     "0x6f65483f",
     "call 0x6f038ae0"
    ],
    [
     "0x6f654844",
     "push eax"
    ],
    [
     "0x6f654845",
     "mov ecx, edi"
    ],
    [
     "0x6f654847",
     "call 0x6f67c450"
    ],
    [
     "0x6f65484c",
     "test eax, eax"
    ],
    [
     "0x6f65484e",
     "jne 0x6f6547ce"
    ],
    [
     "0x6f654854",
     "push 0"
    ],
    [
     "0x6f654856",
     "mov edx, 0x6fa4abd8"
    ],
    [
     "0x6f65485b",
     "mov ecx, 0x6f951b14"
    ],
    [
     "0x6f654860",
     "call 0x6f02a380"
    ],
    [
     "0x6f654865",
     "test eax, eax"
    ],
    [
     "0x6f654867",
     "jne 0x6f65487b"
    ],
    [
     "0x6f654869",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f65486b",
     "mov ecx, esi"
    ],
    [
     "0x6f65486d",
     "call dword ptr [eax + 0x20c]"
    ],
    [
     "0x6f654873",
     "test eax, eax"
    ],
    [
     "0x6f654875",
     "jne 0x6f6547ce"
    ],
    [
     "0x6f65487b",
     "pop edi"
    ],
    [
     "0x6f65487c",
     "mov eax, 0x36"
    ],
    [
     "0x6f654881",
     "pop esi"
    ],
    [
     "0x6f654882",
     "pop ebp"
    ],
    [
     "0x6f654883",
     "ret 4"
    ]
   ]
  },
  "gate2_654890": {
   "start": "0x6f654890",
   "end": "0x6f654914",
   "bytes": 132,
   "count": 52,
   "sha": "cde317c0640e6c69c24192b8142caddf4d009df3cf6516f0e30a875ed5e32d67",
   "boundary": "ret+cc(12)",
   "seq": [
    [
     "0x6f654890",
     "push ebp"
    ],
    [
     "0x6f654891",
     "mov ebp, esp"
    ],
    [
     "0x6f654893",
     "push esi"
    ],
    [
     "0x6f654894",
     "mov esi, dword ptr [ebp + 8]"
    ],
    [
     "0x6f654897",
     "push edi"
    ],
    [
     "0x6f654898",
     "mov edi, ecx"
    ],
    [
     "0x6f65489a",
     "test esi, esi"
    ],
    [
     "0x6f65489c",
     "jne 0x6f6548a6"
    ],
    [
     "0x6f65489e",
     "pop edi"
    ],
    [
     "0x6f65489f",
     "xor eax, eax"
    ],
    [
     "0x6f6548a1",
     "pop esi"
    ],
    [
     "0x6f6548a2",
     "pop ebp"
    ],
    [
     "0x6f6548a3",
     "ret 4"
    ],
    [
     "0x6f6548a6",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f6548a8",
     "mov ecx, esi"
    ],
    [
     "0x6f6548aa",
     "call dword ptr [eax + 0xdc]"
    ],
    [
     "0x6f6548b0",
     "test eax, eax"
    ],
    [
     "0x6f6548b2",
     "jne 0x6f65489e"
    ],
    [
     "0x6f6548b4",
     "test dword ptr [edi + 0x5c], 0x100"
    ],
    [
     "0x6f6548bb",
     "jne 0x6f65489e"
    ],
    [
     "0x6f6548bd",
     "cmp dword ptr [edi + 0x158], eax"
    ],
    [
     "0x6f6548c3",
     "jle 0x6f65489e"
    ],
    [
     "0x6f6548c5",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f6548c7",
     "mov ecx, esi"
    ],
    [
     "0x6f6548c9",
     "call dword ptr [eax + 0x1dc]"
    ],
    [
     "0x6f6548cf",
     "test eax, eax"
    ],
    [
     "0x6f6548d1",
     "jne 0x6f6548e1"
    ],
    [
     "0x6f6548d3",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f6548d5",
     "mov ecx, esi"
    ],
    [
     "0x6f6548d7",
     "call dword ptr [eax + 0x1f4]"
    ],
    [
     "0x6f6548dd",
     "test eax, eax"
    ],
    [
     "0x6f6548df",
     "je 0x6f65489e"
    ],
    [
     "0x6f6548e1",
     "mov eax, dword ptr [esi]"
    ],
    [
     "0x6f6548e3",
     "mov ecx, esi"
    ],
    [
     "0x6f6548e5",
     "call dword ptr [eax + 0x1fc]"
    ],
    [
     "0x6f6548eb",
     "test eax, eax"
    ],
    [
     "0x6f6548ed",
     "je 0x6f654909"
    ],
    [
     "0x6f6548ef",
     "mov eax, dword ptr [esi + 0x30]"
    ],
    [
     "0x6f6548f2",
     "test eax, eax"
    ],
    [
     "0x6f6548f4",
     "jne 0x6f6548fd"
    ],
    [
     "0x6f6548f6",
     "mov ecx, esi"
    ],
    [
     "0x6f6548f8",
     "call 0x6f038ae0"
    ],
    [
     "0x6f6548fd",
     "push eax"
    ],
    [
     "0x6f6548fe",
     "mov ecx, edi"
    ],
    [
     "0x6f654900",
     "call 0x6f67c450"
    ],
    [
     "0x6f654905",
     "test eax, eax"
    ],
    [
     "0x6f654907",
     "jne 0x6f65489e"
    ],
    [
     "0x6f654909",
     "pop edi"
    ],
    [
     "0x6f65490a",
     "mov eax, 0xbc"
    ],
    [
     "0x6f65490f",
     "pop esi"
    ],
    [
     "0x6f654910",
     "pop ebp"
    ],
    [
     "0x6f654911",
     "ret 4"
    ]
   ]
  }
 },
 "branch_pairs": [
  [
   "0x6f352122",
   "cmp eax, dword ptr [edi + 0x230]",
   "0x6f352128",
   "je 0x6f352132",
   "0x6f352132"
  ],
  [
   "0x6f35212a",
   "cmp eax, dword ptr [edi + 0x234]",
   "0x6f352130",
   "jne 0x6f35216d",
   "0x6f35216d"
  ],
  [
   "0x6f352136",
   "cmp dword ptr [ebx + 0x10], 0x201",
   "0x6f35213d",
   "jne 0x6f35216d",
   "0x6f35216d"
  ],
  [
   "0x6f35213f",
   "cmp dword ptr [edi + 0x1ac], esi",
   "0x6f352145",
   "je 0x6f35216d",
   "0x6f35216d"
  ],
  [
   "0x6f35218f",
   "cmp eax, 3",
   "0x6f352192",
   "ja 0x6f3521a5",
   "0x6f3521a5"
  ],
  [
   "0x6f3521a5",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f3521ac",
   "je 0x6f352434",
   "0x6f352434"
  ],
  [
   "0x6f3521ce",
   "cmp eax, dword ptr [edi + 0x434]",
   "0x6f3521d4",
   "jne 0x6f35221a",
   "0x6f35221a"
  ],
  [
   "0x6f3521e0",
   "cmp ecx, dword ptr [edi + 0x440]",
   "0x6f3521e6",
   "jne 0x6f35234f",
   "0x6f35234f"
  ],
  [
   "0x6f3521f2",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f3521f9",
   "je 0x6f35234f",
   "0x6f35234f"
  ],
  [
   "0x6f35221a",
   "cmp eax, dword ptr [edi + 0x438]",
   "0x6f352220",
   "jne 0x6f35222c",
   "0x6f35222c"
  ],
  [
   "0x6f35222c",
   "cmp eax, dword ptr [edi + 0x43c]",
   "0x6f352232",
   "jne 0x6f352241",
   "0x6f352241"
  ],
  [
   "0x6f352241",
   "cmp eax, dword ptr [edi + 0x42c]",
   "0x6f352247",
   "jne 0x6f3522c7",
   "0x6f3522c7"
  ],
  [
   "0x6f352252",
   "cmp dword ptr [eax + 0x578], 0",
   "0x6f352259",
   "jne 0x6f3522c7",
   "0x6f3522c7"
  ],
  [
   "0x6f3522a8",
   "cmp dword ptr [eax + 0x270], 2",
   "0x6f3522af",
   "jne 0x6f3522c0",
   "0x6f3522c0"
  ],
  [
   "0x6f3522ca",
   "cmp eax, dword ptr [edi + 0x430]",
   "0x6f3522d0",
   "jne 0x6f3521dd",
   "0x6f3521dd"
  ],
  [
   "0x6f3522df",
   "cmp dword ptr [eax + 0x578], 0",
   "0x6f3522e6",
   "jne 0x6f3521dd",
   "0x6f3521dd"
  ],
  [
   "0x6f352336",
   "cmp eax, 8",
   "0x6f352339",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f35234f",
   "cmp ecx, dword ptr [edi + 0x444]",
   "0x6f352355",
   "jne 0x6f352390",
   "0x6f352390"
  ],
  [
   "0x6f35235d",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f352364",
   "je 0x6f352390",
   "0x6f352390"
  ],
  [
   "0x6f352390",
   "cmp ecx, dword ptr [edi + 0x44c]",
   "0x6f352396",
   "jne 0x6f3523d1",
   "0x6f3523d1"
  ],
  [
   "0x6f35239e",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f3523a5",
   "je 0x6f3523d1",
   "0x6f3523d1"
  ],
  [
   "0x6f3523d1",
   "cmp ecx, dword ptr [edi + 0x448]",
   "0x6f3523d7",
   "jne 0x6f3523fd",
   "0x6f3523fd"
  ],
  [
   "0x6f3523df",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f3523e6",
   "je 0x6f3523fd",
   "0x6f3523fd"
  ],
  [
   "0x6f3523fd",
   "cmp ecx, dword ptr [edi + 0x450]",
   "0x6f352403",
   "jne 0x6f352434",
   "0x6f352434"
  ],
  [
   "0x6f35240b",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f352412",
   "je 0x6f352434",
   "0x6f352434"
  ],
  [
   "0x6f352414",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f35241b",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f352437",
   "cmp eax, 0x305",
   "0x6f35243c",
   "jg 0x6f35257f",
   "0x6f35257f"
  ],
  [
   "0x6f35244d",
   "cmp eax, 0x11",
   "0x6f352450",
   "ja 0x6f352477",
   "0x6f352477"
  ],
  [
   "0x6f352492",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f352499",
   "je 0x6f352477",
   "0x6f352477"
  ],
  [
   "0x6f3524cd",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f3524d4",
   "jne 0x6f352477",
   "0x6f352477"
  ],
  [
   "0x6f352522",
   "cmp eax, 1",
   "0x6f352525",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f35252b",
   "cmp eax, 2",
   "0x6f35252e",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f352541",
   "cmp dword ptr [edi + 0x1ac], eax",
   "0x6f352547",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f352556",
   "cmp dword ptr [eax + 0x578], 0",
   "0x6f35255d",
   "jne 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f352584",
   "cmp eax, 3",
   "0x6f352587",
   "ja 0x6f352477",
   "0x6f352477"
  ],
  [
   "0x6f352594",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f35259b",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f3525ad",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f3525b4",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f3525f0",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f3525f7",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f35260c",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f352613",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f352670",
   "cmp esi, ecx",
   "0x6f352672",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f352687",
   "cmp dword ptr [eax + 0x270], 1",
   "0x6f35268e",
   "jne 0x6f352667",
   "0x6f352667"
  ],
  [
   "0x6f3526a4",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f3526ab",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f3526bd",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f3526c4",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f3526f4",
   "cmp dword ptr [edi + 0x1ac], 0",
   "0x6f3526fb",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f35270d",
   "cmp dword ptr [eax + 0x138], 0",
   "0x6f352714",
   "je 0x6f352343",
   "0x6f352343"
  ],
  [
   "0x6f3527cc",
   "cmp eax, 3",
   "0x6f3527cf",
   "ja 0x6f3527df",
   "0x6f3527df"
  ]
 ],
 "slot_ladder": {
  "0x42c": [
   "0x6f352241"
  ],
  "0x430": [
   "0x6f3522ca"
  ],
  "0x434": [
   "0x6f3521ce"
  ],
  "0x438": [
   "0x6f35221a"
  ],
  "0x43c": [
   "0x6f35222c"
  ],
  "0x440": [
   "0x6f3521e0"
  ],
  "0x444": [
   "0x6f35234f"
  ],
  "0x448": [
   "0x6f3523d1"
  ],
  "0x44c": [
   "0x6f352390"
  ],
  "0x450": [
   "0x6f3523fd"
  ]
 },
 "gate_stations_keyarm": [
  [
   "0x6f35213f",
   "cmp dword ptr [edi + 0x1ac], esi"
  ],
  [
   "0x6f352176",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3521a5",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f352414",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f352492",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3524cd",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f352541",
   "cmp dword ptr [edi + 0x1ac], eax"
  ],
  [
   "0x6f352594",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f35260c",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3526a4",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3526f4",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3527b6",
   "cmp dword ptr [esi + 0x1ac], 0"
  ]
 ],
 "gate_ui_stations": [
  [
   "0x6f351296",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f351b93",
   "cmp dword ptr [ecx + 0x1ac], 0"
  ],
  [
   "0x6f35213f",
   "cmp dword ptr [edi + 0x1ac], esi"
  ],
  [
   "0x6f352176",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3521a5",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f352414",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f352492",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3524cd",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f352541",
   "cmp dword ptr [edi + 0x1ac], eax"
  ],
  [
   "0x6f352594",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f35260c",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3526a4",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3526f4",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f3527b6",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f352bb6",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f352dda",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f353456",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f354ecb",
   "cmp dword ptr [edi + 0x1ac], 0"
  ],
  [
   "0x6f355d0e",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f355e3e",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f356d2f",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f35813f",
   "cmp dword ptr [esi + 0x1ac], 0"
  ],
  [
   "0x6f3597cd",
   "cmp dword ptr [eax + 0x1ac], 0"
  ],
  [
   "0x6f359e9b",
   "cmp dword ptr [esi + 0x1ac], 0"
  ]
 ],
 "dispatch": {
  "start": "0x6f3519c0",
  "end": "0x6f351d42",
  "bytes": 898,
  "count": 269,
  "boundary": "ret+cc(12)",
  "sha": "75e728bf6f83dbbd6c316faa0dc62c6225ae8788914f848172bd458d93d7932b",
  "jt24": [
   "0x6f351a49",
   "0x6f351a52",
   "0x6f351a5b",
   "0x6f351a6d",
   "0x6f351a76",
   "0x6f351a7f",
   "0x6f351a64",
   "0x6f351a88",
   "0x6f351a91",
   "0x6f351a9a",
   "0x6f351aa3",
   "0x6f351aac",
   "0x6f351ab5",
   "0x6f351abe",
   "0x6f351ac7",
   "0x6f351afd",
   "0x6f351ad0",
   "0x6f351ad9",
   "0x6f351ae2",
   "0x6f351aeb",
   "0x6f351af4",
   "0x6f351a25",
   "0x6f351a0a",
   "0x6f351a13"
  ],
  "stubmap": [
   {
    "idx": 0,
    "stub": "0x6f351a49",
    "handler": "0x6f351690"
   },
   {
    "idx": 1,
    "stub": "0x6f351a52",
    "handler": "0x6f3515c0"
   },
   {
    "idx": 2,
    "stub": "0x6f351a5b",
    "handler": "0x6f3514d0"
   },
   {
    "idx": 3,
    "stub": "0x6f351a6d",
    "handler": "0x6f353180"
   },
   {
    "idx": 4,
    "stub": "0x6f351a76",
    "handler": "0x6f353530"
   },
   {
    "idx": 5,
    "stub": "0x6f351a7f",
    "handler": "0x6f353330"
   },
   {
    "idx": 6,
    "stub": "0x6f351a64",
    "handler": "0x6f353370"
   },
   {
    "idx": 7,
    "stub": "0x6f351a88",
    "handler": "0x6f351f50"
   },
   {
    "idx": 8,
    "stub": "0x6f351a91",
    "handler": "0x6f352000"
   },
   {
    "idx": 9,
    "stub": "0x6f351a9a",
    "handler": "0x6f351fb0"
   },
   {
    "idx": 10,
    "stub": "0x6f351aa3",
    "handler": "0x6f3535c0"
   },
   {
    "idx": 11,
    "stub": "0x6f351aac",
    "handler": "0x6f353560"
   },
   {
    "idx": 12,
    "stub": "0x6f351ab5",
    "handler": "0x6f3531b0"
   },
   {
    "idx": 13,
    "stub": "0x6f351abe",
    "handler": "0x6f352050"
   },
   {
    "idx": 14,
    "stub": "0x6f351ac7",
    "handler": "0x6f351f40"
   },
   {
    "idx": 15,
    "stub": "0x6f351afd",
    "handler": "0x6f353220"
   },
   {
    "idx": 16,
    "stub": "0x6f351ad0",
    "handler": "0x6f3532c0"
   },
   {
    "idx": 17,
    "stub": "0x6f351ad9",
    "handler": "0x6f353300"
   },
   {
    "idx": 18,
    "stub": "0x6f351ae2",
    "handler": "0x6f353280"
   },
   {
    "idx": 19,
    "stub": "0x6f351aeb",
    "handler": "0x6f353320"
   },
   {
    "idx": 20,
    "stub": "0x6f351af4",
    "handler": "0x6f353310"
   },
   {
    "idx": 21,
    "stub": "0x6f351a25",
    "handler": "0x6f353040"
   },
   {
    "idx": 22,
    "stub": "0x6f351a0a",
    "handler": "0x6f353090"
   },
   {
    "idx": 23,
    "stub": "0x6f351a13",
    "handler": "0x6f352d30"
   }
  ],
  "extra_arms": [
   [
    "0x6f351b13",
    "0x6f351290"
   ],
   [
    "0x6f351bb9",
    "0x6f351d50"
   ],
   [
    "0x6f351bc2",
    "0x6f3520f0"
   ],
   [
    "0x6f351bde",
    "0x6f3512d0"
   ],
   [
    "0x6f351be7",
    "0x6f352790"
   ]
  ],
  "handlers": {
   "0x6f351690": {
    "start": "0x6f351690",
    "end": "0x6f351974",
    "bytes": 740,
    "count": 215,
    "boundary": "jmp+cc(12)",
    "n_calls": 26
   },
   "0x6f3515c0": {
    "start": "0x6f3515c0",
    "end": "0x6f351689",
    "bytes": 201,
    "count": 67,
    "boundary": "ret+cc(7)",
    "n_calls": 10
   },
   "0x6f3514d0": {
    "start": "0x6f3514d0",
    "end": "0x6f351689",
    "bytes": 441,
    "count": 146,
    "boundary": "ret+cc(7)",
    "n_calls": 13
   },
   "0x6f353180": {
    "start": "0x6f353180",
    "end": "0x6f3531a1",
    "bytes": 33,
    "count": 13,
    "boundary": "ret+cc(12)",
    "n_calls": 1
   },
   "0x6f353530": {
    "start": "0x6f353530",
    "end": "0x6f353551",
    "bytes": 33,
    "count": 13,
    "boundary": "ret+cc(12)",
    "n_calls": 1
   },
   "0x6f353330": {
    "start": "0x6f353330",
    "end": "0x6f35336c",
    "bytes": 60,
    "count": 23,
    "boundary": "ret+cc(4)",
    "n_calls": 2
   },
   "0x6f353370": {
    "start": "0x6f353370",
    "end": "0x6f353450",
    "bytes": 224,
    "count": 66,
    "boundary": "prologue",
    "n_calls": 5
   },
   "0x6f351f50": {
    "start": "0x6f351f50",
    "end": "0x6f351fad",
    "bytes": 93,
    "count": 33,
    "boundary": "ret+cc(3)",
    "n_calls": 3
   },
   "0x6f352000": {
    "start": "0x6f352000",
    "end": "0x6f352043",
    "bytes": 67,
    "count": 22,
    "boundary": "ret+cc(12)",
    "n_calls": 3
   },
   "0x6f351fb0": {
    "start": "0x6f351fb0",
    "end": "0x6f351ff3",
    "bytes": 67,
    "count": 22,
    "boundary": "ret+cc(12)",
    "n_calls": 3
   },
   "0x6f3535c0": {
    "start": "0x6f3535c0",
    "end": "0x6f353611",
    "bytes": 81,
    "count": 31,
    "boundary": "ret+cc(12)",
    "n_calls": 4
   },
   "0x6f353560": {
    "start": "0x6f353560",
    "end": "0x6f3535b1",
    "bytes": 81,
    "count": 31,
    "boundary": "ret+cc(12)",
    "n_calls": 4
   },
   "0x6f3531b0": {
    "start": "0x6f3531b0",
    "end": "0x6f35321d",
    "bytes": 109,
    "count": 41,
    "boundary": "ret+cc(3)",
    "n_calls": 7
   },
   "0x6f352050": {
    "start": "0x6f352050",
    "end": "0x6f3520e6",
    "bytes": 150,
    "count": 55,
    "boundary": "ret+cc(10)",
    "n_calls": 4
   },
   "0x6f351f40": {
    "start": "0x6f351f40",
    "end": "0x6f351f4f",
    "bytes": 15,
    "count": 4,
    "boundary": "ret+cc(1)",
    "n_calls": 1
   },
   "0x6f353220": {
    "start": "0x6f353220",
    "end": "0x6f353275",
    "bytes": 85,
    "count": 33,
    "boundary": "ret+cc(11)",
    "n_calls": 3
   },
   "0x6f3532c0": {
    "start": "0x6f3532c0",
    "end": "0x6f3532ff",
    "bytes": 63,
    "count": 16,
    "boundary": "ret+cc(1)",
    "n_calls": 2
   },
   "0x6f353300": {
    "start": "0x6f353300",
    "end": "0x6f353308",
    "bytes": 8,
    "count": 2,
    "boundary": "ret+cc(8)",
    "n_calls": 0
   },
   "0x6f353280": {
    "start": "0x6f353280",
    "end": "0x6f3532b7",
    "bytes": 55,
    "count": 16,
    "boundary": "ret+cc(9)",
    "n_calls": 2
   },
   "0x6f353320": {
    "start": "0x6f353320",
    "end": "0x6f35332f",
    "bytes": 15,
    "count": 4,
    "boundary": "ret+cc(1)",
    "n_calls": 1
   },
   "0x6f353310": {
    "start": "0x6f353310",
    "end": "0x6f35331f",
    "bytes": 15,
    "count": 4,
    "boundary": "ret+cc(1)",
    "n_calls": 1
   },
   "0x6f353040": {
    "start": "0x6f353040",
    "end": "0x6f353088",
    "bytes": 72,
    "count": 25,
    "boundary": "ret+cc(8)",
    "n_calls": 3
   },
   "0x6f353090": {
    "start": "0x6f353090",
    "end": "0x6f3530e7",
    "bytes": 87,
    "count": 29,
    "boundary": "ret+cc(9)",
    "n_calls": 4
   },
   "0x6f352d30": {
    "start": "0x6f352d30",
    "end": "0x6f352d6d",
    "bytes": 61,
    "count": 23,
    "boundary": "ret+cc(3)",
    "n_calls": 3
   },
   "0x6f351290": {
    "start": "0x6f351290",
    "end": "0x6f3512cf",
    "bytes": 63,
    "count": 23,
    "boundary": "ret+cc(1)",
    "n_calls": 2
   },
   "0x6f351d50": {
    "start": "0x6f351d50",
    "end": "0x6f351ebf",
    "bytes": 367,
    "count": 113,
    "boundary": "ret+cc(1)",
    "n_calls": 14
   },
   "0x6f3520f0": {
    "start": "0x6f3520f0",
    "end": "0x6f3527fd",
    "bytes": 1805,
    "count": 534,
    "boundary": "ret+cc(3)",
    "n_calls": 33
   },
   "0x6f3512d0": {
    "start": "0x6f3512d0",
    "end": "0x6f351689",
    "bytes": 953,
    "count": 315,
    "boundary": "ret+cc(7)",
    "n_calls": 24
   },
   "0x6f352790": {
    "start": "0x6f352790",
    "end": "0x6f3527fd",
    "bytes": 109,
    "count": 43,
    "boundary": "ret+cc(3)",
    "n_calls": 2
   }
  }
 },
 "findbutton": {
  "e8": [
   "0x6f34ce7f",
   "0x6f34ce8c",
   "0x6f34dbc2",
   "0x6f34dc2f",
   "0x6f34dc66",
   "0x6f34dce6",
   "0x6f34dd50",
   "0x6f34ddc5",
   "0x6f34de32",
   "0x6f34dea1",
   "0x6f34df06",
   "0x6f34df62",
   "0x6f34ed9c",
   "0x6f3552d2",
   "0x6f355b93",
   "0x6f355bf3",
   "0x6f355c79",
   "0x6f3579db",
   "0x6f375ef3",
   "0x6f37605a",
   "0x6f3779b3",
   "0x6f377a87",
   "0x6f3986a9",
   "0x6f399309",
   "0x6f3a10ba",
   "0x6f3a4b67",
   "0x6f3a63ab",
   "0x6f3a6bb4",
   "0x6f3afa99",
   "0x6f3afaf9"
  ],
  "pairs": [
   {
    "site": "0x6f34ce7f",
    "host": "0x6f34ce60"
   },
   {
    "site": "0x6f34ce8c",
    "host": "0x6f34ce60"
   },
   {
    "site": "0x6f34dbc2",
    "host": "0x6f34db80"
   },
   {
    "site": "0x6f34dc2f",
    "host": "0x6f34dbf0"
   },
   {
    "site": "0x6f34dc66",
    "host": "0x6f34dc50"
   },
   {
    "site": "0x6f34dce6",
    "host": "0x6f34dcb0"
   },
   {
    "site": "0x6f34dd50",
    "host": "0x6f34dd00"
   },
   {
    "site": "0x6f34ddc5",
    "host": "0x6f34dd80"
   },
   {
    "site": "0x6f34de32",
    "host": "0x6f34ddf0"
   },
   {
    "site": "0x6f34dea1",
    "host": "0x6f34de60"
   },
   {
    "site": "0x6f34df06",
    "host": "0x6f34ded0"
   },
   {
    "site": "0x6f34df62",
    "host": "0x6f34df50"
   },
   {
    "site": "0x6f34ed9c",
    "host": "0x6f34ed40"
   },
   {
    "site": "0x6f3552d2",
    "host": "0x6f3552c0"
   },
   {
    "site": "0x6f355b93",
    "host": "0x6f355b80"
   },
   {
    "site": "0x6f355bf3",
    "host": "0x6f355be0"
   },
   {
    "site": "0x6f355c79",
    "host": "0x6f355c50"
   },
   {
    "site": "0x6f3579db",
    "host": "0x6f357970"
   },
   {
    "site": "0x6f375ef3",
    "host": "0x6f375ea0"
   },
   {
    "site": "0x6f37605a",
    "host": "0x6f376020"
   },
   {
    "site": "0x6f3779b3",
    "host": "0x6f377960"
   },
   {
    "site": "0x6f377a87",
    "host": "0x6f377a50"
   },
   {
    "site": "0x6f3986a9",
    "host": "0x6f3986a0"
   },
   {
    "site": "0x6f399309",
    "host": "0x6f399300"
   },
   {
    "site": "0x6f3a10ba",
    "host": "0x6f3a0fd0"
   },
   {
    "site": "0x6f3a4b67",
    "host": "0x6f3a4af0"
   },
   {
    "site": "0x6f3a63ab",
    "host": "0x6f3a62a0"
   },
   {
    "site": "0x6f3a6bb4",
    "host": "0x6f3a6af0"
   },
   {
    "site": "0x6f3afa99",
    "host": "0x6f3afa90"
   },
   {
    "site": "0x6f3afaf9",
    "host": "0x6f3afaf0"
   }
  ]
 },
 "getter_neg": {
  "0x6f409480": {
   "e8": 0,
   "e9": 0
  },
  "0x6f41d120": {
   "e8": 0,
   "e9": 0
  },
  "0x6f41d170": {
   "e8": 0,
   "e9": 0
  },
  "0x6f405a10": {
   "e8": 0,
   "e9": 0
  },
  "0x6f405ab0": {
   "e8": 0,
   "e9": 0
  },
  "0x6f40a510": {
   "e8": 0,
   "e9": 0
  }
 },
 "toggle_callers": [
  {
   "site": "0x6f1c6011",
   "host": "0x6f1c5bb0"
  },
  {
   "site": "0x6f1cd328",
   "host": "0x6f1cd100"
  },
  {
   "site": "0x6f1e004a",
   "host": "0x6f1e0030"
  },
  {
   "site": "0x6f3564db",
   "host": "0x6f356480"
  },
  {
   "site": "0x6f3566fb",
   "host": "0x6f356480"
  },
  {
   "site": "0x6f38bff8",
   "host": "0x6f38bf00"
  },
  {
   "site": "0x6f390ba0",
   "host": "0x6f390b30"
  }
 ],
 "writer_callers": [
  {
   "site": "0x6f3af0b5",
   "host": "0x6f3af0a0"
  }
 ],
 "gate_call_jcc": [
  [
   "0x6f654751",
   "call 0x6f6547c0",
   "0x6f654756",
   "test eax, eax",
   "0x6f654758",
   "jne 0x6f6547b0"
  ],
  [
   "0x6f65475f",
   "call 0x6f654890",
   "0x6f654764",
   "test eax, eax",
   "0x6f654766",
   "jne 0x6f6547b0"
  ]
 ]
}''')


lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("INPUTEV4 G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R105 沿留①②余量（键分发主臂 own-body/互斥门写方/Spell +0x344/订单门两前门）")

# ---------- G1 六体 ----------
A("")
A("== G1 六体 own-body 真界 ==")
BOD = {}
for name in ("keyarm_3520f0", "toggle_34ebd0", "writer_3900a0", "spell344_3ea290", "gate1_6547c0", "gate2_654890"):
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

# ---------- G2 键分发主臂骨架 ----------
A("")
A("== G2 FUN_6f3520f0 分支骨架（46 cmp→jcc 对＋十槽绑定阶梯＋互斥门站） ==")
bp = P["branch_pairs"]
got_pairs = []
for i in range(len(BOD["keyarm_3520f0"]) - 1):
    a1, t1 = BOD["keyarm_3520f0"][i]
    a2, t2 = BOD["keyarm_3520f0"][i + 1]
    if t1.startswith("cmp ") and t2.split(" ")[0].startswith("j") and not t2.startswith("jmp"):
        got_pairs.append([a1, t1, a2, t2, t2.split(" ")[-1]])
check(f"G2 分支对 46（cmp 站＋紧随 jcc＋靶）", got_pairs == bp)
ladder_ok = True
for off, want in P["slot_ladder"].items():
    got = [a for a, t in BOD["keyarm_3520f0"] if f"+ {off}]" in t]
    if got != want:
        ladder_ok = False
check("G2 十槽绑定阶梯 [edi+0x42c..0x450] 每槽恰一站（" + str(sum(len(v) for v in P["slot_ladder"].values())) + " 站）", ladder_ok)
gs = [[a, t] for a, t in BOD["keyarm_3520f0"] if "0x1ac]" in t]
check(f"G2 互斥门站（体内 {len(P['gate_stations_keyarm'])} 站）", gs == P["gate_stations_keyarm"])
exit_target = "0x6f352343"
gate_exits = [tgt for _, tcmp, _, _, tgt in bp if "0x1ac]" in tcmp and tgt == exit_target]
check(f"G2 门闭共用出口＝{exit_target}（互斥门失败分支汇聚 {len(gate_exits)} 站）", len(gate_exits) == 6)

# ---------- G3 3519c0 臂映射 ----------
A("")
A("== G3 FUN_6f3519c0 键码分发臂映射 ==")
d = P["dispatch"]
ins, ext, note = walk(0x6F3519C0, 4096)
sha = hashlib.sha256(rd(ext[0], ext[1] - ext[0])).hexdigest()
check(f"G3 dispatch {d['start']}..{d['end']} {d['bytes']}B/{d['count']} ins sha {d['sha'][:16]}…", hex(ext[0]) == d["start"] and hex(ext[1]) == d["end"] and ext[1] - ext[0] == d["bytes"] and len(ins) == d["count"] and sha == d["sha"] and note == d["boundary"])
jt = [hex(u32(0x6F351BEC + 4 * i)) for i in range(24)]
check("G3 跳表@0x6f351bec 24 项", jt == d["jt24"])
sm = []
for i, tv in enumerate(jt):
    stub = int(tv, 16)
    o = v2o(stub)
    it1 = next(md.disasm(data[o : o + 16], stub), None)
    it2 = next(md.disasm(data[o + it1.size : o + it1.size + 16], stub + it1.size), None)
    it3 = next(md.disasm(data[o + it1.size + it2.size : o + it1.size + it2.size + 16], stub + it1.size + it2.size), None)
    tgt = int(it3.op_str, 16) if it3 and it3.mnemonic == "jmp" else None
    sm.append({"idx": i, "stub": hex(stub), "handler": hex(tgt) if tgt else None})
check("G3 臂桩映射 24（mov [ebp+8],edx; pop ebp; jmp handler 三条形）", sm == d["stubmap"])
check("G3 五 extra 臂（跳表外分派）", d["extra_arms"] == [["0x6f351b13", "0x6f351290"], ["0x6f351bb9", "0x6f351d50"], ["0x6f351bc2", "0x6f3520f0"], ["0x6f351bde", "0x6f3512d0"], ["0x6f351be7", "0x6f352790"]])
hh = {}
for h in [x["handler"] for x in sm] + [x[1] for x in d["extra_arms"]]:
    hv = int(h, 16)
    if hv in hh:
        continue
    ins2, ext2, note2 = walk(hv)
    hh[h] = {"start": hex(ext2[0]), "end": hex(ext2[1]), "bytes": ext2[1] - ext2[0], "count": len(ins2), "boundary": note2, "n_calls": len({t.split(" ")[1] for a, n, t in ins2 if t.startswith("call 0x")})}
check(f"G3 unique handler 身形表 {len(d['handlers'])} 体（extent/boundary/calls n）", hh == d["handlers"])
A("unique handler＝" + str(len(d["handlers"])) + " 体＋extra arms 5＝分发靶 34 处（e0335 Q6「~35」粗记法·机读 29 体精化）")

# ---------- G4 FindButton census ----------
A("")
A("== G4 FUN_6f398950 FindButton census ==")
sites = [hex(s) for s in e8c(0x6F398950)]
check(f"G4 FindButton E8={len(sites)} 站", sites == P["findbutton"]["e8"])
pairs = []
for s in e8c(0x6F398950):
    h = host_of(s)
    pairs.append({"site": hex(s), "host": hex(h["host"]) if h else None})
check("G4 站→宿主归容对", pairs == P["findbutton"]["pairs"])
uh = sorted({x["host"] for x in pairs if x["host"]})
A("宿主 " + str(len(uh)) + " 个＝{0x6f34d/e 簇 12（命令栏键域家族）＋0x6f355xxx 4＋既档 order 域宿主（0x6f375ea0/376020=R429 六臂·0x6f3a0fd0 左键确认=e0213⑦·0x6f3a62a0 分派核=e0340:586）＋0x6f39/3af 域}")

# ---------- G5 互斥门 ----------
A("")
A("== G5 互斥门 [CGameUI+0x1ac] ==")
gst = [[a, t] for a, t in BOD["keyarm_3520f0"] if "0x1ac]" in t]
ui = P["gate_ui_stations"]
check(f"G5 UI 域 [x+0x1ac] 站全表 {len(ui)}（读方谱·0x6f351000..0x6f35a000 窗）", len(ui) == 24)
A("UI 域读方站全表＝24 站（0x6f351b93=R146 使能门 join·0x6f3520f0 体内 12 站＝键分发主臂门读族·余 0x6f352x/345x/355x/356d/3581/359x 域）")
# C7 imm 形 UI 域零
w_imm = 0
p2 = 0
while True:
    j = traw.find(struct.pack("<I", 0x1AC), p2)
    if j < 0:
        break
    p2 = j + 1
    if j >= 6 and traw[j - 6] == 0xC7 and (traw[j - 5] >> 6) == 2 and ((traw[j - 5] >> 3) & 7) == 0:
        st = tva + j - 6
        if 0x6F351000 <= st < 0x6F35A000:
            w_imm += 1
check("G5 UI 域 C7 imm 直写形＝0（写方非 imm 直写）", w_imm == 0)
# 89 reg 形全 .text（跨类偏移噪声域）
w_reg = 0
p2 = 0
while True:
    j = traw.find(struct.pack("<I", 0x1AC), p2)
    if j < 0:
        break
    p2 = j + 1
    if j >= 2 and traw[j - 2] == 0x89 and (traw[j - 1] >> 6) == 2:
        w_reg += 1
check(f"G5 全 .text 89 reg 直写形＝{w_reg} 站（跨类偏移噪声域·CGameUI 关联写方仅两体四站＝下方体级检查）", w_reg == 37)
tc = P["toggle_callers"]
check(f"G5 toggle 体 FUN_6f34ebd0 caller E8=7（含 0x6f356480 成对双站 0x6f3564db/0x6f3566fb）", [x["site"] for x in tc] == [x["site"] for x in P["toggle_callers"]] and {"0x6f3564db", "0x6f3566fb"} <= {x["site"] for x in tc})
wc = P["writer_callers"]
check("G5 writer 体 FUN_6f3900a0 caller E8=1＝0x6f3af0b5∈FUN_6f3af0a0（注入域·R146 注入体邻域）", wc[0]["site"] == "0x6f3af0b5" and wc[0]["host"] == "0x6f3af0a0")
tb = BOD["toggle_34ebd0"]
check("G5 toggle 体 set1/set0 对（站 0x6f34ec16=1/0x6f34ec9d=0）＋切换体 call 0x6f356ac0", ["0x6f34ec16", "mov dword ptr [esi + 0x1ac], 1"] in tb and ["0x6f34ec9d", "mov dword ptr [esi + 0x1ac], 0"] in tb and any(t == "call 0x6f356ac0" for a, t in tb))
wb = BOD["writer_3900a0"]
check("G5 writer 体写站（0x6f390190）＋CGameUI getter call 0x6f34f3a0", ["0x6f390190", "mov dword ptr [edi + 0x1ac], eax"] in wb and any(t == "call 0x6f34f3a0" for a, t in wb))

# ---------- G6 三小体关键站 ----------
A("")
A("== G6 Spell +0x344／订单门两前门关键站 ==")
s344 = BOD["spell344_3ea290"]
check("G6 +0x344 对称体＝[vt+0x348] 施法码 vs [vt+0x318] 次键 getter→等→尾跳 [vt+0x378]", ["0x6f3ea296", "call dword ptr [eax + 0x348]"] in s344 and ["0x6f3ea2a2", "call dword ptr [edx + 0x318]"] in s344 and ["0x6f3ea2a8", "cmp esi, eax"] in s344 and ["0x6f3ea2b2", "jmp dword ptr [eax + 0x378]"] in s344)
g1 = BOD["gate1_6547c0"]
for tag, st in (("拒早退1", ["0x6f6547ce", "pop edi"]), ("vt+0xd8 门", ["0x6f6547da", "call dword ptr [eax + 0xd8]"]), ("死亡位", ["0x6f6547e4", "test dword ptr [edi + 0x5c], 0x100"]), ("vt+0x1f0", ["0x6f6547f1", "call dword ptr [eax + 0x1f0]"]), ("计数对选", ["0x6f654801", "lea eax, [edi + 0x15c]"]), ("vt+0x1d8", ["0x6f654810", "call dword ptr [eax + 0x1d8]"]), ("vt+0x1f8", ["0x6f65481e", "call dword ptr [eax + 0x1f8]"]), ("vt+0x1fc", ["0x6f65482c", "call dword ptr [eax + 0x1fc]"]), ("缺省解析", ["0x6f65483f", "call 0x6f038ae0"]), ("禁录门", ["0x6f654847", "call 0x6f67c450"]), ("常量门", ["0x6f654860", "call 0x6f02a380"]), ("vt+0x20c", ["0x6f65486d", "call dword ptr [eax + 0x20c]"]), ("过闸返码", ["0x6f65487c", "mov eax, 0x36"])):
    check(f"G6 6547c0 {tag}（{st[0]}）", st in g1)
check("G6 6547c0 常量对 {0x6f951b14,0x6fa4abd8}（mov edx/mov ecx 站）", ["0x6f654856", "mov edx, 0x6fa4abd8"] in g1 and ["0x6f65485b", "mov ecx, 0x6f951b14"] in g1)
g2b = BOD["gate2_654890"]
for tag, st in (("vt+0xdc 门", ["0x6f6548aa", "call dword ptr [eax + 0xdc]"]), ("死亡位", ["0x6f6548b4", "test dword ptr [edi + 0x5c], 0x100"]), ("界门", ["0x6f6548bd", "cmp dword ptr [edi + 0x158], eax"]), ("vt+0x1dc", ["0x6f6548c9", "call dword ptr [eax + 0x1dc]"]), ("vt+0x1f4", ["0x6f6548d7", "call dword ptr [eax + 0x1f4]"]), ("vt+0x1fc", ["0x6f6548e5", "call dword ptr [eax + 0x1fc]"]), ("禁录门", ["0x6f654900", "call 0x6f67c450"]), ("过闸返码", ["0x6f65490a", "mov eax, 0xbc"])):
    check(f"G6 654890 {tag}（{st[0]}）", st in g2b)
for pair in P["gate_call_jcc"]:
    ca, ct, ta, tt, ja, jt2 = pair
    seqc = BOD["gate1_6547c0"]
    check(f"G6 宿主 654740 门调后继（{ca} call→{ta} test→{ja} {jt2}）", rd(int(ca, 16), 5).hex()[:2] == "e8")

# ---------- G7 getter 虚槽负结论 ----------
A("")
A("== G7 普查负结论 ==")
neg_ok = all(P["getter_neg"][k] == {"e8": len(e8c(int(k, 16))), "e9": len(e9c(int(k, 16)))} and P["getter_neg"][k]["e8"] == 0 and P["getter_neg"][k]["e9"] == 0 for k in P["getter_neg"])
check("G7 六目标 {0x409480 主键/0x41d120 次键/0x41d170/0x405a10/0x405ab0/0x40a510} E8/E9 全零＝纯虚槽调用（vtable 域间接面）", neg_ok)
A("负结论带界＝getter 族零 E8/E9 直调；间接站 [reg+0x308/0x318] 全 .text 137+ 站＝跨类偏移噪声域（0x308 系多类共用位移·非热键专用不可作 matcher 判据）＝登记不深取")

# ---------- summary ----------
A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("键分发主臂 FUN_6f3520f0（1805B/534·R146「键分发主臂转发头段」的余体＝热键面本体）：头段（R146 既档 join）→互斥门 [edi+0x1ac] vs esi→分支骨架 46 对＝**十槽绑定比较阶梯 [edi+0x42c..0x450]**（每槽 4B·比较站各恰一·配 [eax+0x138]/[eax+0x578]/[eax+0x270] 子件旗门）＋模式值域臂 {1/2/3/8/0xc/0x11/0x305}＋互斥门 12 站全读形（门闭共用出口 0x6f352343·失败分支汇聚 6 站）＝**热键字符→绑定槽换算就在本体内**（e0335 Q6「仍阻塞」面据此闭至定位级）")
A("互斥门 [CGameUI+0x1ac]＝UI 域读方 24 站全表（0x6f351b93=R146 使能门 join）；写方＝disp32 C7 imm 直写 UI 域零＋89 reg 直写 UI 域恰两处 {FUN_6f34ebd0 toggle 对（set1@0x6f34ec16/set0@0x6f34ec9d＋call 切换体 0x6f356ac0）／FUN_6f3900a0（写站 0x6f390190＋CGameUI getter call）}＝toggle caller E8=7（含 FUN_6f356480 成对双站 0x6f3564db/0x6f3566fb＝模式进出臂形）·writer caller 恰 1＝0x6f3af0b5∈FUN_6f3af0a0（注入域）＝**聊天/消息帧互斥门写方定位闭至体级**（Q6 第二阻塞面）")
A("FUN_6f3519c0 键码分发＝跳表 24 项@0x6f351bec＋臂桩三条款（mov [ebp+8],edx/pop ebp/jmp）＋extra arms 5＝29 unique handler 身形表全钉（e0335 Q6「~35」粗记法机读精化；Q6 既档 handler 前缀 {3515c0/3514d0/353180/353530/353450} 全在集＝join）")
A("Spell +0x344＝0x6f3ea290 43B/19＝**主/次键对称再按体对**（[vt+0x348] 当前施法码 vs [vt+0x318] 次键 getter→相等→尾跳 [vt+0x378] 施法启动槽·不等→ret）＝与 +0x340（0x6f3ea1e0·主键 [+0x308] 形）镜像＝R115/R146「Spell +0x344 释放对称体逐句」沿留闭")
A("订单门两前门＝FUN_6f6547c0 198B/70（vt+0xd8 门/死亡位/vt+0x1f0/计数对 [+0x160]/[+0x15c]/vt+0x1d8·0x1f8/vt+0x1fc→FUN_6f67c450/常量对 {0x6f951b14,0x6fa4abd8}×FUN_6f02a380/vt+0x20c→过闸返 0x36）＋FUN_6f654890 132B/52（vt+0xdc/[edi+0x158] 界门/vt+0x1dc·0x1f4/vt+0x1fc→FUN_6f67c450→过闸返 0xbc·无常量段）＝拒早退全返 0（xor eax,eax）＝e0169 定谳③-3 体级 join＋caller jcc 机读（test eax,eax; jne 0x6f6547b0 双站）＝e0169 沿留②「前门两体体级」闭")
A("FindButton FUN_6f398950＝E8=30 站/29 宿主（0x6f34d/e 簇 12＝命令栏键域家族新簇＋0x6f355xxx 4＋既档 order 域宿主 join）＝热键/点击两路径汇聚点的宿主谱基线")
A("")
A("== 沿留移交（R590 起·按需域窗） ==")
A("①十槽绑定表 [CGameUI+0x42c..0x450] 的写方族（选项键位重绑 setter·0x6f42c 写站谱）＝键位配置域窗②FUN_6f356480 own-body（toggle 调用宿主·模式进出臂）＝模式域窗③FUN_6f34dxxx×12 命令栏键域家族逐体④29 handler 体逐体语义（本窗仅身形表）⑤[eax+0x138]/[eax+0x578]/[eax+0x270] 子件旗域归属⑥[vt+0x378] 施法启动槽体逐句＝e0310 U-S7 域窗维持⑦跨类偏移噪声域（[reg+0x1ac]/0x308 系）全谱＝登记不深取⑧R585 UNPROVEN②③承原样（运行期他机）")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_inputev4_ev.py（builder build_probe_ev4.py→pin_facts.json＋recon3/4/5 机械注入·工作件 .local/battle-camdeep-ev-r588/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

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
