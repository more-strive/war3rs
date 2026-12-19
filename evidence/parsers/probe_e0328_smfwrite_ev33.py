# -*- coding: utf-8 -*-
"""probe_e0328_smfwrite_ev33.py -- E-0328 R565 取证窗（BATTLE-CINEWIRE-EV4 死窗接替窗·前身 BATTLE-CINEWIRE-W 续棒三稿收编）：
R562 沿留⑤「三帧族内容写方域＝CSimpleMessageFrame 文本写方」＝ctor 全转录＋vt28＋
slot27 AddMessage＋ClearMessages＋DisplayTimedText 写方链（信封/native/三包装体）＋
四实例勘正＋slot 普查＋vt[3] 臂 [0xac] 读站。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-smfwrite-ev33.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-smfwrite-ev33.txt"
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


# ── SEQ 期望表（builder 机械生成·零手抄） ──
CTOR_SEQ = [
    (0x6f0c1ac0, 1, 'push ebp'),
    (0x6f0c1ac1, 2, 'mov ebp, esp'),
    (0x6f0c1ac3, 1, 'push esi'),
    (0x6f0c1ac4, 3, 'push dword ptr [ebp + 8]'),
    (0x6f0c1ac7, 2, 'mov esi, ecx'),
    (0x6f0c1ac9, 5, 'call 0x6f0b8c00'),
    (0x6f0c1ace, 6, 'mov dword ptr [esi], 0x6f95cf38'),
    (0x6f0c1ad4, 2, 'mov eax, esi'),
    (0x6f0c1ad6, 10, 'mov dword ptr [esi + 0x140], 0'),
    (0x6f0c1ae0, 10, 'mov dword ptr [esi + 0x144], 0'),
    (0x6f0c1aea, 10, 'mov dword ptr [esi + 0x148], 0'),
    (0x6f0c1af4, 10, 'mov dword ptr [esi + 0x150], 0'),
    (0x6f0c1afe, 10, 'mov dword ptr [esi + 0x154], 0'),
    (0x6f0c1b08, 10, 'mov dword ptr [esi + 0x158], 0'),
    (0x6f0c1b12, 10, 'mov dword ptr [esi + 0x15c], 0'),
    (0x6f0c1b1c, 10, 'mov dword ptr [esi + 0x160], 0'),
    (0x6f0c1b26, 10, 'mov dword ptr [esi + 0x164], 0'),
    (0x6f0c1b30, 10, 'mov dword ptr [esi + 0x168], 0'),
    (0x6f0c1b3a, 10, 'mov dword ptr [esi + 0x16c], 0'),
    (0x6f0c1b44, 10, 'mov dword ptr [esi + 0x174], 0'),
    (0x6f0c1b4e, 10, 'mov dword ptr [esi + 0x178], 0'),
    (0x6f0c1b58, 10, 'mov dword ptr [esi + 0x17c], 0'),
    (0x6f0c1b62, 10, 'mov dword ptr [esi + 0x180], 0'),
    (0x6f0c1b6c, 10, 'mov dword ptr [esi + 0x184], 0'),
    (0x6f0c1b76, 10, 'mov dword ptr [esi + 0x188], 0'),
    (0x6f0c1b80, 10, 'mov dword ptr [esi + 0x18c], 0'),
    (0x6f0c1b8a, 10, 'mov dword ptr [esi + 0x190], 0'),
    (0x6f0c1b94, 10, 'mov dword ptr [esi + 0x124], 0'),
    (0x6f0c1b9e, 10, 'mov dword ptr [esi + 0x128], 0'),
    (0x6f0c1ba8, 10, 'mov dword ptr [esi + 0x12c], 0'),
    (0x6f0c1bb2, 10, 'mov dword ptr [esi + 0x130], 0'),
    (0x6f0c1bbc, 10, 'mov dword ptr [esi + 0x134], 0'),
    (0x6f0c1bc6, 10, 'mov dword ptr [esi + 0x138], 0'),
    (0x6f0c1bd0, 10, 'mov dword ptr [esi + 0x13c], 1'),
    (0x6f0c1bda, 10, 'mov dword ptr [esi + 0x14c], 0x40400000'),
    (0x6f0c1be4, 10, 'mov dword ptr [esi + 0x170], 1'),
    (0x6f0c1bee, 1, 'pop esi'),
    (0x6f0c1bef, 1, 'pop ebp'),
    (0x6f0c1bf0, 3, 'ret 4'),
]
CTOR_VA = 0x6f0c1ac0
CTOR_END = 0x6f0c1bf3
CTOR_COUNT = 39

SLOT27_SEQ = [
    (0x6f0c2070, 1, 'push ebp'),
    (0x6f0c2071, 2, 'mov ebp, esp'),
    (0x6f0c2073, 1, 'push esi'),
    (0x6f0c2074, 6, 'mov esi, dword ptr [ecx + 0x178]'),
    (0x6f0c207a, 1, 'push edi'),
    (0x6f0c207b, 6, 'lea edi, [ecx + 0x174]'),
    (0x6f0c2081, 1, 'inc esi'),
    (0x6f0c2082, 2, 'cmp esi, dword ptr [edi]'),
    (0x6f0c2084, 2, 'jbe 0x6f0c20ad'),
    (0x6f0c2086, 3, 'mov ecx, dword ptr [edi + 0xc]'),
    (0x6f0c2089, 2, 'test ecx, ecx'),
    (0x6f0c208b, 2, 'jne 0x6f0c2097'),
    (0x6f0c208d, 1, 'push esi'),
    (0x6f0c208e, 2, 'mov ecx, edi'),
    (0x6f0c2090, 5, 'call 0x6f0c2270'),
    (0x6f0c2095, 2, 'mov ecx, eax'),
    (0x6f0c2097, 2, 'xor edx, edx'),
    (0x6f0c2099, 2, 'mov eax, esi'),
    (0x6f0c209b, 2, 'div ecx'),
    (0x6f0c209d, 2, 'test edx, edx'),
    (0x6f0c209f, 2, 'je 0x6f0c20a5'),
    (0x6f0c20a1, 2, 'sub ecx, edx'),
    (0x6f0c20a3, 2, 'add esi, ecx'),
    (0x6f0c20a5, 1, 'push esi'),
    (0x6f0c20a6, 2, 'mov ecx, edi'),
    (0x6f0c20a8, 5, 'call 0x6f0c28e0'),
    (0x6f0c20ad, 3, 'mov eax, dword ptr [edi + 4]'),
    (0x6f0c20b0, 2, 'mov esi, eax'),
    (0x6f0c20b2, 3, 'shl esi, 4'),
    (0x6f0c20b5, 3, 'lea eax, [eax + 1]'),
    (0x6f0c20b8, 3, 'mov dword ptr [edi + 4], eax'),
    (0x6f0c20bb, 3, 'add esi, dword ptr [edi + 8]'),
    (0x6f0c20be, 2, 'je 0x6f0c20c9'),
    (0x6f0c20c0, 7, 'mov dword ptr [esi + 4], 0'),
    (0x6f0c20c7, 2, 'jmp 0x6f0c20cb'),
    (0x6f0c20c9, 2, 'xor esi, esi'),
    (0x6f0c20cb, 2, 'push 0x6f'),
    (0x6f0c20cd, 5, 'push 0x6f95cfa8'),
    (0x6f0c20d2, 3, 'push dword ptr [ebp + 8]'),
    (0x6f0c20d5, 5, 'call 0x6f120688'),
    (0x6f0c20da, 5, 'movss xmm0, dword ptr [ebp + 0x10]'),
    (0x6f0c20df, 2, 'mov dword ptr [esi], eax'),
    (0x6f0c20e1, 3, 'mov eax, dword ptr [ebp + 0xc]'),
    (0x6f0c20e4, 1, 'pop edi'),
    (0x6f0c20e5, 2, 'mov eax, dword ptr [eax]'),
    (0x6f0c20e7, 3, 'mov dword ptr [esi + 4], eax'),
    (0x6f0c20ea, 3, 'mov eax, dword ptr [ebp + 0x14]'),
    (0x6f0c20ed, 5, 'movss dword ptr [esi + 8], xmm0'),
    (0x6f0c20f2, 3, 'mov dword ptr [esi + 0xc], eax'),
    (0x6f0c20f5, 1, 'pop esi'),
    (0x6f0c20f6, 1, 'pop ebp'),
    (0x6f0c20f7, 3, 'ret 0x10'),
]
SLOT27_VA = 0x6f0c2070
SLOT27_END = 0x6f0c20fa
SLOT27_COUNT = 52

CLEARMSG_SEQ = [
    (0x6f0c2340, 1, 'push esi'),
    (0x6f0c2341, 2, 'mov esi, ecx'),
    (0x6f0c2343, 1, 'push edi'),
    (0x6f0c2344, 2, 'xor edi, edi'),
    (0x6f0c2346, 6, 'cmp dword ptr [esi + 0x124], edi'),
    (0x6f0c234c, 2, 'jbe 0x6f0c236f'),
    (0x6f0c234e, 1, 'push ebx'),
    (0x6f0c234f, 2, 'xor ebx, ebx'),
    (0x6f0c2351, 6, 'mov eax, dword ptr [esi + 0x18c]'),
    (0x6f0c2357, 2, 'mov ecx, esi'),
    (0x6f0c2359, 4, 'push dword ptr [ebx + eax + 8]'),
    (0x6f0c235d, 5, 'call 0x6f0c2450'),
    (0x6f0c2362, 1, 'inc edi'),
    (0x6f0c2363, 3, 'lea ebx, [ebx + 0xc]'),
    (0x6f0c2366, 6, 'cmp edi, dword ptr [esi + 0x124]'),
    (0x6f0c236c, 2, 'jb 0x6f0c2351'),
    (0x6f0c236e, 1, 'pop ebx'),
    (0x6f0c236f, 1, 'pop edi'),
    (0x6f0c2370, 2, 'mov ecx, esi'),
    (0x6f0c2372, 1, 'pop esi'),
    (0x6f0c2373, 5, 'jmp 0x6f0c2380'),
]
CLEARMSG_VA = 0x6f0c2340
CLEARMSG_END = 0x6f0c2378
CLEARMSG_COUNT = 21

ENVELOPE_SEQ = [
    (0x6f357690, 1, 'push ebp'),
    (0x6f357691, 2, 'mov ebp, esp'),
    (0x6f357693, 6, 'sub esp, 0x408'),
    (0x6f357699, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f35769e, 2, 'xor eax, ebp'),
    (0x6f3576a0, 3, 'mov dword ptr [ebp - 4], eax'),
    (0x6f3576a3, 1, 'push ebx'),
    (0x6f3576a4, 3, 'mov ebx, dword ptr [ebp + 0xc]'),
    (0x6f3576a7, 1, 'push esi'),
    (0x6f3576a8, 1, 'push edi'),
    (0x6f3576a9, 3, 'mov edi, dword ptr [ebp + 8]'),
    (0x6f3576ac, 2, 'mov esi, ecx'),
    (0x6f3576ae, 3, 'mov ecx, dword ptr [ebp + 0x14]'),
    (0x6f3576b1, 6, 'mov dword ptr [ebp - 0x408], ecx'),
    (0x6f3576b7, 2, 'test edi, edi'),
    (0x6f3576b9, 2, 'je 0x6f35771c'),
    (0x6f3576bb, 3, 'cmp byte ptr [edi], 0'),
    (0x6f3576be, 2, 'je 0x6f35771c'),
    (0x6f3576c0, 3, 'sub esp, 8'),
    (0x6f3576c3, 2, 'mov ecx, esi'),
    (0x6f3576c5, 8, 'mov dword ptr [esp + 4], 0'),
    (0x6f3576cd, 7, 'mov dword ptr [esp], 0'),
    (0x6f3576d4, 5, 'call 0x6f357580'),
    (0x6f3576d9, 7, 'cmp dword ptr [ebp - 0x408], 0'),
    (0x6f3576e0, 5, 'mov ecx, 0x6f950d90'),
    (0x6f3576e5, 1, 'push ebx'),
    (0x6f3576e6, 1, 'push edi'),
    (0x6f3576e7, 2, 'push 0x12'),
    (0x6f3576e9, 5, 'push 0xac'),
    (0x6f3576ee, 5, 'push 0xcc'),
    (0x6f3576f3, 5, 'push 0xff'),
    (0x6f3576f8, 5, 'mov eax, 0x6f95be10'),
    (0x6f3576fd, 3, 'cmove eax, ecx'),
    (0x6f357700, 1, 'push eax'),
    (0x6f357701, 5, 'push 0x6f98d6f4'),
    (0x6f357706, 6, 'lea eax, [ebp - 0x404]'),
    (0x6f35770c, 5, 'push 0x400'),
    (0x6f357711, 1, 'push eax'),
    (0x6f357712, 5, 'call 0x6f1205d4'),
    (0x6f357717, 3, 'add esp, 0x28'),
    (0x6f35771a, 2, 'jmp 0x6f357746'),
    (0x6f35771c, 2, 'test ecx, ecx'),
    (0x6f35771e, 5, 'mov edx, 0x6f950d90'),
    (0x6f357723, 1, 'push ebx'),
    (0x6f357724, 5, 'mov eax, 0x6f95be10'),
    (0x6f357729, 3, 'cmove eax, edx'),
    (0x6f35772c, 1, 'push eax'),
    (0x6f35772d, 5, 'push 0x6f952d1c'),
    (0x6f357732, 6, 'lea eax, [ebp - 0x404]'),
    (0x6f357738, 5, 'push 0x400'),
    (0x6f35773d, 1, 'push eax'),
    (0x6f35773e, 5, 'call 0x6f1205d4'),
    (0x6f357743, 3, 'add esp, 0x14'),
    (0x6f357746, 4, 'cmp dword ptr [ebp + 0x18], 0'),
    (0x6f35774a, 2, 'je 0x6f35776f'),
    (0x6f35774c, 6, 'mov ecx, dword ptr [esi + 0x3e8]'),
    (0x6f357752, 3, 'lea edx, [ebp + 0x1c]'),
    (0x6f357755, 5, 'movss xmm0, dword ptr [ebp + 0x10]'),
    (0x6f35775a, 2, 'push 0'),
    (0x6f35775c, 1, 'push ecx'),
    (0x6f35775d, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f35775f, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f357764, 1, 'push edx'),
    (0x6f357765, 6, 'lea edx, [ebp - 0x404]'),
    (0x6f35776b, 1, 'push edx'),
    (0x6f35776c, 3, 'call dword ptr [eax + 0x6c]'),
    (0x6f35776f, 6, 'mov eax, dword ptr [esi + 0x23c]'),
    (0x6f357775, 2, 'test eax, eax'),
    (0x6f357777, 2, 'je 0x6f35778e'),
    (0x6f357779, 3, 'mov ecx, dword ptr [eax + 0x10]'),
    (0x6f35777c, 2, 'test ecx, ecx'),
    (0x6f35777e, 2, 'je 0x6f35778e'),
    (0x6f357780, 2, 'push 1'),
    (0x6f357782, 6, 'lea eax, [ebp - 0x404]'),
    (0x6f357788, 1, 'push eax'),
    (0x6f357789, 5, 'call 0x6f38d3c0'),
    (0x6f35778e, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f357791, 1, 'pop edi'),
    (0x6f357792, 1, 'pop esi'),
    (0x6f357793, 2, 'xor ecx, ebp'),
    (0x6f357795, 1, 'pop ebx'),
    (0x6f357796, 5, 'call 0x6f771125'),
    (0x6f35779b, 2, 'mov esp, ebp'),
    (0x6f35779d, 1, 'pop ebp'),
    (0x6f35779e, 3, 'ret 0x18'),
]
ENVELOPE_VA = 0x6f357690
ENVELOPE_END = 0x6f3577a1
ENVELOPE_COUNT = 85

WRAP640_SEQ = [
    (0x6f357640, 1, 'push ebp'),
    (0x6f357641, 2, 'mov ebp, esp'),
    (0x6f357643, 5, 'movss xmm0, dword ptr [ebp + 0xc]'),
    (0x6f357648, 1, 'push esi'),
    (0x6f357649, 3, 'sub esp, 8'),
    (0x6f35764c, 2, 'mov esi, ecx'),
    (0x6f35764e, 6, 'movss dword ptr [esp + 4], xmm0'),
    (0x6f357654, 5, 'movss xmm0, dword ptr [ebp + 8]'),
    (0x6f357659, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f35765e, 5, 'call 0x6f357580'),
    (0x6f357663, 5, 'movss xmm0, dword ptr [ebp + 0x14]'),
    (0x6f357668, 3, 'mov eax, dword ptr [ebp + 0x18]'),
    (0x6f35766b, 1, 'push ecx'),
    (0x6f35766c, 2, 'mov ecx, esp'),
    (0x6f35766e, 2, 'push 1'),
    (0x6f357670, 2, 'push 0'),
    (0x6f357672, 1, 'push ecx'),
    (0x6f357673, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f357678, 3, 'push dword ptr [ebp + 0x10]'),
    (0x6f35767b, 2, 'mov dword ptr [ecx], eax'),
    (0x6f35767d, 2, 'mov ecx, esi'),
    (0x6f35767f, 2, 'push 0'),
    (0x6f357681, 5, 'call 0x6f357690'),
    (0x6f357686, 1, 'pop esi'),
    (0x6f357687, 1, 'pop ebp'),
    (0x6f357688, 3, 'ret 0x14'),
]
WRAP640_VA = 0x6f357640
WRAP640_END = 0x6f35768b
WRAP640_COUNT = 26

WRAP4B0_SEQ = [
    (0x6f3574b0, 1, 'push ebp'),
    (0x6f3574b1, 2, 'mov ebp, esp'),
    (0x6f3574b3, 1, 'push esi'),
    (0x6f3574b4, 2, 'mov esi, ecx'),
    (0x6f3574b6, 6, 'mov ecx, dword ptr [esi + 0x3f0]'),
    (0x6f3574bc, 2, 'test ecx, ecx'),
    (0x6f3574be, 2, 'je 0x6f3574e4'),
    (0x6f3574c0, 5, 'call 0x6f0c2340'),
    (0x6f3574c5, 6, 'mov ecx, dword ptr [esi + 0x3f0]'),
    (0x6f3574cb, 3, 'lea edx, [ebp + 0x10]'),
    (0x6f3574ce, 5, 'movss xmm0, dword ptr [ebp + 0xc]'),
    (0x6f3574d3, 2, 'push 0'),
    (0x6f3574d5, 1, 'push ecx'),
    (0x6f3574d6, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3574d8, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3574dd, 1, 'push edx'),
    (0x6f3574de, 3, 'push dword ptr [ebp + 8]'),
    (0x6f3574e1, 3, 'call dword ptr [eax + 0x6c]'),
    (0x6f3574e4, 1, 'pop esi'),
    (0x6f3574e5, 1, 'pop ebp'),
    (0x6f3574e6, 3, 'ret 0xc'),
]
WRAP4B0_VA = 0x6f3574b0
WRAP4B0_END = 0x6f3574e9
WRAP4B0_COUNT = 21

CHATBODY_SEQ = [
    (0x6f358120, 1, 'push ebp'),
    (0x6f358121, 2, 'mov ebp, esp'),
    (0x6f358123, 6, 'sub esp, 0x104'),
    (0x6f358129, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f35812e, 2, 'xor eax, ebp'),
    (0x6f358130, 3, 'mov dword ptr [ebp - 4], eax'),
    (0x6f358133, 1, 'push esi'),
    (0x6f358134, 2, 'mov esi, ecx'),
    (0x6f358136, 7, 'cmp dword ptr [esi + 0x264], 0'),
    (0x6f35813d, 2, 'jne 0x6f358194'),
    (0x6f35813f, 7, 'cmp dword ptr [esi + 0x1ac], 0'),
    (0x6f358146, 2, 'je 0x6f358194'),
    (0x6f358148, 5, 'call 0x6f350ac0'),
    (0x6f35814d, 2, 'test eax, eax'),
    (0x6f35814f, 2, 'jne 0x6f358194'),
    (0x6f358151, 6, 'mov ecx, dword ptr [esi + 0x3cc]'),
    (0x6f358157, 6, 'lea eax, [ebp - 0x104]'),
    (0x6f35815d, 5, 'push 0x100'),
    (0x6f358162, 1, 'push eax'),
    (0x6f358163, 3, 'push dword ptr [ebp + 8]'),
    (0x6f358166, 5, 'call 0x6f3bec10'),
    (0x6f35816b, 1, 'push ecx'),
    (0x6f35816c, 2, 'mov eax, esp'),
    (0x6f35816e, 1, 'push ecx'),
    (0x6f35816f, 7, 'mov dword ptr [esp], 0x41200000'),
    (0x6f358176, 2, 'mov ecx, esi'),
    (0x6f358178, 6, 'mov dword ptr [eax], 0xfffed312'),
    (0x6f35817e, 6, 'lea eax, [ebp - 0x104]'),
    (0x6f358184, 1, 'push eax'),
    (0x6f358185, 5, 'call 0x6f3574b0'),
    (0x6f35818a, 5, 'mov ecx, 0x6f98c97c'),
    (0x6f35818f, 5, 'call 0x6f33bc20'),
    (0x6f358194, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f358197, 2, 'xor ecx, ebp'),
    (0x6f358199, 1, 'pop esi'),
    (0x6f35819a, 5, 'call 0x6f771125'),
    (0x6f35819f, 2, 'mov esp, ebp'),
    (0x6f3581a1, 1, 'pop ebp'),
    (0x6f3581a2, 3, 'ret 4'),
]
CHATBODY_VA = 0x6f358120
CHATBODY_END = 0x6f3581a5
CHATBODY_COUNT = 39

COORD580_SEQ = [
    (0x6f357580, 1, 'push ebp'),
    (0x6f357581, 2, 'mov ebp, esp'),
    (0x6f357583, 5, 'movss xmm1, dword ptr [ebp + 8]'),
    (0x6f357588, 3, 'sub esp, 0x10'),
    (0x6f35758b, 3, 'xorps xmm0, xmm0'),
    (0x6f35758e, 3, 'comiss xmm1, xmm0'),
    (0x6f357591, 1, 'push esi'),
    (0x6f357592, 2, 'mov esi, ecx'),
    (0x6f357594, 2, 'ja 0x6f35759b'),
    (0x6f357596, 5, 'movss dword ptr [ebp + 8], xmm0'),
    (0x6f35759b, 5, 'movss xmm1, dword ptr [ebp + 0xc]'),
    (0x6f3575a0, 3, 'comiss xmm1, xmm0'),
    (0x6f3575a3, 2, 'ja 0x6f3575aa'),
    (0x6f3575a5, 5, 'movss dword ptr [ebp + 0xc], xmm0'),
    (0x6f3575aa, 6, 'mov ecx, dword ptr [esi + 0x3e4]'),
    (0x6f3575b0, 3, 'lea edx, [ebp - 0x10]'),
    (0x6f3575b3, 4, 'movups xmmword ptr [ebp - 0x10], xmm0'),
    (0x6f3575b7, 1, 'push edx'),
    (0x6f3575b8, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3575ba, 3, 'call dword ptr [eax + 0x10]'),
    (0x6f3575bd, 5, 'movss xmm1, dword ptr [ebp - 8]'),
    (0x6f3575c2, 8, 'addss xmm1, dword ptr [0x6f98da8c]'),
    (0x6f3575ca, 8, 'movss xmm0, dword ptr [0x6f98da94]'),
    (0x6f3575d2, 5, 'movss xmm3, dword ptr [ebp - 4]'),
    (0x6f3575d7, 8, 'subss xmm3, dword ptr [0x6f98da90]'),
    (0x6f3575df, 2, 'push 1'),
    (0x6f3575e1, 4, 'subss xmm0, xmm1'),
    (0x6f3575e5, 6, 'mov ecx, dword ptr [esi + 0x3e8]'),
    (0x6f3575eb, 3, 'sub esp, 8'),
    (0x6f3575ee, 5, 'mulss xmm0, dword ptr [ebp + 0xc]'),
    (0x6f3575f3, 4, 'addss xmm0, xmm1'),
    (0x6f3575f7, 5, 'subss xmm0, dword ptr [ebp - 8]'),
    (0x6f3575fc, 6, 'movss dword ptr [esp + 4], xmm0'),
    (0x6f357602, 8, 'movss xmm0, dword ptr [0x6f97b49c]'),
    (0x6f35760a, 4, 'subss xmm0, xmm3'),
    (0x6f35760e, 5, 'mulss xmm0, dword ptr [ebp + 8]'),
    (0x6f357613, 4, 'addss xmm0, xmm3'),
    (0x6f357617, 5, 'subss xmm0, dword ptr [ebp - 4]'),
    (0x6f35761c, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f357621, 2, 'push 1'),
    (0x6f357623, 6, 'push dword ptr [esi + 0x3e4]'),
    (0x6f357629, 2, 'push 7'),
    (0x6f35762b, 5, 'call 0x6f0bd8a0'),
    (0x6f357630, 1, 'pop esi'),
    (0x6f357631, 2, 'mov esp, ebp'),
    (0x6f357633, 1, 'pop ebp'),
    (0x6f357634, 3, 'ret 8'),
]
COORD580_VA = 0x6f357580
COORD580_END = 0x6f357637
COORD580_COUNT = 47

ASM2100_SEQ = [
    (0x6f0c2100, 1, 'push ebp'),
    (0x6f0c2101, 2, 'mov ebp, esp'),
    (0x6f0c2103, 3, 'sub esp, 8'),
    (0x6f0c2106, 1, 'push ebx'),
    (0x6f0c2107, 1, 'push esi'),
    (0x6f0c2108, 1, 'push edi'),
    (0x6f0c2109, 2, 'mov esi, ecx'),
    (0x6f0c210b, 2, 'push 0'),
    (0x6f0c210d, 3, 'mov dword ptr [ebp - 4], esi'),
    (0x6f0c2110, 5, 'call 0x6f0c2ba0'),
    (0x6f0c2115, 6, 'mov eax, dword ptr [esi + 0x18c]'),
    (0x6f0c211b, 3, 'mov esi, dword ptr [ebp + 0xc]'),
    (0x6f0c211e, 3, 'push dword ptr [ebp + 8]'),
    (0x6f0c2121, 3, 'mov edi, dword ptr [eax + 8]'),
    (0x6f0c2124, 2, 'mov eax, dword ptr [esi]'),
    (0x6f0c2126, 3, 'lea ecx, [edi + 8]'),
    (0x6f0c2129, 3, 'mov dword ptr [edi + 4], eax'),
    (0x6f0c212c, 5, 'call 0x6f0c1020'),
    (0x6f0c2131, 1, 'push esi'),
    (0x6f0c2132, 3, 'lea ecx, [edi + 8]'),
    (0x6f0c2135, 5, 'call 0x6f0bfa30'),
    (0x6f0c213a, 3, 'push dword ptr [ebp + 0x14]'),
    (0x6f0c213d, 3, 'mov esi, dword ptr [ebp - 4]'),
    (0x6f0c2140, 2, 'mov ecx, esi'),
    (0x6f0c2142, 3, 'sub esp, 8'),
    (0x6f0c2145, 8, 'movss xmm0, dword ptr [esi + 0x14c]'),
    (0x6f0c214d, 6, 'movss dword ptr [esp + 4], xmm0'),
    (0x6f0c2153, 5, 'movss xmm0, dword ptr [ebp + 0x10]'),
    (0x6f0c2158, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f0c215d, 1, 'push edi'),
    (0x6f0c215e, 5, 'call 0x6f0c3030'),
    (0x6f0c2163, 3, 'mov eax, dword ptr [edi + 8]'),
    (0x6f0c2166, 3, 'lea ecx, [edi + 8]'),
    (0x6f0c2169, 3, 'mov eax, dword ptr [eax + 0x1c]'),
    (0x6f0c216c, 2, 'call eax'),
    (0x6f0c216e, 3, 'fstp dword ptr [ebp + 0xc]'),
    (0x6f0c2171, 5, 'movss xmm0, dword ptr [ebp + 0xc]'),
    (0x6f0c2176, 3, 'sub esp, 8'),
    (0x6f0c2179, 8, 'divss xmm0, dword ptr [esi + 0x130]'),
    (0x6f0c2181, 3, 'cvtps2pd xmm0, xmm0'),
    (0x6f0c2184, 8, 'addsd xmm0, qword ptr [0x6f95cfc0]'),
    (0x6f0c218c, 5, 'movsd qword ptr [ebp - 8], xmm0'),
    (0x6f0c2191, 3, 'fld qword ptr [ebp - 8]'),
    (0x6f0c2194, 3, 'fstp qword ptr [esp]'),
    (0x6f0c2197, 5, 'call 0x6f771f74'),
    (0x6f0c219c, 3, 'fstp dword ptr [ebp + 0xc]'),
    (0x6f0c219f, 5, 'movss xmm0, dword ptr [ebp + 0xc]'),
    (0x6f0c21a4, 3, 'add esp, 8'),
    (0x6f0c21a7, 7, 'comiss xmm0, dword ptr [0x6f950d8c]'),
    (0x6f0c21ae, 5, 'movss dword ptr [ebp + 0xc], xmm0'),
    (0x6f0c21b3, 2, 'jbe 0x6f0c21f3'),
    (0x6f0c21b5, 5, 'call 0x6f7712e0'),
    (0x6f0c21ba, 6, 'cmp dword ptr [esi + 0x124], eax'),
    (0x6f0c21c0, 2, 'jbe 0x6f0c21f3'),
    (0x6f0c21c2, 2, 'xor ebx, ebx'),
    (0x6f0c21c4, 6, 'cmp dword ptr [esi + 0x170], ebx'),
    (0x6f0c21ca, 3, 'sete bl'),
    (0x6f0c21cd, 3, 'lea ecx, [ecx]'),
    (0x6f0c21d0, 1, 'push ebx'),
    (0x6f0c21d1, 2, 'mov ecx, esi'),
    (0x6f0c21d3, 5, 'call 0x6f0c2ba0'),
    (0x6f0c21d8, 5, 'movss xmm0, dword ptr [ebp + 0xc]'),
    (0x6f0c21dd, 8, 'subss xmm0, dword ptr [0x6f950d8c]'),
    (0x6f0c21e5, 7, 'comiss xmm0, dword ptr [0x6f950d8c]'),
    (0x6f0c21ec, 5, 'movss dword ptr [ebp + 0xc], xmm0'),
    (0x6f0c21f1, 2, 'ja 0x6f0c21d0'),
    (0x6f0c21f3, 1, 'pop edi'),
    (0x6f0c21f4, 1, 'pop esi'),
    (0x6f0c21f5, 1, 'pop ebx'),
    (0x6f0c21f6, 2, 'mov esp, ebp'),
    (0x6f0c21f8, 1, 'pop ebp'),
    (0x6f0c21f9, 3, 'ret 0x10'),
]
ASM2100_VA = 0x6f0c2100
ASM2100_END = 0x6f0c21fc
ASM2100_COUNT = 72

ARM1C70_SEQ = [
    (0x6f351c70, 1, 'push esi'),
    (0x6f351c71, 2, 'mov esi, ecx'),
    (0x6f351c73, 6, 'mov eax, dword ptr [esi + 0x41c]'),
    (0x6f351c79, 7, 'cmp byte ptr [eax + 0xac], 0xff'),
    (0x6f351c80, 2, 'jae 0x6f351ca7'),
    (0x6f351c82, 6, 'mov ecx, dword ptr [esi + 0x3f4]'),
    (0x6f351c88, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f351c8a, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f351c90, 6, 'mov ecx, dword ptr [esi + 0x41c]'),
    (0x6f351c96, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f351c98, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f351c9e, 5, 'mov eax, 1'),
    (0x6f351ca3, 1, 'pop esi'),
    (0x6f351ca4, 3, 'ret 4'),
    (0x6f351ca7, 2, 'push 0'),
    (0x6f351ca9, 5, 'call 0x6f354fc0'),
    (0x6f351cae, 6, 'mov eax, dword ptr [esi + 0x3c0]'),
    (0x6f351cb4, 10, 'mov dword ptr [eax + 0x624], 1'),
    (0x6f351cbe, 10, 'mov dword ptr [eax + 0x61c], 1'),
    (0x6f351cc8, 6, 'mov ecx, dword ptr [esi + 0x3f4]'),
    (0x6f351cce, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f351cd0, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f351cd6, 6, 'mov ecx, dword ptr [esi + 0x3ec]'),
    (0x6f351cdc, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f351cde, 10, 'mov dword ptr [ecx + 0x90], 1'),
    (0x6f351ce8, 3, 'call dword ptr [eax + 0x68]'),
    (0x6f351ceb, 6, 'mov ecx, dword ptr [esi + 0x3f0]'),
    (0x6f351cf1, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f351cf3, 10, 'mov dword ptr [ecx + 0x90], 1'),
    (0x6f351cfd, 3, 'call dword ptr [eax + 0x68]'),
    (0x6f351d00, 6, 'mov ecx, dword ptr [esi + 0x3e4]'),
    (0x6f351d06, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f351d08, 10, 'mov dword ptr [ecx + 0x90], 1'),
    (0x6f351d12, 3, 'call dword ptr [eax + 0x68]'),
    (0x6f351d15, 6, 'mov eax, dword ptr [esi + 0x3ac]'),
    (0x6f351d1b, 2, 'test eax, eax'),
    (0x6f351d1d, 2, 'je 0x6f351d27'),
    (0x6f351d1f, 1, 'push eax'),
    (0x6f351d20, 2, 'mov ecx, esi'),
    (0x6f351d22, 5, 'call 0x6f356bf0'),
    (0x6f351d27, 6, 'mov eax, dword ptr [esi + 0x3a8]'),
    (0x6f351d2d, 2, 'test eax, eax'),
    (0x6f351d2f, 2, 'je 0x6f351d39'),
    (0x6f351d31, 1, 'push eax'),
    (0x6f351d32, 2, 'mov ecx, esi'),
    (0x6f351d34, 5, 'call 0x6f356900'),
    (0x6f351d39, 5, 'mov eax, 1'),
    (0x6f351d3e, 1, 'pop esi'),
    (0x6f351d3f, 3, 'ret 4'),
]
ARM1C70_VA = 0x6f351c70
ARM1C70_END = 0x6f351d42
ARM1C70_COUNT = 49

NATIVE_DTT_SEQ = [
    (0x6f1dfe70, 1, 'push ebp'),
    (0x6f1dfe71, 2, 'mov ebp, esp'),
    (0x6f1dfe73, 3, 'mov ecx, dword ptr [ebp + 8]'),
    (0x6f1dfe76, 5, 'call 0x6f1d03d0'),
    (0x6f1dfe7b, 2, 'test eax, eax'),
    (0x6f1dfe7d, 2, 'je 0x6f1dfed8'),
    (0x6f1dfe7f, 2, 'mov ecx, eax'),
    (0x6f1dfe81, 5, 'call 0x6f249300'),
    (0x6f1dfe86, 2, 'test eax, eax'),
    (0x6f1dfe88, 2, 'je 0x6f1dfed8'),
    (0x6f1dfe8a, 3, 'mov ecx, dword ptr [ebp + 0x18]'),
    (0x6f1dfe8d, 5, 'call 0x6f1fba20'),
    (0x6f1dfe92, 1, 'push ecx'),
    (0x6f1dfe93, 2, 'mov ecx, esp'),
    (0x6f1dfe95, 2, 'mov edx, eax'),
    (0x6f1dfe97, 3, 'mov eax, dword ptr [ebp + 0xc]'),
    (0x6f1dfe9a, 6, 'mov dword ptr [ecx], 0xffffffff'),
    (0x6f1dfea0, 3, 'mov ecx, dword ptr [ebp + 0x14]'),
    (0x6f1dfea3, 4, 'movss xmm2, dword ptr [eax]'),
    (0x6f1dfea7, 4, 'movss xmm0, dword ptr [ecx]'),
    (0x6f1dfeab, 3, 'mov ecx, dword ptr [ebp + 0x10]'),
    (0x6f1dfeae, 1, 'push ecx'),
    (0x6f1dfeaf, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f1dfeb4, 1, 'push edx'),
    (0x6f1dfeb5, 4, 'movss xmm1, dword ptr [ecx]'),
    (0x6f1dfeb9, 3, 'sub esp, 8'),
    (0x6f1dfebc, 2, 'xor edx, edx'),
    (0x6f1dfebe, 6, 'movss dword ptr [esp + 4], xmm1'),
    (0x6f1dfec4, 3, 'lea ecx, [edx + 1]'),
    (0x6f1dfec7, 5, 'movss dword ptr [esp], xmm2'),
    (0x6f1dfecc, 5, 'call 0x6f34f3a0'),
    (0x6f1dfed1, 2, 'mov ecx, eax'),
    (0x6f1dfed3, 5, 'call 0x6f357640'),
    (0x6f1dfed8, 1, 'pop ebp'),
    (0x6f1dfed9, 1, 'ret '),
]
NATIVE_DTT_VA = 0x6f1dfe70
NATIVE_DTT_END = 0x6f1dfeda
NATIVE_DTT_COUNT = 35

SLOT0_SEQ = [
    (0x6f0c2530, 1, 'push ebp'),
    (0x6f0c2531, 2, 'mov ebp, esp'),
    (0x6f0c2533, 3, 'sub esp, 0x18'),
    (0x6f0c2536, 1, 'push esi'),
    (0x6f0c2537, 3, 'mov esi, dword ptr [ebp + 8]'),
    (0x6f0c253a, 1, 'push edi'),
    (0x6f0c253b, 1, 'push esi'),
    (0x6f0c253c, 2, 'mov edi, ecx'),
    (0x6f0c253e, 5, 'call 0x6f0b99c0'),
    (0x6f0c2543, 5, 'movss xmm0, dword ptr [esi + 4]'),
    (0x6f0c2548, 8, 'addss xmm0, dword ptr [edi + 0x164]'),
    (0x6f0c2550, 8, 'movss dword ptr [edi + 0x154], xmm0'),
    (0x6f0c2558, 5, 'movss xmm0, dword ptr [esi + 0xc]'),
    (0x6f0c255d, 8, 'subss xmm0, dword ptr [edi + 0x16c]'),
    (0x6f0c2565, 8, 'movss dword ptr [edi + 0x15c], xmm0'),
    (0x6f0c256d, 8, 'movss xmm0, dword ptr [edi + 0x160]'),
    (0x6f0c2575, 4, 'addss xmm0, dword ptr [esi]'),
    (0x6f0c2579, 8, 'movss dword ptr [edi + 0x150], xmm0'),
    (0x6f0c2581, 5, 'movss xmm0, dword ptr [esi + 8]'),
    (0x6f0c2586, 8, 'subss xmm0, dword ptr [edi + 0x168]'),
    (0x6f0c258e, 8, 'movss dword ptr [edi + 0x158], xmm0'),
    (0x6f0c2596, 8, 'subss xmm0, dword ptr [edi + 0x150]'),
    (0x6f0c259e, 8, 'divss xmm0, dword ptr [edi + 0x130]'),
    (0x6f0c25a6, 5, 'call 0x6f7712e0'),
    (0x6f0c25ab, 1, 'push eax'),
    (0x6f0c25ac, 6, 'lea ecx, [edi + 0x184]'),
    (0x6f0c25b2, 6, 'mov dword ptr [edi + 0x124], eax'),
    (0x6f0c25b8, 5, 'call 0x6f0c2d00'),
    (0x6f0c25bd, 7, 'cmp dword ptr [edi + 0x170], 0'),
    (0x6f0c25c4, 8, 'movss xmm0, dword ptr [edi + 0x15c]'),
    (0x6f0c25cc, 8, 'subss xmm0, dword ptr [edi + 0x154]'),
    (0x6f0c25d4, 8, 'movss xmm2, dword ptr [edi + 0x164]'),
    (0x6f0c25dc, 5, 'movss dword ptr [ebp - 0x10], xmm2'),
    (0x6f0c25e1, 5, 'movss dword ptr [ebp - 0x14], xmm0'),
    (0x6f0c25e6, 8, 'movss xmm0, dword ptr [edi + 0x168]'),
    (0x6f0c25ee, 5, 'movss dword ptr [ebp - 4], xmm0'),
    (0x6f0c25f3, 2, 'jne 0x6f0c25fc'),
    (0x6f0c25f5, 2, 'xor esi, esi'),
    (0x6f0c25f7, 3, 'lea eax, [esi + 1]'),
    (0x6f0c25fa, 2, 'jmp 0x6f0c2606'),
    (0x6f0c25fc, 6, 'mov esi, dword ptr [edi + 0x124]'),
    (0x6f0c2602, 1, 'dec esi'),
    (0x6f0c2603, 3, 'or eax, 0xffffffff'),
    (0x6f0c2606, 3, 'mov dword ptr [ebp - 0xc], eax'),
    (0x6f0c2609, 6, 'cmp esi, dword ptr [edi + 0x124]'),
    (0x6f0c260f, 6, 'jae 0x6f0c274a'),
    (0x6f0c2615, 3, 'lea edx, [esi + esi*2]'),
    (0x6f0c2618, 3, 'shl edx, 2'),
    (0x6f0c261b, 3, 'lea eax, [eax + eax*2]'),
    (0x6f0c261e, 3, 'shl eax, 2'),
    (0x6f0c2621, 3, 'mov dword ptr [ebp - 8], edx'),
    (0x6f0c2624, 3, 'mov dword ptr [ebp - 0x18], eax'),
    (0x6f0c2627, 2, 'jmp 0x6f0c2630'),
    (0x6f0c2629, 7, 'lea esp, [esp]'),
    (0x6f0c2630, 6, 'mov eax, dword ptr [edi + 0x18c]'),
    (0x6f0c2636, 4, 'mov ecx, dword ptr [eax + edx + 8]'),
    (0x6f0c263a, 3, 'lea edx, [ecx + 8]'),
    (0x6f0c263d, 3, 'mov dword ptr [ebp + 8], edx'),
    (0x6f0c2640, 3, 'mov edx, dword ptr [ebp - 8]'),
    (0x6f0c2643, 5, 'movss dword ptr [eax + edx], xmm2'),
    (0x6f0c2648, 6, 'mov eax, dword ptr [edi + 0x18c]'),
    (0x6f0c264e, 6, 'movss dword ptr [eax + edx + 4], xmm0'),
    (0x6f0c2654, 2, 'push dword ptr [ecx]'),
    (0x6f0c2656, 3, 'add ecx, 8'),
    (0x6f0c2659, 2, 'push 2'),
    (0x6f0c265b, 1, 'push edi'),
    (0x6f0c265c, 5, 'call 0x6f0bf9a0'),
    (0x6f0c2661, 5, 'movss xmm0, dword ptr [ebp - 0x14]'),
    (0x6f0c2666, 1, 'push ecx'),
    (0x6f0c2667, 3, 'mov ecx, dword ptr [ebp + 8]'),
    (0x6f0c266a, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f0c266f, 5, 'call 0x6f0bd960'),
    (0x6f0c2674, 5, 'movss xmm0, dword ptr [ebp - 4]'),
    (0x6f0c2679, 7, 'xorps xmm0, xmmword ptr [0x6f95a590]'),
    (0x6f0c2680, 3, 'mov ecx, dword ptr [ebp + 8]'),
    (0x6f0c2683, 2, 'push 1'),
    (0x6f0c2685, 3, 'sub esp, 8'),
    (0x6f0c2688, 6, 'movss dword ptr [esp + 4], xmm0'),
    (0x6f0c268e, 5, 'movss xmm0, dword ptr [ebp - 0x10]'),
    (0x6f0c2693, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f0c2698, 2, 'push 0'),
    (0x6f0c269a, 1, 'push edi'),
    (0x6f0c269b, 2, 'push 0'),
    (0x6f0c269d, 5, 'call 0x6f0bd8a0'),
    (0x6f0c26a2, 6, 'push dword ptr [edi + 0x134]'),
    (0x6f0c26a8, 8, 'movss xmm0, dword ptr [edi + 0x130]'),
    (0x6f0c26b0, 1, 'push ecx'),
    (0x6f0c26b1, 3, 'mov ecx, dword ptr [ebp + 8]'),
    (0x6f0c26b4, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f0c26b9, 6, 'push dword ptr [edi + 0x12c]'),
    (0x6f0c26bf, 5, 'call 0x6f0c0b40'),
    (0x6f0c26c4, 6, 'push dword ptr [edi + 0x138]'),
    (0x6f0c26ca, 3, 'mov ecx, dword ptr [ebp + 8]'),
    (0x6f0c26cd, 5, 'call 0x6f0c1100'),
    (0x6f0c26d2, 6, 'push dword ptr [edi + 0x13c]'),
    (0x6f0c26d8, 3, 'mov ecx, dword ptr [ebp + 8]'),
    (0x6f0c26db, 5, 'call 0x6f0c0c20'),
    (0x6f0c26e0, 8, 'movss xmm0, dword ptr [edi + 0x144]'),
    (0x6f0c26e8, 6, 'lea ecx, [edi + 0x144]'),
    (0x6f0c26ee, 3, 'xorps xmm1, xmm1'),
    (0x6f0c26f1, 3, 'ucomiss xmm0, xmm1'),
    (0x6f0c26f4, 1, 'lahf '),
    (0x6f0c26f5, 3, 'test ah, 0x44'),
    (0x6f0c26f8, 2, 'jp 0x6f0c270b'),
    (0x6f0c26fa, 8, 'movss xmm0, dword ptr [edi + 0x148]'),
    (0x6f0c2702, 3, 'ucomiss xmm0, xmm1'),
    (0x6f0c2705, 1, 'lahf '),
    (0x6f0c2706, 3, 'test ah, 0x44'),
    (0x6f0c2709, 2, 'jnp 0x6f0c271b'),
    (0x6f0c270b, 1, 'push ecx'),
    (0x6f0c270c, 3, 'mov ecx, dword ptr [ebp + 8]'),
    (0x6f0c270f, 6, 'lea eax, [edi + 0x140]'),
    (0x6f0c2715, 1, 'push eax'),
    (0x6f0c2716, 5, 'call 0x6f0bffc0'),
    (0x6f0c271b, 8, 'movss xmm0, dword ptr [edi + 0x130]'),
    (0x6f0c2723, 5, 'addss xmm0, dword ptr [ebp - 4]'),
    (0x6f0c2728, 3, 'mov edx, dword ptr [ebp - 8]'),
    (0x6f0c272b, 3, 'add esi, dword ptr [ebp - 0xc]'),
    (0x6f0c272e, 3, 'add edx, dword ptr [ebp - 0x18]'),
    (0x6f0c2731, 5, 'movss xmm2, dword ptr [ebp - 0x10]'),
    (0x6f0c2736, 5, 'movss dword ptr [ebp - 4], xmm0'),
    (0x6f0c273b, 3, 'mov dword ptr [ebp - 8], edx'),
    (0x6f0c273e, 6, 'cmp esi, dword ptr [edi + 0x124]'),
    (0x6f0c2744, 6, 'jb 0x6f0c2630'),
    (0x6f0c274a, 1, 'pop edi'),
    (0x6f0c274b, 1, 'pop esi'),
    (0x6f0c274c, 2, 'mov esp, ebp'),
    (0x6f0c274e, 1, 'pop ebp'),
    (0x6f0c274f, 3, 'ret 4'),
]
SLOT0_VA = 0x6f0c2530
SLOT0_END = 0x6f0c2752
SLOT0_COUNT = 129

SLOT2_SEQ = [
    (0x6f0c1fc0, 1, 'push ebp'),
    (0x6f0c1fc1, 2, 'mov ebp, esp'),
    (0x6f0c1fc3, 1, 'push esi'),
    (0x6f0c1fc4, 2, 'mov esi, ecx'),
    (0x6f0c1fc6, 5, 'call 0x6f0c1e10'),
    (0x6f0c1fcb, 4, 'test byte ptr [ebp + 8], 1'),
    (0x6f0c1fcf, 2, 'je 0x6f0c1fe4'),
    (0x6f0c1fd1, 2, 'test esi, esi'),
    (0x6f0c1fd3, 2, 'je 0x6f0c1fe4'),
    (0x6f0c1fd5, 2, 'push 0'),
    (0x6f0c1fd7, 2, 'push -1'),
    (0x6f0c1fd9, 5, 'push 0x6f950b70'),
    (0x6f0c1fde, 1, 'push esi'),
    (0x6f0c1fdf, 5, 'call 0x6f1205ce'),
    (0x6f0c1fe4, 2, 'mov eax, esi'),
    (0x6f0c1fe6, 1, 'pop esi'),
    (0x6f0c1fe7, 1, 'pop ebp'),
    (0x6f0c1fe8, 3, 'ret 4'),
]
SLOT2_VA = 0x6f0c1fc0
SLOT2_END = 0x6f0c1feb
SLOT2_COUNT = 18

SLOT13_SEQ = [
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
SLOT13_VA = 0x6f0c2760
SLOT13_END = 0x6f0c28d6
SLOT13_COUNT = 110

CLEARMSG2_SEQ = [
    (0x6f0c2380, 1, 'push ebx'),
    (0x6f0c2381, 1, 'push edi'),
    (0x6f0c2382, 2, 'mov edi, ecx'),
    (0x6f0c2384, 6, 'mov ebx, dword ptr [edi + 0x178]'),
    (0x6f0c238a, 2, 'test ebx, ebx'),
    (0x6f0c238c, 2, 'je 0x6f0c23c1'),
    (0x6f0c238e, 1, 'push esi'),
    (0x6f0c238f, 2, 'xor esi, esi'),
    (0x6f0c2391, 6, 'mov eax, dword ptr [edi + 0x17c]'),
    (0x6f0c2397, 3, 'mov eax, dword ptr [esi + eax]'),
    (0x6f0c239a, 2, 'test eax, eax'),
    (0x6f0c239c, 2, 'je 0x6f0c23ad'),
    (0x6f0c239e, 2, 'push 0'),
    (0x6f0c23a0, 2, 'push -1'),
    (0x6f0c23a2, 5, 'push 0x6f950b70'),
    (0x6f0c23a7, 1, 'push eax'),
    (0x6f0c23a8, 5, 'call 0x6f1205ce'),
    (0x6f0c23ad, 6, 'mov eax, dword ptr [edi + 0x17c]'),
    (0x6f0c23b3, 7, 'mov dword ptr [esi + eax], 0'),
    (0x6f0c23ba, 3, 'add esi, 0x10'),
    (0x6f0c23bd, 1, 'dec ebx'),
    (0x6f0c23be, 2, 'jne 0x6f0c2391'),
    (0x6f0c23c0, 1, 'pop esi'),
    (0x6f0c23c1, 6, 'mov eax, dword ptr [edi + 0x17c]'),
    (0x6f0c23c7, 2, 'test eax, eax'),
    (0x6f0c23c9, 2, 'je 0x6f0c23da'),
    (0x6f0c23cb, 2, 'push 0'),
    (0x6f0c23cd, 2, 'push -2'),
    (0x6f0c23cf, 5, 'push 0x6fb7d888'),
    (0x6f0c23d4, 1, 'push eax'),
    (0x6f0c23d5, 5, 'call 0x6f1205ce'),
    (0x6f0c23da, 10, 'mov dword ptr [edi + 0x174], 0'),
    (0x6f0c23e4, 10, 'mov dword ptr [edi + 0x178], 0'),
    (0x6f0c23ee, 10, 'mov dword ptr [edi + 0x17c], 0'),
    (0x6f0c23f8, 1, 'pop edi'),
    (0x6f0c23f9, 1, 'pop ebx'),
    (0x6f0c23fa, 1, 'ret '),
]
CLEARMSG2_VA = 0x6f0c2380
CLEARMSG2_COUNT = 37

VT28 = {
0: 0x6f0c2530,
    1: 0x6f0bd240,
    2: 0x6f0c1fc0,
    3: 0x6f0bd920,
    4: 0x6f0bce10,
    5: 0x6f0b9fa0,
    6: 0x6f0bce40,
    7: 0x6f0bcdf0,
    8: 0x6f0b9740,
    9: 0x6f0b9650,
    10: 0x6f0ba1a0,
    11: 0x6f0b9b40,
    12: 0x6f0b9ad0,
    13: 0x6f0c2760,
    14: 0x6f0b9b50,
    15: 0x6f0b9950,
    16: 0x6f0b9a60,
    17: 0x6f0b9ae0,
    18: 0x6f0b9af0,
    19: 0x6f0b9b00,
    20: 0x6f0b9b10,
    21: 0x6f0b9b20,
    22: 0x6f0b9b30,
    23: 0x6f0b9a70,
    24: 0x6f0b9aa0,
    25: 0x6f0b96b0,
    26: 0x6f0ba100,
    27: 0x6f0c2070
}

SLOT_CENSUS = {
0x3e4: (1864905016, 1870678886, 35),
    0x3e8: (1865056897, 1870678898, 25),
    0x3ec: (1864119828, 1866985779, 37),
    0x3f0: (1865094574, 1870679061, 30),
    0x400: (1864095471, 1870910226, 43),
    0x41c: (1865722186, 1870650826, 16),
    0x424: (1865721758, 1870010482, 13),
    0x428: (1865721988, 1870010494, 11)
}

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
    raise SystemExit(f"VA {va:#x} not in section")


def rd(va, n):
    o = va2off(va)
    return data[o : o + n]


def cstr(va, n=96):
    return rd(va, n).split(b"\0")[0].decode("latin1")


tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
traw_off = next(r for nm, sv, vs, r, rs in secs if nm == ".text")
traw = data[traw_off:]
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


# ── E1 SMF ctor own-body ──
ins = disasm_func(CTOR_VA)
eq("E1 ctor 条数", len(ins), CTOR_COUNT)
seq_check(ins, CTOR_SEQ, "E1 ctor SEQ")
end = ins[-1][0] + ins[-1][1]
eq("E1 ctor extent 头", CTOR_VA, 0x6F0C1AC0)
eq("E1 ctor extent 尾", end, CTOR_END)
eq("E1 vt 写站 [esi]=0x6f95cf38", any(a == 0x6F0C1ACE and "mov dword ptr [esi], 0x6f95cf38" == t for a, sz, t in ins), True)
eq("E1 [+0x14c]=3.0f(0x40400000)", any("dword ptr [esi + 0x14c], 0x40400000" in t for _, _, t in ins), True)
eq("E1 [+0x13c]=1", any("dword ptr [esi + 0x13c], 1" in t for _, _, t in ins), True)
eq("E1 [+0x170]=1", any("dword ptr [esi + 0x170], 1" in t for _, _, t in ins), True)
e8, e9 = rel_callers(CTOR_VA)
eq("E1 caller E8 恰 4", len(e8), 4)
eq("E1 caller E8 站表", e8, [0x6F34AF58, 0x6F34B057, 0x6F34B163, 0x6F34B272])
eq("E1 caller E9", e9, [])

# ── E2 vt 28 槽 ──
for i in range(28):
    o = va2off(0x6F95CF38 + 4 * i)
    v = struct.unpack("<I", data[o : o + 4])[0]
    eq(f"E2 vt slot{i}", v, VT28[i])
eq("E2 slot27=0x6f0c2070", VT28[27], 0x6F0C2070)
eq("E2 slot13=0x6f0c2760", VT28[13], 0x6F0C2760)
eq("E2 slot0=0x6f0c2530", VT28[0], 0x6F0C2530)
eq("E2 slot2=0x6f0c1fc0", VT28[2], 0x6F0C1FC0)
eq("E2 pool tag 串", cstr(0x6f95cfa8), 'CSimpleMessageFrame.cpp')
eq("E2 fmt 非空", cstr(0x6f98d6f4), '%s|c%2.2x%2.2x%2.2x%2.2x%s: |r%s')
eq("E2 fmt 空", cstr(0x6f952d1c), '%s%s')

# ── E3 slot27 AddMessage ──
ins = disasm_func(SLOT27_VA)
eq("E3 slot27 条数", len(ins), SLOT27_COUNT)
seq_check(ins, SLOT27_SEQ, "E3 slot27 SEQ")
eq("E3 slot27 extent 尾", ins[-1][0] + ins[-1][1], SLOT27_END)
eq("E3 容器域 edi=[ecx+0x174]", any(a == 0x6F0C207B and "lea edi, [ecx + 0x174]" == t for a, sz, t in ins), True)
eq("E3 计数 esi=[ecx+0x178]", any("mov esi, dword ptr [ecx + 0x178]" == t for _, _, t in ins), True)
eq("E3 元素步 shl 4", any("shl esi, 4" in t for _, _, t in ins), True)
eq("E3 串池 0x6f120688 push 0x6f95cfa8", any(a == 0x6F0C20CD and "push 0x6f95cfa8" == t for a, sz, t in ins), True)
eq("E3 ret 0x10", any(t == "ret 0x10" for _, _, t in ins), True)

# ── E4 ClearMessages ──
ins = disasm_func(CLEARMSG_VA)
eq("E4 clearmsg 条数", len(ins), CLEARMSG_COUNT)
seq_check(ins, CLEARMSG_SEQ, "E4 clearmsg SEQ")
ins2 = disasm_func(CLEARMSG2_VA)
eq("E4 clearmsg2 条数", len(ins2), CLEARMSG2_COUNT)
seq_check(ins2, CLEARMSG2_SEQ, "E4 clearmsg2 SEQ")
eq("E4 三域清零 +0x174/+0x178/+0x17c",
   sum(1 for _, _, t in ins2 if t in ("mov dword ptr [edi + 0x174], 0", "mov dword ptr [edi + 0x178], 0", "mov dword ptr [edi + 0x17c], 0")),
   3)
e8c, e9c = rel_callers(CLEARMSG_VA)
eq("E4 clearmsg caller E8", sorted(e8c), sorted([0x6F356A70, 0x6F3574C0]))
eq("E4 clearmsg caller E9", e9c, [0x6F34E0F6])

# ── E5 信封 ──
ins = disasm_func(ENVELOPE_VA)
eq("E5 envelope 条数", len(ins), ENVELOPE_COUNT)
seq_check(ins, ENVELOPE_SEQ, "E5 envelope SEQ")
eq("E5 envelope extent 尾", ins[-1][0] + ins[-1][1], ENVELOPE_END)
eq("E5 [esi+0x3e8] vt+0x6c 站", any(a == 0x6F35776C and "call dword ptr [eax + 0x6c]" == t for a, sz, t in ins), True)
eq("E5 [esi+0x23c] 链 0x6f38d3c0", any(a == 0x6F357789 and "call 0x6f38d3c0" == t for a, sz, t in ins), True)
eq("E5 sprintf Ordinal_578 双站", sum(1 for _, _, t in ins if "call 0x6f1205d4" == t), 2)
eq("E5 color imm {0xcc,0xac,0x12,0xff}", sum(1 for _, _, t in ins if t in ("push 0xcc", "push 0xac", "push 0x12", "push 0xff")), 4)
eq("E5 fmt 指针 0x6f98d6f4/0x6f952d1c", any("push 0x6f98d6f4" == t for _, _, t in ins) and any("push 0x6f952d1c" == t for _, _, t in ins), True)
e8, e9 = rel_callers(ENVELOPE_VA)
eq("E5 envelope caller E8 恰 4", e8, [0x6F350035, 0x6F355F74, 0x6F357681, 0x6F392BBA])

# ── E6 native 链 ──
ins = disasm_func(WRAP640_VA)
eq("E6 wrap640 条数", len(ins), WRAP640_COUNT)
seq_check(ins, WRAP640_SEQ, "E6 wrap640 SEQ")
e8, e9 = rel_callers(WRAP640_VA)
eq("E6 wrap640 caller E8 三站∈native", e8, [0x6F1DFD83, 0x6F1DFE4D, 0x6F1DFED3])
ins = disasm_func(NATIVE_DTT_VA)
eq("E6 native DisplayTimedText 条数", len(ins), NATIVE_DTT_COUNT)
seq_check(ins, NATIVE_DTT_SEQ, "E6 native SEQ")
eq("E6 native 取器 0x6f34f3a0", any(a == 0x6F1DFECC and "call 0x6f34f3a0" == t for a, sz, t in ins), True)
eq("E6 native wrap 0x6f357640", any(a == 0x6F1DFED3 and "call 0x6f357640" == t for a, sz, t in ins), True)
# ClearTextMessages native 0x6f1db520 五条（机器读数为准）
ins = disasm_func(0x6F1DB520)
eq("E6 ClearTextMessages native 条数", len(ins), 5)
seq_check(ins, [(0x6F1DB520, 2, "xor edx, edx"), (0x6F1DB522, 3, "lea ecx, [edx + 1]"),
                (0x6F1DB525, 5, "call 0x6f34f3a0"), (0x6F1DB52A, 2, "mov ecx, eax"),
                (0x6F1DB52C, 5, "jmp 0x6f34e0f0")], "E6 CTM native SEQ")
# 跳板段 0x6f34e0f0（rel32 机器读数为准）
o = va2off(0x6F34E0F0)
eq("E6 跳板 mov ecx,[ecx+0x3e8]", rd(0x6F34E0F0, 6).hex(), "8b89e8030000")
eq("E6 跳板 jmp 0x6f0c2340", rd(0x6F34E0F6, 5).hex(), "e94542d7ff")

# ── E7 三包装体＋聊天体 ──
ins = disasm_func(WRAP4B0_VA)
eq("E7 wrap4b0 条数", len(ins), WRAP4B0_COUNT)
seq_check(ins, WRAP4B0_SEQ, "E7 wrap4b0 SEQ")
e8, e9 = rel_callers(WRAP4B0_VA)
eq("E7 wrap4b0 caller", e8, [0x6F358185])
ins = disasm_func(CHATBODY_VA)
eq("E7 chatbody 条数", len(ins), CHATBODY_COUNT)
seq_check(ins, CHATBODY_SEQ, "E7 chatbody SEQ")
eq("E7 chatbody 三门 {0x264/0x1ac/0x6f350ac0}",
   any("cmp dword ptr [esi + 0x264], 0" in t for _, _, t in ins)
   and any("cmp dword ptr [esi + 0x1ac], 0" in t for _, _, t in ins)
   and any(a == 0x6F358148 and "call 0x6f350ac0" == t for a, sz, t in ins), True)
eq("E7 float 10.0f(0x41200000)", any(a == 0x6F35816F and "mov dword ptr [esp], 0x41200000" == t for a, sz, t in ins), True)
eq("E7 颜色 0xfffed312", any(a == 0x6F358178 and "mov dword ptr [eax], 0xfffed312" == t for a, sz, t in ins), True)
ins = disasm_func(0x6F356A60)
eq("E7 wrap[0x3e4] 条数", len(ins), 21)
eq("E7 wrap[0x3e4] 清+Add 同构", any(a == 0x6F356A70 and "call 0x6f0c2340" == t for a, sz, t in ins)
   and any(a == 0x6F356A91 and "call dword ptr [eax + 0x6c]" == t for a, sz, t in ins), True)
e8, e9 = rel_callers(0x6F356A60)
eq("E7 wrap[0x3e4] caller E8 恰 6", e8, [0x6F35073E, 0x6F35075F, 0x6F358A46, 0x6F35A0F9, 0x6F38C5F4, 0x6F390CB9])

# ── E8 slot 普查计数＋臂＋asm2100 ──
def slot_count(slot):
    needle = struct.pack("<I", slot)
    n = 0
    off = 0
    while True:
        k = traw.find(needle, off)
        if k < 0 or k >= trsize - 4:
            break
        va = tva + k
        if k >= 2:
            modrm = traw[k - 1]
            op = traw[k - 2]
            if op in (0x8B, 0x89) and (modrm >> 6) == 2 and (modrm & 7) in (5, 6, 7):
                n += 1
        off = k + 1
    return n


for key, want in SLOT_CENSUS.items():
    slot = key if isinstance(key, int) else int(key, 16)
    first, last, cnt = want
    got = slot_count(slot)
    eq(f"E8 slot {key} 站数", got, cnt)
    if got:
        stations = []
        needle = struct.pack("<I", slot)
        off = 0
        while True:
            k = traw.find(needle, off)
            if k < 0 or k >= trsize - 4:
                break
            va = tva + k
            if k >= 2:
                modrm = traw[k - 1]
                op = traw[k - 2]
                if op in (0x8B, 0x89) and (modrm >> 6) == 2 and (modrm & 7) in (5, 6, 7):
                    stations.append(va - 2)
            off = k + 1
        eq(f"E8 slot {key} 首站", stations[0], first)
        eq(f"E8 slot {key} 尾站", stations[-1], last)

ins = disasm_func(ARM1C70_VA)
eq("E8 vt[3] 臂条数", len(ins), ARM1C70_COUNT)
seq_check(ins, ARM1C70_SEQ, "E8 arm SEQ")
eq("E8 [+0xac] alpha 门", any(a == 0x6F351C79 and "cmp byte ptr [eax + 0xac], 0xff" == t for a, sz, t in ins), True)
eq("E8 双隐站 vt+0xd0×2", sum(1 for _, _, t in ins if "call dword ptr [eax + 0xd0]" == t), 2)
ins = disasm_func(ASM2100_VA)
eq("E8 asm2100 条数", len(ins), ASM2100_COUNT)
seq_check(ins, ASM2100_SEQ, "E8 asm SEQ")
e8, e9 = rel_callers(ASM2100_VA)
eq("E8 asm2100 caller 恰 1∈slot13", e8, [0x6F0C27B2])

print(f"PASS {PASS} FAIL {FAIL}")

# ── 摘要 ──
lines = [
    "E-0328 R565 BATTLE-CINEWIRE-EV4 死窗接替窗（R562 沿留⑤三帧族内容写方域·前身续棒三稿收编）探针摘要",
    "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "E1 CSimpleMessageFrame ctor own-body 全转录＝0x6f0c1ac0 [0x6f0c1ac0,0x6f0c1bf3) 307B/39 ret 4"
    "（基类 0x6f0b8c00 [..,0x6f0b8dbe) 446B·vt 写站 [esi]=0x6f95cf38 @0x6f0c1ace）＝零初始化域"
    " {+0x140,+0x144,+0x148}＋{+0x150..+0x190 除 +0x170}＋{+0x124..+0x138} 六 dword＝[+0x13c]=1＋"
    "[+0x14c]=3.0f(0x40400000)＋[+0x170]=1＝caller E8 恰 4 {0x6f34af58,0x6f34b057,0x6f34b163,0x6f34b272} E9=0",
    "E2 vt 0x6f95cf38＝28 槽（slot28 起＝名串区 'CSimpleMessageFrame.cpp'@0x6f95cfa8＋0.5f qword"
    " 0x6f95cfc0＋0.05f＋'CaBkdrpGenerator.cpp'）＝SMF 域自槽 {slot0 0x6f0c2530 排版渲染体 510B/118/"
    "slot2 0x6f0c1fc0 析构 43B/18（0x6f1205ce 串释放）/slot13 0x6f0c2760 消息退场体 374B/110"
    "（vt-only E8/E9=0·0x6f0c2c90 清容器 109B＋0x6f0c2100 装配 252B/72 ret 0x10 caller 恰 1）/"
    "slot27 0x6f0c2070 AddMessage}",
    "E3 slot27 AddMessage own-body 27 条 ret 0x10＝容器域 {[+0x174] 容量,[+0x178] 计数,[+0x17c] 数组基}"
    "（0x6f0c2270 容量步 41B＋0x6f0c28e0 resize 159B＋对齐补齐）＝元素步 0x10＝消息项布局"
    " {+0 串池句柄,+4 color,+8 float,+0xc dword}（0x6f120688 入池·池 tag='CSimpleMessageFrame.cpp'"
    " @0x6f95cfa8）＝caller E8=0（vt-only·slot27 经 [eax+0x6c] 间接三站）",
    "E4 ClearMessages 0x6f0c2340 两段（段1 [..,0x6f0c2373) 0x33B [esi+0x124] 计数环 0x6f0c2450 61B"
    " 逐项＋jmp 0x6f0c2380 断隔；段2 [0x6f0c2380,0x6f0c23fb) 0x7B/37 条＝[esi+0x178]/[esi+0x17c]"
    " 数组 0x6f1205ce 释放环＋三域清零 {+0x174,+0x178,+0x17c}）＝caller E8 {0x6f356a70∈0x6f356a60"
    " [0x3e4] 包装,0x6f3574c0∈0x6f3574b0 [0x3f0] 包装}＋E9 {0x6f34e0f6 跳板}",
    "E5 写方信封 0x6f357690 [..,0x6f35779e) 278B/95 条 ret 0x18（cookie 0x6fb6a774）＝CGameUI::"
    "DisplayTimedText＝串空门两支 sprintf（Ordinal_578 0x6f1205d4 双站·非空 fmt"
    " '%s|c%2.2x%2.2x%2.2x%2.2x%s: |r%s'@0x6f98d6f4·空 '%s%s'@0x6f952d1c·color 0x6f95be10|cmove"
    " 0x6f950d90·imm {0xcc,0xac,0x12,0xff} 着色形）＝[ebp+0x18]≠0 门→[esi+0x3e8] vt+0x6c 站"
    " 0x6f35776c＝AddMessage 参 {格式化串,[ebp+0x10] float,[ebp+0x1c] byref,0}＋[esi+0x23c]→"
    "[eax+0x10]→0x6f38d3c0(1,buf) 52B＝caller E8 恰 4 {0x6f350035∈0x6f34fe80 484B,0x6f355f74∈"
    "0x6f355ef0 142B,0x6f357681∈0x6f357640,0x6f392bba∈0x6f392990 SEH 形}",
    "E6 native 写方链＝DisplayTimedTextToPlayer 0x6f1dfe70 [..,0x6f1dfeda) 106B/35（既档 join）＝"
    "玩家门 0x6f249300＋0x6f1fba20→0x6f34f3a0 取器（ecx=1）站 0x6f1dfecc→0x6f357640 包装 72B/20"
    " ret 0x14（caller E8 三站全∈native {0x6f1dfd83,0x6f1dfe4d,0x6f1dfed3}·0x6f357580 坐标预处理"
    " 183B/47 读 [esi+0x3e4]/[esi+0x3e8]）＝**ClearTextMessages native 0x6f1db520 五条** {xor edx,edx/"
    "lea ecx,[edx+1]/call 0x6f34f3a0/mov ecx,eax/jmp 0x6f34e0f0}＝跳板 0x6f34e0f0 {mov ecx,"
    "[ecx+0x3e8]; jmp 0x6f0c2340}＝**产品注记『[CGameUI+0x3e8]->0x6f0c2340』机器坐实（state.rs:616 join）**",
    "E7 三包装体＋聊天体＝0x6f356a60 [..,0x6f356a96) 57B/21 ret 0xc＝[esi+0x3e4] 包装（Clear 0x6f0c2340"
    " 站 0x6f356a70＋[eax+0x6c] 站 0x6f356a91·caller E8 恰 6 {0x6f35073e,0x6f35075f,0x6f358a46,"
    "0x6f35a0f9,0x6f38c5f4,0x6f390cb9}）／0x6f3574b0 [..,0x6f3574e6) 57B/21 ret 0xc＝[esi+0x3f0] 包装"
    "（同构·caller E8=0x6f358185）／0x6f358120 [..,0x6f3581a5) 133B ret 4＝对局聊天消息体（三门"
    " {[esi+0x264]==0/[esi+0x1ac]≠0/0x6f350ac0()==0}→0x6f3bec10(arg1,buf,0x100)→0x6f3574b0"
    " (buf,10.0f=0x41200000,颜色 0xfffed312)→0x6f98c97c+0x6f33bc20 尾调）＝**四帧写方分工："
    " [0x3e8]=信封追加式/[0x3f0]=聊天替换式/[0x3e4]=局域包装替换式/[0x3ec]=沿留**",
    "E8 slot 普查（op@k-2 modrm@k-1 修正后）＝{0x3e4:35,0x3e8:25,0x3ec:37,0x3f0:30,0x400:43,"
    "0x41c:16,0x424:13,0x428:11}＝ctor 建帧后初始化读站族＋ShowInterface 域站＋外域（0x6f2b 区"
    " 0x6f2be8xx 四槽写站族＝重建迁移链沿留）＝vt[3] 分派体臂 0x6f351c70 [..,0x6f351d42) 210B/49"
    "＝[esi+0x41c] CFrame [+0xac]<0xff 门→[esi+0x3f4] vt+0xd0＋[esi+0x41c] vt+0xd0 双隐 ret 1＝"
    "**[+0xac] alpha 字节读站第二消费站（R558 写面读侧 join）**＝asm2100 caller 恰 1∈slot13 对合",
    "E9 勘正候选＝R560『CGameUI.cpp@0x194 断言锚三连』＝SMF 实例实为四连（ctor E8=4·第四实例 [esi+0x3e8]"
    " 存槽站 0x6f34b16c·建帧窗 0x6f34b12f 区漏钉）＝四实例 {[0x3e4]@0x6f34af61/[0x3f0]@0x6f34b060/"
    "[0x3e8]@0x6f34b16c/[0x3ec]@0x6f34b27b}＝R558 journal 三帧组（0x3ec/0x3f0/0x3e4 vt+0x68 显隐）"
    "不含 [0x3e8]＝消息帧不参与 ShowInterface 显隐＝实例域定谳（历史节原文不回改）",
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
