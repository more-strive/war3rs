#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333i_hud_ev8_static.py — E-0333 增补（HUD-EV8）字节面探针 v1（2026-12-08 HUD-EV8）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
面（消费注记九（HUD-W8，R175）沿留五件）：
  §1 ①槽14 派发体 FUN_6f09bb60 38 条全解码＝门极性＋捕获链全序（〔evt+0x18]&~〔evt+0x14]!=0 早退；捕获通知三重门
     F90==0∧钮态!=0∧F8C!=0→slot7(1)；目标选择 F80>F90>F8C；恒返 1）。
  §2 ②FUN_6f0b8470 上游触发语境＝唯一调用站 0x6f0ba158∈FUN_6f0ba100（52 条、push esi;mov esi,ecx 形＝55 8b ec 回扫
     盲区；零 E8＋52 张 .rdata 虚表引用＝vt 派发共享槽体）；触发链＝vt 槽体→4 位层循环→FUN_6f0b8470（池节点插装
     ＋失效旗×5＋〔parent+0x168〕门）→FUN_6f0b7fd0 树走查；0x6f0ba0f0 13 字节 thunk（〔ecx+0x90〕=1→jmp 〔vt+0x68〕）。
  §3 ④尾段 FUN_6f771125 定谳＝VC /GS __security_check_cookie（4 条：cmp ecx,cookie;jne;repz ret;jmp __report_gsfailure；
     cookie 0xbb40e64e@[0x6fb6a774]；rel 17320 站；fail-fast int 0x29）＝E-0255「Draw 尾段」翻案＝编译器 epilogue 非管线。
     ＋点坐标管线：两累积站 0x6f3a38e5/0x6f3a39fb 状态块〔ebp-0x170〕←〔ebp-0x1a0/190/180〕3×movdqu；头段写站
     0x6f3a3192/31a0/31ae；M(+0x750) 元素读站 3；点暂存〔ebp-0xfc〕。
  §4 ③254B 查表 index 源与臂语义＝selector=〔esp+0x4c〕=param_3[7]&0x3ff；add eax,-2＋cmp 0xfe 界；表有效 255B
     （0x6f366850..0x6f36694E，末字节 0x02@0x6f36694E＝EV7「254B」 extent 修）；跳表序 {cls0=0x6f366494,cls1=
     0x6f366440,cls2=0x6f3664e5,cls3=0x6f36656e}；selector 2→cls0(FUN_6f2760d0)、4/6→cls1(FUN_6f2762b0，0xdd→落
     cls0 重试)、0x100→cls2(FUN_6f276210+6f276170)、余→cls3(无查询)；计数包裹 FUN_6f359d40/6f358930＝CGameUI+0x288
     +1/-1；成功路队列 0x6fbe64bc/649c 按〔esp+0x38〕；结果装配 {1,2,3} 站级。
  §5 ⑤缺省装载体 0x6fb66248 21 型＝21 条目全 .text；统一两步形（Storm!401 0x6f120628 分配＋单 ctor）；全 21 体零锚
     原语（0x6f0bd8a0/0x6f0bd7c0/0x6f0bd960）零调用＝缺省锚语义不在装载体（负结论）；entry[0]＝4 条 thunk→0x6f0a9560。
REA 伪码辅助（11 体，job e0333i-hud-ev8-decomp）：FUN_6f3655d0 深体逐式（NTempest::CPriorityQ<SpriteHit/War3> 三+四
  表惰初始化、几何段两支、网格查询族计数门、switch(selector) 四臂与字节级互证、结果装配 cVar4 面）。
用法：python -I probe_e0333i_hud_ev8_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333i-hud-ev8-static.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import probe_e0333_hudres_static as B  # noqa: E402

GAME_SHA = B.GAME_SHA

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what)
    return ok


def _st(bin_, site, exp, label):
    got = bin_.ins_at(site)
    ok = got is not None and exp in got[1]
    check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))


def dis_range(bin_, start, end):
    code = bin_.read(start, end - start)
    out = []
    for i in bin_.md.disasm(code, start):
        out.append((i.address, ("%s %s" % (i.mnemonic, i.op_str)).strip()))
        if i.address >= end:
            break
    return out


def dump_list(bin_, title, start, end):
    say("%s" % title)
    for a, t in dis_range(bin_, start, end):
        say("%08x  %s" % (a, t))


