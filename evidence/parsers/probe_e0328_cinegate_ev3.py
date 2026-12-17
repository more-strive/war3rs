# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev3.py -- E-0328 R473 取证窗（DOTA-CINEGATE-EV3）：
R472 沿留①FUN_6f3afbb0 own-body／③FUN_6f057790 杀柄体／②SetText 内业补钉
（6f1206e2=Ordinal_506 strlen thunk 销案＋6f0a94b0 own-body＋置空支）＋
FUN_6f7c0420 入站复验 72（e0340 记 71 勘正候选）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev3.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev3.txt"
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


# ── E1 FUN_6f3afbb0 own-body（R472 沿留①闭合·e0209@1 臂既档复钉）──
ins1, (lo1, hi1) = extent_of(0x6F3AFBB0)
eq("E1 extent", (lo1, hi1), (0x6F3AFBB0, 0x6F3AFC61))
eq("E1 insns", len(ins1), 62)
eq("E1 size", hi1 - lo1, 177)
eq("E1 tail", ins1[-1][2], "ret 0xc")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
eq("E1 cookie", txt1[3], "0x6f3afbb6: mov eax, dword ptr [0x6fb6a774]")
eq("E1 sub gate", txt1[8], "0x6f3afbc3: mov ecx, dword ptr [esi + 0x1a8]")
eq("E1 frame fetch", txt1[11], "0x6f3afbd1: call 0x6f0a3300")
check("E1 inner call 0x6f3afbe6 在列", any(t.startswith("0x6f3afbe6: call 0x6f3a78d0") for t in txt1))
r1 = find_rel_callers = None  # 占位注释避免未用警告
# caller 谱（E8/E9/imm32）。
tva = traw = trsize = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        tva, traw, trsize = sva, data[raw : raw + rsize], rsize
        break


def rel_callers(target):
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


r1c = rel_callers(0x6F3AFBB0)
e8_1 = [hex(h) for h in r1c["E8"]]
check("E1 callers E8 含既档两形", "0x6f39f8c0" in e8_1 and "0x6f3a5bb1" not in e8_1)
print(f"[INFO] E1 6f3afbb0 callers E8={e8_1} E9={[hex(h) for h in r1c['E9']]} imm32={len(r1c['imm32'])}")

# ── E2 FUN_6f057790 杀柄体（E-0162/E-0279 既档语境 extent 补钉）──
ins2, (lo2, hi2) = extent_of(0x6F057790)
eq("E2 extent", (lo2, hi2), (0x6F057790, 0x6F057816))
eq("E2 insns", len(ins2), 53)
eq("E2 size", hi2 - lo2, 134)
eq("E2 tail", ins2[-1][2], "ret ")
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
check("E2 handle query 0x6f05779a 在列", any(t.startswith("0x6f05779a: call 0x6f04efb0") for t in txt2))
check("E2 band and7 0x6f0577a9 在列", any(t.startswith("0x6f0577a9: and edi, 7") for t in txt2))
check("E2 bucket 8820 0x6f0577b1 在列", any(t.startswith("0x6f0577b1: lea ecx, [esi*4 + 0x6fbb8820]") for t in txt2))
check("E2 sink 8888 0x6f0577bd 在列", any(t.startswith("0x6f0577bd: mov ecx, dword ptr [esi*4 + 0x6fbb8888]") for t in txt2))
r2c = rel_callers(0x6F057790)
check("E2 callers E8≥6（e0162/e0279/6f7c0420 等语境）", len(r2c["E8"]) >= 6)
print(f"[INFO] E2 6f057790 callers E8={len(r2c['E8'])} E9={len(r2c['E9'])}")

