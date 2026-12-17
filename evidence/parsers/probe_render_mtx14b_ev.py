#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_mtx14b_ev.py — RENDER-MTX14b-EV 零桥探针（worldrender 台账 w44 第 140 轮）。

任务面＝第 139 轮（RENDER-MTX14-EV）沿留①「业务名域窗余项」：record+0x50／arg3+8 表／
reporter vt+0xc 报错槽／强制模式位旗 arg2 bit2 业务名（e0302 域件）＋ e0326 四计数域语义名登记。

关键定谳（登记面 docs/evidence/e0302.md 增补节·事实 86–87）：
  - ID 登记实参 byte 级勘正：共享挂载 0x6f775b60 调 0x6f786040 栈参＝{映射取值
    [[arg3+8]+[record+0x50]*4], record, 挂载 arg4}（push 序 6f775b6f/7b/81）——ID 源＝恒等
    映射表取值（非 R134 事实 69 转录的「挂载 arg4」＝勘误候选一）。
  - reporter＝挂载 arg4（贯穿链 sink 对象）：0x6f786040 两错误臂 `call [ecx+0xc]`（vt 槽 3）
    的 this＝[ebp+0x10]，level 3，fmt 0x6fa5d048（6 参）/0x6fa5d08c（5 参）。
  - sink 贯穿链九站：调度体 0x6f774c20 栈 arg1 → 编排体 arg2 → 遍历体 arg4 → 绑定器 arg4 →
    共享挂载 arg4 → 登记体 arg3；另一路 → 绑定应用体 FUN_6f774e40 arg2（fact 62 失败臂同槽）。
  - sink 顶层双入口：render 尾跳 thunk 0x6f776880（edx=sink·位旗=[edx+4]·原 edx 存 arg1 位）→
    FUN_6f776310（栈 {&out, sink}·旗 4 门 0x6f777d40→0x6f04f1a0 释放支）；menu 孪生
    FUN_6f129700（栈 {sink, &out}·参数序互换）·上游 FUN_6f1297a0 选项旗映射
    {0x10→bit0, 0x100→bit1, 0x200→bit2, 0x8→bit3}＋&out=&[esi+0x98]（CAnim 缓存柄槽）。
  - 强制模式位旗业务名：位旗 bit2＝轨道类型强制模式选择位（置→模式 1 钳制／清→模式 4 保持
    〔R135 事实 71 类型开关 join〕）；位旗四 bit 语义全图 {bit0=0x5460 段·bit1=LITE 段·
    bit2=强制模式·bit3=谓词析取项⑦}。

零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉＋E8/E9/imm32 引用扫描）；
不启动任何进程、不 attach、零运行期探针、零视觉判读、零 crates 触碰、零 REA job。

运行：python -I evidence/parsers/probe_render_mtx14b_ev.py [--write|--check]
摘要：evidence/summaries/render-mtx14b-ev.txt（确定性双跑同哈希）。
工作件：.local/render-mtx14-ev/（gen_pin_b.py＋tpl_head.py／pins_b_block.py／tpl_tail_b.py＋
assemble_b.py）留盘不入仓。钉值由 gen_pin_b.py 自字节派生，不手抄。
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
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-mtx14b-ev.txt')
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


