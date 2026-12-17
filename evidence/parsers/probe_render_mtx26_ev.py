#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx26_ev.py — RENDER-MTX17-EV 续棒九（worldrender 台账 w44 第 152 轮）零桥探针。

任务面＝第 151 轮沿留④（全局 A 0x6fbee5d4 半边身份·R141 沿留②）：
  - **全局 A 0x6fbee5d4＝render 顶层注册/装载族的管理器指针槽**＝imm32 text 站谱恰 5＝
    {0x6f774d57·0x6f774d75·0x6f774dbe·0x6f774dde·0x6f774e36}（全部在 R141 既档顶层族内；
    与全局 B 0x6fbee5d8 的六站广域消费谱对比＝A 族内专用/B 广域）：
    ①注册臂 0x6f774d55 `mov ecx,[A]`→0x6f81a820 回调注册原语（R141 既档站 0x6f774d5b
    thunk 指针邻接）；②装载臂 0x6f774d73 `mov edx,[A]`→0x6f81a4c0 MDX 装载（R141 既档
    站 0x6f774d7b）；③teardown 0x6f774dbc `[A]` 非零检验→0x6f81a810 注销/释放原语（对偶
    0x6f81a820）；④teardown 清槽 0x6f774ddc `mov [A],0`（0x6fbee600 邻全局＋tag 0x6fa5cf28
    ＋行 0x3dd＋0x6f04d0f0·站 0x6f774de6）；⑤**A 初始化体 0x6f774e30＝3 条 11B 微体**
    （call 0x6f81a750 创建原语→mov [A],eax→ret·站 0x6f774e35）·caller 恰 1＝0x6f12a7c0
    ∈0x6f12axxx 按名缓存带（A 创建方与 R148 rehash caller 0x6f12ac49 同带＝A 生命周期
    由按名缓存带启动路径管理）。
  - 结构对（A/B 异构）＝A＝**指针槽**（[A] 解引用作 this/edx·创建/注销/清 0 三态管理）·
    B＝**容器本体**（直接作 this·0x6f7763d0 清理体 59 条 143B ret 4·caller 恰 5＝
    {0x6f7744e8·0x6f774db7∈teardown 体·0x6f775112·0x6f775b25·0x6f94d29a thunk}）。
  - **R141 沿留②名单第二成员勘正候选＝0x6f774e20＝4B getter 微体**（`mov eax,[ecx+4];
    ret` 2 条 4B·读 [容器+4]）＝caller 恰 1＝0x6f775c63∈前置哨兵体 0x6f775c50（R141/R142
    既档 11 条 38B 尾 jmp 体 extent 内）＝**getter 业务身份解出＝前置哨兵体的容器字段读取
    器**（非独立模型装载域体·与 0x6f7765a0 R150 勘正同款模式＝名单成员实为小体/微体）；
    名单余下 0x6f776b10/0x6f120694 体级仍归装载域窗原样。
  - teardown 体 [0x6f774da1,0x6f774e18) 119B 39 条＝B 容器清理（0x6f7763d0 站 0x6f774db7）
    ＋A 注销（0x6f81a810）＋A 清槽＋0x6fbee600/tag 0x6fa5cf28/行 0x3dd/0x6f04d0f0＝
    **注册族 teardown 序**（B 先 A 后）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/imm32 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx26_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx26-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon15）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx26-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

ORCH = 0x6f774d40        # render 顶层注册体（R141 既档）
TEARDOWN = 0x6f774da1    # teardown 体
GETTER = 0x6f774e20      # 4B getter 微体（R141 名单成员勘正候选）
A_INIT = 0x6f774e30      # A 初始化体（3 条 11B）
PRECHK = 0x6f775c50      # 前置哨兵体（R141/R142 既档）
GLOB_A = 0x6fbee5d4
GLOB_B = 0x6fbee5d8
BCLEAN = 0x6f7763d0      # B 容器清理体
REG_PRIM = 0x6f81a820    # 回调注册原语（R141 既档）
LOAD_PRIM = 0x6f81a4c0   # MDX 装载（R141 既档）
UNREG_PRIM = 0x6f81a810  # 注销/释放原语
CREATE_PRIM = 0x6f81a750  # 创建原语
NOTIFY = 0x6f04d0f0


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

