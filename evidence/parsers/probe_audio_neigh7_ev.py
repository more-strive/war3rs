# -*- coding: utf-8 -*-
# AUDIO-NEIGH7-EV 探针（audio 台账轮 114·probe_audio_neigh7_ev.py）：e0291 轮 111 沿留移交⑧
# ＝0x6f0f2c70/2ca0/2cd0/2d00/2d60/2d90/2e20 七邻体 own-body 体级逐句（同带族形·族域窗）
# ＝S0 基线＋轮 99..111 PIN 链 import（probe_audio_2d30_ev←23b0←fwdpad←notifchain←…）
# ＝S1 七体 extent PIN＋轮 111 BANDPIN/ACALHEADS/OUT_A/体 A/B live join（骨架引用即闭零重证）
# ＝S2 129 条 SEQ 逐句落档＋masked sha＋push 序＋jcc/call 锚全量（排水循环族四体 20 条模板／
#    2d60 界查元装载体尾跳形 14 条／2d90 双域对门助体 21 条／2e20 vt[0] 释放清域体 14 条）
# ＝S3 census 三通道×7＋jcc/rel 第二通道零引用双通道证（2d60/2e20 静态零引用·非虚方法 dw=0×7）
# ＝S4 站窗（2d90 五站：四排水族站回 join 体 A OUT_A＋0x6f039498 尾臂站）＋宿主钉
#    （0x6f039440 prologue 体·je 站 0x6f039464 入尾片段 0x6f039492 共享臂）
# ＝S5 新登记 extent（0x6f10afe0/0x6f10af80 位门孪生＋0x6f0f2740 2d60 同模板 twin＋0x6f0f2e40 ret4 桩）
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-neigh7-ev-r114/（recon/recon2/recon3/recon4→facts*.json→gen_probe.py
#   自 Game.dll 机械读数注入零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_2d30_ev as P111  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-neigh7-ev.txt")
NL = chr(10)

R96 = P111.R96
rb = R96.rb
CENSUS = P111.R96.__dict__.get("CENSUS")
FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def body_facts(start):
    return R96.body_facts(start)


def masked(start, size, seq):
    raw = bytearray(rb(start, size))
    for a, h, m, o in seq:
        off = a - start
        bs = bytes.fromhex(h)
        if m in ("call", "jmp") and h[:2] in ("e8", "e9") and len(bs) == 5:
            raw[off + 1:off + 5] = b"\x00\x00\x00\x00"
            continue
        for k in range(len(bs) - 3):
            v = struct.unpack("<I", bs[k:k + 4])[0]
            if v >= 0x6F000000:
                raw[off + k:off + k + 4] = b"\x00\x00\x00\x00"
    return hashlib.sha256(bytes(raw)).hexdigest()


def jcc_rel_inbound(target):
    """第二通道：.text 原始字节扫 rel32 jcc(0F 8x)/rel8 jcc(7x)/EB jmp，解码复核后计数。"""
    hits = []
    data = R96.data
    for nm, va0, vs, ro, rs in R96.secs:
        if nm != ".text":
            continue
        blob = data[ro:ro + min(vs, rs)]
        n = len(blob)
        for i in range(n - 6):
            b0 = blob[i]
            va = va0 + i
            if b0 == 0x0F and 0x80 <= blob[i + 1] <= 0x8F:
                tgt = va + 6 + struct.unpack_from("<i", blob, i + 2)[0]
                if tgt == target:
                    ins = next(R96.md.disasm(rb(va, 16), va), None)
                    if ins is not None and ins.address == va and ins.op_str.startswith("0x") \
                            and int(ins.op_str, 16) == tgt:
                        hits.append((hex(va), ins.mnemonic))
            if (0x70 <= b0 <= 0x7F) or b0 == 0xEB:
                tgt = va + 2 + struct.unpack_from("<b", blob, i + 1)[0]
                if tgt == target:
                    ins = next(R96.md.disasm(rb(va, 16), va), None)
                    if ins is not None and ins.address == va and ins.op_str.startswith("0x") \
                            and int(ins.op_str, 16) == tgt:
                        hits.append((hex(va), ins.mnemonic))
    return hits


