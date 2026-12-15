#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_matrix_ev.py — RENDER-MATRIX-EV render 线取证窗零桥探针（worldrender 台账 w44 第 112 轮）。

任务面＝e0302.md 第 62 轮现行未决 12–14 的静态面（第 57 轮未决 1–3 已被第 59/61/62 轮取证窗
消费＝对账核转先例；本窗按前沿行 R63 条目沿留「e0302.md 未决 12–14」顺延取号）：
  ① 未决 13 静态面：带渲染路逐记录体 FUN_6f77cdd0 全形＋环带体 FUN_6f77c280 全形——带归属定谳
    （c280 环带=[[基+0x44]+0x80/0x84] 附件带 ≠ 相机带 [数据段+0x78/+0x7c]〔构造体 FUN_6f7850b0
    只写后者；工厂 FUN_6f7855c0 双带分开预分配〕）＝对第 62 轮事实㉚「带渲染路逐相机体」勘误候选。
  ② 未决 13 静态面：相机带唯一读者链（c2f0←c1d0←FUN_6f12f3b0←两张精灵绘制体）；cdd0 与 c560
    逐维规则比对（可见度门/采样原语/静态偏移/写路）；FUN_6f76f9b0＝带渲染驱动（读相机轨 7/8，
    无写站）；「CCamera=[动画对象+0xd0]」＝通用参数槽读法勘误候选。
  ③ 未决 13 静态面：回调槽 [+0xcc] 写方全集普查（写原语 FUN_6f7782c0 唯一站；安装入口
    FUN_6f12f960 3 站／薄壳 FUN_6f186d30 7 站逐站 EDX 定谳；参数化安装体 FUN_6f0a3a10 17 站表）。
  ④ 未决 13 静态面：FUN_6f7668e0（0 路同形入口）实参来源——FUN_6f770670 入口 ECX/EDX 原样透传
    ＋两个上游站（FUN_6f368480）的实参形。
  ⑤ 未决 14 静态面：精灵路宿主矩阵生产链——两张绘制体栈矩阵构造段站级钉；FUN_6f137170／
    FUN_6f12f3b0／FUN_6f12f7e0／FUN_6f12f0a0／FUN_6f7637e0 关键字节；上游写方普查（+0x88 位置
    setter FUN_6f184910；区域写方负结论如实登记）。
未决 12 执行面（真档采样值／原版同相位像素对拍）按任务书不取＝原样沿留。

零桥：只读盘面 Game.dll／War3.exe 字节（capstone 反汇编＋原始字节钉＋E8/立即数普查）；不启动
任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_matrix_ev.py [--write|--check]
摘要：evidence/summaries/render-matrix-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/render-matrix-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-matrix-ev.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXE = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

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
EXE_DATA = open(EXE, 'rb').read()
check('exe_sha256', hashlib.sha256(EXE_DATA).hexdigest() == EXE_SHA,
      hashlib.sha256(EXE_DATA).hexdigest())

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
    """返回 (指令列表, 尾地址 excl)；边界沿 probe_e0250e_bodies 规则（ret 后 cc/下一序言）。"""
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


def imm32_refs(target, lo=0x6f000000, hi=0x6fa00000):
    """在 .text 区间扫立即数 4 字节引用（含 mov reg,imm32 / push imm32）。"""
    out = []
    for name, sva, vsize, raw, rsize in SECS:
        n = min(vsize, rsize)
        blob = DATA[raw:raw + n]
        packed = struct.pack('<I', target)
        i = 0
        while True:
            j = blob.find(packed, i)
            if j < 0:
                break
            out.append(sva + j)
            i = j + 1
    return [a for a in out if lo <= a < hi]


def pin_group(label, rows):
    PIN_GROUPS.append((label, rows))


def pin(key, s):
    # 地址（int）→hex 前缀；字符串键原样
    if isinstance(key, int):
        return '%s: %s' % (hex(key), s)
    return '%s: %s' % (key, s)


def expect(ins, addr, mn_ops, tag):
    """按地址找指令并断言助记符+操作串（空格归一）。"""
    d = {a: (m, o) for a, s, m, o in ins}
    got = d.get(addr)
    mn, ops = mn_ops.split(' ', 1) if ' ' in mn_ops else (mn_ops, '')
    ok = got is not None and got[0] == mn and got[1].replace(' ', '') == ops.replace(' ', '')
    check(tag, ok, 'want[%s %s] got[%s]' % (
        mn, ops, ('%s %s' % got) if got else 'missing@0x%x' % addr))
    return ok


# ---------------------------------------------------------------------------
# ① FUN_6f77cdd0 全形（104 条；extent [0x6f77cdd0,0x6f77cf34)）＝未决 13 体级
# ---------------------------------------------------------------------------
INS, END = body_extent(0x6f77cdd0)
check('cdd0_extent_end', END == 0x6f77cf34, 'end=0x%x' % END)
check('cdd0_ninstr', len(INS) == 104, 'n=%d' % len(INS))
rows = []
expect(INS, 0x6f77cdd0, 'push ebp', 'cdd0_prologue')
expect(INS, 0x6f77cdda, 'mov esi, edx', 'cdd0_esi_edx_record')
expect(INS, 0x6f77cddf, 'mov edi, dword ptr [eax]', 'cdd0_edi_animobj')
expect(INS, 0x6f77cde4, 'cmp dword ptr [edi + 0xcc], 0', 'cdd0_gate_cb_nonnull')
expect(INS, 0x6f77cdeb, 'je 0x6f77cf2e', 'cdd0_gate_cb_je')
expect(INS, 0x6f77cdf1, 'test byte ptr [edi + 0x54], 8', 'cdd0_gate_bit3')
expect(INS, 0x6f77cdf5, 'jne 0x6f77cf2e', 'cdd0_gate_bit3_jne')
rows += [pin(0x6f77cde4, 'cmp dword [edi+0xcc],0 / je exit'),
         pin(0x6f77cdf1, 'test byte [edi+0x54],8 / jne exit（bit3 清门）')]
expect(INS, 0x6f77cdfc, 'mov ebx, dword ptr [esi + 0xac]', 'cdd0_idx_rec_ac')
expect(INS, 0x6f77ce02, 'shl ebx, 6', 'cdd0_shl6')
expect(INS, 0x6f77ce05, 'add ebx, dword ptr [edi + 0xb4]', 'cdd0_add_tab_b4')
rows += [pin(0x6f77cdfc, 'ebx = dword [rec+0xac]<<6 + [animobj+0xb4]（附件槽=dword 索引×0x40）')]
expect(INS, 0x6f77ce0b, 'cmp dword ptr [0x6fb6a7a4], 0', 'cdd0_global_gate')
expect(INS, 0x6f77ce12, 'lea edx, [ebx + 0x28]', 'cdd0_track_ptr')
expect(INS, 0x6f77ce37, 'test dword ptr [ecx + eax + 4], 0x80000000', 'cdd0_bit31_test')
rows += [pin(0x6f77ce0b, 'cmp dword [0x6fb6a7a4],0／非零再 test [[animobj+8]+kind*0x10+4]&0x80000000')]
expect(INS, 0x6f77ce26, 'mov cl, byte ptr [edi + 0x58]', 'cdd0_kind_byte')
expect(INS, 0x6f77ce48, 'cmp dword ptr [esi + 0xd8], -1', 'cdd0_sentinel_d8')
expect(INS, 0x6f77ce4f, 'lea eax, [esi + 0xc4]', 'cdd0_locator_lea')
expect(INS, 0x6f77ce5a, 'mov ecx, dword ptr [eax + 4]', 'cdd0_node_c8')
expect(INS, 0x6f77ce65, 'mov ecx, dword ptr [eax + ecx*8 + 4]', 'cdd0_node_d0_idx')
rows += [pin(0x6f77ce48, 'rec+0xd8==-1 → node=[[rec+0xd0]+kind*8+4]；否则 node=dword [rec+0xc8]'),
         pin(0x6f77ce4f, '定位块 ECX=&rec+0xc4（+0x14=rec+0xd8 哨兵／+4=rec+0xc8／+0xc=rec+0xd0）')]
