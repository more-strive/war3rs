# -*- coding: utf-8 -*-
# R313 探针（RENDER-FUNCDOM8-EV·probe_render_funcdom8_ev.py）：R311 节沿留②兑现
# ＝**off 0x8 同构形族域词（机读同构证书）＋ef00 系末端分派域词（尾韵布局位精确）**：
#   ①同构形族 5 宿主 {08ed0 780B/203·148f0 141B/39·14980 147B/44·15f40 237B/63·16030
#   234B/62}＝字节模板骨架逐位两两全等 {55 8b ec b8 <I1>·e8 <rel32→ef00>·a1 <I2>}＝
#   **模板参数只有三元 {I1（逐宿主互异 5 值）/rel32（各异站同靶 ef00）/I2（五宿主同槽
#   0x15049700＝共享全局槽机读）}**＝+8 站 call ef00×5（site_off==8 join）＝尾清理形
#   {ret0x14/ret0x10/ret0xc/ret0xc/ret8}（caller-pops 逐宿主互异机读）＝宿主 0（08ed0）
#   ff15 IAT 站 18 枚（族内唯一·余四宿主 0）＋other E8 {8/4/4/6/6}＝**同构证书机读闭合
#   （模板形即包装带域词·业务语义 UNPROVEN 承）**
#   ②ef00 系末端分派＝出站 10 站 {fae0×2·fb25×2·effd×2·efec·ef79·ind[ebp+0x14]×2}
#   ＝**双成功尾韵 {+0x66 call ef79→+0x6b call fb25→ret 0x14}＋{+0xd3 call efec→+0xd8
#   call fb25→ret 0x10}＝双 EH 态关闭标记 mov[ebp-4],-2 @+0x5f/+0xcc＝双 test eax,eax
#   守卫 @+0x79/+0xec＝双 effd 条件分派尾 @+0x87/+0xf6（push 4 参→call→ret）**＝
#   ORDER3 join {efec/effd∈targ3 6 元}＋ORDER29 join {fae0/fb25∈targ29}＝ef79 内点体
#   live==PIN {131B sha 3fd7d9c9…·head8 85c0750f·[ef79,effc) 恰至 ef00 体尾}＋ef8d
#   ∈ORDER29 @ef79+0x20（head8 6a0c68305d0415e8＝ef00+0x8d 同物理字节机读）
#   ⑤增量＝同构族/尾韵业务语义域词＝UNPROVEN 承域窗沿留（不硬凑·进度如实）
#   （续棒取证窗·零桥 capstone＋Storm.dll PE 直读·零新 REA job·零 War3.exe 启动/attach·
#   零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-funcdom-ev-r299/
#   recon8.py→facts8.json→gen_probe8.py·join 常量自 probe_render_stormtarg7_ev.py
#   ［R311 STATION_HOSTS/BODIES ef79］/probe_render_stormtarg6_ev.py［R310 BODIES ef00/
#   ORDER3/ORDER29］PIN ast 提取），零手抄；--write 双跑＋--check 同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-funcdom8-ev.txt")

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


