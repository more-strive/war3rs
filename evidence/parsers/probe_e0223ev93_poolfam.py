#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0223 增补（RENDER-EV-93）零桥探针：第 92 轮沿留①②③⑤⑥⑦⑧ 池家族面收口（断言式，双跑同哈希）。

沿留（e0223.md 第 92 轮增补节「适用范围与沿留移交（第 93 轮起）」①②③⑤⑥⑦⑧）：
  ①FUN_6f0d75e0/FUN_6f0d06b0 体级 ②FUN_6f04d1f0 cookie 形参语义 ③FUN_6f0cdbb0 体级
  ⑤FUN_6f0ceb50 慢路＋callers ⑥[0x6fb66568] 链成员语义 ⑦cf420 caller＋六 callee＋9441e0 域序
  ⑧虚调 ECX 双语境定性。

通道（零桥 capstone＋PE 直读；REA ev48-a..d 四 job 为旁证在库 raw）：
  A. 八体 asm 级站钉（函数界＝ev48 procedure_info length＋asm 末站 RET 推算）：
     FUN_6f0d75e0 [..,0x6f0d7671) 0x91／FUN_6f0d06b0 [..,0x6f0d06f3) 0x43／FUN_6f04d1f0 [..,0x6f04d205) 0x15／
     FUN_6f0ceda0 [..,0x6f0cee02) 0x62／FUN_6f0cfa80 [..,0x6f0cfaa0) 0x20／FUN_6f0cdbb0 [..,0x6f0cdc2c) 0x7C／
     FUN_6f0ceb50 [..,0x6f0cebcd) 0x7D／FUN_6f0cf420 [..,0x6f0cf4e9) 0xC9。站值以本探针 capstone 直读为准。
  B. E8/E9 站普查（整 .text 字节窗精确目标法＋回扫甄别）：d75e0 恰 3＝{6f0d56d2,6f0d5914,6f0dec03}
     （=ev48-b REA callers 1:1）；d06b0 恰 6＝{cdb53,cdfa3,d4913,56ef,56f7,5889}（5 容器 6 站，d56c0 双站）；
     cf420 恰 1∈6f175df0；ce750 恰 1∈cf420；6f175df0 恰 1∈6f174d50；e0b70 恰 1∈d75e0；
     d86c0 恰 1∈d5910；d72d0 恰 1∈da310；d8740 恰 4＝{ce100,ce420,ce78a,d86dc}；d5d80 恰 0（eh 元素 dtor
     ＝函数指针面）；d1f0/d0f0 引擎面（n≥2400/≥2000＋cfa80 站 0x6f0cfa92 在集）。
  B2. ④ 表归属双通道：dword 普查（初始化节，.text/.bss/.idata 除外）＝0x6f0ce2c0/0x6f0d02b0 恰 0
     （通道二＝ev48-b REA xrefs []）；池域全局 dword 面恰 0（bss 零初始化）＋0x6fb66564/0x6fb665ac
     .data 自锚初值（dword census 命中自身地址＝链锚自指初始化）。
  B3. imm 普查（MOV r32,imm32 B8..BF 字节窗＋回扫甄别）：0x6fbba1d0 恰 12 站（具名池管理器全局；
     cfa80 站 0x6f0cfa92＋da310 站 0x6f0da323＋slot6 站 0x6f0cfacf∈FUN_6f0cfac0〔ev48-d resolve〕）；
     0x6fb66560 恰 2＝{0x6f0cf472∈cf420〔92 轮 D 通道 join〕, 0x6f944280∈6f9441e0}；
     0x6fbbd360 恰 5＝{0x6f003220, 0x6f0d7616∈d75e0, 0x6f0d95f0, 0x6f0d968c, 0x6f94453e}。
  C. ⑧ 虚调语境：5a0 虚调段站序（ev46-b 在库 raw 复验＋本探针直读）＝0x6f0ce643 `mov ecx,[ebx+eax+8]`
     ＋0x6f0ce64d push ecx＋0x6f0ce64e mov ecx,esi＋0x6f0ce650 call [eax]；cfa80 0x6f0cfa83
     `mov ecx,[ebp+8]` 重载＝「ECX=ESI=P+8 穿线直传」措辞收口（92 轮 ⑤ 句勘正成立：
     6f0d56c0 语境 this＝栈参＝[bucket_entry+8]，cfa80 体同参双用〔d1f0 块参语义锚〕）。
  D. tag/TD/源串字节直读：TD 0x6fb7de70（TSExplicitList<BATCHEDRENDERFONTDESC,…>）／0x6fb7dfb0（KERNNODE）／
     0x6fb7dfc8（STRINGVIEWMATRICES）／0x6fb7df54（C3Vector@NTempest）／0x6fb7dfec（CImVector）／
     0x6fb7e010（C2Vector）／0x6fb7e03c（PAUIGXUTEXTLINE）／0x6fb7de50（PAUTEXTLINETEXTURE）／
     0x6fb7dde4（AUIGXUTEXTLINE）＋源串 "CDataAllocator.cpp"@0x6f952d74／"GxuFontUtil.cpp"@0x6f95d6c4。
  E. 伪码载体体 imm 在场断言（ev48-a batch_decompile 伪码→字节 imm 直读）：
     d57a0〔SEH handler 0x6f8b6ef5＋eh 迭代器 args {0x20,8,0x6f0d5d80}＋cookie 0x6fb6a774〕；
     ce750〔handler 0x6f8b6ca3＋TD {0x6fb7de50,0x6fb7dde4}〕；d5910〔"GxuFontUtil.cpp"@0x6f95d6c4＋0x601＋
     TD 0x6fb7e03c〕；d72d0〔TD 0x6fb7dfc8〕；d0f0〔"CDataAllocator.cpp"@0x6f952d74＋0x7f〕；
     7c17b0〔call {0x6f7c10c0,0x6f7c1940}〕；d86c0〔"delete"@0x6f950b70＋0xffffffff＋TD 0x6fb7de50〕；
     175df0〔DAT_6fbe3b74 带＋call 0x6f04f1a0〕。
  F. ⑥ 池链锚面：0x6fb66560{+0}/0x6fb66564{+4}/0x6fb66568{+8} 初值直读（64 自锚 0x6fb66564；
     60/68 零；68 写站＝S′ init 0x6f0030ec 在库 join）＝push 走 64〔ceda0 0x6f0cedfa〕、
     pop/flush 走 68〔ceb50 0x6f0ceb51/5a0 0x6f0ce5d0＝[EAX+8] 寄存器基形〕＝同链双头锚复用链定谳。

