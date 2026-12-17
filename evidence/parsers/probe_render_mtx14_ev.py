#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx14_ev.py — RENDER-MTX14-EV 零桥探针（worldrender 台账 w44 第 139 轮）。

任务面＝第 138 轮（RENDER-MTX13-EV）沿留①「业务名域窗件」的第一可独立闭合子面（e0302 域件）：
第四资源装配步 FUN_6f785480 own-body 全形（五装配步中唯一未具名步）＋caller 站复核＋
doc 域头三件业务名（R138 沿留①点名的 0x1b5c／0xc7c 与 0x4548）＋CAnim 族分配标签带全谱与
分配器族 25 体↔类名 join。

关键定谳（登记面 docs/evidence/e0302.md 增补节）：
  - FUN_6f785480＝第四资源装配步（108 条 [0x6f785480,0x6f7855be)·ret 8·无 SEH·独立体）：
    (ecx=动画对象, edx=数据段, arg1=&doc 域头 0x1b58, arg2=旗 4|1)；数据段+0x38 带＝
    CAnimTransform 数组（分配器 0x6f787f70·标签 .?AUCAnimTransform@@·0x54 步·n×0x54+4）；
    逐记录（源步 0x48 @域头+8·目的步 0x54）三 call 同形 (ecx=动画对象, edx=数据段,
    栈 {旗, 目的轨记录, 源轨})；动画对象+0x88＝CAnimObjStatus 数组定容（reserve 变体
    0x6f786bc0·标签 .?AUCAnimObjStatus@@·0x28 步）。
  - doc 域头：0x1b58 {+4 计数 0x1b5c, +8 源基 0x1b60}＝CAnimTransform 源域；
    0xc78 {+4 byte 序列数 0xc7c, +8 序列记录源基 0xc80·0x8c 步}＝SEQS 域（e0306 L197 既有）；
    0x4544 {+4 计数 0x4548}＝相机域。谓词 0x6f776660 式④⑤⑥ 与 e0326 分类器式③④ 同域。
  - 绑定目标（＝数据段）偏移谱：+0x1c＝序列数（序列步 FUN_6f7852b0 站 0x6f7852e6 写）＝
    R133 事实 66「+0x1c 门」；+0x28＝CAnimObj 指针数组基（标签 .PAUCAnimObj@@）；+0x2c＝其计数。
  - 分配器族 [0x6f786d40,0x6f788210) 25 体连排·每体唯一分配标签；工厂 FUN_6f7855c0 槽位 join
    给出数据段 12 带／动画对象 10 带的源码级类名。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx14_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx14-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx14-ev/（gen_pin.py＋tpl_head.py／tpl_tail.py＋recon1–4.py）留盘不入仓。
钉值（PIN 全转录表／ALLOC／TAGS／TAGREFS／FAC）由 gen_pin.py 自字节派生，不手抄。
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
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx14-ev.txt')
DLLDIR = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone')
DLL = os.path.join(DLLDIR, 'Game.dll')
EXE = os.path.join(DLLDIR, 'War3.exe')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
EXE_SHA = '487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2'

PASS = []
FAILS = []
SUM = []

STEP4 = 0x6f785480       # 第四资源装配步（CAnimTransform 源域）
ALLOC_TF = 0x6f787f70    # CAnimTransform 数组分配器（R126「第 13 分配器·0x38 带分配器」）
RESERVE_OS = 0x6f786bc0  # CAnimObjStatus 数组 reserve 变体
SEQ = 0x6f7852b0         # 序列步（e0303 L286／e0306 L197 既档面·本刀仅钉域头相关站）
ORCH1 = 0x6f774930       # 动画对象装载编排体一（R129 事实 56）
ORCH2 = 0x6f774a60       # 动画对象装载编排体二（R129 事实 57）
FACTORY = 0x6f7855c0     # 克隆区段工厂（R119 事实㊶）
DSEG_CTOR = 0x6f781300   # 数据段 ctor（R119/R126 既档）
APPLY = (0x6f780970, 0x6f780770, 0x6f780870)   # 三轨施加目标（R134 事实 65／事实 69 三轨包装的被调）
STEPS = (0x6f7852b0, 0x6f775040, 0x6f775c00, 0x6f785480, 0x6f776790)   # 编排体二五资源装配步
BAND_LO, BAND_HI = 0x6fbb4b90, 0x6fbb519a      # CAnim 族分配标签串带（首串 CAnimObjBlendStatus…末串 TAllocatedHandleObjectLeaf<CAnimComplex_>）
CHAIN_LO, CHAIN_HI = 0x6f786d40, 0x6f788210    # 分配器族连排区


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


def cstr(va, maxlen=64):
    """NUL-terminated printable ASCII string at va; None if unmapped / not printable / shorter than 3."""
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            o = raw + (va - sva)
            e = DATA.index(b'\0', o)
            s = DATA[o:min(e, o + maxlen)]
            if len(s) >= 3 and all(0x20 <= c < 0x7f for c in s):
                return s.decode('ascii')
            return None
    return None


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


def listing(ins):
    return '\n'.join('0x%08x: %-20s %s %s' % (a, hx, m, o) for (a, sz, m, o, hx) in ins)


def extent(ins):
    return ins[-1][0] + ins[-1][1]


def pad_len(va, step):
    """length of the cc run starting at va (step=+1) or ending just before va (step=-1)."""
    k = 0
    while True:
        p = va + step * k if step > 0 else va - 1 - k
        if DATA[va2off(p)] != 0xCC:
            break
        k += 1
    return k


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


def expect_pinned(entry, name, n, end):
    ins = disasm(entry)
    e_end = extent(ins)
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
    """imm32 occurrences of target in .text/.rdata/.data as [(section, va), ..]."""
    out = []
    pat = struct.pack('<I', target)
    for name, buf, sva in (('text', TEXT, TEXT_VA), ('rdata', RDATA, RDATA_VA), ('data', DSEC, DSEC_VA)):
        j = buf.find(pat)
        while j >= 0:
            out.append((name, sva + j))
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


def calls_of(ins):
    """[(addr, target)] of direct E8 calls in the listing."""
    out = []
    for r in ins:
        if r[2] == 'call' and re.fullmatch(r'0x[0-9a-f]+', r[3]):
            out.append((r[0], int(r[3], 16)))
    return out


def idx_of(ins, addr):
    for k, r in enumerate(ins):
        if r[0] == addr:
            return k
    return -1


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


def detail(entry, nbytes=None):
    """capstone-detail decode of the body extent found by disasm() (or of exactly nbytes)."""
    size = nbytes if nbytes is not None else (extent(disasm(entry)) - entry)
    off = va2off(entry)
    return list(MD2.disasm(DATA[off:off + size], entry))


def elem_size(entry):
    """element size baked into an allocator body: the imm loaded into edx right before `mul edx`."""
    d = detail(entry)
    last_edx_imm = None
    for i in d:
        if i.mnemonic == 'mov' and len(i.operands) == 2 and i.operands[0].type == x86.X86_OP_REG \
                and i.operands[0].reg == x86.X86_REG_EDX and i.operands[1].type == x86.X86_OP_IMM:
            last_edx_imm = i.operands[1].imm
        elif i.mnemonic == 'mul' and i.op_str == 'edx':
            return last_edx_imm
    return None


def tag_imm_sites(lo, hi):
    """[(va_of_imm32, tag_va, text)] of imm32 operands inside [lo, hi) that point at a mangled
    allocation-tag string ('.?A..' / '.PAU..') in the .data tag band neighbourhood."""
    out = []
    for i in MD2.disasm(DATA[va2off(lo):va2off(hi)], lo):
        for op in i.operands:
            if op.type == x86.X86_OP_IMM:
                va = op.imm & 0xffffffff
                if 0x6fb70000 <= va < 0x6fbc0000:
                    s = cstr(va, 80)
                    if s and (s.startswith('.?AU') or s.startswith('.?AV') or s.startswith('.PAU')):
                        site = i.address + i.size - 4
                        out.append((site, va, s))
    return out


def chain(start, stop):
    """consecutive `55 8b ec` bodies from start up to stop: [(entry, end, n_ins, ret_op, pad)]."""
    out = []
    pc = start
    while pc < stop:
        if rd(pc, 3) != b'\x55\x8b\xec':
            break
        ins = disasm(pc)
        end = extent(ins)
        out.append((pc, end, len(ins), ins[-1][3], pad_len(end, +1)))
        pc = end + out[-1][4]
    return out


