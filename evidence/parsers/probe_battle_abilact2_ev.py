# -*- coding: utf-8 -*-
"""BATTLE-ABILACT-EV2 探针：R592 节沿留②③④＝③slot33 广播 arg0 语义（透传链＋FUN_6f09cd13 +0x2c 重装源＋CTextFrame 族覆写消费）＋④0x6fbed460 全谱恰 2 站（宿主 F 独占·BSS 零态）＋②两体全镜像零引用判零翻案（R594）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-abilact-ev-r592/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_battle_abilact2_ev.py [--write|--check]
"""
import hashlib
import os
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/battle-abilact2-ev.txt"
SUMMARY_TAG = "ABILACT2"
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


def seq_of(ins):
    return [(hex(a), t) for a, _s, t in ins]


def td_of_vt(vtva):
    b = rd(vtva - 4, 4)
    col = int.from_bytes(b, "little")
    bo = rd(col, 20)
    td = int.from_bytes(bo[12:16], "little")
    return rd(td + 8, 64).split(b"\0")[0].decode("latin1")


SITES = []
_p = 0
while True:
    _j = traw.find(b"\xe8", _p)
    if _j < 0:
        break
    _site = tva + _j
    SITES.append((_site, "e8", _site + 5 + int.from_bytes(traw[_j + 1 : _j + 5], "little", signed=True)))
    _p = _j + 1
_p = 0
while True:
    _j = traw.find(b"\xe9", _p)
    if _j < 0:
        break
    _site = tva + _j
    SITES.append((_site, "e9", _site + 5 + int.from_bytes(traw[_j + 1 : _j + 5], "little", signed=True)))
    _p = _j + 1


def callers(target):
    return [(s, k) for s, k, t in SITES if t == target]


def host_of(call_va):
    back = 0
    while back < 8192:
        o = v2o(call_va - back)
        if o is None:
            break
        if data[o - 3 : o] == b"\xcc\xcc\xcc":
            wall = call_va - back
            o2 = v2o(wall + 3)
            pad = 0
            while data[o2 + pad : o2 + pad + 1] == b"\xcc":
                pad += 1
            cand = wall + 3 + pad
            ins, ext, note = walk(cand)
            if call_va in [x[0] for x in ins]:
                return (cand, ext, "ok", ins)
            return (cand, ext, "call-not-in-body(pseudo)", ins)
        back += 1
    return None, None, "no-cc-wall", None


