#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx21_ev.py — RENDER-MTX17-EV 续棒四（worldrender 台账 w44 第 147 轮）零桥探针。

任务面＝第 146 轮沿留④＋第 143 轮沿留③余件（e0302 域件·按需件）：
  - 通用容器 resize 体 0x6f12d4a0 own-body＝97 条 [0x6f12d4a0,0x6f12d595) 245B ret 4＝
    (ecx=容器 {+0 cap·+4 used·+8 桶表基·+0xc grow 步}·arg n)＝**thiscall 版 resize**
    （0x6f12d330 全局单例版同形模板·R145 既档对拍）：扩容臂（n>used→n>cap→grow 步 [+0xc]
    零则 0x6f126700→步长对齐 div→0x6f12c070 扩容→新桶框环 **{+0=0xdddddddd 调试哨兵·
    +4=自指空链·+8=~自指}**＝debug-fill 痕迹照录）＋收缩臂（n≤used→环 idx [n..used) 逐桶
    call 0x6f12db20 摘除助体＋节点回补清零）→[+4]=n。caller 恰 2＝{0x6f127ce1∈
    [0x6f127c20,0x6f127e4a) 208 条 554B 池域支持带·0x6f1286d8∈[0x6f1286c0,0x6f128715)
    36 条 85B}·imm32 零。
  - shadow 族外围（R143 沿留③）＝①槽分配体 0x6f778f90 caller 恰 3＝{0x6f778d59∈填充臂
    R143 既档复钉·0x6f7792ee∈[0x6f7792e0,0x6f779300) 14 条 32B 包装·0x6f77931c∈
    [0x6f779300,0x6f77932d) 22 条 45B ret 0xc 无垫连体＝**CAnimNameHash 记录构建包装**
    （Storm!590 取键→0x6f778f90 槽分配→记录 {+0=键·+0x14=名}）}·imm32 零；②vt slot0
    0x6f778ea0＝11 条 32B ret 4 元素 deleting dtor（成员清理 0x6f777500＋tag
    **0x6fbb4c84='.?AUCAnimNameHash@@'**/-2 形 0x6f1205ce 释放）＝全转录本刀；③vt slot1
    0x6f778ec0＝76 条 197B ret 0xc list 插入/扩容（or 8·+0x1c·#401 重配同 tag·五零＋链回
    补双出口）＝全转录本刀；两槽 rel32 全零·imm32 各恰 1＝vt 槽自身 {0x6fa5cf38/0x6fa5cf3c}
    ＝纯 vt 分发面。**业务正名链收官＝CAnimNameHash（R143 局部 shadow 族元素类）×
    CModelNameHash（R145 旗 0x20 族）＝NameHash 模板两实例**（三轮同构证据链：
    R143 尺寸同构四对＋R145 vt 槽同构四对＋本刀 tag 解名）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/imm32 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx21_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx21-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon11）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx21-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

RESIZE = 0x6f12d4a0      # 通用容器 resize 体（thiscall 版）
SLOT_ALLOC = 0x6f778f90  # R143 shadow 槽分配体
VT_S0 = 0x6f778ea0       # vt slot0 元素 dtor
VT_S1 = 0x6f778ec0       # vt slot1 插入/扩容
VT_LOCAL = 0x6fa5cf38    # R143 局部 shadow vt
TAG_ANH = 0x6fbb4c84     # '.?AUCAnimNameHash@@'
CLEAN_S0 = 0x6f777500    # slot0 成员清理
STORM_FREE = 0x6f1205ce
STORM_ALLOC = 0x6f120628
GROWSTEP = 0x6f126700    # grow 步获取（零时）
RESIZE2 = 0x6f12c070     # 扩容体
UNLINK = 0x6f12db20      # 共享摘除助体（R145 既档）
FILL_ARM = 0x6f778d30    # R143 填充臂（既档）
CONT1 = 0x6f127c20       # 尾体 caller 容器 1
CONT2 = 0x6f1286c0       # 尾体 caller 容器 2
WRAPE1 = 0x6f7792e0      # CAnimNameHash 包装 1
WRAPE2 = 0x6f779300      # CAnimNameHash 包装 2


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

# ---- S1 caller 全谱 ----
check('S1_resize_e8_two', scan_rel32(RESIZE, 'e8') ==
      [(0x6f127ce1, 'e8'), (0x6f1286d8, 'e8')], str(scan_rel32(RESIZE)))
check('S1_slotalloc_e8_three', scan_rel32(SLOT_ALLOC, 'e8') ==
      [(0x6f778d59, 'e8'), (0x6f7792ee, 'e8'), (0x6f77931c, 'e8')], str(scan_rel32(SLOT_ALLOC)))
check('S1_vts0_rel32_zero', scan_rel32(VT_S0) == [], str(scan_rel32(VT_S0)))
check('S1_vts1_rel32_zero', scan_rel32(VT_S1) == [], str(scan_rel32(VT_S1)))
check('S1_vts0_imm_vt', scan_imm32(VT_S0) == [('rdata', 0x6fa5cf38)], str(scan_imm32(VT_S0)))
check('S1_vts1_imm_vt', scan_imm32(VT_S1) == [('rdata', 0x6fa5cf3c)], str(scan_imm32(VT_S1)))
for nm, t in (('resize', RESIZE), ('slotalloc', SLOT_ALLOC)):
    check('S1_%s_imm32_zero' % nm, scan_imm32(t) == [], str(scan_imm32(t)))

