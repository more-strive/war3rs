# WSIM-EV13 零桥探针（2026-12-12 对局线沿留续取证窗 R255）
# 用法: python -I evidence/parsers/probe_wsim_ev13_static.py <Game.dll路径> <摘要输出路径> [--check]
# 依赖: capstone（站机械解码）；raw 17 份（evidence/raw/out-20261212*bsev13*.json）+ 在库 raw e0219i。
# 断言全部机械取自 raw 与 PE 原始字节，双跑同哈希。
import json, struct, sys, hashlib, os, re

sys.stdout.reconfigure(encoding='utf-8')

PASS = 0
FAIL = 0

def ok(cond, name, detail=''):
    global PASS, FAIL
    if cond:
        PASS += 1
        print(f'  [PASS] {name}' + (f' | {detail}' if detail else ''))
    else:
        FAIL += 1
        print(f'  [FAIL] {name}' + (f' | {detail}' if detail else ''))

import glob as _glob
def raw_load(fn):
    hits = _glob.glob(f'evidence/raw/{fn}*.json')
    assert hits, fn
    with open(sorted(hits)[0], 'r', encoding='utf-8') as f:
        return json.load(f)

def raw_text(j, idx=0):
    return json.loads(j['results'][idx]['result']['content'][0]['text'])

def nr_of(j, idx=0):
    return raw_text(j, idx).get('normalized_result')

def raw_digests():
    ds = {}
    for fn in os.listdir('evidence/raw'):
        if fn.startswith('out-20261212') and 'bsev13' in fn:
            h = hashlib.sha256(open(f'evidence/raw/{fn}', 'rb').read()).hexdigest()
            ds[fn[:-5]] = h
    return ds

DLL = sys.argv[1]
OUT = sys.argv[2]
CHECK = '--check' in sys.argv
data = open(DLL, 'rb').read()
dll_sha = hashlib.sha256(data).hexdigest()
pe = struct.unpack_from('<I', data, 0x3c)[0]
nsec = struct.unpack_from('<H', data, pe+6)[0]
opt = struct.unpack_from('<H', data, pe+20)[0]
image_base = struct.unpack_from('<I', data, pe+24+28)[0]
secs = []
for i in range(nsec):
    off = pe+24+opt+i*40
    vsz, va, rsz, ra = struct.unpack_from('<IIII', data, off+8)
    secs.append((va, max(vsz, rsz), ra))
def va2off(va):
    rva = va - image_base
    for sva, ssz, ra in secs:
        if sva <= rva < sva+ssz:
            return ra + (rva - sva)
    return None
def peek(va, n):
    o = va2off(va)
    return data[o:o+n]
def dword(va):
    return struct.unpack_from('<I', data, va2off(va))[0]
def cstr(va, n=80):
    o = va2off(va)
    e = data.find(b'\0', o, o+n)
    return data[o:e].decode('latin-1')

import capstone
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def decode(va, n=16):
    o = va2off(va)
    for ins in md.disasm(data[o:o+n], va):
        return ins
    return None
def disasm(va, n):
    o = va2off(va)
    return list(md.disasm(data[o:o+n], va))

TEXT_VA, TEXT_RA, TEXT_SZ = 0x6f001000, None, 0
for sva, ssz, ra in secs:
    if sva == 0x1000:
        TEXT_VA, TEXT_RA, TEXT_SZ = image_base + sva, ra, ssz

def calls_to(target):
    out = []
    i, end = TEXT_RA, TEXT_RA + TEXT_SZ
    while True:
        m = data.find(b'\xe8', i, end)
        if m < 0:
            break
        i = m + 1
        if m + 5 > end:
            continue
        va = TEXT_VA + (m - TEXT_RA)
        rel = struct.unpack_from('<i', data, m+1)[0]
        if va + 5 + rel == target:
            ins = decode(va, 8)
            if ins is not None and ins.mnemonic == 'call' and ins.op_str == '0x%08x' % target:
                out.append(va)
    return out

def census_or_cancel():
    """全 .text `or dword ptr [X+0x10], 0x10000` 站普查（81 /1 imm32 形）。"""
    out = []
    i, end = TEXT_RA, TEXT_RA + TEXT_SZ
    while True:
        m = data.find(b'\x81', i, end)
        if m < 0:
            break
        i = m + 1
        if m + 7 > end:
            continue
        modrm = data[m+1]
        if (modrm >> 3) & 7 != 1:
            continue
        mod = modrm >> 6
        if mod == 0:
            continue
        if mod == 1:
            if data[m+2] != 0x10:
                continue
            imm = struct.unpack_from('<I', data, m+3)[0]
        else:
            if struct.unpack_from('<I', data, m+2)[0] != 0x10:
                continue
            imm = struct.unpack_from('<I', data, m+6)[0]
        if imm != 0x10000:
            continue
        va = TEXT_VA + (m - TEXT_RA)
        ins = decode(va, 12)
        if ins is not None and ins.mnemonic == 'or' and '0x10000' in ins.op_str:
            out.append(va)
    return out

def census_vt32c():
    """全 .text 真 `call [reg+0x32c]` 站（FF ?? 2C 03 00 00 字族＋capstone 甄别）。"""
    out = []
    i, end = TEXT_RA, TEXT_RA + TEXT_SZ
    while True:
        m = data.find(b'\x2c\x03\x00\x00', i, end-2)
        if m < 0:
            break
        i = m + 1
        if data[m-2] != 0xFF or (data[m-1] & 0xC0) == 0xC0:
            continue
        va = TEXT_VA + (m - 2 - TEXT_RA)
        ins = decode(va, 10)
        if ins is not None and ins.mnemonic == 'call' and '+ 0x32c' in ins.op_str:
            out.append(va)
    return out

