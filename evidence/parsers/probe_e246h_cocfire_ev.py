#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246h_cocfire_ev.py v1 — E-0246 增补批 h：COC 类别键 fire 到达链/注册包装体级/事件对象类身份（R469 沿留①②③；零桥 capstone PE 直读，2026-12-18）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 面:
#   S1 面② 注册包装四体 own-body：FUN_6f0ac090/0x6f0ac0d0（ECX=帧→slot2(0x40120065/64,载荷,handler)+注销门）
#        ＋FUN_6f0ac110/0x6f0ac160（ECX 换装形：handler=入口 ECX、宿主=[ebp+8] 钮帧、载荷=类别键→FUN_6f0bf020）
#   S2 面① COC 侧站：slot55 三帧非空门+两注册站；spawner FUN_6f29e790 ac090/ac0d0 站（ECX=[esi+0x2a4]·e0315 join）
#   S3 面① fire 到达链：COC vtable slot2/3/4/5；abf80 fire 区全字节（新钉 mov eax,[esi]=fire 宿主 vft 装载站）；
#        fire 桥两层 FUN_6f0991f0（event+0xC=宿主写）→FUN_6f0562e0（转发 slot5）；FUN_6f056340 派发站
#        （node{+4 键,+8 handler,+0xC 载荷}→event+8:=载荷→handler->vt[3]）；查询/注销门 FUN_6f0566d0/FUN_6f056e00
#   S4 面① 钮帧身份：FDF GLUETEXTBUTTON→CGlueTextButtonWar3（COL 走查+slot2/3/4/5）；CDialogButton 对照
#        （slot3 空体 xor eax,eax;ret 4·slot4=0x6f0562e0 覆写形·ctor callers 恰 2 站=脚本域）；COptionsMenu vt
#   S5 面② callers 普查（E8+E9 双通道）＋FUN_6f094510 通用装载接线站（[edi+0x12c]/[0x130] 旗门→FUN_6f090750→ac110/ac160）
#   S6 面③ [0x6fb6639c] 事件对象：静态带四对象（CSliderValueChangeEvent/CDialogEvent/CCheckBoxChangeEvent/CEvent 逐键）
#        ＋COL→TD 类名机器走查＋vtable 2 槽定谳（slot0 自删哨/slot1 析构·+8 即 'CDialog.cpp' 串）＋CKeyEvent ctor
#        0x6f0abeb0（e0083 text_ref 0x6f0abec9=imm32 场归属）
#   S7 FDF 语料：War3Patch.mpq UI\FrameDef\Glue\OptionsMenu.fdf（E-0130 生效档）GLUETEXTBUTTON 两钮声明+sha256；
#        war3.mpq 基档 presence
# 输出: evidence/summaries/e246h-cocfire.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib, struct, sys, os
sys.stdout.reconfigure(encoding='utf-8')
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
MPQ_PATCH = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\War3Patch.mpq"
MPQ_BASE = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\war3.mpq"
FDF_NAME = r"UI\FrameDef\Glue\OptionsMenu.fdf"
FDF_PATCH_SHA = "9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85"
FDF_BASE_SHA = "d579a72c1d080bb2aa63aa5ae0e58fcafc6fd4cec38737bfdab389e4c69e1e2a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246h-cocfire.txt")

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
out("probe_e246h_cocfire_ev v1 — E-0246 增补批 h（COC fire 到达链/注册包装体级/事件对象类身份＝R469 沿留①②③）")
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
def read_str(va, n=96):
    off = va2off(va)
    if off is None:
        return "(unmapped)"
    s = rd(off, n)
    z = s.find(b"\x00")
    return s[:z if z >= 0 else n].decode("latin1")
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
def rel32_target(va):
    b = rd(va2off(va), 5)
    assert b[0] in (0xE8, 0xE9), "not E8/E9 @0x%x" % va
    return va + 5 + struct.unpack("<i", b[1:5])[0]
def col_walk(vt_va):
    col = u32(va2off(vt_va - 4))
    sig = struct.unpack("<I", rd(va2off(col), 4))[0]
    off, cdoff = struct.unpack("<II", rd(va2off(col + 4), 8))
    ptd = u32(va2off(col + 12))
    nm = read_str(ptd + 8, 96) if ptd else "(pTD=0)"
    return col, sig, off, cdoff, ptd, nm

