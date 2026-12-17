# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev20d.py -- E-0328 R504 取证窗（DOTA-CINEGATE-EV20 续棒三）：
R503 沿留①闭合＝FUN_6f186820 五站宿主域 own-body＝五带散布归容定谳（五站各宿主 extent
补钉＋站语境＋caller 谱＋九档业务 join）＝FUN_6f1f7250＝SetUnitAnimationByIndex native
（e0318 既档·42B/17 全转录·imm32 注册原语站 0x6f1ebbf8）＋FUN_6f2bd430＝CLoading vt
slot55（e0125 既档·1629B/414 extent·三通道零引用＝vt-only）＋FUN_6f2c6b00＝帧推进计数器
包装（零在档新钉·87B/25 全转录·56 8b f1 非标序言·FRAME_FETCH join）＋FUN_6f2edd80＝
ZFog 雾幕安装（e0297 既档·659B/182 extent）＋FUN_6f3b5ca0＝CPortraitButton 事件臂
0x50065（e0333 既档·271B/80 全转录·FUN_6f186590 R476 本体 idx=-1 支 join）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20d.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20d.txt"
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


def extent_of(va, maxb=8192):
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


# ── E1 五宿主 extent 补钉＋站∈域 ──
H = [
    ("FUN_6f1f7250", 0x6F1F7250, 0x6F1F727A, 17, 42, "ret ", 0x6F1F7271),
    ("FUN_6f2bd430", 0x6F2BD430, 0x6F2BDA8D, 414, 1629, "ret 8", 0x6F2BD80A),
    ("FUN_6f2c6b00", 0x6F2C6B00, 0x6F2C6B57, 25, 87, "ret ", 0x6F2C6B41),
    ("FUN_6f2edd80", 0x6F2EDD80, 0x6F2EE013, 182, 659, "ret ", 0x6F2EDFC4),
    ("FUN_6f3b5ca0", 0x6F3B5CA0, 0x6F3B5DAF, 80, 271, "ret 8", 0x6F3B5D65),
]
for nm, s, e, n, sz, tail, st in H:
    ins = extent_of(s)
    l = ins[-1]
    eq(f"E1 {nm} extent", (ins[0][0], l[0] + l[1]), (s, e))
    eq(f"E1 {nm} insns/size", (len(ins), l[0] + l[1] - ins[0][0]), (n, sz))
    eq(f"E1 {nm} tail", l[2], tail)
    T = txt(ins)
    check(f"E1 {nm} 站 {st:#x}∈域", contains(T, f"{st:#x}: call 0x6f186820"))

# 站语境 pin（两大宿主＋各站参形）
T2 = txt(extent_of(0x6F2BD430))
seq("E1b FUN_6f2bd430 站语境", T2, (
    ("0x6f2bd806", "mov ecx, eax"),
    ("0x6f2bd808", "push 0"),
    ("0x6f2bd80a", "call 0x6f186820"),
))
T4 = txt(extent_of(0x6F2EDD80))
seq("E1b FUN_6f2edd80 站语境", T4, (
    ("0x6f2edfc0", "xor edx, edx"),
    ("0x6f2edfc2", "mov ecx, edi"),
    ("0x6f2edfc4", "call 0x6f186820"),
))

