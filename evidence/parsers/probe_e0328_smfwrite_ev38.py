# -*- coding: utf-8 -*-
"""probe_e0328_smfwrite_ev38.py -- E-0328 R576 取证窗（BATTLE-CINEWIRE-EV5 续棒二·到限刀）：
R575 沿留移交①-⑤域窗清账＝①FUN_6f0e80f0＝CGxDeviceD3d::ctor own-body 71 条（COL 定谳＋d3d9.dll
装载连线＝e0139 未决②闭合）②0x6f09c760＝快捷键注册原语 own-body 40 条（勘正 R575『按名查帧』注记＝
e0325 既档承载＋TSHashTable COL 坐实）③slot1/34/35 覆写体三件 SEQ（scalar deleting dtor/基体+门+
尾跳形）⑤0x6f2899f0 caller 闭环＋[esi+0x1f8]＝CGlue 串柄域定谳 ④0x6f74f2d0＝CDoodads vt slot87
COL 定谳＋vt imm 站恰 0＝构造点静态不收敛机证。
零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-smfwrite-ev38.txt。
"""
import hashlib
import json
import struct
import sys
import re

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-smfwrite-ev38.txt"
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


def cstr(va, maxn=96):
    b = rd(va, maxn)
    i = b.find(b"\0")
    return b[: i if i >= 0 else maxn].decode("utf-8", "replace")


tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
traw_off = next(r for nm, sv, vs, r, rs in secs if nm == ".text")
traw = data[traw_off:]
trsize = next(rs for nm, sv, vs, r, rs in secs if nm == ".text")

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9", b"\x57\x8b\xf9", b"\x56\x8b\xf2")


def disasm(va, maxb=24576):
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


def one(va, n=16):
    o = va2off(va)
    it = next(md.disasm(data[o : o + n], va))
    return (it.address, it.size, f"{it.mnemonic} {it.op_str}")


eq("S0 Game.dll sha256", hashlib.sha256(data).hexdigest(), EXPECT_GAME_SHA)

