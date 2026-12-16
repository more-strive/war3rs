#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx8_ev.py — RENDER-MTX8-EV 窗零桥探针（worldrender 台账 w44 第 134 轮）。

任务面＝第 133 轮（RENDER-MTX7-EV）沿留①＋②（e0302 域件）：
  ①resolve 族八体 {0x6f785c70 ATCH/0x6f785cb0 BONE+SEG5460/0x6f785cf0 PRE2/
    0x6f785d30 PREM/0x6f785d70 EVTS/0x6f785de0 HELP/0x6f785e20 LITE/
    0x6f785e60 RIBB} 体级全转录＋caller 站复核＋族内下游；
  ②共享挂载 0x6f775b60 体级（九绑定器统一宿主）＋其私有下游五体。

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 67–69）：
  - 事实 67 resolve 族＝同一模板八实例＝「域槽追加分配体」而非查找：
    n=[this+cnt]；[this+cnt]=n+1（先增）；slot=[this+base]+n*stride；
    slot==0 → 返 0（计数已增不回退）；否则 slot+0xac=n、
    Storm!#501(&slot+0x58, record, 0x50)、返 slot。23 条/体；域表
    {HELP 0x44/0x40/0xc4·BONE 0x4c/0x48/0xc8·LITE 0x54/0x50/0x188·
    ATCH 0x5c/0x58/0xe4·PREM 0x64/0x60/0x188·PRE2 0x6c/0x68/0x1a8·
    RIBB 0x74/0x70/0x16c·EVTS 0x84/0x80/0xdc}＝{count/base/stride}；
    体内无容量界门。
  - 事实 68 公共下游＝thunk 0x6f120634＝jmp [0x6f94e680]＝0x800001f5＝
    Storm!Ordinal_501（E-0331 执行级定性＝有界串拷；Storm.dll 真体
    0x1503a6c0 [6c0,80a) 六出口全 ret 0xc＝被调清栈，与八体调用后不清栈自洽）；
    模板头签名全 .text 恰 8 命中＋尾签名恰 8 命中；caller 谱复钉
    E8 九站（0x6f785cb0 两站）E9 零 imm32 零。
  - 事实 69 共享挂载 0x6f775b60（61 条·ret 0x14）＝ID 登记
    0x6f786040(绑定目标,结果,{arg4,record,[[arg3+8]+[rec+0x50]*4]}) 返 0
    即败 → 结果+0xb1=旗映射 0x6f775d10(byte[rec+0x58]) → [绑定目标+0x1c]!=0
    时三轨挂载 {结果+4←&rec+0x5c 经 6f786380→6f780970｜结果+0x20←&rec+0x74
    经 6f786340→6f780770｜结果+0x3c←&rec+0x8c 经 6f786360→6f780870}·返 1；
    0x6f786040＝[绑定目标+0x2c]>id 无符号门＋[绑定目标+0x28][id]==0 重复门
    →结果+0xa8=id、表[id]=结果、返 1；两报错串在档。

零桥：只读盘面 Game.dll／Storm.dll 字节（capstone 反汇编＋原始字节钉＋
E8/E9/imm32 引用扫描）；不启动任何进程、不 attach、零运行期探针、零视觉
判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx8_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx8-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx8-ev/（recon1–5 侦察／gen_probe.py 钉值生成器）留盘不入仓。
钉值由 gen_probe.py 自字节派生，不手抄。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx8-ev.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
STORM = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Storm.dll')
STORM_SHA = 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'

PASS = []
FAILS = []
SUM = []


def check(name, ok, detail=''):
    if ok:
        PASS.append(name)
    else:
        FAILS.append('%s %s' % (name, detail))


DATA = open(DLL, 'rb').read()
check('S0_dll_sha256', hashlib.sha256(DATA).hexdigest() == DLL_SHA,
      hashlib.sha256(DATA).hexdigest())
STORM_DATA = open(STORM, 'rb').read()
check('S0_storm_sha256', hashlib.sha256(STORM_DATA).hexdigest() == STORM_SHA,
      hashlib.sha256(STORM_DATA).hexdigest())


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
STORM_SECS = pe_sections(STORM_DATA)


def off_in(buf, secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit('VA 0x%x not mapped' % va)


def va2off(va):
    return off_in(DATA, SECS, va)


def rd(va, n):
    o = va2off(va)
    return DATA[o:o + n]


def cstr(va, n=160):
    b = rd(va, n)
    k = b.find(b'\0')
    return b[:k if k >= 0 else n]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False


def disasm(entry, nbytes=16384):
    off = va2off(entry)
    code = DATA[off:off + nbytes]
    ins = []
    for i in MD.disasm(code, entry):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex()))
        if i.mnemonic == 'ret':
            nxt = code[i.address - entry + i.size:i.address - entry + i.size + 3]
            if nxt[:1] == b'\xcc' or nxt[:3] == b'\x55\x8b\xec':
                break
    return ins


def listing(entry):
    ins = disasm(entry)
    lines = ['0x%08x: %-20s %s %s' % (a, hx, m, o) for (a, sz, m, o, hx) in ins]
    return '\n'.join(lines), ins


def expect_pinned(entry, name, n, end):
    text, ins = listing(entry)
    e_end = entry + sum(i[1] for i in ins)
    check('%s_extent' % name, len(ins) == n and e_end == end,
          'ins=%d end=0x%x (want n=%d end=0x%x)' % (len(ins), e_end, n, end))
    ok = text == PIN.get(entry)
    check('%s_listing' % name, ok, 'first diff: %s' % first_diff(text, PIN.get(entry) or ''))
    return ins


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


TEXT_VA, TEXT_VSIZE, TEXT_RAW, TEXT_RS = SECS[0][1], SECS[0][2], SECS[0][3], SECS[0][4]
TEXT = DATA[TEXT_RAW:TEXT_RAW + min(TEXT_VSIZE, TEXT_RS)]
RDATA_VA, RDATA_VSIZE, RDATA_RAW, RDATA_RS = SECS[1][1], SECS[1][2], SECS[1][3], SECS[1][4]
RDATA = DATA[RDATA_RAW:RDATA_RAW + min(RDATA_VSIZE, RDATA_RS)]
DSEC_VA, DSEC_VSIZE, DSEC_RAW, DSEC_RS = SECS[2][1], SECS[2][2], SECS[2][3], SECS[2][4]
DSEC = DATA[DSEC_RAW:DSEC_RAW + min(DSEC_VSIZE, DSEC_RS)]


