# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev21.py -- E-0328 R500 取证窗（DOTA-CINEGATE-EV20 续棒）：
R499 沿留①闭合＝FUN_6f185d80 own-body 逐句全形（895B/230 条·CSpriteUber 反序列化/装侧）
＝230 行一次探针全转录（SEQ 钉值表机器读数为准）＋callee census 34 站/27 callee 种
（get 族 0x6f04d3xx/d4xx/d5xx·FUN_6f1850d0 双池精灵工厂 e0281 事实⑪·FUN_6f186a90
模型装载 e0281 21 站族·SITE FUN_6f181700 EV19 既档·五虚槽施加 +0x20..+0x34·
模型动画域七连站含 FUN_6f1330d0 e0279 既档臂）＋数据引用（模板描述符 0x6f952f7c/
序号上限 0x6fb68990×2/SEH 0x6f8bb901/cookie 0x6fb6a774）＋caller 复验。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20b.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20b.txt"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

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


def eq(name, got, want):
    check(f"{name} = {got!r} (want {want!r})", got == want)


# ── S0 ──
data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
eq("S0 Game.dll sha256", sha, EXPECT_GAME_SHA)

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

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


def extent_of(va, maxb=4096):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            k = off + it.address - va + it.size
            nxt = data[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def txt(ins):
    return [f"{a:#x}: {t}" for a, _, t in ins]


def contains(lines, station):
    return any(t.startswith(station) for t in lines)


tva = traw = trsize = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        tva, traw, trsize = sva, data[raw : raw + rsize], rsize
        break


def e8_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe8", k)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        k += 1
    return hits


def e9_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe9", k)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        k += 1
    return hits


def imm32_refs(target):
    hits, k = [], 0
    pat = struct.pack("<I", target)
    while True:
        k = traw.find(pat, k)
        if k < 0:
            break
        hits.append(tva + k)
        k += 1
    return hits


def seq(name, T, table):
    for st, want in table:
        got = next((t for t in T if t.startswith(st + ":")), None)
        eq(f"{name} {st}", got and got.split(": ", 1)[1], want)


# ── E1 extent（R498 定谳①复验）＋SITE∈域 ──
ins1 = extent_of(0x6F185D80)
l1 = ins1[-1]
eq("E1 FUN_6f185d80 extent 复验", (ins1[0][0], l1[0] + l1[1]), (0x6F185D80, 0x6F1860FF))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (230, 895))
eq("E1 tail", l1[2], "ret 0x10")
check("E1 站 0x6f185f98∈域", any(a == 0x6F185F98 for a, _, _ in ins1))
T1 = txt(ins1)