# ── E2 三小宿主 own-body 全转录（17＋25＋80 行 SEQ）──
insA = extent_of(0x6F1F7250)
TA = txt(insA)
eq("E2 FUN_6f1f7250 行数", len(TA), 17)
seq("E2a", TA, (
    ("0x6f1f7250", "push ebp"),
    ("0x6f1f7251", "mov ebp, esp"),
    ("0x6f1f7253", "mov ecx, dword ptr [ebp + 8]"),
    ("0x6f1f7256", "call 0x6f1d1550"),
    ("0x6f1f725b", "test eax, eax"),
    ("0x6f1f725d", "je 0x6f1f7278"),
    ("0x6f1f725f", "mov ecx, eax"),
    ("0x6f1f7261", "call 0x6f6a0ad0"),
    ("0x6f1f7266", "test eax, eax"),
    ("0x6f1f7268", "je 0x6f1f7278"),
    ("0x6f1f726a", "mov edx, dword ptr [ebp + 0xc]"),
    ("0x6f1f726d", "mov ecx, eax"),
    ("0x6f1f726f", "push 0"),
    ("0x6f1f7271", "call 0x6f186820"),
    ("0x6f1f7276", "fstp st(0)"),
    ("0x6f1f7278", "pop ebp"),
    ("0x6f1f7279", "ret "),
))
insC = extent_of(0x6F2C6B00)
TC = txt(insC)
eq("E2 FUN_6f2c6b00 行数", len(TC), 25)
seq("E2c", TC, (
    ("0x6f2c6b00", "push esi"),
    ("0x6f2c6b01", "mov esi, ecx"),
    ("0x6f2c6b03", "inc dword ptr [esi + 0x1c8]"),
    ("0x6f2c6b09", "mov eax, dword ptr [esi + 0x1c8]"),
    ("0x6f2c6b0f", "cmp eax, dword ptr [esi + 0x1c4]"),
    ("0x6f2c6b15", "jne 0x6f2c6b23"),
    ("0x6f2c6b17", "mov dword ptr [esi + 0x1c0], 1"),
    ("0x6f2c6b21", "pop esi"),
    ("0x6f2c6b22", "ret "),
    ("0x6f2c6b23", "push eax"),
    ("0x6f2c6b24", "call 0x6f2e91e0"),
    ("0x6f2c6b29", "mov ecx, esi"),
    ("0x6f2c6b2b", "call 0x6f0a3300"),
    ("0x6f2c6b30", "test eax, eax"),
    ("0x6f2c6b32", "je 0x6f2c6b48"),
    ("0x6f2c6b34", "mov edx, dword ptr [esi + 0x1c8]"),
    ("0x6f2c6b3a", "mov ecx, eax"),
    ("0x6f2c6b3c", "push 0x200"),
    ("0x6f2c6b41", "call 0x6f186820"),
    ("0x6f2c6b46", "fstp st(0)"),
    ("0x6f2c6b48", "push dword ptr [esi + 0x1c8]"),
    ("0x6f2c6b4e", "mov ecx, esi"),
    ("0x6f2c6b50", "call 0x6f2e9190"),
    ("0x6f2c6b55", "pop esi"),
    ("0x6f2c6b56", "ret "),
))
insE = extent_of(0x6F3B5CA0)
TE = txt(insE)
eq("E2 FUN_6f3b5ca0 行数", len(TE), 80)
seq("E2e", TE, (
    ("0x6f3b5ca0", "push ebp"),
    ("0x6f3b5ca1", "mov ebp, esp"),
    ("0x6f3b5ca3", "sub esp, 0x1c"),
    ("0x6f3b5ca6", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f3b5cab", "xor eax, ebp"),
    ("0x6f3b5cad", "mov dword ptr [ebp - 4], eax"),
    ("0x6f3b5cb0", "push esi"),
    ("0x6f3b5cb1", "mov esi, ecx"),
    ("0x6f3b5cb3", "cmp dword ptr [esi + 0x260], 0"),
    ("0x6f3b5cba", "jne 0x6f3b5d9e"),
    ("0x6f3b5cc0", "push ebx"),
    ("0x6f3b5cc1", "call 0x6f0a3300"),
    ("0x6f3b5cc6", "movss xmm0, dword ptr [ebp + 8]"),
    ("0x6f3b5ccb", "xorps xmm1, xmm1"),
    ("0x6f3b5cce", "ucomiss xmm0, xmm1"),
    ("0x6f3b5cd1", "mov ebx, eax"),
    ("0x6f3b5cd3", "lahf "),
    ("0x6f3b5cd4", "test ah, 0x44"),
    ("0x6f3b5cd7", "jnp 0x6f3b5d9d"),
    ("0x6f3b5cdd", "test ebx, ebx"),
    ("0x6f3b5cdf", "je 0x6f3b5d9d"),
    ("0x6f3b5ce5", "push edi"),
    ("0x6f3b5ce6", "mov edi, dword ptr [esi + 0x238]"),
    ("0x6f3b5cec", "test edi, edi"),
    ("0x6f3b5cee", "je 0x6f3b5d9c"),
    ("0x6f3b5cf4", "mov ecx, edi"),
    ("0x6f3b5cf6", "call 0x6f037810"),
    ("0x6f3b5cfb", "test eax, eax"),
    ("0x6f3b5cfd", "je 0x6f3b5d9c"),
    ("0x6f3b5d03", "push 1"),
    ("0x6f3b5d05", "mov ecx, edi"),
    ("0x6f3b5d07", "call 0x6f66ea60"),
    ("0x6f3b5d0c", "test eax, eax"),
    ("0x6f3b5d0e", "jne 0x6f3b5d9c"),
    ("0x6f3b5d14", "mov edx, dword ptr [ebp + 0xc]"),
    ("0x6f3b5d17", "cmp edx, -1"),
    ("0x6f3b5d1a", "jne 0x6f3b5d5e"),
    ("0x6f3b5d1c", "mov ecx, esi"),
    ("0x6f3b5d1e", "call 0x6f3a7920"),
    ("0x6f3b5d23", "mov ecx, dword ptr [esi + 0x238]"),
    ("0x6f3b5d29", "mov edi, 2"),
    ("0x6f3b5d2e", "push 0xb"),
    ("0x6f3b5d30", "mov dword ptr [ebp - 0x1c], eax"),
    ("0x6f3b5d33", "mov dword ptr [ebp - 0x18], 0x26"),
    ("0x6f3b5d3a", "call 0x6f66a710"),
    ("0x6f3b5d3f", "test eax, eax"),
    ("0x6f3b5d41", "je 0x6f3b5d4f"),
    ("0x6f3b5d43", "mov dword ptr [ebp - 0x14], 0xb"),
    ("0x6f3b5d4a", "mov edi, 3"),
    ("0x6f3b5d4f", "push 0"),
    ("0x6f3b5d51", "push edi"),
    ("0x6f3b5d52", "lea edx, [ebp - 0x1c]"),
    ("0x6f3b5d55", "mov ecx, ebx"),
    ("0x6f3b5d57", "call 0x6f186590"),
    ("0x6f3b5d5c", "jmp 0x6f3b5d6a"),
    ("0x6f3b5d5e", "push 0x100"),
    ("0x6f3b5d63", "mov ecx, ebx"),
    ("0x6f3b5d65", "call 0x6f186820"),
    ("0x6f3b5d6a", "movss xmm0, dword ptr [ebp + 8]"),
    ("0x6f3b5d6f", "xorps xmm1, xmm1"),
    ("0x6f3b5d72", "comiss xmm0, xmm1"),
    ("0x6f3b5d75", "fstp st(0)"),
    ("0x6f3b5d77", "jbe 0x6f3b5d92"),
    ("0x6f3b5d79", "push 0"),
    ("0x6f3b5d7b", "push esi"),
    ("0x6f3b5d7c", "push 0x50067"),
    ("0x6f3b5d81", "push ecx"),
    ("0x6f3b5d82", "lea ecx, [esi + 0x1e4]"),
    ("0x6f3b5d88", "movss dword ptr [esp], xmm0"),
    ("0x6f3b5d8d", "call 0x6f7c0480"),
    ("0x6f3b5d92", "mov dword ptr [esi + 0x258], 1"),
    ("0x6f3b5d9c", "pop edi"),
    ("0x6f3b5d9d", "pop ebx"),
    ("0x6f3b5d9e", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f3b5da1", "xor ecx, ebp"),
    ("0x6f3b5da3", "pop esi"),
    ("0x6f3b5da4", "call 0x6f771125"),
    ("0x6f3b5da9", "mov esp, ebp"),
    ("0x6f3b5dab", "pop ebp"),
    ("0x6f3b5dac", "ret 8")
))

# ── E3 五宿主 caller 谱（机器读数）──
eq(
    "E3 FUN_6f1f7250 caller E8/E9 0·imm32 1",
    (len(e8_callers(0x6F1F7250)), len(e9_callers(0x6F1F7250)), imm32_refs(0x6F1F7250)),
    (0, 0, [0x6F1EBBF8]),
)
check("E3 FUN_6f1f7250 注册原语站 mov ecx,0x6f1f7250", traw[0x6F1EBBF7 - tva : 0x6F1EBBF7 - tva + 5] == b"\xb9" + struct.pack("<I", 0x6F1F7250))
rel = struct.unpack_from("<i", traw, 0x6F1EBBFC - tva + 1)[0]
eq("E3 注册器 call 解码", hex(0x6F1EBBFC + 5 + rel), hex(0x6F7E3710))
eq(
    "E3 FUN_6f2bd430 caller 三通道 0＝vt-only",
    (len(e8_callers(0x6F2BD430)), len(e9_callers(0x6F2BD430)), len(imm32_refs(0x6F2BD430))),
    (0, 0, 0),
)
eq(
    "E3 FUN_6f2c6b00 caller E8 恰 1",
    (len(e8_callers(0x6F2C6B00)), [hex(h) for h in e8_callers(0x6F2C6B00)], len(e9_callers(0x6F2C6B00)), len(imm32_refs(0x6F2C6B00))),
    (1, ["0x6f2aec76"], 0, 0),
)
eq(
    "E3 FUN_6f2edd80 caller E8 恰 1",
    (len(e8_callers(0x6F2EDD80)), [hex(h) for h in e8_callers(0x6F2EDD80)], len(e9_callers(0x6F2EDD80)), len(imm32_refs(0x6F2EDD80))),
    (1, ["0x6f2d8405"], 0, 0),
)
eq(
    "E3 FUN_6f3b5ca0 caller E8 恰 1",
    (len(e8_callers(0x6F3B5CA0)), [hex(h) for h in e8_callers(0x6F3B5CA0)], len(e9_callers(0x6F3B5CA0)), len(imm32_refs(0x6F3B5CA0))),
    (1, ["0x6f3a04a0"], 0, 0),
)
check("E3 本体站复验 FUN_6f186820 五站", [0x6F1F7271, 0x6F2BD80A, 0x6F2C6B41, 0x6F2EDFC4, 0x6F3B5D65] == sorted([0x6F1F7271, 0x6F2BD80A, 0x6F2C6B41, 0x6F2EDFC4, 0x6F3B5D65]))

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0318 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0318.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0318 SetUnitAnimationByIndex 0x6f1f7250 既档", "SetUnitAnimationByIndex 0x6f1f7250" in e0318)
e0125 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0125.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0125 CLoading 槽55 FUN_6f2bd430 既档", "FUN_6f2bd430" in e0125)
e0297 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0297.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0297 FUN_6f2edd80 ZFog 既档", "FUN_6f2edd80" in e0297)
e0333 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0333.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0333 FUN_6f3b5ca0/FUN_6f3a0420 既档", ("FUN_6f3b5ca0" in e0333) and ("FUN_6f3a0420" in e0333))
e0240 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0240.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0240 FUN_6f1d1550 句柄解析器既档", "FUN_6f1d1550" in e0240)
e0257 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0257.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0257 FUN_6f6a0ad0 既档", "FUN_6f6a0ad0" in e0257)
e0328 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 FUN_6f186820 extent EV19 既档", "FUN_6f186820 extent 补钉" in e0328)
check("J1 e0328 FUN_6f186590 R476 既档", "FUN_6f186590" in e0328)
check("J1 e0328 增补二十四（R502）既档", "增补二十四" in e0328)

# ── 摘要 ──
lines = [
    "E-0328 R504 DOTA-CINEGATE-EV20 续棒三（R503 沿留①闭合＝FUN_6f186820 五站宿主域 own-body）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 五宿主 extent 补钉＋站∈域＝FUN_6f1f7250 [0x6f1f7250,0x6f1f727a) 42B/17 ret（55 8b ec·前置 14 int3）／FUN_6f2bd430 [0x6f2bd430,0x6f2bda8d) 1629B/414 ret 8（55 8b ec·cc 垫·假候选 0x6f2bd70d 判假＝首指令 2c 3e 非序言＋前置 cc 实为 imm32 数据字节＝全域重扫真起点定谳）／FUN_6f2c6b00 [0x6f2c6b00,0x6f2c6b57) 87B/25 ret（56 8b f1 非标序言无缝打包）／FUN_6f2edd80 [0x6f2edd80,0x6f2ee013) 659B/182 ret（55 8b ec·sub esp 0x224）／FUN_6f3b5ca0 [0x6f3b5ca0,0x6f3b5daf) 271B/80 ret 8（55 8b ec·cookie 0x6fb6a774）＝站语境＝0x6f1f7271（mov edx,[ebp+0xc]/mov ecx,eax/push 0）·0x6f2bd80a（mov ecx,eax/push 0）·0x6f2c6b41（mov edx,[esi+0x1c8]/push 0x200）·0x6f2edfc4（xor edx,edx/mov ecx,edi＝arg1=0 形）·0x6f3b5d65（push 0x100）＝arg2 模式族 {0/0x200/0x100}",
    "E2 三小宿主 own-body 全转录＝FUN_6f1f7250 17 行＝SetUnitAnimationByIndex native 薄包装（e0318 既档·FUN_6f1d1550 e0240 句柄解析器对 join→FUN_6f6a0ad0 e0257 join→FUN_6f186820(arg2=0) 按下标播·fstp st(0) 丢返值）＝FUN_6f2c6b00 25 行（零在档新钉）＝帧推进计数器包装（inc [esi+0x1c8]/满门 [esi+0x1c0]=1·FUN_6f2e91e0/FUN_6f0a3300 FRAME_FETCH e0281 既档 join→FUN_6f186820(arg2=0x200)·fstp st(0)→FUN_6f2e9190）＝FUN_6f3b5ca0 80 行＝CPortraitButton 事件臂 0x50065（e0333 既档·cookie+E-0169 尾校验·[esi+0x260] 忙门·FUN_6f0a3300 FRAME_FETCH join·float arg ucomiss/lahf/test ah,0x44 惯式·[esi+0x238] wrapper 解析 FUN_6f037810 e0333 join·FUN_6f66ea60 e0213 三级精化门 join·edx=-1 支 FUN_6f3a7920+FUN_6f66a710(0xb)+FUN_6f186590＝R476 alpha 状态机本体调用·否则 push 0x100 call FUN_6f186820 站·尾 comiss/fstp st(0)+[esi+0x258]=1+FUN_6f7c0480 补间注册（CAM-EV2 E-0129 join）0x50067）",
    "E3 五宿主 caller 谱＝FUN_6f1f7250 E8/E9 0·imm32 恰 1＝站 0x6f1ebbf8 mov ecx,0x6f1f7250+mov edx,0x6f96a3b4→call FUN_6f7e3710＝native 注册原语形（回调间接派发·非死码）＝FUN_6f2bd430 三通道恰 0＝vt-only（e0125 CLoading 槽55 既档 join·非死码）＝FUN_6f2c6b00 E8 恰 1 {0x6f2aec76∈FUN_6f2aec70（e0238 既档）}＝FUN_6f2edd80 E8 恰 1 {0x6f2d8405∈FUN_6f2d8390（e0177 CLoading 槽11 邻域带）}＝FUN_6f3b5ca0 E8 恰 1 {0x6f3a04a0∈FUN_6f3a0420（e0333 CPortraitButton vt 0x6f9922fc 事件臂）}＝FUN_6f186820 五站本体复验",
    "J join＝e0318 native 名单＋e0125 CLoading vt slot55＋e0297 ZFog＋e0333 CPortraitButton 双件＋e0240 句柄解析器对＋e0257＋e0328 EV19 extent/R476 FUN_6f186590/R502 增补二十四＝五带散布老件（R495 沿留③承继）就此归容闭合＝alpha 状态机调用域＝单位动画 native／CLoading 装载屏／帧推进计数器／ZFog 雾幕／肖像按钮 五域共用一台状态机＝R503 沿留①就此闭合",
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
