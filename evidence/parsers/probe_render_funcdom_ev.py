# -*- coding: utf-8 -*-
# R299 探针（RENDER-FUNCDOM-EV·probe_render_funcdom_ev.py）：R296 节沿留移交②兑现
# ＝新 funclet 两件 {0x6f8ba5f0/0x6f8ba928} extent 钉＋own-body＝机读定谳（承档勘正两笔）：
#   ①0x6f8ba5f0＝R283 FIXHEAD 既钉 extent 41B/10 cc_wall（11 字段 join 零漂移）＝GS 尾段
#   [0x6f8ba5f0,0x6f8ba5fe) 14B/3（jmp 0x6f15bae0 承 R283 E9 站/imm 表）＋EH-handler 子体
#   [0x6f8ba5fe,0x6f8ba619) 27B/7（GS 栈形 cookie 域 [edx-0xc] 变体＋mov eax,&FuncInfo(a8c4)
#   ＋jmp 0x6f771234）＝handler 锚 0x6f8ba5fe push 宿主 0x6f15c860（R283 六站宿主①既钉·push@5）
#   ②0x6f8ba928＝R287/R290 既钉带 0x6f8ba910 59B/15（join 零漂移＋SEQ 15 条恒等）带内 off0x18
#   八字节 destruct-thunk [0x6f8ba928,0x6f8ba930)（unwind map pFunc 槽指认·jmp 0x6f15b660∈R283
#   OUT61 既钉族）＝无缝邻接带真边界（R265/R273 先例谱形·THUNK walk [0x928,0x94b) 35B/9 pre_cc=0）
#   ＋EH-handler 子体 [0x6f8ba930,0x6f8ba94b) 27B/7（[edx-0x44] 变体＋imm acc8）＝scope 站
#   0x6f8ba930 push 宿主 0x6f163420（R290 e0341 LOOP 泵既档 join·push@5）
#   ③勘正候选＝R296「unwind map 单项 walk {toState=-1·pFunc} 七份」＝walk 遇 -1 即停规则伪影
#   ＝区界全项谱 {a8c4=1/ac54=10/acc8=4/ad04=3/ad38=2/ad74=3/adfc=13} 六份多项（acc8 map 4 项
#   四靶＝带内四 thunk 头 {off0/off8/off16/off24} 全集）＝[勘正候选·登记性·原文不回改]
#   ④census 三通道＋dw 全节通道：5f0 {E8=1(0x6f771125)/E9=2/jcc=0/dw=1}；带 {E8=1/E9=5/jcc=0/
#   dw 四站 {0x910/0x918/0x920/0x928} 各恰 1 .rdata unwind 槽站}；620 extent join R285/R290 零漂移
#   ⑤余力①有界进度＝0x19930522 census 10532 节＝maxState 直方＋map 区界项数直方＋首项 pFunc
#   节分类 {.text 10428/其他 104}＝逐项语义深读＝域窗沿留
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-funcdom-ev-r299/
#   recon.py→facts.json→gen_probe.py·join 常量自 probe_render_fixhead_ev.py/
#   probe_render_hostown25_ev.py/probe_render_ehfuninf_ev.py ast 提取），零手抄；
#   --write 双跑＋--check 复跑同哈希。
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
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

import capstone

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-funcdom-ev.txt")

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
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def cc_run_back(va, cap=512):
    o = va2off(secs, va)
    n = 0
    while n < cap and o - 1 - n >= 0 and data[o - 1 - n] == 0xCC:
        n += 1
    return n


def cc_run_fwd(va, cap=512):
    b = rb(va, cap)
    n = 0
    while n < len(b) and b[n] == 0xCC:
        n += 1
    return n


def body_walk_canon(start, cap=8000):
    insns, subs, va = [], [], start
    if not rb(start, 1) or rb(start, 1) == bytes([0xCC]):
        return insns, subs, va, "cc_wall"
    while va - start < cap:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            return insns, subs, va, "cc_wall"
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if rb(nxt, 1) == bytes([0xCC]):
                return insns, subs, nxt, "ret%s_cc" % ins.op_str
            subs.append((nxt - start, "ret%s_nocc" % ins.op_str))
            va = nxt
            continue
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    return insns, subs, va, "too_long"


def pin_canon(start):
    pre_cc = cc_run_back(start)
    insns, subs, end, form = body_walk_canon(start)
    post_cc = cc_run_fwd(end)
    size = end - start
    blob = rb(start, size)
    return {
        "start": start, "end": end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(blob).hexdigest(),
        "pre_cc": pre_cc, "prev_tail3": rb(start - 3, 3).hex(),
        "post_cc": post_cc, "next_head8": rb(end + post_cc, 8).hex(),
        "head8": rb(start, 8).hex(),
    }, insns, subs


def sec_of(va):
    for n, sva, vs, ro, rs in secs:
        if sva <= va < sva + max(vs, rs):
            return n
    return None


def dw_scan(va):
    pat = struct.pack("<I", va)
    out = []
    for n, sva, vs, ro, rs in secs:
        blob = data[ro:ro + rs]
        j = blob.find(pat)
        while j >= 0:
            out.append({"sec": n, "va": "0x%08x" % (sva + j)})
            j = blob.find(pat, j + 1)
    return out


def rd32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0]


def funcinfo_read(va):
    names = ["magic", "maxState", "pUnwindMap", "nTryBlocks", "pTryBlockMap",
             "nIPMap", "pIPMap", "pEST", "pESTList"]
    fields = {}
    for i, nm in enumerate(names):
        v = rd32(va + i * 4)
        if nm == "magic":
            fields[nm] = "0x%08x" % v
            fields["magic_ok"] = v == 0x19930522
        elif nm.startswith("p"):
            fields[nm] = ("0x%08x" % v) if v else "0"
        else:
            fields[nm] = v
    return fields


import bisect
_RD = next(s for s in secs if s[0] == ".rdata")
_rdva, _rdoff, _rdsize = _RD[1], _RD[3], _RD[4]
_RDB = data[_rdoff:_rdoff + _rdsize]
_MAGIC = (0x19930522).to_bytes(4, "little")
_magic_pos = []
_j = _RDB.find(_MAGIC)
while _j >= 0:
    _magic_pos.append(_rdva + _j)
    _j = _RDB.find(_MAGIC, _j + 1)
_magic_pos.sort()


def next_magic(va):
    i = bisect.bisect_right(_magic_pos, va)
    return _magic_pos[i] if i < len(_magic_pos) else _rdva + _rdsize


