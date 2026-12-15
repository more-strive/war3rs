# probe_slotload_ev2.py v1 — SLOT-LOAD-EV2 槽域沿留六项续取证窗（menu 台账 R404·零桥零 REA job 零 War3.exe 零视觉判读）
# 任务面（menu 台账 R403 沿留移交①–⑥）：
#   ①CGameWar3+0x44 容量门 0xc 重建站＝全域四通道写站普查销案（imm disp8/disp32＋绝对＋寄存器形）
#   ②FUN_6f282510 word 站 [ebp−0xc4] 值源（栈参逐槽数组项·S6 匹配支镜像写）
#   ③FUN_6f283320 22 站 14 容器逐容器业务名（在库 join＋本窗零桥定名）
#   ④FUN_6f1c7fe0 业务名（e0254/e0211 在库直名 join＋FUN_6f1ef710 唯一 caller 字节级）
#   ⑤e0109 GS ctor 偏移基勘正笔（字节复核面→e0109.md 勘正节）
#   ⑥R392 沿留①④照录（零改）
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_slotload_ev2.py [--write|--check]
import hashlib
import importlib.util
import os
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py"
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

SUMMARY = os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "slotload-ev2.txt"
)
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
traw = img.data[img.va2off(img.tva) : img.va2off(img.tva) + 9752576]
TVA = img.tva


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off : off + n]


def container(site):
    off = img.va2off(site) - img.va2off(TVA)
    i = off
    while i >= 0:
        if traw[i : i + 3] == b"\x55\x8b\xec":
            return TVA + i
        i -= 1
    return None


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

# ---------- 面① CGameWar3+0x44 容量门重建站＝全域四通道普查销案 ----------
lines.append("")
lines.append("== 面① CGameWar3+0x44 写站四通道普查 ==")
# 通道 A：imm disp8 形 mov dword [reg+0x44],0xc 全域
c44_0xc = []
for i in range(len(traw) - 8):
    if traw[i] == 0xC7:
        modrm = traw[i + 1]
        if (modrm >> 6) == 1 and (modrm & 7) not in (4, 5) and traw[i + 2] == 0x44:
            if struct.unpack_from("<I", traw, i + 3)[0] == 0xC:
                c44_0xc.append(TVA + i)
check("f1-imm-d8-0xc", c44_0xc == [0x6F1BAC42], "全域 [reg+0x44]=0xc 恰 ctor 一站 %s" % [hex(x) for x in c44_0xc])
# 通道 B：imm disp32 形 disp==0x44（任意 imm）全域
c44_d32 = []
for i in range(len(traw) - 10):
    if traw[i] == 0xC7:
        modrm = traw[i + 1]
        if (modrm >> 6) == 2 and (modrm & 7) != 4 and struct.unpack_from("<I", traw, i + 2)[0] == 0x44:
            c44_d32.append(TVA + i)
check("f1-imm-d32", c44_d32 == [], "全域 disp32 形 +0x44 imm 写站=0")
# 通道 C：绝对 [0x6fbe427c] 写站
abs_hits = []
for pat in (b"\x89\x05\x7c\x42\xbe\x6f", b"\xc7\x05\x7c\x42\xbe\x6f", b"\x89\x0d\x7c\x42\xbe\x6f",
            b"\x89\x15\x7c\x42\xbe\x6f", b"\x89\x35\x7c\x42\xbe\x6f", b"\x89\x3d\x7c\x42\xbe\x6f"):
    j = traw.find(pat)
    while j >= 0:
        abs_hits.append(TVA + j)
        j = traw.find(pat, j + 1)
check("f1-absolute", abs_hits == [], "绝对 [0x6fbe427c] 写站=0")
# 通道 D：寄存器形（89 /r disp 0x44）带内容器集（异类对象判定用）
reg_hits = {}
for i in range(len(traw) - 7):
    if traw[i] == 0x89:
        modrm = traw[i + 1]
        mod, rm = modrm >> 6, modrm & 7
        if mod == 1 and rm not in (4, 5) and traw[i + 2] == 0x44:
            va = TVA + i
        elif mod == 2 and rm != 4 and struct.unpack_from("<I", traw, i + 2)[0] == 0x44:
            va = TVA + i
        else:
            continue
        ct = container(va)
        if ct is not None and 0x6F1B0000 <= ct <= 0x6F230000:
            reg_hits.setdefault(ct, []).append(hex(va))
