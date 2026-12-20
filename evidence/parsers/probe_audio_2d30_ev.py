# -*- coding: utf-8 -*-
# AUDIO-2D30-EV 探针（audio 台账轮 111·probe_audio_2d30_ev.py）：e0291 轮 110 沿留移交①
# ＝0x6f0f2d30/0x6f0f2dd0 双体 own-body 体级逐句（通知链上游域窗＝0x6f0f23b0 直呼对）＋
#   富余带④0x6f0f2420/⑤0x6f0f2380 own-body（轮 110 邻域带既钉＋e0231:397 地址→值 join）
# ＝S0 基线＋轮 99..110 PIN 链 import（probe_audio_23b0_ev←fwdpad←notifchain3←notifchain2←
#   notifchain←stubup←pooldeep←…）
# ＝S1 体 A 0x6f0f2d30 extent PIN（46B/21 ret_cc2）＋轮 110 CALLEES 形 live join＋唯一 e8 站
# ＝S2 体 A 21 条 SEQ＋masked＋push 序＋机械解（thiscall 双参四同形转发＝同带四 callee）
# ＝S3 体 B 0x6f0f2dd0 extent PIN（69B/34 ret_cc11 裸 ret）＋轮 110 CALLEES 形 live join
# ＝S4 体 B 34 条 SEQ＋masked＋push 序＋机械解（容器逆序遍历形＋slot4(+0x10) 签名同形
#   逐元素虚调＋0x6f0f33c0 收尾批量形）
# ＝S5 census 三通道双体（E8 恰 1＝轮 110 站窗 0x6f0f23c8/0x6f0f23cf live join·E9=0·dw=0
#   ＝内部助体非虚方法）
# ＝S6 邻域带（A 前体＝自身 callee#3 0x6f0f2d00·间隙带 0x6f0f2d60/0x6f0f2d90＝B 前体·
#   B 后体 0x6f0f2e20·A 四 callee 同带同模板 head8 机读）
# ＝S7 caller 侧 live join（0x6f0f23b0 sha/extent＋0x6f0f23c8/0x6f0f23cf 站窗轮 110
#   STATIONS 逐位恒等）
# ＝S8 ④0x6f0f2420 own-body 31 条＋census dw 恰 2＋轮 110 NEXT_PIN join＋0x6f035cc0 轮 106
#   B 数组段删除原语既档形 join＋0x6f109f90 轮 110 CALLEES join＋0x6f0f38f0 callee 形
# ＝S9 ⑤0x6f0f2380 own-body 13 条＋census dw 恰 2＋轮 110 PRED_PIN join＋[0x6fbc5fb0] 轮 108
#   单例既钉 join＋0x6f109f60/0x6f0f3180 callee 形
# ＝S10 0x6f960f54 锚区勘正候选三通道（交错 8 对 (COL 指针,代码指针)＋TD 全图引用 2 处＋
#   标准 COL {6fa71f54 引用 0/6fa7229c 引用 1}＋双真表 CRlAgentDef/CLinkedList<CRlAgentDef>
#   slot3/4 COL/TD 机解码名＋e0231:397 地址→值对 join＋轮 110 ADJ live join）
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-2d30-ev-r111/（recon/recon2/recon3→facts.json→gen_probe.py
#   自 Game.dll 机械读数注入零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_23b0_ev as P110  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-2d30-ev.txt")
NL = chr(10)

R96 = P110.R96
rb = R96.rb
P106 = P110.P109.P108.P107.P106  # 轮 106 通知链三体窗（0x6f035cc0 既档常量）

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def site_aligned(f, site):
    return any(a == site for a, h, m, o in f["seq"])


def masked(f):
    raw = bytearray(rb(f["start"], f["size"]))
    for a, h, m, o in f["seq"]:
        off = a - f["start"]
        bs = bytes.fromhex(h)
        if m in ("call", "jmp") and h[:2] in ("e8", "e9") and len(bs) == 5:
            raw[off + 1:off + 5] = b"\x00\x00\x00\x00"
            continue
        for k in range(len(bs) - 3):
            v = struct.unpack("<I", bs[k:k + 4])[0]
            if v >= 0x6F000000:
                raw[off + k:off + k + 4] = b"\x00\x00\x00\x00"
    return hashlib.sha256(bytes(raw)).hexdigest()


A_VA = 0x6F0F2D30
B_VA = 0x6F0F2DD0
D_VA = 0x6F0F2420
E_VA = 0x6F0F2380

