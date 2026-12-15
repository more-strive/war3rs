#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_cargo_timer_ev.py — CARGO-TIMER-EV 载货订单 id 名字解析与 CAgentTimer 时基取证窗零桥探针。

面（render 台账 w44 第 110 轮；消费本档 R109〔e0264 增补十〕沿留①②）：
  ① 订单 id 0xd0050／0xd004f 的名字：按在库同算法（E-0310 Q4／probe_e0310_spell_static.py）复核
     静态注册体 FUN_6f46a570 的 348 对注册（PUSH 名串／PUSH id／CALL FUN_6f1c9820），定点钉
     unload／unloadall 两对与货运族邻对；同串第二注册面（FUN_6f6c5a20，348 callers）形态登记。
  ② CAgentTimer::Start（slot2 0x6f042fc0）时基归一站级全形：队列选择（[mgr+0x40]／[mgr+0x44]）
     →模数上限钳（[队+0x48]）→eps 下限钳→due＝钟＋时长→序号→节点装配→入堆 sift-up；两队列
     创建体／构造体／Agile 单例创建链／两驱动门体／族1 步进薄壳与模钟步进体／CRT thunk 常量。
  ③ 归一直线段 [0x6f042fec,0x6f043052) 的 uc_emu32 真字节小向量（段内仅软减／软加两体＋其 bsr 归一体
     0x6f052b50〔29B/13 条无循环〕真字节；每向量 ≤ 512 条指令预算；对拍独立 IEEE f32 模型）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋unicorn 执行段内真字节）；不启动任何进程、
不 attach、零运行期探针、零视觉判读、零 crates 触碰。

运行：python -I evidence/parsers/probe_cargo_timer_ev.py [--write|--check]
摘要：evidence/summaries/cargo-timer-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/cargo-timer-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'cargo-timer-ev.txt')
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
    return DATA[o:o + cap].split(b'\x00')[0].decode('latin-1')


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


def rel_census(target, opcode):
    """全 .text 对齐前置扫 opcode＋rel32（E8 直调／E9 尾跳），站＝opcode 地址。"""
    hits = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.text':
            continue
        blob = DATA[raw:raw + rsize]
        i = 0
        while True:
            i = blob.find(bytes([opcode]), i)
            if i < 0 or i + 5 > len(blob):
                break
            if sva + i + 5 + struct.unpack_from('<i', blob, i + 1)[0] == target:
                hits.append(sva + i)
            i += 1
    return hits


def e8_census(target):
    return rel_census(target, 0xE8)


def e9_census(target):
    return rel_census(target, 0xE9)


def disasm(start, cap):
    o = va2off(start)
    return [(i.address, i.size, i.mnemonic, i.op_str) for i in MD.disasm(DATA[o:o + cap], start)]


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


def ins_at(va):
    return disasm(va, 16)[0]


def f32b(x):
    return struct.unpack('<I', struct.pack('<f', x))[0]


def bits_f(b):
    return struct.unpack('<f', struct.pack('<I', b))[0]


def hx(v):
    return '0x%08x' % v


def hlist(lst):
    return '[' + ', '.join(hx(v) for v in lst) + ']'


SUM.append('# CARGO-TIMER-EV 摘要：载货订单 id 名字解析＋CAgentTimer::Start 时基归一（render 台账 w44 第 110 轮·E-0264 增补十一）')
SUM.append('target Game.dll sha256 %s' % DLL_SHA)
SUM.append('capstone %s ; ImageBase %s ; sections %s' % (
    capstone.__version__, hx(BASE),
    ' '.join('%s@%s+%x' % (n, hx(v), s) for n, v, s, _r, _rs in SECS)))
SUM.append('mode: zero-bridge PE byte read + capstone disasm + uc_emu32 true-byte block vectors; no War3.exe launch/attach/runtime probe')
SUM.append('')
SUM.append('== 0 站级钉值 ==')

