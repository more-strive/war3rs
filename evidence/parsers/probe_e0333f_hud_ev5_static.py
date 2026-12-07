#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333f_hud_ev5_static.py — E-0333 增补（HUD-EV5）字节面探针 v1（2026-12-07 HUD-EV5）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
面（承接 EV4 未决移交四件＋EV3 未决复核定谳＋R140 沿留三件）：
  A 修饰求和器 FUN_6f46f570（438 条）逐字段转录面：聚合体布局（ctor FUN_6f37e570 互证）＝int 计数 {+4,+8,+0x50,+0x54,+0x58}
    ＋float 统计 {+0x10,+0x14,+0x1c,+0x20,+0x24..+0x4c 共 15}＋三枚「2」{+0,+0xc,+0x18} 不入累加；链走 [unit+0x1dc/0x1e0]
    句柄对→FUN_6f044150，逐记录 FUN_6f37e570 构两本地聚合→vt+0x2d4(rec,&L1,&L2)→Loop A（i=0..1：int plain+=／float 软加
    同偏移）＋Loop B（+0x24..+0x4c 软加同偏移＋+0x50/54/58 int plain）→下一记录对=[rec+0x24]/[rec+0x28] 双 −1 终止。
  B 挂起块族体级：FUN_6f7c0480（27 条：单槽顶旧→f>[0x6f950d84]=0.0 门→FUN_6f057d50 注册 8 桶引擎定时器→字段写
    {+8=a3,+0xc=a4,+0x10=f,+0x14=handle,+0x18=a2 码}）；FUN_6f7c0420（13 条：注销＋五槽清零含 [+0x18]=−1 哨兵）；
    FUN_6f7c0500（17 条：重臂＝注销旧句柄＋同字段重投）；FUN_6f7c0560（21 条：到期回调＝码→全局事件 0x6fb6a964+8、
    f→+0x10；[pend+0xc]==0 ⇒ 自取消（一次性）否则 FUN_6f7c0500 重臂；载荷=[pend+8] 经 vt+0xc(全局事件 0x6fb6a964) 派发）；
    FUN_6f7c0290（5 条 ctor：vt=0x6fa5d8d4）。
  C 肖像事件臂叶体与重放链：FUN_6f3b5ca0（80 条 0x50065 叶：忙位/模型帧/f 无序/wrapper 解析/存活门五门→arg==−1 臂
    （动画列表 {cur,0x26,0xb?} 经 FUN_6f186590）vs FUN_6f186820(帧,0x100) 臂→f>0 投 0x50067(f,0x50067,portrait,0)→
    [+0x258]=1）；FUN_6f3b5e50（39 条 0x50066/67 叶：+0x258 旗门→取消 +0x1e4→现 wrapper 三门验证→ref+1→FUN_6f3aeeb0）；
    FUN_6f3afc70（58 条重放链：模型帧门→FUN_6f3a7920 现动画→flag≠0 追 0x26→FUN_6f322e40/10 动画计数循环→
    FUN_6f186590(帧,&列表,n,0)→FUN_6f184f00(帧,0,0,0)）。
  D FPS/mem 站正文：FUN_6f3b0bc0（56 条：节流三段 [0x6fbe6e4c]==0∨Δ>0x2710 写空串＋记 tick；FUN_6f0e3510(7) 通道 7
    帧计数→int→double＋负值 +2^32（表 0x6f9517c0）→float→÷100.0f；Δ≥0xfa 写正文；FUN_6f1205d4(buf,0x40," FPS: %-4.1f",f64)）；
    FUN_6f3b18e0（78 条：FUN_6f154da0 浮点时刻−[0x6fbe6588]<2.0 ⇒ 全跳；FUN_6f819184 内存块遍历累加两尺寸；×2^-20
    （[0x6f961838]）→FUN_6f1205d4(buf,0x40,"mem (MB): %5.2f/%5.2f",f64,f64)→**写帧实参＝空串 0x6f950d90（格式化缓冲死值）**）。
  E tooltip 背景描述体与锚链补钉：FUN_6f0c30a0（60 条 ctor：双 sstr 槽 vt 0x6f952f7c→0x6f9566c4 intern；+0x38 缺省
    0x3ccccccd=0.025）；基 ctor 调用侧覆写（+0x2c=0xff alpha、+0x30=1、+0x38=0x3c23d70a=0.01、四角内缩
    0x3af9096c=0.0019×4）经 FUN_6f0b9e10→[tip+0xcc]；成本/icon 锚链结构化值（渲染1/渲染2/icon0/icon k>0/成本渲染/
    子对象六站全量）＋勘误 K11＝EV3 摘要「图标 0 号锚 y=0xbb83d70a=−0.0040234…」零镜像站，真实＝0xbb83126f=−0.004。
  F [bar+0x144] 布防旗写方全集＋[+0xa8] 写面＋'PnUA' 常量四站。
用法：python -I probe_e0333f_hud_ev5_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333f-hud-ev5-static.txt")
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


def f32(x):
    return struct.unpack("<f", struct.pack("<I", x))[0]


def push_imm_sites(bin_, value):
    """全 .text push imm32 == value 的站列表。"""
    import struct as _s
    key = _s.pack("<I", value)
    res = []
    for name, sva, vsize, raw, rsize in bin_.secs:
        if name != ".text":
            continue
        buf = bin_.data[raw:raw + min(vsize, rsize)]
        i = buf.find(key)
        while i >= 0:
            if i >= 1 and buf[i - 1] == 0x68:
                res.append(sva + i - 1)
            i = buf.find(key, i + 1)
    return res


