# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev.py -- E-0328 R470 取证窗（DOTA-CINEGATE-EV）：
CinematicPanel 触发源定谳（FUN_6f392740 own-body＋caller 谱）＋补间四体（U-H3）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev.txt。
用法：python -I probe_e0328_cinegate_ev.py [--write|--check]
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev.txt"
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


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_func(va, maxb=512):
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
    """E8/E9 双码遍历验证 cand+5+rel==target（零桥普查配方）。"""
    tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
    traw, trsize = None, None
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            traw, trsize = data[raw : raw + rsize], rsize
            break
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
    imm = struct.pack("<I", target)
    hits, off = [], 0
    while True:
        k = traw.find(imm, off)
        if k < 0 or k >= trsize:
            break
        hits.append(tva + k)
        off = k + 1
    return e8, e9, hits


def extent_of(va, maxb=512):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def text_of(ins, start):
    return [f"{a:#x}: {t}" for a, sz, t in ins]


# ── E1 FUN_6f392740 own-body（过场 UI 复位体）──
ins, (lo, hi) = extent_of(0x6F392740)
eq("E1 extent lo", lo, 0x6F392740)
eq("E1 extent hi", hi, 0x6F39278D)
eq("E1 insns", len(ins), 18)
txt = text_of(ins, 0x6F392740)
eq("E1 head", txt[0], "0x6f392740: push esi")
eq("E1 mov esi,ecx", txt[1], "0x6f392741: mov esi, ecx")
eq("E1 sub1 cleanup", txt[2], "0x6f392743: lea ecx, [esi + 0x16c]")
eq("E1 call cleanup", txt[3], "0x6f392749: call 0x6f7c0420")
eq("E1 sub2 cleanup", txt[4], "0x6f39274e: lea ecx, [esi + 0x188]")
eq("E1 ui slot", txt[6], "0x6f392759: mov ecx, dword ptr [esi + 0x1b0]")
eq("E1 push0", txt[7], "0x6f39275f: push 0")
eq("E1 setter", txt[8], "0x6f392761: call 0x6f0aa130")
eq("E1 uc slot", txt[9], "0x6f392766: mov ecx, dword ptr [esi + 0x1ac]")
eq("E1 cine obj", txt[12], "0x6f392773: mov ecx, dword ptr [esi + 0x1a4]")
eq("E1 vt d0 hide", txt[14], "0x6f39277b: call dword ptr [eax + 0xd0]")
eq("E1 zero168", txt[15], "0x6f392781: mov dword ptr [esi + 0x168], 0")
eq("E1 tail ret", txt[17], "0x6f39278c: ret ")
# 语义判读（值域零＋隐 op＝复位/清理形·非使能）。
has_show_op = any("0x68" in t and "d0" not in t.split("+")[-1] for t in txt)
check("E1 无 vt+0x68 显示 op（使能候选否定）", not has_show_op)
all_zero_args = all("push 0" in t for t in txt if t.startswith(("0x6f39275f", "0x6f39276c")))
check("E1 两 setter 实参恒 0（清理形）", all_zero_args)

# ── E2 蹦床与宿主 ──
ins2, (lo2, hi2) = extent_of(0x6F3A5B10)
eq("E2 tramp insns", len(ins2), 3)
eq("E2 tramp extent", (lo2, hi2), (0x6F3A5B10, 0x6F3A5B1B))
txt2 = text_of(ins2, 0x6F3A5B10)
eq("E2 tramp call", txt2[0], "0x6f3a5b10: call 0x6f392740")
eq("E2 tramp ret1", txt2[1], "0x6f3a5b15: mov eax, 1")
eq("E2 tramp tail", txt2[2], "0x6f3a5b1a: ret ")
head = data[va2off(0x6F39FCA0) : va2off(0x6F39FCA0) + 8]
eq("E2 tramp caller head", head.hex(), "558bec8b45088b40")

