# -*- coding: utf-8 -*-
"""probe_e0328_smfwrite_ev36.py -- E-0328 R573 取证窗（BATTLE-CINEWIRE-EV5）：
R570 沿留移交①②③④域窗清账＝①28 站接收者通道深归属（THIS-DIRECT 14/THIS-ENTRY-REG 4/MEMBER-CHAIN 8/
GLOBAL 1/ARRAY-INDEX 1 五通道谱＋接收者类=宿主类 3 站闭合）②FUN_6f2e7a00 入场包装 own-body 87 条
（惰性建→ctor→槽位装配 ±0.1176f→0x6f2ee020 装载尾调·callers 恰 2）③0x6f39f920 宿主归属（E8 恰 1＝
case0xd 臂·非 vt）＋[ecx+0x730] 域全谱（模式 setter 241 条＋清零写方 379 条＋census 21 站）④0x6f0bf4f0
=CControl::slot66（E8 11/E9 2/dword 42 全 vt 槽＝42 类继承扇出全表）＋0x6f0b4230=CPopupMenu::slot66
分体定谳（勘正 R570 extent·vt 双绑定含 CGluePopupMenuWar3 新类首钉）。
零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-smfwrite-ev36.txt。
"""
import hashlib
import json
import struct
import sys
import re

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-smfwrite-ev36.txt"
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
    if len(ins) != len(want):
        check(f"{name} 条数 {len(ins)} vs {len(want)}", False)
        return
    bad = [
        (i, g, w)
        for i, (g, w) in enumerate(zip(ins, want))
        if (g[0], g[1], g[2]) != (w[0], w[1], w[2])
    ]
    check(f"{name} 全元组对拍（{len(ins)} 条·首错@{bad[0][0] if bad else '无'}）", not bad)


# ── PE 直读基建 ──
data = open(GAME, "rb").read()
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
    raise SystemExit(f"VA {va:#x} not in section")


def rd(va, n):
    o = va2off(va)
    return data[o : o + n]


def dword(va):
    return struct.unpack("<I", rd(va, 4))[0]


def cstr(va, maxn=128):
    b = rd(va, maxn)
    i = b.find(b"\0")
    return b[: i if i >= 0 else maxn].decode("utf-8", "replace")


tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
traw_off = next(r for nm, sv, vs, r, rs in secs if nm == ".text")
traw = data[traw_off:]
trsize = next(rs for nm, sv, vs, r, rs in secs if nm == ".text")

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9", b"\x57\x8b\xf9", b"\x56\x8b\xf2")


def disasm(va, maxb=16384):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            k = off + it.address - va + it.size
            nxt = data[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] in PROLOGUES:
                break
    return ins


def disasm_cc(va, maxb=4096):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            k = off + it.address - va + it.size
            nxt = data[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] in PROLOGUES:
                break
    return ins


def rel_callers(target):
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


def dword_refs_all(va):
    out = []
    needle = struct.pack("<I", va)
    for nm, sva, vs, raw, rs in secs:
        blob = data[raw : raw + rs]
        p = blob.find(needle)
        while p >= 0:
            out.append((nm, sva + p))
            p = blob.find(needle, p + 1)
    return out


def col_name(vtbase):
    try:
        colp = dword(vtbase - 4)
        if dword(colp) != 0:
            return None
        td = dword(colp + 12)
        return cstr(td + 8)
    except SystemExit:
        return None


def host_entry(st, back=0x800):
    off = va2off(st)
    for p in range(off - 1, max(traw_off, off - back), -1):
        if data[p : p + 3] in PROLOGUES:
            return tva + (p - traw_off)
    return None


def body_cc(st, back=0x900):
    off = va2off(st)
    p = off - 1
    while p > off - back:
        if data[p] == 0xCC:
            q = p
            while q > off - back and data[q] == 0xCC:
                q -= 1
            blk = tva + (q + 1 - traw_off)
            ins = disasm_cc(blk)
            if any(a == st for a, _, _ in ins):
                return ins
        p -= 1
    return None


def one(va, n=16):
    o = va2off(va)
    it = next(md.disasm(data[o : o + n], va))
    return (it.address, it.size, f"{it.mnemonic} {it.op_str}")


eq("S0 Game.dll sha256", hashlib.sha256(data).hexdigest(), EXPECT_GAME_SHA)

ENTRY87_SEQ = [
    (0x6f2e7a00, 1, 'push ebp'),
    (0x6f2e7a01, 2, 'mov ebp, esp'),
    (0x6f2e7a03, 2, 'push -1'),
    (0x6f2e7a05, 5, 'push 0x6f8d39a1'),
    (0x6f2e7a0a, 6, 'mov eax, dword ptr fs:[0]'),
    (0x6f2e7a10, 1, 'push eax'),
    (0x6f2e7a11, 3, 'sub esp, 0xc'),
    (0x6f2e7a14, 1, 'push ebx'),
    (0x6f2e7a15, 1, 'push esi'),
    (0x6f2e7a16, 1, 'push edi'),
    (0x6f2e7a17, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f2e7a1c, 2, 'xor eax, ebp'),
    (0x6f2e7a1e, 1, 'push eax'),
    (0x6f2e7a1f, 3, 'lea eax, [ebp - 0xc]'),
    (0x6f2e7a22, 6, 'mov dword ptr fs:[0], eax'),
    (0x6f2e7a28, 3, 'mov dword ptr [ebp - 0x10], edx'),
    (0x6f2e7a2b, 2, 'mov ebx, ecx'),
    (0x6f2e7a2d, 2, 'test ebx, ebx'),
    (0x6f2e7a2f, 2, 'jne 0x6f2e7a45'),
    (0x6f2e7a31, 2, 'xor eax, eax'),
    (0x6f2e7a33, 3, 'mov ecx, dword ptr [ebp - 0xc]'),
    (0x6f2e7a36, 7, 'mov dword ptr fs:[0], ecx'),
    (0x6f2e7a3d, 1, 'pop ecx'),
    (0x6f2e7a3e, 1, 'pop edi'),
    (0x6f2e7a3f, 1, 'pop esi'),
    (0x6f2e7a40, 1, 'pop ebx'),
    (0x6f2e7a41, 2, 'mov esp, ebp'),
    (0x6f2e7a43, 1, 'pop ebp'),
    (0x6f2e7a44, 1, 'ret '),
    (0x6f2e7a45, 5, 'call 0x6f2c0920'),
    (0x6f2e7a4a, 2, 'mov edi, eax'),
    (0x6f2e7a4c, 7, 'cmp dword ptr [edi + 0x1a8], 0'),
    (0x6f2e7a53, 6, 'jne 0x6f2e7aed'),
    (0x6f2e7a59, 2, 'push 0'),
    (0x6f2e7a5b, 5, 'push 0x16e'),
    (0x6f2e7a60, 5, 'push 0x6f984cd0'),
    (0x6f2e7a65, 5, 'push 0x3ec'),
    (0x6f2e7a6a, 5, 'call 0x6f120628'),
    (0x6f2e7a6f, 3, 'mov dword ptr [ebp - 0x14], eax'),
    (0x6f2e7a72, 3, 'mov dword ptr [ebp - 0x18], eax'),
    (0x6f2e7a75, 7, 'mov dword ptr [ebp - 4], 0'),
    (0x6f2e7a7c, 2, 'test eax, eax'),
    (0x6f2e7a7e, 2, 'je 0x6f2e7a8a'),
    (0x6f2e7a80, 1, 'push edi'),
    (0x6f2e7a81, 2, 'mov ecx, eax'),
    (0x6f2e7a83, 5, 'call 0x6f2a81b0'),
    (0x6f2e7a88, 2, 'jmp 0x6f2e7a8c'),
    (0x6f2e7a8a, 2, 'xor eax, eax'),
    (0x6f2e7a8c, 2, 'push 1'),
    (0x6f2e7a8e, 3, 'sub esp, 8'),
    (0x6f2e7a91, 7, 'mov dword ptr [ebp - 4], 0xffffffff'),
    (0x6f2e7a98, 6, 'lea esi, [edi + 0xb4]'),
    (0x6f2e7a9e, 6, 'mov dword ptr [edi + 0x1a8], eax'),
    (0x6f2e7aa4, 6, 'lea ecx, [eax + 0xb4]'),
    (0x6f2e7aaa, 8, 'mov dword ptr [esp + 4], 0x3df33333'),
    (0x6f2e7ab2, 7, 'mov dword ptr [esp], 0'),
    (0x6f2e7ab9, 2, 'push 6'),
    (0x6f2e7abb, 1, 'push esi'),
    (0x6f2e7abc, 2, 'push 6'),
    (0x6f2e7abe, 5, 'call 0x6f0bd8a0'),
    (0x6f2e7ac3, 6, 'mov ecx, dword ptr [edi + 0x1a8]'),
    (0x6f2e7ac9, 2, 'push 1'),
    (0x6f2e7acb, 3, 'sub esp, 8'),
    (0x6f2e7ace, 6, 'add ecx, 0xb4'),
    (0x6f2e7ad4, 8, 'mov dword ptr [esp + 4], 0xbdf33333'),
    (0x6f2e7adc, 7, 'mov dword ptr [esp], 0'),
    (0x6f2e7ae3, 2, 'push 2'),
    (0x6f2e7ae5, 1, 'push esi'),
    (0x6f2e7ae6, 2, 'push 2'),
    (0x6f2e7ae8, 5, 'call 0x6f0bd8a0'),
    (0x6f2e7aed, 2, 'mov eax, dword ptr [edi]'),
    (0x6f2e7aef, 2, 'mov ecx, edi'),
    (0x6f2e7af1, 2, 'push 1'),
    (0x6f2e7af3, 3, 'call dword ptr [eax + 0x18]'),
    (0x6f2e7af6, 3, 'push dword ptr [ebp - 0x10]'),
    (0x6f2e7af9, 6, 'mov ecx, dword ptr [edi + 0x1a8]'),
    (0x6f2e7aff, 1, 'push ebx'),
    (0x6f2e7b00, 5, 'call 0x6f2ee020'),
    (0x6f2e7b05, 3, 'mov ecx, dword ptr [ebp - 0xc]'),
    (0x6f2e7b08, 7, 'mov dword ptr fs:[0], ecx'),
    (0x6f2e7b0f, 1, 'pop ecx'),
    (0x6f2e7b10, 1, 'pop edi'),
    (0x6f2e7b11, 1, 'pop esi'),
    (0x6f2e7b12, 1, 'pop ebx'),
    (0x6f2e7b13, 2, 'mov esp, ebp'),
    (0x6f2e7b15, 1, 'pop ebp'),
    (0x6f2e7b16, 1, 'ret '),
]

