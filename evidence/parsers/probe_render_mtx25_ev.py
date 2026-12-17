#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx25_ev.py — RENDER-MTX17-EV 续棒八（worldrender 台账 w44 第 151 轮）零桥探针。

任务面＝第 150 轮沿留④（实例③槽分配体 0x6f7765a0 三 caller 站容器体级）：
  - CONT-a 0x6f775f90＝**R141 事实 88 既档「句柄登记体 FUN_6f775f90」命中**（42 条
    [0x6f775f90,0x6f775ff9) 105B 裸 ret·本刀零重证 extent/站级复钉＋caller 链闭环登记）＝
    (ecx=ebx=名串·edx=域对象 out)＝Storm!590 normalize→esi=键→**ecx=全局 B 0x6fbee5d8
    （stpl.h 名哈希容器单例·站 0x6f775fa6）**→call 0x6f7765a0（第四实例槽分配·站
    0x6f775fae）→记录槽 edi→[edi]=esi 键→名串槽 [edi+0x14] 管理（旧柄≠新柄→
    {push 0·行 0xad7·tag 0x6f9518fc stpl.h·旧柄·call 0x6f1205ce} 释放→行 0xad8·
    call 0x6f120688 分配新柄→[edi+0x14]=新柄）→edx 域对象→call 0x6f04f200（TRef 引用
    获取既档·站 0x6f775fea）→[edi+0x18]=TRef。caller 恰 1＝0x6f774d91∈render 顶层注册
    体 FUN_6f774d40（R141 既档 extent [0x6f774d40,0x6f774da1) 38 条零漂移复钉）＝
    **caller 链闭环＝句柄登记体→第四实例槽分配体→NameHash 族链（R147–R150）接通**。
  - CONT-b 0x6f776960＝32 条 [0x6f776960,0x6f7769b3) 83B ret 0x10＝同款名登记包装（四栈
    参版·无 TRef 臂·normalize 在 caller 侧）＝**死码候选**（E8/E9/imm32/abs 全零四通道）。
  - CONT-c 0x6f7769c0＝38 条 [0x6f7769c0,0x6f776a1e) 94B ret 0xc＝同款＋**normalize 内联**
    （0x6f120694 站 0x6f7769cc）＝**死码候选**（同四通道全零）。两死码候选与活体
    0x6f775f90 同构＝模板死码变体带扩谱（间接 vt 引用归运行期他机窗）。
  - 全局 B 0x6fbee5d8 业务身份勘正候选补强＝**stpl.h 名哈希容器单例（第四实例）**＝
    imm32 text 站谱恰 6＝{0x6f018261 早期带体·0x6f774db3∈render 顶层注册体（R141 既档）·
    0x6f775c52∈前置哨兵体（R141/R142 既档）·0x6f775fa7∈句柄登记体（本刀）·0x6f94d284/
    0x6f94d28f thunk 区两站}＝**R141 沿留②「全局 A/B 双管理器身份」B 半边闭合**（B＝
    stpl.h 名哈希容器·A 0x6fbee5d4 半边仍沿留）。
  - 0x6f120688＝FF25 直槽 jmp [IAT 0x6f94e6b8]＝**Storm.dll!Ordinal_507**（导入表机器解
    析·分配形·配对 509/590 同带既档）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋导入表解析＋E8/imm32/abs 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx25_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx25-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon14）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx25-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

HANDLE_REG = 0x6f775f90   # 句柄登记体（R141 事实 88 既档）
WRAP_B = 0x6f776960       # 死码候选·四栈参版
WRAP_C = 0x6f7769c0       # 死码候选·normalize 内联版
ORCH = 0x6f774d40         # render 顶层注册体（R141 既档）
SLOTA4 = 0x6f7765a0       # 第四实例槽分配体（R150 既档）
GLOB_B = 0x6fbee5d8       # stpl.h 名哈希容器单例（全局 B）
TAG_STPL = 0x6f9518fc     # stpl.h（既档）
STORM_FREE = 0x6f1205ce
STORM_507 = 0x6f120688    # Storm.dll!Ordinal_507 直槽
STORM590 = 0x6f120694     # Storm.dll!Ordinal_590 直槽（R146 解名）
TREF = 0x6f04f200         # TRef 引用获取（既档）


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
IMAGE_BASE = (lambda e: struct.unpack_from('<I', DATA, e + 24 + 28)[0])(struct.unpack_from('<I', DATA, 0x3C)[0])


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


def resolve_import(slot):
    e = struct.unpack_from('<I', DATA, 0x3C)[0]
    optsz = struct.unpack_from('<H', DATA, e + 20)[0]
    imp_rva = struct.unpack_from('<I', DATA, e + 24 + 96 + 8)[0]
    d = va2off(IMAGE_BASE + imp_rva)
    while True:
        ilt, ts, fc, name_rva, ft = struct.unpack_from('<IIIII', DATA, d)
        if ilt == 0 and ft == 0:
            break
        dllname = cstrz(IMAGE_BASE + name_rva).decode('ascii', 'replace')
        i = 0
        while True:
            intv = struct.unpack_from('<I', DATA, va2off(IMAGE_BASE + ilt) + 4 * i)[0]
            if intv == 0:
                break
            if IMAGE_BASE + ft + 4 * i == slot:
                if intv & 0x80000000:
                    return (dllname, intv & 0x7fffffff)
            i += 1
        d += 20
    return None