# ============ S1 面②：注册包装四体 own-body ============
out("")
out("== S1 面② 注册包装四体 own-body（ac090/ac0d0 对称 0x31B·ac110/ac160 ECX 换装形 0x17B）==")
# FUN_6f0ac090（键 0x40120065）
ok(rd(va2off(0x6f0ac090), 3) == bytes.fromhex("558bec"), "S1 ac090 入口序言 @0x6f0ac090")
ok(rd(va2off(0x6f0ac093), 4) == bytes.fromhex("837d1000"), "S1 ac090 cmp [ebp+0x10],0（arg3 旗门）")
ok(rd(va2off(0x6f0ac097), 3) == bytes.fromhex("8b550c"), "S1 ac090 mov edx,[ebp+0xc]（arg2 handler）")
ok(rd(va2off(0x6f0ac09a), 2) == bytes.fromhex("7416"), "S1 ac090 je 0x6f0ac0b2（旗=0→注销支）")
ok(rd(va2off(0x6f0ac09c), 2) == bytes.fromhex("85d2"), "S1 ac090 test edx,edx")
ok(rd(va2off(0x6f0ac09e), 2) == bytes.fromhex("7412"), "S1 ac090 je（handler=0→注销支）")
ok(rd(va2off(0x6f0ac0a0), 2) == bytes.fromhex("8b01"), "S1 ac090 mov eax,[ecx]（ECX=帧 vft）")
ok(rd(va2off(0x6f0ac0a2), 1) == bytes.fromhex("52"), "S1 ac090 push edx（slot2 第3参=handler）")
ok(rd(va2off(0x6f0ac0a3), 3) == bytes.fromhex("ff7508"), "S1 ac090 push [ebp+8]（slot2 第2参=载荷码）")
ok(rd(va2off(0x6f0ac0a6), 5) == struct.pack("<5B", 0x68, 0x65, 0x00, 0x12, 0x40), "S1 ac090 push 0x40120065（slot2 键）")
ok(rd(va2off(0x6f0ac0ab), 3) == bytes.fromhex("ff5008"), "S1 ac090 call [eax+8]（帧->slot2=FUN_6f056af0 AddObserver）")
ok(rd(va2off(0x6f0ac0af), 3) == bytes.fromhex("c20c00"), "S1 ac090 ret 0xc")
ok(rel32_target(0x6f0ac0b8) == 0x6f056e00, "S1 ac090 注销支 call FUN_6f056e00(0x40120065,handler)")
ok(rd(va2off(0x6f0ac0c1), 4) == b"\xcc" * 4, "S1 ac090 体界 cc @0x6f0ac0c1（体长 0x31）")
# FUN_6f0ac0d0（键 0x40120064，对称）
ok(rd(va2off(0x6f0ac0d0), 3) == bytes.fromhex("558bec"), "S1 ac0d0 入口序言 @0x6f0ac0d0")
ok(rd(va2off(0x6f0ac0e6), 5) == struct.pack("<5B", 0x68, 0x64, 0x00, 0x12, 0x40), "S1 ac0d0 push 0x40120064（slot2 键）")
ok(rd(va2off(0x6f0ac0eb), 3) == bytes.fromhex("ff5008"), "S1 ac0d0 call [eax+8]（帧->slot2）")
ok(rel32_target(0x6f0ac0f8) == 0x6f056e00, "S1 ac0d0 注销支 call FUN_6f056e00(0x40120064,handler)")
ok(rd(va2off(0x6f0ac101), 4) == b"\xcc" * 4, "S1 ac0d0 体界 cc @0x6f0ac101（体长 0x31）")
# FUN_6f0ac110（ECX 换装形——勘正主钉）
ok(rd(va2off(0x6f0ac110), 3) == bytes.fromhex("558bec"), "S1 ac110 入口序言 @0x6f0ac110")
ok(rd(va2off(0x6f0ac113), 2) == bytes.fromhex("6a01"), "S1 ac110 push 1（bf020 旗=arg3）")
ok(rd(va2off(0x6f0ac115), 1) == bytes.fromhex("51"), "S1 ac110 push ecx（bf020 arg2=入口 ECX=当前屏=handler）")
ok(rd(va2off(0x6f0ac116), 3) == bytes.fromhex("8b4d08"), "S1 ac110 mov ecx,[ebp+8]（ECX 换装=钮帧=slot2 宿主——本刀勘正主钉）")
ok(rd(va2off(0x6f0ac119), 5) == struct.pack("<5B", 0x68, 0x65, 0x00, 0x12, 0x40), "S1 ac110 push 0x40120065（bf020 arg1=载荷）")
ok(rel32_target(0x6f0ac11e) == 0x6f0bf020, "S1 ac110 call FUN_6f0bf020")
ok(rd(va2off(0x6f0ac124), 3) == bytes.fromhex("c20400"), "S1 ac110 ret 4")
ok(rd(va2off(0x6f0ac127), 3) == b"\xcc" * 3, "S1 ac110 体界 cc @0x6f0ac127（体长 0x17）")
# FUN_6f0ac160（对称键 0x40120064）
ok(rd(va2off(0x6f0ac163), 2) == bytes.fromhex("6a01"), "S1 ac160 push 1")
ok(rd(va2off(0x6f0ac165), 1) == bytes.fromhex("51"), "S1 ac160 push ecx（handler=入口 ECX）")
ok(rd(va2off(0x6f0ac166), 3) == bytes.fromhex("8b4d08"), "S1 ac160 mov ecx,[ebp+8]（ECX 换装=钮帧）")
ok(rd(va2off(0x6f0ac169), 5) == struct.pack("<5B", 0x68, 0x64, 0x00, 0x12, 0x40), "S1 ac160 push 0x40120064")
ok(rel32_target(0x6f0ac16e) == 0x6f0bf020, "S1 ac160 call FUN_6f0bf020")
ok(rd(va2off(0x6f0ac174), 3) == bytes.fromhex("c20400"), "S1 ac160 ret 4")
ok(rd(va2off(0x6f0ac177), 3) == b"\xcc" * 3, "S1 ac160 体界 cc @0x6f0ac177（体长 0x17）")
# FUN_6f0bf020 转发复钉（e0115 既档）
ok(rd(va2off(0x6f0bf030), 2) == bytes.fromhex("8b01"), "S1 bf020 mov eax,[ecx]（ECX=slot2 宿主帧）")
ok(rd(va2off(0x6f0bf036), 5) == struct.pack("<5B", 0x68, 0x64, 0x00, 0x09, 0x40), "S1 bf020 push 0x40090064（ControlStandard 键）")
ok(rd(va2off(0x6f0bf03b), 3) == bytes.fromhex("ff5008"), "S1 bf020 call [eax+8]（帧->slot2(键,载荷,handler)）")
ok(rel32_target(0x6f0bf048) == 0x6f056e00, "S1 bf020 负路径 call FUN_6f056e00")

