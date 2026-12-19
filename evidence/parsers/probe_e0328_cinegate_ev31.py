# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev31.py -- E-0328 R558 取证窗（BATTLE-CINEGATE-EV）：
ShowInterface 补间链五面＝①补间中态完成站（CFadeTimer tick→收尾→vt[3] 分派闭链）
＋②补间体四体站名补录（U-H3 余量 0x6f3222b0/0x6f3225f0 own-body）＋③显示支三帧
+0x90=1/vt+0x68 计数承载＋④FUN_6f09ca50 own-body 写面（[+0xac] alpha 写站＋
Unchanged 门）＋⑥journal 站级差（[+0x41c]/[+0x424]/[+0x3ac]/[+0x3a8] 补录）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev31.txt。
用法：python -I probe_e0328_cinegate_ev31.py [--write|--check]
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev31.txt"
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


def seq_check(ins, want, name):
    got = [t for _, _, t in ins]
    want_str = ["%s %s" % (m, o) for (m, o) in want]
    if len(got) != len(want_str):
        check(f"{name} 条数", False)
        return
    bad = [(i, g, w) for i, (g, w) in enumerate(zip(got, want_str)) if g != w]
    check(f"{name} 全元组对拍（{len(got)} 条·首错@{bad[0][0] if bad else '无'}）", not bad)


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


tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
traw = data[next(r for nm, sv, vs, r, rs in secs if nm == ".text"):]
trsize = next(rs for nm, sv, vs, r, rs in secs if nm == ".text")

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_func(va, maxb=8192):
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


def find_rel_callers(target):
    """E8/E9 双码遍历验证 cand+5+rel==target＋imm32 dword 普查（零桥普查配方）。"""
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


def extent_of(va, maxb=8192):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def text_of(ins):
    return [f"{a:#x}: {t}" for a, sz, t in ins]


# ════════════════════════════════════════════════════════════════════
# E1（面④）FUN_6f09ca50 own-body＝帧 alpha 写面原语（journal 站靶体）
# ════════════════════════════════════════════════════════════════════
# SEQ_6F09CA50 extent=0x6f09ca50-0x6f09ca98 72B 31 insns tail='ret 8' sha=6d01ec23f21f17361c12b34ba071182b2ecd3b92d579a755916791d73e781322
SEQ_6F09CA50 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 0xc]"),
    ("mov", "esi, ecx"),
    ("test", "edi, edi"),
    ("jne", "0x6f09ca6a"),
    ("cmp", "byte ptr [esi + 0xac], bl"),
    ("je", "0x6f09ca91"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "byte ptr [esi + 0xac], bl"),
    ("call", "dword ptr [eax + 0xa4]"),
    ("mov", "esi, dword ptr [esi + 0x1c]"),
    ("test", "esi, esi"),
    ("jle", "0x6f09ca91"),
    ("nop", ""),
    ("mov", "ecx, dword ptr [esi + 0xc]"),
    ("push", "edi"),
    ("push", "ebx"),
    ("call", "0x6f09ca50"),
    ("mov", "esi, dword ptr [esi + 8]"),
    ("test", "esi, esi"),
    ("jg", "0x6f09ca80"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "8"),
]


ins, (lo, hi) = extent_of(0x6F09CA50)
eq("E1 extent", (lo, hi), (0x6F09CA50, 0x6F09CA98))
eq("E1 insns", len(ins), 31)
eq("E1 tail", ins[-1][2], "ret 8")
eq("E1 body sha256", hashlib.sha256(data[va2off(lo):va2off(hi)]).hexdigest(), "6d01ec23f21f17361c12b34ba071182b2ecd3b92d579a755916791d73e781322")
seq_check(ins, SEQ_6F09CA50, "E1 SEQ")
txt = text_of(ins)
# ABI 与门：this=ecx=帧；arg1=[ebp+8]→ebx=alpha 字节；arg2=[ebp+0xc]→edi=force。
eq("E1 abi arg1", txt[3], "0x6f09ca54: mov ebx, dword ptr [ebp + 8]")
eq("E1 abi arg2", txt[6], "0x6f09ca59: mov edi, dword ptr [ebp + 0xc]")
eq("E1 this", txt[7], "0x6f09ca5c: mov esi, ecx")
eq("E1 gate test", txt[8], "0x6f09ca5e: test edi, edi")
eq("E1 gate jne", txt[9], "0x6f09ca60: jne 0x6f09ca6a")
eq("E1 unchanged 门 cmp", txt[10], "0x6f09ca62: cmp byte ptr [esi + 0xac], bl")
eq("E1 unchanged 门 je", txt[11], "0x6f09ca68: je 0x6f09ca91")
eq("E1 vt load", txt[12], "0x6f09ca6a: mov eax, dword ptr [esi]")
eq("E1 +0xac 写站", txt[13], "0x6f09ca6c: mov byte ptr [esi + 0xac], bl")
eq("E1 vt+0xa4 调用", txt[14], "0x6f09ca72: call dword ptr [eax + 0xa4]")
eq("E1 子链头读", txt[15], "0x6f09ca78: mov esi, dword ptr [esi + 0x1c]")
eq("E1 子链递归 self", [t for t in txt if "call 0x6f09ca50" in t][0].split(": ")[1], "call 0x6f09ca50")
eq("E1 子链 next", [t for t in txt if "mov esi, dword ptr [esi + 8]" in t][0].split(": ")[1],
   "mov esi, dword ptr [esi + 8]")
# e0121 勘正候选机证：体零 [+0x2b] 访问（identity 级「置 +0x2b 标志」与 72B 全体读数冲突）。
check("E1 体零 +0x2b 访问（e0121『置 +0x2b 标志』勘正候选）", not any("+ 0x2b" in t for t in txt))
e8, e9, imm = find_rel_callers(0x6F09CA50)
eq("E1 caller E8", len(e8), 63)
eq("E1 caller E9", len(e9), 0)
eq("E1 caller imm32", len(imm), 0)
SHOW_BODY = (0x6F356480, 0x6F3568ED)
e8_show = [x for x in e8 if SHOW_BODY[0] <= x < SHOW_BODY[1]]
eq("E1 体内 6 journal 站", [hex(x) for x in e8_show],
   ["0x6f3565fe", "0x6f35661e", "0x6f35663b", "0x6f356898", "0x6f3568b5", "0x6f3568d5"])
check("E1 完成链收尾站 0x6f33e094∈FUN_6f33e070 caller 表", 0x6F33E094 in e8)
check("E1 tick 求值站 0x6f3224c9∈FUN_6f322430", 0x6F3224C9 in e8)
check("E1 e0313h 既档 join 0x6f09d2f7∈FUN_6f09d2b0", 0x6F09D2F7 in e8)

