# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev11.py -- E-0328 R483 取证窗（DOTA-CINEGATE-EV11）：
R481 沿留①FUN_6f1842b0 第三同胞 own-body（grow 型·clamp 2）＋
②0x6f1846xx resize 型包装对 FUN_6f1846b0/FUN_6f184700 own-body＋
FUN_6f182820 pow2 族第四实例钉＝包装体族五体全形＋配对结构定谳。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev11.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev11.txt"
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


def disasm_func(va, maxb=1024):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[off + it.address - va + it.size : off + it.address - va + it.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def extent_of(va, maxb=1024):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def contains(ins, station):
    if ins and isinstance(ins[0], str):
        return any(t.startswith(station) for t in ins)
    return any(f"{a:#x}: {t}".startswith(station) for a, sz, t in ins)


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
    pat = struct.pack("<I", target)
    hits = []
    for _, sva, vsize, raw, rsize in secs:
        blob = data[raw : raw + min(rsize, vsize)]
        k = 0
        while True:
            k = blob.find(pat, k)
            if k < 0:
                break
            hits.append(sva + k)
            k += 1
    return hits


def dead3(name, target):
    eq(f"{name} callers E8 恰 0（死码候选）", len(e8_callers(target)), 0)
    eq(f"{name} callers E9 恰 0", len(e9_callers(target)), 0)
    eq(f"{name} imm32 引用恰 0（三通道静态零引用·运行期间接面 unknown）", imm32_refs(target), [])


# ── E1 FUN_6f1842b0 own-body（grow 型第三同胞·clamp 2·grain FUN_6f182820·原语 FUN_6f183f40）──
ins1, (lo1, hi1) = extent_of(0x6F1842B0)
eq("E1 extent", (lo1, hi1), (0x6F1842B0, 0x6F1842F0))
eq("E1 insns", len(ins1), 30)
eq("E1 size", hi1 - lo1, 64)
eq("E1 tail", ins1[-1][2], "ret 8")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 grow 型 add esi,[edi+4]", contains(txt1, "0x6f1842ba: add esi, dword ptr [edi + 4]"))
check("E1 容量门 cmp esi,[edi]+jbe", contains(txt1, "0x6f1842bd: cmp esi, dword ptr [edi]") and contains(txt1, "0x6f1842bf: jbe 0x6f1842ea"))
check("E1 对齐旗门 cmp [ebp+0xc],0", contains(txt1, "0x6f1842c1: cmp dword ptr [ebp + 0xc], 0"))
check("E1 ≤2 钳位门", contains(txt1, "0x6f1842c7: cmp esi, 2"))
check("E1 call 6f182820 grain 站", contains(txt1, "0x6f1842cd: call 0x6f182820"))
check("E1 div/取整环", contains(txt1, "0x6f1842d8: div ecx") and contains(txt1, "0x6f1842de: sub ecx, edx") and contains(txt1, "0x6f1842e0: add esi, ecx"))
check("E1 call 6f183f40 原语站（realloc 体）", contains(txt1, "0x6f1842e5: call 0x6f183f40"))
dead3("E1", 0x6F1842B0)

# ── E2 FUN_6f1846b0 own-body（resize 型·clamp 2·grain FUN_6f182820·原语 FUN_6f183f40·包装体尾写用量）──
ins2, (lo2, hi2) = extent_of(0x6F1846B0)
eq("E2 extent", (lo2, hi2), (0x6F1846B0, 0x6F1846F9))
eq("E2 insns", len(ins2), 36)
eq("E2 size", hi2 - lo2, 73)
eq("E2 tail", ins2[-1][2], "ret 4")
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
check("E2 resize 型 cmp esi,[edi+4]（绝对用量门·非增量）", contains(txt2, "0x6f1846ba: cmp esi, dword ptr [edi + 4]"))
check("E2 总容量门 cmp esi,[edi]", contains(txt2, "0x6f1846c1: cmp esi, dword ptr [edi]"))
check("E2 ≤2 钳位门", contains(txt2, "0x6f1846c5: cmp esi, 2"))
check("E2 call 6f182820 grain 站", contains(txt2, "0x6f1846ce: call 0x6f182820"))
check("E2 div/取整环（ecx 累形）", contains(txt2, "0x6f1846db: div ebx") and contains(txt2, "0x6f1846e3: sub ecx, edx") and contains(txt2, "0x6f1846e5: add ecx, esi"))
check("E2 call 6f183f40 原语站", contains(txt2, "0x6f1846eb: call 0x6f183f40"))
check("E2 包装体尾写用量 mov [edi+4],esi", contains(txt2, "0x6f1846f0: mov dword ptr [edi + 4], esi"))
dead3("E2", 0x6F1846B0)

# ── E3 FUN_6f184700 own-body（resize 型·0x40 域·grain FUN_6f182860·原语 FUN_6f184010）──
ins3, (lo3, hi3) = extent_of(0x6F184700)
eq("E3 extent", (lo3, hi3), (0x6F184700, 0x6F184749))
eq("E3 insns", len(ins3), 36)
eq("E3 size", hi3 - lo3, 73)
eq("E3 tail", ins3[-1][2], "ret 4")
txt3 = [f"{a:#x}: {t}" for a, sz, t in ins3]
check("E3 resize 型 cmp esi,[edi+4]", contains(txt3, "0x6f18470a: cmp esi, dword ptr [edi + 4]"))
check("E3 ≤0x40 钳位门", contains(txt3, "0x6f184715: cmp esi, 0x40"))
check("E3 call 6f182860 grain 站（R481 复钉 0x6f18471e）", contains(txt3, "0x6f18471e: call 0x6f182860"))
check("E3 call 6f184010 原语站", contains(txt3, "0x6f18473b: call 0x6f184010"))
check("E3 包装体尾写用量 mov [edi+4],esi", contains(txt3, "0x6f184740: mov dword ptr [edi + 4], esi"))
dead3("E3", 0x6F184700)

# ── E4 FUN_6f182820 own-body＝pow2 族第四实例（0x40 版模板双实例之一）──
ins4, (lo4, hi4) = extent_of(0x6F182820)
eq("E4 extent", (lo4, hi4), (0x6F182820, 0x6F182852))
eq("E4 insns", len(ins4), 20)
eq("E4 size", hi4 - lo4, 50)
eq("E4 tail", ins4[-1][2], "ret 4")
txt4 = [f"{a:#x}: {t}" for a, sz, t in ins4]
check("E4 ≥0x40 钳位门", contains(txt4, "0x6f182826: cmp eax, 0x40") and contains(txt4, "0x6f182829: jae 0x6f182849"))
check("E4 cmovb 下钳 1", contains(txt4, "0x6f182842: cmovb eax, ecx"))
check("E4 ≥0x40 支 mov eax,0x40", contains(txt4, "0x6f182849: mov eax, 0x40"))
eq("E4 callers E8 恰 6", [hex(h) for h in e8_callers(0x6F182820)], ["0x6f180005", "0x6f181fda", "0x6f182d58", "0x6f1842cd", "0x6f1846ce", "0x6f1a23bc"])
check("E4 E1/E2 站 0x6f1842cd/0x6f1846ce 在列（grain↔包装体配对）", 0x6F1842CD in e8_callers(0x6F182820) and 0x6F1846CE in e8_callers(0x6F182820))

# ── E5 配对结构定谳（primitive↔grain 实例绑定·caller 面 join）──
check("E5 FUN_6f183f40 caller 含 grow 0x6f1842e5＋resize 0x6f1846eb（A 族双包装）", 0x6F1842E5 in e8_callers(0x6F183F40) and 0x6F1846EB in e8_callers(0x6F183F40))
check("E5 FUN_6f184010 caller 含 grow 0x6f184325＋resize 0x6f18473b（B 族双包装）", 0x6F184325 in e8_callers(0x6F184010) and 0x6F18473B in e8_callers(0x6F184010))
check("E5 FUN_6f1840e0 caller 恰 2 仅 grow 0x6f184365＋FUN_6f184750 站（≤9 族无 resize 对）", e8_callers(0x6F1840E0) == [0x6F184365, 0x6F18478C])
check("E5 FUN_6f182860 caller 含 grow 0x6f18430d＋resize 0x6f18471e（B grain 双包装）", 0x6F18430D in e8_callers(0x6F182860) and 0x6F18471E in e8_callers(0x6F182860))

# ── 摘要 ──
lines = [
    "E-0328 R483 DOTA-CINEGATE-EV11（R481 沿留①②闭合＝包装体族五体全形＋配对结构定谳）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f1842b0 [0x6f1842b0,0x6f1842f0) 64B/30 ret 8＝grow 型第三同胞（add esi,[edi+4] 增量形/对齐旗门/≤2 钳位/call 6f182820 grain（站 0x6f1842cd）/call 6f183f40 原语（站 0x6f1842e5））·三通道静态零引用＝死码候选",
    "E2 FUN_6f1846b0 [0x6f1846b0,0x6f1846f9) 73B/36 ret 4＝resize 型包装体（cmp esi,[edi+4] 绝对用量门/≤2 钳位/call 6f182820/call 6f183f40/包装体尾写 [edi+4]=esi）·三通道零引用＝死码候选",
    "E3 FUN_6f184700 [0x6f184700,0x6f184749) 73B/36 ret 4＝resize 型 0x40 域版（call 6f182860 站 0x6f18471e/call 6f184010 站 0x6f18473b/尾写用量）·三通道零引用＝死码候选＝resize 对闭合",
    "E4 FUN_6f182820 [0x6f182820,0x6f182852) 50B/20 ret 4＝pow2 族第四实例（CMP 0x40 版·与 FUN_6f182860 同构模板双实例）·caller E8 恰 6 {0x6f180005/0x6f181fda/0x6f182d58/0x6f1842cd/0x6f1846ce/0x6f1a23bc}",
    "E5 配对结构定谳＝primitive↔grain 实例绑定：FUN_6f183f40↔FUN_6f182820（grow 0x6f1842b0+resize 0x6f1846b0）/FUN_6f184010↔FUN_6f182860（grow 0x6f1842f0+resize 0x6f184700）/FUN_6f1840e0↔FUN_6f1828a0≤9 版（仅 grow 0x6f184330·无 resize 对）＝包装体族五体全形＋grow/resize 两形态（grow=usage+delta·用量写在原语；resize=绝对用量·尾写 [edi+4] 在包装体）",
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