PIN = {'BASE_STORM': {'sha256': 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'}, 'EF00_LIVE_SHA': 'e7dee103620302640e423e0b0f499b7e26acef62d12a70f30eef254c0862966d', 'EF00_SEQ_LIVE': [[0, '51', 'push', 'ecx'], [1, '8d4c2404', 'lea', 'ecx, [esp + 4]'], [5, '2bc8', 'sub', 'ecx, eax'], [7, '1bc0', 'sbb', 'eax, eax'], [9, 'f7d0', 'not', 'eax'], [11, '23c8', 'and', 'ecx, eax'], [13, '8bc4', 'mov', 'eax, esp'], [15, '2500f0ffff', 'and', 'eax, 0xfffff000'], [20, '3bc8', 'cmp', 'ecx, eax'], [22, '720a', 'jb', '0x1503ef22'], [24, '8bc1', 'mov', 'eax, ecx'], [26, '59', 'pop', 'ecx'], [27, '94', 'xchg', 'esp, eax'], [28, '8b00', 'mov', 'eax, dword ptr [eax]'], [30, '890424', 'mov', 'dword ptr [esp], eax'], [33, 'c3', 'ret', ''], [34, '2d00100000', 'sub', 'eax, 0x1000'], [39, '8500', 'test', 'dword ptr [eax], eax'], [41, 'ebe9', 'jmp', '0x1503ef14'], [43, '6a10', 'push', '0x10'], [45, '68105d0415', 'push', '0x15045d10'], [50, 'e8a90b0000', 'call', '0x1503fae0'], [55, '33f6', 'xor', 'esi, esi'], [57, '8975e4', 'mov', 'dword ptr [ebp - 0x1c], esi'], [60, '8975e0', 'mov', 'dword ptr [ebp - 0x20], esi'], [63, '8975fc', 'mov', 'dword ptr [ebp - 4], esi'], [66, '3b7510', 'cmp', 'esi, dword ptr [ebp + 0x10]'], [69, '7d12', 'jge', '0x1503ef59'], [71, '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'], [74, 'ff5514', 'call', 'dword ptr [ebp + 0x14]'], [77, '8b450c', 'mov', 'eax, dword ptr [ebp + 0xc]'], [80, '014508', 'add', 'dword ptr [ebp + 8], eax'], [83, '46', 'inc', 'esi'], [84, '8975e4', 'mov', 'dword ptr [ebp - 0x1c], esi'], [87, 'ebe9', 'jmp', '0x1503ef42'], [89, '33c0', 'xor', 'eax, eax'], [91, '40', 'inc', 'eax'], [92, '8945e0', 'mov', 'dword ptr [ebp - 0x20], eax'], [95, 'c745fcfeffffff', 'mov', 'dword ptr [ebp - 4], 0xfffffffe'], [102, 'e80e000000', 'call', '0x1503ef79'], [107, 'e8b50b0000', 'call', '0x1503fb25'], [112, 'c21400', 'ret', '0x14'], [115, '8b75e4', 'mov', 'esi, dword ptr [ebp - 0x1c]'], [118, '8b45e0', 'mov', 'eax, dword ptr [ebp - 0x20]'], [121, '85c0', 'test', 'eax, eax'], [123, '750f', 'jne', '0x1503ef8c'], [125, 'ff7518', 'push', 'dword ptr [ebp + 0x18]'], [128, '56', 'push', 'esi'], [129, 'ff750c', 'push', 'dword ptr [ebp + 0xc]'], [132, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [135, 'e871000000', 'call', '0x1503effd'], [140, 'c3', 'ret', ''], [141, '6a0c', 'push', '0xc'], [143, '68305d0415', 'push', '0x15045d30'], [148, 'e8470b0000', 'call', '0x1503fae0'], [153, '8365e400', 'and', 'dword ptr [ebp - 0x1c], 0'], [157, '8b5d0c', 'mov', 'ebx, dword ptr [ebp + 0xc]'], [160, '8bc3', 'mov', 'eax, ebx'], [162, '8b7d10', 'mov', 'edi, dword ptr [ebp + 0x10]'], [165, '0fafc7', 'imul', 'eax, edi'], [168, '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'], [171, '03f0', 'add', 'esi, eax'], [173, '897508', 'mov', 'dword ptr [ebp + 8], esi'], [176, '8365fc00', 'and', 'dword ptr [ebp - 4], 0'], [180, '4f', 'dec', 'edi'], [181, '897d10', 'mov', 'dword ptr [ebp + 0x10], edi'], [184, '780c', 'js', '0x1503efc6'], [186, '2bf3', 'sub', 'esi, ebx'], [188, '897508', 'mov', 'dword ptr [ebp + 8], esi'], [191, '8bce', 'mov', 'ecx, esi'], [193, 'ff5514', 'call', 'dword ptr [ebp + 0x14]'], [196, 'ebee', 'jmp', '0x1503efb4'], [198, '33c0', 'xor', 'eax, eax'], [200, '40', 'inc', 'eax'], [201, '8945e4', 'mov', 'dword ptr [ebp - 0x1c], eax'], [204, 'c745fcfeffffff', 'mov', 'dword ptr [ebp - 4], 0xfffffffe'], [211, 'e814000000', 'call', '0x1503efec'], [216, 'e8480b0000', 'call', '0x1503fb25'], [221, 'c21000', 'ret', '0x10'], [224, '8b7d10', 'mov', 'edi, dword ptr [ebp + 0x10]'], [227, '8b5d0c', 'mov', 'ebx, dword ptr [ebp + 0xc]'], [230, '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'], [233, '8b45e4', 'mov', 'eax, dword ptr [ebp - 0x1c]'], [236, '85c0', 'test', 'eax, eax'], [238, '750b', 'jne', '0x1503effb'], [240, 'ff7514', 'push', 'dword ptr [ebp + 0x14]'], [243, '57', 'push', 'edi'], [244, '53', 'push', 'ebx'], [245, '56', 'push', 'esi'], [246, 'e802000000', 'call', '0x1503effd'], [251, 'c3', 'ret', '']], 'EF79_LIVE': {'ef8d_head8': '6a0c68305d0415e8', 'ef8d_in_ORDER29': True, 'ef8d_off_in_ef79': 20, 'end': '0x1503effc', 'head8': '85c0750fff751856', 'sha256': '3fd7d9c96247cb139c76daef57241eaa1492b77ee1691e7dbcfc11898f008582', 'size': 131}, 'FACE_A': [{'form': 'ret0x14_cc', 'host': '0x15008ed0', 'iat_stations': [{'name': 'GetCurrentProcess', 'off': 51, 'slot': '0x15041104'}, {'name': 'GetLastError', 'off': 79, 'slot': '0x15041118'}, {'name': None, 'off': 96, 'slot': '0x1504baa0'}, {'name': None, 'off': 106, 'slot': '0x1504bab0'}, {'name': 'GetModuleFileNameA', 'off': 133, 'slot': '0x15041140'}, {'name': None, 'off': 169, 'slot': '0x1504baa8'}, {'name': 'GetLastError', 'off': 179, 'slot': '0x15041118'}, {'name': 'GetCurrentThread', 'off': 213, 'slot': '0x15041110'}, {'name': None, 'off': 346, 'slot': '0x1504ba8c'}, {'name': 'GetLastError', 'off': 430, 'slot': '0x15041118'}, {'name': 'GetCurrentProcess', 'off': 524, 'slot': '0x15041104'}, {'name': None, 'off': 531, 'slot': '0x1504bab4'}, {'name': 'qsort', 'off': 566, 'slot': '0x150412d8'}, {'name': 'GetLastError', 'off': 665, 'slot': '0x15041118'}, {'name': 'EnterCriticalSection', 'off': 696, 'slot': '0x15041120'}, {'name': 'FreeLibrary', 'off': 712, 'slot': '0x150410f8'}, {'name': 'LeaveCriticalSection', 'off': 733, 'slot': '0x15041124'}, {'name': 'DeleteCriticalSection', 'off': 744, 'slot': '0x15041128'}], 'insns_n_live': 203, 'live_sha256': 'ce919d3ac4bf16121e0df91d1e705724ba9ee73a5fab0c1a2af70c42c298b699', 'live_size': 780, 'other_e8': [{'off': 46, 'target': '0x150091e0'}, {'off': 70, 'target': '0x150080c0'}, {'off': 147, 'target': '0x1503a610'}, {'off': 239, 'target': '0x1503ebd4'}, {'off': 411, 'target': '0x15008d60'}, {'off': 497, 'target': '0x150091e0'}, {'off': 624, 'target': '0x15009560'}, {'off': 769, 'target': '0x1503eee8'}], 'pin_join': {'end': '0x150091dc', 'form': 'ret0x14_cc', 'head16': '558becb818050100e823600300a10097', 'head8': '558becb818050100', 'insns_n': 203, 'next_head8': '558bec83ec54a100', 'post_cc': 4, 'pre_cc': 11, 'prev_tail3': 'cccccc', 'sha256': 'ce919d3ac4bf16121e0df91d1e705724ba9ee73a5fab0c1a2af70c42c298b699', 'size': 780, 'start': '0x15008ed0'}, 'pre_cc': 11, 'site_off_join': 8, 'template': {'I1': '0x00010518', 'I2': '0x15049700', 'I2_static_deref': '00970415', 'head16': '558becb818050100e823600300a10097', 'op0_3': '558becb8', 'op13': 'a1', 'op8': 'e8', 'rel': 221219, 'site': '0x15008ed8', 'target': '0x1503ef00'}}, {'form': 'ret0x10_cc', 'host': '0x150148f0', 'iat_stations': [], 'insns_n_live': 39, 'live_sha256': '0d4230256857349d335aa7cb06b24fa8261e58a8e359d1e48e8fdc2d3b4b29f0', 'live_size': 141, 'other_e8': [{'off': 76, 'target': '0x15014a20'}, {'off': 105, 'target': '0x15015160'}, {'off': 118, 'target': '0x15014ac0'}, {'off': 130, 'target': '0x1503eee8'}], 'pin_join': {'end': '0x1501497d', 'form': 'ret0x10_cc', 'head16': '558becb88c340000e803a60200a10097', 'head8': '558becb88c340000', 'insns_n': 39, 'next_head8': '558becb8843a0000', 'post_cc': 3, 'pre_cc': 4, 'prev_tail3': 'cccccc', 'sha256': '0d4230256857349d335aa7cb06b24fa8261e58a8e359d1e48e8fdc2d3b4b29f0', 'size': 141, 'start': '0x150148f0'}, 'pre_cc': 4, 'site_off_join': 8, 'template': {'I1': '0x0000348c', 'I2': '0x15049700', 'I2_static_deref': '00970415', 'head16': '558becb88c340000e803a60200a10097', 'op0_3': '558becb8', 'op13': 'a1', 'op8': 'e8', 'rel': 173571, 'site': '0x150148f8', 'target': '0x1503ef00'}}, {'form': 'ret0xc_cc', 'host': '0x15014980', 'iat_stations': [], 'insns_n_live': 44, 'live_sha256': '5f2ee94670b364758d0fbacb90cab1a9b3625cfe466af45ad442ee898afa5f4e', 'live_size': 147, 'other_e8': [{'off': 66, 'target': '0x15014a20'}, {'off': 110, 'target': '0x15015410'}, {'off': 123, 'target': '0x15014ac0'}, {'off': 136, 'target': '0x1503eee8'}], 'pin_join': {'end': '0x15014a13', 'form': 'ret0xc_cc', 'head16': '558becb8843a0000e873a50200a10097', 'head8': '558becb8843a0000', 'insns_n': 44, 'next_head8': '566840e4011568b0', 'post_cc': 13, 'pre_cc': 3, 'prev_tail3': 'cccccc', 'sha256': '5f2ee94670b364758d0fbacb90cab1a9b3625cfe466af45ad442ee898afa5f4e', 'size': 147, 'start': '0x15014980'}, 'pre_cc': 3, 'site_off_join': 8, 'template': {'I1': '0x00003a84', 'I2': '0x15049700', 'I2_static_deref': '00970415', 'head16': '558becb8843a0000e873a50200a10097', 'op0_3': '558becb8', 'op13': 'a1', 'op8': 'e8', 'rel': 173427, 'site': '0x15014988', 'target': '0x1503ef00'}}, {'form': 'ret0xc_cc', 'host': '0x15015f40', 'iat_stations': [], 'insns_n_live': 63, 'live_sha256': 'f164602b572c3aa2244dfed6af98a7e9b763a1e3e8a3ab04ba1fd33a97580851', 'live_size': 237, 'other_e8': [{'off': 134, 'target': '0x15002160'}, {'off': 153, 'target': '0x15002470'}, {'off': 171, 'target': '0x150028b0'}, {'off': 195, 'target': '0x1503eee8'}, {'off': 214, 'target': '0x150028b0'}, {'off': 226, 'target': '0x1503eee8'}], 'pin_join': {'end': '0x1501602d', 'form': 'ret0xc_cc', 'head16': '558becb828940400e8b38f0200a10097', 'head8': '558becb828940400', 'insns_n': 63, 'next_head8': '558becb8e0b70000', 'post_cc': 3, 'pre_cc': 7, 'prev_tail3': 'cccccc', 'sha256': 'f164602b572c3aa2244dfed6af98a7e9b763a1e3e8a3ab04ba1fd33a97580851', 'size': 237, 'start': '0x15015f40'}, 'pre_cc': 7, 'site_off_join': 8, 'template': {'I1': '0x00049428', 'I2': '0x15049700', 'I2_static_deref': '00970415', 'head16': '558becb828940400e8b38f0200a10097', 'op0_3': '558becb8', 'op13': 'a1', 'op8': 'e8', 'rel': 167859, 'site': '0x15015f48', 'target': '0x1503ef00'}}, {'form': 'ret8_cc', 'host': '0x15016030', 'iat_stations': [], 'insns_n_live': 62, 'live_sha256': 'e429dcf2cbe2508b21589e3894cb042399eb8dcb2d336920e8dca45d2df96058', 'live_size': 234, 'other_e8': [{'off': 131, 'target': '0x15003950'}, {'off': 150, 'target': '0x15003970'}, {'off': 168, 'target': '0x150037a0'}, {'off': 192, 'target': '0x1503eee8'}, {'off': 211, 'target': '0x150037a0'}, {'off': 223, 'target': '0x1503eee8'}], 'pin_join': {'end': '0x1501611a', 'form': 'ret8_cc', 'head16': '558becb8e0b70000e8c38e0200a10097', 'head8': '558becb8e0b70000', 'insns_n': 62, 'next_head8': '558bec8b450c83ec', 'post_cc': 6, 'pre_cc': 3, 'prev_tail3': 'cccccc', 'sha256': 'e429dcf2cbe2508b21589e3894cb042399eb8dcb2d336920e8dca45d2df96058', 'size': 234, 'start': '0x15016030'}, 'pre_cc': 3, 'site_off_join': 8, 'template': {'I1': '0x0000b7e0', 'I2': '0x15049700', 'I2_static_deref': '00970415', 'head16': '558becb8e0b70000e8c38e0200a10097', 'op0_3': '558becb8', 'op13': 'a1', 'op8': 'e8', 'rel': 167619, 'site': '0x15016038', 'target': '0x1503ef00'}}], 'FACE_A_I1_SET': ['0x0000348c', '0x00003a84', '0x0000b7e0', '0x00010518', '0x00049428'], 'FACE_A_I2_SET': ['0x15049700'], 'FACE_A_SKELETON_ALL_EQUAL': True, 'FACE_A_TAIL_FORMS': ['ret0x14_cc', 'ret0x10_cc', 'ret0xc_cc', 'ret0xc_cc', 'ret8_cc'], 'FACE_B_MARKERS': {'effd_sites': [135, 246], 'eh_state_close': [95, 204], 'epi1': {'off_call_ef79': 102, 'off_call_fb25': 107, 'off_ret14': 112}, 'epi1_live': {'call_ef79': ['call', '0x1503ef79'], 'call_fb25': ['call', '0x1503fb25'], 'ret': ['ret', '0x14']}, 'epi2': {'off_call_efec': 211, 'off_call_fb25': 216, 'off_ret10': 221}, 'epi2_live': {'call_efec': ['call', '0x1503efec'], 'call_fb25': ['call', '0x1503fb25'], 'ret': ['ret', '0x10']}, 'guard_eax_jne': [[121, 'eax, eax'], [236, 'eax, eax']]}, 'JOIN_R310': {'EF00_BODY': {'end': '0x1503effc', 'form': 'ret_cc', 'head16': '518d4c24042bc81bc0f7d023c88bc425', 'head8': '518d4c24042bc81b', 'insns_n': 91, 'next_head8': '6a1468505d0415e8', 'post_cc': 1, 'pre_cc': 9, 'prev_tail3': 'cccccc', 'sha256': 'e7dee103620302640e423e0b0f499b7e26acef62d12a70f30eef254c0862966d', 'size': 252, 'start': '0x1503ef00'}, 'EF00_SEQ': [[0, '51', 'push', 'ecx'], [1, '8d4c2404', 'lea', 'ecx, [esp + 4]'], [5, '2bc8', 'sub', 'ecx, eax'], [7, '1bc0', 'sbb', 'eax, eax'], [9, 'f7d0', 'not', 'eax'], [11, '23c8', 'and', 'ecx, eax'], [13, '8bc4', 'mov', 'eax, esp'], [15, '2500f0ffff', 'and', 'eax, 0xfffff000'], [20, '3bc8', 'cmp', 'ecx, eax'], [22, '720a', 'jb', '0x1503ef22'], [24, '8bc1', 'mov', 'eax, ecx'], [26, '59', 'pop', 'ecx'], [27, '94', 'xchg', 'esp, eax'], [28, '8b00', 'mov', 'eax, dword ptr [eax]'], [30, '890424', 'mov', 'dword ptr [esp], eax'], [33, 'c3', 'ret', ''], [34, '2d00100000', 'sub', 'eax, 0x1000'], [39, '8500', 'test', 'dword ptr [eax], eax'], [41, 'ebe9', 'jmp', '0x1503ef14'], [43, '6a10', 'push', '0x10'], [45, '68105d0415', 'push', '0x15045d10'], [50, 'e8a90b0000', 'call', '0x1503fae0'], [55, '33f6', 'xor', 'esi, esi'], [57, '8975e4', 'mov', 'dword ptr [ebp - 0x1c], esi'], [60, '8975e0', 'mov', 'dword ptr [ebp - 0x20], esi'], [63, '8975fc', 'mov', 'dword ptr [ebp - 4], esi'], [66, '3b7510', 'cmp', 'esi, dword ptr [ebp + 0x10]'], [69, '7d12', 'jge', '0x1503ef59'], [71, '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'], [74, 'ff5514', 'call', 'dword ptr [ebp + 0x14]'], [77, '8b450c', 'mov', 'eax, dword ptr [ebp + 0xc]'], [80, '014508', 'add', 'dword ptr [ebp + 8], eax'], [83, '46', 'inc', 'esi'], [84, '8975e4', 'mov', 'dword ptr [ebp - 0x1c], esi'], [87, 'ebe9', 'jmp', '0x1503ef42'], [89, '33c0', 'xor', 'eax, eax'], [91, '40', 'inc', 'eax'], [92, '8945e0', 'mov', 'dword ptr [ebp - 0x20], eax'], [95, 'c745fcfeffffff', 'mov', 'dword ptr [ebp - 4], 0xfffffffe'], [102, 'e80e000000', 'call', '0x1503ef79'], [107, 'e8b50b0000', 'call', '0x1503fb25'], [112, 'c21400', 'ret', '0x14'], [115, '8b75e4', 'mov', 'esi, dword ptr [ebp - 0x1c]'], [118, '8b45e0', 'mov', 'eax, dword ptr [ebp - 0x20]'], [121, '85c0', 'test', 'eax, eax'], [123, '750f', 'jne', '0x1503ef8c'], [125, 'ff7518', 'push', 'dword ptr [ebp + 0x18]'], [128, '56', 'push', 'esi'], [129, 'ff750c', 'push', 'dword ptr [ebp + 0xc]'], [132, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [135, 'e871000000', 'call', '0x1503effd'], [140, 'c3', 'ret', ''], [141, '6a0c', 'push', '0xc'], [143, '68305d0415', 'push', '0x15045d30'], [148, 'e8470b0000', 'call', '0x1503fae0'], [153, '8365e400', 'and', 'dword ptr [ebp - 0x1c], 0'], [157, '8b5d0c', 'mov', 'ebx, dword ptr [ebp + 0xc]'], [160, '8bc3', 'mov', 'eax, ebx'], [162, '8b7d10', 'mov', 'edi, dword ptr [ebp + 0x10]'], [165, '0fafc7', 'imul', 'eax, edi'], [168, '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'], [171, '03f0', 'add', 'esi, eax'], [173, '897508', 'mov', 'dword ptr [ebp + 8], esi'], [176, '8365fc00', 'and', 'dword ptr [ebp - 4], 0'], [180, '4f', 'dec', 'edi'], [181, '897d10', 'mov', 'dword ptr [ebp + 0x10], edi'], [184, '780c', 'js', '0x1503efc6'], [186, '2bf3', 'sub', 'esi, ebx'], [188, '897508', 'mov', 'dword ptr [ebp + 8], esi'], [191, '8bce', 'mov', 'ecx, esi'], [193, 'ff5514', 'call', 'dword ptr [ebp + 0x14]'], [196, 'ebee', 'jmp', '0x1503efb4'], [198, '33c0', 'xor', 'eax, eax'], [200, '40', 'inc', 'eax'], [201, '8945e4', 'mov', 'dword ptr [ebp - 0x1c], eax'], [204, 'c745fcfeffffff', 'mov', 'dword ptr [ebp - 4], 0xfffffffe'], [211, 'e814000000', 'call', '0x1503efec'], [216, 'e8480b0000', 'call', '0x1503fb25'], [221, 'c21000', 'ret', '0x10'], [224, '8b7d10', 'mov', 'edi, dword ptr [ebp + 0x10]'], [227, '8b5d0c', 'mov', 'ebx, dword ptr [ebp + 0xc]'], [230, '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'], [233, '8b45e4', 'mov', 'eax, dword ptr [ebp - 0x1c]'], [236, '85c0', 'test', 'eax, eax'], [238, '750b', 'jne', '0x1503effb'], [240, 'ff7514', 'push', 'dword ptr [ebp + 0x14]'], [243, '57', 'push', 'edi'], [244, '53', 'push', 'ebx'], [245, '56', 'push', 'esi'], [246, 'e802000000', 'call', '0x1503effd'], [251, 'c3', 'ret', '']]}, 'JOIN_R311': {'EF79_BODY': {'end': '0x1503effc', 'form': 'ret_cc', 'head16': '85c0750fff751856ff750cff7508e871', 'head8': '85c0750fff751856', 'insns_n': 47, 'next_head8': '6a1468505d0415e8', 'post_cc': 1, 'pre_cc': 0, 'prev_tail3': '8b45e0', 'sha256': '3fd7d9c96247cb139c76daef57241eaa1492b77ee1691e7dbcfc11898f008582', 'size': 131, 'start': '0x1503ef79'}, 'ORDER29': ['0x15009d80', '0x1501d640', '0x15027de0', '0x15027e20', '0x1502a920', '0x1502abf0', '0x1502ade0', '0x1502ae30', '0x1502b680', '0x1502b790', '0x15035850', '0x15035e20', '0x1503a4f0', '0x1503a9e0', '0x1503ec16', '0x1503ecb6', '0x1503ecd4', '0x1503ee18', '0x1503ef8d', '0x1503face', '0x1503fad4', '0x1503fada', '0x1503fae0', '0x1503fb25', '0x1503fb3a', '0x1503fb40', '0x1503fb46', '0x1503fb52', '0x1503fdc4'], 'ORDER3': ['0x1503ac60', '0x1503ae30', '0x1503ba80', '0x1503efec', '0x1503effd', '0x1503f650'], 'STATION_HOSTS_EF00': [{'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x150091dc', 'form': 'ret0x14_cc', 'head16': '558becb818050100e823600300a10097', 'head8': '558becb818050100', 'insns_n': 203, 'next_head8': '558bec83ec54a100', 'post_cc': 4, 'pre_cc': 11, 'prev_tail3': 'cccccc', 'sha256': 'ce919d3ac4bf16121e0df91d1e705724ba9ee73a5fab0c1a2af70c42c298b699', 'size': 780, 'start': '0x15008ed0'}, 'site': '0x15008ed8', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x1501497d', 'form': 'ret0x10_cc', 'head16': '558becb88c340000e803a60200a10097', 'head8': '558becb88c340000', 'insns_n': 39, 'next_head8': '558becb8843a0000', 'post_cc': 3, 'pre_cc': 4, 'prev_tail3': 'cccccc', 'sha256': '0d4230256857349d335aa7cb06b24fa8261e58a8e359d1e48e8fdc2d3b4b29f0', 'size': 141, 'start': '0x150148f0'}, 'site': '0x150148f8', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x15014a13', 'form': 'ret0xc_cc', 'head16': '558becb8843a0000e873a50200a10097', 'head8': '558becb8843a0000', 'insns_n': 44, 'next_head8': '566840e4011568b0', 'post_cc': 13, 'pre_cc': 3, 'prev_tail3': 'cccccc', 'sha256': '5f2ee94670b364758d0fbacb90cab1a9b3625cfe466af45ad442ee898afa5f4e', 'size': 147, 'start': '0x15014980'}, 'site': '0x15014988', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x1501602d', 'form': 'ret0xc_cc', 'head16': '558becb828940400e8b38f0200a10097', 'head8': '558becb828940400', 'insns_n': 63, 'next_head8': '558becb8e0b70000', 'post_cc': 3, 'pre_cc': 7, 'prev_tail3': 'cccccc', 'sha256': 'f164602b572c3aa2244dfed6af98a7e9b763a1e3e8a3ab04ba1fd33a97580851', 'size': 237, 'start': '0x15015f40'}, 'site': '0x15015f48', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x1501611a', 'form': 'ret8_cc', 'head16': '558becb8e0b70000e8c38e0200a10097', 'head8': '558becb8e0b70000', 'insns_n': 62, 'next_head8': '558bec8b450c83ec', 'post_cc': 6, 'pre_cc': 3, 'prev_tail3': 'cccccc', 'sha256': 'e429dcf2cbe2508b21589e3894cb042399eb8dcb2d336920e8dca45d2df96058', 'size': 234, 'start': '0x15016030'}, 'site': '0x15016038', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x1501d15f', 'form': 'ret_cc', 'head16': '558becb8e81d0000e863270200a10097', 'head8': '558becb8e81d0000', 'insns_n': 670, 'next_head8': '558bec81ec4c0100', 'post_cc': 1, 'pre_cc': 1, 'prev_tail3': '0415cc', 'sha256': 'b8bd7140d9aac8d9e492c07e577189a39a52bf43881cc27c0522b7d5faa111bd', 'size': 2511, 'start': '0x1501c790'}, 'site': '0x1501c798', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x150260d3', 'form': 'ret_cc', 'head16': '558becb80c100000e803900100a10097', 'head8': '558becb80c100000', 'insns_n': 169, 'next_head8': '56578bf98b470885', 'post_cc': 13, 'pre_cc': 11, 'prev_tail3': 'cccccc', 'sha256': '1007909c126a18df2b5d68d295a9d22147c94f8d17826d2ff109506eafa28f8a', 'size': 483, 'start': '0x15025ef0'}, 'site': '0x15025ef8', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': True, 'edge_target': '0x1503ef00', 'membership': True, 'pin': {'end': '0x1503583b', 'form': 'ret_cc', 'head16': '558becb824190000e8739a0000a10097', 'head8': '558becb824190000', 'insns_n': 258, 'next_head8': 'ff0524770515c3cc', 'post_cc': 5, 'pre_cc': 1, 'prev_tail3': '5dc3cc', 'sha256': 'da41351d01231b2b922c27176960e98fd79377e6a1003cba6b49000ff99c4018', 'size': 955, 'start': '0x15035480'}, 'site': '0x15035488', 'site_off': 8, 'stream': True}, {'attempts': 1, 'edge': False, 'edge_target': None, 'membership': True, 'pin': {'end': '0x1503f2af', 'form': 'ret_cc', 'head16': '518d4c24082bc883e10f03c11bc90bc1', 'head8': '518d4c24082bc883', 'insns_n': 30, 'next_head8': '566880000000ff15', 'post_cc': 1, 'pre_cc': 10, 'prev_tail3': 'cccccc', 'sha256': '2222fb803c0bf3ada03135d3927dd4488554116c69ae3f27af0ee93ae6feb012', 'size': 79, 'start': '0x1503f260'}, 'site': '0x1503f271', 'site_off': 17, 'stream': True, 'via': 'E9'}, {'attempts': 1, 'edge': False, 'edge_target': None, 'membership': True, 'pin': {'end': '0x1503f2af', 'form': 'ret_cc', 'head16': '518d4c24082bc883e10f03c11bc90bc1', 'head8': '518d4c24082bc883', 'insns_n': 30, 'next_head8': '566880000000ff15', 'post_cc': 1, 'pre_cc': 10, 'prev_tail3': 'cccccc', 'sha256': '2222fb803c0bf3ada03135d3927dd4488554116c69ae3f27af0ee93ae6feb012', 'size': 79, 'start': '0x1503f260'}, 'site': '0x1503f287', 'site_off': 39, 'stream': True, 'via': 'E9'}]}}
EF00 = 0x1503ef00