def disasm_nbytes(entry, nbytes):
    off = va2off(entry)
    return [(i.address, i.size, i.mnemonic, i.op_str, i.bytes.hex())
            for i in MD.disasm(DATA[off:off + nbytes], entry)]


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
    0x6f775b60: '0x6f775b60: 55                   push ebp\n0x6f775b61: 8bec                 mov ebp, esp\n0x6f775b63: 51                   push ecx\n0x6f775b64: 8b4510               mov eax, dword ptr [ebp + 0x10]\n0x6f775b67: 53                   push ebx\n0x6f775b68: 56                   push esi\n0x6f775b69: 57                   push edi\n0x6f775b6a: 8b7d0c               mov edi, dword ptr [ebp + 0xc]\n0x6f775b6d: 8bda                 mov ebx, edx\n0x6f775b6f: ff7514               push dword ptr [ebp + 0x14]\n0x6f775b72: 8b4008               mov eax, dword ptr [eax + 8]\n0x6f775b75: 8b5508               mov edx, dword ptr [ebp + 8]\n0x6f775b78: 8b7750               mov esi, dword ptr [edi + 0x50]\n0x6f775b7b: 57                   push edi\n0x6f775b7c: 894dfc               mov dword ptr [ebp - 4], ecx\n0x6f775b7f: 8bcb                 mov ecx, ebx\n0x6f775b81: ff34b0               push dword ptr [eax + esi*4]\n0x6f775b84: e8b7040100           call 0x6f786040\n0x6f775b89: 85c0                 test eax, eax\n0x6f775b8b: 7509                 jne 0x6f775b96\n0x6f775b8d: 5f                   pop edi\n0x6f775b8e: 5e                   pop esi\n0x6f775b8f: 5b                   pop ebx\n0x6f775b90: 8be5                 mov esp, ebp\n0x6f775b92: 5d                   pop ebp\n0x6f775b93: c21400               ret 0x14\n0x6f775b96: 8b4f58               mov ecx, dword ptr [edi + 0x58]\n0x6f775b99: e872010000           call 0x6f775d10\n0x6f775b9e: 8b4d08               mov ecx, dword ptr [ebp + 8]\n0x6f775ba1: 8881b1000000         mov byte ptr [ecx + 0xb1], al\n0x6f775ba7: 837b1c00             cmp dword ptr [ebx + 0x1c], 0\n0x6f775bab: 743a                 je 0x6f775be7\n0x6f775bad: 8b7518               mov esi, dword ptr [ebp + 0x18]\n0x6f775bb0: 8d475c               lea eax, [edi + 0x5c]\n0x6f775bb3: 56                   push esi\n0x6f775bb4: 50                   push eax\n0x6f775bb5: 51                   push ecx\n0x6f775bb6: 8b4dfc               mov ecx, dword ptr [ebp - 4]\n0x6f775bb9: 8bd3                 mov edx, ebx\n0x6f775bbb: e8c0070100           call 0x6f786380\n0x6f775bc0: 8b4dfc               mov ecx, dword ptr [ebp - 4]\n0x6f775bc3: 8d4774               lea eax, [edi + 0x74]\n0x6f775bc6: 56                   push esi\n0x6f775bc7: 50                   push eax\n0x6f775bc8: ff7508               push dword ptr [ebp + 8]\n0x6f775bcb: 8bd3                 mov edx, ebx\n0x6f775bcd: e86e070100           call 0x6f786340\n0x6f775bd2: 8b4dfc               mov ecx, dword ptr [ebp - 4]\n0x6f775bd5: 8d878c000000         lea eax, [edi + 0x8c]\n0x6f775bdb: 56                   push esi\n0x6f775bdc: 50                   push eax\n0x6f775bdd: ff7508               push dword ptr [ebp + 8]\n0x6f775be0: 8bd3                 mov edx, ebx\n0x6f775be2: e879070100           call 0x6f786360\n0x6f775be7: 5f                   pop edi\n0x6f775be8: 5e                   pop esi\n0x6f775be9: b801000000           mov eax, 1\n0x6f775bee: 5b                   pop ebx\n0x6f775bef: 8be5                 mov esp, ebp\n0x6f775bf1: 5d                   pop ebp\n0x6f775bf2: c21400               ret 0x14',
    0x6f786040: '0x6f786040: 55                   push ebp\n0x6f786041: 8bec                 mov ebp, esp\n0x6f786043: 56                   push esi\n0x6f786044: 8b7508               mov esi, dword ptr [ebp + 8]\n0x6f786047: 57                   push edi\n0x6f786048: 8b792c               mov edi, dword ptr [ecx + 0x2c]\n0x6f78604b: 3bfe                 cmp edi, esi\n0x6f78604d: 7720                 ja 0x6f78606f\n0x6f78604f: 8b4510               mov eax, dword ptr [ebp + 0x10]\n0x6f786052: 57                   push edi\n0x6f786053: 56                   push esi\n0x6f786054: ff750c               push dword ptr [ebp + 0xc]\n0x6f786057: 8b08                 mov ecx, dword ptr [eax]\n0x6f786059: 6848d0a56f           push 0x6fa5d048\n0x6f78605e: 6a03                 push 3\n0x6f786060: 50                   push eax\n0x6f786061: ff510c               call dword ptr [ecx + 0xc]\n0x6f786064: 83c418               add esp, 0x18\n0x6f786067: 33c0                 xor eax, eax\n0x6f786069: 5f                   pop edi\n0x6f78606a: 5e                   pop esi\n0x6f78606b: 5d                   pop ebp\n0x6f78606c: c20c00               ret 0xc\n0x6f78606f: 8b4128               mov eax, dword ptr [ecx + 0x28]\n0x6f786072: 833cb000             cmp dword ptr [eax + esi*4], 0\n0x6f786076: 741f                 je 0x6f786097\n0x6f786078: 8b4510               mov eax, dword ptr [ebp + 0x10]\n0x6f78607b: 56                   push esi\n0x6f78607c: ff750c               push dword ptr [ebp + 0xc]\n0x6f78607f: 8b08                 mov ecx, dword ptr [eax]\n0x6f786081: 688cd0a56f           push 0x6fa5d08c\n0x6f786086: 6a03                 push 3\n0x6f786088: 50                   push eax\n0x6f786089: ff510c               call dword ptr [ecx + 0xc]\n0x6f78608c: 83c414               add esp, 0x14\n0x6f78608f: 33c0                 xor eax, eax\n0x6f786091: 5f                   pop edi\n0x6f786092: 5e                   pop esi\n0x6f786093: 5d                   pop ebp\n0x6f786094: c20c00               ret 0xc\n0x6f786097: 89b2a8000000         mov dword ptr [edx + 0xa8], esi\n0x6f78609d: 8b4128               mov eax, dword ptr [ecx + 0x28]\n0x6f7860a0: 5f                   pop edi\n0x6f7860a1: 8914b0               mov dword ptr [eax + esi*4], edx\n0x6f7860a4: b801000000           mov eax, 1\n0x6f7860a9: 5e                   pop esi\n0x6f7860aa: 5d                   pop ebp\n0x6f7860ab: c20c00               ret 0xc',
    0x6f776310: '0x6f776310: 55                   push ebp\n0x6f776311: 8bec                 mov ebp, esp\n0x6f776313: 56                   push esi\n0x6f776314: ff750c               push dword ptr [ebp + 0xc]\n0x6f776317: e804e9ffff           call 0x6f774c20\n0x6f77631c: 8b7508               mov esi, dword ptr [ebp + 8]\n0x6f77631f: 8906                 mov dword ptr [esi], eax\n0x6f776321: 85c0                 test eax, eax\n0x6f776323: 7505                 jne 0x6f77632a\n0x6f776325: 5e                   pop esi\n0x6f776326: 5d                   pop ebp\n0x6f776327: c20800               ret 8\n0x6f77632a: 8bc8                 mov ecx, eax\n0x6f77632c: e80f1a0000           call 0x6f777d40\n0x6f776331: a804                 test al, 4\n0x6f776333: 740d                 je 0x6f776342\n0x6f776335: 8b0e                 mov ecx, dword ptr [esi]\n0x6f776337: e8648e8dff           call 0x6f04f1a0\n0x6f77633c: c70600000000         mov dword ptr [esi], 0\n0x6f776342: b801000000           mov eax, 1\n0x6f776347: 5e                   pop esi\n0x6f776348: 5d                   pop ebp\n0x6f776349: c20800               ret 8',
    0x6f776880: '0x6f776880: 55                   push ebp\n0x6f776881: 8bec                 mov ebp, esp\n0x6f776883: 895508               mov dword ptr [ebp + 8], edx\n0x6f776886: 8b5204               mov edx, dword ptr [edx + 4]\n0x6f776889: 5d                   pop ebp\n0x6f77688a: e981faffff           jmp 0x6f776310',
}
# ---- generated pins end ----