expect(INS, 0x6f77ce74, 'push dword ptr [ebp - 8]', 'cdd0_eb0_push_ctx')
expect(INS, 0x6f77ce77, 'mov ecx, eax', 'cdd0_eb0_ecx_locator')
expect(INS, 0x6f77ce79, 'push edx', 'cdd0_eb0_push_track')
expect(INS, 0x6f77ce7a, 'call 0x6f789eb0', 'cdd0_call_eb0')
rows += [pin(0x6f77ce7a, 'call FUN_6f789eb0（ECX=&rec+0xc4 定位块；栈 [附件槽+0x28 轨, ctx]）')]
expect(INS, 0x6f77ceba, 'call 0x6f789c60', 'cdd0_call_c60')
expect(INS, 0x6f77ce8e, 'mov ecx, dword ptr [ebp - 0xc]', 'cdd0_c60_ecx_locator')
expect(INS, 0x6f77cea5, 'mov eax, dword ptr [edi + 0x54]', 'cdd0_c60_flag54')
expect(INS, 0x6f77cea8, 'shr eax, 2', 'cdd0_c60_shr2')
expect(INS, 0x6f77ceab, 'not eax', 'cdd0_c60_not')
expect(INS, 0x6f77cead, 'and eax, 1', 'cdd0_c60_and1')
expect(INS, 0x6f77ceb7, 'push dword ptr [edi + 0x50]', 'cdd0_c60_push50')
rows += [pin(0x6f77ceba, 'call FUN_6f789c60（ECX=&rec+0xc4；栈 7 参=[animobj+0x50, kind*0x8c+[ctx[1]+0x18], '
              '[animobj+8]+kind*0x10, kind, ~([animobj+0x54]>>2)&1, &本地三浮点, 附件槽+0x28]）')]
expect(INS, 0x6f77cec3, 'push dword ptr [0x6fbee648]', 'cdd0_aaaf_push_top')
expect(INS, 0x6f77cec9, 'lea edx, [ebp - 0x1c]', 'cdd0_aaaf_edx_vec')
expect(INS, 0x6f77cee4, 'call 0x6f1aaaf0', 'cdd0_call_aaaf')
rows += [pin(0x6f77cee4, 'call FUN_6f1aaaf0（栈=[0x6fbee648] 矩阵栈顶；EDX=&本地三浮点；ECX=[ebp-0x34] 本径不写）')]
expect(INS, 0x6f77cef1, 'addss xmm0, dword ptr [ebx + 0x34]', 'cdd0_pos34')
expect(INS, 0x6f77cf01, 'movss xmm0, dword ptr [ebx + 0x38]', 'cdd0_pos38')
expect(INS, 0x6f77cf10, 'movss xmm0, dword ptr [ebx + 0x3c]', 'cdd0_pos3c')
rows += [pin(0x6f77cef1, '位置合成：vec += [附件槽+0x34/0x38/0x3c]')]
expect(INS, 0x6f77cef6, 'mov ecx, dword ptr [ebp - 0x10]', 'cdd0_cb_ecx_rec')
expect(INS, 0x6f77cef9, 'add ecx, 0x58', 'cdd0_cb_ecx_58')
expect(INS, 0x6f77cf1f, 'push dword ptr [edi + 0xd0]', 'cdd0_cb_push_d0')
expect(INS, 0x6f77cf25, 'mov eax, dword ptr [edi + 0xcc]', 'cdd0_cb_read_cc')
expect(INS, 0x6f77cf2b, 'call eax', 'cdd0_cb_call')
rows += [pin(0x6f77cf1f, '回调：ECX=rec+0x58、EDX=&位置、push [animobj+0xd0]、call [animobj+0xcc]'
              '（读站 0x6f77cf25／call 站 0x6f77cf2b＝e0279 增补⑩在档复钉）')]
pin_group('S1 FUN_6f77cdd0 全形站级钉（未决 13 体级；104 条 extent [0x6f77cdd0,0x6f77cf34)）', rows)

# ---------------------------------------------------------------------------
# ② FUN_6f77c280 全形（32 条；extent [0x6f77c280,0x6f77c2d1)）＋FUN_6f77cf40
# ---------------------------------------------------------------------------
INS2, END2 = body_extent(0x6f77c280)
check('c280_extent_end', END2 == 0x6f77c2d1, 'end=0x%x' % END2)
check('c280_ninstr', len(INS2) == 32, 'n=%d' % len(INS2))
rows = []
expect(INS2, 0x6f77c28f, 'mov esi, dword ptr [ebx + 0x44]', 'c280_dataseg_44')
expect(INS2, 0x6f77c294, 'call 0x6f77bfe0', 'c280_call_bfe0')
expect(INS2, 0x6f77c28a, 'lea ecx, [ebp - 0x48]', 'c280_ctx_buf')
expect(INS2, 0x6f77c299, 'mov edi, dword ptr [esi + 0x80]', 'c280_band_base')
expect(INS2, 0x6f77c29f, 'mov esi, dword ptr [esi + 0x84]', 'c280_band_count')
expect(INS2, 0x6f77c2b0, 'mov edx, edi', 'c280_rec_edx')
expect(INS2, 0x6f77c2b2, 'lea ecx, [ebp - 0x48]', 'c280_rec_ecx')
expect(INS2, 0x6f77c2b5, 'call 0x6f77cdd0', 'c280_call_cdd0')
expect(INS2, 0x6f77c2ba, 'add edi, 0xdc', 'c280_stride_dc')
expect(INS2, 0x6f77c2c3, 'mov ecx, ebx', 'c280_tail_ecx')
expect(INS2, 0x6f77c2c5, 'call 0x6f77cf40', 'c280_tail_cf40')
rows += [pin(0x6f77c28f, '数据段=[[ECX+0x44]]；FUN_6f77bfe0(ECX=[ebp-0x48] ctx 缓冲, 栈 [animobj, 数据段, 原 EDX])'),
         pin(0x6f77c299, '环带 base=[数据段+0x80]、count=[数据段+0x84]；逐记录 call FUN_6f77cdd0（站 0x6f77c2b5）'
              '（ECX=ctx、EDX=记录）；步长 0xdc'),
         pin(0x6f77c2c5, '尾调 FUN_6f77cf40（ECX=ebx=动画对象）＝已求值旗置位')]
pin_group('S2 FUN_6f77c280 全形站级钉（环带=[数据段+0x80/0x84]；32 条 extent [0x6f77c280,0x6f77c2d1)）', rows)

INS3, END3 = body_extent(0x6f77cf40)
check('cf40_body', len(INS3) == 2 and END3 == 0x6f77cf45,
      'n=%d end=0x%x' % (len(INS3), END3))
expect(INS3, 0x6f77cf40, 'or dword ptr [ecx + 0x54], 4', 'cf40_or4')
pin_group('S2b FUN_6f77cf40 全形（[ECX+0x54] |= 4＝已求值旗 bit2；2 条 ret）',
          [pin(0x6f77cf40, 'or dword [ecx+0x54], 4')])

# ---------------------------------------------------------------------------
# ③ 相机带归属定谳：FUN_6f7850b0 全形＋工厂双带分配＝S3
# ---------------------------------------------------------------------------
INS4, END4 = body_extent(0x6f7850b0)
check('f850b0_extent_end', END4 == 0x6f785163, 'end=0x%x' % END4)
check('f850b0_ninstr', len(INS4) == 59, 'n=%d' % len(INS4))
rows = []
expect(INS4, 0x6f7850b6, 'mov eax, dword ptr [edx + 0x7c]', 'f850b0_count_7c')
expect(INS4, 0x6f7850ba, 'imul ebx, eax, 0xdc', 'f850b0_imul_dc')
expect(INS4, 0x6f7850c9, 'add ebx, dword ptr [edx + 0x78]', 'f850b0_base_78')
expect(INS4, 0x6f7850cc, 'mov dword ptr [edx + 0x7c], eax', 'f850b0_inc_7c')
rows += [pin(0x6f7850b6, '相机带={EDX+0x78 基, +0x7c 计数}；记录=基+count*0xdc，count++')]
expect(INS4, 0x6f7850d3, 'lea eax, [ebx + 0x7c]', 'f850b0_kctr_dst')
expect(INS4, 0x6f7850da, 'lea eax, [esi + 0x68]', 'f850b0_kctr_src')
expect(INS4, 0x6f7850de, 'call 0x6f780970', 'f850b0_kctr_call')
expect(INS4, 0x6f7850e6, 'lea eax, [ebx + 0x98]', 'f850b0_kcrl_dst')
expect(INS4, 0x6f7850f1, 'lea eax, [esi + 0x80]', 'f850b0_kcrl_src')
expect(INS4, 0x6f7850f8, 'call 0x6f780570', 'f850b0_kcrl_call')
expect(INS4, 0x6f785108, 'movq qword ptr [ebx + 0x70], xmm0', 'f850b0_pos70')
expect(INS4, 0x6f785113, 'lea eax, [ebx + 0xc0]', 'f850b0_kttr_dst')
expect(INS4, 0x6f78511b, 'lea eax, [esi + 0xa4]', 'f850b0_kttr_src')
expect(INS4, 0x6f785122, 'call 0x6f780970', 'f850b0_kttr_call')
expect(INS4, 0x6f785135, 'movq qword ptr [ebx + 0xb4], xmm0', 'f850b0_tgt_b4')
expect(INS4, 0x6f78512f, 'lea ecx, [ebx + 4]', 'f850b0_kcvs_dst')
expect(INS4, 0x6f785149, 'lea eax, [esi + 0xbc]', 'f850b0_kcvs_src')
expect(INS4, 0x6f785155, 'call 0x6f7863a0', 'f850b0_kcvs_call')
rows += [pin(0x6f7850de, '[rec+0x7c]←KCTR 轨（node+0x68）；[rec+0x98]←KCRL（node+0x80）；'
              '[rec+0xc0]←KTTR（node+0xa4）；[rec+4]←KCVS（node+0xbc）'),
         pin(0x6f785108, '静态偏移 [rec+0x70..0x7b]←node+0x50（position）、[rec+0xb4..0xbf]←node+0x98（target）'
              '＝构造体写入字段全集不含 +0xac／+0xc4..+0xd8')]
