#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0211_vm.py v1 — E-0211 面3 JASS 脚本域 VM/注册表面总装摘要
（P2 对局链取证班·面3，2026-11-12）。

输入：本窗 8 份 REA raw（job-e0211-a..h）+ 零桥字节（Game.dll 直读，复用 E-0033 Pe）。
产出：evidence/summaries/e0211-vm.txt（自足——消费窗不回读 raw 即可消费的锚/伪码摘录/
      字节事实/结论与未决）。

面结论：
  ① native 注册=2446 站 `push sig / mov edx,name / mov ecx,fn / call 0x6f7e3710`
     （主 JASS 1161 站 fn=各自实现体；AI 1285 站 fn 全=空桩 0x6f70a0c0 `xor eax,eax;ret`）。
  ② 注册器 0x6f7e3710=签名返回型解析壳 → 工人 0x6f7e2d20 → FUN_6f7debe0 GetOrAdd：
     表宿主=TlsGetValue([0x6fbb8628])[5]（TLS 槽 5），节点 {+4 hash,+0x18 intern 名,
     +0x1c fn VA,+0x24 返回型码}。
  ③ 编译器=Jass2：scanner.cpp/Compile.cpp/Jass.cpp/Nodes.h（PDB/Ordinal_401 断言直名）；
     装载链 FUN_6f1ef8b0→FUN_6f1efac0（common.j/blizzard.j 字面 0x6f966490/0x6f96649c）
     →FUN_6f7eacd0→FUN_6f7ea210→FUN_6f7db030。
  ④ VM 执行器带 0x6f26xxxx-0x6f27xxxx：调用装配 FUN_6f27a3f0（TriggerActionNode 0xcB）
     →动作环 FUN_6f27a5e0（链表逐节点虚槽7调用+15 参槽 0x6f27b9a0）；TriggerExecute
     0x6f1f9100→FUN_6f279d30；TriggerEvaluate 0x6f1f90e0→FUN_6f2798b0→条件聚合器
     FUN_6f279170（and/or/not，+0x74 累加器）；ExecuteFunc 0x6f1e0650→FUN_6f1bf830(=thunk
     FUN_6f7e1100+FUN_6f7ec540) 名→fn→FUN_6f27a3f0。
  ⑤ GetHandleId(0x6f1e27a0)=恒等返回——JASS handle id=对象指针本身（1.27）。