PINS = [
    # ---- A 订单名静态注册体 FUN_6f46a570 前 6 条（首对 attack） ----
    (0x6f46a570, 'push', 'esi', 'A 订单名静态注册体 FUN_6f46a570 前 6 条（首对 attack）'),
    (0x6f46a571, 'mov', 'esi, dword ptr [0x6fbe4238]'),
    (0x6f46a577, 'mov', 'ecx, esi'),
    (0x6f46a579, 'push', '0x6f9acac0'),
    (0x6f46a57e, 'push', '0xd000f'),
    (0x6f46a583, 'call', '0x6f1c9820'),
    # ---- A 注册体内 unload/unloadall 两对 ----
    (0x6f46a731, 'push', '0x6f9acbf4', 'A 注册体内 unload/unloadall 两对'),
    (0x6f46a736, 'push', '0xd004f'),
    (0x6f46a73d, 'call', '0x6f1c9820'),
    (0x6f46a742, 'push', '0x6f9acbfc'),
    (0x6f46a747, 'push', '0xd0050'),
    (0x6f46a74e, 'call', '0x6f1c9820'),
    # ---- A 'Adro' slot194 订单 id getter ----
    (0x6f589260, 'mov', 'eax, 0xd0050', "A 'Adro' slot194 订单 id getter"),
    (0x6f589265, 'ret', ''),
    # ---- A 五货运类共享 slot3 分派体 全体 [0x6f587460,0x6f5874df) 127B/43 条 ----
    (0x6f587460, 'push', 'ebp', 'A 五货运类共享 slot3 分派体 全体 [0x6f587460,0x6f5874df) 127B/43 条'),
    (0x6f587461, 'mov', 'ebp, esp'),
    (0x6f587463, 'mov', 'edx, dword ptr [ebp + 8]'),
    (0x6f587466, 'mov', 'eax, dword ptr [edx + 8]'),
    (0x6f587469, 'cmp', 'eax, 0xd01a0'),
    (0x6f58746e, 'ja', '0x6f5874aa'),
    (0x6f587470, 'je', '0x6f587498'),
    (0x6f587472, 'cmp', 'eax, 0xd004f'),
    (0x6f587477, 'je', '0x6f587489'),
    (0x6f587479, 'cmp', 'eax, 0xd0144'),
    (0x6f58747e, 'jne', '0x6f5874b6'),
    (0x6f587480, 'mov', 'eax, 1'),
    (0x6f587485, 'pop', 'ebp'),
    (0x6f587486, 'ret', '4'),
    (0x6f587489, 'push', 'edx'),
    (0x6f58748a, 'call', '0x6f589550'),
    (0x6f58748f, 'mov', 'eax, 1'),
    (0x6f587494, 'pop', 'ebp'),
    (0x6f587495, 'ret', '4'),
    (0x6f587498, 'mov', 'eax, dword ptr [ecx]'),
    (0x6f58749a, 'push', 'edx'),
    (0x6f58749b, 'call', 'dword ptr [eax + 0x30c]'),
    (0x6f5874a1, 'mov', 'eax, 1'),
    (0x6f5874a6, 'pop', 'ebp'),
    (0x6f5874a7, 'ret', '4'),
    (0x6f5874aa, 'sub', 'eax, 0xd01a2'),
    (0x6f5874af, 'je', '0x6f5874cd'),
    (0x6f5874b1, 'sub', 'eax, 0x1f'),
    (0x6f5874b4, 'je', '0x6f5874bc'),
    (0x6f5874b6, 'xor', 'eax, eax'),
    (0x6f5874b8, 'pop', 'ebp'),
    (0x6f5874b9, 'ret', '4'),
    (0x6f5874bc, 'mov', 'eax, dword ptr [ecx]'),
    (0x6f5874be, 'call', 'dword ptr [eax + 0x314]'),
    (0x6f5874c4, 'mov', 'eax, 1'),
    (0x6f5874c9, 'pop', 'ebp'),
    (0x6f5874ca, 'ret', '4'),
    (0x6f5874cd, 'mov', 'eax, dword ptr [ecx]'),
    (0x6f5874cf, 'push', 'edx'),
    (0x6f5874d0, 'call', 'dword ptr [eax + 0x310]'),
    (0x6f5874d6, 'mov', 'eax, 1'),
    (0x6f5874db, 'pop', 'ebp'),
    (0x6f5874dc, 'ret', '4'),
    # ---- B CAgentTimer::Start（slot2） 全体 [0x6f042fc0,0x6f0430cb) 267B/99 条 ----
    (0x6f042fc0, 'push', 'ebp', 'B CAgentTimer::Start（slot2） 全体 [0x6f042fc0,0x6f0430cb) 267B/99 条'),
    (0x6f042fc1, 'mov', 'ebp, esp'),
    (0x6f042fc3, 'push', 'ecx'),
    (0x6f042fc4, 'push', 'ebx'),
    (0x6f042fc5, 'push', 'esi'),
    (0x6f042fc6, 'mov', 'esi, dword ptr [0x6fbb82bc]'),
    (0x6f042fcc, 'push', 'edi'),
    (0x6f042fcd, 'mov', 'edi, ecx'),
    (0x6f042fcf, 'cmp', 'dword ptr [edi + 0xc], 0'),
    (0x6f042fd3, 'je', '0x6f042fda'),
    (0x6f042fd5, 'call', '0x6f0434f0'),
    (0x6f042fda, 'cmp', 'dword ptr [ebp + 0x18], 0'),
    (0x6f042fde, 'je', '0x6f042fe9'),
    (0x6f042fe0, 'or', 'dword ptr [edi + 0x10], 4'),
    (0x6f042fe4, 'mov', 'esi, dword ptr [esi + 0x44]'),
    (0x6f042fe7, 'jmp', '0x6f042fec'),
    (0x6f042fe9, 'mov', 'esi, dword ptr [esi + 0x40]'),
    (0x6f042fec, 'mov', 'eax, dword ptr [ebp + 0xc]'),
    (0x6f042fef, 'mov', 'ecx, dword ptr [esi + 0x48]'),
    (0x6f042ff2, 'mov', 'dword ptr [ebp - 4], ecx'),
    (0x6f042ff5, 'xor', 'ecx, ecx'),
    (0x6f042ff7, 'mov', 'eax, dword ptr [eax]'),
    (0x6f042ff9, 'mov', 'dword ptr [ebp + 0x18], eax'),
    (0x6f042ffc, 'movss', 'xmm0, dword ptr [ebp + 0x18]'),
    (0x6f043001, 'comiss', 'xmm0, dword ptr [ebp - 4]'),
    (0x6f043005, 'setae', 'cl'),
    (0x6f043008, 'test', 'ecx, ecx'),
    (0x6f04300a, 'je', '0x6f04301e'),
    (0x6f04300c, 'push', '0x6fb59398'),
    (0x6f043011, 'lea', 'edx, [ebp - 4]'),
    (0x6f043014, 'lea', 'ecx, [ebp + 0x18]'),
    (0x6f043017, 'call', '0x6f0528b0'),
    (0x6f04301c, 'mov', 'eax, dword ptr [eax]'),
    (0x6f04301e, 'movss', 'xmm0, dword ptr [0x6fb59394]'),
    (0x6f043026, 'lea', 'edx, [esi + 0x40]'),
    (0x6f043029, 'mov', 'ecx, dword ptr [ebp + 0x10]'),
    (0x6f04302c, 'mov', 'dword ptr [ebp + 0x18], eax'),
    (0x6f04302f, 'comiss', 'xmm0, dword ptr [ebp + 0x18]'),
    (0x6f043033, 'mov', 'dword ptr [ebp + 0xc], ecx'),
    (0x6f043036, 'lea', 'ecx, [ebp + 0x10]'),
    (0x6f043039, 'cmova', 'eax, dword ptr [0x6fb59394]'),
    (0x6f043040, 'inc', 'dword ptr [esi + 0x50]'),
    (0x6f043043, 'push', 'dword ptr [esi + 0x50]'),
    (0x6f043046, 'mov', 'dword ptr [ebp + 0x18], eax'),
    (0x6f043049, 'lea', 'eax, [ebp + 0x18]'),
    (0x6f04304c, 'push', 'eax'),
    (0x6f04304d, 'call', '0x6f0529d0'),
    (0x6f043052, 'push', 'eax'),
    (0x6f043053, 'mov', 'eax, dword ptr [ebp + 0x18]'),
    (0x6f043056, 'push', 'ecx'),
    (0x6f043057, 'mov', 'edx, esp'),
    (0x6f043059, 'mov', 'ecx, esi'),
    (0x6f04305b, 'mov', 'dword ptr [edx], eax'),
    (0x6f04305d, 'lea', 'eax, [ebp + 0xc]'),
    (0x6f043060, 'push', 'eax'),
    (0x6f043061, 'push', 'edi'),
    (0x6f043062, 'call', '0x6f043670'),
    (0x6f043067, 'cmp', 'dword ptr [ebp + 0x14], 0'),
    (0x6f04306b, 'mov', 'dword ptr [edi + 0xc], eax'),
    (0x6f04306e, 'je', '0x6f043078'),
    (0x6f043070, 'or', 'dword ptr [edi + 0x10], 2'),
    (0x6f043074, 'or', 'dword ptr [eax + 0x10], 1'),
    (0x6f043078, 'mov', 'ebx, dword ptr [ebp + 8]'),
    (0x6f04307b, 'test', 'ebx, ebx'),
    (0x6f04307d, 'je', '0x6f04309e'),
    (0x6f04307f, 'call', '0x6f038ad0'),
    (0x6f043084, 'mov', 'edx, dword ptr [ebx]'),
    (0x6f043086, 'mov', 'ecx, ebx'),
    (0x6f043088, 'mov', 'esi, eax'),
    (0x6f04308a, 'call', 'dword ptr [edx + 0x1c]'),
    (0x6f04308d, 'mov', 'edx, esi'),
    (0x6f04308f, 'mov', 'ecx, eax'),
    (0x6f043091, 'call', '0x6f02fbf0'),
    (0x6f043096, 'test', 'eax, eax'),
    (0x6f043098, 'je', '0x6f04309e'),
    (0x6f04309a, 'mov', 'esi, ebx'),
    (0x6f04309c, 'jmp', '0x6f0430a0'),
    (0x6f04309e, 'xor', 'esi, esi'),
    (0x6f0430a0, 'mov', 'ecx, dword ptr [edi + 8]'),
    (0x6f0430a3, 'cmp', 'ecx, esi'),
    (0x6f0430a5, 'je', '0x6f0430c2'),
    (0x6f0430a7, 'test', 'ecx, ecx'),
    (0x6f0430a9, 'je', '0x6f0430b4'),
    (0x6f0430ab, 'dec', 'dword ptr [ecx + 4]'),
    (0x6f0430ae, 'jne', '0x6f0430b4'),
    (0x6f0430b0, 'mov', 'eax, dword ptr [ecx]'),
    (0x6f0430b2, 'call', 'dword ptr [eax]'),
    (0x6f0430b4, 'test', 'esi, esi'),
    (0x6f0430b6, 'je', '0x6f0430bf'),
    (0x6f0430b8, 'test', 'ebx, ebx'),
    (0x6f0430ba, 'je', '0x6f0430bf'),
    (0x6f0430bc, 'inc', 'dword ptr [ebx + 4]'),
    (0x6f0430bf, 'mov', 'dword ptr [edi + 8], esi'),
    (0x6f0430c2, 'pop', 'edi'),
    (0x6f0430c3, 'pop', 'esi'),
    (0x6f0430c4, 'pop', 'ebx'),
    (0x6f0430c5, 'mov', 'esp, ebp'),
    (0x6f0430c7, 'pop', 'ebp'),
    (0x6f0430c8, 'ret', '0x14'),
    # ---- B 族1 堆首入包装体（节点装配） 全体 [0x6f043670,0x6f0436ef) 127B/45 条 ----
    (0x6f043670, 'push', 'ebp', 'B 族1 堆首入包装体（节点装配） 全体 [0x6f043670,0x6f0436ef) 127B/45 条'),
    (0x6f043671, 'mov', 'ebp, esp'),
    (0x6f043673, 'push', 'esi'),
    (0x6f043674, 'push', 'edi'),
    (0x6f043675, 'mov', 'edi, ecx'),
    (0x6f043677, 'mov', 'edx, dword ptr [edi + 0x38]'),
    (0x6f04367a, 'test', 'edx, edx'),
    (0x6f04367c, 'jne', '0x6f043692'),
    (0x6f04367e, 'push', '-2'),
    (0x6f043680, 'push', '0x6fb7a8e0'),
    (0x6f043685, 'push', 'edx'),
    (0x6f043686, 'lea', 'ecx, [edi + 0x24]'),
    (0x6f043689, 'call', '0x6f04d150'),
    (0x6f04368e, 'mov', 'edx, eax'),
    (0x6f043690, 'jmp', '0x6f043697'),
    (0x6f043692, 'mov', 'eax, dword ptr [edx]'),
    (0x6f043694, 'mov', 'dword ptr [edi + 0x38], eax'),
    (0x6f043697, 'inc', 'dword ptr [edi + 0x3c]'),
    (0x6f04369a, 'lea', 'esi, [edx + 4]'),
    (0x6f04369d, 'mov', 'dword ptr [esi], 0'),
    (0x6f0436a3, 'mov', 'eax, dword ptr [0x6fbb81d4]'),
    (0x6f0436a8, 'mov', 'dword ptr [esi + 4], eax'),
    (0x6f0436ab, 'mov', 'eax, dword ptr [ebp + 0x10]'),
    (0x6f0436ae, 'mov', 'dword ptr [esi + 8], eax'),
    (0x6f0436b1, 'mov', 'eax, dword ptr [ebp + 0x18]'),
    (0x6f0436b4, 'mov', 'dword ptr [esi + 0x14], eax'),
    (0x6f0436b7, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f0436ba, 'mov', 'dword ptr [esi + 0x18], eax'),
    (0x6f0436bd, 'mov', 'eax, dword ptr [ebp + 0xc]'),
    (0x6f0436c0, 'mov', 'dword ptr [esi + 0x10], 0'),
    (0x6f0436c7, 'mov', 'dword ptr [esi + 0xc], edi'),
    (0x6f0436ca, 'push', 'esi'),
    (0x6f0436cb, 'mov', 'ecx, dword ptr [eax]'),
    (0x6f0436cd, 'mov', 'dword ptr [esi + 0x1c], ecx'),
    (0x6f0436d0, 'mov', 'ecx, dword ptr [ebp + 0x14]'),
    (0x6f0436d3, 'mov', 'ecx, dword ptr [ecx]'),
    (0x6f0436d5, 'mov', 'dword ptr [esi + 4], ecx'),
    (0x6f0436d8, 'lea', 'ecx, [edi + 4]'),
    (0x6f0436db, 'mov', 'dword ptr [esi + 0x10], 0x20000'),
    (0x6f0436e2, 'call', '0x6f032650'),
    (0x6f0436e7, 'pop', 'edi'),
    (0x6f0436e8, 'mov', 'eax, esi'),
    (0x6f0436ea, 'pop', 'esi'),
    (0x6f0436eb, 'pop', 'ebp'),
    (0x6f0436ec, 'ret', '0x14'),
    # ---- B 族1 入堆 sift-up 原语 全体 [0x6f032650,0x6f0326f1) 161B/69 条 ----
    (0x6f032650, 'push', 'ebp', 'B 族1 入堆 sift-up 原语 全体 [0x6f032650,0x6f0326f1) 161B/69 条'),
    (0x6f032651, 'mov', 'ebp, esp'),
    (0x6f032653, 'sub', 'esp, 8'),
    (0x6f032656, 'push', 'edi'),
    (0x6f032657, 'push', '1'),
    (0x6f032659, 'push', '0'),
    (0x6f03265b, 'mov', 'edi, ecx'),
    (0x6f03265d, 'call', '0x6f032c60'),
    (0x6f032662, 'mov', 'edx, dword ptr [edi + 0x1c]'),
    (0x6f032665, 'dec', 'edx'),
    (0x6f032666, 'cmp', 'edx, 1'),
    (0x6f032669, 'jbe', '0x6f0326e1'),
    (0x6f03266b, 'push', 'ebx'),
    (0x6f03266c, 'mov', 'ebx, dword ptr [ebp + 8]'),
    (0x6f03266f, 'push', 'esi'),
    (0x6f032670, 'mov', 'esi, dword ptr [edi + 0xc]'),
    (0x6f032673, 'mov', 'ecx, edx'),
    (0x6f032675, 'mov', 'eax, dword ptr [ebx + 4]'),
    (0x6f032678, 'shr', 'ecx, 1'),
    (0x6f03267a, 'mov', 'dword ptr [ebp - 4], eax'),
    (0x6f03267d, 'movss', 'xmm0, dword ptr [ebp - 4]'),
    (0x6f032682, 'mov', 'eax, dword ptr [esi + ecx*4]'),
    (0x6f032685, 'mov', 'eax, dword ptr [eax + 4]'),
    (0x6f032688, 'mov', 'dword ptr [ebp - 8], eax'),
    (0x6f03268b, 'movss', 'xmm1, dword ptr [ebp - 8]'),
    (0x6f032690, 'ucomiss', 'xmm0, xmm1'),
    (0x6f032693, 'lahf', ''),
    (0x6f032694, 'test', 'ah, 0x44'),
    (0x6f032697, 'jnp', '0x6f0326a3'),
    (0x6f032699, 'xor', 'eax, eax'),
    (0x6f03269b, 'comiss', 'xmm1, xmm0'),
    (0x6f03269e, 'seta', 'al'),
    (0x6f0326a1, 'jmp', '0x6f0326b3'),
    (0x6f0326a3, 'mov', 'eax, dword ptr [ebx + 0x14]'),
    (0x6f0326a6, 'mov', 'ebx, dword ptr [esi + ecx*4]'),
    (0x6f0326a9, 'cmp', 'eax, dword ptr [ebx + 0x14]'),
    (0x6f0326ac, 'mov', 'ebx, dword ptr [ebp + 8]'),
    (0x6f0326af, 'sbb', 'eax, eax'),
    (0x6f0326b1, 'neg', 'eax'),
    (0x6f0326b3, 'test', 'eax, eax'),
    (0x6f0326b5, 'je', '0x6f0326d3'),
    (0x6f0326b7, 'mov', 'eax, dword ptr [esi + ecx*4]'),
    (0x6f0326ba, 'mov', 'dword ptr [esi + edx*4], eax'),
    (0x6f0326bd, 'mov', 'edx, ecx'),
    (0x6f0326bf, 'cmp', 'edx, 1'),
    (0x6f0326c2, 'ja', '0x6f032670'),
    (0x6f0326c4, 'mov', 'eax, dword ptr [edi + 0xc]'),
    (0x6f0326c7, 'pop', 'esi'),
    (0x6f0326c8, 'mov', 'dword ptr [eax + edx*4], ebx'),
    (0x6f0326cb, 'pop', 'ebx'),
    (0x6f0326cc, 'pop', 'edi'),
    (0x6f0326cd, 'mov', 'esp, ebp'),
    (0x6f0326cf, 'pop', 'ebp'),
    (0x6f0326d0, 'ret', '4'),
    (0x6f0326d3, 'mov', 'eax, esi'),
    (0x6f0326d5, 'pop', 'esi'),
    (0x6f0326d6, 'mov', 'dword ptr [eax + edx*4], ebx'),
    (0x6f0326d9, 'pop', 'ebx'),
    (0x6f0326da, 'pop', 'edi'),
    (0x6f0326db, 'mov', 'esp, ebp'),
    (0x6f0326dd, 'pop', 'ebp'),
    (0x6f0326de, 'ret', '4'),
    (0x6f0326e1, 'mov', 'ecx, dword ptr [edi + 0xc]'),
    (0x6f0326e4, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f0326e7, 'pop', 'edi'),
    (0x6f0326e8, 'mov', 'dword ptr [ecx + edx*4], eax'),
    (0x6f0326eb, 'mov', 'esp, ebp'),
    (0x6f0326ed, 'pop', 'ebp'),
    (0x6f0326ee, 'ret', '4'),
    # ---- B CAgentTimer 撤防体 全体 [0x6f0434f0,0x6f04352b) 59B/20 条 ----
    (0x6f0434f0, 'push', 'esi', 'B CAgentTimer 撤防体 全体 [0x6f0434f0,0x6f04352b) 59B/20 条'),
    (0x6f0434f1, 'mov', 'esi, ecx'),
    (0x6f0434f3, 'mov', 'eax, dword ptr [esi + 0xc]'),
    (0x6f0434f6, 'test', 'eax, eax'),
    (0x6f0434f8, 'je', '0x6f043507'),
    (0x6f0434fa, 'test', 'byte ptr [eax + 0x12], 1'),
    (0x6f0434fe, 'jne', '0x6f043507'),
    (0x6f043500, 'or', 'dword ptr [eax + 0x10], 0x10000'),
    (0x6f043507, 'mov', 'dword ptr [esi + 0xc], 0'),
    (0x6f04350e, 'mov', 'ecx, dword ptr [esi + 8]'),
    (0x6f043511, 'test', 'ecx, ecx'),
    (0x6f043513, 'je', '0x6f043525'),
    (0x6f043515, 'dec', 'dword ptr [ecx + 4]'),
    (0x6f043518, 'jne', '0x6f04351e'),
    (0x6f04351a, 'mov', 'eax, dword ptr [ecx]'),
    (0x6f04351c, 'call', 'dword ptr [eax]'),
    (0x6f04351e, 'mov', 'dword ptr [esi + 8], 0'),
    (0x6f043525, 'and', 'dword ptr [esi + 0x10], 0xfffffff9'),
    (0x6f043529, 'pop', 'esi'),
    (0x6f04352a, 'ret', ''),
    # ---- B Extended StartCore 队列选择／eps 钳／零模数钳 ----
    (0x6f043102, 'mov', 'eax, dword ptr [esi + 0x44]', 'B Extended StartCore 队列选择／eps 钳／零模数钳'),
    (0x6f043107, 'mov', 'eax, dword ptr [esi + 0x40]'),
    (0x6f043115, 'mov', 'ecx, 0x6fbb8324'),
    (0x6f04311c, 'call', '0x6f052f30'),
    (0x6f043137, 'call', '0x6f053df0'),
    (0x6f04315f, 'movss', 'xmm0, dword ptr [0x6fb59394]'),
    (0x6f043176, 'cmova', 'eax, dword ptr [0x6fb59394]'),
    (0x6f04318a, 'call', '0x6f0529d0'),
    (0x6f04319f, 'call', '0x6f043670'),
    (0x6f0431b0, 'movss', 'xmm0, dword ptr [0x6fb59394]'),
    (0x6f0431c5, 'cmova', 'eax, dword ptr [0x6fb59394]'),
    (0x6f0431d9, 'call', '0x6f0529d0'),
    (0x6f0431ee, 'call', '0x6f043670'),
    # ---- B 两队列创建体（Agile ctor 调用） 全体 [0x6f031ce0,0x6f031dee) 270B/79 条 ----
    (0x6f031ce0, 'push', 'ebp', 'B 两队列创建体（Agile ctor 调用） 全体 [0x6f031ce0,0x6f031dee) 270B/79 条'),
    (0x6f031ce1, 'mov', 'ebp, esp'),
    (0x6f031ce3, 'push', '-1'),
    (0x6f031ce5, 'push', '0x6f8afdb2'),
    (0x6f031cea, 'mov', 'eax, dword ptr fs:[0]'),
    (0x6f031cf0, 'push', 'eax'),
    (0x6f031cf1, 'sub', 'esp, 8'),
    (0x6f031cf4, 'push', 'esi'),
    (0x6f031cf5, 'push', 'edi'),
    (0x6f031cf6, 'mov', 'eax, dword ptr [0x6fb6a774]'),
    (0x6f031cfb, 'xor', 'eax, ebp'),
    (0x6f031cfd, 'push', 'eax'),
    (0x6f031cfe, 'lea', 'eax, [ebp - 0xc]'),
    (0x6f031d01, 'mov', 'dword ptr fs:[0], eax'),
    (0x6f031d07, 'mov', 'edi, ecx'),
    (0x6f031d09, 'mov', 'ecx, 0x69707365'),
    (0x6f031d0e, 'call', '0x6f0337f0'),
    (0x6f031d13, 'call', '0x6f033890'),
    (0x6f031d18, 'mov', 'esi, dword ptr [0x6fbc5fb0]'),
    (0x6f031d1e, 'mov', 'ecx, esi'),
    (0x6f031d20, 'push', '0x6f0307e0'),
    (0x6f031d25, 'call', '0x6f1092e0'),
    (0x6f031d2a, 'push', '0x6f02f040'),
    (0x6f031d2f, 'mov', 'ecx, esi'),
    (0x6f031d31, 'call', '0x6f1093f0'),
    (0x6f031d36, 'push', '0'),
    (0x6f031d38, 'push', '0x182'),
    (0x6f031d3d, 'push', '0x6f952328'),
    (0x6f031d42, 'push', '0x54'),
    (0x6f031d44, 'call', '0x6f120628'),
    (0x6f031d49, 'mov', 'dword ptr [ebp - 0x10], eax'),
    (0x6f031d4c, 'mov', 'dword ptr [ebp - 0x14], eax'),
    (0x6f031d4f, 'mov', 'dword ptr [ebp - 4], 0'),
    (0x6f031d56, 'test', 'eax, eax'),
    (0x6f031d58, 'je', '0x6f031d77'),
    (0x6f031d5a, 'push', '0x80'),
    (0x6f031d5f, 'push', '0x6f952364'),
    (0x6f031d64, 'push', '0x6f952384'),
    (0x6f031d69, 'push', '0x6fbb8268'),
    (0x6f031d6e, 'mov', 'ecx, eax'),
    (0x6f031d70, 'call', '0x6f02c790'),
    (0x6f031d75, 'jmp', '0x6f031d79'),
    (0x6f031d77, 'xor', 'eax, eax'),
    (0x6f031d79, 'push', '0'),
    (0x6f031d7b, 'push', '0x188'),
    (0x6f031d80, 'push', '0x6f952328'),
    (0x6f031d85, 'mov', 'dword ptr [edi + 0x40], eax'),
    (0x6f031d88, 'or', 'dword ptr [eax + 0x4c], 0x1000'),
    (0x6f031d8f, 'push', '0x54'),
    (0x6f031d91, 'call', '0x6f120628'),
    (0x6f031d96, 'mov', 'dword ptr [ebp - 0x14], eax'),
    (0x6f031d99, 'mov', 'dword ptr [ebp - 0x10], eax'),
    (0x6f031d9c, 'mov', 'dword ptr [ebp - 4], 1'),
    (0x6f031da3, 'test', 'eax, eax'),
    (0x6f031da5, 'je', '0x6f031dd6'),
    (0x6f031da7, 'push', '0x80'),
    (0x6f031dac, 'push', '0x6f9523a0'),
    (0x6f031db1, 'push', '0x6f9523c4'),
    (0x6f031db6, 'push', '0x6fbb8268'),
    (0x6f031dbb, 'mov', 'ecx, eax'),
    (0x6f031dbd, 'call', '0x6f02c790'),
    (0x6f031dc2, 'mov', 'dword ptr [edi + 0x44], eax'),
    (0x6f031dc5, 'mov', 'ecx, dword ptr [ebp - 0xc]'),
    (0x6f031dc8, 'mov', 'dword ptr fs:[0], ecx'),
    (0x6f031dcf, 'pop', 'ecx'),
    (0x6f031dd0, 'pop', 'edi'),
    (0x6f031dd1, 'pop', 'esi'),
    (0x6f031dd2, 'mov', 'esp, ebp'),
    (0x6f031dd4, 'pop', 'ebp'),
    (0x6f031dd5, 'ret', ''),
    (0x6f031dd6, 'mov', 'dword ptr [edi + 0x44], 0'),
    (0x6f031ddd, 'mov', 'ecx, dword ptr [ebp - 0xc]'),
    (0x6f031de0, 'mov', 'dword ptr fs:[0], ecx'),
    (0x6f031de7, 'pop', 'ecx'),
    (0x6f031de8, 'pop', 'edi'),
    (0x6f031de9, 'pop', 'esi'),
    (0x6f031dea, 'mov', 'esp, ebp'),
    (0x6f031dec, 'pop', 'ebp'),
    (0x6f031ded, 'ret', ''),
    # ---- B 队列构造体 全体 [0x6f02c790,0x6f02c85c) 204B/59 条 ----
    (0x6f02c790, 'push', 'ebp', 'B 队列构造体 全体 [0x6f02c790,0x6f02c85c) 204B/59 条'),
    (0x6f02c791, 'mov', 'ebp, esp'),
    (0x6f02c793, 'push', '-1'),
    (0x6f02c795, 'push', '0x6f8af8bb'),
    (0x6f02c79a, 'mov', 'eax, dword ptr fs:[0]'),
    (0x6f02c7a0, 'push', 'eax'),
    (0x6f02c7a1, 'sub', 'esp, 0x10'),
    (0x6f02c7a4, 'push', 'esi'),
    (0x6f02c7a5, 'push', 'edi'),
    (0x6f02c7a6, 'mov', 'eax, dword ptr [0x6fb6a774]'),
    (0x6f02c7ab, 'xor', 'eax, ebp'),
    (0x6f02c7ad, 'push', 'eax'),
    (0x6f02c7ae, 'lea', 'eax, [ebp - 0xc]'),
    (0x6f02c7b1, 'mov', 'dword ptr fs:[0], eax'),
    (0x6f02c7b7, 'mov', 'edi, ecx'),
    (0x6f02c7b9, 'mov', 'dword ptr [ebp - 0x10], edi'),
    (0x6f02c7bc, 'push', '0'),
    (0x6f02c7be, 'push', '0'),
    (0x6f02c7c0, 'lea', 'esi, [edi + 4]'),
    (0x6f02c7c3, 'mov', 'dword ptr [ebp - 4], 0'),
    (0x6f02c7ca, 'push', '0'),
    (0x6f02c7cc, 'lea', 'eax, [ebp - 0x1c]'),
    (0x6f02c7cf, 'mov', 'dword ptr [edi], 0x6f952360'),
    (0x6f02c7d5, 'push', 'eax'),
    (0x6f02c7d6, 'mov', 'ecx, esi'),
    (0x6f02c7d8, 'mov', 'dword ptr [ebp - 0x1c], 0x40'),
    (0x6f02c7df, 'mov', 'dword ptr [ebp - 0x18], 0x40'),
    (0x6f02c7e6, 'mov', 'dword ptr [ebp - 0x14], esi'),
    (0x6f02c7e9, 'call', '0x6f02c430'),
    (0x6f02c7ee, 'push', '1'),
    (0x6f02c7f0, 'push', '0'),
    (0x6f02c7f2, 'mov', 'ecx, esi'),
    (0x6f02c7f4, 'mov', 'byte ptr [ebp - 4], 1'),
    (0x6f02c7f8, 'mov', 'dword ptr [esi], 0x6f952358'),
    (0x6f02c7fe, 'call', '0x6f032c60'),
    (0x6f02c803, 'push', 'dword ptr [ebp + 0x14]'),
    (0x6f02c806, 'lea', 'ecx, [edi + 0x24]'),
    (0x6f02c809, 'mov', 'byte ptr [ebp - 4], 2'),
    (0x6f02c80d, 'push', '0x24'),
    (0x6f02c80f, 'call', '0x6f04d0a0'),
    (0x6f02c814, 'mov', 'dword ptr [edi + 0x38], 0'),
    (0x6f02c81b, 'mov', 'dword ptr [edi + 0x3c], 0'),
    (0x6f02c822, 'mov', 'eax, dword ptr [0x6fbb81d4]'),
    (0x6f02c827, 'mov', 'dword ptr [edi + 0x40], eax'),
    (0x6f02c82a, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f02c82d, 'mov', 'dword ptr [edi + 0x44], 0'),
    (0x6f02c834, 'mov', 'eax, dword ptr [eax]'),
    (0x6f02c836, 'mov', 'dword ptr [edi + 0x48], eax'),
    (0x6f02c839, 'mov', 'eax, edi'),
    (0x6f02c83b, 'mov', 'dword ptr [edi + 0x4c], 0'),
    (0x6f02c842, 'mov', 'dword ptr [edi + 0x50], 0'),
    (0x6f02c849, 'mov', 'ecx, dword ptr [ebp - 0xc]'),
    (0x6f02c84c, 'mov', 'dword ptr fs:[0], ecx'),
    (0x6f02c853, 'pop', 'ecx'),
    (0x6f02c854, 'pop', 'edi'),
    (0x6f02c855, 'pop', 'esi'),
    (0x6f02c856, 'mov', 'esp, ebp'),
    (0x6f02c858, 'pop', 'ebp'),
    (0x6f02c859, 'ret', '0x10'),
    # ---- B Agile mgr 构造体选站 ----
    (0x6f02cf2f, 'mov', 'dword ptr [edi], 0x6f95221c', 'B Agile mgr 构造体选站'),
    (0x6f02cf3a, 'mov', 'dword ptr [edi + 0xc], 0x6f952208'),
    (0x6f02cfbd, 'call', '0x6f031ce0'),
    (0x6f02cfe7, 'push', '0x6f952328'),
    (0x6f02cfee, 'call', '0x6f120628'),
    # ---- B Agile 管理器单例创建体 全体 [0x6f02fb10,0x6f02fbdd) 205B/58 条 ----
    (0x6f02fb10, 'push', 'ebp', 'B Agile 管理器单例创建体 全体 [0x6f02fb10,0x6f02fbdd) 205B/58 条'),
    (0x6f02fb11, 'mov', 'ebp, esp'),
    (0x6f02fb13, 'push', '-1'),
    (0x6f02fb15, 'push', '0x6f8afd41'),
    (0x6f02fb1a, 'mov', 'eax, dword ptr fs:[0]'),
    (0x6f02fb20, 'push', 'eax'),
    (0x6f02fb21, 'sub', 'esp, 8'),
    (0x6f02fb24, 'push', 'esi'),
    (0x6f02fb25, 'mov', 'eax, dword ptr [0x6fb6a774]'),
    (0x6f02fb2a, 'xor', 'eax, ebp'),
    (0x6f02fb2c, 'push', 'eax'),
    (0x6f02fb2d, 'lea', 'eax, [ebp - 0xc]'),
    (0x6f02fb30, 'mov', 'dword ptr fs:[0], eax'),
    (0x6f02fb36, 'mov', 'esi, ecx'),
    (0x6f02fb38, 'push', '0'),
    (0x6f02fb3a, 'push', '0x5a'),
    (0x6f02fb3c, 'push', '0x6f952328'),
    (0x6f02fb41, 'push', '0x8c'),
    (0x6f02fb46, 'call', '0x6f120628'),
    (0x6f02fb4b, 'mov', 'dword ptr [ebp - 0x10], eax'),
    (0x6f02fb4e, 'mov', 'dword ptr [ebp - 0x14], eax'),
    (0x6f02fb51, 'mov', 'dword ptr [ebp - 4], 0'),
    (0x6f02fb58, 'test', 'eax, eax'),
    (0x6f02fb5a, 'je', '0x6f02fb65'),
    (0x6f02fb5c, 'mov', 'ecx, eax'),
    (0x6f02fb5e, 'call', '0x6f02cf00'),
    (0x6f02fb63, 'jmp', '0x6f02fb67'),
    (0x6f02fb65, 'xor', 'eax, eax'),
    (0x6f02fb67, 'mov', 'dword ptr [0x6fbb82bc], eax'),
    (0x6f02fb6c, 'mov', 'dword ptr [eax + 4], esi'),
    (0x6f02fb6f, 'mov', 'eax, dword ptr [0x6fbb82bc]'),
    (0x6f02fb74, 'mov', 'dword ptr [ebp - 4], 0xffffffff'),
    (0x6f02fb7b, 'mov', 'dword ptr [eax + 8], 1'),
    (0x6f02fb82, 'mov', 'eax, dword ptr [0x6fbb82dc]'),
    (0x6f02fb87, 'test', 'al, 1'),
    (0x6f02fb89, 'jne', '0x6f02fb9d'),
    (0x6f02fb8b, 'or', 'eax, 1'),
    (0x6f02fb8e, 'mov', 'dword ptr [0x6fbb82d8], 0x6f952338'),
    (0x6f02fb98, 'mov', 'dword ptr [0x6fbb82dc], eax'),
    (0x6f02fb9d, 'push', '0x6fbb82d8'),
    (0x6f02fba2, 'call', '0x6f038ad0'),
    (0x6f02fba7, 'mov', 'esi, eax'),
    (0x6f02fba9, 'call', '0x6f038ad0'),
    (0x6f02fbae, 'mov', 'edx, esi'),
    (0x6f02fbb0, 'mov', 'ecx, eax'),
    (0x6f02fbb2, 'call', '0x6f0308c0'),
    (0x6f02fbb7, 'push', '0x6fbb830c'),
    (0x6f02fbbc, 'call', '0x6f038ad0'),
    (0x6f02fbc1, 'mov', 'edx, eax'),
    (0x6f02fbc3, 'mov', 'ecx, 0x2b616772'),
    (0x6f02fbc8, 'call', '0x6f0308c0'),
    (0x6f02fbcd, 'mov', 'ecx, dword ptr [ebp - 0xc]'),
    (0x6f02fbd0, 'mov', 'dword ptr fs:[0], ecx'),
    (0x6f02fbd7, 'pop', 'ecx'),
    (0x6f02fbd8, 'pop', 'esi'),
    (0x6f02fbd9, 'mov', 'esp, ebp'),
    (0x6f02fbdb, 'pop', 'ebp'),
    (0x6f02fbdc, 'ret', ''),
    # ---- B GameTick handler 步进门体（宿主 B） 全体 [0x6f02efc0,0x6f02f003) 67B/22 条 ----
    (0x6f02efc0, 'push', 'edi', 'B GameTick handler 步进门体（宿主 B） 全体 [0x6f02efc0,0x6f02f003) 67B/22 条'),
    (0x6f02efc1, 'mov', 'edi, ecx'),
    (0x6f02efc3, 'mov', 'ecx, dword ptr [0x6fbb82bc]'),
    (0x6f02efc9, 'cmp', 'dword ptr [ecx + 0x38], 0'),
    (0x6f02efcd, 'jne', '0x6f02f001'),
    (0x6f02efcf, 'mov', 'ecx, dword ptr [ecx + 0x40]'),
    (0x6f02efd2, 'push', 'esi'),
    (0x6f02efd3, 'mov', 'esi, dword ptr [0x6fbc5fb0]'),
    (0x6f02efd9, 'push', 'edi'),
    (0x6f02efda, 'call', '0x6f0325c0'),
    (0x6f02efdf, 'push', 'edi'),
    (0x6f02efe0, 'lea', 'ecx, [esi + 0x14]'),
    (0x6f02efe3, 'call', '0x6f032600'),
    (0x6f02efe8, 'push', 'edi'),
    (0x6f02efe9, 'lea', 'ecx, [esi + 0xbc]'),
    (0x6f02efef, 'call', '0x6f0325e0'),
    (0x6f02eff4, 'push', 'edi'),
    (0x6f02eff5, 'lea', 'ecx, [esi + 0x164]'),
    (0x6f02effb, 'call', '0x6f032620'),
    (0x6f02f000, 'pop', 'esi'),
    (0x6f02f001, 'pop', 'edi'),
    (0x6f02f002, 'ret', ''),
    # ---- B 到期批处理体（宿主 A） 全体 [0x6f02eef0,0x6f02efba) 202B/53 条 ----
    (0x6f02eef0, 'push', 'ebp', 'B 到期批处理体（宿主 A） 全体 [0x6f02eef0,0x6f02efba) 202B/53 条'),
    (0x6f02eef1, 'mov', 'ebp, esp'),
    (0x6f02eef3, 'sub', 'esp, 8'),
    (0x6f02eef6, 'push', 'esi'),
    (0x6f02eef7, 'mov', 'esi, dword ptr [0x6fbb82bc]'),
    (0x6f02eefd, 'cmp', 'dword ptr [esi + 0x3c], 0'),
    (0x6f02ef01, 'jne', '0x6f02efb5'),
    (0x6f02ef07, 'mov', 'eax, dword ptr [ecx]'),
    (0x6f02ef09, 'mov', 'dword ptr [ebp - 4], eax'),
    (0x6f02ef0c, 'movss', 'xmm0, dword ptr [ebp - 4]'),
    (0x6f02ef11, 'comiss', 'xmm0, dword ptr [0x6fbb82d4]'),
    (0x6f02ef18, 'jbe', '0x6f02ef79'),
    (0x6f02ef1a, 'lea', 'ebx, [ebx]'),
    (0x6f02ef20, 'mov', 'ecx, dword ptr [esi + 0x44]'),
    (0x6f02ef23, 'push', '0x6fbb82d4'),
    (0x6f02ef28, 'call', '0x6f0325c0'),
    (0x6f02ef2d, 'mov', 'ecx, dword ptr [0x6fbc5fb0]'),
    (0x6f02ef33, 'push', '0x6fbb82d4'),
    (0x6f02ef38, 'lea', 'ecx, [ecx + 0x68]'),
    (0x6f02ef3b, 'call', '0x6f032600'),
    (0x6f02ef40, 'mov', 'ecx, dword ptr [0x6fbc5fb0]'),
    (0x6f02ef46, 'push', '0x6fbb82d4'),
    (0x6f02ef4b, 'lea', 'ecx, [ecx + 0x110]'),
    (0x6f02ef51, 'call', '0x6f0325e0'),
    (0x6f02ef56, 'push', '0x6fbb82d4'),
    (0x6f02ef5b, 'lea', 'edx, [ebp - 4]'),
    (0x6f02ef5e, 'lea', 'ecx, [ebp - 8]'),
    (0x6f02ef61, 'call', '0x6f0528b0'),
    (0x6f02ef66, 'mov', 'eax, dword ptr [eax]'),
    (0x6f02ef68, 'mov', 'dword ptr [ebp - 4], eax'),
    (0x6f02ef6b, 'movss', 'xmm0, dword ptr [ebp - 4]'),
    (0x6f02ef70, 'comiss', 'xmm0, dword ptr [0x6fbb82d4]'),
    (0x6f02ef77, 'ja', '0x6f02ef20'),
    (0x6f02ef79, 'comiss', 'xmm0, dword ptr [0x6fbb81d4]'),
    (0x6f02ef80, 'jb', '0x6f02efb5'),
    (0x6f02ef82, 'mov', 'ecx, dword ptr [esi + 0x44]'),
    (0x6f02ef85, 'lea', 'eax, [ebp - 4]'),
    (0x6f02ef88, 'push', 'eax'),
    (0x6f02ef89, 'call', '0x6f0325c0'),
    (0x6f02ef8e, 'mov', 'ecx, dword ptr [0x6fbc5fb0]'),
    (0x6f02ef94, 'lea', 'eax, [ebp - 4]'),
    (0x6f02ef97, 'push', 'eax'),
    (0x6f02ef98, 'lea', 'ecx, [ecx + 0x68]'),
    (0x6f02ef9b, 'call', '0x6f032600'),
    (0x6f02efa0, 'mov', 'ecx, dword ptr [0x6fbc5fb0]'),
    (0x6f02efa6, 'lea', 'eax, [ebp - 4]'),
    (0x6f02efa9, 'push', 'eax'),
    (0x6f02efaa, 'lea', 'ecx, [ecx + 0x110]'),
    (0x6f02efb0, 'call', '0x6f0325e0'),
    (0x6f02efb5, 'pop', 'esi'),
    (0x6f02efb6, 'mov', 'esp, ebp'),
    (0x6f02efb8, 'pop', 'ebp'),
    (0x6f02efb9, 'ret', ''),
    # ---- B 族1 步进薄壳 全体 [0x6f0325c0,0x6f0325d1) 17B/7 条 ----
    (0x6f0325c0, 'push', 'ebp', 'B 族1 步进薄壳 全体 [0x6f0325c0,0x6f0325d1) 17B/7 条'),
    (0x6f0325c1, 'mov', 'ebp, esp'),
    (0x6f0325c3, 'mov', 'edx, ecx'),
    (0x6f0325c5, 'mov', 'ecx, dword ptr [ebp + 8]'),
    (0x6f0325c8, 'call', '0x6f036e70'),
    (0x6f0325cd, 'pop', 'ebp'),
    (0x6f0325ce, 'ret', '4'),
    # ---- B 族1 模钟步进体 全体 [0x6f036e70,0x6f036f0f) 159B/52 条 ----
    (0x6f036e70, 'push', 'ebp', 'B 族1 模钟步进体 全体 [0x6f036e70,0x6f036f0f) 159B/52 条'),
    (0x6f036e71, 'mov', 'ebp, esp'),
    (0x6f036e73, 'sub', 'esp, 0xc'),
    (0x6f036e76, 'push', 'esi'),
    (0x6f036e77, 'mov', 'esi, edx'),
    (0x6f036e79, 'test', 'byte ptr [esi + 0x4c], 1'),
    (0x6f036e7d, 'jne', '0x6f036f05'),
    (0x6f036e83, 'push', 'ebx'),
    (0x6f036e84, 'push', 'edi'),
    (0x6f036e85, 'push', 'ecx'),
    (0x6f036e86, 'lea', 'edx, [esi + 0x40]'),
    (0x6f036e89, 'lea', 'ecx, [ebp - 8]'),
    (0x6f036e8c, 'call', '0x6f0529d0'),
    (0x6f036e91, 'movss', 'xmm0, dword ptr [esi + 0x48]'),
    (0x6f036e96, 'lea', 'ebx, [esi + 0x48]'),
    (0x6f036e99, 'comiss', 'xmm0, dword ptr [ebp - 8]'),
    (0x6f036e9d, 'jbe', '0x6f036ea4'),
    (0x6f036e9f, 'mov', 'eax, dword ptr [ebp - 8]'),
    (0x6f036ea2, 'jmp', '0x6f036ef9'),
    (0x6f036ea4, 'push', 'ebx'),
    (0x6f036ea5, 'lea', 'edx, [ebp - 8]'),
    (0x6f036ea8, 'lea', 'ecx, [ebp - 4]'),
    (0x6f036eab, 'call', '0x6f0528b0'),
    (0x6f036eb0, 'push', '0x6fbb81d4'),
    (0x6f036eb5, 'lea', 'edx, [ebp - 4]'),
    (0x6f036eb8, 'lea', 'ecx, [ebp - 0xc]'),
    (0x6f036ebb, 'call', '0x6f0528b0'),
    (0x6f036ec0, 'movss', 'xmm0, dword ptr [0x6fb59470]'),
    (0x6f036ec8, 'mov', 'ecx, esi'),
    (0x6f036eca, 'mov', 'eax, dword ptr [eax]'),
    (0x6f036ecc, 'and', 'eax, 0x7fffffff'),
    (0x6f036ed1, 'mov', 'dword ptr [ebp - 0xc], eax'),
    (0x6f036ed4, 'comiss', 'xmm0, dword ptr [ebp - 0xc]'),
    (0x6f036ed8, 'mov', 'eax, dword ptr [ebp - 4]'),
    (0x6f036edb, 'cmova', 'eax, dword ptr [0x6fbb81d4]'),
    (0x6f036ee2, 'mov', 'dword ptr [ebp - 4], eax'),
    (0x6f036ee5, 'mov', 'eax, dword ptr [ebx]'),
    (0x6f036ee7, 'mov', 'dword ptr [esi + 0x40], eax'),
    (0x6f036eea, 'call', '0x6f035100'),
    (0x6f036eef, 'mov', 'ecx, esi'),
    (0x6f036ef1, 'call', '0x6f034f90'),
    (0x6f036ef6, 'mov', 'eax, dword ptr [ebp - 4]'),
    (0x6f036ef9, 'mov', 'ecx, esi'),
    (0x6f036efb, 'mov', 'dword ptr [esi + 0x40], eax'),
    (0x6f036efe, 'call', '0x6f035100'),
    (0x6f036f03, 'pop', 'edi'),
    (0x6f036f04, 'pop', 'ebx'),
    (0x6f036f05, 'mov', 'eax, 1'),
    (0x6f036f0a, 'pop', 'esi'),
    (0x6f036f0b, 'mov', 'esp, ebp'),
    (0x6f036f0d, 'pop', 'ebp'),
    (0x6f036f0e, 'ret', ''),
    # ---- B CRT thunk：0.0f ----
    (0x6f001a30, 'xor', 'edx, edx', 'B CRT thunk：0.0f'),
    (0x6f001a32, 'mov', 'ecx, 0x6fbb81d4'),
    (0x6f001a37, 'jmp', '0x6f053b90'),
    # ---- B CRT thunk：300.0f ----
    (0x6f001bf0, 'mov', 'edx, 0x12c', 'B CRT thunk：300.0f'),
    (0x6f001bf5, 'mov', 'ecx, 0x6fbb8268'),
    (0x6f001bfa, 'jmp', '0x6f053b90'),
    # ---- B CRT thunk：299.0f ----
    (0x6f001e20, 'mov', 'edx, 0x12b', 'B CRT thunk：299.0f'),
    (0x6f001e25, 'mov', 'ecx, 0x6fbb82d4'),
    (0x6f001e2a, 'jmp', '0x6f053b90'),
    # ---- B CRT thunk：120.0f ----
    (0x6f002120, 'mov', 'edx, 0x78', 'B CRT thunk：120.0f'),
    (0x6f002125, 'mov', 'ecx, 0x6fbb8324'),
    (0x6f00212a, 'jmp', '0x6f053b90'),
    # ---- B 软减 FUN_6f0528b0 身份锚（栈参 b 入口翻号＝out=a-b） ----
    (0x6f0528b0, 'push', 'ebp', 'B 软减 FUN_6f0528b0 身份锚（栈参 b 入口翻号＝out=a-b）'),
    (0x6f0528b4, 'mov', 'eax, dword ptr [ebp + 8]'),
    (0x6f0528b7, 'mov', 'edx, dword ptr [edx]'),
    (0x6f0528c4, 'xor', 'eax, 0x80000000'),
    (0x6f052955, 'ret', '4'),
    # ---- B 软加 FUN_6f0529d0 身份锚 ----
    (0x6f0529d0, 'push', 'ebp', 'B 软加 FUN_6f0529d0 身份锚'),
    (0x6f0529d8, 'mov', 'esi, dword ptr [edx]'),
    (0x6f0529ee, 'mov', 'edx, dword ptr [ebp + 8]'),
    (0x6f0529f1, 'mov', 'edx, dword ptr [edx]'),
    (0x6f052a71, 'ret', '4'),
]