输入：冻结 Game.dll（sha256 e04d1716…0c3a 基准）。只读不写盘（除 --write 摘要）。
用法：python -I probe_e0223ev93_poolfam.py <Game.dll> [--write|--check]
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e0223ev93-poolfam.txt")

EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

BODIES = {
    0x6F0D75E0: (0x6F0D7671, "FUN_6f0d75e0"),
    0x6F0D06B0: (0x6F0D06F3, "FUN_6f0d06b0"),
    0x6F04D1F0: (0x6F04D205, "FUN_6f04d1f0"),
    0x6F0CEDA0: (0x6F0CEE02, "FUN_6f0ceda0"),
    0x6F0CFA80: (0x6F0CFAA0, "FUN_6f0cfa80"),
    0x6F0CDBB0: (0x6F0CDC2C, "FUN_6f0cdbb0"),
    0x6F0CEB50: (0x6F0CEBCD, "FUN_6f0ceb50"),
    0x6F0CF420: (0x6F0CF4E9, "FUN_6f0cf420"),
    0x6F0D57A0: (0x6F0D5901, "FUN_6f0d57a0"),
    0x6F0CE750: (0x6F0CE7FD, "FUN_6f0ce750"),
    0x6F0D5910: (0x6F0D5A13, "FUN_6f0d5910"),
    0x6F0D72D0: (0x6F0D7391, "FUN_6f0d72d0"),
    0x6F04D0F0: (0x6F04D141, "FUN_6f04d0f0"),
    0x6F0E0B70: (0x6F0E0BE9, "FUN_6f0e0b70"),
    0x6F0D86C0: (0x6F0D873F, "FUN_6f0d86c0"),
    0x6F7C17B0: (0x6F7C1823, "FUN_6f7c17b0"),
    0x6F175DF0: (0x6F175E1A, "FUN_6f175df0"),
}