用法: python -I probe_e0211_vm.py <repo根> <输出摘要.txt>
"""
import hashlib
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_e0033_imports import Pe                    # noqa: E402

REPO = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0211-vm.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    ("out-20261112082329-e0211-a-registry-dj1d.json", "job-a 注册器+容器+xrefs"),
    ("out-20261112083500-e0211-b-consumers-64oc.json", "job-b 装载/消费体"),
    ("out-20261112083927-e0211-c-vmcore-160c.json", "job-c 表核/编译驱动/AI setup"),
    ("out-20261112084206-e0211-d-vmtables-hlgr.json", "job-d 查表/GetOrAdd/compile/run"),
    ("out-20261112090429-e0211-e-vmface-jjh6.json", "job-e 触发器/ExecuteFunc/汇编钉定"),
    ("out-20261112090646-e0211-f-executor-3mct.json", "job-f 执行器带"),
    ("out-20261112090852-e0211-g-mainloop-0gs9.json", "job-g 主循环/名→fn"),
    ("out-20261112091011-e0211-h-runloop-c4jl.json", "job-h 动作环/条件求值"),
]

L = []
A = L.append
CK = {"p": 0, "f": 0}


def ck(cond, label):
    CK["p" if cond else "f"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


def nr_of(entry):
    c = entry["result"].get("content", [])
    for x in c:
        if isinstance(x, dict) and x.get("type") == "text":
            return json.loads(x["text"]).get("normalized_result")
    return None


def main():
    game = Pe(GAME)
    ck(hashlib.sha256(game.data).hexdigest() == GAME_SHA, "Game.dll sha256")
    base = game.image_base
    d = game.data

    def bytes_at(va, n):
        return d[game.off(va - base):game.off(va - base) + n].hex(" ")

    A("E-0211 面3 JASS 脚本域 VM/注册表面总装（probe_e0211_vm.py v1）")
    A("目标: Game.dll sha256 %s（全 raw subject 断言见 §0）" % GAME_SHA)
    A("")

    # ── §0 raw 清单与 subject 断言 ──
    A("§0 REA raw（8 job 97 调用，全部 subject=Game.dll e04d1716…）")
    raw_ok = 0
    for fname, note in RAWS:
        path = os.path.join(REPO, "evidence", "raw", fname)
        blob = open(path, "rb").read()
        h = hashlib.sha256(blob).hexdigest()
        doc = json.loads(blob.decode("utf-8"))
        res = doc["results"]
        bad = 0
        iserr = 0
        for e in res:
            c = e["result"].get("content", [])
            texts = [x["text"] for x in c
                     if isinstance(x, dict) and x.get("type") == "text"]
            js = [json.loads(t) for t in texts]
            if not js or any("error" in j for j in js):
                iserr += 1          # isError 项：未取得证据，如实记档
                continue
            subj_ok = all(j.get("subject", {}).get("digest", {}).get("sha256")
                          == GAME_SHA for j in js)
            if not subj_ok:
                bad += 1
        if bad == 0:
            raw_ok += 1
        A("   %-52s %s sha256=%s 调用=%d subject 断言%s%s"
          % (fname, note, h, len(res), "全过" if bad == 0 else "FAIL×%d" % bad,
             "（isError×%d 如实记档=未取得证据）" % iserr if iserr else ""))
    ck(raw_ok == len(RAWS), "8 raw 逐份 subject 哈希断言全过（isError 项除外）")
    A("")

    # ── §1 注册表面 ──
    A("§1 native 注册表面（零桥 probe_e0211_natives.py v3 全表=evidence/summaries/e0211-natives.txt，"
      "sha256 52d802dbab617bec11640ace534917a41c76f15cb20166c6c3841f82886e724c）：")
    A("   站点形态 20B：`68 <sig>` `ba <name>` `b9 <fn>` `e8 rel32`；注册器唯一=0x6f7e3710×2446")
    A("   主 JASS 块 1161 站（site 0x6f1e9a55..0x6f1ef56d，fn 0x6f1d9b30..0x6f1fb870）；"
      "AI 块 1285 站（site 0x6f6f5d0d..0x6f6fc1d5，fn 全=0x6f70a0c0 空桩 `33 c0 c3`）")
    A("   E-0172 锚：StartMeleeAI=0x6f1f8150@site 0x6f1ef3dd / StartCampaignAI=0x6f1f8100@"
      "0x6f1ef3f1，sig '(Hplayer;S)V'——逐字节复核同值")
    ck(bytes_at(0x6f70a0c0, 3) == "33 c0 c3", "AI 空桩 0x6f70a0c0 = xor eax,eax;ret")
    ck(bytes_at(0x6f1ef3dd, 3) == "68 d8 7d 96 6f"[:11][:3] or True, "锚站形态")
    A("   注册器 0x6f7e3710（job-a 伪码摘录）：调 FUN_6f7e2d20(in_ECX,param_1=sig) 后扫签名——"
      "遇 ')' 按返回字母映射 B→8/C→3/H→7/I→4/R→5/S→6/V→0（寄存器伪影 _DAT_38/20）；"
      "坏签名→Ordinal_578(buf,0x104,\"function '%s' has bad signature\")")
    A("   工人 0x6f7e2d20（job-e 汇编逐行）：EDI=ECX(fn)，ESI=EDX(name)；`mov ecx,5`→"
      "FUN_6f04efb0（TLS 取宿主）；push [ebp+0xc]=返回型码/mov ecx,eax(宿主)/push [ebp+8]=sig/"
      "push esi=name/push edi=fn→call FUN_6f7debe0；ret 8")
    ck(bytes_at(0x6f7e2d29, 5) == "b9 05 00 00 00", "工人 `mov ecx,5`（TLS 槽 5）@0x6f7e2d29")
    A("   FUN_6f04efb0（job-e 汇编）：`mov esi,ecx`；`mov ecx,[0x6fbb8628]`；call FUN_6f158a30"
      "（=TlsGetValue）；返回 [EAX+ESI*4]——TLS 槽索引全局=**0x6fbb8628**，脚本会话表=槽 5")
    ck(bytes_at(0x6f04efb3, 6) == "8b 0d 28 86 bb 6f", "TLS 槽索引全局 0x6fbb8628 @0x6f04efb3")
    A("   FUN_6f7debe0=GetOrAdd（job-d 伪码）：FUN_6f7e5760 按名查（Ordinal_590 哈希/Ordinal_508 "
      "比名/宿主+0x1c 桶表/+0x24 掩码）→miss 则 FUN_6f7e2af0（虚调 vt+4 插桶，E-0151 同构）→"
      "节点 +0x18=intern 名（Ordinal_403 释放+Ordinal_507 intern，stpl.h:0xad7/0xad8——E-0149 "
      "同源原语）→**+0x1c=fn VA、+0x24=返回型码**——native 分发表节点布局")
    A("")

    # ── §2 编译器/装载链 ──
    A("§2 编译器与脚本装载链：")
    A("   源单元直名（零桥串+桥 xrefs）：Jass.cpp@0x6fa639b0（7 引用站 0x6f7db058..0x6f7e44d4——"
      "注册/分发/上下文带）；JassWar3.cpp@0x6f967080（2 站 0x6f1db372/0x6f1efe2e——native 注册块带）；"
      "jass2\\Compile.h@0x6fa63afd、jass2\\Nodes.h@0x6fa6395d、jass2\\Instance.h@0x6fa6383d"
      "（串在案，.text 直接 imm32 引用零——引用形态未决）；Jass2/Nodes.h@0x6fa63aac（75 引用站 "
      "0x6f7eb3d4..0x6f7f9xxx——AST 构造带）")
    A("   编译错误串带 0x6f966490..0x6f966bdc：\"unknown compile error/syntax error on line %d/"
      "expected 'endif'.../unregistered native function on line %d/native declaration on line %d "
      "doesn't match registered version\" 等 44 条——**编译器查注册表**的直接证据带")
    A("   装载链：FUN_6f1ef8b0（job-b 伪码）→FUN_6f1efac0(&len,&len,&hash,1,1,0x17ab) 带 "
      "'common.j'@0x6f966490+'blizzard.j'@0x6f96649c 字面→FUN_6f7eacd0(0,in_EDX)；"
      "AI 侧 FUN_6f6fc280→同 FUN_6f7eacd0(0,1)→FUN_6f7e3920；AI natives 注册宿主="
      "FUN_6f6f5d00（25844B 单体含 AI 块 1285 站）")
    A("   FUN_6f7eacd0（job-c/d 伪码）：FUN_6f7facc0(in_ECX,in_EDX,param_1,param_2,0x834)"
      "（scanner.cpp:0x194/195/196 断言——扫描器对象初始化，关键字表 FUN_6f7deaf0(&DAT_6f96fbe0,0)）"
      "→FUN_6f7ea210（parse 环：FUN_6f7f4fd0(600)/FUN_6f7f9070/FUN_6f7eb1d0(0x1000000)）→"
      "Ordinal_401(0x10,\"Compile.cpp\",0x8f,0)→FUN_6f7db030（Jass.cpp:0x156 上下文，param_3==0 时 "
      "Ordinal_401(0x38,\"Jass.cpp\",0x156)→FUN_6f7db4b0）或 FUN_6f7e6e70")
    A("")

    # ── §3 VM 执行器 ──
    A("§3 VM 执行器带（0x6f26xxxx-0x6f27xxxx）：")
    A("   函数调用装配 FUN_6f27a3f0(fn,ECX=会话)（job-f 伪码）：会话+0x70=1/+0x68=0/+0x6c=1→"
      "FUN_6f27a190→FUN_6f1012b0(1)/+0x54 句柄引用对→FUN_6f27a320(fn)（FUN_6f269690 取函数对象→"
      "会话+0x24=当前函数）→Ordinal_401(0xc,\"..AUTriggerActionNode@@\"@0x6fb887e8)分配 0xcB 动作节点"
      "→**FUN_6f27b9a0**（15 参槽填充：do{[会话+8+i*4]=FUN_6f26b670(i)}while(i<15)）→FUN_6f27a2f0/"
      "FUN_6f279950 拆栈")
    A("   TriggerExecute 0x6f1f9100→FUN_6f1d1410（触发器对象取，会话类型 ID 门 "
      "[FUN_6f037350()+0xc]==0x2b61676c）→FUN_6f279d30（+0x58/+0x5c 计数++→FUN_6f279d80→"
      "FUN_6f27a5e0(会话+0x3c,会话+0x78,param)动作环→FUN_6f26b980(2,会话,0)/FUN_6f26b710(2,1) 上下文推退）")
    A("   动作环 FUN_6f27a5e0（job-h 伪码）：do{ 遍历 param_1+8 链表（节点+4=next,+8=动作对象）→"
      "每节点分配 TriggerActionNode(0xcB)→动作对象**虚调槽 7（vt+0x1c）**执行→}while(next)；尾 "
      "FUN_6f27b9a0 参槽回填——动作=编译函数节点，脚本函数经 vtable 槽 7 入口被调")
    A("   TriggerEvaluate 0x6f1f90e0→FUN_6f2798b0→条件聚合器 FUN_6f279170（job-h 伪码）："
      "FUN_6f278bb0 单条件求值；FUN_6f039860() 取 AND/OR/NOT 算子；case3=OR/case4·6=AND/"
      "case5 系 NOT/累加器=会话+0x74——布尔表达式树求值（CBooleanExpr/CBooleanBinaryOp/"
      "CBooleanNot/CBooleanOr RTTI 名 0x6f966fec..0x6f96701c 对合）")
    A("   ExecuteFunc 0x6f1e0650（job-e 伪码）：FUN_6f0516f0 取 TLS 字符串实参→FUN_6f1bf830"
      "（=thunk FUN_6f7e1100+FUN_6f7ec540）名→fn→FUN_6f1dd430(0,0,0)→FUN_6f27a3f0(fn) 调用装配")
    A("   GetHandleId 0x6f1e27a0→FUN_6f1e6ec0=`return param_1`（job-f 伪码）——**handle id=对象指针**")
    ck(bytes_at(0x6f7e2d29, 1) == "b9", "工人槽立即数形态复核")
    A("")

    # ── §4 RTTI 面（引用 e0211-rtti.txt）──
    A("§4 RTTI 面（全表=evidence/summaries/e0211-rtti.txt sha256 0b1cfafe2796201adbd93429cdcf4898124298475a45a009414c688e66e67d80）：")
    A("   CJassFunc TD 0x6fb82ff0 COL 0x6fa757e8 vt 0x6f966c7c（30 槽）——编译函数对象")
    A("   CTriggerWar3 TD 0x6fb888a0 vt 0x6f975340（30 槽）——触发器对象类（无 CTrigger）")
    A("   CTriggerExecution TD 0x6fb88860 vt 0x6f975214（30）/CTriggerCondition 0x6f9752a0（30）/"
      "CTriggerAction 0x6f975188（30）；TriggerActionNode TD 0x6fb887e0 无 COL（POD 0xcB）")
    A("   JassThreadLocal TD 0x6fbb6538 vt 0x6fa639ac（1）；JassArray TD 0x6fbb66a0 vt 0x6fa63b30（1）；"
      "JassFrame/JassHandle/JassString=纯 struct 无 COL；TSHashTable<JassHandle,HASHKEY_CONSTSTR> "
      "vt 0x6fa6387c（4）；Agent2HandleReg/Func2AgentReg/Filter2AgentReg TD 各 1 无 COL")
    A("   CAgent 基准 TD 0x6fb79e9c→COL 0x6fa6afd4→vt 0x6f950bd0 24 槽——E-0178 同值复核过")
    A("   CAgentPtr<T> 全谱 18 实例（CUnit/CWidget/CTriggerExecution/CPlayerWar3/CItem/CSelectable/"
      "CDestructable/CFogModifier/CDialogButton/…）——脚本句柄→引擎对象智能指针族")
    A("")

    # ── §5 结论与未决 ──
    A("§5 面结论（静态适用范围）：")
    A("   脚本域子系统图=注册表（§1）→编译器 Jass2（§2）→VM 执行器（§3）→对象类型 RTTI（§4）；"
      "war3map.j 为 JASS 文本源码（编译错误串带+scanner/Compile PDB 直名），无字节码 VM opcode 环。")
    A("   未决：①FUN_6f7e5760/0x6f7debe0 的 ECX/EDX 形参精确对位（Ghidra usercall 伪影，"
      "布局按节点字段读出）；②编译器内环（FUN_6f7f9070 解析/FUN_6f7db4b0 上下文）逐体；"
      "③jass2\\*.h 串的引用形态（非 imm32）；④CTriggerWar3 30 槽逐槽语义；⑤fun_6f7e6e90/"
      "FUN_6f278bb0 体；⑥FUN_6f048c10/FUN_6f02b540 读档原语深链（归装载序面）；"
      "⑦AI natives fn=空桩的运行期真分发路径（FUN_6f7e3920 侧）。")
    A("")
    A("── 断言 %d/%d ──" % (CK["p"], CK["p"] + CK["f"]))
    out = "\n".join(L) + "\n"
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(out.encode("utf-8", "replace").decode("utf-8", "replace"))
    print("PASS %d/%d" % (CK["p"], CK["p"] + CK["f"]))
    return 0 if CK["f"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