# ---------------------------------------------------------------------------
# 站级钉值（机械生成自 Game.dll 当前字节；DLL sha256 已在上文钉死）
# ---------------------------------------------------------------------------
PIN_GROUPS = []
for _p in PINS:
    _va, _mn, _ops = _p[0], _p[1], _p[2]
    if len(_p) > 3:
        PIN_GROUPS.append((_p[3], []))
    _i = ins_at(_va)
    check('pin %08x' % _va, _i[2] == _mn and _i[3] == _ops, 'got %s %s' % (_i[2], _i[3]))
    PIN_GROUPS[-1][1].append('%08x  %-8s %s' % (_va, _mn, _ops))
SUM.append('PINS %d (station pins, each checked individually; %d fail; full listing in the appendix)' % (len(PINS), len(FAILS)))


def calls_in(start, end):
    out = []
    for a, sz, mn, ops in disasm(start, end - start):
        if mn == 'call' and ops.startswith('0x'):
            out.append((a, int(ops, 16)))
    return out


def rt_name(vt):
    """vt−4 COL → TD → 类名（本镜像 RTTI 指针域为绝对 VA）。"""
    col = rd(vt - 4)
    td = rd(col + 12)
    if td < BASE:
        td += BASE
    o = va2off(td + 8)
    return td, DATA[o:o + 128].split(b'\x00')[0].decode('latin-1')