D1F0_PINS = {
    0x6F04D1F3: ["mov edx, dword ptr [ebp + 8]", "mov edx, dword ptr [ebp + 0x8]"],
    0x6F04D1F6: ["mov eax, dword ptr [ecx + 0x10]"],
    0x6F04D1F9: ["mov dword ptr [edx], eax"],
    0x6F04D1FB: ["dec dword ptr [ecx + 8]", "dec dword ptr [ecx + 0x8]"],
    0x6F04D1FE: ["mov dword ptr [ecx + 0x10], edx"],
    0x6F04D202: ["ret 0xc", "ret 0xC"],
}

CFA80_PINS = {
    0x6F0CFA83: ["mov ecx, dword ptr [ebp + 8]", "mov ecx, dword ptr [ebp + 0x8]"],
    0x6F0CFA86: ["call 0x6f0d56c0"],
    0x6F0CFA8B: ["push 0", "push 0x0"],
    0x6F0CFA92: ["mov ecx, 0x6fbba1d0"],
    0x6F0CFA97: ["call 0x6f04d1f0"],
    0x6F0CFA9D: ["ret 4", "ret 0x4"],
}

CDBB0_PINS = {
    0x6F0CDBB3: ["push ecx"],
    0x6F0CDBC5: ["mov esi, dword ptr [eax + 8]", "mov esi, dword ptr [eax + 0x8]"],
    0x6F0CDBCC: ["call 0x6f0d0620"],
    0x6F0CDBD4: ["mov esi, dword ptr [eax]"],
    0x6F0CDBDA: ["mov edx, dword ptr [eax + 4]", "mov edx, dword ptr [eax + 0x4]"],
    0x6F0CDBE1: ["not edx"],
    0x6F0CDBEC: ["mov dword ptr [edx], esi"],
    0x6F0CDBF3: ["mov dword ptr [edx + 4], ecx", "mov dword ptr [edx + 0x4], ecx"],
    0x6F0CDC1B: ["push 0xfffffffe", "push -2", "push -0x2"],
    0x6F0CDC1D: ["push 0x6fb7de70"],
    0x6F0CDC23: ["call 0x6f1205ce"],
    0x6F0CDC2B: ["ret"],
}

CEB50_PINS = {
    0x6F0CEB51: ["mov esi, dword ptr [0x6fb66568]"],
    0x6F0CEB59: ["jle 0x6f0ceb8e"],
    0x6F0CEB8E: ["push edi"],
    0x6F0CEB93: ["push 0x6fb7de30"],
    0x6F0CEB9A: ["call 0x6f120628"],
    0x6F0CEBA5: ["lea ecx, [edi + 8]", "lea ecx, [edi + 0x8]"],
    0x6F0CEBB5: ["call 0x6f0cd8e0"],
    0x6F0CEBBA: ["mov dword ptr [edi + 8], 0x6f95d4f4", "mov dword ptr [edi + 0x8], 0x6f95d4f4"],
    0x6F0CEBCB: ["pop esi"],
    0x6F0CEBCC: ["ret"],
}

CEDA0_PINS = {
    0x6F0CEDAD: ["lea ecx, [esi + 8]", "lea ecx, [esi + 0x8]"],
    0x6F0CEDB0: ["call 0x6f0cf9f0"],
    0x6F0CEDE4: ["mov ecx, dword ptr [0x6fb66564]"],
    0x6F0CEDF2: ["mov eax, 1", "mov eax, 0x1"],
    0x6F0CEDF7: ["mov dword ptr [ecx + 4], esi", "mov dword ptr [ecx + 0x4], esi"],
    0x6F0CEDFA: ["mov dword ptr [0x6fb66564], esi"],
    0x6F0CEE01: ["ret"],
}

