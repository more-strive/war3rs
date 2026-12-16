#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx2_ev.py — RENDER-MTX2-EV render 线取证窗零桥探针（worldrender 台账 w44 第 118 轮）。

任务面＝R116（RENDER-MATRIX-EV f1a67e4f）沿留⑦⑧⑨⑩（e0302 域件·第 116 轮增量「未决」①–④）：
  ⑦/① FUN_6f0a3a10 17 上游站逐站回调实参值（第 3 栈参 [ebp+0x10] 的 push 值分布）。
  ⑧/② uber 精灵 +0xc0/+0x108 直接写方（寄存器间接/他带通道普查；R116 族区域普查盲区修正）。
  ⑨/③ FUN_6f784350 双带实例拷贝体全形。
  ⑩/④ c280 附件带记录布局全图（R116 沿留句界「+0..+0xc3」；实际元素步长 0xdc，全图至 +0xdb）。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - 数据段＝工厂 FUN_6f7855c0 前半产物（esi），动画对象＝后半产物（vt 0x6fa5d038 写站
    0x6f78579b），[动画对象+0x44]＝数据段指针（FUN_6f04f1c0 站 0x6f7858e7）；相机带＝
    [数据段+0x78]（0xdc 分配器 FUN_6f786e30·元素构造体 FUN_6f781010）、附件带＝[数据段+0x80]
    （0xdc 分配器 FUN_6f787300·元素构造体 FUN_6f781a30·数组头 dword 计数）；动画对象
    +0x78/+0x80 槽（0x38/0x7c 分配器 FUN_6f787c20/FUN_6f7879b0）与数据段两带非同带＝
    R116 增量一「工厂双带」宿主张冠李戴勘误候选。
  - uber +0x108 矩阵块＝slot4 子对象（+0xec vt 0x6f964780）[+0x1c,+0x40) 区＝3×3 单位矩阵
    初值（ctor FUN_6f180270 十二站）；+0xc0＝slot1 子对象（+0xa4 vt 0x6f96476c）[+0x1c,+0x28)
    区（ctor movq 清零）；运行期写方 disp/lea/SIMD 块覆盖/vt 族/Draw 四体五通道 0 命中。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/立即数普查）；不启动任何进程、
不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx2_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx2-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/render-mtx2-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx2-ev.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

PASS = []
FAILS = []
SUM = []
PIN_GROUPS = []


def check(name, ok, detail=''):
    if ok:
        PASS.append(name)
    else:
        FAILS.append('%s %s' % (name, detail))


DATA = open(DLL, 'rb').read()
check('dll_sha256', hashlib.sha256(DATA).hexdigest() == DLL_SHA,
      hashlib.sha256(DATA).hexdigest())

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


def va2off(va):
    for _name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def rd(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def dw(va):
    return struct.unpack_from('<I', DATA, va2off(va))[0]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, nbytes):
    off = va2off(entry)
    code = DATA[off:off + nbytes]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def body_extent(entry, maxb=16384):
    ins = disasm(entry, maxb)
    end = ins[-1][0] + ins[-1][1]
    return ins, end


def e8_callers(target):
    out = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.text':
            continue
        n = min(vsize, rsize)
        blob = DATA[raw:raw + n]
        i = 0
        while True:
            j = blob.find(b'\xe8', i)
            if j < 0:
                break
            if j + 5 <= n:
                rel = struct.unpack_from('<i', blob, j + 1)[0]
                site = sva + j
                if site + 5 + rel == target:
                    out.append(site)
            i = j + 1
    return sorted(out)


def find_start(site, back=2048):
    """站址回扫真容器：序言候选逐个试（反汇编流须含站址）＝打包区假序言防护。"""
    for k in range(1, back):
        p = site - k
        try:
            oo = va2off(p)
        except SystemExit:
            return None
        if DATA[oo:oo + 3] == b'\x55\x8b\xec' and DATA[oo - 1] in (0xcc, 0xc3):
            off = va2off(p)
            code = DATA[off:off + (site - p) + 64]
            addrs = set()
            for i in MD.disasm(code, p):
                addrs.add(i.address)
            if site in addrs:
                return p
    return None


def pin_group(label, rows):
    PIN_GROUPS.append((label, rows))


def pin(key, s):
    if isinstance(key, int):
        return '%s: %s' % (hex(key), s)
    return '%s: %s' % (key, s)


def expect(ins, addr, mn_ops, tag):
    d = {a: (m, o) for a, s, m, o in ins}
    got = d.get(addr)
    mn, ops = mn_ops.split(' ', 1) if ' ' in mn_ops else (mn_ops, '')
    ok = got is not None and got[0] == mn and got[1].replace(' ', '') == ops.replace(' ', '')
    check(tag, ok, 'want[%s %s] got[%s]' % (
        mn, ops, ('%s %s' % got) if got else 'missing@0x%x' % addr))
    return ok


