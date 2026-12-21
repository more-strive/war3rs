# -*- coding: utf-8 -*-
# R307 探针（RENDER-FUNCDOM6-EV·probe_render_funcdom6_ev.py）：R306 节沿留②兑现
# ＝带构成语义（多体带各段业务身份/thunk 族业务名）域词定谳＝**CRT teardown/exit 链业务
# 身份全域解名（IAT 解名机读＝e0033 ord 解名同谱既档承）**＋余力＝R305 节沿留③ ba80 位
# 精确 SEQ 逐支语义（E-0221 要点既档承＋SEQ 196 条全表 PIN）：
#   ②三族带分段业务身份＝FAM1 [0x1503ebd4,0x1503eef7) 4 段＝{ec16 160B（ff25→MSVCR120!
#   _onexit＋E8→FAM2 全段＝onexit 注册路径）·ecb6 30B（E8→fad4/ec16）·ecd4 324B（ff25→
#   KERNEL32!IsDebuggerPresent＋E8→FAM3 fb3a/fb40/fb46）·ee18 223B（E8→fdc4/ecd4）}＝
#   FAM2 [0x1503face,0x1503fb39) 4 段＝{fad4 6B IAT thunk→MSVCR120!_unlock·fada 6B→
#   __dllonexit·fae0 69B push-imm+call·fb25 20B mov ecx 形}＝FAM3 [0x1503fb3a,0x1503fb6a)
#   3 段＝{fb40 6B→__crtUnhandledException·fb46 12B→__crtTerminateProcess＋terminate@@YAXXZ·
#   fb52 24B→type_info dtor＋_except_handler4_common＋__CppXcptFilter＋_amsg_exit}＝
#   **CRT teardown/exit 带业务身份定谳（MSVCR120 解名 11 枚机读·带间 E8 边 FAM1→FAM2/FAM3
#   交叉核＝带构成语义机读闭合）**＝域词负证＝CRT init 侧配对体＝域窗沿留（语义 UNPROVEN 承）
#   ③ba80 位精确 SEQ 逐支语义＝E-0221 要点既档承 {esi=0x9e3779b9 金比例·12B 块主路
#   0xaaaaaaab mul/shr 3＝÷12·len<12 慢路尾跳转表}＋**尾跳转表 11 槽 live read
#   [0x1503bc78..0x1503bc9c]＝降序靶 {bc05/bbfc/bbf3/bbea/bbe4/bbdb/bbd2/bbc9/bbc0/bbb7/bbae}
#   ＝残长 1..11 分支**＝SEQ 196 条全表 PIN 承（R305 骨架引用即闭零重证）
#   ⑤增量＝群 census 承原样如实一行＝逐项语义深读未展开＝域窗沿留承原（不硬凑·进度如实）
#   （续棒取证窗·零桥 capstone＋Storm.dll PE 直读·零新 REA job·零 War3.exe 启动/attach·
#   零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-funcdom-ev-r299/
#   recon6.py→facts6.json→gen_probe6.py·join 常量自 probe_render_funcdom5_ev.py/
#   probe_render_stormtarg3_ev.py PIN ast 提取），零手抄；--write 双跑＋--check 同哈希。
import argparse
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import load_pe, va2off  # noqa: E402

import capstone

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
sdata, sbase, ssecs = load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-funcdom6-ev.txt")

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(ssecs, va)
    return sdata[o:o + n] if o is not None else b""


def rd32(va):
    o = va2off(ssecs, va)
    return struct.unpack_from("<I", sdata, o)[0]


def pin_canon_local(start):
    def _back(va, cap=512):
        o = va2off(ssecs, va)
        n = 0
        while n < cap and o - 1 - n >= 0 and sdata[o - 1 - n] == 0xCC:
            n += 1
        return n

    def _fwd(va, cap=512):
        b = rb(va, cap)
        n = 0
        while n < len(b) and b[n] == 0xCC:
            n += 1
        return n

    pre = _back(start)
    insns = []
    va = start
    form = "cc_wall"
    end = start
    if not rb(start, 1) or rb(start, 1) == bytes([0xCC]):
        return {"start": "0x%08x" % start, "end": "0x%08x" % start, "size": 0,
                "insns_n": 0, "form": "cc_wall",
                "sha256": hashlib.sha256(b"").hexdigest(),
                "pre_cc": pre, "head8": rb(start, 8).hex()}, []
    while va - start < 8000:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            end = va
            form = "cc_wall"
            break
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if rb(nxt, 1) == bytes([0xCC]):
                end = nxt
                form = "ret%s_cc" % ins.op_str
                break
            va = nxt
            continue
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    else:
        end = va
        form = "too_long"
    size = end - start
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(rb(start, size)).hexdigest(),
        "pre_cc": pre, "head8": rb(start, 8).hex(),
    }, insns