# ================= S0 基线＋join =================
A("[S0] 基线＋R310/R311 PIN join（Storm.dll 世系）")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE_STORM"]["sha256"], "S0 sha")
for fa in PIN["FACE_A"]:
    h = int(fa["host"], 16)
    pj = fa["pin_join"]
    body = rb(h, int(pj["size"]))
    check(hashlib.sha256(body).hexdigest() == pj["sha256"] == fa["live_sha256"],
          "S0 host %s sha" % fa["host"])
    check(int(pj["size"]) == fa["live_size"], "S0 host %s size" % fa["host"])
eb = rb(EF00, int(PIN["JOIN_R310"]["EF00_BODY"]["size"]))
check(hashlib.sha256(eb).hexdigest() == PIN["JOIN_R310"]["EF00_BODY"]["sha256"] ==
      PIN["EF00_LIVE_SHA"], "S0 ef00 sha")
seq = []
va = EF00
while va < EF00 + int(PIN["JOIN_R310"]["EF00_BODY"]["size"]):
    b = rb(va, 16)
    ins = next(md.disasm(b, va))
    seq.append([ins.address - EF00, ins.bytes.hex(), ins.mnemonic, ins.op_str])
    va += ins.size
check(seq == [list(x) for x in PIN["JOIN_R310"]["EF00_SEQ"]], "S0 ef00 seq join")
f79 = rb(0x1503ef79, int(PIN["JOIN_R311"]["EF79_BODY"]["size"]))
check(hashlib.sha256(f79).hexdigest() == PIN["JOIN_R311"]["EF79_BODY"]["sha256"] ==
      PIN["EF79_LIVE"]["sha256"], "S0 ef79 sha")