SETIDX46_SEQ = [
    (0x6f0b41a0, 1, 'push ebp'),
    (0x6f0b41a1, 2, 'mov ebp, esp'),
    (0x6f0b41a3, 3, 'mov eax, dword ptr [ebp + 8]'),
    (0x6f0b41a6, 1, 'push esi'),
    (0x6f0b41a7, 2, 'mov esi, ecx'),
    (0x6f0b41a9, 1, 'push eax'),
    (0x6f0b41aa, 6, 'mov ecx, dword ptr [esi + 0x1ec]'),
    (0x6f0b41b0, 6, 'mov dword ptr [esi + 0x1f0], eax'),
    (0x6f0b41b6, 5, 'call 0x6f0b36e0'),
    (0x6f0b41bb, 5, 'push 0x100'),
    (0x6f0b41c0, 2, 'mov ecx, esi'),
    (0x6f0b41c2, 5, 'call 0x6f0be380'),
    (0x6f0b41c7, 2, 'test eax, eax'),
    (0x6f0b41c9, 2, 'jne 0x6f0b422b'),
    (0x6f0b41cb, 6, 'mov eax, dword ptr [esi + 0x1f0]'),
    (0x6f0b41d1, 3, 'cmp eax, -1'),
    (0x6f0b41d4, 2, 'jne 0x6f0b41f2'),
    (0x6f0b41d6, 6, 'mov ecx, dword ptr [esi + 0x1e4]'),
    (0x6f0b41dc, 5, 'push 0x6f950d90'),
    (0x6f0b41e1, 5, 'call 0x6f0b2470'),
    (0x6f0b41e6, 2, 'mov ecx, eax'),
    (0x6f0b41e8, 5, 'call 0x6f0aa130'),
    (0x6f0b41ed, 1, 'pop esi'),
    (0x6f0b41ee, 1, 'pop ebp'),
    (0x6f0b41ef, 3, 'ret 4'),
    (0x6f0b41f2, 6, 'mov ecx, dword ptr [esi + 0x1ec]'),
    (0x6f0b41f8, 1, 'push edi'),
    (0x6f0b41f9, 1, 'push eax'),
    (0x6f0b41fa, 5, 'call 0x6f0b32f0'),
    (0x6f0b41ff, 6, 'mov ecx, dword ptr [esi + 0x1e4]'),
    (0x6f0b4205, 2, 'mov edi, eax'),
    (0x6f0b4207, 1, 'push edi'),
    (0x6f0b4208, 5, 'call 0x6f0b2470'),
    (0x6f0b420d, 2, 'mov ecx, eax'),
    (0x6f0b420f, 5, 'call 0x6f0aa130'),
    (0x6f0b4214, 2, 'test edi, edi'),
    (0x6f0b4216, 2, 'je 0x6f0b422a'),
    (0x6f0b4218, 2, 'push 0'),
    (0x6f0b421a, 5, 'push 0xaf'),
    (0x6f0b421f, 5, 'push 0x6f95c490'),
    (0x6f0b4224, 1, 'push edi'),
    (0x6f0b4225, 5, 'call 0x6f1205ce'),
    (0x6f0b422a, 1, 'pop edi'),
    (0x6f0b422b, 1, 'pop esi'),
    (0x6f0b422c, 1, 'pop ebp'),
    (0x6f0b422d, 3, 'ret 4'),
]

POPUP66_SEQ = [
    (0x6f0b4230, 1, 'push esi'),
    (0x6f0b4231, 2, 'push 1'),
    (0x6f0b4233, 2, 'mov esi, ecx'),
    (0x6f0b4235, 5, 'call 0x6f0be360'),
    (0x6f0b423a, 2, 'test eax, eax'),
    (0x6f0b423c, 2, 'jne 0x6f0b425b'),
    (0x6f0b423e, 2, 'mov ecx, esi'),
    (0x6f0b4240, 5, 'call 0x6f0b3f80'),
    (0x6f0b4245, 6, 'mov ecx, dword ptr [esi + 0x1e8]'),
    (0x6f0b424b, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f0b424d, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f0b4253, 2, 'mov ecx, esi'),
    (0x6f0b4255, 1, 'pop esi'),
    (0x6f0b4256, 5, 'jmp 0x6f0bf4f0'),
    (0x6f0b425b, 6, 'mov ecx, dword ptr [esi + 0x1e8]'),
    (0x6f0b4261, 7, 'test byte ptr [ecx + 0xb0], 3'),
    (0x6f0b4268, 2, 'je 0x6f0b4272'),
    (0x6f0b426a, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f0b426c, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f0b4272, 2, 'mov ecx, esi'),
    (0x6f0b4274, 1, 'pop esi'),
    (0x6f0b4275, 5, 'jmp 0x6f0bf4f0'),
]

MICRO9_SEQ = [
    (0x6f39f920, 6, 'mov eax, dword ptr [ecx + 0x730]'),
    (0x6f39f926, 1, 'dec eax'),
    (0x6f39f927, 2, 'je 0x6f39f934'),
    (0x6f39f929, 1, 'dec eax'),
    (0x6f39f92a, 2, 'je 0x6f39f92f'),
    (0x6f39f92c, 2, 'xor eax, eax'),
    (0x6f39f92e, 1, 'ret '),
    (0x6f39f92f, 5, 'jmp 0x6f3a4a10'),
    (0x6f39f934, 5, 'jmp 0x6f3a5a10'),
]

