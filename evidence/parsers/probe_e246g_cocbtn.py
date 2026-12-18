#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246g_cocbtn.py v1 — E-0246 增补批 g：COC 按钮/回调链定谳（R467 沿留③；零桥 capstone PE 直读，2026-12-18）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 面:
#   S1 COC::slot55 装配体 0x6f290210 —— 三绑定查名 + FUN_6f0ac110/0x6f0ac160 类别键注册站（无 FUN_6f0bf020）
#   S2 COC::slot25=0x6f297d50 —— 键注册编排（0x201/0x200→FUN_6f09c700）尾跳 0x6f29f580
#   S3 slot57/58=拆钟 thunk —— add ecx,0x178; jmp 0x6f7c0420
#   S4 回调壳 0x6f0abf60/70→0x6f0abf80/0x6f0abfc0 —— vt+0xe4/0xe8 拆钟虚调 + 0x40120065/64 fire
#   S5 键对 imm32 站谱 + S6 0x6f0ac020 基类槽3 双门 + S7 注册包装体 + S8 全局事件结构 + S9 否证声明
# 输出: evidence/summaries/e246g-cocbtn.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib, struct, sys, os
sys.stdout.reconfigure(encoding='utf-8')
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246g-cocbtn.txt")

lines = []
def out(s=""):
    print(s)
    lines.append(s)
npass = 0
def ok(cond, label):
    global npass
    assert cond, "FAIL: " + label
    npass += 1
    lines.append("[PASS] " + label)

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "sha mismatch " + sha
out("probe_e246g_cocbtn v1 — E-0246 增补批 g（COC 按钮链/回调体定谳＝R467 沿留③）")
out("target Game.dll sha256 = " + sha)
npass += 1
lines.append("[PASS] S0 Game.dll sha256 基线")

f = open(DLL, "rb")
def rd(off, n):
    f.seek(off); return f.read(n)
def u32(off):
    return struct.unpack("<I", rd(off, 4))[0]
e_lfanew = u32(0x3c)
nsec = struct.unpack("<H", rd(e_lfanew + 6, 2))[0]
opt_size = struct.unpack("<H", rd(e_lfanew + 20, 2))[0]
image_base = struct.unpack("<I", rd(e_lfanew + 24 + 28, 4))[0]
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    b = sec_off + i * 40
    name = rd(b, 8).rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", rd(b + 8, 16))
    secs.append((name, va, vsz, ro, rsz))
def va2off(va):
    rva = va - image_base
    for name, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None
def read_str(va, n=64):
    off = va2off(va)
    s = rd(off, n)
    z = s.find(b"\x00")
    return s[:z if z >= 0 else n].decode("latin1")
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def rel32_target(va):
    b = rd(va2off(va), 5)
    assert b[0] in (0xE8, 0xE9), "not E8/E9 @0x%x" % va
    return va + 5 + struct.unpack("<i", b[1:5])[0]

# ============ S1 COC::slot55 装配体 0x6f290210 ============
out("")
out("== S1 COC::slot55 装配体 0x6f290210（0xB0 体）==")
ok(rd(va2off(0x6f290210), 1) == bytes.fromhex("56"), "S1 入口 push esi @0x6f290210")
KEYS = [(0x6f290215, 0x6f9793e4, 0x16c, "ConfirmOKButton"),
        (0x6f290227, 0x6f9793f4, 0x170, "ConfirmCancelButton"),
        (0x6f290239, 0x6f979408, 0x174, "OptionsTimeoutValue")]
for site, key, slot, nm in KEYS:
    kv = struct.unpack("<I", rd(va2off(site + 1), 4))[0]
    ok(kv == key and read_str(key) == nm,
       "S1 查名站 0x%x 键 0x%x=%r → [esi+0x%x]" % (site, key, nm, slot))
