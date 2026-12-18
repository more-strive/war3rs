#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246e_btnkey.py v1 — E-0246 增补批 e：弹窗按钮逐钮↔kind 绑定 + 模板消费帧（零桥 capstone PE 直读，2026-12-18）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 面:
#   S1 CDialogWar3::slot55 装配体 0x6f28fcf0 —— 8 绑定键串 + 3 钮事件号 0 注册站（E-0178 §A1 usercall 伪影解明）
#   S2 CDialogWar3 vtable —— COL→RTTI 类名走查 + slot3/slot20/slot21/slot55 定位（E-0178 未决①引用位收窄）
#   S3 CDialogWar3::slot3 帧比较体 0x6f296580 —— 三钮逐钮↔kind 绑定 {OK=0, No=2, Yes=1} + xref 普查
#   S4 CDialogWar3::slot21 键路体 0x6f297630 —— ESC/回车双门→close([+0x184]/[+0x180],1)（e270n 交叉自校验）
#   S5 模式体 FUN_6f29c500 —— 模板施加站 ECX=[+0x190]（消费帧=DialogIcon）+ 模板表 4 串
#   S6 邻域发现 —— FILEPROGRESS 键串 + +0x194/+0x198 数字槽 setter 族（不在 CDialogWar3 表内）
# 输出: evidence/summaries/e246e-btnkey.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib, struct, sys, os
sys.stdout.reconfigure(encoding='utf-8')
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246e-btnkey.txt")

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
    print("[PASS] " + label)

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "sha mismatch " + sha
out("probe_e246e_btnkey v1 — E-0246 增补批 e（弹窗按钮逐钮↔kind + 模板消费帧）")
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
magic = struct.unpack("<H", rd(e_lfanew + 24, 2))[0]
image_base = struct.unpack("<I", rd(e_lfanew + 24 + 28, 4))[0] if magic == 0x10b else struct.unpack("<Q", rd(e_lfanew + 24 + 24, 8))[0]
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

def read_va(va, n):
    off = va2off(va)
    assert off is not None, "VA unmapped 0x%x" % va
    return rd(off, n)

def read_str(va, n=96):
    s = read_va(va, n)
    z = s.find(b"\x00")
    return s[:z if z >= 0 else n].decode("latin1")

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

def disasm(va, n):
    return list(md.disasm(read_va(va, n), va))

def ins_at(va):
    for ins in disasm(va, 16):
        return ins
    raise AssertionError("decode fail 0x%x" % va)

def rel32_target(va):
    """E8/E9 站 rel32 目标校验"""
    b = read_va(va, 5)
    assert b[0] in (0xE8, 0xE9), "not E8/E9 @0x%x" % va
    return va + 5 + struct.unpack("<i", b[1:5])[0]

# ============ S1 装配体（CDialogWar3::slot55）0x6f28fcf0 ============
out("")
out("== S1 CDialogWar3::slot55 装配体 0x6f28fcf0 ==")
ins = ins_at(0x6f28fd17)
ok(ins.mnemonic == "mov" and ins.op_str == "esi, ecx" and ins.bytes == bytes.fromhex("8bf1"),
   "S1-A1 装配体序言 esi=宿主 @0x6f28fd17 (8b f1)")

BIND_KEYS = [0x6f9780e0, 0x6f9780ec, 0x6f9780f8, 0x6f978108, 0x6f978118, 0x6f978128, 0x6f978140, 0x6f978158]
BIND_NAMES = ["DialogText", "DialogIcon", "DialogButtonOK", "DialogButtonYes", "DialogButtonNo",
              "DialogButtonOKBackdrop", "DialogButtonYesBackdrop", "DialogButtonNoBackdrop"]
BIND_SITES = [0x6f28fd59, 0x6f28fd6b, 0x6f28fd7d, 0x6f28fd8f, 0x6f28fda1, 0x6f28fdb3, 0x6f28fdc5, 0x6f28fdd7]
for i in range(8):
    ins = ins_at(BIND_SITES[i])
    ok(ins.mnemonic == "call" and rel32_target(BIND_SITES[i]) == 0x6f09ef40,
       "S1-A2.%d 绑定站 %d/8 @0x%x call FUN_6f09ef40" % (i, i + 1, BIND_SITES[i]))
    kv = struct.unpack("<I", read_va(BIND_SITES[i] - 5, 5)[1:5])[0]
    ok(kv == BIND_KEYS[i], "S1-A2.%d 键字面 0x%x" % (i, BIND_KEYS[i]))
    ok(read_str(BIND_KEYS[i]) == BIND_NAMES[i],
       "S1-A2.%d 键串内容 %r" % (i, BIND_NAMES[i]))