#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# ============================================================ checks
# ---- S0 目标身份（只读文件字节；不启动任何进程）----
check('S0_dll_sha256', sha256_file(DLL) == DLL_SHA, sha256_file(DLL))
check('S0_exe_sha256', sha256_file(EXE) == EXE_SHA, sha256_file(EXE))

SHARED_MOUNT = 0x6f775b60  # 共享挂载体（R134 事实69）
IDREG = 0x6f786040         # ID 登记体（R134 事实69 下游）
THUNK = 0x6f776880         # render 侧尾跳 thunk（sink/位旗 换位）
RWRAP = 0x6f776310         # render 侧包装体
MWRAP = 0x6f129700         # menu 侧孪生包装体
MFLAG = 0x6f1297a0         # menu 侧选项旗→位旗映射器

# ---- S1 共享挂载 0x6f775b60 全形复钉＋ID 登记实参 byte 级（R140 勘误候选一载体）----
M = expect_pinned(SHARED_MOUNT, 'S1_mount', 61, 0x6f775bf5)
expect_ins(M, 0x6f775b64, 'mov eax, dword ptr [ebp + 0x10]', 'S1_arg3_eax')
expect_ins(M, 0x6f775b6f, 'push dword ptr [ebp + 0x14]', 'S1_push_arg4')
expect_ins(M, 0x6f775b72, 'mov eax, dword ptr [eax + 8]', 'S1_mapbase_arg3p8')
expect_ins(M, 0x6f775b78, 'mov esi, dword ptr [edi + 0x50]', 'S1_rec50_idx')
expect_ins(M, 0x6f775b7b, 'push edi', 'S1_push_record')
expect_ins(M, 0x6f775b81, 'push dword ptr [eax + esi*4]', 'S1_push_mapfetch')
expect_call(M, 0x6f775b84, 0x6f786040, 'S1_idreg_call')
expect_ins(M, 0x6f775b96, 'mov ecx, dword ptr [edi + 0x58]', 'S1_flagmap_rec58')
expect_ins(M, 0x6f775ba1, 'mov byte ptr [ecx + 0xb1], al', 'S1_flag_to_b1')
expect_ins(M, 0x6f775ba7, 'cmp dword ptr [ebx + 0x1c], 0', 'S1_ds1c_gate')
expect_ins(M, 0x6f775bb5, 'push ecx', 'S1_wrap0_result')
expect_ins(M, 0x6f775bc8, 'push dword ptr [ebp + 8]', 'S1_wrap12_result')
check('S1_stack_args_idreg', stack_args(M, 0x6f775b84, 3) == ['dword ptr [eax + esi*4]', 'edi',
      'dword ptr [ebp + 0x14]'], str(stack_args(M, 0x6f775b84, 3)))