ok(rd(va2off(0x6f290221), 6) == bytes.fromhex("89866c010000"), "S1 写 [esi+0x16c]=OK 帧")
ok(rd(va2off(0x6f290233), 6) == bytes.fromhex("898670010000"), "S1 写 [esi+0x170]=Cancel 帧")
ok(rd(va2off(0x6f290249), 6) == bytes.fromhex("898674010000"), "S1 写 [esi+0x174]=Timeout 帧")
# 注册站：FUN_6f0ac110（this=COC, p1=OK 帧）/ FUN_6f0ac160（p1=Cancel 帧）
ok(rd(va2off(0x6f290260), 1) == bytes.fromhex("51"), "S1 push ecx（OK 帧＝栈参）@0x6f290260")
ok(rel32_target(0x6f290263) == 0x6f0ac110, "S1 call FUN_6f0ac110（0x40120065 注册包装，this=COC）")
ok(rel32_target(0x6f290270) == 0x6f0ac160, "S1 call FUN_6f0ac160（0x40120064 注册包装，p1=[esi+0x170] Cancel 帧）")
ok(rel32_target(0x6f290281) == 0x6f09cca0, "S1 call FUN_6f09cca0(0,0,1)")
ok(rel32_target(0x6f2902a0) == 0x6f29f580, "S1 装配尾 call FUN_6f29f580（倒计时初值写，e0315 既档对合）")
ins = [x for x in md.disasm(rd(va2off(0x6f2902c0), 3), 0x6f2902c0)]
ok(ins and ins[0].bytes == bytes.fromhex("55") and ins[1].bytes == bytes.fromhex("8bec"),
   "S1 体界：0x6f2902c0=次体序言（OptionsMenu::slot55 体起点，E-0272 事实①对合）——COC 装配体长 0xB0")
# 否证前置：装配体内零 FUN_6f0bf020 站
asm_body = rd(va2off(0x6f290210), 0xB0)
hits_bf = [i for i in range(len(asm_body) - 5) if asm_body[i] == 0xE8
           and 0x6f290210 + i + 5 + struct.unpack("<i", asm_body[i+1:i+5])[0] == 0x6f0bf020]
ok(hits_bf == [], "S9 否证前置：COC 装配体 0xB0 内零 FUN_6f0bf020 站（按钮注册=类别键观察者形非事件号形）")

# ============ S2 COC::slot25=0x6f297d50 键注册编排 ============
out("")
out("== S2 COC::slot25=0x6f297d50（0x28 体：0x201/0x200 键注册+尾跳倒计时初值）==")
ok(rd(va2off(0x6f297d50), 1) == bytes.fromhex("56"), "S2 入口 push esi")
ok(rel32_target(0x6f297d53) == 0x6f09baf0, "S2 call FUN_6f09baf0（基类族前置）")
ok(rd(va2off(0x6f297d58), 5) == bytes.fromhex("ba01020000"), "S2 mov edx,0x201（回车键码）")
ok(rel32_target(0x6f297d5f) == 0x6f09c700, "S2 call FUN_6f09c700（键盘键注册原语，键 0x201）")
ok(rd(va2off(0x6f297d64), 5) == bytes.fromhex("ba00020000"), "S2 mov edx,0x200（ESC 键码）")
ok(rel32_target(0x6f297d6b) == 0x6f09c700, "S2 call FUN_6f09c700（键 0x200）")
ok(rd(va2off(0x6f297d73), 1) == bytes.fromhex("e9"), "S2 尾 jmp")
rel = struct.unpack("<i", rd(va2off(0x6f297d74), 4))[0]
ok(0x6f297d73 + 5 + rel == 0x6f29f580, "S2 尾跳 FUN_6f29f580（倒计时初值，e0315 既档对合）")
ok(rd(va2off(0x6f297d78), 2) == bytes.fromhex("cccc"), "S2 体界 cc @0x6f297d78（体长 0x28）")

# ============ S3 slot57/58 拆钟 thunk ============
out("")
out("== S3 COC slot57=0x6f296150 / slot58=0x6f296160＝拆钟 thunk（各 0xB 体）==")
for va in (0x6f296150, 0x6f296160):
    ok(rd(va2off(va), 6) == bytes.fromhex("81c178010000"), "S3 0x%x add ecx,0x178（内嵌 CEventTimer 子对象）" % va)
    ok(rd(va2off(va + 6), 1) == bytes.fromhex("e9"), "S3 0x%x 尾 jmp" % va)
    rel = struct.unpack("<i", rd(va2off(va + 7), 4))[0]
    ok(va + 11 + rel == 0x6f7c0420, "S3 0x%x jmp FUN_6f7c0420（timer 清）" % va)
ok(rd(va2off(0x6f29615b), 2) == bytes.fromhex("cccc"), "S3 slot57 体界 cc @0x6f29615b")
ok(rd(va2off(0x6f29616b), 2) == bytes.fromhex("cccc"), "S3 slot58 体界 cc @0x6f29616b")