D3D71_SEQ = [
    (0x6f0e80f0, 1, 'push esi'),
    (0x6f0e80f1, 2, 'mov esi, ecx'),
    (0x6f0e80f3, 5, 'call 0x6f0e3ee0'),
    (0x6f0e80f8, 6, 'mov dword ptr [esi], 0x6f95d87c'),
    (0x6f0e80fe, 6, 'lea eax, [esi + 0x74c]'),
    (0x6f0e8104, 10, 'mov dword ptr [esi + 0x720], 0'),
    (0x6f0e810e, 5, 'mov ecx, 0xff'),
    (0x6f0e8113, 10, 'mov dword ptr [esi + 0x724], 0'),
    (0x6f0e811d, 10, 'mov dword ptr [esi + 0x728], 0'),
    (0x6f0e8127, 10, 'mov dword ptr [esi + 0x72c], 0'),
    (0x6f0e8131, 1, 'dec ecx'),
    (0x6f0e8132, 6, 'mov dword ptr [eax], 0xffffffff'),
    (0x6f0e8138, 3, 'lea eax, [eax + 0xc]'),
    (0x6f0e813b, 2, 'jns 0x6f0e8131'),
    (0x6f0e813d, 10, 'mov dword ptr [esi + 0x1348], 0xffffffff'),
    (0x6f0e8147, 6, 'lea eax, [esi + 0x135c]'),
    (0x6f0e814d, 10, 'mov dword ptr [esi + 0x1350], 0xffffffff'),
    (0x6f0e8157, 5, 'mov ecx, 0x7f'),
    (0x6f0e815c, 4, 'lea esp, [esp]'),
    (0x6f0e8160, 1, 'dec ecx'),
    (0x6f0e8161, 6, 'mov dword ptr [eax], 0xffffffff'),
    (0x6f0e8167, 3, 'lea eax, [eax + 0x10]'),
    (0x6f0e816a, 2, 'jns 0x6f0e8160'),
    (0x6f0e816c, 10, 'mov dword ptr [esi + 0x1b58], 0xffffffff'),
    (0x6f0e8176, 6, 'lea ecx, [esi + 0x6c0]'),
    (0x6f0e817c, 10, 'mov dword ptr [esi + 0x1bc8], 0'),
    (0x6f0e8186, 2, 'xor eax, eax'),
    (0x6f0e8188, 10, 'mov dword ptr [esi + 0x1bcc], 0xffffffff'),
    (0x6f0e8192, 5, 'mov edx, 6'),
    (0x6f0e8197, 10, 'mov dword ptr [esi + 0x1c3c], 0'),
    (0x6f0e81a1, 10, 'mov dword ptr [esi + 0x1c40], 0xffffffff'),
    (0x6f0e81ab, 10, 'mov dword ptr [esi + 0x1cb0], 0'),
    (0x6f0e81b5, 10, 'mov dword ptr [esi + 0x1cb4], 0xffffffff'),
    (0x6f0e81bf, 10, 'mov dword ptr [esi + 0x1d24], 0'),
    (0x6f0e81c9, 10, 'mov dword ptr [esi + 0x1d28], 0xffffffff'),
    (0x6f0e81d3, 10, 'mov dword ptr [esi + 0x1d98], 0'),
    (0x6f0e81dd, 10, 'mov dword ptr [esi + 0x1d9c], 0xffffffff'),
    (0x6f0e81e7, 10, 'mov dword ptr [esi + 0x1e0c], 0'),
    (0x6f0e81f1, 10, 'mov dword ptr [esi + 0x1e10], 0xffffffff'),
    (0x6f0e81fb, 10, 'mov dword ptr [esi + 0x1e80], 0'),
    (0x6f0e8205, 10, 'mov dword ptr [esi + 0x1e84], 0xffffffff'),
    (0x6f0e820f, 10, 'mov dword ptr [esi + 0x1ef4], 0'),
    (0x6f0e8219, 6, 'mov dword ptr [esi + 0x6b8], eax'),
    (0x6f0e821f, 6, 'mov dword ptr [esi + 0x6bc], eax'),
    (0x6f0e8225, 6, 'lea eax, [esi + 0x6e0]'),
    (0x6f0e822b, 10, 'mov dword ptr [esi + 0x8c], 1'),
    (0x6f0e8235, 10, 'mov dword ptr [esi + 0x574], 0'),
    (0x6f0e823f, 10, 'mov dword ptr [esi + 0x578], 0'),
    (0x6f0e8249, 10, 'mov dword ptr [esi + 0x57c], 0'),
    (0x6f0e8253, 10, 'mov dword ptr [esi + 0x580], 0'),
    (0x6f0e825d, 10, 'mov dword ptr [esi + 0x584], 0'),
    (0x6f0e8267, 2, 'jmp 0x6f0e8270'),
    (0x6f0e8269, 7, 'lea esp, [esp]'),
    (0x6f0e8270, 6, 'mov dword ptr [ecx], 0'),
    (0x6f0e8276, 3, 'lea ecx, [ecx + 4]'),
    (0x6f0e8279, 7, 'mov dword ptr [eax - 4], 0'),
    (0x6f0e8280, 3, 'lea eax, [eax + 8]'),
    (0x6f0e8283, 7, 'mov dword ptr [eax - 8], 0'),
    (0x6f0e828a, 1, 'dec edx'),
    (0x6f0e828b, 2, 'jne 0x6f0e8270'),
    (0x6f0e828d, 6, 'mov dword ptr [esi + 0x6d8], edx'),
    (0x6f0e8293, 3, 'xorps xmm0, xmm0'),
    (0x6f0e8296, 6, 'mov dword ptr [esi + 0x70c], edx'),
    (0x6f0e829c, 2, 'mov eax, esi'),
    (0x6f0e829e, 6, 'mov dword ptr [esi + 0x710], edx'),
    (0x6f0e82a4, 10, 'mov dword ptr [esi + 0x714], 6'),
    (0x6f0e82ae, 6, 'mov dword ptr [esi + 0x718], edx'),
    (0x6f0e82b4, 8, 'movdqu xmmword ptr [esi + 0x734], xmm0'),
    (0x6f0e82bc, 6, 'mov dword ptr [esi + 0x744], edx'),
    (0x6f0e82c2, 1, 'pop esi'),
    (0x6f0e82c3, 1, 'ret '),
]