# ============ S2 面①：COC 侧站（slot55 门+注册站；spawner ac090/ac0d0 站） ============
out("")
out("== S2 面① COC 侧站（slot55 三帧非空门+ac110/ac160；spawner ac090/ac0d0·ECX=[esi+0x2a4]）==")
ok(rd(va2off(0x6f290243), 6) == bytes.fromhex("8b8e6c010000"), "S2 slot55 mov ecx,[esi+0x16c]（OK 帧）")
ok(rd(va2off(0x6f290249), 6) == bytes.fromhex("898674010000"), "S2 slot55 mov [esi+0x174],eax（Timeout 帧存储·批 g 复钉）")
ok(rd(va2off(0x6f29024f), 2) == bytes.fromhex("85c9"), "S2 slot55 test ecx,ecx（OK 帧非空门——本刀新钉）")
ok(rd(va2off(0x6f290251), 2) == bytes.fromhex("745b"), "S2 slot55 je 0x6f2902ae（缺帧跳过装配尾段）")
ok(rd(va2off(0x6f290253), 7) == bytes.fromhex("83be7001000000"), "S2 slot55 cmp [esi+0x170],0（Cancel 帧非空门）")
ok(rd(va2off(0x6f29025a), 2) == bytes.fromhex("7452"), "S2 slot55 je 0x6f2902ae")
ok(rd(va2off(0x6f29025c), 2) == bytes.fromhex("85c0"), "S2 slot55 test eax,eax（Timeout 帧非空门）")
ok(rd(va2off(0x6f29025e), 2) == bytes.fromhex("744e"), "S2 slot55 je 0x6f2902ae")
ok(rd(va2off(0x6f290260), 1) == bytes.fromhex("51"), "S2 slot55 push ecx（p1=OK 帧）")
ok(rd(va2off(0x6f290261), 2) == bytes.fromhex("8bce"), "S2 slot55 mov ecx,esi（ECX=COC=handler）")
ok(rel32_target(0x6f290263) == 0x6f0ac110, "S2 slot55 call FUN_6f0ac110（批 g 站复钉）")
ok(rd(va2off(0x6f290268), 6) == bytes.fromhex("ffb670010000"), "S2 slot55 push [esi+0x170]（p1=Cancel 帧）")
ok(rd(va2off(0x6f29026e), 2) == bytes.fromhex("8bce"), "S2 slot55 mov ecx,esi")
ok(rel32_target(0x6f290270) == 0x6f0ac160, "S2 slot55 call FUN_6f0ac160")
ok(rel32_target(0x6f2902a0) == 0x6f29f580, "S2 slot55 装配尾 call FUN_6f29f580（倒计时初值·批 g 复钉）")
# spawner FUN_6f29e790 尾站
ok(rd(va2off(0x6f29e89d), 6) == bytes.fromhex("8b8ea4020000"), "S2 spawner mov ecx,[esi+0x2a4]（COC 对话框·e0315 +0x2a4 既档 join）")
ok(rd(va2off(0x6f29e8a3), 2) == bytes.fromhex("6a01"), "S2 spawner push 1（ac090 旗）")
ok(rd(va2off(0x6f29e8a5), 1) == bytes.fromhex("56"), "S2 spawner push esi（handler=COptionsMenu）")
ok(rd(va2off(0x6f29e8a6), 2) == bytes.fromhex("6a17"), "S2 spawner push 0x17（载荷=确认 case）")
ok(rel32_target(0x6f29e8a8) == 0x6f0ac090, "S2 spawner call FUN_6f0ac090（COC->slot2(0x40120065,0x17,OptionsMenu)）")
ok(rd(va2off(0x6f29e8ad), 6) == bytes.fromhex("8b8ea4020000"), "S2 spawner mov ecx,[esi+0x2a4]（第二次）")
ok(rd(va2off(0x6f29e8b6), 2) == bytes.fromhex("6a18"), "S2 spawner push 0x18（载荷=取消 case）")
ok(rel32_target(0x6f29e8b8) == 0x6f0ac0d0, "S2 spawner call FUN_6f0ac0d0（COC->slot2(0x40120064,0x18,OptionsMenu)）")
# COptionsMenu 主表（ctor 0x6f288df0 站 0x6f288e32）
ok(rd(va2off(0x6f288e32), 6) == bytes.fromhex("c706ac92976f"), "S2 COptionsMenu ctor mov [esi],0x6f9792ac（主表）")
ok(rd(va2off(0x6f288e38), 10) == bytes.fromhex("c786b40000009493976f"), "S2 COptionsMenu ctor mov [esi+0xb4],0x6f979394（次表）")
om_vt = [u32(va2off(0x6f9792ac + i * 4)) for i in range(6)]
ok(om_vt[2] == 0x6f056af0 and om_vt[3] == 0x6f296850 and om_vt[4] == 0x6f0991f0 and om_vt[5] == 0x6f056300,
   "S2 COptionsMenu vt 0x6f9792ac slot2/3/4/5=0x6f056af0/0x6f296850/0x6f0991f0/0x6f056300（slot3=e0315 既档 join）")