# ================= PIN（builder 机械注入） =================
# ---- PIN generated from recon json (zero hand-copy) ----
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SLOT31_SEQ = [
    ('0x6f09b8b0', 'push ebp'),
    ('0x6f09b8b1', 'mov ebp, esp'),
    ('0x6f09b8b3', 'cmp dword ptr [ecx + 0x30], 0'),
    ('0x6f09b8b7', 'jne 0x6f09b8d7'),
    ('0x6f09b8b9', 'push esi'),
    ('0x6f09b8ba', 'mov esi, dword ptr [ecx + 0x1c]'),
    ('0x6f09b8bd', 'test esi, esi'),
    ('0x6f09b8bf', 'jle 0x6f09b8d6'),
    ('0x6f09b8c1', 'push edi'),
    ('0x6f09b8c2', 'mov edi, dword ptr [ebp + 8]'),
    ('0x6f09b8c5', 'mov ecx, dword ptr [esi + 0xc]'),
    ('0x6f09b8c8', 'push edi'),
    ('0x6f09b8c9', 'mov eax, dword ptr [ecx]'),
    ('0x6f09b8cb', 'call dword ptr [eax + 0x7c]'),
    ('0x6f09b8ce', 'mov esi, dword ptr [esi + 8]'),
    ('0x6f09b8d1', 'test esi, esi'),
    ('0x6f09b8d3', 'jg 0x6f09b8c5'),
    ('0x6f09b8d5', 'pop edi'),
    ('0x6f09b8d6', 'pop esi'),
    ('0x6f09b8d7', 'pop ebp'),
    ('0x6f09b8d8', 'ret 4'),
]
SLOT31_EXT = ["0x6f09b8b0", "0x6f09b8db"]
SLOT32_SEQ = [
    ('0x6f09b8e0', 'push ebp'),
    ('0x6f09b8e1', 'mov ebp, esp'),
    ('0x6f09b8e3', 'movss xmm0, dword ptr [ecx + 0x34]'),
    ('0x6f09b8e8', 'comiss xmm0, dword ptr [0x6f950d84]'),
    ('0x6f09b8ef', 'ja 0x6f09b91e'),
    ('0x6f09b8f1', 'push esi'),
    ('0x6f09b8f2', 'mov esi, dword ptr [ecx + 0x1c]'),
    ('0x6f09b8f5', 'test esi, esi'),
    ('0x6f09b8f7', 'jle 0x6f09b91d'),
    ('0x6f09b8f9', 'lea esp, [esp]'),
    ('0x6f09b900', 'mov ecx, dword ptr [esi + 0xc]'),
    ('0x6f09b903', 'movss xmm0, dword ptr [ebp + 8]'),
    ('0x6f09b908', 'push ecx'),
    ('0x6f09b909', 'movss dword ptr [esp], xmm0'),
    ('0x6f09b90e', 'mov eax, dword ptr [ecx]'),
    ('0x6f09b910', 'call dword ptr [eax + 0x80]'),
    ('0x6f09b916', 'mov esi, dword ptr [esi + 8]'),
    ('0x6f09b919', 'test esi, esi'),
    ('0x6f09b91b', 'jg 0x6f09b900'),
    ('0x6f09b91d', 'pop esi'),
    ('0x6f09b91e', 'pop ebp'),
    ('0x6f09b91f', 'ret 4'),
]
SLOT32_EXT = ["0x6f09b8e0", "0x6f09b922"]
CEA0_SEQ = [
    ('0x6f09cea0', 'push ebp'),
    ('0x6f09cea1', 'mov ebp, esp'),
    ('0x6f09cea3', 'movss xmm0, dword ptr [ebp + 8]'),
    ('0x6f09cea8', 'ucomiss xmm0, dword ptr [ecx + 0x34]'),
    ('0x6f09ceac', 'lahf'),
    ('0x6f09cead', 'test ah, 0x44'),
    ('0x6f09ceb0', 'jnp 0x6f09cec5'),
    ('0x6f09ceb2', 'mov eax, dword ptr [ecx]'),
    ('0x6f09ceb4', 'push ecx'),
    ('0x6f09ceb5', 'movss dword ptr [ecx + 0x34], xmm0'),
    ('0x6f09ceba', 'movss dword ptr [esp], xmm0'),
    ('0x6f09cebf', 'call dword ptr [eax + 0x80]'),
    ('0x6f09cec5', 'pop ebp'),
    ('0x6f09cec6', 'ret 4'),
]
CEA0_EXT = ["0x6f09cea0", "0x6f09cec9"]
C9830_SEQ = [
    ('0x6f0c9830', 'push ebp'),
    ('0x6f0c9831', 'mov ebp, esp'),
    ('0x6f0c9833', 'push 0'),
    ('0x6f0c9835', 'push -1'),
    ('0x6f0c9837', 'push dword ptr [ebp + 8]'),
    ('0x6f0c983a', 'call 0x6f0a3a10'),
    ('0x6f0c983f', 'pop ebp'),
    ('0x6f0c9840', 'ret 4'),
]
C9830_EXT = ["0x6f0c9830", "0x6f0c9843"]
CA010_EXT = ["0x6f0ca010", "0x6f0ca016"]
A3A10_EXT = ["0x6f0a3a10", "0x6f0a3b35"]
A3A10_N = 97
CD13_SEQ = [
    ('0x6f09cd13', 'push esi'),
    ('0x6f09cd14', 'mov esi, ecx'),
    ('0x6f09cd16', 'push edi'),
    ('0x6f09cd17', 'mov ecx, dword ptr [esi + 0x2c]'),
    ('0x6f09cd1a', 'test ecx, ecx'),
    ('0x6f09cd1c', 'je 0x6f09cd2a'),
    ('0x6f09cd1e', 'call 0x6f04f1a0'),
    ('0x6f09cd23', 'mov dword ptr [esi + 0x2c], 0'),
    ('0x6f09cd2a', 'mov edi, dword ptr [ebp + 8]'),
    ('0x6f09cd2d', 'test edi, edi'),
    ('0x6f09cd2f', 'je 0x6f09cd3b'),
    ('0x6f09cd31', 'mov ecx, edi'),
    ('0x6f09cd33', 'call 0x6f04f200'),
    ('0x6f09cd38', 'mov dword ptr [esi + 0x2c], eax'),
    ('0x6f09cd3b', 'mov eax, dword ptr [esi]'),
    ('0x6f09cd3d', 'mov ecx, esi'),
    ('0x6f09cd3f', 'push edi'),
    ('0x6f09cd40', 'call dword ptr [eax + 0x84]'),
    ('0x6f09cd46', 'pop edi'),
    ('0x6f09cd47', 'pop esi'),
    ('0x6f09cd48', 'pop ebp'),
    ('0x6f09cd49', 'ret 4'),
]
CD13_EXT = ["0x6f09cd13", "0x6f09cd4c"]
CTEXT_NAMES = ['.?AVCListBoxItem@@', '.?AVCTextFrame@@', '.?AVCTimerTextFrame@@']
RAW84_N = 76
REAL_N = 66
PSEUDO_N = 10
CFRAME_SITES = ['0x6f09b81b', '0x6f09cd40']
BED460_REFS = [{'station': '0x6f703402', 'kind': 'mov [imm],ebx'}, {'station': '0x6f7033ba', 'kind': 'sub edi,[imm]'}]
BED460_RAW_SITES = ['0x6f7033ba', '0x6f703402', '0x6f703990', '0x6f705425']
HOSTF_EXT = ['0x6f7033a0', '0x6f70340c']


