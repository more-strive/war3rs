# -*- coding: utf-8 -*-
"""RENDER-SKIRT10-EV 探针（render worldrender 台账 R166）：R165 沿留①闭合＝
FUN_6f73fc30 own-body 全形转录（后段三环判读＋渐变语义闭环）＋R165 表述精化勘正落档。

用法：
  python -I evidence/parsers/probe_render_skirt10_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt10_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt10_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝后段静态面全库零在档〔R165 增补三十一已闭前段＝引用〕＝空洞＝本刀补
后段＋全形闭环。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe
启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  勘正一笔（落档）：R165 增补三十一 A 节「R159 双容器消费链实证」表述精化＝FUN_6f73fc30
     消费的 A/B 双缓冲基＝[vc+0x9b4]/[vc+0x9c4] 渐变工作缓冲对（新域·非 R159 容器
     A/B 族 [0x270]/[0x280]）＝本体后段（D2）无任何 [0x268..0x287] 容器域访问实证。
  D1 后段三环＝①混合内环尾（0x6f73fd43..53）：差值下钳 −alpha（cmovl [ebp-0x18]）→
     `add bl, cl; mov [edx], bl`＝**A 侧字节 += 钳后差值＝A 缓冲自更新朝 B 靠近**（每
     texel 一步）②行推进（fd55..75）：A/B 基各 += [vc+0xb4]（texel 行宽）·行数递减
     ③**ShadowPixel 块旗标环**（fd77..fe04）：对象旗 &8 置位才走·块矩形 [obj+0x30/34]
     钳制（min/max·负→0）→基 `[vc+0x104]`＋步 0x94 块记录·逐块 `or byte [..+0x4e], 8`
     ＝**块级脏标记传播**（与 R162 6f7217b0「块+0x78 反清」同数组族）④对象表推进
     （fe06..1b）＝[ebp-0x14] 计数循环回 0x6f73fc70。
  D2 全形复验＝extent [0x6f73fc30,0x6f73fe28) 504B 裸 ret·172 条（R165 既钉复跑）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt10-ev.txt")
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


# ---------- D1 后段三环 ----------
s1 = ins_map(0x6F73FD43, 0xE5)
SEQ1 = [
    (0x6F73FD43, "cmp ecx, dword ptr [ebp - 0x18]"),
    (0x6F73FD46, "cmovl ecx, dword ptr [ebp - 0x18]"),
    (0x6F73FD4D, "add bl, cl"),
    (0x6F73FD4F, "mov byte ptr [edx], bl"),
    (0x6F73FD61, "mov eax, dword ptr [eax + 0xb4]"),
    (0x6F73FD7A, "test byte ptr [eax + 0x4e], 8"),
    (0x6F73FD84, "mov ecx, dword ptr [eax + 0x34]"),
    (0x6F73FD87, "mov eax, dword ptr [eax + 0x30]"),
    (0x6F73FDCA, "cmp ecx, edi"),
    (0x6F73FDC4, "add edx, dword ptr [eax + 0x104]"),
    (0x6F73FDBB, "imul edx, eax, 0x94"),
    (0x6F73FDF2, "or byte ptr [eax], 8"),
    (0x6F73FDF5, "lea eax, [eax + 0x94]"),
    (0x6F73FE15, "cmp ecx, dword ptr [ebx + 0x9d0]"),
    (0x6F73FE1B, "jb 0x6f73fc70"),
]
ok1 = all(s1.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ1)
check("D1.tail", ok1,
      "后段三环＝①混合内环尾：差值下钳 −alpha（cmovl [ebp-0x18]）→`add bl, cl; "
      "mov [edx], bl`＝**A 侧字节 += 钳后差值＝A 缓冲自更新朝 B 靠近**（每 texel 一步）"
      "②行推进：A/B 基各 += [vc+0xb4]（texel 行宽）·行数递减③**ShadowPixel 块旗标环**："
      "对象旗 &8 置位才走·块矩形 [obj+0x30]/[obj+0x34] 钳制→基 [vc+0x104]＋步 0x94 块"
      "记录·逐块 `or byte [..+0x4e], 8`＝**块级脏标记传播**（与 R162 FUN_6f7217b0 "
      "「块+0x78 反清」同数组族·步 0x94 对合）④对象表推进＝[ebp-0x14] 计数循环回 0x6f73fc70")

# 本体后段无 [0x268..0x287] 容器域访问（勘正证据·后段窗扫描）
cont_hit = any("0x268" in o or "0x270" in o or "0x278" in o or "0x280" in o
               for _, (m, o) in s1.items())
check("D1.nocontainer", not cont_hit,
      "后段窗 [0x6f73fd43,0x6f73fe28) 零 [reg+0x268..0x280] 容器域访问＝"
      "**勘正证据：本体消费＝[0x9b4]/[0x9c4] 渐变工作缓冲对（非 R159 容器 A/B 族）**")


# ---------- D2 全形复验（R165 既钉复跑） ----------
blob = rb(0x6F73FC30, 0x1FA)
outs = []
for x in md.disasm(blob, 0x6F73FC30):
    outs.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
check("D2.extent", len(blob) == 0x1FA and len(outs) == 172
      and outs[-1][0] == 0x6F73FE27 and rb(0x6F73FE27, 1) == b"\xc3",
      "504B·裸 ret @0x6f73fe27（c3）·172 条（R165 既钉复跑一致）")


# ---------- D3 caller 复验 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F73FC30
hits = []
for i in range(len(raw_text) - 5):
    if raw_text[i] == 0xE8:
        site = sva + i
        if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
            hits.append(site)
check("D3.e8", hits == [0x6F73FBE1],
      f"FUN_6f73fc30 E8 站＝{[hex(x) for x in hits]}＝FUN_6f73fb90 体内（R165 既钉复验）")


# ---------- J join ----------
emit("")
emit("[J] 勘正与 join")
emit("  勘正（落档）＝R165 增补三十一 A 节「R159 双容器消费链实证」表述精化＝FUN_6f73fc30")
emit("    消费的 A/B 双缓冲基＝[vc+0x9b4]/[vc+0x9c4] 渐变工作缓冲对（新域）＝非 R159 容器")
emit("    A/B 族 [0x270]/[0x280]（后段窗零容器域访问实证）；R159 容器族消费方＝羽化体/")
emit("    混合核/填充体（R159 普查既钉）不变")
emit("  0xf0 哨兵＝R162 FUN_6f73de70 层键哨兵同源（本体前段 [ebp-1]=0xf0 初值）＝既钉对合")
emit("  [vc+0x104] 步 0x94 块记录族＝R162 FUN_6f7217b0「块+0x78 反清」既钉对合")
emit("  FUN_6f737470 逐 cell 门（w41 R3 既档）＝7377b0 双门零支＝同带生态（站级 join）")
emit("  R165 沿留①就此闭合＝own-body 全形静态面（前段 R165＋后段本刀）")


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
