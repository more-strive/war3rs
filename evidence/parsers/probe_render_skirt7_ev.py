# -*- coding: utf-8 -*-
"""RENDER-SKIRT7-EV 探针（render worldrender 台账 R163）：R162 沿留②‴拼批＝
FUN_6f7377b0 绘制提交体（own-body 全形·双门既档 join）／FUN_6f73de70 vc 优先队列重建体
（own-body 全形）／0x6f736995·0x6f7369cf 宿主归容器＝FUN_6f736976。

用法：
  python -I evidence/parsers/probe_render_skirt7_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt7_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt7_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝三件 own-body 静态面全库零在档〔仅 R162 站级登记〕＝空洞维持。零 REA job
〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期
探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  D1 FUN_6f7377b0 [0x6f7377b0,0x6f737859) 169B ret 0xc·60 条＝**cliff 模型条目绘制
     提交体**（thiscall(rec, 非零旗, 换层旗)）：[rec+0x18]==-1 早退→FUN_6f725f70 块查格
     （增补九 B5 既档·[vc+0x14c] 块表）→[cell+0x40]==0 早退→换层旗→FUN_6f704950 纹理
     绑定（e0223 站级）→**双门**（FUN_6f73de40 主显示模式∨FUN_6f737470 逐 cell 覆盖＝
     w41 R3 D 节既档）→直绘支＝FUN_6f0e35b0 发射（13 参既档形）→FUN_6f73de40 转发参→
     FUN_6f705090(3,…) 分派 mode 3→FUN_6f0e3670 结束批（增补九 B5 生态既档）。
  D2 FUN_6f73de70 [0x6f73de70,0x6f73df1e) 174B 裸 ret·64 条＝**vc 优先队列重建/重填体**
     （唯一调用者＝FUN_6f7376e0·R162 既钉）：旧队非零→FUN_6f7362f0 sift（R161 既钉）→
     FUN_6f7281d0(0,1)（e0300 既档调用面）→遍历 [vc+0x110]×[vc+0x114]：条目内 [edi+8]
     计数×步 0x1c 子记录、byte [rec+4]!=0xf0→FUN_6f722240(条目, rec) 入队（零在档沿留）；
     [vc+0x970]&0x400（增补九 J1 位 10 恒 1）∧ byte [条目+0x18]!=0xf0→FUN_6f722240(条目,
     条目+0x14)＝0xf0 无效层键哨兵与 FUN_6f7376e0 [ebp-1]=0xf0 同源。
  D3 宿主归容器＝0x6f736995/0x6f7369cf 两站同宿主＝FUN_6f736976（[0x6f736976,0x6f7369ec)
     118B 裸 ret·45 条）＝双分支调 FUN_6f7376e0（own-body 零转录＝沿留按需）。
  D4 caller 复验＝FUN_6f7377b0 恰 3／FUN_6f73de70 恰 1（R162 既钉复跑）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt7-ev.txt")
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


# ---------- D1 FUN_6f7377b0 绘制提交体 ----------
blob = rb(0x6F7377B0, 0xB1)
s1 = ins_map(0x6F7377B0, 0xA9)
check("D1.extent", len(blob) == 0xB1 and s1.get(0x6F737856) == ("ret", "0xc")
      and rb(0x6F737856, 3) == bytes.fromhex("c20c00") and blob[0xA9:0xB0] == b"\xcc" * 7,
      "169B·ret 0xc @0x6f737856（c2 0c 00）·60 条·尾随 cc×7＝0x6f737860 下体序言·sha="
      + hashlib.sha256(blob[:0xA9]).hexdigest()[:16] + "…")
SEQ = [
    (0x6F7377B5, ("mov", "edi, dword ptr [ebp + 8]")),
    (0x6F7377BA, ("mov", "eax, dword ptr [edi + 0x18]")),
    (0x6F7377BD, ("cmp", "eax, -1")),
    (0x6F7377C0, ("je", "0x6f737853")),
    (0x6F7377CE, ("call", "0x6f725f70")),
    (0x6F7377D5, ("cmp", "dword ptr [ebx + 0x40], 0")),
    (0x6F7377E1, ("push", "dword ptr [ebp + 0xc]")),
    (0x6F7377E8, ("call", "0x6f704950")),
    (0x6F7377EF, ("call", "0x6f73de40")),
    (0x6F737801, ("call", "0x6f737470")),
    (0x6F737828, ("call", "0x6f0e35b0")),
    (0x6F737835, ("call", "0x6f73de40")),
    (0x6F73783D, ("mov", "ecx, 3")),
    (0x6F737842, ("push", "eax")),
    (0x6F737848, ("call", "0x6f705090")),
    (0x6F73784D, ("call", "0x6f0e3670")),
]
ok_seq = all(s1.get(a) == e for a, e in SEQ)
check("D1.seq", ok_seq,
      "绘制提交全形＝[rec+0x18]==-1 早退→FUN_6f725f70 块查格（增补九 B5 既档·[vc+0x14c]"
      " 块表）→[cell+0x40]==0 早退→换层旗→FUN_6f704950 纹理绑定（e0223 站级·own-body "
      "沿留）→双门（FUN_6f73de40 主显示模式∨FUN_6f737470 逐 cell 覆盖＝w41 R3 D 节既档）"
      "→直绘支＝FUN_6f0e35b0 发射（13 参既档形）→FUN_6f73de40 转发参→FUN_6f705090(3,…) "
      "分派 mode 3（增补九 B5 同款）→FUN_6f0e3670 结束批（增补九 B5 生态既档）＝引用不重证")


# ---------- D2 FUN_6f73de70 vc 优先队列重建体 ----------
blob2 = rb(0x6F73DE70, 0xB6)
s2 = ins_map(0x6F73DE70, 0xAE)
check("D2.extent", len(blob2) == 0xB6 and s2.get(0x6F73DF1D) == ("ret", "")
      and rb(0x6F73DF1D, 1) == b"\xc3" and blob2[0xAE:0xB0] == b"\xcc" * 2,
      "174B·裸 ret @0x6f73df1d（c3）·64 条·尾随 cc×2＝0x6f73df20 下体序言·sha="
      + hashlib.sha256(blob2[:0xAE]).hexdigest()[:16] + "…")
SEQ2 = [
    (0x6F73DE7A, "mov eax, dword ptr [esi + 0x170]"),
    (0x6F73DE80, "lea ebx, [esi + 0x154]"),
    (0x6F73DE8C, "test eax, eax"),
    (0x6F73DE95, "call 0x6f7362f0"),
    (0x6F73DEA0, "call 0x6f7281d0"),
    (0x6F73DEAA, "cmp dword ptr [esi + 0x110], ebx"),
    (0x6F73DEB3, "mov eax, dword ptr [esi + 0x114]"),
    (0x6F73DEBB, "mov edi, dword ptr [eax + ebx*4]"),
    (0x6F73DECA, "cmp byte ptr [eax + 4], 0xf0"),
    (0x6F73DED5, "call 0x6f722240"),
    (0x6F73DEE9, "test dword ptr [esi + 0x970], 0x400"),
    (0x6F73DEF5, "cmp byte ptr [edi + 0x18], 0xf0"),
    (0x6F73DF06, "call 0x6f722240"),
    (0x6F73DF17, "pop edi"),
]
ok2 = all(s2.get(a) == tuple(o.split(" ", 1)) for a, o in SEQ2)
check("D2.seq", ok2,
      "重建/重填全形＝[vc+0x170] 旧队非零→FUN_6f7362f0 sift（R161 既钉·站 0x6f73de95）→"
      "FUN_6f7281d0(0,1)（e0300 既档调用面）→遍历 [vc+0x110]×[vc+0x114] 条目：内环 [edi+8]"
      " 计数×步 0x1c 子记录、byte [rec+4]!=0xf0→FUN_6f722240(条目, rec) 入队（零在档＝沿留）"
      "；[vc+0x970]&0x400（增补九 J1 位 10 恒 1）∧ byte [条目+0x18]!=0xf0→FUN_6f722240"
      "(条目, 条目+0x14)＝**0xf0 无效层键哨兵与 FUN_6f7376e0 [ebp-1]=0xf0 同源（R162 既钉对合）**")


# ---------- D3 宿主归容器 ----------
def body_at(start, maxn=0x300):
    outs = []
    for x in md.disasm(rb(start, maxn), start):
        outs.append((x.address, x.mnemonic, x.op_str, x.size))
        if x.mnemonic == "ret":
            break
    return outs


outs_h = body_at(0x6F736976)
covers = all(any(a <= site < a + s for a, m, o, s in outs_h) for site in (0x6F736995, 0x6F7369CF))
last = outs_h[-1]
check("D3.host", covers and last[0] + last[3] == 0x6F7369EC,
      f"0x6f736995/0x6f7369cf 两站同宿主＝FUN_6f736976（[0x6f736976,0x6f7369ec) "
      f"{last[0]+last[3]-0x6F736976}B 裸 ret·{len(outs_h)} 条）＝双分支调 FUN_6f7376e0"
      "（cliff 模型 pass·R162 既钉）＝own-body 零转录＝沿留按需")


# ---------- D4 caller 复验（R162 既钉复跑） ----------
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
for t, name, expect in ((0x6F7377B0, "FUN_6f7377b0", [0x6F73776B, 0x6F737895, 0x6F7378BC]),
                        (0x6F73DE70, "FUN_6f73de70", [0x6F737713])):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE8:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == t:
                hits.append(site)
    check(f"D4.{name}.e8", hits == expect,
          f"{name} E8 站＝{[hex(x) for x in hits]}（R162 既钉复跑一致）")


# ---------- J join ----------
emit("")
emit("[J] 在档 join 与沿留更新")
emit("  FUN_6f737470＝w41 R3 D 节既档（逐 cell 模型带门·this+0 槽表 ∧ 0x4c 槽 +0/+4）＝")
emit("    7377b0 双门零支语义引用不重证；FUN_6f73de40＝w41 R3 既档（conv 门）；")
emit("  FUN_6f725f70＝增补九 B5 既档（块查格）；FUN_6f0e35b0/6f705090/6f0e3670＝增补八/九")
emit("    既档生态（发射 13 参形/mode 3 分派/结束批）＝引用不重证")
emit("  FUN_6f7281d0＝e0300 既档调用面（(0,1) 形·层表构建语境）＝引用不重证；")
emit("  FUN_6f704950＝e0223 站级在档（own-body 零转录＝沿留）；FUN_6f722240＝零在档（沿留）")
emit("  FUN_6f736976＝宿主正名（own-body 零转录＝沿留按需）")
emit("  R162 沿留②‴三件就此闭合；FUN_6f7362f0（堆 sift 原语）＝维持沿留（R161 列）")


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
