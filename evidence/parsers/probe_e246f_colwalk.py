#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246f_colwalk.py v1 — E-0246 增补批 f：R466 沿留①②③ COL 走查族（零桥 capstone PE 直读，2026-12-18）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 面:
#   S1-S2 六类主/次 vtable 定位（COL→类名走查 + COL 指针反查 vtf-4→表基）
#   S3 CD3 vs COC 59 槽对表（13 DIFF 槽集 + 关键槽钉值）
#   S4-S6 COC slot3=0x6f296830 族共享形 / 零码体 0x6f299130 倒计时递减 / slot21=0x6f2978b0 回车单键路
#   S7-S9 三体非虚槽（dword 全零）+ caller 普查 + 0x6f2db05e extent 核验（沿留③）
#   S10 CTS/CPS slot3/55（沿留①类归属对合 e0277）+ S11 ctor imm32 写站 + S12 COL TD 字段 VA 形配方
# 输出: evidence/summaries/e246f-colwalk.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib, struct, sys, os
sys.stdout.reconfigure(encoding='utf-8')
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246f-colwalk.txt")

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
out("probe_e246f_colwalk v1 — E-0246 增补批 f（R466 沿留①②③ COL 走查族）")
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
def read_str(va, n=96):
    off = va2off(va)
    s = rd(off, n)
    z = s.find(b"\x00")
    return s[:z if z >= 0 else n].decode("latin1")
def col_read(col_va):
    o = va2off(col_va)
    sig, off_, cd, td, cdp = struct.unpack("<IIIII", rd(o, 20))
    return sig, off_, td
def col_walk(col_va):
    sig, off_, td = col_read(col_va)
    assert sig == 0, "COL sig=%d @0x%x" % (sig, col_va)
    return off_, td, read_str(td + 8, 80)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

# ============ S1 三枚邻 COL 走查 ============
out("")
out("== S1 邻位 COL 走查（TD/类名实读）==")
off_, td, name = col_walk(0x6fa7f24c)
ok(td == 0x6fb895a8 and off_ == 0xb4 and name == ".?AVCDialogWar3@@",
   "S1 COL 0x6fa7f24c off=0xb4 → %r（CDialogWar3 次接口表 0x6f977250）" % name)
off_, td, name = col_walk(0x6fa7f2dc)
ok(td == 0x6fb895e0 and off_ == 0 and name == ".?AVCSlashChatBox@@",
   "S1 COL 0x6fa7f2dc off=0 → %r（R466 表带 0x6f977278=CSlashChatBox 主表，非 COptionsConfirmDialog）" % name)
off_, td, name = col_walk(0x6fa7f0bc)
ok(name == ".?AVCBattleNetClanMateListBox@@",
   "S1 COL 0x6fa7f0bc → %r（e0118 既档复验：表 0x6f97712c=其 +0xb4 次表）" % name)

# ============ S2 六类主/次表定位（COL 指针反查）============
out("")
out("== S2 COL 指针反查 vtable 表基（vtf-4 存 COL）==")
rnm, rsva, rvsz, rro, rrsz = next(s for s in secs if s[0] == ".rdata")
rbody = rd(rro, rrsz)
def col_refs(col_va):
    pat = struct.pack("<I", col_va)
    hits = []
    j = rbody.find(pat)
    while j >= 0:
        hits.append(image_base + rsva + j)
        j = rbody.find(pat, j + 1)
    return hits
TABLES = {}
for col, base_exp, label in (
    (0x6fa7f1ec, 0x6f977160, "CDialogWar3 主"),
    (0x6fa7f24c, 0x6f977250, "CDialogWar3 次(off0xb4)"),
    (0x6fa7f960, 0x6f979194, "COptionsConfirmDialog 主"),
    (0x6fa7f9c0, 0x6f979284, "COptionsConfirmDialog 次(off0xb4)"),
    (0x6fa7fbfc, 0x6f979e74, "CTeamSetup 主"),
    (0x6fa7fc58, 0x6f979f5c, "CTeamSetup 次(off0xb4)"),
    (0x6fa7fb8c, 0x6f979b94, "CPlayerSlot 主"),
    (0x6fa7fbe8, 0x6f979c7c, "CPlayerSlot 次(off0xb4)"),
    (0x6fa7f2dc, 0x6f977278, "CSlashChatBox 主"),
):
    refs = col_refs(col)
    vts = [h + 4 for h in refs]
    ok(refs == [base_exp - 4] and vts == [base_exp],
       "S2 %s：COL 0x%x 唯一 vtf-4 引用 0x%x → 表基 0x%x" % (label, col, base_exp - 4, base_exp))
    TABLES[label] = base_exp

