#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx24_ev.py — RENDER-MTX17-EV 续棒七（worldrender 台账 w44 第 150 轮）零桥探针。

任务面＝第 149 轮沿留④（CAnimNameHash 侧渐进触发器同构实例·0x6f77xxxx 区）：
  - CAnimNameHash 侧桶表管理五件套同构闭环（0x6f777xx–0x6f77axxx 区·全部 R143–R149
    CModelNameHash/CAnimNameHash 链同构镜像）＝渐进触发器 0x6f7791a0（53 条 137B ret 4·
    **byte-diff 2/137 vs 0x6f12abd0**＝近逐字节同构）·rehash 体 0x6f778b00（208 条 554B
    ret 4＝0x6f127c20 同构尺寸全同）·resize 体 0x6f779c60（97 条 245B ret 4＝0x6f12d4a0
    同构）·惰性初始化 0x6f778d90（36 条 85B 裸 ret＝0x6f1286c0 同构·掩码 3/4 桶/逐桶哨
    兵）·unlink 0x6f77a0c0（29 条 67B＝0x6f12db20 同构·R143 既档 extent 零漂移复钉·
    多语境复用）。caller 全谱各恰 1/E9 零/imm32 零＝{触发器←0x6f778fae∈槽分配体·
    rehash←0x6f779219∈触发器（站同构 R149 0x6f12ac49）·resize←{0x6f778bc1∈rehash 体
    （站同构 R148 0x6f127ce1）·0x6f778da8∈惰性初始化（站同构 R148 0x6f1286d8）}·
    惰性初始化←0x6f778f9e∈槽分配体（站同构 R148 0x6f1291ae·首插惰性触发）}。
  - **第三处渐进触发器实例 0x6f7768d0**＝53 条 [0x6f7768d0,0x6f776959) 137B ret 4（同头
    558bec8bd1578b7a2481·cap 0x1fff 门站 0x6f7768d9）＝**三实例互 byte-diff 各 2/137**
    （0x6f7791a0↔0x6f12abd0＝2·0x6f7768d0↔0x6f12abd0＝2·0x6f7768d0↔0x6f7791a0＝2）＝
    同模板三编译实例；caller 恰 1＝0x6f7765be∈**0x6f7765a0 槽分配体**＝活站非死码
    （R142 死码候选带邻域·0x6f776890 系标签桩带扩谱澄清）。
  - **第四实例槽分配体 0x6f7765a0＝R141 沿留②名单成员业务身份勘正候选**＝64 条
    [0x6f7765a0,0x6f77663c) 156B ret 0xc＝与 0x6f778f90/0x6f1291a0 逐指令同形（[+0x24]
    ==-1 门→惰性初始化 0x6f776350→渐进触发器 0x6f7768d0（站 0x6f7765be）→vt+4 插入）
    ＝**NameHash 模板第四实例槽分配体（第三处惰性初始化 0x6f776350 36 条 85B·首 85B
    diff 4/85 vs 0x6f778d90·内含 resize 0x6f776f60＋摘除 0x6f7770e0 两站＝第三对偶）**；
    caller 恰 3＝{0x6f775fae·0x6f77696f·0x6f7769dc}＝活体三使用站。**勘正候选＝R141
    沿留②名单成员 0x6f7765a0 非独立模型装载域体＝NameHash 模板第四实例槽分配体**
    （业务身份由本刀 caller 链解出·归属窗裁定）＝R141 沿留②其余成员（0x6f776b10/
    0x6f774e20/0x6f120694）体级仍归装载域窗原样。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/imm32 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx24_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx24-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon13–14）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx24-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

