# -*- coding: utf-8 -*-
"""BATTLE-NOTIF-EV 探针（battle 台账 R461）：R460 沿留①＝FUN_6f109e40 通知站
体级全形（MovementModifier tween 域通知/注册终站）。

用法：
  python -I evidence/parsers/probe_battle_notif_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_notif_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_notif_ev.py --check  # 校验盘面摘要字节一致

面（R460 沿留①「FUN_6f109e40 通知站 callee 面体级＝按需」；查库先行＝全库零
在档＝空洞成立。零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach、
零运行期探针、零视觉判读；只读盘面 Game.dll 与 e0213.md（HEAD blob 权威面）。）

定谳预览：
  D1 FUN_6f109e40 [0x6f109e40,0x6f109ec1) 129B·ret 8＝通知/注册终站
     (ecx=this, p1=通知类型槽址, p2=值槽址)：
     ①[this+0x1c] 域对象非零→[域+0x10]|=0x10000；
     ②单例 [0x6fbc5fb0]→FUN_6f108da0(this)＝** tween 通道查找/创建**→esi；
     ③[esi+0x50] 序号++；
     ④时长钳形＝xmm0=[0x6fb59394] 常量 vs *p1（comiss/cmova ecx=常量）——
       超常量取常量（钳上域）；
     ⑤软减推进 FUN_6f0529d0(&p1 结果)；
     ⑥FUN_6f10aa60(ecx=esi, this, &[ebp+0xc], 序号)＝**注册调用**→eax＝
       返回注册句柄；
     ⑦[edi+0x1c]=eax（回写域句柄）＋byte [edi+0x4e]&1→[eax+0x10]|=1。
  D2 [0x6fb59394] 阈值常量＝38 37 b7 d1（位型·数值域＝运行期/按需维持）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-notif-ev.txt")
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


# ---------- E1 FUN_6f109e40 通知/注册终站（[0x6f109e40,0x6f109ec1) 129B·ret 8） ----------
blob = rb(0x6F109E40, 0x81)
s1 = ins_map(0x6F109E40, 0x81)
check("E1.extent", len(blob) == 0x81 and s1.get(0x6F109EBE) == ("ret", "8")
      and rb(0x6F109EBE, 3) == bytes.fromhex("c20800")
      and rb(0x6F109EC1, 2) == bytes.fromhex("cccc"),
      "129B·ret 8 @0x6f109ebe（c2 08 00）＋尾垫 cc（窗=体长+3）·sha="
      + hashlib.sha256(blob).hexdigest()[:16] + "…")
check("E1.flag", s1.get(0x6F109E48) == ("mov", "eax, dword ptr [edi + 0x1c]")
      and s1.get(0x6F109E4F) == ("or", "dword ptr [eax + 0x10], 0x10000"),
      "域对象 [this+0x1c]→[+0x10]|=0x10000（旗置位）")
check("E1.singleton", s1.get(0x6F109E56) == ("mov", "ecx, dword ptr [0x6fbc5fb0]")
      and s1.get(0x6F109E5C) == ("push", "edi")
      and s1.get(0x6F109E5D) == ("call", "0x6f108da0"),
      "单例 [0x6fbc5fb0]→FUN_6f108da0(this)＝tween 通道查找/创建→esi")
check("E1.clamp", s1.get(0x6F109E67) == ("movss", "xmm0, dword ptr [0x6fb59394]")
      and s1.get(0x6F109E7A) == ("comiss", "xmm0, dword ptr [ebp + 8]")
      and s1.get(0x6F109E7E) == ("cmova", "ecx, dword ptr [0x6fb59394]"),
      "时长钳形＝[0x6fb59394] 常量 vs *p1（comiss/cmova＝超常量取常量）")
check("E1.seq", s1.get(0x6F109E85) == ("inc", "dword ptr [esi + 0x50]")
      and s1.get(0x6F109E88) == ("push", "dword ptr [esi + 0x50]"),
      "[esi+0x50] 序号++")
check("E1.softdec", s1.get(0x6F109E92) == ("call", "0x6f0529d0"),
      "软减 FUN_6f0529d0(&p1 结果)（§⑥ 在档核·引用）")
check("E1.register", s1.get(0x6F109EA7) == ("call", "0x6f10aa60")
      and s1.get(0x6F109EB0) == ("mov", "dword ptr [edi + 0x1c], eax")
      and s1.get(0x6F109EB5) == ("or", "dword ptr [eax + 0x10], 1"),
      "FUN_6f10aa60(ecx=esi, this, &[ebp+0xc], 序号)＝注册调用→eax→"
      "[this+0x1c]=eax 回写＋byte [this+0x4e]&1→[eax+0x10]|=1")

# ---------- J 在档 join ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.r460.chain", "FUN_6f109e40" in e and "FUN_6f10c440" in e,
      "R460 增补五链（FUN_6f109e40 通知站/FUN_6f10c440 旗站）在档（本刀闭环对象·引用）")
check("J.softdec", "FUN_6f0529d0" in e,
      "软减核 FUN_6f0529d0 在档（§⑥·引用不重证）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-NOTIF-EV（battle 台账 R461）＝R460 沿留① FUN_6f109e40 129B 通知/注册终站全形"
     "＝域旗置位 0x10000＋单例 FUN_6f108da0 通道查找/创建＋时长钳形 [0x6fb59394]＋序号"
     "++＋软减 FUN_6f0529d0＋FUN_6f10aa60 注册调用→[this+0x1c] 回写＝MovementModifier "
     "tween 域通知/注册终站全形闭合。零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、"
     "零运行期探针。")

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
