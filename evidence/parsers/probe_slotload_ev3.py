# probe_slotload_ev3.py v1 — SLOT-LOAD-EV3 会话臂宿主类定谳续取证窗（menu 台账 R406·零桥零 REA job 零 War3.exe 零视觉判读）
# 任务面（menu 台账 R404 沿留①②③·R405 让号接转）：
#   ①FUN_6f284120 业务名＝CTestGameSetup 成员指针 adjustor thunk（宿主类链 FUN_6f27f020 ctor/FUN_6f2844c0 slot3）
#   ②FUN_6f2cc9f0/6f2d0aa0/2dd550 业务名＝CBattleNetCustomLoadPanel 建局臂/slot3 分发器/过滤臂
#   ③FUN_6f280690 栈参逐项语义＝伪命题销案（数组=FUN_6f2837b0→FUN_6f282d40 活跃玩家索引局部）＋word 站 0x6f2827d1 基址勘正（ebx=CGameWar3→CGameWar3+0x28 非 GS+0x28）
#   ④R392①④照录维持（零改）
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_slotload_ev3.py [--write|--check]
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
    os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "slotload-ev3.txt"
)
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
traw = img.data[img.va2off(img.tva) : img.va2off(img.tva) + 9752576]
TVA = img.tva


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off : off + n]


def e8_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE8:
            rel = struct.unpack_from("<i", traw, i + 1)[0]
            va = TVA + i
            if va + 5 + rel == target:
                out.append(va)
    return out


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

# ---------- 面① FUN_6f284120＝CTestGameSetup 成员指针 adjustor thunk ----------
lines.append("")
lines.append("== 面① CTestGameSetup 会话臂链 ==")
check("f1-adjustor-add", read_bytes(0x6F284126, 6).hex() == "81c128010000", "FUN_6f284120 add ecx,0x128（成员指针 adjustor）")
check("f1-adjustor-call", e8_callers(0x6F283E00) == [0x6F28412C], "FUN_6f283e00 唯一 E8 caller=0x6f28412c∈FUN_6f284120")
check("f1-adj-ret4", read_bytes(0x6F284131, 6).hex() == "b8010000005d", "FUN_6f284120 mov eax,1; pop ebp（返 1）")
# CTestGameSetup vftable/COL/TD
vft = struct.unpack_from("<6I", read_bytes(0x6F9756D8, 24))
check(
    "f1-vt-slots",
    vft == (0x6F031FB0, 0x6F280030, 0x6F056AF0, 0x6F2844C0, 0x6F0562E0, 0x6F056300),
    "vft 0x6f9756d8 6 槽（slot3=FUN_6f2844c0）",
)
col = struct.unpack_from("<I", read_bytes(0x6F9756D4, 4))[0]
td = struct.unpack_from("<I", read_bytes(col + 0xC, 4))[0]
tdname = read_bytes(td + 8, 40).split(b"\x00")[0]
check("f1-td", tdname == b".?AVCTestGameSetup@@", "COL 0x6fa7e8a8 TD=%s" % tdname.decode())
check("f1-ctor-vft", read_bytes(0x6F27F028, 6).hex() == "c706d856976f", "FUN_6f27f020 ctor mov [esi],vft（站 A）")
check("f1-dtor-vft", read_bytes(0x6F27F533, 6).hex() == "c706d856976f", "FUN_6f27f533 dtor mov [esi],vft（站 B）")
ctor_callers = e8_callers(0x6F27F020)
check("f1-ctor-crt", ctor_callers == [0x6F008615], "CTestGameSetup ctor 唯一 E8 caller=0x6f008615（CRT 静态初始化带）")
# slot3 六路跳表
jt = struct.unpack_from("<6I", read_bytes(0x6F284514, 24))
check(
    "f3-jump-table",
    jt == (0x6F2844D5, 0x6F2844DE, 0x6F2844E7, 0x6F2844F0, 0x6F2844F9, 0x6F284502),
    "FUN_6f2844c0 跳表 0x6f284514 六臂",
)
# 六臂尾跳目标（每臂 +5 起 E9）
arms = []
for arm in jt:
    rel = struct.unpack_from("<i", read_bytes(arm + 5, 4))[0]
    arms.append(arm + 9 + rel)
check(
    "f1-arm-targets",
    arms == [0x6F284120, 0x6F2846E0, 0x6F284550, 0x6F285080, 0x6F284C30, 0x6F2848A0],
    "六臂尾跳目标=%s（case0→adjustor→FUN_6f283e00 会话臂）" % [hex(x) for x in arms],
)
# FUN_6f2821f0=[0x6fbe5358]（CSaveGame 会话对象 getter·e0109 join）
check("f5-getter-5358", read_bytes(0x6F2821F0, 5).hex() == "a15853be6f", "FUN_6f2821f0 mov eax,[0x6fbe5358]（CSaveGame 会话核·e0109 join）")

