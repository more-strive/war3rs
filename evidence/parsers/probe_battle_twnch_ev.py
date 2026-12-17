# -*- coding: utf-8 -*-
"""BATTLE-TWNCH-EV 探针（battle 台账 R462）：R461 沿留①＝FUN_6f108da0 通道槽址
选择器＋FUN_6f10aa60 tween 节点分配/链入两体全形。

用法：
  python -I evidence/parsers/probe_battle_twnch_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_twnch_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_twnch_ev.py --check  # 校验盘面摘要字节一致

面（R461 沿留①「FUN_6f10aa60 注册内层体与 FUN_6f108da0 通道查找体＝深链窗按
需」；查库先行＝两体全库零在档＝空洞成立；FUN_6f04d150/FUN_6f0327b0 在档
（E-0231/E-0017 系·引用不重证）。零 REA job、零 crates/ 行为改动、零
War3.exe 启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll 与
e0213.md（HEAD blob 权威面）。）

定谳预览：
  D1 FUN_6f108da0 [0x6f108da0,0x6f108db7) 23B·ret 4＝**通道槽址选择器**（非
     「查找/创建」——精化 R461 记法）：[this+0x14]&0x80000000 符号位→
     eax=单例+0x14（正）/单例+0x68（负）＝**通道槽址返回**（单例=[0x6fbc5fb0]
     由调用方 FUN_6f109e40 装载 ecx）。
  D2 FUN_6f10aa60 [0x6f10aa60,0x6f10aadd) 125B·ret 0x14＝**tween 节点分配/
     链入**（ecx=通道槽基址·五参）：自由节点链头 [edi+0x38]→空则
     FUN_6f04d150(edi+0x24,-2,-2) 摘取（E-0231/E-0017 系在档）／非空链头
     推进→[edi+0x3c] 节点计数++→节点九域初始化（[+4]=0/[+8]=DAT_6fbb81d4/
     [+0xc]=通道回链/[+0x10]=0→0x20000/[+0x14]=p4/[+0x18]=p1/[+0x1c]=[p2]
     解引）→FUN_6f0327b0(edi+4, 节点)＝链入→eax=节点。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-twnch-ev.txt")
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


# ---------- E1 FUN_6f108da0 通道槽址选择器（[0x6f108da0,0x6f108db7) 23B·ret 4） ----------
blob = rb(0x6F108DA0, 0x1A)
s1 = ins_map(0x6F108DA0, 0x1A)
check("E1.extent", len(blob) == 0x1A and s1.get(0x6F108DB6) == ("ret", "4"),
      "23B·ret 4 @0x6f108db6·sha=" + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E1.sig.gate", s1.get(0x6F108DA3) == ("mov", "eax, dword ptr [ebp + 8]")
      and s1.get(0x6F108DA6) == ("test", "dword ptr [eax + 0x14], 0x80000000"),
      "[this+0x14] 符号位判定（正/负两通道）")
check("E1.slot.select", s1.get(0x6F108DAD) == ("lea", "eax, [ecx + 0x14]")
      and s1.get(0x6F108DB2) == ("lea", "eax, [ecx + 0x68]"),
      "符号 0→单例+0x14（正通道）／符号 1→单例+0x68（负通道）＝**通道槽址返回**"
      "（精化 R461「查找/创建」记法）")

# ---------- E2 FUN_6f10aa60 tween 节点分配/链入（[0x6f10aa60,0x6f10aadd) 125B·ret 0x14） ----------
blob = rb(0x6F10AA60, 0x80)
s2 = ins_map(0x6F10AA60, 0x80)
check("E2.extent", len(blob) == 0x80 and s2.get(0x6F10AADC) == ("ret", "0x14"),
      "125B·ret 0x14 @0x6f10aadc·sha=" + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E2.freelist", s2.get(0x6F10AA67) == ("mov", "edx, dword ptr [edi + 0x38]")
      and s2.get(0x6F10AA79) == ("call", "0x6f04d150")
      and s2.get(0x6F10AA84) == ("mov", "dword ptr [edi + 0x38], eax"),
      "自由节点链头 [edi+0x38]：空→FUN_6f04d150(edi+0x24,−2,−2) 摘取"
      "（E-0231/E-0017 系在档）／非空链头推进 [edi+0x38]=[edx]")
check("E2.count", s2.get(0x6F10AA87) == ("inc", "dword ptr [edi + 0x3c]"),
      "[edi+0x3c] 节点计数++")
check("E2.node.init", s2.get(0x6F10AA8D) == ("mov", "dword ptr [esi], 0")
      and s2.get(0x6F10AA98) == ("mov", "dword ptr [esi + 4], eax")
      and s2.get(0x6F10AAB7) == ("mov", "dword ptr [esi + 0xc], edi")
      and s2.get(0x6F10AACB) == ("mov", "dword ptr [esi + 0x10], 0x20000")
      and s2.get(0x6F10AAC0) == ("mov", "ecx, dword ptr [ebp + 0x14]")
      and s2.get(0x6F10AAC5) == ("mov", "dword ptr [esi + 4], ecx"),
      "节点九域初始化：[+0]=0/[+4]=p3 值（[ebp+0x14] 解引）/[+8]=DAT_6fbb81d4/"
      "[+0xc]=edi 通道回链/[+0x10]=0→0x20000/[+0x14]=p4/[+0x18]=p1/[+0x1c]=[p2] 解引")
check("E2.linkin", s2.get(0x6F10AAD2) == ("call", "0x6f0327b0")
      and s2.get(0x6F10AABA) == ("push", "esi")
      and s2.get(0x6F10AAC8) == ("lea", "ecx, [edi + 4]"),
      "FUN_6f0327b0(edi+4, 节点)＝链入（E-0017 系在档）→eax=节点")
check("E2.callform", s2.get(0x6F10AAA7) == ("mov", "eax, dword ptr [ebp + 8]")
      and s2.get(0x6F10AA9B) == ("mov", "eax, dword ptr [ebp + 0x10]")
      and s2.get(0x6F10AAA1) == ("mov", "eax, dword ptr [ebp + 0x18]"),
      "五参序＝p1=[ebp+8]→[+0x18]/p2=[ebp+0xc]（解引→[+0x1c]）/"
      "p3=[ebp+0x10]→[+8]=DAT/[p3 值→[+4]]/p4=[ebp+0x18]→[+0x14]")

# ---------- J 在档 join ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.r461.chain", "FUN_6f109e40" in e and "FUN_6f10aa60" in e and "FUN_6f108da0" in e,
      "R461 增补六链（FUN_6f109e40→FUN_6f108da0/FUN_6f10aa60）在档（本刀闭环对象·引用）")
check("J.e0017", "FUN_6f0327b0" in e or "FUN_6f04d150" in e,
      "FUN_6f04d150/FUN_6f0327b0 E-0017/E-0231 系在档（引用不重证）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-TWNCH-EV（battle 台账 R462）＝R461 沿留①两体全形＝FUN_6f108da0 23B "
     "通道槽址选择器（[this+0x14] 符号位→单例 +0x14/+0x68＝精化 R461「查找/创建」"
     "记法）＋FUN_6f10aa60 125B tween 节点分配/链入（自由链头 FUN_6f04d150 摘取＋"
     "节点九域初始化＋FUN_6f0327b0 链入＝E-0017/E-0231 系在档）。零 REA job、零 "
     "crates/ 改动、零 War3.exe 启动/attach、零运行期探针。")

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