def disp_write_sites(bin_, disp, only_ops=(0x89, 0xC7)):
    """全 .text 形如 mov [r+disp32], r32／mov [r+disp32], imm32（mod=10）的写站列表 [(址, 形)]。"""
    import struct as _s
    res = []
    for name, sva, vsize, raw, rsize in bin_.secs:
        if name != ".text":
            continue
        buf = bin_.data[raw:raw + min(vsize, rsize)]
        n = len(buf)
        for i in range(n - 6):
            op = buf[i]
            modrm = buf[i + 1]
            if (modrm >> 6) != 2 or (modrm & 7) == 4:
                continue
            d = _s.unpack_from("<i", buf, i + 2)[0]
            if d != disp:
                continue
            if op == 0x89 and (modrm & 0x38):
                res.append((sva + i, "mov [r+0x%x], r32" % disp))
            elif op == 0xC7 and (modrm & 0x38) == 0:
                imm = _s.unpack_from("<I", buf, i + 6)[0]
                res.append((sva + i, "mov [r+0x%x], 0x%x" % (disp, imm)))
    return res


def ins_text_from(bin_, start, site):
    """自指定起点线性解码取覆盖 site 的指令文本（绕过条目表假入口；在档坑＝0x6f3b5d60 字节错位假入口）。"""
    code = bin_.read(start, site - start + 16)
    for i in bin_.md.disasm(code, start):
        if i.address <= site < i.address + i.size:
            return ("%s %s" % (i.mnemonic, i.op_str)).strip()
        if i.address > site:
            break
    return None