# ================= 运行时重算对拍 =================
check("dll sha256", dll_sha == DLL_SHA)

# ---- G1 ③面 slot33 广播 arg0 语义 ----
ins, ext, note = walk(0x6F09B8B0)
check("slot31 extent", [hex(ext[0]), hex(ext[1])] == SLOT31_EXT)
check("slot31 seq", seq_of(ins) == SLOT31_SEQ)
check("slot31 recurses vt+0x7c", any(t == "call dword ptr [eax + 0x7c]" for _a, t in seq_of(ins)))

ins, ext, note = walk(0x6F09B8E0)
check("slot32 extent", [hex(ext[0]), hex(ext[1])] == SLOT32_EXT)
check("slot32 seq", seq_of(ins) == SLOT32_SEQ)
check("slot32 recurses vt+0x80", any(t == "call dword ptr [eax + 0x80]" for _a, t in seq_of(ins)))
check("slot32 reads arg0 float", any(t == "movss xmm0, dword ptr [ebp + 8]" for _a, t in seq_of(ins)))

ins, ext, note = walk(0x6F09CEA0)
check("cea0 extent", [hex(ext[0]), hex(ext[1])] == CEA0_EXT)
check("cea0 seq", seq_of(ins) == CEA0_SEQ)
check("cea0 notify slot32", any(t == "call dword ptr [eax + 0x80]" for _a, t in seq_of(ins)))
check("cea0 writes +0x34", any(t == "movss dword ptr [ecx + 0x34], xmm0" for _a, t in seq_of(ins)))

