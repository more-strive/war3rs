#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246k_cocreg_ev.py v1 — E-0246 增补批 k：ac090/ac0d0 callers 簇宿主归属普查（R472 沿留④＝R470②；零桥 capstone PE 直读，2026-12-18；批号让号＝批 j 已被 MENU-DLGBTN-EV 先认领〔Dialog*Button 语料普查面〕）
# 目标: testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716...7b09d0c3a
# 面:
#   S1 注册包装两体 extent（批 h 事实① own-body join 0x31B×2）
#   S2 ac090(0x17 确认回发注册) caller census＝E8 恰 16 站集合恒等/E9 零/imm32 零/数据引用零
#   S3 ac0d0(0x18 取消回发注册) caller census＝E8 恰 12 站集合恒等/E9 零/imm32 零/数据引用零
#   S4 宿主归属＝28 站→16 宿主（锚点回溯+extent 区间包含断言）·逐站三压参窗口机械解码 [p3=1, p2, p1=载荷码] 全表钉值
#   S5 身份锚＝6 按名建帧名串（mov ecx,名键→FUN_6f0909c0）＋7 PDB 编译单元串＋2 RTTI vftable（CAllianceMode/CGameOverMenu）
#   S6 R470 候选对拍＋配对拓扑（16 宿主载荷对表·仅确认四宿主·CGameOverMenu/CAllianceMode 序镜像对）
# 输出: evidence/summaries/e246k-cocreg.txt（断言全 PASS + sha256 双跑同哈希）
import hashlib
import importlib.util
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = str(Path(__file__).resolve().parent.parent / "summaries" / "e246k-cocreg.txt")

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

# 复用同目录 probe_e0250e_cells 的 PE/定界/锚点代码（先例 probe_e0250e_bodies.py）
_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
img = C.Img(DLL)

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
assert sha == EXPECT_SHA, "sha mismatch " + sha
out("probe_e246k_cocreg_ev v1 — E-0246 增补批 k（ac090/ac0d0 callers 簇宿主归属＝R472④/R470②）")
out("target Game.dll sha256 = " + sha)
ok(True, "S0 Game.dll sha256 基线")

TB = img.data[img.traw:img.traw + img.tn]
TVA = img.tva

def e8(target):
    hits = []
    i = TB.find(b"\xe8")
    while i >= 0:
        if i + 5 <= img.tn:
            t = TVA + i + 5 + struct.unpack_from("<i", TB, i + 1)[0]
            if t == target:
                hits.append(TVA + i)
        i = TB.find(b"\xe8", i + 1)
    return hits

def e9(target):
    hits = []
    i = TB.find(b"\xe9")
    while i >= 0:
        if i + 5 <= img.tn:
            t = TVA + i + 5 + struct.unpack_from("<i", TB, i + 1)[0]
            if t == target:
                hits.append(TVA + i)
        i = TB.find(b"\xe9", i + 1)
    return hits

def imm32_fields(target):
    hits = []
    i = TB.find(struct.pack("<I", target))
    while i >= 0:
        hits.append(TVA + i)
        i = TB.find(struct.pack("<I", target), i + 1)
    return hits

def datarefs(target):
    res = []
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    opt_size = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    image_base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    sec_off = e_lfanew + 24 + opt_size
    for si in range(nsec):
        sb = sec_off + si * 40
        nm = data[sb:sb + 8].rstrip(b"\x00").decode()
        vsz, sva, rsz, ro = struct.unpack_from("<IIII", data, sb + 8)
        if nm not in (".rdata", ".data"):
            continue
        j = data.find(struct.pack("<I", target), ro, ro + rsz)
        while j >= 0:
            res.append((nm, image_base + sva + (j - ro)))
            j = data.find(struct.pack("<I", target), j + 1, ro + rsz)
    return res

import bisect
def host_of(va):
    """宿主＝站前最近锚点中 func_range 包含站者（锚点回溯窗 12；cells.func_end_off 边界规则）"""
    off = img.va2off(va)
    k = bisect.bisect_right(img.anchors, off)
    for a in reversed(img.anchors[max(0, k - 12):k]):
        entry = img.off2va(a)
        try:
            e = img.func_end_off(entry)
        except Exception:
            continue
        if img.va2off(entry) <= off < e:
            return entry
    return None

def read_str(va, n=150):
    o = img.va2off(va)
    if o is None:
        return None
    s = data[o:o + n]
    z = s.find(b"\x00")
    return s[:z if z >= 0 else n].decode("latin1")

