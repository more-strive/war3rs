#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0221 主探针（AUDIO-EV11 纯取证窗 2026-12-12，音频台账轮 30；E-0221 域沿留「Storm!590 哈希核位
精确转录」落档窗）：Storm!590（normalize 体 0x1503aad0）＋哈希核（0x1503ba80）全函数位精确转录＝
零桥 capstone 线性解码逐指令钉表＋真字节解释器（C 模型）×寄存器级转录（A 模型）×公式级（B 模型）
三方机械对拍＋引擎真值向量族（产品折叠对齐依赖件）＋Storm.dll 导入/导出表机械链复验（ord_base=101/
nfuncs=814/#509/#590/MSVCR120!_strnicmp IAT＝E-0058 记录同值本窗复核）＋核单 caller/Storm!590 内部
caller 四站普查。
  S0 身份（War3.exe/Game.dll/Storm.dll 三哈希门；Storm.dll＝E-0058 STORM_SHA 同值）；
  S1 导出/导入表机械链复验（E-0058/E-0221 事实④/E-0033/E-0275/EV10 在档同值重钉）；
  S2 全函数逐指令钉表（F590 48 指令＋CORE 195 指令；界：ret 站/int3 填充/热补 nop/下一函数序言）；
  S3 跳转表 11 项钉（0x1503bc78；rem-1 索引 0..10；[11]=0xcccccccc 填充界）；
  S4 算法闭形与性质门（折叠/截断 0x3ff/C 串首 NUL 截停/rem 尾字节车道）；
  S5 三模型对合（C 真字节执行 ≡ A 寄存器级 ≡ B 公式级；759 向量族确定性语料）；
  S6 引擎真值向量族（新钉＝产品折叠对齐依赖件；fnv1 替身在档值差面）；
  S7 caller 普查（核 .text rel32 唯一站 0x1503ab37＝Storm!590 push-0 隐藏第三参 c_init=0 机制；
     Storm!590 内部 rel32 恰四站 0x15024e0c/0x15025878/0x1503a15c/0x1503e6af＝尾 push 一值入
     [核ebp+8] 槽；两目标 imm32 全文件零）。
钉值纪律：期望值机械摘自在档摘要/记录（E-0058/E-0221 事实④⑤/EV10 e0279j）与本窗探索实跑
（.local/audio-ev11/ 三模型互证先行），转录钉表逐指令取自真实字节；零 REA job、零 War3.exe 启动/
attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/。
用法：python -I probe_audio_ev11_storm590.py [--write]
摘要：evidence/summaries/audio-ev11-storm590.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
import capstone  # noqa: E402
from parse_e0033_imports import Pe  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-ev11-storm590.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
STORM = os.path.join(GAME_DIR, "Storm.dll")
GAME = os.path.join(GAME_DIR, "Game.dll")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"  # E-0058
F590 = 0x1503AAD0            # Storm!590（E-0221 事实④/E-0033 同值）
CORE = 0x1503BA80            # 哈希核（E-0221 事实④ 同址）
F590_END = 0x1503AB4E        # ret 4 @0x1503ab4b 后 int3 填充起点
CORE_END = 0x1503BC76        # ret 4 @0x1503bc73 后热补 nop 起点
M = 0xFFFFFFFF

# ---------------------------------------------------------------- S2 钉表
# Storm!590 全函数（0x1503aad0..0x1503ab4d；48 指令；capstone 5.0.7 线性解码逐指令）
F590_TABLE = [
    (0x1503AAD0, "55", "push ebp"),
    (0x1503AAD1, "8bec", "mov ebp, esp"),
    (0x1503AAD3, "81ec04040000", "sub esp, 0x404"),
    (0x1503AAD9, "a100970415", "mov eax, dword ptr [0x15049700]"),
    (0x1503AADE, "33c5", "xor eax, ebp"),
    (0x1503AAE0, "8945fc", "mov dword ptr [ebp - 4], eax"),
    (0x1503AAE3, "8b5508", "mov edx, dword ptr [ebp + 8]"),
    (0x1503AAE6, "56", "push esi"),
    (0x1503AAE7, "33f6", "xor esi, esi"),
    (0x1503AAE9, "57", "push edi"),
    (0x1503AAEA, "0fb602", "movzx eax, byte ptr [edx]"),
    (0x1503AAED, "8dbdfcfbffff", "lea edi, [ebp - 0x404]"),
    (0x1503AAF3, "85c0", "test eax, eax"),
    (0x1503AAF5, "7433", "je 0x1503ab2a"),
    (0x1503AAF7, "53", "push ebx"),
    (0x1503AAF8, "8d5e5c", "lea ebx, [esi + 0x5c]"),
    (0x1503AAFB, "eb03", "jmp 0x1503ab00"),
    (0x1503AAFD, "8d4900", "lea ecx, [ecx]"),
    (0x1503AB00, "8d5201", "lea edx, [edx + 1]"),
    (0x1503AB03, "81feff030000", "cmp esi, 0x3ff"),
    (0x1503AB09, "731e", "jae 0x1503ab29"),
    (0x1503AB0B, "8d489f", "lea ecx, [eax - 0x61]"),
    (0x1503AB0E, "83f919", "cmp ecx, 0x19"),
    (0x1503AB11, "7705", "ja 0x1503ab18"),
    (0x1503AB13, "83e820", "sub eax, 0x20"),
    (0x1503AB16, "eb06", "jmp 0x1503ab1e"),
    (0x1503AB18, "83f82f", "cmp eax, 0x2f"),
    (0x1503AB1B, "0f44c3", "cmove eax, ebx"),
    (0x1503AB1E, "8807", "mov byte ptr [edi], al"),
    (0x1503AB20, "46", "inc esi"),
    (0x1503AB21, "0fb602", "movzx eax, byte ptr [edx]"),
    (0x1503AB24, "47", "inc edi"),
    (0x1503AB25, "85c0", "test eax, eax"),
    (0x1503AB27, "75d7", "jne 0x1503ab00"),
    (0x1503AB29, "5b", "pop ebx"),
    (0x1503AB2A, "6a00", "push 0"),
    (0x1503AB2C, "8bd6", "mov edx, esi"),
    (0x1503AB2E, "c60700", "mov byte ptr [edi], 0"),
    (0x1503AB31, "8d8dfcfbffff", "lea ecx, [ebp - 0x404]"),
    (0x1503AB37, "e8440f0000", "call 0x1503ba80"),
    (0x1503AB3C, "8b4dfc", "mov ecx, dword ptr [ebp - 4]"),
    (0x1503AB3F, "5f", "pop edi"),
    (0x1503AB40, "33cd", "xor ecx, ebp"),
    (0x1503AB42, "5e", "pop esi"),
    (0x1503AB43, "e8a0430000", "call 0x1503eee8"),
    (0x1503AB48, "8be5", "mov esp, ebp"),
    (0x1503AB4A, "5d", "pop ebp"),
    (0x1503AB4B, "c20400", "ret 4"),
]