# ---- S2 ID 登记体 0x6f786040 全形＋实参角色（reporter=[ebp+0x10]＝arg4）----
R = expect_pinned(IDREG, 'S2_idreg', 48, 0x6f7860ae)
expect_ins(R, 0x6f786044, 'mov esi, dword ptr [ebp + 8]', 'S2_id_mapfetch')
expect_ins(R, 0x6f786048, 'mov edi, dword ptr [ecx + 0x2c]', 'S2_objcount')
expect_ins(R, 0x6f78604b, 'cmp edi, esi', 'S2_bound_cmp')
expect_ins(R, 0x6f78604d, 'ja 0x6f78606f', 'S2_bound_gate')
expect_ins(R, 0x6f78604f, 'mov eax, dword ptr [ebp + 0x10]', 'S2_reporter_arg3')
expect_ins(R, 0x6f786052, 'push edi', 'S2_push_objcount')
expect_ins(R, 0x6f786053, 'push esi', 'S2_push_id')
expect_ins(R, 0x6f786054, 'push dword ptr [ebp + 0xc]', 'S2_push_record')
expect_ins(R, 0x6f786057, 'mov ecx, dword ptr [eax]', 'S2_reporter_vt')
expect_ins(R, 0x6f786059, 'push 0x6fa5d048', 'S2_fmt1')
expect_ins(R, 0x6f78605e, 'push 3', 'S2_level3')
expect_ins(R, 0x6f786060, 'push eax', 'S2_push_this')
expect_ins(R, 0x6f786061, 'call dword ptr [ecx + 0xc]', 'S2_vtc_call')
expect_ins(R, 0x6f786064, 'add esp, 0x18', 'S2_cleanup6')
expect_ins(R, 0x6f78606f, 'mov eax, dword ptr [ecx + 0x28]', 'S2_idtable')
expect_ins(R, 0x6f786072, 'cmp dword ptr [eax + esi*4], 0', 'S2_dup_gate')
expect_ins(R, 0x6f786078, 'mov eax, dword ptr [ebp + 0x10]', 'S2_reporter_dup')
expect_ins(R, 0x6f786081, 'push 0x6fa5d08c', 'S2_fmt2')
expect_ins(R, 0x6f78608c, 'add esp, 0x14', 'S2_cleanup5')
expect_ins(R, 0x6f786097, 'mov dword ptr [edx + 0xa8], esi', 'S2_result_a8')
expect_ins(R, 0x6f7860a1, 'mov dword ptr [eax + esi*4], edx', 'S2_table_store')
check('S2_reporter_callers', [a for (a, _) in scan_rel32(IDREG)] == [0x6f775b84], str(scan_rel32(IDREG)))
check('S2_imm32_zero', scan_imm32(IDREG) == [], 'imm32')
NL = chr(10)
NUL = chr(0)
FMT1 = 'Object "%s" has an ID (%d) that exceeds the number of objects (%d)' + NL + NUL
check('S2_fmt1_bytes', rd(0x6fa5d048, len(FMT1)) == FMT1.encode('ascii'), rd(0x6fa5d048, len(FMT1)))
FMT2 = 'Object "%s" has a duplicate object ID %d' + NL + NUL
check('S2_fmt2_bytes', rd(0x6fa5d08c, len(FMT2)) == FMT2.encode('ascii'), rd(0x6fa5d08c, len(FMT2)))
FMT3 = 'Object "%s" is parented to invalid object index %d' + NL + NUL
check('S2_fmt3_bytes', rd(0x6fa5ceec, len(FMT3)) == FMT3.encode('ascii'), rd(0x6fa5ceec, len(FMT3)))

