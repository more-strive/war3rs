#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx12_ev.py — RENDER-MTX12-EV 窗零桥探针（worldrender 台账 w44 第 136 轮）。

任务面＝第 133 轮（RENDER-MTX7-EV）沿留③＝第 135 轮沿留①（e0302 域件）：
  轨挂载族 24 体逐体体级转录（零桥 capstone）＋caller 站复核（做到批内体级全转录＋
  caller 站复核即止）；余量件＝第 135 轮沿留③整数族构造体（本批三异形体的下游）。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - 24 体＝21 个标准薄壳（27B/10 条·ret 0xc·栈 {结果,轨,强制模式}→浮点族成员
    (轨, 结果+目的偏移, 强制模式)）＋三个异形：LITE 对挂 0x6f785ee0（63B/25 条·ret 0x10·
    两次调浮点族 #2·目的 +0xe0/+0xfc）、EVTS 0x6f785fa0（128B/50 条·ret 8·纯时刻键轨记录
    构造体内联实例）、RIBB 异形 0x6f786320（24B/9 条·ret 8·2 栈参→整数族 #2 0x6f780af0）。
  - 洞内壳 0x6f786020（18B/7 条·ret 8→整数族 #1 0x6f780a70·唯一 caller＝e0303 域
    FUN_6f776790 站 0x6f7767f9）＝R133 事实 66 未列的第 25 壳（e0303 既档面·本刀仅钉）。
  - caller 站＝每体 E8 恰 1 站（与 R133 事实 66 逐站零漂移）·E9/imm32 零；前置门
    `cmp [rec+场+4],0`（轨头键数）勘正 R133「[rec+场]」；LITE 对挂门＝或关系。
  - 结果槽步长闭合：0xc4 基类＋尾挂记录 0x1c＋轨挂载记录×0x1c＋域附加字节＝resolve 族
    八域步长（事实 65/66/67 join）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx12_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx12-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx12-ev/（gen_probe.py 钉值生成器＋probe_template_*.py）留盘不入仓。