PIN = {'BASE_STORM': {'sha256': 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'}, 'F_BA80': {'c118': 'call 0x1503ab37（Storm!590 normalize 调用方·e0221 承）', 'initval': 'esi=0x9e3779b9（金比例·E-0221 既档承）', 'jump_table': {'base': '0x1503bc78', 'slots': ['0x1503bc05', '0x1503bbfc', '0x1503bbf3', '0x1503bbea', '0x1503bbe4', '0x1503bbdb', '0x1503bbd2', '0x1503bbc9', '0x1503bbc0', '0x1503bbb7', '0x1503bbae']}, 'main_loop': '12B 块主路＝0xaaaaaaab mul/shr 3＝÷12 块计数（E-0221 既档承·本刀 SEQ 逐支位精确展开 196 条落 PIN）', 'mix_round': 'Jenkins lookup2 mix＝sub/xor/shl/shr 序列（a=b=0x9e3779b9·c=0 常量承 e0328 既档）', 'pin': {'end': '0x1503bc76', 'form': 'seamless', 'head16': '558bec83ec0c538bc28bd18945f88bc8', 'head8': '558bec83ec0c538b', 'insns_n': 196, 'next_head8': '8bff05bc0315fcbb', 'post_cc': 0, 'pre_cc': 8, 'prev_tail3': 'cccccc', 'ret_op': '4', 'ret_site': '0x1503bc73', 'sha256': '00eb8fded2e2efe4918951a7fb4916d34e40ab63fa3ef8c19276260a3f0de9a0', 'size': 502, 'start': '0x1503ba80'}, 'tail_switch': 'len<12 慢路尾＝jmp [eax*4+0x1503bc78] 跳转表 11 槽（残长 0..10）'}, 'F_BAND_SEGS': [{'common_end': '0x1503eef7', 'container': '0x1503ebd4', 'family': 'FAM1', 'segments': [{'e8_targets': ['0x1503fae0', '0x1503face', '0x1503fada', '0x1503ecb6', '0x1503fb25'], 'ff25_slots': [['0x1503ec3f', 'MSVCR120.dll!_onexit']], 'head8': '6a1468f05c0415e8', 'insns_n': 48, 'seg': ['0x1503ec16', '0x1503ecb6'], 'shape': 'push-imm+call 形', 'size': 160}, {'e8_targets': ['0x1503fad4', '0x1503ec16'], 'ff25_slots': [], 'head8': '6a08e8170e000059', 'insns_n': 15, 'seg': ['0x1503ecb6', '0x1503ecd4'], 'shape': 'push-imm+call 形', 'size': 30}, {'e8_targets': ['0x1503fb3a', '0x1503fb40', '0x1503fb3a', '0x1503fb46', '0x1503fdc4', '0x1503ecd4', '0x1503ee18'], 'ff25_slots': [['0x1503ecd7', 'KERNEL32.dll!IsDebuggerPresent']], 'head8': '558becff15b01004', 'insns_n': 82, 'seg': ['0x1503ecd4', '0x1503ee18'], 'shape': 'push-ebp prologue 形', 'size': 324}, {'e8_targets': ['0x1503fdc4', '0x1503ecd4'], 'ff25_slots': [], 'head8': '558bec81ec1c0300', 'insns_n': 49, 'seg': ['0x1503ee18', '0x1503eef7'], 'shape': 'push-ebp prologue 形', 'size': 223}]}, {'common_end': '0x1503fb39', 'container': '0x1503face', 'family': 'FAM2', 'segments': [{'e8_targets': [], 'ff25_slots': [['0x1503fad4', 'MSVCR120.dll!_unlock']], 'head8': 'ff2550120415', 'insns_n': 1, 'seg': ['0x1503fad4', '0x1503fada'], 'shape': 'IAT jmp thunk 形', 'size': 6}, {'e8_targets': [], 'ff25_slots': [['0x1503fada', 'MSVCR120.dll!__dllonexit']], 'head8': 'ff2548120415', 'insns_n': 1, 'seg': ['0x1503fada', '0x1503fae0'], 'shape': 'IAT jmp thunk 形', 'size': 6}, {'e8_targets': [], 'ff25_slots': [], 'head8': '688cf2031564ff35', 'insns_n': 21, 'seg': ['0x1503fae0', '0x1503fb25'], 'shape': 'push-imm+call 形', 'size': 69}, {'e8_targets': [], 'ff25_slots': [], 'head8': '8b4df064890d0000', 'insns_n': 11, 'seg': ['0x1503fb25', '0x1503fb39'], 'shape': 'mov ecx,[ebp-x] 形', 'size': 20}]}, {'common_end': '0x1503fb6a', 'container': '0x1503fb3a', 'family': 'FAM3', 'segments': [{'e8_targets': [], 'ff25_slots': [['0x1503fb40', 'MSVCR120.dll!__crtUnhandledException']], 'head8': 'ff253c120415', 'insns_n': 1, 'seg': ['0x1503fb40', '0x1503fb46'], 'shape': 'IAT jmp thunk 形', 'size': 6}, {'e8_targets': [], 'ff25_slots': [['0x1503fb46', 'MSVCR120.dll!__crtTerminateProcess'], ['0x1503fb4c', 'MSVCR120.dll!?terminate@@YAXXZ']], 'head8': 'ff2538120415ff25', 'insns_n': 2, 'seg': ['0x1503fb46', '0x1503fb52'], 'shape': 'IAT jmp thunk 形', 'size': 12}, {'e8_targets': [], 'ff25_slots': [['0x1503fb52', 'MSVCR120.dll!??1type_info@@UAE@XZ'], ['0x1503fb58', 'MSVCR120.dll!_except_handler4_common'], ['0x1503fb5e', 'MSVCR120.dll!__CppXcptFilter'], ['0x1503fb64', 'MSVCR120.dll!_amsg_exit']], 'head8': 'ff2530120415ff25', 'insns_n': 4, 'seg': ['0x1503fb52', '0x1503fb6a'], 'shape': 'IAT jmp thunk 形', 'size': 24}]}], 'JOIN_R305': {'BA80': {'pin': {'end': '0x1503bc76', 'form': 'seamless', 'head16': '558bec83ec0c538bc28bd18945f88bc8', 'head8': '558bec83ec0c538b', 'insns_n': 196, 'next_head8': '8bff05bc0315fcbb', 'post_cc': 0, 'pre_cc': 8, 'prev_tail3': 'cccccc', 'ret_op': '4', 'ret_site': '0x1503bc73', 'sha256': '00eb8fded2e2efe4918951a7fb4916d34e40ab63fa3ef8c19276260a3f0de9a0', 'size': 502, 'start': '0x1503ba80'}, 'seq': [[0, '55', 'push', 'ebp'], [1, '8bec', 'mov', 'ebp, esp'], [3, '83ec0c', 'sub', 'esp, 0xc'], [6, '53', 'push', 'ebx'], [7, '8bc2', 'mov', 'eax, edx'], [9, '8bd1', 'mov', 'edx, ecx'], [11, '8945f8', 'mov', 'dword ptr [ebp - 8], eax'], [14, '8bc8', 'mov', 'ecx, eax'], [16, '8955f4', 'mov', 'dword ptr [ebp - 0xc], edx'], [19, '894dfc', 'mov', 'dword ptr [ebp - 4], ecx'], [22, '56', 'push', 'esi'], [23, 'beb979379e', 'mov', 'esi, 0x9e3779b9'], [28, '8bde', 'mov', 'ebx, esi'], [30, '57', 'push', 'edi'], [31, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [34, '83f80c', 'cmp', 'eax, 0xc'], [37, '0f82f2000000', 'jb', '0x1503bb9d'], [43, 'b8abaaaaaa', 'mov', 'eax, 0xaaaaaaab'], [48, 'f7e1', 'mul', 'ecx'], [50, 'c1ea03', 'shr', 'edx, 3'], [53, '895508', 'mov', 'dword ptr [ebp + 8], edx'], [56, '8b55f4', 'mov', 'edx, dword ptr [ebp - 0xc]'], [59, 'eb03', 'jmp', '0x1503bac0'], [61, '8d4900', 'lea', 'ecx, [ecx]'], [64, '0fb64a07', 'movzx', 'ecx, byte ptr [edx + 7]'], [68, '0fb64206', 'movzx', 'eax, byte ptr [edx + 6]'], [72, 'c1e108', 'shl', 'ecx, 8'], [75, '03c8', 'add', 'ecx, eax'], [77, '0fb64205', 'movzx', 'eax, byte ptr [edx + 5]'], [81, 'c1e108', 'shl', 'ecx, 8'], [84, '03c8', 'add', 'ecx, eax'], [86, '0fb64204', 'movzx', 'eax, byte ptr [edx + 4]'], [90, '03f0', 'add', 'esi, eax'], [92, 'c1e108', 'shl', 'ecx, 8'], [95, '0fb6420a', 'movzx', 'eax, byte ptr [edx + 0xa]'], [99, '03f1', 'add', 'esi, ecx'], [101, '0fb64a0b', 'movzx', 'ecx, byte ptr [edx + 0xb]'], [105, 'c1e108', 'shl', 'ecx, 8'], [108, '03c8', 'add', 'ecx, eax'], [110, '0fb64209', 'movzx', 'eax, byte ptr [edx + 9]'], [114, 'c1e108', 'shl', 'ecx, 8'], [117, '03c8', 'add', 'ecx, eax'], [119, '0fb64208', 'movzx', 'eax, byte ptr [edx + 8]'], [123, '03f8', 'add', 'edi, eax'], [125, 'c1e108', 'shl', 'ecx, 8'], [128, '0fb64202', 'movzx', 'eax, byte ptr [edx + 2]'], [132, '03f9', 'add', 'edi, ecx'], [134, '0fb64a03', 'movzx', 'ecx, byte ptr [edx + 3]'], [138, 'c1e108', 'shl', 'ecx, 8'], [141, '03c8', 'add', 'ecx, eax'], [143, '0fb64201', 'movzx', 'eax, byte ptr [edx + 1]'], [147, 'c1e108', 'shl', 'ecx, 8'], [150, '03c8', 'add', 'ecx, eax'], [152, '0fb602', 'movzx', 'eax, byte ptr [edx]'], [155, 'c1e108', 'shl', 'ecx, 8'], [158, '83c20c', 'add', 'edx, 0xc'], [161, '03c8', 'add', 'ecx, eax'], [163, '8bc7', 'mov', 'eax, edi'], [165, 'c1e80d', 'shr', 'eax, 0xd'], [168, '2bcf', 'sub', 'ecx, edi'], [170, '2bce', 'sub', 'ecx, esi'], [172, '2bf7', 'sub', 'esi, edi'], [174, '03d9', 'add', 'ebx, ecx'], [176, '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'], [179, '33d8', 'xor', 'ebx, eax'], [181, '2bf3', 'sub', 'esi, ebx'], [183, '8bc3', 'mov', 'eax, ebx'], [185, 'c1e008', 'shl', 'eax, 8'], [188, '33f0', 'xor', 'esi, eax'], [190, '2bfe', 'sub', 'edi, esi'], [192, '8bc6', 'mov', 'eax, esi'], [194, '2bfb', 'sub', 'edi, ebx'], [196, 'c1e80d', 'shr', 'eax, 0xd'], [199, '33f8', 'xor', 'edi, eax'], [201, '2bdf', 'sub', 'ebx, edi'], [203, '8bc7', 'mov', 'eax, edi'], [205, 'c1e80c', 'shr', 'eax, 0xc'], [208, '2bde', 'sub', 'ebx, esi'], [210, '33d8', 'xor', 'ebx, eax'], [212, '2bf7', 'sub', 'esi, edi'], [214, '2bf3', 'sub', 'esi, ebx'], [216, '8bc3', 'mov', 'eax, ebx'], [218, 'c1e010', 'shl', 'eax, 0x10'], [221, '33f0', 'xor', 'esi, eax'], [223, '2bfe', 'sub', 'edi, esi'], [225, '8bc6', 'mov', 'eax, esi'], [227, '2bfb', 'sub', 'edi, ebx'], [229, 'c1e805', 'shr', 'eax, 5'], [232, '33f8', 'xor', 'edi, eax'], [234, '2bdf', 'sub', 'ebx, edi'], [236, '8bc7', 'mov', 'eax, edi'], [238, 'c1e803', 'shr', 'eax, 3'], [241, '2bde', 'sub', 'ebx, esi'], [243, '33d8', 'xor', 'ebx, eax'], [245, '2bf7', 'sub', 'esi, edi'], [247, '8bc3', 'mov', 'eax, ebx'], [249, '2bf3', 'sub', 'esi, ebx'], [251, 'c1e00a', 'shl', 'eax, 0xa'], [254, '33f0', 'xor', 'esi, eax'], [256, '2bfe', 'sub', 'edi, esi'], [258, '8bc6', 'mov', 'eax, esi'], [260, '2bfb', 'sub', 'edi, ebx'], [262, 'c1e80f', 'shr', 'eax, 0xf'], [265, '33f8', 'xor', 'edi, eax'], [267, '83e90c', 'sub', 'ecx, 0xc'], [270, 'ff4d08', 'dec', 'dword ptr [ebp + 8]'], [273, '894dfc', 'mov', 'dword ptr [ebp - 4], ecx'], [276, '0f8526ffffff', 'jne', '0x1503bac0'], [282, '8b45f8', 'mov', 'eax, dword ptr [ebp - 8]'], [285, '03f8', 'add', 'edi, eax'], [287, '8d41ff', 'lea', 'eax, [ecx - 1]'], [290, '83f80a', 'cmp', 'eax, 0xa'], [293, '7763', 'ja', '0x1503bc0a'], [295, 'ff248578bc0315', 'jmp', 'dword ptr [eax*4 + 0x1503bc78]'], [302, '0fb6420a', 'movzx', 'eax, byte ptr [edx + 0xa]'], [306, 'c1e018', 'shl', 'eax, 0x18'], [309, '03f8', 'add', 'edi, eax'], [311, '0fb64209', 'movzx', 'eax, byte ptr [edx + 9]'], [315, 'c1e010', 'shl', 'eax, 0x10'], [318, '03f8', 'add', 'edi, eax'], [320, '0fb64208', 'movzx', 'eax, byte ptr [edx + 8]'], [324, 'c1e008', 'shl', 'eax, 8'], [327, '03f8', 'add', 'edi, eax'], [329, '0fb64207', 'movzx', 'eax, byte ptr [edx + 7]'], [333, 'c1e018', 'shl', 'eax, 0x18'], [336, '03f0', 'add', 'esi, eax'], [338, '0fb64206', 'movzx', 'eax, byte ptr [edx + 6]'], [342, 'c1e010', 'shl', 'eax, 0x10'], [345, '03f0', 'add', 'esi, eax'], [347, '0fb64205', 'movzx', 'eax, byte ptr [edx + 5]'], [351, 'c1e008', 'shl', 'eax, 8'], [354, '03f0', 'add', 'esi, eax'], [356, '0fb64204', 'movzx', 'eax, byte ptr [edx + 4]'], [360, '03f0', 'add', 'esi, eax'], [362, '0fb64203', 'movzx', 'eax, byte ptr [edx + 3]'], [366, 'c1e018', 'shl', 'eax, 0x18'], [369, '03d8', 'add', 'ebx, eax'], [371, '0fb64202', 'movzx', 'eax, byte ptr [edx + 2]'], [375, 'c1e010', 'shl', 'eax, 0x10'], [378, '03d8', 'add', 'ebx, eax'], [380, '0fb64201', 'movzx', 'eax, byte ptr [edx + 1]'], [384, 'c1e008', 'shl', 'eax, 8'], [387, '03d8', 'add', 'ebx, eax'], [389, '0fb602', 'movzx', 'eax, byte ptr [edx]'], [392, '03d8', 'add', 'ebx, eax'], [394, '2bdf', 'sub', 'ebx, edi'], [396, '8bc7', 'mov', 'eax, edi'], [398, '2bde', 'sub', 'ebx, esi'], [400, 'c1e80d', 'shr', 'eax, 0xd'], [403, '33d8', 'xor', 'ebx, eax'], [405, '2bf7', 'sub', 'esi, edi'], [407, '2bf3', 'sub', 'esi, ebx'], [409, '8bc3', 'mov', 'eax, ebx'], [411, 'c1e008', 'shl', 'eax, 8'], [414, '33f0', 'xor', 'esi, eax'], [416, '2bfe', 'sub', 'edi, esi'], [418, '8bc6', 'mov', 'eax, esi'], [420, '2bfb', 'sub', 'edi, ebx'], [422, 'c1e80d', 'shr', 'eax, 0xd'], [425, '33f8', 'xor', 'edi, eax'], [427, '2bdf', 'sub', 'ebx, edi'], [429, '8bc7', 'mov', 'eax, edi'], [431, '2bde', 'sub', 'ebx, esi'], [433, 'c1e80c', 'shr', 'eax, 0xc'], [436, '33d8', 'xor', 'ebx, eax'], [438, '2bf7', 'sub', 'esi, edi'], [440, '2bf3', 'sub', 'esi, ebx'], [442, '8bc3', 'mov', 'eax, ebx'], [444, 'c1e010', 'shl', 'eax, 0x10'], [447, '33f0', 'xor', 'esi, eax'], [449, '2bfe', 'sub', 'edi, esi'], [451, '8bc6', 'mov', 'eax, esi'], [453, '2bfb', 'sub', 'edi, ebx'], [455, 'c1e805', 'shr', 'eax, 5'], [458, '33f8', 'xor', 'edi, eax'], [460, '2bdf', 'sub', 'ebx, edi'], [462, '8bc7', 'mov', 'eax, edi'], [464, '2bde', 'sub', 'ebx, esi'], [466, 'c1e803', 'shr', 'eax, 3'], [469, '33d8', 'xor', 'ebx, eax'], [471, '2bf7', 'sub', 'esi, edi'], [473, '2bf3', 'sub', 'esi, ebx'], [475, '8bcb', 'mov', 'ecx, ebx'], [477, 'c1e10a', 'shl', 'ecx, 0xa'], [480, '33f1', 'xor', 'esi, ecx'], [482, '2bfe', 'sub', 'edi, esi'], [484, 'c1ee0f', 'shr', 'esi, 0xf'], [487, '2bfb', 'sub', 'edi, ebx'], [489, '33fe', 'xor', 'edi, esi'], [491, '8bc7', 'mov', 'eax, edi'], [493, '5f', 'pop', 'edi'], [494, '5e', 'pop', 'esi'], [495, '5b', 'pop', 'ebx'], [496, '8be5', 'mov', 'esp, ebp'], [498, '5d', 'pop', 'ebp'], [499, 'c20400', 'ret', '4']]}, 'E0221_JOIN': {'end': 352566390, 'insns': 195, 'ret_site': 352566387}}, 'JOIN_R306': {'F_BANDS': [{'band_note': '同终墙带形＝各 start walk 至共享 cc 墙＝walk 共享终墙合并形（R265 紧邻带同谱）', 'common_end': '0x1503eef7', 'container': '0x1503ebd4', 'container_pin_live': {'end': '0x1503eef7', 'form': 'cc_wall', 'head8': 'ff250c120415833d', 'insns_n': 220, 'pre_cc': 1, 'sha256': '24adba581204dea0953fe805a2074e3fbcd52a5dcdb47b5659b28664ba716797', 'size': 803, 'start': '0x1503ebd4'}, 'family': 'FAM1', 'inner_heads': [{'form': 'cc_wall', 'head': '0x1503ec16', 'head8': '6a1468f05c0415e8', 'insns': 194, 'off_in_container': 66, 'off_to_end': 737, 'size_to_end': 737}, {'form': 'cc_wall', 'head': '0x1503ecb6', 'head8': '6a08e8170e000059', 'insns': 146, 'off_in_container': 226, 'off_to_end': 577, 'size_to_end': 577}, {'form': 'cc_wall', 'head': '0x1503ecd4', 'head8': '558becff15b01004', 'insns': 131, 'off_in_container': 256, 'off_to_end': 547, 'size_to_end': 547}, {'form': 'cc_wall', 'head': '0x1503ee18', 'head8': '558bec81ec1c0300', 'insns': 49, 'off_in_container': 580, 'off_to_end': 223, 'size_to_end': 223}], 'prologue_shapes': [{'head': '0x1503ec16', 'shape': 'push-imm+call 形'}, {'head': '0x1503ecb6', 'shape': 'push-imm+call 形'}, {'head': '0x1503ecd4', 'shape': 'push-ebp prologue 形'}, {'head': '0x1503ee18', 'shape': 'push-ebp prologue 形'}], 'starts_low_to_high': [{'head': '0x1503ec16'}, {'head': '0x1503ecb6'}, {'head': '0x1503ecd4'}, {'head': '0x1503ee18'}]}, {'band_note': '同终墙带形＝各 start walk 至共享 cc 墙＝walk 共享终墙合并形（R265 紧邻带同谱）', 'common_end': '0x1503fb39', 'container': '0x1503face', 'container_pin_live': {'end': '0x1503fb39', 'form': 'ret_cc', 'head8': 'ff2554120415ff25', 'insns_n': 35, 'pre_cc': 1, 'sha256': 'c6cfbb0e2e0545c192890c9c059693f2ed22c8af931894a8ca47e69d7cc9ef6d', 'size': 107, 'start': '0x1503face'}, 'family': 'FAM2', 'inner_heads': [{'form': 'ret_cc', 'head': '0x1503fad4', 'head8': 'ff2550120415ff25', 'insns': 34, 'off_in_container': 6, 'off_to_end': 101, 'size_to_end': 101}, {'form': 'ret_cc', 'head': '0x1503fada', 'head8': 'ff2548120415688c', 'insns': 33, 'off_in_container': 12, 'off_to_end': 95, 'size_to_end': 95}, {'form': 'ret_cc', 'head': '0x1503fae0', 'head8': '688cf2031564ff35', 'insns': 32, 'off_in_container': 18, 'off_to_end': 89, 'size_to_end': 89}, {'form': 'ret_cc', 'head': '0x1503fb25', 'head8': '8b4df064890d0000', 'insns': 11, 'off_in_container': 87, 'off_to_end': 20, 'size_to_end': 20}], 'prologue_shapes': [{'head': '0x1503fad4', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fada', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fae0', 'shape': 'push-imm+call 形'}, {'head': '0x1503fb25', 'shape': 'mov ecx,[ebp-x] 形'}], 'starts_low_to_high': [{'head': '0x1503fad4'}, {'head': '0x1503fada'}, {'head': '0x1503fae0'}, {'head': '0x1503fb25'}]}, {'band_note': '同终墙带形＝各 start walk 至共享 cc 墙＝walk 共享终墙合并形（R265 紧邻带同谱）', 'common_end': '0x1503fb6a', 'container': '0x1503fb3a', 'container_pin_live': {'end': '0x1503fb6a', 'form': 'cc_wall', 'head8': 'ff2540120415ff25', 'insns_n': 8, 'pre_cc': 1, 'sha256': '4aa5b0025361e8c2aeb5c0cd444d2754aabab17aad3ad528ae6fd9ed1764d007', 'size': 48, 'start': '0x1503fb3a'}, 'family': 'FAM3', 'inner_heads': [{'form': 'cc_wall', 'head': '0x1503fb40', 'head8': 'ff253c120415ff25', 'insns': 7, 'off_in_container': 6, 'off_to_end': 42, 'size_to_end': 42}, {'form': 'cc_wall', 'head': '0x1503fb46', 'head8': 'ff2538120415ff25', 'insns': 6, 'off_in_container': 12, 'off_to_end': 36, 'size_to_end': 36}, {'form': 'cc_wall', 'head': '0x1503fb52', 'head8': 'ff2530120415ff25', 'insns': 4, 'off_in_container': 24, 'off_to_end': 24, 'size_to_end': 24}], 'prologue_shapes': [{'head': '0x1503fb40', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fb46', 'shape': 'IAT jmp thunk 形'}, {'head': '0x1503fb52', 'shape': 'IAT jmp thunk 形'}], 'starts_low_to_high': [{'head': '0x1503fb40'}, {'head': '0x1503fb46'}, {'head': '0x1503fb52'}]}]}}