D75E0_PINS = {
    0x6F0D75E0: ["mov eax, dword ptr [0x6fbbd384]"],
    0x6F0D75E5: ["cmp eax, -1", "cmp eax, 0xffffffff"],
    0x6F0D75F4: ["mov eax, dword ptr [0x6fbbd37c]"],
    0x6F0D7604: ["cmp dword ptr [esi], ecx"],
    0x6F0D7616: ["mov ecx, 0x6fbbd360"],
    0x6F0D761B: ["call 0x6f0e0b70"],
    0x6F0D7620: ["mov edx, dword ptr [0x6fb665a8]"],
    0x6F0D7657: ["mov ecx, dword ptr [0x6fb665ac]"],
    0x6F0D7669: ["mov dword ptr [0x6fb665ac], edx"],
    0x6F0D7670: ["ret"],
}

D06B0_PINS = {
    0x6F0D06B2: ["mov edi, ecx"],
    0x6F0D06B4: ["mov edx, dword ptr [edi + 8]", "mov edx, dword ptr [edi + 0x8]"],
    0x6F0D06BB: ["mov eax, dword ptr [edi]"],
    0x6F0D06BD: ["add eax, edx"],
    0x6F0D06CC: ["not edx"],
    0x6F0D06EE: ["jmp 0x6f0d06b4"],
    0x6F0D06F2: ["ret"],
}

CF420_PINS = {
    0x6F0CF420: ["call 0x6f0da310"],
    0x6F0CF426: ["mov esi, dword ptr [0x6fb665a0]"],
    0x6F0CF432: ["call 0x6f0d5910"],
    0x6F0CF43B: ["push 0x6fb7de00"],
    0x6F0CF441: ["call 0x6f1205ce"],
    0x6F0CF450: ["mov esi, dword ptr [0x6fb6655c]"],
    0x6F0CF45C: ["call 0x6f0d57a0"],
    0x6F0CF465: ["push 0x6fb7de18"],
    0x6F0CF472: ["mov ecx, 0x6fb66560"],
    0x6F0CF477: ["call 0x6f0ce5a0"],
    0x6F0CF480: ["mov esi, dword ptr [0x6fb66594]"],
    0x6F0CF48C: ["call 0x6f0d5910"],
    0x6F0CF4A2: ["mov esi, dword ptr [0x6fb6657c]"],
    0x6F0CF4AE: ["call 0x6f0d5b80"],
    0x6F0CF4B7: ["push 0x6fb7ddc4"],
    0x6F0CF4C4: ["mov ecx, 0x6fb66580"],
    0x6F0CF4C9: ["call 0x6f0ce750"],
    0x6F0CF4CE: ["mov ecx, dword ptr [0x6fbba214]"],
    0x6F0CF4D9: ["call 0x6f7c17b0"],
    0x6F0CF4DE: ["mov dword ptr [0x6fbba214], 0", "mov dword ptr [0x6fbba214], 0x0"],
    0x6F0CF4E8: ["ret"],
}

# C 通道：5a0 虚调段站（ev46-b 在库 asm 复验＋本探针直读）
VIRT_PINS = {
    0x6F0CE643: ["mov ecx, dword ptr [ebx + eax + 8]", "mov ecx, dword ptr [ebx + eax*1 + 8]",
                 "mov ecx, dword ptr [ebx + eax*1 + 0x8]", "mov ecx, dword ptr [ebx + eax + 0x8]"],
    0x6F0CE64B: ["mov eax, dword ptr [esi]"],
    0x6F0CE64D: ["push ecx"],
    0x6F0CE64E: ["mov ecx, esi"],
    0x6F0CE650: ["call dword ptr [eax]"],
    0x6F0CE660: ["mov dword ptr [esi], 0x6f95d4e0"],
    0x6F0CE66E: ["call 0x6f0cf9f0"],
    0x6F0CE676: ["call 0x6f0cdbb0"],
}