钉值由 gen_probe.py 自字节派生，不手抄。
"""
import hashlib
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx12-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []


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


def cstr(va, n=64):
    b = rd(va, n)
    k = b.find(b'\0')
    return b[:k if k >= 0 else n]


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
          ('%s %s' % (r[2], r[3])) if r else 'addr 0x%x not decoded' % addr)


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


def sweep(lo, hi):
    """cc-pad / function alternation over [lo, hi) with the disasm() stop rule."""
    out = []
    a = lo
    while a < hi:
        if DATA[va2off(a)] == 0xcc:
            s = a
            while a < hi and DATA[va2off(a)] == 0xcc:
                a += 1
            out.append(['pad', s, a, 0])
            continue
        ins = disasm(a)
        end = a + sum(i[1] for i in ins)
        out.append(['fn', a, end, len(ins)])
        a = end
    return out


def norm(ins):
    """(mnemonic, op_str, size) with rel call/jump targets tokenized."""
    out = []
    for a, sz, m, o, hx in ins:
        if (m == 'call' or m[0] == 'j') and re.fullmatch(r'0x[0-9a-f]+', o):
            o = 'T'
        out.append((m, o, sz))
    return out


GUARD_RX = re.compile(r'cmp dword ptr \[e[sd]i \+ 0x[0-9a-f]+\], 0$')


def site_window(ins, k):
    """Caller window from the guard cmp to the call at index k
    (backward over push/mov/lea, then je, cmp [reg+K],0, optional jne+cmp)."""
    j = k - 1
    while j >= 0 and ins[j][2] in ('push', 'mov', 'lea'):
        j -= 1
    if j < 0 or ins[j][2] != 'je':
        return None
    j -= 1
    if j < 0 or not GUARD_RX.match('%s %s' % (ins[j][2], ins[j][3])):
        return None
    j -= 1
    if j >= 0 and ins[j][2] == 'jne':
        j -= 1
        if j < 0 or not GUARD_RX.match('%s %s' % (ins[j][2], ins[j][3])):
            return None
        j -= 1
    return ins[j + 1:k + 1]


def win_rows(win):
    return [[a, ('%s %s' % (m, o)).strip()] for (a, sz, m, o, hx) in win]


def callee_of(ins, addr):
    r = at(ins, addr)
    return int(r[3], 16) if r is not None and r[2] == 'call' and r[3].startswith('0x') else None


def disp_of(op_str):
    """displacement of the first [reg + 0x..] operand, else None"""
    m = re.search(r'\[[a-z]{3} \+ (0x[0-9a-f]+)\]', op_str)
    return int(m.group(1), 16) if m else None


def call_sites(ins, entry):
    """byte offsets (within the body starting at entry) of the rel32 fields of every direct call"""
    out = []
    for (a, sz, m, o, hx) in ins:
        if m == 'call' and re.fullmatch(r'0x[0-9a-f]+', o):
            out += list(range(a - entry + 1, a - entry + 5))
    return out
# ---- helpers end ----

# ---- generated pins (gen_probe.py derives these from Game.dll bytes; do not hand-edit) ----
PIN = {
    0x6f780a70: '0x6f780a70: 55                   push ebp\n0x6f780a71: 8bec                 mov ebp, esp\n0x6f780a73: 51                   push ecx\n0x6f780a74: 57                   push edi\n0x6f780a75: 8b7d08               mov edi, dword ptr [ebp + 8]\n0x6f780a78: 8bc2                 mov eax, edx\n0x6f780a7a: 8945fc               mov dword ptr [ebp - 4], eax\n0x6f780a7d: 837f0400             cmp dword ptr [edi + 4], 0\n0x6f780a81: 7466                 je 0x6f780ae9\n0x6f780a83: 83781c00             cmp dword ptr [eax + 0x1c], 0\n0x6f780a87: 7460                 je 0x6f780ae9\n0x6f780a89: 8b4714               mov eax, dword ptr [edi + 0x14]\n0x6f780a8c: 53                   push ebx\n0x6f780a8d: 8b5d0c               mov ebx, dword ptr [ebp + 0xc]\n0x6f780a90: 56                   push esi\n0x6f780a91: 8b7708               mov esi, dword ptr [edi + 8]\n0x6f780a94: 894314               mov dword ptr [ebx + 0x14], eax\n0x6f780a97: 83f8ff               cmp eax, -1\n0x6f780a9a: 7407                 je 0x6f780aa3\n0x6f780a9c: 8b06                 mov eax, dword ptr [esi]\n0x6f780a9e: 894508               mov dword ptr [ebp + 8], eax\n0x6f780aa1: eb07                 jmp 0x6f780aaa\n0x6f780aa3: c7450800000000       mov dword ptr [ebp + 8], 0\n0x6f780aaa: c7431800000000       mov dword ptr [ebx + 0x18], 0\n0x6f780ab1: 8bcb                 mov ecx, ebx\n0x6f780ab3: ff7704               push dword ptr [edi + 4]\n0x6f780ab6: e835810000           call 0x6f788bf0\n0x6f780abb: 8b7f04               mov edi, dword ptr [edi + 4]\n0x6f780abe: 85ff                 test edi, edi\n0x6f780ac0: 7417                 je 0x6f780ad9\n0x6f780ac2: 8d4604               lea eax, [esi + 4]\n0x6f780ac5: 8bcb                 mov ecx, ebx\n0x6f780ac7: 50                   push eax\n0x6f780ac8: 8b06                 mov eax, dword ptr [esi]\n0x6f780aca: 2b4508               sub eax, dword ptr [ebp + 8]\n0x6f780acd: 50                   push eax\n0x6f780ace: e89d430000           call 0x6f784e70\n0x6f780ad3: 8d7608               lea esi, [esi + 8]\n0x6f780ad6: 4f                   dec edi\n0x6f780ad7: 75e9                 jne 0x6f780ac2\n0x6f780ad9: 8b45fc               mov eax, dword ptr [ebp - 4]\n0x6f780adc: 8bcb                 mov ecx, ebx\n0x6f780ade: 83c018               add eax, 0x18\n0x6f780ae1: 50                   push eax\n0x6f780ae2: e8a9950000           call 0x6f78a090\n0x6f780ae7: 5e                   pop esi\n0x6f780ae8: 5b                   pop ebx\n0x6f780ae9: 5f                   pop edi\n0x6f780aea: 8be5                 mov esp, ebp\n0x6f780aec: 5d                   pop ebp\n0x6f780aed: c20800               ret 8',
    0x6f780af0: '0x6f780af0: 55                   push ebp\n0x6f780af1: 8bec                 mov ebp, esp\n0x6f780af3: 51                   push ecx\n0x6f780af4: 57                   push edi\n0x6f780af5: 8b7d08               mov edi, dword ptr [ebp + 8]\n0x6f780af8: 8bc2                 mov eax, edx\n0x6f780afa: 8945fc               mov dword ptr [ebp - 4], eax\n0x6f780afd: 837f0400             cmp dword ptr [edi + 4], 0\n0x6f780b01: 7466                 je 0x6f780b69\n0x6f780b03: 83781c00             cmp dword ptr [eax + 0x1c], 0\n0x6f780b07: 7460                 je 0x6f780b69\n0x6f780b09: 8b4714               mov eax, dword ptr [edi + 0x14]\n0x6f780b0c: 53                   push ebx\n0x6f780b0d: 8b5d0c               mov ebx, dword ptr [ebp + 0xc]\n0x6f780b10: 56                   push esi\n0x6f780b11: 8b7708               mov esi, dword ptr [edi + 8]\n0x6f780b14: 894314               mov dword ptr [ebx + 0x14], eax\n0x6f780b17: 83f8ff               cmp eax, -1\n0x6f780b1a: 7407                 je 0x6f780b23\n0x6f780b1c: 8b06                 mov eax, dword ptr [esi]\n0x6f780b1e: 894508               mov dword ptr [ebp + 8], eax\n0x6f780b21: eb07                 jmp 0x6f780b2a\n0x6f780b23: c7450800000000       mov dword ptr [ebp + 8], 0\n0x6f780b2a: c7431800000000       mov dword ptr [ebx + 0x18], 0\n0x6f780b31: 8bcb                 mov ecx, ebx\n0x6f780b33: ff7704               push dword ptr [edi + 4]\n0x6f780b36: e8b5800000           call 0x6f788bf0\n0x6f780b3b: 8b7f04               mov edi, dword ptr [edi + 4]\n0x6f780b3e: 85ff                 test edi, edi\n0x6f780b40: 7417                 je 0x6f780b59\n0x6f780b42: 8d4604               lea eax, [esi + 4]\n0x6f780b45: 8bcb                 mov ecx, ebx\n0x6f780b47: 50                   push eax\n0x6f780b48: 8b06                 mov eax, dword ptr [esi]\n0x6f780b4a: 2b4508               sub eax, dword ptr [ebp + 8]\n0x6f780b4d: 50                   push eax\n0x6f780b4e: e81d430000           call 0x6f784e70\n0x6f780b53: 8d7608               lea esi, [esi + 8]\n0x6f780b56: 4f                   dec edi\n0x6f780b57: 75e9                 jne 0x6f780b42\n0x6f780b59: 8b45fc               mov eax, dword ptr [ebp - 4]\n0x6f780b5c: 8bcb                 mov ecx, ebx\n0x6f780b5e: 83c018               add eax, 0x18\n0x6f780b61: 50                   push eax\n0x6f780b62: e829950000           call 0x6f78a090\n0x6f780b67: 5e                   pop esi\n0x6f780b68: 5b                   pop ebx\n0x6f780b69: 5f                   pop edi\n0x6f780b6a: 8be5                 mov esp, ebp\n0x6f780b6c: 5d                   pop ebp\n0x6f780b6d: c20800               ret 8',
    0x6f785ea0: '0x6f785ea0: 55                   push ebp\n0x6f785ea1: 8bec                 mov ebp, esp\n0x6f785ea3: ff7510               push dword ptr [ebp + 0x10]\n0x6f785ea6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f785ea9: 0550010000           add eax, 0x150\n0x6f785eae: 50                   push eax\n0x6f785eaf: ff750c               push dword ptr [ebp + 0xc]\n0x6f785eb2: e8b9a5ffff           call 0x6f780470\n0x6f785eb7: 5d                   pop ebp\n0x6f785eb8: c20c00               ret 0xc',
    0x6f785ec0: '0x6f785ec0: 55                   push ebp\n0x6f785ec1: 8bec                 mov ebp, esp\n0x6f785ec3: ff7510               push dword ptr [ebp + 0x10]\n0x6f785ec6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f785ec9: 056c010000           add eax, 0x16c\n0x6f785ece: 50                   push eax\n0x6f785ecf: ff750c               push dword ptr [ebp + 0xc]\n0x6f785ed2: e899a7ffff           call 0x6f780670\n0x6f785ed7: 5d                   pop ebp\n0x6f785ed8: c20c00               ret 0xc',
    0x6f785ee0: '0x6f785ee0: 55                   push ebp\n0x6f785ee1: 8bec                 mov ebp, esp\n0x6f785ee3: 51                   push ecx\n0x6f785ee4: 53                   push ebx\n0x6f785ee5: 56                   push esi\n0x6f785ee6: 8b7508               mov esi, dword ptr [ebp + 8]\n0x6f785ee9: 8bda                 mov ebx, edx\n0x6f785eeb: ff7514               push dword ptr [ebp + 0x14]\n0x6f785eee: 894dfc               mov dword ptr [ebp - 4], ecx\n0x6f785ef1: 8d86e0000000         lea eax, [esi + 0xe0]\n0x6f785ef7: 50                   push eax\n0x6f785ef8: ff750c               push dword ptr [ebp + 0xc]\n0x6f785efb: e870a4ffff           call 0x6f780370\n0x6f785f00: ff7514               push dword ptr [ebp + 0x14]\n0x6f785f03: 8b4dfc               mov ecx, dword ptr [ebp - 4]\n0x6f785f06: 8d86fc000000         lea eax, [esi + 0xfc]\n0x6f785f0c: 50                   push eax\n0x6f785f0d: ff7510               push dword ptr [ebp + 0x10]\n0x6f785f10: 8bd3                 mov edx, ebx\n0x6f785f12: e859a4ffff           call 0x6f780370\n0x6f785f17: 5e                   pop esi\n0x6f785f18: 5b                   pop ebx\n0x6f785f19: 8be5                 mov esp, ebp\n0x6f785f1b: 5d                   pop ebp\n0x6f785f1c: c21000               ret 0x10',
    0x6f785f20: '0x6f785f20: 55                   push ebp\n0x6f785f21: 8bec                 mov ebp, esp\n0x6f785f23: ff7510               push dword ptr [ebp + 0x10]\n0x6f785f26: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f785f29: 0518010000           add eax, 0x118\n0x6f785f2e: 50                   push eax\n0x6f785f2f: ff750c               push dword ptr [ebp + 0xc]\n0x6f785f32: e839a5ffff           call 0x6f780470\n0x6f785f37: 5d                   pop ebp\n0x6f785f38: c20c00               ret 0xc',
    0x6f785f40: '0x6f785f40: 55                   push ebp\n0x6f785f41: 8bec                 mov ebp, esp\n0x6f785f43: ff7510               push dword ptr [ebp + 0x10]\n0x6f785f46: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f785f49: 0550010000           add eax, 0x150\n0x6f785f4e: 50                   push eax\n0x6f785f4f: ff750c               push dword ptr [ebp + 0xc]\n0x6f785f52: e819a6ffff           call 0x6f780570\n0x6f785f57: 5d                   pop ebp\n0x6f785f58: c20c00               ret 0xc',
    0x6f785f60: '0x6f785f60: 55                   push ebp\n0x6f785f61: 8bec                 mov ebp, esp\n0x6f785f63: ff7510               push dword ptr [ebp + 0x10]\n0x6f785f66: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f785f69: 056c010000           add eax, 0x16c\n0x6f785f6e: 50                   push eax\n0x6f785f6f: ff750c               push dword ptr [ebp + 0xc]\n0x6f785f72: e8f9a5ffff           call 0x6f780570\n0x6f785f77: 5d                   pop ebp\n0x6f785f78: c20c00               ret 0xc',
    0x6f785f80: '0x6f785f80: 55                   push ebp\n0x6f785f81: 8bec                 mov ebp, esp\n0x6f785f83: ff7510               push dword ptr [ebp + 0x10]\n0x6f785f86: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f785f89: 0550010000           add eax, 0x150\n0x6f785f8e: 50                   push eax\n0x6f785f8f: ff750c               push dword ptr [ebp + 0xc]\n0x6f785f92: e8d9a5ffff           call 0x6f780570\n0x6f785f97: 5d                   pop ebp\n0x6f785f98: c20c00               ret 0xc',
    0x6f785fa0: '0x6f785fa0: 55                   push ebp\n0x6f785fa1: 8bec                 mov ebp, esp\n0x6f785fa3: 51                   push ecx\n0x6f785fa4: 57                   push edi\n0x6f785fa5: 8b7d0c               mov edi, dword ptr [ebp + 0xc]\n0x6f785fa8: 8bc2                 mov eax, edx\n0x6f785faa: 8945fc               mov dword ptr [ebp - 4], eax\n0x6f785fad: 837f0400             cmp dword ptr [edi + 4], 0\n0x6f785fb1: 7466                 je 0x6f786019\n0x6f785fb3: 83781c00             cmp dword ptr [eax + 0x1c], 0\n0x6f785fb7: 7460                 je 0x6f786019\n0x6f785fb9: 8b4714               mov eax, dword ptr [edi + 0x14]\n0x6f785fbc: 53                   push ebx\n0x6f785fbd: 8b5d08               mov ebx, dword ptr [ebp + 8]\n0x6f785fc0: 56                   push esi\n0x6f785fc1: 8b7708               mov esi, dword ptr [edi + 8]\n0x6f785fc4: 8983d8000000         mov dword ptr [ebx + 0xd8], eax\n0x6f785fca: 83f8ff               cmp eax, -1\n0x6f785fcd: 7407                 je 0x6f785fd6\n0x6f785fcf: 8b06                 mov eax, dword ptr [esi]\n0x6f785fd1: 89450c               mov dword ptr [ebp + 0xc], eax\n0x6f785fd4: eb07                 jmp 0x6f785fdd\n0x6f785fd6: c7450c00000000       mov dword ptr [ebp + 0xc], 0\n0x6f785fdd: 6a04                 push 4\n0x6f785fdf: ff7704               push dword ptr [edi + 4]\n0x6f785fe2: 81c3c4000000         add ebx, 0xc4\n0x6f785fe8: 8bcb                 mov ecx, ebx\n0x6f785fea: e871400000           call 0x6f78a060\n0x6f785fef: 8b7f04               mov edi, dword ptr [edi + 4]\n0x6f785ff2: 85ff                 test edi, edi\n0x6f785ff4: 7413                 je 0x6f786009\n0x6f785ff6: 8b06                 mov eax, dword ptr [esi]\n0x6f785ff8: 8bcb                 mov ecx, ebx\n0x6f785ffa: 2b450c               sub eax, dword ptr [ebp + 0xc]\n0x6f785ffd: 50                   push eax\n0x6f785ffe: e8fd360000           call 0x6f789700\n0x6f786003: 8d7604               lea esi, [esi + 4]\n0x6f786006: 4f                   dec edi\n0x6f786007: 75ed                 jne 0x6f785ff6\n0x6f786009: 8b45fc               mov eax, dword ptr [ebp - 4]\n0x6f78600c: 8bcb                 mov ecx, ebx\n0x6f78600e: 83c018               add eax, 0x18\n0x6f786011: 50                   push eax\n0x6f786012: e879400000           call 0x6f78a090\n0x6f786017: 5e                   pop esi\n0x6f786018: 5b                   pop ebx\n0x6f786019: 5f                   pop edi\n0x6f78601a: 8be5                 mov esp, ebp\n0x6f78601c: 5d                   pop ebp\n0x6f78601d: c20800               ret 8',
    0x6f786020: '0x6f786020: 55                   push ebp\n0x6f786021: 8bec                 mov ebp, esp\n0x6f786023: ff7508               push dword ptr [ebp + 8]\n0x6f786026: ff750c               push dword ptr [ebp + 0xc]\n0x6f786029: e842aaffff           call 0x6f780a70\n0x6f78602e: 5d                   pop ebp\n0x6f78602f: c20800               ret 8',
    0x6f7860b0: '0x6f7860b0: 55                   push ebp\n0x6f7860b1: 8bec                 mov ebp, esp\n0x6f7860b3: ff7510               push dword ptr [ebp + 0x10]\n0x6f7860b6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7860b9: 0534010000           add eax, 0x134\n0x6f7860be: 50                   push eax\n0x6f7860bf: ff750c               push dword ptr [ebp + 0xc]\n0x6f7860c2: e8a9a5ffff           call 0x6f780670\n0x6f7860c7: 5d                   pop ebp\n0x6f7860c8: c20c00               ret 0xc',
    0x6f786160: '0x6f786160: 55                   push ebp\n0x6f786161: 8bec                 mov ebp, esp\n0x6f786163: ff7510               push dword ptr [ebp + 0x10]\n0x6f786166: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786169: 05fc000000           add eax, 0xfc\n0x6f78616e: 50                   push eax\n0x6f78616f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786172: e8f9a3ffff           call 0x6f780570\n0x6f786177: 5d                   pop ebp\n0x6f786178: c20c00               ret 0xc',
    0x6f786180: '0x6f786180: 55                   push ebp\n0x6f786181: 8bec                 mov ebp, esp\n0x6f786183: ff7510               push dword ptr [ebp + 0x10]\n0x6f786186: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786189: 0518010000           add eax, 0x118\n0x6f78618e: 50                   push eax\n0x6f78618f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786192: e8d9a3ffff           call 0x6f780570\n0x6f786197: 5d                   pop ebp\n0x6f786198: c20c00               ret 0xc',
    0x6f7861a0: '0x6f7861a0: 55                   push ebp\n0x6f7861a1: 8bec                 mov ebp, esp\n0x6f7861a3: ff7510               push dword ptr [ebp + 0x10]\n0x6f7861a6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7861a9: 0518010000           add eax, 0x118\n0x6f7861ae: 50                   push eax\n0x6f7861af: ff750c               push dword ptr [ebp + 0xc]\n0x6f7861b2: e8b9a3ffff           call 0x6f780570\n0x6f7861b7: 5d                   pop ebp\n0x6f7861b8: c20c00               ret 0xc',
    0x6f7861c0: '0x6f7861c0: 55                   push ebp\n0x6f7861c1: 8bec                 mov ebp, esp\n0x6f7861c3: ff7510               push dword ptr [ebp + 0x10]\n0x6f7861c6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7861c9: 0534010000           add eax, 0x134\n0x6f7861ce: 50                   push eax\n0x6f7861cf: ff750c               push dword ptr [ebp + 0xc]\n0x6f7861d2: e899a3ffff           call 0x6f780570\n0x6f7861d7: 5d                   pop ebp\n0x6f7861d8: c20c00               ret 0xc',
    0x6f7861e0: '0x6f7861e0: 55                   push ebp\n0x6f7861e1: 8bec                 mov ebp, esp\n0x6f7861e3: ff7510               push dword ptr [ebp + 0x10]\n0x6f7861e6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7861e9: 056c010000           add eax, 0x16c\n0x6f7861ee: 50                   push eax\n0x6f7861ef: ff750c               push dword ptr [ebp + 0xc]\n0x6f7861f2: e879a3ffff           call 0x6f780570\n0x6f7861f7: 5d                   pop ebp\n0x6f7861f8: c20c00               ret 0xc',
    0x6f786200: '0x6f786200: 55                   push ebp\n0x6f786201: 8bec                 mov ebp, esp\n0x6f786203: ff7510               push dword ptr [ebp + 0x10]\n0x6f786206: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786209: 05e0000000           add eax, 0xe0\n0x6f78620e: 50                   push eax\n0x6f78620f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786212: e859a3ffff           call 0x6f780570\n0x6f786217: 5d                   pop ebp\n0x6f786218: c20c00               ret 0xc',
    0x6f786220: '0x6f786220: 55                   push ebp\n0x6f786221: 8bec                 mov ebp, esp\n0x6f786223: ff7510               push dword ptr [ebp + 0x10]\n0x6f786226: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786229: 05e0000000           add eax, 0xe0\n0x6f78622e: 50                   push eax\n0x6f78622f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786232: e839a3ffff           call 0x6f780570\n0x6f786237: 5d                   pop ebp\n0x6f786238: c20c00               ret 0xc',
    0x6f786240: '0x6f786240: 55                   push ebp\n0x6f786241: 8bec                 mov ebp, esp\n0x6f786243: ff7510               push dword ptr [ebp + 0x10]\n0x6f786246: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786249: 05fc000000           add eax, 0xfc\n0x6f78624e: 50                   push eax\n0x6f78624f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786252: e819a3ffff           call 0x6f780570\n0x6f786257: 5d                   pop ebp\n0x6f786258: c20c00               ret 0xc',
    0x6f786260: '0x6f786260: 55                   push ebp\n0x6f786261: 8bec                 mov ebp, esp\n0x6f786263: ff7510               push dword ptr [ebp + 0x10]\n0x6f786266: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786269: 0534010000           add eax, 0x134\n0x6f78626e: 50                   push eax\n0x6f78626f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786272: e8f9a2ffff           call 0x6f780570\n0x6f786277: 5d                   pop ebp\n0x6f786278: c20c00               ret 0xc',
    0x6f786280: '0x6f786280: 55                   push ebp\n0x6f786281: 8bec                 mov ebp, esp\n0x6f786283: ff7510               push dword ptr [ebp + 0x10]\n0x6f786286: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786289: 0588010000           add eax, 0x188\n0x6f78628e: 50                   push eax\n0x6f78628f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786292: e8d9a2ffff           call 0x6f780570\n0x6f786297: 5d                   pop ebp\n0x6f786298: c20c00               ret 0xc',
    0x6f7862a0: '0x6f7862a0: 55                   push ebp\n0x6f7862a1: 8bec                 mov ebp, esp\n0x6f7862a3: ff7510               push dword ptr [ebp + 0x10]\n0x6f7862a6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7862a9: 0534010000           add eax, 0x134\n0x6f7862ae: 50                   push eax\n0x6f7862af: ff750c               push dword ptr [ebp + 0xc]\n0x6f7862b2: e8b9a2ffff           call 0x6f780570\n0x6f7862b7: 5d                   pop ebp\n0x6f7862b8: c20c00               ret 0xc',
    0x6f7862c0: '0x6f7862c0: 55                   push ebp\n0x6f7862c1: 8bec                 mov ebp, esp\n0x6f7862c3: ff7510               push dword ptr [ebp + 0x10]\n0x6f7862c6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7862c9: 0518010000           add eax, 0x118\n0x6f7862ce: 50                   push eax\n0x6f7862cf: ff750c               push dword ptr [ebp + 0xc]\n0x6f7862d2: e899a1ffff           call 0x6f780470\n0x6f7862d7: 5d                   pop ebp\n0x6f7862d8: c20c00               ret 0xc',
    0x6f7862e0: '0x6f7862e0: 55                   push ebp\n0x6f7862e1: 8bec                 mov ebp, esp\n0x6f7862e3: ff7510               push dword ptr [ebp + 0x10]\n0x6f7862e6: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7862e9: 05e0000000           add eax, 0xe0\n0x6f7862ee: 50                   push eax\n0x6f7862ef: ff750c               push dword ptr [ebp + 0xc]\n0x6f7862f2: e879a2ffff           call 0x6f780570\n0x6f7862f7: 5d                   pop ebp\n0x6f7862f8: c20c00               ret 0xc',
    0x6f786300: '0x6f786300: 55                   push ebp\n0x6f786301: 8bec                 mov ebp, esp\n0x6f786303: ff7510               push dword ptr [ebp + 0x10]\n0x6f786306: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786309: 05fc000000           add eax, 0xfc\n0x6f78630e: 50                   push eax\n0x6f78630f: ff750c               push dword ptr [ebp + 0xc]\n0x6f786312: e859a2ffff           call 0x6f780570\n0x6f786317: 5d                   pop ebp\n0x6f786318: c20c00               ret 0xc',
    0x6f786320: '0x6f786320: 55                   push ebp\n0x6f786321: 8bec                 mov ebp, esp\n0x6f786323: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786326: 0550010000           add eax, 0x150\n0x6f78632b: 50                   push eax\n0x6f78632c: ff750c               push dword ptr [ebp + 0xc]\n0x6f78632f: e8bca7ffff           call 0x6f780af0\n0x6f786334: 5d                   pop ebp\n0x6f786335: c20800               ret 8',
}
LAYOUT = [
    ['pad', 0x6f785e94, 0x6f785ea0, 0],
    ['fn', 0x6f785ea0, 0x6f785ebb, 10],
    ['pad', 0x6f785ebb, 0x6f785ec0, 0],
    ['fn', 0x6f785ec0, 0x6f785edb, 10],
    ['pad', 0x6f785edb, 0x6f785ee0, 0],
    ['fn', 0x6f785ee0, 0x6f785f1f, 25],
    ['pad', 0x6f785f1f, 0x6f785f20, 0],
    ['fn', 0x6f785f20, 0x6f785f3b, 10],
    ['pad', 0x6f785f3b, 0x6f785f40, 0],
    ['fn', 0x6f785f40, 0x6f785f5b, 10],
    ['pad', 0x6f785f5b, 0x6f785f60, 0],
    ['fn', 0x6f785f60, 0x6f785f7b, 10],
    ['pad', 0x6f785f7b, 0x6f785f80, 0],
    ['fn', 0x6f785f80, 0x6f785f9b, 10],
    ['pad', 0x6f785f9b, 0x6f785fa0, 0],
    ['fn', 0x6f785fa0, 0x6f786020, 50],
    ['fn', 0x6f786020, 0x6f786032, 7],
    ['pad', 0x6f786032, 0x6f786040, 0],
    ['fn', 0x6f786040, 0x6f7860ae, 48],
    ['pad', 0x6f7860ae, 0x6f7860b0, 0],
    ['fn', 0x6f7860b0, 0x6f7860cb, 10],
    ['pad', 0x6f7860cb, 0x6f7860d0, 0],
    ['fn', 0x6f7860d0, 0x6f78615a, 56],
    ['pad', 0x6f78615a, 0x6f786160, 0],
    ['fn', 0x6f786160, 0x6f78617b, 10],
    ['pad', 0x6f78617b, 0x6f786180, 0],
    ['fn', 0x6f786180, 0x6f78619b, 10],
    ['pad', 0x6f78619b, 0x6f7861a0, 0],
    ['fn', 0x6f7861a0, 0x6f7861bb, 10],
    ['pad', 0x6f7861bb, 0x6f7861c0, 0],
    ['fn', 0x6f7861c0, 0x6f7861db, 10],
    ['pad', 0x6f7861db, 0x6f7861e0, 0],
    ['fn', 0x6f7861e0, 0x6f7861fb, 10],
    ['pad', 0x6f7861fb, 0x6f786200, 0],
    ['fn', 0x6f786200, 0x6f78621b, 10],
    ['pad', 0x6f78621b, 0x6f786220, 0],
    ['fn', 0x6f786220, 0x6f78623b, 10],
    ['pad', 0x6f78623b, 0x6f786240, 0],
    ['fn', 0x6f786240, 0x6f78625b, 10],
    ['pad', 0x6f78625b, 0x6f786260, 0],
    ['fn', 0x6f786260, 0x6f78627b, 10],
    ['pad', 0x6f78627b, 0x6f786280, 0],
    ['fn', 0x6f786280, 0x6f78629b, 10],
    ['pad', 0x6f78629b, 0x6f7862a0, 0],
    ['fn', 0x6f7862a0, 0x6f7862bb, 10],
    ['pad', 0x6f7862bb, 0x6f7862c0, 0],
    ['fn', 0x6f7862c0, 0x6f7862db, 10],
    ['pad', 0x6f7862db, 0x6f7862e0, 0],
    ['fn', 0x6f7862e0, 0x6f7862fb, 10],
    ['pad', 0x6f7862fb, 0x6f786300, 0],
    ['fn', 0x6f786300, 0x6f78631b, 10],
    ['pad', 0x6f78631b, 0x6f786320, 0],
    ['fn', 0x6f786320, 0x6f786338, 9],
    ['pad', 0x6f786338, 0x6f786340, 0],
    ['fn', 0x6f786340, 0x6f786359, 10],
    ['pad', 0x6f786359, 0x6f786360, 0],
    ['fn', 0x6f786360, 0x6f786379, 10],
    ['pad', 0x6f786379, 0x6f786380, 0],
    ['fn', 0x6f786380, 0x6f786399, 10],
    ['pad', 0x6f786399, 0x6f7863a0, 0],
    ['fn', 0x6f7863a0, 0x6f7863b5, 8],
    ['pad', 0x6f7863b5, 0x6f7863c0, 0],
]
SITE_WIN = {
    '6f785ea0': [[1870091891, 'cmp dword ptr [esi + 0x124], 0'], [1870091898, 'je 0x6f775691'], [1870091900, 'push dword ptr [ebp + 0x14]'], [1870091903, 'mov ecx, dword ptr [ebp - 4]'], [1870091906, 'lea eax, [esi + 0x120]'], [1870091912, 'push eax'], [1870091913, 'push ebx'], [1870091914, 'mov edx, edi'], [1870091916, 'call 0x6f785ea0']],
    '6f785ec0': [[1870091921, 'cmp dword ptr [esi + 0x148], 0'], [1870091928, 'je 0x6f7756af'], [1870091930, 'push dword ptr [ebp + 0x14]'], [1870091933, 'mov ecx, dword ptr [ebp - 4]'], [1870091936, 'lea eax, [esi + 0x144]'], [1870091942, 'push eax'], [1870091943, 'push ebx'], [1870091944, 'mov edx, edi'], [1870091946, 'call 0x6f785ec0']],
    '6f785ee0': [[1870091785, 'cmp dword ptr [esi + 0xac], 0'], [1870091792, 'jne 0x6f77561b'], [1870091794, 'cmp dword ptr [esi + 0xc8], 0'], [1870091801, 'je 0x6f775637'], [1870091803, 'push dword ptr [ebp + 0x14]'], [1870091806, 'mov ecx, dword ptr [ebp - 4]'], [1870091809, 'lea eax, [esi + 0xc4]'], [1870091815, 'push eax'], [1870091816, 'lea eax, [esi + 0xa8]'], [1870091822, 'mov edx, edi'], [1870091824, 'push eax'], [1870091825, 'push ebx'], [1870091826, 'call 0x6f785ee0']],
    '6f785f20': [[1870091831, 'cmp dword ptr [esi + 0xe4], 0'], [1870091838, 'je 0x6f775655'], [1870091840, 'push dword ptr [ebp + 0x14]'], [1870091843, 'mov ecx, dword ptr [ebp - 4]'], [1870091846, 'lea eax, [esi + 0xe0]'], [1870091852, 'push eax'], [1870091853, 'push ebx'], [1870091854, 'mov edx, edi'], [1870091856, 'call 0x6f785f20']],
    '6f785f40': [[1870092149, 'cmp dword ptr [esi + 0xe4], 0'], [1870092156, 'je 0x6f775793'], [1870092158, 'push dword ptr [ebp + 0x14]'], [1870092161, 'mov ecx, dword ptr [ebp - 4]'], [1870092164, 'lea eax, [esi + 0xe0]'], [1870092170, 'push eax'], [1870092171, 'push ebx'], [1870092172, 'mov edx, edi'], [1870092174, 'call 0x6f785f40']],
    '6f785f60': [[1870092531, 'cmp dword ptr [esi + 0xfc], 0'], [1870092538, 'je 0x6f775911'], [1870092540, 'push dword ptr [ebp + 0x14]'], [1870092543, 'mov ecx, dword ptr [ebp - 4]'], [1870092546, 'lea eax, [esi + 0xf8]'], [1870092552, 'push eax'], [1870092553, 'push ebx'], [1870092554, 'mov edx, edi'], [1870092556, 'call 0x6f785f60']],
    '6f785f80': [[1870092501, 'cmp dword ptr [esi + 0xe0], 0'], [1870092508, 'je 0x6f7758f3'], [1870092510, 'push dword ptr [ebp + 0x14]'], [1870092513, 'mov ecx, dword ptr [ebp - 4]'], [1870092516, 'lea eax, [esi + 0xdc]'], [1870092522, 'push eax'], [1870092523, 'push ebx'], [1870092524, 'mov edx, edi'], [1870092526, 'call 0x6f785f80']],
    '6f785fa0': [[1870091575, 'cmp dword ptr [esi + 0x1c], 0'], [1870091579, 'je 0x6f77554f'], [1870091581, 'mov ecx, dword ptr [ebp - 4]'], [1870091584, 'lea eax, [edi + 0xa4]'], [1870091590, 'push eax'], [1870091591, 'push ebx'], [1870091592, 'mov edx, esi'], [1870091594, 'call 0x6f785fa0']],
    '6f7860b0': [[1870091861, 'cmp dword ptr [esi + 0x108], 0'], [1870091868, 'je 0x6f775673'], [1870091870, 'push dword ptr [ebp + 0x14]'], [1870091873, 'mov ecx, dword ptr [ebp - 4]'], [1870091876, 'lea eax, [esi + 0x104]'], [1870091882, 'push eax'], [1870091883, 'push ebx'], [1870091884, 'mov edx, edi'], [1870091886, 'call 0x6f7860b0']],
    '6f786160': [[1870092089, 'cmp dword ptr [esi + 0x120], 0'], [1870092096, 'je 0x6f775757'], [1870092098, 'push dword ptr [ebp + 0x14]'], [1870092101, 'mov ecx, dword ptr [ebp - 4]'], [1870092104, 'lea eax, [esi + 0x11c]'], [1870092110, 'push eax'], [1870092111, 'push ebx'], [1870092112, 'mov edx, edi'], [1870092114, 'call 0x6f786160']],
    '6f786180': [[1870092441, 'cmp dword ptr [esi + 0xa8], 0'], [1870092448, 'je 0x6f7758b7'], [1870092450, 'push dword ptr [ebp + 0x14]'], [1870092453, 'mov ecx, dword ptr [ebp - 4]'], [1870092456, 'lea eax, [esi + 0xa4]'], [1870092462, 'push eax'], [1870092463, 'push ebx'], [1870092464, 'mov edx, edi'], [1870092466, 'call 0x6f786180']],
    '6f7861a0': [[1870092119, 'cmp dword ptr [esi + 0x100], 0'], [1870092126, 'je 0x6f775775'], [1870092128, 'push dword ptr [ebp + 0x14]'], [1870092131, 'mov ecx, dword ptr [ebp - 4]'], [1870092134, 'lea eax, [esi + 0xfc]'], [1870092140, 'push eax'], [1870092141, 'push ebx'], [1870092142, 'mov edx, edi'], [1870092144, 'call 0x6f7861a0']],
    '6f7861c0': [[1870092471, 'cmp dword ptr [esi + 0xc4], 0'], [1870092478, 'je 0x6f7758d5'], [1870092480, 'push dword ptr [ebp + 0x14]'], [1870092483, 'mov ecx, dword ptr [ebp - 4]'], [1870092486, 'lea eax, [esi + 0xc0]'], [1870092492, 'push eax'], [1870092493, 'push ebx'], [1870092494, 'mov edx, edi'], [1870092496, 'call 0x6f7861c0']],
    '6f7861e0': [[1870092239, 'cmp dword ptr [esi + 0x158], 0'], [1870092246, 'je 0x6f7757ed'], [1870092248, 'push dword ptr [ebp + 0x14]'], [1870092251, 'mov ecx, dword ptr [ebp - 4]'], [1870092254, 'lea eax, [esi + 0x154]'], [1870092260, 'push eax'], [1870092261, 'push ebx'], [1870092262, 'mov edx, edi'], [1870092264, 'call 0x6f7861e0']],
    '6f786200': [[1870092561, 'cmp dword ptr [esi + 0x21c], 0'], [1870092568, 'je 0x6f77592f'], [1870092570, 'push dword ptr [ebp + 0x14]'], [1870092573, 'mov ecx, dword ptr [ebp - 4]'], [1870092576, 'lea eax, [esi + 0x218]'], [1870092582, 'push eax'], [1870092583, 'push ebx'], [1870092584, 'mov edx, edi'], [1870092586, 'call 0x6f786200']],
    '6f786220': [[1870092179, 'cmp dword ptr [esi + 0xac], 0'], [1870092186, 'je 0x6f7757b1'], [1870092188, 'push dword ptr [ebp + 0x14]'], [1870092191, 'mov ecx, dword ptr [ebp - 4]'], [1870092194, 'lea eax, [esi + 0xa8]'], [1870092200, 'push eax'], [1870092201, 'push ebx'], [1870092202, 'mov edx, edi'], [1870092204, 'call 0x6f786220']],
    '6f786240': [[1870092591, 'cmp dword ptr [esi + 0x238], 0'], [1870092598, 'je 0x6f77594d'], [1870092600, 'push dword ptr [ebp + 0x14]'], [1870092603, 'mov ecx, dword ptr [ebp - 4]'], [1870092606, 'lea eax, [esi + 0x234]'], [1870092612, 'push eax'], [1870092613, 'push ebx'], [1870092614, 'mov edx, edi'], [1870092616, 'call 0x6f786240']],
    '6f786260': [[1870092209, 'cmp dword ptr [esi + 0xc8], 0'], [1870092216, 'je 0x6f7757cf'], [1870092218, 'push dword ptr [ebp + 0x14]'], [1870092221, 'mov ecx, dword ptr [ebp - 4]'], [1870092224, 'lea eax, [esi + 0xc4]'], [1870092230, 'push eax'], [1870092231, 'push ebx'], [1870092232, 'mov edx, edi'], [1870092234, 'call 0x6f786260']],
    '6f786280': [[1870092269, 'cmp dword ptr [esi + 0x13c], 0'], [1870092276, 'je 0x6f77580b'], [1870092278, 'push dword ptr [ebp + 0x14]'], [1870092281, 'mov ecx, dword ptr [ebp - 4]'], [1870092284, 'lea eax, [esi + 0x138]'], [1870092290, 'push eax'], [1870092291, 'push ebx'], [1870092292, 'mov edx, edi'], [1870092294, 'call 0x6f786280']],
    '6f7862a0': [[1870092878, 'cmp dword ptr [esi + 0xe4], 0'], [1870092885, 'je 0x6f775a6c'], [1870092887, 'push dword ptr [ebp + 0x14]'], [1870092890, 'mov ecx, dword ptr [ebp - 4]'], [1870092893, 'lea eax, [esi + 0xe0]'], [1870092899, 'push eax'], [1870092900, 'push ebx'], [1870092901, 'mov edx, edi'], [1870092903, 'call 0x6f7862a0']],
    '6f7862c0': [[1870092848, 'cmp dword ptr [esi + 0x108], 0'], [1870092855, 'je 0x6f775a4e'], [1870092857, 'push dword ptr [ebp + 0x14]'], [1870092860, 'mov ecx, dword ptr [ebp - 4]'], [1870092863, 'lea eax, [esi + 0x104]'], [1870092869, 'push eax'], [1870092870, 'push ebx'], [1870092871, 'mov edx, edi'], [1870092873, 'call 0x6f7862c0']],
    '6f7862e0': [[1870092761, 'cmp dword ptr [esi + 0xac], 0'], [1870092768, 'je 0x6f7759f7'], [1870092770, 'push dword ptr [ebp + 0x14]'], [1870092773, 'mov ecx, dword ptr [ebp - 4]'], [1870092776, 'lea eax, [esi + 0xa8]'], [1870092782, 'push eax'], [1870092783, 'push ebx'], [1870092784, 'mov edx, edi'], [1870092786, 'call 0x6f7862e0']],
    '6f786300': [[1870092791, 'cmp dword ptr [esi + 0xc8], 0'], [1870092798, 'je 0x6f775a15'], [1870092800, 'push dword ptr [ebp + 0x14]'], [1870092803, 'mov ecx, dword ptr [ebp - 4]'], [1870092806, 'lea eax, [esi + 0xc4]'], [1870092812, 'push eax'], [1870092813, 'push ebx'], [1870092814, 'mov edx, edi'], [1870092816, 'call 0x6f786300']],
    '6f786320': [[1870092821, 'cmp dword ptr [esi + 0x138], 0'], [1870092828, 'je 0x6f775a30'], [1870092830, 'mov ecx, dword ptr [ebp - 4]'], [1870092833, 'lea eax, [esi + 0x134]'], [1870092839, 'push eax'], [1870092840, 'push ebx'], [1870092841, 'mov edx, edi'], [1870092843, 'call 0x6f786320']],
    'hole': [[1870096355, 'mov edx, 0x6fa5cee4'], [1870096360, 'mov ecx, ebx'], [1870096362, 'call 0x6f785db0'], [1870096367, 'lea ecx, [edi + 0xc]'], [1870096370, 'mov edx, ebx'], [1870096372, 'push ecx'], [1870096373, 'mov ecx, dword ptr [ebp - 4]'], [1870096376, 'push eax'], [1870096377, 'call 0x6f786020']],
}
INTF = {
    'a1a2_bytediff': [71, 72, 95, 115],
    'after_a2_n': 32,
    'bf0_head': [[1870171120, 'push ebp'], [1870171121, 'mov ebp, esp'], [1870171123, 'mov eax, dword ptr [ecx + 0x18]'], [1870171126, 'cmp eax, 3'], [1870171129, 'ja 0x6f788c1a'], [1870171131, 'jmp dword ptr [eax*4 + 0x6f788c20]']],
    'evts_vs_a1': [[4, ['mov', 'edi, dword ptr [ebp + 8]', 3], ['mov', 'edi, dword ptr [ebp + 0xc]', 3]], [13, ['mov', 'ebx, dword ptr [ebp + 0xc]', 3], ['mov', 'ebx, dword ptr [ebp + 8]', 3]], [16, ['mov', 'dword ptr [ebx + 0x14], eax', 3], ['mov', 'dword ptr [ebx + 0xd8], eax', 6]], [20, ['mov', 'dword ptr [ebp + 8], eax', 3], ['mov', 'dword ptr [ebp + 0xc], eax', 3]], [22, ['mov', 'dword ptr [ebp + 8], 0', 7], ['mov', 'dword ptr [ebp + 0xc], 0', 7]], [23, ['mov', 'dword ptr [ebx + 0x18], 0', 7], ['push', '4', 2]], [24, ['mov', 'ecx, ebx', 2], ['push', 'dword ptr [edi + 4]', 3]], [25, ['push', 'dword ptr [edi + 4]', 3], ['add', 'ebx, 0xc4', 6]], [26, ['call', 'T', 5], ['mov', 'ecx, ebx', 2]], [27, ['mov', 'edi, dword ptr [edi + 4]', 3], ['call', 'T', 5]], [28, ['test', 'edi, edi', 2], ['mov', 'edi, dword ptr [edi + 4]', 3]], [29, ['je', 'T', 2], ['test', 'edi, edi', 2]], [30, ['lea', 'eax, [esi + 4]', 3], ['je', 'T', 2]], [31, ['mov', 'ecx, ebx', 2], ['mov', 'eax, dword ptr [esi]', 2]], [32, ['push', 'eax', 1], ['mov', 'ecx, ebx', 2]], [33, ['mov', 'eax, dword ptr [esi]', 2], ['sub', 'eax, dword ptr [ebp + 0xc]', 3]], [34, ['sub', 'eax, dword ptr [ebp + 8]', 3], ['push', 'eax', 1]], [35, ['push', 'eax', 1], ['call', 'T', 5]], [36, ['call', 'T', 5], ['lea', 'esi, [esi + 4]', 3]], [37, ['lea', 'esi, [esi + 8]', 3], ['dec', 'edi', 1]], [38, ['dec', 'edi', 1], ['jne', 'T', 2]], [39, ['jne', 'T', 2], ['mov', 'eax, dword ptr [ebp - 4]', 3]], [40, ['mov', 'eax, dword ptr [ebp - 4]', 3], ['mov', 'ecx, ebx', 2]], [41, ['mov', 'ecx, ebx', 2], ['add', 'eax, 0x18', 3]], [42, ['add', 'eax, 0x18', 3], ['push', 'eax', 1]], [43, ['push', 'eax', 1], ['call', 'T', 5]], [44, ['call', 'T', 5], ['pop', 'esi', 1]], [45, ['pop', 'esi', 1], ['pop', 'ebx', 1]], [46, ['pop', 'ebx', 1], ['pop', 'edi', 1]], [47, ['pop', 'edi', 1], ['mov', 'esp, ebp', 2]], [48, ['mov', 'esp, ebp', 2], ['pop', 'ebp', 1]], [49, ['pop', 'ebp', 1], ['ret', '8', 3]]],
    'fn_n': 31,
    'pad_bytes': 180,
    'pad_n': 31,
    'sig_a': '558bec51578b7d088bc28945fc',
    'sig_evts': '558bec51578b7d0c8bc28945fc',
    'tag': 'Interp.cpp',
}
CALLEE = {
    0x6f784e70: [[1870155411, 14], [[1870155408, 'ret 8']], [[1870155389, '0x6f786520']], [1870138062, 1870138190]],
    0x6f789700: [[1870173979, 11], [[1870173976, 'ret 4']], [[1870173965, '0x6f789940']], [1870159870]],
    0x6f78a060: [[1870176394, 19], [[1870176391, 'ret 8']], [[1870176378, '0x6f120628']], [1870159850, 1870171143, 1870171157, 1870171207, 1870171221, 1870171271, 1870171285, 1870171335, 1870171349, 1870171399, 1870171413]],
    0x6f78a090: [[1870176673, 104], [[1870176514, 'ret 4'], [1870176670, 'ret 4']], [[1870176444, '0x6f1205ce'], [1870176480, '0x6f120628'], [1870176523, '0x6f78a000'], [1870176591, '0x6f789e30'], [1870176630, '0x6f789e30']], [1870136150, 1870136406, 1870136662, 1870136918, 1870137174, 1870137430, 1870137686, 1870137942, 1870138082, 1870138210, 1870159890]],
}

# ---------------------------------------------------------- on-record constants
# R133 事实 66 全图行（域·记录场·体址·caller 站）——录自在档文本，逐项由字节机械核对。
TRACK = [
    ('LITE', 0xa8, 0x6f785ee0, 0x6f775632), ('LITE', 0xe0, 0x6f785f20, 0x6f775650),
    ('LITE', 0x104, 0x6f7860b0, 0x6f77566e), ('LITE', 0x120, 0x6f785ea0, 0x6f77568c),
    ('LITE', 0x144, 0x6f785ec0, 0x6f7756aa),
    ('PREM', 0xa4, 0x6f786180, 0x6f7758b2), ('PREM', 0xc0, 0x6f7861c0, 0x6f7758d0),
    ('PREM', 0xdc, 0x6f785f80, 0x6f7758ee), ('PREM', 0xf8, 0x6f785f60, 0x6f77590c),
    ('PREM', 0x218, 0x6f786200, 0x6f77592a), ('PREM', 0x234, 0x6f786240, 0x6f775948),
    ('PRE2', 0x11c, 0x6f786160, 0x6f775752), ('PRE2', 0xfc, 0x6f7861a0, 0x6f775770),
    ('PRE2', 0xe0, 0x6f785f40, 0x6f77578e), ('PRE2', 0xa8, 0x6f786220, 0x6f7757ac),
    ('PRE2', 0xc4, 0x6f786260, 0x6f7757ca), ('PRE2', 0x154, 0x6f7861e0, 0x6f7757e8),
    ('PRE2', 0x138, 0x6f786280, 0x6f775806),
    ('RIBB', 0xa8, 0x6f7862e0, 0x6f7759f2), ('RIBB', 0xc4, 0x6f786300, 0x6f775a10),
    ('RIBB', 0x134, 0x6f786320, 0x6f775a2b), ('RIBB', 0x104, 0x6f7862c0, 0x6f775a49),
    ('RIBB', 0xe0, 0x6f7862a0, 0x6f775a67),
    ('EVTS', 0xa4, 0x6f785fa0, 0x6f77554a),
]
BODIES = sorted(set(t[2] for t in TRACK))
PAIR, EVTS_BODY, RIBB_IRR = 0x6f785ee0, 0x6f785fa0, 0x6f786320
HOLE = 0x6f786020
# R133 事实 64：绑定器九体首调＝resolve 族（域映射）；R135 事实 71：尾挂薄壳。
BINDER = {'EVTS': 0x6f775500, 'LITE': 0x6f7755c0, 'PRE2': 0x6f7756f0, 'PREM': 0x6f775850,
          'RIBB': 0x6f775990, 'ATCH': 0x6f775310, 'BONE': 0x6f7753f0, 'HELP': 0x6f775570}
RESOLVER = {'ATCH': 0x6f785c70, 'BONE': 0x6f785cb0, 'PRE2': 0x6f785cf0, 'PREM': 0x6f785d30,
            'EVTS': 0x6f785d70, 'HELP': 0x6f785de0, 'LITE': 0x6f785e20, 'RIBB': 0x6f785e60}
TAIL_SHELL = 0x6f7863a0
FLOAT_FAM = [0x6f780270, 0x6f780370, 0x6f780470, 0x6f780570, 0x6f780670, 0x6f780770,
             0x6f780870, 0x6f780970]
INT_A1, INT_A2 = 0x6f780a70, 0x6f780af0
STD_HEAD = bytes.fromhex('558becff75108b450805')

# ------------------------------------------------------------ S0 sha gates
check('S0_dll_sha256', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha256', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

# ------------------------------------------------------------ S1 farm layout
LO, HI = 0x6f785e94, 0x6f7863c0
recs = sweep(LO, HI)
dd = next((i for i in range(max(len(recs), len(LAYOUT))) if recs[i:i + 1] != LAYOUT[i:i + 1]), None)
check('S1_layout', dd is None, 'first diff idx %s cur[%s] pin[%s]' % (
    dd, recs[dd] if dd is not None and dd < len(recs) else None,
    LAYOUT[dd] if dd is not None and dd < len(LAYOUT) else None))
fns = [r for r in recs if r[0] == 'fn']
pads = [r for r in recs if r[0] == 'pad']
check('S1_contiguous', bool(recs) and recs[0][1] == LO and recs[-1][2] == HI
      and all(recs[i][2] == recs[i + 1][1] for i in range(len(recs) - 1)))
check('S1_fn_count', len(fns) == INTF['fn_n'], len(fns))
check('S1_pad_segments', len(pads) == INTF['pad_n'] and sum(p[2] - p[1] for p in pads) == INTF['pad_bytes'],
      '%d segs %d B' % (len(pads), sum(p[2] - p[1] for p in pads)))
for p in pads:
    expect_pad('S1_pad_cc_%x' % p[1], p[1], p[2])
rmap = rel32_map()
inner = [(x, f) for r in fns for x in range(r[1] + 1, r[2]) for (f, op) in rmap.get(x, [])]
check('S1_no_inner_rel32_refs', inner == [], inner[:8])
nostart = [r[1] for r in fns if r[1] not in rmap]
check('S1_every_fn_has_incoming_edge', nostart == [], ['0x%x' % a for a in nostart])
check('S1_evts_end_equals_hole_start', [r for r in fns if r[1] == EVTS_BODY][0][2] == HOLE)

# ------------------------------------------------------------ S2 standard shells x21
std = [va for va in BODIES if rd(va, len(STD_HEAD)) == STD_HEAD]
check('S2_std_count', len(std) == 21, len(std))
check('S2_std_family_closed', sorted(sig_hits(STD_HEAD)) == sorted(std),
      ['0x%x' % a for a in sorted(sig_hits(STD_HEAD))])
check('S2_irregular_set', sorted(set(BODIES) - set(std)) == sorted([PAIR, EVTS_BODY, RIBB_IRR]))
DEST = {}
tmpl = None
STD_USE = {}
for va in std:
    ins = expect_pinned(va, 'S2_std_%x' % va, 10, va + 27)
    r9 = at(ins, va + 9)
    dest = int(r9[3].split(', ')[1], 16) if r9 is not None and r9[2] == 'add' else None
    calls = [i for i in ins if i[2] == 'call']
    tgt = int(calls[0][3], 16) if len(calls) == 1 and calls[0][3].startswith('0x') else None
    DEST[va] = dest
    STD_USE[va] = tgt
    expect_ins(ins, va + 3, 'push dword ptr [ebp + 0x10]', 'S2_%x_push_mode' % va)
    expect_ins(ins, va + 6, 'mov eax, dword ptr [ebp + 8]', 'S2_%x_result_arg1' % va)
    expect_ins(ins, va + 14, 'push eax', 'S2_%x_push_dst' % va)
    expect_ins(ins, va + 15, 'push dword ptr [ebp + 0xc]', 'S2_%x_push_track' % va)
    expect_ins(ins, va + 23, 'pop ebp', 'S2_%x_pop_ebp' % va)
    expect_ins(ins, va + 24, 'ret 0xc', 'S2_%x_ret_c' % va)
    cs = calls[0][0] if calls else -1
    t = [(m, 'IMM' if a == va + 9 else ('T' if a == cs else o), sz) for (a, sz, m, o, hx) in ins]
    if tmpl is None:
        tmpl = t
    check('S2_%x_template' % va, t == tmpl)
    check('S2_%x_callee_float_member' % va, tgt in FLOAT_FAM, '0x%x' % tgt if tgt else None)
check('S2_dest_all_resolved', all(d is not None for d in DEST.values()))

# ------------------------------------------------------------ S3 LITE pair mount
P = expect_pinned(PAIR, 'S3_pair', 25, 0x6f785f1f)
expect_ins(P, 0x6f785ee6, 'mov esi, dword ptr [ebp + 8]', 'S3_result_ebx_arg1')
expect_ins(P, 0x6f785ee9, 'mov ebx, edx', 'S3_save_edx')
expect_ins(P, 0x6f785eeb, 'push dword ptr [ebp + 0x14]', 'S3_push_mode_1')
expect_ins(P, 0x6f785eee, 'mov dword ptr [ebp - 4], ecx', 'S3_save_ecx')
expect_ins(P, 0x6f785ef1, 'lea eax, [esi + 0xe0]', 'S3_dst1_e0')
expect_ins(P, 0x6f785ef8, 'push dword ptr [ebp + 0xc]', 'S3_push_track1')
expect_call(P, 0x6f785efb, 0x6f780370, 'S3_call1_float2')
expect_ins(P, 0x6f785f00, 'push dword ptr [ebp + 0x14]', 'S3_push_mode_2')
expect_ins(P, 0x6f785f03, 'mov ecx, dword ptr [ebp - 4]', 'S3_restore_ecx')
expect_ins(P, 0x6f785f06, 'lea eax, [esi + 0xfc]', 'S3_dst2_fc')
expect_ins(P, 0x6f785f0d, 'push dword ptr [ebp + 0x10]', 'S3_push_track2')
expect_ins(P, 0x6f785f10, 'mov edx, ebx', 'S3_restore_edx')
expect_call(P, 0x6f785f12, 0x6f780370, 'S3_call2_float2')
expect_ins(P, 0x6f785f1c, 'ret 0x10', 'S3_ret_10')
check('S3_two_calls_only', [i[0] for i in P if i[2] == 'call'] == [0x6f785efb, 0x6f785f12])
PAIR_DESTS = [0xe0, 0xfc]

# ------------------------------------------------------------ S4 EVTS inlined ctor
E = expect_pinned(EVTS_BODY, 'S4_evts', 50, 0x6f786020)
expect_ins(E, 0x6f785fa5, 'mov edi, dword ptr [ebp + 0xc]', 'S4_track_arg2')
expect_ins(E, 0x6f785fa8, 'mov eax, edx', 'S4_edx_dataseg')
expect_ins(E, 0x6f785fad, 'cmp dword ptr [edi + 4], 0', 'S4_gate_keys')
expect_ins(E, 0x6f785fb3, 'cmp dword ptr [eax + 0x1c], 0', 'S4_gate_dataseg_1c')
expect_ins(E, 0x6f785fbd, 'mov ebx, dword ptr [ebp + 8]', 'S4_result_ebx_arg1')
expect_ins(E, 0x6f785fc4, 'mov dword ptr [ebx + 0xd8], eax', 'S4_gseq_write_d8')
expect_ins(E, 0x6f785fdd, 'push 4', 'S4_push_elemsize_4')
expect_ins(E, 0x6f785fdf, 'push dword ptr [edi + 4]', 'S4_push_keycount')
expect_ins(E, 0x6f785fe2, 'add ebx, 0xc4', 'S4_record_at_c4')
expect_call(E, 0x6f785fea, 0x6f78a060, 'S4_call_alloc')
expect_call(E, 0x6f785ffe, 0x6f789700, 'S4_call_append')
expect_ins(E, 0x6f786003, 'lea esi, [esi + 4]', 'S4_src_stride_4')
expect_ins(E, 0x6f78600e, 'add eax, 0x18', 'S4_push_seqband')
expect_call(E, 0x6f786012, 0x6f78a090, 'S4_call_framerange')
expect_ins(E, 0x6f78601d, 'ret 8', 'S4_ret_8')
check('S4_three_calls_only', [i[0] for i in E if i[2] == 'call'] == [0x6f785fea, 0x6f785ffe, 0x6f786012])
evts_writes = sorted(set(disp_of(i[3]) for i in E if i[2] == 'mov' and i[3].startswith('dword ptr [ebx + ')))
check('S4_record_fields', evts_writes == [0xd8], evts_writes)
EVTS_REC = max(evts_writes) + 4 - 0xc4

# ------------------------------------------------------------ S5 RIBB irregular
R = expect_pinned(RIBB_IRR, 'S5_ribb_irr', 9, 0x6f786338)
expect_ins(R, 0x6f786323, 'mov eax, dword ptr [ebp + 8]', 'S5_result_arg1')
expect_ins(R, 0x6f786326, 'add eax, 0x150', 'S5_dst_150')
expect_ins(R, 0x6f78632c, 'push dword ptr [ebp + 0xc]', 'S5_push_track')
expect_call(R, 0x6f78632f, INT_A2, 'S5_call_intA2')
expect_ins(R, 0x6f786335, 'ret 8', 'S5_ret_8')
check('S5_no_mode_push', [i for i in R if i[2] == 'push' and '[ebp + 0x10]' in i[3]] == [])
DEST[RIBB_IRR] = 0x150

# ------------------------------------------------------------ S6 hole shell (e0303 domain)
H = disasm(0x6f776790)
check('S6_host_extent', len(H) == 96 and 0x6f776790 + sum(i[1] for i in H) == 0x6f77687c,
      '%d 0x%x' % (len(H), 0x6f776790 + sum(i[1] for i in H)))
check('S6_host_is_call_target', [f for (f, op) in scan_rel32(0x6f776790) if op == 'e8'] == [0x6f774b47])
hk = [i for i, x in enumerate(H) if x[0] == 0x6f7767f9]
check('S6_hole_site_window', len(hk) == 1 and win_rows(H[hk[0] - 8:hk[0] + 1]) == SITE_WIN['hole'])
expect_call(H, 0x6f7767ea, 0x6f785db0, 'S6_host_call_flipbook_append')
expect_ins(H, 0x6f7767e3, 'mov edx, 0x6fa5cee4', 'S6_host_edx_name')
expect_ins(H, 0x6f7767ef, 'lea ecx, [edi + 0xc]', 'S6_host_track_edi_c')
expect_ins(H, 0x6f7767f8, 'push eax', 'S6_host_push_dst')
expect_call(H, 0x6f7767f9, HOLE, 'S6_host_call_hole')
hole = expect_pinned(HOLE, 'S6_hole', 7, 0x6f786032)
expect_ins(hole, 0x6f786023, 'push dword ptr [ebp + 8]', 'S6_hole_push_dst')
expect_ins(hole, 0x6f786026, 'push dword ptr [ebp + 0xc]', 'S6_hole_push_track')
expect_call(hole, 0x6f786029, INT_A1, 'S6_hole_call_intA1')
expect_ins(hole, 0x6f78602f, 'ret 8', 'S6_hole_ret_8')
check('S6_hole_callers', [f for (f, op) in scan_rel32(HOLE) if op == 'e8'] == [0x6f7767f9]
      and [f for (f, op) in scan_rel32(HOLE) if op == 'e9'] == [] and scan_imm32(HOLE) == [])

# ------------------------------------------------------------ S7 caller sites x24
BINS = {dom: disasm(va) for dom, va in BINDER.items()}
BEND = {dom: va + sum(i[1] for i in BINS[dom]) for dom, va in BINDER.items()}


def binder_of(addr):
    return [d for d in BINDER if BINDER[d] <= addr < BEND[d]]


for (dom, field, body, site) in TRACK:
    hits = scan_rel32(body)
    e8 = [f for (f, op) in hits if op == 'e8']
    e9 = [f for (f, op) in hits if op == 'e9']
    check('S7_e8_%x' % body, e8 == [site], ['0x%x' % f for f in e8])
    check('S7_e9_%x' % body, e9 == [], ['0x%x' % f for f in e9])
    check('S7_imm32_%x' % body, scan_imm32(body) == [], ['0x%x' % a for a in scan_imm32(body)])
    check('S7_site_in_binder_%x' % body, binder_of(site) == [dom], binder_of(site))
    bins = BINS[dom]
    k = [i for i, x in enumerate(bins) if x[0] == site]
    ok = len(k) == 1 and callee_of(bins, site) == body
    win = site_window(bins, k[0]) if ok else None
    rows = win_rows(win) if win else None
    check('S7_window_%x' % body, rows == SITE_WIN['%x' % body], rows)
    txt = [r[1] for r in rows] if rows else []
    K = [disp_of(t) for t in txt if t.startswith('cmp ')]
    F = [disp_of(t) for t in txt if t.startswith('lea eax, ')]
    pushes = [t for t in txt if t.startswith('push ')]
    jes = [t for t in txt if t.startswith('je ')]
    jnes = [t for t in txt if t.startswith('jne ')]
    if body == PAIR:
        # 窗口指令序＝cmp[+ac]·jne·cmp[+c8]·je·…·lea[+c4]（先压·深栈位=[ebp+0x10]）·lea[+a8]（后压·[ebp+0xc]）
        check('S7_pair_guard_or_%x' % body, K == [0xac, 0xc8] and F == [0xc4, 0xa8]
              and jnes == ['jne 0x6f77561b'], 'K=%s F=%s jnes=%s' % (K, F, jnes))
    elif body == EVTS_BODY:
        # EVTS 站窗口的 cmp 即 +0x1c 门本身（绑定目标·esi）＝无轨键数前置门（键数门在体内）
        check('S7_evts_no_keycount_pregate_%x' % body, K == [0x1c] and F == [field] and jnes == [],
              'K=%s F=%s' % (K, F))
    else:
        check('S7_guard_field_plus4_%x' % body, K == [field + 4] and F == [field] and jnes == [],
              'K=%s F=%s' % (K, F))
    has_mode = 'push dword ptr [ebp + 0x14]' in pushes
    if body in (EVTS_BODY, RIBB_IRR):
        check('S7_no_mode_%x' % body, not has_mode and len(pushes) == 2 and pushes[-1] == 'push ebx',
              pushes)
    else:
        check('S7_mode_push_%x' % body, has_mode and pushes[0] == 'push dword ptr [ebp + 0x14]'
              and pushes[-1] == 'push ebx' and 'mov ecx, dword ptr [ebp - 4]' in txt, pushes)
    check('S7_guard_je_%x' % body, len(jes) == 1 and len(jnes) == (1 if body == PAIR else 0)
          and txt[-1] == 'call 0x%x' % body, '%s %s' % (jes, txt[-1]))

# ------------------------------------------------------------ S8 +0x1c gates
GATE = [('EVTS', 0x6f775537, 'esi'), ('LITE', 0x6f7755ff, 'edi'), ('PRE2', 0x6f77572f, 'edi'),
        ('PREM', 0x6f77588f, 'edi'), ('RIBB', 0x6f7759cf, 'edi')]
for (dom, gaddr, reg) in GATE:
    bins = BINS[dom]
    gi = [i for i, x in enumerate(bins) if x[0] == gaddr]
    g = at(bins, gaddr)
    ok = g is not None and ('%s %s' % (g[2], g[3])).strip() == 'cmp dword ptr [%s + 0x1c], 0' % reg
    check('S8_gate_%s' % dom, ok, ('%s %s' % (g[2], g[3])) if g else None)
    je = bins[gi[0] + 1] if gi else None
    last_site = max(t[3] for t in TRACK if t[0] == dom)
    check('S8_gate_je_skips_all_%s' % dom, je is not None and je[2] == 'je'
          and int(je[3], 16) > last_site and gaddr < min(t[3] for t in TRACK if t[0] == dom), je[3] if je else None)
for dom in ('ATCH', 'BONE', 'HELP'):
    calls = [int(i[3], 16) for i in BINS[dom] if i[2] == 'call' and i[3].startswith('0x')]
    check('S8_%s_no_track_mount' % dom, not (set(calls) & set(BODIES)) and not any('+ 0x1c]' in i[3] for i in BINS[dom]))
F1 = disasm(0x6f780270)
expect_ins(F1, 0x6f7802cb, 'cmp dword ptr [edx + 0x1c], 0', 'S8_ctor_float_gate')

# ------------------------------------------------------------ S9 stride closure x8
A1 = disasm(INT_A1)
expect_ins(A1, 0x6f780a83, 'cmp dword ptr [eax + 0x1c], 0', 'S8_ctor_int_gate')
CLOSURE = []
for dom in sorted(BINDER):
    bins = BINS[dom]
    calls = [(i[0], int(i[3], 16)) for i in bins if i[2] == 'call' and i[3].startswith('0x')]
    check('S9_%s_first_call_resolver' % dom, calls[0][1] == RESOLVER[dom], '0x%x' % calls[0][1])
    rins = disasm(RESOLVER[dom])
    im = [i for i in rins if i[2] == 'imul']
    stride = int(im[0][3].split(', ')[2], 16) if len(im) == 1 else None
    check('S9_%s_resolver_single_imul' % dom, stride is not None, stride)
    nxt = at(bins, calls[0][0] + 5)
    rreg = nxt[3].split(', ')[0] if nxt is not None and nxt[2] == 'mov' and nxt[3].endswith(', eax') else None
    dests = []
    for (d2, field, body, site) in TRACK:
        if d2 == dom:
            dests += PAIR_DESTS if body == PAIR else ([0xc4] if body == EVTS_BODY else [DEST[body]])
    tail = TAIL_SHELL in [t for (s, t) in calls]
    if dom == 'EVTS':
        check('S9_EVTS_dest_c4', dests == [0xc4], dests)
        base_end = 0xc4 + EVTS_REC
    else:
        dests_s = sorted(dests)
        check('S9_%s_dests_contiguous' % dom, dests_s == [0xe0 + 0x1c * k for k in range(len(dests_s))]
              and len(dests_s) == len(set(dests_s)), ['0x%x' % d for d in dests_s])
        base_end = 0xc4 + 0x1c * (len(dests) + (1 if tail else 0))
    extra = 0
    if rreg:
        for i in bins:
            m = re.fullmatch(r'mov (byte|dword) ptr \[%s \+ (0x[0-9a-f]+)\], (al|eax)' % rreg,
                             '%s %s' % (i[2], i[3]))
            if m:
                x = int(m.group(2), 16)
                if x >= base_end:
                    extra = max(extra, x + (1 if m.group(1) == 'byte' else 4) - base_end)
    computed = (base_end + extra + 3) & ~3
    check('S9_%s_stride_closure' % dom, computed == stride,
          'computed 0x%x stride 0x%x (n_mounted %d tail %s extra %d)' % (
              computed, stride if stride is not None else 0, len(dests), tail, extra))
    CLOSURE.append('%s=0x%x(%d%s+0x%x)' % (dom, computed, len(dests), '+tail' if tail else '', extra))

# ------------------------------------------------------------ S10 integer family
A1 = expect_pinned(INT_A1, 'S10_intA1', 51, INT_A2)
A2 = expect_pinned(INT_A2, 'S10_intA2', 51, 0x6f780b70, nbytes=0x80)
b1, b2 = rd(INT_A1, 0x80), rd(INT_A2, 0x80)
diff = [k for k in range(0x80) if b1[k] != b2[k]]
cf = call_sites(A1, INT_A1)
check('S10_A1A2_bytediff_within_call_rel32', set(diff) <= set(cf) and diff == INTF['a1a2_bytediff'], diff)
c1 = [callee_of(A1, a) for (a, sz, m, o, hx) in A1 if m == 'call']
c2 = [callee_of(A2, a) for (a, sz, m, o, hx) in A2 if m == 'call']
check('S10_A1A2_call_targets_identical', c1 == c2 == [0x6f788bf0, 0x6f784e70, 0x6f78a090], '%s %s' % (c1, c2))
check('S10_A1A2_isomorphic', norm(A1) == norm(A2))
check('S10_A1A2_zero_pad', A1[-1][0] + A1[-1][1] == INT_A2)
expect_ins(A1, 0x6f780a75, 'mov edi, dword ptr [ebp + 8]', 'S10_A1_track_arg1')
expect_ins(A1, 0x6f780a8d, 'mov ebx, dword ptr [ebp + 0xc]', 'S10_A1_dst_arg2')
expect_ins(A1, 0x6f780aaa, 'mov dword ptr [ebx + 0x18], 0', 'S10_A1_linetype_zero')
expect_ins(A1, 0x6f780aed, 'ret 8', 'S10_A1_ret_8')
expect_ins(A2, 0x6f780b6d, 'ret 8', 'S10_A2_ret_8')
for nm, va, site in (('A1', INT_A1, 0x6f786029), ('A2', INT_A2, 0x6f78632f)):
    hs = scan_rel32(va)
    check('S10_%s_callers' % nm, [f for (f, op) in hs if op == 'e8'] == [site]
          and [f for (f, op) in hs if op == 'e9'] == [] and scan_imm32(va) == [],
          ['0x%x@%s' % (f, op) for (f, op) in hs])
check('S10_head_sig_two_copies', sig_hits(bytes.fromhex(INTF['sig_a'])) == [INT_A1, INT_A2])
check('S10_head_sig_evts_inline', sig_hits(bytes.fromhex(INTF['sig_evts'])) == [EVTS_BODY])
PAT16 = bytes.fromhex('c701000000008bc1c7410400000000c3')
run = 0
while rd(0x6f780b70 + 16 * run, 16) == PAT16 and run < 0x100:
    run += 1
check('S10_after_a2_unreferenced_copies', run == INTF['after_a2_n'] and run >= 2
      and scan_rel32(0x6f780b70) == [] and scan_rel32(0x6f780b80) == []
      and scan_imm32(0x6f780b70) == [] and scan_imm32(0x6f780b80) == [], run)
d = [[k, list(x), list(y)] for k, (x, y) in enumerate(zip(norm(A1), norm(E))) if x != y]
check('S10_evts_vs_A1_norm_diff', d == INTF['evts_vs_a1'], d[:6])
check('S10_evts_no_linetype_write', not [i for i in E if i[2] == 'mov' and '+ 0x18], ' in i[3] and 'ebx' in i[3]])

# ------------------------------------------------------------ S11 callee identity pins
for va in sorted(CALLEE):
    exp = CALLEE[va]
    ins = disasm(va)
    end = va + sum(i[1] for i in ins)
    rets = [[i[0], ('%s %s' % (i[2], i[3])).strip()] for i in ins if i[2] == 'ret']
    calls = [[i[0], i[3]] for i in ins if i[2] == 'call']
    e8 = [f for (f, op) in scan_rel32(va) if op == 'e8']
    check('S11_%x_extent' % va, [end, len(ins)] == exp[0], [hex(end), len(ins)])
    check('S11_%x_rets' % va, rets == exp[1], rets)
    check('S11_%x_calls' % va, calls == exp[2], calls)
    check('S11_%x_e8' % va, e8 == exp[3], ['0x%x' % f for f in e8])
check('S11_evts_sole_caller_of_append', [f for (f, op) in scan_rel32(0x6f789700) if op == 'e8'] == [0x6f785ffe])
check('S11_framerange_ctor_11_sites', [f for (f, op) in scan_rel32(0x6f78a090) if op == 'e8'] == [
    0x6f780356, 0x6f780456, 0x6f780556, 0x6f780656, 0x6f780756, 0x6f780856, 0x6f780956,
    0x6f780a56, 0x6f780ae2, 0x6f780b62, 0x6f786012])
raw = rd(0x6f120628, 6)
check('S11_thunk_401', raw[:2] == b'\xff\x25' and struct.unpack('<I', raw[2:6])[0] == 0x6f94e678
      and struct.unpack('<I', rd(0x6f94e678, 4))[0] == 0x80000191, raw.hex())
check('S11_alloc_tag', cstr(0x6fa5d0dc) == INTF['tag'].encode('ascii'), cstr(0x6fa5d0dc))
ib = disasm_nbytes(0x6f788bf0, 18)
check('S11_int_array_builder_head', [[i[0], ('%s %s' % (i[2], i[3])).strip()] for i in ib] == INTF['bf0_head'])
check('S11_int_array_builder_callers', [f for (f, op) in scan_rel32(0x6f788bf0) if op == 'e8'] == [0x6f780ab6, 0x6f780b36])

# ------------------------------------------------------------ summary
SUM.append('probe_render_mtx12_ev.py - RENDER-MTX12-EV zero-bridge probe (w44 R136)')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 farm [6f785e94,6f7863c0): %d fn + %d cc pads (%dB); no inner rel32 refs' % (
    len(fns), len(pads), sum(p[2] - p[1] for p in pads)))
SUM.append('S2 std shells x21 27B/10insns ret 0xc (result,track,mode)->float member; head sig hits=21')
SUM.append('S3 LITE pair 6f785ee0 63B/25insns ret 0x10 -> #2 6f780370 x2 dest e0/fc')
SUM.append('S4 EVTS 6f785fa0 128B/50insns ret 8 inlined time-key track ctor dest +c4 rec 0x%x' % EVTS_REC)
SUM.append('S5 RIBB irregular 6f786320 24B/9insns ret 8 (result,track)->int A2 6f780af0 dest 150')
SUM.append('S6 hole shell 6f786020 18B/7insns ret 8 ->int A1 6f780a70; sole caller FUN_6f776790@6f7767f9')
SUM.append('S7 callers 24 bodies e8 x1 each (fact66 sites zero drift) e9x0 imm32x0; guard cmp [rec+field+4],0; LITE pair OR-gate')
SUM.append('S8 +0x1c gates x5 binders + ctor gates x3; ATCH/BONE/HELP no track mounts')
SUM.append('S9 stride closure x8: align4(c4 + 1c*(tail+mounted) + extra) == resolve stride | %s' % ' '.join(CLOSURE))
SUM.append('S10 int family A1 6f780a70 / A2 6f780af0 identical mod 3 call rel32; EVTS inline norm-diff %d rows' % len(d))
SUM.append('S11 callee identity pins x%d + frame-range ctor 11 sites + storm 401 thunk + alloc tag' % len(CALLEE))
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