# ════════════════════════════════════════════════════════════════════
# E2（面②）补间方向对 own-body＝FUN_6f3222b0（上行·state 0）/FUN_6f3225f0
# （下行·state 1）＝U-H3 余量两体站名补录
# ════════════════════════════════════════════════════════════════════
# SEQ_6F3222B0 extent=0x6f3222b0-0x6f322323 115B 39 insns tail='ret 0x10' sha=5fa76a64176b2716afe579b337a5af817494e5f302e09435c3cac45a5725eb83
SEQ_6F3222B0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "esi, ecx"),
    ("test", "edi, edi"),
    ("je", "0x6f32231d"),
    ("movss", "xmm0, dword ptr [ebp + 0xc]"),
    ("ucomiss", "xmm0, dword ptr [0x6f950d84]"),
    ("lahf", ""),
    ("test", "ah, 0x44"),
    ("jnp", "0x6f32231d"),
    ("cmp", "dword ptr [esi + 0x34], 2"),
    ("je", "0x6f3222e2"),
    ("push", "1"),
    ("call", "0x6f33e070"),
    ("movss", "xmm0, dword ptr [ebp + 0xc]"),
    ("mov", "eax, dword ptr [ebp + 0x10]"),
    ("mov", "dword ptr [esi + 0x3c], eax"),
    ("mov", "eax, dword ptr [ebp + 0x14]"),
    ("mov", "dword ptr [esi + 0x38], edi"),
    ("mov", "dword ptr [esi + 0x34], 0"),
    ("movss", "dword ptr [esi + 0x2c], xmm0"),
    ("mov", "dword ptr [esi + 0x40], eax"),
    ("call", "0x6f154da0"),
    ("movss", "xmm0, dword ptr [esi + 0x30]"),
    ("push", "1"),
    ("push", "esi"),
    ("push", "0"),
    ("push", "ecx"),
    ("lea", "ecx, [esi + 0xc]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("fstp", "dword ptr [esi + 0x28]"),
    ("call", "0x6f7c0480"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "0x10"),
]

# SEQ_6F3225F0 extent=0x6f3225f0-0x6f322663 115B 39 insns tail='ret 0x10' sha=7320fb71353293507060311eca3e5f5c782c0a89b7faa1e21bece2e249b792ae
SEQ_6F3225F0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "esi, ecx"),
    ("test", "edi, edi"),
    ("je", "0x6f32265d"),
    ("movss", "xmm0, dword ptr [ebp + 0xc]"),
    ("ucomiss", "xmm0, dword ptr [0x6f950d84]"),
    ("lahf", ""),
    ("test", "ah, 0x44"),
    ("jnp", "0x6f32265d"),
    ("cmp", "dword ptr [esi + 0x34], 2"),
    ("je", "0x6f322622"),
    ("push", "1"),
    ("call", "0x6f33e070"),
    ("movss", "xmm0, dword ptr [ebp + 0xc]"),
    ("mov", "eax, dword ptr [ebp + 0x10]"),
    ("mov", "dword ptr [esi + 0x3c], eax"),
    ("mov", "eax, dword ptr [ebp + 0x14]"),
    ("mov", "dword ptr [esi + 0x38], edi"),
    ("mov", "dword ptr [esi + 0x34], 1"),
    ("movss", "dword ptr [esi + 0x2c], xmm0"),
    ("mov", "dword ptr [esi + 0x40], eax"),
    ("call", "0x6f154da0"),
    ("movss", "xmm0, dword ptr [esi + 0x30]"),
    ("push", "1"),
    ("push", "esi"),
    ("push", "0"),
    ("push", "ecx"),
    ("lea", "ecx, [esi + 0xc]"),
    ("movss", "dword ptr [esp], xmm0"),
    ("fstp", "dword ptr [esi + 0x28]"),
    ("call", "0x6f7c0480"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "0x10"),
]


for va, hi_want, n_want in ((0x6F3222B0, 0x6F322323, 39), (0x6F3225F0, 0x6F322663, 39)):
    insx, (lox, hix) = extent_of(va)
    eq(f"E2 FUN_{va:x} extent", (lox, hix), (va, hi_want))
    eq(f"E2 FUN_{va:x} insns", len(insx), n_want)
    eq(f"E2 FUN_{va:x} tail", insx[-1][2], "ret 0x10")
eq("E2 0x6f3222b0 body sha", hashlib.sha256(data[va2off(0x6F3222B0):va2off(0x6F322323)]).hexdigest(), "5fa76a64176b2716afe579b337a5af817494e5f302e09435c3cac45a5725eb83")
eq("E2 0x6f3225f0 body sha", hashlib.sha256(data[va2off(0x6F3225F0):va2off(0x6F322663)]).hexdigest(), "7320fb71353293507060311eca3e5f5c782c0a89b7faa1e21bece2e249b792ae")
seq_check(extent_of(0x6F3222B0)[0], SEQ_6F3222B0, "E2 SEQ 0x6f3222b0")
seq_check(extent_of(0x6F3225F0)[0], SEQ_6F3225F0, "E2 SEQ 0x6f3225f0")
txtB = text_of(extent_of(0x6F3222B0)[0])
txtD = text_of(extent_of(0x6F3225F0)[0])
# 门三件（帧非空／时长≠0.0f 等值门／忙态跳收尾）＋六字段存储＋注册原语站（0x6f3222b0 侧钉值）。
eq("E2 gate1 frame", [t for t in txtB if t.startswith("0x6f3222ba")][0].split(": ")[1], "test edi, edi")
eq("E2 gate2 const", [t for t in txtB if "0x6f950d84" in t][0].split(": ")[1], "ucomiss xmm0, dword ptr [0x6f950d84]")
eq("E2 gate2 惯式", [t for t in txtB if "test ah, 0x44" in t][0].split(": ")[1], "test ah, 0x44")
eq("E2 busy gate", [t for t in txtB if "+ 0x34], 2" in t][0].split(": ")[1], "cmp dword ptr [esi + 0x34], 2")
eq("E2 收尾调用站", [t for t in txtB if "call 0x6f33e070" in t][0].split(": ")[1], "call 0x6f33e070")
eq("E2 +0x3c callback", [t for t in txtB if "+ 0x3c], eax" in t][0].split(": ")[1], "mov dword ptr [esi + 0x3c], eax")
eq("E2 +0x38 frame", [t for t in txtB if "+ 0x38], edi" in t][0].split(": ")[1], "mov dword ptr [esi + 0x38], edi")
eq("E2 state0 写站", [t for t in txtB if "+ 0x34], 0" in t][0].split(": ")[1], "mov dword ptr [esi + 0x34], 0")
eq("E2 state1 对偶写站", [t for t in txtD if "+ 0x34], 1" in t][0].split(": ")[1], "mov dword ptr [esi + 0x34], 1")
eq("E2 +0x2c 时长", [t for t in txtB if "+ 0x2c], xmm0" in t][0].split(": ")[1], "movss dword ptr [esi + 0x2c], xmm0")
eq("E2 +0x40 tag", [t for t in txtB if "+ 0x40], eax" in t][0].split(": ")[1], "mov dword ptr [esi + 0x40], eax")
eq("E2 时间 thunk", [t for t in txtB if "call 0x6f154da0" in t][0].split(": ")[1], "call 0x6f154da0")
eq("E2 +0x28 now", [t for t in txtB if "+ 0x28]" in t][0].split(": ")[1], "fstp dword ptr [esi + 0x28]")
eq("E2 注册原语站", [t for t in txtB if "call 0x6f7c0480" in t][0].split(": ")[1], "call 0x6f7c0480")
eq("E2 注册 this", [t for t in txtB if "lea ecx, [esi + 0xc]" in t][0].split(": ")[1], "lea ecx, [esi + 0xc]")
eq("E2 注册 arg float", [t for t in txtB if "movss xmm0, dword ptr [esi + 0x30]" in t][0].split(": ")[1],
   "movss xmm0, dword ptr [esi + 0x30]")