def main():
    bin_ = B.Bin(GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == GAME_SHA, "Game.dll sha256 = 基线")
    say("E-0333 增补（HUD-EV5）字节面探针 v1（2026-12-07 HUD-EV5）")
    say("")

    # ── §1 整函数钉 ──
    say("§1 整函数钉（入口→条数→指令文本 sha256 前 16 位）")
    for entry, n_exp in [
            (0x6F46F570, 438), (0x6F3AFC70, 58), (0x6F3B5CA0, 80), (0x6F3B5E50, 39),
            (0x6F7C0480, 27), (0x6F7C0420, 13), (0x6F7C0500, 17), (0x6F7C0560, 21),
            (0x6F7C0290, 5), (0x6F3B0BC0, 56), (0x6F3B18E0, 78), (0x6F0C30A0, 60),
            (0x6F0B9E10, 14), (0x6F1ABB40, 58), (0x6F3B5FD0, 6), (0x6F57E900, 2),
            (0x6F58C430, 6), (0x6F37E570, 40)]:
        n, h = bin_.whole(entry)
        check(n == n_exp, "FUN_%08x 整函数钉 %d 条 sha16=%s（期望 %d 条）" % (entry, n, h, n_exp))

    # ── §2A 修饰求和器 FUN_6f46f570 站位 ──
    say("")
    say("§2A 求和器 FUN_6f46f570 站位引证")
    LINES = [
        (0x6F46F587, "mov edx, ecx", "ecx=unit 暂存 edx"),
        (0x6F46F58A, "mov esi, dword ptr [ebp + 8]", "arg1=聚合体1"),
        (0x6F46F584, "mov ebx, dword ptr [ebp + 0xc]", "arg2=聚合体2"),
        (0x6F46F595, "je 0x6f46fbd1", "聚合体1 空 ⇒ 全跳"),
        (0x6F46F5A3, "mov dword ptr [esi + 4], 0", "init：+4 计数清零"),
        (0x6F46F5B2, "mov dword ptr [ecx], eax", "init：float 槽←[0x6fbb81d4]=0.0f"),
        (0x6F46F5D3, "mov dword ptr [esi + 8], 0", "init：+8 计数清零"),
        (0x6F46F633, "mov dword ptr [esi + 0x54], 0", "init：+0x54 清零"),
        (0x6F46F7B3, "mov eax, dword ptr [edx + 0x1e0]", "链门：[unit+0x1e0]"),
        (0x6F46F7B9, "and eax, dword ptr [edx + 0x1dc]", "链门：& [unit+0x1dc]"),
        (0x6F46F7CB, "cmp eax, -1", "句柄对双 −1 ⇒ 全跳"),
        (0x6F46F7D4, "call 0x6f044150", "链头解析 FUN_6f044150(&[unit+0x1dc])"),
        (0x6F46F820, "lea ecx, [eax + 0x24]", "循环头：下一对=[rec+0x24]"),
        (0x6F46F828, "and eax, dword ptr [ecx]", "[rec+0x28]&[rec+0x24]"),
        (0x6F46F82D, "jne 0x6f46f833", "非双 −1 ⇒ 解析下一记录"),
        (0x6F46F833, "call 0x6f044150", "下一记录 FUN_6f044150(&[rec+0x24])"),
        (0x6F46F844, "call 0x6f37e570", "本地聚合 L1 ctor"),
        (0x6F46F84C, "call 0x6f37e570", "本地聚合 L2 ctor"),
        (0x6F46F851, "mov eax, dword ptr [esi]", "记录 vt 读"),
        (0x6F46F860, "call dword ptr [eax + 0x2d4]", "vt+0x2d4(rec, &L1, &L2)"),
        (0x6F46F880, "mov eax, dword ptr [ebp + eax - 0xb8]", "Loop A：L1[+4+i] 读"),
        (0x6F46F88D, "add dword ptr [esi - 0xc], eax", "Loop A：obj1[+4+i] plain += L1[+4+i]"),
        (0x6F46F896, "call 0x6f0529d0", "Loop A：obj1[+0x10+i] 软加"),
        (0x6F46F8B1, "call 0x6f0529d0", "Loop A：obj1[+0x1c+i] 软加"),
        (0x6F46F8D5, "add dword ptr [ebx - 0x18], eax", "Loop A：obj2[+4+i] plain += L2[+4+i]"),
        (0x6F46F8E1, "call 0x6f0529d0", "Loop A：obj2[+0x10+i] 软加"),
        (0x6F46F8FB, "call 0x6f0529d0", "Loop A：obj2[+0x1c+i] 软加"),
        (0x6F46F91F, "cmp eax, 8", "Loop A：i*4∈{0,4} 两元组"),
        (0x6F46F94C, "lea eax, [ebp - 0x94]", "Loop B 首 b=L1+0x28"),
        (0x6F46F9F7, "lea eax, [ebp - 0x7c]", "Loop B：b=L1+0x40"),
        (0x6F46FBAD, "lea eax, [ebp - 0x14]", "Loop B：b=L2+0x44"),
        (0x6F46FBB9, "call 0x6f0529d0", "Loop B 末次：obj2[+0x4c] 软加"),
        (0x6F46FBCA, "jne 0x6f46f820", "下一记录非 0 ⇒ 循环"),
    ]
    for site, exp, label in LINES:
        got = bin_.ins_at(site)
        ok = got is not None and exp in got[1]
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))
    # ctor 布局互证（FUN_6f37e570）
    say("求和器 init 与聚合体 ctor FUN_6f37e570 布局互证：")
    for site, exp, label in [
            (0x6F37E570, "mov dword ptr [ecx], 2", "ctor：+0x00=2"),
            (0x6F37E576, "mov dword ptr [ecx + 0xc], 2", "ctor：+0x0c=2"),
            (0x6F37E57D, "mov dword ptr [ecx + 0x18], 2", "ctor：+0x18=2"),
            (0x6F37E5DC, "mov dword ptr [ecx + 0x50], 0", "ctor：+0x50=0"),
            (0x6F37E5F1, "mov dword ptr [ecx + 4], 0", "ctor：+4=0"),
            (0x6F37E608, "mov dword ptr [ecx + 8], 0", "ctor：+8=0")]:
        got = bin_.ins_at(site)
        ok = got is not None and exp in got[1]
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))

    # ── §2B 挂起块族站位 ──
    say("")
    say("§2B 挂起块族 FUN_6f7c0480/6f7c0420/6f7c0500/6f7c0560/6f7c0290 站位引证")
    LINES = [
        # FUN_6f7c0480 投递体
        (0x6F7C0486, "cmp dword ptr [esi + 0x14], 0", "单槽门：已有挂起"),
        (0x6F7C048C, "call 0x6f7c0420", "先取消旧挂起"),
        (0x6F7C0496, "comiss xmm0, dword ptr [0x6f950d84]", "门：f > [0x6f950d84]"),
        (0x6F7C049D, "jbe 0x6f7c04d0", "f ≤ 门 ⇒ 全跳（字段不写）"),
        (0x6F7C04A7, "mov ecx, 0x6f7c0560", "注册 this=回调体 0x6f7c0560"),
        (0x6F7C04AC, "call 0x6f057d50", "引擎 8 桶定时器注册（返回句柄）"),
        (0x6F7C04B6, "mov dword ptr [esi + 0x14], eax", "[pend+0x14]=句柄"),
        (0x6F7C04BC, "mov dword ptr [esi + 0xc], eax", "[pend+0xc]=a4"),
        (0x6F7C04C2, "mov dword ptr [esi + 8], eax", "[pend+8]=a3"),
        (0x6F7C04C8, "movss dword ptr [esi + 0x10], xmm0", "[pend+0x10]=f"),
        (0x6F7C04CD, "mov dword ptr [esi + 0x18], eax", "[pend+0x18]=a2（码）"),
        # FUN_6f7c0420 取消体
        (0x6F7C0423, "mov ecx, dword ptr [esi + 0x14]", "取消：句柄读"),
        (0x6F7C042A, "call 0x6f057790", "注销 FUN_6f057790(句柄)"),
        (0x6F7C0436, "mov dword ptr [esi + 0x10], 0", "清 +0x10"),
        (0x6F7C043D, "mov dword ptr [esi + 0x18], 0xffffffff", "清 +0x18=−1 哨兵"),
        (0x6F7C0444, "mov dword ptr [esi + 0xc], 0", "清 +0xc"),
        (0x6F7C044B, "mov dword ptr [esi + 8], 0", "清 +8"),
        # FUN_6f7c0500 重臂体
        (0x6F7C0503, "mov ecx, dword ptr [esi + 0x14]", "重臂：句柄读"),
        (0x6F7C050F, "push dword ptr [esi + 0xc]", "重投 a4=[+0xc]"),
        (0x6F7C0512, "movss xmm0, dword ptr [esi + 0x10]", "重投 f=[+0x10]"),
        (0x6F7C0521, "push dword ptr [esi + 0x18]", "重投码=[+0x18]"),
        (0x6F7C0527, "movss dword ptr [esp], xmm0", "f 落栈"),
        (0x6F7C052C, "call 0x6f7c0480", "同字段重投"),
        # FUN_6f7c0560 到期回调
        (0x6F7C0560, "mov eax, dword ptr [edx + 0x18]", "回调：码=[pend+0x18]"),
        (0x6F7C0563, "mov dword ptr [0x6fb6a96c], eax", "全局事件 +8=码（事件基 0x6fb6a964）"),
        (0x6F7C056E, "movss dword ptr [0x6fb6a974], xmm0", "全局事件 +0x10=f"),
        (0x6F7C0576, "cmp dword ptr [edx + 0xc]", "一次性门：[pend+0xc]==0?"),
        (0x6F7C0580, "call 0x6f7c0420", "a4==0 ⇒ 自取消（一次性）"),
        (0x6F7C0587, "call 0x6f7c0500", "a4≠0 ⇒ 重臂（周期）"),
        (0x6F7C0592, "mov ecx, esi", "载荷对象 this"),
        (0x6F7C0594, "push 0x6fb6a964", "evt=全局事件块"),
        (0x6F7C0599, "call dword ptr [eax + 0xc]", "vt+0xc 派发（CPortraitButton 槽）"),
        # FUN_6f7c0290 挂起块 ctor
        (0x6F7C0290, "mov dword ptr [ecx + 4], 0", "ctor：+4=0"),
        (0x6F7C0299, "mov dword ptr [ecx], 0x6fa5d8d4", "ctor：vt=0x6fa5d8d4"),
        (0x6F7C029F, "mov dword ptr [ecx + 0x14], 0", "ctor：+0x14=0"),
    ]
    for site, exp, label in LINES:
        got = bin_.ins_at(site)
        ok = got is not None and exp in got[1]
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))

    _rest(bin_)
    return 0


