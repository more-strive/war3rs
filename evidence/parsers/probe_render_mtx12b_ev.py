#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx12b_ev.py — RENDER-MTX12b-EV 续棒刀零桥探针（worldrender 台账 w44 第 137 轮）。

任务面＝第 136 轮（RENDER-MTX12-EV）沿留①②（e0302 域件·同窗自任接续）：
  ①数组助手第三 caller 宿主 0x6f786ca0 体级（第 135 轮沿留②）
  ②轨记录构造体下游体带（第 136 轮沿留②）：键数组分配体带（五分配体＋四项跳表＋两 setter）／
    通用数组原语（分配体 0x6f78a060·取槽体 0x6f789940 及其同体副本 0x6f789950·追加体
    0x6f789700）／逐键追加体农场九体／取槽体族九体＋getter 五体。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - 0x6f786ca0＝数组 reserve 变体（need=n+used；arg2 旗门控粒度取整；无直接 caller）。
  - 0x6f78a060＝数组分配体 (hdr, count, elemsize)：Storm!#401(count×elemsize, "Interp.cpp",
    行 0x7a, 0)→[hdr]=基、[hdr+8]=元素尺寸。
  - 键数组分配体带：五体同模（[rec+0x18] 线型 >3 走缺省；四项跳表 {0,1}→小尺寸·{2,3}→大尺寸）
    尺寸对 {8,0x10}/{8,0x10}/{0x10,0x28}/{0x10,0x28}/{0x14,0x34}。
  - 步长源闭合（E-0235 L541／E-0276 未决 6「步长源构造方未通」）：取槽体 0x6f789940 运行期
    读 [hdr+8]；该字段由分配体写入、取值由分配体按线型查表选定；且与各构造体成员所用
    「逐键追加体→取槽体」的烘焙尺寸逐成员吻合（线型≥2 环走大尺寸追加体·<2 环走小尺寸）。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx12b_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx12b-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx12-ev/（gen_probe_b.py＋head_b.txt＋probe_template_d.py）留盘不入仓。
钉值由 gen_probe_b.py 自字节派生，不手抄。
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
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx12b-ev.txt')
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
        if not ins:
            # 不可解码字节（跳表数据等）：按 1 字节数据记录前进，防死循环
            out.append(['data', a, a + 1, 0])
            a += 1
            continue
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

