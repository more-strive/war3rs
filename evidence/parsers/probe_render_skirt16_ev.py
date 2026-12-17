# -*- coding: utf-8 -*-
"""RENDER-SKIRT16-EV 探针（render worldrender 台账 R172）：R171 大件族拆段续启＝
FUN_6f73fe30 前段静态面（双帧矩形差分渐变区遍历·clip/旗门 0xc/交集三段）。

用法：
  python -I evidence/parsers/probe_render_skirt16_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt16_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt16_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝前段静态面全库零在档〔R159 增补二十三 D 只钉尾段·R171 大件族拆段续启〕
＝空洞维持。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe
启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  前段三段＝①帧首清零（fe3a..78）：[ebp-0x24]/[-0x20]=0＋texel 界 [esi+0xb8]<<2/
     [esi+0xb4]<<2＋movdqu [esi+0x258] 帧矩形乙清零（R159 既钉）②条目遍历 clip
     （fe80..ff30）：FUN_6f725030（B9 既档）取条目块矩形→与全局累积矩形 [esi+0x264/
     0x260/0x25c/0x258] 四向 cmovg/cmovl clip→`movdqu [esi+0x258], xmm0` 写回＝
     **clip 后矩形更新帧乙** ③旗门＋交集（ff52..8a）：`mov al,[eax+0x4e]; test al,0xc`
     ＝**旗位 2+3 同置门**（位 2＝R162 and 0xfb 清·位 3＝R166 or 8 置·双域对合）→
     与帧矩形甲 [esi+0x248]（fe48 既钉）四向 cmov＝**矩形交集**＝双帧矩形差分渐变区
     计算（甲=上帧/乙=本帧·差分＝渐变过渡区·ff8a 后写回段沿留另批）。
  extent＝[0x6f73fe30,0x6f7400a5) 621B 全形（R159/R168 既钉复验）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt16-ev.txt")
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


# ---------- 前段钉 ----------
s1 = ins_map(0x6F73FE30, 0x15C)
SEQ1 = [
    (0x6F73FE3A, "mov dword ptr [ebp - 0x24], 0"),
    (0x6F73FE48, "lea ebx, [esi + 0x248]"),
    (0x6F73FE52, "mov eax, dword ptr [esi + 0xb8]"),
    (0x6F73FE5E, "mov eax, dword ptr [esi + 0xb4]"),
    (0x6F73FE74, "movdqu xmmword ptr [ebx], xmm0"),
    (0x6F73FE78, "movdqu xmmword ptr [esi + 0x258], xmm0"),
    (0x6F740530 - 0x6F740530 + 0x6F73FE80, "cmp dword ptr [esi + 0x9d0], eax"),
    (0x6F73FEBD, "call 0x6f725030"),
    (0x6F73FEED, "mov eax, dword ptr [esi + 0x264]"),
    (0x6F740000 - 0x6F740000 + 0x6F73FF00, "mov eax, dword ptr [esi + 0x260]"),
    (0x6F73FF11, "mov eax, dword ptr [esi + 0x25c]"),
    (0x6F73FF1F, "mov eax, dword ptr [esi + 0x258]"),
    (0x6F73FF41, "movdqu xmmword ptr [esi + 0x258], xmm0"),
    (0x6F73FF52, "mov al, byte ptr [eax + 0x4e]"),
    (0x6F73FF55, "test al, 0xc"),
    (0x6F73FF57, "je 0x6f73ffa9"),
    (0x6F73FF5C, "cmp dword ptr [ebx + 0xc], ecx"),
    (0x6F73FF5F, "mov edx, dword ptr [ebp - 0x1c]"),
    (0x6F73FF62, "cmovg ecx, dword ptr [ebx + 0xc]"),
    (0x6F73FF66, "cmp dword ptr [ebx + 8], edx"),
    (0x6F73FF6C, "cmovg edx, dword ptr [ebx + 8]"),
    (0x6F73FF73, "mov esi, dword ptr [ebp - 4]"),
    (0x6F73FF76, "cmovl edi, dword ptr [ebx + 4]"),
    (0x6F73FF7A, "cmp dword ptr [ebx], esi"),
    (0x6F73FF7C, "mov dword ptr [ebp - 0x40], ecx"),
    (0x6F73FF7F, "cmovl esi, dword ptr [ebx]"),
]
ok1 = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ1)
check("D1.front", ok1,
      "前段三段＝①帧首清零（fe3a..78）：[ebp-0x24]/[-0x20]=0＋texel 界 [esi+0xb8]<<2/"
      "[esi+0xb4]<<2＋movdqu [esi+0x258] 帧矩形乙清零（R159 既钉）②条目遍历 clip "
      "（fe80..ff30）：FUN_6f725030（B9 既档）取条目块矩形→与全局累积矩形 [esi+0x264/"
      "0x260/0x25c/0x258] 四向 cmovg/cmovl clip→`movdqu [esi+0x258], xmm0` 写回＝"
      "**clip 后矩形更新帧乙** ③旗门＋交集（ff52..8a）：`mov al,[eax+0x4e]; test al,0xc`"
      "＝**旗位 2+3 同置门**（位 2＝R162 and 0xfb 清·位 3＝R166 or 8 置·双域对合）→"
      "与帧矩形甲 [esi+0x248]（fe48 既钉）四向 cmov＝**矩形交集**＝双帧矩形差分渐变区"
      "计算（甲=上帧/乙=本帧·差分＝渐变过渡区·ff8a 后写回段沿留另批）")


# ---------- extent 全形复验 ----------
blob = rb(0x6F73FE30, 0x275)
outs = []
for x in md.disasm(blob, 0x6F73FE30):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D2.extent", len(blob) == 0x275 and len(outs) == 190
      and outs[-1][0] == 0x6F7400A4 and rb(0x6F7400A4, 1) == b"\xc3",
      "621B·裸 ret @0x6f7400a4（c3）·190 条（R159「197+ 条」口径为粗估·机器读数 190）＝"
      "own-body 全形（前段 R172 本刀＋尾段 R159 既钉）")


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
      f"FUN_6f73fe30 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fb90 帧驱动体内（R155/R163 "
      "既钉复跑＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f725030＝增补九 B9 既档（块矩形）＝引用不重证")
emit("  旗 [obj+0x4e]&0xc＝位 2+3 同置门＝R162 旗清 and 0xfb＋R166 or 8 置位双域对合")
emit("  帧矩形甲 [esi+0x248]／帧矩形乙 [esi+0x258]＝R159 既钉（movdqu 清零站）")
emit("  全局累积矩形 [esi+0x258..0x264]＝增补二十三 D 既钉")
emit("  沿留＝ff8a 后写回段（交集结果回写/尾段联动）＝沿留另批／FUN_6f730a70／")
emit("    FUN_6f740500 后段微环＝大件族维持")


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
