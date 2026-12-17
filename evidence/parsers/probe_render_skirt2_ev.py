# -*- coding: utf-8 -*-
"""RENDER-SKIRT2-EV 探针（render worldrender 台账 R158）：R155 沿留①闭合＝
FUN_6f740a80 own-body 全形（R155 沿留①「全库零在档按需件」；调度续跑令第二次授权接续）。

用法：
  python -I evidence/parsers/probe_render_skirt2_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt2_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt2_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝FUN_6f740a80 全库零在档〔仅 R155 e0300.md 增补二十三沿留提及〕＝空洞
成立；FUN_6f741330＝e0300 增补（SPLAT-EV）E 节在档已落码＝引用不重证。零 REA job
〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期
探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 FUN_6f740a80 [0x6f740a80,0x6f740ab7) 55B 裸 ret·ecx=ctx·零外呼除尾站＝
     **0xa0 步叠层槽条目旗选遍历体**：edi=[+0x2c8]（条目计数）/esi=[+0x2cc]（数组基址）；
     逐条目（步长 0xa0）查 [条目+4] 字节旗位 0（0x01）与位 2（0x04）**同置**才
     thiscall FUN_6f741330(ctx, 条目)（E 节逐顶点色·V9/V10 对拍既档）＝帧驱动
     FUN_6f73fb90 的叠层槽逐顶点色刷新臂（R155 D2 call 面末站对合）。
  D2 caller 三通道：E8 恰 1＝0x6f73fc12∈FUN_6f73fb90（R155 D2 钉值对合）＋
     E9 零＋imm32 绝对引用零。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt2-ev.txt")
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


# ---------- D1 FUN_6f740a80 extent/指令钉（[0x6f740a80,0x6f740ab7) 55B 裸 ret） ----------
blob = rb(0x6F740A80, 0x3F)
s1 = ins_map(0x6F740A80, 0x37)
check("D1.extent", len(blob) == 0x3F and s1.get(0x6F740AB6) == ("ret", "")
      and rb(0x6F740AB6, 1) == b"\xc3" and blob[0x37:0x3F] == b"\xcc" * 8,
      "55B·裸 ret @0x6f740ab6（c3）·尾随 cc×8·sha="
      + hashlib.sha256(blob[:0x37]).hexdigest()[:16] + "…")
check("D1.fields", s1.get(0x6F740A81) == ("mov", "ebx, ecx")
      and s1.get(0x6F740A85) == ("mov", "edi, dword ptr [ebx + 0x2c8]")
      and s1.get(0x6F740A8B) == ("mov", "esi, dword ptr [ebx + 0x2cc]")
      and s1.get(0x6F740A91) == ("test", "edi, edi")
      and s1.get(0x6F740A93) == ("je", "0x6f740ab3"),
      "edi=[+0x2c8] 条目计数／esi=[+0x2cc] 数组基址；计数 0 早退")
check("D1.flags", s1.get(0x6F740A95) == ("mov", "eax, dword ptr [esi + 4]")
      and s1.get(0x6F740A99) == ("test", "al, 1")
      and s1.get(0x6F740A9D) == ("test", "al, 4"),
      "逐条目查 [条目+4] 字节旗位 0（0x01）与位 2（0x04）——两 test 同过才调用")
check("D1.call", s1.get(0x6F740AA1) == ("push", "esi")
      and s1.get(0x6F740AA2) == ("mov", "ecx, ebx")
      and s1.get(0x6F740AA4) == ("call", "0x6f741330"),
      "thiscall FUN_6f741330(ctx, 条目)＝E 节逐顶点色（e0300 增补（SPLAT-EV）E 在档·V9/V10 对拍＝引用不重证）")
check("D1.stride", s1.get(0x6F740AA9) == ("add", "esi, 0xa0")
      and s1.get(0x6F740AAF) == ("test", "edi, edi")
      and s1.get(0x6F740AB1) == ("jne", "0x6f740a95"),
      "条目步长 0xa0（0xa0 槽池记录·增补（SPLAT-EV）/增补十六 C 生态对合）；dec edi 前置计数递减")


# ---------- D2 caller 三通道 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
t = 0x6F740A80
for opcode, label, expect in ((0xE8, "call", [0x6F73FC12]), (0xE9, "jmp", [])):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == opcode:
            rel = struct.unpack_from("<i", raw_text, i + 1)[0]
            site = sva + i
            if site + 5 + rel == t:
                hits.append(site)
    check(f"D2.{label}", hits == expect,
          f"{label} 站：{[hex(x) for x in hits]}"
          + ("（∈FUN_6f73fb90＝R155 D2 call 面末站钉值对合）" if label == "call" else ""))
pat = struct.pack("<I", t)
n_imm, start = 0, 0
while True:
    i = raw_text.find(pat, start)
    if i < 0:
        break
    n_imm += 1
    start = i + 1
check("D2.imm32", n_imm == 0, "imm32 绝对引用零站（负结论第二通道）")


# ---------- J 在档/零在档 join ----------
emit("")
emit("[J] 在档引用 vs 沿留闭合")
emit("  FUN_6f741330＝e0300.md 增补（SPLAT-EV）E 节在档（逐顶点色·V9/V10 对拍）＋已由")
emit("    SPLAT-W2 消费落码 vertex_color::fill_vertex_colors＝引用不重证")
emit("  0x6f73fc12 站＝R155 e0300.md 增补二十三 D2 call 面末站钉值对合（本域既钉）")
emit("  0xa0 步条目数组／[条目+4] 位旗＝e0300 增补（SPLAT-EV）旗体系＋增补十六 C 槽池生态对合")
emit("  ctx+0x2c8/0x2cc＝terrain ctx 域图新址（增补九 ctx 域图未列＝本刀补钉）")
emit("  FUN_6f740a80 own-body＝R155 沿留①就此闭合（全库零在档→本刀登记）")
emit("  R155 沿留②（6f740500/6f7400f0/6f73fc30 own-body）③（双容器布局）④（73fe30 全形）")
emit("    ＝维持沿留（本续刀只取①）")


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