# ---------------------------------------------------------------------------
# S1 任务⑨ FUN_6f784350 动画对象拷贝体全形（192 条 extent [0x6f784350,0x6f78460e) ret 4）
# ---------------------------------------------------------------------------
INS, END = body_extent(0x6f784350)
check('copy_extent_end', END == 0x6f784610, 'end=0x%x' % END)
check('copy_ninstr', len(INS) == 192, 'n=%d' % len(INS))
rows = []
expect(INS, 0x6f78435a, 'mov edi, ecx', 'copy_edi_this')
expect(INS, 0x6f78435c, 'call 0x6f784260', 'copy_head_260')
expect(INS, 0x6f78436a, 'call 0x6f788410', 'copy_5c_8410')
expect(INS, 0x6f78437f, 'call 0x6f788780', 'copy_64_8780')
expect(INS, 0x6f78438d, 'call 0x6f7883a0', 'copy_70_83a0')
rows += [pin(0x6f78435c, '头段 FUN_6f784260(ECX=dst, 栈=src)＝+0..0x5c 区拷贝编排')]
# 相机带槽 +0x78/+0x7c（动画对象侧·0x38 分配器 FUN_6f787c20）
expect(INS, 0x6f78439f, 'call 0x6f787c20', 'copy_78_c20')
expect(INS, 0x6f7843a4, 'mov dword ptr [edi + 0x7c], ebx', 'copy_7c_count')
expect(INS, 0x6f7843ab, 'lea eax, [ebx*8]', 'copy_38_lea')
expect(INS, 0x6f7843b2, 'sub eax, ebx', 'copy_38_sub')
expect(INS, 0x6f7843b4, 'shl eax, 3', 'copy_38_shl3')
expect(INS, 0x6f7843be, 'call 0x6f771a66', 'copy_38_memcpy')
rows += [pin(0x6f78439f, '动画对象 +0x78 槽＝FUN_6f787c20（0x38 元素带）→ memcpy 计数×0x38（lea*8-sub-shl3）')]
# 附件带槽 +0x80/+0x84（动画对象侧·0x7c 分配器 FUN_6f7879b0）
expect(INS, 0x6f7843dc, 'call 0x6f7879b0', 'copy_80_9b0')
expect(INS, 0x6f7843e1, 'mov dword ptr [edi + 0x84], ebx', 'copy_84_count')
expect(INS, 0x6f7843eb, 'imul eax, ebx, 0x7c', 'copy_7c_imul')
expect(INS, 0x6f7843f8, 'call 0x6f771a66', 'copy_7c_memcpy')
rows += [pin(0x6f7843dc, '动画对象 +0x80 槽＝FUN_6f7879b0（0x7c 元素带）→ memcpy 计数×0x7c（imul 0x7c）')]
expect(INS, 0x6f784416, 'call 0x6f788810', 'copy_88_8810')
expect(INS, 0x6f784431, 'call 0x6f787270', 'copy_94_270')
expect(INS, 0x6f784440, 'shl ebx, 7', 'copy_80_shl7')
expect(INS, 0x6f78446b, 'call 0x6f7870f0', 'copy_9c_0f0')
expect(INS, 0x6f78447a, 'imul eax, ebx, 0x8c', 'copy_8c_imul')
expect(INS, 0x6f7844a8, 'call 0x6f787ee0', 'copy_a4_ee0')
expect(INS, 0x6f7844b7, 'imul eax, ebx, 0x74', 'copy_74_imul')
expect(INS, 0x6f7844e2, 'call 0x6f786f20', 'copy_ac_f20')
expect(INS, 0x6f7844f1, 'lea eax, [ebx*8]', 'copy_ac38_lea')
expect(INS, 0x6f7844fa, 'shl eax, 3', 'copy_ac38_shl3')
expect(INS, 0x6f784525, 'call 0x6f7873f0', 'copy_b4_3f0')
expect(INS, 0x6f784534, 'shl ebx, 6', 'copy_40_shl6')
expect(INS, 0x6f78455f, 'call 0x6f787820', 'copy_bc_820')
expect(INS, 0x6f78456e, 'shl ebx, 4', 'copy_10_shl4')
expect(INS, 0x6f784599, 'call 0x6f7875e0', 'copy_c4_5e0')
expect(INS, 0x6f7845a8, 'shl ebx, 4', 'copy_10b_shl4')
expect(INS, 0x6f7845c9, 'mov dword ptr [edi + 0xcc], eax', 'copy_cc_dword')
expect(INS, 0x6f7845d5, 'mov dword ptr [edi + 0xd0], eax', 'copy_d0_dword')
expect(INS, 0x6f7845ed, 'call 0x6f0dfbe0', 'copy_d4_dbe0')
expect(INS, 0x6f7845f5, 'mov dword ptr [edi + 0xe0], eax', 'copy_e0_dword')
expect(INS, 0x6f784601, 'mov dword ptr [edi + 0xe4], eax', 'copy_e4_dword')
expect(INS, 0x6f784607, 'mov eax, edi', 'copy_ret_this')
rows += [pin(0x6f7844e2, '+0xac 槽＝FUN_6f786f20（0x38 元素＝c2f0 状态槽 [ctx0+0xac]+0x38j 对合）→ memcpy ×0x38')]
rows += [pin(0x6f784607, '九带段步长谱 {+78:0x38, +80:0x7c, +94:0x80, +9c:0x8c, +a4:0x74, +ac:0x38, +b4:0x40, +bc:0x10, +c4:0x10}＋尾段直接 dword {+cc,+d0,+e0,+e4}＋FUN_6f0dfbe0(+0xd4)')]
cs = e8_callers(0x6f784350)
check('copy_e8_callers', cs == [0x6f7841e9, 0x6f785b67], [hex(x) for x in cs])
rows += [pin('callers', 'FUN_6f784350 E8 恰 2 {0x6f7841e9∈FUN_6f7841e0 拷贝编排, 0x6f785b67∈FUN_6f785920}')]

# 头段 FUN_6f784260（83 条 extent [0x6f784260,0x6f78434a) ret 4）
INS_H, END_H = body_extent(0x6f784260)
check('copyhead_extent_end', END_H == 0x6f784349, 'end=0x%x' % END_H)
check('copyhead_ninstr', len(INS_H) == 83, 'n=%d' % len(INS_H))
expect(INS_H, 0x6f78426b, 'mov dword ptr [edi + 4], 0', 'ch_4_zero')
expect(INS_H, 0x6f78427f, 'call 0x6f788060', 'ch_8_8060')
expect(INS_H, 0x6f78428b, 'shl ebx, 4', 'ch_10_shl4')
expect(INS_H, 0x6f7842ad, 'call 0x6f788710', 'ch_10_8710')
expect(INS_H, 0x6f7842c2, 'call 0x6f788810', 'ch_1c_8810')
expect(INS_H, 0x6f7842d7, 'call 0x6f788810', 'ch_28_8810')
expect(INS_H, 0x6f7842e9, 'call 0x6f787770', 'ch_34_770')
expect(INS_H, 0x6f7842fe, 'shl eax, 2', 'ch_1c_shl2')
expect(INS_H, 0x6f78431f, 'mov dword ptr [edi + 0x44], eax', 'ch_44_dwordsrc')
rows += [pin(0x6f78431f, '头段尾直接 dword {+3c,+40,+44,+48,+4c,+50,+54}；+0x44＝数据段指针直接共享（不复制数据段）')]
pin_group('S1 任务⑨ FUN_6f784350 动画对象拷贝体全形（192 条 ret 4＋头段 83 条）', rows)

