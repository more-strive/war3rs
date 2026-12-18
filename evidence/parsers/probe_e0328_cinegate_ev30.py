# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev30.py -- E-0328 R515 取证窗（DOTA-CINEGATE-EV30）：
R512 沿留①拆段专刀段二＝FUN_6f4d0c60 own-body 逐句段二 185 行 SEQ 钉值表
（0x6f4d0e94..0x6f4d10a2·机器生成零手抄·R505/R507 纪律）＝真界勘正＝
FUN_6f4d0c60 真尾 ret @0x6f4d0f9f＝[0x6f4d0c60,0x6f4d0fa0) 832B/278 条＝其后零
CC 填充直落无缝打包邻体 FUN_6f4d0fa0＝[0x6f4d0fa0,0x6f4d10a3) 259B/93 条＝
R511/R512 所钉 1091B/371＝越尾读数吞邻体（历史节原文不回改·本节勘正）＝
站 0x6f4d1072 真宿主＝邻体＝R511 站窗起点 0x6f4d1055 伪站勘正（线性走查无失配）
＝邻体谱＝CBuffCycloneTwo/CBuffTornadoSpin vt slot208 共用覆写＋E8 恰 1
（FUN_6f62d290＝CBuffImpale vt slot208）＋名字串锚 CBuffCycloneTwo::ShowBonusArt。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev30.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev30.txt"
ROUND = "R515"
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
    for nm, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva), nm
    raise SystemExit(f"VA {va:#x} 不在节内")


def sec_of(va):
    """section containing va incl. the uninitialized tail (bss) of a section."""
    for nm, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + vsize:
            return nm, sva + rsize <= va
    raise SystemExit(f"VA {va:#x} 不在节范围")


def rd_str(va, n=64):
    o, _ = va2off(va)
    return data[o : o + n].split(b"\0")[0]


def rd32(va):
    o, _ = va2off(va)
    return int.from_bytes(data[o : o + 4], "little")


def dec(start, nbytes):
    o, _ = va2off(start)
    return [(i.address, i.size, f"{i.mnemonic} {i.op_str}", i.bytes.hex()) for i in md.disasm(data[o : o + nbytes], start)]


tsec = [s for s in secs if s[0] == ".text"][0]
tva, traw, trsize = tsec[1], data[tsec[3] : tsec[3] + tsec[4]], tsec[4]
rsec = [s for s in secs if s[0] == ".rdata"][0]
rva, rraw = rsec[1], data[rsec[3] : rsec[3] + rsec[4]]


def e8_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe8", k)
        if k < 0 or k >= trsize - 5:
            break
        if tva + k + 5 + struct.unpack_from("<i", traw, k + 1)[0] == target:
            hits.append(tva + k)
        k += 1
    return hits


def e9_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe9", k)
        if k < 0 or k >= trsize - 5:
            break
        if tva + k + 5 + struct.unpack_from("<i", traw, k + 1)[0] == target:
            hits.append(tva + k)
        k += 1
    return hits


def dword_in(buf, bva, target):
    hits, k = [], 0
    pat = struct.pack("<I", target)
    while True:
        k = buf.find(pat, k)
        if k < 0:
            break
        hits.append(bva + k)
        k += 1
    return hits


def imm32_refs(target):
    return dword_in(traw, tva, target)


def vt_walk(slot_va, want_fn, assert_value=True):
    """slot_va = .rdata address holding want_fn; returns (vtable base, slot, COL, TD, class name)."""
    k = slot_va - rva
    if assert_value:
        eq(f"vt 槽 {slot_va:#x} 落位值", hex(struct.unpack_from("<I", rraw, k)[0]), hex(want_fn))
    else:
        assert struct.unpack_from("<I", rraw, k)[0] == want_fn
    b = k
    while 0x6F001000 <= struct.unpack_from("<I", rraw, b - 4)[0] < 0x6F94E000:
        b -= 4
    col = struct.unpack_from("<I", rraw, b - 4)[0]
    td = rd32(col + 12)
    return rva + b, (k - b) // 4, col, td, rd_str(td + 8, 64)


def seqr(name, T, table):
    """rows compared with trailing-space-insensitive text (capstone renders bare mnemonics with a tail blank)."""
    for st, want in table:
        got = next((t for t in T if t.startswith(st + ":")), None)
        eq(f"{name} {st}", got and got.split(": ", 1)[1].strip(), want)


# ── E1 R511/R512 既档走查复验＋真界勘正 ──
VA = 0x6F4D0C60
NB = 0x6F4D0FA0
END = 0x6F4D10A3
off1, _ = va2off(VA)
eq("E1 序言 55 8b ec", data[off1 : off1 + 3].hex(), "558bec")
eq("E1 尾后 0xCC 填充", data[off1 + 1091 : off1 + 1094].hex(), "cccccc")
ins = []
for it in md.disasm(data[off1 : off1 + 2048], VA):
    ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
    if it.mnemonic == "ret":
        k = off1 + it.address - VA + it.size
        nxt = data[k : k + 4]
        if nxt[:1] == b"\xCC" or nxt[:3] == b"\x55\x8b\xec":
            break
