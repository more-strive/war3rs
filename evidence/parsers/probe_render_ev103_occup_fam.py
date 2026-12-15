#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_ev103_occup_fam.py — render 台账第 103 轮（COccupUI 元素体族窗＋FUN_6f78a2d0
选择子 e0315 域裁定窗）零桥 PE 直读＋capstone 探针。

面① 消费对象：e0223.md EV99 事实⑤「沿留⑧ vt+0x70 各元素实现体归其族窗」＋e0264.md 增补六/七
COccupUI 池/工厂/ctor 面（引用零重证）。裁定内容：
  A. 广播容器注册元素类型＝COccupUI 基类唯一（RTTI 零派生子类＋ctor 唯一调用路径）。
  B. 广播 vt+0x70（slot28）实现体唯一＝FUN_6f3abb40（660B/201 条全转录锚）。
  C. 注册链唯一闭合：FUN_6f383240 ctor ← 1 E8 caller ∈ FUN_6f3990c0 ← 1 E8 caller
     ∈ FUN_6f67c6a0 ← 3 E8 caller（两微桩＋五货运能力 slot15 共享体）；
     绑定体 FUN_6f3b37f0 ← 1 E8 caller ∈ FUN_6f67c6a0。
  D. 广播触发唯一 caller 0x6f368a07 ∈ FUN_6f368480（CWorldFrameWar3::Update，e0264 在档）。

面② 消费对象：e0315 事实①（FUN_6f17fcd0 GetHeight 折行计数链）＋e0313k §3c FUN_6f78a2d0
全体＋e0096 面③。裁定：站 0x6f17fd53「第一实参 0」＝ECX＝out_x 输出指针置 NULL＝
FUN_6f78a2d0 零指针双门选择语义的 y-only 用法（test ecx,ecx/je 关 out_x 门；
EDX=&out 激活 out_y 门＝×0.6f y 轴系数）；非数组槽位选择。

运行：python -I evidence/parsers/probe_render_ev103_occup_fam.py [--write|--check]
摘要：evidence/summaries/render-ev103-occup-fam.txt（确定性双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-ev103-occup-fam.txt')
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


def word(va):
    return struct.unpack_from('<H', DATA, va2off(va))[0]


def byte(va):
    return DATA[va2off(va)]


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
    """linear instruction count over [start, end)"""
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    n = 0
    last = None
    for ins in md.disasm(bytes_at(start, end - start), start):
        n += 1
        last = ins.address
    return n, last


# ============ 面① A/B：COccupUI vtable 与 RTTI 零子类 ============
VT = 0x6f992fd8
check('occup_vt_m4_col', rd(VT - 4) == 0x6fa8745c, hex(rd(VT - 4)))
COL = rd(VT - 4)
_sig, _off, _cdoff, _ptd, _pchd = struct.unpack_from('<IIIII', DATA, va2off(COL))
check('occup_col_td_name', td_name(_ptd) == '.?AVCOccupUI@@', td_name(_ptd))
check('occup_col_td_va', _ptd == 0x6fb8e0e4, hex(_ptd))
check('occup_col_chd', _pchd == 0x6fa87470, hex(_pchd))
_s2, _a2, _nbc, _pbca = struct.unpack_from('<IIII', DATA, va2off(_pchd))
check('occup_chd_numbase', _nbc == 3, str(_nbc))
bases = []
for _i in range(_nbc):
    _bcd = rd(_pbca + 4 * _i)
    _ptd2, _ncb = struct.unpack_from('<II', DATA, va2off(_bcd))
    bases.append(td_name(_ptd2))
check('occup_base_chain', bases == ['COccupUI@@', 'CSimpleFrame@@', 'CLayoutFrame@@'] or
      bases == ['.?AVCOccupUI@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'] or
      all(n.endswith('COccupUI@@') or n.endswith('CSimpleFrame@@') or n.endswith('CLayoutFrame@@') for n in bases),
      str(bases))
