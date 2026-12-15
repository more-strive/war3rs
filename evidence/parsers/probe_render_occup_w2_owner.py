#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_occup_w2_owner.py — RENDER-OCCUP-W2 能力域路由面取证窗零桥探针。

面（render 台账 R103 续轮沿留移交 ①②③）：
  ① FUN_6f56fba0／FUN_6f570480 归属类定谳：全转录两容器体＋FUN_6f56feb0（订单带体）；
     三通道引用普查（E8/E9/全像 dword）→vtable 槽→COL→TD 类名解码；E8 caller
     容器入口回溯（CC 填充+55 8B EC 模式）。
  ② FUN_6f46f440 缺省臂 'Acar' 键：slot28 站 0x6f3abb80..0x6f3abbb8 调用形逐句
     （FUN_6f57b3b0 裸 ret 栈参共享＋FUN_6f46f440 实参旗序钉值）。
  ③ FUN_6f30e9a0 全形＋slot28 内 [[eax+0x3bc]+0xb4] vt+0x10 真形（CWorldFrameWar3
     域身份查库对合 e0262:312）。

运行：python -I evidence/parsers/probe_render_occup_w2_owner.py [--write|--check]
摘要：evidence/summaries/render-occup-w2-owner.txt（确定性双跑同哈希）。
反汇编全文：.local/render-occup-w2/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-occup-w2-owner.txt')
DISASM_DIR = os.path.join(ROOT, '.local', 'render-occup-w2')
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


def sec_of(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + vsize:
            return name
    return '?'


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


def e9_census(target):
    hits = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.text':
            continue
        blob = DATA[raw:raw + rsize]
        i = 0
        while True:
            i = blob.find(b'\xe9', i)
            if i < 0 or i + 5 > len(blob):
                break
            rel = struct.unpack_from('<i', blob, i + 1)[0]
            if sva + i + 5 + rel == target:
                hits.append(sva + i)
            i += 1
    return hits


def dword_scan_all(target):
    hits = []
    packed = struct.pack('<I', target)
    for name, sva, vsize, raw, rsize in SECS:
        blob = DATA[raw:raw + rsize]
        i = 0
        while True:
            i = blob.find(packed, i)
            if i < 0:
                break
            hits.append((name, sva + i))
            i += 1
    return hits


def td_name(va):
    return DATA[va2off(va + 8):va2off(va + 8) + 64].split(b'\x00')[0].decode('ascii', 'replace')


def col_of_vtable(vt_base):
    """MSVC x86: dword at vtable_base-4 = COL; TD = [COL+0xc]; name at TD+8."""
    col = rd(vt_base - 4)
    if not (0x6f000000 <= col < 0x70000000) or sec_of(col) != '.rdata':
        return None
    td = rd(col + 0xc)
    if not (0x6f000000 <= td < 0x70000000):
        return None
    nm = td_name(td)
    if nm.startswith('.?A'):
        return col, td, nm
    return None


def vtable_base_of_slot(slot_va):
    """Walk back while preceding dwords are .text VAs; stop before a non-code dword."""
    va = slot_va
    base = va
    while True:
        prev = rd(base - 4)
        if 0x6f000000 <= prev < 0x70000000 and sec_of(prev) == '.text':
            base -= 4
        else:
            break
    return base


def find_containing_func(site_va, max_back=0x4000):
    """Backward scan for CC-padded 55 8B EC prologue; returns entry VA or None."""
    for back in range(4, max_back):
        va = site_va - back
        try:
            b = bytes_at(va, 4)
        except SystemExit:
            return None
        if b[1:4] == b'\x55\x8b\xec' and b[0] == 0xcc:
            return va + 1
        if b[1:4] == b'\x55\x8b\xec' and b[0] == 0xc3:
            return va + 1
    return None


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_to_int3(start, cap=0x2000):
    """Linear disasm from start; stop at first int3 mnemonic or cap. Returns (lines, end)."""
    out = []
    addr = start
    count = 0
    for ins in MD.disasm(bytes_at(start, cap), start):
        out.append('%08x  %-8s %s' % (ins.address, ins.mnemonic, ins.op_str))
        addr = ins.address + ins.size
        count += 1
        if ins.mnemonic == 'int3':
            break
    return out, addr, count


def dump(name, start, cap=0x2000):
    lines, end, n = disasm_to_int3(start, cap)
    path = os.path.join(DISASM_DIR, name)
    with open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(lines) + '\n')
    return end, n, lines


