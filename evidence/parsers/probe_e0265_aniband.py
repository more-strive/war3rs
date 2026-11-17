"""E-0265 零桥探针：0x30 调色板安装接口表域读取 + CALL [reg+disp] 全 .text 扫描。

目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
（班前仓库 testdata 副本复核）。

用途（对应取证面①）：
  1. dump 0x6f95d700..0x6f95da80 .rdata 指针表窗，识别函数指针表段基，
     钉 FUN_6f0e70e0（调色板安装 +0x19c/+0x1a0 setter）与 FUN_6f0f17a0
     （十三参暂存带 setter，E-0260 ②/③）在各表内的槽位；
  2. 由槽位导出 disp（槽位字节偏移），全 .text 扫 `FF 90 disp32`（call [reg+disp32]）
     与 `FF 50 disp8`（call [reg+disp8]）调用站，列出命中函数带归属；
  3. 记录扫描分母（.text 总字节数、两种 call 形态总数），供负结论登记。

纯静态本地读，零 REA 依赖。双跑须同 sha256（脚本输出末行）。
"""
import hashlib
import struct
import sys

PATH = r"E:\MigratedData\WorkCode\CodeGame\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

blob = open(PATH, "rb").read()
GOT = hashlib.sha256(blob).hexdigest()
assert GOT == EXPECT, "Game.dll 哈希不符: %s" % GOT

pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, image_base + vaddr, vsize, raddr, rsize))


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            o = ra + (va - sva)
            return name, blob[o:o + n]
    raise SystemExit("VA 不在任何段: %08x" % va)


def where(v):
    for name, sva, vsz, ra, rs in secs:
        if sva <= v < sva + max(vsz, rs):
            return name
    return "?"


text = next(s for s in secs if s[0] == ".text")
TEXT_VA, TEXT_SZ = text[1], text[2]
_, text_bytes = read(TEXT_VA, TEXT_SZ)

TARGETS = {0x6F0E70E0: "FUN_6f0e70e0 palette-install(+0x19c/+0x1a0)",
           0x6F0F17A0: "FUN_6f0f17a0 13-param tempband setter"}

# ---------- 1. .rdata 接口表窗 dump ----------
print("== .rdata 接口表窗 0x6f95d700..0x6f95da80（4 列 dword 指针 + 归属）==")
win_va = 0x6F95D700
name, win = read(win_va, 0x384)
table_rows = []
for i in range(0, len(win) - 3, 4):
    v = struct.unpack_from("<I", win, i)[0]
    va = win_va + i
    tag = ""
    if v in TARGETS:
        tag = "  <== " + TARGETS[v]
    table_rows.append((va, v, where(v) if 0x6F000000 <= v < 0x70000000 else "", tag))
for va, v, sec, tag in table_rows:
    if v in TARGETS or (0x6F0E0000 <= v <= 0x6F100000):
        print("  %08x: %08x %s%s" % (va, v, sec, tag))

# 找包含 target 的连续指针表段的段基（向前回溯到非 .text 指针处）
def table_base(anchor_va):
    """向前回溯：连续 .text 指针段的最小起点（留 0 前导项判据：段内全为代码指针）。"""
    base = anchor_va
    while True:
        prev = base - 4
        if prev < win_va:
            return base
        v = struct.unpack_from("<I", win, prev - win_va)[0]
        if 0x6F001000 <= v < 0x70000000 and where(v) == ".text":
            base = prev
        else:
            return base


slots = {}
for va, v, sec, tag in table_rows:
    if v in TARGETS:
        tb = table_base(va)
        slots.setdefault(v, []).append((tb, va, va - tb))
print("\n== 槽位钉值 ==")
for fn, lst in slots.items():
    for tb, va, disp in lst:
        print("  %s @ 表基 %08x 槽内偏移 +0x%x (disp32=%08x)" % (TARGETS[fn], tb, disp, disp))