# ---------------------------------------------------------------------------
# S2 任务⑩ 附件带/相机带分配器双体＋记录构造/析构＋布局全图＋工厂四带宿主
# ---------------------------------------------------------------------------
# FUN_6f787300 数据段 +0x80 附件带 0xdc 分配器（73 条 extent [0x6f787300,0x6f7873ec) ret 4）
INS_B, END_B = body_extent(0x6f787300)
check('allocB_extent_end', END_B == 0x6f7873eb, 'end=0x%x' % END_B)
check('allocB_ninstr', len(INS_B) == 87, 'n=%d' % len(INS_B))
rows = []
expect(INS_B, 0x6f78737f, 'mov edx, 0xdc', 'allocB_dc')
expect(INS_B, 0x6f787396, 'push 0x6fbb4df4', 'allocB_tag')
expect(INS_B, 0x6f7873b6, 'push 0x6f783830', 'allocB_dtor')
expect(INS_B, 0x6f7873bb, 'push 0x6f781a30', 'allocB_ctor')
expect(INS_B, 0x6f7873c1, 'lea ebx, [eax + 4]', 'allocB_elem')
expect(INS_B, 0x6f7873c4, 'mov dword ptr [eax], esi', 'allocB_headcount')
expect(INS_B, 0x6f7873cc, 'call 0x6f771ab4', 'allocB_fill')
expect(INS_B, 0x6f7873d5, 'mov dword ptr [edi], ebx', 'allocB_slot')
cs = e8_callers(0x6f787300)
check('allocB_e8_callers', cs == [0x6f785652], [hex(x) for x in cs])
rows += [pin(0x6f7873c4, '附件带分配器 FUN_6f787300：malloc n×0xdc+4·[eax]=n 计数头·元素区 eax+4 构造体 FUN_6f781a30/析构 FUN_6f783830·槽=元素区（跳头）·标签 0x6fbb4df4·E8 恰 1 {0x6f785652∈工厂＝[数据段+0x80]}')]
# FUN_6f786e30 数据段 +0x78 相机带 0xdc 分配器（68 条 extent [0x6f786e30,0x6f786f1c) ret 4）
INS_A, END_A = body_extent(0x6f786e30)
check('allocA_extent_end', END_A == 0x6f786f1b, 'end=0x%x' % END_A)
check('allocA_ninstr', len(INS_A) == 87, 'n=%d' % len(INS_A))
expect(INS_A, 0x6f786eaf, 'mov edx, 0xdc', 'allocA_dc')
expect(INS_A, 0x6f786ea6, 'mov dword ptr [ebp + 8], 0x6fbb4ee4', 'allocA_tag')
expect(INS_A, 0x6f786ee6, 'push 0x6f782d30', 'allocA_dtor')
expect(INS_A, 0x6f786eeb, 'push 0x6f781010', 'allocA_ctor')
expect(INS_A, 0x6f786ef1, 'lea ebx, [eax + 4]', 'allocA_elem')
expect(INS_A, 0x6f786ef4, 'mov dword ptr [eax], esi', 'allocA_headcount')
expect(INS_A, 0x6f786f05, 'mov dword ptr [edi], ebx', 'allocA_slot')
cs = e8_callers(0x6f786e30)
check('allocA_e8_callers', cs == [0x6f7856ed], [hex(x) for x in cs])
rows += [pin(0x6f786eaf, '相机带分配器 FUN_6f786e30：n×0xdc+4·计数头·构造体 FUN_6f781010/析构 FUN_6f782d30·标签 0x6fbb4ee4·E8 恰 1 {0x6f7856ed∈工厂＝[数据段+0x78]}')]
pin_group('S2a 任务⑩ 数据段两 0xdc 带分配器（计数头+4 结构＝c280/c2f0 0xdc 迭代对合）', rows)

# FUN_6f7879b0 动画对象 +0x80 槽 0x7c 分配器（59 条 extent [0x6f7879b0,0x6f787a34) ret 4）
INS_C, END_C = body_extent(0x6f7879b0)
check('anim80_extent_end', END_C == 0x6f787a33, 'end=0x%x' % END_C)
check('anim80_ninstr', len(INS_C) == 59, 'n=%d' % len(INS_C))
rows = []
expect(INS_C, 0x6f7879df, 'mov edx, 0x7c', 'anim80_7c')
expect(INS_C, 0x6f7879ef, 'push 0x6fbb5000', 'anim80_tag')
expect(INS_C, 0x6f787a12, 'call 0x6f781dc0', 'anim80_elemctor')
expect(INS_C, 0x6f787a17, 'add esi, 0x7c', 'anim80_stride')
cs = e8_callers(0x6f7879b0)
check('anim80_e8_callers', cs == [0x6f7840f1, 0x6f7843dc, 0x6f7857a5, 0x6f78860b, 0x6f788a0b],
      [hex(x) for x in cs])
rows += [pin(0x6f7879df, 'FUN_6f7879b0＝0x7c 元素分配器（逐元素 FUN_6f781dc0·标签 0x6fbb5000）；E8 恰 5＝{拷贝编排 0x6f7840f1/0x6f7843dc∈FUN_6f784350, 工厂 0x6f7857a5, dtor 侧 0x6f78860b/0x6f788a0b}')]
# FUN_6f787c20 动画对象 +0x78 槽 0x38 分配器（68 条 extent [0x6f787c20,0x6f787cfa) ret 4）
INS_D, END_D = body_extent(0x6f787c20)
check('anim78_extent_end', END_D == 0x6f787cf9, 'end=0x%x' % END_D)
check('anim78_ninstr', len(INS_D) == 68, 'n=%d' % len(INS_D))
expect(INS_D, 0x6f787c4f, 'mov edx, 0x38', 'anim78_38')
expect(INS_D, 0x6f787c5f, 'push 0x6fbb4fdc', 'anim78_tag')
expect(INS_D, 0x6f787c81, 'mov dword ptr [ecx - 0x14], 0', 'anim78_zero0')
expect(INS_D, 0x6f787cc3, 'mov word ptr [ecx - 0x28], 0', 'anim78_word')
expect(INS_D, 0x6f787cde, 'mov dword ptr [ecx - 0x18], 0x3f800000', 'anim78_onef')
cs = e8_callers(0x6f787c20)
check('anim78_e8_callers', cs == [0x6f784131, 0x6f78439f, 0x6f785879, 0x6f78863b, 0x6f788a2b],
      [hex(x) for x in cs])
rows += [pin(0x6f787cde, 'FUN_6f787c20＝0x38 元素分配器（元素内联清零·+0x34(rel)=1.0f 初值·标签 0x6fbb4fdc）；E8 恰 5＝{0x6f784131/0x6f78439f∈FUN_6f784350, 工厂 0x6f785879, dtor 侧 0x6f78863b/0x6f788a2b}')]
pin_group('S2b 动画对象 +0x78(0x38)/+0x80(0x7c) 槽分配器（与数据段两 0xdc 带非同带）', rows)