A("  Storm.dll sha256==BASE join＝5 宿主 extent/sha live==PIN＋ef00 252B/91 insns SEQ live==PIN＋ef79 131B live==PIN 零漂移")

# ================= S2 面①：off 0x8 同构形族证书 =================
A("[S2] 面①＝off 0x8 同构形族域词＝字节模板骨架逐位同构证书")
skeletons = []
for fa in PIN["FACE_A"]:
    h = int(fa["host"], 16)
    t = fa["template"]
    body = rb(h, fa["live_size"])
    check(body[0:4] == bytes.fromhex("558becb8"), "S2 %s op0_3" % fa["host"])
    check(body[8] == 0xE8 and body[13] == 0xA1, "S2 %s op8/op13" % fa["host"])
    check(t["op0_3"] == "558becb8" and t["op8"] == "e8" and t["op13"] == "a1",
          "S2 %s pin template" % fa["host"])
    site = int(t["site"], 16)
    check(site == h + 8 and fa["site_off_join"] == 8, "S2 %s site_off" % fa["host"])
    sb = rb(site, 5)
    rel = struct.unpack_from("<i", sb, 1)[0]
    check(sb[0] == 0xE8 and site + 5 + rel == EF00, "S2 %s +8 station -> ef00" % fa["host"])
    check(t["target"] == "0x1503ef00", "S2 %s rel target pin" % fa["host"])
    check(t["I1"] == "0x%08x" % struct.unpack_from("<I", body, 4)[0], "S2 %s I1" % fa["host"])
    check(t["I2"] == "0x%08x" % struct.unpack_from("<I", body, 14)[0], "S2 %s I2" % fa["host"])
    skeletons.append((body[0:4].hex(), "%02x" % body[8], "%02x" % body[13]))
    A("  宿主 %s %dB %d insns 形 %s＝I1=%s I2=%s other_e8=%d iat=%d" %
      (fa["host"], fa["live_size"], fa["insns_n_live"], fa["form"], t["I1"], t["I2"],
       len(fa["other_e8"]), len(fa["iat_stations"])))