eq("E1 R511/R512 既档走查读数 371 条（ret 遇 CC 止）", len(ins), 371)
T = [f"{a:#x}: {t}" for a, _, t in ins]
L = [x for x in ins if x[0] < NB]
M = [x for x in ins if x[0] >= NB]
eq("E1 真界＝FUN_6f4d0c60 [0x6f4d0c60,0x6f4d0fa0)", (len(L), NB - VA, hex(L[-1][0]), L[-1][2].strip()), (278, 832, "0x6f4d0f9f", "ret"))
eq("E1 真尾 ret@0x6f4d0f9f 字节", data[off1 + 0x33F : off1 + 0x340].hex(), "c3")
eq("E1 ret 后零 CC 填充直落邻体序言 53 57 8b f9 8b 5f 30", data[off1 + 0x340 : off1 + 0x347].hex(), "53578bf98b5f30")
eq("E1 邻体 [0x6f4d0fa0,0x6f4d10a3)", (len(M), END - NB, hex(M[0][0]), M[0][2].strip(), hex(M[-1][0])), (93, 259, "0x6f4d0fa0", "push ebx", "0x6f4d10a2"))
seqr("E1 邻体尾", T, (
    ("0x6f4d10a0", "pop edi"),
    ("0x6f4d10a1", "pop ebx"),
    ("0x6f4d10a2", "ret"),
))
eq("E1 段界 join＝段一末 0x6f4d0e92 jne（R512 既档）", next(t for t in T if t.startswith("0x6f4d0e92:")), "0x6f4d0e92: jne 0x6f4d0e9b")
eq("E1 段二首站 0x6f4d0e94", next(t for t in T if t.startswith("0x6f4d0e94:")), "0x6f4d0e94: mov eax, dword ptr [ecx]")

# ── E2 边界机器证明（L↔M 无控制流边＋走查边界自洽） ──
addr_set = {a: (s, t) for a, s, t in ins}
brs, indirect = [], 0
for a, s, t in ins:
    mn, _, ops = t.partition(" ")
    if mn == "call" or not (mn.startswith("j") or mn.startswith("loop")):
        continue
    try:
        tgt = int(ops, 16)
    except ValueError:
        indirect += 1
        continue
    brs.append((a, mn, tgt))
eq("E2 间接跳转 0", indirect, 0)
eq("E2 分支站（jmp/jcc）总数", len(brs), 34)
viol_l = [(hex(a), mn, hex(t)) for a, mn, t in brs if a < NB and not (VA <= t < NB)]
eq("E2 L 内分支目标全落 L（无 L→M 控制流边）", viol_l, [])
ext_m = [(hex(a), mn, hex(t)) for a, mn, t in brs if a >= NB and not (NB <= t < END)]
eq("E2 M 外向目标仅尾跳 0x6f4d0fbf→0x6f5157e0", ext_m, [("0x6f4d0fbf", "jmp", "0x6f5157e0")])
tin = sorted({t for _, _, t in brs if VA <= t < END})
eq("E2 内部目标数", len(tin), 26)
eq("E2 内部目标全在走查边界", all(t in addr_set for t in tin), True)
mism = []
for t in tin:
    for a, s, txt, _ in dec(t, 256):
        ref = addr_set.get(a)
        if ref is None or ref[1].strip() != txt.strip():
            mism.append((hex(t), hex(a)))
            break
        if txt.strip() == "ret" or txt.startswith("jmp ") or a >= 0x6F4D10A2:
            break
eq("E2 各内部目标起独立解码与走查逐行一致（失配 0）", mism, [])
eq("E2 L ret 站恰 1", [hex(a) for a, _, t in L if t.strip() == "ret"], ["0x6f4d0f9f"])
eq("E2 L 无条件 jmp 数", len([1 for _, _, t in L if t.startswith("jmp ")]), 3)
eq("E2 M ret/jmp 站", [(hex(a), t.strip()) for a, _, t in M if t.strip() == "ret" or t.startswith("jmp ")], [("0x6f4d0fbf", "jmp 0x6f5157e0"), ("0x6f4d10a2", "ret")])
seqr("E2 M 寄存器保存/恢复配对", T, (
    ("0x6f4d0fa0", "push ebx"),
    ("0x6f4d0fa1", "push edi"),
    ("0x6f4d0fa2", "mov edi, ecx"),
    ("0x6f4d0fbd", "pop edi"),
    ("0x6f4d0fbe", "pop ebx"),
    ("0x6f4d0fbf", "jmp 0x6f5157e0"),
    ("0x6f4d0fc4", "push esi"),
    ("0x6f4d1077", "pop esi"),
    ("0x6f4d10a0", "pop edi"),
    ("0x6f4d10a1", "pop ebx"),
))
eq("E2 FUN_6f66a710 在 R508 extent 61B 内 ret 全为 ret 4（被调方清栈⇒0x6f4d1077 pop esi＝还 0x6f4d0fc4 push esi）", [(hex(a), txt.strip()) for a, s, txt, _ in dec(0x6F66A710, 61) if txt.startswith("ret")], [("0x6f66a740", "ret 4"), ("0x6f66a74a", "ret 4")])

# ── E3 R511 站窗起点 0x6f4d1055＝伪站勘正（线性走查无失配） ──
o51, _ = va2off(0x6F4D1051)
eq("E3 raw 0x6f4d1051..0x6f4d105f", data[o51 : o51 + 14].hex(), "6a00ff50648bd68bc8e871e0e4ff")
eq("E3 自 0x6f4d1051 线性解码（真界）", [(hex(a), txt.strip(), hx) for a, s, txt, hx in dec(0x6F4D1051, 14)[:4]],
   [("0x6f4d1051", "push 0", "6a00"), ("0x6f4d1053", "call dword ptr [eax + 0x64]", "ff5064"),
    ("0x6f4d1056", "mov edx, esi", "8bd6"), ("0x6f4d1058", "mov ecx, eax", "8bc8")])
