#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0123 对战与战役四屏槽3 逐事件号处理器语义——确定性探针。

输入：E-0064 e64a/e64b（四屏分发体）、本刀 e123a（47 体）、E-0114/0120/0122 系列语料（交叉 handler）。
断言：四屏 case 标签集精确匹配、注册集⊆case（E-0102）、强指纹（模式/难度/旗标/音频 tag/
      战役场景串/地图图标串/TutorialCleared/DAT_6fb69028 游戏模式全局三值）。
输出：evidence/summaries/e0123-four-screens.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0123-four-screens.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261110134412-e64a-overrides-nrdw.json",
    "out-20261110134420-e64b-overrides-4ljg.json",
    "out-20261111085435-e123a-fourscreens-cuee.json",
    "out-20261111081947-e113a-menucases-lf0n.json",
    "out-20261111082211-e113b-menuinner-33em.json",
    "out-20261111084415-e121a-spcases-376d.json",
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

    SCREENS = {
        "Skirmish": ("0x6f2d2ec0", {9, 10, 11, 12}, list(range(15))),
        "Campaign": ("0x6f2d1770", {0}, [0, 1, 2, 8, 0xE, 0xF, 0x10, 0x11, 0x13, 0x14, 0x15]),
        "CustomCampaign": ("0x6f2d19e0", {0, 1}, list(range(10))),
        "LMCreate": ("0x6f2d1f40", {0, 1, 2, 3}, list(range(15))),
    }
    disp_text = {}
    for name, (s3, reg, expect) in SCREENS.items():
        disp = bm.get(s3, ("",))[0]
        ck("disp:" + name, len(disp) > 1100, str(len(disp)))
        labels, blocks = parse_cases(disp)
        ck("cases:%s" % name, sorted(set(labels)) == sorted(expect), str(sorted(set(labels))))
        ck("reg:%s" % name, reg <= set(labels), str(sorted(reg)))
        txt = "\n".join("\n".join(b) for b in blocks.values())
        disp_text[name] = (disp, blocks, txt)

    def body(fn):
        return bm.get("0x" + fn[4:], ("",))[0]

    # Skirmish 指纹
    d, b, t = disp_text["Skirmish"]
    ck("sk-exit-flag", "_DAT_6fb662e8" in chr(10).join(b[1]) and "FUN_6f29b820" in chr(10).join(b[1]) and "FUN_6f09cca0" in chr(10).join(b[1]))
    ck("sk-case3-exit", "_DAT_6fb662e8" in "\n".join(b[3]) and "FUN_6f2e6520" in "\n".join(b[3]) and "FUN_6f30ecd0" in "\n".join(b[3]))
    ck("sk-advopt-mapinfo", "FUN_6f2c7160" in "\n".join(b[9]) and "FUN_6f2d9540" in "\n".join(b[10]))
    ck("sk-play", "FUN_6f2da110" in "\n".join(b[0xB]))
    ck("sk-cancel", "FUN_6f2c8cd0" in "\n".join(b[0xC]))
    ck("sk-audio-tags", "uVar1 = 1" in t and "uVar1 = 6" in t)

    # Campaign 指纹
    d, b, t = disp_text["Campaign"]
    ck("cp-tutorial-cleared", "FUN_6f22bcf0" in "\n".join(b[1]) and "TutorialCleared" in body("FUN_6f22bcf0"))
    ck("cp-difficulty-1-3-4", "FUN_6f2afa40" in "\n".join(b[8]) and "FUN_6f2a2010(0x104)" in "\n".join(b[8]) and "FUN_6f2ec4e0" in "\n".join(b[8]))
    ck("cp-ce650-scenario", "FUN_6f2ce650" in "\n".join(b[0x13]))
    ck("cp-ce650-strings", body("FUN_6f2ce650") is not None and "Mission%d" in body("FUN_6f2ce650") and "OpenCinematic" in body("FUN_6f2ce650"))
    ck("cp-case10-mode7", "DAT_6fb69028 = 7" in "\n".join(b[0x10]) and "FUN_6f30fa20" in "\n".join(b[0x10]))
    ck("cp-fullflag", "| 0xffff" in "\n".join(b[0x10]) and "| 0xffff" in "\n".join(b[0x14]))
    ck("cp-case0-gate", "0x40c" in "\n".join(b[0]) and "DAT_6fbe5388" in "\n".join(b[0]))
    ck("cp-case15-tutorial-switch", "DAT_6fbe5388" in "\n".join(b[0x15]) and "FUN_6f2e4170" in "\n".join(b[0x15]))

    # CustomCampaign 指纹
    d, b, t = disp_text["CustomCampaign"]
    ck("cc-case0-ok-load", "FUN_6f2d9fd0" in "\n".join(b[0]) and "FUN_6f214220" in body("FUN_6f2d9fd0"))
    ck("cc-case4-cancel", "FUN_6f2d3aa0" in "\n".join(b[4]) and "FUN_6f30fa20" in body("FUN_6f2d3aa0"))
    ck("cc-case2-maplist", "FUN_6f2db540" in "\n".join(b[2]) and "Icon-Map-Blizzard.blp" in body("FUN_6f2db540") and "Icon-Map-Authenticated.blp" in body("FUN_6f2db540"))
    ck("cc-case5-mode4", "DAT_6fb69028 = 4" in "\n".join(b[5]) and "FUN_6f30fa20" in "\n".join(b[5]) and "| 1" in "\n".join(b[5]))
    ck("cc-case9-exit", "FUN_6f2e6520" in "\n".join(b[9]) and "_DAT_6fb662e8" in "\n".join(b[9]))

    # LMCreate 指纹
    d, b, t = disp_text["LMCreate"]
    ck("lm-case0-play", "FUN_6f2cd000" in "\n".join(b[0]) and "FUN_6f023e00" in body("FUN_6f2cd000"))
    ck("lm-case1-cancel", "FUN_6f2e42f0(8)" in disp)
    ck("lm-case6-cancelpopup", "FUN_6f2d4040" in "\n".join(b[6]) and "FUN_6f30fa20" in body("FUN_6f2d4040"))
    ck("lm-case0xd-flag", "FUN_6f7c0e00(1)" in "\n".join(b[0xD]) and "_DAT_6fb662e8" in "\n".join(b[0xD]))
    ck("lm-af5f0-pair", "FUN_6f2af5f0(1)" in "\n".join(b[0xC]) and "FUN_6f2af5f0(0)" in "\n".join(b[0xE]))

    # 跨屏全局
    ck("mode-global-3-values", "DAT_6fb69028 = 2" in bm["0x6f2d2410"][0] and "DAT_6fb69028 = 7" in disp_text["Campaign"][2] and "DAT_6fb69028 = 4" in disp_text["CustomCampaign"][2])
    ck("exit-flag-cross-screen", all("_DAT_6fb662e8" in bm[s][0] for s in ("0x6f2d2ec0", "0x6f2d1770", "0x6f2d19e0", "0x6f2d1f40")))

    L = []
    L.append("E-0123 对战与战役四屏槽3 逐事件号处理器语义表（屏级语义第四~七屏批量）")
    L.append("探针: evidence/parsers/probe_e0123_fourscreens.py（确定性，双跑同哈希）")
    L.append("目标: Game.dll sha256 %s" % GAME_SHA)
    L.append("新 raw: out-20261111085435-e123a-fourscreens-cuee.json sha256 %s" % sha256(RAW / "out-20261111085435-e123a-fourscreens-cuee.json"))
    L.append("")
    L.append("== 跨屏定案 ==")
    L.append("  ① **DAT_6fb69028=游戏模式全局**，三写点三值：MainMenu case0x16=2 / Campaign case0x10=7 / CustomCampaign case5=4")
    L.append("    （配对切屏/装载准备；消费方=装载路，沿下一刀）")
    L.append("  ② **离场旗标 _DAT_6fb662e8 分档**：|=1 轻退场（Skirmish1/LMCreate7,0xd/CustomCampaign6,9/LMCreate10/Campaign——配对 FUN_6f2e6520 或 FUN_6f09cca0）")
    L.append("    vs |=0xffff 全清（Campaign case0x10/0x14——配对 DAT_6fb69028=7 装载准备）；四屏分发体全携带（断言过）。")
    L.append("  ③ **Campaign 难度分支**（case8）：this+0x3f4→+0x48 ∈ {1→FUN_6f2afa40, 3→FUN_6f2a2010(0x104)+6f2a1ec0+6f2a2130, 4→FUN_6f2ec4e0}。")
    L.append("  ④ **TutorialCleared**：Campaign case1 param+0x10==1 → FUN_6f214220(1)+FUN_6f209810+FUN_6f22bcf0(1)（串 TutorialCleared 写入）+FUN_6f2ec4b0；")
    L.append("    case0/case15 以 DAT_6fbe5388（教程/战役旗）分流切屏参数。")
    L.append("  ⑤ **战役场景装载** FUN_6f2ce650（6768B，串 Mission%d/OpenCinematic/Background/BackgroundFogStyle）；")
    L.append("    **地图图标族** FUN_6f2db540（6273B，串 Icon-Map-Blizzard/Authenticated.blp——地图认证状态图标）。")
    L.append("")
    L.append("== Skirmish（0x6f2d2ec0，15 case；注册 AdvOpt=9/MapInfo=10/Play=11/Cancel=12）==")
    sk = [
        (0, "vt+0xd0+FUN_6f2af1c0", "入场 thunk 族"),
        (1, "|1+FUN_6f29b820+焦点音频", "轻退场+重建（E-0064 case1 退场序描述对合）"),
        (2, "vt+0xd4+音频 tag1", "音频应用"),
        (3, "|1+FUN_6f2e6520+FUN_6f30ecd0", "退场路（this+0x9c!=1 门控 FUN_6f2e6520）"),
        (4, "FUN_6f09ca50+vt+0xd4+音频 tag6", "音频应用（this+0x10e 对象）"),
        (5, "FUN_6f2af6d0(1)", "入场 thunk 变体"),
        (6, "FUN_6f7c0e00(1)+|1", "控制集操作+轻退场"),
        (7, "vt+0xd0(this+0x10f)+FUN_6f2af6d0(0)", "入场 thunk 变体"),
        (8, "FUN_6f2d9970", "（499B）"),
        (9, "FUN_6f2c7160", "AdvancedOptions（76B 轻量，切高级选项子页族）"),
        (10, "FUN_6f2d9540", "MapInfo（76B 轻量，地图信息族）"),
        (11, "FUN_6f2da110", "Play=开始游戏（弹窗+装备链 1153B——地图/装载确认路）（PlayButton=11）"),
        (12, "FUN_6f2c8cd0", "Cancel（249B）（CancelButton=12）"),
        (13, "FUN_6f2cc4b0(param_1)", "透传"),
        (14, "FUN_6f2d4200(param_1)", "透传"),
    ]
    for ev, fn, desc in sk:
        L.append("  case %-4x %-28s %s" % (ev, fn, desc))
    L.append("")
    L.append("== Campaign（0x6f2d1770，11 case；注册 Back=0）==")
    cp = [
        (0, "0x40c/教程旗分叉", "FUN_6f2ec5e0 / FUN_6f2ebb80（装载分叉）"),
        (1, "教程完成", "param+0x10==1 → FUN_6f214220(1)+FUN_6f209810+FUN_6f22bcf0(1)（TutorialCleared）+FUN_6f2ec4b0"),
        (2, "FUN_6f2d62a0", "点击音+弹窗+装备链+FUN_6f771125"),
        (8, "难度分支", "FUN_6f339cc0==0 → this+0x3f4→+0x48 {1→FUN_6f2afa40, 3→FUN_6f2a2010(0x104)+6f2a1ec0(0x104)+6f2a2130, 4→FUN_6f2ec4e0}；else 音频 tag8"),
        (0xE, "FUN_6f2cb1e0(param_1)", "透传（Options case3 同族 FUN_6f2cb500 对照）"),
        (0xF, "FUN_6f2d39b0", "弹窗+注销+注册（647B，case0x10 的 FUN_6f2d3aa0 孪生）"),
        (0x10, "装载准备", "FUN_6f30fa20 卸载+this+0x174=1+FUN_6f7c0c20(0)+FUN_6f09dd80+|0xffff+DAT_6fb69028=7"),
        (0x11, "FUN_6f2b4b50(this+0x3d8)", "战役对象操作"),
        (0x13, "FUN_6f2ce650", "战役场景装载（6768B Mission%d/OpenCinematic）==0 门；else 音频 tag0x13"),
        (0x14, "|0xffff", "全清旗标"),
        (0x15, "FUN_6f2e4170(4/6)", "切屏参数=（教程旗!=0）*2+4"),
    ]
    for ev, fn, desc in cp:
        L.append("  case %-4x %-24s %s" % (ev, fn, desc))
    L.append("")
    L.append("== CustomCampaign（0x6f2d19e0，10 case；注册 OK=0/Cancel=1）==")
    cc = [
        (0, "FUN_6f2d9fd0", "OK=自定义战役列表装载（弹窗+装备链 1153B，FUN_6f214220 系）（OKButton=0）"),
        (1, "FUN_6f1cb4e0+音频 tag4", "FUN_6f2e41c0(4)（CancelButton=1）"),
        (2, "FUN_6f2db540", "地图选择列表（6273B，Icon-Map-Blizzard/Authenticated.blp 认证图标）"),
        (3, "FUN_6f2cb500(param_1)", "透传（Campaign case0xe FUN_6f2cb1e0 孪生）"),
        (4, "FUN_6f2d3aa0", "弹窗+注销+注册（647B）（Cancel 处理）"),
        (5, "装载准备", "FUN_6f30fa20 卸载+this[0x6d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+|1+DAT_6fb69028=4"),
        (6, "|1+焦点音频", "FUN_6f09cca0(1,0,0)"),
        (7, "FUN_6f2af050", "入场 thunk"),
        (8, "音频 tag6", "vt+0xd4+FUN_6f3222b0(tag 6)"),
        (9, "|1+FUN_6f2e6520", "退场路"),
    ]
    for ev, fn, desc in cc:
        L.append("  case %-4x %-24s %s" % (ev, fn, desc))
    L.append("")
    L.append("== LMCreate（0x6f2d1f40，15 case；注册 Play=0/Cancel=1/AdvOpt=2/MapInfo=3）==")
    lm = [
        (0, "FUN_6f2cd000", "Play=创建游戏主路（2178B：弹窗+注册 thunk+偏好）（PlayButton=0）"),
        (1, "FUN_6f2e42f0(8)", "Cancel 路（音频应用 tag8 族 474B）（CancelButton=1）"),
        (2, "FUN_6f2c7150", "AdvancedOptions（76B 轻量）（AdvOpt=2）"),
        (3, "FUN_6f2d9530", "MapInfo（76B 轻量）（MapInfo=3）"),
        (4, "FUN_6f2e6440", "弹窗（219B）"),
        (5, "FUN_6f2dbcc0", "（222B）"),
        (6, "FUN_6f2d4040", "弹窗+注销（525B，Cancel 弹窗族）"),
        (7, "|1+FUN_6f29b820+焦点音频", "轻退场+重建（同 Skirmish case1）"),
        (8, "FUN_6f2af0e0", "入场 thunk"),
        (9, "音频 tag7", "vt+0xd4+FUN_6f3222b0(tag 7)"),
        (10, "|1+FUN_6f2e6520", "退场路"),
        (11, "FUN_6f09ca50+音频 tag0xd", "vt+0xd4(this+0x83 对象)"),
        (12, "FUN_6f2af5f0(1)", "入场 thunk 变体 1"),
        (13, "FUN_6f7c0e00(1)+|1", "控制集操作+轻退场"),
        (14, "vt+0xd0(this+0x84)+FUN_6f2af5f0(0)", "入场 thunk 变体 0"),
    ]
    for ev, fn, desc in lm:
        L.append("  case %-4x %-24s %s" % (ev, fn, desc))
    L.append("")
    L.append("== 未决 ==")
    L.append("  ① DAT_6fb69028 与 _DAT_6fb662e8 的消费方（装载路读点）未追——跨屏退出门控全图待绘；")
    L.append("  ② Campaign 难度枚举 {1,3,4} 的业务名（normal/hard/…）与 FUN_6f2afa40/6f2ec4e0 分支差异未逐句；")
    L.append("  ③ FUN_6f2ce650 6768B 战役场景装载体（Mission%d 循环/OpenCinematic 触发）未逐段；")
    L.append("  ④ 地图图标族 FUN_6f2db540 的认证状态判定逻辑未逐句；")
    L.append("  ⑤ 76B 轻量体（FUN_6f2c7150/6f2d9530/6f2c7160/6f2d9540）的委托目标未展开。")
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
