# -*- coding: utf-8 -*-
"""BATTLE-HOTKEYTRIG3-EV 探针：R605 节沿留①＝FUN_6f3ab180 逐句（真界勘正 2445B/670＝缝合假界第三例）
＋②FUN_6f3a7960 own-body 723B/219＋③FUN_6f3aea90 销案注记（e0333 既档）＋④0x6f347665 归判
（battle 台账 R606）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-hotkeytrig-ev-r602/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_hotkeytrig3_ev.py [--write|--check]
"""
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-hotkeytrig3-ev.txt"
SUMMARY_TAG = "HOTKEYTRIG3"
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
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-hotkeytrig3-ev.txt"
SUMMARY_TAG = "HOTKEYTRIG3"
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
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-hotkeytrig3-ev.txt"
SUMMARY_TAG = "HOTKEYTRIG3"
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
TVA, TVSIZE, TOFF, TRSIZE = tsec[1], tsec[2], tsec[3], tsec[4]
TR = data[TOFF : TOFF + TRSIZE]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit("VA %#x not mapped" % va)


def o2v(off):
    for nm, sva, v, raw, rs in secs:
        if raw <= off < raw + rs:
            return sva + (off - raw)
    return None


def host_of(site, maxback=0x2000):
    off = v2o(site)
    k = off
    lo = max(TOFF, off - maxback)
    while k > lo:
        k -= 1
        if data[k] == 0xCC:
            j = k
            while j > lo and data[j - 1] == 0xCC:
                j -= 1
            start = j
            while start < off and data[start] == 0xCC:
                start += 1
            return o2v(start)
    return None


def e8_census(target):
    hits = []
    for k in range(len(TR) - 5):
        if TR[k] == 0xE8:
            rel = int.from_bytes(TR[k + 1 : k + 5], "little", signed=True)
            if TVA + k + 5 + rel == target:
                hits.append(TVA + k)
    return hits


def walk(va, maxb=16384):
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
            if it.mnemonic == "jmp" and nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"jmp+cc({ncc})"
                break
            if it.mnemonic == "ret":
                if nxt[:1] == b"\xcc":
                    ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                    note = f"ret+cc({ncc})"
                    break
                if nxt[:3] == b"\x55\x8b\xec":
                    note = "ret+prologue"
                    break
    return ins, note


def body_facts(va):
    ins, note = walk(va)
    end = ins[-1][0] + ins[-1][1]
    body = data[v2o(va) : v2o(end)]
    return {
        "start": va,
        "end": end,
        "bytes": end - va,
        "n": len(ins),
        "sha": hashlib.sha256(body).hexdigest(),
        "note": note,
        "seq": [[a, s, t] for a, s, t in ins],
    }


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


def rd_dwords(va, n):
    return [int.from_bytes(rd(va + 4 * i, 4), "little") for i in range(n)]


def rd_bytes_hex(va, n):
    return rd(va, n).hex()


def disp_writer_sweep(disp):
    hits = []
    for k in range(len(TR) - 7):
        b0, b1 = TR[k], TR[k + 1]
        if b0 == 0x89 and (b1 >> 6) == 2:
            sib = 1 if (b1 & 7) == 4 else 0
            if int.from_bytes(TR[k + 2 + sib : k + 6 + sib], "little") == disp:
                hits.append([TVA + k, "89"])
        if b0 == 0xC7:
            modrm = TR[k + 1]
            if (modrm >> 6) == 2 and (modrm & 0x38) == 0:
                sib = 1 if (modrm & 7) == 4 else 0
                if int.from_bytes(TR[k + 2 + sib : k + 6 + sib], "little") == disp:
                    hits.append([TVA + k, "C7"])
    return hits






def walk_stop_ret(va, hard_end=None, maxb=16384):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        if hard_end and a >= hard_end:
            note = "hard-end"
            break
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic == "ret":
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})"
                break
            if nxt[:3] == b"\x55\x8b\xec":
                note = "ret+prologue"
                break
    return ins, note


def body_facts3(va, hard_end=None):
    ins, note = walk_stop_ret(va, hard_end)
    end = ins[-1][0] + ins[-1][1]
    body = data[v2o(va) : v2o(end)]
    return {
        "start": va,
        "end": end,
        "bytes": end - va,
        "n": len(ins),
        "sha": hashlib.sha256(body).hexdigest(),
        "note": note,
        "seq": [[a, s, t] for a, s, t in ins],
    }


def build_values():
    v = {"tag": "HOTKEYTRIG3", "sha16": dll_sha[:16], "sha4": dll_sha[-4:]}
    b = body_facts3(0x6F3AB180, hard_end=0x6F3ABB0D)
    for kk in ("start", "end", "bytes", "n", "sha", "note"):
        v["ab180_true_" + kk] = b[kk]
    b = body_facts3(0x6F3A7960)
    for kk in ("start", "end", "bytes", "n", "sha", "note"):
        v["a7960_" + kk] = b[kk]
    b = body_facts3(0x6F347665)
    for kk in ("start", "end", "bytes", "n", "sha", "note"):
        v["body_347665_" + kk] = b[kk]
    sewn = data[v2o(0x6F3AB180) : v2o(0x6F3ABB3E)]
    v["sewn_start"] = 0x6F3AB180
    v["sewn_end"] = 0x6F3ABB3E
    v["sewn_bytes"] = len(sewn)
    v["sewn_sha"] = hashlib.sha256(sewn).hexdigest()
    return v


def census(target):
    hits = e8_census(target)
    hosts = {}
    for h in hits:
        ho = host_of(h)
        hosts.setdefault(ho, []).append(h)
    return {("0x%x" % ho if ho else "None"): sorted(x for st in hosts.values() for x in st) for ho in hosts}, len(hits)