# ============ S3 面①：fire 到达链（vtable+abf80 区+桥两层+派发站+查询/注销门） ============
out("")
out("== S3 面① fire 到达链（COC vtable·abf80 全区·FUN_6f0991f0/6f0562e0·FUN_6f056340 派发站·查询/注销门）==")
coc_vt = [u32(va2off(0x6f979194 + i * 4)) for i in range(6)]
ok(coc_vt[2] == 0x6f056af0 and coc_vt[3] == 0x6f296830 and coc_vt[4] == 0x6f0991f0 and coc_vt[5] == 0x6f056300,
   "S3 COC vt 0x6f979194 slot2/3/4/5=0x6f056af0/0x6f296830/0x6f0991f0/0x6f056300（slot4=fire 基桥）")
# abf80 fire 区（批 g 复钉+新钉 eax 源）
ok(rd(va2off(0x6f0abf8b), 5) == struct.pack("<5B", 0x68, 0x65, 0x00, 0x12, 0x40), "S3 abf80 push 0x40120065")
ok(rd(va2off(0x6f0abf90), 2) == bytes.fromhex("8bce"), "S3 abf80 mov ecx,esi（查询宿主=COC）")
ok(rel32_target(0x6f0abf92) == 0x6f0566d0, "S3 abf80 call FUN_6f0566d0（观察者查询门·批 g 复钉）")
ok(rd(va2off(0x6f0abf97), 2) == bytes.fromhex("85c0"), "S3 abf80 test eax,eax")
ok(rd(va2off(0x6f0abf99), 2) == bytes.fromhex("741c"), "S3 abf80 je 0x6f0abfb7（未注册→零 fire）")
ok(rd(va2off(0x6f0abf9b), 10) == bytes.fromhex("c705a463b66f65001240"), "S3 abf80 mov [0x6fb663a4],0x40120065（event+8=键）")
ok(rd(va2off(0x6f0abfa7), 6) == bytes.fromhex("8935ac63b66f"), "S3 abf80 mov [0x6fb663ac],esi（event+0x10=源对象）")
ok(rd(va2off(0x6f0abfad), 2) == bytes.fromhex("8b06"), "S3 abf80 mov eax,[esi]（fire 宿主 vft 装载——本刀新钉：fire 虚调宿主=COC 非事件对象）")
ok(rd(va2off(0x6f0abfaf), 5) == bytes.fromhex("689c63b66f"), "S3 abf80 push 0x6fb6639c（事件对象=栈参）")
ok(rd(va2off(0x6f0abfb4), 3) == bytes.fromhex("ff5010"), "S3 abf80 call [eax+0x10]（COC->slot4=FUN_6f0991f0）")
ok(rd(va2off(0x6f0abfb7), 2) == bytes.fromhex("5ec3"), "S3 abf80 pop esi/ret（体尾）")
# 桥两层
ok(rd(va2off(0x6f0991f3), 3) == bytes.fromhex("8b4508"), "S3 FUN_6f0991f0 mov eax,[ebp+8]（event）")
ok(rd(va2off(0x6f0991f6), 3) == bytes.fromhex("89480c"), "S3 FUN_6f0991f0 mov [eax+0xc],ecx（event+0xC=宿主写）")
ok(rel32_target(0x6f0991fd) == 0x6f0562e0, "S3 FUN_6f0991f0 尾跳 FUN_6f0562e0")
ok(rd(va2off(0x6f0562e6), 2) == bytes.fromhex("8b11"), "S3 FUN_6f0562e0 mov edx,[ecx]（宿主 vft）")
ok(rd(va2off(0x6f0562e9), 3) == bytes.fromhex("ff7008"), "S3 FUN_6f0562e0 push [eax+8]（键值=event+8）")
ok(rd(va2off(0x6f0562ec), 3) == bytes.fromhex("ff5214"), "S3 FUN_6f0562e0 call [edx+0x14]（宿主 slot5=FUN_6f056300）")
# FUN_6f056340 派发站
ok(rd(va2off(0x6f05637d), 4) == bytes.fromhex("0fb65301"), "S3 56340 movzx edx,byte[ebx+1]（真表+1 掩码·e0115 复钉）")
ok(rd(va2off(0x6f056385), 3) == bytes.fromhex("235508"), "S3 56340 and edx,[ebp+8]（桶索引=键&(掩码-1)）")
ok(rd(va2off(0x6f056388), 3) == bytes.fromhex("8b4304"), "S3 56340 mov eax,[ebx+4]（真表+4 桶表）")
ok(rd(va2off(0x6f056441), 3) == bytes.fromhex("394304"), "S3 56340 cmp [ebx+4],eax（node+4==键——本刀新钉派发站）")
ok(rd(va2off(0x6f056449), 3) == bytes.fromhex("8b430c"), "S3 56340 mov eax,[ebx+0xc]（node+0xC=载荷）")
ok(rd(va2off(0x6f05644d), 3) == bytes.fromhex("894108"), "S3 56340 mov [ecx+8],eax（event+8:=载荷覆写）")
ok(rd(va2off(0x6f056452), 2) == bytes.fromhex("8b02"), "S3 56340 mov eax,[edx]（handler vft·edx=node+8）")
ok(rd(va2off(0x6f056454), 3) == bytes.fromhex("ff500c"), "S3 56340 call [eax+0xc]（handler->vt[3]=槽3 派发）")
# 查询/注销门
ok(rd(va2off(0x6f0566d3), 3) == bytes.fromhex("8b4908"), "S3 FUN_6f0566d0 mov ecx,[ecx+8]（真表指针门）")
ok(rd(va2off(0x6f0566da), 2) == bytes.fromhex("6a00"), "S3 FUN_6f0566d0 push 0（arg2=0）")
ok(rel32_target(0x6f0566df) == 0x6f056710, "S3 FUN_6f0566d0 call FUN_6f056710（真表查询体）")
ok(rd(va2off(0x6f056e03), 3) == bytes.fromhex("8b4908"), "S3 FUN_6f056e00 mov ecx,[ecx+8]（真表指针门）")
ok(rel32_target(0x6f056e0b) == 0x6f056e20, "S3 FUN_6f056e00 尾跳 FUN_6f056e20（真表注销体）")