# 哈希核全函数（0x1503ba80..0x1503bc75；195 指令；capstone 5.0.7 线性解码逐指令）
CORE_TABLE = [
    (0x1503BA80, "55", "push ebp"),
    (0x1503BA81, "8bec", "mov ebp, esp"),
    (0x1503BA83, "83ec0c", "sub esp, 0xc"),
    (0x1503BA86, "53", "push ebx"),
    (0x1503BA87, "8bc2", "mov eax, edx"),
    (0x1503BA89, "8bd1", "mov edx, ecx"),
    (0x1503BA8B, "8945f8", "mov dword ptr [ebp - 8], eax"),
    (0x1503BA8E, "8bc8", "mov ecx, eax"),
    (0x1503BA90, "8955f4", "mov dword ptr [ebp - 0xc], edx"),
    (0x1503BA93, "894dfc", "mov dword ptr [ebp - 4], ecx"),
    (0x1503BA96, "56", "push esi"),
    (0x1503BA97, "beb979379e", "mov esi, 0x9e3779b9"),
    (0x1503BA9C, "8bde", "mov ebx, esi"),
    (0x1503BA9E, "57", "push edi"),
    (0x1503BA9F, "8b7d08", "mov edi, dword ptr [ebp + 8]"),
    (0x1503BAA2, "83f80c", "cmp eax, 0xc"),
    (0x1503BAA5, "0f82f2000000", "jb 0x1503bb9d"),
    (0x1503BAAB, "b8abaaaaaa", "mov eax, 0xaaaaaaab"),
    (0x1503BAB0, "f7e1", "mul ecx"),
    (0x1503BAB2, "c1ea03", "shr edx, 3"),
    (0x1503BAB5, "895508", "mov dword ptr [ebp + 8], edx"),
    (0x1503BAB8, "8b55f4", "mov edx, dword ptr [ebp - 0xc]"),
    (0x1503BABB, "eb03", "jmp 0x1503bac0"),
    (0x1503BABD, "8d4900", "lea ecx, [ecx]"),
    (0x1503BAC0, "0fb64a07", "movzx ecx, byte ptr [edx + 7]"),
    (0x1503BAC4, "0fb64206", "movzx eax, byte ptr [edx + 6]"),
    (0x1503BAC8, "c1e108", "shl ecx, 8"),
    (0x1503BACB, "03c8", "add ecx, eax"),
    (0x1503BACD, "0fb64205", "movzx eax, byte ptr [edx + 5]"),
    (0x1503BAD1, "c1e108", "shl ecx, 8"),
    (0x1503BAD4, "03c8", "add ecx, eax"),
    (0x1503BAD6, "0fb64204", "movzx eax, byte ptr [edx + 4]"),
    (0x1503BADA, "03f0", "add esi, eax"),
    (0x1503BADC, "c1e108", "shl ecx, 8"),
    (0x1503BADF, "0fb6420a", "movzx eax, byte ptr [edx + 0xa]"),
    (0x1503BAE3, "03f1", "add esi, ecx"),
    (0x1503BAE5, "0fb64a0b", "movzx ecx, byte ptr [edx + 0xb]"),
    (0x1503BAE9, "c1e108", "shl ecx, 8"),
    (0x1503BAEC, "03c8", "add ecx, eax"),
    (0x1503BAEE, "0fb64209", "movzx eax, byte ptr [edx + 9]"),
    (0x1503BAF2, "c1e108", "shl ecx, 8"),
    (0x1503BAF5, "03c8", "add ecx, eax"),
    (0x1503BAF7, "0fb64208", "movzx eax, byte ptr [edx + 8]"),
    (0x1503BAFB, "03f8", "add edi, eax"),
    (0x1503BAFD, "c1e108", "shl ecx, 8"),
    (0x1503BB00, "0fb64202", "movzx eax, byte ptr [edx + 2]"),
    (0x1503BB04, "03f9", "add edi, ecx"),
    (0x1503BB06, "0fb64a03", "movzx ecx, byte ptr [edx + 3]"),
    (0x1503BB0A, "c1e108", "shl ecx, 8"),
    (0x1503BB0D, "03c8", "add ecx, eax"),
    (0x1503BB0F, "0fb64201", "movzx eax, byte ptr [edx + 1]"),
    (0x1503BB13, "c1e108", "shl ecx, 8"),
    (0x1503BB16, "03c8", "add ecx, eax"),
    (0x1503BB18, "0fb602", "movzx eax, byte ptr [edx]"),
    (0x1503BB1B, "c1e108", "shl ecx, 8"),
    (0x1503BB1E, "83c20c", "add edx, 0xc"),
    (0x1503BB21, "03c8", "add ecx, eax"),
    (0x1503BB23, "8bc7", "mov eax, edi"),
    (0x1503BB25, "c1e80d", "shr eax, 0xd"),
    (0x1503BB28, "2bcf", "sub ecx, edi"),
    (0x1503BB2A, "2bce", "sub ecx, esi"),
    (0x1503BB2C, "2bf7", "sub esi, edi"),
    (0x1503BB2E, "03d9", "add ebx, ecx"),
    (0x1503BB30, "8b4dfc", "mov ecx, dword ptr [ebp - 4]"),
    (0x1503BB33, "33d8", "xor ebx, eax"),
    (0x1503BB35, "2bf3", "sub esi, ebx"),
    (0x1503BB37, "8bc3", "mov eax, ebx"),
    (0x1503BB39, "c1e008", "shl eax, 8"),
    (0x1503BB3C, "33f0", "xor esi, eax"),
    (0x1503BB3E, "2bfe", "sub edi, esi"),
    (0x1503BB40, "8bc6", "mov eax, esi"),
    (0x1503BB42, "2bfb", "sub edi, ebx"),
    (0x1503BB44, "c1e80d", "shr eax, 0xd"),
    (0x1503BB47, "33f8", "xor edi, eax"),
    (0x1503BB49, "2bdf", "sub ebx, edi"),
    (0x1503BB4B, "8bc7", "mov eax, edi"),
    (0x1503BB4D, "c1e80c", "shr eax, 0xc"),
    (0x1503BB50, "2bde", "sub ebx, esi"),
    (0x1503BB52, "33d8", "xor ebx, eax"),
    (0x1503BB54, "2bf7", "sub esi, edi"),
    (0x1503BB56, "2bf3", "sub esi, ebx"),
    (0x1503BB58, "8bc3", "mov eax, ebx"),
    (0x1503BB5A, "c1e010", "shl eax, 0x10"),
    (0x1503BB5D, "33f0", "xor esi, eax"),
    (0x1503BB5F, "2bfe", "sub edi, esi"),
    (0x1503BB61, "8bc6", "mov eax, esi"),
    (0x1503BB63, "2bfb", "sub edi, ebx"),
    (0x1503BB65, "c1e805", "shr eax, 5"),
    (0x1503BB68, "33f8", "xor edi, eax"),
    (0x1503BB6A, "2bdf", "sub ebx, edi"),
    (0x1503BB6C, "8bc7", "mov eax, edi"),
    (0x1503BB6E, "c1e803", "shr eax, 3"),
    (0x1503BB71, "2bde", "sub ebx, esi"),
    (0x1503BB73, "33d8", "xor ebx, eax"),
    (0x1503BB75, "2bf7", "sub esi, edi"),
    (0x1503BB77, "8bc3", "mov eax, ebx"),
    (0x1503BB79, "2bf3", "sub esi, ebx"),
    (0x1503BB7B, "c1e00a", "shl eax, 0xa"),
    (0x1503BB7E, "33f0", "xor esi, eax"),
    (0x1503BB80, "2bfe", "sub edi, esi"),
    (0x1503BB82, "8bc6", "mov eax, esi"),
    (0x1503BB84, "2bfb", "sub edi, ebx"),
    (0x1503BB86, "c1e80f", "shr eax, 0xf"),
    (0x1503BB89, "33f8", "xor edi, eax"),
    (0x1503BB8B, "83e90c", "sub ecx, 0xc"),
    (0x1503BB8E, "ff4d08", "dec dword ptr [ebp + 8]"),
    (0x1503BB91, "894dfc", "mov dword ptr [ebp - 4], ecx"),
    (0x1503BB94, "0f8526ffffff", "jne 0x1503bac0"),
    (0x1503BB9A, "8b45f8", "mov eax, dword ptr [ebp - 8]"),
    (0x1503BB9D, "03f8", "add edi, eax"),
    (0x1503BB9F, "8d41ff", "lea eax, [ecx - 1]"),
    (0x1503BBA2, "83f80a", "cmp eax, 0xa"),
    (0x1503BBA5, "7763", "ja 0x1503bc0a"),
    (0x1503BBA7, "ff248578bc0315", "jmp dword ptr [eax*4 + 0x1503bc78]"),
    (0x1503BBAE, "0fb6420a", "movzx eax, byte ptr [edx + 0xa]"),
    (0x1503BBB2, "c1e018", "shl eax, 0x18"),
    (0x1503BBB5, "03f8", "add edi, eax"),
    (0x1503BBB7, "0fb64209", "movzx eax, byte ptr [edx + 9]"),
    (0x1503BBBB, "c1e010", "shl eax, 0x10"),
    (0x1503BBBE, "03f8", "add edi, eax"),
    (0x1503BBC0, "0fb64208", "movzx eax, byte ptr [edx + 8]"),
    (0x1503BBC4, "c1e008", "shl eax, 8"),
    (0x1503BBC7, "03f8", "add edi, eax"),
    (0x1503BBC9, "0fb64207", "movzx eax, byte ptr [edx + 7]"),
    (0x1503BBCD, "c1e018", "shl eax, 0x18"),
    (0x1503BBD0, "03f0", "add esi, eax"),
    (0x1503BBD2, "0fb64206", "movzx eax, byte ptr [edx + 6]"),
    (0x1503BBD6, "c1e010", "shl eax, 0x10"),
    (0x1503BBD9, "03f0", "add esi, eax"),
    (0x1503BBDB, "0fb64205", "movzx eax, byte ptr [edx + 5]"),
    (0x1503BBDF, "c1e008", "shl eax, 8"),
    (0x1503BBE2, "03f0", "add esi, eax"),
    (0x1503BBE4, "0fb64204", "movzx eax, byte ptr [edx + 4]"),
    (0x1503BBE8, "03f0", "add esi, eax"),
    (0x1503BBEA, "0fb64203", "movzx eax, byte ptr [edx + 3]"),
    (0x1503BBEE, "c1e018", "shl eax, 0x18"),
    (0x1503BBF1, "03d8", "add ebx, eax"),
    (0x1503BBF3, "0fb64202", "movzx eax, byte ptr [edx + 2]"),
    (0x1503BBF7, "c1e010", "shl eax, 0x10"),
    (0x1503BBFA, "03d8", "add ebx, eax"),
    (0x1503BBFC, "0fb64201", "movzx eax, byte ptr [edx + 1]"),
    (0x1503BC00, "c1e008", "shl eax, 8"),
    (0x1503BC03, "03d8", "add ebx, eax"),
    (0x1503BC05, "0fb602", "movzx eax, byte ptr [edx]"),
    (0x1503BC08, "03d8", "add ebx, eax"),
    (0x1503BC0A, "2bdf", "sub ebx, edi"),
    (0x1503BC0C, "8bc7", "mov eax, edi"),
    (0x1503BC0E, "2bde", "sub ebx, esi"),
    (0x1503BC10, "c1e80d", "shr eax, 0xd"),
    (0x1503BC13, "33d8", "xor ebx, eax"),
    (0x1503BC15, "2bf7", "sub esi, edi"),
    (0x1503BC17, "2bf3", "sub esi, ebx"),
    (0x1503BC19, "8bc3", "mov eax, ebx"),
    (0x1503BC1B, "c1e008", "shl eax, 8"),
    (0x1503BC1E, "33f0", "xor esi, eax"),
    (0x1503BC20, "2bfe", "sub edi, esi"),
    (0x1503BC22, "8bc6", "mov eax, esi"),
    (0x1503BC24, "2bfb", "sub edi, ebx"),
    (0x1503BC26, "c1e80d", "shr eax, 0xd"),
    (0x1503BC29, "33f8", "xor edi, eax"),
    (0x1503BC2B, "2bdf", "sub ebx, edi"),
    (0x1503BC2D, "8bc7", "mov eax, edi"),
    (0x1503BC2F, "2bde", "sub ebx, esi"),
    (0x1503BC31, "c1e80c", "shr eax, 0xc"),
    (0x1503BC34, "33d8", "xor ebx, eax"),
    (0x1503BC36, "2bf7", "sub esi, edi"),
    (0x1503BC38, "2bf3", "sub esi, ebx"),
    (0x1503BC3A, "8bc3", "mov eax, ebx"),
    (0x1503BC3C, "c1e010", "shl eax, 0x10"),
    (0x1503BC3F, "33f0", "xor esi, eax"),
    (0x1503BC41, "2bfe", "sub edi, esi"),
    (0x1503BC43, "8bc6", "mov eax, esi"),
    (0x1503BC45, "2bfb", "sub edi, ebx"),
    (0x1503BC47, "c1e805", "shr eax, 5"),
    (0x1503BC4A, "33f8", "xor edi, eax"),
    (0x1503BC4C, "2bdf", "sub ebx, edi"),
    (0x1503BC4E, "8bc7", "mov eax, edi"),
    (0x1503BC50, "2bde", "sub ebx, esi"),
    (0x1503BC52, "c1e803", "shr eax, 3"),
    (0x1503BC55, "33d8", "xor ebx, eax"),
    (0x1503BC57, "2bf7", "sub esi, edi"),
    (0x1503BC59, "2bf3", "sub esi, ebx"),
    (0x1503BC5B, "8bcb", "mov ecx, ebx"),
    (0x1503BC5D, "c1e10a", "shl ecx, 0xa"),
    (0x1503BC60, "33f1", "xor esi, ecx"),
    (0x1503BC62, "2bfe", "sub edi, esi"),
    (0x1503BC64, "c1ee0f", "shr esi, 0xf"),
    (0x1503BC67, "2bfb", "sub edi, ebx"),
    (0x1503BC69, "33fe", "xor edi, esi"),
    (0x1503BC6B, "8bc7", "mov eax, edi"),
    (0x1503BC6D, "5f", "pop edi"),
    (0x1503BC6E, "5e", "pop esi"),
    (0x1503BC6F, "5b", "pop ebx"),
    (0x1503BC70, "8be5", "mov esp, ebp"),
    (0x1503BC72, "5d", "pop ebp"),
    (0x1503BC73, "c20400", "ret 4"),
]