MODESET241_SEQ = [
    (0x6f3b23a0, 1, 'push ebp'),
    (0x6f3b23a1, 2, 'mov ebp, esp'),
    (0x6f3b23a3, 1, 'push esi'),
    (0x6f3b23a4, 2, 'mov esi, ecx'),
    (0x6f3b23a6, 1, 'push edi'),
    (0x6f3b23a7, 3, 'mov edi, dword ptr [ebp + 8]'),
    (0x6f3b23aa, 6, 'mov eax, dword ptr [esi + 0x730]'),
    (0x6f3b23b0, 2, 'cmp edi, eax'),
    (0x6f3b23b2, 6, 'je 0x6f3b2738'),
    (0x6f3b23b8, 2, 'test eax, eax'),
    (0x6f3b23ba, 2, 'jne 0x6f3b23ee'),
    (0x6f3b23bc, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b23c2, 6, 'add ecx, 0xb4'),
    (0x6f3b23c8, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b23ca, 3, 'mov eax, dword ptr [eax + 0x18]'),
    (0x6f3b23cd, 2, 'call eax'),
    (0x6f3b23cf, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b23d5, 6, 'add ecx, 0xb4'),
    (0x6f3b23db, 6, 'fstp dword ptr [esi + 0x5b8]'),
    (0x6f3b23e1, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b23e3, 3, 'mov eax, dword ptr [eax + 0x1c]'),
    (0x6f3b23e6, 2, 'call eax'),
    (0x6f3b23e8, 6, 'fstp dword ptr [esi + 0x5bc]'),
    (0x6f3b23ee, 6, 'mov ecx, dword ptr [esi + 0x5a4]'),
    (0x6f3b23f4, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b23f6, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b23fc, 6, 'mov ecx, dword ptr [esi + 0x5a8]'),
    (0x6f3b2402, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2404, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b240a, 6, 'mov ecx, dword ptr [esi + 0x5ac]'),
    (0x6f3b2410, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2412, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b2418, 6, 'mov ecx, dword ptr [esi + 0x5b0]'),
    (0x6f3b241e, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2420, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b2426, 6, 'mov ecx, dword ptr [esi + 0x5b4]'),
    (0x6f3b242c, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b242e, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b2434, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b243a, 2, 'push 1'),
    (0x6f3b243c, 2, 'push -1'),
    (0x6f3b243e, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2440, 6, 'call dword ptr [eax + 0x14c]'),
    (0x6f3b2446, 3, 'cmp edi, 4'),
    (0x6f3b2449, 6, 'ja 0x6f3b2732'),
    (0x6f3b244f, 7, 'jmp dword ptr [edi*4 + 0x6f3b2740]'),
    (0x6f3b2456, 8, 'movss xmm0, dword ptr [esi + 0x5b8]'),
    (0x6f3b245e, 1, 'push ecx'),
    (0x6f3b245f, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b2465, 6, 'add ecx, 0xb4'),
    (0x6f3b246b, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b2470, 5, 'call 0x6f0bd960'),
    (0x6f3b2475, 8, 'movss xmm0, dword ptr [esi + 0x5bc]'),
    (0x6f3b247d, 1, 'push ecx'),
    (0x6f3b247e, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b2484, 6, 'add ecx, 0xb4'),
    (0x6f3b248a, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b248f, 5, 'call 0x6f0bd7c0'),
    (0x6f3b2494, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b249a, 1, 'pop edi'),
    (0x6f3b249b, 1, 'pop esi'),
    (0x6f3b249c, 1, 'pop ebp'),
    (0x6f3b249d, 3, 'ret 4'),
    (0x6f3b24a0, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b24a6, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b24a8, 6, 'call dword ptr [eax + 0x12c]'),
    (0x6f3b24ae, 8, 'movss xmm0, dword ptr [0x6fbe6e14]'),
    (0x6f3b24b6, 1, 'push ecx'),
    (0x6f3b24b7, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b24bd, 6, 'add ecx, 0xb4'),
    (0x6f3b24c3, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b24c8, 5, 'call 0x6f0bd960'),
    (0x6f3b24cd, 8, 'movss xmm0, dword ptr [0x6fbe6e18]'),
    (0x6f3b24d5, 1, 'push ecx'),
    (0x6f3b24d6, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b24dc, 6, 'add ecx, 0xb4'),
    (0x6f3b24e2, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b24e7, 5, 'call 0x6f0bd7c0'),
    (0x6f3b24ec, 6, 'mov ecx, dword ptr [esi + 0x5ac]'),
    (0x6f3b24f2, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b24f4, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b24fa, 6, 'mov ecx, dword ptr [esi + 0x5a4]'),
    (0x6f3b2500, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2502, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b2508, 6, 'mov ecx, dword ptr [esi + 0x5ec]'),
    (0x6f3b250e, 2, 'push 1'),
    (0x6f3b2510, 5, 'push 0x6f950d90'),
    (0x6f3b2515, 5, 'call 0x6f0b0450'),
    (0x6f3b251a, 2, 'push 0'),
    (0x6f3b251c, 1, 'push esi'),
    (0x6f3b251d, 2, 'push 0xf'),
    (0x6f3b251f, 1, 'push ecx'),
    (0x6f3b2520, 6, 'lea ecx, [esi + 0x584]'),
    (0x6f3b2526, 7, 'mov dword ptr [esp], 0x3c23d70a'),
    (0x6f3b252d, 5, 'call 0x6f7c0480'),
    (0x6f3b2532, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2538, 5, 'mov edx, 0x6f9909e4'),
    (0x6f3b253d, 2, 'push 0'),
    (0x6f3b253f, 5, 'call 0x6f02a380'),
    (0x6f3b2544, 6, 'mov ecx, dword ptr [esi + 0x5c4]'),
    (0x6f3b254a, 2, 'mov edx, eax'),
    (0x6f3b254c, 5, 'call 0x6f09c760'),
    (0x6f3b2551, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2557, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b255c, 2, 'push 0'),
    (0x6f3b255e, 5, 'call 0x6f02a380'),
    (0x6f3b2563, 6, 'mov ecx, dword ptr [esi + 0x5c8]'),
    (0x6f3b2569, 2, 'mov edx, eax'),
    (0x6f3b256b, 5, 'call 0x6f09c760'),
    (0x6f3b2570, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b2576, 1, 'pop edi'),
    (0x6f3b2577, 1, 'pop esi'),
    (0x6f3b2578, 1, 'pop ebp'),
    (0x6f3b2579, 3, 'ret 4'),
    (0x6f3b257c, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b2582, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2584, 6, 'call dword ptr [eax + 0x12c]'),
    (0x6f3b258a, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b2590, 2, 'push 0'),
    (0x6f3b2592, 2, 'push -1'),
    (0x6f3b2594, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2596, 6, 'call dword ptr [eax + 0x14c]'),
    (0x6f3b259c, 6, 'mov ecx, dword ptr [esi + 0x5cc]'),
    (0x6f3b25a2, 2, 'push 0'),
    (0x6f3b25a4, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b25a6, 6, 'call dword ptr [eax + 0x10c]'),
    (0x6f3b25ac, 8, 'movss xmm0, dword ptr [0x6fbe6e14]'),
    (0x6f3b25b4, 1, 'push ecx'),
    (0x6f3b25b5, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b25bb, 6, 'add ecx, 0xb4'),
    (0x6f3b25c1, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b25c6, 5, 'call 0x6f0bd960'),
    (0x6f3b25cb, 8, 'movss xmm0, dword ptr [0x6fbe6e18]'),
    (0x6f3b25d3, 1, 'push ecx'),
    (0x6f3b25d4, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b25da, 6, 'add ecx, 0xb4'),
    (0x6f3b25e0, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b25e5, 5, 'call 0x6f0bd7c0'),
    (0x6f3b25ea, 6, 'mov ecx, dword ptr [esi + 0x5ac]'),
    (0x6f3b25f0, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b25f2, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b25f8, 6, 'mov ecx, dword ptr [esi + 0x5a8]'),
    (0x6f3b25fe, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2600, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b2606, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b260c, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b2611, 2, 'push 0'),
    (0x6f3b2613, 5, 'call 0x6f02a380'),
    (0x6f3b2618, 6, 'mov ecx, dword ptr [esi + 0x5d0]'),
    (0x6f3b261e, 2, 'mov edx, eax'),
    (0x6f3b2620, 5, 'call 0x6f09c760'),
    (0x6f3b2625, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b262b, 1, 'pop edi'),
    (0x6f3b262c, 1, 'pop esi'),
    (0x6f3b262d, 1, 'pop ebp'),
    (0x6f3b262e, 3, 'ret 4'),
    (0x6f3b2631, 8, 'movss xmm0, dword ptr [0x6fbe6e24]'),
    (0x6f3b2639, 1, 'push ecx'),
    (0x6f3b263a, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b2640, 6, 'add ecx, 0xb4'),
    (0x6f3b2646, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b264b, 5, 'call 0x6f0bd960'),
    (0x6f3b2650, 8, 'movss xmm0, dword ptr [0x6fbe6e28]'),
    (0x6f3b2658, 1, 'push ecx'),
    (0x6f3b2659, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b265f, 6, 'add ecx, 0xb4'),
    (0x6f3b2665, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b266a, 5, 'call 0x6f0bd7c0'),
    (0x6f3b266f, 6, 'mov ecx, dword ptr [esi + 0x5b4]'),
    (0x6f3b2675, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2677, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b267d, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2683, 5, 'mov edx, 0x6f9909e4'),
    (0x6f3b2688, 2, 'push 0'),
    (0x6f3b268a, 5, 'call 0x6f02a380'),
    (0x6f3b268f, 6, 'mov ecx, dword ptr [esi + 0x5dc]'),
    (0x6f3b2695, 2, 'mov edx, eax'),
    (0x6f3b2697, 5, 'call 0x6f09c760'),
    (0x6f3b269c, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b26a2, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b26a7, 2, 'push 0'),
    (0x6f3b26a9, 5, 'call 0x6f02a380'),
    (0x6f3b26ae, 6, 'mov ecx, dword ptr [esi + 0x5e0]'),
    (0x6f3b26b4, 2, 'mov edx, eax'),
    (0x6f3b26b6, 5, 'call 0x6f09c760'),
    (0x6f3b26bb, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b26c1, 1, 'pop edi'),
    (0x6f3b26c2, 1, 'pop esi'),
    (0x6f3b26c3, 1, 'pop ebp'),
    (0x6f3b26c4, 3, 'ret 4'),
    (0x6f3b26c7, 8, 'movss xmm0, dword ptr [0x6fbe6e1c]'),
    (0x6f3b26cf, 1, 'push ecx'),
    (0x6f3b26d0, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b26d6, 6, 'add ecx, 0xb4'),
    (0x6f3b26dc, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b26e1, 5, 'call 0x6f0bd960'),
    (0x6f3b26e6, 8, 'movss xmm0, dword ptr [0x6fbe6e20]'),
    (0x6f3b26ee, 1, 'push ecx'),
    (0x6f3b26ef, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b26f5, 6, 'add ecx, 0xb4'),
    (0x6f3b26fb, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b2700, 5, 'call 0x6f0bd7c0'),
    (0x6f3b2705, 6, 'mov ecx, dword ptr [esi + 0x5b0]'),
    (0x6f3b270b, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b270d, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b2713, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2719, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b271e, 2, 'push 0'),
    (0x6f3b2720, 5, 'call 0x6f02a380'),
    (0x6f3b2725, 6, 'mov ecx, dword ptr [esi + 0x5d8]'),
    (0x6f3b272b, 2, 'mov edx, eax'),
    (0x6f3b272d, 5, 'call 0x6f09c760'),
    (0x6f3b2732, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b2738, 1, 'pop edi'),
    (0x6f3b2739, 1, 'pop esi'),
    (0x6f3b273a, 1, 'pop ebp'),
    (0x6f3b273b, 3, 'ret 4'),
    (0x6f3b273e, 2, 'mov edi, edi'),
    (0x6f3b2740, 1, 'push esi'),
    (0x6f3b2741, 2, 'and al, 0x3b'),
    (0x6f3b2743, 1, 'outsd dx, dword ptr [esi]'),
    (0x6f3b2744, 5, 'mov al, byte ptr [0x7c6f3b24]'),
    (0x6f3b2749, 5, 'and eax, 0x26316f3b'),
    (0x6f3b274e, 3, 'cmp ebp, dword ptr [edi - 0x39]'),
    (0x6f3b2751, 4, 'cmp ebp, dword ptr es:[edi - 0x34]'),
    (0x6f3b2755, 1, 'int3 '),
    (0x6f3b2756, 1, 'int3 '),
    (0x6f3b2757, 1, 'int3 '),
    (0x6f3b2758, 1, 'int3 '),
    (0x6f3b2759, 1, 'int3 '),
    (0x6f3b275a, 1, 'int3 '),
    (0x6f3b275b, 1, 'int3 '),
    (0x6f3b275c, 1, 'int3 '),
    (0x6f3b275d, 1, 'int3 '),
    (0x6f3b275e, 1, 'int3 '),
    (0x6f3b275f, 1, 'int3 '),
    (0x6f3b2760, 1, 'push ebp'),
    (0x6f3b2761, 2, 'mov ebp, esp'),
    (0x6f3b2763, 3, 'mov ecx, dword ptr [ecx + 0x18]'),
    (0x6f3b2766, 1, 'pop ebp'),
    (0x6f3b2767, 5, 'jmp 0x6f3b2770'),
]