# ============ S4 面①：钮帧身份（CGlueTextButtonWar3/CDialogButton 对照） ============
out("")
out("== S4 面① 钮帧身份（GLUETEXTBUTTON→CGlueTextButtonWar3；CDialogButton 对照=脚本域）==")
col, sig, off, cd, ptd, nm = col_walk(0x6f975e7c)
ok(nm == ".?AVCGlueTextButtonWar3@@" and col == 0x6fa7e974 and sig == 0,
   "S4 CGlueTextButtonWar3 vt 0x6f975e7c COL 走查 name=%r COL=0x%x" % (nm, col))
gt = [u32(va2off(0x6f975e7c + i * 4)) for i in range(6)]
ok(gt[2] == 0x6f056af0 and gt[4] == 0x6f0991f0 and gt[5] == 0x6f056300,
   "S4 CGlueTextButtonWar3 slot2/4/5=0x6f056af0/0x6f0991f0/0x6f056300（slot2=注册宿主成立·slot4=完整基桥含宿主写）")
ok(gt[3] == 0x6f0aac60, "S4 CGlueTextButtonWar3 slot3=0x6f0aac60（事件分发体·E-0108 事实④ 既档域）")
# CDialogButton 对照
col, sig, off, cd, ptd, nm = col_walk(0x6f970e2c)
ok(nm == ".?AVCDialogButton@@" and col == 0x6fa77100 and ptd == 0x6fb8388c,
   "S4 CDialogButton vt 0x6f970e2c COL 走查（e0083 行机器复验）")
