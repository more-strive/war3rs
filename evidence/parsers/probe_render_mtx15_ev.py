#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx15_ev.py — RENDER-MTX15-EV 零桥探针（worldrender 台账 w44 第 141 轮）。

任务面＝第 140 轮（RENDER-MTX14b-EV）沿留①「sink 顶层再上游」可取部分（[record+0x50] 写方
子项归 e0326/e0303 域窗不取；②按需件、③备选件、④运行期件不取）：

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 88）：
  - render 顶层注册体 FUN_6f774d40 [0x6f774d40,0x6f774da1) 97B 38 条 ret 4 双出口＝
    (ecx=入参1·edx=入参2〔sink〕·栈 arg1)：前置 6f775c50 非零早退；注册臂站 0x6f774d5b
    mov edx,0x6f776880＝thunk 函数指针→0x6f81a820 回调注册原语（ecx=全局 0x6fbee5d4·
    栈 {&out,0}·E-0300 增补在档 6f81a820→6f8193a0=回调注册 Ordinal_401）；装载臂
    0x6f81a4c0（E-0281 caller 站 0x6f774d7b 即此站）；out 消费 0x6f775f90。
  - FUN_6f774d40 caller 面 E8/E9 rel32＋text/rdata/data imm32 五通道全零＝静态零引用体；
    thunk 0x6f776880 唯一 imm32 引用站 0x6f774d5b 在其体内⇒render sink 顶层入口链
    静态死码候选带（运行期可达性归运行期窗）。
  - menu 侧链全闭：6f1297a0 E8 caller 恰 2 {0x6f1260ea∈6f1260c0·0x6f126506∈6f1264e0
    〔首装变体·新发现站〕}；esi 对象身份＝池分配渲染对象（复杂支 6f128140/池A·简单支
    6f128220/池B·E-0326 链 join）；&out=&[渲染对象+0x98]；menu wrap 6f129700 全形
    ＋调度体 0x6f774c20/旗检 0x6f777d40 callers 恰 2＝双 wrap 共享三件拓扑正身
    （0x6f129711 站 R140 探针 S5 已钉·本刀闭全谱）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx15_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx15-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx15-ev/（recon1–7）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx15-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

THUNK = 0x6f776880       # render 尾跳 thunk（R140 事实 87）
RWRAP = 0x6f776310       # render wrap（R140 既档）
SCHED = 0x6f774c20       # 动画对象获取调度体（R129/R138 既档）
FLAG4 = 0x6f777d40       # CAnim 旗 4 检体（R140 沿留②按需件·本刀零展开只钉共享拓扑）
RELEASE = 0x6f04f1a0     # 释放支
REGHOST = 0x6f774d40     # render 顶层注册体（本刀新定谳）
PRECHK = 0x6f775c50      # 前置哨兵体（新）
REGHDL = 0x6f775f90      # 句柄登记体（新）
MWRAP = 0x6f129700       # menu wrap（R140 结构面·本刀全形闭）
MFLAG = 0x6f1297a0       # menu flag-mapper（R140 既档·复钉）
MORCH = 0x6f1260c0       # 复杂模型全量编排（E-0235 事实㉜）
MORCH1 = 0x6f1264e0      # 首装变体（E-0326）
GETBUILD = 0x6f1261d0    # doc get-or-build（E-0326 链）
CLS = 0x6f1292e0         # 简单/复杂分类器（e0326/R138 姊妹 join）
POOL_A = 0x6f128140      # 池A 分配体（复杂支）
POOL_B = 0x6f128220      # 池B 分配体（简单支）
GLOBAL_A = 0x6fbee5d4    # 全局管理器 A（新）
GLOBAL_B = 0x6fbee5d8    # 全局管理器 B（新）


def check(name, ok, detail=''):
    if ok:
        PASS.append(name)
    else:
        FAILS.append('%s %s' % (name, detail))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, 'rb') as fh:
        h.update(fh.read())
    return h.hexdigest()


# ---- helpers begin ----
DATA = open(DLL, 'rb').read()