# ---- generated pins (gen_probe_b.py derives these from Game.dll bytes; do not hand-edit) ----
PIN = {
    0x6f784e70: '0x6f784e70: 55                   push ebp\n0x6f784e71: 8bec                 mov ebp, esp\n0x6f784e73: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f784e76: 52                   push edx\n0x6f784e77: 8d4201               lea eax, [edx + 1]\n0x6f784e7a: 894104               mov dword ptr [ecx + 4], eax\n0x6f784e7d: e89e160000           call 0x6f786520\n0x6f784e82: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f784e85: 8908                 mov dword ptr [eax], ecx\n0x6f784e87: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f784e8a: 8b09                 mov ecx, dword ptr [ecx]\n0x6f784e8c: 894804               mov dword ptr [eax + 4], ecx\n0x6f784e8f: 5d                   pop ebp\n0x6f784e90: c20800               ret 8',
    0x6f784ea0: '0x6f784ea0: 55                   push ebp\n0x6f784ea1: 8bec                 mov ebp, esp\n0x6f784ea3: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f784ea6: 52                   push edx\n0x6f784ea7: 8d4201               lea eax, [edx + 1]\n0x6f784eaa: 894104               mov dword ptr [ecx + 4], eax\n0x6f784ead: e8fe160000           call 0x6f7865b0\n0x6f784eb2: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f784eb5: 8bd0                 mov edx, eax\n0x6f784eb7: 890a                 mov dword ptr [edx], ecx\n0x6f784eb9: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f784ebc: 8b09                 mov ecx, dword ptr [ecx]\n0x6f784ebe: 894a04               mov dword ptr [edx + 4], ecx\n0x6f784ec1: 8b4d10               mov ecx, dword ptr [ebp + 0x10]\n0x6f784ec4: 8b09                 mov ecx, dword ptr [ecx]\n0x6f784ec6: 894a08               mov dword ptr [edx + 8], ecx\n0x6f784ec9: 8b4d14               mov ecx, dword ptr [ebp + 0x14]\n0x6f784ecc: 8b01                 mov eax, dword ptr [ecx]\n0x6f784ece: 89420c               mov dword ptr [edx + 0xc], eax\n0x6f784ed1: 5d                   pop ebp\n0x6f784ed2: c21000               ret 0x10',
    0x6f784ee0: '0x6f784ee0: 55                   push ebp\n0x6f784ee1: 8bec                 mov ebp, esp\n0x6f784ee3: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f784ee6: 52                   push edx\n0x6f784ee7: 8d4201               lea eax, [edx + 1]\n0x6f784eea: 894104               mov dword ptr [ecx + 4], eax\n0x6f784eed: e83e160000           call 0x6f786530\n0x6f784ef2: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f784ef5: 8908                 mov dword ptr [eax], ecx\n0x6f784ef7: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f784efa: 8b09                 mov ecx, dword ptr [ecx]\n0x6f784efc: 894804               mov dword ptr [eax + 4], ecx\n0x6f784eff: 5d                   pop ebp\n0x6f784f00: c20800               ret 8',
    0x6f784f10: '0x6f784f10: 55                   push ebp\n0x6f784f11: 8bec                 mov ebp, esp\n0x6f784f13: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f784f16: 52                   push edx\n0x6f784f17: 8d4201               lea eax, [edx + 1]\n0x6f784f1a: 894104               mov dword ptr [ecx + 4], eax\n0x6f784f1d: e89e160000           call 0x6f7865c0\n0x6f784f22: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f784f25: 8bd0                 mov edx, eax\n0x6f784f27: 8b4510               mov eax, dword ptr [ebp + 0x10]\n0x6f784f2a: 890a                 mov dword ptr [edx], ecx\n0x6f784f2c: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f784f2f: f30f7e01             movq xmm0, qword ptr [ecx]\n0x6f784f33: 660fd64204           movq qword ptr [edx + 4], xmm0\n0x6f784f38: 8b4908               mov ecx, dword ptr [ecx + 8]\n0x6f784f3b: 894a0c               mov dword ptr [edx + 0xc], ecx\n0x6f784f3e: f30f7e00             movq xmm0, qword ptr [eax]\n0x6f784f42: 660fd64210           movq qword ptr [edx + 0x10], xmm0\n0x6f784f47: 8b4008               mov eax, dword ptr [eax + 8]\n0x6f784f4a: 894218               mov dword ptr [edx + 0x18], eax\n0x6f784f4d: 8b4514               mov eax, dword ptr [ebp + 0x14]\n0x6f784f50: f30f7e00             movq xmm0, qword ptr [eax]\n0x6f784f54: 660fd6421c           movq qword ptr [edx + 0x1c], xmm0\n0x6f784f59: 8b4008               mov eax, dword ptr [eax + 8]\n0x6f784f5c: 894224               mov dword ptr [edx + 0x24], eax\n0x6f784f5f: 5d                   pop ebp\n0x6f784f60: c21000               ret 0x10',
    0x6f784f70: '0x6f784f70: 55                   push ebp\n0x6f784f71: 8bec                 mov ebp, esp\n0x6f784f73: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f784f76: 52                   push edx\n0x6f784f77: 8d4201               lea eax, [edx + 1]\n0x6f784f7a: 894104               mov dword ptr [ecx + 4], eax\n0x6f784f7d: e8be150000           call 0x6f786540\n0x6f784f82: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f784f85: 8908                 mov dword ptr [eax], ecx\n0x6f784f87: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f784f8a: f30f7e01             movq xmm0, qword ptr [ecx]\n0x6f784f8e: 660fd64004           movq qword ptr [eax + 4], xmm0\n0x6f784f93: 8b4908               mov ecx, dword ptr [ecx + 8]\n0x6f784f96: 89480c               mov dword ptr [eax + 0xc], ecx\n0x6f784f99: 5d                   pop ebp\n0x6f784f9a: c20800               ret 8',
    0x6f784fa0: '0x6f784fa0: 55                   push ebp\n0x6f784fa1: 8bec                 mov ebp, esp\n0x6f784fa3: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f784fa6: 52                   push edx\n0x6f784fa7: 8d4201               lea eax, [edx + 1]\n0x6f784faa: 894104               mov dword ptr [ecx + 4], eax\n0x6f784fad: e82e160000           call 0x6f7865e0\n0x6f784fb2: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f784fb5: 8bd0                 mov edx, eax\n0x6f784fb7: 8b4510               mov eax, dword ptr [ebp + 0x10]\n0x6f784fba: 890a                 mov dword ptr [edx], ecx\n0x6f784fbc: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f784fbf: f30f7e01             movq xmm0, qword ptr [ecx]\n0x6f784fc3: 660fd64204           movq qword ptr [edx + 4], xmm0\n0x6f784fc8: 8b4908               mov ecx, dword ptr [ecx + 8]\n0x6f784fcb: 894a0c               mov dword ptr [edx + 0xc], ecx\n0x6f784fce: f30f7e00             movq xmm0, qword ptr [eax]\n0x6f784fd2: 660fd64210           movq qword ptr [edx + 0x10], xmm0\n0x6f784fd7: 8b4008               mov eax, dword ptr [eax + 8]\n0x6f784fda: 894218               mov dword ptr [edx + 0x18], eax\n0x6f784fdd: 8b4514               mov eax, dword ptr [ebp + 0x14]\n0x6f784fe0: f30f7e00             movq xmm0, qword ptr [eax]\n0x6f784fe4: 660fd6421c           movq qword ptr [edx + 0x1c], xmm0\n0x6f784fe9: 8b4008               mov eax, dword ptr [eax + 8]\n0x6f784fec: 894224               mov dword ptr [edx + 0x24], eax\n0x6f784fef: 5d                   pop ebp\n0x6f784ff0: c21000               ret 0x10',
    0x6f785000: '0x6f785000: 55                   push ebp\n0x6f785001: 8bec                 mov ebp, esp\n0x6f785003: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f785006: 52                   push edx\n0x6f785007: 8d4201               lea eax, [edx + 1]\n0x6f78500a: 894104               mov dword ptr [ecx + 4], eax\n0x6f78500d: e83e150000           call 0x6f786550\n0x6f785012: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f785015: 8908                 mov dword ptr [eax], ecx\n0x6f785017: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f78501a: f30f7e01             movq xmm0, qword ptr [ecx]\n0x6f78501e: 660fd64004           movq qword ptr [eax + 4], xmm0\n0x6f785023: 8b4908               mov ecx, dword ptr [ecx + 8]\n0x6f785026: 89480c               mov dword ptr [eax + 0xc], ecx\n0x6f785029: 5d                   pop ebp\n0x6f78502a: c20800               ret 8',
    0x6f785030: '0x6f785030: 55                   push ebp\n0x6f785031: 8bec                 mov ebp, esp\n0x6f785033: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f785036: 52                   push edx\n0x6f785037: 8d4201               lea eax, [edx + 1]\n0x6f78503a: 894104               mov dword ptr [ecx + 4], eax\n0x6f78503d: e8be150000           call 0x6f786600\n0x6f785042: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f785045: 8bd0                 mov edx, eax\n0x6f785047: 8b4510               mov eax, dword ptr [ebp + 0x10]\n0x6f78504a: 890a                 mov dword ptr [edx], ecx\n0x6f78504c: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f78504f: f30f6f01             movdqu xmm0, xmmword ptr [ecx]\n0x6f785053: f30f7f4204           movdqu xmmword ptr [edx + 4], xmm0\n0x6f785058: f30f6f00             movdqu xmm0, xmmword ptr [eax]\n0x6f78505c: 8b4514               mov eax, dword ptr [ebp + 0x14]\n0x6f78505f: f30f7f4214           movdqu xmmword ptr [edx + 0x14], xmm0\n0x6f785064: f30f6f00             movdqu xmm0, xmmword ptr [eax]\n0x6f785068: f30f7f4224           movdqu xmmword ptr [edx + 0x24], xmm0\n0x6f78506d: 5d                   pop ebp\n0x6f78506e: c21000               ret 0x10',
    0x6f785080: '0x6f785080: 55                   push ebp\n0x6f785081: 8bec                 mov ebp, esp\n0x6f785083: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f785086: 52                   push edx\n0x6f785087: 8d4201               lea eax, [edx + 1]\n0x6f78508a: 894104               mov dword ptr [ecx + 4], eax\n0x6f78508d: e8ce140000           call 0x6f786560\n0x6f785092: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f785095: 8908                 mov dword ptr [eax], ecx\n0x6f785097: 8b4d0c               mov ecx, dword ptr [ebp + 0xc]\n0x6f78509a: f30f6f01             movdqu xmm0, xmmword ptr [ecx]\n0x6f78509e: f30f7f4004           movdqu xmmword ptr [eax + 4], xmm0\n0x6f7850a3: 5d                   pop ebp\n0x6f7850a4: c20800               ret 8',
    0x6f7864f0: '0x6f7864f0: 8b4104               mov eax, dword ptr [ecx + 4]\n0x6f7864f3: c3                   ret ',
    0x6f786500: '0x6f786500: 8b4104               mov eax, dword ptr [ecx + 4]\n0x6f786503: c3                   ret ',
    0x6f786510: '0x6f786510: 8b4104               mov eax, dword ptr [ecx + 4]\n0x6f786513: c3                   ret ',
    0x6f786520: '0x6f786520: 55                   push ebp\n0x6f786521: 8bec                 mov ebp, esp\n0x6f786523: 8b09                 mov ecx, dword ptr [ecx]\n0x6f786525: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786528: 8d04c1               lea eax, [ecx + eax*8]\n0x6f78652b: 5d                   pop ebp\n0x6f78652c: c20400               ret 4',
    0x6f786530: '0x6f786530: 55                   push ebp\n0x6f786531: 8bec                 mov ebp, esp\n0x6f786533: 8b09                 mov ecx, dword ptr [ecx]\n0x6f786535: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786538: 8d04c1               lea eax, [ecx + eax*8]\n0x6f78653b: 5d                   pop ebp\n0x6f78653c: c20400               ret 4',
    0x6f786540: '0x6f786540: 55                   push ebp\n0x6f786541: 8bec                 mov ebp, esp\n0x6f786543: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786546: c1e004               shl eax, 4\n0x6f786549: 0301                 add eax, dword ptr [ecx]\n0x6f78654b: 5d                   pop ebp\n0x6f78654c: c20400               ret 4',
    0x6f786550: '0x6f786550: 55                   push ebp\n0x6f786551: 8bec                 mov ebp, esp\n0x6f786553: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786556: c1e004               shl eax, 4\n0x6f786559: 0301                 add eax, dword ptr [ecx]\n0x6f78655b: 5d                   pop ebp\n0x6f78655c: c20400               ret 4',
    0x6f786560: '0x6f786560: 55                   push ebp\n0x6f786561: 8bec                 mov ebp, esp\n0x6f786563: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f786566: 8d1480               lea edx, [eax + eax*4]\n0x6f786569: 8b01                 mov eax, dword ptr [ecx]\n0x6f78656b: 8d0490               lea eax, [eax + edx*4]\n0x6f78656e: 5d                   pop ebp\n0x6f78656f: c20400               ret 4',
    0x6f786590: '0x6f786590: 8d4120               lea eax, [ecx + 0x20]\n0x6f786593: c3                   ret ',
    0x6f7865a0: '0x6f7865a0: 8d4158               lea eax, [ecx + 0x58]\n0x6f7865a3: c3                   ret ',
    0x6f7865b0: '0x6f7865b0: 55                   push ebp\n0x6f7865b1: 8bec                 mov ebp, esp\n0x6f7865b3: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7865b6: c1e004               shl eax, 4\n0x6f7865b9: 0301                 add eax, dword ptr [ecx]\n0x6f7865bb: 5d                   pop ebp\n0x6f7865bc: c20400               ret 4',
    0x6f7865c0: '0x6f7865c0: 55                   push ebp\n0x6f7865c1: 8bec                 mov ebp, esp\n0x6f7865c3: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7865c6: 8d1480               lea edx, [eax + eax*4]\n0x6f7865c9: 8b01                 mov eax, dword ptr [ecx]\n0x6f7865cb: 8d04d0               lea eax, [eax + edx*8]\n0x6f7865ce: 5d                   pop ebp\n0x6f7865cf: c20400               ret 4',
    0x6f7865e0: '0x6f7865e0: 55                   push ebp\n0x6f7865e1: 8bec                 mov ebp, esp\n0x6f7865e3: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7865e6: 8d1480               lea edx, [eax + eax*4]\n0x6f7865e9: 8b01                 mov eax, dword ptr [ecx]\n0x6f7865eb: 8d04d0               lea eax, [eax + edx*8]\n0x6f7865ee: 5d                   pop ebp\n0x6f7865ef: c20400               ret 4',
    0x6f786600: '0x6f786600: 55                   push ebp\n0x6f786601: 8bec                 mov ebp, esp\n0x6f786603: 6b450834             imul eax, dword ptr [ebp + 8], 0x34\n0x6f786607: 0301                 add eax, dword ptr [ecx]\n0x6f786609: 5d                   pop ebp\n0x6f78660a: c20400               ret 4',
    0x6f786890: '0x6f786890: 56                   push esi\n0x6f786891: 57                   push edi\n0x6f786892: 8bf9                 mov edi, ecx\n0x6f786894: 8b7704               mov esi, dword ptr [edi + 4]\n0x6f786897: 46                   inc esi\n0x6f786898: 3b37                 cmp esi, dword ptr [edi]\n0x6f78689a: 7627                 jbe 0x6f7868c3\n0x6f78689c: 8b4f0c               mov ecx, dword ptr [edi + 0xc]\n0x6f78689f: 85c9                 test ecx, ecx\n0x6f7868a1: 750a                 jne 0x6f7868ad\n0x6f7868a3: 56                   push esi\n0x6f7868a4: 8bcf                 mov ecx, edi\n0x6f7868a6: e815fbffff           call 0x6f7863c0\n0x6f7868ab: 8bc8                 mov ecx, eax\n0x6f7868ad: 33d2                 xor edx, edx\n0x6f7868af: 8bc6                 mov eax, esi\n0x6f7868b1: f7f1                 div ecx\n0x6f7868b3: 85d2                 test edx, edx\n0x6f7868b5: 7404                 je 0x6f7868bb\n0x6f7868b7: 2bca                 sub ecx, edx\n0x6f7868b9: 03f1                 add esi, ecx\n0x6f7868bb: 56                   push esi\n0x6f7868bc: 8bcf                 mov ecx, edi\n0x6f7868be: e8dd010000           call 0x6f786aa0\n0x6f7868c3: 8b4f04               mov ecx, dword ptr [edi + 4]\n0x6f7868c6: 8b4708               mov eax, dword ptr [edi + 8]\n0x6f7868c9: 8d0488               lea eax, [eax + ecx*4]\n0x6f7868cc: 41                   inc ecx\n0x6f7868cd: 894f04               mov dword ptr [edi + 4], ecx\n0x6f7868d0: 5f                   pop edi\n0x6f7868d1: 5e                   pop esi\n0x6f7868d2: c3                   ret ',
    0x6f786ca0: '0x6f786ca0: 55                   push ebp\n0x6f786ca1: 8bec                 mov ebp, esp\n0x6f786ca3: 56                   push esi\n0x6f786ca4: 8b7508               mov esi, dword ptr [ebp + 8]\n0x6f786ca7: 57                   push edi\n0x6f786ca8: 8bf9                 mov edi, ecx\n0x6f786caa: 037704               add esi, dword ptr [edi + 4]\n0x6f786cad: 3b37                 cmp esi, dword ptr [edi]\n0x6f786caf: 762d                 jbe 0x6f786cde\n0x6f786cb1: 837d0c00             cmp dword ptr [ebp + 0xc], 0\n0x6f786cb5: 741f                 je 0x6f786cd6\n0x6f786cb7: 8b4f0c               mov ecx, dword ptr [edi + 0xc]\n0x6f786cba: 85c9                 test ecx, ecx\n0x6f786cbc: 750a                 jne 0x6f786cc8\n0x6f786cbe: 56                   push esi\n0x6f786cbf: 8bcf                 mov ecx, edi\n0x6f786cc1: e8faf6ffff           call 0x6f7863c0\n0x6f786cc6: 8bc8                 mov ecx, eax\n0x6f786cc8: 33d2                 xor edx, edx\n0x6f786cca: 8bc6                 mov eax, esi\n0x6f786ccc: f7f1                 div ecx\n0x6f786cce: 85d2                 test edx, edx\n0x6f786cd0: 7404                 je 0x6f786cd6\n0x6f786cd2: 2bca                 sub ecx, edx\n0x6f786cd4: 03f1                 add esi, ecx\n0x6f786cd6: 56                   push esi\n0x6f786cd7: 8bcf                 mov ecx, edi\n0x6f786cd9: e8c2fdffff           call 0x6f786aa0\n0x6f786cde: 5f                   pop edi\n0x6f786cdf: 5e                   pop esi\n0x6f786ce0: 5d                   pop ebp\n0x6f786ce1: c20800               ret 8',
    0x6f788be0: '0x6f788be0: 55                   push ebp\n0x6f788be1: 8bec                 mov ebp, esp\n0x6f788be3: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f788be6: 894114               mov dword ptr [ecx + 0x14], eax\n0x6f788be9: 5d                   pop ebp\n0x6f788bea: c20400               ret 4',
    0x6f788bf0: '0x6f788bf0: 55                   push ebp\n0x6f788bf1: 8bec                 mov ebp, esp\n0x6f788bf3: 8b4118               mov eax, dword ptr [ecx + 0x18]\n0x6f788bf6: 83f803               cmp eax, 3\n0x6f788bf9: 771f                 ja 0x6f788c1a\n0x6f788bfb: ff2485208c786f       jmp dword ptr [eax*4 + 0x6f788c20]\n0x6f788c02: 6a08                 push 8\n0x6f788c04: ff7508               push dword ptr [ebp + 8]\n0x6f788c07: e854140000           call 0x6f78a060\n0x6f788c0c: 5d                   pop ebp\n0x6f788c0d: c20400               ret 4\n0x6f788c10: 6a10                 push 0x10\n0x6f788c12: ff7508               push dword ptr [ebp + 8]\n0x6f788c15: e846140000           call 0x6f78a060\n0x6f788c1a: 5d                   pop ebp\n0x6f788c1b: c20400               ret 4',
    0x6f788c30: '0x6f788c30: 55                   push ebp\n0x6f788c31: 8bec                 mov ebp, esp\n0x6f788c33: 8b4118               mov eax, dword ptr [ecx + 0x18]\n0x6f788c36: 83f803               cmp eax, 3\n0x6f788c39: 771f                 ja 0x6f788c5a\n0x6f788c3b: ff2485608c786f       jmp dword ptr [eax*4 + 0x6f788c60]\n0x6f788c42: 6a08                 push 8\n0x6f788c44: ff7508               push dword ptr [ebp + 8]\n0x6f788c47: e814140000           call 0x6f78a060\n0x6f788c4c: 5d                   pop ebp\n0x6f788c4d: c20400               ret 4\n0x6f788c50: 6a10                 push 0x10\n0x6f788c52: ff7508               push dword ptr [ebp + 8]\n0x6f788c55: e806140000           call 0x6f78a060\n0x6f788c5a: 5d                   pop ebp\n0x6f788c5b: c20400               ret 4',
    0x6f788c70: '0x6f788c70: 55                   push ebp\n0x6f788c71: 8bec                 mov ebp, esp\n0x6f788c73: 8b4118               mov eax, dword ptr [ecx + 0x18]\n0x6f788c76: 83f803               cmp eax, 3\n0x6f788c79: 771f                 ja 0x6f788c9a\n0x6f788c7b: ff2485a08c786f       jmp dword ptr [eax*4 + 0x6f788ca0]\n0x6f788c82: 6a10                 push 0x10\n0x6f788c84: ff7508               push dword ptr [ebp + 8]\n0x6f788c87: e8d4130000           call 0x6f78a060\n0x6f788c8c: 5d                   pop ebp\n0x6f788c8d: c20400               ret 4\n0x6f788c90: 6a28                 push 0x28\n0x6f788c92: ff7508               push dword ptr [ebp + 8]\n0x6f788c95: e8c6130000           call 0x6f78a060\n0x6f788c9a: 5d                   pop ebp\n0x6f788c9b: c20400               ret 4',
    0x6f788cb0: '0x6f788cb0: 55                   push ebp\n0x6f788cb1: 8bec                 mov ebp, esp\n0x6f788cb3: 8b4118               mov eax, dword ptr [ecx + 0x18]\n0x6f788cb6: 83f803               cmp eax, 3\n0x6f788cb9: 771f                 ja 0x6f788cda\n0x6f788cbb: ff2485e08c786f       jmp dword ptr [eax*4 + 0x6f788ce0]\n0x6f788cc2: 6a10                 push 0x10\n0x6f788cc4: ff7508               push dword ptr [ebp + 8]\n0x6f788cc7: e894130000           call 0x6f78a060\n0x6f788ccc: 5d                   pop ebp\n0x6f788ccd: c20400               ret 4\n0x6f788cd0: 6a28                 push 0x28\n0x6f788cd2: ff7508               push dword ptr [ebp + 8]\n0x6f788cd5: e886130000           call 0x6f78a060\n0x6f788cda: 5d                   pop ebp\n0x6f788cdb: c20400               ret 4',
    0x6f788cf0: '0x6f788cf0: 55                   push ebp\n0x6f788cf1: 8bec                 mov ebp, esp\n0x6f788cf3: 8b4118               mov eax, dword ptr [ecx + 0x18]\n0x6f788cf6: 83f803               cmp eax, 3\n0x6f788cf9: 771f                 ja 0x6f788d1a\n0x6f788cfb: ff2485208d786f       jmp dword ptr [eax*4 + 0x6f788d20]\n0x6f788d02: 6a14                 push 0x14\n0x6f788d04: ff7508               push dword ptr [ebp + 8]\n0x6f788d07: e854130000           call 0x6f78a060\n0x6f788d0c: 5d                   pop ebp\n0x6f788d0d: c20400               ret 4\n0x6f788d10: 6a34                 push 0x34\n0x6f788d12: ff7508               push dword ptr [ebp + 8]\n0x6f788d15: e846130000           call 0x6f78a060\n0x6f788d1a: 5d                   pop ebp\n0x6f788d1b: c20400               ret 4',
    0x6f788d30: '0x6f788d30: 55                   push ebp\n0x6f788d31: 8bec                 mov ebp, esp\n0x6f788d33: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f788d36: 894118               mov dword ptr [ecx + 0x18], eax\n0x6f788d39: 5d                   pop ebp\n0x6f788d3a: c20400               ret 4',
    0x6f789700: '0x6f789700: 55                   push ebp\n0x6f789701: 8bec                 mov ebp, esp\n0x6f789703: 8b5104               mov edx, dword ptr [ecx + 4]\n0x6f789706: 52                   push edx\n0x6f789707: 8d4201               lea eax, [edx + 1]\n0x6f78970a: 894104               mov dword ptr [ecx + 4], eax\n0x6f78970d: e82e020000           call 0x6f789940\n0x6f789712: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f789715: 8908                 mov dword ptr [eax], ecx\n0x6f789717: 5d                   pop ebp\n0x6f789718: c20400               ret 4',
    0x6f789940: '0x6f789940: 55                   push ebp\n0x6f789941: 8bec                 mov ebp, esp\n0x6f789943: 8b4108               mov eax, dword ptr [ecx + 8]\n0x6f789946: 0faf4508             imul eax, dword ptr [ebp + 8]\n0x6f78994a: 0301                 add eax, dword ptr [ecx]\n0x6f78994c: 5d                   pop ebp\n0x6f78994d: c20400               ret 4',
    0x6f789950: '0x6f789950: 55                   push ebp\n0x6f789951: 8bec                 mov ebp, esp\n0x6f789953: 8b4108               mov eax, dword ptr [ecx + 8]\n0x6f789956: 0faf4508             imul eax, dword ptr [ebp + 8]\n0x6f78995a: 0301                 add eax, dword ptr [ecx]\n0x6f78995c: 5d                   pop ebp\n0x6f78995d: c20400               ret 4',
    0x6f78a060: '0x6f78a060: 55                   push ebp\n0x6f78a061: 8bec                 mov ebp, esp\n0x6f78a063: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f78a066: 56                   push esi\n0x6f78a067: 8b750c               mov esi, dword ptr [ebp + 0xc]\n0x6f78a06a: 57                   push edi\n0x6f78a06b: 6a00                 push 0\n0x6f78a06d: 0fafc6               imul eax, esi\n0x6f78a070: 8bf9                 mov edi, ecx\n0x6f78a072: 6a7a                 push 0x7a\n0x6f78a074: 68dcd0a56f           push 0x6fa5d0dc\n0x6f78a079: 50                   push eax\n0x6f78a07a: e8a96599ff           call 0x6f120628\n0x6f78a07f: 897708               mov dword ptr [edi + 8], esi\n0x6f78a082: 8907                 mov dword ptr [edi], eax\n0x6f78a084: 5f                   pop edi\n0x6f78a085: 5e                   pop esi\n0x6f78a086: 5d                   pop ebp\n0x6f78a087: c20800               ret 8',
}
LAYOUT_APP = [
    ['fn', 0x6f784e70, 0x6f784e93, 14],
    ['pad', 0x6f784e93, 0x6f784ea0, 0],
    ['fn', 0x6f784ea0, 0x6f784ed5, 21],
    ['pad', 0x6f784ed5, 0x6f784ee0, 0],
    ['fn', 0x6f784ee0, 0x6f784f03, 14],
    ['pad', 0x6f784f03, 0x6f784f10, 0],
    ['fn', 0x6f784f10, 0x6f784f63, 27],
    ['pad', 0x6f784f63, 0x6f784f70, 0],
    ['fn', 0x6f784f70, 0x6f784f9d, 16],
    ['pad', 0x6f784f9d, 0x6f784fa0, 0],
    ['fn', 0x6f784fa0, 0x6f784ff3, 27],
    ['pad', 0x6f784ff3, 0x6f785000, 0],
    ['fn', 0x6f785000, 0x6f78502d, 16],
    ['pad', 0x6f78502d, 0x6f785030, 0],
    ['fn', 0x6f785030, 0x6f785071, 21],
    ['pad', 0x6f785071, 0x6f785080, 0],
    ['fn', 0x6f785080, 0x6f7850a7, 14],
    ['pad', 0x6f7850a7, 0x6f7850b0, 0],
]
LAYOUT_FETCH = [
    ['fn', 0x6f7864f0, 0x6f7864f4, 2],
    ['pad', 0x6f7864f4, 0x6f786500, 0],
    ['fn', 0x6f786500, 0x6f786504, 2],
    ['pad', 0x6f786504, 0x6f786510, 0],
    ['fn', 0x6f786510, 0x6f786514, 2],
    ['pad', 0x6f786514, 0x6f786520, 0],
    ['fn', 0x6f786520, 0x6f78652f, 7],
    ['pad', 0x6f78652f, 0x6f786530, 0],
    ['fn', 0x6f786530, 0x6f78653f, 7],
    ['pad', 0x6f78653f, 0x6f786540, 0],
    ['fn', 0x6f786540, 0x6f78654f, 7],
    ['pad', 0x6f78654f, 0x6f786550, 0],
    ['fn', 0x6f786550, 0x6f78655f, 7],
    ['pad', 0x6f78655f, 0x6f786560, 0],
    ['fn', 0x6f786560, 0x6f786572, 8],
    ['pad', 0x6f786572, 0x6f786580, 0],
    ['fn', 0x6f786580, 0x6f786587, 3],
    ['pad', 0x6f786587, 0x6f786590, 0],
    ['fn', 0x6f786590, 0x6f786594, 2],
    ['pad', 0x6f786594, 0x6f7865a0, 0],
    ['fn', 0x6f7865a0, 0x6f7865a4, 2],
    ['pad', 0x6f7865a4, 0x6f7865b0, 0],
    ['fn', 0x6f7865b0, 0x6f7865bf, 7],
    ['pad', 0x6f7865bf, 0x6f7865c0, 0],
    ['fn', 0x6f7865c0, 0x6f7865d2, 8],
    ['pad', 0x6f7865d2, 0x6f7865e0, 0],
    ['fn', 0x6f7865e0, 0x6f7865f2, 8],
    ['pad', 0x6f7865f2, 0x6f786600, 0],
    ['fn', 0x6f786600, 0x6f78660d, 6],
    ['pad', 0x6f78660d, 0x6f786610, 0],
]
E8 = {
    '6f784e70': [1870138062, 1870138190],
    '6f784ea0': [1870136101, 1870136357, 1870136869, 1870137125],
    '6f784ee0': [1870136130, 1870136386, 1870136898, 1870137154],
    '6f784f10': [1870136613],
    '6f784f70': [1870136642],
    '6f784fa0': [1870137637, 1870137893],
    '6f785000': [1870137666, 1870137922],
    '6f785030': [1870137381],
    '6f785080': [1870137410],
    '6f7864f0': [],
    '6f786500': [],
    '6f786510': [],
    '6f786520': [1870155389],
    '6f786530': [1870155501],
    '6f786540': [1870155645],
    '6f786550': [1870155789],
    '6f786560': [1870155917],
    '6f786590': [],
    '6f7865a0': [],
    '6f7865b0': [1870155437],
    '6f7865c0': [1870155549],
    '6f7865e0': [1870155693],
    '6f786600': [1870155837],
    '6f786ca0': [],
    '6f788bf0': [1870138038, 1870138166],
    '6f788c30': [1870136062, 1870136318, 1870136830, 1870137086],
    '6f788c70': [1870136574],
    '6f788cb0': [1870137598, 1870137854],
    '6f788cf0': [1870137342],
    '6f789700': [1870159870],
    '6f789940': [1870112557, 1870112569, 1870112829, 1870112841, 1870113416, 1870113448, 1870122861, 1870122873, 1870123133, 1870123145, 1870123405, 1870123417, 1870123832, 1870124264, 1870124296, 1870124344, 1870173965, 1870174299, 1870174334, 1870174428, 1870174457, 1870174590, 1870176133],
    '6f789950': [1870175438, 1870175614],
    '6f78a060': [1870159850, 1870171143, 1870171157, 1870171207, 1870171221, 1870171271, 1870171285, 1870171335, 1870171349, 1870171399, 1870171413],
}          # {va: [call sites]} rel32 census pins
IMM = {
    '6f7864f0': [],
    '6f786500': [],
    '6f786510': [],
    '6f786590': [1873137648],
    '6f7865a0': [1873137584, 1873137592, 1873137600, 1873137608, 1873137616, 1873137624, 1873137632, 1873137640],
}        # {va: [imm32 refs]} pins
DIFF = {
    'ca0_vs_890': [[0, ['push', 'esi', 1], ['push', 'ebp', 1]], [1, ['push', 'edi', 1], ['mov', 'ebp, esp', 2]], [2, ['mov', 'edi, ecx', 2], ['push', 'esi', 1]], [3, ['mov', 'esi, dword ptr [edi + 4]', 3], ['mov', 'esi, dword ptr [ebp + 8]', 3]], [4, ['inc', 'esi', 1], ['push', 'edi', 1]], [5, ['cmp', 'esi, dword ptr [edi]', 2], ['mov', 'edi, ecx', 2]], [6, ['jbe', 'T', 2], ['add', 'esi, dword ptr [edi + 4]', 3]], [7, ['mov', 'ecx, dword ptr [edi + 0xc]', 3], ['cmp', 'esi, dword ptr [edi]', 2]], [8, ['test', 'ecx, ecx', 2], ['jbe', 'T', 2]], [9, ['jne', 'T', 2], ['cmp', 'dword ptr [ebp + 0xc], 0', 4]], [10, ['push', 'esi', 1], ['je', 'T', 2]], [11, ['mov', 'ecx, edi', 2], ['mov', 'ecx, dword ptr [edi + 0xc]', 3]], [12, ['call', 'T', 5], ['test', 'ecx, ecx', 2]], [13, ['mov', 'ecx, eax', 2], ['jne', 'T', 2]], [14, ['xor', 'edx, edx', 2], ['push', 'esi', 1]], [15, ['mov', 'eax, esi', 2], ['mov', 'ecx, edi', 2]], [16, ['div', 'ecx', 2], ['call', 'T', 5]], [17, ['test', 'edx, edx', 2], ['mov', 'ecx, eax', 2]], [18, ['je', 'T', 2], ['xor', 'edx, edx', 2]], [19, ['sub', 'ecx, edx', 2], ['mov', 'eax, esi', 2]], [20, ['add', 'esi, ecx', 2], ['div', 'ecx', 2]], [21, ['push', 'esi', 1], ['test', 'edx, edx', 2]], [22, ['mov', 'ecx, edi', 2], ['je', 'T', 2]], [23, ['call', 'T', 5], ['sub', 'ecx, edx', 2]], [24, ['mov', 'ecx, dword ptr [edi + 4]', 3], ['add', 'esi, ecx', 2]], [25, ['mov', 'eax, dword ptr [edi + 8]', 3], ['push', 'esi', 1]], [26, ['lea', 'eax, [eax + ecx*4]', 3], ['mov', 'ecx, edi', 2]], [27, ['inc', 'ecx', 1], ['call', 'T', 5]], [28, ['mov', 'dword ptr [edi + 4], ecx', 3], ['pop', 'edi', 1]], [29, ['pop', 'edi', 1], ['pop', 'esi', 1]], [30, ['pop', 'esi', 1], ['pop', 'ebp', 1]], [31, ['ret', '', 1], ['ret', '8', 3]]],
}      # {'ca0_vs_890': [[idx, a, b], ...]}