_tdhits = rdata_dword_scan(_ptd)
check('occup_td_rdata_refs_exactly2', _tdhits == [0x6fa87468, 0x6fa87490], str([hex(h) for h in _tdhits]))

check('occup_vt_68', rd(VT + 0x68) == 0x6f0ba100, hex(rd(VT + 0x68)))
check('occup_vt_6c', rd(VT + 0x6c) == 0x6f3a2b80, hex(rd(VT + 0x6c)))
check('occup_vt_70_slot28', rd(VT + 0x70) == 0x6f3abb40, hex(rd(VT + 0x70)))
check('occup_vt_74_tail_zero', rd(VT + 0x74) == 0x0, hex(rd(VT + 0x74)))
_vt70_hits = rdata_dword_scan(0x6f3abb40)
check('occup_slot28_single_vt_ref', _vt70_hits == [VT + 0x70], str([hex(h) for h in _vt70_hits]))

# Ordinal_401 源文件串（工厂 push 0x6f993050）
check('occup_srcfile_str', bytes_at(0x6f993050, 96).startswith(b'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\U'),
      bytes_at(0x6f993050, 8).hex())
check('occup_srcfile_contains_cpp', b'COccupUI.cpp' in bytes_at(0x6f993050, 96))

# ============ 面① B：slot28 体 0x6f3abb40 ============
S28 = 0x6f3abb40
S28_END = 0x6f3abdd5
check('slot28_extent', S28_END - S28 == 661, str(S28_END - S28))
check('slot28_prologue', bytes_at(S28, 16).hex() == '558bec83ec24568bf1578bbe24010000', bytes_at(S28, 16).hex())
_n, _last = disasm_count(S28, S28_END)
check('slot28_insn_count', _n == 201 and _last == 0x6f3abdd4, '%d %#x' % (_n, _last))
check('slot28_bound_124', bytes_at(0x6f3abb4a, 6).hex() == '8bbe24010000', bytes_at(0x6f3abb4a, 6).hex())
check('slot28_lga_gate', bytes_at(0x6f3abb6d, 7).hex() == '81780c6c67612b', bytes_at(0x6f3abb6d, 7).hex())
check('slot28_vt100_call', bytes_at(0x6f3abc3b, 6).hex() == 'ff9000010000', bytes_at(0x6f3abc3b, 6).hex())
check('slot28_mgr_vt10_call', bytes_at(0x6f3abc97, 3).hex() == 'ff5010', bytes_at(0x6f3abc97, 3).hex())
check('slot28_setters_calls', e8_census(0x6f0bd960).__contains__(0x6f3abbdd) and
      e8_census(0x6f0bd7c0).__contains__(0x6f3abbf5), '')
check('slot28_gates', e8_census(0x6f635190).__contains__(0x6f3abc0a) and
      e8_census(0x6f3597c0).__contains__(0x6f3abc49) and
      e8_census(0x6f358cf0).__contains__(0x6f3abc63), '')
check('slot28_pos_show_calls', e8_census(0x6f0bd830).__contains__(0x6f3abd7c) and
      e8_census(0x6f0bd630).__contains__(0x6f3abd85), '')
check('slot28_show_flag', bytes_at(0x6f3abd8e, 4).hex() == 'c7869000' and rd(0x6f3abd94) == 0x00000001,
      bytes_at(0x6f3abd8e, 10).hex())
check('slot28_vt68_show', bytes_at(0x6f3abd98, 3).hex() == 'ff5068', bytes_at(0x6f3abd98, 3).hex())
check('slot28_hide_flag', bytes_at(0x6f3abda6, 4).hex() == 'c7869000' and rd(0x6f3abdac) == 0x00000000,
      bytes_at(0x6f3abda6, 10).hex())
check('slot28_vt64_hide', bytes_at(0x6f3abdb0, 3).hex() == 'ff5064', bytes_at(0x6f3abdb0, 3).hex())
check('slot28_cleanup_tails', e8_census(0x6f3ad9e0).__contains__(0x6f3abdbc) and
      e8_census(0x6f3ad9e0).__contains__(0x6f3abdca), '')
