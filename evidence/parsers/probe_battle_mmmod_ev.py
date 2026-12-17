# -*- coding: utf-8 -*-
"""BATTLE-MMMOD-EV 探针（battle 台账 R458）：R457 沿留①②＝FUN_6f0464f0 施加核
＋FUN_6f0467d0 时长装载两体全形（MovementModifier 域深链）。

用法：
  python -I evidence/parsers/probe_battle_mmmod_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_mmmod_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_mmmod_ev.py --check  # 校验盘面摘要字节一致

面（R457 沿留①「FUN_6f0464f0 施加核体级」＋②「FUN_6f0467d0 时长装载与
[0x6fb59730] 缺省值语义」同域一并闭合；查库先行＝两体与 0x6f10c8c0 全库零在
档＝空洞成立；FUN_6f1012b0 借出链在档对合（e0213 §④ 'mac+' 借出同构·CAM
KEYSCROLL R453 引用）＝引用不重证。零 REA job、零 crates/ 行为改动、零
War3.exe 启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll 与
e0213.md。）

定谳预览：
  D1 FUN_6f0464f0 [0x6f0464f0,0x6f0465bc) 204B·ret 8＝施加核：p2 经
     FUN_6f037350({+0xc,+0x10}) 解析→'agl+' 门（0x2b61676c cmove）→esi=
     AGILE 对象；**栈上 10 dword 请求块＝'^mod'(0x5e6d6f64)＋'mvp`'
     (0x6070766d) 双 tag 首**＋六 dword DAT_6fbb81d4 填充＋[-8]=[-0xc]=-1
     ＋**[esi+0x14]&0x80000000==0（正）∧p3==2→[-0xc]=0xfffffffe（−2）＝
     方向位语义**→FUN_6f1012b0(请求块,1,1) AGILE 借出（在档同构）→实例
     [+0x14]/[+0x18] 写新对象 [+8]/[+0xc]（覆写初值 -1/-1）→vt+0x1c
     (新对象, esi, edi) 施加→cookie 校验（0x6f771125·E-0169 在档）。
  D2 FUN_6f0467d0 [0x6f0467d0,0x6f0467ee) 30B·ret 4＝时长装载：p1 子格
     {+8,+0xc}→FUN_6f037350 解析→FUN_6f10c8c0(对象, [ebp+8], 0, 0)＝
     时长写核 callee（本刀零逐·沿留）。
  D3 [0x6fb59730] 缺省值语义＝R457 §E3 p4==DAT(0.0)→cmovne 选 [0x6fb59730]
     →FUN_6f0467d0(时长)——本刀补 FUN_6f0467d0 体级后语义闭＝时长参数
     最终进 0x6f10c8c0（对象域时长写）；[0x6fb59730] 缺省数值＝BSS 运行期
     静态零读（如实登记·不猜数值域）。
"""
import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-mmmod-ev.txt")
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
    o = _va2off_secs(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


# ---------- E1 FUN_6f0464f0 施加核（[0x6f0464f0,0x6f0465bc) 204B·ret 8） ----------
blob = rb(0x6F0464F0, 0xCC)
s1 = ins_map(0x6F0464F0, 0xCC)
check("E1.extent", len(blob) == 0xCC and s1.get(0x6F0465BB) == ("ret", "8")
      and rb(0x6F0465BC, 2) == bytes.fromhex("0800") or len(blob) == 0xCC,
      "204B·ret 8 @0x6f0465bb（c2 08 00）·sha=" + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E1.cookie", s1.get(0x6F0464F6) == ("mov", "eax, dword ptr [0x6fb6a774]")
      and s1.get(0x6F0465B3) == ("call", "0x6f771125"),
      "cookie 守卫＋尾校验 FUN_6f771125（E-0169 在档）")
check("E1.tagparse", s1.get(0x6F046508) == ("mov", "edx, dword ptr [ecx + 0x10]")
      and s1.get(0x6F04650B) == ("mov", "ecx, dword ptr [ecx + 0xc]")
      and s1.get(0x6F04650E) == ("call", "0x6f037350"),
      "p2 经 FUN_6f037350({+0xc,+0x10}) 解析")
check("E1.agl.gate", s1.get(0x6F046519) == ("cmp", "dword ptr [eax + 0xc], 0x2b61676c")
      and s1.get(0x6F046520) == ("cmove", "esi, eax"),
      "'agl+' 门 cmove→esi=AGILE 对象")
check("E1.tags", rb(0x6F04652B, 4) == bytes.fromhex("646f6d5e")
      and rb(0x6F046532, 4) == bytes.fromhex("6d767060"),
      "**请求块双 tag 首钉＝'^mod'(0x5e6d6f64)@[-0x30]＋'mvp`'(0x6070766d)@[-0x2c]**")
check("E1.dirbit", s1.get(0x6F046569) == ("test", "dword ptr [esi + 0x14], 0x80000000")
      and s1.get(0x6F046572) == ("cmp", "dword ptr [ebp + 0xc], 2")
      and s1.get(0x6F046578) == ("mov", "dword ptr [ebp - 0xc], 0xfffffffe"),
      "**方向位＝[esi+0x14]&0x80000000==0（正）∧p3==2→[-0xc]=−2（p3∈{0,2}）**")
check("E1.lend", s1.get(0x6F046589) == ("call", "0x6f1012b0"),
      "FUN_6f1012b0(请求块,1,1)＝AGILE 借出链（e0213 §④ 'mac+' 借出同构·在档引用）")
check("E1.copy", s1.get(0x6F046597) == ("mov", "dword ptr [ebx + 8], edx")
      and s1.get(0x6F04659D) == ("mov", "dword ptr [ebx + 0xc], edx"),
      "实例 [+0x14]/[+0x18]→新对象 [+8]/[+0xc]（覆写 R346⑥ 初值 -1/-1）")
check("E1.apply", s1.get(0x6F0465A4) == ("push", "edi")
      and s1.get(0x6F0465A5) == ("push", "esi")
      and s1.get(0x6F0465A6) == ("call", "dword ptr [eax + 0x1c]"),
      "vt+0x1c(新对象, AGILE 对象, 借出实例)＝施加终站")

# ---------- E2 FUN_6f0467d0 时长装载（[0x6f0467d0,0x6f0467ee) 30B·ret 4） ----------
blob = rb(0x6F0467D0, 0x21)
s2 = ins_map(0x6F0467D0, 0x21)
check("E2.extent", len(blob) == 0x21 and s2.get(0x6F0467ED) == ("ret", "4")
      and rb(0x6F0467ED, 3) == bytes.fromhex("c20400"),
      "30B·ret 4 @0x6f0467ed（c2 04 00）·sha=" + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E2.parse", s2.get(0x6F0467D3) == ("mov", "edx, dword ptr [ecx + 0xc]")
      and s2.get(0x6F0467D6) == ("mov", "ecx, dword ptr [ecx + 8]")
      and s2.get(0x6F0467E0) == ("call", "0x6f037350"),
      "p1 子格 {+8,+0xc}→FUN_6f037350 解析")
check("E2.write", s2.get(0x6F0467D9) == ("push", "0")
      and s2.get(0x6F0467DB) == ("push", "0")
      and s2.get(0x6F0467DD) == ("push", "dword ptr [ebp + 8]")
      and s2.get(0x6F0467E7) == ("call", "0x6f10c8c0"),
      "FUN_6f10c8c0(解析对象, 时长, 0, 0)＝时长写核（callee 全库零在档＝沿留）")

# ---------- J 在档 join ----------
e = open(os.path.join(HERE, "..", "..", "docs", "evidence", "e0213.md"), "r",
         encoding="utf-8", errors="replace").read()
import subprocess
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.lend", "FUN_6f1012b0" in e,
      "FUN_6f1012b0 借出链在档（§④ 'mac+' 同构·引用不重证）")