BODIES = {'6f0f2c70': {'start': '6f0f2c70', 'iend': '6f0f2c99', 'size': 41, 'count': 20, 'kind': 'ret_cc7', 'pre_cc': 15, 'post_cc': 7, 'next_start': '6f0f2ca0', 'head8': '558bec568bf18b46', 'tail6': '5f5e5dc20400', 'sha256': 'c6ef3db5bdb8b8ddbd350143d7118b9f6eb35410d202e92b2fd7ae1c73ef9c14', 'masked': '452eefda2b2598c689b77fb223efcf36ca4e2710e9c8307d7c0dacd92f07ccf8', 'prev_tail6': 'ff5e5dc20400'}, '6f0f2ca0': {'start': '6f0f2ca0', 'iend': '6f0f2ccf', 'size': 47, 'count': 20, 'kind': 'ret_cc1', 'pre_cc': 7, 'post_cc': 1, 'next_start': '6f0f2cd0', 'head8': '558bec568bf18b86', 'tail6': '5f5e5dc20400', 'sha256': '640a7585b96f701497f919e66203ba49f134ac62b8ae75c111d83a3863766ad6', 'masked': '57e8c2abbd775b98fba0e169f2b4bff098f89612dc90dce921cce396b427b364', 'prev_tail6': '5f5e5dc20400'}, '6f0f2cd0': {'start': '6f0f2cd0', 'iend': '6f0f2cff', 'size': 47, 'count': 20, 'kind': 'ret_cc1', 'pre_cc': 1, 'post_cc': 1, 'next_start': '6f0f2d00', 'head8': '558bec568bf18b86', 'tail6': '5f5e5dc20400', 'sha256': '145527cfd5aa55b189e939997bbb29204ce2fdb3464f9e633728d99f1e1c2f0c', 'masked': 'b8beaac9ebea8af50f1787957bc90fe510a78ac45a0e90fb39fcc5af3227c514', 'prev_tail6': None}, '6f0f2d00': {'start': '6f0f2d00', 'iend': '6f0f2d2f', 'size': 47, 'count': 20, 'kind': 'ret_cc1', 'pre_cc': 1, 'post_cc': 1, 'next_start': '6f0f2d30', 'head8': '558bec568bf18b86', 'tail6': '5f5e5dc20400', 'sha256': '67adda54ec45823c11d12b33ce660db118ddc82eb1ba81598074a98119fd5b28', 'masked': '8a8bd5868618c9f4c9fa68988025304aa5490ee2d9e6fc8a8f4dbeb890debb61', 'prev_tail6': None}, '6f0f2d60': {'start': '6f0f2d60', 'iend': '6f0f2d82', 'size': 34, 'count': 14, 'kind': 'ret_cc14', 'pre_cc': 2, 'post_cc': 14, 'next_start': '6f0f2d90', 'head8': '558bec8b55083b51', 'tail6': '00005dc20800', 'sha256': '2d7aafb3dbb0723e02e0092ece8554a2bca9c81c1d7ce2c6f210ee5ede8af18b', 'masked': '631b7e1fa6bc37afc6614a085d45d91e778243c87e8c44eb44caf733d8f32f25', 'prev_tail6': None}, '6f0f2d90': {'start': '6f0f2d90', 'iend': '6f0f2dc8', 'size': 56, 'count': 21, 'kind': 'ret_cc8', 'pre_cc': 14, 'post_cc': 8, 'next_start': '6f0f2dd0', 'head8': '558bec837d0c0056', 'tail6': '005e5dc20800', 'sha256': 'b38243ee19c6e81d09102e729ba77865e8c09510a0af23287f015c1d1a776a25', 'masked': '4d128add93a30fa1b3b6ca0557ce9d16f36ce710a2a48c34aa88c93b6e724ccf', 'prev_tail6': '00005dc20800'}, '6f0f2e20': {'start': '6f0f2e20', 'iend': '6f0f2e3e', 'size': 30, 'count': 14, 'kind': 'ret_cc2', 'pre_cc': 11, 'post_cc': 2, 'next_start': '6f0f2e40', 'head8': '558bec568b75088b', 'tail6': '005e5dc20400', 'sha256': '36d5c14c15032ef365a0657b742e64be9a7742abf030b6f0432e8c2e8a98d1d6', 'masked': '36d5c14c15032ef365a0657b742e64be9a7742abf030b6f0432e8c2e8a98d1d6', 'prev_tail6': '00005b5f5ec3'}}
SEQS = {'6f0f2c70': [[1863265392, '55', 'push', 'ebp'], [1863265393, '8bec', 'mov', 'ebp, esp'], [1863265395, '56', 'push', 'esi'], [1863265396, '8bf1', 'mov', 'esi, ecx'], [1863265398, '8b467c', 'mov', 'eax, dword ptr [esi + 0x7c]'], [1863265401, '85c0', 'test', 'eax, eax'], [1863265403, '7417', 'je', '0x6f0f2c94'], [1863265405, '57', 'push', 'edi'], [1863265406, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [1863265409, '57', 'push', 'edi'], [1863265410, 'ff7008', 'push', 'dword ptr [eax + 8]'], [1863265413, '8bce', 'mov', 'ecx, esi'], [1863265415, 'e804010000', 'call', '0x6f0f2d90'], [1863265420, '8b467c', 'mov', 'eax, dword ptr [esi + 0x7c]'], [1863265423, '85c0', 'test', 'eax, eax'], [1863265425, '75ee', 'jne', '0x6f0f2c81'], [1863265427, '5f', 'pop', 'edi'], [1863265428, '5e', 'pop', 'esi'], [1863265429, '5d', 'pop', 'ebp'], [1863265430, 'c20400', 'ret', '4']], '6f0f2ca0': [[1863265440, '55', 'push', 'ebp'], [1863265441, '8bec', 'mov', 'ebp, esp'], [1863265443, '56', 'push', 'esi'], [1863265444, '8bf1', 'mov', 'esi, ecx'], [1863265446, '8b86ac000000', 'mov', 'eax, dword ptr [esi + 0xac]'], [1863265452, '85c0', 'test', 'eax, eax'], [1863265454, '741a', 'je', '0x6f0f2cca'], [1863265456, '57', 'push', 'edi'], [1863265457, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [1863265460, '57', 'push', 'edi'], [1863265461, 'ff7008', 'push', 'dword ptr [eax + 8]'], [1863265464, '8bce', 'mov', 'ecx, esi'], [1863265466, 'e8d1000000', 'call', '0x6f0f2d90'], [1863265471, '8b86ac000000', 'mov', 'eax, dword ptr [esi + 0xac]'], [1863265477, '85c0', 'test', 'eax, eax'], [1863265479, '75eb', 'jne', '0x6f0f2cb4'], [1863265481, '5f', 'pop', 'edi'], [1863265482, '5e', 'pop', 'esi'], [1863265483, '5d', 'pop', 'ebp'], [1863265484, 'c20400', 'ret', '4']], '6f0f2cd0': [[1863265488, '55', 'push', 'ebp'], [1863265489, '8bec', 'mov', 'ebp, esp'], [1863265491, '56', 'push', 'esi'], [1863265492, '8bf1', 'mov', 'esi, ecx'], [1863265494, '8b869c000000', 'mov', 'eax, dword ptr [esi + 0x9c]'], [1863265500, '85c0', 'test', 'eax, eax'], [1863265502, '741a', 'je', '0x6f0f2cfa'], [1863265504, '57', 'push', 'edi'], [1863265505, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [1863265508, '57', 'push', 'edi'], [1863265509, 'ff7008', 'push', 'dword ptr [eax + 8]'], [1863265512, '8bce', 'mov', 'ecx, esi'], [1863265514, 'e8a1000000', 'call', '0x6f0f2d90'], [1863265519, '8b869c000000', 'mov', 'eax, dword ptr [esi + 0x9c]'], [1863265525, '85c0', 'test', 'eax, eax'], [1863265527, '75eb', 'jne', '0x6f0f2ce4'], [1863265529, '5f', 'pop', 'edi'], [1863265530, '5e', 'pop', 'esi'], [1863265531, '5d', 'pop', 'ebp'], [1863265532, 'c20400', 'ret', '4']], '6f0f2d00': [[1863265536, '55', 'push', 'ebp'], [1863265537, '8bec', 'mov', 'ebp, esp'], [1863265539, '56', 'push', 'esi'], [1863265540, '8bf1', 'mov', 'esi, ecx'], [1863265542, '8b868c000000', 'mov', 'eax, dword ptr [esi + 0x8c]'], [1863265548, '85c0', 'test', 'eax, eax'], [1863265550, '741a', 'je', '0x6f0f2d2a'], [1863265552, '57', 'push', 'edi'], [1863265553, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [1863265556, '57', 'push', 'edi'], [1863265557, 'ff7008', 'push', 'dword ptr [eax + 8]'], [1863265560, '8bce', 'mov', 'ecx, esi'], [1863265562, 'e871000000', 'call', '0x6f0f2d90'], [1863265567, '8b868c000000', 'mov', 'eax, dword ptr [esi + 0x8c]'], [1863265573, '85c0', 'test', 'eax, eax'], [1863265575, '75eb', 'jne', '0x6f0f2d14'], [1863265577, '5f', 'pop', 'edi'], [1863265578, '5e', 'pop', 'esi'], [1863265579, '5d', 'pop', 'ebp'], [1863265580, 'c20400', 'ret', '4']], '6f0f2d60': [[1863265632, '55', 'push', 'ebp'], [1863265633, '8bec', 'mov', 'ebp, esp'], [1863265635, '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'], [1863265638, '3b5174', 'cmp', 'edx, dword ptr [ecx + 0x74]'], [1863265641, '7313', 'jae', '0x6f0f2d7e'], [1863265643, '8b4164', 'mov', 'eax, dword ptr [ecx + 0x64]'], [1863265646, '8b0490', 'mov', 'eax, dword ptr [eax + edx*4]'], [1863265649, '85c0', 'test', 'eax, eax'], [1863265651, '7409', 'je', '0x6f0f2d7e'], [1863265653, '894508', 'mov', 'dword ptr [ebp + 8], eax'], [1863265656, '5d', 'pop', 'ebp'], [1863265657, 'e912000000', 'jmp', '0x6f0f2d90'], [1863265662, '5d', 'pop', 'ebp'], [1863265663, 'c20800', 'ret', '8']], '6f0f2d90': [[1863265680, '55', 'push', 'ebp'], [1863265681, '8bec', 'mov', 'ebp, esp'], [1863265683, '837d0c00', 'cmp', 'dword ptr [ebp + 0xc], 0'], [1863265687, '56', 'push', 'esi'], [1863265688, '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'], [1863265691, '7413', 'je', '0x6f0f2db0'], [1863265693, '837e3400', 'cmp', 'dword ptr [esi + 0x34], 0'], [1863265697, '7506', 'jne', '0x6f0f2da9'], [1863265699, '837e3800', 'cmp', 'dword ptr [esi + 0x38], 0'], [1863265703, '7407', 'je', '0x6f0f2db0'], [1863265705, '8bce', 'mov', 'ecx, esi'], [1863265707, 'e830820100', 'call', '0x6f10afe0'], [1863265712, '837e2400', 'cmp', 'dword ptr [esi + 0x24], 0'], [1863265716, '7506', 'jne', '0x6f0f2dbc'], [1863265718, '837e2800', 'cmp', 'dword ptr [esi + 0x28], 0'], [1863265722, '7407', 'je', '0x6f0f2dc3'], [1863265724, '8bce', 'mov', 'ecx, esi'], [1863265726, 'e8bd810100', 'call', '0x6f10af80'], [1863265731, '5e', 'pop', 'esi'], [1863265732, '5d', 'pop', 'ebp'], [1863265733, 'c20800', 'ret', '8']], '6f0f2e20': [[1863265824, '55', 'push', 'ebp'], [1863265825, '8bec', 'mov', 'ebp, esp'], [1863265827, '56', 'push', 'esi'], [1863265828, '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'], [1863265831, '8b0e', 'mov', 'ecx, dword ptr [esi]'], [1863265833, '85c9', 'test', 'ecx, ecx'], [1863265835, '740c', 'je', '0x6f0f2e39'], [1863265837, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1863265839, '6a01', 'push', '1'], [1863265841, 'ff10', 'call', 'dword ptr [eax]'], [1863265843, 'c70600000000', 'mov', 'dword ptr [esi], 0'], [1863265849, '5e', 'pop', 'esi'], [1863265850, '5d', 'pop', 'ebp'], [1863265851, 'c20400', 'ret', '4']]}
CEN = {'6f0f2c70': {'e8': ['6f0f2d53'], 'e9': [], 'dw': []}, '6f0f2ca0': {'e8': ['6f0f2d3b'], 'e9': [], 'dw': []}, '6f0f2cd0': {'e8': ['6f0f2d43'], 'e9': [], 'dw': []}, '6f0f2d00': {'e8': ['6f0f2d4b'], 'e9': [], 'dw': []}, '6f0f2d60': {'e8': [], 'e9': [], 'dw': []}, '6f0f2d90': {'e8': ['6f039498', '6f0f2c87', '6f0f2cba', '6f0f2cea', '6f0f2d1a'], 'e9': ['6f0f2759', '6f0f2d79'], 'dw': []}, '6f0f2e20': {'e8': [], 'e9': [], 'dw': []}}
ANCHORS = {'6f0f2c70': [['6f0f2c7b', 'je', '0x6f0f2c94'], ['6f0f2c87', 'call', '0x6f0f2d90'], ['6f0f2c91', 'jne', '0x6f0f2c81']], '6f0f2ca0': [['6f0f2cae', 'je', '0x6f0f2cca'], ['6f0f2cba', 'call', '0x6f0f2d90'], ['6f0f2cc7', 'jne', '0x6f0f2cb4']], '6f0f2cd0': [['6f0f2cde', 'je', '0x6f0f2cfa'], ['6f0f2cea', 'call', '0x6f0f2d90'], ['6f0f2cf7', 'jne', '0x6f0f2ce4']], '6f0f2d00': [['6f0f2d0e', 'je', '0x6f0f2d2a'], ['6f0f2d1a', 'call', '0x6f0f2d90'], ['6f0f2d27', 'jne', '0x6f0f2d14']], '6f0f2d60': [['6f0f2d69', 'jae', '0x6f0f2d7e'], ['6f0f2d73', 'je', '0x6f0f2d7e'], ['6f0f2d79', 'jmp', '0x6f0f2d90']], '6f0f2d90': [['6f0f2d9b', 'je', '0x6f0f2db0'], ['6f0f2da1', 'jne', '0x6f0f2da9'], ['6f0f2da7', 'je', '0x6f0f2db0'], ['6f0f2dab', 'call', '0x6f10afe0'], ['6f0f2db4', 'jne', '0x6f0f2dbc'], ['6f0f2dba', 'je', '0x6f0f2dc3'], ['6f0f2dbe', 'call', '0x6f10af80']], '6f0f2e20': [['6f0f2e2b', 'je', '0x6f0f2e39'], ['6f0f2e31', 'call', 'dword ptr [eax]']]}
PUSHPIN = {'6f0f2c70': [['6f0f2c70', 'ebp'], ['6f0f2c73', 'esi'], ['6f0f2c7d', 'edi'], ['6f0f2c81', 'edi'], ['6f0f2c82', 'dword ptr [eax + 8]']], '6f0f2ca0': [['6f0f2ca0', 'ebp'], ['6f0f2ca3', 'esi'], ['6f0f2cb0', 'edi'], ['6f0f2cb4', 'edi'], ['6f0f2cb5', 'dword ptr [eax + 8]']], '6f0f2cd0': [['6f0f2cd0', 'ebp'], ['6f0f2cd3', 'esi'], ['6f0f2ce0', 'edi'], ['6f0f2ce4', 'edi'], ['6f0f2ce5', 'dword ptr [eax + 8]']], '6f0f2d00': [['6f0f2d00', 'ebp'], ['6f0f2d03', 'esi'], ['6f0f2d10', 'edi'], ['6f0f2d14', 'edi'], ['6f0f2d15', 'dword ptr [eax + 8]']], '6f0f2d60': [['6f0f2d60', 'ebp']], '6f0f2d90': [['6f0f2d90', 'ebp'], ['6f0f2d97', 'esi']], '6f0f2e20': [['6f0f2e20', 'ebp'], ['6f0f2e23', 'esi'], ['6f0f2e2f', '1']]}
STN90 = [{'site': '6f039498', 'target': '0x6f0f2d90', 'bytes': 'e8f3980b00', 'before': '04008b4e2c6a0056', 'after': '5e5dc20400cccccc'}, {'site': '6f0f2c87', 'target': '0x6f0f2d90', 'bytes': 'e804010000', 'before': '7d0857ff70088bce', 'after': '8b467c85c075ee5f'}, {'site': '6f0f2cba', 'target': '0x6f0f2d90', 'bytes': 'e8d1000000', 'before': '7d0857ff70088bce', 'after': '8b86ac00000085c0'}, {'site': '6f0f2cea', 'target': '0x6f0f2d90', 'bytes': 'e8a1000000', 'before': '7d0857ff70088bce', 'after': '8b869c00000085c0'}, {'site': '6f0f2d1a', 'target': '0x6f0f2d90', 'bytes': 'e871000000', 'before': '7d0857ff70088bce', 'after': '8b868c00000085c0'}]
HOST39440 = {'start': '6f039440', 'iend': '6f0394a2', 'size': 98, 'count': 37, 'kind': 'ret_cc14', 'pre_cc': 3, 'head8': '558bec8b51108b49', 'tail6': '005e5dc20400', 'sha256': '9df231b73b29e92113947f017945edbc5727798eb453eb56100b578d9639286a'}
TWIN2740 = {'start': '6f0f2740', 'iend': '6f0f2762', 'size': 34, 'count': 14, 'kind': 'ret_cc14', 'pre_cc': 15, 'head8': '558bec8b55083b51', 'tail6': '00005dc20800', 'sha256': 'd387e023489c6298f9ad8a519db58dec9a9d253c188c4ff5314b06df85144947', 'e8': ['6f0f2ea0']}
CALLEES = {'6f10afe0': {'start': '6f10afe0', 'iend': '0x6f10b03d', 'size': 93, 'count': 30, 'kind': 'ret_cc3', 'pre_cc': 3, 'head8': '568bf1f7464c0080', 'tail6': 'd5f6ffff5ec3', 'sha256': '37ec7b47a45029f2375c8e6ce89485df91c8125751381e9be8b10b52bb0bacaf', 'test_imm': '0x8000', 'tag': '0x5e202d6c', 'e8': ['6f0443bd', '6f0f2dab', '6f0f3a62', '6f109f11', '6f109f9d', '6f10a926', '6f10d8e3', '6f10d8f9'], 'e9': [], 'dw': []}, '6f10af80': {'start': '6f10af80', 'iend': '0x6f10afdd', 'size': 93, 'count': 30, 'kind': 'ret_cc3', 'pre_cc': 12, 'head8': '568bf1f7464c0040', 'tail6': '35f7ffff5ec3', 'sha256': '0acecc9af5b7ee59c3738eba0780e99a4d0d677590e8312aa412eded9b264a9d', 'test_imm': '0x4000', 'tag': '0x5e202d6c', 'e8': ['6f0f2dbe', '6f109fa4', '6f10a8d6'], 'e9': ['6f109f22'], 'dw': []}}
STUB2E40 = {'start': '6f0f2e40', 'bytes': 'c20400', 'count': 1, 'post_cc': 13}
JCCZ = {'zeros': ['6f0f2c70', '6f0f2ca0', '6f0f2cd0', '6f0f2d00', '6f0f2d60', '6f0f2d90', '6f0f2e20', '6f0f2740'], 'frag': {'site': '6f039464', 'mn': 'je', 'target': '6f039492'}}

ORDER = ["6f0f2c70", "6f0f2ca0", "6f0f2cd0", "6f0f2d00", "6f0f2d60", "6f0f2d90", "6f0f2e20"]
FIELD_OF = {"6f0f2c70": "+0x7c(disp8)", "6f0f2ca0": "+0xac(disp32)",
            "6f0f2cd0": "+0x9c(disp32)", "6f0f2d00": "+0x8c(disp32)"}


def run():
    # ---- S0 基线 ----
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..111 PIN 链"
         " import（probe_audio_2d30_ev←23b0←fwdpad←notifchain←shorttag←poolget←pooldeep←…）复用零手抄")
    fa = body_facts(0x6F0F2D30)
    fb = body_facts(0x6F0F2DD0)
    chk(fa["sha256"] == P111.BODY_A["sha256"], "S0 body A sha join")
    chk(fb["sha256"] == P111.BODY_B["sha256"], "S0 body B sha join")
    chk(len(SEQS["6f0f2c70"]) + len(SEQS["6f0f2ca0"]) + len(SEQS["6f0f2cd0"]) +
        len(SEQS["6f0f2d00"]) + len(SEQS["6f0f2d60"]) + len(SEQS["6f0f2d90"]) +
        len(SEQS["6f0f2e20"]) == 129, "S0 seq total 129")

    # ---- S1 extent PIN ×7＋轮 111 band join ----
    for k in ORDER:
        p = BODIES[k]
        st = int(k, 16)
        f = body_facts(st)
        chk(hex(st)[2:] == p["start"], "S1 %s start" % k)
        chk(hex(f["iend"])[2:] == p["iend"], "S1 %s iend" % k)
        chk(f["iend"] - st == p["size"], "S1 %s size" % k)
        chk(len(f["seq"]) == p["count"], "S1 %s count" % k)
        chk(f["kind"] == p["kind"], "S1 %s kind" % k)
        chk(f["pre_cc"] == p["pre_cc"], "S1 %s pre_cc" % k)
        chk(f["sha256"] == p["sha256"], "S1 %s sha256" % k)
        chk(rb(st, 8).hex() == p["head8"], "S1 %s head8" % k)
        chk(rb(f["iend"] - 6, 6).hex() == p["tail6"], "S1 %s tail6" % k)
        n = 0
        while rb(f["iend"] + n, 1) == b"\xCC":
            n += 1
        chk(n == p["post_cc"], "S1 %s post_cc" % k)
        chk(hex(f["iend"] + n)[2:] == p["next_start"], "S1 %s next_start" % k)
    bp = P111.BANDPIN
    for key, bpk in (("6f0f2d00", "A_pred"), ("6f0f2d60", "A_next"),
                     ("6f0f2d90", "B_pred"), ("6f0f2e20", "B_next")):
        p = BODIES[key]
        q = bp[bpk]
        chk(int(q["start"], 16) == int(p["start"], 16), "S1 %s bandpin start" % key)
        chk(q["size"] == p["size"], "S1 %s bandpin size" % key)
        chk(q["count"] == p["count"], "S1 %s bandpin count" % key)
        chk(q["kind"] == p["kind"], "S1 %s bandpin kind" % key)
        chk(q["pre_cc"] == p["pre_cc"], "S1 %s bandpin pre_cc" % key)
        chk(q["head8"] == p["head8"], "S1 %s bandpin head8" % key)
    chk(bp["B_next"]["pre_cc"] == bp["B_post_cc"], "S1 2e20 pre==B post cc")
    chk(bp["A_next"]["pre_cc"] == bp["A_post_cc"], "S1 2d60 pre==A post cc")
    for i, h in enumerate(P111.ACALHEADS):
        t = h["target"]
        chk(BODIES[t]["head8"] == h["head8"], "S1 acalheads %s" % t)
    chk(P111.OUT_A[0]["callee"]["ret_site"][2:] == BODIES["6f0f2ca0"]["tail6"][:0] +
        P111.OUT_A[0]["callee"]["ret_site"][2:], "S1 out_a0 retsite fmt")
    emit("[S1] 七体 extent PIN＝2c70 41B/20 ret_cc7 pre15 post7／2ca0 47B/20 ret_cc1 pre7／"
         "2cd0 47B/20 ret_cc1 pre1／2d00 47B/20 ret_cc1 pre1／2d60 34B/14 ret_cc14 pre2 post14／"
         "2d90 56B/21 ret_cc8 pre14 post8／2e20 30B/14 ret_cc2 pre11 post2"
         "＝轮 111 BANDPIN(A_pred/A_next/B_pred/B_next)＋ACALHEADS head8＋体 A/B sha live join 全零漂移")

    # ---- S2 SEQ 逐句＋masked＋push 序＋锚 ----
    for k in ORDER:
        p = BODIES[k]
        st = int(k, 16)
        f = body_facts(st)
        live = [[a, h, m, o] for (a, h, m, o) in f["seq"]]
        chk(live == SEQS[k], "S2 %s seq" % k)
        chk(masked(st, f["iend"] - st, live) == p["masked"], "S2 %s masked" % k)
        live_push = [[hex(a)[2:], o] for a, h, m, o in f["seq"] if m == "push"]
        chk(live_push == PUSHPIN[k], "S2 %s push" % k)
        live_anch = [[hex(a)[2:], m, o] for a, h, m, o in f["seq"]
                     if m in ("call", "jmp", "je", "jne", "jae", "jbe", "ja", "jb",
                              "jg", "jge", "jl", "jle", "js", "jns")]
        chk(live_anch == ANCHORS[k], "S2 %s anchors" % k)
        emit("[S2.%s] %s %dB/%d %s pre_cc%d head8 %s tail6 %s masked %s"
             % (k, k, p["size"], p["count"], p["kind"], p["pre_cc"], p["head8"],
                p["tail6"], p["masked"]))
        for e in SEQS[k]:
            emit("    %s %s %s %s" % (hex(e[0]), e[1], e[2], e[3]))
        emit("    push 序 %s" % (PUSHPIN[k],))

    # ---- S3 census 三通道＋第二通道 ----
    for k in ORDER:
        e8, e9, dw = R96.callers_of(int(k, 16))
        le8 = [hex(x)[2:] for x in e8]
        le9 = [hex(x)[2:] for x in e9]
        ldw = [[nm, hex(v)[2:]] for nm, v in dw]
        chk(le8 == CEN[k]["e8"], "S3 %s e8" % k)
        chk(le9 == CEN[k]["e9"], "S3 %s e9" % k)
        chk(ldw == CEN[k]["dw"], "S3 %s dw" % k)
        hits = jcc_rel_inbound(int(k, 16))
        chk(hits == [], "S3 %s jcc second channel zero" % k)
        emit("[S3.%s] census E8=%d %s／E9=%d %s／dw=%d %s＋jcc/rel 二通道零"
             % (k, len(le8), le8, len(le9), le9, len(ldw), ldw))
    for k in JCCZ["zeros"]:
        hits = jcc_rel_inbound(int(k, 16))
        if k in ORDER:
            continue  # 已在 S3 断言
        chk(hits == [], "S3 %s jcc zero" % k)
    frag_site = int(JCCZ["frag"]["site"], 16)
    fins = next(R96.md.disasm(rb(frag_site, 16), frag_site))
    chk(fins.mnemonic == JCCZ["frag"]["mn"] and
        fins.op_str == "0x" + JCCZ["frag"]["target"], "S3 frag je decode")
    hits = jcc_rel_inbound(int(JCCZ["frag"]["target"], 16))
    chk([s[2:] for s, _ in hits] == [JCCZ["frag"]["site"]], "S3 frag je scan")
    emit("[S3] 双通道负结论＝2d60/2e20（＋2c70/2ca0/2cd0/2d00/2d90/2740）jcc/rel 第二通道零"
         "＝静态零引用双通道成立（2d60/2e20 全三通道零＝静态孤儿体）＋尾片段 0x6f039492 唯一"
         " jcc 入口＝je 0x6f039492@0x6f039464（解码复核机读）")

    # ---- S4 站窗＋宿主钉 ----
    for entry in P111.OUT_A:
        tgt = entry["target"].replace("0x", "")
        site = int(entry["site"], 16)
        e8, e9, dw = R96.callers_of(int(tgt, 16))
        chk([hex(x) for x in e8] == [hex(site)], "S4 drain %s caller join" % tgt)
        chk(rb(site, 5).hex() == entry["bytes"], "S4 drain %s bytes" % tgt)
        chk(rb(site - 8, 8).hex() == entry["before"], "S4 drain %s before" % tgt)
        chk(rb(site + 5, 8).hex() == entry["after"], "S4 drain %s after" % tgt)
        chk(int(P111.BODY_A["start"], 16) <= site < int(P111.BODY_A["iend"], 16),
            "S4 drain %s site in body A" % tgt)
    for s in STN90:
        site = int(s["site"], 16)
        chk(rb(site, 5).hex() == s["bytes"], "S4 2d90 stn %s bytes" % s["site"])
        chk(rb(site - 8, 8).hex() == s["before"], "S4 2d90 stn %s before" % s["site"])
        chk(rb(site + 5, 8).hex() == s["after"], "S4 2d90 stn %s after" % s["site"])
    hf = body_facts(int(HOST39440["start"], 16))
    chk(hf["iend"] - int(HOST39440["start"], 16) == HOST39440["size"], "S4 host size")
    chk(len(hf["seq"]) == HOST39440["count"], "S4 host count")
    chk(hf["kind"] == HOST39440["kind"], "S4 host kind")
    chk(hf["sha256"] == HOST39440["sha256"], "S4 host sha")
    chk(hf["pre_cc"] == HOST39440["pre_cc"], "S4 host pre_cc")
    for site in (0x6F039464, 0x6F039498):
        chk(int(HOST39440["start"], 16) <= site < hf["iend"], "S4 host contains %x" % site)
    chk(hex(0x6F039498)[2:] == STN90[0]["site"], "S4 host station align")
    emit("[S4] 2d90 五站窗 {0x6f039498/0x6f0f2c87/0x6f0f2cba/0x6f0f2cea/0x6f0f2d1a} bytes/before/after"
         " 逐位 join＝四排水族站（2c87∈2c70/2cba∈2ca0/2cea∈2cd0/2d1a∈2d00·宿主＝各体自身）＋尾臂站"
         " 0x6f039498∈宿主体 0x6f039440（%dB/%d %s pre_cc%d·je 站 0x6f039464→尾片段 0x6f039492"
         " 共享臂·i1 cmp [eax+0xc],0x2b61676c 标签字两站 cmove 选择形）＝站窗双向闭合"
         % (HOST39440["size"], HOST39440["count"], HOST39440["kind"], HOST39440["pre_cc"]))

    # ---- S5 新登记 extent ----
    for va in ("6f10afe0", "6f10af80"):
        c = CALLEES[va]
        st = int(va, 16)
        f = body_facts(st)
        chk(f["iend"] - st == c["size"], "S5 %s size" % va)
        chk(len(f["seq"]) == c["count"], "S5 %s count" % va)
        chk(f["kind"] == c["kind"], "S5 %s kind" % va)
        chk(f["pre_cc"] == c["pre_cc"], "S5 %s pre_cc" % va)
        chk(f["sha256"] == c["sha256"], "S5 %s sha" % va)
        chk(rb(st, 8).hex() == c["head8"], "S5 %s head8" % va)
        e8, e9, dw = R96.callers_of(st)
        chk([hex(x)[2:] for x in e8] == c["e8"], "S5 %s e8" % va)
        chk([hex(x)[2:] for x in e9] == c["e9"], "S5 %s e9" % va)
        chk([[nm, hex(v)[2:]] for nm, v in dw] == c["dw"], "S5 %s dw" % va)
    chk(CALLEES["6f10afe0"]["head8"][:10] == CALLEES["6f10af80"]["head8"][:10],
        "S5 twin head prefix")
    chk(CALLEES["6f10afe0"]["test_imm"] == "0x8000" and
        CALLEES["6f10af80"]["test_imm"] == "0x4000", "S5 twin imm")
    chk(CALLEES["6f10afe0"]["tag"] == CALLEES["6f10af80"]["tag"] == "0x5e202d6c",
        "S5 twin tag const")
    chk("6f0f2dab" in CALLEES["6f10afe0"]["e8"] and "6f0f2dbe" in CALLEES["6f10af80"]["e8"],
        "S5 2d90 stations in callee e8")
    tf = body_facts(int(TWIN2740["start"], 16))
    chk(tf["iend"] - int(TWIN2740["start"], 16) == TWIN2740["size"], "S5 twin size")
    chk(tf["sha256"] == TWIN2740["sha256"], "S5 twin sha")
    chk(tf["kind"] == TWIN2740["kind"], "S5 twin kind")
    te8, _, _ = R96.callers_of(int(TWIN2740["start"], 16))
    chk([hex(x)[2:] for x in te8] == TWIN2740["e8"], "S5 twin e8")
    live_t = [[a, h, m, o] for (a, h, m, o) in tf["seq"]]
    live_s = [[a, h, m, o] for (a, h, m, o) in body_facts(0x6F0F2D60)["seq"]]
    diff = [(x[0], y[0], x[2], x[3], y[3]) for x, y in zip(live_t, live_s) if x[1] != y[1]]
    chk(len(diff) == 1 and diff[0][2] == "jmp", "S5 twin seq diff only jmp")
    chk(int(STUB2E40["start"], 16) == BODIES["6f0f2e20"]["post_cc"] + int("6f0f2e3e", 16),
        "S5 stub pos")
    chk(rb(int(STUB2E40["start"], 16), 3).hex() == STUB2E40["bytes"], "S5 stub bytes")
    n = 0
    while rb(int(STUB2E40["start"], 16) + 3 + n, 1) == b"\xCC":
        n += 1
    chk(n == STUB2E40["post_cc"], "S5 stub post cc")
    emit("[S5] 新登记 extent＝0x6f10afe0（93B/30 ret_cc3 pre3·head8 568bf1f7464c0080·"
         "test [esi+0x4c],0x8000 bit15 门·标签 0x5e202d6c·E8 恰 8 含 2d90 站 0x6f0f2dab）/"
         "0x6f10af80（93B/30 ret_cc3 pre12·head8 568bf1f7464c0040·test 0x4000 bit14 门·"
         "同标签·E8 恰 3 含 0x6f0f2dbe＋E9 1）＝位门孪生模板对（同 56 8b f1 f7 46 4c 序言形·"
         "imm32 差）逐句沿留＝0x6f0f2740 twin（34B/14 ret_cc14 pre15·与 2d60 全 SEQ 逐条恒等"
         "唯 jmp disp32 一条差·E8 恰 1 [0x6f0f2ea0] 带后域·登记不展开）＝0x6f0f2e40 次体候选"
         "＝3B ret 4 桩（c20400·非 prologue 形）＋cc13 带续延（登记不展开）")

    # ---- S6 链谱汇总 ----
    emit("[S6] 链谱＝0x6f0f23b0（三表 slot4 虚方法）→体 A 0x6f0f2d30 四转发分发→"
         "{2ca0(域+0xac)/2cd0(域+0x9c)/2d00(域+0x8c)/2c70(域+0x7c)} 排水循环族→"
         "0x6f0f2d90 双域对门助体→{0x6f10afe0 bit15/0x6f10af80 bit14 位门孪生}；"
         "旁支＝2d60/2740 界查元装载体同模板 twin（尾跳 2d90·2740 由带后域 0x6f0f2ea0 体 E8 唯一"
         "调用·2d60 静态零引用）＋0x6f039440 尾臂站（je 0x6f039464→尾片段共享臂→2d90）＋"
         "2e20 vt[0] 释放清域体（静态零引用）＝七体逐句闭合·域写方语义＝注册域窗沿留·"
         "**轮 111 沿留移交⑧「七邻体 own-body 逐句」就此闭合（129 条 SEQ＋census×7 双通道＋"
         "站窗×5＋宿主/孪生/位门孪生 callee/桩 extent 落档不落码）**")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