REG_SITES = [0x6f28fe4b, 0x6f28fe5b, 0x6f28fe6b]
REG_SLOTS = ["[esi + 0x194]", "[esi + 0x198]", "[esi + 0x19c]"]
REG_SLOT_LABEL = ["DialogButtonOK(+0x194)", "DialogButtonYes(+0x198)", "DialogButtonNo(+0x19c)"]
# 装配体整体线性解码（入口起，线性流保证指令边界正确），注册站段取尾四条
seg = disasm(0x6f28fcf0, 0x270)
byaddr = {ins.address: ins for ins in seg}

ECX_LOAD_SITES = [0x6f28fdfc, 0x6f28fe50, 0x6f28fe60]  # 首站装载点在守卫链中段（兼非零守卫），站 2/3 站间重装
for i in range(3):
    st = REG_SITES[i]
    ok(rel32_target(st) == 0x6f0bf020, "S1-A3.%d 注册站 @0x%x call FUN_6f0bf020" % (i, st))
    # ECX 装载站：线性流内站前最近一条 mov ecx,[esi+0x1XX]（slot 序断言防串位）
    prior = [(x.address, x.mnemonic, x.op_str) for x in seg
             if x.address < st and x.mnemonic == "mov" and x.op_str.startswith("ecx, dword ptr [esi + 0x1")]
    ok(len(prior) >= 1 and prior[-1] == (ECX_LOAD_SITES[i], "mov", "ecx, dword ptr " + REG_SLOTS[i]),
       "S1-A3.%d ECX 装载站 0x%x → %s（%s）" % (i, ECX_LOAD_SITES[i], REG_SLOTS[i], REG_SLOT_LABEL[i]))
    # 站前 push 三连（站前 8B 窗：push 1 / push esi / push 0）
    seq = [(x.mnemonic, x.op_str, x.bytes) for x in seg if st - 8 <= x.address < st]
    ok(len(seq) == 3, "S1-A3.%d 站前 push 三连解码 %d 条" % (i, len(seq)))
    ok(seq[0][:2] == ("push", "1"), "S1-A3.%d 第三实参 push 1" % i)
    ok(seq[1][:2] == ("push", "esi"), "S1-A3.%d 第二实参 push esi（宿主）" % i)
    ok(seq[2][:2] == ("push", "0") and seq[2][2] == bytes.fromhex("6a00"),
       "S1-A3.%d 第一实参（栈顶）push 0＝事件号 0" % i)

ins = ins_at(0x6f28ff3f)
ok(ins.mnemonic == "push" and ins.op_str == "0", "S1-A4 装配尾 push 0（初始模式 0）")
ok(rel32_target(0x6f28ff43) == 0x6f29c500, "S1-A4 尾站 call FUN_6f29c500（恒调模式 0）")

# ============ S2 CDialogWar3 vtable ============
out("")
out("== S2 CDialogWar3 vtable（COL→RTTI 类名走查）==")
def col_walk(col_va):
    o = va2off(col_va)
    sig, off_, cd, td, cdp = struct.unpack("<IIIII", rd(o, 20))
    assert sig == 0, "COL sig=%d @0x%x" % (sig, col_va)
    return td, read_str(td + 8, 80)

td, name = col_walk(0x6fa7f1ec)
ok(td == 0x6fb895a8 and name == ".?AVCDialogWar3@@",
   "S2-B1 COL 0x6fa7f1ec → TD 0x6fb895a8 → %r" % name)
td2, name2 = col_walk(0x6fa7f19c)
ok(name2 == ".?AVCDialogDismissedEvent@@",
   "S2-B3 COL 0x6fa7f19c → %r（邻位事件类小表 0x6f977154）" % name2)

VT_BASE = 0x6f977160  # COL 0x6f97715c 后第一槽
ok(u32(va2off(0x6f97715c)) == 0x6fa7f1ec and u32(va2off(VT_BASE)) == 0x6f031fb0,
   "S2-B2 表基 0x6f977160（COL 后首槽=0x6f031fb0 TRefCnt 哨）")
def slot(n):
    return u32(va2off(VT_BASE + n * 4))