# 跳转表（0x1503bc78；索引＝rem−1；11 项；[11]＝0xcccccccc 填充界）
JUMP_TABLE = [
    0x1503BC05, 0x1503BBFC, 0x1503BBF3, 0x1503BBEA, 0x1503BBE4, 0x1503BBDB,
    0x1503BBD2, 0x1503BBC9, 0x1503BBC0, 0x1503BBB7, 0x1503BBAE,
]
# caller 普查钉（本窗新钉；尾 push 一值入核 [ebp+8] 槽；Storm!590 自身 push 0＝c_init 0）
CALLERS_590 = [0x15024E0C, 0x15025878, 0x1503A15C, 0x1503E6AF]
CALLER_CTX = [
    (0x15025875, "ff7508", "push dword ptr [ebp + 8]"),
    (0x1503A15B, "57", "push edi"),
    (0x1503E6AE, "57", "push edi"),
    (0x15024E09, "53", "push ebx"),
]
CALLER_PROLOGUE = [
    (0x15025860, "558bec53"), (0x1503A150, "558bec83ec0c"), (0x1503E690, "558bec51"),
    (0x15024E00, "558bec53"),
]

REG32 = ("eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp")
REG8 = {"al": "eax", "bl": "ebx", "cl": "ecx", "dl": "edx"}