eq("E3 自 R511 站窗起点 0x6f4d1055 解码（首行＝disp8 0x64 当 FS 前缀的伪站）", [(hex(a), txt.strip(), hx) for a, s, txt, hx in dec(0x6F4D1055, 10)[:3]],
   [("0x6f4d1055", "mov edx, esi", "648bd6"), ("0x6f4d1058", "mov ecx, eax", "8bc8"), ("0x6f4d105a", "call 0x6f31f0d0", "e871e0e4ff")])
o55, _ = va2off(0x6F4D1055)
eq("E3 0x6f4d1055 处字节＝call [eax+0x64] 的 disp8", data[o55], 0x64)
check("E3 0x6f4d1055 不在走查流", not any(t.startswith("0x6f4d1055:") for t in T))
check("E3 0x6f4d1055 非任何分支站目标", all(t != 0x6F4D1055 for _, _, t in brs))
seqr("E3 走查真界行", T, (
    ("0x6f4d1049", "mov eax, dword ptr [ebx]"),
    ("0x6f4d104b", "mov ecx, ebx"),
    ("0x6f4d104d", "movzx esi, byte ptr [ebx + 0x24]"),
    ("0x6f4d1051", "push 0"),
    ("0x6f4d1053", "call dword ptr [eax + 0x64]"),
    ("0x6f4d1056", "mov edx, esi"),
    ("0x6f4d1058", "mov ecx, eax"),
    ("0x6f4d105a", "call 0x6f31f0d0"),
    ("0x6f4d105f", "push eax"),
))