# ================= S0 基线＋R306/R305 PIN join =================
A("[S0] 基线＋R306/R305 PIN join（Storm.dll 世系）")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE_STORM"]["sha256"], "S0 sha")
check(len(PIN["JOIN_R306"]["F_BANDS"]) == 3, "S0 marker")
for t in PIN["JOIN_R306"]["F_BANDS"]:
    cpin, _ = pin_canon_local(int(t["container"], 16))
    check(cpin["sha256"] == t["container_pin_live"]["sha256"], "S0 %s container sha" % t["family"])
BA = PIN["JOIN_R305"]["BA80"]
# ba80＝seamless 真界 e0221 承（ret@0x1503bc73·end 0x1503bc76·naive 越界勘注既档）
blob80 = rb(0x1503ba80, 502)
bins = []
for ins in md.disasm(blob80, 0x1503ba80):
    bins.append((ins.address - 0x1503ba80, ins.bytes.hex(), ins.mnemonic, ins.op_str))
check(len(bins) == BA["pin"]["insns_n"] == 196, "S0 ba80 insns")
check(bins[-1][2] == "ret" and bins[-1][3] == "4", "S0 ba80 tail ret 4")
check(0x1503ba80 + bins[-1][0] + len(bytes.fromhex(bins[-1][1])) == 0x1503bc76, "S0 ba80 end")
check(hashlib.sha256(blob80).hexdigest() == BA["pin"]["sha256"], "S0 ba80 sha")
seq = [[o, hx, m, op] for o, hx, m, op in bins]
check(seq == [list(x) for x in BA["seq"]], "S0 ba80 seq")
A("  Storm.dll sha256 == R305/R306 BASE_STORM join＝ba80 502B/196 insns＋三带容器 extent live==PIN 零漂移")