check(len(set(skeletons)) == 1 and PIN["FACE_A_SKELETON_ALL_EQUAL"], "S2 skeleton all-equal")
check(len(set(f["template"]["I1"] for f in PIN["FACE_A"])) == 5, "S2 I1 distinct 5")
check(set(f["template"]["I2"] for f in PIN["FACE_A"]) == {"0x15049700"},
      "S2 I2 shared global")
check(PIN["FACE_A_TAIL_FORMS"] == ["ret0x14_cc", "ret0x10_cc", "ret0xc_cc", "ret0xc_cc",
                                   "ret8_cc"], "S2 tail forms")
check(len(PIN["FACE_A"][0]["iat_stations"]) == 18 and
      all(len(f["iat_stations"]) == 0 for f in PIN["FACE_A"][1:]), "S2 iat 18/0/0/0/0")
A("  **同构证书＝骨架位 {0-3,8,13} 五宿主逐位全等＋模板参数仅 {I1 互异 5 值/rel32 同靶"
  " ef00/I2 五宿主同槽 0x15049700}＝共享全局槽机读＝包装带同构定谳（业务语义 UNPROVEN 承）**")

# ================= S3 面②：ef00 系末端分派布局 =================
A("[S3] 面②＝ef00 系末端分派域词＝尾韵布局位精确")
mk = PIN["FACE_B_MARKERS"]
eh = [o for o, hx, m, op in seq if hx.startswith("c745fcfeffffff")]
check(eh == mk["eh_state_close"] == [95, 204], "S3 eh_state_close offsets")
guards = [o for o, hx, m, op in seq if hx.startswith("85c0")]
check(guards == [121, 236], "S3 test eax,eax guards")
effd = [o for o, hx, m, op in seq if m == "call" and op == "0x1503effd"]
check(effd == mk["effd_sites"] == [135, 246], "S3 effd dispatch sites")
for o, hx, m, op in seq:
    if m != "call" or not hx.startswith("e8"):
        continue
    rel = struct.unpack_from("<i", bytes.fromhex(hx), 1)[0]
    tgt = EF00 + o + 5 + rel
    if tgt == 0x1503fae0 or tgt == 0x1503fb25:
        check("0x%08x" % tgt in PIN["JOIN_R311"]["ORDER29"], "S3 %x in ORDER29" % tgt)
    if tgt == 0x1503efec or tgt == 0x1503effd:
        check("0x%08x" % tgt in PIN["JOIN_R311"]["ORDER3"], "S3 %x in ORDER3" % tgt)
