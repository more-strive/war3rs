# -*- coding: utf-8 -*-
# AUDIO-NOTIF9-EV 探针（audio 台账轮 115·probe_audio_notif9_ev.py）：e0291 轮 111 沿留⑨
# ＝0x6f0f33c0/0x6f0f38f0/0x6f109f60/0x6f0f3180/0x6f105f10 五体 own-body 体级逐句
#   （通知链上游收尾/广播/会话收尾/头插/CDynTable 元素删除五原语）
# ＝S0 基线＋轮 99..111 PIN 链 import（probe_audio_2d30_ev←23b0←fwdpad←notifchain3←…）
# ＝S1 体 C 0x6f0f33c0 extent PIN（92B/41 ret_cc4）＋轮 111 OUT_B 第三站 callee 形 live join
# ＝S2 体 C 41 条 SEQ＋masked＋push 序＝memmove 段删除形（IAT MSVCR120!memmove 机读）
# ＝S3 体 C census E8 恰 2＝轮 111 B33C0 双站既钉 live join＋第二站宿主 0x6f0f3420
#   薄壳清空包装 22B/9 全 SEQ
# ＝S4 体 D 0x6f0f38f0 extent PIN（69B/35）＋轮 111 OUT_D 第一站 join＋35 条 SEQ
# ＝S5 体 D 机械解（广播遍历形：slot4 逐结点虚调＋节流 0x40＋edi=[arg+0x24] 域读
#   UNPROVEN）＋census E8 恰 1＝0x6f0f2454 既档唯一 caller join＋masked==sha 纯间接体
# ＝S6 体 E 0x6f109f60 extent PIN（41B/13）＋轮 111 OUT_E 第一站 join＋13 条 SEQ
# ＝S7 体 E 机械解（会话收尾重置形＋前置 call 0x6f1a76f0 extent 新登记）
# ＝S8 体 E census E8 恰 11＋dw 恰 1＝CPrRelation vt 0x6f9527c8 slot3/4 走链解码
#   （COL/TD 机读＋slot3/4 成对谱族第三例＋slot4=0x6f109f90 轮 110 CALLEES 既档 join）
#   ＋11 宿主谱 extent 全钉
# ＝S9 体 F 0x6f0f3180 extent PIN（32B/13 seamless pre_cc=0）＋轮 111 OUT_E[1] join
# ＝S10 体 F 13 条 SEQ＝双链头插形＋census E8 恰 2（第二站宿主 0x6f0f2b80 同编排形
#   extent＋站对齐）＋次体 +0x50 转发垫全 SEQ
# ＝S11 体 G 0x6f105f10 extent PIN（43B/18·边界收敛裁定）＋18 条 SEQ＝"delete" 四参删除形
#   （析构链桩 callee 全 SEQ＋Storm.dll!#403 包装 callee extent）＋census dw 恰 1＝0x6f960f54
#   轮 111 ANCHORPIN 既钉零漂移 join＋孪生体 0x6f105f40 18 条 SEQ 恒等
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/notif9-ev-r115/（recon/recon2/recon3/recon4→facts.json/facts2.json→
#   gen_probe.py 自 Game.dll 机械读数注入零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_2d30_ev as P111  # noqa: E402  模块级零副作用＝PIN 链
import probe_audio_23b0_ev as P110  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-notif9-ev.txt")
NL = chr(10)

R96 = P111.R96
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


C_VA = 0x6F0F33C0
D_VA = 0x6F0F38F0
E_VA = 0x6F109F60
F_VA = 0x6F0F3180
G_VA = 0x6F105F10

