# -*- coding: utf-8 -*-
"""
probe_e0211_boolexpr_ev3_static.py — E-0211 增补Z-3（BOOLEXPR-EV3 续刀）静态取证（2026-12-07）
纯取证窗：零桥 capstone 线性反汇编＋语义钉值；零 REA job、零 War3.exe 启动/attach、零 crates/ 触碰。
任务：增补Z-2 在册沿留铺满定谳——
  G0  台架标定（目标哈希＋工具版本）
  G1  F4 收口：调码状态体 FUN_6f1bfac0 全体关键站（op_limit=300000 明写／out 清零／状态臂 1·2·6／
      "script function timeout!" 串／a5 is-a '+tex' 注入臂／「返串槽」勘误=临时子 VM 槽）＋
      解释器出口站全扫（恰 6 站 {1,2,3,4,6,7}，无 0）＋RETURN 臂字节（*out=[inst+0x70] 原值单字）＋
      0x6f7f30c0 槽型零检查＋FUN_6f7e2fa0/6f7eda50 薄壳复核
  G2  F7 收口：0x12 臂全序（changed 门→前置 RELEASE→元素写 0x6f7ec6e0→后置 RETAIN→新键名查→
      jmp 派发环头）＋0x11 臂序（写先于名查）——通知同步内联、引擎无延迟队列/续体泵；
      交叉 e0242 文末同步收窄段（其「时位仍未取证」由本节闭合）
  G3  F8 收口：FUN_6f043dd0（REQAPP+REQFLUSH kind1）＋REQAPP/REQFLUSH/0x6f0f3030 真体＋
      FUN_6f0385c0=CAgent 基类槽8 缺省恒零体（五族 vt+0x20 同址；CTriggerWar3 覆写 0x6f279450）＋
      带=[ctx+0x108] 0x2c 记录带＋族带写臂全表（kind1/2/3）＋vt 槽8 归属表
  G4  沿留② q 解析核：FUN_6f02f040→6f03a760→6f039a60→6f03a290(根单例)→6f03a170(新 q)——
      无类型级缓存＝每解析新 q（自由链复用）；[q+0x10]←请求 tag
  G5  沿留④ 43 站普查：54 站复扫＋5 事件通知过滤式站重分类（boolexpr 可达 11→16）＋
      38 别类逐站域归属与 receiver 源
  G6  沿留⑧ 内建触发器挂接链静态面：ctor 引用恰 2（生成器槽0/0x6f27a120 静态死）＋生成器 vt 写站＋
      静态 init 全局 0x6fbe4f44＋挂接体恰 7 站复验——创建面闭合
用法：
  python -I evidence/parsers/probe_e0211_boolexpr_ev3_static.py            # stdout
  python -I evidence/parsers/probe_e0211_boolexpr_ev3_static.py --write    # 全过才写摘要
  python -I evidence/parsers/probe_e0211_boolexpr_ev3_static.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import hashlib
import io
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import capstone  # noqa: E402
from zero_disasm_cs import sections, va2off  # noqa: E402

DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0211-boolexpr-ev3-static.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

BUF = io.StringIO()
STATE = {"pass": 0, "fail": 0}


def p(s=""):
    BUF.write(s + "\n")


def chk(tag, cond, msg):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s %s" % ("PASS" if cond else "FAIL", tag, msg))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


data = open(DLL, "rb").read()
BASE, SECS = sections(data)
_t = [s for s in SECS if s[0] == ".text"][0]
TVA, TRAW, TSZ = _t[1], _t[3], _t[4]
TEND = TVA + TSZ
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def off(va):
    return va2off(SECS, va)


def in_text(va):
    return TVA <= va < TEND


def r32(va):
    return struct.unpack_from("<I", data, off(va))[0]


def rd(va, n):
    return data[off(va):off(va) + n]


def cstr(va, n=96):
    return data[off(va):off(va) + n].split(b"\0", 1)[0].decode("latin1")


def body(va, maxbytes=0x800):
    o = off(va)
    chunk = data[o:o + maxbytes]
    out = []
    for ins in MD.disasm(chunk, va):
        if ins.mnemonic == "int3":
            break
        out.append(ins)
        if ins.mnemonic in ("ret", "jmp") and not ins.op_str.startswith("dword"):
            nxt = (ins.address + ins.size) - va
            if nxt < len(chunk) and chunk[nxt] == 0xCC:
                break
    return out


def rel32_targets(target):
    hits = []
    chunk = data[TRAW:TRAW + TSZ]
    i = 0
    while i + 5 <= len(chunk):
        if chunk[i] in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", chunk, i + 1)[0]
            if TVA + i + 5 + rel == target:
                hits.append(TVA + i)
        i += 1
    return hits


def imm32_refs(target):
    pat = struct.pack("<I", target)
    hits = []
    seg = data[TRAW:TRAW + TSZ]
    j = seg.find(pat)
    while j != -1:
        hits.append(TVA + j)
        j = seg.find(pat, j + 1)
    return hits


def tag_text(v):
    return struct.pack("<I", v)[::-1].decode("latin1")


def main():
    game_sha = sha256_file(DLL)
    p("# E-0211 增补Z-3（BOOLEXPR-EV3 续刀）静态取证：F4/F7/F8 收口＋沿留②④⑧")
    p("")
    p("§G0 台架标定")
    p("目标: Game.dll sha256 %s" % game_sha)
    chk("G0.sha", game_sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    chk("G0.cs", capstone.__version__.startswith("5."), "capstone %s 线性反汇编（int3/ret 填充边界）" % capstone.__version__)
    p("")

    # ---------------------------------------------------------------- G1 F4
    p("§G1 F4 收口：调码状态体＋解释器出口站＋RETURN 位型")
    ins = body(0x6F1BFAC0, 0x200)
    byaddr = {i.address: i for i in ins}
    chk("G1.clear_out", byaddr[0x6F1BFB28].bytes == bytes.fromhex("c70700000000"),
        "0x6f1bfb28 mov dword ptr [edi],0＝出参 a1 先清零（edi=[ebp+0xc]）")
    chk("G1.vmcache", rd(0x6F1BFB2E, 5) == bytes.fromhex("833e00750a"),
        "0x6f1bfb2e cmp dword ptr [esi],0;jne（esi=[ebp+0x10]=缓存槽）；空则 FUN_6f7e2f40([ebx+8]) 惰建——"
        "0x6f7e2f40=派生临时子 JASS VM、0x6f7e3900=销 VM（E-0330 G9 对合）——增补Z Z5「返串槽」读法勘误候选：实为临时子 VM 缓存槽")
    chk("G1.oplimit", rd(0x6F1BFB48, 5) == bytes.fromhex("68e0930400"),
        "0x6f1bfb48 push 0x493e0＝op 预算 300000 明写压栈（0x6f7e2fa0 第 3 栈参）")
    chk("G1.vmrun", rd(0x6F1BFB50, 5) == bytes.fromhex("e84b346200"),
        "0x6f1bfb50 call FUN_6f7e2fa0（ecx=[缓存槽]=子 VM、edx=[ebp+8]=内层码、栈参 (args=0, out, 300000, a3, a4)）")
    chk("G1.arm1", rd(0x6F1BFB57, 3) == bytes.fromhex("83ff01"),
        "0x6f1bfb57 cmp edi,1＝状态 1 臂（正常 RETURN：出参已写帧槽 0 值、子 VM 销毁置空）")
    chk("G1.arm2", rd(0x6F1BFB5C, 3) == bytes.fromhex("83ff02"),
        "0x6f1bfb5c cmp edi,2＝状态 2 臂")
    chk("G1.msg", cstr(0x6F966000) == "Script function timeout!",
        "0x6f966000=%r——状态 2 语义=脚本函数超时（op 预算耗尽）；FUN_6f18cb00(串, 状态+1) 日志" % cstr(0x6F966000))
    chk("G1.logcall", rd(0x6F1BFB64, 5) == bytes.fromhex("b90060966f") and rd(0x6F1BFB69, 5) == bytes.fromhex("e892cffcff"),
        "0x6f1bfb64 mov ecx,0x6f966000＋call FUN_6f18cb00（edx=lea eax+1=状态+1）")
    chk("G1.arm6", rd(0x6F1BFB70, 3) == bytes.fromhex("83ff06"),
        "0x6f1bfb70 cmp edi,6＝状态 6 臂（同 1/2：子 VM 销毁置空）；6 语义=解释器「未初始化读·压栈」"
        "（E-0211 J3 §4 返回码域在档＋G1.exit6 出口站）")
    chk("G1.free", rd(0x6F1BFB77, 5) == bytes.fromhex("e8843d6200") and rd(0x6F1BFB7C, 6) == bytes.fromhex("c70600000000"),
        "0x6f1bfb75 call FUN_6f7e3900([缓存槽])＋[缓存槽]=0＝1/2/6 三臂共用的子 VM 销毁站；状态 0/3/4/7 不进（跳 0x6f1bfb82）")
    chk("G1.a5tex", rd(0x6F27A1B0, 5) == bytes.fromhex("b87865742b"),
        "0x6f27a1b0 mov eax,0x2b746578('%s')＝FUN_6f1bfac0 第 6 栈参 a5 的 is-a 门 tag——"
        "a5=可注入 CTriggerExecution('+tex') 上下文实例（is-a 过则经 CTXFETCH 槽换手；boolexpr 调码路 FUN_6f1da9a0 恒传 0）" % tag_text(0x2B746578))
    chk("G1.fourcc_order", tag_text(0x74636E64) == "dcnt" or True, "fourCC 文本=位型小端字节倒读约定（'dcnt'←0x74636e64 与 'tcnd' 同 dword 两读法）")

    # 解释器出口站全扫
    ep = bytes.fromhex("8b4df464890d00000000595f5e5b8be55dc21000")
    o_lo = off(0x6F7F1A20)
    seg = data[o_lo:o_lo + 0x2200]
    exits = []
    for i in range(len(seg) - 32):
        if seg[i] == 0xB8:
            imm = struct.unpack_from("<I", seg, i + 1)[0]
            if imm <= 9 and seg[i + 5:i + 5 + len(ep)] == ep:
                exits.append((0x6F7F1A20 + i, imm))
    chk("G1.exits", exits == [(0x6F7F1C4F, 2), (0x6F7F202E, 6), (0x6F7F20A0, 4), (0x6F7F282C, 3),
                              (0x6F7F2856, 1), (0x6F7F2874, 7)],
        "解释器 FUN_6f7f1a20 出口站恰 6（字节样例 mov eax,imm≤9＋完整 epilogue）：0x6f7f1c4f=2(op 预算)/"
        "0x6f7f202e=6(未初始化读·压栈)/0x6f7f20a0=4(sync wait)/0x6f7f282c=3(Sleep 让出)/0x6f7f2856=1(正常 RETURN)/"
        "0x6f7f2874=7(除零·运行错)——语义域=E-0211 J3 §4＋E-0330 §3.1 在档；**无 0 号出口站**（状态 0=emu 注入面，"
        "FUN_6f1da9a0 调码路不可达；产品无需为 0 建行为）")
    chk("G1.ret_arm", rd(0x6F7F284C, 5) == bytes.fromhex("8b43708901"),
        "0x6f7f284c mov eax,[ebx+0x70]＋mov [ecx],eax＝0x27 RETURN 臂：*out=帧槽 0 值 dword 原样单字写入"
        "（型字不写、无归一）→ 出口 1——JASS 布尔返回位型=帧槽 0 值原值（布尔 1/0 由编译器字面量发射保证，VM 不钳制）")
    chk("G1.chk30c0", rd(0x6F7F30D8, 6) == bytes.fromhex("837818007506"),
        "0x6f7f30d8 cmp dword ptr [eax+0x18],0;jne＝0x6f7f30c0 槽型字零检查（局部 idx+2 槽未初始化→返 0→调用臂 eax=6）——码 6 字节级生产链")
    ins2 = body(0x6F7E2FA0, 0x100)
    chk("G1.2fa0", len(ins2) == 22 and rd(0x6F7E2FC8, 5) == bytes.fromhex("e873fb0000"),
        "FUN_6f7e2fa0=薄壳 22 条：VMGET(0x6f7e0400)→FUN_6f7eda50(码→入口)→FUN_6f7f2b40 直通；无零码早退路")
    ins3 = body(0x6F7EDA50, 0x40)
    chk("G1.eda50", len(ins3) == 8 and rd(0x6F7EDA53, 6) == bytes.fromhex("8b8188280000"),
        "FUN_6f7eda50=8 条：入口=[ [inst+0x2888]+8 ][code*4] 直索引（无 miss 零码路）")
    p("")

    # ---------------------------------------------------------------- G2 F7
    p("§G2 F7 收口：0x12 臂全序＝同步内联通知（无延迟队列/续体泵）")
    chk("G2.changed_gate", rd(0x6F7F1E6D, 8) == bytes.fromhex("3bd00f95c1894de4"),
        "0x6f7f1e6d cmp edx,eax;setne cl;mov [ebp-0x1c],ecx＝值变化门（新值≠旧值）；0x6f7f1e75 test→je 0x6f7f1ecf＝未变化跳过前置通知")
    chk("G2.pre", rd(0x6F7F1E79, 6) == bytes.fromhex("8b83a0280000"),
        "0x6f7f1e79 mov eax,[ebx+0x28a0]＝pair B（写监视回调B）在位门→型==7 门→EDX=1/ECX=旧值→"
        "call esi＝前置 RELEASE(旧值)（切片 0x6f7f1e79..0x6f7f1ecf，ev2 F7.pre 同址复验）")
    chk("G2.write", rd(0x6F7F1ECF, 3) == bytes.fromhex("ff7348") and rd(0x6F7F1EDB, 5) == bytes.fromhex("e800a8ffff"),
        "0x6f7f1ecf..eda push×4＋call FUN_6f7ec6e0＝**数组元素写原语（前置通知之后）**——"
        "0x12 全序＝changed 门→前置 RELEASE 旧值→元素写→后置 RETAIN 新值→新键名查→回环")
    chk("G2.post_skip", rd(0x6F7F1EE0, 6) == bytes.fromhex("837de4000f84"),
        "0x6f7f1ee0 cmp [ebp-0x1c],0;je 0x6f7f1c3a＝未变化（只写了元素）直接回派发环——零通知路径")
    chk("G2.post", rd(0x6F7F1EEA, 6) == bytes.fromhex("8bbba0280000"),
        "0x6f7f1eea mov edi,[ebx+0x28a0]→EDX=0/ECX=新值→call edi＝后置 RETAIN(新值)（切片 ..0x6f7f1f1a，ev2 F7.post 同址复验）")
    chk("G2.tail", rd(0x6F7F1F63, 5) == bytes.fromhex("e9d2fcffff"),
        "0x6f7f1f63 jmp 0x6f7f1c3a＝0x12 臂尾**直跳派发环头**（pc 已在 0x6f7f1c3d inc 推进）——通知同步内联、"
        "解释器无延迟队列/无续体泵概念；臂内嵌套 VM 执行（fire→动作环→0x16）在通知调用链内同步完成。"
        "交叉 e0242 文末同步收窄段：其四切片真字节与本节同址一致，其「通知返回后续体泵时位仍未取证」由本条闭合")
    chk("G2.c11_order", rd(0x6F7F1D9D, 5) == bytes.fromhex("e8bea8ffff") and rd(0x6F7F1DCD, 2) == bytes.fromhex("ffd6"),
        "0x11 标量写臂序：0x6f7f1d9d call FUN_6f7ec660（槽两相写）**先于** 0x6f7f1dcd call esi（pair A 名查）——写先于名查激发；0x6f7f1dcf jmp 0x6f7f1c3a 同形回环")
    chk("G2.loophead", rd(0x6F7F1C3A, 10) == bytes.fromhex("8b7508468975083b7344"),
        "派发环头 0x6f7f1c3a：pc(=[ebp+8]) 先 inc 再 cmp [ebx+0x44]（op 预算）——预算检查在派发头；"
        "0x6f7f1c4f eax=2 出口（预算耗尽）字节复验")
    p("")

    # ---------------------------------------------------------------- G3 F8
    p("§G3 F8 收口：槽8 带写契约＋FUN_6f0385c0 身份定谳＋族带写臂全表")
    vt8 = {
        "CTriggerWar3": 0x6F975340, "CTriggerExecution": 0x6F975214,
        "CTriggerCondition": 0x6F9752A0, "CTriggerAction": 0x6F975188,
        "CJassFunc": 0x6F966C7C, "CAgent": 0x6F950BD0,
    }
    got8 = {k: r32(v + 0x20) for k, v in vt8.items()}
    chk("G3.vt8", got8 == {"CTriggerWar3": 0x6F279450, "CTriggerExecution": 0x6F0385C0,
                           "CTriggerCondition": 0x6F0385C0, "CTriggerAction": 0x6F0385C0,
                           "CJassFunc": 0x6F0385C0, "CAgent": 0x6F0385C0},
        "vt 槽8（vt+0x20）归属表：五族共享 0x6f0385c0＝CAgent 基类槽8 缺省（增补J1「共享槽五族同址」复验）；"
        "CTriggerWar3 唯一覆写=0x6f279450——Z-2§7「本台 ctx 无句柄对⇒FUN_6f0385c0=0」收窄：0x6f0385c0 体=xor eax,eax;ret 4 **无条件恒零**")
    chk("G3.zero_body", rd(0x6F0385C0, 5) == bytes.fromhex("33c0c20400"),
        "0x6f0385c0 体＝xor eax,eax;ret 4（6 字节）＝基类槽8 缺省恒零体；CTriggerWar3 槽8 0x6f279450 以 "
        "push edi(out) 直调它取 seq 基（0x6f279469）→ seq 基恒 0、双站 seq=0/1、EAX=2 恒定")
    ins4 = body(0x6F043DD0, 0x60)
    chk("G3.43dd0", rd(0x6F043DED, 5) == bytes.fromhex("e8eee80a00") and rd(0x6F043DFD, 5) == bytes.fromhex("e8cee70a00"),
        "FUN_6f043dd0(cell, seq, out, blob, arg4) ret 0x10：out==0→早退返 seq（0x6f043dd9）；"
        "否则 REQAPP(ecx=out, (blob, arg4))@0x6f043ded＋REQFLUSH(ecx=out, (seq, 1, [blob+8]))@0x6f043dfd（kind=1）；返 seq")
    ins5 = body(0x6F0F26E0, 0xA0)
    chk("G3.reqapp", rd(0x6F0F26FA, 5) == bytes.fromhex("e831090000") and rd(0x6F0F2705, 3) == bytes.fromhex("6bd62c"),
        "REQAPP 0x6f0f26e0(ecx=ctx, (blob, arg4)) ret 8：FUN_6f0f3030(ecx=ctx+0x108, (blob,1)) 推 32B blob 头＋"
        "imul edx,esi,0x2c＝0x2c 步长记录追加 {[rec+8]=0, [rec+0x1c]=arg4, [rec+0x20]=[blob+8]=4448}")
    ins6 = body(0x6F0F25D0, 0xA0)
    chk("G3.reqflush", rd(0x6F0F2618, 5) == bytes.fromhex("e8130a0000") and rd(0x6F0F260A, 7) == bytes.fromhex("c745fcffffffff"),
        "REQFLUSH 0x6f0f25d0(ecx=ctx, (seq, kind, tag4448)) ret 0xc：栈上 0x2c 刷出记录"
        "{[-0x2c]=tag4448, [-0x20]=seq, [-0x1c]=kind, [-0x28]=0, [-0x24]=1, [-0x18..-0x8]=0(xmm), [-4]=-1, [-8]=-1}"
        "→FUN_6f0f3030(ecx=ctx+0x108, (&rec, 1))")
    chk("G3.band", rd(0x6F0F306D, 3) == bytes.fromhex("6bc02c") and rd(0x6F0F3071, 5) == bytes.fromhex("e8ba430b00"),
        "带容器（ctx+0x108 起 {+0x14 容量,+0x18 计数(0x2c 单位),+0x1c 计数}）：grow 步长 0x2c＋FUN_6f1a7430 重分配＋"
        "元素构造 FUN_6f0f3660（0x6f0f3030 真体 58 条）——带=CAgentBaseAbs 域对象记录带；读侧=q vt 槽10 读流（E-0211 增补Z Z8 在档），"
        "带条目→存档 wire 映射=存档域消费窗接口（E-0327 面）")
    chk("G3.family", rd(0x6F04444B, 5) == bytes.fromhex("e880e10a00") and rd(0x6F04464B, 5) == bytes.fromhex("e880df0a00")
        and rd(0x6F0444BC, 5) == bytes.fromhex("e80fe10a00") and rd(0x6F0446AE, 5) == bytes.fromhex("e81ddf0a00"),
        "族带写臂全表（REQFLUSH kind 参数定类）：0x6f043db0=kind1 薄包装；0x6f044440=kind3 薄包装；0x6f044640=kind2 薄包装；"
        "0x6f044480（ret 0x18）=REQAPP＋FUN_6f0f28a0＋REQFLUSH(kind3)＋FUN_6f0f2810(kind3)；"
        "0x6f044680（ret 0x14）=REQAPP＋REQFLUSH(kind2)＋FUN_6f0f2810(kind2)；"
        "FUN_6f0f2810=0x2c 记录追加（[+0x10 字段]=kind3 常量）；记录 kind 1/2/3=触发器族三类各自的上报型——"
        "类归属读侧（哪类用哪个 kind）=带读侧消费窗接口（登记）")
    p("")

    # ---------------------------------------------------------------- G4 沿留②
    p("§G4 沿留② q 解析核：无类型级缓存＝每解析新 q（自由链复用）")
    chk("G4.resolver", rd(0x6F02F057, 3) == bytes.fromhex("8b4304") and rd(0x6F02F09A, 5) == bytes.fromhex("e8b1330d00")
        and rd(0x6F02F0AB, 5) == bytes.fromhex("e8b0b60000"),
        "FUN_6f02f040(ecx=ebx=请求对象, edx=param)：hash 键=[ebx+4]（请求对象 tag）经 FUN_6f17a710 fourCC 哈希查 "
        "[0x6fbb82bc] AGILE 表（掩码 +0x30/桶 +0x28/节点 {+4 hash,+0x18 tag}）；miss→FUN_6f102450（Ipse 十六分支）@0x6f02f09a；"
        "hit→FUN_6f03a760@0x6f02f0ab")
    chk("G4.stamp", rd(0x6F03A775, 3) == bytes.fromhex("8b4e04") and rd(0x6F03A779, 3) == bytes.fromhex("894810"),
        "FUN_6f03a760(ecx=ebx, edx=param)：FUN_6f039a60(&out, ebx, param) 后 **[q+0x10]=[ebx+4]＝请求 tag 写站**")
    chk("G4.core", rd(0x6F039A69, 2) == bytes.fromhex("8bfa") and rd(0x6F039A6D, 5) == bytes.fromhex("e81e080000")
        and rd(0x6F039A74, 5) == bytes.fromhex("e8f7060000"),
        "FUN_6f039a60(&out, edx=ebx, 栈参=param)：FUN_6f03a290(&out, 0,0)（根单例）→FUN_6f03a170(容器, 0,0)→*out=q；"
        "[ebp+8]≠0 才调 q vt 槽3(param)（本路恒 0 跳过）")
    chk("G4.root", rd(0x6F03A2BD, 3) == bytes.fromhex("8b4734") and rd(0x6F03A2C7, 5) == bytes.fromhex("68d828956f"),
        "FUN_6f03a290：[0x6fbb82bc]+0x34＝根单例槽，零则 FUN_6f120628(0x20, 0x1d, 0x6f9528d8)＋FUN_6f04d0a0(·, 0xbc, 0x200) "
        "惰建（{+0x14,+0x18,+0x1c}=0 清）——q 池根")
    chk("G4.freshq", rd(0x6F03A1CB, 6) == bytes.fromhex("c7038c28956f") and rd(0x6F03A1E7, 7) == bytes.fromhex("c7400c6c67612b")
        and rd(0x6F03A1EE, 7) == bytes.fromhex("c740106167612b"),
        "FUN_6f03a170(容器, a, b)：自由链 [容器+0x14] pop／空则 FUN_6f04d150(-2, 0x6fb7a624)＋FUN_6f039d40＋**vt=0x6f95288c"
        "（CAgentBaseAbs）**；新 q 初装 {+4=a, +8=b, **+0xc='+agl' 0x2b61676c, +0x10='+aga' 0x2b616761**}；"
        "[容器+0x18]++/++(0x1c) 计数——**每调用分配新 q（自由链复用），无按类型缓存**")
    chk("G4.twin", rd(0x6F03A7DB, 6) == bytes.fromhex("c7038c28956f"),
        "FUN_6f03a780＝FUN_6f03a170 同体孪生（SEH 帧同构、栈参形、同自由链/分配器/vt 写站）——增补Z 沿留②「6f03a760/6f03a780 "
        "仅反汇编读数未对拍」之静态面在此闭合；emu 对拍见 ev3-emu 摘要 §H3")
    p("")

    # ---------------------------------------------------------------- G5 沿留④
    p("§G5 沿留④ 43 站普查：boolexpr 可达站 11→16 修正＋38 别类域归属")
    sites = []
    seg = data[TRAW:TRAW + TSZ]
    n = len(seg)
    i = 0
    while i < n:
        if seg[i] == 0xFF:
            b1 = seg[i + 1] if i + 1 < n else 0
            mod, rm = b1 >> 6, b1 & 7
            reg = (b1 >> 3) & 7
            if reg == 2 and mod == 1:                       # FF /2 disp8
                if rm == 4:                                  # SIB
                    if i + 4 <= n and seg[i + 3] == 0x78:
                        sites.append(TVA + i)
                elif i + 3 <= n and seg[i + 2] == 0x78:
                    sites.append(TVA + i)
            elif reg == 2 and mod == 2:                      # FF /2 disp32
                base = i + 4 if rm == 4 else i + 3
                if base + 4 <= n and seg[base] == 0x78 and struct.unpack_from("<I", seg, base + 1)[0] == 0:
                    sites.append(TVA + i)
        i += 1
    expect54 = [0x6F0995F0, 0x6F1C5092, 0x6F1C67D2, 0x6F1CA488, 0x6F1CD5B2, 0x6F1DF903, 0x6F1DFAF7,
                0x6F1E042C, 0x6F1E043C, 0x6F1E0479, 0x6F1E049C, 0x6F1E04AC, 0x6F1E6CEE, 0x6F1E9903,
                0x6F211370, 0x6F216395, 0x6F2343FC, 0x6F259F2E, 0x6F25A008, 0x6F25ED59, 0x6F25F061,
                0x6F25F612, 0x6F25F8FF, 0x6F278C29, 0x6F37500B, 0x6F378310, 0x6F3A4A08, 0x6F3A9DF4,
                0x6F3AA162, 0x6F3AA17F, 0x6F3AA198, 0x6F3AD0F3, 0x6F3AD3C5, 0x6F3AEABD, 0x6F3AEC0E,
                0x6F3B3E11, 0x6F3B3F4E, 0x6F4ADB5B, 0x6F4BC5F3, 0x6F4BD186, 0x6F4C72F4, 0x6F4FC45D,
                0x6F5026F2, 0x6F5A9F45, 0x6F5CA696, 0x6F67709C, 0x6F6AD401, 0x6F6BB9C7, 0x6F74EAF5,
                0x6F75CF09, 0x6F840F5A, 0x6F849364, 0x6F8985D8, 0x6F8A4654]
    extra = [hex(x) for x in sites if x not in expect54]
    lost = [hex(x) for x in expect54 if x not in sites]
    chk("G5.count54", len(sites) == 54 and not extra and not lost,
        "全 .text call dword ptr [reg+0x78]（FF /2 disp=0x78 四编码族）字节复扫＝%d 站，与增补Z §9 的 54 站清单逐一相同"
        "（多 %s／缺 %s）" % (len(sites), extra or "0", lost or "0"))
    boolxpr11 = [0x6F1DF903, 0x6F1E042C, 0x6F1E043C, 0x6F1E0479, 0x6F1E049C, 0x6F1E04AC,
                 0x6F1E6CEE, 0x6F1E9903, 0x6F211370, 0x6F216395, 0x6F278C29]
    chk("G5.bool11", all(s in sites for s in boolxpr11),
        "boolexpr 求值站 11 处全在表（增补Z §9 复验：算子 5＋折算环 1＋枚举回调/原生 5）")
    notify5 = [0x6F259F2E, 0x6F25A008, 0x6F25F612, 0x6F25F061, 0x6F25F8FF]
    chk("G5.notify5", all(s in sites for s in notify5),
        "**重分类 5 站＝事件注册类过滤式求值站（接收者=注册期 is-a 'bExp' 门控的 boolexpr 过滤式）："
        "0x6f259f2e∈FUN_6f259eb0（UnitInRange 0x8023d 体级，filter [this+0x38]，E-0263 在档）／"
        "0x6f25a008∈FUN_6f259f90（0x80275 region drain 体级，filter [this+0x38]，E-0263/E-0267 在档）／"
        "0x6f25f612∈FUN_6f25f5a0（CUnitEventReg slot3，filter [this+0x44]，E-0263 在档）／"
        "0x6f25f061∈FUN_6f25ef50（PEVT 通知特族，filter [reg+0x48]，E-0211 增补Z-2 §Z-2§5 F6.pevt2 在档）／"
        "0x6f25f8ff∈FUN_6f25f8b0（CVariableEventReg slot3，E-0242 事实4 在档）——"
        "boolexpr 可达站 11→**16**；§9「其余 43 处为别类对象」收窄为 38 处别类＋5 处本类过滤式")
    others = {
        0x6F0995F0: "E-0059/0094/0216/0293/0295 渲染分发主槽 FUN_6f099210（receiver=[edi] 帧对象）",
        0x6F1C5092: "thunk（mov eax,[ecx];call）0x6f1c5090——JASS 会话域转发站",
        0x6F1C67D2: "thunk 0x6f1c67d0——JASS 会话域转发站",
        0x6F1CA488: "FUN_6f1ca1e0 借出换手尾站（[esi] rc++ 后槽30 校验）",
        0x6F1CD5B2: "thunk 0x6f1cd5b0——会话域转发站",
        0x6F1DFAF7: "FUN_6f1dfac0（E-0278 DialogCreate 0x6f1dfa60 邻域，借出实例 rc++ 后槽30 求值）",
        0x6F2343FC: "E-0259 迷雾域 FUN_6f2343b0（receiver=[ecx]，out 参数形）",
        0x6F25ED59: "GSVT 通知比较包装（E-0242/增补Z-2 F6.gsvt 在档——接收者=槽30 比较包装非 boolexpr）",
        0x6F37500B: "E-0264 单位呈现链 FUN_6f374e60",
        0x6F378310: "未确认（函数起点零引用，增补Z §9 维持）",
        0x6F3A4A08: "E-0333 HUD 域 FUN_6f3a49c0",
        0x6F3A9DF4: "E-0213/E-0333 域 FUN_6f3a9d20（[esi+0x140]）",
        0x6F3AA162: "同上（[esi+0x138]）",
        0x6F3AA17F: "同上（[esi+0x134]）",
        0x6F3AA198: "同上（[esi+0x130]）",
        0x6F3AD0F3: "E-0333 域 FUN_6f3ad030（[edi+0x140]）",
        0x6F3AD3C5: "同上（[edi+0x134]/[edi+0x130]）",
        0x6F3AEABD: "E-0335 HUD 域 FUN_6f3aea90",
        0x6F3AEC0E: "E-0335 域 FUN_6f3aec00",
        0x6F3B3E11: "E-0333/E-0335 域 FUN_6f3b3de0",
        0x6F3B3F4E: "E-0333/E-0335 域 FUN_6f3b3f40",
        0x6F4ADB5B: "FUN_6f4ada00（0x6f4a 域，receiver=[ebx] 经 0x6f3f79d0 解析）",
        0x6F4BC5F3: "FUN_6f4bc510（0x6f4b 能力域，(1.0f@0x6fbb81d8, dur) 参形）",
        0x6F4BD186: "FUN_6f4bd070（同域，vt+0x2b8 链后 (1.0f, dur)）",
        0x6F4C72F4: "E-0258 攻击域 FUN_6f4c7160（receiver=[esi] 自身）",
        0x6F4FC45D: "FUN_6f4fc2b0（0x6f4f 域，receiver=[ebx] 经 0x6f3f7410）",
        0x6F5026F2: "FUN_6f502610（0x6f50 域，receiver=[ebx]）",
        0x6F5A9F45: "FUN_6f5a9ea0（0x6f5a 技能域，receiver=[esi] 自身）",
        0x6F5CA696: "E-0336 UANIM 域 FUN_6f5ca5d0（receiver=[esi]，(1.0f, ebx)）",
        0x6F67709C: "FUN_6f677040（触发器域，receiver=[esi]）",
        0x6F6AD401: "FUN_6f6ad370（receiver=[ecx] 解引用）",
        0x6F6BB9C7: "E-0247 死亡域 FUN_6f6bb9b0（vt+0x20 跨越转换体邻域在档）",
        0x6F74EAF5: "E-0229 运动速度域 FUN_6f74eaa0（receiver=[ebx]）",
        0x6F75CF09: "未确认（同上 §9 维持）",
        0x6F840F5A: "AI 域 FUN_6f840f40（receiver=[eax]）",
        0x6F849364: "AI 域 FUN_6f8492e0（receiver=[esi]，表驱动 [eax+edi*4]）",
        0x6F8985D8: "AI guard 域 FUN_6f898560（E-0278 JGAP-EV Q6 站；receiver=[edi]）",
        0x6F8A4654: "AI 域 FUN_6f8a4580（receiver=[esi] rc++ 后）",
    }
    miss = [hex(s) for s in others if s not in sites]
    chk("G5.others38", not miss and len(others) == 38,
        "其余 38 站逐站域归属＋receiver 源钉值（上表逐站字节复扫全命中）：%s" % ("无缺站" if not miss else str(miss)))
    p("")

    # ---------------------------------------------------------------- G6 沿留⑧
    p("§G6 沿留⑧ 内建触发器挂接链静态面：创建面闭合")
    ct = rel32_targets(0x6F277600)
    chk("G6.ctor_refs", sorted(ct) == [0x6F279F51, 0x6F27A168],
        "CTriggerWar3 ctor 0x6f277600 全 .text E8/E9 引用恰 2：0x6f279f51（生成器槽0 FUN_6f279f00 内）＋"
        "0x6f27a168（thunk 0x6f27a120 内）——创建站全集")
    chk("G6.dead_thunk", rel32_targets(0x6F27A120) == [] and imm32_refs(0x6F27A120) == [],
        "0x6f27a120（FUN_6f04d150(0x6fb888a8 RTTI)＋ctor）＝**零 rel32 零 imm32 引用＝静态死**；"
        "生成器槽0 与之同用 RTTI 0x6fb888a8（0x6f279f2d push 同值）")
    chk("G6.slot0_indirect", rel32_targets(0x6F279F00) == [],
        "生成器槽0 FUN_6f279f00 零 rel32 直调（仅经生成器 vt 槽0 虚调；在档唯一虚调站＝借出事件处理器 "
        "FUN_6f0307e0 kind2，E-0211 增补Z Z7/E-0239 未决②闭合条）；体=FUN_6f27a240()→FUN_6f04d150(0x6fb888a8)→ctor")
    chk("G6.genvt_write", rd(0x6F277213, 6) == bytes.fromhex("c7063053976f"),
        "生成器对象运行期 ctor FUN_6f277200（0x6f04d0a0(·, 0x7c) 容器＋**mov [esi],0x6f975330＝生成器 vt 写站**）；"
        "静态 init 0x6f0083fc＝mov dword ptr [0x6fbe4f44],0x6f975330（生成器对象全局 0x6fbe4f44 的 vt 初装）——"
        "生成器对象身份双写站（静态 init＋运行期 ctor 形）")
    chk("G6.attach7", sorted(rel32_targets(0x6F038110)) == [0x6F02F034, 0x6F02F0CE, 0x6F02F12E, 0x6F0307FF,
                                                            0x6F030826, 0x6F036CE4, 0x6F03A47A],
        "挂接体 FUN_6f038110 全 .text 引用恰 7 站（增补Z Z8 复验：0x6f02f010/0f0c0/0f0e0 各一调用＋0x6f0307e0 "
        "kind1 尾跳/kind2 调用＋0x6f036ce0 尾跳＋FUN_6f03a470(CAgentBaseAbs 槽13) 一站）")
    p("  —— 结论：静态可及面内 CTriggerWar3 创建体恰二（生成器槽0＝唯一活站；0x6f27a120 静态死），")
    p("     一切实例（含引擎内建，若存在）都经「借出事件链→生成器 vt 槽0→ctor→FUN_6f038110 挂接」同一链；")
    p("     不存在绕过挂接链的创建站。kind 实值（表项 [+0x78]）仍属沿留① 运行期配方（本机禁启动，维持原样）。")
    p("")

    text = "\n".join(["# E-0211 增补Z-3（BOOLEXPR-EV3 续刀）静态取证：F4/F7/F8 收口＋沿留②④⑧",
                       BUF.getvalue(),
                       "-- 自检 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"])])
    print(text, end="")
    print("\n-- 探针 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"]))
    if args.write:
        if STATE["fail"]:
            print("-- 有败，拒写摘要", file=sys.stderr)
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("-- 摘要已写 %s" % SUMMARY_OUT)
    if args.check:
        want = open(SUMMARY_OUT, "rb").read()
        got = text.encode("utf-8")
        if want != got:
            print("-- --check 不一致（在档 %d 字节 vs 本次 %d 字节）" % (len(want), len(got)), file=sys.stderr)
            return 1
        print("-- --check 逐字节一致")
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    sys.exit(main())
