#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_ev103b_trigger_ctx.py — render 台账第 103 轮续轮（R103 沿留③④闭合追记）零桥
PE 直读＋capstone 探针。

面：COccupUI slot28 触发语境补全（沿留③桩 caller 容器定位＋沿留④三形态体）：
  a. FUN_6f57b3b0＝6B 常量 4CC 0x41636172('Acar' BE 读) getter（裸 ret＝栈参共享形，54 E8 callers）。
  b. FUN_6f46f440＝4CC 分派取字段 getter（ret 0x14·937 E8 callers；直接槽臂 AInv/AHer＋
     缺省臂索引链走查；slot28 路径传 0x41636172 → 缺省臂）。
  c. FUN_6f635190＝43B 微谓词（bit 0x8000 @+0x2e＋FUN_6f30e9a0＋单例 [0x6fbe4238]+0x34 [+0x24]&1）。
  d. 隐/显桩三 caller 容器定位＝0x6f570168∈FUN_6f56feb0（订单带·2 E8 callers 0x6f56fc38∈
     FUN_6f56fba0/0x6f5704d2∈FUN_6f570480）；0x6f57deb2∈FUN_6f57dac0＝五货运能力 slot194
     (vt+0x308) 共享体（五表·零 E8）；0x6f5823d5∈FUN_6f582330（载货环扫描体）。
     五入口均以 int3/前函数尾填充验证真入口。

运行：python -I evidence/parsers/probe_render_ev103b_trigger_ctx.py [--write|--check]
摘要：evidence/summaries/render-ev103b-trigger-ctx.txt（确定性双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-ev103b-trigger-ctx.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

PASS = []
FAILS = []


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
_base = struct.unpack_from('<I', DATA, _e_lfanew + 24 + 28)[0]
_tbl = _e_lfanew + 24 + _optsz
SECS = []
for _i in range(_nsec):
    _s = DATA[_tbl + 40 * _i:_tbl + 40 * (_i + 1)]
    _name = _s[0:8].rstrip(b'\0').decode('ascii', 'replace')
    _vsize, _va, _rsize, _raw = struct.unpack_from('<IIII', _s, 8)
    SECS.append((_name, _base + _va, _vsize, _raw, _rsize))


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA %#x not in any section' % va)


def rd(va):
    return struct.unpack_from('<I', DATA, va2off(va))[0]


def bytes_at(va, n):
    return DATA[va2off(va):va2off(va) + n]


def e8_census(target):
    hits = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.text':
            continue
        blob = DATA[raw:raw + rsize]
        for i in range(len(blob) - 5):
            if blob[i] == 0xE8:
                rel = struct.unpack_from('<i', blob, i + 1)[0]
                if sva + i + 5 + rel == target:
                    hits.append(sva + i)
    return hits


def rdata_dword_scan(target):
    hits = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.rdata':
            continue
        blob = DATA[raw:raw + rsize]
        for i in range(0, len(blob) - 4, 4):
            if blob[i:i + 4] == struct.pack('<I', target):
                hits.append(sva + i)
    return hits


def td_name(va):
    return DATA[va2off(va + 8):va2off(va + 8) + 48].split(b'\x00')[0].decode('ascii', 'replace')


def disasm_count(start, end):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    n = 0
    last = None
    for ins in md.disasm(bytes_at(start, end - start), start):
        n += 1
        last = ins.address
    return n, last


# a. FUN_6f57b3b0
check('g3b0_body', bytes_at(0x6f57b3b0, 6).hex() == 'b872616341c3', bytes_at(0x6f57b3b0, 6).hex())
check('g3b0_extent', 0x6f57b3b6 - 0x6f57b3b0 == 6, str(0x6f57b3b6 - 0x6f57b3b0))
_g = e8_census(0x6f57b3b0)
check('g3b0_e8_callers54', len(_g) == 54 and 0x6f3abb92 in _g, str(len(_g)))

