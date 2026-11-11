#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0120 COptionsMenu 槽3 逐事件号处理器语义——确定性探针。

输入：E-0064 e64a（分发体 0x6f296850）、本刀 e116a（19 handler 体）、e116b（6 内层体）、
      E-0102 摘要（OptionsMenu 注册对：Gameplay=0/Video=1/Sound=2/OK=3/Cancel=4+0x400c0064 直发 6/8/0xb）。
断言：分发体 case 全集（24 标签）、每 case handler 体在库且指纹命中（tab 三切换器收敛
      FUN_6f29cb60、OK=写偏好+音频应用/Cancel=重读偏好刷新 UI 反转定案、设备枚举族
      FUN_6f023310、离场旗标 _DAT_6fb662e8、音频应用 tag 0x14）、E-0102 注册事件集 ⊆ case。
输出：evidence/summaries/e0120-opt-cases.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0120-opt-cases.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261110134412-e64a-overrides-nrdw.json",
    "out-20261111083241-e116a-optcases-4rzi.json",
    "out-20261111083308-e116b-optinner-h5t4.json",
    "out-20261111062446-e102b-fire-fn-y48k.json",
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

    disp = bm.get("0x6f296850", ("",))[0]
    ck("dispatcher-present", len(disp) > 2200, str(len(disp)))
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
    ck("case-count-24", len(labels) == 24, str(len(labels)))
    ck("case-set", sorted(set(labels)) == [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24])
    ck("no-case5", 5 not in labels)

    def first_fn(idx):
        for ln in blocks[idx]:
            m = re.search(r"(FUN_[0-9a-f]+)\(", ln)
            if m:
                return m.group(1)
        return None

    case_fn = {i: first_fn(i) for i in sorted(set(labels))}
    ck("case16-empty-fallthrough-17", blocks[16] == [] and case_fn[17] == "FUN_6f7c0e00")
    ck("case20-exit-flag", "_DAT_6fb662e8" in "\n".join(blocks[20]) and "| 1" in "\n".join(blocks[20]))
    ck("case22-exit-flag-campaign", "_DAT_6fb662e8" in "\n".join(blocks[22]) and "FUN_6f2e6520" in "\n".join(blocks[22]))

    def body(fn):
        return bm.get("0x" + fn[4:], ("",))[0]

    allfns = sorted({f for f in case_fn.values() if f})
    miss = [f for f in allfns if not body(f)]
    ck("all-handler-bodies-present", not miss, str(miss))

    # 注册事件集 ⊆ case（E-0102：Gameplay=0/Video=1/Sound=2/OK=3/Cancel=4 + 0x400c0064 直发 6/8/0xb）
    ck("registered-subset", {0, 1, 2, 3, 4, 6, 8, 11} <= set(labels))

    # 指纹断言
    ck("tab3-collapse", body("FUN_6f296cf0").count("FUN_6f29cb60") >= 1 and
        body("FUN_6f298870").count("FUN_6f29cb60") >= 1 and
        body("FUN_6f299420").count("FUN_6f29cb60") >= 1)
    ck("tab-core", has := ("FUN_6f02a2f0" in body("FUN_6f29cb60") and "FUN_6f3225f0" in body("FUN_6f29cb60")))
    ck("case0-gameplay-tab", case_fn[0] == "FUN_6f296cf0")
    ck("case1-video-tab", case_fn[1] == "FUN_6f299420")
    ck("case2-sound-tab", case_fn[2] == "FUN_6f298870")
    ck("case3-ok-apply", case_fn[3] == "FUN_6f2982c0" and "FUN_6f29b260" in body("FUN_6f2982c0") and "FUN_6f29b6b0" in body("FUN_6f2982c0"))
    ck("case4-cancel-reread", case_fn[4] == "FUN_6f295c20" and "FUN_6f023ed0" in body("FUN_6f295c20") and "FUN_6f023e00" in body("FUN_6f295c20"))
    ck("ok-cancel-inversion", len(body("FUN_6f2982c0")) < len(body("FUN_6f295c20")) // 4)
    devfam = ["FUN_6f298240", "FUN_6f2986a0", "FUN_6f295bf0"]
    ck("c0064-dev-family", all("FUN_6f023310" in body(f) and "FUN_6f023e00" in body(f) and "FUN_6f0be360" in body(f) for f in devfam))
    ck("case6-8-11-map", case_fn[6] == "FUN_6f298240" and case_fn[8] == "FUN_6f2986a0" and case_fn[11] == "FUN_6f295bf0")
    ck("case21-audio-tag14", "FUN_6f3222b0" in "\n".join(blocks[21]) and "0x14" in "\n".join(blocks[21]) and "FUN_6f02a2f0(0)" in "\n".join(blocks[21]))
    ck("case22-fd-load", "FUN_6f2e6520" in "\n".join(blocks[22]))
    ck("prefs-family-wide", sum(1 for f in allfns if "FUN_6f023e00" in body(f)) >= 8, str(sum(1 for f in allfns if "FUN_6f023e00" in body(f))))
    ck("case15-18-entry", case_fn[15] == "FUN_6f28c790" and case_fn[18] == "FUN_6f28c790" and "FUN_6f2e9660" in body("FUN_6f28c790"))
    ck("case13-24-video-apply", "FUN_6f0e3290" in body("FUN_6f298630") and "FUN_6f0e3290" in body("FUN_6f296100") and "FUN_6f29bdd0" in body("FUN_6f296100"))

    L = []
    L.append("E-0120 COptionsMenu 槽3 逐事件号处理器语义表（屏级语义第二屏；设置中枢）")
    L.append("探针: evidence/parsers/probe_e0116_optcases.py（确定性，双跑同哈希）")
    L.append("目标: Game.dll sha256 %s" % GAME_SHA)
    for f in ["out-20261111083241-e116a-optcases-4rzi.json", "out-20261111083308-e116b-optinner-h5t4.json"]:
        L.append("新 raw: %s sha256 %s" % (f, sha256(RAW / f)))
    L.append("")
    L.append("== 分发结构 ==")
    L.append("  分发体 0x6f296850（E-0064 e64a 在库）：case 0..24 共 24 标签（无 case5）；case16 空块直落 case17。")
    L.append("  E-0102 注册对：Gameplay=0/Video=1/Sound=2/OK=3/Cancel=4（0x40090064）+ 直发 0x400c0064 通道 6/8/0xb(11)——全 ⊆ case（断言过）。")
    L.append("")
    L.append("== 事件号→业务动作表 ==")
    table = [
        (0, "FUN_6f296cf0", "切 Gameplay 子页（→FUN_6f29cb60 tab 核心：偏好读+入场+音效）（GameplayButton=0）"),
        (1, "FUN_6f299420", "切 Video 子页（同 tab 核心）（VideoButton=1）"),
        (2, "FUN_6f298870", "切 Sound 子页（同 tab 核心）（SoundButton=2）"),
        (3, "FUN_6f2982c0", "**OK=应用**：偏好写读（FUN_6f29b260 3006B）+音频应用（FUN_6f29b6b0→FUN_6f3225f0）+FUN_6f28c880/FUN_6f7c0c20（OKButton=3）"),
        (4, "FUN_6f295c20", "**Cancel=放弃并回读**：重读存储偏好（FUN_6f023e00/ed0/023240/027ad0）刷新 UI（FUN_6f29bdd0/6f0e3180/0e3290 视频设备）+FUN_6f29b6b0（CancelButton=4）"),
        (6, "FUN_6f298240", "设备列表刷新族（FUN_6f023310 枚举 4140B+偏好读+可见位测）（0x400c0064 直发 6）"),
        (7, "FUN_6f298280", "设备选择应用族（FUN_6f023310+偏好+FUN_6f7712e0）"),
        (8, "FUN_6f2986a0", "设备列表刷新族（同 6）（0x400c0064 直发 8）"),
        (9, "FUN_6f298700", "设备选择应用族（同 7）"),
        (10, "FUN_6f2986e0", "轻量（154B 自含）"),
        (11, "FUN_6f295bf0", "设备列表刷新族（同 6/8）（0x400c0064 直发 0xb）"),
        (12, "FUN_6f296d00", "设备选择应用族（同 7/9）"),
        (13, "FUN_6f298630", "视频模式应用/刷新（FUN_6f027ad0+FUN_6f0e3180/0e3290+FUN_6f29bdd0+FUN_6f29e790 子屏重建）"),
        (14, "FUN_6f298fe0", "偏好读+控制集刷新（FUN_6f29bdd0）"),
        (15, "FUN_6f28c790", "入场 thunk 族（FUN_6f2e9660）"),
        (16, "（空块）", "直落 case17"),
        (17, "FUN_6f7c0e00", "控制集操作（975B）"),
        (18, "FUN_6f28c790", "入场 thunk 族（同 15）"),
        (19, "FUN_6f28c700", "入场 thunk 族轻量+FUN_6f771125"),
        (20, "内联", "_DAT_6fb662e8 |= 1（离场旗标，E-0064 Skirmish 退场序同旗标）"),
        (21, "内联", "vt+0xd4(this+0x17c)+偏好读 FUN_6f02a2f0(0)+音频应用 FUN_6f3222b0(…,0x14)（tag 0x14 变体）"),
        (22, "内联", "_DAT_6fb662e8 |= 1 + FUN_6f2e6520()（离场旗标+子 framedef 装载族）"),
        (23, "FUN_6f2960d0", "→FUN_6f292240"),
        (24, "FUN_6f296100", "视频应用族（FUN_6f027ad0+FUN_6f0e3180/0e3290+FUN_6f292240+FUN_6f29bdd0）"),
    ]
    for ev, fn, desc in table:
        L.append("  case %-3d %-16s %s" % (ev, fn, desc))
    L.append("")
    L.append("== 关键定案 ==")
    L.append("  ① **OK/Cancel 反转定案**：OK(event3)=写偏好+音频应用；Cancel(event4)=重读存储偏好刷新 UI（放弃修改）。")
    L.append("    判据=体指纹：OK 体 134B 调偏好写读 FUN_6f29b260(3006B)+音频 FUN_6f29b6b0；Cancel 体 2093B 纯偏好读+UI 刷新。")
    L.append("  ② **三子页 tab 收敛**：FUN_6f296cf0/298870/299420（各 76B）全收敛 FUN_6f29cb60(tab 核心 1091B)——")
    L.append("    matrix 未决「三 tab 待展开」收口；tab 内子切换经 FUN_6f29cb60 偏好读+FUN_6f28c790 入场+音效。")
    L.append("  ③ **0x400c0064 直发通道=设备列表/选择族**：6/8/11 三事件全为 FUN_6f023310(设备枚举 4140B)+偏好读+可见位测——")
    L.append("    与 E-0102 事实③（该通道类别键 0x400c0064）对合：非按钮控制的设备下拉刷新走独立类别。")
    _np=sum(1 for f in allfns if "FUN_6f023e00" in body(f))
    L.append("  ④ 偏好面覆盖：%d/%d 个 handler 读 FUN_6f023e00（CPreferencesWar3 单例）——设置中枢实锤（E-0032/36 互证）。" % (_np, len(allfns)))
    L.append("")
    L.append("== 未决 ==")
    L.append("  ① case10/17/23 轻量体业务名（FUN_6f7c0e00 控制集操作语义未逐句）；")
    L.append("  ② FUN_6f29cb60 tab 核心的 tab-id 参数表（三 wrapper 的实参差异未逐句）；")
    L.append("  ③ 设备族 FUN_6f023310 4140B 体的设备枚举结构（声卡/显示模式列表）未逐字段；")
    L.append("  ④ case22 FUN_6f2e6520 的触发语境（Options 屏调子 framedef 装载的业务语义）。")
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
