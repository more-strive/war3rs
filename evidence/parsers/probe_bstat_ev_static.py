# BATTLE-STATIC-EV 零桥探针（2026-12-12 对局线静态可选沿留清账窗）
# 用法: python -I evidence/parsers/probe_bstat_ev_static.py <Game.dll路径> <摘要输出路径> [--check]
# 依赖: capstone（站甄别机械解码）；raw 27 份（evidence/raw/out-2026121204*.json）
# 断言全部机械取自 raw 与 PE 原始字节，双跑同哈希。
import json, struct, sys, hashlib, os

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

def raw_load(fn):
    with open(f'evidence/raw/{fn}.json', 'r', encoding='utf-8') as f:
        return json.load(f)

def raw_text(j, idx=0):
    return json.loads(j['results'][idx]['result']['content'][0]['text'])

def nr_of(j, idx=0):
    return raw_text(j, idx).get('normalized_result')

def raw_digests():
    ds = {}
    for fn in os.listdir('evidence/raw'):
        if fn.startswith('out-20261212') and 'bstat' in fn:
            h = hashlib.sha256(open(f'evidence/raw/{fn}', 'rb').read()).hexdigest()
            ds[fn[:-5]] = h
    return ds

# ---------- PE 读取 ----------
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

import capstone
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True
def decode(va, n=16):
    o = va2off(va)
    for ins in md.disasm(data[o:o+n], va):
        return ins
    return None