def rtti_name(vft):
    if img.va2off(vft - 4) is None:
        return None
    prev = struct.unpack_from("<I", data, img.va2off(vft - 4))[0]
    if img.va2off(prev) is None:
        return None
    sig, off, cd, ptd, pcd = struct.unpack_from("<5I", data, img.va2off(prev))
    if sig != 0 or img.va2off(ptd) is None:
        return None
    o = img.va2off(ptd + 8)
    nm = data[o:o + 300].split(b"\x00", 1)[0].decode("ascii", "replace")
    return nm if nm.startswith(".?A") else None

def last_pushes_before(va, n=3):
    """站点前最近 n 条 push（宿主体内线性）"""
    h = host_of(va)
    out = []
    for g in img.iter_func(h, 20000, detail=False):
        if g.address >= va:
            break
        if g.mnemonic == "push":
            out.append(g.op_str)
    return out[-n:]

def body_strings(h):
    """体内「mov ecx,名键→FUN_6f0909c0」名串与 PDB 路径串（机械提取）"""
    import re
    end = img.func_end_off(h)
    names, paths = [], []
    last_ecx = None
    for g in img.iter_func(h, 20000, detail=False):
        if g.address >= img.off2va(end):
            break
        if g.mnemonic == "mov" and g.op_str.startswith("ecx, 0x6f9"):
            last_ecx = int(g.op_str.split(", ")[1], 16)
        if g.mnemonic == "call" and "0x6f0909c0" in g.op_str and last_ecx:
            s = read_str(last_ecx, 60)
            if s:
                names.append((hex(g.address), s))
            last_ecx = None
        m = re.search(r"0x6f[89ab][0-9a-f]{5}", g.op_str)
        if g.mnemonic in ("push", "mov") and m:
            s = read_str(int(m.group(0), 16), 150)
            if s and ("BuildServer" in s or ".cpp" in s or ".h" in s):
                paths.append((hex(g.address), s))
    return names, paths

# ============ S1 包装两体 extent ============
out("")
out("== S1 注册包装两体 extent（批 h 事实① own-body join） ==")
e90 = img.func_end_off(0x6F0AC090)
ed0 = img.func_end_off(0x6F0AC0D0)
ok(e90 == img.va2off(0x6F0AC0C1) and e90 - img.va2off(0x6F0AC090) == 0x31,
   "S1 FUN_6f0ac090 体界 [0x6f0ac090,0x6f0ac0c1) 0x31B（批 h 事实① join·ret 0xc）")
ok(img.func_end_off(0x6F0AC0D0) - img.va2off(0x6F0AC0D0) == 0x31,
   "S1 FUN_6f0ac0d0 体界 0x31B（同构孪生·批 h/E-0177 五体定案 join）")

# ============ S2/S3 caller census ============
out("")
out("== S2 ac090(0x17 确认回发注册) caller census ==")
E90_SET = [0x6F29E8A8, 0x6F2B257B, 0x6F2B26FB, 0x6F2EBC30, 0x6F2EBD29, 0x6F2EBEB8,
           0x6F2EC099, 0x6F2EC239, 0x6F2EC3F0, 0x6F2ECAB5, 0x6F2F1329, 0x6F357324,
           0x6F37E768, 0x6F3808F3, 0x6F391A00, 0x6F391AF0]
got = sorted(e8(0x6F0AC090))
ok(got == sorted(E90_SET), "S2 ac090 E8 恰 16 站集合恒等（%s）" % ", ".join(hex(x) for x in got[:4]) + "…")
ok(e9(0x6F0AC090) == [], "S2 ac090 E9 尾跳＝0")
ok(imm32_fields(0x6F0AC090) == [], "S2 ac090 .text imm32 场＝0（非 vtable 槽）")
ok(datarefs(0x6F0AC090) == [], "S2 ac090 .rdata/.data dword 引用＝0")

out("")
out("== S3 ac0d0(0x18 取消回发注册) caller census ==")
ED0_SET = [0x6F29E8B8, 0x6F2B258B, 0x6F2B270B, 0x6F2EBD39, 0x6F2EBEC8, 0x6F2EC0A9,
           0x6F2EC249, 0x6F2EC400, 0x6F2ECAC5, 0x6F357310, 0x6F37E775, 0x6F3808E6]
got = sorted(e8(0x6F0AC0D0))
ok(got == sorted(ED0_SET), "S3 ac0d0 E8 恰 12 站集合恒等（%s）" % ", ".join(hex(x) for x in got[:4]) + "…")
ok(e9(0x6F0AC0D0) == [], "S3 ac0d0 E9 尾跳＝0")
ok(imm32_fields(0x6F0AC0D0) == [], "S3 ac0d0 .text imm32 场＝0")
ok(datarefs(0x6F0AC0D0) == [], "S3 ac0d0 .rdata/.data dword 引用＝0")

