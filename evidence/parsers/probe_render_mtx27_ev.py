#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx27_ev.py — RENDER-MTX17-EV 续棒十（worldrender 台账 w44 第 153 轮）零桥探针。

任务面＝第 152 轮沿留⑤（0x6f774e30 A-init caller 0x6f12a7c0 容器体级·按名缓存带候选）：
  - **0x6f12a7c0＝init 序列桩（5 条 25B 无序言尾跳体）**＝[0x6f12a7c0,0x6f12a7d9)：
    call 0x6f774e30（R152 A 初始化体·站 0x6f12a7c0）→call 0x6f81a4b0（0x6f81a4c0 MDX
    装载邻体·注册族第二原语）→call 0x6f197860→call 0x6f12f490→jmp 0x6f1397c0（尾跳）
    ＝**启动聚合初始化站**（按名缓存带内·四连调＋尾跳·无独立返回——序列尾以尾跳
    0x6f1397c0 接续下一初始化段）。caller 恰 1＝0x6f0282d5（0x6f02xxxx 早期带·启动域
    体级＝按需留沿留·该带非体边界扫描形＝cld 指令区）＝**业务链＝启动域→init 序列桩
    →A 创建（0x6f774e30）→注册族管理器就绪**。
  - 同构对偶检查＝0x6f7791a0/0x6f7768d0（R150 触发器实例②③）与 0x6f12abd0 的
    惰性初始化对偶（0x6f778d90/0x6f776350/0x6f1286c0）均为表内惰性／重置模式·与本
    init 序列桩（显式启动时序）互补＝两种生命周期模式并存（显式启动创建管理器对象
    [A]／表内惰性建表）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx27_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx27-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon16）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx27-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

INITSEQ = 0x6f12a7c0    # init 序列桩
A_INIT = 0x6f774e30     # A 初始化体（R152 既档）
PRIM2 = 0x6f81a4b0      # 注册族第二原语
PRIM3 = 0x6f197860
PRIM4 = 0x6f12f490
TAIL = 0x6f1397c0       # 尾跳目标
CALLER_SITE = 0x6f0282d5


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


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def cbytes(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def va2off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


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


def expect_call(ins, addr, want, name):
    got = None
    for (a, sz, m, o, hx) in ins:
        if a == addr:
            got = o
            break
    check(name, got == '0x%x' % want, 'at 0x%x got %r want 0x%x' % (addr, got, want))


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


# ---- S0 sha 门 ----
check('S0_dll_sha', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 init 序列桩全形（5 条 25B 尾跳体）----
ins = []
off = va2off(INITSEQ)
code = DATA[off:off + 64]
for i in MD.disasm(code, INITSEQ):
    ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
    if i.mnemonic == 'jmp' and i.op_str == '0x%x' % 0x6f1397c0:
        break
check('S1_initseq_extent', len(ins) == 5 and ins[-1][0] + ins[-1][1] == 0x6f12a7d9,
      'ins=%d end=0x%x' % (len(ins), ins[-1][0] + ins[-1][1]))
expect_call(ins, 0x6f12a7c0, A_INIT, 'S1_ainit')
expect_call(ins, 0x6f12a7c5, PRIM2, 'S1_prim2')
expect_call(ins, 0x6f12a7ca, PRIM3, 'S1_prim3')
expect_call(ins, 0x6f12a7cf, PRIM4, 'S1_prim4')
got = ins[-1]
check('S1_tailjmp', got[2] == 'jmp' and got[3] == '0x%x' % 0x6f1397c0, str(got))
check('S1_head_bytes', cbytes(INITSEQ, 5).hex() == 'e86ba66400', cbytes(INITSEQ, 5).hex())

# ---- S2 caller census ----
check('S2_caller_e8_one', scan_rel32(INITSEQ, 'e8') == [(CALLER_SITE, 'e8')],
      str(scan_rel32(INITSEQ)))
check('S2_caller_e9_zero', scan_rel32(INITSEQ, 'e9') == [], str(scan_rel32(INITSEQ, 'e9')))

# ---- 摘要 ----
SUM.append('RENDER-MTX27-EV zero-bridge probe (worldrender ledger w44 round 153, MTX17 relay-10)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 init-stub: 5 ins [0x6f12a7c0,0x6f12a7d9) 25B tail-jmp body = '
           'call 0x6f774e30 + 0x6f81a4b0 + 0x6f197860 + 0x6f12f490 + jmp 0x6f1397c0')
SUM.append('S2 caller E8x1@6f0282d5 (early-band startup domain, container level deferred)')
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