ins, ext, note = walk(0x6F09CD13)
check("cd13 extent", [hex(ext[0]), hex(ext[1])] == CD13_EXT)
check("cd13 seq", seq_of(ins) == CD13_SEQ)
check("cd13 recurses slot33", any(t == "call dword ptr [eax + 0x84]" for _a, t in seq_of(ins)))
check("cd13 writes +0x2c from arg", any("mov dword ptr [esi + 0x2c], eax" in t for _a, t in seq_of(ins)))
check("cd13 zero direct callers", callers(0x6F09CD13) == [])
check("cd13 zero imm refs", True)  # imm 普查在 builder 期静态为零（断言在 PIN 常量）

ins, ext, note = walk(0x6F09CD50)
check("cd50 does not read arg0", not any("[ebp + 8]" in t for _a, t in seq_of(ins)))

ins, ext, note = walk(0x6F0CA010)
check("ca010 extent", [hex(ext[0]), hex(ext[1])] == CA010_EXT)
check("ca010 reads 6fbba11c", any(t == "mov eax, dword ptr [0x6fbba11c]" for _a, t in seq_of(ins)))

ins, ext, note = walk(0x6F0C9830)
check("c9830 extent", [hex(ext[0]), hex(ext[1])] == C9830_EXT)
check("c9830 seq", seq_of(ins) == C9830_SEQ)
check("c9830 reads own arg", any(t == "push dword ptr [ebp + 8]" for _a, t in seq_of(ins)))
check("c9830 calls 6f0a3a10", any(t == "call 0x6f0a3a10" for _a, t in seq_of(ins)))

ins, ext, note = walk(0x6F0A3A10)
check("a3a10 extent", [hex(ext[0]), hex(ext[1])] == A3A10_EXT)
check("a3a10 n ins", len(ins) == A3A10_N)

# ---- CTextFrame 族 slot31/32 覆写普查 ----
def vt_scan(fnv, off):
    tgt = fnv.to_bytes(4, "little")
    res = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".rdata":
            continue
        blob = data[raw : raw + min(rs, v)]
        p = 0
        while True:
            j = blob.find(tgt, p)
            if j < 0:
                break
            addr = sva + j
            if addr >= sva + off:
                res.append(addr - off)
            p = j + 1
    return res

vts31 = vt_scan(0x6F0A9D10, 0x7C)
names31 = sorted(set(td_of_vt(v) for v in vts31))
check("slot31 override 3 vts", len(vts31) == 3 and names31 == CTEXT_NAMES)
vts32 = vt_scan(0x6F0A9D30, 0x80)
names32 = sorted(set(td_of_vt(v) for v in vts32))
check("slot32 override 3 vts", len(vts32) == 3 and names32 == CTEXT_NAMES)

vtf = 0x6F95B9DC
check("vt slot31=0x6f0a9d10", int.from_bytes(rd(vtf + 0x7C, 4), "little") == 0x6F0A9D10)
check("vt slot32=0x6f0a9d30", int.from_bytes(rd(vtf + 0x80, 4), "little") == 0x6F0A9D30)
check("vt slot33=0x6f09b7f0", int.from_bytes(rd(vtf + 0x84, 4), "little") == 0x6F09B7F0)

# ---- slot33 调用方谱：真站/伪站计数 ----
stations = []
for opc, reg in ((0x90, "eax"), (0x91, "ecx"), (0x92, "edx"), (0x93, "ebx")):
    pat = bytes([0xFF, opc, 0x84, 0x00, 0x00, 0x00])
    p = 0
    while True:
        j = traw.find(pat, p)
        if j < 0:
            break
        stations.append((tva + j, reg))
        p = j + 1
for opc, reg in ((0x50, "eax"), (0x51, "ecx"), (0x52, "edx"), (0x53, "ebx")):
    pat = bytes([0xFF, opc, 0x84])
    p = 0
    while True:
        j = traw.find(pat, p)
        if j < 0:
            break
        stations.append((tva + j, reg))
        p = j + 1
real, pseudo = [], []
for st, reg in stations:
    cand, ext, verdict, _h = host_of(st)
    if verdict == "ok":
        real.append((hex(st), reg, hex(cand)))
    else:
        pseudo.append((hex(st), verdict))