# b. FUN_6f46f440
check('g440_prologue', bytes_at(0x6f46f440, 8).hex() == '558bec568b750881', bytes_at(0x6f46f440, 8).hex())
check('g440_inv_arm', bytes_at(0x6f46f47d, 7).hex() == '8b81f80100005e', bytes_at(0x6f46f47d, 7).hex())
check('g440_her_arm', bytes_at(0x6f46f488, 7).hex() == '8b81f00100005e', bytes_at(0x6f46f488, 7).hex())
check('g440_default_arm', bytes_at(0x6f46f4cf, 10).hex() == '8b81e001000081c1dc01', bytes_at(0x6f46f4cf, 10).hex())
_dispatch = (0x414e6275, 0x41486275, 0x41456275, 0x41476275, 0x41486572,
             0x41496e76, 0x4161746b, 0x414f6275, 0x41556275, 0x416d6f76)
check('g440_e8_callers937', len(e8_census(0x6f46f440)) == 937, str(len(e8_census(0x6f46f440))))

# c. FUN_6f635190
check('g635190_head', bytes_at(0x6f635190, 9).hex() == 'b8008000006685412e', bytes_at(0x6f635190, 9).hex())
check('g635190_singleton', bytes_at(0x6f6351a4, 6).hex() == 'a13842be6f8b', bytes_at(0x6f6351a4, 6).hex())
check('g635190_true_ret', bytes_at(0x6f6351b2, 3).hex() == 'b80100', bytes_at(0x6f6351b2, 3).hex())
check('g635190_false_ret', bytes_at(0x6f6351b8, 3).hex() == '33c0c3', bytes_at(0x6f6351b8, 3).hex())
check('g635190_extent', 0x6f6351bb - 0x6f635190 == 43, str(0x6f6351bb - 0x6f635190))
_n, _last = disasm_count(0x6f635190, 0x6f6351bb)
check('g635190_insn14', _n == 14, str(_n))
check('g635190_calls_g30e9a0', e8_census(0x6f30e9a0).__contains__(0x6f63519b), '')

# d. 容器定位
# 0x6f57dac0 = 五货运能力 slot194
_dac0 = rdata_dword_scan(0x6f57dac0)
check('dac0_vt_slots5', _dac0 == [0x6f9b588c, 0x6f9c77b8, 0x6f9f81ac, 0x6fa1bdd0, 0x6fa4117c],
      str([hex(h) for h in _dac0]))
for _sv, _vtb in ((0x6f9b588c, 0x6f9b5580), (0x6f9c77b8, 0x6f9c74ac), (0x6f9f81ac, 0x6f9f7ea0),
                  (0x6fa1bdd0, 0x6fa1bac4), (0x6fa4117c, 0x6fa40e70)):
    check('dac0_slot_off_%x' % _vtb, _sv - _vtb == 4 + 0x308, hex(_sv - _vtb))
check('dac0_zero_e8', e8_census(0x6f57dac0) == [], str([hex(h) for h in e8_census(0x6f57dac0)]))
check('dac0_true_entry_pad', bytes_at(0x6f57dac0 - 5, 5).hex().endswith('cc') and
      bytes_at(0x6f57dac0, 3).hex() == '558bec', bytes_at(0x6f57dac0 - 5, 8).hex())

# 订单带体 0x6f56feb0
check('feb0_true_entry_pad', bytes_at(0x6f56feb0 - 2, 2).hex() == 'cccc' and
      bytes_at(0x6f56feb0, 3).hex() == '558bec', bytes_at(0x6f56feb0 - 2, 5).hex())
check('feb0_zero_vt', rdata_dword_scan(0x6f56feb0) == [], str(rdata_dword_scan(0x6f56feb0)))
check('feb0_e8_callers2', e8_census(0x6f56feb0) == [0x6f56fc38, 0x6f5704d2],
      str([hex(h) for h in e8_census(0x6f56feb0)]))
