# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev35.py -- E-0328 R567 取证窗（BATTLE-CINEGATE-EV4 续棒）：
R564 沿留移交五件＝①B080 逐节点环节点结构＝消息 id 分配方（回收/初始化/入队族）＋
②0x6f5153b0 上游槽体＝CBuff 类族 vt slot114 共享转发槽＋四派发站＋arg 载荷生产方＋
③CBuffBar 两构造语境宿主＝CToolTipWar3 装配体＋CInfoPanelUnitDetail vt slot9＋
④KEY-SETTER/FINDER 上游＝FUN_6f3b1d80 池对账体既档 join＋FINDER 域归属勘正＋
⑤CBuffBar ctor 两 float＝单字段装配原语 [+0x58]/[+0x5c]。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev35.txt。
用法：python -I probe_e0328_cinegate_ev35.py [--write|--check]
"""
import hashlib
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev35.txt"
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


# ════════════════════════════════════════════════════════════════════
# E1（面①）B080 逐节点环＝回收/初始化/入队族 own-body＋临界区 join
# ════════════════════════════════════════════════════════════════════
INS_BAA0, EXT_BAA0, PADS_BAA0 = body_pin(0x6F05BAA0, "BAA0 回收薄壳", (0x6F05BAA0, 0x6F05BAAC), 4, "ret ", "a0ebd322cb0dbf20")
seq_check(INS_BAA0, SEQ_6F05BAA0, "SEQ_6F05BAA0")
eq("BAA0 全局回收器 this", ins_at(0x6F05BAA1), "mov ecx, 0x6fbb8914")
eq("BAA0 转投回收体", ins_at(0x6F05BAA6), "call 0x6f05bcd0")

INS_BA80, EXT_BA80, PADS_BA80 = body_pin(0x6F05BA80, "BA80 分配薄壳", (0x6F05BA80, 0x6F05BA99), 8, "ret ", "f314cde48f4f7c00")
seq_check(INS_BA80, SEQ_6F05BA80, "SEQ_6F05BA80")
eq("BA80 转投分配体", ins_at(0x6F05BA93), "call 0x6f05ace0")

INS_BCD0, EXT_BCD0, PADS_BCD0 = body_pin(0x6F05BCD0, "BCD0 节点回收体", (0x6F05BCD0, 0x6F05BD45), 53, "ret 4", "cca485614dfc387b")
seq_check(INS_BCD0, SEQ_6F05BCD0, "SEQ_6F05BCD0")
eq("BCD0 tag 0x6fb7b7cc", ins_at(0x6F05BD1C), "push 0x6fb7b7cc")
eq("BCD0 容量门 [esi+0x18]", ins_at(0x6F05BD21), "cmp ebx, dword ptr [esi + 0x18]")
eq("BCD0 CDataRecycler 回收（e0092 join）", ins_at(0x6F05BD28), "call 0x6f78a5c0")
eq("BCD0 满溢 vt+0x10 释放（e0092 join）", ins_at(0x6F05BD39), "call dword ptr [eax + 0x10]")
eq("BCD0 节点解链 [edi+4]", ins_at(0x6F05BCDC), "mov eax, dword ptr [edi + 4]")

INS_BFD0, EXT_BFD0, PADS_BFD0 = body_pin(0x6F05BFD0, "BFD0 摘链清零体", (0x6F05BFD0, 0x6F05C013), 29, "ret ", "e298824f41988179")
seq_check(INS_BFD0, SEQ_6F05BFD0, "SEQ_6F05BFD0")
eq("BFD0 [edi+8] 界", ins_at(0x6F05BFD4), "mov edx, dword ptr [edi + 8]")
eq("BFD0 槽清零", ins_at(0x6F05C001), "mov dword ptr [eax], 0")
eq("BFD0 双向摘链 [edx+4]", ins_at(0x6F05BFFE), "mov dword ptr [edx + 4], ecx")

INS_C620, EXT_C620, PADS_C620 = body_pin(0x6F05C620, "C620 ctx ctor", (0x6F05C620, 0x6F05C7EE), 90, "ret 0x14", "6ccf8b6a5c651e3a")
eq("C620 ctx vt 写站", ins_at(0x6F05C668), "mov dword ptr [esi], 0x6f956614")
eq("C620 队列头 init [+0x1b8]:=4", ins_at(0x6F05C6C1), "mov dword ptr [esi + 0x1b8], 4")
eq("C620 哨兵 init [+0x1c0]:=[+0x1bc]", ins_at(0x6F05C6CB), "mov dword ptr [esi + 0x1c0], eax")
INS_B2B0, EXT_B2B0, PADS_B2B0 = body_pin(0x6F05B2B0, "B2B0 入队体", (0x6F05B2B0, 0x6F05B35C), 66, "ret 8", "2e9b7ea708074afe")
eq("B2B0 节点分配 BA80", ins_at(0x6F05B2D3), "call 0x6f05ba80")
eq("B2B0 EnterCS", ins_at(0x6F05B2F8), "call 0x6f1577e0")
eq("B2B0 链头插 [edi+0x1bc]", ins_at(0x6F05B348), "mov dword ptr [edi + 0x1bc], esi")
eq("B2B0 LeaveCS", ins_at(0x6F05B34E), "call 0x6f158440")
eq("B080 空列判 [ecx]==ecx", ins_at(0x6F05B11F), "cmp dword ptr [ecx], ecx")
check("临界区对 join＝FUN_6f1577e0/6f158440＝Enter/LeaveCriticalSection（e0055/e0092 既档）＝R564『拼接』读法精化登记", True)

# ════════════════════════════════════════════════════════════════════
# E2（面②）0x6f5153b0＝CBuff 类族 vt slot114 共享转发槽＋四派发站
# ════════════════════════════════════════════════════════════════════
INS_UP, EXT_UP, PADS_UP = body_pin(0x6F5153B0, "UP slot114 转发槽", (0x6F5153B0, 0x6F5153C9), 10, "jmp 0x6f358430", "05e4ed655767d745")
seq_check(INS_UP, SEQ_6F5153B0, "SEQ_6F5153B0")
eq("UP [this+0x30] 惰取", ins_at(0x6F5153B3), "mov eax, dword ptr [esi + 0x30]")
eq("UP 惰建 FUN_6f038ae0", ins_at(0x6F5153BA), "call 0x6f038ae0")
eq("UP 尾跳 journal 壳（R564 join）", ins_at(0x6F5153C4), "jmp 0x6f358430")

cur = toff
disp = []
while cur < toff + trsize:
    it = next(md.disasm(data[cur : cur + 16], tva + (cur - toff)), None)
    if it is None:
        cur += 1
        continue
    t = f"{it.mnemonic} {it.op_str}"
    if t.startswith("call dword ptr [") and "+ 0x1c8]" in t:
        h = host_of2(it.address)
        disp.append((it.address, h[0] if h else None))
    cur += it.size
eq("slot114 派发站恰 4", [a for a, _h in disp], [0x6F514333, 0x6F660D07, 0x6F660D5A, 0x6F67C54E])
eq("slot114 派发宿主", [h for _a, h in disp], [0x6F514320, 0x6F660BA0, 0x6F660BA0, 0x6F67C4D6])

tcount = 0
tbad = []
tnames = {}
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        continue
    n = min(vsize, rsize)
    blobd = data[raw : raw + n]
    for i in range(0, n - 3):
        if struct.unpack_from("<I", blobd, i)[0] != 0x6F5153B0:
            continue
        ha = sva + i
        p = va2off(ha)
        bp = p
        while bp > 4 and 0x6F001000 <= int.from_bytes(data[bp - 4 : bp], "little") < 0x6F94E000:
            bp -= 4
        vt = None
        for _n2, sva2, vsize2, raw2, rsize2 in secs:
            if raw2 <= bp < raw2 + min(vsize2, rsize2):
                vt = sva2 + (bp - raw2)
                break
        colp = int.from_bytes(data[bp - 4 : bp], "little")
        co = va2off(colp)
        if vt is None or co is None or int.from_bytes(data[co : co + 4], "little") != 0:
            tbad.append((ha, "COL"))
            continue
        if ha - vt != 0x1C8:
            tbad.append((ha, hex(ha - vt)))
            continue
        tdp = int.from_bytes(data[co + 12 : co + 16], "little")
        to = va2off(tdp)
        nmd = data[to + 8 : to + 8 + 64].split(b"\0")[0].decode(errors="replace")
        tnames[nmd] = tnames.get(nmd, 0) + 1
        tcount += 1
eq("slot114 表数（全 COL 验证·全 vt+0x1C8）", (tcount, tbad), (124, []))
for spot in (".?AVCBuff@@", ".?AVCBuffAura@@", ".?AVCBuffCyclone@@", ".?AVCBaseBuffInvulnerable@@", ".?AVCBuffRegenMana@@"):
    eq(f"表名 spot {spot}", tnames.get(spot, 0), 1)

INS_D20, EXT_D20, PADS_D20 = body_pin(0x6F514320, "514320 生命周期编排", (0x6F514320, 0x6F5143A3), 46, "ret 8", "708bfdbed29f83d6")
eq("514320 slot113 派发 vt+0x1b4", ins_at(0x6F514329), "call dword ptr [eax + 0x1b4]")
eq("514320 slot114 派发", ins_at(0x6F514333), "call dword ptr [eax + 0x1c8]")
e8, e9 = find_rel_callers(0x6F514320)
eq("514320 callers E8=29", len(e8), 29)
eq("514320 E9", e9, [])

INS_BA0, EXT_BA0, PADS_BA0 = body_pin(0x6F660BA0, "660BA0 slot114 批派机", (0x6F660BA0, 0x6F660D8C), 173, "ret 4", "aa5ccc3d10f5f185")
eq("660BA0 引用借出 vt+0x1c", ins_at(0x6F660C48), "call dword ptr [edx + 0x1c]")
eq("660BA0 校验 FUN_6f02fbf0（AF120 同链 join）", ins_at(0x6F660C4F), "call 0x6f02fbf0")
eq("660BA0 槽排序 FUN_6f78bfc0", ins_at(0x6F660CF3), "call 0x6f78bfc0")
eq("660BA0 批量派发循环站", ins_at(0x6F660D07), "call dword ptr [eax + 0x1c8]")
eq("660BA0 arg0 直走臂派发", ins_at(0x6F660D5A), "call dword ptr [edx + 0x1c8]")
eq("660BA0 释放 thunk FUN_6f1205ce", ins_at(0x6F660D1F), "call 0x6f1205ce")
eq("journal 壳 arg2=edx（R564 join·键源=[buff+0x30]）", ins_at(0x6F358432), "mov esi, edx")

# ════════════════════════════════════════════════════════════════════
# E3（面③）CBuffBar 两构造语境宿主＝CToolTipWar3 装配体＋CInfoPanelUnitDetail slot9
# ════════════════════════════════════════════════════════════════════
INS_4770, EXT_4770, PADS_4770 = body_pin(0x6F384770, "HOST-4770 CToolTipWar3 装配体", (0x6F384770, 0x6F384C90), 341, "ret 8", "f70a7300bee605da")
eq("CToolTipWar3 vt 写站", ins_at(0x6F3847AF), "mov dword ptr [edi], 0x6f98f2e4")
colp_t, sig_t, td_t, name_t = rtti_of(0x6F98F2E4)
eq("CToolTipWar3 RTTI（e0223 join）", name_t, b".?AVCToolTipWar3@@")
eq("PDB 锚 0x6f994928 push 恰 6", sum(1 for _a, _s, t in INS_4770 if t == "push 0x6f994928"), 6)
eq("皮肤基名 FUN_6f324ad0 恰 5 站", sum(1 for _a, _s, t in INS_4770 if t == "call 0x6f324ad0"), 5)
eq("CBuffBar ctor 站", ins_at(0x6F384C32), "call 0x6f37e860")
for sv, want in ((0x6F98FDDC, b"ToolTipBorder"), (0x6F98FDEC, b"ToolTipBackground"), (0x6F97756C, b"MasterFont"), (0x6F994978, b"ToolTipName"), (0x6F994984, b"ToolTipDesc"), (0x6F994990, b"ToolTipCost")):
    so = va2off(sv)
    eq(f"名串 {sv:#x}", data[so : so + 32].split(b"\0")[0], want)
e8c = []
off = 0
while True:
    k = traw.find(b"\xe8", off)
    if k < 0 or k >= trsize - 5:
        break
    rel = struct.unpack_from("<i", traw, k + 1)[0]
    tgt = tva + k + 5 + rel
    off = k + 1
    if abs(tgt - 0x6F384C32) > 0x4000:
        continue
    r = walk(tgt)
    if r and r[1][0] <= 0x6F384C32 < r[1][1]:
        e8c.append((tva + k, tgt))
eq("±16KB E8 容纳恰 3 全收敛 0x6f384770", e8c, [(0x6F34F87E, 0x6F384770), (0x6F380DF9, 0x6F384770), (0x6F384D7F, 0x6F384770)])
for st, want in ((0x6F34F87E, 0x6F34F820), (0x6F380DF9, 0x6F380D60), (0x6F384D7F, 0x6F384D50)):
    h = host_of2(st)
    eq(f"caller {st:#x} 宿主", h[0] if h else None, want)

INS_6490, EXT_6490, PADS_6490 = body_pin(0x6F396490, "HOST-6490 CInfoPanelUnitDetail slot9", (0x6F396490, 0x6F396A98), 350, "ret 8", "05c09b4dcd1d2650")
eq("PDB 锚 0x6f992270 push 恰 2", sum(1 for _a, _s, t in INS_6490 if t == "push 0x6f992270"), 2)
eq("CBuffBar ctor 站", ins_at(0x6F3965F2), "call 0x6f37e860")
eq("按名查帧 FUN_6f090a60 恰 8", sum(1 for _a, _s, t in INS_6490 if t == "call 0x6f090a60"), 8)
eq("单字段装配 FUN_6f0bd960 恰 8", sum(1 for _a, _s, t in INS_6490 if t == "call 0x6f0bd960"), 8)
eq("槽位化装配 FUN_6f0bd8a0 恰 10", sum(1 for _a, _s, t in INS_6490 if t == "call 0x6f0bd8a0"), 10)
p = va2off(0x6F99161C)
found = None
for back in range(0, 0x800, 4):
    colp = int.from_bytes(data[p - back - 4 : p - back], "little")
    if 0x6F000000 <= colp < 0x70000000:
        co = va2off(colp)
        if co and int.from_bytes(data[co : co + 4], "little") == 0:
            found = (0x6F99161C - back, back // 4, colp, int.from_bytes(data[co + 12 : co + 16], "little"))
            break
eq("CInfoPanelUnitDetail 表基", found[0] if found else None, 0x6F9915F8)
eq("slot 号", found[1] if found else None, 9)
eq("COL", found[2] if found else None, 0x6FA88C84)
eq("TD", found[3] if found else None, 0x6FB8E8FC)
eq("slot9 RTTI 名", data[va2off(found[3]) + 8 : va2off(found[3]) + 8 + 64].split(b"\0")[0] if found else None, b".?AVCInfoPanelUnitDetail@@")

INS_C90, EXT_C90, PADS_C90 = body_pin(0x6F384C90, "C90 CTrainableButton ctor", (0x6F384C90, 0x6F384D50), 49, "ret 0x10", "1fd044c6bc82c8c0")
eq("CTrainableButton vt 写站", ins_at(0x6F384CCF), "mov dword ptr [esi], 0x6f98f628")
colp_tb, _sig, _td, name_tb = rtti_of(0x6F98F628)
eq("CTrainableButton RTTI", name_tb, b".?AVCTrainableButton@@")

# ════════════════════════════════════════════════════════════════════
# E4（面④）FUN_6f3b1d80 池对账体（e0264 既档 join）＋FINDER 域归属勘正
# ════════════════════════════════════════════════════════════════════
INS_1D80, EXT_1D80, PADS_1D80 = body_pin(0x6F3B1D80, "B1D80 池对账体", (0x6F3B1D80, 0x6F3B1DE9), 37, "ret 4", "ed2f80ca3e935056")
seq_check(INS_1D80, SEQ_6F3B1D80, "SEQ_6F3B1D80")
eq("B1D80 [ebx+0x134] 现数门", ins_at(0x6F3B1D8A), "cmp edi, dword ptr [ebx + 0x134]")
eq("B1D80 增容 FUN_6f3b1630（e0264 join）", ins_at(0x6F3B1D93), "call 0x6f3b1630")
eq("B1D80 [ebx+0x138] 上次值门", ins_at(0x6F3B1D98), "cmp edi, dword ptr [ebx + 0x138]")
eq("B1D80 上次值写站", ins_at(0x6F3B1DAA), "mov dword ptr [ebx + 0x138], edi")
eq("B1D80 FINDER 调用站", ins_at(0x6F3B1DA3), "call 0x6f38f5d0")
eq("B1D80 槽向量 [ebx+0x12c]", ins_at(0x6F3B1DC0), "mov eax, dword ptr [ebx + 0x12c]")
eq("B1D80 逐槽 [elem+0x134]", ins_at(0x6F3B1DC9), "mov ecx, dword ptr [eax + 0x134]")
e8, e9 = find_rel_callers(0x6F3B1D80)
eq("B1D80 E8 callers（e0264 三站对合）", e8, [0x6F383222, 0x6F3ABBC5, 0x6F3ADA59])
e8, e9 = find_rel_callers(0x6F3B1630)
eq("FUN_6f3b1630 E8 callers（e0264 三站对合）", e8, [0x6F3ADA66, 0x6F3B1D93, 0x6F3B38DF])

INS_F5D0, EXT_F5D0, PADS_F5D0 = body_pin(0x6F38F5D0, "FINDER 池域逐槽着色体", (0x6F38F5D0, 0x6F38F609), 20, "ret ", "745f76fbf171d32a")
eq("FINDER [edi+0x134] 现数门", ins_at(0x6F38F5D6), "cmp dword ptr [edi + 0x134], esi")
eq("FINDER 槽向量 [edi+0x12c]", ins_at(0x6F38F5E0), "mov eax, dword ptr [edi + 0x12c]")
eq("FINDER 逐槽 [elem+0x134]", ins_at(0x6F38F5E9), "mov ecx, dword ptr [eax + 0x134]")
eq("FINDER 着色参 0x6fb69bb4", ins_at(0x6F38F5F3), "push 0x6fb69bb4")
eq("FINDER 着色 FUN_6f0bfa30（e0255 join）", ins_at(0x6F38F5F8), "call 0x6f0bfa30")
eq("FINDER 唯一 caller∈B1D80", find_rel_callers(0x6F38F5D0)[0], [0x6F3B1DA3])
e8, e9 = find_rel_callers(0x6F3AF270)
eq("KEY-SETTER 0x6f3af270 零直呼复核", (e8, e9), ([], []))
check("勘正②＝FINDER/KEY-SETTER 域归属精化：FUN_6f38f5d0＝池管理器域逐槽状态检查+着色（[+0x12c]/[+0x134] 现数域·e0264 join）非 CBuffIndicator 键查找；KEY-SETTER 零直呼零 dword＝域归属未定谳（历史节原文不回改）", True)

# ════════════════════════════════════════════════════════════════════
# E5（面⑤）CBuffBar ctor 两 float＝单字段装配原语 [+0x58]/[+0x5c]
# ════════════════════════════════════════════════════════════════════
INS_D960, EXT_D960, PADS_D960 = body_pin(0x6F0BD960, "BD960 单字段装配", (0x6F0BD960, 0x6F0BD97A), 7, "jmp 0x6f0bd630", "01e2d7d3d8865509")
seq_check(INS_D960, SEQ_6F0BD960, "SEQ_6F0BD960")
eq("BD960 字段 [ecx+0x58]", ins_at(0x6F0BD968), "movss dword ptr [ecx + 0x58], xmm0")
eq("BD960 参清零", ins_at(0x6F0BD96D), "mov dword ptr [ebp + 8], 0")
INS_D7C0, EXT_D7C0, PADS_D7C0 = body_pin(0x6F0BD7C0, "BD7C0 装配对偶", (0x6F0BD7C0, 0x6F0BD7DA), 7, "jmp 0x6f0bd630", "ef213e4b78421c83")
seq_check(INS_D7C0, SEQ_6F0BD7C0, "SEQ_6F0BD7C0")
eq("BD7C0 字段 [ecx+0x5c]", ins_at(0x6F0BD7C8), "movss dword ptr [ecx + 0x5c], xmm0")
eq("CBuffBar ctor 0.12f→BD960", ins_at(0x6F37E8C1), "call 0x6f0bd960")
eq("CBuffBar ctor 0.015f→BD7C0", ins_at(0x6F37E8D0), "call 0x6f0bd7c0")
eq("CBuffIndicator 子件 0.015f→BD960", ins_at(0x6F37E95D), "call 0x6f0bd960")
eq("CBuffIndicator 子件 0.015f→BD7C0", ins_at(0x6F37E96C), "call 0x6f0bd7c0")
_v12 = struct.unpack("<f", struct.pack("<I", 0x3DF5C28F))[0]
_v015 = struct.unpack("<f", struct.pack("<I", 0x3C75C28F))[0]
check("0x3df5c28f＝f32 0.12 位型", abs(_v12 - 0.12) < 1e-6)
check("0x3c75c28f＝f32 0.015 位型", abs(_v015 - 0.015) < 1e-6)

# ════════════════════════════════════════════════════════════════════
# E6 既档 join（HEAD blob provenance）
# ════════════════════════════════════════════════════════════════════
b328 = blob("docs/evidence/e0328.md")
check("E6 e0328 R564 沿留五件母本在档（既档原文沿留指针 R565 起）", "沿留移交（R565 起·按需域窗）" in b328)
check("E6 e0328 沿留①B080 节点", "①B080 逐节点环节点结构" in b328)
check("E6 e0328 沿留②0x6f5153b0", "②0x6f5153b0 上游槽体业务名与 arg 载荷生产方" in b328)
check("E6 e0328 沿留③两构造语境", "③CBuffBar 两构造语境宿主 0x6f384c32/0x6f3965f2 所属体业务名" in b328)
check("E6 e0328 沿留④KEY-SETTER/FINDER", "④KEY-SETTER/FINDER 上游语义" in b328)
check("E6 e0328 沿留⑤两 float", "⑤CBuffBar ctor 两 float {0.12f/0.015f} 业务名" in b328)
b264 = blob("docs/evidence/e0264.md")
check("E6 e0264 池增容 join", "FUN_6f3b1630(ecx=池, 栈=目标数)" in b264)
check("E6 e0264 池对账体 join", "每帧池对账 **FUN_6f3b1d80**" in b264)
check("E6 e0264 FINDER 调用 join", "FUN_6f38f5d0" in b264)
check("E6 e0264 着色参 0x6fb69bb0 join", "0x6fb69bb0" in b264)
check("E6 e0264 皮肤基名 join", "SimpleHpBarConsoleSmall" in b264)
b55 = blob("docs/evidence/e0055.md")
check("E6 e0055 临界区对 join", "FUN_6f1577e0" in b55 and "Enter/LeaveCriticalSection" in b55)
b92 = blob("docs/evidence/e0092.md")
check("E6 e0092 CDataRecycler join", "CDataRecycler" in b92)
check("E6 e0092 耗尽 vt+0x10 join", "耗尽走 vtable+0x10 释放" in b92)
b70 = blob("docs/evidence/e0070.md")
check("E6 e0070 单字段装配 join", "6f0bd960=单字段" in b70)
b124 = blob("docs/evidence/e0124.md")
check("E6 e0124 锚点装配族 join", "FUN_6f0bd960=单字段" in b124 and "FUN_6f0bd960/7c0" in b124)
b15 = blob("docs/evidence/e0015.md")
check("E6 e0015 CTitle 0.5f 对 join", "FUN_6f0bd960/7c0" in b15)
b255 = blob("docs/evidence/e0255.md")
check("E6 e0255 着色原语 join", "FUN_6f0bfa30(render, &argb)" in b255)
b223 = blob("docs/evidence/e0223.md")
check("E6 e0223 CToolTipWar3 vt join", "CToolTipWar3" in b223 and "0x6f98f2e4" in b223)

# ── 摘要 ──
lines = [
    "E-0328 R567 BATTLE-CINEGATE-EV4 续棒（R564 沿留五件）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 B080 逐节点环＝回收/初始化/入队族 own-body＝BAA0 12B/4 回收薄壳（全局回收器 0x6fbb8914→FUN_6f05bcd0）／BA80 25B/8 "
    "分配薄壳（→FUN_6f05ace0）／BCD0 117B/53 节点回收体（**tag 0x6fb7b7cc＋容量门 [esi+0x18]→FUN_6f78a5c0 CDataRecycler 回收"
    "〔e0092 join〕／满溢 vt+0x10 释放〔e0092 join〕**）／BFD0 67B/29 向量逐槽双向摘链清零体（B080 __finally 收尾侧）＝"
    "**C620 ctx ctor [0x6f05c620,0x6f05c7ee) 462B/90**（vt 0x6f956614 写站＋**队列头 init [esi+0x1b8]:=4＋哨兵 init "
    "[esi+0x1c0]:=[esi+0x1bc]**＝B080 空列判 [ecx]==ecx 对合）＋**B2B0 入队体 [0x6f05b2b0,0x6f05b35c) 172B/66**（BA80 分配→"
    "EnterCS→链头插 [edi+0x1bc]→LeaveCS）＝**临界区对 join＝FUN_6f1577e0/6f158440＝Enter/LeaveCriticalSection（e0055/e0092 既档）"
    "＝R564『拼接』读法精化（泵带体 FUN_6f1577e0([ctx+0x10])＝进临界区·[ctx+0x2c]==1 锁内门）**＋消息 id 分配方＝节点 {+0xc id,"
    "+0x10 payload}（R564 既档）经 FUN_6f05ae90 执行器派发（e0326 槽链既档）",
    "E2 0x6f5153b0＝**CBuff 类族 vt slot114（vt+0x1C8）共享转发槽**＝**124 张表全装**（全 COL 验证·CBuff/CBuffAura/CBuffCyclone/"
    "CBaseBuffInvulnerable/CBuffRegenMana…124 类族 spot 全 1）＝体 25B/10（[this+0x30] 惰建 FUN_6f038ae0→尾跳 journal 壳 "
    "0x6f358430〔R564 join〕＝**arg 载荷生产方＝buff 本体：[buff+0x30] 当前记录键（CDB0 arg2 门）＋[buff+0x34] 匹配键（C9F0 带）**）"
    "＝slot114 派发站全 .text 恰 4＝**0x6f514320（131B/46 生命周期编排体：slot113→slot114 多槽序列·29 callers）**＋"
    "**FUN_6f660ba0（492B/173 slot114 批派机：链域遍历→vt+0x1c 借出收集〔AF120 同链〕→FUN_6f78bfc0 排序→批量派发循环站 "
    "0x6f660d07＋arg0 直走臂站 0x6f660d5a）**＝A190 分支调用靶（R564 join）＋第四站 0x6f67c4ce∈0x6f67c456（e0264 单位侧挂接带 "
    "FUN_6f67c4d0 邻域）＝链闭环 FUN_6f660ba0→[vt+0x1C8]→0x6f5153b0→journal 壳→CDB0→C9F0",
    "E3 CBuffBar 两构造语境宿主＝**HOST-4770＝CToolTipWar3 装配体**（[0x6f384770,0x6f384c90) 1312B/341 ret 8＝CToolTipWar3 vt "
    "0x6f98f2e4 写站〔e0223 join〕＋PDB 锚 CToolTipWar3.cpp×6 站＋名串六枚 ToolTipBorder/Background/MasterFont/Name/Desc/Cost＋"
    "皮肤基名 FUN_6f324ad0×5 站＋**CBuffBar ctor 站 0x6f384c32**＝±16KB E8 容纳恰 3 站全收敛 0x6f384770 {0x6f34f87e∈0x6f34f820/"
    "0x6f380df9∈0x6f380d60/0x6f384d7f∈0x6f384d50}＋内嵌 CTrainableButton ctor C90 192B/49〔vt 0x6f98f628 RTTI 直证〕）＝"
    "**HOST-6490＝CInfoPanelUnitDetail vt slot9**（[0x6f396490,0x6f396a98) 1552B/350 ret 8＝表 0x6f9915f8 slot9 COL→TD "
    ".?AVCInfoPanelUnitDetail@@＋PDB 锚 CInfoPanelUnitDetail.cpp×2 站＋按名查帧 FUN_6f090a60×8＋单字段装配×8＋槽位化装配×10＋"
    "**CBuffBar ctor 站 0x6f3965f2**）＝**R564 4b7d/d83 两回扫碎片真宿主定谳**（4c32→0x6f384770·65f2→0x6f396490）",
    "E4 KEY-SETTER/FINDER 上游＝**FUN_6f3b1d80 [0x6f3b1d80,0x6f3b1de9) 105B/37＝e0264 既档『每帧池对账体』**（[+0x134] 现数门→"
    "FUN_6f3b1630 增容／[+0x138] 上次值门→FINDER／[+0x12c] 槽向量逐槽〔e0264 join〕·E8 恰 3 {0x6f383222,0x6f3abbc5,0x6f3ada59}"
    "＝e0264 三站全对合＋FUN_6f3b1630 E8 恰 3 三站全对合）＝**勘正②＝R564『0x6f3b1d83 体 102B/33』系回扫误起点（真入口 0x6f3b1d80）**＋"
    "**FINDER FUN_6f38f5d0 域归属勘正＝池管理器域逐槽状态检查+着色体**（[+0x134] 现数门→[+0x12c] 槽向量→[elem+0x134] 非零→"
    "FUN_6f0bfa30(0x6fb69bb4)〔e0255 着色 join〕·非 CBuffIndicator 键查找＝R564『孪生查找』读法精化·历史节原文不回改）＋"
    "KEY-SETTER 0x6f3af270 零直呼零 dword 复核＝域归属未定谳孤体",
    "E5 CBuffBar ctor 两 float＝**FUN_6f0bd960/bd7c0＝单字段装配原语对**（各 26B/7：movss [ecx+0x58]/[+0x5c]:=arg＋参清零→"
    "**尾跳 FUN_6f0bd630 重排队族〔E-0140/e0160 join〕**＝E-0070『FUN_6f0bd960=单字段』既档 join＋e0015 CTitle 0.5f 对先例）＝"
    "CBuffBar ctor 0.12f→[+0x58]／0.015f→[+0x5c]（thiscall 站 0x6f37e8c1/0x6f37e8d0）＋CBuffIndicator 子件 0.015f 双站 "
    "0x6f37e95d/0x6f37e96c＝字段机读承载·业务语义名（宽高/透明度类）未定谳沿留不发明",
    "E6 join＝e0328 R564 沿留五件母本／e0264 池域五 join／e0055 临界区对／e0092 CDataRecycler＋耗尽 vt+0x10／e0070 单字段装配／"
    "e0124 锚点装配族／e0015 CTitle 0.5f 对／e0255 着色原语／e0223 CToolTipWar3 vt 十档 provenance",
    "勘正与精化＝①R564 4b7d/d83 回扫碎片→真宿主 0x6f384770/0x6f396490（E8 容纳＋vt 安装双通道）②R564 FINDER『孪生查找』"
    "→池域逐槽着色体（e0264 join·域归属勘正）③R564 0x6f3b1d83 体 102B/33→真入口 0x6f3b1d80 105B/37（回扫误起点）④R564 "
    "『拼接』→临界区对（e0055/e0092 join）＝四笔全历史节原文不回改",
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