# FUN_6f781a30 附件记录 ctor（13 条 extent [0x6f781a30,0x6f781a76) bare ret）
INS_R, END_R = body_extent(0x6f781a30)
check('recA_extent_end', END_R == 0x6f781a76, 'end=0x%x' % END_R)
check('recA_ninstr', len(INS_R) == 13, 'n=%d' % len(INS_R))
rows = []
expect(INS_R, 0x6f781a31, 'push 7', 'recA_arg7')
expect(INS_R, 0x6f781a35, 'call 0x6f781fb0', 'recA_base')
expect(INS_R, 0x6f781a3a, 'mov dword ptr [esi], 0x6fa5cfb8', 'recA_vt')
expect(INS_R, 0x6f781a42, 'mov dword ptr [esi + 0xc4], 0', 'recA_c4')
expect(INS_R, 0x6f781a4c, 'mov dword ptr [esi + 0xc8], 0', 'recA_c8')
expect(INS_R, 0x6f781a56, 'mov dword ptr [esi + 0xd0], 0', 'recA_d0')
expect(INS_R, 0x6f781a60, 'mov dword ptr [esi + 0xd4], 0', 'recA_d4')
expect(INS_R, 0x6f781a6a, 'mov dword ptr [esi + 0xd8], 0xffffffff', 'recA_d8_sentinel')
rows += [pin(0x6f781a6a, '附件记录 ctor：基类 FUN_6f781fb0(7)→vt 0x6fa5cfb8→+0xc4/+0xc8/+0xd0/+0xd4 清零·+0xd8=-1 哨兵（cdd0 门1 站 0x6f77ce48 读）')]
# FUN_6f783830 附件记录 dtor（63 条 extent [0x6f783830,0x6f783895) 尾 jmp 基类）
INS_RD, END_RD = body_extent(0x6f783830)
check('recAdtor_extent_end', END_RD == 0x6f7838da, 'end=0x%x' % END_RD)
check('recAdtor_ninstr', len(INS_RD) == 63, 'n=%d' % len(INS_RD))
expect(INS_RD, 0x6f783844, 'push 0x6fa5cf60', 'recAdtor_tag102')
expect(INS_RD, 0x6f78385d, 'push 0x6f9565dc', 'recAdtor_tagm1')
expect(INS_RD, 0x6f783880, 'push 0x6fbb4d64', 'recAdtor_tagm2')
expect(INS_RD, 0x6f78388b, 'lea ecx, [esi + 4]', 'recAdtor_tail')
expect(INS_RD, 0x6f78388f, 'jmp 0x6f783db0', 'recAdtor_jmpbase')
rows += [pin(0x6f78388f, '附件记录 dtor：释放 {+0xbc(-2·0x6fbb4d64), +0xc4(0x102·0x6fa5cf60), +0xd0(-1·0x6f9565dc)}→lea ecx,[esi+4] 尾跳基类')]
pin_group('S2c 附件记录构造/析构（FUN_6f781a30/FUN_6f783830）＝布局全图子类区', rows)

# FUN_6f781fb0 记录基类 ctor（21 条 extent [0x6f781fb0,0x6f782019) ret 4）
INS_BASE, END_BASE = body_extent(0x6f781fb0)
check('base_extent_end', END_BASE == 0x6f78201b, 'end=0x%x' % END_BASE)
check('base_ninstr', len(INS_BASE) == 21, 'n=%d' % len(INS_BASE))
rows = []
expect(INS_BASE, 0x6f781fb6, 'lea ecx, [esi + 4]', 'base_sub_lea')
expect(INS_BASE, 0x6f781fb9, 'call 0x6f782310', 'base_sub_ctor')
expect(INS_BASE, 0x6f781fbe, 'mov al, byte ptr [ebp + 8]', 'base_arg')
expect(INS_BASE, 0x6f781fc1, 'mov byte ptr [esi + 0xb0], al', 'base_b0_type')
expect(INS_BASE, 0x6f781fc9, 'mov dword ptr [esi], 0x6fa5cfb0', 'base_vt')
expect(INS_BASE, 0x6f781fcf, 'mov dword ptr [esi + 0xa8], 0', 'base_a8')
expect(INS_BASE, 0x6f781fd9, 'mov dword ptr [esi + 0xac], 0', 'base_ac')
expect(INS_BASE, 0x6f781fe3, 'mov byte ptr [esi + 0xb1], 0', 'base_b1')
expect(INS_BASE, 0x6f782012, 'mov byte ptr [esi + 0x58], 0', 'base_58_byte')
cs = e8_callers(0x6f781fb0)
check('base_e8_callers', cs == [0x6f780ff5, 0x6f781485, 0x6f781785, 0x6f781a35,
                                0x6f781c05, 0x6f781ee5, 0x6f7820c5, 0x6f784cc2],
      [hex(x) for x in cs])
rows += [pin(0x6f781fc1, '记录基类 ctor：次基类 FUN_6f782310(ecx=+4)→[+0xb0]=arg byte（子类型码·附件=7）→vt 0x6fa5cfb0→+0xa8/+0xac/0xb1/0xb4/0xb8/0xbc/0xc0 清零→[+0x58] byte 清（cdd0 回调 ECX=rec+0x58 锚区）·E8 恰 8 子类族')]
# FUN_6f782310 次基类 ctor（28 条 extent [0x6f782310,0x6f78238f) bare ret）
INS_SUB, END_SUB = body_extent(0x6f782310)
check('sub_extent_end', END_SUB == 0x6f7823bc, 'end=0x%x' % END_SUB)
check('sub_ninstr', len(INS_SUB) == 28, 'n=%d' % len(INS_SUB))
SUBSEQ = [(0x6f782310, 'dword ptr [ecx], 0'), (0x6f782316, 'eax, ecx'),
          (0x6f782318, 'dword ptr [ecx + 4], 0'), (0x6f78231f, 'dword ptr [ecx + 0xc], 0'),
          (0x6f782326, 'dword ptr [ecx + 0x10], 0'), (0x6f78232d, 'dword ptr [ecx + 0x14], 0xffffffff'),
          (0x6f782334, 'dword ptr [ecx + 0x18], 1'), (0x6f78233b, 'dword ptr [ecx + 0x1c], 0'),
          (0x6f782342, 'dword ptr [ecx + 0x20], 0'), (0x6f782349, 'dword ptr [ecx + 0x28], 0'),
          (0x6f782350, 'dword ptr [ecx + 0x2c], 0'), (0x6f782357, 'dword ptr [ecx + 0x30], 0xffffffff'),
          (0x6f78235e, 'dword ptr [ecx + 0x34], 1'), (0x6f782365, 'dword ptr [ecx + 0x38], 0'),
          (0x6f78236c, 'dword ptr [ecx + 0x3c], 0'), (0x6f782373, 'dword ptr [ecx + 0x44], 0'),
          (0x6f78237a, 'dword ptr [ecx + 0x48], 0'), (0x6f782381, 'dword ptr [ecx + 0x4c], 0xffffffff'),
          (0x6f782388, 'dword ptr [ecx + 0x50], 1')]
for addr, ops in SUBSEQ:
    expect(INS_SUB, addr, 'mov %s' % ops, 'sub_%x' % addr)