# ============ S4 回调壳 ============
out("")
out("== S4 回调壳 0x6f0abf60/70→0x6f0abf80/0x6f0abfc0＝拆钟虚调+类别键 fire ==")
ok(rd(va2off(0x6f0abf60), 1) == bytes.fromhex("e9"), "S4 0x6f0abf60 thunk jmp")
rel = struct.unpack("<i", rd(va2off(0x6f0abf61), 4))[0]
ok(0x6f0abf60 + 5 + rel == 0x6f0abf80, "S4 0x6f0abf60→0x6f0abf80")
ok(rd(va2off(0x6f0abf70), 1) == bytes.fromhex("e9"), "S4 0x6f0abf70 thunk jmp")
rel = struct.unpack("<i", rd(va2off(0x6f0abf71), 4))[0]
ok(0x6f0abf70 + 5 + rel == 0x6f0abfc0, "S4 0x6f0abf70→0x6f0abfc0")
# 0x6f0abf80 体（0x38：vt+0xe4 拆钟 + 0x40120065 fire）
ok(rd(va2off(0x6f0abf85), 6) == bytes.fromhex("ff90e4000000"), "S4 0x6f0abf80 虚调 vt+0xe4（槽57=拆钟 thunk）")
ok(rd(va2off(0x6f0abf8b), 5) == struct.pack("<5B", 0x68, 0x65, 0x00, 0x12, 0x40), "S4 push 0x40120065")
ok(rel32_target(0x6f0abf92) == 0x6f0566d0, "S4 call FUN_6f0566d0（观察者哈希查询，E-0102 事实④族）")
ok(rd(va2off(0x6f0abf9b), 10) == bytes.fromhex("c705a463b66f65001240"), "S4 mov dword ptr [0x6fb663a4],0x40120065")
ok(rd(va2off(0x6f0abfa7), 6) == bytes.fromhex("8935ac63b66f"), "S4 mov dword ptr [0x6fb663ac],esi（事件对象域）")
ok(rd(va2off(0x6f0abfb4), 2) == bytes.fromhex("ff50"), "S4 call dword ptr [eax+0x10]（vt+0x10=槽4 fire，E-0102 事实⑤）")
ok(rd(va2off(0x6f0abfb8), 1) == bytes.fromhex("c3"), "S4 0x6f0abf80 体尾裸 ret @0x6f0abfb8")
# 0x6f0abfc0 体（0x38：vt+0xe8 + 0x40120064）
ok(rd(va2off(0x6f0abfc5), 6) == bytes.fromhex("ff90e8000000"), "S4 0x6f0abfc0 虚调 vt+0xe8（槽58=拆钟 thunk）")
ok(rd(va2off(0x6f0abfcb), 5) == struct.pack("<5B", 0x68, 0x64, 0x00, 0x12, 0x40), "S4 push 0x40120064")
ok(rd(va2off(0x6f0abfdb), 10) == bytes.fromhex("c705a463b66f64001240"), "S4 mov dword ptr [0x6fb663a4],0x40120064")
ok(rd(va2off(0x6f0abff7), 2) == bytes.fromhex("5ec3"), "S4 0x6f0abfc0 体尾 pop esi/ret @0x6f0abff7-8（体长 0x39）")
ok(rd(va2off(0x6f0abff9), 7) == bytes.fromhex("cc") * 7, "S4 体间 cc 垫 7B @0x6f0abff9")
# 基类默认空体（批 f DIFF 语义闭环：CDialog 基表 slot57/58=裸 ret）
ok(rd(va2off(0x6f0ac000), 1) == bytes.fromhex("c3") and rd(va2off(0x6f0ac010), 1) == bytes.fromhex("c3"),
   "S4 CDialog 基表 slot57/58=0x6f0ac000/0x6f0ac010 裸 ret 空体（基类默认空，COC 覆写=拆钟 thunk）")

# ============ S5 键对 imm32 站谱 ============
out("")
out("== S5 0x40120064/0x40120065 .text imm32 场站谱 ==")
tnm, tva2, tvsz2, tro2, trsz2 = next(s for s in secs if s[0] == ".text")
tbody = rd(tro2, trsz2)
for key, exp in ((0x40120064, [0x6f0abfcc, 0x6f0abfe1, 0x6f0ac02a, 0x6f0ac0e7, 0x6f0ac0f4, 0x6f0ac16a]),
                 (0x40120065, [0x6f0abf8c, 0x6f0abfa1, 0x6f0ac0a7, 0x6f0ac0b4, 0x6f0ac11a])):
    pat = struct.pack("<I", key)
    hits = []
    i = tbody.find(pat)
    while i >= 0:
        hits.append(image_base + tva2 + i)
        i = tbody.find(pat, i + 1)
    ok(hits == exp, "S5 0x%x imm32 场站=%s" % (key, [hex(x) for x in hits]))