def strings_in(lo, hi):
    """[(va, text)] of NUL-terminated printable strings (len >= 3) inside [lo, hi)."""
    blob = rd(lo, hi - lo)
    out = []
    k = 0
    while k < len(blob):
        if 0x20 <= blob[k] < 0x7f:
            e = k
            while e < len(blob) and 0x20 <= blob[e] < 0x7f:
                e += 1
            if e < len(blob) and blob[e] == 0 and e - k >= 3:
                out.append((lo + k, blob[k:e].decode('ascii')))
            k = e + 1
        else:
            k += 1
    return out
# ---- helpers end ----

# ---- generated pins begin ----
PIN = {
    0x6f785480: '0x6f785480: 55                   push ebp\n0x6f785481: 8bec                 mov ebp, esp\n0x6f785483: 83ec08               sub esp, 8\n0x6f785486: 53                   push ebx\n0x6f785487: 56                   push esi\n0x6f785488: 57                   push edi\n0x6f785489: 8b7d08               mov edi, dword ptr [ebp + 8]\n0x6f78548c: 8bc2                 mov eax, edx\n0x6f78548e: 8bd9                 mov ebx, ecx\n0x6f785490: 8945fc               mov dword ptr [ebp - 4], eax\n0x6f785493: 8b7704               mov esi, dword ptr [edi + 4]\n0x6f785496: 8d7838               lea edi, [eax + 0x38]\n0x6f785499: 56                   push esi\n0x6f78549a: 8bcf                 mov ecx, edi\n0x6f78549c: e8cf2a0000           call 0x6f787f70\n0x6f7854a1: 8b4508               mov eax, dword ptr [ebp + 8]\n0x6f7854a4: 897704               mov dword ptr [edi + 4], esi\n0x6f7854a7: 8b3f                 mov edi, dword ptr [edi]\n0x6f7854a9: 8b7008               mov esi, dword ptr [eax + 8]\n0x6f7854ac: 8b4004               mov eax, dword ptr [eax + 4]\n0x6f7854af: 85c0                 test eax, eax\n0x6f7854b1: 744a                 je 0x6f7854fd\n0x6f7854b3: ff750c               push dword ptr [ebp + 0xc]\n0x6f7854b6: 8b55fc               mov edx, dword ptr [ebp - 4]\n0x6f7854b9: 48                   dec eax\n0x6f7854ba: 57                   push edi\n0x6f7854bb: 56                   push esi\n0x6f7854bc: 8bcb                 mov ecx, ebx\n0x6f7854be: 8945f8               mov dword ptr [ebp - 8], eax\n0x6f7854c1: e8aab4ffff           call 0x6f780970\n0x6f7854c6: ff750c               push dword ptr [ebp + 0xc]\n0x6f7854c9: 8b55fc               mov edx, dword ptr [ebp - 4]\n0x6f7854cc: 8d471c               lea eax, [edi + 0x1c]\n0x6f7854cf: 50                   push eax\n0x6f7854d0: 8d4618               lea eax, [esi + 0x18]\n0x6f7854d3: 8bcb                 mov ecx, ebx\n0x6f7854d5: 50                   push eax\n0x6f7854d6: e895b2ffff           call 0x6f780770\n0x6f7854db: ff750c               push dword ptr [ebp + 0xc]\n0x6f7854de: 8b55fc               mov edx, dword ptr [ebp - 4]\n0x6f7854e1: 8d4738               lea eax, [edi + 0x38]\n0x6f7854e4: 50                   push eax\n0x6f7854e5: 8d4630               lea eax, [esi + 0x30]\n0x6f7854e8: 8bcb                 mov ecx, ebx\n0x6f7854ea: 50                   push eax\n0x6f7854eb: e880b3ffff           call 0x6f780870\n0x6f7854f0: 8b45f8               mov eax, dword ptr [ebp - 8]\n0x6f7854f3: 83c754               add edi, 0x54\n0x6f7854f6: 83c648               add esi, 0x48\n0x6f7854f9: 85c0                 test eax, eax\n0x6f7854fb: 75b6                 jne 0x6f7854b3\n0x6f7854fd: 8b7d08               mov edi, dword ptr [ebp + 8]\n0x6f785500: 8db388000000         lea esi, [ebx + 0x88]\n0x6f785506: 8b7f04               mov edi, dword ptr [edi + 4]\n0x6f785509: 3b7e04               cmp edi, dword ptr [esi + 4]\n0x6f78550c: 0f84a3000000         je 0x6f7855b5\n0x6f785512: 85ff                 test edi, edi\n0x6f785514: 7532                 jne 0x6f785548\n0x6f785516: 8b4608               mov eax, dword ptr [esi + 8]\n0x6f785519: 85c0                 test eax, eax\n0x6f78551b: 740e                 je 0x6f78552b\n0x6f78551d: 57                   push edi\n0x6f78551e: 6afe                 push -2\n0x6f785520: 689c4dbb6f           push 0x6fbb4d9c\n0x6f785525: 50                   push eax\n0x6f785526: e8a3b099ff           call 0x6f1205ce\n0x6f78552b: 5f                   pop edi\n0x6f78552c: c70600000000         mov dword ptr [esi], 0\n0x6f785532: c7460400000000       mov dword ptr [esi + 4], 0\n0x6f785539: c7460800000000       mov dword ptr [esi + 8], 0\n0x6f785540: 5e                   pop esi\n0x6f785541: 5b                   pop ebx\n0x6f785542: 8be5                 mov esp, ebp\n0x6f785544: 5d                   pop ebp\n0x6f785545: c20800               ret 8\n0x6f785548: 57                   push edi\n0x6f785549: 8bce                 mov ecx, esi\n0x6f78554b: e870160000           call 0x6f786bc0\n0x6f785550: 8b4604               mov eax, dword ptr [esi + 4]\n0x6f785553: 3bc7                 cmp eax, edi\n0x6f785555: 735b                 jae 0x6f7855b2\n0x6f785557: 8d0c80               lea ecx, [eax + eax*4]\n0x6f78555a: 8bd7                 mov edx, edi\n0x6f78555c: c1e103               shl ecx, 3\n0x6f78555f: 2bd0                 sub edx, eax\n0x6f785561: 8b4608               mov eax, dword ptr [esi + 8]\n0x6f785564: 03c1                 add eax, ecx\n0x6f785566: 7444                 je 0x6f7855ac\n0x6f785568: c70000000000         mov dword ptr [eax], 0\n0x6f78556e: c7400400000000       mov dword ptr [eax + 4], 0\n0x6f785575: c7400800000000       mov dword ptr [eax + 8], 0\n0x6f78557c: c7400c00000000       mov dword ptr [eax + 0xc], 0\n0x6f785583: c7401000000000       mov dword ptr [eax + 0x10], 0\n0x6f78558a: c7401400000000       mov dword ptr [eax + 0x14], 0\n0x6f785591: c7401800000000       mov dword ptr [eax + 0x18], 0\n0x6f785598: c7401c00000000       mov dword ptr [eax + 0x1c], 0\n0x6f78559f: c7402000000000       mov dword ptr [eax + 0x20], 0\n0x6f7855a6: 66c740240000         mov word ptr [eax + 0x24], 0\n0x6f7855ac: 83c128               add ecx, 0x28\n0x6f7855af: 4a                   dec edx\n0x6f7855b0: 75af                 jne 0x6f785561\n0x6f7855b2: 897e04               mov dword ptr [esi + 4], edi\n0x6f7855b5: 5f                   pop edi\n0x6f7855b6: 5e                   pop esi\n0x6f7855b7: 5b                   pop ebx\n0x6f7855b8: 8be5                 mov esp, ebp\n0x6f7855ba: 5d                   pop ebp\n0x6f7855bb: c20800               ret 8',
    0x6f787f70: '0x6f787f70: 55                   push ebp\n0x6f787f71: 8bec                 mov ebp, esp\n0x6f787f73: 6aff                 push -1\n0x6f787f75: 68d350936f           push 0x6f9350d3\n0x6f787f7a: 64a100000000         mov eax, dword ptr fs:[0]\n0x6f787f80: 50                   push eax\n0x6f787f81: 51                   push ecx\n0x6f787f82: 53                   push ebx\n0x6f787f83: 56                   push esi\n0x6f787f84: 57                   push edi\n0x6f787f85: a174a7b66f           mov eax, dword ptr [0x6fb6a774]\n0x6f787f8a: 33c5                 xor eax, ebp\n0x6f787f8c: 50                   push eax\n0x6f787f8d: 8d45f4               lea eax, [ebp - 0xc]\n0x6f787f90: 64a300000000         mov dword ptr fs:[0], eax\n0x6f787f96: 8bf9                 mov edi, ecx\n0x6f787f98: 8b07                 mov eax, dword ptr [edi]\n0x6f787f9a: 85c0                 test eax, eax\n0x6f787f9c: 7426                 je 0x6f787fc4\n0x6f787f9e: 68b03d786f           push 0x6f783db0\n0x6f787fa3: ff70fc               push dword ptr [eax - 4]\n0x6f787fa6: 8d70fc               lea esi, [eax - 4]\n0x6f787fa9: 6a54                 push 0x54\n0x6f787fab: 50                   push eax\n0x6f787fac: e8659bfeff           call 0x6f771b16\n0x6f787fb1: 85f6                 test esi, esi\n0x6f787fb3: 740f                 je 0x6f787fc4\n0x6f787fb5: 6a00                 push 0\n0x6f787fb7: 6aff                 push -1\n0x6f787fb9: 68dc65956f           push 0x6f9565dc\n0x6f787fbe: 56                   push esi\n0x6f787fbf: e80a8699ff           call 0x6f1205ce\n0x6f787fc4: 8b7508               mov esi, dword ptr [ebp + 8]\n0x6f787fc7: 85f6                 test esi, esi\n0x6f787fc9: 7516                 jne 0x6f787fe1\n0x6f787fcb: 8937                 mov dword ptr [edi], esi\n0x6f787fcd: 8b4df4               mov ecx, dword ptr [ebp - 0xc]\n0x6f787fd0: 64890d00000000       mov dword ptr fs:[0], ecx\n0x6f787fd7: 59                   pop ecx\n0x6f787fd8: 5f                   pop edi\n0x6f787fd9: 5e                   pop esi\n0x6f787fda: 5b                   pop ebx\n0x6f787fdb: 8be5                 mov esp, ebp\n0x6f787fdd: 5d                   pop ebp\n0x6f787fde: c20400               ret 4\n0x6f787fe1: 33c9                 xor ecx, ecx\n0x6f787fe3: c74508d44dbb6f       mov dword ptr [ebp + 8], 0x6fbb4dd4\n0x6f787fea: 8bc6                 mov eax, esi\n0x6f787fec: ba54000000           mov edx, 0x54\n0x6f787ff1: f7e2                 mul edx\n0x6f787ff3: 6a00                 push 0\n0x6f787ff5: 6afe                 push -2\n0x6f787ff7: 0f90c1               seto cl\n0x6f787ffa: f7d9                 neg ecx\n0x6f787ffc: 0bc8                 or ecx, eax\n0x6f787ffe: 33c0                 xor eax, eax\n0x6f788000: 83c104               add ecx, 4\n0x6f788003: 68d44dbb6f           push 0x6fbb4dd4\n0x6f788008: 0f92c0               setb al\n0x6f78800b: f7d8                 neg eax\n0x6f78800d: 0bc1                 or eax, ecx\n0x6f78800f: 50                   push eax\n0x6f788010: e8138699ff           call 0x6f120628\n0x6f788015: 8945f0               mov dword ptr [ebp - 0x10], eax\n0x6f788018: c745fc00000000       mov dword ptr [ebp - 4], 0\n0x6f78801f: 85c0                 test eax, eax\n0x6f788021: 741a                 je 0x6f78803d\n0x6f788023: 68b03d786f           push 0x6f783db0\n0x6f788028: 681023786f           push 0x6f782310\n0x6f78802d: 56                   push esi\n0x6f78802e: 8d5804               lea ebx, [eax + 4]\n0x6f788031: 8930                 mov dword ptr [eax], esi\n0x6f788033: 6a54                 push 0x54\n0x6f788035: 53                   push ebx\n0x6f788036: e8799afeff           call 0x6f771ab4\n0x6f78803b: eb02                 jmp 0x6f78803f\n0x6f78803d: 33db                 xor ebx, ebx\n0x6f78803f: 891f                 mov dword ptr [edi], ebx\n0x6f788041: 8b4df4               mov ecx, dword ptr [ebp - 0xc]\n0x6f788044: 64890d00000000       mov dword ptr fs:[0], ecx\n0x6f78804b: 59                   pop ecx\n0x6f78804c: 5f                   pop edi\n0x6f78804d: 5e                   pop esi\n0x6f78804e: 5b                   pop ebx\n0x6f78804f: 8be5                 mov esp, ebp\n0x6f788051: 5d                   pop ebp\n0x6f788052: c20400               ret 4',
    0x6f786bc0: '0x6f786bc0: 55                   push ebp\n0x6f786bc1: 8bec                 mov ebp, esp\n0x6f786bc3: 51                   push ecx\n0x6f786bc4: 53                   push ebx\n0x6f786bc5: 8b5d08               mov ebx, dword ptr [ebp + 8]\n0x6f786bc8: 56                   push esi\n0x6f786bc9: 57                   push edi\n0x6f786bca: 6a10                 push 0x10\n0x6f786bcc: 6afe                 push -2\n0x6f786bce: 8bf9                 mov edi, ecx\n0x6f786bd0: 8d049b               lea eax, [ebx + ebx*4]\n0x6f786bd3: c1e003               shl eax, 3\n0x6f786bd6: 689c4dbb6f           push 0x6fbb4d9c\n0x6f786bdb: 50                   push eax\n0x6f786bdc: 8b7708               mov esi, dword ptr [edi + 8]\n0x6f786bdf: 56                   push esi\n0x6f786be0: 8975fc               mov dword ptr [ebp - 4], esi\n0x6f786be3: 891f                 mov dword ptr [edi], ebx\n0x6f786be5: 894508               mov dword ptr [ebp + 8], eax\n0x6f786be8: e8419a99ff           call 0x6f12062e\n0x6f786bed: 894708               mov dword ptr [edi + 8], eax\n0x6f786bf0: 85c0                 test eax, eax\n0x6f786bf2: 0f8591000000         jne 0x6f786c89\n0x6f786bf8: 50                   push eax\n0x6f786bf9: 6afe                 push -2\n0x6f786bfb: 689c4dbb6f           push 0x6fbb4d9c\n0x6f786c00: ff7508               push dword ptr [ebp + 8]\n0x6f786c03: e8209a99ff           call 0x6f120628\n0x6f786c08: 894708               mov dword ptr [edi + 8], eax\n0x6f786c0b: 85f6                 test esi, esi\n0x6f786c0d: 747a                 je 0x6f786c89\n0x6f786c0f: 8b7704               mov esi, dword ptr [edi + 4]\n0x6f786c12: 3bde                 cmp ebx, esi\n0x6f786c14: 0f42f3               cmovb esi, ebx\n0x6f786c17: 85f6                 test esi, esi\n0x6f786c19: 745d                 je 0x6f786c78\n0x6f786c1b: 8b4dfc               mov ecx, dword ptr [ebp - 4]\n0x6f786c1e: bbecffffff           mov ebx, 0xffffffec\n0x6f786c23: 2bd9                 sub ebx, ecx\n0x6f786c25: 8d4114               lea eax, [ecx + 0x14]\n0x6f786c28: 8d1403               lea edx, [ebx + eax]\n0x6f786c2b: 035708               add edx, dword ptr [edi + 8]\n0x6f786c2e: 7442                 je 0x6f786c72\n0x6f786c30: 8b48ec               mov ecx, dword ptr [eax - 0x14]\n0x6f786c33: 890a                 mov dword ptr [edx], ecx\n0x6f786c35: 8b48f0               mov ecx, dword ptr [eax - 0x10]\n0x6f786c38: 894a04               mov dword ptr [edx + 4], ecx\n0x6f786c3b: 8b48f4               mov ecx, dword ptr [eax - 0xc]\n0x6f786c3e: 894a08               mov dword ptr [edx + 8], ecx\n0x6f786c41: 8b48f8               mov ecx, dword ptr [eax - 8]\n0x6f786c44: 894a0c               mov dword ptr [edx + 0xc], ecx\n0x6f786c47: 8b48fc               mov ecx, dword ptr [eax - 4]\n0x6f786c4a: 894a10               mov dword ptr [edx + 0x10], ecx\n0x6f786c4d: 8b08                 mov ecx, dword ptr [eax]\n0x6f786c4f: 894a14               mov dword ptr [edx + 0x14], ecx\n0x6f786c52: 8b4804               mov ecx, dword ptr [eax + 4]\n0x6f786c55: 894a18               mov dword ptr [edx + 0x18], ecx\n0x6f786c58: 8b4808               mov ecx, dword ptr [eax + 8]\n0x6f786c5b: 894a1c               mov dword ptr [edx + 0x1c], ecx\n0x6f786c5e: 8b480c               mov ecx, dword ptr [eax + 0xc]\n0x6f786c61: 894a20               mov dword ptr [edx + 0x20], ecx\n0x6f786c64: 0fb64810             movzx ecx, byte ptr [eax + 0x10]\n0x6f786c68: 884a24               mov byte ptr [edx + 0x24], cl\n0x6f786c6b: 0fb64811             movzx ecx, byte ptr [eax + 0x11]\n0x6f786c6f: 884a25               mov byte ptr [edx + 0x25], cl\n0x6f786c72: 83c028               add eax, 0x28\n0x6f786c75: 4e                   dec esi\n0x6f786c76: 75b0                 jne 0x6f786c28\n0x6f786c78: 6a00                 push 0\n0x6f786c7a: 6afe                 push -2\n0x6f786c7c: 689c4dbb6f           push 0x6fbb4d9c\n0x6f786c81: ff75fc               push dword ptr [ebp - 4]\n0x6f786c84: e8459999ff           call 0x6f1205ce\n0x6f786c89: 5f                   pop edi\n0x6f786c8a: 5e                   pop esi\n0x6f786c8b: 5b                   pop ebx\n0x6f786c8c: 8be5                 mov esp, ebp\n0x6f786c8e: 5d                   pop ebp\n0x6f786c8f: c20400               ret 4',
}
# 分配器族连排区 [0x6f786d40, 0x6f788210)：entry → (end, n_ins, ret_op, pad, tag_va, tag_imm_sites, elem_size)
ALLOC = {
    0x6f786d40: (0x6f786e2b, 87, '4', 5, 0x6fbb4e10, [1870163385, 1870163415], 0xc8),
    0x6f786e30: (0x6f786f1b, 87, '4', 5, 0x6fbb4ee4, [1870163625, 1870163655], 0xdc),
    0x6f786f20: (0x6f786ff7, 68, '4', 9, 0x6fbb5094, [1870163808], 0x38),
    0x6f787000: (0x6f7870eb, 87, '4', 5, 0x6fbb4ea4, [1870164089, 1870164119], 0x1a8),
    0x6f7870f0: (0x6f787176, 59, '4', 10, 0x6fbb5048, [1870164272], 0x8c),
    0x6f787180: (0x6f78726b, 87, '4', 5, 0x6fbb4e84, [1870164473, 1870164503], 0x188),
    0x6f787270: (0x6f7872f3, 59, '4', 13, 0x6fbb5024, [1870164656], 0x80),
    0x6f787300: (0x6f7873eb, 87, '4', 5, 0x6fbb4df4, [1870164857, 1870164887], 0xdc),
    0x6f7873f0: (0x6f7874e7, 73, '4', 9, 0x6fbb50b8, [1870165040], 0x40),
    0x6f7874f0: (0x6f7875d5, 87, '4', 11, 0x6fbb4f80, [1870165350, 1870165380], 0x1c),
    0x6f7875e0: (0x6f787671, 58, '4', 15, 0x6fbb50fc, [1870165536], 0x10),
    0x6f787680: (0x6f787765, 87, '4', 11, 0x6fbb4f40, [1870165750, 1870165780], 0x3c),
    0x6f787770: (0x6f787816, 61, '4', 10, 0x6fbb4fb8, [1870165936], 0x1c),
    0x6f787820: (0x6f7878b1, 58, '4', 15, 0x6fbb50dc, [1870166112], 0x10),
    0x6f7878c0: (0x6f7879ab, 87, '4', 5, 0x6fbb4e2c, [1870166329, 1870166359], 0x188),
    0x6f7879b0: (0x6f787a33, 59, '4', 13, 0x6fbb5000, [1870166512], 0x7c),
    0x6f787a40: (0x6f787b25, 87, '4', 11, 0x6fbb4f5c, [1870166710, 1870166740], 0x20),
    0x6f787b30: (0x6f787c1b, 87, '4', 5, 0x6fbb4e68, [1870166953, 1870166983], 0xe4),
    0x6f787c20: (0x6f787cf9, 68, '4', 7, 0x6fbb4fdc, [1870167136], 0x38),
    0x6f787d00: (0x6f787deb, 87, '4', 5, 0x6fbb4dbc, [1870167417, 1870167447], 0xc4),
    0x6f787df0: (0x6f787edb, 87, '4', 5, 0x6fbb4ec4, [1870167657, 1870167687], 0x16c),
    0x6f787ee0: (0x6f787f63, 59, '4', 13, 0x6fbb5070, [1870167840], 0x74),
    0x6f787f70: (0x6f788055, 87, '4', 11, 0x6fbb4dd4, [1870168038, 1870168068], 0x54),
    0x6f788060: (0x6f7880e5, 56, '4', 11, 0x6fbb4fa0, [1870168224], 0x10),
    0x6f7880f0: (0x6f788202, 71, '4', 14, 0x6fb7f914, [1870168368], 0x8c),
}
TAGS = [
    (0x6fbb4b90, '.?AUCAnimObjBlendStatus@@'),
    (0x6fbb4bb4, '.?AUCAnim@@'),
    (0x6fbb4bc8, '.?AVCAnimData@@'),
    (0x6fbb4be0, '.?AUCAnimComplex_@@'),
    (0x6fbb4bfc, '.?AUANIMHASH@@'),
    (0x6fbb4c14, '.?AV?$TSExplicitList@UANIMHASH@@$0?CCCCCCCD@@@'),
    (0x6fbb4c4c, '.?AV?$TSHashTable@UANIMHASH@@VHASHKEY_STRI@@@@'),
    (0x6fbb4c84, '.?AUCAnimNameHash@@'),
    (0x6fbb4ca0, '.?AUCVariations@@'),
    (0x6fbb4cbc, '.?AV?$TSGrowableArray@E@@'),
    (0x6fbb4ce0, '.?AV?$TSExplicitList@UCAnimNameHash@@$0?CCCCCCCD@@@'),
    (0x6fbb4d20, '.?AV?$TSHashTable@UCAnimNameHash@@VHASHKEY_CONSTSTRI@@@@'),
    (0x6fbb4d64, '.PAUCAnimObj@@'),
    (0x6fbb4d7c, '.PAUCAnimObjStatus@@'),
    (0x6fbb4d9c, '.?AUCAnimObjStatus@@'),
    (0x6fbb4dbc, '.?AUCAnimObj@@'),
    (0x6fbb4dd4, '.?AUCAnimTransform@@'),
    (0x6fbb4df4, '.?AUCAnimEventObj@@'),
    (0x6fbb4e10, '.?AUCAnimBoneObj@@'),
    (0x6fbb4e2c, '.?AUCAnimLightObj@@'),
    (0x6fbb4e48, '.?AUCAnimVisibleObj@@'),
    (0x6fbb4e68, '.?AUCAnimModelObj@@'),
    (0x6fbb4e84, '.?AUCAnimEmitterObj@@'),
    (0x6fbb4ea4, '.?AUCAnimEmitter2Obj@@'),
    (0x6fbb4ec4, '.?AUCAnimRibbonObj@@'),
    (0x6fbb4ee4, '.?AUCAnimCameraObj@@'),
    (0x6fbb4f04, '.?AV?$TAllocatedHandleObject@VCAnimData@@$0IA@@@'),
    (0x6fbb4f40, '.?AUCAnimGeoset@@'),
    (0x6fbb4f5c, '.?AUCAnimMaterialLayer@@'),
    (0x6fbb4f80, '.?AUCAnimFlipbookObj@@'),
    (0x6fbb4fa0, '.?AUCSeqInfo@@'),
    (0x6fbb4fb8, '.?AUCAnimGeosetObjStatus@@'),
    (0x6fbb4fdc, '.?AUCAnimModelObjStatus@@'),
    (0x6fbb5000, '.?AUCAnimLightObjStatus@@'),
    (0x6fbb5024, '.?AUCAnimEmitterObjStatus@@'),
    (0x6fbb5048, '.?AUCAnimEmitter2ObjStatus@@'),
    (0x6fbb5070, '.?AUCAnimRibbonObjStatus@@'),
    (0x6fbb5094, '.?AUCAnimCameraObjStatus@@'),
    (0x6fbb50b8, '.?AUCAnimEventObjStatus@@'),
    (0x6fbb50dc, '.?AUCAnimLayerStatus@@'),
    (0x6fbb50fc, '.?AUCAnimFlipbookStatus@@'),
    (0x6fbb5120, '.?AV?$TAllocatedHandleObjectLeaf@UCAnim@@$0EA@@@'),
    (0x6fbb5160, '.?AV?$TAllocatedHandleObjectLeaf@UCAnimComplex_@@$0CAA@@@'),
]
TAGREFS = {  # tag_va → (imm32 sites in .text, imm32 sites elsewhere)
    0x6fbb4b90: ([1870087036, 1870088210, 1870090447, 1870096529, 1870097366, 1870097396, 1870097500, 1870098174, 1870101421, 1870147523, 1870162494, 1870170012], []),
    0x6fbb4bb4: ([1870090590], []),
    0x6fbb4bc8: ([1870090542], []),
    0x6fbb4be0: ([1870090638], []),
    0x6fbb4bfc: ([1870093049, 1870095525, 1870095587, 1870096948], []),
    0x6fbb4c14: ([1870087166, 1870096545, 1870097634, 1870097663, 1870097820], []),
    0x6fbb4c4c: ([], []),
    0x6fbb4c84: ([1870105179, 1870106288, 1870106323, 1870107460], []),
    0x6fbb4ca0: ([1870109190, 1870109220], []),
    0x6fbb4cbc: ([1870099682, 1870106993, 1870108560, 1870108589, 1870108816, 1870110789], []),
    0x6fbb4ce0: ([1870099598, 1870106977, 1870108258, 1870108287, 1870108444], []),
    0x6fbb4d20: ([], []),
    0x6fbb4d64: ([1870146476, 1870146572, 1870146834, 1870147648, 1870149178, 1870149659, 1870149761, 1870150427, 1870150593, 1870150642, 1870151068, 1870153414, 1870154662, 1870157470, 1870158272, 1870161745, 1870162615, 1870162642, 1870162704, 1870163244, 1870170371], []),
    0x6fbb4d7c: ([1870146508, 1870146743, 1870155122, 1870157978, 1870158526, 1870160911, 1870161761, 1870162427, 1870162759, 1870162786, 1870162848, 1870169900, 1870170846], []),
    0x6fbb4d9c: ([1870146540, 1870146699, 1870146721, 1870147408, 1870155186, 1870157089, 1870160959, 1870161777, 1870162558, 1870162903, 1870162940, 1870163069, 1870170160, 1870170946], []),
    0x6fbb4dbc: ([1870167417, 1870167447], []),
    0x6fbb4dd4: ([1870168038, 1870168068], []),
    0x6fbb4df4: ([1870164857, 1870164887], []),
    0x6fbb4e10: ([1870163385, 1870163415], []),
    0x6fbb4e2c: ([1870166329, 1870166359], []),
    0x6fbb4e48: ([], []),
    0x6fbb4e68: ([1870166953, 1870166983], []),
    0x6fbb4e84: ([1870164473, 1870164503], []),
    0x6fbb4ea4: ([1870164089, 1870164119], []),
    0x6fbb4ec4: ([1870167657, 1870167687], []),
    0x6fbb4ee4: ([1870163625, 1870163655], []),
    0x6fbb4f04: ([], []),
    0x6fbb4f40: ([1870165750, 1870165780], []),
    0x6fbb4f5c: ([1870166710, 1870166740], []),
    0x6fbb4f80: ([1870165350, 1870165380], []),
    0x6fbb4fa0: ([1870168224], []),
    0x6fbb4fb8: ([1870165936], []),
    0x6fbb4fdc: ([1870167136], []),
    0x6fbb5000: ([1870166512], []),
    0x6fbb5024: ([1870164656], []),
    0x6fbb5048: ([1870164272], []),
    0x6fbb5070: ([1870167840], []),
    0x6fbb5094: ([1870163808], []),
    0x6fbb50b8: ([1870165040], []),
    0x6fbb50dc: ([1870166112], []),
    0x6fbb50fc: ([1870165536], []),
    0x6fbb5120: ([], []),
    0x6fbb5160: ([], []),
}
# 工厂 FUN_6f7855c0 槽位 join：(被调分配器, E8 站, lea ecx 槽表达式, 栈计数实参, 调后计数写站或 None)
FAC = [
    (0x6f787d00, 0x6f785602, '[esi + 0x40]', 'dword ptr [edi]', None),
    (0x6f786d40, 0x6f78560d, '[esi + 0x48]', 'dword ptr [edi + 0xc]', None),
    (0x6f7878c0, 0x6f785618, '[esi + 0x50]', 'dword ptr [edi + 4]', None),
    (0x6f787b30, 0x6f785623, '[esi + 0x58]', 'dword ptr [edi + 8]', None),
    (0x6f787180, 0x6f78562e, '[esi + 0x60]', 'dword ptr [edi + 0x10]', None),
    (0x6f787000, 0x6f785639, '[esi + 0x68]', 'dword ptr [edi + 0x14]', None),
    (0x6f787df0, 0x6f785644, '[esi + 0x70]', 'dword ptr [edi + 0x18]', None),
    (0x6f787300, 0x6f785652, '[esi + 0x80]', 'dword ptr [edi + 0x1c]', None),
    (0x6f787680, 0x6f7856ca, '[esi + 0x30]', 'edi', None),
    (0x6f786e30, 0x6f7856ed, '[esi + 0x78]', 'dword ptr [ebp + 8]', None),
    (0x6f787a40, 0x6f7856fb, '[esi + 0x88]', 'dword ptr [ebp + 0xc]', None),
    (0x6f7874f0, 0x6f785709, '[esi + 0x90]', 'dword ptr [ebp + 0x10]', None),
    (0x6f7879b0, 0x6f7857a5, '[edi + 0x80]', 'ebx', (1870157747, 'dword ptr [edi + 0x84], ebx')),
    (0x6f787270, 0x6f7857bd, '[edi + 0x94]', 'ebx', (1870157771, 'dword ptr [edi + 0x98], ebx')),
    (0x6f7870f0, 0x6f7857d5, '[edi + 0x9c]', 'ebx', (1870157795, 'dword ptr [edi + 0xa0], ebx')),
    (0x6f787ee0, 0x6f7857ed, '[edi + 0xa4]', 'ebx', (1870157819, 'dword ptr [edi + 0xa8], ebx')),
    (0x6f7873f0, 0x6f785805, '[edi + 0xb4]', 'ebx', (1870157837, 'dword ptr [edi + 0xb8], ebx')),
    (0x6f786f20, 0x6f78581b, '[ebx + 0xac]', 'dword ptr [ebp + 8]', (1870157868, 'dword ptr [ebx + 0xb0], eax')),
    (0x6f787820, 0x6f785832, '[ebx + 0xbc]', 'dword ptr [ebp + 0xc]', (1870157891, 'dword ptr [ebx + 0xc0], eax')),
    (0x6f7875e0, 0x6f785849, '[ebx + 0xc4]', 'dword ptr [ebp + 0x10]', (1870157911, 'dword ptr [ebx + 0xc8], eax')),
    (0x6f787c20, 0x6f785879, '[edi + 0x78]', 'ebx', (1870157950, 'dword ptr [edi + 0x7c], ebx')),
    (0x6f787770, 0x6f7858d0, '[ebx + 0x34]', 'dword ptr [ebp - 0xc]', (1870158047, 'dword ptr [ebx + 0x38], eax')),
]
# ---- generated pins end ----