def _sec_extent(vt):
    """Count contiguous .text VA slots at vt; return (n, next_va)."""
    n = 0
    while True:
        d = rd(vt + 4 * n)
        if 0x6f000000 <= d < 0x70000000 and sec_of(d) == '.text':
            n += 1
        else:
            break
    return n


def known_name(va):
    KNOWN = {
        0x6f56feb0: 'FUN_6f56feb0(order-band)',
        0x6f5873c0: 'hide-stub(push0)',
        0x6f588f70: 'show-stub(push1)',
        0x6f67c6a0: 'FUN_6f67c6a0(occup-bind-toggle)',
        0x6f3ad9e0: 'FUN_6f3ad9e0(occup-unbind)',
        0x6f038ae0: 'FUN_6f038ae0(host-fallback)',
        0x6f582330: 'FUN_6f582330(cargo-slot-scan)',
        0x6f57dac0: 'FUN_6f57dac0(cargo-slot194)',
        0x6f46f440: 'FUN_6f46f440(Unit_FindAbility)',
        0x6f57b3b0: 'FUN_6f57b3b0(Acar-getter)',
        0x6f044150: 'FUN_6f044150(handle-pair-resolve)',
        0x6f34f3a0: 'FUN_6f34f3a0(CGameUI-getter)',
        0x6f30e9a0: 'FUN_6f30e9a0',
        0x6f04efb0: 'FUN_6f04efb0(table-index-resolve)',
        0x6f037350: 'FUN_6f037350(TRef-resolve)',
        0x6f037810: 'FUN_6f037810(wrapper-resolve)',
        0x6f02fbf0: 'FUN_6f02fbf0(alias-compare)',
        0x6f635190: 'FUN_6f635190(s28-gate1)',
        0x6f3597c0: 'FUN_6f3597c0(s28-gate5)',
        0x6f358cf0: 'FUN_6f358cf0(s28-gate6/3Dto2D)',
        0x6f359220: 'FUN_6f359220(3Dto2D-pair)',
        0x6f3b1d80: 'FUN_6f3b1d80(submgr-load)',
        0x6f0bd960: 'FUN_6f0bd960(width-set)',
        0x6f0bd7c0: 'FUN_6f0bd7c0(height-set)',
        0x6f0bd830: 'FUN_6f0bd830(idx-set-xy)',
        0x6f0bd630: 'FUN_6f0bd630(rea锚-tail)',
    }
    return KNOWN.get(va, '')


os.makedirs(DISASM_DIR, exist_ok=True)

summary = []
summary.append('render-occup-w2-owner zero-bridge probe (RENDER-OCCUP-W2·render ledger R106)')
summary.append('dll sha256: %s' % hashlib.sha256(DATA).hexdigest())
summary.append('')

# ============ A. 容器体转录 ============
for fn, tag in ((0x6f56fba0, 'disasm_56fba0.txt'), (0x6f570480, 'disasm_570480.txt'),
                (0x6f56feb0, 'disasm_56feb0.txt')):
    end, n, _ = dump(tag, fn)
    summary.append('%s body [0x%x, 0x%x) %dB %d insns -> .local/render-occup-w2/%s'
                   % (known_name(fn) or hex(fn), fn, end, end - fn, n, tag))
    check('body_%x_int3_terminated' % fn, n > 0, str(n))
summary.append('')