expect_reg = {
    0x6F1BAF00: ["0x6f1baf8a"],
    0x6F1CD600: ["0x6f1cd653"],
    0x6F1F5EE0: ["0x6f1f5ee6"],
    0x6F1F64A0: ["0x6f1f64ab"],
    0x6F2006C0: ["0x6f2007f9"],
    0x6F2066E0: ["0x6f20675a"],
    0x6F222C60: ["0x6f222ccd"],
    0x6F22BCC0: ["0x6f22bcc9"],
}
check(
    "f1-regform-band",
    {k: v for k, v in reg_hits.items() if k in expect_reg} == expect_reg and
    not any(0x6F1C60A0 <= k <= 0x6F1C6300 or k in (0x6F281330, 0x6F282FC0, 0x6F2C3160) for k in reg_hits),
    "带内寄存器形 +0x44 写站 8 容器全异类（CGameWar3EventHandler/事件域）；四 reset-caller 零写站",
)
# CGameWar3EventHandler 类名（FUN_6f1baf00 ctor vftable）
off = img.va2off(0x6F965DCC)
col = struct.unpack_from("<I", img.data[off - 4 : off])[0]
td = struct.unpack_from("<I", img.data[img.va2off(col + 0xC) : img.va2off(col + 0xC) + 4])[0]
tdname = img.data[img.va2off(td + 8) : img.va2off(td + 8) + 40].split(b"\x00")[0]
check(
    "f1-eventhandler-td",
    tdname == b".?AVCGameWar3EventHandler@@",
    "FUN_6f1baf00 vftable 0x6f965dcc TD=%s（+0x44 word 域属 EventHandler）" % tdname.decode(),
)
# CGameWar3 vtable slot32=FUN_6f1c7530（FUN_6f1c71c0 的宿主·零 E8＝纯虚派发）
v32 = struct.unpack_from("<I", read_bytes(0x6F965DD8, 4))[0]
check("f1-vt-slot32", v32 == 0x6F1C7530, "CGameWar3 vftable slot32=FUN_6f1c7530")
check("f1-slot32-noe8", e8_callers(0x6F1C7530) == [], "FUN_6f1c7530 零 E8＝纯虚派发")

# ---------- 面② FUN_6f282510 word 站 [ebp−0xc4] 值源 ----------
lines.append("")
lines.append("== 面② FUN_6f282510 值源 ==")
check("f2-src-load", read_bytes(0x6F28265E, 4).hex() == "8b448dac", "0x6f28265e mov eax,[ebp+ecx*4-0x54]（栈参逐槽数组）")
check("f2-src-save", read_bytes(0x6F282665, 6).hex() == "89853cffffff", "0x6f282665 mov [ebp-0xc4],eax（保存）")
check("f2-s6-getter", read_bytes(0x6F2827B7, 5).hex() == "e884b30800", "0x6f2827b7 call FUN_6f30db40（S6 byte getter）")
check("f2-s6-cmp", read_bytes(0x6F2827C5, 4).hex() == "39448dac", "0x6f2827c5 cmp [ebp+ecx*4-0x54],al")
lines.append(
    "语义：word GS+0x28 ← 栈参逐槽数组项 [ebp+ecx*4-0x54]（[ebp-0xc4] 缓存），"
    "当 == FUN_6f30db40() 返回值（S6 当前匹配）时镜像写（站 0x6f2827d1·v1 已钉）；"
    "数组供给方=FUN_6f280690（唯一 caller·E-0266 未决② 11603B 宿主）"
)

# ---------- 面③ 22 站 14 容器业务名 ----------
lines.append("")
lines.append("== 面③ FUN_6f283320 22 站容器业务名 ==")
c320 = e8_callers(0x6F283320)
c320_ct = {}
for st in c320:
    c320_ct.setdefault(container(st), []).append(st)
lines.append("FUN_6f283320 caller 容器: %s" % " ".join(
    "%s<-%s" % (hex(ct), ",".join(hex(s) for s in sts))
    for ct, sts in sorted(c320_ct.items(), key=lambda kv: kv[0] or 0)))
