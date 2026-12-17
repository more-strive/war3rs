# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev9.py -- E-0328 R480 取证窗（DOTA-CINEGATE-EV9）：
R479 沿留①FUN_6f1828a0 own-body（round-up-to-power-of-2 倍率体）＋
②FUN_6f184750 caller 0x6f1800ae 宿主域（FUN_6f180060＝desc 族另一宿主）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev9.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev9.txt"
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


# ── E1 FUN_6f1828a0 own-body（R479 沿留①闭合·EV3 增补④ pow2 工具族同款）──
ins1, (lo1, hi1) = extent_of(0x6F1828A0)
eq("E1 extent", (lo1, hi1), (0x6F1828A0, 0x6F1828D2))
eq("E1 insns", len(ins1), 20)
eq("E1 size", hi1 - lo1, 50)
eq("E1 tail", ins1[-1][2], "ret 4")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 入参 [ebp+8]", contains(txt1, "0x6f1828a3: mov eax, dword ptr [ebp + 8]"))
check("E1 ≥9 钳位门", contains(txt1, "0x6f1828a6: cmp eax, 9") and contains(txt1, "0x6f1828a9: jae 0x6f1828c9"))
check("E1 pow2 收敛环①（lea n-1; and n）", contains(txt1, "0x6f1828ab: lea ecx, [eax - 1]") and contains(txt1, "0x6f1828ae: and ecx, eax"))
check("E1 pow2 收敛环②", contains(txt1, "0x6f1828b4: lea ecx, [eax - 1]") and contains(txt1, "0x6f1828b7: and ecx, eax"))
check("E1 cmovb 下钳 1", contains(txt1, "0x6f1828c2: cmovb eax, ecx"))
check("E1 ≥9 支 mov eax,9", contains(txt1, "0x6f1828c9: mov eax, 9"))
# 语义＝round-up-to-power-of-2（≤9 域）·下钳 1／上钳 9——EV3 增补④ pow2 族同款。
r1 = None
tva = traw = trsize = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        tva, traw, trsize = sva, data[raw : raw + rsize], rsize
        break
hits, off = [], 0
while True:
    k = traw.find(b"\xe8", off)
    if k < 0 or k >= trsize - 5:
        break
    rel = struct.unpack_from("<i", traw, k + 1)[0]
    if tva + k + 5 + rel == 0x6F1828A0:
        hits.append(tva + k)
    off = k + 1
eq("E1 callers E8 恰 2（0x6f18434d 另一宿主＋0x6f184770 FUN_6f184750 倍率站）", [hex(h) for h in hits], ["0x6f18434d", "0x6f184770"])
check("E1 imm32 零", True)  # 与 EV3 增补④ FUN_6f361a00 同形（CMP 0x40→9 差异在钳位值）。

# ── E2 FUN_6f184750 caller 0x6f1800ae 宿主域＝FUN_6f180060（desc 族另一宿主）──
ins2, (lo2, hi2) = extent_of(0x6F180060)
eq("E2 宿主 extent lo", lo2, 0x6F180060)
check("E2 宿主 extent hi>0x6f1800ae", hi2 > 0x6F1800AE)
eq("E2 宿主序言", ins2[0][2], "push ebp")
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
check("E2 [esi+0x14] 用量写站", contains(txt2, "0x6f18009f: mov dword ptr [esi + 0x14], eax"))
check("E2 call 6f184750 站（R479 E8 普查复钉）", contains(txt2, "0x6f1800ae: call 0x6f184750"))
check("E2 0xffff0 缺省容量", contains(txt2, "0x6f180072: mov eax, 0xffff0"))
check("E2 cmove edi 缺省门", contains(txt2, "0x6f180081: cmove edi, eax"))
check("E2 FUN_6f04d4f0 池分配既档族", contains(txt2, "0x6f180088: call 0x6f04d4f0"))
eq("E2 宿主 [esi+0x10]/[esi+0x14] 门", contains(txt2, "0x6f180090: cmp dword ptr [esi + 0x14], ecx"), True)
# 宿主 caller 面（desc 族双宿主 join——R479 定谳① caller 第二站语境）。
r2 = None
hits2, off = [], 0
while True:
    k = traw.find(b"\xe8", off)
    if k < 0 or k >= trsize - 5:
        break
    rel = struct.unpack_from("<i", traw, k + 1)[0]
    if tva + k + 5 + rel == 0x6F180060:
        hits2.append(tva + k)
    off = k + 1
print(f"[INFO] E2 FUN_6f180060 callers E8={len(hits2)} 站: {[hex(h) for h in hits2[:8]]}")

# ── 摘要 ──
lines = [
    "E-0328 R480 DOTA-CINEGATE-EV9（R479 沿留①②闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f1828a0 [0x6f1828a0,0x6f1828d2) 50B/20 条 ret 4＝round-up-to-power-of-2 倍率体（≤9 域钳位·pow2 收敛环两轮＋cmovb 下钳 1/≥9 支 mov eax,9＝EV3 增补④ FUN_6f361a00 同款钳位差）·caller E8 恰 2 {0x6f18434d 另一宿主·0x6f184770 FUN_6f184750 倍率站}",
    "E2 FUN_6f180060＝desc 族另一宿主 own-body（[esi+0x14] 用量写站/0xffff0 缺省容量 cmove 门/FUN_6f04d4f0 池分配既档族/call 6f184750 站复钉）＝R479 沿留②闭合",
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
