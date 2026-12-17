# -*- coding: utf-8 -*-
"""BATTLE-FLAGBIT-EV 探针（battle 台账 R460）：R459 沿留①＝FUN_6f10c440 阈值
比较双支旗站全形（精化 R459「tween 注册站」记法）。

用法：
  python -I evidence/parsers/probe_battle_flagbit_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_flagbit_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_flagbit_ev.py --check  # 校验盘面摘要字节一致

面（R459 沿留①「FUN_6f10c440 tween 注册站体级＝同域按需」；查库先行＝全库零
在档＝空洞成立；FUN_6f109e40 通知站 callee 面沿留·[0x6fb59478] 阈值常量数值
域＝R459 沿留②运行期/按需维持。零 REA job、零 crates/ 行为改动、零 War3.exe
启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll 与 e0213.md
（HEAD blob 权威面）。）

定谳预览：
  D1 FUN_6f10c440 [0x6f10c440,0x6f10c491) 81B·双支 ret 4＝**阈值比较双支旗站**
     （精化 R459「tween 注册站」记法）：第二参 float 与 [0x6fb59478] 比较——
     ≥支＝`or [this+0x4c],0x10000`＋域对象 `[+0x10]|=1`＋`FUN_6f109e40(0,
     0x6fbc5fcc 常量槽址)`；<支＝`and [this+0x4c],0xfffeffff` 清位＋域对象
     `and [+0x10],~1`＋`FUN_6f109e40(0, 值指针 edx)`——**置位/清位双支＋通知
     分发站**（FUN_6f10c8c0 臂4 汇合点＝阈值判别旗面·非 tween 注册）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-flagbit-ev.txt")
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


# ---------- E1 FUN_6f10c440 阈值比较双支旗站（[0x6f10c440,0x6f10c491) 81B） ----------
blob = rb(0x6F10C440, 0x53)
s1 = ins_map(0x6F10C440, 0x53)
check("E1.extent", len(blob) == 0x53 and s1.get(0x6F10C472) == ("ret", "4")
      and s1.get(0x6F10C490) == ("ret", "4")
      and rb(0x6F10C472, 3) == bytes.fromhex("c20400")
      and rb(0x6F10C490, 3) == bytes.fromhex("c20400"),
      "81B·双支 ret 4（0x6f10c472/0x6f10c490·c2 04 00）·sha="
      + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E1.load", s1.get(0x6F10C443) == ("mov", "edx, dword ptr [ebp + 8]")
      and s1.get(0x6F10C446) == ("movss", "xmm0, dword ptr [edx]")
      and s1.get(0x6F10C44A) == ("comiss", "xmm0, dword ptr [0x6fb59478]"),
      "第二参解引 float vs [0x6fb59478] 阈值常量")
check("E1.set.arm", s1.get(0x6F10C453) == ("or", "dword ptr [ecx + 0x4c], 0x10000")
      and s1.get(0x6F10C45A) == ("mov", "eax, dword ptr [ecx + 0x1c]")
      and s1.get(0x6F10C461) == ("or", "dword ptr [eax + 0x10], 1"),
      "≥支＝[this+0x4c]|=0x10000＋域对象 [ecx+0x1c]→[+0x10]|=1")
check("E1.set.notify", s1.get(0x6F10C467) == ("push", "0x6fbc5fcc")
      and s1.get(0x6F10C46C) == ("call", "0x6f109e40"),
      "≥支通知＝FUN_6f109e40(0, 0x6fbc5fcc 常量槽址)")
check("E1.clear.arm", s1.get(0x6F10C475) == ("and", "dword ptr [ecx + 0x4c], 0xfffeffff")
      and s1.get(0x6F10C483) == ("and", "dword ptr [eax + 0x10], 0xfffffffe"),
      "<支＝[this+0x4c]&=0xfffeffff 清位＋域对象 [+0x10]&=~1")
check("E1.clear.notify", s1.get(0x6F10C489) == ("push", "edx")
      and s1.get(0x6F10C48A) == ("call", "0x6f109e40"),
      "<支通知＝FUN_6f109e40(0, 值指针 edx)")
check("E1.jb.gate", s1.get(0x6F10C451) == ("jb", "0x6f10c475"),
      "jb 门＝阈值判别（comiss/jb）")

# ---------- J 在档 join ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.r459.chain", "FUN_6f10c440" in e and "FUN_6f10c8c0" in e and "0x6fb59478" in e,
      "R459 增补四链（0x6f10c440 注册站/0x6f10c8c0 推进核/0x6fb59478 阈值）在档"
      "（本刀精化对象·引用）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-FLAGBIT-EV（battle 台账 R460）＝R459 沿留① FUN_6f10c440 81B 全形＝阈值"
     "比较双支旗站（≥→[this+0x4c]|=0x10000＋域 [+0x10]|=1＋FUN_6f109e40(0,0x6fbc5fcc)；"
     "<→清位＋FUN_6f109e40(0,值指针)）＝精化 R459「tween 注册站」记法（阈值判别旗面·非 "
     "tween 注册）。零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、零运行期探针。")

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