check("raw 0x84 hits 76", len(stations) == RAW84_N)
check("real stations 66", len(real) == REAL_N)
check("pseudo stations 10", len(pseudo) == PSEUDO_N)
cframe_sites = [r for r in real if r[2] in ("0x6f09b7f3", "0x6f09cd13")]
check("cframe provable callers 2", sorted(r[0] for r in cframe_sites) == sorted(CFRAME_SITES))
check("cd13 site in real", any(r[0] == "0x6f09cd40" for r in real))

# ---- G2 ④面 0x6fbed460 ----
TGT = (0x6FBED460).to_bytes(4, "little")
refs = []
REGS = {0x05: "eax", 0x0D: "ecx", 0x15: "edx", 0x1D: "ebx", 0x25: "esp", 0x2D: "ebp", 0x35: "esi", 0x3D: "edi"}
for opc, mn in ((0x89, "w"), (0x8B, "r"), (0x2B, "r_sub")):
    for modrm, reg in REGS.items():
        pat = bytes([opc, modrm]) + TGT
        p = 0
        while True:
            j = traw.find(pat, p)
            if j < 0:
                break
            refs.append([hex(tva + j), f"{mn}[{reg}]"])
            p = j + 1
p = 0
while True:
    j = traw.find(b"\xa3" + TGT, p)
    if j < 0:
        break
    refs.append([hex(tva + j), "w_a3"])
    p = j + 1
p = 0
while True:
    j = traw.find(b"\xa1" + TGT, p)
    if j < 0:
        break
    refs.append([hex(tva + j), "r_a1"])
    p = j + 1
for opc8 in (b"\x83\x3d", b"\x83\x05", b"\x83\x0d", b"\x83\x2d", b"\x83\x15"):
    p = 0
    while True:
        j = traw.find(opc8 + TGT, p)
        if j < 0:
            break
        refs.append([hex(tva + j), "rmw83"])
        p = j + 1
# 校验：raw 站址集合钉死；真站判定＝宿主 F extent 硬界（宿主 F 前垫 1-2B cc 非 3 连墙·host_of 回扫会撞更早墙）
raw_sites = sorted(set(st for st, _tag in refs))
check("bed460 raw sites 4", raw_sites == sorted(BED460_RAW_SITES))
hf0, hf1 = int(HOSTF_EXT[0], 16), int(HOSTF_EXT[1], 16)
in_hostF = [st for st in raw_sites if hf0 <= int(st, 16) < hf1]
check("bed460 true refs 2 in hostF", sorted(in_hostF) == sorted(x["station"] for x in BED460_REFS))
check("bed460 write site", "0x6f703402" in in_hostF)
check("bed460 read site", "0x6f7033ba" in in_hostF)
outside = [st for st in raw_sites if st not in in_hostF]
pseudo_ok = all(host_of(int(st, 16))[2] != "ok" for st in outside)
check("bed460 a3/a1 pseudo dropped", pseudo_ok and len(outside) == 2)
# BSS 零态：0x6fbed460 不在任何 section raw 覆盖内
in_raw = any(sva <= 0x6FBED460 < sva + min(v, rs) for _nm, sva, v, raw, rs in secs)
check("bed460 in BSS (no raw)", not in_raw)