cb = [u32(va2off(0x6f970e2c + i * 4)) for i in range(6)]
ok(cb[2] == 0x6f056af0 and cb[3] == 0x6f021bb0 and cb[4] == 0x6f0562e0 and cb[5] == 0x6f056300,
   "S4 CDialogButton slot2/3/4/5=0x6f056af0/0x6f021bb0/0x6f0562e0/0x6f056300（slot4=0x6f0562e0 直挂覆写形=无宿主写）")
ok(rd(va2off(0x6f021bb0), 5) == bytes.fromhex("33c0c20400"), "S4 CDialogButton slot3 体=33c0 c20400（xor eax,eax;ret 4 空体 6B 站·脚本域对话钮零事件处理）")
ok(rd(va2off(0x6f021bb5), 2) == b"\xcc" * 2, "S4 CDialogButton slot3 体界 cc @0x6f021bb5")

# ============ S5 面②：callers 普查＋FUN_6f094510 通用装载接线站 ============
out("")
out("== S5 面② callers 普查（E8+E9 双通道）＋FUN_6f094510 通用装载接线站 ==")
tnm, tva2, tvsz2, tro2, trsz2 = next(s for s in secs if s[0] == ".text")
tbody = rd(tro2, trsz2)
def callers_of(target_va):
    hits = []
    i = tbody.find(b"\xe8")
    while i >= 0 and i < len(tbody) - 5:
        if tbody[i] in (0xE8, 0xE9):
            tgt = image_base + tva2 + i + 5 + struct.unpack("<i", tbody[i+1:i+5])[0]
            if tgt == target_va:
                hits.append(image_base + tva2 + i)
        i = tbody.find(b"\xe8", i + 1)
        if i < 0:
            break
    # E9 扫描（独立第二通道）
    i = tbody.find(b"\xe9")
    while i >= 0 and i < len(tbody) - 5:
        tgt = image_base + tva2 + i + 5 + struct.unpack("<i", tbody[i+1:i+5])[0]
        if tgt == target_va:
            if image_base + tva2 + i not in hits:
                hits.append(image_base + tva2 + i)
        i = tbody.find(b"\xe9", i + 1)
    return sorted(hits)
C90 = callers_of(0x6f0ac090)
CD0 = callers_of(0x6f0ac0d0)
C10 = callers_of(0x6f0ac110)
C60 = callers_of(0x6f0ac160)
ok(len(C90) == 16, "S5 ac090 callers=%d 站（16）" % len(C90))
ok(len(CD0) == 12, "S5 ac0d0 callers=%d 站（12）" % len(CD0))
ok(len(C10) == 14, "S5 ac110 callers=%d 站（14）" % len(C10))
ok(len(C60) == 10, "S5 ac160 callers=%d 站（10）" % len(C60))
for lst, va, tag in ((C90, 0x6f29e8a8, "spawner"), (C90, 0x6f3808f3, "GameOverMenu ctor"),
                     (CD0, 0x6f29e8b8, "spawner"), (CD0, 0x6f3808e6, "GameOverMenu ctor"),
                     (C10, 0x6f290263, "COC slot55"), (C10, 0x6f09456d, "装载接线站"),
                     (C10, 0x6f3959f9, "GameResult slot55"), (C60, 0x6f290270, "COC slot55"),
                     (C60, 0x6f094592, "装载接线站")):
    ok(va in lst, "S5 callers 0x%08x ∈ ac%s（%s）" % (va, "90" if va in C90 else ("d0" if va in CD0 else ("10" if va in C10 else "60")), tag))
ok(rd(va2off(0x6f09454d), 6) == bytes.fromhex("8b8f2c010000"), "S5 FUN_6f094510 mov ecx,[edi+0x12c]（确认接线旗门）")
ok(rel32_target(0x6f094561) == 0x6f090750, "S5 FUN_6f094510 call FUN_6f090750（工厂桥按名查帧·E-0225 join）")
ok(rd(va2off(0x6f09456a), 2) == bytes.fromhex("508b"), "S5 FUN_6f094510 push eax/mov ecx,esi（p1=查得钮帧·handler=esi 当前屏）")
ok(rel32_target(0x6f09456d) == 0x6f0ac110, "S5 FUN_6f094510 call FUN_6f0ac110（通用形=slot55 手工形同语义）")
ok(rd(va2off(0x6f094572), 6) == bytes.fromhex("8b8f30010000"), "S5 FUN_6f094510 mov ecx,[edi+0x130]（取消接线旗门）")
ok(rel32_target(0x6f094592) == 0x6f0ac160, "S5 FUN_6f094510 call FUN_6f0ac160")

# ============ S6 面③：[0x6fb6639c] 事件对象（静态带+COL 走查+2 槽+ctor） ============
out("")
out("== S6 面③ [0x6fb6639c] 事件对象带（四静态逐键+COL→TD 类名+vtable 2 槽+CKeyEvent ctor）==")
ok(u32(va2off(0x6fb66388)) == 0x6f95b5ac and u32(va2off(0x6fb66390)) == 0x40100064,
   "S6 静态带[0x6fb66388]={vt 0x6f95b5ac, 键 0x40100064}")