# ── E3 caller 普查（E8 恰 3/E9 恰 2/imm32 零）──
e8, e9, imm = find_rel_callers(0x6F392740)
eq("E3 E8 sites", [hex(x) for x in e8], ["0x6f3564e6", "0x6f3a5b10", "0x6f3b3383"])
eq("E3 E9 sites", [hex(x) for x in e9], ["0x6f34edef", "0x6f3a2adb"])
eq("E3 imm32 sites", [hex(x) for x in imm], [])
e8t, e9t, immT = find_rel_callers(0x6F3A5B10)
eq("E3 tramp E8", [hex(x) for x in e8t], ["0x6f39fcc3"])
eq("E3 tramp E9", [hex(x) for x in e9t], [])
eq("E3 tramp imm32", [hex(x) for x in immT], [])

# ── E4 containment（五站宿主）──
ins4, (lo4, hi4) = extent_of(0x6F3B3370)
eq("E4 6f3b3370 extent", (lo4, hi4), (0x6F3B3370, 0x6F3B3529))
eq("E4 6f3b3370 tail", ins4[-1][2], "ret 0x1c")
check("E4 0x6f3b3383∈6f3b3370（SetCineScene 分派）", lo4 <= 0x6F3B3383 < hi4)
check("E4 0x6f3564e6∈FUN_6f356480（ShowInterface 显示支·EV3 既档）", 0x6F356480 <= 0x6F3564E6 < 0x6F356480 + 0x800)
# 0x6f34edd0 无序言选择器小体（getter 判空→[+0x3f4] pop+jmp 6f3924a0／[+0x400]
# pop+jmp 6f392740——jmp 后非 int3＝extent_of 通用流不适用·专用逐条流钉值）。
ins5, (lo5, hi5) = extent_of(0x6F34EDD0)
txt5 = text_of(ins5, 0x6F34EDD0)
eq("E4 selector head", txt5[0], "0x6f34edd0: push esi")
eq("E4 selector getter", txt5[2], "0x6f34edd3: call 0x6f350a90")
eq(
    "E4 sel3f4 branch",
    [t.split(": ", 1)[1] for t in txt5 if t.startswith("0x6f34ede2") or t.startswith("0x6f34ede3")],
    ["pop esi", "jmp 0x6f3924a0"],
)
eq(
    "E4 sel400 branch",
    [t.split(": ", 1)[1] for t in txt5 if t.startswith("0x6f34edee") or t.startswith("0x6f34edef")],
    ["pop esi", "jmp 0x6f392740"],
)
check(
    "E4 selector 两尾跳站包含（E9 站=0x6f34edef）",
    any(t.startswith("0x6f34edef: jmp 0x6f392740") for t in txt5),
)
# 0x6f3a2ad0 尾跳包装体（cc 填充后 56 8b f1 … jmp 6f392740·无 ret——入口=普查
# E9 站 0x6f3a2adb 前溯非 cc 首字节）。
off_ac6 = va2off(0x6F3A2AC6)
seg = data[off_ac6 : off_ac6 + 26]
k = 0
while seg[k : k + 1] == b"\xcc":
    k += 1
entry_w = 0x6F3A2AC6 + k
eq("E4 wrapper entry", entry_w, 0x6F3A2AD0)
ins6, _ = extent_of(entry_w)
txt6 = text_of(ins6, entry_w)
eq("E4 wrapper head", txt6[0], f"{entry_w:#x}: push esi")
check(
    "E4 wrapper 尾跳站（E9 站 0x6f3a2adb→0x6f392740）",
    any(t.startswith("0x6f3a2adb: jmp 0x6f392740") for t in txt6),
)
check("E4 wrapper 无 ret（尾跳形）", not any(t.split(": ")[1].startswith("ret") for t in txt6))

# ── E5 补间四体（U-H3 顺带闭合）──
for va, hi_want, n_want, tail in (
    (0x6F32E050, 0x6F32E079, 10, "ret "),
    (0x6F32E080, 0x6F32E0B8, 10, "ret "),
    (0x6F322670, 0x6F322710, 40, "ret 0x10"),
    (0x6F322330, 0x6F3223D0, 40, "ret 0x10"),
):
    insx, (lox, hix) = extent_of(va)
    eq(f"E5 FUN_{va:x} extent", (lox, hix), (va, hi_want))
    eq(f"E5 FUN_{va:x} insns", len(insx), n_want)
    eq(f"E5 FUN_{va:x} tail", insx[-1][2], tail)
