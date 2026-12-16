#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx7_ev.py — RENDER-MTX7-EV 窗零桥探针（worldrender 台账 w44 第 133 轮）。

任务面＝第 131 轮（RENDER-MTX6-EV）沿留①（e0302 域件）：绑定器族九体
  {0x6f7753f0 BONE/0x6f7754a0 SEG5460/0x6f7755c0 LITE/0x6f775570 HELP/
   0x6f775310 ATCH/0x6f775850 PREM/0x6f7756f0 PRE2/0x6f775990 RIBB/
   0x6f775500 EVTS}＋绑定调用体 0x6f777080 体级转录（十体·空洞·零桥可闭）。

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 64–66）：
  - 事实 64 统一调用形＝九体 (ecx=动画对象·edx=绑定目标=[动画对象+0x44]·栈
    {record,BONE/ATCH=doc,index})；步长族补全 {BONE 0xac/ATCH 0x1c4 内嵌
    imul（其余七体遍历侧步进既档 R131）}；record 计算基 {BONE [doc+0x2618]/
    ATCH [doc+0x33e0]}；resolve 族域映射 {BONE+SEG5460→0x6f785cb0/ATCH→
    0x6f785c70/PRE2→0x6f785cf0/PREM→0x6f785d30/EVTS→0x6f785d70/HELP→
    0x6f785de0/LITE→0x6f785e20/RIBB→0x6f785e60·(ecx=绑定目标·edx=record)→
    结果对象}；共享挂载 0x6f775b60 九体统一 5 栈参 {结果,record,arg3,arg4,步长}
    (ecx=动画对象·edx=绑定目标)。
  - 事实 65 结果域写面＝BONE {+0xb1|=0x40（arg 位旗经 [doc+0x2200] 第十域
    {count 0x21fc/base 0x2200·步 0x60·场 +0x34} dword bit0 门）·+0xc4=
    byte([record+0xa8]) 或 0xff（[record+0xa4]==-1 cmove）}；SEG5460 {+0xc4=0xff
    恒}；ATCH {+0xe0=byte(链接 BONE 记录+0xa8) 或 0xff——+0x54 追链经 [doc+0x250c]
    记录数组·界门 (p-[doc+0x2618])<[doc+0x2614]*0xac·出界续追}；PRE2 {+0x1a4=
    [record+0x200] 恒写}；尾挂 0x6f7863a0 五体统一 3 栈参 {[结果+0xc4],
    &[record+尾场],步长}（尾场 {LITE 0x160/ATCH 0x1a8/PREM 0x250/PRE2 0x1e8/
    RIBB 0x14c}）。
  - 事实 66 轨挂载族与门＝[绑定目标+0x1c]==0 跳过全部轨挂载（LITE/PREM/PRE2/
    RIBB 全部＋EVTS 单挂）；条件门 [record+场]!=0；挂载形 {0x6f785ee0 4 栈参
    (结果,&[rec+0xa8],&[rec+0xc4],步长)｜其余 3 栈参 (结果,&[rec+场],步长)｜
    RIBB 0x6f786320 异形 2 栈参 (结果,&[rec+0x134]) 无步长}；轨场全图
    {LITE 0xa8+0xc0(对挂 0x6f785ee0)·0xe0→0x6f785f20·0x104→0x6f7860b0·
    0x120→0x6f785ea0·0x144→0x6f785ec0｜PREM 0xa4→0x6f786180·0xc0→0x6f7861c0·
    0xdc→0x6f785f80·0xf8→0x6f785f60·0x218→0x6f786200·0x234→0x6f786240｜
    PRE2 0x11c→0x6f786160·0xfc→0x6f7861a0·0xe0→0x6f785f40·0xa8→0x6f786220·
    0xc4→0x6f786260·0x154→0x6f7861e0·0x138→0x6f786280｜RIBB 0xa8→0x6f7862e0·
    0xc4→0x6f786300·0x134→0x6f786320·0x104→0x6f7862c0·0xe0→0x6f7862a0｜
    EVTS 0xa4→0x6f785fa0}；BIND 0x6f777080＝28B 薄跳板 {call 0x6f786580()
    无参取柄→0x6f7860d0(ecx=this·edx=柄·栈{index}) ret 4·eax 直穿}。
  - caller 谱复钉：九体 E8 各恰 1 站全∈FUN_6f776010（R131 事实 63 站址）；BIND
    E8 恰 1 {0x6f774e83∈FUN_6f774e40}；E9 全零；十目标 imm32 三节零命中。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用
