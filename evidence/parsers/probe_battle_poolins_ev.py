# -*- coding: utf-8 -*-
"""BATTLE-POOLINS-EV 探针（battle 台账 R463）：R462 沿留①＝FUN_6f04d150 自由节点
池分配器＋FUN_6f0327b0 按值有序链入两体全形。

用法：
  python -I evidence/parsers/probe_battle_poolins_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_poolins_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_poolins_ev.py --check  # 校验盘面摘要字节一致

面（R462 沿留①；查库先行＝两体全库零在档＝空洞成立＝零桥 capstone PE 直读补证；
FUN_6f120628 分配原语/FUN_6f7716ba memset/E-0017 系在档＝引用不重证。零 REA job、
零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；只读
盘面 Game.dll 与 e0213.md（HEAD blob 权威面）。）

定谳预览：
  D1 FUN_6f04d150 [0x6f04d150,0x6f04d1ec) 156B·ret 0xc＝**自由节点池分配器**
     （精化 R462「摘取」记法·摘取/扩容双支）：池描述 [esi+0]=条目尺寸/[esi+4]=
     容量/[esi+8]=已分配计数/[esi+0xc]=空链头/[esi+0x10]=空链头桶——**扩容支**
     （[esi+0x10]==0）：容量==1→ecx=edi=0／否则 ecx=[ebp+0xc]·edi=[ebp+0x10]
     ＝新块尺寸 cmov（[ecx]!=0→edi，else→0x98 缺省）→`FUN_6f120628([esi]*edx
     +4, 块地址, 容量, 0)` 分配＋链表初始化 [esi+0x10]=新块＋[esi+0xc]=新块；
     **摘取支**（[esi+0x10]!=0）：[esi+0x10]=[edi] 链头推进＋p1!=0→
     FUN_6f7716ba(edi,0,[esi]) memset 清零＋[esi+8]++→eax=edi。
  D2 FUN_6f0327b0 主路 ret@0x6f032830＝**按 [节点+4] 值升序有序链入**（ecx=
     通道·p1=新节点）：[edi+0x1c] 计数>2→二分式游程（ecx=计数/2 起点→movss
     [ebx+4] vs [esi+ecx*4]+4 升序比较→游程搬移 [esi+edx*4]=[esi+ecx*4]）→
     插入 [eax+edx*4]=ebx→eax=节点。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-poolins-ev.txt")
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


# ---------- E1 FUN_6f04d150 自由节点池分配器（[0x6f04d150,0x6f04d1ec) 156B·ret 0xc） ----------
blob = rb(0x6F04D150, 0x9F)
s1 = ins_map(0x6F04D150, 0x9F)
check("E1.extent", len(blob) == 0x9F and s1.get(0x6F04D1E9) == ("ret", "0xc")
      and rb(0x6F04D1E9, 3) == bytes.fromhex("c20c00"),
      "156B·ret 0xc @0x6f04d1e9（c2 0c 00·窗=体长+3）·sha="
      + hashlib.sha256(blob[:0x9C]).hexdigest()[:16] + "…")
check("E1.pool.desc", s1.get(0x6F04D157) == ("mov", "edx, dword ptr [esi + 4]")
      and s1.get(0x6F04D16B) == ("cmp", "dword ptr [esi + 0x10], 0"),
      "池描述＝[esi+4] 容量／[esi+0x10] 空链头桶")
check("E1.grow.cmov", s1.get(0x6F04D179) == ("push", "0")
      and s1.get(0x6F04D17B) == ("cmovne", "eax, edi")
      and s1.get(0x6F04D184) == ("cmovne", "eax, ecx"),
      "扩容支＝容量==1→ecx=edi=0（缺省 0x98）／否则 [ebp+0xc]/[ebp+0x10] cmov")
check("E1.alloc", s1.get(0x6F04D191) == ("call", "0x6f120628"),
      "FUN_6f120628([esi]*edx+4, 块地址, 容量, 0)＝分配原语")
check("E1.freelist.init", s1.get(0x6F04D1A0) == ("mov", "dword ptr [esi + 0x10], edx")
      and s1.get(0x6F04D1C2) == ("mov", "dword ptr [esi + 0xc], ebx"),
      "[esi+0x10]=新块/[esi+0xc]=新块＝空链头初始化")
check("E1.take", s1.get(0x6F04D1CD) == ("mov", "eax, dword ptr [edi]")
      and s1.get(0x6F04D1CF) == ("mov", "dword ptr [esi + 0x10], eax"),
      "摘取支＝[esi+0x10]=[edi] 链头推进")
check("E1.memset", s1.get(0x6F04D1D9) == ("call", "0x6f7716ba"),
      "p1!=0→FUN_6f7716ba(edi,0,[esi]) memset 清零（p1=清零旗）")
check("E1.count", s1.get(0x6F04D1E1) == ("inc", "dword ptr [esi + 8]"),
      "[esi+8] 已分配计数++")

# ---------- E2 FUN_6f0327b0 按值有序链入（主路 ret@0x6f032830） ----------
blob = rb(0x6F0327B0, 0x84)
s2 = ins_map(0x6F0327B0, 0x84)
check("E2.mainret", s2.get(0x6F032830) == ("ret", "4"),
      "主路 ret 4 @0x6f032830（后邻段非本刀 extent——如实登记）")
check("E2.pre.alloc", s2.get(0x6F0327BD) == ("call", "0x6f032d80"),
      "前置 FUN_6f032d80(1,0)＝容量检查/扩容触发（callee 面沿留）")
check("E2.count.gate", s2.get(0x6F0327C2) == ("mov", "edx, dword ptr [edi + 0x1c]")
      and s2.get(0x6F0327C5) == ("dec", "edx")
      and s2.get(0x6F0327C9) == ("jbe", "0x6f032841"),
      "[edi+0x1c]−1≤1（计数≤2）→0x6f032841 简单链入支")
check("E2.sorted.gate", s2.get(0x6F0327DD) == ("movss", "xmm0, dword ptr [ebp - 4]")
      and s2.get(0x6F0327EB) == ("movss", "xmm1, dword ptr [ebp - 8]")
      and s2.get(0x6F0327F3) == ("lahf", "")
      and s2.get(0x6F0327F4) == ("test", "ah, 0x44"),
      "二分式游程＝movss [ebx+4] vs [esi+ecx*4]+4（按 [节点+4] 值升序比较·lafh 惯式）")
check("E2.shift", s2.get(0x6F032817) == ("mov", "eax, dword ptr [esi + ecx*4]")
      and s2.get(0x6F03281A) == ("mov", "dword ptr [esi + edx*4], eax"),
      "游程搬移 [esi+edx*4]=[esi+ecx*4]")
check("E2.insert", s2.get(0x6F032828) == ("mov", "dword ptr [eax + edx*4], ebx"),
      "插入 [eax+edx*4]=ebx（eax=[edi+0xc] 节点表基址）")

# ---------- J 在档 join ----------
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.r462.chain", "FUN_6f04d150" in e and "FUN_6f0327b0" in e,
      "R462 增补七两体调用面在档（本刀闭环对象·引用）")
check("J.alloc.prim", "FUN_6f120628" in e,
      "FUN_6f120628 分配原语在档（引用不重证）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-POOLINS-EV（battle 台账 R463）＝R462 沿留①两体全形＝FUN_6f04d150 156B "
     "自由节点池分配器（池描述五域＋扩容支 FUN_6f120628 分配＋链表初始化＋摘取支 memset "
     "清零旗）＋FUN_6f0327b0 按值有序链入（二分式游程搬移·排序键=[节点+4]）＝精化 R462 "
     "「摘取/链入」记法（池分配器/按值有序链入）。零 REA job、零 crates/ 改动、零 War3.exe "
     "启动/attach、零运行期探针。")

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
