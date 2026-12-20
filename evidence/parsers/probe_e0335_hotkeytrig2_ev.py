# -*- coding: utf-8 -*-
"""BATTLE-HOTKEYTRIG2-EV 探针：R603 节沿留①＝+0x5ac 热键域装载写方体级＝设键装载链
{FUN_6f358750 入口薄壳→FUN_6f34dcb0 分派双臂→FUN_6f398780 12 卡槽键值对查读/FUN_6f398950
FindButton→FUN_6f3b1060→FUN_6f3b1090 setter→[ability+0x5ac]/[rec+0x5ac]→FUN_6f3ac790 tooltip
刷新}＋FUN_6f398d90 record 热键 getter＋FUN_6f3ab180 初始应用体（+0x5ac 站锚·逐句沿留）＋
R603 勘正（写方普查真值 16 站＝值写 4＋清零 9＋跨类噪声 3·初扫误零）＋对账注记（R603×e0328
五十三/五十四 既档重叠 join）（battle 台账 R605）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-hotkeytrig-ev-r602/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_hotkeytrig2_ev.py [--write|--check]
"""
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-hotkeytrig2-ev.txt"
SUMMARY_TAG = "HOTKEYTRIG2"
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
SUMMARY = ROOT + "/evidence/summaries/e0335-hotkeytrig2-ev.txt"
SUMMARY_TAG = "HOTKEYTRIG2"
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




def build_values():
    v = {"tag": "HOTKEYTRIG2", "sha16": dll_sha[:16], "sha4": dll_sha[-4:]}
    for key, va in [("wrapper", 0x6F358750), ("disp", 0x6F34DCB0), ("lookup", 0x6F398780),
                    ("setwrap", 0x6F3B1060), ("setter", 0x6F3B1090), ("setter_t1", 0x6F3B1050),
                    ("setter_t0", 0x6F3B1020), ("getter", 0x6F398D90), ("refresh", 0x6F3AC790),
                    ("loader", 0x6F3AB180)]:
        b = body_facts(va)
        v[key + "_start"] = b["start"]
        v[key + "_end"] = b["end"]
        v[key + "_bytes"] = b["bytes"]
        v[key + "_n"] = b["n"]
        v[key + "_sha"] = b["sha"]
        v[key + "_note"] = b["note"]
    hosts35, n35 = census(0x6F358750)
    hist = {}
    for ho in hosts35:
        if ho == "None":
            continue
        band = int(ho, 16) >> 12
        hist[band] = hist.get(band, 0) + 1
    v["hist"] = " ".join(f"{hex(k)}:{n}" for k, n in sorted(hist.items()))
    return v


def census(target):
    hits = e8_census(target)
    hosts = {}
    for h in hits:
        ho = host_of(h)
        hosts.setdefault(ho, []).append(h)
    return {("0x%x" % ho if ho else "None"): sorted(st) for ho, st in hosts.items()}, len(hits)


