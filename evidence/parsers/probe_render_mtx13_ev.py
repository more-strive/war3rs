#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx13_ev.py — RENDER-MTX13-EV 零桥探针（worldrender 台账 w44 第 138 轮）。

任务面＝第 137 轮（RENDER-MTX12b-EV）沿留②（e0302 域件）：0x6f775c90 出参体级＋0x6f776660 体级
（R131 沿留②⑧原样·e0303 勘误候选裁定前置·[-0x38]/[-0x34] 业务名）。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - 0x6f775c90＝层预计数体：(ecx=模型文档, edx=旗指针, 栈 {&KMTA层数, &总层数})；逐材质
    （计数 doc+0xdc4·带 doc+0xdc8·步 0xa4·{+4 层数·+8 层带}）逐层（步 0x48）：总层数无条件 +1；
    [层+0x30]≠0 ⇒ KMTA层数+1；[层+0x10]≠0 ⇒ 旗=1。零 call、零 SEH；两出口 eax 均为 0（非定义返回值）。
  - 0x6f776660＝「有动画」谓词：(ecx=模型文档, edx=KMTF 旗, 栈 {KMTA层数, 位旗})；七项析取任一成立
    返 1 否则 0：doc+3264+doc+2614≠doc+2508｜旗≠0｜KMTA层数≠0｜doc+1b5c≠0｜doc+c7c≠0｜doc+4548≠0｜位旗 bit3。
    零 call、零 SEH、全体不写 edx。
  - 调度体 0x6f774c20：两体 E8 各恰 1 站；出参槽 [-0x34]=总层数·[-0x38]=KMTA层数·[-0x30]=旗；
    工厂 0x6f7855c0 实参 (doc+4548, KMTA层数, 旗≠0?总层数:0)；分叉选择器＝谓词返回值（分叉前仅两 call）。
  - 姊妹分类器 join：e0326 在档 FUN_6f1292e0（简单/复杂模型分类器）五项与本谓词逐项平行，其
    FUN_6f128080()==0 项＝KMTF 存在谓词（逐材质逐层扫 [层+0x10]≠0）；doc 读域差集 {0xc7c}。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx13_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx13-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx13-ev/（gen_pin.py＋probe_template_head.py／_tail.py＋recon.py）留盘不入仓。
