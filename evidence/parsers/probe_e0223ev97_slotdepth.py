#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_e0223ev97_slotdepth.py — RENDER-EV-97（render 台账第 97 轮）零桥＋REA 双通道探针。

消费对象：e0223.md RENDER-EV-95 增补节「沿留移交（第 96 轮起）」②
＝CStatBar::slot31（FUN_6f3b06a0）/CUnitTip::slot28（FUN_6f3b0700）上游深度计算调用站面。
（在库 join：EV95 事实② 体级 asm／e0231+e0242 0x80268 GameState 事件域／e0231 CGameWar3 会话带。）

运行：python -I evidence/parsers/probe_e0223ev97_slotdepth.py [--write|--check]
摘要：evidence/summaries/e0223ev97-slotdepth.txt（确定性双跑同哈希）。
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
RAW = os.path.join(ROOT, 'evidence', 'raw')
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'e0223ev97-slotdepth.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

NEW_RAWS = [
    'out-20261214034920-ev55-a-slotdepth-sites-b71y-9z0r.json',
    'out-20261214035056-ev55-b-slotdepth-bodies-6ami-djxm.json',
    'out-20261214035416-ev55-c-slotdepth-upstream-3i3u-s930.json',
    'out-20261214035538-ev55-d-depth-conversion-as6j-2uyd.json',
    'out-20261214041043-ev55-e-tooltip-sibs-callers-o4yd-3f2a.json',
    'out-20261214041143-ev55-f-gamebar-registry-fxk1-ap86.json',
    'out-20261214041304-ev55-g-gamewar3-ctors-b5dp-dzgy.json',
    'out-20261214041315-ev55-h-gamewar3-fill-ek54-gql0.json',
]

_raw_cache = {}


def load_raw(fn):
    if fn not in _raw_cache:
        with open(os.path.join(RAW, fn), 'r', encoding='utf-8') as f:
            _raw_cache[fn] = json.load(f)
    return _raw_cache[fn]


def raw_callers(fn, idx, proc):
    """normalized_result of procedure_callers result #idx in raw fn"""
    r = load_raw(fn)['results'][idx]
    obj = json.loads(r['result']['content'][0]['text'])
    return obj.get('normalized_result')


_DLL_BYTES = None
_SECS = None
_T = None


def dll():
    global _DLL_BYTES, _SECS, _T
    if _DLL_BYTES is None:
        with open(DLL, 'rb') as f:
            _DLL_BYTES = f.read()
        data = _DLL_BYTES
        pe_off = struct.unpack_from('<I', data, 0x3c)[0]
        num_sec = struct.unpack_from('<H', data, pe_off + 6)[0]
        opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
        img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        _SECS = []
        for i in range(num_sec):
            o = sec_off + i * 40
            name = data[o:o + 8].rstrip(b'\x00').decode('ascii', 'replace')
            vsz, va, rsz, ro = struct.unpack_from('<IIII', data, o + 8)
            _SECS.append((name, img_base + va, vsz, ro, rsz))
        tsec = [s for s in _SECS if s[0] == '.text'][0]
        _T = (tsec[1], tsec[2], data[tsec[3]:tsec[3] + tsec[4]])
    return _DLL_BYTES, _SECS, _T


def va2fo(va):
    _, secs, _ = dll()
    for name, sva, vsz, ro, rsz in secs:
        if sva <= va < sva + rsz:
            return ro + (va - sva)
    return None


def r32(va):
    fo = va2fo(va)
    if fo is None:
        return None
    return struct.unpack_from('<I', dll()[0], fo)[0]


def rbytes(va, n):
    fo = va2fo(va)
    return dll()[0][fo:fo + n]


def rstr(va, m=80):
    fo = va2fo(va)
    if fo is None:
        return None
    data = dll()[0]
    e = data.find(b'\x00', fo, fo + m)
    return data[fo:(e if e != -1 else fo + m)].decode('ascii', 'replace')


def bytes_hex(va, n):
    return rbytes(va, n).hex()


