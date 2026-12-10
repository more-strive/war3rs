#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0294_station_builder.py — E-0294 增补（FONT-EV2）·建站方定谳探针 v1（2026-12-10 FONT-EV2 字体线纯取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
面（E-0294 未决③「建站方候选二逐体闭合」收口）：
  ① 候选 B 伪边界定谳：0x6f2b7160 为 `mov ecx,esi`(8b ce @0x6f2b715f) 的位移字节（非指令边界）；
    尾函数 ret 8 + CC 填充 [0x6f2b717c,0x6f2b7180)；真宿主 FUN_6f2b7180（652B，序言 56 8b f1，零 E8 caller
    零 dword 引用＝虚表/指针可达）＝游戏创建屏控件按名绑定初始化体（与 CScoreScreen 站带无关→候选 B 撤销）。
  ② FUN_6f2b7180 名串绑定全表：FUN_6f09ef40 按名查 ×15（8 Label→[esi+0x168..0x180]、7 CheckBox/Menu→
    [esi+0x184..0x19c]）+ FUN_6f0be300(0x80) 域B 置位 ×11（5 CheckBox + 2 Menu 各自身/+0x1e8/+0x1e4）+
    尾 FUN_6f2e5de0；成功返 1 / 任一名 miss 返 0（ret 8）。
  ③ FUN_6f2e67f0 逐体定谳＝站文本帧惰性建帧体（真体界 [0x6f2e67f0,0x6f2e6fd0) len=2016——ret 0x1c @0x6f2e6fcd，
    次函数 FUN_6f2e6fd0 无 CC 填充紧随〔CC 锚 overrun 勘正；e0215 len=2016 对合〕）：签名 (ecx=this,
    栈=站idx,+0x18 值,+0x14 值,+0x20 值,+0x1c 值,+0x28 值,+0x24 值)（FUN_6f2c2790 七参传站字段）；
    站取器调用；每站三帧槽惰性建（宿主表 this+0x23c/this+0x248 按 id*0xc+8 三数组 + this+0x20c[id]）；
    0x1dc×3 分配（行 0x5f6/0x638/0x678——FONT-EV「×2」勘正）+ FUN_6f0a4700 ctor；CTextFrame×3（FUN_6f0a9560，
    menu-ev9 对合）；MasterFont/config 'ScoreScreenNormal' SetFont×3（menu-ev10 站对合）；色/影三站；
    尾无条件写站记录 +0x14/+0x18/+0x1c/+0x20/+0x24/+0x28（传入值往返）——非列值数组写方。
  ④ FUN_6f2c2790＝建站方主体（1115B，caller 0x6f2bf5da∈FUN_6f2bed30 2439B）：DAT_6fbe4238 全局上下文；
    Loop1 预编号（FUN_6f1c3330 全局槽获取，资格门 [+0x31c]!=0 ∧ ([+0x270]!=0 ∨ [+0x268]==3)，≤12）；
    FUN_6f2e7b70(this,count)（⑤）；Loop2 逐合格玩家填站记录全字段：+0=站序号、+4=[slot+0x260]、
    +8=byte[slot+0x30]、+0xc=[slot+0x264]、+0x10=[slot+0x278]、+0x30=名串（FUN_6f24a890→FUN_6f051310）、
    +0x2c=sete(FUN_6f039860(slot+0x40)==0) 色门、+0x44 int[4]={FUN_6f24d680,FUN_6f248bb0,FUN_6f24c0d0,前三和}、
    +0x50 int[5]={FUN_6f24d6a0/24d690/24d570/24d560/248e80}、+0x14..+0x28 六字段（FUN_6f247c00 出参对象
    [edx+4] 计数门控读 [edx+8] 表）、+0x5c 五写（FUN_6f248ba0/249340/24a520 + 0xcccccccd×shr3=/12 魔数
    〔÷FUN_6f248bb0 结果〕+ 加权积 (+0x18+0x20+0x28)×同结果）、+0x68 int[6]={FUN_6f248760, FUN_6f24a440,
    FUN_6f2487a0+FUN_6f24a4a0, trunc(FUN_6f24d590 float→FUN_6f7712e0), FUN_6f248740, FUN_6f2487b0+FUN_6f24a4b0}
    ——列值数组经已备指针逐元素写（指针分配方沿留，见⑦）；四子建器 FUN_6f2e4de0(+0x2c)/FUN_6f2e8ee0(+4)/
    FUN_6f2e9d40(+0x10)/FUN_6f2e5240(+0xc) + FUN_6f2e67f0 七参 + FUN_6f2e7b20(名)；尾 tab 派发
    FUN_6f2ecd30(3,0)+FUN_6f2e7ed0(0)+音效 FUN_6f33b540+"Tournament"/"Multiplayer"/"Custom"→FUN_6f2b2230。
  ⑤ FUN_6f2e7b70＝SS 行/列文本帧装配体（777B）：**[this+0x184]=count 站 0x6f2e7b85**（候选 B 计数带真写方；
    e0126⑨ 交叉）；行容器 FUN_6f0a40f0（'ScoreScreenBarTop' 名 + CenterBar/BottomBar mdl）；列帧
    FUN_6f0a9560 + 'ScoreScreenNormal' SetFont + [0x6fb6942c] 色族新成员影色（e0294 六枚族交叉）。
  ⑥ 站取器 FUN_6f2c1740 caller 全谱（29 站→22 宿主机械清单）。
  ⑦ 负结论带界（站带基分配方沿留）：+0x1a4 disp32 写站全 .text 扫描（89/C7+SIB）→ SS 带
    [0x6f2b0000,0x6f31000) 零命中、CScoreScreen.cpp 方法域（断言串 0x6f985d20 引用恰 4 函数）零命中；
    +0x44/+0x50/+0x5c/+0x68 disp8 写站（89/C7）→ SS 带零命中（列值经已备指针写）；
    伪候选排除：FUN_6f2aebe0/FUN_6f2e6520/FUN_6f2a7660（换屏族 +0x1a4 他类字段）、FUN_6f2bbaf0（BN 邀请屏）。
  ⑧ FUN_6f0e2ac0 谓词体字节级复核（73B 整函数钉）：FUN_6f7c1980 门→cmovne 键 0xa8/0xaa→FUN_6f7c2350
    键已在场即返 0→FUN_6f7c3a10([esi+0x54],0)→neg/sbb/inc 布尔——MENU-EV3 读法逐位确认，
    e0217 增补「未决沿留① FUN_6f0e2ac0 体」销案（E-0150 勘误门读＋MENU-EV3 钉＋本复核三源归一）。