# ============================ A 订单 id 名字 ============================
SUM.append('')
SUM.append('== A 订单 id 名字（沿留①）==')
REG = 0x6f46a570
REG_CALLEE = 0x6f1c9820
reg_lines, reg_end, reg_n = body(REG)
SUM.append('A1 注册体 FUN_6f46a570 [%s,%s) %dB/%d 条（E-0310 Q4／E-0250 事实K 在库同体）' % (
    hx(REG), hx(reg_end), reg_end - REG, reg_n))
check('A1.reg_body', reg_end == 0x6f46bc95 and reg_n == 1396, '%s %d' % (hx(reg_end), reg_n))

pairs = []
_pushes = []
for _a, _sz, _mn, _ops in disasm(REG, reg_end - REG):
    if _mn == 'push':
        _pushes.append((_a, _ops))
        if len(_pushes) > 4:
            _pushes.pop(0)
    elif _mn == 'call' and _ops == hx(REG_CALLEE):
        if len(_pushes) >= 2:
            _oid = int(_pushes[-1][1], 16)
            _sva = int(_pushes[-2][1], 16)
            pairs.append((_a, _pushes[-1][0], _pushes[-2][0], _oid, _sva, cstr(_sva)))
        _pushes = []
    elif _mn == 'call':
        _pushes = []