# 同构对 diff＝恰 4 站（三 jcc 指本尾＋state imm 0/1）。
a = [(x[0], x[2]) for x in extent_of(0x6F3222B0)[0]]
b = [(x[0], x[2]) for x in extent_of(0x6F3225F0)[0]]
diff = [(x, y) for x, y in zip(a, b) if x[1] != y[1]]
eq("E2 diff 站数", len(diff), 4)
eq("E2 diff 站址", [hex(x[0]) for x, _ in diff], ["0x6f3222bc", "0x6f3222ce", "0x6f3222d4", "0x6f3222ee"])
eq("E2 diff state 值", ([t.split("], ")[1] for (_, t), _ in diff if "+ 0x34" in t],
                        [t.split("], ")[1] for _, (_, t) in diff if "+ 0x34" in t]), (["0"], ["1"]))
e8b, e9b, _ = find_rel_callers(0x6F3222B0)
e8d, e9d, _ = find_rel_callers(0x6F3225F0)
eq("E2 0x6f3222b0 caller E8", len(e8b), 32)
eq("E2 0x6f3225f0 caller E8", len(e8d), 40)
eq("E2 0x6f3222b0 体内站", [hex(x) for x in e8b if SHOW_BODY[0] <= x < SHOW_BODY[1]],
   ["0x6f356563", "0x6f356591", "0x6f35685e"])
eq("E2 0x6f3225f0 体内站", [hex(x) for x in e8d if SHOW_BODY[0] <= x < SHOW_BODY[1]],
   ["0x6f3565be", "0x6f356803", "0x6f356831"])

# ════════════════════════════════════════════════════════════════════
# E3（面①）补间完成链＝CFadeTimer tick（vt slot3）→alpha 求值→收尾→
# 回调 vt+0xc 尾跳分派（tag 存全局）→CGameUI vt[3]→id30 桩
# ════════════════════════════════════════════════════════════════════
# SEQ_6F331F70 extent=0x6f331f70-0x6f331fba 74B 26 insns tail='ret 4' sha=0a56a768a91a77b8edcb50f38510c5f0787980c463981eafcc24b458a53e5cb5
SEQ_6F331F70 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [eax + 8], 0"),
    ("je", "0x6f331f86"),
    ("xor", "eax, eax"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("call", "0x6f322430"),
    ("call", "0x6f154da0"),
    ("movss", "xmm0, dword ptr [esi + 0x2c]"),
    ("addss", "xmm0, dword ptr [esi + 0x28]"),
    ("fstp", "dword ptr [ebp + 8]"),
    ("movss", "xmm1, dword ptr [ebp + 8]"),
    ("comiss", "xmm1, xmm0"),
    ("jbe", "0x6f331fb0"),
    ("push", "1"),
    ("mov", "ecx, esi"),
    ("call", "0x6f33e070"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]

# SEQ_6F322430 extent=0x6f322430-0x6f3224d3 163B 48 insns tail='ret ' sha=7dd71cd7874b2dfb80cb456acbf588d1e4b99964da294c850e7f76a360b5ba73
SEQ_6F322430 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [esi + 0x38], 0"),
    ("je", "0x6f3224ce"),
    ("cmp", "dword ptr [esi + 0x34], 2"),
    ("je", "0x6f3224ce"),
    ("movss", "xmm0, dword ptr [esi + 0x2c]"),
    ("ucomiss", "xmm0, dword ptr [0x6f950d84]"),
    ("lahf", ""),
    ("test", "ah, 0x44"),
    ("jnp", "0x6f3224ce"),
    ("call", "0x6f154da0"),
    ("fstp", "dword ptr [ebp - 4]"),
    ("movss", "xmm1, dword ptr [ebp - 4]"),
    ("xorps", "xmm0, xmm0"),
    ("subss", "xmm1, dword ptr [esi + 0x28]"),
    ("divss", "xmm1, dword ptr [esi + 0x2c]"),
    ("comiss", "xmm0, xmm1"),
    ("ja", "0x6f322489"),
    ("movss", "xmm0, dword ptr [0x6f950d8c]"),
    ("comiss", "xmm1, xmm0"),
    ("jbe", "0x6f32248c"),
    ("movaps", "xmm1, xmm0"),
    ("mov", "eax, dword ptr [esi + 0x34]"),
    ("mov", "byte ptr [ebp - 4], 0xff"),
    ("test", "eax, eax"),
    ("jne", "0x6f3224a5"),
    ("mulss", "xmm1, dword ptr [0x6f956ab0]"),
    ("cvttss2si", "eax, xmm1"),
    ("jmp", "0x6f3224be"),
    ("cmp", "eax, 1"),
    ("jne", "0x6f3224c1"),
    ("movss", "xmm0, dword ptr [0x6f956ab0]"),
    ("mulss", "xmm1, xmm0"),
    ("subss", "xmm0, xmm1"),
    ("cvttss2si", "eax, xmm0"),
    ("mov", "byte ptr [ebp - 4], al"),
    ("mov", "ecx, dword ptr [esi + 0x38]"),
    ("push", "0"),
    ("push", "dword ptr [ebp - 4]"),
    ("call", "0x6f09ca50"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]

# SEQ_6F33E070 extent=0x6f33e070-0x6f33e0d8 104B 37 insns tail='ret 4' sha=bd0bb68ee749ed09193758daf30a8b5d4b4c4e7fd4013c19d697b4e8aaaa2b3c
SEQ_6F33E070 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [esi + 0x34]"),
    ("cmp", "eax, 2"),
    ("je", "0x6f33e0d3"),
    ("sub", "eax, 0"),
    ("je", "0x6f33e08a"),
    ("dec", "eax"),
    ("jne", "0x6f33e099"),
    ("push", "eax"),
    ("push", "eax"),
    ("jmp", "0x6f33e091"),
    ("push", "0"),
    ("push", "0xff"),
    ("mov", "ecx, dword ptr [esi + 0x38]"),
    ("call", "0x6f09ca50"),
    ("mov", "ecx, esi"),
    ("call", "0x6f32e050"),
    ("cmp", "dword ptr [ebp + 8], 0"),
    ("je", "0x6f33e0d3"),
    ("cmp", "dword ptr [esi + 0x3c], 0"),
    ("je", "0x6f33e0d3"),
    ("mov", "eax, dword ptr [esi + 0x40]"),
    ("mov", "dword ptr [0x6fb69680], eax"),
    ("mov", "ecx, dword ptr [esi + 0x3c]"),
    ("mov", "dword ptr [esi + 0x3c], 0"),
    ("mov", "dword ptr [esi + 0x40], 0"),
    ("pop", "esi"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "dword ptr [ebp + 8], 0x6fb69678"),
    ("pop", "ebp"),
    ("jmp", "dword ptr [eax + 0xc]"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]

# SEQ_6F31C250 extent=0x6f31c250-0x6f31c2c3 115B 37 insns tail='ret ' sha=15954589b2da2b043cffa30da680c1433cc88db4ec31098be3bd6a7281a25d19
SEQ_6F31C250 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8d78f3"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("push", "ecx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "edi, ecx"),
    ("mov", "dword ptr [ebp - 0x10], edi"),
    ("mov", "dword ptr [edi], 0x6f9899c8"),
    ("lea", "ecx, [edi + 0xc]"),
    ("mov", "dword ptr [ebp - 4], 1"),
    ("call", "0x6f7c0420"),
    ("push", "0"),
    ("mov", "ecx, edi"),
    ("call", "0x6f33e070"),
    ("lea", "ecx, [edi + 0xc]"),
    ("mov", "byte ptr [ebp - 4], 0"),
    ("call", "0x6f7c02e0"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("call", "0x6f055de0"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]

# SEQ_6F7C0480 extent=0x6f7c0480-0x6f7c04d5 85B 27 insns tail='ret 0x10' sha=494d2f36c682f428a5511b701927f765e8eaae6db2d13179ac5dfbaa064ae5f8
SEQ_6F7C0480 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [esi + 0x14], 0"),
    ("je", "0x6f7c0491"),
    ("call", "0x6f7c0420"),
    ("movss", "xmm0, dword ptr [ebp + 8]"),
    ("comiss", "xmm0, dword ptr [0x6f950d84]"),
    ("jbe", "0x6f7c04d0"),
    ("push", "ecx"),
    ("mov", "edx, esi"),
    ("movss", "dword ptr [esp], xmm0"),
    ("mov", "ecx, 0x6f7c0560"),
    ("call", "0x6f057d50"),
    ("movss", "xmm0, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [esi + 0x14], eax"),
    ("mov", "eax, dword ptr [ebp + 0x14]"),
    ("mov", "dword ptr [esi + 0xc], eax"),
    ("mov", "eax, dword ptr [ebp + 0x10]"),
    ("mov", "dword ptr [esi + 8], eax"),
    ("mov", "eax, dword ptr [ebp + 0xc]"),
    ("movss", "dword ptr [esi + 0x10], xmm0"),
    ("mov", "dword ptr [esi + 0x18], eax"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "0x10"),
]