rows += [pin(0x6f782310, '次基类 ctor（ecx=记录+4）：三段 {清×4,-1,1} 模式＝记录 [+0x4,+0x50)；dtor 侧指针槽 {+0x4,+0x10,+0x20,+0x2c,+0x3c,+0x48}（FUN_6f783db0 esi=记录+4 语境 {+0,+0xc,+0x1c,+0x28,+0x38,+0x44} 对合）')]
# FUN_6f783db0 基类 dtor 尾（55 条 extent [0x6f783db0,0x6f783e56) bare ret）
INS_BD, END_BD = body_extent(0x6f783db0)
check('basedtor_extent_end', END_BD == 0x6f783e56, 'end=0x%x' % END_BD)
check('basedtor_ninstr', len(INS_BD) == 55, 'n=%d' % len(INS_BD))
expect(INS_BD, 0x6f783dc1, 'push 0x6fa5cf60', 'bd_102')
expect(INS_BD, 0x6f783dd7, 'push 0x6f9565dc', 'bd_m1')
expect(INS_BD, 0x6f783e55, 'ret', 'bd_ret')
rows += [pin(0x6f783db0, '基类 dtor 尾：释放（esi=记录+4 语境）{+0(0x102), +0xc(-1), +0x1c(0x102), +0x28(-1), +0x38(0x102), +0x44(-1)}＝记录绝对 {+0x4,+0x10,+0x20,+0x2c,+0x3c,+0x48}')]
pin_group('S2d 记录基类/次基类 ctor＋dtor 尾＝布局全图 [+0x0,+0xc4) 区', rows)

# FUN_6f781010 相机记录 ctor（34 条 extent [0x6f781010,0x6f78112b) bare ret）
INS_CAM, END_CAM = body_extent(0x6f781010)
check('camrec_extent_end', END_CAM == 0x6f78112b, 'end=0x%x' % END_CAM)
check('camrec_ninstr', len(INS_CAM) == 34, 'n=%d' % len(INS_CAM))
expect(INS_CAM, 0x6f78103c, 'mov dword ptr [ecx], 0x6fa5cff0', 'camrec_vt')
expect(INS_CAM, 0x6f78102e, 'mov dword ptr [ecx + 0x18], 0xffffffff', 'camrec_18')
expect(INS_CAM, 0x6f781035, 'mov dword ptr [ecx + 0x1c], 1', 'camrec_1c')
expect(INS_CAM, 0x6f78107c, 'mov dword ptr [ecx + 0x90], 0xffffffff', 'camrec_90')
expect(INS_CAM, 0x6f781086, 'mov dword ptr [ecx + 0x94], 1', 'camrec_94')
expect(INS_CAM, 0x6f7810b8, 'mov dword ptr [ecx + 0xac], 0xffffffff', 'camrec_ac')
expect(INS_CAM, 0x6f7810c2, 'mov dword ptr [ecx + 0xb0], 1', 'camrec_b0')
expect(INS_CAM, 0x6f781112, 'mov dword ptr [ecx + 0xd4], 0xffffffff', 'camrec_d4')
expect(INS_CAM, 0x6f78111c, 'mov dword ptr [ecx + 0xd8], 1', 'camrec_d8')
rows += [pin(0x6f78103c, '相机记录 ctor（独立基·vt 0x6fa5cff0）：{+0x18:-1,+0x1c:1,+0x90:-1,+0x94:1,+0xac:-1,+0xb0:1,+0xd4:-1,+0xd8:1} 标记对模式·dtor FUN_6f782d30 释放 {+4,+10,+7c,+88,+98,+a4,+c0,+cc}')]
# 工厂 FUN_6f7855c0（267 条 extent [0x6f7855c0,0x6f785912) ret 0xc）
INS_F, END_F = body_extent(0x6f7855c0)
check('factory_extent_end', END_F == 0x6f785911, 'end=0x%x' % END_F)
check('factory_ninstr', len(INS_F) == 267, 'n=%d' % len(INS_F))
expect(INS_F, 0x6f7855cf, 'push 0x6fa5d0b8', 'fac_pushsize')
expect(INS_F, 0x6f7855ed, 'call 0x6f781300', 'fac_dataseg_ctor')
expect(INS_F, 0x6f785652, 'call 0x6f787300', 'fac_ds80_allocB')
expect(INS_F, 0x6f7856ed, 'call 0x6f786e30', 'fac_ds78_allocA')
expect(INS_F, 0x6f7856fb, 'call 0x6f787a40', 'fac_ds88')
expect(INS_F, 0x6f785709, 'call 0x6f7874f0', 'fac_ds90')
expect(INS_F, 0x6f78578d, 'call 0x6f7811a0', 'fac_anim_ctor')
expect(INS_F, 0x6f78579b, 'mov dword ptr [edi], 0x6fa5d038', 'fac_anim_vt')
expect(INS_F, 0x6f7857a5, 'call 0x6f7879b0', 'fac_anim80')
expect(INS_F, 0x6f7857b3, 'mov dword ptr [edi + 0x84], ebx', 'fac_anim84')
expect(INS_F, 0x6f785879, 'call 0x6f787c20', 'fac_anim78')
expect(INS_F, 0x6f78587e, 'mov dword ptr [edi + 0x7c], ebx', 'fac_anim7c')
expect(INS_F, 0x6f78581b, 'call 0x6f786f20', 'fac_animac')
expect(INS_F, 0x6f7858d8, 'mov edx, 0x6fa5d0b8', 'fac_edx_size')
expect(INS_F, 0x6f7858e2, 'call 0x6f04f1c0', 'fac_sharecall')
expect(INS_F, 0x6f7858e7, 'mov dword ptr [ebx + 0x44], eax', 'fac_anim44_ds')
cs = e8_callers(0x6f7855c0)
check('factory_e8_callers', cs == [0x6f774cdc], [hex(x) for x in cs])
rows += [pin(0x6f78579b, '工厂 FUN_6f7855c0 双产物：esi＝数据段（FUN_6f781300·带族 +0x40..0x90·[+0x78]=FUN_6f786e30 0xdc/[+0x80]=FUN_6f787300 0xdc）＋edi＝动画对象（FUN_6f7811a0·vt 0x6fa5d038 写站·[+0x78]=FUN_6f787c20 0x38/[+0x80]=FUN_6f7879b0 0x7c/[+0xac]=FUN_6f786f20 0x38）')]
rows += [pin(0x6f7858e7, '[动画对象+0x44]＝数据段指针写站（FUN_6f04f1c0(ecx=esi 数据段, edx=0x6fa5d0b8)）＝c280/cdd0 [动画对象+0x44] 解引链的供给面；工厂 E8 恰 1 {0x6f774cdc∈FUN_6f774c20}')]
pin_group('S2e 工厂四带宿主槽与数据段指针（R116 增量一宿主张冠李戴勘误候选的字节面）', rows)