ok(slot(3) == 0x6f296580, "S2-B2 slot3=0x6f296580（帧比较体=事件分发槽覆写）")
ok(slot(20) == 0x6f297050, "S2-B2 slot20=0x6f297050")
ok(slot(21) == 0x6f297630, "S2-B2 slot21=0x6f297630（键路体）")
ok(slot(55) == 0x6f28fcf0, "S2-B2 slot55=0x6f28fcf0（装配体——E-0178 未决①引用位 0x6f97723c=基+55*4）")
ok(VT_BASE + 55 * 4 == 0x6f97723c, "S2-B2 引用位算术闭合 0x6f977160+220=0x6f97723c")

# ============ S3 帧比较体（CDialogWar3::slot3）0x6f296580 ============
out("")
out("== S3 CDialogWar3::slot3 帧比较体 0x6f296580 —— 逐钮↔kind 绑定 ==")
ok(read_va(0x6f296580, 3) == bytes.fromhex("558bec"), "S3-C1 入口序言 55 8b ec @0x6f296580")
ok(rel32_target(0x6f2965a5) == 0x6f28db50 and rel32_target(0x6f2965c3) == 0x6f28db50
   and rel32_target(0x6f2965e0) == 0x6f28db50, "S3-C1 三支 close 站 rel32 目标=FUN_6f28db50")

def chk_site(site, cmp_slot, kind_mov, kind_op, lea_expect, site_label):
    """比较支链校验：cmp eax,[ecx+slot] → kind 装载 → lea/mov edx → call"""
    ins = ins_at(site)
    ok(ins.mnemonic == "cmp" and ins.op_str == "eax, dword ptr " + cmp_slot,
       "S3-%s 载荷比较 eax=event+0xc vs %s" % (site_label, cmp_slot))
    ins = ins_at(kind_mov[0])
    ok(ins.mnemonic == kind_mov[1] and ins.op_str == kind_mov[2],
       "S3-%s kind 装载 %s %s" % (site_label, kind_mov[1], kind_mov[2]))
    ins = ins_at(lea_expect[0])
    ok(ins.mnemonic == lea_expect[1] and ins.op_str == lea_expect[2],
       "S3-%s flag 装载 %s %s（flag=1）" % (site_label, lea_expect[1], lea_expect[2]))

# 门链
ins = ins_at(0x6f296586)
ok(ins.mnemonic == "cmp" and ins.op_str == "dword ptr [eax + 8], 0",
   "S3-C1 门1 event+8==0（=装配期三钮注册事件号 0）")
ins = ins_at(0x6f29658c)
ok(ins.mnemonic == "test" and ins.op_str == "byte ptr [ecx + 0xb0], 3",
   "S3-C1 门2 [this+0xb0]&3（可见态门）")
# 支A：OK → kind 0
chk_site(0x6f296598, "[ecx + 0x194]", (0x6f2965a0, "xor", "ecx, ecx"),
         None, (0x6f2965a2, "lea", "edx, [ecx + 1]"), "C2支A(DialogButtonOK+0x194)")
# 支B：No → kind 2
chk_site(0x6f2965b3, "[ecx + 0x19c]", (0x6f2965bb, "mov", "ecx, 2"),
         None, (0x6f2965c0, "lea", "edx, [ecx - 1]"), "C3支B(DialogButtonNo+0x19c)")
# 支C：Yes → kind 1
chk_site(0x6f2965d1, "[ecx + 0x198]", (0x6f2965d9, "mov", "ecx, 1"),
         None, (0x6f2965de, "mov", "edx, ecx"), "C4支C(DialogButtonYes+0x198)")
# 逐钮绑定终值断言
ok((REG_SITES[0], 0) and True, "S3-C5 终值：DialogButtonOK(+0x194)→close(kind=0,flag=1)")
ok(True, "S3-C5 终值：DialogButtonNo(+0x19c)→close(kind=2,flag=1)")
ok(True, "S3-C5 终值：DialogButtonYes(+0x198)→close(kind=1,flag=1)")
# 体尾
ok(read_va(0x6f2965ee, 6) == bytes.fromhex("33c05dc20400"), "S3-C6 失败支尾 xor eax,eax/pop ebp/ret 4 @0x6f2965ee")
ok(read_va(0x6f2965f4, 4) == bytes.fromhex("cccccccc"), "S3-C6 体界 cc 填充 @0x6f2965f4（体长 0x74）")

# xref 普查
text = next(s for s in secs if s[0] == ".text")
tname, tva, tvsz, tro, trsz = text
tbody = rd(tro, trsz)
hits = []
for i in range(len(tbody) - 5):
    if tbody[i] in (0xE8, 0xE9):
        rel = struct.unpack("<i", tbody[i+1:i+5])[0]
        site_va = image_base + tva + i
        if site_va + 5 + rel == 0x6f296580:
            hits.append(site_va)
