#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_anima_matrix_ev.py — ANIMA-MATRIX-EV 带渲染路 FUN_6f77c280/FUN_6f77cdd0 链记录带身份
与回调语义裁定（e0302 未决 13 非采样面）零桥探针。

面（render 台账 w44 第 112 轮；任务书面 e0302 第 57 轮未决 1–3 已被第 59 轮增补整体消费＝转对账
核转；顺延取 e0302 未决 13 非采样残面；查库先行＝E-0279 增补⑥/EV3 执行级在库命中即引，空洞补钉）：
  ① FUN_6f77c280 体级＝事件带迭代器（非相机环）：FUN_6f77bfe0 三栈参 ctx 构造
     （ctx+0=动画对象/+4=数据段/+0x44=实例）→迭代 [数据段+0x80] 基址×[数据段+0x84] 计数、
     0xdc 步、逐记录 call FUN_6f77cdd0(ctx, 记录)→尾调 FUN_6f77cf40＝`or [动画对象+0x54],4`。
  ② FUN_6f77cdd0 体级＝事件施加体（非相机求值体）：门序（回调 [内容体+0xcc] 非空→bit3 清→
     [0x6fb6a7a4] 门控节点旗 bit31→目标节点非空→FUN_6f789eb0/FUN_6f789c60）→骨矩阵
     [内容体+0xb4]+[记录+0xac]×0x40→世界变换（FUN_6f1aaaf0·栈顶 [0x6fbee648]）→分派
     `call [内容体+0xcc]`（ECX=记录+0x58 内联事件名、EDX=&3 浮点位置、压参 [内容体+0xd0]）。
     与 E-0279 EV3 执行级读数逐站对合；全体零轨采样调用（目标集恰 3 体＋1 间接）。
  ③ FUN_6f77c2f0 相机环对照体：相机表 [[[ctx+0x48]+8]+i×4]＋相机记录带 [ctx[1]+0x78]+i×0xdc
     ＋状态槽 [动画对象+0xac]+i×0x38→FUN_6f77c560——与 ① 的事件带 [数据段+0x80/0x84] 分立。
  ④ FUN_6f7668e0＝带渲染入口薄包装（(ECX=&eye, EDX=&target, 栈=尺度)→FUN_6f766840 CSpawn
     懒建→FUN_6f7637e0 残留三实参＝第 62 轮事实㉘ 0 路同形第三入口）；唯一调用站 0x6f7706ce
     ∈FUN_6f770670（宿主自身 (ECX,EDX,dt) 直通）；FUN_6f770670 E8 callers 恰 2 同容器
     FUN_6f368480（eye←FUN_6f343150 站 0x6f368785、target←FUN_6f3431c0 站 0x6f368797）。
  ⑤ 调用站唯一性全谱（E8）：c280←{0x6f12eca9}／cdd0←{0x6f77c2b5}／c2f0←{0x6f77c230}／
     cf40←{0x6f77c2c5}／668e0←{0x6f7706ce}。

裁定（登记面见 docs/evidence/e0302.md 增补）：第 62 轮事实㉚「cdd0＝逐相机体、CAMOS 在用带渲染路」
读法与音频线 E-0279 执行级读法矛盾，字节级裁定＝cdd0 为事件施加体、相机带与事件带分立。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉）；不启动任何进程、不 attach、
零运行期探针、零视觉判读、零 crates 触碰。

运行：python -I evidence/parsers/probe_anima_matrix_ev.py [--write|--check]
摘要：evidence/summaries/anima-matrix-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/anima-matrix-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'anima-matrix-ev.txt')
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


def va2off(va):
    for _name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def rd(va, n):
    o = va2off(va)
    return DATA[o:o + n]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm_body(entry):
    """Disassemble from entry until ret followed by padding/prologue."""
    off = va2off(entry)
    code = DATA[off:off + 0x2000]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic in ('ret', 'retf'):
            k = i.address - entry + i.size
            nxt = code[k:k + 3]
            if nxt[:1] in (b'\xcc', b'\x90') or nxt[:3] == b'\x55\x8b\xec' or nxt[:2] == b'\x8b\xff':
                break
    return ins


def call_target(site):
    rel = struct.unpack_from('<i', rd(site + 1, 4), 0)[0]
    return site + 5 + rel


