# -*- coding: utf-8 -*-
# probe_e0213_zerobridge_scan.py  v1 (2026-11-12, E-0213 面5 镜头与游戏状态)
# 零桥本地扫描：解析 Game.dll PE 节表（VA<->文件偏移），扫描：
#   ①0x8026a 及 0x8026x 事件族 imm32 全库站点（push/cmp/mov 形）
#   ②FUN_6f1dad30/60/90/c0 四胞胎在 JASS 注册器 FUN_6f1e9a50 带内的注册块
#     （b9 <fn> ba <name> 形，E-0172 同构）→ native 名串 VA → 读出名字符串
#   ③0x6f6f5d00 带内（VM 名注册）同 fn 检索
# 双跑同哈希设计：输出为确定性文本。python -I 运行。
import struct, sys, hashlib

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
data = open(DLL, 'rb').read()
sha = hashlib.sha256(data).hexdigest()
assert sha == 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', sha

# --- PE parse ---
e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
assert data[e_lfanew:e_lfanew+4] == b'PE\0\0'
coff = e_lfanew + 4
nsec = struct.unpack_from('<H', data, coff+2)[0]
opt_size = struct.unpack_from('<H', data, coff+16)[0]
image_base = struct.unpack_from('<I', data, coff+20+28)[0]  # PE32 OptionalHeader.ImageBase
secs = []
so = coff + 20 + opt_size
for i in range(nsec):
    name = data[so:so+8].rstrip(b'\0').decode('ascii','replace')
    vsz, va, rsz, ro = struct.unpack_from('<IIII', data, so+8)
    secs.append((name, va, vsz, ro, rsz))
    so += 40
print('image_base=%08X sections=%s' % (image_base, [(n,hex(v),hex(ro)) for n,v,_,ro,_ in secs]))

def va2off(va):
    rva = va - image_base
    for name, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None

def read_cstr(va, maxlen=64):
    off = va2off(va)
    if off is None: return None
    end = data.find(b'\0', off, off+maxlen)
    if end < 0: return None
    try: return data[off:end].decode('ascii')
    except UnicodeDecodeError: return None

# --- ①0x8026x imm32 全库扫描 ---
print()
print('== 0x8026x 事件族 imm32 站点（0x80258..0x80272）==')
targets = list(range(0x80258, 0x80273))
hits = {}
for t in targets:
    pat = struct.pack('<I', t)
    i = 0
    cnt = 0
    sites = []
    while True:
        j = data.find(pat, i)
        if j < 0: break
        va = None
        for name, sva, vsz, ro, rsz in secs:
            if ro <= j < ro + rsz:
                va = image_base + sva + (j - ro)
        if va: sites.append(va)
        i = j + 1
    if sites: hits[t] = sites
for t in sorted(hits):
    print('  0x%06x: %s' % (t, ' '.join('%08X' % v for v in hits[t])))

# --- ②四胞胎 native 注册块扫描（b9 <fn> 形，前后 ±0x30 取 name/sig/call）---
print()
print('== 四胞胎 native 0x6f1dad30/60/90/c0 注册块（mov ecx,fn 邻域解码）==')
fns = [0x6f1dad30, 0x6f1dad60, 0x6f1dad90, 0x6f1dadc0]
for fn in fns:
    pat = b'\xb9' + struct.pack('<I', fn)
    j = data.find(pat)
    while j >= 0:
        va = None
        for name, sva, vsz, ro, rsz in secs:
            if ro <= j < ro + rsz:
                va = image_base + sva + (j - ro)
        # 前后窗口解码 push/ba/b9/e8 序列
        lo, hi = j-0x30, j+0x30
        w = data[lo:hi]
        name_va = sig_va = None
        k = 0
        while k + 5 <= len(w):
            op = w[k]
            if op in (0x68, 0xba, 0xb9) and k+5 <= len(w):
                v = struct.unpack_from('<I', w, k+1)[0]
                if op == 0x68 and 0x6f900000 <= v < 0x6fa00000: sig_va = v
                if op == 0xba and 0x6f900000 <= v < 0x6fa00000: name_va = v
                k += 5
            else: k += 1
        nm = read_cstr(name_va) if name_va else None
        sg = read_cstr(sig_va) if sig_va else None
        print('  fn=%08X site=%08X name=%s sig=%s (name_va=%s sig_va=%s)' % (
            fn, va if va else 0, repr(nm), repr(sg), hex(name_va) if name_va else '-', hex(sig_va) if sig_va else '-'))
        j = data.find(pat, j+1)
print()
print('probe_e0213_zerobridge_scan v1 done')