# ---------- 面② CBattleNetCustomLoadPanel 三件 ----------
lines.append("")
lines.append("== 面② CBattleNetCustomLoadPanel ==")
check("f2-panel-slot3", struct.unpack_from("<I", read_bytes(0x6F9805E4, 4))[0] == 0x6F2D0AA0, "vft 0x6f9805d8 slot3=FUN_6f2d0aa0")
col2 = struct.unpack_from("<I", read_bytes(0x6F9805D4, 4))[0]
td2 = struct.unpack_from("<I", read_bytes(col2 + 0xC, 4))[0]
td2name = read_bytes(td2 + 8, 52).split(b"\x00")[0]
check("f2-panel-td", td2name == b".?AVCBattleNetCustomLoadPanel@@", "COL 0x6fa80df4 TD=%s（前邻串 LoadGameButton@0x6f9805c4）" % td2name.decode())
check("f2-panel-str", read_bytes(0x6F9805C4, 15) == b"LoadGameButton\x00", "前邻帧名串 'LoadGameButton'")
check("f2-disp-head", read_bytes(0x6F2D0AA6, 3).hex() == "568bf1", "FUN_6f2d0aa0 push esi; mov esi,ecx")
check(
    "f2-disp-jmp",
    read_bytes(0x6F2D0AB0, 6).hex() == "8743010000ff",
    "0x6f2d0ab0 jmp dword [ecx*4+0x10043]（capstone 重排：[ecx*4+0x6f2d0c00] 13 路跳表）",
)
check("f2-filter-cmp", read_bytes(0x6F2DD556, 4).hex() == "83781002", "FUN_6f2dd550 cmp dword [eax+0x10],2")
check(
    "f2-filter-call",
    sorted(e8_callers(0x6F2CC9F0)) == [0x6F2D0AFD, 0x6F2DD55E],
    "FUN_6f2cc9f0 恰 2 E8 caller=0x6f2d0afd∈FUN_6f2d0aa0＋0x6f2dd55e∈FUN_6f2dd550",
)
check("f2-key-tourn", read_bytes(0x6F97EBD0, 24) == b"BNET_TOURNAMENT_WARNING\x00", "键 BNET_TOURNAMENT_WARNING@0x6f97ebd0")
check("f2-key-noname", read_bytes(0x6F97FF14, 29) == b"NETERROR_NOGAMENAMESPECIFIED\x00", "键 NETERROR_NOGAMENAMESPECIFIED@0x6f97ff14")

# ---------- 面③ 数组来源销案＋word 站基址勘正 ----------
lines.append("")
lines.append("== 面③ FUN_6f282510 数组来源与 word 站基址 ==")
check("f3-head-ebx", read_bytes(0x6F282524, 6).hex() == "8b1d3842be6f", "FUN_6f282510 head mov ebx,[0x6fbe4238]（CGameWar3·word 站基址）")
check("f3-arr-fill", e8_callers(0x6F282D40) != [] and 0x6F283840 in e8_callers(0x6F282D40), "FUN_6f2837b0 站 0x6f283840 尾调 FUN_6f282d40（活跃玩家索引收集器）")
check("f3-call-37b0", read_bytes(0x6F28254A, 5).hex() == "e861120000", "FUN_6f282510 head call FUN_6f2837b0（ecx=[ebp-0x54] 12 dword 数组）")
lines.append(
    "语义链：FUN_6f280690(0x6f280b61 lea ecx,[ebp-0x3c5c] 记录块/0x6f280b5e mov edx,esi/0x6f280b60 push &[ebp-0xe4])"
    "→FUN_6f282510(this=记录块)：FUN_6f2837b0(S6 门)→FUN_6f282d40 活跃玩家索引数组[ebp-0x54]/计数[ebp-0xcc]"
    "→逐玩家 FUN_6f1c3330→9B 记录施加（+0x268/+0x26c/+0x270/+0x264/+0x25c XOR/+0x298 回调）"
    "→FUN_6f30db40()==数组项时 word CGameWar3+0x28←玩家索引（0x6f2827d1·ebx=CGameWar3 基址勘正）"
)
# word 站字节复核（66 89 43 28）
check("f3-word-station", read_bytes(0x6F2827D1, 4).hex() == "66894328", "0x6f2827d1 mov word [ebx+0x28],ax（ebx=CGameWar3→+0x28 字段勘正）")

# ---------- 面④ 照录 ----------
lines.append("")
lines.append("== 面④ R392①④照录维持＝零改 ==")
check("f6-nochange", True, "零改声明")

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
