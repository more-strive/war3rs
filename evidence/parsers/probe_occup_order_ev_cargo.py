#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_occup_order_ev_cargo.py — OCCUP-ORDER-EV 载货订单带中段三虚槽与占用进度数值源取证窗零桥探针。

面（render 台账 w44 第 109 轮；消费 R106 追记沿留②③＋e0264 增补八沿留②）：
  ② 'Adro' 能力类定谳＋订单带体 FUN_6f56feb0 中段三虚槽 vt+0x348／vt+0x3cc／vt+0x3d0
     逐槽体级（CAbility 族三槽普查＋被调体全转录＋订单带站级钉）。
  ③ FUN_6f043700 键 0xd01c1 消费方：布防包装→CAgentTimer::Start 节点字段→到期回调
     静态事件→五货运能力共享事件处理体分派→slot197 tick 体。
  ④ COccupUI slot28 FUN_6f3abb40 六重门＋子管理器 COccupGrid vt+0x18／vt+0x1c＋
     占用进度数值源（[Acar 实例+0x74] 写读站谱），与增补七 occup_update_ops 逐项对合。

运行：python -I evidence/parsers/probe_occup_order_ev_cargo.py [--write|--check]
摘要：evidence/summaries/occup-order-ev-cargo.txt（确定性双跑同哈希）。
反汇编全文：.local/occup-order-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'occup-order-ev-cargo.txt')
DISASM_DIR = os.path.join(ROOT, '.local', 'occup-order-ev')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

PASS = []
FAILS = []
SUM = []


def check(name, ok, detail=''):
    if ok:
        PASS.append(name)
    else:
        FAILS.append('%s %s' % (name, detail))


DATA = open(DLL, 'rb').read()
check('dll_sha256', hashlib.sha256(DATA).hexdigest() == DLL_SHA)

_e_lfanew = struct.unpack_from('<I', DATA, 0x3C)[0]
_nsec = struct.unpack_from('<H', DATA, _e_lfanew + 6)[0]
_optsz = struct.unpack_from('<H', DATA, _e_lfanew + 20)[0]
BASE = struct.unpack_from('<I', DATA, _e_lfanew + 24 + 28)[0]
_tbl = _e_lfanew + 24 + _optsz
SECS = []
for _i in range(_nsec):
    _s = DATA[_tbl + 40 * _i:_tbl + 40 * (_i + 1)]
    _name = _s[0:8].rstrip(b'\0').decode('ascii', 'replace')
    _vsize, _va, _rsize, _raw = struct.unpack_from('<IIII', _s, 8)
    SECS.append((_name, BASE + _va, _vsize, _raw, _rsize))

MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def sec_of(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + vsize:
            return name
    return '?'


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA %#x not in any section' % va)


def rd(va):
    return struct.unpack_from('<I', DATA, va2off(va))[0]


def f32(va):
    return struct.unpack_from('<f', DATA, va2off(va))[0]


def bytes_at(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def cstr(va, cap=96):
    o = va2off(va)
    return DATA[o:o + cap].split(b'\x00')[0]


def dword_scan(target, sections=None):
    hits = []
    packed = struct.pack('<I', target & 0xffffffff)
    for name, sva, vsize, raw, rsize in SECS:
        if sections and name not in sections:
            continue
        blob = DATA[raw:raw + rsize]
        i = 0
        while True:
            i = blob.find(packed, i)
            if i < 0:
                break
            hits.append((name, sva + i))
            i += 1
    return hits


def e8_census(target):
    hits = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.text':
            continue
        blob = DATA[raw:raw + rsize]
        i = 0
        while True:
            i = blob.find(b'\xe8', i)
            if i < 0 or i + 5 > len(blob):
                break
            rel = struct.unpack_from('<i', blob, i + 1)[0]
            if sva + i + 5 + rel == target:
                hits.append(sva + i)
            i += 1
    return hits


def is_code(va):
    return 0x6f000000 <= va < 0x70000000 and sec_of(va) == '.text'


def disasm(start, cap):
    return [(i.address, i.size, i.mnemonic, i.op_str) for i in MD.disasm(bytes_at(start, cap), start)]


def fmt(i):
    return '%08x  %-8s %s' % (i[0], i[2], i[3])


def body(start, cap=0x2000):
    """函数边界＝线性反汇编至首个 int3；返回 (行, 结束 VA, 条数)。"""
    lines = []
    end = start
    n = 0
    for i in disasm(start, cap):
        if i[2] == 'int3':
            break
        lines.append(fmt(i))
        end = i[0] + i[1]
        n += 1
    return lines, end, n


def lines_until(start, end):
    out = []
    for i in disasm(start, end - start + 16):
        if i[0] >= end:
            break
        out.append(fmt(i))
    return out


def pre8(start):
    return bytes_at(start - 8, 8).hex()


def ins_at(va):
    return disasm(va, 16)[0]


PINS = [
    # ---- ② 'Adro' 常量体与类 ----
    (0x6f57e580, 'mov', 'eax, 0x4164726f'),
    (0x6f57e585, 'ret', ''),
    (0x6f57b390, 'mov', 'eax, 0x4164726f'),
    # ---- ② 三槽被调体 ----
    (0x6f418180, 'mov', 'eax, dword ptr [ecx]'),
    (0x6f418182, 'jmp', 'dword ptr [eax + 0x308]'),
    (0x6f418233, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f418236, 'mov', 'ecx, dword ptr [ecx + 0xf8]'),
    (0x6f41823c, 'mov', 'dword ptr [eax], ecx'),
    (0x6f41823f, 'ret', '4'),
    (0x6f418273, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f418276, 'mov', 'ecx, dword ptr [ecx + 0x100]'),
    (0x6f41827c, 'mov', 'dword ptr [eax], ecx'),
    (0x6f41827f, 'ret', '4'),
    (0x6f418253, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f418256, 'mov', 'ecx, dword ptr [0x6fbb81d4]'),
    (0x6f41825c, 'mov', 'dword ptr [eax], ecx'),
    (0x6f41825f, 'ret', '4'),
    (0x6f418293, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f418296, 'mov', 'ecx, dword ptr [0x6fbb81d4]'),
    (0x6f41829c, 'mov', 'dword ptr [eax], ecx'),
    (0x6f41829f, 'ret', '4'),
    (0x6f418140, 'mov', 'eax, dword ptr [0x6fa4a5d8]'),
    (0x6f418150, 'mov', 'eax, 0xd00c1'),
    (0x6f418160, 'mov', 'eax, 0xd0038'),
    (0x6f418170, 'mov', 'eax, 0xd00ea'),
    (0x6f589260, 'mov', 'eax, 0xd0050'),
    (0x6f589265, 'ret', ''),
    # ---- ② 订单带 FUN_6f56feb0 站级 ----
    (0x6f56feb0, 'push', 'ebp'),
    (0x6f56febb, 'mov', 'ebx, dword ptr [edi + 0x30]'),
    (0x6f56fec2, 'call', '0x6f038ae0'),
    (0x6f56fed1, 'call', '0x6f57b390'),
    (0x6f56fed6, 'push', 'eax'),
    (0x6f56fed7, 'mov', 'ecx, ebx'),
    (0x6f56fed9, 'call', '0x6f46f440'),
    (0x6f56fede, 'lea', 'ecx, [ebx + 0x19c]'),
    (0x6f56fee4, 'mov', 'dword ptr [ebp - 4], eax'),
    (0x6f56fee7, 'mov', 'eax, dword ptr [ecx + 4]'),
    (0x6f56feea, 'and', 'eax, dword ptr [ecx]'),
    (0x6f56feec, 'cmp', 'eax, -1'),
    (0x6f56fef1, 'call', '0x6f044150'),
    (0x6f56ff01, 'mov', 'esi, dword ptr [eax + 0x24]'),
    (0x6f56ff06, 'call', 'dword ptr [eax + 0x348]'),
    (0x6f56ff0c, 'cmp', 'esi, eax'),
    (0x6f56ff0e, 'jne', '0x6f56ff17'),
    (0x6f56ff10, 'mov', 'edx, 1'),
    (0x6f56ff17, 'xor', 'edx, edx'),
    (0x6f56ff2d, 'mov', 'eax, dword ptr [edi + eax*4 + 0x250]'),
    (0x6f56ff34, 'mov', 'dword ptr [ebp - 8], eax'),
    (0x6f56ff48, 'mov', 'ecx, dword ptr [ebp - 4]'),
    (0x6f56ff4b, 'test', 'ecx, ecx'),
    (0x6f56ff4d, 'je', '0x6f56ff7a'),
    (0x6f56ff4f, 'test', 'edx, edx'),
    (0x6f56ff53, 'test', 'al, 4'),
    (0x6f56ff59, 'lea', 'edx, [ebp + 0xc]'),
    (0x6f56ff5d, 'call', 'dword ptr [eax + 0x3d0]'),
    (0x6f56ff69, 'mov', 'esi, eax'),
    (0x6f56ff6e, 'call', 'dword ptr [eax + 0x3cc]'),
    (0x6f56ff74, 'mov', 'ecx, dword ptr [esi]'),
    (0x6f56ff76, 'mov', 'eax, dword ptr [eax]'),
    (0x6f56ff7a, 'lea', 'eax, [ebp - 0x20]'),
    (0x6f56ff7d, 'mov', 'ecx, ebx'),
    (0x6f56ff82, 'call', 'dword ptr [eax + 0xb8]'),
    (0x6f56ff8a, 'call', '0x6f03b720'),
    (0x6f56ff8f, 'mov', 'eax, dword ptr [ebp - 0x20]'),
    (0x6f56ff92, 'mov', 'ecx, dword ptr [ebp - 0x1c]'),
    (0x6f56ff95, 'mov', 'dword ptr [ebp - 0x10], ecx'),
    (0x6f56ff98, 'mov', 'dword ptr [ebp - 0x14], eax'),
    (0x6f56ffc3, 'call', '0x6f044150'),
    (0x6f56ffdd, 'call', '0x6f5712c0'),
    (0x6f57005e, 'call', '0x6f46fbf0'),
    (0x6f570063, 'sub', 'dword ptr [edi + 0x74], eax'),
    (0x6f5700e3, 'call', '0x6f053660'),
    (0x6f5700e8, 'movss', 'xmm0, dword ptr [ebp + 8]'),
    (0x6f5700ed, 'comiss', 'xmm0, dword ptr [0x6fbea88c]'),
    (0x6f5700f4, 'jb', '0x6f570140'),
    (0x6f570160, 'cmp', 'dword ptr [edi + 0x74], 0'),
    (0x6f570164, 'jne', '0x6f57016d'),
    (0x6f570168, 'call', '0x6f5873c0'),
    (0x6f57018a, 'ret', '0xc'),
    (0x6f668da0, 'lea', 'eax, [ecx + 0x164]'),
    (0x6f668da6, 'ret', ''),
    # ---- ③ 布防站与货运 ctor ----
    (0x6f56fba0, 'push', 'ebp'),
    (0x6f56fc78, 'push', 'dword ptr [edi + 0x50]'),
    (0x6f56fc7f, 'call', '0x6f3f78b0'),
    (0x6f56fc84, 'push', '0'),
    (0x6f56fc86, 'push', '0'),
    (0x6f56fc88, 'push', 'edi'),
    (0x6f56fc89, 'push', '0xd01c1'),
    (0x6f56fc8e, 'lea', 'eax, [ebp + 0xc]'),
    (0x6f56fc91, 'push', 'eax'),
    (0x6f56fc92, 'lea', 'ecx, [edi + 0x28c]'),
    (0x6f56fc98, 'call', '0x6f043700'),
    (0x6f56fc40, 'lea', 'ecx, [edi + 0x278]'),
    (0x6f56fc5f, 'call', '0x6f0434f0'),
    (0x6f56fc38, 'call', '0x6f56feb0'),
    (0x6f56fc5c, 'dec', 'dword ptr [edi + 0x7c]'),
    (0x6f56fc64, 'cmp', 'dword ptr [edi + 0x7c], 0'),
    (0x6f56fc6c, 'call', '0x6f573780'),
    (0x6f48a960, 'push', 'ebp'),
    (0x6f48a98d, 'mov', 'dword ptr [esi], 0x6f9b5580'),
    (0x6f48a9a8, 'mov', 'dword ptr [esi + 0x74], 0'),
    (0x6f48a9b6, 'mov', 'dword ptr [esi + 0x7c], 0'),
    (0x6f48aac9, 'mov', 'dword ptr [esi + 0x278], 0x6f95254c'),
    (0x6f48aafb, 'mov', 'dword ptr [esi + 0x28c], 0x6f95254c'),
    # ---- ③ FUN_6f043700 布防包装 ----
    (0x6f043700, 'push', 'ebp'),
    (0x6f043728, 'mov', 'edi, ecx'),
    (0x6f043731, 'mov', 'eax, dword ptr [ebp + 0x10]'),
    (0x6f043734, 'test', 'eax, eax'),
    (0x6f043736, 'je', '0x6f043754'),
    (0x6f043738, 'push', 'eax'),
    (0x6f043739, 'lea', 'ecx, [ebp - 0x14]'),
    (0x6f04373c, 'call', '0x6f037ca0'),
    (0x6f043754, 'mov', 'esi, dword ptr [edi + 8]'),
    (0x6f04375e, 'inc', 'dword ptr [esi + 4]'),
    (0x6f043785, 'call', 'dword ptr [eax + 8]'),
    (0x6f0437d6, 'ret', '0x14'),
    # ---- ③ CAgentTimer::Start ----
    (0x6f042fc0, 'push', 'ebp'),
    (0x6f042fc6, 'mov', 'esi, dword ptr [0x6fbb82bc]'),
    (0x6f042fcd, 'mov', 'edi, ecx'),
    (0x6f042fcf, 'cmp', 'dword ptr [edi + 0xc], 0'),
    (0x6f042fd5, 'call', '0x6f0434f0'),
    (0x6f042fda, 'cmp', 'dword ptr [ebp + 0x18], 0'),
    (0x6f042fe0, 'or', 'dword ptr [edi + 0x10], 4'),
    (0x6f042fe4, 'mov', 'esi, dword ptr [esi + 0x44]'),
    (0x6f042fe9, 'mov', 'esi, dword ptr [esi + 0x40]'),
    (0x6f042fec, 'mov', 'eax, dword ptr [ebp + 0xc]'),
    (0x6f042ff7, 'mov', 'eax, dword ptr [eax]'),
    (0x6f042ffc, 'movss', 'xmm0, dword ptr [ebp + 0x18]'),
    (0x6f043001, 'comiss', 'xmm0, dword ptr [ebp - 4]'),
    (0x6f043017, 'call', '0x6f0528b0'),
    (0x6f043029, 'mov', 'ecx, dword ptr [ebp + 0x10]'),
    (0x6f043033, 'mov', 'dword ptr [ebp + 0xc], ecx'),
    (0x6f043040, 'inc', 'dword ptr [esi + 0x50]'),
    (0x6f04304d, 'call', '0x6f0529d0'),
    (0x6f04305d, 'lea', 'eax, [ebp + 0xc]'),
    (0x6f043062, 'call', '0x6f043670'),
    (0x6f04306b, 'mov', 'dword ptr [edi + 0xc], eax'),
    (0x6f043067, 'cmp', 'dword ptr [ebp + 0x14], 0'),
    (0x6f043070, 'or', 'dword ptr [edi + 0x10], 2'),
    (0x6f043074, 'or', 'dword ptr [eax + 0x10], 1'),
    (0x6f04308a, 'call', 'dword ptr [edx + 0x1c]'),
    (0x6f043091, 'call', '0x6f02fbf0'),
    (0x6f0430bf, 'mov', 'dword ptr [edi + 8], esi'),
    (0x6f0430c8, 'ret', '0x14'),
    # ---- ③ 节点构造 FUN_6f043670 ----
    (0x6f043670, 'push', 'ebp'),
    (0x6f043675, 'mov', 'edi, ecx'),
    (0x6f043689, 'call', '0x6f04d150'),
    (0x6f04369d, 'mov', 'dword ptr [esi], 0'),
    (0x6f0436a8, 'mov', 'dword ptr [esi + 4], eax'),
    (0x6f0436ab, 'mov', 'eax, dword ptr [ebp + 0x10]'),
    (0x6f0436ae, 'mov', 'dword ptr [esi + 8], eax'),
    (0x6f0436b1, 'mov', 'eax, dword ptr [ebp + 0x18]'),
    (0x6f0436b4, 'mov', 'dword ptr [esi + 0x14], eax'),
    (0x6f0436b7, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f0436ba, 'mov', 'dword ptr [esi + 0x18], eax'),
    (0x6f0436c7, 'mov', 'dword ptr [esi + 0xc], edi'),
    (0x6f0436cb, 'mov', 'ecx, dword ptr [eax]'),
    (0x6f0436cd, 'mov', 'dword ptr [esi + 0x1c], ecx'),
    (0x6f0436d3, 'mov', 'ecx, dword ptr [ecx]'),
    (0x6f0436d5, 'mov', 'dword ptr [esi + 4], ecx'),
    (0x6f0436db, 'mov', 'dword ptr [esi + 0x10], 0x20000'),
    (0x6f0436e2, 'call', '0x6f032650'),
    (0x6f0436ec, 'ret', '0x14'),
    # ---- ③ CAgentTimer::OnEvent 到期回调 ----
    (0x6f043ad0, 'push', 'ebp'),
    (0x6f043af3, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f043af6, 'mov', 'eax, dword ptr [eax + 0x1c]'),
    (0x6f043af9, 'mov', 'dword ptr [0x6fb59828], eax'),
    (0x6f043afe, 'mov', 'dword ptr [0x6fb59830], ecx'),
    (0x6f043b04, 'mov', 'esi, dword ptr [ecx + 8]'),
    (0x6f043b11, 'test', 'byte ptr [ecx + 0x10], 2'),
    (0x6f043b1e, 'call', '0x6f0434f0'),
    (0x6f043b3f, 'call', 'dword ptr [eax + 0xc]'),
    (0x6f043b3a, 'push', '0x6fb59820'),
    (0x6f043b67, 'ret', '4'),
    # ---- ③ CAgentTimer::Cancel ----
    (0x6f0434f0, 'push', 'esi'),
    (0x6f0434fa, 'test', 'byte ptr [eax + 0x12], 1'),
    (0x6f043500, 'or', 'dword ptr [eax + 0x10], 0x10000'),
    (0x6f043507, 'mov', 'dword ptr [esi + 0xc], 0'),
    (0x6f04351e, 'mov', 'dword ptr [esi + 8], 0'),
    (0x6f043525, 'and', 'dword ptr [esi + 0x10], 0xfffffff9'),
    # ---- ③ 货运共享事件处理体 FUN_6f587460 ----
    (0x6f587460, 'push', 'ebp'),
    (0x6f587463, 'mov', 'edx, dword ptr [ebp + 8]'),
    (0x6f587466, 'mov', 'eax, dword ptr [edx + 8]'),
    (0x6f587469, 'cmp', 'eax, 0xd01a0'),
    (0x6f58746e, 'ja', '0x6f5874aa'),
    (0x6f587472, 'cmp', 'eax, 0xd004f'),
    (0x6f587479, 'cmp', 'eax, 0xd0144'),
    (0x6f58748a, 'call', '0x6f589550'),
    (0x6f58749b, 'call', 'dword ptr [eax + 0x30c]'),
    (0x6f5874aa, 'sub', 'eax, 0xd01a2'),
    (0x6f5874b1, 'sub', 'eax, 0x1f'),
    (0x6f5874be, 'call', 'dword ptr [eax + 0x314]'),
    (0x6f5874d0, 'call', 'dword ptr [eax + 0x310]'),
    (0x6f5874b6, 'xor', 'eax, eax'),
    (0x6f5874c4, 'mov', 'eax, 1'),
    (0x6f5874dc, 'ret', '4'),
    (0x6f4c6500, 'ret', '4'),
    # ---- ③ slot197 tick 体 ----
    (0x6f57e100, 'push', 'ebp'),
    (0x6f57e107, 'test', 'dword ptr [esi + 0x20], 0x200'),
    (0x6f57e110, 'push', '0'),
    (0x6f57e112, 'push', '0'),
    (0x6f57e114, 'call', '0x6f56fba0'),
    (0x6f57e124, 'call', '0x6f567f40'),
    (0x6f57e12b, 'je', '0x6f57e145'),
    (0x6f57e130, 'or', 'dword ptr [esi + 0x20], 0x800'),
    (0x6f57e139, 'call', '0x6f581540'),
    (0x6f57e13e, 'and', 'dword ptr [esi + 0x20], 0xfffff7ff'),
    (0x6f57e149, 'ret', ''),
    # ---- ③ CargoDrop 自有事件处理体 ----
    (0x6f587430, 'push', 'ebp'),
    (0x6f587436, 'cmp', 'dword ptr [eax + 8], 0xd01c3'),
    (0x6f587448, 'call', '0x6f5e8700'),
    (0x6f587443, 'jmp', '0x6f4082a0'),
    # ---- ③ 数据字段双读体与 slot16 ----
    (0x6f3f78b0, 'push', 'ebp'),
    (0x6f3f78c4, 'mov', 'ecx, dword ptr [esi + 0x34]'),
    (0x6f3f78c9, 'call', '0x6f68edf0'),
    (0x6f3f78de, 'cmp', 'dword ptr [eax + 0x50], edi'),
    (0x6f3f78e6, 'imul', 'ecx, edi, 0x68'),
    (0x6f3f78eb, 'mov', 'ecx, dword ptr [eax + ecx + 8]'),
    (0x6f3f78f2, 'mov', 'dword ptr [eax], ecx'),
    (0x6f3f78fb, 'mov', 'ecx, dword ptr [0x6fbb81d4]'),
    (0x6f3f7906, 'ret', '8'),
    (0x6f3f7410, 'push', 'ebp'),
    (0x6f3f743e, 'cmp', 'dword ptr [eax + 0x50], edi'),
    (0x6f3f7446, 'imul', 'ecx, edi, 0x68'),
    (0x6f3f744b, 'mov', 'ecx, dword ptr [eax + ecx + 0x20]'),
    (0x6f3f7466, 'ret', '8'),
    (0x6f5899f0, 'push', 'ebp'),
    (0x6f589a06, 'push', 'dword ptr [esi + 0x50]'),
    (0x6f589a0f, 'call', '0x6f3f7410'),
    (0x6f589a17, 'call', '0x6f052f30'),
    (0x6f589a20, 'cmp', 'dword ptr [esi + 0x74], 0'),
    (0x6f589a2a, 'call', '0x6f67c6a0'),
    (0x6f589a35, 'call', '0x6f567f40'),
    (0x6f589a3f, 'ret', ''),
    # ---- ④ slot28 FUN_6f3abb40 站级 ----
    (0x6f3abb40, 'push', 'ebp'),
    (0x6f3abb4a, 'mov', 'edi, dword ptr [esi + 0x124]'),
    (0x6f3abb5e, 'call', '0x6f037350'),
    (0x6f3abb6d, 'cmp', 'dword ptr [eax + 0xc], 0x2b61676c'),
    (0x6f3abb7f, 'cmp', 'dword ptr [ecx + 0x20], 0'),
    (0x6f3abb92, 'call', '0x6f57b3b0'),
    (0x6f3abb9a, 'call', '0x6f46f440'),
    (0x6f3abbab, 'call', '0x6f037810'),
    (0x6f3abbb8, 'mov', 'ecx, dword ptr [esi + 0x128]'),
    (0x6f3abbc2, 'push', 'dword ptr [ebx + 0x74]'),
    (0x6f3abbc5, 'call', '0x6f3b1d80'),
    (0x6f3abbca, 'mov', 'ecx, dword ptr [esi + 0x128]'),
    (0x6f3abbd2, 'mov', 'eax, dword ptr [eax + 0x18]'),
    (0x6f3abbd7, 'push', 'ecx'),
    (0x6f3abbda, 'fstp', 'dword ptr [esp]'),
    (0x6f3abbdd, 'call', '0x6f0bd960'),
    (0x6f3abbe2, 'mov', 'ecx, dword ptr [esi + 0x128]'),
    (0x6f3abbea, 'mov', 'eax, dword ptr [eax + 0x1c]'),
    (0x6f3abbf5, 'call', '0x6f0bd7c0'),
    (0x6f3abc0a, 'call', '0x6f635190'),
    (0x6f3abc11, 'jne', '0x6f3abda2'),
    (0x6f3abc1b, 'call', 'dword ptr [eax + 0x13c]'),
    (0x6f3abc23, 'jne', '0x6f3abda2'),
    (0x6f3abc29, 'test', 'byte ptr [edi + 0x20], 1'),
    (0x6f3abc2d, 'jne', '0x6f3abda2'),
    (0x6f3abc37, 'push', '4'),
    (0x6f3abc39, 'push', '0'),
    (0x6f3abc3b, 'call', 'dword ptr [eax + 0x100]'),
    (0x6f3abc43, 'je', '0x6f3abda2'),
    (0x6f3abc49, 'call', '0x6f3597c0'),
    (0x6f3abc50, 'je', '0x6f3abda2'),
    (0x6f3abc5c, 'lea', 'eax, [ebp - 0xc]'),
    (0x6f3abc5f, 'push', 'eax'),
    (0x6f3abc60, 'lea', 'edx, [ebp - 0x14]'),
    (0x6f3abc63, 'call', '0x6f358cf0'),
    (0x6f3abc6a, 'je', '0x6f3abda2'),
    (0x6f3abc7c, 'call', '0x6f34f3a0'),
    (0x6f3abc85, 'mov', 'ecx, dword ptr [eax + 0x3bc]'),
    (0x6f3abc8b, 'mov', 'eax, dword ptr [ecx + 0xb4]'),
    (0x6f3abc97, 'call', 'dword ptr [eax + 0x10]'),
    (0x6f3abc9e, 'mov', 'eax, dword ptr [eax + 0x1c]'),
    (0x6f3abca1, 'call', 'eax'),
    (0x6f3abcaa, 'mov', 'eax, dword ptr [eax + 0x18]'),
    (0x6f3abcad, 'call', 'eax'),
    (0x6f3abd7c, 'call', '0x6f0bd830'),
    (0x6f3abd85, 'call', '0x6f0bd630'),
    (0x6f3abd8e, 'mov', 'dword ptr [esi + 0x90], 1'),
    (0x6f3abd98, 'call', 'dword ptr [eax + 0x68]'),
    (0x6f3abda1, 'ret', ''),
    (0x6f3abda2, 'mov', 'eax, dword ptr [esi]'),
    (0x6f3abda6, 'mov', 'dword ptr [esi + 0x90], 0'),
    (0x6f3abdb0, 'call', 'dword ptr [eax + 0x64]'),
    (0x6f3abdbc, 'call', '0x6f3ad9e0'),
    (0x6f3abdca, 'call', '0x6f3ad9e0'),
    # ---- ④ COccupGrid ----
    (0x6f3831a0, 'push', 'ebp'),
    (0x6f3831cc, 'call', '0x6f0b8c00'),
    (0x6f3831d1, 'mov', 'dword ptr [esi], 0x6f992f68'),
    (0x6f3831de, 'mov', 'dword ptr [esi + 0x124], 0'),
    (0x6f3831e8, 'mov', 'dword ptr [esi + 0x128], 0'),
    (0x6f3831f2, 'mov', 'dword ptr [esi + 0x12c], 0'),
    (0x6f3831fc, 'mov', 'dword ptr [esi + 0x130], 0'),
    (0x6f38320e, 'mov', 'dword ptr [esi + 0x134], 0'),
    (0x6f383218, 'mov', 'dword ptr [esi + 0x138], 0'),
    (0x6f383222, 'call', '0x6f3b1d80'),
    (0x6f383238, 'ret', '4'),
    (0x6f0bce40, 'fld', 'dword ptr [ecx + 0x60]'),
    (0x6f0bce43, 'fmul', 'dword ptr [ecx + 0x58]'),
    (0x6f0bce46, 'ret', ''),
    (0x6f0bcdf0, 'fld', 'dword ptr [ecx + 0x60]'),
    (0x6f0bcdf3, 'fmul', 'dword ptr [ecx + 0x5c]'),
    (0x6f0bcdf6, 'ret', ''),
    (0x6f0bce13, 'cmp', 'dword ptr [ecx + 0x54], 0'),
    (0x6f0bce22, 'movdqu', 'xmm0, xmmword ptr [ecx + 0x44]'),
    (0x6f0bce27, 'movdqu', 'xmmword ptr [eax], xmm0'),
    # ---- ④ FUN_6f3b1d80 / FUN_6f38f5d0 / FUN_6f3b1630 ----
    (0x6f3b1d80, 'push', 'ebp'),
    (0x6f3b1d87, 'mov', 'edi, dword ptr [ebp + 8]'),
    (0x6f3b1d8a, 'cmp', 'edi, dword ptr [ebx + 0x134]'),
    (0x6f3b1d93, 'call', '0x6f3b1630'),
    (0x6f3b1d98, 'cmp', 'edi, dword ptr [ebx + 0x138]'),
    (0x6f3b1da3, 'call', '0x6f38f5d0'),
    (0x6f3b1daa, 'mov', 'dword ptr [ebx + 0x138], edi'),
    (0x6f3b1dc0, 'mov', 'eax, dword ptr [ebx + 0x12c]'),
    (0x6f3b1dc9, 'mov', 'ecx, dword ptr [eax + 0x134]'),
    (0x6f3b1dd3, 'push', '0x6fb69bb0'),
    (0x6f3b1dd8, 'call', '0x6f0bfa30'),
    (0x6f3b1de6, 'ret', '4'),
    (0x6f38f5d0, 'push', 'esi'),
    (0x6f38f5f3, 'push', '0x6fb69bb4'),
    (0x6f38f5f8, 'call', '0x6f0bfa30'),
    (0x6f3b1630, 'push', 'ebp'),
    (0x6f3b1665, 'jbe', '0x6f3b1736'),
    (0x6f3b16c6, 'push', '0x6f993050'),
    (0x6f3b16cb, 'push', '0x138'),
    (0x6f3b16d0, 'call', '0x6f120628'),
    (0x6f3b16e9, 'call', '0x6f0bbfa0'),
    (0x6f3b1701, 'push', '2'),
    (0x6f3b170d, 'mov', 'ecx, 0x6f98e3bc'),
    (0x6f3b171c, 'call', '0x6f324ad0'),
    (0x6f3b1724, 'call', '0x6f0bc130'),
    (0x6f3b17a3, 'mov', 'dword ptr [edi + 0x134], ebx'),
    (0x6f3b17b1, 'movss', 'xmm1, dword ptr [edi + 0x13c]'),
    (0x6f3b17b9, 'movss', 'xmm0, dword ptr [0x6f98636c]'),
    (0x6f3b17c1, 'comiss', 'xmm1, xmm0'),
    (0x6f3b17ea, 'mulss', 'xmm0, dword ptr [0x6f994e70]'),
    (0x6f3b1813, 'divss', 'xmm2, xmm0'),
    (0x6f3b181c, 'call', '0x6f0bd960'),
    (0x6f3b1824, 'mov', 'dword ptr [esp], 0x3ba3d70a'),
    (0x6f3b182b, 'call', '0x6f0bd7c0'),
    (0x6f3b1852, 'movss', 'xmm0, dword ptr [0x6f994e70]'),
    (0x6f3b187b, 'call', '0x6f0bd8a0'),
    (0x6f3b188d, 'call', '0x6f0bd960'),
    (0x6f3b189c, 'call', '0x6f0bd7c0'),
    (0x6f3b18a6, 'mov', 'dword ptr [esp], 0x42c80000'),
    (0x6f3b18ad, 'call', 'dword ptr [eax + 0x6c]'),
    (0x6f3b18bf, 'call', '0x6f0bd630'),
    (0x6f3b18d5, 'ret', '4'),
    # ---- ④ 绑定体 FUN_6f3b37f0 ----
    (0x6f3b37f0, 'push', 'ebp'),
    (0x6f3b380f, 'call', '0x6f46f440'),
    (0x6f3b3853, 'call', 'dword ptr [eax + 0x1c]'),
    (0x6f3b3858, 'call', '0x6f5c5e20'),
    (0x6f3b385d, 'cmp', 'esi, eax'),
    (0x6f3b385f, 'je', '0x6f3b3938'),
    (0x6f3b3869, 'lea', 'ecx, [esi + 0x124]'),
    (0x6f3b386f, 'call', '0x6f1bde60'),
    (0x6f3b3874, 'mov', 'eax, dword ptr [esi + 0x124]'),
    (0x6f3b387a, 'mov', 'ecx, dword ptr [eax + 0x30]'),
    (0x6f3b387d, 'call', '0x6f3260b0'),
    (0x6f3b3887, 'mov', 'edx, 0x6f98dc78'),
    (0x6f3b388c, 'mov', 'ecx, 0x6f989524'),
    (0x6f3b3891, 'call', '0x6f02a2f0'),
    (0x6f3b38a9, 'mulss', 'xmm0, dword ptr [0x6f98da8c]'),
    (0x6f3b38b1, 'movss', 'dword ptr [eax + 0x13c], xmm0'),
    (0x6f3b38c2, 'push', 'dword ptr [ebx + 0x50]'),
    (0x6f3b38cb, 'call', '0x6f3f7410'),
    (0x6f3b38d3, 'call', '0x6f052f30'),
    (0x6f3b38df, 'call', '0x6f3b1630'),
    (0x6f3b38e8, 'mov', 'dword ptr [esi + 0x90], 1'),
    (0x6f3b38f2, 'call', 'dword ptr [eax + 0x68]'),
    (0x6f3b393a, 'call', '0x6f677e80'),
    (0x6f3b3942, 'call', '0x6f3ad9e0'),
    (0x6f3b394d, 'ret', '4'),
    (0x6f5c5e20, 'mov', 'eax, 0x41647663'),
    # ---- ④ 门体 ----
    (0x6f635190, 'mov', 'eax, 0x8000'),
    (0x6f635195, 'test', 'word ptr [ecx + 0x2e], ax'),
    (0x6f63519b, 'call', '0x6f30e9a0'),
    (0x6f6351a9, 'mov', 'eax, dword ptr [eax + 0x34]'),
    (0x6f6351ac, 'test', 'byte ptr [eax + 0x24], 1'),
    (0x6f6351b2, 'mov', 'eax, 1'),
    (0x6f671fc0, 'mov', 'eax, dword ptr [ecx + 0x5c]'),
    (0x6f671fc3, 'shr', 'eax, 8'),
    (0x6f671fc6, 'and', 'eax, 1'),
    (0x6f3597c0, 'xor', 'edx, edx'),
    (0x6f3597c2, 'xor', 'ecx, ecx'),
    (0x6f3597c4, 'call', '0x6f34f3a0'),
    (0x6f3597cd, 'cmp', 'dword ptr [eax + 0x1ac], 0'),
    (0x6f3597d6, 'cmp', 'dword ptr [eax + 0x1b0], 0'),
    (0x6f6515f0, 'push', 'ebp'),
    (0x6f65161c, 'call', '0x6f1c3330'),
    (0x6f651630, 'call', '0x6f04efb0'),
    (0x6f65163e, 'test', 'dword ptr [ecx + 4], 0x200'),
    (0x6f65165d, 'call', '0x6f30e9a0'),
    (0x6f65167b, 'call', '0x6f039860'),
    (0x6f65168d, 'call', '0x6f1c0170'),
    (0x6f65169c, 'call', '0x6f67c3f0'),
    (0x6f6516b2, 'call', '0x6f1bfd10'),
    (0x6f6516d0, 'ret', '8'),
    (0x6f6516e0, 'push', 'ebp'),
    (0x6f651735, 'call', '0x6f1bfd10'),
    (0x6f651743, 'call', '0x6f67c3f0'),
    (0x6f1e8e80, 'push', 'ebp'),
    (0x6f1e8e87, 'call', '0x6f1d1550'),
    (0x6f1e8eaf, 'push', 'eax'),
    (0x6f1e8eb0, 'call', 'dword ptr [edx + 0xfc]'),
    (0x6f1e86c0, 'push', 'ebp'),
    (0x6f1e86c6, 'call', '0x6f1d1550'),
    (0x6f1e86d1, 'mov', 'eax, dword ptr [eax + 0x20]'),
    (0x6f1e86d4, 'and', 'eax, 1'),
    # ---- ④ 数值源写读站 ----
    (0x6f582330, 'push', 'ebp'),
    (0x6f582387, 'cmp', 'dword ptr [esi + 0x74], eax'),
    (0x6f5823cd, 'cmp', 'dword ptr [esi + 0x74], 0'),
    (0x6f5823d5, 'call', '0x6f588f70'),
    (0x6f5824f3, 'call', '0x6f46fbf0'),
    (0x6f5824f8, 'add', 'dword ptr [esi + 0x74], eax'),
    (0x6f46fbf0, 'push', 'ebp'),
    (0x6f46fc05, 'call', '0x6f61be20'),
    (0x6f46fc0d, 'call', '0x6f46f440'),
    (0x6f46fc1c, 'call', 'dword ptr [edx + 0x370]'),
    (0x6f46fc26, 'mov', 'eax, dword ptr [esi + 0xe8]'),
    (0x6f46fc35, 'call', '0x6f652a40'),
    (0x6f61be20, 'mov', 'eax, 0x42706c79'),
]

for _va, _mn, _ops in PINS:
    try:
        _i = ins_at(_va)
    except (SystemExit, IndexError) as _e:  # noqa: BLE001
        check('pin_%08x' % _va, False, 'unreadable %r' % (_e,))
        continue
    check('pin_%08x' % _va, _i[2] == _mn and _i[3] == _ops,
          'want %r %r got %r %r' % (_mn, _ops, _i[2], _i[3]))


# ---------------- RTTI ----------------
def td_name(va):
    return cstr(va + 8, 96).decode('ascii', 'replace')


def td_list(prefixes):
    out = []
    for name, sva, vsize, raw, rsize in SECS:
        if name not in ('.data', '.rdata'):
            continue
        blob = DATA[raw:raw + rsize]
        for pre in prefixes:
            p = pre.encode('ascii')
            i = 0
            while True:
                i = blob.find(p, i)
                if i < 0:
                    break
                va = sva + i
                out.append((va - 8, cstr(va, 96).decode('ascii', 'replace')))
                i += 1
    return sorted(set(out))


def cols_of_td(td):
    out = []
    for s, a in dword_scan(td, ('.rdata',)):
        col = a - 0xc
        if s == '.rdata' and struct.unpack_from('<i', DATA, va2off(col))[0] == 0 \
                and 0x6f000000 <= rd(col + 0x10) < 0x70000000:
            out.append(col)
    return out


def vtables_of_col(col):
    return [a + 4 for s, a in dword_scan(col, ('.rdata',))]


def col_info(col):
    return {'col': col, 'offset': rd(col + 4), 'name': td_name(rd(col + 0xc))}


def bases_of(col):
    chd = rd(col + 0x10)
    if not (0x6f000000 <= chd < 0x70000000):
        return []
    n = rd(chd + 8)
    arr = rd(chd + 0xc)
    return [(td_name(rd(rd(arr + 4 * i))), struct.unpack_from('<i', DATA, va2off(rd(arr + 4 * i) + 8))[0])
            for i in range(min(n, 16))]


def vt_extent(vt):
    n = 0
    while is_code(rd(vt + 4 * n)):
        n += 1
    return n


def class_vtable(name):
    out = []
    for td, nm in TD_CACHE:
        if nm == name:
            for col in cols_of_td(td):
                if rd(col + 4) == 0:
                    out.extend(vtables_of_col(col))
    return sorted(set(out))


def chain(name, depth=12):
    out = []
    cur = name
    seen = set()
    while cur and cur not in seen and len(out) < depth:
        seen.add(cur)
        out.append(cur)
        vts = class_vtable(cur)
        cur = None
        if vts:
            for bname, mdisp in bases_of(rd(vts[0] - 4)):
                if mdisp == 0 and bname != cur and bname not in seen:
                    cur = bname
                    break
    return out


TD_CACHE = td_list(['.?AV', '.?AU'])
SUM.append('occup-order-ev-cargo zero-bridge probe (OCCUP-ORDER-EV·render ledger w44 R109·E-0264 增补十)')
SUM.append('dll sha256: %s' % hashlib.sha256(DATA).hexdigest())
SUM.append('pin stations: %d  PASS %d FAIL %d' % (len(PINS), len([p for p in PASS if p.startswith('pin_')]),
                                                  len([f for f in FAILS if f.startswith('pin_')])))
SUM.append('')

os.makedirs(DISASM_DIR, exist_ok=True)


def dump_body(tag, start, end=None, cap=0x2000, indent=True):
    if end is None:
        lines, end, n = body(start, cap)
    else:
        lines = lines_until(start, end)
        n = len(lines)
    with open(os.path.join(DISASM_DIR, tag), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(lines) + '\n')
    SUM.append('--- %s [%#x,%#x) %dB %d insns pre=%s -> .local/occup-order-ev/%s'
               % (known(start) or hex(start), start, end, end - start, n, pre8(start), tag))
    for L in lines:
        SUM.append(('    ' if indent else '') + L)
    SUM.append('')
    return lines, end, n


KNOWN = {
    0x6f56feb0: 'FUN_6f56feb0(order-band: drop cargo slot)',
    0x6f56fba0: 'FUN_6f56fba0(drop-one+rearm)',
    0x6f57b390: "FUN_6f57b390('Adro' const getter, E8-shared)",
    0x6f57e580: "FUN_6f57e580('Adro' code getter, vtable slot)",
    0x6f418180: 'FUN_6f418180(CAbilitySpell vt+0x348 thunk->vt+0x308)',
    0x6f418230: 'FUN_6f418230(CAbilitySimpleSpell vt+0x3cc: *out=[this+0xf8])',
    0x6f418270: 'FUN_6f418270(CAbilitySimpleSpell vt+0x3d0: *out=[this+0x100])',
    0x6f418250: 'FUN_6f418250(CAbilitySpell vt+0x3cc: *out=0.0f)',
    0x6f418290: 'FUN_6f418290(CAbilitySpell vt+0x3d0: *out=0.0f)',
    0x6f589260: 'FUN_6f589260(CAbilityCargoDrop vt+0x308: order id 0xd0050)',
    0x6f043700: 'FUN_6f043700(timer arm wrapper, ret 0x14, 350 E8 callers)',
    0x6f042fc0: 'FUN_6f042fc0(CAgentTimer slot2 Start)',
    0x6f043670: 'FUN_6f043670(timer manager node alloc+enqueue)',
    0x6f043ad0: 'FUN_6f043ad0(CAgentTimer slot3 OnEvent: deliver static event)',
    0x6f0434f0: 'FUN_6f0434f0(CAgentTimer Cancel)',
    0x6f0433c0: 'FUN_6f0433c0(CAgentTimer slot4 timeout read)',
    0x6f48a960: 'FUN_6f48a960(cargo base ctor)',
    0x6f587460: 'FUN_6f587460(five-cargo shared OnEvent, slot3)',
    0x6f57e100: 'FUN_6f57e100(five-cargo shared tick, slot197)',
    0x6f587430: 'FUN_6f587430(CAbilityCargoDrop OnEvent)',
    0x6f5899f0: 'FUN_6f5899f0(five-cargo slot16 show-occupancy+start-unload)',
    0x6f3f78b0: 'FUN_6f3f78b0(CAbility::DataField base value +8)',
    0x6f3f7410: 'FUN_6f3f7410(CAbility::DataField current value +0x20)',
    0x6f3abb40: 'FUN_6f3abb40(COccupUI slot28 per-frame refresh)',
    0x6f3831a0: 'FUN_6f3831a0(COccupGrid ctor)',
    0x6f3b1d80: 'FUN_6f3b1d80(COccupGrid::SetLitCount)',
    0x6f38f5d0: 'FUN_6f38f5d0(COccupGrid::ResetAllCells unlit color)',
    0x6f3b1630: 'FUN_6f3b1630(COccupGrid::Resize cells)',
    0x6f3b37f0: 'FUN_6f3b37f0(COccupUI::Bind unit)',
    0x6f635190: 'FUN_6f635190(gate1 47-caller predicate)',
    0x6f3597c0: 'FUN_6f3597c0(gate5 CGameUI world-frame validity)',
    0x6f6515f0: 'FUN_6f6515f0(CUnit vt+0x100 visible-to-local-player)',
    0x6f6516e0: 'FUN_6f6516e0(CUnit vt+0xfc visible-to-player-slot [IsUnitVisible native path])',
    0x6f1e8e80: '0x6f1e8e80(native IsUnitVisible)',
    0x6f1e86c0: '0x6f1e86c0(native IsUnitHidden)',
    0x6f582330: 'FUN_6f582330(cargo load)',
    0x6f46fbf0: 'FUN_6f46fbf0(cargo size of unit)',
}


def known(va):
    return KNOWN.get(va, '')


def be4cc(v):
    b = struct.pack('<I', v & 0xffffffff)
    return ''.join(chr(c) if 32 <= c < 127 else '.' for c in b[::-1])


# ================= A. 'Adro' 类定谳 =================
SUM.append('## A. Adro class identification')
hits = dword_scan(0x4164726f)
SUM.append('imm/dword 0x4164726f (BE read %r) all-section sites: %s'
           % (be4cc(0x4164726f), ['%s:0x%x' % (s, a) for s, a in hits]))
check('adro_imm_sites_5_text_only', [a for s, a in hits] == [0x6f57b391, 0x6f57e581, 0x6f58bd3d, 0x6f8986e8, 0x6f8a9c59]
      and all(s == '.text' for s, a in hits), str(hits))
ascii_hits = 0
for name, sva, vsize, raw, rsize in SECS:
    ascii_hits += DATA[raw:raw + rsize].count(b'Adro')
SUM.append('ASCII "Adro" occurrences in all sections: %d (no string-keyed factory table)' % ascii_hits)
check('adro_ascii_zero', ascii_hits == 0, str(ascii_hits))
refs580 = dword_scan(0x6f57e580)
SUM.append('FUN_6f57e580 dword refs (all sections): %s' % ['%s:0x%x' % (s, a) for s, a in refs580])
check('g580_single_rdata_ref', refs580 == [('.rdata', 0x6fa13678)], str(refs580))
vt_drop = 0x6fa1365c
col_drop = rd(vt_drop - 4)
info_drop = col_info(col_drop)
ext_drop = vt_extent(vt_drop)
SUM.append('vtable base 0x%x (slot 0x6fa13678 = base+0x1c): COL 0x%x offset=%#x TD=%s extent=%d slots'
           % (vt_drop, col_drop, info_drop['offset'], info_drop['name'], ext_drop))
check('droplevel_vt_base', 0x6fa13678 - vt_drop == 0x1c and rd(vt_drop + 0x1c) == 0x6f57e580, '')
check('drop_name', info_drop['name'] == '.?AVCAbilityCargoDrop@@', info_drop['name'])
check('drop_extent', ext_drop == 267, str(ext_drop))
chain_drop = chain('.?AVCAbilityCargoDrop@@')
SUM.append('base chain: %s' % ' -> '.join(chain_drop))
check('drop_chain', chain_drop[:5] == ['.?AVCAbilityCargoDrop@@', '.?AVCAbilitySimpleSpell@@',
                                        '.?AVCAbilitySpell@@', '.?AVCAbilityButton@@', '.?AVCPower@@'], str(chain_drop))
def slot_txt(v, off):
    return ('%#x' % rd(v + off)) if vt_extent(v) * 4 > off else '-'


for cn in ('.?AVCAbilityCargoDrop@@', '.?AVCAbilitySimpleSpell@@', '.?AVCAbilitySpell@@',
           '.?AVCAbilityButton@@', '.?AVCPower@@', '.?AVCAbilityInterfaced@@', '.?AVCAbility@@'):
    v = class_vtable(cn)[0]
    SUM.append('  %-30s vt=%#x n=%3d  vt+0xc=%s vt+0x1c=%s vt+0x308=%s vt+0x348=%s vt+0x3cc=%s vt+0x3d0=%s'
               % (cn, v, vt_extent(v), slot_txt(v, 0xc), slot_txt(v, 0x1c), slot_txt(v, 0x308),
                  slot_txt(v, 0x348), slot_txt(v, 0x3cc), slot_txt(v, 0x3d0)))
check('drop_slots_348_3cc_3d0', (rd(vt_drop + 0x348), rd(vt_drop + 0x3cc), rd(vt_drop + 0x3d0))
      == (0x6f418180, 0x6f418230, 0x6f418270), '')
vt_spell = class_vtable('.?AVCAbilitySpell@@')[0]
vt_simple = class_vtable('.?AVCAbilitySimpleSpell@@')[0]
vt_cabil = class_vtable('.?AVCAbility@@')[0]
check('cabil_base_has_no_slots', vt_extent(vt_cabil) == 189 and 189 * 4 <= 0x348, str(vt_extent(vt_cabil)))
check('cspell_extent_249_introduces_slots', vt_extent(vt_spell) == 249 and 249 * 4 > 0x3d0, str(vt_extent(vt_spell)))
check('cspell_slots', (rd(vt_spell + 0x348), rd(vt_spell + 0x3cc), rd(vt_spell + 0x3d0))
      == (0x6f418180, 0x6f418250, 0x6f418290), '')
check('csimple_overrides_3cc_3d0', (rd(vt_simple + 0x348), rd(vt_simple + 0x3cc), rd(vt_simple + 0x3d0))
      == (0x6f418180, 0x6f418230, 0x6f418270), '')
SUM.append('')

SUM.append('## A2. CAbility family survey of vt+0x348/0x3cc/0x3d0 (class count by slot triple)')
ab = [(td, nm) for td, nm in TD_CACHE if nm.startswith('.?AVCAbility')]
groups = {}
for td, nm in ab:
    for v in class_vtable(nm):
        n = vt_extent(v)
        key = (rd(v + 0x348) if n * 4 > 0x348 else 0,
               rd(v + 0x3cc) if n * 4 > 0x3cc else 0,
               rd(v + 0x3d0) if n * 4 > 0x3d0 else 0)
        groups.setdefault(key, []).append(nm)
SUM.append('CAbility* classes: %d' % len(ab))
for key in sorted(groups):
    names = groups[key]
    SUM.append('  348=%#-10x 3cc=%#-10x 3d0=%#-10x -> %3d classes' % (key[0], key[1], key[2], len(names)))
    if key[1] or key[2]:
        for nm in names:
            SUM.append('        %s' % nm)
    else:
        SUM.append('        (e.g. %s)' % ', '.join(names[:4]))
cnt = dict(((k, len(v)) for k, v in groups.items()))
pairs = {}
for k in cnt:
    if k[1] or k[2]:
        pairs[(k[1], k[2])] = pairs.get((k[1], k[2]), 0) + cnt[k]
SUM.append('classes by (vt+0x3cc, vt+0x3d0) pair over all CAbility classes: %s'
           % {('0x%x' % a, '0x%x' % b): n for (a, b), n in sorted(pairs.items())})
check('family_pairs', pairs == {(0x6f418230, 0x6f418270): 220, (0x6f418250, 0x6f418290): 52},
      str({('0x%x' % a, '0x%x' % b): n for (a, b), n in sorted(pairs.items())}))
names_230 = [nm for k in groups if k[1] == 0x6f418230 for nm in groups[k]]
names_250 = [nm for k in groups if k[1] == 0x6f418250 for nm in groups[k]]
ok_simple = all('.?AVCAbilitySimpleSpell@@' in chain(nm) for nm in names_230)
ok_spell = all('.?AVCAbilitySpell@@' in chain(nm) and '.?AVCAbilitySimpleSpell@@' not in chain(nm) for nm in names_250)
check('pair_230_270_all_simple_spell_derived', ok_simple, '')
check('pair_250_290_all_spell_not_simple', ok_spell, '')
SUM.append('  (0x6f418230,0x6f418270) classes all CAbilitySimpleSpell-derived: %s; '
           '(0x6f418250,0x6f418290) classes all CAbilitySpell-derived-not-SimpleSpell: %s' % (ok_simple, ok_spell))
SUM.append('')

SUM.append('## B. slot bodies (full transcription)')
for fn, tag in ((0x6f418180, 'disasm_418180.txt'), (0x6f418230, 'disasm_418230.txt'), (0x6f418270, 'disasm_418270.txt'),
                (0x6f418250, 'disasm_418250.txt'), (0x6f418290, 'disasm_418290.txt'), (0x6f589260, 'disasm_589260.txt'),
                (0x6f57e580, 'disasm_57e580.txt'), (0x6f57e100, 'disasm_57e100.txt')):
    dump_body(tag, fn)
SUM.append('contrast 0x348 implementations: 0x6f418140=[0x6fa4a5d8]; 0x6f418150=0xd00c1; 0x6f418160=0xd0038; '
           '0x6f418170=0xd00ea (order-id constants of CAbilityModalSpell group/Renew/Repair/Restoration)')
SUM.append('[0x6fbb81d4] is beyond raw section size (BSS zero float, E-0256 pin = 0.0f)')
SUM.append('')

SUM.append('## B2. order band FUN_6f56feb0 (full transcription + call list)')
band_lines, band_end, band_n = dump_body('disasm_56feb0.txt', 0x6f56feb0)
check('order_band_extent', band_end == 0x6f57018d and band_n == 261 and bytes_at(0x6f57018d, 1) == bytes([0xcc]),
      '%#x %d' % (band_end, band_n))
SUM.append('(extent [%#x,%#x) = 733B body + trailing int3 = 734B; body count 261 insns, '
           'R106 counted 262 including the int3)' % (0x6f56feb0, band_end + 1))
calls = [(int(L[:8], 16), ' '.join(L.split()[2:])) for L in band_lines if L.split()[1] == 'call']
SUM.append('call list (%d): %s'
           % (len(calls), ['%x->%s' % (a, known(int(t, 16)) or t) if t.startswith('0x') else '%x->%s' % (a, t)
                          for a, t in calls]))
SUM.append('')

SUM.append('## C. timer 0xd01c1 consumer chain')
dump_body('disasm_56fba0.txt', 0x6f56fba0)
dump_body('disasm_43700.txt', 0x6f043700)
check('f43700_e8_callers_350', len(e8_census(0x6f043700)) == 350, str(len(e8_census(0x6f043700))))
check('f43700_extent', body(0x6f043700)[1] == 0x6f0437d9 and body(0x6f043700)[2] == 76, '')
check('f037ca0_e8_callers_2', sorted(e8_census(0x6f037ca0)) == [0x6f04373c, 0x6f04381c], str([hex(h) for h in e8_census(0x6f037ca0)]))
SUM.append('FUN_6f037ca0 (subscription-handle base, E-0231 in-library) E8 callers: %s'
           % ['0x%x' % h for h in e8_census(0x6f037ca0)])
ctor_lines, ctor_end, ctor_n = dump_body('disasm_48a960.txt', 0x6f48a960)
check('ctor_extent', ctor_end == 0x6f48ab35 and ctor_n == 70, '%#x %d' % (ctor_end, ctor_n))
vt_timer = class_vtable('.?AVCAgentTimer@@')
SUM.append('CAgentTimer vtable(s) by RTTI: %s; COL 0x%x; extent %d; bases %s'
           % (['%#x' % v for v in vt_timer], rd(vt_timer[0] - 4), vt_extent(vt_timer[0]),
              [b[0] for b in bases_of(rd(vt_timer[0] - 4))]))
check('timer_vt_matches_ctor_write', vt_timer == [0x6f95254c] and vt_extent(0x6f95254c) == 10, str(vt_timer))
check('timer_slots', (rd(0x6f95254c + 8), rd(0x6f95254c + 0xc), rd(0x6f95254c + 0x10))
      == (0x6f042fc0, 0x6f043ad0, 0x6f0433c0), '')
SUM.append('CAgentTimer slots: ' + ' '.join('[%d]=%#x' % (i, rd(0x6f95254c + 4 * i)) for i in range(10)))
SUM.append('')
for fn, tag in ((0x6f042fc0, 'disasm_42fc0.txt'), (0x6f043670, 'disasm_43670.txt'), (0x6f043ad0, 'disasm_43ad0.txt'),
                (0x6f0434f0, 'disasm_434f0.txt'), (0x6f0433c0, 'disasm_433c0.txt')):
    dump_body(tag, fn)
check('start_extent', body(0x6f042fc0)[1] == 0x6f0430cb and body(0x6f042fc0)[2] == 99, '')
check('node_extent', body(0x6f043670)[1] == 0x6f0436ef and body(0x6f043670)[2] == 45, '')
check('onevent_extent', body(0x6f043ad0)[1] == 0x6f043b6a and body(0x6f043ad0)[2] == 51, '')
check('cancel_extent', body(0x6f0434f0)[1] == 0x6f04352b and body(0x6f0434f0)[2] == 20, '')
check('cancel_e8_callers_437', len(e8_census(0x6f0434f0)) == 437, str(len(e8_census(0x6f0434f0))))
SUM.append('FUN_6f043670 E8 callers: %s' % ['0x%x' % h for h in e8_census(0x6f043670)])
SUM.append('FUN_6f0434f0 E8 callers: %d' % len(e8_census(0x6f0434f0)))
ev_vt = rd(0x6fb59820)
ev_info = col_info(rd(ev_vt - 4))
SUM.append('static timer event @0x6fb59820: +0 vt=%#x (%s; bases %s); +4=%#x; +8(id slot)=%#x; +0x10=%#x'
           % (ev_vt, ev_info['name'], [b[0] for b in bases_of(rd(ev_vt - 4))], rd(0x6fb59824), rd(0x6fb59828), rd(0x6fb59830)))
check('static_event_class', ev_vt == 0x6f952acc and ev_info['name'] == '.?AVCAgentTimerEvent@@', ev_info['name'])
check('static_event_id_init', rd(0x6fb59828) == 0xffffffff, hex(rd(0x6fb59828)))
SUM.append('consts: [0x6fb59394]=%r (min clamp) [0x6fb59398]=%r' % (f32(0x6fb59394), f32(0x6fb59398)))
SUM.append('')

SUM.append('## C2. five cargo classes: shared OnEvent dispatch + slot table + errata candidates')
cargo = [('.?AVCAbilityCargoHold@@', 0x6f9b5580, 0x6f57e5a0, 0x6f4bea70),
         ('.?AVCAbilityBunker@@', 0x6f9c74ac, 0x6f4bbac0, 0x6f4bea70),
         ('.?AVCAbilityEntangleCargo@@', 0x6f9f7ea0, 0x6f53ecd0, 0x6f4bea70),
         ('.?AVCAbilityDevourCargo@@', 0x6fa1bac4, 0x6f5c8fe0, 0x6f5cc8e0),
         ('.?AVCAbilityMeatCargo@@', 0x6fa40e70, 0x6f61dfe0, 0x6f620c70)]
for nm, vt, codefn, s194 in cargo:
    SUM.append('%s vt=%#x COL=%#x n=%d code=%r codefn=%#x | slot3=%#x slot15=%#x slot16=%#x slot194=%#x slot195=%#x '
               'slot196=%#x slot197=%#x slot203=%#x'
               % (nm, vt, rd(vt - 4), vt_extent(vt), be4cc(struct.unpack_from('<I', DATA, va2off(codefn + 1))[0]),
                  codefn, rd(vt + 0xc), rd(vt + 0x3c), rd(vt + 0x40), rd(vt + 0x308), rd(vt + 0x30c),
                  rd(vt + 0x310), rd(vt + 0x314), rd(vt + 0x32c)))
    check('cargo_slots_%x' % vt, (rd(vt + 0xc), rd(vt + 0x3c), rd(vt + 0x40), rd(vt + 0x308), rd(vt + 0x30c),
                                  rd(vt + 0x314), rd(vt + 0x32c))
          == (0x6f587460, 0x6f582020, 0x6f5899f0, s194, 0x6f57dac0, 0x6f57e100, 0x6f4c6500), '')
    check('cargo_code_%x' % vt, bytes_at(codefn, 1) == b'\xb8' and bytes_at(codefn + 5, 1) == b'\xc3', '')
SUM.append('code getters: CargoHold=' + be4cc(0x41636172) + ' Bunker=' + be4cc(0x4162756e) + ' EntangleCargo='
           + be4cc(0x41656e63) + ' DevourCargo=' + be4cc(0x41647663) + ' MeatCargo=' + be4cc(0x416d7463)
           + ' ; FUN_6f5c5e20=' + be4cc(0x41647663))
check('devour_code_equals_exclusion_const', bytes_at(0x6f5c8fe0, 6) == bytes_at(0x6f5c5e20, 6), '')
refs_on = dword_scan(0x6f587460)
SUM.append('FUN_6f587460 dword refs: %s (== five cargo vtables slot 3)' % ['%s:0x%x' % (s, a) for s, a in refs_on])
check('onevent_refs_5_slot3', sorted(a for s, a in refs_on) == sorted(vt + 0xc for nm, vt, cf, s in cargo), str(refs_on))
check('onevent_extent', body(0x6f587460)[1] == 0x6f5874df and body(0x6f587460)[2] == 43, '')
check('tick_extent', body(0x6f57e100)[1] == 0x6f57e14a and body(0x6f57e100)[2] == 29, '')
check('dispatch_key_arith', 0xd01a2 + 0x1f == 0xd01c1, '')
dump_body('disasm_587460.txt', 0x6f587460)
dump_body('disasm_587430.txt', 0x6f587430)
dump_body('disasm_5899f0.txt', 0x6f5899f0, end=0x6f589a40)
SUM.append('(FUN_6f5899f0 extent ends at ret 0x6f589a3f; next function 0x6f589a40 follows without CC padding)')
dump_body('disasm_3f78b0.txt', 0x6f3f78b0)
dump_body('disasm_3f7410.txt', 0x6f3f7410)
SUM.append('E8 callers: FUN_6f3f78b0=%d FUN_6f3f7410=%d (generic CAbility data-field getters)'
           % (len(e8_census(0x6f3f78b0)), len(e8_census(0x6f3f7410))))
SUM.append('')

SUM.append('## D. slot28 COccupUI per-frame refresh: six gates + COccupGrid')
s28_lines, s28_end, s28_n = dump_body('disasm_3abb40.txt', 0x6f3abb40)
check('slot28_extent', s28_end == 0x6f3abdd5 and s28_n == 201, '%#x %d' % (s28_end, s28_n))
vt_grid = 0x6f992f68
g_info = col_info(rd(vt_grid - 4))
g_bases = [b[0] for b in bases_of(rd(vt_grid - 4))]
SUM.append('COccupGrid: vt=%#x COL=%#x %s extent=%d bases=%s' % (vt_grid, rd(vt_grid - 4), g_info['name'],
                                                               vt_extent(vt_grid), g_bases))
check('grid_identity', g_info['name'] == '.?AVCOccupGrid@@' and g_bases == ['.?AVCOccupGrid@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@']
      and vt_extent(vt_grid) == 27, '%s %s' % (g_info['name'], g_bases))
check('grid_slots_18_1c', (rd(vt_grid + 0x18), rd(vt_grid + 0x1c)) == (0x6f0bce40, 0x6f0bcdf0), '')
check('grid_adjacent_before_coccupui', 0x6f992f68 + 27 * 4 == 0x6f992fd8 - 4 and rd(0x6f992fd8 - 4) == 0x6fa8745c, '')
refs18 = dword_scan(0x6f0bce40)
refs1c = dword_scan(0x6f0bcdf0)
SUM.append('FUN_6f0bce40 dword refs: %d ; FUN_6f0bcdf0 dword refs: %d (CLayoutFrame shared scaled width/height getters)'
           % (len(refs18), len(refs1c)))
check('layoutframe_getter_refcounts', len(refs18) == 137 and len(refs1c) == 137, '%d %d' % (len(refs18), len(refs1c)))
vt_oc = 0x6f992fd8
check('occupui_same_getters', (rd(vt_oc + 0x18), rd(vt_oc + 0x1c)) == (0x6f0bce40, 0x6f0bcdf0), '')
SUM.append('COccupUI vt 0x6f992fd8 slot6/7 = %#x/%#x (same getters); COL 0x%x %s'
           % (rd(vt_oc + 0x18), rd(vt_oc + 0x1c), rd(vt_oc - 4), col_info(rd(vt_oc - 4))['name']))
SUM.append('')
for fn, tag in ((0x6f3831a0, 'disasm_3831a0.txt'), (0x6f3b1d80, 'disasm_3b1d80.txt'), (0x6f38f5d0, 'disasm_38f5d0.txt'),
                (0x6f0bce40, 'disasm_0bce40.txt'), (0x6f0bcdf0, 'disasm_0bcdf0.txt'), (0x6f0bce10, 'disasm_0bce10.txt')):
    dump_body(tag, fn)
check('setlit_e8_callers', sorted(e8_census(0x6f3b1d80)) == [0x6f383222, 0x6f3abbc5, 0x6f3ada59], str([hex(h) for h in e8_census(0x6f3b1d80)]))
check('setlit_extent', body(0x6f3b1d80)[1] == 0x6f3b1de9 and body(0x6f3b1d80)[2] == 37, '')
check('reset_e8_callers', e8_census(0x6f38f5d0) == [0x6f3b1da3], str([hex(h) for h in e8_census(0x6f38f5d0)]))
check('gridctor_extent', body(0x6f3831a0)[1] == 0x6f38323b and body(0x6f3831a0)[2] == 37, '')
SUM.append('colors: [0x6fb69bb0]=%#x (lit) [0x6fb69bb4]=%#x (unlit/reset)' % (rd(0x6fb69bb0), rd(0x6fb69bb4)))
check('colors', (rd(0x6fb69bb0), rd(0x6fb69bb4)) == (0xfffff010, 0x40808080), '')
resize_lines, resize_end, resize_n = dump_body('disasm_3b1630.txt', 0x6f3b1630)
check('resize_extent', resize_end == 0x6f3b18d8 and resize_n == 210, '%#x %d' % (resize_end, resize_n))
SUM.append('FUN_6f3b1630 E8 callers: %s' % ['0x%x' % h for h in e8_census(0x6f3b1630)])
check('resize_e8_callers', sorted(e8_census(0x6f3b1630)) == [0x6f3ada66, 0x6f3b1d93, 0x6f3b38df], '')
SUM.append('consts: [0x6f98636c]=%r [0x6f994e70]=%r 0x3ba3d70a=%r 0x42c80000=%r ; str@0x6f98e3bc=%r ; str@0x6f993050=%r'
           % (f32(0x6f98636c), f32(0x6f994e70), struct.unpack('<f', struct.pack('<I', 0x3ba3d70a))[0],
              struct.unpack('<f', struct.pack('<I', 0x42c80000))[0], cstr(0x6f98e3bc, 32),
              cstr(0x6f993050, 200).decode('ascii', 'replace').rsplit('\\', 1)[-1]))
bind_lines, bind_end, bind_n = dump_body('disasm_3b37f0.txt', 0x6f3b37f0, end=0x6f3b394e)
SUM.append('(FUN_6f3b37f0 extent ends at ret 4 0x6f3b394d; next function 0x6f3b3950 follows without CC padding)')
SUM.append('consts: [0x6f98da8c]=%r ; str@0x6f989524=%r ; str@0x6f98dc78=%r'
           % (f32(0x6f98da8c), cstr(0x6f989524, 32), cstr(0x6f98dc78, 32)))
SUM.append('')

SUM.append('## D2. six gates bodies')
vt_unit = 0x6fa4a704
u_info = col_info(rd(vt_unit - 4))
SUM.append('CUnit vt=%#x COL=%#x %s n=%d: vt+0xb8=%#x vt+0xfc=%#x vt+0x100=%#x vt+0x13c=%#x'
           % (vt_unit, rd(vt_unit - 4), u_info['name'], vt_extent(vt_unit), rd(vt_unit + 0xb8), rd(vt_unit + 0xfc),
              rd(vt_unit + 0x100), rd(vt_unit + 0x13c)))
check('cunit_slots', (u_info['name'], rd(vt_unit + 0xb8), rd(vt_unit + 0xfc), rd(vt_unit + 0x100), rd(vt_unit + 0x13c))
      == ('.?AVCUnit@@', 0x6f668da0, 0x6f6516e0, 0x6f6515f0, 0x6f671fc0), '')
for fn, tag in ((0x6f635190, 'disasm_635190.txt'), (0x6f671fc0, 'disasm_671fc0.txt'), (0x6f3597c0, 'disasm_3597c0.txt'),
                (0x6f6515f0, 'disasm_6515f0.txt'), (0x6f6516e0, 'disasm_6516e0.txt'), (0x6f1e8e80, 'disasm_1e8e80.txt'),
                (0x6f1e86c0, 'disasm_1e86c0.txt'), (0x6f668da0, 'disasm_668da0.txt'), (0x6f03b720, 'disasm_03b720.txt')):
    dump_body(tag, fn)
check('gate1_e8_callers_47', len(e8_census(0x6f635190)) == 47, str(len(e8_census(0x6f635190))))
check('gate5_e8_callers_20', len(e8_census(0x6f3597c0)) == 20, str(len(e8_census(0x6f3597c0))))
check('gate_extents', (body(0x6f635190)[2], body(0x6f671fc0)[2], body(0x6f3597c0)[2], body(0x6f6515f0)[2], body(0x6f6516e0)[2])
      == (14, 4, 13, 85, 49), '')
SUM.append('clamp consts (slot28 tail, in-library EV58/R374): [0x6f950d88]=%r [0x6f994ea8]=%r [0x6f994e78]=%r'
           % (f32(0x6f950d88), f32(0x6f994ea8), f32(0x6f994e78)))
SUM.append('')

SUM.append('## D3. occupancy number source: [cargo-ability + 0x74] writers/readers')
dump_body('disasm_582330.txt', 0x6f582330)
dump_body('disasm_46fbf0.txt', 0x6f46fbf0)
check('load_extent', body(0x6f582330)[1] == 0x6f582602 and body(0x6f582330)[2] == 255, '')
check('load_e8_callers', sorted(e8_census(0x6f582330)) == [0x6f56d969, 0x6f591a04, 0x6f5b95ae, 0x6f5e2175, 0x6f612a0a], str([hex(h) for h in e8_census(0x6f582330)]))
check('cargosize_extent', body(0x6f46fbf0)[1] == 0x6f46fc4a and body(0x6f46fbf0)[2] == 38, '')
SUM.append("FUN_6f61be20 = const getter %r" % be4cc(0x42706c79))
SUM.append('')

SUM.append('## Summary of findings (station-level)')
SUM.extend([
    'A. Adro class: the only Adro const body with a .rdata vtable reference is FUN_6f57e580 (mov eax,0x4164726f; ret), '
    'slot 0x6fa13678 = vt 0x6fa1365c + 0x1c (code getter slot) -> COL 0x%x .?AVCAbilityCargoDrop@@, chain '
    'CAbilityCargoDrop->CAbilitySimpleSpell->CAbilitySpell->CAbilityButton->CPower->CAbilityInterfaced->CAbility. '
    'FUN_6f57b390 (same bytes) is the E8-shared lookup-key helper (22 E8 callers), not a slot.' % col_drop,
    'B. vt+0x348 = order-id getter (basis: the order band compares its result against the host current order '
    'object [+0x24]; the class-specific bodies return 0xd00xx ids = order-id namespace per E-0250). '
    'Introduced by CAbilitySpell (CAbility base vtable has 189 slots, no such slot); '
    'base body 0x6f418180 = mov eax,[ecx]; jmp [eax+0x308] (thunk to the class order-id slot 194). '
    'CAbilityCargoDrop slot194 = FUN_6f589260 = mov eax,0xd0050; ret => Adro order id 0xd0050. '
    'Other families return constants directly: 0x6f418150=0xd00c1 (Renew) / 0x6f418160=0xd0038 (Repair) / '
    '0x6f418170=0xd00ea (Restoration) / 0x6f418140=[0x6fa4a5d8] (ModalSpell group).',
    'B2. vt+0x3cc / vt+0x3d0 = target-point out-float getters. CAbilitySimpleSpell: *arg=[this+0xf8] / *arg=[this+0x100] '
    '(0x6f418230 / 0x6f418270, ret 4); CAbilitySpell base: *arg=[0x6fbb81d4]=0.0f (0x6f418250 / 0x6f418290). '
    'CAbilityCargoDrop inherits the SimpleSpell pair (slot values pinned).',
    'B3. order band FUN_6f56feb0 middle segment: host=[this+0x30]; Adro=FUN_6f46f440(host,Adro); '
    'edx=1 iff host+[0x19c] handle pair resolves (FUN_6f044150) and [order+0x24] == Adro->vt+0x348() '
    '(i.e. the host current order IS the Adro order 0xd0050). Drop point (x,y)=[ebp-0x14],[ebp-0x10]: '
    'if arg2==0 && Adro && edx && !(slotflag&4): x=Adro->vt+0x3cc() ([Adro+0xf8]), y=Adro->vt+0x3d0() ([Adro+0x100]) '
    '(drop at the Adro target point); else fallback host->vt+0xb8(&out) (CUnit vt+0xb8 = 0x6f668da0 returns &unit+0x164) '
    '+ FUN_6f03b720 then x=out[0], y=out[1] (drop at host position). x/y roles follow position parity with the '
    'fallback pair ([ebp-0x14]<-out[0], [ebp-0x10]<-out[1]); the (x,y) naming itself is by that parity, not by a named writer.',
    'C. key 0xd01c1 chain: FUN_6f56fba0 arms cargo+0x28c (CAgentTimer, ctor write 0x6f48aafb) via '
    'FUN_6f043700(node,&delay,0xd01c1,cargo,0,0) with delay=DataField(cargo,[[cargo+0x50]]) (FUN_6f3f78b0); '
    'FUN_6f043700 = wrapper (ret 0x14): obj!=0 -> handle=FUN_6f037ca0(&obj) else reuse node->[+8]; then node->vt+8 '
    '(CAgentTimer::Start 0x6f042fc0). Start cancels old (FUN_6f0434f0), overwrites its arg2 slot with the key, '
    'allocates a timer-manager node (FUN_6f043670) whose +0x1c = key, +4 = due, +8 = timeout, +0xc = clock source, '
    '+0x10 = 0x20000 flags, +0x14 = seq, +0x18 = owner CAgentTimer; node -> [timer+0xc], target -> [timer+8]. '
    'The key is never looked up in a table: it is a tag carried in node+0x1c.',
    'C2. delivery: CAgentTimer::OnEvent (slot3 0x6f043ad0; upstream fire FUN_6f035100->FUN_6f0370f0 per E-0213) '
    'copies [mgr_evt+0x1c] (=key) into the static CAgentTimerEvent 0x6fb59820 {vt 0x6f952acc, +8 id, +0x10 timer} '
    'and calls target->vt+0xc(target,&static_event); non-periodic timers cancel themselves first. '
    'Cargo receiver = FUN_6f587460 (slot3 shared by the five cargo classes): id==0xd01a0 -> vt+0x30c (slot195 '
    'FUN_6f57dac0 death/unbind); id==0xd004f -> FUN_6f589550; id==0xd0144 -> return 1; id-0xd01a2==0 -> vt+0x310; '
    'id-0xd01a2-0x1f==0 (0xd01c1) -> vt+0x314 (slot197 FUN_6f57e100 tick); else 0. '
    'Slot203 vt+0x32c for cargo = 0x6f4c6500 (ret 4 empty stub): the cargo family consumes the timer id on slot197, '
    'not on the 0x32c timer slot used by SellItem/Harvest (E-0309/E-0256).',
    'C3. tick body FUN_6f57e100: [+0x20]&0x200 (unloading flag) ? FUN_6f56fba0(this,0,0) (drop one more + rearm) : '
    'try start: FUN_6f567f40(this,0,&n); if started -> [+0x20]|=0x800; FUN_6f581540(this,n); [+0x20]&=~0x800. '
    'FUN_6f56fba0: [+0x7c]==0 -> clear 0x200 & return; else scan 10 slots ([+0x84]+i*0xc handle pair, count '
    '[+0x224+i*4]) dec -> first zero -> FUN_6f56feb0(this,i,arg1,arg2); clear slot flags/count; dec [+0x7c]; '
    'FUN_6f0434f0(cargo+0x278); [+0x7c]==0 -> FUN_6f573780 (finish) else rearm 0xd01c1.',
    'D. slot28 FUN_6f3abb40 (661B/201 insns): [this+0x124] bound unit ref -> FUN_6f037350 -> lga+ tag & [+0x20]==0; '
    "Acar=FUN_6f46f440(unit,'Acar',1,0,1,1); IsLiveAgile FUN_6f037810; COccupGrid=[this+0x128]: "
    'FUN_6f3b1d80([Acar+0x74]) then this->FUN_6f0bd960(grid->vt+0x18()) / FUN_6f0bd7c0(grid->vt+0x1c()) '
    '(grid scaled width/height copied onto the COccupUI frame).',
    'D2. six gates (any failure -> [+0x90]=0 + vt+0x64 hide at 0x6f3abda2; all pass -> anchor/show at 0x6f3abd8e): '
    'g1 FUN_6f635190(unit)==0: unit word[+0x2e]&0x8000 && (FUN_6f30e9a0() && !(byte[game->[+0x34]+0x24]&1)) is the hide case; '
    'g2 unit->vt+0x13c()==0: CUnit 0x6f671fc0 = [unit+0x5c]>>8&1 (death bit, E-0336); '
    'g3 byte[unit+0x20]&1==0: IsUnitHidden (native 0x6f1e86c0 same expression, E-0259); '
    'g4 unit->vt+0x100(0,4)!=0: CUnit 0x6f6515f0 local-player visibility (fog branch FUN_6f1c0170 / FUN_6f1bfd10 / own FUN_6f67c3f0); '
    'sibling vt+0xfc(slot,0,4)=0x6f6516e0 is the native IsUnitVisible path (0x6f1e8e80 calls vt+0xfc); '
    'g5 FUN_6f3597c0()!=0: CGameUI!=0 && [CGameUI+0x1ac]!=0 && [CGameUI+0x1b0]!=0; '
    'g6 FUN_6f358cf0(unit_ref,&out_xy,&out_y)!=0: 3D->2D projection (R373 in-library).',
    'D3. occupancy number source = cargo ability instance [+0x74] (space used): zero at ctor 0x6f48a9a8; '
    '+= FUN_6f46fbf0(cargo,1) at load 0x6f5824f8; -= same at drop 0x6f570063 (order band) and 0x6f57dc65/0x6f57dda2 '
    '(FUN_6f57dac0); read by slot28 0x6f3abbc2 (lit count) and slot16 FUN_6f5899f0 (show when capacity!=0 && used!=0). '
    'FUN_6f46fbf0 = transport size of a unit: FindAbility(unit, FUN_6f61be20()=%r) with vt+0x370()!=0 -> [ability+0xe8], '
    'else [[unit+0x30] agile] -> FUN_6f652a40 (unit data), -1 when unknown.' % be4cc(0x42706c79),
    'D4. COccupGrid (vt 0x6f992f68, CSimpleFrame-derived): fields +0x124 TSGrowableArray of CSimpleStatusBar* cells '
    '(array +0x12c, granularity +0x130, count +0x128 per the e0264 增补八 C TSGrowableArray layout), +0x134 cell count, '
    '+0x138 last lit count, +0x13c total width. '
    'FUN_6f3b1d80(n): n>[+0x134] -> FUN_6f3b1630(n) (grow); n!=[+0x138] -> FUN_6f38f5d0 (all cells -> 0x40808080) and '
    '[+0x138]=n; then cells[0..n) -> FUN_6f0bfa30(cell,&0xfffff010). '
    'FUN_6f3b1630(n): creates CSimpleStatusBar cells (0x138B, FUN_6f0bbfa0, skin base SimpleHpBarConsoleSmall via '
    'FUN_6f324ad0+FUN_6f0bc130(..,2)), grid width = max([+0x13c],0.03f), cell width=(W-(n-1)*0.002f)/n, cell height '
    '0.005f, cell max value 100.0f, FUN_6f0bd630(grid,0) re-anchor. '
    'Bind FUN_6f3b37f0(unit): Acar lookup; fail if code==Advc (FUN_6f5c5e20, CAbilityDevourCargo); store unit ref '
    '[+0x124]; grid width = SelectionCircle.ScaleFactor * unit scale * 0.0005f -> [grid+0x13c]; capacity = '
    'trunc(FUN_6f3f7410(Acar,[Acar+0x50])) -> FUN_6f3b1630; show; register in table 0x6fbe6dd4/dd8/ddc keyed by [+0x124].',
    'ERRATA CANDIDATES (registered, original text not rewritten): (1) e0264 增补八 C names FUN_6f5899f0 as '
    'slot15 (vt+0x3c); bytes: slot15 = FUN_6f582020 (stream load body 776B), FUN_6f5899f0 = slot16 (vt+0x40) '
    '(origin: probe_render_ev103_occup_fam.py hard-codes tuple slot-VA 0x6f9b55c0 with label 0x3c; 0x6f9b55c0-0x6f9b5580=0x40). '
    '(2) e0264 增补八 续轮①/增补九 A name FUN_6f57dac0 as slot194 (vt+0x308); bytes: slot194 = 0x6f4bea70 (xor eax,eax;ret; '
    'DevourCargo/MeatCargo override return 1), FUN_6f57dac0 = slot195 (vt+0x30c), the 0xd01a0 arm target '
    '(origin: MeatCargo slot-VA 0x6fa4117c - vt 0x6fa40e70 = 0x30c).',
    'OPEN (not closed here): order names for ids 0xd0050/0xd004f not resolved (string pool 0x6f9acac0 has no pointer table in-file); '
    'Start time normalization (pool [+0x40]/[+0x44], [+0x48], FUN_6f0528b0/FUN_6f0529d0) transcribed but not named; '
    'gate1 business meaning of word[unit+0x2e] bit 0x8000 and of [game->[+0x34]+0x24] bit0 not named (runtime domain); '
    '[cargo+0x50] data-field index value and [Adro+0xf8]/[+0x100] writers not traced; '
    'host vt+0xb8 -> FUN_6f03b720 vector idiom body-level not named beyond position copy.',
])
SUM.append('')

SUM.append('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
if FAILS:
    SUM.append('FAILS:')
    for f in FAILS:
        SUM.append('  ' + f)

text = '\n'.join(SUM) + '\n'

if '--write' in sys.argv:
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('WROTE', SUMMARY)
elif '--check' in sys.argv:
    old = open(SUMMARY, 'r', encoding='utf-8').read()
    print('CHECK', 'SAME-HASH' if old == text else 'MISMATCH')
    if old != text:
        sys.exit(1)
else:
    print(text)
print('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
for f in FAILS:
    print('  FAIL:', f)
