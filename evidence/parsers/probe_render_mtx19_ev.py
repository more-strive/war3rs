#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx19_ev.py — RENDER-MTX17-EV 续棒二（worldrender 台账 w44 第 145 轮）零桥探针。

任务面＝第 144 轮沿留②③（e0302 域件·按需件）：
  - 旗 0x20 提交体 0x6f12d040 own-body＝33 条 [0x6f12d040,0x6f12d087) 71B ret 8＝(ecx=&shadow·
    edx=目标基址·栈 {全局数组管理器 0x6fbc6b34·n=[0x6fbc6b38]})＝edi=[arg1+8]（0x50 步长元素
    基）→环 i<n：push 元素名→call 0x6f12b6a0（shadow 自带键查·[+0x24]==-1 未初始化门）→
    eax=条目→**[条目+0x18]=主对象句柄→[目标基址+句柄*4]=0（esi=0 清槽）**→edi+=0x50。
    ＝**stride 0x50 全局条目数组（0x6fbc6b34=[+0 cap/+4 used/+8 基/+0xc grow 步]·0x6fbc6b38=
    计数镜像）逐名解析→宿主 [+0x110] 0xff 填充域按句柄清槽＝选择/可见掩码构建**。
    caller 恰 1＝旗 0x20 通道体站 0x6f1285ac（imm32 零）。
  - 枚举体 0x6f12db20 own-body＝29 条 [0x6f12db20,0x6f12db63) 67B 裸 ret＝(ecx=容器 {+0 尾·
    +8 计数})＝条目链逐节点摘回清零（回补模同款）＝**0x6f12xxxx 带共享摘除助体（E8 恰 15
    站**·含 CHAN-A 0x6f1285bb/0x6f128614·shadow dtor 0x6f128977 等）。caller 恰 15·imm32 零。
  - 全局调用体 0x6f12d330 own-body＝50 条 [0x6f12d330,0x6f12d399) 105B ret 4＝(ecx=0x6fbc6b34
    管理器·arg=n)＝界比较 {n>[+4] used·n>[+0] cap}→grow 0x6f126680（21 条 57B ret 4）→
    步长对齐 div→重配 0x6f12be50（79 条 215B ret 4）→0x50 步长新域清 0 环→[esi+4]=n＝
    **管理器 ensure/resize 体**（dispatch 旗 0x20 支 push 0 调它＝重建前置清空）。
    caller 恰 2＝{0x6f1281cc∈分发体·0x6f13f1bf}（R143 复钉）。
  - shadow 键查 0x6f12b6a0＝62 条 [0x6f12b6a0,0x6f12b72a) 138B ret 4＝(ecx=&shadow·arg=名)
    ＝[+0x24]==-1 门→0x6f120694 包装→桶查＝**桶查族第三实例**（0x6f12b630 按名缓存 112B/
    0x6f12b6a0 shadow 138B/0x6f12b740 实例池 156B）。
  - vt 0x6f9617e8 四槽体＝旗 0x20 shadow 族（tag 0x6fb7ffc8='.?AUCModelNameHash@@'＝业务名
    **CModelNameHash**）：slot0 0x6f128bd0＝11 条 32B ret 4 元素 deleting dtor（0x6f122f70
    成员清理＋tag 0x6fb7ffc8/-2 形释放）；slot1 0x6f128df0＝76 条 197B ret 0xc list 插入/
    扩容（or 8·+0x1c·#401 重配同 tag·五零＋链回补双出口）；slot2 0x6f1256d0＝18 条 43B
    ret 4 析构包装（0x6f123150＋flag&1→'delete' 自释放）；slot3 0x6f1278b0＝13 条 55B 裸
    ret 终结 arg1/重置体（push 1·call 0x6f128960·[+0x10]=0·[+0x24]=-1·0x6f122970·
    [+0x14/0x18/0x1c] 清零）。**与 R143 局部 shadow vt 0x6fa5cf38 四槽逐槽尺寸同构＋byte
    diff {8,6,5,4}＝同模板两编译实例**（rel32 全零·imm32 各恰 1＝vt 槽自身）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx19_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx19-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon8–9）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx19-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