PIN = json.loads(r"""{"dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "tag": "HOTKEYTRIG2", "b_wrapper": {"start": 1865779024, "end": 1865779064, "bytes": 40, "n": 20, "sha": "923275af10d6b9d34379a3788bc3299abd1b718db7a807c03d7fe7713c9fb184", "note": "ret+cc(8)", "seq": [[1865779024, 1, "push ebp"], [1865779025, 2, "mov ebp, esp"], [1865779027, 1, "push esi"], [1865779028, 1, "push edi"], [1865779029, 2, "mov esi, edx"], [1865779031, 2, "mov edi, ecx"], [1865779033, 2, "xor edx, edx"], [1865779035, 2, "xor ecx, ecx"], [1865779037, 5, "call 0x6f34f3a0"], [1865779042, 2, "test eax, eax"], [1865779044, 2, "je 0x6f358772"], [1865779046, 3, "push dword ptr [ebp + 8]"], [1865779049, 2, "mov ecx, eax"], [1865779051, 1, "push esi"], [1865779052, 1, "push edi"], [1865779053, 5, "call 0x6f34dcb0"], [1865779058, 1, "pop edi"], [1865779059, 1, "pop esi"], [1865779060, 1, "pop ebp"], [1865779061, 3, "ret 4"]]}, "b_disp": {"start": 1865735344, "end": 1865735422, "bytes": 78, "n": 28, "sha": "f0ba44c7607b5ced19b771f7dc3d76031815706838b5dcce39e2d56e9fc15e17", "note": "ret+cc(2)", "seq": [[1865735344, 1, "push ebp"], [1865735345, 2, "mov ebp, esp"], [1865735347, 1, "push esi"], [1865735348, 3, "push dword ptr [ebp + 0xc]"], [1865735351, 2, "mov esi, ecx"], [1865735353, 3, "push dword ptr [ebp + 8]"], [1865735356, 6, "mov ecx, dword ptr [esi + 0x3c8]"], [1865735362, 5, "call 0x6f398780"], [1865735367, 2, "test eax, eax"], [1865735369, 2, "je 0x6f34dcda"], [1865735371, 3, "push dword ptr [ebp + 0x10]"], [1865735374, 2, "mov ecx, eax"], [1865735376, 5, "call 0x6f3b1060"], [1865735381, 1, "pop esi"], [1865735382, 1, "pop ebp"], [1865735383, 3, "ret 0xc"], [1865735386, 3, "push dword ptr [ebp + 0xc]"], [1865735389, 6, "mov ecx, dword ptr [esi + 0x3c8]"], [1865735395, 3, "push dword ptr [ebp + 8]"], [1865735398, 5, "call 0x6f398950"], [1865735403, 2, "test eax, eax"], [1865735405, 2, "je 0x6f34dcf9"], [1865735407, 3, "push dword ptr [ebp + 0x10]"], [1865735410, 2, "mov ecx, eax"], [1865735412, 5, "call 0x6f3b1090"], [1865735417, 1, "pop esi"], [1865735418, 1, "pop ebp"], [1865735419, 3, "ret 0xc"]]}, "b_lookup": {"start": 1866041216, "end": 1866041321, "bytes": 105, "n": 42, "sha": "f3cab4d0ec259e8383a9b8c897b68b0fd13337072b766a184a6f8a73611621cb", "note": "ret+cc(7)", "seq": [[1866041216, 1, "push ebp"], [1866041217, 2, "mov ebp, esp"], [1866041219, 1, "push ecx"], [1866041220, 6, "mov eax, dword ptr [ecx + 0x154]"], [1866041226, 1, "push ebx"], [1866041227, 1, "push esi"], [1866041228, 3, "add eax, 8"], [1866041231, 1, "push edi"], [1866041232, 3, "mov dword ptr [ebp - 4], eax"], [1866041235, 2, "xor edi, edi"], [1866041237, 2, "xor ecx, ecx"], [1866041239, 2, "mov edx, eax"], [1866041241, 7, "lea esp, [esp]"], [1866041248, 2, "mov eax, dword ptr [edx]"], [1866041250, 3, "mov eax, dword ptr [edi + eax]"], [1866041253, 2, "test eax, eax"], [1866041255, 2, "je 0x6f3987c8"], [1866041257, 7, "cmp dword ptr [eax + 0x94], 0"], [1866041264, 2, "je 0x6f3987c8"], [1866041266, 6, "mov esi, dword ptr [eax + 0x190]"], [1866041272, 3, "mov ebx, dword ptr [ebp + 8]"], [1866041275, 3, "cmp dword ptr [esi + 4], ebx"], [1866041278, 3, "mov ebx, dword ptr [ebp + 0xc]"], [1866041281, 2, "jne 0x6f3987c8"], [1866041283, 3, "cmp dword ptr [esi + 8], ebx"], [1866041286, 2, "je 0x6f3987e0"], [1866041288, 1, "inc ecx"], [1866041289, 3, "add edx, 0x10"], [1866041292, 3, "cmp ecx, 3"], [1866041295, 2, "jb 0x6f3987a0"], [1866041297, 3, "add edi, 4"], [1866041300, 3, "cmp edi, 0x10"], [1866041303, 2, "jae 0x6f3987de"], [1866041305, 3, "mov eax, dword ptr [ebp - 4]"], [1866041308, 2, "jmp 0x6f398795"], [1866041310, 2, "xor eax, eax"], [1866041312, 1, "pop edi"], [1866041313, 1, "pop esi"], [1866041314, 1, "pop ebx"], [1866041315, 2, "mov esp, ebp"], [1866041317, 1, "pop ebp"], [1866041318, 3, "ret 8"]]}, "b_setwrap": {"start": 1866141792, "end": 1866141828, "bytes": 36, "n": 14, "sha": "67a10be6d94e5cea4abeda08c289f4a56ad8bd3a25cc9b46482805792d123246", "note": "ret+cc(12)", "seq": [[1866141792, 1, "push ebp"], [1866141793, 2, "mov ebp, esp"], [1866141795, 1, "push esi"], [1866141796, 2, "mov esi, ecx"], [1866141798, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866141804, 2, "test ecx, ecx"], [1866141806, 2, "je 0x6f3b107f"], [1866141808, 3, "push dword ptr [ebp + 8]"], [1866141811, 5, "call 0x6f3b1090"], [1866141816, 2, "mov ecx, esi"], [1866141818, 5, "call 0x6f3ac790"], [1866141823, 1, "pop esi"], [1866141824, 1, "pop ebp"], [1866141825, 3, "ret 4"]]}, "b_setter": {"start": 1866141840, "end": 1866141856, "bytes": 16, "n": 6, "sha": "f23cc380e661cd147ee1a97e101d08479b649ed47714b659364e7bde3e85a5e4", "note": "ret+prologue", "seq": [[1866141840, 1, "push ebp"], [1866141841, 2, "mov ebp, esp"], [1866141843, 3, "mov eax, dword ptr [ebp + 8]"], [1866141846, 6, "mov dword ptr [ecx + 0x5ac], eax"], [1866141852, 1, "pop ebp"], [1866141853, 3, "ret 4"]]}, "b_setter_t1": {"start": 1866141776, "end": 1866141792, "bytes": 16, "n": 6, "sha": "f23cc380e661cd147ee1a97e101d08479b649ed47714b659364e7bde3e85a5e4", "note": "ret+prologue", "seq": [[1866141776, 1, "push ebp"], [1866141777, 2, "mov ebp, esp"], [1866141779, 3, "mov eax, dword ptr [ebp + 8]"], [1866141782, 6, "mov dword ptr [ecx + 0x5ac], eax"], [1866141788, 1, "pop ebp"], [1866141789, 3, "ret 4"]]}, "b_setter_t0": {"start": 1866141728, "end": 1866141744, "bytes": 16, "n": 6, "sha": "91953bf17a94359275b77eb41bb084c93a1fbedcfc0682d7a4168f1ae9b95d42", "note": "ret+prologue", "seq": [[1866141728, 1, "push ebp"], [1866141729, 2, "mov ebp, esp"], [1866141731, 3, "mov eax, dword ptr [ebp + 8]"], [1866141734, 6, "mov dword ptr [ecx + 0x1ac], eax"], [1866141740, 1, "pop ebp"], [1866141741, 3, "ret 4"]]}, "b_getter": {"start": 1866042768, "end": 1866042781, "bytes": 13, "n": 3, "sha": "2bbf6223bb37343576c8b53ffa525b201564b469d5cc79dafba4cfbd33696ac7", "note": "ret+cc(3)", "seq": [[1866042768, 6, "mov eax, dword ptr [ecx + 0x190]"], [1866042774, 6, "mov eax, dword ptr [eax + 0x5ac]"], [1866042780, 1, "ret"]]}, "b_refresh": {"start": 1866123152, "end": 1866123418, "bytes": 266, "n": 82, "sha": "dabaf1e8cce61c23b9d4950ca1d9084a3ea2dac8071f2318cc07d40407f35c76", "note": "ret+cc(6)", "seq": [[1866123152, 1, "push esi"], [1866123153, 2, "mov esi, ecx"], [1866123155, 7, "cmp dword ptr [esi + 0x190], 0"], [1866123162, 6, "je 0x6f3ac898"], [1866123168, 6, "mov eax, dword ptr [esi + 0x188]"], [1866123174, 2, "test eax, eax"], [1866123176, 6, "je 0x6f3ac898"], [1866123182, 1, "push edi"], [1866123183, 3, "cmp eax, 1"], [1866123186, 2, "jne 0x6f3ac824"], [1866123188, 5, "call 0x6f399720"], [1866123193, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866123199, 2, "mov edi, eax"], [1866123201, 3, "mov edx, dword ptr [ecx + 0x28]"], [1866123204, 3, "sub edx, 0"], [1866123207, 2, "je 0x6f3ac7f9"], [1866123209, 1, "dec edx"], [1866123210, 6, "jne 0x6f3ac897"], [1866123216, 1, "push edx"], [1866123217, 2, "push 1"], [1866123219, 6, "push dword ptr [ecx + 0x598]"], [1866123225, 3, "lea eax, [ecx + 0x2c]"], [1866123228, 6, "push dword ptr [ecx + 0x590]"], [1866123234, 6, "push dword ptr [ecx + 0x58c]"], [1866123240, 6, "push dword ptr [ecx + 0x594]"], [1866123246, 2, "mov ecx, edi"], [1866123248, 1, "push eax"], [1866123249, 5, "call 0x6f3aea90"], [1866123254, 1, "pop edi"], [1866123255, 1, "pop esi"], [1866123256, 1, "ret"], [1866123257, 2, "push 0"], [1866123259, 2, "push 1"], [1866123261, 6, "push dword ptr [ecx + 0x598]"], [1866123267, 6, "lea eax, [ecx + 0x8c]"], [1866123273, 6, "push dword ptr [ecx + 0x590]"], [1866123279, 6, "push dword ptr [ecx + 0x58c]"], [1866123285, 1, "push eax"], [1866123286, 3, "lea eax, [ecx + 0x2c]"], [1866123289, 2, "mov ecx, edi"], [1866123291, 1, "push eax"], [1866123292, 5, "call 0x6f3b3de0"], [1866123297, 1, "pop edi"], [1866123298, 1, "pop esi"], [1866123299, 1, "ret"], [1866123300, 5, "call 0x6f3997c0"], [1866123305, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866123311, 2, "mov edi, eax"], [1866123313, 3, "mov edx, dword ptr [ecx + 0x28]"], [1866123316, 3, "sub edx, 0"], [1866123319, 2, "je 0x6f3ac86a"], [1866123321, 1, "dec edx"], [1866123322, 2, "jne 0x6f3ac897"], [1866123324, 1, "push edx"], [1866123325, 6, "push dword ptr [ecx + 0x598]"], [1866123331, 6, "lea eax, [ecx + 0x18c]"], [1866123337, 6, "push dword ptr [ecx + 0x590]"], [1866123343, 6, "push dword ptr [ecx + 0x58c]"], [1866123349, 6, "push dword ptr [ecx + 0x594]"], [1866123355, 1, "push eax"], [1866123356, 3, "lea eax, [ecx + 0x2c]"], [1866123359, 2, "mov ecx, edi"], [1866123361, 1, "push eax"], [1866123362, 5, "call 0x6f3aec00"], [1866123367, 1, "pop edi"], [1866123368, 1, "pop esi"], [1866123369, 1, "ret"], [1866123370, 2, "push 0"], [1866123372, 6, "push dword ptr [ecx + 0x598]"], [1866123378, 6, "lea eax, [ecx + 0x18c]"], [1866123384, 6, "push dword ptr [ecx + 0x590]"], [1866123390, 6, "push dword ptr [ecx + 0x58c]"], [1866123396, 1, "push eax"], [1866123397, 6, "lea eax, [ecx + 0x8c]"], [1866123403, 1, "push eax"], [1866123404, 3, "lea eax, [ecx + 0x2c]"], [1866123407, 2, "mov ecx, edi"], [1866123409, 1, "push eax"], [1866123410, 5, "call 0x6f3b3f40"], [1866123415, 1, "pop edi"], [1866123416, 1, "pop esi"], [1866123417, 1, "ret"]]}, "b_loader": {"start": 1866117504, "end": 1866119998, "bytes": 2494, "n": 695, "sha": "32d6687ce1e010f4c5d6144523b2bdba0a274e3fd0b9f85335f75b392f97dd9f", "note": "jmp+cc(2)", "seq": [[1866117504, 1, "push ebp"], [1866117505, 2, "mov ebp, esp"], [1866117507, 2, "push -1"], [1866117509, 5, "push 0x6f8e0acb"], [1866117514, 6, "mov eax, dword ptr fs:[0]"], [1866117520, 1, "push eax"], [1866117521, 6, "sub esp, 0x53c"], [1866117527, 5, "mov eax, dword ptr [0x6fb6a774]"], [1866117532, 2, "xor eax, ebp"], [1866117534, 3, "mov dword ptr [ebp - 0x10], eax"], [1866117537, 1, "push ebx"], [1866117538, 1, "push esi"], [1866117539, 1, "push edi"], [1866117540, 1, "push eax"], [1866117541, 3, "lea eax, [ebp - 0xc]"], [1866117544, 6, "mov dword ptr fs:[0], eax"], [1866117550, 2, "mov edi, ecx"], [1866117552, 6, "mov dword ptr [ebp - 0x508], edi"], [1866117558, 6, "mov ebx, dword ptr [edi + 0x124]"], [1866117564, 6, "mov dword ptr [ebp - 0x53c], ebx"], [1866117570, 2, "test ebx, ebx"], [1866117572, 6, "je 0x6f3abae2"], [1866117578, 3, "mov edx, dword ptr [ebx + 0x10]"], [1866117581, 3, "mov ecx, dword ptr [ebx + 0xc]"], [1866117584, 5, "call 0x6f037350"], [1866117589, 2, "test eax, eax"], [1866117591, 6, "je 0x6f3abae0"], [1866117597, 2, "xor ecx, ecx"], [1866117599, 7, "cmp dword ptr [eax + 0xc], 0x2b61676c"], [1866117606, 3, "sete cl"], [1866117609, 2, "xor edx, edx"], [1866117611, 2, "test ecx, ecx"], [1866117613, 3, "cmovne edx, eax"], [1866117616, 2, "test edx, edx"], [1866117618, 6, "je 0x6f3abae0"], [1866117624, 4, "cmp dword ptr [edx + 0x20], 0"], [1866117628, 6, "jne 0x6f3abae0"], [1866117634, 7, "test dword ptr [ebx + 0x5c], 0x100"], [1866117641, 6, "jne 0x6f3abae0"], [1866117647, 2, "mov ecx, ebx"], [1866117649, 10, "mov dword ptr [edi + 0x144], 0"], [1866117659, 5, "call 0x6f6518d0"], [1866117664, 2, "mov ecx, ebx"], [1866117666, 6, "mov dword ptr [ebp - 0x52c], eax"], [1866117672, 5, "call 0x6f66e700"], [1866117677, 2, "test eax, eax"], [1866117679, 2, "je 0x6f3ab23f"], [1866117681, 5, "call 0x6f30e9a0"], [1866117686, 2, "test eax, eax"], [1866117688, 2, "jne 0x6f3ab23f"], [1866117690, 3, "lea esi, [eax + 1]"], [1866117693, 2, "jmp 0x6f3ab241"], [1866117695, 2, "xor esi, esi"], [1866117697, 2, "push 1"], [1866117699, 2, "push 1"], [1866117701, 2, "push 0"], [1866117703, 2, "push 1"], [1866117705, 6, "mov dword ptr [ebp - 0x524], esi"], [1866117711, 5, "call 0x6f3f82c0"], [1866117716, 1, "push eax"], [1866117717, 2, "mov ecx, ebx"], [1866117719, 5, "call 0x6f46f440"], [1866117724, 7, "cmp dword ptr [ebp - 0x52c], 0"], [1866117731, 2, "jne 0x6f3ab2be"], [1866117733, 2, "test eax, eax"], [1866117735, 2, "je 0x6f3ab2ab"], [1866117737, 2, "push 1"], [1866117739, 2, "push 1"], [1866117741, 2, "push 0"], [1866117743, 2, "push 1"], [1866117745, 5, "call 0x6f3f8140"], [1866117750, 1, "push eax"], [1866117751, 2, "mov ecx, ebx"], [1866117753, 5, "call 0x6f46f440"], [1866117758, 2, "test eax, eax"], [1866117760, 2, "je 0x6f3ab2ab"], [1866117762, 6, "mov ecx, dword ptr [0x6fbe4238]"], [1866117768, 2, "push 0"], [1866117770, 2, "push 1"], [1866117772, 2, "push 1"], [1866117774, 4, "movzx ecx, word ptr [ecx + 0x28]"], [1866117778, 1, "push ecx"], [1866117779, 2, "mov ecx, eax"], [1866117781, 5, "call 0x6f3f9370"], [1866117786, 2, "test eax, eax"], [1866117788, 2, "je 0x6f3ab2ab"], [1866117790, 1, "push eax"], [1866117791, 2, "mov ecx, edi"], [1866117793, 5, "call 0x6f3a7960"], [1866117798, 5, "jmp 0x6f3abaf1"], [1866117803, 2, "mov eax, dword ptr [edi]"], [1866117805, 2, "mov ecx, edi"], [1866117807, 10, "mov dword ptr [edi + 0x90], 0"], [1866117817, 3, "call dword ptr [eax + 0x64]"], [1866117820, 2, "jmp 0x6f3ab2cf"], [1866117822, 2, "mov eax, dword ptr [edi]"], [1866117824, 2, "mov ecx, edi"], [1866117826, 10, "mov dword ptr [edi + 0x90], 1"], [1866117836, 3, "call dword ptr [eax + 0x68]"], [1866117839, 2, "mov ecx, ebx"], [1866117841, 5, "call 0x6f66dfe0"], [1866117846, 6, "mov dword ptr [ebp - 0x534], eax"], [1866117852, 2, "test eax, eax"], [1866117854, 2, "jne 0x6f3ab2ed"], [1866117856, 2, "mov edx, dword ptr [edi]"], [1866117858, 2, "mov ecx, edi"], [1866117860, 6, "mov dword ptr [edi + 0x90], eax"], [1866117866, 3, "call dword ptr [edx + 0x64]"], [1866117869, 2, "mov ecx, ebx"], [1866117871, 5, "call 0x6f652900"], [1866117876, 2, "test eax, eax"], [1866117878, 2, "je 0x6f3ab306"], [1866117880, 10, "mov dword ptr [ebp - 0x520], 1"], [1866117890, 2, "test esi, esi"], [1866117892, 2, "jne 0x6f3ab310"], [1866117894, 10, "mov dword ptr [ebp - 0x520], 0"], [1866117904, 2, "xor eax, eax"], [1866117906, 6, "cmp ebx, dword ptr [edi + 0x13c]"], [1866117912, 5, "mov ebx, 1"], [1866117917, 3, "sete al"], [1866117920, 2, "mov ecx, ebx"], [1866117922, 2, "xor esi, esi"], [1866117924, 6, "mov dword ptr [ebp - 0x528], eax"], [1866117930, 2, "xor edx, edx"], [1866117932, 6, "mov dword ptr [ebp - 0x51c], esi"], [1866117938, 5, "call 0x6f34f3a0"], [1866117943, 2, "xor edx, edx"], [1866117945, 6, "mov dword ptr [ebp - 0x50c], edx"], [1866117951, 6, "mov eax, dword ptr [eax + 0x210]"], [1866117957, 6, "mov dword ptr [ebp - 0x538], eax"], [1866117963, 6, "mov eax, dword ptr [edi + 0x12c]"], [1866117969, 6, "mov dword ptr [ebp - 0x544], eax"], [1866117975, 2, "test eax, eax"], [1866117977, 6, "je 0x6f3abaa9"], [1866117983, 1, "nop"], [1866117984, 6, "cmp edx, dword ptr [ebp - 0x534]"], [1866117990, 7, "lea esi, [edx*8]"], [1866117997, 6, "mov eax, dword ptr [edi + 0x130]"], [1866118003, 2, "sbb ebx, ebx"], [1866118005, 6, "mov dword ptr [ebp - 0x4fc], esi"], [1866118011, 1, "inc ebx"], [1866118012, 7, "cmp dword ptr [ebp - 0x52c], 0"], [1866118019, 3, "mov ecx, dword ptr [eax + esi]"], [1866118022, 4, "mov esi, dword ptr [eax + esi + 4]"], [1866118026, 6, "mov dword ptr [ebp - 0x4f4], ecx"], [1866118032, 2, "je 0x6f3ab3c0"], [1866118034, 6, "mov ecx, dword ptr [ebp - 0x53c]"], [1866118040, 1, "push edx"], [1866118041, 5, "call 0x6f6678b0"], [1866118046, 2, "mov edi, eax"], [1866118048, 6, "mov dword ptr [ebp - 0x4f8], edi"], [1866118054, 2, "test edi, edi"], [1866118056, 2, "je 0x6f3ab3c8"], [1866118058, 6, "mov ecx, dword ptr [edi + 0x84]"], [1866118064, 2, "test ecx, ecx"], [1866118066, 2, "je 0x6f3ab3c8"], [1866118068, 1, "push ecx"], [1866118069, 2, "mov ecx, esi"], [1866118071, 5, "call 0x6f3b1c90"], [1866118076, 2, "push 1"], [1866118078, 2, "jmp 0x6f3ab3ca"], [1866118080, 2, "xor edi, edi"], [1866118082, 6, "mov dword ptr [ebp - 0x4f8], edi"], [1866118088, 2, "push 0"], [1866118090, 2, "mov ecx, esi"], [1866118092, 5, "call 0x6f3b1d20"], [1866118097, 2, "test edi, edi"], [1866118099, 6, "jne 0x6f3ab4c1"], [1866118105, 6, "mov edi, dword ptr [ebp - 0x508]"], [1866118111, 6, "mov edx, dword ptr [ebp - 0x4fc]"], [1866118117, 6, "mov eax, dword ptr [edi + 0x130]"], [1866118123, 7, "mov dword ptr [edx + eax], 0"], [1866118130, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866118136, 2, "test ecx, ecx"], [1866118138, 2, "je 0x6f3ab401"], [1866118140, 5, "call 0x6f38f370"], [1866118145, 2, "xor ecx, ecx"], [1866118147, 5, "mov eax, 0x50"], [1866118152, 2, "test ebx, ebx"], [1866118154, 3, "cmovne eax, ecx"], [1866118157, 2, "mov ecx, esi"], [1866118159, 1, "push eax"], [1866118160, 5, "call 0x6f0bb8d0"], [1866118165, 2, "test ebx, ebx"], [1866118167, 2, "je 0x6f3ab42e"], [1866118169, 2, "xor edx, edx"], [1866118171, 5, "mov ecx, 0x6f9925d0"], [1866118176, 5, "call 0x6f324ad0"], [1866118181, 2, "mov edx, eax"], [1866118183, 2, "mov ecx, esi"], [1866118185, 5, "call 0x6f336d50"], [1866118190, 6, "mov ecx, dword ptr [esi + 0x15c]"], [1866118196, 6, "mov eax, dword ptr [esi + 0x158]"], [1866118202, 6, "mov dword ptr [ebp - 0x4f4], eax"], [1866118208, 2, "test ecx, ecx"], [1866118210, 2, "je 0x6f3ab488"], [1866118212, 2, "test eax, eax"], [1866118214, 2, "je 0x6f3ab488"], [1866118216, 2, "neg ebx"], [1866118218, 6, "lea eax, [ebp - 0x4fc]"], [1866118224, 1, "push eax"], [1866118225, 2, "sbb bl, bl"], [1866118227, 3, "movzx edi, bl"], [1866118230, 3, "shl edi, 0x18"], [1866118233, 6, "or edi, 0xffffff"], [1866118239, 6, "mov dword ptr [ebp - 0x4fc], edi"], [1866118245, 5, "call 0x6f0bfa30"], [1866118250, 6, "mov ecx, dword ptr [ebp - 0x4f4]"], [1866118256, 6, "lea eax, [ebp - 0x4fc]"], [1866118262, 1, "push eax"], [1866118263, 6, "mov dword ptr [ebp - 0x4fc], edi"], [1866118269, 5, "call 0x6f0bfa30"], [1866118274, 6, "mov edi, dword ptr [ebp - 0x508]"], [1866118280, 2, "mov eax, dword ptr [esi]"], [1866118282, 2, "mov ecx, esi"], [1866118284, 10, "mov dword ptr [esi + 0x90], 0"], [1866118294, 3, "call dword ptr [eax + 0x64]"], [1866118297, 2, "mov eax, dword ptr [esi]"], [1866118299, 2, "mov ecx, esi"], [1866118301, 10, "mov dword ptr [esi + 0x90], 1"], [1866118311, 3, "call dword ptr [eax + 0x68]"], [1866118314, 6, "push dword ptr [edi + 0x140]"], [1866118320, 2, "mov ecx, esi"], [1866118322, 5, "call 0x6f0bb4e0"], [1866118327, 5, "mov ebx, 1"], [1866118332, 5, "jmp 0x6f3aba8a"], [1866118337, 7, "cmp dword ptr [ebp - 0x528], 0"], [1866118344, 2, "je 0x6f3ab4ea"], [1866118346, 6, "mov eax, dword ptr [ebp - 0x508]"], [1866118352, 6, "mov ecx, dword ptr [ebp - 0x51c]"], [1866118358, 6, "cmp edi, dword ptr [eax + 0x138]"], [1866118364, 5, "mov eax, 1"], [1866118369, 3, "cmove ecx, eax"], [1866118372, 6, "mov dword ptr [ebp - 0x51c], ecx"], [1866118378, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866118384, 2, "push 0"], [1866118386, 1, "push edi"], [1866118387, 5, "call 0x6f3af030"], [1866118392, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866118398, 2, "push 1"], [1866118400, 1, "push edi"], [1866118401, 5, "call 0x6f3af030"], [1866118406, 3, "mov ebx, dword ptr [edi + 0x30]"], [1866118409, 6, "mov dword ptr [ebp - 0x540], ebx"], [1866118415, 6, "cmp ebx, dword ptr [ebp - 0x4f4]"], [1866118421, 2, "je 0x6f3ab56b"], [1866118423, 2, "xor edx, edx"], [1866118425, 2, "mov ecx, ebx"], [1866118427, 5, "call 0x6f326ae0"], [1866118432, 2, "mov edx, eax"], [1866118434, 2, "mov ecx, esi"], [1866118436, 5, "call 0x6f336d50"], [1866118441, 6, "mov ecx, dword ptr [esi + 0x15c]"], [1866118447, 6, "mov edi, dword ptr [esi + 0x158]"], [1866118453, 2, "test ecx, ecx"], [1866118455, 2, "je 0x6f3ab56b"], [1866118457, 2, "test edi, edi"], [1866118459, 2, "je 0x6f3ab56b"], [1866118461, 6, "lea eax, [ebp - 0x4f4]"], [1866118467, 10, "mov dword ptr [ebp - 0x4f4], 0xffffffff"], [1866118477, 1, "push eax"], [1866118478, 5, "call 0x6f0bfa30"], [1866118483, 6, "lea eax, [ebp - 0x4f4]"], [1866118489, 10, "mov dword ptr [ebp - 0x4f4], 0xffffffff"], [1866118499, 1, "push eax"], [1866118500, 2, "mov ecx, edi"], [1866118502, 5, "call 0x6f0bfa30"], [1866118507, 10, "mov dword ptr [ebp - 0x504], 0"], [1866118517, 5, "call 0x6f023e00"], [1866118522, 6, "lea ecx, [ebp - 0x504]"], [1866118528, 1, "push ecx"], [1866118529, 2, "push 0x2a"], [1866118531, 2, "mov ecx, eax"], [1866118533, 5, "call 0x6f023ed0"], [1866118538, 2, "xor edx, edx"], [1866118540, 2, "mov ecx, ebx"], [1866118542, 5, "call 0x6f326ba0"], [1866118547, 7, "cmp dword ptr [ebp - 0x504], 0"], [1866118554, 6, "mov dword ptr [ebp - 0x4f4], eax"], [1866118560, 2, "je 0x6f3ab5b1"], [1866118562, 2, "push 1"], [1866118564, 2, "xor edx, edx"], [1866118566, 2, "mov ecx, ebx"], [1866118568, 5, "call 0x6f3270a0"], [1866118573, 2, "mov edi, eax"], [1866118575, 2, "jmp 0x6f3ab5b3"], [1866118577, 2, "xor edi, edi"], [1866118579, 6, "mov eax, dword ptr [ebp - 0x4f8]"], [1866118585, 7, "test dword ptr [eax + 0x20], 0x2000"], [1866118592, 2, "je 0x6f3ab5db"], [1866118594, 7, "cmp dword ptr [0x6fb592f0], 0"], [1866118601, 2, "je 0x6f3ab5db"], [1866118603, 7, "cmp dword ptr [ebp - 0x524], 0"], [1866118610, 2, "je 0x6f3ab5db"], [1866118612, 5, "mov ebx, 1"], [1866118617, 2, "jmp 0x6f3ab5dd"], [1866118619, 2, "xor ebx, ebx"], [1866118621, 2, "mov ecx, eax"], [1866118623, 6, "mov dword ptr [ebp - 0x500], ebx"], [1866118629, 5, "call 0x6f63cb00"], [1866118634, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866118640, 6, "mov dword ptr [ebp - 0x510], eax"], [1866118646, 5, "call 0x6f63cb60"], [1866118651, 6, "mov dword ptr [ebp - 0x514], eax"], [1866118657, 2, "test ebx, ebx"], [1866118659, 2, "je 0x6f3ab61a"], [1866118661, 5, "push 0x200"], [1866118666, 6, "lea edx, [ebp - 0x4f0]"], [1866118672, 5, "mov ecx, 0x6f9925ec"], [1866118677, 5, "call 0x6f090b00"], [1866118682, 7, "cmp dword ptr [ebp - 0x520], 0"], [1866118689, 6, "je 0x6f3ab73b"], [1866118695, 6, "mov eax, dword ptr [ebp - 0x4f8]"], [1866118701, 7, "test dword ptr [eax + 0x20], 0x200"], [1866118708, 6, "je 0x6f3ab73b"], [1866118714, 6, "mov eax, dword ptr [ebp - 0x50c]"], [1866118720, 2, "xor ebx, ebx"], [1866118722, 3, "cmp eax, 5"], [1866118725, 2, "ja 0x6f3ab676"], [1866118727, 7, "jmp dword ptr [eax*4 + 0x6f3abb10]"], [1866118734, 5, "mov ebx, 7"], [1866118739, 2, "jmp 0x6f3ab676"], [1866118741, 5, "mov ebx, 8"], [1866118746, 2, "jmp 0x6f3ab676"], [1866118748, 5, "mov ebx, 4"], [1866118753, 2, "jmp 0x6f3ab676"], [1866118755, 5, "mov ebx, 5"], [1866118760, 2, "jmp 0x6f3ab676"], [1866118762, 5, "mov ebx, 1"], [1866118767, 2, "jmp 0x6f3ab676"], [1866118769, 5, "mov ebx, 2"], [1866118774, 2, "push 0x20"], [1866118776, 3, "lea edx, [ebp - 0x70]"], [1866118779, 5, "mov ecx, 0x6f992600"], [1866118784, 5, "call 0x6f090b00"], [1866118789, 1, "push ebx"], [1866118790, 6, "push dword ptr [ebp - 0x4f4]"], [1866118796, 3, "lea eax, [ebp - 0x70]"], [1866118799, 1, "push eax"], [1866118800, 3, "lea eax, [ebp - 0x50]"], [1866118803, 2, "push 0x40"], [1866118805, 1, "push eax"], [1866118806, 5, "call 0x6f1205d4"], [1866118811, 3, "add esp, 0x14"], [1866118814, 6, "lea edx, [ebp - 0xf0]"], [1866118820, 5, "mov ecx, 0x6f992614"], [1866118825, 5, "push 0x80"], [1866118830, 5, "call 0x6f090b00"], [1866118835, 6, "mov eax, dword ptr [ebp - 0x504]"], [1866118841, 2, "test eax, eax"], [1866118843, 2, "je 0x6f3ab6c8"], [1866118845, 2, "test edi, edi"], [1866118847, 2, "je 0x6f3ab6c8"], [1866118849, 3, "cmp byte ptr [edi], 0"], [1866118852, 2, "mov ebx, edi"], [1866118854, 2, "jne 0x6f3ab6cd"], [1866118856, 5, "mov ebx, 0x6f950d90"], [1866118861, 2, "test eax, eax"], [1866118863, 2, "je 0x6f3ab6df"], [1866118865, 2, "test edi, edi"], [1866118867, 2, "je 0x6f3ab6df"], [1866118869, 3, "cmp byte ptr [edi], 0"], [1866118872, 5, "mov edi, 0x6f95be10"], [1866118877, 2, "jne 0x6f3ab6e4"], [1866118879, 5, "mov edi, 0x6f950d90"], [1866118884, 6, "mov eax, dword ptr [ebp - 0x500]"], [1866118890, 6, "mov cl, byte ptr [ebp - 0x4f0]"], [1866118896, 2, "test eax, eax"], [1866118898, 2, "je 0x6f3ab6fd"], [1866118900, 5, "mov edx, 0x6f95be10"], [1866118905, 2, "test cl, cl"], [1866118907, 2, "jne 0x6f3ab702"], [1866118909, 5, "mov edx, 0x6f950d90"], [1866118914, 2, "test eax, eax"], [1866118916, 2, "je 0x6f3ab710"], [1866118918, 6, "lea eax, [ebp - 0x4f0]"], [1866118924, 2, "test cl, cl"], [1866118926, 2, "jne 0x6f3ab715"], [1866118928, 5, "mov eax, 0x6f950d90"], [1866118933, 1, "push ebx"], [1866118934, 1, "push edi"], [1866118935, 6, "lea ecx, [ebp - 0xf0]"], [1866118941, 1, "push ecx"], [1866118942, 1, "push edx"], [1866118943, 1, "push eax"], [1866118944, 5, "push 0x6f992628"], [1866118949, 6, "lea eax, [ebp - 0x2f0]"], [1866118955, 5, "push 0x200"], [1866118960, 1, "push eax"], [1866118961, 5, "call 0x6f1205d4"], [1866118966, 3, "add esp, 0x20"], [1866118969, 2, "jmp 0x6f3ab7aa"], [1866118971, 2, "push 0x40"], [1866118973, 6, "push dword ptr [ebp - 0x4f4]"], [1866118979, 3, "lea eax, [ebp - 0x50]"], [1866118982, 1, "push eax"], [1866118983, 5, "call 0x6f120634"], [1866118988, 7, "cmp dword ptr [ebp - 0x504], 0"], [1866118995, 2, "je 0x6f3ab75e"], [1866118997, 2, "test edi, edi"], [1866118999, 2, "je 0x6f3ab75e"], [1866119001, 3, "cmp byte ptr [edi], 0"], [1866119004, 2, "jne 0x6f3ab763"], [1866119006, 5, "mov edi, 0x6f950d90"], [1866119011, 6, "mov al, byte ptr [ebp - 0x4f0]"], [1866119017, 2, "test ebx, ebx"], [1866119019, 2, "je 0x6f3ab776"], [1866119021, 5, "mov ecx, 0x6f95be10"], [1866119026, 2, "test al, al"], [1866119028, 2, "jne 0x6f3ab77b"], [1866119030, 5, "mov ecx, 0x6f950d90"], [1866119035, 2, "test ebx, ebx"], [1866119037, 2, "je 0x6f3ab789"], [1866119039, 2, "test al, al"], [1866119041, 6, "lea eax, [ebp - 0x4f0]"], [1866119047, 2, "jne 0x6f3ab78e"], [1866119049, 5, "mov eax, 0x6f950d90"], [1866119054, 1, "push edi"], [1866119055, 1, "push ecx"], [1866119056, 1, "push eax"], [1866119057, 5, "push 0x6f978824"], [1866119062, 6, "lea eax, [ebp - 0x2f0]"], [1866119068, 5, "push 0x200"], [1866119073, 1, "push eax"], [1866119074, 5, "call 0x6f1205d4"], [1866119079, 3, "add esp, 0x18"], [1866119082, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866119088, 2, "push 0"], [1866119090, 5, "call 0x6f63a8a0"], [1866119095, 2, "mov edi, eax"], [1866119097, 6, "lea ecx, [ebp - 0x518]"], [1866119103, 1, "push edi"], [1866119104, 5, "call 0x6f37d800"], [1866119109, 6, "mov ecx, dword ptr [ebp - 0x518]"], [1866119115, 2, "xor ebx, ebx"], [1866119117, 7, "mov dword ptr [ebp - 4], 0"], [1866119124, 6, "mov dword ptr [ebp - 0x4f4], ecx"], [1866119130, 2, "test ecx, ecx"], [1866119132, 2, "je 0x6f3ab806"], [1866119134, 2, "mov eax, dword ptr [ecx]"], [1866119136, 6, "lea edx, [ebp - 0x548]"], [1866119142, 1, "push edx"], [1866119143, 6, "call dword ptr [eax + 0x36c]"], [1866119149, 2, "mov ecx, eax"], [1866119151, 5, "call 0x6f052f30"], [1866119156, 6, "mov ecx, dword ptr [ebp - 0x4f4]"], [1866119162, 2, "mov ebx, eax"], [1866119164, 2, "mov edx, dword ptr [ecx]"], [1866119166, 6, "call dword ptr [edx + 0x3d4]"], [1866119172, 2, "add ebx, eax"], [1866119174, 6, "mov ecx, dword ptr [ebp - 0x50c]"], [1866119180, 6, "mov eax, dword ptr [esi + 0x190]"], [1866119186, 2, "push 0"], [1866119188, 7, "mov ecx, dword ptr [ecx*4 + 0x6fb69a08]"], [1866119195, 6, "mov dword ptr [eax + 0x5ac], ecx"], [1866119201, 2, "mov ecx, esi"], [1866119203, 2, "test ebx, ebx"], [1866119205, 2, "jne 0x6f3ab8a2"], [1866119207, 6, "lea eax, [ebp - 0x2f0]"], [1866119213, 6, "cmp dword ptr [ebp - 0x504], ebx"], [1866119219, 2, "je 0x6f3ab86e"], [1866119221, 6, "cmp dword ptr [ebp - 0x500], ebx"], [1866119227, 2, "je 0x6f3ab859"], [1866119229, 6, "push dword ptr [ebp - 0x514]"], [1866119235, 6, "push dword ptr [ebp - 0x510]"], [1866119241, 1, "push eax"], [1866119242, 1, "push ebx"], [1866119243, 3, "lea eax, [ebp - 0x50]"], [1866119246, 1, "push eax"], [1866119247, 5, "call 0x6f3b45b0"], [1866119252, 5, "jmp 0x6f3ab90c"], [1866119257, 2, "push 0"], [1866119259, 2, "push 0"], [1866119261, 1, "push eax"], [1866119262, 2, "push 0"], [1866119264, 3, "lea eax, [ebp - 0x50]"], [1866119267, 1, "push eax"], [1866119268, 5, "call 0x6f3b45b0"], [1866119273, 5, "jmp 0x6f3ab90c"], [1866119278, 7, "cmp dword ptr [ebp - 0x500], 0"], [1866119285, 2, "je 0x6f3ab892"], [1866119287, 6, "push dword ptr [ebp - 0x514]"], [1866119293, 6, "push dword ptr [ebp - 0x510]"], [1866119299, 1, "push eax"], [1866119300, 3, "lea eax, [ebp - 0x50]"], [1866119303, 1, "push eax"], [1866119304, 5, "call 0x6f3b45f0"], [1866119309, 5, "jmp 0x6f3ab90c"], [1866119314, 2, "push 0"], [1866119316, 2, "push 0"], [1866119318, 1, "push eax"], [1866119319, 3, "lea eax, [ebp - 0x50]"], [1866119322, 1, "push eax"], [1866119323, 5, "call 0x6f3b45f0"], [1866119328, 2, "jmp 0x6f3ab90c"], [1866119330, 7, "cmp dword ptr [ebp - 0x504], 0"], [1866119337, 2, "je 0x6f3ab8e5"], [1866119339, 7, "cmp dword ptr [ebp - 0x500], 0"], [1866119346, 6, "lea eax, [ebp - 0x2f0]"], [1866119352, 2, "je 0x6f3ab8d3"], [1866119354, 6, "push dword ptr [ebp - 0x514]"], [1866119360, 6, "push dword ptr [ebp - 0x510]"], [1866119366, 1, "push ebx"], [1866119367, 1, "push eax"], [1866119368, 3, "lea eax, [ebp - 0x50]"], [1866119371, 1, "push eax"], [1866119372, 5, "call 0x6f3aec60"], [1866119377, 2, "jmp 0x6f3ab90c"], [1866119379, 2, "push 0"], [1866119381, 2, "push 0"], [1866119383, 2, "push 0"], [1866119385, 1, "push eax"], [1866119386, 3, "lea eax, [ebp - 0x50]"], [1866119389, 1, "push eax"], [1866119390, 5, "call 0x6f3aec60"], [1866119395, 2, "jmp 0x6f3ab90c"], [1866119397, 7, "cmp dword ptr [ebp - 0x500], 0"], [1866119404, 3, "lea eax, [ebp - 0x50]"], [1866119407, 2, "je 0x6f3ab900"], [1866119409, 6, "push dword ptr [ebp - 0x514]"], [1866119415, 6, "push dword ptr [ebp - 0x510]"], [1866119421, 1, "push ebx"], [1866119422, 2, "jmp 0x6f3ab906"], [1866119424, 2, "push 0"], [1866119426, 2, "push 0"], [1866119428, 2, "push 0"], [1866119430, 1, "push eax"], [1866119431, 5, "call 0x6f3aeca0"], [1866119436, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866119442, 2, "push 1"], [1866119444, 5, "call 0x6f63ab40"], [1866119449, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866119455, 2, "mov ebx, eax"], [1866119457, 3, "mov dword ptr [ecx + 8], ebx"], [1866119460, 6, "mov ecx, dword ptr [ebp - 0x4f8]"], [1866119466, 5, "call 0x6f63ac50"], [1866119471, 6, "mov ecx, dword ptr [esi + 0x190]"], [1866119477, 3, "mov dword ptr [ecx + 0x10], eax"], [1866119480, 6, "mov edx, dword ptr [esi + 0x190]"], [1866119486, 6, "mov ecx, dword ptr [0x6fa4a678]"], [1866119492, 3, "mov dword ptr [edx + 0xc], ecx"], [1866119495, 6, "mov eax, dword ptr [esi + 0x190]"], [1866119501, 7, "mov dword ptr [eax + 0x14], 0x102100"], [1866119508, 6, "cmp ebx, dword ptr [0x6fa4a5d8]"], [1866119514, 6, "je 0x6f3ab9e6"], [1866119520, 2, "test edi, edi"], [1866119522, 2, "je 0x6f3ab969"], [1866119524, 3, "mov ecx, dword ptr [edi + 0x34]"], [1866119527, 2, "jmp 0x6f3ab96b"], [1866119529, 2, "xor ecx, ecx"], [1866119531, 1, "push edi"], [1866119532, 2, "mov edx, ebx"], [1866119534, 5, "call 0x6f358b10"], [1866119539, 2, "test edi, edi"], [1866119541, 2, "je 0x6f3ab97c"], [1866119543, 3, "mov ecx, dword ptr [edi + 0x34]"], [1866119546, 2, "jmp 0x6f3ab97e"], [1866119548, 2, "xor ecx, ecx"], [1866119550, 1, "push edi"], [1866119551, 2, "mov edx, ebx"], [1866119553, 5, "call 0x6f359d60"], [1866119558, 6, "mov ecx, dword ptr [ebp - 0x518]"], [1866119564, 6, "mov edi, dword ptr [esi + 0x15c]"], [1866119570, 2, "test ecx, ecx"], [1866119572, 2, "je 0x6f3ab9c5"], [1866119574, 2, "mov eax, dword ptr [ecx]"], [1866119576, 2, "push 0"], [1866119578, 6, "call dword ptr [eax + 0x370]"], [1866119584, 2, "test eax, eax"], [1866119586, 2, "jne 0x6f3ab9c5"], [1866119588, 6, "lea eax, [ebp - 0x4f4]"], [1866119594, 10, "mov dword ptr [ebp - 0x4f4], 0xff4040ff"], [1866119604, 1, "push eax"], [1866119605, 2, "mov ecx, edi"], [1866119607, 5, "call 0x6f0bfa30"], [1866119612, 2, "mov ecx, esi"], [1866119614, 5, "call 0x6f3b5810"], [1866119619, 2, "jmp 0x6f3ab9ed"], [1866119621, 6, "lea eax, [ebp - 0x530]"], [1866119627, 10, "mov dword ptr [ebp - 0x530], 0xffffffff"], [1866119637, 1, "push eax"], [1866119638, 2, "mov ecx, edi"], [1866119640, 5, "call 0x6f0bfa30"], [1866119645, 2, "mov ecx, esi"], [1866119647, 5, "call 0x6f3b5810"], [1866119652, 2, "jmp 0x6f3ab9ed"], [1866119654, 2, "mov ecx, esi"], [1866119656, 5, "call 0x6f3925a0"], [1866119661, 6, "push dword ptr [ebp - 0x538]"], [1866119667, 5, "mov ebx, 1"], [1866119672, 2, "xor edx, edx"], [1866119674, 2, "mov ecx, ebx"], [1866119676, 5, "call 0x6f34f3a0"], [1866119681, 2, "mov ecx, eax"], [1866119683, 5, "call 0x6f350bb0"], [1866119688, 2, "test eax, eax"], [1866119690, 2, "je 0x6f3aba10"], [1866119692, 2, "push 0x50"], [1866119694, 2, "jmp 0x6f3aba2e"], [1866119696, 7, "cmp dword ptr [ebp - 0x520], 0"], [1866119703, 2, "je 0x6f3aba2c"], [1866119705, 6, "mov eax, dword ptr [ebp - 0x4f8]"], [1866119711, 7, "test dword ptr [eax + 0x20], 0x200"], [1866119718, 2, "je 0x6f3aba2c"], [1866119720, 2, "push 0x50"], [1866119722, 2, "jmp 0x6f3aba2e"], [1866119724, 2, "push 0x40"], [1866119726, 2, "mov ecx, esi"], [1866119728, 5, "call 0x6f0bb8d0"], [1866119733, 7, "cmp dword ptr [ebp - 0x524], 0"], [1866119740, 6, "mov edi, dword ptr [ebp - 0x508]"], [1866119746, 2, "je 0x6f3aba51"], [1866119748, 7, "cmp dword ptr [edi + 0x140], 0"], [1866119755, 2, "je 0x6f3aba51"], [1866119757, 2, "mov eax, ebx"], [1866119759, 2, "jmp 0x6f3aba53"], [1866119761, 2, "xor eax, eax"], [1866119763, 1, "push eax"], [1866119764, 2, "mov ecx, esi"], [1866119766, 5, "call 0x6f0bb4e0"], [1866119771, 6, "mov eax, dword ptr [edi + 0x130]"], [1866119777, 6, "mov edx, dword ptr [ebp - 0x4fc]"], [1866119783, 6, "mov ecx, dword ptr [ebp - 0x540]"], [1866119789, 7, "mov dword ptr [ebp - 4], 0xffffffff"], [1866119796, 3, "mov dword ptr [edx + eax], ecx"], [1866119799, 6, "mov ecx, dword ptr [ebp - 0x518]"], [1866119805, 2, "test ecx, ecx"], [1866119807, 2, "je 0x6f3aba8a"], [1866119809, 3, "dec dword ptr [ecx + 4]"], [1866119812, 2, "jne 0x6f3aba8a"], [1866119814, 2, "mov eax, dword ptr [ecx]"], [1866119816, 2, "call dword ptr [eax]"], [1866119818, 6, "mov edx, dword ptr [ebp - 0x50c]"], [1866119824, 1, "inc edx"], [1866119825, 6, "mov dword ptr [ebp - 0x50c], edx"], [1866119831, 6, "cmp edx, dword ptr [ebp - 0x544]"], [1866119837, 6, "jb 0x6f3ab360"], [1866119843, 6, "mov esi, dword ptr [ebp - 0x51c]"], [1866119849, 7, "cmp dword ptr [ebp - 0x528], 0"], [1866119856, 2, "je 0x6f3abaf1"], [1866119858, 2, "test esi, esi"], [1866119860, 2, "jne 0x6f3abaf1"], [1866119862, 2, "xor edx, edx"], [1866119864, 2, "mov ecx, ebx"], [1866119866, 5, "call 0x6f34f3a0"], [1866119871, 6, "mov eax, dword ptr [eax + 0x3bc]"], [1866119877, 7, "cmp dword ptr [eax + 0x1ac], 9"], [1866119884, 2, "jne 0x6f3abaf1"], [1866119886, 2, "xor edx, edx"], [1866119888, 2, "mov ecx, ebx"], [1866119890, 5, "call 0x6f34f3a0"], [1866119895, 2, "mov ecx, eax"], [1866119897, 5, "call 0x6f356e50"], [1866119902, 2, "jmp 0x6f3abaf1"], [1866119904, 2, "mov ecx, edi"], [1866119906, 2, "mov eax, dword ptr [edi]"], [1866119908, 10, "mov dword ptr [edi + 0x90], 0"], [1866119918, 3, "call dword ptr [eax + 0x64]"], [1866119921, 3, "mov ecx, dword ptr [ebp - 0xc]"], [1866119924, 7, "mov dword ptr fs:[0], ecx"], [1866119931, 1, "pop ecx"], [1866119932, 1, "pop edi"], [1866119933, 1, "pop esi"], [1866119934, 1, "pop ebx"], [1866119935, 3, "mov ecx, dword ptr [ebp - 0x10]"], [1866119938, 2, "xor ecx, ebp"], [1866119940, 5, "call 0x6f771125"], [1866119945, 2, "mov esp, ebp"], [1866119947, 1, "pop ebp"], [1866119948, 1, "ret"], [1866119949, 3, "lea ecx, [ecx]"], [1866119952, 1, "dec esi"], [1866119953, 2, "mov dh, 0x3a"], [1866119955, 1, "outsd dx, dword ptr [esi]"], [1866119956, 1, "push ebp"], [1866119957, 2, "mov dh, 0x3a"], [1866119959, 1, "outsd dx, dword ptr [esi]"], [1866119960, 1, "pop esp"], [1866119961, 2, "mov dh, 0x3a"], [1866119963, 1, "outsd dx, dword ptr [esi]"], [1866119964, 6, "arpl word ptr [esi - 0x499590c6], si"], [1866119970, 3, "cmp ch, byte ptr [edi + 0x71]"], [1866119973, 2, "mov dh, 0x3a"], [1866119975, 1, "outsd dx, dword ptr [esi]"], [1866119976, 1, "int3"], [1866119977, 1, "int3"], [1866119978, 1, "int3"], [1866119979, 1, "int3"], [1866119980, 1, "int3"], [1866119981, 1, "int3"], [1866119982, 1, "int3"], [1866119983, 1, "int3"], [1866119984, 6, "mov ecx, dword ptr [ecx + 0x178]"], [1866119990, 2, "mov eax, dword ptr [ecx]"], [1866119992, 6, "jmp dword ptr [eax + 0x12c]"]]}, "stations": {"wrapper": {"getter_call": [1865779037, "call 0x6f34f3a0"], "disp_call": [1865779053, "call 0x6f34dcb0"]}, "disp": {"lookup_call": [1865735362, "call 0x6f398780"], "setwrap_call": [1865735376, "call 0x6f3b1060"], "find_call": [1865735398, "call 0x6f398950"], "setter_call": [1865735412, "call 0x6f3b1090"]}, "lookup": {"base_lea": [1866041220, "mov eax, dword ptr [ecx + 0x154]"], "gate_94": [1866041257, "cmp dword ptr [eax + 0x94], 0"], "ab_ptr": [1866041266, "mov esi, dword ptr [eax + 0x190]"], "key0_cmp": [1866041275, "cmp dword ptr [esi + 4], ebx"], "key1_cmp": [1866041283, "cmp dword ptr [esi + 8], ebx"], "slot_bound": [1866041292, "cmp ecx, 3"], "grp_bound": [1866041300, "cmp edi, 0x10"]}, "setwrap": {"ab_ld": [1866141798, "mov ecx, dword ptr [esi + 0x190]"], "setter_call": [1866141811, "call 0x6f3b1090"], "refresh_call": [1866141818, "call 0x6f3ac790"]}, "setter": {"write": [1866141846, "mov dword ptr [ecx + 0x5ac], eax"]}, "setter_t1": {"write": [1866141782, "mov dword ptr [ecx + 0x5ac], eax"]}, "setter_t0": {"write": [1866141734, "mov dword ptr [ecx + 0x1ac], eax"]}, "getter": {"rec_ld": [1866042768, "mov eax, dword ptr [ecx + 0x190]"], "hk_ld": [1866042774, "mov eax, dword ptr [eax + 0x5ac]"]}, "refresh": {"gate_190": [1866123155, "cmp dword ptr [esi + 0x190], 0"], "gate_188": [1866123168, "mov eax, dword ptr [esi + 0x188]"], "tooltip_call": [1866123188, "call 0x6f399720"], "load_call": [1866123249, "call 0x6f3aea90"]}, "loader": {"write_5ac": [1866119195, "mov dword ptr [eax + 0x5ac], ecx"], "prefs_call": [1866118517, "call 0x6f023e00"], "keystr_call": [1866118176, "call 0x6f324ad0"], "reset_call": [1866117793, "call 0x6f3a7960"]}}, "c_6f34dcb0": {"0x6f358750": [1865779053]}, "n_6f34dcb0": 1, "c_6f3b1060": {"0x6f34dcb0": [1865735376]}, "n_6f3b1060": 1, "c_6f398780": {"0x6f34db80": [1865735058], "0x6f34dbf0": [1865735170, 1865735286], "0x6f34dcb0": [1865735362], "0x6f34dd00": [1865735443], "0x6f34dd80": [1865735570], "0x6f34ddf0": [1865735682], "0x6f34de60": [1865735794], "0x6f34ded0": [1865735906], "0x6f355b80": [1865767865], "0x6f355be0": [1865767971], "0x6f3987f0": [1866041340], "0x6f3acc20": [1866124332]}, "n_6f398780": 13, "c_6f3ac790": {"0x6f38cb70": [1865993165], "0x6f3aec60": [1866132622], "0x6f3aeca0": [1866132683], "0x6f3b1050": [1866141818], "0x6f3b45b0": [1866155486], "0x6f3b45f0": [1866155547], "0x6f3b4750": [1866155898]}, "n_6f3ac790": 7, "c_6f358750": {"0x6f41262d": [1866540683], "0x6f4152f1": [1866552116], "0x6f415470": [1866552559], "0x6f4156c0": [1866553205], "0x6f415850": [1866553597], "0x6f4159b0": [1866554361], "0x6f415c20": [1866554933], "0x6f415ef0": [1866555236, 1866555261], "0x6f415f90": [1866555364], "0x6f415ff0": [1866555545], "0x6f4162d0": [1866556251], "0x6f4164ee": [1866556772], "0x6f41666b": [1866557122, 1866557381], "0x6f416860": [1866557754], "0x6f4169e0": [1866558093], "0x6f416b30": [1866558413], "0x6f416c90": [1866558814, 1866559378], "0x6f417130": [1866560353], "0x6f4177c0": [1866561569], "0x6f47f2ef": [1866986293], "0x6f4d0ae0": [1867320253], "0x6f506fc0": [1867542817], "0x6f507154": [1867542951], "0x6f50d3f0": [1867568398], "0x6f50d64c": [1867568817], "0x6f54b920": [1867823519], "0x6f54b9b0": [1867823744], "0x6f590490": [1868105139], "0x6f590711": [1868105652], "0x6f5e1a9f": [1868438245], "0x6f62cd50": [1868746484], "0x6f62cf10": [1868746701]}, "n_6f358750": 35, "c_6f3b1090": {"0x6f34dcb0": [1865735412], "0x6f3b1050": [1866141811]}, "n_6f3b1090": 2, "c_6f3b1050": {}, "n_6f3b1050": 0, "c_6f3b1020": {}, "n_6f3b1020": 0, "c_6f398d90": {}, "n_6f398d90": 0, "band_hist_wrapper": {"0x6f412": 1, "0x6f415": 9, "0x6f416": 7, "0x6f417": 2, "0x6f47f": 1, "0x6f4d0": 1, "0x6f506": 1, "0x6f507": 1, "0x6f50d": 2, "0x6f54b": 2, "0x6f590": 2, "0x6f5e1": 1, "0x6f62c": 2}, "summary_sha256": "ebeb984167cb392fc142ef6ca20b500085914d8addc05230a3d8d5e476200e86"}""")