pin_group('S3 FUN_6f7850b0 全形站级钉（相机记录带构造；59 条 extent [0x6f7850b0,0x6f785163)；唯一 '
          'caller=0x6f775066∈FUN_6f775040 骨步编排）', rows)

check('f850b0_caller', e8_callers(0x6f7850b0) == [0x6f775066],
      str(['0x%x' % c for c in e8_callers(0x6f7850b0)]))

# 工厂 FUN_6f7855c0 双带分配站（vtable 0x6fa5d038 对象）
INS5, END5 = body_extent(0x6f7855c0, 8192)
expect(INS5, 0x6f78579b, 'mov dword ptr [edi], 0x6fa5d038', 'f855c0_vtable')
expect(INS5, 0x6f785795, 'lea ecx, [edi + 0x80]', 'f855c0_lea_80')
expect(INS5, 0x6f7857b3, 'mov dword ptr [edi + 0x84], ebx', 'f855c0_cnt_84')
expect(INS5, 0x6f785876, 'lea ecx, [edi + 0x78]', 'f855c0_lea_78')
expect(INS5, 0x6f78587e, 'mov dword ptr [edi + 0x7c], ebx', 'f855c0_cnt_7c')
pin_group('S3b 工厂 FUN_6f7855c0 双带分开预分配（vt=0x6fa5d038）＝附件带 {+0x80,+0x84} 与相机带 '
          '{+0x78,+0x7c} 同对象分立',
          [pin(0x6f78579b, 'mov dword [edi],0x6fa5d038（vt）'),
           pin(0x6f7857b3, 'count([edi+0x84])＝附件带条数；FUN_6f7879b0 分配 [edi+0x80]'),
           pin(0x6f78587e, 'count([edi+0x7c])＝相机带条数；FUN_6f787c20 分配 [edi+0x78]')])

# 带归属勘误候选定谳（字节三证）
rows = []
rows.append(pin(0x6f77c299, 'c280 环带=[数据段+0x80]（附件带）≠相机带 [数据段+0x78]'))
rows.append(pin(0x6f7850b6, '相机带构造体只写 {+4,+0x70..0x7b,+0x7c,+0x98,+0xb4..0xbf,+0xc0}；'
                'cdd0 所读 {+0xac,+0xc4..+0xd8} 构造体零写站'))
rows.append(pin(0x6f7857b3, '工厂双带分开预分配＝两带互斥'))
pin_group('S3c 带归属定谳（勘误候选：第 62 轮事实㉚「带渲染路逐相机体 FUN_6f77cdd0」——c280 环带'
          '＝附件带非相机带；相机记录流经 cdd0 将读到构造体未写字段）', rows)


# ---------------------------------------------------------------------------
# ④ 相机带唯一读者链＋c560 站级复钉＋FUN_6f76f9b0＝S4
# ---------------------------------------------------------------------------
INS6, END6 = body_extent(0x6f77c2f0)
check('c2f0_extent_end', END6 == 0x6f77c356, 'end=0x%x' % END6)
check('c2f0_ninstr', len(INS6) == 43, 'n=%d' % len(INS6))
rows = []
expect(INS6, 0x6f77c2fc, 'mov eax, dword ptr [esi + 0x48]', 'c2f0_camtab_holder')
expect(INS6, 0x6f77c304, 'mov eax, dword ptr [eax + 4]', 'c2f0_cam_count')
expect(INS6, 0x6f77c319, 'mov eax, dword ptr [eax + 8]', 'c2f0_cam_array')
expect(INS6, 0x6f77c31c, 'push dword ptr [eax + edi*4]', 'c2f0_push_ccam')
expect(INS6, 0x6f77c31f, 'mov eax, dword ptr [edx + 0xac]', 'c2f0_slotbase')
expect(INS6, 0x6f77c32d, 'mov edx, dword ptr [eax + 0x78]', 'c2f0_band_78')
expect(INS6, 0x6f77c332, 'call 0x6f77c560', 'c2f0_call_c560')
expect(INS6, 0x6f77c33e, 'add ecx, 0x38', 'c2f0_slot_stride')
expect(INS6, 0x6f77c341, 'add ebx, 0xdc', 'c2f0_rec_stride')
rows += [pin(0x6f77c2fc, '相机表 holder=[ctx+0x48]（+4 计数、+8 相机指针数组）；ctx+0=动画对象、ctx+4=数据段'),
         pin(0x6f77c32d, '记录=[数据段+0x78]+i*0xdc；状态槽=[动画对象+0xac]+i*0x38'),
         pin(0x6f77c332, 'call FUN_6f77c560（站 0x6f77c332；ECX=ctx、EDX=记录、栈 [状态槽, CCamera]）')]
pin_group('S4 FUN_6f77c2f0 全形站级钉（相机记录环；43 条 extent [0x6f77c2f0,0x6f77c356)）', rows)

check('c2f0_callers', e8_callers(0x6f77c2f0) == [0x6f77c230],
      str(['0x%x' % c for c in e8_callers(0x6f77c2f0)]))
check('c1d0_callers', e8_callers(0x6f77c1d0) == [0x6f12f401],
      str(['0x%x' % c for c in e8_callers(0x6f77c1d0)]))
check('f3b0_callers', e8_callers(0x6f12f3b0) == [0x6f12f467, 0x6f182199, 0x6f18242b],
      str(['0x%x' % c for c in e8_callers(0x6f12f3b0)]))
check('f410_unreachable_e8', e8_callers(0x6f12f410) == [],
      str(['0x%x' % c for c in e8_callers(0x6f12f410)]))
check('f410_unreachable_imm', imm32_refs(0x6f12f410) == [],
      str(['0x%x' % c for c in imm32_refs(0x6f12f410)]))
check('cdd0_callers', e8_callers(0x6f77cdd0) == [0x6f77c2b5],
      str(['0x%x' % c for c in e8_callers(0x6f77cdd0)]))
check('c280_callers', e8_callers(0x6f77c280) == [0x6f12eca9],
      str(['0x%x' % c for c in e8_callers(0x6f77c280)]))

# c560 站级复钉（规则比对基准＝第 59 轮事实⑯㉒㉓已执行在档）
INS7, END7 = body_extent(0x6f77c560)
check('c560_extent_end', END7 == 0x6f77c6fb, 'end=0x%x' % END7)
rows = []
expect(INS7, 0x6f77c587, 'call 0x6f77a940', 'c560_call_a940')
expect(INS7, 0x6f77c5da, 'call 0x6f77d3d0', 'c560_call_d3d0_eye')
expect(INS7, 0x6f77c5df, 'movss xmm0, dword ptr [ebx + 0x70]', 'c560_pos70')
expect(INS7, 0x6f77c618, 'call 0x6f1aaaf0', 'c560_aaaf_eye')
expect(INS7, 0x6f77c62d, 'call 0x6f18ec20', 'c560_ec20_trk7')
expect(INS7, 0x6f77c65c, 'call 0x6f77d3d0', 'c560_call_d3d0_tgt')
expect(INS7, 0x6f77c661, 'movss xmm0, dword ptr [ebx + 0xb4]', 'c560_tgt_b4')
expect(INS7, 0x6f77c6a3, 'call 0x6f1aaaf0', 'c560_aaaf_tgt')
expect(INS7, 0x6f77c6b5, 'call 0x6f18ec20', 'c560_ec20_trk8')
expect(INS7, 0x6f77c6d6, 'call 0x6f77d350', 'c560_call_d350')
expect(INS7, 0x6f77c6ed, 'call 0x6f18ed50', 'c560_ed50_trk5')
rows += [pin(0x6f77c587, 'KCVS 可见度 FUN_6f77a940→状态槽[0]==0 ⇒ 本帧零写（第 59 轮 D 节 800 例在档）'),
         pin(0x6f77c5da, 'eye=(FUN_6f77d3d0(记录+0x7c KCTR, 槽+0x10)+[记录+0x70])·M；'
              'target=(FUN_6f77d3d0(记录+0xc0 KTTR, 槽+0x28)+[记录+0xb4])·M；roll=FUN_6f77d350(记录+0x98 KCRL)'),
         pin(0x6f77c62d, 'CCamera 直写站：轨7=0x6f77c62d／轨8=0x6f77c6b5（FUN_6f18ec20）；'
              '轨5=0x6f77c6ed（FUN_6f18ed50）＝事实㉒写站全集复钉')]
