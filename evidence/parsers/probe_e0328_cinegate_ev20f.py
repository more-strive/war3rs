# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev20f.py -- E-0328 R507 取证窗（DOTA-CINEGATE-EV20 续棒五）：
R505 沿留①闭合（拆段一）＝FUN_6f2bd430 own-body 逐句＝CLoading vt slot55 装载屏推进体
1629B/414 拆段推进＝段一 [0x6f2bd430,0x6f2bd847) 238 行一次探针全转录（SEQ 钉值表机器
读数为准·余段 [0x6f2bd847,0x6f2bda8d) 176 行沿留）＋callee census 66 站/38 callee 种
（FUN_6f09ef40 ×17 控件柄 getter 族·FUN_6f0aa130 ×3＝CTextFrame::SetText e0264 join·
FUN_6f0a3300 FRAME_FETCH e0233 族 join〔档引勘正见 R505〕·FUN_6f1206e2 ×3/FUN_6f120634
R474/串拷贝族 join·FUN_6f186820 站 0x6f2bd80a＝alpha 状态机 arg2=0·FUN_6f1c3330 e0270
join·vcall [esi/eax+0xe8]×2/[eax+0xd0]×2/[eax+0xd4]×2/[edx+0xd0]·call edx 间接站）＋
数据面（0x6f984d90..f7c 常量带 17 键＝CLoading 控件名表新钉·进度常量三新钉
0x6f9863ac/0x6f96fc34/0x6f95fe7c·0x6f9517c0 R505 修正表复现）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20f.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20f.txt"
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


def extent_of(va, maxb=8192):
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


# ── E1 extent 复验（R504 定谳①复验）＋段一边界 ──
ins1 = extent_of(0x6F2BD430)
l1 = ins1[-1]
eq("E1 FUN_6f2bd430 extent 复验", (ins1[0][0], l1[0] + l1[1]), (0x6F2BD430, 0x6F2BDA8D))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (414, 1629))
eq("E1 tail", l1[2], "ret 8")
check("E1 站 0x6f2bd80a∈域（R504 既档）", any(a == 0x6F2BD80A for a, _, _ in ins1))
T1 = txt(ins1)
check("E1 段一边界 0x6f2bd847＝call 0x6f30da70", contains(T1, "0x6f2bd847: call 0x6f30da70"))

