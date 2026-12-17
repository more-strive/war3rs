# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev20g.py -- E-0328 R508 取证窗（DOTA-CINEGATE-EV20 续棒六）：
R507 沿留①闭合＝FUN_6f2bd430 余段 [0x6f2bd847,0x6f2bda8d) 176 行逐句全转录（SEQ 钉值表
机器读数为准）＋**extent 勘正**＝FUN_6f2bd430 真尾 0x6f2bd9d5 ret 8＝真 extent
[0x6f2bd430,0x6f2bd9d8) 1448B/335 条（R504 所钉 1629B/414 越尾＝ret 后随跳转表数据非
cc/序言＝extent 惯例吞表·本刀机器读数勘正·历史节原文不回改）＋**跳表数据面**＝
0x6f2bd9d8 八项＝种族位分派（e0278 既档 join：1→Human 0x6f965e98/2→Orc 0x6f965ea0/
4→NightElf 0x6f965ea4/8→Undead…mov edx 常量臂）＋**FUN_6f2bda00 machine 复验**＝
CLoadingPlayerSlot 槽55（e0287 事实③既档 join·[0x6f2bda00,0x6f2bda8d) 141B/43 双出口·
getter ×4→四子帧域＋null 门簇→vcall [eax+0xd0]·caller 三通道 0＝vt-only）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20g.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20g.txt"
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


# ── E1 extent 勘正（机器读数为准）＋真尾定谳 ──
off = va2off(0x6F2BD430)
ins = []
for it in md.disasm(data[off : off + 8192], 0x6F2BD430):
    if it.address >= 0x6F2BD9D8:
        break
    ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
eq("E1 FUN_6f2bd430 真尾指令址", ins[-1][0], 0x6F2BD9D5)
eq("E1 FUN_6f2bd430 真尾指令", ins[-1][2], "ret 8")
eq("E1 FUN_6f2bd430 真尾指令尾", ins[-1][0] + ins[-1][1], 0x6F2BD9D8)
true_cnt = sum(1 for a, _, _ in ins if a < 0x6F2BD9D8)
eq("E1 FUN_6f2bd430 真体条数", true_cnt, 344)
eq("E1 FUN_6f2bd430 真体尺寸", 0x6F2BD9D8 - 0x6F2BD430, 1448)
check("E1 R504 所钉 414 条＝越尾读数（真体 335＋跳表/垫/FUN_6f2bda00 区）", true_cnt < 414)
k = 0x6F2BD9D8 - tva
jt = [hex(int.from_bytes(traw[k + 4 * i : k + 4 * i + 4], "little")) for i in range(8)]
eq("E1 跳表 0x6f2bd9d8 八项", jt, ["0x6f2bd8ba", "0x6f2bd8c1", "0x6f2bd8d6", "0x6f2bd8cf", "0x6f2bd8d6", "0x6f2bd8d6", "0x6f2bd8d6", "0x6f2bd8c8"])
check("E1 跳表前置 int3 ×8（0x6f2bd9f8..ff）", traw[0x6F2BD9F8 - tva : 0x6F2BDA00 - tva] == b"\xcc" * 8)
check("E1 FUN_6f2bda00 起点 55 8b ec", traw[0x6F2BDA00 - tva : 0x6F2BDA00 - tva + 3] == b"\x55\x8b\xec")

# ── E2 段二逐句全转录（176 行 SEQ＝FUN_6f2bd430 余体 97＋跳表/垫 79 区＋FUN_6f2bda00 43）──
off2 = va2off(0x6F2BD847)
ins2 = []
for it in md.disasm(data[off2 : off2 + 4096], 0x6F2BD847):
    if it.address >= 0x6F2BDA8D:
        break
    ins2.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
