#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246j_dlgbtn_corpus_ev.py v1 — E-0246 增补批 j：全 glue 语料全集 Dialog*Button 普查
#   （e0246 批 i 沿留②「全 glue 语料全集 Dialog*Button 扫（E-0130 39 名域全集·决定通用通道对全 stock 的触发面）」；
#    MENU-DLGBTN-EV 2026-12-18；纯语料面＋PE 直读复钉，零桥 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 语料读取通道复用（先查公共项目录命中）：
#   - Mpq 类 = probe_e0042_uidref（E-0006 双表解密 + E-0007 文件密钥链镜像；zlib/stored 扇区；有 __main__ 守卫可 import）
#   - explode 支路 = probe_e0209_fdf 同款 helper 按原文转录（E-0025 Python 转录 + E-0040 buf=byte2 勘误；表区 = E-0130 raw e6/e22a）
#     —— probe_e0209_fdf 本体无 __main__ 守卫（模块级主循环）不可 import（pkg-drive-script-import-pitfall 先例）。
# 面：
#   S0 基线：Game.dll sha256 + 四档在位
#   S1 通道 linkage 复钉（批 i 既档）：三 token 相邻串池＋属性表 0x6f9588cc stride8 {名,枚举 id 0x154/155/156}
#      ＋枚举 getter 桩簇 mov eax,id @0x6f06dd7e/dd8a/dd96＋'DialogOKButton' 大写 OK 镜像二进制零（拼写=Ok）
#   S2 FrameDef 语料全集（E-0209 事实⑤ 复钉）：四档 listfile 并集 ∩ *.fdf＝86 档（Patch 新增 60/Local 新增 26/X+base 新增 0）
#      ＋逐 (名,档) 全版本抽取（winner=CHAIN 首中·E-0130 覆盖序 War3Patch 8→War3xLocal 3→War3x 1→war3 0）
#      ＋Loading.fdf 双版本哈希锚＋AllianceDialog.fdf 生效=War3xLocal＋explode 37 份全在 War3xLocal
#   S3 Dialog*Button 全集普查（本刀主面）：
#      a) 属性 token 级：DialogOkButton/DialogCancelButton/DialogOKButton 全档全版本字节命中=0
#         ⇒ 通用按钮接线通道（绑定趟按钮支→def+0x12c/+0x130 点名槽）对全 stock FDF 语料零触发面（channel dormant·批 i 9 名→86 档全集）
#      b) DialogBackdrop 全命中表＝29 对（raw 字节级·钉表）＋批 i 五对 attr 形（尾随空格计数）复现钉 {1,1,1,1,4}
#      c) Dialog*Button 指识符级：唯一族＝DialogWar3.fdf DialogButton{OK,No,Yes}{,"Backdrop","Text"} 九名帧名族
#         （patch+base 各 15 处·全部在引号串内=帧名非属性 keyword·E-0178 CDialogWar3 slot55 手工接线域语料侧名字族）
#   S4 39 名域映射复钉（E-0209 REGISTRY_39）：39/39 生效档 Frame 声明＋分组归档断言
#   S5 DIALOG 型帧普查（slot[20] 施加体 FUN_6f094510 输入域·批 i 事实①② join）：20 声明清单钉表
# 输出: evidence/summaries/e246j-dlgbtn-corpus.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq
import probe_e22c_explode as ex

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CORPUS = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
DLL = os.path.join(CORPUS, "Game.dll")
EXPECT_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(REPO, "evidence", "summaries", "e246j-dlgbtn-corpus.txt")
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]  # E-0130 覆盖序（先命中=生效）
RAWDIR = os.path.join(REPO, "evidence", "raw")
E6_RAW = os.path.join(RAWDIR, "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(RAWDIR, "out-20261110045010-e22a-explode3-eive.json")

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


# ---- explode helpers：probe_e0209_fdf.py v1 原文转录（E-0130 深验配方·E-0040 buf=byte2 勘误）----
def base_name(name):
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1:]
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1:]
    return p


