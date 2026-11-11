#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0114 CMainMenu 槽3 逐事件号处理器语义——确定性探针。

输入：E-0064 e64b（分发体 0x6f2d2410）、本刀 e113a（38 handler 体）、e113b（31 内层体）、
      E-0102 e102b（FUN_6f2d9110/FUN_6f30fa20 体）、E-0102 摘要（MainMenu 注册对表，9 事件）。
断言：分发体 case 全集（34 标签/落穿对）、每 case handler 体在库且指纹命中
      （切屏参数/BNET 串/Credits 串/LastReplay/relaunch exe/战役锚/偏好锚）、
      E-0102 注册事件集 ⊆ case 标签集、屏枚举对合（0→4/4→3/0x16→1 与 E-0064 屏表序一致）。
输出：evidence/summaries/e0114-menu-cases.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = SUM / "e0114-menu-cases.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261110134420-e64b-overrides-4ljg.json",
    "out-20261111081947-e113a-menucases-lf0n.json",
    "out-20261111082211-e113b-menuinner-33em.json",
    "out-20261111062446-e102b-fire-fn-y48k.json",
]
checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def sha256(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def bodies_of(files):
    m = {}
    subj = {}
    for f in files:
        d = json.loads((RAW / f).read_text(encoding="utf-8"))
        for r in d["results"]:
            try:
                inner = json.loads(r["result"]["content"][0]["text"])
            except Exception:
                continue
            s = inner.get("subject", {}).get("digest", {}).get("sha256")
            if s:
                subj[f] = s
            nr = inner.get("normalized_result")
            if isinstance(nr, dict) and nr.get("items"):
                for it in nr["items"]:
                    if it.get("pseudocode"):
                        m.setdefault(it["address"], (it["pseudocode"], it["status"]))
            elif isinstance(nr, str) and nr.strip():
                m.setdefault(r["call"]["args"].get("procedure"), (nr, "ok"))
    return m, subj


def parse_cases(disp):
    """case 标签序列 + 每 case 的调用/落穿结构。"""
    labels = []
    blocks = {}
    cur = None
    for ln in disp.split("\n"):
        m = re.match(r"\s*case (0x[0-9a-f]+|\d+):", ln)
        if m:
            cur = int(m.group(1), 0)
            labels.append(cur)
            blocks[cur] = []
        elif cur is not None and ln.strip():
            blocks[cur].append(ln.strip())
    return labels, blocks


def main():
    ck("game-sha", sha256(GAME) == GAME_SHA)
    bm, subj = bodies_of(RAWS)
    for f in RAWS:
        ck("subject:" + f, subj.get(f) == GAME_SHA, str(subj.get(f))[:16])

    disp = bm.get("0x6f2d2410", ("",))[0]
    ck("dispatcher-present", len(disp) > 3000, str(len(disp)))
    labels, blocks = parse_cases(disp)
    ck("case-count-34", len(labels) == 34, str(len(labels)))
    ck("case-range-0-0x21", sorted(set(labels)) == list(range(0x22)), str(sorted(set(labels))[:8]))

    # 落穿解析：case2→0x12（同块）；case0xf 条件落入 0x1a
    ck("fallthrough-2-0x12", 0x12 in labels and 2 in labels and blocks[2] == [])
    ck("fallthrough-0xf-0x1a", "0x4ac" in "\n".join(blocks[0xF]) and "FUN_6f2b46c0" in "\n".join(blocks[0x1A]))

    # 每 case 主 handler 提取（块内首个 FUN_ 调用）
    def first_fn(idx):
        for ln in blocks[idx]:
            m = re.search(r"(FUN_[0-9a-f]+)\(", ln)
            if m:
                return m.group(1)
        return None

    case_fn = {i: first_fn(i) for i in sorted(set(labels))}

    def body(fn):
        return bm.get("0x" + fn[4:], ("",))[0]

    # 全 handler 体在库
    allfns = sorted({f for f in case_fn.values() if f} | {"FUN_6f2dac00", "FUN_6f2e4470"})
    miss = [f for f in allfns if not body(f)]
    ck("all-handler-bodies-present", not miss, str(miss))

    # E-0102 注册事件集 ⊆ case 标签（MainMenu 8 助手对 + 直发事件 2）
    reg_events = {0, 1, 3, 4, 5, 12, 18, 19, 2}
    ck("registered-events-subset-cases", reg_events <= set(labels))

    # 指纹断言（语义标签与体内容绑定）
    def has(fn, s):
        return s in body(fn)

    ck("case0-switch-4", has("FUN_6f2e4470", "param_1") and "FUN_6f2e4470(4)" in disp)
    ck("case4-switch-3", "FUN_6f2e4470(3)" in disp)
    ck("case0x16-switch-1", "FUN_6f2e4470(1)" in disp and "DAT_6fb69028 = 2" in disp)
    ck("case1-bnet-init", has("FUN_6f2c8120", "BNET_CONNECT_INIT") and "WAR3.battle.net" in body("FUN_6f2c8120"))
    ck("case5-credits", has("FUN_6f2cdac0", "CreditsFile") and "Blizzard" in body("FUN_6f2cdac0"))
    ck("case8-lastreplay", has("FUN_6f2da7f0", "LastReplay.w3g"))
    ck("case6-testmap", has("FUN_6f2d8610", "OrcVsOrc.w3m"))
    ck("case0xc-exit-chain", has("FUN_6f057820", "FUN_6f057830") and has("FUN_6f057830", "FUN_6f1577e0"))
    ck("case0xd-exit-2nd", has("FUN_6f2dae80", "FUN_6f057820"))
    ck("case0x19-campaign-anchor", has("FUN_6f2e6520", "Error, framedef") and "FUN_6f209810" in body("FUN_6f2e6520") and "FUN_6f214220" in body("FUN_6f2e6520"))
    ck("case0x18-prefs", has("FUN_6f2f1560", "FUN_6f023e00") and "FUN_6f339d80" in body("FUN_6f2f1560"))
    ck("case0x12-2-realm-ok", has("FUN_6f2dac00", "FUN_6f0be360") and has("FUN_6f2dac00", "FUN_6f2ec560"))
    ck("case0x13-realm-cancel", has("FUN_6f2dabd0", "+ 0x14c") and has("FUN_6f2dabd0", "FUN_6f2ec560(0)"))
    ck("case0x21-relaunch", has("FUN_6f2ce350", "Warcraft III.exe") and has("FUN_6f2ce350", "Frozen Throne.exe"))
    ck("case0x1b-gateway-dl", has("FUN_6f2cc4d0", "BNET_CONNECT_DOWNLOAD") and "Battle.net Gateways" in body("FUN_6f2cc4d0"))
    ck("case0xe-audio-apply", "FUN_6f02a2f0(0)" in disp and "FUN_6f3222b0" in disp and "0x1a" in disp)
    ck("case0x19-realm-ini", "bnserver-WAR3.ini" in disp and "FUN_6f2b44a0" in disp)
    ck("case0x16-unreg", has("FUN_6f30fa20", "FUN_6f056e00") or "FUN_6f30fa20" in disp)
    ck("case7-render-family", has("FUN_6f2b2600", "FUN_6f0909c0") and "FUN_6f0bd750" in body("FUN_6f2b2600"))
    ck("case9-0xb-loader-recall", has("FUN_6f2b3030", "FUN_6f09c700") and has("FUN_6f2b2fd0", "FUN_6f09c700"))
    ck("case0x20-teardown", has("FUN_6f2cc8f0", "FUN_6f30fa20(0)") and "FUN_6f2efac0" in body("FUN_6f2cc8f0"))
    ck("case0x1e-gate", has("FUN_6f2cf190", "FUN_6f2e5e00(2)") and has("FUN_6f2cf190", "FUN_6f2e5e00(3)"))
    ck("case3-lan-chain", has("FUN_6f2d9110", "FUN_6f2b3110"))

    # 屏枚举对合（E-0064 屏表序：0 Title/1 Loading/2 MainMenu/3 Options/4 SinglePlayer...）
    screens = ["Title", "Loading", "MainMenuFrame", "OptionsMenu", "SinglePlayerMenu"]
    vt = (ROOT / "evidence" / "summaries" / "e0064-screen-vtables.txt").read_text(encoding="utf-8")
    for idx, name in enumerate(screens):
        ck("screen-enum:%d-%s" % (idx, name), ("%d %s" % (idx, name)) in vt)

    L = []
    L.append("E-0114 CMainMenu 槽3 逐事件号处理器语义表（屏级语义首屏）")
    L.append("探针: evidence/parsers/probe_e0113_menucases.py（确定性，双跑同哈希）")
    L.append("目标: Game.dll sha256 %s" % GAME_SHA)
    for f in ["out-20261111081947-e113a-menucases-lf0n.json", "out-20261111082211-e113b-menuinner-33em.json"]:
        L.append("新 raw: %s sha256 %s" % (f, sha256(RAW / f)))
    L.append("")
    L.append("== 分发结构 ==")
    L.append("  分发体 0x6f2d2410（E-0064 e64b 在库）：case 0..0x21 共 34 标签；")
    L.append("  落穿对：case2→case0x12（空块直落）；case0xf 条件落入 case0x1a（this+0x4ac==0 时）。")
    L.append("  E-0102 注册事件集 {0,1,2,3,4,5,12(0xc),18(0x12),19(0x13)} ⊆ case 标签（断言过）——")
    L.append("  其余 case 由非控件通道驱动（子帧/系统/事件链）。")
    L.append("")
    L.append("== 事件号→业务动作表 ==")
    table = [
        (0, "FUN_6f2e4470(4)", "切屏→屏4 SinglePlayerMenu（SinglePlayerButton 注册对 0）"),
        (1, "FUN_6f2c8120", "Battle.net 连接初始化（串 BNET_CONNECT_INIT/%s.WAR3.battle.net;%s）（BattleNetButton 1）"),
        (2, "FUN_6f2dac00", "落穿→0x12（RealmSelectOK 同处理；直发事件 2 同 handler）"),
        (3, "FUN_6f2d9110", "LAN 链：FUN_6f2b3110 + 注册/注销 thunk（FUN_6f30e610/30eda0）+激发后继事件（LocalAreaNetworkButton 3）"),
        (4, "FUN_6f2e4470(3)", "切屏→屏3 OptionsMenu（OptionsButton 4）"),
        (5, "FUN_6f2cdac0", "Credits 屏（串 CreditsFile/Blizzard，POPUP 族）（CreditsButton 5）"),
        (6, "FUN_6f2d8610", "测试地图 POPUP（串 Maps\\Test\\OrcVsOrc.w3m；无注册控制来源=内测/隐藏入口）"),
        (7, "FUN_6f2b2600", "子屏递归+渲染族操作（FUN_6f0909c0/6f0bd750/6f0a6exx——Logo/动画面候选）"),
        (8, "FUN_6f2da7f0", "观看最后录像（串 Replay\\LastReplay.w3g）"),
        (9, "FUN_6f2da7b0", "→FUN_6f2b3030（FUN_6f09c700 FDF 基 loader 递归=屏重载族）"),
        (10, "FUN_6f2da7d0", "→FUN_6f2b2fd0 + this+0x358=1 + FUN_6f2edc20（退场门控族）"),
        (0xB, "FUN_6f2da7c0", "→FUN_6f2b2fd0（同上族）"),
        (0xC, "FUN_6f057820", "退出链（→FUN_6f057830→FUN_6f1577e0/6f157840/6f1584xx 系统族）（ExitButton 12）"),
        (0xD, "FUN_6f2dae80", "→FUN_6f057820（退出链第二入口）"),
        (0xE, "内联块", "realm 确认链：FUN_6f2c6450()=1 + FUN_6f09ca50(0,0) + vt+0xd4(this+0x220) + 偏好读 FUN_6f02a2f0(0) + FUN_6f3222b0(…,0x1a)（音频参数应用族）"),
        (0xF, "FUN_6f2e5ae0", "FUN_6f2e5ae0(this+0x4b4-1) + vt+0xd0(this+0x220)；this+0x4ac 门不满足时落穿 0x1a"),
        (0x10, "FUN_6f2af360(0)", "入场 thunk 族（FUN_6f2e9660）+FUN_6f2af220(1)（this+0x4ac==0 时 return）"),
        (0x11, "FUN_6f2f1000", "Ordinal_578 构串+FUN_6f2c10a0（文本/布局族）"),
        (0x12, "FUN_6f2dac00", "RealmSelectOK（事件 18）：可见位测 FUN_6f0be360(1)→FUN_6f2c1a00→FUN_6f2ec560(1)（realm 模式进入）"),
        (0x13, "FUN_6f2dabd0", "RealmSelectCancel（事件 19）：vt+0x14c(this+0x248)(this+0x4c0,1) 卸载 + FUN_6f2ec560(0)（realm 模式退出）"),
        (0x14, "FUN_6f2cbb40(param_1)", "透传"),
        (0x15, "FUN_6f2d3c80", "注销族（FUN_6f30f960/30fa20/30eda0+FUN_6f7c0e00）"),
        (0x16, "FUN_6f30fa20+切屏1", "事件卸载（FUN_6f30fa20→6f3130a0→6f056e00）+DAT_6fb69028=2+切屏→屏1 CLoading（开始游戏装载路）"),
        (0x17, "FUN_6f2af170", "vt+0xd0(this+0x21c)+入场族（FUN_6f2af220/6f2af360/6f2e9660）"),
        (0x18, "FUN_6f2f1560", "偏好应用路：CPreferencesWar3 单例（FUN_6f023e00/6f023ed0）+声卡/驱动判定 FUN_6f339d80 + vt+0xd4(this+0x21c) + 音频应用 FUN_6f3222b0(…,0x1a)"),
        (0x19, "FUN_6f2b46c0+内联", "this+0x250 门：==0xf → Battle.net Gateways 对话框链（FUN_6f2e2fc0+FUN_6f2c07c0+FUN_6f2e64c0 delete 临时+FUN_6f2b44a0(bnserver-WAR3.ini)）；!=1 → 战役 framedef 装载 FUN_6f2e6520（战役锚 FUN_6f209810/6f214220+framedef missing 报错串）；尾 FUN_6f30ecd0"),
        (0x1A, "FUN_6f2b46c0", "（case 0xf 落入点）"),
        (0x1B, "FUN_6f2cc4d0", "Battle.net Gateways 下载/选择对话框（串 BNET_CONNECT_DOWNLOAD）"),
        (0x1C, "FUN_6f2cc960", "switch(8)+注销+FUN_6f2b46c0+切屏族（屏 8 路=LocalMultiplayerJoin 候选）"),
        (0x1D, "FUN_6f2dd8d0", "→FUN_6f2e8840"),
        (0x1E, "FUN_6f2cf190", "param+0x1c 门：==1→FUN_6f2e5e00(2)；否则 FUN_6f2e5e00(3)+FUN_6f2e5df0(v)——分级门控候选（teen 面，F-LOADSRC 互证沿）"),
        (0x1F, "FUN_6f2cee20", "switch(0xf) 重型退场+切屏族（FUN_6f2b2c80/2e00/2b46c0/2c07c0/2e4470/30d6f0/30fa20）"),
        (0x20, "FUN_6f2cc8f0", "重型取消/退场（FUN_6f30fa20(0)×4 注销+FUN_6f2c07c0+FUN_6f2efac0(unbind)+FUN_6f30d6f0+FUN_6f2b2e00+FUN_6f2b46c0；E-0064 槽21 取消分流命名）"),
        (0x21, "FUN_6f2ce350", "资料片 relaunch（串 Warcraft III.exe/Frozen Throne.exe/War3Patch_low|med.mpq；matrix 行锚）"),
    ]
    for ev, fn, desc in table:
        L.append("  case %-4x %-22s %s" % (ev, fn, desc))
    L.append("")
    L.append("== 屏枚举对合 ==")
    L.append("  E-0064 屏表序（0..4）：Title/Loading/MainMenuFrame/OptionsMenu/SinglePlayerMenu")
    L.append("  切屏参数对合：case0→4(SinglePlayer)、case4→3(Options)、case0x16→1(Loading)、case0x1c switch(8)(LMJoin 候选)——按钮↔目标屏交叉自证")
    L.append("")
    L.append("== 未决 ==")
    L.append("  ① case7/9/0xb/10 的内层（FUN_6f2b2600/6f2b3030/6f2b2fd0）业务名待子屏/动画面互证；")
    L.append("  ② case0x1e 分级门控候选（FUN_6f2e5e00(2/3)）与 F-LOADSRC teen 分支对表未做；")
    L.append("  ③ case3 LAN 链终态（FUN_6f2b3110/事件 0xe 终点）未追；")
    L.append("  ④ E-0102 未决①（FUN_6f0b26f0/6f0b37d0 键首参形态）与 case 链无交集，沿留；")
    L.append("  ⑤ 非 0x40090064 通道 case（6..0xb/0xd..0x21 大半）的触发源遍历未做（子帧/系统事件）。")
    L.append("")
    L.append("== 断言 %d/%d PASS ==" % (sum(1 for c in checks if c[0]), len(checks)))
    for ok, name, det in checks:
        if not ok:
            L.append("  FAIL %s (%s)" % (name, det))
    txt = "\n".join(L) + "\n"
    OUT.write_bytes(txt.encode("utf-8"))
    print("checks %d/%d" % (sum(1 for c in checks if c[0]), len(checks)))
    for ok, name, det in checks:
        if not ok:
            print("FAIL", name, det)
    print("out:", OUT, sha256(OUT)[:16])
    return 1 if any(not c[0] for c in checks) else 0


if __name__ == "__main__":
    sys.exit(main())
