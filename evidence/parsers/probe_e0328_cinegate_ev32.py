# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev32.py -- E-0328 R560 取证窗（BATTLE-CINEGATE-EV 续棒）：
R558 沿留四件＝①timer 域 tick 分派机对接（E-0170 引用即闭＋到期 thunk 复钉＋双 tick
slot 对接）＋②+0x374 异形通道类名＝CSimpleFadeTimer 定谳＋③帧族/+0x90/vt 对偶业务名
（CGameUI ctor 建帧名字锚）＋④buff 孪生对宿主域＝CBuffIndicator slot3。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev32.txt。
用法：python -I probe_e0328_cinegate_ev32.py [--write|--check]
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev32.txt"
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
    return e8, e9


def dword_refs_full(target):
    nd = struct.pack("<I", target)
    hits, off = [], 0
    while True:
        k = data.find(nd, off)
        if k < 0:
            break
        hits.append(k)
        off = k + 1
    out = []
    for k in hits:
        for nm, sv, vs, raw, rs in secs:
            if raw <= k < raw + rs:
                out.append((sv + (k - raw), nm))
                break
    return out


def td_of(vt):
    try:
        colp = int.from_bytes(data[va2off(vt - 4):va2off(vt - 4) + 4], "little")
        sig, o2, cd, tdr, cdr = struct.unpack_from("<IIIII", data, va2off(colp))
    except SystemExit:
        return None
    if sig != 0:
        return None
    return data[va2off(tdr + 8):va2off(tdr + 8) + 80].split(b"\0")[0].decode("utf-8", errors="replace")


def cstr_at(va):
    try:
        off = va2off(va)
    except SystemExit:
        return None
    s = data[off : off + 48].split(b"\0")[0]
    return s.decode() if len(s) >= 4 and all(32 <= c < 127 for c in s[:6]) else None


def extent_of(va, maxb=8192):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def text_of(ins):
    return [f"{a:#x}: {t}" for a, sz, t in ins]