C760_SEQ = [
    (0x6f09c760, 1, 'push esi'),
    (0x6f09c761, 1, 'push edi'),
    (0x6f09c762, 2, 'mov edi, edx'),
    (0x6f09c764, 2, 'mov esi, ecx'),
    (0x6f09c766, 2, 'test edi, edi'),
    (0x6f09c768, 2, 'je 0x6f09c7bc'),
    (0x6f09c76a, 2, 'test esi, esi'),
    (0x6f09c76c, 2, 'je 0x6f09c7bc'),
    (0x6f09c76e, 5, 'call 0x6f09de10'),
    (0x6f09c773, 5, 'mov eax, dword ptr [0x6fb66344]'),
    (0x6f09c778, 2, 'test eax, eax'),
    (0x6f09c77a, 2, 'jle 0x6f09c7bc'),
    (0x6f09c77c, 5, 'mov eax, dword ptr [0x6fb66340]'),
    (0x6f09c781, 2, 'xor ecx, ecx'),
    (0x6f09c783, 1, 'push ebx'),
    (0x6f09c784, 5, 'push 0x6fbb9e24'),
    (0x6f09c789, 1, 'push edi'),
    (0x6f09c78a, 2, 'mov eax, dword ptr [eax]'),
    (0x6f09c78c, 3, 'mov eax, dword ptr [eax + 4]'),
    (0x6f09c78f, 2, 'test eax, eax'),
    (0x6f09c791, 3, 'cmovle eax, ecx'),
    (0x6f09c794, 3, 'lea ebx, [eax + 0x14]'),
    (0x6f09c797, 2, 'mov ecx, ebx'),
    (0x6f09c799, 5, 'call 0x6f09c130'),
    (0x6f09c79e, 2, 'test eax, eax'),
    (0x6f09c7a0, 2, 'je 0x6f09c7aa'),
    (0x6f09c7a2, 1, 'push eax'),
    (0x6f09c7a3, 2, 'mov ecx, ebx'),
    (0x6f09c7a5, 5, 'call 0x6f09d7d0'),
    (0x6f09c7aa, 3, 'mov dword ptr [esi + 0x64], edi'),
    (0x6f09c7ad, 2, 'mov ecx, ebx'),
    (0x6f09c7af, 3, 'add esi, 0x4c'),
    (0x6f09c7b2, 1, 'push edi'),
    (0x6f09c7b3, 1, 'push esi'),
    (0x6f09c7b4, 5, 'call 0x6f09a670'),
    (0x6f09c7b9, 2, 'mov dword ptr [esi], edi'),
    (0x6f09c7bb, 1, 'pop ebx'),
    (0x6f09c7bc, 1, 'pop edi'),
    (0x6f09c7bd, 1, 'pop esi'),
    (0x6f09c7be, 1, 'ret '),
]

OV1_SEQ = [
    (0x6f28abf0, 1, 'push ebp'),
    (0x6f28abf1, 2, 'mov ebp, esp'),
    (0x6f28abf3, 1, 'push esi'),
    (0x6f28abf4, 2, 'mov esi, ecx'),
    (0x6f28abf6, 5, 'call 0x6f2899f0'),
    (0x6f28abfb, 4, 'test byte ptr [ebp + 8], 1'),
    (0x6f28abff, 2, 'je 0x6f28ac14'),
    (0x6f28ac01, 2, 'test esi, esi'),
    (0x6f28ac03, 2, 'je 0x6f28ac14'),
    (0x6f28ac05, 2, 'push 0'),
    (0x6f28ac07, 2, 'push -1'),
    (0x6f28ac09, 5, 'push 0x6f950b70'),
    (0x6f28ac0e, 1, 'push esi'),
    (0x6f28ac0f, 5, 'call 0x6f1205ce'),
    (0x6f28ac14, 2, 'mov eax, esi'),
    (0x6f28ac16, 1, 'pop esi'),
    (0x6f28ac17, 1, 'pop ebp'),
    (0x6f28ac18, 3, 'ret 4'),
]

OV34_SEQ = [
    (0x6f297220, 1, 'push esi'),
    (0x6f297221, 2, 'mov esi, ecx'),
    (0x6f297223, 5, 'call 0x6f0beac0'),
    (0x6f297228, 6, 'mov edx, dword ptr [esi + 0x1f8]'),
    (0x6f29722e, 2, 'test edx, edx'),
    (0x6f297230, 2, 'je 0x6f29723f'),
    (0x6f297232, 3, 'cmp byte ptr [edx], 0'),
    (0x6f297235, 2, 'je 0x6f29723f'),
    (0x6f297237, 2, 'mov ecx, esi'),
    (0x6f297239, 1, 'pop esi'),
    (0x6f29723a, 5, 'jmp 0x6f29f460'),
    (0x6f29723f, 1, 'pop esi'),
    (0x6f297240, 1, 'ret '),
]

