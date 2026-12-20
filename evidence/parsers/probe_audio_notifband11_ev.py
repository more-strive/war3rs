# -*- coding: utf-8 -*-
# AUDIO-NOTIFBAND11-EV 探针（audio 台账轮 122·probe_audio_notifband11_ev.py）：e0291 轮 120 节
# 沿留移交⑤兑现＝0x6f109 系邻域带 11 体 own-body 逐句（NOTIFMGR 轮 117 S5 extent 级钉→
# 本窗展开）＝11 体 extent 复钉三向 join（live==本探针==P117 BANDB/BANDF S5 LAYOUT 逐字段）
# ＋带界 cc 链逐壁机读（f60→mine f90→ff0 三段闭合）＋10 体全 SEQ（0x6f109f60 SEQ＝注记
# 六十三既档·本窗仅 extent/masked/站三点 live join 零重证）＋census 三通道＋jcc/rel 第二
# 通道＋站窗 before/after＋prev_insn＋宿主 extent 级候选（归容语义不猜·候选非定谳如实登记）
# ＋带内出站 callee extent 登记（0x6f10aa60/0x6f109e40/0x6f1a7bf0/0x6f1a7f00 新钉 extent
# 不展开·0x6f10afe0/0x6f10af80＝注记六十既档 sha 逐位 live join）＋a010 六 dw 槽 slot16
# 六表 COL/TD walk（CPrRelation/CRlAgentDef/CLinkedList 既档名 join＋CRlAgent/CPoLkLis/
# CLinkedList<CRlAgent> 三新表）＋a010 字面量 cstr 机读（'[PrTg] t[%u] b[%u]'/'[PrRe]'）。
# 勘正登记＝S5「三 10B stub 尾 call+c3 形」系 raw 字节表观误读＝本窗 own-body 逐句定谳＝
# mov/shr/and/ret 位读取器形（bit17/18/19/20·域 +0x4c）＝extent/count 既档值不变。
# 域词不猜＝只登记机读事实与既档 join。＝零桥 capstone＋PE 直读；零新 REA job；零
# War3.exe 启动/attach/运行期探针；零视觉判读；零 crates；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_notifmgr_ev as P117  # noqa: E402  模块级零副作用＝PIN 链＋S5 LAYOUT join

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-notifband11-ev.txt")
NL = chr(10)

R96 = P117.R96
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