ok(u32(va2off(0x6fb6639c)) == 0x6f95b834 and u32(va2off(0x6fb663a4)) == 0xffffffff and u32(va2off(0x6fb663a8)) == 0 and u32(va2off(0x6fb663ac)) == 0,
   "S6 [0x6fb6639c]={vt 0x6f95b834, +4=0, +8 键=-1, +0xC 宿主=0, +0x10 源=0}（批 g S8 复钉+布局定谳）")
ok(u32(va2off(0x6fb663b0)) == 0x6f95b9c0 and u32(va2off(0x6fb663b8)) == 0x400c0064,
   "S6 静态带[0x6fb663b0]={vt 0x6f95b9c0, 键 0x400c0064}")
ok(u32(va2off(0x6fb663c4)) == 0x6f952160 and u32(va2off(0x6fb663cc)) == 0xffffffff,
   "S6 静态带[0x6fb663c4]={vt 0x6f952160, 键 -1}")
for vt, colx, ptdx, nmexp in ((0x6f95b834, 0x6fa6f0f4, 0x6fb7d214, ".?AVCDialogEvent@@"),
                              (0x6f95b9c0, 0x6fa6f1b4, 0x6fb7d248, ".?AVCCheckBoxChangeEvent@@"),
                              (0x6f95b5ac, 0x6fa6efb0, 0x6fb7d1b8, ".?AVCSliderValueChangeEvent@@"),
                              (0x6f952160, 0x6fa6b630, 0x6fb7a53c, ".?AVCEvent@@")):
    col, sig, off, cd, ptd, nm = col_walk(vt)
    ok(nm == nmexp and col == colx and ptd == ptdx and sig == 0,
       "S6 vt 0x%08x COL 走查 name=%r（COL 0x%x pTD 0x%x）" % (vt, nm, col, ptd))
# vtable 2 槽定谳
ok(u32(va2off(0x6f95b834)) == 0x6f031fb0 and u32(va2off(0x6f95b838)) == 0x6f0abf30,
   "S6 CDialogEvent vtable=2 槽 {slot0=0x6f031fb0 自删哨, slot1=0x6f0abf30 析构}（e0083「2 槽」维持）")
ok(rd(va2off(0x6f95b83c), 12) == b"CDialog.cpp\x00",
   "S6 vtable +8 即 'CDialog.cpp\\0' 串（0x6f95b83c）——表界=2 槽机器定谳")
ok(rd(va2off(0x6f0abf33), 4) == bytes.fromhex("f6450801"), "S6 slot1 test [ebp+8],1（flag&1）")
ok(rd(va2off(0x6f0abf3a), 6) == bytes.fromhex("c7064c21956f"), "S6 slot1 vtable 换 0x6f95214c")
ok(rd(va2off(0x6f0abf46), 5) == bytes.fromhex("68700b956f"), "S6 slot1 push 0x6f950b70（'delete' 名·E-0087 族）")
ok(rel32_target(0x6f0abf4c) == 0x6f1205ce, "S6 slot1 call FUN_6f1205ce（条件释放）")
# CKeyEvent ctor 0x6f0abeb0（e0083 text_ref 0x6f0abec9 归属）
ok(rd(va2off(0x6f0abeb0), 7) == bytes.fromhex("c7410400000000"), "S6 ctor mov [ecx+4],0")
ok(rd(va2off(0x6f0abeb9), 7) == bytes.fromhex("c74108ffffffff"), "S6 ctor mov [ecx+8],0xffffffff（键域空闲）")
ok(rd(va2off(0x6f0abec0), 7) == bytes.fromhex("c7410c00000000"), "S6 ctor mov [ecx+0xc],0（宿主域）")
ok(rd(va2off(0x6f0abec7), 6) == bytes.fromhex("c70134b8956f"), "S6 ctor mov [ecx],0x6f95b834（CDialogEvent::vftable）")
ok(u32(va2off(0x6f0abec9)) == 0x6f95b834, "S6 e0083 text_ref 0x6f0abec9=imm32 场（本站归属定谳·历史节 not_in_procedure 解明）")