# ---- S3 遍历体/绑定器/共享挂载 arg4 穿透窗（sink 链中段）----
T = disasm(0x6f776010)
expect_ins(T, 0x6f776016, 'test byte ptr [ebp + 0xc], 4', 'S3_trav_bit2')
expect_ins(T, 0x6f77601f, 'mov ebx, 4', 'S3_mode4_preset')
expect_ins(T, 0x6f776025, 'mov edi, 1', 'S3_mode1_preset')
expect_ins(T, 0x6f77602d, 'cmovne ebx, edi', 'S3_mode_cmov')
expect_ins(T, 0x6f776064, 'test byte ptr [ebp + 0xc], 1', 'S3_bit0_gate')
expect_ins(T, 0x6f776068, 'je 0x6f7760c5', 'S3_bit0_je')
expect_ins(T, 0x6f776042, 'push ebx', 'S3_bone_push_mode')
expect_ins(T, 0x6f776043, 'push dword ptr [ebp + 0x14]', 'S3_bone_push_arg4')
expect_ins(T, 0x6f776046, 'push dword ptr [ebp + 0x10]', 'S3_bone_push_arg3')
expect_ins(T, 0x6f7760f0, 'push dword ptr [ebp + 0x14]', 'S3_lite_push_arg4')
expect_ins(T, 0x6f7760f8, 'push dword ptr [ebp + 0x10]', 'S3_lite_push_arg3')
B = disasm(0x6f7753f0)
expect_ins(B, 0x6f775447, 'push dword ptr [ebp + 0x18]', 'S3_bonefwd_mode')
expect_ins(B, 0x6f77544d, 'push dword ptr [ebp + 0x14]', 'S3_bonefwd_arg4')
expect_ins(B, 0x6f775453, 'push dword ptr [ebp + 0x10]', 'S3_bonefwd_arg3')
expect_ins(B, 0x6f775457, 'push esi', 'S3_bonefwd_result')
expect_call(B, 0x6f775458, 0x6f775b60, 'S3_bonefwd_call')
expect_ins(B, 0x6f775461, 'test byte ptr [ebp + 0xc], 1', 'S3_bone_bit0_b1')