COMMIT2 = 0x6f12d040     # 旗 0x20 提交体（stride 0x50 名→句柄清槽）
ENUM2 = 0x6f12db20       # 共享摘除助体（15 站）
GLOBCALL = 0x6f12d330    # 管理器 ensure/resize 体
SHADOW_LOOKUP = 0x6f12b6a0  # shadow 键查（桶查族第三实例）
VT_S0 = 0x6f128bd0
VT_S1 = 0x6f128df0
VT_S2 = 0x6f1256d0
VT_S3 = 0x6f1278b0
VT_SHADOW2 = 0x6f9617e8
TAG_MNH = 0x6fb7ffc8     # '.?AUCModelNameHash@@'
TAG_DELETE = 0x6f950b70  # 'delete'
STORM_FREE = 0x6f1205ce
STORM_ALLOC = 0x6f120628
WRAP694 = 0x6f120694
MEMSET = 0x6f7716ba
CLEAN_A = 0x6f122f70     # slot0 成员清理（42 条 111B）
CLEAN_B = 0x6f123150     # slot2 成员清理（47 条 144B）
GROW = 0x6f126680        # 管理器 grow（21 条 57B ret 4）
REALLOC = 0x6f12be50     # 管理器重配（79 条 215B ret 4）
SHADOW_DTOR = 0x6f128960 # R144 既档 shadow 析构
CLEAN2 = 0x6f122970      # R144 既档清理

PAIRS = [
    (VT_S0, 0x6f778ea0, 32, 8),
    (VT_S1, 0x6f778ec0, 197, 6),
    (VT_S2, 0x6f7779e0, 43, 5),
    (VT_S3, 0x6f778a70, 55, 4),
]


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


