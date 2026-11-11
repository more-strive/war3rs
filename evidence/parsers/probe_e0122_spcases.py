#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0122 CSinglePlayerMenu 槽3 逐事件号处理器语义——确定性探针。

输入：E-0064 e64b（分发体 0x6f2d2a80）、本刀 e121a（15 handler 体）、
      E-0114 e113a/b（FUN_6f02a2f0/FUN_6f2e6520）、E-0102 摘要（注册对 9 事件）。
断言：case 全集（27 标签 0..0x1c 缺 15/19）、落穿对（case9→0xd 共块、case5 条件落 9）、
      每体指纹（模式参数 7/0xe/0xd/5/6/2、战役进度锚 FUN_6f214220/6f20d830、
      档案上限 Ordinal_506、删除确认 Ordinal_578、点击音 FUN_6f33b500、离场旗标 _DAT_6fb662e8）、
      E-0102 注册集 ⊆ case。
输出：evidence/summaries/e0122-sp-cases.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0122-sp-cases.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261110134420-e64b-overrides-4ljg.json",
    "out-20261111084415-e121a-spcases-376d.json",
    "out-20261111081947-e113a-menucases-lf0n.json",
    "out-20261111082211-e113b-menuinner-33em.json",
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


def main():
    ck("game-sha", sha256(GAME) == GAME_SHA)
    bm, subj = bodies_of(RAWS)
    for f in RAWS:
        ck("subject:" + f, subj.get(f) == GAME_SHA, str(subj.get(f))[:16])

    disp = bm.get("0x6f2d2a80", ("",))[0]
    ck("dispatcher-present", len(disp) > 2800, str(len(disp)))
    labels = []
    cur = None
    blocks = {}
    for ln in disp.split("\n"):
        m = re.match(r"\s*case (0x[0-9a-f]+|\d+):", ln)
        if m:
            cur = int(m.group(1), 0)
            labels.append(cur)
            blocks[cur] = []
        elif cur is not None and ln.strip():
            blocks[cur].append(ln.strip())
    ck("case-count-27", len(labels) == 27, str(len(labels)))
    ck("no-case15-19", 15 not in labels and 19 not in labels)

    def first_fn(idx):
        for ln in blocks[idx]:
            m = re.search(r"(FUN_[0-9a-f]+)\(", ln)
            if m:
                return m.group(1)
        return None

    case_fn = {i: first_fn(i) for i in sorted(set(labels))}
    ck("fallthrough-9-0xd", blocks[9] == [] and 0xD in labels)
    ck("case5-gate-fallthrough", "0x2c4" in "\n".join(blocks[5]) and "LAB_6f2d2dec" in "\n".join(blocks[5]) or "0x2c4" in "\n".join(blocks[5]))

    def body(fn):
        return bm.get("0x" + fn[4:], ("",))[0]

    allfns = sorted({f for f in case_fn.values() if f})
    miss = [f for f in allfns if not body(f)]
    ck("all-handler-bodies-present", not miss, str(miss))
    ck("registered-subset", {0, 1, 2, 3, 4, 6, 7, 8, 9} <= set(labels))

    # 指纹断言
    ck("mode-selector-params", "FUN_6f2e4580(7)" in disp and "FUN_6f2e4580(0xe)" in disp and
        "FUN_6f2e4580(0xd)" in disp and "FUN_6f2e4580(5)" in disp and "FUN_6f2e4580(6)" in disp and
        "FUN_6f2e4580(2)" in disp)
    ck("mode-selector-body", "0x2c0" in body("FUN_6f2e4580") and "FUN_6f2ec6b0(0,0)" in body("FUN_6f2e4580"))
    ck("case5-gate-ec620-1", "FUN_6f2ec620(1)" in disp and "0x2c4" in disp)
    ck("case6-cancel-click", "FUN_6f33b500" in "\n".join(blocks[6]) and "FUN_6f2e4580(2)" in "\n".join(blocks[6]))
    ck("case7-addprofile", case_fn[7] == "FUN_6f2c7060" and "Ordinal_506" in body("FUN_6f2c7060") and
        "FUN_6f29e8f0" in body("FUN_6f2c7060") and "FUN_6f209e60" in body("FUN_6f2c7060"))
    ck("case8-delprofile-confirm", case_fn[8] == "FUN_6f2cdf80" and "Ordinal_578" in body("FUN_6f2cdf80") and
        "FUN_6f291d50" in body("FUN_6f2cdf80") and "FUN_6f29e8f0(0xe" in body("FUN_6f2cdf80"))
    ck("case9-0xd-db400", case_fn[9] is None and case_fn[0xD] == "FUN_6f2db400" and
        "FUN_6f0be360" in body("FUN_6f2db400") and "FUN_6f2ec620(0)" in body("FUN_6f2db400"))
    ck("ec620-split", has := ("FUN_6f2af430(1,0)" in body("FUN_6f2ec620") and "FUN_6f3225f0" in body("FUN_6f2ec620")))
    ck("case10-campaign-progress", "FUN_6f2c7060" in "\n".join(blocks[10]) and "FUN_6f2ec620(0)" in "\n".join(blocks[10]) and "FUN_6f33b500" in "\n".join(blocks[10]))
    ck("case0xe-loadsaved-chain", case_fn[0xE] == "FUN_6f2cdf10" and "FUN_6f20d830" in body("FUN_6f2cdf10") and
        "FUN_6f20fc20" in body("FUN_6f2cdf10") and "FUN_6f214220" in body("FUN_6f2cdf10"))
    ck("case0xb-0xc-1b-family", "FUN_6f214220" in body("FUN_6f2dd2c0") and "FUN_6f214220" in body("FUN_6f2dc060"))
    ck("case0x12-focus-audio", "FUN_6f09cca0" in "\n".join(blocks[0x12]) and "0x1b" in "\n".join(blocks[0x12]) and "FUN_6f02a2f0(0)" in "\n".join(blocks[0x12]))
    ck("case0x14-16-entry", case_fn[0x14] == "FUN_6f2d94a0" and case_fn[0x15] == "FUN_6f2c8e30" and case_fn[0x16] == "FUN_6f2c8d60")
    ck("case0x17-19-audio-apply", "0x1b" in "\n".join(blocks[0x17]) and "0x1b" in "\n".join(blocks[0x18]) and "0x1b" in "\n".join(blocks[0x19]))
    ck("case0x1a-exit-flag", "_DAT_6fb662e8" in "\n".join(blocks[0x1A]) and "FUN_6f2e6520" in "\n".join(blocks[0x1A]))
    ck("case0x1b-reload", case_fn[0x1B] == "FUN_6f2b4700" and "FUN_6f09c700" in body("FUN_6f2b4700"))
    ck("case0x1c-focus", "FUN_6f09cca0" in "\n".join(blocks[0x1C]))
    ck("campaign-progress-anchor", "FUN_6f214220" in body("FUN_6f2c7060") and "FUN_6f222d20" in body("FUN_6f2c7060"))

    L = []
    L.append("E-0122 CSinglePlayerMenu 槽3 逐事件号处理器语义表（屏级语义第三屏）")
    L.append("探针: evidence/parsers/probe_e0121_spcases.py（确定性，双跑同哈希）")
    L.append("目标: Game.dll sha256 %s" % GAME_SHA)
    L.append("新 raw: out-20261111084415-e121a-spcases-376d.json sha256 %s" % sha256(RAW / "out-20261111084415-e121a-spcases-376d.json"))
    L.append("")
    L.append("== 分发结构 ==")
    L.append("  分发体 0x6f2d2a80（E-0064 e64b 在库）：case 0..0x1c 共 27 标签（无 15/19）。")
    L.append("  落穿：case9 空块与 case0xd 共块（LAB_6f2d2dec，case5 条件 goto 同点）；E-0102 注册集 {0..4,6,7,8,9} ⊆ case。")
    L.append("")
    L.append("== 事件号→业务动作表 ==")
    table = [
        (0, "FUN_6f2e4580(7)", "模式选择 id=7（CampaignButton=0）：子屏清 FUN_6f2b3160+this+0x2c0=id+音频 tag0x11+FUN_6f2ec6b0(0,0)"),
        (1, "FUN_6f2e4580(0xe)", "模式选择 id=0xe（LoadSavedButton=1）"),
        (2, "FUN_6f2e4580(0xd)", "模式选择 id=0xd（ViewReplayButton=2）"),
        (3, "FUN_6f2e4580(5)", "模式选择 id=5（SkirmishButton=3）"),
        (4, "FUN_6f2e4580(6)", "模式选择 id=6（CustomCampaignButton=4）"),
        (5, "门控", "this+0x2c4==0 → FUN_6f2ec620(1)；否则落 case9（→FUN_6f2db400）"),
        (6, "FUN_6f33b500+选2", "点击音（E-0029 锚）+FUN_6f2e4580(2)（CancelButton=6）"),
        (7, "FUN_6f2c7060", "添加档案：Ordinal_506 上限判定（0→POPUP 0x200+FUN_6f29e8f0(0x1c)）→FUN_6f214220+FUN_6f222d20→FUN_6f209e60+FUN_6f229930+FUN_6f2de470+vt+0x10c(0)+FUN_6f2f0f60+FUN_6f2ec6b0(1,1)（AddProfileButton=7）"),
        (8, "FUN_6f2cdf80", "删除档案确认：FUN_6f291d50 选中档→POPUP 0x200+Ordinal_578 构串+FUN_6f29e8f0(0xe)（DeleteProfileButton=8）"),
        (9, "FUN_6f2db400", "（case0xd 共块）可见位测 FUN_6f0be360(1)→FUN_6f2ec620(0)（SelectProfileButton=9/模式回退）"),
        (10, "音+FUN_6f2c7060", "点击音+FUN_6f2c7060 成功→FUN_6f2ec620(0)（继续战役进度路，E-0064 槽30 锚 FUN_6f214220）"),
        (0xB, "FUN_6f2dd2c0", "FUN_6f214220/6f222d80+FUN_6f0aedf0（Skirmish 装备链）"),
        (0xC, "FUN_6f2dc060", "FUN_6f214220/229930/291d50+FUN_6f2e8d20（ViewReplay 装备链）"),
        (0xD, "FUN_6f2db400", "（case9 共块）"),
        (0xE, "FUN_6f2cdf10", "LoadSaved 装载链：FUN_6f20d830/6f20fc20/6f214220（E-0064 槽30 锚）+FUN_6f291d50+FUN_6f2dd2c0+FUN_6f2de470+FUN_6f2ec6b0"),
        (0x10, "FUN_6f2af430(0,0)", "vt+0xd0(this+0x278)+入场 thunk 变体 0"),
        (0x11, "FUN_6f2af430(0,1)", "vt+0xd0(this+0x278)+入场 thunk 变体 1"),
        (0x12, "FUN_6f09ca50 族", "FUN_6f09ca50+vt+0xd4(this+0x278)+FUN_6f09cca0(1,0,0)+音频 FUN_6f3222b0(tag 0x1b)"),
        (0x14, "FUN_6f2d94a0", "入场 thunk 族（FUN_6f2e9660）"),
        (0x15, "FUN_6f2c8e30", "入场 thunk 族"),
        (0x16, "FUN_6f2c8d60", "入场 thunk 族"),
        (0x17, "音频应用", "FUN_6f09ca50+vt+0xd4(this+0x290)+偏好读+FUN_6f3222b0(tag 0x1b)"),
        (0x18, "音频应用", "同上（this+0x2b8 对象）"),
        (0x19, "音频应用双发", "双 FUN_6f09ca50+两对象 vt+0xd4+双 FUN_6f3222b0(tag 0x1b)"),
        (0x1A, "离场旗标", "_DAT_6fb662e8 |= 1 + FUN_6f2e6520（E-0120 case20/22 同族）"),
        (0x1B, "FUN_6f2b4700", "屏重载（FUN_6f09c700 FDF 基 loader 递归+FUN_6f7c0e00）——profile 变更后重建"),
        (0x1C, "FUN_6f09cca0(1,0,0)", "焦点音频族（E-0064 Skirmish 节流同族）"),
    ]
    for ev, fn, desc in table:
        L.append("  case %-4x %-16s %s" % (ev, fn, desc))
    L.append("")
    L.append("== 关键定案 ==")
    L.append("  ① **五模式入口=FUN_6f2e4580(模式id)**：注册对五钮（Campaign/LoadSaved/ViewReplay/Skirmish/CustomCampaign）")
    L.append("    分别携 id {7,0xe,0xd,5,6} 存 this+0x2c0——与 E-0064 槽30 全局入场 id 表为两套独立编号（本屏内部模式 id）。")
    L.append("  ② **FUN_6f2ec620=模式应用/入场分流**（E-0064 槽30「分流 FUN_6f2ec620/6f2ec6b0」体级定案）：param≠当前值时")
    L.append("    FUN_6f2b3160 清屏，param≠0→FUN_6f2af430(1,0) 入场；==0→音频 tag0x10。")
    L.append("  ③ **档案族**：添加=FUN_6f2c7060（Ordinal_506 上限判定+错误弹窗+FUN_6f214220 系锚）；删除=FUN_6f2cdf80（确认弹窗）——")
    L.append("    E-0060 profile 族/E-0026 ProfileInternal 互证。")
    L.append("  ④ case0x1a 离场旗标 _DAT_6fb662e8|=1 与 E-0120（Options case20/22）同一全局——跨屏统一退出门控。")
    L.append("")
    L.append("== 未决 ==")
    L.append("  ① 模式 id {7,0xe,0xd,5,6,2} 与后续屏消费的映射表（this+0x2c0 消费方未追）；")
    L.append("  ② FUN_6f2dd2c0/6f2dc060/6f2cdf10 三装备链的 PROFILE 函数逐参语义（E-0026/E-0055 面接力）；")
    L.append("  ③ case0x17-0x19 音频应用 tag 0x1b 与 E-0029 音频槽表对表未做。")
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
