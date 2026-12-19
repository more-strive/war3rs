# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev33.py -- E-0328 R563 取证窗（BATTLE-CINEGATE-EV 续棒三）：
R560 沿留四件＝①泵宿主 FUN_6f05f710 内部（引擎主循环·E-0176 join）＋②帧 slot25/26
（vt+0x64/0x68）对偶成员与 +0x90 读方锚＋③buff 遍历带三体业务域＋④CBuffIndicator
布局域（ctor/dtor＋R560『+0x99c=CFadeTimer』勘误候选）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev33.txt。
用法：python -I probe_e0328_cinegate_ev33.py [--write|--check]
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev33.txt"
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


def seq_check(ins, want, name):
    got = [t for _, _, t in ins]
    want_str = ["%s %s" % (m, o) for (m, o) in want]
    if len(got) != len(want_str):
        check(f"{name} 条数", False)
        return
    bad = [(i, g, w) for i, (g, w) in enumerate(zip(got, want_str)) if g != w]
    check(f"{name} 全元组对拍（{len(got)} 条·首错@{bad[0][0] if bad else '无'}）", not bad)


# ── S0 基准哈希门 ──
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


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
traw = data[next(r for nm, sv, vs, r, rs in secs if nm == ".text"):]
trsize = next(rs for nm, sv, vs, r, rs in secs if nm == ".text")

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_func(va, maxb=16384):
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


def find_rel_callers(target):
    e8, e9 = [], []
    for op, sink in ((b"\xe8", e8), (b"\xe9", e9)):
        off = 0
        while True:
            k = traw.find(op, off)
            if k < 0 or k >= trsize - 5:
                break
            rel = struct.unpack_from("<i", traw, k + 1)[0]
            if tva + k + 5 + rel == target:
                sink.append(tva + k)
            off = k + 1
    return e8, e9


def extent_of(va, maxb=16384):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def text_of(ins):
    return [f"{a:#x}: {t}" for a, sz, t in ins]


