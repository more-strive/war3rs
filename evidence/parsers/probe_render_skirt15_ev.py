# -*- coding: utf-8 -*-
"""RENDER-SKIRT15-EV 探针（render worldrender 台账 R171）：R170 沿留②闭合＝
FUN_6f740500 后段核心静态面＝钳制列/行组＋4×2 邻域均值采样环（mod 4 舍入）＝
渐变缓冲空间平滑体；微环细节沿留。

用法：
  python -I evidence/parsers/probe_render_skirt15_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt15_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt15_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝后段核心静态面全库零在档〔R170 前段既钉＝引用〕＝空洞＝本刀补后段
核心。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  后段核心＝①**钳制列/行组**（0x6f740640..720）：x0−1/x0/x0+1/x0+2/x0+3 列各自钳
     [0,[vc+0xb4)−1]、y0 同族钳 [vc+0xb8)−1＝**3×3 邻域采样窗坐标组**（[ebp-0x70/-0x68/
     -0x78/-0x74/-0x64/-0x6c] 等九域）②**4×2 邻域均值采样环**（0x6f740720 起）：
     esi=[ebp+ebx*4-0x58]/eax=[ebp+ebx*4-0x5c]（四列基址组索引）×两行（edi/edx 钳行）
     →movzx 四采样→add 求和→`cdq; and edx, 3`（**除 4 舍入补偿**）→第二组＝
     **4×2 邻域均值**＝渐变缓冲空间平滑。
  语义＝FUN_6f740500＝渐变缓冲列基址准备（R170 前段）＋**空间平滑滤波**（本刀后段
     核心）＝cliff 模型 pass 渐变缓冲平滑 pass（渐变链：fc30 混合→740500 平滑）。
  微环细节（0x6f74074a 之后写回/行推进）＝沿留另批。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt15-ev.txt")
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


# ---------- 后段核心钉 ----------
s1 = ins_map(0x6F74065A, 0x110)
SEQ1 = [
    (0x6F740660, ("imul", "ecx, edx")),
    (0x6F740663, ("add", "ecx, esi")),
    (0x6F740665, ("mov", "dword ptr [ebp - 0x48], ecx")),
    (0x6F740676, ("mov", "edx, dword ptr [ebx + 0xb4]")),
    (0x6F740680, ("lea", "ecx, [edx - 1]")),
    (0x6F74069D, ("lea", "edi, [ecx - 1]")),
    (0x6F7406BB, ("lea", "ecx, [edx - 1]")),
    (0x6F7406F5, ("lea", "ecx, [edx - 1]")),
    (0x6F740711, ("lea", "eax, [ecx - 1]")),
    (0x6F740720, ("mov", "esi, dword ptr [ebp + ebx*4 - 0x58]")),
    (0x6F740724, ("mov", "eax, dword ptr [ebp + ebx*4 - 0x5c]")),
    (0x6F74072B, ("movzx", "ebx, byte ptr [esi + edi]")),
    (0x6F74072F, ("movzx", "edi, byte ptr [eax + edi]")),
    (0x6F740733, ("movzx", "eax, byte ptr [eax + edx]")),
    (0x6F740737, ("movzx", "ecx, byte ptr [esi + edx]")),
    (0x6F74073B, ("add", "ecx, edi")),
    (0x6F74073D, ("add", "eax, ecx")),
    (0x6F740742, ("add", "eax, ebx")),
    (0x6F740744, ("cdq", "")),
    (0x6F740745, ("and", "edx, 3")),
    (0x6F740748, ("add", "eax, edx")),
    (0x6F74074A, ("mov", "edx, dword ptr [ebp + ecx*4 - 0x5c]")),
]
ok1 = all(s1.get(a) == e for a, e in SEQ1)
check("D1.smooth", ok1,
      "后段核心＝①**钳制列/行组**（0x6f740640..720）：x0−1..x0+3 列各自钳 [0,[vc+0xb4)−1]、"
      "行同族钳 [vc+0xb8)−1＝**3×3 邻域采样窗坐标组**（[ebp-0x70/-0x68/-0x78/-0x74/-0x64/"
      "-0x6c] 等域）②**4×2 邻域均值采样环**（0x6f740720 起）：esi=[ebp+ebx*4-0x58]/"
      "eax=[ebp+ebx*4-0x5c]（四列基址组索引）×两行（edi/edx 钳行）→movzx 四采样→add "
      "求和→`cdq; and edx, 3`（**除 4 舍入补偿**）→第二组＝**4×2 邻域均值**＝渐变缓冲"
      "**空间平滑滤波**（语义＝cliff 模型 pass 渐变缓冲平滑 pass·渐变链 fc30 混合→"
      "740500 平滑）")


# ---------- extent 复验 ----------
blob = rb(0x6F740500, 0x580)
outs = []
for x in md.disasm(blob, 0x6F740500):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D2.extent", len(blob) == 0x580 and len(outs) == 444
      and outs[-1][0] == 0x6F740A76 and rb(0x6F740A76, 1) == b"\xc3",
      "1399B·裸 ret @0x6f740a76（c3）·444 条（R166/R170 既钉复跑一致）＝微环细节"
      "（0x6f74074a 之后写回/行推进）沿留另批")


# ---------- D3 caller 复验 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F740500
hits = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
            hits.append(site)
check("D3.e8", hits == [0x6F740083],
      f"FUN_6f740500 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fe30 尾四连站（R159/R170 "
      "既钉复跑＝唯一调用者）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  旗位 3 门→本刀空间平滑＝渐变链闭环（fc30 置位→740500 门消费→平滑）＝R166/R170 既钉 join")
emit("  [vc+0x9c4] 渐变缓冲基＝R165/R166 既钉（工作缓冲对 B 侧）＝采样窗基址既钉 join")
emit("  cookie 0x6fb6a774＝e0134 ④ 既档（SEH cookie 形）＝引用不重证")
emit("  FUN_6f725030＝增补九 B9 既档（块矩形）＝引用不重证（前段既钉）")
emit("  沿留＝微环细节（0x6f74074a 之后写回/行推进）／FUN_6f730a70／FUN_6f73fe30＝大件族维持")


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
