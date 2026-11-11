#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0117 零桥探针：事件子系统残项收口。

收口 E-0102 未决① + E-0104 未决②③④⑤（可解码项）：Game.dll 本地线性解码。
  * FUN_6f0b26f0/6f0b37d0：注册原语键首参形态三处（FUN_6f0bf020 调用形状）
  * 退出对 [0x6fbdab7c]/[0x6fbdab78] 写侧：.text 全扫 → 含函数逐体转录
  * FUN_6f14d8b0：修饰键三态探针（ecx→VK 映射逐参）
  * 空闲链三体 FUN_6f155870/6f1552e0/6f155860
  * 预滤三查询 FUN_6f151f90/6f14a790/6f14a0e0 + FUN_6f14db00 的 sink ecx 装载点

解码复用 probe_e0115 的 decode_ext/linear（同目录 import，不改共用文件）。

输出：evidence/summaries/e0117-event-tail.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
from probe_e0115_observer_layout import decode_ext, linear, find_seq, check, CHECKS  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0117-event-tail.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

FN_REG_A = 0x6F0B26F0         # 注册原语宿主 A（E-0102 未决①）
FN_REG_B = 0x6F0B37D0         # 注册原语宿主 B（E-0102 未决①）
EXIT_HEAD = 0x6FBDAB7C        # 退出对头（E-0104 未决②）
EXIT_TAIL = 0x6FBDAB78        # 退出对尾
FN_MODKEY = 0x6F14D8B0        # 修饰键三态探针（E-0104 未决⑤）
FN_IDLE_PROBE = 0x6F155870    # 空闲链门探针（E-0104 未决③）
FN_IDLE_WORK_A = 0x6F1552E0
FN_IDLE_WORK_B = 0x6F155860
FN_Q_A = 0x6F151F90           # 预滤三查询（E-0104 未决④）
FN_Q_B = 0x6F14A790
FN_Q_C = 0x6F14A0E0
FN_PREFILTER = 0x6F14DB00     # 引擎预滤体（sink ecx 装载点）
FN_PUMP_TAIL_HOST = 0x6F1535A0  # 泵尾宿主（退出对引用簇 0x6f1535xx）
FN_PUMP_TAIL_PRE = 0x6F1536D0   # 泵尾前置（ecx=3；退出对引用簇 0x6f1536xx）


def main():
    game = Pe(CORPUS / "Game.dll")
    sha = hashlib.sha256(game.data).hexdigest()
    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    emit("# E-0117 附件：事件子系统残项汇编级事实（零桥本地线性解码）")
    emit("# Game.dll sha256=%s（%dB）image_base=0x%08x"
         % (sha, len(game.data), game.image_base))
    emit("# 口径：decode_one + probe_e0115 decode_ext 兜底逐条线性解码；操作数为定案依据。")
    emit()
    check(sha == GAME_SHA, "Game.dll sha256 匹配基准")

    tv_rva, raddr, rsize = game.text_span()
    tv = game.image_base + tv_rva
    blob = game.data[raddr:raddr + rsize]

    # ---------- 1. 退出对写侧全扫 ----------
    emit("## 1. 退出对写侧（0x6fbdab7c/78 立即数全扫）")
    targets = {EXIT_HEAD: "6fbdab7c", EXIT_TAIL: "6fbdab78"}
    hits = {}
    i = 0
    while i < len(blob) - 4:
        word = struct.unpack_from("<I", blob, i)[0]
        if word in targets:
            va = tv + i
            hits.setdefault(word, []).append(va)
        i += 1
    for w, name in ((EXIT_HEAD, "6fbdab7c"), (EXIT_TAIL, "6fbdab78")):
        hs = hits.get(w, [])
        emit("  0x%s 立即数 %d 处：%s" % (name, len(hs), [hex(h) for h in hs]))
        check(len(hs) > 0, "退出对 0x%s 在 .text 有引用（%d 处）" % (name, len(hs)))
    emit()

    bodies = [
        ("FUN_6f0b26f0（注册原语宿主 A）", FN_REG_A, 0x200),
        ("FUN_6f0b37d0（注册原语宿主 B）", FN_REG_B, 0x300),
        ("FUN_6f14d8b0（修饰键三态探针）", FN_MODKEY, 0xC0),
        ("FUN_6f155870（空闲链门探针）", FN_IDLE_PROBE, 0xC0),
        ("FUN_6f1552e0（空闲链工件 A）", FN_IDLE_WORK_A, 0x100),
        ("FUN_6f155860（空闲链工件 B）", FN_IDLE_WORK_B, 0x100),
        ("FUN_6f151f90（预滤查询 A）", FN_Q_A, 0x80),
        ("FUN_6f14a790（预滤查询 B）", FN_Q_B, 0x80),
        ("FUN_6f14a0e0（预滤查询 C）", FN_Q_C, 0x80),
        ("FUN_6f14db00（引擎预滤体·ecx 装载点）", FN_PREFILTER, 0x200),
        ("FUN_6f1535a0（泵尾宿主·退出对写点）", FN_PUMP_TAIL_HOST, 0x120),
        ("FUN_6f1536d0（泵尾前置·退出对写点）", FN_PUMP_TAIL_PRE, 0x80),
    ]
    transcripts = {}
    for title, fn, lim in bodies:
        emit("## %s 指令级转录" % title)
        seq = linear(game, fn, lim)
        transcripts[fn] = seq
        bad = [t for t in seq if t[2] == "???"]
        check(seq and seq[-1][2] == "ret", "%s：线性解码达 ret（%d 条）" % (title, len(seq)))
        check(not bad, "%s：无未解形态%s" % (title, "" if not bad else "（%s）" % bad[0][3]))
        for va, n, m, a in seq:
            emit("  %08x  %-8s %s" % (va, m, a))
        emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    failed = [m for ok, m in CHECKS if not ok]
    print("断言 %d/%d 通过；摘要 %s" % (len(CHECKS) - len(failed), len(CHECKS), OUT))
    if failed:
        print("失败项：")
        for m in failed:
            print("  - %s" % m)
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