PIN = json.loads(r"""{"dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "tag": "HOTKEYTRIG3", "b_ab180_true": {"start": 1866117504, "end": 1866119949, "bytes": 2445, "n": 670, "sha": "eb47e3ee967fbd205b51365755ec182c376c17bb244e10db3be0c92ed55f233c", "note": "hard-end", "seq": [[1866117504, 1, "push ebp"], [1866117505, 2, "mov ebp, esp"], [1866117507, 2, "push -1"], [1866117509, 5, "push 0x6f8e0acb"], [1866117514, 6, "mov eax, dword ptr fs:[0]"], [1866117520, 1, "push eax"], [1866117521, 6, "sub esp, 0x53c"], [1866117527, 5, "mov eax, dword ptr [0x6fb6a774]"], [1866117532, 2, "xor eax, ebp"], [1866117534, 3, "mov dword ptr [ebp - 0x10], eax"], [1866117537, 1, "push ebx"], [1866117538, 1, "push esi"], [1866117539, 1, "push edi"], [1866117540, 1, "push eax"], [1866117541, 3, "lea eax, [ebp - 0xc]"], [1866117544, 6, "mov dword ptr fs:[0], eax"], [1866117550, 2, "mov edi, ecx"], [1866117552, 6, "mov dword ptr [ebp - 0x508], edi"], [1866117558, 6, "mov ebx, dword ptr [edi + 0x124]"], [1866117564, 6, "mov dword ptr [ebp - 0x53c], ebx"], [1866117570, 2, "test ebx, ebx"], [1866117572, 6, "je 0x6f3abae2"], [1866117578, 3, "mov edx, dword ptr [ebx + 0x10]"], [1866117581, 3, "mov ecx, dword ptr [ebx + 0xc]"], [1866117584, 5, "call 0x6f037350"], [1866117589, 2, "test eax, eax"], [1866117591, 6, "je 0x6f3abae0"], [1866117597, 2, "xor ecx, ecx"], [1866117599, 7, "cmp dword ptr [eax + 0xc], 0x2b61676c"], [1866117606, 3, "sete cl"], [1866117609, 2, "xor edx, edx"], [1866117611, 2, "test ecx, ecx"], [1866117613, 3, "cmovne edx, eax"], [1866117616, 2, "test edx, edx"], [1866117618, 6, "je 0x6f3abae0"], [1866117624, 4, "cmp dword ptr [edx + 0x20], 0"], [1866117628, 6, "jne 0x6f3abae0"], [1866117634, 7, "test dword ptr [ebx + 0x5c], 0x100"], [1866117641, 6, "jne 0x6f3abae0"], [1866117647, 2, "mov ecx, ebx"], [1866117649, 10, "mov dword ptr [edi + 0x144], 0"], [1866117659, 5, "call 0x6f6518d0"], [1866117664, 2, "mov ecx, ebx"], [1866117666, 6, "mov dword ptr [ebp - 0x52c], eax"], [1866117672, 5, "call 0x6f66e700"], [1866117677, 2, "test eax, eax"], [1866117679, 2, "je 0x6f3ab23f"], [1866117681, 5, "call 0x6f30e9a0"], [1866117686, 2, "test eax, eax"], [1866117688, 2, "jne 0x6f3ab23f"], [1866117690, 3, "lea esi, [eax + 1]"], [1866117693, 2, "jmp 0x6f3ab241"], [1866117695, 2, "xor esi, esi"], [1866117697, 2, "push 1"], [1866117699, 2, "push 1"], [1866117701, 2, "push 0"], [1866117703, 2, "push 1"], [1866117705, 6, "mov dword ptr [ebp - 0x524], esi"], [1866117711, 5, "call 0x6f3f82c0"], [1866117716, 1, "push eax"], [1866117717, 2, "mov ecx, ebx"], [1866117719, 5, "call 0x6f46f440"], [1866117724, 7, "cmp dword ptr [ebp - 0x52c], 0"], [1866117731, 2, "jne 0x6f3ab2be"], [1866117733, 2, "test eax, eax"], [1866117735, 2, "je 0x6f3ab2ab"], [1866117737, 2, "push 1"], [1866117739, 2, "push 1"], [1866117741, 2, "push 0"], [1866117743, 2, "push 1"], [1866117745, 5, "call 0x6f3f8140"], [1866117750, 1, "push eax"], [1866117751, 2, "mov ecx, ebx"], [1866117753, 5, "call 0x6f46f440"], [1866117758, 2, "test eax, eax"], [1866117760, 2, "je 0x6f3ab2ab"], [1866117762, 6, "mov ecx, dword ptr [0x6fbe4238]"], [1866117768, 2, "push 0"], [1866117770, 2, "push 1"], [1866117772, 2, "push 1"], [1866117774, 4, "movzx ecx, word ptr [ecx + 0x28]"], [1866117778, 1, "push ecx"], [1866117779, 2, "mov ecx, eax"], [1866117781, 5, "call 0x6f3f9370"], [1866117786, 2, "test eax, eax"], [1866117788, 2, "je 0x6f3ab2ab"], [1866117790, 1, "push eax"], [1866117791, 2, "mov ecx, edi"], [1866117793, 5, "call 0x6f3a7960"], [1866117798, 5, "jmp 0x6f3abaf1"], [1866117803, 2, "mov eax, dword ptr [edi]"], [1866117805, 2, "mov ecx, edi"], [1866117807, 10, "mov dword ptr [edi + 0x90], 0"], [1866117817, 3, "call dword ptr [eax + 0x64]"], [1866117820, 2, "jmp 0x6f3ab2cf"], [1866117822, 2, "mov eax, dword ptr [edi]"], [1866117824, 2, "mov ecx, edi"], [1866117826, 10, "mov dword ptr [edi + 0x90], 1"], [1866117836, 3, "call dword ptr [eax + 0x68]"], [1866117839, 2, "mov ecx, ebx"], [1866117841, 5, "call 0x6f66dfe0"], [1866117846, 6, "mov dword ptr [ebp - 0x534], eax"], [1866117852, 2, "test eax, eax"], [1866117854, 2, "jne 0x6f3ab2ed"], [1866117856, 2, "mov edx, dword ptr [edi]"], [1866117858, 2, "mov ecx, edi"], [1866117860, 6, "mov dword ptr [edi + 0x90], eax"], [1866117866, 3, "call dword ptr [edx + 0x64]"], [1866117869, 2, "mov ecx, ebx"], [1866117871, 5, "call 0x6f652900"], [1866117876, 2, "test eax, eax"], [1866117878, 2, "je 0x6f3ab306"], [1866117880, 10, "mov dword ptr [ebp - 0x520], 1"], [1866117890, 2, "test esi, esi"], [1866117892, 2, "jne 0x6f3ab310"], [1866117894, 10, "mov dword ptr [ebp - 0x520], 0"], [1866117904, 2, "xor eax, eax"], [1866117906, 6, "cmp ebx, dword ptr [edi + 0x13c]"], [1866117912, 5, "mov ebx, 1"], [1866117917, 3, "sete al"], [1866117920, 2, "mov ecx, ebx"], [1866117922, 2, "xor esi, esi"], [1866117924, 6, "mov dword ptr [ebp - 0x528], eax"], [1866117930, 2, "xor edx, edx"], [1866117932, 6, "mov dword ptr [ebp - 0x51c], esi"], [1866117938, 5, "call 0x6f34f3a0"], [1866117943, 2, "xor edx, edx"], [1866117945, 6, "mov dword ptr [ebp - 0x50c], edx"], [1866117951, 6, "mov eax, dword ptr [eax + 0x210]"], [1866117957, 6, "mov dword ptr [ebp - 0x538], eax"], [1866117963, 6, "mov eax, dword ptr [edi + 0x12c]"], [1866117969, 6, "mov dword ptr [ebp - 0x544], eax"], [1866117975, 2, "test eax, eax"], [1866117977, 6, "je 0x6f3abaa9"], [1866117983, 1, "nop"], [1866117984, 6, "cmp edx, dword ptr [ebp - 0x534]"], [1866117990, 7, "lea esi, [edx*8]"], [1866117997, 6, "mov eax, dword ptr [edi + 0x130]"], [1866118003, 2, "sbb ebx, ebx"], [1866118005, 6, "mov dword ptr [ebp - 0x4fc], esi"], [1866118011, 1, "inc ebx"], [1866118012, 7, "cmp dword ptr [ebp - 0x52c], 0"], [1866118019, 3, "mov ecx, dword ptr [eax + esi]"], [1866118022, 4, "mov esi, dword ptr [eax + esi + 4]"], [1866118026, 6, "mov dword ptr [ebp - 0x4f4], ecx"], [1866118032, 2, "je 0x6f3ab3c0"], [1866118034, 6, "mov ecx, dword ptr [ebp - 0x53c]"], [1866118040, 1, "push edx"], [1866118041, 5, "call 0x6f6678b0"], [1866118046, 2, "mov edi, eax"], [1866118048, 6, "mov dword ptr [ebp - 0x4f8], edi"], [1866118054, 2, "test edi, edi"], [1866118056, 2, "je 0x6f3ab3c8"], [1866118058, 6, "mov ecx, dword ptr [edi + 0x84]"], [1866118064, 2, "test ecx, ecx"], [1866118066, 2, "je 0x6f3ab3c8"], [1866118068, 1, "push ecx"], [1866118069, 2, "mov ecx, esi"], [1866118071, 5, "call 0x6f3b1c90"], [1866118076, 2, "push 1"], [1866118078, 2, "jmp 0x6f3ab3ca"], [1866118080, 2, "xor edi, edi"], [1866118082, 6, "mov dword ptr [ebp - 0x4f8], edi"], [1866118088, 2, "push 0"], [1866118090, 2, "mov ecx, esi"], [1866118092, 5, "call 0x6f3b1d20"], [1866118097, 2, "test edi, edi"], [1866118099, 6, "jne 0x6f3ab4c1"], [1866118105, 6, "mov edi, dword ptr [ebp - 0x508]"], [1866118111, 6, "mov edx, dword ptr [ebp - 0x4fc]"], [1866118117, 6, "mov eax, dword ptr [edi + 0x130]"], [1866118123, 7, "mov dword ptr [edx + eax], 0"], [1866118130, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866118136, 2, "test ecx, ecx"], [1866118138, 2, "je 0x6f3ab401"], [1866118140, 5, "call 0x6f38f370"], [1866118145, 2, "xor ecx, ecx"], [1866118147, 5, "mov eax, 0x50"], [1866118152, 2, "test ebx, ebx"], [1866118154, 3, "cmovne eax, ecx"], [1866118157, 2, "mov ecx, esi"], [1866118159, 1, "push eax"], [1866118160, 5, "call 0x6f0bb8d0"], [1866118165, 2, "test ebx, ebx"], [1866118167, 2, "je 0x6f3ab42e"], [1866118169, 2, "xor edx, edx"], [1866118171, 5, "mov ecx, 0x6f9925d0"], [1866118176, 5, "call 0x6f324ad0"], [1866118181, 2, "mov edx, eax"], [1866118183, 2, "mov ecx, esi"], [1866118185, 5, "call 0x6f336d50"], [1866118190, 6, "mov ecx, dword ptr [esi + 0x15c]"], [1866118196, 6, "mov eax, dword ptr [esi + 0x158]"], [1866118202, 6, "mov dword ptr [ebp - 0x4f4], eax"], [1866118208, 2, "test ecx, ecx"], [1866118210, 2, "je 0x6f3ab488"], [1866118212, 2, "test eax, eax"], [1866118214, 2, "je 0x6f3ab488"], [1866118216, 2, "neg ebx"], [1866118218, 6, "lea eax, [ebp - 0x4fc]"], [1866118224, 1, "push eax"], [1866118225, 2, "sbb bl, bl"], [1866118227, 3, "movzx edi, bl"], [1866118230, 3, "shl edi, 0x18"], [1866118233, 6, "or edi, 0xffffff"], [1866118239, 6, "mov dword ptr [ebp - 0x4fc], edi"], [1866118245, 5, "call 0x6f0bfa30"], [1866118250, 6, "mov ecx, dword ptr [ebp - 0x4f4]"], [1866118256, 6, "lea eax, [ebp - 0x4fc]"], [1866118262, 1, "push eax"], [1866118263, 6, "mov dword ptr [ebp - 0x4fc], edi"], [1866118269, 5, "call 0x6f0bfa30"], [1866118274, 6, "mov edi, dword ptr [ebp - 0x508]"], [1866118280, 2, "mov eax, dword ptr [esi]"], [1866118282, 2, "mov ecx, esi"], [1866118284, 10, "mov dword ptr [esi + 0x90], 0"], [1866118294, 3, "call dword ptr [eax + 0x64]"], [1866118297, 2, "mov eax, dword ptr [esi]"], [1866118299, 2, "mov ecx, esi"], [1866118301, 10, "mov dword ptr [esi + 0x90], 1"], [1866118311, 3, "call dword ptr [eax + 0x68]"], [1866118314, 6, "push dword ptr [edi + 0x140]"], [1866118320, 2, "mov ecx, esi"], [1866118322, 5, "call 0x6f0bb4e0"], [1866118327, 5, "mov ebx, 1"], [1866118332, 5, "jmp 0x6f3aba8a"], [1866118337, 7, "cmp dword ptr [ebp - 0x528], 0"], [1866118344, 2, "je 0x6f3ab4ea"], [1866118346, 6, "mov eax, dword ptr [ebp - 0x508]"], [1866118352, 6, "mov ecx, dword ptr [ebp - 0x51c]"], [1866118358, 6, "cmp edi, dword ptr [eax + 0x138]"], [1866118364, 5, "mov eax, 1"], [1866118369, 3, "cmove ecx, eax"], [1866118372, 6, "mov dword ptr [ebp - 0x51c], ecx"], [1866118378, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866118384, 2, "push 0"], [1866118386, 1, "push edi"], [1866118387, 5, "call 0x6f3af030"], [1866118392, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866118398, 2, "push 1"], [1866118400, 1, "push edi"], [1866118401, 5, "call 0x6f3af030"], [1866118406, 3, "mov ebx, dword ptr [edi + 0x30]"], [1866118409, 6, "mov dword ptr [ebp - 0x540], ebx"], [1866118415, 6, "cmp ebx, dword ptr [ebp - 0x4f4]"], [1866118421, 2, "je 0x6f3ab56b"], [1866118423, 2, "xor edx, edx"], [1866118425, 2, "mov ecx, ebx"], [1866118427, 5, "call 0x6f326ae0"], [1866118432, 2, "mov edx, eax"], [1866118434, 2, "mov ecx, esi"], [1866118436, 5, "call 0x6f336d50"], [1866118441, 6, "mov ecx, dword ptr [esi + 0x15c]"], [1866118447, 6, "mov edi, dword ptr [esi + 0x158]"], [1866118453, 2, "test ecx, ecx"], [1866118455, 2, "je 0x6f3ab56b"], [1866118457, 2, "test edi, edi"], [1866118459, 2, "je 0x6f3ab56b"], [1866118461, 6, "lea eax, [ebp - 0x4f4]"], [1866118467, 10, "mov dword ptr [ebp - 0x4f4], 0xffffffff"], [1866118477, 1, "push eax"], [1866118478, 5, "call 0x6f0bfa30"], [1866118483, 6, "lea eax, [ebp - 0x4f4]"], [1866118489, 10, "mov dword ptr [ebp - 0x4f4], 0xffffffff"], [1866118499, 1, "push eax"], [1866118500, 2, "mov ecx, edi"], [1866118502, 5, "call 0x6f0bfa30"], [1866118507, 10, "mov dword ptr [ebp - 0x504], 0"], [1866118517, 5, "call 0x6f023e00"], [1866118522, 6, "lea ecx, [ebp - 0x504]"], [1866118528, 1, "push ecx"], [1866118529, 2, "push 0x2a"], [1866118531, 2, "mov ecx, eax"], [1866118533, 5, "call 0x6f023ed0"], [1866118538, 2, "xor edx, edx"], [1866118540, 2, "mov ecx, ebx"], [1866118542, 5, "call 0x6f326ba0"], [1866118547, 7, "cmp dword ptr [ebp - 0x504], 0"], [1866118554, 6, "mov dword ptr [ebp - 0x4f4], eax"], [1866118560, 2, "je 0x6f3ab5b1"], [1866118562, 2, "push 1"], [1866118564, 2, "xor edx, edx"], [1866118566, 2, "mov ecx, ebx"], [1866118568, 5, "call 0x6f3270a0"], [1866118573, 2, "mov edi, eax"], [1866118575, 2, "jmp 0x6f3ab5b3"], [1866118577, 2, "xor edi, edi"], [1866118579, 6, "mov eax, dword ptr [ebp - 0x4f8]"], [1866118585, 7, "test dword ptr [eax + 0x20], 0x2000"], [1866118592, 2, "je 0x6f3ab5db"], [1866118594, 7, "cmp dword ptr [0x6fb592f0], 0"], [1866118601, 2, "je 0x6f3ab5db"], [1866118603, 7, "cmp dword ptr [ebp - 0x524], 0"], [1866118610, 2, "je 0x6f3ab5db"], [1866118612, 5, "mov ebx, 1"], [1866118617, 2, "jmp 0x6f3ab5dd"], [1866118619, 2, "xor ebx, ebx"], [1866118621, 2, "mov ecx, eax"], [1866118623, 6, "mov dword ptr [ebp - 0x500], ebx"], [1866118629, 5, "call 0x6f63cb00"], [1866118634, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866118640, 6, "mov dword ptr [ebp - 0x510], eax"], [1866118646, 5, "call 0x6f63cb60"], [1866118651, 6, "mov dword ptr [ebp - 0x514], eax"], [1866118657, 2, "test ebx, ebx"], [1866118659, 2, "je 0x6f3ab61a"], [1866118661, 5, "push 0x200"], [1866118666, 6, "lea edx, [ebp - 0x4f0]"], [1866118672, 5, "mov ecx, 0x6f9925ec"], [1866118677, 5, "call 0x6f090b00"], [1866118682, 7, "cmp dword ptr [ebp - 0x520], 0"], [1866118689, 6, "je 0x6f3ab73b"], [1866118695, 6, "mov eax, dword ptr [ebp - 0x4f8]"], [1866118701, 7, "test dword ptr [eax + 0x20], 0x200"], [1866118708, 6, "je 0x6f3ab73b"], [1866118714, 6, "mov eax, dword ptr [ebp - 0x50c]"], [1866118720, 2, "xor ebx, ebx"], [1866118722, 3, "cmp eax, 5"], [1866118725, 2, "ja 0x6f3ab676"], [1866118727, 7, "jmp dword ptr [eax*4 + 0x6f3abb10]"], [1866118734, 5, "mov ebx, 7"], [1866118739, 2, "jmp 0x6f3ab676"], [1866118741, 5, "mov ebx, 8"], [1866118746, 2, "jmp 0x6f3ab676"], [1866118748, 5, "mov ebx, 4"], [1866118753, 2, "jmp 0x6f3ab676"], [1866118755, 5, "mov ebx, 5"], [1866118760, 2, "jmp 0x6f3ab676"], [1866118762, 5, "mov ebx, 1"], [1866118767, 2, "jmp 0x6f3ab676"], [1866118769, 5, "mov ebx, 2"], [1866118774, 2, "push 0x20"], [1866118776, 3, "lea edx, [ebp - 0x70]"], [1866118779, 5, "mov ecx, 0x6f992600"], [1866118784, 5, "call 0x6f090b00"], [1866118789, 1, "push ebx"], [1866118790, 6, "push dword ptr [ebp - 0x4f4]"], [1866118796, 3, "lea eax, [ebp - 0x70]"], [1866118799, 1, "push eax"], [1866118800, 3, "lea eax, [ebp - 0x50]"], [1866118803, 2, "push 0x40"], [1866118805, 1, "push eax"], [1866118806, 5, "call 0x6f1205d4"], [1866118811, 3, "add esp, 0x14"], [1866118814, 6, "lea edx, [ebp - 0xf0]"], [1866118820, 5, "mov ecx, 0x6f992614"], [1866118825, 5, "push 0x80"], [1866118830, 5, "call 0x6f090b00"], [1866118835, 6, "mov eax, dword ptr [ebp - 0x504]"], [1866118841, 2, "test eax, eax"], [1866118843, 2, "je 0x6f3ab6c8"], [1866118845, 2, "test edi, edi"], [1866118847, 2, "je 0x6f3ab6c8"], [1866118849, 3, "cmp byte ptr [edi], 0"], [1866118852, 2, "mov ebx, edi"], [1866118854, 2, "jne 0x6f3ab6cd"], [1866118856, 5, "mov ebx, 0x6f950d90"], [1866118861, 2, "test eax, eax"], [1866118863, 2, "je 0x6f3ab6df"], [1866118865, 2, "test edi, edi"], [1866118867, 2, "je 0x6f3ab6df"], [1866118869, 3, "cmp byte ptr [edi], 0"], [1866118872, 5, "mov edi, 0x6f95be10"], [1866118877, 2, "jne 0x6f3ab6e4"], [1866118879, 5, "mov edi, 0x6f950d90"], [1866118884, 6, "mov eax, dword ptr [ebp - 0x500]"], [1866118890, 6, "mov cl, byte ptr [ebp - 0x4f0]"], [1866118896, 2, "test eax, eax"], [1866118898, 2, "je 0x6f3ab6fd"], [1866118900, 5, "mov edx, 0x6f95be10"], [1866118905, 2, "test cl, cl"], [1866118907, 2, "jne 0x6f3ab702"], [1866118909, 5, "mov edx, 0x6f950d90"], [1866118914, 2, "test eax, eax"], [1866118916, 2, "je 0x6f3ab710"], [1866118918, 6, "lea eax, [ebp - 0x4f0]"], [1866118924, 2, "test cl, cl"], [1866118926, 2, "jne 0x6f3ab715"], [1866118928, 5, "mov eax, 0x6f950d90"], [1866118933, 1, "push ebx"], [1866118934, 1, "push edi"], [1866118935, 6, "lea ecx, [ebp - 0xf0]"], [1866118941, 1, "push ecx"], [1866118942, 1, "push edx"], [1866118943, 1, "push eax"], [1866118944, 5, "push 0x6f992628"], [1866118949, 6, "lea eax, [ebp - 0x2f0]"], [1866118955, 5, "push 0x200"], [1866118960, 1, "push eax"], [1866118961, 5, "call 0x6f1205d4"], [1866118966, 3, "add esp, 0x20"], [1866118969, 2, "jmp 0x6f3ab7aa"], [1866118971, 2, "push 0x40"], [1866118973, 6, "push dword ptr [ebp - 0x4f4]"], [1866118979, 3, "lea eax, [ebp - 0x50]"], [1866118982, 1, "push eax"], [1866118983, 5, "call 0x6f120634"], [1866118988, 7, "cmp dword ptr [ebp - 0x504], 0"], [1866118995, 2, "je 0x6f3ab75e"], [1866118997, 2, "test edi, edi"], [1866118999, 2, "je 0x6f3ab75e"], [1866119001, 3, "cmp byte ptr [edi], 0"], [1866119004, 2, "jne 0x6f3ab763"], [1866119006, 5, "mov edi, 0x6f950d90"], [1866119011, 6, "mov al, byte ptr [ebp - 0x4f0]"], [1866119017, 2, "test ebx, ebx"], [1866119019, 2, "je 0x6f3ab776"], [1866119021, 5, "mov ecx, 0x6f95be10"], [1866119026, 2, "test al, al"], [1866119028, 2, "jne 0x6f3ab77b"], [1866119030, 5, "mov ecx, 0x6f950d90"], [1866119035, 2, "test ebx, ebx"], [1866119037, 2, "je 0x6f3ab789"], [1866119039, 2, "test al, al"], [1866119041, 6, "lea eax, [ebp - 0x4f0]"], [1866119047, 2, "jne 0x6f3ab78e"], [1866119049, 5, "mov eax, 0x6f950d90"], [1866119054, 1, "push edi"], [1866119055, 1, "push ecx"], [1866119056, 1, "push eax"], [1866119057, 5, "push 0x6f978824"], [1866119062, 6, "lea eax, [ebp - 0x2f0]"], [1866119068, 5, "push 0x200"], [1866119073, 1, "push eax"], [1866119074, 5, "call 0x6f1205d4"], [1866119079, 3, "add esp, 0x18"], [1866119082, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866119088, 2, "push 0"], [1866119090, 5, "call 0x6f63a8a0"], [1866119095, 2, "mov edi, eax"], [1866119097, 6, "lea ecx, [ebp - 0x518]"], [1866119103, 1, "push edi"], [1866119104, 5, "call 0x6f37d800"], [1866119109, 6, "mov ecx, dword ptr [ebp - 0x518]"], [1866119115, 2, "xor ebx, ebx"], [1866119117, 7, "mov dword ptr [ebp - 4], 0"], [1866119124, 6, "mov dword ptr [ebp - 0x4f4], ecx"], [1866119130, 2, "test ecx, ecx"], [1866119132, 2, "je 0x6f3ab806"], [1866119134, 2, "mov eax, dword ptr [ecx]"], [1866119136, 6, "lea edx, [ebp - 0x548]"], [1866119142, 1, "push edx"], [1866119143, 6, "call dword ptr [eax + 0x36c]"], [1866119149, 2, "mov ecx, eax"], [1866119151, 5, "call 0x6f052f30"], [1866119156, 6, "mov ecx, dword ptr [ebp - 0x4f4]"], [1866119162, 2, "mov ebx, eax"], [1866119164, 2, "mov edx, dword ptr [ecx]"], [1866119166, 6, "call dword ptr [edx + 0x3d4]"], [1866119172, 2, "add ebx, eax"], [1866119174, 6, "mov ecx, dword ptr [ebp - 0x50c]"], [1866119180, 6, "mov eax, dword ptr [esi + 0x190]"], [1866119186, 2, "push 0"], [1866119188, 7, "mov ecx, dword ptr [ecx*4 + 0x6fb69a08]"], [1866119195, 6, "mov dword ptr [eax + 0x5ac], ecx"], [1866119201, 2, "mov ecx, esi"], [1866119203, 2, "test ebx, ebx"], [1866119205, 2, "jne 0x6f3ab8a2"], [1866119207, 6, "lea eax, [ebp - 0x2f0]"], [1866119213, 6, "cmp dword ptr [ebp - 0x504], ebx"], [1866119219, 2, "je 0x6f3ab86e"], [1866119221, 6, "cmp dword ptr [ebp - 0x500], ebx"], [1866119227, 2, "je 0x6f3ab859"], [1866119229, 6, "push dword ptr [ebp - 0x514]"], [1866119235, 6, "push dword ptr [ebp - 0x510]"], [1866119241, 1, "push eax"], [1866119242, 1, "push ebx"], [1866119243, 3, "lea eax, [ebp - 0x50]"], [1866119246, 1, "push eax"], [1866119247, 5, "call 0x6f3b45b0"], [1866119252, 5, "jmp 0x6f3ab90c"], [1866119257, 2, "push 0"], [1866119259, 2, "push 0"], [1866119261, 1, "push eax"], [1866119262, 2, "push 0"], [1866119264, 3, "lea eax, [ebp - 0x50]"], [1866119267, 1, "push eax"], [1866119268, 5, "call 0x6f3b45b0"], [1866119273, 5, "jmp 0x6f3ab90c"], [1866119278, 7, "cmp dword ptr [ebp - 0x500], 0"], [1866119285, 2, "je 0x6f3ab892"], [1866119287, 6, "push dword ptr [ebp - 0x514]"], [1866119293, 6, "push dword ptr [ebp - 0x510]"], [1866119299, 1, "push eax"], [1866119300, 3, "lea eax, [ebp - 0x50]"], [1866119303, 1, "push eax"], [1866119304, 5, "call 0x6f3b45f0"], [1866119309, 5, "jmp 0x6f3ab90c"], [1866119314, 2, "push 0"], [1866119316, 2, "push 0"], [1866119318, 1, "push eax"], [1866119319, 3, "lea eax, [ebp - 0x50]"], [1866119322, 1, "push eax"], [1866119323, 5, "call 0x6f3b45f0"], [1866119328, 2, "jmp 0x6f3ab90c"], [1866119330, 7, "cmp dword ptr [ebp - 0x504], 0"], [1866119337, 2, "je 0x6f3ab8e5"], [1866119339, 7, "cmp dword ptr [ebp - 0x500], 0"], [1866119346, 6, "lea eax, [ebp - 0x2f0]"], [1866119352, 2, "je 0x6f3ab8d3"], [1866119354, 6, "push dword ptr [ebp - 0x514]"], [1866119360, 6, "push dword ptr [ebp - 0x510]"], [1866119366, 1, "push ebx"], [1866119367, 1, "push eax"], [1866119368, 3, "lea eax, [ebp - 0x50]"], [1866119371, 1, "push eax"], [1866119372, 5, "call 0x6f3aec60"], [1866119377, 2, "jmp 0x6f3ab90c"], [1866119379, 2, "push 0"], [1866119381, 2, "push 0"], [1866119383, 2, "push 0"], [1866119385, 1, "push eax"], [1866119386, 3, "lea eax, [ebp - 0x50]"], [1866119389, 1, "push eax"], [1866119390, 5, "call 0x6f3aec60"], [1866119395, 2, "jmp 0x6f3ab90c"], [1866119397, 7, "cmp dword ptr [ebp - 0x500], 0"], [1866119404, 3, "lea eax, [ebp - 0x50]"], [1866119407, 2, "je 0x6f3ab900"], [1866119409, 6, "push dword ptr [ebp - 0x514]"], [1866119415, 6, "push dword ptr [ebp - 0x510]"], [1866119421, 1, "push ebx"], [1866119422, 2, "jmp 0x6f3ab906"], [1866119424, 2, "push 0"], [1866119426, 2, "push 0"], [1866119428, 2, "push 0"], [1866119430, 1, "push eax"], [1866119431, 5, "call 0x6f3aeca0"], [1866119436, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866119442, 2, "push 1"], [1866119444, 5, "call 0x6f63ab40"], [1866119449, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866119455, 2, "mov ebx, eax"], [1866119457, 3, "mov dword ptr [ecx + 8], ebx"], [1866119460, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866119466, 5, "call 0x6f63ac50"], [1866119471, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866119477, 3, "mov dword ptr [ecx + 0x10], eax"], [1866119480, 6, "mov edx, dword ptr [esi + 0x190]"], [1866119486, 6, "mov ecx, dword ptr [0x6fa4a678]"], [1866119492, 3, "mov dword ptr [edx + 0xc], ecx"], [1866119495, 6, "mov eax, dword ptr [esi + 0x190]"], [1866119501, 7, "mov dword ptr [eax + 0x14], 0x102100"], [1866119508, 6, "cmp ebx, dword ptr [0x6fa4a5d8]"], [1866119514, 6, "je 0x6f3ab9e6"], [1866119520, 2, "test edi, edi"], [1866119522, 2, "je 0x6f3ab969"], [1866119524, 3, "mov ecx, dword ptr [edi + 0x34]"], [1866119527, 2, "jmp 0x6f3ab96b"], [1866119529, 2, "xor ecx, ecx"], [1866119531, 1, "push edi"], [1866119532, 2, "mov edx, ebx"], [1866119534, 5, "call 0x6f358b10"], [1866119539, 2, "test edi, edi"], [1866119541, 2, "je 0x6f3ab97c"], [1866119543, 3, "mov ecx, dword ptr [edi + 0x34]"], [1866119546, 2, "jmp 0x6f3ab97e"], [1866119548, 2, "xor ecx, ecx"], [1866119550, 1, "push edi"], [1866119551, 2, "mov edx, ebx"], [1866119553, 5, "call 0x6f359d60"], [1866119558, 6, "mov ecx, dword ptr [ebp - 0x518]"], [1866119564, 6, "mov edi, dword ptr [esi + 0x15c]"], [1866119570, 2, "test ecx, ecx"], [1866119572, 2, "je 0x6f3ab9c5"], [1866119574, 2, "mov eax, dword ptr [ecx]"], [1866119576, 2, "push 0"], [1866119578, 6, "call dword ptr [eax + 0x370]"], [1866119584, 2, "test eax, eax"], [1866119586, 2, "jne 0x6f3ab9c5"], [1866119588, 6, "lea eax, [ebp - 0x4f4]"], [1866119594, 10, "mov dword ptr [ebp - 0x4f4], 0xff4040ff"], [1866119604, 1, "push eax"], [1866119605, 2, "mov ecx, edi"], [1866119607, 5, "call 0x6f0bfa30"], [1866119612, 2, "mov ecx, esi"], [1866119614, 5, "call 0x6f3b5810"], [1866119619, 2, "jmp 0x6f3ab9ed"], [1866119621, 6, "lea eax, [ebp - 0x530]"], [1866119627, 10, "mov dword ptr [ebp - 0x530], 0xffffffff"], [1866119637, 1, "push eax"], [1866119638, 2, "mov ecx, edi"], [1866119640, 5, "call 0x6f0bfa30"], [1866119645, 2, "mov ecx, esi"], [1866119647, 5, "call 0x6f3b5810"], [1866119652, 2, "jmp 0x6f3ab9ed"], [1866119654, 2, "mov ecx, esi"], [1866119656, 5, "call 0x6f3925a0"], [1866119661, 6, "push dword ptr [ebp - 0x538]"], [1866119667, 5, "mov ebx, 1"], [1866119672, 2, "xor edx, edx"], [1866119674, 2, "mov ecx, ebx"], [1866119676, 5, "call 0x6f34f3a0"], [1866119681, 2, "mov ecx, eax"], [1866119683, 5, "call 0x6f350bb0"], [1866119688, 2, "test eax, eax"], [1866119690, 2, "je 0x6f3aba10"], [1866119692, 2, "push 0x50"], [1866119694, 2, "jmp 0x6f3aba2e"], [1866119696, 7, "cmp dword ptr [ebp - 0x520], 0"], [1866119703, 2, "je 0x6f3aba2c"], [1866119705, 6, "mov eax, dword ptr [ebp - 0x4f8]"], [1866119711, 7, "test dword ptr [eax + 0x20], 0x200"], [1866119718, 2, "je 0x6f3aba2c"], [1866119720, 2, "push 0x50"], [1866119722, 2, "jmp 0x6f3aba2e"], [1866119724, 2, "push 0x40"], [1866119726, 2, "mov ecx, esi"], [1866119728, 5, "call 0x6f0bb8d0"], [1866119733, 7, "cmp dword ptr [ebp - 0x524], 0"], [1866119740, 6, "mov edi, dword ptr [ebp - 0x508]"], [1866119746, 2, "je 0x6f3aba51"], [1866119748, 7, "cmp dword ptr [edi + 0x140], 0"], [1866119755, 2, "je 0x6f3aba51"], [1866119757, 2, "mov eax, ebx"], [1866119759, 2, "jmp 0x6f3aba53"], [1866119761, 2, "xor eax, eax"], [1866119763, 1, "push eax"], [1866119764, 2, "mov ecx, esi"], [1866119766, 5, "call 0x6f0bb4e0"], [1866119771, 6, "mov eax, dword ptr [edi + 0x130]"], [1866119777, 6, "mov edx, dword ptr [ebp - 0x4fc]"], [1866119783, 6, "mov ecx, dword ptr [ebp - 0x540]"], [1866119789, 7, "mov dword ptr [ebp - 4], 0xffffffff"], [1866119796, 3, "mov dword ptr [edx + eax], ecx"], [1866119799, 6, "mov ecx, dword ptr [ebp - 0x518]"], [1866119805, 2, "test ecx, ecx"], [1866119807, 2, "je 0x6f3aba8a"], [1866119809, 3, "dec dword ptr [ecx + 4]"], [1866119812, 2, "jne 0x6f3aba8a"], [1866119814, 2, "mov eax, dword ptr [ecx]"], [1866119816, 2, "call dword ptr [eax]"], [1866119818, 6, "mov edx, dword ptr [ebp - 0x50c]"], [1866119824, 1, "inc edx"], [1866119825, 6, "mov dword ptr [ebp - 0x50c], edx"], [1866119831, 6, "cmp edx, dword ptr [ebp - 0x544]"], [1866119837, 6, "jb 0x6f3ab360"], [1866119843, 6, "mov esi, dword ptr [ebp - 0x51c]"], [1866119849, 7, "cmp dword ptr [ebp - 0x528], 0"], [1866119856, 2, "je 0x6f3abaf1"], [1866119858, 2, "test esi, esi"], [1866119860, 2, "jne 0x6f3abaf1"], [1866119862, 2, "xor edx, edx"], [1866119864, 2, "mov ecx, ebx"], [1866119866, 5, "call 0x6f34f3a0"], [1866119871, 6, "mov eax, dword ptr [eax + 0x3bc]"], [1866119877, 7, "cmp dword ptr [eax + 0x1ac], 9"], [1866119884, 2, "jne 0x6f3abaf1"], [1866119886, 2, "xor edx, edx"], [1866119888, 2, "mov ecx, ebx"], [1866119890, 5, "call 0x6f34f3a0"], [1866119895, 2, "mov ecx, eax"], [1866119897, 5, "call 0x6f356e50"], [1866119902, 2, "jmp 0x6f3abaf1"], [1866119904, 2, "mov ecx, edi"], [1866119906, 2, "mov eax, dword ptr [edi]"], [1866119908, 10, "mov dword ptr [edi + 0x90], 0"], [1866119918, 3, "call dword ptr [eax + 0x64]"], [1866119921, 3, "mov ecx, dword ptr [ebp - 0xc]"], [1866119924, 7, "mov dword ptr fs:[0], ecx"], [1866119931, 1, "pop ecx"], [1866119932, 1, "pop edi"], [1866119933, 1, "pop esi"], [1866119934, 1, "pop ebx"], [1866119935, 3, "mov ecx, dword ptr [ebp - 0x10]"], [1866119938, 2, "xor ecx, ebp"], [1866119940, 5, "call 0x6f771125"], [1866119945, 2, "mov esp, ebp"], [1866119947, 1, "pop ebp"], [1866119948, 1, "ret"]]}, "b_a7960": {"start": 1866103136, "end": 1866103859, "bytes": 723, "n": 219, "sha": "981d3f5918b922eddf223f8054f29c60e82e72cc1a3b519a5d7c803c2f33b9ff", "note": "ret+cc(12)", "seq": [[1866103136, 1, "push ebp"], [1866103137, 2, "mov ebp, esp"], [1866103139, 3, "sub esp, 0x1c"], [1866103142, 1, "push esi"], [1866103143, 1, "push edi"], [1866103144, 3, "mov edi, dword ptr [ebp + 8]"], [1866103147, 2, "mov esi, ecx"], [1866103149, 3, "mov dword ptr [ebp - 4], esi"], [1866103152, 2, "test edi, edi"], [1866103154, 6, "je 0x6f3a7c1a"], [1866103160, 3, "mov edx, dword ptr [edi + 0x10]"], [1866103163, 3, "mov ecx, dword ptr [edi + 0xc]"], [1866103166, 5, "call 0x6f037350"], [1866103171, 2, "test eax, eax"], [1866103173, 6, "je 0x6f3a7c1a"], [1866103179, 2, "xor ecx, ecx"], [1866103181, 7, "cmp dword ptr [eax + 0xc], 0x2b61676c"], [1866103188, 3, "cmove ecx, eax"], [1866103191, 2, "test ecx, ecx"], [1866103193, 6, "je 0x6f3a7c1a"], [1866103199, 4, "cmp dword ptr [ecx + 0x20], 0"], [1866103203, 6, "jne 0x6f3a7c1a"], [1866103209, 7, "test dword ptr [edi + 0x5c], 0x100"], [1866103216, 6, "jne 0x6f3a7c1a"], [1866103222, 2, "mov eax, dword ptr [esi]"], [1866103224, 2, "mov ecx, esi"], [1866103226, 1, "push ebx"], [1866103227, 10, "mov dword ptr [esi + 0x144], 1"], [1866103237, 10, "mov dword ptr [esi + 0x90], 1"], [1866103247, 3, "call dword ptr [eax + 0x68]"], [1866103250, 2, "mov ecx, edi"], [1866103252, 5, "call 0x6f6518d0"], [1866103257, 2, "mov ebx, eax"], [1866103259, 2, "mov ecx, edi"], [1866103261, 3, "mov dword ptr [ebp - 0x14], ebx"], [1866103264, 5, "call 0x6f66dfe0"], [1866103269, 2, "mov edx, eax"], [1866103271, 3, "mov dword ptr [ebp - 0x10], edx"], [1866103274, 2, "test ebx, ebx"], [1866103276, 2, "je 0x6f3a79f2"], [1866103278, 2, "test edx, edx"], [1866103280, 2, "jne 0x6f3a7a06"], [1866103282, 2, "mov edx, dword ptr [esi]"], [1866103284, 2, "mov ecx, esi"], [1866103286, 10, "mov dword ptr [esi + 0x90], 0"], [1866103296, 3, "call dword ptr [edx + 0x64]"], [1866103299, 3, "mov edx, dword ptr [ebp - 0x10]"], [1866103302, 6, "mov eax, dword ptr [esi + 0x12c]"], [1866103308, 2, "xor ecx, ecx"], [1866103310, 3, "mov dword ptr [ebp - 0x1c], eax"], [1866103313, 3, "mov dword ptr [ebp - 0xc], ecx"], [1866103316, 2, "test eax, eax"], [1866103318, 6, "je 0x6f3a7c11"], [1866103324, 4, "lea esp, [esp]"], [1866103328, 6, "mov eax, dword ptr [esi + 0x130]"], [1866103334, 2, "cmp ecx, edx"], [1866103336, 7, "lea edx, [ecx*8]"], [1866103343, 2, "sbb ebx, ebx"], [1866103345, 3, "mov dword ptr [ebp - 8], edx"], [1866103348, 1, "inc ebx"], [1866103349, 4, "cmp dword ptr [ebp - 0x14], 0"], [1866103353, 3, "mov esi, dword ptr [eax + edx]"], [1866103356, 3, "mov dword ptr [ebp - 0x18], esi"], [1866103359, 4, "mov esi, dword ptr [eax + edx + 4]"], [1866103363, 2, "je 0x6f3a7a69"], [1866103365, 1, "push ecx"], [1866103366, 2, "mov ecx, edi"], [1866103368, 5, "call 0x6f6678b0"], [1866103373, 2, "mov edi, eax"], [1866103375, 2, "test edi, edi"], [1866103377, 2, "je 0x6f3a7a6b"], [1866103379, 6, "mov eax, dword ptr [edi + 0x84]"], [1866103385, 2, "test eax, eax"], [1866103387, 2, "je 0x6f3a7a6b"], [1866103389, 1, "push eax"], [1866103390, 2, "mov ecx, esi"], [1866103392, 5, "call 0x6f3b1c90"], [1866103397, 2, "push 1"], [1866103399, 2, "jmp 0x6f3a7a6d"], [1866103401, 2, "xor edi, edi"], [1866103403, 2, "push 0"], [1866103405, 2, "mov ecx, esi"], [1866103407, 5, "call 0x6f3b1d20"], [1866103412, 2, "test edi, edi"], [1866103414, 6, "jne 0x6f3a7b3c"], [1866103420, 3, "mov eax, dword ptr [ebp - 4]"], [1866103423, 3, "mov ecx, dword ptr [ebp - 8]"], [1866103426, 6, "mov eax, dword ptr [eax + 0x130]"], [1866103432, 3, "mov dword ptr [ecx + eax], edi"], [1866103435, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866103441, 2, "test ecx, ecx"], [1866103443, 2, "je 0x6f3a7a9a"], [1866103445, 5, "call 0x6f38f370"], [1866103450, 2, "xor ecx, ecx"], [1866103452, 5, "mov eax, 0x50"], [1866103457, 2, "test ebx, ebx"], [1866103459, 3, "cmovne eax, ecx"], [1866103462, 2, "mov ecx, esi"], [1866103464, 1, "push eax"], [1866103465, 5, "call 0x6f0bb8d0"], [1866103470, 2, "test ebx, ebx"], [1866103472, 2, "je 0x6f3a7ac7"], [1866103474, 2, "xor edx, edx"], [1866103476, 5, "mov ecx, 0x6f9925d0"], [1866103481, 5, "call 0x6f324ad0"], [1866103486, 2, "mov edx, eax"], [1866103488, 2, "mov ecx, esi"], [1866103490, 5, "call 0x6f336d50"], [1866103495, 6, "mov ecx, dword ptr [esi + 0x15c]"], [1866103501, 6, "mov eax, dword ptr [esi + 0x158]"], [1866103507, 3, "mov dword ptr [ebp - 0x18], eax"], [1866103510, 2, "test ecx, ecx"], [1866103512, 2, "je 0x6f3a7b09"], [1866103514, 2, "test eax, eax"], [1866103516, 2, "je 0x6f3a7b09"], [1866103518, 2, "neg ebx"], [1866103520, 3, "lea eax, [ebp - 8]"], [1866103523, 1, "push eax"], [1866103524, 2, "sbb bl, bl"], [1866103526, 3, "movzx edi, bl"], [1866103529, 3, "shl edi, 0x18"], [1866103532, 6, "or edi, 0xffffff"], [1866103538, 3, "mov dword ptr [ebp - 8], edi"], [1866103541, 5, "call 0x6f0bfa30"], [1866103546, 3, "mov ecx, dword ptr [ebp - 0x18]"], [1866103549, 3, "lea eax, [ebp - 8]"], [1866103552, 1, "push eax"], [1866103553, 3, "mov dword ptr [ebp - 8], edi"], [1866103556, 5, "call 0x6f0bfa30"], [1866103561, 2, "mov eax, dword ptr [esi]"], [1866103563, 2, "mov ecx, esi"], [1866103565, 10, "mov dword ptr [esi + 0x90], 0"], [1866103575, 3, "call dword ptr [eax + 0x64]"], [1866103578, 2, "mov eax, dword ptr [esi]"], [1866103580, 2, "mov ecx, esi"], [1866103582, 10, "mov dword ptr [esi + 0x90], 1"], [1866103592, 3, "call dword ptr [eax + 0x68]"], [1866103595, 2, "push 0"], [1866103597, 2, "mov ecx, esi"], [1866103599, 5, "call 0x6f0bb4e0"], [1866103604, 3, "mov esi, dword ptr [ebp - 4]"], [1866103607, 5, "jmp 0x6f3a7bfb"], [1866103612, 3, "mov edi, dword ptr [edi + 0x30]"], [1866103615, 3, "cmp edi, dword ptr [ebp - 0x18]"], [1866103618, 2, "je 0x6f3a7b8c"], [1866103620, 2, "xor edx, edx"], [1866103622, 2, "mov ecx, edi"], [1866103624, 5, "call 0x6f326ae0"], [1866103629, 2, "mov edx, eax"], [1866103631, 2, "mov ecx, esi"], [1866103633, 5, "call 0x6f336d50"], [1866103638, 6, "mov ecx, dword ptr [esi + 0x15c]"], [1866103644, 6, "mov ebx, dword ptr [esi + 0x158]"], [1866103650, 2, "test ecx, ecx"], [1866103652, 2, "je 0x6f3a7b8c"], [1866103654, 2, "test ebx, ebx"], [1866103656, 2, "je 0x6f3a7b8c"], [1866103658, 3, "lea eax, [ebp - 0x18]"], [1866103661, 7, "mov dword ptr [ebp - 0x18], 0xffffffff"], [1866103668, 1, "push eax"], [1866103669, 5, "call 0x6f0bfa30"], [1866103674, 3, "lea eax, [ebp - 0x18]"], [1866103677, 7, "mov dword ptr [ebp - 0x18], 0xffffffff"], [1866103684, 1, "push eax"], [1866103685, 2, "mov ecx, ebx"], [1866103687, 5, "call 0x6f0bfa30"], [1866103692, 6, "mov eax, dword ptr [esi + 0x190]"], [1866103698, 2, "xor edx, edx"], [1866103700, 2, "push 0"], [1866103702, 2, "push 0"], [1866103704, 2, "push 0"], [1866103706, 2, "push 0"], [1866103708, 2, "push 0"], [1866103710, 2, "mov ecx, edi"], [1866103712, 10, "mov dword ptr [eax + 0x5ac], 0xffffffff"], [1866103722, 5, "call 0x6f326ba0"], [1866103727, 1, "push eax"], [1866103728, 2, "mov ecx, esi"], [1866103730, 5, "call 0x6f3b45b0"], [1866103735, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866103741, 5, "mov eax, dword ptr [0x6fa4a5d8]"], [1866103746, 3, "mov dword ptr [ecx + 8], eax"], [1866103749, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866103755, 5, "mov eax, dword ptr [0x6fa4a5d8]"], [1866103760, 3, "mov dword ptr [ecx + 0xc], eax"], [1866103763, 2, "mov ecx, esi"], [1866103765, 5, "call 0x6f3925a0"], [1866103770, 2, "push 0"], [1866103772, 2, "mov ecx, esi"], [1866103774, 5, "call 0x6f0bb8d0"], [1866103779, 2, "push 0"], [1866103781, 2, "mov ecx, esi"], [1866103783, 5, "call 0x6f0bb4e0"], [1866103788, 3, "mov esi, dword ptr [ebp - 4]"], [1866103791, 3, "mov ecx, dword ptr [ebp - 8]"], [1866103794, 6, "mov eax, dword ptr [esi + 0x130]"], [1866103800, 3, "mov dword ptr [ecx + eax], edi"], [1866103803, 3, "mov ecx, dword ptr [ebp - 0xc]"], [1866103806, 3, "mov edi, dword ptr [ebp + 8]"], [1866103809, 1, "inc ecx"], [1866103810, 3, "mov edx, dword ptr [ebp - 0x10]"], [1866103813, 3, "mov dword ptr [ebp - 0xc], ecx"], [1866103816, 3, "cmp ecx, dword ptr [ebp - 0x1c]"], [1866103819, 6, "jb 0x6f3a7a20"], [1866103825, 1, "pop ebx"], [1866103826, 1, "pop edi"], [1866103827, 1, "pop esi"], [1866103828, 2, "mov esp, ebp"], [1866103830, 1, "pop ebp"], [1866103831, 3, "ret 4"], [1866103834, 2, "mov eax, dword ptr [esi]"], [1866103836, 2, "mov ecx, esi"], [1866103838, 10, "mov dword ptr [esi + 0x90], 0"], [1866103848, 3, "call dword ptr [eax + 0x64]"], [1866103851, 1, "pop edi"], [1866103852, 1, "pop esi"], [1866103853, 2, "mov esp, ebp"], [1866103855, 1, "pop ebp"], [1866103856, 3, "ret 4"]]}, "b_thunk_abb30": {"start": 1866119984, "end": 1866119998, "bytes": 14, "seq": [[1866119984, 6, "mov ecx, dword ptr [ecx + 0x178]"], [1866119990, 2, "mov eax, dword ptr [ecx]"], [1866119992, 6, "jmp dword ptr [eax + 0x12c]"]]}, "b_body_347665": {"start": 1865709157, "end": 1865709718, "bytes": 561, "n": 126, "sha": "e2e2dc87c418514f28c3e7bfee1a77994f2f764037bd253f67c121934b5b198b", "note": "ret+cc(10)", "seq": [[1865709157, 2, "add byte ptr [eax], al"], [1865709159, 2, "add al, ch"], [1865709161, 3, "xor dword ptr [edi], 0xffffffcf"], [1865709164, 2, "push ebx"], [1865709166, 5, "movups xmm0, xmmword ptr [esp + 0x4c]"], [1865709171, 4, "lea eax, [esp + 0x54]"], [1865709175, 1, "push eax"], [1865709176, 6, "lea ecx, [esi + 0xe4]"], [1865709182, 6, "movss dword ptr [esp + 0x28], xmm0"], [1865709188, 5, "call 0x6f045740"], [1865709193, 6, "movss xmm0, dword ptr [esp + 0x54]"], [1865709199, 4, "lea eax, [esp + 8]"], [1865709203, 1, "push eax"], [1865709204, 6, "lea ecx, [esi + 0x15c]"], [1865709210, 6, "movss dword ptr [esp + 8], xmm0"], [1865709216, 5, "call 0x6f045740"], [1865709221, 8, "movss xmm0, dword ptr [esi + 0x5a4]"], [1865709229, 5, "ucomiss xmm0, dword ptr [esp + 0xc]"], [1865709234, 1, "lahf"], [1865709235, 3, "test ah, 0x44"], [1865709238, 2, "jp 0x6f347725"], [1865709240, 8, "movss xmm0, dword ptr [esi + 0x5a8]"], [1865709248, 5, "ucomiss xmm0, dword ptr [esp + 0x10]"], [1865709253, 1, "lahf"], [1865709254, 3, "test ah, 0x44"], [1865709257, 2, "jp 0x6f347725"], [1865709259, 8, "movss xmm0, dword ptr [esi + 0x5ac]"], [1865709267, 5, "ucomiss xmm0, dword ptr [esp + 0x14]"], [1865709272, 1, "lahf"], [1865709273, 3, "test ah, 0x44"], [1865709276, 2, "jp 0x6f347725"], [1865709278, 8, "movss xmm0, dword ptr [esi + 0x5b0]"], [1865709286, 5, "ucomiss xmm0, dword ptr [esp + 0x24]"], [1865709291, 6, "movss xmm1, dword ptr [esp + 4]"], [1865709297, 6, "movss xmm2, dword ptr [esp + 8]"], [1865709303, 1, "lahf"], [1865709304, 3, "test ah, 0x44"], [1865709307, 2, "jp 0x6f347731"], [1865709309, 8, "movss xmm0, dword ptr [esi + 0x5b4]"], [1865709317, 3, "ucomiss xmm0, xmm1"], [1865709320, 1, "lahf"], [1865709321, 3, "test ah, 0x44"], [1865709324, 2, "jp 0x6f347731"], [1865709326, 8, "movss xmm0, dword ptr [esi + 0x5b8]"], [1865709334, 3, "ucomiss xmm0, xmm2"], [1865709337, 1, "lahf"], [1865709338, 3, "test ah, 0x44"], [1865709341, 6, "jnp 0x6f34788f"], [1865709347, 2, "jmp 0x6f347731"], [1865709349, 6, "movss xmm1, dword ptr [esp + 4]"], [1865709355, 6, "movss xmm2, dword ptr [esp + 8]"], [1865709361, 6, "movq xmm0, qword ptr [esp + 0xc]"], [1865709367, 7, "lea ecx, [esp + 0x88]"], [1865709374, 4, "mov eax, dword ptr [esp + 0x14]"], [1865709378, 8, "movq qword ptr [esi + 0x5a4], xmm0"], [1865709386, 6, "movss xmm0, dword ptr [esp + 0x24]"], [1865709392, 8, "movss dword ptr [esi + 0x5b0], xmm0"], [1865709400, 7, "xorps xmm0, xmmword ptr [0x6f95a590]"], [1865709407, 6, "mov dword ptr [esi + 0x5ac], eax"], [1865709413, 8, "movss dword ptr [esi + 0x5b4], xmm1"], [1865709421, 8, "movss dword ptr [esi + 0x5b8], xmm2"], [1865709429, 6, "movss dword ptr [esp + 0x28], xmm0"], [1865709435, 8, "mov dword ptr [esp + 0x2c], 0"], [1865709443, 8, "mov dword ptr [esp + 0x30], 0"], [1865709451, 5, "call 0x6f0d0af0"], [1865709456, 6, "movss xmm0, dword ptr [esp + 8]"], [1865709462, 4, "lea eax, [esp + 0x58]"], [1865709466, 2, "push 1"], [1865709468, 1, "push eax"], [1865709469, 1, "push ecx"], [1865709470, 7, "lea ecx, [esp + 0x94]"], [1865709477, 8, "mov dword ptr [esp + 0x64], 0"], [1865709485, 8, "mov dword ptr [esp + 0x68], 0"], [1865709493, 8, "mov dword ptr [esp + 0x6c], 0x3f800000"], [1865709501, 5, "movss dword ptr [esp], xmm0"], [1865709506, 5, "call 0x6f1ad590"], [1865709511, 6, "movss xmm0, dword ptr [esp + 4]"], [1865709517, 4, "lea eax, [esp + 0x3c]"], [1865709521, 2, "push 1"], [1865709523, 1, "push eax"], [1865709524, 1, "push ecx"], [1865709525, 7, "lea ecx, [esp + 0x94]"], [1865709532, 8, "mov dword ptr [esp + 0x48], 0"], [1865709540, 8, "mov dword ptr [esp + 0x4c], 0x3f800000"], [1865709548, 8, "mov dword ptr [esp + 0x50], 0"], [1865709556, 5, "movss dword ptr [esp], xmm0"], [1865709561, 5, "call 0x6f1ad590"], [1865709566, 7, "lea eax, [esp + 0x88]"], [1865709573, 1, "push eax"], [1865709574, 4, "lea edx, [esp + 0x2c]"], [1865709578, 4, "lea ecx, [esp + 0x74]"], [1865709582, 5, "call 0x6f1ac0e0"], [1865709587, 6, "movss xmm2, dword ptr [esp + 0x28]"], [1865709593, 6, "movss xmm1, dword ptr [esp + 0x2c]"], [1865709599, 6, "addss xmm2, dword ptr [esp + 0xc]"], [1865709605, 6, "addss xmm1, dword ptr [esp + 0x10]"], [1865709611, 6, "movss xmm0, dword ptr [esp + 0x30]"], [1865709617, 6, "addss xmm0, dword ptr [esp + 0x14]"], [1865709623, 3, "unpcklps xmm2, xmm1"], [1865709626, 6, "movq qword ptr [esp + 0x18], xmm2"], [1865709632, 6, "movss dword ptr [esp + 0x44], xmm0"], [1865709638, 4, "mov eax, dword ptr [esp + 0x44]"], [1865709642, 4, "mov dword ptr [esp + 0x20], eax"], [1865709646, 3, "mov ecx, dword ptr [esi + 0x3c]"], [1865709649, 4, "lea eax, [esp + 0xc]"], [1865709653, 2, "push 0"], [1865709655, 1, "push eax"], [1865709656, 2, "xor edx, edx"], [1865709658, 5, "call 0x6f18ec20"], [1865709663, 3, "mov ecx, dword ptr [esi + 0x3c]"], [1865709666, 4, "lea eax, [esp + 0x18]"], [1865709670, 2, "push 0"], [1865709672, 1, "push eax"], [1865709673, 5, "mov edx, 1"], [1865709678, 5, "call 0x6f18ec20"], [1865709683, 4, "lea ecx, [esp + 0xc]"], [1865709687, 5, "call 0x6f33d280"], [1865709692, 5, "movss xmm0, dword ptr [ebp + 8]"], [1865709697, 1, "push ecx"], [1865709698, 3, "mov ecx, dword ptr [esi + 0x3c]"], [1865709701, 5, "movss dword ptr [esp], xmm0"], [1865709706, 5, "call 0x6f878580"], [1865709711, 1, "pop esi"], [1865709712, 2, "mov esp, ebp"], [1865709714, 1, "pop ebp"], [1865709715, 3, "ret 4"]]}, "sewn": {"start": 1866117504, "end": 1866119998, "bytes": 2494, "sha": "32d6687ce1e010f4c5d6144523b2bdba0a274e3fd0b9f85335f75b392f97dd9f"}, "stations": {"ab180_true": {"handle_call": [1866117584, "call 0x6f037350"], "clear_call": [1866117793, "call 0x6f3a7960"], "gameui_call": [1866117938, "call 0x6f34f3a0"], "keystr_call": [1866118176, "call 0x6f324ad0"], "prefs_init": [1866118517, "call 0x6f023e00"], "prefs_read": [1866118533, "call 0x6f023ed0"], "alloc_call": [1866118806, "call 0x6f1205d4"], "free_call": [1866118983, "call 0x6f120634"], "write_5ac": [1866119195, "mov dword ptr [eax + 0x5ac], ecx"], "btn_call_a": [1866119247, "call 0x6f3b45b0"], "btn_call_b": [1866119304, "call 0x6f3b45f0"], "btn_call_c": [1866119372, "call 0x6f3aec60"], "btn_call_d": [1866119431, "call 0x6f3aeca0"], "refresh_call": [1866119534, "call 0x6f358b10"], "cooldown_call": [1866119614, "call 0x6f3b5810"], "unbind_call": [1866119656, "call 0x6f3925a0"], "apply_call": [1866119897, "call 0x6f356e50"], "gs_call": [1866119940, "call 0x6f771125"], "tail_ret": [1866119948, "ret"]}, "a7960": {"handle_call": [1866103166, "call 0x6f037350"], "lga_cmp": [1866103181, "cmp dword ptr [eax + 0xc], 0x2b61676c"], "busy_gate": [1866103199, "cmp dword ptr [ecx + 0x20], 0"], "flag_gate": [1866103209, "test dword ptr [edi + 0x5c], 0x100"], "flag_144": [1866103227, "mov dword ptr [esi + 0x144], 1"], "flag_90": [1866103237, "mov dword ptr [esi + 0x90], 1"], "vt68_call": [1866103247, "call dword ptr [eax + 0x68]"], "c1_call": [1866103252, "call 0x6f6518d0"], "c2_call": [1866103264, "call 0x6f66dfe0"], "clear_call": [1866103712, "mov dword ptr [eax + 0x5ac], 0xffffffff"]}}, "c_ab180": {}, "n_ab180": 0, "c_a7960": {"0x6f3ab180": [1866117793]}, "n_a7960": 1, "ab180_callees": [[1866117584, "0x6f037350"], [1866117659, "0x6f6518d0"], [1866117672, "0x6f66e700"], [1866117681, "0x6f30e9a0"], [1866117711, "0x6f3f82c0"], [1866117719, "0x6f46f440"], [1866117745, "0x6f3f8140"], [1866117781, "0x6f3f9370"], [1866117793, "0x6f3a7960"], [1866117841, "0x6f66dfe0"], [1866117871, "0x6f652900"], [1866117938, "0x6f34f3a0"], [1866118041, "0x6f6678b0"], [1866118071, "0x6f3b1c90"], [1866118092, "0x6f3b1d20"], [1866118140, "0x6f38f370"], [1866118160, "0x6f0bb8d0"], [1866118176, "0x6f324ad0"], [1866118185, "0x6f336d50"], [1866118245, "0x6f0bfa30"], [1866118322, "0x6f0bb4e0"], [1866118387, "0x6f3af030"], [1866118427, "0x6f326ae0"], [1866118517, "0x6f023e00"], [1866118533, "0x6f023ed0"], [1866118542, "0x6f326ba0"], [1866118568, "0x6f3270a0"], [1866118629, "0x6f63cb00"], [1866118646, "0x6f63cb60"], [1866118677, "0x6f090b00"], [1866118806, "0x6f1205d4"], [1866118983, "0x6f120634"], [1866119090, "0x6f63a8a0"], [1866119104, "0x6f37d800"], [1866119151, "0x6f052f30"], [1866119247, "0x6f3b45b0"], [1866119304, "0x6f3b45f0"], [1866119372, "0x6f3aec60"], [1866119431, "0x6f3aeca0"], [1866119444, "0x6f63ab40"], [1866119466, "0x6f63ac50"], [1866119534, "0x6f358b10"], [1866119553, "0x6f359d60"], [1866119614, "0x6f3b5810"], [1866119656, "0x6f3925a0"], [1866119683, "0x6f350bb0"], [1866119897, "0x6f356e50"], [1866119940, "0x6f771125"]], "summary_sha256": "8a4610c51fbd150a6b65bbd75be5c89b5ef9b24b21413470f9c88aa2ec684fb7"}""")