OV35_SEQ = [
    (0x6f2973f0, 1, 'push esi'),
    (0x6f2973f1, 2, 'mov esi, ecx'),
    (0x6f2973f3, 5, 'call 0x6f0beb10'),
    (0x6f2973f8, 2, 'mov ecx, esi'),
    (0x6f2973fa, 1, 'pop esi'),
    (0x6f2973fb, 5, 'jmp 0x6f292290'),
]

CTORB16_SEQ = [
    (0x6f2899f0, 1, 'push esi'),
    (0x6f2899f1, 2, 'mov esi, ecx'),
    (0x6f2899f3, 6, 'mov eax, dword ptr [esi + 0x1f8]'),
    (0x6f2899f9, 6, 'mov dword ptr [esi], 0x6f975fb8'),
    (0x6f2899ff, 10, 'mov dword ptr [esi + 0xb4], 0x6f9760cc'),
    (0x6f289a09, 2, 'test eax, eax'),
    (0x6f289a0b, 2, 'je 0x6f289a1c'),
    (0x6f289a0d, 2, 'push 0'),
    (0x6f289a0f, 2, 'push -1'),
    (0x6f289a11, 5, 'push 0x6f950b70'),
    (0x6f289a16, 1, 'push eax'),
    (0x6f289a17, 5, 'call 0x6f1205ce'),
    (0x6f289a1c, 10, 'mov dword ptr [esi + 0x1f8], 0'),
    (0x6f289a26, 2, 'mov ecx, esi'),
    (0x6f289a28, 1, 'pop esi'),
    (0x6f289a29, 5, 'jmp 0x6f0b3aa0'),
]


# ═══ F1 0x6f0e80f0＝CGxDeviceD3d::ctor（e0106/e0139 join＋未决②闭合）═══
ins = disasm(0x6F0E80F0)
seq_check(ins, D3D71_SEQ, "F1 D3D71 SEQ")
eq("F1 extent 尾", ins[-1][0] + ins[-1][1], 0x6f0e82c4)
eq("F1 vt 写站", one(0x6F0E80F8), (0x6F0E80F8, 6, "mov dword ptr [esi], 0x6f95d87c"))
eq("F1 COL 走查＝类名定谳", col_name(0x6F95D87C), '.?AVCGxDeviceD3d@@')
eq("F1 工厂 tag 实读（PDB 锚）", cstr(0x6F95D93C), 'CGxDeviceD3d\\CGxDeviceD3d.cpp')
eq("F1 GL tag 实读", cstr(0x6F95DA14), 'CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp')
eq("F1 d3d9.dll 串实读", cstr(0x6F95FE3C), 'd3d9.dll')
eq("F1 Direct3DCreate9 串实读", cstr(0x6F95FE48), 'Direct3DCreate9')
eq("F1 d3d9.dll push 站（e0139 未决②闭合）", one(0x6F0EC536), (0x6F0EC536, 5, "push 0x6f95fe3c"))
eq("F1 GetProc 串 push 站", one(0x6F0EC553), (0x6F0EC553, 5, "push 0x6f95fe48"))
eq("F1 工厂 ctor 站复钉（R575）", one(0x6F0E85FB), (0x6F0E85FB, 5, "call 0x6f0e80f0"))
eq("F1 工厂参带复钉", (one(0x6F0E85D5), one(0x6F0E85D7), one(0x6F0E85D9), one(0x6F0E85DE)), ((0x6F0E85D5, 2, "push 0"), (0x6F0E85D7, 2, "push 0x5c"), (0x6F0E85D9, 5, "push 0x6f95d93c"), (0x6F0E85DE, 5, "push 0x1ef8")))


