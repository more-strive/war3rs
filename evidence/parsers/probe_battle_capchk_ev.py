# -*- coding: utf-8 -*-
"""BATTLE-CAPCHK-EV 探针（battle 台账 R465）：R463 沿留①＝FUN_6f032d80 容量检查/
扩容触发核全形＋沿留② FUN_6f7716ba＝memset 导入桩销案。

用法：
  python -I evidence/parsers/probe_battle_capchk_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_capchk_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_capchk_ev.py --check  # 校验盘面摘要字节一致

面（R463 沿留①「FUN_6f032d80 容量检查/扩容触发 callee 面与 FUN_6f0327b0 简单
链入支＝深链窗按需」＋②「FUN_6f7716ba memset 体＝按需」；查库先行＝FUN_6f032d80
全库零在档＝空洞成立；FUN_6f7716ba＝jmp [0x6f94e470] 导入桩（IAT 0xb55884＝
msvcrt memset 外部地址）＝**「体级」不存在于 Game.dll＝按需件销案**；FUN_6f1a7430
realloc 在档（E-0231 域·R462 沿留①同 callee·引用不重证）。零 REA job、零 crates/
行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；只读盘面 Game.dll
与 e0213.md（HEAD blob 权威面）。）

定谳预览：
  D1 FUN_6f032d80 [0x6f032d80,0x6f032e08) 136B·ret 8＝容量检查/扩容触发核
     （ecx=池描述·p1=新节点指针可零·p2=容量增量）：p2==0→返 1 免扩容；
     超域（[esi+0x1c]+p2>[esi+0x18]）→[esi+0x14]==0 返 0 失败／否则
     ebx=max([esi+0x14], 余量+p2)→新容量字节＝([esi+0x18]+ebx)×4→
     FUN_6f1a7430 realloc（在档·E-0231 域）→成功直加支＝[esi+0x1c]+=增量
     ＋p1 非零→节点指针写节点表游程→eax=1。
  D2 FUN_6f7716ba＝jmp dword ptr [0x6f94e470] 导入桩（IAT 0xb55884＝
     msvcrt memset 外部地址）＝**「memset 体级」销案**（R463 §E1 memset
     清零站语义＝C memset 标准语义·外部 DLL 域非 Game.dll 内部体）。
"""
import hashlib
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-capchk-ev.txt")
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


# ---------- E1 FUN_6f032d80 容量检查/扩容触发核（[0x6f032d80,0x6f032e08) 136B·ret 8） ----------
blob = rb(0x6F032D80, 0x8B)
s1 = ins_map(0x6F032D80, 0x8B)
check("E1.extent", len(blob) == 0x8B and s1.get(0x6F032E07) == ("ret", "8")
      and rb(0x6F032E07, 3) == bytes.fromhex("c20800"),
      "136B·ret 8 @0x6f032e07（c2 08 00·窗=体长+3）·sha="
      + hashlib.sha256(blob[:0x88]).hexdigest()[:16] + "…")
check("E1.zero.gate", s1.get(0x6F032D8A) == ("test", "edi, edi")
      and s1.get(0x6F032D8E) == ("lea", "eax, [edi + 1]"),
      "p2==0（test edi/edi＝增量零）→返 eax=增量+1（零增量免扩容）")
check("E1.cap.gate", s1.get(0x6F032D97) == ("mov", "ecx, dword ptr [esi + 0x1c]")
      and s1.get(0x6F032D9A) == ("mov", "edx, dword ptr [esi + 0x18]")
      and s1.get(0x6F032D9E) == ("lea", "eax, [ecx + edi]")
      and s1.get(0x6F032DA1) == ("cmp", "eax, edx")
      and s1.get(0x6F032DA3) == ("jbe", "0x6f032dd6"),
      "容量门＝[esi+0x1c] 计数+增量 vs [esi+0x18] 上域（未超→直加支 0x6f032dd6）")
check("E1.fail.gate", s1.get(0x6F032DA5) == ("mov", "eax, dword ptr [esi + 0x14]")
      and s1.get(0x6F032DA8) == ("test", "eax, eax")
      and s1.get(0x6F032DCC) == ("xor", "eax, eax"),
      "[esi+0x14] 最大容量==0→返 0（扩容失败·R463 §E2 池描述五域第对合）")
check("E1.realloc", s1.get(0x6F032DC1) == ("call", "0x6f1a7430"),
      "**FUN_6f1a7430＝零在档新发现 callee（realloc 候选·E-0231 域沿留）**——新容量"
      "字节＝([esi+0x18]+max([esi+0x14], 余量+增量))×4")
check("E1.direct.add", s1.get(0x6F032DD6) == ("mov", "eax, dword ptr [esi + 0x1c]")
      and s1.get(0x6F032DDE) == ("mov", "dword ptr [esi + 0x1c], edi")
      and s1.get(0x6F032DF6) == ("mov", "dword ptr [edx + eax*4], ecx"),
      "直加支＝[esi+0x1c]+=增量＋p1 非零→节点指针写节点表游程 [edx+eax*4]=[ebx]→eax=1")

# ---------- E2 FUN_6f7716ba memset 导入桩销案 ----------
check("E2.stub", rb(0x6F7716BA, 6) == bytes.fromhex("ff2570e4946f"),
      "6f7716ba＝jmp dword ptr [0x6f94e470] 导入桩")
iat = struct.unpack_from("<I", rb(0x6F94E470, 4))[0]
check("E2.iat.ext", iat == 0xB55884,
      f"IAT 0x6f94e470＝{iat:#x}＝外部 DLL（msvcrt memset）地址＝**「memset 体级」"
      "不存在于 Game.dll＝按需件销案**（R463 §E1 memset 清零站＝C memset 标准语义）")
s2 = ins_map(0x6F7716C0, 0x20)
check("E2.neighbor.notmemset", s2.get(0x6F7716C6) == ("call", "dword ptr [0x6f94e33c]"),
      "邻接 0x6f7716c0＝CRT init 段（非 memset 体·不混同）")

# ---------- J 在档 join ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.r463.chain", "FUN_6f04d150" in e and "FUN_6f0327b0" in e and "FUN_6f032d80" in e,
      "R463 增补八链（FUN_6f04d150/FUN_6f0327b0/FUN_6f032d80 前置）在档（本刀闭环对象·引用）")
check("J.realloc.new", "FUN_6f1a7430" not in e,
      "FUN_6f1a7430 零在档＝本刀新发现 callee（realloc 候选·沿留登记）")
check("J.allocprim", "FUN_6f120628" in e,
      "FUN_6f120628 分配原语在档（R463 增补八·引用不重证）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-CAPCHK-EV（battle 台账 R465）＝R463 沿留①②＝FUN_6f032d80 136B 容量检查/"
     "扩容触发核全形（p2==0 免扩容/容量门/最大容量零失败/FUN_6f1a7430 realloc 在档/直加"
     "支节点表游程）＋FUN_6f7716ba＝memset 导入桩销案（jmp [0x6f94e470]→IAT 0xb55884＝"
     "msvcrt memset 外部地址·「体级」不在 Game.dll＝按需件销案）。零 REA job、零 crates/ "
     "改动、零 War3.exe 启动/attach、零运行期探针。")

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