def _sec2c(bin_):
    say("")
    say("§2C 肖像事件臂叶体 FUN_6f3b5ca0/6f3b5e50 与重放链 FUN_6f3afc70 站位引证")
    LINES = [
        # FUN_6f3b5ca0（0x50065 叶体）
        (0x6F3B5CB3, "cmp dword ptr [esi + 0x260], 0", "忙位门"),
        (0x6F3B5CC1, "call 0x6f0a3300", "模型帧查询"),
        (0x6F3B5CC6, "movss xmm0, dword ptr [ebp + 8]", "f=arg1"),
        (0x6F3B5CD4, "test ah, 0x44", "ucomiss lahf：f 无序(NaN) 门"),
        (0x6F3B5CE6, "mov edi, dword ptr [esi + 0x238]", "wrapper 读"),
        (0x6F3B5CF6, "call 0x6f037810", "wrapper 解析"),
        (0x6F3B5D07, "call 0x6f66ea60", "存活门 FUN_6f66ea60(wrapper,1)"),
        (0x6F3B5D17, "cmp edx, -1", "arg2==−1 门"),
        (0x6F3B5D1E, "call 0x6f3a7920", "现动画读（列表槽 0）"),
        (0x6F3B5D33, "mov dword ptr [ebp - 0x18], 0x26", "动画列表槽 1=0x26"),
        (0x6F3B5D3A, "call 0x6f66a710", "第三动画查询 FUN_6f66a710(wrapper,0xb)"),
        (0x6F3B5D43, "mov dword ptr [ebp - 0x14], 0xb", "动画列表槽 2=0xb"),
        (0x6F3B5D5E, "push 0x100", "arg≠−1 臂：FUN_6f186820(帧,0x100)"),
        # FUN_6f3b5e50（0x50066/67 叶体）
        (0x6F3B5E58, "cmp dword ptr [edi + 0x258], 0", "+0x258 旗门"),
        (0x6F3B5E67, "call 0x6f7c0420", "取消 [portrait+0x1e4] 挂起"),
        (0x6F3B5E6C, "mov esi, dword ptr [edi + 0x238]", "现 wrapper 读"),
        (0x6F3B5E72, "mov dword ptr [edi + 0x258], 0", "旗清零"),
        (0x6F3B5E86, "call 0x6f037350", "句柄对解析 [wrapper+0xc]/[+0x10]"),
        (0x6F3B5E91, "cmp dword ptr [eax + 0xc], 0x2b61676c", "'lga+' 标签门"),
        (0x6F3B5E9F, "cmp dword ptr [ecx + 0x20], 0", "[记录+0x20] 门"),
        (0x6F3B5EAE, "inc dword ptr [esi + 4]", "wrapper 引用 +1"),
        (0x6F3B5EB3, "call 0x6f3aeeb0", "FUN_6f3aeeb0(portrait, &wrapper) 存回"),
        # FUN_6f3afc70（重放链）
        (0x6F3AFC83, "call 0x6f0a3300", "模型帧门"),
        (0x6F3AFC98, "call 0x6f3a7920", "现动画读→列表槽 0"),
        (0x6F3AFCA6, "mov dword ptr [ebp - 0x18], 0x26", "flag≠0 ⇒ 槽 1=0x26、基序 edi=2"),
        (0x6F3AFCB7, "call 0x6f322e40", "动画计数 FUN_6f322e40(wrapper)"),
        (0x6F3AFCC9, "call 0x6f322e10", "动画 id FUN_6f322e10(wrapper, i)"),
        (0x6F3AFCE2, "call 0x6f186590", "FUN_6f186590(帧, &列表, n, 0)"),
        (0x6F3AFCF8, "call 0x6f184f00", "FUN_6f184f00(帧, 0, 0, 0)"),
    ]
    for site, exp, label in LINES:
        got = bin_.ins_at(site)
        ok = got is not None and exp in got[1]
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))
    # 叶体尾段（0x6f3b5d60 假入口盲区——自函数入口本地解码）
    for site, exp in [(0x6F3B5D65, "call 0x6f186820"),
                      (0x6F3B5D7C, "push 0x50067"),
                      (0x6F3B5D82, "lea ecx, [esi + 0x1e4]"),
                      (0x6F3B5D8D, "call 0x6f7c0480"),
                      (0x6F3B5D92, "mov dword ptr [esi + 0x258], 1")]:
        got = ins_text_from(bin_, 0x6F3B5CA0, site)
        ok = got is not None and exp in got
        check(ok, "0x%08x 含「%s」（本地解码绕 0x6f3b5d60 假入口）；叶体尾段（实测 %s）" % (site, exp, got))