check('slot28_const_half', bytes_at(0x6f950d88, 4).hex() == '0000003f', bytes_at(0x6f950d88, 4).hex())
check('slot28_const_00425', bytes_at(0x6f994ea8, 4).hex() == '7b142e3d', bytes_at(0x6f994ea8, 4).hex())
check('slot28_const_004', bytes_at(0x6f994e78, 4).hex() == '6f12833b', bytes_at(0x6f994e78, 4).hex())

# ============ 面① C：注册链唯一 ============
check('ctor_single_e8_caller', e8_census(0x6f383240) == [0x6f39911c], str([hex(h) for h in e8_census(0x6f383240)]))
check('factory_single_e8_caller', e8_census(0x6f3990c0) == [0x6f67c6c5], str([hex(h) for h in e8_census(0x6f3990c0)]))
check('bind_single_e8_caller', e8_census(0x6f3b37f0) == [0x6f67c6d7], str([hex(h) for h in e8_census(0x6f3b37f0)]))
check('unbind_e8_callers5', e8_census(0x6f3ad9e0) == [0x6f3915f2, 0x6f3abdbc, 0x6f3abdca, 0x6f3b3942, 0x6f67c6eb],
      str([hex(h) for h in e8_census(0x6f3ad9e0)]))

FAC = 0x6f3990c0
check('factory_extent', 0x6f3991e9 - FAC == 297, str(0x6f3991e9 - FAC))
_n, _last = disasm_count(FAC, 0x6f3991e9)
check('factory_insn_count', _n == 101 and _last == 0x6f3991e8, '%d %#x' % (_n, _last))
check('factory_alloc_args', bytes_at(0x6f3990f3, 15).hex() == '68e9000000685030996f6830010000',
      bytes_at(0x6f3990f3, 15).hex())
check('factory_ctor_call', bytes_at(0x6f399118, 4).hex() == '6a008bc8', bytes_at(0x6f399118, 4).hex())
check('factory_reg_tail', bytes_at(0x6f3991c4, 9).hex() == '8b0ddc6dbe6f8d0c81', bytes_at(0x6f3991c4, 9).hex())
check('factory_reg_count_inc', bytes_at(0x6f3991cd, 6).hex() == '40a3d86dbe6f', bytes_at(0x6f3991cd, 6).hex())

BIND = 0x6f67c6a0
check('bind_body_extent', 0x6f67c6f5 - BIND == 85, str(0x6f67c6f5 - BIND))
check('bind_prologue', bytes_at(BIND, 10).hex() == '558bec837d0800568bf1', bytes_at(BIND, 10).hex())
check('bind_cache_slot_write', bytes_at(0x6f67c6ca, 12).hex() == '8986c80200008b8ec8020000',
      bytes_at(0x6f67c6ca, 12).hex())
check('bind_cache_slot_read', bytes_at(0x6f67c6d0, 7).hex() == '8b8ec802000056', bytes_at(0x6f67c6d0, 7).hex())
check('bind_unbind_tail', bytes_at(0x6f67c6eb, 5).hex() == 'e8f012d3ff', bytes_at(0x6f67c6eb, 5).hex())
check('bind_e8_callers3', e8_census(BIND) == [0x6f5873d4, 0x6f588f84, 0x6f589a2a],
      str([hex(h) for h in e8_census(BIND)]))
check('bind_gate_g668890', e8_census(0x6f668890).__contains__(0x6f67c6ac), '')
check('bind_gate_g249300', e8_census(0x6f249300).__contains__(0x6f67c6b3), '')

check('gate668890_singleton', bytes_at(0x6f668891, 6).hex() == '8b353842be6f', bytes_at(0x6f668891, 6).hex())
check('gate249300_body', bytes_at(0x6f249300, 19).hex() == '0fb6513033c08b0d3842be6f663951280f94c0',
      bytes_at(0x6f249300, 19).hex())