# ---------- 2. CALL [reg+disp] 扫描 ----------
# call [reg+disp32] = FF /2 modrm 10 rrr 101 => FF 90+r disp32（含 FS 无关）
# call [reg+disp8]  = FF 50+r disp8
hit_disps = {}
for fn, lst in slots.items():
    for tb, va, disp in lst:
        if disp <= 0xFF:
            hit_disps.setdefault(disp, []).append(("disp8", fn))
        hit_disps.setdefault(disp, []).append(("disp32", fn))

print("\n== .text 全扫 FF 90(disp32) / FF 50(disp8) 形态 ==")
n_disp32_total = 0
n_disp8_total = 0
hits = []
for i in range(len(text_bytes) - 6):
    b0 = text_bytes[i]
    if b0 != 0xFF:
        continue
    b1 = text_bytes[i + 1]
    if 0x90 <= b1 <= 0x97:  # call [reg+disp32]
        n_disp32_total += 1
        disp = struct.unpack_from("<I", text_bytes, i + 2)[0]
        if disp in hit_disps:
            hits.append((TEXT_VA + i, "disp32", disp, (b1 & 7)))
    elif 0x50 <= b1 <= 0x57:  # call [reg+disp8]
        n_disp8_total += 1
        disp = text_bytes[i + 2]
        if disp in hit_disps and any(k == "disp8" for k, _ in hit_disps[disp]):
            hits.append((TEXT_VA + i, "disp8", disp, (b1 & 7)))

print("  disp32 形态总数=%d disp8 形态总数=%d（分母）" % (n_disp32_total, n_disp8_total))
if hits:
    for va, kind, disp, reg in hits:
        print("  HIT %08x call [%s+0x%x] reg=r%d" % (va, kind, disp, reg))
else:
    print("  零命中（负结论候选：安装接口无静态 disp 形调用站→经寄存器间接/构造表）")

# ---------- 3. 二跳形：mov reg,[base+disp] → 16B 内 FF D0..D7 (call reg) ----------
print("\n== 二跳形扫：8B /r disp(0x58|0x68) → ≤16B FF Dx（vtable 装载+寄存器直呼）==")
WANT = {0x58, 0x68}
hop2 = []
for i in range(len(text_bytes) - 24):
    if text_bytes[i] != 0x8B:
        continue
    modrm = text_bytes[i + 1]
    mod = modrm >> 6
    reg = (modrm >> 3) & 7
    rm = modrm & 7
    if rm == 4 or mod == 3:  # SIB/无位移跳过（简化：非 SIB 形已覆盖主流量）
        continue
    if mod == 1:
        disp = text_bytes[i + 2]
        plen = 3
    elif mod == 2:
        disp = struct.unpack_from("<I", text_bytes, i + 2)[0]
        plen = 6
    else:
        continue
    if disp not in WANT:
        continue
    # 后窗找 FF D0..D7
    for j in range(i + plen, min(i + plen + 16, len(text_bytes) - 1)):
        if text_bytes[j] == 0xFF and 0xD0 <= text_bytes[j + 1] <= 0xD7:
            hop2.append((TEXT_VA + i, disp, reg, TEXT_VA + j, text_bytes[j + 1] & 7))
            break
print("  命中 %d 站：" % len(hop2))
for lva, disp, reg, cva, creg in hop2:
    print("  H2 %08x mov r%d,[?+0x%x] -> %08x call r%d" % (lva, reg, disp, cva, creg))

# ---------- 4. imul ·,0x30 步进指纹带分布 ----------
print("\n== imul r32,r/m32,0x30（6B /r 30）全 .text 带分布 ==")
bands = {}
n_imul = 0
imul_sites = []
for i in range(len(text_bytes) - 3):
    if text_bytes[i] == 0x6B and text_bytes[i + 2] == 0x30:
        modrm = text_bytes[i + 1]
        if (modrm >> 6) != 3:  # 仅寄存器形（6B /r ib: mod!=3 为内存乘数——都算，仅记录）
            pass
        n_imul += 1
        band = (TEXT_VA + i) & 0xFFFFF000
        bands[band] = bands.get(band, 0) + 1
        imul_sites.append(TEXT_VA + i)
print("  总数=%d" % n_imul)
for band in sorted(bands):
    print("  band %08x: %d" % (band, bands[band]))

print("\nsha256 %s" % GOT)