# ============ S6 0x6f0ac020 基类槽3 双门 ============
out("")
out("== S6 CDialog 基类槽3 分发器 0x6f0ac020 内 0x40120064/65 双门（E-0178 H4 既档对合复钉）==")
ok(rd(va2off(0x6f0ac020), 3) == bytes.fromhex("558bec"), "S6 入口序言 @0x6f0ac020")
ok(rd(va2off(0x6f0ac026), 3) == bytes.fromhex("8b4008"), "S6 mov eax,[eax+8]（事件码槽）")
ok(rd(va2off(0x6f0ac029), 5) == struct.pack("<5B", 0x2d, 0x64, 0x00, 0x12, 0x40), "S6 sub eax,0x40120064")
ok(rd(va2off(0x6f0ac030), 1) == bytes.fromhex("48"), "S6 dec eax（=0x40120065 比对）")

# ============ S7 注册包装体 ============
out("")
out("== S7 FUN_6f0ac110（0x40120065 注册包装）/ FUN_6f0ac160（0x40120064 注册包装）==")
ok(rd(va2off(0x6f0ac110), 3) == bytes.fromhex("558bec"), "S7 0x6f0ac110 入口序言")
ok(rd(va2off(0x6f0ac113), 2) == bytes.fromhex("6a01"), "S7 push 1")
ok(rd(va2off(0x6f0ac119), 5) == struct.pack("<5B", 0x68, 0x65, 0x00, 0x12, 0x40), "S7 push 0x40120065")
ok(rd(va2off(0x6f0ac160), 3) == bytes.fromhex("558bec"), "S7 0x6f0ac160 入口序言")
ok(rd(va2off(0x6f0ac169), 5) == struct.pack("<5B", 0x68, 0x64, 0x00, 0x12, 0x40), "S7 push 0x40120064")

# ============ S8 全局事件结构带 ============
out("")
out("== S8 全局事件结构 0x6fb6639c 带（静态初值）==")
ok(struct.unpack("<I", rd(va2off(0x6fb663a4), 4))[0] == 0xffffffff, "S8 [0x6fb663a4]=0xffffffff（键域空闲初值）")
ok(struct.unpack("<I", rd(va2off(0x6fb663ac), 4))[0] == 0x0, "S8 [0x6fb663ac]=0（对象域空初值）")
ok(struct.unpack("<I", rd(va2off(0x6fb6639c), 4))[0] == 0x6f95b834, "S8 [0x6fb6639c]=0x6f95b834（事件对象 vtable 静态带）")

# ============ S9 否证声明 ============
out("")
out("== S9 否证声明断言 ==")
COC = 0x6f979194
vt = [u32(va2off(COC + i * 4)) for i in range(59)]
ok(0x6f28db50 not in vt, "S9 COC 主表 59 槽零 FUN_6f28db50（无 close 链——批 f 交叉复验）")
ok(vt[56] == 0x6f0a2040 and vt[57] == 0x6f296150 and vt[58] == 0x6f296160,
   "S9 slot56/57/58=0x6f0a2040/0x6f296150/0x6f296160（57/58=拆钟 thunk，非按钮分发体——候选否证定谳）")

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：COC 装配体 0x6f290210 三绑定 {ConfirmOKButton→+0x16c/ConfirmCancelButton→+0x170/OptionsTimeoutValue→+0x174}"
    "＋FUN_6f0ac110/0x6f0ac160 类别键注册（0x40120065/0x40120064）；slot25=0x6f297d50 键注册编排（0x201/0x200→FUN_6f09c700→尾跳 0x6f29f580）；"
    "slot57/58=拆钟 thunk；回调壳 0x6f0abf60/70＝vt+0xe4/0xe8 拆钟虚调→0x40120065/64 fire（0x6f0566d0 查询→0x6fb6639c 事件结构→vt+0x10）；"
    "否证＝COC 无 close(kind) 链（类别键观察者形）。")

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
