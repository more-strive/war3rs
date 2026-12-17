# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev2.py -- E-0328 R472 取证窗（DOTA-CINEGATE-EV2）：
R471 沿留①③闭合＝FUN_6f0aa130（CTextFrame::SetText）own-body＋FUN_6f39fca0
（CinematicPanel slot3 分派器）own-body＋FUN_6f7c0420 caller 全谱。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev2.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev2.txt"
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


def find_rel_callers(target):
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


def extent_of(va, maxb=1024):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


# ── E1 FUN_6f39fca0＝CinematicPanel slot3 分派器（R471 沿留③闭合）──
ins1, (lo1, hi1) = extent_of(0x6F39FCA0)
eq("E1 extent", (lo1, hi1), (0x6F39FCA0, 0x6F39FCCC))
eq("E1 insns", len(ins1), 17)
eq("E1 size", hi1 - lo1, 44)
eq("E1 tail", ins1[-1][2], "ret 4")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
eq("E1 evt load", txt1[2], "0x6f39fca3: mov eax, dword ptr [ebp + 8]")
eq("E1 evt+8", txt1[3], "0x6f39fca6: mov eax, dword ptr [eax + 8]")
eq("E1 evt0 je", txt1[5], "0x6f39fcac: je 0x6f39fcc3")
eq("E1 evt1 je", txt1[7], "0x6f39fcaf: je 0x6f39fcba")
eq("E1 else1", txt1[8], "0x6f39fcb1: mov eax, 1")
eq("E1 evt1 arm", txt1[11], "0x6f39fcba: call 0x6f39f8b0")
eq("E1 evt0 arm", txt1[14], "0x6f39fcc3: call 0x6f3a5b10")
r = find_rel_callers(0x6F39FCA0)
eq("E1 callers E8/E9/imm32 全零（vt-only）", (len(r["E8"]), len(r["E9"]), len(r["imm32"])), (0, 0, 0))

# ── E2 evt1 臂 FUN_6f39f8b0 ──
ins2, (lo2, hi2) = extent_of(0x6F39F8B0)
eq("E2 extent", (lo2, hi2), (0x6F39F8B0, 0x6F39F8CB))
eq("E2 insns", len(ins2), 7)
eq("E2 size", hi2 - lo2, 27)
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
eq("E2 push1b4", txt2[3], "0x6f39f8ba: push dword ptr [ecx + 0x1b4]")
eq("E2 callee", txt2[4], "0x6f39f8c0: call 0x6f3afbb0")
eq("E2 ret1", txt2[5], "0x6f39f8c5: mov eax, 1")

# ── E3 FUN_6f0aa130＝CTextFrame::SetText own-body（R471 沿留①闭合）──
ins3, (lo3, hi3) = extent_of(0x6F0AA130)
eq("E3 extent", (lo3, hi3), (0x6F0AA130, 0x6F0AA20E))
eq("E3 insns", len(ins3), 62)
eq("E3 size", hi3 - lo3, 222)
eq("E3 tail", ins3[-1][2], "ret 4")
txt3 = [f"{a:#x}: {t}" for a, sz, t in ins3]
eq("E3 arg load", txt3[5], "0x6f0aa136: mov edi, dword ptr [ebp + 8]")
eq("E3 null gate", txt3[8], "0x6f0aa13d: je 0x6f0aa19e")
eq("E3 copy/metric", txt3[10], "0x6f0aa140: call 0x6f1206e2")
eq("E3 cap field", txt3[11], "0x6f0aa145: cmp dword ptr [esi + 0x1e8], 0")
# 6f392740 两站（R471 定谳①互证：push 0＝SetText(null) 置空）。
r3 = find_rel_callers(0x6F0AA130)
check(
    "E3 6f392740 两站在列（0x6f392761/0x6f39276e）",
    0x6F392761 in r3["E8"] and 0x6F39276E in r3["E8"],
)
check("E3 caller 高频域（E8≥200·全域文本帧写字）", len(r3["E8"]) >= 200)
check("E3 imm32 零", len(r3["imm32"]) == 0)
check("E3 E9 恰 4", len(r3["E9"]) == 4)
# 既档身份 join：e0126 勘误「FUN_6f0aa130=CTextFrame::SetText」（HEAD blob）。
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0126.md"], capture_output=True)
eq("E3 e0126 blob readable", p.returncode, 0)
check("E3 e0126 勘误行在档（SetText 身份）", "FUN_6f0aa130=CTextFrame::SetText".encode() in p.stdout)

# ── E4 FUN_6f7c0420 caller 全谱＝跨域共享清理原语（R471 沿留②闭合）──
r4 = find_rel_callers(0x6F7C0420)
eq("E4 E8 恰 62", len(r4["E8"]), 62)
eq("E4 E9 恰 10", len(r4["E9"]), 10)
eq("E4 imm32 零", len(r4["imm32"]), 0)
# 既档站 join：R471 own-body 两站/e0333e 清忙位体两站/0x3a2ab0 包装族/R471 补间清理两站。
must = [0x6F392749, 0x6F392754, 0x6F3924B3, 0x6F3924BE, 0x6F32E056, 0x6F32E089]
missing = [hex(m) for m in must if m not in r4["E8"]]
check(
    f"E4 既档站全在列 missing={missing}",
    not missing,
)
# 域带分布计数（0x6f28-0x2e 菜单带为主）。
menu_band = [h for h in r4["E8"] if 0x6F280000 <= h < 0x6F2F0000]
check("E4 菜单带站数≥30（全域共享原语判读）", len(menu_band) >= 30)
# own-body 复钉（R471 定谳①callee 面）。
ins5, (lo5, hi5) = extent_of(0x6F7C0420)
eq("E5 own extent", (lo5, hi5), (0x6F7C0420, 0x6F7C0421 + 0x33))
eq("E5 own insns", len(ins5), 13)
txt5 = [f"{a:#x}: {t}" for a, sz, t in ins5]
eq("E5 busy gate", txt5[4], "0x6f7c0428: je 0x6f7c0452")
eq("E5 release", txt5[5], "0x6f7c042a: call 0x6f057790")
eq("E5 five-field clear", txt5[10], "0x6f7c044b: mov dword ptr [esi + 8], 0")

# ── 摘要 ──
lines = [
    "E-0328 R472 DOTA-CINEGATE-EV2（R471 沿留①②③闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    f"E1 FUN_6f39fca0 [0x6f39fca0,0x6f39fccc) 44B/17 条 ret 4＝CinematicPanel slot3 分派器（evt0→6f3a5b10 复位臂/evt1→6f39f8b0/else 1）·三通道全零＝vt-only",
    "E2 evt1 臂 FUN_6f39f8b0 [0x6f39f8b0,0x6f39f8cb) 27B＝[+0x1b4]→FUN_6f3afbb0（新 callee 沿留）",
    f"E3 FUN_6f0aa130 [0x6f0aa130,0x6f0aa20e) 222B/62 条 ret 4＝CTextFrame::SetText（e0126 勘误既档身份 extent 补钉·6f392740 两站 push 0=SetText(null) 置空互证）·E8 恰 {len(r3['E8'])}/E9 恰 {len(r3['E9'])}/imm32 零",
    f"E4 FUN_6f7c0420 caller 全谱＝E8 恰 {len(r4['E8'])}/E9 恰 {len(r4['E9'])}/imm32 零＝跨域共享清理原语（菜单带 {len(menu_band)} 站·既档站全在列）",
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