# ── E4 段二 SEQ＝185 行钉值表（机器生成零手抄）＝L 余体 92 行＋M 邻体 93 行 ──
SEG2 = [
    ("0x6f4d0e94", "mov eax, dword ptr [ecx]"),
    ("0x6f4d0e96", "call dword ptr [eax]"),
    ("0x6f4d0e98", "mov eax, dword ptr [ebp - 0x10]"),
    ("0x6f4d0e9b", "test esi, esi"),
    ("0x6f4d0e9d", "je 0x6f4d0ea6"),
    ("0x6f4d0e9f", "test eax, eax"),
    ("0x6f4d0ea1", "je 0x6f4d0ea6"),
    ("0x6f4d0ea3", "inc dword ptr [eax + 4]"),
    ("0x6f4d0ea6", "mov dword ptr [ebx + 0xf0], esi"),
    ("0x6f4d0eac", "mov ecx, dword ptr [ebx + 0xf0]"),
    ("0x6f4d0eb2", "call 0x6f6a0d30"),
    ("0x6f4d0eb7", "test eax, eax"),
    ("0x6f4d0eb9", "je 0x6f4d0ec4"),
    ("0x6f4d0ebb", "xor edx, edx"),
    ("0x6f4d0ebd", "mov ecx, eax"),
    ("0x6f4d0ebf", "call 0x6f186d30"),
    ("0x6f4d0ec4", "mov esi, dword ptr [ebp - 0x18]"),
    ("0x6f4d0ec7", "test esi, esi"),
    ("0x6f4d0ec9", "je 0x6f4d0eff"),
    ("0x6f4d0ecb", "mov ecx, dword ptr [edi + 0x30]"),
    ("0x6f4d0ece", "call 0x6f32ffc0"),
    ("0x6f4d0ed3", "push ecx"),
    ("0x6f4d0ed4", "mov ecx, esi"),
    ("0x6f4d0ed6", "fstp dword ptr [esp]"),
    ("0x6f4d0ed9", "call 0x6f186f20"),
    ("0x6f4d0ede", "mov edx, dword ptr [edi + 0x30]"),
    ("0x6f4d0ee1", "lea ecx, [ebp - 0x1c]"),
    ("0x6f4d0ee4", "call 0x6f32ff90"),
    ("0x6f4d0ee9", "mov eax, dword ptr [ebp - 0x1c]"),
    ("0x6f4d0eec", "cmp eax, -1"),
    ("0x6f4d0eef", "je 0x6f4d0eff"),
    ("0x6f4d0ef1", "push ecx"),
    ("0x6f4d0ef2", "mov ecx, esp"),
    ("0x6f4d0ef4", "xor edx, edx"),
    ("0x6f4d0ef6", "mov dword ptr [ecx], eax"),
    ("0x6f4d0ef8", "mov ecx, esi"),
    ("0x6f4d0efa", "call 0x6f186fc0"),
    ("0x6f4d0eff", "push 0xb"),
    ("0x6f4d0f01", "mov ecx, edi"),
    ("0x6f4d0f03", "call 0x6f66a710"),
    ("0x6f4d0f08", "test eax, eax"),
    ("0x6f4d0f0a", "je 0x6f4d0f19"),
    ("0x6f4d0f0c", "mov ecx, dword ptr [ebx + 0xf0]"),
    ("0x6f4d0f12", "push 0xb"),
    ("0x6f4d0f14", "call 0x6f6b9f80"),
    ("0x6f4d0f19", "mov esi, dword ptr [ebx + 0xf0]"),
    ("0x6f4d0f1f", "mov ecx, dword ptr [ebp - 0x14]"),
    ("0x6f4d0f22", "push 1"),
    ("0x6f4d0f24", "push 0"),
    ("0x6f4d0f26", "mov edi, dword ptr [esi]"),
    ("0x6f4d0f28", "call 0x6f668db0"),
    ("0x6f4d0f2d", "push eax"),
    ("0x6f4d0f2e", "mov eax, dword ptr [edi + 0x8c]"),
    ("0x6f4d0f34", "mov ecx, esi"),
    ("0x6f4d0f36", "call eax"),
    ("0x6f4d0f38", "mov ecx, dword ptr [ebp - 0x14]"),
    ("0x6f4d0f3b", "fstp st(0)"),
    ("0x6f4d0f3d", "call 0x6f6a0ad0"),
    ("0x6f4d0f42", "mov ecx, eax"),
    ("0x6f4d0f44", "call 0x6f185a40"),
    ("0x6f4d0f49", "push ecx"),
    ("0x6f4d0f4a", "mov ecx, dword ptr [ebp - 0x18]"),
    ("0x6f4d0f4d", "fstp dword ptr [esp]"),
    ("0x6f4d0f50", "call 0x6f186f20"),
    ("0x6f4d0f55", "mov eax, dword ptr [ebx + 0xe4]"),
    ("0x6f4d0f5b", "mov ecx, ebx"),
    ("0x6f4d0f5d", "mov dword ptr [ebp - 0x1c], eax"),
    ("0x6f4d0f60", "mov eax, dword ptr [ebx + 0xdc]"),
    ("0x6f4d0f66", "mov dword ptr [ebp - 0x18], eax"),
    ("0x6f4d0f69", "lea eax, [ebp - 0x1c]"),
    ("0x6f4d0f6c", "push eax"),
    ("0x6f4d0f6d", "lea eax, [ebp - 0x18]"),
    ("0x6f4d0f70", "push eax"),
    ("0x6f4d0f71", "push 0"),
    ("0x6f4d0f73", "call 0x6f418ee0"),
    ("0x6f4d0f78", "mov eax, dword ptr [ebp - 0x24]"),
    ("0x6f4d0f7b", "test eax, eax"),
    ("0x6f4d0f7d", "je 0x6f4d0f8e"),
    ("0x6f4d0f7f", "push 0"),
    ("0x6f4d0f81", "push -2"),
    ("0x6f4d0f83", "push 0x6fb7b868"),
    ("0x6f4d0f88", "push eax"),
    ("0x6f4d0f89", "call 0x6f1205ce"),
    ("0x6f4d0f8e", "mov ecx, dword ptr [ebp - 0xc]"),
    ("0x6f4d0f91", "mov dword ptr fs:[0], ecx"),
    ("0x6f4d0f98", "pop ecx"),
    ("0x6f4d0f99", "pop edi"),
    ("0x6f4d0f9a", "pop esi"),
    ("0x6f4d0f9b", "pop ebx"),
    ("0x6f4d0f9c", "mov esp, ebp"),
    ("0x6f4d0f9e", "pop ebp"),
    ("0x6f4d0f9f", "ret "),
    ("0x6f4d0fa0", "push ebx"),
    ("0x6f4d0fa1", "push edi"),
    ("0x6f4d0fa2", "mov edi, ecx"),
    ("0x6f4d0fa4", "mov ebx, dword ptr [edi + 0x30]"),
    ("0x6f4d0fa7", "test ebx, ebx"),
    ("0x6f4d0fa9", "jne 0x6f4d0fb2"),
    ("0x6f4d0fab", "call 0x6f038ae0"),
    ("0x6f4d0fb0", "mov ebx, eax"),
    ("0x6f4d0fb2", "test dword ptr [edi + 0x20], 0x400"),
    ("0x6f4d0fb9", "mov ecx, edi"),
    ("0x6f4d0fbb", "je 0x6f4d0fc4"),
    ("0x6f4d0fbd", "pop edi"),
    ("0x6f4d0fbe", "pop ebx"),
    ("0x6f4d0fbf", "jmp 0x6f5157e0"),
    ("0x6f4d0fc4", "push esi"),
    ("0x6f4d0fc5", "mov esi, dword ptr [edi + 0x34]"),
    ("0x6f4d0fc8", "call 0x6f3fac30"),
    ("0x6f4d0fcd", "test eax, eax"),
    ("0x6f4d0fcf", "jne 0x6f4d0fdd"),
    ("0x6f4d0fd1", "mov edx, 0x6f9d0eb4"),
    ("0x6f4d0fd6", "mov ecx, esi"),
    ("0x6f4d0fd8", "call 0x6f322c30"),
    ("0x6f4d0fdd", "mov ecx, dword ptr [eax + 0x1ac]"),
    ("0x6f4d0fe3", "mov eax, 1"),
    ("0x6f4d0fe8", "mov edx, dword ptr [edi]"),
    ("0x6f4d0fea", "cmp ecx, eax"),
    ("0x6f4d0fec", "mov esi, dword ptr [ebx]"),
    ("0x6f4d0fee", "cmova eax, ecx"),
    ("0x6f4d0ff1", "mov ecx, edi"),
    ("0x6f4d0ff3", "push 1"),
    ("0x6f4d0ff5", "push eax"),
    ("0x6f4d0ff6", "call dword ptr [edx + 0x29c]"),
    ("0x6f4d0ffc", "push eax"),
    ("0x6f4d0ffd", "mov ecx, ebx"),
    ("0x6f4d0fff", "call dword ptr [esi + 0x88]"),
    ("0x6f4d1005", "mov eax, dword ptr [ebx]"),
    ("0x6f4d1007", "mov ecx, ebx"),
    ("0x6f4d1009", "push 1"),
    ("0x6f4d100b", "push 0"),
    ("0x6f4d100d", "push 0"),
    ("0x6f4d100f", "mov eax, dword ptr [eax + 0x8c]"),
    ("0x6f4d1015", "call eax"),
    ("0x6f4d1017", "mov eax, dword ptr [ebx]"),
    ("0x6f4d1019", "fstp st(0)"),
    ("0x6f4d101b", "push 1"),
    ("0x6f4d101d", "push 0"),
    ("0x6f4d101f", "push 4"),
    ("0x6f4d1021", "mov eax, dword ptr [eax + 0x90]"),
    ("0x6f4d1027", "mov ecx, ebx"),
    ("0x6f4d1029", "call eax"),
    ("0x6f4d102b", "mov ecx, ebx"),
    ("0x6f4d102d", "fstp st(0)"),
    ("0x6f4d102f", "call 0x6f635190"),
    ("0x6f4d1034", "neg eax"),
    ("0x6f4d1036", "mov ecx, ebx"),
    ("0x6f4d1038", "sbb esi, esi"),
    ("0x6f4d103a", "call 0x6f6a0ad0"),
    ("0x6f4d103f", "lea edx, [esi + 1]"),
    ("0x6f4d1042", "mov ecx, eax"),
    ("0x6f4d1044", "call 0x6f185460"),
    ("0x6f4d1049", "mov eax, dword ptr [ebx]"),
    ("0x6f4d104b", "mov ecx, ebx"),
    ("0x6f4d104d", "movzx esi, byte ptr [ebx + 0x24]"),
    ("0x6f4d1051", "push 0"),
    ("0x6f4d1053", "call dword ptr [eax + 0x64]"),
    ("0x6f4d1056", "mov edx, esi"),
    ("0x6f4d1058", "mov ecx, eax"),
    ("0x6f4d105a", "call 0x6f31f0d0"),
    ("0x6f4d105f", "push eax"),
    ("0x6f4d1060", "mov ecx, edi"),
    ("0x6f4d1062", "call 0x6f5154f0"),
    ("0x6f4d1067", "mov ecx, ebx"),
    ("0x6f4d1069", "call 0x6f67fb00"),
    ("0x6f4d106e", "push 0xb"),
    ("0x6f4d1070", "mov ecx, ebx"),
    ("0x6f4d1072", "call 0x6f66a710"),
    ("0x6f4d1077", "pop esi"),
    ("0x6f4d1078", "test eax, eax"),
    ("0x6f4d107a", "je 0x6f4d108e"),
    ("0x6f4d107c", "push 0xb"),
    ("0x6f4d107e", "mov ecx, edi"),
    ("0x6f4d1080", "call 0x6f50faf0"),
    ("0x6f4d1085", "push 4"),
    ("0x6f4d1087", "mov ecx, edi"),
    ("0x6f4d1089", "call 0x6f515460"),
    ("0x6f4d108e", "push 0x6fbb81d4"),
    ("0x6f4d1093", "push 0x6fbb81d4"),
    ("0x6f4d1098", "push ebx"),
    ("0x6f4d1099", "mov ecx, edi"),
    ("0x6f4d109b", "call 0x6f418ee0"),
    ("0x6f4d10a0", "pop edi"),
    ("0x6f4d10a1", "pop ebx"),
    ("0x6f4d10a2", "ret "),
]
eq("E4 段二行数 185", len(SEG2), 185)
eq("E4 段切＝第 92 行 L 真尾 ret／第 93 行邻体序言", (SEG2[91], SEG2[92]), (("0x6f4d0f9f", "ret "), ("0x6f4d0fa0", "push ebx")))
for st, want in SEG2:
    got = next((t for t in T if t.startswith(st + ":")), None)
    eq(f"E4 {st}", got and got.split(": ", 1)[1], want)