# ═══ F2 0x6f09c760＝快捷键注册原语（勘正 R575 注记＝e0325 既档承载）═══
ins = disasm(0x6F09C760)
seq_check(ins, C760_SEQ, "F2 C760 SEQ")
eq("F2 extent 尾", ins[-1][0] + ins[-1][1], 0x6f09c7bf)
eq("F2 节点分配站", one(0x6F09C76E), (0x6F09C76E, 5, "call 0x6f09de10"))
eq("F2 容器门站", one(0x6F09C773), (0x6F09C773, 5, "mov eax, dword ptr [0x6fb66344]"))
eq("F2 容器基站", one(0x6F09C77C), (0x6F09C77C, 5, "mov eax, dword ptr [0x6fb66340]"))
eq("F2 desc4+0x14 站（e0325 join）", one(0x6F09C794), (0x6F09C794, 3, "lea ebx, [eax + 0x14]"))
eq("F2 哈希查重站", one(0x6F09C799), (0x6F09C799, 5, "call 0x6f09c130"))
eq("F2 查重后处理站", one(0x6F09C7A5), (0x6F09C7A5, 5, "call 0x6f09d7d0"))
eq("F2 desc 存站", one(0x6F09C7AA), (0x6F09C7AA, 3, "mov dword ptr [esi + 0x64], edi"))
eq("F2 插入站（e0061 join＋e0325 勘正2 复钉）", one(0x6F09C7B4), (0x6F09C7B4, 5, "call 0x6f09a670"))
eq("F2 容器 RTTI COL 坐实", col_name(0x6F95A5A4), '.?AV?$TSHashTable@USHORTCUTREGNODE@@VHASHKEY_NONE@@@@')
eq("F2 R575 五臂 call 站复钉1", one(0x6F3B256B), (0x6F3B256B, 5, "call 0x6f09c760"))
eq("F2 R575 五臂 call 站复钉4", one(0x6F3B272D), (0x6F3B272D, 5, "call 0x6f09c760"))


# ═══ F3 三覆写体 own-body ═══
ins = disasm(0x6F28ABF0)
seq_check(ins, OV1_SEQ, "F3 slot1 覆写体 SEQ")
eq("F3 slot1 extent 尾", ins[-1][0] + ins[-1][1], 0x6f28ac1b)
eq("F3 slot1 尾 ret 4", ins[-1][2], "ret 4")
eq("F3 slot1 前奏 B 调用站", one(0x6F28ABF6), (0x6F28ABF6, 5, "call 0x6f2899f0"))
eq("F3 slot1 flags 门站", one(0x6F28ABFB), (0x6F28ABFB, 4, "test byte ptr [ebp + 8], 1"))
eq("F3 slot1 释放串站", one(0x6F28AC09), (0x6F28AC09, 5, "push 0x6f950b70"))
eq("F3 slot1 'delete' 释放站", one(0x6F28AC0F), (0x6F28AC0F, 5, "call 0x6f1205ce"))
e8o, e9o = rel_callers(0x6F28ABF0)
eq("F3 slot1 E8 零＝纯 vt 派发", e8o, [])
eq("F3 slot1 E9 caller（次表[2] 体域）", e9o, [1864934187])
ins = disasm(0x6F297220)
seq_check(ins, OV34_SEQ, "F3 slot34 覆写体 SEQ")
eq("F3 slot34 extent 尾", ins[-1][0] + ins[-1][1], 0x6f297241)
eq("F3 slot34 基体站（R575 diff 表 join）", one(0x6F297223), (0x6F297223, 5, "call 0x6f0beac0"))
eq("F3 slot34 串柄读站", one(0x6F297228), (0x6F297228, 6, "mov edx, dword ptr [esi + 0x1f8]"))
eq("F3 slot34 尾跳站", one(0x6F29723A), (0x6F29723A, 5, "jmp 0x6f29f460"))
ins = disasm(0x6F2973F0)
seq_check(ins, OV35_SEQ, "F3 slot35 覆写体 SEQ")
eq("F3 slot35 extent 尾", ins[-1][0] + ins[-1][1], 0x6f297400)
eq("F3 slot35 基体站", one(0x6F2973F3), (0x6F2973F3, 5, "call 0x6f0beb10"))
eq("F3 slot35 尾跳站", one(0x6F2973FB), (0x6F2973FB, 5, "jmp 0x6f292290"))
eq("F3 slot34 E8/E9 双零", rel_callers(0x6F297220), ([], []))
eq("F3 slot35 E8/E9 双零", rel_callers(0x6F2973F0), ([], []))
eq("F3 slot34 基槽值复钉（R575 diff 表）", dword(0x6F95C358 + 4 * 34), 0x6F0BEAC0)
eq("F3 slot35 基槽值复钉", dword(0x6F95C358 + 4 * 35), 0x6F0BEB10)


