# -*- coding: utf-8 -*-
# probe_e0213_winflag_writers.py  v2 (2026-11-12, E-0213 面5)
# 零桥扫描 .text 中 disp32==0x278（对局结果域）写/读形态站点：
#   C7 8r 78 02 00 00 (mov [r+0x278], imm32)   写
#   89 8r 78 02 00 00 (mov [r+0x278], r32)     写
#   83 B8/.. 78 02 00 00 ii (cmp [r+0x278], imm8) 比较
# 并把站点归属到宿主函数（用 E8 相邻回溯近似：向前找最近函数对齐点不可靠——
# 改为输出站点 VA 清单，宿主归属交给 REA resolve_containing_procedure 小 job）。
# 双跑同哈希：确定性输出。python -I 运行。
import struct, hashlib

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
data = open(DLL, 'rb').read()
sha = hashlib.sha256(data).hexdigest()
assert sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', sha

e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
coff = e_lfanew + 4
nsec = struct.unpack_from('<H', data, coff+2)[0]
opt_size = struct.unpack_from('<H', data, coff+16)[0]
image_base = struct.unpack_from('<I', data, coff+20+28)[0]  # PE32 OptionalHeader.ImageBase
secs = []
so = coff + 20 + opt_size
for i in range(nsec):
    name = data[so:so+8].rstrip(b'\0').decode('ascii','replace')
    vsz, va, rsz, ro = struct.unpack_from('<IIII', data, so+8)
    secs.append((name, va, vsz, ro, rsz)); so += 40

def off2va(j):
    for name, sva, vsz, ro, rsz in secs:
        if ro <= j < ro + rsz:
            return image_base + sva + (j - ro)
    return None

text = [(n,s,vs,ro,rs) for n,s,vs,ro,rs in secs if n=='.text'][0]
tname, tva, tvs, tro, trs = text
buf = data[tro:tro+trs]

disp = struct.pack('<I', 0x278)
def scan(op_min, op_max, modrms, label):
    print('== %s ==' % label)
    total = 0
    for op in range(op_min, op_max+1):
        for m in modrms:
            pat = bytes([op, m]) + disp
            i = 0
            while True:
                j = buf.find(pat, i)
                if j < 0: break
                va = off2va(tro + j)
                if va: print('  %08X  %s' % (va, pat.hex(' ')))
                total += 1
                i = j + 1
    print('  total=%d' % total)

# C7 /r (mov r/m32, imm32): mod=10 (disp32) reg=000(/0), rm=000..111 -> modrm 0x80..0x87
scan(0xC7, 0xC7, range(0x80, 0x88), 'mov [r+0x278], imm32 (C7)')
# 89 /r (mov r/m32, r32): reg=src rm=dest mod=10 -> modrm 0x80..0x87 (reg!=000 also matches: reg is src)
scan(0x89, 0x89, range(0x80, 0x88), 'mov [r+0x278], r32 (89)')
# 83 /7 id (cmp r/m32, imm8): mod=10 -> modrm 0xB8..0xBF
scan(0x83, 0x83, range(0xB8, 0xC0), 'cmp [r+0x278], imm8 (83 /7)')
# 39 /r (cmp r/m32, r32): modrm 0xB8..0xBF with /r reg field any
scan(0x39, 0x39, range(0xB8, 0xC0), 'cmp [r+0x278], r32 (39)')
print('probe_e0213_winflag_writers v2 done')