# ============ S4 宿主归属＋逐站压参机械解码 ============
out("")
out("== S4 宿主归属（28 站→16 宿主·extent 包含断言·三压参窗口 [p3=1,p2,p1=载荷码]） ==")
# (宿主, ac090 站, ac090 载荷 p1, ac0d0 站或 None, ac0d0 载荷 p1)
TABLE = [
    (0x6F29E790, 0x6F29E8A8, 0x17,    0x6F29E8B8, 0x18),
    (0x6F2B2480, 0x6F2B257B, 0x0A,    0x6F2B258B, 0x0B),
    (0x6F2B2600, 0x6F2B26FB, 0x08,    0x6F2B270B, 0x09),
    (0x6F2EBBD0, 0x6F2EBC30, 0x20,    None,       None),
    (0x6F2EBCD0, 0x6F2EBD29, 0x0A,    0x6F2EBD39, 0x0B),
    (0x6F2EBDA0, 0x6F2EBEB8, 0x1C,    0x6F2EBEC8, 0x1C),
    (0x6F2EC040, 0x6F2EC099, 0x05,    0x6F2EC0A9, 0x06),
    (0x6F2EC100, 0x6F2EC239, 0x06,    0x6F2EC249, 0x07),
    (0x6F2EC2B0, 0x6F2EC3F0, 0x05,    0x6F2EC400, 0x06),
    (0x6F2EC950, 0x6F2ECAB5, 0x02,    0x6F2ECAC5, 0x03),
    (0x6F2F1190, 0x6F2F1329, 0x21,    None,       None),
    (0x6F357250, 0x6F357324, 0xF0102, 0x6F357310, 0xF0101),
    (0x6F37E710, 0x6F37E768, 0x00,    0x6F37E775, 0x01),
    (0x6F380880, 0x6F3808F3, 0x01,    0x6F3808E6, 0x00),
    (0x6F3919C0, 0x6F391A00, 0x00,    None,       None),
    (0x6F391AB0, 0x6F391AF0, 0x00,    None,       None),
]
hosts = []
for h, s90, k90, sd0, kd0 in TABLE:
    hosts.append(h)
    hh = host_of(s90)
    ok(hh == h, "S4 st 0x%08x 宿主=0x%08x（锚点回溯·extent 包含）" % (s90, h))
    p = last_pushes_before(s90)
    ok(p[-1] == hex(k90) or int(p[-1], 16) == k90,
       "S4 st 0x%08x ac090 压参顶=p1 载荷 0x%x（机械解码=%s）" % (s90, k90, p[-1]))
    ok(p[-3] == "1", "S4 st 0x%08x ac090 p3 旗=1（注册路径·批 h 事实①旗∧handler→注册）" % s90)
    if sd0 is not None:
        hh = host_of(sd0)
        ok(hh == h, "S4 st 0x%08x 宿主=0x%08x（与 ac090 站同宿主）" % (sd0, h))
        p = last_pushes_before(sd0)
        ok(int(p[-1], 16) == kd0,
           "S4 st 0x%08x ac0d0 压参顶=p1 载荷 0x%x（机械解码=%s）" % (sd0, kd0, p[-1]))
        ok(p[-3] == "1", "S4 st 0x%08x ac0d0 p3 旗=1" % sd0)
ok(len(set(hosts)) == 16, "S4 宿主集恰 16（去重）")
ok(sorted(set(hosts)) == sorted(h for h, *_ in TABLE), "S4 宿主集=钉值表全集")
# 站覆盖守恒：census 站集=表站集
ok(sorted(s for _, s, _, _, _ in TABLE) == sorted(E90_SET), "S4 ac090 表站集=E8 census 站集")
ok(sorted(s for _, _, _, s, _ in TABLE if s) == sorted(ED0_SET), "S4 ac0d0 表站集=E8 census 站集")

# ============ S5 身份锚 ============
out("")
out("== S5 身份锚（按名建帧名串＋PDB 编译单元串＋RTTI vftable） ==")
PDB = "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\"
NAME_KEYS = [
    (0x6F29E790, "OptionsConfirmDialog"),
    (0x6F2B2480, "QuickReplayConfirmDialog"),
    (0x6F2B2600, "QuickReplayDialog"),
    (0x6F2EBBD0, "BattleNetConnectDialog"),
    (0x6F2EBCD0, "BattleNetCustomFilterDialog"),
    (0x6F2EBDA0, "BattleNetHelpDialog"),
    (0x6F2EC040, "BattleNetIconSelectDialog"),
    (0x6F2EC100, "BattleNetClanInviteDialog"),
    (0x6F2EC2B0, "BattleNetTeamInviteDialog"),
    (0x6F2EC950, "BattleNetScheduledGame"),
    (0x6F2F1190, "BattleNetPatchDialog"),
    (0x6F37E710, "AllianceDialog"),
    (0x6F380880, "GameResultDialog"),
    (0x6F3919C0, "SuspendDialog"),
    (0x6F391AB0, "UnresponsiveDialog"),
]
for h, nm in NAME_KEYS:
    names, _ = body_strings(h)
    ok(any(s == nm for _, s in names), "S5 0x%08x 按名建帧名串='%s'（机械提取=%s）" % (h, nm, names[:1]))