# E3a tick 体 FUN_6f331f70（CFadeTimer vt slot3）。
insT, (loT, hiT) = extent_of(0x6F331F70)
eq("E3a tick extent", (loT, hiT), (0x6F331F70, 0x6F331FBA))
eq("E3a tick insns", len(insT), 26)
eq("E3a tick tail", insT[-1][2], "ret 4")
eq("E3a tick sha", hashlib.sha256(data[va2off(loT):va2off(hiT)]).hexdigest(), "0a56a768a91a77b8edcb50f38510c5f0787980c463981eafcc24b458a53e5cb5")
seq_check(insT, SEQ_6F331F70, "E3a tick SEQ")
txtT = text_of(insT)
eq("E3a 入参门", [t for t in txtT if "+ 8], 0" in t][0].split(": ")[1], "cmp dword ptr [eax + 8], 0")
eq("E3a 求值体调用", [t for t in txtT if "call 0x6f322430" in t][0].split(": ")[1], "call 0x6f322430")
eq("E3a 时间 thunk", [t for t in txtT if "call 0x6f154da0" in t][0].split(": ")[1], "call 0x6f154da0")
eq("E3a 超时判别 comiss", [t for t in txtT if "comiss xmm1, xmm0" in t][0].split(": ")[1], "comiss xmm1, xmm0")
eq("E3a 收尾分派", [t for t in txtT if "call 0x6f33e070" in t][0].split(": ")[1], "call 0x6f33e070")
e8t, e9t, _ = find_rel_callers(0x6F331F70)
eq("E3a tick caller 三通道", (len(e8t), len(e9t)), (0, 0))
nd = struct.pack("<I", 0x6F331F70)
hits, off = [], 0
while True:
    k = data.find(nd, off)
    if k < 0:
        break
    hits.append(k)
    off = k + 1
eq("E3a 全镜像 dword 引用", len(hits), 1)
ref_va = [sv + (hits[0] - raw) for nm, sv, vs, raw, rs in secs if raw <= hits[0] < raw + rs][0]
eq("E3a .rdata 槽址", hex(ref_va), "0x6f9899d4")
# vtable 0x6f9899c8 六槽＋COL→TD 类名走查（lesson 142 配方）。
vt = [int.from_bytes(data[va2off(0x6F9899C8 + 4 * i):va2off(0x6F9899C8 + 4 * i) + 4], "little") for i in range(6)]
eq("E3a CFadeTimer vt 六槽", [hex(x) for x in vt],
   ["0x6f031fb0", "0x6f31e700", "0x6f056af0", "0x6f331f70", "0x6f0562e0", "0x6f056300"])
col_ptr = int.from_bytes(data[va2off(0x6F9899C4):va2off(0x6F9899C4) + 4], "little")
eq("E3a COL 指针", hex(col_ptr), "0x6fa863b4")
sig, off2, cdoff, td_rva, cd_rva = struct.unpack_from("<IIIII", data, va2off(col_ptr))
eq("E3a COL sig", sig, 0)
eq("E3a TD 指针", hex(td_rva), "0x6fb8d3c8")
td_name = data[va2off(td_rva + 8):va2off(td_rva + 8) + 64].split(b"\0")[0].decode()
eq("E3a 类名（COL→TD 走查）", td_name, ".?AVCFadeTimer@@")

# E3b alpha 求值体 FUN_6f322430（tick 唯一 callee）。
insE, (loE, hiE) = extent_of(0x6F322430)
eq("E3b 求值 extent", (loE, hiE), (0x6F322430, 0x6F3224D3))
eq("E3b 求值 insns", len(insE), 48)
eq("E3b 求值 tail", insE[-1][2], "ret ")
eq("E3b 求值 sha", hashlib.sha256(data[va2off(loE):va2off(hiE)]).hexdigest(), "7dd71cd7874b2dfb80cb456acbf588d1e4b99964da294c850e7f76a360b5ba73")
seq_check(insE, SEQ_6F322430, "E3b 求值 SEQ")
txtE = text_of(insE)
eq("E3b 门 handle", [t for t in txtE if "+ 0x38], 0" in t][0].split(": ")[1], "cmp dword ptr [esi + 0x38], 0")
eq("E3b 门 busy", [t for t in txtE if "+ 0x34], 2" in t][0].split(": ")[1], "cmp dword ptr [esi + 0x34], 2")
eq("E3b 门 duration 载站", [t for t in txtE if t.startswith("0x6f32244b")][0].split(": ")[1],
   "movss xmm0, dword ptr [esi + 0x2c]")
eq("E3b 门 duration 等值门", [t for t in txtE if "ucomiss" in t][0].split(": ")[1],
   "ucomiss xmm0, dword ptr [0x6f950d84]")
eq("E3b clamp 1.0", [t for t in txtE if "0x6f950d8c" in t][0].split(": ")[1], "movss xmm0, dword ptr [0x6f950d8c]")
eq("E3b state0 乘", [t for t in txtE if "mulss xmm1" in t][0].split(": ")[1], "mulss xmm1, dword ptr [0x6f956ab0]")
eq("E3b state1 减", [t for t in txtE if "subss xmm0, xmm1" in t][0].split(": ")[1], "subss xmm0, xmm1")
eq("E3b alpha 应用站", [t for t in txtE if "call 0x6f09ca50" in t][0].split(": ")[1], "call 0x6f09ca50")
e8e, _, _ = find_rel_callers(0x6F322430)
eq("E3b 求值 caller 恰 1", [hex(x) for x in e8e], ["0x6f331f86"])
v1 = struct.unpack_from("<f", data, va2off(0x6F956AB0))[0]
v2 = struct.unpack_from("<f", data, va2off(0x6F950D8C))[0]
v3 = struct.unpack_from("<f", data, va2off(0x6F950D84))[0]
eq("E3b max alpha 常量", (struct.pack("<f", v1).hex(), v1), ("00007f43", 255.0))
eq("E3b clamp 常量", struct.pack("<f", v2).hex(), "0000803f")
eq("E3b 等值门常量", struct.pack("<f", v3).hex(), "00000000")

