# -*- coding: utf-8 -*-
"""RENDER-SKIRT17-EV 探针（render worldrender 台账 R173）：R172 沿留②闭合＝
FUN_6f73fe30 写回段静态面（交集回写帧甲→旗位 2 清→双容器 reserve→尾四连＝既有钉值
串联复验）＝FUN_6f73fe30 own-body 全形静态面齐（前段 R172＋写回段本刀＋尾段 R159 既钉）。

用法：
  python -I evidence/parsers/probe_render_skirt17_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt17_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt17_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝写回段静态面全库零在档〔R172 前段既钉＋R159 尾段既钉＝引用〕＝空洞＝
本刀串联补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe
启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  写回段（0x6f73ff8a..0x6f7400a5）＝①交集矩形回写帧矩形甲（ff8a..98＝movdqu [ebx],
     xmm0·ebx=[esi+0x248]·R172 D1 ③ 既钉交集结果）②旗位 2 清（ff9c..a5＝`and byte
     [eax+0x4e], 0xfb`＝**R162 既钉站 0x6f73ffa5 复验**）③对象表推进（ffa9..b6＝
     [ebp-0x14] 计数循环回 0x6f73fe90）④双容器 reserve（ffbc..31＝w/h 门→w×h→容器 A
     [esi+0x268]/容器 B [esi+0x278] 同构·FUN_6f031430 粒度缺省＋FUN_6f0355e0 扩容
     ＝**R159 增补三十既钉复验**）⑤尾四连（0x6f740081..a4＝call 6f740500→6f71e670→
     6f715ae0→6f742500＝**R159 D4 既钉复验**）＝**全形静态面齐**。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt17-ev.txt")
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


# ---------- 写回段钉 ----------
s1 = ins_map(0x6F73FF8A, 0x11B)
SEQ1 = [
    (0x6F73FF8A, ("mov", "dword ptr [ebp - 0x4c], eax")),
    (0x6F73FF93, ("movdqu", "xmm0, xmmword ptr [ebp - 0x4c]")),
    (0x6F73FF98, ("movdqu", "xmmword ptr [ebx], xmm0")),
    (0x6F73FFA5, ("and", "byte ptr [eax + 0x4e], 0xfb")),
    (0x6F73FFB6, ("jb", "0x6f73fe90")),
    (0x6F73FFBC, ("mov", "eax, dword ptr [esi + 0x264]")),
    (0x6F73FFE4, ("imul", "edi, eax")),
    (0x6F73FFE7, ("lea", "ecx, [esi + 0x268]")),
    (0x6F740001, ("call", "0x6f031430")),
    (0x6F740026, ("call", "0x6f0355e0")),
    (0x6F740031, ("mov", "dword ptr [ecx + 4], edi")),
    (0x6F740034, ("lea", "ecx, [esi + 0x278]")),
    (0x6F740083, ("call", "0x6f740500")),
    (0x6F74008A, ("call", "0x6f71e670")),
    (0x6F740091, ("call", "0x6f715ae0")),
    (0x6F740099, ("call", "0x6f742500")),
    (0x6F7400A4, ("ret", "")),
]
ok1 = all(s1.get(a) == e for a, e in SEQ1)
check("D1.wback", ok1,
      "写回段全形＝①交集矩形回写帧矩形甲（movdqu [ebx], xmm0·ebx=[esi+0x248]＝R172 D1 ③ "
      "交集结果写回）②**旗位 2 清**（and byte [eax+0x4e], 0xfb＝**R162 既钉站 0x6f73ffa5 "
      "复验**）③对象表推进（[ebp-0x14] 计数循环回 0x6f73fe90）④**双容器 reserve**（w/h 门"
      "→w×h→容器 A [esi+0x268]/容器 B [esi+0x278] 同构＝FUN_6f031430 粒度缺省＋FUN_6f0355e0 "
      "扩容＝**R159 增补三十既钉复验**）⑤尾四连（call 6f740500→6f71e670→6f715ae0→6f742500"
      "＝**R159 D4 既钉复验**）＝**全形静态面齐**")


# ---------- extent 全形复验 ----------
blob = rb(0x6F73FE30, 0x275)
outs = []
for x in md.disasm(blob, 0x6F73FE30):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D2.extent", len(blob) == 0x275 and len(outs) == 190
      and outs[-1][0] == 0x6F7400A4 and rb(0x6F7400A4, 1) == b"\xc3",
      "621B·裸 ret @0x6f7400a4（c3）·190 条（R172 既钉复跑一致）＝FUN_6f73fe30 own-body "
      "全形静态面齐（前段 R172＋写回段本刀＋尾段 R159 既钉）")


# ---------- D3 caller 复验 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F73FE30
hits = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
            hits.append(site)
check("D3.e8", hits == [0x6F73FC19],
      f"FUN_6f73fe30 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fb90 帧驱动体内（R155/R163/"
      "R172 既钉复跑＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f031430/FUN_6f0355e0＝e0213 既档（粒度缺省/扩容原语）＝引用不重证（复验）")
emit("  旗清站 0x6f73ffa5＝R162 D4 既钉复验（and 0xfb＝位 2 清·0xc 门消耗后清）")
emit("  双容器 [esi+0x268]/[esi+0x278]＝R159 增补三十布局既钉（复验）")
emit("  尾四连＝R159 D4 既钉复验（6f740500 平滑→6f71e670 混合核→6f715ae0 羽化→6f742500 分派）")
emit("  FUN_6f73fe30 own-body 全形静态面齐＝前段 R172＋写回段本刀＋尾段 R159 既钉")
emit("  沿留＝FUN_6f730a70（>0x800）／FUN_6f740500 后段微环＝大件族维持拆段另批")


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