PDB_HOSTS = [
    (0x6F2EBDA0, "CBattleNetChatPanel.cpp"),
    (0x6F2EC100, "CBattleNetClanPane.cpp"),
    (0x6F2EC2B0, "CBattleNetTeamPanel.cpp"),
    (0x6F2EC950, "CBattleNetChatroom.cpp"),
    (0x6F2F1190, "CMainMenu.cpp"),
    (0x6F2B2480, "CMainMenu.cpp"),
    (0x6F2B2600, "CMainMenu.cpp"),
]
for h, unit in PDB_HOSTS:
    _, paths = body_strings(h)
    ok(any(p.endswith(unit) for _, p in paths), "S5 0x%08x PDB 编译单元=%s" % (h, unit))
ok(rtti_name(0x6F98F038) == ".?AVCAllianceMode@@",
   "S5 vft 0x6f98f038（0x6f37e710 ctor 内 [esi] 写站）RTTI=.?AVCAllianceMode@@")
ok(rtti_name(0x6F990D20) == ".?AVCGameOverMenu@@",
   "S5 vft 0x6f990d20（0x6f380880 ctor 内 [esi] 写站）RTTI=.?AVCGameOverMenu@@（e0089 勘误 join＝CGameOverMenu vt 终址）")
ok(body_strings(0x6F357250)[0] == [],
   "S5 0x6f357250 零按名建帧键（ScriptDialog 显示 UI 链 deep-body·e0278⑤ 域避让不深钻）")

# ============ S6 R470 候选对拍＋配对拓扑 ============
out("")
out("== S6 R470 候选对拍＋配对拓扑 ==")
R470 = [0x6F2B2480, 0x6F2B2600, 0x6F357250, 0x6F37E710, 0x6F3919C0]
ok(all(h in hosts for h in R470), "S6 R470 点名五宿主全部命中=%s" % [hex(h) for h in R470])
band = [h for h in hosts if 0x6F2EBB00 <= h < 0x6F2ED000]
ok(len(band) == 7, "S6 R470「0x6f2ebb90 带」＝0x6f2eb-0x6f2ec 带 7 宿主=%s" % [hex(h) for h in band])
pairs = {h: (k90, kd0) for h, _, k90, _, kd0 in TABLE if kd0 is not None}
only90 = [h for h, _, _, kd0, _ in TABLE if kd0 is None]
ok(len(pairs) == 12 and only90 == [0x6F2EBBD0, 0x6F2F1190, 0x6F3919C0, 0x6F391AB0],
   "S6 配对拓扑＝12 宿主确认/取消双注册＋4 宿主仅确认注册%s" % [hex(h) for h in only90])
ok(pairs[0x6F37E710] == (0x00, 0x01) and pairs[0x6F380880] == (0x01, 0x00),
   "S6 序镜像对＝CAllianceMode(0/1) vs CGameOverMenu(1/0)（载荷码互换·机器读数）")
ok(pairs[0x6F2EBDA0] == (0x1C, 0x1C), "S6 CBattleNetChatPanel 双注册同载荷 0x1c（观察者以 0x40120064/65 类别键区分非载荷）")
ok(pairs[0x6F357250] == (0xF0102, 0xF0101),
   "S6 ScriptDialog 显示 UI 链载荷=0xf0102/0xf0101（e0209 ScriptDialog evt 域 0xf0102..0xf010f join·e0278⑤ Dialog 显示 UI 链点名）")

out("")
out("== 收束 ==")
out("S1–S6 断言 %d 项全 PASS。ac090(0x17)/ac0d0(0x18) 注册包装 callers 簇＝28 站→16 宿主全归属，" % npass)
out("15 宿主按名建帧名串全定谳：OptionsConfirmDialog/QuickReplayConfirmDialog/QuickReplayDialog/")
out("BattleNetConnectDialog/CustomFilterDialog/HelpDialog/IconSelectDialog/ClanInviteDialog/")
out("TeamInviteDialog/ScheduledGame/PatchDialog/AllianceDialog/GameResultDialog/SuspendDialog/")
out("UnresponsiveDialog＋ScriptDialog 显示 UI 链（无名键·e0278⑤ 域窗）。")

summary = "\n".join(lines) + "\n"
Path(SUMMARY).write_text(summary, encoding="utf-8", newline="\n")
print("summary sha256 =", hashlib.sha256(summary.encode("utf-8")).hexdigest())
print("PASS", npass)