eq("E4 段二站址与走查 [186:] 逐行同集", [st for st, _ in SEG2], [f"{a:#x}" for a, _, _ in ins[186:]])
check("E4 伪站 0x6f4d1055 不在段二表", all(st != "0x6f4d1055" for st, _ in SEG2))

# ── E5 callee census ──
calls = [(a, t) for a, _, t in ins if t.startswith("call ")]


def census(rows):
    c = [(a, t) for a, _, t in rows if t.startswith("call ")]
    st = [t for _, t in c if t.startswith("call 0x")]
    vi = [t for _, t in c if not t.startswith("call 0x")]
    return c, st, vi


c1, s1, v1 = census(ins[:186])
cl, sl, vl = census(ins[186:278])
cm, sm, vm = census(ins[278:])
eq("E5 段二 call 站", len(cl) + len(cm), 34)
eq("E5 段二静态站/虚站", (len(sl) + len(sm), len(vl) + len(vm)), (27, 7))
eq("E5 L 余体 站/静态/虚", (len(cl), len(sl), len(vl)), (16, 14, 2))
eq("E5 M 邻体 站/静态/虚", (len(cm), len(sm), len(vm)), (18, 13, 5))
eq("E5 段二静态种", len(set(sl) | set(sm)), 23)
eq("E5 段一 站/静态/虚（R511 63 站之余）", (len(c1), len(s1), len(v1)), (29, 23, 6))
eq("E5 全体并集＝R511 census 63 站/37 静态种/13 虚", (len(calls), len(set(s1) | set(sl) | set(sm)), len(v1) + len(vl) + len(vm)), (63, 37, 13))
eq("E5 段二虚站", sorted(vl + vm), sorted(["call dword ptr [eax]", "call eax", "call dword ptr [edx + 0x29c]", "call dword ptr [esi + 0x88]", "call eax", "call eax", "call dword ptr [eax + 0x64]"]))
eq("E5 L/M 共用静态种", sorted(set(sl) & set(sm)), sorted(["call 0x6f418ee0", "call 0x6f66a710", "call 0x6f6a0ad0"]))
eq("E5 FUN_6f66a710 站恰 2（0x6f4d0f03∈L·0x6f4d1072∈M）", sorted(hex(a) for a, t in calls if t == "call 0x6f66a710"), ["0x6f4d0f03", "0x6f4d1072"])