TRIG2 = 0x6f7791a0       # CAnimNameHash 侧渐进触发器（实例②）
REHASH2 = 0x6f778b00     # rehash 体实例②
RESIZE2 = 0x6f779c60     # resize 体实例②
LAZY2 = 0x6f778d90       # 惰性初始化实例②
UNLINK2 = 0x6f77a0c0     # unlink 实例②（R143 既档 extent）
TRIG3 = 0x6f7768d0       # 第三处渐进触发器实例
SLOTA4 = 0x6f7765a0      # 第四实例槽分配体（R141 沿留②名单成员）
LAZY3 = 0x6f776350       # 第三处惰性初始化
RESIZE3 = 0x6f776f60     # 实例③ resize
UNLINK3 = 0x6f7770e0     # 实例③ unlink
TRIG1 = 0x6f12abd0       # R149 触发器（既档）
STORM590 = 0x6f120694    # Storm.dll!Ordinal_590 直槽（R146 解名）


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

# ---- S1 caller 全谱（五件套各恰 1/E9 零/imm32 零）----
check('S1_trig2_e8_one', scan_rel32(TRIG2, 'e8') == [(0x6f778fae, 'e8')], str(scan_rel32(TRIG2)))
check('S1_rehash2_e8_one', scan_rel32(REHASH2, 'e8') == [(0x6f779219, 'e8')], str(scan_rel32(REHASH2)))
check('S1_resize2_e8_two', scan_rel32(RESIZE2, 'e8') ==
      [(0x6f778bc1, 'e8'), (0x6f778da8, 'e8')], str(scan_rel32(RESIZE2)))
check('S1_lazy2_e8_one', scan_rel32(LAZY2, 'e8') == [(0x6f778f9e, 'e8')], str(scan_rel32(LAZY2)))
check('S1_trig3_e8_one', scan_rel32(TRIG3, 'e8') == [(0x6f7765be, 'e8')], str(scan_rel32(TRIG3)))
check('S1_lazy3_e8_one', scan_rel32(LAZY3, 'e8') == [(0x6f7765ae, 'e8')], str(scan_rel32(LAZY3)))
check('S1_slota4_e8_three', scan_rel32(SLOTA4, 'e8') ==
      [(0x6f775fae, 'e8'), (0x6f77696f, 'e8'), (0x6f7769dc, 'e8')], str(scan_rel32(SLOTA4)))
for nm, t in (('trig2', TRIG2), ('rehash2', REHASH2), ('resize2', RESIZE2),
              ('lazy2', LAZY2), ('trig3', TRIG3), ('lazy3', LAZY3)):
    check('S1_%s_e9_zero' % nm, scan_rel32(t, 'e9') == [], str(scan_rel32(t, 'e9')))
    check('S1_%s_imm32_zero' % nm, scan_imm32(t) == [], str(scan_imm32(t)))

# ---- S2 渐进触发器同构三实例 byte-diff（各 2/137）----
for a, b in ((TRIG2, TRIG1), (TRIG3, TRIG1), (TRIG3, TRIG2)):
    ba = cbytes(a, 137)
    bb = cbytes(b, 137)
    d = sum(1 for i in range(137) if ba[i] != bb[i])
    check('S2_diff_%x_%x' % (a, b), d == 2, 'diff=%d' % d)
R = expect_pinned(TRIG2, 'S2_trig2_extent', 53, 0x6f779229)
expect_ins(R, 0x6f7791a9, 'cmp edi, 0x1fff', 'S2_trig2_cap')
expect_ins(R, 0x6f779208, 'lea eax, [edi*2 + 2]', 'S2_trig2_dbl')
expect_call(R, 0x6f779219, REHASH2, 'S2_trig2_rehash')
R = expect_pinned(TRIG3, 'S2_trig3_extent', 53, 0x6f776959)
expect_ins(R, 0x6f7768d9, 'cmp edi, 0x1fff', 'S2_trig3_cap')
expect_ins(R, 0x6f776938, 'lea eax, [edi*2 + 2]', 'S2_trig3_dbl')
expect_call(R, 0x6f776949, 0x6f775d60, 'S2_trig3_rehash')
R = expect_pinned(REHASH2, 'S2_rehash2_extent', 208, 0x6f778d2a)
expect_call(R, 0x6f778bc1, RESIZE2, 'S2_rehash2_resize')
R = expect_pinned(RESIZE2, 'S2_resize2_extent', 97, 0x6f779d55)
R = expect_pinned(0x6f775d60, 'S2_rehash4_extent', 208, 0x6f775f8a)
ba4 = cbytes(0x6f775d60, 554)
bb4 = cbytes(0x6f127c20, 554)
d4 = sum(1 for i in range(554) if ba4[i] != bb4[i])
check('S2_rehash4_diff', d4 == 4, 'diff=%d' % d4)