# ============ S3 CD3 vs COC 59 槽对表 ============
out("")
out("== S3 CDialogWar3 主表 vs COptionsConfirmDialog 主表（各 59 槽）==")
CD3 = TABLES["CDialogWar3 主"]
COC = TABLES["COptionsConfirmDialog 主"]
cd = [u32(va2off(CD3 + i * 4)) for i in range(59)]
co = [u32(va2off(COC + i * 4)) for i in range(59)]
same = sum(1 for a, b in zip(cd, co) if a == b)
diff_slots = [i for i in range(59) if cd[i] != co[i]]
ok(same == 46 and diff_slots == [1, 3, 11, 20, 21, 25, 26, 27, 49, 50, 55, 57, 58],
   "S3 同值 46/59；DIFF 槽集=%s（同族独立表，非派生共用）" % diff_slots)
ok(cd[3] == 0x6f296580 and co[3] == 0x6f296830, "S3 slot3：CD3=0x6f296580 COC=0x6f296830（各自分发体覆写）")
ok(cd[21] == 0x6f297630 and co[21] == 0x6f2978b0, "S3 slot21：CD3=0x6f297630 COC=0x6f2978b0（各自键路体）")
ok(cd[55] == 0x6f28fcf0 and co[55] == 0x6f290210,
   "S3 slot55：CD3=0x6f28fcf0 COC=0x6f290210（COC 装配体=E-0178 装配族兄弟体归属定谳）")
ok(cd[59 - 1] == 0x6f0ac010, "S3 CD3 主表恰 59 槽（slot58=0x6f0ac010 尾，紧邻次表 COL 带）")

# ============ S4 COC slot3=0x6f296830 族共享形 ============
out("")
out("== S4 COC slot3=0x6f296830（族共享形：零码本类/非零码落基类）==")
def rel32_target(va):
    b = rd(va2off(va), 5)
    assert b[0] in (0xE8, 0xE9), "not E8/E9 @0x%x" % va
    return va + 5 + struct.unpack("<i", b[1:5])[0]
ok(rd(va2off(0x6f296830), 3) == bytes.fromhex("558bec"), "S4 入口序言 55 8b ec @0x6f296830")
ok(rd(va2off(0x6f296836), 4) == bytes.fromhex("83780800"), "S4 门 cmp dword ptr [eax+8],0")
ok(rd(va2off(0x6f29683f), 1) == bytes.fromhex("5d") and rel32_target(0x6f296840) == 0x6f0ac020,
   "S4 非零码支 jmp 0x6f0ac020（CDialog 基类槽3 族共享分发器，E-0178 H4 同形）")
ok(rel32_target(0x6f296845) == 0x6f299130, "S4 零码支 call 0x6f299130")
ok(rd(va2off(0x6f29684b), 3) == bytes.fromhex("c20400"), "S4 体尾 ret 4 @0x6f29684b")
ok(rd(va2off(0x6f29684e), 2) == bytes.fromhex("cccc"), "S4 体界 cc @0x6f29684e（体长 0x1E）")

# ============ S5 零码体 0x6f299130 倒计时递减 ============
out("")
out("== S5 COC 零码体 0x6f299130（倒计时递减：+0x194=倒计时值域）==")
ok(rd(va2off(0x6f299130), 1) == bytes.fromhex("56"), "S5 入口 push esi")
ok(rd(va2off(0x6f299133), 6) == bytes.fromhex("ff8e94010000"), "S5 dec dword ptr [esi+0x194]（站 0x6f299133）")
ok(rd(va2off(0x6f299139), 6) == bytes.fromhex("ffb694010000"), "S5 push dword ptr [esi+0x194]")
ok(rd(va2off(0x6f29913f), 6) == bytes.fromhex("8b8e74010000"), "S5 mov ecx,[esi+0x174]（倒计时显示帧域）")
ok(rel32_target(0x6f299145) == 0x6f0aa0e0, "S5 call FUN_6f0aa0e0（CTextFrame 族 SetText，E-0166 同族）")
ok(rd(va2off(0x6f29914a), 6) == bytes.fromhex("83be94010000"), "S5 cmp dword ptr [esi+0x194],0（ja 门）")
ok(rd(va2off(0x6f299159), 10) == bytes.fromhex("c7869401000000000000"), "S5 零支 mov dword ptr [esi+0x194],0")
ok(rel32_target(0x6f299163) == 0x6f7c0420 and rel32_target(0x6f29916a) == 0x6f0abf70,
   "S5 零支 call FUN_6f7c0420（timer 清）+ call FUN_6f0abf70（归零回调）")