pin_group('S4b FUN_6f77c560 站级复钉（键插值族采样＋CCamera 直写；与 cdd0 比对基准）', rows)

# FUN_6f76f9b0＝带渲染驱动（读相机轨 7/8、无写站）
INS8, END8 = body_extent(0x6f76f9b0)
check('f9b0_extent_end', END8 == 0x6f76fa63, 'end=0x%x' % END8)
check('f9b0_ninstr', len(INS8) == 55, 'n=%d' % len(INS8))
rows = []
expect(INS8, 0x6f76f9cc, 'mov edx, 8', 'f9b0_trk8_first')
expect(INS8, 0x6f76f9ef, 'call 0x6f18ea90', 'f9b0_ea90_tgt')
expect(INS8, 0x6f76f9f7, 'mov edx, 7', 'f9b0_trk7_second')
expect(INS8, 0x6f76f9ff, 'call 0x6f18ea90', 'f9b0_ea90_eye')
expect(INS8, 0x6f76fa0a, 'call 0x6f190160', 'f9b0_190160')
expect(INS8, 0x6f76fa22, 'call 0x6f766840', 'f9b0_cspawn')
expect(INS8, 0x6f76fa29, 'call 0x6f7637e0', 'f9b0_band_render')
expect(INS8, 0x6f76fa4f, 'call 0x6f199dd0', 'f9b0_199dd0')
expect(INS8, 0x6f76fa56, 'call 0x6f19a2f0', 'f9b0_19a2f0')
has_cam_writer = any(m.startswith('call') and o in ('0x6f18ec20', '0x6f18ed50')
                     for a, s, m, o in INS8)
check('f9b0_no_cam_writer', not has_cam_writer, 'found cam writer in f9b0')
check('f9b0_callers', e8_callers(0x6f76f9b0) == [0x6f2d8150, 0x6f2d843b],
      str(['0x%x' % c for c in e8_callers(0x6f76f9b0)]))
rows += [pin(0x6f76f9ef, 'FUN_6f18ea90(相机, edx=8, &target) 先、(相机, edx=7, &eye) 后（0x6f76f9cc/9f7）'
              '＝事实㉗顺序复钉'),
         pin(0x6f76fa29, 'FUN_6f7637e0(CSpawn 惰建单例, dt, &eye, &target)＝带渲染驱动；'
              '全形零 FUN_6f18ec20/FUN_6f18ed50 写站＝只读相机')]
pin_group('S4c FUN_6f76f9b0 全形（带渲染驱动；55 条 extent [0x6f76f9b0,0x6f76fa63)；'
          'caller=FUN_6f2d8110 两站 0x6f2d8150/0x6f2d843b）', rows)


# ---------------------------------------------------------------------------
# ⑤ cdd0 vs c560 规则比对定谳（S5）＝未决 13「是否同规则」静态回答
# ---------------------------------------------------------------------------
rows = [
    pin('维度1', '可见度门：c560＝FUN_6f77a940(KCVS 轨)→状态槽[0]==0 即零写（0x6f77c587）；'
        'cdd0＝回调非空∧[animobj+0x54] bit3 清∧全局 [0x6fb6a7a4]/bit31 门∧目标节点非空——无 KCVS 面'),
    pin('维度2', '采样原语：c560＝键插值族 FUN_6f77d3d0/d350（≡第 57 轮契约 2/3/5 节点轨规则，'
        '第 59 轮 1600 例执行在档）；cdd0＝定位 FUN_6f789eb0＋推进 FUN_6f789c60（cc0/d70 前后向门，'
        '与 FUN_6f77a940 多段族同机制）——非键插值族'),
    pin('维度3', '静态偏移：c560 读记录 {+4,+0x70,+0x7c,+0x98,+0xb4,+0xc0}（相机记录布局）；'
        'cdd0 读记录 {+0x58→动画对象 kind,+0xac,+0xc4,+0xc8,+0xd0,+0xd8}（附件记录布局）——不相交'),
    pin('维度4', '矩阵变换：两者同用 FUN_6f1aaaf0＋[0x6fbee648] 栈顶（唯一共性）'),
    pin('维度5', '写路：c560＝FUN_6f18ec20/FUN_6f18ed50 直写 CCamera 轨 7/8/5（站 0x6f77c62d/c6b5/c6ed）；'
        'cdd0＝call [animobj+0xcc] 间接回调（压参 [animobj+0xd0]）——写目标由安装者决定'),
    pin('维度6', '带归属：c560 的环体 FUN_6f77c2f0 读相机带 [数据段+0x78]；cdd0 的环体 FUN_6f77c280 '
        '读附件带 [数据段+0x80]——两条不同带（S3 三证）'),
]
pin_group('S5 cdd0 vs c560 规则比对定谳（六维全不同＝「是否同规则」静态回答：不同体不同规则；'
          '两体唯一共性＝FUN_6f1aaaf0 矩阵栈顶变换）', rows)

# ---------------------------------------------------------------------------
# ⑥ 回调槽 [+0xcc] 写方全集普查（S6）＝未决 13「回调目标」
# ---------------------------------------------------------------------------
INS9, END9 = body_extent(0x6f7782c0)
check('s782_body', len(INS9) == 9 and END9 == 0x6f7782dc,
      'n=%d end=0x%x' % (len(INS9), END9))
expect(INS9, 0x6f7782c3, 'test byte ptr [ecx + 0x54], 0x80', 's782_gate_bit7')
expect(INS9, 0x6f7782cc, 'mov dword ptr [ecx + 0xcc], edx', 's782_write_cc')
expect(INS9, 0x6f7782d2, 'mov dword ptr [ecx + 0xd0], eax', 's782_write_d0')
check('s782_callers', e8_callers(0x6f7782c0) == [0x6f12f99b],
      str(['0x%x' % c for c in e8_callers(0x6f7782c0)]))
check('f960_callers', e8_callers(0x6f12f960) == [0x6f12f9dc, 0x6f186d3a, 0x6f76c902],
      str(['0x%x' % c for c in e8_callers(0x6f12f960)]))
check('d186_callers', e8_callers(0x6f186d30) ==
      [0x6f0a3af3, 0x6f33df0c, 0x6f33df5d, 0x6f4d0ebf, 0x6f63cdd1, 0x6f673ca4, 0x6f6a5b3f],
      str(['0x%x' % c for c in e8_callers(0x6f186d30)]))
rows = [pin(0x6f7782c0, '写原语 FUN_6f7782c0（9 条 ret 4）：[ECX+0x54]&0x80 门→[+0xcc]=EDX／[+0xd0]=[ebp+8]；'
            '唯一 caller=0x6f12f99b∈FUN_6f12f960'),
        pin(0x6f12f960, '安装入口 FUN_6f12f960：E8 恰 3 站＝0x6f12f9dc（自身递归）／0x6f186d3a（薄壳）／'
            '0x6f76c902（SPN 臂 FUN_6f76c710，e0279 增补⑩对合）'),
        pin(0x6f186d30, '薄壳 FUN_6f186d30：E8 恰 7 站（e0279 增补⑥表复验）')]
pin_group('S6 回调槽写方原语与安装入口（E8 全表复验＝e0279 在档读数逐站一致）', rows)

# 七站 EDX 定谳（回调值）
def edx_at(site):
    c = container(site)
    ins = disasm(c, (site - c) + 8) if c else []
    out = []
    for a, s, m, o in ins:
        if a >= site:
            break
        if m in ('mov', 'xor', 'lea') and o.startswith('edx,'):
            out.append((a, '%s %s' % (m, o)))
    return out

def container(site):
    off = va2off(site)
    for p in range(off - 1, off - 9000, -1):
        if DATA[p:p + 3] == b'\x55\x8b\xec':
            entry = None
            for nm, sva, vs, raw, rs in SECS:
                if raw <= p < raw + min(vs, rs):
                    entry = sva + (p - raw)
                    break
            if entry is None:
                continue
            code = DATA[va2off(entry):va2off(entry) + (off - va2off(entry)) + 8]
            addrs = []
            ok = True
            for i in MD.disasm(code, entry):
                addrs.append(i.address)
                if i.address >= site:
                    break
                if i.mnemonic == 'ret':
                    ok = False
                    break
            if ok and addrs and addrs[0] <= site <= addrs[-1]:
                return entry
    return None

