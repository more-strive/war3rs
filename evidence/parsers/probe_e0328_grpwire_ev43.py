# -*- coding: utf-8 -*-
"""GRPWIRE-EV43 探针运行时头（builder 注入 JSON 后与 tail 拼接）。"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0328-grpwire-ev43.txt"
SUMMARY_TAG = "GRPWIRE-EV43"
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
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def v2o(va):
    for name, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


def sha(va, end):
    return hashlib.sha256(rd(va, end - va)).hexdigest()


def host_of(site):
    k = toff + (site - tva)
    while data[k] != 0xCC:
        k -= 1
    return tva + (k + 1 - toff)


def lin_walk(va, maxb=16384):
    off0 = toff + (va - tva)
    ins, cur, end = [], off0, va
    while cur - off0 < maxb:
        it = next(md.disasm(data[cur : cur + 16], va + (cur - off0)), None)
        if it is None:
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        end = it.address + it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 3]
            if nxt[:1] == b"\xcc" or any(data[cur : cur + 8].startswith(p) for p in PROLOGUES):
                break
    return ins, (va, end)


def body(va, maxb=16384):
    ins, (s, e) = lin_walk(va, maxb)
    k = v2o(e)
    tail = []
    n = 0
    while n < 4:
        tail.append(data[k])
        if data[k] == 0xCC:
            n += 1
        k += 1
    return {
        "va": s, "end": e, "bytes": e - s, "count": len(ins),
        "sha": sha(s, e), "seq": [t for _, _, t in ins], "after": " ".join(f"{b:02x}" for b in tail[:8]),
    }


IDX = {}
pos = 0
while True:
    j = traw.find(b"\xe8", pos)
    k = traw.find(b"\xe9", pos)
    cands = [x for x in (j, k) if x >= 0]
    if not cands:
        break
    i = min(cands)
    pos = i + 1
    if i + 5 > len(traw):
        continue
    site = tva + i
    tgt = (site + 5 + int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)) & 0xFFFFFFFF
    IDX.setdefault(tgt, []).append((site, traw[i]))


def e8c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE8)


def e9c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE9)


def dwords_refs(va, names=(".text", ".rdata", ".data")):
    pat = struct.pack("<I", va)
    res, start = [], 0
    while True:
        j = data.find(pat, start)
        if j < 0:
            break
        for nm, sva, vs, rawo, rs in secs:
            if rawo <= j < rawo + rs and nm in names:
                res.append((nm, sva + (j - rawo)))
                break
        start = j + 1
    return res


def find_str(va, n=64):
    o = v2o(va)
    return data[o : o + n].split(b"\x00")[0].decode("latin-1")


def win(va_from, va_to):
    off0 = toff + (va_from - tva)
    return [[it.address, f"{it.mnemonic} {it.op_str}".rstrip()] for it in md.disasm(data[off0 : off0 + (va_to - va_from)], va_from)]


def q_ecx_class(site):
    ecx = "unknown"
    for k in range(16, 0, -1):
        st = site - k
        cur = st
        chain = []
        good = True
        while cur < site:
            i2 = next(md.disasm(data[toff + (cur - tva) : toff + (cur - tva) + 16], cur), None)
            if i2 is None:
                good = False
                break
            chain.append(i2)
            cur += i2.size
        if good and cur == site and chain:
            for i2 in reversed(chain):
                t = f"{i2.mnemonic} {i2.op_str}".rstrip()
                if t.startswith("xor ecx, ecx"):
                    ecx = "0"
                    break
                if t.startswith("mov ecx, "):
                    v = t[len("mov ecx, "):]
                    ecx = f"imm {v}" if v.startswith("0x") else (f"mem {v}" if v.startswith("dword ptr [") else f"reg {v}")
                    break
                if t.startswith(("call", "ret", "jmp")):
                    break
            break
    return ecx


P = json.loads(r'''{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "text": [
  "0x6f001000",
  "0x94d000"
 ],
 "wire_body": {
  "va": 1869215952,
  "end": 1869216080,
  "bytes": 128,
  "count": 33,
  "sha": "0ccd75622711d5a6091d5b46d96838bb514d2457a73580f6710a9944f1387507",
  "seq": [
   "push ebp",
   "mov ebp, esp",
   "push -1",
   "push 0x6f92dc98",
   "mov eax, dword ptr fs:[0]",
   "push eax",
   "sub esp, 0x1c",
   "mov eax, dword ptr [0x6fb6a774]",
   "xor eax, ebp",
   "push eax",
   "lea eax, [ebp - 0xc]",
   "mov dword ptr fs:[0], eax",
   "mov dword ptr [ebp - 0x24], 0",
   "mov dword ptr [ebp - 0x20], 0xa0018",
   "mov dword ptr [ebp - 0x1c], 0",
   "mov dword ptr [ebp - 0x18], 2",
   "mov word ptr [ebp - 0x14], 0x18",
   "mov dword ptr [ebp - 0x28], 0x6f986ddc",
   "test edx, edx",
   "mov byte ptr [ebp - 0xf], cl",
   "lea ecx, [ebp - 0x28]",
   "mov dword ptr [ebp - 4], 0",
   "sete al",
   "xor edx, edx",
   "lea eax, [eax*2 + 1]",
   "mov byte ptr [ebp - 0x10], al",
   "call 0x6f69a920",
   "mov ecx, dword ptr [ebp - 0xc]",
   "mov dword ptr fs:[0], ecx",
   "pop ecx",
   "mov esp, ebp",
   "pop ebp",
   "ret"
  ],
  "after": "55 8b ec 6a ff 68 c8 dc"
 },
 "wire_e8_sites": [
  "0x6f37a051"
 ],
 "wire_e9_sites": [],
 "wire_dword_refs": [],
 "wire_site_ctx": [
  [
   1865916478,
   "mov ecx, dword ptr [ebp - 0x30]"
  ],
  [
   1865916481,
   "test ecx, ecx"
  ],
  [
   1865916483,
   "jne 0x6f37a05a"
  ],
  [
   1865916485,
   "mov ecx, dword ptr [ebp + 8]"
  ],
  [
   1865916488,
   "xor edx, edx"
  ],
  [
   1865916490,
   "cmp byte ptr [ebp - 0xd], 1"
  ],
  [
   1865916494,
   "sete dl"
  ],
  [
   1865916497,
   "call 0x6f69f8d0"
  ]
 ],
 "recall_gate": [
  [
   1865915293,
   "mov edi, dword ptr [ebp + 8]"
  ],
  [
   1865915296,
   "cmp edi, 0xa"
  ],
  [
   1865915299,
   "ja 0x6f379b7e"
  ],
  [
   1865915301,
   "mov dword ptr [ebp - 0x68], eax"
  ]
 ],
 "caller_site": [
  [
   1865902239,
   "mov ebx, dword ptr [ebp - 0x10]"
  ],
  [
   1865902242,
   "mov ecx, edi"
  ],
  [
   1865902244,
   "push ebx"
  ],
  [
   1865902245,
   "call 0x6f379b40"
  ]
 ],
 "realize_br": [
  [
   1865916502,
   "push 1"
  ],
  [
   1865916504,
   "jmp 0x6f37a05c"
  ],
  [
   1865916506,
   "push 0"
  ],
  [
   1865916508,
   "mov ecx, esi"
  ],
  [
   1865916510,
   "call 0x6f2735e0"
  ]
 ],
 "s3_add4_at": "0x6f379e65",
 "s3_walk_pin": [
  [
   1865916002,
   "mov edx, dword ptr [ebp + 8]"
  ],
  [
   1865916005,
   "add edx, 4"
  ],
  [
   1865916008,
   "dec dword ptr [ebp - 0x28]"
  ],
  [
   1865916011,
   "mov dword ptr [ebp + 8], edx"
  ],
  [
   1865916014,
   "jne 0x6f379da0"
  ]
 ],
 "s3_early_exit": [
  [
   1865916048,
   "mov dword ptr [ebp + 8], 1"
  ],
  [
   1865916055,
   "jmp 0x6f37a07d"
  ]
 ],
 "s3_deref": [
  [
   1865915927,
   "mov edi, dword ptr [edx]"
  ],
  [
   1865915929,
   "mov byte ptr [ebp - 4], 2"
  ],
  [
   1865915933,
   "test edi, edi"
  ],
  [
   1865915935,
   "je 0x6f379e40"
  ]
 ],
 "ebp8_writes": [
  [
   "0x6f379d92",
   "mov dword ptr [ebp + 8], edx"
  ],
  [
   "0x6f379e6b",
   "mov dword ptr [ebp + 8], edx"
  ],
  [
   "0x6f379e90",
   "mov dword ptr [ebp + 8], 1"
  ],
  [
   "0x6f37a06a",
   "mov dword ptr [ebp + 8], 1"
  ],
  [
   "0x6f37a076",
   "mov dword ptr [ebp + 8], 0"
  ]
 ],
 "wire_block_jumps_in": [],
 "mode_byte_acc": [
  [
   "0x6f379eb6",
   "lea eax, [ebp - 0xd]"
  ],
  [
   "0x6f379eb9",
   "mov byte ptr [ebp - 0xd], 3"
  ],
  [
   "0x6f379ecf",
   "mov cl, byte ptr [ebp - 0xd]"
  ],
  [
   "0x6f379ee5",
   "mov cl, byte ptr [ebp - 0xd]"
  ],
  [
   "0x6f37a04a",
   "cmp byte ptr [ebp - 0xd], 1"
  ]
 ],
 "submit_body": {
  "va": 1869195552,
  "end": 1869195909,
  "bytes": 357,
  "count": 81,
  "sha": "56f204d246c358796968e8b6fd334fcf5f385477c50e7395f2e1e425131ec607",
  "seq": [
   "push ebp",
   "mov ebp, esp",
   "push -1",
   "push 0x6f92d471",
   "mov eax, dword ptr fs:[0]",
   "push eax",
   "sub esp, 0x5d4",
   "mov eax, dword ptr [0x6fb6a774]",
   "xor eax, ebp",
   "mov dword ptr [ebp - 0x10], eax",
   "push esi",
   "push edi",
   "push eax",
   "lea eax, [ebp - 0xc]",
   "mov dword ptr fs:[0], eax",
   "mov edi, edx",
   "mov esi, ecx",
   "mov dword ptr [ebp - 0x5d8], 0",
   "mov dword ptr [ebp - 0x5d4], 0",
   "mov dword ptr [ebp - 0x5d0], 0",
   "mov dword ptr [ebp - 0x5cc], 0",
   "mov dword ptr [ebp - 0x5c8], 0xffffffff",
   "lea eax, [ebp - 0x5d0]",
   "mov dword ptr [ebp - 4], 0",
   "push eax",
   "lea eax, [ebp - 0x5d4]",
   "mov dword ptr [ebp - 0x5dc], 0x6f973210",
   "push eax",
   "lea eax, [ebp - 0x5d8]",
   "push eax",
   "lea ecx, [ebp - 0x5dc]",
   "call dword ptr [0x6f973210]",
   "mov al, byte ptr [esi + 0x14]",
   "lea ecx, [ebp - 0x5dc]",
   "mov byte ptr [ebp - 0x5e0], al",
   "push dword ptr [ebp - 0x5e0]",
   "mov dword ptr [ebp - 4], 1",
   "call 0x6f04dfa0",
   "mov edx, esi",
   "lea ecx, [ebp - 0x5dc]",
   "call 0x6f314500",
   "mov edx, edi",
   "lea ecx, [ebp - 0x5dc]",
   "call 0x6f30f1b0",
   "mov dword ptr [ebp - 0x5dc], 0x6f973210",
   "mov eax, dword ptr [ebp - 0x5d0]",
   "mov dword ptr [ebp - 4], 2",
   "cmp eax, -1",
   "je 0x6f69aa33",
   "lea eax, [ebp - 0x5d0]",
   "push eax",
   "lea eax, [ebp - 0x5d4]",
   "push eax",
   "lea eax, [ebp - 0x5d8]",
   "push eax",
   "lea ecx, [ebp - 0x5dc]",
   "call dword ptr [0x6f973214]",
   "mov eax, dword ptr [ebp - 0x5d0]",
   "mov dword ptr [ebp - 4], 0xffffffff",
   "mov dword ptr [ebp - 0x5dc], 0x6f95211c",
   "cmp eax, -1",
   "je 0x6f69aa6a",
   "lea eax, [ebp - 0x5d0]",
   "push eax",
   "lea eax, [ebp - 0x5d4]",
   "push eax",
   "lea eax, [ebp - 0x5d8]",
   "push eax",
   "lea ecx, [ebp - 0x5dc]",
   "call dword ptr [0x6f952120]",
   "mov ecx, dword ptr [ebp - 0xc]",
   "mov dword ptr fs:[0], ecx",
   "pop ecx",
   "pop edi",
   "pop esi",
   "mov ecx, dword ptr [ebp - 0x10]",
   "xor ecx, ebp",
   "call 0x6f771125",
   "mov esp, ebp",
   "pop ebp",
   "ret"
  ],
  "after": "cc cc cc cc"
 },
 "submit_indirect": [
  "0x6f69a9af call dword ptr [0x6f973210]",
  "0x6f69aa27 call dword ptr [0x6f973214]",
  "0x6f69aa64 call dword ptr [0x6f952120]"
 ],
 "define_body_head": {
  "va": 1869215216,
  "bytes": 288,
  "count": 89,
  "sha": "c6701829b061f47f901a455005b42b09e0a62c8cec8a00dd6b3172276478bb70"
 },
 "define_packet_pin": [
  [
   1869215291,
   "mov dword ptr [ebp - 0x38], 0xa0017"
  ],
  [
   1869215298,
   "mov dword ptr [ebp - 0x34], 0"
  ],
  [
   1869215305,
   "mov dword ptr [ebp - 0x30], 2"
  ],
  [
   1869215312,
   "mov word ptr [ebp - 0x2c], 0x17"
  ],
  [
   1869215318,
   "mov dword ptr [ebp - 0x40], 0x6f986dd0"
  ],
  [
   1869215325,
   "mov dword ptr [ebp - 0x24], 0"
  ],
  [
   1869215332,
   "mov dword ptr [ebp - 0x20], 0"
  ],
  [
   1869215339,
   "mov dword ptr [ebp - 0x1c], 0"
  ],
  [
   1869215346,
   "mov byte ptr [ebp - 0x28], cl"
  ],
  [
   1869215349,
   "lea ecx, [ebp - 0x24]"
  ],
  [
   1869215352,
   "push ebx"
  ]
 ],
 "define_caller": [
  [
   1865902219,
   "call 0x6f2753f0"
  ],
  [
   1865902224,
   "lea edx, [ebp - 0x34]"
  ],
  [
   1865902227,
   "mov ecx, ebx"
  ],
  [
   1865902229,
   "call 0x6f69f5f0"
  ]
 ],
 "s4_snap_call": [
  [
   1865916071,
   "push 0"
  ],
  [
   1865916073,
   "mov ecx, dword ptr [ebp - 0x2c]"
  ],
  [
   1865916076,
   "push 0"
  ],
  [
   1865916078,
   "push 1"
  ],
  [
   1865916080,
   "push 1"
  ],
  [
   1865916082,
   "push eax"
  ],
  [
   1865916083,
   "push dword ptr [ebp - 0x38]"
  ],
  [
   1865916086,
   "lea eax, [ebp - 0xd]"
  ],
  [
   1865916089,
   "mov byte ptr [ebp - 0xd], 3"
  ],
  [
   1865916093,
   "push eax"
  ],
  [
   1865916094,
   "lea eax, [ebp - 0x48]"
  ],
  [
   1865916097,
   "push eax"
  ],
  [
   1865916098,
   "mov eax, dword ptr [ebp - 0x24]"
  ],
  [
   1865916101,
   "movzx eax, word ptr [eax + 0x28]"
  ],
  [
   1865916105,
   "push eax"
  ],
  [
   1865916106,
   "call 0x6f373c00"
  ]
 ],
 "q0_budget": [
  [
   1865915353,
   "out dx, eax"
  ],
  [
   1865915354,
   "push dword ptr [ebx]"
  ],
  [
   1865915356,
   "leave"
  ],
  [
   1865915357,
   "mov esi, eax"
  ],
  [
   1865915359,
   "call 0x6f0576f0"
  ],
  [
   1865915364,
   "mov dword ptr [ebp - 0x38], eax"
  ],
  [
   1865915367,
   "test eax, eax"
  ],
  [
   1865915369,
   "je 0x6f379bf7"
  ],
  [
   1865915371,
   "mov eax, 0xc"
  ],
  [
   1865915376,
   "sub eax, esi"
  ],
  [
   1865915378,
   "mov dword ptr [ebp - 0x1c], eax"
  ],
  [
   1865915381,
   "jmp 0x6f379bfe"
  ],
  [
   1865915383,
   "mov dword ptr [ebp - 0x1c], 0xc"
  ],
  [
   1865915390,
   "call 0x6f677e90"
  ]
 ],
 "stubA": {
  "va": 1862280336,
  "end": 1862280467,
  "bytes": 131,
  "count": 36,
  "sha": "5dcd6fa072e6bd153933a6b37b65133ac13b5b5c29af8c8b832961a62f9317c8",
  "seq": [
   "push ebp",
   "mov ebp, esp",
   "push -1",
   "push 0x6f8b0e1e",
   "mov eax, dword ptr fs:[0]",
   "push eax",
   "mov eax, dword ptr [0x6fb6a774]",
   "xor eax, ebp",
   "push eax",
   "lea eax, [ebp - 0xc]",
   "mov dword ptr fs:[0], eax",
   "mov ecx, 0x6fbb8800",
   "call 0x6f157040",
   "push 0x6f1571f0",
   "push 0x6f157100",
   "push 8",
   "push 0xc",
   "push 0x6fbb8820",
   "mov dword ptr [ebp - 4], 0",
   "call 0x6f771ab4",
   "push 0x6f057130",
   "push 0x6f057050",
   "push 8",
   "push 0xc",
   "push 0x6fbb8880",
   "mov byte ptr [ebp - 4], 1",
   "call 0x6f771ab4",
   "push 0x6f942df0",
   "call 0x6f77121f",
   "add esp, 4",
   "mov ecx, dword ptr [ebp - 0xc]",
   "mov dword ptr fs:[0], ecx",
   "pop ecx",
   "mov esp, ebp",
   "pop ebp",
   "ret"
  ],
  "after": "cc cc cc cc"
 },
 "stubB_head": {
  "va": 1862280608,
  "bytes": 131,
  "count": 36,
  "sha": "d85854843a2f93101578ef5b3865746f7e72d4c0928a7fd5b60c80233cf92a56"
 },
 "stub_diff_off": [
  6,
  7,
  40,
  41,
  71,
  72,
  99,
  100,
  104,
  105,
  109,
  110
 ],
 "stubB_atexit": "0x6f942ec0",
 "q_body": {
  "va": 1862629104,
  "end": 1862629255,
  "bytes": 151,
  "count": 64,
  "sha": "26f51df341f20ec50544a2a0a563a109831bbe3332c75d9e24dde89f3fcec407",
  "seq": [
   "push ebp",
   "mov ebp, esp",
   "sub esp, 8",
   "mov dword ptr [ebp - 4], ecx",
   "xor ecx, ecx",
   "push edi",
   "call 0x6f04efb0",
   "mov edi, eax",
   "test edi, edi",
   "je 0x6f057780",
   "push ebx",
   "mov ebx, edi",
   "and ebx, 7",
   "push esi",
   "push 0",
   "lea esi, [ebx + ebx*2]",
   "lea eax, [esi*4 + 0x6fbb8820]",
   "mov ecx, eax",
   "mov dword ptr [ebp - 8], eax",
   "call 0x6f157840",
   "mov ecx, dword ptr [esi*4 + 0x6fbb8888]",
   "test ecx, ecx",
   "jle 0x6f05773c",
   "nop",
   "cmp dword ptr [ecx + 0xc], edi",
   "je 0x6f05774f",
   "mov ecx, dword ptr [ecx + 8]",
   "test ecx, ecx",
   "jg 0x6f057730",
   "mov ecx, dword ptr [ebp - 8]",
   "push 0",
   "call 0x6f158460",
   "pop esi",
   "pop ebx",
   "xor eax, eax",
   "pop edi",
   "mov esp, ebp",
   "pop ebp",
   "ret",
   "mov edx, dword ptr [ebp - 4]",
   "call 0x6f05ade0",
   "mov esi, eax",
   "cmp ebx, -1",
   "je 0x6f057777",
   "cmp ebx, 8",
   "sbb eax, eax",
   "and ebx, 7",
   "inc eax",
   "push eax",
   "lea eax, [ebx + ebx*2]",
   "lea ecx, [eax*4 + 0x6fbb8820]",
   "call 0x6f158460",
   "mov eax, esi",
   "pop esi",
   "pop ebx",
   "pop edi",
   "mov esp, ebp",
   "pop ebp",
   "ret",
   "xor eax, eax",
   "pop edi",
   "mov esp, ebp",
   "pop ebp",
   "ret"
  ],
  "after": "cc cc cc cc"
 },
 "q_e8_sites": 79,
 "q_e9_sites": [
  "0x6f09a995",
  "0x6f09a9a5",
  "0x6f09aa32"
 ],
 "q_bucket_head_form": "mov ecx, dword ptr [esi*4 + 0x6fbb8888] with esi=3*idx => idx*12",
 "pred_body": {
  "va": 1862643168,
  "end": 1862643281,
  "bytes": 113,
  "count": 51,
  "sha": "bb0b117434bca0829cb5eea076e03efd39c73604f0f41df23d22c300ab621ba7",
  "seq": [
   "push ebp",
   "mov ebp, esp",
   "push ecx",
   "push esi",
   "mov esi, ecx",
   "push edi",
   "mov edi, edx",
   "test esi, esi",
   "jne 0x6f05adfd",
   "push 0x57",
   "call 0x6f120622",
   "pop edi",
   "xor eax, eax",
   "pop esi",
   "mov esp, ebp",
   "pop ebp",
   "ret",
   "lea eax, [esi + 0x10]",
   "push ebx",
   "mov ecx, eax",
   "mov dword ptr [ebp - 4], eax",
   "xor ebx, ebx",
   "call 0x6f1577e0",
   "mov ecx, dword ptr [esi + 0x1d0]",
   "test ecx, ecx",
   "jle 0x6f05ae40",
   "cmp dword ptr [ecx + 8], edi",
   "je 0x6f05ae3b",
   "mov eax, dword ptr [esi + 0x1c8]",
   "mov ecx, dword ptr [eax + ecx + 4]",
   "test ecx, ecx",
   "jg 0x6f05ae17",
   "mov ecx, dword ptr [ebp - 4]",
   "call 0x6f158440",
   "mov eax, ebx",
   "pop ebx",
   "pop edi",
   "pop esi",
   "mov esp, ebp",
   "pop ebp",
   "ret",
   "mov ebx, 1",
   "mov ecx, dword ptr [ebp - 4]",
   "call 0x6f158440",
   "mov eax, ebx",
   "pop ebx",
   "pop edi",
   "pop esi",
   "mov esp, ebp",
   "pop ebp",
   "ret"
  ],
  "after": "cc cc cc cc"
 },
 "q_sites_total": 79,
 "q_arg_hist": {
  "reg 2": 19,
  "unknown": 9,
  "0": 25,
  "reg 1": 9,
  "imm 0x112": 9,
  "imm 0x113": 8
 },
 "q_modal_chain": [
  "0x6f09b638",
  "0x6f09b64c",
  "0x6f09b66c"
 ],
 "ctor_body_head": {
  "va": 1862649376,
  "bytes": 462,
  "count": 90,
  "sha": "6ccf8b6a5c651e3a4fefbc6960f0bdb96d8a9af30a527f38d1590de66423027c"
 },
 "ctor_key_pins": {
  "vft_slot": "0x6f956614",
  "cs": "+0x10",
  "registry_ptr": "+0x30 = 0x6f9565fc",
  "static_array": "+0x5c (0xc x 0x1d, helpers 0x6f05c310/0x6f05c950)",
  "lists": "+0x1bc/+0x1c0 self-pair, +0x1c4=0, +0x1c8=0(base), +0x1cc/+0x1d0 self-pair(head)",
  "ret": "0x14"
 },
 "factory_body_head": {
  "va": 1862655888,
  "bytes": 369,
  "count": 109,
  "sha": "8b289ea3b358de2b8149880fd055896f47e9f4d2fece17f9f2b9a0d64a1bc5d5"
 },
 "factory_pins": {
  "alloc": "push 0x214; call 0x6f120628 (tag 0x6f956624)",
  "ctor_site": "0x6f05e07a",
  "reg999": [
   "0x6f05e0b6 edx=7",
   "0x6f05e0d7 edx=4"
  ],
  "reg_imm": "0x447a0000 = 999.0f",
  "tail": "0x6f05e0de call 0x6f05d5d0",
  "e8_callers": 0
 },
 "disp1_head": {
  "va": 1862629584,
  "bytes": 211,
  "count": 81,
  "sha": "6c8fa2de8ed5afb473ec900414110837fbba2518bdfe311c3e5aa6c5cb78b211"
 },
 "disp2_head": {
  "va": 1862629808,
  "bytes": 196,
  "count": 75,
  "sha": "892994bfa245e82cfa7e149d45cfe5619491e416e2a36d60a2a5a120e19d1d38"
 },
 "disp_state_gate": "cmp dword ptr [edi + 0x2c], 2; sete bl => teardown-state refuse",
 "disp1_callers": {
  "0x6f794a60": [
   "0x6f794aaa"
  ],
  "0x6f84b08b": [
   "0x6f84b10f"
  ],
  "0x6f850ab0": [
   "0x6f850afb"
  ],
  "0x6f85faea": [
   "0x6f85fb00"
  ],
  "0x6f8649e0": [
   "0x6f864a44"
  ],
  "0x6f875540": [
   "0x6f875589"
  ]
 },
 "disp2_callers": {
  "0x6f30f170": [
   "0x6f30f19d"
  ]
 },
 "adder_body": {
  "va": 1862646544,
  "end": 1862646626,
  "bytes": 82,
  "count": 34,
  "sha": "fa9520e1c0908c408d0fdaf5adb934ca2b4421d874de01603f03eb046d1cf0aa",
  "seq": [
   "push ebp",
   "mov ebp, esp",
   "mov eax, dword ptr [ebp + 0x10]",
   "push esi",
   "push edi",
   "or eax, 8",
   "mov edi, ecx",
   "push eax",
   "mov eax, dword ptr [ebp + 0xc]",
   "push -2",
   "push 0x6fb7b7e8",
   "add eax, 0xc",
   "push eax",
   "call 0x6f120628",
   "mov esi, eax",
   "test esi, esi",
   "je 0x6f05bb46",
   "mov dword ptr [esi], 0",
   "mov dword ptr [esi + 4], 0",
   "jmp 0x6f05bb48",
   "xor esi, esi",
   "mov eax, dword ptr [ebp + 8]",
   "test eax, eax",
   "je 0x6f05bb5a",
   "push 0",
   "push eax",
   "push esi",
   "mov ecx, edi",
   "call 0x6f05b920",
   "pop edi",
   "mov eax, esi",
   "pop esi",
   "pop ebp",
   "ret 0xc"
  ],
  "after": "cc cc cc cc"
 },
 "adder_3ch_zero": {
  "e8": 0,
  "e9": 0,
  "data": 0
 },
 "getter_body": {
  "va": 1862647200,
  "end": 1862647219,
  "bytes": 19,
  "count": 7,
  "sha": "f24f6466ef0493045e7520d711f5b7ffc64f6cb9ecb7504608bd7bd428f4d024",
  "seq": [
   "push esi",
   "mov esi, ecx",
   "lea ecx, [esi + 0x10]",
   "call 0x6f1577e0",
   "lea eax, [esi + 0x1c8]",
   "pop esi",
   "ret"
  ],
  "after": "cc cc cc cc"
 },
 "destroy_body_head": {
  "va": 1862647472,
  "bytes": 43,
  "count": 12,
  "sha": "6136086e63a0eac610f15b59b771ef8ff3a989e8a4e202a1ad1be45f46696cce"
 },
 "type_table": {
  "0x6f9565fc": "0x6f05d8a0",
  "0x6f956600": "0x6fa6d4a0",
  "0x6f956604": "0x6f05d2f0",
  "0x6f956608": "0x6fa6d48c",
  "0x6f95660c": "0x6f05d390",
  "0x6f956610": "0x6fa6d374",
  "0x6f956614": "0x6f05d420"
 },
 "pool_desc": {
  "0x6fa6d4a0": [
   "0x0",
   "0x0",
   "0x0",
   "0x6fb7b900"
  ],
  "0x6fa6d48c": [
   "0x0",
   "0x0",
   "0x0",
   "0x6fb7b8c8"
  ],
  "0x6fa6d374": [
   "0x0",
   "0x0",
   "0x0",
   "0x6fb7b60c"
  ]
 },
 "pool_frees_tag": "0x6fb7b7e8",
 "pool_tag_hosts": [],
 "pool_tag_refs": [
  [
   "0x6f05aa1e",
   "push 0x6fb7b7e8",
   "0x6f05a9e0"
  ],
  [
   "0x6f05ac52",
   "push 0x6fb7b7e8",
   "0x6f05ac00"
  ],
  [
   "0x6f05bb23",
   "push 0x6fb7b7e8",
   "0x6f05bb10"
  ],
  [
   "0x6f05c142",
   "push 0x6fb7b7e8",
   "0x6f05c0e5"
  ],
  [
   "0x6f05c179",
   "push 0x6fb7b7e8",
   "0x6f05c0e5"
  ]
 ],
 "strings": {
  "evt_sched_cpp": [
   "0x6f956624",
   "EvtSched.cpp"
  ],
  "engine_x": [
   "0x6f956618",
   "Engine %x"
  ],
  "ctx_interactive": [
   "0x6f95664c",
   "Context: interactive = %u, idleTime = %u"
  ]
 },
 "teardown_head": {
  "va": 1862662928,
  "bytes": 254,
  "count": 85,
  "sha": "db3e058428a335c74374526d28962ff8c65cc33baf13db632be59f087ca2d54d"
 },
 "teardown_pins": {
  "key": "[obj+0xc]",
  "state_trans": "FUN_6f05ae90 edx=3/4",
  "self_delete": "mov eax,[edi]; call [eax] => FUN_6f05d420 dispatch",
  "bucket_walk": "cmp [ecx+0xc],ebx; mov ecx,[ecx+8]; jg"
 },
 "ctx_delete_dispatch": {
  "va": "0x6f05d420",
  "bytes": 43,
  "count": 18,
  "calls": [
   "0x6f05cdf0",
   "0x6f1205ce"
  ]
 },
 "verdict": {
  "wire_arg": "组号原值 (ECX=[ebp+8]; 组号门 cmp edi,0xa; caller push ebx=[ebp-0x10])",
  "plus4_root": "S3 TRef 拷贝环行走指针 add edx,4 @0x6f379e65（每元素 4B）；拷贝路径早退 mov [ebp+8],1; jmp 0x6f37a07d 不经 wire",
  "packet_layout": "FUN_6f69f8d0 栈包 {+0 desc 0x6f986ddc, +8 0x000a0018, +0x10 2, +0x14 word 0x18, +0x18 byte(模式字节==1?1:3)·本体恒3, +0x19 byte 组号}",
  "submit": "FUN_6f69a920 读 [pkt+0x14]=0x18 → FUN_6f04dfa0 → FUN_6f314500(pkt) → FUN_6f30f1b0(edi=0)",
  "sink_domain": "EvtSched（'EvtSched.cpp' @0x6f956624 同带锚）",
  "q_semantics": "q(arg)=当前线程 EvtSched ctx 的 +0x1c8 挂链含 +8==arg 元素（79 站 arg 谱 {0:25,1:9,2:19,0x112:9,0x113:8}）",
  "q0_value_source": "元素插入方 0x6f05bb10/bab0 三通道零静态引用（值由调用方写 elem+8）＝值 0 元素业务语义沿留",
  "e0335_join": "FUN_6f373c00 第 4 参（e0335『int *pFlag?』占位）＝q(0) 返回值（组唤回站 0x6f379eb3 机读）"
 }
}''')


# ================= S0/S1 =================
check("S0 Game.dll sha256 == P", hashlib.sha256(data).hexdigest() == P["dll_sha"])
check("S1 .text span == P", [hex(tva), hex(trsize)] == P["text"])

# ================= W 面（③ wire 实参定谳） =================
wb = body(0x6F69F8D0)
check("W1 FUN_6f69f8d0 body 身份（128B/33 sha seq after）", wb == P["wire_body"])
check("W2 wire E8 恰 1 站 0x6f37a051 / E9 零 / dword 零（全镜像）",
      [hex(s) for s in e8c(0x6F69F8D0)] == P["wire_e8_sites"] and [hex(s) for s in e9c(0x6F69F8D0)] == P["wire_e9_sites"] and dwords_refs(0x6F69F8D0) == P["wire_dword_refs"])
check("W3 wire 站实参构造窗 0x6f37a03e..0x6f37a056 == P（mov ecx,[ebp+8]/cmp byte[ebp-0xd],1/sete dl）", win(0x6F37A03E, 0x6F37A056) == [[a, t] for a, t in P["wire_site_ctx"]])
check("W4 组号门 S1（mov edi,[ebp+8]/cmp edi,0xa/ja）== P", win(0x6F379B9D, 0x6F379BA9) == [[a, t] for a, t in P["recall_gate"]])
_cs = win(0x6F37689F, 0x6F3768AA)
check("W5 caller 站 0x6f3768a5（mov ebx,[ebp-0x10]=组号原值/push ebx/call）== P",
      _cs == [[a, t] for a, t in P["caller_site"]] and "mov ebx, dword ptr [ebp - 0x10]" in dict(_cs).values() and "push ebx" in dict(_cs).values())
check("W6 Realize 1/0 分支（失败旗 [ebp-0x30] test/jne；push 1/push 0）== P", win(0x6F37A056, 0x6F37A063) == [[a, t] for a, t in P["realize_br"]])
check("W7 S3 拷贝环 add edx,4 @0x6f379e65＋早退 mov [ebp+8],1;jmp 0x6f37a07d＋行走解引用 == P",
      win(0x6F379E62, 0x6F379E74) == [[a, t] for a, t in P["s3_walk_pin"]] and win(0x6F379E90, 0x6F379E9C) == [[a, t] for a, t in P["s3_early_exit"]] and win(0x6F379E17, 0x6F379E22) == [[a, t] for a, t in P["s3_deref"]] and "add edx, 4" in dict(win(0x6F379E62, 0x6F379E74)).values())
ins_rb, _ = lin_walk(0x6F379B40, maxb=(0x6F37A14C - 0x6F379B40) + 64)
_w8 = [[hex(a), t] for a, sz, t in ins_rb if "ebp + 8]" in t and t.startswith("mov dword ptr")]
check("W8 [ebp+8] 全体写站恰 5 {0x6f379d92,0x6f379e6b,0x6f379e90=S3 环/早退·0x6f37a06a,0x6f37a076=wire 后} == P", _w8 == P["ebp8_writes"])
_jin = []
for a, sz, t in ins_rb:
    if t.startswith(("j", "c")) and t.split()[-1].startswith("0x"):
        try:
            tgt = int(t.split()[-1], 16)
        except ValueError:
            continue
        if 0x6F37A03E <= tgt < 0x6F37A056:
            _jin.append([hex(a), t])
check("W9 wire 块 [0x6f37a03e,0x6f37a056) 跳入边恰 0（唯一前驱=S5 顺序流）", _jin == P["wire_block_jumps_in"] and _jin == [])
_md = [[hex(a), t] for a, sz, t in ins_rb if "ebp - 0xd]" in t]
check("W10 模式字节 [ebp-0xd] 访问恰 5（唯一写站 0x6f379eb9 = 3）== P", _md == P["mode_byte_acc"] and dict((a, t) for a, t in _md)["0x6f379eb9"] == "mov byte ptr [ebp - 0xd], 3")
sb = body(0x6F69A920)
check("W11 FUN_6f69a920 包提交体身份（357B/81 sha）＋读 [pkt+0x14]=0x18/FUN_6f04dfa0/FUN_6f314500/FUN_6f30f1b0＋间接三站 == P",
      sb == P["submit_body"] and "mov al, byte ptr [esi + 0x14]" in sb["seq"] and "call 0x6f04dfa0" in sb["seq"] and "call 0x6f314500" in sb["seq"] and "call 0x6f30f1b0" in sb["seq"])
db = body(0x6F69F5F0)
check("W12 FUN_6f69f5f0 定义侧 0x17 发送体（包 {0xa0017,word 0x17,byte cl=组号,desc 0x6f986dd0}＋caller ECX=ebx 组号原值）== P",
      {"va": db["va"], "bytes": db["bytes"], "count": db["count"], "sha": db["sha"]} == P["define_body_head"] and win(0x6F69F63B, 0x6F69F67D) == [[a, t] for a, t in P["define_packet_pin"]] and win(0x6F37688B, 0x6F37689A) == [[a, t] for a, t in P["define_caller"]])
check("W13 FUN_6f373c00 九参形（S4：arg4=[ebp-0x38]=q(0)·arg5=eax 预算·&[ebp-0xd]=3）== P", win(0x6F379EA7, 0x6F379ECF) == [[a, t] for a, t in P["s4_snap_call"]] and "push dword ptr [ebp - 0x38]" in dict(win(0x6F379EA7, 0x6F379ECF)).values())
check("W14 q(0) 预算支（xor ecx,ecx/call/mov [ebp-0x38],eax/test/je/mov eax,0xc/sub eax,esi | mov [ebp-0x1c],0xc）== P", win(0x6F379BD9, 0x6F379C03) == [[a, t] for a, t in P["q0_budget"]])

# ================= K 面（② EvtSched sink 域） =================
sa = body(0x6F002490)
check("K1 动态初始化桩 A 0x6f002490 身份（131B/36 sha）＋cs_init(0x6fbb8800)＋TSStaticArray(0xc,8) 锁组 0x6fbb8820{0x6f157100,0x6f1571f0}＋桶组 0x6fbb8880{0x6f057050,0x6f057130}＋atexit(0x6f942df0) == P",
      sa == P["stubA"] and "call 0x6f157040" in sa["seq"] and "push 0x6fbb8820" in sa["seq"] and "push 0x6fbb8880" in sa["seq"] and "push 0x6f157100" in sa["seq"] and "push 0x6f057050" in sa["seq"] and "push 0x6f942df0" in sa["seq"] and "call 0x6f771ab4" in sa["seq"])
_ba = rd(0x6F002490, 0x6F002513 - 0x6F002490)
_bb = rd(0x6F0025A0, 0x6F002623 - 0x6F0025A0)
_check_b = [i for i in range(min(len(_ba), len(_bb))) if _ba[i] != _bb[i]]
check("K2 孪生桩 B 0x6f0025a0 身份（131B/36 sha）＋12B diff 偏移表＋atexit 0x6f942ec0 == P",
      {"va": body(0x6F0025A0)["va"], "bytes": body(0x6F0025A0)["bytes"], "count": body(0x6F0025A0)["count"], "sha": body(0x6F0025A0)["sha"]} == P["stubB_head"] and _check_b == P["stub_diff_off"])
qb = body(0x6F0576F0)
check("K3 FUN_6f0576f0 own-body 承档复钉（151B/64 sha R581 ④ 同值）＋锁组/桶头 SIB 算式（esi=3*idx → idx*12）＋E8 恰 79 == P",
      qb == P["q_body"] and len(e8c(0x6F0576F0)) == P["q_e8_sites"] == 79 and qb["seq"][15] == "lea esi, [ebx + ebx*2]" and qb["seq"][16] == "lea eax, [esi*4 + 0x6fbb8820]" and qb["seq"][20] == "mov ecx, dword ptr [esi*4 + 0x6fbb8888]")
pb = body(0x6F05ADE0)
check("K4 FUN_6f05ade0 谓词体承档复钉（113B/51 sha）＋head=[esi+0x1d0]/elem+8==arg/next=[eax+ecx+4](eax=[esi+0x1c8] 基)＋push 0x57 断言 == P",
      pb == P["pred_body"] and pb["seq"][23] == "mov ecx, dword ptr [esi + 0x1d0]" and pb["seq"][26] == "cmp dword ptr [ecx + 8], edi" and pb["seq"][28] == "mov eax, dword ptr [esi + 0x1c8]" and pb["seq"][9] == "push 0x57")
_hist = {}
for s in e8c(0x6F0576F0):
    _hist[q_ecx_class(s)] = _hist.get(q_ecx_class(s), 0) + 1
check("K5 q 79 站实参谱机读 == P（{0:25, reg2:19, unknown:9, reg1:9, imm 0x112:9, imm 0x113:8}）＋{2,1,0} 链三站与 0x112/0x113 站在册",
      _hist == P["q_arg_hist"] and all(hex(s) in [x[0] for x in [(hex(y), 0) for y in e8c(0x6F0576F0)]] for s in (0x6F09B638, 0x6F09B64C, 0x6F09B66C)))
ct = body(0x6F05C620)
check("K6 ctx ctor FUN_6f05c620 身份（462B/90 sha ret 0x14）＋[esi]=0x6f956614/cs@+0x10/[esi+0x30]=0x6f9565fc/静态数组(0xc,0x1d)@+0x5c/列表 {+0x1bc,+0x1c0}+0x1c4=0+0x1c8=0(base)+{+0x1cc,+0x1d0}(head) == P",
      {"va": ct["va"], "bytes": ct["bytes"], "count": ct["count"], "sha": ct["sha"]} == P["ctor_body_head"] and ct["seq"][20] == "mov dword ptr [esi], 0x6f956614" and ct["seq"][24] == "mov dword ptr [esi + 0x30], 0x6f9565fc" and ct["seq"][-1] == "ret 0x14" and "mov dword ptr [esi + 0x1c8], 0" in ct["seq"] and "mov dword ptr [esi + 0x1d0], eax" in ct["seq"] and "lea eax, [esi + 0x1cc]" in ct["seq"])
fc = body(0x6F05DF90)
check("K7 工厂 FUN_6f05df90 身份（369B/109 sha）＋alloc 0x214(tag 0x6f956624)＋ctor 站 0x6f05e07a＋FUN_6f05b360×2(999.0f=0x447a0000, edx=7/4)＋尾 FUN_6f05d5d0＋E8 零直调 == P",
      {"va": fc["va"], "bytes": fc["bytes"], "count": fc["count"], "sha": fc["sha"]} == P["factory_body_head"] and "push 0x214" in fc["seq"] and "call 0x6f05c620" in fc["seq"] and "mov dword ptr [esp], 0x447a0000" in fc["seq"] and "call 0x6f05d5d0" in fc["seq"] and e8c(0x6F05DF90) == [])
_tt = {hex(a): hex(u32(a)) if False else hex(int.from_bytes(rd(a, 4), "little")) for a in range(0x6F9565FC, 0x6F956618, 4)}
_pd = {hex(p): [hex(int.from_bytes(rd(p + 4 * i, 4), "little")) for i in range(4)] for p in (0x6FA6D4A0, 0x6FA6D48C, 0x6FA6D374)}
_tagrefs = []
_pat = struct.pack("<I", 0x6FB7B7E8)
_p2 = 0
while True:
    j = traw.find(_pat, _p2)
    if j < 0:
        break
    _p2 = j + 1
    site = tva + j
    for k in range(1, 8):
        st = site - k
        its = list(md.disasm(data[toff + (st - tva) : toff + (st - tva) + 12], st))
        if its and its[0].address == st and st + its[0].size > site:
            _tagrefs.append([hex(st), f"{its[0].mnemonic} {its[0].op_str}", hex(host_of(st))])
            break
check("K8 型/池表 0x6f9565fc..618 机读 == P＋分型池描述符 {0,0,0,池} 三件 == P＋池 tag 0x6fb7b7e8 全 .text 引用恰 5 == P",
      _tt == P["type_table"] and _pd == P["pool_desc"] and _tagrefs == P["pool_tag_refs"])
check("K9 域名锚串机读（'EvtSched.cpp'@0x6f956624/'Engine %x'@0x6f956618/'Context: interactive = %u, idleTime = %u'@0x6f95664c）== P",
      {k: [v[0], find_str(int(v[0], 16), 64)] for k, v in P["strings"].items()} == P["strings"] and find_str(0x6F956624) == "EvtSched.cpp")
d1 = body(0x6F0578D0)
d2 = body(0x6F0579B0)
_h1 = {}
for s in e8c(0x6F0578D0):
    _h1.setdefault(hex(host_of(s)), []).append(hex(s))
_h2 = {hex(host_of(s)): [hex(s)] for s in e8c(0x6F0579B0)}
check("K10 派发孪生 FUN_6f0578d0（211B/81）/FUN_6f0579b0（196B/75）身份＋[ctx+0x2c]==2 拆卸拒收门＋caller 谱（6 网络带宿主＋FUN_6f30f170）== P",
      {"va": d1["va"], "bytes": d1["bytes"], "count": d1["count"], "sha": d1["sha"]} == P["disp1_head"] and {"va": d2["va"], "bytes": d2["bytes"], "count": d2["count"], "sha": d2["sha"]} == P["disp2_head"] and d1["seq"][50] == "cmp dword ptr [edi + 0x2c], 2" and d2["seq"][45] == "cmp dword ptr [edi + 0x2c], 2" and _h1 == P["disp1_callers"] and _h2 == P["disp2_callers"])
ab = body(0x6F05BB10)
_3ch = {"e8": len(e8c(0x6F05BB10)), "e9": len(e9c(0x6F05BB10)), "data": len([r for r in dwords_refs(0x6F05BB10) if r[0] != ".text"])}
gt = body(0x6F05BDA0)
de = body(0x6F05BEB0)
check("K11 元素添加方 FUN_6f05bb10 身份（82B/34 sha ret 0xc·池 0x6fb7b7e8/size+0xc/flags|8/[elem]{0,0}/插位 0 跳过/FUN_6f05b920）＋三通道零 == P＋getter 0x6f05bda0（19B/7 lea [&node+0x1c8]）＋析构 0x6f05beb0（43B/12→FUN_6f05a9e0）== P",
      ab == P["adder_body"] and _3ch == P["adder_3ch_zero"] and _3ch == {"e8": 0, "e9": 0, "data": 0} and ab["seq"][13] == "call 0x6f120628" and "push 0x6fb7b7e8" in ab["seq"] and "call 0x6f05b920" in ab["seq"] and ab["seq"][-1] == "ret 0xc" and gt == P["getter_body"] and {"va": de["va"], "bytes": de["bytes"], "count": de["count"], "sha": de["sha"]} == P["destroy_body_head"])
td = body(0x6F05FB10)
cd = body(0x6F05D420)
check("K12 拆卸体 FUN_6f05fb10 身份（254B/85 sha·[obj+0xc]=TLS 键桶走查·FUN_6f05ae90 态 3/4·[[edi]]()=FUN_6f05d420 自删）＋FUN_6f05d420 43B/18{call 0x6f05cdf0, FUN_6f1205ce} == P",
      {"va": td["va"], "bytes": td["bytes"], "count": td["count"], "sha": td["sha"]} == P["teardown_head"] and "call 0x6f05ae90" in td["seq"] and "call dword ptr [eax]" in td["seq"] and cd["bytes"] == 43 and cd["count"] == 18 and "call 0x6f05cdf0" in cd["seq"] and "call 0x6f1205ce" in cd["seq"])

# ================= 摘要 =================
Z = P
H = P["q_arg_hist"]
lines = [
    "GRPWIRE-EV43＝battle 台账 R584（BATTLE-GRPWIRE-EV 取证窗）＝E-0328 增补五十五＝R582 节沿留移交②③取证",
    "（组唤回 wire 实参「组号+4」语义机械定谳＋FUN_6f0576f0 业务名/q(0) 语义/EvtSched 域 join；纯取证零码·零 REA job〔零桥 capstone＋PE 直读〕零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates；全量未跑〔多窗口令〕）",
    "W1 ③定谳＝**wire 实参＝组号原值（0..10），「+4」不成立（勘正候选）**＝FUN_6f69f8d0 E8 全镜像恰 1 站 0x6f37a051∈FUN_6f379b40（E9/dword 零）＝站窗 mov ecx,[ebp+8]/xor edx,edx/cmp byte[ebp-0xd],1/sete dl/call＝FUN_6f379b40 S1 组号门 mov edi,[ebp+8]/cmp edi,0xa/ja 0x6f379b7e＝caller 0x6f3768a5 mov ebx,[ebp-0x10]（FUN_6f376360 数字键支组号原值）/push ebx/call＝**wire 块 [0x6f37a03e,0x6f37a056) 跳入边恰 0（唯一前驱=S5 顺序流）**＋[ebp+8] 全体写站恰 5 {0x6f379d92/0x6f379e6b/0x6f379e90＝S3 拷贝环/早退·0x6f37a06a/0x6f37a076＝wire 站之后}＝**wire 站唯一可达路径上 [ebp+8]＝原始 arg1＝组号（S2/S4 零写·S3 三写全在早退路径）**",
    "W2 「+4」机读根＝S3 容器 A→B TRef 拷贝环行走指针 `add edx,4` @0x6f379e65（每元素 4B 步进·[ebp+8]=[ebp-0x50]+4n＝源数组尾后指针）＝**拷贝路径正常出口 `mov dword ptr [ebp+8],1` @0x6f379e90＋`jmp 0x6f37a07d` @0x6f379e97 早退返 1 不经 wire 站**＝R581 定谳①『FUN_6f69f8d0(组号+4, dl=[模式字节==1])』的「+4」应删（历史节原文不回改·本节勘正候选成立）＝R580/R582 消费注记「组号+4 未证」口径就此闭合为「组号原值已证·+4 勘正候选成立」",
    "W3 wire 包布局（FUN_6f69f8d0 栈包 33 条 SEQ 全钉 sha " + Z["wire_body"]["sha"][:16] + "…）＝{+0 描述符 0x6f986ddc, +4 0, +8 **0x000a0018**, +0xc 0, +0x10 2, +0x14 **word 0x0018**, +0x18 byte（EDX==0?3:1＝模式字节==1?1:3·本体 [ebp-0xd] 唯一写站 0x6f379eb9 恒 3 → **包 +0x18 恒 3**）, +0x19 **byte cl＝组号**}＝FUN_6f69a920 提交链＝mov al,[esi+0x14]（子码 0x18）→FUN_6f04dfa0→FUN_6f314500(pkt)→FUN_6f30f1b0(edi=0)＋间接三站 [0x6f973210]/[0x6f973214]/[0x6f952120]＝e0210d18-sendband 码imm32/子码imm16 既档对合＝e0262 0x18 包装族 join",
    "W4 定义侧对合＝FUN_6f69f5f0（0x17 发送体·caller 0x6f37688b）＝ECX=ebx 组号原值/packet {desc 0x6f986dd0, +4 0x000a0017, +0xc 2, +0x10 word 0x17, **+0x14 byte 组号**}＋FUN_6f2753f0 写入原语站同窗＝**定义/唤回两发送体均零 +4（组号域 0..9/0..10 原值上 wire）**",
    "W5 Realize 布尔对合＝失败旗 [ebp-0x30]==0 → wire 发送＋`push 1`；旗!=0 → `push 0` 跳过 wire＝FUN_6f2735e0 Realize 实参与 wire 同布尔（R582 消费注记 (5) 机读坐实）",
    "K1 ②sink 注册表结构首钉＝**EvtSched 全局注册表 {CS 0x6fbb8800, 锁组 TSStaticArray(0xc,8)@0x6fbb8820, 桶组 TSStaticArray(0xc,8)@0x6fbb8880}**＝动态初始化桩 A 0x6f002490（131B/36 sha " + Z["stubA"]["sha"][:16] + "…·零 E8 callers＝CRT init 表通道）＝cs_init 0x6f157040(cs)＋FUN_6f771ab4(锁组,0xc,8,{0x6f157100,0x6f1571f0}＝e0341 L433 同 ctor/dtor 对 join)＋FUN_6f771ab4(桶组,0xc,8,{0x6f057050,0x6f057130})＋atexit(0x6f942df0)＝孪生桩 B 0x6f0025a0（131B/36 sha " + Z["stubB_head"]["sha"][:16] + "…·12B diff 偏移 {6,7,40,41,71,72,99,100,104,105,109,110}·atexit 0x6f942ec0）＝**桶头实读形 [idx*12+0x6fbb8888]＝bucket[idx]+8（SIB scale4×esi=3*idx——修正 recon 期 idx*4 误读）**",
    "K2 桶链节点＝**R571 增补四十六 ctx 对象本体（JOIN）**＝FUN_6f05c620 ctor（462B/90 sha " + Z["ctor_body_head"]["sha"][:16] + "…·ret 0x14）＝[+0]=0x6f956614（型表尾项址·[[ctx+0]]()＝FUN_6f05d420 自删·非 RTTI vft 承 R571 读法）＋CS@+0x10（=FUN_6f05ade0 查询锁同址）＋[+0x30]=0x6f9565fc handler 注册表＋静态数组(0xc,0x1d)@+0x5c{0x6f05c310,0x6f05c950}＋列表 {+0x1bc,+0x1c0} 自哨兵对＋+0x1c4=0＋**+0x1c8=0（挂链基·恒零→查询 next=[base+elem+4]≡elem->+4 的 SIB 基零形机证）**＋{+0x1cc,+0x1d0} 自哨兵对（head）＝对象 0x214B（工厂 FUN_6f05df90 369B/109·池 0x6f120628 tag 0x6f956624·E8 零直调＝E9 0x6f057214 thunk 通道 host 0x6f057210）＋FUN_6f05b360×2 注册 999.0f(0x447a0000) 双项（edx=7/4）＋FUN_6f05d5d0 调度注册尾",
    "K3 **域名锚＝'EvtSched.cpp' @0x6f956624**（byte-find 机读）＋'Engine %x' @0x6f956618＋'Context: interactive = %u, idleTime = %u' @0x6f95664c（工厂 FUN_6f159c60 OsCall 装入体日志）＝**FUN_6f0576f0 业务名域归属就此定谳＝EvtSched（事件调度器）域——R581 沿留⑤/R582 沿留②「可能归 E-0129 定时器域窗」指针精化为 EvtSched 域（勘正候选·E-0129 的 FUN_6f057d50 定时器仅同带兄弟）**",
    "K4 q 定谳精化＝**q(arg)＝当前线程 EvtSched ctx 的 +0x1c8 挂链含 +8==arg 元素**（FUN_6f05ade0 113B/51 承档复钉 sha 同 R581＝head=[+0x1d0] jle 空链终→elem+8==arg→next=[eax+ecx+4]）＝**79 调用站全镜普查（E8）**＝实参谱 {" + "·".join(f"{k}:{v}" for k, v in sorted(H.items())) + "}＝{0,1,2} 模态链三站 0x6f09b638/64c/66c（e0325 既档 join）＋{0x112,0x113} 键态对 9/8 站（FUN_6f376360/C60/F68F53/3A1F30/3A20A0/673F60/67C4D0/38C60F 族惯式复现）＝e0325「模态窗查询」/R392「键态查询」/R581「预算门」三读法统一为 EvtSched ctx 挂链 tag 查询（值语义=UI 拦截层/键态 tag·业务名不发明·域锚机证）",
    "K5 q(0) 预算支机读＝xor ecx,ecx/call 0x6f0576f0/mov [ebp-0x38],eax/test eax/je→预算 12 | 12−cnt（mov eax,0xc/sub eax,esi）＝[ebp-0x38] 传入 FUN_6f373c00 第 4 参＝**e0335 既档『int *pFlag?』第 4 参占位就此闭合＝q(0) 返回值（int 布尔·非指针·组唤回站 0x6f379eb3 机读）**",
    "K6 EvtSched 元素机件族＝分型表 0x6f9565fc..618 {(0x6f05d8a0 比较器 23B, 池 0x6fa6d4a0→0x6fb7b900)/(0x6f05d2f0 摘链自删 93B [node]=0x6f956604, 池 0x6fa6d48c→0x6fb7b8c8)/(0x6f05d390, 池 0x6fa6d374→0x6fb7b60c)/尾项 0x6f05d420}＝分型池描述符形 {0,0,0,池}＝**元素添加方 FUN_6f05bb10（82B/34 sha）**＝FUN_6f120628 池 0x6fb7b7e8 分配 size+0xc·flags|8→[elem]{0,0}→FUN_6f05b920（句柄双链重链原语·not 形负回链·e0341 自哨兵同族）·**插位 arg==0 时分配不插入**＝getter FUN_6f05bda0（19B/7 锁内 lea [&ctx+0x1c8] 返回表址）＝析构 FUN_6f05beb0（43B/12→FUN_6f05a9e0 链清空环）＝杀柄 FUN_6f057790（33 callers）→FUN_6f0605e0(ecx=节点,edx=柄) 移除＝**添加方/getter 三通道零静态引用（E8/E9/.rdata/.data 数据表全零）＝运行期函数指针频道候选·值 0 元素业务语义沿留**",
    "K7 派发与拆卸闭环＝FUN_6f0578d0（211B/81·6 callers 全网络带 {0x6f794a60/0x6f84b0xx/0x6f850ab0/0x6f85faea/0x6f8649e0/0x6f875540}）/FUN_6f0579b0（196B/75·caller 恰 1＝FUN_6f30f170∈0x6f30f1xx wire 提交带）＝按 TLS 键查 ctx→**[ctx+0x2c]==2 拆卸态拒收门**→FUN_6f05b2b0/FUN_6f05b470（595B 大派发·栈哨兵链入→注册回调环 `call [esi+0xc]`）＝拆卸 FUN_6f05fb10（[obj+0xc]=TLS 键桶走查→FUN_6f05ae90 态 3/4→[[edi]]() 自删）＝FUN_6f05d420→FUN_6f05cdf0（R574「子装配体」正名＝ctx 拆卸·销毁 +0x1c8 挂链）＝**E-0129 域既档谱 join 面＝FUN_6f057790 杀柄/FUN_6f057d50 定时器/FUN_6f0579b0 分发器同带原语全部落 EvtSched 域**",
    "V1 对账＝调度基点 d38a403b1＝fetch HEAD==origin/main 零前移＝台账末节现读 R581（占用至 R582·R583 同轮 CTRLGROUP-W2 续棒窗在途）＝本窗取 R584（让号形·落库前现读复核）＝件名 grpwire 谱 ls-files 零占用＝Game.dll sha256 " + Z["dll_sha"][:8] + "…0c3a 动前实跑一致＝增补五十五/R582 沿留②③ virgin 复核（grep 全库零消费命中）",
    "V2 定谳③汇总＝wire 实参＝组号原值（勘正候选①：R581「组号+4」删 +4）＋包布局 {+8 0x000a0018, +0x14 word 0x18, +0x18 byte 恒 3, +0x19 byte 组号}＋定义/唤回双发送体零 +4＋Realize 布尔对合＝定谳②汇总＝FUN_6f0576f0 域归属＝EvtSched（串锚机证·勘正候选②：R581 沿留⑤/R582 沿留②「E-0129 定时器域窗」指针精化）＋q 谱 {0:25,1:9,2:19,0x112:9,0x113:8}＋q(0)＝FUN_6f373c00 第 4 参（e0335 占位闭合）＋**值 0 元素业务语义沿留（插入方三通道零＝函数指针频道候选）**",
    "V3 沿留移交（R585 起·按需域窗）＝①EvtSched 元素 +8 值 0 元素的插入方运行期频道（三通道零·函数指针/数据站通道·运行期或谱域窗）②0x112/0x113 两 tag 的注册方与业务名（键态域窗）③FUN_6f05b470 大派发 595B 逐支＋FUN_6f05b2b0 172B own-body（EvtSched 域窗）④ctx 对象 +0x5c 静态数组(0xc,0x1d) 29 槽逐槽与 handler 注册表 0x6f9565fc 七项逐项语义（R571 既档域精化）⑤FUN_6f0578d0 六网络带宿主逐支（net 域窗）⑥可选④四体承原样（FUN_6f274c60 败臂/FUN_6f46ffc0 子选择/FUN_6f78bfc0+回调 0x6f37a7d0/FUN_6f26ff80 逐单位环＝增补五十四沿留⑦⑧⑨·本窗量力评估后未展开）⑦R582 沿留①FUN_6f373c00 快照核 2121B 逐支承原样（选集容器接线域窗）",
    "V4 provenance＝探针 evidence/parsers/probe_e0328_grpwire_ev43.py（builder gen43.py→ev43.json→build43.py 机械生成零手抄·工作件 .local/battle-grpwire-ev-r584/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK",
]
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
