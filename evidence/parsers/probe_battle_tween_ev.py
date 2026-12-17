# -*- coding: utf-8 -*-
"""BATTLE-TWEEN-EV 探针（battle 台账 R459）：R458 沿留①＝FUN_6f10c8c0 剩余值
推进/设置核全形（勘正 R457/R458「时长装载/写核」记法）＋沿留③ FUN_6f1012b0
借出体全形（请求块 callee 面）。

用法：
  python -I evidence/parsers/probe_battle_tween_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_tween_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_tween_ev.py --check  # 校验盘面摘要字节一致

面（R458 沿留①③；查库先行＝FUN_6f10c8c0 全库零在档＝空洞成立；FUN_6f1012b0
＝借出链通路在档多处引用（e0213 §④/R453）但体级全形零在档＝空洞补证；
FUN_6f0528b0 软减/FUN_6f0529d0 在档（e0213 §⑥）＝引用不重证。零 REA job、
零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；
只读盘面 Game.dll 与 e0213.md（HEAD blob 权威面）。）

定谳预览：
  D1 FUN_6f10c8c0 [0x6f10c8c0,0x6f10c973) 179B·四臂 ret 0xc＝**tween 剩余值
     推进/设置核**（[esi+0x58]=当前剩余值槽·非「时长写」——R457「时长装载」/
     R458「时长写核」记法勘正）：臂1 域句柄 [esi+0x1c]==0→直写；臂2 p2!=0→
     直写；臂3 p3!=0→直写；臂4 时长≥[0x6fb59478]∨当前值≥同常量→直写＋
     **FUN_6f10c440(ecx=esi,&第二参)＝tween 注册站**；臂5 小值域→**软减推进
     链 FUN_6f0528b0×2＋FUN_6f0529d0**（e0213 §⑥ 在档软减核）。
  D2 FUN_6f1012b0 [0x6f1012b0,0x6f1012e9) 34B·ret 4＝AGILE 借出体：单例
     [0x6fbc5fb0]→[+0x10](ecx=请求块,edx=0) 创建→esi!=0→vt+0xc(请求块)；
     [ebp+8]!=0→vt+0x44(请求块)——**请求块布局 callee 面＝沿留**。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-tween-ev.txt")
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


# ---------- E1 FUN_6f10c8c0 [0x6f10c8c0,0x6f10c973) 179B·四臂 ret 0xc ----------
blob = rb(0x6F10C8C0, 0xB3)
s1 = ins_map(0x6F10C8C0, 0xB3)
check("E1.extent", len(blob) == 0xB3 and s1.get(0x6F10C961) == ("ret", "0xc")
      and s1.get(0x6F10C93B) == ("ret", "0xc") and s1.get(0x6F10C970) == ("ret", "0xc"),
      "179B·三出口 ret 0xc（0x6f10c93b/0x6f10c961/0x6f10c970）＋尾垫 int3·sha="
      + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E1.domain.gate", s1.get(0x6F10C8C7) == ("mov", "edx, dword ptr [esi + 0x1c]")
      and s1.get(0x6F10C8CC) == ("je", "0x6f10c964")
      and s1.get(0x6F10C964) == ("mov", "eax, dword ptr [ebp + 8]")
      and s1.get(0x6F10C969) == ("mov", "dword ptr [esi + 0x58], eax"),
      "臂1 域句柄 [esi+0x1c]==0→直写 [esi+0x58]")
check("E1.direct.p2", s1.get(0x6F10C8D2) == ("cmp", "dword ptr [ebp + 0xc], 0")
      and s1.get(0x6F10C8DB) == ("jne", "0x6f10c93e")
      and s1.get(0x6F10C92E) == ("mov", "eax, edi")
      and s1.get(0x6F10C934) == ("mov", "dword ptr [esi + 0x58], eax"),
      "臂2 p2!=0→直写（0x6f10c92e..93b）")
check("E1.direct.p3", s1.get(0x6F10C8DD) == ("cmp", "dword ptr [ebp + 0x10], 0")
      and s1.get(0x6F10C8E1) == ("jne", "0x6f10c92e"),
      "臂3 p3!=0→直写")
check("E1.threshold", s1.get(0x6F10C8E3) == ("movss", "xmm0, dword ptr [edi]")
      and s1.get(0x6F10C8E7) == ("movss", "xmm1, dword ptr [0x6fb59478]")
      and s1.get(0x6F10C8EF) == ("comiss", "xmm0, xmm1")
      and s1.get(0x6F10C8F2) == ("jae", "0x6f10c93e")
      and s1.get(0x6F10C8F4) == ("movss", "xmm0, dword ptr [esi + 0x58]")
      and s1.get(0x6F10C8FF) == ("jae", "0x6f10c93e"),
      "臂4 门＝时长/当前值 ≥[0x6fb59478] 常量→直写＋注册")
check("E1.register", s1.get(0x6F10C946) == ("mov", "eax, dword ptr [eax]")
      and s1.get(0x6F10C94D) == ("lea", "eax, [ebp + 0xc]")
      and s1.get(0x6F10C950) == ("push", "eax")
      and s1.get(0x6F10C951) == ("call", "0x6f10c440")
      and s1.get(0x6F10C95A) == ("mov", "dword ptr [esi + 0x58], eax"),
      "**FUN_6f10c440(ecx=esi,&第二参)＝tween 注册站**（臂4 汇合后·随后直写）")
def sy_ok(m):
    return (m.get(0x6F10C901) == ("mov", "eax, dword ptr [edx + 0xc]")
            and m.get(0x6F10C90E) == ("call", "0x6f0528b0")
            and m.get(0x6F10C91D) == ("call", "0x6f0528b0")
            and m.get(0x6F10C927) == ("call", "0x6f0529d0"))


check("E1.softdec", sy_ok(s1),
      "臂5 小值域＝软减推进链：FUN_6f0528b0([域+0xc]+0x40 项, 时长)→FUN_6f0528b0"
      "([esi+0x58], 结果)→FUN_6f0529d0→[ebp-4]→汇合")


# ---------- E2 FUN_6f1012b0 借出体（[0x6f1012b0,0x6f1012e9) 34B·ret 4） ----------
blob = rb(0x6F1012B0, 0x3C)
s2 = ins_map(0x6F1012B0, 0x3C)
check("E2.extent", len(blob) == 0x3C and s2.get(0x6F1012E8) == ("ret", "4"),
      "34B·ret 4 @0x6f1012e8·sha=" + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E2.singleton", s2.get(0x6F1012B3) == ("mov", "eax, dword ptr [0x6fbc5fb0]")
      and s2.get(0x6F1012BE) == ("mov", "eax, dword ptr [eax + 0x10]")
      and s2.get(0x6F1012C4) == ("call", "eax"),
      "单例 [0x6fbc5fb0]→vt+0x10(ecx=请求块, edx=0)＝创建")
check("E2.init.c", s2.get(0x6F1012C8) == ("test", "esi, esi")
      and s2.get(0x6F1012D1) == ("call", "dword ptr [edx + 0xc]"),
      "esi!=0→vt+0xc(ecx=实例, push 请求块)＝初始化一")
check("E2.init.d", s2.get(0x6F1012D4) == ("cmp", "dword ptr [ebp + 8], 0")
      and s2.get(0x6F1012DF) == ("call", "dword ptr [eax + 0x44]"),
      "[ebp+8]!=0→vt+0x44(ecx=实例, push 请求块)＝初始化二（callee 面沿留）")

# ---------- J 在档 join ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.softdec", "FUN_6f0528b0" in e and "FUN_6f0529d0" in e,
      "软减核 FUN_6f0528b0/FUN_6f0529d0 在档（§⑥·引用不重证）")
check("J.r458.chain", "FUN_6f0467d0" in e and "FUN_6f10c8c0" in e,
      "R458 FUN_6f0467d0→FUN_6f10c8c0 链在档（本刀勘正对象·引用）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-TWEEN-EV（battle 台账 R459）＝R458 沿留①③两体全形＝FUN_6f10c8c0 179B "
     "tween 剩余值推进/设置核（[esi+0x58] 槽·五臂：域门直写/p2 直写/p3 直写/阈值门直写＋"
     "FUN_6f10c440 注册站/小值域软减推进链 FUN_6f0528b0×2＋FUN_6f0529d0）＝**勘正 R457"
     "「时长装载」/R458「时长写核」记法→非时长写而是 tween 剩余值推进**＋FUN_6f1012b0 "
     "34B 借出体全形（单例 [0x6fbc5fb0]→vt+0x10 创建→vt+0xc/vt+0x44 双初始化＝请求块 "
     "callee 面沿留）。零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、零运行期探针。")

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