ok(rd(va2off(0x6f299174), 2) == bytes.fromhex("5ec3"), "S5 体尾 pop esi/裸 ret @0x6f299174（slot3 caller 自清栈）")
ok(rd(va2off(0x6f299176), 2) == bytes.fromhex("cccc"), "S5 体界 cc @0x6f299176（体长 0x46）")

# ============ S6 COC slot21=0x6f2978b0 回车+ESC 双门键路 ============
out("")
out("== S6 COC slot21=0x6f2978b0（回车 0x201→0x6f0abf60／ESC 0x200→0x6f0abf70 双门固定回调）==")
ok(rd(va2off(0x6f2978b0), 3) == bytes.fromhex("558bec"), "S6 入口序言 @0x6f2978b0")
ok(rd(va2off(0x6f2978b9), 8) == bytes.fromhex("8b40103d01020000"),
   "S6 门1 mov eax,[eax+0x10] + cmp eax,0x201（回车）")
ok(rd(va2off(0x6f2978c1), 2) == bytes.fromhex("7516"), "S6 门1 jne 0x6f2978d9（落 ESC 门）")
ok(rel32_target(0x6f2978c3) == 0x6f33b500, "S6 回车支 call FUN_6f33b500（点击音）")
ok(rel32_target(0x6f2978ca) == 0x6f0abf60, "S6 回车支 call FUN_6f0abf60（回车回调）")
ok(rd(va2off(0x6f2978d6), 3) == bytes.fromhex("c20400"), "S6 回车支早退 ret 4 @0x6f2978d6")
ok(rd(va2off(0x6f2978d9), 5) == bytes.fromhex("3d00020000"), "S6 门2 cmp eax,0x200（ESC）@0x6f2978d9")
ok(rd(va2off(0x6f2978de), 2) == bytes.fromhex("750c"), "S6 门2 jne 0x6f2978ec（公共尾）")
ok(rel32_target(0x6f2978e0) == 0x6f33b500, "S6 ESC 支 call FUN_6f33b500（点击音）")
ok(rel32_target(0x6f2978e7) == 0x6f0abf70, "S6 ESC 支 call FUN_6f0abf70（ESC 回调）")
ok(rd(va2off(0x6f2978f3), 3) == bytes.fromhex("c20400"), "S6 真尾 ret 4 @0x6f2978f3")
ok(rd(va2off(0x6f2978f6), 10) == bytes.fromhex("cc") * 10, "S6 体界 cc 垫 10B @0x6f2978f6（体长 0x44·首 ret 假界第三形态复钉）")

# ============ S7 三体非虚槽（dword 全零）============
out("")
out("== S7 三体非虚槽：.rdata/.data dword 引用全零 ==")
TARGETS = [0x6f29c5d0, 0x6f29c670, 0x6f292320]
dnm, dsva, dvsz, dro, drsz = next(s for s in secs if s[0] == ".data")
refs = {t: [] for t in TARGETS}
for nm, sva, vsz, ro, rsz in ((rnm, rsva, rvsz, rro, rrsz), (dnm, dsva, dvsz, dro, drsz)):
    body = rd(ro, rsz)
    for i in range(0, len(body) - 4, 4):
        v = struct.unpack("<I", body[i:i+4])[0]
        if v in refs:
            refs[v].append(image_base + sva + i)
for t in TARGETS:
    ok(refs[t] == [], "S7 0x%x dword 引用全零（非 vtable 槽——普通函数）" % t)

# ============ S8 caller 普查 ============
out("")
out("== S8 E8/E9 caller 普查（全 .text）==")
tnm, tva2, tvsz2, tro2, trsz2 = next(s for s in secs if s[0] == ".text")
tbody = rd(tro2, trsz2)
calls = {t: [] for t in (0x6f29c5d0, 0x6f29c670, 0x6f292320, 0x6f296580)}
for i in range(len(tbody) - 5):
    if tbody[i] in (0xE8, 0xE9):
        rel = struct.unpack("<i", tbody[i+1:i+5])[0]
        site_va = image_base + tva2 + i
        tgt = site_va + 5 + rel
        if tgt in calls:
            calls[tgt].append(site_va)
ok(calls[0x6f292320] == [0x6f2db05e], "S8 0x6f292320 E8/E9 恰 1 caller=0x6f2db05e（BNet Chatroom case7 体）")
ok(calls[0x6f29c5d0] == [0x6f29618a, 0x6f29a6c3], "S8 0x6f29c5d0 callers={0x6f29618a, 0x6f29a6c3}（TeamSetup 域）")
ok(calls[0x6f29c670] == [0x6f296d90, 0x6f2987f5, 0x6f29a710], "S8 0x6f29c670 callers={0x6f296d90, 0x6f2987f5, 0x6f29a710}")
ok(calls[0x6f296580] == [], "S8 0x6f296580 复验零直调（R466 交叉基线）")