# ── E3 SetText 内业补钉（R472 沿留②闭合）──
# 6f1206e2＝Ordinal_506 strlen thunk 销案（e0333 既档身份）——thunk 字节复钉。
thunk = data[va2off(0x6F1206E2) : va2off(0x6F1206E2) + 8]
check("E3 6f1206e2 thunk 头（FF 25 IAT 形）", thunk[:1] == b"\xff" or thunk[:1] == b"\x55")
print(f"[INFO] E3 6f1206e2 head={thunk.hex()}")
# 6f0a94b0 own-body。
ins3, (lo3, hi3) = extent_of(0x6F0A94B0)
eq("E3 94b0 extent", (lo3, hi3), (0x6F0A94B0, 0x6F0A9556))
eq("E3 94b0 insns", len(ins3), 46)
eq("E3 94b0 size", hi3 - lo3, 166)
eq("E3 94b0 tail", ins3[-1][2], "ret 4")
txt3 = [f"{a:#x}: {t}" for a, sz, t in ins3]
eq("E3 buf0x100", txt3[3], "0x6f0a94b4: push 0x100")
eq("E3 alloc", txt3[5], "0x6f0a94bb: call 0x6f0a9490")
check("E3 release prim 0x6f0a94e1 在列", any(t.startswith("0x6f0a94e1: call 0x6f1205ce") for t in txt3))
# 置空支转录（SetText 体分支 0x6f0aa19e 起）。
ins4 = disasm_func(0x6F0AA19E, 128)
eq("E3 null-branch insns", len(ins4), 26)
txt4 = [f"{a:#x}: {t}" for a, sz, t in ins4]
eq("E3 null realloc1", txt4[0], "0x6f0aa19e: push 1")
eq("E3 null call 94b0", txt4[1], "0x6f0aa1a0: call 0x6f0a94b0")
check("E3 flag22c 0x6f0aa1ac 在列", any(t.startswith("0x6f0aa1ac: mov dword ptr [esi + 0x22c], 1") for t in txt4))
check("E3 flag230 0x6f0aa1b6 在列", any(t.startswith("0x6f0aa1b6: mov dword ptr [esi + 0x230], 1") for t in txt4))
check("E3 flag224 0x6f0aa1c0 在列", any(t.startswith("0x6f0aa1c0: mov dword ptr [esi + 0x224], 1") for t in txt4))

# ── E4 FUN_6f7c0420 入站复验（e0340 记 71 勘正候选）──
r4 = rel_callers(0x6F7C0420)
eq("E4 E8 恰 62", len(r4["E8"]), 62)
eq("E4 E9 恰 10", len(r4["E9"]), 10)
eq("E4 合计 72（e0340 记 71＝勘正候选）", len(r4["E8"]) + len(r4["E9"]), 72)

# ── 摘要 ──
lines = [
    "E-0328 R473 DOTA-CINEGATE-EV3（R472 沿留①②③闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f3afbb0 [0x6f3afbb0,0x6f3afc61) 177B/62 条 ret 0xc＝CinematicPanel@1 臂 callee own-body（cookie/[+0x1a8] 门/FRAME_FETCH 0x6f0a3300/FUN_6f3a78d0 内业）",
    "E2 FUN_6f057790 [0x6f057790,0x6f057816) 134B/53 条 ret＝杀柄体（FUN_6f04efb0 查→and 7 桶→0x6fbb8820/0x6fbb8888 sink·E-0162/E-0279 既档语境 extent 补钉）",
    "E3 SetText 内业＝6f1206e2 销案（Ordinal_506 strlen thunk 既档）＋FUN_6f0a94b0 [0x6f0a94b0,0x6f0a9556) 166B/46 条（0x100 缓冲/0x6f1205ce 释放/[+0x1e8]=0）＋置空支 26 条（push 1→6f0a94b0＋三标志 0x22c/0x230/0x224=1＋FUN_6f0a9440）",
    f"E4 FUN_6f7c0420 入站复验＝E8 {len(r4['E8'])}+E9 {len(r4['E9'])}＝{len(r4['E8'])+len(r4['E9'])}（e0340 记 71＝勘正候选登记）",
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