# ── E6 邻体 FUN_6f4d0fa0 caller 谱＋vt 成员＝站 0x6f4d1072 真宿主 ──
eq("E6 邻体 E8 恰 1", [hex(x) for x in e8_callers(NB)], ["0x6f62d2bd"])
eq("E6 邻体 E9 恰 0", len(e9_callers(NB)), 0)
eq("E6 邻体 imm32(.text) 恰 0", len(imm32_refs(NB)), 0)
eq("E6 邻体 .rdata dword 恰 2", [hex(x) for x in dword_in(rraw, rva, NB)], ["0x6f9d0a24", "0x6fa09080"])
vt_two = vt_walk(0x6F9D0A24, NB)
vt_tor = vt_walk(0x6FA09080, NB)
eq("E6 槽 0x6f9d0a24＝CBuffCycloneTwo vft 0x6f9d06e4 slot208", (hex(vt_two[0]), vt_two[1], vt_two[4]), (hex(0x6F9D06E4), 208, b".?AVCBuffCycloneTwo@@"))
eq("E6 槽 0x6fa09080＝CBuffTornadoSpin vft 0x6fa08d40 slot208", (hex(vt_tor[0]), vt_tor[1], vt_tor[4]), (hex(0x6FA08D40), 208, b".?AVCBuffTornadoSpin@@"))
vt_cyc = vt_walk(0x6F9D06B0, VA)
eq("E6 槽 0x6f9d06b0＝CBuffCyclone vft 0x6f9d0370 slot208（R511 既档 join）", (hex(vt_cyc[0]), vt_cyc[1], vt_cyc[4]), (hex(0x6F9D0370), 208, b".?AVCBuffCyclone@@"))
eq("E6 三表 slot208 偏移同 0x340", [(0x6F9D06B0 - vt_cyc[0]), (0x6F9D0A24 - vt_two[0]), (0x6FA09080 - vt_tor[0])], [0x340, 0x340, 0x340])
eq("E6 FUN_6f4d0c60 E8/E9/imm32 全零（R511 既档复验）", (len(e8_callers(VA)), len(e9_callers(VA)), len(imm32_refs(VA))), (0, 0, 0))
eq("E6 FUN_6f4d0c60 .rdata dword 恰 1", [hex(x) for x in dword_in(rraw, rva, VA)], ["0x6f9d06b0"])
# 唯一直调宿主 FUN_6f62d290
HOST = 0x6F62D290
oh, _ = va2off(HOST)
eq("E6 宿主序言 55 8b ec", data[oh : oh + 3].hex(), "558bec")
hr = []
for a, s, txt, _ in dec(HOST, 256):
    hr.append((a, txt))
    if txt.strip() == "ret":
        k = oh + a - HOST + s
        if data[k : k + 1] == b"\xCC" or data[k : k + 3] == b"\x55\x8b\xec":
            break
eq("E6 宿主 FUN_6f62d290 行数/末 ret/字节", (len(hr), hex(hr[-1][0]), hr[-1][1].strip(), 0x6F62D2D1 - HOST), (26, "0x6f62d2d0", "ret", 65))
eq("E6 宿主 ret 站", [hex(a) for a, t in hr if t.strip() == "ret"], ["0x6f62d2c6", "0x6f62d2d0"])
check("E6 E8 站 0x6f62d2bd 在宿主流上", 0x6F62D2BD in [a for a, _ in hr])
seqr("E6 宿主分派窗", [f"{a:#x}: {t}" for a, t in hr], (
    ("0x6f62d290", "push ebp"),
    ("0x6f62d295", "mov esi, ecx"),
    ("0x6f62d29a", "mov eax, dword ptr [esi + 0x11c]"),
    ("0x6f62d2a7", "call dword ptr [eax + 0x18]"),
    ("0x6f62d2ac", "movss xmm0, dword ptr [eax]"),
    ("0x6f62d2b0", "ucomiss xmm0, dword ptr [0x6fbb81d4]"),
    ("0x6f62d2b7", "lahf"),
    ("0x6f62d2b8", "test ah, 0x44"),
    ("0x6f62d2bb", "jnp 0x6f62d2c7"),
    ("0x6f62d2bd", "call 0x6f4d0fa0"),
    ("0x6f62d2c6", "ret"),
    ("0x6f62d2c7", "call 0x6f5157e0"),
    ("0x6f62d2d0", "ret"),
))
eq("E6 宿主 E8/E9/imm32 全零", (len(e8_callers(HOST)), len(e9_callers(HOST)), len(imm32_refs(HOST))), (0, 0, 0))
eq("E6 宿主 .rdata dword 恰 1", [hex(x) for x in dword_in(rraw, rva, HOST)], ["0x6fa3829c"])
vt_imp = vt_walk(0x6FA3829C, HOST)
eq("E6 宿主＝CBuffImpale vft 0x6fa37f5c slot208", (hex(vt_imp[0]), vt_imp[1], vt_imp[4]), (hex(0x6FA37F5C), 208, b".?AVCBuffImpale@@"))
eq("E6 尾跳目标 FUN_6f5157e0 头 push esi; mov esi, ecx", [(hex(a), txt.strip()) for a, s, txt, _ in dec(0x6F5157E0, 6)[:2]], [("0x6f5157e0", "push esi"), ("0x6f5157e1", "mov esi, ecx")])
eq("E6 FUN_6f5157e0 .rdata dword 槽数", len(dword_in(rraw, rva, 0x6F5157E0)), 197)
eq("E6 CBuff 基类 vft 0x6f997388（e0231 既档）slot208＝FUN_6f5157e0", hex(rd32(0x6F997388 + 0x340)), hex(0x6F5157E0))
w_def = [vt_walk(x, 0x6F5157E0, assert_value=False)[1] for x in dword_in(rraw, rva, 0x6F5157E0)]
eq("E6 FUN_6f5157e0 全部落位槽号集", sorted(set(w_def)), [208])