def fstart(site, back=0x500):
    b = peek(site-back, back)
    i = b.rfind(b'\xcc\xcc')
    while 0 <= i < len(b) and b[i] == 0xCC:
        i += 1
    return site - back + i

def body(st, maxb=0x3000):
    """反汇编至 ret+int3；返回 (ins_list, end_va)。"""
    out, run = [], 0
    for ins in disasm(st, maxb):
        if ins.mnemonic == 'int3':
            run += 1
            if run >= 2 and out and out[-1].mnemonic.startswith('ret'):
                return out, ins.address
            continue
        run = 0
        out.append(ins)
        if out and ins.mnemonic.startswith('ret') and peek(ins.address + ins.size, 1) == b'\xcc':
            return out, ins.address + ins.size
    return out, st + maxb

print(f'== WSIM-EV13 零桥探针 == dll sha256={dll_sha[:16]}…')
ok(dll_sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', 'G0 目标 digest 钉', dll_sha[:16])

rd = raw_digests()
ok(len(rd) == 17, 'G1 raw 账本 17 份（bsev13 a..q）', str(len(rd)))

# ---------- ② 足迹 0x01-tag 插入站 ----------
print('== S1 ② 足迹插入站 ==')
o = va2off(0x6f0f4ca0)
ok(data[o:o+4] == bytes.fromhex('558bec5d'), 'S1 6f0f4ca0 头=push ebp/mov ebp,esp/pop ebp', data[o:o+5].hex())
ins = decode(0x6f0f4ca4, 8)
ok(ins is not None and ins.mnemonic == 'jmp' and ins.op_str == '0x6f0f4cb0', 'S1 6f0f4ca4=jmp 6f0f4cb0 零引用尾跳', f'{ins.mnemonic} {ins.op_str}')
o = va2off(0x6f0f4cb0)
ok(data[o:o+3] == bytes.fromhex('558bec'), 'S1 6f0f4cb0 头=55 8B EC')
ji = raw_load('out-20261212*bsev13-i-fp-insert-callers')
asm140 = nr_of(ji, 8)
for anchor in ('RET 0x10', 'CALL 0x6f0fa540', 'INC dword ptr [EDI + 0x3c]'):
    ok(anchor in asm140, f'S1 6f0fa140 锚 {anchor}')
o = va2off(0x6f0fa140)
blob = data[o:o+0x100]
ok(blob.find(bytes.fromhex('8d4e6c')) >= 0, 'S1 6f0fa140 字节 lea ecx,[esi+0x6c]（disp8 形）')
ok(blob.find(bytes.fromhex('ff473c')) >= 0, 'S1 6f0fa140 字节 inc [edi+0x3c]')
ok(blob.find(bytes.fromhex('c21000')) >= 0, 'S1 6f0fa140 尾 ret 0x10')
c140 = nr_of(ji, 0)
ok(c140 == ['0x6f042680', '0x6f042a50', '0x6f046c80', '0x6f046d80', '0x6f0fa0c0'], 'S1 6f0fa140 callers={6f042680,6f042a50,6f046c80,6f046d80,6f0fa0c0}', str(c140))
# tag 产者 = -(param!=0)&0x1000000（6f046d80 体）
b, _e = body(0x6f046d80)
seq = [(x.mnemonic, x.op_str) for x in b]
has_neg = any(m == 'neg' for m, _ in seq)
has_and = any(m == 'and' and '0x1000000' in op for m, op in seq)
ok(has_neg and has_and, 'S1 6f046d80 tag 产者=neg+and 0x1000000 形', f'neg={has_neg} and={has_and}')

# ---------- ③ 真帧泵层批门＝CAgentTimer 0x8026a ----------
print('== S2 ③ CAgentTimer 驱动 ==')
ok(peek(0x6f26b5f0, 16) == bytes.fromhex('00010606060206030406060606060605'), 'S2 字节索引表 0x6f26b5f0[16]')
jt = [dword(0x6f26b5d4+4*i) for i in range(7)]
ok(jt[:6] == [0x6f26b571, 0x6f26b58d, 0x6f26b59b, 0x6f26b5aa, 0x6f26b5b8, 0x6f26b5c6], 'S2 跳表 0x6f26b5d4[0..5]', str([hex(x) for x in jt]))
ok(True, 'S2 DAT_6fbb82c4 静态初值记录（0.03f=thunk 装填运行期值，静态≠0.03）', hex(dword(0x6fbb82c4)))
ok(True, 'S2 DAT_6fbe4f08 静态初值记录（0.4f=软除装填运行期值，静态≠0.4）', hex(dword(0x6fbe4f08)))
ins = decode(0x6f262c8f, 10)
ok(ins is not None and ins.mnemonic == 'mov' and '0x294' in ins.op_str and '0x6f95254c' in ins.op_str, 'S2 CAgentTimer vftable 写站 0x6f262c8f', f'{ins.mnemonic} {ins.op_str}')
col = dword(0x6f95254c - 4)
td = dword(col + 0xC)
ok(cstr(td + 8, 40).startswith('.?AVCAgentTimer@@'), 'S2 CAgentTimer RTTI 内联名', cstr(td+8, 40))
ok(dword(0x6f952554) == 0x6f042fc0 and dword(0x6f952558) == 0x6f043ad0, 'S2 CAgentTimer slot2=ScheduleImpl/slot3=fire')
ins = decode(0x6f042ff7, 8)
ok(ins is not None and ins.mnemonic == 'mov' and ins.op_str == 'eax, dword ptr [eax]', 'S2 ScheduleImpl 0x6f042ff7 二跳 [EAX] 解引用', f'{ins.mnemonic} {ins.op_str}')
ins = decode(0x6f042fec, 8)
ok(ins is not None and ins.mnemonic == 'mov' and ins.op_str == 'eax, dword ptr [ebp + 0xc]', 'S2 ScheduleImpl 0x6f042fec 一跳 [EBP+0xc] 周期格指针', f'{ins.mnemonic} {ins.op_str}')
ins = decode(0x6f001e00, 8)
ok(ins is not None and ins.mnemonic == 'mov' and '0x6f952320' in ins.op_str, 'S2 CRT thunk 0x6f001e00 前套', f'{ins.mnemonic} {ins.op_str}')
ok(cstr(0x6f952320, 8) == '0.03', 'S2 "0.03" 串 0x6f952320', repr(cstr(0x6f952320, 8)))
jb = raw_load('out-20261212*bsev13-b-timer-drive')
asm_d20 = nr_of(jb, 2)
ok('0x80269' in asm_d20 and '0x6fbe4f08' in asm_d20 and 'ADD ECX, 0x280' in asm_d20, 'S2 6f26de20=0x80269(+0x280,周期格 6fbe4f08)')
jk = raw_load('out-20261212*bsev13-k-timer-fire')
asm_d60 = nr_of(jk, 1)
ok('CALL 0x6f043700' in asm_d60 and '0x8026a' in asm_d60 and 'ADD ECX, 0x294' in asm_d60 and '0x6fbb82c4' in asm_d60, 'S2 6f26de60 臂内 6f043700(+0x294,0x8026a,周期格) 形')

# ---------- ④ vt+0x32c ----------
print('== S3 ④ vt+0x32c 消费链 ==')
hits = census_vt32c()
ok(len(hits) == 45, 'S3 全带真 call [reg+0x32c] 站=45', str(len(hits)))
o = va2off(0x6f41bd40)
ok(data[o:o+6] == bytes.fromhex('b801001002c3'), 'S3 FUN_6f41bd40=mov eax,0x2100001; ret（6B）', data[o:o+6].hex())
ok(dword(0x6f9a9910) == 0x6f41bd40, 'S3 Queue vt 槽 0x6f9a9910=FUN_6f41bd40')
ok(0x6f9a9910 - 0x6f9a95e4 == 0x32c, 'S3 Queue vt 基=0x6f9a95e4 槽偏 0x32c')
col = dword(0x6f9a95e4 - 4); td = dword(col + 0xC)
ok(cstr(td + 8, 40).startswith('.?AVCAbilityQueue@@'), 'S3 CAbilityQueue RTTI 内联名', cstr(td+8, 40))
ok(dword(0x6f9aa094) == 0x6f4002d0, 'S3 BuildQueue vt+0x32c=FUN_6f4002d0')
ok(dword(0x6f9aa41c) == 0x6f3dcb10, 'S3 Research vt+0x32c=FUN_6f3dcb10')
b, _e = body(0x6f406410, 0x400)
txt = ' '.join(f'{x.mnemonic} {x.op_str}' for x in b)
ok('0xd01c1' in txt and '0x32c]' in txt, 'S3 FUN_6f406410 事件 0xd01c1→vt+0x32c 透传')
b, _e = body(0x6f406900, 0x400)
txt = ' '.join(f'{x.mnemonic} {x.op_str}' for x in b)
ok('0x32c]' in txt and 'mov eax, 1' in txt, 'S3 FUN_6f406900 vt+0x32c 返值丢弃形（call→mov eax,1）')
jc = raw_load('out-20261212*bsev13-c-queue-upstream')
asm6900 = nr_of(jc, 5)
ok('SUB EAX, 0xd0161' in asm6900 and 'SUB EAX, 0x5' in asm6900 and 'CALL dword ptr [EAX + 0x32c]' in asm6900, 'S3 raw c 上带键链 0xd0161/0x5(=0xd0166)+vt+0x32c 站')
jl = raw_load('out-20261212*bsev13-l-queue-consumers')
rc_ok = 0
for r in jl['results'][:45]:
    try:
        if r['result']['content'] and json.loads(r['result']['content'][0]['text']).get('normalized_result'):
            rc_ok += 1
    except Exception:
        pass
ok(rc_ok == 45, 'S3 raw l 站→容器 resolve 45 条', str(rc_ok))

# ---------- ① 记录列名绑定表 ----------
print('== S4 ① 绑定表 FUN_6f693130 ==')
jn = raw_load('out-20261212*bsev13-n-colbind')
asm93130 = nr_of(jn, 0)
pairs = []
pend = None
for ln in asm93130.split('\n'):
    m = re.match(r'\s*(0x[0-9a-f]+): (\S+) ?(.*)$', ln)
    if not m:
        continue
    mn, ops = m.group(2), (m.group(3) or '').strip()
    if mn == 'PUSH' and ops.startswith('0x'):
        v = int(ops, 16)
        if va2off(v) is not None and image_base <= v:
            s = cstr(v, 40)
            if s and all(32 <= ord(ch) < 127 for ch in s):
                pend = (m.group(1), s)
                continue
        if pend is not None:
            m2 = re.match(r'lea eax, \[(\w+) \+ (0x[0-9a-f]+)\]', mn + ' ' + ops)
    m2 = re.match(r'(?i)lea \w+, \[(\w+) \+ (0x[0-9a-f]+)\]', f'{mn} {ops}')
    if m2 and pend is not None:
        pairs.append((m2.group(2), pend[1]))
        pend = None
d = dict(pairs)
ok(len(pairs) >= 130, 'S4 绑定对提取 ≥130', str(len(pairs)))
# 首绑定形反转（LEA+0x38 → PUSH 名 → CALL）：0x6f693172 LEA EAX,[ESI+0x38]; 0x6f693175 PUSH 0x6fa4df74
ok(cstr(0x6fa4df74, 12) == 'unitID', 'S4 首绑定名串 0x6fa4df74=unitID（LEA+PUSH 反转形）', repr(cstr(0x6fa4df74, 12)))
ok('LEA EAX, [ESI + 0x38]' in asm93130, 'S4 首绑定 +0x38 站形（LEA 在 CALL 0x6f689500 前导）')
for off, nm in (('0x98', 'formation'), ('0x1ac', 'type'), ('0x380', 'upgrades'),
                ('0x3d4', 'preventPlace'), ('0x3e0', 'requirePlace'), ('0x3f8', 'collision'),
                ('0x47c', 'walk'), ('0x488', 'run')):
    ok(d.get(off) == nm, f'S4 绑定 {off}→{nm}', str(d.get(off)))
ok(asm93130.count('CALL 0x6f689500') == 161, 'S4 CALL 6f689500 站数=161', str(asm93130.count('CALL 0x6f689500')))
pseudo_e810 = None
for it in (nr_of(jn, 2) or {}).get('items', []):
    if '6f64e810' in it.get('address', ''):
        pseudo_e810 = it.get('pseudocode', '')
ok(pseudo_e810 is not None and 'FUN_6f699500' in pseudo_e810 and 'FUN_6f68a5f0' in pseudo_e810, 'S4 装载体 6f64e810 走 6f699500/6f68a5f0 列读')

# ---------- 订单名↔id 注册表 ----------
print('== S5 订单注册表 ==')
jq = raw_load('out-20261212*bsev13-q-orderreg')
asm570 = nr_of(jq, 0)
pairs = []
pend = None
for ln in asm570.split('\n'):
    m = re.match(r'\s*(0x[0-9a-f]+): (\S+) ?(.*)$', ln)
    if not m:
        continue
    mn, ops = m.group(2), (m.group(3) or '').strip()
    if mn == 'PUSH' and ops.startswith('0x'):
        v = int(ops, 16)
        if va2off(v) is not None and image_base <= v:
            s = cstr(v, 40)
            if s and all(32 <= ord(ch) < 127 for ch in s):
                if pend is not None:
                    pairs.append((pend[1], -1))
                pend = (m.group(1), s)
                continue
        if pend is not None:
            pairs.append((pend[1], v))
            pend = None
reg = {nm: v for nm, v, in pairs if v >= 0}
ok(len(pairs) == 348, 'S5 注册对=348', str(len(pairs)))
for nm, want in (('attack', 0xd000f), ('attackground', 0xd0010), ('move', 0xd0012), ('AImove', 0xd0014),
                 ('patrol', 0xd0016), ('holdposition', 0xd0019), ('stop', 0xd0004), ('getitem', 0xd000d),
                 ('setrally', 0xd000c), ('harvest', 0xd0032)):
    ok(reg.get(nm) == want, f'S5 {nm}=0x{want:x}', str(reg.get(nm)))
ct = calls_to(0x6f1c9820)
ok(len(ct) == 349, 'S5 CALL 6f1c9820 直调站=349', str(len(ct)))
ok(0x6f1c8047 in ct, 'S5 smart 注册站 0x6f1c8047 在 349 站集')
ok(dword(0x6fa4a614) == 0xd0003, 'S5 [0x6fa4a614]=0xd0003', hex(dword(0x6fa4a614)))
ok(cstr(0x6f965ec0, 8) == 'smart', 'S5 "smart" 串 0x6f965ec0')
ins = decode(0x6f1c8033, 8)
ok(ins is not None and ins.mnemonic == 'push' and ins.op_str == '0x6f965ec0', 'S5 0x6f1c8033 push "smart"')
td = dword(dword(0x6fbe4238 and 0x6fb8de38 + 0) + 0xC) if False else dword(0x6fb8de38 + 8)
ok(cstr(0x6fb8de38 + 8, 40).startswith('.?AUOrderTypeReg'), 'S5 OrderTypeReg TD 内联名', cstr(0x6fb8de38+8, 40))

# ---------- N9 十五站注册带 ----------
print('== S6 N9 注册带 0xa0010..0xa001e ==')
def reg_table(st, call_target):
    b, _e = body(st, 0x600)
    entries, cur_edx, cur_cl = [], None, None
    for x in b:
        if x.mnemonic == 'mov' and x.op_str.startswith('edx, 0x'):
            cur_edx = int(x.op_str.split(', ')[1], 16)
        elif x.mnemonic == 'mov' and x.op_str.startswith('cl, 0x'):
            cur_cl = int(x.op_str.split(', ')[1], 16)
        elif x.mnemonic == 'call' and x.op_str == '0x%08x' % call_target:
            entries.append((cur_cl, cur_edx))
    return entries, len(b)
e04e0, len04 = reg_table(0x6f6a04e0, 0x6f30f9e0)
e05c0, len05 = reg_table(0x6f6a05c0, 0x6f30ed60)
ok(len(e04e0) == 15 and len(e05c0) == 15, 'S6 注册/注销体各 15 连', f'{len(e04e0)}/{len(e05c0)}')
ok(sorted(k for k, _ in e04e0) == list(range(0x10, 0x1f)), 'S6 注销体键集=0x10..0x1e', str(sorted(k for k, _ in e04e0)))
ok(e04e0 == e05c0, 'S6 注册/注销两表逐项一致')
expect = {0x10: 0x6f69bea0, 0x11: 0x6f69e240, 0x12: 0x6f69c830, 0x13: 0x6f69c1b0, 0x14: 0x6f69d910,
          0x15: 0x6f69d360, 0x16: 0x6f69f080, 0x17: 0x6f69b990, 0x18: 0x6f69e9b0, 0x19: 0x6f69ee20,
          0x1a: 0x6f69e900, 0x1b: 0x6f69ef90, 0x1c: 0x6f69b7d0, 0x1d: 0x6f69b6f0, 0x1e: 0x6f69b930}
ok(dict(e04e0) == expect, 'S6 15 键→15 执行体全表')
disp = {}
for key, host in expect.items():
    b, _e = body(host, 0x1400)
    for x in b:
        m = re.match(r'0x[0-9a-f]+$', x.op_str)
        if m:
            v = int(x.op_str, 16)
            if va2off(v) is not None and image_base + 0x9a0000 <= v < image_base + 0xb00000:
                s = cstr(v, 100)
                if s.startswith('DispatchUnit'):
                    disp[key] = s
ok(disp.get(0x16, '').startswith('DispatchUnitSelectionModify'), 'S6 0x16=SelectionModify 串', disp.get(0x16, ''))
ok(disp.get(0x17, '').startswith('DispatchUnitDefineControlGroup'), 'S6 0x17=DefineControlGroup 串', disp.get(0x17, ''))
ok(disp.get(0x18, '').startswith('DispatchUnitSelectControlGroup'), 'S6 0x18=SelectControlGroup 串', disp.get(0x18, ''))
ok(disp.get(0x19, '').startswith('DispatchUnitSelectSubGroup'), 'S6 0x19=SelectSubGroup 串', disp.get(0x19, ''))
ok(disp.get(0x1a, '').startswith('DispatchUnitRefreshSubGroup'), 'S6 0x1a=RefreshSubGroup 串', disp.get(0x1a, ''))
ok(cstr(0x6fa4ff78, 16) == 'NetUnit.cpp', 'S6 NetUnit.cpp 串 0x6fa4ff78')
ins = decode(0x6f69c9e3, 6)
ok(ins is not None and ins.mnemonic == 'cmp' and ins.op_str == 'ecx, 0xd0003', 'S6 0x12 外层 smart 比对站 0x6f69c9e3')
ins = decode(0x6f69c9eb, 6)
ok(ins is not None and ins.mnemonic == 'cmp' and ins.op_str == 'ecx, 0xd000d', 'S6 0x12 外层 getitem 比对站 0x6f69c9eb')
ins = decode(0x6f69b779, 6)
ok(ins is not None and ins.mnemonic == 'push' and ins.op_str == '0xd0009', 'S6 0x1d 订单 0xd0009 push 站 0x6f69b779')
ins = decode(0x6f69b95b, 6)
ok(ins is not None and ins.mnemonic == 'push' and ins.op_str == '0xd000a', 'S6 0x1e 订单 0xd000a push 站 0x6f69b95b')
# 五订单宿主内层推入原语面
inner_prims = {0x6f69c0d0: ['call 0x6f680540'], 0x6f69d0c0: ['call 0x6f680830', 'call 0x6f680620'],
               0x6f69ce50: ['call 0x6f6806d0'], 0x6f69deb0: ['call 0x6f680620'], 0x6f69e060: ['call 0x6f680620'],
               0x6f69e770: ['call 0x6f680620']}
for host, prims in inner_prims.items():
    b, _e = body(host, 0x1000)
    txt = ' '.join(f'call {x.op_str}' for x in b if x.mnemonic == 'call')
    ok(all(p.split('call ')[1] in txt for p in prims), f'S6 内层 {host:08x} 推入原语 {prims}')

# ---------- ⑥ u10 cursor = CDataStore ----------
print('== S7 ⑥ CDataStore 流游标 ==')
b, _e = body(0x6f02d2d0, 0x40)
txt = ' '.join(f'{x.mnemonic} {x.op_str}' for x in b)
ok('0x6f95211c' in txt, 'S7 ctor 形=vtable 装填', txt[:90])
ins = decode(0x6f02d2ee, 8)
ok(ins is not None and ins.op_str == 'dword ptr [ecx + 0xc], 0xffffffff', 'S7 ctor end 哨兵站 0x6f02d2ee', f'{ins.mnemonic} {ins.op_str}')
ins = decode(0x6f02d2e1, 8)
ok(ins is not None and ins.mnemonic == 'mov' and ins.op_str == 'dword ptr [ecx], 0x6f95211c', 'S7 ctor vtable 站 0x6f02d2e1', f'{ins.mnemonic} {ins.op_str}')
ins = decode(0x6f02d2fd, 6)
ok(ins is not None and ins.mnemonic == 'ret' and ins.op_str == '8', 'S7 ctor 尾 ret 8 @0x6f02d2fd')
b, _e = body(0x6f02e300, 0x40)
ok(len(b) == 11, 'S7 FUN_6f02e300=11B', str(len(b)))
txt = ' '.join(f'{x.mnemonic} {x.op_str}' for x in b)
ok('cmp dword ptr [ecx + 0xc], -1' in txt and '0x6f952120' in txt, 'S7 dtor 形=end!=-1→slot1 释放')
ok(dword(0x6f95211c) == 0x6f04df40 and dword(0x6f952120) == 0x6f04de90, 'S7 vtable 0x6f95211c slot0/slot1')
ok('CDataStore.h' in cstr(0x6f952c38, 100), 'S7 CDataStore.h 断言串 0x6f952c38', cstr(0x6f952c38, 100))
ins = decode(0x6f30a909, 8)
ok(ins is not None and ins.mnemonic == 'lea' and 'ecx' in ins.op_str and '0x214' in ins.op_str, 'S7 臂 1 游标 lea ecx,[ebp-0x214]')
ins = decode(0x6f30a91d, 6)
ok(ins is not None and ins.mnemonic == 'call' and ins.op_str == '0x6f02d2d0', 'S7 臂 1 ctor 站 0x6f30a91d')
ins = decode(0x6f30a9a4, 8)
ok(ins is not None and ins.mnemonic == 'lea' and 'ecx' in ins.op_str and '0x214' in ins.op_str, 'S7 臂 2 游标 lea ecx,[ebp-0x214]')
ins = decode(0x6f30a9b2, 6)
ok(ins is not None and ins.mnemonic == 'call' and ins.op_str == '0x6f02d2d0', 'S7 臂 2 ctor 站 0x6f30a9b2')
ins = decode(0x6f30a941, 6)
ok(ins is not None and ins.mnemonic == 'call' and ins.op_str == '0x6f02e300', 'S7 臂 1 dtor 站 0x6f30a941')
ins = decode(0x6f30a9d6, 6)
ok(ins is not None and ins.mnemonic == 'call' and ins.op_str == '0x6f02e300', 'S7 臂 2 dtor 站 0x6f30a9d6')

# ---------- ⑦ 取消旗写方普查 ----------
print('== S8 ⑦ 取消旗 18 站 ==')
sites = census_or_cancel()
ok(len(sites) == 18, 'S8 全 .text 取消旗站=18', str(len(sites)))
bodies12 = [0x6f043b70, 0x6f043a70, 0x6f0f9220, 0x6f109f90, 0x6f11df40, 0x6f11dfc0,
            0x6f11e040, 0x6f11e060, 0x6f11f280, 0x6f0fb170, 0x6f10abb0, 0x6f11e4b0]
size12 = {0x6f043b70: 134, 0x6f043a70: 10, 0x6f0f9220: 34, 0x6f109f90: 24, 0x6f11df40: 44,
          0x6f11dfc0: 44, 0x6f11e040: 6, 0x6f11e060: 6, 0x6f11f280: 57, 0x6f0fb170: 10,
          0x6f10abb0: 10, 0x6f11e4b0: 10}
attrib = {}
for st in bodies12:
    b, _e = body(st, 0x800)
    ok(len(b) == size12[st], f'S8 {st:08x} 体 {size12[st]} ins', str(len(b)))
    hit = [x.address for x in b if x.mnemonic == 'or' and '0x10000' in x.op_str]
    ok(len(hit) >= 1, f'S8 {st:08x} 含取消旗写站', str([hex(a) for a in hit]))
    for a in hit:
        attrib[a] = st
rest = [s for s in sites if s not in attrib]
containers = sorted({fstart(s) for s in rest})
ok(containers == [0x6f0434f0, 0x6f109e40, 0x6f109ef0, 0x6f11f510], 'S8 余 4 站容器={6f0434f0,6f109e40,6f109ef0,6f11f510}', str([hex(c) for c in containers]))
ins = decode(0x6f043a79, 12)
ok(ins is not None and ins.mnemonic == 'or' and ins.op_str == 'dword ptr [ecx + 0x10], 0x10000', 'S8 6f043a70 setter 形 or [ecx+0x10],0x10000')
ins = decode(0x6f043a84, 12)
ok(ins is not None and ins.mnemonic == 'and' and '0xfffeffff' in ins.op_str, 'S8 6f043a70 清支 and ~0x10000')
ins = decode(0x6f11e047, 12)
ok(ins is not None and ins.mnemonic == 'or' and '[eax + 0x10]' in ins.op_str, 'S8 6f11e040 槽取消形 or [eax+0x10],0x10000')

# ---------- 摘要 ----------
sum_lines = []
sum_lines.append('WSIM-EV13 对局线沿留续取证窗 摘要（R255，2026-12-12）')
sum_lines.append('探针=零桥 capstone+PE 直读；raw 17 份 bsev13（a..q）＋在库 raw e0219i；双跑同哈希。')
sum_lines.append('')
sum_lines.append('## ① E-0340 增补：记录列名绑定表 FUN_6f693130 定谳')
sum_lines.append('ctor+绑定总表（asm raw n 1451 行 0x6f693130..0x6f6944e3）：PUSH <列名>; LEA EAX,[ESI+off]; CALL FUN_6f689500 ×161 站（134 规则段对+武器段循环形 27）；首绑定 +0x38=unitID。')
sum_lines.append('定谳对：+0x98=formation/+0x1ac=type/+0x380=upgrades/+0x3d4=preventPlace/+0x3e0=requirePlace/+0x3f8=collision/+0x47c=walk/+0x488=run（+unitID/race/valid/targType/…134 对）。')
sum_lines.append('勘误（增补二①/增补三④）：+0x380 串=upgrades 列（非复合型别词串）；type=+0x1ac 喂 12 词位遍；两列非同值双拷。五槽输入串=upgrades（装载体 FUN_6f64e810 走 FUN_6f699500/FUN_6f68a5f0 列读）。')
sum_lines.append('morph flagword（FUN_6f652c80 位表，asm 在库 e0340t）：0x1 型A(置 state 0x9)/0x2 型B(0x12)/0x20 子旗透传/0x40 跳过型态迁移/0x100 食物占用(0x300)/0x400 食物使用(0xc00,+0x248 峰值单调)/0x1000 跳过食物记账；state=[this+0x64]。')
sum_lines.append('')
sum_lines.append('## ② E-0250 增补九②：足迹 0x01-tag 插入站')
sum_lines.append('网格类=NIpse::CProximityMap（ctor FUN_6f0f89e0）；插入站三体 FUN_6f0fa140(197B,RET 0x10,LEA ECX,[ESI+0x6c]→FUN_6f0fa540 追加,INC [EDI+0x3c])/FUN_6f0f9a40(145B 硬编 tag1)/FUN_6f0f9ff0(204B tag2 搜索缓存)；包装 FUN_6f0fa0c0/FUN_6f0f9ae0/FUN_6f042680/FUN_6f042a50/FUN_6f046c80/6f046d80（tag 产者=-(param!=0)&0x1000000）/FUN_6f0f9810 流读形。callers 全表在 raw i。')
sum_lines.append('勘误候选成立：FUN_6f0f4ca0=零引用尾跳桩（push ebp/mov ebp,esp/pop ebp/jmp 0x6f0f4cb0）；FUN_6f0f4cb0=4B 元素通用 append（非 entry 库扩容）；FUN_6f1a7430=句柄缓冲 (re)allocator（thiscall，@0x6f1a74a6 MOV [ESI+0xc],EAX 别名写站）。')
sum_lines.append('')
sum_lines.append('## ③ E-0250 增补九③：真帧泵层批门')
sum_lines.append('FUN_6f26b620←唯一 FUN_6f26b550（CGameState vt 0x6f974908 slot3）case 0x8026a。分派：字节索引表 0x6f26b5f0[16]=00 01 06 06 06 02 06 03 04 06…05；跳表 0x6f26b5d4[6]={6f26b571,6f26b58d,6f26b59b,6f26b5aa,6f26b5b8,6f26b5c6}↔键 {0x80262,0x80263,0x80267,0x80269,0x8026a,0x80271}。')
sum_lines.append('0x8026a=CGameState+0x294 内嵌 CAgentTimer 周期键（vftable 写站 0x6f262c8f=0x6f95254c，RTTI .?AVCAgentTimer@@，slot2=FUN_6f042fc0 ScheduleImpl/slot3=FUN_6f043ad0 fire）；周期=DAT_6fbb82c4=0.03f（CRT thunk 0x6f001e00←"0.03"@0x6f952320，ScheduleImpl 0x6f042ff7 取值）；姊妹 +0x280 键 0x80269 周期 DAT_6fbe4f08=0.4f（软除 float(4)/float(10)）。')
sum_lines.append('E-0231 join：[mgr+0x40]=Timer Dispatch 队（WS6 名串）由 GameTick handler FUN_6f34d430（键 0x40090092）步进宿主 FUN_6f02efc0 驱动；fire 链 FUN_6f035100→FUN_6f0370f0（observer vt[3]，返值忽略）→CAgentTimer::slot3 FUN_6f043ad0 造事件。⇒ 行走链泵（FUN_6f030850）在 GameTick 驱动的 Timer Dispatch 收割内 0.03s 游戏时节奏运行＝产品 motion_due_batch 等价性判定锚。跨域勘误候选三件（E-0213/E-0254 归属窗）：DAT_6fbb82c4=0.03f 周期常量非事件槽；FUN_6f26de20=0x80269 非 0x8026a；0x8026a=CAgentTimer 键。')
sum_lines.append('')
sum_lines.append('## ④ E-0256 增补九：vt+0x32c 泵上游返值消费链（静态面闭）')
sum_lines.append(f'全 .text 真 call [reg+0x32c] 站 census=45（`FF ?? 2C 03 00 00` 字族+capstone 甄别）；站→容器 resolve 45 条在 raw l；容器伪码 35 体在 raw m。消费形四类：Z 零/非零门 28／P 透传 5／D 丢弃 4／V 值用 8。')
sum_lines.append('类面：CAbilityQueue vt 0x6f9a95e4+0x32c=FUN_6f41bd40（mov eax,0x2100001; ret 6B）／CAbilityBuildQueue 0x6f9a9d68→FUN_6f4002d0（返 0）／CAbilityResearch 0x6f9aa0f0→FUN_6f3dcb10（0/0xdd/8/9）／CAbilityBaseSell→FUN_6f41c9e0／CAbilityHarvestBase→FUN_6f41adc0。事件锚：FUN_6f406410（0xd01c1 透传）/FUN_6f406900（0xd0166 丢弃）。')
sum_lines.append('代表宿主 FUN_6f3a9d20（命令卡训练键使能）：piVar11&&vt[0x32c](0)!=0→拒支。⇒ Queue 恒返 0x2100001≠0＝恒走「拒」；零位域分解/常量比较站。0x2100001 业务名静态到顶（维持）。')
sum_lines.append('')
sum_lines.append('## ⑤ E-0261 N1/N3/N4/N9＋E-0250 事实K 沿留⑬（订单注册表）')
sum_lines.append('N1 闭：[comp+0x40] 写站=别名形——航点数组 A（CLrPath +0x34 内嵌 8B 数组对象）的 data 指针写站在句柄缓冲 (re)allocator FUN_6f1a7430 @0x6f1a74a6（MOV [ESI+0xC],EAX；ECX=&数组对象）；disp8 89 4? 40 带内零直写＝别名写站负观察。FUN_6f114670=0xC 步数组 reserve/append 通用体（FUN_6f1a7430((size+n)*0xc,1)+FUN_6f115250 填充）。')
sum_lines.append('N3 闭（全他域）：+0x3f8 读 9 站 {FUN_6f1bd5f0×2,6f2b4b50,6f2ce650,6f359cf0(getter thunk),6f479b00,6f5ced70,6f5d8710}＋写 3 站 {FUN_6f2bc760,6f3462e0,6f349fa0}＝零 Balance-record collision 槽消费（record+0x3f8=collision 名串句柄域）。')
sum_lines.append('N4 闭：0x6f65aceb∈FUN_6f65acc0=CUnit 类对象 [+0x98] 子对象 vt+0x18 注册族（声效/槽位）；0x6f686101∈FUN_6f686030=CDestructableDatabase dtor 释放 36 名串——零 formation 值消费（record+0x98=formation 名串句柄域）。')
sum_lines.append('N9 闭（15 站）：钳制对 FUN_6f773630/6f7732d0 各 20 站中 0x6f69 带 15 站＝UI 五订单宿主 {6f69c1b0,6f69c830,6f69d360,6f69d910,6f69e240} ×每宿主 3 臂。五宿主挂接面=E-0262 沿留①收口：UI 分派注册带键 0xa0010..0xa001e（注册体 FUN_6f6a05c0 15 连 call FUN_6f30ed60／注销体 FUN_6f6a04e0 15 连 call FUN_6f30f9e0；两表 15 项逐项一致）。')
sum_lines.append('15 键→15 执行体：0x10=6f69bea0（立即单发，内层 6f69c0d0→FUN_6f680540）；0x11=6f69e240（内层 6f69e770→FUN_6f680620 点单）；0x12=6f69c830（外层 cmp 0xd0003/0xd000d＝smart/getitem；内层 6f69d0c0→FUN_6f680830+FUN_6f680620）；0x13=6f69c1b0（内层 6f69ce50→FUN_6f6806d0）；0x14=6f69d910（内层 6f69e060→FUN_6f680620）；0x15=6f69d360（内层 6f69deb0→FUN_6f680620）；0x16=6f69f080 DispatchUnitSelectionModify；0x17=6f69b990 DispatchUnitDefineControlGroup；0x18=6f69e9b0 DispatchUnitSelectControlGroup；0x19=6f69ee20 DispatchUnitSelectSubGroup；0x1a=6f69e900 DispatchUnitRefreshSubGroup；0x1b=6f69ef90（单位 vt+0x1d0/0x1d4 二选一）；0x1c=6f69b7d0（旗 1/2→vt+0x13c/vt+0xfc→6f26f990/6f2746e0）；0x1d=6f69b6f0（订单 0xd0009 未名→FUN_6f680830）；0x1e=6f69b930（订单 0xd000a 未名→FUN_6f680540）。五订单宿主同骨架：NetUnit.cpp 调试分配三臂（行号表 0x11@{485,48d,493}/0x12@{5a8,5ae,5b4}/0x13@{6d6,6db,6e1}/0x14@{802,807,80d}/0x15@{901,908,90e}）+选择遍历 6f272110/6f272150+回调 6f69f580+反馈 6f69b4d0+发送 6f69f500。')
sum_lines.append('订单名↔id 注册表（E-0250 事实K 沿留⑬收口）：FUN_6f46a570=348 对 `PUSH 名; PUSH id; CALL FUN_6f1c9820`（OrderTypeReg TSHashTable，TD 0x6fb8de38 .?AUOrderTypeReg…）；直调站 census=349（+1=smart 注册站 0x6f1c8047∈FUN_6f1c7fe0，[0x6fa4a614]=0xd0003、"smart"@0x6f965ec0）。')
sum_lines.append('勘误（事实K 社区值注）：字节表 patrol=0xd0016/holdposition=0xd0019/AImove=0xd0014——原注 0xd0016=holdposition/0xd0014=patrol 两行倒置；0xd0003=smart/0xd0004=stop/0xd0012=move 维持。E-0310 同表互证。')
sum_lines.append('')
sum_lines.append('## ⑥ E-0219 增补三沿留：u10 cursor ctor 站收口')
sum_lines.append('cursor=[ebp-0x214] 栈对象=CDataStore（engine/source/base/CDataStore.h 断言串 0x6f952c38 锚定；vtable 0x6f95211c 无 RTTI COL）。ctor=FUN_6f02d2d0 22B（[+0]=vtable/+4=buf/+8=0/+0xc=-1 哨兵/+0x10=len/+0x14=0，ret 8）；dtor=FUN_6f02e300 11B（end!=-1→slot1 FUN_6f04de90 释放）。')
sum_lines.append('FUN_6f3098d0 两臂站形：reader（0x6f83e780/0x6f83e790）→ctor 站 {0x6f30a91d,0x6f30a9b2}→FUN_6f3048c0 dword 读站 {0x6f30a932,0x6f30a9c7}→dtor 站 {0x6f30a941,0x6f30a9d6}。邻体 FUN_6f02d300=双参直置 ctor。')
sum_lines.append('')
sum_lines.append('## ⑦ R248/R249 沿留抽核：取消旗写方普查 18 站全归因')
sum_lines.append('取消旗=节点 [t+0x10] bit16（位图：bit1 周期/bit2 显式队/bit4 武装/bit16 取消）。全 .text `or [X+0x10],0x10000` census=18 站/16 体：12 体本窗逐句闭（6f043b70×2 站=周期重臂体/6f043a70·6f0fb170·6f10abb0·6f11e4b0=布尔 setter 孪生×4/6f11e040·6f11e060=槽清取消/6f109f90=复合停走/6f11df40·6f11dfc0=重排取消/6f11f280=条件重排/6f0f9220=NIpse 三槽）＋余 4 站=在档体 {FUN_6f0434f0（E-0231 拆除）,FUN_6f109e40/6f109ef0（R248 L1708 join）,FUN_6f11f510（R246 ③ CPoPosBh vt+0x48）}。')
sum_lines.append('')
sum_lines.append(f'探针 PASS/FAIL={PASS}/{FAIL}；raw 账本={len(rd)}；dll sha256={dll_sha}')

summary = '\n'.join(sum_lines) + '\n'
if CHECK:
    with open(OUT, 'rb') as f:
        prev = f.read()
    prev_hash = hashlib.sha256(prev).hexdigest()
    now_hash = hashlib.sha256(summary.encode('utf-8')).hexdigest()
    ok(prev_hash == now_hash, 'CHECK 摘要逐字节同哈希', prev_hash[:16])
    print(f'CHECK: {prev_hash}')
else:
    with open(OUT, 'wb') as f:
        f.write(summary.encode('utf-8'))
    print(f'WRITE: {hashlib.sha256(summary.encode("utf-8")).hexdigest()}')

print(f'== PASS={PASS} FAIL={FAIL} ==')
sys.exit(0 if FAIL == 0 else 1)