def scan_rel32(target):
    hits = []
    for op in (b'\xe8', b'\xe9'):
        i = 0
        while True:
            j = TEXT.find(op, i)
            if j < 0 or j + 5 > len(TEXT):
                break
            rel = struct.unpack_from('<i', TEXT, j + 1)[0]
            frm = TEXT_VA + j
            if frm + 5 + rel == target:
                hits.append((frm, op[:1].hex()))
            i = j + 1
    return hits


def scan_imm32(target):
    out = []
    pat = struct.pack('<I', target)
    for buf, sva in ((TEXT, TEXT_VA), (RDATA, RDATA_VA), (DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append(sva + j)
            j = buf.find(pat, j + 1)
    return out


def scan_bytes(sig):
    out = []
    j = TEXT.find(sig)
    while j >= 0:
        out.append(TEXT_VA + j)
        j = TEXT.find(sig, j + 1)
    return out


# ------------------------------------------------------------ pinned listings
PIN = {}
PIN[0x6f785c70] = r'''0x6f785c70: 56                   push esi
0x6f785c71: 57                   push edi
0x6f785c72: 8b795c               mov edi, dword ptr [ecx + 0x5c]
0x6f785c75: 8bc7                 mov eax, edi
0x6f785c77: 69f0e4000000         imul esi, eax, 0xe4
0x6f785c7d: 8d4001               lea eax, [eax + 1]
0x6f785c80: 89415c               mov dword ptr [ecx + 0x5c], eax
0x6f785c83: 037158               add esi, dword ptr [ecx + 0x58]
0x6f785c86: 7505                 jne 0x6f785c8d
0x6f785c88: 5f                   pop edi
0x6f785c89: 33c0                 xor eax, eax
0x6f785c8b: 5e                   pop esi
0x6f785c8c: c3                   ret 
0x6f785c8d: 6a50                 push 0x50
0x6f785c8f: 52                   push edx
0x6f785c90: 8d4e58               lea ecx, [esi + 0x58]
0x6f785c93: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785c99: 51                   push ecx
0x6f785c9a: e895a999ff           call 0x6f120634
0x6f785c9f: 5f                   pop edi
0x6f785ca0: 8bc6                 mov eax, esi
0x6f785ca2: 5e                   pop esi
0x6f785ca3: c3                   ret '''
PIN[0x6f785cb0] = r'''0x6f785cb0: 56                   push esi
0x6f785cb1: 57                   push edi
0x6f785cb2: 8b794c               mov edi, dword ptr [ecx + 0x4c]
0x6f785cb5: 8bc7                 mov eax, edi
0x6f785cb7: 69f0c8000000         imul esi, eax, 0xc8
0x6f785cbd: 8d4001               lea eax, [eax + 1]
0x6f785cc0: 89414c               mov dword ptr [ecx + 0x4c], eax
0x6f785cc3: 037148               add esi, dword ptr [ecx + 0x48]
0x6f785cc6: 7505                 jne 0x6f785ccd
0x6f785cc8: 5f                   pop edi
0x6f785cc9: 33c0                 xor eax, eax
0x6f785ccb: 5e                   pop esi
0x6f785ccc: c3                   ret 
0x6f785ccd: 6a50                 push 0x50
0x6f785ccf: 52                   push edx
0x6f785cd0: 8d4e58               lea ecx, [esi + 0x58]
0x6f785cd3: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785cd9: 51                   push ecx
0x6f785cda: e855a999ff           call 0x6f120634
0x6f785cdf: 5f                   pop edi
0x6f785ce0: 8bc6                 mov eax, esi
0x6f785ce2: 5e                   pop esi
0x6f785ce3: c3                   ret '''
PIN[0x6f785cf0] = r'''0x6f785cf0: 56                   push esi
0x6f785cf1: 57                   push edi
0x6f785cf2: 8b796c               mov edi, dword ptr [ecx + 0x6c]
0x6f785cf5: 8bc7                 mov eax, edi
0x6f785cf7: 69f0a8010000         imul esi, eax, 0x1a8
0x6f785cfd: 8d4001               lea eax, [eax + 1]
0x6f785d00: 89416c               mov dword ptr [ecx + 0x6c], eax
0x6f785d03: 037168               add esi, dword ptr [ecx + 0x68]
0x6f785d06: 7505                 jne 0x6f785d0d
0x6f785d08: 5f                   pop edi
0x6f785d09: 33c0                 xor eax, eax
0x6f785d0b: 5e                   pop esi
0x6f785d0c: c3                   ret 
0x6f785d0d: 6a50                 push 0x50
0x6f785d0f: 52                   push edx
0x6f785d10: 8d4e58               lea ecx, [esi + 0x58]
0x6f785d13: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785d19: 51                   push ecx
0x6f785d1a: e815a999ff           call 0x6f120634
0x6f785d1f: 5f                   pop edi
0x6f785d20: 8bc6                 mov eax, esi
0x6f785d22: 5e                   pop esi
0x6f785d23: c3                   ret '''
PIN[0x6f785d30] = r'''0x6f785d30: 56                   push esi
0x6f785d31: 57                   push edi
0x6f785d32: 8b7964               mov edi, dword ptr [ecx + 0x64]
0x6f785d35: 8bc7                 mov eax, edi
0x6f785d37: 69f088010000         imul esi, eax, 0x188
0x6f785d3d: 8d4001               lea eax, [eax + 1]
0x6f785d40: 894164               mov dword ptr [ecx + 0x64], eax
0x6f785d43: 037160               add esi, dword ptr [ecx + 0x60]
0x6f785d46: 7505                 jne 0x6f785d4d
0x6f785d48: 5f                   pop edi
0x6f785d49: 33c0                 xor eax, eax
0x6f785d4b: 5e                   pop esi
0x6f785d4c: c3                   ret 
0x6f785d4d: 6a50                 push 0x50
0x6f785d4f: 52                   push edx
0x6f785d50: 8d4e58               lea ecx, [esi + 0x58]
0x6f785d53: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785d59: 51                   push ecx
0x6f785d5a: e8d5a899ff           call 0x6f120634
0x6f785d5f: 5f                   pop edi
0x6f785d60: 8bc6                 mov eax, esi
0x6f785d62: 5e                   pop esi
0x6f785d63: c3                   ret '''
PIN[0x6f785d70] = r'''0x6f785d70: 56                   push esi
0x6f785d71: 57                   push edi
0x6f785d72: 8bb984000000         mov edi, dword ptr [ecx + 0x84]
0x6f785d78: 8bc7                 mov eax, edi
0x6f785d7a: 69f0dc000000         imul esi, eax, 0xdc
0x6f785d80: 8d4001               lea eax, [eax + 1]
0x6f785d83: 898184000000         mov dword ptr [ecx + 0x84], eax
0x6f785d89: 03b180000000         add esi, dword ptr [ecx + 0x80]
0x6f785d8f: 7505                 jne 0x6f785d96
0x6f785d91: 5f                   pop edi
0x6f785d92: 33c0                 xor eax, eax
0x6f785d94: 5e                   pop esi
0x6f785d95: c3                   ret 
0x6f785d96: 6a50                 push 0x50
0x6f785d98: 52                   push edx
0x6f785d99: 8d4e58               lea ecx, [esi + 0x58]
0x6f785d9c: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785da2: 51                   push ecx
0x6f785da3: e88ca899ff           call 0x6f120634
0x6f785da8: 5f                   pop edi
0x6f785da9: 8bc6                 mov eax, esi
0x6f785dab: 5e                   pop esi
0x6f785dac: c3                   ret '''
PIN[0x6f785de0] = r'''0x6f785de0: 56                   push esi
0x6f785de1: 57                   push edi
0x6f785de2: 8b7944               mov edi, dword ptr [ecx + 0x44]
0x6f785de5: 8bc7                 mov eax, edi
0x6f785de7: 69f0c4000000         imul esi, eax, 0xc4
0x6f785ded: 8d4001               lea eax, [eax + 1]
0x6f785df0: 894144               mov dword ptr [ecx + 0x44], eax
0x6f785df3: 037140               add esi, dword ptr [ecx + 0x40]
0x6f785df6: 7505                 jne 0x6f785dfd
0x6f785df8: 5f                   pop edi
0x6f785df9: 33c0                 xor eax, eax
0x6f785dfb: 5e                   pop esi
0x6f785dfc: c3                   ret 
0x6f785dfd: 6a50                 push 0x50
0x6f785dff: 52                   push edx
0x6f785e00: 8d4e58               lea ecx, [esi + 0x58]
0x6f785e03: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785e09: 51                   push ecx
0x6f785e0a: e825a899ff           call 0x6f120634
0x6f785e0f: 5f                   pop edi
0x6f785e10: 8bc6                 mov eax, esi
0x6f785e12: 5e                   pop esi
0x6f785e13: c3                   ret '''
PIN[0x6f785e20] = r'''0x6f785e20: 56                   push esi
0x6f785e21: 57                   push edi
0x6f785e22: 8b7954               mov edi, dword ptr [ecx + 0x54]
0x6f785e25: 8bc7                 mov eax, edi
0x6f785e27: 69f088010000         imul esi, eax, 0x188
0x6f785e2d: 8d4001               lea eax, [eax + 1]
0x6f785e30: 894154               mov dword ptr [ecx + 0x54], eax
0x6f785e33: 037150               add esi, dword ptr [ecx + 0x50]
0x6f785e36: 7505                 jne 0x6f785e3d
0x6f785e38: 5f                   pop edi
0x6f785e39: 33c0                 xor eax, eax
0x6f785e3b: 5e                   pop esi
0x6f785e3c: c3                   ret 
0x6f785e3d: 6a50                 push 0x50
0x6f785e3f: 52                   push edx
0x6f785e40: 8d4e58               lea ecx, [esi + 0x58]
0x6f785e43: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785e49: 51                   push ecx
0x6f785e4a: e8e5a799ff           call 0x6f120634
0x6f785e4f: 5f                   pop edi
0x6f785e50: 8bc6                 mov eax, esi
0x6f785e52: 5e                   pop esi
0x6f785e53: c3                   ret '''
PIN[0x6f785e60] = r'''0x6f785e60: 56                   push esi
0x6f785e61: 57                   push edi
0x6f785e62: 8b7974               mov edi, dword ptr [ecx + 0x74]
0x6f785e65: 8bc7                 mov eax, edi
0x6f785e67: 69f06c010000         imul esi, eax, 0x16c
0x6f785e6d: 8d4001               lea eax, [eax + 1]
0x6f785e70: 894174               mov dword ptr [ecx + 0x74], eax
0x6f785e73: 037170               add esi, dword ptr [ecx + 0x70]
0x6f785e76: 7505                 jne 0x6f785e7d
0x6f785e78: 5f                   pop edi
0x6f785e79: 33c0                 xor eax, eax
0x6f785e7b: 5e                   pop esi
0x6f785e7c: c3                   ret 
0x6f785e7d: 6a50                 push 0x50
0x6f785e7f: 52                   push edx
0x6f785e80: 8d4e58               lea ecx, [esi + 0x58]
0x6f785e83: 89beac000000         mov dword ptr [esi + 0xac], edi
0x6f785e89: 51                   push ecx
0x6f785e8a: e8a5a799ff           call 0x6f120634
0x6f785e8f: 5f                   pop edi
0x6f785e90: 8bc6                 mov eax, esi
0x6f785e92: 5e                   pop esi
0x6f785e93: c3                   ret '''
PIN[0x6f785db0] = r'''0x6f785db0: 56                   push esi
0x6f785db1: 8bf1                 mov esi, ecx
0x6f785db3: 8b8e94000000         mov ecx, dword ptr [esi + 0x94]
0x6f785db9: 8b8690000000         mov eax, dword ptr [esi + 0x90]
0x6f785dbf: 8d14cd00000000       lea edx, [ecx*8]
0x6f785dc6: 2bd1                 sub edx, ecx
0x6f785dc8: 41                   inc ecx
0x6f785dc9: 898e94000000         mov dword ptr [esi + 0x94], ecx
0x6f785dcf: 5e                   pop esi
0x6f785dd0: 8d0490               lea eax, [eax + edx*4]
0x6f785dd3: c3                   ret '''
PIN[0x6f775b60] = r'''0x6f775b60: 55                   push ebp
0x6f775b61: 8bec                 mov ebp, esp
0x6f775b63: 51                   push ecx
0x6f775b64: 8b4510               mov eax, dword ptr [ebp + 0x10]
0x6f775b67: 53                   push ebx
0x6f775b68: 56                   push esi
0x6f775b69: 57                   push edi
0x6f775b6a: 8b7d0c               mov edi, dword ptr [ebp + 0xc]
0x6f775b6d: 8bda                 mov ebx, edx
0x6f775b6f: ff7514               push dword ptr [ebp + 0x14]
0x6f775b72: 8b4008               mov eax, dword ptr [eax + 8]
0x6f775b75: 8b5508               mov edx, dword ptr [ebp + 8]
0x6f775b78: 8b7750               mov esi, dword ptr [edi + 0x50]
0x6f775b7b: 57                   push edi
0x6f775b7c: 894dfc               mov dword ptr [ebp - 4], ecx
0x6f775b7f: 8bcb                 mov ecx, ebx
0x6f775b81: ff34b0               push dword ptr [eax + esi*4]
0x6f775b84: e8b7040100           call 0x6f786040
0x6f775b89: 85c0                 test eax, eax
0x6f775b8b: 7509                 jne 0x6f775b96
0x6f775b8d: 5f                   pop edi
0x6f775b8e: 5e                   pop esi
0x6f775b8f: 5b                   pop ebx
0x6f775b90: 8be5                 mov esp, ebp
0x6f775b92: 5d                   pop ebp
0x6f775b93: c21400               ret 0x14
0x6f775b96: 8b4f58               mov ecx, dword ptr [edi + 0x58]
0x6f775b99: e872010000           call 0x6f775d10
0x6f775b9e: 8b4d08               mov ecx, dword ptr [ebp + 8]
0x6f775ba1: 8881b1000000         mov byte ptr [ecx + 0xb1], al
0x6f775ba7: 837b1c00             cmp dword ptr [ebx + 0x1c], 0
0x6f775bab: 743a                 je 0x6f775be7
0x6f775bad: 8b7518               mov esi, dword ptr [ebp + 0x18]
0x6f775bb0: 8d475c               lea eax, [edi + 0x5c]
0x6f775bb3: 56                   push esi
0x6f775bb4: 50                   push eax
0x6f775bb5: 51                   push ecx
0x6f775bb6: 8b4dfc               mov ecx, dword ptr [ebp - 4]
0x6f775bb9: 8bd3                 mov edx, ebx
0x6f775bbb: e8c0070100           call 0x6f786380
0x6f775bc0: 8b4dfc               mov ecx, dword ptr [ebp - 4]
0x6f775bc3: 8d4774               lea eax, [edi + 0x74]
0x6f775bc6: 56                   push esi
0x6f775bc7: 50                   push eax
0x6f775bc8: ff7508               push dword ptr [ebp + 8]
0x6f775bcb: 8bd3                 mov edx, ebx
0x6f775bcd: e86e070100           call 0x6f786340
0x6f775bd2: 8b4dfc               mov ecx, dword ptr [ebp - 4]
0x6f775bd5: 8d878c000000         lea eax, [edi + 0x8c]
0x6f775bdb: 56                   push esi
0x6f775bdc: 50                   push eax
0x6f775bdd: ff7508               push dword ptr [ebp + 8]
0x6f775be0: 8bd3                 mov edx, ebx
0x6f775be2: e879070100           call 0x6f786360
0x6f775be7: 5f                   pop edi
0x6f775be8: 5e                   pop esi
0x6f775be9: b801000000           mov eax, 1
0x6f775bee: 5b                   pop ebx
0x6f775bef: 8be5                 mov esp, ebp
0x6f775bf1: 5d                   pop ebp
0x6f775bf2: c21400               ret 0x14'''
PIN[0x6f786040] = r'''0x6f786040: 55                   push ebp
0x6f786041: 8bec                 mov ebp, esp
0x6f786043: 56                   push esi
0x6f786044: 8b7508               mov esi, dword ptr [ebp + 8]
0x6f786047: 57                   push edi
0x6f786048: 8b792c               mov edi, dword ptr [ecx + 0x2c]
0x6f78604b: 3bfe                 cmp edi, esi
0x6f78604d: 7720                 ja 0x6f78606f
0x6f78604f: 8b4510               mov eax, dword ptr [ebp + 0x10]
0x6f786052: 57                   push edi
0x6f786053: 56                   push esi
0x6f786054: ff750c               push dword ptr [ebp + 0xc]
0x6f786057: 8b08                 mov ecx, dword ptr [eax]
0x6f786059: 6848d0a56f           push 0x6fa5d048
0x6f78605e: 6a03                 push 3
0x6f786060: 50                   push eax
0x6f786061: ff510c               call dword ptr [ecx + 0xc]
0x6f786064: 83c418               add esp, 0x18
0x6f786067: 33c0                 xor eax, eax
0x6f786069: 5f                   pop edi
0x6f78606a: 5e                   pop esi
0x6f78606b: 5d                   pop ebp
0x6f78606c: c20c00               ret 0xc
0x6f78606f: 8b4128               mov eax, dword ptr [ecx + 0x28]
0x6f786072: 833cb000             cmp dword ptr [eax + esi*4], 0
0x6f786076: 741f                 je 0x6f786097
0x6f786078: 8b4510               mov eax, dword ptr [ebp + 0x10]
0x6f78607b: 56                   push esi
0x6f78607c: ff750c               push dword ptr [ebp + 0xc]
0x6f78607f: 8b08                 mov ecx, dword ptr [eax]
0x6f786081: 688cd0a56f           push 0x6fa5d08c
0x6f786086: 6a03                 push 3
0x6f786088: 50                   push eax
0x6f786089: ff510c               call dword ptr [ecx + 0xc]
0x6f78608c: 83c414               add esp, 0x14
0x6f78608f: 33c0                 xor eax, eax
0x6f786091: 5f                   pop edi
0x6f786092: 5e                   pop esi
0x6f786093: 5d                   pop ebp
0x6f786094: c20c00               ret 0xc
0x6f786097: 89b2a8000000         mov dword ptr [edx + 0xa8], esi
0x6f78609d: 8b4128               mov eax, dword ptr [ecx + 0x28]
0x6f7860a0: 5f                   pop edi
0x6f7860a1: 8914b0               mov dword ptr [eax + esi*4], edx
0x6f7860a4: b801000000           mov eax, 1
0x6f7860a9: 5e                   pop esi
0x6f7860aa: 5d                   pop ebp
0x6f7860ab: c20c00               ret 0xc'''
PIN[0x6f775d10] = r'''0x6f775d10: 32c0                 xor al, al
0x6f775d12: f6c108               test cl, 8
0x6f775d15: 7404                 je 0x6f775d1b
0x6f775d17: b038                 mov al, 0x38
0x6f775d19: eb20                 jmp 0x6f775d3b
0x6f775d1b: f6c110               test cl, 0x10
0x6f775d1e: 7404                 je 0x6f775d24
0x6f775d20: b008                 mov al, 8
0x6f775d22: eb17                 jmp 0x6f775d3b
0x6f775d24: f6c120               test cl, 0x20
0x6f775d27: 7404                 je 0x6f775d2d
0x6f775d29: b010                 mov al, 0x10
0x6f775d2b: eb0e                 jmp 0x6f775d3b
0x6f775d2d: f6c140               test cl, 0x40
0x6f775d30: 0fb6c0               movzx eax, al
0x6f775d33: ba20000000           mov edx, 0x20
0x6f775d38: 0f45c2               cmovne eax, edx
0x6f775d3b: f6c101               test cl, 1
0x6f775d3e: 7402                 je 0x6f775d42
0x6f775d40: 0c01                 or al, 1
0x6f775d42: f6c102               test cl, 2
0x6f775d45: 7402                 je 0x6f775d49
0x6f775d47: 0c02                 or al, 2
0x6f775d49: f6c104               test cl, 4
0x6f775d4c: 7402                 je 0x6f775d50
0x6f775d4e: 0c04                 or al, 4
0x6f775d50: 84c9                 test cl, cl
0x6f775d52: 7902                 jns 0x6f775d56
0x6f775d54: 0c80                 or al, 0x80
0x6f775d56: c3                   ret '''
PIN[0x6f786380] = r'''0x6f786380: 55                   push ebp
0x6f786381: 8bec                 mov ebp, esp
0x6f786383: ff7510               push dword ptr [ebp + 0x10]
0x6f786386: 8b4508               mov eax, dword ptr [ebp + 8]
0x6f786389: 83c004               add eax, 4
0x6f78638c: 50                   push eax
0x6f78638d: ff750c               push dword ptr [ebp + 0xc]
0x6f786390: e8dba5ffff           call 0x6f780970
0x6f786395: 5d                   pop ebp
0x6f786396: c20c00               ret 0xc'''
PIN[0x6f786340] = r'''0x6f786340: 55                   push ebp
0x6f786341: 8bec                 mov ebp, esp
0x6f786343: ff7510               push dword ptr [ebp + 0x10]
0x6f786346: 8b4508               mov eax, dword ptr [ebp + 8]
0x6f786349: 83c020               add eax, 0x20
0x6f78634c: 50                   push eax
0x6f78634d: ff750c               push dword ptr [ebp + 0xc]
0x6f786350: e81ba4ffff           call 0x6f780770
0x6f786355: 5d                   pop ebp
0x6f786356: c20c00               ret 0xc'''
PIN[0x6f786360] = r'''0x6f786360: 55                   push ebp
0x6f786361: 8bec                 mov ebp, esp
0x6f786363: ff7510               push dword ptr [ebp + 0x10]
0x6f786366: 8b4508               mov eax, dword ptr [ebp + 8]
0x6f786369: 83c03c               add eax, 0x3c
0x6f78636c: 50                   push eax
0x6f78636d: ff750c               push dword ptr [ebp + 0xc]
0x6f786370: e8fba4ffff           call 0x6f780870
0x6f786375: 5d                   pop ebp
0x6f786376: c20c00               ret 0xc'''

# ------------------------------------------------- S1–S8 resolve family x8
# (tag, entry, end, count_off, base_off, stride)
RES = [
    ('S1_atch', 0x6f785c70, 0x6f785ca4, 0x5c, 0x58, 0xe4),
    ('S2_bone', 0x6f785cb0, 0x6f785ce4, 0x4c, 0x48, 0xc8),
    ('S3_pre2', 0x6f785cf0, 0x6f785d24, 0x6c, 0x68, 0x1a8),
    ('S4_prem', 0x6f785d30, 0x6f785d64, 0x64, 0x60, 0x188),
    ('S5_evts', 0x6f785d70, 0x6f785dad, 0x84, 0x80, 0xdc),
    ('S6_help', 0x6f785de0, 0x6f785e14, 0x44, 0x40, 0xc4),
    ('S7_lite', 0x6f785e20, 0x6f785e54, 0x54, 0x50, 0x188),
    ('S8_ribb', 0x6f785e60, 0x6f785e94, 0x74, 0x70, 0x16c),
]


def disp_of(hexstr, modrm8, modrm32):
    """Return the displacement of a [ecx+d] encoding: b0=opcode, b1=modrm, then disp."""
    b = bytes.fromhex(hexstr)
    if b[1] == modrm8:
        return b[2]
    if b[1] == modrm32:
        return struct.unpack_from('<I', b, 2)[0]
    return None


for tag, entry, end, cnt_off, base_off, stride in RES:
    ins = expect_pinned(entry, tag, 23, end)
    i2, i4, i6, i7 = ins[2], ins[4], ins[6], ins[7]
    d_cnt = disp_of(i2[4], 0x79, 0xb9)          # mov edi,[ecx+d]
    d_cnt2 = disp_of(i6[4], 0x41, 0x81)         # mov [ecx+d],eax
    d_base = disp_of(i7[4], 0x71, 0xb1)         # add esi,[ecx+d]
    b4 = bytes.fromhex(i4[4])
    d_stride = struct.unpack_from('<I', b4, 2)[0] if b4[:2] == b'\x69\xf0' else None
    check('%s_derive_count' % tag, d_cnt == cnt_off and d_cnt2 == cnt_off,
          'derived 0x%x/0x%x want 0x%x' % (d_cnt or 0, d_cnt2 or 0, cnt_off))
    check('%s_derive_base' % tag, d_base == base_off and base_off + 4 == cnt_off,
          'derived 0x%x want 0x%x' % (d_base or 0, base_off))
    check('%s_derive_stride' % tag, d_stride == stride, 'derived 0x%x want 0x%x' % (d_stride or 0, stride))
    expect_ins(ins, ins[12][0], 'ret', '%s_fail_ret' % tag)
    expect_ins(ins, ins[8][0], 'jne 0x%x' % ins[13][0], '%s_jne_target' % tag)
    expect_bytes(ins, ins[13][0], '6a50', '%s_push_size_50' % tag)
    expect_bytes(ins, ins[15][0], '8d4e58', '%s_lea_slot_58' % tag)
    expect_bytes(ins, ins[16][0], '89beac000000', '%s_store_idx_ac' % tag)
    expect_call(ins, ins[18][0], 0x6f120634, '%s_call_storm501' % tag)
    expect_ins(ins, ins[20][0], 'mov eax, esi', '%s_ret_slot' % tag)
    expect_ins(ins, ins[22][0], 'ret', '%s_succ_ret' % tag)

# ------------------------------------------------------------- S9 family scan
fam = []
for pat, dlen in ((b'\x56\x57\x8b\x79', 1), (b'\x56\x57\x8b\xb9', 4)):
    i = 0
    while True:
        j = TEXT.find(pat, i)
        if j < 0:
            break
        k = j + 4 + dlen
        if TEXT[k:k + 4] == b'\x8b\xc7\x69\xf0':
            disp = TEXT[j + 4:j + 4 + dlen]
            doff = disp[0] if dlen == 1 else struct.unpack('<I', disp)[0]
            stride = struct.unpack_from('<I', TEXT, k + 4)[0]
            fam.append((TEXT_VA + j, doff, stride))
        i = j + 1
check('S9_family_head_signature_exact8', sorted(f[0] for f in fam) == sorted(r[1] for r in RES),
      ['0x%x' % f[0] for f in fam])
for f_va, f_cnt, f_stride in fam:
    row = [r for r in RES if r[1] == f_va]
    check('S9_family_derive_0x%x' % f_va, len(row) == 1 and row[0][3] == f_cnt and row[0][5] == f_stride,
          'cnt 0x%x stride 0x%x' % (f_cnt, f_stride))
tail = scan_bytes(bytes.fromhex('6a50528d4e5889beac00000051e8'))
check('S9_family_tail_signature_exact8',
      tail == [ins[13][0] for ins in [disasm(r[1]) for r in RES]], ['0x%x' % t for t in tail])

# ------------------------------------------------------------ S10 caller census
CENSUS = [
    (0x6f785c70, [0x6f775335]),
    (0x6f785cb0, [0x6f77543c, 0x6f7754b0]),
    (0x6f785cf0, [0x6f775703]),
    (0x6f785d30, [0x6f775863]),
    (0x6f785d70, [0x6f775513]),
    (0x6f785de0, [0x6f77557e]),
    (0x6f785e20, [0x6f7755d3]),
    (0x6f785e60, [0x6f7759a3]),
]
for tgt, sites in CENSUS:
    hits = scan_rel32(tgt)
    e8 = [f for (f, op) in hits if op == 'e8']
    e9 = [f for (f, op) in hits if op == 'e9']
    check('S10_e8_0x%x' % tgt, e8 == sites, 'hits=%s' % ['0x%x' % f for f in e8])
    check('S10_e9_0x%x' % tgt, e9 == [], 'hits=%s' % ['0x%x' % f for f in e9])
    imm = scan_imm32(tgt)
    check('S10_imm32_0x%x' % tgt, imm == [], 'hits=%s' % ['0x%x' % a for a in imm])

# ----------------------------------------------------------- S11 thunk / IAT
check('S11_thunk_6f120634', rd(0x6f120634, 6) == bytes.fromhex('ff2580e6946f'),
      rd(0x6f120634, 6).hex())
check('S11_iat_6f94e680_ord501', struct.unpack('<I', rd(0x6f94e680, 4))[0] == 0x800001f5,
      '0x%08x' % struct.unpack('<I', rd(0x6f94e680, 4))[0])
check('S11_thunk_6f12062e', rd(0x6f12062e, 6) == bytes.fromhex('ff257ce6946f'),
      rd(0x6f12062e, 6).hex())
check('S11_iat_6f94e67c_ord405', struct.unpack('<I', rd(0x6f94e67c, 4))[0] == 0x80000195,
      '0x%08x' % struct.unpack('<I', rd(0x6f94e67c, 4))[0])
check('S11_thunk_6f12063a', rd(0x6f12063a, 6) == bytes.fromhex('ff2584e6946f'),
      rd(0x6f12063a, 6).hex())

# Storm.dll ordinal 501 body (E-0331/E-0308 in-library address) — callee-cleaned 3 args
S501 = 0x1503a6c0
s_off = off_in(STORM_DATA, STORM_SECS, S501)
check('S11_storm501_entry', STORM_DATA[s_off:s_off + 16] == bytes.fromhex('558bec8b55088bcaf7d9538b5d0c1bc9'),
      STORM_DATA[s_off:s_off + 16].hex())
s_code = STORM_DATA[s_off:s_off + 0x14a]
s_rets = [(i.address, i.op_str) for i in MD.disasm(s_code, S501) if i.mnemonic == 'ret']
check('S11_storm501_ret_forms',
      [a for a, o in s_rets] == [0x1503a6e5, 0x1503a7a5, 0x1503a7cc, 0x1503a7dc, 0x1503a7f5, 0x1503a807]
      and all(o == '0xc' for a, o in s_rets), s_rets)
check('S11_storm501_end_cc', STORM_DATA[s_off + 0x14a] == 0xcc and s_rets,
      'byte 0x%02x' % STORM_DATA[s_off + 0x14a])

# ------------------------------------------------------- S12 resolver boundaries
for name, a, b in [
    ('S12_pad_atch', 0x6f785ca4, 0x6f785cb0),
    ('S12_pad_bone', 0x6f785ce4, 0x6f785cf0),
    ('S12_pad_pre2', 0x6f785d24, 0x6f785d30),
    ('S12_pad_prem', 0x6f785d64, 0x6f785d70),
    ('S12_pad_evts_2b', 0x6f785dad, 0x6f785db0),
    ('S12_pad_adj_13b', 0x6f785dd4, 0x6f785de0),
    ('S12_pad_help', 0x6f785e14, 0x6f785e20),
    ('S12_pad_lite', 0x6f785e54, 0x6f785e60),
    ('S12_pad_ribb', 0x6f785e94, 0x6f785ea0),
]:
    expect_pad(name, a, b)
# e0303 domain neighbour (FUN_6f785db0, flipbook page-record append) — pin only, zero expansion
expect_pinned(0x6f785db0, 'S12_adj_e0303_db0', 11, 0x6f785dd4)
check('S12_adj_e0303_caller', scan_rel32(0x6f785db0) == [(0x6f7767ea, 'e8')],
      ['0x%x/%s' % h for h in scan_rel32(0x6f785db0)])
check('S12_next_fn_prologue_ea0', rd(0x6f785ea0, 3) == b'\x55\x8b\xec', rd(0x6f785ea0, 3).hex())

# --------------------------------------------------------- S13 shared attach
ins = expect_pinned(0x6f775b60, 'S13_attach', 61, 0x6f775bf5)
expect_ins(ins, 0x6f775b6a, 'mov edi, dword ptr [ebp + 0xc]', 'S13_rec_arg2')
expect_ins(ins, 0x6f775b6d, 'mov ebx, edx', 'S13_target_edx')
expect_ins(ins, 0x6f775b6f, 'push dword ptr [ebp + 0x14]', 'S13_push_arg4')
expect_ins(ins, 0x6f775b72, 'mov eax, dword ptr [eax + 8]', 'S13_arg3_table')
expect_ins(ins, 0x6f775b75, 'mov edx, dword ptr [ebp + 8]', 'S13_result_arg1')
expect_ins(ins, 0x6f775b78, 'mov esi, dword ptr [edi + 0x50]', 'S13_rec_index_50')
expect_bytes(ins, 0x6f775b7b, '57', 'S13_push_rec')
expect_ins(ins, 0x6f775b81, 'push dword ptr [eax + esi*4]', 'S13_push_reporter')
expect_call(ins, 0x6f775b84, 0x6f786040, 'S13_call_register')
expect_bytes(ins, 0x6f775b93, 'c21400', 'S13_fail_ret14')
expect_ins(ins, 0x6f775b96, 'mov ecx, dword ptr [edi + 0x58]', 'S13_flags_ecx')
expect_call(ins, 0x6f775b99, 0x6f775d10, 'S13_call_flagmap')
expect_bytes(ins, 0x6f775ba1, '8881b1000000', 'S13_write_b1')
expect_ins(ins, 0x6f775ba7, 'cmp dword ptr [ebx + 0x1c], 0', 'S13_gate_target_1c')
expect_ins(ins, 0x6f775bad, 'mov esi, dword ptr [ebp + 0x18]', 'S13_stride_arg5')
expect_ins(ins, 0x6f775bb0, 'lea eax, [edi + 0x5c]', 'S13_track_a_rec_5c')
expect_call(ins, 0x6f775bbb, 0x6f786380, 'S13_track_a_call')
expect_ins(ins, 0x6f775bc3, 'lea eax, [edi + 0x74]', 'S13_track_b_rec_74')
expect_call(ins, 0x6f775bcd, 0x6f786340, 'S13_track_b_call')
expect_ins(ins, 0x6f775bd5, 'lea eax, [edi + 0x8c]', 'S13_track_c_rec_8c')
expect_call(ins, 0x6f775be2, 0x6f786360, 'S13_track_c_call')
expect_ins(ins, 0x6f775be9, 'mov eax, 1', 'S13_success')
expect_bytes(ins, 0x6f775bf2, 'c21400', 'S13_succ_ret14')

# ----------------------------------------------------------- S14 downstream x5
ins = expect_pinned(0x6f786040, 'S14_register', 48, 0x6f7860ae)
expect_ins(ins, 0x6f786044, 'mov esi, dword ptr [ebp + 8]', 'S14_id_arg1')
expect_ins(ins, 0x6f786048, 'mov edi, dword ptr [ecx + 0x2c]', 'S14_count_2c')
expect_ins(ins, 0x6f78604b, 'cmp edi, esi', 'S14_cmp_count_id')
expect_ins(ins, 0x6f78604d, 'ja 0x6f78606f', 'S14_ja_in_range')
expect_bytes(ins, 0x6f786059, '6848d0a56f', 'S14_push_fmt_exceeds')
expect_bytes(ins, 0x6f786061, 'ff510c', 'S14_vcall_slot_c_a')
expect_ins(ins, 0x6f786064, 'add esp, 0x18', 'S14_cleanup_6args')
expect_ins(ins, 0x6f78606f, 'mov eax, dword ptr [ecx + 0x28]', 'S14_table_28')
expect_bytes(ins, 0x6f786072, '833cb000', 'S14_cmp_table_slot_zero')
expect_bytes(ins, 0x6f786081, '688cd0a56f', 'S14_push_fmt_duplicate')
expect_bytes(ins, 0x6f786089, 'ff510c', 'S14_vcall_slot_c_b')
expect_ins(ins, 0x6f78608c, 'add esp, 0x14', 'S14_cleanup_5args')
expect_bytes(ins, 0x6f786097, '89b2a8000000', 'S14_write_result_a8')
expect_bytes(ins, 0x6f7860a1, '8914b0', 'S14_write_table_slot')
for a in (0x6f78606c, 0x6f786094, 0x6f7860ab):
    expect_ins(ins, a, 'ret 0xc', 'S14_ret_c_0x%x' % a)

expect_pinned(0x6f775d10, 'S14_flagmap', 30, 0x6f775d57)
for tag, va, end, add_txt, target in [
    ('S14_wrap_a', 0x6f786380, 0x6f786399, 'add eax, 4', 0x6f780970),
    ('S14_wrap_b', 0x6f786340, 0x6f786359, 'add eax, 0x20', 0x6f780770),
    ('S14_wrap_c', 0x6f786360, 0x6f786379, 'add eax, 0x3c', 0x6f780870),
]:
    w = expect_pinned(va, tag, 10, end)
    expect_ins(w, w[4][0], add_txt, '%s_offset' % tag)
    expect_call(w, w[7][0], target, '%s_target' % tag)
    expect_ins(w, w[9][0], 'ret 0xc', '%s_ret_c' % tag)
# three isomorphic track-applier targets (body level left for a later cut; shape pins only)
for tag, va, end, ret_addr in [('S14_target_a', 0x6f780970, 0x6f780a64, 0x6f780a61),
                               ('S14_target_b', 0x6f780770, 0x6f780864, 0x6f780861),
                               ('S14_target_c', 0x6f780870, 0x6f780964, 0x6f780961)]:
    t = disasm(va)
    t_end = va + sum(i[1] for i in t)
    check('%s_extent' % tag, len(t) == 96 and t_end == end,
          'ins=%d end=0x%x' % (len(t), t_end))
    check('%s_single_ret' % tag, [i for i in t if i[2] == 'ret'] == [at(t, ret_addr)],
          [(hex(i[0]), i[3]) for i in t if i[2] == 'ret'])
    expect_ins(t, ret_addr, 'ret 0xc', '%s_ret_c' % tag)

# ----------------------------------------------------------- S15 error strings
check('S15_str_exceeds', cstr(0x6fa5d048) == b'Object "%s" has an ID (%d) that exceeds the number of objects (%d)\n',
      cstr(0x6fa5d048))
check('S15_str_duplicate', cstr(0x6fa5d08c) == b'Object "%s" has a duplicate object ID %d\n',
      cstr(0x6fa5d08c))

# ------------------------------------------------------------ S16 attach census
ATTACH_SITES = [0x6f775355, 0x6f775458, 0x6f7754cd, 0x6f77552e, 0x6f775598,
                0x6f7755f2, 0x6f775722, 0x6f775882, 0x6f7759c2]
hits = scan_rel32(0x6f775b60)
e8 = [f for (f, op) in hits if op == 'e8']
e9 = [f for (f, op) in hits if op == 'e9']
check('S16_attach_e8_x9', sorted(e8) == ATTACH_SITES, ['0x%x' % f for f in e8])
check('S16_attach_e9_x0', e9 == [], ['0x%x' % f for f in e9])
check('S16_attach_imm32_x0', scan_imm32(0x6f775b60) == [],
      ['0x%x' % a for a in scan_imm32(0x6f775b60)])
for tgt, site in [(0x6f786040, 0x6f775b84), (0x6f775d10, 0x6f775b99),
                  (0x6f786380, 0x6f775bbb), (0x6f786340, 0x6f775bcd),
                  (0x6f786360, 0x6f775be2)]:
    h = scan_rel32(tgt)
    check('S16_callee_e8_0x%x' % tgt, h == [(site, 'e8')],
          ['0x%x/%s' % x for x in h])
    check('S16_callee_imm32_0x%x' % tgt, scan_imm32(tgt) == [],
          ['0x%x' % a for a in scan_imm32(tgt)])
for tgt, sites in [(0x6f780970, [0x6f7850de, 0x6f785122, 0x6f7854c1, 0x6f786390]),
                   (0x6f780770, [0x6f7854d6, 0x6f786350]),
                   (0x6f780870, [0x6f7854eb, 0x6f786370])]:
    h = scan_rel32(tgt)
    check('S16_target_e8_0x%x' % tgt, sorted(f for (f, op) in h if op == 'e8') == sites
          and not [f for (f, op) in h if op == 'e9'], ['0x%x/%s' % x for x in h])

# ------------------------------------------------------- S17 attach boundaries
for name, a, b in [
    ('S17_pad_before_attach_3b', 0x6f775b5d, 0x6f775b60),
    ('S17_pad_after_attach_11b', 0x6f775bf5, 0x6f775c00),
    ('S17_pad_after_register_2b', 0x6f7860ae, 0x6f7860b0),
    ('S17_pad_after_wrap_a_7b', 0x6f786399, 0x6f7863a0),
    ('S17_pad_after_wrap_b_7b', 0x6f786359, 0x6f786360),
    ('S17_pad_after_wrap_c_7b', 0x6f786379, 0x6f786380),
    ('S17_pad_after_flagmap_9b', 0x6f775d57, 0x6f775d60),
]:
    expect_pad(name, a, b)

# --------------------------------------------------------------- summary
SUM.append('probe_render_mtx8_ev.py — RENDER-MTX8-EV 零桥探针（w44 第 134 轮）')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('storm sha256 ' + STORM_SHA)
SUM.append('S1-S8 resolve family x8 = slot append allocator 23insns each '
           '{count/base/stride}: atch 5c/58/e4 bone 4c/48/c8 pre2 6c/68/1a8 prem 64/60/188 '
           'evts 84/80/dc help 44/40/c4 lite 54/50/188 ribb 74/70/16c; '
           'count++ then slot=base+n*stride; slot==0 ret0; slot+ac=n; '
           'Storm!501(slot+58,rec,0x50); ret slot; no capacity gate')
SUM.append('S9 family scan head-signature exact 8 + tail-signature exact 8')
SUM.append('S10 census 8 targets e8x9 (0x6f785cb0 x2 @6f77543c/6f7754b0) e9x0 imm32x0')
SUM.append('S11 thunk 6f120634=jmp[6f94e680]=0x800001f5 Storm!501; neighbor 6f12062e='
           '[6f94e67c]=0x80000195 #405; Storm#501@1503a6c0 [6c0,80a) ret 0xc x6')
SUM.append('S12 cc pads x9 + e0303 neighbour FUN_6f785db0 11insns [db0,dd4) caller 6f7767ea')
SUM.append('S13 attach 6f775b60 61insns [6f775b60,6f775bf5) ret0x14 register->flagmap->'
           'gate[target+1c]->3 track mounts ret1')
SUM.append('S14 register 6f786040 48insns ret0xc x3 {count 2c, table 28, result+a8=id}; '
           'flagmap 6f775d10 30insns; wrappers 6f786380/340/360 10insns ret0xc -> '
           '6f780970(+4)/6f780770(+20)/6f780870(+3c); three targets 96insns ret0xc each')
SUM.append('S15 error strings: Object "%s" has an ID (%d) that exceeds the number of '
           'objects (%d) | Object "%s" has a duplicate object ID %d')
SUM.append('S16 census attach e8x9 e9x0 imm32x0; five callees e8x1 each imm32x0; '
           'three targets e8 {4,2,2} sites')
SUM.append('S17 cc pads x7 around attach and downstream')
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