def jnp_taken(zf, pf, cf):
    """lahf; test ah,0x44; jnp → taken iff (ah & 0x44) has odd parity（ah bit6=ZF bit2=PF bit0=CF）."""
    ah = (zf << 6) | (pf << 2) | cf
    return bin(ah & 0x44).count("1") % 2 == 1


eq("E6 宿主 jnp 惯式真值表（相等且有序才跳→FUN_6f5157e0；不等/无序不跳→FUN_6f4d0fa0）", [jnp_taken(*c) for c in ((1, 0, 0), (0, 0, 0), (0, 0, 1), (1, 1, 1))], [True, False, False, False])
eq("E6 宿主 jnp 站字节 7b rel8（JPO）", data[oh + 0x6F62D2BB - HOST], 0x7B)
eq("E6 FUN_6f5157e0 E9 恰 1（＝邻体尾跳）", [hex(x) for x in e9_callers(0x6F5157E0)], ["0x6f4d0fbf"])

# ── E7 数据引用 ──
eq("E7 名字串 0x6f9d0eb4", rd_str(0x6F9D0EB4), b"CBuffCycloneTwo::ShowBonusArt")
eq("E7 名字串落节", va2off(0x6F9D0EB4)[1], ".rdata")
eq("E7 名字串 imm32(.text) 站", [hex(x) for x in imm32_refs(0x6F9D0EB4)], ["0x6f4b8113", "0x6f4d0fd2", "0x6f511d93"])
eq("E7 邻体内自引用站 0x6f4d0fd1", next(t for t in T if t.startswith("0x6f4d0fd1:")), "0x6f4d0fd1: mov edx, 0x6f9d0eb4")
for site, host, want in ((0x6F4B8113, 0x6F4B8100, [(0x6F9D09F4, 0x6F9D06E4, 196, b".?AVCBuffCycloneTwo@@"), (0x6FA09050, 0x6FA08D40, 196, b".?AVCBuffTornadoSpin@@")]),
                         (0x6F511D93, 0x6F511D80, None)):
    os_, _ = va2off(site)
    back = data.rfind(b"\x55\x8b\xec", max(0, os_ - 0x600), os_)
    eq(f"E7 串站 {site:#x} 最近序言", hex(tva + (back - tsec[3])), hex(host))
    refs = dword_in(rraw, rva, host)
    w = [vt_walk(x, host, assert_value=(want is not None)) for x in refs]
    got = [(hex(x), hex(v[0]), v[1], v[4]) for x, v in zip(refs, w)]
    if want is not None:
        eq(f"E7 宿主 {host:#x} .rdata 槽（两类 slot196 覆写）", got, [(hex(a), hex(b), c, d) for a, b, c, d in want])
    else:
        eq(f"E7 宿主 {host:#x} .rdata 槽数/全 slot196", (len(got), all(v[1] == 196 for v in w)), (285, True))
        check(f"E7 宿主 {host:#x} 槽含 CBuff@@ 0x6f997388 与 CBonusBase@@ 0x6f996d00", ("0x6f997698", "0x6f997388", 196, b".?AVCBuff@@") in got and ("0x6f997010", "0x6f996d00", 196, b".?AVCBonusBase@@") in got)
o78, _ = va2off(0x6FB7B868)
eq("E7 0x6fb7b868 .data 16B", data[o78 : o78 + 16].hex(), "2e4900009caaa56f000000002e504155")
eq("E7 0x6fb7b868 落节", va2off(0x6FB7B868)[1], ".data")
eq("E7 0x6fbb81d4＝.data 未初始化尾（bss）", sec_of(0x6FBB81D4), (".data", True))
eq("E7 段二浮点行", [(hex(a), t.strip()) for a, _, t in ins[186:] if t.startswith("fstp")], [("0x6f4d0ed6", "fstp dword ptr [esp]"), ("0x6f4d0f3b", "fstp st(0)"), ("0x6f4d0f4d", "fstp dword ptr [esp]"), ("0x6f4d1019", "fstp st(0)"), ("0x6f4d102d", "fstp st(0)")])