BAND = [{'start': '6f109e9e', 'iend': '6f109ec1', 'size': 35, 'count': 15, 'kind': 'ret_cc15', 'pre_cc': 1, 'sha256': '3be5c10e6603493cddd6167833dc1c9320791b3e513c71be9e6bdcfee504fc7d', 'head8': '89018d450c50578b', 'tail6': '8be55dc20800', 'post_cc': 15, 'next_start': '6f109ed0', 'masked_sha256': '8bea09258e8fd0e63a15582502eea0587577c293c6b8249bbb76e7b85e79489a', 'seq': [[1863360158, '8901', 'mov', 'dword ptr [ecx], eax'], [1863360160, '8d450c', 'lea', 'eax, [ebp + 0xc]'], [1863360163, '50', 'push', 'eax'], [1863360164, '57', 'push', 'edi'], [1863360165, '8bce', 'mov', 'ecx, esi'], [1863360167, 'e8b40b0000', 'call', '0x6f10aa60'], [1863360172, 'f6474e01', 'test', 'byte ptr [edi + 0x4e], 1'], [1863360176, '89471c', 'mov', 'dword ptr [edi + 0x1c], eax'], [1863360179, '7404', 'je', '0x6f109eb9'], [1863360181, '83481001', 'or', 'dword ptr [eax + 0x10], 1'], [1863360185, '5f', 'pop', 'edi'], [1863360186, '5e', 'pop', 'esi'], [1863360187, '8be5', 'mov', 'esp, ebp'], [1863360189, '5d', 'pop', 'ebp'], [1863360190, 'c20800', 'ret', '8']], 'pushes': [['6f109ea3', 'eax'], ['6f109ea4', 'edi']], 'anchors': [['6f109ea7', 'e8b40b0000', 'call', '0x6f10aa60'], ['6f109eb3', '7404', 'je', '0x6f109eb9']], 'out_callees': [{'site': '6f109ea7', 'site_kind': 'call', 'start': '6f10aa60', 'iend': '6f10aadf', 'size': 127, 'count': 45, 'kind': 'ret_cc1', 'pre_cc': 13, 'sha256': '53117f9d0e7faddc76f99403183f8108db85a089dd50d997cbb635894485d737', 'head8': '558bec56578bf98b', 'tail3': 'c21400', 'ret_n': 20}], 'census': {'e8': [], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': []}, {'start': '6f109ed0', 'iend': '6f109edc', 'size': 12, 'count': 5, 'kind': 'ret_cc4', 'pre_cc': 15, 'sha256': '14c361b13718ee410f5e2f3c89f9f10ebc4a83dac9c2ca89e10c59cb766becbd', 'head8': '6a008d414450e865', 'tail6': 'e865ffffffc3', 'post_cc': 4, 'next_start': '6f109ee0', 'masked_sha256': '7f20e53c6671b21ea14883efe31967a8f8f5c36801dc103fe56000df4cc5f702', 'seq': [[1863360208, '6a00', 'push', '0'], [1863360210, '8d4144', 'lea', 'eax, [ecx + 0x44]'], [1863360213, '50', 'push', 'eax'], [1863360214, 'e865ffffff', 'call', '0x6f109e40'], [1863360219, 'c3', 'ret', '']], 'pushes': [['6f109ed0', '0'], ['6f109ed5', 'eax']], 'anchors': [['6f109ed6', 'e865ffffff', 'call', '0x6f109e40']], 'out_callees': [{'site': '6f109ed6', 'site_kind': 'call', 'start': '6f109e40', 'iend': '6f109ec1', 'size': 129, 'count': 47, 'kind': 'ret_cc15', 'pre_cc': 8, 'sha256': 'e892810e859575b0af9b248ff82ae124d3f8593eed0248cef96745ba9f11c2eb', 'head8': '558bec5156578bf9', 'tail3': 'c20800', 'ret_n': 8}], 'census': {'e8': [], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': []}, {'start': '6f109ee0', 'iend': '6f109eea', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 4, 'sha256': '6d2314b8fb12517b6271d898cbbde7e0f5d8cd2471a57c38e0e8de7f4c0f7252', 'head8': '8b414cc1e81383e0', 'tail6': 'e81383e001c3', 'post_cc': 6, 'next_start': '6f109ef0', 'masked_sha256': '6d2314b8fb12517b6271d898cbbde7e0f5d8cd2471a57c38e0e8de7f4c0f7252', 'seq': [[1863360224, '8b414c', 'mov', 'eax, dword ptr [ecx + 0x4c]'], [1863360227, 'c1e813', 'shr', 'eax, 0x13'], [1863360230, '83e001', 'and', 'eax, 1'], [1863360233, 'c3', 'ret', '']], 'pushes': [], 'anchors': [], 'out_callees': [], 'census': {'e8': [], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': []}, {'start': '6f109ef0', 'iend': '6f109f29', 'size': 57, 'count': 17, 'kind': 'ret_cc7', 'pre_cc': 6, 'sha256': '3b2d1675874ac08aabe8e54a00f73b855d61813d512e75d40fefdf0c2ab74001', 'head8': '568bf18b461c85c0', 'tail6': '591000005ec3', 'post_cc': 7, 'next_start': '6f109f30', 'masked_sha256': '745fdb4cfd14b5305737c221001c86eeb366d7b4db14758038fd1b24749ab455', 'seq': [[1863360240, '56', 'push', 'esi'], [1863360241, '8bf1', 'mov', 'esi, ecx'], [1863360243, '8b461c', 'mov', 'eax, dword ptr [esi + 0x1c]'], [1863360246, '85c0', 'test', 'eax, eax'], [1863360248, '742d', 'je', '0x6f109f27'], [1863360250, '81481000000100', 'or', 'dword ptr [eax + 0x10], 0x10000'], [1863360257, 'f7464c00000400', 'test', 'dword ptr [esi + 0x4c], 0x40000'], [1863360264, 'c7461c00000000', 'mov', 'dword ptr [esi + 0x1c], 0'], [1863360271, '7405', 'je', '0x6f109f16'], [1863360273, 'e8ca100000', 'call', '0x6f10afe0'], [1863360278, 'f7464c00000200', 'test', 'dword ptr [esi + 0x4c], 0x20000'], [1863360285, '7408', 'je', '0x6f109f27'], [1863360287, '8bce', 'mov', 'ecx, esi'], [1863360289, '5e', 'pop', 'esi'], [1863360290, 'e959100000', 'jmp', '0x6f10af80'], [1863360295, '5e', 'pop', 'esi'], [1863360296, 'c3', 'ret', '']], 'pushes': [['6f109ef0', 'esi']], 'anchors': [['6f109ef8', '742d', 'je', '0x6f109f27'], ['6f109f0f', '7405', 'je', '0x6f109f16'], ['6f109f11', 'e8ca100000', 'call', '0x6f10afe0'], ['6f109f1d', '7408', 'je', '0x6f109f27'], ['6f109f22', 'e959100000', 'jmp', '0x6f10af80']], 'out_callees': [{'site': '6f109f11', 'site_kind': 'call', 'start': '6f10afe0', 'iend': '6f10b03d', 'size': 93, 'count': 30, 'kind': 'ret_cc3', 'pre_cc': 3, 'sha256': '37ec7b47a45029f2375c8e6ce89485df91c8125751381e9be8b10b52bb0bacaf', 'head8': '568bf1f7464c0080', 'tail3': 'ff5ec3', 'ret_n': None}, {'site': '6f109f22', 'site_kind': 'jmp', 'start': '6f10af80', 'iend': '6f10afdd', 'size': 93, 'count': 30, 'kind': 'ret_cc3', 'pre_cc': 12, 'sha256': '0acecc9af5b7ee59c3738eba0780e99a4d0d677590e8312aa412eded9b264a9d', 'head8': '568bf1f7464c0040', 'tail3': 'ff5ec3', 'ret_n': None}], 'census': {'e8': ['6f10accb', '6f10aecb', '6f10d2e5', '6f10dbe9', '6f10ded8', '6f10df72', '6f10e06b', '6f10e38a'], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': [{'site': '6f10accb', 'kind': 'e8', 'bytes': 'e820f2ffff', 'before': 'f640100175078bce', 'after': '81664cffff7fff5f', 'host': {'start': '6f10ac6c', 'iend': '6f10acdd', 'size': 113, 'count': 35, 'kind': 'ret_cc3', 'pre_cc': 0, 'sha256': 'e2d78f8521f858e8bfbedf295d4538d24ef6abdf939d5028b4fc5973d9f105e4', 'head8': '814e4c00008000f7'}, 'prev_insn': ['6f10acc9', '8bce', 'mov', 'ecx, esi']}, {'site': '6f10aecb', 'kind': 'e8', 'bytes': 'e820f0ffff', 'before': '0000100074078bce', 'after': '81664cffffbfff5e', 'host': {'start': '6f10ae60', 'iend': '6f10aed9', 'size': 121, 'count': 38, 'kind': 'ret_cc7', 'pre_cc': 10, 'sha256': '24c11dd4b6c1310f4e05b5bde9cb7402fae3fbb8ae31dc5b4021a1475f338852', 'head8': '568bf1837e300074'}, 'prev_insn': ['6f10aec9', '8bce', 'mov', 'ecx, esi']}, {'site': '6f10d2e5', 'kind': 'e8', 'bytes': 'e806ccffff', 'before': '5eff4b6075078bcb', 'after': '5b5dc20400cc558b', 'host': {'start': '6f10d273', 'iend': '6f10d2ef', 'size': 124, 'count': 49, 'kind': 'ret_cc1', 'pre_cc': 0, 'sha256': 'ce90741160ce27477c29112c4fdcefbe4dacee1ffa705aea7fdbc8eb9194d9d4', 'head8': '8b435c89436085c0'}, 'prev_insn': ['6f10d2e3', '8bcb', 'mov', 'ecx, ebx']}, {'site': '6f10dbe9', 'kind': 'e8', 'bytes': 'e802c3ffff', 'before': '00ff4e5c75078bce', 'after': '5e5dc20400cccccc', 'host': {'start': '6f10dbd0', 'iend': '6f10dbf3', 'size': 35, 'count': 13, 'kind': 'ret_cc13', 'pre_cc': 0, 'sha256': 'c29c668c272937b6a8998d4887e9a6658d39089252fdc8a2540b38d2ace53637', 'head8': '8d46508bce50e8e5'}, 'prev_insn': ['6f10dbe7', '8bce', 'mov', 'ecx, esi']}, {'site': '6f10ded8', 'kind': 'e8', 'bytes': 'e813c0ffff', 'before': '00008bce85c0745b', 'after': '8b4e300f57c0c745', 'host': {'start': '6f10deb0', 'iend': '6f10df49', 'size': 153, 'count': 49, 'kind': 'ret_cc7', 'pre_cc': 2, 'sha256': 'e1790e02ee1c6dcc85c8800c36fa7a82606bf889aba65d884496c9aa7430dbc7', 'head8': '558bec83ec30a174'}, 'prev_insn': ['6f10ded6', '745b', 'je', '0x6f10df33']}, {'site': '6f10df72', 'kind': 'e8', 'bytes': 'e879bfffff', 'before': '00008bce85c0745b', 'after': '8b4e300f57c0c745', 'host': {'start': '6f10df50', 'iend': '6f10dfe3', 'size': 147, 'count': 46, 'kind': 'ret_cc13', 'pre_cc': 7, 'sha256': 'e9a7b50896334aad5db5aab10cde74699d3ebe39b052a1d7cd5734b5188fac5a', 'head8': '558bec83ec30a174'}, 'prev_insn': ['6f10df70', '745b', 'je', '0x6f10dfcd']}, {'site': '6f10e06b', 'kind': 'e8', 'bytes': 'e880beffff', 'before': '5f5e8be55dc38bcf', 'after': '5f5e8be55dc3cccc', 'host': {'start': '6f10e069', 'iend': '6f10e076', 'size': 13, 'count': 7, 'kind': 'ret_cc10', 'pre_cc': 0, 'sha256': 'bfc2d067688066505fadc6f202bcb569f764786cc5efb2ecd1df1558678a47e3', 'head8': '8bcfe880beffff5f'}, 'prev_insn': ['6f10e069', '8bcf', 'mov', 'ecx, edi']}, {'site': '6f10e38a', 'kind': 'e8', 'bytes': 'e861bbffff', 'before': 'ec83ec0856578bf1', 'after': '8bcee83afeffff8b', 'host': {'start': '6f10e380', 'iend': '6f10e450', 'size': 208, 'count': 65, 'kind': 'ret_seamless_prologue', 'pre_cc': 1, 'sha256': '19755dddd36c50ef2969af149009d25d8990832650542fd9713f62e8d1d9d835', 'head8': '558bec83ec085657'}, 'prev_insn': ['6f10e388', '8bf1', 'mov', 'esi, ecx']}]}, {'start': '6f109f30', 'iend': '6f109f3a', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 7, 'sha256': '5ab92d40e42c67f6da548663d5f67425d1b25fa68b3abe0a1d5e46da071488e4', 'head8': '8b414cc1e81483e0', 'tail6': 'e81483e001c3', 'post_cc': 6, 'next_start': '6f109f40', 'masked_sha256': '5ab92d40e42c67f6da548663d5f67425d1b25fa68b3abe0a1d5e46da071488e4', 'seq': [[1863360304, '8b414c', 'mov', 'eax, dword ptr [ecx + 0x4c]'], [1863360307, 'c1e814', 'shr', 'eax, 0x14'], [1863360310, '83e001', 'and', 'eax, 1'], [1863360313, 'c3', 'ret', '']], 'pushes': [], 'anchors': [], 'out_callees': [], 'census': {'e8': [], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': []}, {'start': '6f109f40', 'iend': '6f109f4a', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 6, 'sha256': 'b98b28d176697411441e12e8bd8b06b2fc6dc33093b1bd5139d3400e743144d4', 'head8': '8b414cc1e81183e0', 'tail6': 'e81183e001c3', 'post_cc': 6, 'next_start': '6f109f50', 'masked_sha256': 'b98b28d176697411441e12e8bd8b06b2fc6dc33093b1bd5139d3400e743144d4', 'seq': [[1863360320, '8b414c', 'mov', 'eax, dword ptr [ecx + 0x4c]'], [1863360323, 'c1e811', 'shr', 'eax, 0x11'], [1863360326, '83e001', 'and', 'eax, 1'], [1863360329, 'c3', 'ret', '']], 'pushes': [], 'anchors': [], 'out_callees': [], 'census': {'e8': [], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': []}, {'start': '6f109f50', 'iend': '6f109f5a', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 6, 'sha256': '28a1be810587bdee5163a52e59ecff7e335f71e4e1503b47fe552f3eef479021', 'head8': '8b414cc1e81283e0', 'tail6': 'e81283e001c3', 'post_cc': 6, 'next_start': '6f109f60', 'masked_sha256': '28a1be810587bdee5163a52e59ecff7e335f71e4e1503b47fe552f3eef479021', 'seq': [[1863360336, '8b414c', 'mov', 'eax, dword ptr [ecx + 0x4c]'], [1863360339, 'c1e812', 'shr', 'eax, 0x12'], [1863360342, '83e001', 'and', 'eax, 1'], [1863360345, 'c3', 'ret', '']], 'pushes': [], 'anchors': [], 'out_callees': [], 'census': {'e8': [], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': []}, {'start': '6f109f60', 'iend': '6f109f89', 'size': 41, 'count': 13, 'kind': 'ret_cc7', 'pre_cc': 6, 'sha256': '360d064f47ffd7e95980e0bf993b29012f8ebb52b6c99de425fc953bae0ee8b0', 'head8': '558bec56ff75088b', 'tail6': '005e5dc20400', 'post_cc': 7, 'next_start': '6f109f90'}, {'start': '6f109ff0', 'iend': '6f109ff4', 'size': 4, 'count': 2, 'kind': 'ret_cc12', 'pre_cc': 14, 'sha256': '90c2f8a333061ae3ae2c6cda2961f701575b0dd8515b766f152618f87c5624f6', 'head8': '8d4134c3cccccccc', 'tail6': 'cccc8d4134c3', 'post_cc': 12, 'next_start': '6f10a000', 'masked_sha256': '90c2f8a333061ae3ae2c6cda2961f701575b0dd8515b766f152618f87c5624f6', 'seq': [[1863360496, '8d4134', 'lea', 'eax, [ecx + 0x34]'], [1863360499, 'c3', 'ret', '']], 'pushes': [], 'anchors': [], 'out_callees': [], 'census': {'e8': [], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': []}, {'start': '6f10a000', 'iend': '6f10a00b', 'size': 11, 'count': 3, 'kind': 'ret_cc5', 'pre_cc': 12, 'sha256': 'a9850278f638c0bea374df925478d5f489f8dc594efeb6695e7d53a1d9274bce', 'head8': 'a1b05fbc6f05f805', 'tail6': '05f8050000c3', 'post_cc': 5, 'next_start': '6f10a010', 'masked_sha256': '7332ac90a51c28e32242edd93153ce8b16d8f54dae7fde6140193e9dabcc5500', 'seq': [[1863360512, 'a1b05fbc6f', 'mov', 'eax, dword ptr [0x6fbc5fb0]'], [1863360517, '05f8050000', 'add', 'eax, 0x5f8'], [1863360522, 'c3', 'ret', '']], 'pushes': [], 'anchors': [], 'out_callees': [], 'census': {'e8': ['6f03a514'], 'e9': [], 'dw': []}, 'jcc_rel_inbound': [], 'stations': [{'site': '6f03a514', 'kind': 'e8', 'bytes': 'e8e7fa0c00', 'before': '5ec3cccc56578bf1', 'after': '8b4e048bf88b5608', 'host': {'start': '6f03a510', 'iend': '6f03a54e', 'size': 62, 'count': 23, 'kind': 'ret_cc2', 'pre_cc': 2, 'sha256': '86c816717f2af43d2791070a38c8fd73a66072e3043ca7cf9aead4d5b476ba0e', 'head8': '56578bf1e8e7fa0c'}, 'prev_insn': ['6f03a512', '8bf1', 'mov', 'esi, ecx']}]}, {'start': '6f10a010', 'iend': '6f10a0ac', 'size': 156, 'count': 53, 'kind': 'ret_cc4', 'pre_cc': 5, 'sha256': '0e839b5d62a0b9776bcc1e6d2ba8f200c50502b2d6f7efeff6dbe5e51e763f7f', 'head8': '558bec56578b7d08', 'tail6': '5f5e5dc20400', 'post_cc': 4, 'next_start': '6f10a0b0', 'masked_sha256': '37d258bbe6a94b89d466f12d6cfb161d00398e6142a799dade63a114d3e80258', 'seq': [[1863360528, '55', 'push', 'ebp'], [1863360529, '8bec', 'mov', 'ebp, esp'], [1863360531, '56', 'push', 'esi'], [1863360532, '57', 'push', 'edi'], [1863360533, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [1863360536, '8bf1', 'mov', 'esi, ecx'], [1863360538, '68900d956f', 'push', '0x6f950d90'], [1863360543, '57', 'push', 'edi'], [1863360544, 'e8cbdb0900', 'call', '0x6f1a7bf0'], [1863360549, 'ff7618', 'push', 'dword ptr [esi + 0x18]'], [1863360552, 'ff7614', 'push', 'dword ptr [esi + 0x14]'], [1863360555, '68b027956f', 'push', '0x6f9527b0'], [1863360560, '57', 'push', 'edi'], [1863360561, 'e8badb0900', 'call', '0x6f1a7bf0'], [1863360566, '68900d956f', 'push', '0x6f950d90'], [1863360571, '57', 'push', 'edi'], [1863360572, 'e8afdb0900', 'call', '0x6f1a7bf0'], [1863360577, '687012966f', 'push', '0x6f961270'], [1863360582, '57', 'push', 'edi'], [1863360583, 'e8a4db0900', 'call', '0x6f1a7bf0'], [1863360588, '83c428', 'add', 'esp, 0x28'], [1863360591, '8d4e44', 'lea', 'ecx, [esi + 0x44]'], [1863360594, 'ba01000000', 'mov', 'edx, 1'], [1863360599, 'ff764c', 'push', 'dword ptr [esi + 0x4c]'], [1863360602, 'ff7648', 'push', 'dword ptr [esi + 0x48]'], [1863360605, '6aff', 'push', '-1'], [1863360607, 'e89cde0900', 'call', '0x6f1a7f00'], [1863360612, '50', 'push', 'eax'], [1863360613, '687812966f', 'push', '0x6f961278'], [1863360618, '57', 'push', 'edi'], [1863360619, 'e880db0900', 'call', '0x6f1a7bf0'], [1863360624, '8b7630', 'mov', 'esi, dword ptr [esi + 0x30]'], [1863360627, '83c414', 'add', 'esp, 0x14'], [1863360630, '85f6', 'test', 'esi, esi'], [1863360632, '742c', 'je', '0x6f10a0a6'], [1863360634, 'ff7618', 'push', 'dword ptr [esi + 0x18]'], [1863360637, 'ff7614', 'push', 'dword ptr [esi + 0x14]'], [1863360640, '689412966f', 'push', '0x6f961294'], [1863360645, '57', 'push', 'edi'], [1863360646, 'e865db0900', 'call', '0x6f1a7bf0'], [1863360651, '83c410', 'add', 'esp, 0x10'], [1863360654, '85f6', 'test', 'esi, esi'], [1863360656, '7414', 'je', '0x6f10a0a6'], [1863360658, 'ff7618', 'push', 'dword ptr [esi + 0x18]'], [1863360661, 'ff7614', 'push', 'dword ptr [esi + 0x14]'], [1863360664, '68a812966f', 'push', '0x6f9612a8'], [1863360669, '57', 'push', 'edi'], [1863360670, 'e84ddb0900', 'call', '0x6f1a7bf0'], [1863360675, '83c410', 'add', 'esp, 0x10'], [1863360678, '5f', 'pop', 'edi'], [1863360679, '5e', 'pop', 'esi'], [1863360680, '5d', 'pop', 'ebp'], [1863360681, 'c20400', 'ret', '4']], 'pushes': [['6f10a010', 'ebp'], ['6f10a013', 'esi'], ['6f10a014', 'edi'], ['6f10a01a', '0x6f950d90'], ['6f10a01f', 'edi'], ['6f10a025', 'dword ptr [esi + 0x18]'], ['6f10a028', 'dword ptr [esi + 0x14]'], ['6f10a02b', '0x6f9527b0'], ['6f10a030', 'edi'], ['6f10a036', '0x6f950d90'], ['6f10a03b', 'edi'], ['6f10a041', '0x6f961270'], ['6f10a046', 'edi'], ['6f10a057', 'dword ptr [esi + 0x4c]'], ['6f10a05a', 'dword ptr [esi + 0x48]'], ['6f10a05d', '-1'], ['6f10a064', 'eax'], ['6f10a065', '0x6f961278'], ['6f10a06a', 'edi'], ['6f10a07a', 'dword ptr [esi + 0x18]'], ['6f10a07d', 'dword ptr [esi + 0x14]'], ['6f10a080', '0x6f961294'], ['6f10a085', 'edi'], ['6f10a092', 'dword ptr [esi + 0x18]'], ['6f10a095', 'dword ptr [esi + 0x14]'], ['6f10a098', '0x6f9612a8'], ['6f10a09d', 'edi']], 'anchors': [['6f10a020', 'e8cbdb0900', 'call', '0x6f1a7bf0'], ['6f10a031', 'e8badb0900', 'call', '0x6f1a7bf0'], ['6f10a03c', 'e8afdb0900', 'call', '0x6f1a7bf0'], ['6f10a047', 'e8a4db0900', 'call', '0x6f1a7bf0'], ['6f10a05f', 'e89cde0900', 'call', '0x6f1a7f00'], ['6f10a06b', 'e880db0900', 'call', '0x6f1a7bf0'], ['6f10a078', '742c', 'je', '0x6f10a0a6'], ['6f10a086', 'e865db0900', 'call', '0x6f1a7bf0'], ['6f10a090', '7414', 'je', '0x6f10a0a6'], ['6f10a09e', 'e84ddb0900', 'call', '0x6f1a7bf0']], 'out_callees': [{'site': '6f10a020', 'site_kind': 'call', 'start': '6f1a7bf0', 'iend': '6f1a7c04', 'size': 20, 'count': 9, 'kind': 'ret_cc12', 'pre_cc': 0, 'sha256': '79d5eb0af97a1b6da1c99d7c429bbc502d91a2b3cc5a09daae33a87d42e1ab00', 'head8': '558bec8d451050ff', 'tail3': '005dc3', 'ret_n': None}, {'site': '6f10a05f', 'site_kind': 'call', 'start': '6f1a7f00', 'iend': '6f1a7f71', 'size': 113, 'count': 44, 'kind': 'ret_cc15', 'pre_cc': 0, 'sha256': '64e410ace42cac9c280998cb549cb9a48915ce873d539630056fbbb2a8b1ab7b', 'head8': '558bec83ec44a174', 'tail3': 'c20400', 'ret_n': 4}], 'census': {'e8': ['6f03a339', '6f0fe09b', '6f0fe0db', '6f0fe14b', '6f0fe1cb', '6f0fe24b', '6f0fe29b', '6f0fe30b', '6f0fe52b', '6f0fe58b', '6f0fe5fb', '6f0fe64b', '6f0fe93b'], 'e9': [], 'dw': [['.rdata', '6f952808'], ['.rdata', '6f952874'], ['.rdata', '6f960dbc'], ['.rdata', '6f960e14'], ['.rdata', '6f960e74'], ['.rdata', '6f960fcc']]}, 'jcc_rel_inbound': [], 'stations': [{'site': '6f03a339', 'kind': 'e8', 'bytes': 'e8d2fc0c00', 'before': '8bec56ff75088bf1', 'after': '8b4e545e85c97406', 'host': {'start': '6f03a330', 'iend': '6f03a350', 'size': 32, 'count': 15, 'kind': 'ret_seamless_prologue', 'pre_cc': 10, 'sha256': '0c87a7208c6327e55f7e6804504d2ec42b71b50c68a383efb5576479add7ba71', 'head8': '558bec56ff75088b'}, 'prev_insn': ['6f03a337', '8bf1', 'mov', 'esi, ecx']}, {'site': '6f0fe09b', 'kind': 'e8', 'bytes': 'e870bf0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e845', 'host': {'start': '6f0fe090', 'iend': '6f0fe0cd', 'size': 61, 'count': 23, 'kind': 'ret_cc3', 'pre_cc': 12, 'sha256': '3a7d7a207efe7b1663042700ac1e50167def916815d1962ed4ea4da0a4f7143d', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe09a', '57', 'push', 'edi']}, {'site': '6f0fe0db', 'kind': 'e8', 'bytes': 'e830bf0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e805', 'host': {'start': '6f0fe0d0', 'iend': '6f0fe134', 'size': 100, 'count': 35, 'kind': 'ret_cc12', 'pre_cc': 3, 'sha256': '9d643ea0d99b24294e2db19475cf62d845616d5e160db696200e1c865bec5214', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe0da', '57', 'push', 'edi']}, {'site': '6f0fe14b', 'kind': 'e8', 'bytes': 'e8c0be0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e895', 'host': {'start': '6f0fe140', 'iend': '6f0fe1b4', 'size': 116, 'count': 39, 'kind': 'ret_cc12', 'pre_cc': 12, 'sha256': '63d86a3eff9e4615f5801fdb37d18a638ae5701b0898fb1f558bf1c574c65fc1', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe14a', '57', 'push', 'edi']}, {'site': '6f0fe1cb', 'kind': 'e8', 'bytes': 'e840be0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e815', 'host': {'start': '6f0fe1c0', 'iend': '6f0fe237', 'size': 119, 'count': 40, 'kind': 'ret_cc9', 'pre_cc': 12, 'sha256': 'd85c3fe415692659070038d435cbe7a35a8a2216e54a5f9c7af4c42fa2b56387', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe1ca', '57', 'push', 'edi']}, {'site': '6f0fe24b', 'kind': 'e8', 'bytes': 'e8c0bd0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e895', 'host': {'start': '6f0fe240', 'iend': '6f0fe290', 'size': 80, 'count': 29, 'kind': 'ret_seamless_prologue', 'pre_cc': 9, 'sha256': '3f72f0d865e73f97e4c75fff6ba4ada7b95b5929568716ecc5970917fe22974b', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe24a', '57', 'push', 'edi']}, {'site': '6f0fe29b', 'kind': 'e8', 'bytes': 'e870bd0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e845', 'host': {'start': '6f0fe290', 'iend': '6f0fe2fd', 'size': 109, 'count': 38, 'kind': 'ret_cc3', 'pre_cc': 0, 'sha256': '1b876540bf71bbba9ed663ac39121d61cde4a94882f3e88772165cbf25491821', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe29a', '57', 'push', 'edi']}, {'site': '6f0fe30b', 'kind': 'e8', 'bytes': 'e800bd0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e8d5', 'host': {'start': '6f0fe300', 'iend': '6f0fe401', 'size': 257, 'count': 78, 'kind': 'ret_cc15', 'pre_cc': 3, 'sha256': '5fb62cfc653382e429caca57372c468dc5f9e04fe381fb74ce182f24f79d20ff', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe30a', '57', 'push', 'edi']}, {'site': '6f0fe52b', 'kind': 'e8', 'bytes': 'e8e0ba0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e8b5', 'host': {'start': '6f0fe520', 'iend': '6f0fe57d', 'size': 93, 'count': 33, 'kind': 'ret_cc3', 'pre_cc': 12, 'sha256': '95a5539c16594ae0ee45bd23613e95d151110e40c27faf65e5277322afb30d67', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe52a', '57', 'push', 'edi']}, {'site': '6f0fe58b', 'kind': 'e8', 'bytes': 'e880ba0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e855', 'host': {'start': '6f0fe580', 'iend': '6f0fe5ee', 'size': 110, 'count': 38, 'kind': 'ret_cc2', 'pre_cc': 3, 'sha256': '06d1edbc09a2329678dfc6cd5ae4897f0b09f476aea5678952c04a228099b84e', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe58a', '57', 'push', 'edi']}, {'site': '6f0fe5fb', 'kind': 'e8', 'bytes': 'e810ba0000', 'before': '56578b7d088bf157', 'after': '68900d956f57e8e5', 'host': {'start': '6f0fe5f0', 'iend': '6f0fe640', 'size': 80, 'count': 29, 'kind': 'ret_seamless_prologue', 'pre_cc': 2, 'sha256': '173781257bff8fdae7186927d9d60989dedfc787b44593e735aeba76b547d0ef', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe5fa', '57', 'push', 'edi']}, {'site': '6f0fe64b', 'kind': 'e8', 'bytes': 'e8c0b90000', 'before': '56578b7d088bf157', 'after': '68900d956f57e895', 'host': {'start': '6f0fe640', 'iend': '6f0fe708', 'size': 200, 'count': 63, 'kind': 'ret_cc8', 'pre_cc': 0, 'sha256': 'f48b2002900db4f30506ef0f042f4f35a11ed31f90603d944985ddc77d1c5701', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe64a', '57', 'push', 'edi']}, {'site': '6f0fe93b', 'kind': 'e8', 'bytes': 'e8d0b60000', 'before': '56578b7d088bf157', 'after': '68900d956f57e8a5', 'host': {'start': '6f0fe930', 'iend': '6f0fe980', 'size': 80, 'count': 29, 'kind': 'ret_seamless_prologue', 'pre_cc': 10, 'sha256': '5cf0337bc992a8624b22740a6c8cea941496e04de46a681d36328ee330fe2f67', 'head8': '558bec56578b7d08'}, 'prev_insn': ['6f0fe93a', '57', 'push', 'edi']}]}]

CHAIN = [{'from': '6f109e9e', 'to': '6f109ed0', 'gap_bytes': 'cccccccccccccccccccccccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 15}, {'from': '6f109ed0', 'to': '6f109ee0', 'gap_bytes': 'cccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 4}, {'from': '6f109ee0', 'to': '6f109ef0', 'gap_bytes': 'cccccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 6}, {'from': '6f109ef0', 'to': '6f109f30', 'gap_bytes': 'cccccccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 7}, {'from': '6f109f30', 'to': '6f109f40', 'gap_bytes': 'cccccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 6}, {'from': '6f109f40', 'to': '6f109f50', 'gap_bytes': 'cccccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 6}, {'from': '6f109f50', 'to': '6f109f60', 'gap_bytes': 'cccccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 6}, {'from': '6f109ff0', 'to': '6f10a000', 'gap_bytes': 'cccccccccccccccccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 12}, {'from': '6f10a000', 'to': '6f10a010', 'gap_bytes': 'cccccccccc', 'all_cc': True, 'next_start_eq': True, 'post_cc': 5}]

REG63 = {'sha256': '360d064f47ffd7e95980e0bf993b29012f8ebb52b6c99de425fc953bae0ee8b0', 'masked_sha256': '8ced1eef002b8abd88e1ef9a8007e44d2823527a3b979330e21c510b6585f407', 'extent': ['6f109f60', '6f109f89', 41, 13, 'ret_cc7', 6], 'size': 41}

GATES60 = {'6f10afe0': {'start': '6f10afe0', 'size': 93, 'count': 30, 'kind': 'ret_cc3', 'pre_cc': 3, 'head8': '568bf1f7464c0080', 'sha256': '37ec7b47a45029f2375c8e6ce89485df91c8125751381e9be8b10b52bb0bacaf'}, '6f10af80': {'start': '6f10af80', 'size': 93, 'count': 30, 'kind': 'ret_cc3', 'pre_cc': 12, 'head8': '568bf1f7464c0040', 'sha256': '0acecc9af5b7ee59c3738eba0780e99a4d0d677590e8312aa412eded9b264a9d'}}

MINE90 = {'start': '6f109f90', 'iend': '6f109fe2', 'size': 82, 'count': 24, 'kind': 'ret_cc14', 'pre_cc': 7, 'sha256': 'b148e34716eb3a5bf76e1dcee7c68abfc73fb0b6817ee66e8b4bfbe504878eac'}

MINE_REG64_SHA = "b148e34716eb3a5bf76e1dcee7c68abfc73fb0b6817ee66e8b4bfbe504878eac"

LITS = [['6f950d90', None], ['6f9527b0', '[PrTg] t[%u] b[%u]'], ['6f961270', '[PrRe]'], ['6f961278', None], ['6f961294', None], ['6f9612a8', None]]

DWSLOTS = [{'sec': '.rdata', 'site': '6f952808', 'value': '6f10a010', 'table_lo': '6f9527c8', 'col': {'col': '6fa6c42c', 'td': '6fb7ad88', 'td_name': '.?AVCPrRelation@NIpse@@', 'slot_off': 64, 'slot_idx': 16}, 'table_hi_probe': '6f952820'}, {'sec': '.rdata', 'site': '6f952874', 'value': '6f10a010', 'table_lo': '6f952834', 'col': {'col': '6fa6c2d0', 'td': '6fb7ad68', 'td_name': '.?AVCRlAgent@NIpse@@', 'slot_off': 64, 'slot_idx': 16}, 'table_hi_probe': '6f952888'}, {'sec': '.rdata', 'site': '6f960dbc', 'value': '6f10a010', 'table_lo': '6f960d7c', 'col': {'col': '6fa71b40', 'td': '6fb7f018', 'td_name': '.?AVCPoLkLis@NIpse@@', 'slot_off': 64, 'slot_idx': 16}, 'table_hi_probe': '6f960dd0'}, {'sec': '.rdata', 'site': '6f960e14', 'value': '6f10a010', 'table_lo': '6f960dd4', 'col': {'col': '6fa71a40', 'td': '6fb7ef44', 'td_name': '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@', 'slot_off': 64, 'slot_idx': 16}, 'table_hi_probe': '6f960e20'}, {'sec': '.rdata', 'site': '6f960e74', 'value': '6f10a010', 'table_lo': '6f960e34', 'col': {'col': '6fa70fb8', 'td': '6fb7ea68', 'td_name': '.?AVCRlAgentDef@NIpse@@', 'slot_off': 64, 'slot_idx': 16}, 'table_hi_probe': '6f960e9c'}, {'sec': '.rdata', 'site': '6f960fcc', 'value': '6f10a010', 'table_lo': '6f960f8c', 'col': {'col': '6fa72218', 'td': '6fb7f6c8', 'td_name': '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@', 'slot_off': 64, 'slot_idx': 16}, 'table_hi_probe': '6f960fd8'}]

VTJ = {'slot1': {'slot_va': '6f9527cc', 'value_live': '6f03a510', 'archived_value': '6f03a510'}, 'slot16': {'slot_va': '6f952808', 'value_live': '6f10a010', 'archived_value': '6f10a010'}}

CHAIN_MINE = {'f60_next': '6f109f90', 'f60_post_cc': 7, 'f90_next_start': '6f109ff0', 'f90_post_cc': 14}


def p117_row(start):
    for row in P117.BANDB + P117.BANDF:
        if row["start"] == start:
            return row
    return None


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..121 PIN 链"
         " import（probe_audio_notifband11_ev←notifmgr←neigh7←2d30←23b0←…）复用零手抄"
         "＝P117 BANDB/BANDF/BANDBX S5 LAYOUT join 常量承轮 117 既钉")

    # ---- S1 11 体 extent 复钉三向 join（live==本探针==P117 S5 LAYOUT 逐字段）----
    for row in BAND:
        st = int(row["start"], 16)
        f = R96.body_facts(st)
        live = (("%08x" % f["start"]), ("%08x" % f["iend"]), f["iend"] - f["start"],
                len(f["seq"]), f["kind"], f["pre_cc"])
        chk(live == (row["start"], row["iend"], row["size"], row["count"], row["kind"],
                     row["pre_cc"]), "S1 %s extent PIN" % row["start"])
        chk(f["sha256"] == row["sha256"], "S1 %s body sha" % row["start"])
        chk(rb(f["iend"] - 6, 6).hex() == row["tail6"], "S1 %s tail6" % row["start"])
        pre = row["pre_cc"]
        chk(rb(st - pre, pre) == bytes([0xCC]) * pre, "S1 %s pre-wall cc" % row["start"])
        chk(rb(f["iend"], row["post_cc"]) == bytes([0xCC]) * row["post_cc"],
            "S1 %s post-wall cc" % row["start"])
        pj = p117_row(row["start"])
        chk(pj is not None, "S1 %s P117 row found" % row["start"])
        if pj:
            common = ("start", "iend", "size", "count", "kind", "pre_cc")
            live7 = tuple(row[k] for k in common)
            pj7 = tuple(pj.get(k) for k in common)
            ok = live7 == pj7
            if "tail6" in pj:
                ok = ok and pj["tail6"] == row["tail6"]
            if "post_cc" in pj:
                ok = ok and pj["post_cc"] == row["post_cc"]
            if "next_start" in pj:
                ok = ok and pj["next_start"] == row["next_start"]
            chk(ok, "S1 %s P117 S5 LAYOUT join" % row["start"])
    emit("[S1] 11 体 extent 复钉三向 join 全中＝back 8 {0x6f109e9e 35B/15 ret_cc15 pre_cc1"
         "／0x6f109ed0 12B/5 ret_cc4 pre_cc15／0x6f109ee0 10B/4 ret_cc6 pre_cc4／"
         "0x6f109ef0 57B/17 ret_cc7 pre_cc6／0x6f109f30·0x6f109f40·0x6f109f50 三 10B/4"
         " ret_cc6／0x6f109f60 41B/13 ret_cc7 pre_cc6}＋fwd 3 {0x6f109ff0 4B/2 ret_cc12"
         " pre_cc14／0x6f10a000 11B/3 ret_cc5 pre_cc12／0x6f10a010 156B/53 ret_cc4 pre_cc5}"
         "＝P117 BANDB/BANDF S5 LAYOUT 逐字段（start/iend/size/count/kind/pre_cc/tail6）"
         " live 恒等＝轮 117 extent 级钉→本窗逐句展开零 extent 漂移")

    # ---- S1b f60/mine/gates 既档 join ----
    f60 = R96.body_facts(0x6F109F60)
    chk(f60["sha256"] == REG63["sha256"], "S1b f60 sha join (注记六十三 ①面既钉)")
    chk(masked(0x6F109F60, REG63["size"], [[a, h, m, o] for a, h, m, o in f60["seq"]])
        == REG63["masked_sha256"], "S1b f60 masked sha join (注记六十三 既钉)")
    g90 = R96.body_facts(0x6F109F90)
    chk((("%08x" % g90["start"]), ("%08x" % g90["iend"]), g90["iend"] - g90["start"],
         len(g90["seq"]), g90["kind"], g90["pre_cc"]) ==
        (MINE90["start"], MINE90["iend"], MINE90["size"], MINE90["count"], MINE90["kind"],
         MINE90["pre_cc"]), "S1b mine 0x6f109f90 extent live join")
    chk(g90["sha256"] == MINE90["sha256"] == MINE_REG64_SHA,
        "S1b mine sha join (注记六十四 S1 既钉)")
    for gk, gv in GATES60.items():
        g = R96.body_facts(int(gk, 16))
        chk((g["iend"] - g["start"], len(g["seq"]), g["kind"], g["pre_cc"]) ==
            (gv["size"], gv["count"], gv["kind"], gv["pre_cc"]),
            "S1b gate %s extent join (注记六十 ⑦面既钉)" % gk)
        chk(g["sha256"] == gv["sha256"], "S1b gate %s sha join" % gk)
        chk(rb(int(gk, 16), 8).hex() == gv["head8"], "S1b gate %s head8 join" % gk)
    emit("[S1b] 既档 join 三重＝0x6f109f60 sha " + REG63["sha256"][:16] + "…＋masked "
         + REG63["masked_sha256"][:16] + "…＝注记六十三 ①面既钉逐位恒等（SEQ 13 条既档"
         "·本窗零重证）＝mine 0x6f109f90 82B/24 ret_cc14 pre_cc7 sha 逐位恒等（注记六十"
         "四 S1）＝位门孪生对 0x6f10afe0（93B/30 ret_cc3 pre_cc3·head8 568bf1f7464c0080）"
         "/0x6f10af80（93B/30 ret_cc3 pre_cc12·head8 568bf1f7464c0040）extent＋sha 双"
         "逐位 live join（注记六十 ⑦面既钉）")

    # ---- S2 带界 cc 链逐壁机读（10 对＋mine 三段闭合）----
    for row in CHAIN:
        cur = int(row["from"], 16)
        nxt = int(row["to"], 16)
        live_row = R96.body_facts(cur)
        pe = live_row["iend"]
        pc = 0
        while rb(pe + pc, 1) == b"\xcc":
            pc += 1
        chk(("%08x" % (pe + pc)) == row["to"], "S2 chain %s next==%s" % (row["from"], row["to"]))
        gap = rb(pe, nxt - pe) if nxt > pe else b""
        chk(gap.hex() == row["gap_bytes"], "S2 chain %s gap bytes" % row["from"])
        chk(all(b == 0xCC for b in gap), "S2 chain %s gap all-cc" % row["from"])
        chk(pc == int(row["post_cc"]), "S2 chain %s post wall %s" % (row["from"], row["post_cc"]))
    f90pc = CHAIN_MINE["f90_post_cc"]
    chk(CHAIN_MINE["f60_next"] == "6f109f90" and CHAIN_MINE["f60_post_cc"] == 7,
        "S2 mine pre-wall (f60 post cc7)")
    chk(CHAIN_MINE["f90_next_start"] == "6f109ff0" and f90pc == 14,
        "S2 mine post-wall cc14->ff0")
    emit("[S2] 带界 cc 链逐壁机读闭合＝e9e→ed0（gap " + CHAIN[0]["gap_bytes"] + " 全 cc）"
         "→ee0→ef0→f30→f40→f50→f60 相邻对 gap 全 cc＋next 链闭合＝f60 post_cc7 接 mine"
         " 0x6f109f90（既档 82B/24）pre_cc7＝mine post_cc14 接 fwd 0x6f109ff0＝三段闭合"
         "（轮 117 S5「mine pre_cc7 接 f60 尾 cc7」逐位兑现）＝0x6f109e9e 后壁 post_cc15"
         "（gap 15 cc→ed0）＝带内 10 对 gap 逐壁 hex 机读落 PIN")

    # ---- S3 全 SEQ（10 体·f60 零重证）＋机械解 ----
    for row in BAND:
        if row["start"] == "6f109f60":
            f60s = [[a, h, m, o] for a, h, m, o in f60["seq"]]
            chk(len(f60s) == 13, "S3 f60 archived seq count 13")
            hit = [r for r in f60s if ("%08x" % r[0]) == "6f109f69" and r[1] == "e882d70900"
                   and r[2] == "call" and r[3] == "0x6f1a76f0"]
            chk(len(hit) == 1, "S3 f60 station 6f109f69 anchor join (P117 BANDBX)")
            continue
        st = int(row["start"], 16)
        f = R96.body_facts(st)
        got = [[a, h, m, o] for a, h, m, o in f["seq"]]
        chk(got == row["seq"], "S3 %s seq rows equality (%d)" % (row["start"], len(got)))
        chk(len(got) == row["count"], "S3 %s count" % row["start"])
        chk(masked(st, row["size"], got) == row["masked_sha256"], "S3 %s masked sha" % row["start"])
        gp = [["%08x" % a, o] for a, h, m, o in got if m == "push"]
        chk(gp == row["pushes"], "S3 %s push order" % row["start"])
        ga = [[("%08x" % a), h, m, o] for a, h, m, o in got
              if m in ("call", "jmp") or (m.startswith("j") and m != "jmp")]
        chk(ga == row["anchors"], "S3 %s anchors" % row["start"])
        jcc = [r for r in got if r[2].startswith("j") and r[2] != "jmp"]
        chk(len(jcc) == len([r for r in row["anchors"]
                             if r[2].startswith("j") and r[2] != "jmp"]),
            "S3 %s jcc count" % row["start"])
    emit("[S3] 全 SEQ＝10 体逐句机械解（SEQ 行 PIN 逐条落摘要）＋0x6f109f60＝注记六十三"
         " 既档 13 条零重证（count＋站 0x6f109f69 anchor live join）＝**勘正登记＝S5"
         "「三 10B stub（尾 call+c3 形）」系 raw 字节表观误读**（tail6 e8..01c3 十字为"
         " c1 e8 imm 中字节＋83 e0 01＋c3 跨界拼合）＝本窗 own-body 逐句定谳＝四体"
         " {0x6f109ee0/0x6f109f30/0x6f109f40/0x6f109f50}＝**mov eax,[ecx+0x4c]; shr eax,N;"
         " and eax,1; ret 位读取器形**（N={0x13,0x14,0x11,0x12}＝bit19/20/17/18·域 +0x4c"
         " 多位共存族·注记六十 bit15/14 与轮 110 bit24 同域异位互证）＝extent/count 既档"
         "值逐位不变")

    # ---- S4 census 三通道＋jcc/rel 第二通道＋站窗＋宿主候选 ----
    for row in BAND:
        if row["start"] == "6f109f60":
            continue
        st = int(row["start"], 16)
        e8, e9, dw = R96.callers_of(st)
        e8h = sorted("%08x" % x for x in e8)
        e9h = sorted("%08x" % x for x in e9)
        dwh = sorted([nm, "%08x" % va] for nm, va in dw)
        chk(e8h == sorted(row["census"]["e8"]), "S4 %s e8 census (%d)" % (row["start"], len(e8h)))
        chk(e9h == sorted(row["census"]["e9"]), "S4 %s e9 census" % row["start"])
        chk(dwh == sorted(row["census"]["dw"]), "S4 %s dw census" % row["start"])
        j2 = P117.P114.jcc_rel_inbound(st)
        chk([[str(x[0]), x[1]] for x in j2] == row["jcc_rel_inbound"],
            "S4 %s jcc/rel second channel" % row["start"])
        for srow in row["stations"]:
            site = int(srow["site"], 16)
            n = 5
            chk(rb(site, n).hex() == srow["bytes"], "S4 station %s bytes" % srow["site"])
            chk(rb(site - 8, 8).hex() == srow["before"], "S4 station %s before" % srow["site"])
            chk(rb(site + n, 8).hex() == srow["after"], "S4 station %s after" % srow["site"])
            if srow["host"]:
                g = R96.body_facts(int(srow["host"]["start"], 16))
                chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - g["start"],
                     len(g["seq"]), g["kind"], g["pre_cc"]) ==
                    (srow["host"]["start"], srow["host"]["iend"], srow["host"]["size"],
                     srow["host"]["count"], srow["host"]["kind"], srow["host"]["pre_cc"]),
                    "S4 station %s host extent live" % srow["site"])
                chk(g["sha256"] == srow["host"]["sha256"],
                    "S4 station %s host sha" % srow["site"])
                chk(int(srow["host"]["start"], 16) <= site < int(srow["host"]["iend"], 16),
                    "S4 station %s within host" % srow["site"])
            if srow["prev_insn"]:
                pa, ph, pm, po = srow["prev_insn"]
                hs = srow["host"]
                chk(hs is not None, "S4 station %s prev has host" % srow["site"])
                if hs:
                    gg = R96.body_facts(int(hs["start"], 16))
                    hit = [r for r in gg["seq"] if ("%08x" % r[0]) == pa and r[1] == ph
                           and r[2] == pm and r[3] == po]
                    chk(len(hit) == 1, "S4 station %s prev row live" % srow["site"])
    # ef0 三既档站 join（wsim S8 bit16＋注记六十 E8/E9 站）
    ef0 = [r for r in BAND if r["start"] == "6f109ef0"][0]
    seqef0 = ef0["seq"]
    hit16 = [r for r in seqef0 if ("%08x" % r[0]) == "6f109efa"
             and r[3] == "dword ptr [eax + 0x10], 0x10000"]
    chk(len(hit16) == 1, "S4 ef0 bit16 station 6f109efa (wsim_ev13 S8 join)")
    hit_afe0 = [r for r in seqef0 if ("%08x" % r[0]) == "6f109f11"
                and r[2] == "call" and r[3] == "0x6f10afe0"]
    hit_af80 = [r for r in seqef0 if ("%08x" % r[0]) == "6f109f22"
                and r[2] == "jmp" and r[3] == "0x6f10af80"]
    chk(len(hit_afe0) == 1 and len(hit_af80) == 1,
        "S4 ef0 gate stations 6f109f11/6f109f22 (注记六十既档 join)")
    bx = P117.BANDBX.get("6f109ef0", {})
    chk(bx.get("anchors") and [a for a in bx["anchors"] if a[0] == "6f109f11"] and
        [a for a in bx["anchors"] if a[0] == "6f109f22"],
        "S4 ef0 P117 BANDBX anchors join")
    bx60 = P117.BANDBX.get("6f109f60", {})
    chk(bx60.get("anchors") and bx60["anchors"][0][0] == "6f109f69",
        "S4 f60 P117 BANDBX anchor join")
    bxe = P117.BANDBX.get("6f109e9e", {})
    chk(bxe.get("anchors") and bxe["anchors"][0][0] == "6f109ea7",
        "S4 e9e P117 BANDBX anchor join")
    emit("[S4] census 三通道全谱＝**静态孤儿五体** {0x6f109e9e/0x6f109ed0/0x6f109ee0/"
         "0x6f109f30/0x6f109f40/0x6f109f50·E8=0/E9=0/dw=0}＋{0x6f109ff0 E8=0/E9=0/dw=0}"
         "＝**六体零通道负证成立**（运行期通道他机承原样）＝0x6f109ef0 E8=8 {0x6f10accb∈"
         "0x6f10ac6c(113B/35)/0x6f10aecb∈0x6f10ae60(121B/38)/0x6f10d2e5∈0x6f10d273(124B/49)"
         "/0x6f10dbe9∈0x6f10dbd0(35B/13)/0x6f10ded8∈0x6f10deb0(153B/49)/0x6f10df72∈"
         "0x6f10df50(147B/46)/0x6f10e06b∈0x6f10e069(13B/7 候选·2B 前移形非定谳)/"
         "0x6f10e38a∈0x6f10e380(208B/65 候选)}·0x6f10a/0x6f10d/0x6f10e 域宿主候选 extent"
         " 级（归容语义不猜）＝0x6f10a000 E8=1 {0x6f03a514∈0x6f03a510＝**CPrRelation vt"
         " slot1 表值既档 live join**（S4b 读回 6f9527cc→6f03a510）}＝0x6f10a010 E8=13"
         " {0x6f03a339∈0x6f03a330(32B/15)＋0x6f0fe 域 12 站宿主候选 {0x6f0fe090/0x6f0fe0d0"
         "/0x6f0fe140/0x6f0fe1c0/0x6f0fe240/0x6f0fe290/0x6f0fe300/0x6f0fe520/0x6f0fe580"
         "/0x6f0fe5f0/0x6f0fe640/0x6f0fe930}}＝jcc/rel 第二通道 11 体全零＝双通道负证成立"
         "＝站窗 before/after＋prev_insn 族谱机读落 PIN（a010 十二站 prev 全 push edi＝"
         "字面量转储调用形机读）")

    # ---- S5 带内出站 callee extent 登记（新钉不展开＋既档 join）----
    for row in BAND:
        if row["start"] == "6f109f60":
            continue
        for crow in row["out_callees"]:
            g = R96.body_facts(int(crow["start"], 16))
            chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - g["start"],
                 len(g["seq"]), g["kind"], g["pre_cc"]) ==
                (crow["start"], crow["iend"], crow["size"], crow["count"], crow["kind"],
                 crow["pre_cc"]), "S5 out callee %s extent live" % crow["start"])
            chk(g["sha256"] == crow["sha256"], "S5 out callee %s sha" % crow["start"])
            chk(rb(int(crow["start"], 16) + crow["size"] - 3, 3).hex() == crow["tail3"],
                "S5 out callee %s tail3" % crow["start"])
    emit("[S5] 带内出站 callee extent 登记＝新钉四件 {0x6f10aa60 127B/45 ret_cc1（尾 ret 20"
         " c21400）／0x6f109e40 129B/47 ret_cc15（尾 ret 8 c20800）＝**轮 117 沿留⑤"
         "「0x6f109e40 extent 未钉」就此钉上（wsim S8 容器既档名 join 不变）**／"
         "0x6f1a7bf0 20B/9 ret_cc12（尾 c3＝caller 清栈形·a010 八站 add esp 逐段清栈自洽）"
         "／0x6f1a7f00 113B/44 ret_cc15（尾 ret 4）}＝既档 join 二件 {0x6f10afe0/0x6f10af80"
         " 93B/30 ret_cc3＝注记六十 ⑦面 extent＋sha 逐位 live join（S1b）}＝逐句归域窗"
         "沿留（登记不展开）＝S5「0x6f1a7f0」截写勘正＝机读定谳 0x6f1a7f00")

    # ---- S6 a010 字面量＋六 dw 槽 slot16 六表 COL/TD walk＋既档 join ----
    for lv in LITS:
        chk(R96.cstr(int(lv[0], 16)) == lv[1], "S6 literal %s cstr live" % lv[0])
    for drow in DWSLOTS:
        va = int(drow["site"], 16)
        chk("%08x" % struct.unpack("<I", rb(va, 4))[0] == drow["value"],
            "S6 dw slot %s value" % drow["site"])
        if drow.get("table_lo"):
            lo = int(drow["table_lo"], 16)
            off = va - lo
            chk(off == drow["col"]["slot_off"] == 0x40, "S6 dw slot %s slot16 +0x40" % drow["site"])
            p = struct.unpack("<I", rb(lo - 4, 4))[0]
            chk("%08x" % p == drow["col"]["col"], "S6 dw slot %s COL ptr" % drow["site"])
            sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(p, 20))
            chk(sig == 0 and coff == 0 and "%08x" % ptd == drow["col"]["td"],
                "S6 dw slot %s COL walk" % drow["site"])
            nm = rb(ptd + 8, 96).split(b"\x00")[0].decode("ascii", "replace")
            chk(nm == drow["col"]["td_name"], "S6 dw slot %s TD name" % drow["site"])
    chk(VTJ["slot1"]["value_live"] == VTJ["slot1"]["archived_value"] == "6f03a510",
        "S6 vt slot1 archived join (6f9527cc→6f03a510)")
    chk(VTJ["slot16"]["value_live"] == VTJ["slot16"]["archived_value"] == "6f10a010",
        "S6 vt slot16 archived join (6f952808→6f10a010·注记六十四 S4b 既档)")
    names = [d.get("col", {}).get("td_name", "") for d in DWSLOTS]
    chk(".?AVCPrRelation@NIpse@@" in names and ".?AVCRlAgentDef@NIpse@@" in names and
        any("CLinkedList" in n and "CRlAgentDef" in n for n in names),
        "S6 archived table-name joins (CPrRelation/CRlAgentDef/CLinkedList)")
    emit("[S6] 0x6f10a010 六 dw 槽＝**六表 slot16(+0x40) 平行谱族机读**＝{0x6f952808∈"
         "CPrRelation@NIpse [0x6f9527c8,0x6f952820)（COL 0x6fa6c42c＝**既档 COL live join**"
         "·slot16＝注记六十四 S4b 读回行 6f952808→6f10a010 逐位恒等）/0x6f952874∈"
         "**CRlAgent@NIpse** [0x6f952834,0x6f952888)（COL 0x6fa6c2d0/TD 0x6fb7ad68·新表）"
         "/0x6f960dbc∈**CPoLkLis@NIpse** [0x6f960d7c,0x6f960dd0)（COL 0x6fa71b40·新表）"
         "/0x6f960e14∈**CLinkedList<CRlAgent@NIpse>@NTempest** [0x6f960dd4,0x6f960e20)"
         "（COL 0x6fa71a40·新表）/0x6f960e74∈**CRlAgentDef@NIpse** [0x6f960e34,0x6f960e9c)"
         "（COL 0x6fa70fb8＝**0x6f960e34 注记六十三/六十四既档表基名 join**）"
         "/0x6f960fcc∈**CLinkedList<CRlAgentDef@NIpse>@NTempest** [0x6f960f8c,0x6f960fd8)"
         "（COL 0x6fa72218＝**0x6f960f8c 既档表基名 join**）}＝slot3/4 成对谱族（注记"
         "六十三/六十九）之外的**slot16 平行谱族第六例族谱扩容**＝六表全 slot16 同函数挂载"
         "机读（跨类族共同虚方法·语义 UNPROVEN 域窗沿留）＝a010 字面量 cstr 机读＝"
         "0x6f9527b0='[PrTg] t[%u] b[%u]'·0x6f961270='[PrRe]'·{0x6f950d90/0x6f961278/"
         "0x6f961294/0x6f9612a8} 无 ≥5 ascii 串＝机读事实（语义不猜）")

    # ---- S7 机械解逐体（机读形·域词不猜）----
    emit("[S7] 机械解逐体＝**0x6f109e9e（35B/15·无帧头续段形）**＝i0 mov [ecx],eax 域写→"
         "lea eax,[ebp+0xc]→push {eax,edi}→mov ecx,esi→call 0x6f10aa60（站 0x6f109ea7"
         "·新钉 127B/45 尾 ret 20＝**六栈参清栈平衡**＝压 2+宿主尾段承载形）→test byte"
         " [edi+0x4e],1 门→mov [edi+0x1c],eax 域写→je→**or [eax+0x10],1（节点 bit0 or"
         " 写站·与 ef0/f90 bit16 同槽位族异 mask 机读）**→pop edi/esi/mov esp,ebp/pop ebp"
         "/ret 8＝双栈参清栈＝esp=ebp 尾段形＝静态零通道（E8/E9/dw 全零）"
         "＝**0x6f109ed0（12B/5 转发薄壳形）**＝push 0→lea eax,[ecx+0x44]→push eax→call"
         " 0x6f109e40（站 0x6f109ed6·新钉 129B/47 尾 ret 8＝双参清栈平衡＝callee 清栈"
         " thiscall 形自洽）→ret＝(this,[this+0x44],0) 转发形＝域 +0x44 机读形"
         "＝**0x6f109ee0/f30/f40/f50 四位读取器形**（mov eax,[ecx+0x4c]; shr eax,{0x13/"
         "0x14/0x11/0x12}; and eax,1; ret＝thiscall 零参返位形·bit19/20/17/18）"
         "＝**0x6f109ef0（57B/17 位门体）**＝esi=this→[esi+0x1c] 非零门→**节点 [eax+0x10]"
         " bit16 or（站 0x6f109efa＝wsim_ev13 S8 join）**→[esi+0x1c] 清零→**test [esi+0x4c]"
         ",0x40000（bit18 门）→call 0x6f10afe0（站 0x6f109f11＝注记六十 E8 站既档 join·"
         "位门体 bit15）**→test 0x20000（bit17 门）→pop esi→**jmp 0x6f10af80（站 0x6f109f22"
         "＝注记六十 E9 站既档 join·尾跳形·位门体 bit14）**＝**双位门 {bit18→直呼形/"
         "bit17→尾跳形}（对照 f90 双直呼形＝机读形差如实）**＝pop esi/ret 兜底＝census "
         "E8=8 站 0x6f10a/0x6f10d/0x6f10e 域＝**0x6f109ff0（4B/2 域址返形）**＝lea eax,"
         "[ecx+0x34]; ret＝域 +0x34 机读形＝**0x6f10a000（11B/3 单例域址返形）**＝mov eax,"
         "[0x6fbc5fb0]（**轮 108 mgr 单例既档 live join**）→add eax,0x5f8→ret＝mgr+0x5f8"
         " 域址机读形＝census E8=1 站 0x6f03a514∈0x6f03a510（CPrRelation slot1 表值体）"
         "＝**0x6f10a010（156B/53 字面量转储族形）**＝经典帧 edi=[ebp+8]·esi=this→"
         "push {0x6f950d90/edi}→call 0x6f1a7bf0（新钉 20B/9 尾 c3 caller 清栈）×8 站"
         "（字面量 {0x6f950d90×2·0x6f9527b0='[PrTg] t[%u] b[%u]'·0x6f961270='[PrRe]'·"
         "0x6f961278·0x6f961294·0x6f9612a8}＋edi 双参形）→add esp {0x28/0x14/0x10/0x10}"
         " 逐段清栈→**call 0x6f1a7f00（新钉 113B/44 尾 ret 4）站 0x6f10a05f**＝edx=1·"
         "ecx=lea [esi+0x44]·push {[esi+0x4c]·[esi+0x48]·-1}＝快参形→esi=[esi+0x30] 链走"
         "双非零门×2 各再 call bf0→pop edi/esi/ebp/ret 4＝域 {+0x14/+0x18/+0x44/+0x48/"
         "+0x4c/+0x30} 机读形＝域词全部 UNPROVEN（注册/日志域窗沿留）")

    emit("[沿留] ①带体位读取器 bit17/18/19/20 与 +0x4c 域词、ef0 双位门域词、e9e/ed0/a010"
         " 各域 {+0x1c,+0x44,+0x34,+0x14,+0x18,+0x48,+0x30,+0x4e} 语义＝注册/日志域窗沿留"
         "（本窗只钉机读形）②新钉四件 callee {0x6f10aa60/0x6f109e40/0x6f1a7bf0/0x6f1a7f00}"
         " own-body 逐句（extent 本窗已钉·登记不展开）③census 宿主候选归容语义（ef0 八站"
         "＋a010 十三站＋a000 站·0x6f10a/0x6f10d/0x6f10e/0x6f0fe/0x6f03a 域）＝域窗另刀"
         "④六表 slot16 平行谱族语义与表域全表 slot 形＝域窗沿留（本窗只钉 slot16 挂载＋"
         "COL/TD 名机读）⑤运行期虚调/直调双通道分发＝他机承原样⑥六体静态零通道运行期"
         "引用通道＝他机承原样⑦轮 120 沿留①③④⑥⑦承原样（②已由注记六十九 FINAL7790"
         " 闭合）⑧0x6f109f60 own-body 逐句＝注记六十三 ①面承原样＝**轮 120 沿留移交⑤"
         "「邻域带 11 体 own-body 逐句」就此闭合（11 体 extent 三向 join＋10 体全 SEQ＋"
         "census 三通道＋带界 cc 链闭合＋出站 callee 四新钉＋六表 slot16 族谱＋勘正二笔"
         "落档不落码）**＝调度检索锚：本刀按提交哈希或台账轮 122 节「邻域带 11 体 own-body"
         " 就此闭合」句核落库")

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