class Interp:
    """x86-32 子集解释器：直接执行 Storm.dll 真实字节（capstone 线性解码＋逐 eip 解码缓存）。
    覆盖两体出现全部指令形态；未覆盖形态抛错＝转录完备性门。内存＝byte 寻址 dict＋文件镜像回读。"""

    def __init__(self, data, sections):
        self.code = data
        self.sections = sections
        self.mem = {}
        self.regs = dict.fromkeys(REG32, 0)
        self.zf = False
        self.cf = False
        self.cache = {}

    def rb(self, a):
        a &= M
        v = self.mem.get(a)
        if v is not None:
            return v
        rva = a - 0x15000000
        for _n, vaddr, span, raddr, rsize in self.sections:
            if vaddr <= rva < vaddr + span:
                delta = rva - vaddr
                return self.code[raddr + delta] if delta < rsize else 0
        return 0

    def wb(self, a, v):
        self.mem[a & M] = v & 0xFF

    def rd(self, a):
        return self.rb(a) | (self.rb(a + 1) << 8) | (self.rb(a + 2) << 16) | (self.rb(a + 3) << 24)

    def wr(self, a, v):
        for i in range(4):
            self.wb(a + i, (v >> (8 * i)) & 0xFF)

    def r32(self, name):
        return self.regs[name] & M

    def w32(self, name, v):
        self.regs[name] = v & M

    def val(self, txt):
        txt = txt.strip()
        if txt in REG32:
            return self.r32(txt)
        if txt in REG8:
            return self.r32(REG8[txt]) & 0xFF
        try:
            return int(txt, 0) & M
        except ValueError:
            pass
        return self._rm(txt)[1]()

    def setop(self, txt, v):
        txt = txt.strip()
        if txt in REG32:
            self.w32(txt, v)
            return
        if txt in REG8:
            r = REG8[txt]
            self.w32(r, (self.r32(r) & ~0xFF) | (v & 0xFF))
            return
        self._rm(txt)[2](v)

    def _rm(self, txt):
        txt = txt.strip()
        mm = re.match(r"(?:(?:dword|byte) ptr )?\[(\w+)(?: ([+-]) (0x[0-9a-f]+|\d+))?\]$", txt)
        if mm and mm.group(1) in REG32:
            base, disp = mm.group(1), 0
            if mm.group(2):
                d = int(mm.group(3), 0)
                disp = d if mm.group(2) == "+" else -d
            return ("m", lambda: self.rd((self.r32(base) + disp) & M),
                    lambda v: self.wr((self.r32(base) + disp) & M, v))
        mm2 = re.match(r"(?:(?:dword|byte) ptr )?\[(0x[0-9a-f]+|\d+)\]$", txt)
        if mm2:
            a = int(mm2.group(1), 0)
            return ("m", lambda: self.rd(a), lambda v: self.wr(a, v))
        raise ValueError("未覆盖内存形态: %r" % txt)

    def flags_sub(self, a, b):
        self.zf = ((a - b) & M) == 0
        self.cf = a < b

    def step(self, eip):
        ent = self.cache.get(eip)
        if ent is None:
            rva = eip - 0x15000000
            off = None
            for _n, vaddr, span, raddr, rsize in self.sections:
                if vaddr <= rva < vaddr + rsize:
                    off = raddr + (rva - vaddr)
                    break
            if off is None:
                raise RuntimeError("eip 不在节内 0x%08x" % eip)
            insn = next(_MD.disasm(self.code[off:off + 16], eip))
            ent = (eip + insn.size, insn.mnemonic, insn.op_str)
            self.cache[eip] = ent
        return ent

    def run(self, entry):
        eip = entry
        guard = 0
        while True:
            guard += 1
            if guard > 4_000_000:
                raise RuntimeError("解释器步数爆表 @0x%08x" % eip)
            if eip == SEC_CHECK or eip == 0xDEADBEEF:
                return self.r32("eax")
            if not (0x15000000 <= eip < 0x15060000):
                raise RuntimeError("eip 失控 0x%08x esp=0x%08x" % (eip, self.r32("esp")))
            nxt, m, o = self.step(eip)
            if m == "nop" or (m == "lea" and o == "ecx, [ecx]"):
                eip = nxt
                continue
            if m == "mov":
                d, s = [x.strip() for x in o.split(",", 1)]
                if d.startswith("byte ptr ["):
                    self._rm(d.replace("byte ptr ", "", 1))[2](self.val(s) & 0xFF)
                else:
                    self.setop(d, self.val(s))
                eip = nxt
                continue
            if m == "movzx":
                d, s = [x.strip() for x in o.split(",", 1)]
                self.setop(d, self._rm(s.replace("byte ptr ", "", 1))[1]() & 0xFF)
                eip = nxt
                continue
            if m in ("add", "sub", "xor", "and", "or"):
                d, s = [x.strip() for x in o.split(",", 1)]
                a, b = self.val(d), self.val(s)
                if m == "add":
                    r = (a + b) & M
                elif m == "sub":
                    r = (a - b) & M
                    self.flags_sub(a, b)
                else:
                    r = {"xor": a ^ b, "and": a & b, "or": a | b}[m]
                    self.zf = r == 0
                    self.cf = False
                self.setop(d, r)
                eip = nxt
                continue
            if m in ("shl", "shr"):
                d, s = [x.strip() for x in o.split(",", 1)]
                n = self.val(s)
                v = self.val(d)
                self.setop(d, ((v << n) & M) if m == "shl" else (v >> n))
                eip = nxt
                continue
            if m == "inc":
                self.setop(o, (self.val(o) + 1) & M)
                eip = nxt
                continue
            if m == "dec":
                v = (self.val(o) - 1) & M
                self.setop(o, v)
                self.zf = v == 0
                eip = nxt
                continue
            if m == "cmp":
                d, s = [x.strip() for x in o.split(",", 1)]
                self.flags_sub(self.val(d), self.val(s))
                eip = nxt
                continue
            if m == "test":
                d, s = [x.strip() for x in o.split(",", 1)]
                self.zf = (self.val(d) & self.val(s)) == 0
                self.cf = False
                eip = nxt
                continue
            if m == "lea":
                d, s = [x.strip() for x in o.split(",", 1)]
                mm = re.match(r"\[(\w+)(?: ([+-]) (0x[0-9a-f]+|\d+))?\]$", s.strip())
                if mm:
                    base = self.r32(mm.group(1))
                    disp = 0
                    if mm.group(2):
                        dd = int(mm.group(3), 0)
                        disp = dd if mm.group(2) == "+" else -dd
                    self.setop(d, (base + disp) & M)
                else:
                    mm2 = re.match(r"\[(0x[0-9a-f]+|\d+)\]$", s.strip())
                    if not mm2:
                        raise ValueError("未覆盖 lea 形态: %r" % s)
                    self.setop(d, int(mm2.group(1), 0) & M)
                eip = nxt
                continue
            if m == "cmove":
                d, s = [x.strip() for x in o.split(",", 1)]
                if self.zf:
                    self.setop(d, self.val(s))
                eip = nxt
                continue
            if m == "push":
                v = self.val(o)
                self.w32("esp", (self.r32("esp") - 4) & M)
                self.wr(self.r32("esp"), v)
                eip = nxt
                continue
            if m == "pop":
                self.setop(o, self.rd(self.r32("esp")))
                self.w32("esp", (self.r32("esp") + 4) & M)
                eip = nxt
                continue
            if m == "jmp":
                t = o.strip()
                if t.startswith("dword ptr [eax*4"):
                    mm = re.match(r"dword ptr \[eax\*4 \+ (0x[0-9a-f]+)\]$", t)
                    if not mm:
                        raise ValueError("未覆盖索引跳转: %r" % t)
                    eip = self.rd(int(mm.group(1), 0) + self.r32("eax") * 4)
                else:
                    eip = int(t, 16)
                continue
            if m.startswith("j"):
                taken = {"je": self.zf, "jne": not self.zf, "jb": self.cf, "jae": not self.cf,
                         "ja": not self.cf and not self.zf, "jbe": self.cf or self.zf}[m]
                eip = int(o, 16) if taken else nxt
                continue
            if m == "call":
                tgt = int(o, 16)
                if tgt == SEC_CHECK:
                    return self.r32("eax")
                self.w32("esp", (self.r32("esp") - 4) & M)
                self.wr(self.r32("esp"), nxt)
                eip = tgt
                continue
            if m.startswith("ret"):
                raddr = self.rd(self.r32("esp"))
                self.w32("esp", (self.r32("esp") + 4) & M)
                if o:
                    self.w32("esp", (self.r32("esp") + int(o)) & M)
                eip = raddr
                continue
            if m == "mul":
                prod = self.r32("eax") * self.val(o)
                self.w32("eax", prod & M)
                self.w32("edx", (prod >> 32) & M)
                eip = nxt
                continue
            raise ValueError("未覆盖指令 @0x%08x: %s %s" % (eip, m, o))