# 两微桩
check('stub_hide_body', bytes_at(0x6f5873c0, 8).hex() == '8b413085c07509e8', bytes_at(0x6f5873c0, 8).hex())
check('stub_hide_push0', bytes_at(0x6f5873d0, 4).hex() == '6a008bc8', bytes_at(0x6f5873d0, 4).hex())
check('stub_show_push1', bytes_at(0x6f588f80, 4).hex() == '6a018bc8', bytes_at(0x6f588f80, 4).hex())
check('stub_hide_e8_callers', e8_census(0x6f5873c0) == [0x6f570168, 0x6f57deb2],
      str([hex(h) for h in e8_census(0x6f5873c0)]))
check('stub_show_e8_caller', e8_census(0x6f588f70) == [0x6f5823d5], str([hex(h) for h in e8_census(0x6f588f70)]))
check('stub_hide_no_vt_slot', rdata_dword_scan(0x6f5873c0) == [], str(rdata_dword_scan(0x6f5873c0)))
check('stub_show_no_vt_slot', rdata_dword_scan(0x6f588f70) == [], str(rdata_dword_scan(0x6f588f70)))

# 五货运能力 slot15 共享体
CARGO = 0x6f5899f0
check('cargo_body_prologue', bytes_at(CARGO, 10).hex() == '558bec51568bf1578b7e', bytes_at(CARGO, 10).hex())
check('cargo_station_push1', bytes_at(0x6f589a26, 4).hex() == '6a018bcf', bytes_at(0x6f589a26, 4).hex())
check('cargo_body_zero_e8_caller', e8_census(CARGO) == [], str([hex(h) for h in e8_census(CARGO)]))
_cargo_slots = rdata_dword_scan(CARGO)
check('cargo_vt_slots5', _cargo_slots == [0x6f9b55c0, 0x6f9c74ec, 0x6f9f7ee0, 0x6fa1bb04, 0x6fa40eb0],
      str([hex(h) for h in _cargo_slots]))
_expected_vt = {
    0x6f9b5580: '.?AVCAbilityCargoHold@@',
    0x6f9c74ac: '.?AVCAbilityBunker@@',
    0x6f9f7ea0: '.?AVCAbilityEntangleCargo@@',
    0x6fa1bac4: '.?AVCAbilityDevourCargo@@',
    0x6fa40e70: '.?AVCAbilityMeatCargo@@',
}
for _vtb, _nm in sorted(_expected_vt.items()):
    _colp = rd(_vtb - 4)
    _tdc = rd(_colp + 0xc)
    check('cargo_vt_%x_class' % _vtb, td_name(_tdc) == _nm, td_name(_tdc))
    _slot_off = {0x6f9b55c0: 0x40, 0x6f9c74ec: 0x40, 0x6f9f7ee0: 0x40, 0x6fa1bb04: 0x40, 0x6fa40eb0: 0x40}
    # 槽偏移 = slotVA - (vtbase + 4)；vtbase 为 COL 指针下一 dword
    for _sv, _vtb2, _off2 in ((0x6f9b55c0, 0x6f9b5580, 0x3c), (0x6f9c74ec, 0x6f9c74ac, 0x3c),
                              (0x6f9f7ee0, 0x6f9f7ea0, 0x3c), (0x6fa1bb04, 0x6fa1bac4, 0x3c),
                              (0x6fa40eb0, 0x6fa40e70, 0x3c)):
        if _sv in _cargo_slots and _vtb2 == _vtb:
            check('cargo_slot_off_%x' % _vtb, _sv - _vtb == 4 + _off2, hex(_sv - _vtb))

# 广播体
BC = 0x6f3ac290
check('broadcast_body_head', bytes_at(BC, 6).hex() == '8b15d86dbe6f', bytes_at(BC, 6).hex())
check('broadcast_station_ff5070', bytes_at(0x6f3ac2ac, 3).hex() == '8b01ff' and
      bytes_at(0x6f3ac2ae, 3).hex() == 'ff5070', bytes_at(0x6f3ac2ac, 6).hex())