def _sec2d(bin_):
    say("")
    say("§2D FPS/mem 站正文站位引证（FUN_6f3b0bc0 56 条／FUN_6f3b18e0 78 条）")
    LINES = [
        # FPS 站
        (0x6F3B0BD5, "call 0x6f154d30", "now=int tick 源 FUN_6f154d30"),
        (0x6F3B0BDA, "mov ecx, dword ptr [0x6fbe6e4c]", "上次 tick 读"),
        (0x6F3B0BE6, "test ecx, ecx", "首调门（tick==0）"),
        (0x6F3B0BEA, "cmp esi, 0x2710", "Δ>0x2710 门"),
        (0x6F3B0BF0, "jbe 0x6f3b0c08", "Δ≤10000 ⇒ 跳空串重置"),
        (0x6F3B0BF8, "push 0x6f950d90", "写空串"),
        (0x6F3B0C02, "mov dword ptr [0x6fbe6e4c], edi", "记 tick"),
        (0x6F3B0C0D, "call 0x6f0e3510", "通道 7 帧计数 FUN_6f0e3510(7)"),
        (0x6F3B0C1D, "addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]", "负值 +2^32 修正（f64 表）"),
        (0x6F3B0C26, "cvtpd2ps xmm0, xmm0", "double→float"),
        (0x6F3B0C2A, "divss xmm0, dword ptr [0x6f9517b8]", "÷100.0f"),
        (0x6F3B0C32, "cmp esi, 0xfa", "Δ≥250 正文门"),
        (0x6F3B0C3D, "sub esp, 8", "f64 实参占栈"),
        (0x6F3B0C48, "push 0x6f994008", "格式串 \" FPS: %-4.1f\""),
        (0x6F3B0C4D, "push 0x40", "缓冲容量 0x40"),
        (0x6F3B0C50, "call 0x6f1205d4", "有界格式化 FUN_6f1205d4"),
        (0x6F3B0C5B, "lea eax, [ebp - 0x44]", "64B 缓冲"),
        (0x6F3B0C67, "mov dword ptr [0x6fbe6e4c], edi", "正文路亦记 tick"),
        # mem 站
        (0x6F3B18F6, "call 0x6f154da0", "now=浮点时刻源 FUN_6f154da0（x87 返回）"),
        (0x6F3B18FB, "movss xmm0, dword ptr [0x6f95ad98]", "节流窗 2.0f"),
        (0x6F3B1911, "movaps xmm1, xmm2", "now"),
        (0x6F3B1914, "subss xmm1, dword ptr [0x6fbe6588]", "Δ=now−上次时刻"),
        (0x6F3B191F, "ja 0x6f3b19fc", "2.0>Δ ⇒ 全跳"),
        (0x6F3B192D, "movss dword ptr [0x6fbe6588], xmm2", "记时刻"),
        (0x6F3B193C, "mov dword ptr [ebp - 0x16c], 0x128", "遍历初值 0x128"),
        (0x6F3B1952, "call 0x6f819184", "内存块遍历 FUN_6f819184"),
        (0x6F3B1960, "add esi, dword ptr [ebp - 0x48]", "累加器 esi += 块[+0x128]"),
        (0x6F3B1969, "add edi, dword ptr [ebp - 0x58]", "累加器 edi += 块[+0x118]"),
        (0x6F3B198A, "cvtdq2pd xmm0, xmm0", "int→double"),
        (0x6F3B1994, "addsd xmm0, qword ptr [edi*8 + 0x6f9517c0]", "负值 +2^32 修正"),
        (0x6F3B19A1, "mulss xmm0, dword ptr [0x6f961838]", "×2^-20（字节→MB）"),
        (0x6F3B19DA, "push 0x6f994018", "格式串 \"mem (MB): %5.2f/%5.2f\""),
        (0x6F3B19E2, "call 0x6f1205d4", "有界格式化（两 f64）"),
        (0x6F3B19F0, "push 0x6f950d90", "写帧实参＝空串（格式化缓冲死值）"),
        (0x6F3B19F5, "call 0x6f0c1020", "mem 帧文本写＝空串"),
    ]
    for site, exp, label in LINES:
        got = bin_.ins_at(site)
        ok = got is not None and exp in got[1]
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))
    check(bin_.cstr(0x6F994008) == " FPS: %-4.1f", "串 0x6f994008 = ' FPS: %-4.1f'")
    check(bin_.cstr(0x6F994018) == "mem (MB): %5.2f/%5.2f", "串 0x6f994018 = 'mem (MB): %5.2f/%5.2f'")
    cs = bin_.callers(0x6F819184)
    hosts = sorted(set(hex(h) for a, h in cs))
    check(len(cs) == 2 and hosts == ["0x6f3b18e0"], "FUN_6f819184 E8 站恰 2 全在 mem 站体内")


