# -*- coding: utf-8 -*-
"""RENDER-SKIRT6-EV 探针（render worldrender 台账 R162）：R161 沿留②″优先件＝
FUN_6f7376d4（pop 唯一 caller）own-body＝**勘正起点正名 FUN_6f7376e0＝e0300 事实⑥
「两编排体」既档·cliff 模型 pass**（extent 截断勘误一并落档）。

用法：
  python -I evidence/parsers/probe_render_skirt6_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt6_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt6_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝own-body 静态面全库零在档〔e0300 头部事实⑥/w41 R4 已载站级与业务名＝
引用不重证；R161 站级 0x6f7376d4＝int3 桩假起点〕＝空洞＝本刀补 own-body 全形＋pop 链
join＋勘正。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动
或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  勘正一笔（落档）：R161「FUN_6f7376d4（[0x6f7376d4,0x6f737786) 178B·站级）」两误＝
     ①0x6f7376d4 系 int3 桩非真起点（真起点 **0x6f7376e0＝e0300 事实⑥「两编排体
     FUN_6f7370a0/6e0」既档·业务名 cliff 模型 pass**）②extent 截断（转录至首 ret break
     漏 jbe 0x6f7377a9 出口段与第二循环＝真 extent [0x6f7376e0,0x6f7377af) 207B 裸 ret
     @0x6f7377ae）。
  D1 own-body 全形钉（207B）：可见门 FUN_6f73de20（w41 R3 既档）→发射序 FUN_6f0e38e0/
     FUN_6f0e38d0(2)（增补八既档·统计桶 2）→静态开关 [0x6fb6a624]（增补九 A1 邻域开关族·
     盘面 1 放行）→FUN_6f73de70→优先队列 pop 循环（[esi+0x170]/[esi+0x154]·FUN_6f720e20
     ＝R161 既钉·堆序键 byte [条目+4]·同层聚合）→FUN_6f73a830（w41 R4 既档三调之一）→
     FUN_6f7377b0→第二循环 [esi+0x110]×[esi+0x114] 逐条 FUN_6f737860（w41 R4 既档
     「cliff 模型 pass 逐视域体」）→共享尾 0x6f7377a9。
  D3 caller＝本体 E8 恰 2 {0x6f736995,0x6f7369cf（宿主站级待归）}＋E9/imm32 零；
     FUN_6f73de70 恰 1＝0x6f737713∈本体＝唯一调用者（own-body 零在档沿留）；
     FUN_6f7362f0 恰 5＝堆 sift 原语（pop 体站 0x6f720e56 既钉＋0x6f73de95∈FUN_6f73de70
     等共用）；FUN_6f7377b0 恰 3＝本体站＋FUN_6f737860 内两站（w41 R4 既档对合）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt6-ev.txt")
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


# ---------- 勘正：0x6f7376d4＝int3 桩／真起点 0x6f7376e0 ----------
b_pile = rb(0x6F7376D4, 12)
check("X1.pile", b_pile == b"\xcc" * 12,
      "0x6f7376d4..df＝int3 桩 12B（R161 站级地址＝桩非真起点·勘一）")
b_start = rb(0x6F7376E0, 3)
check("X1.truestart", b_start == b"\x55\x8b\xec",
      "真起点 0x6f7376e0（55 8b ec）＝e0300 事实⑥「两编排体 FUN_6f7370a0/6e0」既档名·"
      "业务名 cliff 模型 pass（w41 R3 既档·引用不重证）")


# ---------- D1 own-body 全形钉（[0x6f7376e0,0x6f7377af) 207B 裸 ret） ----------
blob = rb(0x6F7376E0, 0xCF)
s1 = ins_map(0x6F7376E0, 0xCF)
check("D1.extent", len(blob) == 0xCF and s1.get(0x6F7377AE) == ("ret", "")
      and rb(0x6F7377AE, 1) == b"\xc3" and blob[0xC9] == 0x5f,
      "207B·裸 ret @0x6f7377ae（c3）·尾随 cc＝0x6f7377af（下体 0x6f7377b0 序言 55 8b ec）·sha="
      + hashlib.sha256(blob[:0xCE]).hexdigest()[:16] + "…")
SEQ = [
    (0x6F7376E9, ("call", "0x6f73de20")),
    (0x6F7376F0, ("je", "0x6f7377aa")),
    (0x6F7376F9, ("call", "0x6f0e38e0")),
    (0x6F7376FE, ("mov", "ecx, 2")),
    (0x6F737703, ("call", "0x6f0e38d0")),
    (0x6F737708, ("cmp", "dword ptr [0x6fb6a624], 0")),
    (0x6F73770F, ("je", "0x6f737786")),
    (0x6F737713, ("call", "0x6f73de70")),
    (0x6F737718, ("cmp", "dword ptr [esi + 0x170], 1")),
    (0x6F737736, ("call", "0x6f720e20")),
    (0x6F737745, ("mov", "al, byte ptr [eax + 4]")),
    (0x6F73775F, ("call", "0x6f73a830")),
    (0x6F73776B, ("call", "0x6f7377b0")),
    (0x6F73777D, ("ja", "0x6f737730")),
    (0x6F737788, ("cmp", "dword ptr [esi + 0x110], edi")),
    (0x6F73779B, ("call", "0x6f737860")),
    (0x6F7377A9, ("pop", "edi")),
    (0x6F7377AE, ("ret", "")),
]
ok_seq = all(s1.get(a) == e for a, e in SEQ)
check("D1.seq", ok_seq,
      "全形序列钉＝可见门 6f73de20（w41 R3 既档）→发射序 6f0e38e0/6f0e38d0(2)（增补八既档·"
      "统计桶 2）→静态开关 [0x6fb6a624]（增补九 A1 邻域开关族·盘面 1 放行）→6f73de70→"
      "优先队列 pop 循环（[esi+0x170]/[esi+0x154]·6f720e20＝R161 既钉·堆序键 byte [条目+4]·"
      "同层聚合 edi 换层旗）→6f73a830（w41 R4 既档三调之一）→6f7377b0→第二循环 "
      "[esi+0x110]×[esi+0x114] 逐条 6f737860（w41 R4 既档「cliff 模型 pass 逐视域体」）→"
      "共享尾 0x6f7377a9")


# ---------- D3 caller 普查 ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
for t, name, expect in ((0x6F7376E0, "FUN_6f7376e0", [0x6F736995, 0x6F7369CF]),
                        (0x6F73DE70, "FUN_6f73de70", [0x6F737713]),
                        (0x6F7377B0, "FUN_6f7377b0", [0x6F73776B, 0x6F737895, 0x6F7378BC]),
                        (0x6F7362F0, "FUN_6f7362f0",
                         [0x6F720E56, 0x6F721A1D, 0x6F736380, 0x6F7367AC, 0x6F73DE95])):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE8:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
                hits.append(site)
    check(f"D3.{name}.e8", hits == expect,
          f"{name} E8 站＝{[hex(x) for x in hits]}"
          + ({0x6F7376E0: "＝恰 2（0x6f736995/0x6f7369cf 同带邻体·宿主站级待归沿留）",
              0x6F73DE70: "＝唯一调用者∈本体（own-body 零在档＝沿留按需）",
              0x6F7377B0: "＝本体站（本刀既钉）＋FUN_6f737860 内两站（w41 R4 既档逐视域体对合·"
                  "own-body 零在档＝沿留按需）",
              0x6F7362F0: "＝堆 sift 原语恰 5 站共用（pop 体站 0x6f720e56＝R161 既钉；"
                  "0x6f73de95∈FUN_6f73de70＝de70 亦走 sift）"}[t]))
    e9 = sum(1 for i in range(len(raw_text) - 5)
             if raw_text[i] == 0xE9 and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t)
    check(f"D3.{name}.e9", e9 == 0, "E9 零站")


# ---------- J join 与沿留 ----------
emit("")
emit("[J] 勘正与 join")
emit("  勘正（落档）＝R161「FUN_6f7376d4（178B·站级）」两误：①0x6f7376d4＝int3 桩非真")
emit("    起点（真起点 0x6f7376e0＝e0300 事实⑥既档名·cliff 模型 pass）②extent 截断")
emit("    （首 ret break 漏 jbe 0x6f7377a9 出口段＋第二循环＝真 extent 207B 裸 ret @0x6f7377ae）")
emit("  既档 join＝e0300 事实⑥「两编排体 FUN_6f7370a0/6e0」（w41 R3）／w41 R4「C：")
emit("    FUN_6f737860=cliff 模型 pass 逐视域体」／增补九 A1 邻域开关族（0x6fb6a624 盘面 1）／")
emit("    增补八发射序（6f0e38e0/6f0e38d0·统计桶 2）／FUN_6f73a830 三调之一（w41 R4）＝")
emit("    引用不重证")
emit("  沿留按需＝FUN_6f7377b0（绘制提交候选·own-body 零在档）/FUN_6f73de70（own-body 零")
emit("    在档）/FUN_6f737860（w41 R4 既档逐视域体·own-body 零转录）/FUN_6f7362f0（堆 sift")
emit("    原语·own-body 零在档）/0x6f736995/0x6f7369cf 宿主归容器")
emit("  R161 沿留②″优先件就此闭合；FUN_6f730a70 全形（>0x800 大体）＝维持沿留；④大件未启动")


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