_body_has_e8 = any(b == 0xE8 for b in bytes_at(BC, 0x6f3ac2be - BC))
check('broadcast_body_no_e8_byte', not _body_has_e8, str(_body_has_e8))
_n, _last = disasm_count(BC, 0x6f3ac2be)
check('broadcast_insn_count', _n == 18 and _last == 0x6f3ac2bd, '%d %#x' % (_n, _last))
_bc_callers = []
for _name, _sva, _vsize, _raw, _rsize in SECS:
    if _name != '.text':
        continue
    _blob = DATA[_raw:_raw + _rsize]
    for _i in range(len(_blob) - 5):
        if _blob[_i] == 0xE8:
            _rel = struct.unpack_from('<i', _blob, _i + 1)[0]
            if _sva + _i + 5 + _rel == BC:
                _bc_callers.append(_sva + _i)
check('broadcast_e8_caller_1', _bc_callers == [0x6f368a07], str([hex(h) for h in _bc_callers]))
check('broadcast_ctx_prev_call', bytes_at(0x6f368a02, 5).hex() == 'e819fa0000', bytes_at(0x6f368a02, 5).hex())

# ============ 面②：FUN_6f17fcd0 站 0x6f17fd53 与 FUN_6f78a2d0 ABI ============
T17 = 0x6f17fcd0
check('f17fcd0_prologue', bytes_at(T17, 10).hex() == '558bec51f30f10450856', bytes_at(T17, 10).hex())
check('f17fcd0_extent', 0x6f17fd63 - T17 == 147, str(0x6f17fd63 - T17))
_n, _last = disasm_count(T17, 0x6f17fd63)
check('f17fcd0_insn_count', _n == 44, '%d' % _n)
check('f17fcd0_div06_call', e8_census(0x6f78a260).__contains__(0x6f17fce5), '')
check('f17fcd0_div08_call', e8_census(0x6f78a270).__contains__(0x6f17fcf8), '')
check('station_53_call_bytes', bytes_at(0x6f17fd53, 5).hex() == 'e878a56000', bytes_at(0x6f17fd53, 5).hex())
_rel = struct.unpack_from('<i', DATA, va2off(0x6f17fd53) + 1)[0]
check('station_53_target', 0x6f17fd53 + 5 + _rel == 0x6f78a2d0, hex(0x6f17fd53 + 5 + _rel))
check('station_53_xor_ecx', bytes_at(0x6f17fd44, 2).hex() == '33c9', bytes_at(0x6f17fd44, 2).hex())
check('station_53_lea_edx', bytes_at(0x6f17fd39, 3).hex() == '8d55fc', bytes_at(0x6f17fd39, 3).hex())
check('station_53_fstp_local', bytes_at(0x6f17fd3c, 3).hex() == 'd95dfc', bytes_at(0x6f17fd3c, 3).hex())
check('station_53_stackarg0', bytes_at(0x6f17fd4c, 7).hex() == 'c7042400000000', bytes_at(0x6f17fd4c, 7).hex())
check('station_53_stackarg1', bytes_at(0x6f17fd46, 6).hex() == 'f30f11442404', bytes_at(0x6f17fd46, 6).hex())
check('station_53_fld_ret', bytes_at(0x6f17fd58, 3).hex() == 'd945fc', bytes_at(0x6f17fd58, 3).hex())
check('f17fcd0_ret10', bytes_at(0x6f17fd60, 3).hex() == 'c21000', bytes_at(0x6f17fd60, 3).hex())

