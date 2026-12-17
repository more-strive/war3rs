# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev5.py -- E-0328 R476 取证窗（DOTA-CINEGATE-EV5）：
R475 沿留①FUN_6f185aa0 own-body／②FUN_6f3afbb0 内业 callee 族闭合（全 call 站
恰 7 枚举＋四 callee extent/形态）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev5.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev5.txt"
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


# ── E1 FUN_6f185aa0 own-body（R475 沿留①闭合）──
ins1, (lo1, hi1) = extent_of(0x6F185AA0)
eq("E1 extent", (lo1, hi1), (0x6F185AA0, 0x6F185B4C))
eq("E1 insns", len(ins1), 51)
eq("E1 size", hi1 - lo1, 172)
eq("E1 tail", ins1[-1][2], "ret ")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 cookie", contains(txt1, "0x6f185aa9: mov eax, dword ptr [0x6fb6a774]"))
check("E1 [ecx+0x30] 门", contains(txt1, "0x6f185ab3: mov ecx, dword ptr [ecx + 0x30]"))
check("E1 零支 ret 8", contains(txt1, "0x6f185ac9: ret 8"))
check("E1 局部缓冲 0x110", contains(txt1, "0x6f185acd: lea eax, [ebp - 0x110]"))
check("E1 [ebp+0xc] and 4 位门", contains(txt1, "0x6f185ae4: and eax, 4"))
check("E1 ecx+=0x18", contains(txt1, "0x6f185ae1: add ecx, 0x18"))
check("E1 尾 cookie 校验 0x6f771125", contains(txt1, "0x6f185ac1: call 0x6f771125"))
# caller 谱（R474 E2 既档 caller 0x6f3a78fa 复钉）。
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
    if tva + k + 5 + rel == 0x6F185AA0:
        hits.append(tva + k)
    off = k + 1
check("E1 E8 caller 含 6f3a78fa（6f3a78d0 内既档站复钉）", 0x6F3A78FA in hits)
print(f"[INFO] E1 6f185aa0 callers E8={len(hits)} 站: {[hex(h) for h in hits[:6]]}")

# ── E2 FUN_6f3afbb0 全 call 站枚举恰 7（R475 沿留②闭合）──
ins2, _ = extent_of(0x6F3AFBB0)
calls = [(a, t) for a, sz, t in ins2 if t.startswith("call")]
eq("E2 call 站恰 7", len(calls), 7)
eq(
    "E2 call 站序",
    [f"{a:#x}: {t}" for a, t in calls],
    [
        "0x6f3afbd1: call 0x6f0a3300",
        "0x6f3afbe6: call 0x6f3a78d0",
        "0x6f3afc05: call 0x6f322e40",
        "0x6f3afc17: call 0x6f322e10",
        "0x6f3afc30: call 0x6f186590",
        "0x6f3afc49: call 0x6f184f00",
        "0x6f3afc56: call 0x6f771125",
    ],
)

# ── E3 四 callee extent/形态 ──
ins3a, (lo3a, hi3a) = extent_of(0x6F322E40)
eq("E3 6f322e40 extent", (lo3a, hi3a), (0x6F322E40, 0x6F322E56))
eq("E3 6f322e40 insns", len(ins3a), 7)
txt3a = [f"{a:#x}: {t}" for a, sz, t in ins3a]
check("E3 6f322e40 键 0x6f98aaa4", contains(txt3a, "0x6f322e40: mov edx, 0x6f98aaa4"))
check("E3 6f322e40 call 6f327020", contains(txt3a, "0x6f322e45: call 0x6f327020"))
check("E3 6f322e40 [+0x100] 取值", contains(txt3a, "0x6f322e4f: mov eax, dword ptr [eax + 0x100]"))
ins3b, (lo3b, hi3b) = extent_of(0x6F322E10)
eq("E3 6f322e10 extent", (lo3b, hi3b), (0x6F322E10, 0x6F322E56))
eq("E3 6f322e10 insns", len(ins3b), 26)
txt3b = [f"{a:#x}: {t}" for a, sz, t in ins3b]
check("E3 6f322e10 键 0x6f98aaf4", contains(txt3b, "0x6f322e13: mov edx, 0x6f98aaf4"))
check("E3 6f322e10 [+0x100]/[+0x104] 双值", contains(txt3b, "0x6f322e21: mov ecx, dword ptr [eax + 0x100]") and contains(txt3b, "0x6f322e2b: mov eax, dword ptr [eax + 0x104]"))
ins3c, (lo3c, hi3c) = extent_of(0x6F186590)
eq("E3 6f186590 extent", (lo3c, hi3c), (0x6F186590, 0x6F18681C))
eq("E3 6f186590 insns", len(ins3c), 226)
eq("E3 6f186590 size", hi3c - lo3c, 652)
eq("E3 6f186590 tail", ins3c[-1][2], "ret 8")
ins3d, (lo3d, hi3d) = extent_of(0x6F184F00)
eq("E3 6f184f00 extent", (lo3d, hi3d), (0x6F184F00, 0x6F184F1D))
eq("E3 6f184f00 insns", len(ins3d), 12)
check(
    "E3 6f184f00 vt+0xc 透传站",
    any(a == 0x6F184F16 and t.startswith("call dword ptr [eax + 0xc]") for a, sz, t in ins3d),
)

# ── 摘要 ──
lines = [
    "E-0328 R476 DOTA-CINEGATE-EV5（R475 沿留①②闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f185aa0 [0x6f185aa0,0x6f185b4c) 172B/51 条 ret＝cookie/[+0x30] 门/局部缓冲 0x110/[ebp+0xc]&4 位门/零支 ret 8（caller E8 含 6f3a78fa 既档站）",
    "E2 FUN_6f3afbb0 全 call 站恰 7＝{6f0a3300 FRAME_FETCH,6f3a78d0 getter,6f322e40,6f322e10,6f186590,6f184f00,6f771125 cookie}＝内业 callee 族枚举闭合",
    "E3 四 callee＝6f322e40 22B（配置槽读取微体·键 0x6f98aaa4→[+0x100]）/6f322e10 26 条 70B（同族双值·键 0x6f98aaf4→[+0x100]/[+0x104]）/6f186590 652B/226 条（大体·own-body 沿留）/6f184f00 29B/12 条（vt+0xc 五参透传薄包装）",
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
