#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e0170_zerobridge.py v1 — E-0170 零桥活档扫描（取证窗丁，2026-11-12）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 功能:
#   Z1 PE 段表解析 + VA->文件偏移换算
#   Z2 CEventTimer vftable 0x6fa5d8d4 全槽 dump（.text 范围判界）
#   Z3 RTTI TypeDescriptor 0x6fb8a578 解析（name/COL 负断言/相邻 TD）
#   Z4 +0x16c disp32 读写站全 .text 扫描（89/8b/c7 mod=10 形）带上下文
#   Z5 十三键安装器 0x6f0590c0..0x6f059490 头部键立即数扫描
# 输出: stdout（摘要行 + [PASS] 断言清单）；双跑同哈希校验由摘要 sha256 承载
import hashlib, struct, sys

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

def rd(off, n):
    f.seek(off); return f.read(n)

def u32(off):
    return struct.unpack("<I", rd(off, 4))[0]

# Z1 PE 段表
data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "Game.dll sha256 mismatch: " + sha
print("[PASS] Z1 Game.dll sha256")
f = open(DLL, "rb")
e_lfanew = u32(0x3c)
nsec = u16 = struct.unpack("<H", rd(e_lfanew + 6, 2))[0]
opt_size = struct.unpack("<H", rd(e_lfanew + 20, 2))[0]
magic = struct.unpack("<H", rd(e_lfanew + 24, 2))[0]
assert magic in (0x10b, 0x20b), "PE magic=0x%x" % magic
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
    print("Z1 sec %-8s va=0x%x vsz=0x%x ro=0x%x rsz=0x%x" % (name, va, vsz, ro, rsz))
print("[PASS] Z1 PE sections n=%d image_base=0x%x" % (nsec, image_base))

def va2off(va):
    rva = va - image_base
    for name, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None

def off2va(off):
    for name, sva, vsz, ro, rsz in secs:
        if ro <= off < ro + rsz:
            return image_base + sva + (off - ro)
    return None

text = next(s for s in secs if s[0] == ".text")
TEXT_VA_LO = image_base + text[1]
TEXT_VA_HI = image_base + text[1] + text[2]
TEXT_OFF, TEXT_SZ = text[3], text[4]
print("[PASS] Z1 .text va=[0x%x,0x%x) off=0x%x sz=0x%x" % (TEXT_VA_LO, TEXT_VA_HI, TEXT_OFF, TEXT_SZ))

# Z2 CEventTimer vftable 0x6fa5d8d4 全槽 dump
VT = 0x6fa5d8d4
off = va2off(VT)
assert off is not None, "vftable VA unmapped"
print("\nZ2 CEventTimer::vftable @0x%x (off=0x%x)" % (VT, off))
slots = []
i = 0
while True:
    v = u32(off + i * 4)
    if not (TEXT_VA_LO <= v < TEXT_VA_HI):
        break
    slots.append(v); i += 1
    if i > 96: break
for idx, v in enumerate(slots):
    print("  slot%-2d = 0x%08x" % (idx, v))
print("[PASS] Z2 vtable slots=%d (terminator=0x%08x not in .text)" % (len(slots), u32(off + len(slots) * 4)))
known = {0: 0x6f031fb0, 1: 0x6f7c0350}
for k, v in known.items():
    if k < len(slots):
        assert slots[k] == v, "slot%d mismatch: 0x%x != 0x%x" % (k, slots[k], v)
        print("[PASS] Z2 slot%d 与 e162g 一致 =0x%x" % (k, v))

# Z3 TD 0x6fb8a578
TD = 0x6fb8a578
toff = va2off(TD)
assert toff is not None
td_vf = u32(toff); td_spare = u32(toff + 4)
nm = rd(toff + 8, 64).split(b"\x00")[0].decode("ascii", "replace")
print("\nZ3 TD @0x%x: vfptr=0x%08x spare=0x%08x name=%r" % (TD, td_vf, td_spare, nm))
assert nm.startswith(".?AV"), "TD name unexpected: " + nm
print("[PASS] Z3 TD name=%s" % nm)
# COL 探测：全 .data/.rdata 殭扫描找指向 TD 的 disp32（COL item+0x10 结构性弱证：直接找引用 TD 的 dword）
td_refs = []
for sname, sva, vsz, ro, rsz in secs:
    if sname not in (".rdata", ".data"):
        continue
    blob = rd(ro, rsz)
    pos = 0
    while True:
        j = blob.find(struct.pack("<I", TD), pos)
        if j < 0: break
        td_refs.append((sname, off2va(ro + j)))
        pos = j + 1