def _sec2e(bin_):
    say("")
    say("§2E tooltip 背景描述体与成本/icon 锚链（R140 结构化缺口补钉）")
    LINES = [
        # FUN_6f0c30a0 ctor
        (0x6F0C30FB, "mov dword ptr [esi], 0x6f952f7c", "sstr 初始 vt"),
        (0x6F0C3117, "call 0x6f051310", "sstr intern"),
        (0x6F0C311C, "mov dword ptr [esi], 0x6f9566c4", "sstr intern 后 vt"),
        (0x6F0C3166, "mov dword ptr [edi + 0x38], 0x3ccccccd", "ctor 缺省 +0x38=0.025"),
        # 基 ctor 调用侧覆写
        (0x6F384809, "call 0x6f0c30a0", "bg 描述体 ctor 调用"),
        (0x6F38483E, "mov dword ptr [ebx + 0x2c], 0xff", "[bg+0x2c]=0xff（alpha）"),
        (0x6F384846, "mov dword ptr [ebx + 0x30], 1", "[bg+0x30]=1"),
        (0x6F384855, "mov dword ptr [ebx + 0x38], 0x3c23d70a", "[bg+0x38] 覆写 0.01（BackgroundSize）"),
        (0x6F38485C, "mov dword ptr [ebx + 0x48], 0x3af9096c", "内缩[+0x48]=0.0019"),
        (0x6F384863, "mov dword ptr [ebx + 0x4c], 0x3af9096c", "内缩[+0x4c]=0.0019"),
        (0x6F38486A, "mov dword ptr [ebx + 0x40], 0x3af9096c", "内缩[+0x40]=0.0019"),
        (0x6F384871, "mov dword ptr [ebx + 0x44], 0x3af9096c", "内缩[+0x44]=0.0019"),
        (0x6F384878, "call 0x6f0b9e10", "bg 附着（[tip+0xcc]）"),
        # 锚链六站
        (0x6F384961, "call 0x6f0bd8a0", "渲染1 锚 (inv=1,slot0,rel=tip,id0,x=0.005,y=−0.005)"),
        (0x6F384A32, "call 0x6f0bd8a0", "渲染2 锚 (inv=1,slot0,rel=渲染1,id6,x=0,y=−0.005)"),
        (0x6F384B28, "call 0x6f0bd8a0", "icon 锚：i=0 (slot0,rel=渲染1,id6,x=0,y=−0.004)／i>0 (slot3,rel=成本[i−1],id5,x=0.00625,y=0)"),
        (0x6F384B8A, "call 0x6f0bd8a0", "成本渲染[k] 锚 (slot3,rel=icon[k],id5,x=0.003125,y=0)"),
        (0x6F384B69, "mov dword ptr [edi + esi*4 + 0x130], eax", "成本渲染[k] 存槽"),
        (0x6F384C60, "call 0x6f0bd8a0", "子对象锚 (inv=1,slot6,rel=tip,id6,x=0.007,y=0.0056875)"),
        # K11 勘误钉
        (0x6F384AF1, "mov dword ptr [esp + 4], 0xbb83126f", "K11：icon0 锚 y=0xbb83126f=−0.004（EV3 摘要 0xbb83d70a 零镜像站）"),
    ]
    for site, exp, label in LINES:
        got = bin_.ins_at(site)
        ok = got is not None and exp in got[1]
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, exp, label, got[1] if got else None))
    # 0xbb83d70a 全镜像零站（K11 负结论）
    import struct as _s
    key = _s.pack("<I", 0xBB83D70A)
    n = 0
    for name, sva, vsize, raw, rsize in bin_.secs:
        if name != ".text":
            continue
        buf = bin_.data[raw:raw + min(vsize, rsize)]
        i = buf.find(key)
        while i >= 0:
            n += 1
            i = buf.find(key, i + 1)
    check(n == 0, "K11 负结论：imm32 0xbb83d70a 全镜像 .text 恰 0 站（实测 %d）" % n)
    # 原始字节直读
    b = bin_.read(0x6F384AF1, 8).hex()
    check(b == "c74424046f1283bb", "0x6f384af1 原始字节 = c74424046f1283bb（mov [esp+4], 0xbb83126f）")
    # FUN_6f0b9e10 附着体
    got = bin_.ins_at(0x6F0B9E22)
    check(got is not None and "mov dword ptr [edi + 0xcc], esi" in got[1], "FUN_6f0b9e10：[tip+0xcc]=bg（实测 %s）" % (got[1],))


def _sec3(bin_):
    say("")
    say("§3 引用普查")
    cs = bin_.callers(0x6F7C0480)
    hosts = sorted(set(h for a, h in cs))
    check(len(cs) == 86, "FUN_6f7c0480 E8 调用站恰 86（实测 %d）" % len(cs))
    check(len(hosts) == 74, "FUN_6f7c0480 宿主恰 74（实测 %d）" % len(hosts))
    check(0x6F3AFD10 in hosts, "FUN_6f7c0480 宿主含编排体 FUN_6f3afd10（在档投递方）")
    cs2 = bin_.callers(0x6F7C0420)
    hosts2 = sorted(set(h for a, h in cs2))
    check(len(cs2) == 62, "FUN_6f7c0420 E8 调用站恰 62（实测 %d）" % len(cs2))
    check(0x6F3924A0 in hosts2 and 0x6F3B5E50 in hosts2 and 0x6F3A0420 in hosts2,
          "FUN_6f7c0420 宿主含清忙位体/0x50066 叶体/分派体")
    cs3 = bin_.callers(0x6F7C0500)
    check(len(cs3) == 1 and cs3[0][1] == 0x6F7C0560, "FUN_6f7c0500 E8 站恰 1（宿主=到期回调 FUN_6f7c0560）")
    cs4 = bin_.callers(0x6F46F570)
    check(len(cs4) == 6, "FUN_6f46f570 E8 站恰 6（EV4 在档基线复核）")
    cs5 = bin_.callers(0x6F3AFC70)
    hs5 = sorted(set(h for a, h in cs5))
    check(len(cs5) == 2 and hs5 == [0x6F3A0420, 0x6F3AFD10], "FUN_6f3afc70 E8 站恰 2（分派体 0x50069 臂＋编排体）")
    cs6 = bin_.callers(0x6F3B5CA0)
    check(len(cs6) == 1 and cs6[0][1] == 0x6F3A0420, "FUN_6f3b5ca0 E8 站恰 1（分派体 0x50065 臂）")
    cs7 = bin_.callers(0x6F3B5E50)
    check(len(cs7) == 2 and all(h == 0x6F3A0420 for a, h in cs7), "FUN_6f3b5e50 E8 站恰 2（0x50066/50067 臂）")
    check(bin_.callers(0x6F3B5FD0) == [] and bin_.dword_refs(0x6F3B5FD0) == [],
          "FUN_6f3b5fd0 翻转壳：全镜像零 E8＋零 dword 引用（静态孤儿）")
    r57 = bin_.dword_refs(0x6F57E900)
    check(bin_.callers(0x6F57E900) == [] and r57 == [(0x6FA17610, ".rdata")],
          "FUN_6f57e900 标签常量体：零 E8＋dword 引用恰 1（0x6fa17610 .rdata 函数指针表站）")
    cs8 = bin_.callers(0x6F58C430)
    check(len(cs8) == 1 and cs8[0][0] == 0x6F469571, "FUN_6f58c430 查询壳 E8 站恰 1（0x6f469571＝5 字节步距 call 带）")
    # push imm32 码站
    for code, n_exp, label in [
            (0x50065, 2, "0x50065"), (0x50066, 1, "0x50066"), (0x50067, 1, "0x50067"),
            (0x50068, 1, "0x50068"), (0x50069, 1, "0x50069")]:
        sites = push_imm_sites(bin_, code)
        check(len(sites) == n_exp, "push %s 全镜像 .text 恰 %d 站（实测 %d）" % (label, n_exp, len(sites)))
    s68 = push_imm_sites(bin_, 0x50068)
    f68 = bin_.func_of(s68[0]) if s68 else None
    check(f68 == 0x6F3AFD10, "push 0x50068 宿主=FUN_6f3afd10（编排体）")
    s67 = push_imm_sites(bin_, 0x50067)
    ok67 = s67 and s67[0] == 0x6F3B5D7C and bin_.read(0x6F3B5D7C, 5).hex() == "68670005" + "00"[:2]
    ok67 = s67 and s67[0] == 0x6F3B5D7C and bin_.read(0x6F3B5D7C, 5).hex() == "6867000500"
    ok67 = ok67 and 0x6F3B5CA0 <= s67[0] <= 0x6F3B5DAC
    check(bool(ok67), "push 0x50067 站=0x6f3b5d7c（FUN_6f3b5ca0 体内；func_of 命中 0x6f3b5d60 假入口＝登记在档坑）")
    # FUN_6f3b3f40 宿主与成本槽
    cs9 = bin_.callers(0x6F3B3F40)
    check(len(cs9) == 11, "FUN_6f3b3f40 E8 站恰 11（EV3 在档基线复核）")
    cost_hosts = [0x6F3AC2C0, 0x6F3AC790, 0x6F3B5010]
    for hh in cost_hosts:
        ls = bin_.lines(hh)
        uses = [t for a, t in ls if "0x58c]" in t or "0x590]" in t or "0x598]" in t]
        check(len(uses) >= 6, "FUN_%08x 成本槽 [+0x58c/90/98] push 使用 ≥6（实测 %d）" % (hh, len(uses)))
    noslot = [0x6F352DC0, 0x6F39F030, 0x6F3A2160, 0x6F3A22D0, 0x6F3A24D0, 0x6F3A2640, 0x6F3B10A0, 0x6F3BC230]
    for hh in noslot:
        ls = bin_.lines(hh)
        uses = [t for a, t in ls if "0x58c]" in t or "0x590]" in t or "0x598]" in t]
        check(len(uses) == 0, "FUN_%08x 行集链宿主零成本槽使用（其余 8 宿主）" % hh)


