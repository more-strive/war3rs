# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev20e.py -- E-0328 R505 取证窗（DOTA-CINEGATE-EV20 续棒四）：
R504 沿留②闭合＝FUN_6f2edd80 own-body 逐句全形（659B/182 条裸 ret·ZFog 雾幕安装体·
e0297 既档业务名 join）＝182 行一次探针全转录（SEQ 钉值表机器读数为准）＋callee census
33 站/27 callee 种（vcall [eax+0xe8] e0297「vt+0xe8 装」join·FUN_6f0a3300 FRAME_FETCH
e0281 join·FUN_6f185530＝EV19 FUN_6f185540 兄弟·FUN_6f1206e2 R474 既档·FUN_6f184f00
R475 既档·FUN_6f2e91e0 R504 既档·FUN_6f186520＝alpha 状态机第三形态新钉〔6f186590/
6f186820 族第三兄弟〕·0x6f02axxx 控件域族·0x6f18exxx 帧域族）＋数据引用（双串锚
0x6f952d1c/0x6f97bba8 e0297 既档＋模板五键 0x6f951bc4/bd8/be0/be4/bec 新钉＋
0x6f2aec70 函数指针＝R504 帧推进计数器宿主注册进状态机）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20e.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20e.txt"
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


def extent_of(va, maxb=4096):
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


# ── E1 extent 复验（R504 定谳①复验）＋既档站∈域 ──
ins1 = extent_of(0x6F2EDD80)
l1 = ins1[-1]
eq("E1 FUN_6f2edd80 extent 复验", (ins1[0][0], l1[0] + l1[1]), (0x6F2EDD80, 0x6F2EE013))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (182, 659))
eq("E1 tail", l1[2], "ret ")
check("E1 站 0x6f2edfc4∈域（R504 既档）", any(a == 0x6F2EDFC4 for a, _, _ in ins1))
T1 = txt(ins1)