ids = [p[3] for p in pairs]
SUM.append('A2 注册对（在库同算法：call 0x6f1c9820 前两 push＝名串／id）＝%d 对；首＝%r→%s 末＝%r→%s' % (
    len(pairs), pairs[0][5], hx(pairs[0][3]), pairs[-1][5], hx(pairs[-1][3])))
check('A2.pairs_348', len(pairs) == 348, str(len(pairs)))
check('A2.first_attack', pairs[0][3] == 0xd000f and pairs[0][5] == 'attack' and pairs[0][4] == 0x6f9acac0)
check('A2.last_neutralspell', pairs[-1][3] == 0xd0296 and pairs[-1][5] == 'neutralspell')
_dup_ids = sorted(set(x for x in ids if ids.count(x) > 1))
SUM.append('A2 去重 id＝%d；重复注册 id＝%s（同名重注册，非歧义）' % (len(set(ids)), hlist(_dup_ids)))
check('A2.dup_ids_only_d00bd', _dup_ids == [0xd00bd], hlist(_dup_ids))
_cal = e8_census(REG_CALLEE)
_outside = [x for x in _cal if not (REG <= x < reg_end)]
SUM.append('A2 注册原语 FUN_6f1c9820 E8 callers＝%d＝体内 %d＋体外 %s' % (len(_cal), len(_cal) - len(_outside), hlist(_outside)))
check('A2.callee_e8_349', len(_cal) == 349 and _outside == [0x6f1c8047], '%d %s' % (len(_cal), hlist(_outside)))

NAME_OF = {}
for p in pairs:
    NAME_OF.setdefault(p[3], (p[5], p[4], p[0]))
EXPECT_NAMES = [
    (0xd004b, 'board'), (0xd004c, 'forceboard'), (0xd004e, 'load'), (0xd004f, 'unload'),
    (0xd0050, 'unloadall'), (0xd0051, 'unloadallinstant'), (0xd0052, 'loadcorpse'),
    (0xd0055, 'loadcorpseinstant'), (0xd0056, 'unloadallcorpses'), (0xd0057, 'defend'),
]
SUM.append('A3 定名（id→名；名串 VA；注册 call 站）：')
for _oid, _nm in EXPECT_NAMES:
    _got = NAME_OF.get(_oid)
    check('A3.name_%05x' % _oid, _got is not None and _got[0] == _nm, repr(_got))
    SUM.append('   %s → %r  (str %s, call %s)' % (hx(_oid), _nm, hx(_got[1]), hx(_got[2])))