# ============ S9 0x6f2db05e extent 核验 ============
out("")
out("== S9 0x6f2db05e 宿主 extent 核验（FUN_6f2dafd0 线性域）==")
seg = list(md.disasm(rd(va2off(0x6f2dafd0), 0xd80), 0x6f2dafd0))
addrs = set(x.address for x in seg)
ok(0x6f2db05e in addrs and len(seg) == 967, "S9 线性解码 967 条覆盖，站 0x6f2db05e ∈ FUN_6f2dafd0 线性域")
site = None
for x in seg:
    if x.address == 0x6f2db05e:
        site = x
ok(site is not None and site.mnemonic == "call" and site.op_str == "0x6f292320", "S9 站指令=call 0x6f292320")
prev = [x for x in seg if x.address == 0x6f2db055][0]
ok(prev.op_str == "0x6f292350", "S9 前站 call FUN_6f292350（姊妹聊天列表族，e0277 对合）")
nxt = [x for x in seg if x.address == 0x6f2db065][0]
ok(nxt.op_str == "0x6f2db27a", "S9 后站 jne 0x6f2db27a（非零模态分支）")

# ============ S10 CTS/CPS slot3/55 ============
out("")
out("== S10 CTeamSetup/CPlayerSlot 主表关键槽（沿留①类归属对合）==")
CTS = TABLES["CTeamSetup 主"]
CPS = TABLES["CPlayerSlot 主"]
ok(u32(va2off(CTS + 3 * 4)) == 0x6f296bb0, "S10 CTeamSetup slot3=0x6f296bb0")
ok(u32(va2off(CPS + 3 * 4)) == 0x6f296ae0, "S10 CPlayerSlot slot3=0x6f296ae0（=e0277 既档『PlayerSlot 槽3』体——表属交叉闭合）")
ok(u32(va2off(CTS + 55 * 4)) == 0x6f2910c0, "S10 CTeamSetup slot55=0x6f2910c0（TeamSetup 装配体）")
ok(u32(va2off(CPS + 55 * 4)) == 0x6f290c90, "S10 CPlayerSlot slot55=0x6f290c90（PlayerSlot 装配体）")
ok(u32(va2off(CPS + 21 * 4)) == 0x6f09b9b0 and u32(va2off(CTS + 21 * 4)) == 0x6f09b9b0,
   "S10 CTS/CPS slot21 同值 0x6f09b9b0（族共享键路体）")

# ============ S11 ctor imm32 写站 ============
out("")
out("== S11 .text imm32 ctor 写站 ==")
for tgt, exp, label in ((0x6f977160, [0x6f2886b7], "CDialogWar3 主表"),
                        (0x6f977278, [0x6f288fec, 0x6f289e5b], "CSlashChatBox 主表")):
    pat = struct.pack("<I", tgt)
    hits = []
    i = tbody.find(pat)
    while i >= 0:
        site_va = image_base + tva2 + i
        ctx = rd(va2off(site_va) - 2, 12)
        hit = False
        for ins in md.disasm(ctx, site_va - 2):
            if ins.mnemonic == "mov" and "0x%x" % tgt in ins.op_str:
                hit = True
                break
        if hit:
            hits.append(site_va)
        i = tbody.find(pat, i + 1)
    ok(hits == exp, "S11 %s imm32 mov 站=%s" % (label, [hex(x) for x in hits]))

# ============ S12 COL TD 字段 VA 形配方 ============
out("")
out("== S12 COL TD/CD 字段=直接 VA 形（relocated；配方注记）==")
sig, off_, td = col_read(0x6fa7f1ec)
ok(td == 0x6fb895a8 and td > image_base, "S12 COL-TD=0x%x 含 preferred base（VA 形非 RVA）——走查按 VA 直读 TD+8" % td)

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：COC 主表 0x6f979194/次 0x6f979284（COL 0x6fa7f960/0x6fa7f9c0）＝独立类独立表（46/59 同族）；"
    "slot3=0x6f296830 族共享形→零码体 0x6f299130=倒计时递减（+0x194 值域/归零 0x6f0abf70）；"
    "slot21=0x6f2978b0 仅回车单门→0x6f0abf60；slot55=0x6f290210＝E-0178 装配族兄弟体归属；"
    "CTeamSetup 主 0x6f979e74/CPlayerSlot 主 0x6f979b94（slot3=0x6f296bb0/0x6f296ae0·slot55=0x6f2910c0/0x6f290c90）；"
    "FUN_6f292320 非虚槽·唯一 caller 0x6f2db05e∈FUN_6f2dafd0；0x6f977278=CSlashChatBox 主表。")

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