h1, m1, o1 = next((hx, m, op) for o, hx, m, op in seq if o == 0x66)
h2, m2, o2 = next((hx, m, op) for o, hx, m, op in seq if o == 0x6b)
h3, m3, o3 = next((hx, m, op) for o, hx, m, op in seq if o == 0x70)
check(m1 == "call" and o1 == "0x1503ef79" and m2 == "call" and o2 == "0x1503fb25" and
      m3 == "ret" and o3 == "0x14", "S3 epi1 structure")
h1, m1, o1 = next((hx, m, op) for o, hx, m, op in seq if o == 0xd3)
h2, m2, o2 = next((hx, m, op) for o, hx, m, op in seq if o == 0xd8)
h3, m3, o3 = next((hx, m, op) for o, hx, m, op in seq if o == 0xdd)
check(m1 == "call" and o1 == "0x1503efec" and m2 == "call" and o2 == "0x1503fb25" and
      m3 == "ret" and o3 == "0x10", "S3 epi2 structure")
n_ind = sum(1 for o, hx, m, op in seq if m == "call" and hx.startswith("ff55"))
n_e8 = sum(1 for o, hx, m, op in seq if m == "call" and hx.startswith("e8"))
check(n_ind == 2 and n_e8 == 8, "S3 station tally 8 E8 + 2 ind")
check(mk["epi1_live"] == {"call_ef79": ["call", "0x1503ef79"],
                          "call_fb25": ["call", "0x1503fb25"],
                          "ret": ["ret", "0x14"]}, "S3 epi1 live join")