# ---- S2 通用容器 resize 体（97 条 245B ret 4）----
R = expect_pinned(RESIZE, 'S2_resize_extent', 97, 0x6f12d595)
expect_ins(R, 0x6f12d4ae, 'mov eax, dword ptr [edi + 4]', 'S2_used')
expect_ins(R, 0x6f12d4b1, 'cmp ebx, eax', 'S2_grow_gate')
expect_ins(R, 0x6f12d4b5, 'cmp ebx, dword ptr [edi]', 'S2_cap_gate')
expect_ins(R, 0x6f12d4b9, 'mov esi, dword ptr [edi + 0xc]', 'S2_growstep')
expect_call(R, 0x6f12d4c1, GROWSTEP, 'S2_growstep_get')
expect_ins(R, 0x6f12d4cc, 'div esi', 'S2_align_div')
expect_call(R, 0x6f12d4dd, RESIZE2, 'S2_resize2')
expect_ins(R, 0x6f12d4ed, 'lea edx, [eax + eax*2]', 'S2_idx12')
expect_ins(R, 0x6f12d501, 'mov dword ptr [eax], 0', 'S2_newf_zero')
expect_ins(R, 0x6f12d50e, 'mov dword ptr [eax], eax', 'S2_newf_self')
expect_ins(R, 0x6f12d512, 'mov dword ptr [ecx], 0xdddddddd', 'S2_newf_dd')
expect_ins(R, 0x6f12d518, 'mov dword ptr [ecx + 8], eax', 'S2_newf_notself')
expect_ins(R, 0x6f12d521, 'mov dword ptr [edi + 4], ebx', 'S2_used_set')
expect_ins(R, 0x6f12d52a, 'ret 4', 'S2_ret_grow')
expect_ins(R, 0x6f12d52d, 'jae 0x6f12d589', 'S2_shrink_gate')
expect_call(R, 0x6f12d53f, UNLINK, 'S2_shrink_unlink')
expect_ins(R, 0x6f12d589, 'mov dword ptr [edi + 4], ebx', 'S2_used_set2')
expect_ins(R, 0x6f12d592, 'ret 4', 'S2_ret_shrink')

# ---- S3 shadow 族外围站钉 ----
R = expect_pinned(VT_S0, 'S3_vts0_extent', 11, 0x6f778ec0)
expect_call(R, 0x6f778ea6, CLEAN_S0, 'S3_vts0_clean')
expect_ins(R, 0x6f778eaf, 'push 0x6fbb4c84', 'S3_vts0_tag')
expect_call(R, 0x6f778eb7, STORM_FREE, 'S3_vts0_free')
expect_ins(R, 0x6f778ebd, 'ret 4', 'S3_vts0_ret')
R = expect_pinned(VT_S1, 'S3_vts1_extent', 76, 0x6f778f85)
expect_ins(R, 0x6f778ec9, 'or eax, 8', 'S3_vts1_or8')
expect_ins(R, 0x6f778ed2, 'push 0x6fbb4c84', 'S3_vts1_tag')
expect_ins(R, 0x6f778ed7, 'add eax, 0x1c', 'S3_vts1_add1c')
expect_call(R, 0x6f778edb, STORM_ALLOC, 'S3_vts1_alloc')
expect_ins(R, 0x6f778f67, 'ret 0xc', 'S3_vts1_ret')

# ---- S4 CAnimNameHash 记录构建包装两件＋caller 容器 ----
R = expect_pinned(WRAPE1, 'S4_wrape1_extent', 14, 0x6f779300)
expect_call(R, 0x6f7792ee, SLOT_ALLOC, 'S4_wrape1_alloc')
R = expect_pinned(WRAPE2, 'S4_wrape2_extent', 22, 0x6f77932d)
expect_ins(R, 0x6f77930c, 'call 0x6f120694', 'S4_wrape2_ord590')
expect_call(R, 0x6f77931c, SLOT_ALLOC, 'S4_wrape2_alloc')
expect_ins(R, 0x6f779322, 'mov dword ptr [eax], esi', 'S4_wrape2_key')
expect_ins(R, 0x6f779325, 'mov dword ptr [eax + 0x14], ebx', 'S4_wrape2_name')
expect_ins(R, 0x6f77932a, 'ret 0xc', 'S4_wrape2_ret')
R = expect_pinned(CONT1, 'S4_cont1_extent', 208, 0x6f127e4a)
expect_call(R, 0x6f127ce1, RESIZE, 'S4_cont1_resize')
R = expect_pinned(CONT2, 'S4_cont2_extent', 36, 0x6f128715)
expect_call(R, 0x6f1286d8, RESIZE, 'S4_cont2_resize')

# ---- S5 tag 读证＋伴生站 ----
check('S5_tag_anh', cstrz(TAG_ANH) == b'.?AUCAnimNameHash@@', repr(cstrz(TAG_ANH)))
R = expect_pinned(FILL_ARM, 'S5_fillarm_extent', 36, 0x6f778d7e)
expect_call(R, 0x6f778d59, SLOT_ALLOC, 'S5_fillarm_alloc')

# ---- 摘要 ----
SUM.append('RENDER-MTX21-EV zero-bridge probe (worldrender ledger w44 round 147, MTX17 relay-4)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 census: resize E8x2 / slotalloc E8x3 / vt slots rel32 zero + imm32 vt-ref only')
SUM.append('S2 resize body: 97 ins [0x6f12d4a0,0x6f12d595) 245B ret4 (grow/shrink arms, 0xdd debug fill)')
SUM.append('S3 shadow family: slot0 dtor 11/32B tag CAnimNameHash / slot1 insert 76/197B ret0xc')
SUM.append('S4 wrappers: wrape1 14/32B + wrape2 22/45B ret0xc (Storm590->slot->rec{+0 key,+0x14 name}); '
           'containers 208/554B + 36/85B')
SUM.append('S5 tag 0x6fbb4c84 = .?AUCAnimNameHash@@ (NameHash template instance 2)')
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