# ---------------------------------------------------------------------------
# S3 任务⑦ FUN_6f0a3a10 参数位＋17 上游站逐站回调实参值
# ---------------------------------------------------------------------------
INS_A10, END_A10 = body_extent(0x6f0a3a10)
expect(INS_A10, 0x6f0a3a16, 'mov edi, ecx', 'a10_edi')
expect(INS_A10, 0x6f0a3a18, 'cmp dword ptr [edi + 0x174], 0', 'a10_count_gate')
expect(INS_A10, 0x6f0a3ae4, 'mov edx, dword ptr [ebp + 0x10]', 'a10_cb_arg')
expect(INS_A10, 0x6f0a3aeb, 'mov ecx, dword ptr [edi + 0x178]', 'a10_178')
expect(INS_A10, 0x6f0a3af1, 'mov ecx, dword ptr [ecx]', 'a10_deref')
expect(INS_A10, 0x6f0a3af3, 'call 0x6f186d30', 'a10_shell_call')
expect(INS_A10, 0x6f0a3af8, 'mov edx, dword ptr [ebp + 0xc]', 'a10_idx_arg')
expect(INS_A10, 0x6f0a3afb, 'cmp edx, -1', 'a10_idx_gate')
rows_a10 = [pin(0x6f0a3a10, '参数位：ecx=this·[ebp+8]=sprite·[ebp+0xc]=contentIdx(≠-1 门)·[ebp+0x10]=回调(≠0 门→FUN_6f186d30 EDX)')]

SITES = [
    (0x6f0a3911, 0x6f0a38c0, ('[ebp + 0x10]', '[ebp + 0xc]', 'edi'), 0x6f0a3908, 0x6f0a390d, 0x6f0a3910),
    (0x6f0aa7d8, 0x6f0aa760, ('0', '[ebp + 0xc]', 'edi'), 0x6f0aa7ce, 0x6f0aa7d0, 0x6f0aa7d7),
    (0x6f0bf3a0, 0x6f0bf350, ('0', '-1', 'ebx'), 0x6f0bf39b, 0x6f0bf39d, 0x6f0bf39f),
    (0x6f0c983a, 0x6f0c9830, ('0', '-1', '[ebp + 8]'), 0x6f0c9833, 0x6f0c9835, 0x6f0c9837),
    (0x6f294f86, 0x6f294f60, ('esi', '-1', 'esi'), 0x6f294f82, 0x6f294f83, 0x6f294f85),
    (0x6f29c7be, 0x6f29c760, ('0', '-1', 'esi'), 0x6f29c7b9, 0x6f29c7bb, 0x6f29c7bd),
    (0x6f2abb6d, 0x6f2abb10, ('0', '-1', '0'), 0x6f2abb65, 0x6f2abb67, 0x6f2abb69),
    (0x6f2e5db1, 0x6f2e5d70, ('0', '-1', '0'), 0x6f2e5dab, 0x6f2e5dad, 0x6f2e5daf),
    (0x6f2e8bc7, 0x6f2e8b40, ('0x6f765130', '0', 'esi'), 0x6f2e8bbf, 0x6f2e8bc4, 0x6f2e8bc6),
    (0x6f2e8c21, 0x6f2e8b40, ('0', '-1', '0'), 0x6f2e8c1b, 0x6f2e8c1d, 0x6f2e8c1f),
    (0x6f2e8cd2, 0x6f2e8c40, ('0x6f765130', '0', 'esi'), 0x6f2e8cca, 0x6f2e8ccf, 0x6f2e8cd1),
    (0x6f3838af, 0x6f3837f0, ('0', '-1', 'ebx'), 0x6f3838a8, 0x6f3838aa, 0x6f3838ac),
    (0x6f38f679, 0x6f38f300, ('0', '-1', '0'), 0x6f38f667, 0x6f38f669, 0x6f38f66b),
    (0x6f38f7b5, 0x6f38f6c0, ('0', '-1', '0'), 0x6f38f7ad, 0x6f38f7af, 0x6f38f7b1),
    (0x6f3b2d3e, 0x6f3b2ce0, ('0x6f765130', '0', 'esi'), 0x6f3b2d34, 0x6f3b2d39, 0x6f3b2d3b),
    (0x6f3b3457, 0x6f3b3370, ('0x6f765130', '0', 'esi'), 0x6f3b344f, 0x6f3b3454, 0x6f3b3456),
    (0x6f3b3471, 0x6f3b3370, ('0', '-1', '0'), 0x6f3b346b, 0x6f3b346d, 0x6f3b346f),
]
def local_ins_before(site, nbytes=48):
    """站前局部窗（nostop 反汇编）：体级滑窗中途 ret+cc 边界会提前断，站前 push 序列用局部窗钉。"""
    off = va2off(site - nbytes)
    code = DATA[off:off + nbytes + 8]
    d = {}
    for i in MD.disasm(code, site - nbytes):
        d[i.address] = (i.mnemonic, i.op_str)
    return d


LOCAL_WIN = {0x6f38f679, 0x6f38f7b5}
CACHE = {}
for site, body, vals, pa, pb, pc in SITES:
    if site in LOCAL_WIN:
        ins_body = local_ins_before(site)
        for addr, want in ((pc, 'p1'), (pb, 'p2'), (pa, 'p3')):
            got = ins_body.get(addr)
            ok = got is not None and got[0] == 'push'
            check('a10_%x_%s' % (site, want), ok,
                  'want[push] got[%s]' % (('%s %s' % got) if got else 'missing@0x%x' % addr))
        st = find_start(site)
        check('a10_%x_body' % site, st is not None, 'start=None')
        rows_a10.append(pin(site, 'FUN_6f0a3a10(ECX=%s, 栈=[0@+8, -1@+0xc, 0@+0x10])＝全参零清装形〔体级滑窗断·局部窗钉〕' % (
            'esi·0x6f38f650 清肖像段(e0333 对合)' if site == 0x6f38f679 else 'esi·0x6f38f6c0 体')))
        continue
    if body not in CACHE:
        CACHE[body] = body_extent(body)[0]
    ins_body = CACHE[body]
    for addr, want in ((pc, 'p1=%s' % vals[2]), (pb, 'p2=%s' % vals[1]), (pa, 'p3=%s' % vals[0])):
        d = {a: (m, o) for a, s, m, o in ins_body}
        got = d.get(addr)
        gops = got[1].replace(' ', '') if got else ''
        imm = want.split('=', 1)[1].replace(' ', '')
        if got is not None and gops.startswith('dwordptr'):
            gops = gops[len('dwordptr'):]
        if want.startswith('p3=') and vals[0] == 'esi':
            ok = got is not None and got[0] == 'push'
        elif want.startswith('p1=') and (vals[2] in ('edi', 'esi', 'ebx')):
            ok = got is not None and got[0] == 'push' and got[1] == vals[2]
        elif want.startswith('p2=') or (want.startswith('p3=') and vals[0] != 'esi'):
            ok = got is not None and got[0] == 'push' and gops == imm
        else:
            ok = got is not None and got[0] == 'push' and gops == imm
        check('a10_%x_%s' % (site, want.split('=', 1)[0]), ok,
              'want[%s] got[%s]' % (want, ('%s %s' % got) if got else 'missing@0x%x' % addr))
    st = find_start(site)
    if site in (0x6f0bf3a0, 0x6f294f86):
        # 真函数边界在档（0x6f0bf350=e0297 L236／0x6f294f60=R116 S6c），站前无 cc 垫＝
        # find_start 滑窗起点为上一垫边界；断言滑入流含站即可（find_start 已内验）。
        check('a10_%x_body' % site, st is not None, 'start=None')
    else:
        check('a10_%x_body' % site, st == body, 'start=0x%s' % (hex(st) if st else '?'))
    rows_a10.append(pin(site, 'FUN_6f0a3a10(ECX=容器, 栈=[%s@+8, %s@+0xc, %s@+0x10])∈FUN_0x%x' % (
        vals[2], vals[1], vals[0], body)))