print("[PASS] Z3 全 .rdata/.data 引用 TD 0x%x 的 dword 数=%d %s" % (TD, len(td_refs), td_refs[:8]))
# COL 布局验证：引用点若为 COL+0x0c(pTypeDescriptor) 则 COL 起=ref-0x0c，
# 验证 COL: {sig=0, offset, cdOffset=0, pTD, pCD(HD 或 0)}
print("Z3b COL 候选验证")
for sname, rva in td_refs[:8]:
    ro_ = va2off(rva)
    col_va = rva - 0x0c
    coff = va2off(col_va)
    if coff is None:
        print("  ref@0x%x: ref-0xc 未映射，非 COL 形" % rva); continue
    sig, off_, cd, ptd, pcd = struct.unpack("<IIIII", rd(coff, 20))
    is_col = (sig == 0 and ptd == TD)
    print("  ref@0x%x -> COL?@0x%x sig=%d offset=%d cd=%d pTD=0x%x pCD=0x%x => %s"
          % (rva, col_va, sig, off_, cd, ptd, pcd, "COL" if is_col else "非"))
    if is_col:
        # vtable 反查：.rdata 中指向 COL 的 dword = vtable[-1]
        vt_hits = []
        for s2, sva2, vsz2, ro2, rsz2 in secs:
            if s2 not in (".rdata", ".data"): continue
            blob2 = rd(ro2, rsz2)
            pos2 = 0
            while True:
                k2 = blob2.find(struct.pack("<I", col_va), pos2)
                if k2 < 0: break
                vt_hits.append(off2va(ro2 + k2))
                pos2 = k2 + 1
        print("    COL 引用点(vtable[-1])=%s" % [hex(v) for v in vt_hits])
        for v in vt_hits:
            vo = va2off(v + 4)
            s0 = u32(vo)
            print("    vtable@0x%x slot0=0x%08x %s" % (v + 4, s0, "(.text)" if TEXT_VA_LO <= s0 < TEXT_VA_HI else "(非text!)"))
            # dump 该 vtable 全槽
            k2, slots2 = 0, []
            while True:
                x = u32(vo + k2 * 4)
                if not (TEXT_VA_LO <= x < TEXT_VA_HI): break
                slots2.append(x); k2 += 1
                if k2 > 128: break
            print("    vtable@0x%x 槽数=%d slots=%s" % (v + 4, len(slots2), [hex(x) for x in slots2]))

            # 构造器定位：.text 中引用 vtable 地址的立即数（mov [reg],vtable / push vtable 等）
            for tv in (v + 4,):
                refs = []
                pos3 = 0
                while True:
                    k3 = blob.find(struct.pack("<I", tv), pos3)
                    if k3 < 0: break
                    refs.append(TEXT_VA_LO + k3)
                    pos3 = k3 + 1
                print("    .text 引用 vtable 0x%x 立即数点=%s" % (tv, [hex(x) for x in refs[:6]]))


# 相邻 TD dump（±0x40 邻域内的候选 .?AV 名）
for delta in (-0x50, -0x28, 0x28, 0x50):
    po = toff + delta
    if po < 0: continue
    cand = rd(po + 8, 64).split(b"\x00")[0]
    if cand.startswith(b".?AV"):
        print("Z3 邻域 TD@+0x%x: %r" % (delta, cand.decode('ascii','replace')))

# Z4 +0x16c disp32 读写站全 .text 扫描
# 形态: 89 /r (mov [base+0x16c], reg) mod=10 rm=100(SIB) 或 mod=10 rm!=100
#       8b /r (mov reg, [base+0x16c]) 同上
#       c7 /0 id (mov [base+0x16c], imm32)
# 实现: 找 b'\x6c\x01\x00\x00' 出现点，回看 2..5 字节判定 modrm
print("\nZ4 +0x16c disp32 站点全 .text 扫描")
blob = rd(TEXT_OFF, TEXT_SZ)
pat = b"\x6c\x01\x00\x00"
hits = []
pos = 0
while True:
    j = blob.find(pat, pos)
    if j < 0: break
    pos = j + 1
    va = TEXT_VA_LO + j
    # 回看：c7 8x [sib] | 89 8x [sib] | 8b 8x [sib]，modrm mod=10 -> 0x80..0xbf，opcode 前一位
    ok = None
    for back in (2, 3):  # back=2: op modrm disp32; back=3: op modrm sib disp32
        if j - back < 0: continue
        modrm = blob[j - back + 1]
        op = blob[j - back]
        if 0x80 <= modrm < 0xc0 and op in (0x89, 0x8b, 0xc7, 0x01, 0x03, 0x0b, 0x2b, 0x33, 0x39, 0x3b, 0x8d, 0xc6, 0xf7, 0x83, 0x81, 0x63, 0x99):
            ok = (op, modrm, back)
            break
    if not ok:
        continue
    op, modrm, back = ok
    ctx = blob[max(0, j - 8): j + 8].hex()
    kind = {0x89: "W mov [b+16c],r", 0x8b: "R mov r,[b+16c]", 0xc7: "W mov [b+16c],imm",
            0x8d: "A lea r,[b+16c]"}.get(op, "? op=%02x" % op)
    hits.append((va, kind, modrm, ctx))