# ---------------------------------------------------------- on-record constants
# R135 事实 71：浮点族八成员与源键步；事实 70：数组助手三体。
FAM = [(0x6f780270, 8), (0x6f780370, 8), (0x6f780470, 0x10), (0x6f780570, 8),
       (0x6f780670, 8), (0x6f780770, 0x14), (0x6f780870, 0x10), (0x6f780970, 0x10)]
INTS = [0x6f780a70, 0x6f780af0]                       # R136 事实 76：整数族 #1/#2
EVTS_BODY = 0x6f785fa0                                # R136 事实 73：EVTS 内联实例
BUILD = [0x6f788bf0, 0x6f788c30, 0x6f788c70, 0x6f788cb0, 0x6f788cf0]
APP = [0x6f784e70, 0x6f784ea0, 0x6f784ee0, 0x6f784f10, 0x6f784f70, 0x6f784fa0,
       0x6f785000, 0x6f785030, 0x6f785080]
# 取槽体→元素尺寸（录自字节形；探针内由字节分类器重算核对）
FETCH = {0x6f786520: 8, 0x6f786530: 8, 0x6f786540: 0x10, 0x6f786550: 0x10, 0x6f786560: 0x14,
         0x6f7865b0: 0x10, 0x6f7865c0: 0x28, 0x6f7865e0: 0x28, 0x6f786600: 0x34}