# ═══ F4 0x6f0bf4f0＝CControl::slot66（e0255/e0333/e0101 join）＋0x6f0b4230 分体定谳 ═══
ins = disasm(0x6F0BF4F0)
eq("F4 slot66 体 191 条", len(ins), 191)
eq("F4 slot66 extent 尾", ins[-1][0] + ins[-1][1], 0x6f0bf73e)
e8, e9 = rel_callers(0x6F0BF4F0)
eq("F4 E8 调用站 11", e8, [1862968499, 1862970842, 1862972853, 1862972888, 1862977300, 1862984307, 1862994554, 1863001219, 1863003524, 1863013972, 1863018595])
eq("F4 E8 宿主 10 形", [host_entry(s) for s in e8], [1862968041, 1862970839, 1862972756, 1862972756, 1862977297, 1862984304, 1862994544, 1863001216, 1863003521, 1863013969, 1863018592])
eq("F4 E9 尾跳恰 2", e9, [1863008854, 1863008885])
eq("F4 E9 站 backscan 盲区宿主（R220 教训复发形注记）", [host_entry(s) for s in e9], [1863008678, 1863008678])
eq("F4 E9 站真宿主＝0x6f0b4230 块解码线性包含", all(any(a == st for a, _, _ in (body_cc(st) or [])) for st in (0x6F0B4256, 0x6F0B4275)), True)
refs = dword_refs_all(0x6F0BF4F0)
eq("F4 dword 引用恰 42", len(refs), 42)
eq("F4 引用全 .rdata", all(nm == ".rdata" for nm, _ in refs), True)
slotinfo = []
for nm, v in refs:
    hit = None
    for back in range(0, 0x400, 4):
        cand = v - back
        cn = col_name(cand)
        if cn:
            hit = (cn, (v - cand) // 4)
            break
    slotinfo.append(hit)
eq("F4 引用全 slot66 槽", all(s and s[1] == 66 for s in slotinfo), True)
eq("F4 42 类扇出全表", sorted(s[0] for s in slotinfo), ['.?AVCActionMenuItem@@', '.?AVCBattleNetChatActionMenu@@', '.?AVCBattleNetClanMateListBox@@', '.?AVCBattleNetClanMateListBoxItem@@', '.?AVCBattleNetClanPane@@', '.?AVCBattleNetFriendsListBox@@', '.?AVCBattleNetFriendsListBoxItem@@', '.?AVCBattleNetFriendsPane@@', '.?AVCBattleNetIconSelectBox@@', '.?AVCBattleNetIconSelectBoxItem@@', '.?AVCBattleNetNewsBox@@', '.?AVCBattleNetNewsBoxItem@@', '.?AVCBattleNetProfileListBox@@', '.?AVCBattleNetProfileListBoxItem@@', '.?AVCBattleNetStatusBox@@', '.?AVCBattleNetUserListBox@@', '.?AVCBattleNetUserListBoxItem@@', '.?AVCCampaignListBox@@', '.?AVCCampaignListBoxItem@@', '.?AVCCheckListBox@@', '.?AVCCheckListBoxItem@@', '.?AVCClockCover@@', '.?AVCControl@@', '.?AVCLeaderboardList@@', '.?AVCLeaderboardListBoxItem@@', '.?AVCListBoxItemWar3@@', '.?AVCListBoxWar3@@', '.?AVCMapList@@', '.?AVCMapListBoxItem@@', '.?AVCMapPreferenceBox@@', '.?AVCMapPreferenceBoxItem@@', '.?AVCMenu@@', '.?AVCMultiboardList@@', '.?AVCMultiboardListBoxRow@@', '.?AVCQuestItemList@@', '.?AVCQuestItemListBoxItem@@', '.?AVCQuestList@@', '.?AVCQuestListBoxItem@@', '.?AVCRadioGroup@@', '.?AVCTeamColorItem@@', '.?AVCTeamColorMenu@@', '.?AVCXPBarCover@@'])
eq("F4 CControl vt COL", col_name(0x6F95CBF4), '.?AVCControl@@')
eq("F4 CControl 活档 8 槽值（e0101 join）", {k: dword(0x6F95CBF4 + 4 * k) for k in (2, 3, 7, 19, 60, 61, 66, 67)}, {2: 1862626032, 3: 1862906992, 7: 1862914048, 19: 1863052960, 60: 1863053264, 61: 1863053328, 66: 1863054576, 67: 1862964720})
eq("F4 slot66 槽字@0x6f95ccfc", dword(0x6F95CCFC), 0x6F0BF4F0)
eq("F4 无缝边界字节", rd(0x6F0B4228, 0x18).hex(), '06005f5e5dc20400566a018bf1e826a1000085c0751d8bce')
eq("F4 SETIDX 真体 46 条（ret 4 封体）", len(SETIDX46_SEQ), 46)
eq("F4 SETIDX 尾条 ret 4 站", one(0x6F0B422D), (0x6F0B422D, 3, "ret 4"))
ins68 = disasm(0x6F0B41A0)
eq("F4 全走 68 条＝46＋22 切分", ins68, SETIDX46_SEQ + POPUP66_SEQ)
seq_check(ins68[:46], SETIDX46_SEQ, "F4 SETIDX46 SEQ")
ins = disasm(0x6F0B4230)
seq_check(ins, POPUP66_SEQ, "F4 POPUP66 SEQ")
eq("F4 POPUP66 extent 尾", ins[-1][0] + ins[-1][1], 0x6f0b427a)
eq("F4 POPUP66 尾跳站1", one(0x6F0B4256), (0x6F0B4256, 5, "jmp 0x6f0bf4f0"))
eq("F4 POPUP66 尾跳站2", one(0x6f0B4275), (0x6F0B4275, 5, "jmp 0x6f0bf4f0"))
eq("F4 CloseMenu 站（e0315② join）", one(0x6F0B4240), (0x6F0B4240, 5, "call 0x6f0b3f80"))
eq("F4 位测试站", one(0x6F0B4235), (0x6F0B4235, 5, "call 0x6f0be360"))
eq("F4 位测试掩码参", one(0x6F0B4231), (0x6F0B4231, 2, "push 1"))
eq("F4 箭头帧装载站1", one(0x6F0B4245), (0x6F0B4245, 6, "mov ecx, dword ptr [esi + 0x1e8]"))
eq("F4 vt+0xd0 隐站", one(0x6F0B424D), (0x6F0B424D, 6, "call dword ptr [eax + 0xd0]"))
eq("F4 箭头帧装载站2", one(0x6F0B425B), (0x6F0B425B, 6, "mov ecx, dword ptr [esi + 0x1e8]"))
eq("F4 [ecx+0xb0]&3 门站", one(0x6F0B4261), (0x6F0B4261, 7, "test byte ptr [ecx + 0xb0], 3"))
eq("F4 vt+0xd4 显站", one(0x6F0B426C), (0x6F0B426C, 6, "call dword ptr [eax + 0xd4]"))
prefs = dword_refs_all(0x6F0B4230)
eq("F4 POPUP66 dword refs 恰 2 全 .rdata", [v for nm, v in prefs if nm == ".rdata"], [1872086112, 1872191680])
eq("F4 CPopupMenu vt COL（e0315④ join）", col_name(0x6F95C358), '.?AVCPopupMenu@@')
eq("F4 CPopupMenu slot66 槽字", dword(0x6F95C460), 0x6F0B4230)
eq("F4 CGluePopupMenuWar3 vt COL（新类首钉）", col_name(0x6F975FB8), '.?AVCGluePopupMenuWar3@@')
eq("F4 CGluePopupMenuWar3 slot66 槽字", dword(0x6F9760C0), 0x6F0B4230)
e8p, e9p = rel_callers(0x6F0B4230)
eq("F4 POPUP66 callers 双零", (e8p, e9p), ([], []))


# ═══ F2 FUN_6f2e7a00 入场包装 own-body 87 条（e0004/e0124/e0125/e0177/e0191 join）═══
ins = disasm(0x6F2E7A00)
seq_check(ins, ENTRY87_SEQ, "F2 ENTRY87 SEQ")
eq("F2 extent 尾", ins[-1][0] + ins[-1][1], 0x6f2e7b17)
eq("F2 取屏站（e0191 同原语 join）", one(0x6F2E7A45), (0x6F2E7A45, 5, "call 0x6f2c0920"))
eq("F2 惰性门 cmp 站", one(0x6F2E7A4C), (0x6F2E7A4C, 7, "cmp dword ptr [edi + 0x1a8], 0"))
eq("F2 惰性门 jne 站", one(0x6F2E7A53), (0x6F2E7A53, 6, "jne 0x6f2e7aed"))
eq("F2 alloc 参1", one(0x6F2E7A59), (0x6F2E7A59, 2, "push 0"))
eq("F2 alloc 参2", one(0x6F2E7A5B), (0x6F2E7A5B, 5, "push 0x16e"))
eq("F2 alloc 参3 串指针", one(0x6F2E7A60), (0x6F2E7A60, 5, "push 0x6f984cd0"))
eq("F2 alloc 参4", one(0x6F2E7A65), (0x6F2E7A65, 5, "push 0x3ec"))
eq("F2 alloc 站（R571 原语 join）", one(0x6F2E7A6A), (0x6F2E7A6A, 5, "call 0x6f120628"))
eq("F2 路径串实读（e0177 锚坐实）", cstr(0x6F984CD0), 'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Glue/CGlueMgr.cpp')
eq("F2 ctor 站（R570 join）", one(0x6F2E7A83), (0x6F2E7A83, 5, "call 0x6f2a81b0"))
eq("F2 惰性存站", one(0x6F2E7A9E), (0x6F2E7A9E, 6, "mov dword ptr [edi + 0x1a8], eax"))
eq("F2 边距常量+（e0004 ±0.1176f join）", one(0x6F2E7AAA), (0x6F2E7AAA, 8, "mov dword ptr [esp + 4], 0x3df33333"))
eq("F2 边距常量-", one(0x6F2E7AD4), (0x6F2E7AD4, 8, "mov dword ptr [esp + 4], 0xbdf33333"))
eq("F2 槽位装配站1（e0246 join）", one(0x6F2E7ABE), (0x6F2E7ABE, 5, "call 0x6f0bd8a0"))
eq("F2 槽位装配站2", one(0x6F2E7AE8), (0x6F2E7AE8, 5, "call 0x6f0bd8a0"))
eq("F2 屏激活站", one(0x6F2E7AF3), (0x6F2E7AF3, 3, "call dword ptr [eax + 0x18]"))
eq("F2 装载尾调站", one(0x6F2E7B00), (0x6F2E7B00, 5, "call 0x6f2ee020"))
e8c, e9c = rel_callers(0x6F2E7A00)
eq("F2 callers E8 恰 2", e8c, [1864116845, 1865336106])
eq("F2 callers E9 零", e9c, [])
eq("F2 caller 站1 ∈0x6f1c2a10 线性包含（e0124 join）", any(a == 0x6F1C2A6D for a, _, _ in disasm(0x6F1C2A10)), True)
eq("F2 caller 站2 ∈0x6f2ec4e0 线性包含（e0124 join）", any(a == 0x6F2EC52A for a, _, _ in disasm(0x6F2EC4E0)), True)


# ═══ F3 0x6f39f920 宿主归属＋[ecx+0x730] 域全谱（e0192 join＋新钉）═══
ins = disasm(0x6F39F920)
seq_check(ins, MICRO9_SEQ, "F3 MICRO9 SEQ（R570 provenance 复钉）")
eq("F3 extent 尾", ins[-1][0] + ins[-1][1], 0x6F39F939)
e8m, e9m = rel_callers(0x6F39F920)
eq("F3 E8 恰 1", e8m, [1866072107])
eq("F3 E9 零", e9m, [])
eq("F3 dword refs 零＝非 vt 成员", dword_refs_all(0x6F39F920), [])
eq("F3 case0xd 臂 pre 站", one(0x6F3A0029), (0x6F3A0029, 2, "mov ecx, esi"))
eq("F3 case0xd 臂 call 站（e0192 行 join）", one(0x6F3A002B), (0x6F3A002B, 5, "call 0x6f39f920"))
eq("F3 case0xd 臂尾", one(0x6F3A0030), (0x6F3A0030, 1, "pop esi"))
ins = disasm(0x6F3B23A0)
seq_check(ins, MODESET241_SEQ, "F3 MODESET241 SEQ")
eq("F3 modeset extent 尾", ins[-1][0] + ins[-1][1], 0x6f3b276c)
eq("F3 modeset 旧值读站", one(0x6F3B23AA), (0x6F3B23AA, 6, "mov eax, dword ptr [esi + 0x730]"))
eq("F3 五帧隐带站1", one(0x6F3B23F6), (0x6F3B23F6, 6, "call dword ptr [eax + 0xd0]"))
eq("F3 五帧隐带站5", one(0x6F3B242E), (0x6F3B242E, 6, "call dword ptr [eax + 0xd0]"))
eq("F3 [+0x5f0] vt+0x14c 站", one(0x6F3B2440), (0x6F3B2440, 6, "call dword ptr [eax + 0x14c]"))
for st in [1866146964, 1866147184, 1866147365, 1866147515, 1866147634]:
    eq(f"F3 modeset store 站 {hex(st)}", one(st), (st, 6, "mov dword ptr [esi + 0x730], edi"))
e8d, e9d = rel_callers(0x6F3B23A0)
eq("F3 modeset callers E8 恰 7", e8d, [1866014527, 1866018998, 1866067909, 1866068653, 1866068784, 1866095286, 1866144762])
eq("F3 modeset callers E9 零", e9d, [])
eq("F3 modeset caller 宿主谱", [host_entry(s) for s in e8d], [1866014336, 1866018912, 1866067779, 1866068592, 1866068691, 1866095139, 1866144531])
eq("F3 case0 host 线性包含（e0192 join）", any(a == 0x6F39F2AD for a, _, _ in disasm(0x6F39F270)), True)
ins = disasm(0x6F395481)
eq("F3 清零写方 379 条", len(ins), 379)
eq("F3 清零写方 extent 尾", ins[-1][0] + ins[-1][1], 0x6f39593d)
eq("F3 清零写方尾 ret 8", ins[-1][2], 'ret 8')
eq("F3 清零 store 站", one(0x6F39548B), (0x6F39548B, 10, "mov dword ptr [edi + 0x730], 0"))
eq("F3 按名建帧站（R569 join）", one(0x6F395495), (0x6F395495, 5, "call 0x6f09ef40"))
eq("F3 容器名1 实读", cstr(0x6F990A58), 'EscMenuSaveLoadContainer')
eq("F3 容器名2 实读", cstr(0x6F990A74), 'EscMenuOverwriteContainer')
eq("F3 读站1（体 0x6f3a1de6 71 条）", len(disasm(0x6F3A1DE6)), 71)
eq("F3 读站1 元组", one(0x6F3A1E09), (0x6F3A1E09, 6, "mov eax, dword ptr [esi + 0x730]"))
eq("F3 读站1 dec/cmp 形", (one(0x6F3A1E0F), one(0x6F3A1E10)), ((0x6F3A1E0F, 1, "dec eax"), (0x6F3A1E10, 3, "cmp eax, 3")))
eq("F3 读站2（体 0x6f3a5b20 47 条·e0192 case0xc join）", len(disasm(0x6F3A5B20)), 47)
eq("F3 读站2 元组", one(0x6F3A5B23), (0x6F3A5B23, 6, "mov eax, dword ptr [edi + 0x730]"))
eq("F3 读站2 dec/je 形", (one(0x6F3A5B29), one(0x6F3A5B2A)), ((0x6F3A5B29, 1, "dec eax"), (0x6F3A5B2A, 2, "je 0x6f3a5b8c")))
needle = struct.pack("<I", 0x730)
cands = []
off = 0
while True:
    k = traw.find(needle, off)
    if k < 0 or k >= trsize - 4:
        break
    forms = []
    if k >= 2 and traw[k - 2] == 0xC7 and (traw[k - 1] >> 6) == 2:
        forms.append(("C7", k - 2))
    if k >= 4 and traw[k - 4] == 0xC7 and traw[k - 3] == 0x84 and traw[k - 2] == 0x24:
        forms.append(("C7SIB", k - 4))
    if k >= 2 and traw[k - 2] == 0x89 and (traw[k - 1] >> 6) == 2:
        forms.append(("89", k - 2))
    if k >= 4 and traw[k - 4] == 0x89 and traw[k - 3] == 0x84 and traw[k - 2] == 0x24:
        forms.append(("89SIB", k - 4))
    if k >= 2 and traw[k - 2] == 0x8B and (traw[k - 1] >> 6) == 2:
        forms.append(("8B", k - 2))
    if k >= 4 and traw[k - 4] == 0x8B and traw[k - 3] == 0x84 and traw[k - 2] == 0x24:
        forms.append(("8BSIB", k - 4))
    for form, st in forms:
        o = va2off(tva + st)
        it = next(md.disasm(data[o : o + 12], tva + st))
        txt = f"{it.mnemonic} {it.op_str}"
        if "0x730" in txt and "[" in txt:
            cands.append((form, tva + st, it.size, txt))
    off = k + 1
eq("F3 +0x730 disp32 census 恰 21", len(cands), 21)
eq("F3 census 全表", [(f, hex(a), s, t) for f, a, s, t in cands], [('C7', '0x6f0ebfb2', 10, 'mov dword ptr [ebx + 0x730], 0'), ('C7', '0x6f0eca54', 10, 'mov dword ptr [edx + 0x730], 1'), ('C7', '0x6f0ecb9d', 10, 'mov dword ptr [esi + 0x730], 0'), ('C7', '0x6f1042f8', 10, 'mov dword ptr [edi + 0x730], 0'), ('C7', '0x6f1bb290', 10, 'mov dword ptr [ecx + 0x730], 0'), ('C7', '0x6f1bb2f0', 10, 'mov dword ptr [ecx + 0x730], 0'), ('C7', '0x6f3828f3', 10, 'mov dword ptr [edi + 0x730], 0'), ('C7', '0x6f39548b', 10, 'mov dword ptr [edi + 0x730], 0'), ('8B', '0x6f39f920', 6, 'mov eax, dword ptr [ecx + 0x730]'), ('8B', '0x6f3a1e09', 6, 'mov eax, dword ptr [esi + 0x730]'), ('8B', '0x6f3a5b23', 6, 'mov eax, dword ptr [edi + 0x730]'), ('8B', '0x6f3b23aa', 6, 'mov eax, dword ptr [esi + 0x730]'), ('89', '0x6f3b2494', 6, 'mov dword ptr [esi + 0x730], edi'), ('89', '0x6f3b2570', 6, 'mov dword ptr [esi + 0x730], edi'), ('89', '0x6f3b2625', 6, 'mov dword ptr [esi + 0x730], edi'), ('89', '0x6f3b26bb', 6, 'mov dword ptr [esi + 0x730], edi'), ('89', '0x6f3b2732', 6, 'mov dword ptr [esi + 0x730], edi'), ('C7', '0x6f683c97', 10, 'mov dword ptr [ecx + 0x730], 0xffffffff'), ('8B', '0x6f6ec75e', 6, 'mov eax, dword ptr [edi + 0x730]'), ('8B', '0x6f76179f', 6, 'mov eax, dword ptr [ebx + 0x730]'), ('89', '0x6f7617a5', 6, 'mov dword ptr [edi + 0x730], eax')])
sg = [c for c in cands if 0x6F395000 <= c[1] < 0x6F3B3000]
eq("F3 SaveGamePanel 域内 10 站", len(sg), 10)
eq("F3 异类共偏 11 站（E-0152 再证）", len(cands) - len(sg), 11)


# ═══ F1 28 站接收者通道深归属（R570 沿留①·五通道谱）═══
def _dispatch34():
    cands = []
    for k in range(trsize - 3):
        if traw[k] == 0xFF:
            m = traw[k + 1]
            if (m & 0xC7) == 0x40 and ((m >> 3) & 7) in (2, 4) and traw[k + 2] == 0x34:
                cands.append(tva + k)
            if m == 0x54 and traw[k + 2] == 0x24 and traw[k + 3] == 0x34:
                cands.append(tva + k)
            if (m & 0xC7) == 0x60 and ((m >> 3) & 7) == 4 and traw[k + 2] == 0x34:
                cands.append(tva + k)
            if m == 0x64 and traw[k + 2] == 0x24 and traw[k + 3] == 0x34:
                cands.append(tva + k)
    return cands


STATIONS = [0x6f02f119, 0x6f099454, 0x6f0b7ef6, 0x6f0b9455, 0x6f0e2e1f, 0x6f108b26, 0x6f14d118, 0x6f1502ab, 0x6f1505d1, 0x6f164961, 0x6f185fbb, 0x6f186fa9, 0x6f28442a, 0x6f6cbd0c, 0x6f6cc117, 0x6f74d631, 0x6f74f6ea, 0x6f74f72b, 0x6f75686c, 0x6f756b3a, 0x6f75b577, 0x6f75b7f1, 0x6f78b65c, 0x6f84b4fa, 0x6f84ee41, 0x6f852158, 0x6f873120, 0x6f873138]
eq("F1 dispatch34 复钉恰 28 站零漂移", _dispatch34(), STATIONS)
rows = {}
for st in STATIONS:
    ins = None
    he = host_entry(st)
    if he:
        cand = disasm(he)
        if any(a == st for a, _, _ in cand):
            ins = cand
    if ins is None:
        ins = body_cc(st)
    check(f"F1 站 {hex(st)} 体解析", ins is not None)
    if ins is None:
        continue
    idx = next(i for i, (a, s, t) in enumerate(ins) if a == st)
    st_txt = ins[idx][2]
    m = re.match(r"(?:call|jmp) dword ptr \[(\w+)", st_txt)
    reg = m.group(1)
    src = None
    src_j = None
    for j in range(idx - 1, -1, -1):
        a, sz, txt = ins[j]
        mn = txt.split(" ", 1)[0]
        rest = txt.split(" ", 1)[1] if " " in txt else ""
        first = rest.split(",")[0].strip()
        if mn in ("mov", "lea", "movzx", "movsx", "pop") and first == reg:
            src = (ins[j][0], txt)
            src_j = j
            break
        if mn in ("xor", "sub") and rest.replace(" ", "") == f"{reg},{reg}":
            src = (ins[j][0], txt)
            src_j = j
            break
    base_src = None
    if src:
        mn, rest = src[1].split(" ", 1)
        rhs = rest.split(",", 1)[1].strip() if "," in rest else ""
        if rhs.startswith("dword ptr ["):
            mm = re.match(r"dword ptr \[(\w+)", rhs)
            if mm:
                basereg = mm.group(1)
                for k in range(src_j - 1, -1, -1):
                    a2, sz2, t2 = ins[k]
                    mn2 = t2.split(" ", 1)[0]
                    rest2 = t2.split(" ", 1)[1] if " " in t2 else ""
                    first2 = rest2.split(",")[0].strip()
                    if mn2 in ("mov", "lea") and first2 == basereg:
                        base_src = (ins[k][0], t2)
                        break
    rows[hex(st)] = (hex(he), reg, src, base_src)
want = {'0x6f02f119': ['0x6f02f046', 'eax', [1862463765, 'mov eax, dword ptr [esi]'], [1862463730, 'mov esi, dword ptr [edi + 0x54]']], '0x6f099454': ['0x6f099224', 'eax', [1862898768, 'mov eax, dword ptr [edi]'], [1862898213, 'mov edi, ecx']], '0x6f0b7ef6': ['0x6f0b7e56', 'eax', [1863024372, 'mov eax, dword ptr [ecx]'], [1863024358, 'mov ecx, dword ptr [esi + 8]']], '0x6f0b9455': ['0x6f0b9411', 'eax', [1863029843, 'mov eax, dword ptr [ecx]'], [1863029840, 'mov ecx, dword ptr [esi + 8]']], '0x6f0e2e1f': ['0x6f0e2da0', 'eax', [1863200284, 'mov eax, dword ptr [ecx]'], [1863200274, 'mov ecx, dword ptr [0x6fbc5420]']], '0x6f108b26': ['0x6f108ae0', 'eax', [1863355172, 'mov eax, dword ptr [ecx]'], [1863355162, 'mov ecx, dword ptr [ebx + 4]']], '0x6f14d118': ['0x6f14d0b0', 'eax', [1863635222, 'mov eax, dword ptr [ecx]'], None], '0x6f1502ab': ['0x6f1502a0', 'eax', [1863647913, 'mov eax, dword ptr [ecx]'], None], '0x6f1505d1': ['0x6f1505b3', 'eax', [1863648717, 'mov eax, dword ptr [esi]'], [1863648692, 'mov esi, ecx']], '0x6f164961': ['0x6f1648e0', 'eax', [1863731550, 'mov eax, dword ptr [ecx]'], None], '0x6f185fbb': ['0x6f185d80', 'eax', [1863868339, 'mov eax, dword ptr [esi]'], [1863868305, 'mov esi, dword ptr [ebx]']], '0x6f186fa9': ['0x6f186fa3', 'eax', [1863872423, 'mov eax, dword ptr [esi]'], [1863872420, 'mov esi, ecx']], '0x6f28442a': ['0x6f2843d0', 'eax', [1864909860, 'mov eax, dword ptr [ecx]'], None], '0x6f6cbd0c': ['0x6f6cbb20', 'eax', [1869397229, 'mov eax, dword ptr [edi]'], [1869396816, 'mov edi, ecx']], '0x6f6cc117': ['0x6f6cbfcd', 'eax', [1869398264, 'mov eax, dword ptr [edi]'], [1869397966, 'mov edi, ecx']], '0x6f74d631': ['0x6f74d500', 'eax', [1869927971, 'mov eax, dword ptr [edi]'], [1869927726, 'mov edi, ecx']], '0x6f74f6ea': ['0x6f74f630', 'eax', [1869936347, 'mov eax, dword ptr [edi]'], [1869936222, 'mov edi, ecx']], '0x6f74f72b': ['0x6f74f630', 'eax', [1869936425, 'mov eax, dword ptr [ebx]'], [1869936420, 'mov ebx, dword ptr [eax + esi*4]']], '0x6f75686c': ['0x6f7567e0', 'eax', [1869965416, 'mov eax, dword ptr [esi]'], [1869965323, 'mov esi, ecx']], '0x6f756b3a': ['0x6f7567e0', 'eax', [1869966134, 'mov eax, dword ptr [esi]'], [1869965323, 'mov esi, ecx']], '0x6f75b577': ['0x6f75b530', 'eax', [1869985139, 'mov eax, dword ptr [esi]'], [1869985084, 'mov esi, ecx']], '0x6f75b7f1': ['0x6f75b530', 'eax', [1869985773, 'mov eax, dword ptr [esi]'], [1869985084, 'mov esi, ecx']], '0x6f78b65c': ['0x6f78b600', 'eax', [1870181975, 'mov eax, dword ptr [esi]'], [1870181889, 'mov esi, ecx']], '0x6f84b4fa': ['0x6f84b4b3', 'eax', [1870968049, 'mov eax, dword ptr [esi]'], [1870967988, 'mov esi, ecx']], '0x6f84ee41': ['0x6f84edd0', 'eax', [1870982711, 'mov eax, dword ptr [esi]'], [1870982633, 'mov esi, ecx']], '0x6f852158': ['0x6f852110', 'eax', [1870995798, 'mov eax, dword ptr [ecx]'], [1870995792, 'mov ecx, dword ptr [ecx + 0x2b4]']], '0x6f873120': ['0x6f872f70', 'eax', [1871130901, 'mov eax, dword ptr [edi]'], [1871130868, 'mov edi, dword ptr [esi + 0x10]']], '0x6f873138': ['0x6f872f70', 'eax', [1871130921, 'mov eax, dword ptr [edi]'], [1871130868, 'mov edi, dword ptr [esi + 0x10]']]}


def _norm(r):
    return (r[0], r[1], tuple(r[2]) if r[2] else None, tuple(r[3]) if r[3] else None)


bad = [k for k in rows if rows[k] != _norm(want[k])]
check(f"F1 逐站 definer/base 元组 28/28 对合（差 {bad if bad else '无'}）", not bad)
CH = {'0x6f02f119': ['0x6f02f046', 'eax', [1862463765, 'mov eax, dword ptr [esi]'], [1862463730, 'mov esi, dword ptr [edi + 0x54]'], 'MEMBER-CHAIN:edi+0x54'], '0x6f099454': ['0x6f099224', 'eax', [1862898768, 'mov eax, dword ptr [edi]'], [1862898213, 'mov edi, ecx'], 'THIS-DIRECT'], '0x6f0b7ef6': ['0x6f0b7e56', 'eax', [1863024372, 'mov eax, dword ptr [ecx]'], [1863024358, 'mov ecx, dword ptr [esi + 8]'], 'MEMBER-CHAIN:esi+8'], '0x6f0b9455': ['0x6f0b9411', 'eax', [1863029843, 'mov eax, dword ptr [ecx]'], [1863029840, 'mov ecx, dword ptr [esi + 8]'], 'MEMBER-CHAIN:esi+8'], '0x6f0e2e1f': ['0x6f0e2da0', 'eax', [1863200284, 'mov eax, dword ptr [ecx]'], [1863200274, 'mov ecx, dword ptr [0x6fbc5420]'], 'GLOBAL'], '0x6f108b26': ['0x6f108ae0', 'eax', [1863355172, 'mov eax, dword ptr [ecx]'], [1863355162, 'mov ecx, dword ptr [ebx + 4]'], 'MEMBER-CHAIN:ebx+4'], '0x6f14d118': ['0x6f14d0b0', 'eax', [1863635222, 'mov eax, dword ptr [ecx]'], None, 'THIS-ENTRY-REG'], '0x6f1502ab': ['0x6f1502a0', 'eax', [1863647913, 'mov eax, dword ptr [ecx]'], None, 'THIS-ENTRY-REG'], '0x6f1505d1': ['0x6f1505b3', 'eax', [1863648717, 'mov eax, dword ptr [esi]'], [1863648692, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f164961': ['0x6f1648e0', 'eax', [1863731550, 'mov eax, dword ptr [ecx]'], None, 'THIS-ENTRY-REG'], '0x6f185fbb': ['0x6f185d80', 'eax', [1863868339, 'mov eax, dword ptr [esi]'], [1863868305, 'mov esi, dword ptr [ebx]'], 'MEMBER-CHAIN:ebx'], '0x6f186fa9': ['0x6f186fa3', 'eax', [1863872423, 'mov eax, dword ptr [esi]'], [1863872420, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f28442a': ['0x6f2843d0', 'eax', [1864909860, 'mov eax, dword ptr [ecx]'], None, 'THIS-ENTRY-REG'], '0x6f6cbd0c': ['0x6f6cbb20', 'eax', [1869397229, 'mov eax, dword ptr [edi]'], [1869396816, 'mov edi, ecx'], 'THIS-DIRECT'], '0x6f6cc117': ['0x6f6cbfcd', 'eax', [1869398264, 'mov eax, dword ptr [edi]'], [1869397966, 'mov edi, ecx'], 'THIS-DIRECT'], '0x6f74d631': ['0x6f74d500', 'eax', [1869927971, 'mov eax, dword ptr [edi]'], [1869927726, 'mov edi, ecx'], 'THIS-DIRECT'], '0x6f74f6ea': ['0x6f74f630', 'eax', [1869936347, 'mov eax, dword ptr [edi]'], [1869936222, 'mov edi, ecx'], 'THIS-DIRECT'], '0x6f74f72b': ['0x6f74f630', 'eax', [1869936425, 'mov eax, dword ptr [ebx]'], [1869936420, 'mov ebx, dword ptr [eax + esi*4]'], 'ARRAY-INDEX'], '0x6f75686c': ['0x6f7567e0', 'eax', [1869965416, 'mov eax, dword ptr [esi]'], [1869965323, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f756b3a': ['0x6f7567e0', 'eax', [1869966134, 'mov eax, dword ptr [esi]'], [1869965323, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f75b577': ['0x6f75b530', 'eax', [1869985139, 'mov eax, dword ptr [esi]'], [1869985084, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f75b7f1': ['0x6f75b530', 'eax', [1869985773, 'mov eax, dword ptr [esi]'], [1869985084, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f78b65c': ['0x6f78b600', 'eax', [1870181975, 'mov eax, dword ptr [esi]'], [1870181889, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f84b4fa': ['0x6f84b4b3', 'eax', [1870968049, 'mov eax, dword ptr [esi]'], [1870967988, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f84ee41': ['0x6f84edd0', 'eax', [1870982711, 'mov eax, dword ptr [esi]'], [1870982633, 'mov esi, ecx'], 'THIS-DIRECT'], '0x6f852158': ['0x6f852110', 'eax', [1870995798, 'mov eax, dword ptr [ecx]'], [1870995792, 'mov ecx, dword ptr [ecx + 0x2b4]'], 'MEMBER-CHAIN:ecx+0x2b4'], '0x6f873120': ['0x6f872f70', 'eax', [1871130901, 'mov eax, dword ptr [edi]'], [1871130868, 'mov edi, dword ptr [esi + 0x10]'], 'MEMBER-CHAIN:esi+0x10'], '0x6f873138': ['0x6f872f70', 'eax', [1871130921, 'mov eax, dword ptr [edi]'], [1871130868, 'mov edi, dword ptr [esi + 0x10]'], 'MEMBER-CHAIN:esi+0x10']}
got = {k: CH[k][4] for k in rows}
from collections import Counter
cnt = Counter(v.split(":")[0] for v in got.values())
eq("F1 通道 census", dict(cnt), {'MEMBER-CHAIN': 8, 'THIS-DIRECT': 14, 'GLOBAL': 1, 'THIS-ENTRY-REG': 4, 'ARRAY-INDEX': 1})
eq("F1 THIS 通道 18 站", cnt["THIS-DIRECT"] + cnt["THIS-ENTRY-REG"], 18)
eq("F1 列表项通道恰 1 站", [k for k, v in got.items() if v == "ARRAY-INDEX"], ['0x6f74f72b'])
eq("F1 FRAME 局部/栈通道零站", [k for k, v in got.items() if v == "FRAME"], [])
eq("F1 全局单例通道站", [k for k, v in got.items() if v == "GLOBAL"], ['0x6f0e2e1f'])
eq("F1 vt 绑定三站宿主复算＋接收者类=宿主类", (
    rows["0x6f14d118"][0] == "0x6f14d0b0" and got["0x6f14d118"] == "THIS-ENTRY-REG"
    and col_name(0x6F96242C - 4 * 6) == ".?AVCOsStaticText@@"
    and rows["0x6f28442a"][0] == "0x6f2843d0" and got["0x6f28442a"] == "THIS-ENTRY-REG"
    and col_name(0x6F975564 - 4 * 3) == ".?AVCNetGlueGameSetup@@"
    and rows["0x6f84ee41"][0] == "0x6f84edd0" and got["0x6f84ee41"] == "THIS-DIRECT"
    and col_name(0x6FA674E8 - 4 * 25) == ".?AVNetProviderLOOP@Net@@"
), True)
eq("F1 THIS-DIRECT 基源=this 形态复算", all(rows[k][3] is not None and rows[k][3][1].startswith(("mov esi, ecx", "mov edi, ecx")) for k, v in got.items() if v == "THIS-DIRECT"), True)
eq("F1 THIS-ENTRY-REG 无基源复算", all(rows[k][3] is None for k, v in got.items() if v == "THIS-ENTRY-REG"), True)
eq("F1 MEMBER-CHAIN 二级载存形复算", all(rows[k][3] is not None and rows[k][3][1].startswith("mov ") for k, v in got.items() if v.startswith("MEMBER-CHAIN")), True)


# ── 摘要 ──
SUMMARY_LINES = json.loads('[\n "E-0328 R573 BATTLE-CINEWIRE-EV5（R570 沿留移交①②③④域窗清账·消费面＝28 站接收者通道深归属＋FUN_6f2e7a00 入场包装深面＋0x6f39f920 [ecx+0x730] 域语义与宿主归属＋0x6f0bf4f0 尾跳靶与 0x6f0b4230 禁用态）探针摘要",\n "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",\n "F1 面①28 站接收者通道深归属＝dispatch34 复钉恰 28 站零漂移＋逐站 definer/base 源回溯机读＝五通道谱 {THIS-DIRECT 14（definer mov eax,[esi/edi]＋基源 mov esi/edi,ecx=this·receiver=宿主自身 this 槽13 vt 派发）＋THIS-ENTRY-REG 4（definer mov eax,[ecx]·基源出窗＝this 入参寄存器形）＋MEMBER-CHAIN 8 {esi+8×2/ebx+4/ebx 链/edi+0x54/esi+0x10×2/ecx+0x2b4＝嵌套成员对象通道}＋GLOBAL 1（[0x6fbc5420] 单例通道）＋ARRAY-INDEX 1（[eax+esi*4] 索引数组＝列表项通道）}＝R570 沿留点名『列表项/局部对象』两通道机读清账＝列表项通道恰 1 站（0x6f74f72b）＋局部/栈对象（FRAME）通道零站＝接收者类名机读闭合 3 站＝vt 绑定 join（0x6f14d118→COsStaticText slot6/0x6f28442a→CNetGlueGameSetup slot3/0x6f84ee41→Net::NetProviderLOOP slot25）三站 receiver=this＝接收者类=宿主类定谳（THIS 通道 18 站 receiver 类=宿主类·余 15 宿主类静态未归属沿留；嵌套/全局/列表项 10 站 receiver 类=构造点域窗沿留）＝逐站 definer/base 元组 28/28 机读落档",\n "F2 面②FUN_6f2e7a00 入场包装 own-body 87 条 [0x6f2e7a00,0x6f2e7b17) ret 全 SEQ＝全形机读 {this(ecx)→ebx 空门退 0→call 0x6f2c0920 取屏站 0x6f2e7a45（e0191 同原语 join·FUN_6f2afa40 共用）→edi=屏→[edi+0x1a8] 惰性门 {cmp 站 0x6f2e7a4c＋jne 站 0x6f2e7a53}→alloc 参带 {push 0@0x6f2e7a59/push 0x16e@0x6f2e7a5b/push 0x6f984cd0@0x6f2e7a60/push 0x3ec@0x6f2e7a65}→call 0x6f120628 站 0x6f2e7a6a（R571 alloc 原语 join）→0x6f984cd0 全路径串实读 \'D:\\\\\\\\BuildServer\\\\\\\\3\\\\\\\\work-git\\\\\\\\warcraft3-repository\\\\\\\\War3\\\\\\\\Source\\\\\\\\Glue/CGlueMgr.cpp\'（76B·e0177 锚机读坐实）→ctor 0x6f2a81b0 站 0x6f2e7a83（R570 join）→[edi+0x1a8]=eax 存站 0x6f2e7a9e→0x6f0bd8a0 槽位装配双站 {0x6f2e7abe/0x6f2e7ae8} 参带边距常量 {0x3df33333@0x6f2e7aaa/0xbdf33333@0x6f2e7ad4＝±0.1176f·e0004 join}→屏 vt+0x18 激活站 0x6f2e7af3→尾调 0x6f2ee020 装载站 0x6f2e7b00 参 (edx 路径参→[ebp-0x10], ebx)}＝callers E8 恰 2 {0x6f1c2a6d/0x6f2ec52a} E9 零＝e0124 既档双 caller host join {0x6f1c2a10/0x6f2ec4e0}·站级新钉＝e0191 OpenCinematic 支语境 join（case8 mode3 装载三连＝同族旁支·本包装体为 mode4 模型影像支 e0123 join）",\n "F3 面③0x6f39f920 宿主归属＋[ecx+0x730] 域语义全谱＝E8 恰 1 {0x6f3a002b}＋E9 零＋dword refs 全零＝非 vt 成员＝case0xd 臂站机读 {mov ecx,esi@0x6f3a0029/call@0x6f3a002b/pop esi@0x6f3a0030}∈FUN_6f39ffe0 派发体（e0192 事实④ case0xd 行『尾调 c1/c3 对』join）＝模式 setter FUN_6f3b23a0 [0x6f3b23a0,0x6f3b276c) 241 条尾跳 0x6f3b2770 own-body SEQ 全钉 {旧值读站 0x6f3b23aa mov eax,[esi+0x730]＋同值门 cmp/je＋旧值零支 [+0x5a0] 子件 vt+0x18/vt+0x1c 测距双站＋五帧隐带 [+0x5a4..+0x5b4] vt+0xd0 五站 {0x6f3b23f6..0x6f3b242e}＋[+0x5f0] vt+0x14c(-1,1) 站 0x6f3b2440＋五 store 站 mov [esi+0x730],edi {0x6f3b2494/0x6f3b2570/0x6f3b2625/0x6f3b26bb/0x6f3b2732}}＝callers E8 恰 7 站 {0x6f391f3f/0x6f3930b6/0x6f39efc5/0x6f39f2ad/0x6f39f330/0x6f3a5ab6/0x6f3b1bfa}宿主 {0x6f391e80/0x6f393060/0x6f39ef43/0x6f39f270/0x6f39f2d3/0x6f3a5a23/0x6f3b1b13}（0x6f39f270＝e0192 case0 行 host join）＝清零写方 0x6f395481 [0x6f395481,0x6f39593d) 379 条 ret 8 {store 0 站 0x6f39548b＋按名建帧 0x6f09ef40 站 0x6f395495（R569 join）＋名串实读 \'EscMenuSaveLoadContainer\'@0x6f990a58/\'EscMenuOverwriteContainer\'@0x6f990a74}＝读站族 {0x6f3a1e09∈体 0x6f3a1de6 71 条（dec/cmp eax,3 形）/0x6f3a5b23∈体 0x6f3a5b20 47 条（e0192 case0xc join）}＝全域 +0x730 disp32 站 census 恰 21 {C7 store 8＋89 store 6＋8B load 6＋C7 imm-1 无序言宿主 1}＝SaveGamePanel 域内 10 站＋异类共偏 11 站 {0x6f0e 带 3/0x6f10 带 1/0x6f1b 带 2/0x6f38 带 1/0x6f68 带 1/0x6f6e 带 1/0x6f76 带 2}＝E-0152 多类共偏再证＝[this+0x730]＝SaveGamePanel 弹窗上下文模式域机读承载（0x6f3b23a0 模式写入原语五 store 臂·0x6f39f920 微分派 ==1→重命名弹窗 ==2→读档失败通知器 thunk·e0192 case1/case3 join）",\n "F4 面④0x6f0bf4f0 尾跳靶＋0x6f0b4230 禁用态＝0x6f0bf4f0＝CControl::slot66 选面体（e0255 事实⑤ extent 191 条机读复钉＋e0333 调用谱 join）＝E8 调用站 11/宿主 10＋E9 尾跳恰 2 {0x6f0b4256/0x6f0b4275}＝两站 backscan 宿主撞 PROLOGUES 盲区 {0x6f0b41a6 假命中＝\'56 8b f1\' 体中位误配·R220 教训复发形·真宿主＝0x6f0b4230 分体（块解码线性包含机证）}＋dword 引用恰 42 全 .rdata 全 slot66 槽＝**CControl::slot66 全类继承扇出 42 类机读全表**（CControl vt 0x6f95cbf4 COL .?AVCControl@@＋活档 8 槽值复钉 {slot2/3/7/19/60/61/66/67}·e0101 join＋41 子类 vt slot66 同值全单）＝**0x6f0b4230＝CPopupMenu::slot66 分体定谳**＝无缝边界字节机读 {0x6f0b422d ret 4→0x6f0b4230 \'56 6a 01 8b f1\' 非 55 序言无缝接体}＝own-body 22 条 SEQ 尾跳 0x6f0bf4f0＝**勘正 R570『0x6f0b41a0 68 条 own-body 尾跳 0x6f0bf4f0』＝真体 46 条 ret 4 封体@0x6f0b422d·尾跳属 0x6f0b4230 分体两臂 {0x6f0b4256/0x6f0b4275}**（历史节原文不回改·本节登记）＝语义＝域A bit1（0x6f0be360(1)·push 1 站 0x6f0b4231）清→CloseMenu 站 0x6f0b4240 call 0x6f0b3f80（e0315② join）→箭头帧 [+0x1e8] 装载站 0x6f0b4245→vt+0xd0 隐站 0x6f0b424d→尾跳基槽66；置→[+0x1e8] 装载站 0x6f0b425b→[ecx+0xb0]&3 门站 0x6f0b4261→vt+0xd4 显站 0x6f0b426c→尾跳基槽66（vt+0xd0/d4=隐/显 既档 join）＝vt 双绑定 {0x6f95c460→CPopupMenu slot66（vtbase 0x6f95c358·e0315④ join）/0x6f9760c0→CGluePopupMenuWar3 slot66（vtbase 0x6f975fb8·新类名首钉）}＋callers E8/E9 双零＝纯 vt 虚成员",\n "PASS {PASS} FAIL {FAIL}"\n]')
lines = [ln.format(PASS=PASS, FAIL=FAIL) if "{PASS}" in ln else ln for ln in SUMMARY_LINES]
summary = chr(10).join(lines) + chr(10)

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode == "--write":
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    print(f"--write: {SUMMARY} ({len(summary.encode('utf-8'))}B)")
    print(f"summary sha256 {hashlib.sha256(summary.encode()).hexdigest()}")
elif mode == "--check":
    import os
    if os.path.exists(SUMMARY):
        old = open(SUMMARY, "rb").read()
        same = hashlib.sha256(old).digest() == hashlib.sha256(summary.encode()).digest()
        print(f"--check: {'SAME' if same else 'DIFFER'} ({len(summary.encode('utf-8'))}B)")
        if not same:
            sys.exit(2)
    else:
        print("--check: summary missing")
        sys.exit(2)
print(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
sys.exit(1 if FAIL else 0)