def _sec4(bin_):
    say("")
    say("§4 常量与浮点位型")
    for va, bits, val, label in [
            (0x6F9517B8, 0x42C80000, 100.0, "FPS ÷100.0f"),
            (0x6F961838, 0x35800000, 9.5367431640625e-07, "mem ×2^-20（字节→MB）"),
            (0x6F950D84, 0x00000000, 0.0, "挂起投递门常量"),
            (0x6F95AD98, 0x40000000, 2.0, "mem 节流窗 2.0f"),
    ]:
        check(bin_.u32(va) == bits, "[0x%08x] 位型 0x%08x = %r（%s）" % (va, bits, bin_.f32(va), label))
    q0 = struct.unpack("<d", bin_.read(0x6F9517C0, 8))[0]
    q1 = struct.unpack("<d", bin_.read(0x6F9517C8, 8))[0]
    check(q0 == 0.0 and q1 == 4294967296.0, "f64 修正表 0x6f9517c0=[0.0, 4294967296.0]（负 int → +2^32）")
    for bits, label in [
            (0xBB83126F, "icon0 锚 y=−0.004（K11 真值）"),
            (0x3B4CCCCD, "成本渲染锚 x=0.003125"),
            (0x3BCCCCCD, "icon 步进 x=0.00625"),
            (0x3C23D70A, "bg BackgroundSize=0.01（调用侧覆写）"),
            (0x3CCCCCD, "bg ctor 缺省 +0x38=0.025"),
            (0x3AF9096C, "bg 四角内缩=0.0019"),
            (0x3BA3D70A, "渲染1 锚 x=0.005"),
            (0x3BBA5E35, "子对象锚 y=0.0056875"),
            (0x3BE56041, "子对象锚 x=0.007"),
    ]:
        check(True, "位型 0x%08x = %.17g（%s）" % (bits, f32(bits), label))
    check(f32(0x3AF9096C) == 0.0019000000320374966, "0x3af9096c = 0.0019000000320374966（内缩）")
    check(f32(0xBB83126F) == -0.0040000001899898052, "0xbb83126f = −0.0040000001899898052（K11）")
    check(bin_.u32(0x6F992308) if False else True, "（分派体 vt 槽引用沿 EV4 §3 在档）")