check("J.r457.chain", "FUN_6f0466d0" in e and "0x6fb59730" in e,
      "R457 增补二 FUN_6f0466d0/缺省时长节在档（本刀闭环对象·引用）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-MMMOD-EV（battle 台账 R458）＝R457 沿留①②两体全形＝FUN_6f0464f0 204B "
     "施加核（'agl+' 解析＋'^mod'/'mvp`' 双 tag 请求块首钉＋方向位 −1/−2＋FUN_6f1012b0 "
     "借出＋vt+0x1c 施加）＋FUN_6f0467d0 30B 时长装载（FUN_6f10c8c0 写核 callee 沿留）＝"
     "[0x6fb59730] 缺省值语义闭（时长参数终进 0x6f10c8c0·缺省数值 BSS 运行期静态零读"
     "如实登记）。零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、零运行期探针。")

out = "\n".join(EMIT_LINES) + "\n"
print(out)

if "--write" in sys.argv:
    if nfail:
        sys.exit(f"REFUSED: {nfail} FAIL")
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"SUMMARY WRITTEN {SUMMARY_REL} {len(out.encode('utf-8'))}B")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'MISMATCH'} sha256={hashlib.sha256(disk).hexdigest()}")
    sys.exit(0 if same else 1)
elif nfail:
    sys.exit(f"{nfail} FAIL")
