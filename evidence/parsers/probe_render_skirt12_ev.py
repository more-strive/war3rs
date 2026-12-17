# -*- coding: utf-8 -*-
"""RENDER-SKIRT12-EV 探针（render worldrender 台账 R168）：R167 沿留②闭合＝
FUN_6f7400f0 后段双环体静态面（[vc+0x9cc] 帧块集收集环＋对象表第二遍渐变应用头）。

用法：
  python -I evidence/parsers/probe_render_skirt12_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt12_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt12_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝后段静态面全库零在档〔R167 前段既钉＝引用〕＝空洞＝本刀补后段。
零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 后段一＝[vc+0x9cc] 帧块集收集环（0x6f740218..a8）：块网格矩形内逐块记录
     （游标步 0x94·[vc+0x104] 基）→[vc+0x9cc] 容器 push（条目步 4＝dword 指针数组·
     [+4] 计数/[+0] 容量/[+8] 数组基/[+0xc] 粒度）·容量门→粒度零→**pow2 取整内联环**
     （and 自检 2 幂·≥0x40 钳 0x40＝FUN_6f031430 同款内联·既档形）→div 对齐补齐→
     call FUN_6f733af0（扩容原语·新 callee 沿留）→[数组+计数*4]=块记录指针＝**帧块集
     收集**（每次帧重建·前段清零站 [ebx+4]=0 对合）。
  D2 后段二＝对象表第二遍渐变应用头（0x6f7402cc..67）：[vc+0x99c] 门→word [..+0x3c]
     配置值→对象表 [vc+0x9d0]×[vc+0x9d4] 遍历：**旗 [obj+0x4c]&8**（0x4c 位 3·非 0x4e 族）
     →FUN_6f725030（B9 既档）块矩形→[vc+0xb4]×块列＋[vc+0x9b4] 渐变缓冲寻址（R165/R166
     既钉）→[vc+0x99c] 非零→call FUN_6f742ac0（新 callee 沿留）＝渐变应用段头。
  D3 extent＝[0x6f7400f0,0x6f7404fc) 1036B 裸 ret·331 条（复验）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt12-ev.txt")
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


# ---------- D1 [vc+0x9cc] 帧块集收集环 ----------
s1 = ins_map(0x6F740218, 0x98)
SEQ1 = [
    (0x6F740223, "mov eax, dword ptr [ebp - 0x44]"),
    (0x6F740226, "mov esi, dword ptr [ebx + 4]"),
    (0x6F74022A, "mov edi, dword ptr [eax + 0x104]"),
    (0x6F740230, "add edi, edx"),
    (0x6F740232, "cmp esi, dword ptr [ebx]"),
    (0x6F740236, "mov ecx, dword ptr [ebx + 0xc]"),
    (0x6F74023F, "cmp esi, 0x40"),
    (0x6F740247, "and eax, esi"),
    (0x6F740266, "mov dword ptr [ebx + 0xc], 0x40"),
    (0x6F740276, "div ecx"),
    (0x6F740283, "call 0x6f733af0"),
    (0x6F74028B, "mov eax, dword ptr [ebx + 8]"),
    (0x6F740294, "mov dword ptr [ebx + 4], eax"),
    (0x6F740297, "mov dword ptr [edx], edi"),
    (0x6F74029C, "add edx, 0x94"),
    (0x6F7402A8, "jne 0x6f740223"),
]
ok1 = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ1)
check("D1.collector", ok1,
      "[vc+0x9cc] 帧块集收集环＝块网格矩形内逐块记录（游标步 0x94·[vc+0x104] 基）→"
      "[vc+0x9cc] 容器 push（条目步 4＝dword 指针数组·[+4] 计数/[+0] 容量/[+8] 数组基/"
      "[+0xc] 粒度四域·前段清零站 [ebx+4]=0 对合＝每次帧重建）·容量门→粒度零→"
      "**pow2 取整内联环**（and 自检 2 幂·≥0x40 钳 0x40＝FUN_6f031430 同款内联既档形）→"
      "div 对齐补齐→call FUN_6f733af0（扩容原语·新 callee 沿留）→[数组+计数*4]=块记录"
      "指针＝**帧块集收集**")


# ---------- D2 对象表第二遍渐变应用头 ----------
s2 = ins_map(0x6F7402CC, 0xA0)
SEQ2 = [
    (0x6F7402CF, "mov eax, dword ptr [edi + 0x99c]"),
    (0x6F7402D9, "movzx eax, word ptr [eax + 0x3c]"),
    (0x6F7402E9, "cmp dword ptr [edi + 0x9d0], ecx"),
    (0x6F74030C, "test byte ptr [eax + 0x4c], 8"),
    (0x6F740331, "call 0x6f725030"),
    (0x6F74033C, "mov esi, dword ptr [ebp - 0x58]"),
    (0x6F74033F, "imul ebx, esi"),
    (0x6F740345, "add ebx, dword ptr [edi + 0x9b4]"),
    (0x6F74035A, "call 0x6f742ac0"),
]
ok2 = all(s2.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ2)
check("D2.gradient", ok2,
      "对象表第二遍渐变应用头＝[vc+0x99c] 门→word [..+0x3c] 配置值→对象表 [vc+0x9d0]×"
      "[vc+0x9d4] 遍历：**旗 [obj+0x4c]&8**（0x4c 位 3·非 0x4e 族＝另一旗域）→"
      "FUN_6f725030（B9 既档）块矩形→[vc+0xb4]×块列＋[vc+0x9b4] 渐变缓冲寻址（R165/R166 "
      "既钉）→[vc+0x99c] 非零→call FUN_6f742ac0（新 callee 沿留）＝渐变应用段头"
      "（0x6f740367 之后的混合应用体＝沿留另批）")


# ---------- D3 extent 复验 ----------
blob = rb(0x6F7400F0, 0x410)
outs = []
for x in md.disasm(blob, 0x6F7400F0):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D3.extent", len(blob) == 0x410 and len(outs) == 331
      and outs[-1][0] == 0x6F7404FB and rb(0x6F7404FB, 1) == b"\xc3",
      "1036B·裸 ret @0x6f7404fb（c3）·331 条（R166/R167 既钉复跑一致）")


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
      f"FUN_6f7400f0 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fb90 帧驱动体内（R155/R167 "
      "既钉复跑＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f031430 同款 pow2 内联＝e0213 定谳③既档形（粒度缺省器内联展开）＝引用不重证")
emit("  块记录步 0x94＝R162/R166/R167 三消费方既钉对合（第四方＝本刀收集环）")
emit("  旗 [obj+0x4c]&8＝0x4c 位域（非 0x4e 族）＝对象旗双域新发现（域图补钉）")
emit("  FUN_6f733af0/FUN_6f742ac0＝新 callee 零在档＝沿留按需")
emit("  FUN_6f737470 逐 cell 门（w41 R3 既档）＝同带生态（站级 join）")
emit("  沿留＝FUN_6f7400f0 渐变应用段（0x6f740367..4fb·另批）／FUN_6f740500（1399B）／")
emit("    FUN_6f730a70／FUN_6f73fe30＝大件族维持")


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