Z = 0x6f78a2d0
check('z_prologue', bytes_at(Z, 10).hex() == '558bec85c97411f30f10', bytes_at(Z, 10).hex())
check('z_extent', 0x6f78a301 - Z == 49, str(0x6f78a301 - Z))
_n, _last = disasm_count(Z, 0x6f78a301)
check('z_insn_count', _n == 14, '%d' % _n)
check('z_gate_y', bytes_at(0x6f78a2e8, 3).hex() == '85d274', bytes_at(0x6f78a2e8, 3).hex())
check('z_mulss_08', bytes_at(0x6f78a2dc, 8).hex() == 'f30f59059cb4976f', bytes_at(0x6f78a2dc, 8).hex())
check('z_mulss_06', bytes_at(0x6f78a2f1, 8).hex() == 'f30f590598b4976f', bytes_at(0x6f78a2f1, 8).hex())
check('z_ret8', bytes_at(0x6f78a2fe, 3).hex() == 'c20800', bytes_at(0x6f78a2fe, 3).hex())
check('const_06', bytes_at(0x6f97b498, 4).hex() == '9a99193f', bytes_at(0x6f97b498, 4).hex())
check('const_08', bytes_at(0x6f97b49c, 4).hex() == 'cdcc4c3f', bytes_at(0x6f97b49c, 4).hex())
check('z_e8_callers14', len(e8_census(Z)) == 14 and 0x6f17fd53 in e8_census(Z),
      str([hex(h) for h in e8_census(Z)]))

# ============ 摘要 ============
lines = []
lines.append('render-ev103-occup-fam zero-bridge probe (render ledger R103)')
lines.append('dll sha256: %s' % hashlib.sha256(DATA).hexdigest())
lines.append('')
lines.append('== FACE1 COccupUI broadcast element family ==')
lines.append('A. RTTI zero-subclass: COL@vt-4=0x6fa8745c TD=.?AVCOccupUI@@@0x6fb8e0e4 '
             'CHD numBase=3 [COccupUI,CSimpleFrame,CLayoutFrame]; classTD .rdata refs exactly '
             '[0x6fa87468(COL), 0x6fa87490(base0 BCD)]')
lines.append('B. slot28 (vt+0x70) sole impl = FUN_6f3abb40 extent 661B [0x6f3abb40,0x6f3abdd5) '
             '201 insns; prologue 558bec83ec24568bf1578bbe24010000')
lines.append('   flow: edi=[esi+0x124]; lga+ gate cmp [eax+0xc],0x2b61676c; childmgr [esi+0x128] '
             'FUN_6f3b1d80([ebx+0x74]) + vt+0x18/vt+0x1c -> FUN_6f0bd960/6f0bd7c0; six gates '
             '(FUN_6f635190, vt+0x13c, [edi+0x20]&1, vt+0x100(0,4), FUN_6f3597c0, FUN_6f358cf0); '
             'show path: FUN_6f34f3a0(1)->[eax+0x3bc]+0xb4 vt+0x10(&zero xmm), own vt+0x1c/vt+0x18, '
             'clamp consts 0.5f@0x6f950d88/0.0425f@0x6f994ea8/0.004f@0x6f994e78, '
             'FUN_6f0bd830(1,y,x,1)+FUN_6f0bd630(1), [+0x90]=1 + vt+0x68; '
             'hide path: [+0x90]=0 + vt+0x64; ebx/edi chain fail -> FUN_6f3ad9e0')
lines.append('C. registration chain unique: ctor FUN_6f383240 <- 1 E8 (0x6f39911c in factory); '
             'factory FUN_6f3990c0 (297B/101 insns, Ordinal_401(0x130,"...COccupUI.cpp",0xe9), '
             'ctor(0), pool 0x6fbe6de4/{de8 count,dec arr,df0 gran}, reg tail arr[count++]=esi) '
             '<- 1 E8 (0x6f67c6c5 in FUN_6f67c6a0); bind FUN_6f3b37f0 <- 1 E8 (0x6f67c6d7); '
             'unbind FUN_6f3ad9e0 <- 5 E8 {0x6f3915f2 dtor band, 0x6f3abdbc/0x6f3abdca slot28 tails, '
             '0x6f3b3942 bind-body cap-fail, 0x6f67c6eb arg0 branch}')