#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# ============================================================ checks
# ---- S0 目标身份（只读文件字节；不启动任何进程）----
check('S0_dll_sha256', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha256', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))


def prev_lea_before(ins, call_addr):
    """op_str of the nearest backward `lea ecx, [..]` before call_addr (not crossing a call); None if none."""
    k = idx_of(ins, call_addr) - 1
    while k >= 0:
        r = ins[k]
        if r[2] == 'call':
            break
        if r[2] == 'lea' and r[3].startswith('ecx, '):
            return r[3]
        k -= 1
    return None


def prev_push_before(ins, call_addr):
    """op_str of the nearest backward `push` before call_addr (not crossing a call); None if none."""
    k = idx_of(ins, call_addr) - 1
    while k >= 0:
        r = ins[k]
        if r[2] == 'call':
            break
        if r[2] == 'push':
            return r[3]
        k -= 1
    return None

# ---- S1 第四资源装配步 FUN_6f785480 own-body 全形 ----
S4 = expect_pinned(STEP4, 'S1_step4', 108, 0x6f7855be)
check('S1_pad_pre_zero', pad_len(STEP4, -1) == 0, pad_len(STEP4, -1))
check('S1_pad_post', pad_len(0x6f7855be, +1) == 2, pad_len(0x6f7855be, +1))
expect_ins(S4, 0x6f785489, 'mov edi, dword ptr [ebp + 8]', 'S1_arg1_edi')
expect_ins(S4, 0x6f78548c, 'mov eax, edx', 'S1_ds_eax')
expect_ins(S4, 0x6f78548e, 'mov ebx, ecx', 'S1_anim_ebx')
expect_ins(S4, 0x6f785490, 'mov dword ptr [ebp - 4], eax', 'S1_ds_save')
expect_ins(S4, 0x6f785493, 'mov esi, dword ptr [edi + 4]', 'S1_count_1b5c')
expect_ins(S4, 0x6f785496, 'lea edi, [eax + 0x38]', 'S1_bandhead_ds38')
expect_ins(S4, 0x6f78549a, 'mov ecx, edi', 'S1_alloc_this')
expect_call(S4, 0x6f78549c, ALLOC_TF, 'S1_alloc_call')
expect_ins(S4, 0x6f7854a4, 'mov dword ptr [edi + 4], esi', 'S1_band_count_store')
expect_ins(S4, 0x6f7854a7, 'mov edi, dword ptr [edi]', 'S1_band_base')
expect_ins(S4, 0x6f7854a9, 'mov esi, dword ptr [eax + 8]', 'S1_srcbase_1b60')
expect_ins(S4, 0x6f7854ac, 'mov eax, dword ptr [eax + 4]', 'S1_src_count')
expect_ins(S4, 0x6f7854b1, 'je 0x6f7854fd', 'S1_loop_gate')
expect_ins(S4, 0x6f7854b6, 'mov edx, dword ptr [ebp - 4]', 'S1_loop_ds')
expect_ins(S4, 0x6f7854bc, 'mov ecx, ebx', 'S1_loop_anim')
expect_ins(S4, 0x6f7854be, 'mov dword ptr [ebp - 8], eax', 'S1_loop_ctr')
expect_call(S4, 0x6f7854c1, APPLY[0], 'S1_apply0')
expect_ins(S4, 0x6f7854cc, 'lea eax, [edi + 0x1c]', 'S1_dst1_ofs')
expect_ins(S4, 0x6f7854d0, 'lea eax, [esi + 0x18]', 'S1_src1_ofs')
expect_call(S4, 0x6f7854d6, APPLY[1], 'S1_apply1')
expect_ins(S4, 0x6f7854e1, 'lea eax, [edi + 0x38]', 'S1_dst2_ofs')
expect_ins(S4, 0x6f7854e5, 'lea eax, [esi + 0x30]', 'S1_src2_ofs')
expect_call(S4, 0x6f7854eb, APPLY[2], 'S1_apply2')
expect_ins(S4, 0x6f7854f3, 'add edi, 0x54', 'S1_dst_stride')
expect_ins(S4, 0x6f7854f6, 'add esi, 0x48', 'S1_src_stride')
expect_ins(S4, 0x6f7854fb, 'jne 0x6f7854b3', 'S1_loop_back')
check('S1_stack_args_apply0', stack_args(S4, 0x6f7854c1, 3) == ['esi', 'edi', 'dword ptr [ebp + 0xc]'],
      str(stack_args(S4, 0x6f7854c1, 3)))
check('S1_stack_args_apply1', stack_args(S4, 0x6f7854d6, 3) == ['eax', 'eax',
      'dword ptr [ebp + 0xc]'], str(stack_args(S4, 0x6f7854d6, 3)))
check('S1_stack_args_apply2', stack_args(S4, 0x6f7854eb, 3) == ['eax', 'eax',
      'dword ptr [ebp + 0xc]'], str(stack_args(S4, 0x6f7854eb, 3)))
expect_ins(S4, 0x6f785500, 'lea esi, [ebx + 0x88]', 'S1_os_slot_anim88')
expect_ins(S4, 0x6f785506, 'mov edi, dword ptr [edi + 4]', 'S1_os_count_src')
expect_ins(S4, 0x6f785509, 'cmp edi, dword ptr [esi + 4]', 'S1_os_size_cmp')
expect_ins(S4, 0x6f785514, 'jne 0x6f785548', 'S1_os_grow_gate')
expect_ins(S4, 0x6f785520, 'push 0x6fbb4d9c', 'S1_os_tag_push')
expect_call(S4, 0x6f785526, 0x6f1205ce, 'S1_os_free_call')
expect_ins(S4, 0x6f78552c, 'mov dword ptr [esi], 0', 'S1_os_zero0')
expect_ins(S4, 0x6f785545, 'ret 8', 'S1_ret_zero_arm')
expect_call(S4, 0x6f78554b, RESERVE_OS, 'S1_reserve_call')
expect_ins(S4, 0x6f785568, 'mov dword ptr [eax], 0', 'S1_osfill_00')
expect_ins(S4, 0x6f7855a6, 'mov word ptr [eax + 0x24], 0', 'S1_osfill_24w')
expect_ins(S4, 0x6f7855ac, 'add ecx, 0x28', 'S1_osfill_stride')
expect_ins(S4, 0x6f7855b2, 'mov dword ptr [esi + 4], edi', 'S1_os_capacity')
expect_ins(S4, 0x6f7855bb, 'ret 8', 'S1_ret_tail')
check('S1_calls_set', calls_of(S4) == [(0x6f78549c, ALLOC_TF), (0x6f7854c1, APPLY[0]), (0x6f7854d6, APPLY[1]),
      (0x6f7854eb, APPLY[2]), (0x6f785526, 0x6f1205ce), (0x6f78554b, RESERVE_OS)], str(calls_of(S4)))

# ---- S2 caller 站复核（唯一站＋轻装路负结论）----
check('S2_rel32', [a for (a, _) in scan_rel32(STEP4)] == [0x6f774b33], str(scan_rel32(STEP4)))
check('S2_e9_imm', scan_rel32(STEP4 + 1) == [] and scan_imm32(STEP4) == [], 'E9/imm32 channels')
ORCH2_I = disasm(ORCH2)
check('S2_orch2_extent', len(ORCH2_I) == 146 and extent(ORCH2_I) == 0x6f774c12,
      'ins=%d end=0x%x' % (len(ORCH2_I), extent(ORCH2_I)))
expect_ins(ORCH2_I, 0x6f774ad7, 'mov ecx, dword ptr [edi + 0x44]', 'S2_ds_load')
expect_ins(ORCH2_I, 0x6f774ada, 'mov edx, ecx', 'S2_ds_to_edx')
expect_ins(ORCH2_I, 0x6f774aea, 'mov dword ptr [ebp - 0x10], ecx', 'S2_ds_save')
expect_ins(ORCH2_I, 0x6f774ad3, 'test byte ptr [ebp + 8], 4', 'S2_flag_bit2')
expect_ins(ORCH2_I, 0x6f774ae7, 'cmovne esi, eax', 'S2_flag_cmov_4_1')
expect_ins(ORCH2_I, 0x6f774b26, 'mov edx, dword ptr [ebp - 0x10]', 'S2_site_ds')
expect_ins(ORCH2_I, 0x6f774b29, 'lea eax, [ebx + 0x1b58]', 'S2_site_arg1')
expect_ins(ORCH2_I, 0x6f774b2f, 'push esi', 'S2_site_flag')
expect_ins(ORCH2_I, 0x6f774b31, 'mov ecx, edi', 'S2_site_anim')
expect_call(ORCH2_I, 0x6f774b33, STEP4, 'S2_site_call')
ORCH1_I = disasm(ORCH1)
check('S2_orch1_extent', len(ORCH1_I) == 106 and extent(ORCH1_I) == 0x6f774a5f,
      'ins=%d end=0x%x' % (len(ORCH1_I), extent(ORCH1_I)))
check('S2_orch1_no_step4', all(t != STEP4 for (_, t) in calls_of(ORCH1_I)), str(calls_of(ORCH1_I)))
check('S2_orch1_asm_calls', calls_of(ORCH1_I)[:2] == [(0x6f7749a0, 0x6f7852b0), (0x6f7749b5, 0x6f775c00)],
      str(calls_of(ORCH1_I)[:2]))

# ---- S3 doc 域头业务名三件＋谓词 join ----
SEQ_I = disasm(SEQ)
check('S3_seq_extent', len(SEQ_I) == 163 and extent(SEQ_I) == STEP4,
      'ins=%d end=0x%x' % (len(SEQ_I), extent(SEQ_I)))
expect_ins(SEQ_I, 0x6f7852c0, 'mov cl, byte ptr [eax + 4]', 'S3_seq_count_3b0')
expect_ins(SEQ_I, 0x6f7852c3, 'mov eax, dword ptr [eax + 8]', 'S3_seq_srcbase_3b4')
expect_ins(SEQ_I, 0x6f7852cc, 'lea eax, [edi + 0x18]', 'S3_ds18_band')
expect_call(SEQ_I, 0x6f7852e1, 0x6f7880f0, 'S3_mdlseq_alloc')
expect_ins(SEQ_I, 0x6f7852e6, 'mov dword ptr [edi + 0x1c], ebx', 'S3_ds1c_gate_count')
expect_ins(SEQ_I, 0x6f785303, 'lea ecx, [esi + 8]', 'S3_ds8_seqinfo')
expect_call(SEQ_I, 0x6f785306, 0x6f788060, 'S3_seqinfo_alloc')
expect_ins(SEQ_I, 0x6f78530d, 'mov dword ptr [esi + 0xc], ebx', 'S3_ds0c_count')
expect_ins(SEQ_I, 0x6f785396, 'mov eax, dword ptr [ebp + 0xc]', 'S3_arg2_band')
expect_ins(SEQ_I, 0x6f785399, 'mov al, byte ptr [eax + 4]', 'S3_c7c_byte')
expect_ins(SEQ_I, 0x6f785469, 'mov eax, dword ptr [eax + 8]', 'S3_c80_base')
expect_ins(SEQ_I, 0x6f785470, 'mov dword ptr [edx + ecx - 4], eax', 'S3_ds20_copy')
check('S3_seq_arg_order', stack_args(SEQ_I, 0x6f7852e1, 1) == ['ebx'], str(stack_args(SEQ_I, 0x6f7852e1, 1)))
expect_ins(ORCH2_I, 0x6f774aed, 'lea eax, [ebx + 0xc78]', 'S3_orch2_arg2_lea')
expect_ins(ORCH2_I, 0x6f774af6, 'lea eax, [ebx + 0x3ac]', 'S3_orch2_arg1_lea')
check('S3_orch2_seq_args', stack_args(ORCH2_I, 0x6f774afd, 2) == ['eax', 'eax'],
      str(stack_args(ORCH2_I, 0x6f774afd, 2)))
GATES = {0x6f7755ff: 0x6f7755c0, 0x6f77588f: 0x6f775850, 0x6f77572f: 0x6f7756f0,
         0x6f7759cf: 0x6f775990, 0x6f775537: 0x6f775500}
for site, entry in sorted(GATES.items()):
    B = disasm(entry)
    r = at(B, site)
    check('S3_gate_%x' % site, r is not None and r[2] == 'cmp' and r[3].endswith('+ 0x1c], 0'),
          ('%s %s' % (r[2], r[3])) if r else 'site not decoded')
expect_ins(ORCH2_I, 0x6f774b05, 'lea eax, [ebx + 0x4544]', 'S3_cam_band_head')
expect_call(ORCH2_I, 0x6f774b0f, 0x6f775040, 'S3_cam_step')
expect_call(ORCH2_I, 0x6f774b21, 0x6f775c00, 'S3_geoa_step')
expect_ins(ORCH2_I, 0x6f774b17, 'lea eax, [ebx + 0x21f8]', 'S3_geoa_band_head')
expect_ins(ORCH2_I, 0x6f774b3c, 'lea eax, [ebx + 0xdc0]', 'S3_layer_band_head')
D = disasm(0x6f774c20)
expect_call(D, 0x6f774c48, 0x6f775c90, 'S3_disp_count_call')
expect_call(D, 0x6f774cba, 0x6f776660, 'S3_disp_pred_call')
expect_ins(D, 0x6f774cd6, 'push dword ptr [esi + 0x4548]', 'S3_disp_cam_arg')
H = disasm(0x6f776660)
expect_ins(H, 0x6f776680, 'cmp dword ptr [ecx + 0x1b5c], edx', 'S3_pred_1b5c')
expect_ins(H, 0x6f776688, 'cmp dword ptr [ecx + 0xc7c], edx', 'S3_pred_c7c')
expect_ins(H, 0x6f776690, 'cmp dword ptr [ecx + 0x4548], edx', 'S3_pred_4548')
SIB = disasm(0x6f1292e0)
expect_ins(SIB, 0x6f129303, 'cmp dword ptr [esi + 0x1b5c], eax', 'S3_sib_1b5c')
expect_ins(SIB, 0x6f12930b, 'cmp dword ptr [esi + 0x4548], eax', 'S3_sib_4548')
expect_ins(SEQ_I, 0x6f785332, 'movsd xmm0, qword ptr [0x6f9654b0]', 'S3_e0306_pow2')
expect_ins(SEQ_I, 0x6f785351, 'movss xmm1, dword ptr [0x6f950d8c]', 'S3_e0306_one')
expect_call(SEQ_I, 0x6f785343, 0x6f771f98, 'S3_e0306_pow_call')
check('S3_apply0_census', [a for (a, _) in scan_rel32(APPLY[0])] == [0x6f7850de, 0x6f785122, 0x6f7854c1, 0x6f786390],
      str(scan_rel32(APPLY[0])))
check('S3_apply1_census', [a for (a, _) in scan_rel32(APPLY[1])] == [0x6f7854d6, 0x6f786350], str(scan_rel32(APPLY[1])))
check('S3_apply2_census', [a for (a, _) in scan_rel32(APPLY[2])] == [0x6f7854eb, 0x6f786370], str(scan_rel32(APPLY[2])))

# ---- S4 分配器族 25 体↔CAnim 族类名带 join ----
CH = chain(CHAIN_LO, CHAIN_HI)
check('S4_chain_len', len(CH) == 25 and len(ALLOC) == 25, '%d/%d' % (len(CH), len(ALLOC)))
NAMES = dict(TAGS)
STRIDE_JOIN = {'CAnimObj': 0xc4, 'CAnimBoneObj': 0xc8, 'CAnimLightObj': 0x188, 'CAnimModelObj': 0xe4,
               'CAnimEmitterObj': 0x188, 'CAnimEmitter2Obj': 0x1a8, 'CAnimRibbonObj': 0x16c,
               'CAnimEventObj': 0xdc}
found = {}
for (entry, end, n, ret_op, pad) in CH:
    pin = ALLOC[entry]
    tag, sites, size = pin[4], pin[5], pin[6]
    check('S4_body_%x' % entry, (end, n, ret_op, pad, tag, sites, size) == pin,
          '%s vs %s' % ((end, n, ret_op, pad, tag, sites, size), pin))
    nm = NAMES.get(tag) or cstr(tag, 80)
    check('S4_tag_%x' % entry, nm is not None and nm.startswith(('.?AU', '.?AV')) and nm.endswith('@@'),
          str(nm))
    check('S4_size_%x' % entry, isinstance(size, int) and 0x10 <= size <= 0x1a8, hex(size) if size else None)
    base = nm[4:-2] if nm else ''
    if base in STRIDE_JOIN:
        found[base] = size
check('S4_stride_join', found == STRIDE_JOIN, '%s vs %s' % (found, STRIDE_JOIN))
check('S4_chain_seal', rd(CHAIN_LO, 3) == b'\x55\x8b\xec' and rd(0x6f788210, 3) != b'\x55\x8b\xec',
      rd(0x6f788210, 3).hex())
check('S4_band_census', len(TAGS) == 43 and all(BAND_LO <= va < BAND_HI for (va, _) in TAGS),
      '%d' % len(TAGS))
check('S4_band_text_only', all(o == [] for (_, o) in TAGREFS.values()), 'non-text imm32 refs')
ZREF = [0x6fbb4c4c, 0x6fbb4e48, 0x6fbb4f04, 0x6fbb5120, 0x6fbb5160]
for va in ZREF:
    check('S4_zref_%x' % va, TAGREFS[va] == ([], []), str(TAGREFS[va]))

# ---- S5 工厂槽位全图＋数据段/动画对象带名 ----
F = disasm(FACTORY)
check('S5_factory_extent', len(F) == 267 and extent(F) == 0x6f785911,
      'ins=%d end=0x%x' % (len(F), extent(F)))
for (tgt, site, slot, arg, store) in FAC:
    r = at(F, site)
    ok = r is not None and r[2] == 'call' and r[3] == '0x%x' % tgt
    check('S5_fac_%x' % site, ok, ('%s %s' % (r[2], r[3])) if r else 'site not decoded')
    lea = prev_lea_before(F, site)
    check('S5_fac_slot_%x' % site, lea == ('ecx, ' + slot), str(lea))
    check('S5_fac_arg_%x' % site, prev_push_before(F, site) == arg, str(prev_push_before(F, site)))
check('S5_fac_len', len(FAC) == 22, '%d' % len(FAC))
expect_ins(F, 0x6f78569d, 'push 0x6fbb4d64', 'S5_objptr_tag')
expect_ins(F, 0x6f7856aa, 'mov dword ptr [esi + 0x28], eax', 'S5_ds28_base')
expect_ins(F, 0x6f7856af, 'mov dword ptr [esi + 0x2c], ebx', 'S5_ds2c_count')
expect_ins(F, 0x6f785741, 'push 0x6fb7b868', 'S5_idx_tag')
expect_ins(F, 0x6f78574e, 'mov dword ptr [esi + 0x10], eax', 'S5_anim10_idx')
expect_ins(F, 0x6f785753, 'mov dword ptr [esi + 0x14], ebx', 'S5_anim14_count')
expect_ins(F, 0x6f78576d, 'push 0x6fa5cf20', 'S5_pool_hanim')
expect_ins(F, 0x6f7855cf, 'push 0x6fa5d0b8', 'S5_pool_hanimdata')
check('S5_label_hanim', rd(0x6fa5cf20, 6) == b'HANIM\x00', rd(0x6fa5cf20, 6).hex())
check('S5_label_hanimdata', rd(0x6fa5d0b8, 10) == b'HANIMDATA\x00', rd(0x6fa5d0b8, 10).hex())
CT = disasm(DSEG_CTOR)
check('S5_dsegctor', len(CT) == 49 and extent(CT) == 0x6f781475,
      'ins=%d end=0x%x' % (len(CT), extent(CT)))
expect_bytes(CT, 0x6f781309, 'c70108d0a56f', 'S5_dsegctor_vt')

# ---- S6 reserve 变体 0x6f786bc0 ----
R = expect_pinned(RESERVE_OS, 'S6_reserve', 79, 0x6f786c92)
expect_ins(R, 0x6f786bca, 'push 0x10', 'S6_gran_push')
expect_ins(R, 0x6f786bd0, 'lea eax, [ebx + ebx*4]', 'S6_size_5n')
expect_ins(R, 0x6f786bd3, 'shl eax, 3', 'S6_size_28n')
expect_ins(R, 0x6f786bd6, 'push 0x6fbb4d9c', 'S6_tag')
expect_ins(R, 0x6f786be3, 'mov dword ptr [edi], ebx', 'S6_cap_store')
expect_ins(R, 0x6f786c72, 'add eax, 0x28', 'S6_copy_stride')
expect_ins(R, 0x6f786c8f, 'ret 4', 'S6_ret')
check('S6_rel32', [a for (a, _) in scan_rel32(RESERVE_OS)] == [0x6f78554b, 0x6f788b67], str(scan_rel32(RESERVE_OS)))
CP = disasm(0x6f788b20)
check('S6_second_caller_host', len(CP) == 56 and extent(CP) == 0x6f788bda and at(CP, 0x6f788b67) is not None,
      'ins=%d end=0x%x' % (len(CP), extent(CP)))

# ---- S7 CAnimTransform 分配器 0x6f787f70 ----
A = expect_pinned(ALLOC_TF, 'S7_tf_alloc', 87, 0x6f788055)
expect_ins(A, 0x6f787fe3, 'mov dword ptr [ebp + 8], 0x6fbb4dd4', 'S7_tag_mov')
expect_ins(A, 0x6f788003, 'push 0x6fbb4dd4', 'S7_tag_push')
expect_ins(A, 0x6f788031, 'mov dword ptr [eax], esi', 'S7_count_head')
expect_ins(A, 0x6f78802e, 'lea ebx, [eax + 4]', 'S7_elem_area')
check('S7_rel32', [a for (a, _) in scan_rel32(ALLOC_TF)] == [0x6f78549c, 0x6f788a6b], str(scan_rel32(ALLOC_TF)))
check('S7_erratum_host', 0x6f78549c < FACTORY and rd(FACTORY, 3) == b'\x55\x8b\xec',
      'site 0x6f78549c in FUN_6f785480, factory starts 0x6f7855c0')

# ---- S8 在档站点零漂移复钉 ----
expect_ins(ORCH2_I, 0x6f774afd, 'call 0x6f7852b0', 'S8_r129_seq')
expect_ins(ORCH2_I, 0x6f774b0f, 'call 0x6f775040', 'S8_r129_cam')
expect_ins(ORCH2_I, 0x6f774b21, 'call 0x6f775c00', 'S8_r129_geoa')
expect_ins(ORCH2_I, 0x6f774b47, 'call 0x6f776790', 'S8_r129_layer')
expect_call(ORCH1_I, 0x6f7749a0, 0x6f7852b0, 'S8_r129_o1_seq')
expect_call(ORCH1_I, 0x6f7749b5, 0x6f775c00, 'S8_r129_o1_geoa')
for entry in (0x6f7755c0, 0x6f775850, 0x6f7756f0, 0x6f775990, 0x6f775500):
    B = disasm(entry)
    check('S8_binder_extent_%x' % entry, len(B) > 0 and B[-1][2] == 'ret', '%d rows' % len(B))

# ------------------------------------------------------------ summary
SUM.append('probe_render_mtx14_ev.py - RENDER-MTX14-EV zero-bridge probe (w44 R139)')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 step4 6f785480 318B/108insns ret 8 (x2 exits, no SEH, no pre-pad, 2B tail pad): '
           '(ecx=anim, edx=dseg [anim+44], arg1=&doc band 1b58, arg2=flag 4|1); alloc 6f787f70 '
           '(CAnimTransform 0x54) -> [ds+38]{count ds+3c}; src [head+8]=1b60 stride 0x48; three apply '
           'calls (src,dst,flag) 780970/+0->+0, 780770/+18->+1c, 780870/+30->+38, dst stride 0x54; '
           'tail anim+88 CAnimObjStatus reserve 6f786bc0, 0x28 records')