# ═══ F5 0x6f2899f0 caller 闭环＋[esi+0x1f8] 域定谳 ═══
ins = disasm(0x6F2899F0)
seq_check(ins, CTORB16_SEQ, "F5 ctorB SEQ（R575 provenance 复钉）")
eq("F5 ctorB extent 尾", ins[-1][0] + ins[-1][1], 0x6f289a2e)
e8b, e9b = rel_callers(0x6F2899F0)
eq("F5 caller E8 恰 1", e8b, [1864936438])
eq("F5 caller E9 零", e9b, [])
eq("F5 caller ∈slot1 体线性包含", any(a == 0x6F28ABF6 for a, _, _ in disasm(0x6F28ABF0)), True)
needle = struct.pack("<I", 0x1F8)
hits = []
k = 0
while True:
    k = traw.find(needle, k)
    if k < 0 or k >= trsize - 4:
        break
    if traw[k - 2] == 0x89 and (traw[k - 1] >> 6) == 2:
        st = k - 2
    elif traw[k - 4] == 0x89 and traw[k - 3] == 0x84 and traw[k - 2] == 0x24:
        st = k - 4
    elif traw[k - 2] == 0xC7 and (traw[k - 1] >> 6) == 2:
        st = k - 2
    else:
        k += 1
        continue
    va = tva + st
    he = host_entry(va)
    if he and 0x6F280000 <= he < 0x6F2A0000:
        try:
            o = va2off(va)
            it = next(md.disasm(data[o : o + 12], va))
            hits.append((va, f"{it.mnemonic} {it.op_str}", he))
        except (StopIteration, SystemExit):
            pass
    k += 1
