# -*- coding: utf-8 -*-
"""BATTLE-RESERVE-EV 探针（battle 台账 R466）：R465 沿留①＝FUN_6f1a7430
缓冲区 reserve/commit 双制管理核全形（精化 R465「realloc 候选」记法）。

用法：
  python -I evidence/parsers/probe_battle_reserve_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_reserve_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_reserve_ev.py --check  # 校验盘面摘要字节一致

面（R465 沿留①「FUN_6f1a7430 realloc 候选体级＝E-0231 域窗按需」；查库先行＝
全库零在档＝空洞成立＝零桥 capstone PE 直读补证；FUN_6f120628 分配原语在档
（R463 增补八）＋FUN_6f1205ce 释放站在档（R459 §E5）＝引用不重证。零 REA job、
零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；
只读盘面 Game.dll 与 e0213.md（HEAD blob 权威面）。）

定谳预览：
  D1 FUN_6f1a7430 [0x6f1a7430,0x6f1a74cc) 156B·ret 8＝**缓冲区 reserve/commit
     双制管理核（精化 R465「realloc 候选」记法）**（ecx=缓冲描述·p1=新总量
     字节·p2=清零旗）：缓冲描述四域 [esi+4]=提交基址/[esi+8]=保留尾/
     [esi+0xc]=提交尾址/[esi+0x10]=保留量——保留量==新总量→尾段免操作；
     新总量==0→释放支（FUN_6f1205ce 释放·[esi+4]=−1）；非零→扩容支＝
     FUN_6f1a7410/FUN_6f1a73f0 对＋[esi+4]==−1→FUN_6f120628 首分（在档）／
     否则 FUN_6f12062e 重分配（新 callee）→[esi+4]=新基址；尾段＝[esi+0x10]=
     新保留量/[esi+0xc]=提交尾/[esi+8]=新总量＋**p2==0→FUN_6f1a75c0(提交
     基址,0,保留量)＝新区域 memset 清零**（0x6f1a75c0＝memset 内部包装候选·
     新 callee 沿留）→eax=1。
"""
import hashlib
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-reserve-ev.txt")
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


# ---------- E1 FUN_6f1a7430 reserve/commit 管理核（[0x6f1a7430,0x6f1a74cc) 156B·ret 8） ----------
blob = rb(0x6F1A7430, 0x9F)
s1 = ins_map(0x6F1A7430, 0x9F)
check("E1.extent", len(blob) == 0x9F and s1.get(0x6F1A74CB) == ("ret", "8")
      and rb(0x6F1A74CB, 3) == bytes.fromhex("c20800"),
      "156B·ret 8 @0x6f1a74cb（c2 08 00·窗=体长+3）·sha="
      + hashlib.sha256(blob[:0x9C]).hexdigest()[:16] + "…")
check("E1.desc", s1.get(0x6F1A7434) == ("mov", "ebx, dword ptr [ebp + 8]")
      and s1.get(0x6F1A743A) == ("mov", "eax, dword ptr [esi + 0x10]"),
      "缓冲描述＝[esi+4] 提交基址/[esi+8] 保留尾/[esi+0xc] 提交尾址/[esi+0x10] 保留量")
check("E1.noop", s1.get(0x6F1A743D) == ("cmp", "ebx, eax")
      and s1.get(0x6F1A743F) == ("je", "0x6f1a74b0"),
      "保留量==新总量→尾段免操作")
check("E1.free.arm", s1.get(0x6F1A7447) == ("lea", "eax, [edi + ebx]")
      and s1.get(0x6F1A744C) == ("je", "0x6f1a747f")
      and s1.get(0x6F1A7492) == ("call", "0x6f1205ce")
      and s1.get(0x6F1A7497) == ("mov", "dword ptr [esi + 4], 0xffffffff"),
      "释放支＝新总量==0→FUN_6f1205ce(旧基址) 释放（R459 §E5 在档）＋[esi+4]=−1")
def s2_get(m):
    return m.get(0x6F1A746B) == ("call", "0x6f12062e") and m.get(0x6F1A7470) == ("mov", "dword ptr [esi + 4], eax")


check("E1.grow.first", s1.get(0x6F1A745D) == ("cmp", "dword ptr [esi + 4], -1")
      and s1.get(0x6F1A7475) == ("call", "0x6f120628"),
      "[esi+4]==−1→FUN_6f120628 首分（分配原语·在档）")
check("E1.grow.realloc", s2_get(s1),
      "[esi+4]!=−1→FUN_6f12062e 重分配（**新 callee 沿留**）")


check("E1.tail", s1.get(0x6F1A74A3) == ("mov", "dword ptr [esi + 0x10], ebx")
      and s1.get(0x6F1A74A6) == ("mov", "dword ptr [esi + 0xc], eax")
      and s1.get(0x6F1A74AC) == ("mov", "dword ptr [esi + 8], eax"),
      "尾段＝[esi+0x10]=新保留量/[esi+0xc]=提交尾/[esi+8]=新总量")
check("E1.zerofill", s1.get(0x6F1A74B0) == ("cmp", "dword ptr [ebp + 0xc], 0")
      and s1.get(0x6F1A74BC) == ("xor", "dl, dl")
      and s1.get(0x6F1A74BE) == ("call", "0x6f1a75c0"),
      "**p2==0→FUN_6f1a75c0(提交基址,0,保留量)＝新区域 memset 清零**"
      "（0x6f1a75c0＝memset 内部包装候选·新 callee 沿留）→eax=1")
check("E1.p2skip", s1.get(0x6F1A74B4) == ("jne", "0x6f1a74c3")
      and s1.get(0x6F1A74C4) == ("mov", "eax, 1"),
      "p2!=0→跳清零（不清新区域）")

# ---------- J 在档 join ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.r465.chain", "FUN_6f1a7430" in e and "FUN_6f032d80" in e,
      "R465 增补九链（FUN_6f032d80→FUN_6f1a7430 候选）在档（本刀闭环对象·引用）")
check("J.allocprim", "FUN_6f120628" in e and "FUN_6f1205ce" in e,
      "FUN_6f120628 分配/FUN_6f1205ce 释放原语在档（引用不重证）")
check("J.newcallee", "FUN_6f12062e" not in e and "FUN_6f1a75c0" not in e,
      "FUN_6f12062e 重分配/FUN_6f1a75c0 memset 包装＝**零在档新 callee 沿留**")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-RESERVE-EV（battle 台账 R466）＝R465 沿留① FUN_6f1a7430 156B＝缓冲区 "
     "reserve/commit 双制管理核（精化 R465「realloc 候选」记法）＝缓冲描述四域＋免操作/"
     "释放支 FUN_6f1205ce＋扩容支 FUN_6f120628 首分/FUN_6f12062e 重分配（新 callee 沿留）"
     "＋p2==0 FUN_6f1a75c0 新区域清零（新 callee 沿留）。零 REA job、零 crates/ 改动、零 "
     "War3.exe 启动/attach、零运行期探针。")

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