BODY_A = {'start': '6f0f2d30', 'iend': '6f0f2d5e', 'size': 46, 'count': 21, 'kind': 'ret_cc2', 'pre_cc': 1, 'sha256': '69c676e0755a856c4bc4df7d2402a4606f8b66b82319a825e828a539887f83f6', 'masked': '6d5edbbb47a9fd1263afdc564b8785c5ac1efb830797ce180d4cf6b04446dc4b', 'pushes': [['6f0f2d30', 'ebp'], ['6f0f2d33', 'esi'], ['6f0f2d37', 'edi'], ['6f0f2d38', 'esi'], ['6f0f2d40', 'esi'], ['6f0f2d48', 'esi'], ['6f0f2d50', 'esi']]}
SEQ_A = [[1863265584, '55', 'push', 'ebp'], [1863265585, '8bec', 'mov', 'ebp, esp'], [1863265587, '56', 'push', 'esi'], [1863265588, '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'], [1863265591, '57', 'push', 'edi'], [1863265592, '56', 'push', 'esi'], [1863265593, '8bf9', 'mov', 'edi, ecx'], [1863265595, 'e860ffffff', 'call', '0x6f0f2ca0'], [1863265600, '56', 'push', 'esi'], [1863265601, '8bcf', 'mov', 'ecx, edi'], [1863265603, 'e888ffffff', 'call', '0x6f0f2cd0'], [1863265608, '56', 'push', 'esi'], [1863265609, '8bcf', 'mov', 'ecx, edi'], [1863265611, 'e8b0ffffff', 'call', '0x6f0f2d00'], [1863265616, '56', 'push', 'esi'], [1863265617, '8bcf', 'mov', 'ecx, edi'], [1863265619, 'e818ffffff', 'call', '0x6f0f2c70'], [1863265624, '5f', 'pop', 'edi'], [1863265625, '5e', 'pop', 'esi'], [1863265626, '5d', 'pop', 'ebp'], [1863265627, 'c20400', 'ret', '4']]
OUT_A = [{'site': '6f0f2d3b', 'mn': 'call', 'target': '0x6f0f2ca0', 'bytes': 'e860ffffff', 'before': '568b750857568bf9', 'after': '568bcfe888ffffff', 'callee': {'size': 47, 'count': 20, 'kind': 'ret_cc1', 'ret_site': '6f0f2ccc', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}, {'site': '6f0f2d43', 'mn': 'call', 'target': '0x6f0f2cd0', 'bytes': 'e888ffffff', 'before': 'e860ffffff568bcf', 'after': '568bcfe8b0ffffff', 'callee': {'size': 47, 'count': 20, 'kind': 'ret_cc1', 'ret_site': '6f0f2cfc', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}, {'site': '6f0f2d4b', 'mn': 'call', 'target': '0x6f0f2d00', 'bytes': 'e8b0ffffff', 'before': 'e888ffffff568bcf', 'after': '568bcfe818ffffff', 'callee': {'size': 47, 'count': 20, 'kind': 'ret_cc1', 'ret_site': '6f0f2d2c', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}, {'site': '6f0f2d53', 'mn': 'call', 'target': '0x6f0f2c70', 'bytes': 'e818ffffff', 'before': 'e8b0ffffff568bcf', 'after': '5f5e5dc20400cccc', 'callee': {'size': 41, 'count': 20, 'kind': 'ret_cc7', 'ret_site': '6f0f2c96', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}]
CEN_A = {'e8': ['6f0f23c8'], 'e9': [], 'dw': []}
BODY_B = {'start': '6f0f2dd0', 'iend': '6f0f2e15', 'size': 69, 'count': 34, 'kind': 'ret_cc11', 'pre_cc': 8, 'sha256': '5b4fec54f3a83ec063be26da1defb109445979114b69f189546a72aaff3b6cae', 'masked': '3ddcd2530f68d577fc530eac608ba359e462e25177390c7c7c68be04263b19cd', 'pushes': [['6f0f2dd0', 'esi'], ['6f0f2dd1', 'edi'], ['6f0f2ddf', 'ebx'], ['6f0f2df3', '0'], ['6f0f2e06', 'eax'], ['6f0f2e07', '0']]}
SEQ_B = [[1863265744, '56', 'push', 'esi'], [1863265745, '57', 'push', 'edi'], [1863265746, '8bf9', 'mov', 'edi, ecx'], [1863265748, '8b7774', 'mov', 'esi, dword ptr [edi + 0x74]'], [1863265751, '85f6', 'test', 'esi, esi'], [1863265753, '7437', 'je', '0x6f0f2e12'], [1863265755, '8b4774', 'mov', 'eax, dword ptr [edi + 0x74]'], [1863265758, '4e', 'dec', 'esi'], [1863265759, '53', 'push', 'ebx'], [1863265760, '3bf0', 'cmp', 'esi, eax'], [1863265762, '7203', 'jb', '0x6f0f2de7'], [1863265764, '8d70ff', 'lea', 'esi, [eax - 1]'], [1863265767, '8b4764', 'mov', 'eax, dword ptr [edi + 0x64]'], [1863265770, '8b0cb0', 'mov', 'ecx, dword ptr [eax + esi*4]'], [1863265773, '85c9', 'test', 'ecx, ecx'], [1863265775, '7407', 'je', '0x6f0f2df8'], [1863265777, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1863265779, '6a00', 'push', '0'], [1863265781, 'ff5010', 'call', 'dword ptr [eax + 0x10]'], [1863265784, '85f6', 'test', 'esi, esi'], [1863265786, '7403', 'je', '0x6f0f2dff'], [1863265788, '4e', 'dec', 'esi'], [1863265789, 'ebe8', 'jmp', '0x6f0f2de7'], [1863265791, '8b4774', 'mov', 'eax, dword ptr [edi + 0x74]'], [1863265794, '85c0', 'test', 'eax, eax'], [1863265796, '740b', 'je', '0x6f0f2e11'], [1863265798, '50', 'push', 'eax'], [1863265799, '6a00', 'push', '0'], [1863265801, '8d4f58', 'lea', 'ecx, [edi + 0x58]'], [1863265804, 'e8af050000', 'call', '0x6f0f33c0'], [1863265809, '5b', 'pop', 'ebx'], [1863265810, '5f', 'pop', 'edi'], [1863265811, '5e', 'pop', 'esi'], [1863265812, 'c3', 'ret', '']]
OUT_B = [{'site': '6f0f2df5', 'mn': 'call', 'target': 'dword ptr [eax + 0x10]', 'bytes': 'ff5010', 'before': '85c974078b016a00', 'after': '85f674034eebe88b', 'callee': None}, {'site': '6f0f2dfd', 'mn': 'jmp', 'target': '0x6f0f2de7', 'bytes': 'ebe8', 'before': 'ff501085f674034e', 'after': '8b477485c0740b50', 'callee': {'size': 46, 'count': 22, 'kind': 'ret_cc11', 'ret_site': '6f0f2e14', 'ret_hex': 'c3', 'ret_mn': 'ret', 'ret_op': ''}}, {'site': '6f0f2e0c', 'mn': 'call', 'target': '0x6f0f33c0', 'bytes': 'e8af050000', 'before': '740b506a008d4f58', 'after': '5b5f5ec3cccccccc', 'callee': {'size': 92, 'count': 41, 'kind': 'ret_cc4', 'ret_site': '6f0f3419', 'ret_hex': 'c20800', 'ret_mn': 'ret', 'ret_op': '8'}}]
CEN_B = {'e8': ['6f0f23cf'], 'e9': [], 'dw': []}
BODY_D = {'start': '6f0f2420', 'iend': '6f0f2480', 'size': 96, 'count': 31, 'kind': 'ret_seamless_prologue', 'pre_cc': 13, 'sha256': '341fba786dbbba3cb65d5cf6e2dabcc73c0c97bfb23eefa9fef37077e3eca85e', 'masked': '290b2b536b92809961013627f835cff2dc37f885375e6089f2922f9b81722984', 'pushes': [['6f0f2420', 'ebp'], ['6f0f2423', 'esi'], ['6f0f2441', 'dword ptr [ebp + 8]'], ['6f0f2469', 'eax'], ['6f0f246a', '0'], ['6f0f2471', 'dword ptr [ebp + 8]']]}
SEQ_D = [[1863263264, '55', 'push', 'ebp'], [1863263265, '8bec', 'mov', 'ebp, esp'], [1863263267, '56', 'push', 'esi'], [1863263268, '8bf1', 'mov', 'esi, ecx'], [1863263270, '814e4c00000001', 'or', 'dword ptr [esi + 0x4c], 0x1000000'], [1863263277, '8b4e04', 'mov', 'ecx, dword ptr [esi + 4]'], [1863263280, '8b4608', 'mov', 'eax, dword ptr [esi + 8]'], [1863263283, '85c9', 'test', 'ecx, ecx'], [1863263285, '7403', 'je', '0x6f0f243a'], [1863263287, '894108', 'mov', 'dword ptr [ecx + 8], eax'], [1863263290, '85c0', 'test', 'eax, eax'], [1863263292, '7403', 'je', '0x6f0f2441'], [1863263294, '894804', 'mov', 'dword ptr [eax + 4], ecx'], [1863263297, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863263300, '8bce', 'mov', 'ecx, esi'], [1863263302, 'c7460400000000', 'mov', 'dword ptr [esi + 4], 0'], [1863263309, 'c7460800000000', 'mov', 'dword ptr [esi + 8], 0'], [1863263316, 'e897140000', 'call', '0x6f0f38f0'], [1863263321, '8b8624010000', 'mov', 'eax, dword ptr [esi + 0x124]'], [1863263327, '8d8e08010000', 'lea', 'ecx, [esi + 0x108]'], [1863263333, '85c0', 'test', 'eax, eax'], [1863263335, '7408', 'je', '0x6f0f2471'], [1863263337, '50', 'push', 'eax'], [1863263338, '6a00', 'push', '0'], [1863263340, 'e84f38f4ff', 'call', '0x6f035cc0'], [1863263345, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863263348, '8bce', 'mov', 'ecx, esi'], [1863263350, 'e8157b0100', 'call', '0x6f109f90'], [1863263355, '5e', 'pop', 'esi'], [1863263356, '5d', 'pop', 'ebp'], [1863263357, 'c20400', 'ret', '4']]
OUT_D = [{'site': '6f0f2454', 'mn': 'call', 'target': '0x6f0f38f0', 'bytes': 'e897140000', 'before': '00c7460800000000', 'after': '8b86240100008d8e', 'callee': {'size': 69, 'count': 35, 'kind': 'ret_cc11', 'ret_site': '6f0f3932', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}, {'site': '6f0f246c', 'mn': 'call', 'target': '0x6f035cc0', 'bytes': 'e84f38f4ff', 'before': '0085c07408506a00', 'after': 'ff75088bcee8157b', 'callee': {'size': 91, 'count': 42, 'kind': 'ret_cc5', 'ret_site': '6f035d18', 'ret_hex': 'c20800', 'ret_mn': 'ret', 'ret_op': '8'}}, {'site': '6f0f2476', 'mn': 'call', 'target': '0x6f109f90', 'bytes': 'e8157b0100', 'before': '38f4ffff75088bce', 'after': '5e5dc20400558bec', 'callee': {'size': 82, 'count': 24, 'kind': 'ret_cc14', 'ret_site': '6f109fdf', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}]
CEN_D = {'e8': [], 'e9': [], 'dw': ["('.rdata',6f960e44)", "('.rdata',6f960f9c)"]}
BODY_E = {'start': '6f0f2380', 'iend': '6f0f23a5', 'size': 37, 'count': 13, 'kind': 'ret_cc11', 'pre_cc': 5, 'sha256': '3eb54561ae11567734c6bd144093085c5df803a582bc6142acd144629e522807', 'masked': 'a06341230f95b02239bc73008e39a5ed3edac32e3dc6105b1e8a441ab394ad13', 'pushes': [['6f0f2380', 'ebp'], ['6f0f2383', 'esi'], ['6f0f2384', 'dword ptr [ebp + 8]'], ['6f0f2394', 'esi']]}
SEQ_E = [[1863263104, '55', 'push', 'ebp'], [1863263105, '8bec', 'mov', 'ebp, esp'], [1863263107, '56', 'push', 'esi'], [1863263108, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863263111, '8bf1', 'mov', 'esi, ecx'], [1863263113, 'e8d27b0100', 'call', '0x6f109f60'], [1863263118, '8b0db05fbc6f', 'mov', 'ecx, dword ptr [0x6fbc5fb0]'], [1863263124, '56', 'push', 'esi'], [1863263125, '8d895c020000', 'lea', 'ecx, [ecx + 0x25c]'], [1863263131, 'e8e00d0000', 'call', '0x6f0f3180'], [1863263136, '5e', 'pop', 'esi'], [1863263137, '5d', 'pop', 'ebp'], [1863263138, 'c20400', 'ret', '4']]
OUT_E = [{'site': '6f0f2389', 'mn': 'call', 'target': '0x6f109f60', 'bytes': 'e8d27b0100', 'before': '8bec56ff75088bf1', 'after': '8b0db05fbc6f568d', 'callee': {'size': 41, 'count': 13, 'kind': 'ret_cc7', 'ret_site': '6f109f86', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}, {'site': '6f0f239b', 'mn': 'call', 'target': '0x6f0f3180', 'bytes': 'e8e00d0000', 'before': '6f568d895c020000', 'after': '5e5dc20400cccccc', 'callee': {'size': 32, 'count': 13, 'kind': 'ret_seamless_prologue', 'ret_site': '6f0f319d', 'ret_hex': 'c20400', 'ret_mn': 'ret', 'ret_op': '4'}}]
CEN_E = {'e8': [], 'e9': [], 'dw': ["('.rdata',6f960e40)", "('.rdata',6f960f98)"]}
BANDPIN = {'A_pred': {'start': '6f0f2d00', 'size': 47, 'count': 20, 'kind': 'ret_cc1', 'pre_cc': 1, 'iend': '6f0f2d2f', 'head8': '558bec568bf18b86', 'tail6': '5f5e5dc20400'}, 'A_post_cc': 2, 'A_next': {'start': '6f0f2d60', 'size': 34, 'count': 14, 'kind': 'ret_cc14', 'pre_cc': 2, 'iend': '6f0f2d82', 'head8': '558bec8b55083b51'}, 'B_pred': {'start': '6f0f2d90', 'size': 56, 'count': 21, 'kind': 'ret_cc8', 'pre_cc': 14, 'iend': '6f0f2dc8', 'tail6': '005e5dc20800', 'head8': '558bec837d0c0056'}, 'B_post_cc': 11, 'B_next': {'start': '6f0f2e20', 'size': 30, 'count': 14, 'kind': 'ret_cc2', 'pre_cc': 11, 'iend': '6f0f2e3e', 'head8': '558bec568b75088b'}, 'gap': [{'start': '6f0f2d60', 'size': 34, 'count': 14, 'kind': 'ret_cc14', 'pre_cc': 2, 'iend': '6f0f2d82', 'head8': '558bec8b55083b51'}, {'start': '6f0f2d90', 'size': 56, 'count': 21, 'kind': 'ret_cc8', 'pre_cc': 14, 'iend': '6f0f2dc8', 'head8': '558bec837d0c0056'}]}
ACALHEADS = [{'target': '6f0f2ca0', 'head8': '558bec568bf18b86'}, {'target': '6f0f2cd0', 'head8': '558bec568bf18b86'}, {'target': '6f0f2d00', 'head8': '558bec568bf18b86'}, {'target': '6f0f2c70', 'head8': '558bec568bf18b46'}]
B33C0 = {'head8': '558bec538bd9578b', 'e8': ['6f0f2e0c', '6f0f3430'], 'e9': [], 'dw': 0}
VTPIN = {'6f960e44': {'site': '6f960e44', 'sec': '.rdata', 'raw_value': '6f0f2420', 'seg': ['6f960e34', '6f960e7c'], 'slot_off': 16, 'slot_idx': 4, 'col': '6fa70fb8', 'td': '6fb7ea68', 'td_name': '.?AVCRlAgentDef@NIpse@@'}, '6f960f9c': {'site': '6f960f9c', 'sec': '.rdata', 'raw_value': '6f0f2420', 'seg': ['6f960f8c', '6f960fd4'], 'slot_off': 16, 'slot_idx': 4, 'col': '6fa72218', 'td': '6fb7f6c8', 'td_name': '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@'}, '6f960e40': {'site': '6f960e40', 'sec': '.rdata', 'raw_value': '6f0f2380', 'seg': ['6f960e34', '6f960e7c'], 'slot_off': 12, 'slot_idx': 3, 'col': '6fa70fb8', 'td': '6fb7ea68', 'td_name': '.?AVCRlAgentDef@NIpse@@'}, '6f960f98': {'site': '6f960f98', 'sec': '.rdata', 'raw_value': '6f0f2380', 'seg': ['6f960f8c', '6f960fd4'], 'slot_off': 12, 'slot_idx': 3, 'col': '6fa72218', 'td': '6fb7f6c8', 'td_name': '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@'}}
ANCHORPIN = {'anchor_region': [['6f960f48', '6fa722b0'], ['6f960f4c', '6f106140'], ['6f960f50', '6fa7229c'], ['6f960f54', '6f105f10'], ['6f960f58', '6fa71f08'], ['6f960f5c', '6f106250'], ['6f960f60', '6fa71c84'], ['6f960f64', '6f1062e0'], ['6f960f68', '6fa722d8'], ['6f960f6c', '6f1061a0'], ['6f960f70', '6fa722c4'], ['6f960f74', '6f105f70'], ['6f960f78', '6fa71fdc'], ['6f960f7c', '6f1062b0'], ['6f960f80', '6fa71cd0'], ['6f960f84', '6f106340'], ['6f960f88', '6fa72218'], ['6f960f8c', '6f101fe0'], ['6f960f90', '6f100bf0'], ['6f960f94', '6f1060a0'], ['6f960f98', '6f0f2380'], ['6f960f9c', '6f0f2420'], ['6f960fa0', '6f03a750'], ['6f960fa4', '6f03a830'], ['6f960fa8', '6f03a970'], ['6f960fac', '6f03a450']], 'interleave_pairs': [['6fa722b0', '6f106140'], ['6fa7229c', '6f105f10'], ['6fa71f08', '6f106250'], ['6fa71c84', '6f1062e0'], ['6fa722d8', '6f1061a0'], ['6fa722c4', '6f105f70'], ['6fa71fdc', '6f1062b0'], ['6fa71cd0', '6f106340']], 'interleave_tail_colptr': '6fa72218', 'td': {'name_hits': [['.data', '6fb7f380']], 'td_base': '6fb7f378', 'vfptr': '6fa5aa9c', 'spare': '00000000'}, 'td_refs': [['.rdata', '6fa71f60'], ['.rdata', '6fa722a8']], 'col_cands': [{'col': '6fa71f54', 'sig': '00000000', 'off': '00000040', 'cd': '6fa71f1c', 'std_col': True}, {'col': '6fa7229c', 'sig': '00000000', 'off': '00000000', 'cd': '00000000', 'std_col': True}], 'col_refcount': {'6fa71f54': 0, '6fa7229c': 1}, 'slotdump': {'crlagentdef': {'base': '6f960e34', 'slots0_7': ['6f101fe0', '6f100bf0', '6f0fd2e0', '6f0f2380', '6f0f2420', '6f03a750', '6f03a830', '6f03a970']}, 'clinkedlist_def': {'base': '6f960f8c', 'slots0_7': ['6f101fe0', '6f100bf0', '6f1060a0', '6f0f2380', '6f0f2420', '6f03a750', '6f03a830', '6f03a970']}}, 'pair_plus_c': [{'elem': '6fa722b0', 'plus_c': '6fb7f3d0', 'is_cdyntable_td': False}, {'elem': '6fa7229c', 'plus_c': '6fb7f378', 'is_cdyntable_td': True}, {'elem': '6fa71f08', 'plus_c': '6fb7f320', 'is_cdyntable_td': False}]}
CDYNPIN = {'vt': '6f960f54', 's17': '6f0f2380', 's18': '6f0f2420'}
DW_D = ['6f960e44', '6f960f9c']
DW_E = ['6f960e40', '6f960f98']


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..110 PIN 链 import"
         "（通知链/孪生/转发垫/23B0 宿主锚）复用零手抄")

    # ---- S1 体 A extent＋轮 110 callee 形 live join ----
    fa = R96.body_facts(A_VA)
    chk((fa["start"], fa["iend"], fa["size"], fa["count"], fa["kind"], fa["pre_cc"]) ==
        (A_VA, int(BODY_A["iend"], 16), BODY_A["size"], BODY_A["count"],
         BODY_A["kind"], BODY_A["pre_cc"]), "S1 extent PIN")
    chk(fa["sha256"] == BODY_A["sha256"], "S1 body sha")
    ent = P110.CALLEES["6f0f2d30"]
    chk((fa["size"], fa["count"], fa["kind"]) == (ent["size"], ent["count"], ent["kind"]),
        "S1 round-110 CALLEES shape live join")
    chk(ent["rets"][-1][1:] == ["c20400", "ret", "4"], "S1 round-110 ret form anchor")
    emit("[S1] 体 A 0x6f0f2d30 own-body extent PIN＝[6f0f2d30,6f0f2d5e) 46B/21 ret_cc2"
         " pre_cc1 sha 69c676e0755a856c4bc4df7d2402a4606f8b66b82319a825e828a539887f83f6＝预壁 cc1（前体＝自身 callee#3 0x6f0f2d00·S6）"
         "／后壁 cc2（0x6f0f2d60·S6）＝轮 110 四 callee ret 形机锚（46B/21 ret 4）live join")

    # ---- S2 体 A SEQ＋机械解 ----
    got_a = [[a, h, m, o] for a, h, m, o in fa["seq"]]
    chk(got_a == SEQ_A, "S2 seq rows equality (%d)" % len(got_a))
    chk(len(fa["seq"]) == BODY_A["count"], "S2 count")
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(fa["seq"])}
    chk(idx[3] == ("mov", "esi, dword ptr [ebp + 8]"), "S2 i3 esi=stack arg")
    chk(idx[6] == ("mov", "edi, ecx"), "S2 i6 edi=this")
    chk(idx[7] == ("call", "0x6f0f2ca0"), "S2 i7 call fam#1")
    chk(idx[10] == ("call", "0x6f0f2cd0"), "S2 i10 call fam#2")
    chk(idx[13] == ("call", "0x6f0f2d00"), "S2 i13 call fam#3")
    chk(idx[16] == ("call", "0x6f0f2c70"), "S2 i16 call fam#4")
    chk(idx[17] == ("pop", "edi") and idx[18] == ("pop", "esi") and idx[19] == ("pop", "ebp"),
        "S2 i17-i19 pops")
    chk(idx[20] == ("ret", "4"), "S2 i20 ret 4")
    chk(masked(fa) == BODY_A["masked"], "S2 masked sha")
    got_pushes = [["%08x" % a, o] for a, h, m, o in fa["seq"] if m == "push"]
    chk(got_pushes == BODY_A["pushes"], "S2 push order")
    emit("[S2] 体 A 0x6f0f2d30 全 21 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(fa["seq"])))
    emit("[S2b] 机械解＝签名 thiscall 双参 (ecx=this→edi,[ebp+8]=arg→esi)·ret 4＝push ebp/mov ebp,"
         "esp/push esi/mov esi,[ebp+8]/push edi/push esi/mov edi,ecx 帧序＝四同形转发"
         " {push esi·mov ecx,edi·call X}×4→{0x6f0f2ca0/0x6f0f2cd0/0x6f0f2d00/0x6f0f2c70}"
         "（四 callee 全 (edi, esi) thiscall 形·全 ret 4＝机读 callee 形 {47B/20 ret_cc1×3＋"
         "41B/20 ret_cc7}）＝pop edi/pop esi/pop ebp/ret 4＝体内零 jmp 出体＝四 callee＝同带"
         "前邻四体（S6 邻域带＝0x6f0f2c70→2ca0→2cd0→2d00→本体五体同带）＝签名形 thiscall "
         "(ecx,arg1)·ret 4 与 slot4(+0x10) 虚方法签名同形（机械同形·本面 dw 三通道零＝非虚"
         "方法·S5）＝masked sha 6d5edbbb47a9fd1263afdc564b8785c5ac1efb830797ce180d4cf6b04446dc4b＝push 序 {ebp/esi/edi/esi/esi/esi/esi}")
    emit("[S2m] masked sha 6d5edbbb47a9fd1263afdc564b8785c5ac1efb830797ce180d4cf6b04446dc4b")

    # ---- S3 体 B extent＋轮 110 callee 形 live join ----
    fb = R96.body_facts(B_VA)
    chk((fb["start"], fb["iend"], fb["size"], fb["count"], fb["kind"], fb["pre_cc"]) ==
        (B_VA, int(BODY_B["iend"], 16), BODY_B["size"], BODY_B["count"],
         BODY_B["kind"], BODY_B["pre_cc"]), "S3 extent PIN")
    chk(fb["sha256"] == BODY_B["sha256"], "S3 body sha")
    ent = P110.CALLEES["6f0f2dd0"]
    chk((fb["size"], fb["count"], fb["kind"]) == (ent["size"], ent["count"], ent["kind"]),
        "S3 round-110 CALLEES shape live join")
    chk(ent["rets"][-1][1:] == ["c3", "ret", ""], "S3 round-110 bare-ret anchor")
    emit("[S3] 体 B 0x6f0f2dd0 own-body extent PIN＝[6f0f2dd0,6f0f2e15) 69B/34 ret_cc11"
         " pre_cc8（前壁 cc8→0x6f0f2d90·S6）sha 5b4fec54f3a83ec063be26da1defb109445979114b69f189546a72aaff3b6cae＝轮 110 四 callee ret 形机锚"
         "（69B/34 裸 ret）live join")

    # ---- S4 体 B SEQ＋机械解 ----
    got_b = [[a, h, m, o] for a, h, m, o in fb["seq"]]
    chk(got_b == SEQ_B, "S4 seq rows equality (%d)" % len(got_b))
    chk(len(fb["seq"]) == BODY_B["count"], "S4 count")
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(fb["seq"])}
    chk(idx[2] == ("mov", "edi, ecx"), "S4 i2 edi=this")
    chk(idx[3] == ("mov", "esi, dword ptr [edi + 0x74]"), "S4 i3 count load")
    chk(idx[5] == ("je", "0x6f0f2e12"), "S4 i5 empty gate")
    chk(idx[13] == ("mov", "ecx, dword ptr [eax + esi*4]"), "S4 i13 element load")
    chk(idx[17] == ("push", "0") and idx[18] == ("call", "dword ptr [eax + 0x10]"),
        "S4 i17-i18 slot4 virtual call arg 0")
    chk(idx[21] == ("dec", "esi") and idx[22] == ("jmp", "0x6f0f2de7"), "S4 i21-i22 loop back")
    chk(idx[28] == ("lea", "ecx, [edi + 0x58]"), "S4 i28 lea sub-object")
    chk(idx[29] == ("call", "0x6f0f33c0"), "S4 i29 call closer")
    chk(idx[33] == ("ret", ""), "S4 i33 bare ret")
    chk(masked(fb) == BODY_B["masked"], "S4 masked sha")
    got_pushes = [["%08x" % a, o] for a, h, m, o in fb["seq"] if m == "push"]
    chk(got_pushes == BODY_B["pushes"], "S4 push order")
    c33 = R96.body_facts(0x6F0F33C0)
    ent33 = [o for o in OUT_B if o["target"] == "0x6f0f33c0"][0]["callee"]
    chk((c33["size"], c33["count"], c33["kind"]) ==
        (ent33["size"], ent33["count"], ent33["kind"]), "S4 0x6f0f33c0 callee shape")
    chk((c33["seq"][-1][1], c33["seq"][-1][2], c33["seq"][-1][3]) == ("c20800", "ret", "8"),
        "S4 0x6f0f33c0 ret 8")
    chk("6f0f2e0c" in B33C0["e8"], "S4 0x6f0f33c0 e8 census contains own station")
    emit("[S4] 体 B 0x6f0f2dd0 全 34 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(fb["seq"])))
    emit("[S4b] 机械解＝帧外 prologue（push esi/push edi/mov edi,ecx·无 ebp 帧）·签名 thiscall "
         "单参无栈参·裸 ret（c3·轮 110 机锚）＝容器逆序遍历形＝{[edi+0x74]=count 域装载→空门 "
         "je→[edi+0x64]=数组基域→esi=count-1·cmp/jb 门＋lea esi,[eax-1] clamp（下标越界守）"
         "→循环 @0x6f0f2de7 {ecx=[eax+esi*4] 逐元素·非零门 je→eax=[ecx]=元素 vt→push 0·"
         "call dword ptr [eax+0x10]＝**slot4(+0x10) 签名同形逐元素虚调（栈参 0·与 0x6f0f23b0 "
         "三表 slot4 同槽位形·元素类运行期归属 UNPROVEN）**→test esi/je 退→dec esi/jmp 回环}}"
         "→出口 [edi+0x74] 非零门→push eax(count)·push 0·lea ecx,[edi+0x58]·call 0x6f0f33c0"
         "（callee 92B/41 ret_cc4·ret 8＝(this=edi+0x58,0,count) 形·机读）→pop ebx/pop edi/"
         "pop esi/裸 ret＝体内一 jmp 环回（循环背边）＋一 call [eax+0x10] 间接虚调＝masked "
         "sha 3ddcd2530f68d577fc530eac608ba359e462e25177390c7c7c68be04263b19cd＝push 序 {esi/edi/ebx/0/eax/0}")

    # ---- S5 census 三通道双体 ----
    e8a, e9a, dwa = R96.callers_of(A_VA)
    e8b, e9b, dwb = R96.callers_of(B_VA)
    chk(["%08x" % x for x in e8a] == CEN_A["e8"] and len(e9a) == 0 and len(dwa) == 0,
        "S5 census A")
    chk(["%08x" % x for x in e8b] == CEN_B["e8"] and len(e9b) == 0 and len(dwb) == 0,
        "S5 census B")
    st_ok = True
    for st in P110.STATIONS:
        if st["site"] not in ("6f0f23c8", "6f0f23cf"):
            continue
        a = int(st["site"], 16)
        n = len(bytes.fromhex(st["bytes"]))
        st_ok = st_ok and rb(a - 8, 8).hex() == st["before"] and rb(a + n, 8).hex() == st["after"]
    chk(st_ok, "S5 round-110 station windows live join")
    emit("[S5] census 三通道双体＝体 A **E8 恰 1＝[0x6f0f23c8]**（轮 110 STATIONS 站窗逐位 live "
         "join＝唯一 caller＝0x6f0f23b0 i9）/E9=0/dw=0＋体 B **E8 恰 1＝[0x6f0f23cf]**（轮 110 "
         "STATIONS live join＝0x6f0f23b0 i11）/E9=0/dw=0＝**双体内部助体·非虚方法**（dw 三通道"
         "零＝无 .rdata 表挂载·与 0x6f0f23b0 dw=3 三表虚方法形对照）＝0x6f0f23b0→{A,B} 直呼"
         "对唯一上游＝通知链上游宿主域窗闭")

    # ---- S6 邻域带 ----
    bp = BANDPIN
    pa = R96.body_facts(int(bp["A_pred"]["start"], 16))
    chk((("%08x" % pa["start"]), pa["size"], pa["count"], pa["kind"], pa["pre_cc"],
         ("%08x" % pa["iend"])) ==
        (bp["A_pred"]["start"], bp["A_pred"]["size"], bp["A_pred"]["count"],
         bp["A_pred"]["kind"], bp["A_pred"]["pre_cc"], bp["A_pred"]["iend"]),
        "S6 A_pred body PIN")
    chk(rb(pa["iend"] - 6, 6).hex() == bp["A_pred"]["tail6"], "S6 A_pred tail 6B")
    na = R96.body_facts(int(bp["A_next"]["start"], 16))
    chk((("%08x" % na["start"]), na["size"], na["count"], na["kind"], na["pre_cc"]) ==
        (bp["A_next"]["start"], bp["A_next"]["size"], bp["A_next"]["count"],
         bp["A_next"]["kind"], bp["A_next"]["pre_cc"]), "S6 A_next body PIN")
    pb = R96.body_facts(int(bp["B_pred"]["start"], 16))
    chk((("%08x" % pb["start"]), pb["size"], pb["count"], pb["kind"], pb["pre_cc"],
         ("%08x" % pb["iend"])) ==
        (bp["B_pred"]["start"], bp["B_pred"]["size"], bp["B_pred"]["count"],
         bp["B_pred"]["kind"], bp["B_pred"]["pre_cc"], bp["B_pred"]["iend"]),
        "S6 B_pred body PIN")
    chk(rb(pb["iend"] - 6, 6).hex() == bp["B_pred"]["tail6"], "S6 B_pred tail 6B")
    nb = R96.body_facts(int(bp["B_next"]["start"], 16))
    chk((("%08x" % nb["start"]), nb["size"], nb["count"], nb["kind"], nb["pre_cc"]) ==
        (bp["B_next"]["start"], bp["B_next"]["size"], bp["B_next"]["count"],
         bp["B_next"]["kind"], bp["B_next"]["pre_cc"]), "S6 B_next body PIN")
    chk(rb(nb["start"], 8).hex() == bp["B_next"]["head8"], "S6 B_next head 8B")
    chk(bp["A_post_cc"] == 2 and bp["B_post_cc"] == 11, "S6 post walls")
    gap_starts = [g["start"] for g in bp["gap"]]
    chk(gap_starts == ["6f0f2d60", "6f0f2d90"], "S6 gap bodies")
    for g in bp["gap"]:
        gf = R96.body_facts(int(g["start"], 16))
        chk((gf["size"], gf["count"], gf["kind"], gf["pre_cc"]) ==
            (g["size"], g["count"], g["kind"], g["pre_cc"]), "S6 gap %s shape" % g["start"])
    for c in ACALHEADS:
        chk(rb(int(c["target"], 16), 8).hex() == c["head8"], "S6 A-callee head %s" % c["target"])
    emit("[S6] 邻域带＝0x6f0f2c70（41B/20 ret_cc7 head8 558bec568bf18b46）→0x6f0f2ca0（47B/20 ret_cc1"
         "）→0x6f0f2cd0（47B/20 ret_cc1）→0x6f0f2d00（47B/20 ret_cc1 head8 558bec568bf18b86 tail6 "
         "5f5e5dc20400＝…pop edi/pop esi/pop ebp/ret 4·＝**本体 A 自身 callee#3**）→"
         "**0x6f0f2d30 本体 A**（cc2）→0x6f0f2d60（34B/14 ret_cc14 head8 558bec8b55083b51）→"
         "0x6f0f2d90（56B/21 ret_cc8 pre_cc14 head8 558bec837d0c0056 tail6 005e5dc20800·＝**B 前体**）"
         "→**0x6f0f2dd0 本体 B**（cc11）→0x6f0f2e20（30B/14 ret_cc2 head8 558bec568b75088b）＝"
         "**0x6f0f2c7/2d 段九体同带全钉**＝A 四 callee head8 机读 {0x6f0f2ca0/2cd0/2d00 全 "
         "558bec568bf18b86·0x6f0f2c70 558bec568bf18b46}＝同 prologue 族同模板形（四 callee 与"
         "本体五体连续同带＝族域窗另刀沿留）")

    # ---- S7 caller 侧 live join ----
    f23b0 = R96.body_facts(0x6F0F23B0)
    chk(f23b0["sha256"] == P110.SHA_PIN, "S7 caller body sha live join")
    chk((f23b0["start"], f23b0["iend"], f23b0["size"], f23b0["count"], f23b0["kind"]) ==
        (P110.B, P110.IEND_PIN, 99, 30, "ret_cc13"), "S7 caller extent live join")
    st_join = []
    for st in P110.STATIONS:
        if st["site"] not in ("6f0f23c8", "6f0f23cf"):
            continue
        a = int(st["site"], 16)
        n = len(bytes.fromhex(st["bytes"]))
        chk(rb(a - 8, 8).hex() == st["before"] and rb(a + n, 8).hex() == st["after"],
            "S7 station %s window" % st["site"])
        chk(site_aligned(f23b0, a), "S7 station %s aligned" % st["site"])
        st_join.append(st["site"])
    emit("[S7] caller 侧 live join＝0x6f0f23b0 body sha/extent 轮 110 PIN 逐位恒等＋站窗 "
         "0x6f0f23c8（call 体 A）/0x6f0f23cf（call 体 B）before/after 逐位 live join＋站对齐＝"
         "**0x6f0f23b0（三表 slot4 虚方法）→0x6f0f2d30/0x6f0f2dd0 直呼对唯一上游钉**（轮 110 "
         "机锚 join 零重证）")

    # ---- S8 ④0x6f0f2420 own-body ----
    fd = R96.body_facts(D_VA)
    chk((fd["start"], fd["iend"], fd["size"], fd["count"], fd["kind"], fd["pre_cc"]) ==
        (D_VA, int(BODY_D["iend"], 16), BODY_D["size"], BODY_D["count"],
         BODY_D["kind"], BODY_D["pre_cc"]), "S8 extent PIN")
    chk(fd["sha256"] == BODY_D["sha256"], "S8 body sha")
    got_d = [[a, h, m, o] for a, h, m, o in fd["seq"]]
    chk(got_d == SEQ_D, "S8 seq rows equality (%d)" % len(got_d))
    chk(masked(fd) == BODY_D["masked"], "S8 masked sha")
    chk(rb(fd["start"], 8).hex() == P110.NEXT_PIN["first8"], "S8 round-110 NEXT_PIN prologue join")
    nf = R96.body_facts(int(P110.NEXT_PIN["start"], 16)) if hasattr(P110, "NEXT_PIN") else fd
    chk((nf["size"], nf["count"], nf["kind"], nf["pre_cc"]) ==
        (P110.NEXT_PIN["size"], P110.NEXT_PIN["count"], P110.NEXT_PIN["kind"],
         P110.NEXT_PIN["pre_cc"]), "S8 round-110 NEXT_PIN shape join")
    e8d, e9d, dwd = R96.callers_of(D_VA)
    chk(len(e8d) == 0 and len(e9d) == 0, "S8 census e8/e9 zero")
    dw_d = sorted("%08x" % (x[1] if isinstance(x, (tuple, list)) else x) for x in dwd)
    chk(dw_d == DW_D, "S8 census dw two slots")
    fbF = R96.body_facts(0x6F035CC0)
    entF = [o for o in OUT_D if o["target"] == "0x6f035cc0"][0]["callee"]
    chk((fbF["size"], fbF["count"], fbF["kind"]) ==
        (entF["size"], entF["count"], entF["kind"]),
        "S8 0x6f035cc0 round-106 B shape join")
    chk(P106.FB == 0x6F035CC0, "S8 round-106 FB constant join")
    fc = R96.body_facts(0x6F109F90)
    entC = [o for o in OUT_D if o["target"] == "0x6f109f90"][0]["callee"]
    chk((fc["size"], fc["count"], fc["kind"]) ==
        (entC["size"], entC["count"], entC["kind"]), "S8 0x6f109f90 round-110 CALLEES join")
    chk((fc["size"], fc["count"], fc["kind"]) ==
        (P110.CALLEES["6f109f90"]["size"], P110.CALLEES["6f109f90"]["count"],
         P110.CALLEES["6f109f90"]["kind"]), "S8 0x6f109f90 P110.CALLEES equality")
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(fd["seq"])}
    chk(idx[4] == ("or", "dword ptr [esi + 0x4c], 0x1000000"), "S8 i4 flag bit24")
    chk(idx[9] == ("mov", "dword ptr [ecx + 8], eax"), "S8 i9 unlink fwd")
    chk(idx[12] == ("mov", "dword ptr [eax + 4], ecx"), "S8 i12 unlink bwd")
    chk(idx[17] == ("call", "0x6f0f38f0"), "S8 i17 call 0x6f0f38f0")
    chk(idx[18] == ("mov", "eax, dword ptr [esi + 0x124]"), "S8 i18 load +0x124")
    chk(idx[19] == ("lea", "ecx, [esi + 0x108]"), "S8 i19 lea +0x108")
    chk(idx[24] == ("call", "0x6f035cc0"), "S8 i24 call array-delete")
    chk(idx[27] == ("call", "0x6f109f90"), "S8 i27 call closer")
    chk(idx[30] == ("ret", "4"), "S8 i30 ret 4")
    emit("[S8] ④体 0x6f0f2420 own-body extent PIN＝[6f0f2420,6f0f2480) 96B/31 ret_seamless_prologue"
         " pre_cc13（轮 110 NEXT_PIN 邻域带既钉四重 live join＝shape/prologue 8B）sha "
         "341fba786dbbba3cb65d5cf6e2dabcc73c0c97bfb23eefa9fef37077e3eca85e＝全 31 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(fd["seq"])))
    emit("[S8b] 机械解＝序言 558bec568bf1814e（与 0x6f0f23b0 同 prologue 族）·thiscall 单栈参"
         " (ecx=this→esi,[ebp+8]=栈参)·ret 4＝i4 **or dword [esi+0x4c],0x1000000＝旗 bit24 "
         "写站（与 0x6f0f23b0 i5 同形·域写方语义＝注册域窗沿留承原样）**＝i5–i12 双链结点摘除"
         "形 {[esi+4],[esi+8]} 互指重挂（无门直挂形·与 0x6f0f23b0 i12–i19 有门形对照＝机械形"
         "差如实）＝i13 push [ebp+8]·i15/i16 {+4,+8} 清零→i17 call 0x6f0f38f0（callee 69B/35 "
         "ret_cc11 ret 4 机读）＝i18 eax=[esi+0x124]·i19 lea ecx,[esi+0x108]·非零门→i22 push "
         "eax·i23 push 0→i24 **call 0x6f035cc0＝轮 106 B 数组段删除原语既档 own-body live "
         "join（91B/42 ret_cc5·P106.FB 常量 join）**＝i25 push [ebp+8]→i27 **call 0x6f109f90＝"
         "轮 110 四 callee 机锚既档 join（82B/24 ret_cc14 ret 4）**＝i28–i30 pop esi/pop ebp/"
         "ret 4＝masked sha 290b2b536b92809961013627f835cff2dc37f885375e6089f2922f9b81722984＝push 序 {ebp/esi/[ebp+8]/eax/0/[ebp+8]}")

    # ---- S9 ⑤0x6f0f2380 own-body ----
    fe = R96.body_facts(E_VA)
    chk((fe["start"], fe["iend"], fe["size"], fe["count"], fe["kind"], fe["pre_cc"]) ==
        (E_VA, int(BODY_E["iend"], 16), BODY_E["size"], BODY_E["count"],
         BODY_E["kind"], BODY_E["pre_cc"]), "S9 extent PIN")
    chk(fe["sha256"] == BODY_E["sha256"], "S9 body sha")
    got_e = [[a, h, m, o] for a, h, m, o in fe["seq"]]
    chk(got_e == SEQ_E, "S9 seq rows equality (%d)" % len(got_e))
    chk(masked(fe) == BODY_E["masked"], "S9 masked sha")
    pf = R96.body_facts(int(P110.PRED_PIN["start"], 16))
    chk((("%08x" % pf["start"]), pf["size"], pf["count"], pf["kind"], pf["pre_cc"],
         ("%08x" % pf["iend"])) ==
        (P110.PRED_PIN["start"], P110.PRED_PIN["size"], P110.PRED_PIN["count"],
         P110.PRED_PIN["kind"], P110.PRED_PIN["pre_cc"], P110.PRED_PIN["iend"]),
        "S9 round-110 PRED_PIN shape join")
    chk(rb(pf["iend"] - 6, 6).hex() == P110.PRED_LAST6, "S9 round-110 PRED tail join")
    e8e, e9e, dwe = R96.callers_of(E_VA)
    chk(len(e8e) == 0 and len(e9e) == 0, "S9 census e8/e9 zero")
    dw_e = sorted("%08x" % (x[1] if isinstance(x, (tuple, list)) else x) for x in dwe)
    chk(dw_e == DW_E, "S9 census dw two slots")
    f60 = R96.body_facts(0x6F109F60)
    ent60 = [o for o in OUT_E if o["target"] == "0x6f109f60"][0]["callee"]
    chk((f60["size"], f60["count"], f60["kind"]) ==
        (ent60["size"], ent60["count"], ent60["kind"]), "S9 0x6f109f60 shape")
    chk((f60["seq"][-1][1], f60["seq"][-1][2], f60["seq"][-1][3]) == ("c20400", "ret", "4"),
        "S9 0x6f109f60 ret 4")
    f180 = R96.body_facts(0x6F0F3180)
    ent80 = [o for o in OUT_E if o["target"] == "0x6f0f3180"][0]["callee"]
    chk((f180["size"], f180["count"], f180["kind"]) ==
        (ent80["size"], ent80["count"], ent80["kind"]), "S9 0x6f0f3180 shape")
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(fe["seq"])}
    chk(idx[3] == ("push", "dword ptr [ebp + 8]"), "S9 i3 push arg")
    chk(idx[5] == ("call", "0x6f109f60"), "S9 i5 call 0x6f109f60")
    chk(idx[6] == ("mov", "ecx, dword ptr [0x6fbc5fb0]"), "S9 i6 session mgr singleton")
    chk(idx[8] == ("lea", "ecx, [ecx + 0x25c]"), "S9 i8 lea mgr+0x25c")
    chk(idx[9] == ("call", "0x6f0f3180"), "S9 i9 call 0x6f0f3180")
    chk(idx[12] == ("ret", "4"), "S9 i12 ret 4")
    emit("[S9] ⑤体 0x6f0f2380 own-body extent PIN＝[6f0f2380,6f0f23a5) 37B/13 ret_cc11"
         " pre_cc5（轮 110 PRED_PIN 邻域带既钉 live join＝shape/iend/tail6 "
         "005e5dc20400）sha 3eb54561ae11567734c6bd144093085c5df803a582bc6142acd144629e522807＝全 13 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(fe["seq"])))
    emit("[S9b] 机械解＝经典帧 push ebp/mov ebp,esp/push esi·thiscall 单栈参 (ecx=this→esi,"
         "[ebp+8]=栈参)·ret 4＝i3 push [ebp+8]·i5 **call 0x6f109f60（callee 41B/13 ret_cc7 "
         "ret 4 机读＝0x6f109f90 同址族兄弟体·0x6f109 系收尾族形）**＝i6 **mov ecx,"
         "[0x6fbc5fb0]＝轮 108 JASS 会话管理器单例既钉 join（e0269:65/e0211/轮 108 五族体既档"
         "）**·i7 push esi·i8 lea ecx,[ecx+0x25c]·i9 call 0x6f0f3180（callee 32B/13 "
         "ret_seamless_prologue ret 4 机读＝mgr+0x25c 域单参 thiscall 形）＝i10–i12 pop esi/"
         "pop ebp/ret 4＝masked sha a06341230f95b02239bc73008e39a5ed3edac32e3dc6105b1e8a441ab394ad13＝push 序 {ebp/esi/[ebp+8]/esi}")

    # ---- S10 0x6f960f54 锚区勘正候选三通道 ----
    an = ANCHORPIN
    rows = [["%08x" % va, "%08x" % struct.unpack("<I", rb(va, 4))[0]]
            for va in range(0x6F960F48, 0x6F960FB0, 4)]
    chk(rows == an["anchor_region"], "S10 anchor region dwords")
    pairs = [["%08x" % struct.unpack("<I", rb(0x6F960F48 + k * 8, 4))[0],
              "%08x" % struct.unpack("<I", rb(0x6F960F4C + k * 8, 4))[0]] for k in range(8)]
    chk(pairs == an["interleave_pairs"], "S10 interleave 8 pairs")
    chk("%08x" % struct.unpack("<I", rb(0x6F960F88, 4))[0] == an["interleave_tail_colptr"],
        "S10 tail COL ptr")
    td = an["td"]
    chk(rb(int(td["td_base"], 16) + 8, 8) == bytes.fromhex("2e3f41563f244344"),
        "S10 TD name head bytes")
    refs = []
    tb = struct.pack("<I", int(td["td_base"], 16))
    for nm, va0, vs, ro, rs in R96.secs:
        blob = R96.data[ro:ro + min(vs, rs)]
        i = blob.find(tb)
        while i >= 0:
            refs.append([nm, "%08x" % (va0 + i)])
            i = blob.find(tb, i + 1)
    chk(refs == an["td_refs"], "S10 TD refs exactly two")
    rc = {}
    for c in an["col_cands"]:
        col_va = int(c["col"], 16)
        chk(struct.unpack("<I", rb(col_va, 4))[0] == int(c["sig"], 16) and c["std_col"],
            "S10 COL %s std shape" % c["col"])
        n = 0
        cb = struct.pack("<I", col_va)
        for nm, va0, vs, ro, rs in R96.secs:
            blob = R96.data[ro:ro + min(vs, rs)]
            i = blob.find(cb)
            while i >= 0:
                n += 1
                i = blob.find(cb, i + 1)
        rc[c["col"]] = n
    chk(rc == an["col_refcount"], "S10 COL refcount {6fa71f54:0, 6fa7229c:1}")
    for site, ent in VTPIN.items():
        addr = int(site, 16)
        lo, hi = (int(x, 16) for x in ent["seg"])
        raw = struct.unpack("<I", rb(addr, 4))[0]
        chk("%08x" % raw == ent["raw_value"], "S10 %s raw value" % site)
        chk(lo <= addr < hi, "S10 %s in seg" % site)
        col = struct.unpack("<I", rb(lo - 4, 4))[0]
        chk("%08x" % col == ent["col"], "S10 %s COL live" % site)
        td_rva = struct.unpack("<I", rb(col + 0xC, 4))[0]
        td_va = td_rva + R96.base if td_rva < 0x10000000 else td_rva
        chk("%08x" % td_va == ent["td"], "S10 %s TD live" % site)
        name = rb(td_va + 8, 96).split(b"\x00")[0].decode("ascii", "replace")
        chk(name == ent["td_name"], "S10 %s TD name decode" % site)
    chk(int(CDYNPIN["s17"], 16) == 0x6F0F2380 and int(CDYNPIN["s18"], 16) == 0x6F0F2420,
        "S10 value join literals")
    chk(struct.unpack("<I", rb(0x6F960F54 + 0x44, 4))[0] == 0x6F0F2380 and
        struct.unpack("<I", rb(0x6F960F54 + 0x48, 4))[0] == 0x6F0F2420,
        "S10 round-110 ADJ value join")
    chk(P110.ADJ["cdyntable_s17"] == CDYNPIN["s17"] and
        P110.ADJ["cdyntable_s18"] == CDYNPIN["s18"], "S10 P110.ADJ equality")
    sd = an["slotdump"]
    for label, base_s in (("crlagentdef", "6f960e34"), ("clinkedlist_def", "6f960f8c")):
        rows = ["%08x" % struct.unpack("<I", rb(int(base_s, 16) + k * 4, 4))[0] for k in range(8)]
        chk(rows == sd[label]["slots0_7"], "S10 slotdump %s" % label)
    for p in an["pair_plus_c"]:
        tdc = struct.unpack("<I", rb(int(p["elem"], 16) + 0xC, 4))[0]
        chk("%08x" % tdc == p["plus_c"] and (tdc == int(td["td_base"], 16)) == p["is_cdyntable_td"],
            "S10 pair +0xC check %s" % p["elem"])
    emit("[S10] **0x6f960f54 锚区勘正候选（e0231:397 归属读法差·地址→值对正确·表归属不成立）**"
         "＝三通道机读：①锚区 0x6f960f48..0x6f960f87＝**8 对 (COL 指针, 代码指针) 交错形**"
         "（COL 标准形 sig=0/pTD@+0xC·TD 各异＝非虚表形·语义 UNPROVEN）＋0x6f960f88＝次表 "
         "COL 指针 0x6fa72218；**0x6f960f54＝对 2（COL 0x6fa7229c→TD 0x6fb7f378＝"
         ".?AV?$CDynTable@PAV?$CSiRequest@VCPrBehavior@NIpse@@J@NIpse@@@NTempest@@·函数 "
         "0x6f105f10）的函数元素＝非表基**；②TD 全图引用恰 2 处 {0x6fa71f60∈标准 COL "
         "0x6fa71f54（sig0）·0x6fa722a8∈交错对元素 0x6fa7229c 结构}＝**COL 0x6fa71f54 全图"
         "引用 0 次·COL 0x6fa7229c 全图引用恰 1 次（即交错对元素）＝CDynTable<CSiRequest> "
         "RTTI 名零虚表挂载**；③真表＝**CRlAgentDef@NIpse vt [0x6f960e34,0x6f960e7c)（COL "
         "0x6fa70fb8/TD 0x6fb7ea68）slot3(+0xc)=0x6f0f2380·slot4(+0x10)=0x6f0f2420**＋"
         "**CLinkedList<CRlAgentDef@NIpse> vt [0x6f960f8c,0x6f960fd4)（COL 0x6fa72218/TD "
         "0x6fb7f6c8）slot3/slot4 同值**＝双真表 slot3/4 COL/TD 机解码名（轮 110 同款走链）＝"
         "**e0231:397『vft=0x6f960f54 s17(+44)/s18(+48)』地址→值对逐点全等（rb(0x6f960f54+"
         "0x44)=0x6f0f2380/rb(+0x48)=0x6f0f2420＝轮 110 ADJ live join 零漂移）·表归属读法差"
         "＝勘正候选登记（原文不回改·既档 0x6f960e44/0x6f960f9c 双站点漏记＋0x6f0f2380 普查"
         "缺席两笔并入）**＝双体虚方法归属机读定谳＝CRlAgentDef 族 slot3/slot4 对（与 0x6f0f23b0 "
         "族 slot3=0x6f0f2350/slot4=本面对照＝slot3/4 成对谱族形）")

    emit("[沿留] ②0x6f109f90 own-body（e0250e vt 槽引用级在档·零 own-body＝轮 110 清单②承"
         "原样·本窗不取）③[esi+0x4c] bit24 旗域写方语义＝注册域窗沿留 ⑥运行期虚调分发通道"
         "＝他机承原样 ⑦轮 109 清单②③④承原样 ⑧0x6f0f2c70/2ca0/2cd0/2d00/2d60/2d90/2e20 "
         "七邻体 own-body 逐句（同带族形·族域窗另刀）⑨0x6f0f33c0（92B/41 ret 8）/0x6f0f38f0"
         "（69B/35）/0x6f109f60（41B/13）/0x6f0f3180（32B/13）/0x6f105f10（交错对函数元素）"
         "own-body＝按需域窗 ⑩B 体元素类运行期归属＝他机 ⑪交错 (COL,函数) 对数组语义＝"
         "UNPROVEN 登记面＝**轮 110 沿留移交①「0x6f0f2d30/0x6f0f2dd0 own-body」就此闭合（21＋"
         "34 条 SEQ＋census 三通道＋邻域带九体＋caller live join＋④⑤ own-body 落档不落码）**")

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