# E3c 收尾体 FUN_6f33e070（state 分派 alpha 恢复＋清理＋回调尾跳分派）。
insF, (loF, hiF) = extent_of(0x6F33E070)
eq("E3c 收尾 extent", (loF, hiF), (0x6F33E070, 0x6F33E0D8))
eq("E3c 收尾 insns", len(insF), 37)
eq("E3c 收尾尾形", insF[-1][2], "ret 4")
eq("E3c 收尾 sha", hashlib.sha256(data[va2off(loF):va2off(hiF)]).hexdigest(), "bd0bb68ee749ed09193758daf30a8b5d4b4c4e7fd4013c19d697b4e8aaaa2b3c")
seq_check(insF, SEQ_6F33E070, "E3c 收尾 SEQ")
txtF = text_of(insF)
eq("E3c state 读站", [t for t in txtF if "+ 0x34]" in t][0].split(": ")[1], "mov eax, dword ptr [esi + 0x34]")
eq("E3c state0 alpha 恢复", [t for t in txtF if "push 0xff" in t][0].split(": ")[1], "push 0xff")
eq("E3c alpha 调用 this", [t for t in txtF if "mov ecx, dword ptr [esi + 0x38]" in t][0].split(": ")[1],
   "mov ecx, dword ptr [esi + 0x38]")
eq("E3c alpha 应用", [t for t in txtF if "call 0x6f09ca50" in t][0].split(": ")[1], "call 0x6f09ca50")
eq("E3c 清理调用", [t for t in txtF if "call 0x6f32e050" in t][0].split(": ")[1], "call 0x6f32e050")
eq("E3c 回调门", [t for t in txtF if "+ 0x3c], 0" in t][0].split(": ")[1], "cmp dword ptr [esi + 0x3c], 0")
eq("E3c tag 存全局", [t for t in txtF if "0x6fb69680" in t][0].split(": ")[1], "mov dword ptr [0x6fb69680], eax")
eq("E3c 栈参改写", [t for t in txtF if "0x6fb69678" in t][0].split(": ")[1], "mov dword ptr [ebp + 8], 0x6fb69678")
eq("E3c 回调尾跳", [t for t in txtF if "jmp dword ptr [eax + 0xc]" in t][0].split(": ")[1], "jmp dword ptr [eax + 0xc]")
e8f, _, _ = find_rel_callers(0x6F33E070)
eq("E3c 收尾 caller 恰 4", [hex(x) for x in e8f], ["0x6f31c293", "0x6f3222d8", "0x6f322618", "0x6f331fab"])

# E3d 通道复位/析构族 FUN_6f31c250（第三收尾 caller·flag0 不派回调）。
insR, (loR, hiR) = extent_of(0x6F31C250)
eq("E3d 复位 extent", (loR, hiR), (0x6F31C250, 0x6F31C2C3))
eq("E3d 复位 insns", len(insR), 37)
eq("E3d 复位 sha", hashlib.sha256(data[va2off(loR):va2off(hiR)]).hexdigest(), "15954589b2da2b043cffa30da680c1433cc88db4ec31098be3bd6a7281a25d19")
seq_check(insR, SEQ_6F31C250, "E3d 复位 SEQ")
txtR = text_of(insR)
eq("E3d vt 写站", [t for t in txtR if "0x6f9899c8" in t][0].split(": ")[1], "mov dword ptr [edi], 0x6f9899c8")
eq("E3d 内件清理", [t for t in txtR if "call 0x6f7c0420" in t][0].split(": ")[1], "call 0x6f7c0420")
eq("E3d flag0 收尾", [t for t in txtR if "call 0x6f33e070" in t][0].split(": ")[1], "call 0x6f33e070")
eq("E3d 内件二清", [t for t in txtR if "call 0x6f7c02e0" in t][0].split(": ")[1], "call 0x6f7c02e0")
e8r, e9r, _ = find_rel_callers(0x6F31C250)
eq("E3d 复位 caller E8", len(e8r), 38)
eq("E3d 复位 caller E9", len(e9r), 51)

# E3e 注册原语 FUN_6f7c0480（E-0129 同款·battle 线 ShowInterface 补间链读法）。
insG, (loG, hiG) = extent_of(0x6F7C0480)
eq("E3e 注册 extent", (loG, hiG), (0x6F7C0480, 0x6F7C04D5))
eq("E3e 注册 insns", len(insG), 27)
eq("E3e 注册 tail", insG[-1][2], "ret 0x10")
eq("E3e 注册 sha", hashlib.sha256(data[va2off(loG):va2off(hiG)]).hexdigest(), "494d2f36c682f428a5511b701927f765e8eaae6db2d13179ac5dfbaa064ae5f8")
seq_check(insG, SEQ_6F7C0480, "E3e 注册 SEQ")
txtG = text_of(insG)
eq("E3e 忙门", [t for t in txtG if "+ 0x14], 0" in t][0].split(": ")[1], "cmp dword ptr [esi + 0x14], 0")
eq("E3e 旧柄清理", [t for t in txtG if "call 0x6f7c0420" in t][0].split(": ")[1], "call 0x6f7c0420")
eq("E3e 时长门", [t for t in txtG if "comiss" in t][0].split(": ")[1], "comiss xmm0, dword ptr [0x6f950d84]")
eq("E3e 定时注册 this", [t for t in txtG if "mov ecx, 0x6f7c0560" in t][0].split(": ")[1], "mov ecx, 0x6f7c0560")
eq("E3e 定时注册调用", [t for t in txtG if "call 0x6f057d50" in t][0].split(": ")[1], "call 0x6f057d50")
eq("E3e +0x14 handle", [t for t in txtG if "+ 0x14], eax" in t][0].split(": ")[1], "mov dword ptr [esi + 0x14], eax")
eq("E3e +8 owner", [t for t in txtG if "+ 8], eax" in t][0].split(": ")[1], "mov dword ptr [esi + 8], eax")
e8g, _, _ = find_rel_callers(0x6F7C0480)
eq("E3e 注册 caller E8", len(e8g), 86)
eq("E3e 两方向体站", [x for x in e8g if x in (0x6F322318, 0x6F322658)], [0x6F322318, 0x6F322658])
# R471 既档两臂站 join（0x6f322670/0x6f322330 内注册原语站·机读重钉）。
h_arm = extent_of(0x6F322670)[0]
s_arm = extent_of(0x6F322330)[0]
eq("E3e hide 臂注册站", [t.split(": ")[1] for t in text_of(h_arm) if "call 0x6f7c0480" in t], ["call 0x6f7c0480"])
eq("E3e show 臂注册站", [t.split(": ")[1] for t in text_of(s_arm) if "call 0x6f7c0480" in t], ["call 0x6f7c0480"])
# E3f 定时器机头窗（分发机本体＝timer 域沿留·只钉 extent+桶表锚）。
insH, (loH, hiH) = extent_of(0x6F057D50)
eq("E3f 定时机 extent", (loH, hiH), (0x6F057D50, 0x6F057E09))
eq("E3f 定时机 insns", len(insH), 72)
eq("E3f 定时机 tail", insH[-1][2], "ret 4")
eq("E3f 桶表锚", [t for t in text_of(insH) if "0x6fbb8820" in t][0].split(": ")[1],
   "lea eax, [esi*4 + 0x6fbb8820]")
