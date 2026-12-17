# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev12.py -- E-0328 R485 取证窗（DOTA-CINEGATE-EV12）：
R483 沿留③FUN_6f184650 resize/clear 包装体 own-body（CSpriteUber_ 槽表域·FUN_6f183eb0 join）＋
④FUN_6f182820/FUN_6f182860 余站宿主域八站普查（2 既档 join＋6 新宿主 extent 钉）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev12.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev12.txt"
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


# ── E1 FUN_6f184650 own-body（resize/clear 包装体·CSpriteUber_ 槽表域·FUN_6f183eb0 join）──
ins1, (lo1, hi1) = extent_of(0x6F184650)
eq("E1 extent", (lo1, hi1), (0x6F184650, 0x6F1846A1))
eq("E1 insns", len(ins1), 32)
eq("E1 size", hi1 - lo1, 81)
eq("E1 tail", ins1[-1][2], "ret 4")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 no-op 门 cmp edi,[esi+4]/je", contains(txt1, "0x6f18465a: cmp edi, dword ptr [esi + 4]") and contains(txt1, "0x6f18465d: je 0x6f18469b"))
check("E1 零判 test edi,edi/jne", contains(txt1, "0x6f18465f: test edi, edi") and contains(txt1, "0x6f184661: jne 0x6f184692"))
check("E1 清空支 free 0x6f1205ce（tag 0x6fb817d0）", contains(txt1, "0x6f18466d: push 0x6fb817d0") and contains(txt1, "0x6f184673: call 0x6f1205ce"))
check("E1 清空支三清 [esi]/[esi+4]/[esi+8]=0", contains(txt1, "0x6f184679: mov dword ptr [esi], 0") and contains(txt1, "0x6f18467f: mov dword ptr [esi + 4], 0") and contains(txt1, "0x6f184686: mov dword ptr [esi + 8], 0"))
check("E1 重建支 call FUN_6f183eb0 槽表建造（e0313 join）", contains(txt1, "0x6f184693: call 0x6f183eb0"))
check("E1 尾写用量 mov [esi+4],edi", contains(txt1, "0x6f184698: mov dword ptr [esi + 4], edi"))
eq("E1 callers E8 恰 0（死码候选）", len(e8_callers(0x6F184650)), 0)
eq("E1 callers E9 恰 0", len(e9_callers(0x6F184650)), 0)
eq("E1 imm32 引用恰 0（三通道静态零引用·运行期间接面 unknown）", imm32_refs(0x6F184650), [])

