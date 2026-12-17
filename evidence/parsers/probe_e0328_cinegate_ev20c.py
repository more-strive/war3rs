# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev20c.py -- E-0328 R502 取证窗（DOTA-CINEGATE-EV20 续棒二）：
R500 沿留②闭合＝FUN_6f186820 own-body 逐句全形（622B/207 条 ret 4·alpha 状态机邻域推进体·
EV19 extent 既档复验）＝207 行一次探针全转录（SEQ 钉值表机器读数为准）＋callee census
10 站/8 callee 种（FUN_6f1837e0/FUN_6f183f40 EV19 既档复验·FUN_6f184260×2 R481 模递减
既档 join·FUN_6f12f610 序列计数·FUN_6f12f630 e0281 animctx 取序列出参体既档 join·
FUN_6f1816a0 e0328 R478 沿留点名/e0238 伪码既档 callee·双虚槽 [eax+0x20]×2/[eax+0x40]）
＋数据引用 0x6f9517c0（int64→double 符号修正表·e0221 [0.0,2^32] 读法 join）＋
0x6f95668c（e0221/e0175 既档 1000.0f）＋FUN_6f186590（R476 alpha 状态机）孪生结构对拍。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20c.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20c.txt"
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


# ── E1 extent（EV19 定谳③复验）＋既档站∈域 ──
ins1 = extent_of(0x6F186820)
l1 = ins1[-1]
eq("E1 FUN_6f186820 extent 复验", (ins1[0][0], l1[0] + l1[1]), (0x6F186820, 0x6F186A8E))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (207, 622))
eq("E1 tail", l1[2], "ret 4")
check("E1 站 0x6f1868aa∈域（EV19 既档）", any(a == 0x6F1868AA for a, _, _ in ins1))
check("E1 站 0x6f1868d8∈域（EV19 既档）", any(a == 0x6F1868D8 for a, _, _ in ins1))
T1 = txt(ins1)

