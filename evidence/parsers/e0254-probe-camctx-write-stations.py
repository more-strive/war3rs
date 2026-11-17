# -*- coding: utf-8 -*-
# e0254-probe-camctx-write-stations.py  v2 (2026-11-17, E-0254 相机视图/投影矩阵组装链取证窗；原投递前缀 e0251=让号前命名，见 e0254.md 让号记录)
# v2 增补：DAT_6fbede80（光标 xy 属性块）绝对 disp32 引用站 + disp32==0x3f0
# （CGxDevice 投影影子域 ctx+0x3f0，FUN_6f0e7100 写/FUN_6f0f1100 比对）站扫描；
# v1 两 disp 段原样保留。
# 零桥扫描 .text 中 disp32==0x13c（渲染上下文 12 浮点相机基域，E-0249 面③）
# 与 disp32==0x1a4（投影矩阵存储域基址，E-0249 面③）的写/读形态站点：
#   F3 0F 11 8r d32   movss  [r+d], xmm   写
#   F3 0F 10 8r d32   movss  xmm, [r+d]   读
#   0F 11 8r d32      movups [r+d], xmm   4 浮点写（矩阵行/列批量）
#   0F 10 8r d32      movups xmm, [r+d]   4 浮点读
#   D9 98..9F d32     fstp   [r+d] m32    x87 写
#   D9 80..87 d32     fld    [r+d] m32    x87 读
#   DD A8..AF d32     fstp   [r+d] m64    x87 写
#   DD 80..87 d32     fld    [r+d] m64    x87 读
#   C7 80..87 d32 i32 mov [r+d], imm32    写
#   89 80..87 d32     mov  [r+d], r32     写
# 宿主归属交给 REA resolve_containing_procedure（站 VA 清单作 job 输入）。
# 渲染上下文带=0x6f0d0000..0x6f110000（FUN_6f0ea500/6f0ead80/6f0f0f30/6f0f1150 所在带，
# E-0249 面③在库锚）；带内站全列，带外站按 64K 区段聚合计数。
# 双跑同哈希：确定性输出（站点按 VA 升序）。python -I 运行。
import struct, hashlib

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone/Game.dll".replace('/', '\\')
data = open(DLL, 'rb').read()
sha = hashlib.sha256(data).hexdigest()
assert sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', sha
print('subject_ok', sha)

e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
coff = e_lfanew + 4
nsec = struct.unpack_from('<H', data, coff+2)[0]
opt_size = struct.unpack_from('<H', data, coff+16)[0]
image_base = struct.unpack_from('<I', data, coff+20+28)[0]
secs = []
so = coff + 20 + opt_size
for i in range(nsec):
    name = data[so:so+8].rstrip(b'\0').decode('ascii', 'replace')
    vsz, va, rsz, ro = struct.unpack_from('<IIII', data, so+8)
    secs.append((name, va, vsz, ro, rsz)); so += 40

def off2va(j):
    for name, sva, vsz, ro, rsz in secs:
        if ro <= j < ro + rsz:
            return image_base + sva + (j - ro)
    return None

tname, tva, tvs, tro, trs = [s for s in secs if s[0] == '.text'][0]
buf = data[tro:tro+trs]
BAND_LO, BAND_HI = 0x6f0d0000, 0x6f110000

def scan(disp, prefix, modrm_lo, modrm_hi, label):
    hits = []
    pat_prefix = bytes(prefix)
    dbytes = struct.pack('<I', disp)
    for m in range(modrm_lo, modrm_hi+1):
        pat = pat_prefix + bytes([m]) + dbytes
        i = 0
        while True:
            j = buf.find(pat, i)
            if j < 0: break
            va = off2va(tro + j)
            if va: hits.append(va)
            i = j + 1
    hits.sort()
    return hits

def report(disp):
    print('===== disp32=0x%x =====' % disp)
    forms = [
        ([0xF3, 0x0F, 0x11], 0x80, 0x87, 'movss [r+d],xmm W'),
        ([0xF3, 0x0F, 0x10], 0x80, 0x87, 'movss xmm,[r+d] R'),
        ([0x0F, 0x11],       0x80, 0x87, 'movups [r+d],xmm W4'),
        ([0x0F, 0x10],       0x80, 0x87, 'movups xmm,[r+d] R4'),
        ([0xD9],             0x98, 0x9F, 'fstp m32 [r+d] W'),
        ([0xD9],             0x80, 0x87, 'fld m32 [r+d] R'),
        ([0xDD],             0xA8, 0xAF, 'fstp m64 [r+d] W'),
        ([0xDD],             0x80, 0x87, 'fld m64 [r+d] R'),
        ([0xC7],             0x80, 0x87, 'mov [r+d],imm32 W'),
        ([0x89],             0x80, 0x87, 'mov [r+d],r32 W'),
    ]
    all_hits = []
    for prefix, lo, hi, label in forms:
        hits = scan(disp, prefix, lo, hi, label)
        all_hits.extend(hits)
        print('  %-22s total=%d' % (label, len(hits)))
    all_hits = sorted(set(all_hits))
    inband = [v for v in all_hits if BAND_LO <= v < BAND_HI]
    print('  stations total=%d  in_render_band(%08X..%08X)=%d' % (len(all_hits), BAND_LO, BAND_HI, len(inband)))
    print('  -- in-band stations --')
    for v in inband:
        print('  %08X' % v)
    # band-out grouped by 64K region, only counts
    from collections import Counter
    c = Counter((v >> 16) << 16 for v in all_hits if not (BAND_LO <= v < BAND_HI))
    for k in sorted(c):
        print('  out-of-band %08X..%08X count=%d' % (k, k+0xFFFF, c[k]))

report(0x13c)
report(0x1a4)

# ===== v2 增补：DAT_6fbede80 绝对址引用站 + disp32=0x3f0 带内站 =====
print('===== v2: DAT_6fbede80 abs disp32 refs =====')
hits = []
db = struct.pack('<I', 0x6fbede80)
i = 0
while True:
    j = buf.find(db, i)
    if j < 0: break
    va = off2va(tro + j)
    if va: hits.append(va)
    i = j + 1
hits.sort()
print('  total=%d' % len(hits))
for v in hits:
    off = tro + (v - image_base - tva)
    ctx = data[off-6:off+1]
    print('  %08X  prefix=%s' % (v, ctx.hex(' ')))

print('===== v2: disp32=0x3f0 in_render_band =====')
h3f0 = []
for prefix, lo, hi in [([0xF3, 0x0F, 0x11], 0x80, 0x87), ([0xF3, 0x0F, 0x10], 0x80, 0x87),
                       ([0x0F, 0x11], 0x80, 0x87), ([0x0F, 0x10], 0x80, 0x87),
                       ([0xC7], 0x80, 0x87), ([0x89], 0x80, 0x87)]:
    dbytes = struct.pack('<I', 0x3f0)
    for m in range(lo, hi+1):
        pat = bytes(prefix) + bytes([m]) + dbytes
        i = 0
        while True:
            j = buf.find(pat, i)
            if j < 0: break
            va = off2va(tro + j)
            if va and BAND_LO <= va < BAND_HI: h3f0.append(va)
            i = j + 1
h3f0 = sorted(set(h3f0))
print('  in_band=%d' % len(h3f0))
for v in h3f0:
    print('  %08X' % v)
print('e0254-probe-camctx-write-stations v2 done')