# ============ S7 FDF 语料（GLUETEXTBUTTON 声明） ============
out("")
out("== S7 FDF 语料（War3Patch.mpq=生效档·GLUETEXTBUTTON 两钮声明）==")
try:
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import probe_e0167_fdf_panels as mpqmod
    arch = mpqmod.Archive(MPQ_PATCH)
    d = arch.read_file(FDF_NAME)
    assert d is not None, "FDF missing"
    fsha = hashlib.sha256(d).hexdigest()
    ok(len(d) == 27371 and fsha == FDF_PATCH_SHA, "S7 War3Patch.mpq OptionsMenu.fdf 27371B sha256=%s…" % fsha[:8])
    txt = d.decode("utf-8", errors="replace")
    ok('Frame "DIALOG" "OptionsConfirmDialog"' in txt, "S7 OptionsConfirmDialog DIALOG 帧在档")
    ok('Frame "GLUETEXTBUTTON" "ConfirmOKButton" INHERITS WITHCHILDREN "StandardButtonTemplate"' in txt,
       "S7 ConfirmOKButton=GLUETEXTBUTTON INHERITS StandardButtonTemplate（运行时类=CGlueTextButtonWar3 族）")
    ok('ControlShortcutKey "O"' in txt and 'TabFocusNext "ConfirmCancelButton"' in txt,
       "S7 ConfirmOKButton 快捷键 O+Tab 链")
    ok('Frame "GLUETEXTBUTTON" "ConfirmCancelButton" INHERITS WITHCHILDREN "StandardButtonTemplate"' in txt,
       "S7 ConfirmCancelButton=GLUETEXTBUTTON")
    ok('ControlShortcutKey "A"' in txt and 'TabFocusNext "ConfirmOKButton"' in txt,
       "S7 ConfirmCancelButton 快捷键 A+Tab 链")
    ok('Frame "TEXT" "OptionsTimeoutValue" INHERITS "StandardValueTextTemplate"' in txt,
       "S7 OptionsTimeoutValue TEXT 帧（slot55 第三绑定·批 g join）")
    arch_b = mpqmod.Archive(MPQ_BASE)
    db = arch_b.read_file(FDF_NAME)
    assert db is not None, "base FDF missing"
    bsha = hashlib.sha256(db).hexdigest()
    ok(len(db) == 24700 and bsha == FDF_BASE_SHA, "S7 war3.mpq 基档 24700B sha256=%s…" % bsha[:8])
    tb = db.decode("utf-8", errors="replace")
    ok('Frame "GLUETEXTBUTTON" "ConfirmOKButton"' in tb and "OptionsTimeoutValue" in tb,
       "S7 基档同含 GLUETEXTBUTTON 双钮+Timeout 帧（补丁档=E-0130 生效源）")
except AssertionError as e:
    raise
except Exception as e:
    lines.append("[SKIP] S7 语料通道不可用: %r" % (e,))
    out("[SKIP] S7 语料通道不可用: %r" % (e,))

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：注册包装四体 own-body（ac090/ac0d0=帧->slot2(0x40120065/64,载荷,handler)+FUN_6f056e00 注销门；"
    "ac110/ac160=ECX 换装形 push 1/push ecx/mov ecx,[ebp+8]→FUN_6f0bf020→钮帧->slot2(0x40090064,载荷=类别键,handler=当前屏)）；"
    "COC slot55 三帧非空门+两注册站；spawner 0x6f29e8a8/b8（ECX=[esi+0x2a4]·载荷 0x17/0x18·handler=OptionsMenu）；"
    "fire 到达链=钮帧注册表(node 键 0x40090064·载荷 0x40120065/64·handler=COC)→COC slot3 0x6f296830→evt≠0→FUN_6f0ac020 键支→"
    "abf80/abfc0 拆钟+查询门（FUN_6f0566d0）+[0x6fb6639c] 事件结构（键/源写序）→mov eax,[esi]=COC vft→call [eax+0x10]"
    "（fire 宿主=COC 非事件对象·勘正）→FUN_6f0991f0 event+0xC=COC→FUN_6f0562e0→FUN_6f056300→FUN_6f056340 派发站"
    "（node{+4 键,+8 handler,+0xC 载荷}→event+8:=载荷→handler->vt[3]）→OptionsMenu case 0x17/0x18（e0315 既档）；"
    "钮帧=GLUETEXTBUTTON→CGlueTextButtonWar3（slot2=0x6f056af0/slot4=0x6f0991f0 完整基桥）·CDialogButton 对照=脚本域"
    "（slot3 空体 33c0 c20400·slot4=0x6f0562e0 直挂覆写形·ctor callers 恰 2 站）；FUN_6f094510=通用装载接线站"
    "（[edi+0x12c]/[0x130] 旗门→FUN_6f090750→ac110/ac160）；[0x6fb6639c]=CDialogEvent（COL 走查 0x6fa6f0f4→0x6fb7d214→类名机器定谳）"
    "·vtable 2 槽 {0x6f031fb0,0x6f0abf30}·+8 即 'CDialog.cpp' 串·静态带四对象逐键 {CSliderValueChangeEvent@0x40100064/"
    "CDialogEvent@-1/CCheckBoxChangeEvent@0x400c0064/CEvent@-1}·ctor 0x6f0abeb0（e0083 text_ref 0x6f0abec9=imm32 场归属）；"
    "FDF=War3Patch.mpq OptionsMenu.fdf GLUETEXTBUTTON 双钮 INHERITS StandardButtonTemplate（快捷键 O/A）。")

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
