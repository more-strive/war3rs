# -*- coding: utf-8 -*-
# probe_e0179_relaunch_write.py v2 —— E-0179 F-REL163 relaunch +0x16c 写方终裁·零桥扫描
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 依赖: 仅本地字节读取（零 REA 桥）；Z4 配方复用 probe_e0170_zerobridge.py（同门）
# v1->v2: 修分带统计键 bug；A2c 负断言改精确带断言（v1 抓出 grep 过滤失误：0x6f2a-0x6f2e 带实有写站）；
#         A3/A4/A5 保留；新增 A6 十九包装带 ctor 锚断言（vtable imm 邻接 +0xb4 安装形）
# 内容:
#   A1 PE 段表 + .text 界（复用 Z1 配方）
#   A2 +0x16c disp32 站点全 .text 扫描，分带统计 + 0x6f28-0x6f2f 写站全列（宽上下文）
#   A3 写站宿主函数边界粗回扫（CC 填充边界 → 入口字节形态）
#   A4 CBattleNetPatchDialog 双 vtable 立即数（0x6f983948/0x6f983a38）与按名串
#      0x6f97c3b8 在 .text 引用点扫描（ctor/vtable 安装点定位）
#   A5 0x6f288600-0x6f289200 / 0x6f2a6d80-0x6f2a6e60 域函数入口枚举（CC 边界）
#   A6 ctor 黄金锚断言（0x6f2a6dca: c7 86 b4 00 00 00 38 3a 98 6f + 写 0x16c/0x170 序列）
# 输出: stdout（摘要行 + [PASS] 断言清单）；双跑同哈希由摘要 sha256 承载
import hashlib, struct, sys
from collections import Counter

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "Game.dll sha256 mismatch: " + sha
print("[PASS] A1 Game.dll sha256")

f = open(DLL, "rb")
def rd(off, n):
    f.seek(off); return f.read(n)
def u32(off):
    return struct.unpack("<I", rd(off, 4))[0]

e_lfanew = u32(0x3c)
nsec = struct.unpack("<H", rd(e_lfanew + 6, 2))[0]
opt_size = struct.unpack("<H", rd(e_lfanew + 20, 2))[0]
magic = struct.unpack("<H", rd(e_lfanew + 24, 2))[0]
if magic == 0x20b:
    image_base = struct.unpack("<Q", rd(e_lfanew + 24 + 24, 8))[0]
else:
    image_base = struct.unpack("<I", rd(e_lfanew + 24 + 28, 4))[0]
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    b = sec_off + i * 40
    name = rd(b, 8).rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", rd(b + 8, 16))
    secs.append((name, va, vsz, ro, rsz))
TEXT = [s for s in secs if s[0] == ".text"][0]
TEXT_VA = image_base + TEXT[1]
TEXT_OFF, TEXT_SZ = TEXT[3], min(TEXT[2], TEXT[4])
print("[PASS] A1 .text va=0x%x off=0x%x sz=0x%x image_base=0x%x" % (TEXT_VA, TEXT_OFF, TEXT_SZ, image_base))

def va2off(va):
    rva = va - image_base
    for name, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            return ro + (rva - sva)
    return None

# ── A2 +0x16c disp32 站点全 .text 扫描（Z4 同配方） ──
blob = rd(TEXT_OFF, TEXT_SZ)
pat = b"\x6c\x01\x00\x00"
WR_OPS = (0x89, 0xc7, 0xc6, 0x01, 0x09, 0x0b, 0x21, 0x29, 0x31, 0x33, 0x83, 0x81, 0x87, 0x8f, 0xf7, 0x99, 0x63)
RD_OPS = (0x8b, 0x03, 0x2b, 0x3b, 0x39, 0x8d, 0x0f, 0xf6)
ALL_OPS = frozenset(WR_OPS + RD_OPS)

def scan_sites():
    hits = []
    pos = 0
    while True:
        j = blob.find(pat, pos)
        if j < 0: break
        pos = j + 1
        va = TEXT_VA + j
        ok = None
        for back in (2, 3):
            if j - back < 0: continue
            modrm = blob[j - back + 1]
            op = blob[j - back]
            if 0x80 <= modrm < 0xc0 and op in ALL_OPS:
                ok = (op, modrm, back); break
        if not ok: continue
        hits.append((va, ok[0], ok[1]))
    return hits