def e8_e9_callers(target):
    _, _, (tva, tvsz, tb) = dll()
    hits = []
    for i in range(len(tb) - 5):
        if tb[i] in (0xe8, 0xe9):
            rel = struct.unpack_from('<i', tb, i + 1)[0]
            if (tva + i + 5 + rel) & 0xffffffff == target:
                hits.append(tva + i)
    return hits


def ff2_disp8(disp):
    _, _, (tva, tvsz, tb) = dll()
    hits = []
    for i in range(len(tb) - 4):
        if tb[i] != 0xff:
            continue
        m = tb[i + 1]
        if (m & 0xC0) != 0x40 or (m & 0x38) != 0x10:
            continue
        d = tb[i + 3] if (m & 7) == 4 else tb[i + 2]
        if d == disp:
            hits.append(tva + i)
    return hits


def ff2_disp32(disp):
    _, _, (tva, tvsz, tb) = dll()
    hits = []
    for i in range(len(tb) - 6):
        if tb[i] != 0xff:
            continue
        m = tb[i + 1]
        if (m & 0xC0) != 0x80 or (m & 0x38) != 0x10:
            continue
        off = i + 3 if (m & 7) == 4 else i + 2
        d = struct.unpack_from('<i', tb, off)[0]
        if d == disp:
            hits.append(tva + i)
    return hits


def ff4_disp(disp):
    _, _, (tva, tvsz, tb) = dll()
    hits = []
    for i in range(len(tb) - 4):
        if tb[i] != 0xff:
            continue
        m = tb[i + 1]
        if (m & 0x38) != 0x20:
            continue
        if (m & 0xC0) == 0x40:
            d = tb[i + 3] if (m & 7) == 4 else tb[i + 2]
            if d == disp:
                hits.append(tva + i)
        elif (m & 0xC0) == 0x80:
            off = i + 3 if (m & 7) == 4 else i + 2
            d = struct.unpack_from('<i', tb, off)[0]
            if d == disp:
                hits.append(tva + i)
    return hits


def ff_abs_calls(vt_slot_va):
    """FF 15 / FF 25 absolute forms targeting a vtable slot address"""
    _, _, (tva, tvsz, tb) = dll()
    hits = []
    for i in range(len(tb) - 6):
        if tb[i] == 0xff and tb[i + 1] in (0x15, 0x25):
            if struct.unpack_from('<I', tb, i + 2)[0] == vt_slot_va:
                hits.append(tva + i)
    return hits


def imm32_text(va):
    _, _, (tva, tvsz, tb) = dll()
    pat = struct.pack('<I', va)
    hits = []
    pos = 0
    while True:
        k = tb.find(pat, pos)
        if k == -1:
            break
        hits.append(tva + k)
        pos = k + 1
    return hits


def is_code_ptr(v):
    _, _, (tva, tvsz, _) = dll()
    return v is not None and tva <= v < tva + tvsz


def vtable_membership(fn):
    data, secs, _ = dll()
    out = []
    for name, sva, vsz, ro, rsz in secs:
        if name not in ('.rdata', '.data'):
            continue
        sec = data[ro:ro + rsz]
        pat = struct.pack('<I', fn)
        pos = 0
        while True:
            k = sec.find(pat, pos)
            if k == -1:
                break
            va = sva + k
            pos = k + 1
            start = va
            while is_code_ptr(r32(start - 4)):
                start -= 4
            slot = (va - start) // 4
            col = r32(start - 4)
            tn = '?'
            if col:
                sig, off, cdoff, td, chd = [r32(col + i * 4) for i in range(5)]
                if sig == 0 and td:
                    tn = '%s@%s#%d' % (rstr(td + 8), hex(start), slot)
            out.append(tn)
    return out


def rtti_bases(vt):
    data = dll()[0]
    col = r32(vt - 4)
    sig, off, cdoff, td, chd = [r32(col + i * 4) for i in range(5)]
    nb = r32(chd + 8)
    bca = r32(chd + 12)
    out = []
    for i in range(nb):
        bd = r32(bca + i * 4)
        btd = r32(bd)
        pmd = struct.unpack_from('<iii', data, va2fo(bd + 8))
        out.append('%s(%d,%d,%d)' % (rstr(btd + 8), pmd[0], pmd[1], pmd[2]))
    return out


FAILS = []
PASS = []