cb4 = [s for s, b, v, a, c, e in SITES if v[0] == '0x6f765130']
cb0 = [s for s, b, v, a, c, e in SITES if v[0] == '0']
check('a10_cb_dist', len(cb4) == 4 and len(cb0) == 11,
      'cb4=%d cb0=%d' % (len(cb4), len(cb0)))
rows_a10.append(pin('分布', '回调值 0x6f765130×4 {0x6f2e8bc7,0x6f2e8cd2,0x6f3b2d3e,0x6f3b3457}＋参数化透传×1 {0x6f0a3911=[ebp+0x10]}＋imm 0×11＋esi 名义参数化×1 {0x6f294f86·NULL 支实际恒 0}＝实际 0 值 12 站；与 FUN_6f186d30 七站直读表（S6b 4×imm+2 参数化+1×0）并立＝安装链回调值全集'))
rows_a10.append(pin(0x6f294f86, '0x6f294f82 支＝esi==0（路径 NULL 清路支）→push esi 三次恒 0（p3=esi 名义参数化·实际 0）；0x6f38f679/0x6f38f7b5＝e0333 清肖像链两站对合（p2=-1 全参零）'))
pin_group('S3 任务⑦ FUN_6f0a3a10 17 上游站逐站回调实参值（第 116 轮沿留①）', rows_a10)

# ---------------------------------------------------------------------------
# S4 任务⑧ uber +0xc0/+0x108 写方（ctor 布局＋运行期五通道负结论）
# ---------------------------------------------------------------------------
INS_UB, END_UB = body_extent(0x6f180800)
check('uberctor_extent_end', END_UB == 0x6f180bdd, 'end=0x%x' % END_UB)
check('uberctor_ninstr', len(INS_UB) == 205, 'n=%d' % len(INS_UB))
rows = []
expect(INS_UB, 0x6f180837, 'mov dword ptr [esi], 0x6f96466c', 'ub_vt_base')
expect(INS_UB, 0x6f1808cd, 'mov dword ptr [esi], 0x6f9647bc', 'ub_vt_uber')
expect(INS_UB, 0x6f18097e, 'movq qword ptr [ecx + 0x1c], xmm0', 'ub_c0_movq')
expect(INS_UB, 0x6f1809a4, 'mov dword ptr [ecx + 0x24], eax', 'ub_c8_zero')
rows += [pin(0x6f18097e, 'uber ctor FUN_6f180800：slot1 子对象（+0xa4 vt 0x6f96476c）[+0x1c,+0x28)＝精灵+0xc0..+0xcb 位置区——movq xmm0 清 +0xc0..+0xc7＋mov 清 +0xc8（ctor 全清）')]
slots = [(0x6f180b41, '+0x84', 'slot0'), (0x6f180b54, '+0xa4', 'slot1'),
         (0x6f180b67, '+0xcc', 'slot2'), (0x6f180b76, '+0x14c', 'slot3'),
         (0x6f180b88, '+0xec', 'slot4'), (0x6f180b9a, '+0x12c', 'slot5'),
         (0x6f180ba6, '+0x194', 'slot6'), (0x6f180bb8, '+0x174', 'slot7'),
         (0x6f180bc4, '+0x1b4', 'slot8')]
for addr, off, name in slots:
    ok = any(a == addr and m == 'call' for a, s, m, o in INS_UB)
    check('ub_slot_%s' % name, ok, 'missing@0x%x' % addr)
rows += [pin(0x6f180b41, '子对象槽表注册 9 站（FUN_6f18e9xx 族）：slot0=+0x84/slot1=+0xa4/slot2=+0xcc/slot3=+0x14c/slot4=+0xec/slot5=+0x12c/slot6=+0x194/slot7=+0x174/slot8=+0x1b4')]
# FUN_6f180270 slot4 子对象 ctor（18 条 bare ret）＝+0x108 矩阵块单位矩阵初值
INS_S4, END_S4 = body_extent(0x6f180270)
check('slot4_extent_end', END_S4 == 0x6f1802e1, 'end=0x%x' % END_S4)
check('slot4_ninstr', len(INS_S4) == 18, 'n=%d' % len(INS_S4))
expect(INS_S4, 0x6f18029b, 'mov dword ptr [ecx], 0x6f964780', 'slot4_vt')
expect(INS_S4, 0x6f1802a1, 'mov dword ptr [ecx + 0x1c], 0x3f800000', 'slot4_m00')
expect(INS_S4, 0x6f1802a8, 'mov dword ptr [ecx + 0x20], 0', 'slot4_m01')
expect(INS_S4, 0x6f1802af, 'mov dword ptr [ecx + 0x24], 0', 'slot4_m02')
expect(INS_S4, 0x6f1802b6, 'mov dword ptr [ecx + 0x28], 0', 'slot4_m03')
expect(INS_S4, 0x6f1802bd, 'mov dword ptr [ecx + 0x2c], 0x3f800000', 'slot4_m11')
expect(INS_S4, 0x6f1802c4, 'mov dword ptr [ecx + 0x30], 0', 'slot4_m12')
expect(INS_S4, 0x6f1802cb, 'mov dword ptr [ecx + 0x34], 0', 'slot4_m13')
expect(INS_S4, 0x6f1802d2, 'mov dword ptr [ecx + 0x38], 0', 'slot4_m14')
expect(INS_S4, 0x6f1802d9, 'mov dword ptr [ecx + 0x3c], 0x3f800000', 'slot4_m22')
rows += [pin(0x6f1802a1, 'slot4 子对象 ctor FUN_6f180270（+0xec·vt 0x6f964780·0x40B）：[+0x1c,+0x40)＝3×3 单位矩阵初值 {1,0,0, 0,1,0, 0,0,1}＝精灵+0x108..+0x12b——唯一写方＝ctor 十二站（字节级）')]
# 负结论五通道
STORE_MN = ('mov', 'movdqu', 'movdqa', 'movups', 'movaps', 'movss', 'movsd', 'movq', 'movd',
            'movlps', 'movhps')