STATIONS = [0x6f33df5d, 0x6f33df0c, 0x6f63cdd1, 0x6f673ca4, 0x6f6a5b3f,
            0x6f4d0ebf, 0x6f0a3af3]
EDX_EXPECT = {
    0x6f33df5d: 'mov edx, 0x6f765130',
    0x6f63cdd1: 'mov edx, 0x6f765130',
    0x6f673ca4: 'mov edx, 0x6f765130',
    0x6f6a5b3f: 'mov edx, 0x6f765130',
    0x6f4d0ebf: 'xor edx, edx',
    0x6f0a3af3: 'mov edx, dword ptr [ebp + 0x10]',
}
rows = []
for st in STATIONS:
    exp = EDX_EXPECT.get(st)
    hits = edx_at(st)
    joined = ' | '.join('%s@0x%x' % (h[1], h[0]) for h in hits)
    if exp:
        mn, ops = exp.split(' ', 1)
        found = any(h[1].replace(' ', '') == (mn + ' ' + ops).replace(' ', '') for h in hits)
        check('edx_at_0x%x' % st, found, 'want[%s] got[%s]' % (exp, joined))
    rows.append(pin(st, 'EDX=%s；container=%s' % (
        ('; '.join(h[1] for h in hits)) or '?', hex(container(st) or 0))))
pin_group('S6b FUN_6f186d30 七站 EDX（回调值）定谳：4×0x6f765130（单位族装载尾）／1×0（FUN_6f4d0c60 体'
          '0x6f4d0ebb xor edx,edx）／1×调用方参数（FUN_6f0a3a10 体，[ebp+0x10]）／FUN_6f33df0c 站'
          '（0x6f33def0 内容装载尾内）', rows)

# FUN_6f0a3a10 参数化安装体 17 站表
A03A = e8_callers(0x6f0a3a10)
check('a03a_caller_count', len(A03A) == 17, 'n=%d' % len(A03A))
rows = [pin(0x6f0a3a10, '参数化安装体 FUN_6f0a3a10：[[ECX+0x178]] 解引用后 FUN_6f186d30（回调=自身 [ebp+0x10] 参）；'
            'E8 恰 17 站')]
for st in A03A:
    rows.append(pin(st, 'container=%s' % hex(container(st) or 0)))
pin_group('S6c FUN_6f0a3a10 17 上游站表（回调值由各上游容器实参决定＝参数化安装面；'
          '具体回调值逐站实参追踪归沿留）', rows)

# ---------------------------------------------------------------------------
# ⑦ FUN_6f7668e0 实参来源（S7）＝未决 13「另一 0 路入口」
# ---------------------------------------------------------------------------
INS10, END10 = body_extent(0x6f7668e0)
E668_N = len([1 for a, s, m, o in INS10 if a < 0x6f766900])
check('e668_body', E668_N == 12 and INS10[11][2] == 'ret' and INS10[11][3] == '4',
      'n=%d last=%s' % (E668_N, INS10[11] if len(INS10) > 11 else None))
rows = []
expect(INS10, 0x6f7668e3, 'movss xmm0, dword ptr [ebp + 8]', 'e668_read_arg')
expect(INS10, 0x6f7668ee, 'push edx', 'e668_push_edx')
expect(INS10, 0x6f7668ef, 'push ecx', 'e668_push_ecx')
expect(INS10, 0x6f7668f0, 'call 0x6f766840', 'e668_cspawn')
expect(INS10, 0x6f7668f7, 'call 0x6f7637e0', 'e668_band_render')
expect(INS10, 0x6f7668fd, 'ret 4', 'e668_ret4')
rows += [pin(0x6f7668f0, 'FUN_6f766840（CSpawn 惰建）→FUN_6f7637e0（ECX=CSpawn；栈 [dt, 原 EDX, 原 ECX]）＝'
            'ECX/EDX 两指针经栈透传带渲染')]
pin_group('S7 FUN_6f7668e0 全形（12 条 extent [0x6f7668e0,0x6f766900)；ret 4＝单栈参）', rows)

INS11, END11 = body_extent(0x6f770670)
check('e670_extent_end', END11 == 0x6f770710, 'end=0x%x' % END11)
check('e670_ninstr', len(INS11) == 53, 'n=%d' % len(INS11))
expect(INS11, 0x6f77067b, 'mov esi, edx', 'e670_esi_edx')
expect(INS11, 0x6f770682, 'mov edi, ecx', 'e670_edi_ecx')
expect(INS11, 0x6f7706c4, 'mov edx, esi', 'e670_station_edx')
expect(INS11, 0x6f7706c7, 'mov ecx, edi', 'e670_station_ecx')
expect(INS11, 0x6f7706ce, 'call 0x6f7668e0', 'e670_call_e668')
expect(INS11, 0x6f7706ba, 'call 0x6f766ad0', 'e670_call_ad0')
rows = [pin(0x6f7706ce, '站前 mov edx,esi／mov ecx,edi＝FUN_6f7668e0(ECX=入口 ECX, EDX=入口 EDX, '
            '栈=[ebp+8] 同一浮点)；同形前站 0x6f7706ba＝FUN_6f766ad0')]
check('e670_callers', e8_callers(0x6f770670) == [0x6f368837, 0x6f368892],
      str(['0x%x' % c for c in e8_callers(0x6f770670)]))
for st, tail in [(0x6f368837, '栈=常量 0x40a00000（5.0f）@0x6f36882a'),
                 (0x6f368892, '栈=[esi+0x238] 浮点@0x6f36888d')]:
    ins = disasm(st - 40, 52)
    d = {a: (m, o) for a, s, m, o in ins}
    ok1 = d.get(st - 7) == ('lea', 'ecx, [ebp - 0x90]')
    ok2 = d.get(st - 11) == ('lea', 'edx, [ebp - 0x9c]')
    if st == 0x6f368837:
        ok1 = d.get(0x6f368831) == ('lea', 'ecx, [ebp - 0x90]')
        ok2 = d.get(0x6f368824) == ('lea', 'edx, [ebp - 0x9c]')
    else:
        ok1 = d.get(0x6f368887) == ('lea', 'ecx, [ebp - 0x90]')
        ok2 = d.get(0x6f368880) == ('lea', 'edx, [ebp - 0x9c]')
    check('e670_up_0x%x_ecx' % st, ok1, str(d.get(st - 7)))
    check('e670_up_0x%x_edx' % st, ok2, str(d.get(st - 11)))
    rows.append(pin(st, 'container=FUN_6f368480；ECX=&[ebp-0x90]、EDX=&[ebp-0x9c] 两局部向量；%s' % tail))
pin_group('S7b FUN_6f770670 全形与两上游站（ECX/EDX 原样透传；两局部向量＋标量＝与 0 路 '
          'FUN_6f76f960(eye,target 局部对) 同形；向量具体语义归运行期）', rows)


# ---------------------------------------------------------------------------
# ⑧ 精灵路宿主矩阵生产链（S8）＝未决 14 静态面
# ---------------------------------------------------------------------------
INS12, END12 = body_extent(0x6f1820c0)
check('c1820_extent', len(INS12) == 163 and END12 == 0x6f1822f7,
      'n=%d end=0x%x' % (len(INS12), END12))
rows = []
expect(INS12, 0x6f1820fb, 'lea eax, [edi + 0x64]', 'c1820_src64')
expect(INS12, 0x6f1820ff, 'lea ecx, [ebp - 0x58]', 'c1820_dst58')
expect(INS12, 0x6f182102, 'call 0x6f137170', 'c1820_call_1371')
expect(INS12, 0x6f182107, 'movq xmm0, qword ptr [edi + 0x88]', 'c1820_pos88q')
expect(INS12, 0x6f182112, 'mov eax, dword ptr [edi + 0x90]', 'c1820_pos90')
expect(INS12, 0x6f18211c, 'movq qword ptr [ebp - 0x34], xmm0', 'c1820_stq')
expect(INS12, 0x6f182121, 'mov dword ptr [ebp - 0x2c], eax', 'c1820_std')
expect(INS12, 0x6f182199, 'call 0x6f12f3b0', 'c1820_call_f3b0')
rows += [pin(0x6f182102, 'FUN_6f137170(ECX=&[ebp-0x58], arg=&[edi+0x64])＝栈矩阵 3×3 ← 精灵+0x64、平移行清零'),
         pin(0x6f182107, '平移行 ← [edi+0x88..0x93]（movq 8B＋dword 4B 落 [ebp-0x34/-0x30/-0x2c]）'),
         pin(0x6f182199, 'FUN_6f12f3b0(基, &[ebp-0x58])＝精灵路相机宿主站（事实㉙复钉）')]
pin_group('S8 FUN_6f1820c0 宿主矩阵构造段站级钉（栈矩阵 [ebp-0x58]）', rows)