# ── E2 own-body 逐句全形＝182 行一次探针全转录 ──
eq("E2 全行数", len(T1), 182)
seq("E2", T1, (
    ("0x6f2edd80", "push ebp"),
    ("0x6f2edd81", "mov ebp, esp"),
    ("0x6f2edd83", "sub esp, 0x224"),
    ("0x6f2edd89", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f2edd8e", "xor eax, ebp"),
    ("0x6f2edd90", "mov dword ptr [ebp - 4], eax"),
    ("0x6f2edd93", "push ebx"),
    ("0x6f2edd94", "mov ebx, ecx"),
    ("0x6f2edd96", "push edi"),
    ("0x6f2edd97", "push 0x6f765130"),
    ("0x6f2edd9c", "push 0"),
    ("0x6f2edd9e", "mov eax, dword ptr [ebx]"),
    ("0x6f2edda0", "lea ecx, [ebx + 0x2dc]"),
    ("0x6f2edda6", "push ecx"),
    ("0x6f2edda7", "mov ecx, ebx"),
    ("0x6f2edda9", "mov dword ptr [ebx + 0x1bc], 0"),
    ("0x6f2eddb3", "call dword ptr [eax + 0xe8]"),
    ("0x6f2eddb9", "mov ecx, ebx"),
    ("0x6f2eddbb", "call 0x6f0a3300"),
    ("0x6f2eddc0", "mov edi, eax"),
    ("0x6f2eddc2", "mov dword ptr [ebp - 0x218], edi"),
    ("0x6f2eddc8", "test edi, edi"),
    ("0x6f2eddca", "jne 0x6f2eddde"),
    ("0x6f2eddcc", "pop edi"),
    ("0x6f2eddcd", "xor eax, eax"),
    ("0x6f2eddcf", "pop ebx"),
    ("0x6f2eddd0", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f2eddd3", "xor ecx, ebp"),
    ("0x6f2eddd5", "call 0x6f771125"),
    ("0x6f2eddda", "mov esp, ebp"),
    ("0x6f2edddc", "pop ebp"),
    ("0x6f2edddd", "ret "),
    ("0x6f2eddde", "mov ecx, edi"),
    ("0x6f2edde0", "call 0x6f185530"),
    ("0x6f2edde5", "mov dword ptr [ebx + 0x1c4], eax"),
    ("0x6f2eddeb", "test eax, eax"),
    ("0x6f2edded", "je 0x6f2eddcc"),
    ("0x6f2eddef", "push esi"),
    ("0x6f2eddf0", "call 0x6f023e00"),
    ("0x6f2eddf5", "mov esi, eax"),
    ("0x6f2eddf7", "push 2"),
    ("0x6f2eddf9", "push 0xc"),
    ("0x6f2eddfb", "mov ecx, esi"),
    ("0x6f2eddfd", "call 0x6f023310"),
    ("0x6f2ede02", "push 2"),
    ("0x6f2ede04", "push 0xb"),
    ("0x6f2ede06", "mov ecx, esi"),
    ("0x6f2ede08", "call 0x6f023310"),
    ("0x6f2ede0d", "push 0x104"),
    ("0x6f2ede12", "lea edx, [ebp - 0x20c]"),
    ("0x6f2ede18", "lea ecx, [ebx + 0x2dc]"),
    ("0x6f2ede1e", "call 0x6f154050"),
    ("0x6f2ede23", "lea eax, [ebp - 0x20c]"),
    ("0x6f2ede29", "push eax"),
    ("0x6f2ede2a", "call 0x6f1206e2"),
    ("0x6f2ede2f", "dec eax"),
    ("0x6f2ede30", "js 0x6f2ede50"),
    ("0x6f2ede32", "mov cl, byte ptr [ebp + eax - 0x20c]"),
    ("0x6f2ede39", "cmp cl, 0x2e"),
    ("0x6f2ede3c", "je 0x6f2ede48"),
    ("0x6f2ede3e", "cmp cl, 0x5c"),
    ("0x6f2ede41", "je 0x6f2ede50"),
    ("0x6f2ede43", "dec eax"),
    ("0x6f2ede44", "jns 0x6f2ede32"),
    ("0x6f2ede46", "jmp 0x6f2ede50"),
    ("0x6f2ede48", "mov byte ptr [ebp + eax - 0x20c], 0"),
    ("0x6f2ede50", "push 0x6f97bba8"),
    ("0x6f2ede55", "lea eax, [ebp - 0x20c]"),
    ("0x6f2ede5b", "push eax"),
    ("0x6f2ede5c", "push 0x6f952d1c"),
    ("0x6f2ede61", "lea eax, [ebp - 0x108]"),
    ("0x6f2ede67", "push 0x104"),
    ("0x6f2ede6c", "push eax"),
    ("0x6f2ede6d", "call 0x6f1205d4"),
    ("0x6f2ede72", "add esp, 0x14"),
    ("0x6f2ede75", "lea ecx, [ebp - 0x108]"),
    ("0x6f2ede7b", "call 0x6f02a650"),
    ("0x6f2ede80", "test eax, eax"),
    ("0x6f2ede82", "je 0x6f2edf9e"),
    ("0x6f2ede88", "push 0"),
    ("0x6f2ede8a", "mov edx, 0x6f951bc4"),
    ("0x6f2ede8f", "mov dword ptr [ebp - 0x210], 0"),
    ("0x6f2ede99", "lea ecx, [ebp - 0x108]"),
    ("0x6f2ede9f", "call 0x6f02a380"),
    ("0x6f2edea4", "push 0"),
    ("0x6f2edea6", "mov edx, 0x6f951bd8"),
    ("0x6f2edeab", "lea ecx, [ebp - 0x108]"),
    ("0x6f2edeb1", "mov esi, eax"),
    ("0x6f2edeb3", "call 0x6f02a2f0"),
    ("0x6f2edeb8", "fstp dword ptr [ebp - 0x220]"),
    ("0x6f2edebe", "push 0"),
    ("0x6f2edec0", "mov edx, 0x6f951be0"),
    ("0x6f2edec5", "lea ecx, [ebp - 0x108]"),
    ("0x6f2edecb", "call 0x6f02a2f0"),
    ("0x6f2eded0", "fstp dword ptr [ebp - 0x214]"),
    ("0x6f2eded6", "push 0"),
    ("0x6f2eded8", "mov edx, 0x6f951be4"),
    ("0x6f2ededd", "lea ecx, [ebp - 0x108]"),
    ("0x6f2edee3", "call 0x6f02a2f0"),
    ("0x6f2edee8", "push 0"),
    ("0x6f2edeea", "push 0x6f951bec"),
    ("0x6f2edeef", "lea edx, [ebp - 0x108]"),
    ("0x6f2edef5", "lea ecx, [ebp - 0x224]"),
    ("0x6f2edefb", "fstp dword ptr [ebp - 0x21c]"),
    ("0x6f2edf01", "call 0x6f02a260"),
    ("0x6f2edf06", "mov eax, dword ptr [eax]"),
    ("0x6f2edf08", "mov dword ptr [ebp - 0x210], eax"),
    ("0x6f2edf0e", "call 0x6f191320"),
    ("0x6f2edf13", "mov edi, eax"),
    ("0x6f2edf15", "mov edx, 1"),
    ("0x6f2edf1a", "push esi"),
    ("0x6f2edf1b", "mov ecx, edi"),
    ("0x6f2edf1d", "call 0x6f18ed90"),
    ("0x6f2edf22", "lea eax, [ebp - 0x210]"),
    ("0x6f2edf28", "xor edx, edx"),
    ("0x6f2edf2a", "push eax"),
    ("0x6f2edf2b", "mov ecx, edi"),
    ("0x6f2edf2d", "call 0x6f18ebc0"),
    ("0x6f2edf32", "movss xmm0, dword ptr [ebp - 0x21c]"),
    ("0x6f2edf3a", "mov edx, 2"),
    ("0x6f2edf3f", "push ecx"),
    ("0x6f2edf40", "mov ecx, edi"),
    ("0x6f2edf42", "movss dword ptr [esp], xmm0"),
    ("0x6f2edf47", "call 0x6f18ed50"),
    ("0x6f2edf4c", "movss xmm0, dword ptr [ebp - 0x220]"),
    ("0x6f2edf54", "mov edx, 3"),
    ("0x6f2edf59", "push ecx"),
    ("0x6f2edf5a", "mov ecx, edi"),
    ("0x6f2edf5c", "movss dword ptr [esp], xmm0"),
    ("0x6f2edf61", "call 0x6f18ed50"),
    ("0x6f2edf66", "movss xmm0, dword ptr [ebp - 0x214]"),
    ("0x6f2edf6e", "mov edx, 4"),
    ("0x6f2edf73", "push ecx"),
    ("0x6f2edf74", "mov ecx, edi"),
    ("0x6f2edf76", "movss dword ptr [esp], xmm0"),
    ("0x6f2edf7b", "call 0x6f18ed50"),
    ("0x6f2edf80", "mov ecx, ebx"),
    ("0x6f2edf82", "call 0x6f0a1500"),
    ("0x6f2edf87", "push 0"),
    ("0x6f2edf89", "push edi"),
    ("0x6f2edf8a", "mov ecx, ebx"),
    ("0x6f2edf8c", "call 0x6f0a25b0"),
    ("0x6f2edf91", "mov ecx, edi"),
    ("0x6f2edf93", "call 0x6f04f1a0"),
    ("0x6f2edf98", "mov edi, dword ptr [ebp - 0x218]"),
    ("0x6f2edf9e", "xor ecx, ecx"),
    ("0x6f2edfa0", "call 0x6f77c2e0"),
    ("0x6f2edfa5", "push ebx"),
    ("0x6f2edfa6", "mov edx, 0x6f2aec70"),
    ("0x6f2edfab", "mov ecx, edi"),
    ("0x6f2edfad", "call 0x6f186520"),
    ("0x6f2edfb2", "push 0"),
    ("0x6f2edfb4", "mov ecx, ebx"),
    ("0x6f2edfb6", "call 0x6f2e91e0"),
    ("0x6f2edfbb", "push 0x200"),
    ("0x6f2edfc0", "xor edx, edx"),
    ("0x6f2edfc2", "mov ecx, edi"),
    ("0x6f2edfc4", "call 0x6f186820"),
    ("0x6f2edfc9", "push 0"),
    ("0x6f2edfcb", "push ecx"),
    ("0x6f2edfcc", "xor edx, edx"),
    ("0x6f2edfce", "mov dword ptr [esp], 0"),
    ("0x6f2edfd5", "mov ecx, edi"),
    ("0x6f2edfd7", "fstp st(0)"),
    ("0x6f2edfd9", "call 0x6f184f00"),
    ("0x6f2edfde", "push 1"),
    ("0x6f2edfe0", "mov edx, 0x4000000"),
    ("0x6f2edfe5", "mov ecx, edi"),
    ("0x6f2edfe7", "call 0x6f186d40"),
    ("0x6f2edfec", "mov ecx, ebx"),
    ("0x6f2edfee", "call 0x6f2e1870"),
    ("0x6f2edff3", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f2edff6", "mov eax, 1"),
    ("0x6f2edffb", "pop esi"),
    ("0x6f2edffc", "pop edi"),
    ("0x6f2edffd", "mov dword ptr [ebx + 0x1c0], 0"),
    ("0x6f2ee007", "xor ecx, ebp"),
    ("0x6f2ee009", "pop ebx"),
    ("0x6f2ee00a", "call 0x6f771125"),
    ("0x6f2ee00f", "mov esp, ebp"),
    ("0x6f2ee011", "pop ebp"),
    ("0x6f2ee012", "ret ")
))

# ── E3 callee census（机器读数）──
CENSUS = {
    "dword ptr [eax + 0xe8]": (1, ["0x6f2eddb3"]),
    "0x6f0a3300": (1, ["0x6f2eddbb"]),
    "0x6f771125": (2, ["0x6f2eddd5", "0x6f2ee00a"]),
    "0x6f185530": (1, ["0x6f2edde0"]),
    "0x6f023e00": (1, ["0x6f2eddf0"]),
    "0x6f023310": (2, ["0x6f2eddfd", "0x6f2ede08"]),
    "0x6f154050": (1, ["0x6f2ede1e"]),
    "0x6f1206e2": (1, ["0x6f2ede2a"]),
    "0x6f1205d4": (1, ["0x6f2ede6d"]),
    "0x6f02a650": (1, ["0x6f2ede7b"]),
    "0x6f02a380": (1, ["0x6f2ede9f"]),
    "0x6f02a2f0": (3, ["0x6f2edeb3", "0x6f2edecb", "0x6f2edee3"]),
    "0x6f02a260": (1, ["0x6f2edf01"]),
    "0x6f191320": (1, ["0x6f2edf0e"]),
    "0x6f18ed90": (1, ["0x6f2edf1d"]),
    "0x6f18ebc0": (1, ["0x6f2edf2d"]),
    "0x6f18ed50": (3, ["0x6f2edf47", "0x6f2edf61", "0x6f2edf7b"]),
    "0x6f0a1500": (1, ["0x6f2edf82"]),
    "0x6f0a25b0": (1, ["0x6f2edf8c"]),
    "0x6f04f1a0": (1, ["0x6f2edf93"]),
    "0x6f77c2e0": (1, ["0x6f2edfa0"]),
    "0x6f186520": (1, ["0x6f2edfad"]),
    "0x6f2e91e0": (1, ["0x6f2edfb6"]),
    "0x6f186820": (1, ["0x6f2edfc4"]),
    "0x6f184f00": (1, ["0x6f2edfd9"]),
    "0x6f186d40": (1, ["0x6f2edfe7"]),
    "0x6f2e1870": (1, ["0x6f2edfee"]),
}
got_calls = {}
for t in T1:
    body = t.split(": ", 1)[1]
    if body.startswith("call "):
        got_calls.setdefault(body[5:], []).append(t.split(":", 1)[0].strip())
eq("E3 call 站总数", sum(len(v) for v in got_calls.values()), 33)
eq("E3 callee 种数", len(got_calls), 27)
for tgt, (want_n, want_sites) in sorted(CENSUS.items()):
    got = got_calls.get(tgt, [])
    eq("E3 census " + tgt, (len(got), got), (want_n, want_sites))

# ── E4 数据引用（机器读数）──
check("E4 cookie 0x6fb6a774", contains(T1, "0x6f2edd89: mov eax, dword ptr [0x6fb6a774]"))
check("E4 双串锚 0x6f952d1c（e0297 既档）", contains(T1, "0x6f2ede5c: push 0x6f952d1c"))
check("E4 双串锚 0x6f97bba8（e0297 既档）", contains(T1, "0x6f2ede50: push 0x6f97bba8"))
check("E4 模板五键首键 0x6f951bc4", contains(T1, "0x6f2ede8a: mov edx, 0x6f951bc4"))
check("E4 函数指针 0x6f2aec70（R504 帧推进计数器宿主）", contains(T1, "0x6f2edfa6: mov edx, 0x6f2aec70"))
check("E4 尾桩① cookie 早退", contains(T1, "0x6f2eddd5: call 0x6f771125"))
check("E4 [ebx+0x1c0]=0 复位（FUN_6f2c6b00 满门域写站）", contains(T1, "0x6f2edffd: mov dword ptr [ebx + 0x1c0], 0"))
check("E4 [ebx+0x1c4] 写站（FUN_6f2c6b00 比较域）", contains(T1, "0x6f2edde5: mov dword ptr [ebx + 0x1c4], eax"))

# ── E5 caller 复验（R504 定谳③）──
eq(
    "E5 caller E8 恰 1·E9/imm32 恰 0",
    (len(e8_callers(0x6F2EDD80)), [hex(h) for h in e8_callers(0x6F2EDD80)], len(e9_callers(0x6F2EDD80)), len(imm32_refs(0x6F2EDD80))),
    (1, ["0x6f2d8405"], 0, 0),
)

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0297 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0297.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0297 FUN_6f2edd80 ZFog 既档", "FUN_6f2edd80" in e0297)
check("J1 e0297 双串锚既档", ("6f952d1c" in e0297) and ("6f97bba8" in e0297))
e0328 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 R504 增补二十六既档（FUN_6f2edd80 extent 面）", "FUN_6f2edd80" in e0328 and "增补二十六" in e0328)
check("J1 e0328 FUN_6f185540 EV19 既档（FUN_6f185530 兄弟域）", "FUN_6f185540" in e0328)
check("J1 e0328 FUN_6f186590/FUN_6f186820 alpha 族既档", ("FUN_6f186590" in e0328) and ("FUN_6f186820" in e0328))
e0281 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0281.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 FRAME_FETCH 既档句（FUN_6f0a3300）", "FUN_6f0a3300`（FRAME_FETCH 既档）" in e0328)
e0233 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0233.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0233 FUN_6f0a3300 既档", "FUN_6f0a3300" in e0233)

# ── 摘要 ──
lines = [
    "E-0328 R505 DOTA-CINEGATE-EV20 续棒四（R504 沿留②闭合＝FUN_6f2edd80 own-body 逐句）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 extent 复验＝[0x6f2edd80,0x6f2ee013) 659B/182 裸 ret＝R504 定谳①复验·站 0x6f2edfc4∈域",
    "E2 own-body 逐句全形＝182 行一次探针全转录（SEQ 钉值表机器读数为准）＝相形分段：A 序言（55 8b ec·sub esp 0x224·cookie 0x6fb6a774·ebx=ecx=this 管理器对象）B vt+0xe8 安装触发（push 0x6f765130/push 0/push [ebx+0x2dc]→vcall [eax+0xe8] 站 0x6f2eddb3＝e0297「vt+0xe8 装」join·[ebx+0x1bc]=0）C FRAME_FETCH＋早退桩①（FUN_6f0a3300 FRAME_FETCH 既档 join〔档引勘正＝e0233 族·e0281 正文无此名〕→edi 帧对象→零→xor eax,eax＋cookie 校验 ret·0x6f2eddd5）D 序列域读取（FUN_6f185530＝EV19 FUN_6f185540 兄弟新 callee→[ebx+0x1c4] 写站＝FUN_6f2c6b00（R504）比较域真写站·FUN_6f023e00→esi 配置对象）E 配置双键初始化（FUN_6f023310(0xc,2)/(0xb,2)）F 模板路径处理（FUN_6f154050 0x104 缓冲读→FUN_6f1206e2 R474 串长既档 join→反向 '. '/\\' 截断循环＝路径去扩展名→FUN_6f1205d4（0x6f952d1c＝％s％s 格式串·0x6f97bba8＝ZFog 字面串）＝e0297 双串锚既档 join＝拼 ZFog 模板路径）G 模板五域读（FUN_6f02a650 打开→FUN_6f02a380/FUN_6f02a2f0×3/FUN_6f02a260·五键 0x6f951bc4/bd8/be0/be4/bec 新钉·x87 fstp 三 float＋dword 读出→[-0x220]/[-0x214]/[-0x21c]/[-0x210]）H ZFog 帧构建（FUN_6f191320 分配→FUN_6f18ed90(1,esi)/FUN_6f18ebc0(0,&dword)/FUN_6f18ed50×3(2/3/4,float movss 栈传)＝域 1..4 填充→FUN_6f0a1500/FUN_6f0a25b0/FUN_6f04f1a0 引用计数族挂接→edi=帧对象回载）I 合流 F/G（FUN_6f77c2e0）J alpha 状态机族调用段（FUN_6f186520(edi,edx=0x6f2aec70,push ebx)＝alpha 状态机第三形态新钉〔6f186590 R476/6f186820 R502 族第三兄弟〕且 edx＝R504 帧推进计数器宿主 FUN_6f2aec70 注册为状态机回调＝跨刀闭环→FUN_6f2e91e0（R504 join）→FUN_6f186820 站 0x6f2edfc4（arg2=0x200·xor edx,edx 形）→FUN_6f184f00（R475 五参透传既档 join）→FUN_6f186d40(0x4000000 bit26 旗)→FUN_6f2e1870）K 尾（cookie 校验＋[ebx+0x1c0]=0 复位＝FUN_6f2c6b00 满门域写站＋eax=1 返·尾桩② 0x6f2ee00a）＝双早退桩（0x6f2eddd5/0x6f2ee00a）＝语义定谳＝ZFog 雾幕安装体（模板路径装配＋模板五域读＋ZFog 帧构建＋alpha 状态机注册与推进）",
    "E3 callee census＝33 站/27 callee 种机器读数全钉（vcall [eax+0xe8]·FUN_6f0a3300·FUN_6f771125×2·FUN_6f185530 新 callee·FUN_6f023e00/FUN_6f023310×2·FUN_6f154050·FUN_6f1206e2/FUN_6f1205d4·0x6f02axxx 族 6 种 7 站·FUN_6f191320/FUN_6f18ed90/FUN_6f18ebc0/FUN_6f18ed50×3 帧域族·FUN_6f0a1500/FUN_6f0a25b0/FUN_6f04f1a0·FUN_6f77c2e0·FUN_6f186520 新钉·FUN_6f2e91e0·FUN_6f186820·FUN_6f184f00·FUN_6f186d40·FUN_6f2e1870）＝E4 数据引用（双串锚 e0297 既档＋模板五键 0x6f951bc4/bd8/be0/be4/bec 新钉＋0x6f2aec70 函数指针＋cookie）＝E5 caller 复验（E8 恰 1 {0x6f2d8405∈FUN_6f2d8390 e0177 CLoading 槽11 邻域带}·E9/imm32 恰 0）",
    "J join＝e0297 ZFog 既档（业务名＋双串锚＋vt+0xe8 装）＋R504 FUN_6f2c6b00 域族闭环（[ebx+0x1c4] 真写站＋[ebx+0x1c0] 复位站＋FUN_6f2e91e0＋FUN_6f2aec70 注册跨刀闭环）＋EV19 FUN_6f185540 兄弟域＋R474 FUN_6f1206e2＋R475 FUN_6f184f00＋R476/R502 alpha 族三形态（FUN_6f186520 新钉第三形态）＋FRAME_FETCH 既档〔e0233 族·档引勘正〕＝R504 沿留②就此闭合＝R504 沿留①③④⑤⑥原样顺延",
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
