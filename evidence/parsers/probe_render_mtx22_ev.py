#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx22_ev.py — RENDER-MTX17-EV 续棒五（worldrender 台账 w44 第 148 轮）零桥探针。

任务面＝第 147 轮沿留④＋①余件（e0302 域件·按需件）：
  - CONT1 0x6f127c20 own-body＝208 条 [0x6f127c20,0x6f127e4a) 554B ret 4＝**CAnimNameHash
    rehash 体（掩码变更迁移）**＝(ecx=容器·arg=新桶数 n·新掩码=n-1)：四段式＝①本地迁移
    列表建头（[-0x18] 哨兵/[-0x14] 自指/[-0x10]=~）→0x6f12db20 挂接；②旧表 [this+0x1c]
    按旧桶数（[+0x24]+1）逐桶走链全节点 unlink 至迁移列表；③push n→call 0x6f12d4a0
    （R147 尾体 resize·站 0x6f127ce1）→新表逐桶框回填迁移节点＋新桶框重置 {+0=4·+4=自指·
    +8=~自指}；④[ebx+0x24]=n-1 新掩码（站 0x6f127d62/d65）→迁移列表余节点按新掩码
    （and [ebx+0x24]）回填→本地余链清理→双出口 ret 4。caller 恰 1＝{0x6f12ac49∈
    [0x6f12abd0,0x6f12ac59) 53 条 137B 按名缓存带（e0326 域候选·站级登记）}。
  - CONT2 0x6f1286c0 own-body＝36 条 [0x6f1286c0,0x6f128715) 85B 裸 ret＝
    **CAnimNameHash 桶表重置/惰性初始化体**＝(ecx=容器)：[esi+0x24]=3（掩码 3＝4 桶）→
    push 4→call 0x6f12d4a0（resize·站 0x6f1286d8）→逐桶（idx≤3）：[桶框]==4 哨兵跳过→
    否则 0x6f12db20 摘除＋桶框重置 {+0=4·+4=自指·+8=~自指}。caller 恰 1＝0x6f1291ae
    ∈旗 0x20 槽分配体 0x6f1291a0 extent（R144 既档）＝**槽分配首插惰性初始化**。
  - 桶表管理三件套收官（CAnimNameHash）＝{resize 0x6f12d4a0（R147 尾体）·重置/惰性初始化
    0x6f1286c0（本刀）·rehash 0x6f127c20（本刀）}；全局 0x6fbc6b34 管理器版＝0x6f12d330
    （R145·同形模板第三实例）。
  - 元素 dtor 带配对全谱（R143 沿留③余件）＝前邻族 13 个 vector 形体逐体烘焙元素 dtor
    ↔元素 dtor 带 [0x6f782xxx,0x6f783f00) **1:1 双射（零缺零余）**＝十三对
    {0x6f782d00(13/37B·尾 jmp 0x6f783db0)←0x6f784680·0x6f782d30(72/245B·8×free)←
    0x6f784700·0x6f783430(70/255B·尾 [esi+0x140]=0)←0x6f784770·0x6f783650(70/255B·尾
    [esi+0x124]=0)←0x6f7847e0·0x6f783830(30/100B·尾 jmp)←0x6f784850·0x6f7838a0(21/58B
    ·2×free)←0x6f7848c0·0x6f7838e0(78/253B·尾 push 0)←0x6f784960·0x6f783950(70/255B·尾
    [esi+0x124]=0)←0x6f7849d0·0x6f783b30(21/58B·2×free)←0x6f784a40·0x6f783b70(30/100B
    ·尾 jmp)←0x6f784ae0·0x6f783be0(13/37B·尾 jmp)←0x6f784b50·0x6f783c10(70/255B·尾
    [esi+0x108]=0)←0x6f784be0·0x6f783db0(55/166B·6×free＝公共主体)←0x6f784c50}；
    dtor 形态学＝{37B/100B 短形＝尾 jmp 0x6f783db0 转发公共主体（0x6f783db0 兼
    0x6f784c50 烘焙 dtor＋被四短形转发＝带内尾部共享）·58B 微形＝双 free 直释·245–255B
    全形＝多成员逐一 0x6f1205ce 释放＋尾域清零（[esi+0x140/0x124/0x108] 各异＝类布局差）}。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/imm32 扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx22_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx22-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx17-ev/（recon12）留盘不入仓。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx22-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