扫描）；不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、
零 REA job。

运行：python -I evidence/parsers/probe_render_mtx7_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx7-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx7-ev/（recon1 dump 侦察）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx7-ev.txt')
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


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, nbytes=16384):
    off = va2off(entry)
    code = DATA[off:off + nbytes]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def expect_extent(entry, end, n, name):
    ins = disasm(entry)
    ok = len(ins) == n and entry + sum(i[1] for i in ins) == end
    check(name, ok, 'ins=%d end=0x%x (want n=%d end=0x%x)' % (len(ins), entry + sum(i[1] for i in ins), n, end))
    return ins


def expect_bytes(ins, addr, hexstr, name):
    row = [i for i in ins if i[0] == addr]
    ok = len(row) == 1 and row[0][4] == hexstr
    check(name, ok, row[0][4] if row else 'addr 0x%x not decoded' % addr)
    return row


def expect_ins(ins, addr, text, name):
    row = [i for i in ins if i[0] == addr]
    ok = len(row) == 1 and '%s %s' % (row[0][2], row[0][3]) == text
    check(name, ok, row[0][2] + ' ' + row[0][3] if row else 'addr 0x%x not decoded' % addr)


def expect_call(ins, addr, target, name):
    row = [i for i in ins if i[0] == addr]
    ok = len(row) == 1 and row[0][2] == 'call' and row[0][3] == '0x%x' % target
    check(name, ok, row[0][2] + ' ' + row[0][3] if row else 'addr 0x%x not decoded' % addr)


TEXT_VA, TEXT_VSIZE, TEXT_RAW, TEXT_RS = SECS[0][1], SECS[0][2], SECS[0][3], SECS[0][4]
TEXT = DATA[TEXT_RAW:TEXT_RAW + min(TEXT_VSIZE, TEXT_RS)]
RDATA_VA, RDATA_VSIZE, RDATA_RAW, RDATA_RS = SECS[1][1], SECS[1][2], SECS[1][3], SECS[1][4]
RDATA = DATA[RDATA_RAW:RDATA_RAW + min(RDATA_VSIZE, RDATA_RS)]
DSEC_VA, DSEC_VSIZE, DSEC_RAW, DSEC_RS = SECS[2][1], SECS[2][2], SECS[2][3], SECS[2][4]
DSEC = DATA[DSEC_RAW:DSEC_RAW + min(DSEC_VSIZE, DSEC_RS)]


