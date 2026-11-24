# -*- coding: utf-8 -*-
# e0302-probe-seq58w32-vt.py  v1 (2026-11-25, E-0302 菜单序列选择/时间推进取证窗)
# 零桥扫描二段（配套 e0302-probe-seq58-time.py 的补全形态）：
#  S1) +0x58 dword 写形态：89/C7/88/C6 mod=01 非 SIB disp8=0x58（首扫只测了 88/C6
#      字节形态——dword 写会连带覆盖态字节，须排除）；输出按带域分类。
#  S2) 关键函数绝对地址 dword 出现度（vtable 槽/函数指针判定）：
#      FUN_6f12fa10 / FUN_6f12ee90 / FUN_6f12faa0 / FUN_6f77a450——零出现=非 vtable 槽
#      且无静态函数指针引用（rel32 引用由 REA xrefs 单独覆盖）。
# 双跑 stdout 同哈希方绿。
import struct, sys

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
data = open(DLL, 'rb').read()
e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
coff = e_lfanew + 4
nsec = struct.unpack_from('<H', data, coff+2)[0]
opt = struct.unpack_from('<H', data, coff+16)[0]
ib = struct.unpack_from('<I', data, coff+20+28)[0]
so = coff + 20 + opt
secs = []
for i in range(nsec):
    name = data[so:so+8].rstrip(b'\0').decode('ascii', 'replace')
    vsz, va, rsz, ro = struct.unpack_from('<IIII', data, so+8)
    secs.append((name, va, vsz, ro, rsz)); so += 40
_, tva, _, tro, trs = [s for s in secs if s[0] == '.text'][0]
buf = data[tro:tro+trs]

def band(va):
    if 0x6f770000 <= va < 0x6f790000: return 'b77'
    if 0x6f120000 <= va < 0x6f1b0000: return 'b12'
    if 0x6f090000 <= va < 0x6f0c0000: return 'b09'
    if 0x6f700000 <= va < 0x6f770000: return 'b70'
    if 0x6f810000 <= va < 0x6f840000: return 'b81'
    if 0x6f600000 <= va < 0x6f700000: return 'b60'
    return 'oth'

regs = ['eax','ecx','edx','ebx','esp','ebp','esi','edi']
hits = []
i = 0
n = len(buf)
while i < n - 7:
    b0 = buf[i]; b1 = buf[i+1]
    if 0x40 <= b1 <= 0x7f and (b1 & 7) != 4 and buf[i+2] == 0x58:
        if b0 == 0x89:
            hits.append((ib+tva+i, 'mov_r32', regs[(b1>>3)&7], regs[b1&7], None)); i += 3; continue
        if b0 == 0x88:
            hits.append((ib+tva+i, 'mov_r8', regs[(b1>>3)&7], regs[b1&7], None)); i += 3; continue
        if b0 == 0xc7 and ((b1>>3)&7) == 0:
            hits.append((ib+tva+i, 'mov_imm32', None, regs[b1&7], struct.unpack_from('<I', buf, i+3)[0])); i += 7; continue
        if b0 == 0xc6 and ((b1>>3)&7) == 0:
            hits.append((ib+tva+i, 'mov_imm8', None, regs[b1&7], buf[i+3])); i += 4; continue
    i += 1

print('w58_total', len(hits))
for va, kind, src, dst, imm in sorted(hits):
    extra = ('<-#%#x' % imm) if imm is not None else ('<-' + src if src else '')
    print('w58 0x%08x %s %s [%s+0x58]%s' % (va, band(va), kind, dst, extra))

targets = {0x6f12fa10: 'FUN_6f12fa10', 0x6f12ee90: 'FUN_6f12ee90',
           0x6f12faa0: 'FUN_6f12faa0', 0x6f77a450: 'FUN_6f77a450'}
for t, nm in targets.items():
    cnt = 0
    i = 0
    while i < n - 4:
        if struct.unpack_from('<I', buf, i)[0] == t:
            cnt += 1
        i += 1
    # 全文件（含 .data/.rdata）再扫一遍
    cnt_all = 0
    i = 0
    m = len(data) - 4
    while i < m:
        if struct.unpack_from('<I', data, i)[0] == t:
            cnt_all += 1
        i += 1
    print('absdword %s text=%d whole_file=%d' % (nm, cnt, cnt_all))