for _sva, _nm in ((0x6f9acac0, 'attack'), (0x6f9acaec, 'move'), (0x6f9acbec, 'load'), (0x6f9acbf4, 'unload'),
                  (0x6f9acbfc, 'unloadall'), (0x6f9acc08, 'unloadallinstant'), (0x6f9acc1c, 'loadcorpse'),
                  (0x6f9acc28, 'unloadallcorpses'), (0x6f9acc3c, 'loadcorpseinstant')):
    check('A3.str_%08x' % _sva, cstr(_sva) == _nm, repr(cstr(_sva)))

for _sva, _exp in ((0x6f9acac0, [0x6f46a57a, 0x6f6a6f57, 0x6f6d9244]), (0x6f9acbf4, [0x6f46a732, 0x6f6d939c]),
                   (0x6f9acbfc, [0x6f46a743, 0x6f6d93a9])):
    _r = [v for n, v in dword_scan(_sva, ['.text'])]
    check('A4.immref_%08x' % _sva, _r == _exp, hlist(_r))
    SUM.append('A4 名串 %s 的 .text imm32 引用站＝%s' % (hx(_sva), hlist(_r)))

# 第二注册面（同串；业务名库外未开——仅登记形态）
REG2_CALLEE = 0x6f6c5a20
r2_lines, r2_end, r2_n = body(REG2_CALLEE)
_r2 = e8_census(REG2_CALLEE)
SUM.append('A5 同串第二注册面（形态登记·语义未读＝沿留）：被调体 FUN_6f6c5a20 [%s,%s) %dB/%d 条·ret 8：'
           '[帧+8]+0x6c→FUN_6f6dbf80 取记录→[记录]=0→FUN_6f120634(&记录+4,…,[帧+0xc],0x7fffffff) 与同形第二目标 &记录+0x108；'
           'E8 callers＝%d，站域 [%s,%s]；调用形＝push 名串／push edi／mov ecx,ebx／call（宿主＝0x6f6d8a10 起巨体）' % (
               hx(REG2_CALLEE), hx(r2_end), r2_end - REG2_CALLEE, r2_n, len(_r2), hx(min(_r2)), hx(max(_r2))))
check('A5.reg2_body', r2_end == 0x6f6c5a61 and r2_n == 21, '%s %d' % (hx(r2_end), r2_n))
check('A5.reg2_callers_348', len(_r2) == 348 and min(_r2) == 0x6f6d9251 and max(_r2) == 0x6f6da3f0,
      '%d %s %s' % (len(_r2), hx(min(_r2)), hx(max(_r2))))
check('A5.reg2_calls', calls_in(REG2_CALLEE, r2_end) == [(0x6f6c5a2a, 0x6f6dbf80), (0x6f6c5a43, 0x6f120634),
                                                         (0x6f6c5a57, 0x6f120634)])
# 第三处 "attack" 引用＝枚举表注册（FUN_6f18e490(名,值)），非数值 id 命名通道
_i = ins_at(0x6f6a6f5b)
check('A5.third_ref_enum_reg', _i[2] == 'push' and _i[3] == '6')
SUM.append('A5 第三处 "attack" 引用 0x6f6a6f56＝枚举表注册形 mov ecx,[0x6fbed148]／mov edx,名／push 值(attack=6)／call 0x6f18e490——非数值订单 id 命名通道')

SUM.append('A6 读法对合：')
SUM.append("   'Adro'＝CAbilityCargoDrop slot194 0x6f589260 `mov eax,0xd0050; ret` → 订单名 'unloadall'；")
SUM.append("   五货运类共享 slot3 分派体 FUN_6f587460 的 0xd004f 臂 → 订单名 'unload'（→ FUN_6f589550）；")
SUM.append('   同体其余键 0xd01a0／0xd0144／0xd01a2／0xd01c1 在 348 对订单名表中命中数＝%d（能力事件键域，非订单名）' % sum(
    1 for k in (0xd01a0, 0xd0144, 0xd01a2, 0xd01c1) if k in NAME_OF))
check('A6.adro_slot_id', ins_at(0x6f589260)[3] == 'eax, 0xd0050' and NAME_OF[0xd0050][0] == 'unloadall')
check('A6.event_keys_absent', all(k not in NAME_OF for k in (0xd01a0, 0xd0144, 0xd01a2, 0xd01c1)))

# ============================ B Start 时基归一 ============================
SUM.append('')
SUM.append('== B CAgentTimer::Start（slot2 0x6f042fc0）时基归一（沿留②）==')
START = 0x6f042fc0
st_lines, st_end, st_n = body(START)
st_calls = calls_in(START, st_end)
SUM.append('B1 Start [%s,%s) %dB/%d 条·ret 0x14；直调站＝%s' % (hx(START), hx(st_end), st_end - START, st_n,
                                                              ' '.join('%s→%s' % (hx(a), hx(t)) for a, t in st_calls)))
check('B1.start_body', st_end == 0x6f0430cb and st_n == 99, '%s %d' % (hx(st_end), st_n))
check('B1.start_calls', st_calls == [(0x6f042fd5, 0x6f0434f0), (0x6f043017, 0x6f0528b0), (0x6f04304d, 0x6f0529d0),
                                     (0x6f043062, 0x6f043670), (0x6f04307f, 0x6f038ad0), (0x6f043091, 0x6f02fbf0)])
check('B1.start_no_direct_callers', e8_census(START) == [] and e9_census(START) == [])
_ref = [(n, v) for n, v in dword_scan(START)]
check('B1.start_vt_slot2', _ref == [('.rdata', 0x6f952554)], str(_ref))
_td, _nm = rt_name(0x6f95254c)
check('B1.cagenttimer_rtti', _nm == '.?AVCAgentTimer@@', _nm)
SUM.append('B1 全镜像 dword 引用恰 1＝.rdata %s＝vt 0x6f95254c（%s）slot2；E8/E9 直调零＝纯虚槽' % (hx(0x6f952554), _nm))

WRAP = 0x6f043670
wr_lines, wr_end, wr_n = body(WRAP)
_wr_cal = e8_census(WRAP)
SUM.append('B2 节点装配（族1 堆首入包装体）FUN_6f043670 [%s,%s) %dB/%d 条·ret 0x14；直调站＝%s；E8 callers＝%s（6 站／5 函数，E-0231 WS29 ⑧ 同判：本窗亲证 0x6f043062∈Start、0x6f04319f／0x6f0431ee∈StartCore [0x6f0430d0,0x6f043255)、0x6f0432ab∈FUN_6f043260 [0x6f043260,0x6f0432b7)；余两站归属引 E-0231：0x6f043328∈FUN_6f0432c0、0x6f043cb6∈FUN_6f043b70）' % (
    hx(WRAP), hx(wr_end), wr_end - WRAP, wr_n, ' '.join('%s→%s' % (hx(a), hx(t)) for a, t in calls_in(WRAP, wr_end)), hlist(_wr_cal)))
check('B2.wrap_body', wr_end == 0x6f0436ef and wr_n == 45, '%s %d' % (hx(wr_end), wr_n))
check('B2.wrap_calls', calls_in(WRAP, wr_end) == [(0x6f043689, 0x6f04d150), (0x6f0436e2, 0x6f032650)])
check('B2.wrap_callers', _wr_cal == [0x6f043062, 0x6f04319f, 0x6f0431ee, 0x6f0432ab, 0x6f043328, 0x6f043cb6])

SIFT = 0x6f032650
sf_lines, sf_end, sf_n = body(SIFT)
_sf_cal = e8_census(SIFT)
SUM.append('B3 入堆 sift-up 原语 FUN_6f032650 [%s,%s) %dB/%d 条·ret 4（E-0231 在库全文同体）；直调站＝%s；E8 callers＝%s；E9＝%s' % (
    hx(SIFT), hx(sf_end), sf_end - SIFT, sf_n, ' '.join('%s→%s' % (hx(a), hx(t)) for a, t in calls_in(SIFT, sf_end)),
    hlist(_sf_cal), hlist(e9_census(SIFT))))
check('B3.sift_body', sf_end == 0x6f0326f1 and sf_n == 69, '%s %d' % (hx(sf_end), sf_n))
check('B3.sift_calls', calls_in(SIFT, sf_end) == [(0x6f03265d, 0x6f032c60)])
check('B3.sift_callers', _sf_cal == [0x6f036482, 0x6f0364b2, 0x6f0436e2] and e9_census(SIFT) == [])

CANC = 0x6f0434f0
cc_lines, cc_end, cc_n = body(CANC)
SUM.append('B4 撤防体 FUN_6f0434f0 [%s,%s) %dB/%d 条' % (hx(CANC), hx(cc_end), cc_end - CANC, cc_n))
check('B4.cancel_body', cc_end == 0x6f04352b and cc_n == 20)

SC = 0x6f0430d0
sc_lines, sc_end, sc_n = body(SC)
_sc_048 = [l for l in sc_lines if '+ 0x48]' in l]
SUM.append('B5 Extended StartCore FUN_6f0430d0 [%s,%s) %dB/%d 条：同款队列选择（0x6f043102／0x6f043107），体内含 "+0x48]" 操作数站＝%d（零模数上限钳；>120.0f 走分层分块，E-0330 G2）' % (
    hx(SC), hx(sc_end), sc_end - SC, sc_n, len(_sc_048)))
check('B5.startcore_body', sc_end == 0x6f043255 and sc_n == 137, '%s %d' % (hx(sc_end), sc_n))
check('B5.startcore_no_modulus_clamp', _sc_048 == [])
check('B5.startcore_qsel', ins_at(0x6f043102)[3] == 'eax, dword ptr [esi + 0x44]' and ins_at(0x6f043107)[3] == 'eax, dword ptr [esi + 0x40]')

MKC = 0x6f031ce0
mk_lines, mk_end, mk_n = body(MKC)
_mk_calls = calls_in(MKC, mk_end)
SUM.append('B6 两队列创建体 FUN_6f031ce0 [%s,%s) %dB/%d 条：0x54B@Agile.cpp:0x182→FUN_6f02c790(Q,"Queue","Signals",0x80)→[mgr+0x40]＋or [Q+0x4c],0x1000；'
           '0x54B@Agile.cpp:0x188→FUN_6f02c790(Q,"Queue (l)","Signals (l)",0x80)→[mgr+0x44]；E8 callers＝%s' % (
               hx(MKC), hx(mk_end), mk_end - MKC, mk_n, hlist(e8_census(MKC))))
check('B6.mk_body', mk_end == 0x6f031dee and mk_n == 79, '%s %d' % (hx(mk_end), mk_n))
check('B6.mk_calls', _mk_calls == [(0x6f031d0e, 0x6f0337f0), (0x6f031d13, 0x6f033890), (0x6f031d25, 0x6f1092e0), (0x6f031d31, 0x6f1093f0),
                                   (0x6f031d44, 0x6f120628), (0x6f031d70, 0x6f02c790), (0x6f031d91, 0x6f120628), (0x6f031dbd, 0x6f02c790)])
check('B6.mk_callers', e8_census(MKC) == [0x6f02cfbd, 0x6f0361e8])
LABELS = [(0x6f952364, 'Agile/Timer Dispatch/Signals'), (0x6f952384, 'Agile/Timer Dispatch/Queue'),
          (0x6f9523a0, 'Agile/Timer Dispatch/Signals (l)'), (0x6f9523c4, 'Agile/Timer Dispatch/Queue (l)'), (0x6f952328, 'Agile.cpp')]
_LABEL_REFS = {0x6f952364: [0x6f031d60], 0x6f952384: [0x6f031d65], 0x6f9523a0: [0x6f031dad], 0x6f9523c4: [0x6f031db2],
               0x6f952328: [0x6f02cfe8, 0x6f02f806, 0x6f02fb3d, 0x6f031d3e, 0x6f031d81]}
for _sva, _s in LABELS:
    _lr = [v for n, v in dword_scan(_sva, ['.text'])]
    check('B6.label_%08x' % _sva, cstr(_sva) == _s, repr(cstr(_sva)))
    check('B6.labelref_%08x' % _sva, _lr == _LABEL_REFS[_sva], hlist(_lr))
    SUM.append('   标签串 %s＝%r（.text imm32 引用站＝%s）' % (hx(_sva), _s, hlist(_lr)))