# ── J 既档 join（HEAD blob 权威面） ──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R511/R512 extent 既档（本节勘正对象·原文不回改）", "[0x6f4d0c60,0x6f4d10a3)" in e0328h)
check("J1 e0328 R512 段一 186 行既档", "段一 186 行 SEQ 钉值表全转录" in e0328h)
check("J1 e0328 R511 失配注记原文既档（本节勘正对象）", "0x6f4d1055 不在流·0x6f4d105a 起恢复" in e0328h)
check("J1 e0328 R512 移交①②本面既档", "②CBuffCyclone 类域下游＝按需" in e0328h)
check("J1 e0328 R508 FUN_6f66a710 extent 61B 既档", "FUN_6f66a710 extent 补钉 61B" in e0328h)
e0231 = blob("evidence/summaries/e0231-wsimsub-ev-static.txt")
check("J1 e0231 三类 vft 既档", all(k in e0231 for k in (".?AVCBuffCycloneTwo@@", "vft=0x6f9d06e4", ".?AVCBuffTornadoSpin@@", "vft=0x6fa08d40", ".?AVCBuffImpale@@", "vft=0x6fa37f5c", "vft=0x6f997388", "vft=0x6f996d00")))
e0002 = blob("evidence/summaries/e0002-rtti-all-classes.txt")
check("J1 e0002 RTTI 全类表 CBuffCycloneTwo/TornadoSpin/Impale 既档", all(k in e0002 for k in (".?AVCBuffCycloneTwo@@", ".?AVCBuffTornadoSpin@@", ".?AVCBuffImpale@@")))
cells = blob("evidence/summaries/e0250e-cells-scan.txt")
check("J1 e0250e cells-scan 既以 fn=0x6f4d0fa0 独立成函", "fn=0x6f4d0fa0" in cells)
e0336 = blob("docs/evidence/e0336.md")
check("J1 e0336 FUN_6f66a710 查体既档", "FUN_6f66a710" in e0336)

# ── 摘要 ──
lines = [
    f"E-0328 {ROUND} DOTA-CINEGATE-EV30（R512 沿留①拆段专刀·段二 185 行）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 真界勘正＝FUN_6f4d0c60 真尾 ret @0x6f4d0f9f＝[0x6f4d0c60,0x6f4d0fa0) 832B/278 条＝ret 后零 CC 填充直落无缝打包邻体 FUN_6f4d0fa0＝[0x6f4d0fa0,0x6f4d10a3) 259B/93 条（thiscall·push ebx/edi·尾 pop edi/pop ebx/ret）＝R511/R512 所钉 1091B/371＝越尾读数吞邻体（历史节原文不回改）。",
    "E2 边界机器证明＝分支站 34·内部目标 26 全在走查边界·L↔M 控制流边 0·外向目标仅尾跳 0x6f4d0fbf→0x6f5157e0·各内部目标起独立解码失配 0·FUN_6f66a710 双 ret 4（被调方清栈）。",
    "E3 R511 站窗起点 0x6f4d1055＝伪站勘正（call [eax+0x64] 的 disp8 0x64 当 FS 前缀解出 mov edx, esi）＝真界 0x6f4d1053 call dword ptr [eax+0x64]／0x6f4d1056 mov edx, esi＝线性走查无失配。",
    "E4 段二 185 行 SEQ 钉值表（机器生成零手抄）＝L 余体 92 行（0x6f4d0e94..0x6f4d0f9f）＋M 邻体 93 行（0x6f4d0fa0..0x6f4d10a2）。",
    "E5 census＝段二 34 站（27 静态＋7 虚·静态种 23）＝L 16（14＋2）＋M 18（13＋5）＝并段一 29 站即 R511 既档 63 站/37 静态种/13 虚·FUN_6f66a710 站恰 2（0x6f4d0f03∈L·0x6f4d1072∈M）。",
    "E6 邻体谱＝E8 恰 1（0x6f62d2bd∈FUN_6f62d290 65B/26 条双出口＝CBuffImpale vft 0x6fa37f5c slot208）·E9 0·imm32 0·.rdata 恰 2（CBuffCycloneTwo vft 0x6f9d06e4 slot208＋CBuffTornadoSpin vft 0x6fa08d40 slot208）＝站 0x6f4d1072 真宿主＝FUN_6f4d0fa0（非 FUN_6f4d0c60）＝尾跳目标 FUN_6f5157e0＝CBuff 基类 vft 0x6f997388 slot208 缺省实现（.rdata 197 槽全 slot208）＝slot208＝CBuff 族虚槽（jnp 惯式真值表＝相等且有序才跳）。",
    "E7 数据＝0x6f9d0eb4 .rdata 名字串 CBuffCycloneTwo::ShowBonusArt（imm32 站 3＝邻体内自引用 0x6f4d0fd1＋slot196 取用体 0x6f4b8100/0x6f511d80）·0x6fb7b868 .data 结构 16B·0x6fbb81d4 .data 未初始化尾·段二浮点行 fstp×5。",
    f"PASS {PASS} FAIL {FAIL}",
]
summary = "\n".join(lines) + "\n"

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode == "--write":
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    print(f"--write: {SUMMARY} ({len(summary.encode('utf-8'))}B)")
    print(f"summary sha256 {hashlib.sha256(summary.encode()).hexdigest()}")
elif mode == "--check":
    on_disk = open(SUMMARY, "rb").read()
    eq("--check 摘要与盘面一致", on_disk, summary.encode("utf-8"))
    print(f"summary sha256 {hashlib.sha256(on_disk).hexdigest()}")
print(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
sys.exit(1 if FAIL else 0)