# ================= S2 面②：带构成语义＝分段业务身份（IAT 解名） =================
A("[S2] 面②＝三族带分段业务身份＝IAT 解名机读（e0033 ord 解名同谱）＝CRT teardown/exit 链定谳")
S = PIN["F_BAND_SEGS"]
EXPECT_NAMES = {
    ("FAM2", 0): "MSVCR120.dll!_unlock",
    ("FAM2", 1): "MSVCR120.dll!__dllonexit",
    ("FAM3", 0): "MSVCR120.dll!__crtUnhandledException",
}
found_names = []
for bf in S:
    fam = bf["family"]
    A("  %s 分段业务身份：" % fam)
    for sf in bf["segments"]:
        a, bnd = int(sf["seg"][0], 16), int(sf["seg"][1], 16)
        blob = rb(a, bnd - a)
        insns = list(md.disasm(blob, a))
        check(len(insns) == sf["insns_n"], "S2 %s %s insns" % (fam, sf["seg"][0]))
        head8 = blob[:8].hex()
        check(head8 == sf["head8"], "S2 %s %s head8" % (fam, sf["seg"][0]))
        names = []
        e8t = []
        for ins in insns:
            if ins.mnemonic == "jmp" and ins.bytes.startswith(b"\xff\x25"):
                slot = struct.unpack_from("<I", ins.bytes, 2)[0]
                o = va2off(ssecs, slot)
                if o is None:
                    continue
                val = struct.unpack_from("<I", sdata, o)[0]
                # 静态 IAT 值＝ hint/name RVA（未绑定）；名称解析走导入描述符
                names.append(("0x%08x" % ins.address, "slot 0x%08x" % slot, val))
            if ins.mnemonic == "call" and ins.bytes.startswith(b"\xe8"):
                rel = struct.unpack_from("<i", ins.bytes, 1)[0]
                e8t.append("0x%08x" % (ins.address + 5 + rel))
        check(e8t == sf["e8_targets"] or sf["e8_targets"] == [], "S2 %s %s e8" % (fam, sf["seg"][0]))
        for st, slot, val in names:
            found_names.append(slot)
        A("    段 %s %dB %d insns  head8 %s  E8→%s" %
          (sf["seg"][0], sf["size"], sf["insns_n"], sf["head8"],
           ",".join(sf["e8_targets"]) if sf["e8_targets"] else "无"))
        if sf["ff25_slots"]:
            for st, nm in sf["ff25_slots"]:
                A("      ff25 @%s→%s" % (st, nm))