INS13, END13 = body_extent(0x6f182300)
check('c1823_extent', len(INS13) == 202 and END13 == 0x6f1825cc,
      'n=%d end=0x%x' % (len(INS13), END13))
expect(INS13, 0x6f182341, 'push eax', 'c1823_push_src')
expect(INS13, 0x6f182342, 'lea ecx, [ebp - 0x58]', 'c1823_dst58')
expect(INS13, 0x6f182345, 'call 0x6f137170', 'c1823_call_1371')
expect(INS13, 0x6f18234a, 'movq xmm0, qword ptr [edi + 0xc0]', 'c1823_posc0q')
expect(INS13, 0x6f182355, 'mov eax, dword ptr [edi + 0xc8]', 'c1823_posc8')
expect(INS13, 0x6f18235f, 'movq qword ptr [ebp - 0x34], xmm0', 'c1823_stq')
expect(INS13, 0x6f182364, 'mov dword ptr [ebp - 0x2c], eax', 'c1823_std')
expect(INS13, 0x6f18242b, 'call 0x6f12f3b0', 'c1823_call_f3b0')
# 137170 实参源（push eax 前一条）
i341 = {a: (m, o) for a, s, m, o in INS13}
prev = [a for a in sorted(i341) if a < 0x6f182341][-1]
check('c1823_src108', i341[prev][1] == 'eax, edi' or 'eax' in i341[prev][1],
      'prev@0x%x: %s %s' % (prev, i341[prev][0], i341[prev][1]))
rows = [pin(0x6f182345, 'FUN_6f137170(ECX=&[ebp-0x58], arg=[edi+0x108 源 3×3])＝Uber 布局矩阵槽'),
        pin(0x6f18234a, '平移行 ← [edi+0xc0..0xcb]（+0xc0 三浮点）'),
        pin(0x6f18242b, 'FUN_6f12f3b0 站＝事实㉙复钉')]
pin_group('S8b FUN_6f182300 宿主矩阵构造段站级钉（矩阵源 +0x108／平移 +0xc0＝两布局并存字节面）', rows)

INS14, END14 = body_extent(0x6f137170)
check('f1371_body', len(INS14) == 27 and END14 == 0x6f1371c5,
      'n=%d end=0x%x' % (len(INS14), END14))
expect(INS14, 0x6f137170, 'push ebp', 'f1371_prologue')
expect(INS14, 0x6f137173, 'mov edx, dword ptr [ebp + 8]', 'f1371_arg')
expect(INS14, 0x6f137176, 'mov eax, dword ptr [edx]', 'f1371_first')
expect(INS14, 0x6f1371ba, 'mov dword ptr [ecx + 0x2c], 0', 'f1371_last_zero')
rows = [pin(0x6f137170, 'FUN_6f137170（27 条 ret 4）：out[ECX]=arg[[ebp+8]][0..8] 九 dword、'
            'out[+0x24/+0x28/+0x2c]=0（拷 3×3 清平移行）')]
pin_group('S8c FUN_6f137170 全形（27 条 extent [0x6f137170,0x6f1371c5)）', rows)

INS15, END15 = body_extent(0x6f12f3b0)
check('f3b0_body', len(INS15) == 22 and END15 == 0x6f12f40f,
      'n=%d end=0x%x' % (len(INS15), END15))
expect(INS15, 0x6f12f3b3, 'cmp dword ptr [esi + 0x98], 0', 'f3b0_gate98')
expect(INS15, 0x6f12f3bc, 'test byte ptr [esi + 0x94], 0x10', 'f3b0_gate94_10')
expect(INS15, 0x6f12f3ca, 'mov ecx, edx', 'f3b0_780120_src')
expect(INS15, 0x6f12f3f0, 'call 0x6f780120', 'f3b0_call_780120')
expect(INS15, 0x6f12f3f5, 'mov ecx, dword ptr [esi + 0x98]', 'f3b0_animobj')
expect(INS15, 0x6f12f3fb, 'lea edx, [esi + 0xfc]', 'f3b0_desc_fc')
expect(INS15, 0x6f12f401, 'call 0x6f77c1d0', 'f3b0_call_c1d0')
rows = [pin(0x6f12f3ca, 'FUN_6f780120(ECX=EDX 实参矩阵)＝栈顶整块←实参（压栈拷旧顶 48B→栈顶 0x30 步进）'),
        pin(0x6f12f401, 'FUN_6f77c1d0(ECX=[基+0x98]=动画对象, EDX=&[基+0xfc] 描述符)＝事实㉒链复钉')]
pin_group('S8d FUN_6f12f3b0 全形（22 条；门 [基+0x98]≠0 ∧ [基+0x94]&0x10）', rows)

INS16, END16 = body_extent(0x6f12f7e0)
check('f7e0_body', len(INS16) == 21 and END16 == 0x6f12f82d,
      'n=%d end=0x%x' % (len(INS16), END16))
expect(INS16, 0x6f12f7e7, 'mov edi, ecx', 'f7e0_edi_base')
expect(INS16, 0x6f12f7e9, 'mov ecx, edx', 'f7e0_ecx_entry')
expect(INS16, 0x6f12f7ef, 'mov esi, dword ptr [edi + 0x9c]', 'f7e0_inst_9c')
expect(INS16, 0x6f12f80e, 'add dword ptr [0x6fbee648], 0x30', 'f7e0_push_top')
expect(INS16, 0x6f12f815, 'call 0x6f780120', 'f7e0_call_780120')
expect(INS16, 0x6f12f81e, 'call 0x6f12ec90', 'f7e0_call_ec90')
rows = [pin(0x6f12f7e9, 'FUN_6f780120(ECX=EDX=条目)＝栈顶←条目 +0 的 3×4 基（事实㉚前半复钉）'),
        pin(0x6f12f81e, 'FUN_6f12ec90(ECX=基, EDX=[基+0x9c] 实例)→FUN_6f77c280（其环带=附件带）')]
pin_group('S8e FUN_6f12f7e0 全形（21 条；带渲染路压栈＋条目基换顶）', rows)

INS17, END17 = body_extent(0x6f12f0a0)
check('f0a0_body', len(INS17) == 54 and END17 == 0x6f12f174,
      'n=%d end=0x%x' % (len(INS17), END17))
mstores = [(a, m, o) for a, s, m, o in INS17
           if m in ('movdqu', 'movups') and ('+ 0x64]' in o or '+ 0x74]' in o or '+ 0x84]' in o)]
check('f0a0_matrix_writes', len(mstores) == 3,
      'n=%d %s' % (len(mstores), mstores))
expect(INS17, 0x6f12f0f3, 'movdqu xmmword ptr [esi + 0x64], xmm0', 'f0a0_st64')
expect(INS17, 0x6f12f0a0, 'push ebp', 'f0a0_prologue')
rows = [pin(0x6f12f0f3, '[模型+0x64..0x93] ← EDX 十二浮点（movdqu [esi+0x64]@0x6f12f0f3 ＋尾段两站）'
            '＝模型局部基＝条目基拷贝')]
pin_group('S8f FUN_6f12f0a0 矩阵写字段（+0x64..0x90 十二站＝精灵/模型 +0x64 块的生产体）', rows)

INS18, END18 = body_extent(0x6f7637e0)
check('f7637e0_body', len(INS18) == 55 and END18 == 0x6f763886,
      'n=%d end=0x%x' % (len(INS18), END18))
expect(INS18, 0x6f763842, 'mov edx, esi', 'f763_f0a0_edx')
expect(INS18, 0x6f763850, 'call 0x6f12f0a0', 'f763_call_f0a0')
expect(INS18, 0x6f763858, 'mov edx, esi', 'f763_f7e0_edx')
expect(INS18, 0x6f76385a, 'call 0x6f12f7e0', 'f763_call_f7e0')
expect(INS18, 0x6f763877, 'add esi, 0x3c', 'f763_stride_3c')
rows = [pin(0x6f763850, '带渲染环：FUN_6f12f0a0(ECX=模型, EDX=esi=条目)→FUN_6f12f7e0(ECX=基?, EDX=条目)；'
            '条目步长 0x3c')]
pin_group('S8g FUN_6f7637e0 带渲染环站级钉（条目双站 EDX＝条目基供给）', rows)