# B 通道期望：目标 →（恰 N 站, 站集）
CALL_EXPECT = {
    0x6F0D75E0: (3, {0x6F0D56D2, 0x6F0D5914, 0x6F0DEC03}),
    0x6F0D06B0: (6, {0x6F0CDB53, 0x6F0CDFA3, 0x6F0D4913, 0x6F0D56EF, 0x6F0D56F7, 0x6F0D5889}),
    0x6F0CF420: (1, {0x6F175E15}),
    0x6F0CE750: (1, {0x6F0CF4C9}),
    0x6F175DF0: (1, {0x6F174D68}),
    0x6F0E0B70: (1, {0x6F0D761B}),
    0x6F0D86C0: (1, {0x6F0D591C}),
    0x6F0D72D0: (1, {0x6F0DA315}),
    0x6F0D8740: (4, {0x6F0CE100, 0x6F0CE420, 0x6F0CE78A, 0x6F0D86DC}),
    0x6F0D5D80: (0, set()),
    0x6F0D57A0: (6, {0x6F0CE2F6, 0x6F0CE54D, 0x6F0CE94D, 0x6F0CECA5, 0x6F0CEE1C, 0x6F0CF45C}),
    0x6F0D5B80: (4, {0x6F0CE4A6, 0x6F0CE80D, 0x6F0CF4AE, 0x6F0D875C}),
    0x6F0D5910: (5, {0x6F0CE326, 0x6F0CE57D, 0x6F0CF432, 0x6F0CF48C, 0x6F0D8461}),
}

# B3 通道期望：imm →（恰 N 站, 站集）
IMM_EXPECT = {
    0x6FBBA1D0: (12, {0x6F003064, 0x6F003144, 0x6F003244, 0x6F0032A4, 0x6F0CFA92, 0x6F0CFACF,
                      0x6F0D7469, 0x6F0DA323, 0x6F944160, 0x6F944310, 0x6F9445C0, 0x6F944690}),
    0x6FB66560: (2, {0x6F0CF472, 0x6F944280}),
    0x6FBBD360: (5, {0x6F003220, 0x6F0D7616, 0x6F0D95F0, 0x6F0D968C, 0x6F94453E}),
}

TD_STRINGS = {
    0x6FB7DE70: ".?AV?$TSExplicitList@UBATCHEDRENDERFONTDESC@@$0?CCCCCCCD@@@",
    0x6FB7DFB0: ".?AUKERNNODE@@",
    0x6FB7DFC8: ".?AUSTRINGVIEWMATRICES@@",
    0x6FB7DF54: ".?AVC3Vector@NTempest@@",
    0x6FB7DFEC: ".?AVCImVector@NTempest@@",
    0x6FB7E010: ".?AVC2Vector@NTempest@@",
    0x6FB7E03C: ".PAUIGXUTEXTLINE@@",
    0x6FB7DE50: ".PAUTEXTLINETEXTURE@@",
    0x6FB7DDE4: ".?AUIGXUTEXTLINE@@",
    0x6FB7DDA0: ".?AUBATCHEDRENDERFONTDESC@@",
    0x6FB7DE30: ".?AUCGxStringBatch@@",
    0x6FB7DE00: ".?AUCGxString@@",
    0x6FB7DE18: ".?AUCGxFont@@",
    0x6FB7DDC4: ".?AUTEXTLINETEXTURE@@",
    0x6F952D74: "CDataAllocator.cpp",
    0x6F95D6C4: "GxuFontUtil.cpp",
    0x6F950B70: "delete",
}

# E 通道：伪码载体体断言（ev48-a batch_decompile 伪码→字节三形核）
#   needle＝绝对 imm32/disp32 字节在场；call＝解码渲染 call 目标；push＝渲染 push 值（imm8/imm32 双形）
BODY_NEEDLES = {
    0x6F0D57A0: [0x6F8B6EF5, 0x6F0D5D80, 0x6FB6A774],
    0x6F0CE750: [0x6F8B6CA3, 0x6FB7DE50, 0x6FB7DDE4],
    0x6F0D5910: [0x6F95D6C4, 0x6FB7E03C],
    0x6F0D72D0: [0x6FB7DFC8],
    0x6F04D0F0: [0x6F952D74],
    0x6F0D86C0: [0x6F950B70, 0x6FB7DE50],
    0x6F175DF0: [0x6FBE3B74],
}
BODY_CALLS = {
    0x6F0D57A0: [0x6F0D06B0],
    0x6F0D5910: [0x6F0D75E0, 0x6F0D86C0],
    0x6F7C17B0: [0x6F7C10C0, 0x6F7C1940],
    0x6F0D86C0: [0x6F0D8740],
    0x6F175DF0: [0x6F04F1A0],
}
# call-or-jmp（尾跳）共通检查目标
BODY_FLOW = {
    0x6F175DF0: [0x6F0CF420],
}
BODY_PUSHES = {
    0x6F0D5910: [0x601],
}
# 附加站钉（伪码→asm 对拍）
EXTRA_PINS = {
    0x6F04D0F0: {
        0x6F04D103: ["mov edi, 0x7f"],
        0x6F04D108: ["mov ebx, 0x6f952d74"],
        0x6F04D10D: ["cmovne edi, dword ptr [ebp + 0xc]", "cmovne edi, dword ptr [ebp + 0xC]"],
        0x6F04D111: ["cmovne ebx, eax"],
        0x6F04D121: ["call 0x6f1205ce"],
        0x6F04D13E: ["ret 0xc", "ret 0xC"],
    },
    0x6F175DF0: {
        0x6F175DF3: ["mov ecx, dword ptr [esi + 0x6fbe3b74]"],
        0x6F175DFD: ["call 0x6f04f1a0"],
        0x6F175E0F: ["cmp esi, 8", "cmp esi, 0x8"],
        0x6F175E15: ["jmp 0x6f0cf420"],
    },
}