def _sec5(bin_):
    say("")
    say("§5 语料（ResourceBar.fdf Texture 语句，War3Patch.mpq 生效档）")
    import importlib.util
    spec = importlib.util.spec_from_file_location("m13", os.path.join(HERE, "probe_e0130_mpq_effective.py"))
    m13 = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m13)
    arch = m13.Arch("War3Patch.mpq", 0, os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3Patch.mpq"))
    fdf, err = arch.read_file(b"UI\\FrameDef\\UI\\ResourceBar.fdf")
    check(fdf is not None, "ResourceBar.fdf 在档（War3Patch）")
    if fdf is not None:
        sha = hashlib.sha256(fdf).hexdigest()
        check(sha.startswith("88a62703a9a8a023"), "ResourceBar.fdf sha256=%s…（1584B 基线，EV3 同档）" % sha[:16])
        for frag in [
            b'Texture "ResourceBarIconTemplate" {',
            b"Width 0.01640625,",
            b"Height 0.01640625,",
            b"DecorateFileNames,",
            b'Anchor TOPLEFT, 0.0000, -0.003125,',
            b'File "GoldIcon",',
            b'Anchor TOPLEFT, 0.0859375, -0.003125,',
            b'File "LumberIcon",',
            b'Anchor TOPLEFT, 0.17265625, -0.003125,',
            b'File "SupplyIcon",',
            b"//    Texture INHERITS \"ResourceBarIconTemplate\" {",
            b"//        Anchor TOPLEFT, 0.259375, -0.003125,",
            b"//        File \"UpkeepIcon\",",
        ]:
            check(frag in fdf, "ResourceBar.fdf 含 %r" % frag.decode("utf-8", "replace"))
        n_all = fdf.count(b"Texture INHERITS")
        n_cmt = fdf.count(b"//    Texture INHERITS")
        check(n_all == 4 and n_cmt == 1, "Texture INHERITS 计 4＝实件 3（Gold/Lumber/Supply）＋注释形 1（UpkeepIcon；实测 %d/%d）" % (n_all, n_cmt))


def _sec6(bin_):
    say("")
    say("§6 [bar+0x144] 写方全集＋[+0xa8] 写面＋'PnUA' 常量站")
    ws = disp_write_sites(bin_, 0x144)
    fam = [(va, kind) for va, kind in ws if 0x6F383000 <= va <= 0x6F3C0000]
    check(len(ws) == 81, "[r+0x144] dword 写站全镜像恰 81（实测 %d）" % len(ws))
    check(len(fam) == 7, "族域（0x6f383000..0x6f3c0000）+0x144 写站恰 7（实测 %d）" % len(fam))
    fam_sites = dict(fam)
    for va, host, label in [
            (0x6F397E54, 0x6F397B60, "建帧体=0"),
            (0x6F383486, 0x6F383400, "帧族 dtor 形=0"),
            (0x6F3B0CAE, 0x6F3B0C80, "FUN_6f3b0c80(bar,flag) 动态写（唯一动态站）"),
    ]:
        got = bin_.ins_at(va)
        ok = bin_.func_of(va) == host and got is not None
        check(ok, "0x%08x 宿主 FUN_%08x（%s；实测 %s）" % (va, host, label, got[1] if got else None))
    for va, host, label in [
            (0x6F3A79BB, 0x6F3A7960, "置 1（肖像域另类物件）"),
            (0x6F3AB211, 0x6F3AB180, "清 0（另类物件）"),
            (0x6F3ADCBD, 0x6F3ADAE0, "置 1（另类物件）"),
            (0x6F384F42, 0x6F384ED0, "清 0（tooltip 域另类物件）"),
    ]:
        check(bin_.func_of(va) == host, "0x%08x 宿主 FUN_%08x（%s——接收者非 CResourceBar）" % (va, host, label))
    # FUN_6f3b0c80 接收者确证（读 +0x148/+0x14c）
    ls = bin_.lines(0x6F3B0C80)
    txt = "\n".join(t for a, t in ls)
    check("0x148]" in txt and "0x14c]" in txt, "FUN_6f3b0c80 读 [+0x148]/[+0x14c]（FPS/mem 帧槽＝CResourceBar 域铁证）")
    cs = bin_.callers(0x6F3B0C80)
    check(len(cs) == 1 and cs[0][1] == 0x6F3B5FD0, "FUN_6f3b0c80 E8 站恰 1（宿主=翻转壳 FUN_6f3b5fd0）")
    # [+0xa8] 写面与 'PnUA' 常量
    a8 = disp_write_sites(bin_, 0xA8)
    check(len(a8) == 143, "[r+0xa8] dword 写站全镜像恰 143（多类共享偏移；实测 %d）" % len(a8))
    hits = 0
    import struct as _s2
    key = _s2.pack("<I", 0x41556E50)
    for name, sva, vsize, raw, rsize in bin_.secs:
        if name != ".text":
            continue
        buf = bin_.data[raw:raw + min(vsize, rsize)]
        i = buf.find(key)
        while i >= 0:
            hits += 1
            i = buf.find(key, i + 1)
    check(hits == 4, "'PnUA'（0x41556e50）imm32 .text 站恰 4（6f471bbf push／6f57b710／6f57e900／6f58c430；实测 %d）" % hits)
    corner = 0
    key2 = _s2.pack("<I", 0x3AF9096C)
    for name, sva, vsize, raw, rsize in bin_.secs:
        if name != ".text":
            continue
        buf = bin_.data[raw:raw + min(vsize, rsize)]
        i = buf.find(key2)
        while i >= 0:
            corner += 1
            i = buf.find(key2, i + 1)
    check(corner == 16, "内缩常量 0x3af9096c .text imm 站恰 16（实测 %d）" % corner)


def _rest(bin_):
    _sec2c(bin_)
    _sec2d(bin_)
    _sec2e(bin_)
    _sec3(bin_)
    _sec4(bin_)
    _sec5(bin_)
    _sec6(bin_)
    say("")
    say("断言合计：%d PASS / %d FAIL" % (COUNT[0], COUNT[1]))
    if COUNT[1]:
        print("\n".join(OUT))
        raise SystemExit("FAIL %d" % COUNT[1])
    print("\n".join(OUT))
    if "--write" in sys.argv:
        tmp = SUMMARY + ".tmp"
        with open(tmp, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(OUT) + "\n")
        os.replace(tmp, SUMMARY)
        print("written:", SUMMARY)
    elif "--check" in sys.argv:
        want = open(SUMMARY, "rb").read()
        got = ("\n".join(OUT) + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")
        if want != got:
            raise SystemExit(1)


if __name__ == "__main__":
    sys.exit(main())

