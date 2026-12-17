# -*- coding: utf-8 -*-
"""BATTLE-THETA2-EV 探针（battle 台账 R457）：R456 沿留①＝axis 弧度角装配源取证
——键盘臂四站 call 形＋FUN_6f342730 双轴分派对合＋FUN_6f03e6e0/FUN_6f0466d0
两体全形＋**R456 定谳③勘正收窄（axis∈{0,1}）**。

用法：
  python -I evidence/parsers/probe_battle_theta2_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_theta2_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_theta2_ev.py --check  # 校验盘面摘要字节一致

面（R456 沿留①「axis 弧度角装配源＝键盘臂站宿主体 axis 实参来源」；查库先行
＝R339 增补② FUN_6f342730 297B 体级在档（e0213.md）＝引用不重证·本刀以四站
call 形字节细读对合＋**勘正 R456 定谳③**（axis 值域＝装配层字面 0/1·非「弧度
角域自由值」——θ=axis 原值作弧度字节级维持·θ∈{0,1 弧度}二值域）＋
FUN_6f03e6e0/FUN_6f0466d0 两体全形新闭（R346⑥ 只在档初值面）。零 REA job、
零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；
只读盘面 Game.dll 与 e0213.md。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "battle-theta2-ev.txt")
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


# ---------- E1 键盘臂四站 call 形（FUN_6f343dd0 内·axis 装配源对合） ----------
s = ins_map(0x6F344081, 0x28)
check("E1.kb.0x204", s.get(0x6F344081) == ("movss", "xmm0, dword ptr [esi + 0x500]")
      and s.get(0x6F344094) == ("push", "4")
      and s.get(0x6F344093) == ("push", "ebx")
      and s.get(0x6F344096) == ("call", "0x6f342730"),
      "键值 0x204→FUN_6f342730(dir=4, pressed=ebx, speed=[esi+0x500]@栈, 0)")
s = ins_map(0x6F344109, 0x28)
check("E1.kb.0x205", s.get(0x6F34411C) == ("push", "1")
      and s.get(0x6F34411E) == ("call", "0x6f342730"),
      "键值 0x205→FUN_6f342730(dir=1, …)")
s = ins_map(0x6F3440E1, 0x28)
check("E1.kb.0x206", s.get(0x6F3440F4) == ("push", "8")
      and s.get(0x6F3440F6) == ("call", "0x6f342730"),
      "键值 0x206→FUN_6f342730(dir=8, …)")
s = ins_map(0x6F3440BA, 0x28)
check("E1.kb.0x207", s.get(0x6F3440CC) == ("push", "2")
      and s.get(0x6F3440CE) == ("call", "0x6f342730")
      and s.get(0x6F3440C2) == ("push", "eax"),
      "键值 0x207→FUN_6f342730(dir=2, …)·第五参 push eax（dec 链尾=0）")
check("E1.kb.pressed", ins_map(0x6F343FB6, 0x10).get(0x6F343FBC) == ("sete", "bl"),
      "ebx=按下旗（0x40060064→1）＝FUN_6f342730 arg2=is_down")
check("E1.kb.speed.src", ins_map(0x6F344081, 0x20).get(0x6F34408B) == ("push", "ecx"),
      "第三参链=push ecx 后 movss [esp],[esi+0x500]＝speed=[cam+0x500] 覆写栈参"
      "（R339 增补② 调用形对合）")

# ---------- E2 FUN_6f03e6e0 全形（[0x6f03e6e0,0x6f03e756) 118B·ret 0x10） ----------
blob = rb(0x6F03E6E0, 0x76)
s2 = ins_map(0x6F03E6E0, 0x76)
check("E2.extent", len(blob) == 0x76 and s2.get(0x6F03E753) == ("ret", "0x10"),
      "118B·ret 0x10 @0x6f03e753")
check("E2.ctx", s2.get(0x6F03E6F2) == ("call", "dword ptr [eax + 0x14]"),
      "域 vt+0x14→分配上下文（ebx）")
check("E2.alloc", s2.get(0x6F03E6FC) == ("push", "0x6f9529d8")
      and s2.get(0x6F03E701) == ("push", "0x10")
      and s2.get(0x6F03E705) == ("call", "0x6f120628"),
      "Ordinal_401(0x10,0x6f9529d8,0xc7) 分配（R346⑥ 在档对合）")
check("E2.init", s2.get(0x6F03E710) == ("mov", "dword ptr [esi + 4], 0")
      and s2.get(0x6F03E717) == ("mov", "dword ptr [esi + 8], 0xffffffff")
      and s2.get(0x6F03E71E) == ("mov", "dword ptr [esi + 0xc], 0xffffffff")
      and s2.get(0x6F03E725) == ("mov", "dword ptr [esi], 0x6f9529b8"),
      "初值 [0]=vt 0x6f9529b8/[+4]=0/[+8]=-1/[+0xc]=-1（R346⑥ 对合）")
check("E2.pass", s2.get(0x6F03E72F) == ("push", "dword ptr [ebp + 0x14]")
      and s2.get(0x6F03E734) == ("push", "dword ptr [ebp + 0x10]")
      and s2.get(0x6F03E737) == ("push", "dword ptr [ebp + 0xc]")
      and s2.get(0x6F03E73A) == ("push", "edi")
      and s2.get(0x6F03E73C) == ("call", "0x6f0466d0"),
      "p2/p3/p4 原样透传 FUN_6f0466d0(ecx=新对象, ctx, p2, p3, p4)")
check("E2.out", s2.get(0x6F03E741) == ("mov", "eax, dword ptr [ebp + 8]")
      and s2.get(0x6F03E744) == ("mov", "dword ptr [eax], esi")
      and s2.get(0x6F03E74A) == ("inc", "dword ptr [esi + 4]"),
      "out=新对象·[+4] 引用 ++")

# ---------- E3 FUN_6f0466d0 全形（[0x6f0466d0,0x6f046742) 114B·ret 0x14） ----------
blob = rb(0x6F0466D0, 0x75)
s3 = ins_map(0x6F0466D0, 0x75)
check("E3.extent", len(blob) == 0x75 and s3.get(0x6F046741) == ("ret", "0x14"),
      "114B·ret 0x14 @0x6f046741")
check("E3.tag.parse", s3.get(0x6F0466DA) == ("mov", "edx, dword ptr [ecx + 0xc]")
      and s3.get(0x6F0466DD) == ("mov", "ecx, dword ptr [ecx + 8]")
      and s3.get(0x6F0466E0) == ("call", "0x6f037350"),
      "**p3 经 FUN_6f037350 tag/id 解析＝AGILE 槽址引用面**（p2/p3 非裸 float）")
check("E3.signbit", s3.get(0x6F0466E9) == ("mov", "edx, dword ptr [esi + 0x14]")
      and s3.get(0x6F0466EC) == ("shr", "edx, 0x1f")
      and s3.get(0x6F0466EF) == ("add", "edx, edx"),
      "解析对象 [+0x14] 符号位×2（0/2）")
check("E3.apply", s3.get(0x6F0466F5) == ("call", "0x6f0464f0"),
      "FUN_6f0464f0(新对象, p2, 方向位)＝施加核（callee 面沿留）")
check("E3.vt18", s3.get(0x6F0466FE) == ("push", "esi")
      and s3.get(0x6F0466FF) == ("call", "dword ptr [edx + 0x18]"),
      "vt+0x18(解析对象)")
check("E3.duration", s3.get(0x6F046709) == ("ucomiss", "xmm0, dword ptr [0x6fbb81d4]")
      and s3.get(0x6F04671F) == ("mov", "eax, dword ptr [0x6fb59730]")
      and s3.get(0x6F046728) == ("cmovne", "eax, edx")
      and s3.get(0x6F04672C) == ("call", "0x6f0467d0"),
      "p4 解引 float==DAT(0.0)→时长缺省 [0x6fb59730]（cmovne·lafh 相等判别惯式）"
      "→FUN_6f0467d0(时长)")
check("E3.reg", s3.get(0x6F046731) == ("push", "dword ptr [ebp + 0x14]")
      and s3.get(0x6F046736) == ("push", "dword ptr [ebp + 0x10]")
      and s3.get(0x6F046739) == ("call", "0x6f0467f0"),
      "FUN_6f0467f0(新对象, p2, p3)＝句柄对登记（与 R456 清槽臂同函数双用）")

# ---------- J 在档 join ----------
import subprocess
e = subprocess.run(["git", "show", "HEAD:docs/evidence/e0213.md"],
                   capture_output=True, cwd=REPO).stdout.decode("utf-8", errors="replace")
check("J.r339.b2", "FUN_6f342730" in e and "bit0(&1)→FUN_6f347970(active,1,speed)" in e,
      "R339 增补② FUN_6f342730 297B 体级＋双轴原语调用形在档（axis∈{0,1} 对合源）")
check("J.r456.formula", "cvtps2pd" in e and "θ=axis" in e,
      "R456 θ 参数公式节在档（本刀勘正对象）")

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-THETA2-EV（battle 台账 R457）＝R456 沿留① axis 装配源闭合＋R456 定谳③勘正＝"
     "键盘臂四站 call 形字节对合（0x204→dir4/0x205→dir1/0x206→dir8/0x207→dir2·pressed/speed"
     "[cam+0x500]/0）＝FUN_6f342730 内 bit→双轴原语字面 0/1（R339 增补② 在档）＝**axis∈{0,1}"
     "二值（非弧度角自由域）＝R456 定谳③勘正收窄（θ=axis 原值作弧度字节级维持·θ∈{0,1 弧度}"
     "二值域）**＋FUN_6f03e6e0 118B 全形（分配/初值/透传）＋FUN_6f0466d0 114B 全形（p3 tag "
     "解析/FUN_6f0464f0 施加核/时长缺省/FUN_6f0467f0 登记）＝p2/p3 为槽址引用面（与 6f347970 "
     "传栈 float 暂存址的张力＝登记观察未决）。零 REA job、零 crates/ 改动、零 War3.exe 启动"
     "/attach、零运行期探针。")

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
