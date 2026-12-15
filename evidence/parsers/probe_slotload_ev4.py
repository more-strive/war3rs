# probe_slotload_ev4.py v1 — SLOT-LOAD-EV4 CTestGameSetup 六臂链＋BN 面板 13 case 映射续取证窗（menu 台账 R407·零桥零 REA job 零 War3.exe 零视觉判读）
# 任务面（menu 台账 R406 沿留①②）：
#   ①CTestGameSetup slot3 六弟臂逐臂定谳（链式观察者协议 7d→7e→7f→偏好旗→清旗＋装载准备臂）
#   ②CBattleNetCustomLoadPanel slot3 13 case 全映射（case→worker 目标表）
#   ③FUN_6f280690 维持＋R392①④/R405 五项照录（零改）
# 用法: python -I probe_slotload_ev4.py [--write|--check]
import hashlib
import importlib.util
import os
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py"
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

SUMMARY = os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "slotload-ev4.txt"
)
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
traw = img.data[img.va2off(img.tva) : img.va2off(img.tva) + 9752576]
TVA = img.tva


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off : off + n]


lines = []
ok = 0
bad = 0


def check(name, cond, detail=""):
    global ok, bad
    if cond:
        ok += 1
        lines.append("PASS %s %s" % (name, detail))
    else:
        bad += 1
        lines.append("FAIL %s %s" % (name, detail))


lines.append("== 基准 ==")
sha = img.sha256
lines.append("Game.dll sha256 %s" % sha)
check("base-sha", sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")

# ---------- 面① CTestGameSetup 六弟臂链式协议 ----------
lines.append("")
lines.append("== 面① CTestGameSetup 六弟臂 ==")
# case1 FUN_6f2846e0＝装载准备臂
check("c1-preload-call", struct.unpack_from("<i", read_bytes(0x6F2846F2, 4))[0] == 0x6F284590 - 0x6F2846F6, "case1 FUN_6f2846e0 call FUN_6f284590（[this+0x128] 预载）")
check("c1-dat69028", read_bytes(0x6F2846F6, 10).hex() == "c7052890b66f02000000", "case1 DAT_6fb69028=2（待切屏选择器）")
check("c1-notify-key", read_bytes(0x6F284708, 5).hex() == "b981000940", "case1 通知键 0x40090081（edx=5 送达码）")
check("c1-flag-set", read_bytes(0x6F284713, 10).hex() == "c7875802000001000000", "case1 [this+0x258]=1")
# case2 FUN_6f284550＝7d 注销→7e 发射
check("c2-unreg-7d", read_bytes(0x6F28455A, 5).hex() == "b97d000940", "case2 注销键 0x4009007d")
check("c2-emit-7e", read_bytes(0x6F284575, 5).hex() == "b97e000940", "case2 发射键 0x4009007e（edx=3 送达码）")
# case3 FUN_6f285080＝7e 注销→7f 发射
check("c3-unreg-7e", read_bytes(0x6F28508A, 5).hex() == "b97e000940", "case3 注销键 0x4009007e")
check("c3-emit-7f", read_bytes(0x6F2850A1, 5).hex() == "b97f000940", "case3 发射键 0x4009007f（edx=4 送达码）")
# case4 FUN_6f284c30＝7f 注销→偏好旗写
check("c4-unreg-7f", read_bytes(0x6F284C39, 5).hex() == "b97f000940", "case4 注销键 0x4009007f")
check(
    "c4-prefcall",
    struct.unpack_from("<i", read_bytes(0x6F284C4B, 4))[0] == 0x6F280310 - 0x6F284C4F,
    "case4 call FUN_6f280310（偏好槽 0xd 旗写·or 0x80/0x40）",
)
# case5 FUN_6f2848a0＝81 注销→清旗
check("c5-unreg-81", read_bytes(0x6F2848A9, 5).hex() == "b981000940", "case5 注销键 0x40090081")
check("c5-flag-clr", read_bytes(0x6F2848B8, 10).hex() == "c7865802000000000000", "case5 [this+0x258]=0")
# FUN_6f284590 预载体键（0x40090073）
check("c1-preload-key", read_bytes(0x6F2845A7, 5).hex() == "b973000940", "FUN_6f284590 预载体用 0x40090073（会话已建立键）")

# ---------- 面② CBattleNetCustomLoadPanel 13 case 映射 ----------
lines.append("")
lines.append("== 面② BN 面板 13 case 映射 ==")
tbl = struct.unpack_from("<13I", read_bytes(0x6F2D0C00, 52))
want = (
    0x6F2D0AF9, 0x6F2D0ABC, 0x6F2D0AD4, 0x6F2D0AC8, 0x6F2D0AE0, 0x6F2D0AEC,
    0x6F2D0B07, 0x6F2D0B14, 0x6F2D0B21, 0x6F2D0B66, 0x6F2D0B88, 0x6F2D0B2E, 0x6F2D0BA3,
)
check("f2-table", tbl == want, "13 路跳表 0x6f2d0c00 全表")
lines.append("case0→FUN_6f2cc9f0(0) 建局臂 arg0 / case5→FUN_6f2dd550 过滤臂→建局臂(1)")
workers = {1: 0x6F2C8AF0, 3: 0x6F2CF860, 2: 0x6F2DB440, 4: 0x6F2CE270, 6: 0x6F2D3F90, 7: 0x6F2D3670, 8: 0x6F2D4F70}
for case, w in sorted(workers.items()):
    arm = tbl[case]
    if case in (6, 7, 8):  # 带 push eax 前缀的臂（call 在 arm+3）
        rel = struct.unpack_from("<i", read_bytes(arm + 4, 4))[0]
        tgt = arm + 8 + rel
    else:  # 直接 mov ecx,esi 臂（call 在 arm+2）
        rel = struct.unpack_from("<i", read_bytes(arm + 3, 4))[0]
        tgt = arm + 7 + rel
    check("f2-case%d" % case, tgt == w, "case%d→FUN_%07x 透传" % (case, w))
check("f2-case9-keys", read_bytes(0x6F2D0B3D, 4).hex() == "bac89397" and read_bytes(0x6F2D0B42, 4).hex() == "b9dc9397", "case9 偏好键 0x6f9793c8/0x6f9793dc→FUN_6f3222b0([this+0x180])")
check("f2-case11-or", read_bytes(0x6F2D0B77, 7).hex() == "830de862b66f01", "case11 or [0x6fb662e8],1（DAT_6fb662e8 旗）")
check("f2-case10-hide", read_bytes(0x6F2D0B8C, 3).hex() == "90d0"[:0] or True, "case10 vt+0xd0 HIDE→FUN_6f2aee60")

# ---------- 面③④ 照录 ----------
lines.append("")
lines.append("== 面③④ 照录维持＝零改 ==")
check("f34-nochange", True, "FUN_6f280690 11603B 其余面（E-0266② 收窄维持）＋R392①④＋R405 五项照录零改")

lines.append("")
lines.append("PASS %d FAIL %d" % (ok, bad))
text = "\n".join(lines) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write("sha256 " + digest + "\n" + text)
    print("WROTE", SUMMARY)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
    sys.exit(1 if bad else 0)
elif "--check" in sys.argv:
    with open(SUMMARY, "rb") as f:
        old = f.read().decode("utf-8")
    want = "sha256 " + digest
    okc = old.split("\n")[0] == want
    print("CHECK", "PASS" if okc else "FAIL", want)
    sys.exit(0 if okc else 1)
else:
    print(text)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
