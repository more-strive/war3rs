# -*- coding: utf-8 -*-
"""RENDER-SKIRT13-EV 探针（render worldrender 台账 R169）：R168 沿留②闭合＝
FUN_6f7400f0 渐变应用段静态面（[0x9b4] 渐变缓冲按帧填充体·设置查表/缺省 memset 双支）
＝FUN_6f7400f0 own-body 全形静态面齐（前段 R167＋收集环/渐变头 R168＋本刀）。

用法：
  python -I evidence/parsers/probe_render_skirt13_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt13_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt13_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝渐变应用段静态面全库零在档〔R168 段头既钉＝引用〕＝空洞＝本刀补。
零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  支 A（设置模式·[vc+0x99c] 非零·0x6f740367..47b）＝对象块矩形逐 texel 三层查表：
     movdqa 三常量 [0x6f966180]/[0x6f966170]/[0x6f966160]（位掩码表）→[vc+0x99c+0x60]
     −1/[+0x6c]−1/[+0x68] 配置界钳→`shl esi, cl`（[+0x14] 位偏移）→`or cx, word
     [eax+edx]`（[vc+0x99c+0x30] 表项位选）→test ax,cx 三入口 {查表[edx]／第二表
     word[..+0x2c+..] and 0xfff not→[edx+4]／[edx+8]}→`mov al, byte [eax+0x6fb6a6a8]`
     ＝**色表 [0x6fb6a6a8] 基址查字节**→`mov byte [edi+ebx], al` 写 [0x9b4] 渐变缓冲。
  支 B（缺省·[vc+0x99c]==0·0x6f74047d..c7）＝`movzx eax, byte [0x6fb6a6ac]`（缺省
     填充字节）→`imul eax, eax, 0x1010101`（四字节重复）→`rep stosd`＋`rep stosb`
     ＝**行 memset 缺省色**。
  语义闭环＝[0x9b4] 缓冲按帧填充（本段）→渐变混合体 FUN_6f73fc30 逐帧朝 [0x9c4]
     侧靠近（R165/R166 既钉）＝「设置色→渐变过渡」完整链。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt13-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


# ---------- 支 A（设置模式查表） ----------
s1 = ins_map(0x6F740367, 0x118)
SEQA = [
    (0x6F740385, "movdqa xmm0, xmmword ptr [0x6f966180]"),
    (0x6F740398, "movdqa xmm0, xmmword ptr [0x6f966170]"),
    (0x6F7403A9, "movdqa xmm0, xmmword ptr [0x6f966160]"),
    (0x6F7403A5, "mov eax, dword ptr [ecx + 0x60]"),
    (0x6F7403BB, "mov eax, dword ptr [ecx + 0x6c]"),
    (0x6F7403BE, "mov ecx, dword ptr [ecx + 0x68]"),
    (0x6F7403DE, "mov eax, dword ptr [ecx + 0x99c]"),
    (0x6F7403E4, "mov ecx, dword ptr [eax + 0x14]"),
    (0x6F7403E7, "mov eax, dword ptr [eax + 0x10]"),
    (0x6F7403CF, "shl esi, cl"),
    (0x6F740410, "or cx, word ptr [eax + edx]"),
    (0x6F740426, "mov eax, dword ptr [esi + 0x2c]"),
    (0x6F740433, "and ecx, 0xfff"),
    (0x6F74043C, "not ecx"),
    (0x6F74044A, "mov al, byte ptr [eax + 0x6fb6a6a8]"),
    (0x6F740453, "mov byte ptr [edi + ebx], al"),
    (0x6F74046C, "add ebx, dword ptr [edi + 0xb4]"),
    (0x6F740475, "jl 0x6f740376"),
]
okA = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQA)
check("D1.setmode", okA,
      "支 A（设置模式）＝movdqa 三常量 [0x6f966180]/[0x6f966170]/[0x6f966160]（位掩码表）→"
      "[vc+0x99c+0x60]−1/[+0x6c]−1/[+0x68] 配置界钳→`shl esi, cl`（[+0x14] 位偏移·"
      "[+0x10]/[+0x14] 表基偏移算式 ×12×4）→`or cx, word [eax+edx]`（[vc+0x99c+0x30] "
      "表项位选）→test ax,cx 三入口 {查表[edx]／第二表 word[..+0x2c+..] and 0xfff not→"
      "[edx+4]／[edx+8]}→`mov al, byte [eax+0x6fb6a6a8]`＝**色表 [0x6fb6a6a8] 基址查字节**"
      "→`mov byte [edi+ebx], al` 写 [0x9b4] 渐变缓冲·外环 ebx += [vc+0xb4] 行推进")


# ---------- 支 B（缺省 memset） ----------
s2 = ins_map(0x6F74047D, 0x50)
SEQB = [
    (0x6F740494, ("movzx", "eax, byte ptr [0x6fb6a6ac]")),
    (0x6F7404A0, ("imul", "eax, eax, 0x1010101")),
    (0x6F7404AE, ("rep stosd", "dword ptr es:[edi], eax")),
    (0x6F7404B5, ("rep stosb", "byte ptr es:[edi], al")),
    (0x6F7404C0, ("add", "ebx, dword ptr [edi + 0xb4]")),
]
okB = all(s2.get(a) == e for a, e in SEQB)
check("D2.default", okB,
      "支 B（缺省·[vc+0x99c]==0）＝`movzx eax, byte [0x6fb6a6ac]`（**缺省填充字节静态源**）→"
      "`imul eax, eax, 0x1010101`（四字节重复）→`rep stosd`＋`rep stosb` 行 memset 缺省色"
      "→ebx += [vc+0xb4] 行推进")


# ---------- extent 复验 ----------
blob = rb(0x6F7400F0, 0x410)
outs = []
for x in md.disasm(blob, 0x6F7400F0):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D3.extent", len(blob) == 0x410 and len(outs) == 331
      and outs[-1][0] == 0x6F7404FB and rb(0x6F7404FB, 1) == b"\xc3",
      "1036B·裸 ret @0x6f7404fb（c3）·331 条（复验一致）＝FUN_6f7400f0 own-body 全形静态面齐"
      "（前段 R167＋收集环/渐变头 R168＋渐变应用段本刀）")


# ---------- D4 caller 复验 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F7400F0
hits = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
            hits.append(site)
check("D4.e8", hits == [0x6F73FBDA],
      f"FUN_6f7400f0 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fb90 帧驱动体内（复验＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与语义闭环")
emit("  FUN_6f725030＝增补九 B9 既档（块矩形）＝引用不重证（支 A 前置既钉）")
emit("  [vc+0x99c] 设置域＝增补九 J1 旗标族语境（+0x99c 门/R168 段头既钉）")
emit("  [0x6f966180]/[0x6f966170]/[0x6f966160]＝.rdata 位掩码三常量（本刀新钉）；")
emit("  [0x6fb6a6a8] 色表基／[0x6fb6a6ac] 缺省填充字节＝同带静态数据族（0x6fb6a624 开关")
emit("    邻区·增补九 A1 既档区段）＝新钉")
emit("  语义闭环＝[0x9b4] 缓冲按帧填充（本段）→FUN_6f73fc30 渐变混合体逐帧朝 [0x9c4] 侧")
emit("    靠近（R165/R166 既钉）＝「设置色→渐变过渡」完整链")
emit("  FUN_6f7400f0 own-body 全形静态面齐＝前段 R167＋收集环/渐变头 R168＋渐变应用段本刀")


# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