values = build_values()

check("S0 dll sha256", dll_sha == PIN["dll_sha"])

b_ab = body_facts3(0x6F3AB180, hard_end=0x6F3ABB0D)
p = PIN["b_ab180_true"]
check("S1 ab180_true extent", (b_ab["start"], b_ab["end"], b_ab["bytes"], b_ab["n"]) == (p["start"], p["end"], p["bytes"], p["n"]))
check("S1 ab180_true sha", b_ab["sha"] == p["sha"])
check("S1 ab180_true boundary", b_ab["note"] == p["note"])
check("S1 ab180_true SEQ all", b_ab["seq"] == p["seq"])

sewn = data[v2o(0x6F3AB180) : v2o(0x6F3ABB3E)]
check("S1 sewn R605 ref", (0x6F3ABB3E - 0x6F3AB180, hashlib.sha256(sewn).hexdigest()) == (PIN["sewn"]["bytes"], PIN["sewn"]["sha"]))

for key, va in [("a7960", 0x6F3A7960), ("body_347665", 0x6F347665)]:
    b = body_facts3(va)
    p = PIN["b_" + key]
    check(f"S1 {key} extent", (b["start"], b["end"], b["bytes"], b["n"]) == (p["start"], p["end"], p["bytes"], p["n"]))
    check(f"S1 {key} sha", b["sha"] == p["sha"])
    check(f"S1 {key} SEQ all", b["seq"] == p["seq"])