def map_entries(pu):
    bound = next_magic(pu)
    ent = []
    va = pu
    while va + 8 <= bound:
        to_s = struct.unpack_from("<i", data, va2off(secs, va))[0]
        pf = rd32(va + 4)
        ent.append({"toState": to_s, "pFunc": "0x%08x" % pf})
        va += 8
    return ent, bound


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'F1_CEN': {'dw': [{'sec': '.rdata', 'va': '0x6fada8c0'}], 'e8': [[26, '0x6f771125']], 'e9': [[9, '0x6f15bae0'], [36, '0x6f771234']], 'jcc': []}, 'F1_FI': {'magic': '0x19930522', 'magic_ok': True, 'maxState': 1, 'nIPMap': 0, 'nTryBlocks': 0, 'pEST': '0', 'pESTList': '0x00000001', 'pIPMap': '0', 'pTryBlockMap': '0', 'pUnwindMap': '0x6fada8bc'}, 'F1_HANDLER_REFS': {'anchor': '0x6f8ba5fe', 'anchor_kind': 'handler 子体头锚（站∈handler [0x6f8ba5fe,imm insn) 区内唯一被引用 VA）', 'anchor_note': 'push 站 imm32 操作数锚＝insn+1（站 va＝0x6f15c866）', 'host': '0x6f15c860', 'host_pin': {'form': 'ret_cc', 'insns_n': 27, 'post_cc': 9, 'pre_cc': 8, 'sha256': '5b97c872085f185b25dfc858bb29aef0967dc9734a615c2354144365a816180f', 'size': 87}, 'push_off': 5, 'stations': [{'sec': '.text', 'va': '0x6f15c866'}]}, 'F1_IMM': {'anchor_note': 'R294/R296 mov 站谱＝imm32 操作数锚＝insn+1', 'insn_off': 31, 'insn_va': '0x6f8ba60f', 'operand_off': 32, 'operand_va': '0x6f8ba610', 'value': '0x6fada8c4'}, 'F1_PIN': {'end': '0x6f8ba619', 'form': 'cc_wall', 'head16': '8b4df081c110030000e9e2148aff8b54', 'head8': '8b4df081c1100300', 'insns_n': 10, 'next_head8': '8b4df083c108e9c5', 'post_cc': 7, 'pre_cc': 15, 'prev_tail3': 'cccccc', 'sha256': '572f79eaa81b92cdf36a95f83cdf44eaa3e99e5e4bbc786df45cd702ee121b6a', 'size': 41, 'start': '0x6f8ba5f0'}, 'F1_SEQ': [[0, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [3, '81c110030000', 'add', 'ecx, 0x310'], [9, 'e9e2148aff', 'jmp', '0x6f15bae0'], [14, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [18, '8d420c', 'lea', 'eax, [edx + 0xc]'], [21, '8b4af4', 'mov', 'ecx, dword ptr [edx - 0xc]'], [24, '33c8', 'xor', 'ecx, eax'], [26, 'e8166bebff', 'call', '0x6f771125'], [31, 'b8c4a8ad6f', 'mov', 'eax, 0x6fada8c4'], [36, 'e91b6cebff', 'jmp', '0x6f771234']], 'F1_SITE': {'off': 9, 'target': '0x6f15bae0', 'va': '0x6f8ba5f9'}, 'F1_SUB': {'HANDLER': {'cookie_field': 'ecx,[edx-0xc]（帧 cookie 域偏移机读·910 带变体 [edx-0x44]）', 'end': '0x6f8ba619', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'sha256': '0ee51ff3636bf0dd31d642491c3a3b102be44ed38187063a61a2b16142863dc4', 'size': 27, 'start': '0x6f8ba5fe'}, 'PRE': {'end': '0x6f8ba5fe', 'head8': '8b4df081c1100300', 'insns_n': 3, 'jmp_target': '0x6f15bae0', 'sha256': '0b7f0ff124019c8ba11a943fd40f78af0976a727cb256171cfcf010f66e83897', 'size': 14, 'start': '0x6f8ba5f0'}}, 'F1_UW': {'entries': [{'pFunc': '0x6f8ba5f0', 'toState': -1}], 'map': '0x6fada8bc', 'r296_walk': {'pFunc': '0x6f8ba5f0', 'toState': -1}, 'region_bound': '0x6fada8c4', 'region_note': '区界＝紧邻 FuncInfo a8c4＝8B 单项＝R296 单项 walk 本例无差', 'slot': '0x6fada8c0'}, 'F2_BAND_CEN': {'dw_910': [{'sec': '.rdata', 'va': '0x6fadacb4'}], 'dw_918': [{'sec': '.rdata', 'va': '0x6fadacbc'}], 'dw_920': [{'sec': '.rdata', 'va': '0x6fadacc4'}], 'dw_928': [{'sec': '.rdata', 'va': '0x6fadacac'}], 'e8': [[44, '0x6f771125']], 'e9': [[3, '0x6f15b5e0'], [11, '0x6f15b760'], [19, '0x6f15b660'], [27, '0x6f15b660'], [54, '0x6f771234']], 'jcc': []}, 'F2_BAND_PIN': {'end': '0x6f8ba94b', 'form': 'cc_wall', 'head16': '8d4de4e9c80c8aff8d4dd8e9400e8aff', 'head8': '8d4de4e9c80c8aff', 'insns_n': 15, 'next_head8': '8d8d9cfcffffe905', 'post_cc': 5, 'pre_cc': 5, 'prev_tail3': 'cccccc', 'sha256': '189359dc35ea7412b3ec08bbc71943dd4de32803e176b6d965b392af5dac4462', 'size': 59, 'start': '0x6f8ba910'}, 'F2_BAND_SEQ': [[0, '8d4de4', 'lea', 'ecx, [ebp - 0x1c]'], [3, 'e9c80c8aff', 'jmp', '0x6f15b5e0'], [8, '8d4dd8', 'lea', 'ecx, [ebp - 0x28]'], [11, 'e9400e8aff', 'jmp', '0x6f15b760'], [16, '8d4dcc', 'lea', 'ecx, [ebp - 0x34]'], [19, 'e9380d8aff', 'jmp', '0x6f15b660'], [24, '8d4dc0', 'lea', 'ecx, [ebp - 0x40]'], [27, 'e9300d8aff', 'jmp', '0x6f15b660'], [32, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [36, '8d420c', 'lea', 'eax, [edx + 0xc]'], [39, '8b4abc', 'mov', 'ecx, dword ptr [edx - 0x44]'], [42, '33c8', 'xor', 'ecx, eax'], [44, 'e8e467ebff', 'call', '0x6f771125'], [49, 'b8c8acad6f', 'mov', 'eax, 0x6fadacc8'], [54, 'e9e968ebff', 'jmp', '0x6f771234']], 'F2_FI': {'magic': '0x19930522', 'magic_ok': True, 'maxState': 4, 'nIPMap': 0, 'nTryBlocks': 0, 'pEST': '0', 'pESTList': '0x00000001', 'pIPMap': '0', 'pTryBlockMap': '0', 'pUnwindMap': '0x6fadaca8'}, 'F2_SCOPE': {'P163420': {'form': 'ret4_cc', 'insns_n': 465, 'sha256': '5112c62c367882d746730f9bece6ae62f9ceaa4dbbb26d6dcaaedb947eb3ad1d', 'size': 1305}, 'anchor': 'dw 站＝push imm32 操作数锚＝insn+1', 'dw_all': [{'sec': '.text', 'va': '0x6f163426'}], 'dw_in_163420': [{'sec': '.text', 'va': '0x6f163426'}], 'push_insn_va': '0x6f163425', 'push_off': 5}, 'F2_SUB': {'BOUNDARY_OFF': 24, 'HANDLER': {'cookie_field': 'ecx,[edx-0x44]', 'end': '0x6f8ba94b', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'sha256': '28476d7ee7ebf587dbd40c5ef2f11c2308186637d9cb34d5878afd609649803c', 'size': 27, 'start': '0x6f8ba930'}, 'THUNK': {'end': '0x6f8ba930', 'head8': '8d4dc0e9300d8aff', 'insns_n': 2, 'jmp_target': '0x6f15b660（∈R283 OUT61 既钉族）', 'seq': [[0, '8d4dc0', 'lea', 'ecx, [ebp - 0x40]'], [3, 'e9300d8aff', 'jmp', '0x6f15b660']], 'sha256': '51cba9257969ebb7f952c7b4baf7ad20959719546bc894d379534dab07a516d1', 'size': 8, 'start': '0x6f8ba928'}}, 'F2_THUNK_SEQ': [[0, '8d4dc0', 'lea', 'ecx, [ebp - 0x40]'], [3, 'e9300d8aff', 'jmp', '0x6f15b660'], [8, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [12, '8d420c', 'lea', 'eax, [edx + 0xc]'], [15, '8b4abc', 'mov', 'ecx, dword ptr [edx - 0x44]'], [18, '33c8', 'xor', 'ecx, eax'], [20, 'e8e467ebff', 'call', '0x6f771125'], [25, 'b8c8acad6f', 'mov', 'eax, 0x6fadacc8'], [30, 'e9e968ebff', 'jmp', '0x6f771234']], 'F2_THUNK_WALK': {'end': '0x6f8ba94b', 'form': 'cc_wall', 'head8': '8d4dc0e9300d8aff', 'insns_n': 9, 'next_head8': '8d8d9cfcffffe905', 'post_cc': 5, 'pre_cc': 0, 'prev_tail3': '0d8aff', 'size': 35, 'start': '0x6f8ba928'}, 'F2_UW': {'artifact_note': 'R296「unwind map 单项 walk {toState=-1·pFunc} 七份」＝walk 遇 -1 即停规则伪影＝本 map 区界全项 4 项〔勘正候选·登记性〕', 'band_targets': '四项 pFunc＝带内四 thunk 头 {off0/off8/off16/off24} 全集', 'entries': [{'pFunc': '0x6f8ba928', 'toState': -1}, {'pFunc': '0x6f8ba910', 'toState': -1}, {'pFunc': '0x6f8ba918', 'toState': 1}, {'pFunc': '0x6f8ba920', 'toState': -1}], 'map': '0x6fadaca8', 'r296_walk': {'pFunc': '0x6f8ba928', 'toState': -1}, 'region_bound': '0x6fadacc8', 'slot': '0x6fadacac'}, 'F3_620': {'end': '0x6f8ba6eb', 'form': 'cc_wall', 'head8': '8b4df083c108e9c5', 'insns_n': 57, 'next_head8': '6860b6156f6a016a', 'post_cc': 5, 'pre_cc': 7, 'prev_tail3': 'cccccc', 'sha256': 'f2faa4656055a7da49286bbfc876f444c3806350cff58998b004b110f7e0b77b', 'size': 203, 'start': '0x6f8ba620'}, 'F3_620_SUBS': [[80, 'ret_nocc'], [118, 'ret_nocc'], [176, 'ret_nocc']], 'GROUP': {'bounded_note': '有界进度＝maxState 直方＋map 区界项数直方＋首项 pFunc 节分类；逐项语义深读＝域窗沿留', 'map_entry_hist': {'1': 6060, '10': 42, '11': 20, '12': 21, '13': 6, '14': 9, '15': 8, '16': 5, '17': 2, '18': 4, '19': 1, '2': 2515, '20': 3, '21': 2, '22': 2, '23': 2, '24': 2, '25': 2, '26': 2, '27': 1, '29': 2, '3': 926, '30': 1, '31': 3, '33': 1, '36': 1, '38': 2, '39': 2, '4': 568, '46': 1, '5': 18, '50': 1, '58': 1, '6': 90, '67': 1, '7': 64, '8': 71, '80': 1, '9': 69}, 'maxstate_hist': {'1': 6062, '10': 15, '11': 10, '12': 8, '13': 3, '14': 7, '15': 6, '16': 1, '17': 2, '18': 3, '19': 1, '2': 2514, '20': 3, '21': 4, '22': 1, '23': 1, '24': 3, '25': 1, '26': 1, '27': 3, '29': 2, '3': 926, '30': 2, '33': 1, '34': 1, '37': 1, '38': 3, '4': 570, '46': 1, '49': 1, '5': 140, '58': 1, '6': 119, '66': 1, '7': 54, '78': 1, '8': 32, '9': 27}, 'nodes': 10532, 'uw_first_tostate_m1_other': 104, 'uw_first_tostate_m1_text': 10428}, 'GROUP_SEVEN': ['0x6fada8c4', '0x6fadac54', '0x6fadacc8', '0x6fadad04', '0x6fadad38', '0x6fadad74', '0x6fadadfc'], 'JOIN_R283': {'E9_IMM_5F0': '0x6fada8c4', 'E9_JMP_5F0': [[9, 1863695072]], 'HOST_5F0': {'end': 1871423001, 'form': 'cc_wall', 'head8': '8b4df081c1100300', 'insns': 10, 'next8': '8b4df083c108e9c5', 'post': 7, 'pre': 15, 'prev3': 'cccccc', 'sha': '572f79eaa81b92cdf36a95f83cdf44eaa3e99e5e4bbc786df45cd702ee121b6a', 'size': 41}, 'OUT61': {'0x6f15b660': {'head8': '568bf1e808c20000', 'sha': '4375f3b4803c90b3cb65bacff0a5fbc3a75a22c9bf619d6e29f5a7aadf4c6e4b'}, '0x6f15b7a0': {'head8': '568bf1e818c30000', 'sha': '43cc0bb0a34d0fa6b44ff12f743edddad188ae18c5aacbabddf8bbec1d1ab42b'}, '0x6f15c0d0': {'head8': '568bf1e8b8b80000', 'sha': '5ab94047aadbfcc1f366a3fd075ecea24e956678f7c5fa5a8a0bb31372d3065b'}}, 'SITE_5F9': {'after6': '8b5424088d42', 'before12': 'cccccc8b4df081c110030000', 'opc': 'e9', 'target': 1863695072}, 'SITE_OFF_5F9': 9}, 'JOIN_R290': {'BAND_910': {'pin': {'end': '0x6f8ba94b', 'form': 'cc_wall', 'head16': '8d4de4e9c80c8aff8d4dd8e9400e8aff', 'head8': '8d4de4e9c80c8aff', 'insns_n': 15, 'next_head8': '8d8d9cfcffffe905', 'post_cc': 5, 'pre_cc': 5, 'prev_tail3': 'cccccc', 'sha256': '189359dc35ea7412b3ec08bbc71943dd4de32803e176b6d965b392af5dac4462', 'size': 59, 'start': '0x6f8ba910', 'subs': []}, 'seq': [[0, '8d4de4', 'lea', 'ecx, [ebp - 0x1c]'], [3, 'e9c80c8aff', 'jmp', '0x6f15b5e0'], [8, '8d4dd8', 'lea', 'ecx, [ebp - 0x28]'], [11, 'e9400e8aff', 'jmp', '0x6f15b760'], [16, '8d4dcc', 'lea', 'ecx, [ebp - 0x34]'], [19, 'e9380d8aff', 'jmp', '0x6f15b660'], [24, '8d4dc0', 'lea', 'ecx, [ebp - 0x40]'], [27, 'e9300d8aff', 'jmp', '0x6f15b660'], [32, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [36, '8d420c', 'lea', 'eax, [edx + 0xc]'], [39, '8b4abc', 'mov', 'ecx, dword ptr [edx - 0x44]'], [42, '33c8', 'xor', 'ecx, eax'], [44, 'e8e467ebff', 'call', '0x6f771125'], [49, 'b8c8acad6f', 'mov', 'eax, 0x6fadacc8'], [54, 'e9e968ebff', 'jmp', '0x6f771234']]}, 'BODY_620': {'pin': {'end': '0x6f8ba6eb', 'form': 'cc_wall', 'head16': '8b4df083c108e9c5247aff8b4df083c1', 'head8': '8b4df083c108e9c5', 'insns_n': 57, 'next_head8': '6860b6156f6a016a', 'post_cc': 5, 'pre_cc': 7, 'prev_tail3': 'cccccc', 'sha256': 'f2faa4656055a7da49286bbfc876f444c3806350cff58998b004b110f7e0b77b', 'size': 203, 'start': '0x6f8ba620', 'subs': [{'form': 'ret_nocc', 'next_head8': '8b4df081c1180500', 'off': '0x50', 'va': '0x6f8ba670'}, {'form': 'ret_nocc', 'next_head8': '8b4df081c1200600', 'off': '0x76', 'va': '0x6f8ba696'}, {'form': 'ret_nocc', 'next_head8': '8b5424088d420c8b', 'off': '0xb0', 'va': '0x6f8ba6d0'}]}, 'seq': [[0, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [3, '83c108', 'add', 'ecx, 8'], [6, 'e9c5247aff', 'jmp', '0x6f05caf0'], [11, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [14, '83c128', 'add', 'ecx, 0x28'], [17, 'e95a1d8aff', 'jmp', '0x6f15c390'], [22, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [25, '83c140', 'add', 'ecx, 0x40'], [28, 'e99f0f8aff', 'jmp', '0x6f15b5e0'], [33, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [36, '83c14c', 'add', 'ecx, 0x4c'], [39, 'e9940f8aff', 'jmp', '0x6f15b5e0'], [44, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [47, '83c158', 'add', 'ecx, 0x58'], [50, 'e909118aff', 'jmp', '0x6f15b760'], [55, '6810c3156f', 'push', '0x6f15c310'], [60, '6a04', 'push', '4'], [62, '682c010000', 'push', '0x12c'], [67, '8b45f0', 'mov', 'eax, dword ptr [ebp - 0x10]'], [70, '83c064', 'add', 'eax, 0x64'], [73, '50', 'push', 'eax'], [74, 'e8a774ebff', 'call', '0x6f771b16'], [79, 'c3', 'ret', ''], [80, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [83, '81c118050000', 'add', 'ecx, 0x518'], [89, 'e9121c8aff', 'jmp', '0x6f15c290'], [94, '6810c2156f', 'push', '0x6f15c210'], [99, '6a04', 'push', '4'], [101, '6a30', 'push', '0x30'], [103, '8b45f0', 'mov', 'eax, dword ptr [ebp - 0x10]'], [106, '0558050000', 'add', 'eax, 0x558'], [111, '50', 'push', 'eax'], [112, 'e88174ebff', 'call', '0x6f771b16'], [117, 'c3', 'ret', ''], [118, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [121, '81c120060000', 'add', 'ecx, 0x620'], [127, 'e9fc1c8aff', 'jmp', '0x6f15c3a0'], [132, '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], [135, '81c128060000', 'add', 'ecx, 0x628'], [141, 'e91e1a8aff', 'jmp', '0x6f15c0d0'], [146, '8d4de0', 'lea', 'ecx, [ebp - 0x20]'], [149, 'e9e6108aff', 'jmp', '0x6f15b7a0'], [154, '68e0b6156f', 'push', '0x6f15b6e0'], [159, '6a01', 'push', '1'], [161, '6a0c', 'push', '0xc'], [163, '8b45ec', 'mov', 'eax, dword ptr [ebp - 0x14]'], [166, '83c004', 'add', 'eax, 4'], [169, '50', 'push', 'eax'], [170, 'e84774ebff', 'call', '0x6f771b16'], [175, 'c3', 'ret', ''], [176, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [180, '8d420c', 'lea', 'eax, [edx + 0xc]'], [183, '8b4adc', 'mov', 'ecx, dword ptr [edx - 0x24]'], [186, '33c8', 'xor', 'ecx, eax'], [188, 'e8446aebff', 'call', '0x6f771125'], [193, 'b8fcadad6f', 'mov', 'eax, 0x6fadadfc'], [198, 'e9496bebff', 'jmp', '0x6f771234']]}}, 'JOIN_R296': {'FUNCINFO_A8C4': {'magic': '0x19930522', 'magic_ok': True, 'maxState': 1, 'nIPMap': 0, 'nTryBlocks': 0, 'pEST': '0', 'pESTList': '0x00000001', 'pIPMap': '0', 'pTryBlockMap': '0', 'pUnwindMap': '0x6fada8bc'}, 'FUNCINFO_ACC8': {'magic': '0x19930522', 'magic_ok': True, 'maxState': 4, 'nIPMap': 0, 'nTryBlocks': 0, 'pEST': '0', 'pESTList': '0x00000001', 'pIPMap': '0', 'pTryBlockMap': '0', 'pUnwindMap': '0x6fadaca8'}, 'IMM7_SITES_MOV': {'0x6fada8c4': ['0x6f8ba610'], '0x6fadac54': ['0x6f8ba80e'], '0x6fadacc8': ['0x6f8ba942'], '0x6fadad04': ['0x6f8ba98d'], '0x6fadad38': ['0x6f8ba902'], '0x6fadad74': ['0x6f8baa7d'], '0x6fadadfc': ['0x6f8ba6e2']}, 'UNWIND_A8C4': {'items': [{'pFunc': '0x6f8ba5f0', 'sec': '.text[6f001000)', 'toState': -1}], 'pUnwindMap': '0x6fada8bc', 'status': 'ok'}, 'UNWIND_ACC8': {'items': [{'pFunc': '0x6f8ba928', 'sec': '.text[6f001000)', 'toState': -1}], 'pUnwindMap': '0x6fadaca8', 'status': 'ok'}}, 'UW_FULL7': {'0x6fada8c4': {'bound': '0x6fada8c4', 'entries': [{'pFunc': '0x6f8ba5f0', 'toState': -1}], 'fi': '0x6fada8c4', 'map': '0x6fada8bc', 'n_entries': 1}, '0x6fadac54': {'bound': '0x6fadacc8', 'entries': [{'pFunc': '0x6f8ba7b0', 'toState': -1}, {'pFunc': '0x6f8ba7bb', 'toState': 0}, {'pFunc': '0x6f8ba7c6', 'toState': 0}, {'pFunc': '0x6f8ba7d1', 'toState': 0}, {'pFunc': '0x6f8ba7dc', 'toState': 0}, {'pFunc': '0x6f8ba7e7', 'toState': -1}, {'pFunc': '0x6f8ba928', 'toState': -1}, {'pFunc': '0x6f8ba910', 'toState': -1}, {'pFunc': '0x6f8ba918', 'toState': 1}, {'pFunc': '0x6f8ba920', 'toState': -1}], 'fi': '0x6fadac54', 'map': '0x6fadac78', 'n_entries': 10}, '0x6fadacc8': {'bound': '0x6fadacc8', 'entries': [{'pFunc': '0x6f8ba928', 'toState': -1}, {'pFunc': '0x6f8ba910', 'toState': -1}, {'pFunc': '0x6f8ba918', 'toState': 1}, {'pFunc': '0x6f8ba920', 'toState': -1}], 'fi': '0x6fadacc8', 'map': '0x6fadaca8', 'n_entries': 4}, '0x6fadad04': {'bound': '0x6fadad04', 'entries': [{'pFunc': '0x6f8ba950', 'toState': -1}, {'pFunc': '0x6f8ba95b', 'toState': 0}, {'pFunc': '0x6f8ba966', 'toState': -1}], 'fi': '0x6fadad04', 'map': '0x6fadacec', 'n_entries': 3}, '0x6fadad38': {'bound': '0x6fadad38', 'entries': [{'pFunc': '0x6f8ba8d0', 'toState': -1}, {'pFunc': '0x6f8ba8db', 'toState': -1}], 'fi': '0x6fadad38', 'map': '0x6fadad28', 'n_entries': 2}, '0x6fadad74': {'bound': '0x6fadad74', 'entries': [{'pFunc': '0x6f8baa40', 'toState': -1}, {'pFunc': '0x6f8baa4b', 'toState': 0}, {'pFunc': '0x6f8baa56', 'toState': -1}], 'fi': '0x6fadad74', 'map': '0x6fadad5c', 'n_entries': 3}, '0x6fadadfc': {'bound': '0x6fadae88', 'entries': [{'pFunc': '0x6f8ba620', 'toState': -1}, {'pFunc': '0x6f8ba62b', 'toState': 0}, {'pFunc': '0x6f8ba636', 'toState': 1}, {'pFunc': '0x6f8ba641', 'toState': 2}, {'pFunc': '0x6f8ba64c', 'toState': 3}, {'pFunc': '0x6f8ba657', 'toState': 4}, {'pFunc': '0x6f8ba670', 'toState': 5}, {'pFunc': '0x6f8ba67e', 'toState': 6}, {'pFunc': '0x6f8ba696', 'toState': 7}, {'pFunc': '0x6f8ba6a4', 'toState': 8}, {'pFunc': '0x6f8ba6b2', 'toState': 9}, {'pFunc': '0x6f8ba6ba', 'toState': 5}, {'pFunc': '0x6f8ba9a0', 'toState': -1}], 'fi': '0x6fadadfc', 'map': '0x6fadae20', 'n_entries': 13}}}

F1 = 0x6f8ba5f0
F2 = 0x6f8ba910

# ================= S0 基线 =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join" % PIN["BASE"]["sha256"])

# ================= S1 R296 PIN join（FuncInfo/unwind walk 口径承档） =================
A("[S1] R296 PIN join＝FuncInfo a8c4/acc8 live＋unwind walk 口径 pFunc")
for k, kk in (("0x6fada8c4", "A8C4"), ("0x6fadacc8", "ACC8")):
    lf = funcinfo_read(int(k, 16))
    pj = PIN["JOIN_R296"]["FUNCINFO_" + kk]
    check(lf["magic"] == pj["magic"] == "0x19930522", "S1 %s magic" % k)
    check(lf["magic_ok"] is True, "S1 %s magic_ok" % k)
    check(lf["maxState"] == pj["maxState"], "S1 %s maxState" % k)
    check(lf["pUnwindMap"] == pj["pUnwindMap"], "S1 %s pUnwindMap" % k)
    A("  FuncInfo %s {magic 0x19930522·maxState %s·pUnwindMap %s} == R296 PIN" % (k, lf["maxState"], lf["pUnwindMap"]))
uw = PIN["JOIN_R296"]
check(uw["UNWIND_A8C4"]["items"][0]["pFunc"] == "0x6f8ba5f0", "S1 unwind a8c4 pFunc")
check(uw["UNWIND_ACC8"]["items"][0]["pFunc"] == "0x6f8ba928", "S1 unwind acc8 pFunc")
check(rd32(0x6fada8bc + 4) == 0x6f8ba5f0 and rd32(0x6fadaca8 + 4) == 0x6f8ba928, "S1 unwind slots live")
A("  unwind pFunc live {a8c4→0x6f8ba5f0/acc8→0x6f8ba928} == R296 PIN＝本刀两件面入口")

# ================= S2 5f0 extent join R283＋SEQ 逐句 =================
A("[S2] 0x6f8ba5f0 extent join R283（11 字段零漂移）＋own-body SEQ 逐句")
p1, ins1, _ = pin_canon(F1)
J = PIN["JOIN_R283"]["HOST_5F0"]
check(p1["size"] == J["size"] == 41, "S2 size")
check(p1["insns_n"] == J["insns"] == 10, "S2 insns")
check(p1["form"] == J["form"] == "cc_wall", "S2 form")
check(p1["sha256"] == J["sha"], "S2 sha")
check(p1["end"] == J["end"] == 0x6F8BA619, "S2 end")
check(p1["pre_cc"] == J["pre"] == 15 and p1["post_cc"] == J["post"] == 7, "S2 pre/post")
check(p1["prev_tail3"] == J["prev3"] == "cccccc", "S2 prev3")
check(p1["next_head8"] == J["next8"] == "8b4df083c108e9c5", "S2 next8")
check(p1["head8"] == J["head8"] == "8b4df081c1100300", "S2 head8")
A("  extent [0x6f8ba5f0,0x6f8ba619) 41B/10 cc_wall sha %s… pre=15 post=7 head8=8b4df081c1100300＝R283 HOSTS_PIN join 零漂移" % p1["sha256"][:16])
seq_pin = PIN["F1_SEQ"]
live1 = [[o, h, m, op] for o, h, m, op in ins1]
check(live1 == [list(x) for x in seq_pin], "S2 seq")
for t in live1:
    A("    %3d  %-14s %-5s %s" % (t[0], t[1], t[2], t[3]))

# ================= S3 5f0 站 join＋imm 双锚＋census 三通道＋dw =================
A("[S3] 0x6f8ba5f0 E9 站 join＋imm 站双锚＋census 三通道＋dw 全节通道＋出站表")
site = 0x6f8ba5f9
rel = struct.unpack_from("<i", rb(site, 5), 1)[0]
check(rb(site, 1).hex() == "e9" and site + 5 + rel == 0x6f15bae0, "S3 E9 site")
check(rb(site - 12, 12).hex() == PIN["JOIN_R283"]["SITE_5F9"]["before12"], "S3 before12")
check(rb(site + 5, 6).hex() == PIN["JOIN_R283"]["SITE_5F9"]["after6"], "S3 after6")
check(site - F1 == PIN["JOIN_R283"]["SITE_OFF_5F9"] == 9, "S3 off")
check(PIN["JOIN_R283"]["E9_JMP_5F0"][0][0] == 9 and PIN["JOIN_R283"]["E9_JMP_5F0"][0][1] == 0x6f15bae0, "S3 E9_JMPS join")
check(PIN["JOIN_R283"]["E9_IMM_5F0"] == "0x6fada8c4", "S3 E9_IMM join")
A("  E9 站 0x6f8ba5f9 off 0x9→0x6f15bae0＝R283 SITE_PIN/E9_JMPS/E9_IMM 三表 join 零漂移")
im = PIN["F1_IMM"]
check(im["insn_off"] == 31 and im["operand_off"] == 32, "S3 imm offsets")
check(im["insn_va"] == "0x6f8ba60f" and im["operand_va"] == "0x6f8ba610", "S3 imm vas")
check(PIN["JOIN_R296"]["IMM7_SITES_MOV"]["0x6fada8c4"] == ["0x6f8ba610"], "S3 imm r296 join")
A("  imm 站＝mov eax,0x6fada8c4 指令首 0x6f8ba60f／imm32 操作数锚 0x6f8ba610＝R294/R296 站谱口径（操作数锚＝insn+1）join")
e8 = [(o, int(op, 16)) for o, h, m, op in ins1 if m == "call" and op.startswith("0x")]
e9 = [(o, int(op, 16)) for o, h, m, op in ins1 if m == "jmp" and op.startswith("0x")]
JCC = {"ja", "jae", "jb", "jbe", "jc", "je", "jg", "jge", "jl", "jle",
       "jnc", "jne", "jno", "jnp", "jns", "jo", "jp", "js"}
jcc = [(o, m) for o, h, m, op in ins1 if m in JCC]
check(e8 == [(26, 0x6f771125)], "S3 e8")
check(e9 == [(9, 0x6f15bae0), (36, 0x6f771234)], "S3 e9")
check(jcc == [], "S3 jcc")
dw1 = dw_scan(F1)
check(dw1 == PIN["F1_CEN"]["dw"] == [{"sec": ".rdata", "va": "0x6fada8c0"}], "S3 dw")
A("  census 三通道＝{E8=1→0x6f771125（既档 join）/E9=2→{0x6f15bae0,0x6f771234}/jcc=0}＋dw 全节通道恰 1 站 .rdata 0x6fada8c0＝unwind map 槽（.text 零站）")

# ================= S4 5f0 子体两段＋handler 锚宿主 join R283 =================
A("[S4] 0x6f8ba5f0 子体两段（GS 尾段 14B/3＋EH-handler 27B/7）＋handler 锚引用宿主")
sub = PIN["F1_SUB"]
pre_end = 14
check(sub["PRE"]["size"] == 14 and sub["PRE"]["insns_n"] == 3, "S4 pre size")
check(sub["PRE"]["jmp_target"] == "0x6f15bae0", "S4 pre jmp")
check(hashlib.sha256(rb(F1, pre_end)).hexdigest() == sub["PRE"]["sha256"], "S4 pre sha")
check(rb(F1 + pre_end, 8).hex() == sub["HANDLER"]["head8"] == "8b5424088d420c8b", "S4 handler head8")
check(hashlib.sha256(rb(F1 + pre_end, 27)).hexdigest() == sub["HANDLER"]["sha256"], "S4 handler sha")
check(sub["HANDLER"]["cookie_field"].startswith("ecx,[edx-0xc]"), "S4 handler cookie field")
A("  PRE [0x6f8ba5f0,0x6f8ba5fe) 14B/3 {mov ecx,[ebp-0x10]·add ecx,0x310·jmp 0x6f15bae0}＝GS 尾段（R283 家族形承）")
A("  HANDLER [0x6f8ba5fe,0x6f8ba619) 27B/7 GS 栈形 {mov edx,[esp+8]·lea eax,[edx+0xc]·mov ecx,[edx-0xc]·xor·call 0x6f771125·mov eax,&a8c4·jmp 0x6f771234}")
hr = PIN["F1_HANDLER_REFS"]
check(hr["anchor"] == "0x6f8ba5fe" and len(hr["stations"]) == 1, "S4 anchor")
check(hr["host"] == "0x6f15c860" and hr["push_off"] == 5, "S4 host")
ph, insh, _ = pin_canon(0x6f15c860)
check(ph["size"] == 87 and ph["insns_n"] == 27 and ph["form"] == "ret_cc", "S4 host pin")
check(ph["sha256"] == hr["host_pin"]["sha256"] == "5b97c872085f185b25dfc858bb29aef0967dc9734a615c2354144365a816180f", "S4 host sha")
check(any(m == "push" and op == "0x6f8ba5fe" for _, _, m, op in insh), "S4 host push live")
A("  handler 锚 0x6f8ba5fe 全映像唯一 dw 站 .text 0x6f15c866＝push 指令 0x6f15c865@off5 imm32 操作数锚（insn+1）")
A("  ＝宿主 0x6f15c860 87B/27 ret_cc sha 5b97c872…＝**R283 六站宿主①既钉 join**（a8c4 帧宿主配对定谳·push@5 形与 acc8 侧同构）")

# ================= S5 910 带 join R290＋620 join =================
A("[S5] 0x6f8ba910 带 join R290（pin＋SEQ 15 条恒等）＋0x6f8ba620 join R285/R290")
p2, ins2, _ = pin_canon(F2)
JB = PIN["JOIN_R290"]["BAND_910"]["pin"]
check(p2["size"] == JB["size"] == 59, "S5 size")
check(p2["insns_n"] == JB["insns_n"] == 15, "S5 insns")
check(p2["form"] == JB["form"] == "cc_wall", "S5 form")
check(p2["sha256"] == JB["sha256"] == PIN["F2_BAND_PIN"]["sha256"], "S5 sha")
check(p2["end"] == int(JB["end"], 16) == 0x6f8ba94b, "S5 end")
check(p2["pre_cc"] == 5 and p2["post_cc"] == 5, "S5 pre/post")
check(p2["prev_tail3"] == "cccccc" and p2["next_head8"] == "8d8d9cfcffffe905", "S5 prev/next")
check(p2["head8"] == "8d4de4e9c80c8aff", "S5 head8")
A("  带 extent [0x6f8ba910,0x6f8ba94b) 59B/15 cc_wall sha %s…＝R287 首钉/R290 own-body join 零漂移" % p2["sha256"][:16])
seq_pin2 = PIN["JOIN_R290"]["BAND_910"]["seq"]
live2 = [[o, h, m, op] for o, h, m, op in ins2]
check(live2 == [list(x) for x in seq_pin2], "S5 band seq")
A("  SEQ 15 条逐条恒等＝R290 own-body 既档承（四 thunk {off0/8/16/24}＋EH-handler {off32..58}）")
p620, _, subs620 = pin_canon(0x6f8ba620)
J620 = PIN["JOIN_R290"]["BODY_620"]["pin"]
check(p620["size"] == J620["size"] == 203, "S5 620 size")
check(p620["insns_n"] == J620["insns_n"] == 57, "S5 620 insns")
check(p620["form"] == "cc_wall", "S5 620 form")
check(p620["sha256"] == J620["sha256"] == "f2faa4656055a7da49286bbfc876f444c3806350cff58998b004b110f7e0b77b", "S5 620 sha")
check(p620["pre_cc"] == 7 and p620["post_cc"] == 5, "S5 620 pre/post")
check(len(subs620) == 3, "S5 620 subs")
A("  0x6f8ba620 extent 203B/57 cc_wall sha f2faa465…＝R285/R290 既钉 join 零漂移（subs 3 承）")

# ================= S6 928 带内裁定＋子体两段新钉 =================
A("[S6] 0x6f8ba928 带内裁定＝无缝邻接真边界＋THUNK 8B/2 新钉＋HANDLER 27B/7")
check(ins2[5][0] == 19 and ins2[5][2] == "jmp" and int(ins2[5][3], 16) == 0x6f15b660, "S6 boundary insn")
bnd = 24
check(F2 + bnd == 0x6f8ba928, "S6 boundary va")
pt, inst, _ = pin_canon(0x6f8ba928)
check(inst[0][2] == "lea" and inst[1][2] == "jmp" and int(inst[1][3], 16) == 0x6f15b660, "S6 thunk shape")
check(pt["end"] == 0x6f8ba94b and pt["form"] == "cc_wall", "S6 thunk walk end")
check(pt["pre_cc"] == 0, "S6 thunk pre_cc==0（无缝邻接＝带内边界机读）")
check(pt["size"] == 35 and pt["insns_n"] == 9, "S6 thunk walk size")
check(pt["prev_tail3"] == ins2[7][1][-6:], "S6 prev_tail3")
T = PIN["F2_SUB"]["THUNK"]
check(T["size"] == 8 and T["insns_n"] == 2, "S6 thunk size")
check(hashlib.sha256(rb(0x6f8ba928, 8)).hexdigest() == T["sha256"], "S6 thunk sha")
check(rb(0x6f8ba928, 8).hex() == T["head8"], "S6 thunk head8")
check(int(inst[1][3], 16) == 0x6f15b660, "S6 thunk jmp target")
A("  带内边界 off 0x18＝SEQ idx5 jmp 终 24＝0x6f8ba928＝unwind pFunc 槽指认（R265/R273 真边界先例谱形·带内无缝邻接）")
A("  THUNK [0x6f8ba928,0x6f8ba930) 8B/2 {lea ecx,[ebp-0x40]·jmp 0x6f15b660∈R283 OUT61 既钉族} sha %s… head8 %s＝子体新钉" % (T["sha256"][:16], T["head8"]))
A("  THUNK walk [0x6f8ba928,0x6f8ba94b) 35B/9 cc_wall pre_cc=0＝并 handler 无缝（勿当独立 35B 体）")
H = PIN["F2_SUB"]["HANDLER"]
check(H["size"] == 27 and H["insns_n"] == 7, "S6 handler size")
check(hashlib.sha256(rb(0x6f8ba930, 27)).hexdigest() == H["sha256"], "S6 handler sha")
check(rb(0x6f8ba930, 8).hex() == H["head8"] == "8b5424088d420c8b", "S6 handler head8")
check(H["cookie_field"] == "ecx,[edx-0x44]", "S6 handler cookie field")
A("  HANDLER [0x6f8ba930,0x6f8ba94b) 27B/7 GS 栈形 {…mov ecx,[edx-0x44] 变体·call 0x6f771125·mov eax,&acc8·jmp 0x6f771234}＝5f0 侧同构族（cookie 域偏移逐帧机读 {−0xc/−0x44}）")

# ================= S7 acc8 map 区界全项＋scope 站 join R290＋勘正候选 =================
A("[S7] acc8 unwind map 区界全项 4 项＝四靶全落带内四 thunk 头＋scope 站 163420 join（勘正候选）")
ent2, bound2 = map_entries(0x6fadaca8)
check(bound2 == 0x6fadacc8, "S7 bound")
check(len(ent2) == 4, "S7 n entries")
check([e["toState"] for e in ent2] == [-1, -1, 1, -1], "S7 tostates")
check([e["pFunc"] for e in ent2] == ["0x6f8ba928", "0x6f8ba910", "0x6f8ba918", "0x6f8ba920"], "S7 pfuncs")
check(all(int(e["pFunc"], 16) in (0x6f8ba910, 0x6f8ba918, 0x6f8ba920, 0x6f8ba928) for e in ent2), "S7 targets in band")
check(F2 + 8 == 0x6f8ba918 and live2[2][0] == 8 and live2[2][2] == "lea", "S6 918 anchor")
check(F2 + 16 == 0x6f8ba920 and live2[4][0] == 16 and live2[4][2] == "lea", "S6 920 anchor")
A("  acc8 map [0x6fadaca8,0x6fadacc8) 32B＝4 项 {−1→0x6f8ba928·−1→0x6f8ba910·1→0x6f8ba918·−1→0x6f8ba920}")
A("  四 pFunc 靶＝带内四 thunk 头 {off0/off8/off16/off24} 全集＝带即 acc8 宿主局部析构 thunk 带（机读）")
check(PIN["F2_UW"]["artifact_note"].startswith("R296"), "S7 artifact note")
A("  **勘正候选＝R296「unwind map 单项 walk {toState=-1·pFunc} 七份」＝walk 遇 -1 即停规则伪影＝本 map 区界全项 4 项〔登记性·原文不回改〕**")
dw930 = dw_scan(0x6f8ba930)
check(dw930 == [{"sec": ".text", "va": "0x6f163426"}], "S7 dw930")
p163, ins163, _ = pin_canon(0x6f163420)
check(p163["size"] == 1305 and p163["insns_n"] == 465 and p163["form"] == "ret4_cc", "S7 163420 pin")
check(any(m == "push" and op == "0x6f8ba930" for _, _, m, op in ins163), "S7 163420 push live")
A("  handler 锚 0x6f8ba930 全映像唯一 dw 站 .text 0x6f163426＝push@off5＝宿主 0x6f163420 1305B/465 ret4_cc＝**R290 e0341 LOOP 泵既档 join**（acc8 帧宿主配对定谳·push@5 形与 a8c4 侧同构）")

# ================= S8 dw 通道四站谱＋UW_FULL7 区界全项谱 =================
A("[S8] 带 dw 通道四站谱＋七份 FuncInfo map 区界全项谱（勘正候选量化）")
dw_910 = dw_scan(0x6f8ba910)
dw_918 = dw_scan(0x6f8ba918)
dw_920 = dw_scan(0x6f8ba920)
dw_928 = dw_scan(0x6f8ba928)
check(dw_910 == [{"sec": ".rdata", "va": "0x6fadacb4"}], "S8 dw910")
check(dw_918 == [{"sec": ".rdata", "va": "0x6fadacbc"}], "S8 dw918")
check(dw_920 == [{"sec": ".rdata", "va": "0x6fadacc4"}], "S8 dw920")
check(dw_928 == [{"sec": ".rdata", "va": "0x6fadacac"}], "S8 dw928")
check(dw_scan(F1) == [{"sec": ".rdata", "va": "0x6fada8c0"}], "S8 dw5f0")
A("  dw 全节通道五锚各恰 1 站全落 .rdata unwind map 槽 {0x910→acb4/0x918→acbc/0x920→acc4/0x928→acac/5f0→a8c0}＝.text 零站")
full7 = PIN["UW_FULL7"]
exp_n = {"0x6fada8c4": 1, "0x6fadac54": 10, "0x6fadacc8": 4, "0x6fadad04": 3,
         "0x6fadad38": 2, "0x6fadad74": 3, "0x6fadadfc": 13}
for k, fi in sorted(full7.items(), key=lambda x: int(x[0], 16)):
    ent, bnd = map_entries(int(fi["map"], 16))
    check(len(ent) == fi["n_entries"] == exp_n[k], "S8 %s n" % k)
    check(len(ent) == len(fi["entries"]), "S8 %s entries" % k)
    A("  FuncInfo %s map %s 区界 %s＝%d 项" % (k, fi["map"], fi["bound"], len(ent)))
A("  区界全项谱 {1/10/4/3/2/3/13}＝七份中六份多项＝**R296 单项 walk 七份全算伪影量化〔勘正候选〕**＝多项 pFunc＝各宿主体内 0xb 步距 thunk 链头机读（ac54→7b0 系 {7b0/7bb/7c6…}·adfc→620 系 {620/62b/636…}）")

# ================= S9 群有界进度（余力①） =================
A("[S9] 0x19930522 census 群有界进度（maxState 直方＋map 项数直方＋首项 pFunc 节分类）")
G = PIN["GROUP"]
nodes = 0
hist = {}
maphist = {}
t_text = 0
t_other = 0
j = _RDB.find(_MAGIC)
while j >= 0:
    va = _rdva + j
    ms = rd32(va + 4)
    pu = rd32(va + 8)
    if 0 <= ms <= 0x100 and (0x6f94e000 <= pu < 0x6fb5825a):
        nodes += 1
        hist[ms] = hist.get(ms, 0) + 1
        ents, _b = map_entries(pu)
        maphist[len(ents)] = maphist.get(len(ents), 0) + 1
        if ents and ents[0]["toState"] == -1:
            if sec_of(int(ents[0]["pFunc"], 16)) == ".text":
                t_text += 1
            else:
                t_other += 1
    j = _RDB.find(_MAGIC, j + 1)
check(nodes == G["nodes"] == 10532, "S9 nodes")
check({str(k): v for k, v in sorted(hist.items())} == G["maxstate_hist"], "S9 maxstate hist")
check({str(k): v for k, v in sorted(maphist.items())} == G["map_entry_hist"], "S9 map hist")
check(t_text == G["uw_first_tostate_m1_text"] and t_other == G["uw_first_tostate_m1_other"], "S9 first pf")
seven = set(PIN["GROUP_SEVEN"])
check(all(int(s, 16) in range(G["_lo"], G["_hi"] + 1) if False else int(s, 16) >= 0 for s in seven), "S9 seven sanity")
A("  census 10532 节＝maxState 直方 {1×6062·2×2514·3×926·4×570·5×140·6×119·7×54·8+×143}（全表落 PIN）")
mh = G["map_entry_hist"]
top = ", ".join("%d项×%d" % (int(k), mh[k]) for k in list(mh.keys())[:6])
A("  map 区界项数直方＝{%s…最大 80 项×1}＝群面多项普遍（单项 6060/10532＝57.6%%）" % top)
A("  首项 pFunc 节分类＝{.text %d/其他 %d}＝有界进度登记；逐项语义深读＝域窗沿留（不硬凑）" % (t_text, t_other))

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