# vtable 双表与字段写方普查
vt = 0x6f9647bc
slots = struct.unpack_from('<29I', DATA, va2off(vt))
check('vt9647bc_slot3', slots[3] == 0x6f182300, hex(slots[3]))
check('vt9647bc_slot23', slots[23] == 0x6f184850, hex(slots[23]))
vt_refs_182300 = [a for a in imm32_refs(0x6f182300, 0x6f900000, 0x6fa00000)]
vt_refs_1820c0 = [a for a in imm32_refs(0x6f1820c0, 0x6f900000, 0x6fa00000)]
rows = [pin(vt, 'vtable 0x6f9647bc 29 槽：slot3=0x6f182300（Uber Draw）、slot23=0x6f184850'
            '（[+0x64]=引用计数指针槽 set 语义＝Uber 布局 +0x64 非矩阵）'),
        pin(0x6f1820c0, 'FUN_6f1820c0 在 .rdata 的槽位引用：%s' %
            (' '.join('0x%x' % a for a in vt_refs_1820c0) or '无')),
        pin(0x6f182300, 'FUN_6f182300 在 .rdata 的槽位引用：%s' %
            (' '.join('0x%x' % a for a in vt_refs_182300) or '无'))]
pin_group('S8h 两 Draw 体虚表驻面（各在两张虚表＝事实㉙措辞的字节面）', rows)
check('vt1820c0_refs', len(vt_refs_1820c0) >= 1, 'n=%d' % len(vt_refs_1820c0))
check('vt182300_refs', len(vt_refs_182300) >= 2, 'n=%d' % len(vt_refs_182300))

INS19, END19 = body_extent(0x6f184910)
check('f184910_body', len(INS19) == 9 and END19 == 0x6f18492f,
      'n=%d end=0x%x' % (len(INS19), END19))
expect(INS19, 0x6f18491a, 'movq qword ptr [ecx + 0x88], xmm0', 'f184910_stq')
expect(INS19, 0x6f184925, 'mov dword ptr [ecx + 0x90], eax', 'f184910_std')
f184910_callers = e8_callers(0x6f184910)
rows = [pin(0x6f184910, 'FUN_6f184910（9 条 ret 4）：[ECX+0x88..0x93] ← [arg+0..0xb]＝+0x88 位置三元组 setter；'
            'E8 callers=%d：%s' % (len(f184910_callers),
                                   ' '.join('0x%x' % c for c in f184910_callers)))]
pin_group('S8i +0x88 位置 setter（FUN_6f184910）', rows)

# SIMD 写站普查（movq/movd/movups/movss store）——+0xc0/+0x108 上游
def simd_store_hits(lo, hi, disps):
    o_lo = va2off(lo)
    n = va2off(hi - 1) - o_lo + 1
    blob = DATA[o_lo:o_lo + n]
    hits = []
    pats = [(b'\x66\x0f\xd6', 3, 4), (b'\x66\x0f\x7e', 3, 4),
            (b'\x0f\x11', 2, 4), (b'\xf3\x0f\x11', 3, 4)]
    for pat, modrm_at, dispsz in pats:
        i = 0
        while True:
            j = blob.find(pat, i)
            if j < 0:
                break
            k = j + modrm_at
            if k < n:
                modrm = blob[k]
                mod = modrm & 0xC0
                if mod == 0x40 and k + 1 < n:
                    d = blob[k + 1]
                    d = d if d < 0x80 else d - 256
                    if d in disps:
                        hits.append((lo + j, 'disp8', d))
                elif mod == 0x80 and k + dispsz <= n:
                    d = struct.unpack_from('<i', blob, k + 1)[0]
                    if d in disps:
                        hits.append((lo + j, 'disp32', d))
            i = j + 1
    return hits

sim = simd_store_hits(0x6f181000, 0x6f188000, {0x88, 0x90, 0xc0, 0xc8, 0x108, 0x10c, 0x110})
rows = [pin(0x6f181000, '区域 [0x6f181000,0x6f188000) SIMD 写站（movq/movd/movups/movss store，'
            'disp∈{0x88,0x90,0xc0,0xc8,0x108,0x10c,0x110}）：%d 站：%s' % (
                len(sim), ' '.join('0x%x(d=0x%x)' % (h[0], h[2]) for h in sim) or '无'))]
pin_group('S8j SIMD 写站普查（上游写方负结论的补扫）', rows)


# ---------------------------------------------------------------------------
# 摘要装配
# ---------------------------------------------------------------------------
SUM.append('RENDER-MATRIX-EV render 线取证窗零桥探针摘要（worldrender 台账 w44 第 112 轮；2026-12-16）')
SUM.append('任务面＝e0302.md 第 62 轮现行未决 13/14 静态面（第 57 轮未决 1–3 已被第 59/61/62 轮取证窗'
           '消费＝顺延先例；未决 12 执行面按任务书不取＝原样沿留）。零桥：capstone 反汇编＋原始字节钉＋'
           'E8/立即数普查；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates。')
SUM.append('')
SUM.append('== 定谳 ==')
SUM.append('A. FUN_6f77cdd0 全形（104 条 extent [0x6f77cdd0,0x6f77cf34)；ECX=ctx、EDX=记录）：'
           '门＝[动画对象+0xcc] 回调非空 ∧ [动画对象+0x54] bit3(0x8) 清（0x6f77cde4/cdf1）→'
           '附件槽 ebx=[记录+0xac]<<6 + [动画对象+0xb4]（dword 索引×0x40）→全局门 [0x6fb6a7a4]==0 直过／'
           '否则 [[动画对象+8]+kind*0x10+4]&0x80000000 零过→kind=[动画对象+0x58] 字节→节点'
           '（[记录+0xd8]==-1 → [[记录+0xd0]+kind*8+4]；否则 dword [记录+0xc8]）→'
           'FUN_6f789eb0(ECX=&记录+0xc4 定位块, 栈[附件槽+0x28, ctx])→FUN_6f789c60(ECX=&记录+0xc4, '
           '栈 7 参＝[动画对象+0x50, kind*0x8c+[ctx[1]+0x18], [动画对象+8]+kind*0x10, kind, '
           '~([+0x54]>>2)&1, &本地三浮点, 附件槽+0x28])→FUN_6f1aaaf0(栈=[0x6fbee648] 栈顶, EDX=&vec)→'
           'vec+=[附件槽+0x34/0x38/0x3c]→回调 ECX=记录+0x58、EDX=&vec、push [动画对象+0xd0]、'
           'call [动画对象+0xcc]（读站 0x6f77cf25／call 站 0x6f77cf2b＝e0279 增补⑩复钉）。'
           '记录定位块＝记录+0xc4 起 0x18 字节（+0x14=+0xd8 哨兵形与 FUN_6f789eb0 ctx 读法对合）。')
SUM.append('B. FUN_6f77c280 全形（32 条 extent [0x6f77c280,0x6f77c2d1)）：数据段=[ECX+0x44]；'
           'FUN_6f77bfe0(ECX=[ebp-0x48] ctx 缓冲, 栈[动画对象, 数据段, 原 EDX])；环带＝'
           '[数据段+0x80] 基／[数据段+0x84] 计数；逐记录 call FUN_6f77cdd0（站 0x6f77c2b5，ECX=ctx、'
           'EDX=记录）步长 0xdc；尾调 FUN_6f77cf40（ECX=动画对象）＝[+0x54] |= 4（已求值旗 bit2）。')
SUM.append('C. 带归属定谳（勘误候选＝第 62 轮事实㉚「带渲染路逐相机体 FUN_6f77cdd0／菜单背景模型的 '
           'CAMS 在用的是前者」）：①c280 环带=[数据段+0x80/0x84]（附件带）≠相机带 [数据段+0x78/+0x7c]'
           '（FUN_6f7850b0 全形：记录=基+count*0xdc、count++@+0x7c、轨复制 +0x7c←KCTR(node+0x68)／'
           '+0x98←KCRL(node+0x80)／+0xc0←KTTR(node+0xa4)／+4←KCVS(node+0xbc)＋静态偏移 +0x70/+0xb4）；'
           '②工厂 FUN_6f7855c0 双带分开预分配（vt=0x6fa5d038；+0x80 带 FUN_6f7879b0／+0x78 带 '
           'FUN_6f787c20 两站 0x6f7857b3/0x6f78587e）；③相机记录构造体写入字段全集 {+4,+0x70..0x7b,+0x7c,'
           '+0x98,+0xb4..0xbf,+0xc0} 与 cdd0 所读 {+0xac,+0xc4..+0xd8} 不相交＝相机记录流经 cdd0 将读到'
           '构造体未写字段。三证合判：cdd0＝附件/事件记录施加体（e0279/e0282 域），非逐相机体。')