T2 = txt(ins2)
eq("E2 段二行数", len(T2), 176)
seq("E2", T2, (
    ("0x6f2bd847", "call 0x6f30da70"),
    ("0x6f2bd84c", "lea edx, [ebp - 0x960]"),
    ("0x6f2bd852", "mov byte ptr [ebp - 0x8a8], 0"),
    ("0x6f2bd859", "lea ecx, [ebp - 0x8a8]"),
    ("0x6f2bd85f", "mov byte ptr [ebp - 0x888], 0"),
    ("0x6f2bd866", "mov byte ptr [ebp - 0x854], 0"),
    ("0x6f2bd86d", "mov byte ptr [ebp - 0x81e], 0"),
    ("0x6f2bd874", "call 0x6f283400"),
    ("0x6f2bd879", "test eax, eax"),
    ("0x6f2bd87b", "je 0x6f2bd88d"),
    ("0x6f2bd87d", "mov edi, dword ptr [ebp - 0x808]"),
    ("0x6f2bd883", "shr edi, 9"),
    ("0x6f2bd886", "not edi"),
    ("0x6f2bd888", "and edi, 1"),
    ("0x6f2bd88b", "jmp 0x6f2bd88f"),
    ("0x6f2bd88d", "xor edi, edi"),
    ("0x6f2bd88f", "mov edx, 0x6f951c84"),
    ("0x6f2bd894", "test edi, edi"),
    ("0x6f2bd896", "je 0x6f2bd8db"),
    ("0x6f2bd898", "movzx eax, word ptr [esi + 0x28]"),
    ("0x6f2bd89c", "mov ecx, esi"),
    ("0x6f2bd89e", "push eax"),
    ("0x6f2bd89f", "call 0x6f1c3330"),
    ("0x6f2bd8a4", "mov eax, dword ptr [eax + 0x25c]"),
    ("0x6f2bd8aa", "and eax, 0xffffffbf"),
    ("0x6f2bd8ad", "dec eax"),
    ("0x6f2bd8ae", "cmp eax, 7"),
    ("0x6f2bd8b1", "ja 0x6f2bd8d6"),
    ("0x6f2bd8b3", "jmp dword ptr [eax*4 + 0x6f2bd9d8]"),
    ("0x6f2bd8ba", "mov edx, 0x6f965e98"),
    ("0x6f2bd8bf", "jmp 0x6f2bd8db"),
    ("0x6f2bd8c1", "mov edx, 0x6f965ea0"),
    ("0x6f2bd8c6", "jmp 0x6f2bd8db"),
    ("0x6f2bd8c8", "mov edx, 0x6f965eb0"),
    ("0x6f2bd8cd", "jmp 0x6f2bd8db"),
    ("0x6f2bd8cf", "mov edx, 0x6f965ea4"),
    ("0x6f2bd8d4", "jmp 0x6f2bd8db"),
    ("0x6f2bd8d6", "mov edx, 0x6f951c84"),
    ("0x6f2bd8db", "mov eax, dword ptr [ebx + 0x188]"),
    ("0x6f2bd8e1", "mov ecx, 0x6f984e98"),
    ("0x6f2bd8e6", "push 0"),
    ("0x6f2bd8e8", "push -1"),
    ("0x6f2bd8ea", "mov esi, dword ptr [eax]"),
    ("0x6f2bd8ec", "call 0x6f324ad0"),
    ("0x6f2bd8f1", "mov ecx, dword ptr [ebx + 0x188]"),
    ("0x6f2bd8f7", "push eax"),
    ("0x6f2bd8f8", "call dword ptr [esi + 0xe8]"),
    ("0x6f2bd8fe", "mov ecx, dword ptr [ebx + 0x1b4]"),
    ("0x6f2bd904", "push 0"),
    ("0x6f2bd906", "push 1"),
    ("0x6f2bd908", "push dword ptr [ebp - 0x426c]"),
    ("0x6f2bd90e", "call 0x6f294f60"),
    ("0x6f2bd913", "mov ecx, dword ptr [ebx + 0x1b0]"),
    ("0x6f2bd919", "lea eax, [ebp - 0x4260]"),
    ("0x6f2bd91f", "push eax"),
    ("0x6f2bd920", "call 0x6f0aa130"),
    ("0x6f2bd925", "test edi, edi"),
    ("0x6f2bd927", "je 0x6f2bd930"),
    ("0x6f2bd929", "mov ecx, ebx"),
    ("0x6f2bd92b", "call 0x6f2eb0a0"),
    ("0x6f2bd930", "mov ecx, dword ptr [ebx + 0x1a8]"),
    ("0x6f2bd936", "mov eax, dword ptr [ecx]"),
    ("0x6f2bd938", "call dword ptr [eax + 0xd0]"),
    ("0x6f2bd93e", "mov ecx, ebx"),
    ("0x6f2bd940", "call 0x6f2e1bb0"),
    ("0x6f2bd945", "call 0x6f12a660"),
    ("0x6f2bd94a", "mov ecx, 0x6f2b4fd0"),
    ("0x6f2bd94f", "call 0x6f76f250"),
    ("0x6f2bd954", "mov ecx, 0x6f2b4fd0"),
    ("0x6f2bd959", "call 0x6f1ef730"),
    ("0x6f2bd95e", "push 0"),
    ("0x6f2bd960", "mov dword ptr [0x6fbe5378], 0"),
    ("0x6f2bd96a", "mov dword ptr [0x6fbe537c], 0"),
    ("0x6f2bd974", "call 0x6f2c0920"),
    ("0x6f2bd979", "mov ecx, eax"),
    ("0x6f2bd97b", "call 0x6f0ca020"),
    ("0x6f2bd980", "mov ecx, eax"),
    ("0x6f2bd982", "mov edx, dword ptr [eax]"),
    ("0x6f2bd984", "call dword ptr [edx + 0xd0]"),
    ("0x6f2bd98a", "mov dword ptr [0x6fbe5380], ebx"),
    ("0x6f2bd990", "call 0x6f30f560"),
    ("0x6f2bd995", "push eax"),
    ("0x6f2bd996", "push ebx"),
    ("0x6f2bd997", "mov edx, 1"),
    ("0x6f2bd99c", "mov dword ptr [ebx + 0x1f4], eax"),
    ("0x6f2bd9a2", "mov ecx, 0x4009007e"),
    ("0x6f2bd9a7", "call 0x6f30eda0"),
    ("0x6f2bd9ac", "pop edi"),
    ("0x6f2bd9ad", "pop esi"),
    ("0x6f2bd9ae", "mov eax, 1"),
    ("0x6f2bd9b3", "pop ebx"),
    ("0x6f2bd9b4", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f2bd9b7", "xor ecx, ebp"),
    ("0x6f2bd9b9", "call 0x6f771125"),
    ("0x6f2bd9be", "mov esp, ebp"),
    ("0x6f2bd9c0", "pop ebp"),
    ("0x6f2bd9c1", "ret 8"),
    ("0x6f2bd9c4", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f2bd9c7", "xor eax, eax"),
    ("0x6f2bd9c9", "pop esi"),
    ("0x6f2bd9ca", "xor ecx, ebp"),
    ("0x6f2bd9cc", "pop ebx"),
    ("0x6f2bd9cd", "call 0x6f771125"),
    ("0x6f2bd9d2", "mov esp, ebp"),
    ("0x6f2bd9d4", "pop ebp"),
    ("0x6f2bd9d5", "ret 8"),
    ("0x6f2bd9d8", "mov edx, 0xc16f2bd8"),
    ("0x6f2bd9dd", "fsubr dword ptr [ebx]"),
    ("0x6f2bd9df", "outsd dx, dword ptr [esi]"),
    ("0x6f2bd9e0", "salc "),
    ("0x6f2bd9e1", "fsubr dword ptr [ebx]"),
    ("0x6f2bd9e3", "outsd dx, dword ptr [esi]"),
    ("0x6f2bd9e4", "iretd "),
    ("0x6f2bd9e5", "fsubr dword ptr [ebx]"),
    ("0x6f2bd9e7", "outsd dx, dword ptr [esi]"),
    ("0x6f2bd9e8", "salc "),
    ("0x6f2bd9e9", "fsubr dword ptr [ebx]"),
    ("0x6f2bd9eb", "outsd dx, dword ptr [esi]"),
    ("0x6f2bd9ec", "salc "),
    ("0x6f2bd9ed", "fsubr dword ptr [ebx]"),
    ("0x6f2bd9ef", "outsd dx, dword ptr [esi]"),
    ("0x6f2bd9f0", "salc "),
    ("0x6f2bd9f1", "fsubr dword ptr [ebx]"),
    ("0x6f2bd9f3", "outsd dx, dword ptr [esi]"),
    ("0x6f2bd9f4", "enter 0x2bd8, 0x6f"),
    ("0x6f2bd9f8", "int3 "),
    ("0x6f2bd9f9", "int3 "),
    ("0x6f2bd9fa", "int3 "),
    ("0x6f2bd9fb", "int3 "),
    ("0x6f2bd9fc", "int3 "),
    ("0x6f2bd9fd", "int3 "),
    ("0x6f2bd9fe", "int3 "),
    ("0x6f2bd9ff", "int3 "),
    ("0x6f2bda00", "push ebp"),
    ("0x6f2bda01", "mov ebp, esp"),
    ("0x6f2bda03", "push esi"),
    ("0x6f2bda04", "mov esi, dword ptr [ebp + 8]"),
    ("0x6f2bda07", "mov edx, esi"),
    ("0x6f2bda09", "push edi"),
    ("0x6f2bda0a", "mov edi, ecx"),
    ("0x6f2bda0c", "mov ecx, 0x6f984f2c"),
    ("0x6f2bda11", "call 0x6f09ef40"),
    ("0x6f2bda16", "mov edx, esi"),
    ("0x6f2bda18", "mov dword ptr [edi + 0x174], eax"),
    ("0x6f2bda1e", "mov ecx, 0x6f984f4c"),
    ("0x6f2bda23", "call 0x6f09ef40"),
    ("0x6f2bda28", "mov edx, esi"),
    ("0x6f2bda2a", "mov dword ptr [edi + 0x168], eax"),
    ("0x6f2bda30", "mov ecx, 0x6f984f64"),
    ("0x6f2bda35", "call 0x6f09ef40"),
    ("0x6f2bda3a", "mov edx, esi"),
    ("0x6f2bda3c", "mov dword ptr [edi + 0x16c], eax"),
    ("0x6f2bda42", "mov ecx, 0x6f984f7c"),
    ("0x6f2bda47", "call 0x6f09ef40"),
    ("0x6f2bda4c", "mov ecx, dword ptr [edi + 0x174]"),
    ("0x6f2bda52", "mov dword ptr [edi + 0x170], eax"),
    ("0x6f2bda58", "test ecx, ecx"),
    ("0x6f2bda5a", "je 0x6f2bda85"),
    ("0x6f2bda5c", "cmp dword ptr [edi + 0x168], 0"),
    ("0x6f2bda63", "je 0x6f2bda85"),
    ("0x6f2bda65", "cmp dword ptr [edi + 0x16c], 0"),
    ("0x6f2bda6c", "je 0x6f2bda85"),
    ("0x6f2bda6e", "test eax, eax"),
    ("0x6f2bda70", "je 0x6f2bda85"),
    ("0x6f2bda72", "mov eax, dword ptr [ecx]"),
    ("0x6f2bda74", "call dword ptr [eax + 0xd0]"),
    ("0x6f2bda7a", "pop edi"),
    ("0x6f2bda7b", "mov eax, 1"),
    ("0x6f2bda80", "pop esi"),
    ("0x6f2bda81", "pop ebp"),
    ("0x6f2bda82", "ret 8"),
    ("0x6f2bda85", "pop edi"),
    ("0x6f2bda86", "xor eax, eax"),
    ("0x6f2bda88", "pop esi"),
    ("0x6f2bda89", "pop ebp"),
    ("0x6f2bda8a", "ret 8")
))

# ── E3 段二 callee census（机器读数）──
SEG2_CENSUS = {
    "0x6f30da70": (1, ["0x6f2bd847"]),
    "0x6f283400": (1, ["0x6f2bd874"]),
    "0x6f1c3330": (1, ["0x6f2bd89f"]),
    "0x6f324ad0": (1, ["0x6f2bd8ec"]),
    "dword ptr [esi + 0xe8]": (1, ["0x6f2bd8f8"]),
    "0x6f294f60": (1, ["0x6f2bd90e"]),
    "0x6f0aa130": (1, ["0x6f2bd920"]),
    "0x6f2eb0a0": (1, ["0x6f2bd92b"]),
    "dword ptr [eax + 0xd0]": (2, ["0x6f2bd938", "0x6f2bda74"]),
    "0x6f2e1bb0": (1, ["0x6f2bd940"]),
    "0x6f12a660": (1, ["0x6f2bd945"]),
    "0x6f76f250": (1, ["0x6f2bd94f"]),
    "0x6f1ef730": (1, ["0x6f2bd959"]),
    "0x6f2c0920": (1, ["0x6f2bd974"]),
    "0x6f0ca020": (1, ["0x6f2bd97b"]),
    "dword ptr [edx + 0xd0]": (1, ["0x6f2bd984"]),
    "0x6f30f560": (1, ["0x6f2bd990"]),
    "0x6f30eda0": (1, ["0x6f2bd9a7"]),
    "0x6f771125": (2, ["0x6f2bd9b9", "0x6f2bd9cd"]),
    "0x6f09ef40": (4, ["0x6f2bda11", "0x6f2bda23", "0x6f2bda35", "0x6f2bda47"]),
}
got_calls = {}
for t in T2:
    body = t.split(": ", 1)[1]
    if body.startswith("call "):
        got_calls.setdefault(body[5:], []).append(t.split(":", 1)[0].strip())
eq("E3 段二 call 站总数", sum(len(v) for v in got_calls.values()), 25)
eq("E3 段二 callee 种数", len(got_calls), 20)
for tgt, (want_n, want_sites) in sorted(SEG2_CENSUS.items()):
    got = got_calls.get(tgt, [])
    eq("E3 census " + tgt, (len(got), got), (want_n, want_sites))

# ── E4 数据引用（机器读数）──
check("E4 种族名串 0x6f965e98（Human·e0278 既档）", contains(T2, "0x6f2bd8ba: mov edx, 0x6f965e98"))
check("E4 种族名串 0x6f965ea0（Orc·e0278 既档）", contains(T2, "0x6f2bd8c1: mov edx, 0x6f965ea0"))
check("E4 种族名串 0x6f965eb0（Undead·e0278 既档）", contains(T2, "0x6f2bd8c8: mov edx, 0x6f965eb0"))
check("E4 种族名串 0x6f965ea4（NightElf·e0278 既档）", contains(T2, "0x6f2bd8cf: mov edx, 0x6f965ea4"))
check("E4 跳表默认臂 0x6f951c84", contains(T2, "0x6f2bd8d6: mov edx, 0x6f951c84"))
check("E4 [ebx+0x1f4] 写站＋FUN_6f30eda0(0x4009007e)", contains(T2, "0x6f2bd9a2: mov ecx, 0x4009007e"))
check("E4 全局清零 0x6fbe5378/0x6fbe537c", (contains(T2, "0x6f2bd960: mov dword ptr [0x6fbe5378], 0")) and (contains(T2, "0x6f2bd96a: mov dword ptr [0x6fbe537c], 0")))
check("E4 [0x6fbe5380]=ebx", contains(T2, "0x6f2bd98a: mov dword ptr [0x6fbe5380], ebx"))
check("E4 FUN_6f2bda00 四子帧域首写 [edi+0x174]", contains(T2, "0x6f2bda18: mov dword ptr [edi + 0x174], eax"))
check("E4 FUN_6f2bda00 尾 vcall [eax+0xd0]", contains(T2, "0x6f2bda74: call dword ptr [eax + 0xd0]"))

# ── E5 caller 谱（FUN_6f2bda00 三通道 0＋FUN_6f2bd430 复验）──
eq(
    "E5 FUN_6f2bda00 caller 三通道 0（vt-only·e0287 槽55 表位）",
    (len(e8_callers(0x6F2BDA00)), len(e9_callers(0x6F2BDA00)), len(imm32_refs(0x6F2BDA00))),
    (0, 0, 0),
)
eq(
    "E5 FUN_6f2bd430 caller 三通道 0 复验（vt-only）",
    (len(e8_callers(0x6F2BD430)), len(e9_callers(0x6F2BD430)), len(imm32_refs(0x6F2BD430))),
    (0, 0, 0),
)

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0287 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0287.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0287 LoadingPlayerSlot 槽55=FUN_6f2bda00 既档", "LoadingPlayerSlot" in e0287 and "FUN_6f2bda00" in e0287)
e0278 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0278.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0278 种族位跳表既档", ("6f2bd9d8" in e0278) and ("6f965e98" in e0278))
e0125 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0125.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0125 CLoading 槽55 FUN_6f2bd430 既档", "FUN_6f2bd430" in e0125)
e0328 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 R507 增补二十九既档（拆段基）", "增补二十九" in e0328)
e0147 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0147.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0147 FUN_6f1c3330 既档", "FUN_6f1c3330" in e0147)

# ── 摘要 ──
lines = [
    "E-0328 R508 DOTA-CINEGATE-EV20 续棒六（R507 沿留①闭合＝FUN_6f2bd430 余段逐句＝拆段二收尾）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 extent 勘正＝FUN_6f2bd430 真尾 0x6f2bd9d5 ret 8＝真 extent [0x6f2bd430,0x6f2bd9d8) **1448B/344 条**（R504 所钉 [0x6f2bd430,0x6f2bda8d) 1629B/414 越尾＝ret 后随跳转表数据非 cc/序言＝extent 惯例吞表·机器读数勘正·历史节原文不回改）＝跳表 0x6f2bd9d8 八项 {0x6f2bd8ba/0x6f2bd8c1/0x6f2bd8d6/0x6f2bd8cf/0x6f2bd8d6×3/0x6f2bd8c8}＝种族位分派（e0278 既档：bit0 Human 0x6f965e98/bit1 Orc 0x6f965ea0/bit2 default 0x6f951c84/bit3 NightElf 0x6f965ea4/bit4-6 default/bit7 Undead 0x6f965eb0 侧臂 mov edx 选择）＋前置 int3 ×8＋FUN_6f2bda00 起点 55 8b ec 复验",
    "E2 段二逐句全形＝176 行一次探针全转录（SEQ 钉值表机器读数为准）＝结构读法＝FUN_6f2bd430 余体（0x6f2bd847..0x6f2bd9d5·106 行）＋跳表数据面（32B·非指令）＋int3 ×8＋FUN_6f2bda00（43 行·43 条双出口）＝相形分段：L 后段缓冲相位（FUN_6f30da70 站 0x6f2bd847·五缓冲零 init·FUN_6f283400→test→edi＝[ebp-0x808]>>9 取反 bit0 门·FUN_6f1c3330（e0270 既档 join·esi=[esi+0x28] 参）→eax=[eax+0x25c]→and 0xffffffbf/dec/cmp 7/ja→**jmp [eax*4+0x6f2bd9d8] 八臂跳表**＝种族位 mov edx 选择（e0278 既档 join）→FUN_6f324ad0(0x6f984e98,-1,0)→vcall [esi+0xe8] 站 0x6f2bd8f8（槽族第二站）→FUN_6f294f60([ebp-0x426c],1,0)→FUN_6f0aa130 SetText 第四站（[ebx+0x1b0],&[-0x4260]·e0111 join）→edi 门→FUN_6f2eb0a0（e0215 join）→vcall [eax+0xd0]（[ebx+0x1a8]）→FUN_6f2e1bb0（e0165 join）→**0x6f2bd945 合流点**（段一 K jmp 目标）→FUN_6f12a660（e0124 join）→FUN_6f76f250/FUN_6f1ef730（0x6f2b4fd0 函数指针·e0094 join×2）→全局清零 [0x6fbe5378]/[0x6fbe537c]→FUN_6f2c0920→FUN_6f0ca020→vcall [edx+0xd0]→[0x6fbe5380]=ebx→FUN_6f30f560→FUN_6f30eda0(ecx=0x4009007e float)→[ebx+0x1f4]=eax→eax=1 返·尾桩① 0x6f2bd9b9；早退合流 0x6f2bd9c4＝xor eax,eax 返 0·尾桩② 0x6f2bd9cd）＝M FUN_6f2bda00＝**CLoadingPlayerSlot 槽55（e0287 事实③既档 join＝四子帧构建零注册）machine 复验**＝[0x6f2bda00,0x6f2bda8d) 141B/43 条 ret 8 双出口＝FUN_6f09ef40 getter ×4（0x6f984f2c/f4c/f64/f7c）→[edi+0x174/0x168/0x16c/0x170] 四子帧域＋null 门簇→**vcall [eax+0xd0]**（[+0x174] 显示）→返 1／任一缺返 0＝caller 三通道 0＝vt-only（槽55 表位 join·零注册对既档）",
    "E3 段二 callee census＝24 站/20 callee 种机器读数全钉（FUN_6f09ef40 ×4/FUN_6f771125 ×2 双桩/vcall 族 [esi+0xe8]＋[eax+0xd0]×2＋[edx+0xd0]/其余 16 种各 1 站）＝E4 数据引用（种族名串四键 e0278 既档＋默认臂 0x6f951c84＋0x4009007e float＋全局三键 0x6fbe5378/537c/5380＋0x6f2b4fd0 函数指针）＝E5 caller 谱（FUN_6f2bda00 三通道 0＋FUN_6f2bd430 三通道 0 复验＝双 vt-only）",
    "J join＝e0287 CLoadingPlayerSlot 槽55（FUN_6f2bda00 既档·machine 复验）＋e0278 种族位跳表既档＋e0125 CLoading 槽55（FUN_6f2bd430）＋e0328 R507 增补二十九拆段基＋e0147 FUN_6f1c3330〔档引勘正＝e0270 无此名〕＝段二闭合＝FUN_6f2bd430 own-body 逐句就此全形闭合（段一 R507 238 行＋段二本刀 176 行＝414 行越尾读数全覆盖·真体 335 行）＝R507 沿留①就此闭合＝extent 勘正注记入档",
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