# ── E2 own-body 逐句全形＝207 行一次探针全转录 ──
eq("E2 全行数", len(T1), 207)
seq("E2", T1, (
    ("0x6f186820", "push ebp"),
    ("0x6f186821", "mov ebp, esp"),
    ("0x6f186823", "sub esp, 0x30"),
    ("0x6f186826", "and dword ptr [ebp + 8], 0xffffff"),
    ("0x6f18682d", "push ebx"),
    ("0x6f18682e", "mov ebx, ecx"),
    ("0x6f186830", "mov dword ptr [ebp - 4], edx"),
    ("0x6f186833", "push esi"),
    ("0x6f186834", "push edi"),
    ("0x6f186835", "mov dword ptr [ebp - 0xc], 0"),
    ("0x6f18683c", "cmp byte ptr [ebx + 0x34], 0"),
    ("0x6f186840", "je 0x6f186879"),
    ("0x6f186842", "movzx eax, byte ptr [ebx + 0x36]"),
    ("0x6f186846", "lea ecx, [eax*8]"),
    ("0x6f18684d", "sub ecx, eax"),
    ("0x6f18684f", "mov eax, dword ptr [ebx + 0x40]"),
    ("0x6f186852", "lea eax, [eax + ecx*4]"),
    ("0x6f186855", "test eax, eax"),
    ("0x6f186857", "je 0x6f186879"),
    ("0x6f186859", "mov eax, dword ptr [eax + 0x10]"),
    ("0x6f18685c", "mov eax, dword ptr [eax]"),
    ("0x6f18685e", "lea ecx, [eax*8]"),
    ("0x6f186865", "sub ecx, eax"),
    ("0x6f186867", "mov eax, dword ptr [ebx + 0x30]"),
    ("0x6f18686a", "mov eax, dword ptr [eax + 0x24]"),
    ("0x6f18686d", "mov eax, dword ptr [eax + ecx*4 + 0x10]"),
    ("0x6f186871", "not eax"),
    ("0x6f186873", "and eax, 1"),
    ("0x6f186876", "mov dword ptr [ebp - 0xc], eax"),
    ("0x6f186879", "cmp byte ptr [ebx + 0x34], 0"),
    ("0x6f18687d", "mov dword ptr [ebp - 8], 0"),
    ("0x6f186884", "je 0x6f1868a7"),
    ("0x6f186886", "movzx eax, byte ptr [ebx + 0x35]"),
    ("0x6f18688a", "lea ecx, [eax*8]"),
    ("0x6f186891", "sub ecx, eax"),
    ("0x6f186893", "mov eax, dword ptr [ebx + 0x40]"),
    ("0x6f186896", "lea eax, [eax + ecx*4]"),
    ("0x6f186899", "test eax, eax"),
    ("0x6f18689b", "je 0x6f1868a7"),
    ("0x6f18689d", "mov eax, dword ptr [eax]"),
    ("0x6f18689f", "and eax, 0x1000000"),
    ("0x6f1868a4", "mov dword ptr [ebp - 8], eax"),
    ("0x6f1868a7", "lea ecx, [ebx + 0x34]"),
    ("0x6f1868aa", "call 0x6f1837e0"),
    ("0x6f1868af", "mov ecx, dword ptr [ebp + 8]"),
    ("0x6f1868b2", "mov esi, eax"),
    ("0x6f1868b4", "and ecx, 0xfc0"),
    ("0x6f1868ba", "mov dword ptr [ebp - 0x10], esi"),
    ("0x6f1868bd", "lea eax, [esi + 8]"),
    ("0x6f1868c0", "mov dword ptr [esi], ecx"),
    ("0x6f1868c2", "mov dword ptr [esi + 4], 0xfffffffe"),
    ("0x6f1868c9", "cmp dword ptr [eax + 4], 1"),
    ("0x6f1868cd", "jae 0x6f1868e0"),
    ("0x6f1868cf", "cmp dword ptr [eax], 1"),
    ("0x6f1868d2", "jae 0x6f1868e0"),
    ("0x6f1868d4", "push 1"),
    ("0x6f1868d6", "mov ecx, eax"),
    ("0x6f1868d8", "call 0x6f183f40"),
    ("0x6f1868dd", "lea eax, [esi + 8]"),
    ("0x6f1868e0", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f1868e3", "mov dword ptr [eax + 4], 1"),
    ("0x6f1868ea", "mov eax, dword ptr [esi + 0x10]"),
    ("0x6f1868ed", "mov dword ptr [eax], ecx"),
    ("0x6f1868ef", "mov ecx, dword ptr [ebx + 0x20]"),
    ("0x6f1868f2", "test ecx, ecx"),
    ("0x6f1868f4", "je 0x6f186a32"),
    ("0x6f1868fa", "call 0x6f12f610"),
    ("0x6f1868ff", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f186902", "cmp ecx, eax"),
    ("0x6f186904", "jae 0x6f186a32"),
    ("0x6f18690a", "lea eax, [ebp - 0x30]"),
    ("0x6f18690d", "mov edx, ecx"),
    ("0x6f18690f", "mov ecx, dword ptr [ebx + 0x20]"),
    ("0x6f186912", "push eax"),
    ("0x6f186913", "call 0x6f12f630"),
    ("0x6f186918", "mov eax, dword ptr [ebp - 0x28]"),
    ("0x6f18691b", "movd xmm0, eax"),
    ("0x6f18691f", "cvtdq2pd xmm0, xmm0"),
    ("0x6f186923", "shr eax, 0x1f"),
    ("0x6f186926", "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"),
    ("0x6f18692f", "mov eax, dword ptr [ebp + 8]"),
    ("0x6f186932", "cvtpd2ps xmm0, xmm0"),
    ("0x6f186936", "divss xmm0, dword ptr [0x6f95668c]"),
    ("0x6f18693e", "movss dword ptr [ebp - 4], xmm0"),
    ("0x6f186943", "test al, 3"),
    ("0x6f186945", "je 0x6f18699a"),
    ("0x6f186947", "cmp dword ptr [ebp - 8], 0"),
    ("0x6f18694b", "je 0x6f18697c"),
    ("0x6f18694d", "dec byte ptr [ebx + 0x34]"),
    ("0x6f186950", "jne 0x6f18695a"),
    ("0x6f186952", "mov word ptr [ebx + 0x35], 0"),
    ("0x6f186958", "jmp 0x6f186967"),
    ("0x6f18695a", "movzx eax, byte ptr [ebx + 0x35]"),
    ("0x6f18695e", "xor edx, edx"),
    ("0x6f186960", "inc eax"),
    ("0x6f186961", "div dword ptr [ebx + 0x3c]"),
    ("0x6f186964", "mov byte ptr [ebx + 0x35], dl"),
    ("0x6f186967", "mov eax, 0xfffffffe"),
    ("0x6f18696c", "mov ecx, ebx"),
    ("0x6f18696e", "mov word ptr [ebx + 0x2c], ax"),
    ("0x6f186972", "mov eax, dword ptr [ebx]"),
    ("0x6f186974", "push -1"),
    ("0x6f186976", "call dword ptr [eax + 0x20]"),
    ("0x6f186979", "mov eax, dword ptr [ebp + 8]"),
    ("0x6f18697c", "cmp dword ptr [ebp - 0xc], 0"),
    ("0x6f186980", "je 0x6f18698e"),
    ("0x6f186982", "test al, 2"),
    ("0x6f186984", "jne 0x6f18698e"),
    ("0x6f186986", "lea ecx, [ebx + 0x34]"),
    ("0x6f186989", "call 0x6f184260"),
    ("0x6f18698e", "fld dword ptr [ebp - 4]"),
    ("0x6f186991", "pop edi"),
    ("0x6f186992", "pop esi"),
    ("0x6f186993", "pop ebx"),
    ("0x6f186994", "mov esp, ebp"),
    ("0x6f186996", "pop ebp"),
    ("0x6f186997", "ret 4"),
    ("0x6f18699a", "test eax, 0x1000"),
    ("0x6f18699f", "je 0x6f186a08"),
    ("0x6f1869a1", "cmp byte ptr [ebx + 0x34], 0"),
    ("0x6f1869a5", "je 0x6f1869bc"),
    ("0x6f1869a7", "movzx eax, byte ptr [ebx + 0x35]"),
    ("0x6f1869ab", "lea ecx, [eax*8]"),
    ("0x6f1869b2", "sub ecx, eax"),
    ("0x6f1869b4", "mov eax, dword ptr [ebx + 0x40]"),
    ("0x6f1869b7", "lea eax, [eax + ecx*4]"),
    ("0x6f1869ba", "jmp 0x6f1869be"),
    ("0x6f1869bc", "xor eax, eax"),
    ("0x6f1869be", "mov dword ptr [ebp + 8], eax"),
    ("0x6f1869c1", "cmp esi, eax"),
    ("0x6f1869c3", "je 0x6f1869de"),
    ("0x6f1869c5", "push dword ptr [ebp - 0x10]"),
    ("0x6f1869c8", "mov esi, dword ptr [eax]"),
    ("0x6f1869ca", "mov ecx, eax"),
    ("0x6f1869cc", "call 0x6f1816a0"),
    ("0x6f1869d1", "mov eax, dword ptr [ebp + 8]"),
    ("0x6f1869d4", "lea ecx, [ebx + 0x34]"),
    ("0x6f1869d7", "mov dword ptr [eax], esi"),
    ("0x6f1869d9", "call 0x6f184260"),
    ("0x6f1869de", "mov eax, 0xfffffffe"),
    ("0x6f1869e3", "mov ecx, ebx"),
    ("0x6f1869e5", "mov word ptr [ebx + 0x2c], ax"),
    ("0x6f1869e9", "mov eax, dword ptr [ebx]"),
    ("0x6f1869eb", "call dword ptr [eax + 0x40]"),
    ("0x6f1869ee", "cmp eax, -2"),
    ("0x6f1869f1", "je 0x6f18698e"),
    ("0x6f1869f3", "mov eax, dword ptr [ebx]"),
    ("0x6f1869f5", "mov ecx, ebx"),
    ("0x6f1869f7", "push -1"),
    ("0x6f1869f9", "call dword ptr [eax + 0x20]"),
    ("0x6f1869fc", "fld dword ptr [ebp - 4]"),
    ("0x6f1869ff", "pop edi"),
    ("0x6f186a00", "pop esi"),
    ("0x6f186a01", "pop ebx"),
    ("0x6f186a02", "mov esp, ebp"),
    ("0x6f186a04", "pop ebp"),
    ("0x6f186a05", "ret 4"),
    ("0x6f186a08", "cmp byte ptr [ebx + 0x34], 1"),
    ("0x6f186a0c", "jbe 0x6f1869de"),
    ("0x6f186a0e", "mov edi, edi"),
    ("0x6f186a10", "dec byte ptr [ebx + 0x34]"),
    ("0x6f186a13", "jne 0x6f186a1d"),
    ("0x6f186a15", "mov word ptr [ebx + 0x35], 0"),
    ("0x6f186a1b", "jmp 0x6f186a2a"),
    ("0x6f186a1d", "movzx eax, byte ptr [ebx + 0x35]"),
    ("0x6f186a21", "xor edx, edx"),
    ("0x6f186a23", "inc eax"),
    ("0x6f186a24", "div dword ptr [ebx + 0x3c]"),
    ("0x6f186a27", "mov byte ptr [ebx + 0x35], dl"),
    ("0x6f186a2a", "cmp byte ptr [ebx + 0x34], 1"),
    ("0x6f186a2e", "ja 0x6f186a10"),
    ("0x6f186a30", "jmp 0x6f1869de"),
    ("0x6f186a32", "dec byte ptr [ebx + 0x34]"),
    ("0x6f186a35", "jne 0x6f186a3f"),
    ("0x6f186a37", "mov word ptr [ebx + 0x35], 0"),
    ("0x6f186a3d", "jmp 0x6f186a4f"),
    ("0x6f186a3f", "movzx eax, byte ptr [ebx + 0x36]"),
    ("0x6f186a43", "xor edx, edx"),
    ("0x6f186a45", "dec eax"),
    ("0x6f186a46", "add eax, dword ptr [ebx + 0x3c]"),
    ("0x6f186a49", "div dword ptr [ebx + 0x3c]"),
    ("0x6f186a4c", "mov byte ptr [ebx + 0x36], dl"),
    ("0x6f186a4f", "test byte ptr [ebp + 8], 3"),
    ("0x6f186a53", "jne 0x6f186a83"),
    ("0x6f186a55", "cmp byte ptr [ebx + 0x34], 1"),
    ("0x6f186a59", "jbe 0x6f186a83"),
    ("0x6f186a5b", "jmp 0x6f186a60"),
    ("0x6f186a5d", "lea ecx, [ecx]"),
    ("0x6f186a60", "dec byte ptr [ebx + 0x34]"),
    ("0x6f186a63", "jne 0x6f186a6d"),
    ("0x6f186a65", "mov word ptr [ebx + 0x35], 0"),
    ("0x6f186a6b", "jmp 0x6f186a7d"),
    ("0x6f186a6d", "movzx eax, byte ptr [ebx + 0x36]"),
    ("0x6f186a71", "xor edx, edx"),
    ("0x6f186a73", "dec eax"),
    ("0x6f186a74", "add eax, dword ptr [ebx + 0x3c]"),
    ("0x6f186a77", "div dword ptr [ebx + 0x3c]"),
    ("0x6f186a7a", "mov byte ptr [ebx + 0x36], dl"),
    ("0x6f186a7d", "cmp byte ptr [ebx + 0x34], 1"),
    ("0x6f186a81", "ja 0x6f186a60"),
    ("0x6f186a83", "fldz "),
    ("0x6f186a85", "pop edi"),
    ("0x6f186a86", "pop esi"),
    ("0x6f186a87", "pop ebx"),
    ("0x6f186a88", "mov esp, ebp"),
    ("0x6f186a8a", "pop ebp"),
    ("0x6f186a8b", "ret 4")
))

# ── E3 callee census（机器读数）──
CENSUS = {
    "0x6f1837e0": (1, ["0x6f1868aa"]),
    "0x6f183f40": (1, ["0x6f1868d8"]),
    "0x6f12f610": (1, ["0x6f1868fa"]),
    "0x6f12f630": (1, ["0x6f186913"]),
    "dword ptr [eax + 0x20]": (2, ["0x6f186976", "0x6f1869f9"]),
    "0x6f184260": (2, ["0x6f186989", "0x6f1869d9"]),
    "0x6f1816a0": (1, ["0x6f1869cc"]),
    "dword ptr [eax + 0x40]": (1, ["0x6f1869eb"]),
}
got_calls = {}
for t in T1:
    body = t.split(": ", 1)[1]
    if body.startswith("call "):
        got_calls.setdefault(body[5:], []).append(t.split(":", 1)[0].strip())
eq("E3 call 站总数", sum(len(v) for v in got_calls.values()), 10)
eq("E3 callee 种数", len(got_calls), 8)
for tgt, (want_n, want_sites) in sorted(CENSUS.items()):
    got = got_calls.get(tgt, [])
    eq("E3 census " + tgt, (len(got), got), (want_n, want_sites))

# ── E4 数据引用（机器读数）──
check("E4 int64 修正表 0x6f9517c0（e0221 [0.0,2^32] 读法 join）", contains(T1, "0x6f186926: addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"))
check("E4 1000.0f 除数 0x6f95668c（e0221/e0175 既档）", contains(T1, "0x6f186936: divss xmm0, dword ptr [0x6f95668c]"))
check("E4 哨兵写 0xfffffffe→[esi+4]（EV19 对合）", contains(T1, "0x6f1868c2: mov dword ptr [esi + 4], 0xfffffffe"))
check("E4 flags&0xfc0 写（EV19 对合）", contains(T1, "0x6f1868c0: mov dword ptr [esi], ecx"))
check("E4 尾 fldz 极支（裸助记符带尾空格）", contains(T1, "0x6f186a83: fldz "))

# ── E5 caller 复验（EV19 定谳③）──
eq(
    "E5 caller E8 恰 5·E9/imm32 恰 0",
    (len(e8_callers(0x6F186820)), [hex(h) for h in e8_callers(0x6F186820)], len(e9_callers(0x6F186820)), len(imm32_refs(0x6F186820))),
    (5, ["0x6f1f7271", "0x6f2bd80a", "0x6f2c6b41", "0x6f2edfc4", "0x6f3b5d65"], 0, 0),
)

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0328h = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 EV19 FUN_6f186820 extent 既档", "FUN_6f186820 extent 补钉" in e0328h)
check("J1 e0328 FUN_6f1816a0 R478 沿留点名既档", "FUN_6f1816a0" in e0328h)
check("J1 e0328 FUN_6f186590 alpha 状态机既档（孪生对拍面）", "FUN_6f186590" in e0328h)
check("J1 e0328 FUN_6f184260 R481 既档", "FUN_6f184260" in e0328h)
e0281 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0281.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0281 FUN_6f12f630 取序列出参体既档", "FUN_6f12f630" in e0281)
e0221 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0221.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0221 0x6f9517c0/0x6f95668c 既档", ("6f9517c0" in e0221) and ("6f95668c" in e0221))
e0018 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0018.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0018 0x6f9517c0 读法张力既档", "6f9517c0" in e0018)

# ── 摘要 ──
lines = [
    "E-0328 R502 DOTA-CINEGATE-EV20 续棒二（R500 沿留②闭合＝FUN_6f186820 own-body 逐句）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 extent 复验＝[0x6f186820,0x6f186a8e) 622B/207 ret 4＝EV19 定谳③复验·站 0x6f1868aa/0x6f1868d8∈域",
    "E2 own-body 逐句全形＝207 行一次探针全转录（SEQ 钉值表机器读数为准·fldz 裸助记符尾空格守坑）＝相形分段：A 序言（55 8b ec·sub esp 0x30·arg2 and 0xffffff 清 bit24-31 站 0x6f186826·ebx=ecx=this 状态机·[ebp-4]=edx 参＝动画索引）B 权重双门读（层 idx [ebx+0x34] 门×2：①[ebx+0x36] 子索引*28+[ebx+0x40] 层表→[rec+0x10]→[rec dword0]*7→[ebx+0x30] 外层容器→[+0x24] 权重变基表（EV19 FUN_6f185540 域对合）→not/and 1→[ebp-0xc] 反相旗 ②[ebx+0x35]*28+[ebx+0x40]→[rec dword0]&0x1000000→[ebp-8]）C 层表推进＋记录头写（FUN_6f1837e0 站 0x6f1868aa EV19 复验→esi=当前帧记录→[esi]=[ebp+8]&0xfc0/[esi+4]=0xfffffffe 哨兵 EV19 对合→子指针域 [esi+8] 双容量门→FUN_6f183f40(1) 站 0x6f1868d8 EV19 复验→[eax+4]=1/[esi+0x10]→[eax]=edx）D 动画域门（[ebx+0x20] 内层柄零→X 支 0x6f186a32 层 idx-1＋[ebx+0x36] 模递减环回（dec/add [ebx+0x3c]/div [ebx+0x3c]）→arg2 低2位门→fldz 极支或层回退循环至 idx≤1→0x6f1869de 合流·FUN_6f12f610 站 0x6f1868fa 序列计数上界门 jae→X 支＝R500 census 既档名 join）E 时间换算（FUN_6f12f630 站 0x6f186913＝e0281 animctx 取序列出参体既档 join·出参 [ebp-0x28]→movd/cvtdq2pd/shr 31 位选表 addsd [0x6f9517c0]＝int64→double 符号修正（e0221 [0.0,2^32] 读法 join·e0018 {0.0,0.0} 读法张力既档·本站选表形与 e0221 吻合）→cvtpd2ps→divss [0x6f95668c]＝e0221/e0175 既档 1000.0f（ms→s）→[ebp-4] float）F 支1（arg2 低2位非零：bit24 旗门→层 idx 推进（dec [ebx+0x34]/[ebx+0x35] 模递增环回）→[ebx+0x2c]=0xfffe 哨兵→vcall [eax+0x20](-1) 站 0x6f186976→[ebp-0xc]×arg2 bit1 双门→FUN_6f184260 站 0x6f186989（R481 模递减 join）→fld [ebp-4] ret 4＝出口1 0x6f186997）G 支2（bit12 非零：层表取 [ebx+0x35]*28+[ebx+0x40]→[ebp+8] 槽改写层记录柄→esi 同记录门→异记录 FUN_6f1816a0 站 0x6f1869cc（e0328 R478 沿留点名/e0238 伪码既档 callee join·记录迁移语义·own-body 仍按需沿留）→[eax]=esi 写回→FUN_6f184260 站 0x6f1869d9→0x6f1869de 合流：[ebx+0x2c]=0xfffe 哨兵→vcall [eax+0x40] 站 0x6f1869eb→返 -2 落出口1·否则 vcall [eax+0x20](-1) 站 0x6f1869f9→fld [ebp-4] ret 4＝出口2 0x6f186a05）H 支3（bit12 零：层 idx≤1→Y 合流·否则层回退循环 0x6f186a10（dec [ebx+0x34]/[ebx+0x35] 模递增环回至 idx≤1）→jmp 合流）＝返回语义＝三出口（0x6f186997/0x6f186a05 fld [ebp-4] float 时间·0x6f186a8b fldz 0.0f）＝域族对合＝[ebx+0x20 内层柄/0x2c 哨兵 word/0x34 层 idx/0x35·0x36 子索引/0x3c 帧数/0x40 层表基]（R476 desc 族）＝FUN_6f186590（R476 652B alpha 状态机 own-body 既档）孪生结构对拍（同 callee 链 6f1837e0/6f183f40/6f1816a0/6f184260·机器读数为准不逐句等同）＝语义定谳＝alpha 状态机邻域推进体（层推进/记录迁移/层回退三模式·arg2 状态码驱动·时间换算 ms→s f32 返）",
    "E3 callee census＝10 站/8 callee 种机器读数全钉（FUN_6f1837e0/FUN_6f183f40 EV19 既档复验·FUN_6f184260×2 R481 join·FUN_6f12f610/FUN_6f12f630 动画域对（后者 e0281 animctx 既档）·FUN_6f1816a0 e0328/e0238 既档 callee·双虚槽 [eax+0x20]×2/[eax+0x40]）＝E4 数据引用（0x6f9517c0 修正表/0x6f95668c 1000.0f/双哨兵 0xfffffffe）＝E5 caller 复验（E8 恰 5 {0x6f1f7271/0x6f2bd80a/0x6f2c6b41/0x6f2edfc4/0x6f3b5d65}＝EV19 定谳③五站全同·E9/imm32 恰 0）",
    "J join＝EV19 extent/站域既档复验＋R481 FUN_6f184260＋e0281 FUN_6f12f630＋e0328/e0238 FUN_6f1816a0＋e0221/e0018 双数据常量＋R476 FUN_6f186590 孪生对拍面＝R500 沿留②就此闭合＝R500 沿留①④⑥与 R501 沿留①③④⑤原样顺延",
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