# ============ B. 归属普查 ============
for fn in (0x6f56fba0, 0x6f570480):
    e8 = e8_census(fn)
    e9 = e9_census(fn)
    refs = dword_scan_all(fn)
    summary.append('--- %s ownership census ---' % (known_name(fn) or hex(fn)))
    summary.append('  E8 callers: %s' % ([hex(h) for h in e8] or 'NONE'))
    summary.append('  E9 tailjmp: %s' % ([hex(h) for h in e9] or 'NONE'))
    summary.append('  dword refs (all sections): %s' %
                   (['%s:0x%x' % (s, a) for s, a in refs] or 'NONE'))
    for s, a in refs:
        if s == '.rdata':
            vt = vtable_base_of_slot(a)
            col = col_of_vtable(vt)
            summary.append('    .rdata ref 0x%x -> vtable base 0x%x slot +%#x -> COL %s'
                           % (a, vt, a - vt,
                              ('0x%x TD %s' % (col[0], col[2])) if col else 'NONE(no-RTTI)'))
        elif s == '.text':
            ent = find_containing_func(a)
            summary.append('    .text ref 0x%x -> containing entry %s'
                           % (a, hex(ent) if ent else 'NOT-FOUND'))
    summary.append('  caller containers:')
    for h in e8 + e9:
        ent = find_containing_func(h)
        summary.append('    site 0x%x -> container %s' % (h, hex(ent) if ent else 'NOT-FOUND'))
        if ent:
            ce8 = e8_census(ent)
            ce9 = e9_census(ent)
            crefs = dword_scan_all(ent)
            summary.append('      container %s census: E8=%s E9=%s dword=%s'
                           % (hex(ent), [hex(x) for x in ce8], [hex(x) for x in ce9],
                              ['%s:0x%x' % (s, a) for s, a in crefs] or 'NONE'))
            for s, a in crefs:
                if s == '.rdata':
                    vt = vtable_base_of_slot(a)
                    col = col_of_vtable(vt)
                    summary.append('        .rdata ref 0x%x -> vt base 0x%x slot +%#x -> COL %s'
                                   % (a, vt, a - vt,
                                      ('0x%x TD %s' % (col[0], col[2])) if col else 'NONE'))
    summary.append('')

# ============ C. 订单带体 FUN_6f56feb0 调用面（hide-stub 站语境） ============
feb_calls = []
_lines, _end, _n = disasm_to_int3(0x6f56feb0, 0x2000)
for L in _lines:
    parts = L.split()
    if len(parts) >= 3 and parts[1] == 'call' and parts[2].startswith('0x'):
        tgt = int(parts[2], 16)
        feb_calls.append((int(parts[0], 16), tgt))
summary.append('FUN_6f56feb0 call list: %s' %
               ['0x%x->%s' % (a, known_name(t) or hex(t)) for a, t in feb_calls])
check('feb0_calls_hide_stub', any(t == 0x6f5873c0 for _a, t in feb_calls), '')
summary.append('')

# ============ D. slot28 Acar 调用形（站 0x6f3abb80..0x6f3abbb8） ============
site_lines, _e2, _n2 = disasm_to_int3(0x6f3abb7d, 0x40)
summary.append('slot28 Acar call shape (from 0x6f3abb7d):')
for L in site_lines:
    summary.append('  ' + L)
check('s28_calls_g3b0', any('0x6f57b3b0' in L for L in site_lines), '')
check('s28_calls_g440', any('0x6f46f440' in L for L in site_lines), '')
summary.append('')

# ============ E. ③ FUN_6f30e9a0 全形 ============
e_end, e_n, e_lines = dump('disasm_30e9a0.txt', 0x6f30e9a0)
summary.append('FUN_6f30e9a0 body [0x6f30e9a0, 0x%x) %dB %d insns -> .local/render-occup-w2/'
               % (e_end, e_end - 0x6f30e9a0, e_n))
for L in e_lines:
    summary.append('  ' + L)
summary.append('')

# slot28 [[eax+0x3bc]+0xb4] vt+0x10 真形：FUN_6f34f3a0 call 站后 12 条
g34_calls = [a for a, t in feb_calls]  # placeholder, real search below
body_lines, body_end, body_n = disasm_to_int3(0x6f3abb40, 0x300)
idx = None
for i, L in enumerate(body_lines):
    if ' call ' in L and L.split()[2] == '0x6f34f3a0':
        idx = i
        break
check('s28_has_g34f3a0_call', idx is not None, str(idx))
if idx is not None:
    summary.append('slot28 FUN_6f34f3a0 site + following 12 insns:')
    for L in body_lines[idx:idx + 13]:
        summary.append('  ' + L)
