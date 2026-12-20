# -*- coding: utf-8 -*-
# AUDIO-NEIGHBAND3-EV 探针（audio 台账轮 124·probe_audio_neighband3_ev.py）：e0291 轮 121 节
# 沿留移交③兑现＝0x6f1a77c1 后邻带 3 体 own-body 逐句＝{0x6f1a77d0/0x6f1a77e0/0x6f1a78a0}
# ＝逐件 extent 复钉 join（注记六十九 S5 后邻带登记值＝probe_audio_final7790_ev BANDF 链）
# ＋全 SEQ 68 条（3＋63＋2）＋masked sha＋census 三通道（d0 E8=1／e0 E8=7·dw=9／a0 四通道
# 全零＝静态孤儿）＋jcc/rel 第二通道全零双通道负证＋8 E8 站窗 before/after＋prev_insn＋宿主
# extent 级（归容候选非定谳如实登记）＋dw 9 槽 COL/TD 归容 walk（slot15(+0x3c) 平行谱族九
# 表·CPresenceTagged@NTempest slot15 与 FINAL7790 slot4 同表 COL 既档 live join·e0231 五
# dword＋e0250e 三站既档 join）＋slot1 体→d0 唯一站双向互证＋全局槽 0x6fbe40a4 .data raw
# 映射尾零填充区机读（FINAL7790 0x6fbe40a8 邻槽 -4）＋+0x9c 同偏移两形族（d0 全局槽基/a0
# ecx 基）＋e0 逐字节 f(b)=(b*0x7a2d)^b 累加＝E-0219 校验折叠常量族既档 join（新实例）。
# 域词不猜＝只登记机读事实与既档 join。＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe
# 启动/attach/运行期探针；零视觉判读；PIN=builder .local/audio-neighband3-ev-r124/
# （recon/recon2/recon3→facts/facts2/facts3.json→gen_probe.py 自 Game.dll 机械读数注入
# 零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_final7790_ev as P121  # noqa: E402  模块级零副作用＝PIN 链
import probe_audio_neigh7_ev as P114  # noqa: E402  jcc_rel_inbound

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-neighband3-ev.txt")
NL = chr(10)

R96 = P121.R96
rb = R96.rb

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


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


def sec_of(va):
    for nm, sva, vsize, raw, rsize in R96.secs:
        if sva <= va < sva + vsize:
            return nm, sva, vsize, rsize
    return None, None, None, None


def col_walk(slot):
    for back in range(0, 41):
        cand = slot - 4 * back
        v = struct.unpack("<I", rb(cand, 4))[0]
        if 0x6F900000 <= v < 0x6FC00000:
            sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(v, 20))
            if sig == 0 and coff == 0 and 0x6FA00000 <= ptd < 0x6FC00000:
                name = rb(ptd + 8, 120).split(b"\x00")[0].decode("ascii", "replace")
                return {"back_slots": back, "col": "%08x" % v, "td": "%08x" % ptd,
                        "td_name": name, "chd": "%08x" % cdc}
    return {"col": None}


B_D0 = 0x6F1A77D0
B_E0 = 0x6F1A77E0
B_A0 = 0x6F1A78A0