# ── E2 段一逐句全转录（238 行 SEQ·余段沿留）──
SEG1 = [t for t in T1 if t < "0x6f2bd847:"]
eq("E2 段一行数", len(SEG1), 238)
seq("E2", SEG1, (
    ("0x6f2bd430", "push ebp"),
    ("0x6f2bd431", "mov ebp, esp"),
    ("0x6f2bd433", "mov eax, 0x426c"),
    ("0x6f2bd438", "call 0x6f7712b0"),
    ("0x6f2bd43d", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f2bd442", "xor eax, ebp"),
    ("0x6f2bd444", "mov dword ptr [ebp - 4], eax"),
    ("0x6f2bd447", "push ebx"),
    ("0x6f2bd448", "push esi"),
    ("0x6f2bd449", "mov ebx, ecx"),
    ("0x6f2bd44b", "call 0x6f154da0"),
    ("0x6f2bd450", "xor edx, edx"),
    ("0x6f2bd452", "mov ecx, 0x6f984d90"),
    ("0x6f2bd457", "fstp dword ptr [ebx + 0x1ec]"),
    ("0x6f2bd45d", "call 0x6f09ef40"),
    ("0x6f2bd462", "xor edx, edx"),
    ("0x6f2bd464", "mov dword ptr [ebx + 0x188], eax"),
    ("0x6f2bd46a", "mov ecx, 0x6f984da4"),
    ("0x6f2bd46f", "call 0x6f09ef40"),
    ("0x6f2bd474", "xor edx, edx"),
    ("0x6f2bd476", "mov dword ptr [ebx + 0x18c], eax"),
    ("0x6f2bd47c", "mov ecx, 0x6f984db0"),
    ("0x6f2bd481", "call 0x6f09ef40"),
    ("0x6f2bd486", "cmp dword ptr [ebx + 0x188], 0"),
    ("0x6f2bd48d", "mov dword ptr [ebx + 0x190], eax"),
    ("0x6f2bd493", "je 0x6f2bd9c4"),
    ("0x6f2bd499", "mov esi, dword ptr [ebx + 0x18c]"),
    ("0x6f2bd49f", "test esi, esi"),
    ("0x6f2bd4a1", "je 0x6f2bd9c4"),
    ("0x6f2bd4a7", "test eax, eax"),
    ("0x6f2bd4a9", "je 0x6f2bd9c4"),
    ("0x6f2bd4af", "mov esi, dword ptr [esi]"),
    ("0x6f2bd4b1", "xor edx, edx"),
    ("0x6f2bd4b3", "push 0"),
    ("0x6f2bd4b5", "push -1"),
    ("0x6f2bd4b7", "mov ecx, 0x6f984dc0"),
    ("0x6f2bd4bc", "call 0x6f324ad0"),
    ("0x6f2bd4c1", "mov ecx, dword ptr [ebx + 0x18c]"),
    ("0x6f2bd4c7", "push eax"),
    ("0x6f2bd4c8", "call dword ptr [esi + 0xe8]"),
    ("0x6f2bd4ce", "push 0"),
    ("0x6f2bd4d0", "mov ecx, ebx"),
    ("0x6f2bd4d2", "call 0x6f2e72b0"),
    ("0x6f2bd4d7", "xor edx, edx"),
    ("0x6f2bd4d9", "mov ecx, 0x6f984dd4"),
    ("0x6f2bd4de", "call 0x6f09ef40"),
    ("0x6f2bd4e3", "xor edx, edx"),
    ("0x6f2bd4e5", "mov dword ptr [ebx + 0x194], eax"),
    ("0x6f2bd4eb", "mov ecx, 0x6f984de8"),
    ("0x6f2bd4f0", "call 0x6f09ef40"),
    ("0x6f2bd4f5", "xor edx, edx"),
    ("0x6f2bd4f7", "mov dword ptr [ebx + 0x198], eax"),
    ("0x6f2bd4fd", "mov ecx, 0x6f984dfc"),
    ("0x6f2bd502", "call 0x6f09ef40"),
    ("0x6f2bd507", "xor edx, edx"),
    ("0x6f2bd509", "mov dword ptr [ebx + 0x19c], eax"),
    ("0x6f2bd50f", "mov ecx, 0x6f984e10"),
    ("0x6f2bd514", "call 0x6f09ef40"),
    ("0x6f2bd519", "cmp dword ptr [ebx + 0x194], 0"),
    ("0x6f2bd520", "mov dword ptr [ebx + 0x1a0], eax"),
    ("0x6f2bd526", "je 0x6f2bd9c4"),
    ("0x6f2bd52c", "cmp dword ptr [ebx + 0x198], 0"),
    ("0x6f2bd533", "je 0x6f2bd9c4"),
    ("0x6f2bd539", "cmp dword ptr [ebx + 0x19c], 0"),
    ("0x6f2bd540", "je 0x6f2bd9c4"),
    ("0x6f2bd546", "test eax, eax"),
    ("0x6f2bd548", "je 0x6f2bd9c4"),
    ("0x6f2bd54e", "xor edx, edx"),
    ("0x6f2bd550", "mov ecx, 0x6f984e1c"),
    ("0x6f2bd555", "call 0x6f09ef40"),
    ("0x6f2bd55a", "xor edx, edx"),
    ("0x6f2bd55c", "mov dword ptr [ebx + 0x1a4], eax"),
    ("0x6f2bd562", "mov ecx, 0x6f984e30"),
    ("0x6f2bd567", "call 0x6f09ef40"),
    ("0x6f2bd56c", "xor edx, edx"),
    ("0x6f2bd56e", "mov dword ptr [ebx + 0x1a8], eax"),
    ("0x6f2bd574", "mov ecx, 0x6f984e4c"),
    ("0x6f2bd579", "call 0x6f09ef40"),
    ("0x6f2bd57e", "xor edx, edx"),
    ("0x6f2bd580", "mov dword ptr [ebx + 0x1ac], eax"),
    ("0x6f2bd586", "mov ecx, 0x6f984e68"),
    ("0x6f2bd58b", "call 0x6f09ef40"),
    ("0x6f2bd590", "xor edx, edx"),
    ("0x6f2bd592", "mov dword ptr [ebx + 0x1b0], eax"),
    ("0x6f2bd598", "mov ecx, 0x6f97c350"),
    ("0x6f2bd59d", "call 0x6f09ef40"),
    ("0x6f2bd5a2", "xor edx, edx"),
    ("0x6f2bd5a4", "mov dword ptr [ebx + 0x1b4], eax"),
    ("0x6f2bd5aa", "mov ecx, 0x6f984e7c"),
    ("0x6f2bd5af", "call 0x6f09ef40"),
    ("0x6f2bd5b4", "cmp dword ptr [ebx + 0x1a4], 0"),
    ("0x6f2bd5bb", "mov dword ptr [ebx + 0x1b8], eax"),
    ("0x6f2bd5c1", "je 0x6f2bd9c4"),
    ("0x6f2bd5c7", "cmp dword ptr [ebx + 0x1a8], 0"),
    ("0x6f2bd5ce", "je 0x6f2bd9c4"),
    ("0x6f2bd5d4", "cmp dword ptr [ebx + 0x1ac], 0"),
    ("0x6f2bd5db", "je 0x6f2bd9c4"),
    ("0x6f2bd5e1", "cmp dword ptr [ebx + 0x1b0], 0"),
    ("0x6f2bd5e8", "je 0x6f2bd9c4"),
    ("0x6f2bd5ee", "cmp dword ptr [ebx + 0x1b4], 0"),
    ("0x6f2bd5f5", "je 0x6f2bd9c4"),
    ("0x6f2bd5fb", "test eax, eax"),
    ("0x6f2bd5fd", "je 0x6f2bd9c4"),
    ("0x6f2bd603", "mov esi, dword ptr [0x6fbe4238]"),
    ("0x6f2bd609", "push edi"),
    ("0x6f2bd60a", "mov ecx, dword ptr [esi + 0x30]"),
    ("0x6f2bd60d", "lea ecx, [ecx + 0x24]"),
    ("0x6f2bd610", "call 0x6f0516f0"),
    ("0x6f2bd615", "mov edi, eax"),
    ("0x6f2bd617", "lea ecx, [ebp - 0x4268]"),
    ("0x6f2bd61d", "mov dword ptr [ebp - 0x426c], edi"),
    ("0x6f2bd623", "call 0x6f1bb730"),
    ("0x6f2bd628", "push 0"),
    ("0x6f2bd62a", "push 0"),
    ("0x6f2bd62c", "push 0"),
    ("0x6f2bd62e", "lea edx, [ebp - 0x4268]"),
    ("0x6f2bd634", "mov ecx, edi"),
    ("0x6f2bd636", "call 0x6f76e060"),
    ("0x6f2bd63b", "mov dword ptr [ebx + 0x1e4], 0"),
    ("0x6f2bd645", "test eax, eax"),
    ("0x6f2bd647", "je 0x6f2bd66a"),
    ("0x6f2bd649", "cmp dword ptr [ebp - 0x3e20], 0"),
    ("0x6f2bd650", "jge 0x6f2bd65f"),
    ("0x6f2bd652", "cmp byte ptr [ebp - 0x3e1c], 0"),
    ("0x6f2bd659", "jne 0x6f2bd65f"),
    ("0x6f2bd65b", "xor eax, eax"),
    ("0x6f2bd65d", "jmp 0x6f2bd664"),
    ("0x6f2bd65f", "mov eax, 1"),
    ("0x6f2bd664", "mov dword ptr [ebx + 0x1e4], eax"),
    ("0x6f2bd66a", "mov ecx, edi"),
    ("0x6f2bd66c", "call 0x6f76ed90"),
    ("0x6f2bd671", "cmp dword ptr [ebx + 0x1e4], 0"),
    ("0x6f2bd678", "mov ecx, dword ptr [ebx + 0x1a4]"),
    ("0x6f2bd67e", "mov eax, dword ptr [ecx]"),
    ("0x6f2bd680", "je 0x6f2bd816"),
    ("0x6f2bd686", "call dword ptr [eax + 0xd0]"),
    ("0x6f2bd68c", "mov ecx, dword ptr [ebx + 0x194]"),
    ("0x6f2bd692", "mov eax, dword ptr [ecx]"),
    ("0x6f2bd694", "call dword ptr [eax + 0xd4]"),
    ("0x6f2bd69a", "mov ecx, dword ptr [ebx + 0x198]"),
    ("0x6f2bd6a0", "lea eax, [ebp - 0x3d18]"),
    ("0x6f2bd6a6", "push eax"),
    ("0x6f2bd6a7", "call 0x6f0aa130"),
    ("0x6f2bd6ac", "mov ecx, dword ptr [ebx + 0x19c]"),
    ("0x6f2bd6b2", "lea eax, [ebp - 0x3cb7]"),
    ("0x6f2bd6b8", "push eax"),
    ("0x6f2bd6b9", "call 0x6f0aa130"),
    ("0x6f2bd6be", "mov edi, dword ptr [ebx + 0x1a0]"),
    ("0x6f2bd6c4", "lea eax, [ebp - 0x804]"),
    ("0x6f2bd6ca", "push 0x800"),
    ("0x6f2bd6cf", "push eax"),
    ("0x6f2bd6d0", "mov ecx, edi"),
    ("0x6f2bd6d2", "call 0x6f0999d0"),
    ("0x6f2bd6d7", "push ecx"),
    ("0x6f2bd6d8", "mov ecx, dword ptr [ebx + 0x1a0]"),
    ("0x6f2bd6de", "fstp dword ptr [esp]"),
    ("0x6f2bd6e1", "call 0x6f0999b0"),
    ("0x6f2bd6e6", "mov edx, dword ptr [edi + 0xb4]"),
    ("0x6f2bd6ec", "lea ecx, [edi + 0xb4]"),
    ("0x6f2bd6f2", "mov esi, eax"),
    ("0x6f2bd6f4", "mov edx, dword ptr [edx + 0x18]"),
    ("0x6f2bd6f7", "call edx"),
    ("0x6f2bd6f9", "sub esp, 8"),
    ("0x6f2bd6fc", "lea ecx, [ebp - 0x3c26]"),
    ("0x6f2bd702", "mov edx, esi"),
    ("0x6f2bd704", "fstp dword ptr [esp + 4]"),
    ("0x6f2bd708", "mov dword ptr [esp], 0x3e2ccccd"),
    ("0x6f2bd70f", "call 0x6f2a23d0"),
    ("0x6f2bd714", "mov ecx, dword ptr [ebx + 0x1a0]"),
    ("0x6f2bd71a", "lea eax, [ebp - 0x804]"),
    ("0x6f2bd720", "push eax"),
    ("0x6f2bd721", "call 0x6f0aa130"),
    ("0x6f2bd726", "lea eax, [ebp - 0x804]"),
    ("0x6f2bd72c", "push eax"),
    ("0x6f2bd72d", "call 0x6f1206e2"),
    ("0x6f2bd732", "mov esi, eax"),
    ("0x6f2bd734", "lea eax, [ebp - 0x3cb7]"),
    ("0x6f2bd73a", "push eax"),
    ("0x6f2bd73b", "call 0x6f1206e2"),
    ("0x6f2bd740", "add esi, eax"),
    ("0x6f2bd742", "lea eax, [ebp - 0x3d18]"),
    ("0x6f2bd748", "push eax"),
    ("0x6f2bd749", "call 0x6f1206e2"),
    ("0x6f2bd74e", "add eax, esi"),
    ("0x6f2bd750", "movss xmm1, dword ptr [0x6f9863ac]"),
    ("0x6f2bd758", "movd xmm0, eax"),
    ("0x6f2bd75c", "cvtdq2pd xmm0, xmm0"),
    ("0x6f2bd760", "shr eax, 0x1f"),
    ("0x6f2bd763", "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"),
    ("0x6f2bd76c", "cvtpd2ps xmm0, xmm0"),
    ("0x6f2bd770", "mulss xmm0, dword ptr [0x6f96fc34]"),
    ("0x6f2bd778", "addss xmm0, dword ptr [0x6f95fe7c]"),
    ("0x6f2bd780", "comiss xmm1, xmm0"),
    ("0x6f2bd783", "movss dword ptr [ebx + 0x1f0], xmm0"),
    ("0x6f2bd78b", "ja 0x6f2bd790"),
    ("0x6f2bd78d", "movaps xmm0, xmm1"),
    ("0x6f2bd790", "mov edx, dword ptr [ebp - 0x3e20]"),
    ("0x6f2bd796", "movss dword ptr [ebx + 0x1f0], xmm0"),
    ("0x6f2bd79e", "test edx, edx"),
    ("0x6f2bd7a0", "js 0x6f2bd7b2"),
    ("0x6f2bd7a2", "lea eax, [ebp - 0x9e8]"),
    ("0x6f2bd7a8", "xor ecx, ecx"),
    ("0x6f2bd7aa", "push eax"),
    ("0x6f2bd7ab", "call 0x6f701e00"),
    ("0x6f2bd7b0", "jmp 0x6f2bd7d4"),
    ("0x6f2bd7b2", "push 0x7fffffff"),
    ("0x6f2bd7b7", "lea eax, [ebp - 0x3e1c]"),
    ("0x6f2bd7bd", "push eax"),
    ("0x6f2bd7be", "lea eax, [ebp - 0x9e0]"),
    ("0x6f2bd7c4", "push eax"),
    ("0x6f2bd7c5", "call 0x6f120634"),
    ("0x6f2bd7ca", "mov dword ptr [ebp - 0x9e4], 0"),
    ("0x6f2bd7d4", "mov ecx, dword ptr [ebx + 0x188]"),
    ("0x6f2bd7da", "lea edx, [ebp - 0x9e0]"),
    ("0x6f2bd7e0", "push 0"),
    ("0x6f2bd7e2", "push -1"),
    ("0x6f2bd7e4", "push edx"),
    ("0x6f2bd7e5", "mov eax, dword ptr [ecx]"),
    ("0x6f2bd7e7", "call dword ptr [eax + 0xe8]"),
    ("0x6f2bd7ed", "mov ecx, dword ptr [ebx + 0x188]"),
    ("0x6f2bd7f3", "call 0x6f0a3300"),
    ("0x6f2bd7f8", "test eax, eax"),
    ("0x6f2bd7fa", "je 0x6f2bd945"),
    ("0x6f2bd800", "mov edx, dword ptr [ebp - 0x9e4]"),
    ("0x6f2bd806", "mov ecx, eax"),
    ("0x6f2bd808", "push 0"),
    ("0x6f2bd80a", "call 0x6f186820"),
    ("0x6f2bd80f", "fstp st(0)"),
    ("0x6f2bd811", "jmp 0x6f2bd945"),
    ("0x6f2bd816", "call dword ptr [eax + 0xd4]"),
    ("0x6f2bd81c", "mov ecx, dword ptr [ebx + 0x194]"),
    ("0x6f2bd822", "mov eax, dword ptr [ecx]"),
    ("0x6f2bd824", "call dword ptr [eax + 0xd0]"),
    ("0x6f2bd82a", "xor edx, edx"),
    ("0x6f2bd82c", "mov byte ptr [ebp - 0x960], 0"),
    ("0x6f2bd833", "lea ecx, [ebp - 0x960]"),
    ("0x6f2bd839", "mov byte ptr [ebp - 0x940], 0"),
    ("0x6f2bd840", "mov byte ptr [ebp - 0x930], 0")
))

# ── E3 callee census（机器读数）──
CENSUS = {
    "0x6f7712b0": (1, ["0x6f2bd438"]),
    "0x6f154da0": (1, ["0x6f2bd44b"]),
    "0x6f09ef40": (17, ["0x6f2bd45d", "0x6f2bd46f", "0x6f2bd481", "0x6f2bd4de", "0x6f2bd4f0", "0x6f2bd502", "0x6f2bd514", "0x6f2bd555", "0x6f2bd567", "0x6f2bd579", "0x6f2bd58b", "0x6f2bd59d", "0x6f2bd5af", "0x6f2bda11", "0x6f2bda23", "0x6f2bda35", "0x6f2bda47"]),
    "0x6f324ad0": (2, ["0x6f2bd4bc", "0x6f2bd8ec"]),
    "dword ptr [esi + 0xe8]": (2, ["0x6f2bd4c8", "0x6f2bd8f8"]),
    "0x6f2e72b0": (1, ["0x6f2bd4d2"]),
    "0x6f0516f0": (1, ["0x6f2bd610"]),
    "0x6f1bb730": (1, ["0x6f2bd623"]),
    "0x6f76e060": (1, ["0x6f2bd636"]),
    "0x6f76ed90": (1, ["0x6f2bd66c"]),
    "dword ptr [eax + 0xd0]": (4, ["0x6f2bd686", "0x6f2bd824", "0x6f2bd938", "0x6f2bda74"]),
    "dword ptr [eax + 0xd4]": (2, ["0x6f2bd694", "0x6f2bd816"]),
    "0x6f0aa130": (4, ["0x6f2bd6a7", "0x6f2bd6b9", "0x6f2bd721", "0x6f2bd920"]),
    "0x6f0999d0": (1, ["0x6f2bd6d2"]),
    "0x6f0999b0": (1, ["0x6f2bd6e1"]),
    "edx": (1, ["0x6f2bd6f7"]),
    "0x6f2a23d0": (1, ["0x6f2bd70f"]),
    "0x6f1206e2": (3, ["0x6f2bd72d", "0x6f2bd73b", "0x6f2bd749"]),
    "0x6f701e00": (1, ["0x6f2bd7ab"]),
    "0x6f120634": (1, ["0x6f2bd7c5"]),
    "dword ptr [eax + 0xe8]": (1, ["0x6f2bd7e7"]),
    "0x6f0a3300": (1, ["0x6f2bd7f3"]),
    "0x6f186820": (1, ["0x6f2bd80a"]),
    "0x6f30da70": (1, ["0x6f2bd847"]),
    "0x6f283400": (1, ["0x6f2bd874"]),
    "0x6f1c3330": (1, ["0x6f2bd89f"]),
    "0x6f294f60": (1, ["0x6f2bd90e"]),
    "0x6f2eb0a0": (1, ["0x6f2bd92b"]),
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
}
got_calls = {}
for t in T1:
    body = t.split(": ", 1)[1]
    if body.startswith("call "):
        got_calls.setdefault(body[5:], []).append(t.split(":", 1)[0].strip())
eq("E3 call 站总数", sum(len(v) for v in got_calls.values()), 66)
eq("E3 callee 种数", len(got_calls), 38)
for tgt, (want_n, want_sites) in sorted(CENSUS.items()):
    got = got_calls.get(tgt, [])
    eq("E3 census " + tgt, (len(got), got), (want_n, want_sites))

# ── E4 数据引用（机器读数）──
check("E4 cookie init FUN_6f7712b0(eax=0x426c)", contains(T1, "0x6f2bd438: call 0x6f7712b0"))
check("E4 控件名表首键 0x6f984d90", contains(T1, "0x6f2bd452: mov ecx, 0x6f984d90"))
check("E4 进度常量 0x6f9863ac/0x6f96fc34/0x6f95fe7c", (contains(T1, "0x6f2bd750: movss xmm1, dword ptr [0x6f9863ac]")) and (contains(T1, "0x6f2bd770: mulss xmm0, dword ptr [0x6f96fc34]")) and (contains(T1, "0x6f2bd778: addss xmm0, dword ptr [0x6f95fe7c]")))
check("E4 int64 修正表 0x6f9517c0（R505 既档）", contains(T1, "0x6f2bd763: addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"))
check("E4 进度域 [ebx+0x1f0] 写站", contains(T1, "0x6f2bd783: movss dword ptr [ebx + 0x1f0], xmm0"))
check("E4 SetText 站一（e0264 join）", contains(T1, "0x6f2bd6a7: call 0x6f0aa130"))
check("E4 alpha 站（EV19/R502 join）", contains(T1, "0x6f2bd80a: call 0x6f186820"))
check("E4 call edx 间接站", contains(T1, "0x6f2bd6f7: call edx"))

# ── E5 caller 谱（R504 定谳③复验＝vt-only）──
eq(
    "E5 caller 三通道 0＝vt-only（e0125 CLoading slot55）",
    (len(e8_callers(0x6F2BD430)), len(e9_callers(0x6F2BD430)), len(imm32_refs(0x6F2BD430))),
    (0, 0, 0),
)

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0125 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0125.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0125 CLoading 槽55 FUN_6f2bd430 既档", "FUN_6f2bd430" in e0125)
e0328 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 R504 增补二十六 extent 既档", "FUN_6f2bd430" in e0328 and "增补二十六" in e0328)
check("J1 e0328 FUN_6f186820 alpha 族既档", "FUN_6f186820" in e0328)
e0111 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0111.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0111 FUN_6f0aa130 SetText 族既档", "FUN_6f0aa130" in e0111)

# ── 摘要 ──
lines = [
    "E-0328 R507 DOTA-CINEGATE-EV20 续棒五（R505 沿留①拆段一＝FUN_6f2bd430 own-body 逐句）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 extent 复验＝[0x6f2bd430,0x6f2bda8d) 1629B/414 ret 8＝R504 定谳①复验·站 0x6f2bd80a∈域·段一边界 0x6f2bd847＝call FUN_6f30da70（余段 [0x6f2bd847,0x6f2bda8d) 176 行沿留）",
    "E2 段一逐句全形＝238 行一次探针全转录（SEQ 钉值表机器读数为准）＝相形分段：A 序言（55 8b ec·mov eax,0x426c/call FUN_6f7712b0＝cookie/帧参 init 变体新 callee·cookie 0x6fb6a774·ebx=ecx=this CLoading）B 控件柄 sweep（FUN_6f154da0→[ebx+0x1ec] float＋FUN_6f09ef40 getter 族 14 站·名字串键 0x6f984d90/da4/db0/dd4/de8/dfc/e10/e1c/e30/e4c/e68/e7c＋0x6f97c350→[ebx+0x188..0x1b8] 十四域·四 null 门簇→0x6f2bd9c4 尾段合流）C vt+0xe8 域（FUN_6f324ad0(push -1,0,0x6f984dc0)→esi=[ebx+0x18c]→[esi]→vcall [esi+0xe8] 站 0x6f2bd4c8＝FUN_6f2edd80 vt+0xe8 槽族 join·FUN_6f2e72b0(ebx,0)）D/E 二三批 getter（0x6f984dd4..e10→[ebx+0x194..1a0]·0x6f984e1c..e7c＋0x6f97c350→[ebx+0x1a4..1b8]·门簇同上）F 查条目＋文档对象（FUN_6f0516f0 join·ecx=[0x6fbe4238]→[+0x30]+0x24→edi·FUN_6f1bb730([ebp-0x4268])＝0x426c 帧大缓冲 ctor·FUN_6f76e060(edi,&buf,0,0,0)→[ebx+0x1e4] 门（[ebp-0x3e20]≥0∧byte[-0x3e1c] 双门）→FUN_6f76ed90(edi)）G vt 施加＋SetText 段（[ebx+0x1a0]→vcall [eax+0xd0] 站 0x6f2bd686·[ebx+0x194]→vcall [eax+0xd4] 站 0x6f2bd694·FUN_6f0aa130 ×2（SetText e0264 join·&[-0x3d18]/&[-0x3cb7]）·FUN_6f0999d0/FUN_6f0999b0 双文本读取（0x800 缓冲）·call edx 间接站 0x6f2bd6f7（[edi+0xb4]→[+0x18] 槽）→FUN_6f2a23d0(&[-0x3c26],esi,0x3e2ccccd＝0.35f)＝假候选 0x6f2bd70d 真身指令复验）H SetText 第三站＋三文本长度和（FUN_6f0aa130 站 0x6f2bd721·FUN_6f1206e2 ×3 R474 join→和）I 进度浮点换算（movss xmm1,[0x6f9863ac]·movd/cvtdq2pd/shr 31/addsd [0x6f9517c0]＝R505 既档 join·cvtpd2ps·mulss [0x6f96fc34]·addss [0x6f95fe7c]·comiss xmm1 钳→[ebx+0x1f0] 进度域）J 串拷贝分支（edx=[ebp-0x3e20] 符号门·FUN_6f701e00/FUN_6f120634（0x7fffffff·Storm 串拷贝族 e0168/e0134 join））K alpha 机器站（ecx=[ebx+0x188]→FUN_6f0a3300 FRAME_FETCH join→eax·edx=[ebp-0x9e4]·push 0→FUN_6f186820 站 0x6f2bd80a（arg2=0·EV19/R502 join）·fstp st(0)·jmp 0x6f2bd945 合流）＝vt+0xe8 二站 0x6f2bd7e7（[eax+0xe8] 槽族）",
    "E3 callee census＝66 站/38 callee 种机器读数全钉（FUN_6f09ef40 ×17 getter 族·FUN_6f0aa130 ×3 SetText·FUN_6f1206e2 ×3/FUN_6f120634 串族·FUN_6f324ad0 ×2·vcall 族 [esi+0xe8]×2/[eax+0xe8]/[eax+0xd0]×4/[eax+0xd4]×2/[edx+0xd0]·call edx 间接站·FUN_6f0a3300 FRAME_FETCH·FUN_6f186820 alpha 站·FUN_6f30da70/FUN_6f283400 后段起站·FUN_6f1c3330 e0270 join·FUN_6f771125×2 双桩·其余 16 种各 1 站）＝E4 数据引用（0x6f984d90..f7c 常量带 17 键＝CLoading 控件名表新钉＋0x6f97c350＋进度常量三新钉 0x6f9863ac/0x6f96fc34/0x6f95fe7c＋0x6f9517c0 R505 复现＋0x6fbe4238/5378/537c/5380 全局＋0x6f951c84×2/0x6f965e98..eb0 float 族＋0x6f2b4fd0 函数指针×2）＝E5 caller 三通道 0＝vt-only（e0125 CLoading slot55 既档 join·R504 定谳③复验）",
    "J join＝e0125 CLoading slot55＋e0111 FUN_6f0aa130 SetText 族＋e0328 R504 extent/R505 拆段基＋EV19/R502 FUN_6f186820＋e0233 族 FRAME_FETCH（R505 档引勘正承袭）＋R474 FUN_6f1206e2×3＝段一闭合＝余段 [0x6f2bd847,0x6f2bda8d) 176 行沿留另批（后段 SetText 第四站＋尾段 getter 四站＋cookie 双桩）",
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