# ---- S4 调度体→编排体栈参全形＋编排体 bit2＋绑定应用体失败臂复钉 ----
D = disasm(0x6f774c20)
expect_ins(D, 0x6f774c30, 'mov eax, dword ptr [ebp + 8]', 'S4_disp_arg1_sink')
expect_ins(D, 0x6f774c35, 'mov dword ptr [ebp - 0x2c], eax', 'S4_sink_save')
expect_ins(D, 0x6f774ce1, 'push dword ptr [ebp - 0x2c]', 'S4_hit_push_sink')
expect_ins(D, 0x6f774ce8, 'push ebx', 'S4_hit_push_flag')
expect_ins(D, 0x6f774d01, 'push dword ptr [ebp - 0x2c]', 'S4_miss_push_sink')
expect_ins(D, 0x6f774d08, 'push ebx', 'S4_miss_push_flag')
O1 = disasm(0x6f774930)
expect_ins(O1, 0x6f774982, 'test bl, 4', 'S4_o1_bit2')
O2 = disasm(0x6f774a60)
expect_ins(O2, 0x6f774ad3, 'test byte ptr [ebp + 8], 4', 'S4_o2_bit2')
E = disasm(0x6f774e40)
expect_ins(E, 0x6f774eb0, 'push dword ptr [eax + 0x54]', 'S4_fail_push_map')
expect_ins(E, 0x6f774eb3, 'push eax', 'S4_fail_push_record')
expect_ins(E, 0x6f774eb4, 'push 0x6fa5ceec', 'S4_fail_push_fmt')
expect_ins(E, 0x6f774eb9, 'push 3', 'S4_fail_push_level')
expect_ins(E, 0x6f774ebb, 'push ecx', 'S4_fail_push_sink')
expect_ins(E, 0x6f774ebc, 'call dword ptr [edx + 0xc]', 'S4_fail_vtc')

# ---- S5 sink 顶层双入口（render thunk＋双包装＋menu 选项旗映射器）----
WI = disasm_nbytes(THUNK, 15)
check('S5_thunk_extent', len(WI) == 6 and WI[-1][0] + WI[-1][1] == 0x6f77688f,
      'ins=%d end=0x%x' % (len(WI), WI[-1][0] + WI[-1][1]))
check('S5_thunk_listing', listing(WI) == PIN.get(THUNK),
      'first diff: %s' % first_diff(listing(WI), PIN.get(THUNK) or ''))
expect_ins(WI, 0x6f776883, 'mov dword ptr [ebp + 8], edx', 'S5_sink_stash')
expect_ins(WI, 0x6f776886, 'mov edx, dword ptr [edx + 4]', 'S5_flag_from_sink4')
P = expect_pinned(RWRAP, 'S5_rwrap', 23, 0x6f77634c)
expect_ins(P, 0x6f776314, 'push dword ptr [ebp + 0xc]', 'S5_rwrap_push_sink')
expect_call(P, 0x6f776317, 0x6f774c20, 'S5_rwrap_call')
expect_ins(P, 0x6f77631c, 'mov esi, dword ptr [ebp + 8]', 'S5_rwrap_out')
expect_ins(P, 0x6f77631f, 'mov dword ptr [esi], eax', 'S5_rwrap_store')
expect_ins(P, 0x6f776331, 'test al, 4', 'S5_rwrap_flag4')
expect_call(P, 0x6f77632c, 0x6f777d40, 'S5_rwrap_flag4_call')
expect_call(P, 0x6f776337, 0x6f04f1a0, 'S5_rwrap_release')
expect_ins(P, 0x6f77633c, 'mov dword ptr [esi], 0', 'S5_rwrap_clear')
check('S5_rwrap_entry_e9', [a for (a, _) in scan_rel32(RWRAP)] == [0x6f77688a] and
      scan_rel32(RWRAP)[0][1] == 'e9', str(scan_rel32(RWRAP)))