# ---- S3 惰性初始化两实例＋第三对偶站 ----
R = expect_pinned(LAZY2, 'S3_lazy2_extent', 36, 0x6f778de5)
expect_ins(R, 0x6f778da1, 'mov dword ptr [esi + 0x24], 3', 'S3_lazy2_mask')
expect_call(R, 0x6f778da8, RESIZE2, 'S3_lazy2_resize')
expect_call(R, 0x6f778dbd, UNLINK2, 'S3_lazy2_unlink')
R = expect_pinned(LAZY3, 'S3_lazy3_extent', 36, 0x6f7763a5)
expect_call(R, 0x6f776368, RESIZE3, 'S3_lazy3_resize')
expect_call(R, 0x6f77637d, UNLINK3, 'S3_lazy3_unlink')
ba = cbytes(LAZY3, 85)
bb = cbytes(LAZY2, 85)
d = sum(1 for i in range(85) if ba[i] != bb[i])
check('S3_lazy3_diff', d == 4, 'diff=%d' % d)
R = expect_pinned(UNLINK2, 'S3_unlink2_extent', 29, 0x6f77a103)
R = expect_pinned(UNLINK3, 'S3_unlink3_extent', 29, 0x6f777123)
expect_ins(R, 0x6f777122, 'ret', 'S3_unlink3_ret')

# ---- S4 第四实例槽分配体全形（64 条 156B ret 0xc）----
R = expect_pinned(SLOTA4, 'S4_slota4_extent', 64, 0x6f77663c)
expect_ins(R, 0x6f7765a8, 'cmp dword ptr [esi + 0x24], -1', 'S4_slota4_gate')
expect_call(R, 0x6f7765ae, LAZY3, 'S4_slota4_lazy')
expect_call(R, 0x6f7765be, TRIG3, 'S4_slota4_trig')
expect_ins(R, 0x6f776639, 'ret 0xc', 'S4_slota4_ret')
R = expect_pinned(RESIZE3, 'S4_resize3_extent', 97, 0x6f777055)
expect_ins(R, 0x6f777052, 'ret 4', 'S4_resize3_ret')
expect_call(R, 0x6f776fff, UNLINK3, 'S4_resize3_unlink')

# ---- S5 实例②槽分配体复钉（R143 既档 extent·站钉补全）----
R = expect_pinned(0x6f778f90, 'S5_slota2_extent', 64, 0x6f77902c)
expect_ins(R, 0x6f778f98, 'cmp dword ptr [esi + 0x24], -1', 'S5_slota2_gate')
expect_call(R, 0x6f778f9e, LAZY2, 'S5_slota2_lazy')
expect_call(R, 0x6f778fae, TRIG2, 'S5_slota2_trig')
expect_ins(R, 0x6f779029, 'ret 0xc', 'S5_slota2_ret')

# ---- 摘要 ----
SUM.append('RENDER-MTX24-EV zero-bridge probe (worldrender ledger w44 round 150, MTX17 relay-7)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 census: trig2 E8x1 / rehash2 E8x1 / resize2 E8x2 / lazy2 E8x1 / trig3 E8x1 / '
           'lazy3 E8x1 / slota4 E8x3; E9+imm32 zero')
SUM.append('S2 trigger twins byte-diff 2/137 pairwise (three instances); rehash2 208/554B; '
           'rehash4 0x6f775d60 208/554B diff4; resize2 97/245B')
SUM.append('S3 lazy twins: lazy2 36/85B (resize2+unlink2); lazy3 36/85B diff4 (resize3+unlink3)')
SUM.append('S4 slota4 0x6f7765a0 = 64/156B ret0xc fourth-instance slot allocator (R141 list member)')
SUM.append('S5 slota2 0x6f778f90 re-pin 64/156B (R143 archived extent, full stations)')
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