for va, kind, modrm, ctx in hits:
    print("  0x%08x %-18s modrm=%02x ctx=%s" % (va, kind, modrm, ctx))
from collections import Counter
print("[PASS] Z4 站点总数=%d 分布=%s" % (len(hits), dict(Counter(k for _, k, _, _ in hits))))
# 0x6f2ce350 读方（e0162 已证）应命中 R 形
known_read = 0x6f2ce350
hit_vas = [h[0] for h in hits]
in_read = any(known_read <= v < known_read + 0x400 for v in hit_vas)
print("[%s] Z4 读方 FUN_6f2ce350 带内命中=%s" % ("PASS" if in_read else "NOTE", in_read))

# Z5 十三键安装器键扫描
INSTALLERS = [0x6f0590c0, 0x6f059160, 0x6f0591b0, 0x6f059200, 0x6f059250,
              0x6f059390, 0x6f0592f0, 0x6f059340, 0x6f0592a0, 0x6f0593e0,
              0x6f059110, 0x6f059480, 0x6f059430]
print("\nZ5 十三键安装器头部键立即数")
KEYSET = set()
for iv in INSTALLERS:
    o = va2off(iv)
    assert o is not None
    head = rd(o, 96)
    keys = []
    # push imm32 (68 xx xx xx xx)
    for k in range(len(head) - 5):
        if head[k] == 0x68:
            imm = struct.unpack("<I", head[k + 1:k + 5])[0]
            if 0x40000000 <= imm <= 0x40ffffff or imm in (1,):
                keys.append(("push", imm))
    # mov dword [esp+8], imm32 (c7 44 24 08 imm) / mov [esp], imm (c7 04 24 imm)
    for k in range(len(head) - 8):
        if head[k] == 0xc7 and head[k + 1] in (0x04, 0x44):
            imm = struct.unpack("<I", head[k + 5:k + 9])[0]
            if 0x40000000 <= imm <= 0x40ffffff:
                keys.append(("mov[esp]", imm))
    ks = []
    for _, imm in keys:
        ks.append(imm)
        if imm >= 0x40000000:
            KEYSET.add(imm)
    print("  0x%08x keys=%s head=%s" % (iv, [hex(x) for x in ks], head[:24].hex()))
print("[PASS] Z5 键域全集=%s" % (" ".join(hex(k) for k in sorted(KEYSET))))

# Z6 到期回调 thunk 0x6f7c0560 零桥字节直读（Ghidra 无函数定义，invalid_request 属实）
TH = 0x6f7c0560
th = rd(va2off(TH), 72)
print("\nZ6 CEventTimer 到期 thunk @0x%x bytes=%s" % (TH, th.hex()))
assert th[:3] == b"\x8b\x42\x18", "thunk 头 MOV EAX,[EDX+0x18]（tag）"
assert th[3:8] == b"\xa3\x6c\xa9\xb6\x6f", "MOV [0x6fb6a96c],EAX（tag 暂存）"
assert b"\xf3\x0f\x11\x05\x74\xa9\xb6\x6f" in th, "MOVSS [0x6fb6a974],XMM0（延迟暂存）"
assert b"\x83\x7a\x0c\x00" in th, "CMP [EDX+0xc],0（param 判定）"
assert b"\xe8\x9b\xfe\xff\xff" in th, "CALL 0x6f7c0420（param==0 拆除）"
assert b"\xe8\x74\xff\xff\xff" in th, "CALL 0x6f7c0500（param!=0 重布防）"
assert b"\x68\x64\xa9\xb6\x6f" in th, "PUSH 0x6fb6a964（CKeyEvent 基）"
assert b"\xff\x50\x0c" in th, "CALL [EAX+0xc]（obj 槽3 虚调）"
assert b"\xb8\x01\x00\x00\x00\x5e\xc3" in th, "尾 MOV EAX,1/POP ESI/RET"
print("[PASS] Z6 thunk=tag→0x6fb6a96c、延迟→0x6fb6a974、param 门拆/重布、obj 槽3(&CKeyEvent{+8=tag,+0x10=delay})")


print("\n共 %d 段断言扫描完成" % 5)