def e8_callers(target):
    """All E8 rel32 call sites in .text targeting `target`."""
    _tname, tva, tvs, traw, trs = [s for s in SECS if s[0] == '.text'][0]
    code = DATA[traw:traw + trs]
    hits = []
    for i in range(len(code) - 5):
        if code[i] == 0xE8:
            rel = struct.unpack_from('<i', code, i + 1)[0]
            if tva + i + 5 + rel == target:
                hits.append(tva + i)
    return hits


def pin(name, va, expected_hex):
    got = rd(va, len(expected_hex) // 2).hex()
    check(name, got == expected_hex, 'got %s want %s' % (got, expected_hex))


# ---------------------------------------------------------------------------
# ① FUN_6f77c280 事件带迭代器（extent [0x6f77c280,0x6f77c2d1) 32 条）
# ---------------------------------------------------------------------------
C280 = disasm_body(0x6f77c280)
check('c280_extent', C280[0][0] == 0x6f77c280 and C280[-1][0] + C280[-1][1] == 0x6f77c2d1,
      '[0x%x,0x%x) n=%d' % (C280[0][0], C280[-1][0] + C280[-1][1], len(C280)))
check('c280_count', len(C280) == 32, 'n=%d' % len(C280))
check('c280_this', [h for a, s, m, o, h in C280 if a == 0x6f77c288] == ['8bd9'],
      str([h for a, s, m, o, h in C280 if a == 0x6f77c288]))             # mov ebx,ecx @0x6f77c288
pin('c280_dataseg', 0x6f77c28f, '8b7344')                                # mov esi,[ebx+0x44]
pin('c280_lea_ctx', 0x6f77c28a, '8d4db8')                                # lea ecx,[ebp-0x48]
pin('c280_push_edx', 0x6f77c28e, '52')                                   # push edx（实例→bfe0 arg3）
pin('c280_push_esi', 0x6f77c292, '56')                                   # push esi（数据段→arg2）
pin('c280_push_ebx', 0x6f77c293, '53')                                   # push ebx（动画对象→arg1）
check('c280_call_bfe0', call_target(0x6f77c294) == 0x6f77bfe0 and rd(0x6f77c294, 1) == b'\xe8',
      '0x%x' % call_target(0x6f77c294))
pin('c280_band_base', 0x6f77c299, '8bbe80000000')                        # mov edi,[esi+0x80]
pin('c280_band_cnt', 0x6f77c29f, '8bb684000000')                         # mov esi,[esi+0x84]
pin('c280_loop_edx', 0x6f77c2b0, '8bd7')                                 # mov edx,edi（当前记录）
pin('c280_loop_ctx', 0x6f77c2b2, '8d4db8')                               # lea ecx,[ebp-0x48]
check('c280_call_cdd0', call_target(0x6f77c2b5) == 0x6f77cdd0 and rd(0x6f77c2b5, 1) == b'\xe8',
      '0x%x' % call_target(0x6f77c2b5))
pin('c280_stride', 0x6f77c2ba, '81c7dc000000')                           # add edi,0xdc
check('c280_call_cf40', call_target(0x6f77c2c5) == 0x6f77cf40 and rd(0x6f77c2c5, 1) == b'\xe8',
      '0x%x' % call_target(0x6f77c2c5))
c280_calls = sorted({call_target(a) for a, sz, m, o, h in C280 if m == 'call' and o.startswith('0x')})
check('c280_call_set', c280_calls == [0x6f77bfe0, 0x6f77cdd0, 0x6f77cf40], str([hex(x) for x in c280_calls]))

# FUN_6f77bfe0 ctx ctor（三栈参 ret 0xc）
BFE0 = disasm_body(0x6f77bfe0)
check('bfe0_ret0c', rd(0x6f77c060, 3).hex() == 'c20c00', rd(0x6f77c060, 3).hex())
pin('bfe0_ctx0', 0x6f77c010, '8901')                                     # [ctx+0]=[ebp+8] 动画对象
pin('bfe0_ctx4', 0x6f77c02a, '894104')                                   # [ctx+4]=[ebp+0xc] 数据段
pin('bfe0_ctx44', 0x6f77c045, '894144')                                  # [ctx+0x44]=[ebp+0x10] 实例
_z = [(a, h) for a, s, m, o, h in BFE0 if h.startswith('c741')]
check('bfe0_zero_band', [int(h[4:6], 16) for a, h in _z] ==
      [0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40],
      str([int(h[4:6], 16) for a, h in _z]))

# FUN_6f77cf40 尾置位体（5B：or [ecx+0x54],4; ret）
check('cf40_body', rd(0x6f77cf40, 5).hex() == '83495404c3', rd(0x6f77cf40, 5).hex())

# ---------------------------------------------------------------------------
# ② FUN_6f77cdd0 事件施加体（extent [0x6f77cdd0,0x6f77cf34) 104 条）
# ---------------------------------------------------------------------------
CDD0 = disasm_body(0x6f77cdd0)
check('cdd0_extent', CDD0[0][0] == 0x6f77cdd0 and CDD0[-1][0] + CDD0[-1][1] == 0x6f77cf34,
      '[0x%x,0x%x) n=%d' % (CDD0[0][0], CDD0[-1][0] + CDD0[-1][1], len(CDD0)))
check('cdd0_count', len(CDD0) == 104, 'n=%d' % len(CDD0))
pin('cdd0_this', 0x6f77cdd6, '8bc1')                                     # mov eax,ecx（ctx）
pin('cdd0_rec', 0x6f77cdda, '8bf2')                                      # mov esi,edx（记录）
pin('cdd0_save_ctx', 0x6f77cddc, '8945f8')                               # [ebp-8]=ctx
pin('cdd0_animobj', 0x6f77cddf, '8b38')                                  # edi=[ctx]=ctx[0] 动画对象
pin('cdd0_save_rec', 0x6f77cde1, '8975f0')                               # [ebp-0x10]=记录
# 门1 回调非空
pin('cdd0_gate1_cmp', 0x6f77cde4, '83bfcc00000000')                      # cmp [edi+0xcc],0
pin('cdd0_gate1_je', 0x6f77cdeb, '0f843d010000')                         # je 0x6f77cf2e
# 门2 内容体 bit3
pin('cdd0_gate2_test', 0x6f77cdf1, 'f6475408')                           # test byte [edi+0x54],8
pin('cdd0_gate2_jne', 0x6f77cdf5, '0f8533010000')                        # jne 0x6f77cf2e
# 骨矩阵基
pin('cdd0_bone_idx', 0x6f77cdfc, '8b9eac000000')                         # mov ebx,[esi+0xac]
pin('cdd0_bone_shl', 0x6f77ce02, 'c1e306')                               # shl ebx,6（×0x40）
pin('cdd0_bone_base', 0x6f77ce05, '039fb4000000')                        # add ebx,[edi+0xb4]
pin('cdd0_bone_tr', 0x6f77ce12, '8d5328')                                # lea edx,[ebx+0x28]
# 门3 全局门控节点旗 bit31
pin('cdd0_gate3_glob', 0x6f77ce0b, '833da4a7b66f00')                     # cmp [0x6fb6a7a4],0
pin('cdd0_byte58', 0x6f77ce26, '8a4f58')                                 # mov cl,[edi+0x58]
pin('cdd0_gate3_bit', 0x6f77ce37, 'f744010400000080')                    # test [ecx+eax+4],0x80000000
# 目标节点解析
pin('cdd0_cache_cmp', 0x6f77ce48, '83bed8000000ff')                      # cmp [esi+0xd8],-1
pin('cdd0_slot_lea', 0x6f77ce4f, '8d86c4000000')                         # lea eax,[esi+0xc4]
pin('cdd0_node_direct', 0x6f77ce5a, '8b4804')                            # mov ecx,[eax+4]（=rec+0xc8）
pin('cdd0_node_table', 0x6f77ce5f, '8b400c')                             # mov eax,[eax+0xc]（=rec+0xd0）
pin('cdd0_node_idx', 0x6f77ce65, '8b4cc804')                             # mov ecx,[eax+ecx*8+4]
pin('cdd0_gate4', 0x6f77ce6c, '85c9')                                    # test ecx,ecx
# FUN_6f789eb0 定位槽解析（this=rec+0xc4 槽结构, stack=(edx=&骨矩阵平移, ctx)）
pin('cdd0_eb0_arg2', 0x6f77ce74, 'ff75f8')                               # push [ebp-8]（ctx）
pin('cdd0_eb0_this', 0x6f77ce77, '8bc8')                                 # mov ecx,eax（&rec+0xc4）
pin('cdd0_eb0_arg1', 0x6f77ce79, '52')                                   # push edx（&骨矩阵平移）
check('cdd0_call_eb0', call_target(0x6f77ce7a) == 0x6f789eb0 and rd(0x6f77ce7a, 1) == b'\xe8',
      '0x%x' % call_target(0x6f77ce7a))
# 可见性/位置过滤（bit2 取反旗＝[edi+0x54]>>2 not and 1）
pin('cdd0_flag54', 0x6f77cea5, '8b4754')                                 # mov eax,[edi+0x54]
pin('cdd0_flag shr', 0x6f77cea8, 'c1e802')                               # shr eax,2
pin('cdd0_flag_not', 0x6f77ceab, 'f7d0')                                 # not eax
pin('cdd0_flag_and', 0x6f77cead, '83e001')                               # and eax,1
check('cdd0_call_9c60', call_target(0x6f77ceba) == 0x6f789c60 and rd(0x6f77ceba, 1) == b'\xe8',
      '0x%x' % call_target(0x6f77ceba))
pin('cdd0_gate5', 0x6f77cebf, '85c0')                                    # test eax,eax
# 世界变换（栈顶 [0x6fbee648]）
pin('cdd0_mtop', 0x6f77cec3, 'ff3548e6be6f')                             # push [0x6fbee648]
pin('cdd0_out_lea', 0x6f77cec9, '8d55e4')                                # lea edx,[ebp-0x1c]
pin('cdd0_buf_lea', 0x6f77ced3, '8d4dcc')                                # lea ecx,[ebp-0x34]
check('cdd0_call_aaaf0', call_target(0x6f77cee4) == 0x6f1aaaf0 and rd(0x6f77cee4, 1) == b'\xe8',
      '0x%x' % call_target(0x6f77cee4))
pin('cdd0_addx', 0x6f77cef1, 'f30f584334')                               # addss xmm0,[ebx+0x34]
pin('cdd0_name', 0x6f77cef6, '8b4df0')                                   # mov ecx,[ebp-0x10]（记录）
pin('cdd0_name_add', 0x6f77cef9, '83c158')                               # add ecx,0x58（事件名）
pin('cdd0_addy_ld', 0x6f77cf01, 'f30f104338')                            # movss xmm0,[ebx+0x38]
pin('cdd0_addz_ld', 0x6f77cf10, 'f30f10433c')                            # movss xmm0,[ebx+0x3c]
pin('cdd0_push_d0', 0x6f77cf1f, 'ffb7d0000000')                          # push [edi+0xd0]
pin('cdd0_ld_cc', 0x6f77cf25, '8b87cc000000')                            # mov eax,[edi+0xcc]
pin('cdd0_call_ind', 0x6f77cf2b, 'ffd0')                                 # call eax（分派）
cdd0_calls = sorted({call_target(a) for a, sz, m, o, h in CDD0 if m == 'call' and o.startswith('0x')})
cdd0_indirect = [1 for a, sz, m, o, h in CDD0 if m == 'call' and not o.startswith('0x')]
check('cdd0_call_set', cdd0_calls == [0x6f1aaaf0, 0x6f789c60, 0x6f789eb0],
      str([hex(x) for x in cdd0_calls]))
check('cdd0_indirect_n', len(cdd0_indirect) == 1, 'n=%d' % len(cdd0_indirect))
# 零轨采样调用（无 FUN_6f77a940/6f77d3d0/6f77d350/6f77d460 站）
for _t, _nm in ((0x6f77a940, 'a940'), (0x6f77d3d0, 'd3d0'), (0x6f77d350, 'd350'), (0x6f77d460, 'd460')):
    check('cdd0_no_track_%s' % _nm, _t not in cdd0_calls, hex(_t))

# ---------------------------------------------------------------------------
# ③ FUN_6f77c2f0 相机环对照体（extent [0x6f77c2f0,0x6f77c356) 43 条）
# ---------------------------------------------------------------------------
C2F0 = disasm_body(0x6f77c2f0)
check('c2f0_extent', C2F0[0][0] == 0x6f77c2f0 and C2F0[-1][0] + C2F0[-1][1] == 0x6f77c356,
      '[0x%x,0x%x) n=%d' % (C2F0[0][0], C2F0[-1][0] + C2F0[-1][1], len(C2F0)))
check('c2f0_count', len(C2F0) == 43, 'n=%d' % len(C2F0))
pin('c2f0_band_ptr', 0x6f77c2fc, '8b4648')                               # mov eax,[esi+0x48]（带头）
pin('c2f0_animobj', 0x6f77c2ff, '8b16')                                  # mov edx,[esi]（ctx[0]）
pin('c2f0_cnt', 0x6f77c304, '8b4004')                                    # mov eax,[eax+4]（计数）
pin('c2f0_table', 0x6f77c319, '8b4008')                                  # mov eax,[eax+8]（相机表）
pin('c2f0_tbl_idx', 0x6f77c31c, 'ff34b8')                                # push [eax+edi*4]
pin('c2f0_state', 0x6f77c31f, '8b82ac000000')                            # mov eax,[edx+0xac]
pin('c2f0_ds', 0x6f77c32a, '8b4604')                                     # mov eax,[esi+4]（ctx[1] 数据段）
pin('c2f0_camband', 0x6f77c32d, '8b5078')                                # mov edx,[eax+0x78]（相机带基址）
pin('c2f0_camband_add', 0x6f77c330, '03d3')                              # add edx,ebx（+i×0xdc）
check('c2f0_call_c560', call_target(0x6f77c332) == 0x6f77c560 and rd(0x6f77c332, 1) == b'\xe8',
      '0x%x' % call_target(0x6f77c332))
pin('c2f0_state_step', 0x6f77c33e, '83c138')                             # add ecx,0x38
pin('c2f0_band_step', 0x6f77c341, '81c3dc000000')                        # add ebx,0xdc

# ---------------------------------------------------------------------------
# ④ FUN_6f7668e0 带渲染入口薄包装＋FUN_6f770670 宿主＋FUN_6f368480 上游
# ---------------------------------------------------------------------------
E0 = disasm_body(0x6f7668e0)
check('e668e0_extent', E0[0][0] == 0x6f7668e0 and E0[-1][0] + E0[-1][1] == 0x6f76690e,
      '[0x%x,0x%x) n=%d' % (E0[0][0], E0[-1][0] + E0[-1][1], len(E0)))
check('e668e0_count', len(E0) == 17, 'n=%d' % len(E0))
pin('e668e0_scale', 0x6f7668e3, 'f30f104508')                            # movss xmm0,[ebp+8]
pin('e668e0_push_edx', 0x6f7668ee, '52')                                 # push edx（target）
pin('e668e0_push_ecx', 0x6f7668ef, '51')                                 # push ecx（eye）
check('e668e0_call_6840', call_target(0x6f7668f0) == 0x6f766840 and rd(0x6f7668f0, 1) == b'\xe8',
      '0x%x' % call_target(0x6f7668f0))
pin('e668e0_mov', 0x6f7668f5, '8bc8')                                    # mov ecx,eax（CSpawn 单例）
check('e668e0_call_37e0', call_target(0x6f7668f7) == 0x6f7637e0 and rd(0x6f7668f7, 1) == b'\xe8',
      '0x%x' % call_target(0x6f7668f7))
check('e668e0_ret4', rd(0x6f7668fd, 3).hex() == 'c20400', rd(0x6f7668fd, 3).hex())

S67 = disasm_body(0x6f770670)
check('s67_extent', S67[0][0] == 0x6f770670 and S67[-1][0] + S67[-1][1] == 0x6f770710,
      '[0x%x,0x%x) n=%d' % (S67[0][0], S67[-1][0] + S67[-1][1], len(S67)))
check('s67_count', len(S67) == 53, 'n=%d' % len(S67))
pin('s67_edx', 0x6f77067b, '8bf2')                                       # mov esi,edx
pin('s67_ecx', 0x6f770682, '8bf9')                                       # mov edi,ecx
pin('s67_dt', 0x6f7706bf, 'f30f104508')                                  # movss xmm0,[ebp+8]
pin('s67_edx2', 0x6f7706c4, '8bd6')                                      # mov edx,esi
pin('s67_ecx2', 0x6f7706c7, '8bcf')                                      # mov ecx,edi
pin('s67_dt_st', 0x6f7706c9, 'f30f110424')                               # movss [esp],xmm0
check('s67_call_e0', call_target(0x6f7706ce) == 0x6f7668e0 and rd(0x6f7706ce, 1) == b'\xe8',
      '0x%x' % call_target(0x6f7706ce))

H48 = disasm_body(0x6f368480)
check('h48_prologue', rd(0x6f368480, 3).hex() == '558bec', rd(0x6f368480, 3).hex())
check('h48_extent', H48[0][0] == 0x6f368480 and H48[-1][0] + H48[-1][1] == 0x6f368a8e,
      '[0x%x,0x%x) n=%d' % (H48[0][0], H48[-1][0] + H48[-1][1], len(H48)))
pin('h48_eye_lea', 0x6f368772, '8d8570ffffff')                           # lea eax,[ebp-0x90]
check('h48_call_eyeget', call_target(0x6f368785) == 0x6f343150 and rd(0x6f368785, 1) == b'\xe8',
      '0x%x' % call_target(0x6f368785))
pin('h48_tgt_lea', 0x6f368790, '8d8564ffffff')                           # lea eax,[ebp-0x9c]
check('h48_call_tgtget', call_target(0x6f368797) == 0x6f3431c0 and rd(0x6f368797, 1) == b'\xe8',
      '0x%x' % call_target(0x6f368797))
pin('h48_s1_edx', 0x6f368824, '8d9564ffffff')                            # lea edx,[ebp-0x9c]
pin('h48_s1_ecx', 0x6f368831, '8d8d70ffffff')                            # lea ecx,[ebp-0x90]
check('h48_s1_call', call_target(0x6f368837) == 0x6f770670 and rd(0x6f368837, 1) == b'\xe8',
      '0x%x' % call_target(0x6f368837))
pin('h48_s2_edx', 0x6f368880, '8d9564ffffff')
pin('h48_s2_ecx', 0x6f368887, '8d8d70ffffff')
check('h48_s2_call', call_target(0x6f368892) == 0x6f770670 and rd(0x6f368892, 1) == b'\xe8',
      '0x%x' % call_target(0x6f368892))

# ---------------------------------------------------------------------------
# ⑤ E8 调用站唯一性全谱
# ---------------------------------------------------------------------------
for tgt, want in ((0x6f77c280, [0x6f12eca9]),
                  (0x6f77cdd0, [0x6f77c2b5]),
                  (0x6f77c2f0, [0x6f77c230]),
                  (0x6f77cf40, [0x6f77c2c5]),
                  (0x6f7668e0, [0x6f7706ce]),
                  (0x6f770670, [0x6f368837, 0x6f368892])):
    got = e8_callers(tgt)
    check('e8_%08x' % tgt, got == want, 'got %s want %s' % (
        [hex(x) for x in got], [hex(x) for x in want]))

# ---------------------------------------------------------------------------
# 摘要（确定性）
# ---------------------------------------------------------------------------
SUM.append('ANIMA-MATRIX-EV 带渲染路 FUN_6f77c280/FUN_6f77cdd0 链记录带身份与回调语义裁定（render 台账 w44 第 112 轮）')
SUM.append('基准：Game.dll sha256 %s（探针逐跑断言同值）' % DLL_SHA)
SUM.append('')
SUM.append('断言 %d/%d PASS' % (len(PASS), len(PASS) + len(FAILS)))
SUM.append('')
SUM.append('① FUN_6f77c280 事件带迭代器（81B/32 条 [0x6f77c280,0x6f77c2d1) ret thiscall(ECX=动画对象,EDX=实例)）：')
SUM.append('   bfe0 三栈参 ctx 构造（ctx+0=动画对象/+4=数据段 [动画对象+0x44]/+0x44=实例；+8..+0x40 清零 15 dword；ret 0xc）')
SUM.append('   →迭代 [数据段+0x80] 基址（0x6f77c299）/ [数据段+0x84] 计数（0x6f77c29f）、0xdc 步（0x6f77c2ba）、')
SUM.append('   逐记录 call FUN_6f77cdd0(&ctx, 记录) 站 0x6f77c2b5 →尾调 FUN_6f77cf40 站 0x6f77c2c5')
SUM.append('   FUN_6f77cf40＝5B `or [ecx+0x54],4; ret`＝事件派发完置内容体 bit2（83495404c3）')
SUM.append('   体调用目标集恰 {0x6f77bfe0, 0x6f77cdd0, 0x6f77cf40}＝零其他')
SUM.append('')
SUM.append('② FUN_6f77cdd0 事件施加体（356B/104 条 [0x6f77cdd0,0x6f77cf34) ret thiscall(ECX=&ctx, EDX=记录)）＝')
SUM.append('   门序：〔门1〕回调 [内容体+0xcc] 非空（cmp 站 0x6f77cde4/je 0x6f77cdeb）')
SUM.append('   〔门2〕内容体 bit3 清（test byte [edi+0x54],8 站 0x6f77cdf1/jne 0x6f77cdf5）')
SUM.append('   〔门3〕[0x6fb6a7a4]≠0 时节点旗表 [[内容体+8]+byte×16+4] bit31 清（cmp 站 0x6f77ce0b/test 0x6f77ce37；')
SUM.append('          byte＝[内容体+0x58] 站 0x6f77ce26）')
SUM.append('   〔门4〕目标节点非空（[记录+0xd8]==-1→[[记录+0xd0]+byte×8+4] 站 0x6f77ce5f/65；否则 [记录+0xc8]')
SUM.append('          站 0x6f77ce5a；test 站 0x6f77ce6c）')
SUM.append('   〔门5〕FUN_6f789eb0(this=&记录+0xc4 定位槽结构, stack=(&骨矩阵平移 [ebx+0x28], ctx)) 站 0x6f77ce7a')
SUM.append('          ＋FUN_6f789c60(内容体+0x50, [数据段+0x18]+byte×0x8c, [[内容体+8]+byte×16], byte,')
SUM.append('          bit2 取反旗=[内容体+0x54]>>2 not and 1 站 0x6f77cea5-ad, &平移拷贝 [ebp-0x28],')
SUM.append('          &骨矩阵平移 [ebx+0x28]) 站 0x6f77ceba')
SUM.append('          →test 站 0x6f77cebf 非 0 才续')
SUM.append('   骨矩阵＝[内容体+0xb4]+[记录+0xac]×0x40（站 0x6f77cdfc/02/05）；平移行 +0x28..+0x30 拷出（0x6f77ce15-23）')
SUM.append('   世界变换＝FUN_6f1aaaf0(ECX=&栈缓冲, EDX=&零化 vec3, push [0x6fbee648] 栈顶) 站 0x6f77cee4')
SUM.append('   →位置 += 骨矩阵平移 [+0x34/+0x38/+0x3c]（站 0x6f77cef1/f01/f10）')
SUM.append('   分派＝`call [内容体+0xcc]` 站 0x6f77cf2b（mov eax,[edi+0xcc] 0x6f77cf25/ffd0）')
SUM.append('   （ECX=记录+0x58 内联事件名 站 0x6f77cef6/f9、EDX=&3 浮点位置、压参 [内容体+0xd0] 站 0x6f77cf1f）')
SUM.append('   体调用目标集恰 {0x6f789eb0, 0x6f789c60, 0x6f1aaaf0}＋1 间接＝零轨采样调用')
SUM.append('   （FUN_6f77a940/6f77d3d0/6f77d350/6f77d460 四采样体全不在目标集）＝与 c560 的「采样同规则」问句溶解')
SUM.append('   ＝与 E-0279 EV3 执行级读数逐门逐站对合（回调非空/bit3 清/目标节点/eb0+9c60 过/ECX=记录+0x58/')
SUM.append('   EDX=&位置/压参 [+0xd0]）；本窗补钉＝门3 全局门控节点旗支、骨矩阵 0x40 步、+0x34/38/3c 平移加站')
SUM.append('')
SUM.append('③ FUN_6f77c2f0 相机环对照体（102B/43 条 [0x6f77c2f0,0x6f77c356) thiscall(ECX=&ctx)）：')
SUM.append('   相机表 [[[ctx+0x48]+8]+i×4]（站 0x6f77c2fc/19/1c）×[[ctx+0x48]+4] 计数（0x6f77c304）')
SUM.append('   ＋相机记录带 [ctx[1]+0x78]+i×0xdc（站 0x6f77c32a/2d/30；基址为指针解引）')
SUM.append('   ＋状态槽 [动画对象+0xac]+i×0x38（站 0x6f77c31f/3e）→call FUN_6f77c560 站 0x6f77c332')
SUM.append('   ⇒相机带 [数据段+0x78] 与事件带 [数据段+0x80/0x84] 分立（不同字段、不同迭代体、不同消费者）')
SUM.append('')
SUM.append('④ FUN_6f7668e0＝带渲染入口薄包装（46B/17 条 [0x6f7668e0,0x6f76690e) ret 4）：')
SUM.append('   (ECX, EDX, 栈=尺度)→push 尺度/edx/ecx（站 0x6f7668e9/ee/ef）→FUN_6f766840 CSpawn 懒建（0x6f7668f0）')
SUM.append('   →FUN_6f7637e0(ECX=单例) 残留三实参 (eye=&ECX, target=&EDX, 尺度)（站 0x6f7668f7）')
SUM.append('   ＝第 62 轮事实㉘ 0 路 FUN_6f76f960 同形第三入口（契约=(ECX=&eye vec3, EDX=&target vec3, 栈=尺度 float)）')
SUM.append('   实参来源链：唯一调用站 0x6f7706ce ∈ FUN_6f770670（53 条 [0x6f770670,0x6f770710) ret 4）')
SUM.append('   ＝宿主自身 (ECX→edi→ecx, EDX→esi→edx, dt [ebp+8]) 直通（站 0x6f7706c4/c7/c9/ce）')
SUM.append('   FUN_6f770670 E8 callers 恰 2＝{0x6f368837, 0x6f368892} 同容器 FUN_6f368480（1542B/379 条）')
SUM.append('   eye←FUN_6f343150 站 0x6f368785（lea eax,[ebp-0x90] 0x6f368772）、target←FUN_6f3431c0 站 0x6f368797')
SUM.append('   （lea eax,[ebp-0x9c] 0x6f368790）；两轮 770670 调用各以 (ECX=&[ebp-0x90], EDX=&[ebp-0x9c], dt) 传参')
SUM.append('   （站 0x6f368824/31/37 与 0x6f368880/87/92）；FUN_6f76ef80 两站 0x6f36881e/0x6f368859')
SUM.append('   （各在 770670 调用前）语义未逐＝沿留按需')
SUM.append('')
SUM.append('⑤ E8 调用站唯一性全谱：c280←{0x6f12eca9∈FUN_6f12ec90}／cdd0←{0x6f77c2b5∈c280}／')
SUM.append('   c2f0←{0x6f77c230∈FUN_6f77c1d0}／cf40←{0x6f77c2c5∈c280}／668e0←{0x6f7706ce∈FUN_6f770670}／')
SUM.append('   770670←{0x6f368837, 0x6f368892}∈FUN_6f368480')
SUM.append('')
SUM.append('裁定：第 62 轮事实㉚「其内逐相机体 FUN_6f77cdd0…菜单背景模型的 CAMS 在用的是前者（带渲染路）」与')
SUM.append('音频线 E-0279 增补⑥/EV3 执行级读法矛盾，字节级裁定＝cdd0 为事件施加体（带渲染路派发模型事件）、')
SUM.append('相机带与事件带分立、[内容体+0xd0]＝安装期参数非 CCamera——勘误候选登记归 e0302 归属窗（登记不翻原文）。')
SUM.append('')
SUM.append('FAILS: %s' % ('; '.join(FAILS) if FAILS else '(none)'))

text = '\n'.join(SUM) + '\n'
digest = hashlib.sha256(text.encode('utf-8')).hexdigest()

if '--write' in sys.argv:
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('WROTE %s' % SUMMARY)
elif '--check' in sys.argv:
    with open(SUMMARY, 'r', encoding='utf-8', newline='') as f:
        cur = f.read()
    d2 = hashlib.sha256(cur.encode('utf-8')).hexdigest()
    check('summary_hash', d2 == digest, 'cur %s want %s' % (d2, digest))
else:
    print(text)

print('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))
for f_ in FAILS:
    print('FAIL: %s' % f_)
print('summary sha256 %s' % digest)
sys.exit(0 if not FAILS else 1)