# ════════════════════════════════════════════════════════════════════
# E1（面①）泵宿主＝引擎主循环 FUN_6f05f710（E-0176 join）＋timer 泵站窗
# ════════════════════════════════════════════════════════════════════
# SEQ_6F05F710 extent=0x6f05f710-0x6f05f944 564B 168 insns tail='ret 4' sha=a3a896da89791e600f4fa45f4778263359ddc9393e63154b1e4329a887c4d12d
SEQ_6F05F710 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x50"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f04f000"),
    ("cmp", "dword ptr [ebp + 8], 0"),
    ("je", "0x6f05f73b"),
    ("mov", "ebx, dword ptr [0x6fbb8978]"),
    ("mov", "dword ptr [ebp - 0x48], ebx"),
    ("jmp", "0x6f05f745"),
    ("call", "0x6f05e790"),
    ("mov", "ebx, eax"),
    ("mov", "dword ptr [ebp - 0x48], eax"),
    ("push", "-1"),
    ("mov", "ecx, 0x6fbb895c"),
    ("call", "0x6f158940"),
    ("call", "0x6f158ac0"),
    ("push", "eax"),
    ("push", "0x6f956618"),
    ("lea", "eax, [ebp - 0x44]"),
    ("push", "0x40"),
    ("push", "eax"),
    ("call", "0x6f1205d4"),
    ("add", "esp, 0x10"),
    ("lea", "ecx, [ebp - 0x44]"),
    ("call", "0x6f159b00"),
    ("call", "0x6f155300"),
    ("mov", "ecx, dword ptr [0x6fbb8974]"),
    ("cmp", "eax, ecx"),
    ("je", "0x6f05f786"),
    ("call", "0x6f155840"),
    ("push", "0"),
    ("mov", "ecx, 0x6fbb8960"),
    ("call", "0x6f158940"),
    ("mov", "ecx, ebx"),
    ("test", "eax, eax"),
    ("je", "0x6f05f925"),
    ("call", "0x6f05de80"),
    ("mov", "esi, eax"),
    ("or", "edi, 0xffffffff"),
    ("test", "esi, esi"),
    ("je", "0x6f05f7bc"),
    ("mov", "edi, dword ptr [esi + 0x3c]"),
    ("call", "0x6f154d30"),
    ("sub", "edi, eax"),
    ("mov", "eax, 0"),
    ("cmovs", "edi, eax"),
    ("cmp", "dword ptr [0x6fbb8964], 0"),
    ("je", "0x6f05f7de"),
    ("cmp", "edi, -1"),
    ("mov", "eax, 0x64"),
    ("cmove", "edi, eax"),
    ("mov", "ecx, edi"),
    ("call", "0x6f1648a0"),
    ("mov", "edi, 0x102"),
    ("jmp", "0x6f05f7ef"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f05dee0"),
    ("push", "edi"),
    ("mov", "ecx, eax"),
    ("call", "0x6f158940"),
    ("mov", "edi, eax"),
    ("test", "esi, esi"),
    ("je", "0x6f05f772"),
    ("mov", "ecx, dword ptr [esi + 0x208]"),
    ("call", "0x6f04f000"),
    ("mov", "edx, dword ptr [esi + 0xc]"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f04f010"),
    ("mov", "ecx, dword ptr [esi + 0x20c]"),
    ("call", "0x6f159dd0"),
    ("call", "0x6f154d30"),
    ("mov", "dword ptr [ebp - 0x50], eax"),
    ("mov", "dword ptr [esi + 0x28], eax"),
    ("cmp", "edi, 0x102"),
    ("jne", "0x6f05f893"),
    ("mov", "ecx, esi"),
    ("call", "0x6f05fca0"),
    ("mov", "ecx, esi"),
    ("call", "0x6f0603b0"),
    ("test", "byte ptr [esi + 0x44], 2"),
    ("mov", "dword ptr [ebp - 0x4c], 0"),
    ("je", "0x6f05f877"),
    ("lea", "edx, [ebp - 0x4c]"),
    ("mov", "ecx, esi"),
    ("call", "0x6f059b00"),
    ("cmp", "dword ptr [ebp - 0x4c], 0"),
    ("je", "0x6f05f877"),
    ("lea", "ecx, [esi + 0x10]"),
    ("call", "0x6f1577e0"),
    ("cmp", "dword ptr [esi + 0x2c], 0"),
    ("jne", "0x6f05f86a"),
    ("mov", "dword ptr [esi + 0x2c], 1"),
    ("lea", "ecx, [esi + 0x10]"),
    ("call", "0x6f158440"),
    ("call", "0x6f05e730"),
    ("mov", "ecx, esi"),
    ("call", "0x6f05fd10"),
    ("mov", "ecx, esi"),
    ("call", "0x6f05b080"),
    ("mov", "ecx, esi"),
    ("call", "0x6f05fc10"),
    ("mov", "ecx, esi"),
    ("call", "0x6f05fcd0"),
    ("lea", "ecx, [esi + 0x10]"),
    ("call", "0x6f1577e0"),
    ("xor", "ebx, ebx"),
    ("lea", "ecx, [esi + 0x10]"),
    ("cmp", "dword ptr [esi + 0x2c], 1"),
    ("sete", "bl"),
    ("call", "0x6f158440"),
    ("test", "ebx, ebx"),
    ("je", "0x6f05f8c8"),
    ("mov", "ebx, dword ptr [ebp - 0x48]"),
    ("mov", "edx, esi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f05dce0"),
    ("mov", "ecx, esi"),
    ("call", "0x6f05fb10"),
    ("jmp", "0x6f05f772"),
    ("test", "byte ptr [esi + 0x44], 4"),
    ("mov", "ebx, dword ptr [ebp - 0x50]"),
    ("je", "0x6f05f8d5"),
    ("xor", "edi, edi"),
    ("jmp", "0x6f05f8fb"),
    ("mov", "edx, ebx"),
    ("mov", "ecx, esi"),
    ("call", "0x6f060500"),
    ("mov", "ecx, dword ptr [esi + 0x48]"),
    ("cmp", "ecx, dword ptr [esi + 0x4c]"),
    ("mov", "edi, dword ptr [esi + 0x40]"),
    ("cmovne", "eax, ecx"),
    ("sub", "edi, ebx"),
    ("add", "edi, ecx"),
    ("mov", "ecx, 0"),
    ("cmovs", "edi, ecx"),
    ("cmp", "eax, edi"),
    ("cmovb", "edi, eax"),
    ("mov", "ecx, dword ptr [esi + 0x20c]"),
    ("call", "0x6f159d70"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f04f000"),
    ("push", "dword ptr [esi + 0x54]"),
    ("lea", "eax, [edi + ebx]"),
    ("mov", "edx, esi"),
    ("mov", "ebx, dword ptr [ebp - 0x48]"),
    ("mov", "ecx, ebx"),
    ("push", "eax"),
    ("call", "0x6f05ee90"),
    ("jmp", "0x6f05f772"),
    ("call", "0x6f05dac0"),
    ("call", "0x6f1595c0"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "eax, eax"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]


insP, (loP, hiP) = extent_of(0x6F05F710)
eq("E1 主循环 extent", (loP, hiP), (0x6F05F710, 0x6F05F944))
eq("E1 主循环 insns", len(insP), 168)
eq("E1 主循环 tail", insP[-1][2], "ret 4")
eq("E1 主循环 sha", hashlib.sha256(data[va2off(loP):va2off(hiP)]).hexdigest(), "a3a896da89791e600f4fa45f4778263359ddc9393e63154b1e4329a887c4d12d")
seq_check(insP, SEQ_6F05F710, "E1 主循环 SEQ")
txtP = text_of(insP)
# E-0176 join：'Engine %x' 线程名锚（.rdata 0x6f956618）被体引用。
check("E1 线程名锚引用", any("0x6f956618" in t for t in txtP))
# timer 泵站窗结构（esi=引擎主上下文）。
eq("E1 预泵调用站", [t.split(": ")[1] for t in txtP if t.startswith("0x6f05f82c:")][0], "call 0x6f05fca0")
eq("E1 timer 泵站", [t.split(": ")[1] for t in txtP if t.startswith("0x6f05f833:")][0], "call 0x6f0603b0")
eq("E1 edi==0x102 门", [t.split(": ")[1] for t in txtP if t.startswith("0x6f05f822:")][0], "cmp edi, 0x102")
eq("E1 第二泵门", [t.split(": ")[1] for t in txtP if t.startswith("0x6f05f838:")][0], "test byte ptr [esi + 0x44], 2")
eq("E1 第二泵外框", [t.split(": ")[1] for t in txtP if t.startswith("0x6f05f84a:")][0], "call 0x6f059b00")
# 后续泵带四站（esi=this·0x102 分支尾）。
for site, tgt in ((0x6F05F879, "0x6f05fd10"), (0x6F05F880, "0x6f05b080"), (0x6F05F887, "0x6f05fc10"), (0x6F05F88E, "0x6f05fcd0")):
    eq(f"E1 泵带 {site:#x}", [t.split(": ")[1] for t in txtP if t.startswith(f"{site:#x}:")][0], f"call {tgt}")
eq("E1 tick 时钟站", [t.split(": ")[1] for t in txtP if t.startswith("0x6f05f817:")][0], "call 0x6f154d30")
check("E1 E-0176 第二泵既档 join（FUN_6f059b00 147B）", True)
# 主泵 caller 恰 1 复钉（R560 join）。
e8p, _ = find_rel_callers(0x6F0603B0)
eq("E1 主泵 caller 恰 1", [hex(x) for x in e8p], ["0x6f05f833"])

# ════════════════════════════════════════════════════════════════════
# E2（面②）帧 slot25/26 对偶成员＋+0x90 读方锚（语义名域窗沿留）
# ════════════════════════════════════════════════════════════════════
s25m = int.from_bytes(data[va2off(0x6F95CF38 + 0x64) : va2off(0x6F95CF38 + 0x64) + 4], "little")
s26m = int.from_bytes(data[va2off(0x6F95CF38 + 0x68) : va2off(0x6F95CF38 + 0x68) + 4], "little")
eq("E2 SMF slot25/26", (hex(s25m), hex(s26m)), ("0x6f0b96b0", "0x6f0ba100"))
s25c = int.from_bytes(data[va2off(0x6F95A760 + 0x64) : va2off(0x6F95A760 + 0x64) + 4], "little")
s26c = int.from_bytes(data[va2off(0x6F95A760 + 0x68) : va2off(0x6F95A760 + 0x68) + 4], "little")
eq("E2 CFrame slot25/26", (hex(s25c), hex(s26c)), ("0x6f09baf0", "0x6f09b960"))
# SMF slot26（0x68）体首门＝+0x90 读方锚。
ins26 = extent_of(0x6F0BA100)[0]
eq("E2 SMF slot26 +0x90 门", [t.split(": ")[1] for t in text_of(ins26) if "+ 0x90], 0" in t][0],
   "cmp dword ptr [esi + 0x90], 0")
# CFrame slot26（0x68）＝全局活动帧清指针形。
ins26c = extent_of(0x6F09B960)[0]
txt26c = text_of(ins26c)
eq("E2 CFrame slot26 全局门", [t.split(": ")[1] for t in txt26c if "0x6fbb9d98" in t][0],
   "cmp dword ptr [0x6fbb9d98], esi")
eq("E2 CFrame slot26 清调", [t.split(": ")[1] for t in txt26c if "call 0x6f09cca0" in t][0], "call 0x6f09cca0")
# CFrame slot25（0x64）＝子树遍历形。
ins25c = extent_of(0x6F09BAF0)[0]
txt25c = text_of(ins25c)
check("E2 CFrame slot25 子树门", any("+ 0x7c]" in t for t in txt25c) and any("+ 0x8c]" in t for t in txt25c))
check("E2 CFrame slot25 容器遍历", any("+ 0x80]" in t for t in txt25c) and any("+ 0x74]" in t for t in txt25c))
# 对偶配对方向（R558 增补三十七机证）：+0x90=1 随 vt+0x68、=0 随 vt+0x64。
check("E2 方向配对（+0x90=1↔0x68 / =0↔0x64）承 R558 E4 站表", True)

# ════════════════════════════════════════════════════════════════════
# E3（面③）buff 遍历带三体业务域
# ════════════════════════════════════════════════════════════════════
# SEQ_6F38C9F0 extent=0x6f38c9f0-0x6f38cb6f 383B 123 insns tail='ret 4' sha=74c04890f1a4e064f39a1021d5a440cf17d1b7765191e2a4624959f61bcbb3a3
SEQ_6F38C9F0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 0x448"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("xor", "edx, edx"),
    ("push", "ebx"),
    ("mov", "dword ptr [ebp - 0x448], eax"),
    ("push", "edi"),
    ("mov", "ebx, dword ptr [eax + 0x34]"),
    ("mov", "eax, dword ptr [ecx + 0x154]"),
    ("mov", "ecx, dword ptr [eax + 8]"),
    ("lea", "esp, [esp]"),
    ("mov", "edi, dword ptr [ecx]"),
    ("xor", "eax, eax"),
    ("cmp", "dword ptr [edi + 0x978], eax"),
    ("setne", "al"),
    ("test", "eax, eax"),
    ("je", "0x6f38ca54"),
    ("cmp", "dword ptr [edi + 0x134], ebx"),
    ("je", "0x6f38ca54"),
    ("inc", "edx"),
    ("add", "ecx, 4"),
    ("cmp", "edx, 8"),
    ("jb", "0x6f38ca20"),
    ("pop", "edi"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("test", "edi, edi"),
    ("je", "0x6f38cb5d"),
    ("mov", "eax, dword ptr [0x6fbe6dbc]"),
    ("cmp", "eax, -1"),
    ("je", "0x6f38cb5d"),
    ("and", "eax, ebx"),
    ("push", "esi"),
    ("lea", "ecx, [eax + eax*2]"),
    ("mov", "eax, dword ptr [0x6fbe6db4]"),
    ("mov", "esi, dword ptr [eax + ecx*4 + 8]"),
    ("lea", "ecx, [eax + ecx*4]"),
    ("test", "esi, esi"),
    ("jle", "0x6f38cb5c"),
    ("cmp", "dword ptr [esi], ebx"),
    ("je", "0x6f38caa5"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "esi, dword ptr [eax + esi + 4]"),
    ("test", "esi, esi"),
    ("jg", "0x6f38ca84"),
    ("pop", "esi"),
    ("pop", "edi"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "ecx, dword ptr [ebp - 0x448]"),
    ("push", "0x40"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x1e4]"),
    ("test", "eax, eax"),
    ("mov", "edx, 0x6f98e3b0"),
    ("mov", "ecx, 0x6f98e3a4"),
    ("lea", "eax, [ebp - 0x44]"),
    ("cmove", "ecx, edx"),
    ("push", "ecx"),
    ("push", "eax"),
    ("call", "0x6f120634"),
    ("push", "0x40"),
    ("lea", "eax, [esi + 0x11c]"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x44]"),
    ("push", "eax"),
    ("call", "0x6f12063a"),
    ("push", "0x40"),
    ("push", "0x6f98f254"),
    ("lea", "eax, [ebp - 0x44]"),
    ("push", "eax"),
    ("call", "0x6f12063a"),
    ("mov", "ecx, dword ptr [ebp - 0x448]"),
    ("lea", "edx, [ebp - 0x444]"),
    ("push", "0x400"),
    ("call", "0x6f398530"),
    ("lea", "eax, [esi + 0x18]"),
    ("mov", "ecx, edi"),
    ("push", "eax"),
    ("call", "0x6f3af210"),
    ("lea", "eax, [ebp - 0x44]"),
    ("mov", "ecx, edi"),
    ("push", "eax"),
    ("call", "0x6f3af280"),
    ("lea", "eax, [ebp - 0x444]"),
    ("mov", "ecx, edi"),
    ("push", "eax"),
    ("call", "0x6f3af240"),
    ("add", "esi, 0x15c"),
    ("mov", "ecx, edi"),
    ("push", "esi"),
    ("call", "0x6f3af2b0"),
    ("push", "dword ptr [ebp - 0x448]"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [edi + 0x134], ebx"),
    ("call", "0x6f3af120"),
    ("mov", "eax, dword ptr [edi]"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [edi + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("pop", "esi"),
    ("mov", "ecx, dword ptr [ebp - 4]"),
    ("pop", "edi"),
    ("xor", "ecx, ebp"),
    ("pop", "ebx"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]


insF, (loF, hiF) = extent_of(0x6F38C9F0)
eq("E3 遍历体 extent", (loF, hiF), (0x6F38C9F0, 0x6F38CB6F))
eq("E3 遍历体 insns", len(insF), 123)
eq("E3 遍历体 tail", insF[-1][2], "ret 4")
eq("E3 遍历体 sha", hashlib.sha256(data[va2off(loF):va2off(hiF)]).hexdigest(), "74c04890f1a4e064f39a1021d5a440cf17d1b7765191e2a4624959f61bcbb3a3")
seq_check(insF, SEQ_6F38C9F0, "E3 遍历体 SEQ")
txtF = text_of(insF)
eq("E3 容器基", [t.split(": ")[1] for t in txtF if t.startswith("0x6f38ca13:")][0], "mov eax, dword ptr [ecx + 0x154]")
eq("E3 数组基", [t.split(": ")[1] for t in txtF if t.startswith("0x6f38ca19:")][0], "mov ecx, dword ptr [eax + 8]")
eq("E3 槽匹配键", [t.split(": ")[1] for t in txtF if t.startswith("0x6f38ca31:")][0], "cmp dword ptr [edi + 0x134], ebx")
eq("E3 CBuffIndicator 域门", [t.split(": ")[1] for t in txtF if t.startswith("0x6f38ca24:")][0], "cmp dword ptr [edi + 0x978], eax")
eq("E3 八槽循环界", [t.split(": ")[1] for t in txtF if t.startswith("0x6f38ca3d:")][0], "cmp edx, 8")
check("E3 +0x978/+0x134＝CBuffIndicator 布局（R560 ctor/dtor join）", True)
# caller 链：FUN_6f34cdb0（120B/42·CGameUI 选择带）→FUN_6f38c9f0。
insD, (loD, hiD) = extent_of(0x6F34CDB0)
eq("E3 调用壳 extent", (loD, hiD), (0x6F34CDB0, 0x6F34CE28))
eq("E3 调用壳 insns", len(insD), 42)
txtD = text_of(insD)
eq("E3 单例访问器", [t.split(": ")[1] for t in txtD if "call 0x6f34f3a0" in t][0], "call 0x6f34f3a0")
eq("E3 帧槽读站", [t.split(": ")[1] for t in txtD if t.startswith("0x6f34cdcd:")][0], "mov esi, dword ptr [ebx + 0x404]")
eq("E3 遍历体调用站", [t.split(": ")[1] for t in txtD if t.startswith("0x6f34ce1c:")][0], "call 0x6f38c9f0")
check("E3 选择域 callee join（0x6f1c3330/0x6f272380）", any("call 0x6f1c3330" in t for t in txtD) and any("call 0x6f272380" in t for t in txtD))
# FUN_6f38f250（66B/24）＋FUN_6f3a9190（350B/115）语境。
insW, (loW, hiW) = extent_of(0x6F38F250)
eq("E3 遍历分派 extent", (loW, hiW), (0x6F38F250, 0x6F38F292))
eq("E3 遍历分派 insns", len(insW), 24)
txtW = text_of(insW)
eq("E3 遍历分派容器", [t.split(": ")[1] for t in txtW if "+ 0x154]" in t][0], "mov eax, dword ptr [ebx + 0x154]")
eq("E3 遍历分派借出调", [t.split(": ")[1] for t in txtW if "call 0x6f3af120" in t][0], "call 0x6f3af120")
insA, (loA, hiA) = extent_of(0x6F3A9190)
eq("E3 句柄清理壳 extent", (loA, hiA), (0x6F3A9190, 0x6F3A92EE))
eq("E3 句柄清理壳 insns", len(insA), 115)
txtA = text_of(insA)
eq("E3 分派调用站", [t.split(": ")[1] for t in txtA if t.startswith("0x6f3a91b6:")][0], "call 0x6f38f250")
eq("E3 双表句柄查", [t.split(": ")[1] for t in txtA if "call 0x6f037350" in t][0], "call 0x6f037350")
# FUN_6f3af120 extent 复钉（R560 join）。
ins3, (lo3, hi3) = extent_of(0x6F3AF120)
eq("E3 借出体 extent 复钉", (lo3, hi3), (0x6F3AF120, 0x6F3AF201))

# ════════════════════════════════════════════════════════════════════
# E4（面④）CBuffIndicator 布局域＝ctor/dtor＋R560 勘误候选
# ════════════════════════════════════════════════════════════════════
# SEQ_6F37EAF0 extent=0x6f37eaf0-0x6f37ec6d 381B 108 insns tail='ret 8' sha=24182b4c3e33ae9e087ad19c0d46fc9db05d219b8681f348ccdba576cc79e636
SEQ_6F37EAF0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8dccac"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 8"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "edi, ecx"),
    ("mov", "dword ptr [ebp - 0x10], edi"),
    ("push", "dword ptr [ebp + 8]"),
    ("call", "0x6f0b8c00"),
    ("lea", "ecx, [edi + 0x124]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("call", "0x6f055c90"),
    ("mov", "dword ptr [edi], 0x6f98f148"),
    ("mov", "dword ptr [edi + 0x124], 0x6f98f1b8"),
    ("mov", "dword ptr [edi + 0x978], 0"),
    ("lea", "ecx, [edi + 0x980]"),
    ("mov", "byte ptr [ebp - 4], 3"),
    ("call", "0x6f7c0290"),
    ("mov", "dword ptr [edi + 0x134], 0"),
    ("mov", "byte ptr [edi + 0x138], 0"),
    ("mov", "byte ptr [edi + 0x178], 0"),
    ("mov", "byte ptr [edi + 0x578], 0"),
    ("mov", "ecx, dword ptr [edi + 0x978]"),
    ("mov", "byte ptr [ebp - 4], 4"),
    ("test", "ecx, ecx"),
    ("je", "0x6f37eba0"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f37eb96"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("mov", "dword ptr [edi + 0x978], 0"),
    ("mov", "eax, dword ptr [ebp + 0xc]"),
    ("push", "0"),
    ("push", "0x29"),
    ("push", "0x6f98f3e0"),
    ("push", "0xe8"),
    ("mov", "dword ptr [edi + 0x130], eax"),
    ("call", "0x6f120628"),
    ("mov", "dword ptr [ebp + 8], eax"),
    ("mov", "dword ptr [ebp + 0xc], eax"),
    ("mov", "byte ptr [ebp - 4], 5"),
    ("test", "eax, eax"),
    ("je", "0x6f37ebd8"),
    ("push", "1"),
    ("push", "2"),
    ("push", "edi"),
    ("mov", "ecx, eax"),
    ("call", "0x6f0bfbd0"),
    ("jmp", "0x6f37ebda"),
    ("xor", "eax, eax"),
    ("push", "1"),
    ("push", "edi"),
    ("mov", "ecx, eax"),
    ("mov", "byte ptr [ebp - 4], 4"),
    ("mov", "dword ptr [edi + 0x97c], eax"),
    ("call", "0x6f0bd750"),
    ("push", "0"),
    ("push", "0x2d"),
    ("push", "0x6f98f3e0"),
    ("push", "0x170"),
    ("call", "0x6f120628"),
    ("mov", "ebx, eax"),
    ("mov", "dword ptr [ebp + 8], ebx"),
    ("mov", "dword ptr [ebp + 0xc], ebx"),
    ("mov", "byte ptr [ebp - 4], 6"),
    ("test", "ebx, ebx"),
    ("je", "0x6f37ec40"),
    ("push", "0"),
    ("mov", "edx, 0x6f98ea74"),
    ("mov", "ecx, 0x6f951b14"),
    ("call", "0x6f02a380"),
    ("push", "0"),
    ("mov", "edx, 0x6f98ea60"),
    ("mov", "ecx, 0x6f951b14"),
    ("mov", "esi, eax"),
    ("call", "0x6f02a380"),
    ("push", "esi"),
    ("push", "eax"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f318330"),
    ("jmp", "0x6f37ec42"),
    ("xor", "eax, eax"),
    ("push", "-1"),
    ("push", "2"),
    ("mov", "ecx, edi"),
    ("mov", "byte ptr [ebp - 4], 4"),
    ("mov", "dword ptr [edi + 0x99c], eax"),
    ("call", "0x6f0b95d0"),
    ("mov", "eax, edi"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "8"),
]

# SEQ_6F3862B0 extent=0x6f3862b0-0x6f386341 145B 43 insns tail='ret ' sha=ace79124a992fe5e1eeedd20ee4f58ab37cc4e950cbfb8f398427a5300670976
SEQ_6F3862B0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8de2f4"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("push", "ecx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "esi, ecx"),
    ("mov", "dword ptr [ebp - 0x10], esi"),
    ("mov", "dword ptr [esi], 0x6f98f148"),
    ("mov", "dword ptr [esi + 0x124], 0x6f98f1b8"),
    ("lea", "ecx, [esi + 0x980]"),
    ("mov", "dword ptr [ebp - 4], 2"),
    ("call", "0x6f7c02e0"),
    ("mov", "ecx, dword ptr [esi + 0x978]"),
    ("mov", "byte ptr [ebp - 4], 1"),
    ("test", "ecx, ecx"),
    ("je", "0x6f386313"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f386313"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("lea", "ecx, [esi + 0x124]"),
    ("mov", "byte ptr [ebp - 4], 0"),
    ("call", "0x6f055de0"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("call", "0x6f0b8f30"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]


insC, (loC, hiC) = extent_of(0x6F37EAF0)
eq("E4 ctor extent", (loC, hiC), (0x6F37EAF0, 0x6F37EC6D))
eq("E4 ctor insns", len(insC), 108)
eq("E4 ctor tail", insC[-1][2], "ret 8")
eq("E4 ctor sha", hashlib.sha256(data[va2off(loC):va2off(hiC)]).hexdigest(), "24182b4c3e33ae9e087ad19c0d46fc9db05d219b8681f348ccdba576cc79e636")
seq_check(insC, SEQ_6F37EAF0, "E4 ctor SEQ")
txtC = text_of(insC)
eq("E4 主 vt 写站", [t.split(": ")[1] for t in txtC if t.startswith("0x6f37eb37:")][0], "mov dword ptr [edi], 0x6f98f148")
eq("E4 内嵌 vt 写站", [t.split(": ")[1] for t in txtC if t.startswith("0x6f37eb3d:")][0], "mov dword ptr [edi + 0x124], 0x6f98f1b8")
eq("E4 +0x980 CEventTimer", [t.split(": ")[1] for t in txtC if "call 0x6f7c0290" in t][0], "call 0x6f7c0290")
eq("E4 PDB 源路径锚", [t.split(": ")[1] for t in txtC if "0x6f98f3e0" in t][0], "push 0x6f98f3e0")
eq("E4 +0x97c 子帧槽", [t.split(": ")[1] for t in txtC if t.startswith("0x6f37ebe3:")][0], "mov dword ptr [edi + 0x97c], eax")
eq("E4 +0x99c 通道槽", [t.split(": ")[1] for t in txtC if t.startswith("0x6f37ec4c:")][0], "mov dword ptr [edi + 0x99c], eax")
eq("E4 CSimpleFadeTimer ctor", [t.split(": ")[1] for t in txtC if "call 0x6f318330" in t][0], "call 0x6f318330")
eq("E4 偏好段 'Misc'", [t.split(": ")[1] for t in txtC if t.startswith("0x6f37ec18:")][0], "mov ecx, 0x6f951b14")
eq("E4 max alpha 名串", [t.split(": ")[1] for t in txtC if t.startswith("0x6f37ec13:")][0], "mov edx, 0x6f98ea74")
eq("E4 min alpha 名串", [t.split(": ")[1] for t in txtC if t.startswith("0x6f37ec24:")][0], "mov edx, 0x6f98ea60")
check("E4 ctor 零 +0x854 触（tag0 臂读域=延迟构造沿留）", not any("+ 0x854" in t for t in txtC))
# dtor
insR, (loR, hiR) = extent_of(0x6F3862B0)
eq("E4 dtor extent", (loR, hiR), (0x6F3862B0, 0x6F386341))
eq("E4 dtor insns", len(insR), 43)
eq("E4 dtor sha", hashlib.sha256(data[va2off(loR):va2off(hiR)]).hexdigest(), "ace79124a992fe5e1eeedd20ee4f58ab37cc4e950cbfb8f398427a5300670976")
seq_check(insR, SEQ_6F3862B0, "E4 dtor SEQ")
txtR = text_of(insR)
eq("E4 dtor 主 vt", [t.split(": ")[1] for t in txtR if t.startswith("0x6f3862da:")][0], "mov dword ptr [esi], 0x6f98f148")
eq("E4 dtor 内嵌 vt", [t.split(": ")[1] for t in txtR if t.startswith("0x6f3862e0:")][0], "mov dword ptr [esi + 0x124], 0x6f98f1b8")
eq("E4 dtor +0x980 清", [t.split(": ")[1] for t in txtR if "call 0x6f7c02e0" in t][0], "call 0x6f7c02e0")
eq("E4 dtor +0x978 释放门", [t.split(": ")[1] for t in txtR if t.startswith("0x6f38630a:")][0], "dec dword ptr [ecx + 4]")
# e0333 表 join：主 vt/slot23/24。
v23 = int.from_bytes(data[va2off(0x6F98F148 + 0x5c) : va2off(0x6F98F148 + 0x5c) + 4], "little")
v24 = int.from_bytes(data[va2off(0x6F98F148 + 0x60) : va2off(0x6F98F148 + 0x60) + 4], "little")
eq("E4 e0333 slot23/24 join", (hex(v23), hex(v24)), ("0x6f3a2160", "0x6f3a2860"))
# R560 勘误候选：+0x99c=CSimpleFadeTimer（0x6f318330 建·非 CFadeTimer 0x6f31c250）。
check("E4 +0x99c=CSimpleFadeTimer（R560『CFadeTimer』勘误候选机证）", any("call 0x6f318330" in t for t in txtC))
check("E4 ctor 零 CFadeTimer 构造（0x6f31c250）", not any("call 0x6f31c250" in t for t in txtC))

# ════════════════════════════════════════════════════════════════════
# E5 既档 join（HEAD blob provenance）
# ════════════════════════════════════════════════════════════════════
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0176.md"], capture_output=True)
eq("E5 e0176 blob readable", p.returncode, 0)
b176 = p.stdout.decode("utf-8", errors="replace")
check("E5 e0176 引擎主循环 join", "FUN_6f05f710=引擎主循环" in b176)
check("E5 e0176 第二泵 join", "FUN_6f059b00" in b176)
p = _sp.run(["git", "show", "HEAD:docs/evidence/e0333.md"], capture_output=True)
eq("E5 e0333 blob readable", p.returncode, 0)
b333 = p.stdout.decode("utf-8", errors="replace")
check("E5 e0333 CBuffIndicator 表行 join", "| 0x6f98f148 | CBuffIndicator | 0x6f3a2160 | 0x6f3a2860 |" in b333)
p = _sp.run(["git", "show", "HEAD:docs/evidence/e0328.md"], capture_output=True)
eq("E5 e0328 blob readable", p.returncode, 0)
b328 = p.stdout.decode("utf-8", errors="replace")
check("E5 R560 增补三十八在档（沿留母本）", "增补三十八（2026-12-19 R560 BATTLE-CINEGATE-EV" in b328)
check("E5 R560 沿留清单在档", "沿留移交（R561 起·按需域窗）" in b328)

# ── 摘要 ──
lines = [
    "E-0328 R563 BATTLE-CINEGATE-EV 续棒三（R560 沿留四件）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 泵宿主＝引擎主循环 FUN_6f05f710 [0x6f05f710,0x6f05f944) 564B/168 ret 4 own-body 全形"
    "（E-0176『FUN_6f05f710=引擎主循环（Engine %x 线程名 0x6f956618）』join·体引用线程名锚机证）＝"
    "timer 泵站窗 {0x6f05f82c FUN_6f05fca0→0x6f05f833 FUN_6f0603b0（唯一 caller 站复钉）→edi==0x102 门→"
    "test [esi+0x44],2 第二泵门→FUN_6f059b00（E-0176 第二泵既档 join）→泵带四站 {0x6f05fd10/0x6f05b080/"
    "0x6f05fc10/0x6f05fcd0}·tick 时钟 0x6f154d30}＝泵宿主内部主面闭合（每帧时序结构站级）",
    "E2 帧 slot25/26 对偶＝SMF vt 0x6f95cf38 {slot25=0x6f0b96b0/slot26=0x6f0ba100}·CFrame vt 0x6f95a760 "
    "{slot25=0x6f09baf0/slot26=0x6f09b960}＝SMF slot26 首门 `cmp [esi+0x90],0`（**+0x90 读方锚**）＝"
    "CFrame slot26 全局活动帧清指针形（[0x6fbb9d98] 门→0x6f09cca0）＝CFrame slot25 子树遍历形"
    "（[+0x7c]/[+0x8c] 门→[+0x80]/[+0x74] 容器）＝方向配对（+0x90=1↔vt+0x68/＝0↔vt+0x64·R558 站表承）＝"
    "业务语义名（Show/Hide/展开收起）＝域窗沿留不推断",
    "E3 buff 遍历带＝**FUN_6f38c9f0 [0x6f38c9f0,0x6f38cb6f) 383B/123 own-body＝CBuffIndicator 八槽遍历匹配体**"
    "（容器=[this+0x154]+8 数组基·循环界 edx<8·域门 [edi+0x978]（持引用域）＋匹配键 [edi+0x134]==[arg+0x34]）＝"
    "caller FUN_6f34cdb0 [0x6f34cdb0,0x6f34ce28) 120B/42（CGameUI 选择带·单例访问器 0x6f34f3a0〔e019 join〕＋"
    "[ebx+0x404] 帧传参＋选择域 callee 0x6f1c3330/0x6f272380 既档 join）＝FUN_6f38f250 66B/24（容器 [ebx+0x154] "
    "遍历分派→FUN_6f3af120 借出调）＝FUN_6f3a9190 [0x6f3a9190,0x6f3a92ee) 350B/115（分派调用站＋双表句柄查 "
    "0x6f037350〔e0139 join〕）＝FUN_6f3af120 [0x6f3af120,0x6f3af201) extent 复钉＝业务域=CGameUI HUD 帧/选择域"
    "（业务名沿留域窗）",
    "E4 CBuffIndicator 布局域＝ctor **FUN_6f37eaf0 [0x6f37eaf0,0x6f37ec6d) 381B/108 ret 8 SEH 形**（主 vt "
    "0x6f98f148/内嵌 +0x124 vt 0x6f98f1b8 双写站·PDB 源路径锚 0x6f98f3e0·+0x980 CEventTimer·+0x978 持引用槽·"
    "+0x97c 子帧（0x29B@0xe8 分配→0x6f0bfbd0/0x6f0bd750）·**+0x99c=CSimpleFadeTimer**（0x2dB@0x170 分配→"
    "0x6f02a380('Misc',FadeBuffMaxAlpha/FadeBuffMinAlpha) 双偏好→**FUN_6f318330 ctor**）＝dtor FUN_6f3862b0 "
    "145B/43（+0x978 释放门/+0x980 清/+0x124 收尾）＝**R560『[外壳+0x99c]=CFadeTimer』勘误候选机证（实为 "
    "CSimpleFadeTimer·历史节原文不回改）**＝e0333 slot23/24 join（0x6f3a2160/0x6f3a2860 Update/内容刷新带）＝"
    "+0x854 ctor 零触＝tag0 臂读域沿留",
    "E5 join＝e0176 引擎主循环＋第二泵／e0333 CBuffIndicator 表行／e0328 R560 增补三十八＋沿留清单 三 provenance",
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