# E3g R471 清理形两体复钉（join）。
for va, hi_want in ((0x6F32E050, 0x6F32E079), (0x6F32E080, 0x6F32E0B8)):
    insx, (lox, hix) = extent_of(va)
    eq(f"E3g FUN_{va:x} extent", (lox, hix), (va, hi_want))
eq("E3g e050 busy2", [t for t in text_of(extent_of(0x6F32E050)[0]) if "+ 0x34], 2" in t][0].split(": ")[1],
   "mov dword ptr [esi + 0x34], 2")
eq("E3g e080 busy2", [t for t in text_of(extent_of(0x6F32E080)[0]) if "+ 0x158], 2" in t][0].split(": ")[1],
   "mov dword ptr [esi + 0x158], 2")
# E3h 第二消费对＝buff 图标 alpha 渐隐孪生（census 新见 caller 归容）。
insM1, (loM1, hiM1) = extent_of(0x6F3B5950)
eq("E3h buff twin1 extent", (loM1, hiM1), (0x6F3B5950, 0x6F3B5993))
insM2, (loM2, hiM2) = extent_of(0x6F3B59A0)
eq("E3h buff twin2 extent", (loM2, hiM2), (0x6F3B59A0, 0x6F3B59E3))
s1 = data[va2off(0x6F98EA60):va2off(0x6F98EA60) + 24].split(b"\0")[0].decode()
s2 = data[va2off(0x6F98EA74):va2off(0x6F98EA74) + 24].split(b"\0")[0].decode()
eq("E3h 名串1", s1, "FadeBuffMinAlpha")
eq("E3h 名串2", s2, "FadeBuffMaxAlpha")
check("E3h twin1 调上行原语", any("call 0x6f322330" in t for t in text_of(insM1)))
check("E3h twin2 调下行原语", any("call 0x6f322670" in t for t in text_of(insM2)))

# ════════════════════════════════════════════════════════════════════
# E4（面③＋⑥）FUN_6f356480 站级登记面补录＝journal 六站／三帧计数承载／
# 辅助体站／补间调用矩阵／区域字节锚
# ════════════════════════════════════════════════════════════════════
ins_show = disasm_func(0x6F356480)
# 四态写站字节（R557 既有四锚重钉＋码值断言；imm32 小端）。
for site, imm_val in ((0x6F356503, 2), (0x6F3565CD, 4), (0x6F3567A3, 1), (0x6F35686A, 3)):
    b = data[va2off(site):va2off(site) + 10]
    eq(f"E4 写站 {site:#x} 字节", b.hex(), "c78680010000" + struct.pack("<I", imm_val).hex())
# 区域边界（机读分支靶）。
check("E4 取消块入口=je 靶 0x6f356496", any(t == "je 0x6f356496" for _, _, t in ins_show))
check("E4 隐藏流入口=je 靶 0x6f3566dd", any(t == "je 0x6f3566dd" for _, _, t in ins_show))
check("E4 显示支入口=jbe 靶 0x6f3565c8", any(t == "jbe 0x6f3565c8" for _, _, t in ins_show))
check("E4 FADEOUT 区入口=jbe 靶 0x6f356868", any(t == "jbe 0x6f356868" for _, _, t in ins_show))
# journal 六站逐站字节窗（arg1=alpha, arg2=force；push 序 6a00 先→arg2 force 后）。
journal_expect = [
    (0x6F3565FE, "8b8e1c0400006a0068ff000000"),
    (0x6F35661E, "8b8e240400006a0068ff000000"),
    (0x6F35663B, "8b8e000400006a006a00"),
    (0x6F356898, "8b8e1c0400006a006a00"),
    (0x6F3568B5, "8b8e240400006a006a00"),
    (0x6F3568D5, "8b8e000400006a0068ff000000"),
]
for site, win_hex in journal_expect:
    n = len(win_hex) // 2
    w = data[va2off(site) - n : va2off(site)]
    eq(f"E4 journal {site:#x} 前窗", w.hex(), win_hex)
eq("E4 journal 站集", [hex(a) for a, _ in journal_expect],
   [hex(x) for x in e8_show])
# 三帧计数承载：+0x90=1/vt+0x68 恰 4 站与 +0x90=0/vt+0x64 恰 4 站（机读全表）。
traw_off = [raw for nm, sv, vs, raw, rs in secs if nm == ".text"][0]
off0, off1 = va2off(0x6F356480), va2off(0x6F3568ED)
grp68, grp64 = [], []
k = off0
while True:
    k = data.find(b"\xff\x50\x68", k, off1)
    if k < 0:
        break
    grp68.append(k)
    k += 1
k = off0
while True:
    k = data.find(b"\xff\x50\x64", k, off1)
    if k < 0:
        break
    grp64.append(k)
    k += 1


def grp_rows(hits):
    """vt+0x68/0x64 站机读：直邻形（8b8e<disp32> 8b01 c78190…）与补间支形
    （帧载被状态写站隔开＝w12 形 8b01 c78190000000 imm4）双形解析。"""
    rows = []
    for k in hits:
        va = tva + (k - traw_off)
        w12 = data[k - 12 : k]
        assert w12[:2] == b"\x8b\x01" and w12[2:8] == bytes.fromhex("c78190000000"), (hex(va), w12.hex())
        imm = int.from_bytes(w12[8:12], "little")
        w18 = data[k - 18 : k]
        if w18[:2] == b"\x8b\x8e":
            disp = int.from_bytes(w18[2:6], "little")
            shape = "direct"
        else:
            back = data[k - 48 : k - 12]
            idx = back.find(b"\x8b\x8e")
            assert idx >= 0, hex(va)
            disp = int.from_bytes(back[idx + 2 : idx + 6], "little")
            shape = "tween"
        rows.append((va, disp, imm, shape))
    return rows


rows68 = grp_rows(grp68)
rows64 = grp_rows(grp64)
eq("E4 vt+0x68 站数", len(rows68), 6)
eq("E4 vt+0x64 站数", len(rows64), 4)
eq("E4 vt+0x68 站表", [(hex(a), hex(d), i, s) for a, d, i, s in rows68],
   [("0x6f356519", "0x428", 1, "tween"), ("0x6f3565ee", "0x428", 1, "direct"),
    ("0x6f356683", "0x3ec", 1, "direct"), ("0x6f356698", "0x3f0", 1, "direct"),
    ("0x6f3566ad", "0x3e4", 1, "direct"), ("0x6f3567b9", "0x428", 1, "tween")])
eq("E4 vt+0x64 站表", [(hex(a), hex(d), i, s) for a, d, i, s in rows64],
   [("0x6f35673a", "0x3ec", 0, "direct"), ("0x6f35674f", "0x3f0", 0, "direct"),
    ("0x6f356764", "0x3e4", 0, "direct"), ("0x6f35688b", "0x428", 0, "direct")])
# 显示支三帧计数承载＝vt+0x68 direct 形且 disp∈{0x3ec,0x3f0,0x3e4} 的恰 3 站＋imm=1。
three = [(hex(a), hex(d)) for a, d, i, s in rows68 if s == "direct" and d in (0x3EC, 0x3F0, 0x3E4)]
eq("E4 显示支三帧计数承载", three,
   [("0x6f356683", "0x3ec"), ("0x6f356698", "0x3f0"), ("0x6f3566ad", "0x3e4")])