# ── E2 own-body 逐句全形＝230 行一次探针全转录 ──
eq("E2 全行数", len(T1), 230)
seq("E2", T1, (
    ("0x6f185d80", "push ebp"),
    ("0x6f185d81", "mov ebp, esp"),
    ("0x6f185d83", "push -1"),
    ("0x6f185d85", "push 0x6f8bb901"),
    ("0x6f185d8a", "mov eax, dword ptr fs:[0]"),
    ("0x6f185d90", "push eax"),
    ("0x6f185d91", "sub esp, 0x84c"),
    ("0x6f185d97", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f185d9c", "xor eax, ebp"),
    ("0x6f185d9e", "mov dword ptr [ebp - 0x10], eax"),
    ("0x6f185da1", "push ebx"),
    ("0x6f185da2", "push esi"),
    ("0x6f185da3", "push edi"),
    ("0x6f185da4", "push eax"),
    ("0x6f185da5", "lea eax, [ebp - 0xc]"),
    ("0x6f185da8", "mov dword ptr fs:[0], eax"),
    ("0x6f185dae", "mov edi, edx"),
    ("0x6f185db0", "mov ebx, ecx"),
    ("0x6f185db2", "mov eax, dword ptr [ebp + 8]"),
    ("0x6f185db5", "mov dword ptr [ebp - 0x858], eax"),
    ("0x6f185dbb", "mov eax, dword ptr [ebp + 0xc]"),
    ("0x6f185dbe", "mov dword ptr [ebp - 0x850], eax"),
    ("0x6f185dc4", "mov eax, dword ptr [ebp + 0x10]"),
    ("0x6f185dc7", "mov dword ptr [ebp - 0x83c], eax"),
    ("0x6f185dcd", "mov dword ptr [ebp - 0x82c], 0"),
    ("0x6f185dd7", "mov dword ptr [ebp - 4], 0"),
    ("0x6f185dde", "mov dword ptr [ebp - 0x830], 0x6f952f7c"),
    ("0x6f185de8", "mov dword ptr [ebp - 0x828], 0"),
    ("0x6f185df2", "push 0"),
    ("0x6f185df4", "lea ecx, [ebp - 0x830]"),
    ("0x6f185dfa", "mov byte ptr [ebp - 4], 1"),
    ("0x6f185dfe", "call 0x6f051310"),
    ("0x6f185e03", "mov eax, dword ptr [edi]"),
    ("0x6f185e05", "mov ecx, edi"),
    ("0x6f185e07", "mov dword ptr [ebp - 4], 2"),
    ("0x6f185e0e", "mov dword ptr [ebp - 0x824], 0"),
    ("0x6f185e18", "call dword ptr [eax + 0x14]"),
    ("0x6f185e1b", "mov esi, eax"),
    ("0x6f185e1d", "cmp esi, dword ptr [0x6fb68990]"),
    ("0x6f185e23", "jb 0x6f185e4c"),
    ("0x6f185e25", "lea eax, [ebp - 0x811]"),
    ("0x6f185e2b", "mov byte ptr [ebp - 0x811], 0"),
    ("0x6f185e32", "push eax"),
    ("0x6f185e33", "mov ecx, edi"),
    ("0x6f185e35", "call 0x6f04d3b0"),
    ("0x6f185e3a", "movzx ecx, byte ptr [ebp - 0x811]"),
    ("0x6f185e41", "test ecx, ecx"),
    ("0x6f185e43", "jne 0x6f185e4c"),
    ("0x6f185e45", "mov dword ptr [ebx], ecx"),
    ("0x6f185e47", "jmp 0x6f1860cf"),
    ("0x6f185e4c", "push 0x800"),
    ("0x6f185e51", "lea eax, [ebp - 0x810]"),
    ("0x6f185e57", "mov ecx, edi"),
    ("0x6f185e59", "push eax"),
    ("0x6f185e5a", "call 0x6f04dcb0"),
    ("0x6f185e5f", "cmp byte ptr [ebp - 0x810], 0"),
    ("0x6f185e66", "je 0x6f185e7a"),
    ("0x6f185e68", "lea eax, [ebp - 0x810]"),
    ("0x6f185e6e", "push eax"),
    ("0x6f185e6f", "lea ecx, [ebp - 0x830]"),
    ("0x6f185e75", "call 0x6f051310"),
    ("0x6f185e7a", "cmp esi, dword ptr [0x6fb68990]"),
    ("0x6f185e80", "jae 0x6f185e95"),
    ("0x6f185e82", "lea ecx, [ebp - 0x830]"),
    ("0x6f185e88", "call 0x6f0516f0"),
    ("0x6f185e8d", "test eax, eax"),
    ("0x6f185e8f", "je 0x6f1860cf"),
    ("0x6f185e95", "lea eax, [ebp - 0x820]"),
    ("0x6f185e9b", "mov ecx, edi"),
    ("0x6f185e9d", "push eax"),
    ("0x6f185e9e", "call 0x6f04d4f0"),
    ("0x6f185ea3", "lea eax, [ebp - 0x818]"),
    ("0x6f185ea9", "mov ecx, edi"),
    ("0x6f185eab", "push eax"),
    ("0x6f185eac", "call 0x6f04d3e0"),
    ("0x6f185eb1", "lea eax, [ebp - 0x84c]"),
    ("0x6f185eb7", "mov ecx, edi"),
    ("0x6f185eb9", "push eax"),
    ("0x6f185eba", "call 0x6f04d3b0"),
    ("0x6f185ebf", "lea eax, [ebp - 0x824]"),
    ("0x6f185ec5", "mov ecx, edi"),
    ("0x6f185ec7", "push eax"),
    ("0x6f185ec8", "call 0x6f04d4f0"),
    ("0x6f185ecd", "lea eax, [ebp - 0x844]"),
    ("0x6f185ed3", "mov ecx, edi"),
    ("0x6f185ed5", "push eax"),
    ("0x6f185ed6", "call 0x6f04d520"),
    ("0x6f185edb", "lea eax, [ebp - 0x854]"),
    ("0x6f185ee1", "mov ecx, edi"),
    ("0x6f185ee3", "push eax"),
    ("0x6f185ee4", "call 0x6f04d520"),
    ("0x6f185ee9", "lea eax, [ebp - 0x838]"),
    ("0x6f185eef", "mov ecx, edi"),
    ("0x6f185ef1", "push eax"),
    ("0x6f185ef2", "call 0x6f04d460"),
    ("0x6f185ef7", "lea eax, [ebp - 0x840]"),
    ("0x6f185efd", "mov ecx, edi"),
    ("0x6f185eff", "push eax"),
    ("0x6f185f00", "call 0x6f04d460"),
    ("0x6f185f05", "lea eax, [ebp - 0x81c]"),
    ("0x6f185f0b", "mov ecx, edi"),
    ("0x6f185f0d", "push eax"),
    ("0x6f185f0e", "call 0x6f04d490"),
    ("0x6f185f13", "lea eax, [ebp - 0x811]"),
    ("0x6f185f19", "mov byte ptr [ebp - 0x811], 0"),
    ("0x6f185f20", "push eax"),
    ("0x6f185f21", "mov ecx, edi"),
    ("0x6f185f23", "call 0x6f04d3b0"),
    ("0x6f185f28", "movzx esi, byte ptr [ebp - 0x811]"),
    ("0x6f185f2f", "lea ecx, [ebp - 0x830]"),
    ("0x6f185f35", "mov dword ptr [ebp - 0x848], esi"),
    ("0x6f185f3b", "call 0x6f0516f0"),
    ("0x6f185f40", "mov ecx, dword ptr [ebp - 0x820]"),
    ("0x6f185f46", "and ecx, 0x400000"),
    ("0x6f185f4c", "mov dword ptr [ebp - 0x834], eax"),
    ("0x6f185f52", "call 0x6f1850d0"),
    ("0x6f185f57", "mov dword ptr [ebx], eax"),
    ("0x6f185f59", "test esi, esi"),
    ("0x6f185f5b", "je 0x6f185f6b"),
    ("0x6f185f5d", "cmp dword ptr [ebp - 0x81c], 0"),
    ("0x6f185f64", "je 0x6f185f6b"),
    ("0x6f185f66", "mov ecx, dword ptr [ebp + 0x14]"),
    ("0x6f185f69", "jmp 0x6f185f71"),
    ("0x6f185f6b", "mov ecx, dword ptr [ebp + 0x14]"),
    ("0x6f185f6e", "and ecx, 0xfffffff7"),
    ("0x6f185f71", "mov edx, dword ptr [ebp - 0x834]"),
    ("0x6f185f77", "push ecx"),
    ("0x6f185f78", "push dword ptr [ebp - 0x83c]"),
    ("0x6f185f7e", "mov ecx, eax"),
    ("0x6f185f80", "push dword ptr [ebp - 0x850]"),
    ("0x6f185f86", "push dword ptr [ebp - 0x858]"),
    ("0x6f185f8c", "call 0x6f186a90"),
    ("0x6f185f91", "mov esi, dword ptr [ebx]"),
    ("0x6f185f93", "mov ecx, edi"),
    ("0x6f185f95", "lea edx, [esi + 0x34]"),
    ("0x6f185f98", "call 0x6f181700"),
    ("0x6f185f9d", "mov eax, dword ptr [ebp - 0x820]"),
    ("0x6f185fa3", "mov ecx, esi"),
    ("0x6f185fa5", "mov dword ptr [esi + 0x28], eax"),
    ("0x6f185fa8", "mov ax, word ptr [ebp - 0x818]"),
    ("0x6f185faf", "mov word ptr [esi + 0x2c], ax"),
    ("0x6f185fb3", "mov eax, dword ptr [esi]"),
    ("0x6f185fb5", "push dword ptr [ebp - 0x84c]"),
    ("0x6f185fbb", "call dword ptr [eax + 0x34]"),
    ("0x6f185fbe", "mov eax, dword ptr [esi]"),
    ("0x6f185fc0", "lea ecx, [ebp - 0x824]"),
    ("0x6f185fc6", "push ecx"),
    ("0x6f185fc7", "mov ecx, esi"),
    ("0x6f185fc9", "call dword ptr [eax + 0x30]"),
    ("0x6f185fcc", "mov eax, dword ptr [esi]"),
    ("0x6f185fce", "movss xmm0, dword ptr [ebp - 0x844]"),
    ("0x6f185fd6", "push ecx"),
    ("0x6f185fd7", "mov ecx, esi"),
    ("0x6f185fd9", "movss dword ptr [esp], xmm0"),
    ("0x6f185fde", "call dword ptr [eax + 0x24]"),
    ("0x6f185fe1", "mov eax, dword ptr [esi]"),
    ("0x6f185fe3", "movss xmm0, dword ptr [ebp - 0x854]"),
    ("0x6f185feb", "push ecx"),
    ("0x6f185fec", "mov ecx, esi"),
    ("0x6f185fee", "movss dword ptr [esp], xmm0"),
    ("0x6f185ff3", "call dword ptr [eax + 0x28]"),
    ("0x6f185ff6", "mov eax, dword ptr [esi]"),
    ("0x6f185ff8", "mov ecx, esi"),
    ("0x6f185ffa", "push dword ptr [ebp - 0x838]"),
    ("0x6f186000", "call dword ptr [eax + 0x20]"),
    ("0x6f186003", "cmp dword ptr [esi + 0x20], 0"),
    ("0x6f186007", "je 0x6f1860cf"),
    ("0x6f18600d", "mov eax, dword ptr [ebp - 0x818]"),
    ("0x6f186013", "xor ecx, ecx"),
    ("0x6f186015", "cmp ax, -1"),
    ("0x6f186019", "cmovle eax, ecx"),
    ("0x6f18601c", "mov dword ptr [ebp - 0x818], eax"),
    ("0x6f186022", "mov ecx, dword ptr [esi + 0x20]"),
    ("0x6f186025", "call 0x6f12f610"),
    ("0x6f18602a", "mov edx, dword ptr [ebp - 0x818]"),
    ("0x6f186030", "movsx ecx, dx"),
    ("0x6f186033", "cmp ecx, eax"),
    ("0x6f186035", "jl 0x6f186050"),
    ("0x6f186037", "mov dword ptr [ebp - 0x818], 0"),
    ("0x6f186041", "mov eax, 0xfffffffe"),
    ("0x6f186046", "mov word ptr [esi + 0x2c], ax"),
    ("0x6f18604a", "mov edx, dword ptr [ebp - 0x818]"),
    ("0x6f186050", "mov ecx, dword ptr [esi + 0x20]"),
    ("0x6f186053", "push 0"),
    ("0x6f186055", "movsx edx, dx"),
    ("0x6f186058", "call 0x6f12fa70"),
    ("0x6f18605d", "push dword ptr [ebp - 0x840]"),
    ("0x6f186063", "movsx edx, word ptr [ebp - 0x818]"),
    ("0x6f18606a", "mov ecx, dword ptr [esi + 0x20]"),
    ("0x6f18606d", "call 0x6f12f500"),
    ("0x6f186072", "mov eax, dword ptr [ebp - 0x81c]"),
    ("0x6f186078", "test eax, eax"),
    ("0x6f18607a", "je 0x6f18608c"),
    ("0x6f18607c", "mov ecx, dword ptr [esi + 0x20]"),
    ("0x6f18607f", "mov edx, eax"),
    ("0x6f186081", "call 0x6f134750"),
    ("0x6f186086", "mov eax, dword ptr [ebp - 0x81c]"),
    ("0x6f18608c", "cmp dword ptr [ebp - 0x848], 0"),
    ("0x6f186093", "je 0x6f1860a0"),
    ("0x6f186095", "test eax, eax"),
    ("0x6f186097", "je 0x6f1860a0"),
    ("0x6f186099", "mov edx, 1"),
    ("0x6f18609e", "jmp 0x6f1860a2"),
    ("0x6f1860a0", "xor edx, edx"),
    ("0x6f1860a2", "mov ecx, dword ptr [esi + 0x20]"),
    ("0x6f1860a5", "call 0x6f1330d0"),
    ("0x6f1860aa", "test dword ptr [esi + 0x28], 0x80000"),
    ("0x6f1860b1", "je 0x6f1860c0"),
    ("0x6f1860b3", "mov ecx, dword ptr [esi + 0x20]"),
    ("0x6f1860b6", "mov edx, 1"),
    ("0x6f1860bb", "call 0x6f12f6e0"),
    ("0x6f1860c0", "mov ecx, dword ptr [esi + 0x20]"),
    ("0x6f1860c3", "mov edx, 1"),
    ("0x6f1860c8", "push 1"),
    ("0x6f1860ca", "call 0x6f1330e0"),
    ("0x6f1860cf", "lea ecx, [ebp - 0x830]"),
    ("0x6f1860d5", "mov dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f1860dc", "call 0x6f050a40"),
    ("0x6f1860e1", "mov ecx, dword ptr [ebp - 0xc]"),
    ("0x6f1860e4", "mov dword ptr fs:[0], ecx"),
    ("0x6f1860eb", "pop ecx"),
    ("0x6f1860ec", "pop edi"),
    ("0x6f1860ed", "pop esi"),
    ("0x6f1860ee", "pop ebx"),
    ("0x6f1860ef", "mov ecx, dword ptr [ebp - 0x10]"),
    ("0x6f1860f2", "xor ecx, ebp"),
    ("0x6f1860f4", "call 0x6f771125"),
    ("0x6f1860f9", "mov esp, ebp"),
    ("0x6f1860fb", "pop ebp"),
    ("0x6f1860fc", "ret 0x10")
))

# ── E3 callee census（机器读数）──
CENSUS = {
    "0x6f051310": (2, ["0x6f185dfe", "0x6f185e75"]),
    "dword ptr [eax + 0x14]": (1, ["0x6f185e18"]),
    "0x6f04d3b0": (3, ["0x6f185e35", "0x6f185eba", "0x6f185f23"]),
    "0x6f04dcb0": (1, ["0x6f185e5a"]),
    "0x6f0516f0": (2, ["0x6f185e88", "0x6f185f3b"]),
    "0x6f04d4f0": (2, ["0x6f185e9e", "0x6f185ec8"]),
    "0x6f04d3e0": (1, ["0x6f185eac"]),
    "0x6f04d520": (2, ["0x6f185ed6", "0x6f185ee4"]),
    "0x6f04d460": (2, ["0x6f185ef2", "0x6f185f00"]),
    "0x6f04d490": (1, ["0x6f185f0e"]),
    "0x6f1850d0": (1, ["0x6f185f52"]),
    "0x6f186a90": (1, ["0x6f185f8c"]),
    "0x6f181700": (1, ["0x6f185f98"]),
    "dword ptr [eax + 0x34]": (1, ["0x6f185fbb"]),
    "dword ptr [eax + 0x30]": (1, ["0x6f185fc9"]),
    "dword ptr [eax + 0x24]": (1, ["0x6f185fde"]),
    "dword ptr [eax + 0x28]": (1, ["0x6f185ff3"]),
    "dword ptr [eax + 0x20]": (1, ["0x6f186000"]),
    "0x6f12f610": (1, ["0x6f186025"]),
    "0x6f12fa70": (1, ["0x6f186058"]),
    "0x6f12f500": (1, ["0x6f18606d"]),
    "0x6f134750": (1, ["0x6f186081"]),
    "0x6f1330d0": (1, ["0x6f1860a5"]),
    "0x6f12f6e0": (1, ["0x6f1860bb"]),
    "0x6f1330e0": (1, ["0x6f1860ca"]),
    "0x6f050a40": (1, ["0x6f1860dc"]),
    "0x6f771125": (1, ["0x6f1860f4"]),
}
got_calls = {}
for t in T1:
    body = t.split(": ", 1)[1]
    if body.startswith("call "):
        got_calls.setdefault(body[5:], []).append(t.split(":", 1)[0].strip())
eq("E3 call 站总数", sum(len(v) for v in got_calls.values()), 34)
eq("E3 callee 种数", len(got_calls), 27)
for tgt, (want_n, want_sites) in sorted(CENSUS.items()):
    got = got_calls.get(tgt, [])
    eq("E3 census " + tgt, (len(got), got), (want_n, want_sites))

# ── E4 数据引用（机器读数）──
check("E4 SEH handler 0x6f8bb901", contains(T1, "0x6f185d85: push 0x6f8bb901"))
check("E4 cookie 0x6fb6a774", contains(T1, "0x6f185d97: mov eax, dword ptr [0x6fb6a774]"))
check("E4 模板描述符 0x6f952f7c→[ebp-0x830]", contains(T1, "0x6f185dde: mov dword ptr [ebp - 0x830], 0x6f952f7c"))
eq("E4 序号上限 0x6fb68990 比对站数", sum(1 for t in T1 if "0x6fb68990" in t), 2)

# ── E5 caller 复验（R498 定谳③）──
eq(
    "E5 caller E8 恰 2·E9/imm32 恰 0",
    (len(e8_callers(0x6F185D80)), [hex(h) for h in e8_callers(0x6F185D80)], len(e9_callers(0x6F185D80)), len(imm32_refs(0x6F185D80))),
    (2, ["0x6f6a106f", "0x6f6bd4c9"], 0, 0),
)

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0328h = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 R498 定谳① extent 既档", "[0x6f185d80,0x6f1860ff) **895B/230 条 ret 0x10**" in e0328h)
check("J1 e0328 R499 沿留①行在档", "①FUN_6f185d80 own-body 逐句（895B/230 大体·CSpriteUber 装侧全形）" in e0328h)
check("J1 e0328 增补二十一（R499）既档", "增补二十一" in e0328h)
e0213 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0213.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0213 CSpriteUber 反序列化/装侧既档", "CSpriteUber 反序列化/装侧" in e0213)
check("J1 e0213 get 族落字段带既档", "从源对象读参数落字段带" in e0213)
e0279 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0279.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0279 FUN_6f1330d0 callers 既档含 FUN_6f185d80", "FUN_6f183a30, FUN_6f185d80" in e0279)
e0281 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0281.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0281 事实⑪ ECX 池分支键既档", "ECX 仅作池分支键" in e0281)
check("J1 e0281 事实⑳ 0x6f185f8c∈FUN_6f185d80 既档", "0x6f185f8c∈FUN_6f185d80" in e0281)
e0210 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0210.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0210 FUN_6f04d3b0=read byte 既档", "FUN_6f04d3b0=read byte" in e0210)

# ── 摘要 ──
lines = [
    "E-0328 R500 DOTA-CINEGATE-EV20 续棒（R499 沿留①闭合＝FUN_6f185d80 own-body 逐句）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 extent 复验＝[0x6f185d80,0x6f1860ff) 895B/230 ret 0x10＝R498 定谳①复验·站 0x6f185f98∈域",
    "E2 own-body 逐句全形＝230 行一次探针全转录（SEQ 钉值表机器读数为准）＝相形分段：A 序言/SEH（handler 0x6f8bb901·cookie 0x6fb6a774·sub esp 0x84c·状态字 [ebp-4] 0→1→2→-1·参 spill [ebp+8/0xc/0x10]→[-0x858/-0x850/-0x83c]·ebx=ecx 参＝出参柄对象·edi=edx 参＝流读取器）B 模板对象 init（[ebp-0x830]=0x6f952f7c 描述符·FUN_6f051310 init×2）C 序号门（vcall [edi]+0x14→esi 序号·cmp [0x6fb68990] 上限·超限且 flag byte==0→[ebx]=0 早退）D 名字块读（FUN_6f04dcb0 0x800B 块读→[ebp-0x810]·首字节非零→FUN_6f051310 装名字·FUN_6f0516f0 模板查条目）E 字段带九连读（get 族 ecx=edi：FUN_6f04d4f0×2→[-0x820 flags dword]/[-0x824]·FUN_6f04d3e0→[-0x818 word]·FUN_6f04d3b0→[-0x84c byte]·FUN_6f04d520×2→[-0x844]/[-0x854] 双 dword·FUN_6f04d460×2→[-0x838]/[-0x840]·FUN_6f04d490→[-0x81c]·FUN_6f04d3b0→flag byte [-0x811]→esi）F 精灵创建（ecx=flags&0x400000 池分支键 e0281 事实⑪ join·FUN_6f1850d0→新精灵·[ebx]=柄写·arg4 位门 [ebp+0x14]&0xfffffff7 清 bit3）G 模型装载（ecx=新精灵·edx=[ebp-0x834] 模板条目·栈×4＝arg1/arg2/arg3/arg4 变体·FUN_6f186a90 e0281 21 站族 join）H 序列装载（SITE 0x6f185f98 call FUN_6f181700＝ecx=edi 流值对象/edx=&[esi+0x34] 容器描述符·EV19 ABI join→[esi+0x28]=[-0x820]/[esi+0x2c]word=[-0x818]）I 五虚槽字段施加（[eax+0x34](esi,[-0x84c] byte)·[eax+0x30](esi,&[-0x824])·[eax+0x24](esi,float [-0x844] movss 栈传)·[eax+0x28](esi,float [-0x854])·[eax+0x20](esi,[-0x838])）J 动画态构建（[esi+0x20] 内层门→anim word 负值钳 0/FUN_6f12f610 序列计数上界门→超界 [-0x818]=0＋[esi+0x2c]=0xfffe 哨兵→FUN_6f12fa70(idx,0)→FUN_6f12f500([-0x840],idx)→[-0x81c] 门 FUN_6f134750→[-0x848]×[-0x81c] 双门 edx=1:0 FUN_6f1330d0（e0279 既档臂 join·callers 谱第三成员实站）→[esi+0x28]&0x80000 门 FUN_6f12f6e0(1)→FUN_6f1330e0(1,1)）K 尾（[ebp-4]=-1·FUN_6f050a40 模板析构·fs:[0] 摘链·cookie 校验 FUN_6f771125·ret 0x10＝早退合流点 0x6f1860cf 三路 jb/je/jmp 全落此处）",
    "E3 callee census＝34 站/27 callee 种机器读数全钉（get 族 FUN_6f04d3b0×3/d4f0×2/d460×2/d520×2/d490/d3e0/dcb0·FUN_6f051310×2/FUN_6f0516f0×2 模板域·FUN_6f1850d0 池工厂·FUN_6f186a90 模型装载·FUN_6f181700 序列装载·五虚槽 [eax+0x14/0x20/0x24/0x28/0x30/0x34]·模型动画域 FUN_6f12f610/12fa70/12f500/134750/1330d0/12f6e0/1330e0 七连站·FUN_6f050a40 析构·FUN_6f771125 cookie）＝E4 数据引用（0x6f952f7c 模板描述符/0x6fb68990 序号上限×2/0x6f8bb901 SEH handler/0x6fb6a774 cookie）＝E5 caller 复验（E8 恰 2 {0x6f6a106f∈FUN_6f6a1020 R499 定谳体/0x6f6bd4c9∈FUN_6f6bd4a0 vt slot15}·E9/imm32 恰 0）",
    "J join＝e0213 S4 CSpriteUber 反序列化/装侧＋get 族落字段带族级 join＋e0279 FUN_6f1330d0 callers 谱既档（本体为其第三 caller 名单成员·站 0x6f1860a5 实站复验）＋e0281 事实⑪ ECX 池分支键（站 0x6f185f40 and 0x400000 即键源）＋事实⑳ 0x6f185f8c∈FUN_6f185d80＋e0210 read byte join＋EV19 FUN_6f181700 ABI join＝R499 沿留①就此闭合＝R499 沿留②③④⑤⑥⑦原样顺延",
    f"PASS {PASS} FAIL {FAIL}",
]
summary = "\n".join(lines) + "\n"

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode == "--write":
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    print(f"--write: {SUMMARY} ({len(summary.encode('utf-8'))}B)")
    print(f"summary sha256 {hashlib.sha256(summary.encode()).hexdigest()}")
print(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
sys.exit(1 if FAIL else 0)