QCT = 0x6f02c790
qc_lines, qc_end, qc_n = body(QCT)
SUM.append('B7 队列构造体 FUN_6f02c790 [%s,%s) %dB/%d 条·ret 0x10（4 栈参：上下文基 0x6fbb8268／名串／池标签／容量 0x80；'
           '名串与池标签两参在体内零读取）；E8 callers＝%s' % (hx(QCT), hx(qc_end), qc_end - QCT, qc_n, hlist(e8_census(QCT))))
check('B7.qctor_body', qc_end == 0x6f02c85c and qc_n == 59, '%s %d' % (hx(qc_end), qc_n))
check('B7.qctor_callers', e8_census(QCT) == [0x6f031d70, 0x6f031dbd])
check('B7.qctor_calls', calls_in(QCT, qc_end) == [(0x6f02c7e9, 0x6f02c430), (0x6f02c7fe, 0x6f032c60), (0x6f02c80f, 0x6f04d0a0)])
for _nm2, _vt in (('Q', 0x6f952360), ('Q+4 容器', 0x6f952358)):
    _td, _rn = rt_name(_vt)
    check('B7.rtti_%08x' % _vt, _rn.startswith('.?AV?$'), _rn)
    SUM.append('B7 RTTI %s vt %s → %s' % (_nm2, hx(_vt), _rn))

AGC = 0x6f02cf00
agc_lines, agc_end, agc_n = body(AGC)
SUM.append('B8 Agile mgr 构造体 FUN_6f02cf00 [%s,%s) %dB/%d 条：vt 0x6f95221c（%s）＋+0xc 子对象 vt 0x6f952208（%s）；站 0x6f02cfbd call 0x6f031ce0；E8 callers＝%s' % (
    hx(AGC), hx(agc_end), agc_end - AGC, agc_n, rt_name(0x6f95221c)[1], rt_name(0x6f952208)[1], hlist(e8_census(AGC))))
check('B8.agilector_body', agc_end == 0x6f02d0b3 and agc_n == 109, '%s %d' % (hx(agc_end), agc_n))
check('B8.agilector_callers', e8_census(AGC) == [0x6f02fb5e])
AGM = 0x6f02fb10
agm_lines, agm_end, agm_n = body(AGM)
_a3 = []
for _name, _sva, _vsize, _raw, _rsize in SECS:
    if _name != '.text':
        continue
    _blob = DATA[_raw:_raw + _rsize]
    _k = 0
    _pat = b'\xA3' + struct.pack('<I', 0x6fbb82bc)
    while True:
        _k = _blob.find(_pat, _k)
        if _k < 0:
            break
        _a3.append(_sva + _k)
        _k += 1
SUM.append('B9 Agile 管理器单例创建体 FUN_6f02fb10 [%s,%s) %dB/%d 条：分配 0x8cB@Agile.cpp:0x5a→FUN_6f02cf00→[0x6fbb82bc]（A3 写站 %s）→[mgr+4]=this／[mgr+8]=1；E8 callers＝%s' % (
    hx(AGM), hx(agm_end), agm_end - AGM, agm_n, hlist(_a3), hlist(e8_census(AGM))))
check('B9.agilemake_body', agm_end == 0x6f02fbdd and agm_n == 58, '%s %d' % (hx(agm_end), agm_n))
check('B9.singleton_a3_write', _a3 == [0x6f02fb67], hlist(_a3))
_c705 = []
for _name, _sva, _vsize, _raw, _rsize in SECS:
    if _name == '.text':
        _blob = DATA[_raw:_raw + _rsize]
        _k = _blob.find(b'\xC7\x05' + struct.pack('<I', 0x6fbb82bc))
        if _k >= 0:
            _c705.append((_sva + _k, bytes_at(_sva + _k + 6, 4)))
check('B9.singleton_c705_zero', _c705 == [(0x6f02f200, b'\x00\x00\x00\x00')], str([(hex(a), b.hex()) for a, b in _c705]))
SUM.append('B9 另一写站＝c705 清零形 %s（mov dword [0x6fbb82bc],0）' % hlist([x[0] for x in _c705]))
check('B9.agilemake_callers', e8_census(AGM) == [0x6f0282d0, 0x6f1c1d1d])

for _nm2, _fn, _exp_end, _exp_n, _exp_calls in (
        ('GameTick handler 步进门体（宿主 B）', 0x6f02efc0, 0x6f02f003, 22,
         [(0x6f02efda, 0x6f0325c0), (0x6f02efe3, 0x6f032600), (0x6f02efef, 0x6f0325e0), (0x6f02effb, 0x6f032620)]),
        ('到期批处理体（宿主 A）', 0x6f02eef0, 0x6f02efba, 53,
         [(0x6f02ef28, 0x6f0325c0), (0x6f02ef3b, 0x6f032600), (0x6f02ef51, 0x6f0325e0), (0x6f02ef61, 0x6f0528b0),
          (0x6f02ef89, 0x6f0325c0), (0x6f02ef9b, 0x6f032600), (0x6f02efb0, 0x6f0325e0)])):
    _l, _e, _n = body(_fn)
    _c = calls_in(_fn, _e)
    SUM.append('B10 %s FUN_%08x [%s,%s) %dB/%d 条；直调站＝%s' % (_nm2, _fn, hx(_fn), hx(_e), _e - _fn, _n,
                                                                ' '.join('%s→%s' % (hx(a), hx(t)) for a, t in _c)))
    check('B10.body_%08x' % _fn, _e == _exp_end and _n == _exp_n, '%s %d' % (hx(_e), _n))
    check('B10.calls_%08x' % _fn, _c == _exp_calls)
SHELL = 0x6f0325c0
sh_lines, sh_end, sh_n = body(SHELL)
_sh_cal = e8_census(SHELL)
SUM.append('B11 族1 步进薄壳 FUN_6f0325c0 [%s,%s) %dB/%d 条（edx=队列／ecx=dt 指针→FUN_6f036e70）；E8 callers＝%s（宿主 B 1 站＝[mgr+0x40]／宿主 A 2 站＝[mgr+0x44]）' % (
    hx(SHELL), hx(sh_end), sh_end - SHELL, sh_n, hlist(_sh_cal)))
check('B11.shell_body', sh_end == 0x6f0325d1 and sh_n == 7)
check('B11.shell_callers', _sh_cal == [0x6f02ef28, 0x6f02ef89, 0x6f02efda])
STEP = 0x6f036e70
sp_lines, sp_end, sp_n = body(STEP)
_sp_calls = calls_in(STEP, sp_end)
SUM.append('B12 族1 模钟步进体 FUN_6f036e70 [%s,%s) %dB/%d 条；直调站＝%s；E8 callers＝%s；FUN_6f034f90（重基体）E8 callers＝%s' % (
    hx(STEP), hx(sp_end), sp_end - STEP, sp_n, ' '.join('%s→%s' % (hx(a), hx(t)) for a, t in _sp_calls),
    hlist(e8_census(STEP)), hlist(e8_census(0x6f034f90))))
check('B12.step_body', sp_end == 0x6f036f0f and sp_n == 52, '%s %d' % (hx(sp_end), sp_n))
check('B12.step_calls', _sp_calls == [(0x6f036e8c, 0x6f0529d0), (0x6f036eab, 0x6f0528b0), (0x6f036ebb, 0x6f0528b0),
                                      (0x6f036eea, 0x6f035100), (0x6f036ef1, 0x6f034f90), (0x6f036efe, 0x6f035100)])
check('B12.step_callers', e8_census(STEP) == [0x6f0325c8] and e8_census(0x6f034f90) == [0x6f036ef1])

# CRT thunk 常量
THUNKS = [(0x6f001a30, 0x6fbb81d4, 0.0, '0.0f'), (0x6f001bf0, 0x6fbb8268, 300.0, '300.0f'),
          (0x6f001e20, 0x6fbb82d4, 299.0, '299.0f'), (0x6f002120, 0x6fbb8324, 120.0, '120.0f')]
_e9 = e9_census(0x6f053b90)
for _t, _slot, _val, _s in THUNKS:
    _ed = int(round(_val))
    if _ed == 0:
        _ok = (bytes_at(_t, 2) == b'\x33\xd2' and bytes_at(_t + 2, 5) == b'\xb9' + struct.pack('<I', _slot)
               and (_t + 7) in _e9)
    else:
        _ok = (bytes_at(_t, 5) == b'\xba' + struct.pack('<I', _ed)
               and bytes_at(_t + 5, 5) == b'\xb9' + struct.pack('<I', _slot) and (_t + 10) in _e9)
    check('B13.thunk_%08x' % _t, _ok)
    SUM.append('B13 CRT thunk %s：edx=%d(0x%x)／ecx=%s／jmp int→float 0x6f053b90 ⇒ [%s]=%s' % (
        hx(_t), _ed, _ed, hx(_slot), hx(_slot), _s))
for _c, _b, _v in ((0x6fb59394, 0x38d1b717, '1e-4f'), (0x6fb59398, 0x3a83126f, '1e-3f'), (0x6fb59470, 0x3556bf95, '8e-7f')):
    check('B13.const_%08x' % _c, rd(_c) == _b, hx(rd(_c)))
    SUM.append('B13 常量 [%s]＝%s（%s）' % (hx(_c), hx(_b), _v))
for _bss in (0x6fbb82bc, 0x6fbb8268, 0x6fbb82d4, 0x6fbb81d4, 0x6fbb8324):
    _filed = any(sva <= _bss < sva + rsize for _n2, sva, _vs, _raw, rsize in SECS)
    check('B13.bss_%08x' % _bss, not _filed and sec_of(_bss) == '.data')
_r8268 = [v for n, v in dword_scan(0x6fbb8268, ['.text'])]
check('B13.immref_6fbb8268', len(_r8268) == 25 and _r8268[0] == 0x6f001bf6 and 0x6f031d6a in _r8268 and 0x6f031db7 in _r8268)
SUM.append('B13 [0x6fbb8268]（300.0f）.text imm32 引用站＝%d（CRT thunk 1〔imm 0x6f001bf6〕＋队列创建体 2〔imm 0x6f031d6a／0x6f031db7，即 push 站 0x6f031d69／0x6f031db6〕＋他域读站）' % len(_r8268))

for _nm2, _fn, _exp_end, _exp_n, _exp_call in (('软减 FUN_6f0528b0（out=*edx−*栈参；入口翻号站 0x6f0528c4）', 0x6f0528b0, 0x6f0529b4, 101,
                                          (0x6f05296c, 0x6f052b50)),
                                         ('软加 FUN_6f0529d0（out=*edx＋*栈参）', 0x6f0529d0, 0x6f052ae2, 108, (0x6f052a88, 0x6f052b50))):
    _l, _e, _n = body(_fn)
    _c = calls_in(_fn, _e)
    check('B14.body_%08x' % _fn, _e == _exp_end and _n == _exp_n, '%s %d' % (hx(_e), _n))
    check('B14.calls_%08x' % _fn, _c == [_exp_call], str(_c))
    SUM.append('B14 %s [%s,%s) %dB/%d 条·ret 4·体内唯一 call＝%s→0x6f052b50（bsr 前导零计数体 29B/13 条·无循环·裸 ret·常行路径 callee）；'
               '全文在库 e0310-e0309-e0308-e0247-closure／e0250h-walk-asm／e0231-timerev2；E8 callers＝%d' % (
                   _nm2, hx(_fn), hx(_e), _e - _fn, _n, hx(_exp_call[0]), len(e8_census(_fn))))

# ============================ C 归一段真字节向量 ============================
SUM.append('')
SUM.append('== C 归一直线段 [0x6f042fec,0x6f043052) 真字节向量（uc_emu32；合成 Q／栈帧；段内仅软减／软加两体＋其 bsr 归一体真字节；每向量指令预算 512）==')
EMU_BEGIN, EMU_UNTIL = 0x6f042fec, 0x6f043052
EMU_BUDGET = 512
try:
    sys.path.insert(0, HERE)
    from uc_emu32 import Machine, STACK_TOP, POISON, xr  # noqa: E402  （uc_emu32 自带 .local/pylib 回退导入 unicorn）
    import unicorn  # noqa: E402,F401
    HAVE_EMU = True