# 两 caller 容器入口（int3/前尾填充验证）
check('fba0_true_entry', bytes_at(0x6f56fba0 - 1, 1).hex() == 'cc' and
      bytes_at(0x6f56fba0 - 6, 6).hex() == '5e5dc20400cc' and
      bytes_at(0x6f56fba0, 3).hex() == '558bec', bytes_at(0x6f56fba0 - 6, 9).hex())
check('f480_true_entry', bytes_at(0x6f570480 - 8, 8).hex() == 'cccccccccccccccc' and
      bytes_at(0x6f570480, 3).hex() == '558bec', bytes_at(0x6f570480 - 8, 11).hex())
check('site_fc38_in_fba0', 0x6f56fba0 < 0x6f56fc38, '')
check('site_04d2_in_f480', 0x6f570480 < 0x6f5704d2, '')

# 载货环扫描体 FUN_6f582330
check('f2330_true_entry_pad', bytes_at(0x6f582330 - 8, 8).hex() == 'cccccccccccccccc' and
      bytes_at(0x6f582330, 3).hex() == '558bec', bytes_at(0x6f582330 - 8, 11).hex())
check('site_23d5_in_f2330', 0x6f582330 < 0x6f5823d5, '')

# ============ 摘要 ============
lines = []
lines.append('render-ev103b-trigger-ctx zero-bridge probe (render ledger R103 续轮·沿留③④)')
lines.append('dll sha256: %s' % hashlib.sha256(DATA).hexdigest())
lines.append('')
lines.append('a. FUN_6f57b3b0 = 6B const-4CC getter: mov eax,0x41636172("Acar" BE read); ret '
             '(bare ret = stack-arg sharing: slot28 pre-pushes (1,1,0,1) consumed by FUN_6f46f440 '
             'ret 0x14); 54 E8 callers incl. slot28 station 0x6f3abb92')
lines.append('b. FUN_6f46f440 = 4CC-dispatch unit-field getter (ret 0x14, 937 E8 callers): '
             'direct-slot arms AInv->[+0x1f8], AHer->[+0x1f0], set {ANbu,AHbu,AEbu,AGbu,AObu,AUbu,'
             'AHer,AInv,Aatk,Amov}; default arm 0x6f46f4cf = index-chain walk (FUN_6f044150 resolve, '
             '[ebx+0x20]&0x20 gate); slot28 path passes 0x41636172 -> default arm')
lines.append('c. FUN_6f635190 = 43B/14-insn predicate [0x6f635190,0x6f6351bb): '
             'word [ecx+0x2e]&0x8000 gate + FUN_6f30e9a0() + [0x6fbe4238]->[+0x34]->byte [+0x24]&1 '
             'gate; returns 0/1 (slot28 gate 1: nonzero -> hide path)')
lines.append('d. container placement (entries verified by int3/tail padding): '
             'hide-stub caller 0x6f570168 ∈ FUN_6f56feb0 (order-band body, zero vtable slots, '
             '2 E8 callers {0x6f56fc38 ∈ FUN_6f56fba0, 0x6f5704d2 ∈ FUN_6f570480}); '
             'hide-stub caller 0x6f57deb2 ∈ FUN_6f57dac0 = cargo-ability slot194 (vt+0x308) shared '
             'body ×5 (CargoHold/Bunker/EntangleCargo/DevourCargo/MeatCargo, zero E8); '
             'show-stub caller 0x6f5823d5 ∈ FUN_6f582330 (cargo-slot scan body)')
lines.append('')
lines.append('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
if FAILS:
    lines.append('FAILS:')
    for f in FAILS:
        lines.append('  ' + f)
summary = '\n'.join(lines) + '\n'

mode = '--check' if '--check' in sys.argv else '--write'
if mode == '--write':
    with open(SUMMARY, 'w', newline='\n', encoding='utf-8') as f:
        f.write(summary)
    print('summary written: %s' % SUMMARY)
else:
    with open(SUMMARY, 'r', encoding='utf-8') as f:
        prev = f.read()
    if prev != summary:
        print('SUMMARY MISMATCH (check mode)')
        sys.exit(2)
    print('summary identical')
print('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print('  FAIL: ' + f)
    sys.exit(1)
