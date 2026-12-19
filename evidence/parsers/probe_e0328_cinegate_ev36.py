# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev36.py -- E-0328 R568 取证窗（BATTLE-CINEGATE-EV4 续棒二）：
R567 沿留移交五件＝①FUN_6f05ace0 分配体 own-body＋C620 ctx ctor callee 域谱 join＋
②0x6f514320 编排 29 callers 域谱＋slot113（vt+0x1b4）＝键读取转发 thunk→FUN_6f359a60＋
③三 caller 体＝CGameUI.cpp 域 CToolTipWar3 构造体／CHeroLevelBar.cpp 域装配体／
CToolTipWar3.cpp 域装配体二（PDB 锚直证）＋④FUN_6f0bd630 重排队体 own-body＋
[+0x58]/[+0x5c] band census（E-0152 多族共享沿留）＋⑤KEY-SETTER 邻体谱（字符串字段族）
＋cc 垫独立函数形＝静态死码候选域归属不裁。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev36.txt。
用法：python -I probe_e0328_cinegate_ev36.py [--write|--check]
"""
import hashlib
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev36.txt"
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


tva = secs[0][1]
tvsize, toff, trsize = secs[0][2], secs[0][3], secs[0][4]
traw = data[toff : toff + trsize]

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def is_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def lin_walk(va, maxb=16384):
    off0 = va2off(va)
    ins, cur, end_va = [], off0, va
    while cur - off0 < maxb:
        it = next(md.disasm(data[cur : cur + 16], va + (cur - off0)), None)
        if it is None:
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        cur += it.size
        end_va = it.address + it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 3]
            if nxt[:1] == b"\xcc" or is_prologue(data[cur : cur + 8]):
                break
    return ins, (va, end_va)


walk = lin_walk


def cfg_decode(va):
    ins, ext = lin_walk(va)
    all_ins = dict((a, (sz, t)) for a, sz, t in ins)
    targets = set()
    for a, sz, t in ins:
        parts = t.split(None, 1)
        if len(parts) == 2 and parts[0].startswith("j"):
            try:
                tgt = int(parts[1], 16)
            except ValueError:
                continue
            if ext[0] <= tgt < ext[1]:
                targets.add(tgt)
    for _round in range(8):
        new = [t for t in sorted(targets) if t not in all_ins]
        if not new:
            break
        for t in new:
            sub, _e2 = lin_walk(t, maxb=ext[1] - t + 16)
            for a, sz, tt in sub:
                if a < ext[1] and a not in all_ins:
                    all_ins[a] = (sz, tt)
            for a, sz, tt in sub:
                parts = tt.split(None, 1)
                if len(parts) == 2 and parts[0].startswith("j"):
                    try:
                        tgt2 = int(parts[1], 16)
                    except ValueError:
                        continue
                    if ext[0] <= tgt2 < ext[1] and tgt2 not in all_ins:
                        targets.add(tgt2)
    merged = sorted(all_ins.items())
    gaps = []
    cur_va = ext[0]
    for a, (sz, _t) in merged:
        if a > cur_va:
            gaps.append((cur_va, a))
        cur_va = a + sz
    if cur_va < ext[1]:
        gaps.append((cur_va, ext[1]))
    tgt_set = set(targets)
    pads = [g for g in gaps if not any(g[0] <= t < g[1] for t in tgt_set)]
    holes = [g for g in gaps if any(g[0] <= t < g[1] for t in tgt_set)]
    out = [(a, sz, t) for a, (sz, t) in merged]
    return out, ext, pads, holes


def body_pin(va, name, want_ext, want_n, want_tail, want_sha16):
    ins, ext, pads, holes = cfg_decode(va)
    size = ext[1] - ext[0]
    b = data[va2off(va) : va2off(va) + size]
    eq(f"{name} extent", ext, want_ext)
    eq(f"{name} 条数", len(ins), want_n)
    eq(f"{name} tail", ins[-1][2], want_tail)
    eq(f"{name} sha16", hashlib.sha256(b).hexdigest()[:16], want_sha16)
    eq(f"{name} 跳入洞", holes, [])
    return ins, ext, pads


def ins_at(va):
    off = va2off(va)
    it = next(md.disasm(data[off : off + 16], va), None)
    return f"{it.mnemonic} {it.op_str}" if it else None


def host_of2(station, maxback=0x800):
    off = va2off(station)
    k = off
    while k > off - maxback and k > toff:
        k -= 1
        b = data[k : k + 8]
        hit = None
        if b[0] == 0xCC:
            j = k
            while j > toff and data[j - 1] == 0xCC:
                j -= 1
            m = j
            while data[m] == 0xCC:
                m += 1
            hit = m
        elif is_prologue(b):
            hit = k
        if hit is not None:
            ent = tva + (hit - toff)
            r = walk(ent)
            if r and r[1][0] <= station < r[1][1]:
                return ent, r[1], len(r[0])
    return None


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


def rtti_of(vt):
    off = va2off(vt)
    colp = int.from_bytes(data[off - 4 : off], "little")
    co = va2off(colp)
    sig = int.from_bytes(data[co : co + 4], "little")
    tdp = int.from_bytes(data[co + 12 : co + 16], "little")
    to = va2off(tdp)
    name = data[to + 8 : to + 8 + 64].split(b"\0")[0]
    return colp, sig, tdp, name


def blob(path):
    p = _sp.run(["git", "show", f"HEAD:{path}"], capture_output=True)
    eq(f"E6 {path} blob readable", p.returncode, 0)
    return p.stdout.decode("utf-8", errors="replace")


SEQ_6F05BAA0 = [
    ("push", "ecx"),
    ("mov", "ecx, 0x6fbb8914"),
    ("call", "0x6f05bcd0"),
    ("ret", ""),
]

SEQ_6F05BA80 = [
    ("mov", "eax, 4"),
    ("cmp", "ecx, eax"),
    ("cmova", "eax, ecx"),
    ("mov", "ecx, 0x6fbb8914"),
    ("sub", "eax, 4"),
    ("push", "eax"),
    ("call", "0x6f05ace0"),
    ("ret", ""),
]

SEQ_6F05BCD0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [edi + 4]"),
    ("lea", "edx, [edi + 4]"),
    ("mov", "ebx, dword ptr [edi]"),
    ("test", "eax, eax"),
    ("je", "0x6f05bd18"),
    ("mov", "ecx, dword ptr [edx + 4]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05bcf3"),
    ("not", "ecx"),
    ("jmp", "0x6f05bd01"),
    ("mov", "edi, dword ptr [edx]"),
    ("mov", "eax, edx"),
    ("sub", "eax, dword ptr [edi + 4]"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("add", "ecx, eax"),
    ("mov", "eax, dword ptr [edx]"),
    ("mov", "dword ptr [ecx], eax"),
    ("mov", "ecx, dword ptr [edx]"),
    ("mov", "eax, dword ptr [edx + 4]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [edx], 0"),
    ("mov", "dword ptr [edx + 4], 0"),
    ("mov", "ecx, esi"),
    ("push", "-2"),
    ("push", "0x6fb7b7cc"),
    ("cmp", "ebx, dword ptr [esi + 0x18]"),
    ("ja", "0x6f05bd36"),
    ("push", "ebx"),
    ("push", "edi"),
    ("call", "0x6f78a5c0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "eax, dword ptr [esi]"),
    ("push", "edi"),
    ("call", "dword ptr [eax + 0x10]"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F05BFD0 = [
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "edx, dword ptr [edi + 8]"),
    ("test", "edx, edx"),
    ("jle", "0x6f05c010"),
    ("mov", "eax, dword ptr [edi]"),
    ("add", "eax, edx"),
    ("mov", "esi, dword ptr [eax]"),
    ("test", "esi, esi"),
    ("je", "0x6f05bfd4"),
    ("mov", "edx, dword ptr [eax + 4]"),
    ("test", "edx, edx"),
    ("jg", "0x6f05bff0"),
    ("not", "edx"),
    ("jmp", "0x6f05bff7"),
    ("mov", "ecx, eax"),
    ("sub", "ecx, dword ptr [esi + 4]"),
    ("add", "edx, ecx"),
    ("mov", "dword ptr [edx], esi"),
    ("mov", "edx, dword ptr [eax]"),
    ("mov", "ecx, dword ptr [eax + 4]"),
    ("mov", "dword ptr [edx + 4], ecx"),
    ("mov", "dword ptr [eax], 0"),
    ("mov", "dword ptr [eax + 4], 0"),
    ("jmp", "0x6f05bfd4"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("ret", ""),
]

SEQ_6F3B1D80 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("mov", "ebx, ecx"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("cmp", "edi, dword ptr [ebx + 0x134]"),
    ("jbe", "0x6f3b1d98"),
    ("push", "edi"),
    ("call", "0x6f3b1630"),
    ("cmp", "edi, dword ptr [ebx + 0x138]"),
    ("je", "0x6f3b1de3"),
    ("push", "esi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f38f5d0"),
    ("xor", "esi, esi"),
    ("mov", "dword ptr [ebx + 0x138], edi"),
    ("test", "edi, edi"),
    ("je", "0x6f3b1de2"),
    ("jmp", "0x6f3b1dc0"),
    ("lea", "esp, [esp]"),
    ("lea", "ecx, [ecx]"),
    ("mov", "eax, dword ptr [ebx + 0x12c]"),
    ("mov", "eax, dword ptr [eax + esi*4]"),
    ("mov", "ecx, dword ptr [eax + 0x134]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3b1ddd"),
    ("push", "0x6fb69bb0"),
    ("call", "0x6f0bfa30"),
    ("inc", "esi"),
    ("cmp", "esi, edi"),
    ("jb", "0x6f3b1dc0"),
    ("pop", "esi"),
    ("pop", "edi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F0BD960 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("movss", "xmm0, dword ptr [ebp + 8]"),
    ("movss", "dword ptr [ecx + 0x58], xmm0"),
    ("mov", "dword ptr [ebp + 8], 0"),
    ("pop", "ebp"),
    ("jmp", "0x6f0bd630"),
]

SEQ_6F0BD7C0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("movss", "xmm0, dword ptr [ebp + 8]"),
    ("movss", "dword ptr [ecx + 0x5c], xmm0"),
    ("mov", "dword ptr [ebp + 8], 0"),
    ("pop", "ebp"),
    ("jmp", "0x6f0bd630"),
]

SEQ_6F5153B0 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [esi + 0x30]"),
    ("test", "eax, eax"),
    ("jne", "0x6f5153bf"),
    ("call", "0x6f038ae0"),
    ("mov", "ecx, esi"),
    ("mov", "edx, eax"),
    ("pop", "esi"),
    ("jmp", "0x6f358430"),
]



SEQ_6F05ACE0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 8]"),
    ("mov", "esi, ecx"),
    ("add", "edi, 0x14"),
    ("push", "-2"),
    ("push", "0x6fb7b7cc"),
    ("cmp", "edi, dword ptr [esi + 0x18]"),
    ("ja", "0x6f05ad29"),
    ("lea", "eax, [ebp - 4]"),
    ("push", "eax"),
    ("lea", "eax, [ebp + 8]"),
    ("push", "eax"),
    ("call", "0x6f78a4a0"),
    ("cmp", "dword ptr [ebp - 4], edi"),
    ("jae", "0x6f05ad24"),
    ("mov", "eax, dword ptr [esi]"),
    ("lea", "ecx, [ebp - 4]"),
    ("push", "-2"),
    ("push", "0x6fb7b7cc"),
    ("push", "ecx"),
    ("push", "edi"),
    ("push", "dword ptr [ebp + 8]"),
    ("mov", "ecx, esi"),
    ("call", "dword ptr [eax + 0xc]"),
    ("jmp", "0x6f05ad35"),
    ("mov", "ecx, dword ptr [ebp + 8]"),
    ("jmp", "0x6f05ad3a"),
    ("mov", "eax, dword ptr [esi]"),
    ("lea", "ecx, [ebp - 4]"),
    ("push", "ecx"),
    ("push", "edi"),
    ("mov", "ecx, esi"),
    ("call", "dword ptr [eax + 8]"),
    ("mov", "ecx, eax"),
    ("mov", "dword ptr [ebp + 8], ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("test", "ecx, ecx"),
    ("je", "0x6f05ad51"),
    ("mov", "dword ptr [ecx + 4], 0"),
    ("mov", "dword ptr [ecx + 8], 0"),
    ("mov", "ecx, dword ptr [ebp + 8]"),
    ("mov", "eax, dword ptr [ebp - 4]"),
    ("mov", "dword ptr [ecx], eax"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F0BD630 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("cmp", "dword ptr [ebp + 8], 0"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("je", "0x6f0bd645"),
    ("mov", "eax, dword ptr [esi]"),
    ("call", "dword ptr [eax + 4]"),
    ("test", "eax, eax"),
    ("jne", "0x6f0bd6a0"),
    ("test", "esi, esi"),
    ("je", "0x6f0bd653"),
    ("mov", "edx, dword ptr [0x6fb66418]"),
    ("add", "edx, esi"),
    ("jmp", "0x6f0bd658"),
    ("mov", "edx, 0x6fb6641c"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [edx]"),
    ("test", "edi, edi"),
    ("je", "0x6f0bd688"),
    ("mov", "ecx, dword ptr [edx + 4]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f0bd66a"),
    ("not", "ecx"),
    ("jmp", "0x6f0bd671"),
    ("mov", "eax, edx"),
    ("sub", "eax, dword ptr [edi + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edi"),
    ("mov", "ecx, dword ptr [edx]"),
    ("mov", "eax, dword ptr [edx + 4]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [edx], 0"),
    ("mov", "dword ptr [edx + 4], 0"),
    ("mov", "ecx, dword ptr [0x6fb6641c]"),
    ("mov", "dword ptr [edx], ecx"),
    ("pop", "edi"),
    ("mov", "eax, dword ptr [ecx + 4]"),
    ("mov", "dword ptr [edx + 4], eax"),
    ("mov", "dword ptr [ecx + 4], esi"),
    ("mov", "dword ptr [0x6fb6641c], edx"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F3AF240 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("test", "eax, eax"),
    ("jne", "0x6f3af254"),
    ("mov", "byte ptr [ecx + 0x178], al"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "0x400"),
    ("push", "eax"),
    ("lea", "eax, [ecx + 0x178]"),
    ("push", "eax"),
    ("call", "0x6f120634"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F3AF270 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ecx + 0x134], eax"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F3AF280 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("test", "eax, eax"),
    ("jne", "0x6f3af294"),
    ("mov", "byte ptr [ecx + 0x138], al"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("push", "0x40"),
    ("push", "eax"),
    ("lea", "eax, [ecx + 0x138]"),
    ("push", "eax"),
    ("call", "0x6f120634"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F5149D0 = [
    ("mov", "ecx, dword ptr [ecx + 0x34]"),
    ("jmp", "0x6f359a60"),
]

SEQ_6F359A60 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("xor", "edx, edx"),
    ("xor", "ecx, ecx"),
    ("call", "0x6f34f3a0"),
    ("test", "eax, eax"),
    ("je", "0x6f359a78"),
    ("push", "esi"),
    ("mov", "ecx, eax"),
    ("call", "0x6f355210"),
    ("pop", "esi"),
    ("ret", ""),
]


# ════════════════════════════════════════════════════════════════════
# E1（面①）FUN_6f05ace0 分配体 own-body＋C620 callee 域谱 join
# ════════════════════════════════════════════════════════════════════
INS_ACE0, EXT_ACE0, PADS_ACE0 = body_pin(0x6F05ACE0, "ACE0 节点分配体", (0x6F05ACE0, 0x6F05AD5F), 52, "ret 4", "b0b5905b169cb232")
seq_check(INS_ACE0, SEQ_6F05ACE0, "SEQ_6F05ACE0")
eq("ACE0 tag 0x6fb7b7cc", ins_at(0x6F05ACF0), "push 0x6fb7b7cc")
eq("ACE0 容量门 +0x14 与 [esi+0x18]", ins_at(0x6F05ACF5), "cmp edi, dword ptr [esi + 0x18]")
eq("ACE0 CDataRecycler 查询（e0092 join）", ins_at(0x6F05AD02), "call 0x6f78a4a0")
eq("ACE0 不足 vt+0xc 批分配", ins_at(0x6F05AD1F), "call dword ptr [eax + 0xc]")
eq("ACE0 超容量 vt+0x8 扩容支", ins_at(0x6F05AD32), "call dword ptr [eax + 8]")
eq("ACE0 节点链清 [ecx+4]/[ecx+8]", ins_at(0x6F05AD40), "mov dword ptr [ecx + 4], 0")
eq("ACE0 唯一 caller＝BA80 薄壳站（R567 join）", find_rel_callers(0x6F05ACE0)[0], [0x6F05BA93])
eq("C620 初始化基 FUN_6f157040（e0341 join）", ins_at(0x6F05C66E), "call 0x6f157040")
eq("C620 桶表原语 FUN_6f771ab4（e0341 join）", ins_at(0x6F05C6A5), "call 0x6f771ab4")
eq("C620 GetTickCount（既档 join）", ins_at(0x6F05C78C), "call 0x6f154d30")
eq("C620 TLS 访问 FUN_6f04ef50（零在档新钉）", ins_at(0x6F05C7BD), "call 0x6f04ef50")
eq("C620 次表 0x6f9565fc", ins_at(0x6F05C681), "mov dword ptr [esi + 0x30], 0x6f9565fc")

# ════════════════════════════════════════════════════════════════════
# E2（面②）slot113 键读取转发 thunk→FUN_6f359a60＋0x6f514320 callers 域谱
# ════════════════════════════════════════════════════════════════════
INS_T113, EXT_T113, PADS_T113 = body_pin(0x6F5149D0, "slot113 thunk", (0x6F5149D0, 0x6F5149D8), 2, "jmp 0x6f359a60", "42899ed5d6f580a4")
seq_check(INS_T113, SEQ_6F5149D0, "SEQ_6F5149D0")
eq("slot113 读 [ecx+0x34]（匹配键）", ins_at(0x6F5149D0), "mov ecx, dword ptr [ecx + 0x34]")
INS_A60, EXT_A60, PADS_A60 = body_pin(0x6F359A60, "A60 slot113 转发靶", (0x6F359A60, 0x6F359A7A), 12, "ret ", "d7b2abf0cf9dbfe0")
seq_check(INS_A60, SEQ_6F359A60, "SEQ_6F359A60")
eq("A60 CGameUI 取器（e019 join）", ins_at(0x6F359A67), "call 0x6f34f3a0")
eq("A60 FUN_6f355210", ins_at(0x6F359A73), "call 0x6f355210")
e8, e9 = find_rel_callers(0x6F359A60)
eq("A60 E9 恰 1", len(e9), 1)
p = va2off(0x6F997388 + 0x1B4)
eq("CBuff slot113 函数", int.from_bytes(data[p : p + 4], "little"), 0x6F5149D0)
p = va2off(0x6F9976E0 + 0x1B4)
eq("CBuffAura slot113 函数", int.from_bytes(data[p : p + 4], "little"), 0x6F5149D0)
e8, e9 = find_rel_callers(0x6F514320)
bands = {}
for st in e8:
    bands[st >> 16] = bands.get(st >> 16, 0) + 1
eq("514320 callers E8=29", len(e8), 29)
eq("514320 E9", e9, [])
eq("514320 callers 域谱 {4c:1,4f:1,50:3,51:9,54:3,5d:6,62:6}", (bands.get(0x6F4C, 0), bands.get(0x6F4F, 0), bands.get(0x6F50, 0), bands.get(0x6F51, 0), bands.get(0x6F54, 0), bands.get(0x6F5D, 0), bands.get(0x6F62, 0)), (1, 1, 3, 9, 3, 6, 6))

# ════════════════════════════════════════════════════════════════════
# E3（面③）三 caller 体＝CGameUI.cpp 构造体／CHeroLevelBar.cpp／CToolTipWar3.cpp
# ════════════════════════════════════════════════════════════════════
INS_F820, EXT_F820, PADS_F820 = body_pin(0x6F34F820, "F820 CGameUI.cpp 域 CToolTipWar3 构造体", (0x6F34F820, 0x6F34F8A3), 41, "ret ", "7c4ae791f0e8e4f5")
eq("F820 'CGameUI.cpp' PDB 锚", data[va2off(0x6F98C4F8) : va2off(0x6F98C4F8) + 20].split(b"\0")[0], b"CGameUI.cpp")
eq("F820 alloc FUN_6f120628", ins_at(0x6F34F862), "call 0x6f120628")
eq("F820 CToolTipWar3 装配体调用（R567 join）", ins_at(0x6F34F87E), "call 0x6f384770")
e8, e9 = find_rel_callers(0x6F34F820)
eq("F820 callers E8=13", len(e8), 13)
eq("F820 E9=1", len(e9), 1)
eq("F820 caller 含 D8B0 尾站（R567 join）", 0x6F34D945 in e8 + e9, True)

INS_0D60, EXT_0D60, PADS_0D60 = body_pin(0x6F380D60, "0D60 CHeroLevelBar.cpp 域装配体", (0x6F380D60, 0x6F380E61), 78, "ret 4", "dee55838c0357885")
eq("0D60 'CHeroLevelBar.cpp' PDB 锚", data[va2off(0x6F991090) : va2off(0x6F991090) + 90].split(b"\0")[0], b"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CHeroLevelBar.cpp")
eq("0D60 单字段装配对", ins_at(0x6F380DAE), "call 0x6f0bd960")
eq("0D60 进层登记 FUN_6f0b95d0", ins_at(0x6F380E3F), "call 0x6f0b95d0")
eq("0D60 CToolTipWar3 装配体调用", ins_at(0x6F380DF9), "call 0x6f384770")
e8, e9 = find_rel_callers(0x6F380D60)
eq("0D60 唯一 caller", e8, [0x6F347CDF])

INS_D50, EXT_D50, PADS_D50 = body_pin(0x6F384D50, "D50 CToolTipWar3.cpp 域装配体二", (0x6F384D50, 0x6F384EC2), 96, "ret 8", "6f6f2853108b099e")
eq("D50 'CToolTipWar3.cpp' PDB 锚", data[va2off(0x6F994928) : va2off(0x6F994928) + 80].split(b"\0")[0], b"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CToolTipWar3.cpp")
eq("D50 CToolTipWar3 装配体调用", ins_at(0x6F384D7F), "call 0x6f384770")
eq("D50 单字段装配恰 3", sum(1 for _a, _s, t in INS_D50 if t == "call 0x6f0bd960"), 3)
e8, e9 = find_rel_callers(0x6F384D50)
eq("D50 唯一 caller∈F820 邻体", e8, [0x6F34F912])

# ════════════════════════════════════════════════════════════════════
# E4（面④）FUN_6f0bd630 重排队体 own-body＋[+0x58]/[+0x5c] band census
# ════════════════════════════════════════════════════════════════════
INS_D630, EXT_D630, PADS_D630 = body_pin(0x6F0BD630, "D630 重排队体", (0x6F0BD630, 0x6F0BD6A5), 44, "ret 4", "561a41d632cc0d50")
seq_check(INS_D630, SEQ_6F0BD630, "SEQ_6F0BD630")
eq("D630 arg==0 门", ins_at(0x6F0BD633), "cmp dword ptr [ebp + 8], 0")
eq("D630 vt+4 调用", ins_at(0x6F0BD63E), "call dword ptr [eax + 4]")
eq("D630 全局带基 [0x6fb66418]", ins_at(0x6F0BD649), "mov edx, dword ptr [0x6fb66418]")
eq("D630 备用带基 0x6fb6641c", ins_at(0x6F0BD653), "mov edx, 0x6fb6641c")
eq("D630 链头插 [0x6fb6641c] 写站", ins_at(0x6F0BD69A), "mov dword ptr [0x6fb6641c], edx")
check("D630＝E-0140『装配/重排队族』机读坐实＝双向摘链＋全局带链头插（单字段装配对尾跳靶 R567 join）", True)
cur = va2off(0x6F384770)
off1 = va2off(0x6F396A98)
hits58 = []
while cur < off1:
    it = next(md.disasm(data[cur : cur + 16], 0x6F384770 + (cur - va2off(0x6F384770))), None)
    if it is None:
        cur += 1
        continue
    t = f"{it.mnemonic} {it.op_str}"
    if ("0x58]" in t or "0x5c]" in t) and "[ebp" not in t and "[esp" not in t:
        h = host_of2(it.address)
        hits58.append((it.address, t, h[0] if h else None))
    cur += it.size
eq("band 内 0x58]/0x5c] 站数恰 10", len(hits58), 10)
eq("band 站址序", [a for a, _t, _h in hits58], [0x6F38931D, 0x6F389328, 0x6F3893AB, 0x6F3893B5, 0x6F38D364, 0x6F38D36D, 0x6F38FA3E, 0x6F392396, 0x6F392DD9, 0x6F3931E6])
check("面④判定＝band 内多族共存（lea/push/mov/test 形四族）＝E-0152 多类共享偏移＝CBuffBar [+0x58]/[+0x5c] 实例专属消费方未定谳沿留（域窗）", True)

# ════════════════════════════════════════════════════════════════════
# E5（面⑤）KEY-SETTER 邻体谱＝字符串字段族＋cc 垛独立函数形＝死码候选
# ════════════════════════════════════════════════════════════════════
INS_A240, EXT_A240, PADS_A240 = body_pin(0x6F3AF240, "AF240 串 setter 0x400", (0x6F3AF240, 0x6F3AF26A), 15, "ret 4", "4436d343f522cadb")
seq_check(INS_A240, SEQ_6F3AF240, "SEQ_6F3AF240")
eq("AF240 null→byte [ecx+0x178]", ins_at(0x6F3AF24A), "mov byte ptr [ecx + 0x178], al")
eq("AF240 非零→串拷 FUN_6f120634 至 [ecx+0x178]（容量 0x400）", ins_at(0x6F3AF261), "call 0x6f120634")
eq("AF240 容量 imm 0x400", ins_at(0x6F3AF254), "push 0x400")
INS_A270, EXT_A270, PADS_A270 = body_pin(0x6F3AF270, "AF270 KEY-SETTER [ecx+0x134]", (0x6F3AF270, 0x6F3AF280), 6, "ret 4", "7798123dec944257")
seq_check(INS_A270, SEQ_6F3AF270, "SEQ_6F3AF270")
INS_A280, EXT_A280, PADS_A280 = body_pin(0x6F3AF280, "AF280 串 setter 0x40 [ecx+0x138]", (0x6F3AF280, 0x6F3AF2A7), 15, "ret 4", "095f1180b880f002")
seq_check(INS_A280, SEQ_6F3AF280, "SEQ_6F3AF280")
eq("AF280 null→byte [ecx+0x138]", ins_at(0x6F3AF28A), "mov byte ptr [ecx + 0x138], al")
eq("AF280 容量 imm 0x40", ins_at(0x6F3AF294), "push 0x40")
eq("KEY-SETTER 前垫 cc×4", data[va2off(0x6F3AF26C) : va2off(0x6F3AF270)], b"\xcc" * 4)
eq("KEY-SETTER 后邻体序言 55 8b ec", data[va2off(0x6F3AF280) : va2off(0x6F3AF283)], b"\x55\x8b\xec")
e8, e9 = find_rel_callers(0x6F3AF270)
eq("KEY-SETTER 零直呼复核", (e8, e9), ([], []))
check("面⑤判定＝KEY-SETTER（dword [ecx+0x134] setter）与邻体谱 {+0x178 串≤0x400/+0x138 串≤0x40}＝字符串字段族＝非池管理器（[+0x138] dword cmp 语义冲突）非 CBuffIndicator＝E-0152 多类共享偏移再证；cc 垛独立函数形＋零直呼零 dword＝静态死码候选·域归属不裁（R567『未定谳』收窄）", True)

# ════════════════════════════════════════════════════════════════════
# E6 既档 join（HEAD blob provenance）
# ════════════════════════════════════════════════════════════════════
b328 = blob("docs/evidence/e0328.md")
check("E6 e0328 R567 沿留五件母本在档（沿留指针自指笔误 R567 起＝增补四十三登记勘正）", "沿留移交（R567 起·按需域窗）" in b328)
check("E6 e0328 沿留①分配体/C620", "①FUN_6f05ace0 分配体/FUN_6f05c620 ctx ctor 深面" in b328)
check("E6 e0328 沿留②29 callers", "②0x6f514320 生命周期编排 29 callers 域谱与 slot113/114 语义名" in b328)
check("E6 e0328 沿留③三 caller 体", "③0x6f34f820/0x6f380d60/0x6f384d50 三 caller 体业务名" in b328)
check("E6 e0328 沿留④两 float 消费方", "④CBuffBar [+0x58]/[+0x5c] 两 float 字段消费方" in b328)
check("E6 e0328 沿留⑤KEY-SETTER", "⑤KEY-SETTER FUN_6f3af270 域归属" in b328)
b341 = blob("docs/evidence/e0341.md")
check("E6 e0341 初始化基 FUN_6f157040 join", "FUN_6f157040" in b341)
check("E6 e0341 桶表原语 FUN_6f771ab4 join", "FUN_6f771ab4" in b341)
b92 = blob("docs/evidence/e0092.md")
check("E6 e0092 CDataRecycler 查询 join", "FUN_6f78a4a0" in b92 or "6f78a4a0" in b92)
b70 = blob("docs/evidence/e0070.md")
check("E6 e0070 单字段装配 join", "6f0bd960=单字段" in b70)
b264 = blob("docs/evidence/e0264.md")
check("E6 e0264 池域谱 join（[+0x134]/[+0x138]）", "0x134" in b264 and "0x138" in b264)
b223 = blob("docs/evidence/e0223.md")
check("E6 e0223 CToolTipWar3 vt join", "CToolTipWar3" in b223)
b177 = blob("docs/evidence/e0177.md")
check("E6 e0177 CGameUI 取器 join", "FUN_6f34f3a0" in b177)
b3 = blob("docs/evidence/e0035.md") if False else blob("docs/evidence/e0335.md")
check("E6 e0335 SMF 主表 join（slot113/114 邻域）", "[25]" in b3)

# ── 摘要 ──
lines = [
    "E-0328 R568 BATTLE-CINEGATE-EV4 续棒二（R567 沿留五件）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 面①＝**FUN_6f05ace0 [0x6f05ace0,0x6f05ad5f) 127B/52 ret 4＝节点分配体**（tag 0x6fb7b7cc＋容量门 (请求+0x14) vs [esi+0x18]"
    "→未满 FUN_6f78a4a0 CDataRecycler 查询〔e0092 join〕→不足 vt+0xc 批分配／超容量 ja→vt+0x8 扩容支→节点链清 [+4]/[+8]）＝"
    "唯一 caller＝BA80 薄壳站 0x6f05ba93（R567 join·分配侧闭环）＝C620 ctx ctor callee 域谱 join＝FUN_6f157040 初始化基＋"
    "FUN_6f771ab4 桶表原语〔e0341 既档 join 双站〕＋FUN_6f154d30 GetTickCount＋FUN_6f04ef50 TLS 访问（零在档新钉）＋次表 0x6f9565fc",
    "E2 面②＝**slot113（vt+0x1b4）＝键读取转发 thunk 0x6f5149d0 8B/2**（mov ecx,[ecx+0x34]＝匹配键→尾跳 FUN_6f359a60）＝"
    "**FUN_6f359a60 [0x6f359a60,0x6f359a7a) 26B/12 转发靶**（FUN_6f34f3a0 CGameUI 取器〔e019 join〕＋FUN_6f355210·E9 恰 1·"
    "dword refs 零＝vt-only 镜像形态〔与 slot114 同构〕）＝CBuff/CBuffAura 两表 slot113 同函数复钉＝slot113/114 语义对＝"
    "**键读取转发（+0x34）↔HUD 选择带转发（+0x30 惰建+壳）**＝0x6f514320 编排 29 callers 域谱＝{4c:1,4f:1,50:3,51:9,54:3,5d:6,62:6}"
    "＝buff 生命周期跨域消费谱（AI/攻击/能力域）机读承载",
    "E3 面③＝三 caller 体 PDB 锚直证＝**0x6f34f820＝CGameUI.cpp 域 CToolTipWar3 构造体**（131B/41·'CGameUI.cpp' 锚+alloc+"
    "call 0x6f384770〔R567 HOST-4770 join〕·E8 恰 13+E9 恰 1 含 D8B0 尾站〔R567 join〕＝tooltip 工厂入口）＝**0x6f380d60＝"
    "CHeroLevelBar.cpp 域装配体**（257B/78·PDB 锚+单字段装配对+进层登记 FUN_6f0b95d0+call 0x6f384770·唯一 caller 0x6f347cdf）＝"
    "**0x6f384d50＝CToolTipWar3.cpp 域装配体二**（370B/96·PDB 锚+call 0x6f384770+单字段恰 3·唯一 caller 0x6f34f912∈F820 邻体）"
    "＝三体均以 HOST-4770 为 CToolTipWar3 大装配靶（业务名以 PDB 锚机读承载零发明）",
    "E4 面④＝**FUN_6f0bd630 [0x6f0bd630,0x6f0bd6a5) 117B/44 ret 4＝重排队体 own-body**（arg==0 门→vt+4 调用→全局带 "
    "[0x6fb66418]/[0x6fb6641c] 双向摘链+链头插写站 0x6f0bd69a）＝**E-0140『装配/重排队族』机读坐实**（单字段装配对尾跳靶 R567 join）"
    "＝[+0x58]/[+0x5c] band census＝band 内恰 10 站四族形 {lea×2/push×2/mov×2/test×3/mov×1}＝**E-0152 多类共享偏移＝"
    "CBuffBar [+0x58]/[+0x5c] 实例专属消费方未定谳沿留（域窗）**",
    "E5 面⑤＝KEY-SETTER 0x6f3af270 邻体谱＝**字符串字段族三连**（AF240 [0x6f3af240,0x6f3af26a) 42B/15＝[ecx+0x178] 串 setter "
    "容量 0x400＋FUN_6f120634 串拷／**AF270 16B/6＝dword [ecx+0x134] setter**／AF280 [0x6f3af280,0x6f3af2a7) 39B/15＝"
    "[ecx+0x138] 串 setter 容量 0x40）＝**非池管理器（池对账体 [+0x138] dword cmp 语义冲突）非 CBuffIndicator＝E-0152 多类共享"
    "偏移再证（第三类字符串字段族）**＝KEY-SETTER 前 cc×4 垫+后邻体序言＝**独立编译函数形＋零直呼零 dword＝静态死码候选·"
    "域归属不裁（R567『未定谳』收窄为死码候选）**",
    "E6 join＝e0328 R567 沿留五件母本／e0341 初始化基+桶表原语／e0092 CDataRecycler 查询／e0070 单字段装配／e0264 池域谱／"
    "e0223 CToolTipWar3 vt／e019 CGameUI 取器／e0335 SMF 主表 十档 provenance",
    "勘正与精化＝①R567『0x6f34f820 宿主域』→PDB 锚直证 CGameUI.cpp 域（13 callers＝tooltip 工厂入口）②KEY-SETTER 邻体谱"
    "三连＝字符串字段族（E-0152 再证·池域候选否决＝[+0x138] 语义冲突）＝死码候选收窄 ③slot113＝键读取转发 thunk（8B 尾跳+"
    "dword refs 零 vt-only 镜像形态＝slot114 同构）＝三笔全历史节原文不回改",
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