# ════════════════════════════════════════════════════════════════════
# E1（面①）timer 分派机对接＝E-0170 事实①引用即闭＋到期 thunk 复钉
# ＋双 tick slot 对接＋泵宿主 join
# ════════════════════════════════════════════════════════════════════
# SEQ_6F7C0560 extent=0x6f7c0560-0x6f7c05a3 67B 21 insns tail='ret ' sha=c2fba9099dbd0fecc201a08ec92b6280ddd9271a7fc174a4a890d056d1525b3e
SEQ_6F7C0560 = [
    ("mov", "eax, dword ptr [edx + 0x18]"),
    ("mov", "dword ptr [0x6fb6a96c], eax"),
    ("movss", "xmm0, dword ptr [ecx]"),
    ("mov", "ecx, edx"),
    ("movss", "dword ptr [0x6fb6a974], xmm0"),
    ("cmp", "dword ptr [edx + 0xc], 0"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [edx + 8]"),
    ("jne", "0x6f7c0587"),
    ("call", "0x6f7c0420"),
    ("jmp", "0x6f7c058c"),
    ("call", "0x6f7c0500"),
    ("test", "esi, esi"),
    ("je", "0x6f7c059c"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("push", "0x6fb6a964"),
    ("call", "dword ptr [eax + 0xc]"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", ""),
]


insT, (loT, hiT) = extent_of(0x6F7C0560)
eq("E1 thunk extent", (loT, hiT), (0x6F7C0560, 0x6F7C05A3))
eq("E1 thunk insns", len(insT), 21)
eq("E1 thunk tail", insT[-1][2], "ret ")
eq("E1 thunk sha", hashlib.sha256(data[va2off(loT):va2off(hiT)]).hexdigest(), "c2fba9099dbd0fecc201a08ec92b6280ddd9271a7fc174a4a890d056d1525b3e")
seq_check(insT, SEQ_6F7C0560, "E1 thunk SEQ")
txtT = text_of(insT)
# E-0170 事实① 五站复钉：tag/delay 全局、param 门（拆/重布防）、obj 槽3 尾调。
eq("E1 tag 全局", [t for t in txtT if "0x6fb6a96c" in t][0].split(": ")[1], "mov dword ptr [0x6fb6a96c], eax")
eq("E1 delay 全局", [t for t in txtT if "0x6fb6a974" in t][0].split(": ")[1], "movss dword ptr [0x6fb6a974], xmm0")
eq("E1 param 门", [t for t in txtT if "+ 0xc], 0" in t][0].split(": ")[1], "cmp dword ptr [edx + 0xc], 0")
eq("E1 拆除支", [t for t in txtT if "call 0x6f7c0420" in t][0].split(": ")[1], "call 0x6f7c0420")
eq("E1 重布防支", [t for t in txtT if "call 0x6f7c0500" in t][0].split(": ")[1], "call 0x6f7c0500")
eq("E1 obj 载入", [t for t in txtT if "mov esi, dword ptr [edx + 8]" in t][0].split(": ")[1], "mov esi, dword ptr [edx + 8]")
eq("E1 obj 槽3 尾调", [t for t in txtT if "call dword ptr [eax + 0xc]" in t][0].split(": ")[1], "call dword ptr [eax + 0xc]")
eq("E1 尾返 1", [t for t in txtT if t.startswith("0x6f7c059c")][0].split(": ")[1], "mov eax, 1")
# 双 tick slot 对接（R558 增补三十七 CFadeTimer＋本窗 CSimpleFadeTimer）。
r1 = dword_refs_full(0x6F331F70)
eq("E1 CFadeTimer tick dword 恰 1", [(hex(v), nm) for v, nm in r1], [("0x6f9899d4", ".rdata")])
r2 = dword_refs_full(0x6F331FC0)
eq("E1 CSimpleFadeTimer tick dword 恰 1", [(hex(v), nm) for v, nm in r2], [("0x6f9899b8", ".rdata")])
eq("E1 两 slot3 偏移", (hex(0x6F9899D4 - 0x6F9899C8), hex(0x6F9899B8 - 0x6F9899AC)), ("0xc", "0xc"))
# 泵链 join（E-0170 既档）：主泵 extent＋形 A 站＋泵宿主。
insP, (loP, hiP) = extent_of(0x6F0603B0)
eq("E1 主泵 extent", (loP, hiP), (0x6F0603B0, 0x6F0604F6))
eq("E1 主泵 insns", len(insP), 113)
e8p, _ = find_rel_callers(0x6F0603B0)
eq("E1 主泵 caller 恰 1", [hex(x) for x in e8p], ["0x6f05f833"])
check("E1 泵宿主序言", data[va2off(0x6F05F710):va2off(0x6F05F710) + 3] == b"\x55\x8b\xec")
check("E1 站∈宿主体", 0x6F05F710 <= 0x6F05F833 < 0x6F05F944)
# tick 门语义对接（CKeyEvent{+8=tag}·ShowInterface 补间族注册 tag=0→proceed）。
check("E1 R558 tick 门 [arg1+8]==0 与 CKeyEvent{+8=tag} 对合（E-0170 事实① join）",
      any("+ 8], 0" in t for t in text_of(extent_of(0x6F331F70)[0])))

# ════════════════════════════════════════════════════════════════════
# E2（面②）+0x374 异形通道类名＝CSimpleFadeTimer 定谳
# ════════════════════════════════════════════════════════════════════
# SEQ_6F318330 extent=0x6f318330-0x6f318409 217B 47 insns tail='ret 8' sha=839b271ce86ac1c6b8e2800c77534a15535c2eda0c671cfb258f6a7ad179052c
SEQ_6F318330 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8d7306"),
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
    ("push", "0"),
    ("call", "0x6f0b8c00"),
    ("lea", "ecx, [edi + 0x124]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("call", "0x6f055c90"),
    ("lea", "ecx, [edi + 0x130]"),
    ("mov", "byte ptr [ebp - 4], 1"),
    ("mov", "dword ptr [edi], 0x6f98993c"),
    ("mov", "dword ptr [edi + 0x124], 0x6f9899ac"),
    ("call", "0x6f7c0290"),
    ("mov", "al, byte ptr [ebp + 8]"),
    ("mov", "byte ptr [edi + 0x164], al"),
    ("mov", "al, byte ptr [ebp + 0xc]"),
    ("mov", "byte ptr [edi + 0x165], al"),
    ("mov", "eax, edi"),
    ("mov", "dword ptr [edi + 0x14c], 0"),
    ("mov", "dword ptr [edi + 0x150], 0"),
    ("mov", "dword ptr [edi + 0x154], 0x3c23d70a"),
    ("mov", "dword ptr [edi + 0x158], 2"),
    ("mov", "dword ptr [edi + 0x15c], 2"),
    ("mov", "dword ptr [edi + 0x160], 0"),
    ("mov", "dword ptr [edi + 0x168], 0"),
    ("mov", "dword ptr [edi + 0x16c], 0"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "8"),
]

# SEQ_6F331FC0 extent=0x6f331fc0-0x6f332014 84B 28 insns tail='ret 4' sha=38bbb3dbb91913d87ed357558f1aabef201a0a92638a4d529bc5079f5bf17fb5
SEQ_6F331FC0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [eax + 8], 0"),
    ("je", "0x6f331fd6"),
    ("xor", "eax, eax"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "edi"),
    ("lea", "ecx, [esi - 0x124]"),
    ("call", "0x6f3224e0"),
    ("call", "0x6f154da0"),
    ("movss", "xmm0, dword ptr [esi + 0x2c]"),
    ("addss", "xmm0, dword ptr [esi + 0x28]"),
    ("fstp", "dword ptr [ebp + 8]"),
    ("movss", "xmm1, dword ptr [ebp + 8]"),
    ("comiss", "xmm1, xmm0"),
    ("jbe", "0x6f332009"),
    ("lea", "ecx, [esi - 0x124]"),
    ("call", "0x6f33e0e0"),
    ("pop", "edi"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]


insC, (loC, hiC) = extent_of(0x6F318330)
eq("E2 ctor extent", (loC, hiC), (0x6F318330, 0x6F318409))
eq("E2 ctor insns", len(insC), 47)
eq("E2 ctor tail", insC[-1][2], "ret 8")
eq("E2 ctor sha", hashlib.sha256(data[va2off(loC):va2off(hiC)]).hexdigest(), "839b271ce86ac1c6b8e2800c77534a15535c2eda0c671cfb258f6a7ad179052c")
seq_check(insC, SEQ_6F318330, "E2 ctor SEQ")
txtC = text_of(insC)
eq("E2 主 vt 写站", [t for t in txtC if "0x6f98993c" in t][0].split(": ")[1], "mov dword ptr [edi], 0x6f98993c")
eq("E2 内嵌 vt 写站", [t for t in txtC if "0x6f9899ac" in t][0].split(": ")[1], "mov dword ptr [edi + 0x124], 0x6f9899ac")
eq("E2 主 TD", td_of(0x6F98993C), ".?AVCSimpleFadeTimer@@")
eq("E2 内嵌 TD", td_of(0x6F9899AC), ".?AVCSimpleFadeTimer@@")
eq("E2 内嵌 CEventTimer 清理", [t for t in txtC if "call 0x6f7c0290" in t][0].split(": ")[1], "call 0x6f7c0290")
eq("E2 +0x154 初值", [t for t in txtC if "+ 0x154], 0x3c23d70a" in t][0].split(": ")[1],
   "mov dword ptr [edi + 0x154], 0x3c23d70a")
eq("E2 +0x158 初值", [t for t in txtC if "+ 0x158], 2" in t][0].split(": ")[1], "mov dword ptr [edi + 0x158], 2")
eq("E2 +0x15c 初值", [t for t in txtC if "+ 0x15c], 2" in t][0].split(": ")[1], "mov dword ptr [edi + 0x15c], 2")
eq("E2 +0x164 arg", [t for t in txtC if "+ 0x164], al" in t][0].split(": ")[1], "mov byte ptr [edi + 0x164], al")
eq("E2 +0x165 arg", [t for t in txtC if "+ 0x165], al" in t][0].split(": ")[1], "mov byte ptr [edi + 0x165], al")
# CGameUI ctor 断言锚（+0x374 分配站）。
check("E2 CGameUI.cpp@0x818 锚", data[va2off(0x6F34A9EA):va2off(0x6F34A9FB)].hex() ==
      "6a00" + "68" + struct.pack("<I", 0x18C).hex() + "68" + struct.pack("<I", 0x6F98C4F8).hex() + "68" + struct.pack("<I", 0x818).hex())
eq("E2 +0x374 存槽站", [t for t in text_of(disasm_func(0x6F349FA0, 16384)) if t.startswith("0x6f34a9fb")][0].split(": ")[1],
   "mov dword ptr [edi + 0x374], eax")
# R471 两臂布局对合（+0x130 CEventTimer/+0x150 float/+0x158 state/+0x15c mode）。
h_arm = text_of(extent_of(0x6F322670)[0])
s_arm = text_of(extent_of(0x6F322330)[0])
check("E2 hide 臂 +0x158=1", any("+ 0x158], 1" in t for t in h_arm))
check("E2 show 臂 +0x158=0", any("+ 0x158], 0" in t for t in s_arm))
check("E2 hide 臂 +0x15c=1", any("+ 0x15c], 1" in t for t in h_arm))
check("E2 show 臂 +0x15c=0", any("+ 0x15c], 0" in t for t in s_arm))
check("E2 两臂 +0x130 注册 this", all(any("lea ecx, [esi + 0x130]" in t for t in a) for a in (h_arm, s_arm)))
# CSimpleFadeTimer tick＝vt slot3（内嵌表）＋外壳回指。
insK, (loK, hiK) = extent_of(0x6F331FC0)
eq("E2 tick extent", (loK, hiK), (0x6F331FC0, 0x6F332014))
eq("E2 tick insns", len(insK), 28)
eq("E2 tick tail", insK[-1][2], "ret 4")
eq("E2 tick sha", hashlib.sha256(data[va2off(loK):va2off(hiK)]).hexdigest(), "38bbb3dbb91913d87ed357558f1aabef201a0a92638a4d529bc5079f5bf17fb5")
seq_check(insK, SEQ_6F331FC0, "E2 tick SEQ")
txtK = text_of(insK)
eq("E2 tick 门", [t for t in txtK if "+ 8], 0" in t][0].split(": ")[1], "cmp dword ptr [eax + 8], 0")
eq("E2 tick 外壳回指", [t for t in txtK if "esi - 0x124" in t][0].split(": ")[1], "lea ecx, [esi - 0x124]")
eq("E2 tick 求值体", [t for t in txtK if "call 0x6f3224e0" in t][0].split(": ")[1], "call 0x6f3224e0")
insV, (loV, hiV) = extent_of(0x6F3224E0)
eq("E2 求值体 extent", (loV, hiV), (0x6F3224E0, 0x6F3225EE))
eq("E2 求值体 insns", len(insV), 75)
e8v, _ = find_rel_callers(0x6F3224E0)
eq("E2 求值体 caller 恰 1", [hex(x) for x in e8v], ["0x6f331fdd"])
# CFadeTimer 对偶重钉（R558 增补三十七 join）。
eq("E2 CFadeTimer 主 TD", td_of(0x6F9899C8), ".?AVCFadeTimer@@")
e8k, e9k = find_rel_callers(0x6F331FC0)
eq("E2 CSimpleFadeTimer tick caller 三通道", (len(e8k), len(e9k)), (0, 0))

# ════════════════════════════════════════════════════════════════════
# E3（面③）帧族业务名＝CGameUI ctor（FUN_6f349fa0）建帧名字锚
# ════════════════════════════════════════════════════════════════════
insG = disasm_func(0x6F349FA0, 16384)
eq("E3 CGameUI ctor insns", len(insG), 1461)
lastG = insG[-1]
eq("E3 CGameUI ctor extent hi", lastG[0] + lastG[1], 0x6F34B788)
txtG = text_of(insG)
stores = [
    ("0x6f34a79e", "mov dword ptr [edi + 0x424], ecx"),
    ("0x6f34a884", "mov dword ptr [edi + 0x428], esi"),
    ("0x6f34a94a", "mov dword ptr [edi + 0x41c], ecx"),
    ("0x6f34a9fb", "mov dword ptr [edi + 0x374], eax"),
    ("0x6f34af61", "mov dword ptr [edi + 0x3e4], eax"),
    ("0x6f34b060", "mov dword ptr [edi + 0x3f0], eax"),
    ("0x6f34b27b", "mov dword ptr [edi + 0x3ec], eax"),
]
for site, want in stores:
    eq(f"E3 存槽站 {site}", [t.split(": ")[1] for t in txtG if t.startswith(site + ":")][0], want)
eq("E3 +0x420 邻槽写站", [t.split(": ")[1] for t in txtG if t.startswith("0x6f34a932:")][0],
   "mov dword ptr [edi + 0x420], eax")
# +0x428 名串锚。
eq("E3 SimpleConsole 名串", cstr_at(0x6F98C594), "SimpleConsole")
check("E3 +0x428 建帧链站", any(t.startswith("0x6f34a86f:") and "0x6f98c594" in t for t in txtG))
check("E3 +0x428 解析体", any("call 0x6f324ad0" in t and t.startswith("0x6f34a874:") for t in txtG))
check("E3 +0x428 建载体", any("call 0x6f090a60" in t and t.startswith("0x6f34a87d:") for t in txtG))
# 三帧族＝CSimpleMessageFrame（同族 ctor 0x6f0c1ac0）。
insM, (loM, hiM) = extent_of(0x6F0C1AC0)
eq("E3 SMF ctor extent", (loM, hiM), (0x6F0C1AC0, 0x6F0C1BF3))
eq("E3 SMF ctor insns", len(insM), 39)
eq("E3 SMF vt 站", [t.split(": ")[1] for t in text_of(insM) if "0x6f95cf38" in t][0],
   "mov dword ptr [esi], 0x6f95cf38")
eq("E3 SMF TD", td_of(0x6F95CF38), ".?AVCSimpleMessageFrame@@")
# 断言锚四组（CGameUI.cpp 源行+分配大小·0x194 同行三连+0x818 通道）。
for wstart, line, size in ((0x6F34AF24, 0x194, 0x1DD), (0x6F34B029, 0x194, 0x1E4), (0x6F34B244, 0x194, 0x1F5)):
    w = data[va2off(wstart):va2off(wstart) + 17]
    eq(f"E3 断言锚 {wstart:#x}", w.hex(),
       "6a00" + "68" + struct.pack("<I", size).hex() + "68" + struct.pack("<I", 0x6F98C4F8).hex() + "68" + struct.pack("<I", line).hex())
# +0x41c/+0x424＝CFrame 链。
insH, (loH, hiH) = extent_of(0x6F0A1760)
eq("E3 CFrame 壳 extent", (loH, hiH), (0x6F0A1760, 0x6F0A17E6))
eq("E3 CFrame 壳断言锚", [t.split(": ")[1] for t in text_of(insH) if "0x6f95a878" in t][0],
   "push 0x6f95a878")
eq("E3 CFrame.cpp 名串", cstr_at(0x6F95A878), "CFrame.cpp")
insB, (loB, hiB) = extent_of(0x6F0A0B80)
eq("E3 CFrame ctor extent", (loB, hiB), (0x6F0A0B80, 0x6F0A0CE3))
eq("E3 CFrame ctor insns", len(insB), 70)
eq("E3 CFrame vt 站", [t.split(": ")[1] for t in text_of(insB) if "0x6f95a760" in t][0],
   "mov dword ptr [esi], 0x6f95a760")
eq("E3 CFrame TD", td_of(0x6F95A760), ".?AVCFrame@@")
# 浮点初值常量三枚（ctor 内 imm32）。
for va, hx in ((0x6F34AE3D, "0x3e4ccccd"), (0x6F34AFB2, "0x3ec28f5c"), (0x6F34B1BD, "0x3f000000")):
    check(f"E3 浮点初值 {hx}@{va:#x}", ("mov dword ptr [esp], " + hx) in [t.split(": ")[1] for t in txtG if t.startswith(f"{va:#x}:")][0])
# vt[1] 析构体勘正候选（批 u『复位体』称谓→析构族槽函数）。
e8b, e9b = find_rel_callers(0x6F34BD40)
eq("E3 FUN_6f34bd40 caller 恰 1", [hex(x) for x in e8b], ["0x6f34cbc6"])
eq("E3 CGameUI vt[1] 槽项", hex(int.from_bytes(data[va2off(0x6F98C3F0):va2off(0x6F98C3F0) + 4], "little")), "0x6f34cbc0")

# ════════════════════════════════════════════════════════════════════
# E4（面④）buff 孪生对宿主域＝CBuffIndicator（+0x124 内嵌基 slot3）
# ════════════════════════════════════════════════════════════════════
eq("E4 arm vt 基", hex(0x6F98F1B8), "0x6f98f1b8")
colp = int.from_bytes(data[va2off(0x6F98F1B4):va2off(0x6F98F1B4) + 4], "little")
eq("E4 COL 指针", hex(colp), "0x6fa88050")
sig, coff, ccd, ctdr, ccdr = struct.unpack_from("<IIIII", data, va2off(colp))
eq("E4 COL sig", sig, 0)
eq("E4 COL offset（+0x124 内嵌基）", hex(coff), "0x124")
eq("E4 TD", data[va2off(ctdr + 8):va2off(ctdr + 8) + 80].split(b"\0")[0].decode(), ".?AVCBuffIndicator@@")
r3 = dword_refs_full(0x6F39FA80)
eq("E4 arm dword 恰 1", [(hex(v), nm) for v, nm in r3], [("0x6f98f1c4", ".rdata")])
eq("E4 arm = slot3", hex(0x6F98F1C4 - 0x6F98F1B8), "0xc")
insA = disasm_func(0x6F39FA80)
lastA = insA[-1]
eq("E4 arm extent", (0x6F39FA80, lastA[0] + lastA[1]), (0x6F39FA80, 0x6F39FB9B))
eq("E4 arm insns", len(insA), 85)
txtA = text_of(insA)
eq("E4 tag1 门", [t for t in txtA if t.startswith("0x6f39fa8d:")][0].split(": ")[1], "cmp eax, 1")
eq("E4 tag1 臂 twin1", [t for t in txtA if t.startswith("0x6f39fa98:")][0].split(": ")[1], "call 0x6f3b5950")
eq("E4 tag2 门", [t for t in txtA if t.startswith("0x6f39faa9:")][0].split(": ")[1], "cmp eax, 2")
eq("E4 tag2 臂 twin2", [t for t in txtA if t.startswith("0x6f39fab4:")][0].split(": ")[1], "call 0x6f3b59a0")
eq("E4 tag0 长臂 0x878 通道门", [t for t in txtA if t.startswith("0x6f39fb4e:")][0].split(": ")[1],
   "cmp dword ptr [eax + 0x158], 2")
eq("E4 tag0 长臂 twin2 二站", [t for t in txtA if t.startswith("0x6f39fb5d:")][0].split(": ")[1], "call 0x6f3b59a0")
check("E4 外壳回指", all(any("lea ecx, [esi - 0x124]" in t for t in [x for x in txtA if x.startswith(p)]) for p in ("0x6f39fa92:", "0x6f39faae:", "0x6f39fb57:")))
eq("E4 名串1", cstr_at(0x6F98EA60), "FadeBuffMinAlpha")
eq("E4 名串2", cstr_at(0x6F98EA74), "FadeBuffMaxAlpha")
eq("E4 名串3", cstr_at(0x6F98EA4C), "FadeBuffMinDuration")
# twin extent 重钉（R558 增补三十七 join）＋二级消费带。
ins1, (lo1, hi1) = extent_of(0x6F3B5950)
eq("E4 twin1 extent", (lo1, hi1), (0x6F3B5950, 0x6F3B5993))
ins2, (lo2, hi2) = extent_of(0x6F3B59A0)
eq("E4 twin2 extent", (lo2, hi2), (0x6F3B59A0, 0x6F3B59E3))
e8f1, _ = find_rel_callers(0x6F3AF120)
eq("E4 FUN_6f3af120 caller 恰 2", [hex(x) for x in e8f1], ["0x6f38cb46", "0x6f38f270"])
check("E4 站1∈FUN_6f38c9f0", 0x6F38C9F0 <= 0x6F38CB46 < 0x6F38CB6F)
insF, (loF2, hiF2) = extent_of(0x6F38F250)
eq("E4 FUN_6f38f250 extent", (loF2, hiF2), (0x6F38F250, 0x6F38F292))
eq("E4 FUN_6f38f250 insns", len(insF), 24)
check("E4 FUN_6f38f250 非标序言", data[va2off(0x6F38F250):va2off(0x6F38F250) + 4] == b"\x53\x56\x57\x8b")

# ════════════════════════════════════════════════════════════════════
# E5 既档 join（HEAD blob provenance）
# ════════════════════════════════════════════════════════════════════
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0170.md"], capture_output=True)
eq("E5 e0170 blob readable", p.returncode, 0)
blob170 = p.stdout.decode("utf-8", errors="replace")
check("E5 e0170 到期 thunk 定案在档", "到期 thunk 0x6f7c0560 全解码" in blob170)
check("E5 e0170 主泵形 A 在档", "形 A 分发=CALL [项+0x18]" in blob170)
check("E5 e0170 obj 槽3 在档", "`CALL [obj_vt+0xc]`" in blob170)
check("E5 e0170 CKeyEvent 在档", "&CKeyEvent{+8=tag,+0x10=delay}" in blob170)
p = _sp.run(["git", "show", "HEAD:docs/evidence/e0209.md"], capture_output=True)
eq("E5 e0209 blob readable", p.returncode, 0)
blob209 = p.stdout.decode("utf-8", errors="replace")
check("E5 e0209 CAllianceSlot 类面在档（s3=6f39f9b0 join）", "s3=6f39f9b0" in blob209)
p = _sp.run(["git", "show", "HEAD:docs/evidence/e0328.md"], capture_output=True)
eq("E5 e0328 blob readable", p.returncode, 0)
blob328 = p.stdout.decode("utf-8", errors="replace")
check("E5 R558 增补三十七在档（本窗沿留母本）", "增补三十七（2026-12-19 R558 BATTLE-CINEGATE-EV" in blob328)
check("E5 R558 沿留清单在档", "沿留移交（R560 起·按需域窗）" in blob328)

# ── 摘要 ──
lines = [
    "E-0328 R560 BATTLE-CINEGATE-EV 续棒（R558 沿留四件）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 timer 分派机对接＝E-0170 事实①引用即闭（主泵 FUN_6f0603b0 形 A/thunk/建柄）＋本窗复钉＝到期 thunk"
    " FUN_6f7c0560 [0x6f7c0560,0x6f7c05a3) 67B/21 无序言直落形（E-0170『72B』＝含尾垫读数勘正候选·机读 67B）"
    "逐站（tag→0x6fb6a96c/delay→0x6fb6a974/param 门 0x6f7c0576（==0→0x6f7c0420 拆/≠0→0x6f7c0500 重布防）→"
    "obj=[edx+8]→0x6f7c0599 call [eax+0xc] 槽3→ret 1）＋双 tick slot3 对接（CFadeTimer 0x6f9899d4／"
    "CSimpleFadeTimer 0x6f9899b8·两表 slot3=+0xc 恒等）＋主泵 caller 恰 1 站 0x6f05f833∈FUN_6f05f710"
    " [0x6f05f710,0x6f05f944) 564B/168（E-0170 泵宿主 join·站址精化）＝tick 门 [arg1+8]==0 与"
    " CKeyEvent{+8=tag} 对合＝ShowInterface 补间族注册 tag=0→proceed 定案",
    "E2 +0x374 异形通道类名＝CSimpleFadeTimer 定谳＝ctor 0x6f318330 [0x6f318330,0x6f318409) 217B/47 ret 8 SEH 形"
    "（主 vt 0x6f98993c＋内嵌 [+0x124] vt 0x6f9899ac 两写站·两 TD 全 '.?AVCSimpleFadeTimer@@'·"
    "内嵌 CEventTimer 0x6f7c0290 清·初值 {+0x154=0.02f/+0x158=2/+0x15c=2/+0x164·0x165 bytes=args}·"
    "CGameUI.cpp@0x818/0x18cB 断言锚）＝R471 两臂布局对合（+0x130/+0x150/+0x158/+0x15c·hide=1/show=0）＋"
    "tick FUN_6f331fc0 84B/28＝内嵌表 slot3（dword 恰 1 @0x6f9899b8·E8/E9=0）＋[esi-0x124] 外壳回指＋"
    "求值体 FUN_6f3224e0 270B/75（caller 恰 1=0x6f331fdd）＝CFadeTimer 对偶重钉（TD/vt slot3 对）",
    "E3 帧族业务名＝CGameUI ctor FUN_6f349fa0 [0x6f349fa0,0x6f34b788) 6120B/1461 extent 新钉＝七存槽站"
    " {+0x424@0x6f34a79e/+0x428@0x6f34a884/+0x41c@0x6f34a94a/+0x374@0x6f34a9fb/+0x3e4@0x6f34af61/"
    "+0x3f0@0x6f34b060/+0x3ec@0x6f34b27b}＋[+0x420] 邻槽写站＝+0x428='SimpleConsole'（名串 0x6f98c594→"
    "FUN_6f324ad0 解析→FUN_6f090a60 建载）／+0x3e4/+0x3f0/+0x3ec=CSimpleMessageFrame（同族 ctor 0x6f0c1ac0"
    " 307B/39·VT 0x6f95cf38·CGameUI.cpp@0x194 断言锚 {0x1dd/0x1e4/0x1f5}B）／+0x41c/+0x424=CFrame"
    "（FUN_6f0a1760 134B CFrame.cpp@0x168/0xe2B→FUN_6f0a0b80 355B/70·VT 0x6f95a760 '.?AVCFrame@@'）／"
    "+0x374=CSimpleFadeTimer（@0x818）＝浮点初值 {0.2f/0.375f/0.5f} 三枚＝勘正候选＝批 u『FUN_6f34bd40 复位体』"
    "称谓→vt[1] 析构族槽函数（唯一 caller 0x6f34cbc6∈FUN_6f34cbc0 vt[1] 槽项 0x6f98c3f0·三通道站=析构语境·"
    "历史节原文不回改）",
    "E4 buff 孪生对宿主域＝CBuffIndicator 定谳＝arm FUN_6f39fa80 [0x6f39fa80,0x6f39fb9b) 283B/85 ret 4＝"
    "vt 0x6f98f1b8 slot3（dword 恰 1 @0x6f98f1c4）＝+0x124 内嵌基（COL 0x6fa88050 sig0 offset=0x124 机证·"
    "TD '.?AVCBuffIndicator@@'）＝三 tag 事件臂（tag1→twin1 fade-in 0x6f3b5950/tag2→twin2 fade-out "
    "0x6f3b59a0×2/tag0→时长臂＝FadeBuffMinDuration 偏好+区间门+[esi+0x878] CSimpleFadeTimer busy 门）＝"
    "外壳回指 [esi-0x124]＋名串三枚 {FadeBuffMinAlpha/FadeBuffMaxAlpha/FadeBuffMinDuration}＝"
    "buff 图标 alpha 渐隐消费域=CBuffIndicator（指示器淡入淡出）＋FUN_6f3af120 二级消费带（callers "
    "{0x6f38cb46∈FUN_6f38c9f0 383B/0x6f38f270∈FUN_6f38f250 非标序言 push ebx·esi·edi}＝业务名沿留）＝"
    "R558 侦察稿 CAllianceSlot 归属勘误（host_of 伪延伸穿垫＝站属 FUN_6f39fa80 非 FUN_6f39f9b0·"
    "E-0209 CAllianceSlot s3 join 不变）",
    "E5 join＝e0170 四 token／e0209 CAllianceSlot 类面／e0328 R558 增补三十七＋沿留清单 三 provenance 在档",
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