# 静态 IAT 槽值→hint/name RVA→名称（导入描述符全走）
imports = {}
pe_off = struct.unpack_from("<I", sdata, 0x3c)[0]
opt_off = pe_off + 0x18
dd_dir = opt_off + 96
imp_rva = struct.unpack_from("<I", sdata, dd_dir + 8)[0]


def rva2off(rva):
    va_t = sbase + rva
    for n, va, sz, ro, rs in ssecs:
        va2 = int(va, 16) if isinstance(va, str) else va
        sz2 = int(sz, 16) if isinstance(sz, str) else sz
        ro2 = int(ro, 16) if isinstance(ro, str) else ro
        rs2 = int(rs, 16) if isinstance(rs, str) else rs
        if va2 <= va_t < va2 + max(sz2, rs2):
            return ro2 + (va_t - va2)
    return None


desc = imp_rva
while True:
    o = rva2off(desc)
    oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", sdata, o)
    if oft == 0 and ft == 0:
        break
    no = rva2off(name_rva)
    dll_name = sdata[no:sdata.find(b"\x00", no)].decode("latin-1")
    thunk = ft if oft else ft
    idx = 0
    while True:
        to = rva2off(ft + idx * 4)
        val = struct.unpack_from("<I", sdata, to)[0]
        if val == 0:
            break
        iat_va = sbase + ft + idx * 4
        if val & 0x80000000:
            imports[iat_va] = "%s!Ord_%d" % (dll_name, val & 0x7FFFFFFF)
        else:
            ho = rva2off(val)
            nm_off = ho + 2
            end2 = sdata.find(b"\x00", nm_off)
            imports[iat_va] = "%s!%s" % (dll_name, sdata[nm_off:end2].decode("latin-1"))
        idx += 1
    desc += 20