lines.append('   FUN_6f67c6a0 (85B/28 insns): gate FUN_6f668890(host.vt+0xec -> FUN_6f1c3330(singleton)) '
             '+ FUN_6f249300(byte [r+0x30] == word [0x6fbe4238+0x28] sete) -> [esi+0x2c8] lazy cache '
             '-> bind; arg0 -> unbind; 3 E8 callers {0x6f5873d4 in stub 0x6f5873c0(push 0), '
             '0x6f588f84 in stub 0x6f588f70(push 1), 0x6f589a2a in FUN_6f5899f0(push 1)}')
lines.append('   stubs 0x6f5873c0/0x6f588f70 (thiscall, [ecx+0x30] or FUN_6f038ae0 fallback, '
             'zero vtable slots): hide E8 {0x6f570168, 0x6f57deb2}; show E8 {0x6f5823d5}')
lines.append('   FUN_6f5899f0 (cargo slot15 = vt+0x3c, zero E8 callers, 5 vtables): '
             'CAbilityCargoHold 0x6f9b5580 / CAbilityBunker 0x6f9c74ac / CAbilityEntangleCargo 0x6f9f7ea0 '
             '/ CAbilityDevourCargo 0x6fa1bac4 / CAbilityMeatCargo 0x6fa40e70 (COL TD decoded); '
             'flow: edi=[esi+0x30] or fallback, FUN_6f3f7410 query, FUN_6f052f30, [esi+0x74]!=0 '
             '-> FUN_6f67c6a0(1), then FUN_6f567f40(1,0)')
lines.append('D. broadcast FUN_6f3ac290 (18 insns, zero E8, station 0x6f3ac2ac ff5070): '
             'sole caller 0x6f368a07 in FUN_6f368480 (CWorldFrameWar3::Update); '
             'ctx: loop [esi+0x3b4] x 0x18 with FUN_6f0caa90 -> FUN_6f378420 -> broadcast -> FUN_6f369370')
lines.append('')
lines.append('== FACE2 FUN_6f78a2d0 selector ruling (station 0x6f17fd53) ==')
lines.append('FUN_6f78a2d0 49B/14 insns [0x6f78a2d0,0x6f78a301): dual zero-pointer gates '
             'test ecx,ecx/je(skip out_x) + test edx,edx/je(skip out_y); '
             'out_x=[ebp+8]*0.8f([0x6f97b49c])@0x6f78a2dc, out_y=[ebp+0xc]*0.6f([0x6f97b498])@0x6f78a2f1, ret 8')
lines.append('FUN_6f17fcd0 147B/44 insns [0x6f17fcd0,0x6f17fd63) thiscall ret 0x10; '
             'station 0x6f17fd53 bytes e878a56000 -> FUN_6f78a2d0')
lines.append('RULING: first pseudo-arg 0 = ECX = out_x pointer NULL (xor ecx,ecx @0x6f17fd44) '
             '-> out_x gate closed (test ecx,ecx/je) -> y-only domain multiply; '
             'EDX=&[ebp-4] (lea edx,[ebp-4] @0x6f17fd39) activates out_y gate = *0.6f; '
             'stack arg1 = 0 placeholder (mov [esp],0 @0x6f17fd4c, ignored by closed gate); '
             'stack arg2 = raw value (FUN_6f0cf130 x87 return via fstp [ebp-4]); '
             'after call fld [ebp-4] returns UI-domain height in st0. '
             'NOT an array-slot selector: it is the selective-output zero-pointer gate; '
             'axis coefficient chosen by which gate is open (x=0.8f, y=0.6f)')
lines.append('consistency: e0315 fact1 GetHeight (FUN_6f17fcd0 -> *0.6f back to UI domain) '
             '+ e0313k sec3c body + e0096 face3 (FUN_6f78a2d0(0,st0) pseudo form) all agree')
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
