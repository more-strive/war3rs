# -*- coding: utf-8 -*-
# e0299-probe-vc64-writer.py  v1 (2026-11-20, E-0299 取证窗 w41)
# 零桥扫描：viewcell+0x64（E-0268 面②3：FUN_6f7374a0 覆盖层 pass 门，
# ==0→FUN_6f7178d0 纯色 mesh；≠0→FUN_6f139620 模型带走查器）的写站定位。
# 形态（32 位，mod=01 disp8=0x64，非 SIB）：
#   89 4x 64            mov [rm+0x64], reg     （rm∈{0..3,5..7}）
#   C7 4x 64 ii ii ii ii mov dword [rm+0x64], imm32
#   88 4x 64            mov byte  [rm+0x64], reg8 （顺带）
# 全 .text 扫描，站点按 VA 升序（双跑同哈希），带域分类（地形带 0x6f70..0x6f78
# /模型带 0x6f12..0x6f1a /其他）。宿主归属交 REA resolve。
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

def band(va):
    if 0x6f700000 <= va < 0x6f790000: return 'terrain'
    if 0x6f120000 <= va < 0x6f1b0000: return 'model'
    if 0x6f0e0000 <= va < 0x6f110000: return 'device'
    return 'other'

hits = []
i = 0
n = len(buf)
while i < n - 3:
    b0 = buf[i]
    # mov r/m32, r32: 89 /r  mod=01 rm!=4
    if b0 == 0x89 and 0x40 <= buf[i+1] <= 0x7f and (buf[i+1] & 7) != 4 and buf[i+2] == 0x64:
        va = image_base + tva + i
        hits.append((va, 'mov_r', (buf[i+1] >> 3) & 7, buf[i+1] & 7, None))
        i += 3
        continue
    # mov r/m32, imm32: C7 /0
    if b0 == 0xc7 and 0x40 <= buf[i+1] <= 0x7f and (buf[i+1] & 7) != 4 and (buf[i+1] >> 3 & 7) == 0 and buf[i+2] == 0x64:
        va = image_base + tva + i
        hits.append((va, 'mov_imm', None, buf[i+1] & 7, struct.unpack_from('<I', buf, i+3)[0]))
        i += 7
        continue
    # mov r/m8, r8: 88 /r
    if b0 == 0x88 and 0x40 <= buf[i+1] <= 0x7f and (buf[i+1] & 7) != 4 and buf[i+2] == 0x64:
        va = image_base + tva + i
        hits.append((va, 'mov_r8', (buf[i+1] >> 3) & 7, buf[i+1] & 7, None))
        i += 3
        continue
    i += 1

print('hit_count', len(hits))
regs = ['eax','ecx','edx','ebx','esp','ebp','esi','edi']
for va, kind, src, dst, imm in hits:
    b = band(va)
    if kind == 'mov_imm':
        print(f'vc64w 0x{va:08x} {b} {kind} [base+0x64]<-{imm:#x}')
    elif kind == 'mov_r8':
        print(f'vc64w 0x{va:08x} {b} {kind} [base+0x64]<-r8:{src}')
    else:
        print(f'vc64w 0x{va:08x} {b} {kind} [base+0x64]<-{regs[src]}')