except Exception as _ex:  # pragma: no cover
    HAVE_EMU = False
    check('C0.uc_emu32_import', False, repr(_ex))
if HAVE_EMU:
    _M = Machine(DLL)

    def emu_norm(now, modulus, dur_bits, seq0):
        """esi=Q（+0x40 钟／+0x48 模数／+0x50 序号）／ebp=合成帧（+0xc 时长指针槽／+0x10 键槽／+0x18 clock_sel 槽）→ 段末读回。"""
        mu = _M.mu
        q = _M.alloc(0x60)
        _M.w32(q + 0x50, seq0)
        _M.wf(q + 0x40, now)
        _M.wf(q + 0x48, modulus)
        durp = _M.alloc(4)
        _M.w32(durp, dur_bits)
        fr = STACK_TOP - 0x400
        _M.w32(fr, 0xFEFDFCFB, 0xDEAD0000, 0x11111111, durp, 0x22222222, 0, 1)
        for _k, _r in enumerate((xr.UC_X86_REG_EAX, xr.UC_X86_REG_EBX, xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX)):
            mu.reg_write(_r, POISON + _k * 0x1000)
        mu.reg_write(xr.UC_X86_REG_ESI, q)
        mu.reg_write(xr.UC_X86_REG_EDI, 0x10001000)
        mu.reg_write(xr.UC_X86_REG_EBP, fr)
        mu.reg_write(xr.UC_X86_REG_ESP, fr - 0x10)
        for _i in range(8):
            mu.reg_write(getattr(xr, 'UC_X86_REG_XMM%d' % _i), 0)
        mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        cnt = [0]
        norm = [0]

        def _count(uc, address, size, ud):
            cnt[0] += 1

        def _norm(uc, address, size, ud):
            norm[0] += 1
        _h = mu.hook_add(unicorn.UC_HOOK_CODE, _count)
        # 归一体 FUN_6f052b50＝bsr 前导零计数（29B/13 条·无循环·裸 ret）：真字节直跑，仅计触达次数
        _g = mu.hook_add(unicorn.UC_HOOK_CODE, _norm, begin=0x6f052b50, end=0x6f052b50)
        mu.emu_start(EMU_BEGIN, EMU_UNTIL, 0, EMU_BUDGET)
        mu.hook_del(_h)
        mu.hook_del(_g)
        return dict(eip=mu.reg_read(xr.UC_X86_REG_EIP), insns=cnt[0], norm=norm[0], dur=_M.r32(fr + 0x18), due=_M.r32(fr + 0x10),
                    key=_M.r32(fr + 0xc), seq=_M.r32(q + 0x50), eax=mu.reg_read(xr.UC_X86_REG_EAX), esp=mu.reg_read(xr.UC_X86_REG_ESP))

    EPS_B = 0x38d1b717

    def ieee_norm(now, modulus, d):
        """独立 IEEE f32 模型（Python double 中间量精确→单次舍入）。"""
        if d >= modulus:
            d = bits_f(f32b(modulus - bits_f(0x3a83126f)))
        if bits_f(EPS_B) > d:
            d = bits_f(EPS_B)
        return f32b(d), f32b(now + d)

    VECS = [
        ('V1 dur=300.0f（＝模数）', 5.25, 300.0, 0x43960000, 0x4395ffdf, 0x43989fdf, True),
        ('V2 dur=299.5f（<模数）', 5.25, 300.0, 0x4395c000, 0x4395c000, 0x43986000, True),
        ('V3 dur=0.0f', 5.25, 300.0, 0x00000000, 0x38d1b717, 0x40a800d1, True),
        ('V4 dur=-1.0f', 5.25, 300.0, 0xbf800000, 0x38d1b717, 0x40a800d1, True),
        ('V5 dur=1e9f', 5.25, 300.0, 0x4e6e6b28, 0x4395ffdf, 0x43989fdf, True),
        ('V6 模数=10.0f dur=10.0f', 5.25, 10.0, 0x41200000, 0x411ffbe7, 0x4173fbe7, True),
        ('V7 dur=0x4395ffff（模数下最大 f32）', 5.25, 300.0, 0x4395ffff, 0x4395ffff, 0x43989fff, True),
        ('V8 dur=1e-4f（＝eps）', 5.25, 300.0, 0x38d1b717, 0x38d1b717, 0x40a800d1, True),
        ('V9 dur=5e-5f（<eps）', 5.25, 300.0, 0x3851b717, 0x38d1b717, 0x40a800d1, True),
        ('V10 dur=1e-3f（＝减量）', 5.25, 300.0, 0x3a83126f, 0x3a83126f, 0x40a80831, True),
        ('V11 dur=NaN', 5.25, 300.0, 0x7fc00000, 0x7fc00000, 0x7fc00000, False),
        ('V12 dur=+inf', 5.25, 300.0, 0x7f800000, 0x4395ffdf, 0x43989fdf, True),
        ('V13 now=0.0f dur=300.0f', 0.0, 300.0, 0x43960000, 0x4395ffdf, 0x4395ffdf, True),
        ('V14 now=0.1f dur=0.2f（软加截断）', 0.1, 300.0, 0x3e4ccccd, 0x3e4ccccd, 0x3e999999, False),
    ]
    SUM.append('   向量｜入参 now／模数／时长位型｜出参 时长位型／due 位型｜指令数｜独立 IEEE f32 模型 due（口径：时长逐位相等；due 逐位相等或引擎低 1ulp＝软加截断）')
    for _name, _now, _mod, _din, _dexp, _dueexp, _ieee in VECS:
        _r = emu_norm(_now, _mod, _din, 41)
        _ok = (_r['eip'] == EMU_UNTIL and _r['dur'] == _dexp and _r['due'] == _dueexp and _r['seq'] == 42
               and _r['key'] == 0x22222222 and _r['insns'] <= EMU_BUDGET)
        check('C.%s' % _name.split(' ')[0], _ok, 'eip=%s norm=%d dur=%s due=%s seq=%d insns=%d' % (
            hx(_r['eip']), _r['norm'], hx(_r['dur']), hx(_r['due']), _r['seq'], _r['insns']))
        _md, _mdue = ieee_norm(_now, _mod, bits_f(_din))
        _delta = _mdue - _r['due']
        _mok = (_md == _r['dur'] and _delta in (0, 1))
        check('C.%s.ieee' % _name.split(' ')[0], _mok, 'model dur=%s due=%s delta=%d' % (hx(_md), hx(_mdue), _delta))
        SUM.append('   %s｜%r／%r／%s｜%s(%r)／%s(%r)｜%d（归一体触达 %d）｜模型 due %s：%s' % (
            _name, _now, _mod, hx(_din), hx(_r['dur']), bits_f(_r['dur']), hx(_r['due']), bits_f(_r['due']), _r['insns'],
            _r['norm'], hx(_mdue), '逐位相等' if _delta == 0 else '引擎低 1ulp（软加截断，E-0231 在库同判）'))
    SUM.append('   出参口径：时长槽＝[帧+0x18]；due 槽＝[帧+0x10]（原键槽，站 0x6f04304d soft_add 出参）；序号 [Q+0x50] 41→42；键已改写到 [帧+0xc]')

# ============================ 结论段 ============================
SUM.append('')
SUM.append('== 结论（消费窗读法；E-ID 引用见 docs/evidence/e0264.md 增补十一）==')
SUM.append("A1. 订单名（沿留①闭）：0xd0050='unloadall'、0xd004f='unload'——静态注册体 FUN_6f46a570 的 348 对 "
           "PUSH 名串/PUSH id/CALL FUN_6f1c9820（E-0310 Q4／E-0250 事实K 在库；产品 order_table.rs 已载同表）。"
           "'Adro'＝CAbilityCargoDrop 的订单 id getter 返回 'unloadall'；货运共享 slot3 的 0xd004f 臂＝'unload'。")
SUM.append("A2. R109「串池无文件内指针表＝名字未解析」＝单通道假阴性勘误候选：名字不经指针表，由注册体内 imm32 push 对装载。")
SUM.append("B1. Start 时基归一（沿留②闭）：Q＝clock_sel(arg5)≠0 ? [mgr+0x44] : [mgr+0x40]（mgr＝[0x6fbb82bc]＝AGILE_DATA 单例）；"
           "dur＝*arg2；若 dur≥[Q+0x48]（队列时钟模数，构造时取自 [0x6fbb8268]＝300.0f）则 dur＝[Q+0x48]−1e-3f"
           "（FUN_6f0528b0 软减，out＝*edx−*栈参）；再 dur＝max(dur,1e-4f)；due＝[Q+0x40]（队列钟）＋dur（FUN_6f0529d0 软加）；"
           "[Q+0x50]++ 为序号；FUN_6f043670(Q,timer,&键,dur,&due,seq) 装配节点后 FUN_6f032650 入堆。")
SUM.append("B2. 两队列（E-0231 WS6 名串）：[mgr+0x40]＝'Agile/Timer Dispatch/Queue'（类 NIpse::CSiDispatch<CAgentTimer,K>，"
           "构造后 or [Q+0x4c],0x1000），由 GameTick handler FUN_6f02efc0（门 [mgr+0x38]==0）经薄壳 FUN_6f0325c0→"
           "步进体 FUN_6f036e70 驱动；[mgr+0x44]＝'Agile/Timer Dispatch/Queue (l)'，由 FUN_6f02eef0（门 [mgr+0x3c]==0，"
           "299.0f 分块循环）经同一薄壳同一步进体驱动——两队列共用族1 步进体与族1 入堆 sift-up（故 Start 恒走 FUN_6f043670→FUN_6f032650）。"
           "'(l)' 后缀字面量；展开义静态不可定。")
SUM.append("B3. 队列字段（构造体 FUN_6f02c790）：+0x40 钟（初 0.0f；步进体 0x6f036ee7／0x6f036efb 写）／+0x44 重基计数（E-0231："
           "FUN_6f034f90 内 ++）／+0x48 时钟模数（初 *[0x6fbb8268]＝300.0f；步进体以之回绕：now+dt 越过模数→now 置模数→fire→"
           "FUN_6f034f90 重基→now 置溢出量→再 fire）／+0x4c 旗（bit0 暂停门；Q0 建后置 bit12）／+0x50 序号。")
SUM.append("B4. Extended StartCore FUN_6f0430d0 同款队列选择但无模数上限钳（>120.0f 分层分块，E-0330 G2）；eps 下限钳同。")
SUM.append("B5. 入堆 FUN_6f032650（E-0231 在库全文）：容器 FUN_6f032c60(0,1)→idx=count−1→idx≤1 直放；否则自底向上："
           "父 due>子 due（comiss+seta）或 due 相等且子序号<父序号（ucomiss+lahf/test ah,0x44/jnp+sbb/neg）则上移——"
           "due 最小堆＋序号平键。")
SUM.append('OPEN（不在本刀）：第二注册面 FUN_6f6c5a20 宿主巨体与业务名；"(l)" 展开义；[Q+0x4c] bit12 语义；'
           'R109 沿留③④⑤⑥原样（③归运行期域）；产品 timer_start_e0231 触发器通道沿旧 now+timeout——Start 两级钳是否适用该通道归消费窗按通道入口裁定。')

SUM.append('')
SUM.append('== 附录：站级钉值全文（按体分组；结论所依赖的可核摘录）==')
for _lbl, _rows in PIN_GROUPS:
    SUM.append('## ' + _lbl)
    for _row in _rows:
        SUM.append('   ' + _row)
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
    old = open(SUMMARY, 'r', encoding='utf-8', newline='').read()
    print('CHECK', 'SAME-HASH' if old == text else 'MISMATCH')
    if old != text:
        sys.exit(1)
else:
    print(text)
print('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
for f in FAILS:
    print('  FAIL:', f)