def scan_rel32(target):
    hits = []
    for op in (b'\xe8', b'\xe9'):
        i = 0
        while True:
            j = TEXT.find(op, i)
            if j < 0 or j + 5 > len(TEXT):
                break
            rel = struct.unpack_from('<i', TEXT, j + 1)[0]
            frm = TEXT_VA + j
            if frm + 5 + rel == target:
                hits.append((frm, op[:1].hex()))
            i = j + 1
    return hits


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for buf, sva in ((TEXT, TEXT_VA), (RDATA, RDATA_VA), (DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append(sva + j)
            j = buf.find(pat, j + 1)
    return out


# ---------------------------------------------------------------- S1 BONE
ins = expect_extent(0x6f7753f0, 0x6f77549f, 60, 'S1_bone_extent')
expect_ins(ins, 0x6f7753f6, 'mov eax, dword ptr [ebp + 8]', 'S1_bone_doc_arg')
expect_bytes(ins, 0x6f7753fc, '697d0cac000000', 'S1_bone_imul_stride_0xac')
expect_ins(ins, 0x6f775403, 'mov esi, edx', 'S1_bone_target_edx')
expect_ins(ins, 0x6f77540b, 'add edi, dword ptr [eax + 0x2618]', 'S1_bone_base_2618')
expect_ins(ins, 0x6f775411, 'mov ebx, dword ptr [edi + 0xa8]', 'S1_bone_rec_a8')
expect_ins(ins, 0x6f775417, 'cmp ebx, -1', 'S1_bone_a8_sentry')
expect_ins(ins, 0x6f775425, 'mov eax, dword ptr [eax + 0x2200]', 'S1_bone_domain_2200_base')
expect_ins(ins, 0x6f77542b, 'lea ecx, [ebx + ebx*2]', 'S1_bone_lea_x3')
expect_ins(ins, 0x6f77542e, 'shl ecx, 5', 'S1_bone_shl5_stride60')
expect_ins(ins, 0x6f775431, 'mov eax, dword ptr [eax + ecx + 0x34]', 'S1_bone_field_34')
expect_ins(ins, 0x6f775435, 'mov dword ptr [ebp + 0xc], eax', 'S1_bone_flag_local')
expect_ins(ins, 0x6f775438, 'mov edx, edi', 'S1_bone_resolve_edx_rec')
expect_ins(ins, 0x6f77543a, 'mov ecx, esi', 'S1_bone_resolve_ecx_target')
expect_call(ins, 0x6f77543c, 0x6f785cb0, 'S1_bone_resolve_call')
expect_ins(ins, 0x6f775447, 'push dword ptr [ebp + 0x18]', 'S1_bone_attach_arg_stride')
expect_ins(ins, 0x6f77544a, 'mov edx, dword ptr [ebp - 4]', 'S1_bone_attach_edx_target')
expect_ins(ins, 0x6f775450, 'mov ecx, dword ptr [ebp - 8]', 'S1_bone_attach_ecx_anim')
expect_ins(ins, 0x6f775456, 'push edi', 'S1_bone_attach_arg_rec')
expect_ins(ins, 0x6f775457, 'push esi', 'S1_bone_attach_arg_result')
expect_call(ins, 0x6f775458, 0x6f775b60, 'S1_bone_attach_call')
expect_ins(ins, 0x6f775461, 'test byte ptr [ebp + 0xc], 1', 'S1_bone_flag_bit0_gate')
expect_bytes(ins, 0x6f775467, '808eb100000040', 'S1_bone_or_b1_40')
expect_ins(ins, 0x6f77546e, 'cmp dword ptr [edi + 0xa4], -1', 'S1_bone_a4_sentry')
expect_ins(ins, 0x6f77547a, 'movzx eax, bl', 'S1_bone_movzx_bl')
expect_ins(ins, 0x6f77547d, 'cmove eax, ecx', 'S1_bone_cmove_ff')
expect_bytes(ins, 0x6f775481, '8886c4000000', 'S1_bone_write_c4')
expect_ins(ins, 0x6f775487, 'mov eax, 1', 'S1_bone_success')
expect_ins(ins, 0x6f775491, 'ret 0x14', 'S1_bone_ret14')
expect_ins(ins, 0x6f77549c, 'ret 0x14', 'S1_bone_fail_ret14')

# ------------------------------------------------------------ S2 SEG5460
ins = expect_extent(0x6f7754a0, 0x6f7754f4, 36, 'S2_seg_extent')
expect_ins(ins, 0x6f7754a6, 'mov edi, edx', 'S2_seg_target_edx')
expect_ins(ins, 0x6f7754ab, 'mov edx, dword ptr [ebp + 8]', 'S2_seg_rec_arg')
expect_call(ins, 0x6f7754b0, 0x6f785cb0, 'S2_seg_resolve_call')
expect_ins(ins, 0x6f7754c9, 'push dword ptr [ebp + 8]', 'S2_seg_attach_arg_rec')
expect_ins(ins, 0x6f7754cc, 'push esi', 'S2_seg_attach_arg_result')
expect_call(ins, 0x6f7754cd, 0x6f775b60, 'S2_seg_attach_call')
expect_bytes(ins, 0x6f7754d7, 'c686c4000000ff', 'S2_seg_c4_ff')
expect_ins(ins, 0x6f7754e7, 'ret 0x10', 'S2_seg_ret10')
expect_ins(ins, 0x6f7754f1, 'ret 0x10', 'S2_seg_fail_ret10')

# ---------------------------------------------------------------- S3 LITE
ins = expect_extent(0x6f7755c0, 0x6f7756e3, 98, 'S3_lite_extent')
expect_ins(ins, 0x6f7755c6, 'mov esi, dword ptr [ebp + 8]', 'S3_lite_rec_arg')
expect_call(ins, 0x6f7755d3, 0x6f785e20, 'S3_lite_resolve_call')
expect_call(ins, 0x6f7755f2, 0x6f775b60, 'S3_lite_attach_call')
expect_ins(ins, 0x6f7755ff, 'cmp dword ptr [edi + 0x1c], 0', 'S3_lite_gate_target_1c')
expect_ins(ins, 0x6f775609, 'cmp dword ptr [esi + 0xac], 0', 'S3_lite_pair_gate_a8')
expect_ins(ins, 0x6f775612, 'cmp dword ptr [esi + 0xc8], 0', 'S3_lite_pair_gate_c4')
expect_ins(ins, 0x6f775621, 'lea eax, [esi + 0xc4]', 'S3_lite_pair_arg_c4')
expect_ins(ins, 0x6f775628, 'lea eax, [esi + 0xa8]', 'S3_lite_pair_arg_a8')
expect_call(ins, 0x6f775632, 0x6f785ee0, 'S3_lite_pair_call')
expect_ins(ins, 0x6f775637, 'cmp dword ptr [esi + 0xe4], 0', 'S3_lite_g_e0')
expect_call(ins, 0x6f775650, 0x6f785f20, 'S3_lite_t_e0_call')
expect_ins(ins, 0x6f775655, 'cmp dword ptr [esi + 0x108], 0', 'S3_lite_g_104')
expect_call(ins, 0x6f77566e, 0x6f7860b0, 'S3_lite_t_104_call')
expect_ins(ins, 0x6f775673, 'cmp dword ptr [esi + 0x124], 0', 'S3_lite_g_120')
expect_call(ins, 0x6f77568c, 0x6f785ea0, 'S3_lite_t_120_call')
expect_ins(ins, 0x6f775691, 'cmp dword ptr [esi + 0x148], 0', 'S3_lite_g_144')
expect_call(ins, 0x6f7756aa, 0x6f785ec0, 'S3_lite_t_144_call')
expect_ins(ins, 0x6f7756b2, 'lea eax, [esi + 0x160]', 'S3_lite_tail_rec_160')
expect_ins(ins, 0x6f7756ba, 'lea ecx, [ebx + 0xc4]', 'S3_lite_tail_res_c4')
expect_call(ins, 0x6f7756c5, 0x6f7863a0, 'S3_lite_tail_call')
expect_ins(ins, 0x6f7756d5, 'ret 0x10', 'S3_lite_ret10')
expect_ins(ins, 0x6f7756e0, 'ret 0x10', 'S3_lite_fail_ret10')

# ---------------------------------------------------------------- S4 HELP
ins = expect_extent(0x6f775570, 0x6f7755b4, 31, 'S4_help_extent')
expect_ins(ins, 0x6f775575, 'mov esi, edx', 'S4_help_target_edx')
expect_ins(ins, 0x6f775577, 'mov ebx, ecx', 'S4_help_anim_ecx')
expect_call(ins, 0x6f77557e, 0x6f785de0, 'S4_help_resolve_call')
expect_ins(ins, 0x6f775597, 'push eax', 'S4_help_attach_arg_result')
expect_call(ins, 0x6f775598, 0x6f775b60, 'S4_help_attach_call')
expect_ins(ins, 0x6f7755a9, 'ret 0x10', 'S4_help_ret10')
expect_ins(ins, 0x6f7755b1, 'ret 0x10', 'S4_help_fail_ret10')

# ---------------------------------------------------------------- S5 ATCH
ins = expect_extent(0x6f775310, 0x6f7753eb, 74, 'S5_atch_extent')
expect_bytes(ins, 0x6f775318, '69750cc4010000', 'S5_atch_imul_stride_0x1c4')
expect_ins(ins, 0x6f775322, 'mov edi, dword ptr [ebp + 8]', 'S5_atch_doc_arg')
expect_ins(ins, 0x6f77532d, 'add esi, dword ptr [edi + 0x33e0]', 'S5_atch_base_33e0')
expect_call(ins, 0x6f775335, 0x6f785c70, 'S5_atch_resolve_call')
expect_call(ins, 0x6f775355, 0x6f775b60, 'S5_atch_attach_call')
expect_ins(ins, 0x6f775368, 'lea eax, [esi + 0x1a8]', 'S5_atch_tail_rec_1a8')
expect_ins(ins, 0x6f77536e, 'lea ecx, [ebx + 0xc4]', 'S5_atch_tail_res_c4')
expect_call(ins, 0x6f775379, 0x6f7863a0, 'S5_atch_tail_call')
expect_ins(ins, 0x6f775380, 'mov eax, dword ptr [esi + 0x54]', 'S5_atch_chase_read54')
expect_ins(ins, 0x6f775383, 'cmp eax, -1', 'S5_atch_chase_sentry')
expect_ins(ins, 0x6f775388, 'mov esi, dword ptr [edi + 0x250c]', 'S5_atch_chase_recs_250c')
expect_ins(ins, 0x6f77538e, 'mov esi, dword ptr [esi + eax*4]', 'S5_atch_chase_index')
expect_bytes(ins, 0x6f775393, '698714260000ac000000', 'S5_atch_bounds_imul_0xac')
expect_ins(ins, 0x6f77539d, 'sub ecx, dword ptr [edi + 0x2618]', 'S5_atch_bounds_sub_base')
expect_ins(ins, 0x6f7753a5, 'jae 0x6f775380', 'S5_atch_bounds_retry')
expect_ins(ins, 0x6f7753a7, 'cmp dword ptr [esi + 0xa4], -1', 'S5_atch_linked_a4')
expect_ins(ins, 0x6f7753b1, 'or al, 0xff', 'S5_atch_or_ff')
expect_ins(ins, 0x6f7753c6, 'mov al, byte ptr [esi + 0xa8]', 'S5_atch_linked_a8')
expect_bytes(ins, 0x6f7753cc, '8883e0000000', 'S5_atch_write_e0')
expect_ins(ins, 0x6f7753c3, 'ret 0x14', 'S5_atch_ret14')
expect_ins(ins, 0x6f7753e8, 'ret 0x14', 'S5_atch_fail_ret14')

# ---------------------------------------------------------------- S6 PREM
ins = expect_extent(0x6f775850, 0x6f775981, 103, 'S6_prem_extent')
expect_call(ins, 0x6f775863, 0x6f785d30, 'S6_prem_resolve_call')
expect_call(ins, 0x6f775882, 0x6f775b60, 'S6_prem_attach_call')
expect_ins(ins, 0x6f77588f, 'cmp dword ptr [edi + 0x1c], 0', 'S6_prem_gate_target_1c')
expect_call(ins, 0x6f7758b2, 0x6f786180, 'S6_prem_t_a4_call')
expect_call(ins, 0x6f7758d0, 0x6f7861c0, 'S6_prem_t_c0_call')
expect_call(ins, 0x6f7758ee, 0x6f785f80, 'S6_prem_t_dc_call')
expect_call(ins, 0x6f77590c, 0x6f785f60, 'S6_prem_t_f8_call')
expect_call(ins, 0x6f77592a, 0x6f786200, 'S6_prem_t_218_call')
expect_call(ins, 0x6f775948, 0x6f786240, 'S6_prem_t_234_call')
expect_ins(ins, 0x6f775950, 'lea eax, [esi + 0x250]', 'S6_prem_tail_rec_250')
expect_call(ins, 0x6f775963, 0x6f7863a0, 'S6_prem_tail_call')
expect_ins(ins, 0x6f775973, 'ret 0x10', 'S6_prem_ret10')
expect_ins(ins, 0x6f77597e, 'ret 0x10', 'S6_prem_fail_ret10')

# ---------------------------------------------------------------- S7 PRE2
ins = expect_extent(0x6f7756f0, 0x6f77584b, 114, 'S7_pre2_extent')
expect_call(ins, 0x6f775703, 0x6f785cf0, 'S7_pre2_resolve_call')
expect_call(ins, 0x6f775722, 0x6f775b60, 'S7_pre2_attach_call')
expect_ins(ins, 0x6f77572f, 'cmp dword ptr [edi + 0x1c], 0', 'S7_pre2_gate_target_1c')
expect_call(ins, 0x6f775752, 0x6f786160, 'S7_pre2_t_11c_call')
expect_call(ins, 0x6f775770, 0x6f7861a0, 'S7_pre2_t_fc_call')
expect_call(ins, 0x6f77578e, 0x6f785f40, 'S7_pre2_t_e0_call')
expect_call(ins, 0x6f7757ac, 0x6f786220, 'S7_pre2_t_a8_call')
expect_call(ins, 0x6f7757ca, 0x6f786260, 'S7_pre2_t_c4_call')
expect_call(ins, 0x6f7757e8, 0x6f7861e0, 'S7_pre2_t_154_call')
expect_call(ins, 0x6f775806, 0x6f786280, 'S7_pre2_t_138_call')
expect_ins(ins, 0x6f77580b, 'mov eax, dword ptr [esi + 0x200]', 'S7_pre2_read_200')
expect_bytes(ins, 0x6f77581a, '8983a4010000', 'S7_pre2_write_1a4')
expect_ins(ins, 0x6f775822, 'lea eax, [esi + 0x1e8]', 'S7_pre2_tail_rec_1e8')
expect_call(ins, 0x6f77582d, 0x6f7863a0, 'S7_pre2_tail_call')
expect_ins(ins, 0x6f77583d, 'ret 0x10', 'S7_pre2_ret10')
expect_ins(ins, 0x6f775848, 'ret 0x10', 'S7_pre2_fail_ret10')

# ---------------------------------------------------------------- S8 RIBB
ins = expect_extent(0x6f775990, 0x6f775aa0, 93, 'S8_ribb_extent')
expect_call(ins, 0x6f7759a3, 0x6f785e60, 'S8_ribb_resolve_call')
expect_call(ins, 0x6f7759c2, 0x6f775b60, 'S8_ribb_attach_call')
expect_ins(ins, 0x6f7759cf, 'cmp dword ptr [edi + 0x1c], 0', 'S8_ribb_gate_target_1c')
expect_call(ins, 0x6f7759f2, 0x6f7862e0, 'S8_ribb_t_a8_call')
expect_call(ins, 0x6f775a10, 0x6f786300, 'S8_ribb_t_c4_call')
expect_ins(ins, 0x6f775a15, 'cmp dword ptr [esi + 0x138], 0', 'S8_ribb_g_134')
expect_ins(ins, 0x6f775a21, 'lea eax, [esi + 0x134]', 'S8_ribb_t_134_rec')
expect_ins(ins, 0x6f775a28, 'push ebx', 'S8_ribb_t_134_arg_result')
expect_ins(ins, 0x6f775a2b, 'call 0x6f786320', 'S8_ribb_t_134_call')
expect_call(ins, 0x6f775a49, 0x6f7862c0, 'S8_ribb_t_104_call')
expect_call(ins, 0x6f775a67, 0x6f7862a0, 'S8_ribb_t_e0_call')
expect_ins(ins, 0x6f775a6f, 'lea eax, [esi + 0x14c]', 'S8_ribb_tail_rec_14c')
expect_call(ins, 0x6f775a82, 0x6f7863a0, 'S8_ribb_tail_call')
expect_ins(ins, 0x6f775a92, 'ret 0x10', 'S8_ribb_ret10')
expect_ins(ins, 0x6f775a9d, 'ret 0x10', 'S8_ribb_fail_ret10')

# S8 异形佐证：0x6f786320 站前无 push [ebp+0x14]（步长缺位＝2 栈参形）
stk = [i for i in ins if i[0] in range(0x6f775a1e, 0x6f775a2c)]
check('S8_ribb_t134_no_stride_push',
      not any('ebp + 0x14' in i[3] for i in stk),
      'unexpected stride push: %s' % [i[3] for i in stk])

# ---------------------------------------------------------------- S9 EVTS
ins = expect_extent(0x6f775500, 0x6f775568, 47, 'S9_evts_extent')
expect_ins(ins, 0x6f775506, 'mov esi, edx', 'S9_evts_target_edx')
expect_ins(ins, 0x6f77550c, 'mov edi, dword ptr [ebp + 8]', 'S9_evts_rec_arg')
expect_call(ins, 0x6f775513, 0x6f785d70, 'S9_evts_resolve_call')
expect_call(ins, 0x6f77552e, 0x6f775b60, 'S9_evts_attach_call')
expect_ins(ins, 0x6f775537, 'cmp dword ptr [esi + 0x1c], 0', 'S9_evts_gate_target_1c')
expect_ins(ins, 0x6f775540, 'lea eax, [edi + 0xa4]', 'S9_evts_t_a4_rec')
expect_call(ins, 0x6f77554a, 0x6f785fa0, 'S9_evts_t_a4_call')
expect_ins(ins, 0x6f77555a, 'ret 0x10', 'S9_evts_ret10')
expect_ins(ins, 0x6f775565, 'ret 0x10', 'S9_evts_fail_ret10')

# ---------------------------------------------------------------- S10 BIND
ins = expect_extent(0x6f777080, 0x6f77709c, 12, 'S10_bind_extent')
expect_ins(ins, 0x6f777084, 'mov esi, ecx', 'S10_bind_this_ecx')
expect_call(ins, 0x6f777086, 0x6f786580, 'S10_bind_getter_call')
expect_ins(ins, 0x6f77708b, 'push dword ptr [ebp + 8]', 'S10_bind_arg_index')
expect_ins(ins, 0x6f77708e, 'mov edx, eax', 'S10_bind_edx_handle')
expect_ins(ins, 0x6f777090, 'mov ecx, esi', 'S10_bind_ecx_this')
expect_call(ins, 0x6f777092, 0x6f7860d0, 'S10_bind_apply_call')
expect_ins(ins, 0x6f777099, 'ret 4', 'S10_bind_ret4')

# ------------------------------------------------------- S11 caller census
CENSUS = [
    (0x6f7753f0, 0x6f77604b), (0x6f7754a0, 0x6f77609f),
    (0x6f7755c0, 0x6f7760fc), (0x6f775570, 0x6f776155),
    (0x6f775310, 0x6f77619f), (0x6f775850, 0x6f7761e5),
    (0x6f7756f0, 0x6f776238), (0x6f775990, 0x6f77628b),
    (0x6f775500, 0x6f7762d6), (0x6f777080, 0x6f774e83),
]
for tgt, site in CENSUS:
    hits = scan_rel32(tgt)
    e8 = [f for (f, op) in hits if op == 'e8']
    e9 = [f for (f, op) in hits if op == 'e9']
    check('S11_e8_0x%x' % tgt, e8 == [site], 'hits=%s' % ['0x%x' % f for f in e8])
    check('S11_e9_0x%x' % tgt, e9 == [], 'hits=%s' % ['0x%x' % f for f in e9])
    imm = scan_imm32(tgt)
    check('S11_imm32_0x%x' % tgt, imm == [], 'hits=%s' % ['0x%x' % a for a in imm])

# ------------------------------------------------------ S12 boundary pins
BOUNDS = [
    ('S12_gap_atch_bone', 0x6f7753eb, 0x6f7753f0),
    ('S12_gap_bone_seg', 0x6f77549f, 0x6f7754a0),
    ('S12_gap_seg_evts', 0x6f7754f4, 0x6f775500),
    ('S12_gap_evts_help', 0x6f775568, 0x6f775570),
    ('S12_gap_help_lite', 0x6f7755b4, 0x6f7755c0),
    ('S12_gap_lite_pre2', 0x6f7756e3, 0x6f7756f0),
    ('S12_gap_pre2_prem', 0x6f77584b, 0x6f775850),
    ('S12_gap_prem_ribb', 0x6f775981, 0x6f775990),
]
for name, a, b in BOUNDS:
    raw = rd(a, b - a)
    check(name, raw == b'\xcc' * (b - a), raw.hex())

tail = rd(0x6f77709c, 16)
check('S12_bind_tail_pad', tail[:4] == b'\xcc' * 4, tail.hex())
check('S12_bind_next_prologue', tail[4:] == bytes.fromhex('8bd1568b3285f674298b4a04'),
      tail[4:].hex())

# --------------------------------------------------------------- summary
SUM.append('probe_render_mtx7_ev.py — RENDER-MTX7-EV 零桥探针（w44 第 133 轮）')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 BONE 0x6f7753f0 60insns ret0x14 stride0xac base2618 resolve6f785cb0 '
           'attach6f775b60 +0xb1|=40 +0xc4=a8/a4gate dom2200{x3<<5 +0x34}')
SUM.append('S2 SEG5460 0x6f7754a0 36insns ret0x10 resolve6f785cb0 attach6f775b60 +0xc4=ff')
SUM.append('S3 LITE 0x6f7755c0 98insns ret0x10 resolve6f785e20 attach6f775b60 '
           'gate[target+1c] tracks{ee0 pair a8+c4|f20 e0|60b0 104|ea0 120|ec0 144} tail63a0 rec+160')
SUM.append('S4 HELP 0x6f775570 31insns ret0x10 resolve6f785de0 attach6f775b60 no-write')
SUM.append('S5 ATCH 0x6f775310 74insns ret0x14 stride0x1c4 base33e0 resolve6f785c70 '
           'attach6f775b60 tail63a0 rec+1a8 chase54{250c|2618|2614*ac} +0xe0=a8/ff')
SUM.append('S6 PREM 0x6f775850 103insns ret0x10 resolve6f785d30 attach6f775b60 '
           'tracks{6180 a4|61c0 c0|5f80 dc|5f60 f8|6200 218|6240 234} tail63a0 rec+250')
SUM.append('S7 PRE2 0x6f7756f0 114insns ret0x10 resolve6f785cf0 attach6f775b60 '
           'tracks{6160 11c|61a0 fc|5f40 e0|6220 a8|6260 c4|61e0 154|6280 138} '
           '+1a4=[rec+200] tail63a0 rec+1e8')
SUM.append('S8 RIBB 0x6f775990 93insns ret0x10 resolve6f785e60 attach6f775b60 '
           'tracks{62e0 a8|6300 c4|6320 134 2arg|62c0 104|62a0 e0} tail63a0 rec+14c')
SUM.append('S9 EVTS 0x6f775500 47insns ret0x10 resolve6f785d70 attach6f775b60 '
           'gate[target+1c] 5fa0 rec+a4')
SUM.append('S10 BIND 0x6f777080 12insns ret4 thunk 6f786580() -> 6f7860d0(this,h,idx)')
SUM.append('S11 census 10 targets e8x1 e9x0 imm32x0')
SUM.append('S12 cc-gap boundaries + BIND tail pad 4cc next 8bd1568b32')
SUM.append('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))

text = '\n'.join(SUM) + '\n'
digest = hashlib.sha256(text.encode('utf-8')).hexdigest()

if '--write' in sys.argv:
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('summary written sha256 %s' % digest)
elif '--check' in sys.argv:
    d2 = hashlib.sha256(open(SUMMARY, 'rb').read()).hexdigest()
    check('summary_hash', d2 == digest, 'cur %s want %s' % (d2, digest))

print('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))
for f_ in FAILS:
    print('FAIL: %s' % f_)

sys.exit(0 if not FAILS else 1)