双跑 --write 同 sha256 / --check 逐字节一致。用法：python -I probe_e0294_station_builder.py [--write|--check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0294-station-builder.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()
check(hashlib.sha256(data).hexdigest() == GAME_SHA, "Game.dll sha256 == %s" % GAME_SHA)

e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IMAGEBASE = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, IMAGEBASE + va, vsize, raw, rsize))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VSIZE, T_RAW, T_RSIZE = TEXT
T_N = min(T_VSIZE, T_RSIZE)
SEGB = data[T_RAW:T_RAW + T_N]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


def func_end(entry_va, max_bytes=0x20000):
    pos = off(entry_va)
    if pos is None:
        return None
    limit = min(pos + max_bytes, T_RAW + T_N)
    while pos < limit:
        if data[pos] == 0xCC:
            return T_VA + (pos - T_RAW)
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            return T_VA + (pos - T_RAW)
        pos += ins.size
    return T_VA + (pos - T_RAW)


def disasm_range(entry, end):
    return list(MD.disasm(bytes_at(entry, end - entry), entry))


def stn(site, expect_bytes, note):
    b = bytes_at(site, len(expect_bytes) // 2)
    check(b == bytes.fromhex(expect_bytes), "%s @0x%08x = %s" % (note, site, expect_bytes))


def op(site, mnem, frag, note):
    ins = next(iter(MD.disasm(data[off(site):off(site) + 16], site)), None)
    ok = ins is not None and ins.mnemonic == mnem and frag in ins.op_str
    check(ok, "%s @0x%08x: %s %s" % (note, site, mnem, frag))


def e8_sites(target):
    out = []
    i = SEGB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= T_N:
            site = T_VA + i
            if site + 5 + struct.unpack_from("<i", SEGB, i + 1)[0] == target:
                out.append(site)
        i = SEGB.find(b"\xe8", i + 1)
    return out


def dword_refs(va):
    pat = struct.pack("<I", va)
    out = []
    i = SEGB.find(pat)
    while i >= 0:
        out.append(T_VA + i)
        i = SEGB.find(pat, i + 1)
    return out


def read_dword(va):
    return struct.unpack("<I", bytes_at(va, 4))[0]


def cstr(va, maxlen=120):
    o = off(va)
    if o is None:
        return None
    end = data.find(b"\0", o, o + maxlen)
    return data[o:end].decode("ascii", "replace")


def host_of(site, maxback=0x8000):
    """序言对齐回溯：最近 55 8B EC 候选 entry，线性解码须覆盖 site（probe_e0250e/menu-ev11 规则；
    注：纯 CC 锚回溯会被指令内部 0xCC 字节〔如 c7 45 cc 的 disp8〕与打包无 CC 函数界误导）"""
    o = off(site)
    i = o - 3
    lo = max(o - maxback, T_RAW)
    while i > lo:
        if data[i] == 0x55 and data[i + 1:i + 3] == b"\x8b\xec":
            entry = T_VA + (i - T_RAW)
            end = func_end(entry)
            if entry < site < end:
                try:
                    ins_list = disasm_range(entry, min(end, site + 16))
                    if any(ins.address <= site < ins.address + ins.size for ins in ins_list):
                        return entry, end
                except Exception:
                    pass
        i -= 1
    return None, None


def dump_to(entry, end):
    for ins in disasm_range(entry, end):
        say("  %08x  %-22s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))


say("=" * 96)
say("E-0294 增补（FONT-EV2 2026-12-10）建站方定谳（FUN_6f2c2790 站记录填充＋FUN_6f2e67f0 站文本帧建帧＋候选 B 撤销）探针摘要")
say("对象: Game.dll sha256 %s" % GAME_SHA)
say("=" * 96)

say("")
say("## 面① 候选 B 伪边界定谳（0x6f2b7160 非函数入口）")
stn(0x6F2B715F, "85c0", "0x6f2b715f = test eax,eax（0x6f2b7160 = 0xc0 为其第 2 字节＝指令内部）")
stn(0x6F2B7161, "7413", "0x6f2b7161 = je +0x13")
stn(0x6F2B7167, "ff90d0000000", "0x6f2b7167 = call [eax+0xd0]（尾函数 vt+0xd0 隐站）")
stn(0x6F2B7173, "c20800", "0x6f2b7173 = ret 8（尾函数第二出口）")
stn(0x6F2B717C, "cccccccc", "0x6f2b717c..0x6f2b7180 = CC 填充（候选 B 地址 0x6f2b7160 在填充带之前＝体中点）")
stn(0x6F2B7180, "568bf1", "FUN_6f2b7180 序言 = push esi; mov esi,ecx（非 55 8b ec 形——FONT-EV CC 普查漏检根因）")
b18_end = func_end(0x6F2B7180)
check(b18_end == 0x6F2B740C, "FUN_6f2b7180 体界 [0x6f2b7180,0x6f2b740c) len=652（实测 end=0x%08x）" % b18_end)
check(e8_sites(0x6F2B7180) == [], "FUN_6f2b7180 E8 caller = 0（虚表/函数指针可达）")
check(dword_refs(0x6F2B7180) == [], "FUN_6f2b7180 .text dword 引用 = 0")

say("")
say("## 面② FUN_6f2b7180 ＝游戏创建屏控件按名绑定初始化体（与 CScoreScreen 站带无关）")
say("体长 %d B；FUN_6f09ef40（按名查）×15 站名串全列：" % (b18_end - 0x6F2B7180))
NAME_ROWS = [
    (0x6F2B7185, 0x6F97CF0C, "LockTeamsLabel", 0x6F2B7199, 0x168),
    (0x6F2B719F, 0x6F97CF1C, "TeamsTogetherLabel", 0x6F2B71AB, 0x16C),
    (0x6F2B71B1, 0x6F97CF30, "AdvSharedControlLabel", 0x6F2B71BD, 0x170),
    (0x6F2B71C3, 0x6F97CF48, "RandomRacesLabel", 0x6F2B71CF, 0x174),
    (0x6F2B71D5, 0x6F97CF5C, "RandomHeroLabel", 0x6F2B71E1, 0x178),
    (0x6F2B71E7, 0x6F97CF6C, "ObserversLabel", 0x6F2B71F3, 0x17C),
    (0x6F2B71F9, 0x6F97CF7C, "MapVisibilityLabel", 0x6F2B720A, 0x180),
    (0x6F2B7261, 0x6F97CF90, "LockTeamsCheckBox", 0x6F2B726D, 0x184),
    (0x6F2B7273, 0x6F97CFA4, "TeamsTogetherCheckBox", 0x6F2B727F, 0x188),
    (0x6F2B7285, 0x6F97CFBC, "AdvSharedControlCheckBox", 0x6F2B7291, 0x18C),
    (0x6F2B7297, 0x6F97CFD8, "RandomRacesCheckBox", 0x6F2B72A3, 0x190),
    (0x6F2B72A9, 0x6F97CFEC, "RandomHeroCheckBox", 0x6F2B72B5, 0x194),
    (0x6F2B72BB, 0x6F97D000, "ObserversMenu", 0x6F2B72C7, 0x198),
    (0x6F2B72CD, 0x6F97D010, "MapVisibilityMenu", 0x6F2B72DD, 0x19C),
]
for mov_site, str_va, name, store_site, off_v in NAME_ROWS:
    stn(mov_site, ("b9" + struct.pack("<I", str_va).hex()), "mov ecx,0x%08x（查名 '%s'）" % (str_va, name))
    check(cstr(str_va) == name, "名串 0x%08x = '%s'" % (str_va, name))
say("")
for mov_site, str_va, name, store_site, off_v in NAME_ROWS:
    op(store_site, "mov", "[esi + 0x%x]" % off_v, "'%s' 帧指针 → [esi+0x%x]" % (name, off_v))
op(0x6F2B7192, "call", "0x6f09ef40", "FUN_6f09ef40 按名查（首站）")
op(0x6F2B7339, "call", "0x6f0be300", "FUN_6f0be300(0x80) 域B 置位（11 站首站——5 CheckBox＋2 Menu 各自身/+0x1e8/+0x1e4）")
stn(0x6F2B7334, "6880000000", "push 0x80（域B 位）")
op(0x6F2B739F, "call", "0x6f0be300", "ObserversMenu+0x1e8 子帧域B 置位站")
op(0x6F2B73C5, "call", "0x6f0be300", "MapVisibilityMenu 自身域B 置位站")
op(0x6F2B73F8, "call", "0x6f2e5de0", "尾调 FUN_6f2e5de0（绑定后装配）")
stn(0x6F2B7403, "c20800", "成功路 ret 8（eax=1 @0x6f2b73fd）")
stn(0x6F2B7409, "c20800", "失败路 ret 8（xor eax,eax @0x6f2b7406——任一名 miss 即 0）")

say("")
say("## 面③ FUN_6f2e67f0 ＝站文本帧惰性建帧体（候选 A 定谳；len=2016 修正）")
say("真体界 [0x6f2e67f0,0x6f2e6fd0) len=2016（ret 0x1c @0x6f2e6fcd；次函数 FUN_6f2e6fd0 无 CC 填充紧随——")
say("CC 锚 overrun 教训：e0215-anchors len=2016 对合；e0294-station-band 记 0x1dc 分配×2 勘正为×3，行号 0x5f6/0x638/0x678）")
stn(0x6F2E6FCD, "c21c00", "FUN_6f2e67f0 尾 ret 0x1c（七栈参）")
stn(0x6F2E6FD0, "558bec", "0x6f2e6fd0 = 次函数 FUN_6f2e6fd0 序言（与 6f2e67f0 之间零 CC 填充——打包函数）")
op(0x6F2E681D, "call", "0x6f2c1740", "站取器（站记录指针）")
op(0x6F2E6851, "mov", "[edi + 0x20c]", "宿主表 this+0x20c[id] 读")
op(0x6F2E6864, "mov", "[eax + ecx*4]", "[this+0x20c][id] 元素读 → [ebp-0x10]（尾段回用）")
say("三帧槽惰性建（0x1dc 容器分配×3）:")
stn(0x6F2E6886, "68f6050000", "push 0x5f6（CScoreScreen.cpp 行号——槽 0 容器）")
stn(0x6F2E6890, "68dc010000", "push 0x1dc（容器尺寸 #1）")
op(0x6F2E6895, "call", "0x6f120628", "分配核 #1")
op(0x6F2E68B2, "call", "0x6f0a4700", "容器 ctor #1 (alloc,this,esi,esi)")
stn(0x6F2E6B04, "6838060000", "push 0x638（行号——槽 1 容器）")
stn(0x6F2E6B0E, "68dc010000", "push 0x1dc（容器尺寸 #2）")
op(0x6F2E6B13, "call", "0x6f120628", "分配核 #2")
op(0x6F2E6B2E, "call", "0x6f0a4700", "容器 ctor #2")
stn(0x6F2E6D69, "6878060000", "push 0x678（行号——槽 2 容器）")
stn(0x6F2E6D73, "68dc010000", "push 0x1dc（容器尺寸 #3）")
op(0x6F2E6D78, "call", "0x6f120628", "分配核 #3")
op(0x6F2E6D93, "call", "0x6f0a4700", "容器 ctor #3")
say("CTextFrame 创建×3 + SetFont×3（menu-ev9 三站对合）:")
op(0x6F2E6995, "call", "0x6f0a9560", "CTextFrame 创建 #1（槽 0 文字帧）")
op(0x6F2E6BF9, "call", "0x6f0a9560", "CTextFrame 创建 #2（槽 1 文字帧）")
op(0x6F2E6E45, "call", "0x6f0a9560", "CTextFrame 创建 #3（槽 2 文字帧）")
stn(0x6F2E69FF, "b96c75976f", "MasterFont 字面 0x6f97756c #1")
stn(0x6F2E6C63, "b96c75976f", "MasterFont 字面 #2")
stn(0x6F2E6EAF, "b96c75976f", "MasterFont 字面 #3")
op(0x6F2E6A09, "call", "0x6f324ad0", "字体名解析 #1")
op(0x6F2E6A12, "call", "0x6f09ce60", "SetFont #1（config 'ScoreScreenNormal' 高，menu-ev10 站对合）")
op(0x6F2E6C76, "call", "0x6f09ce60", "SetFont #2")
op(0x6F2E6EC2, "call", "0x6f09ce60", "SetFont #3")
op(0x6F2E6A24, "call", "0x6f02a2f0", "config 浮点读 'ScoreScreenNormal'（0x6f985de4，menu-ev10 站 0x6f2e6a24 对合）")
op(0x6F2E6A2F, "call", "0x6f0bd7c0", "SetScale #1")
say("色/影三站（0x3b03126f 影色高/0xbb03126f 影色低/0xff000000 打包色——FUN_6f0a9390）:")
stn(0x6F2E6A4C, "c745d46f12033b", "mov [ebp-0x2c],0x3b03126f #1")
stn(0x6F2E6A57, "c745d86f1203bb", "mov [ebp-0x28],0xbb03126f #1")
stn(0x6F2E6A60, "c700000000ff", "mov [eax],0xff000000 #1")
op(0x6F2E6A44, "call", "0x6f0aa210", "SetColor(-1 白) #1")
op(0x6F2E6A66, "call", "0x6f0a9390", "影色施加 #1")
op(0x6F2E6CCA, "call", "0x6f0a9390", "影色施加 #2")
op(0x6F2E6F15, "call", "0x6f0a9390", "影色施加 #3")
say("名族/设字/显隐（三帧同形）:")
stn(0x6F2E6A9B, "b8dc5c986f", "图标回退名 0x6f985cdc='UI\\\\Glues\\\\ScoreScreen\\\\scorescreen-hero-archmage.blp' #1")
op(0x6F2E6AA8, "call", "0x6f0a62a0", "名族装配 #1（e0294③ 名族后柄装配体）")
op(0x6F2E6AB3, "call", "0x6f0aa0e0", "SetNumber #1")
op(0x6F2E6AC2, "call", "[eax + 0xd4]", "vt+0xd4 显 #1（[ebp+0x10] 非 0 支）")
op(0x6F2E6AD5, "call", "[eax + 0xd0]", "vt+0xd0 隐 #1（0 支）")
say("尾段无条件写站记录 +0x14..+0x28（传入值往返——列值数组写方不在本体）:")
op(0x6F2E6F9B, "mov", "[ebx + 0x14]", "站记录 +0x14 ← [ebp+0x10]")
op(0x6F2E6FA1, "mov", "[ebx + 0x18]", "站记录 +0x18 ← [ebp+0xc]")
op(0x6F2E6FA7, "mov", "[ebx + 0x1c]", "站记录 +0x1c ← [ebp+0x18]")
op(0x6F2E6FAD, "mov", "[ebx + 0x20]", "站记录 +0x20 ← [ebp-0x18]（arg4 派生）")
op(0x6F2E6FB3, "mov", "[ebx + 0x24]", "站记录 +0x24 ← [ebp+0x20]")
op(0x6F2E6FB9, "mov", "[ebx + 0x28]", "站记录 +0x28 ← [ebp-0x1c]（arg6 派生）")
say("宿主表帧槽回写站（this+0x23c 三数组 [0]/[4]/[8]）:")
op(0x6F2E6972, "mov", "[eax]", "槽 0 帧指针回写（[this+0x23c]+id*0xc+8 → [0]）")
op(0x6F2E6BD4, "mov", "[eax + 4]", "槽 1 帧指针回写 → [4]")
op(0x6F2E6E23, "mov", "[eax + 8]", "槽 2 帧指针回写 → [8]")
op(0x6F2E6F2C, "mov", "[eax + 8]", "槽 2 帧指针回写（this+0x248 表支）")
op(0x6F2E6979, "mov", "[edi + 0x248]", "宿主表 this+0x248 读（槽 0 建帧判空源）")

say("")
say("## 面④ FUN_6f2c2790 ＝建站方主体（站记录全字段填充）")
c9_end = func_end(0x6F2C2790)
check(c9_end == 0x6F2C2BEB, "FUN_6f2c2790 体界 [0x6f2c2790,0x6f2c2beb) len=1115（实测 end=0x%08x）" % c9_end)
check(e8_sites(0x6F2C2790) == [0x6F2BF5DA], "E8 caller 恰 1 站 0x6f2bf5da（宿主 FUN_6f2bed30 len=2439）")
op(0x6F2C27A3, "mov", "[0x6fbe4238]", "全局上下文 DAT_6fbe4238 读（e0126⑨ 对合）")
say("Loop1 预编号（合格玩家计数→站记录 +0=序号）：")
op(0x6F2C27C8, "call", "0x6f1c3330", "FUN_6f1c3330 全局玩家槽获取（ecx=DAT_6fbe4238）")
stn(0x6F2C27CD, "83b81c03000000", "资格门 cmp [eax+0x31c],0")
stn(0x6F2C27D6, "83b87002000000", "资格门 cmp [eax+0x270],0")
stn(0x6F2C27DF, "83b86802000003", "资格门 cmp [eax+0x268],3")
op(0x6F2C27EB, "call", "0x6f2c1740", "站取器（Loop1）")
op(0x6F2C27F0, "mov", "[eax]", "站记录 +0 ← esi（预编号）")
stn(0x6F2C27FA, "83ff0c", "站数上界 cmp edi,0xc（≤12）")
op(0x6F2C2802, "call", "0x6f2e7b70", "行/列文本帧装配（this, 站数）→ 见面⑤")
say("Loop2 逐合格玩家填站记录：")
op(0x6F2C2863, "call", "0x6f2c1740", "站取器（Loop2）")
op(0x6F2C286C, "mov", "[ebx]", "站记录 +0 ← esi（站序号）")
op(0x6F2C2874, "mov", "[ebx + 4]", "站记录 +4 ← [slot+0x260]")
op(0x6F2C2877, "movzx", "byte ptr [edi + 0x30]", "byte [slot+0x30]")
op(0x6F2C287B, "mov", "[ebx + 8]", "站记录 +8 ← 该字节")
op(0x6F2C2884, "mov", "[ebx + 0xc]", "站记录 +0xc ← [slot+0x264]")
op(0x6F2C288F, "mov", "[ebx + 0x10]", "站记录 +0x10 ← [slot+0x278]")
op(0x6F2C2892, "call", "0x6f24a890", "名串获取")
op(0x6F2C289B, "call", "0x6f051310", "名串拷入站记录 +0x30")
op(0x6F2C28A3, "call", "0x6f039860", "色源谓词 (slot+0x40)")
stn(0x6F2C28AE, "0f94c1", "sete cl（==0 → 1）")
op(0x6F2C28B1, "mov", "[ebx + 0x2c]", "站记录 +0x2c 色门 ← sete 结果（e0294② 对合）")
say("+0x44 int[4]（经已备指针逐元素写）:")
op(0x6F2C28BB, "mov", "[ebx + 0x44]", "站记录 +0x44 指针 LOAD（分配方沿留，见面⑦）")
op(0x6F2C28C6, "call", "0x6f24d680", "采集 #1")
op(0x6F2C28CB, "mov", "[esi]", "arr[0] ← FUN_6f24d680")
op(0x6F2C28D6, "mov", "[ecx + 4]", "arr[1] ← FUN_6f248bb0（[ebp-0x11c] 缓存）")
op(0x6F2C28DE, "call", "0x6f24c0d0", "采集 #3")
op(0x6F2C28E3, "mov", "[esi + 8]", "arr[2] ← FUN_6f24c0d0")
op(0x6F2C28F1, "mov", "[ecx + 0xc]", "arr[3] = arr[0]+arr[1]+arr[2]（求和列）")
say("+0x50 int[5]（顺序五采集）:")
op(0x6F2C28F9, "call", "0x6f24d6a0", "tab1 列采集 #1 → arr[0]")
op(0x6F2C2905, "call", "0x6f24d690", "tab1 列采集 #2 → arr[1]")
op(0x6F2C2912, "call", "0x6f24d570", "tab1 列采集 #3 → arr[2]")
op(0x6F2C291F, "call", "0x6f24d560", "tab1 列采集 #4 → arr[3]")
op(0x6F2C292C, "call", "0x6f248e80", "tab1 列采集 #5 → arr[4]")
say("+0x14..+0x28 六字段（FUN_6f247c00 出参对象 [edx+4]=计数/[edx+8]=表，门控读）：")
op(0x6F2C2936, "call", "0x6f247c00", "出参对象获取")
op(0x6F2C294D, "mov", "[ebx + 0x14]", "+0x14 ← [edx+8][0]")
op(0x6F2C295E, "mov", "[ebx + 0x18]", "+0x18 ← [edx+8][1]")
op(0x6F2C2970, "mov", "[ebx + 0x1c]", "+0x1c ← [edx+8][2]（计数>1 门）")
op(0x6F2C2982, "mov", "[ebx + 0x20]", "+0x20 ← [edx+8][3]（计数>1 门）")
op(0x6F2C2994, "mov", "[ebx + 0x24]", "+0x24 ← [edx+8][6]（计数>2 门）")
op(0x6F2C29AB, "mov", "[ebx + 0x28]", "+0x28 ← [edx+8][7]（计数>2 门）")
say("+0x5c 数组五写（帧槽[5]族＋派生二写）：")
op(0x6F2C29AE, "call", "0x6f248ba0", "+0x5c[1] 采集")
op(0x6F2C29BB, "call", "0x6f249340", "+0x5c[2] 采集")
op(0x6F2C29C8, "call", "0x6f24a520", "+0x5c[3] 采集")
stn(0x6F2C29D0, "b8cdcccccc", "0xcccccccd 魔数（÷12 换算）")
stn(0x6F2C29DE, "c1ea03", "shr edx,3（完成 ÷12）")
op(0x6F2C29E1, "mov", "[eax + 0x10]", "+0x5c[4] ← FUN_6f248bb0 结果 ÷12")
op(0x6F2C29F7, "mov", "[eax + 0x14]", "+0x5c[5] ← (+0x18+0x20+0x28)×FUN_6f248bb0 结果")
say("+0x68 int[6]（tab3 列源，列 2=索引 5 置换消费侧对合）:")
op(0x6F2C29FF, "call", "0x6f248760", "tab3 列采集 #0 → arr[0]")
op(0x6F2C2A0B, "call", "0x6f24a440", "tab3 列采集 #1 → arr[1]")
op(0x6F2C2A1C, "call", "0x6f2487a0", "tab3 列采集 #2a")
op(0x6F2C2A29, "call", "0x6f24a4a0", "tab3 列采集 #2b")
op(0x6F2C2A36, "mov", "[edi + 8]", "arr[2] = #2a+#2b（和列）")
op(0x6F2C2A3C, "call", "0x6f2487b0", "tab3 列采集 #5a")
op(0x6F2C2A49, "call", "0x6f24a4b0", "tab3 列采集 #5b")
op(0x6F2C2A5C, "mov", "[edi + 0x14]", "arr[5] = #5a+#5b（列 2 显示源）")
op(0x6F2C2A60, "call", "0x6f24d590", "float 采集（出参指针）")
op(0x6F2C2A69, "call", "0x6f7712e0", "float→int 截断（E-0111 原语）")
op(0x6F2C2A71, "mov", "[ecx + 0xc]", "arr[3] ← 截断结果")
op(0x6F2C2A7D, "call", "0x6f248740", "tab3 列采集 #4")
op(0x6F2C2A8A, "mov", "[esi + 0x10]", "arr[4] ← FUN_6f248740")
say("四子建器＋站文本帧＋名帧：")
op(0x6F2C2A97, "call", "0x6f2e4de0", "子建器 #1 (this, idx, [+0x2c])")
op(0x6F2C2AA2, "call", "0x6f2e8ee0", "子建器 #2 (this, idx, [+4])")
op(0x6F2C2AAD, "call", "0x6f2e9d40", "子建器 #3 (this, idx, [+0x10])")
op(0x6F2C2AB8, "call", "0x6f2e5240", "子建器 #4 (this, idx, [+0xc])")
op(0x6F2C2ABD, "push", "[ebx + 0x24]", "FUN_6f2e67f0 第 7 参 ← 站记录 +0x24")
op(0x6F2C2AC0, "push", "[ebx + 0x28]", "第 6 参 ← +0x28")
op(0x6F2C2AC3, "push", "[ebx + 0x1c]", "第 5 参 ← +0x1c")
op(0x6F2C2AC6, "push", "[ebx + 0x20]", "第 4 参 ← +0x20")
op(0x6F2C2ACB, "push", "[ebx + 0x14]", "第 3 参 ← +0x14")
op(0x6F2C2ACE, "push", "[ebx + 0x18]", "第 2 参 ← +0x18")
op(0x6F2C2AD2, "call", "0x6f2e67f0", "FUN_6f2e67f0（站文本帧建帧，ret 0x1c 七参对合）")
op(0x6F2C2AE3, "call", "0x6f2e7b20", "名帧子建器（FUN_6f050d00 取名后）")
say("循环后 tab 派发＋音效＋游戏类型串（e0215 对合）:")
op(0x6F2C2B44, "call", "0x6f2ecd30", "列排序 (this,3,0)")
op(0x6F2C2B4D, "call", "0x6f2e7ed0", "tab 体 (this,0)")
op(0x6F2C2B6B, "call", "0x6f33b540", "音效（[ecx*4+0x6fb68fe8] 表）")
stn(0x6F2C2BA5, "68445c986f", "push 'Tournament'（0x6f985c44）")
stn(0x6F2C2BB5, "68505c986f", "push 'Multiplayer'（0x6f985c50）")
stn(0x6F2C2BBC, "68680b956f", "push 'Custom'（0x6f950b68）")
op(0x6F2C2BCA, "call", "0x6f2b2230", "游戏类型收尾")
stn(0x6F2C2BEA, "c3", "FUN_6f2c2790 尾 ret（裸 ret——this 独参 cdecl 形）")

say("")
say("## 面⑤ FUN_6f2e7b70 ＝SS 行/列文本帧装配体（+0x184 计数带真写方）")
b70_end = func_end(0x6F2E7B70)
check(b70_end == 0x6F2E7E79, "FUN_6f2e7b70 体界 [0x6f2e7b70,0x6f2e7e79) len=777（实测 end=0x%08x）" % b70_end)
stn(0x6F2E7B85, "899f84010000", "mov [edi+0x184],ebx ← 站数（候选 B 计数带真写方；e0126⑨ this+0x184 交叉）")
stn(0x6F2E7B80, "b9f85d986f", "mov ecx,0x6f985df8（'ScoreScreenBarTop'）")
check(cstr(0x6F985DF8) == "ScoreScreenBarTop", "名串 0x6f985df8 = 'ScoreScreenBarTop'")
check(cstr(0x6F985E10) == "UI\\Glues\\ScoreScreen\\ScoreScreen-CenterBar\\ScoreScreen-CenterBar.mdl",
      "模型串 0x6f985e10 = ScoreScreen-CenterBar.mdl")
check(cstr(0x6F985E58) == "UI\\Glues\\ScoreScreen\\ScoreScreen-BottomBar\\ScoreScreen-BottomBar.mdl",
      "模型串 0x6f985e58 = ScoreScreen-BottomBar.mdl")
op(0x6F2E7B8B, "call", "0x6f09ef40", "按名查 'ScoreScreenBarTop' → [this+0x20c][0]")
op(0x6F2E7BB6, "call", "0x6f0a40f0", "行容器创建（中带行）")
op(0x6F2E7C21, "call", "0x6f0a40f0", "行容器创建（底带行）")
op(0x6F2E7CA6, "mov", "[eax + esi*4]", "行帧 = [this+0x20c][esi]")
op(0x6F2E7CBE, "call", "0x6f0a9560", "列文字帧创建（[this+0x200][esi] 空时惰性）")
op(0x6F2E7CE2, "call", "0x6f2c16f0", "站 y 位置计算（本体内站取）")
op(0x6F2E7D10, "mov", "[edi + 0x1b0]", "宿主表 this+0x1b0 读（0xc 步站带）")
op(0x6F2E7D26, "call", "0x6f0a9560", "槽内文字帧创建（5 槽内环，界 0x14）")
op(0x6F2E7D99, "call", "0x6f02a2f0", "config 'ScoreScreenNormal' 浮点读（SetScale 源）")
stn(0x6F2E7DCC, "b96c75976f", "MasterFont 字面（0x6f97756c）")
op(0x6F2E7DD6, "call", "0x6f324ad0", "字体名解析")
op(0x6F2E7DDE, "call", "0x6f09ce60", "SetFont（槽内文字帧）")
op(0x6F2E7E08, "call", "0x6f0a9fc0", "JustH 强制 0（e0334② TEXT 尾段同原语）")
stn(0x6F2E7E10, "c745e46f12033b", "影色高 0x3b03126f")
stn(0x6F2E7E18, "a12c94b66f", "mov eax,[0x6fb6942c]（配色族 0x2c 成员——e0294 六枚族交叉）")
op(0x6F2E7E2B, "call", "0x6f0a9390", "影色施加")
op(0x6F2E7E36, "call", "0x6f0aa0e0", "SetNumber（列序号）")
op(0x6F2E7E4B, "mov", "[ecx + eax]", "帧槽回写 [this+0x1b0] 表")
stn(0x6F2E7E54, "83f914", "槽内环界 cmp ecx,0x14（5 槽）")
stn(0x6F2E7E76, "c20400", "ret 4")

say("")
say("## 面⑥ 站取器 FUN_6f2c1740 caller 全谱（29 站→22 宿主机械清单）")
acc_sites = e8_sites(0x6F2C1740)
hosts = {}
for s in acc_sites:
    h, e = host_of(s)
    hosts.setdefault(h, []).append(s)
check(len(acc_sites) == 29, "站取器 E8 站数 = 29（实测 %d）" % len(acc_sites))
check(len(hosts) == 22, "宿主函数数 = 22（实测 %d）" % len(hosts))
for h, lst in sorted(hosts.items(), key=lambda kv: (kv[0] is None, kv[0] or 0)):
    say("  host %s <- sites %s" % (hex(h) if h else "??", [hex(x) for x in lst]))

say("")
say("## 面⑦ 负结论带界（站带基 [this+0x1a4] 与列值指针分配方沿留）")
say("+0x1a4 disp32 写站全 .text 扫描（op 89/C7 + modrm 0x80..0x9f 含 SIB 0x24..0x27）：")
CSCPP_STR = 0x6F985D20
cscpp_refs = dword_refs(CSCPP_STR)
cscpp_hosts = set()
for va in cscpp_refs:
    h, e = host_of(va)
    if h is not None:
        cscpp_hosts.add(h)
check(len(cscpp_hosts) == 4, "CScoreScreen.cpp 断言串引用宿主恰 4 函数（实测 %d: %s）"
      % (len(cscpp_hosts), sorted(hex(x) for x in cscpp_hosts)))
say("  CScoreScreen.cpp 方法域宿主: %s" % sorted(hex(x) for x in cscpp_hosts))
A4 = struct.pack("<I", 0x1A4)
a4_sites = []
for opc in (0x89, 0xC7):
    for modrm in range(0x80, 0xA0):
        rm = modrm & 7
        regf = (modrm >> 3) & 7
        if opc == 0xC7 and regf != 0:
            continue
        if rm == 4:
            for sib in (0x24, 0x25, 0x26, 0x27):
                pat = bytes([opc, modrm, sib]) + A4
                i = SEGB.find(pat)
                while i >= 0:
                    a4_sites.append(T_VA + i)
                    i = SEGB.find(pat, i + 1)
        elif rm == 5:
            continue
        else:
            pat = bytes([opc, modrm]) + A4
            i = SEGB.find(pat)
            while i >= 0:
                a4_sites.append(T_VA + i)
                i = SEGB.find(pat, i + 1)
say("  全 .text 命中（含指令内伪站）：%d" % len(a4_sites))
a4_in_ss, a4_in_cscpp = [], []
for va in a4_sites:
    h, e = host_of(va)
    if h is None:
        continue
    if 0x6F2B0000 <= h < 0x6F31000:
        a4_in_ss.append((va, h))
    if h in cscpp_hosts:
        a4_in_cscpp.append((va, h))
check(a4_in_ss == [], "SS 带 [0x6f2b0000,0x6f31000) +0x1a4 写站 = 0（站带基分配方不在 SS 带）")
check(a4_in_cscpp == [], "CScoreScreen.cpp 方法域（串 0x6f985d20 引用函数）+0x1a4 写站 = 0")
say("+0x44/+0x50/+0x5c/+0x68 disp8 写站（89/C7）SS 带扫描：")
col_hits = []
for disp in (0x44, 0x50, 0x5C, 0x68):
    dd = bytes([disp])
    for opc in (0x89, 0xC7):
        for modrm in range(0x40, 0x80):
            if (modrm >> 6) != 1 or (modrm & 7) == 5:
                continue
            if opc == 0xC7 and ((modrm >> 3) & 7) != 0:
                continue
            if (modrm & 7) == 4:
                for sib in (0x24, 0x25, 0x26, 0x27):
                    pat = bytes([opc, modrm, sib]) + dd
                    i = SEGB.find(pat)
                    while i >= 0:
                        col_hits.append((T_VA + i, disp))
                        i = SEGB.find(pat, i + 1)
            else:
                pat = bytes([opc, modrm]) + dd
                i = SEGB.find(pat)
                while i >= 0:
                    col_hits.append((T_VA + i, disp))
                    i = SEGB.find(pat, i + 1)
col_in_ss = [x for x in col_hits if x[0] >= 0x6F2B0000 and x[0] < 0x6F31000]
check(col_in_ss == [], "SS 带 +0x44/+0x50/+0x5c/+0x68 disp8 写站 = 0（列值经已备指针逐元素写——分配方沿留）")
say("伪候选排除（+0x1a4 同位移他类字段）：")
op(0x6F2AEBEC, "mov", "[esi + 0x19c]", "FUN_6f2aebe0 读 [+0x19c]（换屏族：+0x180 屏 id/+0x184 屏帧/+0x1a0 0x11 哨兵）")
stn(0x6F2AEC60, "c786a001000011000000", "FUN_6f2aebe0: [esi+0x1a0] ← 0x11（屏哨兵，非站带）")
stn(0x6F2BBAF6, "b9401e986f", "FUN_6f2bbaf0: 查名 'InvitationValue'（BN 邀请屏——他类）")
check(cstr(0x6F981E40) == "InvitationValue", "名串 0x6f981e40 = 'InvitationValue'")
op(0x6F2E656C, "mov", "[edi + 0x1a4]", "FUN_6f2e6520: [edi+0x1a4] ← 0（换屏清零站，非站带）")
say("分配方沿留登记：站带基 [this+0x1a4] 与宿主表指针（+0x1b0/+0x200/+0x20c/+0x230/+0x23c/+0x248）的分配方")
say("＝CScoreScreen ctor 未定位（本窗负结论带界：不在 SS 带、不在 CScoreScreen.cpp 域、FONT-EV 候选二全撤销）；")
say("下窗沿 vtable/ctor 链（FUN_6f2bed30 caller 链）或基类 ctor 继续查库→取证→登记循环。")

say("")
say("## 面⑧ FUN_6f0e2ac0 谓词体字节级复核（73B 整函数钉——MENU-EV3 读法归一）")
e2_end = func_end(0x6F0E2AC0)
check(e2_end == 0x6F0E2B09, "FUN_6f0e2ac0 体界 [0x6f0e2ac0,0x6f0e2b09) len=73=0x49（实测 end=0x%08x）" % e2_end)
op(0x6F0E2AC6, "call", "0x6f7c1980", "FUN_6f7c1980 管理器门")
stn(0x6F0E2AD1, "33c05e5dc20400", "门失败路 xor eax,eax; pop esi; pop ebp; ret 4（返 0）")
stn(0x6F0E2ADC, "b9aa000000", "mov ecx,0xaa（键 B）")
stn(0x6F0E2AE1, "b8a8000000", "mov eax,0xa8（键 A）")
stn(0x6F0E2AE6, "0f45c1", "cmovne eax,ecx（arg≠0→0xaa、arg==0→0xa8）")
op(0x6F0E2AEC, "call", "0x6f7c2350", "FUN_6f7c2350(this,键) 键已在场即返 0（test→jne 0x6f0e2ad1）")
stn(0x6F0E2AF5, "8b4e54", "mov ecx,[esi+0x54]（FT_GlyphSlot 域——e0150 face+0x54 对合）")
op(0x6F0E2AFA, "call", "0x6f7c3a10", "FUN_6f7c3a10([esi+0x54], edx=0)")
stn(0x6F0E2AFF, "f7d85e", "neg eax; pop esi（布尔化前段）")
stn(0x6F0E2B02, "1bc040", "sbb eax,eax; inc eax（布尔化 neg/sbb/inc 形）")
stn(0x6F0E2B06, "c20400", "ret 4")
say("裁定：e0217 增补「未决沿留① FUN_6f0e2ac0（装载核第二道）体」销案——三源归一：")
say("  E-0150 勘误（门读：FUN_6f0e2b10 自身读 slot 度量）＋MENU-EV3 整函数钉（已消费 M-MISC-W2 predicate_6f0e2ac0）")
say("  ＋本面字节复核；e0217⑦①「成功路第二核 FUN_6f0e2ac0→…度量」为调用链叙述（out+0x14/out+0x18=out[5]/out[6]）非体归属。")

say("")
say("## 汇总")
say("断言 %d / 失败 %d" % (COUNT[0], COUNT[1]))


def main():
    import io
    text = "\n".join(OUT) + "\n"
    if "--write" in sys.argv:
        with io.open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("written %s sha256 %s (%d bytes)" % (SUMMARY, h1, len(text.encode("utf-8"))))
    else:
        old = io.open(SUMMARY, "r", encoding="utf-8", newline="").read() if os.path.exists(SUMMARY) else ""
        oldn = old.replace("\r\n", "\n")
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(oldn.encode("utf-8")).hexdigest()
        ok = h1 == h2
        print("check %s (new %s vs on-disk %s)" % ("MATCH" if ok else "MISMATCH", h1[:16], h2[:16]))
        sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
