#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx18_ev.py — RENDER-MTX17-EV 续棒（worldrender 台账 w44 第 144 轮）零桥探针。

任务面＝第 143 轮沿留②（查库对勘修正后＝空洞三件）：
  - 旗 0x20 通道体 0x6f1284e0 own-body＝121 条 [0x6f1284e0,0x6f128652) 370B ret 8 SEH
    （thunk 0x6f8b9218）＝描述子载荷 {+0x14 源数组,+0x18 n} 重建臂：shadow ctor 0x6f120e30
    →逐元素 0x6f120694 包装＋0x6f1291a0 槽分配（记录 {+0=包装指针,+0x18=下标,+0x14=源元素}
    ＝R143 填充臂 0x6f778d30 同构）→宿主容量三域 {[+0x108] 0x6f060920·[+0x10c]=n·[+0x110]
    memset 0xff（0x6f7716ba·n*4 字节）}→提交 0x6f12d040（edx=[+0x110]·push {全局对
    0x6fbc6b34/[0x6fbc6b38]}）→枚举 0x6f12db20→条目 vt 分发环→shadow vt 换写 0x6f9617e8
    →push 1·析构 0x6f128960→0x6f122970→再枚举→尾段回补。caller 恰 1＝分发体旗 0x20 站
    0x6f1281c0（R143 复钉）。
  - 实例池键查 0x6f12b740 own-body＝61 条 [0x6f12b740,0x6f12b7dc) 156B ret 8 SEH（thunk
    0x6f8b92f0）＝(ecx=表·栈 {键,比较键})＝[+0x24]==-1 未初始化门→桶表 [+0x1c] 三 dword 桶
    框 {+0 链头,+8 计数}·键掩码 [+0x24]→链走 [esi]==键→0x6f120682 比较（push 0x7fffffff
    长帽·[esi+0x14] 名串·条目 {+0 键,+4 next,+0x14 名串}＝e0326 L331 布局对合）→命中
    eax=条目/未中 0。**与 0x6f12b630（e0326/e0281 既档桶查 49 条 112B）同族两模板实例**
    （0x6fbc6ac8 实例池域 vs 0x6fbc6af0 按名缓存域·算法四点同构：桶框/掩码/比较原语/返回
    约定）。caller 恰 2＝{0x6f1282fc∈装载体 R143 既档·0x6f1284c7∈布尔化谓词 0x6f1284c0}。
  - 装载体尾段释放体 0x6f12d910 own-body＝46 条 [0x6f12d910,0x6f12d989) 121B 裸 ret 4＝
    双槽 TRef 回补释放微体（{+4/+8} 与 {+0xc/+0x10} 两对摘回清零＝R143 回补模同款）。
    caller 恰 4＝{0x6f12833e∈装载体·0x6f12aa26∈FUN_6f12aa60〔e0281 事实②既档·extent
    [0x6f12a930,0x6f12aa49) 91 条本刀复钉〕·0x6f127689∈组合包装 [0x6f127680,0x6f12769c)
    13 条〔摘回+vt 分派〕·0x6f127704∈组合包装 [0x6f1276e0,0x6f127719) 29 条〔条件偏移+
    摘回+vt 分派〕}。
  - 查库对勘核转（登记面文字·零重证）＝0x6f129750 键构造/0x6f12b630 桶查＝e0326 按名缓存
    域按需（e0281-reg-ev 沿留既档）·0x6f81a5f0＝模型装载域薄形 MDLX 解析（e0281 L58/e0326
    L212 既档）＝域窗件不取体级。
  - 尺寸同构四对（shadow 族两实例 byte 级近同构）＝{0x6f1291a0↔0x6f778f90 156B diff4·
    0x6f120e30↔0x6f777290 118B diff5·0x6f128960↔0x6f778e10 143B diff2·0x6f122970↔
    0x6f777420 124B diff8}＝条数全等＋差异字节数＝嵌入址/位移域差（同一模板两编译实例）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx18_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx18-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon6–8）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx18-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