check('S5_rwrap_imm_zero', scan_imm32(RWRAP) == [], 'imm32')
U = disasm(MWRAP)
expect_ins(U, 0x6f129705, 'mov edi, dword ptr [ebp + 0xc]', 'S5_mwrap_out')
expect_ins(U, 0x6f129708, 'push dword ptr [ebp + 8]', 'S5_mwrap_push_sink')
expect_ins(U, 0x6f12970b, 'mov dword ptr [edi], 0', 'S5_mwrap_init')
expect_call(U, 0x6f129711, 0x6f774c20, 'S5_mwrap_call')
check('S5_mwrap_caller', [a for (a, _) in scan_rel32(MWRAP)] == [0x6f1297db], str(scan_rel32(MWRAP)))
A = disasm(MFLAG)
expect_ins(A, 0x6f1297ab, 'test al, 0x10', 'S5_opt_bit4')
expect_ins(A, 0x6f1297b3, 'cmovne edx, edi', 'S5_flag_bit0')
expect_ins(A, 0x6f1297b6, 'test eax, 0x100', 'S5_opt_bit8')
expect_ins(A, 0x6f1297bd, 'or edx, 2', 'S5_flag_bit1')
expect_ins(A, 0x6f1297c0, 'test eax, 0x200', 'S5_opt_bit9')
expect_ins(A, 0x6f1297c7, 'or edx, 4', 'S5_flag_bit2')
expect_ins(A, 0x6f1297ca, 'test al, 8', 'S5_opt_bit3')
expect_ins(A, 0x6f1297ce, 'or edx, 8', 'S5_flag_bit3')
expect_ins(A, 0x6f1297d1, 'lea eax, [esi + 0x98]', 'S5_cache_slot_98')
expect_ins(A, 0x6f1297d7, 'push eax', 'S5_mflag_push_out')
expect_ins(A, 0x6f1297d8, 'push dword ptr [ebp + 0xc]', 'S5_mflag_push_sink')
expect_call(A, 0x6f1297db, MWRAP, 'S5_mflag_call')
check('S5_mflag_extent', extent(A) == 0x6f1297e6, '0x%x' % extent(A))

# ---- S6 映射对象 join 复钉（R131 事实60 {+8 数组基} 写侧零漂移）----
F0 = disasm(0x6f774ed0)
expect_ins(F0, 0x6f774f23, 'mov dword ptr [esi + 4], edi', 'S6_mapobj_used')
expect_ins(F0, 0x6f774f30, 'mov eax, dword ptr [esi + 8]', 'S6_mapobj_base')

# ------------------------------------------------------------ summary
SUM.append('probe_render_mtx14b_ev.py - RENDER-MTX14b-EV zero-bridge probe (w44 R140)')
SUM.append('target sha256 ' + DLL_SHA)
SUM.append('S1 shared mount 6f775b60 re-pin (61 rows): id-reg call args byte order = '
           '{mapfetch [[arg3+8]+[rec+50]*4], record, mount-arg4} (erratum vs R134 fact69 arg order); '
           'flagmap rec+58 -> result+0xb1; +1c gate')
SUM.append('S2 id-reg 6f786040 110B/48insns ret 0xc x3: id=[ebp+8]=mapfetch (NOT mount-arg4), '
           'objcount=[ecx+0x2c]; reporter-this=[ebp+0x10]=mount-arg4, vt[+0xc] level-3 both arms '
           '(fmt 6fa5d048 6-arg, 6fa5d08c 5-arg); ok: result+0xa8=id, table[[ecx+0x28]+id*4]=result; '
           'single caller 6f775b84; fmt bytes pinned')
SUM.append('S3 traversal prologue bit2->mode {set:1, clear:4} (6f776016/01f/025/02d) + bit0/bit1 '
           'segment gates; binder forwards arg4 [ebp+0x14] to mount (bone 6f77544d, lite 6f7760f0); '
           'bone fwd window 6f775447..58 (5 args)')
SUM.append('S4 dispatcher->orchestrator stack form: sink=disp arg1 ([ebp-0x2c] push 6f774ce1/d01), '
           'flag=ebx push 6f774ce8/d08 -> orch {arg1=flag, arg2=sink}; orch bit2 tests 6f774982/6f774ad3; '
           'apply-body failure arm re-pin 6f774eb0..ec (sink vt+0xc level 3, fmt 6fa5ceec)')
SUM.append('S5 sink top entries: render thunk 6f776880 15B (edx=sink, flag=[edx+4], stash sink into '
           'arg1 slot, jmp 6f776310); render wrap 6f776310 23insns ret 8 (ecx=doc, edx=flag, '
           'stack {&out, sink}), flag4 check 6f777d40 -> release 6f04f1a0 + [out]=0; menu wrap '
           '6f129700 twin (stack {sink, &out}); menu flag-mapper 6f1297a0: opt {0x10->bit0, 0x100->bit1, '
           '0x200->bit2, 0x8->bit3}, &out=&[esi+0x98] (anim cache slot)')
SUM.append('S6 mapping-object join re-pin (6f774ed0 +4 used / +8 base rows) zero drift')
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