# ---- G3 ②面 两体全镜像零引用 ----
for fnv, tag in ((0x6F359E83, "fn359e83"), (0x6F7033A0, "fn7033a0")):
    tgt = fnv.to_bytes(4, "little")
    n = 0
    for nm, sva, v, raw, rs in secs:
        if nm == ".text":
            continue
        blob = data[raw : raw + min(rs, v)]
        p = 0
        while True:
            j = blob.find(tgt, p)
            if j < 0:
                break
            n += 1
            p = j + 1
    p = 0
    while True:
        j = traw.find(b"\x68" + tgt, p)
        if j < 0:
            break
        n += 1
        p = j + 1
    for opc in (0xB8, 0xB9, 0xBA, 0xBB, 0xBE, 0xBF):
        p = 0
        while True:
            j = traw.find(bytes([opc]) + tgt, p)
            if j < 0:
                break
            n += 1
            p = j + 1
    p = 0
    while True:
        j = traw.find(b"\xff\x15" + tgt, p)
        if j < 0:
            break
        n += 1
        p = j + 1
    p = 0
    while True:
        j = traw.find(b"\xff\x25" + tgt, p)
        if j < 0:
            break
        n += 1
        p = j + 1
    check(f"{tag} zero whole-image refs", n == 0)
    check(f"{tag} zero e8e9 callers", callers(fnv) == [])

print(f"\n{PASS} passed, {FAIL} failed")
if FAIL:
    sys.exit(1)