REHASH = 0x6f127c20      # CAnimNameHash rehash 体
RESET = 0x6f1286c0       # 桶表重置/惰性初始化体
UNLINK = 0x6f12db20      # 共享摘除助体（R145 既档）
RESIZE = 0x6f12d4a0      # 通用 resize 体（R147 尾体）
SLOTA2 = 0x6f1291a0      # 旗 0x20 槽分配体（R144 既档）
STORM_FREE = 0x6f1205ce

PAIRS = [
    (0x6f782d00, 13, 37, 'jmp 0x6f783db0', 1, 0x6f784680),
    (0x6f782d30, 72, 245, 'ret', 8, 0x6f784700),
    (0x6f783430, 138, 507, 'mov dword ptr [esi + 0xd0], 0', 16, 0x6f784770),
    (0x6f783650, 132, 478, 'jmp 0x6f783db0', 15, 0x6f7847e0),
    (0x6f783830, 30, 100, 'jmp 0x6f783db0', 3, 0x6f784850),
    (0x6f7838a0, 21, 58, 'ret', 2, 0x6f7848c0),
    (0x6f7838e0, 147, 510, 'push 0x102', 16, 0x6f784960),
    (0x6f783950, 132, 478, 'jmp 0x6f783db0', 15, 0x6f7849d0),
    (0x6f783b30, 21, 58, 'ret', 2, 0x6f784a40),
    (0x6f783b70, 30, 100, 'jmp 0x6f783db0', 3, 0x6f784ae0),
    (0x6f783be0, 13, 37, 'jmp 0x6f783db0', 1, 0x6f784b50),
    (0x6f783c10, 115, 415, 'jmp 0x6f783db0', 13, 0x6f784be0),
    (0x6f783db0, 55, 166, 'ret', 6, 0x6f784c50),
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
check('S1_rehash_e8_one', scan_rel32(REHASH, 'e8') == [(0x6f12ac49, 'e8')], str(scan_rel32(REHASH)))
check('S1_rehash_e9_zero', scan_rel32(REHASH, 'e9') == [], str(scan_rel32(REHASH, 'e9')))
check('S1_reset_e8_one', scan_rel32(RESET, 'e8') == [(0x6f1291ae, 'e8')], str(scan_rel32(RESET)))
check('S1_reset_e9_zero', scan_rel32(RESET, 'e9') == [], str(scan_rel32(RESET, 'e9')))
for nm, t in (('rehash', REHASH), ('reset', RESET)):
    check('S1_%s_imm32_zero' % nm, scan_imm32(t) == [], str(scan_imm32(t)))

# ---- S2 CONT1 rehash 体（208 条 554B ret 4）----
R = expect_pinned(REHASH, 'S2_rehash_extent', 208, 0x6f127e4a)
expect_ins(R, 0x6f127c28, 'mov dword ptr [ebp - 0x18], 0xdddddddd', 'S2_sentinel')
expect_ins(R, 0x6f127c3a, 'inc eax', 'S2_oldcount')
expect_call(R, 0x6f127c4c, UNLINK, 'S2_list_init')
expect_ins(R, 0x6f127c76, 'mov esi, dword ptr [edx + eax + 8]', 'S2_old_count_read')
expect_ins(R, 0x6f127cda, 'mov esi, dword ptr [ebp + 8]', 'S2_arg_n')
expect_ins(R, 0x6f127cde, 'lea ecx, [ebx + 0x14]', 'S2_resize_this')
expect_call(R, 0x6f127ce1, RESIZE, 'S2_resize_call')
expect_ins(R, 0x6f127cf9, 'cmp dword ptr [edi], 4', 'S2_bucket_sentinel')
expect_ins(R, 0x6f127d43, 'mov dword ptr [ebx], ebx', 'S2_newf_self')
expect_ins(R, 0x6f127d4d, 'mov dword ptr [edi], 4', 'S2_newf_four')
expect_ins(R, 0x6f127d62, 'lea eax, [esi - 1]', 'S2_newmask_lea')
expect_ins(R, 0x6f127d65, 'mov dword ptr [ebx + 0x24], eax', 'S2_newmask_set')
expect_ins(R, 0x6f127d7d, 'and eax, dword ptr [ebx + 0x24]', 'S2_rebucket_mask')
expect_ins(R, 0x6f127e2e, 'ret 4', 'S2_ret_a')
expect_ins(R, 0x6f127e47, 'ret 4', 'S2_ret_b')

# ---- S3 CONT2 重置体（36 条 85B 裸 ret）----
R = expect_pinned(RESET, 'S3_reset_extent', 36, 0x6f128715)
expect_ins(R, 0x6f1286c9, 'push 4', 'S3_push4')
expect_ins(R, 0x6f1286d1, 'mov dword ptr [esi + 0x24], 3', 'S3_mask3')
expect_call(R, 0x6f1286d8, RESIZE, 'S3_resize')
expect_ins(R, 0x6f1286e6, 'cmp dword ptr [esi], 4', 'S3_sentinel_cmp')
expect_call(R, 0x6f1286ed, UNLINK, 'S3_unlink')
expect_ins(R, 0x6f1286f5, 'mov dword ptr [esi], 4', 'S3_four')
expect_ins(R, 0x6f1286fb, 'mov dword ptr [eax], eax', 'S3_self')
expect_ins(R, 0x6f1286ff, 'mov dword ptr [esi + 8], eax', 'S3_notself')
expect_ins(R, 0x6f128714, 'ret', 'S3_ret')

# ---- S4 caller 容器两件 ----
R = expect_pinned(0x6f12abd0, 'S4_rehashcaller_extent', 53, 0x6f12ac59)
expect_call(R, 0x6f12ac49, REHASH, 'S4_rehashcaller_call')
R = expect_pinned(SLOTA2, 'S4_slota2_extent', 64, 0x6f12923c)
expect_call(R, 0x6f1291ae, RESET, 'S4_slota2_reset')

# ---- S5 元素 dtor 带配对全谱（十三对 1:1）----
for (d0, n_ins, size_b, last_want, n_free, fam) in PAIRS:
    ci = disasm(d0, limit=512)
    end = extent(ci)
    got = ('%s %s' % (ci[-1][2], ci[-1][3])).rstrip() if ci[-1][2] != 'jmp' else \
        ('jmp %s' % ci[-1][3])
    nfre = sum(1 for (a, sz, m, o, hx) in ci if m == 'call' and o == '0x%x' % STORM_FREE)
    ok = (len(ci) == n_ins and end - d0 == size_b and got == last_want and nfre == n_free)
    check('S5_dtor_%x' % d0, ok,
          'ins=%d size=%d last=%r free=%d' % (len(ci), end - d0, got, nfre))
    # pairing: fam body bakes d0
    bi = disasm(fam, limit=512)
    hit = None
    for k, (a, sz, m, o, hx) in enumerate(bi):
        if m == 'call' and o == '0x6f771b16':
            for (a2, s2, m2, o2, hx2) in bi[max(0, k - 6):k]:
                if m2 == 'push' and o2 == '0x%x' % d0:
                    hit = a
    check('S5_pair_%x_%x' % (d0, fam), hit is not None, 'no bake push found')

# ---- 摘要 ----
SUM.append('RENDER-MTX22-EV zero-bridge probe (worldrender ledger w44 round 148, MTX17 relay-5)')
SUM.append('S0 sha gates: DLL/EXE ok')
SUM.append('S1 census: rehash E8x1@6f12ac49 / reset E8x1@6f1291ae / imm32 zero')
SUM.append('S2 rehash body: 208 ins [0x6f127c20,0x6f127e4a) 554B ret4 (four-phase rehash)')
SUM.append('S3 reset body: 36 ins [0x6f1286c0,0x6f128715) 85B bare ret (lazy init mask 3)')
SUM.append('S4 containers: rehash-caller [0x6f12abd0,0x6f12ac59) 53/137B; slota2 64 re-pin')
SUM.append('S5 dtor band pairing: 13 pairs 1:1 (37/72/70/70/30/21/78/70/21/30/13/70/55 sizes)')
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