D0 = {'addr': '6f1a77d0', 'start': '6f1a77d0', 'iend': '6f1a77db', 'size': 11, 'count': 3, 'kind': 'ret_cc5', 'pre_cc': 15, 'post_cc': 5, 'next_start': '6f1a77e0', 'sha256': '72676abe597bd3579d38903010846a3e7994d343a5829775328fa768680fdd09', 'masked_sha256': 'dcd919480ecbc66219bcc432961dbbd237d5cf7a9c97e20365eb532778178e3f', 'head8': 'a1a440be6f059c00', 'tail6': '059c000000c3', 'seq': [[1864005584, 'a1a440be6f', 'mov', 'eax, dword ptr [0x6fbe40a4]'], [1864005589, '059c000000', 'add', 'eax, 0x9c'], [1864005594, 'c3', 'ret', '']], 'pushes': []}
E0 = {'addr': '6f1a77e0', 'start': '6f1a77e0', 'iend': '6f1a7896', 'size': 182, 'count': 63, 'kind': 'ret_cc10', 'pre_cc': 5, 'post_cc': 10, 'next_start': '6f1a78a0', 'sha256': 'db59bb703a974dad01b0c78b0e62f5d6de967366100c99aba3468651a631931f', 'masked_sha256': '3948bf4ae1ec7b1ccd69d2c8151f8b7bdd2931a9e895e74ee02f2f55c70ccab7', 'head8': '558bec53568bf157', 'tail6': '5e5b5dc20400', 'seq': [[1864005600, '55', 'push', 'ebp'], [1864005601, '8bec', 'mov', 'ebp, esp'], [1864005603, '53', 'push', 'ebx'], [1864005604, '56', 'push', 'esi'], [1864005605, '8bf1', 'mov', 'esi, ecx'], [1864005607, '57', 'push', 'edi'], [1864005608, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [1864005611, '8b5e14', 'mov', 'ebx, dword ptr [esi + 0x14]'], [1864005614, '8bcb', 'mov', 'ecx, ebx'], [1864005616, 'c1e910', 'shr', 'ecx, 0x10'], [1864005619, '8bd1', 'mov', 'edx, ecx'], [1864005621, '0fb6c9', 'movzx', 'ecx, cl'], [1864005624, 'c1ea08', 'shr', 'edx, 8'], [1864005627, '81e2ff000000', 'and', 'edx, 0xff'], [1864005633, '69c22d7a0000', 'imul', 'eax, edx, 0x7a2d'], [1864005639, '33c2', 'xor', 'eax, edx'], [1864005641, '0107', 'add', 'dword ptr [edi], eax'], [1864005643, '8b17', 'mov', 'edx, dword ptr [edi]'], [1864005645, '69c12d7a0000', 'imul', 'eax, ecx, 0x7a2d'], [1864005651, '33c1', 'xor', 'eax, ecx'], [1864005653, '8bcb', 'mov', 'ecx, ebx'], [1864005655, '03d0', 'add', 'edx, eax'], [1864005657, 'c1e908', 'shr', 'ecx, 8'], [1864005660, '81e1ff000000', 'and', 'ecx, 0xff'], [1864005666, '69c12d7a0000', 'imul', 'eax, ecx, 0x7a2d'], [1864005672, '33c1', 'xor', 'eax, ecx'], [1864005674, '0fb6cb', 'movzx', 'ecx, bl'], [1864005677, '03d0', 'add', 'edx, eax'], [1864005679, '69c12d7a0000', 'imul', 'eax, ecx, 0x7a2d'], [1864005685, '33c1', 'xor', 'eax, ecx'], [1864005687, '03d0', 'add', 'edx, eax'], [1864005689, '8917', 'mov', 'dword ptr [edi], edx'], [1864005691, '8b4618', 'mov', 'eax, dword ptr [esi + 0x18]'], [1864005694, '8bd8', 'mov', 'ebx, eax'], [1864005696, 'c1eb10', 'shr', 'ebx, 0x10'], [1864005699, '894508', 'mov', 'dword ptr [ebp + 8], eax'], [1864005702, '8bcb', 'mov', 'ecx, ebx'], [1864005704, 'c1e908', 'shr', 'ecx, 8'], [1864005707, '81e1ff000000', 'and', 'ecx, 0xff'], [1864005713, '69c12d7a0000', 'imul', 'eax, ecx, 0x7a2d'], [1864005719, '33c1', 'xor', 'eax, ecx'], [1864005721, '0fb6cb', 'movzx', 'ecx, bl'], [1864005724, '69f12d7a0000', 'imul', 'esi, ecx, 0x7a2d'], [1864005730, '03d0', 'add', 'edx, eax'], [1864005732, '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'], [1864005735, '33f1', 'xor', 'esi, ecx'], [1864005737, '03f2', 'add', 'esi, edx'], [1864005739, '8bd0', 'mov', 'edx, eax'], [1864005741, '0fb6c0', 'movzx', 'eax, al'], [1864005744, '69c82d7a0000', 'imul', 'ecx, eax, 0x7a2d'], [1864005750, 'c1ea08', 'shr', 'edx, 8'], [1864005753, '81e2ff000000', 'and', 'edx, 0xff'], [1864005759, '33c8', 'xor', 'ecx, eax'], [1864005761, '69c22d7a0000', 'imul', 'eax, edx, 0x7a2d'], [1864005767, '03ce', 'add', 'ecx, esi'], [1864005769, '33c2', 'xor', 'eax, edx'], [1864005771, '03c1', 'add', 'eax, ecx'], [1864005773, '8907', 'mov', 'dword ptr [edi], eax'], [1864005775, '5f', 'pop', 'edi'], [1864005776, '5e', 'pop', 'esi'], [1864005777, '5b', 'pop', 'ebx'], [1864005778, '5d', 'pop', 'ebp'], [1864005779, 'c20400', 'ret', '4']], 'pushes': [['6f1a77e0', 'ebp'], ['6f1a77e3', 'ebx'], ['6f1a77e4', 'esi'], ['6f1a77e7', 'edi']], 'imul_k': 8}
A0 = {'addr': '6f1a78a0', 'start': '6f1a78a0', 'iend': '6f1a78a7', 'size': 7, 'count': 2, 'kind': 'ret_cc9', 'pre_cc': 10, 'post_cc': 9, 'next_start': '6f1a78b0', 'sha256': '298863498c0933c9b292bc9c537b8e378509213dc4b7e9eb7e8f82d61dc23ad8', 'masked_sha256': '298863498c0933c9b292bc9c537b8e378509213dc4b7e9eb7e8f82d61dc23ad8', 'head8': '8d819c000000c3cc', 'tail6': '819c000000c3', 'seq': [[1864005792, '8d819c000000', 'lea', 'eax, [ecx + 0x9c]'], [1864005798, 'c3', 'ret', '']], 'pushes': []}
CEN = {'d0': {'e8': ['6f03a594'], 'e9': [], 'dw': []}, 'e0': {'e8': ['6f0f938c', '6f0fe98c', '6f0ffbe2', '6f10027c', '6f10a0c2', '6f112c72', '6f116882'], 'e9': [], 'dw': [['.rdata', '6f952798'], ['.rdata', '6f95ffe8'], ['.rdata', '6f9600d8'], ['.rdata', '6f960140'], ['.rdata', '6f960220'], ['.rdata', '6f96028c'], ['.rdata', '6f9602d4'], ['.rdata', '6f96033c'], ['.rdata', '6f960ad4']]}, 'a0': {'e8': [], 'e9': [], 'dw': []}}
STATIONS = [{'site': '6f03a594', 'bytes': 'e837d21600', 'before': '5ec3cccc56578bf1', 'after': '8b4e048bf88b5608', 'host': {'start': '6f03a590', 'iend': '6f03a5ce', 'size': 62, 'count': 23, 'kind': 'ret_cc2', 'pre_cc': 2, 'sha256': '8540badbe7f2930b559d67effdc08f44319039a94c685045af3932355c3115d5', 'head8': '56578bf1e837d216', 'off': 4}, 'prev_insn': ['6f03a592', '8bf1', 'mov', 'esi, ecx'], 'prev_off': 2}, {'site': '6f0f938c', 'bytes': 'e84fe40a00', 'before': '56578b7d088bf157', 'after': '8b461c8bd8894508', 'host': {'start': '6f0f9380', 'iend': '6f0f953e', 'size': 446, 'count': 145, 'kind': 'ret_cc2', 'pre_cc': 3, 'sha256': 'a879597e344adac4acded1589f42bb7625254b8d4118e5023df9665810039173', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0f938b', '57', 'push', 'edi'], 'prev_off': 1}, {'site': '6f0fe98c', 'bytes': 'e84f8e0a00', 'before': '56578b7d088bf157', 'after': '8b46408bd8894508', 'host': {'start': '6f0fe980', 'iend': '6f0fec3a', 'size': 698, 'count': 223, 'kind': 'ret_cc6', 'pre_cc': 0, 'sha256': 'ec6fd455552f446c92c277856ab312c6298028703a016642aae39ef0c43023ab', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0fe98b', '57', 'push', 'edi'], 'prev_off': 1}, {'site': '6f0ffbe2', 'bytes': 'e8f97b0a00', 'before': '08578bf956897df4', 'after': '837f3800c7450800', 'host': {'start': '6f0ffbd0', 'iend': '6f10026c', 'size': 1692, 'count': 530, 'kind': 'ret_cc4', 'pre_cc': 0, 'sha256': '0a3e8f2249bcb5908ccd9db0474e1dd04651e7c702ae2418b2c3c7dc0c3f3b60', 'head8': '558bec83ec0c5356', 'off': 18}, 'prev_insn': ['6f0ffbdf', '897df4', 'mov', 'dword ptr [ebp - 0xc], edi'], 'prev_off': 3}, {'site': '6f10027c', 'bytes': 'e85f750a00', 'before': '56578b7d088bf157', 'after': '8b461c8bd8894508', 'host': {'start': '6f100270', 'iend': '6f1003da', 'size': 362, 'count': 119, 'kind': 'ret_cc6', 'pre_cc': 4, 'sha256': '79c958124938ccb8bd90b5b0b33d60acda63eeea772e28b40af9dc0f94c0a849', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f10027b', '57', 'push', 'edi'], 'prev_off': 1}, {'site': '6f10a0c2', 'bytes': 'e819d70900', 'before': '7d088bf1578975f8', 'after': '8b46448bd8894508', 'host': {'start': '6f10a0b0', 'iend': '6f10a33c', 'size': 652, 'count': 209, 'kind': 'ret_cc4', 'pre_cc': 4, 'sha256': 'f804736f02fff371188875b3ec1267b0bddfff1ebd814b0ab3dad54d68833c55', 'head8': '558bec83ec085356', 'off': 18}, 'prev_insn': ['6f10a0bf', '8975f8', 'mov', 'dword ptr [ebp - 8], esi'], 'prev_off': 3}, {'site': '6f112c72', 'bytes': 'e8694b0900', 'before': '7d088bf1578975f0', 'after': '8b461c8bd8894508', 'host': {'start': '6f112c60', 'iend': '6f113211', 'size': 1457, 'count': 452, 'kind': 'ret_cc15', 'pre_cc': 12, 'sha256': '9eaa06823e69e3e7ae137fb3b8d90b769fe1c7930d53aa15b3ac3561bdc57716', 'head8': '558bec83ec1c5356', 'off': 18}, 'prev_insn': ['6f112c6f', '8975f0', 'mov', 'dword ptr [ebp - 0x10], esi'], 'prev_off': 3}, {'site': '6f116882', 'bytes': 'e8590f0900', 'before': '08578bf956897df8', 'after': '83c720c745080c00', 'host': {'start': '6f116870', 'iend': '6f116b5d', 'size': 749, 'count': 232, 'kind': 'ret_cc3', 'pre_cc': 8, 'sha256': 'e3c6674b33fab689df959332d0ebbb4e513e40edded8e53c0e1a5db4389e8014', 'head8': '558bec83ec085356', 'off': 18}, 'prev_insn': ['6f11687f', '897df8', 'mov', 'dword ptr [ebp - 8], edi'], 'prev_off': 3}]
DW9 = [{'value': '6f1a77e0', 'neighbors': [['6f952784', '6f03a460'], ['6f952788', '6f03a4c0'], ['6f95278c', '6f03a8c0'], ['6f952790', '6f03a490'], ['6f952794', '6f03a8a0'], ['6f952798', '6f1a77e0'], ['6f95279c', '6f03a350'], ['6f9527a0', '73657250'], ['6f9527a4', '65636e65'], ['6f9527a8', '67676154'], ['6f9527ac', '00006465']], 'col': {'slot': '6f952798', 'back_slots': 16, 'col': '6fa6c454', 'td': '6fb7a458', 'td_name': '.?AVCPresenceTagged@NTempest@@', 'chd': '00000000'}, 'site': '6f952798'}, {'value': '6f1a77e0', 'neighbors': [['6f95ffd4', '6f0f4940'], ['6f95ffd8', '6f03a4c0'], ['6f95ffdc', '6f03a8c0'], ['6f95ffe0', '6f03a490'], ['6f95ffe4', '6f03a8a0'], ['6f95ffe8', '6f1a77e0'], ['6f95ffec', '6f03a350'], ['6f95fff0', '6150724c'], ['6f95fff4', '6e696874'], ['6f95fff8', '73795367'], ['6f95fffc', '00000000']], 'col': {'slot': '6f95ffe8', 'back_slots': 16, 'col': '6fa70bd4', 'td': '6fb7e718', 'td_name': '.?AVCLrPathingSys@NIpse@@', 'chd': '00000000'}, 'site': '6f95ffe8'}, {'value': '6f1a77e0', 'neighbors': [['6f9600c4', '6f0f9750'], ['6f9600c8', '6f03a4c0'], ['6f9600cc', '6f03a8c0'], ['6f9600d0', '6f03a490'], ['6f9600d4', '6f03a8a0'], ['6f9600d8', '6f1a77e0'], ['6f9600dc', '6f03a350'], ['6f9600e0', '6fa70f00'], ['6f9600e4', '6f0f8ef0'], ['6f9600e8', '6fa70e70'], ['6f9600ec', '6f0f8e60']], 'col': {'slot': '6f9600d8', 'back_slots': 16, 'col': '6fa70db8', 'td': '6fb7e868', 'td_name': '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@', 'chd': '00000000'}, 'site': '6f9600d8'}, {'value': '6f1a77e0', 'neighbors': [['6f96012c', '6f0f9800'], ['6f960130', '6f03a4c0'], ['6f960134', '6f03a8c0'], ['6f960138', '6f03a490'], ['6f96013c', '6f03a8a0'], ['6f960140', '6f1a77e0'], ['6f960144', '6f03a350'], ['6f960148', '786f7250'], ['6f96014c', '74696d69'], ['6f960150', '70614d79'], ['6f960154', '00000000']], 'col': {'slot': '6f960140', 'back_slots': 16, 'col': '6fa70d20', 'td': '6fb7e844', 'td_name': '.?AVCProximityMap@NIpse@@', 'chd': '00000000'}, 'site': '6f960140'}, {'value': '6f1a77e0', 'neighbors': [['6f96020c', '6f11e260'], ['6f960210', '6f03a4c0'], ['6f960214', '6f03a8c0'], ['6f960218', '6f03a490'], ['6f96021c', '6f03a8a0'], ['6f960220', '6f1a77e0'], ['6f960224', '6f03a350'], ['6f960228', '6f771134'], ['6f96022c', '6f102770'], ['6f960230', '65427250'], ['6f960234', '69766168']], 'col': {'slot': '6f960220', 'back_slots': 16, 'col': '6fa710fc', 'td': '6fb7eb00', 'td_name': '.?AVCPrBehavior@NIpse@@', 'chd': '00000000'}, 'site': '6f960220'}, {'value': '6f1a77e0', 'neighbors': [['6f960278', '6f100630'], ['6f96027c', '6f03a4c0'], ['6f960280', '6f03a8c0'], ['6f960284', '6f03a490'], ['6f960288', '6f03a8a0'], ['6f96028c', '6f1a77e0'], ['6f960290', '6f03a350'], ['6f960294', '6fa71010'], ['6f960298', '6f101e90'], ['6f96029c', '6f1006b0'], ['6f9602a0', '6f0fcd90']], 'col': {'slot': '6f96028c', 'back_slots': 16, 'col': '6fa7182c', 'td': '6fb7eaac', 'td_name': '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@', 'chd': '00000000'}, 'site': '6f96028c'}, {'value': '6f1a77e0', 'neighbors': [['6f9602c0', '6f100640'], ['6f9602c4', '6f03a4c0'], ['6f9602c8', '6f03a8c0'], ['6f9602cc', '6f03a490'], ['6f9602d0', '6f03a8a0'], ['6f9602d4', '6f1a77e0'], ['6f9602d8', '6f03a350'], ['6f9602dc', '65636341'], ['6f9602e0', '6172656c'], ['6f9602e4', '4d726f74'], ['6f9602e8', '00007061']], 'col': {'slot': '6f9602d4', 'back_slots': 16, 'col': '6fa71010', 'td': '6fb7ea88', 'td_name': '.?AVCAcceleratorMap@NIpse@@', 'chd': '00000000'}, 'site': '6f9602d4'}, {'value': '6f1a77e0', 'neighbors': [['6f960328', '6f10f4f0'], ['6f96032c', '6f03a4c0'], ['6f960330', '6f03a8c0'], ['6f960334', '6f03a490'], ['6f960338', '6f03a8a0'], ['6f96033c', '6f1a77e0'], ['6f960340', '6f03a350'], ['6f960344', '6150724c'], ['6f960348', '6e696874'], ['6f96034c', '63634167'], ['6f960350', '00000000']], 'col': {'slot': '6f96033c', 'back_slots': 16, 'col': '6fa710a8', 'td': '6fb7eadc', 'td_name': '.?AVCLrPathingAcc@NIpse@@', 'chd': '00000000'}, 'site': '6f96033c'}, {'value': '6f1a77e0', 'neighbors': [['6f960ac0', '6f11e260'], ['6f960ac4', '6f03a4c0'], ['6f960ac8', '6f03a8c0'], ['6f960acc', '6f03a490'], ['6f960ad0', '6f03a8a0'], ['6f960ad4', '6f1a77e0'], ['6f960ad8', '6f03a350'], ['6f960adc', '6f771134'], ['6f960ae0', '6f102770'], ['6f960ae4', '6f506842'], ['6f960ae8', '61686542']], 'col': {'slot': '6f960ad4', 'back_slots': 16, 'col': '6fa71524', 'td': '6fb7ec88', 'td_name': '.?AVCBhPoBehavior@NIpse@@', 'chd': '00000000'}, 'site': '6f960ad4'}]
CPT = {'lo': '6f95275c', 'hi': '6f9527c4', 'col': '6fa6c454', 'td': '6fb7a458', 'td_name': '.?AVCPresenceTagged@NTempest@@', 'slot1': '6f03a590', 'slot15': '6f1a77e0', 'slot15_site': '6f952798', 'slot1_site': '6f952760', 'slot15_off': 60, 'slot15_idx': 15}
GS = {'site': '6fbe40a4', 'sec': '.data', 'va': '6fb59000', 'rsize': 389120, 'raw_backed': False}
E0231_SITES = ['6f960140', '6f95ffe8', '6f9600d8', '6f96028c', '6f96033c']          # e0231-wsimsub-ev-static 既档 vt 锚（s17(+44)/s19(+4c) 落位 dword）
E0250E_SITES = ['6f960220', '6f96033c', '6f960ad4']        # e0250e-bodies-asm 既档 +0x03c 三站
NEXT_HEAD8 = {'d0': '558bec53568bf157', 'e0': '8d819c000000c3cc', 'a0': '8b4128c3cccccccc'}            # 带后邻首 8 字节（链续读）


def body_one(tag, addr, pin):
    f = R96.body_facts(addr)
    live = (("%08x" % f["start"]), ("%08x" % f["iend"]), f["iend"] - f["start"],
            len(f["seq"]), f["kind"], f["pre_cc"])
    chk(live == (pin["start"], pin["iend"], pin["size"], pin["count"], pin["kind"],
                 pin["pre_cc"]), "S1 %s extent PIN" % tag)
    chk(f["sha256"] == pin["sha256"], "S1 %s body sha" % tag)
    br = P121.BANDF[{"d0": 0, "e0": 1, "a0": 2}[tag]]
    chk(live[:6] == (br["start"], br["iend"], br["size"], br["count"],
                     br["kind"], br["pre_cc"]) and br["next_start"] == pin["next_start"]
        and br["post_cc"] == pin["post_cc"],
        "S1 %s extent == 注记六十九 S5 BANDF 登记值" % tag)
    chk(("%08x" % (f["iend"] + pin["post_cc"])) == pin["next_start"],
        "S1 %s post wall -> next" % tag)
    chk(rb(f["iend"], pin["post_cc"]) == bytes([0xCC]) * pin["post_cc"],
        "S1 %s post cc wall" % tag)
    chk(rb(addr - pin["pre_cc"], pin["pre_cc"]) == bytes([0xCC]) * pin["pre_cc"],
        "S1 %s pre cc wall" % tag)
    chk(rb(addr, 8).hex() == pin["head8"], "S1 %s head8" % tag)
    chk(rb(f["iend"] - 6, 6).hex() == pin["tail6"], "S1 %s tail6" % tag)
    chk(masked(addr, pin["size"], f["seq"]) == pin["masked_sha256"],
        "S1 %s masked sha" % tag)
    chk(rb(int(pin["next_start"], 16), 8).hex() == NEXT_HEAD8[tag],
        "S1 %s next head8" % tag)
    got = [[a, h, m, o] for a, h, m, o in f["seq"]]
    chk(got == pin["seq"], "S2 %s seq rows equality (%d)" % (tag, len(got)))
    jccs = [r for r in f["seq"] if r[2].startswith("j")]
    calls = [r for r in f["seq"] if r[2] == "call"]
    pushes = [["%08x" % a, o] for a, h, m, o in f["seq"] if m == "push"]
    chk(not jccs, "S2 %s zero jcc" % tag)
    chk(not calls, "S2 %s zero call" % tag)
    chk(pushes == pin["pushes"], "S2 %s push order" % tag)
    return f


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..121 PIN 链"
         " import（probe_audio_final7790_ev←neigh7←2d30←23b0←fwdpad←notifchain←…）复用"
         "零手抄")

    # ---- S1 三体 extent 复钉 join（注记六十九 S5 BANDF 登记值）＋链闭合 ----
    f0 = body_one("d0", B_D0, D0)
    f1 = body_one("e0", B_E0, E0)
    f2 = body_one("a0", B_A0, A0)
    chk(B_D0 == int(P121.BODY["iend"], 16) + P121.BODY["post_cc"]
        and B_D0 - D0["pre_cc"] == int(P121.BODY["iend"], 16),
        "S1 wall chain 0x6f1a7790->d0")
    chk(int(D0["iend"], 16) + D0["post_cc"] == B_E0, "S1 chain d0->e0")
    chk(int(E0["iend"], 16) + E0["post_cc"] == B_A0, "S1 chain e0->a0")
    emit("[S1] 后邻带 3 体 extent 复钉 join＝**0x6f1a77d0 [0x6f1a77d0,0x6f1a77db) 11B/3 "
         "ret_cc5 pre_cc15 post_cc5 sha " + D0["sha256"] + "／0x6f1a77e0 "
         "[0x6f1a77e0,0x6f1a7896) 182B/63 ret_cc10 pre_cc5 post_cc10 sha " +
         E0["sha256"] + "／0x6f1a78a0 [0x6f1a78a0,0x6f1a78a7) 7B/2 ret_cc9 pre_cc10 "
         "post_cc9 sha " + A0["sha256"] + "＝逐件与注记六十九 S5 BANDF 登记值逐位恒等"
         "（extent 级登记→本窗展开）＝壁链闭合 {0x6f1a7790 post_cc15→d0 pre_cc15→"
         "d0 post_cc5→e0 pre_cc5→e0 post_cc10→a0 pre_cc10→a0 post_cc9→next "
         "0x6f1a78b0}＝next head8 {d0→e0 " + NEXT_HEAD8["d0"] + "／e0→a0 " +
         NEXT_HEAD8["e0"] + "／a0→0x6f1a78b0 " + NEXT_HEAD8["a0"] +
         "（**e0287-gsfields L59 +0x28 族 23 站清单既档引用级 join**）}＝masked sha "
         "{d0 " + D0["masked_sha256"][:16] + "…（0x6fbe40a4 绝对址掩零）／a0 masked=="
         "sha（体内零绝对址）／e0 masked " + E0["masked_sha256"][:16] + "…（imul imm 窗"
         "误掩 PIN 伪影·确定性两方恒等）}")

    # ---- S2 全 SEQ 68 条＋机械解 ----
    emit("[S2] d0 全 3 条：")
    emit(NL.join("%3d %08x %-14s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f0["seq"])))
    emit("[S2] e0 全 63 条：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f1["seq"])))
    emit("[S2] a0 全 2 条：")
    emit(NL.join("%3d %08x %-14s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f2["seq"])))
    # d0 机械解断言
    i0 = f0["seq"][0]
    chk(i0[1] == D0["seq"][0][1] and i0[2] == "mov" and "0x6fbe40a4" in i0[3],
        "S2 d0 i0 moffs 全局槽读")
    chk(f0["seq"][1][2] == "add" and "0x9c" in f0["seq"][1][3], "S2 d0 i1 add 0x9c")
    chk(f0["seq"][2][2] == "ret", "S2 d0 i2 ret")
    # e0 机械解断言
    rows = f1["seq"]
    chk(rows[0][2] == "push" and rows[1][2] == "mov" and rows[2][2] == "push",
        "S2 e0 prologue")
    dom14 = [r for r in rows if r[2] == "mov" and r[3] == "ebx, dword ptr [esi + 0x14]"]
    dom18 = [r for r in rows if r[2] == "mov" and r[3] == "eax, dword ptr [esi + 0x18]"]
    chk(len(dom14) == 1 and len(dom18) == 1, "S2 e0 双域读 {+0x14,+0x18} 各恰 1")
    imuls = [r for r in rows if r[2] == "imul"]
    chk(len(imuls) == E0["imul_k"] and
        all("2d7a" in r[1] for r in imuls), "S2 e0 imul 全 0x7a2d x%d" % E0["imul_k"])
    edi_w = [r for r in rows if "[edi]" in r[3]]
    chk(len(edi_w) == 4, "S2 e0 [edi] 累加写 4 站")
    sp_w = [r for r in rows if r[2] == "mov" and r[3] == "dword ptr [ebp + 8], eax"]
    sp_r = [r for r in rows if r[2] == "mov" and r[3] == "eax, dword ptr [ebp + 8]"]
    chk(len(sp_w) == 1 and len(sp_r) == 1, "S2 e0 [ebp+8] 复用 spill 写/读各恰 1")
    esic = [r for r in rows if r[2] == "imul" and r[3].startswith("esi,")]
    chk(len(esic) == 1, "S2 e0 esi 中途改写为累加器 1 站")
    chk(rows[-1][2] == "ret" and rows[-1][3] == "4", "S2 e0 ret 4")
    chk(E0["head8"] == "558bec53568bf157" and E0["tail6"] == "5e5b5dc20400",
        "S2 e0 head/tail")
    # a0 机械解断言
    chk(f2["seq"][0][2] == "lea" and "0x9c" in f2["seq"][0][3], "S2 a0 i0 lea 0x9c")
    chk(f2["seq"][1][2] == "ret", "S2 a0 i1 ret")
    chk(A0["masked_sha256"] == A0["sha256"], "S2 a0 masked==sha")
    emit("[S2b] 机械解＝**d0（11B/3 ret_cc5）**＝i0 mov eax,[0x6fbe40a4]（a1 moffs 绝对址"
         "形·.data raw 映射尾零填充区槽＝文件映像无 raw 字节·运行期填充·**e0278 L1286 拥有"
         "者槽既档 join**）"
         "→i1 add eax,0x9c→i2 ret（无参无栈清·eax 返形）＝**全局槽基+0x9c 域址返形**＝"
         "**a0（7B/2 ret_cc9）**＝i0 lea eax,[ecx+0x9c]→i1 ret＝**ecx（this）基+0x9c 域址"
         "返形**＝与 d0 构成 **+0x9c 同偏移两形族**（全局槽基 vs this 基·机读形差如实）＝"
         "**e0（182B/63 ret_cc10）**＝经典 ebp 帧（push ebp/mov ebp,esp/push ebx/esi/edi·"
         "thiscall ecx=this→esi·arg1 edi=[ebp+8]＝累加指针·ret 4 清单栈参）＝**直线体零 "
         "jcc/零 jmp/零 call**（63 条无条件全执行·对照 0x6f1a7790 体 sentinel 门形机读形"
         "差如实）＝i7 mov ebx,[esi+0x14]／i39 mov eax,[esi+0x18]（**读 FINAL7790 体双域 "
         "{+0x14,+0x18} 同槽位**＝同域读写对机读·域语义 UNPROVEN）＝逐字节 f(b)=(b*0x7a2d)"
         "^b 四字节×2 域 big-endian 序（byte3→byte2→byte1→byte0）累加进 *[edi]（8 imul 全 "
         "0x7a2d＝**E-0219 校验折叠常量既档 join**（校验值＝子码＋Σ_{b∈acc 四字节}"
         "(b*0x7a2d)^b 同折叠式）＋**E-0253 0x6f3131a0 逐字节 byte×0x7a2d^byte 零 call 累"
         "加形同族 join**＋E-0247 变体串哈希段同常数族＝**e0 为该折叠族新实例**（源域 "
         "{+0x14,+0x18} 双 dword·累加器 arg1 承载·无子码项常量＝与 E-0219 形机读差异如实）"
         "）＝i41 mov [ebp+8],eax（arg 槽复用作 +0x18 值 spill·i49 "
         "重读）＝i45 imul esi,…（**this 中途改写为累加器**＝i39 后 this 死·活性机读）＝"
         "尾 pop edi/esi/ebx/ebp+ret 4＝域词不猜（校验/指纹用途倾向承族既档·域语义 UNPROVEN）")
    emit("[S2c] masked sha PIN＝d0 " + D0["masked_sha256"] + "／e0 " +
         E0["masked_sha256"] + "／a0 " + A0["masked_sha256"])

    # ---- S3 census 三通道＋jcc/rel 第二通道 ----
    for tag, addr in (("d0", B_D0), ("e0", B_E0), ("a0", B_A0)):
        e8, e9, dw = R96.callers_of(addr)
        j2 = P114.jcc_rel_inbound(addr)
        chk(sorted("%08x" % x for x in e8) == sorted(CEN[tag]["e8"]),
            "S3 %s e8 census" % tag)
        chk(sorted("%08x" % x for x in e9) == sorted(CEN[tag]["e9"]),
            "S3 %s e9 census" % tag)
        chk(sorted([nm, "%08x" % va] for nm, va in dw) == sorted(CEN[tag]["dw"]),
            "S3 %s dw census" % tag)
        chk(len(j2) == 0, "S3 %s jcc/rel second channel zero" % tag)
    emit("[S3] census 三通道＝**d0 E8=1 {0x6f03a594}／E9=0／dw=0**＝**e0 E8=7 "
         "{0x6f0f938c/0x6f0fe98c/0x6f0ffbe2/0x6f10027c/0x6f10a0c2/0x6f112c72/"
         "0x6f116882}／E9=0／dw=9 全 .rdata**＝**a0 E8=0/E9=0/dw=0＝静态孤儿**（对照 "
         "NOTIFBAND11 轮 122 静态孤儿七体同谱·ff0 4B lea+ret 形同族）＝三体 jcc/rel 第二"
         "通道恰 0＝**双通道负证成立**＝a0 四通道全零（运行期通道他机承原样）")

    # ---- S4 E8 站窗＋宿主 extent 级 ----
    for row in STATIONS:
        a = int(row["site"], 16)
        n = len(bytes.fromhex(row["bytes"]))
        chk(rb(a, n).hex() == row["bytes"], "S4 station %s bytes" % row["site"])
        chk(rb(a - 8, 8).hex() == row["before"] and rb(a + n, 8).hex() == row["after"],
            "S4 station %s window" % row["site"])
        hs = row["host"]
        g = R96.body_facts(int(hs["start"], 16))
        chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - g["start"],
             len(g["seq"]), g["kind"], g["pre_cc"]) ==
            (hs["start"], hs["iend"], hs["size"], hs["count"], hs["kind"], hs["pre_cc"]),
            "S4 station %s host extent live" % row["site"])
        chk(g["sha256"] == hs["sha256"], "S4 station %s host sha" % row["site"])
        chk(int(hs["start"], 16) <= a < int(hs["iend"], 16),
            "S4 station %s within host" % row["site"])
        pa, ph, pm, po = row["prev_insn"]
        hit = [r for r in g["seq"] if ("%08x" % r[0]) == pa and r[1] == ph and
               r[2] == pm and r[3] == po]
        chk(len(hit) == 1, "S4 station %s prev row live" % row["site"])
    emit("[S4] E8 站窗 8 站＝**d0 站 0x6f03a594∈0x6f03a590(62B/23 ret_cc2) off 4 "
         "prev{mov esi,ecx}＝CPresenceTagged@NTempest vt slot1 表值体（S5 双向互证）**＝"
         "e0 七站宿主候选 extent 级 {0x6f0f938c∈0x6f0f9380(446B/145 ret_cc2)／"
         "0x6f0fe98c∈0x6f0fe980(698B/223 ret_cc6)／0x6f0ffbe2∈0x6f0ffbd0(1692B/530 "
         "ret_cc4)／0x6f10027c∈0x6f100270(362B/119 ret_cc6)／0x6f10a0c2∈0x6f10a0b0"
         "(652B/209 ret_cc4)／0x6f112c72∈0x6f112c60(1457B/452 ret_cc15)／0x6f116882∈"
         "0x6f116870(749B/232 ret_cc3)}＝站 off 两形 {off 12＝12B 序言后首语句即 call"
         "（0x6f0f9380/0x6f0fe980/0x6f100270 三站·before 窗同 8B 尾 56578b7d088bf157）"
         "／off 18＝局部 spill 一条后 call（四站·prev {mov [ebp-0xc],edi}／{mov "
         "[ebp-8],esi}／{mov [ebp-0x10],esi}／{mov [ebp-8],edi}）}＝prev_insn 族谱 "
         "{push edi 前置×5（arg1 累加指针转发形＝edi=[ebp+8] 后 push edi 即 call）＋"
         "mov esi,ecx 前置×1＋局部 spill 前置×3}＝**宿主归容候选非定谳如实登记（归容语"
         "义域窗沿留·0x6f0f9/0x6f0fe/0x6f0ff/0x6f100/0x6f10a/0x6f112/0x6f116 通知域带"
         "）**")
    emit("[S4b] 站窗机读＝" + "／".join(
        "%s before{%s} after{%s}" % (r["site"], r["before"], r["after"])
        for r in STATIONS))

    # ---- S5 dw 9 槽 COL/TD 归容 walk＋CPresenceTagged slot15 join ----
    for row in DW9:
        slot = int(row["site"], 16)
        chk(struct.unpack("<I", rb(slot, 4))[0] == B_E0, "S5 %s value==e0" % row["site"])
        nb = [["%08x" % (slot + 4 * k),
               "%08x" % struct.unpack("<I", rb(slot + 4 * k, 4))[0]]
              for k in range(-5, 6)]
        chk(nb == row["neighbors"], "S5 %s neighbors ±5 readback" % row["site"])
        w = col_walk(slot)
        chk(w.get("back_slots") == row["col"]["back_slots"] and
            w.get("col") == row["col"]["col"] and w.get("td") == row["col"]["td"] and
            w.get("td_name") == row["col"]["td_name"],
            "S5 %s col walk live" % row["site"])
        chk(row["col"]["back_slots"] == 16, "S5 %s back==16 uniform" % row["site"])
    site = int(CPT["slot15_site"], 16)
    lo = int(CPT["lo"], 16)
    chk(struct.unpack("<I", rb(site, 4))[0] == B_E0, "S5 CPT slot15 value==e0")
    chk(site - lo == CPT["slot15_off"] == 0x3C, "S5 CPT slot15 +0x3c")
    chk(struct.unpack("<I", rb(int(CPT["slot1_site"], 16), 4))[0] == int(CPT["slot1"], 16)
        == int(STATIONS[0]["host"]["start"], 16), "S5 CPT slot1==d0 站宿主 start 恒等")
    col0 = struct.unpack("<I", rb(lo - 4, 4))[0]
    chk("%08x" % col0 == CPT["col"] == "6fa6c454", "S5 CPT COL==P121 既档 live join")
    sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(col0, 20))
    td_name = rb(ptd + 8, 120).split(b"\x00")[0].decode("ascii", "replace")
    chk(sig == 0 and coff == 0 and td_name == CPT["td_name"]
        == ".?AVCPresenceTagged@NTempest@@", "S5 CPT TD name live")
    my = set(r["site"] for r in DW9)
    chk(my.issuperset(set(E0231_SITES)), "S5 e0231 五 dword 既档 join 5/5")
    chk(my.issuperset(set(E0250E_SITES)), "S5 e0250e 三站既档 join 3/3")
    emit("[S5] dw 9 槽归容 walk＝**slot15(+0x3c) 平行谱族九表**（回扫首有效 COL 全 "
         "back=16＝槽几何一致·前例 slot3/4 成对谱族四例＋slot16 平行谱族六表〔轮 122〕"
         "同族新谱）＝{0x6f952798 CPresenceTagged@NTempest（**COL 0x6fa6c454＝FINAL7790"
         " S4 既档 COL live join＝与 slot4=0x6f1a7790 同表**·slot1(+4)=0x6f03a590＝d0 "
         "唯一站宿主 start 恒等＝**slot1 体首语句 call d0／slot4 0x6f1a7790／slot15 e0 "
         "同表三方法机读谱**）/0x6f95ffe8 CLrPathingSys@NIpse/0x6f9600d8 CBaseMap<"
         "CPmCell@NIpse>@NIpse/0x6f960140 CProximityMap@NIpse/0x6f960220 CPrBehavior@"
         "NIpse/0x6f96028c CBaseMap<CPaCell@NIpse>@NIpse/0x6f9602d4 CAcceleratorMap@"
         "NIpse/0x6f96033c CLrPathingAcc@NIpse/0x6f960ad4 CBhPoBehavior@NIpse}＝**e0231"
         " 五 dword 既档 join**（CDynTable@K vft 0x6f9600fc＋CDynTable@PAVCPoPosCl "
         "0x6f95ffa4＋CDynTable@VCPmCell 0x6f960094＋CDynTable@VCPaCell 0x6f960248＋"
         "CDynTable@VCPaWarp 0x6f9602f8 各 +0x44 落位 dword 5/5∈本窗 census；CMemBlockT"
         "@K vft 0x6f9600f4 s19(+4c)→0x6f960140 同 dword 第二锚）＝**e0250e 三站既档 "
         "join**（+0x03c 0x6f960220/0x6f96033c/0x6f960ad4 与本窗 back16→+0x3c 几何互证）"
         "＝两锚法并立（本窗回扫首有效 COL 名 vs e0231 vft 基锚 CDynTable/CMemBlockT 名）"
         "＝表域归属如实登记·槽语义域窗沿留（本窗只钉槽位/槽值/几何机读）")
    emit("[S5b] 九槽 ±5 读回＝" + " ".join(
        "%s{%s}" % (r["site"], " ".join("%s→%s" % tuple(t) for t in r["neighbors"][:3]))
        for r in DW9[:3]) + "…（全量在探针 PIN）")

    # ---- S6 全局槽机读＋+0x9c 族 ----
    nm, sva, vs, rs = sec_of(0x6FBE40A4)
    chk(nm == ".data" and 0x6FBE40A4 - sva >= rs, "S6 gslot .data raw 尾外")
    chk(len(rb(0x6FBE40A4, 4)) < 4 and len(rb(0x6FBE40A8, 4)) < 4,
        "S6 两槽文件映像无 raw 字节")
    chk(0x6FBE40A8 - 0x6FBE40A4 == 4, "S6 与 FINAL7790 槽 -4 邻接")
    emit("[S6] 全局槽机读＝**0x6fbe40a4∈.data（基 0x6fb59000 rsize " + str(GS["rsize"]) +
         "）＝raw 映射尾零填充区（文件映像无 raw 字节＝运行期填充槽机读事实·**e0278 L1286"
         " 拥有者槽既档 join**＝姊妹窗 E2B0SEQ 轮 123 前沿既档引用同源·非新登记）＝与 "
         "FINAL7790 槽 0x6fbe40a8 -4 邻接＝同尾区双槽族（姊妹双槽承轮 123 机读）**＝"
         "+0x9c 同偏移两形族承 S2b＝域词（槽对象/域 +0x9c 语义）UNPROVEN＝池/句柄域窗沿留")

    emit("[沿留] ①域 {+0x14,+0x18} 语义与校验用途、0x7a2d 折叠族本实例域词＝注册/句柄域"
         "窗沿留（本窗只钉机读形）②d0/a0 的 +0x9c 域语义与全局槽对象＝域窗沿留③e0 七站"
         "宿主归容语义（0x6f0f9/6f0fe/6f0ff/6f100/6f10a/6f112/6f116 带体逐句）＝域窗另刀"
         "④dw 九表 slot15 槽语义与两锚法归属裁决＝域窗沿留⑤a0 静态孤儿运行期通道＝他机"
         "承原样"
         "⑥轮 121 沿留①④⑤⑥⑦承原样（②已由姊妹窗 AUDIO-E2B0SEQ-EV 承接·本窗零触碰）＝"
         "**轮 121 沿留移交③「0x6f1a77c1 后邻带 3 体 own-body 逐句」就此闭合（3 体 extent"
         " join＋68 条 SEQ＋census 三通道＋站窗 8 站＋dw 9 槽 slot15 谱族＋CPresenceTagged"
         " 同表三方法互证落档不落码）**＝调度检索锚：本刀按提交哈希或台账轮 124 节「后邻"
         "带 3 体 own-body 就此闭合」句核落库")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv or "--check" in sys.argv:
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
        if "--write" in sys.argv:
            mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
            with open(path, "w", encoding="utf-8", newline=NL) as fh:
                fh.write(out)
            sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
            if FAILS:
                sys.exit(1)
        else:
            sys.stderr.write("[probe] check %s sha256 %s\n"
                             % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
            if h_new != h_old or FAILS:
                sys.exit(1)
    else:
        run()