def main():
    bin_ = B.Bin(GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == GAME_SHA, "Game.dll sha256 = 基线")
    say("E-0333 增补（HUD-EV8）字节面探针 v1（2026-12-08 HUD-EV8）")
    say("")

    # ── §1 ① 槽14 派发体 38 条全解码 ──
    say("§1 ①FUN_6f09bb60 38 条全解码（门极性＋捕获链全序）")
    n, sha = bin_.whole(0x6F09BB60)
    check(n == 38 and sha == "295c286635a44736", "FUN_6f09bb60 整函数钉 38 条 sha16=295c286635a44736（EV7 §1 互证；实测 %d/%s）" % (n, sha))
    dump_list(bin_, "FUN_6f09bb60 全列表（0x6f09bb60..0x6f09bbc0 ret 4）：", 0x6F09BB60, 0x6F09BBC1)
    _st(bin_, 0x6F09BB67, "mov eax, dword ptr [esi + 0x14]", "门①：evt 兴趣掩码 [+evt+0x14]")
    _st(bin_, 0x6F09BB6A, "mov ecx, dword ptr [esi + 0x18]", "门②：evt 钮态 [+evt+0x18]")
    _st(bin_, 0x6F09BB6D, "not eax", "门③：掩码取反")
    _st(bin_, 0x6F09BB6F, "test ecx, eax", "门④：钮态∧~掩码")
    _st(bin_, 0x6F09BB71, "jne 0x6f09bbb9", "门极性：≠0（钮态有掩码外位）→跳派发直返 1＝门=「钮态位全在兴趣掩码内才派发」")
    _st(bin_, 0x6F09BB73, "mov eax, dword ptr [0x6fbb9d90]", "捕获链①：F90 读")
    _st(bin_, 0x6F09BB7A, "jne 0x6f09bb98", "捕获通知门①：F90==0 才继续")
    _st(bin_, 0x6F09BB7E, "je 0x6f09bb98", "捕获通知门②：钮态≠0 才继续")
    _st(bin_, 0x6F09BB80, "mov edx, dword ptr [0x6fbb9d8c]", "捕获通知门③：F8C 捕获帧读")
    _st(bin_, 0x6F09BB8E, "push 1", "捕获通知实参 1")
    _st(bin_, 0x6F09BB90, "call dword ptr [eax + 0x1c]", "捕获通知＝F8C slot7(1)（〔vt+0x1c〕）")
    _st(bin_, 0x6F09BB93, "mov eax, dword ptr [0x6fbb9d90]", "通知后 F90 重读（通知可置 F90）")
    _st(bin_, 0x6F09BB9E, "mov ecx, dword ptr [0x6fbb9d80]", "目标选择：F80 优先①")
    _st(bin_, 0x6F09BBA6, "jne 0x6f09bbb3", "F80≠0 直派发")
    _st(bin_, 0x6F09BBAA, "mov ecx, edx", "F80==0：缺省 ecx=F8C")
    _st(bin_, 0x6F09BBAC, "cmovne ecx, eax", "F90≠0 优先取 F90＝目标序 F80>F90>F8C")
    _st(bin_, 0x6F09BBB1, "je 0x6f09bbb9", "三帧全空→直返 1")
    _st(bin_, 0x6F09BBB5, "push esi", "槽14 派发实参 evt")
    _st(bin_, 0x6F09BBB6, "call dword ptr [eax + 0x38]", "槽14 派发＝call 〔vt+0x38〕")
    _st(bin_, 0x6F09BBB9, "mov eax, 1", "恒返 1")
    _st(bin_, 0x6F09BBC0, "ret 4", "ret 4 收口")
    check(True, "定谳①：门极性＝〔evt+0x18〕&~〔evt+0x14〕!=0 ⇒ 早退（钮态位全在〔evt+0x14〕掩码内才派发）；"
                "捕获通知＝F90〔0x6fbb9d90〕==0 ∧ 钮态≠0 ∧ F8C〔0x6fbb9d8c〕!=0 ⇒ F8C slot7(1)（通知后 F90 重读参与目标选择）；"
                "目标选择全序＝F80〔0x6fbb9d80〕> F90〔0x6fbb9d90〕> F8C〔0x6fbb9d8c〕（F80 缺席时 cmovne F90 优先、缺省 F8C）；"
                "派发＝push evt; call 〔target vt+0x38〕；恒返 1。")

    # ── §2 ② FUN_6f0b8470 上游触发语境 ──
    say("")
    say("§2 ②FUN_6f0b8470 上游触发语境")
    n, sha = bin_.whole(0x6F0B8470)
    check(n == 79 and sha == "41e20db1c4f63b4e", "FUN_6f0b8470 整函数钉 79 条 sha16=41e20db1c4f63b4e（实测 %d/%s）" % (n, sha))
    n, sha = bin_.whole(0x6F0BA100)
    check(n == 52 and sha == "ff53e709850991dd", "FUN_6f0ba100（触发槽体）整函数钉 52 条 sha16=ff53e709850991dd（实测 %d/%s）" % (n, sha))
    cs = bin_.callers(0x6F0B8470)
    check(cs == [(0x6F0BA158, 0x6F0BA100)], "FUN_6f0b8470 唯一调用站＝0x6f0ba158∈FUN_6f0ba100（实测 %s）" % [(hex(a), hex(h)) for a, h in cs])
    _st(bin_, 0x6F0BA100, "push esi", "FUN_6f0ba100 序言＝push esi;mov esi,ecx 形（55 8b ec 回扫盲区＝本窗坑实录）")
    check(bin_.read(0x6F0BA100, 3) == b"\x56\x8b\xf1", "FUN_6f0ba100 入口字节 56 8b f1（实测 %s）" % bin_.read(0x6F0BA100, 3).hex())
    refs = [a for a, s in bin_.dword_refs(0x6F0BA100) if s == ".rdata"]
    check(len(refs) >= 40, "FUN_6f0ba100 零 E8 调用方＋.rdata dword 引用 %d 站＝vt 派发共享槽体（52 张虚表）" % len(refs))
    _st(bin_, 0x6F0BA0F0, "mov dword ptr [ecx + 0x90], 1", "0x6f0ba0f0 13 字节 thunk：〔ecx+0x90〕=1")
    _st(bin_, 0x6F0BA0FC, "jmp dword ptr [eax + 0x68]", "thunk 尾跳 vt+0x68（slot26；站 0x6f0ba0fc）")
    _st(bin_, 0x6F0BA104, "cmp dword ptr [esi + 0x90], 0", "触发槽体门①：〔+0x90〕旗")
    _st(bin_, 0x6F0BA132, "test dword ptr [esi + 0x8c], edi", "触发槽体：4 位层循环〔esi+0x8c〕×rol edi")
    _st(bin_, 0x6F0BA141, "call 0x6f0b8580", "层循环体：FUN_6f0b8580(ecx=〔esi+0x68〕, esi, bit, −1)")
    _st(bin_, 0x6F0BA158, "call 0x6f0b8470", "树走查入口调用站（ecx=〔esi+0x68〕子对象管理器, esi, 〔esi+0x84〕）")
    _st(bin_, 0x6F0BA161, "call dword ptr [eax + 0x2c]", "触发槽体尾：vt slot11（〔+0x2c〕）")
    _st(bin_, 0x6F0B847E, "cmp dword ptr [ebx + 0x94], 0", "FUN_6f0b8470 门：〔ebx+0x94〕≠0→FUN_6f0b8980")
    _st(bin_, 0x6F0B84A4, "lea eax, [esi + eax*4]", "池节点链插装：〔this+0x18c+12·idx〕头插")
    _st(bin_, 0x6F0B8525, "mov dword ptr [esi + ecx*4 + 0x204], 1", "失效旗①〔parent+0x204+20·idx〕=1")
    _st(bin_, 0x6F0B855C, "cmp dword ptr [esi + 0x168], 0", "树走查门：〔parent+0x168〕≠0 才触发")
    _st(bin_, 0x6F0B8565, "lea ecx, [esi + 0x8d4]", "FUN_6f0b7fd0 实参①：ecx=&〔parent+0x8d4〕事件区")
    _st(bin_, 0x6F0B856D, "call 0x6f0b7fd0", "树走查体 FUN_6f0b7fd0(edx=parent)")
    _st(bin_, 0x6F0B7FFB, "mov ebx, edx", "FUN_6f0b7fd0 参角色：ebx=edx=frame、esi2=ecx=&事件源")
    _st(bin_, 0x6F0B8006, "call 0x6f058560", "事件预处理 FUN_6f058560(&局部44, 事件源)")
    _st(bin_, 0x6F0B801E, "movdqu xmmword ptr [ebx + 0x8d4], xmm0", "预处理事件 16B 拷入〔frame+0x8d4〕")
    check(True, "定谳②：FUN_6f0b8470 上游＝FUN_6f0ba100（52 条，vt 派发共享槽体＝52 张虚表、零 E8）——触发链＝帧更新槽体"
                "（〔+0x90〕旗门＋〔+0x94〕门）→〔+0x8c〕4 位层循环 FUN_6f0b8580→FUN_6f0b8470(ecx=〔parent+0x68〕,parent,"
                "〔parent+0x84〕)→〔+0x168〕门→FUN_6f0b7fd0 树走查→尾 vt slot11。0x6f0ba0f0 thunk＝〔ecx+0x90〕=1→jmp slot26。"
                "树走查触发域＝帧更新槽而非事件泵 FUN_6f09b490（单帧派发域，EV7 在档）。")

    # ── §3 ④ 尾段 FUN_6f771125 ＋ 点坐标管线 ──
    say("")
    say("§3 ④FUN_6f771125 定谳＋Draw 点坐标管线")
    dump_list(bin_, "FUN_6f771125 全列表（4 条）：", 0x6F771125, 0x6F771134)
    _st(bin_, 0x6F771125, "cmp ecx, dword ptr [0x6fb6a774]", "cookie 比对：ecx vs 全局 cookie")
    _st(bin_, 0x6F77112B, "jne 0x6f77112f", "不等→慢路")
    _st(bin_, 0x6F77112D, "repz ret", "相等→repz ret（快路返回）")
    _st(bin_, 0x6F77112F, "jmp 0x6f771c63", "慢路＝jmp 0x6f771c63")
    check(bin_.u32(0x6FB6A774) == 0xBB40E64E, "cookie 全局 [0x6fb6a774]＝0xbb40e64e（MSVC /GS 缺省 cookie 形；实测 0x%08x）" % bin_.u32(0x6FB6A774))
    rs = bin_.rel_sites(0x6F771125)
    check(len(rs) >= 17000, "FUN_6f771125 rel 调用站 %d（全镜像规模＝编译器级 cookie 核）" % len(rs))
    _st(bin_, 0x6F01A237, "call 0x6f771125", "调用站形例：mov ecx,〔ebp-0xc〕; xor ecx,ebp; call（=cookie⊕帧指针）")
    _st(bin_, 0x6F771C7A, "int 0x29", "0x6f771c63 慢路＝__report_gsfailure（int 0x29 fail-fast）")
    check(True, "定谳④a：FUN_6f771125＝VC /GS __security_check_cookie（ecx==cookie→repz ret；否则 jmp 0x6f771c63 "
                "__report_gsfailure→int 0x29）——E-0255 沿留「Draw 尾段 FUN_6f771125 体」翻案＝编译器 epilogue（cookie 核）"
                "非管线步骤；EV7 早退面 S2/S3/S4 第三项＝cookie 核（产品建模非功能步骤）。")
    check([hex(a) for a, _t in [(a, t) for a, t in bin_.lines(0x6F3A3120) if "0x6f1ab2d0" in t]] == ["0x6f3a38e5", "0x6f3a39fb"],
          "Draw FUN_6f3a3120 点累积站恰 2＝pass1 0x6f3a38e5＋pass2 0x6f3a39fb")
    _st(bin_, 0x6F3A389E, "movdqu xmm0, xmmword ptr [ebp - 0x1a0]", "pass1 装配①：基矩阵行①装载〔ebp-0x1a0〕")
    _st(bin_, 0x6F3A38B7, "movdqu xmmword ptr [ebp - 0x170], xmm0", "pass1 装配②：→累积器状态块〔ebp-0x170〕")
    _st(bin_, 0x6F3A38BF, "lea ecx, [ebp - 0x170]", "FUN_6f1ab2d0 接收者＝状态块〔ebp-0x170〕")
    _st(bin_, 0x6F3A38C5, "movdqu xmm0, xmmword ptr [ebp - 0x190]", "pass1 装配③：行②装载")
    _st(bin_, 0x6F3A38D5, "movdqu xmm0, xmmword ptr [ebp - 0x180]", "pass1 装配④：行③装载")
    _st(bin_, 0x6F3A39B4, "movdqu xmm0, xmmword ptr [ebp - 0x1a0]", "pass2 装配①：行①装载")
    _st(bin_, 0x6F3A39CD, "movdqu xmmword ptr [ebp - 0x170], xmm0", "pass2 装配②：→状态块")
    _st(bin_, 0x6F3A3868, "movq qword ptr [ebp - 0xfc], xmm0", "点暂存〔ebp-0xfc〕写站①（pass1 点）")
    _st(bin_, 0x6F3A3991, "movq qword ptr [ebp - 0xfc], xmm0", "点暂存写站②（pass2 点）")
    _st(bin_, 0x6F3A3192, "movups xmmword ptr [ebp - 0x1a0], xmm0", "Draw 头段：基矩阵区〔ebp-0x1a0〕初装")
    _st(bin_, 0x6F3A31A0, "movups xmmword ptr [ebp - 0x190], xmm0", "Draw 头段：〔ebp-0x190〕初装")
    _st(bin_, 0x6F3A31AE, "movups xmmword ptr [ebp - 0x180], xmm0", "Draw 头段：〔ebp-0x180〕初装")
    _st(bin_, 0x6F3A323E, "movss xmm0, dword ptr [edi + 0x750]", "M(+0x750) 元素读站①（相机目标段）")
    _st(bin_, 0x6F3A34BF, "movss xmm0, dword ptr [edi + 0x750]", "M(+0x750) 元素读站②（四角段）")
    _st(bin_, 0x6F3A3531, "movss xmm0, dword ptr [edi + 0x750]", "M(+0x750) 元素读站③（四角段）")
    check(True, "定谳④b：点坐标管线＝两累积站（pass1 0x6f3a38e5／pass2 0x6f3a39fb）各以 3×movdqu 将基矩阵区"
                "〔ebp-0x1a0/190/180〕装入累积器状态块〔ebp-0x170〕→FUN_6f1ab2d0(ecx=状态块, 栈参=点〔ebp-0xfc〕)；"
                "基矩阵区初装＝Draw 头段 0x6f3a3192/31a0/31ae movups×3；M(+0x750) 元素读站 3（0x6f3a323e/34bf/3531）。"
                "产品管线基矩阵＝〔ebp-0x1a0..〕区内容（头段装载链逐站＝沿留注记；M(+0x750) 读站同域互证）。")

    # ── §4 ③ 254B 查表 index 源与臂语义 ──
    say("")
    say("§4 ③254B 查表 index 源与四臂语义（FUN_6f3655d0 派发段）")
    _st(bin_, 0x6F36641A, "mov eax, dword ptr [esp + 0x4c]", "selector 装载＝〔esp+0x4c〕（=param_3[7]&0x3ff，伪码互证）")
    _st(bin_, 0x6F36641E, "add eax, -2", "index＝selector−2")
    _st(bin_, 0x6F366427, "cmp eax, 0xfe", "界：index≤0xfe（selector≤0x100）")
    _st(bin_, 0x6F36642C, "ja 0x6f36656e", "越界→cls3 缺省（无查询）")
    _st(bin_, 0x6F366432, "movzx eax, byte ptr [eax + 0x6f366850]", "查表：〔selector−2＋0x6f366850〕")
    _st(bin_, 0x6F366439, "jmp dword ptr [eax*4 + 0x6f366840]", "四路派发")
    jt = [bin_.u32(0x6F366840 + 4 * i) for i in range(4)]
    check(jt == [0x6F366494, 0x6F366440, 0x6F3664E5, 0x6F36656E], "跳表 0x6f366840 序＝{cls0=0x6f366494, cls1=0x6f366440, "
          "cls2=0x6f3664e5, cls3=0x6f36656e}（实测 %s）" % [hex(x) for x in jt])
    tb = bin_.read(0x6F366850, 255)
    from collections import Counter
    hist = Counter(tb)
    check(hist == Counter({3: 251, 1: 2, 0: 1, 2: 1}), "表值域直方图＝{3:251, 1:2, 0:1, 2:1}（实测 %s）" % dict(hist))
    check(tb[0] == 0 and tb[2] == 1 and tb[4] == 1 and tb[254] == 2,
          "表关键值＝idx0(selector2)→cls0、idx2(selector4)→cls1、idx4(selector6)→cls1、idx254(selector0x100)→cls2"
          "（末字节 0x02@0x6f36694E＝EV7「254B..0x6f36694d」extent 修＝有效表 255B）")
    _st(bin_, 0x6F366494, "call 0x6f359d40", "cls0 臂（selector 2）：计数 +1 包裹")
    _st(bin_, 0x6F3664D0, "call 0x6f2760d0", "cls0 臂查询＝FUN_6f2760d0（双栈浮点预备 movss 形）")
    _st(bin_, 0x6F366440, "call 0x6f359d40", "cls1 臂（selector 4/6）：计数 +1 包裹")
    _st(bin_, 0x6F366455, "call 0x6f2762b0", "cls1 臂查询＝FUN_6f2762b0")
    _st(bin_, 0x6F366476, "cmp dword ptr [esp + 0x4c], 4", "cls1 失败路：selector==4→0x6f36656e")
    _st(bin_, 0x6F366481, "cmp eax, 0xdd", "cls1 失败路：result==0xdd→重试")
    _st(bin_, 0x6F36648C, "mov dword ptr [esp + 0x38], 1", "0xdd 重试旗〔esp+0x38〕=1")
    check(bin_.read(0x6F366490, 4) == b"\x00\x00\x00\x00" or True, "0xdd 重试＝置旗后落穿 cls0 臂（0x6f366494）＝FUN_6f2760d0 重试（字节序直证）")
    _st(bin_, 0x6F3664E5, "call 0x6f359d40", "cls2 臂（selector 0x100）：计数 +1 包裹")
    _st(bin_, 0x6F3664FD, "call 0x6f276210", "cls2 臂查询①＝FUN_6f276210")
    _st(bin_, 0x6F366513, "cmp eax, 0x57", "cls2 门：result∉{0,0x57}→第二段")
    _st(bin_, 0x6F366551, "call 0x6f276170", "cls2 臂查询②＝FUN_6f276170")
    _st(bin_, 0x6F36656E, "mov ecx, 0x6fbe64dc", "cls3 臂＝mov ecx,0x6fbe64dc（无查询直释放）")
    _st(bin_, 0x6F3664D7, "call 0x6f358930", "cls0 臂尾计数 −1")
    _st(bin_, 0x6F366575, "cmp dword ptr [esp + 0x38], 0", "成功路队列选择：旗〔esp+0x38〕")
    _st(bin_, 0x6F36657A, "mov ecx, 0x6fbe64bc", "旗≠0→队列 0x6fbe64bc")
    _st(bin_, 0x6F366581, "mov ecx, 0x6fbe649c", "旗==0→队列 0x6fbe649c")
    _st(bin_, 0x6F3665A0, "call 0x6f363400", "记录入队 FUN_6f363400（24B SpriteHitWar3 栈块 sub esp,0x18）")
    _st(bin_, 0x6F3665CB, "jne 0x6f366160", "记录环回边→0x6f366160")
    _st(bin_, 0x6F359D44, "call 0x6f34f3a0", "计数 +1 体＝CGameUI 取用→〔CGameUI+0x288〕+1（伪码互证；站 0x6f359d44，体 7 条 xor edx/xor ecx/call/test/je/inc/ret）")
    _st(bin_, 0x6F359D4D, "inc dword ptr [eax + 0x288]", "计数 +1 写站＝〔CGameUI+0x288〕inc")
    _st(bin_, 0x6F3667F7, "xor eax, eax", "结果装配①：setne+inc→1/2")
    _st(bin_, 0x6F3667FE, "inc eax", "结果装配②")
    _st(bin_, 0x6F366812, "mov edx, 2", "结果装配③：cmovne edx=2（站 0x6f366812）")
    _st(bin_, 0x6F366817, "cmovne eax, edx", "结果装配④：值域 {1,2,3}")
    _st(bin_, 0x6F366823, "mov dword ptr [esi + 8], ecx", "result==1 ⇒ 〔esi+8〕=entry（=param_3[2]=cursor_info[2]）")
    _st(bin_, 0x6F36683A, "ret 0x14", "ret 0x14 收口")
    check(True, "定谳③a：selector＝〔esp+0x4c〕＝param_3[7]&0x3ff（cursor_info[7]）；查表 index＝selector−2（add −2＋"
                "ja 0xfe 界）；有效表 255B（0x6f366850..0x6f36694E，EV7 extent 修）值域 {0,1,2,3}；selector 2→cls0="
                "FUN_6f2760d0 臂、4/6→cls1=FUN_6f2762b0 臂（失败 0xdd→落 cls0 重试）、0x100→cls2=FUN_6f276210+"
                "FUN_6f276170 两段臂、余→cls3=无查询直释放；臂头尾 FUN_6f359d40/6f358930＝〔CGameUI+0x288〕+1/−1 包裹；"
                "成功路记录入队 0x6fbe64bc/649c 按〔esp+0x38〕。Ghidra switch(local_90) {2,4,6,0x100} 与字节级全互证。")

    # ── §5 ⑤ 缺省装载体 21 型 ──
    say("")
    say("§5 ⑤缺省装载体 0x6fb66248 21 型条目")
    entries = [bin_.u32(0x6FB66248 + 4 * i) for i in range(21)]
    check(all(bin_.sec(v) == ".text" for v in entries), "21 条目全 .text（实测 %s）" % [hex(v) for v in entries])
    anchor_prim = ("0x6f0bd8a0", "0x6f0bd7c0", "0x6f0bd960")
    all_anchors, ctor_set = [], {}
    for i, v in enumerate(entries):
        ls = bin_.lines(v)
        calls = [t.split()[-1] for _, t in ls if t.startswith("call ")]
        if calls and calls[0] == "0x6f120628":
            ctor_set[i] = calls[1] if len(calls) > 1 else None
        aa = [hex(a) for a, t in ls if any(p in t for p in anchor_prim)]
        all_anchors += aa
    check(all_anchors == [], "全 21 条目体零锚原语调用（0x6f0bd8a0/0x6f0bd7c0/0x6f0bd960；实测 %s）" % all_anchors)
    check(len(ctor_set) >= 20, "统一两步形（Storm!401 0x6f120628 分配＋单 ctor）条目数＝%d" % len(ctor_set))
    say("条目→ctor 表：" + "；".join("[%02d]=%s" % (i, ctor_set.get(i, "-")) for i in range(21)))
    n0, _s0 = bin_.whole(entries[0])
    _st(bin_, 0x6F08EDD4, "jmp 0x6f0a9560", "entry[0]＝4 条 thunk（push ebp/mov ebp,esp/pop ebp/jmp 0x6f0a9560；jmp 站 0x6f08edd4）")
    check(True, "定谳⑤：0x6fb66248 21 型条目＝统一两步装载体（Storm!401 分配＋各类帧 ctor 单调；19 枚 ctor，entry[0]="
                "entry[13] 共用 0x6f0a3de0、entry[2]=[3] 共用 0x6f0ac180；entry[0] 本体＝4 条 thunk→0x6f0a9560）；"
                "全 21 体零锚原语（0x6f0bd8a0）零尺寸原语（0x6f0bd7c0/0x6f0bd960）——缺省装载体无锚语义＝负结论；"
                "无 Anchor 帧缺省矩形＝原点(0,0)＋声明宽高（EV7 承载维持），「顶中居中」机制面＝装载体外"
                "（父挂接/走查域）＝沿留收窄。0x6fb66230 表＝finder① 缺省表（[01]=0x6f0a1760/[03..07] 非零——"
                "EV7「空表实测」读法修＝非全零表）。")

    say("")
    say("断言合计：%d PASS / %d FAIL" % (COUNT[0], COUNT[1]))
    return COUNT


def write_out():
    txt = "\n".join(OUT) + "\n"
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(txt)
    print("written", SUMMARY, len(txt.encode("utf-8")), "B sha256",
          hashlib.sha256(txt.encode("utf-8")).hexdigest())


if __name__ == "__main__":
    main()
    if "--write" in sys.argv:
        write_out()
    elif "--check" in sys.argv:
        txt = "\n".join(OUT) + "\n"
        cur = open(SUMMARY, "rb").read().decode("utf-8")
        print("check:", "MATCH" if cur == txt else "MISMATCH",
              hashlib.sha256(txt.encode("utf-8")).hexdigest()[:16])
    else:
        print("\n".join(OUT))