check("S1 thunk abb30", rd(0x6F3ABB30, 0xE).hex() == "8b89780100008b01ffa02c010000")

STATIONS = json.loads(r"""{"ab180_true": {"handle_call": [1866117584, "call 0x6f037350"], "clear_call": [1866117793, "call 0x6f3a7960"], "gameui_call": [1866117938, "call 0x6f34f3a0"], "keystr_call": [1866118176, "call 0x6f324ad0"], "prefs_init": [1866118517, "call 0x6f023e00"], "prefs_read": [1866118533, "call 0x6f023ed0"], "alloc_call": [1866118806, "call 0x6f1205d4"], "free_call": [1866118983, "call 0x6f120634"], "write_5ac": [1866119195, "mov dword ptr [eax + 0x5ac], ecx"], "btn_call_a": [1866119247, "call 0x6f3b45b0"], "btn_call_b": [1866119304, "call 0x6f3b45f0"], "btn_call_c": [1866119372, "call 0x6f3aec60"], "btn_call_d": [1866119431, "call 0x6f3aeca0"], "refresh_call": [1866119534, "call 0x6f358b10"], "cooldown_call": [1866119614, "call 0x6f3b5810"], "unbind_call": [1866119656, "call 0x6f3925a0"], "apply_call": [1866119897, "call 0x6f356e50"], "gs_call": [1866119940, "call 0x6f771125"], "tail_ret": [1866119948, "ret"]}, "a7960": {"handle_call": [1866103166, "call 0x6f037350"], "lga_cmp": [1866103181, "cmp dword ptr [eax + 0xc], 0x2b61676c"], "busy_gate": [1866103199, "cmp dword ptr [ecx + 0x20], 0"], "flag_gate": [1866103209, "test dword ptr [edi + 0x5c], 0x100"], "flag_144": [1866103227, "mov dword ptr [esi + 0x144], 1"], "flag_90": [1866103237, "mov dword ptr [esi + 0x90], 1"], "vt68_call": [1866103247, "call dword ptr [eax + 0x68]"], "c1_call": [1866103252, "call 0x6f6518d0"], "c2_call": [1866103264, "call 0x6f66dfe0"], "clear_call": [1866103712, "mov dword ptr [eax + 0x5ac], 0xffffffff"]}}""")
bodies3 = {"ab180_true": b_ab, "a7960": body_facts3(0x6F3A7960)}
for grp, table in STATIONS.items():
    for name, (addr, want) in table.items():
        got = None
        for a, s, t in bodies3[grp]["seq"]:
            if a == addr:
                got = t
                break
        check(f"S2 {grp} station {name}", got == want)