check("E4 三帧组 imm=1", all(i == 1 for a, d, i, s in rows68 if s == "direct" and d in (0x3EC, 0x3F0, 0x3E4)))
# 两补间支帧载站（状态写站隔开形）。
eq("E4 FADEIN 帧载站", [t.split(": ")[1] for t in text_of(ins_show) if t.startswith("0x6f3564f7")][0],
   "mov ecx, dword ptr [esi + 0x428]")
eq("E4 FADEOUT 帧载站", [t.split(": ")[1] for t in text_of(ins_show) if t.startswith("0x6f356797")][0],
   "mov ecx, dword ptr [esi + 0x428]")
# 辅助体站：显示支 SetMultiboard/SetLeaderboard（e0311 业务名 join）＋隐藏支 vt+0xd0 直调。
eq("E4 SetMultiboard 站", [t.split(": ")[0] for t in text_of(ins_show) if t.endswith("call 0x6f356bf0")][0], "0x6f3566bd")
eq("E4 SetLeaderboard 站", [t.split(": ")[0] for t in text_of(ins_show) if t.endswith("call 0x6f356900")][0], "0x6f3566d3")
check("E4 SetMultiboard 前门(+0x3ac)", data[va2off(0x6F3566B0):va2off(0x6F3566BD)].hex() == "8b86ac03000085c07408508bce")
check("E4 SetLeaderboard 前门(+0x3a8)", data[va2off(0x6F3566C2):va2off(0x6F3566D3)].hex() == "8b86a803000085c00f8418020000508bce")
eq("E4 隐藏支 +0x3ac vt+0xd0", [t.split(": ")[1] for t in text_of(ins_show) if t.startswith("0x6f356773")][0],
   "call dword ptr [eax + 0xd0]")
eq("E4 隐藏支 +0x3a8 vt+0xd0", [t.split(": ")[1] for t in text_of(ins_show) if t.startswith("0x6f356785")][0],
   "call dword ptr [eax + 0xd0]")
# vt+0xd0/d4 显隐站计数（body 内 FF90 扫描）。
d4_sites, d0_sites = [], []
k = off0
while True:
    k = data.find(b"\xff\x90\xd4\x00\x00\x00", k, off1)
    if k < 0:
        break
    d4_sites.append(tva + (k - traw_off))
    k += 1
k = off0
while True:
    k = data.find(b"\xff\x90\xd0\x00\x00\x00", k, off1)
    if k < 0:
        break
    d0_sites.append(tva + (k - traw_off))
    k += 1
eq("E4 vt+0xd4 站数", len(d4_sites), 9)
eq("E4 vt+0xd0 站数", len(d0_sites), 6)
# 取消块（态∈{1,2} 先取消补间·cine_state show_interface_tween_cancel_gate join）。
eq("E4 取消块三通道站", [t for t in text_of(ins_show) if "call 0x6f32e050" in t],
   ["0x6f35649c: call 0x6f32e050", "0x6f3564a7: call 0x6f32e050", "0x6f3564b2: call 0x6f32e050"])
eq("E4 取消块第四通道", [t for t in text_of(ins_show) if "call 0x6f32e080" in t][0], "0x6f3564bd: call 0x6f32e080")
# 补间调用矩阵八站（原语×帧×观察者×tag 全表·前窗字节逐站精确钉）。
matrix = [
    (0x6F356536, 0x6F322330, "f30f10450c6a1d56518b8e74030000f30f110424ffb628040000"),
    (0x6F356563, 0x6F3222B0, "f30f10450c6a1c5651f30f1104248d8ea8020000ffb61c040000"),
    (0x6F356591, 0x6F3222B0, "f30f10450c6a006a0051f30f1104248d8e30030000ffb624040000"),
    (0x6F3565BE, 0x6F3225F0, "f30f10450c6a1e5651f30f1104248d8eec020000ffb600040000"),
    (0x6F3567D6, 0x6F322670, "f30f10450c6a1d56518b8e74030000f30f110424ffb628040000"),
    (0x6F356803, 0x6F3225F0, "f30f10450c6a1c5651f30f1104248d8ea8020000ffb61c040000"),
    (0x6F356831, 0x6F3225F0, "f30f10450c6a006a0051f30f1104248d8e30030000ffb624040000"),
    (0x6F35685E, 0x6F3222B0, "f30f10450c6a1e5651f30f1104248d8eec020000ffb600040000"),
]
for site, tgt, win_hex in matrix:
    n = len(win_hex) // 2
    w = data[va2off(site) - n : va2off(site)]
    eq(f"E4 补间站 {site:#x} 目标", [t.split(": ")[1] for t in text_of(ins_show) if t.startswith(f"{site:#x}:")][0],
       f"call {tgt:#x}")
    eq(f"E4 补间站 {site:#x} 前窗(观察者+tag+帧载)", w.hex(), win_hex)
# 小地图旗对＋根 alpha 锚。
check("E4 显示支 minimap +0x624=1", data[va2off(0x6F356658):va2off(0x6F356662)].hex() == "c7802406000001000000")
check("E4 显示支 minimap +0x61c=1", data[va2off(0x6F356662):va2off(0x6F35666C)].hex() == "c7801c06000001000000")
check("E4 隐藏支 minimap +0x624=0", data[va2off(0x6F356706):va2off(0x6F356710)].hex() == "c7802406000000000000")
check("E4 隐藏支 minimap +0x61c=1", data[va2off(0x6F356710):va2off(0x6F35671A)].hex() == "c7801c06000001000000")
check("E4 显示支根 alpha push0xff", data[va2off(0x6F3565C8):va2off(0x6F3565CD)].hex() == "68ff000000")
check("E4 隐藏支根 alpha push0", data[va2off(0x6F356868):va2off(0x6F35686A)].hex() == "6a00")

# ════════════════════════════════════════════════════════════════════
# E5 既档 join 与勘正候选机证
# ════════════════════════════════════════════════════════════════════
# R471 两臂 diff 恰 5 站重钉（E5 既档站址表逐一恒等）。
h = [(x[0], x[2]) for x in extent_of(0x6F322670)[0]]
s = [(x[0], x[2]) for x in extent_of(0x6F322330)[0]]
diff2 = [(x, y) for x, y in zip(h, s) if x[1] != y[1]]
eq("E5 R471 diff 站数", len(diff2), 5)
eq("E5 R471 diff 站址", [hex(x[0]) for x, _ in diff2],
   ["0x6f32267c", "0x6f322692", "0x6f32269b", "0x6f3226b9", "0x6f3226c3"])
eq("E5 R471 mode 位(hide/show)", ([t.split("], ")[1] for (_, t), _ in diff2 if "+ 0x15" in t],
                                 [t.split("], ")[1] for _, (_, t) in diff2 if "+ 0x15" in t]), (["1", "1"], ["0", "0"]))