GETTERS = [0x6f7864f0, 0x6f786500, 0x6f786510, 0x6f786590, 0x6f7865a0]
GENERIC_SLOT = [0x6f789940, 0x6f789950]
ALLOC, APPEND_U32, RESERVE2 = 0x6f78a060, 0x6f789700, 0x6f786ca0
SET_GSEQ, SET_LTYPE = 0x6f788be0, 0x6f788d30
CTORS = [va for (va, s) in FAM] + INTS

# ------------------------------------------------------------ S0 sha gates
check('S0_dll_sha256', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha256', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))


def e8_of(va):
    return [f for (f, op) in scan_rel32(va) if op == 'e8']


def no_refs(name, va):
    check(name, scan_rel32(va) == [] and scan_imm32(va) == [],
          '%s %s' % (['0x%x@%s' % (f, op) for (f, op) in scan_rel32(va)], ['0x%x' % a for a in scan_imm32(va)]))


# ------------------------------------------------------------ S1 reserve variant 0x6f786ca0
ins = expect_pinned(RESERVE2, 'S1_reserve2', 32, 0x6f786ce4)
expect_ins(ins, 0x6f786ca4, 'mov esi, dword ptr [ebp + 8]', 'S1_arg_n')
expect_ins(ins, 0x6f786caa, 'add esi, dword ptr [edi + 4]', 'S1_need_used_plus_n')
expect_ins(ins, 0x6f786cad, 'cmp esi, dword ptr [edi]', 'S1_cmp_cap')
expect_ins(ins, 0x6f786caf, 'jbe 0x6f786cde', 'S1_jbe_no_growth')
expect_ins(ins, 0x6f786cb1, 'cmp dword ptr [ebp + 0xc], 0', 'S1_flag_arg2')
expect_ins(ins, 0x6f786cb5, 'je 0x6f786cd6', 'S1_je_skip_gran')
expect_ins(ins, 0x6f786cb7, 'mov ecx, dword ptr [edi + 0xc]', 'S1_gran_read')
expect_call(ins, 0x6f786cc1, 0x6f7863c0, 'S1_call_default_gran')
expect_ins(ins, 0x6f786ccc, 'div ecx', 'S1_div_gran')
expect_call(ins, 0x6f786cd9, 0x6f786aa0, 'S1_call_reserve')
expect_ins(ins, 0x6f786ce1, 'ret 8', 'S1_ret_8')
check('S1_two_calls_only', [i[0] for i in ins if i[2] == 'call'] == [0x6f786cc1, 0x6f786cd9])
expect_pad('S1_pad_before', 0x6f786c92, RESERVE2)
expect_pad('S1_pad_after', 0x6f786ce4, 0x6f786cf0)
no_refs('S1_no_direct_refs', RESERVE2)
a890 = disasm(0x6f786890)
d = [[k, list(x), list(y)] for k, (x, y) in enumerate(zip(norm(a890), norm(ins))) if x != y]
check('S1_diff_vs_append_slot_890', len(a890) == 32 and d == DIFF['ca0_vs_890'], d[:8])

# ------------------------------------------------------------ S2 generic array primitives
ins = expect_pinned(ALLOC, 'S2_alloc', 19, 0x6f78a08a)
expect_ins(ins, 0x6f78a063, 'mov eax, dword ptr [ebp + 8]', 'S2_count_arg1')
expect_ins(ins, 0x6f78a067, 'mov esi, dword ptr [ebp + 0xc]', 'S2_elemsize_arg2')
expect_ins(ins, 0x6f78a06d, 'imul eax, esi', 'S2_bytes_count_x_size')
expect_ins(ins, 0x6f78a072, 'push 0x7a', 'S2_line_0x7a')
expect_ins(ins, 0x6f78a074, 'push 0x6fa5d0dc', 'S2_push_tag')
expect_call(ins, 0x6f78a07a, 0x6f120628, 'S2_call_storm_401')
expect_ins(ins, 0x6f78a07f, 'mov dword ptr [edi + 8], esi', 'S2_write_stride_8')
expect_ins(ins, 0x6f78a082, 'mov dword ptr [edi], eax', 'S2_write_base_0')
expect_ins(ins, 0x6f78a087, 'ret 8', 'S2_ret_8')
raw = rd(0x6f120628, 6)
check('S2_thunk_401', raw[:2] == b'\xff\x25' and struct.unpack('<I', raw[2:6])[0] == 0x6f94e678
      and struct.unpack('<I', rd(0x6f94e678, 4))[0] == 0x80000191, raw.hex())
check('S2_tag_Interp_cpp', cstr(0x6fa5d0dc) == b'Interp.cpp', cstr(0x6fa5d0dc))
check('S2_alloc_callers', e8_of(ALLOC) == E8['%x' % ALLOC] and len(E8['%x' % ALLOC]) == 11, e8_of(ALLOC))
g0 = expect_pinned(GENERIC_SLOT[0], 'S2_slot_940', 7, 0x6f789950)
g1 = expect_pinned(GENERIC_SLOT[1], 'S2_slot_950', 7, 0x6f789960)
check('S2_slot_twins_identical', rd(GENERIC_SLOT[0], 16) == rd(GENERIC_SLOT[1], 16))
expect_ins(g0, 0x6f789943, 'mov eax, dword ptr [ecx + 8]', 'S2_slot_stride_hdr_8')
expect_ins(g0, 0x6f789946, 'imul eax, dword ptr [ebp + 8]', 'S2_slot_times_index')
expect_ins(g0, 0x6f78994a, 'add eax, dword ptr [ecx]', 'S2_slot_plus_base_hdr_0')
expect_ins(g0, 0x6f78994d, 'ret 4', 'S2_slot_ret_4')
check('S2_slot_940_callers', e8_of(GENERIC_SLOT[0]) == E8['%x' % GENERIC_SLOT[0]]
      and len(E8['%x' % GENERIC_SLOT[0]]) == 23, len(e8_of(GENERIC_SLOT[0])))
check('S2_slot_950_callers', e8_of(GENERIC_SLOT[1]) == E8['%x' % GENERIC_SLOT[1]]
      and len(E8['%x' % GENERIC_SLOT[1]]) == 2, e8_of(GENERIC_SLOT[1]))
ins = expect_pinned(APPEND_U32, 'S2_append_u32', 11, 0x6f78971b)
expect_ins(ins, 0x6f789703, 'mov edx, dword ptr [ecx + 4]', 'S2_append_count')
expect_ins(ins, 0x6f78970a, 'mov dword ptr [ecx + 4], eax', 'S2_append_count_inc')
expect_call(ins, 0x6f78970d, GENERIC_SLOT[0], 'S2_append_call_slot')
expect_ins(ins, 0x6f789715, 'mov dword ptr [eax], ecx', 'S2_append_store')
check('S2_append_callers', e8_of(APPEND_U32) == [0x6f785ffe], e8_of(APPEND_U32))

# ------------------------------------------------------------ S3 key-array builder band
expect_pad('S3_pad_before_band', 0x6f788bda, SET_GSEQ)
sg = expect_pinned(SET_GSEQ, 'S3_set_gseq', 6, 0x6f788bed)
expect_ins(sg, 0x6f788be6, 'mov dword ptr [ecx + 0x14], eax', 'S3_set_gseq_write')
expect_pad('S3_pad_after_set_gseq', 0x6f788bed, BUILD[0])
no_refs('S3_set_gseq_no_direct_refs', SET_GSEQ)
expect_pad('S3_pad_after_band', 0x6f788d3d, 0x6f788d40)
sl = expect_pinned(SET_LTYPE, 'S3_set_ltype', 6, 0x6f788d3d)
expect_ins(sl, 0x6f788d36, 'mov dword ptr [ecx + 0x18], eax', 'S3_set_ltype_write')
no_refs('S3_set_ltype_no_direct_refs', SET_LTYPE)
check('S3_builders_0x40_apart', [BUILD[i + 1] - BUILD[i] for i in range(4)] == [0x40] * 4
      and BUILD[0] == SET_GSEQ + 13 + 3 and BUILD[-1] + 0x40 == SET_LTYPE)
PAIR = {}
tmpl = None
for e in BUILD:
    code = expect_pinned(e, 'S3_builder_%x' % e, 16, e + 0x2e, nbytes=0x2e)
    expect_ins(code, e + 3, 'mov eax, dword ptr [ecx + 0x18]', 'S3_%x_ltype_arg' % e)
    expect_ins(code, e + 6, 'cmp eax, 3', 'S3_%x_cmp_3' % e)
    expect_ins(code, e + 9, 'ja 0x%x' % (e + 0x2a), 'S3_%x_ja_default' % e)
    expect_ins(code, e + 0xb, 'jmp dword ptr [eax*4 + 0x%x]' % (e + 0x30), 'S3_%x_jmp_table' % e)
    expect_ins(code, e + 0x14, 'push dword ptr [ebp + 8]', 'S3_%x_push_count_small' % e)
    expect_call(code, e + 0x17, ALLOC, 'S3_%x_call_alloc_small' % e)
    expect_ins(code, e + 0x1d, 'ret 4', 'S3_%x_ret_small' % e)
    expect_ins(code, e + 0x22, 'push dword ptr [ebp + 8]', 'S3_%x_push_count_large' % e)
    expect_call(code, e + 0x25, ALLOC, 'S3_%x_call_alloc_large' % e)
    expect_ins(code, e + 0x2b, 'ret 4', 'S3_%x_ret_default' % e)
    small = at(code, e + 0x12)
    large = at(code, e + 0x20)
    check('S3_%x_push_sizes' % e, small is not None and small[2] == 'push' and large is not None
          and large[2] == 'push',
          '%s %s' % (small[3] if small else None, large[3] if large else None))
    PAIR[e] = (int(small[3], 16), int(large[3], 16))
    check('S3_%x_fill_8bff' % e, rd(e + 0x2e, 2) == b'\x8b\xff', rd(e + 0x2e, 2).hex())
    tbl = list(struct.unpack('<4I', rd(e + 0x30, 16)))
    check('S3_%x_table' % e, tbl == [e + 0x12, e + 0x12, e + 0x20, e + 0x20], ['0x%x' % t for t in tbl])
    t = [(m, 'IMM' if a in (e + 0x12, e + 0x20) else ('T' if (m == 'call' or m[0] == 'j') else o), sz)
         for (a, sz, m, o, hx) in code]
    if tmpl is None:
        tmpl = t
    check('S3_%x_template' % e, t == tmpl)
    check('S3_%x_callers' % e, e8_of(e) == E8['%x' % e], e8_of(e))
check('S3_size_pairs', sorted(PAIR.values()) == sorted([(8, 0x10), (8, 0x10), (0x10, 0x28), (0x10, 0x28), (0x14, 0x34)]),
      sorted(PAIR.values()))

# ------------------------------------------------------------ S4 appender farm
recs = sweep(0x6f784e70, 0x6f7850b0)
check('S4_layout', recs == LAYOUT_APP, 'first diff %s' % next(
    (i for i in range(max(len(recs), len(LAYOUT_APP))) if recs[i:i + 1] != LAYOUT_APP[i:i + 1]), None))
fns = [r for r in recs if r[0] == 'fn']
FN = {r[1]: r for r in fns}
expect_pad('S4_pad_before_farm', 0x6f784e6b, 0x6f784e70)
check('S4_nine_bodies', [r[1] for r in fns] == APP, ['0x%x' % r[1] for r in fns])
for p in [r for r in recs if r[0] == 'pad']:
    expect_pad('S4_pad_cc_%x' % p[1], p[1], p[2])
FETCHER = {}
FETCHSITE = {}
COV = {}
for va in APP:
    ins = expect_pinned(va, 'S4_app_%x' % va, FN[va][3], FN[va][2])
    calls = [(i[0], i[3]) for i in ins if i[2] == 'call']
    check('S4_%x_sole_call_fetcher' % va, len(calls) == 1 and int(calls[0][1], 16) in FETCH, calls)
    FETCHER[va] = int(calls[0][1], 16)
    FETCHSITE[va] = calls[0][0]
    hdr = ['%s %s' % (i[2], i[3]) for i in ins[:6]]
    check('S4_%x_header' % va, hdr == ['push ebp', 'mov ebp, esp', 'mov edx, dword ptr [ecx + 4]', 'push edx',
                                      'lea eax, [edx + 1]', 'mov dword ptr [ecx + 4], eax'], hdr)
    k = [i for i, x in enumerate(ins) if x[2] == 'call'][0]
    cover = []
    for (a, sz, m, o, hx) in ins[k + 1:]:
        mm = re.match(r'((?:dword|qword|xmmword)) ptr \[(eax|edx)(?: \+ (0x[0-9a-f]+|\d+))?\]', o)
        if m in ('mov', 'movq', 'movdqu') and mm:
            width = {'dword': 4, 'qword': 8, 'xmmword': 16}[mm.group(1)]
            cover.append((int(mm.group(3), 16) if mm.group(3) else 0, width))
    cov = sorted(cover)
    spans = []
    for (x, w) in cov:
        spans.append((x, x + w))
    merged = []
    for (x, y) in spans:
        if merged and x <= merged[-1][1]:
            merged[-1] = (merged[-1][0], max(merged[-1][1], y))
        else:
            merged.append((x, y))
    check('S4_%x_write_coverage_equals_elemsize' % va, merged == [(0, FETCH[FETCHER[va]])]
          and sum(w for (x, w) in cov) == FETCH[FETCHER[va]], '%s elemsize 0x%x' % (merged, FETCH[FETCHER[va]]))
    COV[va] = (FETCHER[va], FETCH[FETCHER[va]], len(ins))
    check('S4_%x_callers' % va, e8_of(va) == E8['%x' % va], e8_of(va))
check('S4_twins_e70_ee0', norm(disasm(0x6f784e70)) == norm(disasm(0x6f784ee0)))
check('S4_twins_f10_fa0', norm(disasm(0x6f784f10)) == norm(disasm(0x6f784fa0)))
check('S4_twins_f70_500', norm(disasm(0x6f784f70)) == norm(disasm(0x6f785000)))

# ------------------------------------------------------------ S5 slot fetchers + getters
recs = sweep(0x6f7864f0, 0x6f786610)
check('S5_layout', recs == LAYOUT_FETCH, 'first diff %s' % next(
    (i for i in range(max(len(recs), len(LAYOUT_FETCH))) if recs[i:i + 1] != LAYOUT_FETCH[i:i + 1]), None))
fns = {r[1]: r for r in recs if r[0] == 'fn'}
for p in [r for r in recs if r[0] == 'pad']:
    expect_pad('S5_pad_cc_%x' % p[1], p[1], p[2])


def fetch_size(ins):
    size = 1
    for (a, sz, m, o, hx) in ins:
        mm = re.search(r'\[ecx \+ eax\*(\d+)\]', o)
        if mm:
            size *= int(mm.group(1))
        mm = re.search(r'\[eax \+ eax\*(\d+)\]', o)
        if mm:
            size *= int(mm.group(1)) + 1          # 基与下标同寄存器＝(k+1) 倍
        mm = re.search(r'\[eax \+ edx\*(\d+)\]', o)
        if mm:
            size *= int(mm.group(1))
        mm = re.fullmatch(r'eax, (\d)', o)
        if m == 'shl' and mm:
            size *= 1 << int(mm.group(1))
        mm = re.fullmatch(r'eax, dword ptr \[ebp \+ 8\], (0x[0-9a-f]+)', o)
        if m == 'imul' and mm:
            size *= int(mm.group(1), 16)
    return size


for va in sorted(FETCH):
    r = fns.get(va)
    check('S5_%x_in_band' % va, r is not None and r[2] - va <= 18, r)
    ins = expect_pinned(va, 'S5_fetch_%x' % va, r[3], r[2])
    check('S5_%x_index_arg' % va, any('dword ptr [ebp + 8]' in i[3] for i in ins), [i[3] for i in ins])
    ret = [i for i in ins if i[2] == 'ret']
    check('S5_%x_ret_4' % va, len(ret) == 1 and ret[0][3] == '4', [i[3] for i in ret])
    check('S5_%x_elemsize' % va, fetch_size(ins) == FETCH[va], fetch_size(ins))
    users = [a for a in APP if FETCHER[a] == va]
    check('S5_%x_callers_are_appenders' % va, e8_of(va) == E8['%x' % va]
           and sorted(e8_of(va)) == sorted(FETCHSITE[u] for u in users) and len(users) >= 1,
           (['0x%x' % x for x in e8_of(va)], ['0x%x' % FETCHSITE[u] for u in users]))
for va in GETTERS:
    r = fns.get(va)
    ins = expect_pinned(va, 'S5_getter_%x' % va, r[3], r[2])
    check('S5_%x_no_direct_calls' % va, e8_of(va) == [] and scan_rel32(va) == [] and scan_imm32(va) == IMM['%x' % va],
          (scan_rel32(va), ['0x%x' % a for a in scan_imm32(va)]))
check('S5_count_getters_identical', rd(0x6f7864f0, 4) == rd(0x6f786500, 4) == rd(0x6f786510, 4))
g4e0 = disasm(0x6f7864e0)
expect_bytes(g4e0, 0x6f7864e0, '8b4104', 'S5_neighbor_count_getter_4e0')
expect_pad('S5_pad_after_4e0', 0x6f7864e4, 0x6f7864f0)
check('S5_580_in_band_r135', fns.get(0x6f786580) is not None and fns[0x6f786580][2] == 0x6f786587
      and fns[0x6f786580][3] == 3)

# ------------------------------------------------------------ S6 stride-source closure join
MAP = []
for va in CTORS:
    ins = disasm(va)
    calls = [(i[0], int(i[3], 16)) for i in ins if i[2] == 'call' and i[3].startswith('0x')]
    b = calls[0][1]
    check('S6_%x_first_call_is_builder' % va, b in BUILD, '0x%x' % b)
    apps = [t for (s, t) in calls if t in APP]
    if va in INTS:
        check('S6_%x_small_appender_only' % va, apps == [0x6f784e70] and FETCH[FETCHER[0x6f784e70]] == PAIR[b][0],
              (['0x%x' % x for x in apps], PAIR[b]))
    else:
        check('S6_%x_large_then_small' % va, len(apps) == 2 and [FETCH[FETCHER[x]] for x in apps] == [PAIR[b][1], PAIR[b][0]],
              (['0x%x' % x for x in apps], ['0x%x' % FETCH[FETCHER[x]] for x in apps], PAIR[b]))
    MAP.append('0x%x->b0x%x[%x,%x]' % (va, b, PAIR[b][0], PAIR[b][1]))
E = disasm(EVTS_BODY)
expect_ins(E, 0x6f785fdd, 'push 4', 'S6_evts_elemsize_4')
expect_call(E, 0x6f785fea, ALLOC, 'S6_evts_call_alloc')
expect_call(E, 0x6f785ffe, APPEND_U32, 'S6_evts_call_append')
sites = sorted(s for e in BUILD for s in e8_of(e))
allsites = sorted(set(c[0] for va in CTORS for c in [(i[0], 0) for i in disasm(va) if i[2] == 'call' and i[3].startswith('0x')]))
check('S6_builder_sites_in_ctors', all(s in allsites for s in sites), sites)
check('S6_alloc_callers_resolved', sorted(e8_of(ALLOC)) == sorted([0x6f785fea] + [e + 0x17 for e in BUILD] + [e + 0x25 for e in BUILD]),
      ['0x%x' % x for x in e8_of(ALLOC)])

# ------------------------------------------------------------ summary
SUM.append('probe_render_mtx12b_ev.py - RENDER-MTX12b-EV zero-bridge probe (w44 R137)')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 reserve variant 6f786ca0 68B/32insns ret 8: need=n+used, flag arg2 gates gran rounding; no direct refs')
SUM.append('S2 alloc 6f78a060 42B/19insns ret 8 (count,elemsize)->Storm#401 tag Interp.cpp line 0x7a; [hdr+8]=elemsize; slot 6f789940/950 twins E8 23/2; append 6f789700')
SUM.append('S3 builder band [6f788be0,6f788d40): 5 builders x0x40 (code 0x2e + 8bff + 4-entry table) sizes %s' % ' '.join(
    '%x:%x/%x' % (e, PAIR[e][0], PAIR[e][1]) for e in BUILD))
SUM.append('S4 appender farm [6f784e70,6f7850b0): 9 bodies, write coverage == elemsize | %s' % ' '.join(
    '%x:f%x/%x' % (va, COV[va][0], COV[va][1]) for va in APP))
SUM.append('S5 fetchers x9 baked elemsize + getters x5; generic slot reads [hdr+8]')
SUM.append('S6 stride-source closure: ctor->builder->(large,small) appenders->fetcher sizes | %s' % ' '.join(MAP))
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