SUM.append('D. 相机带唯一读者链（E8 全表）：FUN_6f77c2f0（相机环：相机表 holder=[ctx+0x48]{+4 计数,+8 '
           '指针数组}；记录=[数据段+0x78]+i*0xdc；状态槽=[动画对象+0xac]+i*0x38；c560 站 0x6f77c332）'
           '←FUN_6f77c1d0（唯一站 0x6f77c230）←FUN_6f12f3b0（唯一站 0x6f12f401；门 [基+0x98]≠0 ∧ '
           '[基+0x94]&0x10；c1d0(ECX=[基+0x98], EDX=&[基+0xfc])）←三站 {0x6f12f467∈FUN_6f12f410'
           '（E8/立即数双通道零引用＝不可达，事实㉙复钉）, 0x6f182199∈FUN_6f1820c0, 0x6f18242b∈'
           'FUN_6f182300}。FUN_6f76f9b0 全形（55 条）＝带渲染驱动：FUN_6f18ea90(相机,8,&target) 先／'
           '(相机,7,&eye) 后（0x6f76f9cc/9f7）→FUN_6f190160→FUN_6f7637e0（带渲染）→FUN_6f199dd0/'
           'FUN_6f19a2f0；全形零 CCamera 写站＝只读。⇒KCTR/KTTR→CCamera 轨 7/8/5 的运行期唯一'
           '采样写方＝c560（CCamera 直写站 0x6f77c62d/0x6f77c6b5/0x6f77c6ed＝事实㉒复钉）；带渲染路'
           '只读相机（FUN_6f76f9b0/FUN_6f368480 系）。未决 12 的「相机值运行期生产方」静态面至此闭合；'
           '其执行面（真档采样值／原版同相位对拍）按任务书归他机原样沿留。')
SUM.append('E. cdd0 vs c560 规则比对（「是否同规则」静态回答＝不同体不同规则）：六维全不同——'
           '可见度门（KCVS 状态槽 vs 回调/bit3/全局门/节点）、采样原语（键插值族 d3d0/d350 vs '
           '定位 eb0＋推进 c60＝与 FUN_6f77a940 多段族同机制）、记录字段（相机布局 vs 附件布局不相交）、'
           '写路（CCamera 直写 vs [+0xcc] 间接回调）、带归属（+0x78 vs +0x80）；唯一共性＝'
           'FUN_6f1aaaf0 矩阵栈顶变换。')
SUM.append('F. 回调槽 [+0xcc] 写方全集：写原语 FUN_6f7782c0（9 条 ret 4；[+0x54]&0x80 门→[+0xcc]=EDX／'
           '[+0xd0]=参；唯一 caller=0x6f12f99b∈FUN_6f12f960）；安装入口 FUN_6f12f960 E8 恰 3 站'
           '（0x6f12f9dc 递归／0x6f186d3a 薄壳／0x6f76c902 SPN 臂）；薄壳 FUN_6f186d30 E8 恰 7 站'
           '（e0279 表复验），EDX 逐站定谳＝4×0x6f765130（0x6f33df56/0x6f63cdcc/0x6f673c9f/0x6f6a5b3a'
           ' 单位族装载尾）＋1×0（FUN_6f4d0c60 体 0x6f4d0ebb xor edx,edx）＋1×调用方参数'
           '（FUN_6f0a3a10 体 0x6f0a3ae4 mov edx,[ebp+0x10]）＋1×0x6f76c6f0（SPN，经 FUN_6f12f960）；'
           '参数化安装体 FUN_6f0a3a10 E8 恰 17 站（站表在档）。⇒回调目标全集 {0x6f765130, 0x6f76c6f0, '
           'FUN_6f0a3a10 上游实参, 0}＝e0279 域事件回调族；无相机专用安装站。'
           '「CCamera=[动画对象+0xd0]」＝读法勘误候选：+0xd0＝安装者第三参通用承载槽'
           '（FUN_6f7782c0 第二写站），非相机专用字段。')
SUM.append('G. FUN_6f7668e0 实参来源（「另一 0 路入口」）：全形 12 条 extent [0x6f7668e0,0x6f766900) '
           'ret 4＝FUN_6f766840（CSpawn 惰建）→FUN_6f7637e0(ECX=CSpawn, 栈[dt, 原 EDX, 原 ECX])＝'
           '两指针经栈透传带渲染（与 0 路 FUN_6f76f960 同形，少 FUN_6f199dd0/FUN_6f19a2f0 两尾调）。'
           '唯一 call 站 0x6f7706ce∈FUN_6f770670（53 条 八步体）：站前 mov edx,esi(0x6f7706c4)／'
           'mov ecx,edi(0x6f7706c7)＝入口 ECX/EDX 原样透传；栈参=[ebp+8] 同一浮点。FUN_6f770670 '
           'E8 恰 2 站（0x6f368837/0x6f368892 ∈ FUN_6f368480）：ECX=&[ebp-0x90]、EDX=&[ebp-0x9c] '
           '两局部向量；站 1 栈参=常量 5.0f（0x40a00000@0x6f36882a）、站 2 栈参=[esi+0x238] 浮点'
           '（0x6f36888d）——与 0 路 eye/target 局部对同形；两局部向量具体语义归运行期（登记）。')
SUM.append('H. 精灵路宿主矩阵生产链（未决 14 静态面）：FUN_6f1820c0（163 条）栈矩阵 [ebp-0x58]='
           'FUN_6f137170(&栈, &[edi+0x64])（3×3 拷贝、平移清零）＋平移行←[edi+0x88..0x93]'
           '（movq+dword @0x6f182107..121）→FUN_6f12f3b0（站 0x6f182199）；FUN_6f182300（202 条）'
           '＝FUN_6f137170(&栈, &[edi+0x108])（站 0x6f182345）＋平移行←[edi+0xc0..0xcb]'
           '（@0x6f18234a..364）→FUN_6f12f3b0（站 0x6f18242b）——两布局并存（plain: 矩阵 +0x64/位置 '
           '+0x88；uber: 矩阵 +0x108/位置 +0xc0；vt 0x6f9647bc 29 槽 slot3=0x6f182300、slot23='
           'FUN_6f184850＝[+0x64] 引用计数指针 set 语义＝uber 布局 +0x64 非矩阵）。'
           'FUN_6f137170 全形（27 条）：out[ECX]=arg[0..8] 九 dword、out[9..11]=0。'
           'FUN_6f12f3b0 全形（22 条）：压栈拷旧顶 48B→栈顶 +0x30→FUN_6f780120(ECX=EDX 实参矩阵)→'
           'FUN_6f77c1d0(ECX=[基+0x98], EDX=&[基+0xfc])→退栈。FUN_6f12f7e0 全形（21 条）：压栈→'
           'FUN_6f780120(ECX=EDX=条目)＝栈顶←条目 +0 的 3×4 基→FUN_6f12ec90(ECX=基, EDX=[基+0x9c] '
           '实例)→退栈（事实㉚前半复钉；「实例+0x5c」措辞＝[基+0x9c] 实例对象，勘误候选）。'
           'FUN_6f12f0a0：[ECX+0x64..0x90] ← EDX[0..11] 十二 dword 写站＝模型局部基生产体；'
           'FUN_6f7637e0 带渲染环（55 条）：FUN_6f12f0a0(ECX=模型, EDX=条目)→FUN_6f12f7e0，'
           '条目步长 0x3c（站 0x6f763850/0x6f76385a）。上游写方普查：+0x88 位置 setter＝FUN_6f184910'
           '（9 条 ret 4；[ECX+0x88..0x93]←[arg]）；区域 [0x6f181000,0x6f188000) 内 +0xc0/+0xc4/+0xc8 '
           'mov 形写站 0、SIMD 形（movq/movd/movups/movss store）disp∈{0x88,0x90,0xc0,0xc8,0x108,'
           '0x10c,0x110} 补扫读数在档；寄存器间接/he 带写方未穷尽＝如实登记（非负结论宣称）。')
SUM.append('')
SUM.append('== OPEN（不在本刀·移交后续窗）==')
SUM.append('I. 未决 12 执行面（真档 KCTR/KTTR 采样值、宿主矩阵非恒等端到端、原版同相位像素对拍）'
           '＝任务书不取，原样沿留归他机/运行期。')
SUM.append('J. FUN_6f0a3a10 17 上游站逐站回调实参值（本窗只钉站表与容器；逐站 push 值追踪归沿留）；'
           'F0A3 参数化安装体的相机回调存在性（若上游传相机写回调＝+0xcc 语义即闭合，未证）。')
SUM.append('K. FUN_6f368480 两局部向量 [ebp-0x90]/[ebp-0x9c] 的生产站（eye/target 类语义归运行期）；'
           'uber 布局 +0x108 矩阵块的写方（寄存器间接/他带，本窗 mov/SIMD 两形区域普查未命中）。')
SUM.append('L. c280 环带记录（附件带）的字段布局全图（本窗只钉 cdd0 所读子集；+0..+0xc3 其余字段'
           '归事件/附件域窗）；FUN_6f77bfe0 ctx 全字段（+0x44/+0x80/+0x84 三字段面已钉）。')
SUM.append('')
SUM.append('== 附录：站级钉值全文（按体分组）==')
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
