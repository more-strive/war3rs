# -*- coding: utf-8 -*-
# e0268-probe-ptyp2-station.py  v1 (2026-11-17, E-0268 取证窗)
# 零桥扫描：PTYP 域 ctx+0x228（FUN_6f0e7030 写、FUN_6f0f1a40 ==3 支在库）的比较站：
#   83 B8..BF 28 02 00 00 ii   cmp dword [r+0x228], imm8
#   81 B8..BF 28 02 00 00 ii×4 cmp dword [r+0x228], imm32
# 全 .text 扫描，站点按 VA 升序（双跑同哈希）。宿主归属交 REA resolve。
import struct, hashlib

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

hits = []
i = 0
n = len(buf)
while i < n - 7:
    if buf[i] == 0x83 and 0xB8 <= buf[i+1] <= 0xBF and buf[i+2:i+6] == b'\x28\x02\x00\x00':
        hits.append((image_base + tva + i, buf[i+6], 'cmp8'))
        i += 7
        continue
    if buf[i] == 0x81 and 0xB8 <= buf[i+1] <= 0xBF and buf[i+2:i+6] == b'\x28\x02\x00\x00':
        imm = struct.unpack_from('<I', buf, i+6)[0]
        hits.append((image_base + tva + i, imm, 'cmp32'))
        i += 10
        continue
    i += 1

print('hit_count', len(hits))
for va, imm, kind in hits:
    print(f'ptyp_cmp 0x{va:08x} {kind} imm={imm}')