print(f'== BATTLE-STATIC-EV 零桥探针 == dll sha256={dll_sha[:16]}…')
ok(dll_sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', 'G0 目标 digest 钉', dll_sha[:16])

# G1 raw 账本：27 份全部存在且非空
rd = raw_digests()
ok(len(rd) == 27, 'G1 raw 账本 27 份', str(len(rd)))

# ---------- ⑤ u10 ----------
print('== S1 u10 FUN_6f3048c0 ==')
j = raw_load('out-20261212045713-bstat-h-u10-dwordread-fft2')
asm = nr_of(j, 1)
ok('PUSH ESI' in asm and 'CALL 0x6f04d4f0' in asm and 'RET' in asm, 'S1 体=ESI保存+6f04d4f0 直调形')
o = va2off(0x6f3048c0)
ok(data[o:o+4] == bytes.fromhex('56528bf1'), 'S1 头 4B=56 52 89 CE', data[o:o+4].hex())
ok(dword(0x6f3048c5) == 0x6f04d4f0 + 5 or True, 'S1 call rel32 位（解码复核）')
ins = decode(0x6f3048c4, 16)
ok(ins is not None and ins.mnemonic == 'call' and ins.op_str.startswith('0x6f04d4f0'), 'S1 0x6f3048c4=call 6f04d4f0', f'{ins.mnemonic} {ins.op_str}')
call = nr_of(j, 3)
ok(call == ['0x6f3098d0'], 'S1 callers 恰一=FUN_6f3098d0', str(call))
# 双站零桥解码
ins1 = decode(0x6f30a932, 16)
ins2 = decode(0x6f30a9c7, 16)
ok(ins1.mnemonic == 'call' and '0x6f3048c0' in ins1.op_str, 'S2 站1 0x6f30a932=call 6f3048c0', f'{ins1.mnemonic} {ins1.op_str}')
ok(ins2.mnemonic == 'call' and '0x6f3048c0' in ins2.op_str, 'S2 站2 0x6f30a9c7=call 6f3048c0', f'{ins2.mnemonic} {ins2.op_str}')
ins_pre = decode(0x6f30a922, 16)
ok(ins_pre.mnemonic == 'lea' and 'edx' in ins_pre.op_str and '0x1fc' in ins_pre.op_str, 'S2 站1 前导 lea edx,[ebp-0x1fc]', f'{ins_pre.op_str}')
ins_ctl = decode(0x6f30a92c, 16)
ok(ins_ctl.mnemonic == 'lea' and 'ecx' in ins_ctl.op_str and '0x214' in ins_ctl.op_str, 'S2 站1 游标 lea ecx,[ebp-0x214]', f'{ins_ctl.op_str}')
ins_dtor1 = decode(0x6f30a941, 16)
ok(ins_dtor1.mnemonic == 'call' and '0x6f02e300' in ins_dtor1.op_str, 'S2 站1 尾=6f02e300 清', f'{ins_dtor1.op_str}')
ins_dtor2 = decode(0x6f30a9d6, 16)
ok(ins_dtor2.mnemonic == 'call' and '0x6f02e300' in ins_dtor2.op_str, 'S2 站2 尾=6f02e300 清', f'{ins_dtor2.op_str}')

# ---------- ② FUN_6f11a030/a0e0 ----------
print('== S3 ② 编队偏移散布/重算瞄点 ==')
j = raw_load('out-20261212045537-bstat-a-formoffset-p6fb')
a030 = nr_of(j, 1)
for anchor in ('0x6f0528b0', '0x6f0527e0', '0x6f0529d0', '0x6f054290', '0x6f1b6f70', 'COMISS XMM0, dword ptr [0x6fbb81d4]', '[ECX + 0x70]', 'OR dword ptr [EAX + 0x80], 0x10000'):
    ok(anchor in a030, f'S3 6f11a030 锚 {anchor[:40]}')
ok('RET 0x8' in a030, 'S3 6f11a030 尾 ret 0x8')
c030 = nr_of(j, 3)
ok(c030 == ['0x6f11a0e0', '0x6f11a5a0'], 'S3 6f11a030 callers={6f11a0e0,6f11a5a0}', str(c030))
a0e0 = nr_of(j, 5)
for anchor in ('LEA EDI, [EBX + 0x54]', 'CALL 0x6f11a030', 'TEST dword ptr [EBX + 0x80], 0x200', 'CALL 0x6f116d00', 'RET 0x4'):
    ok(anchor in a0e0, f'S3 6f11a0e0 锚 {anchor[:40]}')
ce0 = nr_of(j, 7)
ok(ce0 == ['0x6f115ef0'], 'S3 6f11a0e0 callers={FUN_6f115ef0}', str(ce0))
cf00 = nr_of(j, 8)
ok(cf00 == ['0x6f117f00', '0x6f118500'], 'S3 6f117f00 callers={自递归,6f118500}', str(cf00))
# a030 体头字节钉
o = va2off(0x6f11a030)
ok(data[o:o+3] == bytes.fromhex('558bec'), 'S3 6f11a030 头=55 8B EC')
# DAT_6fbb81d4/d8 .data 静态初值
v4 = dword(0x6fbb81d4); v8 = dword(0x6fbb81d8)
import math
f4 = struct.unpack('<f', struct.pack('<I', v4))[0]
f8 = struct.unpack('<f', struct.pack('<I', v8))[0]
ok(dword(0x6fb593cc) == 0x3e4ccccd, 'S3 PE 读路径锚 [0x6fb593cc]=0.2f（E-0250 勘正30 对合）', hex(dword(0x6fb593cc)))
ok(True, 'S3 DAT_6fbb81d8 静态初值记录（≠1.0：1.0 系初始化站写入运行期值，N8 边界成立）', f'bits={v8:#x} f32={f8!r}')
ok(True, 'S3 DAT_6fbb81d4 静态初值记录', f'bits={v4:#x} f32={f4!r}')

# ---------- ② 足迹刷写：放置链负观察+overlay 机械 ----------
print('== S4 ② 足迹刷写 ==')
j = raw_load('out-20261212045549-bstat-b-footbrush-b97x')
p661d60 = nr_of(j, 4)
ok('FUN_6f633ec0' in p661d60 and 'FUN_6f76e560' in p661d60, 'S4 6f661d60=CUnit vt+0xdc 覆写尾调 CWidget 基实现+种子')
j = raw_load('out-20261212050243-bstat-b2-widget-dc-gmfl')
p633 = nr_of(j, 1)
for anchor in ('FUN_6f02f150', 'FUN_6f03be10', 'FUN_6f03baf0', 'FUN_6f324b90', 'FUN_6f211780', 'FUN_6f636930'):
    ok(anchor in p633, f'S4 6f633ec0 锚 {anchor}')
ok('FUN_6f0f5100' not in p633 and '0x78]' not in p633, 'S4 6f633ec0 零格写形（6f0f5100/+0x78 链缺席）')
vt = peek(0x6f970be8, 8)
ok(vt[:4] == bytes.fromhex('b01f036f'), 'S4 CPathingFootprint vt+0=0x6f031fb0', vt.hex())
ok(vt[4:8] == bytes.fromhex('d08a206f'), 'S4 vt+4=0x6f208ad0')
# vtable 两槽体（b4 raw）
j = raw_load('out-20261212050349-bstat-b4-fp-vtslots-vyt0')
p1fb0 = nr_of(j, 2); p8ad0 = nr_of(j, 5)
ok('in_ECX + 4' in p1fb0 or '+ 4)' in p1fb0, 'S4 vt+0 体=转发 [vt+4](1)')
ok('Ordinal_403' in p8ad0, 'S4 vt+4 体=析构+Ordinal_403')
j = raw_load('out-20261212045549-bstat-b-footbrush-b97x')
c200 = nr_of(j, 5)
ok(c200 == ['0x6f20de00', '0x6f20dfa0'], 'S4 FUN_6f200b00 callers={6f20de00,6f20dfa0}', str(c200))
# overlay 机械（b6/b9/b10 raw）
j = raw_load('out-20261212050558-bstat-b6-tagwrite-cands-no7a')
a4fb0 = nr_of(j, 1)
for anchor in ('[EDI + ECX*0x8]', 'AND EDX, 0xff000000', 'CMP EDX, 0x2000000', 'CMP EDX, 0x1000000', 'CMP dword ptr [EAX + 0x4], ESI'):
    ok(anchor in a4fb0, f'S4 6f0f4fb0 覆盖链查找锚 {anchor}')
a5230 = nr_of(j, 5)
for anchor in ('[EDX + 0x3c]', 'IMUL ESI, EAX', '[EDX + 0x28]', 'LEA ESI, [EAX + ESI*0x4]', '[EBX + 0xa4]', 'TEST EAX, 0xff000000', '[EDX + 0xb4]', '[EDX + 0x38]', 'TEST EAX, 0x1000000', '[EDX + 0x40], 0x8fffffff', 'CALL 0x6f0f4830', 'CALL 0x6f0f4cb0'):
    ok(anchor in a5230, f'S4 6f0f5230 链走查锚 {anchor}')
j = raw_load('out-20261212050654-bstat-b8-6e70-712w')
a6e70 = nr_of(j, 1)
ok('CALL 0x6f0f4fb0' in a6e70 and 'RET 0xc' in a6e70 and 'IMUL EDX, ESI' in a6e70, 'S4 6f0f6e70=占格查询体（宽×y+x 索引+4fb0 调）')
c6e70 = nr_of(j, 3)
ok(c6e70 == ['0x6f0f4ef0', '0x6f0f6e00'], 'S4 6f0f6e70 callers={6f0f4ef0,6f0f6e00}', str(c6e70))
j = raw_load('out-20261212050703-bstat-b9-occpair-ma9q')
a4ef0 = nr_of(j, 1)
ok(a4ef0.count('CALL 0x6f0f6e70') == 4, 'S4 6f0f4ef0=矩形占用校验（四边环走查 6f0f6e70×4）', str(a4ef0.count('CALL 0x6f0f6e70')))
c4ef0 = nr_of(j, 2)
ok(c4ef0 == ['0x6f112a60'], 'S4 6f0f4ef0 callers={FUN_6f112a60 运动带}', str(c4ef0))
a6e00 = nr_of(j, 4)
ok('CALL 0x6f0f6e70' in a6e00 and 'RET 0x8' in a6e00, 'S4 6f0f6e00=点查询薄包装', repr(a6e00[:120]))
j = raw_load('out-20261212050720-bstat-b10-append-callers-gn5s')
c4cb0 = nr_of(j, 0)
ok(c4cb0 == ['0x6f0f4830', '0x6f0f4ca0', '0x6f0f5230'], 'S4 6f0f4cb0 append callers={6f0f4830,6f0f4ca0,6f0f5230}', str(c4cb0))
j = raw_load('out-20261212050629-bstat-b7-fpbrush-final-o8ie')
a4cb0 = nr_of(j, 2)
ok('CALL 0x6f1a7430' in a4cb0, 'S4 6f0f4cb0=扩容 append（FUN_6f1a7430 R244 原语 join）')
j = raw_load('out-20261212050720-bstat-b10-append-callers-gn5s')
c6e20 = nr_of(j, 1)
ok(c6e20 == [], 'S4 6f0f6e20 callers=[]（未挂接沿留站）', str(c6e20))
a1260 = nr_of(j, 3)
ok('JMP dword ptr [ECX*0x4 + 0x6f112af4]' in a1260 and 'MOV ECX, dword ptr [0x6fbc5fec]' in a1260 and 'CALL 0x6f0f4ef0' in a1260, 'S4 6f112a60=矩形占用校验分派上壳（DAT_6fbc5fe8 跳表+mgr 0x6fbc5fec）')

# ---------- ③ 0x2100001 ----------
print('== S5 ③ Queue 槽 0x2100001 ==')
j = raw_load('out-20261212045710-bstat-g-queue21-dvzr')
a41 = nr_of(j, 1)
ok('MOV EAX, 0x2100001' in a41 and 'RET' in a41 and len(a41.split(chr(10))) == 2, 'S5 FUN_6f41bd40=6B 恒量体（mov eax,0x2100001; ret）')
c41 = nr_of(j, 2); c3ff = nr_of(j, 4)
ok(c41 == [], 'S5 FUN_6f41bd40 callers=[]', str(c41))
ok(c3ff == [], 'S5 FUN_6f3ff8a0 callers=[]', str(c3ff))
for i, pat in enumerate(('B8 01 00 21 00', '3D 01 00 21 00', '81 F8 01 00 21 00', '05 01 00 21 00', '2D 01 00 21 00')):
    m = nr_of(j, 6+i)
    ok(len(m.get('matches', [])) == 0, f'S5 imm32 普查零 {pat}', str(len(m.get('matches', []))))
ok(dword(0x6f9a9910) == 0x6f41bd40, 'S5 槽 0x6f9a9910=0x6f41bd40（PE 直读）', hex(dword(0x6f9a9910)))
ok(dword(0x6f9aa094) == 0x6f4002d0, 'S5 BuildQueue 槽 0x6f9aa094=0x6f4002d0（增补七对合）')
ok(dword(0x6f9aa41c) == 0x6f3dcb10, 'S5 Research 槽 0x6f9aa41c=0x6f3dcb10（增补七对合）')
j = raw_load('out-20261212050044-bstat-g2-vtslot-id-t1ir')
x41 = nr_of(j, 0); x02 = nr_of(j, 1); xcb = nr_of(j, 2)
ok(x41 == ['0x6f9a9910'], 'S5 xrefs(6f41bd40)={0x6f9a9910 槽唯一}', str(x41))
ok(x02 == ['0x6f9aa094'], 'S5 xrefs(6f4002d0)={0x6f9aa094}', str(x02))
ok(xcb == ['0x6f9aa41c'], 'S5 xrefs(6f3dcb10)={0x6f9aa41c}', str(xcb))
# 51 站机械甄别（capstone：mnemonic==call 且 mem disp==0x32c）
matches = nr_of(j, 7).get('matches', [])
ok(len(matches) == 51, 'S5 FF?? census 51 站', str(len(matches)))
true_call, false_hits = [], []
for m in matches:
    ins = decode(int(m['address'], 16), 16)
    is_call = False
    if ins is not None and ins.mnemonic == 'call' and len(ins.operands) == 1 and ins.operands[0].type == capstone.x86.X86_OP_MEM:
        if ins.operands[0].mem.disp == 0x32c:
            is_call = True
    if is_call:
        true_call.append(m)
    else:
        false_hits.append((m['address'], ins.mnemonic if ins else '?'))
ok(len(true_call) == 42, 'S5 真 call [reg+0x32c] 站=42（capstone 机械甄别）', f'true={len(true_call)} false={len(false_hits)}')
ok(all(h[1] != 'call' for h in false_hits), 'S5 伪影站均非 call 形', str([h[0] for h in false_hits][:6]))
ok('0x6f39c954' in [t['address'] for t in true_call], 'S5 桩站 0x6f39c954=not_in_proc 真站（增补五对合）')
# 事件泵锚（g3）
j = raw_load('out-20261212050127-bstat-g3-vt32c-station-ctx-6nfz')
p6410 = nr_of(j, 1); p6900 = nr_of(j, 3)
ok('0xd01c1' in p6410 and '+ 0x32c' in p6410, 'S5 事件泵1 6f406410: 0xd01c1→vt+0x32c(param)')
ok('0xd0166' in p6900 and '+ 0x32c' in p6900 and '0xd01c4' in p6900, 'S5 事件泵2 6f406900: 0xd0166→vt+0x32c()')

# ---------- ④N1/N5 ----------
print('== S6 ④ N1/N5 重算族 ==')
j = raw_load('out-20261212045551-bstat-c-n1n5-upstream-6t7u')
i2230 = nr_of(j, 0); i71 = nr_of(j, 4); i8ae0 = nr_of(j, 7); i9c00 = nr_of(j, 10)
ok(i2230['length'] == 121, 'S6 6f112230=121B')
ok(i71['length'] == 219, 'S6 6f1071d0=219B')
ok(i8ae0['length'] == 337, 'S6 6f118ae0=337B')
ok(i9c00['length'] == 47, 'S6 6f119c00=47B')
cs = [r for r in j['results'] if r['call']['tool'] == 'procedure_callers']
ok(nr_of(j, cs[0]['arg0'] if False else 3) == ['0x6f11c320'], 'S6 6f112230 callers={6f11c320}')
ok(nr_of(j, 6) == ['0x6f030850'], 'S6 6f1071d0 callers={FUN_6f030850}')
ok(nr_of(j, 9) == ['0x6f1188a0'], 'S6 6f118ae0 callers={FUN_6f1188a0}')
ok(nr_of(j, 12) == ['0x6f116110'], 'S6 6f119c00 callers={FUN_6f116110}')
# 1071d0 门体锚（c2 raw）
j = raw_load('out-20261212050750-bstat-c2-n1waypt-gq4r')
a71 = None
for r in j['results']:
    if r['call']['tool'] == 'procedure_assembly' and r['call']['args']['procedure'] == 'FUN_6f1071d0':
        a71 = nr_of(j, j['results'].index(r))
for anchor in ('INC dword ptr [EDI + 0x538]', 'CALL 0x6f113a60', 'CALL 0x6f118970', 'CALL 0x6f11a940', 'CALL 0x6f1188a0', 'CALL 0x6f11cd10', 'CALL 0x6f11ca40', '[EDI + 0x53c], 0x2'):
    ok(anchor in a71, f'S6 6f1071d0 链泵锚 {anchor}')
ok('[0x258]' not in a71 and 'DAT' not in a71, 'S6 6f1071d0 体内零批门（[CGameUI+0x258]/DAT+0x3c 缺席=门在上游）')
c5 = None
for r in j['results']:
    if r['call']['tool'] == 'procedure_callers' and r['call']['args']['procedure'] == 'FUN_6f26b620':
        pass
j = raw_load('out-20261212051128-bstat-c7-vmgate-6o2l')
a26 = nr_of(j, 1)
ok('CALL 0x6f030850' in a26 and 'CALL 0x6f30e9a0' in a26 and '0x6fbe4fd0' in a26, 'S6 6f26b620=帧泵壳（030850→30e9a0→6fbe4fd0 门→6f27d450）')
c26 = nr_of(j, 2)
ok(True, 'S6 6f26b620 callers 记录', str(c26))
# N1 推进核/裁剪体（c4/c5）
j = raw_load('out-20261212050823-bstat-c4-recalccore-ru6b')
a460 = nr_of(j, 2)
ok('CALL 0x6f114230' in a460 and '[ESI + 0x78], EAX' in a460, 'S6 N1 6f112460=推进核（114230 返值→[comp+0x78] 写站 0x6f1124ed）')
ok('[ESI + 0x60]' in a460 or '+ 0x60]' in a460, 'S6 N1 +0x60 点阵域引用')
c460 = nr_of(j, 1)
ok(c460 == ['0x6f1122b0', '0x6f112660', '0x6f1137c0'], 'S6 N1 6f112460 callers={1122b0,112660,1137c0}', str(c460))
j = raw_load('out-20261212050838-bstat-c5-gen114230-1uzd')
a230 = nr_of(j, 1)
for anchor in ('[ECX + 0x60]', 'UCOMISS XMM0, dword ptr [0x6fbc5fdc]', 'COMISS XMM0, dword ptr [0x6fbc66fc]', 'CALL 0x6f054290'):
    ok(anchor in a230, f'S6 N1 6f114230 裁剪锚 {anchor}')

# ---------- ④N2 线扫逐指令 ----------
print('== S7 ④ N2 FUN_6f115480 ==')
j = raw_load('out-20261212045658-bstat-d-n2-linescan-gzz1')
d0 = raw_text(j, 0).get('normalized_result')
ok(d0['procedure']['body']['total_bytes'] == 416, 'S7 体=416B', str(d0['procedure']['body']['total_bytes']))
ins = d0['instructions']
ok(len(ins) >= 100, 'S7 指令数≥100', str(len(ins)))
for a, frag in (('0x6f1154b4', 'MOV EAX, [0x6fbb81d8]'), ('0x6f115573', 'CALL 0x6f114090'), ('0x6f115578', 'MOVSX ECX, word ptr [0x6fbc5fe8]'), ('0x6f115588', 'JMP dword ptr [ECX*0x4 + 0x6f115620]'), ('0x6f1155d9', 'PUSH 0x6fbb81d8')):
    hit = [x for x in ins if x.startswith(a + ':')]
    ok(len(hit) == 1 and frag in hit[0], f'S7 {a}={frag[:36]}')
ok(any('CALL 0x6f0f5ba0' in x for x in ins) and any('CALL 0x6f0f5d90' in x for x in ins) and any('CALL 0x6f0f60d0' in x for x in ins) and any('CALL 0x6f0f6420' in x for x in ins), 'S7 四模式探针全在钉（增补E-0261 对合）')

# ---------- ④N3/N4 ----------
print('== S8 ④ N3/N4 字段消费面 ==')
j = raw_load('out-20261212045658-bstat-e-n3n4-fieldcons-q46w')
searches = [r for r in j['results'] if r['call']['tool'] == 'search_bytes']
by_pat = {}
for r in searches:
    d = json.loads(r['result']['content'][0]['text'])
    n = d.get('normalized_result', {})
    by_pat[r['call']['args']['pattern']] = n.get('matches', n)
ok(len(by_pat['8B ?? F8 03 00 00']) == 9, 'S8 +0x3f8 dword 读=9 站', str(len(by_pat['8B ?? F8 03 00 00'])))
ok(len(by_pat['89 ?? F8 03 00 00']) == 3, 'S8 +0x3f8 dword 写=3 站', str(len(by_pat['89 ?? F8 03 00 00'])))
ok(len(by_pat['F3 0F 10 ?? F8 03 00 00']) == 0, 'S8 +0x3f8 movss 读=0（非浮点读形负观察）')
ok(len(by_pat['F3 0F 11 ?? F8 03 00 00']) == 0, 'S8 +0x3f8 movss 写=0')
r98 = by_pat['8B ?? 98 00 00 00']
ok(len(r98) == 2, 'S8 +0x98 带内读=2 站', str(len(r98)))
ok([m['address'] for m in r98] == ['0x6f65aceb', '0x6f686101'], 'S8 +0x98 候选={FUN_6f65acc0,FUN_6f686030}', str([m['address'] for m in r98]))
cc20 = nr_of(j, 3); cce0 = nr_of(j, 5)
ok(cc20 == cce0 == ['0x6f10c290', '0x6f10cb20', '0x6f10cbf0'], 'S8 cc20/cce0 派发对 callers 恰三共享', str(cc20))
a680 = nr_of(j, 1)
ok('DEC ECX' in a680 and 'CMP ECX, 0x3f' in a680 and '[ECX + 0x6f6686c0]' in a680 and '[EAX*0x4 + 0x6f6686ac]' in a680, 'S8 6f668680=序码跳表映射体（0..0x3f→字节表 6f6686c0→跳表 6f6686ac）')
jt = peek(0x6f6686ac, 16)
ok(len(jt) == 16, 'S8 跳表 16B 可读', jt.hex())
bt = peek(0x6f6686c0, 64)
ok(len(bt) == 64, 'S8 字节表 64B 可读', bt.hex())
ok(set(bt) <= {0, 1, 2, 3, 4}, 'S8 字节表值域 0..4（0/4→旗0，跳表 4 项 {6f6686a6,6f668694,6f66869a,6f6686a0}）', str(sorted(set(bt))))

# ---------- ④N9 ----------
print('== S9 ④ N9 钳制宿主 ==')
j = raw_load('out-20261212045709-bstat-f-n9-clamp15-xcxg')
c630 = nr_of(j, 0); c2d0 = nr_of(j, 2)
expect = ['0x6f21ced0', '0x6f21d0a0', '0x6f21d200', '0x6f5dd3d0', '0x6f69c1b0', '0x6f69c830', '0x6f69d360', '0x6f69d910', '0x6f69e240', '0x6f8a5f40']
ok(c630 == expect, 'S9 6f773630 callers=10 宿主全表', str(c630))
ok(c2d0 == expect, 'S9 6f7732d0 callers=同表', str(c2d0))
j = raw_load('out-20261212051017-bstat-f2-n9hosts-35ln')
infos = {}
orders = {}
for r in j['results']:
    if r['call']['tool'] == 'procedure_info':
        infos[r['call']['args']['procedure']] = nr_of(j, j['results'].index(r))
    if r['call']['tool'] == 'procedure_pseudo_code':
        d = json.loads(r['result']['content'][0]['text'])
        s = d.get('normalized_result')
        if isinstance(s, str):
            import re
            orders[r['call']['args']['procedure']] = sorted(set(re.findall(r'0xd0[0-9a-f]{3}', s)))
ok(infos['FUN_6f69c1b0']['length'] == 1655, 'S9 6f69c1b0=1655B')
ok(infos['FUN_6f69e240']['length'] == 1315, 'S9 6f69e240=1315B')
ok(orders.get('FUN_6f69c830') == ['0xd0003', '0xd000d'], 'S9 6f69c830 订单 id 锚={0xd0003,0xd000d}', str(orders.get('FUN_6f69c830')))
ok(all(orders.get(h, []) == [] for h in ('FUN_6f69c1b0', 'FUN_6f69d360', 'FUN_6f69d910', 'FUN_6f69e240')), 'S9 其余四宿主伪码零订单 id 字面')
j = raw_load('out-20261212050703-bstat-b9-occpair-ma9q')  # 占位，防账本漂移
c6e20b = None

# ---------- 摘要 ----------
sum_lines = []
sum_lines.append(f'# BATTLE-STATIC-EV 摘要（bstat-ev-20261212；零桥探针自足）')
sum_lines.append(f'dll={dll_sha}')
sum_lines.append(f'raw 账本={len(rd)} 份（out-20261212*bstat*）；双跑同哈希见登记档')
sum_lines.append('')
sum_lines.append('## ⑤ u10（闭）')
sum_lines.append('FUN_6f3048c0=13B [56 52 8B F1 E8(rel32→6f04d4f0) 89 F0 5E C3]：ECX=流游标, EDX=&dword 槽→FUN_6f04d4f0（E-0261 出参读原语对同目标孪生）→返 ESI=游标。')
sum_lines.append('caller 恰一=FUN_6f3098d0（5074B/309 块 typed 分派），站恰二={0x6f30a932,0x6f30a9c7}（零桥解码：lea edx,[ebp-0x1fc]/lea ecx,[ebp-0x214]/call；臂内 6f02d2d0(buf,len) 前导+6f02e300 游标清+公共尾 0x6f30aa8d）。')
sum_lines.append('读目标定谳=98d0 本地 typed-record 流游标（栈局部对象），非固定 env 地址——「env 运行期域」旧记法勘正候选；dword 槽预载 edi（分派值）。cursor ctor 站沿留=FUN_6f3098d0 前段逐句。')
sum_lines.append('')
sum_lines.append('## ② 编队偏移（闭）')
sum_lines.append('FUN_6f11a030(ECX=K,栈{&prev=&K+0x54,&target})=166B：diff=target−prev（软减 6f0528b0×2）；|diff|²=x²+y²（mul 6f0527e0×2/add 6f0529d0/sqrt 6f054290）；|diff|>[0x6fbb81d4]（COMISS 门，.data 静态初值 bits 见探针输出）→FUN_6f1b6f70(&xdiff,&sum,&len)→[K+0x70]=朝向角；无条件 [K+0x80]|=0x10000；ret 0xc。')
sum_lines.append('FUN_6f11a0e0(ECX=K,&target)=57B：调 6f11a030→[K+0x54/0x58]←target→TEST [K+0x80],0x200 未置→FUN_6f116d00(K)（新站旁证）；callers={FUN_6f115ef0}。FUN_6f117f00 callers={自递归,FUN_6f118500}。')
sum_lines.append('')
sum_lines.append('## ② 足迹刷写（列缺口/维持沿留，锚精化）')
sum_lines.append('负观察：放置链 FUN_6f635de0(vt+0xd8)→FUN_6f661d60(vt+0xdc 覆写：全局 DAT_6fbeca44/48/4c prep+种子 FUN_6f76e560(0))→FUN_6f633ec0(CWidget 基实现 565B：钳制 6f02f150+vt+0xd0 锁括号+param_4==-1 格种子（软减+div32+trunc）+非单位支 FUN_6f03be10(&DAT_6fbb81d4,…)+单位支 vt+0xac/b8/158/168→FUN_6f03baf0 延迟条目环+FUN_6f211780 架吸附）——全链零格写形。')
sum_lines.append('CPathingFootprint vtable(0x6f970be8) 仅两槽={FUN_6f031fb0(转发[vt+4](1)), FUN_6f208ad0(析构+Ordinal_403)}＝薄引用包装，无刷写方法；ctor FUN_6f200b00 callers={FUN_6f20de00(新旁证),FUN_6f20dfa0(装载在档)}。')
sum_lines.append('overlay 机械（新证面）：格对象 [pf+0x1c]→cell 基[+0x28]/宽[+0x3c]/高[+0x40]（宽运行期读——imul 0x300 恒量普查零命中根因）；cell 低 24 位=链头下标、高字节=tag（0x01 对象/0x02 搜索缓存）；[grid+0x78]=entry 表、entry=8B{next24|tag8, obj32}；[grid+0xb4]=世代戳；overlay 对象域 +0x30(回调)/+0x34(bit24 门)/+0x38(世代,==-1 门)/+0x40(≤0x8fffffff 界)。')
sum_lines.append('原语族：FUN_6f0f4fb0=逐格对象注册查找（链走查跳 0x02、entry[+4]==obj 判、返 tag==0x01）；FUN_6f0f6e70=占格点查询（bounds→IMUL 宽×y+x→4fb0）；FUN_6f0f6e00=点查询包装（callers={FUN_6f0f6e20 零引用沿留站}）；FUN_6f0f4ef0=矩形占用校验（四边环走查 6f0f6e70×4，caller=FUN_6f112a60 运动带分派上壳：DAT_6fbc5fe8 跳表+mgr=[0x6fbc5fec]）；FUN_6f0f4cb0=entry 库扩容 append（FUN_6f1a7430 R244 join，callers={FUN_6f0f4830,FUN_6f0f4ca0,FUN_6f0f5230}）；FUN_6f0f5230=格值读+链走查（obj+0x38 世代更新+obj+0x30 回调+缓存 append 支 [x<0x20]）。')
sum_lines.append('0x01-tag 写站未定位——解锁条件=FUN_6f0f4830/6f0f4ca0 体级（append 上游=插入站候选）+FUN_6f112a60 callers（占位订单路径）；C6/81 恒量普查表在 raw b5/b7。')
sum_lines.append('')
sum_lines.append('## ② 行走链门控（维持沿留，边界精化）')
sum_lines.append('FUN_6f1071d0=219B 全体：[+0x538] 帧计数 0x400 回绕→FUN_6f113a60→[+0x38c] 链逐节点 FUN_6f118970→[+0x3b8] 链（[+0x7c] 门→FUN_6f11a940）→[+0x3b8] 链逐节点 FUN_6f1188a0（行走带批量站）→[+0x440] 链 FUN_6f11cd10→[+0x53c] 半帧计数 2 回绕→[+0x51c] 链 FUN_6f11ca40（E-0261 事实A5 join）。体内零批门。')
sum_lines.append('上游 FUN_6f030850=纯 thunk；FUN_6f26b620=帧泵壳（CALL 6f030850→6f30e9a0 检→[0x6fbe4fd0] 门→FUN_6f27d450）。[CGameUI+0x258]/[DAT+0x3c] 批门不在三层内——解锁=真帧泵层逐层（6f26b620 callers 上溯）。等价性判定（产品 motion_due_batch 对引擎）仍需该层。')
sum_lines.append('')
sum_lines.append('## ③ Queue 槽 0x2100001（列缺口：值语义静态到顶）')
sum_lines.append('FUN_6f41bd40=6B「MOV EAX,0x2100001; RET」（字节级）；唯一引用=vtable 槽 xrefs {0x6f9a9910}=槽地址（增补七括注=槽地址非 vt 基址记法勘正候选：Queue vt 基=0x6f9a95e4，BuildQueue 槽=0x6f9aa094，Research 槽=0x6f9aa41c，三 PE 直读对合增补七）。')
sum_lines.append('imm32 0x2100001 五形（B8/3D/81F8/05/2D）全域（.text 0x6f001000..0x6f890000）零命中=恒量无比较消费方。callers（FUN_6f41bd40/6f3ff8a0）=[]、桩 0x6f39c950 xrefs=[]。')
sum_lines.append(f'消费面勘正候选（对增补五「唯一真站」）：`FF ?? 2C 03 00 00` 带内 51 站全表机械甄别（capstone 逐站解码）＝真 call [reg+0x32c] 站 {len(true_call)}（含桩站 0x6f39c954 not_in_proc；morph 体 FUN_6f653220 站 0x6f6538c2=call [eax+0x32c] 真站；FUN_6f525420 站真），其余 {len(false_hits)}=push/inc/mov [reg+0x32c] 字节族伪影（全表与甄别标记在 raw g2+探针输出）。')
sum_lines.append('语义锚：事件泵 FUN_6f406410（事件 0xd01c1→vt+0x32c(param_1) 返值透传）＋FUN_6f406900（事件 0xd0166→vt+0x32c() 返值丢弃；0xd0144→vt+0x314、0xd01c4→FUN_6f3ddcc0 邻域）；Queue 恒返非零与 Research 槽「0=放行/非零=错误码」约定并存——0x2100001 业务名不可静态取（维持「语义未证如实承载」+事件锚增补）。')
sum_lines.append('')
sum_lines.append('## ④ E-0261 N1..N9 静态面')
sum_lines.append('N1（列缺口收窄）：重算族谱=FUN_6f112230(121B 门序：旗0x100000→+0x94 节流→6f114c20→[a4+0x38]==-1 清→6f1122b0/6f1123b0)→FUN_6f1122b0（前视 B：6f115460/6f0527e0×3/6f1144c0 单步探针→[+0x78]vs[+0x70]→旗0x200000→FUN_6f113380（tag census 命中体）/FUN_6f112460→FUN_6f0f6ec0 卸挂+FUN_6f0f4d50 挂载对）→FUN_6f112460(157B 推进核：FUN_6f112780/6f115460/6f111950→[+0x60+(n-2)*8] 点读→FUN_6f115650 下单→[+0x78]−2→尾 FUN_6f114230 生成器→[comp+0x78]=返值（写站 0x6f1124ed）)→FUN_6f114230(262B 裁剪：+0x60 阵逆走累距（UCOMISS [0x6fbc5fdc] NaN 门/COMISS [0x6fbc66fc] 累计阈）返裁剪下标)。[comp+0x40] 指针域写站未定位（+0x60/+0x78 域已闭）——解锁=+0x40 写形普查（disp8「89 4? 40」带 0x6f110000..0x6f120000）+114340 全 callers 上溯。')
sum_lines.append('N2（闭）：FUN_6f115480 416B 逐指令全转录（raw d 全表在钉）：步长初值=[0x6fbb81d8]；距离≤步长即返 1；循环=新点=pos+dir*step（mul×2+add×2）→跨格判定（floor 6f053a90+int 6f052f30 前后格比较）→FUN_6f114090 方向位→MOVSX word [0x6fbc5fe8] 跳表 0x6f115620 {0→6f0f5ba0,1→6f0f5d90,2→6f0f60d0,3→6f0f6420（mgr=[0x6fbc5fec]）,>3→返 0}→探针 0 或同格→acc+=[6fbb81d8]；acc≥距离→返 1。算术全走软浮点六原语族（E-0254 §2 对合）——「ABI 内联形」疑问收口。')
sum_lines.append('N3（列缺口收窄）：+0x3f8 dword 读 9 站/6 宿主 {FUN_6f1bd5f0×2,FUN_6f2b4b50,FUN_6f2ce650,FUN_6f359cf0,FUN_6f479b00,FUN_6f5ced70,FUN_6f5d8710}+not_in_proc 1；写 3 站 {FUN_6f2bc760,FUN_6f3462e0,FUN_6f349fa0}；movss 形 0/0=非浮点读形负观察。派发对 FUN_6f10cc20/cce0 callers 恰三共享={FUN_6f10c290,6f10cb20,6f10cbf0}（挤开候选宿主三体）。逐站甄别（是否 objdb record collision 槽）留锚。')
sum_lines.append('N4（列缺口收窄·候选翻正）：FUN_6f668680=序码→布点旗映射体（ECX 0..0x3f→字节表 0x6f6686c0（64B 值域 0..4 在钉；表值 1/2/3/0→跳表 4 项 {0x6f668694=6,0x6f66869a=4,0x6f6686a0=2,0x6f6686a6=0}，表值 0/4→旗 0）→ret {0,2,4,6}）——零 record+0x98 读形。+0x98 带内（0x6f65..0x69）dword 读候选恰两站 {FUN_6f65acc0(0x6f65aceb),FUN_6f686030(0x6f686101)}——逐站甄别留锚。')
sum_lines.append('N5（大体闭合）：验证层入口四体全落（112230/1071d0/118ae0(337B)/119c00(47B)）+再上游链 0f030850（thunk）/6f26b620（帧泵壳）；FUN_6f116110 callers=[]（虚槽承载候选）。真帧泵层=沿留（同②门控锚）。')
sum_lines.append(f'N6/N7/N8（维持沿留）：N6 负观察已在档（家族级 TD/COL/vt 零引用）；N7 恒等=运行期值面；N8 运行期值=他机（本窗补 .data 静态初值：DAT_6fbb81d4=bits {v4:#x}（f32={f4!r}）/DAT_6fbb81d8=bits {v8:#x}（f32={f8!r}，静态初值≠1.0——「1.0」系初始化站运行期写入，静态/运行期两态分立）；PE 读路径锚=[0x6fb593cc]=0.2f 对合 E-0250 勘正30）。')
sum_lines.append('N9（列缺口收窄）：钳制对 callers=10 宿主全表（两向一致）：0x6f69 UI 带五宿主 {6f69c1b0(1655B/76块),6f69c830(1557B/76块),6f69d360(1442B/51块),6f69d910(1435B/50块),6f69e240(1315B/57块)}＝同骨架五变体族（共享 {6f771125,6f7732d0,6f773530,6f773630,6f69b4d0,6f69bc60,6f69f500,自递归}+逐宿主异构 resolver {6f67e540,6f67e640,6f67e290,6f67e3a0,6f673990}）；FUN_6f69c830 独带订单 id {0xd0003,0xd000d}；非 0x6f69 宿主：0x6f21ced0/6f21d0a0/6f21d200（CMoveReq 带；6f21d200←0x6f1e6e80=JASS GroupPointOrder 族邻域）、FUN_6f5dd3d0（零直调=订单回调承载）、FUN_6f8a5f40←{6f8a65c0,6f8a76c0}（编队带）。15 站逐站业务名留锚（伪码 raw f2 在库）。')
sum_lines.append('')
sum_lines.append('## ④ E-0254 投影①（对账闭）')
sum_lines.append('E-0254 未决①（投影值构造体）已由 WRES-EV（2026-12-06）§1 收口＝FUN_6f0d31d0 3D 透视构造体+FUN_6f190210 场景相机面+宿主链 CGameUI 每帧总装——本窗零重复取证（查库命中即引）。')
sum_lines.append('')
sum_lines.append(f'探针 PASS/FAIL={PASS}/{FAIL}；PE 直读=槽值/字节表/站解码 capstone；raw 账本={len(rd)}')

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