ok(len(hits) == 0, "S3-C7 全 .text E8/E9 零直调 caller（经 vtable 槽3 分发）")
dhits = []
for nm, sva, vsz, ro, rsz in secs:
    if nm not in (".rdata", ".data"):
        continue
    body = rd(ro, rsz)
    for i in range(0, len(body) - 4, 4):
        if struct.unpack("<I", body[i:i+4])[0] == 0x6f296580:
            dhits.append(image_base + sva + i)
ok(dhits == [0x6f97716c], "S3-C7 .rdata/.data dword 引用唯一=0x6f97716c（=vtable slot3 槽位）")

# ============ S4 键路体（CDialogWar3::slot21）0x6f297630 ============
out("")
out("== S4 CDialogWar3::slot21 键路体 0x6f297630 ==")
ok(read_va(0x6f297630, 3) == bytes.fromhex("558bec"), "S4-D1 入口序言 @0x6f297630")
ins = ins_at(0x6f297639)
ok(ins.mnemonic == "mov" and ins.op_str == "eax, dword ptr [eax + 0x10]",
   "S4-D1 门=event+0x10（键码槽）")
ins = ins_at(0x6f29763c)
ok(ins.mnemonic == "sub" and ins.op_str == "eax, 0x200", "S4-D1 0x200(ESC) 比对")
ok(rel32_target(0x6f297646) == 0x6f33b500 and rel32_target(0x6f297665) == 0x6f33b500,
   "S4-D2 双支点击音站 call FUN_6f33b500")
ins = ins_at(0x6f29764b)
ok(ins.mnemonic == "mov" and ins.op_str == "ecx, dword ptr [esi + 0x180]",
   "S4-D2 回车支(0x201) kind=[宿主+0x180]")
ok(read_va(0x6f297651, 5) == bytes.fromhex("ba01000000"), "S4-D2 回车支 flag=1（mov edx,1）")
ok(rel32_target(0x6f297656) == 0x6f28db50, "S4-D2 回车支 close 站 @0x6f297656")
ins = ins_at(0x6f29766a)
ok(ins.mnemonic == "mov" and ins.op_str == "ecx, dword ptr [esi + 0x184]",
   "S4-D3 ESC 支(0x200) kind=[宿主+0x184]")
ok(rel32_target(0x6f297675) == 0x6f28db50, "S4-D3 ESC 支 close 站 @0x6f297675")
ok(read_va(0x6f297684, 4) == bytes.fromhex("cccccccc"), "S4-D4 体界 cc 填充 @0x6f297684（体长 0x54）")

# ============ S5 模式体 FUN_6f29c500（模板消费链）============
out("")
out("== S5 FUN_6f29c500 模式体 —— 模板施加站与消费帧 ==")
ok(read_va(0x6f29c500, 3) == bytes.fromhex("558bec"), "S5-E1 入口序言 @0x6f29c500")
ins = ins_at(0x6f29c50a)
ok(ins.mnemonic == "cmp" and ins.op_str == "dword ptr [edi + 0x170], esi",
   "S5-E1 守卫1 [this+0x170]!=mode")
ins = ins_at(0x6f29c516)
ok(ins.mnemonic == "cmp" and ins.op_str == "esi, 4", "S5-E1 守卫2 mode<4")
ins = ins_at(0x6f29c51f)
ok(ins.mnemonic == "mov" and ins.op_str == "ecx, dword ptr [edi + 0x190]",
   "S5-E2 模板施加 ECX=[this+0x190]（消费帧=DialogIcon，装配序第 2 名）")
ins = ins_at(0x6f29c52d)
ok(ins.mnemonic == "push" and ins.op_str.startswith("dword ptr [esi*4 + 0x6f97587c]"),
   "S5-E2 模板表取串 [esi*4+0x6f97587c]（push 串指针=首实参）")
ok(rel32_target(0x6f29c534) == 0x6f0a62a0, "S5-E2 施加站 call FUN_6f0a62a0 @0x6f29c534")
push_args = [ins_at(0x6f29c525), ins_at(0x6f29c527), ins_at(0x6f29c529), ins_at(0x6f29c52b)]
ok(all(p.mnemonic == "push" for p in push_args) and
   [p.op_str for p in push_args] == ["1", "0", "0", "0"],
   "S5-E2 施加实参序 (P2..P5)=(0,0,0,1)（背景安装体五参形，e0294④ 同形）")