SUM.append('S2 caller x1 {6f774b33 in orch2}, E9/imm32 none; orch1 [6f774930,6f774a5f) step4-free '
           '(light path = seq+geoa only); flag cmov 4|1 @6f774ae7')
SUM.append('S3 doc band heads: 3ac {b0 byte seqn, b4 base 0x8c} -> ds+18 {count ds+1c = the +1c gate}; '
           'c78 {c7c byte, c80 per-seq dword base} -> ds+20 {count ds+24}; 4544 {4548 cameras} -> '
           'factory arg1 -> ds+78 CAnimCameraObj band; 21f8 {21fc geosets, 2200 base = R133 10th domain}; '
           'predicate items 4/5/6 + sibling items 3/4 all named; e0306 pow rows re-pinned')
SUM.append('S4 allocator chain [6f786d40,6f788210) 25 bodies, one tag each, 43-tag CAnim band '
           '[6fbb4b90,6fbb519a) all-imm32-in-.text; stride join HELP c4=CAnimObj BONE c8=CAnimBoneObj '
           'LITE 188=CAnimLightObj ATCH e4=CAnimModelObj PREM 188=CAnimEmitterObj PRE2 1a8=CAnimEmitter2Obj '
           'RIBB 16c=CAnimRibbonObj EVTS dc=CAnimEventObj; 5 zero-ref tags')
SUM.append('S5 factory 6f7855c0 267insns [..6f785911), 22 allocator slots (12 dseg + 10 anim bands, '
           'FAC pin); ds+28=.PAUCAnimObj@@ ptr array / ds+2c count; labels HANIMDATA/HANIM bytes; '
           'erratum candidates: R126 site 6f78549c in 6f785480 (not 6f7855c0), R126 vt 6fa5d0b8/6fa5cf20 '
           '= ASCII labels, R135 +78/+7c camera reading vs tag (owner windows to adjudicate)')
SUM.append('S6 reserve 6f786bc0 210B/79insns ret 4 (cap n*0x28, tag CAnimObjStatus x3 sites); callers '
           '{6f78554b step4, 6f788b67 copy body 6f788b20}')
SUM.append('S7 tf allocator 6f787f70 229B/87insns ret 4 (n*0x54+4, count head [eax], tag x2); callers '
           '{6f78549c step4, 6f788a6b thin shell}')
SUM.append('S8 archived re-pins: R129 five+two step sites, R133 five +1c gates, R138 two dispatcher '
           'calls + cam arg, binder extents - zero drift')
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