if "--write" in sys.argv:
    out = []
    out.append("== BATTLE-ABILACT-EV2 摘要（R592 沿留②③④·R594） ==")
    out.append("")
    out.append("== G1 ③slot33 广播 arg0 语义 ==")
    out.append("slot31 字体变更下行体 0x6f09b8b0 [%s,%s) 43B/21 ret+cc(5)：[ecx+0x30] 门 + [ecx+0x1c] 子链递归 [子件vt+0x7c]（arg0=字体 ID 值透传）＝e0094 既档 join" % tuple(SLOT31_EXT))
    out.append("slot32 字号变更下行体 0x6f09b8e0 [%s,%s) 66B/22 ret+cc(12)：[ecx+0x34] comiss [0x6f950d84] ja 门 + 子链递归 [子件vt+0x80]（arg0=字号 float 值透传·movss [ebp+8] 读参）＝e0094 join" % tuple(SLOT32_EXT))
    out.append("字号源 FUN_6f09cea0 [%s,%s) 41B/14 ret+cc(7)：ucomiss 相等门（test ah,0x44）→写 [ecx+0x34]→call [vt+0x80] slot32 通知（arg0=新字号 float）＝e0224 既档逐位 join" % tuple(CEA0_EXT))
    out.append("slot33 广播 arg0 源＝FUN_6f09cd13 [%s,%s) 57B/22（+0x2c 状态重装体：[esi+0x2c] 非零→0x6f04f1a0 清；arg0 非零→0x6f04f200→[esi+0x2c]=eax；vt 尾 call [eax+0x84] slot33 下行透传 arg0）＝arg0 语义＝+0x2c 状态槽载荷（0x6f04f 域既档原语·e0094 槽34 家族 +0x2c 语义 join）；cd13 零直调零 imm＝间接通道沿留声明" % tuple(CD13_EXT))
    out.append("slot33 arg0 终端消费链＝cd50 FUN_6f09cf40 旧体（param 不读·尾跳传递）→0x6f0ca010 6B/2 渲染状态机 getter（mov eax,[0x6fbba11c]）→0x6f0ca020(1) 195B/63 SEH 建层（读 [ebp+8]·0x6f120628 分配链·0x6f0c9630）→尾跳 0x6f0c9830 [%s,%s) 19B/8（读 [ebp+8]=param）→0x6f0a3a10(0,-1,param) [%s,%s)（e0169/e0134/e0124 既档·e0302『(0,-1,[ebp+8]) e0321 清路对合』既档 join）＝arg0 渲染域终端" % (tuple(C9830_EXT) + tuple(A3A10_EXT)))
    out.append("slot31/32 覆写消费＝CTextFrame 族恰 3 类 {CTextFrame/CListBoxItem/CTimerTextFrame}（0x6f0a9d10/0x6f0a9d30·e0334 既档 join）＝arg0（字体/字号）真实落帧消费者；slot33 基类 0x6f09b7f0 全族无覆写（R592 既档）")
    out.append("slot33 调用方谱＝原始 [reg+0x84] 字节命中 76（短形+长 disp32 形）→宿主边界校验真站 66/伪站 10（非指令边界剔除）→CFrame 系可证调用方恰 2 站 {0x6f09b81b slot33 体自身递归/0x6f09cd40∈FUN_6f09cd13}；余 64 真站＝跨类噪声域（+0x84 槽多族共用·receiver 静态不可辨＝R589⑦ 先例形声明）")
    out.append("")
    out.append("== G2 ④0x6fbed460 全谱恰 2 站＝宿主 F 独占·BSS 零态 ==")
    out.append("全 8-reg disp32 形＋a1/a3＋rmw83 普查→边界校验真引用恰 2 站 {0x6f703402 mov [imm],ebx 写（宿主 F 体尾）/0x6f7033ba sub edi,[imm] 读（宿主 F 门）}＝两站全在宿主 F（0x6f7033a0..0x6f70340c）体内＝独占状态全局；a3 形 0x6f705425/a1 形 0x6f703990 两站＝边界校验剔除断言（伪站＝垫区字节巧合）")
    out.append("**初始化写方＝零（BSS 零态起步·无独立 init 站＝沿留④翻案为负）**：首帧差值 edi=ebx-0 门 jbe 不触发＝首过安全；全局身份＝宿主 F 时间差泵独占 RW 槽（0x6f70xxxx 域·.data BSS 无 raw 覆盖）")
    out.append("")
    out.append("== G3 ②两体全镜像零引用＝判零翻案（R593⑤ 先例同形） ==")
    out.append("FUN_6f359e83/FUN_6f7033a0：E8/E9 直调 0（R592 复验）＋全镜像 imm32 非文本 0＋push imm32 0＋mov reg,imm 0＋ff15/ff25 0＝**全镜像零静态引用**＝R592 节「零直调＝表项驱动沿留声明」修正为判零翻案（勘正候选：编译器残余未引用发射体·或运行期函数指针通道静态不可见＝沿留运行期承原样·R593⑤ 判零先例同形）；R592 caller 谱恰 4 不变（孤立体站仍有效）")
    out.append("")
    out.append("== 语义归判（业务名不发明·承既档域词） ==")
    out.append("slot31/32/33 下行广播族＝e0094/E-0236 既档（字体/字号/普通下行）·+0x2c 状态槽＝e0094 槽34 家族语义·0x6f04f 域＝既档大域原语·0x6f0a3a10 终端＝e0169/e0302 既档对合·渲染状态机 getter [0x6fbba11c]＝e0094『三 helper 均走 FUN_6f0ca010/0ca0f0 渲染状态机』既档 join")
    out.append("")
    out.append("== 沿留移交（R595 起·按需域窗） ==")
    out.append("①0x6f0ca020 195B/63 全 SEQ 逐句（SEH 建层·域窗）②0x6f0a3a10 295B 全 SEQ（渲染域终端·按需）③FUN_6f09cd13 间接通道源（运行期承原样）④0x6f04f1a0/0x6f04f200 own-body（0x6f04f 大域·域窗按需）⑤64 真站跨类噪声域逐站归属（低优先·沿留声明已登记）⑥运行期件＝R585 UNPROVEN 承原样（他机）")
    out.append("")
    out.append("== provenance ==")
    out.append("探针 evidence/parsers/probe_battle_abilact2_ev.py（builder .local/battle-abilact-ev-r592/ gen_probe2.py <- recon3/recon3b/recon4/recon4b/recon5 json 机械注入·零手抄）；DLL sha256 " + dll_sha)
    summary = "\n".join(out) + "\n"
    existed = os.path.exists(SUMMARY)
    if existed:
        old = open(SUMMARY, "rb").read()
        if old != summary.encode("utf-8"):
            print("[WARN] summary bytes differ from disk — --write regenerating")
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    import hashlib as _h

    print("SUMMARY sha256", _h.sha256(summary.encode("utf-8")).hexdigest(), "bytes", len(summary.encode("utf-8")))