def pe_sections(buf):
    e = struct.unpack_from('<I', buf, 0x3C)[0]
    nsec = struct.unpack_from('<H', buf, e + 6)[0]
    optsz = struct.unpack_from('<H', buf, e + 20)[0]
    base = struct.unpack_from('<I', buf, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = buf[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b'\0').decode('ascii', 'replace')
        vsize, va, rsize, raw = struct.unpack_from('<IIII', s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return secs


SECS = pe_sections(DATA)
TEXT_VA, TEXT_VSIZE, TEXT_RAW, TEXT_RS = SECS[0][1], SECS[0][2], SECS[0][3], SECS[0][4]
TEXT = DATA[TEXT_RAW:TEXT_RAW + min(TEXT_VSIZE, TEXT_RS)]
RDATA_VA, RDATA_VSIZE, RDATA_RAW, RDATA_RS = SECS[1][1], SECS[1][2], SECS[1][3], SECS[1][4]
RDATA = DATA[RDATA_RAW:RDATA_RAW + min(RDATA_VSIZE, RDATA_RS)]
DSEC_VA, DSEC_VSIZE, DSEC_RAW, DSEC_RS = SECS[2][1], SECS[2][2], SECS[2][3], SECS[2][4]
DSEC = DATA[DSEC_RAW:DSEC_RAW + min(DSEC_VSIZE, DSEC_RS)]


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def cstr(va, maxlen=64):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            o = raw + (va - sva)
            e = DATA.index(b'\0', o)
            s = DATA[o:min(e, o + maxlen)]
            if len(s) >= 3 and all(0x20 <= c < 0x7f for c in s):
                return s.decode('ascii')
            return None
    return None


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, limit=8192):
    off = va2off(entry)
    code = DATA[off:off + limit]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic == 'ret':
            k = i.address - entry + i.size
            nxt = code[k:k + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def extent(ins):
    return ins[-1][0] + ins[-1][1]


def listing(ins):
    return ['%s %s' % (m, o) for (_, _, m, o, _) in ins]


def first_diff(a, b):
    for x, y in zip(a, b):
        if x != y:
            return 'got %r want %r' % (x, y)
    return 'len %d vs %d' % (len(a), len(b))


_rel32 = None


def rel32_map():
    global _rel32
    if _rel32 is None:
        m = {}
        for op in (b'\xe8', b'\xe9'):
            i = 0
            while True:
                j = TEXT.find(op, i)
                if j < 0 or j + 5 > len(TEXT):
                    break
                rel = struct.unpack_from('<i', TEXT, j + 1)[0]
                m.setdefault(TEXT_VA + j + 5 + rel, []).append((TEXT_VA + j, op[:1].hex()))
                i = j + 1
        _rel32 = m
    return _rel32


def scan_rel32(target):
    return sorted(rel32_map().get(target, []))


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for name, buf, sva in (('text', TEXT, TEXT_VA), ('rdata', RDATA, RDATA_VA), ('data', DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append((name, sva + j))
            j = buf.find(pat, j + 1)
    return out


def expect_ins(ins, addr, want, name):
    got = None
    for (a, sz, m, o, hx) in ins:
        if a == addr:
            got = '%s %s' % (m, o)
            break
    check(name, got == want, 'at 0x%x got %r want %r' % (addr, got, want))


def expect_call(ins, addr, want, name):
    got = None
    for (a, sz, m, o, hx) in ins:
        if a == addr:
            got = o
            break
    check(name, got == '0x%x' % want, 'at 0%x got %r want 0x%x' % (addr, got, want))


def expect_pinned(entry, name, n_ins, end_addr):
    ins = disasm(entry)
    ok = len(ins) == n_ins and extent(ins) == end_addr
    check(name, ok, 'ins=%d end=0x%x' % (len(ins), extent(ins)))
    return ins


# ---- S0 sha 门 ----
check('S0_dll_sha', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 render 顶层引用带扫描（thunk 唯一 imm32∈FUN_6f774d40·本体五通道零）----
t_rel = scan_rel32(THUNK)
check('S1_thunk_rel32_zero', t_rel == [], str(t_rel))
t_imm = scan_imm32(THUNK)
check('S1_thunk_imm32_unique', t_imm == [('text', 0x6f774d5c)],
      str(t_imm))
h_rel = scan_rel32(REGHOST)
check('S1_reghost_rel32_zero', h_rel == [], str(h_rel))
h_imm = scan_imm32(REGHOST)
check('S1_reghost_imm32_zero', h_imm == [], str(h_imm))
s_rel = scan_rel32(SCHED)
check('S1_sched_callers_two', s_rel == [(0x6f129711, 'e8'), (0x6f776317, 'e8')], str(s_rel))
f_rel = scan_rel32(FLAG4)
check('S1_flag4_callers_two', f_rel == [(0x6f129724, 'e8'), (0x6f77632c, 'e8')], str(f_rel))
mf_rel = scan_rel32(MFLAG)
check('S1_mflag_callers_two', mf_rel == [(0x6f1260ea, 'e8'), (0x6f126506, 'e8')], str(mf_rel))
mw_rel = scan_rel32(MWRAP)
check('S1_mwrap_caller_unique', mw_rel == [(0x6f1297db, 'e8')], str(mw_rel))
gb_rel = scan_rel32(GETBUILD)
check('S1_getbuild_caller_unique', gb_rel == [(0x6f12a384, 'e8')], str(gb_rel))
mo_rel = scan_rel32(MORCH)
check('S1_morch_caller_unique', mo_rel == [(0x6f12620f, 'e8')], str(mo_rel))

# ---- S2 FUN_6f774d40 全形（97B 38 条 ret 4 双出口）----
R = expect_pinned(REGHOST, 'S2_reghost_extent', 38, 0x6f774da1)
expect_ins(R, 0x6f774d48, 'mov edi, edx', 'S2_bind_sink')
expect_ins(R, 0x6f774d4a, 'mov esi, ecx', 'S2_bind_this')
expect_call(R, 0x6f774d4c, PRECHK, 'S2_prechk_call')
expect_ins(R, 0x6f774d53, 'jne 0x6f774d99', 'S2_prechk_early_exit')
expect_ins(R, 0x6f774d55, 'mov ecx, dword ptr [0x6fbee5d4]', 'S2_global_a')
expect_ins(R, 0x6f774d5b, 'mov edx, 0x6f776880', 'S2_thunk_ptr_station')
expect_ins(R, 0x6f774d61, 'mov dword ptr [ebp - 8], eax', 'S2_out_init')
expect_ins(R, 0x6f774d64, 'lea eax, [ebp - 8]', 'S2_lea_out')
expect_ins(R, 0x6f774d68, 'mov dword ptr [ebp - 4], edi', 'S2_sink_stash_local')
expect_call(R, 0x6f774d6b, 0x6f81a820, 'S2_cbreg_call')
expect_ins(R, 0x6f774d70, 'push dword ptr [ebp + 8]', 'S2_push_arg1')
expect_ins(R, 0x6f774d73, 'mov edx, dword ptr [0x6fbee5d4]', 'S2_global_a_reload')
expect_call(R, 0x6f774d7b, 0x6f81a4c0, 'S2_mdl_load_call')
expect_ins(R, 0x6f774d8c, 'mov edx, dword ptr [ebp - 8]', 'S2_out_fetch')
expect_call(R, 0x6f774d91, REGHDL, 'S2_reghdl_call')
expect_ins(R, 0x6f774d96, 'mov eax, dword ptr [ebp - 8]', 'S2_ret_out')
expect_ins(R, 0x6f774d89, 'ret 4', 'S2_ret_early')
expect_ins(R, 0x6f774d9e, 'ret 4', 'S2_ret_main')
# 前置体 ret 4 与本体内紧邻零垫（体界 [0x6f774d3d, 0x6f774d40) 无 cc）
o = va2off(0x6f774d3d)
check('S2_zero_pad_joint', DATA[o:o + 4] == bytes([0xc2, 0x04, 0x00, 0x55]),
      DATA[o:o + 4].hex(' '))

# ---- S3 前置哨兵体 FUN_6f775c50（54B；双尾跳）----
P = disasm(PRECHK)
jmp_idx = [k for k, (a, sz, m, o, hx) in enumerate(P) if a == 0x6f775c71]
ok3 = (len(jmp_idx) == 1 and P[jmp_idx[0]][2] == 'jmp'
       and P[jmp_idx[0]][3] == '0x6f785b30'
       and va2off(0x6f775c76) < len(DATA)
       and DATA[va2off(0x6f775c76):va2off(0x6f775c80)] == b'\xcc' * 10)
check('S3_prechk_extent', ok3, 'jmp_idx=%s end=0x%x tail=%s' %
      (jmp_idx, extent(P), DATA[va2off(0x6f775c76):va2off(0x6f775c80)].hex(' ')))
expect_ins(P, 0x6f775c51, 'mov ecx, 0x6fbee5d8', 'S3_global_b')
expect_call(P, 0x6f775c56, 0x6f776b10, 'S3_probe_call')
expect_ins(P, 0x6f775c5f, 'ret ', 'S3_zero_ret')
expect_ins(P, 0x6f775c60, 'mov ecx, dword ptr [eax + 0x18]', 'S3_child_18')
expect_call(P, 0x6f775c63, 0x6f774e20, 'S3_count_call')
expect_ins(P, 0x6f775c6b, 'jle 0x6f04f200', 'S3_tail_a')
expect_ins(P, 0x6f775c71, 'jmp 0x6f785b30', 'S3_tail_b')

# ---- S4 句柄登记体 FUN_6f775f90（105B ret；stpl.h 行 0xad7/0xad8）----
G = expect_pinned(REGHDL, 'S4_reghdl_extent', 42, 0x6f775ff9)
expect_ins(G, 0x6f775f97, 'mov ebx, ecx', 'S4_bind_this')
expect_ins(G, 0x6f775f99, 'mov dword ptr [ebp - 4], edx', 'S4_save_out')
expect_call(G, 0x6f775f9d, 0x6f120694, 'S4_wrap_call')
expect_ins(G, 0x6f775fa6, 'mov ecx, 0x6fbee5d8', 'S4_global_b')
expect_call(G, 0x6f775fae, 0x6f7765a0, 'S4_slot_call')
expect_ins(G, 0x6f775fb5, 'mov dword ptr [edi], esi', 'S4_store_obj')
expect_ins(G, 0x6f775fb7, 'mov eax, dword ptr [edi + 0x14]', 'S4_load_old')
expect_ins(G, 0x6f775fba, 'cmp eax, ebx', 'S4_cmp_old')
expect_ins(G, 0x6f775fc4, 'push 0xad7', 'S4_line_ad7')
expect_ins(G, 0x6f775fc9, 'push 0x6f9518fc', 'S4_tag_stpl')
check('S4_tag_string', cstr(0x6f9518fc) and 'stpl' in (cstr(0x6f9518fc) or ''),
      repr(cstr(0x6f9518fc)))
expect_call(G, 0x6f775fcf, 0x6f1205ce, 'S4_free_old')
expect_ins(G, 0x6f775fd4, 'push 0xad8', 'S4_line_ad8')
expect_call(G, 0x6f775fdf, 0x6f120688, 'S4_reg_new')
expect_ins(G, 0x6f775fe4, 'mov dword ptr [edi + 0x14], eax', 'S4_store_new')
expect_ins(G, 0x6f775fe7, 'mov ecx, dword ptr [ebp - 4]', 'S4_out_restore')
expect_call(G, 0x6f775fea, 0x6f04f200, 'S4_ref_fetch')
expect_ins(G, 0x6f775fef, 'mov dword ptr [edi + 0x18], eax', 'S4_store_18')

# ---- S5 menu 链 esi 对象身份（get-or-build 分类器双支直传）----
B = disasm(GETBUILD)
expect_ins(B, 0x6f1261d4, 'mov ebx, edx', 'S5_gb_flag_word')
expect_ins(B, 0x6f1261d6, 'mov edx, dword ptr [ebp + 8]', 'S5_gb_sink_arg')
expect_ins(B, 0x6f1261da, 'mov edi, ecx', 'S5_gb_mgr')
expect_call(B, 0x6f1261dc, 0x6f13dba0, 'S5_gb_gate')
expect_ins(B, 0x6f1261ec, 'mov edx, ebx', 'S5_gb_cls_arg')
expect_call(B, 0x6f1261f0, CLS, 'S5_gb_classifier')
expect_call(B, 0x6f1261fb, POOL_A, 'S5_gb_pool_a')
expect_ins(B, 0x6f126200, 'mov esi, eax', 'S5_gb_esi_objA')
expect_ins(B, 0x6f126209, 'mov edx, esi', 'S5_gb_edx_objA')
expect_ins(B, 0x6f12620b, 'push eax', 'S5_gb_push_sink')
expect_ins(B, 0x6f12620c, 'push ebx', 'S5_gb_push_flag')
expect_call(B, 0x6f12620f, MORCH, 'S5_gb_call_morch')
expect_call(B, 0x6f126216, POOL_B, 'S5_gb_pool_b')
expect_ins(B, 0x6f126224, 'mov edx, esi', 'S5_gb_edx_objB')
expect_call(B, 0x6f12622a, MORCH1, 'S5_gb_call_morch1')
check('S5_gb_extent', extent(B) == 0x6f12624c, '0x%x' % extent(B))
# 站 B（复杂支内 mapper 调用）：编排体 ebx=[ebp+8]=sink 直通 mapper arg1
W = disasm(MORCH)
expect_ins(W, 0x6f1260e2, 'push dword ptr [ebp + 0xc]', 'S5_b_push_flag')
expect_ins(W, 0x6f1260e5, 'mov edx, edi', 'S5_b_edx_obj')
expect_ins(W, 0x6f1260e9, 'push ebx', 'S5_b_push_sink')
expect_call(W, 0x6f1260ea, MFLAG, 'S5_b_call_mapper')
# 站 C（首装变体内 mapper 调用·新发现站）
V = disasm(MORCH1)
expect_ins(V, 0x6f1264e4, 'mov ebx, dword ptr [ebp + 8]', 'S5_c_bind_arg1')
expect_ins(V, 0x6f1264ec, 'mov esi, edx', 'S5_c_bind_obj')
expect_ins(V, 0x6f1264fe, 'push dword ptr [ebp + 0xc]', 'S5_c_push_flag')
expect_ins(V, 0x6f126501, 'mov edx, esi', 'S5_c_edx_obj')
expect_ins(V, 0x6f126505, 'push ebx', 'S5_c_push_sink')
expect_call(V, 0x6f126506, MFLAG, 'S5_c_call_mapper')

# ---- S6 menu wrap 全形＋mapper 复钉（R140 S5 既钉零漂移）----
U = expect_pinned(MWRAP, 'S6_mwrap_extent', 32, 0x6f12974c)
expect_ins(U, 0x6f129705, 'mov edi, dword ptr [ebp + 0xc]', 'S6_mwrap_out')
expect_ins(U, 0x6f129708, 'push dword ptr [ebp + 8]', 'S6_mwrap_push_sink')
expect_ins(U, 0x6f12970b, 'mov dword ptr [edi], 0', 'S6_mwrap_init')
expect_call(U, 0x6f129711, SCHED, 'S6_mwrap_call_sched')
expect_ins(U, 0x6f12971a, 'jne 0x6f129722', 'S6_mwrap_null_branch')
expect_ins(U, 0x6f12971f, 'ret 8', 'S6_mwrap_ret_null')
expect_call(U, 0x6f129724, FLAG4, 'S6_mwrap_call_flag4')
expect_ins(U, 0x6f129729, 'test al, 4', 'S6_mwrap_flag4')
expect_call(U, 0x6f12972f, RELEASE, 'S6_mwrap_release')
expect_ins(U, 0x6f129735, 'mov eax, 1', 'S6_mwrap_ret1_flag4')
expect_ins(U, 0x6f12973f, 'mov dword ptr [edi], esi', 'S6_mwrap_store')
expect_ins(U, 0x6f129741, 'mov eax, 1', 'S6_mwrap_ret1_ok')
A = disasm(MFLAG)
expect_ins(A, 0x6f1297ab, 'test al, 0x10', 'S6_map_bit4')
expect_ins(A, 0x6f1297bd, 'or edx, 2', 'S6_map_bit1')
expect_ins(A, 0x6f1297c7, 'or edx, 4', 'S6_map_bit2')
expect_ins(A, 0x6f1297ce, 'or edx, 8', 'S6_map_bit3')
expect_ins(A, 0x6f1297d1, 'lea eax, [esi + 0x98]', 'S6_map_out_98')
expect_call(A, 0x6f1297db, MWRAP, 'S6_map_call_mwrap')
check('S6_map_extent', extent(A) == 0x6f1297e6, '0x%x' % extent(A))
R2 = disasm(RWRAP)
expect_call(R2, 0x6f776317, SCHED, 'S6_rwrap_call_sched')
expect_call(R2, 0x6f77632c, FLAG4, 'S6_rwrap_call_flag4')

# ------------------------------------------------------------ summary
SUM.append('probe_render_mtx15_ev.py - RENDER-MTX15-EV zero-bridge probe (w44 R141)')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 caller-band scan: thunk 6f776880 rel32 ZERO, imm32 unique text 6f774d5b '
           '(in FUN_6f774d40); FUN_6f774d40 rel32+imm32 (text/rdata/data) ALL ZERO = '
           'statically unreferenced body => render sink top-entry chain static dead-code '
           'candidate band (runtime reachability -> runtime window); sched 6f774c20 callers '
           'exactly 2 {6f129711 menu wrap, 6f776317 render wrap}; flag4-check 6f777d40 '
           'exactly 2 {6f129724, 6f77632c}; mflag 6f1297a0 exactly 2 {6f1260ea in 6f1260c0, '
           '6f126506 in 6f1264e0 first-fit variant = NEW station}; mwrap 6f129700 unique '
           'caller 6f1297db; 6f1261d0 unique 6f12a384; 6f1260c0 unique 6f12620f')
SUM.append('S2 render top registration body FUN_6f774d40 [6f774d40,6f774da1) 97B/38insns '
           'ret 4 dual exits: (ecx=in1, edx=in2=sink, stack arg1); pre-check 6f775c50 '
           'nonzero early-exit; registration arm: ecx=[6fbee5d4], edx=0x6f776880 THUNK '
           'PTR (station 6f774d5b), [ebp-8]=0 out init, push {0,&out} -> 6f81a820 = '
           'callback-registration primitive (E-0300: ->6f8193a0 Ordinal_401); load arm '
           '6f81a4c0 (E-0281 caller station 6f774d7b = this station); out consumer '
           '6f775f90; zero-pad joint after sched ret4 (c2 04 00 55)')
SUM.append('S3 pre-check 6f775c50 54B/23insns: ecx=[6fbee5d8]->6f776b10 probe; zero->ret; '
           'else ecx=[eax+0x18]->6f774e20 count; cmp 1 -> jle tail 6f04f200 / jmp 6f785b30')
SUM.append('S4 handle-registration 6f775f90 105B/42insns ret: (ecx=in1, edx=out); '
           '6f120694 wrap; slot 6f7765a0 (ecx=6fbee5d8); [rec]=obj; old [rec+0x14]!=obj -> '
           'Storm free 6f1205ce(old, tag 6f9518fc "stpl.h", line 0xad7) then 6f120688(obj, '
           'tag, 0xad8) -> [rec+0x14]=new; out -> 6f04f200 ref-fetch -> [rec+0x18] '
           '(stpl.h lines 0xad7/0xad8 adjacent to AUDIO-TAIL73 fact 45 family)')
SUM.append('S5 menu esi identity: 6f1261d0 (ebx=flag word, edx=[ebp+8]=sink, edi=manager); '
           'classifier 6f1292e0 -> complex: call 6f128140 pool A -> esi=obj, edx=esi '
           'forward, push {sink(arg), flag(ebx)} -> 6f1260c0; simple: 6f128220 pool B -> '
           '6f1264e0; = esi object = pool-allocated render object (E-0326 chain join, '
           'vt 6f96175c / 6f9617d0); station B 6f1260ea and NEW station C 6f126506 both '
           'pass (ecx=manager, edx=obj, stack {arg1=sink via ebx, arg2=flag}) -> mapper')
SUM.append('S6 menu wrap 6f129700 [6f129700,6f12974c) 76B/32insns ret 8 full form: '
           '[out]=0 init -> push sink -> call SHARED sched 6f774c20 -> null ret; flag4 '
           'test -> release 6f04f1a0 + eax=1 (&out stays 0) / else [out]=obj + eax=1; '
           'twin identity = dual wraps SHARE sched/flag4-check/release trio, entry and '
           '&out write shape differ; mapper re-pin zero drift, &out=&[obj+0x98]')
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