def cbytes(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def cstrz(va, maxlen=48):
    o = va2off(va)
    e = DATA.index(b'\0', o)
    return DATA[o:min(e, o + maxlen)]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm(entry, limit=8192):
    off = va2off(entry)
    code = DATA[off:off + limit]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        k = i.address - entry + i.size
        if i.mnemonic == 'ret':
            nxt = code[k:k + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
        if i.mnemonic == 'jmp':
            if code[k:k + 1] == b'\xcc':
                break
    return ins


def extent(ins):
    return ins[-1][0] + ins[-1][1]


def expect_ins(ins, addr, want, name):
    got = None
    for (a, sz, m, o, hx) in ins:
        if a == addr:
            got = ('%s %s' % (m, o)).rstrip()
            break
    check(name, got == want, 'at 0x%x got %r want %r' % (addr, got, want))


def expect_call(ins, addr, want, name):
    got = None
    for (a, sz, m, o, hx) in ins:
        if a == addr:
            got = o
            break
    check(name, got == '0x%x' % want, 'at 0x%x got %r want 0x%x' % (addr, got, want))


def expect_pinned(entry, name, n_ins, end_addr):
    ins = disasm(entry)
    ok = len(ins) == n_ins and extent(ins) == end_addr
    check(name, ok, 'ins=%d end=0x%x' % (len(ins), extent(ins)))
    return ins


def rel32_map():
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
    return m


RM = rel32_map()


def scan_rel32(target, op=None):
    rows = sorted(RM.get(target, []))
    if op is not None:
        rows = [r for r in rows if r[1] == op]
    return rows


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for name, buf, sva in (('text', TEXT, TEXT_VA), ('rdata', RDATA, RDATA_VA), ('data', DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append((name, sva + j))
            j = buf.find(pat, j + 1)
    return out


# ---- S0 sha 门 ----
check('S0_dll_sha', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 caller 全谱＋全局用法谱 ----
check('S1_commit2_e8_one', scan_rel32(COMMIT2, 'e8') == [(0x6f1285ac, 'e8')], str(scan_rel32(COMMIT2)))
check('S1_enum2_e8_fifteen', scan_rel32(ENUM2, 'e8') ==
      [(0x6f120e84, 'e8'), (0x6f122463, 'e8'), (0x6f12298c, 'e8'), (0x6f123198, 'e8'),
       (0x6f1234e3, 'e8'), (0x6f1253e7, 'e8'), (0x6f1268be, 'e8'), (0x6f127c4c, 'e8'),
       (0x6f1285bb, 'e8'), (0x6f128614, 'e8'), (0x6f1286ed, 'e8'), (0x6f128977, 'e8'),
       (0x6f12c095, 'e8'), (0x6f12c157, 'e8'), (0x6f12d53f, 'e8')], str(scan_rel32(ENUM2)))
check('S1_globcall_e8_two', scan_rel32(GLOBCALL, 'e8') ==
      [(0x6f1281cc, 'e8'), (0x6f13f1bf, 'e8')], str(scan_rel32(GLOBCALL)))
check('S1_glob_a_refs_three', [a for n, a in scan_imm32(0x6fbc6b34) if n == 'text'] ==
      [0x6f1261ac, 0x6f1281c8, 0x6f1285a8], str(scan_imm32(0x6fbc6b34)))
check('S1_glob_b_refs_one', [a for n, a in scan_imm32(0x6fbc6b38) if n == 'text'] ==
      [0x6f1285a3], str(scan_imm32(0x6fbc6b38)))
for nm, t in (('commit2', COMMIT2), ('enum2', ENUM2), ('globcall', GLOBCALL),
              ('shadow_lookup', SHADOW_LOOKUP)):
    check('S1_%s_imm32_zero' % nm, scan_imm32(t) == [], str(scan_imm32(t)))

# ---- S2 提交体（33 条 71B ret 8）----
R = expect_pinned(COMMIT2, 'S2_commit_extent', 33, 0x6f12d087)
expect_ins(R, 0x6f12d046, 'mov eax, dword ptr [ebp + 8]', 'S2_mgr')
expect_ins(R, 0x6f12d057, 'mov edi, dword ptr [eax + 8]', 'S2_base')
expect_ins(R, 0x6f12d05c, 'je 0x6f12d07e', 'S2_n0_gate')
expect_ins(R, 0x6f12d060, 'push edi', 'S2_push_elem')
expect_call(R, 0x6f12d061, SHADOW_LOOKUP, 'S2_lookup')
expect_ins(R, 0x6f12d06a, 'mov eax, dword ptr [eax + 0x18]', 'S2_handle')
expect_ins(R, 0x6f12d070, 'mov dword ptr [ecx + eax*4], esi', 'S2_zero_slot')
expect_ins(R, 0x6f12d077, 'add edi, 0x50', 'S2_stride')
expect_ins(R, 0x6f12d084, 'ret 8', 'S2_ret')

# ---- S3 共享摘除助体（29 条 67B 裸 ret）----
R = expect_pinned(ENUM2, 'S3_enum_extent', 29, 0x6f12db63)
expect_ins(R, 0x6f12db24, 'mov edx, dword ptr [edi + 8]', 'S3_count')
expect_ins(R, 0x6f12db29, 'jle 0x6f12db60', 'S3_gate')
expect_ins(R, 0x6f12db33, 'je 0x6f12db24', 'S3_null_skip')
expect_ins(R, 0x6f12db47, 'mov dword ptr [edx], esi', 'S3_bp_a')
expect_ins(R, 0x6f12db4e, 'mov dword ptr [edx + 4], ecx', 'S3_bp_b')
expect_ins(R, 0x6f12db51, 'mov dword ptr [eax], 0', 'S3_zero_a')
expect_ins(R, 0x6f12db62, 'ret', 'S3_ret')

# ---- S4 管理器 ensure/resize 体（50 条 105B ret 4）----
R = expect_pinned(GLOBCALL, 'S4_globcall_extent', 50, 0x6f12d399)
expect_ins(R, 0x6f12d33a, 'cmp edi, dword ptr [esi + 4]', 'S4_used_cmp')
expect_ins(R, 0x6f12d33f, 'cmp edi, dword ptr [esi]', 'S4_cap_cmp')
expect_call(R, 0x6f12d34c, GROW, 'S4_grow')
expect_ins(R, 0x6f12d357, 'div ebx', 'S4_stride_div')
expect_call(R, 0x6f12d368, REALLOC, 'S4_realloc')
expect_ins(R, 0x6f12d37a, 'shl ecx, 4', 'S4_shl4')
expect_ins(R, 0x6f12d387, 'mov byte ptr [eax], 0', 'S4_zero_byte')
expect_ins(R, 0x6f12d38a, 'add ecx, 0x50', 'S4_stride')
expect_ins(R, 0x6f12d390, 'mov dword ptr [esi + 4], edi', 'S4_used_set')
expect_ins(R, 0x6f12d396, 'ret 4', 'S4_ret')

# ---- S5 shadow 键查（62 条 138B ret 4）＝桶查族第三实例 ----
R = expect_pinned(SHADOW_LOOKUP, 'S5_shadowlookup_extent', 62, 0x6f12b72a)
expect_ins(R, 0x6f12b6aa, 'cmp dword ptr [esi + 0x24], -1', 'S5_initgate')
expect_call(R, 0x6f12b6bf, WRAP694, 'S5_wrap')
expect_ins(R, 0x6f12b6b6, 'ret 4', 'S5_ret0')

# ---- S6 vt 四槽体＋逐槽站钉 ----
R = expect_pinned(VT_S0, 'S6_vts0_extent', 11, 0x6f128bf0)
expect_call(R, 0x6f128bd6, CLEAN_A, 'S6_vts0_clean')
expect_ins(R, 0x6f128bdf, 'push 0x6fb7ffc8', 'S6_vts0_tag')
expect_call(R, 0x6f128be7, STORM_FREE, 'S6_vts0_free')
expect_ins(R, 0x6f128bed, 'ret 4', 'S6_vts0_ret')
R = expect_pinned(VT_S1, 'S6_vts1_extent', 76, 0x6f128eb5)
expect_ins(R, 0x6f128df9, 'or eax, 8', 'S6_vts1_or8')
expect_ins(R, 0x6f128e02, 'push 0x6fb7ffc8', 'S6_vts1_tag')
expect_call(R, 0x6f128e0b, STORM_ALLOC, 'S6_vts1_alloc')
expect_ins(R, 0x6f128e97, 'ret 0xc', 'S6_vts1_ret1')
expect_ins(R, 0x6f128eb2, 'ret 0xc', 'S6_vts1_ret2')
R = expect_pinned(VT_S2, 'S6_vts2_extent', 18, 0x6f1256fb)
expect_call(R, 0x6f1256d6, CLEAN_B, 'S6_vts2_clean')
expect_ins(R, 0x6f1256e9, 'push 0x6f950b70', 'S6_vts2_tag')
expect_call(R, 0x6f1256ef, STORM_FREE, 'S6_vts2_free')
expect_ins(R, 0x6f1256f8, 'ret 4', 'S6_vts2_ret')
R = expect_pinned(VT_S3, 'S6_vts3_extent', 13, 0x6f1278e7)
expect_ins(R, 0x6f1278b1, 'push 1', 'S6_vts3_arg1')
expect_call(R, 0x6f1278b5, SHADOW_DTOR, 'S6_vts3_dtor')
expect_ins(R, 0x6f1278c4, 'mov dword ptr [esi + 0x24], 0xffffffff', 'S6_vts3_maskreset')
expect_call(R, 0x6f1278cb, CLEAN2, 'S6_vts3_clean')
expect_ins(R, 0x6f1278e6, 'ret', 'S6_vts3_ret')
for slot, va in (('s0', VT_S0), ('s1', VT_S1), ('s2', VT_S2), ('s3', VT_S3)):
    check('S6_%s_rel32_zero' % slot, scan_rel32(va) == [], str(scan_rel32(va)))
check('S6_vt_slots_imm', scan_imm32(VT_S0) == [('rdata', 0x6f9617e8)] and
      scan_imm32(VT_S1) == [('rdata', 0x6f9617ec)] and
      scan_imm32(VT_S2) == [('rdata', 0x6f9617f0)] and
      scan_imm32(VT_S3) == [('rdata', 0x6f9617f4)],
      '%s %s %s %s' % (scan_imm32(VT_S0), scan_imm32(VT_S1), scan_imm32(VT_S2), scan_imm32(VT_S3)))

# ---- S7 vt 槽尺寸同构四对（对 R143 shadow vt 0x6fa5cf38 槽）----
for (a, b, size, diff) in PAIRS:
    ba = cbytes(a, size)
    bb = cbytes(b, size)
    d = sum(1 for i in range(size) if ba[i] != bb[i])
    check('S7_pair_%x_%x' % (a, b), d == diff, 'diff=%d want %d' % (d, diff))

# ---- S8 tag＋伴生站 extents＋桶查族三尺寸 ----
check('S8_tag_mnh', cstrz(TAG_MNH) == b'.?AUCModelNameHash@@', repr(cstrz(TAG_MNH)))
R = expect_pinned(CLEAN_A, 'S8_cleana_extent', 42, 0x6f122fdf)
expect_ins(R, 0x6f122fde, 'ret', 'S8_cleana_ret')
R = expect_pinned(CLEAN_B, 'S8_cleanb_extent', 47, 0x6f1231e0)
expect_ins(R, 0x6f1231df, 'ret', 'S8_cleanb_ret')
R = expect_pinned(GROW, 'S8_grow_extent', 21, 0x6f1266b9)
expect_ins(R, 0x6f1266b6, 'ret 4', 'S8_grow_ret')
R = expect_pinned(REALLOC, 'S8_realloc_extent', 79, 0x6f12bf27)
expect_ins(R, 0x6f12bf24, 'ret 4', 'S8_realloc_ret')
R = expect_pinned(0x6f12b630, 'S8_lookup1_extent', 49, 0x6f12b6a0)
R = expect_pinned(SHADOW_LOOKUP, 'S8_lookup2_extent', 62, 0x6f12b72a)
R = expect_pinned(0x6f12b740, 'S8_lookup3_extent', 61, 0x6f12b7dc)

# ---- 摘要 ----
SUM.append('RENDER-MTX19-EV zero-bridge probe (worldrender ledger w44 round 145, MTX17 relay-2)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 census: commit2 E8x1 / enum2 E8x15 (shared unlink helper) / globcall E8x2 / '
           'glob 6fbc6b34 refs {1261ac,1281c8,1285a8} · 6fbc6b38 {1285a3} / imm32 zero')
SUM.append('S2 commit body: 33 ins [0x6f12d040,0x6f12d087) 71B ret8 = stride-0x50 name->handle clear')
SUM.append('S3 enum body: 29 ins [0x6f12db20,0x6f12db63) 67B bare ret')
SUM.append('S4 globcall body: 50 ins [0x6f12d330,0x6f12d399) 105B ret4 (ensure/resize)')
SUM.append('S5 shadow lookup: 62 ins [0x6f12b6a0,0x6f12b72a) 138B ret4 (bucket family #3)')
SUM.append('S6 vt 6f9617e8 slots: 11/32B dtor + 76/197B insert + 18/43B wrap + 13/55B reset')
SUM.append('S7 slot pairs vs R143 shadow vt: diffs {8,6,5,4} = same-template instances')
SUM.append('S8 tag 6fb7ffc8 = .?AUCModelNameHash@@ (CModelNameHash); stations pinned')
SUM.append('checks passed: %d / failed: %d' % (len(PASS), len(FAILS)))

WRITE_MODE = '--write' in sys.argv
CHECK_MODE = '--check' in sys.argv

print('PASS %d / FAIL %d / total %d' % (len(PASS), len(FAILS), len(PASS) + len(FAILS)))
for f in FAILS:
    print('FAIL:', f)

text = ('\n'.join(SUM) + '\n').encode('utf-8')
if WRITE_MODE:
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, 'wb') as fh:
        fh.write(text)
    print('summary written:', SUMMARY, len(text), 'bytes, sha256',
          hashlib.sha256(text).hexdigest())
elif CHECK_MODE:
    disk = open(SUMMARY, 'rb').read()
    same = disk == text
    print('summary_hash_check:', 'PASS' if same else 'FAIL',
          hashlib.sha256(disk).hexdigest())
    if not same:
        sys.exit(1)

if FAILS:
    sys.exit(1)