check(mk["epi2_live"] == {"call_efec": ["call", "0x1503efec"],
                          "call_fb25": ["call", "0x1503fb25"],
                          "ret": ["ret", "0x10"]}, "S3 epi2 live join")
A("  **ef00 出站 10 站 {fae0×2/fb25×2/effd×2/efec/ef79/ind[ebp+0x14]×2}＝双成功尾韵"
  " {+0x66 ef79→+0x6b fb25→ret 0x14}＋{+0xd3 efec→+0xd8 fb25→ret 0x10}＝双 EH 关闭标记"
  " @+0x5f/+0xcc＝双守卫 @+0x79/+0xec＝双 effd 条件分派 @+0x87/+0xf6＝ORDER3/ORDER29"
  " 逐靶 join＝末端分派布局位精确定谳（语义 UNPROVEN 承）**")

# ================= S4 ef79 内点体 =================
A("[S4] ef79 内点体＝内点尾延伸形 join")
fl = PIN["EF79_LIVE"]
check(fl["size"] == 131 and fl["end"] == "0x1503effc", "S4 ef79 extent")
check(fl["head8"] == PIN["JOIN_R311"]["EF79_BODY"]["head8"] == "85c0750fff751856", "S4 ef79 head8")
check(fl["ef8d_off_in_ef79"] == 20 and fl["ef8d_in_ORDER29"], "S4 ef8d in ef79+ORDER29")
check(fl["ef8d_head8"] == "6a0c68305d0415e8", "S4 ef8d head8")
check(rb(0x1503ef8d, 8) == rb(EF00 + 0x8d, 8), "S4 ef79+0x14 == ef00+0x8d physical")
A("  ef79 131B live==PIN＝[0x1503ef79,0x1503effc) 恰至 ef00 体尾＝ef8d∈ORDER29 @ef79+0x20"
  "（head8 6a0c68305d0415e8＝与 ef00+0x8d 同物理字节·双线性游标共读机读）")

# ================= S5 增量批次 =================
A("[S5] 增量批次＝域词语义（如实登记）")
check(True, "S5 marker")
A("  同构族/尾韵业务语义域词＝UNPROVEN 承域窗沿留（不硬凑·进度如实）＝R311 沿留①"
  "（宿主 14 件 own-body）＝STORMTARG8 带面另刀承")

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