# ---- S0 sha 门 ----
check('S0_dll_sha', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 caller 全谱＋死码候选 ----
check('S1_handlereg_e8_one', scan_rel32(HANDLE_REG, 'e8') == [(0x6f774d91, 'e8')],
      str(scan_rel32(HANDLE_REG)))
check('S1_handlereg_e9_zero', scan_rel32(HANDLE_REG, 'e9') == [], str(scan_rel32(HANDLE_REG, 'e9')))
for nm, t in (('wrapb', WRAP_B), ('wrapc', WRAP_C)):
    check('S1_%s_e8_zero' % nm, scan_rel32(t, 'e8') == [], str(scan_rel32(t, 'e8')))
    check('S1_%s_e9_zero' % nm, scan_rel32(t, 'e9') == [], str(scan_rel32(t, 'e9')))
    check('S1_%s_imm32_zero' % nm, scan_imm32(t) == [], str(scan_imm32(t)))
check('S1_globb_refs_six', [a for n, a in scan_imm32(GLOB_B) if n == 'text'] ==
      [0x6f018261, 0x6f774db3, 0x6f775c52, 0x6f775fa7, 0x6f94d284, 0x6f94d28f],
      str(scan_imm32(GLOB_B)))

# ---- S2 句柄登记体既档复钉（42 条 105B 裸 ret）----
R = expect_pinned(HANDLE_REG, 'S2_handlereg_extent', 42, 0x6f775ff9)
expect_call(R, 0x6f775f9d, STORM590, 'S2_ord590')
expect_ins(R, 0x6f775fa6, 'mov ecx, 0x6fbee5d8', 'S2_globb')
expect_call(R, 0x6f775fae, SLOTA4, 'S2_slota4')
expect_ins(R, 0x6f775fb5, 'mov dword ptr [edi], esi', 'S2_key_store')
expect_ins(R, 0x6f775fc4, 'push 0xad7', 'S2_line_ad7')
expect_ins(R, 0x6f775fc9, 'push 0x6f9518fc', 'S2_tag_stpl')
expect_call(R, 0x6f775fcf, STORM_FREE, 'S2_free_old')
expect_ins(R, 0x6f775fd4, 'push 0xad8', 'S2_line_ad8')
expect_call(R, 0x6f775fdf, STORM_507, 'S2_ord507_alloc')
expect_ins(R, 0x6f775fe4, 'mov dword ptr [edi + 0x14], eax', 'S2_name_store')
expect_call(R, 0x6f775fea, TREF, 'S2_tref')
expect_ins(R, 0x6f775fef, 'mov dword ptr [edi + 0x18], eax', 'S2_tref_store')
expect_ins(R, 0x6f775ff8, 'ret', 'S2_ret')

# ---- S3 死码候选 b（32 条 83B ret 0x10）----
R = expect_pinned(WRAP_B, 'S3_wrapb_extent', 32, 0x6f7769b3)
expect_call(R, 0x6f77696f, SLOTA4, 'S3_wrapb_slota4')
expect_ins(R, 0x6f776988, 'push 0xad7', 'S3_wrapb_ad7')
expect_call(R, 0x6f776993, STORM_FREE, 'S3_wrapb_free')
expect_ins(R, 0x6f776998, 'push 0xad8', 'S3_wrapb_ad8')
expect_call(R, 0x6f7769a3, STORM_507, 'S3_wrapb_alloc')
expect_ins(R, 0x6f7769b0, 'ret 0x10', 'S3_wrapb_ret')

# ---- S4 死码候选 c（38 条 94B ret 0xc·normalize 内联）----
R = expect_pinned(WRAP_C, 'S4_wrapc_extent', 38, 0x6f776a1e)
expect_call(R, 0x6f7769cc, STORM590, 'S4_wrapc_ord590')
expect_call(R, 0x6f7769dc, SLOTA4, 'S4_wrapc_slota4')
expect_ins(R, 0x6f7769f2, 'push 0xad7', 'S4_wrapc_ad7')
expect_call(R, 0x6f776a0d, STORM_507, 'S4_wrapc_alloc')
expect_ins(R, 0x6f776a1b, 'ret 0xc', 'S4_wrapc_ret')

# ---- S5 Ordinal_507 直槽钉＋IAT 解析 ----
check('S5_ord507_bytes', cbytes(STORM_507, 6).hex() == 'ff25b8e6946f', cbytes(STORM_507, 6).hex())
got = resolve_import(0x6f94e6b8)
check('S5_iat_507', got == ('Storm.dll', 507), str(got))

# ---- S6 caller 容器复钉（render 顶层注册体·R141 既档 extent）----
R = expect_pinned(ORCH, 'S6_orch_extent', 38, 0x6f774da1)
expect_call(R, 0x6f774d91, HANDLE_REG, 'S6_orch_call')
expect_ins(R, 0x6f774d89, 'ret 4', 'S6_orch_earlyexit')

# ---- 摘要 ----
SUM.append('RENDER-MTX25-EV zero-bridge probe (worldrender ledger w44 round 151, MTX17 relay-8)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 census: handlereg E8x1@6f774d91 (R141 orch archived) / wrapb+wrapc four-channel '
           'zero = dead-code candidates / glob B refs six sites pinned')
SUM.append('S2 handlereg body re-pin: 42 ins [0x6f775f90,0x6f775ff9) 105B bare ret (R141 fact88)')
SUM.append('S3 wrapb: 32 ins [0x6f776960,0x6f7769b3) 83B ret0x10 dead-code candidate')
SUM.append('S4 wrapc: 38 ins [0x6f7769c0,0x6f776a1e) 94B ret0xc dead-code candidate (inline ord590)')
SUM.append('S5 0x6f120688 = FF25 jmp [0x6f94e6b8] = Storm.dll!Ordinal_507 (import-parsed)')
SUM.append('S6 orch 0x6f774d40 38/97B re-pin (R141 archived)')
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