values = build_values()

check("S0 dll sha256", dll_sha == PIN["dll_sha"])

BODIES2 = [("wrapper", 0x6F358750), ("disp", 0x6F34DCB0), ("lookup", 0x6F398780),
           ("setwrap", 0x6F3B1060), ("setter", 0x6F3B1090), ("setter_t1", 0x6F3B1050),
           ("setter_t0", 0x6F3B1020), ("getter", 0x6F398D90), ("refresh", 0x6F3AC790),
           ("loader", 0x6F3AB180)]
bodies_cache = {}
for key, va in BODIES2:
    b = body_facts(va)
    bodies_cache[key] = b
    p = PIN["b_" + key]
    check(f"S1 {key} extent", (b["start"], b["end"], b["bytes"], b["n"]) == (p["start"], p["end"], p["bytes"], p["n"]))
    check(f"S1 {key} sha", b["sha"] == p["sha"])
    check(f"S1 {key} boundary", b["note"] == p["note"])
    check(f"S1 {key} SEQ all", b["seq"] == p["seq"])

STATIONS = json.loads(r"""{"wrapper": {"getter_call": [1865779037, "call 0x6f34f3a0"], "disp_call": [1865779053, "call 0x6f34dcb0"]}, "disp": {"lookup_call": [1865735362, "call 0x6f398780"], "setwrap_call": [1865735376, "call 0x6f3b1060"], "find_call": [1865735398, "call 0x6f398950"], "setter_call": [1865735412, "call 0x6f3b1090"]}, "lookup": {"base_lea": [1866041220, "mov eax, dword ptr [ecx + 0x154]"], "gate_94": [1866041257, "cmp dword ptr [eax + 0x94], 0"], "ab_ptr": [1866041266, "mov esi, dword ptr [eax + 0x190]"], "key0_cmp": [1866041275, "cmp dword ptr [esi + 4], ebx"], "key1_cmp": [1866041283, "cmp dword ptr [esi + 8], ebx"], "slot_bound": [1866041292, "cmp ecx, 3"], "grp_bound": [1866041300, "cmp edi, 0x10"]}, "setwrap": {"ab_ld": [1866141798, "mov ecx, dword ptr [esi + 0x190]"], "setter_call": [1866141811, "call 0x6f3b1090"], "refresh_call": [1866141818, "call 0x6f3ac790"]}, "setter": {"write": [1866141846, "mov dword ptr [ecx + 0x5ac], eax"]}, "setter_t1": {"write": [1866141782, "mov dword ptr [ecx + 0x5ac], eax"]}, "setter_t0": {"write": [1866141734, "mov dword ptr [ecx + 0x1ac], eax"]}, "getter": {"rec_ld": [1866042768, "mov eax, dword ptr [ecx + 0x190]"], "hk_ld": [1866042774, "mov eax, dword ptr [eax + 0x5ac]"]}, "refresh": {"gate_190": [1866123155, "cmp dword ptr [esi + 0x190], 0"], "gate_188": [1866123168, "mov eax, dword ptr [esi + 0x188]"], "tooltip_call": [1866123188, "call 0x6f399720"], "load_call": [1866123249, "call 0x6f3aea90"]}, "loader": {"write_5ac": [1866119195, "mov dword ptr [eax + 0x5ac], ecx"], "prefs_call": [1866118517, "call 0x6f023e00"], "keystr_call": [1866118176, "call 0x6f324ad0"], "reset_call": [1866117793, "call 0x6f3a7960"]}}""")
for grp, table in STATIONS.items():
    for name, (addr, want) in table.items():
        got = None
        for a, s, t in bodies_cache[grp]["seq"]:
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
    return {("0x%x" % ho if ho else "None"): sorted(st) for ho, st in hosts.items()}, len(hits)