sites = scan_sites()
band_cnt = Counter()
for va, op, modrm in sites:
    band_cnt[(va >> 16) & 0xffff] += 1
print("\nA2 +0x16c 站点分带统计（共 %d，重点带）:" % len(sites))
for k in sorted(band_cnt):
    if k in (0x6f28, 0x6f29, 0x6f2a, 0x6f2b, 0x6f2c, 0x6f2d, 0x6f2e, 0x6f2f, 0x6f30, 0x6f79):
        print("  0x6f%02x 带: %d" % (k & 0xff, band_cnt[k]))

# 精确带断言
def band_total(lo, hi):
    return sum(1 for va, op, m in sites if lo <= va < hi)
n_2f_list = [(va, op, m) for va, op, m in sites if 0x6f2f0000 <= va < 0x6f300000]
n_30 = band_total(0x6f300000, 0x6f310000)
n_79 = band_total(0x6f790000, 0x6f7a0000)
n_28 = band_total(0x6f280000, 0x6f290000)
n_2a6 = band_total(0x6f2a6000, 0x6f2a7000)
print("  计数: 0x6f28=%d 0x6f2f=%d 0x6f30=%d 0x6f79=%d 0x6f2a6xxx=%d" % (n_28, len(n_2f_list), n_30, n_79, n_2a6))
# 0x6f2f 带唯一命中登记: 0x6f2f266b = 0f 84 6c 01 00 00 (JE rel32, 位移 0x16c) —— Z4 配方固有
# 误报形态（back=2 op=0x0f 为两字节 opcode 前缀，非 [reg+0x16c] 内存访问），显式排除
assert len(n_2f_list) == 1 and n_2f_list[0][0] == 0x6f2f266b and n_2f_list[0][1] == 0x0f
b_je = rd(va2off(0x6f2f266b) - 2, 6)
assert b_je == bytes.fromhex("0f846c010000"), "0x6f2f266b je form"
print("  0x6f2f 带唯一命中=0x6f2f266b JE rel32(0x16c) 位移误报（非内存访问），排除")
assert n_30 == 0, "0x6f30 band has sites"
assert n_79 == 0, "0x6f79 band has sites"
print("[PASS] A2c 负断言: 0x6f2f（FUN_6f2f1190 开窗链，唯一命中=JE 位移误报）/0x6f30（FUN_6f30d990）/0x6f79（BN 更新层 FUN_6f790430·FUN_6f7aba90）带零 +0x16c 内存站点")

print("\nA2b 0x6f28-0x6f2f 带写站全列:")
w28 = []
for va, op, modrm in sites:
    if 0x6f280000 <= va < 0x6f300000 and op in WR_OPS:
        off = va2off(va)
        ctx = rd(off - 10, 26).hex()
        imm = ""
        if op == 0xc7:
            imm = " imm=0x%08x" % struct.unpack("<I", rd(off + 4, 4))[0]
        kind = {0x89: "mov [b+16c],r", 0xc7: "mov [b+16c],imm", 0xc6: "mov b[b+16c],imm8",
                0x01: "add", 0x83: "op83(cmp/add)", 0x39: "cmp"}.get(op, "op=%02x" % op)
        w28.append((va, kind, modrm, imm, ctx))
        print("  0x%x %-18s modrm=%02x%s  ctx=%s" % (va, kind, modrm, imm, ctx))
print("[PASS] A2b 0x6f28-0x6f2f 带写站数=%d" % len(w28))

# ── A3 写站宿主函数边界粗回扫（CC 填充→入口） ──
def func_head(va, maxback=0x4000):
    off = va2off(va)
    j = off
    lo = max(TEXT_OFF, off - maxback)
    while j > lo:
        if blob[j - TEXT_OFF] == 0xCC and blob[j - TEXT_OFF - 1] == 0xCC:
            k = j
            while blob[k - TEXT_OFF] == 0xCC:
                k += 1
            return TEXT_VA + (k - TEXT_OFF)
        j -= 1
    return None

