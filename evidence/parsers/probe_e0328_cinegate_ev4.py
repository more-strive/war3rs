# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev4.py -- E-0328 R475 取证窗（DOTA-CINEGATE-EV4）：
R474 沿留⑤勘正裁定（FUN_6f7c0420 入站 71→72＝e0340 勘正位⑥）＋顺带①FUN_6f3a78d0
own-body／②0x6f3b34b9 站级支内语境。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev4.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev4.txt"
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


def rel_callers(target):
    tva = traw = trsize = None
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            tva, traw, trsize = sva, data[raw : raw + rsize], rsize
            break
    out = {}
    for op, tag in ((b"\xe8", "E8"), (b"\xe9", "E9")):
        hits, off = [], 0
        while True:
            k = traw.find(op, off)
            if k < 0 or k >= trsize - 5:
                break
            rel = struct.unpack_from("<i", traw, k + 1)[0]
            if tva + k + 5 + rel == target:
                hits.append(tva + k)
            off = k + 1
        out[tag] = hits
    imm = struct.pack("<I", target)
    hits, off = [], 0
    while True:
        k = traw.find(imm, off)
        if k < 0 or k >= trsize:
            break
        hits.append(tva + k)
        off = k + 1
    out["imm32"] = hits
    return out


# ── E1 勘正裁定：FUN_6f7c0420 入站 71→72（机器读数复验三跑一致）──
r1 = rel_callers(0x6F7C0420)
eq("E1 E8 恰 62", len(r1["E8"]), 62)
eq("E1 E9 恰 10", len(r1["E9"]), 10)
eq("E1 合计 72（e0340 记 71→勘正位⑥）", len(r1["E8"]) + len(r1["E9"]), 72)
eq("E1 imm32 零（口径对齐：e0340 记「E8/E9 入站」双码）", len(r1["imm32"]), 0)
# e0340 原文在档（HEAD blob 权威面——原文不改纪律·勘正候选节追加）。
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0340.md"], capture_output=True)
eq("E1 e0340 blob readable", p.returncode, 0)
blob = p.stdout.decode("utf-8", errors="replace")
check("E1 e0340「71 站」原文在档", "E8/E9 入站 **71 站**跨 0x6f28..0x6f7c 屏/会话域" in blob)
check("E1 e0340 勘正位⑤在档（编号序列核）", "勘正位⑤" in blob)
check("E1 e0340 勘正位⑥空号（本刀落点）", "勘正位⑥" not in blob)

# ── E2 FUN_6f3a78d0 own-body（R474 沿留①顺带）──
ins2, (lo2, hi2) = extent_of(0x6F3A78D0)
eq("E2 extent", (lo2, hi2), (0x6F3A78D0, 0x6F3A7912))
eq("E2 insns", len(ins2), 25)
eq("E2 size", hi2 - lo2, 66)
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
check("E2 [ecx+0x1a8] 槽门", any(t.startswith("0x6f3a78d4: mov ecx, dword ptr [ecx + 0x1a8]") for t in txt2))
check("E2 零支 lea [ecx+4]", any(t.startswith("0x6f3a78de: lea eax, [ecx + 4]") for t in txt2))
check("E2 FRAME_FETCH 0x6f0a3300 在列", any(t.startswith("0x6f3a78f0: call 0x6f0a3300") for t in txt2))
check("E2 FUN_6f185aa0 在列", any(t.startswith("0x6f3a78fa: call 0x6f185aa0") for t in txt2))
check("E2 cmove edx=4", any(t.startswith("0x6f3a7909: cmove ecx, edx") for t in txt2))
r2 = rel_callers(0x6F3A78D0)
check("E2 callers E8 含 6f3afbb0 域", any(0x6F3AFBB0 <= h < 0x6F3AFC61 for h in r2["E8"]))
print(f"[INFO] E2 6f3a78d0 callers E8={[hex(h) for h in r2['E8']]} E9={[hex(h) for h in r2['E9']]}")

# ── E3 0x6f3b34b9 站级支内语境（SetCineScene 分派体「参数装配→复位」支）──
off = va2off(0x6F3B3470)
ins3 = []
for it in md.disasm(data[off : off + 96], 0x6F3B3470):
    ins3.append(f"{it.address:#x}: {it.mnemonic} {it.op_str}")
txt3 = "\n".join(ins3)
check("E3 [edi+0x1b8]=[ebp+0xc] 写站", "0x6f3b348a: mov dword ptr [edi + 0x1b8], eax" in txt3)
check("E3 duration 上钳 comiss/ja 两段", "0x6f3b3490: ja 0x6f3b3495" in txt3 and "0x6f3b349d: ja 0x6f3b34a2" in txt3)
check("E3 seta al（[ebp+0x1c]>0 门）", "0x6f3b34b4: seta al" in txt3)
check("E3 call 6f3afbb0 站（R471 E8 既档复钉）", "0x6f3b34b9: call 0x6f3afbb0" in txt3)
check("E3 站后 [edi+0x16c] 链", "0x6f3b34c9: lea ecx, [edi + 0x16c]" in txt3)
# own-body containment 复钉（R471 既档）。
ins4, (lo4, hi4) = extent_of(0x6F3B3370)
eq("E3 6f3b3370 extent", (lo4, hi4), (0x6F3B3370, 0x6F3B3529))
check("E3 0x6f3b34b9∈6f3b3370", lo4 <= 0x6F3B34B9 < hi4)

# ── 摘要 ──
lines = [
    "E-0328 R475 DOTA-CINEGATE-EV4（勘正位⑥裁定＋沿留①②顺带）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 勘正裁定＝FUN_6f7c0420 入站 E8 62＋E9 10＝72（e0340 记 71＝勘正位⑥落档·imm32 零口径对齐·e0340 原文不改）",
    "E2 FUN_6f3a78d0 [0x6f3a78d0,0x6f3a7912) 66B/25 条 ret＝[+0x1a8] 槽 getter/校验面（FRAME_FETCH 0x6f0a3300＋FUN_6f185aa0＋cmove 4）",
    "E3 0x6f3b34b9 支级语境＝SetCineScene 分派体「[edi+0x1b8] 写＋duration 上钳两段＋seta 门→call 6f3afbb0（复位）→[edi+0x16c] 链」＝复位在场景参数装配后",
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