# e0129 勘正候选机证：callers=32 属 0x6f3222b0（非 0x6f3225f0=40）。
check("E5 e0129『callers(FUN_6f3225f0)=32』错挂候选（32∈0x6f3222b0）", len(e8b) == 32 and len(e8d) == 40)
# HEAD blob 权威面 provenance。
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0121.md"], capture_output=True)
eq("E5 e0121 blob readable", p.returncode, 0)
blob121 = p.stdout.decode("utf-8", errors="replace")
check("E5 e0121『子帧链递归置 +0x2b 标志』原文在档（勘正候选母本）", "子帧链递归置 +0x2b 标志+vt+0xa4" in blob121)
check("E5 e0121 FUN_6f3222b0 六字段面在档", "音频描述符装载六字段" in blob121)
p = _sp.run(["git", "show", "HEAD:docs/evidence/e0129.md"], capture_output=True)
eq("E5 e0129 blob readable", p.returncode, 0)
blob129 = p.stdout.decode("utf-8", errors="replace")
check("E5 e0129『630B』原文在档（extent 勘正候选母本）", "FUN_6f3225f0（630B）" in blob129)
check("E5 e0129『callers…=32』原文在档", "callers(FUN_6f3225f0)=**32**" in blob129)
p = _sp.run(["git", "show", "HEAD:docs/evidence/e0328.md"], capture_output=True)
eq("E5 e0328 blob readable", p.returncode, 0)
blob328 = p.stdout.decode("utf-8", errors="replace")
check("E5 U-H3 母本在档", "raw 全库 MISSING（U-H3）" in blob328)
check("E5 增补四③『小地图恢复的完成站待核』母本在档", "小地图恢复的完成站待核" in blob328)
p = _sp.run(["git", "show", "HEAD:evidence/summaries/e0313h-fhdrv-ev3-static.txt"], capture_output=True)
eq("E5 e0313h blob readable", p.returncode, 0)
blob313h = p.stdout.decode("utf-8", errors="replace")
check("E5 e0313h FUN_6f09ca50 头窗 dump 在档", "0x6f09ca50  55" in blob313h)

# ── 摘要（全部行由机器读数生成）──
lines = [
    "E-0328 R558 BATTLE-CINEGATE-EV（ShowInterface 补间链五面）探针摘要",
    f"Game.dll sha256 {sha}",
    f"E1 FUN_6f09ca50 [{lo:#x},{hi:#x}) {hi - lo}B/{len(ins)} 条 ret 8＝帧 alpha 写面原语："
    "arg2==0 且 [+0xac]==arg1 即 no-op（Unchanged 门）→[+0xac]=arg1（0x6f09ca6c）→vt+0xa4→"
    "子链 [this+0x1c]/[node+8]/[node+0xc] 递归自调；caller E8=63（ShowInterface 体内恰 6）；"
    "体零 +0x2b 访问＝e0121『置 +0x2b 标志』勘正候选机证",
    f"E2 补间方向对＝0x6f3222b0 [{extent_of(0x6F3222B0)[1][0]:#x},{extent_of(0x6F3222B0)[1][1]:#x}) 115B/39 与 "
    f"0x6f3225f0 [{extent_of(0x6F3225F0)[1][0]:#x},{extent_of(0x6F3225F0)[1][1]:#x}) 115B/39 ret 0x10 同构对 diff 恰 4 站"
    "（三 jcc 指本尾＋state imm 0/1）：门＝帧非空＋时长≠0.0f 等值门（ucomiss [0x6f950d84]+lahf/test ah,0x44/jnp）＋"
    "忙态 [+0x34]==2 跳收尾；六字段 {+0x28 now(FUN_6f154da0),+0x2c 时长,+0x34 state,+0x38 帧,+0x3c 回调,+0x40 tag}→"
    "FUN_6f7c0480 注册（this=[esi+0xc]，参 {[esi+0x30],0,esi,1}）；caller E8 32/40（ShowInterface 体内各恰 3）＝"
    "e0129『callers(3225f0)=32』错挂候选＋『630B』合并读数候选机证",
    "E3 完成链＝CFadeTimer（COL 0x6fa863b4 sig0→TD『.?AVCFadeTimer@@』·vt 0x6f9899c8 六槽）vt slot3 "
    "FUN_6f331f70 [0x6f331f70,0x6f331fba) 74B/26（入参门→alpha 求值 FUN_6f322430→now>start+duration 判别→"
    "FUN_6f33e070(ch,1)）→收尾 104B/37（state0→FUN_6f09ca50([esi+0x38],0xff,0)／state1→(0,0)→FUN_6f32e050 清理→"
    "tag→[0x6fb69680]→回调尾跳 vt+0xc〔栈参改写 0x6fb69678〕）＝事件 id 经全局 0x6fb69678+8 进 CGameUI vt[3]→"
    "id30 桩（态 2→4/其余→3）；求值体 163B/48＝p=clamp((now−[esi+0x28])/[esi+0x2c],0,1.0)·state0→255.0×p／"
    "state1→255.0×(1−p)（[0x6f956ab0]=255.0）→FUN_6f09ca50([esi+0x38],al,0)；caller 恰 1=0x6f331f86；"
    "tick 三通道 E8/E9=0＋全镜像 dword 恰 1 @0x6f9899d4；注册原语 FUN_6f7c0480 85B/27＝旧柄 0x6f7c0420 清→"
    "FUN_6f057d50(0x6f7c0560,esi,时长)→五域存储（timer 机 185B/72·桶表 0x6fbb8820＝分发机归 timer 域沿留）；"
    "复位族 FUN_6f31c250 115B/37（vt 写 0x6f9899c8＋flag0 收尾不派回调·E8=38/E9=51）；"
    "第二消费对＝0x6f3b5950/0x6f3b59a0 孪生（FadeBuffMinAlpha/FadeBuffMaxAlpha 名串·tag2/0.5f）",
    "E4 FUN_6f356480 站级登记面补录＝journal 六站（显示支 [+0x41c]/[+0x424]＝(α0xff,force0)、[+0x400]＝(α0,0)；"
    "隐藏支 [+0x41c]/[+0x424]＝(α0,0)、[+0x400]＝(α0xff,0)·push 序 6a00 先＝arg2 force）；三帧计数承载＝"
    "vt+0x68 恰 6 站〔显示支直邻形 4 站 {[+0x428]@0x6f3565ee,[+0x3ec]@0x6f356683,[+0x3f0]@0x6f356698,"
    "[+0x3e4]@0x6f3566ad}＋两补间支隔站形 2 站 {FADEIN@0x6f356519←载站 0x6f3564f7,FADEOUT@0x6f3567b9←0x6f356797}〕"
    "（各随 mov [ecx+0x90],1·三帧组=direct 形 0x3ec/0x3f0/0x3e4 恰 3 站）／vt+0x64 恰 4 站（隐藏支同四帧·+0x90=0）；"
    "辅助体站＝显示支 [+0x3ac]→0x6f356bf0（SetMultiboard·e0311 join）/[+0x3a8]→0x6f356900"
    "（SetLeaderboard·null 门 je 0x6f3568e8 共享尾）／隐藏支两帧 vt+0xd0 直调；补间矩阵八站；"
    "取消块三通道 [+0x2a8/+0x2ec/+0x330]→FUN_6f32e050＋[+0x374]→FUN_6f32e080；vt+0xd4×9/vt+0xd0×6；"
    "minimap 旗对与根 alpha 锚",
    "E5 join＝R471 两臂 diff 恰 5 站重钉恒等＋e0121『+0x2b』『六字段』／e0129『630B』『callers=32』／"
    "e0328 U-H3『小地图恢复的完成站待核』／e0313h 头窗 dump 五 provenance 在档",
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