def census(target):
    hits = e8_census(target)
    hosts = {}
    for h in hits:
        ho = host_of(h)
        hosts.setdefault(ho, []).append(h)
    return {("0x%x" % ho if ho else "None"): sorted(x for st in hosts.values() for x in st) for ho in hosts}, len(hits)


c1, n1 = census(0x6F3AB180)
check("S3 census ab180", c1 == PIN["c_ab180"])
check("S3 census ab180 n", n1 == PIN["n_ab180"])
c2, n2 = census(0x6F3A7960)
check("S3 census a7960", c2 == PIN["c_a7960"])
check("S3 census a7960 n", n2 == PIN["n_a7960"])

seen = set()
calls = []
for a, s, t in b_ab["seq"]:
    if t.startswith("call ") and "ptr" not in t:
        tgt = t.split()[1]
        if tgt not in seen:
            seen.add(tgt)
            calls.append([a, tgt])
check("S4 ab180 callee census", calls == PIN["ab180_callees"])

summary_text = "\n".join(json.loads(r"""["{tag} G0 identity＝Game.dll sha256 {sha16}…{sha4}（动前实跑一致）＝R605 节沿留移交①兑现＝FUN_6f3ab180 逐句（真界勘正）＋②FUN_6f3a7960 own-body＋③销案注记（e0333 既档）＋④归判（battle 台账 R606）", "ab180_true＝[0x{ab180_true_start:x},0x{ab180_true_end:x}) {ab180_true_bytes}B/{ab180_true_n} sha {ab180_true_sha} boundary={ab180_true_note}", "sewn_R605＝[0x{sewn_start:x},0x{sewn_end:x}) {sewn_bytes}B sha {sewn_sha}（R605 提交缝合假界·本节勘正）", "a7960＝[0x{a7960_start:x},0x{a7960_end:x}) {a7960_bytes}B/{a7960_n} sha {a7960_sha} boundary={a7960_note}", "thunk_abb30＝14B 三条 {{mov ecx,[ecx+0x178]; mov eax,[ecx]; jmp [eax+0x12c]}}＝vt 转发 thunk（slot 0x12c/4=75）分立定谳", "body_347665＝[0x{body_347665_start:x},0x{body_347665_end:x}) {body_347665_bytes}B/{body_347665_n} sha {body_347665_sha} boundary={body_347665_note}", "", "== G1 FUN_6f3ab180 真界勘正＝缝合假界第三例（R578 勘正 R577/R581 同谱）==", "①R605 提交 extent [0x6f3ab180,0x6f3abb3e) 2494B/695 sha 32d6687c…＝**缝合假界**（walk 于 14B thunk 尾 jmp+cc 截止·吞并对齐 nop 0x6f3abb0d-0f＋数据岛 0x6f3abb10-27＋vt 转发 thunk 0x6f3abb30-3d＋int3）＝**真界 [0x6f3ab180,0x6f3abb0d) 2445B/670 sha eb47e3ee…＝主代码单段（末条 ret@0x6f3abb0c·GS check FUN_6f771125 站 0x6f3abb04 先行）**＝census1/R605 引用站 0x6f3ab96e（FUN_6f358b10 刷新壳调用站）在真界域内不变＝", "②caller census＝E8 恰 0＋imm32/dword 全 .text 恰 0＝**全镜像零静态引用**（进入通道＝vt 槽/表驱动候选＝沿留声明·R594/R597 判零谱式）＝", "", "== G2 FUN_6f3ab180 逐句（真界 670 条全 SEQ 机读 PIN·段级语义叙事＝callee 序业务域词承既档）==", "③段 A（门＋能力域读＋清位调）＝0x6f037350 句柄解析→FUN_6f6518d0/FUN_6f66e700→FUN_6f30e9a0 门→0x6f3f82c0/0x6f46f440/0x6f3f8140/0x6f3f9370 能力域读→**FUN_6f3a7960 站 0x6f3ab2a1（沿留②·本节②闭）**→0x6f66dfe0/0x6f652900＝段 B（CGameUI getter 0x6f34f3a0 站 0x6f3ab332→0x6f6678b0→0x6f3b1c90/0x6f3b1d20 tooltip 邻域→0x6f38f370〔其内 +0x5ac 清 0 站 0x6f38f410＝R605 16 站清零域成员〕）＝段 C（0x6f0bb8d0→**FUN_6f324ad0 键串族站 0x6f3ab420**→0x6f336d50→0x6f0bfa30×2/0x6f0bb4e0/0x6f3af030×2/0x6f326ae0）＝段 D（**FUN_6f023e00 CPreferencesWar3 懒初始化站 0x6f3ab575（E-0005 join）＋FUN_6f023ed0 偏好读取器站 0x6f3ab585**→0x6f326ba0/0x6f3270a0）＝段 E（0x6f63cb00/0x6f63cb60→0x6f090b00 帧创建族→**0x6f1205d4/0x6f120634 Storm 分配/释放序**）＝段 F（0x6f63a8a0→0x6f37d800→0x6f052f30）＝**段 G 热键写站 0x6f3ab81b `mov [eax+0x5ac],ecx`**＝段 H 按钮 UI 装载族 {{0x6f3b45b0/0x6f3b45f0/0x6f3aec60/0x6f3aeca0 站 0x6f3ab84f/888/8cc/907＝FUN_6f3ac790 caller 家族四件（R605⑤ 既档 join）}}＝段 I（0x6f63ab40/0x6f63ac50）＝段 J 收尾（**0x6f358b10 刷新壳站 0x6f3ab96e**＋0x6f359d60＋**0x6f3b5810 冷却遮罩驱动链首体（EV2-B4 join）站 0x6f3ab9be**＋0x6f3925a0 记录解绑清帧＋0x6f350bb0＋0x6f356e50 选择应用）→GS check→ret＝**归判＝命令卡记录/按钮装配编排体（能力数据→按钮 UI→热键→冷却→刷新全编排）＝语义名承既档域词不发明**＝", "", "== G3 FUN_6f3a7960 own-body（723B/219 全 SEQ 机读 PIN·换算体 callee 专属）==", "④门序＝arg 句柄对 [edi+0xc/0x10]→FUN_6f037350→**'lga+' 门（站 0x6f3a798d `cmp [eax+0xc],0x2b61676c`）**→[ecx+0x20]==0（站 0x6f3a799f）→[edi+0x5c]&0x100（站 0x6f3a79a9）→旗写 {{[esi+0x144]=1 站 0x6f3a79bb/[esi+0x90]=1 站 0x6f3a79c5}}→[vt+0x68]（站 0x6f3a79cf）→FUN_6f6518d0/FUN_6f66dfe0 双读→[esi+0x12c]/[esi+0x130] 子链环→**热键清位站 0x6f3a7ba0 `mov [eax+0x5ac],0xffffffff`**＝**caller E8 恰 1＝0x6f3ab2a1∈FUN_6f3ab180 独占**（①②互为专属单元）＝e0333:590 +0x144『置 1』单站跨类注记 join＝", "", "== G4 ③销案＋④归判 ==", "⑤③FUN_6f3aea90 tooltip 装载体＝**e0333 增补既档闭（111 条四成本行装载核＋旗写站全集 +0x164/+0x168/+0x16c/+0x170＋callers {{FUN_6f3ac790,FUN_6f3aec00,FUN_6f3b5010}}＋F3 消费落码 command_bar.rs）＝引用即闭销案（R605 沿留③）**＝", "⑥④0x6f347665 归判＝extent [0x{body_347665_start:x},0x{body_347665_end:x}) {body_347665_bytes}B/{body_347665_n}＝esi 场廓 {{0x3c×3,0xe4,0x15c,0x5a4×2,0x5a8,0x5ac×2,0x5b0×2,0x5b4×2,0x5b8×2}}＝**布局/位置结构域（+0x5a4..+0x5b8 带结构拷贝＋0x3c/0xe4/0x15c 布局域）＝非命令卡记录/非能力类＝R605 16 站跨类噪声定性维持（machineread 归判·业务名不发明）**＝", "", "== 语义归判 ==", "⑦归判＝R605①「FUN_6f3ab180 逐句」就此闭合至体级＝**真界勘正（2494B/695→2445B/670·缝合假界第三例）＋670 条全 SEQ 机读 PIN＋段级 callee 序叙事（门→能力域读→清位→CGameUI→tooltip 邻域→键串→偏好→帧创建→Storm 序→热键写→按钮 UI 族→刷新/冷却/解绑/应用→GS ret）＋②FUN_6f3a7960 723B/219 全 SEQ（'lga+' 门＋旗写＋子链环＋热键清位·caller 恰 1 独占）＋③销案＋④噪声归判维持＝落档不落码**＝进入通道零静态引用沿留声明（vt 槽/表驱动候选·运行期他机）"]""")).format(**values) + "\n"
summary_sha = hashlib.sha256(summary_text.encode("utf-8")).hexdigest()
check("S5 summary hash", summary_sha == PIN["summary_sha256"])

mode = "--write" if "--write" in sys.argv else ("--check" if "--check" in sys.argv else "run")
if mode == "--write":
    open(SUMMARY, "w", encoding="utf-8", newline="\n").write(summary_text)
    print("summary written:", SUMMARY, len(summary_text.encode("utf-8")), "B")
print(f"{PASS} passed, {FAIL} failed [{mode}]")
if FAIL:
    sys.exit(1)
sys.exit(0)