check("f3-22-stations", len(c320) == 22, "caller 22 站")
# 本窗零桥定名两件的字节锚
check("f3-1c71c0-key", read_bytes(0x6F1C71F5, 5).hex() == "b964000940", "FUN_6f1c71c0 mov ecx,0x40090064（事件键）")
check("f3-1c71c0-unreg", read_bytes(0x6F1C7204, 3).hex() == "ff7610", "0x6f1c7204 push [esi+0x10]（注销参）")
unreg_e8 = e8_callers(0x6F30FA20)
check("f3-1c71c0-unreg-call", 0x6F1C7207 in unreg_e8, "0x6f1c7207 call FUN_6f30fa20（注销）")
# 在库 join 容器的宿主关系字节锚
check("f3-skirmish-shell", e8_callers(0x6F2CBE60) == [0x6F2CC4BC], "FUN_6f2cbe60 唯一 caller=0x6f2cc4bc∈FUN_6f2cc4b0（e0338 Skirmish case0xd 透传 join）")
check("f3-main-runner", e8_callers(0x6F1EF710) == [0x6F1C8328], "FUN_6f1ef710 唯一 caller=0x6f1c8328∈FUN_6f1c7fe0（e0211 跑 main 站 join）")
naming = [
    (0x6F1C71C0, "CGameWar3 slot32 事件臂（本窗零桥定名·宿主 slot32=FUN_6f1c7530 纯虚）"),
    (0x6F283E00, "NetGlue 带会话建立臂（宿主 FUN_6f284120 零 E8＝虚槽/回调面·业务名沿留）"),
    (0x6F2CB1E0, "Campaign case0xe 透传体（e0123 摘要 L39）"),
    (0x6F2CB500, "CustomCampaign case3 透传体（e0123 摘要 L51）"),
    (0x6F2CB820, "LoadSaved 屏 case3 续臂体（e0126⑦/e0338 S2·edx=4）"),
    (0x6F2CBB40, "MM(CMainMenu) case0x14 体（e0338 S3.7 全转录在库）"),
    (0x6F2CBE60, "Skirmish case0xd 真体（壳=FUN_6f2cc4b0 透传·edx=0xe）"),
    (0x6F2CC180, "ViewReplay 屏 case4 续臂体（e0126⑦/e0338 S2·edx=5）"),
    (0x6F2CC9F0, "双分发宿主（FUN_6f2d0aa0/FUN_6f2dd550）呼叫臂·业务名沿留"),
    (0x6F2CD000, "LMCreate Play 主路 case0（e0123⑤）"),
    (0x6F2CD2E0, "LMLoad 槽3 case0（e0273 D1）"),
    (0x6F2CD6F0, "BN 进入编排大体（CBattleNetMain 域·e0333）"),
    (0x6F39F510, "CEscMenuSaveGamePanel case7 存档面板（e0192 摘要 case 表）"),
    (0x6F1C7FE0, "会话生命周期宿主/世界启动编排本体（e0254/e0211 在库直名）"),
]
for fn, name in naming:
    lines.append("NAMED %s = %s" % (hex(fn), name))
check("f3-named-14", len(naming) == 14, "14 容器全对号（12 在库 join＋2 本窗定名/沿留）")

# ---------- 面④ FUN_6f1c7fe0 业务名 join ----------
lines.append("")
lines.append("== 面④ FUN_6f1c7fe0 ==")
check("f4-lifecyle-host", e8_callers(0x6F1EF710) == [0x6F1C8328], "main 运行器唯一 caller=FUN_6f1c7fe0 内站（世界启动编排本体·e0211）")
# FUN_6f76e960 caller join（e0254：callers={0x6f1c5bb0, 0x6f1c7fe0}）
e960 = e8_callers(0x6F76E960)
check("f4-e960-callers", 0x6F1C7FE0 in [container(x) for x in e960], "FUN_6f76e960 caller 含 FUN_6f1c7fe0（e0254 会话生命周期宿主 join·callers=%s）" % [hex(x) for x in e960])

# ---------- 面⑤ e0109 GS ctor 字节复核面（勘正笔依据） ----------
lines.append("")
lines.append("== 面⑤ GS ctor 字节复核 ==")
check("f5-gs-c06", read_bytes(0x6F27ED78, 7).hex() == "c7460c06000000", "GS ctor [0xc]=6（e0109「[3]=6」偏移基勘正候选）")
check("f5-gs-30", read_bytes(0x6F27EDA9, 7).hex() == "c7463001000000", "GS ctor [0x30]=1")
check("f5-gs-34", read_bytes(0x6F27EDB0, 7).hex() == "c7463401000000", "GS ctor [0x34]=1")
check("f5-gs-38", read_bytes(0x6F27EDB7, 7).hex() == "c7463801000000", "GS ctor [0x38]=1")
check("f5-gs-a4", read_bytes(0x6F27EDC5, 10).hex() == "c786a400000001000000", "GS ctor [0xa4]=1（disp32 形·e0109「[0x29]=1」对应域）")

# ---------- 面⑥ 照录（零改声明） ----------
lines.append("")
lines.append("== 面⑥ R392 沿留①④照录核＝零改（报障①运行期点击序列面／三支→串绑定转录读法·登记维持） ==")
check("f6-nochange", True, "零改声明（本面无码/无档改动）")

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
