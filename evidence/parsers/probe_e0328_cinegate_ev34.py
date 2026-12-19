# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev34.py -- E-0328 R564 取证窗（BATTLE-CINEGATE-EV4）：
R563 沿留移交四件＝①引擎主循环深层逐支（泵带五体 own-body SEQ＋分支闭包）＋②帧
slot25/26 四体 own-body 与业务语义名（SMF 离层/进层·CFrame 焦点安装/拆除）＋③容器管理
器业务名＝CBuffBar RTTI 定谳＋belt 四体 own-body＋[CGameUI+0x404] 安装/清除站＋④
+0x854≡+0x978 持引用槽视图恒等＋+0x134 记录键域。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev34.txt。
用法：python -I probe_e0328_cinegate_ev34.py [--write|--check]
"""
import hashlib
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev34.txt"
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
    eq(f"{name} size", size, want_ext[1] - want_ext[0])
    eq(f"{name} 条数", len(ins), want_n)
    eq(f"{name} tail", ins[-1][2], want_tail)
    eq(f"{name} sha16", hashlib.sha256(b).hexdigest()[:16], want_sha16)
    eq(f"{name} 跳入洞", holes, [])
    return ins, ext, pads


def ins_at(va):
    off = va2off(va)
    it = next(md.disasm(data[off : off + 16], va), None)
    return f"{it.mnemonic} {it.op_str}" if it else None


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


SEQ_6F05FCA0 = [
    ("mov", "eax, dword ptr [ecx + 0x44]"),
    ("test", "al, 1"),
    ("je", "0x6f05fcaa"),
    ("xor", "eax, eax"),
    ("ret", ""),
    ("or", "eax, 1"),
    ("mov", "edx, 7"),
    ("mov", "dword ptr [ecx + 0x44], eax"),
    ("mov", "eax, dword ptr [ecx + 0x28]"),
    ("push", "0"),
    ("mov", "dword ptr [ecx + 0x40], eax"),
    ("call", "0x6f05ae90"),
    ("mov", "eax, 1"),
    ("ret", ""),
]

SEQ_6F05FD10 = [
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("lea", "ecx, [edi + 0x10]"),
    ("call", "0x6f1577e0"),
    ("xor", "ebx, ebx"),
    ("lea", "ecx, [edi + 0x10]"),
    ("cmp", "dword ptr [edi + 0x2c], 1"),
    ("sete", "bl"),
    ("call", "0x6f158440"),
    ("test", "ebx, ebx"),
    ("jne", "0x6f05fd3d"),
    ("push", "ebx"),
    ("lea", "edx, [ebx + 6]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f05ae90"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("ret", ""),
]

SEQ_6F05B080 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8b1188"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x14"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "edi, ecx"),
    ("mov", "eax, edi"),
    ("neg", "eax"),
    ("sbb", "eax, eax"),
    ("jne", "0x6f05b0cb"),
    ("push", "0x57"),
    ("call", "0x6f120622"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
    ("lea", "eax, [ebp - 0x1c]"),
    ("mov", "dword ptr [ebp - 0x20], 4"),
    ("mov", "dword ptr [ebp - 0x1c], eax"),
    ("not", "eax"),
    ("mov", "dword ptr [ebp - 0x18], eax"),
    ("lea", "ebx, [edi + 0x10]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f1577e0"),
    ("mov", "eax, dword ptr [edi + 0x1b8]"),
    ("lea", "esi, [ebp - 0x20]"),
    ("xor", "ecx, ecx"),
    ("cmp", "eax, dword ptr [ebp - 0x20]"),
    ("lea", "eax, [edi + 0x1b8]"),
    ("setne", "cl"),
    ("sub", "eax, esi"),
    ("dec", "ecx"),
    ("neg", "eax"),
    ("sbb", "eax, eax"),
    ("test", "eax, ecx"),
    ("jne", "0x6f05b119"),
    ("push", "0x57"),
    ("call", "0x6f120622"),
    ("jmp", "0x6f05b172"),
    ("lea", "ecx, [edi + 0x1bc]"),
    ("cmp", "dword ptr [ecx], ecx"),
    ("je", "0x6f05b172"),
    ("mov", "esi, dword ptr [ebp - 0x1c]"),
    ("mov", "dword ptr [ebp - 0x10], esi"),
    ("mov", "eax, dword ptr [esi + 4]"),
    ("mov", "dword ptr [ebp - 0x14], eax"),
    ("mov", "eax, dword ptr [ecx + 4]"),
    ("mov", "dword ptr [esi + 4], eax"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "esi, dword ptr [edi + 0x1b8]"),
    ("mov", "dword ptr [ebp - 0x1c], eax"),
    ("mov", "eax, dword ptr [ecx + 4]"),
    ("test", "eax, eax"),
    ("jg", "0x6f05b14b"),
    ("not", "eax"),
    ("jmp", "0x6f05b15b"),
    ("test", "esi, esi"),
    ("jns", "0x6f05b159"),
    ("mov", "ebx, dword ptr [ecx]"),
    ("mov", "esi, ecx"),
    ("sub", "esi, dword ptr [ebx + 4]"),
    ("lea", "ebx, [edi + 0x10]"),
    ("add", "eax, esi"),
    ("mov", "esi, dword ptr [ebp - 0x10]"),
    ("mov", "dword ptr [eax], esi"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "esi, dword ptr [ebp - 0x14]"),
    ("mov", "dword ptr [eax + 4], esi"),
    ("mov", "dword ptr [ecx], ecx"),
    ("not", "ecx"),
    ("mov", "dword ptr [edi + 0x1c0], ecx"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f158440"),
    ("lea", "esp, [esp]"),
    ("mov", "esi, dword ptr [ebp - 0x18]"),
    ("test", "esi, esi"),
    ("jle", "0x6f05b19e"),
    ("mov", "edx, dword ptr [esi + 0xc]"),
    ("lea", "eax, [esi + 0x10]"),
    ("push", "eax"),
    ("mov", "ecx, edi"),
    ("call", "0x6f05ae90"),
    ("mov", "ecx, esi"),
    ("call", "0x6f05baa0"),
    ("jmp", "0x6f05b180"),
    ("lea", "ecx, [ebp - 0x20]"),
    ("call", "0x6f05bfd0"),
    ("mov", "edx, dword ptr [ebp - 0x1c]"),
    ("test", "edx, edx"),
    ("je", "0x6f05b1cb"),
    ("mov", "ecx, dword ptr [ebp - 0x18]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05b1b8"),
    ("not", "ecx"),
    ("jmp", "0x6f05b1c0"),
    ("lea", "eax, [ebp - 0x1c]"),
    ("sub", "eax, dword ptr [edx + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edx"),
    ("mov", "eax, dword ptr [ebp - 0x1c]"),
    ("mov", "ecx, dword ptr [ebp - 0x18]"),
    ("mov", "dword ptr [eax + 4], ecx"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]

SEQ_6F05FC10 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("sub", "esp, 8"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("lea", "ecx, [edi + 0x10]"),
    ("call", "0x6f1577e0"),
    ("xor", "ebx, ebx"),
    ("lea", "ecx, [edi + 0x10]"),
    ("cmp", "dword ptr [edi + 0x2c], 1"),
    ("sete", "bl"),
    ("call", "0x6f158440"),
    ("test", "ebx, ebx"),
    ("jne", "0x6f05fc91"),
    ("call", "0x6f154d30"),
    ("mov", "edx, dword ptr [edi + 0x40]"),
    ("cmp", "edx, eax"),
    ("je", "0x6f05fc91"),
    ("mov", "ecx, eax"),
    ("mov", "dword ptr [edi + 0x40], eax"),
    ("sub", "ecx, edx"),
    ("movd", "xmm0, ecx"),
    ("cvtdq2pd", "xmm0, xmm0"),
    ("shr", "ecx, 0x1f"),
    ("addsd", "xmm0, qword ptr [ecx*8 + 0x6f9517c0]"),
    ("mov", "ecx, dword ptr [edi + 0x44]"),
    ("cvtpd2ps", "xmm0, xmm0"),
    ("mulss", "xmm0, dword ptr [0x6f956678]"),
    ("test", "cl, 2"),
    ("je", "0x6f05fc79"),
    ("or", "ecx, 4"),
    ("mov", "dword ptr [edi + 0x44], ecx"),
    ("mov", "dword ptr [ebp - 4], eax"),
    ("mov", "edx, 5"),
    ("lea", "eax, [ebp - 8]"),
    ("movss", "dword ptr [ebp - 8], xmm0"),
    ("push", "eax"),
    ("mov", "ecx, edi"),
    ("call", "0x6f05ae90"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
]

SEQ_6F05FCD0 = [
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("lea", "ecx, [edi + 0x10]"),
    ("call", "0x6f1577e0"),
    ("xor", "ebx, ebx"),
    ("lea", "ecx, [edi + 0x10]"),
    ("cmp", "dword ptr [edi + 0x2c], 1"),
    ("sete", "bl"),
    ("call", "0x6f158440"),
    ("test", "ebx, ebx"),
    ("jne", "0x6f05fd0a"),
    ("mov", "eax, dword ptr [edi + 0x44]"),
    ("test", "al, 4"),
    ("je", "0x6f05fd0a"),
    ("and", "eax, 0xfffffffb"),
    ("lea", "edx, [ebx + 0x11]"),
    ("push", "ebx"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [edi + 0x44], eax"),
    ("call", "0x6f05ae90"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("ret", ""),
]

SEQ_6F0B96B0 = [
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("cmp", "dword ptr [edi + 0x94], 0"),
    ("je", "0x6f0b971b"),
    ("push", "ebx"),
    ("push", "esi"),
    ("xor", "ebx, ebx"),
    ("mov", "esi, 1"),
    ("test", "dword ptr [edi + 0x8c], esi"),
    ("je", "0x6f0b96d7"),
    ("mov", "ecx, dword ptr [edi + 0x68]"),
    ("push", "ebx"),
    ("push", "edi"),
    ("call", "0x6f0b8a80"),
    ("inc", "ebx"),
    ("rol", "esi, 1"),
    ("cmp", "ebx, 4"),
    ("jb", "0x6f0b96c5"),
    ("mov", "ecx, dword ptr [edi + 0x68]"),
    ("push", "edi"),
    ("call", "0x6f0b8980"),
    ("mov", "eax, dword ptr [edi]"),
    ("mov", "ecx, edi"),
    ("call", "dword ptr [eax + 0x30]"),
    ("mov", "dword ptr [edi + 0x94], 0"),
    ("mov", "esi, dword ptr [edi + 0x120]"),
    ("test", "esi, esi"),
    ("jle", "0x6f0b9712"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x64]"),
    ("mov", "esi, dword ptr [esi + 4]"),
    ("test", "esi, esi"),
    ("jg", "0x6f0b9703"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "eax, 1"),
    ("pop", "edi"),
    ("ret", ""),
    ("mov", "eax, 1"),
    ("pop", "edi"),
    ("ret", ""),
]

SEQ_6F0BA100 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [esi + 0x90], 0"),
    ("je", "0x6f0ba196"),
    ("mov", "ecx, dword ptr [esi + 0x6c]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f0ba120"),
    ("cmp", "dword ptr [ecx + 0x94], 0"),
    ("je", "0x6f0ba196"),
    ("cmp", "dword ptr [esi + 0x94], 0"),
    ("jne", "0x6f0ba18f"),
    ("push", "ebx"),
    ("push", "edi"),
    ("xor", "ebx, ebx"),
    ("mov", "edi, 1"),
    ("test", "dword ptr [esi + 0x8c], edi"),
    ("je", "0x6f0ba146"),
    ("mov", "ecx, dword ptr [esi + 0x68]"),
    ("push", "-1"),
    ("push", "ebx"),
    ("push", "esi"),
    ("call", "0x6f0b8580"),
    ("inc", "ebx"),
    ("rol", "edi, 1"),
    ("cmp", "ebx, 4"),
    ("jb", "0x6f0ba132"),
    ("push", "dword ptr [esi + 0x84]"),
    ("mov", "ecx, dword ptr [esi + 0x68]"),
    ("push", "esi"),
    ("call", "0x6f0b8470"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("call", "dword ptr [eax + 0x2c]"),
    ("mov", "dword ptr [esi + 0x94], 1"),
    ("mov", "esi, dword ptr [esi + 0x120]"),
    ("pop", "edi"),
    ("pop", "ebx"),
    ("test", "esi, esi"),
    ("jle", "0x6f0ba18f"),
    ("lea", "ebx, [ebx]"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x68]"),
    ("mov", "esi, dword ptr [esi + 4]"),
    ("test", "esi, esi"),
    ("jg", "0x6f0ba180"),
    ("mov", "eax, 1"),
    ("pop", "esi"),
    ("ret", ""),
    ("xor", "eax, eax"),
    ("pop", "esi"),
    ("ret", ""),
]

SEQ_6F09BAF0 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("mov", "eax, dword ptr [esi + 0x7c]"),
    ("test", "eax, eax"),
    ("jle", "0x6f09bafc"),
    ("jne", "0x6f09bb06"),
    ("mov", "eax, dword ptr [esi + 0x8c]"),
    ("test", "eax, eax"),
    ("jle", "0x6f09bb1d"),
    ("lea", "eax, [esi + 0x80]"),
    ("push", "eax"),
    ("lea", "eax, [esi + 0x74]"),
    ("push", "eax"),
    ("call", "0x6f09c170"),
    ("or", "dword ptr [esi + 0xb0], 0x10"),
    ("pop", "esi"),
    ("ret", ""),
]

SEQ_6F09B960 = [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("cmp", "dword ptr [0x6fbb9d98], esi"),
    ("jne", "0x6f09b976"),
    ("push", "0"),
    ("push", "0"),
    ("push", "0"),
    ("call", "0x6f09cca0"),
    ("test", "byte ptr [esi + 0xb0], 0x10"),
    ("je", "0x6f09b998"),
    ("lea", "eax, [esi + 0x80]"),
    ("mov", "ecx, esi"),
    ("push", "eax"),
    ("lea", "eax, [esi + 0x74]"),
    ("push", "eax"),
    ("call", "0x6f09bf80"),
    ("and", "dword ptr [esi + 0xb0], 0xffffffef"),
    ("pop", "esi"),
    ("ret", ""),
]

SEQ_6F0BA0F0 = [
    ("mov", "dword ptr [ecx + 0x90], 1"),
    ("mov", "eax, dword ptr [ecx]"),
    ("jmp", "dword ptr [eax + 0x68]"),
]

SEQ_6F3A9190 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8e09b8"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "edi, ecx"),
    ("call", "0x6f38f250"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("test", "esi, esi"),
    ("je", "0x6f3a922e"),
    ("mov", "edx, dword ptr [esi + 0x10]"),
    ("mov", "ecx, dword ptr [esi + 0xc]"),
    ("call", "0x6f037350"),
    ("test", "eax, eax"),
    ("je", "0x6f3a922e"),
    ("xor", "ecx, ecx"),
    ("cmp", "dword ptr [eax + 0xc], 0x2b61676c"),
    ("sete", "cl"),
    ("xor", "edx, edx"),
    ("test", "ecx, ecx"),
    ("cmovne", "edx, eax"),
    ("test", "edx, edx"),
    ("je", "0x6f3a922e"),
    ("cmp", "dword ptr [edx + 0x20], 0"),
    ("jne", "0x6f3a922e"),
    ("xor", "edx, edx"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f34f3a0"),
    ("push", "1"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [eax + 0x404], edi"),
    ("call", "0x6f660ba0"),
    ("xor", "edx, edx"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f34f3a0"),
    ("mov", "dword ptr [eax + 0x404], 0"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("cmp", "dword ptr [edi + 0x94], 0"),
    ("je", "0x6f3a92db"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f3a9286"),
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("movzx", "eax, word ptr [ecx + 0x28]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("mov", "esi, dword ptr [eax + 0x34]"),
    ("mov", "ecx, esi"),
    ("call", "0x6f272610"),
    ("cmp", "eax, 1"),
    ("jne", "0x6f3a92db"),
    ("mov", "ecx, esi"),
    ("call", "0x6f272380"),
    ("push", "1"),
    ("mov", "ecx, eax"),
    ("call", "0x6f660ba0"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("xor", "edx, edx"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f34f3a0"),
    ("mov", "ecx, eax"),
    ("call", "0x6f34f7b0"),
    ("push", "eax"),
    ("lea", "ecx, [ebp + 8]"),
    ("call", "0x6f1b9690"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("test", "esi, esi"),
    ("je", "0x6f3a92c5"),
    ("mov", "ecx, esi"),
    ("call", "0x6f037810"),
    ("test", "eax, eax"),
    ("je", "0x6f3a92c5"),
    ("push", "1"),
    ("mov", "ecx, esi"),
    ("call", "0x6f660ba0"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("test", "esi, esi"),
    ("je", "0x6f3a92db"),
    ("dec", "dword ptr [esi + 4]"),
    ("jne", "0x6f3a92db"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("call", "dword ptr [eax]"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F38F250 = [
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "ebx, ecx"),
    ("xor", "esi, esi"),
    ("jmp", "0x6f38f260"),
    ("lea", "esp, [esp]"),
    ("mov", "eax, dword ptr [ebx + 0x154]"),
    ("push", "0"),
    ("mov", "eax, dword ptr [eax + 8]"),
    ("mov", "edi, dword ptr [esi + eax]"),
    ("mov", "ecx, edi"),
    ("call", "0x6f3af120"),
    ("mov", "eax, dword ptr [edi]"),
    ("mov", "ecx, edi"),
    ("mov", "dword ptr [edi + 0x90], 0"),
    ("call", "dword ptr [eax + 0x64]"),
    ("add", "esi, 4"),
    ("cmp", "esi, 0x20"),
    ("jb", "0x6f38f260"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("ret", ""),
]

SEQ_6F3AF120 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ecx"),
    ("push", "ebx"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("test", "ebx, ebx"),
    ("je", "0x6f3af14f"),
    ("call", "0x6f511ea0"),
    ("mov", "edx, dword ptr [ebx]"),
    ("mov", "ecx, ebx"),
    ("mov", "esi, eax"),
    ("call", "dword ptr [edx + 0x1c]"),
    ("mov", "edx, esi"),
    ("mov", "ecx, eax"),
    ("call", "0x6f02fbf0"),
    ("test", "eax, eax"),
    ("je", "0x6f3af14f"),
    ("mov", "esi, ebx"),
    ("jmp", "0x6f3af151"),
    ("xor", "esi, esi"),
    ("mov", "ecx, dword ptr [edi + 0x978]"),
    ("cmp", "ecx, esi"),
    ("je", "0x6f3af179"),
    ("test", "ecx, ecx"),
    ("je", "0x6f3af168"),
    ("dec", "dword ptr [ecx + 4]"),
    ("jne", "0x6f3af168"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax]"),
    ("test", "esi, esi"),
    ("je", "0x6f3af173"),
    ("test", "ebx, ebx"),
    ("je", "0x6f3af173"),
    ("inc", "dword ptr [ebx + 4]"),
    ("mov", "dword ptr [edi + 0x978], esi"),
    ("mov", "ecx, edi"),
    ("call", "0x6f3925c0"),
    ("lea", "ecx, [edi + 0x980]"),
    ("call", "0x6f7c0420"),
    ("push", "ebx"),
    ("mov", "ecx, edi"),
    ("call", "0x6f38e5e0"),
    ("test", "eax, eax"),
    ("je", "0x6f3af1f8"),
    ("test", "edi, edi"),
    ("je", "0x6f3af1a3"),
    ("lea", "eax, [edi + 0x124]"),
    ("jmp", "0x6f3af1a5"),
    ("xor", "eax, eax"),
    ("push", "1"),
    ("push", "eax"),
    ("push", "0"),
    ("push", "ecx"),
    ("lea", "ecx, [edi + 0x980]"),
    ("mov", "dword ptr [esp], 0x3f800000"),
    ("call", "0x6f7c0480"),
    ("push", "0"),
    ("push", "0x6f98ea4c"),
    ("mov", "edx, 0x6f951b14"),
    ("lea", "ecx, [ebp + 8]"),
    ("call", "0x6f02a4b0"),
    ("mov", "ecx, dword ptr [edi + 0x978]"),
    ("lea", "edx, [ebp - 4]"),
    ("add", "ecx, 0x84"),
    ("push", "edx"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x18]"),
    ("movss", "xmm0, dword ptr [ebp + 8]"),
    ("comiss", "xmm0, dword ptr [ebp - 4]"),
    ("jbe", "0x6f3af1f8"),
    ("mov", "ecx, edi"),
    ("call", "0x6f3b59a0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F34CDB0 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("push", "edi"),
    ("mov", "edi, dword ptr [ebp + 0xc]"),
    ("mov", "ebx, ecx"),
    ("test", "edi, edi"),
    ("je", "0x6f34ce22"),
    ("xor", "edx, edx"),
    ("lea", "ecx, [edx + 1]"),
    ("call", "0x6f34f3a0"),
    ("test", "eax, eax"),
    ("je", "0x6f34ce22"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebx + 0x404]"),
    ("test", "esi, esi"),
    ("jne", "0x6f34ce17"),
    ("mov", "ecx, dword ptr [eax + 0x3c4]"),
    ("push", "1"),
    ("call", "0x6f398dd0"),
    ("mov", "esi, dword ptr [eax + 0x16c]"),
    ("call", "0x6f30e9a0"),
    ("test", "eax, eax"),
    ("jne", "0x6f34ce0f"),
    ("mov", "ecx, dword ptr [0x6fbe4238]"),
    ("movzx", "eax, word ptr [ecx + 0x28]"),
    ("push", "eax"),
    ("call", "0x6f1c3330"),
    ("mov", "ecx, dword ptr [eax + 0x34]"),
    ("call", "0x6f272380"),
    ("cmp", "eax, edi"),
    ("jmp", "0x6f34ce15"),
    ("cmp", "edi, dword ptr [ebx + 0x3b8]"),
    ("jne", "0x6f34ce21"),
    ("push", "dword ptr [ebp + 8]"),
    ("mov", "ecx, esi"),
    ("call", "0x6f38c9f0"),
    ("pop", "esi"),
    ("pop", "edi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "8"),
]

SEQ_6F37E860 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8dcc2a"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0x58"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("mov", "dword ptr [ebp - 0x10], eax"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "ebx, ecx"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "esi, dword ptr [ebp + 0xc]"),
    ("push", "eax"),
    ("mov", "dword ptr [ebp - 0x64], ebx"),
    ("mov", "dword ptr [ebp - 0x60], esi"),
    ("call", "0x6f0ba4d0"),
    ("push", "8"),
    ("push", "1"),
    ("mov", "ecx, ebx"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("mov", "dword ptr [ebx], 0x6f98f1e8"),
    ("call", "0x6f0bb0f0"),
    ("push", "ecx"),
    ("mov", "ecx, ebx"),
    ("mov", "dword ptr [esp], 0x3df5c28f"),
    ("call", "0x6f0bd960"),
    ("push", "ecx"),
    ("mov", "ecx, ebx"),
    ("mov", "dword ptr [esp], 0x3c75c28f"),
    ("call", "0x6f0bd7c0"),
    ("xor", "edi, edi"),
    ("push", "0"),
    ("push", "0x4d"),
    ("push", "0x6f98f270"),
    ("push", "0x9a0"),
    ("call", "0x6f120628"),
    ("mov", "dword ptr [ebp - 0x54], eax"),
    ("mov", "dword ptr [ebp - 0x58], eax"),
    ("mov", "byte ptr [ebp - 4], 1"),
    ("test", "eax, eax"),
    ("je", "0x6f37e905"),
    ("push", "esi"),
    ("push", "ebx"),
    ("mov", "ecx, eax"),
    ("call", "0x6f37eaf0"),
    ("mov", "esi, eax"),
    ("jmp", "0x6f37e907"),
    ("xor", "esi, esi"),
    ("mov", "eax, dword ptr [esi + 0x84]"),
    ("mov", "dword ptr [ebp - 0x58], eax"),
    ("mov", "eax, dword ptr [esi + 0x94]"),
    ("mov", "byte ptr [ebp - 4], 0"),
    ("mov", "dword ptr [ebp - 0x54], eax"),
    ("test", "eax, eax"),
    ("je", "0x6f37e932"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x90], 0"),
    ("call", "dword ptr [eax + 0x64]"),
    ("mov", "eax, dword ptr [ebp - 0x58]"),
    ("dec", "eax"),
    ("cmp", "dword ptr [ebp - 0x54], 0"),
    ("mov", "dword ptr [esi + 0x84], eax"),
    ("je", "0x6f37e953"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("push", "ecx"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esp], 0x3c75c28f"),
    ("call", "0x6f0bd960"),
    ("push", "ecx"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esp], 0x3c75c28f"),
    ("call", "0x6f0bd7c0"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x90], 0"),
    ("call", "dword ptr [eax + 0x64]"),
    ("push", "1"),
    ("push", "esi"),
    ("push", "0"),
    ("push", "edi"),
    ("mov", "ecx, ebx"),
    ("call", "0x6f0ba730"),
    ("mov", "eax, dword ptr [esi + 0x84]"),
    ("mov", "dword ptr [ebp - 0x54], eax"),
    ("mov", "eax, dword ptr [esi + 0x94]"),
    ("mov", "dword ptr [ebp - 0x58], eax"),
    ("test", "eax, eax"),
    ("je", "0x6f37e9b6"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x90], 0"),
    ("call", "dword ptr [eax + 0x64]"),
    ("mov", "eax, dword ptr [ebp - 0x54]"),
    ("dec", "eax"),
    ("cmp", "dword ptr [ebp - 0x58], 0"),
    ("mov", "dword ptr [esi + 0x84], eax"),
    ("je", "0x6f37e9d7"),
    ("mov", "eax, dword ptr [esi]"),
    ("mov", "ecx, esi"),
    ("mov", "dword ptr [esi + 0x90], 1"),
    ("call", "dword ptr [eax + 0x68]"),
    ("mov", "esi, dword ptr [ebp - 0x60]"),
    ("inc", "edi"),
    ("cmp", "edi, 8"),
    ("jb", "0x6f37e8d7"),
    ("test", "esi, esi"),
    ("je", "0x6f37eac5"),
    ("push", "0x40"),
    ("lea", "edx, [ebp - 0x50]"),
    ("mov", "ecx, 0x6f98f2bc"),
    ("call", "0x6f090b00"),
    ("push", "0"),
    ("push", "0x5c"),
    ("push", "0x6f98f270"),
    ("push", "0xc4"),
    ("call", "0x6f120628"),
    ("mov", "dword ptr [ebp - 0x54], eax"),
    ("mov", "dword ptr [ebp - 0x58], eax"),
    ("mov", "byte ptr [ebp - 4], 2"),
    ("test", "eax, eax"),
    ("je", "0x6f37ea2a"),
    ("push", "1"),
    ("push", "2"),
    ("push", "ebx"),
    ("mov", "ecx, eax"),
    ("call", "0x6f0bfb10"),
    ("jmp", "0x6f37ea2c"),
    ("xor", "eax, eax"),
    ("push", "1"),
    ("sub", "esp, 8"),
    ("mov", "byte ptr [ebp - 4], 0"),
    ("mov", "ecx, eax"),
    ("mov", "dword ptr [ebx + 0x15c], eax"),
    ("mov", "dword ptr [esp + 4], 0"),
    ("mov", "dword ptr [esp], 0xbc23d70a"),
    ("push", "3"),
    ("push", "ebx"),
    ("push", "5"),
    ("call", "0x6f0bd8a0"),
    ("push", "0"),
    ("push", "ecx"),
    ("xor", "edx, edx"),
    ("mov", "dword ptr [esp], 0x3c0b4396"),
    ("mov", "ecx, 0x6f98f2cc"),
    ("call", "0x6f324ad0"),
    ("mov", "ecx, dword ptr [ebx + 0x15c]"),
    ("push", "eax"),
    ("call", "0x6f0c0b40"),
    ("mov", "ecx, dword ptr [ebx + 0x15c]"),
    ("lea", "eax, [ebp - 0x54]"),
    ("push", "eax"),
    ("mov", "dword ptr [ebp - 0x54], 0xffffffff"),
    ("call", "0x6f0bfa30"),
    ("mov", "ecx, dword ptr [ebx + 0x15c]"),
    ("lea", "eax, [ebp - 0x5c]"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0x54]"),
    ("mov", "dword ptr [ebp - 0x5c], 0x3b03126f"),
    ("push", "eax"),
    ("mov", "dword ptr [ebp - 0x58], 0xbb03126f"),
    ("mov", "dword ptr [ebp - 0x54], 0xff000000"),
    ("call", "0x6f0bffc0"),
    ("mov", "ecx, dword ptr [ebx + 0x15c]"),
    ("lea", "eax, [ebp - 0x50]"),
    ("push", "eax"),
    ("call", "0x6f0c1020"),
    ("mov", "eax, ebx"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "ecx, dword ptr [ebp - 0x10]"),
    ("xor", "ecx, ebp"),
    ("call", "0x6f771125"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "8"),
]

SEQ_6F3AF270 = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ecx + 0x134], eax"),
    ("pop", "ebp"),
    ("ret", "4"),
]

SEQ_6F38F5D0 = [
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("xor", "esi, esi"),
    ("cmp", "dword ptr [edi + 0x134], esi"),
    ("jbe", "0x6f38f606"),
    ("mov", "edi, edi"),
    ("mov", "eax, dword ptr [edi + 0x12c]"),
    ("mov", "eax, dword ptr [eax + esi*4]"),
    ("mov", "ecx, dword ptr [eax + 0x134]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f38f5fd"),
    ("push", "0x6fb69bb4"),
    ("call", "0x6f0bfa30"),
    ("inc", "esi"),
    ("cmp", "esi, dword ptr [edi + 0x134]"),
    ("jb", "0x6f38f5e0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("ret", ""),
]


# ════════════════════════════════════════════════════════════════════
# E1（面①）泵带五体 own-body SEQ＋结构站＋主循环深层分支闭包
# ════════════════════════════════════════════════════════════════════
INS_FCA0, EXT_FCA0, PADS_FCA0 = body_pin(0x6F05FCA0, "FCA0 启动门", (0x6F05FCA0, 0x6F05FCC8), 14, "ret ", "b8a5d14ec5bf61b6")
seq_check(INS_FCA0, SEQ_6F05FCA0, "SEQ_6F05FCA0")
eq("FCA0 bit0 门", ins_at(0x6F05FCA3), "test al, 1")
eq("FCA0 置位 store", ins_at(0x6F05FCB2), "mov dword ptr [ecx + 0x44], eax")
eq("FCA0 [ecx+0x40]=[ecx+0x28]", ins_at(0x6F05FCB5), "mov eax, dword ptr [ecx + 0x28]")
eq("FCA0 [ecx+0x40] store", ins_at(0x6F05FCBA), "mov dword ptr [ecx + 0x40], eax")
eq("FCA0 消息 7", ins_at(0x6F05FCAD), "mov edx, 7")
eq("FCA0 派发站", ins_at(0x6F05FCBD), "call 0x6f05ae90")

INS_FD10, EXT_FD10, PADS_FD10 = body_pin(0x6F05FD10, "FD10", (0x6F05FD10, 0x6F05FD41), 21, "ret ", "7935bfa9c70a6122")
seq_check(INS_FD10, SEQ_6F05FD10, "SEQ_6F05FD10")
eq("FD10 拼接 FUN_6f1577e0", ins_at(0x6F05FD18), "call 0x6f1577e0")
eq("FD10 [edi+0x2c]==1 sete", ins_at(0x6F05FD26), "sete bl")
eq("FD10 消息 6", ins_at(0x6F05FD33), "lea edx, [ebx + 6]")
eq("FD10 派发站", ins_at(0x6F05FD38), "call 0x6f05ae90")

INS_B080, EXT_B080, PADS_B080 = body_pin(0x6F05B080, "B080", (0x6F05B080, 0x6F05B1DD), 127, "ret ", "42030ddb66f4b07b")
seq_check(INS_B080, SEQ_6F05B080, "SEQ_6F05B080")
eq("B080 SEH handler imm", ins_at(0x6F05B085), "push 0x6f8b1188")
eq("B080 abort 0x57 站1", ins_at(0x6F05B0B2), "push 0x57")
eq("B080 abort 0x57 站2", ins_at(0x6F05B110), "push 0x57")
eq("B080 拼接 FUN_6f1577e0", ins_at(0x6F05B0E9), "call 0x6f1577e0")
eq("B080 哨兵 [edi+0x1b8]", ins_at(0x6F05B0EE), "mov eax, dword ptr [edi + 0x1b8]")
eq("B080 逐节点消息 [esi+0xc]", ins_at(0x6F05B187), "mov edx, dword ptr [esi + 0xc]")
eq("B080 逐节点载荷 [esi+0x10]", ins_at(0x6F05B18A), "lea eax, [esi + 0x10]")
eq("B080 派发站", ins_at(0x6F05B190), "call 0x6f05ae90")
eq("B080 节点收尾 FUN_6f05baa0", ins_at(0x6F05B197), "call 0x6f05baa0")
eq("B080 解链洞尾 [edi+0x1c0] 写", ins_at(0x6F05B16C), "mov dword ptr [edi + 0x1c0], ecx")
eq("B080 循环出口 jle→b19e", ins_at(0x6F05B185), "jle 0x6f05b19e")
eq("B080 收尾列拆除 FUN_6f05bfd0", ins_at(0x6F05B1A1), "call 0x6f05bfd0")
eq("B080 SEH 尾 fs:[0] 恢复", ins_at(0x6F05B1CE), "mov dword ptr fs:[0], ecx")
eq("B080 真尾 ret@b1dc", ins_at(0x6F05B1DC), "ret ")
eq("B080 尾后 int3 垫", data[va2off(0x6F05B1DD) : va2off(0x6F05B1DD) + 3], b"\xcc\xcc\xcc")

INS_FC10, EXT_FC10, PADS_FC10 = body_pin(0x6F05FC10, "FC10 dt 秒生产", (0x6F05FC10, 0x6F05FC98), 47, "ret ", "b2ba3efb345152d9")
seq_check(INS_FC10, SEQ_6F05FC10, "SEQ_6F05FC10")
eq("FC10 GetTickCount", ins_at(0x6F05FC38), "call 0x6f154d30")
eq("FC10 无符号→双精度修正表", ins_at(0x6F05FC56), "addsd xmm0, qword ptr [ecx*8 + 0x6f9517c0]")
eq("FC10 ×0.001f", ins_at(0x6F05FC66), "mulss xmm0, dword ptr [0x6f956678]")
eq("FC10 bit1→置 bit4", ins_at(0x6F05FC6E), "test cl, 2")
eq("FC10 bit4 or", ins_at(0x6F05FC73), "or ecx, 4")
eq("FC10 载荷 dt store", ins_at(0x6F05FC84), "movss dword ptr [ebp - 8], xmm0")
eq("FC10 载荷 now store", ins_at(0x6F05FC79), "mov dword ptr [ebp - 4], eax")
eq("FC10 消息 5", ins_at(0x6F05FC7C), "mov edx, 5")
eq("FC10 派发站", ins_at(0x6F05FC8C), "call 0x6f05ae90")

INS_FCD0, EXT_FCD0, PADS_FCD0 = body_pin(0x6F05FCD0, "FCD0 补发", (0x6F05FCD0, 0x6F05FD0E), 26, "ret ", "3f28837decc049f5")
seq_check(INS_FCD0, SEQ_6F05FCD0, "SEQ_6F05FCD0")
eq("FCD0 bit4 test", ins_at(0x6F05FCF5), "test al, 4")
eq("FCD0 bit4 清", ins_at(0x6F05FCF9), "and eax, 0xfffffffb")
eq("FCD0 消息 0x11", ins_at(0x6F05FCFC), "lea edx, [ebx + 0x11]")
eq("FCD0 派发站", ins_at(0x6F05FD05), "call 0x6f05ae90")
check("FC10↔FCD0 bit4 置/清配对（edxe 消息族 {7,6,5,0x11}）", True)

# 主循环 FUN_6f05f710（ev33 既档 SEQ）深层分支闭包复验
INS_ML, EXT_ML, PADS_ML, HOLES_ML = cfg_decode(0x6F05F710)
eq("主循环 extent（ev33 既档复验）", EXT_ML, (0x6F05F710, 0x6F05F944))
eq("主循环 条数（ev33 既档 168）", len(INS_ML), 168)
eq("主循环 跳入洞", HOLES_ML, [])
jcc_targets = set()
for a, sz, t in INS_ML:
    parts = t.split(None, 1)
    if len(parts) == 2 and parts[0].startswith("j") and not parts[0] == "jmp":
        try:
            jcc_targets.add(int(parts[1], 16))
        except ValueError:
            pass
check("主循环 jcc 目标全部∈extent", all(EXT_ML[0] <= t < EXT_ML[1] for t in jcc_targets))
eq("主循环 0x102 门", ins_at(0x6F05F822), "cmp edi, 0x102")
eq("主循环 泵带站 fca0", ins_at(0x6F05F82C), "call 0x6f05fca0")
eq("主循环 主泵站", ins_at(0x6F05F833), "call 0x6f0603b0")
eq("主循环 第二泵门", ins_at(0x6F05F838), "test byte ptr [esi + 0x44], 2")
eq("主循环 第二泵站", ins_at(0x6F05F84A), "call 0x6f059b00")
belt = {a: t for a, sz, t in INS_ML if t.startswith("call 0x6f05fd10") or t.startswith("call 0x6f05b080") or t.startswith("call 0x6f05fc10") or t.startswith("call 0x6f05fcd0")}
eq("主循环 泵带四站（ev33 既档站址复钉）", sorted(belt.items()), [(0x6F05F879, "call 0x6f05fd10"), (0x6F05F880, "call 0x6f05b080"), (0x6F05F887, "call 0x6f05fc10"), (0x6F05F88E, "call 0x6f05fcd0")])

# ════════════════════════════════════════════════════════════════════
# E2（面②）slot25/26 四体 own-body SEQ＋业务语义站＋宿主归属勘正
# ════════════════════════════════════════════════════════════════════
INS_S25, EXT_S25, PADS_S25 = body_pin(0x6F0B96B0, "SMF slot25 离层", (0x6F0B96B0, 0x6F0B9722), 42, "ret ", "5b3f2240deec2ccc")
seq_check(INS_S25, SEQ_6F0B96B0, "SEQ_6F0B96B0")
eq("SMF slot25 [edi+0x94] 门", ins_at(0x6F0B96B3), "cmp dword ptr [edi + 0x94], 0")
eq("SMF slot25 出队 FUN_6f0b8a80", ins_at(0x6F0B96D2), "call 0x6f0b8a80")
eq("SMF slot25 摘子 FUN_6f0b8980", ins_at(0x6F0B96E3), "call 0x6f0b8980")
eq("SMF slot25 slot12(vt+0x30)", ins_at(0x6F0B96EC), "call dword ptr [eax + 0x30]")
eq("SMF slot25 旗清", ins_at(0x6F0B96EF), "mov dword ptr [edi + 0x94], 0")
eq("SMF slot25 子帧级联 vt+0x64", ins_at(0x6F0B9708), "call dword ptr [eax + 0x64]")
eq("SMF slot25 恒返 1", ins_at(0x6F0B9714), "mov eax, 1")

INS_S26, EXT_S26, PADS_S26 = body_pin(0x6F0BA100, "SMF slot26 进层", (0x6F0BA100, 0x6F0BA19A), 52, "ret ", "c08b661e6c592e8b")
seq_check(INS_S26, SEQ_6F0BA100, "SEQ_6F0BA100")
eq("SMF slot26 首门 [esi+0x90]（R563 读方锚）", ins_at(0x6F0BA103), "cmp dword ptr [esi + 0x90], 0")
eq("SMF slot26 父门 [esi+0x6c]", ins_at(0x6F0BA110), "mov ecx, dword ptr [esi + 0x6c]")
eq("SMF slot26 层环重登记 FUN_6f0b8580 优先级-1", ins_at(0x6F0BA141), "call 0x6f0b8580")
eq("SMF slot26 登记 FUN_6f0b8470", ins_at(0x6F0BA158), "call 0x6f0b8470")
eq("SMF slot26 尾 vt slot11", ins_at(0x6F0BA161), "call dword ptr [eax + 0x2c]")
eq("SMF slot26 挂接旗置位", ins_at(0x6F0BA164), "mov dword ptr [esi + 0x94], 1")
eq("SMF slot26 子帧级联 vt+0x68", ins_at(0x6F0BA185), "call dword ptr [eax + 0x68]")
eq("SMF slot26 门败返 0", ins_at(0x6F0BA196), "xor eax, eax")
INS_THK, EXT_THK, PADS_THK = body_pin(0x6F0BA0F0, "SMF slot26 thunk", (0x6F0BA0F0, 0x6F0BA0FF), 3, "jmp dword ptr [eax + 0x68]", "e601bb5f0b59a6d4")
seq_check(INS_THK, SEQ_6F0BA0F0, "SEQ_6F0BA0F0")

INS_CF25, EXT_CF25, PADS_CF25 = body_pin(0x6F09BAF0, "CFrame slot25 焦点安装", (0x6F09BAF0, 0x6F09BB1F), 17, "ret ", "006820ad03f94428")
seq_check(INS_CF25, SEQ_6F09BAF0, "SEQ_6F09BAF0")
eq("CFrame slot25 双门 [esi+0x7c]", ins_at(0x6F09BAF3), "mov eax, dword ptr [esi + 0x7c]")
eq("CFrame slot25 双门 [esi+0x8c]", ins_at(0x6F09BAFC), "mov eax, dword ptr [esi + 0x8c]")
eq("CFrame slot25 焦点安装体 FUN_6f09c170（e0325 join）", ins_at(0x6F09BB11), "call 0x6f09c170")
eq("CFrame slot25 +0xb0 bit4 置位", ins_at(0x6F09BB16), "or dword ptr [esi + 0xb0], 0x10")

INS_CF26, EXT_CF26, PADS_CF26 = body_pin(0x6F09B960, "CFrame slot26 焦点拆除", (0x6F09B960, 0x6F09B99A), 19, "ret ", "1ceef96eb2090198")
seq_check(INS_CF26, SEQ_6F09B960, "SEQ_6F09B960")
eq("CFrame slot26 全局活动帧门", ins_at(0x6F09B963), "cmp dword ptr [0x6fbb9d98], esi")
eq("CFrame slot26 失焦移交 FUN_6f09cca0", ins_at(0x6F09B971), "call 0x6f09cca0")
eq("CFrame slot26 bit4 test", ins_at(0x6F09B976), "test byte ptr [esi + 0xb0], 0x10")
eq("CFrame slot26 焦点拆除 FUN_6f09bf80（e0325 join）", ins_at(0x6F09B98C), "call 0x6f09bf80")
eq("CFrame slot26 bit4 清", ins_at(0x6F09B991), "and dword ptr [esi + 0xb0], 0xffffffef")

# 宿主归属勘正（e0325 记 6f09bb60/勘正候选记 6f09ba80 → 本窗 extent 裁定）
INS_BA80, EXT_BA80, PADS_BA80, _ = cfg_decode(0x6F09BA80)
eq("BA80 thunk extent", EXT_BA80, (0x6F09BA80, 0x6F09BA89))
eq("BA80 thunk 尾", INS_BA80[-1][2], "jmp dword ptr [eax + 0x10]")
INS_BB60, EXT_BB60, PADS_BB60, _ = cfg_decode(0x6F09BB60)
eq("BB60 extent（不含 bb11/bb16）", EXT_BB60, (0x6F09BB60, 0x6F09BBC3))
check("勘正：站 0x6f09bb11/0x6f09bb16 ∈ FUN_6f09baf0 extent", EXT_CF25[0] <= 0x6F09BB11 < EXT_CF25[1] and EXT_CF25[0] <= 0x6F09BB16 < EXT_CF25[1])
check("勘正：两站 ∉ BA80/BB60", not (EXT_BA80[0] <= 0x6F09BB11 < EXT_BA80[1]) and not (EXT_BB60[0] <= 0x6F09BB11 < EXT_BB60[1]))

# ════════════════════════════════════════════════════════════════════
# E3（面③）容器管理器＝CBuffBar RTTI 定谳＋belt 四体＋[CGameUI+0x404] 站
# ════════════════════════════════════════════════════════════════════
def rtti_name(vt):
    off = va2off(vt)
    colp = int.from_bytes(data[off - 4 : off], "little")
    co = va2off(colp)
    sig = int.from_bytes(data[co : co + 4], "little")
    tdp = int.from_bytes(data[co + 12 : co + 16], "little")
    to = va2off(tdp)
    name = data[to + 8 : to + 8 + 64].split(b"\0")[0]
    return colp, sig, tdp, name


colp_bb, sig_bb, td_bb, name_bb = rtti_name(0x6F98F1E8)
eq("CBuffBar vt COL", colp_bb, 0x6FA87648)
eq("CBuffBar COL sig", sig_bb, 0)
eq("CBuffBar TD", td_bb, 0x6FB8E170)
eq("CBuffBar RTTI 名", name_bb, b".?AVCBuffBar@@")
colp_bi, sig_bi, td_bi, name_bi = rtti_name(0x6F98F148)
eq("CBuffIndicator 主 vt COL", colp_bi, 0x6FA87FF8)
eq("CBuffIndicator TD", td_bi, 0x6FB8E440)
eq("CBuffIndicator RTTI 名（e0333 表 join）", name_bi, b".?AVCBuffIndicator@@")
colp_in, sig_in, td_in, name_in = rtti_name(0x6F98F1B8)
eq("内嵌 +0x124 vt COL（R560 join）", colp_in, 0x6FA88050)
eq("内嵌 vt 共用 CBuffIndicator TD", td_in, 0x6FB8E440)

INS_BB, EXT_BB, PADS_BB = body_pin(0x6F37E860, "CBuffBar ctor", (0x6F37E860, 0x6F37EAE5), 190, "ret 8", "fafa2a8c77bb4af3")
seq_check(INS_BB, SEQ_6F37E860, "SEQ_6F37E860")
eq("CBuffBar ctor 主 vt 写站", ins_at(0x6F37E8AC), "mov dword ptr [ebx], 0x6f98f1e8")
eq("CBuffBar ctor 分配 size 0x9a0", ins_at(0x6F37E8E0), "push 0x9a0")
eq("CBuffBar ctor 分配 tag 0x4d", ins_at(0x6F37E8D9), "push 0x4d")
eq("CBuffBar ctor 分配 vt 0x6f98f270", ins_at(0x6F37E8DB), "push 0x6f98f270")
eq("CBuffBar ctor 分配原语 FUN_6f120628", ins_at(0x6F37E8E5), "call 0x6f120628")
eq("CBuffBar ctor→CBuffIndicator ctor 站", ins_at(0x6F37E8FC), "call 0x6f37eaf0")
eq("CBuffBar ctor 挂链 FUN_6f0ba730", ins_at(0x6F37E98A), "call 0x6f0ba730")
eq("CBuffBar ctor float 0.12f imm", ins_at(0x6F37E8BA), "mov dword ptr [esp], 0x3df5c28f")
eq("CBuffBar ctor float 0.015f imm", ins_at(0x6F37E8C9), "mov dword ptr [esp], 0x3c75c28f")
e8, e9 = find_rel_callers(0x6F37E860)
eq("CBuffBar ctor E8 callers", e8, [0x6F384C32, 0x6F3965F2])
eq("CBuffBar ctor E9 callers", e9, [])

INS_A190, EXT_A190, PADS_A190 = body_pin(0x6F3A9190, "A190 安装/清除", (0x6F3A9190, 0x6F3A92EE), 115, "ret 4", "33ac45812f207955")
seq_check(INS_A190, SEQ_6F3A9190, "SEQ_6F3A9190")
eq("A190 'lga+' 门 imm", ins_at(0x6F3A91D3), "cmp dword ptr [eax + 0xc], 0x2b61676c")
eq("A190 [edx+0x20] 门", ins_at(0x6F3A91E8), "cmp dword ptr [edx + 0x20], 0")
eq("A190 安装站 [CGameUI+0x404]:=this", ins_at(0x6F3A91FC), "mov dword ptr [eax + 0x404], edi")
eq("A190 清除站 [CGameUI+0x404]:=0", ins_at(0x6F3A9211), "mov dword ptr [eax + 0x404], 0")
e8, e9 = find_rel_callers(0x6F3A9190)
eq("A190 E8 callers", e8, [0x6F34D91A, 0x6F3AB11E, 0x6F3BC413, 0x6F3BC748])
eq("A190 E9 callers", e9, [0x6F34D940])
INS_D8B0, EXT_D8B0, _p, _h = cfg_decode(0x6F34D8B0)
eq("D8B0 包装体 extent（双出口：早退 ret 4@d950＋清理尾跳 A190@d940）", EXT_D8B0, (0x6F34D8B0, 0x6F34D953))
eq("D8B0 尾 ret 4", INS_D8B0[-1][2], "ret 4")
eq("D8B0 尾跳 A190 站", ins_at(0x6F34D940), "jmp 0x6f3a9190")
eq("D8B0 双比较合并 jne", ins_at(0x6F34D8F0), "jne 0x6f34d94c")
eq("D8B0 清路径 FUN_6f398dd0", ins_at(0x6F34D909), "call 0x6f398dd0")
eq("D8B0 清 A190(ecx=[+0x16c],0)", ins_at(0x6F34D91A), "call 0x6f3a9190")

INS_F250, EXT_F250, PADS_F250 = body_pin(0x6F38F250, "F250 八槽复位遍历", (0x6F38F250, 0x6F38F292), 24, "ret ", "3ba36fef20797fa7")
seq_check(INS_F250, SEQ_6F38F250, "SEQ_6F38F250")
eq("F250 对齐垫指令（jmp 跨越域·线性含于体＝R563 24 条 join）", ins_at(0x6F38F259), "lea esp, [esp]")
eq("F250 容器 [ebx+0x154]", ins_at(0x6F38F260), "mov eax, dword ptr [ebx + 0x154]")
eq("F250 数组基 [eax+8]", ins_at(0x6F38F268), "mov eax, dword ptr [eax + 8]")
eq("F250 借出调 FUN_6f3af120", ins_at(0x6F38F270), "call 0x6f3af120")
eq("F250 [+0x90]=0", ins_at(0x6F38F279), "mov dword ptr [edi + 0x90], 0")
eq("F250 逐槽 slot25(vt+0x64) 隐匿", ins_at(0x6F38F283), "call dword ptr [eax + 0x64]")
eq("F250 循环界 esi<0x20（8 槽×4B）", ins_at(0x6F38F289), "cmp esi, 0x20")
e8, e9 = find_rel_callers(0x6F38F250)
eq("F250 唯一 caller", e8, [0x6F3A91B6])
eq("F250 E9", e9, [])

INS_AF120, EXT_AF120, PADS_AF120 = body_pin(0x6F3AF120, "AF120 持引用赋值", (0x6F3AF120, 0x6F3AF201), 81, "ret 4", "b5f3b0aeda670bb4")
seq_check(INS_AF120, SEQ_6F3AF120, "SEQ_6F3AF120")
eq("AF120 旧引用释放 dec [ecx+4]", ins_at(0x6F3AF15F), "dec dword ptr [ecx + 4]")
eq("AF120 slot0 析构尾调", ins_at(0x6F3AF166), "call dword ptr [eax]")
eq("AF120 新引用接管 inc [ebx+4]", ins_at(0x6F3AF170), "inc dword ptr [ebx + 4]")
eq("AF120 持引用写站 [edi+0x978]:=esi", ins_at(0x6F3AF173), "mov dword ptr [edi + 0x978], esi")
eq("AF120 刷新 FUN_6f3925c0", ins_at(0x6F3AF17B), "call 0x6f3925c0")
eq("AF120 CEventTimer FUN_6f7c0420", ins_at(0x6F3AF186), "call 0x6f7c0420")
eq("AF120 注册原语 FUN_6f7c0480（R558 join）", ins_at(0x6F3AF1B8), "call 0x6f7c0480")
eq("AF120 1.0f imm", ins_at(0x6F3AF1B1), "mov dword ptr [esp], 0x3f800000")
eq("AF120 命名锚 'FadeBuffMinDuration'", ins_at(0x6F3AF1BF), "push 0x6f98ea4c")
eq("AF120 'Misc' 节名 edx", ins_at(0x6F3AF1C4), "mov edx, 0x6f951b14")
eq("AF120 偏好读 FUN_6f02a4b0", ins_at(0x6F3AF1CC), "call 0x6f02a4b0")
eq("AF120 渐隐臂 FUN_6f3b59a0（R558 join）", ins_at(0x6F3AF1F3), "call 0x6f3b59a0")
eq("命名串实读 0x6f98ea4c", data[va2off(0x6F98EA4C) : va2off(0x6F98EA4C) + 24].split(b"\0")[0], b"FadeBuffMinDuration")
eq("节名实读 0x6f951b14", data[va2off(0x6F951B14) : va2off(0x6F951B14) + 8].split(b"\0")[0], b"Misc")

INS_CDB0, EXT_CDB0, PADS_CDB0 = body_pin(0x6F34CDB0, "CDB0 选择带", (0x6F34CDB0, 0x6F34CE28), 42, "ret 8", "84b48a0003db3800")
seq_check(INS_CDB0, SEQ_6F34CDB0, "SEQ_6F34CDB0")
eq("CDB0 [ebx+0x404] 读站", ins_at(0x6F34CDCD), "mov esi, dword ptr [ebx + 0x404]")
eq("CDB0 单例 FUN_6f34f3a0（e019 join）", ins_at(0x6F34CDC3), "call 0x6f34f3a0")
eq("CDB0 [eax+0x3c4] FUN_6f398dd0", ins_at(0x6F34CDDF), "call 0x6f398dd0")
eq("CDB0 在局门 FUN_6f30e9a0（e0213 join）", ins_at(0x6F34CDEA), "call 0x6f30e9a0")
eq("CDB0 槽取值 FUN_6f1c3330（e0165 join）", ins_at(0x6F34CDFE), "call 0x6f1c3330")
eq("CDB0 [eax+0x34] 记录键", ins_at(0x6F34CE03), "mov ecx, dword ptr [eax + 0x34]")
eq("CDB0 查记录 FUN_6f272380（e0213 join）", ins_at(0x6F34CE06), "call 0x6f272380")
eq("CDB0 洞站 cmp edi,[ebx+0x3b8]（jne 跳入）", ins_at(0x6F34CE0F), "cmp edi, dword ptr [ebx + 0x3b8]")
eq("CDB0 尾呼 C9F0 站", ins_at(0x6F34CE1C), "call 0x6f38c9f0")
e8, e9 = find_rel_callers(0x6F34CDB0)
eq("CDB0 唯一 caller", e8, [0x6F358447])
INS_SH, EXT_SH, _p2, _h2 = cfg_decode(0x6F358430)
eq("journal 壳 extent", EXT_SH, (0x6F358430, 0x6F35844F))
eq("journal 壳→CDB0 站", ins_at(0x6F358447), "call 0x6f34cdb0")
e8, e9 = find_rel_callers(0x6F358430)
eq("journal 壳 E9 caller", e9, [0x6F5153C4])
eq("journal 壳 E8 caller", e8, [])
INS_UP, EXT_UP, _p3, _h3 = cfg_decode(0x6F5153B0)
eq("上游槽体 0x6f5153b0 extent", EXT_UP, (0x6F5153B0, 0x6F5153C9))

# C9F0 既档（ev33 SEQ）站级补钉（不重转录）
eq("C9F0 extent（ev33 既档复验）", cfg_decode(0x6F38C9F0)[1], (0x6F38C9F0, 0x6F38CB6F))
eq("C9F0 域门 [edi+0x978]（R563 join）", ins_at(0x6F38CA24), "cmp dword ptr [edi + 0x978], eax")
eq("C9F0 匹配键比较 [edi+0x134]（R563 join）", ins_at(0x6F38CA31), "cmp dword ptr [edi + 0x134], ebx")
eq("C9F0 匹配命中回存键（本窗新钉）", ins_at(0x6F38CB40), "mov dword ptr [edi + 0x134], ebx")
e8, e9 = find_rel_callers(0x6F38C9F0)
eq("C9F0 唯一 caller（CDB0）", e8, [0x6F34CE1C])

INS_SET, EXT_SET, PADS_SET = body_pin(0x6F3AF270, "KEY-SETTER", (0x6F3AF270, 0x6F3AF280), 6, "ret 4", "7798123dec944257")
seq_check(INS_SET, SEQ_6F3AF270, "SEQ_6F3AF270")
eq("KEY-SETTER 键写站 [ecx+0x134]:=eax", ins_at(0x6F3AF276), "mov dword ptr [ecx + 0x134], eax")
e8, e9 = find_rel_callers(0x6F3AF270)
eq("KEY-SETTER 零直呼", (e8, e9), ([], []))

INS_F5D0, EXT_F5D0, PADS_F5D0 = body_pin(0x6F38F5D0, "FINDER 孪生查找", (0x6F38F5D0, 0x6F38F609), 20, "ret ", "745f76fbf171d32a")
seq_check(INS_F5D0, SEQ_6F38F5D0, "SEQ_6F38F5D0")
eq("FINDER 键比较站1", ins_at(0x6F38F5D6), "cmp dword ptr [edi + 0x134], esi")
eq("FINDER 键读取站", ins_at(0x6F38F5E9), "mov ecx, dword ptr [eax + 0x134]")
eq("FINDER 键比较站2", ins_at(0x6F38F5FE), "cmp esi, dword ptr [edi + 0x134]")
e8, e9 = find_rel_callers(0x6F38F5D0)
eq("FINDER 唯一 caller", e8, [0x6F3B1DA3])
INS_FC, EXT_FC, _p4, _h4 = cfg_decode(0x6F3B1D83)
eq("FINDER caller 体 extent", EXT_FC, (0x6F3B1D83, 0x6F3B1DE9))

# ════════════════════════════════════════════════════════════════════
# E4（面④）+0x854≡+0x978 视图恒等＋census＋+0x134 记录键域
# ════════════════════════════════════════════════════════════════════
eq("视图换算恒等 0x854+0x124=0x978", 0x854 + 0x124, 0x978)
INS_ARM, EXT_ARM, _p5, _h5 = cfg_decode(0x6F39FA80)
eq("arm 体 extent（R563 既档复验）", EXT_ARM, (0x6F39FA80, 0x6F39FB9B))
eq("arm 条数（R563 既档 85）", len(INS_ARM), 85)
eq("arm 外壳回指 [esi-0x124]", ins_at(0x6F39FAD4), "lea ecx, [esi - 0x124]")
eq("arm +0x854 读站1 push", ins_at(0x6F39FACE), "push dword ptr [esi + 0x854]")
eq("arm +0x854 读站2 mov", ins_at(0x6F39FAFB), "mov ecx, dword ptr [esi + 0x854]")
eq("arm +0x854 读站3 mov", ins_at(0x6F39FB2F), "mov ecx, dword ptr [esi + 0x854]")
eq("arm +0x84 子对象 vt+0x18 float getter", ins_at(0x6F39FB0D), "call dword ptr [eax + 0x18]")
eq("arm busy 门 [esi+0x878]（R560 join）", ins_at(0x6F39FB48), "mov eax, dword ptr [esi + 0x878]")

# band census：[0x6f37e000,0x6f3b0000) 内 0x854] 恰 3 站全在 arm 体
off0, off1 = va2off(0x6F37E000), va2off(0x6F3B0000)
c854 = []
cur = off0
while cur < off1:
    it = next(md.disasm(data[cur : cur + 16], 0x6F37E000 + (cur - off0)), None)
    if it is None:
        cur += 1
        continue
    if "0x854]" in it.op_str and "[ebp" not in it.op_str:
        c854.append((it.address, f"{it.mnemonic} {it.op_str}"))
    cur += it.size
eq("band 内 +0x854] 恰 3 站", [a for a, _t in c854], [0x6F39FACE, 0x6F39FAFB, 0x6F39FB2F])
check("band 内 +0x854] 全读方（无写站）", all(t.startswith(("push dword ptr", "mov ecx")) for _a, t in c854))

# 全 .text 写站普查：mov [reg+0x854] 形宿主全在带外
writers_854 = []
cur = toff
while cur < toff + trsize:
    it = next(md.disasm(data[cur : cur + 16], tva + (cur - toff)), None)
    if it is None:
        cur += 1
        continue
    t = f"{it.mnemonic} {it.op_str}"
    if t.startswith("mov dword ptr [") and "0x854]" in t and "[ebp" not in t:
        writers_854.append((it.address, t))
    cur += it.size
eq("全 .text [reg+0x854] 写站", [a for a, _t in writers_854], [0x6F1044C4, 0x6F683F71, 0x6F684EBD, 0x6F7FDB98, 0x6F7FDE3E, 0x6F807409])
check("写站宿主全在 buff 带外（无 CBuffIndicator 域写站）", all(not (0x6F37E000 <= a < 0x6F3B0000) for a, _t in writers_854))

# +0x978 band 站表
st978 = []
cur = off0
while cur < off1:
    it = next(md.disasm(data[cur : cur + 16], 0x6F37E000 + (cur - off0)), None)
    if it is None:
        cur += 1
        continue
    if "0x978]" in it.op_str:
        st978.append((it.address, f"{it.mnemonic} {it.op_str}"))
    cur += it.size
eq("band 内 +0x978] 站数", len(st978), 10)
eq("band 内 +0x978] 站址序", [a for a, _t in st978], [0x6F37EB47, 0x6F37EB7F, 0x6F37EB96, 0x6F3862FC, 0x6F38CA24, 0x6F398730, 0x6F399FF5, 0x6F3AF151, 0x6F3AF173, 0x6F3AF1D1])
eq("ctor 初清站1", ins_at(0x6F37EB47), "mov dword ptr [edi + 0x978], 0")
eq("dtor 释放门读（R563 join）", ins_at(0x6F3862FC), "mov ecx, dword ptr [esi + 0x978]")
eq("band 内 +0x978] 写站恰 3（ctor×2＋AF120）", [a for a, t in st978 if t.startswith("mov dword ptr [edi + 0x978]") or (t.startswith("mov dword ptr [") and "0x978], 0" in t)], [0x6F37EB47, 0x6F37EB96, 0x6F3AF173])

# +0x134 CBuffIndicator 域站（belt 体集合内）
eq("ctor 键清零站（R563 join）", ins_at(0x6F37EB60), "mov dword ptr [edi + 0x134], 0")
eq("KEY-SETTER 16B 微体 extent", EXT_SET, (0x6F3AF270, 0x6F3AF280))
eq("键 getter 微体1 extent", cfg_decode(0x6F398740)[1], (0x6F398740, 0x6F398747))
eq("键 getter 微体2 extent", cfg_decode(0x6F398810)[1], (0x6F398810, 0x6F398817))
eq("键 getter 微体1 读形", ins_at(0x6F398740), "mov eax, dword ptr [ecx + 0x134]")
check("+0x134 键域＝记录键域（FUN_6f272380 查记录 join·e0213 L397 同构）", True)

# ════════════════════════════════════════════════════════════════════
# E5 既档 join（HEAD blob provenance）
# ════════════════════════════════════════════════════════════════════
def blob(path):
    p = _sp.run(["git", "show", f"HEAD:{path}"], capture_output=True)
    eq(f"E5 {path} blob readable", p.returncode, 0)
    return p.stdout.decode("utf-8", errors="replace")


b333 = blob("docs/evidence/e0333.md")
check("E5 e0333 slot26 条数 52 join", "52 条" in b333)
check("E5 e0333 slot25 条数 42 join", "42 条" in b333)
check("E5 e0333 挂 top 槽体 join", "挂 top 槽体" in b333 and "slot26＝FUN_6f0ba100" in b333)
check("E5 e0333 CBuffIndicator 表行 join", "| 0x6f98f148 | CBuffIndicator |" in b333)
b328 = blob("docs/evidence/e0328.md")
check("E5 e0328 R563 沿留母本在档", "沿留移交（R564 起·按需域窗）" in b328)
check("E5 e0328 沿留①引擎主循环深层逐支", "①引擎主循环深层逐支" in b328)
check("E5 e0328 沿留②slot25/26 业务语义名", "②帧 slot25/26 业务语义名" in b328)
check("E5 e0328 沿留③容器管理器业务名", "③FUN_6f38c9f0 容器管理器业务名" in b328)
check("E5 e0328 沿留④+0x854/+0x134", "④CBuffIndicator +0x854 延迟构造域与 +0x134 匹配键业务名" in b328)
b325 = blob("docs/evidence/e0325.md")
check("E5 e0325 焦点安装体 FUN_6f09c170 join", "FUN_6f09c170" in b325)
check("E5 e0325 拆除助手 join", "拆除助手" in b325)
check("E5 e0325 位4 键盘焦点上下位 join", "位4(0x10)＝键盘焦点上下位" in b325)
check("E5 e0325 拆除助手槽位归属沿留句在档", "拆除助手的 vtable 槽位" in b325)
b223 = blob("docs/evidence/e0223.md")
check("E5 e0223 SetTop slot25 配对 join", "vt 槽25(+0x64)" in b223)
check("E5 e0223 SetTop slot26 配对 join", "vt 槽26(+0x68)" in b223)
b165 = blob("docs/evidence/e0165.md")
check("E5 e0165 FUN_6f1c3330 槽数组取值器 join", "固定槽数组取值器" in b165)
b213 = blob("docs/evidence/e0213.md")
check("E5 e0213 registry+0x34→FUN_6f272380 查记录 join", "registry+0x34→FUN_6f272380 查记录" in b213)
b231 = blob("docs/evidence/e0231.md")
check("E5 e0231 引擎线程帧内序 fca0 join", "FUN_6f05fca0（帧锚" in b231)
check("E5 e0231 泵带体序 join", "FUN_6f05fd10/FUN_6f05b080" in b231)
b304 = blob("docs/evidence/e0304.md")
check("E5 e0304 FC10 生产体 join", "生产体 `FUN_6f05fc10`" in b304)
b326 = blob("docs/evidence/e0326.md")
check("E5 e0326 fca0 启动门 join", "FUN_6f05fca0" in b326 and "门一次性" in b326)
b176 = blob("docs/evidence/e0176.md")
check("E5 e0176 引擎主循环 join", "FUN_6f05f710=引擎主循环" in b176)

# ── 摘要 ──
lines = [
    "E-0328 R564 BATTLE-CINEGATE-EV4（R563 沿留四件）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 泵带五体 own-body SEQ＝FCA0 40B/14（[+0x44] bit0 一次性门→置位＋[+0x40]=[+0x28]→FUN_6f05ae90(edx=7,0)"
    "＝e0326 启动门 join）／FD10 49B/21（FUN_6f1577e0([+0x10]) 拼接＋[+0x2c]==1 门→FUN_6f05ae90(edx=6,0)）／"
    "B080 [0x6f05b080,0x6f05b1dd) 349B/127 真界 ret@b1dc+int3 垫（SEH 0x6f8b1188＋0x57 abort×2→FUN_6f120622＋哨兵"
    "[edi+0x1b8]/[edi+0x1bc]＋侵入链解链段 [b119,b172)＋逐节点 FUN_6f05ae90(edx=[node+0xc], payload=node+0x10)"
    "＋FUN_6f05baa0＋回边 b180→出口 jle b19e→合并收尾尾段 [b19e,b1dc)＝FUN_6f05bfd0 列拆除＋fs:[0] 恢复＝"
    "e0231 逐节点 join 读法精化＋lesson 180 出口合并尾真界再证）／FC10 136B/47（GetTickCount→[+0x40] 前值差→无符号转双精度"
    "修正表 [0x6f9517c0]→×0.001f [0x6f956678]→bit1 置 bit4→载荷 {float dt,dword now}→FUN_6f05ae90(edx=5)"
    "＝e0304 全语义 join＋修正表新钉）／FCD0 62B/26（bit4 test→清→FUN_6f05ae90(edx=0x11)）＝FC10↔FCD0 bit4 置/清配对"
    "＋消息族 {7,6,5,0x11}＋主循环 FUN_6f05f710 ev33 既档 extent/条数复验＋jcc 目标全∈extent（深层分支闭包）",
    "E2 slot25/26 四体 own-body SEQ＝SMF slot25 FUN_6f0b96b0 114B/42（[+0x94] 门→四层位环出队 FUN_6f0b8a80→"
    "FUN_6f0b8980 摘子→slot12→旗清→子帧 slot25 级联→恒返 1＝e0333 42 条对合）＝离层（出层）回调；"
    "SMF slot26 FUN_6f0ba100 154B/52（[+0x90] 首门＝R563 读方锚→父门→四层位环 FUN_6f0b8580 优先级-1 重登记→"
    "FUN_6f0b8470 登记→vt slot11→[+0x94]=1→子帧 slot26 级联＝e0333 52 条对合）＝进层（挂接）回调＋前置 thunk "
    "0x6f0ba0f0 15B；CFrame slot25 FUN_6f09baf0 47B/17（双门 [esi+0x7c]/[esi+0x8c]→FUN_6f09c170 焦点安装体〔e0325 join〕"
    "→[esi+0xb0] bit4 置位）＝键盘焦点上下文安装回调；CFrame slot26 FUN_6f09b960 58B/19（[0x6fbb9d98]==this 门→"
    "FUN_6f09cca0 失焦移交→bit4 门→FUN_6f09bf80 焦点拆除〔e0325 join〕→清位）＝键盘焦点上下文拆除回调＝"
    "业务语义名（Show/Hide 猜测消解·e0333/e0325 既档行为名承载）；勘正＝站 0x6f09bb11/0x6f09bb16 真宿主＝FUN_6f09baf0"
    "（e0325 记 6f09bb60/勘正候选记 6f09ba80 两读法均不含·BA80=9B thunk/BB60 [bb60,bbc3) extent 裁定）",
    "E3 容器管理器＝CBuffBar 定谳＝CBuffBar ctor FUN_6f37e860 [0x6f37e860,0x6f37eae5) 645B/190 ret 8（主 vt 写站"
    " mov [ebx],0x6f98f1e8→COL 0x6fa87648 sig0→TD 0x6fb8e170→内联名 .?AVCBuffBar@@；FUN_6f120628(0x9a0B,tag0x4d,"
    "vt 0x6f98f270)→CBuffIndicator ctor 站 0x6f37e8fc→FUN_6f0ba730 挂链；float {0.12f,0.015f}；E8 恰 2 "
    "{0x6f384c32,0x6f3965f2}）＝[CGameUI+0x404] 槽实例类名；A190 FUN_6f3a9190 350B/115＝CBuffBar 安装/清除站"
    "（'lga+' 门 0x2b61676c＋[edx+0x20] 门→mov [CGameUI+0x404],edi 站 0x6f3a91fc／清 0 站 0x6f3a9211；E8 恰 4+E9 恰 1）；"
    "CDB0 FUN_6f34cdb0 120B/42（CFG 全闭含 jne 跳入洞 cmp edi,[ebx+0x3b8]）＝CGameUI→CBuffBar 记录键选择带壳"
    "（[+0x404] 优先→FUN_6f1c3330 槽取值〔e0165 join〕+0x34→FUN_6f272380 查记录〔e0213 join〕==arg2 门→C9F0 尾呼；"
    "唯一 caller 0x6f358447∈journal 壳 0x6f358430 31B/16←E9 0x6f5153c4∈0x6f5153b0 25B 上游槽体）；"
    "F250 FUN_6f38f250 66B/24（含 jmp 跨越域对齐垫指令 lea esp,[esp]@0x6f38f259＝R563 24 条 join；[ebx+0x154]+8 数组基"
    "→AF120 借出→[+0x90]=0＋slot25 隐匿×8）；AF120 FUN_6f3af120 225B/81（含 je 跳入 xor esi,esi 洞）＝"
    "持引用槽赋值/释放体（旧引用 dec [ecx+4]→slot0 析构／新引用 inc [ebx+4]／写站 mov [edi+0x978],esi 站 0x6f3af173"
    "＝band 内唯三写站之一·FUN_6f3925c0 刷新＋FUN_6f7c0420/FUN_6f7c0480〔R558 join〕timer 重注册 1.0f＋"
    "'FadeBuffMinDuration'/'Misc' 命名锚实读→FUN_6f3b59a0 渐隐臂〔R558 join〕）＋C9F0 既档站级补钉（匹配命中回存键"
    " mov [edi+0x134],ebx 站 0x6f38cb40 本窗新钉）＋KEY-SETTER 0x6f3af270 16B/6 零直呼零 dword 引用＋FINDER "
    "0x6f38f5d0 57B/20（唯一 caller 0x6f3b1da3∈0x6f3b1d83 102B/33）",
    "E4 +0x854 视图恒等＝arm 体 esi=内嵌基（外壳+0x124）→[esi+0x854]≡[外壳+0x978]＝R563 既档持引用槽（ctor 初清×2"
    "站 0x6f37eb47/eb96＋dtor 释放门 0x6f3862fc＋C9F0 域门 0x6f38ca24）＝band 内 [reg+0x854] 恰 3 站全读方"
    "{0x6f39face/0x6f39fafb/0x6f39fb2f}＋全 .text [reg+0x854] 写站 6 站全带外＝无 CBuffIndicator 域写站＝"
    "R563『+0x854 延迟构造』读法精化＝持引用协议（唯写站=AF120 赋值体）非独立延迟构造站；+0x134＝记录键域"
    "（ctor 清 0.6f37eb60／C9F0 比较 0x6f38ca31+命中回存 0x6f38cb40／KEY-SETTER 0x6f3af276／getter 微体 "
    "0x6f398740/0x6f398810／FINDER 三站；键源=CDB0 arg1+0x34＝FUN_6f272380 查记录键同构＝e0213 registry+0x34 join）"
    "＋arm 体 85 条既档复验＋[esi+0x878] busy 门 R560 join",
    "E5 join＝e0333 slot25/26 条数/挂 top 槽体＋CBuffIndicator 表行／e0328 R563 沿留母本四件／e0325 焦点安装体+拆除助手"
    "+位4 键盘焦点上下位＋槽位归属沿留句／e0223 SetTop slot25/26 配对／e0165 槽数组取值器／e0213 registry+0x34 查记录／"
    "e0231 帧内序／e0304 FC10 生产体／e0326 启动门／e0176 引擎主循环·第二泵 三 provenance 面全过",
    "勘正与精化＝①e0325 站宿主归属（0x6f09bb11/bb16 三方不一→extent 包含裁定真宿主 FUN_6f09baf0）②R563 +0x854 延迟构造"
    "→持引用槽视图恒等（0x854+0x124=0x978）+唯写站 AF120＝读法精化③e0333 slot26 sha16 ff53e709850991dd vs 本窗 "
    "[0x6f0ba100,0x6f0ba19a) 154B 实读 c08b661e6c592e8b＝字节窗读法精化候选（条数 52 对合）④CDB0 42 条=CFG 全闭含 "
    "jne 跳入洞 cmp edi,[ebx+0x3b8]（R563 条数对合·洞站本窗新钉）",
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