钉值（PIN 全转录表）由 gen_pin.py 自字节派生，不手抄。
"""
import hashlib
import os
import re
import struct
import sys

import capstone
from capstone import x86

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx13-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

COUNT = 0x6f775c90       # 层预计数体
HASANIM = 0x6f776660     # 有动画谓词
DISPATCH = 0x6f774c20    # 动画对象获取调度体（两体的唯一 caller）
SIBLING = 0x6f1292e0     # e0326 在档简单/复杂模型分类器
KMTF = 0x6f128080        # 姊妹分类器的 KMTF 存在谓词
NB_PRE = 0x6f776640      # 谓词前邻小体（域外·仅钉边界）
NB_POST = 0x6f7766b0     # 谓词后邻小体（域外·仅钉边界）
PIN_TARGETS = (COUNT, HASANIM, SIBLING, KMTF, DISPATCH, NB_PRE)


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


def rd(va, n):
    o = va2off(va)
    return DATA[o:o + n]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, limit=8192):
    """Linear decode from entry; stops at the first ret followed by a cc pad or a 55 8b ec prologue."""
    off = va2off(entry)
    code = DATA[off:off + limit]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic == 'ret':
            k = i.address - entry + i.size
            nxt = code[k:k + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def disasm_nbytes(entry, nbytes):
    off = va2off(entry)
    return [(i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex())
            for i in MD.disasm(DATA[off:off + nbytes], entry)]


def listing(ins):
    return '\n'.join('0x%08x: %-20s %s %s' % (a, hx, m, o) for (a, sz, m, o, hx) in ins)


def first_diff(a, b):
    la, lb = a.split('\n'), b.split('\n')
    for i in range(max(len(la), len(lb))):
        x = la[i] if i < len(la) else '<none>'
        y = lb[i] if i < len(lb) else '<none>'
        if x != y:
            return 'L%d cur[%s] pin[%s]' % (i + 1, x, y)
    return ''


def at(ins, addr):
    row = [i for i in ins if i[0] == addr]
    return row[0] if len(row) == 1 else None


def expect_pinned(entry, name, n, end, nbytes=None):
    ins = disasm(entry) if nbytes is None else disasm_nbytes(entry, nbytes)
    e_end = entry + sum(i[1] for i in ins)
    check('%s_extent' % name, len(ins) == n and e_end == end,
          'ins=%d end=0x%x (want n=%d end=0x%x)' % (len(ins), e_end, n, end))
    text = listing(ins)
    ok = text == PIN.get(entry)
    check('%s_listing' % name, ok, 'first diff: %s' % first_diff(text, PIN.get(entry) or ''))
    return ins


def expect_bytes(ins, addr, hexstr, name):
    r = at(ins, addr)
    check(name, r is not None and r[4] == hexstr, r[4] if r else 'addr 0x%x not decoded' % addr)


def expect_ins(ins, addr, text, name):
    r = at(ins, addr)
    check(name, r is not None and ('%s %s' % (r[2], r[3])).strip() == text,
          ('%s %s' % (r[2], r[3])).strip() if r else 'addr 0x%x not decoded' % addr)


def expect_call(ins, addr, target, name):
    r = at(ins, addr)
    check(name, r is not None and r[2] == 'call' and r[3] == '0x%x' % target,
          ('%s %s' % (r[2], r[3])).strip() if r else 'addr 0x%x not decoded' % addr)


def expect_pad(name, a, b):
    raw = rd(a, b - a)
    check(name, raw == b'\xcc' * (b - a), raw.hex())


_REL32 = None


def rel32_map():
    """target -> [(from, op)] for every E8/E9 rel32 in .text (single pass)."""
    global _REL32
    if _REL32 is None:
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
        _REL32 = m
    return _REL32


def scan_rel32(target):
    return sorted(rel32_map().get(target, []))


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for buf, sva in ((TEXT, TEXT_VA), (RDATA, RDATA_VA), (DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append(sva + j)
            j = buf.find(pat, j + 1)
    return out


def sig_hits(sig):
    hits = []
    j = TEXT.find(sig)
    while j >= 0:
        hits.append(TEXT_VA + j)
        j = TEXT.find(sig, j + 1)
    return hits


def txt(r):
    return ('%s %s' % (r[2], r[3])).strip()


def rows_in(ins, lo, hi):
    return [(r[0], txt(r)) for r in ins if lo <= r[0] <= hi]


def jcc_rows(ins):
    return [(r[0], r[2], r[3]) for r in ins if r[2][0] == 'j' and r[2] != 'jmp']


def idx_of(ins, addr):
    for k, r in enumerate(ins):
        if r[0] == addr:
            return k
    return -1


def next_addr(ins, addr):
    k = idx_of(ins, addr)
    return ins[k + 1][0] if 0 <= k < len(ins) - 1 else None


DEF_MNEM = ('mov', 'lea', 'xor', 'add', 'sub', 'or', 'and', 'inc', 'dec', 'cmovne', 'cmove', 'pop',
            'imul', 'neg', 'not', 'shl', 'shr', 'sar', 'movzx', 'movsx', 'setne', 'sete')


def last_def(ins, addr, dst):
    """nearest row before addr whose first operand is written into `dst` (dst-prefixed op_str)."""
    k = idx_of(ins, addr) - 1
    while k >= 0:
        a, sz, m, o, hx = ins[k]
        if m in DEF_MNEM and (o == dst or o.startswith(dst + ',')):
            return (a, txt(ins[k]))
        k -= 1
    return None


def stack_args(ins, call_addr, n):
    """[arg1, arg2, ..] as op_str of the n pushes before call_addr (last push = arg1); None if a call /
    pop / esp adjust intervenes or fewer than n pushes are found."""
    k = idx_of(ins, call_addr)
    out = []
    j = k - 1
    while j >= 0 and len(out) < n:
        a, sz, m, o, hx = ins[j]
        if m == 'push':
            out.append(o)
        elif m in ('call', 'pop', 'leave') or (m in ('sub', 'add') and o.startswith('esp,')):
            return None
        j -= 1
    return out if len(out) == n else None


MD2 = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD2.detail = True
EDX = {x86.X86_REG_EDX, x86.X86_REG_DX, x86.X86_REG_DL, x86.X86_REG_DH}
EAX = {x86.X86_REG_EAX, x86.X86_REG_AX, x86.X86_REG_AL, x86.X86_REG_AH}


def detail(entry):
    """capstone-detail decode of exactly the body extent found by disasm()."""
    ins = disasm(entry)
    size = sum(i[1] for i in ins)
    off = va2off(entry)
    return list(MD2.disasm(DATA[off:off + size], entry))


def writes_any(i, regset):
    if set(i.regs_access()[1]) & regset:
        return True
    return any(op.type == x86.X86_OP_REG and op.reg in regset and (op.access & capstone.CS_AC_WRITE)
               for op in i.operands)


def reg_writes(dins, regset, lo=None, hi=None):
    return [i.address for i in dins if (lo is None or lo <= i.address) and (hi is None or i.address < hi)
            and writes_any(i, regset)]


def mem_ops(i):
    """(addr, mnem, base, index, disp, size, is_write) for every explicit memory operand."""
    out = []
    for op in i.operands:
        if op.type == x86.X86_OP_MEM:
            out.append((i.address, i.mnemonic, MD2.reg_name(op.mem.base) or '', MD2.reg_name(op.mem.index) or '',
                        op.mem.disp, op.size, bool(op.access & capstone.CS_AC_WRITE)))
    return out


def base_reads(dins, base):
    """sorted displacements of pure-read [base + disp] operands (no index register)."""
    out = set()
    for i in dins:
        for (a, m, b, ix, disp, sz, wr) in mem_ops(i):
            if b == base and ix == '' and not wr and m not in ('inc', 'dec'):
                out.add(disp)
    return sorted(out)


def mem_writes(dins):
    """(addr, base, index, disp) of explicit writes (inc/dec count as read-modify-write)."""
    out = []
    for i in dins:
        for (a, m, b, ix, disp, sz, wr) in mem_ops(i):
            if wr or m in ('inc', 'dec'):
                out.append((a, b, ix, disp))
    return out


def pad_len(va, step):
    """length of the cc run starting at va (step=+1) or ending just before va (step=-1)."""
    k = 0
    while True:
        p = va + step * k if step > 0 else va - 1 - k
        if DATA[va2off(p)] != 0xCC:
            break
        k += 1
    return k
# ---- helpers end ----

# ---- generated pins begin ----
PIN = {
    0x6f775c90: '0x6f775c90: 55                   push ebp\n0x6f775c91: 8bec                 mov ebp, esp\n0x6f775c93: 53                   push ebx\n0x6f775c94: 56                   push esi\n0x6f775c95: 8b7508               mov esi, dword ptr [ebp + 8]\n0x6f775c98: 8bda                 mov ebx, edx\n0x6f775c9a: 57                   push edi\n0x6f775c9b: 8b7d0c               mov edi, dword ptr [ebp + 0xc]\n0x6f775c9e: c70300000000         mov dword ptr [ebx], 0\n0x6f775ca4: c70600000000         mov dword ptr [esi], 0\n0x6f775caa: c70700000000         mov dword ptr [edi], 0\n0x6f775cb0: 8b81c40d0000         mov eax, dword ptr [ecx + 0xdc4]\n0x6f775cb6: 8b91c80d0000         mov edx, dword ptr [ecx + 0xdc8]\n0x6f775cbc: 85c0                 test eax, eax\n0x6f775cbe: 743d                 je 0x6f775cfd\n0x6f775cc0: 83c204               add edx, 4\n0x6f775cc3: 8b0a                 mov ecx, dword ptr [edx]\n0x6f775cc5: 48                   dec eax\n0x6f775cc6: 894508               mov dword ptr [ebp + 8], eax\n0x6f775cc9: 8b4204               mov eax, dword ptr [edx + 4]\n0x6f775ccc: 85c9                 test ecx, ecx\n0x6f775cce: 7420                 je 0x6f775cf0\n0x6f775cd0: 83c010               add eax, 0x10\n0x6f775cd3: ff07                 inc dword ptr [edi]\n0x6f775cd5: 49                   dec ecx\n0x6f775cd6: 83782000             cmp dword ptr [eax + 0x20], 0\n0x6f775cda: 7402                 je 0x6f775cde\n0x6f775cdc: ff06                 inc dword ptr [esi]\n0x6f775cde: 833800               cmp dword ptr [eax], 0\n0x6f775ce1: 7406                 je 0x6f775ce9\n0x6f775ce3: c70301000000         mov dword ptr [ebx], 1\n0x6f775ce9: 83c048               add eax, 0x48\n0x6f775cec: 85c9                 test ecx, ecx\n0x6f775cee: 75e3                 jne 0x6f775cd3\n0x6f775cf0: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f775cf3: 81c2a4000000         add edx, 0xa4\n0x6f775cf9: 85c0                 test eax, eax\n0x6f775cfb: 75c6                 jne 0x6f775cc3\n0x6f775cfd: 5f                   pop edi\n0x6f775cfe: 5e                   pop esi\n0x6f775cff: 5b                   pop ebx\n0x6f775d00: 5d                   pop ebp\n0x6f775d01: c20800               ret 8',
    0x6f776660: '0x6f776660: 55                   push ebp\n0x6f776661: 8bec                 mov ebp, esp\n0x6f776663: 8b8164320000         mov eax, dword ptr [ecx + 0x3264]\n0x6f776669: 038114260000         add eax, dword ptr [ecx + 0x2614]\n0x6f77666f: 3b8108250000         cmp eax, dword ptr [ecx + 0x2508]\n0x6f776675: 752d                 jne 0x6f7766a4\n0x6f776677: 85d2                 test edx, edx\n0x6f776679: 7529                 jne 0x6f7766a4\n0x6f77667b: 395508               cmp dword ptr [ebp + 8], edx\n0x6f77667e: 7524                 jne 0x6f7766a4\n0x6f776680: 39915c1b0000         cmp dword ptr [ecx + 0x1b5c], edx\n0x6f776686: 771c                 ja 0x6f7766a4\n0x6f776688: 39917c0c0000         cmp dword ptr [ecx + 0xc7c], edx\n0x6f77668e: 7714                 ja 0x6f7766a4\n0x6f776690: 399148450000         cmp dword ptr [ecx + 0x4548], edx\n0x6f776696: 770c                 ja 0x6f7766a4\n0x6f776698: f6450c08             test byte ptr [ebp + 0xc], 8\n0x6f77669c: 7506                 jne 0x6f7766a4\n0x6f77669e: 33c0                 xor eax, eax\n0x6f7766a0: 5d                   pop ebp\n0x6f7766a1: c20800               ret 8\n0x6f7766a4: b801000000           mov eax, 1\n0x6f7766a9: 5d                   pop ebp\n0x6f7766aa: c20800               ret 8',
    0x6f1292e0: '0x6f1292e0: 53                   push ebx\n0x6f1292e1: 56                   push esi\n0x6f1292e2: 8bf1                 mov esi, ecx\n0x6f1292e4: 8bda                 mov ebx, edx\n0x6f1292e6: 8b8664320000         mov eax, dword ptr [esi + 0x3264]\n0x6f1292ec: 038614260000         add eax, dword ptr [esi + 0x2614]\n0x6f1292f2: 3b8608250000         cmp eax, dword ptr [esi + 0x2508]\n0x6f1292f8: 7521                 jne 0x6f12931b\n0x6f1292fa: e881edffff           call 0x6f128080\n0x6f1292ff: 85c0                 test eax, eax\n0x6f129301: 7518                 jne 0x6f12931b\n0x6f129303: 39865c1b0000         cmp dword ptr [esi + 0x1b5c], eax\n0x6f129309: 7710                 ja 0x6f12931b\n0x6f12930b: 398648450000         cmp dword ptr [esi + 0x4548], eax\n0x6f129311: 7708                 ja 0x6f12931b\n0x6f129313: f6c308               test bl, 8\n0x6f129316: 7503                 jne 0x6f12931b\n0x6f129318: 5e                   pop esi\n0x6f129319: 5b                   pop ebx\n0x6f12931a: c3                   ret \n0x6f12931b: 5e                   pop esi\n0x6f12931c: b801000000           mov eax, 1\n0x6f129321: 5b                   pop ebx\n0x6f129322: c3                   ret ',
    0x6f128080: '0x6f128080: 55                   push ebp\n0x6f128081: 8bec                 mov ebp, esp\n0x6f128083: 83ec08               sub esp, 8\n0x6f128086: 8b81c40d0000         mov eax, dword ptr [ecx + 0xdc4]\n0x6f12808c: 53                   push ebx\n0x6f12808d: 56                   push esi\n0x6f12808e: 57                   push edi\n0x6f12808f: 33ff                 xor edi, edi\n0x6f128091: 8945f8               mov dword ptr [ebp - 8], eax\n0x6f128094: 85c0                 test eax, eax\n0x6f128096: 7441                 je 0x6f1280d9\n0x6f128098: 8b91c80d0000         mov edx, dword ptr [ecx + 0xdc8]\n0x6f12809e: 33db                 xor ebx, ebx\n0x6f1280a0: 8955fc               mov dword ptr [ebp - 4], edx\n0x6f1280a3: 8d7204               lea esi, [edx + 4]\n0x6f1280a6: 8b16                 mov edx, dword ptr [esi]\n0x6f1280a8: 33c9                 xor ecx, ecx\n0x6f1280aa: 85d2                 test edx, edx\n0x6f1280ac: 741a                 je 0x6f1280c8\n0x6f1280ae: 8b45fc               mov eax, dword ptr [ebp - 4]\n0x6f1280b1: 8b440308             mov eax, dword ptr [ebx + eax + 8]\n0x6f1280b5: 83c010               add eax, 0x10\n0x6f1280b8: 833800               cmp dword ptr [eax], 0\n0x6f1280bb: 7525                 jne 0x6f1280e2\n0x6f1280bd: 41                   inc ecx\n0x6f1280be: 83c048               add eax, 0x48\n0x6f1280c1: 3bca                 cmp ecx, edx\n0x6f1280c3: 72f3                 jb 0x6f1280b8\n0x6f1280c5: 8b45f8               mov eax, dword ptr [ebp - 8]\n0x6f1280c8: 47                   inc edi\n0x6f1280c9: 81c3a4000000         add ebx, 0xa4\n0x6f1280cf: 81c6a4000000         add esi, 0xa4\n0x6f1280d5: 3bf8                 cmp edi, eax\n0x6f1280d7: 72cd                 jb 0x6f1280a6\n0x6f1280d9: 5f                   pop edi\n0x6f1280da: 5e                   pop esi\n0x6f1280db: 33c0                 xor eax, eax\n0x6f1280dd: 5b                   pop ebx\n0x6f1280de: 8be5                 mov esp, ebp\n0x6f1280e0: 5d                   pop ebp\n0x6f1280e1: c3                   ret \n0x6f1280e2: 5f                   pop edi\n0x6f1280e3: 5e                   pop esi\n0x6f1280e4: b801000000           mov eax, 1\n0x6f1280e9: 5b                   pop ebx\n0x6f1280ea: 8be5                 mov esp, ebp\n0x6f1280ec: 5d                   pop ebp\n0x6f1280ed: c3                   ret ',
    0x6f774c20: '0x6f774c20: 55                   push ebp\n0x6f774c21: 8bec                 mov ebp, esp\n0x6f774c23: 83ec38               sub esp, 0x38\n0x6f774c26: a174a7b66f           mov eax, dword ptr [0x6fb6a774]\n0x6f774c2b: 33c5                 xor eax, ebp\n0x6f774c2d: 8945fc               mov dword ptr [ebp - 4], eax\n0x6f774c30: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f774c33: 53                   push ebx\n0x6f774c34: 56                   push esi\n0x6f774c35: 8945d4               mov dword ptr [ebp - 0x2c], eax\n0x6f774c38: 8bda                 mov ebx, edx\n0x6f774c3a: 57                   push edi\n0x6f774c3b: 8d45cc               lea eax, [ebp - 0x34]\n0x6f774c3e: 8bf1                 mov esi, ecx\n0x6f774c40: 50                   push eax\n0x6f774c41: 8d45c8               lea eax, [ebp - 0x38]\n0x6f774c44: 50                   push eax\n0x6f774c45: 8d55d0               lea edx, [ebp - 0x30]\n0x6f774c48: e843100000           call 0x6f775c90\n0x6f774c4d: 8b8e14260000         mov ecx, dword ptr [esi + 0x2614]\n0x6f774c53: f6c301               test bl, 1\n0x6f774c56: 7406                 je 0x6f774c5e\n0x6f774c58: 038e60540000         add ecx, dword ptr [esi + 0x5460]\n0x6f774c5e: 8b8664320000         mov eax, dword ptr [esi + 0x3264]\n0x6f774c64: 8945d8               mov dword ptr [ebp - 0x28], eax\n0x6f774c67: f6c302               test bl, 2\n0x6f774c6a: 7404                 je 0x6f774c70\n0x6f774c6c: 33c0                 xor eax, eax\n0x6f774c6e: eb06                 jmp 0x6f774c76\n0x6f774c70: 8b86e0300000         mov eax, dword ptr [esi + 0x30e0]\n0x6f774c76: 8b7dc8               mov edi, dword ptr [ebp - 0x38]\n0x6f774c79: 8b55d0               mov edx, dword ptr [ebp - 0x30]\n0x6f774c7c: 8945dc               mov dword ptr [ebp - 0x24], eax\n0x6f774c7f: 8b86dc330000         mov eax, dword ptr [esi + 0x33dc]\n0x6f774c85: 8945e0               mov dword ptr [ebp - 0x20], eax\n0x6f774c88: 8b86d4420000         mov eax, dword ptr [esi + 0x42d4]\n0x6f774c8e: 8945e8               mov dword ptr [ebp - 0x18], eax\n0x6f774c91: 8b86144c0000         mov eax, dword ptr [esi + 0x4c14]\n0x6f774c97: 8945ec               mov dword ptr [ebp - 0x14], eax\n0x6f774c9a: 8b86ec550000         mov eax, dword ptr [esi + 0x55ec]\n0x6f774ca0: 53                   push ebx\n0x6f774ca1: 8945f0               mov dword ptr [ebp - 0x10], eax\n0x6f774ca4: 8b8628460000         mov eax, dword ptr [esi + 0x4628]\n0x6f774caa: 894de4               mov dword ptr [ebp - 0x1c], ecx\n0x6f774cad: 8bce                 mov ecx, esi\n0x6f774caf: 57                   push edi\n0x6f774cb0: 8945f4               mov dword ptr [ebp - 0xc], eax\n0x6f774cb3: c745f800000000       mov dword ptr [ebp - 8], 0\n0x6f774cba: e8a1190000           call 0x6f776660\n0x6f774cbf: 8d4dd8               lea ecx, [ebp - 0x28]\n0x6f774cc2: 85c0                 test eax, eax\n0x6f774cc4: 7430                 je 0x6f774cf6\n0x6f774cc6: 33c0                 xor eax, eax\n0x6f774cc8: 85d2                 test edx, edx\n0x6f774cca: 8b96fc210000         mov edx, dword ptr [esi + 0x21fc]\n0x6f774cd0: 0f4545cc             cmovne eax, dword ptr [ebp - 0x34]\n0x6f774cd4: 50                   push eax\n0x6f774cd5: 57                   push edi\n0x6f774cd6: ffb648450000         push dword ptr [esi + 0x4548]\n0x6f774cdc: e8df080100           call 0x6f7855c0\n0x6f774ce1: ff75d4               push dword ptr [ebp - 0x2c]\n0x6f774ce4: 8bf8                 mov edi, eax\n0x6f774ce6: 8bce                 mov ecx, esi\n0x6f774ce8: 53                   push ebx\n0x6f774ce9: 8bd7                 mov edx, edi\n0x6f774ceb: e870fdffff           call 0x6f774a60\n0x6f774cf0: 85c0                 test eax, eax\n0x6f774cf2: 7520                 jne 0x6f774d14\n0x6f774cf4: eb35                 jmp 0x6f774d2b\n0x6f774cf6: 8b96fc210000         mov edx, dword ptr [esi + 0x21fc]\n0x6f774cfc: e81f0c0100           call 0x6f785920\n0x6f774d01: ff75d4               push dword ptr [ebp - 0x2c]\n0x6f774d04: 8bf8                 mov edi, eax\n0x6f774d06: 8bce                 mov ecx, esi\n0x6f774d08: 53                   push ebx\n0x6f774d09: 8bd7                 mov edx, edi\n0x6f774d0b: e820fcffff           call 0x6f774930\n0x6f774d10: 85c0                 test eax, eax\n0x6f774d12: 7417                 je 0x6f774d2b\n0x6f774d14: ba20cfa56f           mov edx, 0x6fa5cf20\n0x6f774d19: 8bcf                 mov ecx, edi\n0x6f774d1b: e8a0a48dff           call 0x6f04f1c0\n0x6f774d20: 85c0                 test eax, eax\n0x6f774d22: 7509                 jne 0x6f774d2d\n0x6f774d24: 8b07                 mov eax, dword ptr [edi]\n0x6f774d26: 8bcf                 mov ecx, edi\n0x6f774d28: ff5004               call dword ptr [eax + 4]\n0x6f774d2b: 33c0                 xor eax, eax\n0x6f774d2d: 8b4dfc               mov ecx, dword ptr [ebp - 4]\n0x6f774d30: 5f                   pop edi\n0x6f774d31: 5e                   pop esi\n0x6f774d32: 33cd                 xor ecx, ebp\n0x6f774d34: 5b                   pop ebx\n0x6f774d35: e8ebc3ffff           call 0x6f771125\n0x6f774d3a: 8be5                 mov esp, ebp\n0x6f774d3c: 5d                   pop ebp\n0x6f774d3d: c20400               ret 4',
    0x6f776640: '0x6f776640: 698114260000ac000000 imul eax, dword ptr [ecx + 0x2614], 0xac\n0x6f77664a: 2b9118260000         sub edx, dword ptr [ecx + 0x2618]\n0x6f776650: 3bd0                 cmp edx, eax\n0x6f776652: 1bc0                 sbb eax, eax\n0x6f776654: f7d8                 neg eax\n0x6f776656: c3                   ret ',
}
# ---- generated pins end ----

# ============================================================ checks
# ---- S0 目标身份（只读文件字节；不启动任何进程）----
check('S0_dll_sha256', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha256', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ---- S1 层预计数体 FUN_6f775c90 ----
C = expect_pinned(COUNT, 'S1_count', 43, 0x6f775d04)
C_END = 0x6f775d04
expect_pad('S1_count_pad_pre', 0x6f775c86, COUNT)
expect_pad('S1_count_pad_post', C_END, 0x6f775d10)
NS = disasm_nbytes(0x6f775c80, 6)
expect_ins(NS, 0x6f775c80, 'mov eax, 4', 'S1_pre_stub_mov_eax_4')
expect_ins(NS, 0x6f775c85, 'ret', 'S1_pre_stub_ret')
check('S1_count_prologue_bytes', rd(COUNT, 5).hex() == '558bec5356', rd(COUNT, 5).hex())
# ABI：ecx=模型文档·edx=旗指针→ebx·arg1=[ebp+8]→esi·arg2=[ebp+0xc]→edi
expect_ins(C, 0x6f775c90, 'push ebp', 'S1_count_push_ebp')
expect_ins(C, 0x6f775c91, 'mov ebp, esp', 'S1_count_mov_ebp_esp')
expect_ins(C, 0x6f775c93, 'push ebx', 'S1_count_push_ebx')
expect_ins(C, 0x6f775c94, 'push esi', 'S1_count_push_esi')
expect_ins(C, 0x6f775c95, 'mov esi, dword ptr [ebp + 8]', 'S1_count_arg1_to_esi')
expect_ins(C, 0x6f775c98, 'mov ebx, edx', 'S1_count_edx_to_ebx')
expect_ins(C, 0x6f775c9a, 'push edi', 'S1_count_push_edi')
expect_ins(C, 0x6f775c9b, 'mov edi, dword ptr [ebp + 0xc]', 'S1_count_arg2_to_edi')
# 三出参清零
expect_ins(C, 0x6f775c9e, 'mov dword ptr [ebx], 0', 'S1_count_flag_zero')
expect_ins(C, 0x6f775ca4, 'mov dword ptr [esi], 0', 'S1_count_kmta_zero')
expect_ins(C, 0x6f775caa, 'mov dword ptr [edi], 0', 'S1_count_layers_zero')
# doc 材质计数/带与零门
expect_ins(C, 0x6f775cb0, 'mov eax, dword ptr [ecx + 0xdc4]', 'S1_count_doc_mat_count')
expect_ins(C, 0x6f775cb6, 'mov edx, dword ptr [ecx + 0xdc8]', 'S1_count_doc_mat_band')
expect_ins(C, 0x6f775cbc, 'test eax, eax', 'S1_count_mat_gate_test')
expect_ins(C, 0x6f775cbe, 'je 0x6f775cfd', 'S1_count_mat_gate_je')
expect_ins(C, 0x6f775cc0, 'add edx, 4', 'S1_count_cursor_plus4')
# 外环头：材质记录 {+4 层数·+8 层带}
expect_ins(C, 0x6f775cc3, 'mov ecx, dword ptr [edx]', 'S1_count_mat_layer_count')
expect_ins(C, 0x6f775cc5, 'dec eax', 'S1_count_mat_counter_dec')
expect_ins(C, 0x6f775cc6, 'mov dword ptr [ebp + 8], eax', 'S1_count_mat_counter_save')
expect_ins(C, 0x6f775cc9, 'mov eax, dword ptr [edx + 4]', 'S1_count_mat_layer_band')
expect_ins(C, 0x6f775ccc, 'test ecx, ecx', 'S1_count_layer_gate_test')
expect_ins(C, 0x6f775cce, 'je 0x6f775cf0', 'S1_count_layer_gate_je')
expect_ins(C, 0x6f775cd0, 'add eax, 0x10', 'S1_count_layer_ptr_plus10')
# 内环体
expect_ins(C, 0x6f775cd3, 'inc dword ptr [edi]', 'S1_count_layers_inc')
expect_ins(C, 0x6f775cd5, 'dec ecx', 'S1_count_layer_counter_dec')
expect_ins(C, 0x6f775cd6, 'cmp dword ptr [eax + 0x20], 0', 'S1_count_kmta_cmp')
expect_ins(C, 0x6f775cda, 'je 0x6f775cde', 'S1_count_kmta_guard_je')
expect_ins(C, 0x6f775cdc, 'inc dword ptr [esi]', 'S1_count_kmta_inc')
expect_ins(C, 0x6f775cde, 'cmp dword ptr [eax], 0', 'S1_count_kmtf_cmp')
expect_ins(C, 0x6f775ce1, 'je 0x6f775ce9', 'S1_count_kmtf_guard_je')
expect_ins(C, 0x6f775ce3, 'mov dword ptr [ebx], 1', 'S1_count_flag_set')
expect_ins(C, 0x6f775ce9, 'add eax, 0x48', 'S1_count_layer_stride')
expect_ins(C, 0x6f775cec, 'test ecx, ecx', 'S1_count_inner_test')
expect_ins(C, 0x6f775cee, 'jne 0x6f775cd3', 'S1_count_inner_backedge')
# 外环尾
expect_ins(C, 0x6f775cf0, 'mov eax, dword ptr [ebp + 8]', 'S1_count_mat_counter_load')
expect_ins(C, 0x6f775cf3, 'add edx, 0xa4', 'S1_count_mat_stride')
expect_ins(C, 0x6f775cf9, 'test eax, eax', 'S1_count_outer_test')
expect_ins(C, 0x6f775cfb, 'jne 0x6f775cc3', 'S1_count_outer_backedge')
# 尾
expect_ins(C, 0x6f775cfd, 'pop edi', 'S1_count_pop_edi')
expect_ins(C, 0x6f775cfe, 'pop esi', 'S1_count_pop_esi')
expect_ins(C, 0x6f775cff, 'pop ebx', 'S1_count_pop_ebx')
expect_ins(C, 0x6f775d00, 'pop ebp', 'S1_count_pop_ebp')
expect_ins(C, 0x6f775d01, 'ret 8', 'S1_count_ret8')
expect_bytes(C, 0x6f775d01, 'c20800', 'S1_count_ret8_bytes')
CD = detail(COUNT)
CJ = jcc_rows(C)
check('S1_count_jcc_rows', CJ == [
    (0x6f775cbe, 'je', '0x6f775cfd'), (0x6f775cce, 'je', '0x6f775cf0'), (0x6f775cda, 'je', '0x6f775cde'),
    (0x6f775ce1, 'je', '0x6f775ce9'), (0x6f775cee, 'jne', '0x6f775cd3'), (0x6f775cfb, 'jne', '0x6f775cc3')], CJ)
check('S1_count_no_call', not any(r[2] == 'call' for r in C), [hex(r[0]) for r in C if r[2] == 'call'])
check('S1_count_jumps_internal', all(COUNT <= int(t, 16) < C_END for (_a, _m, t) in CJ), CJ)
check('S1_count_no_seh', not any('fs:' in r[3] or '0x6fb6a774' in r[3] for r in C))
check('S1_count_ecx_reads', base_reads(CD, 'ecx') == [0xdc4, 0xdc8], base_reads(CD, 'ecx'))
check('S1_count_mem_writes', mem_writes(CD) == [
    (0x6f775c9e, 'ebx', '', 0), (0x6f775ca4, 'esi', '', 0), (0x6f775caa, 'edi', '', 0), (0x6f775cc6, 'ebp', '', 8),
    (0x6f775cd3, 'edi', '', 0), (0x6f775cdc, 'esi', '', 0), (0x6f775ce3, 'ebx', '', 0)], mem_writes(CD))
check('S1_count_layers_inc_is_loop_head', next_addr(C, 0x6f775cd0) == 0x6f775cd3
      and (0x6f775cee, 'jne', '0x6f775cd3') in CJ, 'inner head')
check('S1_count_kmta_guard_skips_inc', txt(at(C, 0x6f775cdc)) == 'inc dword ptr [esi]'
      and next_addr(C, 0x6f775cdc) == 0x6f775cde and at(C, 0x6f775cda)[3] == '0x6f775cde', 'kmta guard')
check('S1_count_kmtf_guard_skips_store', txt(at(C, 0x6f775ce3)) == 'mov dword ptr [ebx], 1'
      and next_addr(C, 0x6f775ce3) == 0x6f775ce9 and at(C, 0x6f775ce1)[3] == '0x6f775ce9', 'kmtf guard')
check('S1_count_eax_writes_in_loop', reg_writes(CD, EAX, 0x6f775cd3, 0x6f775cf0) == [0x6f775ce9],
      reg_writes(CD, EAX, 0x6f775cd3, 0x6f775cf0))
check('S1_count_cursor_plus4_precedes_loop', next_addr(C, 0x6f775cc0) == 0x6f775cc3
      and (0x6f775cfb, 'jne', '0x6f775cc3') in CJ, 'cursor')
check('S1_count_edx_writes_in_outer', reg_writes(CD, EDX, 0x6f775cc3, 0x6f775cfd) == [0x6f775cf3],
      reg_writes(CD, EDX, 0x6f775cc3, 0x6f775cfd))
check('S1_count_counter_save_def', last_def(C, 0x6f775cc6, 'eax') == (0x6f775cc5, 'dec eax'), last_def(C, 0x6f775cc6, 'eax'))
check('S1_count_exit_a_eax_src', last_def(C, 0x6f775cbc, 'eax') == (0x6f775cb0, 'mov eax, dword ptr [ecx + 0xdc4]')
      and at(C, 0x6f775cbe)[2] == 'je', 'exit a')
check('S1_count_exit_b_eax_src', last_def(C, 0x6f775cf9, 'eax') == (0x6f775cf0, 'mov eax, dword ptr [ebp + 8]')
      and next_addr(C, 0x6f775cfb) == 0x6f775cfd and at(C, 0x6f775cfb)[2] == 'jne', 'exit b')
check('S1_count_exit_tail_no_eax_write', reg_writes(CD, EAX, 0x6f775cfd, C_END) == [], 'tail')

# ---- S2 有动画谓词 FUN_6f776660 ----
H = expect_pinned(HASANIM, 'S2_hasanim', 24, 0x6f7766ad)
H_END = 0x6f7766ad
expect_pad('S2_hasanim_pad_pre', 0x6f776657, HASANIM)
expect_pad('S2_hasanim_pad_post', H_END, NB_POST)
check('S2_hasanim_prologue_bytes', rd(HASANIM, 3).hex() == '558bec', rd(HASANIM, 3).hex())
expect_ins(H, 0x6f776660, 'push ebp', 'S2_hasanim_push_ebp')
expect_ins(H, 0x6f776661, 'mov ebp, esp', 'S2_hasanim_mov_ebp_esp')
# T1 分类器条件：doc+3264 + doc+2614 != doc+2508
expect_ins(H, 0x6f776663, 'mov eax, dword ptr [ecx + 0x3264]', 'S2_t1_load_help')
expect_ins(H, 0x6f776669, 'add eax, dword ptr [ecx + 0x2614]', 'S2_t1_add_bone')
expect_ins(H, 0x6f77666f, 'cmp eax, dword ptr [ecx + 0x2508]', 'S2_t1_cmp_total')
expect_ins(H, 0x6f776675, 'jne 0x6f7766a4', 'S2_t1_jne')
# T2 KMTF 旗≠0
expect_ins(H, 0x6f776677, 'test edx, edx', 'S2_t2_test_flag')
expect_ins(H, 0x6f776679, 'jne 0x6f7766a4', 'S2_t2_jne')
# T3 KMTA 层数≠0
expect_ins(H, 0x6f77667b, 'cmp dword ptr [ebp + 8], edx', 'S2_t3_cmp_kmta')
expect_ins(H, 0x6f77667e, 'jne 0x6f7766a4', 'S2_t3_jne')
# T4/T5/T6 三计数域≠0（无符号高于 0）
expect_ins(H, 0x6f776680, 'cmp dword ptr [ecx + 0x1b5c], edx', 'S2_t4_cmp_1b5c')
expect_ins(H, 0x6f776686, 'ja 0x6f7766a4', 'S2_t4_ja')
expect_ins(H, 0x6f776688, 'cmp dword ptr [ecx + 0xc7c], edx', 'S2_t5_cmp_c7c')
expect_ins(H, 0x6f77668e, 'ja 0x6f7766a4', 'S2_t5_ja')
expect_ins(H, 0x6f776690, 'cmp dword ptr [ecx + 0x4548], edx', 'S2_t6_cmp_4548')
expect_ins(H, 0x6f776696, 'ja 0x6f7766a4', 'S2_t6_ja')
# T7 位旗 bit3
expect_ins(H, 0x6f776698, 'test byte ptr [ebp + 0xc], 8', 'S2_t7_test_bit3')
expect_ins(H, 0x6f77669c, 'jne 0x6f7766a4', 'S2_t7_jne')
# 两出口
expect_ins(H, 0x6f77669e, 'xor eax, eax', 'S2_exit_zero')
expect_ins(H, 0x6f7766a0, 'pop ebp', 'S2_exit_zero_pop')
expect_ins(H, 0x6f7766a1, 'ret 8', 'S2_exit_zero_ret')
expect_ins(H, 0x6f7766a4, 'mov eax, 1', 'S2_exit_one')
expect_ins(H, 0x6f7766a9, 'pop ebp', 'S2_exit_one_pop')
expect_ins(H, 0x6f7766aa, 'ret 8', 'S2_exit_one_ret')
expect_bytes(H, 0x6f7766a1, 'c20800', 'S2_exit_zero_ret_bytes')
expect_bytes(H, 0x6f7766aa, 'c20800', 'S2_exit_one_ret_bytes')
HD = detail(HASANIM)
HJ = jcc_rows(H)
check('S2_hasanim_jcc_rows', HJ == [
    (0x6f776675, 'jne', '0x6f7766a4'), (0x6f776679, 'jne', '0x6f7766a4'), (0x6f77667e, 'jne', '0x6f7766a4'),
    (0x6f776686, 'ja', '0x6f7766a4'), (0x6f77668e, 'ja', '0x6f7766a4'), (0x6f776696, 'ja', '0x6f7766a4'),
    (0x6f77669c, 'jne', '0x6f7766a4')], HJ)
check('S2_hasanim_all_jcc_to_one_exit', [int(t, 16) for (_a, _m, t) in HJ] == [0x6f7766a4] * 7, HJ)
check('S2_hasanim_no_edx_write', reg_writes(HD, EDX) == [], reg_writes(HD, EDX))
check('S2_hasanim_no_call', not any(r[2] == 'call' for r in H), [hex(r[0]) for r in H if r[2] == 'call'])
check('S2_hasanim_jumps_internal', all(HASANIM <= int(t, 16) < H_END for (_a, _m, t) in HJ), HJ)
check('S2_hasanim_no_seh', not any('fs:' in r[3] or '0x6fb6a774' in r[3] for r in H))
check('S2_hasanim_ecx_reads', base_reads(HD, 'ecx') == [0xc7c, 0x1b5c, 0x2508, 0x2614, 0x3264, 0x4548],
      base_reads(HD, 'ecx'))
check('S2_hasanim_no_mem_write', mem_writes(HD) == [], mem_writes(HD))
CMP_EDX = [r[0] for r in H if r[2] == 'cmp' and r[3].endswith(', edx')]
check('S2_hasanim_cmp_edx_rows', CMP_EDX == [0x6f77667b, 0x6f776680, 0x6f776688, 0x6f776690], CMP_EDX)
check('S2_hasanim_edx_zero_guard_precedes', txt(at(H, 0x6f776677)) == 'test edx, edx'
      and txt(at(H, 0x6f776679)) == 'jne 0x6f7766a4' and CMP_EDX[0] == 0x6f77667b > 0x6f776679, 'guard')
check('S2_hasanim_exit_values', next_addr(H, 0x6f77669e) == 0x6f7766a0 and next_addr(H, 0x6f7766a0) == 0x6f7766a1
      and next_addr(H, 0x6f7766a4) == 0x6f7766a9 and next_addr(H, 0x6f7766a9) == 0x6f7766aa, 'exits')
check('S2_hasanim_ret_rows', [r[0] for r in H if r[2] == 'ret'] == [0x6f7766a1, 0x6f7766aa], 'rets')
check('S2_hasanim_jcc_bytes', [at(H, a)[4][:2] for (a, _m, _t) in HJ] == ['75', '75', '75', '77', '77', '77', '75'],
      [at(H, a)[4][:2] for (a, _m, _t) in HJ])

# ---- S3 调度体 FUN_6f774c20 caller 站复核 ----
D = expect_pinned(DISPATCH, 'S3_dispatch', 97, 0x6f774d40)
D_END = 0x6f774d40
expect_ins(D, 0x6f774d3d, 'ret 4', 'S3_dispatch_ret4')
expect_ins(D, 0x6f774c26, 'mov eax, dword ptr [0x6fb6a774]', 'S3_dispatch_cookie')
check('S3_count_callers_rel32', scan_rel32(COUNT) == [(0x6f774c48, 'e8')], scan_rel32(COUNT))
check('S3_hasanim_callers_rel32', scan_rel32(HASANIM) == [(0x6f774cba, 'e8')], scan_rel32(HASANIM))
check('S3_count_imm32_none', scan_imm32(COUNT) == [], scan_imm32(COUNT))
check('S3_hasanim_imm32_none', scan_imm32(HASANIM) == [], scan_imm32(HASANIM))
expect_call(D, 0x6f774c48, COUNT, 'S3_site_count')
expect_call(D, 0x6f774cba, HASANIM, 'S3_site_hasanim')
# 站一：出参三槽
check('S3_site_count_window', rows_in(D, 0x6f774c3b, 0x6f774c48) == [
    (0x6f774c3b, 'lea eax, [ebp - 0x34]'), (0x6f774c3e, 'mov esi, ecx'), (0x6f774c40, 'push eax'),
    (0x6f774c41, 'lea eax, [ebp - 0x38]'),
    (0x6f774c44, 'push eax'), (0x6f774c45, 'lea edx, [ebp - 0x30]'), (0x6f774c48, 'call 0x6f775c90')],
    rows_in(D, 0x6f774c3b, 0x6f774c48))
check('S3_site_count_stack_args', stack_args(D, 0x6f774c48, 2) == ['eax', 'eax'], stack_args(D, 0x6f774c48, 2))
check('S3_site_count_arg1_slot', last_def(D, 0x6f774c44, 'eax') == (0x6f774c41, 'lea eax, [ebp - 0x38]'),
      last_def(D, 0x6f774c44, 'eax'))
check('S3_site_count_arg2_slot', last_def(D, 0x6f774c40, 'eax') == (0x6f774c3b, 'lea eax, [ebp - 0x34]'),
      last_def(D, 0x6f774c40, 'eax'))
check('S3_site_count_edx_slot', last_def(D, 0x6f774c48, 'edx') == (0x6f774c45, 'lea edx, [ebp - 0x30]'),
      last_def(D, 0x6f774c48, 'edx'))
check('S3_site_count_ecx_is_this', last_def(D, 0x6f774c48, 'ecx') is None, last_def(D, 0x6f774c48, 'ecx'))
# 被调体角色 join：arg1(esi)＝KMTA 层数·arg2(edi)＝总层数·edx(ebx)＝旗
check('S3_callee_arg1_role', txt(at(C, 0x6f775c95)) == 'mov esi, dword ptr [ebp + 8]'
      and txt(at(C, 0x6f775cd6)) == 'cmp dword ptr [eax + 0x20], 0' and txt(at(C, 0x6f775cdc)) == 'inc dword ptr [esi]',
      'arg1')
check('S3_callee_arg2_role', txt(at(C, 0x6f775c9b)) == 'mov edi, dword ptr [ebp + 0xc]'
      and txt(at(C, 0x6f775cd3)) == 'inc dword ptr [edi]', 'arg2')
check('S3_callee_edx_role', txt(at(C, 0x6f775c98)) == 'mov ebx, edx' and txt(at(C, 0x6f775cde)) == 'cmp dword ptr [eax], 0'
      and txt(at(C, 0x6f775ce3)) == 'mov dword ptr [ebx], 1', 'edx')
# 站二：谓词实参
check('S3_site_hasanim_stack_args', stack_args(D, 0x6f774cba, 2) == ['edi', 'ebx'], stack_args(D, 0x6f774cba, 2))
check('S3_site_hasanim_arg1_slot', last_def(D, 0x6f774caf, 'edi') == (0x6f774c76, 'mov edi, dword ptr [ebp - 0x38]'),
      last_def(D, 0x6f774caf, 'edi'))
check('S3_site_hasanim_arg2_flag', last_def(D, 0x6f774ca0, 'ebx') == (0x6f774c38, 'mov ebx, edx'),
      last_def(D, 0x6f774ca0, 'ebx'))
check('S3_site_hasanim_edx_slot', last_def(D, 0x6f774cba, 'edx') == (0x6f774c79, 'mov edx, dword ptr [ebp - 0x30]'),
      last_def(D, 0x6f774cba, 'edx'))
check('S3_site_hasanim_ecx_doc', last_def(D, 0x6f774cba, 'ecx') == (0x6f774cad, 'mov ecx, esi')
      and last_def(D, 0x6f774cad, 'esi') == (0x6f774c3e, 'mov esi, ecx'), 'ecx')
DD = detail(DISPATCH)
check('S3_site_hasanim_edx_no_write_between', reg_writes(DD, EDX, 0x6f774c7a, 0x6f774cba) == [],
      reg_writes(DD, EDX, 0x6f774c7a, 0x6f774cba))
# 九槽块：谓词调用前建完·调用后取址交工厂（R131 事实 59 join）
BLOCK = sorted((a, d) for (a, b, ix, d) in mem_writes(DD) if b == 'ebp' and ix == '' and -0x28 <= d <= -8)
check('S3_block_stores', BLOCK == [
    (0x6f774c64, -0x28), (0x6f774c7c, -0x24), (0x6f774c85, -0x20), (0x6f774c8e, -0x18), (0x6f774c97, -0x14),
    (0x6f774ca1, -0x10), (0x6f774caa, -0x1c), (0x6f774cb0, -0xc), (0x6f774cb3, -8)], BLOCK)
check('S3_block_complete_before_predicate', max(a for (a, _d) in BLOCK) < 0x6f774cba
      and last_def(D, 0x6f774cdc, 'ecx') == (0x6f774cbf, 'lea ecx, [ebp - 0x28]') and 0x6f774cbf > 0x6f774cba, 'block')
# 分叉：选择器＝谓词返回值
expect_ins(D, 0x6f774cc2, 'test eax, eax', 'S3_branch_test')
expect_ins(D, 0x6f774cc4, 'je 0x6f774cf6', 'S3_branch_je')
CALLS_BEFORE = [(r[0], r[3]) for r in D if r[2] == 'call' and r[0] < 0x6f774cc4]
check('S3_calls_before_branch', CALLS_BEFORE == [(0x6f774c48, '0x6f775c90'), (0x6f774cba, '0x6f776660')], CALLS_BEFORE)
JT = [int(r[3], 16) for r in D if r[2][0] == 'j' and re.fullmatch(r'0x[0-9a-f]+', r[3])]
check('S3_plain_path_only_via_je', JT.count(0x6f774cf6) == 1 and not any(0x6f774cf7 <= t <= 0x6f774d0b for t in JT)
      and txt(at(D, 0x6f774cf4)) == 'jmp 0x6f774d2b', JT)
# 工厂 0x6f7855c0 实参 (doc+4548, KMTA层数, 旗≠0?总层数:0)
check('S3_factory_stack_args', stack_args(D, 0x6f774cdc, 3) == ['dword ptr [esi + 0x4548]', 'edi', 'eax'],
      stack_args(D, 0x6f774cdc, 3))
check('S3_factory_arg2_slot', last_def(D, 0x6f774cd5, 'edi') == (0x6f774c76, 'mov edi, dword ptr [ebp - 0x38]'),
      last_def(D, 0x6f774cd5, 'edi'))
check('S3_factory_arg3_cmov', last_def(D, 0x6f774cd4, 'eax') == (0x6f774cd0, 'cmovne eax, dword ptr [ebp - 0x34]'),
      last_def(D, 0x6f774cd4, 'eax'))
expect_ins(D, 0x6f774cc6, 'xor eax, eax', 'S3_factory_arg3_zero')
expect_ins(D, 0x6f774cc8, 'test edx, edx', 'S3_factory_arg3_test')
expect_ins(D, 0x6f774cd0, 'cmovne eax, dword ptr [ebp - 0x34]', 'S3_factory_arg3_cmov_row')
check('S3_factory_arg3_edx_src', last_def(D, 0x6f774cc8, 'edx') == (0x6f774c79, 'mov edx, dword ptr [ebp - 0x30]'),
      last_def(D, 0x6f774cc8, 'edx'))
check('S3_factory_edx_doc21fc', last_def(D, 0x6f774cdc, 'edx') == (0x6f774cca, 'mov edx, dword ptr [esi + 0x21fc]'),
      last_def(D, 0x6f774cdc, 'edx'))
check('S3_factory_ecx_block', last_def(D, 0x6f774cdc, 'ecx') == (0x6f774cbf, 'lea ecx, [ebp - 0x28]'),
      last_def(D, 0x6f774cdc, 'ecx'))
expect_call(D, 0x6f774cdc, 0x6f7855c0, 'S3_path_anim_factory')
expect_call(D, 0x6f774ceb, 0x6f774a60, 'S3_path_anim_orchestrator2')
expect_ins(D, 0x6f774cf6, 'mov edx, dword ptr [esi + 0x21fc]', 'S3_path_plain_edx')
expect_call(D, 0x6f774cfc, 0x6f785920, 'S3_path_plain_factory')
expect_call(D, 0x6f774d0b, 0x6f774930, 'S3_path_plain_orchestrator1')
expect_call(D, 0x6f774d1b, 0x6f04f1c0, 'S3_type_check')
check('S3_dispatch_call_count', sum(1 for r in D if r[2] == 'call') == 9, [hex(r[0]) for r in D if r[2] == 'call'])

# ---- S4 姊妹分类器 join（e0326 在档 FUN_6f1292e0／FUN_6f128080）----
S = expect_pinned(SIBLING, 'S4_sibling', 24, 0x6f129323)
K = expect_pinned(KMTF, 'S4_kmtf', 48, 0x6f1280ee)
check('S4_sibling_pads', pad_len(SIBLING, -1) == 4 and pad_len(0x6f129323, +1) == 13,
      (pad_len(SIBLING, -1), pad_len(0x6f129323, +1)))
check('S4_kmtf_pads', pad_len(KMTF, -1) == 6 and pad_len(0x6f1280ee, +1) == 2,
      (pad_len(KMTF, -1), pad_len(0x6f1280ee, +1)))
check('S4_sibling_callers_rel32', scan_rel32(SIBLING) == [(0x6f1261f0, 'e8')], scan_rel32(SIBLING))
check('S4_kmtf_callers_rel32', scan_rel32(KMTF) == [(0x6f1292fa, 'e8')], scan_rel32(KMTF))
check('S4_sibling_imm32_none', scan_imm32(SIBLING) == [], scan_imm32(SIBLING))
check('S4_kmtf_imm32_none', scan_imm32(KMTF) == [], scan_imm32(KMTF))
# 姊妹分类器五项
expect_ins(S, 0x6f1292e0, 'push ebx', 'S4_sibling_push_ebx')
expect_ins(S, 0x6f1292e1, 'push esi', 'S4_sibling_push_esi')
expect_ins(S, 0x6f1292e2, 'mov esi, ecx', 'S4_sibling_obj_to_esi')
expect_ins(S, 0x6f1292e4, 'mov ebx, edx', 'S4_sibling_flag_to_ebx')
expect_ins(S, 0x6f1292e6, 'mov eax, dword ptr [esi + 0x3264]', 'S4s_t1_load_help')
expect_ins(S, 0x6f1292ec, 'add eax, dword ptr [esi + 0x2614]', 'S4s_t1_add_bone')
expect_ins(S, 0x6f1292f2, 'cmp eax, dword ptr [esi + 0x2508]', 'S4s_t1_cmp_total')
expect_ins(S, 0x6f1292f8, 'jne 0x6f12931b', 'S4s_t1_jne')
expect_call(S, 0x6f1292fa, KMTF, 'S4s_t2_call_kmtf')
expect_ins(S, 0x6f1292ff, 'test eax, eax', 'S4s_t2_test')
expect_ins(S, 0x6f129301, 'jne 0x6f12931b', 'S4s_t2_jne')
expect_ins(S, 0x6f129303, 'cmp dword ptr [esi + 0x1b5c], eax', 'S4s_t3_cmp_1b5c')
expect_ins(S, 0x6f129309, 'ja 0x6f12931b', 'S4s_t3_ja')
expect_ins(S, 0x6f12930b, 'cmp dword ptr [esi + 0x4548], eax', 'S4s_t4_cmp_4548')
expect_ins(S, 0x6f129311, 'ja 0x6f12931b', 'S4s_t4_ja')
expect_ins(S, 0x6f129313, 'test bl, 8', 'S4s_t5_test_bit3')
expect_ins(S, 0x6f129316, 'jne 0x6f12931b', 'S4s_t5_jne')
expect_ins(S, 0x6f129318, 'pop esi', 'S4s_exit_zero_pop_esi')
expect_ins(S, 0x6f129319, 'pop ebx', 'S4s_exit_zero_pop_ebx')
expect_ins(S, 0x6f12931a, 'ret', 'S4s_exit_zero_ret')
expect_ins(S, 0x6f12931b, 'pop esi', 'S4s_exit_one_pop_esi')
expect_ins(S, 0x6f12931c, 'mov eax, 1', 'S4s_exit_one')
expect_ins(S, 0x6f129321, 'pop ebx', 'S4s_exit_one_pop_ebx')
expect_ins(S, 0x6f129322, 'ret', 'S4s_exit_one_ret')
SJ = jcc_rows(S)
check('S4_sibling_jcc_rows', SJ == [
    (0x6f1292f8, 'jne', '0x6f12931b'), (0x6f129301, 'jne', '0x6f12931b'), (0x6f129303 + 6, 'ja', '0x6f12931b'),
    (0x6f129311, 'ja', '0x6f12931b'), (0x6f129316, 'jne', '0x6f12931b')], SJ)
SD = detail(SIBLING)
KD = detail(KMTF)
check('S4_sibling_esi_reads', base_reads(SD, 'esi') == [0x1b5c, 0x2508, 0x2614, 0x3264, 0x4548], base_reads(SD, 'esi'))
check('S4_sibling_no_mem_write', mem_writes(SD) == [], mem_writes(SD))
check('S4_doc_read_diff', set(base_reads(SD, 'esi')) < set(base_reads(HD, 'ecx'))
      and sorted(set(base_reads(HD, 'ecx')) - set(base_reads(SD, 'esi'))) == [0xc7c], 'diff')
check('S4_sibling_call_count', sum(1 for r in S if r[2] == 'call') == 1, [hex(r[0]) for r in S if r[2] == 'call'])


def base_norm(t, base):
    return re.sub(r'\[%s \+ ' % base, '[BASE + ', t)


def tok_jump(t):
    return re.sub(r'^(j\w+) 0x[0-9a-f]+$', r'\1 T', t)


T1H = [tok_jump(base_norm(t, 'ecx')) for (_a, t) in rows_in(H, 0x6f776663, 0x6f776675)]
T1S = [tok_jump(base_norm(t, 'esi')) for (_a, t) in rows_in(S, 0x6f1292e6, 0x6f1292f8)]
T1_WANT = ['mov eax, dword ptr [BASE + 0x3264]', 'add eax, dword ptr [BASE + 0x2614]',
           'cmp eax, dword ptr [BASE + 0x2508]', 'jne T']
check('S4_term1_identical', T1H == T1_WANT and T1S == T1_WANT, (T1H, T1S))
ZH_ALL = [re.sub(r', edx$', ', ZERO', base_norm(t, 'ecx')) for (_a, t) in rows_in(H, 0x6f776680, 0x6f776690)
          if t.startswith('cmp')]
ZS = [re.sub(r', eax$', ', ZERO', base_norm(t, 'esi')) for (_a, t) in rows_in(S, 0x6f129303, 0x6f12930b)
      if t.startswith('cmp')]
Z_ALL_WANT = ['cmp dword ptr [BASE + 0x1b5c], ZERO', 'cmp dword ptr [BASE + 0xc7c], ZERO',
              'cmp dword ptr [BASE + 0x4548], ZERO']
Z_WANT = [Z_ALL_WANT[0], Z_ALL_WANT[2]]
check('S4_count_terms_identical', ZH_ALL == Z_ALL_WANT and ZS == Z_WANT, (ZH_ALL, ZS))
check('S4_bit3_terms', txt(at(H, 0x6f776698)).endswith(', 8') and txt(at(S, 0x6f129313)).endswith(', 8'), 'bit3')


def term_tokens(ins, table):
    out = []
    for (addr, tok) in table:
        out.append(tok if at(ins, addr) is not None else 'MISSING@%x' % addr)
    return out


HAS_TERMS = term_tokens(H, [(0x6f776663, 'T1'), (0x6f776677, 'KMTF'), (0x6f77667b, 'KMTA'), (0x6f776680, 'C1B5C'),
                            (0x6f776688, 'CC7C'), (0x6f776690, 'C4548'), (0x6f776698, 'BIT3')])
SIB_TERMS = term_tokens(S, [(0x6f1292e6, 'T1'), (0x6f1292fa, 'KMTF'), (0x6f129303, 'C1B5C'), (0x6f12930b, 'C4548'),
                            (0x6f129313, 'BIT3')])
check('S4_term_sequence', HAS_TERMS == ['T1', 'KMTF', 'KMTA', 'C1B5C', 'CC7C', 'C4548', 'BIT3']
      and SIB_TERMS == ['T1', 'KMTF', 'C1B5C', 'C4548', 'BIT3']
      and SIB_TERMS == [t for t in HAS_TERMS if t not in ('KMTA', 'CC7C')], (HAS_TERMS, SIB_TERMS))
check('S4_one_jcc_per_term', len(HJ) == len(HAS_TERMS) and len(SJ) == len(SIB_TERMS), (len(HJ), len(SJ)))
check('S4_sibling_edx_only_read', reg_writes(SD, EDX) == [], reg_writes(SD, EDX))
# KMTF 存在谓词 FUN_6f128080 全形钉
expect_ins(K, 0x6f128080, 'push ebp', 'S4k_push_ebp')
expect_ins(K, 0x6f128081, 'mov ebp, esp', 'S4k_mov_ebp_esp')
expect_ins(K, 0x6f128086, 'mov eax, dword ptr [ecx + 0xdc4]', 'S4k_doc_mat_count')
expect_ins(K, 0x6f12808f, 'xor edi, edi', 'S4k_mat_index_zero')
expect_ins(K, 0x6f128094, 'test eax, eax', 'S4k_mat_gate_test')
expect_ins(K, 0x6f128096, 'je 0x6f1280d9', 'S4k_mat_gate_je')
expect_ins(K, 0x6f128098, 'mov edx, dword ptr [ecx + 0xdc8]', 'S4k_doc_mat_band')
expect_ins(K, 0x6f12809e, 'xor ebx, ebx', 'S4k_mat_offset_zero')
expect_ins(K, 0x6f1280a3, 'lea esi, [edx + 4]', 'S4k_cursor_mat_plus4')
expect_ins(K, 0x6f1280a6, 'mov edx, dword ptr [esi]', 'S4k_mat_layer_count')
expect_ins(K, 0x6f1280aa, 'test edx, edx', 'S4k_layer_gate_test')
expect_ins(K, 0x6f1280ac, 'je 0x6f1280c8', 'S4k_layer_gate_je')
expect_ins(K, 0x6f1280b1, 'mov eax, dword ptr [ebx + eax + 8]', 'S4k_mat_layer_band')
check('S4k_kmtf_test_adjacent', rows_in(K, 0x6f1280b5, 0x6f1280b8) == [
    (0x6f1280b5, 'add eax, 0x10'), (0x6f1280b8, 'cmp dword ptr [eax], 0')], rows_in(K, 0x6f1280b5, 0x6f1280b8))
expect_ins(K, 0x6f1280bb, 'jne 0x6f1280e2', 'S4k_found_jne')
expect_ins(K, 0x6f1280be, 'add eax, 0x48', 'S4k_layer_stride')
expect_ins(K, 0x6f1280c3, 'jb 0x6f1280b8', 'S4k_inner_backedge')
expect_ins(K, 0x6f1280c9, 'add ebx, 0xa4', 'S4k_mat_offset_stride')
expect_ins(K, 0x6f1280cf, 'add esi, 0xa4', 'S4k_cursor_stride')
expect_ins(K, 0x6f1280d7, 'jb 0x6f1280a6', 'S4k_outer_backedge')
expect_ins(K, 0x6f1280db, 'xor eax, eax', 'S4k_exit_zero')
expect_ins(K, 0x6f1280e1, 'ret', 'S4k_exit_zero_ret')
expect_ins(K, 0x6f1280e2, 'pop edi', 'S4k_exit_one_pop_edi')
expect_ins(K, 0x6f1280e4, 'mov eax, 1', 'S4k_exit_one')
expect_ins(K, 0x6f1280ed, 'ret', 'S4k_exit_one_ret')
check('S4k_ecx_reads', base_reads(KD, 'ecx') == [0xdc4, 0xdc8], base_reads(KD, 'ecx'))
check('S4k_same_doc_reads_as_count', base_reads(KD, 'ecx') == base_reads(CD, 'ecx'), 'doc reads')
check('S4k_no_call', not any(r[2] == 'call' for r in K), [hex(r[0]) for r in K if r[2] == 'call'])
check('S4k_jumps_internal', all(KMTF <= int(t, 16) < 0x6f1280ee for (_a, _m, t) in jcc_rows(K)), jcc_rows(K))
check('S4k_ret_rows', [r[0] for r in K if r[2] == 'ret'] == [0x6f1280e1, 0x6f1280ed], 'rets')
check('S4k_mem_writes_locals_only', all(b == 'ebp' and ix == '' and d < 0 for (_a, b, ix, d) in mem_writes(KD)),
      mem_writes(KD))
# 同一 KMTF 测试形：两体均 `add eax,0x10` 后 `cmp dword ptr [eax],0`·层步 0x48·材质步 0xa4
check('S4_kmtf_test_form_both', [t for (_a, t) in rows_in(C, COUNT, C_END) if t == 'cmp dword ptr [eax], 0'] == [
    'cmp dword ptr [eax], 0'] and [t for (_a, t) in rows_in(K, KMTF, 0x6f1280ee) if t == 'cmp dword ptr [eax], 0'] == [
    'cmp dword ptr [eax], 0'] and (0x6f775cd0, 'add eax, 0x10') in rows_in(C, COUNT, C_END)
    and (0x6f775ce9, 'add eax, 0x48') in rows_in(C, COUNT, C_END) and (0x6f775cf3, 'add edx, 0xa4') in rows_in(C, COUNT, C_END)
    and (0x6f1280be, 'add eax, 0x48') in rows_in(K, KMTF, 0x6f1280ee), 'form')

# ---- S5 在档站点零漂移复钉 ----
ARCH = [
    (0x6f775cb0, 'mov eax, dword ptr [ecx + 0xdc4]'), (0x6f775cb6, 'mov edx, dword ptr [ecx + 0xdc8]'),
    (0x6f775cd0, 'add eax, 0x10'), (0x6f775cd3, 'inc dword ptr [edi]'), (0x6f775cd6, 'cmp dword ptr [eax + 0x20], 0'),
    (0x6f775cdc, 'inc dword ptr [esi]'), (0x6f775ce3, 'mov dword ptr [ebx], 1'), (0x6f775ce9, 'add eax, 0x48'),
    (0x6f775cf3, 'add edx, 0xa4'), (0x6f775cde, 'cmp dword ptr [eax], 0')]
for (_a, _t) in ARCH:
    expect_ins(C, _a, _t, 'S5_arch_count_%x' % _a)
ARCH_D = [
    (0x6f774c3b, 'lea eax, [ebp - 0x34]'), (0x6f774c41, 'lea eax, [ebp - 0x38]'), (0x6f774c45, 'lea edx, [ebp - 0x30]'),
    (0x6f774c48, 'call 0x6f775c90'), (0x6f774c76, 'mov edi, dword ptr [ebp - 0x38]'),
    (0x6f774c79, 'mov edx, dword ptr [ebp - 0x30]'), (0x6f774cc8, 'test edx, edx'),
    (0x6f774cd0, 'cmovne eax, dword ptr [ebp - 0x34]'), (0x6f774cdc, 'call 0x6f7855c0'),
    (0x6f774cfc, 'call 0x6f785920'), (0x6f774ceb, 'call 0x6f774a60'), (0x6f774d0b, 'call 0x6f774930')]
for (_a, _t) in ARCH_D:
    expect_ins(D, _a, _t, 'S5_arch_dispatch_%x' % _a)
# R131 事实 59 九槽业务名表所引 doc 读域站
ARCH_D2 = [
    (0x6f774c4d, 'mov ecx, dword ptr [esi + 0x2614]'), (0x6f774c58, 'add ecx, dword ptr [esi + 0x5460]'),
    (0x6f774c5e, 'mov eax, dword ptr [esi + 0x3264]'), (0x6f774c70, 'mov eax, dword ptr [esi + 0x30e0]'),
    (0x6f774c7f, 'mov eax, dword ptr [esi + 0x33dc]'), (0x6f774c88, 'mov eax, dword ptr [esi + 0x42d4]'),
    (0x6f774c91, 'mov eax, dword ptr [esi + 0x4c14]'), (0x6f774c9a, 'mov eax, dword ptr [esi + 0x55ec]'),
    (0x6f774ca4, 'mov eax, dword ptr [esi + 0x4628]')]
for (_a, _t) in ARCH_D2:
    expect_ins(D, _a, _t, 'S5_arch_block_%x' % _a)
# e0326 在档姊妹分类器站点（probe_e0326x Q2）
ARCH_S = [(0x6f1292e6, 'mov eax, dword ptr [esi + 0x3264]'), (0x6f1292ec, 'add eax, dword ptr [esi + 0x2614]'),
          (0x6f1292f2, 'cmp eax, dword ptr [esi + 0x2508]'), (0x6f1292fa, 'call 0x6f128080'),
          (0x6f129303, 'cmp dword ptr [esi + 0x1b5c], eax')]
for (_a, _t) in ARCH_S:
    expect_ins(S, _a, _t, 'S5_arch_sibling_%x' % _a)

# ---- S6 邻体边界与无孪生副本 ----
P = expect_pinned(NB_PRE, 'S6_nb_pre', 6, 0x6f776657)
expect_ins(P, 0x6f776656, 'ret', 'S6_nb_pre_ret')
Q = disasm_nbytes(NB_POST, 4)
expect_ins(Q, NB_POST, 'lea eax, [ecx + edx]', 'S6_nb_post_body')
expect_ins(Q, 0x6f7766b3, 'ret', 'S6_nb_post_ret')
expect_pad('S6_nb_pre_pad', 0x6f77663c, NB_PRE)
expect_pad('S6_nb_post_pad', 0x6f7766b4, 0x6f7766c0)
NO_TWIN = [(COUNT, C_END), (HASANIM, H_END), (SIBLING, 0x6f129323), (KMTF, 0x6f1280ee), (DISPATCH, D_END)]
for (_va, _end) in NO_TWIN:
    check('S6_no_twin_%x' % _va, sig_hits(rd(_va, _end - _va)) == [_va], sig_hits(rd(_va, _end - _va)))

# ------------------------------------------------------------ summary
SUM.append('probe_render_mtx13_ev.py - RENDER-MTX13-EV zero-bridge probe (w44 R138)')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 count pre-pass 6f775c90 116B/43insns ret 8: (ecx=doc, edx=&flag, arg1=&kmta, arg2=&layers); mats doc+dc4/+dc8 stride a4 '
            '{+4 nlayer, +8 layers}; layer stride 48; per layer layers++ | [L+30]!=0 -> kmta++ | [L+10]!=0 -> flag=1; no call; eax=0 on both exits')
SUM.append('S2 has-anim predicate 6f776660 77B/24insns ret 8: 1 iff doc+3264+doc+2614 != doc+2508 | flag | kmta | doc+1b5c | doc+c7c | doc+4548 | arg2&8; '
            'no call; edx never written')
SUM.append('S3 dispatcher 6f774c20 288B/97insns ret 4: E8 x1 each {6f774c48, 6f774cba}, E9/imm32 none; slots [-0x34]=layers [-0x38]=kmta [-0x30]=flag; '
            'factory 6f7855c0 args (doc+4548, kmta, flag?layers:0); only two calls before the branch')
SUM.append('S4 sibling join: FUN_6f1292e0 67B/24insns ret + FUN_6f128080 110B/48insns ret (any [L+10]!=0); doc-read diff %s' % ' '.join(
    '%x' % d for d in sorted(set(base_reads(HD, 'ecx')) - set(base_reads(SD, 'esi')))))
SUM.append('S5 archived site re-pins x%d -> zero drift (keyrange B3 9, flipbook 8, R129 factory/orchestrator 4, R131 block 9, e0326 sibling 5)' % (
    len(ARCH) + len(ARCH_D) + len(ARCH_D2) + len(ARCH_S)))
SUM.append('S6 neighbours/pads/no-twin: 6f776640 23B/6insns, 6f7766b0 4B/2insns; pads count 10/12, hasanim 9/3, sibling 4/13, kmtf 6/2')
SUM.append('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))

text = '\n'.join(SUM) + '\n'
digest = hashlib.sha256(text.encode('utf-8')).hexdigest()

if '--write' in sys.argv:
    with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('summary written sha256 %s' % digest)
elif '--check' in sys.argv:
    d2 = hashlib.sha256(open(SUMMARY, 'rb').read()).hexdigest()
    check('summary_hash', d2 == digest, 'cur %s want %s' % (d2, digest))

print('PASS %d/%d' % (len(PASS), len(PASS) + len(FAILS)))
for f_ in FAILS:
    print('FAIL: %s' % f_)

sys.exit(0 if not FAILS else 1)