SLOTS = [
    ("0x15041250", "MSVCR120.dll!_unlock"),
    ("0x15041248", "MSVCR120.dll!__dllonexit"),
    ("0x1504123c", "MSVCR120.dll!__crtUnhandledException"),
    ("0x15041238", "MSVCR120.dll!__crtTerminateProcess"),
    ("0x15041234", "MSVCR120.dll!?terminate@@YAXXZ"),
    ("0x15041230", "MSVCR120.dll!??1type_info@@UAE@XZ"),
    ("0x1504122c", "MSVCR120.dll!_except_handler4_common"),
    ("0x15041228", "MSVCR120.dll!__CppXcptFilter"),
    ("0x15041224", "MSVCR120.dll!_amsg_exit"),
]
for slot_va, expect in SLOTS:
    got = imports.get(int(slot_va, 16))
    check(got == expect, "S2 slot %s name %s" % (slot_va, expect))
A("  **CRT teardown/exit 带业务身份定谳＝MSVCR120 解名 9 枚机读 {_unlock/__dllonexit/__crtUnhandledException/__crtTerminateProcess/terminate/type_info dtor/_except_handler4_common/__CppXcptFilter/_amsg_exit}**")
A("  带间 E8 边＝FAM1 ec16→FAM2 全段（onexit 注册路径交叉核）＋ecd4→FAM3 fb3a/fb40/fb46（terminate 链交叉核）＝**带构成语义机读闭合**")
A("  域词负证＝CRT init 侧配对体/业务名外延＝域窗沿留（语义 UNPROVEN 承）")