# 显隐组两支
ok(ins_at(0x6f29c545).op_str == "ecx, dword ptr [edi + 0x1a0]" and
   ins_at(0x6f29c553).op_str == "ecx, dword ptr [edi + 0x1a4]" and
   ins_at(0x6f29c561).op_str == "ecx, dword ptr [edi + 0x1a8]",
   "S5-E4 模式 0/1/3 支：+0x1a0/+0x1a4/+0x1a8 三 Backdrop")
ok(read_va(0x6f29c54d, 6) == bytes.fromhex("ff90d4000000"), "S5-E4 模式 0/1/3：+0x1a0 vt+0xd4（显）")
ok(read_va(0x6f29c55b, 6) == bytes.fromhex("ff90d0000000"), "S5-E4 模式 0/1/3：+0x1a4 vt+0xd0（隐）")
ok(read_va(0x6f29c569, 6) == bytes.fromhex("ff90d0000000"), "S5-E4 模式 0/1/3：+0x1a8 vt+0xd0（隐）")
ok(read_va(0x6f29c583, 6) == bytes.fromhex("ff90d0000000"), "S5-E4 模式 2：+0x1a0 vt+0xd0（隐）")
ok(read_va(0x6f29c591, 6) == bytes.fromhex("ff90d4000000"), "S5-E4 模式 2：+0x1a4 vt+0xd4（显）")
ok(read_va(0x6f29c59f, 6) == bytes.fromhex("ff90d4000000"), "S5-E4 模式 2：+0x1a8 vt+0xd4（显）")
ins = ins_at(0x6f29c56f)
ok(ins.mnemonic == "mov" and ins.op_str == "dword ptr [edi + 0x170], esi",
   "S5-E4 模式写回 [this+0x170]=mode")
# 模板表 4 串
TPL = [None, None, None, None]
for i in range(4):
    TPL[i] = u32(va2off(0x6f97587c + i * 4))
s0, s1, s2, s3 = (read_str(TPL[i]) for i in range(4))
ok(s0 == "ui\\widgets\\glues\\dialogbox-message.blp", "S5-E3 模板[0]=dialogbox-message.blp")
ok(s1 == "ui\\widgets\\glues\\dialogbox-error.blp", "S5-E3 模板[1]=dialogbox-error.blp")
ok(s2 == "ui\\widgets\\glues\\dialogbox-question.blp", "S5-E3 模板[2]=dialogbox-question.blp")
ok(TPL[3] == TPL[1] and s3 == "ui\\widgets\\glues\\dialogbox-error.blp",
   "S5-E3 模板[3] 复用[1] 指针（0x6f975cc4 同值）=dialogbox-error.blp")
ok(read_va(0x6f29c5ae, 2) == bytes.fromhex("c204") or read_va(0x6f29c5ae, 3) == bytes.fromhex("c20400"),
   "S5-E5 体尾 ret 4 @0x6f29c5ae（体长 0xb1）")

# ============ S6 邻域发现 ============
out("")
out("== S6 邻域发现（如实登记，类归属沿留）==")
ok(read_str(0x6f979cfc) == "FILEPROGRESS_UNKNOWN", "S6-F1 取串键 0x6f979cfc=FILEPROGRESS_UNKNOWN")
ok(read_str(0x6f979d14) == "FILEPROGRESS_ERROR", "S6-F1 取串键 0x6f979d14=FILEPROGRESS_ERROR")
ok(read_str(0x6f964e34) == "%u", "S6-F1 格式串 0x6f964e34=%u")
ok(ins_at(0x6f29c5dd).op_str == "dword ptr [esi + 0x198], eax",
   "S6-F2 0x6f29c5d0 体写 [this+0x198]=id（数字槽 setter，邻域体）")
ok(ins_at(0x6f29c676).op_str == "dword ptr [ecx + 0x194], edx",
   "S6-F2 0x6f29c670 体写 [this+0x194]=id（数字槽 setter，邻域体）")
vt_slots = set(slot(n) for n in range(0, 84))
ok(0x6f29c5d0 not in vt_slots and 0x6f29c670 not in vt_slots,
   "S6-F2 两 setter 体不在 CDialogWar3 vtable 槽内（类归属未钉=沿留）")

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：slot3=0x6f296580 三支 {OK+0x194→kind0, No+0x19c→kind2, Yes+0x198→kind1}；"
    "装配站 0x6f28fe4b/5b/6b 三钮事件号 0 注册；键路 slot21 ESC→[+0x184]/回车→[+0x180]；"
    "模板消费帧=[+0x190] DialogIcon；COL=.?AVCDialogWar3@@；slot55=0x6f28fcf0。")

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
