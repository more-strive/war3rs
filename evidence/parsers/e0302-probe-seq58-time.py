# -*- coding: utf-8 -*-
# e0302-probe-seq58-time.py  v1 (2026-11-25, E-0302 菜单序列选择/时间推进取证窗)
# 零桥扫描（配方沿 e0299-probe-vc64-writer.py）：
#  A) 序列态字节 node+0x58 写站：88 /r（mov [rm+0x58],r8）、C6 /0（mov byte [rm+0x58],imm8）
#  B) node+0x58 读站：0F B6 /r（movzx r32,[rm+0x58]）、8A /r（mov r8,[rm+0x58]）
#  C) B 站后续 64B 窗内 C1 E? 04（shl r32,4）——[[node+8]+seq*0x10] 时间槽访问形态
#     （x86 无 scale=16，*0x10 必经 shl 4；读者在档样例 FUN_6f789eb0/FUN_6f77a940）
#  D) 69 /r 8C 00 00 00（imul r32,r/m32,0x8c）——0x8c 步序列记录站全集
# 全 .text 扫描，VA 升序（双跑同哈希），带域分类；宿主归属交 REA resolve。
import struct, hashlib, sys

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
data = open(DLL, 'rb').read()
sha = hashlib.sha256(data).hexdigest()
assert sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', sha
print('subject_ok', sha)

e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
coff = e_lfanew + 4
nsec = struct.unpack_from('<H', data, coff+2)[0]
opt_size = struct.unpack_from('<H', data, coff+16)[0]
image_base = struct.unpack_from('<I', data, coff+20+28)[0]
so = coff + 20 + opt_size
secs = []
for i in range(nsec):
    name = data[so:so+8].rstrip(b'\0').decode('ascii', 'replace')
    vsz, va, rsz, ro = struct.unpack_from('<IIII', data, so+8)
    secs.append((name, va, vsz, ro, rsz)); so += 40
tname, tva, tvs, tro, trs = [s for s in secs if s[0] == '.text'][0]
buf = data[tro:tro+trs]
print('text_sec', tname, hex(image_base+tva), 'size', hex(trs))

def band(va):
    if 0x6f770000 <= va < 0x6f790000: return 'b77_seq'
    if 0x6f120000 <= va < 0x6f1b0000: return 'b12_model'
    if 0x6f090000 <= va < 0x6f0c0000: return 'b09_0c_frame'
    if 0x6f700000 <= va < 0x6f770000: return 'b70_76_terrain'
    if 0x6f810000 <= va < 0x6f840000: return 'b81_83_load'
    if 0x6f600000 <= va < 0x6f700000: return 'b60_6f_game'
    if 0x6f0d0000 <= va < 0x6f100000: return 'b0d_0f_device'
    return 'other'

regs = ['eax','ecx','edx','ebx','esp','ebp','esi','edi']
wr, rd, imul8c = [], [], []
i = 0
n = len(buf)
while i < n - 8:
    b0 = buf[i]; b1 = buf[i+1]
    # A1: 88 /r mod=01 rm!=4 disp8=0x58
    if b0 == 0x88 and 0x40 <= b1 <= 0x7f and (b1 & 7) != 4 and buf[i+2] == 0x58:
        wr.append((image_base+tva+i, 'mov_r8', (b1>>3)&7, b1&7, None)); i += 3; continue
    # A2: C6 /0 mod=01 rm!=4 disp8=0x58 imm8
    if b0 == 0xc6 and 0x40 <= b1 <= 0x7f and (b1 & 7) != 4 and ((b1>>3)&7) == 0 and buf[i+2] == 0x58:
        wr.append((image_base+tva+i, 'mov_imm8', None, b1&7, buf[i+3])); i += 4; continue
    # B1: 0F B6 /r mod=01 rm!=4 disp8=0x58 (movzx r32, byte [rm+0x58])
    if b0 == 0x0f and b1 == 0xb6 and 0x40 <= buf[i+2] <= 0x7f and (buf[i+2] & 7) != 4 and buf[i+3] == 0x58:
        rd.append((image_base+tva+i, 'movzx', (buf[i+2]>>3)&7, buf[i+2]&7)); i += 4; continue
    # B2: 8A /r mod=01 rm!=4 disp8=0x58 (mov r8, [rm+0x58])
    if b0 == 0x8a and 0x40 <= b1 <= 0x7f and (b1 & 7) != 4 and buf[i+2] == 0x58:
        rd.append((image_base+tva+i, 'mov_r8', (b1>>3)&7, b1&7)); i += 3; continue
    # D: 69 /r mod=00 rm!=4/5 imm32=0x8c —— 两形：mod=00（6B）与 mod=01 disp8 变体不存在 imm 在后
    if b0 == 0x69 and (b1 & 0xc7) in (0x00,0x05) and struct.unpack_from('<i', buf, i+2)[0] == 0x8c:
        imul8c.append((image_base+tva+i, (b1>>3)&7, b1&7)); i += 6; continue
    # D2: 69 /r mod=01（disp8）imm32=0x8c：69 4x dd 8C 00 00 00
    if b0 == 0x69 and 0x40 <= b1 <= 0x7f and (b1 & 7) != 4 and struct.unpack_from('<i', buf, i+3)[0] == 0x8c:
        imul8c.append((image_base+tva+i, (b1>>3)&7, b1&7)); i += 7; continue
    i += 1

print('A_write_count', len(wr))
for va, kind, src, dst, imm in sorted(wr):
    if kind == 'mov_imm8':
        print(f'seq58w 0x{va:08x} {band(va)} {kind} [r{dst}+0x58]<-#{imm:#x}')
    else:
        print(f'seq58w 0x{va:08x} {band(va)} {kind} [r{dst}+0x58]<-{regs[src]}')

print('B_read_count', len(rd))
shl4 = []
for va, kind, src, dst in sorted(rd):
    off = va - (image_base+tva)
    win = buf[off+4: off+4+64] if kind == 'movzx' else buf[off+3: off+3+64]
    s4 = []
    j = 0
    while j < len(win) - 2:
        if win[j] == 0xc1 and 0xe0 <= win[j+1] <= 0xe7 and win[j+2] == 0x04:
            s4.append(j + (4 if kind == 'movzx' else 3))
            j += 3
        else:
            j += 1
    tag = ('shl4@+' + ','.join('%d' % x for x in s4)) if s4 else ''
    print(f'seq58r 0x{va:08x} {band(va)} {kind} {regs[src]}<-[{regs[dst]}+0x58] {tag}')
    if s4:
        shl4.append(va)

print('C_read_with_shl4_count', len(shl4))
print('D_imul8c_count', len(imul8c))
for va, src, dst in sorted(imul8c):
    print(f'imul8c 0x{va:08x} {band(va)} {regs[src]}<-[rm{dst}]*0x8c')