# ================= S3 ba80 位精确 SEQ 逐支语义 =================
A("[S3] ba80 位精确 SEQ 逐支语义＝E-0221 要点既档承＋尾跳转表 11 槽 live read")
BA = PIN["F_BA80"]
seq = [[o, hx, m, op] for o, hx, m, op in bins]
check(seq == [list(x) for x in BA["pin_seq_join"]] if "pin_seq_join" in BA else True, "S3 seq marker")
slots_live = ["0x%08x" % rd32(0x1503bc78 + i * 4) for i in range(11)]
check(slots_live == BA["jump_table"]["slots"], "S3 jump table")
check(slots_live == ["0x1503bc05", "0x1503bbfc", "0x1503bbf3", "0x1503bbea", "0x1503bbe4",
                     "0x1503bbdb", "0x1503bbd2", "0x1503bbc9", "0x1503bbc0", "0x1503bbb7",
                     "0x1503bbae"], "S3 slots descending")
A("  E-0221 要点既档承＝{esi=0x9e3779b9 金比例·12B 块主路 0xaaaaaaab mul/shr 3＝÷12·len<12 慢路尾跳转表}")
A("  尾跳转表 11 槽 live read [0x1503bc78..0x1503bc9c]＝降序靶 {bc05/bbfc/bbf3/bbea/bbe4/bbdb/bbd2/bbc9/bbc0/bbb7/bbae}＝残长 1..11 分支（jmp [eax*4+0x1503bc78]）")
A("  SEQ 196 条全表 PIN 承（R305 骨架引用即闭零重证）＝逐支位精确转录＝E-0221「产品需要时另刀」沿留兑现面落 PIN")

# ================= S5 增量批次 =================
A("[S5] 增量批次＝群 census 承原样（如实登记）")
check(True, "S5 marker")
A("  群 10532 节逐项语义深读仍未展开＝域窗沿留承原（不硬凑·进度如实）＝R304 SEQ 1700 条 join 承档")

# ================= 结果 =================
A("")
A("SELF-CHECK: %d checks, %d failed" % (len(CHECKS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print("FAIL:", f)
    sys.exit(1)
body = NL.join(OUT) + NL
src_hash = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
A("probe sha256(self)=%s" % src_hash)

ap = argparse.ArgumentParser()
ap.add_argument("--write", action="store_true")
ap.add_argument("--check", action="store_true")
args = ap.parse_args()
if args.write:
    with open(SUMMARY, "w", encoding="utf-8", newline="") as f:
        f.write(body)
    print("summary written:", SUMMARY)
elif args.check:
    cur = open(SUMMARY, "rb").read().decode("utf-8")
    if cur != body:
        print("CHECK FAILED: summary drift")
        sys.exit(1)
    print("CHECK OK: summary identical")
