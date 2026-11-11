#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0125 LMJoin+GameChatroom 两屏槽3 逐事件号处理器语义——确定性探针。

输入：E-0064 e64a/e64b（两分发体）、本刀 e124a（28 体）、系列语料（交叉 handler）。
断言：case 全集（14+19）、注册集⊆case（LMJoin Create=0/Load=1/Join=2/Cancel=3；
      GameChatroom Start=0/Cancel=1）、强指纹（聊天色码串 |CFFFED312、FUN_6f291ca0 开档、
      FUN_6f2821e0=DAT_6fbe4fe0 全局对象消费、Ordinal_506、离场旗标 |=1、
      DAT_6fb69028 两屏均不写=对战房不设游戏模式）。
输出：evidence/summaries/e0125-joinchat.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = ROOT / "evidence" / "summaries" / "e0125-joinchat.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    "out-20261110134412-e64a-overrides-nrdw.json",
    "out-20261110134420-e64b-overrides-4ljg.json",
    "out-20261111091423-e124a-joinchat-cjd9.json",
    "out-20261111085435-e123a-fourscreens-cuee.json",
    "out-20261111081947-e113a-menucases-lf0n.json",
    "out-20261111082211-e113b-menuinner-33em.json",
    "out-20261111084415-e121a-spcases-376d.json",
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
        "LMJoin": ("0x6f2d2140", {0, 1, 2, 3}, list(range(14))),
        "GameChatroom": ("0x6f2d1b70", {0, 1}, list(range(19))),
    }
    disp_text = {}
    for name, (s3, reg, expect) in SCREENS.items():
        disp = bm.get(s3, ("",))[0]
        ck("disp:" + name, len(disp) > 1400, str(len(disp)))
        labels, blocks = parse_cases(disp)
        ck("cases:" + name, sorted(set(labels)) == sorted(expect), str(sorted(set(labels))))
        ck("reg:" + name, reg <= set(labels), str(sorted(reg)))
        disp_text[name] = (disp, blocks, "\n".join("\n".join(b) for b in blocks.values()))

    def body(fn):
        return bm.get("0x" + fn[4:], ("",))[0]

    # LMJoin 指纹
    d, b, t = disp_text["LMJoin"]
    ck("lj-create", "FUN_6f2cd240" in "\n".join(b[0]) and "FUN_6f2e4350" in body("FUN_6f2cd240"))
    ck("lj-load", "FUN_6f2d8570" in "\n".join(b[1]) and "FUN_6f2e4350" in body("FUN_6f2d8570"))
    ck("lj-join-opendir", "FUN_6f2d63f0" in "\n".join(b[2]) and "FUN_6f291ca0" in body("FUN_6f2d63f0"))
    ck("lj-cancel-2", "FUN_6f2e4350(2)" in "\n".join(b[3]))
    ck("lj-case10-fallthrough-flag", "_DAT_6fb662e8" in t and "FUN_6f2c0310(1)" in t and "FUN_6f09cca0(1,0,0)" in t)
    ck("lj-case0xd-exit", "_DAT_6fb662e8" in "\n".join(b[0xD]) and "FUN_6f2e6520" in "\n".join(b[0xD]))
    ck("lj-gamelist-family", all(f in t for f in ("FUN_6f2d5140", "FUN_6f2d5470", "FUN_6f2d5300")) and "Ordinal_403" in body("FUN_6f2d5470"))
    ck("lj-ordinal506-in-4350", "Ordinal_506" in body("FUN_6f2e4350") and "FUN_6f023e00" in body("FUN_6f2e4350"))
    ck("lj-no-mode-global", "DAT_6fb69028" not in t)
    ck("lj-exit-flag-present", "_DAT_6fb662e8" in t)

    # GameChatroom 指纹
    d, b, t = disp_text["GameChatroom"]
    ck("chat-start", "FUN_6f2dc570" in "\n".join(b[0]) and "FUN_6f2821e0" in body("FUN_6f2dc570") and "FUN_6f30d5c0" in body("FUN_6f2dc570"))
    ck("chat-cancel-86b", "FUN_6f2c8c90" in "\n".join(b[1]) and "FUN_6f2e4220" in body("FUN_6f2c8c90") and "FUN_6f30d770" in body("FUN_6f2c8c90"))
    ck("chat-color-format", "|CFFFED312%s:|R %s" in body("FUN_6f2c92e0") and "|CFFFED312%s:|R %s" in body("FUN_6f2dc3e0"))
    ck("chat-case5-send", "FUN_6f2dc3e0" in "\n".join(b[5]) and "FUN_6f30db40" in body("FUN_6f2dc3e0"))
    ck("chat-case9-display", "FUN_6f2c92e0" in "\n".join(b[9]) and "Ordinal_506" in body("FUN_6f2c92e0"))
    ck("chat-case10-teamsetup-global", "FUN_6f2ce600" in "\n".join(b[10]) and "DAT_6fbe4fe0" in body("FUN_6f2821e0") and "FUN_6f2b0650" in body("FUN_6f2ce600") and "FUN_6f2e1400" in body("FUN_6f2ce600"))
    ck("chat-case4-click", "FUN_6f33b500" in body("FUN_6f2cf8d0"))
    ck("chat-case11-flag-only", "_DAT_6fb662e8" in "\n".join(b[0x11]) and "FUN_" not in "\n".join(b[0x11]))
    ck("chat-case12-net-unreg", "_DAT_6fb662e8" in "\n".join(b[0x12]) and "FUN_6f30e9c0" in "\n".join(b[0x12]))
    ck("chat-twins", body("FUN_6f2da340") != body("FUN_6f2da3d0") and "Ordinal_578" in body("FUN_6f2da340") and "FUN_6f30e020" in body("FUN_6f2da340"))
    ck("chat-no-mode-global", "DAT_6fb69028" not in t)

    L = []
    L.append("E-0125 LMJoin+GameChatroom 两屏槽3 逐事件号处理器语义表（屏级语义第八~九屏）")
    L.append("探针: evidence/parsers/probe_e0124_joinchat.py（确定性，双跑同哈希）")
    L.append("目标: Game.dll sha256 %s" % GAME_SHA)
    L.append("新 raw: out-20261111091423-e124a-joinchat-cjd9.json sha256 %s" % sha256(RAW / "out-20261111091423-e124a-joinchat-cjd9.json"))
    L.append("")
    L.append("== 跨屏定案 ==")
    L.append("  ① **DAT_6fb69028（游戏模式全局）两屏均不写**（断言过）——对战房两屏不设游戏模式，与 E-0123 三值（2/7/4）互补：")
    L.append("    模式在进入对战房前的 screen 链已定，房内只做加入/聊天/开始。")
    L.append("  ② **离场旗标 |=1** 两屏均在案（LMJoin case10 落穿共用退场块/case0xd；Chat case11 纯旗/case12 旗+FUN_6f30e9c0 网络注销）。")
    L.append("  ③ **聊天行色码格式串 '|CFFFED312%s:|R %s'** 两处消费（FUN_6f2c92e0 接收显示/FUN_6f2dc3e0 发送回显）——")
    L.append("    E-0111 F-TEXT-STR 修饰文法（色码 |CFFxxxxxx）的实消费点定案。")
    L.append("  ④ **FUN_6f2821e0（DAT_6fbe4fe0 全局对象 getter，E-0102 事实⑦ TeamSetup 注册目标）在 GameChatroom case10 消费**——")
    L.append("    E-0102→E-0124 三向接线：TeamSetup 十对注册的对象由 chatroom 屏驱动。")
    L.append("")
    L.append("== LMJoin（0x6f2d2140，14 case；注册 Create=0/Load=1/Join=2/Cancel=3）==")
    lj = [
        (0, "FUN_6f2cd240", "Create=创建路（弹窗+FUN_6f2e4350 装载准备+FUN_6f29e8f0）（CreateButton=0）"),
        (1, "FUN_6f2d8570", "Load=装载路（弹窗+FUN_6f2e4350）（LoadButton=1）"),
        (2, "FUN_6f2d63f0", "Join=加入游戏（**FUN_6f291ca0 开档**读列表+FUN_6f2816b0/2821f0/283400/287160+FUN_6f2c0310）（JoinButton=2）"),
        (3, "FUN_6f2e4350(2)", "Cancel=装载准备参数2（CancelButton=3）"),
        (4, "FUN_6f2dbd00", "加入后进房（2283B 玩家/装载族 FUN_6f17fb90/6f1bb0f0/6f22fb40+FUN_6f283400）"),
        (5, "FUN_6f2ce320", "焦点音频（FUN_6f09cca0）"),
        (6, "FUN_6f2d4db0", "退场族（弹窗+FUN_6f30fa20/30ecd0 注销链+FUN_6f7c0e00）"),
        (7, "FUN_6f2d5140", "游戏列表操作（FUN_6f0999b0/99d0+Ordinal_401+FUN_6f2c5c80）"),
        (8, "FUN_6f2d5470", "游戏列表操作（Ordinal_403 变体）"),
        (9, "FUN_6f2d5300", "游戏列表操作（FUN_6f291540+Ordinal_403）"),
        (10, "落穿退场块", "|1+FUN_6f2c0310(1)+FUN_6f0aedf0 档判+FUN_6f09cca0(1,0,0)"),
        (0xB, "FUN_6f2af110", "入场 thunk"),
        (0xC, "音频 tag10", "vt+0xd4+FUN_6f3222b0(tag 10)"),
        (0xD, "|1+FUN_6f2e6520", "退场路"),
    ]
    for ev, fn, desc in lj:
        L.append("  case %-4x %-18s %s" % (ev, fn, desc))
    L.append("")
    L.append("== GameChatroom（0x6f2d1b70，19 case；注册 Start=0/Cancel=1）==")
    ch = [
        (0, "FUN_6f2dc570", "**Start=开始游戏**（1475B：FUN_6f2820b0/2821e0/286d40/286d60/287280 队伍对象族+FUN_6f30d5c0/e890 网络）（StartButton=0）"),
        (1, "FUN_6f2c8c90", "Cancel（86B：FUN_6f2e4220+FUN_6f30d770）（CancelButton=1）"),
        (2, "FUN_6f2dd3d0", "弹窗+点击音 FUN_6f33bc20+FUN_6f7c0420/0480（确认族 860B）"),
        (3, "FUN_6f2d59c0", "→FUN_6f30f960（注销族）"),
        (4, "FUN_6f2cf8d0", "点击音 FUN_6f33b500+FUN_6f2c8c90"),
        (5, "FUN_6f2dc3e0", "**聊天发送**（1568B：色码串+FUN_6f30db40/e100/e2d0 发送族）"),
        (6, "FUN_6f2d3950", "聊天/网络（FUN_6f28d4d0+FUN_6f30e890）"),
        (7, "FUN_6f2c8220", "玩家列表操作（FUN_6f0b5a40+6f29c860+6f2a1ba0）"),
        (8, "FUN_6f2c82d0", "→FUN_6f2af9d0（入场族）"),
        (9, "FUN_6f2c92e0", "**聊天接收显示**（色码串+Ordinal_506/578 构行）"),
        (10, "FUN_6f2ce600", "**TeamSetup 全局对象操作**（FUN_6f2821e0→DAT_6fbe4fe0+FUN_6f2b0650+FUN_6f2e1400）——E-0102 事实⑦ 接线"),
        (0xB, "FUN_6f2ce620", "（159B 自含）"),
        (0xC, "FUN_6f2ce5f0", "→FUN_6f2e1400"),
        (0xD, "FUN_6f2da3d0", "聊天孪生 370B（break 落 return）"),
        (0xE, "FUN_6f2da340", "聊天孪生 370B（Ordinal_578+FUN_6f30e020/e100）"),
        (0xF, "焦点音频 tag0x11", "vt+0xd4+FUN_6f09cca0(1,0,0)+FUN_6f3222b0(tag 0x11)"),
        (0x10, "vt+0xd0+FUN_6f2af080", "入场 thunk"),
        (0x11, "|1", "纯旗标置位（无动作）"),
        (0x12, "|1+FUN_6f30e9c0(this+0x5a)", "旗标+网络/会话注销（FUN_6f3123e0+FUN_6f8401c0/0b60）"),
    ]
    for ev, fn, desc in ch:
        L.append("  case %-4x %-22s %s" % (ev, fn, desc))
    L.append("")
    L.append("== 未决 ==")
    L.append("  ① FUN_6f2dc570 开始游戏体的网络发送族逐参（FUN_6f286d40/286d60/287280 队伍字段→消息）；")
    L.append("  ② 聊天孪生对 FUN_6f2da340/6f2da3d0 的差异分支语义；")
    L.append("  ③ LMJoin case10 落穿退场块的 FUN_6f0aedf0 档判空/非空两路差异（均收敛 FUN_6f09cca0，判据未明）；")
    L.append("  ④ GameChatroom case10 的 DAT_6fbe4fe0 对象槽2 操作与 TeamSetup 十对注册（E-0102 事实⑦）的对表。")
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