def interp_hash(s):
    """真字节执行 Storm!590（stdcall 栈参布局：[esp]=假返回址 0xDEADBEEF、[esp+4]=str）。"""
    STRVA = 0x20000000
    it = Interp(STORM_DATA, STORM_PE.sections)
    for i, ch in enumerate(s):
        it.wb(STRVA + i, ch)
    it.wb(STRVA + len(s), 0)
    it.wr(0x2FFFFFF8, 0xDEADBEEF)
    it.wr(0x2FFFFFFC, STRVA)
    it.w32("esp", 0x2FFFFFF8)
    return it.run(F590)


# ---------------- 模型 A：寄存器级逐指令转录（地址锚注释；Storm!590 push 0＝c_init 0） ----------------
def core_A(buf, length):
    eax = length
    ecx = length
    rem_len = length                            # [ebp-4]
    orig_len = length                           # [ebp-8]
    esi = 0x9E3779B9                            # 0x1503ba97
    ebx = esi                                   # 0x1503ba9c
    edi = 0                                     # 0x1503ba9f ＝[ebp+8]＝Storm!590 push 0
    p = 0
    if eax >= 12:                               # 0x1503baa2/baa5
        n = ((length * 0xAAAAAAAB) >> 32) >> 3  # 0x1503baab..bab2（÷12 块计数）
        while True:
            ecx = (buf[p + 7] << 8) | buf[p + 6]
            ecx = ((ecx << 8) + buf[p + 5]) & M
            esi = (esi + buf[p + 4]) & M
            ecx = (ecx << 8) & M
            esi = (esi + ecx) & M               # 0x1503bac0..bae3 b 车＋=u32le(b4..7)
            ecx = buf[p + 0xB] << 8
            ecx = (ecx + buf[p + 0xA]) & M
            ecx = (ecx << 8) + buf[p + 9]
            edi = (edi + buf[p + 8]) & M
            ecx = (ecx << 8) & M
            edi = (edi + ecx) & M               # 0x1503bae5..bb04 c 车＋=u32le(b8..11)
            ecx = ((buf[p + 3] << 8) + buf[p + 2])
            ecx = (ecx << 8) + buf[p + 1]
            ecx = ((ecx << 8) + buf[p]) & M     # 0x1503bb06..bb21 k0
            eax = edi >> 0xD                    # 0x1503bb23/bb25 c>>13
            ecx = (ecx - edi - esi) & M         # 0x1503bb28/bb2a
            esi = (esi - edi) & M               # 0x1503bb2c b-=c
            ebx = (ebx + ecx) & M               # 0x1503bb2e a+=k0-c-b
            ebx ^= eax                          # 0x1503bb33
            esi = (esi - ebx) & M
            esi ^= (ebx << 8) & M               # 0x1503bb35..bb3c
            edi = (edi - esi - ebx) & M
            edi ^= esi >> 0xD                   # 0x1503bb3e..bb47
            ebx = (ebx - edi - esi) & M
            ebx ^= edi >> 0xC                   # 0x1503bb49..bb52
            esi = (esi - edi - ebx) & M
            esi ^= (ebx << 0x10) & M            # 0x1503bb54..bb5d
            edi = (edi - esi - ebx) & M
            edi ^= esi >> 5                     # 0x1503bb5f..bb68
            ebx = (ebx - edi - esi) & M
            ebx ^= edi >> 3                     # 0x1503bb6a..bb73
            esi = (esi - edi - ebx) & M
            esi ^= (ebx << 0xA) & M             # 0x1503bb75..bb7e
            edi = (edi - esi - ebx) & M
            edi ^= esi >> 0xF                   # 0x1503bb80..bb89
            p += 12
            rem_len -= 12                       # 0x1503bb8b/bb91
            n -= 1                              # 0x1503bb8e/bb94
            if n == 0:
                break
    edi = (edi + orig_len) & M                  # 0x1503bb9a/bb9d c+=原长
    if rem_len >= 1: ebx = (ebx + buf[p + 0]) & M
    if rem_len >= 2: ebx = (ebx + (buf[p + 1] << 8)) & M
    if rem_len >= 3: ebx = (ebx + (buf[p + 2] << 0x10)) & M
    if rem_len >= 4: ebx = (ebx + (buf[p + 3] << 0x18)) & M
    if rem_len >= 5: esi = (esi + buf[p + 4]) & M
    if rem_len >= 6: esi = (esi + (buf[p + 5] << 8)) & M
    if rem_len >= 7: esi = (esi + (buf[p + 6] << 0x10)) & M
    if rem_len >= 8: esi = (esi + (buf[p + 7] << 0x18)) & M
    if rem_len >= 9: edi = (edi + (buf[p + 8] << 8)) & M
    if rem_len >= 10: edi = (edi + (buf[p + 9] << 0x10)) & M
    if rem_len >= 11: edi = (edi + (buf[p + 0xA] << 0x18)) & M
    ebx = (ebx - edi - esi) & M
    ebx ^= edi >> 0xD                           # 0x1503bc0a..bc13 终混（无 k0 加）
    esi = (esi - edi - ebx) & M
    esi ^= (ebx << 8) & M
    edi = (edi - esi - ebx) & M
    edi ^= esi >> 0xD
    ebx = (ebx - edi - esi) & M
    ebx ^= edi >> 0xC
    esi = (esi - edi - ebx) & M
    esi ^= (ebx << 0x10) & M
    edi = (edi - esi - ebx) & M
    edi ^= esi >> 5
    ebx = (ebx - edi - esi) & M
    ebx ^= edi >> 3
    esi = (esi - edi - ebx) & M
    esi ^= (ebx << 0xA) & M
    edi = (edi - esi - ebx) & M
    edi ^= esi >> 0xF
    return edi                                  # 0x1503bc6b mov eax,edi（返回值＝c 车）


def normalize(s):
    out = bytearray()
    count = 0
    for ch in s:
        if count >= 0x3FF:                      # 0x1503ab03/bab09
            break
        if 0x61 <= ch <= 0x7A:
            ch -= 0x20                          # 0x1503ab0b..ab13
        elif ch == 0x2F:
            ch = 0x5C                           # 0x1503ab18..ab1b cmove ebx(=0x5c)
        out.append(ch)
        count += 1
    return bytes(out), count


def storm590_A(s):
    n, count = normalize(s)
    return core_A(n, count)


# ---------------- 模型 B：公式级（lookup2 族闭形） ----------------
def _mix(a, b, c):
    a = (a - c - b) & M; a ^= c >> 13
    b = (b - c - a) & M; b ^= (a << 8) & M
    c = (c - a - b) & M; c ^= b >> 13
    a = (a - c - b) & M; a ^= c >> 12
    b = (b - c - a) & M; b ^= (a << 16) & M
    c = (c - a - b) & M; c ^= b >> 5
    a = (a - c - b) & M; a ^= c >> 3
    b = (b - c - a) & M; b ^= (a << 10) & M
    c = (c - a - b) & M; c ^= b >> 15
    return a, b, c


def storm590_B(s):
    n, length = normalize(s)
    a = b = 0x9E3779B9
    c = 0
    p = 0
    rem = length
    while rem >= 12:
        a = (a + int.from_bytes(n[p:p + 4], "little")) & M
        b = (b + int.from_bytes(n[p + 4:p + 8], "little")) & M
        c = (c + int.from_bytes(n[p + 8:p + 12], "little")) & M
        a, b, c = _mix(a, b, c)
        p += 12
        rem -= 12
    c = (c + length) & M
    for i in range(rem):
        if i < 4:
            a = (a + (n[p + i] << (8 * i))) & M
        elif i < 8:
            b = (b + (n[p + i] << (8 * (i - 4)))) & M
        else:
            c = (c + (n[p + i] << (8 * (i - 8) + 8))) & M   # c 车尾字节移位 8/16/24（变体钉）
    a, b, c = _mix(a, b, c)
    return c