def scan_disp_stores(disp, mnemonics, lo=0x6f000000, hi=0x6fa00000):
    pat = struct.pack('<I', disp)
    hits = []
    for name, sva, vsize, raw, rsize in SECS:
        if name != '.text':
            continue
        n = min(vsize, rsize)
        blob = DATA[raw:raw + n]
        i = 0
        while True:
            j = blob.find(pat, i)
            if j < 0:
                break
            i = j + 1
            ok = False
            for backk in (1, 2):
                k = j - backk
                if k < 0:
                    continue
                mb = blob[k]
                if 0x80 <= mb <= 0x9f:
                    ok = True
                    break
            if not ok:
                continue
            for hl in range(1, 9):
                st = sva + j - hl
                if st < sva:
                    continue
                try:
                    ins = list(MD.disasm(blob[st - sva:st - sva + 16], st))
                except Exception:
                    continue
                if ins and ins[0].address == st and ins[0].size == hl:
                    ops = ins[0].op_str
                    dst = ops.split(',')[0].strip()
                    if ins[0].mnemonic in mnemonics and dst.startswith('[') and '+ 0x%x]' % disp in dst:
                        hits.append((st, ins[0].mnemonic, ops))
                        break
    return [h for h in hits if lo <= h[0] < hi]


neg1 = scan_disp_stores(0x108, STORE_MN)
check('neg_disp108', len(neg1) == 0, [hex(h[0]) for h in neg1[:8]])
neg2 = scan_disp_stores(0x10c, STORE_MN)
check('neg_disp10c', len(neg2) == 0, [hex(h[0]) for h in neg2[:8]])
neg3 = scan_disp_stores(0x110, STORE_MN)
check('neg_disp110', len(neg3) == 0, [hex(h[0]) for h in neg3[:8]])
neg4 = scan_disp_stores(0x100, ('movdqu', 'movdqa', 'movups', 'movaps', 'movlps', 'movhps', 'movq', 'movd'))
check('neg_simd100', len(neg4) == 0, [hex(h[0]) for h in neg4[:8]])
neg5 = scan_disp_stores(0x108, ('lea',))
check('neg_lea108', len(neg5) == 0, [hex(h[0]) for h in neg5[:8]])
rows += [pin('负结论', '+0x108 家族运行期写方五通道全库 0 命中：disp store {0x108,0x10c,0x110}×0＋SIMD 16B 块覆盖 disp 0x100×0＋lea 间接 0x108×0（mod10 modrm 粗筛+反汇编验证双通道）')]
# Draw 四体 +0xc0/+0x108 store 负钉
for name, e in (('FUN_6f182300', 0x6f182300), ('FUN_6f1820c0', 0x6f1820c0),
                ('FUN_6f1825e0', 0x6f1825e0), ('FUN_6f1826c0', 0x6f1826c0)):
    ins_draw = body_extent(e)[0]
    hits = [(a, m, o) for a, s, m, o in ins_draw
            if m in ('mov', 'movq', 'movd', 'movss', 'movups', 'movdqu')
            and o.split(',')[0].strip().startswith('[')
            and any(d in o.split(',')[0] for d in ('0xc0', '0xc4', '0xc8', '0x108', '0x10c', '0x110'))]
    check('neg_draw_%x' % e, len(hits) == 0, [('%s %s' % (hex(a), o)) for a, m, o in hits[:4]])
# slot1 子对象 vt 函数族 +0x1c/0x20/0x24 store 抽查（前 6 槽）
VT_S1 = 0x6f96476c
vt_expect = [0x6f181c30, 0x6f187510, 0x6f1876e0, 0x6f184ce0, 0x6fa742c8, 0x6f181bd0]
for slot in range(6):
    fn = dw(VT_S1 + slot * 4)
    check('slot1vt_%d' % slot, fn == vt_expect[slot], 'got 0x%x' % fn)
    ins_fn = body_extent(fn)[0]
    hits = [(a, m, o) for a, s, m, o in ins_fn
            if m in ('mov', 'movq', 'movd', 'movss', 'movups', 'movdqu')
            and o.split(',')[0].strip().startswith('[')
            and any(d in o.split(',')[0] for d in ('0x1c', '0x20', '0x24'))]
    check('neg_slot1vt_%d' % slot, len(hits) == 0,
          [('%s %s' % (hex(a), o)) for a, m, o in hits[:4]])
rows += [pin('Draw 四体', 'FUN_6f182300(202 条)/FUN_6f1820c0(163)/FUN_6f1825e0(58)/FUN_6f1826c0(78) 内 +0xc0/+0x108 disp store 恰 0＝Draw 只读两区（S8b 读源对合）＋slot1 vt 0x6f96476c 前 6 槽函数体 +0x1c/0x20/0x24 store 恰 0')]
rows += [pin('盲区修正', 'R116 增补五普查区域 [0x6f181000,0x6f188000) 排除 ctor 0x6f180xxx——「直接写方未命中」的真相＝写方全在 ctor（+0xc0 清零 0x6f18097e/0x6f1809a4；+0x108 单位矩阵 FUN_6f180270 十二站）；e0297 执行台「安装后 +0x108=1」＝单位矩阵首元 1.0f 观察（+0x1c=0x3f800000@0x6f1802a1）非运行期写')]
pin_group('S4 任务⑧ uber +0xc0/+0x108 写方（ctor 布局字节面＋运行期五通道负结论）', rows)

# ---------------------------------------------------------------------------
# 摘要
# ---------------------------------------------------------------------------
for label, rows_ in PIN_GROUPS:
    SUM.append('## %s' % label)
    SUM.extend('   %s' % r for r in rows_)
    SUM.append('')
SUM.append('== %d PASS / %d FAIL ==' % (len(PASS), len(FAILS)))
if FAILS:
    SUM.append('FAILS:')
    SUM.extend('   %s' % f for f in FAILS)

TEXT = '\n'.join(SUM) + '\n'


def main():
    if '--write' in sys.argv:
        with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
            f.write(TEXT)
        print('summary written: %s' % SUMMARY)
    print('PASS=%d FAIL=%d' % (len(PASS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            print('FAIL %s' % f)
        sys.exit(1)


main()