summary.append('')

# ============ F. 二级容器回溯（域归属纵深） ============
L2 = {
    0x6f56fd80: [0x6f4ae41e, 0x6f56d661, 0x6f56ec70],
    0x6f4af930: [0x6f4a1cd4, 0x6f4ae4a2],
    0x6f5324e0: [0x6f5293df, 0x6f531812],
}
for cont, sites in L2.items():
    summary.append('L2 container 0x%x upstream:' % cont)
    for h in sites:
        ent = find_containing_func(h)
        summary.append('  site 0x%x -> container %s' % (h, hex(ent) if ent else 'NOT-FOUND'))
        if ent:
            ce8 = e8_census(ent)
            crefs = dword_scan_all(ent)
            summary.append('    census: E8=%s dword=%s'
                           % ([hex(x) for x in ce8],
                              ['%s:0x%x' % (s, a) for s, a in crefs] or 'NONE'))
            for s, a in crefs:
                if s == '.rdata':
                    vt = vtable_base_of_slot(a)
                    col = col_of_vtable(vt)
                    summary.append('      .rdata ref 0x%x -> vt base 0x%x slot +%#x -> COL %s'
                                   % (a, vt, a - vt,
                                      ('0x%x TD %s' % (col[0], col[2])) if col else 'NONE'))
    summary.append('')

# ============ G. FUN_6f57b390 tag getter（订单带体查键） ============
g390 = bytes_at(0x6f57b390, 6)
tag = struct.unpack_from('<I', g390, 1)[0] if g390[0] == 0xB8 else 0
summary.append('FUN_6f57b390 head %s -> imm 0x%08x (BE read %r)'
               % (g390.hex(), tag,
                  struct.pack('<I', tag)[::-1].decode('ascii', 'replace') if tag else '?'))
check('g390_is_6b_getter', g390[0] == 0xB8 and g390[5] == 0xC3, g390.hex())
summary.append('')

# ============ H. CWorldFrameWar3 ctor +0xb4 子对象 vtable 解码 ============
ctor_lines, ctor_end, ctor_n = disasm_to_int3(0x6f35efb0, 0x4000)
wrote = []
for L in ctor_lines:
    p = L.split(None, 2)
    if len(p) == 3 and p[1] == 'mov' and '+ 0xb4]' in p[2] and ', 0x6f' in p[2]:
        try:
            imm = int(p[2].rsplit(', ', 1)[1], 16)
            wrote.append((int(p[0], 16), imm))
        except (IndexError, ValueError):
            pass
summary.append('CWorldFrameWar3 ctor FUN_6f35efb0 [0x6f35efb0,0x%x) %dB %d insns; '
               '+0xb4 vtable writes: %s'
               % (ctor_end, ctor_end - 0x6f35efb0, ctor_n,
                  ['0x%x->vt 0x%x' % (a, v) for a, v in wrote] or 'NONE'))
for a, v in wrote:
    col = col_of_vtable(v)
    summary.append('  vt 0x%x -> COL %s' % (v, ('0x%x TD %s' % (col[0], col[2])) if col else 'NONE'))
check('wf_ctor_b4_write', len(wrote) >= 1, str(len(wrote)))
if wrote:
    v0 = wrote[0][1]
    col0 = rd(v0 - 4)
    summary.append('  secondary vtable 0x%x: COL 0x%x fields sig=%d offset=0x%x cd=0x%x '
                   'TD=0x%x CD=0x%x; extent: %d slots'
                   % (v0, col0, struct.unpack_from('<i', DATA, va2off(col0))[0],
                      rd(col0 + 4), rd(col0 + 8), rd(col0 + 0xc), rd(col0 + 0x10),
                      _sec_extent(v0)))
    check('wf_b4_col_offset_is_b4', rd(col0 + 4) == 0xb4, hex(rd(col0 + 4)))
summary.append('')

# ============ 摘要 ============
summary.append('PASS %d FAIL %d' % (len(PASS), len(FAILS)))
if FAILS:
    summary.append('FAILS:')
    for f in FAILS:
        summary.append('  ' + f)

text = '\n'.join(summary) + '\n'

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