CHAN_A = 0x6f1284e0      # 旗 0x20 通道体（描述子载荷数组重建臂）
POOL_LOOKUP = 0x6f12b740 # 实例池键查（0x6fbc6ac8 域）
RELEASE2 = 0x6f12d910    # 双槽 TRef 回补释放微体
NAMED_LOOKUP = 0x6f12b630 # 按名缓存桶查（e0326/e0281 既档·对拍）
PRED8 = 0x6f1284c0       # 实例池布尔化谓词（8 条 19B）
WRAP1 = 0x6f127680       # 摘回+vt 分派组合包装（13 条 28B）
WRAP2 = 0x6f1276e0       # 条件偏移+摘回+vt 分派（29 条 57B）
AA60 = 0x6f12a930        # FUN_6f12aa60（e0281 既档·extent 复钉）
SHADOW_CTOR = 0x6f120e30 # 旗 0x20 shadow ctor（30 条 118B）
SLOT_ALLOC2 = 0x6f1291a0 # 旗 0x20 槽分配（64 条 156B ret 0xc）
CAP_ADJ = 0x6f060920     # 容量调整（52 条 129B ret 4）
COMMIT2 = 0x6f12d040     # 提交体（33 条 71B ret 8）
ENUM2 = 0x6f12db20       # 枚举/列表构建（29 条 67B bare）
SHADOW_DTOR = 0x6f128960 # 旗 0x20 shadow 析构（59 条 143B ret 4）
CLEAN2 = 0x6f122970      # 清理（53 条 124B bare）
GLOB_CALL = 0x6f12d330   # 分发体全局调用体（50 条 105B ret 4）
CMP_WRAP = 0x6f120682    # Storm 比较包装（stub farm 区·站级引用）
WRAP694 = 0x6f120694     # Storm 包装（R143 既档站）
MEMSET = 0x6f7716ba      # memset（既档）
HOST_LOADER = 0x6f128270 # 宿主装载体（R143 既档 extent 复钉容器）
DISPATCH = 0x6f128190    # 重定位分发体（R143 既档）
VT_SHADOW2 = 0x6f9617e8  # 旗 0x20 shadow 族 vt
TH_CHAN = 0x6f8b9218     # 通道体 GS thunk
TH_LOOKUP = 0x6f8b92f0   # 键查 GS thunk