# ── E2 八站宿主普查（FUN_6f182820/FUN_6f182860 余站）──
# 既档 join ×2
insC, (loC, hiC) = extent_of(0x6F182CE0, 2048)
eq("E2a FUN_6f182ce0 extent（R478 既档复验）", (loC, hiC), (0x6F182CE0, 0x6F182EEE))
eq("E2a insns", len(insC), 195)
check("E2a 站 0x6f182d58（grain FUN_6f182820）落域", 0x6F182CE0 <= 0x6F182D58 < 0x6F182EEE and contains([f"{a:#x}: {t}" for a, _, t in insC], "0x6f182d58: call 0x6f182820"))
insD, (loD, hiD) = extent_of(0x6F1A2300)
eq("E2b FUN_6f1a2300 extent（R481 既档复验）", (loD, hiD), (0x6F1A2300, 0x6F1A23F6))
check("E2b 站 0x6f1a23bc（grain FUN_6f182820）落域", 0x6F1A2300 <= 0x6F1A23BC < 0x6F1A23F6 and contains([f"{a:#x}: {t}" for a, _, t in insD], "0x6f1a23bc: call 0x6f182820"))
# 孪生
insT, (loT, hiT) = extent_of(0x6F1A2400)
eq("E2c FUN_6f1a2400 extent", (loT, hiT), (0x6F1A2400, 0x6F1A24F6))
eq("E2c insns/size（FUN_6f1a2300 孪生）", (len(insT), hiT - loT), (93, 246))
eq("E2c tail", insT[-1][2], "ret 8")
txtT = [f"{a:#x}: {t}" for a, sz, t in insT]
check("E2c 孪生头 1.0f 初值 [0x6f950d8c]", contains(txtT, "0x6f1a2423: movss xmm1, dword ptr [0x6f950d8c]"))
check("E2c 站 0x6f1a24bc（grain FUN_6f182860）落域", contains(txtT, "0x6f1a24bc: call 0x6f182860"))
# 新宿主 ×5
insE, (loE, hiE) = extent_of(0x6F17FFA0)
eq("E2d FUN_6f17ffa0 extent", (loE, hiE), (0x6F17FFA0, 0x6F180059))
eq("E2d insns/size", (len(insE), hiE - loE), (81, 185))
check("E2d 站 0x6f180005（grain FUN_6f182820）落域", contains([f"{a:#x}: {t}" for a, _, t in insE], "0x6f180005: call 0x6f182820"))
eq("E2d caller E8 恰 1 {0x6f1816ec}", [hex(h) for h in e8_callers(0x6F17FFA0)], ["0x6f1816ec"])
insF, (loF, hiF) = extent_of(0x6F181FC0)
eq("E2e 0x6f181fc0 extent", (loF, hiF), (0x6F181FC0, 0x6F182028))
eq("E2e insns/size", (len(insF), hiF - loF), (49, 104))
eq("E2e tail", insF[-1][2], "ret 8")
check("E2e 站 0x6f181fda（grain FUN_6f182820）落域", contains([f"{a:#x}: {t}" for a, _, t in insF], "0x6f181fda: call 0x6f182820"))
insG, (loG, hiG) = extent_of(0x6F182030)
eq("E2f 0x6f182030 extent（孪生）", (loG, hiG), (0x6F182030, 0x6F182098))
eq("E2f insns/size", (len(insG), hiG - loG), (49, 104))
check("E2f 站 0x6f18204a（grain FUN_6f182860·机器读数）落域", contains([f"{a:#x}: {t}" for a, _, t in insG], "0x6f18204a: call 0x6f182860"))
insH, (loH, hiH) = extent_of(0x6F182EF0, 2048)
eq("E2g 0x6f182ef0 extent", (loH, hiH), (0x6F182EF0, 0x6F1830C1))
eq("E2g insns/size", (len(insH), hiH - loH), (173, 465))
eq("E2g tail", insH[-1][2], "ret 0x10")
check("E2g 站 0x6f182f69（grain FUN_6f182860）落域", contains([f"{a:#x}: {t}" for a, _, t in insH], "0x6f182f69: call 0x6f182860"))
insI, (loI, hiI) = extent_of(0x6F1830D0, 2048)
eq("E2h 0x6f1830d0 extent", (loI, hiI), (0x6F1830D0, 0x6F183288))
eq("E2h insns/size", (len(insI), hiI - loI), (166, 440))
eq("E2h tail", insI[-1][2], "ret 0x10")
check("E2h 站 0x6f183149（grain FUN_6f182860）落域", contains([f"{a:#x}: {t}" for a, _, t in insI], "0x6f183149: call 0x6f182860"))

# ── 摘要 ──
lines = [
    "E-0328 R485 DOTA-CINEGATE-EV12（R483 沿留③闭合＋④余站宿主域八站普查）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f184650 [0x6f184650,0x6f1846a1) 81B/32 ret 4＝resize/clear 包装体（CSpriteUber_ 槽表域）：no-op 门（==现用量早退）/零→free 0x6f1205ce（tag 0x6fb817d0·新 thunk 钉）＋三清 [esi]/[esi+4]/[esi+8]／非零→call FUN_6f183eb0 槽表建造（e0313 既档 join）＋尾写 [esi+4]＝E8/E9/imm32 三通道零引用＝死码候选",
    "E2 八站宿主普查＝既档 join ×2（FUN_6f182ce0 526B/195 ret 0x10 站 0x6f182d58·R478 复验／FUN_6f1a2300 246B/93 站 0x6f1a23bc·R481 复验）＋FUN_6f1a2400 246B/93 ret 8＝FUN_6f1a2300 精确孪生（1.0f 初值同/站 0x6f1a24bc grain FUN_6f182860 版）＋新宿主 ×5（FUN_6f17ffa0 185B/81 裸 ret·caller 恰 1 {0x6f1816ec}／0x6f181fc0 104B/49 ret 8／0x6f182030 104B/49 ret 8 孪生对／0x6f182ef0 465B/173 ret 0x10／0x6f1830d0 440B/166 ret 0x10 大体对）＝own-body 逐句沿留按需",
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