R32_INIT = {
    0x6FB66560: 0x0,
    0x6FB66564: 0x6FB66564,
    0x6FB66568: 0x0,
    0x6FB665A8: 0x18,
    0x6FB665AC: 0x6FB665AC,
}

BSS_UNREADABLE = (0x6FBBD360, 0x6FBBD37C, 0x6FBBD384, 0x6FBBA1D0, 0x6FBE3B74, 0x6FBE3B78)


def parse_sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
        nm = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, rawn = struct.unpack_from("<IIII", s, 8)
        out.append({"name": nm, "va": base + va, "vsize": vsize,
                    "raw": rawn, "rsize": rsize})
    return out


def norm(s):
    return re.sub(r"\s+", "", s).lower()


def main():
    path = sys.argv[1]
    data = open(path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == EXPECT_SHA, "digest mismatch: %s" % sha

    lines = []
    fails = []

    def check(label, cond, detail=""):
        lines.append("%s %s %s" % ("[PASS]" if cond else "[FAIL]", label, detail))
        if not cond:
            fails.append(label)

    sec_meta = parse_sections(data)
    text = next(s for s in sec_meta if s["name"] == ".text")
    code = data[text["raw"]: text["raw"] + text["rsize"]]
    base_va = text["va"]

    def va2foff(va):
        for s in sec_meta:
            if s["va"] <= va < s["va"] + s["vsize"]:
                fo = s["raw"] + (va - s["va"])
                if fo < s["raw"] + s["rsize"]:
                    return fo
        return None

    def r32(va):
        fo = va2foff(va)
        return struct.unpack_from("<I", data, fo)[0] if fo is not None else None

    def read_cstr(va, maxlen=96):
        fo = va2foff(va)
        if fo is None:
            return None
        raw = data[fo: fo + maxlen]
        nul = raw.find(b"\0")
        return raw[:nul].decode("ascii", "replace") if nul >= 0 else None

    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def decode_range(start, end):
        out = {}
        off = start - base_va
        blob = code[off: end - base_va]
        for insn in md.disasm(blob, start):
            out[insn.address] = (insn.mnemonic + " " + insn.op_str).strip()
        return out

    def insn_start_ok(site, back=20):
        for k in range(1, back + 1):
            s = site - k
            fo = s - base_va
            if fo < 0:
                continue
            for insn in md.disasm(code[fo: fo + k + 16], s):
                if insn.address == site:
                    return True
                if insn.address > site:
                    break
        return False

    def call_census(target):
        hits = []
        n = len(code)
        for i in range(n - 5):
            b = code[i]
            if b not in (0xE8, 0xE9):
                continue
            rel = struct.unpack_from("<i", code, i + 1)[0]
            site = base_va + i
            if site + 5 + rel == target and insn_start_ok(site):
                hits.append(site)
        return hits

    def dword_census(target):
        hits = []
        needle = struct.pack("<I", target)
        for s in sec_meta:
            if s["name"] in (".text", ".bss", ".idata"):
                continue
            blob = data[s["raw"]: s["raw"] + s["rsize"]]
            j = blob.find(needle)
            while j >= 0:
                hits.append(s["va"] + j)
                j = blob.find(needle, j + 1)
        return hits

    def imm_census(value):
        hits = []
        needle = struct.pack("<I", value)
        n = len(code)
        for i in range(n - 5):
            if 0xB8 <= code[i] <= 0xBF and code[i + 1: i + 5] == needle and insn_start_ok(i + base_va):
                hits.append(base_va + i)
        return hits

    # ---- A 通道：八体解码＋站钉 ----
    lines.append("A body_pins")
    decoded = {}
    for entry, (end, name) in sorted(BODIES.items()):
        decoded[entry] = decode_range(entry, end)
        check("A_%s_decode" % name, len(decoded[entry]) > 0,
              "size=0x%x insns=%d" % (end - entry, len(decoded[entry])))

    def pins(body_entry, table, tag):
        for va, wants in sorted(table.items()):
            got = decoded[body_entry].get(va, "?")
            ok = any(norm(got) == norm(w) for w in wants)
            check("%s_%s" % (tag, hex(va)), ok, "got=%r want=%r" % (got, wants))

    pins(0x6F04D1F0, D1F0_PINS, "A_d1f0")
    pins(0x6F0CFA80, CFA80_PINS, "A_cfa80")
    pins(0x6F0CDBB0, CDBB0_PINS, "A_cdbb0")
    pins(0x6F0CEB50, CEB50_PINS, "A_ceb50")
    pins(0x6F0CEDA0, CEDA0_PINS, "A_ceda0")
    pins(0x6F0D75E0, D75E0_PINS, "A_d75e0")
    pins(0x6F0D06B0, D06B0_PINS, "A_d06b0")
    pins(0x6F0CF420, CF420_PINS, "A_cf420")

    # ---- C 通道：5a0 虚调段站（0x6f0ce640..0x6f0ce690 解码窗） ----
    lines.append("C virtual_call_ctx")
    virt = decode_range(0x6F0CE640, 0x6F0CE690)
    for va, wants in sorted(VIRT_PINS.items()):
        got = virt.get(va, "?")
        ok = any(norm(got) == norm(w) for w in wants)
        check("C_%s" % hex(va), ok, "got=%r want=%r" % (got, wants))

    # ---- B 通道：E8/E9 普查 ----
    lines.append("B call_census")
    d1f0_hits = None
    d0f0_hits = None
    for target, (n_expect, stations) in sorted(CALL_EXPECT.items()):
        hits = call_census(target)
        check("B_%s_n" % hex(target), len(hits) == n_expect,
              "got=%d want=%d" % (len(hits), n_expect))
        check("B_%s_set" % hex(target), set(hits) == set(stations),
              "got=%s" % sorted(hex(h) for h in hits))
    d1f0_hits = call_census(0x6F04D1F0)
    check("B_d1f0_scale", len(d1f0_hits) >= 2400, "got=%d" % len(d1f0_hits))
    check("B_d1f0_cfa80_member", 0x6F0CFA97 in set(d1f0_hits), "")
    d0f0_hits = call_census(0x6F04D0F0)
    check("B_d0f0_scale", len(d0f0_hits) >= 2000, "got=%d" % len(d0f0_hits))
    da310_hits = [h for h in d0f0_hits if 0x6F0DA316 <= h < 0x6F0DA370]
    check("B_d0f0_da310_member", len(da310_hits) >= 2, "got=%s" % [hex(h) for h in da310_hits])

    # ---- B2 通道：④ 表归属 dword 双通道 ----
    lines.append("B2 dword_census")
    for t in (0x6F0CE2C0, 0x6F0D02B0):
        hits = dword_census(t)
        check("B2_%s_zero" % hex(t), len(hits) == 0, "got=%s" % [hex(h) for h in hits])
    for t in (0x6FBBA1D0, 0x6FBBD360, 0x6FBBD37C, 0x6FBBD384, 0x6FBE3B74, 0x6FBE3B78, 0x6FB665A8, 0x6FB66568, 0x6FB66560):
        hits = dword_census(t)
        check("B2_%s_zero" % hex(t), len(hits) == 0, "got=%s" % [hex(h) for h in hits])
    for t in (0x6FB66564, 0x6FB665AC):
        hits = dword_census(t)
        check("B2_%s_selfanchor" % hex(t), hits == [t], "got=%s" % [hex(h) for h in hits])

    # ---- B3 通道：imm 普查 ----
    lines.append("B3 imm_census")
    for value, (n_expect, stations) in sorted(IMM_EXPECT.items()):
        hits = imm_census(value)
        check("B3_%s_n" % hex(value), len(hits) == n_expect,
              "got=%d want=%d" % (len(hits), n_expect))
        check("B3_%s_set" % hex(value), set(hits) == set(stations),
              "got=%s" % sorted(hex(h) for h in hits))

    # ---- D 通道：TD/源串字节 ----
    lines.append("D strings")
    for va, want in sorted(TD_STRINGS.items()):
        got = read_cstr(va)
        check("D_%s" % hex(va), got == want, "got=%r want=%r" % (got, want))

    # ---- E 通道：伪码载体体三形核 ----
    lines.append("E body_checks")
    for entry, needles in sorted(BODY_NEEDLES.items()):
        end, name = BODIES[entry]
        blob = code[entry - base_va: end - base_va]
        for imm in needles:
            ok = struct.pack("<I", imm) in blob
            check("E_%s_imm%s" % (name, hex(imm)), ok, "")
    for entry, targets in sorted(BODY_CALLS.items()):
        end, name = BODIES[entry]
        texts = [norm(t) for t in decoded[entry].values()]
        for tgt in targets:
            ok = ("call0x%x" % tgt) in texts
            check("E_%s_call%s" % (name, hex(tgt)), ok, "")
    for entry, vals in sorted(BODY_PUSHES.items()):
        end, name = BODIES[entry]
        texts = [norm(t) for t in decoded[entry].values()]
        for v in vals:
            ok = ("push0x%x" % v) in texts or ("push%d" % v) in texts
            check("E_%s_push%s" % (name, hex(v)), ok, "")
    for entry, targets in sorted(BODY_FLOW.items()):
        end, name = BODIES[entry]
        texts = [norm(t) for t in decoded[entry].values()]
        for tgt in targets:
            ok = ("call0x%x" % tgt) in texts or ("jmp0x%x" % tgt) in texts
            check("E_%s_flow%s" % (name, hex(tgt)), ok, "")
    for entry, table in sorted(EXTRA_PINS.items()):
        end, name = BODIES[entry]
        for va, wants in sorted(table.items()):
            got = decoded[entry].get(va, "?")
            ok = any(norm(got) == norm(w) for w in wants)
            check("E_%s_%s" % (name, hex(va)), ok, "got=%r want=%r" % (got, wants))

    # ---- F 通道：池链锚初值 ----
    lines.append("F anchor_init")
    for va, want in sorted(R32_INIT.items()):
        got = r32(va)
        check("F_%s" % hex(va), got == want, "got=%r want=%r" % (hex(got) if got is not None else None, hex(want)))
    for va in BSS_UNREADABLE:
        check("F_bss_%s" % hex(va), va2foff(va) is None, "bss zero-init no raw bytes")

    lines.append("")
    npass = len([l for l in lines if l.startswith("[PASS]")])
    nfail = len([l for l in lines if l.startswith("[FAIL]")])
    lines.append("PASS %d / FAIL %d / TOTAL %d" % (npass, nfail, npass + nfail))
    summary = "\n".join(lines) + "\n"

    digest = hashlib.sha256(summary.encode("utf-8")).hexdigest()
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(summary)
        print("WROTE %s sha256=%s" % (SUMMARY, digest))
    elif "--check" in sys.argv:
        with open(SUMMARY, encoding="utf-8", newline="") as fh:
            old = fh.read()
        same = old == summary
        print("CHECK %s sha256=%s" % ("SAME" if same else "DIFF", digest))
        if not same:
            fails.append("summary-differs")
    else:
        print(summary)
    print("fails=%d" % len(fails))
    for f in fails:
        print("  FAIL:", f)
    if fails:
        sys.exit(1)


if __name__ == "__main__":
    main()