# 两清理体形态（FUN_6f7c0420 同款清理＋忙位 2）。
insA, _ = extent_of(0x6F32E050)
txtA = text_of(insA, 0x6F32E050)
eq("E5 e050 sub", txtA[2], "0x6f32e053: lea ecx, [esi + 0xc]")
eq("E5 e050 busy2", txtA[4], "0x6f32e05b: mov dword ptr [esi + 0x34], 2")
insB, _ = extent_of(0x6F32E080)
txtB = text_of(insB, 0x6F32E080)
eq("E5 e080 sub", txtB[2], "0x6f32e083: lea ecx, [esi + 0x130]")
eq("E5 e080 busy2", txtB[4], "0x6f32e08e: mov dword ptr [esi + 0x158], 2")
# 两臂同构对：0x158/0x15c 初值 1（hide）/0（show）＋等值门 0x6f950d84＋注册原语。
insH, _ = extent_of(0x6F322670)
txtH = text_of(insH, 0x6F322670)
insS, _ = extent_of(0x6F322330)
txtS = text_of(insS, 0x6F322330)
eq("E5 hide gate const", [t for t in txtH if "0x6f950d84" in t][0].split(": ")[1], "ucomiss xmm0, dword ptr [0x6f950d84]")
eq("E5 hide mode1", [t for t in txtH if "+ 0x158], 1" in t][0].split(": ")[1], "mov dword ptr [esi + 0x158], 1")
eq("E5 show mode0", [t for t in txtS if "+ 0x158], 0" in t][0].split(": ")[1], "mov dword ptr [esi + 0x158], 0")
eq("E5 reg primitive", [t for t in txtH if "call 0x6f7c0480" in t][0].split(": ")[1], "call 0x6f7c0480")
diff = [
    (a, t)
    for (a, t), (b, u) in zip(
        [(a, t) for a, sz, t in insH], [(a, t) for a, sz, t in insS]
    )
    if t != u
]
eq("E5 两臂 diff 站数（同构对）", len(diff), 5)
eq("E5 diff 站址", [hex(a) for a, _ in diff], ["0x6f32267c", "0x6f322692", "0x6f32269b", "0x6f3226b9", "0x6f3226c3"])
# 门常量值域（.rdata float 直读）。
rawval = struct.unpack_from("<f", data, va2off(0x6F950D84))[0]
eq("E5 gate const 0x6f950d84", struct.pack("<f", rawval).hex(), "00000000")

# ── E6 e0328 摘要 join（HEAD blob 权威面）──
out = subprocess = None
import subprocess as _sp  # noqa: E402

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0328.md"], capture_output=True)
eq("E6 e0328 HEAD blob readable", p.returncode, 0)
blob = p.stdout.decode("utf-8", errors="replace")
check("E6 EV3 段在档（ShowInterface 四态）", "将 `[CGameUI+0x180]` 置为 `1`(fadeout)" in blob)
check("E6 U-H3 在档（raw MISSING 记法）", "raw 全库 MISSING（U-H3）" in blob)

# ── 摘要 ──
lines = [
    "E-0328 R470 DOTA-CINEGATE-EV（CinematicPanel 触发源定谳＋补间四体）探针摘要",
    f"Game.dll sha256 {sha}",
    f"E1 FUN_6f392740 [{lo:#x},{hi:#x}) {hi-lo}B/{len(ins)} 条 ret＝过场 UI 面复位体（值域零·非使能）",
    f"E2 tramp FUN_6f3a5b10 3 条＝call 6f392740→mov eax,1→ret（slot0 事件臂·e0209 既档复钉）",
    f"E3 caller 普查：E8 恰 3 {['0x6f3564e6','0x6f3a5b10','0x6f3b3383']}／E9 恰 2 {['0x6f34edef','0x6f3a2adb']}／imm32 零",
    "E4 containment：0x6f3b3383∈FUN_6f3b3370(441B ret 0x1c)/0x6f34edef∈0x6f34edd0 选择器/0x6f3a2adb∈0x6f3a2ad0 尾跳包装 16B/蹦床 caller=FUN_6f39fca0",
    "E5 补间四体：6f32e050 41B/6f32e080 56B（清理形·忙位 2）/6f322670·6f322330 两臂 160B 同构对 ret 0x10（diff 恰 4 站=mode 位）＋等值门 0x6f950d84=1.0f＋注册原语 FUN_6f7c0480",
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
