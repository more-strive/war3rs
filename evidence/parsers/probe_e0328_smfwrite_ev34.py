# -*- coding: utf-8 -*-
"""probe_e0328_smfwrite_ev34.py -- E-0328 R569 取证窗（BATTLE-CINEWIRE-EV4 续棒·初取 R568 被班中 CINEGATE 续棒二先落库让号改取 R569）：
R565 沿留移交六件域窗闭合＝①[0x3ec] 槽写方普查＋异类归判 ②slot13 消息退场体全语义
＋静态派发面零可达 ③0x6f2b 四槽写站族＝CCampaignMenu/CMapInfoPane slot55 既档 join
＋勘正 ④0x6f392990＝e0246 丙 join＋无缝 thunk 双入口 ⑤信封三 caller 宿主＝e0246 批 s
既档 join ⑥三小面 extent（0x6f3bec10 真界勘正）。
零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-smfwrite-ev34.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-smfwrite-ev34.txt"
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


def cstr(va, maxn=64):
    b = rd(va, maxn)
    i = b.find(b"\0")
    return b[: i if i >= 0 else maxn].decode("utf-8", "replace")


tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
traw_off = next(r for nm, sv, vs, r, rs in secs if nm == ".text")
traw = data[traw_off:]
trsize = next(rs for nm, sv, vs, r, rs in secs if nm == ".text")

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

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
        blob = data[raw : raw + min(rs, max(vs, 0))]
        p = blob.find(needle)
        while p >= 0:
            out.append((nm, sva + p))
            p = blob.find(needle, p + 1)
    return out


def slot_stations(slot):
    needle = struct.pack("<I", slot)
    out = []
    off = 0
    while True:
        k = traw.find(needle, off)
        if k < 0 or k >= trsize - 4:
            break
        if k >= 2:
            modrm = traw[k - 1]
            op = traw[k - 2]
            if op == 0x89 and (modrm >> 6) == 2 and (modrm & 7) in (5, 6, 7):
                out.append(tva + k - 2)
        off = k + 1
    return out


def col_name(vtbase):
    colp = dword(vtbase - 4)
    if dword(colp) != 0:
        return None
    td = dword(colp + 12)
    return cstr(td + 8)


def one_insn(va, n=16):
    o = va2off(va)
    it = next(md.disasm(data[o : o + n], va))
    return (it.address, it.size, f"{it.mnemonic} {it.op_str}")


# S0
eq("S0 Game.dll sha256", hashlib.sha256(data).hexdigest(), EXPECT_GAME_SHA)

C1_SEQ = [
    (0x6f2bc760, 1, 'push ebp'),
    (0x6f2bc761, 2, 'mov ebp, esp'),
    (0x6f2bc763, 6, 'sub esp, 0x204'),
    (0x6f2bc769, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f2bc76e, 2, 'xor eax, ebp'),
    (0x6f2bc770, 3, 'mov dword ptr [ebp - 4], eax'),
    (0x6f2bc773, 1, 'push esi'),
    (0x6f2bc774, 1, 'push edi'),
    (0x6f2bc775, 2, 'mov edi, ecx'),
    (0x6f2bc777, 5, 'call 0x6f30d6f0'),
    (0x6f2bc77c, 2, 'xor eax, eax'),
    (0x6f2bc77e, 5, 'mov edx, 0x200'),
    (0x6f2bc783, 2, 'mov ecx, edi'),
    (0x6f2bc785, 6, 'mov word ptr [0x6fb662e8], ax'),
    (0x6f2bc78b, 5, 'call 0x6f09c700'),
    (0x6f2bc790, 4, 'or dword ptr [edi + 0x10], 2'),
    (0x6f2bc794, 2, 'mov ecx, edi'),
    (0x6f2bc796, 4, 'or dword ptr [edi + 0xc], 2'),
    (0x6f2bc79a, 2, 'push 0'),
    (0x6f2bc79c, 5, 'push 0x6f97f0e4'),
    (0x6f2bc7a1, 5, 'call 0x6f2c3680'),
    (0x6f2bc7a6, 6, 'mov dword ptr [edi + 0x3f8], eax'),
    (0x6f2bc7ac, 2, 'mov ecx, eax'),
    (0x6f2bc7ae, 2, 'mov edx, dword ptr [eax]'),
    (0x6f2bc7b0, 6, 'call dword ptr [edx + 0xd0]'),
    (0x6f2bc7b6, 2, 'xor edx, edx'),
    (0x6f2bc7b8, 5, 'mov ecx, 0x6f982e10'),
    (0x6f2bc7bd, 5, 'call 0x6f09ef40'),
    (0x6f2bc7c2, 2, 'mov esi, eax'),
    (0x6f2bc7c4, 2, 'test esi, esi'),
    (0x6f2bc7c6, 2, 'je 0x6f2bc7cb'),
    (0x6f2bc7c8, 3, 'inc dword ptr [esi + 4]'),
    (0x6f2bc7cb, 6, 'mov ecx, dword ptr [edi + 0x3d4]'),
    (0x6f2bc7d1, 2, 'test ecx, ecx'),
    (0x6f2bc7d3, 2, 'je 0x6f2bc7de'),
    (0x6f2bc7d5, 3, 'dec dword ptr [ecx + 4]'),
    (0x6f2bc7d8, 2, 'jne 0x6f2bc7de'),
    (0x6f2bc7da, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f2bc7dc, 2, 'call dword ptr [eax]'),
    (0x6f2bc7de, 2, 'xor edx, edx'),
    (0x6f2bc7e0, 6, 'mov dword ptr [edi + 0x3d4], esi'),
    (0x6f2bc7e6, 5, 'mov ecx, 0x6f982e20'),
    (0x6f2bc7eb, 5, 'call 0x6f09ef40'),
    (0x6f2bc7f0, 2, 'push 0'),
    (0x6f2bc7f2, 2, 'push 0'),
    (0x6f2bc7f4, 2, 'push 0'),
    (0x6f2bc7f6, 2, 'mov edx, eax'),
    (0x6f2bc7f8, 6, 'mov dword ptr [edi + 0x3e0], eax'),
    (0x6f2bc7fe, 5, 'mov ecx, 0x6f97c1d0'),
    (0x6f2bc803, 5, 'call 0x6f0909c0'),
    (0x6f2bc808, 1, 'push ecx'),
    (0x6f2bc809, 6, 'mov dword ptr [edi + 0x3dc], eax'),
    (0x6f2bc80f, 7, 'mov dword ptr [esp], 0x3e8f5c29'),
    (0x6f2bc816, 6, 'lea ecx, [eax + 0xb4]'),
    (0x6f2bc81c, 5, 'call 0x6f0bd960'),
    (0x6f2bc821, 1, 'push ecx'),
    (0x6f2bc822, 6, 'mov ecx, dword ptr [edi + 0x3dc]'),
    (0x6f2bc828, 6, 'add ecx, 0xb4'),
    (0x6f2bc82e, 7, 'mov dword ptr [esp], 0x3ec00000'),
    (0x6f2bc835, 5, 'call 0x6f0bd7c0'),
    (0x6f2bc83a, 6, 'mov ecx, dword ptr [edi + 0x3dc]'),
    (0x6f2bc840, 6, 'lea eax, [edi + 0xb4]'),
    (0x6f2bc846, 2, 'push 1'),
    (0x6f2bc848, 3, 'sub esp, 8'),
    (0x6f2bc84b, 6, 'add ecx, 0xb4'),
    (0x6f2bc851, 8, 'mov dword ptr [esp + 4], 0x3c4ccccd'),
    (0x6f2bc859, 7, 'mov dword ptr [esp], 0xbc23d70a'),
    (0x6f2bc860, 2, 'push 5'),
    (0x6f2bc862, 1, 'push eax'),
    (0x6f2bc863, 2, 'push 5'),
    (0x6f2bc865, 5, 'call 0x6f0bd8a0'),
    (0x6f2bc86a, 6, 'mov ecx, dword ptr [edi + 0x3dc]'),
    (0x6f2bc870, 2, 'push 1'),
    (0x6f2bc872, 1, 'push edi'),
    (0x6f2bc873, 2, 'push 2'),
    (0x6f2bc875, 5, 'call 0x6f29aa70'),
    (0x6f2bc87a, 6, 'push dword ptr [edi + 0x3dc]'),
    (0x6f2bc880, 6, 'lea ecx, [edi + 0x168]'),
    (0x6f2bc886, 5, 'call 0x6f7c0920'),
    (0x6f2bc88b, 2, 'xor edx, edx'),
    (0x6f2bc88d, 5, 'mov ecx, 0x6f982e34'),
    (0x6f2bc892, 5, 'call 0x6f09ef40'),
    (0x6f2bc897, 1, 'push eax'),
    (0x6f2bc898, 6, 'lea ecx, [edi + 0x168]'),
    (0x6f2bc89e, 5, 'call 0x6f7c0920'),
    (0x6f2bc8a3, 2, 'xor edx, edx'),
    (0x6f2bc8a5, 5, 'mov ecx, 0x6f982e4c'),
    (0x6f2bc8aa, 5, 'call 0x6f09ef40'),
    (0x6f2bc8af, 1, 'push eax'),
    (0x6f2bc8b0, 6, 'lea ecx, [edi + 0x168]'),
    (0x6f2bc8b6, 6, 'mov dword ptr [edi + 0x3f0], eax'),
    (0x6f2bc8bc, 5, 'call 0x6f7c0920'),
    (0x6f2bc8c1, 5, 'push 0x100'),
    (0x6f2bc8c6, 6, 'lea edx, [ebp - 0x104]'),
    (0x6f2bc8cc, 5, 'mov ecx, 0x6f97ff8c'),
    (0x6f2bc8d1, 5, 'call 0x6f090b00'),
    (0x6f2bc8d6, 6, 'mov ecx, dword ptr [edi + 0x3f0]'),
    (0x6f2bc8dc, 6, 'lea eax, [ebp - 0x104]'),
    (0x6f2bc8e2, 2, 'push -2'),
    (0x6f2bc8e4, 1, 'push eax'),
    (0x6f2bc8e5, 5, 'call 0x6f0b3af0'),
    (0x6f2bc8ea, 5, 'push 0x100'),
    (0x6f2bc8ef, 6, 'lea edx, [ebp - 0x104]'),
    (0x6f2bc8f5, 5, 'mov ecx, 0x6f982e60'),
    (0x6f2bc8fa, 5, 'call 0x6f090b00'),
    (0x6f2bc8ff, 6, 'mov ecx, dword ptr [edi + 0x3f0]'),
    (0x6f2bc905, 6, 'lea eax, [ebp - 0x104]'),
    (0x6f2bc90b, 2, 'push -2'),
    (0x6f2bc90d, 1, 'push eax'),
    (0x6f2bc90e, 5, 'call 0x6f0b3af0'),
    (0x6f2bc913, 5, 'call 0x6f214220'),
    (0x6f2bc918, 2, 'mov ecx, eax'),
    (0x6f2bc91a, 5, 'call 0x6f209810'),
    (0x6f2bc91f, 2, 'mov ecx, eax'),
    (0x6f2bc921, 5, 'call 0x6f214880'),
    (0x6f2bc926, 6, 'mov ecx, dword ptr [edi + 0x3f0]'),
    (0x6f2bc92c, 1, 'dec eax'),
    (0x6f2bc92d, 2, 'je 0x6f2bc936'),
    (0x6f2bc92f, 1, 'dec eax'),
    (0x6f2bc930, 2, 'jne 0x6f2bc936'),
    (0x6f2bc932, 2, 'push 1'),
    (0x6f2bc934, 2, 'jmp 0x6f2bc938'),
    (0x6f2bc936, 2, 'push 0'),
    (0x6f2bc938, 5, 'call 0x6f0b41a0'),
    (0x6f2bc93d, 6, 'mov ecx, dword ptr [edi + 0x3e0]'),
    (0x6f2bc943, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f2bc945, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f2bc94b, 2, 'xor edx, edx'),
    (0x6f2bc94d, 5, 'mov ecx, 0x6f982e68'),
    (0x6f2bc952, 5, 'call 0x6f09ef40'),
    (0x6f2bc957, 2, 'xor edx, edx'),
    (0x6f2bc959, 6, 'mov dword ptr [edi + 0x3e4], eax'),
    (0x6f2bc95f, 5, 'mov ecx, 0x6f982e7c'),
    (0x6f2bc964, 5, 'call 0x6f09ef40'),
    (0x6f2bc969, 2, 'xor edx, edx'),
    (0x6f2bc96b, 6, 'mov dword ptr [edi + 0x3e8], eax'),
    (0x6f2bc971, 5, 'mov ecx, 0x6f982e88'),
    (0x6f2bc976, 5, 'call 0x6f09ef40'),
    (0x6f2bc97b, 6, 'mov ecx, dword ptr [edi + 0x3e4]'),
    (0x6f2bc981, 6, 'mov dword ptr [edi + 0x3ec], eax'),
    (0x6f2bc987, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f2bc989, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f2bc98f, 10, 'mov dword ptr [edi + 0x40c], 0'),
    (0x6f2bc999, 5, 'call 0x6f214220'),
    (0x6f2bc99e, 2, 'mov ecx, eax'),
    (0x6f2bc9a0, 5, 'call 0x6f209810'),
    (0x6f2bc9a5, 2, 'mov ecx, eax'),
    (0x6f2bc9a7, 5, 'call 0x6f214670'),
    (0x6f2bc9ac, 2, 'xor edx, edx'),
    (0x6f2bc9ae, 6, 'mov dword ptr [edi + 0x404], eax'),
    (0x6f2bc9b4, 5, 'mov ecx, 0x6f982e9c'),
    (0x6f2bc9b9, 5, 'call 0x6f09ef40'),
    (0x6f2bc9be, 2, 'mov esi, eax'),
    (0x6f2bc9c0, 2, 'test esi, esi'),
    (0x6f2bc9c2, 2, 'je 0x6f2bc9c7'),
    (0x6f2bc9c4, 3, 'inc dword ptr [esi + 4]'),
    (0x6f2bc9c7, 6, 'mov ecx, dword ptr [edi + 0x400]'),
    (0x6f2bc9cd, 2, 'test ecx, ecx'),
    (0x6f2bc9cf, 2, 'je 0x6f2bc9da'),
    (0x6f2bc9d1, 3, 'dec dword ptr [ecx + 4]'),
    (0x6f2bc9d4, 2, 'jne 0x6f2bc9da'),
    (0x6f2bc9d6, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f2bc9d8, 2, 'call dword ptr [eax]'),
    (0x6f2bc9da, 2, 'xor edx, edx'),
    (0x6f2bc9dc, 6, 'mov dword ptr [edi + 0x400], esi'),
    (0x6f2bc9e2, 5, 'mov ecx, 0x6f982eb0'),
    (0x6f2bc9e7, 5, 'call 0x6f09ef40'),
    (0x6f2bc9ec, 6, 'mov dword ptr [edi + 0x3fc], eax'),
    (0x6f2bc9f2, 6, 'lea eax, [ebp - 0x204]'),
    (0x6f2bc9f8, 6, 'push dword ptr [0x6fb592f0]'),
    (0x6f2bc9fe, 5, 'push 0x6f982ec0'),
    (0x6f2bca03, 5, 'push 0x6f950b78'),
    (0x6f2bca08, 5, 'push 0x100'),
    (0x6f2bca0d, 1, 'push eax'),
    (0x6f2bca0e, 5, 'call 0x6f1205d4'),
    (0x6f2bca13, 6, 'mov eax, dword ptr [edi + 0x3fc]'),
    (0x6f2bca19, 6, 'lea ecx, [ebp - 0x204]'),
    (0x6f2bca1f, 3, 'add esp, 0x14'),
    (0x6f2bca22, 2, 'xor edx, edx'),
    (0x6f2bca24, 2, 'mov esi, dword ptr [eax]'),
    (0x6f2bca26, 2, 'push 0'),
    (0x6f2bca28, 2, 'push -1'),
    (0x6f2bca2a, 5, 'call 0x6f324ad0'),
    (0x6f2bca2f, 6, 'mov ecx, dword ptr [edi + 0x3fc]'),
    (0x6f2bca35, 1, 'push eax'),
    (0x6f2bca36, 6, 'call dword ptr [esi + 0xe8]'),
    (0x6f2bca3c, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f2bca3f, 5, 'mov eax, 1'),
    (0x6f2bca44, 1, 'pop edi'),
    (0x6f2bca45, 2, 'xor ecx, ebp'),
    (0x6f2bca47, 1, 'pop esi'),
    (0x6f2bca48, 5, 'call 0x6f771125'),
    (0x6f2bca4d, 2, 'mov esp, ebp'),
    (0x6f2bca4f, 1, 'pop ebp'),
    (0x6f2bca50, 3, 'ret 8'),
]

C2_SEQ = [
    (0x6f2be7a0, 1, 'push esi'),
    (0x6f2be7a1, 2, 'mov esi, ecx'),
    (0x6f2be7a3, 2, 'xor edx, edx'),
    (0x6f2be7a5, 5, 'mov ecx, 0x6f9857f8'),
    (0x6f2be7aa, 4, 'or dword ptr [esi + 0x10], 2'),
    (0x6f2be7ae, 4, 'or dword ptr [esi + 0xc], 2'),
    (0x6f2be7b2, 5, 'call 0x6f09ef40'),
    (0x6f2be7b7, 2, 'xor edx, edx'),
    (0x6f2be7b9, 6, 'mov dword ptr [esi + 0x3bc], eax'),
    (0x6f2be7bf, 5, 'mov ecx, 0x6f985804'),
    (0x6f2be7c4, 5, 'call 0x6f09ef40'),
    (0x6f2be7c9, 2, 'xor edx, edx'),
    (0x6f2be7cb, 6, 'mov dword ptr [esi + 0x3c0], eax'),
    (0x6f2be7d1, 5, 'mov ecx, 0x6f985814'),
    (0x6f2be7d6, 5, 'call 0x6f09ef40'),
    (0x6f2be7db, 2, 'xor edx, edx'),
    (0x6f2be7dd, 6, 'mov dword ptr [esi + 0x3c4], eax'),
    (0x6f2be7e3, 5, 'mov ecx, 0x6f985824'),
    (0x6f2be7e8, 5, 'call 0x6f09ef40'),
    (0x6f2be7ed, 2, 'xor edx, edx'),
    (0x6f2be7ef, 6, 'mov dword ptr [esi + 0x3c8], eax'),
    (0x6f2be7f5, 5, 'mov ecx, 0x6f97c350'),
    (0x6f2be7fa, 5, 'call 0x6f09ef40'),
    (0x6f2be7ff, 2, 'xor edx, edx'),
    (0x6f2be801, 6, 'mov dword ptr [esi + 0x3cc], eax'),
    (0x6f2be807, 5, 'mov ecx, 0x6f985834'),
    (0x6f2be80c, 5, 'call 0x6f09ef40'),
    (0x6f2be811, 2, 'xor edx, edx'),
    (0x6f2be813, 6, 'mov dword ptr [esi + 0x3d0], eax'),
    (0x6f2be819, 5, 'mov ecx, 0x6f98584c'),
    (0x6f2be81e, 5, 'call 0x6f09ef40'),
    (0x6f2be823, 2, 'xor edx, edx'),
    (0x6f2be825, 6, 'mov dword ptr [esi + 0x3d4], eax'),
    (0x6f2be82b, 5, 'mov ecx, 0x6f985864'),
    (0x6f2be830, 5, 'call 0x6f09ef40'),
    (0x6f2be835, 2, 'xor edx, edx'),
    (0x6f2be837, 6, 'mov dword ptr [esi + 0x3d8], eax'),
    (0x6f2be83d, 5, 'mov ecx, 0x6f985874'),
    (0x6f2be842, 5, 'call 0x6f09ef40'),
    (0x6f2be847, 2, 'xor edx, edx'),
    (0x6f2be849, 6, 'mov dword ptr [esi + 0x3dc], eax'),
    (0x6f2be84f, 5, 'mov ecx, 0x6f985884'),
    (0x6f2be854, 5, 'call 0x6f09ef40'),
    (0x6f2be859, 2, 'xor edx, edx'),
    (0x6f2be85b, 6, 'mov dword ptr [esi + 0x3e0], eax'),
    (0x6f2be861, 5, 'mov ecx, 0x6f985894'),
    (0x6f2be866, 5, 'call 0x6f09ef40'),
    (0x6f2be86b, 2, 'xor edx, edx'),
    (0x6f2be86d, 6, 'mov dword ptr [esi + 0x3e4], eax'),
    (0x6f2be873, 5, 'mov ecx, 0x6f9858ac'),
    (0x6f2be878, 5, 'call 0x6f09ef40'),
    (0x6f2be87d, 2, 'xor edx, edx'),
    (0x6f2be87f, 6, 'mov dword ptr [esi + 0x3e8], eax'),
    (0x6f2be885, 5, 'mov ecx, 0x6f9858bc'),
    (0x6f2be88a, 5, 'call 0x6f09ef40'),
    (0x6f2be88f, 2, 'xor edx, edx'),
    (0x6f2be891, 6, 'mov dword ptr [esi + 0x3ec], eax'),
    (0x6f2be897, 5, 'mov ecx, 0x6f9858cc'),
    (0x6f2be89c, 5, 'call 0x6f09ef40'),
    (0x6f2be8a1, 6, 'mov ecx, dword ptr [esi + 0x3bc]'),
    (0x6f2be8a7, 6, 'mov dword ptr [esi + 0x3f0], eax'),
    (0x6f2be8ad, 2, 'test ecx, ecx'),
    (0x6f2be8af, 6, 'je 0x6f2be956'),
    (0x6f2be8b5, 7, 'cmp dword ptr [esi + 0x3c0], 0'),
    (0x6f2be8bc, 6, 'je 0x6f2be956'),
    (0x6f2be8c2, 7, 'cmp dword ptr [esi + 0x3c4], 0'),
    (0x6f2be8c9, 6, 'je 0x6f2be956'),
    (0x6f2be8cf, 7, 'cmp dword ptr [esi + 0x3c8], 0'),
    (0x6f2be8d6, 2, 'je 0x6f2be956'),
    (0x6f2be8d8, 7, 'cmp dword ptr [esi + 0x3cc], 0'),
    (0x6f2be8df, 2, 'je 0x6f2be956'),
    (0x6f2be8e1, 7, 'cmp dword ptr [esi + 0x3d0], 0'),
    (0x6f2be8e8, 2, 'je 0x6f2be956'),
    (0x6f2be8ea, 7, 'cmp dword ptr [esi + 0x3e4], 0'),
    (0x6f2be8f1, 2, 'je 0x6f2be956'),
    (0x6f2be8f3, 7, 'cmp dword ptr [esi + 0x3e8], 0'),
    (0x6f2be8fa, 2, 'je 0x6f2be956'),
    (0x6f2be8fc, 7, 'cmp dword ptr [esi + 0x3ec], 0'),
    (0x6f2be903, 2, 'je 0x6f2be956'),
    (0x6f2be905, 2, 'test eax, eax'),
    (0x6f2be907, 2, 'je 0x6f2be956'),
    (0x6f2be909, 7, 'cmp dword ptr [esi + 0x3d4], 0'),
    (0x6f2be910, 2, 'je 0x6f2be956'),
    (0x6f2be912, 7, 'cmp dword ptr [esi + 0x3d8], 0'),
    (0x6f2be919, 2, 'je 0x6f2be956'),
    (0x6f2be91b, 7, 'cmp dword ptr [esi + 0x3dc], 0'),
    (0x6f2be922, 2, 'je 0x6f2be956'),
    (0x6f2be924, 7, 'cmp dword ptr [esi + 0x3e0], 0'),
    (0x6f2be92b, 2, 'je 0x6f2be956'),
    (0x6f2be92d, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f2be92f, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f2be935, 6, 'mov ecx, dword ptr [esi + 0x3c0]'),
    (0x6f2be93b, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f2be93d, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f2be943, 10, 'mov dword ptr [esi + 0x3a0], 1'),
    (0x6f2be94d, 5, 'mov eax, 1'),
    (0x6f2be952, 1, 'pop esi'),
    (0x6f2be953, 3, 'ret 8'),
    (0x6f2be956, 2, 'xor eax, eax'),
    (0x6f2be958, 1, 'pop esi'),
    (0x6f2be959, 3, 'ret 8'),
]

S13_SEQ = [
    (0x6f0c2760, 1, 'push ebp'),
    (0x6f0c2761, 2, 'mov ebp, esp'),
    (0x6f0c2763, 3, 'sub esp, 0x14'),
    (0x6f0c2766, 1, 'push ebx'),
    (0x6f0c2767, 1, 'push esi'),
    (0x6f0c2768, 2, 'mov esi, ecx'),
    (0x6f0c276a, 1, 'push edi'),
    (0x6f0c276b, 6, 'mov edi, dword ptr [esi + 0x178]'),
    (0x6f0c2771, 3, 'mov dword ptr [ebp - 4], edi'),
    (0x6f0c2774, 2, 'test edi, edi'),
    (0x6f0c2776, 2, 'je 0x6f0c27e7'),
    (0x6f0c2778, 2, 'mov eax, dword ptr [esi]'),
    (0x6f0c277a, 3, 'lea ecx, [ebp - 0x14]'),
    (0x6f0c277d, 3, 'xorps xmm0, xmm0'),
    (0x6f0c2780, 1, 'push ecx'),
    (0x6f0c2781, 2, 'mov ecx, esi'),
    (0x6f0c2783, 4, 'movups xmmword ptr [ebp - 0x14], xmm0'),
    (0x6f0c2787, 3, 'call dword ptr [eax + 0x10]'),
    (0x6f0c278a, 2, 'test eax, eax'),
    (0x6f0c278c, 2, 'je 0x6f0c27e7'),
    (0x6f0c278e, 2, 'test edi, edi'),
    (0x6f0c2790, 2, 'je 0x6f0c27da'),
    (0x6f0c2792, 2, 'xor ebx, ebx'),
    (0x6f0c2794, 6, 'mov edi, dword ptr [esi + 0x17c]'),
    (0x6f0c279a, 2, 'add edi, ebx'),
    (0x6f0c279c, 3, 'push dword ptr [edi + 0xc]'),
    (0x6f0c279f, 5, 'movss xmm0, dword ptr [edi + 8]'),
    (0x6f0c27a4, 3, 'lea eax, [edi + 4]'),
    (0x6f0c27a7, 1, 'push ecx'),
    (0x6f0c27a8, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f0c27ad, 2, 'mov ecx, esi'),
    (0x6f0c27af, 1, 'push eax'),
    (0x6f0c27b0, 2, 'push dword ptr [edi]'),
    (0x6f0c27b2, 5, 'call 0x6f0c2100'),
    (0x6f0c27b7, 2, 'mov eax, dword ptr [edi]'),
    (0x6f0c27b9, 2, 'test eax, eax'),
    (0x6f0c27bb, 2, 'je 0x6f0c27cc'),
    (0x6f0c27bd, 2, 'push 0'),
    (0x6f0c27bf, 2, 'push -1'),
    (0x6f0c27c1, 5, 'push 0x6f950b70'),
    (0x6f0c27c6, 1, 'push eax'),
    (0x6f0c27c7, 5, 'call 0x6f1205ce'),
    (0x6f0c27cc, 3, 'add ebx, 0x10'),
    (0x6f0c27cf, 6, 'mov dword ptr [edi], 0'),
    (0x6f0c27d5, 3, 'dec dword ptr [ebp - 4]'),
    (0x6f0c27d8, 2, 'jne 0x6f0c2794'),
    (0x6f0c27da, 2, 'push 0'),
    (0x6f0c27dc, 6, 'lea ecx, [esi + 0x174]'),
    (0x6f0c27e2, 5, 'call 0x6f0c2c90'),
    (0x6f0c27e7, 7, 'cmp dword ptr [esi + 0x128], 0'),
    (0x6f0c27ee, 6, 'je 0x6f0c28cd'),
    (0x6f0c27f4, 2, 'xor edi, edi'),
    (0x6f0c27f6, 6, 'cmp dword ptr [esi + 0x124], edi'),
    (0x6f0c27fc, 6, 'jbe 0x6f0c28cd'),
    (0x6f0c2802, 5, 'movss xmm2, dword ptr [ebp + 8]'),
    (0x6f0c2807, 2, 'xor ebx, ebx'),
    (0x6f0c2809, 7, 'lea esp, [esp]'),
    (0x6f0c2810, 6, 'mov eax, dword ptr [esi + 0x18c]'),
    (0x6f0c2816, 4, 'mov ecx, dword ptr [ebx + eax + 8]'),
    (0x6f0c281a, 7, 'cmp dword ptr [ecx + 0xd4], 0'),
    (0x6f0c2821, 6, 'jne 0x6f0c28bd'),
    (0x6f0c2827, 8, 'movss xmm0, dword ptr [ecx + 0xcc]'),
    (0x6f0c282f, 3, 'xorps xmm1, xmm1'),
    (0x6f0c2832, 3, 'ucomiss xmm0, xmm1'),
    (0x6f0c2835, 1, 'lahf '),
    (0x6f0c2836, 3, 'test ah, 0x44'),
    (0x6f0c2839, 2, 'jnp 0x6f0c2869'),
    (0x6f0c283b, 4, 'subss xmm0, xmm2'),
    (0x6f0c283f, 3, 'comiss xmm1, xmm0'),
    (0x6f0c2842, 8, 'movss dword ptr [ecx + 0xcc], xmm0'),
    (0x6f0c284a, 2, 'jbe 0x6f0c28bd'),
    (0x6f0c284c, 8, 'movss xmm0, dword ptr [ecx + 0xd0]'),
    (0x6f0c2854, 3, 'ucomiss xmm0, xmm1'),
    (0x6f0c2857, 1, 'lahf '),
    (0x6f0c2858, 3, 'test ah, 0x44'),
    (0x6f0c285b, 2, 'jnp 0x6f0c2883'),
    (0x6f0c285d, 10, 'mov dword ptr [ecx + 0xcc], 0'),
    (0x6f0c2867, 2, 'jmp 0x6f0c28bd'),
    (0x6f0c2869, 8, 'movss xmm0, dword ptr [ecx + 0xd0]'),
    (0x6f0c2871, 3, 'ucomiss xmm0, xmm1'),
    (0x6f0c2874, 1, 'lahf '),
    (0x6f0c2875, 3, 'test ah, 0x44'),
    (0x6f0c2878, 2, 'jnp 0x6f0c28bd'),
    (0x6f0c287a, 4, 'subss xmm0, xmm2'),
    (0x6f0c287e, 3, 'comiss xmm1, xmm0'),
    (0x6f0c2881, 2, 'jbe 0x6f0c288d'),
    (0x6f0c2883, 1, 'push ecx'),
    (0x6f0c2884, 2, 'mov ecx, esi'),
    (0x6f0c2886, 5, 'call 0x6f0c2450'),
    (0x6f0c288b, 2, 'jmp 0x6f0c28b8'),
    (0x6f0c288d, 8, 'movss dword ptr [ecx + 0xd0], xmm0'),
    (0x6f0c2895, 8, 'divss xmm0, dword ptr [esi + 0x14c]'),
    (0x6f0c289d, 8, 'mulss xmm0, dword ptr [0x6f956ab0]'),
    (0x6f0c28a5, 4, 'cvttss2si eax, xmm0'),
    (0x6f0c28a9, 3, 'mov byte ptr [ecx + 7], al'),
    (0x6f0c28ac, 3, 'lea eax, [ecx + 4]'),
    (0x6f0c28af, 1, 'push eax'),
    (0x6f0c28b0, 3, 'add ecx, 8'),
    (0x6f0c28b3, 5, 'call 0x6f0bfa30'),
    (0x6f0c28b8, 5, 'movss xmm2, dword ptr [ebp + 8]'),
    (0x6f0c28bd, 1, 'inc edi'),
    (0x6f0c28be, 3, 'add ebx, 0xc'),
    (0x6f0c28c1, 6, 'cmp edi, dword ptr [esi + 0x124]'),
    (0x6f0c28c7, 6, 'jb 0x6f0c2810'),
    (0x6f0c28cd, 1, 'pop edi'),
    (0x6f0c28ce, 1, 'pop esi'),
    (0x6f0c28cf, 1, 'pop ebx'),
    (0x6f0c28d0, 2, 'mov esp, ebp'),
    (0x6f0c28d2, 1, 'pop ebp'),
    (0x6f0c28d3, 3, 'ret 4'),
]

CF13_SEQ = [
    (0x6f0a2270, 1, 'push esi'),
    (0x6f0a2271, 2, 'mov esi, ecx'),
    (0x6f0a2273, 6, 'mov eax, dword ptr [esi + 0x158]'),
    (0x6f0a2279, 2, 'test eax, eax'),
    (0x6f0a227b, 2, 'jle 0x6f0a227f'),
    (0x6f0a227d, 2, 'jne 0x6f0a2289'),
    (0x6f0a227f, 6, 'mov eax, dword ptr [esi + 0x14c]'),
    (0x6f0a2285, 2, 'test eax, eax'),
    (0x6f0a2287, 2, 'jle 0x6f0a22a8'),
    (0x6f0a2289, 2, 'push 4'),
    (0x6f0a228b, 5, 'call 0x6f0a1480'),
    (0x6f0a2290, 2, 'test eax, eax'),
    (0x6f0a2292, 2, 'jne 0x6f0a22a8'),
    (0x6f0a2294, 1, 'push eax'),
    (0x6f0a2295, 1, 'push eax'),
    (0x6f0a2296, 2, 'mov ecx, esi'),
    (0x6f0a2298, 5, 'call 0x6f0a2800'),
    (0x6f0a229d, 2, 'push 0'),
    (0x6f0a229f, 2, 'push 0'),
    (0x6f0a22a1, 2, 'mov ecx, esi'),
    (0x6f0a22a3, 5, 'call 0x6f0a2840'),
    (0x6f0a22a8, 1, 'pop esi'),
    (0x6f0a22a9, 1, 'ret '),
]

CASCADE_SEQ = [
    (0x6f0b9410, 1, 'push esi'),
    (0x6f0b9411, 1, 'push edi'),
    (0x6f0b9412, 2, 'mov edi, ecx'),
    (0x6f0b9414, 3, 'mov ecx, dword ptr [edi + 0x7c]'),
    (0x6f0b9417, 2, 'test ecx, ecx'),
    (0x6f0b9419, 2, 'je 0x6f0b9441'),
    (0x6f0b941b, 6, 'mov edx, dword ptr [edi + 0x80]'),
    (0x6f0b9421, 5, 'call 0x6f0c9000'),
    (0x6f0b9426, 2, 'push 0'),
    (0x6f0b9428, 5, 'push 0xd3'),
    (0x6f0b942d, 5, 'push 0x6f95c910'),
    (0x6f0b9432, 3, 'push dword ptr [edi + 0x7c]'),
    (0x6f0b9435, 5, 'call 0x6f1205ce'),
    (0x6f0b943a, 7, 'mov dword ptr [edi + 0x7c], 0'),
    (0x6f0b9441, 6, 'mov esi, dword ptr [edi + 0xd8]'),
    (0x6f0b9447, 2, 'test esi, esi'),
    (0x6f0b9449, 2, 'jle 0x6f0b945f'),
    (0x6f0b944b, 2, 'jmp 0x6f0b9450'),
    (0x6f0b944d, 3, 'lea ecx, [ecx]'),
    (0x6f0b9450, 3, 'mov ecx, dword ptr [esi + 8]'),
    (0x6f0b9453, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f0b9455, 3, 'call dword ptr [eax + 0x34]'),
    (0x6f0b9458, 3, 'mov esi, dword ptr [esi + 4]'),
    (0x6f0b945b, 2, 'test esi, esi'),
    (0x6f0b945d, 2, 'jg 0x6f0b9450'),
    (0x6f0b945f, 6, 'mov esi, dword ptr [edi + 0x120]'),
    (0x6f0b9465, 2, 'test esi, esi'),
    (0x6f0b9467, 2, 'jle 0x6f0b947f'),
    (0x6f0b9469, 7, 'lea esp, [esp]'),
    (0x6f0b9470, 3, 'mov ecx, dword ptr [esi + 8]'),
    (0x6f0b9473, 5, 'call 0x6f0b9410'),
    (0x6f0b9478, 3, 'mov esi, dword ptr [esi + 4]'),
    (0x6f0b947b, 2, 'test esi, esi'),
    (0x6f0b947d, 2, 'jg 0x6f0b9470'),
    (0x6f0b947f, 1, 'pop edi'),
    (0x6f0b9480, 1, 'pop esi'),
    (0x6f0b9481, 1, 'ret '),
]

GATE94C0_SEQ = [
    (0x6f0b94c0, 1, 'push esi'),
    (0x6f0b94c1, 2, 'mov esi, ecx'),
    (0x6f0b94c3, 4, 'cmp dword ptr [esi + 0x74], 1'),
    (0x6f0b94c7, 2, 'je 0x6f0b94de'),
    (0x6f0b94c9, 5, 'call 0x6f0b9410'),
    (0x6f0b94ce, 3, 'mov ecx, dword ptr [esi + 0x68]'),
    (0x6f0b94d1, 1, 'push esi'),
    (0x6f0b94d2, 5, 'call 0x6f0b83e0'),
    (0x6f0b94d7, 7, 'mov dword ptr [esi + 0x74], 1'),
    (0x6f0b94de, 1, 'pop esi'),
    (0x6f0b94df, 1, 'ret '),
]

AC0_SEQ = [
    (0x6f350ac0, 6, 'mov ecx, dword ptr [0x6fbe4238]'),
    (0x6f350ac6, 2, 'test ecx, ecx'),
    (0x6f350ac8, 2, 'je 0x6f350ae3'),
    (0x6f350aca, 4, 'movzx eax, word ptr [ecx + 0x28]'),
    (0x6f350ace, 1, 'push eax'),
    (0x6f350acf, 5, 'call 0x6f1c3330'),
    (0x6f350ad4, 2, 'test eax, eax'),
    (0x6f350ad6, 2, 'je 0x6f350ae3'),
    (0x6f350ad8, 6, 'lea ecx, [eax + 0xf0]'),
    (0x6f350ade, 5, 'jmp 0x6f039860'),
    (0x6f350ae3, 2, 'xor eax, eax'),
    (0x6f350ae5, 1, 'ret '),
]

CHK_SEQ = [
    (0x6f33bc20, 5, 'mov eax, dword ptr [0x6fb694a4]'),
    (0x6f33bc25, 2, 'test al, 8'),
    (0x6f33bc27, 2, 'je 0x6f33bc48'),
    (0x6f33bc29, 2, 'test ecx, ecx'),
    (0x6f33bc2b, 2, 'je 0x6f33bc48'),
    (0x6f33bc2d, 5, 'test eax, 0x100'),
    (0x6f33bc32, 2, 'je 0x6f33bc5d'),
    (0x6f33bc34, 2, 'push 0'),
    (0x6f33bc36, 2, 'push 0'),
    (0x6f33bc38, 2, 'push 0'),
    (0x6f33bc3a, 2, 'push 0'),
    (0x6f33bc3c, 2, 'push 0'),
    (0x6f33bc3e, 2, 'push 0'),
    (0x6f33bc40, 2, 'xor edx, edx'),
    (0x6f33bc42, 5, 'call 0x6f32da10'),
    (0x6f33bc47, 1, 'ret '),
    (0x6f33bc48, 5, 'mov eax, dword ptr [0x6fb69490]'),
    (0x6f33bc4d, 5, 'push 0x6f989af4'),
    (0x6f33bc52, 2, 'push 0'),
    (0x6f33bc54, 1, 'push eax'),
    (0x6f33bc55, 2, 'mov ecx, dword ptr [eax]'),
    (0x6f33bc57, 3, 'call dword ptr [ecx + 0xc]'),
    (0x6f33bc5a, 3, 'add esp, 0xc'),
    (0x6f33bc5d, 1, 'ret '),
]

TXT_SEQ = [
    (0x6f3bec10, 1, 'push ebp'),
    (0x6f3bec11, 2, 'mov ebp, esp'),
    (0x6f3bec13, 6, 'sub esp, 0x118'),
    (0x6f3bec19, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f3bec1e, 2, 'xor eax, ebp'),
    (0x6f3bec20, 3, 'mov dword ptr [ebp - 4], eax'),
    (0x6f3bec23, 1, 'push esi'),
    (0x6f3bec24, 3, 'mov esi, dword ptr [ebp + 0xc]'),
    (0x6f3bec27, 1, 'push edi'),
    (0x6f3bec28, 2, 'mov edi, ecx'),
    (0x6f3bec2a, 6, 'mov dword ptr [ebp - 0x118], edi'),
    (0x6f3bec30, 2, 'test esi, esi'),
    (0x6f3bec32, 6, 'je 0x6f3bed8f'),
    (0x6f3bec38, 1, 'push ebx'),
    (0x6f3bec39, 5, 'call 0x6f350ac0'),
    (0x6f3bec3e, 2, 'test eax, eax'),
    (0x6f3bec40, 2, 'je 0x6f3becbb'),
    (0x6f3bec42, 6, 'push dword ptr [edi + 0x150]'),
    (0x6f3bec48, 6, 'mov ecx, dword ptr [0x6fbe4238]'),
    (0x6f3bec4e, 5, 'call 0x6f1c3330'),
    (0x6f3bec53, 2, 'push 1'),
    (0x6f3bec55, 2, 'mov ecx, eax'),
    (0x6f3bec57, 5, 'call 0x6f24a890'),
    (0x6f3bec5c, 3, 'push dword ptr [ebp + 0x10]'),
    (0x6f3bec5f, 6, 'mov edi, dword ptr [edi + 0x12c]'),
    (0x6f3bec65, 2, 'mov ebx, eax'),
    (0x6f3bec67, 1, 'push esi'),
    (0x6f3bec68, 6, 'mov esi, dword ptr [ebp - 0x118]'),
    (0x6f3bec6e, 6, 'mov ecx, dword ptr [esi + 0x12c]'),
    (0x6f3bec74, 5, 'call 0x6f0c0470'),
    (0x6f3bec79, 1, 'push ecx'),
    (0x6f3bec7a, 6, 'mov ecx, dword ptr [esi + 0x12c]'),
    (0x6f3bec80, 3, 'fstp dword ptr [esp]'),
    (0x6f3bec83, 5, 'call 0x6f0c0460'),
    (0x6f3bec88, 2, 'mov edx, dword ptr [edi]'),
    (0x6f3bec8a, 2, 'mov ecx, edi'),
    (0x6f3bec8c, 2, 'mov esi, eax'),
    (0x6f3bec8e, 3, 'mov edx, dword ptr [edx + 0x18]'),
    (0x6f3bec91, 2, 'call edx'),
    (0x6f3bec93, 1, 'push ecx'),
    (0x6f3bec94, 2, 'test ebx, ebx'),
    (0x6f3bec96, 5, 'mov ecx, 0x6f965c00'),
    (0x6f3bec9b, 2, 'mov edx, esi'),
    (0x6f3bec9d, 3, 'cmovne ecx, ebx'),
    (0x6f3beca0, 3, 'fstp dword ptr [esp]'),
    (0x6f3beca3, 5, 'call 0x6f2a2540'),
    (0x6f3beca8, 1, 'pop ebx'),
    (0x6f3beca9, 1, 'pop edi'),
    (0x6f3becaa, 1, 'pop esi'),
    (0x6f3becab, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f3becae, 2, 'xor ecx, ebp'),
    (0x6f3becb0, 5, 'call 0x6f771125'),
    (0x6f3becb5, 2, 'mov esp, ebp'),
    (0x6f3becb7, 1, 'pop ebp'),
    (0x6f3becb8, 3, 'ret 0xc'),
    (0x6f3becbb, 3, 'mov eax, dword ptr [ebp + 8]'),
    (0x6f3becbe, 3, 'cmp eax, 3'),
    (0x6f3becc1, 2, 'ja 0x6f3bed30'),
    (0x6f3becc3, 7, 'jmp dword ptr [eax*4 + 0x6f3beda4]'),
    (0x6f3becca, 3, 'push dword ptr [ebp + 0x10]'),
    (0x6f3beccd, 2, 'mov edx, esi'),
    (0x6f3beccf, 5, 'mov ecx, 0x6f991fdc'),
    (0x6f3becd4, 5, 'call 0x6f090b00'),
    (0x6f3becd9, 1, 'pop ebx'),
    (0x6f3becda, 1, 'pop edi'),
    (0x6f3becdb, 1, 'pop esi'),
    (0x6f3becdc, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f3becdf, 2, 'xor ecx, ebp'),
    (0x6f3bece1, 5, 'call 0x6f771125'),
    (0x6f3bece6, 2, 'mov esp, ebp'),
    (0x6f3bece8, 1, 'pop ebp'),
    (0x6f3bece9, 3, 'ret 0xc'),
    (0x6f3becec, 3, 'push dword ptr [ebp + 0x10]'),
    (0x6f3becef, 2, 'mov edx, esi'),
    (0x6f3becf1, 5, 'mov ecx, 0x6f991fe8'),
    (0x6f3becf6, 5, 'call 0x6f090b00'),
    (0x6f3becfb, 1, 'pop ebx'),
    (0x6f3becfc, 1, 'pop edi'),
    (0x6f3becfd, 1, 'pop esi'),
    (0x6f3becfe, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f3bed01, 2, 'xor ecx, ebp'),
    (0x6f3bed03, 5, 'call 0x6f771125'),
    (0x6f3bed08, 2, 'mov esp, ebp'),
    (0x6f3bed0a, 1, 'pop ebp'),
    (0x6f3bed0b, 3, 'ret 0xc'),
    (0x6f3bed0e, 3, 'push dword ptr [ebp + 0x10]'),
    (0x6f3bed11, 2, 'mov edx, esi'),
    (0x6f3bed13, 5, 'mov ecx, 0x6f991ff4'),
    (0x6f3bed18, 5, 'call 0x6f090b00'),
    (0x6f3bed1d, 1, 'pop ebx'),
    (0x6f3bed1e, 1, 'pop edi'),
    (0x6f3bed1f, 1, 'pop esi'),
    (0x6f3bed20, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f3bed23, 2, 'xor ecx, ebp'),
    (0x6f3bed25, 5, 'call 0x6f771125'),
    (0x6f3bed2a, 2, 'mov esp, ebp'),
    (0x6f3bed2c, 1, 'pop ebp'),
    (0x6f3bed2d, 3, 'ret 0xc'),
    (0x6f3bed30, 3, 'lea ebx, [eax - 2]'),
    (0x6f3bed33, 1, 'push ebx'),
    (0x6f3bed34, 5, 'push 0x6f993ec4'),
    (0x6f3bed39, 6, 'lea eax, [ebp - 0x114]'),
    (0x6f3bed3f, 5, 'push 0x104'),
    (0x6f3bed44, 1, 'push eax'),
    (0x6f3bed45, 5, 'call 0x6f1205d4'),
    (0x6f3bed4a, 3, 'mov edi, dword ptr [ebp + 0x10]'),
    (0x6f3bed4d, 6, 'lea ecx, [ebp - 0x114]'),
    (0x6f3bed53, 3, 'add esp, 0x10'),
    (0x6f3bed56, 2, 'mov edx, esi'),
    (0x6f3bed58, 1, 'push edi'),
    (0x6f3bed59, 5, 'call 0x6f090b00'),
    (0x6f3bed5e, 2, 'test eax, eax'),
    (0x6f3bed60, 2, 'jne 0x6f3bed8e'),
    (0x6f3bed62, 1, 'push edi'),
    (0x6f3bed63, 2, 'mov edx, esi'),
    (0x6f3bed65, 5, 'mov ecx, 0x6f991ff4'),
    (0x6f3bed6a, 5, 'call 0x6f090b00'),
    (0x6f3bed6f, 1, 'push ebx'),
    (0x6f3bed70, 5, 'push 0x6f972c44'),
    (0x6f3bed75, 3, 'lea eax, [ebp - 0x10]'),
    (0x6f3bed78, 2, 'push 0xa'),
    (0x6f3bed7a, 1, 'push eax'),
    (0x6f3bed7b, 5, 'call 0x6f1205d4'),
    (0x6f3bed80, 3, 'add esp, 0x10'),
    (0x6f3bed83, 3, 'lea eax, [ebp - 0x10]'),
    (0x6f3bed86, 1, 'push edi'),
    (0x6f3bed87, 1, 'push eax'),
    (0x6f3bed88, 1, 'push esi'),
    (0x6f3bed89, 5, 'call 0x6f12063a'),
    (0x6f3bed8e, 1, 'pop ebx'),
    (0x6f3bed8f, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f3bed92, 1, 'pop edi'),
    (0x6f3bed93, 2, 'xor ecx, ebp'),
    (0x6f3bed95, 1, 'pop esi'),
    (0x6f3bed96, 5, 'call 0x6f771125'),
    (0x6f3bed9b, 2, 'mov esp, ebp'),
    (0x6f3bed9d, 1, 'pop ebp'),
    (0x6f3bed9e, 3, 'ret 0xc'),
    (0x6f3beda1, 3, 'lea ecx, [ecx]'),
]

THUNK_SEQ = [
    (0x6f3a4a10, 5, 'call 0x6f392990'),
    (0x6f3a4a15, 5, 'mov eax, 1'),
    (0x6f3a4a1a, 1, 'ret '),
]

BODY_B_SEQ = [
    (0x6f3a49c0, 1, 'push ebp'),
    (0x6f3a49c1, 2, 'mov ebp, esp'),
    (0x6f3a49c3, 5, 'movss xmm0, dword ptr [ebp + 8]'),
    (0x6f3a49c8, 1, 'push esi'),
    (0x6f3a49c9, 1, 'push ecx'),
    (0x6f3a49ca, 2, 'mov esi, ecx'),
    (0x6f3a49cc, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3a49d1, 5, 'call 0x6f0bc0c0'),
    (0x6f3a49d6, 8, 'movss xmm0, dword ptr [esi + 0x150]'),
    (0x6f3a49de, 5, 'subss xmm0, dword ptr [ebp + 8]'),
    (0x6f3a49e3, 7, 'comiss xmm0, dword ptr [0x6f950d84]'),
    (0x6f3a49ea, 8, 'movss dword ptr [esi + 0x150], xmm0'),
    (0x6f3a49f2, 2, 'ja 0x6f3a4a0b'),
    (0x6f3a49f4, 2, 'mov eax, dword ptr [esi]'),
    (0x6f3a49f6, 2, 'mov ecx, esi'),
    (0x6f3a49f8, 6, 'push dword ptr [esi + 0x154]'),
    (0x6f3a49fe, 10, 'mov dword ptr [esi + 0x150], 0x3e800000'),
    (0x6f3a4a08, 3, 'call dword ptr [eax + 0x78]'),
    (0x6f3a4a0b, 1, 'pop esi'),
    (0x6f3a4a0c, 1, 'pop ebp'),
    (0x6f3a4a0d, 3, 'ret 4'),
    (0x6f3a4a10, 5, 'call 0x6f392990'),
    (0x6f3a4a15, 5, 'mov eax, 1'),
    (0x6f3a4a1a, 1, 'ret '),
]

C1_END = 0x6f2bca53
C2_END = 0x6f2be95c
S13_END = 0x6f0c28d6
CF13_END = 0x6f0a22aa
CASCADE_END = 0x6f0b9482
GATE_END = 0x6f0b94e0
AC0_END = 0x6f350ae6
CHK_END = 0x6f33bc5e
TXT_END = 0x6f3beda4
THUNK_END = 0x6f3a4a1b
BODYB_END = 0x6f3a4a1b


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


def _dispatch34_disp32():
    n = 0
    needle = struct.pack("<I", 0x34)
    off = 0
    while True:
        k = traw.find(needle, off)
        if k < 0 or k >= trsize - 4:
            break
        if k >= 2:
            modrm = traw[k - 1]
            op = traw[k - 2]
            if op == 0xFF and (modrm >> 6) == 2 and ((modrm >> 3) & 7) in (2, 4):
                n += 1
        off = k + 1
    return n


def _fwd_scan():
    """帧带 11 槽装载（op=0x8B mod=10 base ebp/esi/edi）→0x60B 内 [同 reg+0x34] 派发——恰 0 断言。"""
    BAND = (0x3E4, 0x3E8, 0x3EC, 0x3F0, 0x3F4, 0x3FC, 0x400, 0x404, 0x41C, 0x424, 0x428)
    hits = 0
    for slot in BAND:
        needle = struct.pack("<I", slot)
        off = 0
        while True:
            k = traw.find(needle, off)
            if k < 0 or k >= trsize - 4:
                break
            if k >= 2:
                modrm = traw[k - 1]
                op = traw[k - 2]
                if op == 0x8B and (modrm >> 6) == 2 and (modrm & 7) in (5, 6, 7):
                    dst = (modrm >> 3) & 7
                    win = traw[k + 4 : k + 4 + 0x60]
                    for j in range(len(win) - 2):
                        if win[j] == 0xFF:
                            m2 = win[j + 1]
                            if (
                                (m2 & 0xC7) == 0x40
                                and ((m2 >> 3) & 7) in (2, 4)
                                and (m2 & 7) == dst
                                and win[j + 2] == 0x34
                            ):
                                hits += 1
                            if m2 in (0x54, 0x64) and win[j + 2] == 0x24 and win[j + 3] == 0x34 and dst == 4:
                                hits += 1
            off = k + 1
    return hits


def _host_has_band_mov(entry):
    """宿主体内帧带 disp32 的 mov 形成员访问（读/写）——28 站宿主全零断言用。"""
    BAND = (0x3E4, 0x3E8, 0x3EC, 0x3F0, 0x3F4, 0x3FC, 0x400, 0x404, 0x41C, 0x424, 0x428)
    o = va2off(entry)
    for it in md.disasm(data[o : o + 0x2000], entry):
        if it.mnemonic == "mov" and it.op_str.count("[") == 1:
            for slot in BAND:
                if f"+ {slot:#x}" in it.op_str or f", {slot:#x}" in it.op_str:
                    # 形如 [reg + 0x3e4] 的 mov 成员访问
                    if "ptr [" in it.op_str and f"{slot:#x}" in it.op_str:
                        return True
        if it.mnemonic in ("ret", "jmp"):
            k = o + it.address - entry + it.size
            nxt = data[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] in PROLOGUES:
                break
    return False


def _host_entry(st):
    off = va2off(st)
    for p in range(off - 1, max(traw_off, off - 0x600), -1):
        if data[p : p + 3] in PROLOGUES:
            return tva + (p - traw_off)
    return None


DISP34 = [0x6f02f119, 0x6f099454, 0x6f0b7ef6, 0x6f0b9455, 0x6f0e2e1f, 0x6f108b26, 0x6f14d118, 0x6f1502ab, 0x6f1505d1, 0x6f164961, 0x6f185fbb, 0x6f186fa9, 0x6f28442a, 0x6f6cbd0c, 0x6f6cc117, 0x6f74d631, 0x6f74f6ea, 0x6f74f72b, 0x6f75686c, 0x6f756b3a, 0x6f75b577, 0x6f75b7f1, 0x6f78b65c, 0x6f84b4fa, 0x6f84ee41, 0x6f852158, 0x6f873120, 0x6f873138]


# ═══ F1 面① [0x3ec] 槽写方普查＋异类归判 ═══
W3E4 = [0x6f2bc959, 0x6f2be86d, 0x6f34af61, 0x6f4145b7, 0x6f417977, 0x6f7fdae1, 0x6f7fdd69, 0x6f804b1a]
W3E8 = [0x6f2a8281, 0x6f2bc96b, 0x6f2be87f, 0x6f34b16c, 0x6f7fdae7, 0x6f7fdd6f, 0x6f804b20]
W3EC = [0x6f1c3614, 0x6f2bc981, 0x6f2be891, 0x6f34b27b, 0x6f47f133]
W3F0 = [0x6f2bc8b6, 0x6f2be8a7, 0x6f34b060, 0x6f47f13c, 0x6f804564, 0x6f804a10, 0x6f804a54, 0x6f804c15]
eq("F1 [x+0x3e4] 写站恰 8", slot_stations(0x3E4), W3E4)
eq("F1 [x+0x3e8] 写站恰 7", slot_stations(0x3E8), W3E8)
eq("F1 [x+0x3ec] 写站恰 5", slot_stations(0x3EC), W3EC)
eq("F1 [x+0x3f0] 写站恰 8", slot_stations(0x3F0), W3F0)
eq("F1 ctor store 0x3e4", one_insn(0x6F34AF61), (1865723745, 6, 'mov dword ptr [edi + 0x3e4], eax'))
eq("F1 ctor store 0x3e8", one_insn(0x6F34B16C), (1865724268, 6, 'mov dword ptr [edi + 0x3e8], eax'))
eq("F1 ctor store 0x3ec", one_insn(0x6F34B27B), (1865724539, 6, 'mov dword ptr [edi + 0x3ec], eax'))
eq("F1 ctor store 0x3f0", one_insn(0x6F34B060), (1865724000, 6, 'mov dword ptr [edi + 0x3f0], eax'))
eq("F1 单例族 alloc 站", one_insn(0x6F1C35F3), (1864119795, 5, 'call 0x6f120628'))
eq("F1 单例族 ctor 站", one_insn(0x6F1C360B), (1864119819, 5, 'call 0x6f6c02e0'))
eq("F1 单例族 store 站", one_insn(0x6F1C3614), (1864119828, 6, 'mov dword ptr [esi + 0x3ec], eax'))
eq("F1 lga+ 门站", one_insn(0x6F47F122), (1866985762, 7, 'cmp dword ptr [eax + 0xc], 0x2b61676c'))
eq("F1 lga+ 未中臂", one_insn(0x6F47F144), (1866985796, 10, 'mov dword ptr [esi + 0x3f0], 0xffffffff'))
eq("F1 0x6f2a8281 站", one_insn(0x6F2A8281), (1865056897, 6, 'mov dword ptr [esi + 0x3e8], eax'))


# ═══ F2 面③ CCampaignMenu/CMapInfoPane slot55 ═══
ins = disasm(0x6F2BC760)
seq_check(ins, C1_SEQ, "F2 C1 (CCampaignMenu::slot55) SEQ")
eq("F2 C1 extent 尾", ins[-1][0] + ins[-1][1], C1_END)
eq("F2 C1 尾条 ret 8", ins[-1][2], "ret 8")
e8, e9 = rel_callers(0x6F2BC760)
eq("F2 C1 caller E8", e8, [])
eq("F2 C1 caller E9", e9, [])
eq("F2 C1 vt COL 类名", col_name(0x6F982CA0), '.?AVCCampaignMenu@@')
eq("F2 C1 slot55", (0x6F982D7C - 0x6F982CA0) // 4, 55)
eq("F2 C1 .rdata slot 值", dword(0x6F982D7C), 0x6F2BC760)
eq("F2 C1 名串 DifficultySelect", cstr(0x6F982E4C), "DifficultySelect")
eq("F2 C1 名串 MissionSelectFrame", cstr(0x6F982E68), "MissionSelectFrame")
eq("F2 C1 名串 MissionName", cstr(0x6F982E7C), "MissionName")
eq("F2 C1 名串 MissionNameHeader", cstr(0x6F982E88), "MissionNameHeader")
eq("F2 C1 名串 CampaignBackdrop", cstr(0x6F982E9C), "CampaignBackdrop")
eq("F2 C1 名串 WarCraftIIILogo", cstr(0x6F982EB0), "WarCraftIIILogo")
eq("F2 C1 store 0x3f0 站", one_insn(0x6F2BC8B6), (0x6F2BC8B6, 6, "mov dword ptr [edi + 0x3f0], eax"))
eq("F2 C1 store 0x3e4 站", one_insn(0x6F2BC959), (0x6F2BC959, 6, "mov dword ptr [edi + 0x3e4], eax"))
eq("F2 C1 store 0x3e8 站", one_insn(0x6F2BC96B), (0x6F2BC96B, 6, "mov dword ptr [edi + 0x3e8], eax"))
eq("F2 C1 store 0x3ec 站", one_insn(0x6F2BC981), (0x6F2BC981, 6, "mov dword ptr [edi + 0x3ec], eax"))
eq("F2 C1 store 0x400 站", one_insn(0x6F2BC9DC), (0x6F2BC9DC, 6, "mov dword ptr [edi + 0x400], esi"))
eq("F2 C1 store 0x3fc 站", one_insn(0x6F2BC9EC), (0x6F2BC9EC, 6, "mov dword ptr [edi + 0x3fc], eax"))
eq("F2 C1 引用换帧 dec 站", one_insn(0x6F2BC9D1), (0x6F2BC9D1, 3, "dec dword ptr [ecx + 4]"))
eq("F2 C1 引用换帧 dtor 站", one_insn(0x6F2BC9D8), (0x6F2BC9D8, 2, "call dword ptr [eax]"))

ins = disasm(0x6F2BE7A0)
seq_check(ins, C2_SEQ, "F2 C2 (CMapInfoPane::slot55) SEQ")
eq("F2 C2 extent 尾", ins[-1][0] + ins[-1][1], C2_END)
eq("F2 C2 尾条 ret 8", ins[-1][2], "ret 8")
e8, e9 = rel_callers(0x6F2BE7A0)
eq("F2 C2 caller E8", e8, [])
eq("F2 C2 caller E9", e9, [])
eq("F2 C2 vt COL 类名", col_name(0x6F97FD84), '.?AVCMapInfoPane@@')
eq("F2 C2 slot55", (0x6F97FE60 - 0x6F97FD84) // 4, 55)
eq("F2 C2 .rdata slot 值", dword(0x6F97FE60), 0x6F2BE7A0)
C2_PAIRS = [
    (0x6f9857f8, 0x6f2be7b9, 'mov dword ptr [esi + 0x3bc], eax'),
    (0x6f985804, 0x6f2be7cb, 'mov dword ptr [esi + 0x3c0], eax'),
    (0x6f985814, 0x6f2be7dd, 'mov dword ptr [esi + 0x3c4], eax'),
    (0x6f985824, 0x6f2be7ef, 'mov dword ptr [esi + 0x3c8], eax'),
    (0x6f985834, 0x6f2be813, 'mov dword ptr [esi + 0x3d0], eax'),
    (0x6f98584c, 0x6f2be825, 'mov dword ptr [esi + 0x3d4], eax'),
    (0x6f985864, 0x6f2be837, 'mov dword ptr [esi + 0x3d8], eax'),
    (0x6f985874, 0x6f2be849, 'mov dword ptr [esi + 0x3dc], eax'),
    (0x6f985884, 0x6f2be85b, 'mov dword ptr [esi + 0x3e0], eax'),
    (0x6f985894, 0x6f2be86d, 'mov dword ptr [esi + 0x3e4], eax'),
    (0x6f9858ac, 0x6f2be87f, 'mov dword ptr [esi + 0x3e8], eax'),
    (0x6f9858bc, 0x6f2be891, 'mov dword ptr [esi + 0x3ec], eax'),
    (0x6f9858cc, 0x6f2be8a7, 'mov dword ptr [esi + 0x3f0], eax'),
]
for nm, st_va, want in C2_PAIRS:
    got = one_insn(st_va)
    check(f"F2 C2 pair {nm:#x}→{st_va:#x}", got[2] == want and got[0] == st_va)
eq("F2 C2 全在场门 [esi+0x3a0]=1 站", one_insn(0x6F2BE943), (0x6F2BE943, 10, "mov dword ptr [esi + 0x3a0], 1"))
eq("F2 C2 vt+0xd0 派发站1", one_insn(0x6F2BE92F), (0x6F2BE92F, 6, "call dword ptr [eax + 0xd0]"))
eq("F2 C2 vt+0xd0 派发站2", one_insn(0x6F2BE93D), (0x6F2BE93D, 6, "call dword ptr [eax + 0xd0]"))


# ═══ F3 面② slot13 消息退场体＋静态派发面 ═══
ins = disasm(0x6F0C2760)
seq_check(ins, S13_SEQ, "F3 S13 SEQ")
eq("F3 S13 extent 尾", ins[-1][0] + ins[-1][1], S13_END)
eq("F3 S13 尾条 ret 4", ins[-1][2], "ret 4")
eq("F3 S13 vt+0x10 门站", one_insn(0x6F0C2787), (0x6F0C2787, 3, "call dword ptr [eax + 0x10]"))
eq("F3 S13 装配体站", one_insn(0x6F0C27B2), (0x6F0C27B2, 5, "call 0x6f0c2100"))
eq("F3 S13 串柄释放站", one_insn(0x6F0C27C7), (0x6F0C27C7, 5, "call 0x6f1205ce"))
eq("F3 S13 清容器站", one_insn(0x6F0C27E2), (0x6F0C27E2, 5, "call 0x6f0c2c90"))
eq("F3 S13 移除站", one_insn(0x6F0C2886), (0x6F0C2886, 5, "call 0x6f0c2450"))
eq("F3 S13 ÷3.0f 站", one_insn(0x6F0C2895), (0x6F0C2895, 8, "divss xmm0, dword ptr [esi + 0x14c]"))
eq("F3 S13 ×255.0f 站", one_insn(0x6F0C289D), (0x6F0C289D, 8, "mulss xmm0, dword ptr [0x6f956ab0]"))
eq("F3 S13 alpha 字节站", one_insn(0x6F0C28A9), (0x6F0C28A9, 3, "mov byte ptr [ecx + 7], al"))
eq("F3 S13 色写站", one_insn(0x6F0C28B3), (0x6F0C28B3, 5, "call 0x6f0bfa30"))
eq("F3 255.0f 常量", struct.unpack("<f", rd(0x6F956AB0, 4))[0], 255.0)
eq("F3 delete tag", cstr(0x6F950B70), "delete")
eq("F3 2100 唯一 caller", rel_callers(0x6F0C2100)[0], [0x6F0C27B2])
eq("F3 2c90 唯一 caller", rel_callers(0x6F0C2C90)[0], [0x6F0C27E2])

ins = disasm(0x6F0A2270)
seq_check(ins, CF13_SEQ, "F3 CF13 SEQ")
eq("F3 CF13 extent 尾", ins[-1][0] + ins[-1][1], CF13_END)
eq("F3 CF13 尾条 ret（无参形）", ins[-1][2], "ret ")
eq("F3 CF13 表绑定数 156", len(dword_refs_all(0x6F0A2270)), 156)
eq("F3 CFrame 类名", col_name(0x6F95A760), ".?AVCFrame@@")
eq("F3 SMF 类名", col_name(0x6F95CF38), ".?AVCSimpleMessageFrame@@")

eq("F3 S13 vt 绑定恰 1（SMF 自身）", dword_refs_all(0x6F0C2760), [(".rdata", 0x6F95CF6C)])
eq("F3 vt+0x34 派发站恰 28", _dispatch34(), DISP34)
eq("F3 vt+0x34 disp32 形零", _dispatch34_disp32(), 0)

ins = disasm(0x6F0B9410)
seq_check(ins, CASCADE_SEQ, "F3 CASCADE SEQ")
eq("F3 CASCADE extent 尾", ins[-1][0] + ins[-1][1], CASCADE_END)
eq("F3 9410 callers（自递归＋门体）", rel_callers(0x6F0B9410), ([0x6F0B9473, 0x6F0B94C9], []))
ins = disasm(0x6F0B94C0)
seq_check(ins, GATE94C0_SEQ, "F3 GATE SEQ")
eq("F3 GATE extent 尾", ins[-1][0] + ins[-1][1], GATE_END)
eq("F3 94c0 E8/E9 双零", rel_callers(0x6F0B94C0), ([], []))
eq("F3 94c0 全节 dword 零绑定", dword_refs_all(0x6F0B94C0), [])
eq("F3 94c0 前邻 c3+cc×15", rd(0x6F0B94C0 - 16, 16).hex(), "c3cccccccccccccccccccccccccccccc")
eq("F3 CSimpleFrame tag", cstr(0x6F95C910), "CSimpleFrame.cpp")
eq("F3 级联零帧带装载→+0x34 前向普查", _fwd_scan(), 0)


# ═══ F3 尾：28 站宿主零帧带 mov 形成员访问＋立即数伪站代表钉 ═══
STATIONS = [0x6f02f119, 0x6f099454, 0x6f0b7ef6, 0x6f0b9455, 0x6f0e2e1f, 0x6f108b26, 0x6f14d118, 0x6f1502ab, 0x6f1505d1, 0x6f164961, 0x6f185fbb, 0x6f186fa9, 0x6f28442a, 0x6f6cbd0c, 0x6f6cc117, 0x6f74d631, 0x6f74f6ea, 0x6f74f72b, 0x6f75686c, 0x6f756b3a, 0x6f75b577, 0x6f75b7f1, 0x6f78b65c, 0x6f84b4fa, 0x6f84ee41, 0x6f852158, 0x6f873120, 0x6f873138]
bad = []
for st in STATIONS:
    ent = _host_entry(st)
    if ent is None or _host_has_band_mov(ent):
        bad.append(st)
eq("F3 28 站宿主零帧带 mov 形", bad, [])
eq("F3 立即数伪站代表1", one_insn(0x6F7568D1), (0x6F7568D1, 5, "cmp eax, 0x3e8"))
eq("F3 立即数伪站代表2", one_insn(0x6F75B5FC), (0x6F75B5FC, 7, "cmp dword ptr [ebp + 0xc], 0x3e8"))


# ═══ F4 面④⑤ e0246 join＋无缝 thunk ═══
for label, va, cnt, end in (("甲", 0x6F34FE80, 141, 0x6F350064), ("乙", 0x6F355EF0, 61, 0x6F355FBA), ("丙", 0x6F392990, 157, 0x6F392BED)):
    ins = disasm(va)
    eq(f"F4 e0246 {label} 条数", len(ins), cnt)
    eq(f"F4 e0246 {label} extent 尾", ins[-1][0] + ins[-1][1], end)
eq("F4 甲→信封站", one_insn(0x6F350035), (0x6F350035, 5, "call 0x6f357690"))
eq("F4 乙→信封站", one_insn(0x6F355F74), (0x6F355F74, 5, "call 0x6f357690"))
eq("F4 丙→信封站", one_insn(0x6F392BBA), (0x6F392BBA, 5, "call 0x6f357690"))

ins = disasm(0x6F3A49C0)
seq_check(ins, BODY_B_SEQ, "F4 前体 B SEQ")
eq("F4 前体 B extent 尾", ins[-1][0] + ins[-1][1], BODYB_END)
eq("F4 ret4 字节", rd(0x6F3A4A0D, 3).hex(), "c20400")
ins = disasm(0x6F3A4A10)
seq_check(ins, THUNK_SEQ, "F4 无缝 thunk SEQ")
eq("F4 thunk extent 尾", ins[-1][0] + ins[-1][1], THUNK_END)
eq("F4 thunk 双入口", rel_callers(0x6F3A4A10), ([0x6F3A007D], [0x6F39F92F]))

# ═══ F5 面⑥ 三小面 extent ═══
ins = disasm(0x6F350AC0)
seq_check(ins, AC0_SEQ, "F5 AC0 SEQ")
eq("F5 AC0 extent 尾", ins[-1][0] + ins[-1][1], AC0_END)
eq("F5 AC0 单例头", one_insn(0x6F350AC0), (0x6F350AC0, 6, "mov ecx, dword ptr [0x6fbe4238]"))
eq("F5 AC0 尾跳站", one_insn(0x6F350ADE), (0x6F350ADE, 5, "jmp 0x6f039860"))

ins = disasm(0x6F33BC20)
seq_check(ins, CHK_SEQ, "F5 CHK SEQ")
eq("F5 CHK extent 尾", ins[-1][0] + ins[-1][1], CHK_END)
eq("F5 CHK 门串", cstr(0x6F989AF4), "master sounds disabled, aborting")
eq("F5 CHK bit8 全零参播站", one_insn(0x6F33BC42), (0x6F33BC42, 5, "call 0x6f32da10"))
eq("F5 CHK vt+0xc 断言站", one_insn(0x6F33BC57), (0x6F33BC57, 3, "call dword ptr [ecx + 0xc]"))

ins = disasm(0x6F3BEC10)
ins = [x for x in ins if x[0] < 0x6F3BEDA4]
seq_check(ins, TXT_SEQ, "F5 TXT SEQ")
eq("F5 TXT extent 尾（表前）", ins[-1][0] + ins[-1][1], TXT_END)
eq("F5 TXT 派发站", one_insn(0x6F3BECC3), (0x6F3BECC3, 7, "jmp dword ptr [eax*4 + 0x6f3beda4]"))
eq("F5 TXT 跳转表 4 项", [dword(0x6F3BEDA4 + 4 * i) for i in range(4)], [0x6F3BECCA, 0x6F3BECCA, 0x6F3BECEC, 0x6F3BED0E])
eq("F5 TXT 尾邻叶体", [one_insn(0x6F3BEDC0 + 4 * i)[2] for i in range(1)], ["mov eax, dword ptr [ecx + 0x20]"])
eq("F5 表后 cc 垫＋叶体头", rd(0x6F3BEDB4, 12).hex(), "cccccccccccccccccccccccc")


print(f"PASS {PASS} FAIL {FAIL}")

# ── 摘要 ──
lines = [
    "E-0328 R569 BATTLE-CINEWIRE-EV4 续棒（R565 沿留移交六件域窗清账·SMF 写方域纵深·初取 R568 让号改取）探针摘要",
    "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "F1 面①[0x3ec] 槽写方＝写形普查（op=0x89·base ebp/esi/edi·R565 slot_count 同滤波）恰 {0x3e4:8,0x3e8:7,0x3ec:5,0x3f0:8}＝CGameUI 接收者写站仅 ctor 四 store {0x6f34af61/0x6f34b16c/0x6f34b27b/0x6f34b060}＝**[0x3ec] 唯 CGameUI 写方＝ctor 建帧 store 0x6f34b27b（R565『四帧唯此无写方站』判读成立·运行期零写方机证）**＝余站异类归判 {0x6f1c3614=[0x6fbe4238] 单例族池分配构造存储（0x6f120628(0x10)→0x6f6c02e0→store·e0287 增补 S 单例族 join）｜0x6f2bc981=CCampaignMenu::slot55｜0x6f2be891=CMapInfoPane::slot55｜0x6f47f133='lga+' 查装对偶体（cmp [eax+0xc],0x2b61676c 门→[ecx+0x14]/[ecx+0x18] 双装 {+0x3ec,+0x3f0}·未中臂 [esi+0x3f0]=-1·R567 A190 同门异域）｜0x6f2a8281=0x6f2a 域 SEH 体 0x6f2a81b0 [esi+0x3e8] 站（caller 0x6f2e7a83·类名沿留）}＝e0287 全图 disp32 普查（0x3ec 恰 21·含算术/SIMD 形）既档 join＝本刀写形滤波为其子集精化",
    "F2 面③0x6f2b 四槽写站族＝**屏类 slot55 建帧装配体两簇（同偏异域屏带·非 CGameUI 写方·R565『重建迁移链』沿留标签就此勘正）**＝簇一 0x6f2bc760 [..,0x6f2bca53) 195 条 ret 8＝CCampaignMenu::slot55（vt 0x6f982ca0 slot55·COL 走查 .?AVCCampaignMenu@@·e0243 屏7 bindtables/e0325 既档 join·caller E8/E9 双零纯 vt 绑定）＝按名建帧 FUN_6f09ef40 装帧带 {'DifficultySelect'→[edi+0x3f0]@0x6f2bc8b6·'MissionSelectFrame'→[edi+0x3e4]@0x6f2bc959·'MissionName'→[edi+0x3e8]@0x6f2bc96b·'MissionNameHeader'→[edi+0x3ec]@0x6f2bc981·'CampaignBackdrop'→[edi+0x400]@0x6f2bc9dc（引用计数换帧 inc/dec/vt[0] dtor）·'WarCraftIIILogo'→[edi+0x3fc]@0x6f2bc9ec}＋'DifficultySelectLabel' 子帧挂 [edi+0x168]（0x6f7c0920）＋'NORMAL'/'HARD' 文本（0x6f090b00→0x6f0b3af0）＋尾 \"%s_V%d\" 屏乐（0x6f1205d4→0x6f324ad0→[vt+0xe8]）＝簇二 0x6f2be7a0 [..,0x6f2be959) 101 条 ret 8＝CMapInfoPane::slot55（vt 0x6f97fd84 slot55·**e0317⑤ 14 帧绑定既档逐位对合**）＝14 帧名装载全对机读 {'AuthIcon'→+0x3bc/'MaxPlayersIcon'→+0x3c0/'MaxPlayersValue'→+0x3c4/'MapNameValue'→+0x3c8/'MinimapImage'→+0x3cc(名 0x6f97c350)/'MinimapImageBackdrop'→+0x3d0/'SuggestedPlayersLabel'→+0x3d4/'MapSizeLabel'→+0x3d8/'MapTilesetLabel'→+0x3dc/'MapDescLabel'→+0x3e0/'SuggestedPlayersValue'→+0x3e4/'MapSizeValue'→+0x3e8/'MapTilesetValue'→+0x3ec/'MapDescValue'→+0x3f0}＋全在场门 cmp 链→vt+0xd0×2→[esi+0x3a0]=1＝caller E8/E9 双零",
    "F3 面②slot13 消息退场触发方＝**体全语义＝SMF 每帧 tick（dt 参 ret 4）**＝[0x6f0c2760,0x6f0c28d6) 110 条＝半1 消息项环（[esi+0x178] 计数→vt+0x10 门→逐项 0x6f0c2100 装配（串柄/color byref/float/dword）→串柄 0x6f1205ce('delete' tag) 释放＋[edi]=0→清容器 0x6f0c2c90）＝半2 [esi+0x124] 渐隐带 dt 驱动（[esi+0x18c] 数组基·0xc 步 entry {+4 color·+7 alpha byte·+0xcc 剩余·+0xd0 时长·+0xd4 旗}·剩余÷[esi+0x14c]=3.0f×[0x6f956ab0]=255.0f→alpha 字节·0x6f0bfa30 色写·到期→0x6f0c2450 逐项环移除）＝**静态派发面零可达定谳**＝vt 绑定全 .rdata 恰 1（SMF vt 自身 0x6f95cf6c·无子类覆写）＋call/jmp [reg+0x34] 全 .text 普查恰 28 站（disp8+SIB·disp32 形零）无一 SMF 接收者（28 站宿主零帧带 mov 形成员访问·带字节命中全为立即数伪站 {cmp eax,0x3e8@0x6f7568d1 等}）＋帧带装载→+0x34 前向窗普查恰 0＝CSimpleFrame 级联链（0x6f0b9410 [..,0x6f0b9482) 37 条 [edi+0xd8] 列表逐项 slot13＋[edi+0x120] 子链自递归·tag 'CSimpleFrame.cpp'）全链静态零绑定（一次性门体 0x6f0b94c0 [..,0x6f0b94e0) 11 条 E8/E9/dword 三零·前邻 c3+cc×15）＝**死码候选·运行期绑定沿留**＝签名二分机读＝SMF slot13 ret 4(dt) vs CFrame slot13 0x6f0a2270 [..,0x6f0a22aa) 23 条 ret（无参）＝CFrame slot13 表绑定 156 张＝0x6f0c2100/0x6f0c2c90 唯一 caller 站 {0x6f0c27b2/0x6f0c27e2} ∈ S13 体自身",
    "F4 面④0x6f392990 own-body 深面＝e0246 批 s 事实③丙 既档 join（读档失败通知器 [0x6f392990,0x6f392bed) 0x25D/157 条 SEH 0x6f8dfe9b·extent/站级复钉）＝**净增＝丙 caller 0x6f3a4a10 真宿主定谳＝无缝续体 thunk [0x6f3a4a10,0x6f3a4a1b) 11B/3 {call 0x6f392990; mov eax,1; ret}**（前体 B 0x6f3a49c0 [..,0x6f3a4a0d) 24 条 ret 4·ret 后零 cc 直落＝lesson 140 无缝形·e0246『真入口沿留』就此闭合）＝thunk 双入口 {E8 0x6f3a007d·E9 0x6f39f92f}＝**面⑤信封三 caller 宿主业务名＝e0246 批 s 既档 join 全闭**＝甲 FUN_6f34fe80 英雄死亡通知构造器（[..,0x6f350064) 0x1E4/141 条·站 0x6f350035）/乙 FUN_6f355ef0 SetCinematicScene 后端（[..,0x6f355fba) 0xCA/61 条·站 0x6f355f74·e0333e 整函数钉 join）/丙 读档失败通知器（站 0x6f392bba）＝三站 call 0x6f357690 复钉",
    "F5 面⑥三小面 extent＝0x6f350ac0 [..,0x6f350ae6) 38B/12 ret＝观察者格 getter（[0x6fbe4238]→word[+0x28]→0x6f1c3330→[eax+0xf0]→尾跳 0x6f039860·e0255/e0278 语义既档 join）＝0x6f33bc20 [..,0x6f33bc5e) 62B/24 ret＝复选音门体（e0129 事实③既档 join·串实读 'master sounds disabled, aborting'@0x6f989af4·门 {bit3 clear→[0x6fb69490] vt+0xc 串报·bit8 set→0x6f32da10 全零参播·余 ret}）＝0x6f3bec10 [..,0x6f3beda4) 0x194B/139 条＝**真界勘正（初版 442B/163 吞表）**＝跳转表派发 jmp [eax*4+0x6f3beda4]@0x6f3becc3＋表 [0x6f3beda4,0x6f3bedb4) 4 项 {0x6f3becca×2·0x6f3becec·0x6f3bed0e}（e0333 既档对合）＋cc 垫 [..,0x6f3bedc0)＋尾邻叶体 0x6f3bedc0 10B {mov eax,[ecx+0x20]; shr 9; and 1; ret}＝e0333 资源档文案体语义既档 join",
    f"PASS {PASS} FAIL {FAIL}",

]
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