PAIRS = [
    (0x6f1291a0, 0x6f778f90, 156, 4),
    (0x6f120e30, 0x6f777290, 118, 5),
    (0x6f128960, 0x6f778e10, 143, 2),
    (0x6f122970, 0x6f777420, 124, 8),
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

# ---- S1 caller 全谱 ----
check('S1_chana_e8_one', scan_rel32(CHAN_A, 'e8') == [(0x6f1281c0, 'e8')], str(scan_rel32(CHAN_A)))
check('S1_poollookup_e8_two', scan_rel32(POOL_LOOKUP, 'e8') ==
      [(0x6f1282fc, 'e8'), (0x6f1284c7, 'e8')], str(scan_rel32(POOL_LOOKUP)))
check('S1_release2_e8_four', scan_rel32(RELEASE2, 'e8') ==
      [(0x6f127689, 'e8'), (0x6f127704, 'e8'), (0x6f12833e, 'e8'), (0x6f12aa26, 'e8')],
      str(scan_rel32(RELEASE2)))
check('S1_globcall_e8_two', scan_rel32(GLOB_CALL, 'e8') ==
      [(0x6f1281cc, 'e8'), (0x6f13f1bf, 'e8')], str(scan_rel32(GLOB_CALL)))
for nm, t in (('chana', CHAN_A), ('poollookup', POOL_LOOKUP), ('release2', RELEASE2),
              ('globcall', GLOB_CALL), ('pred8', PRED8)):
    check('S1_%s_imm32_zero' % nm, scan_imm32(t) == [], str(scan_imm32(t)))

# ---- S2 旗 0x20 通道体 own-body（121 条 370B ret 8 SEH）----
R = expect_pinned(CHAN_A, 'S2_chana_extent', 121, 0x6f128652)
expect_ins(R, 0x6f1284e5, 'push 0x6f8b9218', 'S2_thunk')
expect_ins(R, 0x6f128508, 'mov dword ptr [ebp - 0x10], ecx', 'S2_host')
expect_ins(R, 0x6f12850b, 'mov esi, dword ptr [ebp + 0xc]', 'S2_n')
expect_ins(R, 0x6f128510, 'je 0x6f12863e', 'S2_n0_gate')
expect_call(R, 0x6f128519, SHADOW_CTOR, 'S2_ctor')
expect_ins(R, 0x6f128530, 'mov edi, dword ptr [eax]', 'S2_srcelem')
expect_call(R, 0x6f128533, WRAP694, 'S2_wrap')
expect_call(R, 0x6f128542, SLOT_ALLOC2, 'S2_slot')
expect_ins(R, 0x6f128547, 'mov dword ptr [eax], esi', 'S2_rec_ptr')
expect_ins(R, 0x6f12854c, 'mov dword ptr [eax + 0x18], ebx', 'S2_rec_idx')
expect_ins(R, 0x6f128550, 'mov dword ptr [eax + 0x14], edi', 'S2_rec_src')
expect_ins(R, 0x6f128563, 'cmp esi, dword ptr [ebx + 0x10c]', 'S2_capgate')
expect_ins(R, 0x6f12856c, 'lea ecx, [ebx + 0x108]', 'S2_capthis')
expect_call(R, 0x6f128572, CAP_ADJ, 'S2_capadj')
expect_ins(R, 0x6f128577, 'mov dword ptr [ebx + 0x10c], esi', 'S2_capset')
expect_ins(R, 0x6f12857d, 'lea eax, [esi*4]', 'S2_memsz')
expect_ins(R, 0x6f128584, 'push eax', 'S2_memsz_push')
expect_ins(R, 0x6f128585, 'push 0xff', 'S2_memsetff')
expect_ins(R, 0x6f12858a, 'push dword ptr [ebx + 0x110]', 'S2_membase')
expect_call(R, 0x6f128590, MEMSET, 'S2_memset')
expect_ins(R, 0x6f128595, 'mov edx, dword ptr [ebx + 0x110]', 'S2_commit_edx')
expect_ins(R, 0x6f1285a1, 'push dword ptr [0x6fbc6b38]', 'S2_glob_b')
expect_ins(R, 0x6f1285a7, 'push 0x6fbc6b34', 'S2_glob_a')
expect_call(R, 0x6f1285ac, COMMIT2, 'S2_commit')
expect_call(R, 0x6f1285bb, ENUM2, 'S2_enum1')
expect_ins(R, 0x6f1285e2, 'call dword ptr [eax]', 'S2_vtdisp')
expect_ins(R, 0x6f1285f1, 'mov dword ptr [ebp - 0x38], 0x6f9617e8', 'S2_vtswap')
expect_ins(R, 0x6f1285f8, 'push 1', 'S2_arg1')
expect_call(R, 0x6f128604, SHADOW_DTOR, 'S2_dtor')
expect_call(R, 0x6f12860c, CLEAN2, 'S2_clean')
expect_call(R, 0x6f128614, ENUM2, 'S2_enum2')
expect_ins(R, 0x6f128633, 'mov dword ptr [ecx], edx', 'S2_backpatch')
expect_ins(R, 0x6f12864f, 'ret 8', 'S2_ret')

# ---- S3 实例池键查 own-body（61 条 156B ret 8 SEH）----
R = expect_pinned(POOL_LOOKUP, 'S3_poollookup_extent', 61, 0x6f12b7dc)
expect_ins(R, 0x6f12b745, 'push 0x6f8b92f0', 'S3_thunk')
expect_ins(R, 0x6f12b765, 'mov ebx, ecx', 'S3_table')
expect_ins(R, 0x6f12b767, 'mov eax, dword ptr [ebx + 0x24]', 'S3_mask')
expect_ins(R, 0x6f12b76a, 'cmp eax, -1', 'S3_initgate')
expect_ins(R, 0x6f12b772, 'and eax, edi', 'S3_bucket')
expect_ins(R, 0x6f12b777, 'mov eax, dword ptr [ebx + 0x1c]', 'S3_buckets')
expect_ins(R, 0x6f12b77a, 'mov esi, dword ptr [eax + ecx*4 + 8]', 'S3_chain')
expect_ins(R, 0x6f12b782, 'cmp dword ptr [esi], edi', 'S3_keycmp')
expect_ins(R, 0x6f12b786, 'push 0x7fffffff', 'S3_len_cap')
expect_ins(R, 0x6f12b78e, 'push dword ptr [esi + 0x14]', 'S3_name')
expect_call(R, 0x6f12b791, CMP_WRAP, 'S3_strcmp')
expect_ins(R, 0x6f12b7a8, 'mov esi, dword ptr [eax + esi + 4]', 'S3_next')
expect_ins(R, 0x6f12b7b0, 'xor eax, eax', 'S3_miss')
expect_ins(R, 0x6f12b7c3, 'ret 8', 'S3_ret_miss')
expect_ins(R, 0x6f12b7c6, 'mov eax, esi', 'S3_hit')
expect_ins(R, 0x6f12b7d9, 'ret 8', 'S3_ret_hit')

# ---- S4 双槽 TRef 回补释放微体（46 条 121B 裸 ret 4）----
R = expect_pinned(RELEASE2, 'S4_release2_extent', 46, 0x6f12d989)
expect_ins(R, 0x6f12d917, 'cmp dword ptr [esi + 8], 0', 'S4_gate')
expect_ins(R, 0x6f12d91e, 'mov edi, dword ptr [esi + 4]', 'S4_ptr1')
expect_ins(R, 0x6f12d938, 'mov dword ptr [ecx], edi', 'S4_bp1a')
expect_ins(R, 0x6f12d940, 'mov dword ptr [ecx + 4], eax', 'S4_bp1b')
expect_ins(R, 0x6f12d943, 'mov dword ptr [esi + 4], 0', 'S4_zero1a')
expect_ins(R, 0x6f12d94a, 'mov dword ptr [esi + 8], 0', 'S4_zero1b')
expect_ins(R, 0x6f12d951, 'lea edx, [esi + 0xc]', 'S4_slot2')
expect_ins(R, 0x6f12d96d, 'mov dword ptr [ecx], esi', 'S4_bp2a')
expect_ins(R, 0x6f12d977, 'mov dword ptr [edx], 0', 'S4_zero2a')
expect_ins(R, 0x6f12d97d, 'mov dword ptr [edx + 4], 0', 'S4_zero2b')
expect_ins(R, 0x6f12d986, 'ret 4', 'S4_ret')

# ---- S5 按名缓存桶查对拍复钉（e0326/e0281 既档 extent·本刀零重证复钉）----
R = expect_pinned(NAMED_LOOKUP, 'S5_namedlookup_extent', 49, 0x6f12b6a0)
expect_ins(R, 0x6f12b636, 'mov eax, dword ptr [ebx + 0x24]', 'S5_mask')
expect_ins(R, 0x6f12b664, 'push 0x7fffffff', 'S5_len_cap')
expect_call(R, 0x6f12b66f, CMP_WRAP, 'S5_strcmp')
expect_ins(R, 0x6f12b686, 'mov esi, dword ptr [eax + esi + 4]', 'S5_next')
expect_ins(R, 0x6f12b694, 'ret 8', 'S5_ret_miss')
expect_ins(R, 0x6f12b69d, 'ret 8', 'S5_ret_hit')

# ---- S6 包装容器三件＋FUN_6f12aa60 extent 复钉 ----
R = expect_pinned(PRED8, 'S6_pred8_extent', 8, 0x6f1284d3)
expect_ins(R, 0x6f1284c2, 'mov ecx, 0x6fbc6ac8', 'S6_pred_glob')
expect_call(R, 0x6f1284c7, POOL_LOOKUP, 'S6_pred_call')
expect_ins(R, 0x6f1284cc, 'neg eax', 'S6_pred_neg1')
expect_ins(R, 0x6f1284ce, 'sbb eax, eax', 'S6_pred_sbb')
expect_ins(R, 0x6f1284d0, 'neg eax', 'S6_pred_neg2')
expect_ins(R, 0x6f1284d2, 'ret', 'S6_pred_ret')
R = expect_pinned(WRAP1, 'S6_wrap1_extent', 13, 0x6f12769c)
expect_call(R, 0x6f127689, RELEASE2, 'S6_wrap1_release')
expect_ins(R, 0x6f127695, 'call dword ptr [eax]', 'S6_wrap1_vt')
R = expect_pinned(WRAP2, 'S6_wrap2_extent', 29, 0x6f127719)
expect_call(R, 0x6f127704, RELEASE2, 'S6_wrap2_release')
expect_ins(R, 0x6f12770e, 'call dword ptr [edx]', 'S6_wrap2_vt')
LH = expect_pinned(AA60, 'S6_aa60_extent', 91, 0x6f12aa49)
expect_call(LH, 0x6f12aa26, RELEASE2, 'S6_aa60_release')
R = expect_pinned(HOST_LOADER, 'S6_loadhost_extent', 124, 0x6f128417)
expect_call(R, 0x6f1282fc, POOL_LOOKUP, 'S6_lh_lookup')
expect_call(R, 0x6f12833e, RELEASE2, 'S6_lh_release')
expect_ins(R, 0x6f1281f4 if False else 0x6f128331, 'call 0x6f12a370', 'S6_lh_wrap1')

# ---- S7 shadow 族尺寸同构四对（条数全等＋byte diff 钉）----
for (a, b, size, diff) in PAIRS:
    ia = disasm(a)
    ib = disasm(b)
    ea = extent(ia)
    eb = extent(ib)
    ba = cbytes(a, ea - a)
    bb = cbytes(b, eb - b)
    n = min(len(ba), len(bb))
    d = sum(1 for i in range(n) if ba[i] != bb[i])
    check('S7_pair_%x_%x' % (a, b),
          len(ia) == len(ib) and (ea - a) == size and (eb - b) == size and d == diff,
          'insA=%d insB=%d sizeA=%d sizeB=%d diff=%d' % (len(ia), len(ib), ea - a, eb - b, d))

# ---- S8 伴生站 extents＋vt/全局 ----
R = expect_pinned(SLOT_ALLOC2, 'S8_slotalloc_extent', 64, 0x6f12923c)
expect_ins(R, 0x6f129239, 'ret 0xc', 'S8_slotalloc_ret')
R = expect_pinned(SHADOW_CTOR, 'S8_ctor_extent', 30, 0x6f120ea6)
expect_ins(R, 0x6f120ea5, 'ret', 'S8_ctor_ret')
R = expect_pinned(CAP_ADJ, 'S8_capadj_extent', 52, 0x6f0609a1)
expect_ins(R, 0x6f06099e, 'ret 4', 'S8_capadj_ret')
R = expect_pinned(COMMIT2, 'S8_commit_extent', 33, 0x6f12d087)
expect_ins(R, 0x6f12d084, 'ret 8', 'S8_commit_ret')
R = expect_pinned(ENUM2, 'S8_enum_extent', 29, 0x6f12db63)
expect_ins(R, 0x6f12db62, 'ret', 'S8_enum_ret')
R = expect_pinned(SHADOW_DTOR, 'S8_dtor_extent', 59, 0x6f1289ef)
expect_ins(R, 0x6f1289ec, 'ret 4', 'S8_dtor_ret')
R = expect_pinned(CLEAN2, 'S8_clean_extent', 53, 0x6f1229ec)
expect_ins(R, 0x6f1229eb, 'ret', 'S8_clean_ret')
R = expect_pinned(GLOB_CALL, 'S8_globcall_extent', 50, 0x6f12d399)
expect_ins(R, 0x6f12d396, 'ret 4', 'S8_globcall_ret')
slots = struct.unpack_from('<4I', DATA, va2off(VT_SHADOW2))
check('S8_vt_shadow2_slots', slots == (0x6f128bd0, 0x6f128df0, 0x6f1256d0, 0x6f1278b0),
      str([hex(x) for x in slots]))
for g in (0x6fbc6b34, 0x6fbc6b38, 0x6fbc6b44, 0x6fbc6ac8, 0x6fbc6af0):
    try:
        va2off(g)
        mapped = True
    except SystemExit:
        mapped = False
    check('S8_glob_%x_bss' % g, not mapped, 'expected BSS unmapped')

# ---- 摘要 ----
SUM.append('RENDER-MTX18-EV zero-bridge probe (worldrender ledger w44 round 144, MTX17 relay)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 census: chana E8x1@6f1281c0 / poollookup E8x2 / release2 E8x4 / globcall E8x2 / imm32 zero')
SUM.append('S2 chan-A body: 121 ins [0x6f1284e0,0x6f128652) 370B ret8 SEH thunk 6f8b9218')
SUM.append('S3 pool lookup: 61 ins [0x6f12b740,0x6f12b7dc) 156B ret8 SEH thunk 6f8b92f0')
SUM.append('S4 release2: 46 ins [0x6f12d910,0x6f12d989) 121B bare ret4')
SUM.append('S5 named lookup 6f12b630 re-pin 49/112B (e0326/e0281 既档·same-family pairing)')
SUM.append('S6 wrappers: pred8 8/19B boolify, wrap1 13/28B, wrap2 29/57B, aa60 91/281B re-pin')
SUM.append('S7 shadow-family pairs: 1291a0<->778f90 diff4 / 120e30<->777290 diff5 / '
           '128960<->778e10 diff2 / 122970<->777420 diff8 (ins-equal)')
SUM.append('S8 stations + vt 6f9617e8 {6f128bd0,6f128df0,6f1256d0,6f1278b0} + globals BSS')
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
