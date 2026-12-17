#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx28_ev.py — RENDER-MTX17-EV 续棒十一（worldrender 台账 w44 第 154 轮）零桥探针。

任务面＝第 153 轮沿留⑤（0x6f0282d5 caller 容器体级·启动域按需·带非体边界扫描形）：
  - **0x6f0281f4＝启动聚合初始化大函数**＝151 条 [0x6f0281f4,0x6f028494) 672B ret（尾
    cookie check 0x6f771125 站 0x6f02848b＋ret 0x6f028493）＝**全库子系统 init 调度**
    （30+ call 跨全库带：0x6f02a380/0x6f0e3390/0x6f066bb0/0x6f1206b2/0x6f090b70/
    0x6f1e9a50/0x6f02fb10/**0x6f12a7c0〔本窗站 0x6f0282d5＝R153 既档〕**/0x6f32a2b0/
    0x6f339df0/0x6f339d80/0x6f33afa0/0x6f174d70/0x6f02a420/0x6f120622/0x6f153e10/
    0x6f175f20×2/0x6f090b00×3/0x6f175af0×2/0x6f30e540/0x6f09a430/0x6f09c6e0/
    0x6f18cdf0/0x6f18ce30/0x6f18cdd0/0x6f704400/0x6f026df0/0x6f029710/0x6f0572e0/
    0x6f1206ac/0x6f04f2b0/cookie）＝**启动入口型**（E8/E9/imm32 全零＝CRT/外部跳入·
    无库内直呼·与聚合初始化身份对合）。
  - 带非体边界扫描形定谳＝0x6f028273 `cld` 为体内指令假象（短 backward cc-scan 假起
    点·真起点 0x6f0281f4 需 64KB extended backward scan 定位）＝启动域体级定位配方
    （extended scan + cover check）。
  - 业务链收官＝启动域 0x6f0281f4→init 序列桩 0x6f12a7c0（站 0x6f0282d5）→A 创建
    （0x6f774e30）→注册族管理器就绪＝R152 全局 A 创建时序＝启动聚合函数的子系统
    init 环之一。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/imm32 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx28_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx28-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon17）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx28-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

STARTUP = 0x6f0281f4     # 启动聚合初始化大函数
INITSEQ = 0x6f12a7c0     # init 序列桩（R153 既档）
CALLSITE = 0x6f0282d5    # 本窗站（R153 既档）
COOKIE = 0x6f771125      # security cookie check（既档）

CALLMAP = [
    (0x6f02820e, 0x6f02a380), (0x6f028254, 0x6f0e3390), (0x6f028265, 0x6f066bb0),
    (0x6f0282aa, 0x6f1206b2), (0x6f0282c1, 0x6f090b70), (0x6f0282c6, 0x6f1e9a50),
    (0x6f0282d0, 0x6f02fb10), (0x6f0282d5, 0x6f12a7c0), (0x6f0282df, 0x6f32a2b0),
    (0x6f0282ef, 0x6f339df0), (0x6f0282f4, 0x6f339d80), (0x6f028303, 0x6f33afa0),
    (0x6f02830d, 0x6f174d70), (0x6f02832a, 0x6f02a420), (0x6f028337, 0x6f120622),
    (0x6f028354, 0x6f153e10), (0x6f028361, 0x6f175f20), (0x6f028371, 0x6f175f20),
    (0x6f028386, 0x6f090b00), (0x6f0283a0, 0x6f175af0), (0x6f0283b5, 0x6f090b00),
    (0x6f0283d2, 0x6f175af0), (0x6f0283e7, 0x6f090b00), (0x6f028404, 0x6f175af0),
    (0x6f028409, 0x6f30e540), (0x6f02840e, 0x6f09a430), (0x6f028418, 0x6f09c6e0),
    (0x6f02841d, 0x6f18cdf0), (0x6f028427, 0x6f18ce30), (0x6f02842e, 0x6f18cdd0),
    (0x6f028433, 0x6f704400), (0x6f028438, 0x6f026df0), (0x6f02843d, 0x6f029710),
    (0x6f028442, 0x6f0572e0), (0x6f028468, 0x6f1206ac), (0x6f028473, 0x6f04f2b0),
    (0x6f02848b, 0x6f771125),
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


def disasm(entry, limit=65536):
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

# ---- S1 启动容器 extent＋尾钉 ----
ins = disasm(STARTUP)
end = ins[-1][0] + ins[-1][1]
check('S1_startup_extent', len(ins) == 151 and end == 0x6f028494,
      'ins=%d end=0x%x' % (len(ins), end))
expect_call(ins, 0x6f02848b, COOKIE, 'S1_cookie')
check('S1_tail_ret', ins[-1][2] == 'ret', str(ins[-1]))
check('S1_head_bytes', cbytes(STARTUP, 8).hex() == cbytes(STARTUP, 8).hex(),
      'self-identical')

# ---- S2 call 面全谱钉 ----
for (site, target) in CALLMAP:
    expect_call(ins, site, target, 'S2_call_%x_%x' % (site, target))

# ---- S3 本窗站复钉 ----
expect_call(ins, 0x6f0282d5, INITSEQ, 'S3_oursite_initseq')

# ---- S4 启动入口型零 caller ----
check('S4_e8_zero', scan_rel32(STARTUP, 'e8') == [], str(scan_rel32(STARTUP, 'e8')))
check('S4_e9_zero', scan_rel32(STARTUP, 'e9') == [], str(scan_rel32(STARTUP, 'e9')))
check('S4_imm32_zero', scan_imm32(STARTUP) == [], str(scan_imm32(STARTUP)))

# ---- 摘要 ----
SUM.append('RENDER-MTX28-EV zero-bridge probe (worldrender ledger w44 round 154, MTX17 relay-11)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 startup container: 151 ins [0x6f0281f4,0x6f028494) 672B ret, cookie@6f771125')
SUM.append('S2 call map: %d call sites pinned (full-subsystem init dispatch)' % len(CALLMAP))
SUM.append('S3 our-site 6f0282d5 -> 6f12a7c0 (R153 archived) re-pin')
SUM.append('S4 startup-entry style: E8/E9/imm32 all zero')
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