print("\nA3 重点写站宿主函数粗界（CC 边界回扫）:")
FOCUS = (0x6f2886c9, 0x6f288e4e, 0x6f2a64f0, 0x6f2a6708, 0x6f2a6dd6, 0x6f2ce33a, 0x6f2cd7ab,
         0x6f2e40fb, 0x6f2b389e, 0x6f290223, 0x6f29c8a9, 0x6f2d5aae, 0x6f2d662e, 0x6f2e6062)
for tva in FOCUS:
    head = func_head(tva)
    if head:
        ho = va2off(head)
        pro = rd(ho, 12).hex()
        print("  写站 0x%x -> 宿主 ~0x%x (+0x%x) pro=%s" % (tva, head, tva - head, pro))
    else:
        print("  写站 0x%x -> 宿主未定（0x4000 内无 CC 边界）" % tva)

# ── A4 vtable 立即数/按名串引用扫描 ──
def find_all_le(vaddr):
    b = struct.pack("<I", vaddr)
    out = []
    pos = 0
    while True:
        j = blob.find(b, pos)
        if j < 0: break
        pos = j + 1
        out.append(TEXT_VA + j)
    return out

print("\nA4 .text 中双 vtable/按名串引用:")
vt_main = find_all_le(0x6f983948)   # CBattleNetPatchDialog 主 vtable
vt_sec  = find_all_le(0x6f983a38)   # 次 vtable
name_ref = find_all_le(0x6f97c3b8)  # "BattleNetPatchDialog" 串
print("  主表 0x6f983948 引用: %s" % [hex(x) for x in vt_main])
print("  次表 0x6f983a38 引用: %s" % [hex(x) for x in vt_sec])
print("  按名串 0x6f97c3b8 引用: %s" % [hex(x) for x in name_ref])
for x in vt_main + vt_sec:
    head = func_head(x)
    off = va2off(x)
    print("    0x%x 宿主 ~0x%x  ctx=%s" % (x, head or 0, rd(off - 10, 22).hex()))

# ── A5 两域函数入口枚举 ──
def entries_in(lo_va, hi_va):
    lo = va2off(lo_va); hi = va2off(hi_va)
    j = lo + 1
    prev_cc = blob[lo - TEXT_OFF] == 0xCC
    out = []
    while j < hi:
        b_ = blob[j - TEXT_OFF]
        if prev_cc and b_ != 0xCC:
            out.append(TEXT_VA + (j - TEXT_OFF))
        prev_cc = (b_ == 0xCC)
        j += 1
    return out

print("\nA5a 0x6f2a6d00-0x6f2a6f00 CC 边界函数入口:")
for e in entries_in(0x6f2a6d00, 0x6f2a6f00):
    print("  入口 0x%x pro=%s" % (e, rd(va2off(e), 14).hex()))
print("\nA5b 0x6f2ce200-0x6f2ce400 CC 边界函数入口:")
for e in entries_in(0x6f2ce200, 0x6f2ce400):
    print("  入口 0x%x pro=%s" % (e, rd(va2off(e), 14).hex()))
print("\nA5c 0x6f2e40e0-0x6f2e4120 CC 边界函数入口:")
for e in entries_in(0x6f2e40e0, 0x6f2e4120):
    print("  入口 0x%x pro=%s" % (e, rd(va2off(e), 14).hex()))

# ── A6 ctor 黄金锚断言 ──
def assert_bytes(va, expect, tag):
    off = va2off(va)
    got = rd(off, len(expect))
    assert got == expect, "anchor %s @0x%x: %s != %s" % (tag, va, got.hex(), expect.hex())
    print("[PASS] 锚 %s @0x%x = %s" % (tag, va, expect.hex()))