# ---------------------------------------------------------------- 引擎真值向量族（新钉）
TRUE_VECTORS = [
    # (名，期望哈希，&3) — normalize 折叠后哈希；fnv1 替身在档值仅对照差面（EV10 钉）
    (b"N0000", 0xE0318022, 2), (b"n0000", 0xE0318022, 2),
    (b"ZZZZ", 0xA5E3519A, 2), (b"WSL0", 0xC94BC0CF, 3),
    (b"AB\\CD", 0xC5BDB2EE, 2), (b"AB/CD", 0xC5BDB2EE, 2),
    (b"U3TI12V2", 0x98AB3A30, 0), (b"u3ti12v2", 0x98AB3A30, 0),
    (b"KGNAUBWE", 0x0F8FEFDE, 2), (b"kgnaubwe", 0x0F8FEFDE, 2),
    (b"INIT", 0x34A7203E, 2), (b"", 0xBD49D10D, 1),
    (b"abcdefghijklmnop", 0x0B60BAC8, 0), (b"ABCDEFGHIJKLMNOP", 0x0B60BAC8, 0),
    (b"ab/cd/ef", 0xF90C537C, 0), (b"ab\\cd\\ef", 0xF90C537C, 0),
    (b"aBc/DeF\\gHi/0123456789xyz", 0x7AD7A6C4, 0),
    (b"ABC/DEF\\GHI/0123456789XYZ", 0x7AD7A6C4, 0),
]
# rem 类向量（'A'+(i%26) 逐字节；长度 0..24 全臂覆盖＋12/24 块界）
REM_VECTORS = [
    (0, 0xBD49D10D), (1, 0xA1614B4D), (2, 0xB0A9479A), (3, 0x3E36495D), (4, 0x1C31FD95),
    (5, 0xFD4870C0), (6, 0xE019DD73), (7, 0x2BB00418), (8, 0x77FC8C38), (9, 0x92952498),
    (10, 0xEBF300C1), (11, 0x98AB491F), (12, 0xEA9C4F7A), (13, 0xC9A8AD4D), (14, 0xBDE38428),
    (15, 0x3779C16D), (16, 0x0B60BAC8), (17, 0x3E3A2F64), (18, 0x1D96220D), (19, 0xEF0EC20D),
    (20, 0xB5625799), (21, 0xD5C811E6), (22, 0x74039BC2), (23, 0x28A20317), (24, 0x22C45C3A),
]
TRUNC_VECTORS = [(1023, 0x2492016F), (1022, 0x1897D499), (1024, 0x2492016F), (2000, 0x2492016F)]
# fnv1 替身在档钉（EV10 摘要 L4；引擎真值对照差面）
FNV_STANDIN_PINS = [(b"N0000", 0x1735D401), (b"ZZZZ", 0xE6EAC4A5), (b"WSL0", 0x130A399B)]


