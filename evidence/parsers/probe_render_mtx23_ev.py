#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx23_ev.py — RENDER-MTX17-EV 续棒六（worldrender 台账 w44 第 149 轮）零桥探针。

任务面＝第 148 轮沿留④（0x6f12abd0 体级·归属勘正候选）：
  - 0x6f12abd0 own-body＝53 条 [0x6f12abd0,0x6f12ac59) 137B ret 4＝**CAnimNameHash/
    CModelNameHash 渐进式 rehash 触发器（桶越界检查）**＝(ecx=edx=容器·arg=桶下标 idx)：
    ①掩码上限门 edi=[edx+0x24]≥0x1fff（8191＝8192 桶上界）→eax=0 拒扩；
    ②预算扣减 [edx+0x10]（负载计数）>3 则减 3 否则清 0；
    ③桶址=[edx+0x1c]+idx*12→桶框 [+8]（计数）≤0→eax=0（空桶无需迁移）；
    ④迁移环 [edx+0x10] inc·>0xd（13）→**触发倍容 rehash：新桶数=掩码*2+2（lea eax,
    [edi*2+2]）→[edx+0x10]=0→push→call 0x6f127c20（R148 rehash 体·站 0x6f12ac49）→
    eax=1**；预算≤13→渐进走链迁移（走 [桶框+4 链头] 链·eax=0 未完）。
    caller 恰 1＝0x6f1291be∈旗 0x20 槽分配体 0x6f1291a0 extent（R144 既档）＝插入路径
    渐进检查·E9 零。
  - 业务正名链收官＝**渐进式 rehash 哈希表（Storm 风格 incremental rehash）**＝
    CModelNameHash×CAnimNameHash 同模板：插入（槽分配 0x6f1291a0/0x6f778f90）→每次插入
    调 0x6f12abd0 渐进检查（桶超限→倍容全量 rehash 0x6f127c20·否则逐步迁移）→查询
    （桶查 0x6f12b630/0x6f12b6a0/0x6f12b740 三实例）。
  - 域归属勘正候选成立＝0x6f12abd0 属 **e0302 域**（NameHash 族模板共用 helper·调
    CAnimNameHash rehash 0x6f127c20＋被 CModelNameHash 槽分配体调＝横跨两实例共用）＝
    R148「e0326 域候选」措辞勘正（非按名缓存条目机制实现·e0326 域＝0x6f12b630 系桶查/
    条目机制）。
  - 常量钉＝掩码上限 0x1fff（8192 桶）·预算扣减 3·渐进触发阈 0xd（13）·倍容公式
    新桶数=掩码*2+2（新掩码=旧掩码*2+1＝2^(k+1)-1 形）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/imm32 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx23_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx23-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon13）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx23-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

INC_REHASH = 0x6f12abd0   # 渐进式 rehash 触发器
REHASH = 0x6f127c20       # rehash 体（R148 既档）
SLOTA2 = 0x6f1291a0       # 旗 0x20 槽分配体（R144 既档）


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
check('S1_e8_one', scan_rel32(INC_REHASH, 'e8') == [(0x6f1291be, 'e8')], str(scan_rel32(INC_REHASH)))
check('S1_e9_zero', scan_rel32(INC_REHASH, 'e9') == [], str(scan_rel32(INC_REHASH, 'e9')))
check('S1_imm32_zero', scan_imm32(INC_REHASH) == [], str(scan_imm32(INC_REHASH)))

# ---- S2 own-body 全形站钉（53 条 137B ret 4）----
R = expect_pinned(INC_REHASH, 'S2_extent', 53, 0x6f12ac59)
expect_ins(R, 0x6f12abd3, 'mov edx, ecx', 'S2_this')
expect_ins(R, 0x6f12abd6, 'mov edi, dword ptr [edx + 0x24]', 'S2_mask')
expect_ins(R, 0x6f12abd9, 'cmp edi, 0x1fff', 'S2_cap_gate')
expect_ins(R, 0x6f12abe5, 'ret 4', 'S2_ret_reject')
expect_ins(R, 0x6f12abe8, 'mov eax, dword ptr [edx + 0x10]', 'S2_budget')
expect_ins(R, 0x6f12abeb, 'cmp eax, 3', 'S2_budget_gate')
expect_ins(R, 0x6f12abf0, 'add eax, -3', 'S2_budget_dec')
expect_ins(R, 0x6f12abf8, 'mov dword ptr [edx + 0x10], 0', 'S2_budget_zero')
expect_ins(R, 0x6f12abff, 'mov eax, dword ptr [ebp + 8]', 'S2_arg_idx')
expect_ins(R, 0x6f12ac03, 'lea ecx, [eax + eax*2]', 'S2_bucket_idx')
expect_ins(R, 0x6f12ac09, 'lea esi, [eax + ecx*4]', 'S2_bucket_ptr')
expect_ins(R, 0x6f12ac0c, 'mov ecx, dword ptr [esi + 8]', 'S2_bucket_count')
expect_ins(R, 0x6f12ac11, 'jle 0x6f12ac30', 'S2_empty_gate')
expect_ins(R, 0x6f12ac13, 'inc dword ptr [edx + 0x10]', 'S2_budget_inc')
expect_ins(R, 0x6f12ac16, 'cmp dword ptr [edx + 0x10], 0xd', 'S2_trigger_gate')
expect_ins(R, 0x6f12ac1a, 'ja 0x6f12ac38', 'S2_trigger_ja')
expect_ins(R, 0x6f12ac38, 'lea eax, [edi*2 + 2]', 'S2_dbl_formula')
expect_ins(R, 0x6f12ac3f, 'mov dword ptr [edx + 0x10], 0', 'S2_budget_reset')
expect_call(R, 0x6f12ac49, REHASH, 'S2_rehash_call')
expect_ins(R, 0x6f12ac4f, 'mov eax, 1', 'S2_ret_one')
expect_ins(R, 0x6f12ac56, 'ret 4', 'S2_ret_done')
expect_ins(R, 0x6f12ac35, 'ret 4', 'S2_ret_prog')

# ---- S3 caller 容器复钉（旗 0x20 槽分配体·R144 既档 extent）----
R = expect_pinned(SLOTA2, 'S3_slota2_extent', 64, 0x6f12923c)
expect_call(R, 0x6f1291be, INC_REHASH, 'S3_slota2_inccheck')

# ---- 摘要 ----
SUM.append('RENDER-MTX23-EV zero-bridge probe (worldrender ledger w44 round 149, MTX17 relay-6)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 census: inc-rehash-trigger E8x1@6f1291be / E9 zero / imm32 zero')
SUM.append('S2 body: 53 ins [0x6f12abd0,0x6f12ac59) 137B ret4 = incremental rehash trigger '
           '(cap 0x1fff, budget 3/13, double formula mask*2+2)')
SUM.append('S3 caller container: slota2 [0x6f1291a0,0x6f12923c) 64 re-pin (insert-path check)')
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