assert_bytes(0x6f2a6dca, bytes.fromhex("c786b400000038 3a986f".replace(" ", "")), "次 vtable 安装 mov [esi+0xb4],0x6f983a38")
assert_bytes(0x6f2a6dd4, bytes.fromhex("c7866c01000000000000"), "ctor 模式域初始化 mov [esi+0x16c],0")
assert_bytes(0x6f2a6dde, bytes.fromhex("c7867001000001000000"), "ctor +0x170 域初始化 mov [esi+0x170],1")
assert_bytes(0x6f2886c7, bytes.fromhex("c7866c01000000000000"), "W imm0 (FUN_6f2886a0 域, 指令起点)")
assert_bytes(0x6f288e4c, bytes.fromhex("c7866c01000003000000"), "W imm3 (0x6f288d70 域, 指令起点)")
assert_bytes(0x6f2e40f3, bytes.fromhex("8b4508568bf189866c010000"), "setter 形 mov eax,[ebp+8];push esi;mov esi,ecx;mov [esi+0x16c],eax")
assert_bytes(0x6f2cd7a9, bytes.fromhex("c7876c01000001000000"), "W imm1 (0x6f2cd7a9 指令起点)")
assert_bytes(0x6f2b389c, bytes.fromhex("c7876c01000001000000"), "W imm1 (0x6f2b389c 指令起点)")

print("\nDONE E-0179 zero-bridge scan v2")

# ── A7-A10 v3 终裁段（编排窗接手补）：双表枚举/虚槽归属/setter 三站/ctor 三域 ──
def u32va(va):
    o = va2off(va)
    return struct.unpack("<I", rd(o, 4))[0]

main_vt = [u32va(0x6f983948 + 4*i) for i in range(59)]
sec_vt  = [u32va(0x6f983a38 + 4*i) for i in range(9)]
assert 0x6f297f20 not in main_vt and 0x6f297f20 not in sec_vt, "guarded writer must not be BNPatchDialog slot"
assert 0x6f2e40f0 not in main_vt and 0x6f2e40f0 not in sec_vt, "setter must not be vtable slot"
assert 0x6f2ce350 not in main_vt, "mode reader not a slot"
assert main_vt[55] == 0x6f2ba9a0 and main_vt[3] == 0x6f0ac020
print("[PASS] A7 BNPatchDialog 双表 59+9 槽枚举：不含守卫体/setter/读方（slot55=0x6f2ba9a0/slot3=0x6f0ac020）")

def data_refs(func):
    # 全节扫描（vtable 引用落 .rdata/.data，非 .text）
    b = struct.pack("<I", func); out = []
    for name, sva, vsz, ro, rsz in secs:
        seg = rd(ro, rsz)
        pos = 0
        while True:
            j = seg.find(b, pos)
            if j < 0: break
            pos = j + 1
            out.append(image_base + sva + j)
    return out
r_g = data_refs(0x6f297f20); r_s = data_refs(0x6f2e40f0)
assert r_g == [0x6f97718c], r_g
assert r_s == [], r_s
print("[PASS] A8 守卫体 0x6f297f20 唯一数据引用=0x6f97718c（异类 CFrame 派生 vtable 槽）；setter 0x6f2e40f0 零数据引用=纯直调")

for site, pre, tag in ((0x6f2c8c0a, "6a008bce", "复位体域 setter(0)"),
                       (0x6f2d61d2, "6a00", "case2 域入口 setter(0)"),
                       (0x6f2dcbe5, "f7d81bc0f7d84850", "布尔变换 {-1,0} setter")):
    o = va2off(site); got = rd(o - len(pre)//2, len(pre)//2).hex()
    assert got == pre, (tag, got)
    print("[PASS] A9 call 锚 %s @0x%x pre=%s" % (tag, site, pre))
o = va2off(0x6f2c8ba2); assert rd(o-2, 2).hex() == "6a00", "reset +0x254 setter(0) pre"
print("[PASS] A9b 复位体 0x6f2c8ba0：+0x254 setter(0)@+0x2 → +0x16c setter(0)@0x6f2c8c0a 双清零序")

ctor = rd(va2off(0x6f2a6db0), 0x60)
assert bytes.fromhex("c7867401000000000000") in ctor, "ctor +0x174=0 anchor"
print("[PASS] A10 ctor 0x6f2a6db0 三域初始化：+0x16c=0/+0x170=1/+0x174=0（CDialog 基构+双 vtable 后）")

print("")
print("DONE E-0179 zero-bridge scan v3 (verdict: mode1/2/3 静态零直写=运行期路径)")
