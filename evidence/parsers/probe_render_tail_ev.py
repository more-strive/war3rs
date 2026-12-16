#!/usr/bin/env python3
# -*- coding: utf-8 -*-
r"""
probe_render_tail_ev.py — RENDER-TAIL-EV R113 沿留①被调面余留六佔＋发射核＋R113 沿留② caller 容器五件＋同构第二簇 零桥探针。

面（render/worldrender 台账 w44 第 115 轮；消费 R113 增补十四沿留①＝R112 沿留链现读顺延第一未闭件）：
  ① FUN_6f3dc6a0 转发壳全形：89B/35 条 ret 0x30·双 8 字节拷贝＋14 参转发 FUN_6f3dc4d0·
     自身零读 ecx/edx（转发保真）·E8 恰 2 callers（0x6f4acfcd 第二发射站＋0x6f5702a8）。
  ② FUN_6f3dc4d0 发射核全形：449B/159 条 ret 0x38·this=ecx 单位·edx=[单位+0x30] 入局部·
     vt+0xec 取对象→局部六 dword 结构→vt+0xdc 两阶段（返回零＝拒）→源/调点 ucomiss 三分量比较
     →不等重发（buf2 改写）→接受支（FUN_6f46f330(0x6f40e800,0)＋FUN_6f6715a0＋vt+0x180 十参
     ＋or/and [esi+0x20] bit23 环旗＋FUN_6f6338e0(-1,-1)＋FUN_6f662cc0(1)＋FUN_6f633980）
     ＝返 1；安静支（两试零收或源==调点三分量全等）＝返 0。
  ③ FUN_6f359ff0 谓词全形：28B/10 条·FUN_6f34f3a0(1,0) 单例→[+0x288]!=0→setne al·bare ret。
  ④ FUN_6f053660 距离量：930B/328 条 ret 4·早退二点全等→[ecx]=0·符号位异或取幅·
     0x7f800000 指数场·FUN_6f052b50 归一→移位开方族。
  ⑤ FUN_6f030840 全局旗 setter：12B/3 条 [0x6fbb82bc]→[mgr+0x88]=ecx·bare ret
     （E-0231 DAT_6fbb82bc 全局管理器单例指针 join·0x6fbb82bc BSS 运行期槽）。
  ⑥ FUN_6f5712c0 双表随机偏移落点源：308B/102 条 ret 8·四轮 6f675f70(ecx=&out,edx=0xb)
     ×[0x6fbb8250]−[0x6fbea898]（甲表）→FUN_6f030eb0(ecx=&s2,edx=&s1,栈={2,0}) 区域门
     →败支乙表 [0x6fbb8248]/[0x6fbb823c] 重掷→双出口 [ebx]=s2/[edi]=s4 或 s2/s1。
     四表址全 BSS 运行期槽（静态零初值）；E8 唯一 caller 0x6f56ffdd∈FUN_6f56feb0 订单带体。
  ⑦ FUN_6f634b40 地形高度采样器：135B/48 条 bare ret·零间接存储（仅 [ebp-4] 两站）·
     [arg]−mgr[+0x6c]/[+0x70]（e0254 装载上下文 dword[0x1b]/[0x1c] join）→×(1/32f)
     编译器指数场−5 幻术（机械对拍内嵌）→FUN_6f052f30 朝零截断→FUN_6f76e560(ix,iy,0)
     地形高查取（e0257 高低地比对/e0264 E-0259 高度带 join）·28 站多域 caller 谱。
     勘误候选＝R113「合法落点计算器」正名地形高度采样器（不就地改写 *arg2/*arg3）。
  ⑧ FUN_6f570190 尾段精化钉：谓词结果占位 [ebp+8]·发射信封 12 push 真形
     {&pt×3,0,高度×2,1,1,sete_al,-1,[esi+0x30],-1}（R113「sete 旗×2,-1×2」漏 [esi+0x30]
     ＝勘误候选）·cmove edi,0x4c（发射核返 0 两试零收 no-op 路）·返 1 才走主路径·
     范围门两对点恒等→6f053660 写 0→门恒过·写回＝恒等回写（副本零变更）。
  ⑨ FUN_6f675f70 伸位事实：103B/40 条·(ecx=&out, edx=槽号) 裸 ret·0x6fbb81d4/1d8 tick 对·
     FUN_6f8806a0 JASS 带随机核·返 &out。

  ⑪⑫ R116 增节（第 2 次续跑令）：R113 沿留② caller 容器五件体形（FUN_6f49db10/FUN_6f4aee40/FUN_6f564a40/
     FUN_6f564b80/FUN_6f571400）＋同构第二簇 FUN_6f4acf10（0x6f4acfcd 站）与 FUN_6f4af640（谓词+旗+写回三站）＋
     R113 caller 表勘误候选钉（0x6f4af3f7∈FUN_6f4af1b0、FUN_6f4aee40 零直呼）。
零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉）；不启动任何进程、不 attach、
零运行期探针、零视觉判读、零 crates 触碰。

运行：python -I evidence/parsers/probe_render_tail_ev.py [--write|--check]
摘要：evidence/summaries/render-tail-ev-20261216.txt（确定性双跑同哈希）。
反汇编全文：.local/render-tail-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-tail-ev-20261216.txt')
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
    _vsize, _va, _rsize, _raw = struct.unpack_from('<IIII', _s, 8)
    SECS.append((BASE + _va, _vsize, _raw, _rsize))


def va2off(va):
    for sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def rd(va, n):
    o = va2off(va)
    return None if o is None else DATA[o:o + n]


def call_target(site):
    rel = struct.unpack_from('<i', DATA, va2off(site) + 1)[0]
    return site + 5 + rel


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def body_walk(entry, cap=16384):
    off = va2off(entry)
    code = DATA[off:off + cap]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == 'ret':
            k = i.address - entry + i.size
            nxt = code[k:k + 4]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def extent(entry):
    ins = body_walk(entry)
    end = ins[-1][0] + ins[-1][1]
    pad = 0
    while True:
        b = rd(end + pad, 1)
        if b == b'\xcc':
            pad += 1
        else:
            break
    return ins, end, pad


def e8_callers(target):
    out = []
    for va in range(0x6f010000, 0x6f900000):
        o = va2off(va)
        if o is None:
            continue
        if DATA[o] == 0xE8:
            rel = struct.unpack_from('<i', DATA, o + 1)[0]
            if va + 5 + rel == target:
                out.append(va)
    return out


# ---------------------------------------------------------------------------
# ① FUN_6f3dc6a0 转发壳
# ---------------------------------------------------------------------------
INS_A, END_A, PAD_A = extent(0x6f3dc6a0)
check('a_extent', END_A == 0x6f3dc6f9, hex(END_A))
check('a_count', len(INS_A) == 35, len(INS_A))
check('a_size', END_A - 0x6f3dc6a0 == 89, END_A - 0x6f3dc6a0)
check('a_pad', PAD_A == 7, PAD_A)
check('a_ret', rd(0x6f3dc6f6, 3).hex() == 'c23000', rd(0x6f3dc6f6, 3).hex())
check('a_prologue', rd(0x6f3dc6a0, 16).hex() == '558bec83ec1056ff75348b750cff7530',
      rd(0x6f3dc6a0, 16).hex())
check('a_forward_call', call_target(0x6f3dc6ed) == 0x6f3dc4d0, hex(call_target(0x6f3dc6ed)))
check('a_fwd_tail_lea', rd(0x6f3dc6e2, 8).hex() == '8d45f8508d45f050', rd(0x6f3dc6e2, 8).hex())
check('a_arg1_push', rd(0x6f3dc6ea, 3).hex() == 'ff7508', rd(0x6f3dc6ea, 3).hex())
check('a_epilogue', rd(0x6f3dc6f2, 7).hex() == '5e8be55dc23000', rd(0x6f3dc6f2, 7).hex())
# 自身零读 ecx/edx：全 35 条无 mov ecx,edx / mov edx,ecx / mov ecx,eax 类取参
_a_srcs = [o for (_, _, m, o) in INS_A if m == 'mov' and o.startswith('ecx')]
_a_srcs += [o for (_, _, m, o) in INS_A if m == 'mov' and o.startswith('edx')]
check('a_no_ecx_edx_read', len(_a_srcs) == 0, str(_a_srcs[:4]))
_C_A = e8_callers(0x6f3dc6a0)
check('a_callers', _C_A == [0x6f4acfcd, 0x6f5702a8], [hex(c) for c in _C_A])

# ---------------------------------------------------------------------------
# ② FUN_6f3dc4d0 发射核
# ---------------------------------------------------------------------------
INS_B, END_B, PAD_B = extent(0x6f3dc4d0)
check('b_extent', END_B == 0x6f3dc691, hex(END_B))
check('b_count', len(INS_B) == 159, len(INS_B))
check('b_size', END_B - 0x6f3dc4d0 == 449, END_B - 0x6f3dc4d0)
check('b_pad', PAD_B == 15, PAD_B)
check('b_ret38', rd(0x6f3dc68e, 3).hex() == 'c23800', rd(0x6f3dc68e, 3).hex())
check('b_prologue', rd(0x6f3dc4d0, 16).hex() == '558bec83ec2053568bf1c745ec000000',
      rd(0x6f3dc4d0, 16).hex())
check('b_this_ecx', rd(0x6f3dc4d8, 2).hex() == '8bf1', rd(0x6f3dc4d8, 2).hex())
check('b_edx_local', rd(0x6f3dc4f3, 3).hex() == '8955e0', rd(0x6f3dc4f3, 3).hex())
check('b_vt_ec', rd(0x6f3dc4f6, 6).hex() == 'ff90ec000000', rd(0x6f3dc4f6, 6).hex())
check('b_arg7_gate', rd(0x6f3dc4fc, 4).hex() == '837d2000', rd(0x6f3dc4fc, 4).hex())
check('b_arg9_gate', rd(0x6f3dc519, 4).hex() == '837d2800', rd(0x6f3dc519, 4).hex())
check('b_imm32_twenty', rd(0x6f3dc53f, 5).hex() == 'b820000000', rd(0x6f3dc53f, 5).hex())
check('b_cmove_ecx', rd(0x6f3dc552, 3).hex() == '0f44c8', rd(0x6f3dc552, 3).hex())
check('b_cb_imm', rd(0x6f3dc566, 5).hex() == '6800bf416f', rd(0x6f3dc566, 5).hex())
check('b_cb_imm2', rd(0x6f3dc5eb, 5).hex() == '6800bf416f', rd(0x6f3dc5eb, 5).hex())
check('b_vt_dc1', rd(0x6f3dc57e, 6).hex() == 'ff90dc000000', rd(0x6f3dc57e, 6).hex())
check('b_vt_dc2', rd(0x6f3dc5fc, 6).hex() == 'ff90dc000000', rd(0x6f3dc5fc, 6).hex())
check('b_cmp_block', rd(0x6f3dc595, 13).hex() == 'f30f10000f2e019ff6c4447a17',
      rd(0x6f3dc595, 13).hex())
check('b_cmp2_block', rd(0x6f3dc5a5, 15).hex() == 'f30f1040040f2e41049ff6c4447a05',
      rd(0x6f3dc5a5, 15).hex())
check('b_z_tail', rd(0x6f3dc5b4, 5).hex() == '395518744d', rd(0x6f3dc5b4, 5).hex())
check('b_retry_rewrite', rd(0x6f3dc5b9, 14).hex() == '8b018945e88b41048945ec8955f0',
      rd(0x6f3dc5b9, 14).hex())
check('b_cmove_edi_imm', rd(0x6f3dc5d3, 5).hex() == 'b820000000', rd(0x6f3dc5d3, 5).hex())
check('b_cmove_edi', rd(0x6f3dc5d8, 3).hex() == '0f44f8', rd(0x6f3dc5d8, 3).hex())
check('b_quiet_ret0', rd(0x6f3dc606, 11).hex() == '5f5e33c05b8be55dc23800', rd(0x6f3dc606, 11).hex())
check('b_fail_cb', rd(0x6f3dc61a, 7).hex() == '6a006800e8406f', rd(0x6f3dc61a, 7).hex())
check('b_fail_cb_fn', rd(0x6f40e800, 3).hex() == '558bec', rd(0x6f40e800, 3).hex())
check('b_call_6f46f330', call_target(0x6f3dc623) == 0x6f46f330, hex(call_target(0x6f3dc623)))
check('b_call_6f6715a0', call_target(0x6f3dc62a) == 0x6f6715a0, hex(call_target(0x6f3dc62a)))
check('b_vt_180', rd(0x6f3dc64e, 6).hex() == 'ff9080010000', rd(0x6f3dc64e, 6).hex())
check('b_or_bit23', rd(0x6f3dc654, 7).hex() == '814e2000008000', rd(0x6f3dc654, 7).hex())
check('b_push_ff_ff', rd(0x6f3dc65d, 4).hex() == '6aff6aff', rd(0x6f3dc65d, 4).hex())
check('b_call_6f6338e0', call_target(0x6f3dc661) == 0x6f6338e0, hex(call_target(0x6f3dc661)))
check('b_and_bit23', rd(0x6f3dc666, 7).hex() == '816620ffff7fff', rd(0x6f3dc666, 7).hex())
check('b_call_6f662cc0', call_target(0x6f3dc677) == 0x6f662cc0, hex(call_target(0x6f3dc677)))
check('b_call_6f633980', call_target(0x6f3dc67e) == 0x6f633980, hex(call_target(0x6f3dc67e)))
check('b_ret1_tail', rd(0x6f3dc685, 12).hex() == 'b8010000005b8be55dc23800', rd(0x6f3dc685, 12).hex())

# ---------------------------------------------------------------------------
# ③ FUN_6f359ff0 谓词
# ---------------------------------------------------------------------------
INS_C, END_C, PAD_C = extent(0x6f359ff0)
check('c_extent', END_C == 0x6f35a00c, hex(END_C))
check('c_count', len(INS_C) == 10, len(INS_C))
check('c_size', END_C - 0x6f359ff0 == 28, END_C - 0x6f359ff0)
check('c_pad', PAD_C == 4, PAD_C)
check('c_body', rd(0x6f359ff0, 28).hex() == '33d28d4a01e8a653ffff8bc833c085c974093981880200000f95c0c3',
      rd(0x6f359ff0, 28).hex())
check('c_call_tgt', call_target(0x6f359ff5) == 0x6f34f3a0, hex(call_target(0x6f359ff5)))
_C_C = e8_callers(0x6f359ff0)
check('c_callers', _C_C == [0x6f4a1380, 0x6f4af77b, 0x6f528d6a, 0x6f57025d],
      [hex(c) for c in _C_C])

# ---------------------------------------------------------------------------
# ④ FUN_6f053660 距离量
# ---------------------------------------------------------------------------
INS_D, END_D, PAD_D = extent(0x6f053660)
check('d_extent', END_D == 0x6f053a02, hex(END_D))
check('d_count', len(INS_D) == 328, len(INS_D))
check('d_size', END_D - 0x6f053660 == 930, END_D - 0x6f053660)
check('d_pad', PAD_D == 14, PAD_D)
check('d_ret4', rd(0x6f0539ff, 3).hex() == 'c20400', rd(0x6f0539ff, 3).hex())
check('d_prologue', rd(0x6f053660, 16).hex() == '558bec83ec0c8b0253568b72048b5508',
      rd(0x6f053660, 16).hex())
check('d_eq_earlyout', rd(0x6f053683, 6).hex() == 'c70100000000', rd(0x6f053683, 6).hex())
check('d_fabs', rd(0x6f053692, 11).hex() == '350000008081f600000080', rd(0x6f053692, 11).hex())
check('d_exp_mask1', rd(0x6f05369f, 6).hex() == '81e10000807f', rd(0x6f05369f, 6).hex())
check('d_exp_mask2', rd(0x6f0536b0, 6).hex() == '81e10000807f', rd(0x6f0536b0, 6).hex())
_D_CALLS = [(a, call_target(a)) for (a, s, m, o) in INS_D if m == 'call']
check('d_norm_calls', [t for (a, t) in _D_CALLS] == [0x6f052b50, 0x6f052b50, 0x6f771a80, 0x6f771a80, 0x6f052b50],
      [hex(t) for (_, t) in _D_CALLS])
_C_D = e8_callers(0x6f053660)
check('d_callers_34', len(_C_D) == 34, len(_C_D))
check('d_caller_ours', 0x6f5702ed in _C_D, hex(0x6f5702ed))

# ---------------------------------------------------------------------------
# ⑤ FUN_6f030840 全局旗 setter
# ---------------------------------------------------------------------------
INS_E, END_E, PAD_E = extent(0x6f030840)
check('e_extent', END_E == 0x6f03084c, hex(END_E))
check('e_count', len(INS_E) == 3, len(INS_E))
check('e_body', rd(0x6f030840, 12).hex() == 'a1bc82bb6f898888000000c3', rd(0x6f030840, 12).hex())
check('e_pad', PAD_E == 4, PAD_E)
check('e_mgr_bss', va2off(0x6fbb82bc) is None, '0x6fbb82bc mapped?')
_C_E = e8_callers(0x6f030840)
check('e_callers', _C_E == [0x6f4af79c, 0x6f4af8f5, 0x6f57027f, 0x6f5702bf],
      [hex(c) for c in _C_E])

# ---------------------------------------------------------------------------
# ⑥ FUN_6f5712c0 双表随机偏移落点源
# ---------------------------------------------------------------------------
INS_F, END_F, PAD_F = extent(0x6f5712c0)
check('f_extent', END_F == 0x6f5713f4, hex(END_F))
check('f_count', len(INS_F) == 102, len(INS_F))
check('f_size', END_F - 0x6f5712c0 == 308, END_F - 0x6f5712c0)
check('f_pad', PAD_F == 12, PAD_F)
check('f_ret8', rd(0x6f5713f1, 3).hex() == 'c20800', rd(0x6f5713f1, 3).hex())
check('f_ret8b', rd(0x6f5713de, 3).hex() == 'c20800', rd(0x6f5713de, 3).hex())
check('f_tbl_a_off', rd(0x6f5712c9, 5).hex() == '6898a8be6f', rd(0x6f5712c9, 5).hex())
check('f_tbl_a_scale', rd(0x6f5712ce, 5).hex() == '685082bb6f', rd(0x6f5712ce, 5).hex())
check('f_tbl_b_off', rd(0x6f57135e, 5).hex() == '683c82bb6f', rd(0x6f57135e, 5).hex())
check('f_tbl_b_scale', rd(0x6f571363, 5).hex() == '684882bb6f', rd(0x6f571363, 5).hex())
check('f_bss_off', va2off(0x6fbea898) is None, '0x6fbea898 mapped?')
check('f_bss_scale', va2off(0x6fbb8250) is None, '0x6fbb8250 mapped?')
check('f_bss_scale_b', va2off(0x6fbb8248) is None, '0x6fbb8248 mapped?')
check('f_bss_off_b', va2off(0x6fbb823c) is None, '0x6fbb823c mapped?')
_F_CALLS = [(a, call_target(a)) for (a, s, m, o) in INS_F if m == 'call']
check('f_call_seq', [t for (_, t) in _F_CALLS] ==
      [0x6f675f70, 0x6f0527e0, 0x6f0529d0, 0x6f0528b0, 0x6f675f70, 0x6f0527e0, 0x6f0529d0,
       0x6f0528b0, 0x6f030eb0, 0x6f675f70, 0x6f0527e0, 0x6f0529d0, 0x6f0528b0, 0x6f675f70,
       0x6f0527e0, 0x6f0529d0, 0x6f0528b0],
      [hex(t) for (_, t) in _F_CALLS])
check('f_edx_0xb', rd(0x6f5712d3, 5).hex() == 'ba0b000000', rd(0x6f5712d3, 5).hex())
check('f_region_call', call_target(0x6f571351) == 0x6f030eb0, hex(call_target(0x6f571351)))
check('f_region_args', rd(0x6f57133d, 7).hex() == '6a006a028d55dc', rd(0x6f57133d, 7).hex())
check('f_je_alt_exit', rd(0x6f571356, 8).hex() == '85c00f8483000000', rd(0x6f571356, 8).hex())
check('f_exit_writes', rd(0x6f5713d4, 4).hex() == '890b8907', rd(0x6f5713d4, 4).hex())
check('f_exit_writes_b', rd(0x6f5713e4, 7).hex() == '89038b45dc8907', rd(0x6f5713e4, 7).hex())
_C_F = e8_callers(0x6f5712c0)
check('f_caller_unique', _C_F == [0x6f56ffdd], [hex(c) for c in _C_F])

# ---------------------------------------------------------------------------
# ⑦ FUN_6f634b40 地形高度采样器
# ---------------------------------------------------------------------------
INS_G, END_G, PAD_G = extent(0x6f634b40)
check('g_extent', END_G == 0x6f634bc7, hex(END_G))
check('g_count', len(INS_G) == 48, len(INS_G))
check('g_size', END_G - 0x6f634b40 == 135, END_G - 0x6f634b40)
check('g_pad', PAD_G == 9, PAD_G)
check('g_bare_ret', rd(0x6f634bc6, 1) == b'\xc3', rd(0x6f634bc6, 1).hex())
check('g_prologue', rd(0x6f634b40, 16).hex() == '558bec51a1bc82bb6f56578bfa83c06c',
      rd(0x6f634b40, 16).hex())
check('g_mgr_6c', rd(0x6f634b4d, 3).hex() == '83c06c', rd(0x6f634b4d, 3).hex())
check('g_mgr_70', rd(0x6f634b85, 3).hex() == '83c170', rd(0x6f634b85, 3).hex())
check('g_idiom_x', rd(0x6f634b5b, 26).hex() ==
      '8b45fc8d88000000fd33c805000080fdc1f91ff7d123c8894dfc', rd(0x6f634b5b, 26).hex())
check('g_idiom_y', rd(0x6f634b93, 30).hex() ==
      '8b4dfc8d91000000fd33d181c1000080fdc1fa1ff7d223d18d4dfc8955fc', rd(0x6f634b93, 30).hex())
check('g_f2i_calls', call_target(0x6f634b78) == 0x6f052f30 and call_target(0x6f634bb1) == 0x6f052f30,
      '%x %x' % (call_target(0x6f634b78), call_target(0x6f634bb1)))
check('g_height_call', rd(0x6f634bb6, 11).hex() == '6a008bd08bcee89f991300', rd(0x6f634bb6, 11).hex())
check('g_height_tgt', call_target(0x6f634bbc) == 0x6f76e560, hex(call_target(0x6f634bbc)))
_g_stores = [o for (a, s, m, o) in INS_G if m == 'mov' and o.startswith('dword ptr [ebp')]
check('g_only_local_stores', sorted(_g_stores) ==
      ['dword ptr [ebp - 4], ecx', 'dword ptr [ebp - 4], edx'], str(_g_stores))
_C_G = e8_callers(0x6f634b40)
check('g_callers_28', len(_C_G) == 28, len(_C_G))
check('g_caller_ours', 0x6f57026b in _C_G, hex(0x6f57026b))

# ---------------------------------------------------------------------------
# ⑧ FUN_6f570190 尾段精化钉
# ---------------------------------------------------------------------------
check('h_pred_slot', rd(0x6f570265, 3).hex() == '894508', rd(0x6f570265, 3).hex())
check('h_env_head', rd(0x6f570287, 16).hex() == '6aff8b563033c03945086aff0f94c050',
      rd(0x6f570287, 16).hex())
check('h_env_mid', rd(0x6f570297, 15).hex() == '506a016a0151516a008d45ec8bce50',
      rd(0x6f570297, 15).hex())
check('h_env_call', rd(0x6f5702a5, 8).hex() == '505050e8f3c3e6ff', rd(0x6f5702a5, 8).hex())
check('h_env_tgt', call_target(0x6f5702a8) == 0x6f3dc6a0, hex(call_target(0x6f5702a8)))
check('h_cmove_4c', rd(0x6f5702ad, 10).hex() == '85c0b94c0000000f44f9',
      rd(0x6f5702ad, 10).hex())
check('h_restore_flag', rd(0x6f5702b7, 8).hex() == '837d0800740733c9', rd(0x6f5702b7, 8).hex())
check('h_flag_set_call', call_target(0x6f57027f) == 0x6f030840, hex(call_target(0x6f57027f)))
check('h_flag_clr_call', call_target(0x6f5702bf) == 0x6f030840, hex(call_target(0x6f5702bf)))
check('h_set_arg', rd(0x6f57027c, 3).hex() == '8d4f01', rd(0x6f57027c, 3).hex())
check('h_early_ret', rd(0x6f5702c8, 11).hex() == '8bc75f5e5b8be55dc21400', rd(0x6f5702c8, 11).hex())
check('h_main_head', rd(0x6f5702d3, 12).hex() == '8b750c8d55ec8b7d108d4df4', rd(0x6f5702d3, 12).hex())
check('h_dist_call', rd(0x6f5702df, 14).hex() == '8b068945e48b078945e88d45e450',
      rd(0x6f5702df, 14).hex())
check('h_dist_tgt', call_target(0x6f5702ed) == 0x6f053660, hex(call_target(0x6f5702ed)))
check('h_area_call', rd(0x6f5702f2, 9).hex() == 'ff73508d45f88bcb50', rd(0x6f5702f2, 9).hex())
check('h_area_tgt', call_target(0x6f5702fb) == 0x6f3f6920, hex(call_target(0x6f5702fb)))
check('h_gate_skip', rd(0x6f570300, 6).hex() == '837d1400751c', rd(0x6f570300, 6).hex())
check('h_mul_area', rd(0x6f570306, 9).hex() == '8d4df8518bd18d4d0c', rd(0x6f570306, 9).hex())
check('h_mul_tgt', call_target(0x6f57030f) == 0x6f0527e0, hex(call_target(0x6f57030f)))
check('h_comiss_ja', rd(0x6f570314, 14).hex() == 'f30f1045f40f2f000f87dbfeffff',
      rd(0x6f570314, 14).hex())
check('h_ja_target', 0x6f57031c + 6 + struct.unpack_from('<i', DATA, va2off(0x6f57031c) + 2)[0] == 0x6f5701fd,
      hex(0x6f57031c + 6 + struct.unpack_from('<i', DATA, va2off(0x6f57031c) + 2)[0]))
check('h_fail_ret4c', rd(0x6f5701fd, 14).hex() == '5f5eb84c0000005b8be55dc21400',
      rd(0x6f5701fd, 14).hex())
check('h_writeback', rd(0x6f570322, 10).hex() == '8b45ec89068b45f08907', rd(0x6f570322, 10).hex())
check('h_zero_ret', rd(0x6f57032c, 11).hex() == '5f5e33c05b8be55dc21400', rd(0x6f57032c, 11).hex())
check('h_ret14', rd(0x6f570334, 3).hex() == 'c21400', rd(0x6f570334, 3).hex())

# ---------------------------------------------------------------------------
# ⑨ FUN_6f675f70 伸位事实
# ---------------------------------------------------------------------------
INS_I, END_I, PAD_I = extent(0x6f675f70)
check('i_extent', END_I == 0x6f675fd7, hex(END_I))
check('i_count', len(INS_I) == 40, len(INS_I))
check('i_bare_ret', rd(0x6f675fd6, 1) == b'\xc3', rd(0x6f675fd6, 1).hex())
_I_CALLS = [(a, call_target(a)) for (a, s, m, o) in INS_I if m == 'call']
check('i_call_seq', [t for (_, t) in _I_CALLS] == [0x6f04efb0, 0x6f0528b0, 0x6f8806a0, 0x6f0529d0],
      [hex(t) for (_, t) in _I_CALLS])
check('i_out_ret', rd(0x6f675fd0, 2).hex() == '8bc3', rd(0x6f675fd0, 2).hex())
_i_args = [o for (_, _, m, o) in INS_I if '[ebp + 8]' in o or '[ebp + 0xc]' in o]
check('i_no_stack_args', len(_i_args) == 0, str(_i_args[:3]))
check('i_tick_base', rd(0x6f675f93, 5).hex() == 'a1d481bb6f', rd(0x6f675f93, 5).hex())
check('i_tick_base2', rd(0x6f675f9b, 5).hex() == 'a1d881bb6f', rd(0x6f675f9b, 5).hex())

# ---------------------------------------------------------------------------
# ⑩ 机械对拍：×(1/32f) 指数场−5 幻术（FUN_6f634b40 两站字节语义）
# ---------------------------------------------------------------------------
def _sanitize(x):
    t = (x - 0x03000000) & 0xffffffff
    c = (t ^ x) & 0xffffffff
    sar = 0xffffffff if (c & 0x80000000) else 0
    return ((~sar) & 0xffffffff) & ((x + 0xfd800000) & 0xffffffff)


def _f32(bits):
    return struct.unpack('<f', struct.pack('<I', bits))[0]


for _b, _exp in [(0x3f800000, 0x3d000000), (0x3fc00000, 0x3d400000), (0x40490fdb, 0x3dc90fdb),
                 (0xc0400000, 0xbdc00000), (0x4b800000, 0x49000000)]:
    check('idiom_0x%08x' % _b, _sanitize(_b) == _exp,
          '0x%08x -> 0x%08x (exp 0x%08x)' % (_b, _sanitize(_b), _exp))
check('idiom_underflow_zero', _sanitize(0x00800000) == 0, hex(_sanitize(0x00800000)))
check('idiom_f32_ratio', abs(_f32(_sanitize(0x3fc00000)) - 1.5 / 32.0) < 1e-9,
      repr(_f32(_sanitize(0x3fc00000))))

# ---------------------------------------------------------------------------
# ⑩ R116：caller 容器五件（R113 增补十四沿留②）：体形与发射信封
# ---------------------------------------------------------------------------
def _cont(site, maxback=0x3000):
    for back in range(4, maxback):
        va = site - back
        o = va2off(va)
        if o is None:
            break
        if DATA[o:o + 3] == b'\x55\x8b\xec':
            return va
    return None


INS_J, END_J, PAD_J = extent(0x6f49db10)
check('j10_extent', END_J == 0x6f49db6a, hex(END_J))
check('j10_count', len(INS_J) == 41, len(INS_J))
check('j10_pad', PAD_J == 6, PAD_J)
check('j10_prologue', rd(0x6f49db10, 16).hex() == '558bec53568b750c8bd96a00ff76208b',
      rd(0x6f49db10, 16).hex())
check('j10_env', rd(0x6f49db1a, 20).hex() == '6a00ff76208b4e1c8d4628508d462450ff7508e8',
      rd(0x6f49db1a, 20).hex())
check('j10_emit_call', call_target(0x6f49db2d) == 0x6f570190, hex(call_target(0x6f49db2d)))
check('j10_fallback', call_target(0x6f49db49) == 0x6f4d21f0, hex(call_target(0x6f49db49)))
check('j10_ret_nonzero', rd(0x6f49db36, 8).hex() == '5eb8010000005b5d', rd(0x6f49db36, 8).hex())
check('j10_sete_tail', rd(0x6f49db52, 11).hex() == '33c03946145e0f94c05b5d', rd(0x6f49db52, 11).hex())
check('j10_thunk', rd(0x6f49db60, 9).hex() == '52518b0ae8a7ffffff', rd(0x6f49db60, 9).hex())

INS_K, END_K, PAD_K = extent(0x6f4aee40)
check('k_extent', END_K == 0x6f4aeee9, hex(END_K))
check('k_count', len(INS_K) == 65, len(INS_K))
check('k_pad', PAD_K == 7, PAD_K)
_K_CALLS = [call_target(a) for (a, s, m, o) in INS_K if m == 'call']
check('k_no_direct_emit', 0x6f570190 not in _K_CALLS, [hex(t) for t in _K_CALLS])
check('k_call_seq', _K_CALLS == [0x6f044150, 0x6f038ae0, 0x6f669be0, 0x6f417e80, 0x6f038ae0, 0x6f4d2500],
      [hex(t) for t in _K_CALLS])
check('k_mask_gate', rd(0x6f4aee4a, 14).hex() == '8b86d00000008d8ecc0000002301', rd(0x6f4aee4a, 14).hex())
check('k_bit10', rd(0x6f4aeec7, 9).hex() == 'c1ef0a8d4dfc83e701', rd(0x6f4aeec7, 9).hex())

INS_L, END_L, PAD_L = extent(0x6f564a40)
check('l_extent', END_L == 0x6f564b3d, hex(END_L))
check('l_count', len(INS_L) == 110, len(INS_L))
check('l_pad', PAD_L == 3, PAD_L)
check('l_ret0c', rd(0x6f564b3a, 3).hex() == 'c20c00', rd(0x6f564b3a, 3).hex())
_L_CALLS = [(a, call_target(a)) for (a, s, m, o) in INS_L if m == 'call']
check('l_dual_emit', [a for (a, t) in _L_CALLS if t == 0x6f570190] == [0x6f564ade, 0x6f564b16],
      [hex(a) for (a, t) in _L_CALLS if t == 0x6f570190])
check('l_4cc_query', rd(0x6f564a70, 8).hex() == '6a016a016a006a01', rd(0x6f564a70, 8).hex())
check('l_0xdd', rd(0x6f564a97, 5).hex() == 'b8dd000000', rd(0x6f564a97, 5).hex())
check('l_0x4c', rd(0x6f564b30, 5).hex() == 'b84c000000', rd(0x6f564b30, 5).hex())
check('l_pick_call', call_target(0x6f564b0e) == 0x6f587160, hex(call_target(0x6f564b0e)))
check('l_pick_env', rd(0x6f564af5, 20).hex() == '6a016a008b008945f88b45108b008945fc8d45fc', rd(0x6f564af5, 20).hex())
check('l_loop_cmp', rd(0x6f564ae7, 4).hex() == '463bf372', rd(0x6f564ae7, 4).hex())

INS_M, END_M, PAD_M = extent(0x6f564b80)
check('m_extent', END_M == 0x6f564c8a, hex(END_M))
check('m_count', len(INS_M) == 114, len(INS_M))
check('m_pad', PAD_M == 6, PAD_M)
check('m_ret4', rd(0x6f564c87, 3).hex() == 'c20400', rd(0x6f564c87, 3).hex())
check('m_vt308', rd(0x6f564b9d, 10).hex() == '8b068bceff9008030000', rd(0x6f564b9d, 10).hex())
check('m_0xdd_a', rd(0x6f564bac, 5).hex() == 'b8dd000000', rd(0x6f564bac, 5).hex())
check('m_0xdd_b', rd(0x6f564c7c, 5).hex() == 'b8dd000000', rd(0x6f564c7c, 5).hex())
check('m_vtb8_slot', rd(0x6f564bd0, 6).hex() == 'ff92b8000000', rd(0x6f564bd0, 6).hex())
_M_CALLS = [(a, call_target(a)) for (a, s, m, o) in INS_M if m == 'call']
check('m_dual_emit', [a for (a, t) in _M_CALLS if t == 0x6f570190] == [0x6f564c2f, 0x6f564c63],
      [hex(a) for (a, t) in _M_CALLS if t == 0x6f570190])

INS_N, END_N, PAD_N = extent(0x6f571400)
check('n_extent', END_N == 0x6f5714db, hex(END_N))
check('n_count', len(INS_N) == 96, len(INS_N))
check('n_pad', PAD_N == 5, PAD_N)
check('n_ret0c', rd(0x6f5714d8, 3).hex() == 'c20c00', rd(0x6f5714d8, 3).hex())
check('n_first_emit', rd(0x6f57140c, 12).hex() == '6a006a0153ff750c8bf956e8', rd(0x6f57140c, 12).hex())
check('n_emit1', call_target(0x6f571417) == 0x6f570190, hex(call_target(0x6f571417)))
check('n_vtd4', rd(0x6f571440, 9).hex() == '8b108bc8ff92d40000', rd(0x6f571440, 9).hex())
check('n_height_call', call_target(0x6f571452) == 0x6f634b40, hex(call_target(0x6f571452)))
check('n_h16_gate', rd(0x6f571459, 10).hex() == '8b451083b8fc01000010', rd(0x6f571459, 10).hex())
check('n_cmovl', rd(0x6f571468, 7).hex() == '3bd10f4cca8bd1', rd(0x6f571468, 7).hex())
check('n_vtdc_two', rd(0x6f571488, 6).hex() == 'ff90dc000000' and
      rd(0x6f5714ad, 6).hex() == 'ff90dc000000', 'vtdc pair')
check('n_negsbb', rd(0x6f5714ce, 6).hex() == 'f7d85f1bc05e', rd(0x6f5714ce, 6).hex())

INS_O, END_O, PAD_O = extent(0x6f4acf10)
check('o_extent', END_O == 0x6f4ad1df, hex(END_O))
check('o_count', len(INS_O) == 257, len(INS_O))
check('o_pad', PAD_O == 1, PAD_O)
check('o_station_env', rd(0x6f4acfba, 19).hex() ==
      '506a006a016a016a0156566a008d45d8505050', rd(0x6f4acfba, 19).hex())
check('o_station_call', call_target(0x6f4acfcd) == 0x6f3dc6a0, hex(call_target(0x6f4acfcd)))
check('o_ret_invert', rd(0x6f4acfd2, 8).hex() == '85c00f84fe010000', rd(0x6f4acfd2, 8).hex())
check('o_singleton', rd(0x6f4acfda, 6).hex() == '8b0d3842be6f', rd(0x6f4acfda, 6).hex())
check('o_area_chain', call_target(0x6f4acfa9) == 0x6f3f6920 and call_target(0x6f4acfb0) == 0x6f052f30,
      'area+f2i')

INS_P, END_P, PAD_P = extent(0x6f4af640)
check('p_extent', END_P == 0x6f4af922, hex(END_P))
check('p_count', len(INS_P) == 246, len(INS_P))
check('p_pad', PAD_P == 14, PAD_P)
check('p_ret8', rd(0x6f4af91f, 3).hex() == 'c20800', rd(0x6f4af91f, 3).hex())
check('p_pred_station', call_target(0x6f4af77b) == 0x6f359ff0, hex(call_target(0x6f4af77b)))
check('p_height_station', call_target(0x6f4af78b) == 0x6f634b40, hex(call_target(0x6f4af78b)))
check('p_flag_set', rd(0x6f4af797, 10).hex() == 'b901000000e89f10b8ff', rd(0x6f4af797, 10).hex())
check('p_flag_clr', rd(0x6f4af8ec, 9).hex() == '837de4005f740733c9', rd(0x6f4af8ec, 9).hex())
check('p_flag_clr_call', call_target(0x6f4af8f5) == 0x6f030840, hex(call_target(0x6f4af8f5)) )
check('p_pred_gate', rd(0x6f4af793, 4).hex() == '85f6740a', rd(0x6f4af793, 4).hex())
check('p_pred_store', rd(0x6f4af788, 3).hex() == '8975e4', rd(0x6f4af788, 3).hex())
check('p_0x41', rd(0x6f4af8df, 13).hex() == 'b941000000bb000000000f44d9', rd(0x6f4af8df, 13).hex())
check('p_wb_tail', rd(0x6f4af908, 22).hex() ==
      '8b4d088b45cc5e5b89018b4d0c8b45d0890133c08be5', rd(0x6f4af908, 22).hex())
check('p_rng_const', rd(0x6f4af724, 5).hex() == '680894b56f', rd(0x6f4af724, 5).hex())
check('p_bss_block', rd(0x6f4af7a6, 5).hex() == 'a34880be6f', rd(0x6f4af7a6, 5).hex())
check('p_bss_4c', rd(0x6f4af7bf, 5).hex() == 'a34c80be6f', rd(0x6f4af7bf, 5).hex())

# ---------------------------------------------------------------------------
# ⑪ R116：R113 caller 表勘误候选钉（站归属回扫）＋站→容器全谱
# ---------------------------------------------------------------------------
check('q_15stations', len(e8_callers(0x6f570190)) == 15, [hex(x) for x in e8_callers(0x6f570190)])
check('q_station_set', set(e8_callers(0x6f570190)) == set([
    0x6f49db2d, 0x6f4af3f7, 0x6f532247, 0x6f564ade, 0x6f564b16, 0x6f564c2f, 0x6f564c63,
    0x6f564d50, 0x6f56d7ba, 0x6f56fe25, 0x6f571417, 0x6f5714c9, 0x6f57dbd5, 0x6f56fffc,
    0x6f5c8bfe]), 'station set')
check('q_4af3f7_container', _cont(0x6f4af3f7) == 0x6f4af1b0, hex(_cont(0x6f4af3f7) or 0))
check('q_acfcd_container', _cont(0x6f4acfcd) == 0x6f4acf10, hex(_cont(0x6f4acfcd) or 0))
check('q_af640_trio', _cont(0x6f4af77b) == 0x6f4af640 and _cont(0x6f4af79c) == 0x6f4af640 and
      _cont(0x6f4af8f5) == 0x6f4af640, 'trio')
check('q_pred_4a1380', _cont(0x6f4a1380) == 0x6f4a12b0, hex(_cont(0x6f4a1380) or 0))
check('q_pred_528d6a', _cont(0x6f528d6a) == 0x6f528cb0, hex(_cont(0x6f528d6a) or 0))

# ---------------------------------------------------------------------------
# 摘要
# ---------------------------------------------------------------------------
SUM.append('RENDER-TAIL-EV render/worldrender 台账 w44 第 115–117 轮（R113 增补十四沿留①②消费）')
SUM.append('零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 REA job 零 crates')
SUM.append('Game.dll sha256 %s' % DLL_SHA)
SUM.append('PASS %d / FAIL %d' % (len(PASS), len(FAILS)))
SUM.append('')
if FAILS:
    for f in FAILS:
        SUM.append('FAIL ' + f)
else:
    SUM.append('ALL CHECKS PASS')

_digest_src = '\n'.join(SUM) + '\n'
_digest = hashlib.sha256(_digest_src.encode('utf-8')).hexdigest()
SUM.append('')
SUM.append('sha256(summary) = %s' % _digest)

mode = '--check' if '--check' in sys.argv else ('--write' if '--write' in sys.argv else '')
print('\n'.join(SUM))
if mode == '--write':
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write(_digest_src)
    print('written:', SUMMARY)
elif mode == '--check':
    with open(SUMMARY, 'r', encoding='utf-8', newline='') as fh:
        prev = fh.read()
    same = hashlib.sha256(prev.encode('utf-8')).hexdigest() == _digest
    print('check same =', same)
    if not same:
        sys.exit(1)