eq("F5 +0x1f8 写方 0x6f28-0x6f29 glue 带恰 41 站", len(hits), 41)
eq("F5 本类域内写站（ctor A/B 清零带）", [(hex(a), t) for a, t, h in hits if h in (0x6F2887C0, 0x6F2899F0)], [('0x6f2887e4', 'mov dword ptr [esi + 0x1f8], 0'), ('0x6f289a1c', 'mov dword ptr [esi + 0x1f8], 0')])
eq("F5 写方站全表", [(hex(a), t, hex(h)) for a, t, h in hits], [('0x6f287e5b', 'mov dword ptr [esi + 0x1f8], 0', '0x6f287de0'), ('0x6f288620', 'mov dword ptr [esi + 0x1f8], 0', '0x6f288600'), ('0x6f2887e4', 'mov dword ptr [esi + 0x1f8], 0', '0x6f2887c0'), ('0x6f288824', 'mov dword ptr [esi + 0x1f8], 0', '0x6f288800'), ('0x6f288af1', 'mov dword ptr [esi + 0x1f8], 0xffffffff', '0x6f288a90'), ('0x6f288c7e', 'mov dword ptr [esi + 0x1f8], 0', '0x6f288c60'), ('0x6f288d30', 'mov dword ptr [esi + 0x1f8], 0', '0x6f288d10'), ('0x6f289a1c', 'mov dword ptr [esi + 0x1f8], 0', '0x6f2899f0'), ('0x6f289a5c', 'mov dword ptr [esi + 0x1f8], 0', '0x6f289a30'), ('0x6f28d119', 'mov dword ptr [esi + 0x1f8], 0xae80000', '0x6f28d100'), ('0x6f28ec84', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28ec60'), ('0x6f28ed84', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28ed60'), ('0x6f28ee85', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28ee60'), ('0x6f28ef94', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28ef70'), ('0x6f28f094', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28f070'), ('0x6f28f1af', 'mov dword ptr [esi + 0x1f8], eax', '0x6f28f170'), ('0x6f28fa44', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28fa20'), ('0x6f28fb44', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28fb20'), ('0x6f28fc44', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28fc20'), ('0x6f28ffb9', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f28ff96'), ('0x6f290080', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f290066'), ('0x6f290154', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f290130'), ('0x6f290320', 'mov dword ptr [esi + 0x1f8], eax', '0x6f2902c0'), ('0x6f290fe1', 'mov dword ptr [eax + 0x1f8], 0x3f800000', '0x6f290fb3'), ('0x6f291c32', 'mov dword ptr [edx + 0x1f8], 0xffffffff', '0x6f291bd0'), ('0x6f291c7b', 'mov dword ptr [edx + 0x1f8], esi', '0x6f291bd0'), ('0x6f292634', 'mov dword ptr [esi + 0x1f8], eax', '0x6f292420'), ('0x6f292b7b', 'mov dword ptr [esi + 0x1f8], eax', '0x6f292970'), ('0x6f292efc', 'mov dword ptr [esi + 0x1f8], eax', '0x6f292ee0'), ('0x6f2934cb', 'mov dword ptr [esi + 0x1f8], eax', '0x6f293200'), ('0x6f293902', 'mov dword ptr [edi + 0x1f8], eax', '0x6f293890'), ('0x6f293ded', 'mov dword ptr [edi + 0x1f8], eax', '0x6f293c70'), ('0x6f294deb', 'mov dword ptr [esi + 0x1f8], eax', '0x6f294c90'), ('0x6f29ab33', 'mov dword ptr [esi + 0x1f8], 0xffffffff', '0x6f29ab20'), ('0x6f29ac6b', 'mov dword ptr [esi + 0x1f8], 0xffffffff', '0x6f29ac10'), ('0x6f29b7d7', 'mov dword ptr [esi + 0x1f8], eax', '0x6f29b7a0'), ('0x6f29b8b3', 'mov dword ptr [esi + 0x1f8], eax', '0x6f29b880'), ('0x6f29cee1', 'mov dword ptr [ecx + 0x1f8], 0xffffffff', '0x6f29ced0'), ('0x6f29cf39', 'mov dword ptr [ecx + 0x1f8], esi', '0x6f29ced0'), ('0x6f29d81e', 'mov dword ptr [esi + 0x1f8], eax', '0x6f29d7f3'), ('0x6f29d85e', 'mov dword ptr [esi + 0x1f8], eax', '0x6f29d833')])
eq("F5 共偏 float 形站注记", [(hex(a), t) for a, t, h in hits if "0x3f800000" in t or "0xae80000" in t], [('0x6f28d119', 'mov dword ptr [esi + 0x1f8], 0xae80000'), ('0x6f28ec84', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28ed84', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28ee85', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28ef94', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28f094', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28fa44', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28fb44', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28fc44', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f28ffb9', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f290080', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f290154', 'mov dword ptr [eax + 0x1f8], 0x3f800000'), ('0x6f290fe1', 'mov dword ptr [eax + 0x1f8], 0x3f800000')])


# ═══ F4 0x6f74f2d0＝CDoodads vt slot87（e0298 join）═══
refs = dword_refs_all(0x6F74F2D0)
eq("F4 dword refs 恰 1", refs, [('.rdata', 1873124824)])
eq("F4 vt 槽走查", (refs[0][1] - 0x6fa59c7c) // 4 if refs[0][0] == ".rdata" else None, 87)
eq("F4 vtbase COL＝类名定谳", col_name(0x6fa59c7c), '.?AVCDoodads@@')
eq("F4 0x6f74f630 refs 零复钉（R575）", len(dword_refs_all(0x6F74F630)), 0)
needle = struct.pack("<I", 0x6fa59c7c)
k = 0
n_imm = 0
while True:
    k = traw.find(needle, k)
    if k < 0 or k >= trsize - 4:
        break
    for st in (k - 6, k - 7, k - 5):
        if st < 0:
            continue
        try:
            o = va2off(tva + st)
            it = next(md.disasm(data[o : o + 14], tva + st))
            if it.size == k + 4 - st and "0x6fa59c7c" in f"{it.mnemonic} {it.op_str}".replace(" ", ""):
                n_imm += 1
                break
        except (StopIteration, SystemExit):
            pass
    k += 1
eq("F4 CDoodads vt imm 站恰 0＝构造点静态不收敛机证", n_imm, 0)


# ── 摘要 ──
SUMMARY_LINES = json.loads('[\n "E-0328 R576 BATTLE-CINEWIRE-EV5 续棒二（R575 沿留移交①-⑤域窗清账·到限刀）探针摘要",\n "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",\n "F1 面①FUN_6f0e80f0＝CGxDeviceD3d::ctor own-body 71 条 [0x6f0e80f0,0x6f0e82c4) 全 SEQ＝vt 写站→COL 走查 \'.?AVCGxDeviceD3d@@\'＝类名定谳（e0106『他类设备变体嫌疑未开』就此开档）＝工厂 alloc tag 实读 \'CGxDeviceD3d\\\\\\\\CGxDeviceD3d.cpp\'@0x6f95d93c／OpenGL 侧 \'CGxDeviceOpenGL\\\\\\\\CGxDeviceOpenGl.cpp\'@0x6f95da14（PDB 级机读锚）＝**e0139 未决②闭合**＝d3d9.dll@0x6f95fe3c push 站 0x6f0ec536＋Direct3DCreate9@0x6f95fe48 push 站 0x6f0ec553＝LoadLibraryA/GetProcAddress 动态装载连线机读成立＝设备单例 0x6fbc5420 双后端类名全闭 {CGxDeviceOpenGl（R575）/CGxDeviceD3d（本刀）}",\n "F2 面②0x6f09c760＝快捷键注册原语 own-body 40 条 [0x6f09c760,0x6f09c7bf) 全 SEQ＝**勘正 R575『按名查帧原语』注记＝e0325 既档承载（勘正2『TSHashTable 插入站 0x6f09c7b4 属 FUN_6f09c760』复钉＋事实㉖容器门链 join）**＝机读全形 {双空门→call 0x6f09de10→容器门 [0x6fb66344]>0→desc 链 [0x6fb66340]→[eax]→[eax+4]→lea ebx,[eax+0x14]（desc4+0x14·e0325 join）→哈希查重 0x6f09c130→0x6f09d7d0→[esi+0x64]=edi→esi+=0x4c→插入站 0x6f09c7b4 call 0x6f09a670（e0061『哈希桶+id 数组双索引插入』join）→[esi]=edi}＝容器 RTTI COL 坐实 \'.?AV?$TSHashTable@USHORTCUTREGNODE@@VHASHKEY_NONE@@@@\'（vt 0x6f95a5a4·e0325 事实㉖业务名 COL 机读坐实）＝R575 面②五臂 edi 源语义精化＝模式按钮帧快捷键注册返回（0x6f3b23a0 五臂=帧绑定+快捷键注册）",\n "F3 面③slot1/34/35 覆写体 own-body 三件全破＝slot1 0x6f28abf0 18 条 ret 4 SEQ＝**CGluePopupMenuWar3::scalar deleting dtor**（call 0x6f2899f0 dtor 前奏 B→test [ebp+8]&1→\'delete\' tag 释放 esi 0x6f1205ce）＝E9 caller 恰 1 {0x6f28a32b＝次表[2] 覆写体 0x6f28a325 域尾跳}＝纯 vt 派发＋slot34 0x6f297220 13 条 SEQ＝基 call 0x6f0beac0（CPopupMenu slot34 基体·R575 diff 表 join）→[esi+0x1f8] 门→尾跳 0x6f29f460＋slot35 0x6f2973f0 6 条 SEQ＝基 call 0x6f0beb10→尾跳 0x6f292290＝三体 E8 双零＝纯 vt 虚成员",\n "F5 面⑤0x6f2899f0＝dtor 前奏 B caller 链闭环＝caller E8 恰 1 {0x6f28abf6∈slot1 覆写体}＋E9 零＋线性包含机证＝**[esi+0x1f8]＝CGluePopupMenuWar3 串柄/文本引用域机读承载**（+0x1f8 写方 0x6f28-0x6f29 glue 带普查恰 41 站＝E-0152 多类共偏形·float 形异类站 13 枚 {0x3f800000/0xae80000}·本类域内写站＝ctor A/B 清零两站 {0x6f2887e4/0x6f289a1c}·slot34 读站域）＝R575 ctor A/dtor B 的 [esi+0x1f8]=0 域语义就此定谳",\n "F4 面④0x6f74f2d0＝**CDoodads vt slot87**（dword refs 恰 1 {.rdata 0x6fa59dd8}→vtbase 0x6fa59c7c→COL 走查 \'.?AVCDoodads@@\'＝类名定谳·e0298『vt+0x15c 放置行申请』宿主类坐实）＝0x6f74f630 数组元素链接收者=CDoodads 实例（[edi+0x34] 数组基/[edi+0x30] 计数域＝CDoodads 成员域机读承载）＝**CDoodads vt imm 站恰 0（全 .text 普查）＝构造点静态不收敛机证**（非 55 序言 imm 构造形·构造点域窗沿留）＝R575 面⑤元素类名窗就此闭口（类名链 CDoodads 闭合·ctor 形态如实登记）",\n "PASS {PASS} FAIL {FAIL}"\n]')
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