for tgt in (0x6F34DCB0, 0x6F3B1060, 0x6F398780, 0x6F3AC790, 0x6F358750, 0x6F3B1090, 0x6F3B1050, 0x6F3B1020, 0x6F398D90):
    c, n = census(tgt)
    check(f"S3 census {tgt:#x}", c == PIN["c_%x" % tgt])
    check(f"S3 census n {tgt:#x}", n == PIN["n_%x" % tgt])

hosts35, _ = census(0x6F358750)
hist = {}
for ho in hosts35:
    if ho == "None":
        continue
    band = int(ho, 16) >> 12
    hist[band] = hist.get(band, 0) + 1
hist_s = " ".join(f"{hex(k)}:{n}" for k, n in sorted(hist.items()))
check("S4 wrapper band histogram", hist_s == values["hist"] and values["hist"] != "")

summary_text = "\n".join(json.loads(r"""["{tag} G0 identity＝Game.dll sha256 {sha16}…{sha4}（动前实跑一致）＝R603 节沿留①兑现＝+0x5ac 热键域装载写方（注册域窗·battle 台账 R605）＋R603 勘正（初扫误零→真 16 站）", "wrapper358750＝[0x{wrapper_start:x},0x{wrapper_end:x}) {wrapper_bytes}B/{wrapper_n} sha {wrapper_sha} boundary={wrapper_note}", "disp34dcb0＝[0x{disp_start:x},0x{disp_end:x}) {disp_bytes}B/{disp_n} sha {disp_sha} boundary={disp_note}", "lookup398780＝[0x{lookup_start:x},0x{lookup_end:x}) {lookup_bytes}B/{lookup_n} sha {lookup_sha} boundary={lookup_note}", "setwrap3b1060＝[0x{setwrap_start:x},0x{setwrap_end:x}) {setwrap_bytes}B/{setwrap_n} sha {setwrap_sha} boundary={setwrap_note}", "setter3b1090＝[{setter_start:x},{setter_end:x}) {setter_bytes}B/{setter_n} boundary={setter_note}", "setter_twin1050＝[{setter_t1_start:x},{setter_t1_end:x}) {setter_t1_bytes}B/{setter_t1_n} boundary={setter_t1_note}（E8=0·dword 0＝零静态引用）", "setter_twin1020＝[{setter_t0_start:x},{setter_t0_end:x}) {setter_t0_bytes}B/{setter_t0_n} boundary={setter_t0_note}（写 [ecx+0x1ac]·E8=0 零引用）", "getter398d90＝[{getter_start:x},{getter_end:x}) {getter_bytes}B/{getter_n} boundary={getter_note}（E8=0 零直调）", "refresh3ac790＝[0x{refresh_start:x},0x{refresh_end:x}) {refresh_bytes}B/{refresh_n} sha {refresh_sha} boundary={refresh_note}", "loader3ab180＝[0x{loader_start:x},0x{loader_end:x}) {loader_bytes}B/{loader_n} sha {loader_sha} boundary={loader_note}", "", "== G1 设键装载链＝能力构造期→CGameUI 门→分派双臂→setter→tooltip 刷新 ==", "①入口 wrapper FUN_6f358750（fastcall ecx=arg1/edx=arg2/[esp+4]=arg3）＝CGameUI getter FUN_6f34f3a0(1,0)→非零→push {{arg1,arg2,arg3}}→call FUN_6f34dcb0＝**caller E8 恰 35 宿主全落能力类构造带**（0x6f41 大簇＋{{0x6f412,0x6f415,0x6f416,0x6f417,0x6f47f,0x6f4d0,0x6f506,0x6f507,0x6f50d,0x6f54b,0x6f590,0x6f5e1,0x6f62c}} 带＝92 类 ctor 域谱·带直方图 {hist}）＝**能力类构造期注册热键装载链**", "②分派体 FUN_6f34dcb0(CGameUI; a1,a2,v) ret 0xc＝双臂：臂1 FUN_6f398780(bar,[ecx+0x3c8]; a1,a2) 命中→FUN_6f3b1060(rec,v)；臂2 FUN_6f398950 FindButton(bar; a1,a2) 命中→FUN_6f3b1090(rec,v)＝同键对两查读路（线性 12 槽 vs Hash8）", "③FUN_6f398780＝12 卡槽按键值对查读 own-body 105B/42＝[bar+0x154]+8 基址→4 组×3 槽 stride 0x10（同 FUN_6f39c5b0 扫读形）→门槛 [rec+0x94]≠0→**esi=[rec+0x190]→比对 [ability+4]==a1 ∧ [ability+8]==a2**（e0310 FindButton {{a0,orderId}} 8 字节键对的线性查读孪生）→命中返 rec＝caller E8 恰 13＝{{命令栏键域家族 0x6f34db80/dbf0×2/dcb0/dd00/dd80/ddf0/de60/ded0＋0x6f355b80/0x6f355be0＋0x6f3987f0＋0x6f3acc20}}＝", "④FUN_6f3b1060(rec,v) own-body 36B/14＝[rec+0x190]→ability 非零→FUN_6f3b1090(ability,v)＝写 [ability+0x5ac]=v→FUN_6f3ac790(rec) tooltip 刷新＝**ability 主热键写路**；FUN_6f3b1090 thunk＝mov [ecx+0x5ac],[ebp+8] ret 4＝caller 恰 2 {{0x6f34dcf4∈分派体臂2/0x6f3b1073∈FUN_6f3b1060}}＝臂2 直写 [rec+0x5ac]=v（record 自有域·与 ability 主域两存并存如实）＝FUN_6f3b1050/0x6f3b1020 孪生 thunk（+0x5ac/+0x1ac 变体）E8=0·全镜像 dword 0＝零静态引用（运行期 vt 槽候选＝沿留声明·R594 判零谱式）＝", "⑤FUN_6f3ac790 tooltip 刷新体 266B/82＝[rec+0x190]≠0∧[rec+0x188]≠0 门→[rec+0x188]==1→FUN_6f399720（CToolTipWar3 getter·L158 既档 join）→ability [ecx+0x28]∈{{0,1}} 分支→push {{rec+0x2c/0x8c,[rec+0x594],[rec+0x58c],[rec+0x590],[rec+0x598]}}→FUN_6f3aea90 提示装载＝设键后热键显示刷新＝", "⑥getter FUN_6f398d90＝[ecx+0x190]→[eax+0x5ac] ret＝record 热键 getter（与查读体同字段路·E8=0 零直调＝vt 槽候选）＝", "⑦loader FUN_6f3ab180 own-body＝2494B/695（extent/sha 钉·逐句沿留）＝能力数据应用大体（callee 域锚 FUN_6f023e00 CPreferencesWar3 懒初始化 E-0005 join＋FUN_6f324ad0 键串族 EV2-B4 图标链 join＋FUN_6f3a7960 热键清位体）＝**+0x5ac 初始写站 0x6f3ab81b `mov [eax+0x5ac],ecx`**（0x6f3ab363/0x6f3ab96e＝中体伪宿主标签·真宿主本体贴定谳＝census1 伪宿主族同谱勘正）＝", "", "== G2 R603 勘正＝+0x5ac 写方普查真值 16 站（初扫误零）==", "⑧普查＝89 disp32/SIB＋C7 imm 两形全 .text 恰 16 站＝C7×10＋89×6＝值写 4（FUN_6f3b1020 写 [ecx+0x1ac]／FUN_6f3b1050/0x6f3b1090 写 [ecx+0x5ac]／0x6f3ab81b∈FUN_6f3ab180）＋清零 9（{{0x6f104093/0x6f3407df/0x6f35f438/0x6f3807b3/0x6f382554/0x6f38f410(-1)/0x6f3a7ba0(-1)/0x6f6838cd/0x6f684a51}}＝析构/复位域）＋跨类噪声 3（0x6f3955a4＝e0325 EscMenu 模式帧槽域既档 join·0x6f34775f∈FUN_6f347665＝[esi+0x5a4..+0x5b8] 结构拷贝带·0x6f35f783∈0x6f35f691＝0x80 旗结构域）＝**R603 ⑦『恰 0 站＝零静态直写』系检查侧误读（recon11 输出截断）＝本节勘正；R603 摘要 ⑩ 行『恰 16 站＝零静态直写站』自相矛盾叙事同节勘正重锁（R581-9 先例）**＝", "", "== G3 对账注记（R603 与 e0328 既档重叠）==", "⑨R603 节换算体 callee 族与 e0328 增补五十三（R578 CINEGATE-EV7）本体专有 callee 四件＋16 小体 own-body、增补五十四（R581 CINEGATE-EV8）FUN_6f379b40 543 条/FUN_6f3752c0 真界三分/0xd0142=GetIssuedOrderId 哨兵既档重叠＝R603 窗查库按面关键词（换算/热键）漏交叉地址 grep＝本节登记既档 join·原节文本不回改（沿留②五臂体逐支与 R581① 同面并案·其已给 FUN_6f375ea0 373B extent）＝", "", "== 语义归判（业务名不发明）==", "⑩归判＝R603①「+0x5ac 热键域装载写方」就此闭合至体级＝**装载＝双路写（ability 主域 [ability+0x5ac] 经 FUN_6f3b1060 包裹＋record 自有 [rec+0x5ac] 经分派体臂2 直写）＋初始应用体 FUN_6f3ab180（+0x5ac 站 0x6f3ab81b·逐句沿留）＋35 宿主构造带装载谱＋tooltip 刷新闭环**＝值语义（a1/a2/v 与热键字符/订单键对映射）沿留不发明＝落档不落码"]""")).format(**values) + "\n"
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