# ---- S1 全局 A/B imm32 站谱 ----
check('S1_globA_five', [a for n, a in scan_imm32(GLOB_A) if n == 'text'] ==
      [0x6f774d57, 0x6f774d75, 0x6f774dbe, 0x6f774dde, 0x6f774e36],
      str(scan_imm32(GLOB_A)))
check('S1_globB_six', [a for n, a in scan_imm32(GLOB_B) if n == 'text'] ==
      [0x6f018261, 0x6f774db3, 0x6f775c52, 0x6f775fa7, 0x6f94d284, 0x6f94d28f],
      str(scan_imm32(GLOB_B)))

# ---- S2 五站语境钉 ----
R = expect_pinned(ORCH, 'S2_orch_extent', 38, 0x6f774da1)
expect_ins(R, 0x6f774d55, 'mov ecx, dword ptr [0x6fbee5d4]', 'S2_regarm_load')
expect_ins(R, 0x6f774d73, 'mov edx, dword ptr [0x6fbee5d4]', 'S2_loadarm_load')
R = expect_pinned(TEARDOWN, 'S2_teardown_extent', 39, 0x6f774e18)
expect_ins(R, 0x6f774dbc, 'mov ecx, dword ptr [0x6fbee5d4]', 'S2_td_load')
expect_call(R, 0x6f774dc6, UNREG_PRIM, 'S2_td_unreg')
expect_ins(R, 0x6f774ddc, 'mov dword ptr [0x6fbee5d4], 0', 'S2_td_clear')
expect_ins(R, 0x6f774dd7, 'mov ecx, 0x6fbee600', 'S2_td_glob600')
expect_call(R, 0x6f774db7, BCLEAN, 'S2_td_bclean')
R = expect_pinned(A_INIT, 'S2_ainit_extent', 3, 0x6f774e3b)
expect_call(R, 0x6f774e30, CREATE_PRIM, 'S2_ainit_create')
expect_ins(R, 0x6f774e35, 'mov dword ptr [0x6fbee5d4], eax', 'S2_ainit_store')

# ---- S3 census（A-init/B-clean/getter）----
check('S3_ainit_e8_one', scan_rel32(A_INIT, 'e8') == [(0x6f12a7c0, 'e8')], str(scan_rel32(A_INIT)))
check('S3_ainit_e9_zero', scan_rel32(A_INIT, 'e9') == [], str(scan_rel32(A_INIT, 'e9')))
check('S3_bclean_e8_five', scan_rel32(BCLEAN, 'e8') ==
      [(0x6f7744e8, 'e8'), (0x6f774db7, 'e8'), (0x6f775112, 'e8'), (0x6f775b25, 'e8'),
       (0x6f94d29a, 'e8')], str(scan_rel32(BCLEAN)))
check('S3_getter_e8_one', scan_rel32(GETTER, 'e8') == [(0x6f775c63, 'e8')], str(scan_rel32(GETTER)))

# ---- S4 名单勘正候选＝getter 微体＋前置哨兵容器复钉 ----
R = expect_pinned(GETTER, 'S4_getter_extent', 2, 0x6f774e24)
expect_ins(R, 0x6f774e20, 'mov eax, dword ptr [ecx + 4]', 'S4_getter_read')
expect_ins(R, 0x6f774e23, 'ret', 'S4_getter_ret')
R = expect_pinned(PRECHK, 'S4_prechk_extent', 11, 0x6f775c76)
expect_call(R, 0x6f775c63, GETTER, 'S4_prechk_getter')

# ---- S5 B 清理体 extent（59/143B ret 4）----
R = expect_pinned(BCLEAN, 'S5_bclean_extent', 59, 0x6f77645f)

# ---- 摘要 ----
SUM.append('RENDER-MTX26-EV zero-bridge probe (worldrender ledger w44 round 152, MTX17 relay-9)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 glob A imm32 five sites (orch-family only) / glob B six sites (wide)')
SUM.append('S2 contexts: reg-arm load / load-arm load / teardown unreg+clear / A-init 3/11B')
SUM.append('S3 census: A-init E8x1@6f12a7c0 (named-cache band) / B-clean E8x5 / getter E8x1@6f775c63')
SUM.append('S4 getter 0x6f774e20 = 2/4B micro (R141 list member 2nd correction candidate); '
           'prechk caller re-pin')
SUM.append('S5 B-clean 59/143B ret4 extent')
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
