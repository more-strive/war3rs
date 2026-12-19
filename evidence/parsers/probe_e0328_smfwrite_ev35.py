# -*- coding: utf-8 -*-
"""probe_e0328_smfwrite_ev35.py -- E-0328 R570 取证窗（BATTLE-CINEWIRE-EV4 续棒二·初取 R570）：
R569 沿留移交②③④⑤域窗清账＝②0x6f2a81b0=CModelCinematic::ctor（e0004/e0124/e0125 既档 join＋
vt 双写/COL 机读新钉＋+0x3e4/+0x3e8 侵入链哨兵对）③thunk 双宿主＝e0192 SaveGamePanel case 表既档
join（case3 臂站/case6 臂 7 条/0x6f39f920 微分派体新钉）④CCampaignMenu::slot55 深面＝e0320④/e0315④/
e0322/e0191 既档 join（0x6f0b41a0=CPopupMenu 设选中包装 own-body 新钉）⑤28 站派发谱宿主类归属
（3/28 vt 绑定 join＋25 无绑定·SMF 零接收者不变）。
零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-smfwrite-ev35.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-smfwrite-ev35.txt"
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
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9", b"\x57\x8b\xf9", b"\x56\x8b\xf2")


def disasm(va, maxb=8192):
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


def col_name(vtbase):
    try:
        colp = dword(vtbase - 4)
        if dword(colp) != 0:
            return None
        td = dword(colp + 12)
        return cstr(td + 8)
    except SystemExit:
        return None


def host_entry(st):
    off = va2off(st)
    for p in range(off - 1, max(traw_off, off - 0x600), -1):
        if data[p : p + 3] in PROLOGUES:
            return tva + (p - traw_off)
    return None


def one(va, n=16):
    o = va2off(va)
    it = next(md.disasm(data[o : o + n], va))
    return (it.address, it.size, f"{it.mnemonic} {it.op_str}")


eq("S0 Game.dll sha256", hashlib.sha256(data).hexdigest(), EXPECT_GAME_SHA)

MCC_SEQ = [
    (0x6f2a81b0, 1, 'push ebp'),
    (0x6f2a81b1, 2, 'mov ebp, esp'),
    (0x6f2a81b3, 2, 'push -1'),
    (0x6f2a81b5, 5, 'push 0x6f8d0c06'),
    (0x6f2a81ba, 6, 'mov eax, dword ptr fs:[0]'),
    (0x6f2a81c0, 1, 'push eax'),
    (0x6f2a81c1, 1, 'push ecx'),
    (0x6f2a81c2, 1, 'push esi'),
    (0x6f2a81c3, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f2a81c8, 2, 'xor eax, ebp'),
    (0x6f2a81ca, 1, 'push eax'),
    (0x6f2a81cb, 3, 'lea eax, [ebp - 0xc]'),
    (0x6f2a81ce, 6, 'mov dword ptr fs:[0], eax'),
    (0x6f2a81d4, 2, 'mov esi, ecx'),
    (0x6f2a81d6, 3, 'mov dword ptr [ebp - 0x10], esi'),
    (0x6f2a81d9, 2, 'push 0'),
    (0x6f2a81db, 2, 'push 0'),
    (0x6f2a81dd, 3, 'push dword ptr [ebp + 8]'),
    (0x6f2a81e0, 5, 'call 0x6f0a2c20'),
    (0x6f2a81e5, 6, 'mov dword ptr [esi], 0x6f984bbc'),
    (0x6f2a81eb, 6, 'lea eax, [esi + 0x3e4]'),
    (0x6f2a81f1, 10, 'mov dword ptr [esi + 0xb4], 0x6f984cac'),
    (0x6f2a81fb, 10, 'mov dword ptr [esi + 0x1b0], 0'),
    (0x6f2a8205, 10, 'mov dword ptr [esi + 0x1b4], 0'),
    (0x6f2a820f, 10, 'mov dword ptr [esi + 0x1b8], 0'),
    (0x6f2a8219, 10, 'mov dword ptr [esi + 0x1bc], 0'),
    (0x6f2a8223, 10, 'mov dword ptr [esi + 0x1c0], 0'),
    (0x6f2a822d, 10, 'mov dword ptr [esi + 0x1c4], 0'),
    (0x6f2a8237, 10, 'mov dword ptr [esi + 0x1c8], 0'),
    (0x6f2a8241, 10, 'mov dword ptr [esi + 0x1cc], 0'),
    (0x6f2a824b, 10, 'mov dword ptr [esi + 0x1d0], 0'),
    (0x6f2a8255, 10, 'mov dword ptr [esi + 0x1d4], 0'),
    (0x6f2a825f, 6, 'mov dword ptr [eax], 0'),
    (0x6f2a8265, 7, 'mov dword ptr [eax + 4], 0'),
    (0x6f2a826c, 2, 'mov dword ptr [eax], eax'),
    (0x6f2a826e, 2, 'not eax'),
    (0x6f2a8270, 7, 'mov dword ptr [ebp - 4], 0'),
    (0x6f2a8277, 10, 'mov dword ptr [esi + 0x3e0], 0'),
    (0x6f2a8281, 6, 'mov dword ptr [esi + 0x3e8], eax'),
    (0x6f2a8287, 4, 'mov byte ptr [ebp - 4], 1'),
    (0x6f2a828b, 7, 'mov byte ptr [esi + 0x1d8], 0'),
    (0x6f2a8292, 7, 'mov byte ptr [esi + 0x2dc], 0'),
    (0x6f2a8299, 5, 'call 0x6f8784f0'),
    (0x6f2a829e, 6, 'mov dword ptr [esi + 0x1d0], eax'),
    (0x6f2a82a4, 3, 'mov eax, dword ptr [esi + 0x10]'),
    (0x6f2a82a7, 3, 'or eax, 2'),
    (0x6f2a82aa, 3, 'or dword ptr [esi + 0xc], eax'),
    (0x6f2a82ad, 3, 'mov eax, dword ptr [esi + 0x10]'),
    (0x6f2a82b0, 3, 'or eax, 1'),
    (0x6f2a82b3, 3, 'or dword ptr [esi + 0xc], eax'),
    (0x6f2a82b6, 2, 'mov eax, esi'),
    (0x6f2a82b8, 3, 'mov ecx, dword ptr [ebp - 0xc]'),
    (0x6f2a82bb, 7, 'mov dword ptr fs:[0], ecx'),
    (0x6f2a82c2, 1, 'pop ecx'),
    (0x6f2a82c3, 1, 'pop esi'),
    (0x6f2a82c4, 2, 'mov esp, ebp'),
    (0x6f2a82c6, 1, 'pop ebp'),
    (0x6f2a82c7, 3, 'ret 4'),
]
MCC_END = 0x6f2a82ca

CASE6_SEQ = [
    (0x6f39f880, 1, 'push esi'),
    (0x6f39f881, 2, 'mov esi, ecx'),
    (0x6f39f883, 6, 'lea ecx, [esi + 0x168]'),
    (0x6f39f889, 5, 'call 0x6f156530'),
    (0x6f39f88e, 2, 'mov ecx, esi'),
    (0x6f39f890, 1, 'pop esi'),
    (0x6f39f891, 5, 'jmp 0x6f39f300'),
]
CASE6_END = 0x6f39f896

MINISEL_SEQ = [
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
MINISEL_END = 0x6f39f939

SETIDX_SEQ = [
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
SETIDX_END = 0x6f0b427a


# ═══ F② 0x6f2a81b0＝CModelCinematic::ctor（e0004/e0124/e0125 join＋机读新钉）═══
ins = disasm(0x6F2A81B0)
seq_check(ins, MCC_SEQ, "F2 MCC SEQ")
eq("F2 MCC extent 尾", ins[-1][0] + ins[-1][1], MCC_END)
eq("F2 MCC 尾条 ret 4", ins[-1][2], "ret 4")
eq("F2 vt 写站1", one(0x6F2A81E5), (0x6F2A81E5, 6, "mov dword ptr [esi], 0x6f984bbc"))
eq("F2 vt 写站2", one(0x6F2A81F1), (0x6F2A81F1, 10, "mov dword ptr [esi + 0xb4], 0x6f984cac"))
eq("F2 主表 COL", col_name(0x6F984BBC), ".?AVCModelCinematic@@")
eq("F2 次表 COL", col_name(0x6F984CAC), ".?AVCModelCinematic@@")
eq("F2 基构造站", one(0x6F2A81E0), (0x6F2A81E0, 5, "call 0x6f0a2c20"))
eq("F2 自指头站", one(0x6F2A826C), (0x6F2A826C, 2, "mov dword ptr [eax], eax"))
eq("F2 取反哨兵站", one(0x6F2A826E), (0x6F2A826E, 2, "not eax"))
eq("F2 哨兵存站", one(0x6F2A8281), (0x6F2A8281, 6, "mov dword ptr [esi + 0x3e8], eax"))
eq("F2 链表头清站", one(0x6F2A825F), (0x6F2A825F, 6, "mov dword ptr [eax], 0"))
eq("F2 链表尾清站", one(0x6F2A8265), (0x6F2A8265, 7, "mov dword ptr [eax + 4], 0"))
eq("F2 caller（FUN_6f2e7a00 入场包装·e0004 join）", rel_callers(0x6F2A81B0), ([0x6F2E7A83], []))


# ═══ F③ thunk 双宿主＝e0192 SaveGamePanel case 表 join＋机读新钉 ═══
eq("F3 case3 臂 pre 站", one(0x6F3A007B), (0x6F3A007B, 2, "mov ecx, esi"))
eq("F3 case3 臂 call thunk 站", one(0x6F3A007D), (0x6F3A007D, 5, "call 0x6f3a4a10"))
ins = disasm(0x6F39F880)
seq_check(ins, CASE6_SEQ, "F3 case6 臂 SEQ")
eq("F3 case6 extent 尾", ins[-1][0] + ins[-1][1], CASE6_END)
eq("F3 case6 尾跳站", one(0x6F39F891), (0x6F39F891, 5, "jmp 0x6f39f300"))
eq("F3 case6 DeleteFileA 站", one(0x6F39F889), (0x6F39F889, 5, "call 0x6f156530"))
ins = disasm(0x6F39F920)
seq_check(ins, MINISEL_SEQ, "F3 微分派体 SEQ")
eq("F3 微分派 extent 尾", ins[-1][0] + ins[-1][1], MINISEL_END)
eq("F3 微分派 E9 站（==2→thunk）", one(0x6F39F92F), (0x6F39F92F, 5, "jmp 0x6f3a4a10"))
eq("F3 微分派 ==1→重命名弹窗站", one(0x6F39F934), (0x6F39F934, 5, "jmp 0x6f3a5a10"))
eq("F3 微分派读站", one(0x6F39F920), (0x6F39F920, 6, "mov eax, dword ptr [ecx + 0x730]"))


# ═══ F④ CCampaignMenu::slot55 深面＝e0320④/e0315④/e0322/e0191 join＋0x6f0b41a0 新钉 ═══
ins = disasm(0x6F0B41A0)
seq_check(ins, SETIDX_SEQ, "F4 SETIDX SEQ")
eq("F4 SETIDX extent 尾", ins[-1][0] + ins[-1][1], SETIDX_END)
eq("F4 SETIDX 尾跳站", ins[-1][2], "jmp 0x6f0bf4f0")
eq("F4 SETIDX 菜单装载站（+0x1ec=CMenu*·e0315 join）", one(0x6F0B41AA), (0x6F0B41AA, 6, "mov ecx, dword ptr [esi + 0x1ec]"))
eq("F4 SETIDX 选中写站（+0x1f0·e0315 join）", one(0x6F0B41B0), (0x6F0B41B0, 6, "mov dword ptr [esi + 0x1f0], eax"))
eq("F4 SETIDX SelectIndex 站（0x6f0b36e0·e0315 join）", one(0x6F0B41B6), (0x6F0B41B6, 5, "call 0x6f0b36e0"))
eq("F4 C1 难度链站1（0x6f214220·e0191 战役族 join）", one(0x6F2BC913), (0x6F2BC913, 5, "call 0x6f214220"))
eq("F4 C1 难度链站2（0x6f209810·e0191 join）", one(0x6F2BC91A), (0x6F2BC91A, 5, "call 0x6f209810"))
eq("F4 C1 难度读站（0x6f214880=档案 Difficulty 读·e0322 join）", one(0x6F2BC921), (0x6F2BC921, 5, "call 0x6f214880"))
eq("F4 C1 初选站（0x6f0b41a0·e0320④ diff==2→HARD join）", one(0x6F2BC938), (0x6F2BC938, 5, "call 0x6f0b41a0"))


# ═══ F⑤ 28 站派发谱宿主类归属（3/28 vt 绑定＋25 无绑定·SMF 零接收者不变）═══
def _census():
    out = {}
    for st in STATIONS:
        ent = host_entry(st)
        cls = None
        bind = None
        if ent:
            refs = dword_refs_all(ent)
            rdata = [v for nm, v in refs if nm == ".rdata"]
            for v in rdata[:4]:
                for back in range(0, 0x400, 4):
                    cand = v - back
                    cn = col_name(cand)
                    if cn:
                        cls = [cn, (v - cand) // 4]
                        bind = v
                        break
                if cls:
                    break
        out[hex(st)] = (ent, cls, bind)
    return out


STATIONS = [0x6f02f119, 0x6f099454, 0x6f0b7ef6, 0x6f0b9455, 0x6f0e2e1f, 0x6f108b26, 0x6f14d118, 0x6f1502ab, 0x6f1505d1, 0x6f164961, 0x6f185fbb, 0x6f186fa9, 0x6f28442a, 0x6f6cbd0c, 0x6f6cc117, 0x6f74d631, 0x6f74f6ea, 0x6f74f72b, 0x6f75686c, 0x6f756b3a, 0x6f75b577, 0x6f75b7f1, 0x6f78b65c, 0x6f84b4fa, 0x6f84ee41, 0x6f852158, 0x6f873120, 0x6f873138]
CENSUS_WANT = {
    '0x6f02f119': (0x6f02f046, None, None),
    '0x6f099454': (0x6f099224, None, None),
    '0x6f0b7ef6': (0x6f0b7e56, None, None),
    '0x6f0b9455': (0x6f0b9411, None, None),
    '0x6f0e2e1f': (0x6f0e2da0, None, None),
    '0x6f108b26': (0x6f108ae0, None, None),
    '0x6f14d118': (0x6f14d0b0, ['.?AVCOsStaticText@@', 6], 0x6f96242c),
    '0x6f1502ab': (0x6f1502a0, None, None),
    '0x6f1505d1': (0x6f1505b3, None, None),
    '0x6f164961': (0x6f1648e0, None, None),
    '0x6f185fbb': (0x6f185d80, None, None),
    '0x6f186fa9': (0x6f186fa3, None, None),
    '0x6f28442a': (0x6f2843d0, ['.?AVCNetGlueGameSetup@@', 3], 0x6f975564),
    '0x6f6cbd0c': (0x6f6cbb20, None, None),
    '0x6f6cc117': (0x6f6cbfcd, None, None),
    '0x6f74d631': (0x6f74d500, None, None),
    '0x6f74f6ea': (0x6f74f630, None, None),
    '0x6f74f72b': (0x6f74f630, None, None),
    '0x6f75686c': (0x6f7567e0, None, None),
    '0x6f756b3a': (0x6f7567e0, None, None),
    '0x6f75b577': (0x6f75b530, None, None),
    '0x6f75b7f1': (0x6f75b530, None, None),
    '0x6f78b65c': (0x6f78b600, None, None),
    '0x6f84b4fa': (0x6f84b4b3, None, None),
    '0x6f84ee41': (0x6f84edd0, ['.?AVNetProviderLOOP@Net@@', 25], 0x6fa674e8),
    '0x6f852158': (0x6f852110, None, None),
    '0x6f873120': (0x6f872f70, None, None),
    '0x6f873138': (0x6f872f70, None, None),
}
got = _census()
bad = [k for k, (h, c, b) in got.items() if CENSUS_WANT[k] != (h, c, b)]
check(f"F5 宿主类普查 28/28 对合（差 {bad if bad else '无'}）", not bad)
eq("F5 vt 绑定宿主恰 3", [k for k, (h, c, b) in got.items() if c], ["0x6f14d118", "0x6f28442a", "0x6f84ee41"])
eq("F5 COsStaticText slot6", got["0x6f14d118"][1], [".?AVCOsStaticText@@", 6])
eq("F5 CNetGlueGameSetup slot3", got["0x6f28442a"][1], [".?AVCNetGlueGameSetup@@", 3])
eq("F5 NetProviderLOOP slot25", got["0x6f84ee41"][1], [".?AVNetProviderLOOP@Net@@", 25])


print(f"PASS {PASS} FAIL {FAIL}")

# ── 摘要 ──
lines = [
    "E-0328 R570 BATTLE-CINEWIRE-EV4 续棒二（R569 沿留移交②③④⑤域窗清账·初取 R570）探针摘要",
    "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "F② 面②0x6f2a81b0 接收类名＝**CModelCinematic::ctor**（e0004『FUN_6f2e7a00 屏幕/模型入场包装懒建 CModelCinematic』/e0124/e0125『FUN_6f0a2c20 基构造+CModelCinematic::vftable 双写（this/+0xb4）+0x1b0.. 清零+自指链表』既档 join·全 58 条 SEQ 机读复钉）＝**vt 双写新钉 {主表 [esi]=0x6f984bbc·次表 [esi+0xb4]=0x6f984cac·COL 双表走查均 .?AVCModelCinematic@@}**＝caller E8 恰 1 {0x6f2e7a83∈FUN_6f2e7a00 入场包装（e0004 join）}＝**站 0x6f2a8281 语义定谳＝[esi+0x3e8]=~&this[0x3e4]（自指取反哨兵）**＝+0x3e4/+0x3e8＝侵入式链表哨兵对 {+0x3e4 头自指·+0x3e8 取反哨兵}（mov [eax],0/[eax+4],0/mov [eax],eax/not eax 四站机读）＝异类同偏定谳（CModelCinematic 自有成员·非 CGameUI SMF 带·0x6f9832a8=CMinimapImage vt 归 e0300 既档另证非本类）",
    "F③ 面③thunk 0x6f3a4a10 双宿主＝**e0192 事实④ SaveGamePanel 16 case 表既档 join**（case3 行『0x6f3a4a10→FUN_6f392990』/case5 行 0x6f3a53a0→FUN_6f392bf0/case6 行 DeleteFileA+FUN_6f39f300）＝**E8 入口机读＝SaveGamePanel switch case3 臂站 0x6f3a007d {mov ecx,esi; call 0x6f3a4a10}∈FUN_6f39ffe0 派发体尾臂带（臂尾 ret 4）**＝**E9 入口机读＝0x6f39f920 微分派体 [..,0x6f39f939) 9 条 {mov eax,[ecx+0x730]; dec;je→0x6f3a5a10 重命名弹窗（e0192 case1 join）; dec;je→0x6f39f92f jmp 0x6f3a4a10; else xor eax,eax; ret}＝[this+0x730]==2 分支尾跳 thunk**＝case6 臂 0x6f39f880 7 条 {call 0x6f156530=DeleteFileA; jmp 0x6f39f300 模式退场}＝e0192 行机器坐实",
    "F④ 面④CCampaignMenu::slot55 深面＝**e0320④ 既档全闭（CPopupMenu 子帧·'NORMAL'(0)/'HARD'(1) 插入·FUN_6f214880() 档案难度 diff==2→下标 1(HARD) 其余→0(NORMAL)·Unicorn Q4-E1..E4 全过·闭 E-0243 未决②）＋e0315④ CMenu/CPopupMenu 类链 join（+0x1ec=PopupMenuFrame CMenu*·+0x1f0=selected_index·SelectIndex=0x6f0b36e0·AddItem=0x6f0b3af0）＋e0322（0x6f214880=档案单键读 'Difficulty'·FUN_6f22b480 写回映射 0→1/1→2）＋e0191（FUN_6f214220/6f209810 战役族）**＝机读新钉＝0x6f0b41a0 [..,0x6f0b427a) 68 条 own-body＝**CPopupMenu 设选中包装** {[esi+0x1ec] 菜单装载→[esi+0x1f0]=idx 写→CMenu::SelectIndex(0x6f0b36e0)→尾跳 0x6f0bf4f0}＝C1 难度链四站复钉 {0x6f2bc913→0x6f214220/0x6f2bc91a→0x6f209810/0x6f2bc921→0x6f214880/0x6f2bc938→0x6f0b41a0}＝初选二分 dec/dec/push 机读与 e0320④ diff==2 语义逐位对合",
    "F⑤ 面⑤28 站派发谱宿主类归属＝**3/28 宿主 vt 绑定 join {0x6f14d118→COsStaticText slot6（bind 0x6f96242c）·0x6f28442a→CNetGlueGameSetup slot3（0x6f975564）·0x6f84ee41→Net::NetProviderLOOP slot25（0x6fa674e8）}＋25 宿主无 .rdata 绑定（独立函数/派发体·接收者类静态不可归属）**＝dispatch34 复钉恰 28 站零漂移＝R569『28 站无一 SMF 接收者』结论不变＝逐站接收者类名深归属沿留（列表项/局部对象通道）",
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