BODY_C = {'start': '6f0f33c0', 'iend': '6f0f341c', 'size': 92, 'count': 41, 'kind': 'ret_cc4', 'pre_cc': 7, 'sha256': '0b71b0e70497be49705ed4e33b98efc6ae3a45cc22ca634e33b5fea65dabd196', 'masked': 'fc9801ac1b67a9ba1b249c0b12f367d70105a03cbdf63f5d7766bca931f427c3', 'pushes': [['6f0f33c0', 'ebp'], ['6f0f33c3', 'ebx'], ['6f0f33c6', 'edi'], ['6f0f33d9', 'esi'], ['6f0f33f8', 'eax'], ['6f0f33ff', 'eax'], ['6f0f3403', 'eax']]}
SEQ_C = [[1863267264, '55', 'push', 'ebp'], [1863267265, '8bec', 'mov', 'ebp, esp'], [1863267267, '53', 'push', 'ebx'], [1863267268, '8bd9', 'mov', 'ebx, ecx'], [1863267270, '57', 'push', 'edi'], [1863267271, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'], [1863267274, '8b531c', 'mov', 'edx, dword ptr [ebx + 0x1c]'], [1863267277, '3bfa', 'cmp', 'edi, edx'], [1863267279, '7208', 'jb', '0x6f0f33d9'], [1863267281, '5f', 'pop', 'edi'], [1863267282, '33c0', 'xor', 'eax, eax'], [1863267284, '5b', 'pop', 'ebx'], [1863267285, '5d', 'pop', 'ebp'], [1863267286, 'c20800', 'ret', '8'], [1863267289, '56', 'push', 'esi'], [1863267290, '8b750c', 'mov', 'esi, dword ptr [ebp + 0xc]'], [1863267293, '8d0437', 'lea', 'eax, [edi + esi]'], [1863267296, '3bc2', 'cmp', 'eax, edx'], [1863267298, '7604', 'jbe', '0x6f0f33e8'], [1863267300, '8bf2', 'mov', 'esi, edx'], [1863267302, '2bf7', 'sub', 'esi, edi'], [1863267304, '2bd7', 'sub', 'edx, edi'], [1863267306, '2bd6', 'sub', 'edx, esi'], [1863267308, '741f', 'je', '0x6f0f340d'], [1863267310, '8b4b0c', 'mov', 'ecx, dword ptr [ebx + 0xc]'], [1863267313, '8d049500000000', 'lea', 'eax, [edx*4]'], [1863267320, '50', 'push', 'eax'], [1863267321, '8d0437', 'lea', 'eax, [edi + esi]'], [1863267324, '8d0481', 'lea', 'eax, [ecx + eax*4]'], [1863267327, '50', 'push', 'eax'], [1863267328, '8d04b9', 'lea', 'eax, [ecx + edi*4]'], [1863267331, '50', 'push', 'eax'], [1863267332, 'ff156ce4946f', 'call', 'dword ptr [0x6f94e46c]'], [1863267338, '83c40c', 'add', 'esp, 0xc'], [1863267341, '29731c', 'sub', 'dword ptr [ebx + 0x1c], esi'], [1863267344, 'b801000000', 'mov', 'eax, 1'], [1863267349, '5e', 'pop', 'esi'], [1863267350, '5f', 'pop', 'edi'], [1863267351, '5b', 'pop', 'ebx'], [1863267352, '5d', 'pop', 'ebp'], [1863267353, 'c20800', 'ret', '8']]
CEN_C = {'e8': ['0x6f0f2e0c', '0x6f0f3430'], 'e9': [], 'dw': []}
BODY_D = {'start': '6f0f38f0', 'iend': '6f0f3935', 'size': 69, 'count': 35, 'kind': 'ret_cc11', 'pre_cc': 15, 'sha256': '1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417', 'masked': '1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417', 'pushes': [['6f0f38f0', 'ebp'], ['6f0f38f6', 'ebx'], ['6f0f38f7', 'esi'], ['6f0f38f8', 'edi'], ['6f0f3912', 'edx']]}
SEQ_D = [[1863268592, '55', 'push', 'ebp'], [1863268593, '8bec', 'mov', 'ebp, esp'], [1863268595, '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'], [1863268598, '53', 'push', 'ebx'], [1863268599, '56', 'push', 'esi'], [1863268600, '57', 'push', 'edi'], [1863268601, '33f6', 'xor', 'esi, esi'], [1863268603, '33ff', 'xor', 'edi, edi'], [1863268605, '8bd9', 'mov', 'ebx, ecx'], [1863268607, '85d2', 'test', 'edx, edx'], [1863268609, '7403', 'je', '0x6f0f3906'], [1863268611, '8b7a24', 'mov', 'edi, dword ptr [edx + 0x24]'], [1863268614, '8b4b58', 'mov', 'ecx, dword ptr [ebx + 0x58]'], [1863268617, '85c9', 'test', 'ecx, ecx'], [1863268619, '7421', 'je', '0x6f0f392e'], [1863268621, '8d4900', 'lea', 'ecx, [ecx]'], [1863268624, '8b01', 'mov', 'eax, dword ptr [ecx]'], [1863268626, '52', 'push', 'edx'], [1863268627, 'ff5010', 'call', 'dword ptr [eax + 0x10]'], [1863268630, '85ff', 'test', 'edi, edi'], [1863268632, '740a', 'je', '0x6f0f3924'], [1863268634, '46', 'inc', 'esi'], [1863268635, '83fe40', 'cmp', 'esi, 0x40'], [1863268638, '7604', 'jbe', '0x6f0f3924'], [1863268640, 'ffd7', 'call', 'edi'], [1863268642, '33f6', 'xor', 'esi, esi'], [1863268644, '8b4b58', 'mov', 'ecx, dword ptr [ebx + 0x58]'], [1863268647, '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'], [1863268650, '85c9', 'test', 'ecx, ecx'], [1863268652, '75e2', 'jne', '0x6f0f3910'], [1863268654, '5f', 'pop', 'edi'], [1863268655, '5e', 'pop', 'esi'], [1863268656, '5b', 'pop', 'ebx'], [1863268657, '5d', 'pop', 'ebp'], [1863268658, 'c20400', 'ret', '4']]
CEN_D = {'e8': ['0x6f0f2454'], 'e9': [], 'dw': []}
BODY_E = {'start': '6f109f60', 'iend': '6f109f89', 'size': 41, 'count': 13, 'kind': 'ret_cc7', 'pre_cc': 6, 'sha256': '360d064f47ffd7e95980e0bf993b29012f8ebb52b6c99de425fc953bae0ee8b0', 'masked': '8ced1eef002b8abd88e1ef9a8007e44d2823527a3b979330e21c510b6585f407', 'pushes': [['6f109f60', 'ebp'], ['6f109f63', 'esi'], ['6f109f64', 'dword ptr [ebp + 8]']]}
SEQ_E = [[1863360352, '55', 'push', 'ebp'], [1863360353, '8bec', 'mov', 'ebp, esp'], [1863360355, '56', 'push', 'esi'], [1863360356, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863360359, '8bf1', 'mov', 'esi, ecx'], [1863360361, 'e882d70900', 'call', '0x6f1a76f0'], [1863360366, 'a1d481bb6f', 'mov', 'eax, dword ptr [0x6fbb81d4]'], [1863360371, '894644', 'mov', 'dword ptr [esi + 0x44], eax'], [1863360374, 'c74648ffffffff', 'mov', 'dword ptr [esi + 0x48], 0xffffffff'], [1863360381, 'c7464c00000000', 'mov', 'dword ptr [esi + 0x4c], 0'], [1863360388, '5e', 'pop', 'esi'], [1863360389, '5d', 'pop', 'ebp'], [1863360390, 'c20400', 'ret', '4']]
CEN_E = {'e8': ['0x6f0f2359', '0x6f0f2389', '0x6f10b409', '0x6f10b44e', '0x6f10d0a9', '0x6f10d0db', '0x6f10d6a9', '0x6f10d97b', '0x6f10d9bb', '0x6f10da0b', '0x6f11dcb9'], 'e9': [], 'dw': ["('.rdata',0x6f9527d4)"]}
BODY_F = {'start': '6f0f3180', 'iend': '6f0f31a0', 'size': 32, 'count': 13, 'kind': 'ret_seamless_prologue', 'pre_cc': 0, 'sha256': 'd823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1', 'masked': 'd823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1', 'pushes': [['6f0f3180', 'ebp']]}
SEQ_F = [[1863266688, '55', 'push', 'ebp'], [1863266689, '8bec', 'mov', 'ebp, esp'], [1863266691, '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'], [1863266694, '894a04', 'mov', 'dword ptr [edx + 4], ecx'], [1863266697, '8b4108', 'mov', 'eax, dword ptr [ecx + 8]'], [1863266700, '894208', 'mov', 'dword ptr [edx + 8], eax'], [1863266703, '8b4108', 'mov', 'eax, dword ptr [ecx + 8]'], [1863266706, '85c0', 'test', 'eax, eax'], [1863266708, '7403', 'je', '0x6f0f3199'], [1863266710, '895004', 'mov', 'dword ptr [eax + 4], edx'], [1863266713, '895108', 'mov', 'dword ptr [ecx + 8], edx'], [1863266716, '5d', 'pop', 'ebp'], [1863266717, 'c20400', 'ret', '4']]
CEN_F = {'e8': ['0x6f0f239b', '0x6f0f2ba9'], 'e9': [], 'dw': []}
BODY_G = {'start': '6f105f10', 'iend': '6f105f3b', 'size': 43, 'count': 18, 'kind': 'ret_cc5', 'pre_cc': 15, 'sha256': '9693bf1d9506932ed57f6899fb45f7d5023b94ba7d6e3ed88ade7f0941abcf04', 'masked': 'e03dd4e7469d70b439c4313991c66137b94364b33040c9c5812684d90e37f100', 'pushes': [['6f105f10', 'ebp'], ['6f105f13', 'esi'], ['6f105f25', '0'], ['6f105f27', '-1'], ['6f105f29', '0x6f950b70'], ['6f105f2e', 'esi']]}
SEQ_G = [[1863343888, '55', 'push', 'ebp'], [1863343889, '8bec', 'mov', 'ebp, esp'], [1863343891, '56', 'push', 'esi'], [1863343892, '8bf1', 'mov', 'esi, ecx'], [1863343894, 'e8b5100a00', 'call', '0x6f1a6fd0'], [1863343899, 'f6450801', 'test', 'byte ptr [ebp + 8], 1'], [1863343903, '7413', 'je', '0x6f105f34'], [1863343905, '85f6', 'test', 'esi, esi'], [1863343907, '740f', 'je', '0x6f105f34'], [1863343909, '6a00', 'push', '0'], [1863343911, '6aff', 'push', '-1'], [1863343913, '68700b956f', 'push', '0x6f950b70'], [1863343918, '56', 'push', 'esi'], [1863343919, 'e89aa60100', 'call', '0x6f1205ce'], [1863343924, '8bc6', 'mov', 'eax, esi'], [1863343926, '5e', 'pop', 'esi'], [1863343927, '5d', 'pop', 'ebp'], [1863343928, 'c20400', 'ret', '4']]
CEN_G = {'e8': [], 'e9': [], 'dw': ["('.rdata',0x6f960f54)"]}

HOST_C2 = {'start': '0x6f0f3420', 'iend': '0x6f0f3436', 'size': 22, 'count': 9, 'kind': 'ret_cc10', 'sha256': '9bc82938307b4bc4e44797bdec11c7be59647d9ad28bdaf94aa1f4d0efd5b477'}
SEQ_HOST_C2 = [[1863267360, '8b411c', 'mov', 'eax, dword ptr [ecx + 0x1c]'], [1863267363, '85c0', 'test', 'eax, eax'], [1863267365, '7506', 'jne', '0x6f0f342d'], [1863267367, 'b801000000', 'mov', 'eax, 1'], [1863267372, 'c3', 'ret', ''], [1863267373, '50', 'push', 'eax'], [1863267374, '6a00', 'push', '0'], [1863267376, 'e88bffffff', 'call', '0x6f0f33c0'], [1863267381, 'c3', 'ret', '']]
HOST_F2_EXT = {'start': '0x6f0f2b80', 'iend': '0x6f0f2bb3', 'size': 51, 'count': 16, 'kind': 'ret_cc13'}
PAD_F = {'start': '0x6f0f31a0', 'iend': '0x6f0f31ac', 'size': 12, 'count': 5, 'kind': 'jmp_tail_cc4', 'seq': [[1863266720, '55', 'push', 'ebp'], [1863266721, '8bec', 'mov', 'ebp, esp'], [1863266723, '83c150', 'add', 'ecx, 0x50'], [1863266726, '5d', 'pop', 'ebp'], [1863266727, 'e9b4ffffff', 'jmp', '0x6f0f3160']]}
G_NEXT_SEQ = [[1863343936, '55', 'push', 'ebp'], [1863343937, '8bec', 'mov', 'ebp, esp'], [1863343939, '56', 'push', 'esi'], [1863343940, '8bf1', 'mov', 'esi, ecx'], [1863343942, 'e885100a00', 'call', '0x6f1a6fd0'], [1863343947, 'f6450801', 'test', 'byte ptr [ebp + 8], 1'], [1863343951, '7413', 'je', '0x6f105f64'], [1863343953, '85f6', 'test', 'esi, esi'], [1863343955, '740f', 'je', '0x6f105f64'], [1863343957, '6a00', 'push', '0'], [1863343959, '6aff', 'push', '-1'], [1863343961, '68700b956f', 'push', '0x6f950b70'], [1863343966, '56', 'push', 'esi'], [1863343967, 'e86aa60100', 'call', '0x6f1205ce'], [1863343972, '8bc6', 'mov', 'eax, esi'], [1863343974, '5e', 'pop', 'esi'], [1863343975, '5d', 'pop', 'ebp'], [1863343976, 'c20400', 'ret', '4']]
G_CAL6FD0 = {'start': '0x6f1a6fd0', 'iend': '0x6f1a6fe6', 'size': 22, 'count': 7, 'kind': 'ret_cc10', 'seq': [[1864003536, '56', 'push', 'esi'], [1864003537, '8bf1', 'mov', 'esi, ecx'], [1864003539, 'c706f84d966f', 'mov', 'dword ptr [esi], 0x6f964df8'], [1864003545, 'e812030000', 'call', '0x6f1a72f0'], [1864003550, 'c7065821956f', 'mov', 'dword ptr [esi], 0x6f952158'], [1864003556, '5e', 'pop', 'esi'], [1864003557, 'c3', 'ret', '']], 'sha256': 'c6aab43a4af8175e33841aa1b257af3e8c1d8f7eea94d5568662ad68d8cc8e11'}
E_CAL76F0 = {'start': '0x6f1a76f0', 'size': 153, 'count': 63, 'kind': 'ret_cc7', 'head8': '558bec56578b7d08', 'sha256': '01b79beeae2f46a1cb5e3493c593724080d6be836bf47a5131d6488284cc5be4'}
G_CAL05CE = {'start': '0x6f1205ce', 'size': 408, 'count': 70, 'kind': 'ret_cc10', 'head8': 'ff25c8e5946fff25', 'sha256': '3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f'}
VT_PIN = {'base': '0x6f9527c8', 'col': '0x6fa6c42c', 'td': '0x6fb7ad88', 'slots': {'-2': '0x5d75', '-1': '0x6fa6c42c', '0': '0x6f03a930', '1': '0x6f03a510', '2': '0x6f03a060', '3': '0x6f109f60', '4': '0x6f109f90', '5': '0x6f03a750', '6': '0x6f03a830', '7': '0x6f03a970', '8': '0x6f03a450', '9': '0x6f10a610'}}
HOSTS_PIN = [{'start': '0x6f0f2350', 'iend': '0x6f0f237b', 'size': 43, 'count': 17, 'kind': 'ret_cc5', 'head8': '558bec57ff75088b'}, {'start': '0x6f0f2380', 'iend': '0x6f0f23a5', 'size': 37, 'count': 13, 'kind': 'ret_cc11', 'head8': '558bec56ff75088b'}, {'start': '0x6f10b400', 'iend': '0x6f10b43d', 'size': 61, 'count': 19, 'kind': 'ret_cc3', 'head8': '558bec57ff75088b'}, {'start': '0x6f10b440', 'iend': '0x6f10b486', 'size': 70, 'count': 27, 'kind': 'ret_cc10', 'head8': '558bec83ec08568b'}, {'start': '0x6f10d0a0', 'iend': '0x6f10d0c5', 'size': 37, 'count': 13, 'kind': 'ret_cc11', 'head8': '558bec57ff75088b'}, {'start': '0x6f10d0d0', 'iend': '0x6f10d121', 'size': 81, 'count': 28, 'kind': 'ret_cc15', 'head8': '558bec568b750857'}, {'start': '0x6f10d6a0', 'iend': '0x6f10d6ba', 'size': 26, 'count': 11, 'kind': 'ret_cc6', 'head8': '558bec56ff75088b'}, {'start': '0x6f10d970', 'iend': '0x6f10d9ab', 'size': 59, 'count': 23, 'kind': 'ret_cc5', 'head8': '558bec568b750857'}, {'start': '0x6f10d9b0', 'iend': '0x6f10d9fc', 'size': 76, 'count': 27, 'kind': 'ret_cc4', 'head8': '558bec568b750857'}, {'start': '0x6f10da00', 'iend': '0x6f10da36', 'size': 54, 'count': 21, 'kind': 'ret_cc10', 'head8': '558bec568b750857'}, {'start': '0x6f11dcb0', 'iend': '0x6f11dcca', 'size': 26, 'count': 10, 'kind': 'ret_cc6', 'head8': '558bec56ff75088b'}]


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..111 PIN 链 import"
         "（23b0 宿主锚/2d30 直呼对/B33C0/ANCHORPIN）复用零手抄")

    # ---- S1 体 C extent＋轮 111 OUT_B 第三站 callee 形 live join ----
    fc = R96.body_facts(C_VA)
    chk((fc["start"], fc["iend"], fc["size"], fc["count"], fc["kind"], fc["pre_cc"]) ==
        (C_VA, int(BODY_C["iend"], 16), BODY_C["size"], BODY_C["count"],
         BODY_C["kind"], BODY_C["pre_cc"]), "S1 extent PIN")
    chk(fc["sha256"] == BODY_C["sha256"], "S1 body sha")
    ent = P111.OUT_B[2]  # 轮 111 体 B 出站第三站 0x6f0f2e0c call 0x6f0f33c0
    chk(ent["site"] == "6f0f2e0c" and ent["target"] == "0x6f0f33c0", "S1 round-111 station")
    chk((fc["size"], fc["count"], fc["kind"]) == (ent["callee"]["size"], ent["callee"]["count"],
                                                  ent["callee"]["kind"]),
        "S1 round-111 callee shape live join")
    chk(ent["callee"]["ret_site"] == "6f0f3419" and ent["callee"]["ret_hex"] == "c20800"
        and ent["callee"]["ret_op"] == "8", "S1 round-111 ret 8 anchor")
    emit("[S1] 体 C 0x6f0f33c0 own-body extent PIN＝[6f0f33c0,6f0f341c) 92B/41 ret_cc4 pre_cc7"
         " sha 0b71b0e70497be49705ed4e33b98efc6ae3a45cc22ca634e33b5fea65dabd196＝预壁 cc7／后壁 cc4（次体 0x6f0f3420·S3）＝轮 111 OUT_B 第三站"
         "（0x6f0f2e0c call·92B/41 ret_cc4 ret 8 ret_site 6f0f3419）live join 零重证")

    # ---- S2 体 C SEQ＋机械解 ----
    got_c = [[a, h, m, o] for a, h, m, o in fc["seq"]]
    chk(got_c == SEQ_C, "S2 seq rows equality (%d)" % len(got_c))
    idx = dict(enumerate(fc["seq"]))
    chk(idx[3][2:] == ("mov", "ebx, ecx"), "S2 i3 ebx=this")
    chk(idx[5][2:] == ("mov", "edi, dword ptr [ebp + 8]"), "S2 i5 edi=start arg")
    chk(idx[6][2:] == ("mov", "edx, dword ptr [ebx + 0x1c]"), "S2 i6 edx=cap field")
    chk(idx[10][2:] == ("xor", "eax, eax"), "S2 i10 early-zero")
    chk(idx[13][2:] == ("ret", "8"), "S2 i13 ret 8 early")
    chk(idx[15][2:] == ("mov", "esi, dword ptr [ebp + 0xc]"), "S2 i15 esi=count arg")
    chk(idx[20][2:] == ("sub", "esi, edi"), "S2 i20 count clamp")
    chk(idx[24][2:] == ("mov", "ecx, dword ptr [ebx + 0xc]"), "S2 i24 ecx=base field")
    chk(idx[32][2] == "call" and idx[32][3] == "dword ptr [0x6f94e46c]", "S2 i32 IAT call")
    chk(idx[34][2:] == ("sub", "dword ptr [ebx + 0x1c], esi"), "S2 i34 cap decrement")
    chk(idx[35][2:] == ("mov", "eax, 1"), "S2 i35 eax=1")
    chk(idx[40][2:] == ("ret", "8"), "S2 i40 ret 8")
    chk(masked(fc) == BODY_C["masked"], "S2 masked sha")
    got_pushes = [["%08x" % a, o] for a, h, m, o in fc["seq"] if m == "push"]
    chk(got_pushes == BODY_C["pushes"], "S2 push order")
    emit("[S2] 体 C 0x6f0f33c0 全 41 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(fc["seq"])))
    emit("[S2b] 机械解＝签名 thiscall 双参 (ecx=this→ebx,[ebp+8]=start→edi,[ebp+0xc]=count)"
         "·ret 8＝**数组段删除/收缩原语形**：i6 [ebx+0x1c]=容量域→i7/i8 start≥容量 jb 早退臂"
         "（i9-i13 pop edi/xor eax,eax/pop ebx/pop ebp/ret 8＝返 0）→i15 [ebp+0xc]=count→"
         "i16/i17/i18 start+count≤容量 jbe 直落→i19/i20 clamp esi=edx-edi（count 截断到容量"
         "尾）→i21/i22 edx=(cap-start)-clamped=尾部剩余元素数→i23 je 跳过搬移（尾部 0）→"
         "i24 [ebx+0xc]=数组基域→i25/i26 push 尾部剩余×4 字节→i27-i29 push dst=base+"
         "(start+count)×4→i30/i31 push src=base+start×4→i32 **call dword ptr [0x6f94e46c]"
         "＝IAT MSVCR120.dll!memmove 机读（PE 导入表走链 thunk #84·本窗新机读）**＝"
         "memmove(src,dst,size) 三参 cdecl 形→i33 add esp,0xc 清栈→i34 **[ebx+0x1c]-=esi"
         "＝容量域扣减 clamped_count**→i35 mov eax,1 返 1→i36-i40 pop esi/pop edi/pop ebx/"
         "pop ebp/ret 8＝轮 111 体 B 出口 call 0x6f0f33c0(edi+0x58,0,count) 形逐位 join＝"
         "清空 [0,count) 段调用形＝与轮 106 B 0x6f035cc0 数组段删除原语同族形（收尾族双原语）"
         "＝masked sha fc9801ac1b67a9ba1b249c0b12f367d70105a03cbdf63f5d7766bca931f427c3＝push 序 {ebp/ebx/edi/size/dst/src}")
    emit("[S2m] masked sha fc9801ac1b67a9ba1b249c0b12f367d70105a03cbdf63f5d7766bca931f427c3")

    # ---- S3 体 C census＋第二站宿主 ----
    e8c, e9c, dwc = R96.callers_of(C_VA)
    got_e8 = ["0x%x" % x for x in e8c]
    got_e9 = ["0x%x" % x for x in e9c]
    got_dw = ["(%s,0x%x)" % (s, v) for s, v in dwc]
    chk(got_e8 == CEN_C["e8"], "S3 e8 stations (%r)" % (got_e8,))
    chk(got_e9 == CEN_C["e9"] and got_dw == CEN_C["dw"], "S3 e9/dw zero")
    chk(sorted(got_e8) == sorted(["0x" + x for x in P111.B33C0["e8"]]),
        "S3 round-111 B33C0 two-station live join")
    fh2 = R96.body_facts(0x6F0F3420)
    got_h2 = [[a, h, m, o] for a, h, m, o in fh2["seq"]]
    chk(got_h2 == SEQ_HOST_C2, "S3 host2 seq equality")
    chk((fh2["size"], fh2["count"], fh2["kind"]) == (HOST_C2["size"], HOST_C2["count"],
                                                     HOST_C2["kind"]), "S3 host2 extent")
    chk(site_aligned(fh2, 0x6F0F3430), "S3 host2 station aligned")
    emit("[S3] 体 C census 三通道＝**E8 恰 2＝{0x6f0f2e0c（轮 111 体 B 尾站既档 join）,"
         "0x6f0f3430（轮 111 B33C0 PIN 既钉第二站）}** live join/E9=0/dw=0＝第二站宿主＝"
         "**0x6f0f3420 薄壳清空包装体 22B/9 ret_cc10**（mov eax,[ecx+0x1c] 容量读/test eax/"
         "jne→容量 0 臂 mov eax,1/ret＝返 1 空；容量非零臂 push eax/push 0/call 0x6f0f33c0/"
         "ret＝**thiscall (this,0,cap) 全段清空包装形**·全 SEQ 逐位对拍＋站对齐）＝体 C 上游"
         "双通道＝{walk_reverse 出口（容器清段）＋薄壳清空包装（全段清空）}")

    # ---- S4 体 D extent＋轮 111 OUT_D 第一站 callee 形 live join ----
    fd = R96.body_facts(D_VA)
    chk((fd["start"], fd["iend"], fd["size"], fd["count"], fd["kind"], fd["pre_cc"]) ==
        (D_VA, int(BODY_D["iend"], 16), BODY_D["size"], BODY_D["count"],
         BODY_D["kind"], BODY_D["pre_cc"]), "S4 extent PIN")
    chk(fd["sha256"] == BODY_D["sha256"], "S4 body sha")
    ent = P111.OUT_D[0]  # 轮 111 ④体出站第一站 0x6f0f2454 call 0x6f0f38f0
    chk(ent["site"] == "6f0f2454" and ent["target"] == "0x6f0f38f0", "S4 round-111 station")
    chk((fd["size"], fd["count"], fd["kind"]) == (ent["callee"]["size"], ent["callee"]["count"],
                                                  ent["callee"]["kind"]),
        "S4 round-111 callee shape live join")
    chk(ent["callee"]["ret_site"] == "6f0f3932" and ent["callee"]["ret_hex"] == "c20400"
        and ent["callee"]["ret_op"] == "4", "S4 round-111 ret 4 anchor")
    emit("[S4] 体 D 0x6f0f38f0 own-body extent PIN＝[6f0f38f0,6f0f3935) 69B/35 ret_cc11"
         " pre_cc15 sha 1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417＝轮 111 OUT_D 第一站（0x6f0f2454 call·69B/35 ret_cc11"
         " ret 4 ret_site 6f0f3932）live join 零重证")

    # ---- S5 体 D SEQ＋机械解＋census ----
    got_d = [[a, h, m, o] for a, h, m, o in fd["seq"]]
    chk(got_d == SEQ_D, "S5 seq rows equality (%d)" % len(got_d))
    idx = dict(enumerate(fd["seq"]))
    chk(idx[2][2:] == ("mov", "edx, dword ptr [ebp + 8]"), "S5 i2 edx=arg")
    chk(idx[9][2:] == ("test", "edx, edx"), "S5 i9 arg null gate")
    chk(idx[11][2:] == ("mov", "edi, dword ptr [edx + 0x24]"), "S5 i11 edi=[arg+0x24]")
    chk(idx[12][2:] == ("mov", "ecx, dword ptr [ebx + 0x58]"), "S5 i12 ecx=[this+0x58]")
    chk(idx[16][2:] == ("mov", "eax, dword ptr [ecx]"), "S5 i16 eax=node vt")
    chk(idx[18][2] == "call" and idx[18][3] == "dword ptr [eax + 0x10]", "S5 i18 slot4 vcall")
    chk(idx[22][2:] == ("cmp", "esi, 0x40"), "S5 i22 throttle cmp 0x40")
    chk(idx[24] == (0x6F0F3920, "ffd7", "call", "edi"), "S5 i24 call edi throttle")
    chk(idx[29][2:] == ("jne", "0x6f0f3910"), "S5 i29 reloop")
    chk(idx[34][2:] == ("ret", "4"), "S5 i34 ret 4")
    chk(masked(fd) == fd["sha256"], "S5 masked==sha zero-abs zero-e8 form")
    e8d, e9d, dwd = R96.callers_of(D_VA)
    chk(["0x%x" % x for x in e8d] == CEN_D["e8"] == ["0x6f0f2454"], "S5 e8 sole station")
    chk(["0x%x" % x for x in e9d] == CEN_D["e9"] and
        ["(%s,0x%x)" % (s, v) for s, v in dwd] == CEN_D["dw"], "S5 e9/dw zero")
    emit("[S5] 体 D 0x6f0f38f0 全 35 条逐句＋机械解＝签名 thiscall 双参 (ecx=this→ebx,"
         "[ebp+8]=arg→edx)·ret 4＝**通知广播遍历形**：i9/i10 arg 非零门→i11 **edi=[edx+0x24]"
         " 域读（节流回调载体·域语义 UNPROVEN＝注册域窗沿留）**→i12-i14 [ebx+0x58] 链头空门→"
         "循环 @0x6f0f3910 {i16 eax=[ecx]=结点 vt→i17 push edx（arg 每结点重入栈）→i18 "
         "**call dword ptr [eax+0x10]＝slot4(+0x10) 签名同形逐结点虚调（与体 B/2d30 族同槽"
         "位形）**→i19-i23 edi 非零门＋inc esi＋cmp esi,0x40 **jbe 节流门（第 0x41 次触发）**"
         "→i24 **call edi＝[arg+0x24] 载体无参调用（节流到达时）**→i25 esi 清零}→i26-i29 "
         "{[ebx+0x58] 链头重读＋[ebp+8] arg 重读/test/jne 回环}＝**重读形循环（虚调中结点"
         "被摘除安全形）**→i30-i34 pop edi/pop esi/pop ebx/pop ebp/ret 4＝census 三通道＝"
         "**E8 恰 1＝0x6f0f2454（轮 111 ④体 0x6f0f2420 i17 站既档 join）＝唯一静态 caller**"
         "/E9=0/dw=0＝masked==body sha（体内零 e8/零绝对址＝纯间接体）＝上游唯一钉＝"
         "0x6f0f2420（CRlAgentDef slot4 虚方法）→0x6f0f38f0（广播遍历）")
    emit("[S5m] masked sha（==body sha·纯间接体）1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417")

    # ---- S6 体 E extent＋轮 111 OUT_E 第一站 callee 形 live join ----
    fe = R96.body_facts(E_VA)
    chk((fe["start"], fe["iend"], fe["size"], fe["count"], fe["kind"], fe["pre_cc"]) ==
        (E_VA, int(BODY_E["iend"], 16), BODY_E["size"], BODY_E["count"],
         BODY_E["kind"], BODY_E["pre_cc"]), "S6 extent PIN")
    chk(fe["sha256"] == BODY_E["sha256"], "S6 body sha")
    ent = P111.OUT_E[0]  # 轮 111 ⑤体出站第一站 0x6f0f2389 call 0x6f109f60
    chk(ent["site"] == "6f0f2389" and ent["target"] == "0x6f109f60", "S6 round-111 station")
    chk((fe["size"], fe["count"], fe["kind"]) == (ent["callee"]["size"], ent["callee"]["count"],
                                                  ent["callee"]["kind"]),
        "S6 round-111 callee shape live join")
    chk(ent["callee"]["ret_site"] == "6f109f86" and ent["callee"]["ret_hex"] == "c20400",
        "S6 round-111 ret anchor")
    emit("[S6] 体 E 0x6f109f60 own-body extent PIN＝[6f109f60,6f109f89) 41B/13 ret_cc7"
         " pre_cc6 sha 360d064f47ffd7e95980e0bf993b29012f8ebb52b6c99de425fc953bae0ee8b0＝轮 111 OUT_E 第一站（0x6f0f2389 call·41B/13 ret_cc7 ret 4"
         " ret_site 6f109f86）live join 零重证")

    # ---- S7 体 E SEQ＋机械解 ----
    got_e = [[a, h, m, o] for a, h, m, o in fe["seq"]]
    chk(got_e == SEQ_E, "S7 seq rows equality (%d)" % len(got_e))
    idx = dict(enumerate(fe["seq"]))
    chk(idx[3][2:] == ("push", "dword ptr [ebp + 8]"), "S7 i3 push arg")
    chk(idx[5][2:] == ("call", "0x6f1a76f0"), "S7 i5 call pre")
    chk(idx[6][2:] == ("mov", "eax, dword ptr [0x6fbb81d4]"), "S7 i6 global read")
    chk(idx[7][2:] == ("mov", "dword ptr [esi + 0x44], eax"), "S7 i7 +0x44 store")
    chk(idx[8][2:] == ("mov", "dword ptr [esi + 0x48], 0xffffffff"), "S7 i8 +0x48=-1")
    chk(idx[9][2:] == ("mov", "dword ptr [esi + 0x4c], 0"), "S7 i9 +0x4c=0")
    chk(masked(fe) == BODY_E["masked"], "S7 masked sha")
    got_pushes = [["%08x" % a, o] for a, h, m, o in fe["seq"] if m == "push"]
    chk(got_pushes == BODY_E["pushes"], "S7 push order")
    fe76 = R96.body_facts(0x6F1A76F0)
    chk((fe76["size"], fe76["count"], fe76["kind"], fe76["sha256"]) ==
        (E_CAL76F0["size"], E_CAL76F0["count"], E_CAL76F0["kind"], E_CAL76F0["sha256"]),
        "S7 pre-callee extent")
    emit("[S7] 体 E 0x6f109f60 全 13 条逐句＋机械解＝签名 thiscall 单参 (ecx=this→esi,"
         "[ebp+8]=arg)·ret 4＝**会话收尾重置形**：i3 push [ebp+8]→i5 **call 0x6f1a76f0"
         "（前置单参调用·callee extent 本窗新登记 153B/63 ret_cc7 head8 558bec56578b7d08·own-body 逐句沿留另刀）**"
         "→i6 **mov eax,[0x6fbb81d4] 全域读**→i7 **[esi+0x44]=eax**→i8 **[esi+0x48]="
         "0xffffffff**→i9 **[esi+0x4c]=0**＝三域重置 {+0x44←[0x6fbb81d4]（全域读·值语义"
         " UNPROVEN 注册域窗沿留·与 battle 域 SetLife 值源同址异域如实注记）/＋0x48=-1/"
         "＋0x4c=0}→i10-i12 pop esi/pop ebp/ret 4＝0x6f109 系收尾族形（轮 111 ⑤面既载"
         " 0x6f109f90 同址族兄弟体·S8 slot4 join）＝masked sha 8ced1eef002b8abd88e1ef9a8007e44d2823527a3b979330e21c510b6585f407＝push 序 "
         "{ebp/esi/[ebp+8]}")

    # ---- S8 体 E census＋虚表解码＋宿主谱 ----
    e8e, e9e, dwe = R96.callers_of(E_VA)
    chk(["0x%x" % x for x in e8e] == CEN_E["e8"], "S8 e8 stations 11")
    chk(["0x%x" % x for x in e9e] == CEN_E["e9"] == [], "S8 e9 zero")
    chk(["('%s',0x%x)" % (s, v) for s, v in dwe] == CEN_E["dw"],
        "S8 dw sole")
    slot_val = struct.unpack("<I", rb(0x6F9527D4, 4))[0]
    chk(slot_val == E_VA, "S8 slot value join")
    col = struct.unpack("<I", rb(0x6F9527C4, 4))[0]
    td = struct.unpack("<I", rb(col + 0xC, 4))[0]
    chk(col == int(VT_PIN["col"], 16) and td == int(VT_PIN["td"], 16), "S8 COL/TD walk")
    nm = rb(td + 8, 64).split(b"\x00")[0].decode("ascii", "replace")
    chk(nm == ".?AVCPrRelation@NIpse@@", "S8 TD name (%r)" % nm)
    slot4 = struct.unpack("<I", rb(0x6F9527D8, 4))[0]
    chk(slot4 == 0x6F109F90, "S8 slot4 value")
    ent9 = P110.CALLEES["6f109f90"]
    chk((ent9["size"], ent9["count"], ent9["kind"]) == (82, 24, "ret_cc14"),
        "S8 slot4 body round-110 CALLEES live join")
    hrecs = []
    for h0 in (0x6F0F2350, 0x6F0F2380, 0x6F10B400, 0x6F10B440, 0x6F10D0A0, 0x6F10D0D0,
               0x6F10D6A0, 0x6F10D970, 0x6F10D9B0, 0x6F10DA00, 0x6F11DCB0):
        hf = R96.body_facts(h0)
        hrecs.append([hex(hf["start"]), hf["size"], hf["count"], hf["kind"]])
    exp = [[h["start"], h["size"], h["count"], h["kind"]] for h in HOSTS_PIN]
    chk(hrecs == exp, "S8 host ledger extents")
    emit("[S8] 体 E census 三通道＝**E8 恰 11 站** {0x6f0f2359∈0x6f0f2350（轮 110 既钉 "
         "CRlAgentDef slot3 虚方法体·站域零重证）/0x6f0f2389∈0x6f0f2380（轮 111 ⑤体既档 "
         "join）/0x6f10b409∈0x6f10b400/0x6f10b44e∈0x6f10b440/0x6f10d0a9∈0x6f10d0a0/"
         "0x6f10d0db∈0x6f10d0d0/0x6f10d6a9∈0x6f10d6a0/0x6f10d97b∈0x6f10d970/0x6f10d9bb∈"
         "0x6f10d9b0/0x6f10da0b∈0x6f10da00/0x6f11dcb9∈0x6f11dcb0}＝**11 宿主谱 extent 全钉**"
         "（0x6f10b/d 段九宿主＋0x6f11dcb0 一宿主·head8 全 558bec 帧序族形）/E9=0/**dw 恰 1＝"
         "0x6f9527d4**＝**虚表挂载实锤＝CPrRelation@NIpse vt [0x6f9527c8,…) 走链解码＝COL "
         "0x6fa6c42c/TD 0x6fb7ad88 .?AVCPrRelation@NIpse@@ 机读＝slot3(+0xc)=0x6f109f60·"
         "slot4(+0x10)=0x6f109f90＝**slot3/4 成对谱族第三例**（CRlAgentDef 0x6f960e34/"
         "CLinkedList 0x6f960f8c/CPrRelation 0x6f9527c8 三表同构·slot0/1/2 {0x6f03a930,"
         "0x6f03a510,0x6f03a060} 差异族谱如实）＝**slot4 体 0x6f109f90＝轮 110 CALLEES 形"
         "机锚（82B/24 ret_cc14）既档 live join 零重证**＝体 E＝CPrRelation vt slot3 虚方法"
         "（运行期虚调入口·静态 11 站谱全直呼形）")

    # ---- S9 体 F extent＋轮 111 OUT_E 第二站 callee 形 live join ----
    ff = R96.body_facts(F_VA)
    chk((ff["start"], ff["iend"], ff["size"], ff["count"], ff["kind"], ff["pre_cc"]) ==
        (F_VA, int(BODY_F["iend"], 16), BODY_F["size"], BODY_F["count"],
         BODY_F["kind"], BODY_F["pre_cc"]), "S9 extent PIN")
    chk(ff["sha256"] == BODY_F["sha256"], "S9 body sha")
    ent = P111.OUT_E[1]  # 轮 111 ⑤体出站第二站 0x6f0f239b call 0x6f0f3180
    chk(ent["site"] == "6f0f239b" and ent["target"] == "0x6f0f3180", "S9 round-111 station")
    chk((ff["size"], ff["count"], ff["kind"]) == (ent["callee"]["size"], ent["callee"]["count"],
                                                  ent["callee"]["kind"]),
        "S9 round-111 callee shape live join")
    chk(ent["callee"]["ret_site"] == "6f0f319d", "S9 round-111 ret anchor")
    emit("[S9] 体 F 0x6f0f3180 own-body extent PIN＝[6f0f3180,6f0f31a0) 32B/13"
         " ret_seamless_prologue pre_cc=0（前体紧邻零垫无缝形）sha d823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1＝轮 111 OUT_E"
         " 第二站（0x6f0f239b call·32B/13 seamless ret 4 ret_site 6f0f319d）live join 零重证")

    # ---- S10 体 F SEQ＋机械解＋census＋+0x50 垫 ----
    got_f = [[a, h, m, o] for a, h, m, o in ff["seq"]]
    chk(got_f == SEQ_F, "S10 seq rows equality (%d)" % len(got_f))
    idx = dict(enumerate(ff["seq"]))
    chk(idx[2][2:] == ("mov", "edx, dword ptr [ebp + 8]"), "S10 i2 edx=node")
    chk(idx[3][2:] == ("mov", "dword ptr [edx + 4], ecx"), "S10 i3 node+4=链头")
    chk(idx[4][2:] == ("mov", "eax, dword ptr [ecx + 8]"), "S10 i4 eax=旧首")
    chk(idx[5][2:] == ("mov", "dword ptr [edx + 8], eax"), "S10 i5 node+8=旧首")
    chk(idx[9][2:] == ("mov", "dword ptr [eax + 4], edx"), "S10 i9 旧首+4=node")
    chk(idx[10][2:] == ("mov", "dword ptr [ecx + 8], edx"), "S10 i10 链头+8=node")
    chk(masked(ff) == ff["sha256"], "S10 masked==sha zero-abs form")
    e8f, e9f, dwf = R96.callers_of(F_VA)
    chk(["0x%x" % x for x in e8f] == CEN_F["e8"] == ["0x6f0f239b", "0x6f0f2ba9"],
        "S10 e8 two stations")
    chk(["0x%x" % x for x in e9f] == CEN_F["e9"] and
        ["(%s,0x%x)" % (s, v) for s, v in dwf] == CEN_F["dw"], "S10 e9/dw zero")
    ffh2 = R96.body_facts(0x6F0F2B80)
    chk((ffh2["size"], ffh2["count"], ffh2["kind"]) ==
        (HOST_F2_EXT["size"], HOST_F2_EXT["count"], HOST_F2_EXT["kind"]), "S10 host2 extent")
    chk(ffh2["sha256"] == hashlib.sha256(
        rb(0x6F0F2B80, ffh2["iend"] - 0x6F0F2B80)).hexdigest(), "S10 host2 sha self")
    chk(site_aligned(ffh2, 0x6F0F2BA9), "S10 host2 station aligned")
    fnext = R96.body_facts(0x6F0F31A0)
    got_pad = [[a, h, m, o] for a, h, m, o in fnext["seq"]]
    chk(got_pad == PAD_F["seq"], "S10 +0x50 pad seq")
    emit("[S10] 体 F 0x6f0f3180 全 13 条逐句＋机械解＝签名 thiscall 单参 (ecx=链头域,[ebp+8]="
         "node→edx)·ret 4＝**双链头插形**：i3 [edx+4]=ecx（node.prev=链头域）→i4/i5 "
         "[edx+8]=[ecx+8]（node.next=旧首）→i6-i8 旧首非零门→i9 [eax+4]=edx（旧首.prev=node）"
         "→i10 [ecx+8]=edx（链头.next=node）＝四站头插＝轮 108 mgr 单例 [0x6fbc5fb0]+0x25c "
         "域 thiscall 接收形（轮 111 ⑤体既钉 join）＝census 三通道＝**E8 恰 2＝{0x6f0f239b"
         "（轮 111 ⑤体 i9 站既档 join）,0x6f0f2ba9（新站）}**＝第二站宿主＝**0x6f0f2b80 "
         "51B/16 ret_cc13**（head8 558bec57ff75088b＝⑤体同模板族形·编排 {call 0x6f10a480→"
         "call 0x6f0f1eb0（lea edx,[edi+0x108] 双寄存参）→mgr 单例读→push edi→lea ecx,"
         "[ecx+0x25c]→call 0x6f0f3180}＝**与⑤体同编排形（edi/esi 域差·收尾注册对·extent＋"
         "站对齐本窗新钉·own-body 逐句沿留另刀）**＝E9=0/dw=0＝masked==body sha（体内零 e8/"
         "零绝对址）＝**次体 0x6f0f31a0＝+0x50 转发垫**（push ebp/mov ebp,esp/add ecx,0x50/"
         "pop ebp/jmp 0x6f0f3160＝this+0x50 直传 jmp_tail_cc4·靶 0x6f0f3160 extent 登记"
         "不展开·垫形＝轮 112 +0x40 转发垫同族）＝masked sha d823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1")
    emit("[S10m] masked sha（==body sha）d823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1")

    # ---- S11 体 G extent＋SEQ＋机械解＋census＋孪生 ----
    fg = R96.body_facts(G_VA)
    chk((fg["start"], fg["iend"], fg["size"], fg["count"], fg["kind"], fg["pre_cc"]) ==
        (G_VA, int(BODY_G["iend"], 16), BODY_G["size"], BODY_G["count"],
         BODY_G["kind"], BODY_G["pre_cc"]), "S11 extent PIN")
    chk(fg["sha256"] == BODY_G["sha256"], "S11 body sha")
    got_g = [[a, h, m, o] for a, h, m, o in fg["seq"]]
    chk(got_g == SEQ_G, "S11 seq rows equality (%d)" % len(got_g))
    idx = dict(enumerate(fg["seq"]))
    chk(idx[4][2:] == ("call", "0x6f1a6fd0"), "S11 i4 call dtor stub")
    chk(idx[5][2:] == ("test", "byte ptr [ebp + 8], 1"), "S11 i5 flags bit0 gate")
    chk(idx[7][2:] == ("test", "esi, esi"), "S11 i7 this null gate")
    chk(idx[11][2:] == ("push", "0x6f950b70"), "S11 i11 push str")
    chk(idx[13][2:] == ("call", "0x6f1205ce"), "S11 i13 call del")
    chk(idx[14][2:] == ("mov", "eax, esi"), "S11 i14 eax=this ret")
    chk(masked(fg) == BODY_G["masked"], "S11 masked sha")
    s = rb(0x6F950B70, 8)
    chk(s[:7] == b"delete\x00", "S11 delete cstr")
    gcal = R96.body_facts(0x6F1A6FD0)
    got6 = [[a, h, m, o] for a, h, m, o in gcal["seq"]]
    chk(got6 == G_CAL6FD0["seq"], "S11 dtor stub seq equality")
    gcal2 = R96.body_facts(0x6F1205CE)
    chk((gcal2["size"], gcal2["count"], gcal2["kind"], gcal2["sha256"]) ==
        (G_CAL05CE["size"], G_CAL05CE["count"], G_CAL05CE["kind"], G_CAL05CE["sha256"]),
        "S11 del-callee extent")
    chk(rb(0x6F1205CE, 6).hex() == "ff25c8e5946f", "S11 del-callee head ff25 IAT")
    gnext = R96.body_facts(0x6F105F40)
    gotn = [[a, h, m, o] for a, h, m, o in gnext["seq"]]
    chk(gotn == G_NEXT_SEQ, "S11 twin seq equality")
    e8g, e9g, dwg = R96.callers_of(G_VA)
    chk(["0x%x" % x for x in e8g] == CEN_G["e8"] == [], "S11 e8 zero")
    chk(["0x%x" % x for x in e9g] == CEN_G["e9"] == [], "S11 e9 zero")
    chk(["('%s',0x%x)" % (s2, v) for s2, v in dwg] == CEN_G["dw"],
        "S11 dw sole")
    ar = dict((p[0], p[1]) for p in P111.ANCHORPIN["anchor_region"])
    chk(ar.get("6f960f54") == "6f105f10", "S11 round-111 ANCHORPIN pair live join")
    emit("[S11] 体 G 0x6f105f10 own-body extent PIN＝[6f105f10,6f105f3b) 43B/18 ret_cc5"
         " pre_cc15 sha 9693bf1d9506932ed57f6899fb45f7d5023b94ba7d6e3ed88ade7f0941abcf04＝**边界收敛裁定＝walk 正常 ret_cc5 边界（轮 111 沿留⑨"
         "「若边界不收敛则如实登记不硬拆」条款·本面收敛成立＝逐句落档）**＝全 18 条逐句＋"
         "机械解＝签名 thiscall 双参 (ecx=this→esi,[ebp+8]=flags byte 测试)·ret 4＝"
         "**CDynTable<CSiRequest> 元素删除形**：i4 **call 0x6f1a6fd0（析构链桩 callee＝"
         "22B/7 裸 ret 全 SEQ 对拍＝{push esi/mov esi,ecx/[esi]=0x6f964df8（D2 vt 覆写）/"
         "call 0x6f1a72f0（extent 登记·沿留）/[esi]=0x6f952158（基类 vt 覆写）/pop esi/"
         "裸 ret}＝两段虚表覆写析构形）**→i5/i6 **flags bit0 门（test byte [ebp+8],1）**→"
         "i7/i8 this 非零门→i9-i13 {push 0/push -1/**push 0x6f950b70＝'delete' cstr 机读**/"
         "push esi→**call 0x6f1205ce（四参 (this,'delete',-1,0) 删除原语·callee extent "
         "408B/70 ret_cc10·head8 ff25c8e5946f＝ff25 [0x6f94e5c8]＝IAT Storm.dll!#403 机读"
         "（PE 导入表走链·本窗新机读）＝Storm 分配/释放族 #401/#403 同带序）**}→i14 "
         "mov eax,esi 返 this→i15-i17 pop esi/pop ebp/ret 4＝census 三通道＝E8=0/E9=0/"
         "**dw 恰 1＝0x6f960f54＝轮 111 ANCHORPIN 交错对 2 函数元素既钉 live join（地址→值"
         "对零漂移·COL 0x6fa7229c/TD 0x6fb7f378 CDynTable<CSiRequest> 归属承档）**＝零静态"
         "直呼零 E9＝唯一挂载通道＝交错对数组元素＝masked sha e03dd4e7469d70b439c4313991c66137b94364b33040c9c5812684d90e37f100＝**孪生体 "
         "0x6f105f40 43B/18 ret_cc5＝18 条 SEQ 逐位恒等对拍（唯 call 站偏移差 1 字节 "
         "e885/e8b5·同 callee 同常量同形＝交错对数组相邻函数元素同模板实锤）**")
    emit("[S11m] masked sha e03dd4e7469d70b439c4313991c66137b94364b33040c9c5812684d90e37f100")
    emit("[S11t] 孪生体 0x6f105f40 全 18 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(gnext["seq"])))

    emit("[沿留] ①0x6f1a76f0 own-body 逐句（E 体前置 153B/63 ret_cc7 head8 558bec56578b7d08"
         " sha 01b79beeae2f46a1cb5e3493c593724080d6be836bf47a5131d6488284cc5be4·本窗 extent 新登记）＝②0x6f1205ce own-body 逐句（G 体删除"
         "原语 408B/70 Storm!#403 包装·head ff25 机读既钉）＝③0x6f1a72f0 own-body（G 析构链"
         "桩 callee）＝④0x6f0f3160 own-body（+0x50 垫靶）＝⑤0x6f0f2b80/0x6f0f3420 两新站宿主"
         " own-body 逐句（extent＋站对齐本窗已钉）＝⑥[arg+0x24] 节流回调载体域语义＋"
         "[0x6fbb81d4] 全域读值语义＝注册域窗沿留＝⑦体 B 元素类运行期归属＝他机承原样＝⑧11 "
         "站谱宿主 own-body 逐句（0x6f10b/d 段九宿主＋0x6f11dcb0）＝按需域窗＝⑨运行期虚调"
         "分发通道＝他机承原样＝**轮 111 沿留⑨「0x6f0f33c0/0x6f0f38f0/0x6f109f60/0x6f0f3180/"
         "0x6f105f10 own-body」就此闭合（41＋35＋13＋13＋18＝100 条 SEQ＋census 三通道五体＋"
         "CPrRelation vt 走链解码＋IAT memmove/Storm!#403 两机读＋孪生恒等对拍落档不落码）**")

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