def load_explode_tables():
    b90 = ex.hex_of(E6_RAW, 4)[:0x40]
    bd0 = ex.hex_of(E6_RAW, 5)[:0x40]
    c10 = ex.hex_of(E6_RAW, 6)[:0x10]
    c20 = ex.hex_of(E6_RAW, 7)[:0x20]
    c40z = ex.hex_of(E6_RAW, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = ex.hex_of(E6_RAW, 9)[:0x100]
    d60 = ex.hex_of(E22_RAW, 1)[:0x200]
    return (b90, bd0, c10, c20, c40, c50, c60, d60)


def explode_read(arc, name, tables):
    """probe_e0042.Mpq.read 的 0x08 explode 支路（E-0025 Python 转录 + E-0040 buf=payload[2]）。"""
    bi = arc.find(name)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", arc.bb, bi * 16)
    sector = arc.sector
    n = (d8 + sector - 1) // sector
    key = arc.c.hash_string(base_name(name).encode("ascii"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    arc.f.seek(off)
    raw = bytearray(arc.f.read(d4))
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        arc.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    outb = bytearray()
    for k in range(n):
        data = bytes(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            data = bytearray(data)
            arc.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            outb += data
            continue
        if not data or data[0] != 0x08:
            return None
        d = ex.Explode(tables, data[1:])
        d.buf = data[3] if len(data) > 3 else 0  # E-0040 勘误：初始位缓冲=payload[2]
        d.avail = 0
        plain = d.decode()
        if len(plain) != real:
            return None
        outb += plain
    return bytes(outb) if len(outb) == d8 else None


# ---- 39 名注册表：probe_e0209_fdf.py v1 REGISTRY_39 原文转录 ----
REGISTRY_39 = [
    "AllianceSlot", "AllianceDialog", "ChatDialog", "LogDialog",
    "EscMenuMainPanel", "EscMenuOptionsPanel", "EscMenuSaveGamePanel",
    "GameSaveSplashDialog", "GameResultDialog", "SuspendPlayerSlot", "SuspendDialog",
    "UnresponsiveDialog", "QuestDialog", "QuestListItem", "QuestItemListItem",
    "TimerDialog", "Leaderboard", "Multiboard", "CinematicPanel", "ScriptDialog",
    "ConsoleUI", "UpperButtonBarFrame", "ResourceBarFrame",
    "SimpleInfoPanelUnitDetail", "SimpleInfoPanelBuildingDetail", "SimpleInfoPanelCargoDetail",
    "SimpleInfoPanelIconDamage", "SimpleInfoPanelIconArmor", "SimpleInfoPanelIconRank",
    "SimpleInfoPanelIconFood", "SimpleInfoPanelIconGold", "SimpleInfoPanelIconHero",
    "SimpleInfoPanelIconAlly", "SimpleInfoPanelItemDetail", "SimpleInfoPanelDestructableDetail",
    "SimpleHeroLevelBar", "SimpleProgressIndicator", "SimpleBuildTimeIndicator",
    "SimpleReplayPanel",
]
assert len(REGISTRY_39) == 39

# ---- 批 i S5 五对 attr 形复现钉（probe_e246i_dialogapply_ev.py S5 INFO dict·尾随空格计数）----
BATCHI_ATTR = {("War3Patch.mpq", "DialogWar3.fdf"): 1,
               ("war3.mpq", "DialogWar3.fdf"): 1,
               ("War3Patch.mpq", "OptionsMenu.fdf"): 1,
               ("war3.mpq", "OptionsMenu.fdf"): 1,
               ("war3.mpq", "MainMenu.fdf"): 4}

# ---- S3b DialogBackdrop 全命中钉表（本刀普查产出·raw 字节级·37 对）----
BACKDROP_PIN = {
    ("War3Patch.mpq", "UI\\FrameDef\\Glue\\BattleNetChatPanel.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\Glue\\BattleNetProfilePanel.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\Glue\\BattleNetTeamPanel.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\Glue\\DialogWar3.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\Glue\\OptionsMenu.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\UI\\GameResultDialog.fdf"): 1,
    ("War3Patch.mpq", "UI\\FrameDef\\UI\\GameSaveSplashDialog.fdf"): 1,
    ("War3Patch.mpq", "UI\\FrameDef\\UI\\ScriptDialog.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\UI\\SuspendDialog.fdf"): 1,
    ("War3Patch.mpq", "UI\\FrameDef\\UI\\TimerDialog.fdf"): 3,
    ("War3Patch.mpq", "UI\\FrameDef\\UI\\UnresponsiveDialog.fdf"): 1,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\BattleNetChatPanel.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\BattleNetClanPane.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\BattleNetCustomJoinPanel.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\BattleNetProfilePanel.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\BattleNetScheduledGame.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\BattleNetTeamPanel.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\MainMenu.fdf"): 4,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\OptionsMenu.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\StandardTemplates.fdf"): 3,
    ("War3xLocal.mpq", "UI\\FrameDef\\UI\\AllianceDialog.fdf"): 1,
    ("war3.mpq", "UI\\FrameDef\\Glue\\BattleNetChatPanel.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\Glue\\BattleNetStandardPanel.fdf"): 1,
    ("war3.mpq", "UI\\FrameDef\\Glue\\BattleNetTeamPanel.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\Glue\\DialogWar3.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\Glue\\MainMenu.fdf"): 4,
    ("war3.mpq", "UI\\FrameDef\\Glue\\OptionsMenu.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\Glue\\StandardTemplates.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\UI\\AllianceDialog.fdf"): 1,
    ("war3.mpq", "UI\\FrameDef\\UI\\GameResultDialog.fdf"): 1,
    ("war3.mpq", "UI\\FrameDef\\UI\\GameSaveSplashDialog.fdf"): 1,
    ("war3.mpq", "UI\\FrameDef\\UI\\ScriptDialog.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\UI\\SuspendDialog.fdf"): 1,
    ("war3.mpq", "UI\\FrameDef\\UI\\TimerDialog.fdf"): 3,
    ("war3.mpq", "UI\\FrameDef\\UI\\UnresponsiveDialog.fdf"): 1,
}

# ---- S3c Dialog*Button 指识符全集钉（12 token·全部引号串内＝帧名/资产名串·非属性 keyword 位）----
DLGBTN_FAMILY = ["DialogButtonNo", "DialogButtonNoBackdrop", "DialogButtonNoText",
                 "DialogButtonOK", "DialogButtonOKBackdrop", "DialogButtonOKText",
                 "DialogButtonYes", "DialogButtonYesBackdrop", "DialogButtonYesText"]
TOKFAM_PIN = {
    "DialogButtonNo": {("War3Patch.mpq", "DialogWar3.fdf"): 1, ("war3.mpq", "DialogWar3.fdf"): 1},
    "DialogButtonNoBackdrop": {("War3Patch.mpq", "DialogWar3.fdf"): 2, ("war3.mpq", "DialogWar3.fdf"): 2},
    "DialogButtonNoText": {("War3Patch.mpq", "DialogWar3.fdf"): 2, ("war3.mpq", "DialogWar3.fdf"): 2},
    "DialogButtonOK": {("War3Patch.mpq", "DialogWar3.fdf"): 1, ("war3.mpq", "DialogWar3.fdf"): 1},
    "DialogButtonOKBackdrop": {("War3Patch.mpq", "DialogWar3.fdf"): 2, ("war3.mpq", "DialogWar3.fdf"): 2},
    "DialogButtonOKText": {("War3Patch.mpq", "DialogWar3.fdf"): 2, ("war3.mpq", "DialogWar3.fdf"): 2},
    "DialogButtonYes": {("War3Patch.mpq", "DialogWar3.fdf"): 1, ("war3.mpq", "DialogWar3.fdf"): 1},
    "DialogButtonYesBackdrop": {("War3Patch.mpq", "DialogWar3.fdf"): 2, ("war3.mpq", "DialogWar3.fdf"): 2},
    "DialogButtonYesText": {("War3Patch.mpq", "DialogWar3.fdf"): 2, ("war3.mpq", "DialogWar3.fdf"): 2},
    "QuestDialogButtonMouseOverHighlight": {("War3Patch.mpq", "QuestDialog.fdf"): 1, ("war3.mpq", "QuestDialog.fdf"): 1},
    "ScriptDialogButton": {("War3Patch.mpq", "ScriptDialog.fdf"): 1, ("war3.mpq", "ScriptDialog.fdf"): 1},
    "ScriptDialogButtonText": {("War3Patch.mpq", "ScriptDialog.fdf"): 2, ("war3.mpq", "ScriptDialog.fdf"): 2},
}

# ---- S5 DIALOG 型帧声明钉表（生效档 20 声明·本刀普查产出）----
DIALOG_PIN = sorted([
    ("AllianceDialog.fdf", "AllianceDialog", "War3xLocal.mpq"),
    ("BattleNetChatPanel.fdf", "BattleNetHelpDialog", "War3Patch.mpq"),
    ("BattleNetClanPane.fdf", "BattleNetClanInviteDialog", "War3xLocal.mpq"),
    ("BattleNetCustomJoinPanel.fdf", "BattleNetCustomFilterDialog", "War3xLocal.mpq"),
    ("BattleNetProfilePanel.fdf", "BattleNetIconSelectDialog", "War3Patch.mpq"),
    ("BattleNetScheduledGame.fdf", "BattleNetScheduledGame", "War3xLocal.mpq"),
    ("BattleNetTeamPanel.fdf", "BattleNetTeamInviteDialog", "War3Patch.mpq"),
    ("BattleNetTemplates.fdf", "BattleNetDialogTemplate", "War3Patch.mpq"),
    ("DialogWar3.fdf", "DialogWar3", "War3Patch.mpq"),
    ("GameResultDialog.fdf", "GameResultDialog", "War3Patch.mpq"),
    ("GameSaveSplashDialog.fdf", "GameSaveSplashDialog", "War3Patch.mpq"),
    ("MainMenu.fdf", "BattleNetConnectDialog", "War3xLocal.mpq"),
    ("MainMenu.fdf", "BattleNetPatchDialog", "War3xLocal.mpq"),
    ("MainMenu.fdf", "QuickReplayConfirmDialog", "War3xLocal.mpq"),
    ("MainMenu.fdf", "QuickReplayDialog", "War3xLocal.mpq"),
    ("OptionsMenu.fdf", "OptionsConfirmDialog", "War3Patch.mpq"),
    ("ScriptDialog.fdf", "ScriptDialog", "War3Patch.mpq"),
    ("StandardTemplates.fdf", "StandardDialogTemplate", "War3xLocal.mpq"),
    ("SuspendDialog.fdf", "SuspendDialog", "War3Patch.mpq"),
    ("UnresponsiveDialog.fdf", "UnresponsiveDialog", "War3Patch.mpq"),
])

# ============ S0 基线 ============
out("probe_e246j_dlgbtn_corpus_ev v1 — E-0246 增补批 j（全 glue 语料全集 Dialog*Button 普查＝批 i 沿留②）")
data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
ok(sha == EXPECT_DLL_SHA, "S0 Game.dll sha256 基线 e04d1716…0c3a（e0246 开工段）")
for label in CHAIN:
    ok(os.path.exists(os.path.join(CORPUS, label)), "S0 四档在位 %s" % label)

# ============ S1 通道 linkage 复钉（批 i 既档·PE 直读） ============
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
    nm = rd(b, 8).rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", rd(b + 8, 16))
    secs.append((nm, va, vsz, ro, rsz))
def va2off(va):
    rva = va - image_base
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None
i0 = data.find(b"DialogBackdrop\x00")
ok(i0 >= 0 and data.find(b"DialogOkButton\x00") == i0 + 16, "S1 串池相邻 DialogBackdrop→DialogOkButton（16B 步进·批 i）")
ok(data.find(b"DialogCancelButton\x00") == i0 + 32, "S1 串池相邻 DialogOkButton→DialogCancelButton（16B 步进·批 i）")
ok(data.find(b"DialogOKButton") == -1, "S1 'DialogOKButton' 大写 OK 镜像二进制零（拼写=Ok·批 i）")
ok(u32(va2off(0x6f9588cc)) == 0x6f959234 and u32(va2off(0x6f9588d0)) == 0x154, "S1 属性表[0x6f9588cc]={'DialogBackdrop',id 0x154}")
ok(u32(va2off(0x6f9588d4)) == 0x6f959244 and u32(va2off(0x6f9588d8)) == 0x155, "S1 属性表[0x6f9588d4]={'DialogOkButton',id 0x155}")
ok(u32(va2off(0x6f9588dc)) == 0x6f959254 and u32(va2off(0x6f9588e0)) == 0x156, "S1 属性表[0x6f9588dc]={'DialogCancelButton',id 0x156}")
ok(rd(va2off(0x6f06dd7e), 5) == struct.pack("<5B", 0xB8, 0x54, 0x01, 0x00, 0x00), "S1 枚举 getter 桩 mov eax,0x154 @0x6f06dd7e")
ok(rd(va2off(0x6f06dd8a), 5) == struct.pack("<5B", 0xB8, 0x55, 0x01, 0x00, 0x00), "S1 mov eax,0x155 @0x6f06dd8a")
ok(rd(va2off(0x6f06dd96), 5) == struct.pack("<5B", 0xB8, 0x56, 0x01, 0x00, 0x00), "S1 mov eax,0x156 @0x6f06dd96")

# ============ S2 FrameDef 语料全集 ============
out("")
out("== S2 FrameDef 语料全集（四档 listfile 并集∩*.fdf·winner=CHAIN 首中）==")
TABLES = load_explode_tables()
archs = {}
arc_sha = {}
for label in CHAIN:
    p = os.path.join(CORPUS, label)
    archs[label] = Mpq(p)
    h = hashlib.sha256()
    with open(p, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    arc_sha[label] = h.hexdigest()
out("   四档 SHA-256: " + "; ".join("%s=%s" % (k, v) for k, v in sorted(arc_sha.items())))

all_names = {}   # lower -> original path
new_cnt = {label: 0 for label in CHAIN}
for label in CHAIN:
    d = archs[label].read("(listfile)")
    ok(d is not None, "S2 %s (listfile) 可读" % label)
    for raw in d.split(b"\r\n"):
        s = raw.decode("utf-8", "surrogateescape")
        low = s.lower()
        if low and "framedef" in low and low.endswith(".fdf") and low not in all_names:
            all_names[low] = s
            new_cnt[label] += 1
ok(len(all_names) == 86, "S2 FrameDef 域 .fdf 并集=86 档（E-0209 事实⑤ 复钉·实测 %d）" % len(all_names))
ok(new_cnt["War3Patch.mpq"] == 60, "S2 War3Patch 新增 60 档（E-0209 事实⑤ 复钉）")
ok(new_cnt["War3xLocal.mpq"] == 26, "S2 War3xLocal 新增 26 档（E-0209 事实⑤ 复钉）")
ok(new_cnt["War3x.mpq"] == 0 and new_cnt["war3.mpq"] == 0, "S2 War3x+war3 新增 0 档（E-0209 事实⑤ 复钉）")

vers = {}      # low -> list[(label, bytes)] CHAIN 序
winner = {}    # low -> label
explode_pairs = []
for low in sorted(all_names):
    name = all_names[low]
    lst = []
    for label in CHAIN:
        arc = archs[label]
        if arc.find(name) is None:
            continue
        d = arc.read(name)
        if d is None:
            d = explode_read(arc, name, TABLES)
            if d is not None:
                explode_pairs.append((label, name))
        if d is not None:
            lst.append((label, d))
    vers[low] = lst
    winner[low] = lst[0][0] if lst else None
total_versions = sum(len(v) for v in vers.values())
ok(all(winner[low] is not None for low in all_names), "S2 86/86 档至少一版本可抽取（zlib/explode/stored）")
ok(len(explode_pairs) == 37 and all(lbl == "War3xLocal.mpq" for lbl, _ in explode_pairs),
   "S2 explode 配方解出恰 37 份全在 War3xLocal（e0209 配方；86 档四档在档性并集下非 winner 版本亦抽全）")
out("   语料版本份合计=%d（86 名×在档版本·普查域）" % total_versions)
out("   explode 37 份（全 War3xLocal）: " + ", ".join(sorted(nm.split("\\")[-1] for _, nm in explode_pairs)))

load_low = next(l for l in all_names if l.endswith("\\loading.fdf"))
load_ver = {lbl: hashlib.sha256(d).hexdigest() for lbl, d in vers[load_low]}
ok(load_ver.get("war3.mpq", "").startswith("bd3d037d8982"), "S2 Loading.fdf war3 副本 sha 前缀 bd3d037d8982（E-0007 锚）")
ok(load_ver.get("War3xLocal.mpq", "").startswith("ae5ed0b09aa6"), "S2 Loading.fdf Local 变体 sha 前缀 ae5ed0b09aa6（e0209）")
alli_low = next(l for l in all_names if l.endswith("\\alliancedialog.fdf"))
ok(winner[alli_low] == "War3xLocal.mpq", "S2 AllianceDialog.fdf 生效档=War3xLocal（e0209 既档）")

# ============ S3 Dialog*Button 全集普查 ============
out("")
out("== S3 Dialog*Button 全集普查（86 档×在档全版本·字节级 case-sensitive）==")
TOK_BACKDROP = b"DialogBackdrop"
TOK_OK = b"DialogOkButton"
TOK_CANCEL = b"DialogCancelButton"
TOK_OKCAP = b"DialogOKButton"
PATTERN = re.compile(rb"[A-Za-z]*Dialog[A-Za-z]*Button[A-Za-z]*")
cnt_ok = 0
cnt_cancel = 0
cnt_okcap = 0
backdrop_hits = {}    # (label, path) -> raw count
attr_hits = {}        # (label, path) -> attr 形计数（尾随空格·批 i 口径）
tok_all = {}          # 相异全 token -> {(label, path): count}
tok_base = {}         # 相异全 token -> {(label, basename): count}
stripped_hits = 0     # 剥引号后仍出现的 Dialog*Button 族命中（=属性/裸 keyword 位·应为 0）
for low in sorted(all_names):
    name = all_names[low]
    for lbl, d in vers[low]:
        c_b = d.count(TOK_BACKDROP)
        c_o = d.count(TOK_OK)
        c_c = d.count(TOK_CANCEL)
        c_k = d.count(TOK_OKCAP)
        cnt_ok += c_o
        cnt_cancel += c_c
        cnt_okcap += c_k
        if c_b:
            backdrop_hits[(lbl, name)] = c_b
            attr_hits[(lbl, name)] = d.count(TOK_BACKDROP + b" ")
        for m in PATTERN.findall(d):
            key = m.decode("ascii")
            tok_all.setdefault(key, {}).setdefault((lbl, name), 0)
            tok_all[key][(lbl, name)] += 1
            tok_base.setdefault(key, {}).setdefault((lbl, name.split("\\")[-1]), 0)
            tok_base[key][(lbl, name.split("\\")[-1])] += 1
        stripped = re.sub(rb'"[^"]*"', b'""', d)
        stripped_hits += len(PATTERN.findall(stripped))
ok(cnt_ok == 0, "S3a DialogOkButton 全档全版本字节命中=0（通用按钮 Ok 点名通道对全 stock 零触发面）")
ok(cnt_cancel == 0, "S3a DialogCancelButton 全档全版本字节命中=0（通用按钮 Cancel 点名通道零触发面）")
ok(cnt_okcap == 0, "S3a DialogOKButton（大写 OK）全档全版本命中=0（拼写普查=Ok 单形·批 i 二进制串池互证）")
ok(sorted(backdrop_hits.items()) == sorted(BACKDROP_PIN.items()),
   "S3b DialogBackdrop 全命中表=37 对钉表逐对全等（raw 字节级）")
batch_i_ok = all(attr_hits.get((lbl, "UI\\FrameDef\\Glue\\" + bn), 0) == v for (lbl, bn), v in BATCHI_ATTR.items())
ok(batch_i_ok, "S3b 批 i 五对 attr 形（尾随空格）复现钉 {patch|DialogWar3:1,base|DialogWar3:1,patch|OptionsMenu:1,base|OptionsMenu:1,base|MainMenu:4}")
fam_cmp = {k: dict(sorted(hosts.items())) for k, hosts in tok_base.items()}
pin_cmp = {k: dict(sorted(hosts.items())) for k, hosts in TOKFAM_PIN.items()}
ok(fam_cmp == pin_cmp, "S3c Dialog*Button 指识符全集=12 token 钉表逐 token 逐宿主全等（实测 %d token）" % len(tok_base))
ok(stripped_hits == 0, "S3c 剥引号串后 Dialog*Button 全集命中=0（12 token 全在引号内=帧名/资产名串·非属性 keyword 位）")
dlg_btn_decl = set()
for m in re.finditer(r'Frame\s+"(\w+)"\s+"(DialogButton\w*)"', vers[next(l for l in all_names if l.endswith("\\dialogwar3.fdf"))][0][1].decode("utf-8", "replace")):
    dlg_btn_decl.add(m.group(2))
ok(sorted(dlg_btn_decl) == DLGBTN_FAMILY, "S3c DialogWar3.fdf 帧声明 DialogButton* 恰九名（E-0178 slot55 手工接线域语料侧名字族）")
out("   DialogBackdrop 全命中表（37 对·raw/attr 形）:")
for k in sorted(backdrop_hits):
    out("     %-16s %-46s raw=%d attr=%d" % (k[0], k[1], backdrop_hits[k], attr_hits[k]))
out("   Dialog*Button 指识符全集（12 token·patch/base 双档）:")
for k in sorted(tok_base):
    hosts = "; ".join("%s|%s x%d" % (lbl.split('.')[0], bk, v) for (lbl, bk), v in sorted(tok_base[k].items()))
    out("     %-40s %s" % (k, hosts))

# ============ S4 39 名域映射复钉 ============
out("")
out("== S4 39 名域映射（E-0209 REGISTRY_39·生效档 Frame 声明走查）==")
FRAME_RE = re.compile(r'Frame\s+"(\w+)"\s+"([\w.]*)"')
name2files = {}
for low in sorted(all_names):
    lbl, d = vers[low][0]  # winner 版本
    for m in FRAME_RE.finditer(d.decode("utf-8", "replace")):
        name2files.setdefault(m.group(2), set()).add(all_names[low].split("\\")[-1])
nfound = [n for n in REGISTRY_39 if n in name2files]
ok(len(nfound) == 39, "S4 39/39 注册名在 FrameDef 生效档有 Frame 声明（缺=%s）" % [n for n in REGISTRY_39 if n not in name2files])
def decl_in(frame_name, basename_low):
    return any(fn.lower() == basename_low for fn in name2files.get(frame_name, ()))
ok(decl_in("SuspendDialog", "suspenddialog.fdf") and decl_in("SuspendPlayerSlot", "suspenddialog.fdf"),
   "S4 SuspendDialog+SuspendPlayerSlot 共档 suspenddialog.fdf（e0209 既档）")
ok(decl_in("QuestDialog", "questdialog.fdf") and decl_in("QuestListItem", "questdialog.fdf") and decl_in("QuestItemListItem", "questdialog.fdf"),
   "S4 Quest 三名共档 questdialog.fdf（e0209 既档）")
simple15 = ["SimpleInfoPanelUnitDetail", "SimpleInfoPanelBuildingDetail", "SimpleInfoPanelCargoDetail",
            "SimpleInfoPanelIconDamage", "SimpleInfoPanelIconArmor", "SimpleInfoPanelIconRank",
            "SimpleInfoPanelIconFood", "SimpleInfoPanelIconGold", "SimpleInfoPanelIconHero",
            "SimpleInfoPanelIconAlly", "SimpleInfoPanelItemDetail", "SimpleInfoPanelDestructableDetail",
            "SimpleHeroLevelBar", "SimpleProgressIndicator", "SimpleBuildTimeIndicator"]
ok(all(decl_in(n, "simpleinfopanel.fdf") for n in simple15), "S4 SimpleInfoPanel.fdf 一名载 15 帧（e0209 既档）")
ok(decl_in("SimpleReplayPanel", "replaypanel.fdf"), "S4 SimpleReplayPanel=replaypanel.fdf（e0209 既档）")
ok(decl_in("Multiboard", "multiboard.fdf") and decl_in("Leaderboard", "leaderboard.fdf"),
   "S4 Multiboard=MultiBoard.fdf / Leaderboard=LeaderBoard.fdf（档名大写 B·e0209 既档）")
ok(decl_in("UpperButtonBarFrame", "upperbuttonbar.fdf") and decl_in("ResourceBarFrame", "resourcebar.fdf"),
   "S4 UpperButtonBarFrame=upperbuttonbar.fdf / ResourceBarFrame=resourcebar.fdf（e0209 既档）")
ok(decl_in("DialogWar3", "dialogwar3.fdf"), "S4 DialogWar3=dialogwar3.fdf（e0246 事实② 真弹窗帧域 join）")
out("   逐名生效档映射（39 名）:")
for n in REGISTRY_39:
    out("     %-38s -> %s" % (n, ", ".join(sorted(name2files.get(n, ())))))

# ============ S5 DIALOG 型帧普查 ============
out("")
out("== S5 DIALOG 型帧普查（slot[20] 施加体 FUN_6f094510 输入域·批 i 事实①② join）==")
dialog_frames = []
for low in sorted(all_names):
    lbl, d = vers[low][0]
    for m in FRAME_RE.finditer(d.decode("utf-8", "replace")):
        if m.group(1) == "DIALOG":
            dialog_frames.append((all_names[low].split("\\")[-1], m.group(2), lbl))
dialog_frames = sorted(set(dialog_frames))
ok(dialog_frames == DIALOG_PIN, "S5 DIALOG 型帧声明清单=20 条钉表逐条全等（实测 %d）" % len(dialog_frames))
dlg_names = set(n for _, n, _ in dialog_frames)
ok({"DialogWar3", "OptionsConfirmDialog", "SuspendDialog", "GameResultDialog", "ScriptDialog", "AllianceDialog"} <= dlg_names,
   "S5 DialogWar3/OptionsConfirmDialog/SuspendDialog/GameResultDialog/ScriptDialog/AllianceDialog ∈ DIALOG 帧集（e0246②/e0167 COC/e0209 join）")
out("   DIALOG 帧清单（生效档 20 条）:")
for fn, n, lbl in dialog_frames:
    out("     %-30s %-34s winner=%s" % (n, fn, lbl))

# ============ 汇总 ============
out("")
out("断言 %d/%d PASS" % (npass, npass))
out("关键锚：批 i 沿留② 全集扫收口＝FrameDef 语料全集（四档 listfile 并集 ∩ *.fdf）86 档×在档全版本（%d 版本份）字节普查——"
    "**DialogOkButton/DialogCancelButton 全档全版本命中=0（＋大写 OK 镜像 DialogOKButton 亦零＝属性 token 拼写 Ok 单形·批 i 二进制串池互证）"
    "＝通用按钮接线通道（绑定趟按钮支 test byte[子型+0x48],8→def+0x12c/+0x130 点名槽→ac110 0x40120065 确认/ac160 0x40120064 取消）"
    "对全 stock FDF 语料零触发面（channel dormant·批 i 9 名候选结论扩展至 86 档全集）**；"
    "DialogBackdrop 全命中=37 对（raw 字节级钉表·背板通道在用面全录；attr 形=批 i 口径尾随空格计数五对复现 {1,1,1,1,4}）"
    "＝通用 DIALOG 装配通道仅背板支被 stock 语料触发；"
    "Dialog*Button 指识符级全集=12 token 全录钉表（DialogWar3.fdf DialogButton{OK,No,Yes}{,\"Backdrop\",\"Text\"} 九名帧族"
    "＋QuestDialog.fdf QuestDialogButtonMouseOverHighlight 高亮资产名＋ScriptDialog.fdf ScriptDialogButton/ButtonText 子件名族·"
    "patch+base 双档·剥引号后零命中＝全部在引号串内＝帧名/资产名串非属性 keyword 位）——"
    "即 stock 语料对弹窗按钮的命名通道是「DialogButton*/ScriptDialogButton* 帧名＋slot55 手工接线」，与通用 DialogOkButton= 属性通道完全无交集；"
    "39 名域映射=E-0209 REGISTRY_39 39/39 生效档 Frame 声明复钉（分组归档断言全过·86 档全集=四档并集 60+26 新增·explode 37 份全 War3xLocal）；"
    "DIALOG 型帧（slot[20] 施加体 FUN_6f094510 输入域）全录 20 声明=钉表（DialogWar3/OptionsConfirmDialog/SuspendDialog/GameResultDialog/"
    "ScriptDialog/AllianceDialog＋BattleNet 七帧＋MainMenu 四帧＋StandardDialogTemplate/GameSaveSplashDialog/UnresponsiveDialog）——"
    "20 帧无一使用 Ok/Cancel 属性通道＝通用通道对全 stock DIALOG 输入域零触发。"
    "语料读取通道复用 probe_e0042_uidref.Mpq（E-0006/7）＋probe_e0209_fdf explode helper 转录（E-0025/E-0040 byte2）。" % total_versions)

blob = "\n".join(lines) + "\n"
with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
    fh.write(blob)
print("summary written:", SUMMARY)
print("summary sha256 =", hashlib.sha256(blob.encode("utf-8")).hexdigest())