def sha256f(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def main():
    fails = []
    lines = []

    n_checks = [0]

    def check(name, cond, detail=""):
        n_checks[0] += 1
        if not cond:
            fails.append("%s (%s)" % (name, detail))
        return cond

    def w(txt=""):
        lines.append(txt)

    # ---- S0 身份 ----
    g_sha, s_sha, e_sha = sha256f(GAME), sha256f(STORM), sha256f(WAR3_EXE)
    check("s0:game-sha", g_sha == GAME_SHA, g_sha[:12])
    check("s0:storm-sha", s_sha == STORM_SHA, s_sha[:12])
    check("s0:war3-sha", e_sha == WAR3_SHA, e_sha[:12])
    w("身份：War3.exe 487622df…5e0f2（动前 sha256sum 实跑一致）／Game.dll e04d1716…0c3a／"
      "Storm.dll f8f519cf…e63eb（E-0058 STORM_SHA 同值）；storm image_base=0x15000000，"
      "game image_base=0x6f000000（E-0221 摘要同值）")

    # ---- S1 导出/导入表机械链复验 ----
    storm_pe = Pe(STORM)
    game_pe = Pe(GAME)
    eo = storm_pe.off(storm_pe.dir(0)[0])
    ord_base, nfuncs = struct.unpack_from("<II", storm_pe.data, eo + 16)
    afo = storm_pe.off(struct.unpack_from("<I", storm_pe.data, eo + 28)[0])
    eats = {o: storm_pe.image_base + struct.unpack_from("<I", storm_pe.data, afo + 4 * (o - ord_base))[0]
            for o in (508, 509, 590)}
    check("s1:export-hdr", ord_base == 101 and nfuncs == 814, "%d/%d" % (ord_base, nfuncs))
    check("s1:eats", eats == {508: 0x1503A640, 509: 0x1503A680, 590: 0x1503AAD0}, str(eats))
    # Storm 导入表 MSVCR120!_strnicmp/strncmp 槽
    imp_stri = imp_str = None
    iof = storm_pe.off(storm_pe.dir(1)[0])
    while True:
        ilt, ts, fwd, name_rva, ft = struct.unpack_from("<IIIII", storm_pe.data, iof)
        if not ilt and not name_rva:
            break
        nm = storm_pe.data[storm_pe.off(name_rva):].split(b"\0")[0].decode()
        if nm == "MSVCR120.dll":
            a1 = storm_pe.off(ilt)
            i = 0
            while True:
                hint = struct.unpack_from("<I", storm_pe.data, a1 + 4 * i)[0]
                if hint == 0:
                    break
                fnm = storm_pe.data[storm_pe.off(hint) + 2:].split(b"\0")[0].decode()
                slot = storm_pe.image_base + ft + 4 * i
                if fnm == "_strnicmp":
                    imp_stri = slot
                if fnm == "strncmp":
                    imp_str = slot
                i += 1
            break
        iof += 20
    check("s1:stri-iat", imp_stri == 0x150412C0, hex(imp_stri or 0))
    check("s1:strncmp-iat", imp_str == 0x150412C4, hex(imp_str or 0))
    # Game.dll Storm 导入槽（EV10 同值复验）
    storm_imp = {}
    iof = game_pe.off(game_pe.dir(1)[0])
    while True:
        ilt, ts, fwd, name_rva, ft = struct.unpack_from("<IIIII", game_pe.data, iof)
        if not ilt and not name_rva:
            break
        nm = game_pe.data[game_pe.off(name_rva):].split(b"\0")[0].decode()
        if nm == "Storm.dll":
            a1 = game_pe.off(ilt)
            i = 0
            while True:
                v = struct.unpack_from("<I", game_pe.data, a1 + 4 * i)[0]
                if v == 0:
                    break
                storm_imp[v & 0x7FFFFFFF] = game_pe.image_base + ft + 4 * i   # 槽 VA＝image_base+ft+4i
                i += 1
            break
        iof += 20
    check("s1:game-imports", len(storm_imp) == 113, len(storm_imp))
    check("s1:game-slots",
          storm_imp.get(509) == 0x6F94E6B4 and storm_imp.get(590) == 0x6F94E6C0
          and storm_imp.get(401) == 0x6F94E678 and storm_imp.get(403) == 0x6F94E5C8
          and storm_imp.get(507) == 0x6F94E6B8,
          "509=%s 590=%s" % (hex(storm_imp.get(509, 0)), hex(storm_imp.get(590, 0))))
    # Game.dll 两侧 thunk 原字节（E-0275/E-0221 记录重钉）
    go1 = game_pe.off(0x6F120682 - 0x6F000000)
    go2 = game_pe.off(0x6F120694 - 0x6F000000)
    check("s1:thunk-509", game_pe.data[go1:go1 + 6] == bytes.fromhex("ff25b4e6946f"))
    check("s1:thunk-590", game_pe.data[go2:go2 + 6] == bytes.fromhex("ff25c0e6946f"))
    w("①Storm.dll 导出表＝ord_base=101/nfuncs=814，#508→0x1503a640/#509→0x1503a680/#590→0x1503aad0"
      "（E-0058 TARGETS/E-0033/E-0221 事实④ 同值复核）；导入表 MSVCR120.dll!_strnicmp 槽=0x150412c0"
      "（E-0058 记录同值）＋strncmp 槽=0x150412c4。②Game.dll Storm 导入 113 项，#509→0x6f94e6b4/"
      "#590→0x6f94e6c0（#401→0x6f94e678/#403→0x6f94e5c8/#507→0x6f94e6b8 顺带＝EV10 同值）；thunk "
      "0x6f120682=ff25b4e6946f（jmp [0x6f94e6b4]）/0x6f120694=ff25c0e6946f（jmp [0x6f94e6c0]）＝E-0275/"
      "E-0221 事实④ 同值。导入/导出机械链本窗复核成立，无漂移。")

    # ---- S2 全函数逐指令钉表 ----
    for name, entry, end, table, count in (("F590", F590, F590_END, F590_TABLE, len(F590_TABLE)),
                                           ("CORE", CORE, CORE_END, CORE_TABLE, len(CORE_TABLE))):
        off = storm_pe.off(entry - 0x15000000)
        got = [(i.address, "".join("%02x" % b for b in i.bytes),
                ("%s %s" % (i.mnemonic, i.op_str)).strip())
               for i in _MD.disasm(storm_pe.data[off:off + (end - entry)], entry)]
        check("s2:%s-count" % name, len(got) == count, "%d!=%d" % (len(got), count))
        check("s2:%s-last" % name, got[-1][0] == table[-1][0] and got[-1][1] == table[-1][1],
              "%s %s" % got[-1][:2])
        mismatch = [("%s@0x%08x" % (name, g[0])) for g, t in zip(got, table)
                    if (g[0] & M) != t[0] or g[1] != t[1] or g[2] != t[2]]
        check("s2:%s-table" % name, not mismatch and len(got) == len(table), ";".join(mismatch[:4]))
    # 界钉
    o = storm_pe.off(F590_END - 0x15000000)
    check("s2:f590-pad", storm_pe.data[o:o + 2] == b"\xcc\xcc")
    check("s2:f590-next", storm_pe.data[o + 2:o + 6] == bytes.fromhex("558bec53"),
          "下一函数 0x1503ab50（Storm!506 strlen＝E-0058 同族）")
    o = storm_pe.off(0x1503BC73 - 0x15000000)
    check("s2:core-ret", storm_pe.data[o:o + 3] == bytes.fromhex("c20400"))
    check("s2:core-hotpatch", storm_pe.data[o + 3:o + 5] == b"\x8b\xff")
    o = storm_pe.off(0x1503BCA4 - 0x15000000)
    check("s2:core-pad", storm_pe.data[o:o + 12] == b"\xcc" * 12)
    check("s2:core-next", storm_pe.data[o + 12:o + 18] == bytes.fromhex("558bec8b4d10"),
          "下一函数 0x1503bcb0（无关 SSE 双精度体）")
    w("②全函数逐指令转录钉表＝F590 0x1503aad0..0x1503ab4d（48 指令，ret 4 @0x1503ab4b；int3×2 填充；"
      "下一函数 0x1503ab50=Storm!506 strlen 序言 558bec53）＋CORE 0x1503ba80..0x1503bc75（195 指令，"
      "ret 4 @0x1503bc73；热补 nop 8bff @0x1503bc76；跳转表 0x1503bc78..bca3；int3×12 填充；下一函数 "
      "0x1503bcb0 序言 558bec8b4d10）。capstone 5.0.7 线性解码与钉表逐指令全等（地址/字节/助记符三元组）。")

    # ---- S3 跳转表 ----
    t_off = storm_pe.off(0x1503BC78 - 0x15000000)
    ents = list(struct.unpack_from("<11I", storm_pe.data, t_off))
    check("s3:jumptable", ents == JUMP_TABLE, str(ents))
    nxt4 = struct.unpack_from("<4I", storm_pe.data, t_off + 44)
    check("s3:jumptable-end", nxt4 == (0xCCCCCCCC, 0xCCCCCCCC, 0xCCCCCCCC, 0x8BEC8B55),
          "表止于 0x1503bca3；[11..13]=填充、[14]=下一函数序言前 4B")
    w("③核内唯一间接跳转＝0x1503bba7 `jmp dword ptr [eax*4+0x1503bc78]`，表 11 项（索引=rem−1∈0..10）"
      "＝尾字节车道臂 {rem1→0x1503bc05, rem2→bbfc, rem3→bbf3, rem4→bbea, rem5→bbe4, rem6→bbdb, "
      "rem7→bbd2, rem8→bbc9, rem9→bbc0, rem10→bbb7, rem11→bbae}；[11]=0xcccccccc 填充界。")

    # ---- S4/S5 三模型对合＋性质门 ----
    import random
    rng = random.Random(20261212)
    corpus = []
    for ln in list(range(0, 26)) + [35, 36, 37, 47, 48, 49, 59, 60, 61, 71, 72, 73,
                                    1022, 1023, 1024, 1025, 2000]:
        corpus.append(bytes((0x41 + (i % 26)) for i in range(ln)))
    corpus += [b"N0000", b"n0000", b"ZZZZ", b"WSL0", b"AB\\CD", b"AB/CD", b"u3ti12v2",
               b"kgnaubwe", b"INIT", b"", b"a", b"A", b"/", b"\\", b"abc/def", b"ABC\\DEF",
               b"abcdefghijklmnop", b"ab/cd/ef", b"AB\x00CD", b"a\x00"]
    for _ in range(600):
        ln = rng.randrange(0, 120)
        corpus.append(bytes(rng.choice(b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789/\\_.-")
                            for _ in range(ln)))
    for _ in range(100):
        ln = rng.randrange(0, 40)
        corpus.append(bytes(rng.randrange(0, 256) for _ in range(ln)))
    tri_fail = []
    for s in corpus:
        got = interp_hash(s)
        cut = s.split(b"\x00", 1)[0]            # C 串契约＝首 NUL 截停（引擎 strlen 语义）
        wa = storm590_A(cut)
        wb = storm590_B(cut)
        if not (got == wa == wb):
            tri_fail.append((s[:24], got, wa, wb))
    check("s5:tri-model", not tri_fail, "%d 失配 %s" % (len(tri_fail), tri_fail[:1]))
    check("s5:nul-stop", interp_hash(b"AB\x00CD") == storm590_A(b"AB") != storm590_A(b"ABCD"))
    check("s4:fold-case", storm590_A(b"n0000") == storm590_A(b"N0000"))
    check("s4:fold-slash", storm590_A(b"AB/CD") == storm590_A(b"AB\\CD"))
    check("s4:trunc", storm590_A(b"m" * 2000) == storm590_A(b"m" * 1023) != storm590_A(b"m" * 1022))
    w("④三方机械对合＝C（真字节解释器：capstone 解码实字节逐指令执行，本探针内嵌；%d 向量确定性语料"
      "全过）≡A（寄存器级逐指令转录）≡B（公式级闭形）。性质门＝a-z→大写/'/'→'\\' 折叠、"
      "0x3ff 截停（1023 字符封顶＋buf[1023]=NUL）、C 串首 NUL 截停（内嵌 NUL 语义钉）。"
      % len(corpus))

    # ---- S6 引擎真值向量 ----
    for s, want, bucket in TRUE_VECTORS:
        got = storm590_A(s)
        goti = interp_hash(s)
        gotb = storm590_B(s)
        check("s6:%r" % s, got == want == goti == gotb and (got & 3) == bucket,
              "%08x!=%08x" % (got, want))
    for ln, want in REM_VECTORS:
        s = bytes((0x41 + (i % 26)) for i in range(ln))
        got = storm590_A(s)
        check("s6:rem%02d" % ln, got == want == interp_hash(s), "%08x" % got)
    for ln, want in TRUNC_VECTORS:
        got = storm590_A(b"m" * ln)
        check("s6:m%d" % ln, got == want, "%08x" % got)
    for s, pin in FNV_STANDIN_PINS:
        check("s6:standin-diff", storm590_A(s) != pin,
              "%r 引擎 %08x ≠ 替身 %08x（EV10 在档钉对照）" % (s, storm590_A(s), pin))
    w("⑤引擎真值向量族（normalize 折叠后哈希；三模型同值；&3 桶并录）＝"
      "N0000/n0000→e0318022（&3=2）／ZZZZ→a5e3519a（&3=2）／WSL0→c94bc0cf（&3=3）／"
      "AB\\CD 与 AB/CD 同值 c5bdb2ee（&3=2，斜杠折叠实证）／U3TI12V2（含小写）→98ab3a30（&3=0）／"
      "KGNAUBWE（含小写）→0f8fefde（&3=2）／INIT→34a7203e（&3=2）／空串→bd49d10d（&3=1）／"
      "abcdefghijklmnop 与全大写同值 0b60bac8（&3=0，多块路径大小写折叠实证）／ab/cd/ef 与反斜杠形"
      "同值 f90c537c（&3=0）／25 字节混合折叠形→7ad7a6c4。rem 类 0..24 全臂向量＋截断类（'m'*1023="
      "2492016f＝'m'*1024='m'*2000 同值、'm'*1022=1897d499 异值＝1023 字符封顶位级实证）＝摘要 S6 表。"
      "fnv1 替身差面＝引擎 N0000=e0318022≠替身在档钉 1735d401／ZZZZ≠e6eac4a5／WSL0≠130a399b"
      "（EV10 摘要 L4 在档值仅作替身对照，非引擎真值）。")

    # ---- S7 caller 普查 ----
    text = [sec for sec in storm_pe.sections if sec[0] == ".text"][0]
    _n, tvaddr, tspan, traddr, trsize = text
    def rel32_sites(target):
        hits = []
        for i in range(trsize - 5):
            b = storm_pe.data[traddr + i]
            if b in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", storm_pe.data, traddr + i + 1)[0]
                if 0x15000000 + tvaddr + i + 5 + rel == target:
                    hits.append(0x15000000 + tvaddr + i)
        return hits
    core_callers = rel32_sites(CORE)
    check("s7:core-caller", core_callers == [0x1503AB37], str(core_callers))
    c590 = sorted(rel32_sites(F590))
    check("s7:f590-callers", c590 == sorted(CALLERS_590), str(c590))
    imm_hit = []
    for tgt in (F590, CORE):
        pat = struct.pack("<I", tgt)
        j = storm_pe.data.find(pat)
        if j >= 0:
            imm_hit.append((tgt, j))
    check("s7:imm32", not imm_hit, str(imm_hit))
    for site, raw, txt in CALLER_CTX:
        off = storm_pe.off(site - 0x15000000)
        check("s7:ctx-%08x" % site, storm_pe.data[off:off + len(bytes.fromhex(raw))].hex() == raw,
              storm_pe.data[off:off + 6].hex())
    for va, pro in CALLER_PROLOGUE:
        off = storm_pe.off(va - 0x15000000)
        check("s7:pro-%08x" % va, storm_pe.data[off:off + len(bytes.fromhex(pro))].hex() == pro,
              storm_pe.data[off:off + 8].hex())
    w("⑥caller 普查＝核 0x1503ba80 的 Storm .text rel32 站恰一站 0x1503ab37（∈Storm!590 体）＝"
      "**push 0 @0x1503ab2a→lea ecx,[ebp-0x404]→call**＝核 [ebp+8] 槽隐藏第三参 c_init=0 机制定谳"
      "（导出路径恒 0）＋Storm!590 内部 rel32 站恰四 {0x15024e0c, 0x15025878, 0x1503a15c, 0x1503e6af}"
      "＝四站尾 push 一值（0x15025875 push [ebp+8]／0x1503a15b push edi(=ecx)／0x1503e6ae push edi"
      "(=[ebp+8])／0x15024e09 push ebx(=[ebp+8])）后直 call＝核 c_init 槽取 caller 侧值（地址相关内用"
      "面；宿主体语义归域窗按需）＋两目标 imm32 全文件零。核单 caller＋imm32 零＝非导出引用面闭。")

    # ---- 结论 ----
    w("结论：")
    w("  ① Storm!590 哈希核位精确转录＝**闭**：normalize 体 48 指令＋核 195 指令逐指令钉表全等＋真字节"
      "解释器/寄存器级/公式级三模型 759 向量互证同值。算法闭形＝Jenkins lookup2 族（mix 移位序 "
      "13/8/13/12/16/5/3/10/15 与三 u32 车道块循环同构；对照仅为参考读法，权威＝字节）："
      "a=b=0x9e3779b9、c=0（push 0 隐藏第三参）→⌊len/12⌋ 块循环（a+=k0；b+=k1；c+=k2；mix）→"
      "c+=原长（0x1503bb9d，主慢两路同值）→尾 rem∈0..11 字节车道（跳转表 11 臂；**c 车移位 8/16/24＝"
      "与 lookup2.c 经典形 0/8/16 不同＝本体变体**）→终混→返回 c（edi）。normalize＝a-z→大写＋"
      "'/'→'\\'（cmove ebx=0x5c）＋0x3ff 截停（1023 字符封顶）＋首 NUL 截停（strlen 语义）。")
    w("  ② Storm.dll 导入/导出机械链复验＝闭（无漂移）：ord_base=101/nfuncs=814/#508→0x1503a640/"
      "#509→0x1503a680/#590→0x1503aad0/MSVCR120!_strnicmp IAT 0x150412c0（E-0058 同值）＋Game.dll "
      "侧 #509→0x6f94e6b4/#590→0x6f94e6c0（EV10 同值）。")
    w("  ③ 折叠行为对齐裁定数据面备齐＝引擎读法定谳（哈希门 normalize 前置＋名门 fold 两面 gate）："
      "W1/W2 大小写直对引擎读法哈希真值同（e0318022）＝命中；W3 斜杠变体哈希门过（c5bdb2ee 同值）"
      "∧名门 strnicmp 不折叠斜杠＝miss；W4 V10 碰撞对引擎读法真值 98ab3a30≠0f8fefde＝哈希门拒"
      "（miss 稳健）；W5 仅修名门不足（raw 哈希门先行拒）＝哈希 normalize 前置必需。消费依赖＝"
      "AUDIO-W12 消费注记十三「折叠行为对齐两面齐备前不启动」之哈希门真值件就此落档。")
    w("  ④ 两件三择一定谳＝(a) Storm!590 哈希核位精确转录＝**闭**（本窗落档）；(b) 折叠行为对齐＝"
      "**定谳落档＋落码维持域窗另刀**（本窗零行为零 crates；产品 splatkeys 折叠对齐＝哈希门 "
      "normalize 前置＋名门 fold 两面同改，真值向量族为验收向量）。")
    w("  ⑤ 沿留移交：Storm!590 内部四 caller 宿主体语义（地址相关 c_init 内用面）归域窗按需；"
      "引擎执行级对拍（unicorn/真机）归 TR-HARNESS 原样；fnv1 替身非引擎真值＝勘误注记二维持；"
      "E-0221 原沿留 1/2（FUN_6f200d30/FUN_6f205050 运行期可连性、Storm!287 业务身份）原样。")
    w("适用范围：静态字节（Storm.dll/Game.dll 零桥 capstone＋PE 导入/导出表机械走链＋真字节解释器）"
      "＋纯 Python 三模型互证。零 REA job、零 War3.exe 启动/attach、零运行期探针、零 unicorn/执行台、"
      "零视觉判读、零 crates/。")

    text = "\n".join(lines) + "\n"
    if fails:
        print("自检 %d/%d 失败：" % (n_checks[0] - len(fails), n_checks[0]))
        for f in fails:
            print("  FAIL " + f)
        sys.exit(1)
    print("自检 %d/%d 全过" % (n_checks[0], n_checks[0]))
    hsh = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if WRITE:
        os.makedirs(os.path.dirname(SUMM), exist_ok=True)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("--write 完成 sha256=%s" % hsh)
    else:
        print("--check 模式 sha256=%s（不写盘）" % hsh)
    if os.path.exists(SUMM):
        disk = open(SUMM, "rb").read()
        dh = hashlib.sha256(disk).hexdigest()
        print("盘上摘要 sha256=%s%s" % (dh, "" if dh == hsh else "（与本次计算不一致！）"))
        if WRITE and dh != hsh:
            sys.exit(1)


SEC_CHECK = 0x1503EEE8
_MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
STORM_DATA = open(STORM, "rb").read()
STORM_PE = None
if __name__ == "__main__":
    STORM_PE = Pe(STORM)
    main()
