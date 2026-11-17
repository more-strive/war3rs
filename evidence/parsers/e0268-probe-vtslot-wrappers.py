# -*- coding: utf-8 -*-
# e0268-probe-vtslot-wrappers.py  v1 (2026-11-17, E-0268 取证窗)
# 零桥扫描：设备单例 DAT_6fbc5420 包装函数定位——.text 中同时满足
#   (a) 64B 窗内含 DAT_6fbc5420 绝对引用（A1/8B xD/FF 35 等形态，字节串 20 54 BC 6F）
#   (b) 含 call dword ptr [reg+disp]，disp∈{0x48,0x4c,0x50,0x54,0x60,0x64,0x68,0x78,0x80}
#       （CGxDeviceOpenGl vt 槽 18/19/20/21/24/25/26/30/32，E-0106 45 槽表）
# 形态：FF 50..57 dd （disp8）与 FF 90..97 dd 00 00 00（disp32）。
# 输出：VA 升序站点清单（含槽号与字节数），供 REA resolve_containing_procedure 定宿主。
# 双跑同哈希：确定性输出。python -I 运行。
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

SLOTS = {0x48: 18, 0x4c: 19, 0x50: 20, 0x54: 21, 0x60: 24, 0x64: 25, 0x68: 26, 0x78: 30, 0x80: 32}
DEVREF = struct.pack('<I', 0x6fbc5420)

def va_of(j):
    return image_base + tva + j

hits = []
i = 0
n = len(buf)
while i < n - 2:
    b0 = buf[i]
    if b0 != 0xFF:
        i += 1
        continue
    modrm = buf[i+1]
    slot = None
    if (modrm >> 3) & 7 == 2 and (modrm >> 6) == 1:  # call [reg+disp8]
        d = buf[i+2]
        if d in SLOTS:
            slot = SLOTS[d]
            site_len = 3
    elif (modrm >> 3) & 7 == 2 and (modrm >> 6) == 2:  # call [reg+disp32]
        d = struct.unpack_from('<I', buf, i+2)[0]
        if d in SLOTS:
            slot = SLOTS[d]
            site_len = 6
    if slot is None:
        i += 1
        continue
    lo = max(0, i - 64)
    hi = min(n, i + site_len + 64)
    if DEVREF in buf[lo:hi]:
        hits.append((va_of(i), slot))
    i += site_len

print('hit_count', len(hits))
for va, slot in hits:
    print(f'vtslot_call 0x{va:08x} slot{slot} (+0x{ {18:0x48,19:0x4c,20:0x50,21:0x54,24:0x60,25:0x64,26:0x68,30:0x78,32:0x80}[slot]:x})')