def check(name, cond, detail=''):
    if cond:
        PASS.append(name)
    else:
        FAILS.append('%s: %s' % (name, detail))
        print('  FAIL %s: %s' % (name, detail))


def main():
    data, secs, _ = dll()
    check('g0_dll_sha256', hashlib.sha256(data).hexdigest() == DLL_SHA, 'digest')

    total_calls = 0
    raw_hashes = []
    for fn in NEW_RAWS:
        p = os.path.join(RAW, fn)
        rb = open(p, 'rb').read()
        h = hashlib.sha256(rb).hexdigest()
        raw_hashes.append((fn, h))
        d = json.loads(rb.decode('utf-8'))
        check('g1_raw_%s_count' % fn[17:24], len(d.get('results', [])) > 0, 'empty')
        for idx, r in enumerate(d['results']):
            total_calls += 1
            res = r.get('result', {})
            check('g1_raw_%s_%d_ok' % (fn[17:24], idx), not res.get('isError', False), 'isError')
            obj = json.loads(res['content'][0]['text'])
            subj = obj.get('subject')
            if subj is not None:
                check('g1_raw_%s_%d_dlg' % (fn[17:24], idx),
                      subj.get('digest', {}).get('sha256') == DLL_SHA, 'digest')
            else:
                got = obj.get('result', {}).get('sha256')
                check('g1_raw_%s_%d_open' % (fn[17:24], idx), got == DLL_SHA, 'digest')

    # ---- B1 在库 join 钉（EV95 现文） ----
    check('b1_cstatbar_slot31', r32(0x6f98f52c + 31 * 4) == 0x6f3b06a0, 'vt')
    check('b1_cherolevelbar_slot31', r32(0x6f991010 + 31 * 4) == 0x6f3b06a0, 'vt')
    check('b1_cunittip_slot28', r32(0x6f9949a0 + 28 * 4) == 0x6f3b0700, 'vt')
    check('b1_3b06a0_or_7c_2_a', bytes_hex(0x6f3b06b0, 4) == '83487c02', 'bytes')
    check('b1_3b06a0_or_7c_2_b', bytes_hex(0x6f3b06d4, 4) == '83487c02', 'bytes')

    # ---- B3 直呼负结论（四体零 E8/E9） ----
    for tgt in (0x6f3b0620, 0x6f3b0670, 0x6f3b06a0, 0x6f3b0700):
        check('b3_e8e9_zero_%x' % tgt, e8_e9_callers(tgt) == [], 'nonempty')

    # ---- B4 间接调用站普查（disp8/disp32/jmp/abs） ----
    exp_7c = [0x6f09b8cb, 0x6f09ce52, 0x6f09ce90, 0x6f0e3599, 0x6f0e9ab6, 0x6f0e9d2d,
              0x6f1c1ec2, 0x6f1cb242, 0x6f25c737, 0x6f25ed4a, 0x6f267110, 0x6f3e9805,
              0x6f4af35a, 0x6f4bb5db, 0x6f4c730a, 0x6f4fae62, 0x6f500542, 0x6f6aa920,
              0x6f6aa994, 0x6f6ad554, 0x6f6b7376, 0x6f751442, 0x6f840ff6]
    exp_70 = [0x6f09ca14, 0x6f0bb4fb, 0x6f0bb51b, 0x6f0bb737, 0x6f0bb7ef, 0x6f186529,
              0x6f3509e5, 0x6f380e12, 0x6f3a54ad, 0x6f3a54bb, 0x6f3aa60d, 0x6f3ac2ae,
              0x6f3bd248, 0x6f75874c, 0x6f7598ec, 0x6f840f34]
    check('b4_ff2_d8_7c', ff2_disp8(0x7c) == exp_7c, 'list')
    check('b4_ff2_d8_70', ff2_disp8(0x70) == exp_70, 'list')
    check('b4_ff2_d32_7c', ff2_disp32(0x7c) == [], 'nonempty')
    check('b4_ff2_d32_70', ff2_disp32(0x70) == [], 'nonempty')
    exp_jmp = [0x6f0e3548, 0x6f8020cf, 0x6f802b79]
    got_jmp = sorted(ff4_disp(0x7c) + ff4_disp(0x70))
    check('b4_ff4_jmp', got_jmp == exp_jmp, 'list %s' % [hex(x) for x in got_jmp])
    for slot_va, nm in ((0x6f98f5a8, 'cstatbar31'), (0x6f99108c, 'cherolevelbar31'),
                        (0x6f994a10, 'cunittip28')):
        check('b4_abs_zero_%s' % nm, ff_abs_calls(slot_va) == [], 'nonempty')

    # ---- B6 slot30 形（disp8 0x78）54 站 ----
    check('b6_ff2_d8_78_count', len(ff2_disp8(0x78)) == 54, 'count %d' % len(ff2_disp8(0x78)))

    # ---- C1 体 asm 钉（字节全形） ----
    check('c1_3b0620_hex', bytes_hex(0x6f3b0620, 0x43) ==
          '558bec56578bf933f639b734010000762c8b872c0100008b04b08b883401000085c974108b01'
          'f30f10450851f30f110424ff5028463bb73401000072d45f5e5dc20400', 'hex')
    check('c1_3b0670_hex', bytes_hex(0x6f3b0670, 0x21) ==
          '558bec8b893401000085c974108b01f30f10450851f30f110424ff50285dc20400', 'hex')
    check('c1_09b8b0_hex', bytes_hex(0x6f09b8b0, 0x2b) ==
          '558bec83793000751e568b711c85f67e15578b7d088b4e0c578b01ff507c8b760885f67ff0'
          '5f5e5dc20400', 'hex')
    check('c1_09b8b0_station', bytes_hex(0x6f09b8cb, 3) == 'ff507c', 'station')
    check('c1_1c3330_hex', bytes_hex(0x6f1c3330, 0xd) == '558bec8b45088b4481585dc204', 'hex')
    check('c1_0bc080_hex', bytes_hex(0x6f0bc080, 0x2a) ==
          '558bec51f30f108928010000f30f109130010000f30f10812c010000f30f5cd1f30f5cc1'
          'f30f5ed0f30f', 'hex')
    check('c1_1cb240_thunk', bytes_hex(0x6f1cb240, 0xa) == '8b01ff507cb801000000', 'thunk')

    # ---- D1 CGameWar3 表与写站 ----
    col = r32(0x6f965d58 - 4)
    sig, off, cdoff, td, chd = [r32(col + i * 4) for i in range(5)]
    check('d1_gamewar3_rtti', rstr(td + 8) == '.?AVCGameWar3@@', rstr(td + 8))
    check('d1_gamewar3_slot3', r32(0x6f965d58 + 3 * 4) == 0x6f1c1e40, 'slot3')
    check('d1_gamewar3_slot2', r32(0x6f965d58 + 2 * 4) == 0x6f1bf0a0, 'slot2')
    col2 = r32(0x6f965d88 - 4)
    s2, o2, c2, td2, chd2 = [r32(col2 + i * 4) for i in range(5)]
    check('d1_secondary_rtti', rstr(td2 + 8) ==
          '.?AV?$TAllocatorHashTable@UIdReg@@VHASHKEY_STRIPACKED@@$0IA@@@', rstr(td2 + 8))
    check('d1_primary_store_a', bytes_hex(0x6f1babbd, 7) == '585d966fc74604', 'bytes')
    check('d1_primary_store_b', bytes_hex(0x6f1bd61f, 7) == '585d966f33dbc7', 'bytes')
    check('d1_secondary_store', bytes_hex(0x6f1bab35, 7) == 'c7477c885d966f', 'bytes')

    # ---- D2 基链 RTTI ----
    check('d2_cstatbar_bases', rtti_bases(0x6f98f52c) == [
        '.?AVCStatBar@@(0,-1,0)', '.?AVCSimpleStatusBar@@(0,-1,0)',
        '.?AVCSimpleFrame@@(0,-1,0)', '.?AVCLayoutFrame@@(0,-1,0)'], 'bases')
    check('d2_cherolevelbar_bases', rtti_bases(0x6f991010) == [
        '.?AVCHeroLevelBar@@(0,-1,0)', '.?AVCStatBar@@(0,-1,0)',
        '.?AVCSimpleStatusBar@@(0,-1,0)', '.?AVCSimpleFrame@@(0,-1,0)',
        '.?AVCLayoutFrame@@(0,-1,0)'], 'bases')
    check('d2_cunittip_bases', rtti_bases(0x6f9949a0) == [
        '.?AVCUnitTip@@(0,-1,0)', '.?AVCSimpleFrame@@(0,-1,0)',
        '.?AVCLayoutFrame@@(0,-1,0)'], 'bases')
    check('d2_gamewar3_bases', rtti_bases(0x6f965d58) == [
        '.?AVCGameWar3@@(0,-1,0)', '.?AVCSynchronousData@@(0,-1,0)'], 'bases')

    # ---- D3 CSimpleFrame 族表短／CSimpleRegion 槽／CLayoutFrame join ----
    check('d3_sframe_vt_store', bytes_hex(0x6f0b8c2e, 6) == 'c706a4c8956f', 'store')
    check('d3_sframe_vt_rtti', rstr(r32(r32(0x6f95c8a4 - 4) + 12) + 8) == '.?AVCSimpleFrame@@', 'rtti')
    check('d3_sframe_slot31_short', r32(0x6f95c8a4 + 31 * 4) == 0, 'nonzero')
    check('d3_sregion_slot25', r32(0x6f95cd88 + 25 * 4) == 0x6f0bf980, 'slot25')
    check('d3_sregion_slot26', r32(0x6f95cd88 + 26 * 4) == 0x6f0bf890, 'slot26')
    check('d3_sregion_slot28', r32(0x6f95cd88 + 28 * 4) == 0x6f0c0190, 'slot28')
    check('d3_clf_join_s1', r32(0x6f95cb54 + 1 * 4) == 0x6f0bd240, 'slot1')
    check('d3_clf_join_s4', r32(0x6f95cb54 + 4 * 4) == 0x6f0bce10, 'slot4')
    check('d3_clf_join_s6', r32(0x6f95cb54 + 6 * 4) == 0x6f0bce40, 'slot6')
    check('d3_clf_join_s7', r32(0x6f95cb54 + 7 * 4) == 0x6f0bcdf0, 'slot7')

    # ---- F1 E8 caller 列表钉 ----
    exp_6f09ce60 = [0x6f095a2b, 0x6f0aa094, 0x6f0b0371, 0x6f0b0389, 0x6f0b03a1, 0x6f0b03b9,
                    0x6f0b03d1, 0x6f0b03e9, 0x6f0b0401, 0x6f0b0419, 0x6f0ca27e, 0x6f2889a4,
                    0x6f2928a0, 0x6f292de1, 0x6f292f5c, 0x6f293056, 0x6f293163, 0x6f29359e,
                    0x6f29365c, 0x6f29375f, 0x6f293ad3, 0x6f293bb8, 0x6f293fbc, 0x6f2941f1,
                    0x6f2944cc, 0x6f2945a7, 0x6f294b46, 0x6f294c21, 0x6f294d31, 0x6f299635,
                    0x6f299677, 0x6f299bb7, 0x6f2b5455, 0x6f2b54ae, 0x6f2b5537, 0x6f2b5591,
                    0x6f2b561a, 0x6f2b5674, 0x6f2b56ec, 0x6f2b5742, 0x6f2b5f15, 0x6f2b5f7c,
                    0x6f2b61f7, 0x6f2b625b, 0x6f2b64c7, 0x6f2b651d, 0x6f2b801c, 0x6f2bc27d,
                    0x6f2bceea, 0x6f2c4474, 0x6f2ddf36, 0x6f2e4f4e, 0x6f2e4f9f, 0x6f2e6a12,
                    0x6f2e6c76, 0x6f2e6ec2, 0x6f2e7dde, 0x6f2e9e11, 0x6f37f4e9, 0x6f393e97,
                    0x6f39ccf4, 0x6f39ce33, 0x6f3bf6bc]
    check('f1_e8_6f09ce60', e8_e9_callers(0x6f09ce60) == exp_6f09ce60, 'list')
    exp_6f09ce30 = [0x6f0aa9fc, 0x6f0b02f1, 0x6f0b02fd, 0x6f0b0309, 0x6f0b0315,
                    0x6f0b0321, 0x6f0b032d, 0x6f0b0339, 0x6f0b0345]
    check('f1_e8_6f09ce30', e8_e9_callers(0x6f09ce30) == exp_6f09ce30, 'list')
    check('f1_e8_6f09b8b0', e8_e9_callers(0x6f09b8b0) == [0x6f0a9d19], 'list')
    exp_ctors = {
        0x6f383f60: [0x6f374f2f, 0x6f37ef0e, 0x6f37ef94, 0x6f380bd1, 0x6f380c52,
                     0x6f380d92, 0x6f3818c1, 0x6f381947],
        0x6f384ed0: [0x6f37472d],
        0x6f388980: [0x6f38b676],
        0x6f380d60: [0x6f347cdf],
    }
    for tgt, exp in exp_ctors.items():
        check('f1_e8_ctor_%x' % tgt, e8_e9_callers(tgt) == exp, 'list')

    # ---- G2 宿主身份（vtable membership 钉） ----
    def mem_is(fn, want):
        return vtable_membership(fn) == want

    check('g2_1c1e40', mem_is(0x6f1c1e40, ['.?AVCGameWar3@@@0x6f965d58#3']), 'mem')
    check('g2_393ce0', mem_is(0x6f393ce0, ['.?AVCChatDialog@@@0x6f98f864#55']), 'mem')
    check('g2_39ca70', mem_is(0x6f39ca70, ['.?AVCLeaderboardListBoxItem@@@0x6f9927ec#69']), 'mem')
    check('g2_0aa8f0', mem_is(0x6f0aa8f0, ['.?AVCStatusBar@@@0x6f95b1b0#60']), 'mem')
    check('g2_3e9800', mem_is(0x6f3e9800, ['.?AVCMaskDetect@@@0x6f99fddc#23']), 'mem')
    check('g2_3bd1e0', mem_is(0x6f3bd1e0, ['.?AVCInventoryBar@@@0x6f991900#27']), 'mem')
    check('g2_0bb6c0', mem_is(0x6f0bb6c0, [
        '.?AVCSimpleButton@@@0x6f95c9a4#20', '.?AVCSimpleCheckbox@@@0x6f95ca30#20',
        '.?AVCShrinkingButton@@@0x6f98f5b0#20', '.?AVCTrainableButton@@@0x6f98f628#20',
        '.?AVCCommandButton@@@0x6f98f6a8#20', '.?AVCHeroBarButton@@@0x6f990e44#20',
        '.?AVCReplayButton@@@0x6f993abc#20']), 'mem')
    check('g2_0bb760', mem_is(0x6f0bb760, [
        '.?AVCSimpleButton@@@0x6f95c9a4#21', '.?AVCSimpleCheckbox@@@0x6f95ca30#21',
        '.?AVCShrinkingButton@@@0x6f98f5b0#21', '.?AVCTrainableButton@@@0x6f98f628#21',
        '.?AVCCommandButton@@@0x6f98f6a8#21', '.?AVCHeroBarButton@@@0x6f990e44#21',
        '.?AVCReplayButton@@@0x6f993abc#21']), 'mem')
    check('g2_3af070', mem_is(0x6f3af070, ['.?AVCToolTipWar3@@@0x6f98f2e4#28']), 'mem')
    check('g2_3af090', mem_is(0x6f3af090, ['.?AVCUberToolTipWar3@@@0x6f98f364#28']), 'mem')
    check('g2_ed00', mem_is(0x6f25ed00, [
        '.?AVCIntegerEventReg@@@0x6f973608#3', '.?AVCIntegerGameStateEventReg@@@0x6f973d84#3']), 'mem')
    check('g2_1c1e40_host_only', vtable_membership(0x6f1c1e40).__len__() == 1, 'extra hosts')

    # ---- H1 ev55 raw join（callers/resolve 在库回读） ----
    cr = raw_callers(NEW_RAWS[7], 2, 0)
    check('h1_6f1bab90_callers', cr == ['0x6f026190', '0x6f234420'], str(cr))
    cr2 = raw_callers(NEW_RAWS[7], 3, 0)
    check('h1_6f1bd5f0_callers', cr2 == ['0x6f1bf0a0'], str(cr2))

    # ---- G3 事件域 imm32 站普查（e0231 join 面） ----
    exp_80268 = [0x6f25c73e, 0x6f25d115, 0x6f25ed2e, 0x6f25f8de, 0x6f262c30,
                 0x6f262d6c, 0x6f269888, 0x6f26c5a9, 0x6f26d05e, 0x6f69daf7]
    check('g3_imm_80268', imm32_text(0x80268) == exp_80268, 'list')
    check('g3_imm_80267', imm32_text(0x80267) ==
          [0x6f2652cf, 0x6f26711a, 0x6f26981a], 'list')

    # ---- 摘要 ----
    lines = []
    lines.append('RENDER-EV-97 E-0223 沿留② slot31/slot28 上游深度调用站面 — 探针摘要')
    lines.append('探针: probe_e0223ev97_slotdepth.py  PASS %d / FAIL %d' % (len(PASS), len(FAILS)))
    lines.append('raws(%d):' % len(NEW_RAWS))
    for fn, h in raw_hashes:
        lines.append('  %s sha256=%s' % (fn, h))
    lines.append('REA 调用总数=%d 全零 isError' % total_calls)
    lines.append('B4 disp8 0x7c 站 %d／0x70 站 %d／disp32 零／jmp %d／绝对形零／disp8 0x78 站 54'
                 % (len(ff2_disp8(0x7c)), len(ff2_disp8(0x70)), len(ff4_disp(0x7c) + ff4_disp(0x70))))
    lines.append('E8: 6f3b06a0=0 6f3b0700=0 6f3b0620=0 6f3b0670=0 6f09b8b0=1(0x6f0a9d19) '
                 '6f09ce30=9 6f09ce60=63')
    lines.extend([
        '①深度施加体族：CStatBar/CHeroLevelBar slot31=FUN_6f3b06a0（[+0x144]/[+0x134] 两子区域 or[+0x7c],2+vt+0x28 深度，EV95 join）；'
        '新闭 FUN_6f3b0620=行环深度助手（[+0x12c] 数组×[+0x134] 计数→元素[+0x134] 子区域 vt+0x28）与 FUN_6f3b0670=单区深度助手（[this+0x134] 直写）＝两者 vtable 成员零＋E8/E9 零＝静态未达。',
        '②slot28 基体=FUN_6f0bc080 lerp 归一化 getter（(cur−min)/(max−min)，asm 钉 subss×2+divss float10 返回）＝CBuildTimeIndicator/CStatBar/CHeroLevelBar 三表共享；'
        'CToolTipWar3 slot28=FUN_6f3af070（[+0x17c]=值+FUN_6f0bcb50）、CUberToolTipWar3 slot28=空体、CUnitTip slot28=FUN_6f3b0700 深度覆写＝tooltip 三兄弟分域；'
        'CSimpleRegion slot28=FUN_6f0c0190（slot25=6f0bf980/slot26=6f0bf890 与 EV95 join）；FUN_6f3a5480 [+0x134]->slot28(2,1)/(1,0)=CSimpleRegion::slot28 双参（非深度域销案）。',
        '③上游四通道负结论：直呼 E8/E9 四体全零；call [reg+0x7c]（disp8 23 站+disp32 0）与 call [reg+0x70]（disp8 16 站）39 站容器身份全表甄别＝零站指向三体接收者；'
        'jmp [reg+0x7c/0x70]（FF/4）三站 {0x6f0e3548,0x6f8020cf,0x6f802b79}=文本/回放带非三体；绝对形 call/jmp [abs] 对三 vt 槽址=零站。',
        '④CLayer/CFrame 泛型 slot31 基体=FUN_6f09b8b0（0x2B asm：cmp [ecx+0x30],0 短路＋[+0x1c] 子帧链逐子 call [eax+0x7c] 站 0x6f09b8cb）＝[+0x30]==0 传播/≠0 吸收停传，150+ CFrame 族表共享；'
        '值 setter 兄弟族 FUN_6f09ce30（[+0x30]=FUN_6f04f200() 获取+派发）/FUN_6f09ce60（[+0x30]=FUN_6f099ac0(p)（→FUN_6f17f870 stpl.h intern "%s-%d-%f" ≤1.0 钳制）+派发）/FUN_6f09cea0（[+0x34]+守卫+slot32 派发）；'
        'E8 callers：6f09ce30=9（0x6f0aa9fc+FUN_6f0b02e0 七站簇 jumptable 折叠）、6f09ce60=63（HUD 带 0x6f3bf6bc∈FUN_6f3bf490 CMultiboardListBoxElement ctor/0x6f393e97∈FUN_6f393ce0 CChatDialog slot55/0x6f39ccf4+0x6f39ce33∈FUN_6f39ca70 CLeaderboardListBoxItem slot69/0x6f0ca27e∈FUN_6f0ca1d0 0.0153f 注入）；'
        'CSimpleFrame 基表 0x6f95c8a4 短表（slot31 越界=0）＝条族长表槽位类自扩展、与 CFrame 族 slot31 非同虚点；基链 RTTI：CStatBar←CSimpleStatusBar←CSimpleFrame←CLayoutFrame／CHeroLevelBar←CStatBar／CUnitTip←CSimpleFrame←CLayoutFrame。',
        '⑤CGameWar3::slot3=FUN_6f1c1e40（主表 0x6f965d58 slot3；基链←CSynchronousData；次基 vt 0x6f965d88=TAllocatorHashTable<IdReg,HASHKEY_STRIPACKED,32>@off0 写站 0x6f1bab35 [this+0x7c]；'
        '主表写站 0x6f1babbd∈FUN_6f1bab90（callers {0x6f026190,0x6f234420}）与 0x6f1bd61f∈FUN_6f1bd5f0（caller {0x6f1bf0a0}=恰主表 slot2））；'
        'slot3 体=版本日志（War3Build 1.27.0.52224）→[+0x30] 委托 vt+0 派发→十二槽广播 [this+0x58+i*4]→vt+0x7c(p1,p2)（asm 站 0x6f1c1ec2 ff527c；读取器 FUN_6f1c3330）；12 槽填装方静态未达（C7imm/89r/SIB 三形普查零+两 ctor 无该带写）＝沿留。',
        '⑥事件域 join（e0231 增补五/e0242 在库零重证）：0x80268=GameState 事件固定键（TriggerRegisterGameStateEvent 0x6f1f9650 订阅族；CGameVarChangedEvent@域+0x244→FUN_6f056340 桶分发）；'
        '0x80268 imm32 十站/0x80267 三站全表钉；FUN_6f25c6f0=订阅构造体（FUN_6f039880(&p2,-1,0x80268,this,0) 订阅原语+自身 slot31）与 FUN_6f25ed00=slot3 滤 [p1+8]==0x80268 派发自身 slot31＝事件→注册帧 slot31 桥。',
        '⑦构造路径注入：CStatusBar slot60（FUN_6f0aa8f0→FUN_6f09cea0 [+0x34]/slot32 域）；FUN_6f0ca1d0 0.0153f 常量；CChatDialog slot55 FUN_6f02a2f0(0) 偏好 float；CMultiboard/CLeaderboard Ordinal_401 池+FUN_6f0bd8a0 锚系。',
        '⑧杂带甄别销案：CMaskDetect slot23/CInventoryBar slot27 自呼、CSimpleButton 族 slot20/21 鼠标事件七表、0x6f1cb240 未解析 thunk（mov eax,[ecx];call [eax+0x7c];mov eax,1）＝CGameWar3 带自呼助手到达沿留。',
    ])
    lines.append('沿留（第 98 轮起）：①CGameWar3 12 槽填装方与 12 对象身份②CUnitTip::slot28 专有派发站③深度 float 的 GameState 键名/写方（e0231/e0242 域窗）'
                 '④FUN_6f17f870 变体 float10/指针 ABI 与 FUN_6f02a2f0 键0 名⑤0x6f0a9d19 与 FUN_6f0b02e0 七站簇 jumptable 臂语义⑥(b″)/(g) 运行期他机＋跨轨素材归域窗＋第 96 轮移交①③④维持。')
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
        sys.exit(1)


if __name__ == '__main__':
    main()
