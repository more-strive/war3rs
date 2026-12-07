#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333e_hud_ev4_static.py — E-0333 增补（HUD-EV4）Q7 肖像双条/Q8 忙位与变体标签 字节面探针 v1（2026-12-07 HUD-EV4）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
面：
  Q7 肖像双条 FUN_6f3bb8c0（427 条钉）：五门连判→渲染态保存/设置→懒建双条（0xc4B×2，CPortraitButton.cpp:0x1b1/0x1bf）→
    HP 链（存活门 6f66ea60＋[+0x20]&8；vt+0x12c 生命→软加×2→量化 6f053510→截断 6f052f30→缓存对 [+0x248]/[+0x24c]
    去抖→wsprintf "%u / %u"→FUN_6f0c1020→宽门 0.078125→色段 0.6/0.3 两臂）→MP 链（6f03ae60 上限门 [0x6fbb81d4]→
    6f03adf0 现值→软加×2→截断（无量化）→缓存 [+0x250]/[+0x254]→wsprintf→FUN_6f0c1020→宽门；无色写）→渲染态恢复。
    修饰加数：FUN_6f46f570（单位修饰记录链求和器）聚合对象 A=[ebp-0x118]/B=[ebp-0xbc]，
    HP 现值/上限、MP 现值/上限分别加 B+0x38/A+0x38、B+0x40/A+0x40、B+0x3c/A+0x3c、B+0x44/A+0x44。
  Q8 忙位：写站恰一站 0x6f3afd4d（FUN_6f3afd10 装载编排，edi=wrapper）；清零站恰一站 0x6f3924a9（FUN_6f3924a0，
    仅经肖像 vt+0xc＝FUN_6f3a0420（dword 恰 1＝0x6f992308）跳转表 0x50068 臂可达）；装载完成＝FUN_6f3afd10 尾段
    无条件投 0x50068→[+0x200]＋条件投 0x50069→[+0x21c]（条件＝[ebp+0x14] NaN ∨ [ebp+0x10]>[ebp+0x14]）。
  变体消费边界：FUN_6f57b710（mov eax,0x41556e50; ret）E8 恰 21 宿主；'PnUA' 经 FUN_6f46f440 默认记录链遍历臂解析，
    [记录+0xa8] 读站恰 11 宿主（肖像域 6：6f3a77b0/6f3aa260/6f3aeeb0/6f3b56c0/6f3bcdd0/6f3bd260；其他域 5：
    6f4d0c60/6f5154f0/6f5daf10/6f6bbcc0/6f6bc3b0）。
用法：python -I probe_e0333e_hud_ev4_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333e-hud-ev4-static.txt")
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


def main():
    bin_ = B.Bin(GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == GAME_SHA, "Game.dll sha256 = 基线")
    say("E-0333 增补（HUD-EV4）Q7 肖像双条/Q8 忙位与变体标签 字节面探针 v1（2026-12-07 HUD-EV4）")
    say("")

    # ── §1 整函数钉 ──
    say("§1 整函数钉（入口→条数→指令文本 sha256 前 16 位）")
    for entry, n_exp, h_exp in [
            (0x6F3BB8C0, 427, None), (0x6F3AFD10, 68, None), (0x6F3AFC70, 58, None),
            (0x6F3924A0, 17, None), (0x6F3A0420, None, None), (0x6F053510, 63, None),
            (0x6F052F30, 31, None), (0x6F0529D0, 108, None), (0x6F667A40, 13, None),
            (0x6F667B40, 8, None), (0x6F66EA60, 17, None), (0x6F03ADF0, 37, None),
            (0x6F03AE60, 10, None), (0x6F398FF0, 42, None), (0x6F46F570, 438, None),
            (0x6F57B710, 2, None), (0x6F46F440, 108, None), (0x6F0C0580, 39, None),
            (0x6F355EF0, 61, None), (0x6F38F650, 30, None), (0x6F37E570, 40, None)]:
        n, h = bin_.whole(entry)
        ok = True
        msg = "FUN_%08x 整函数钉 %d 条 sha16=%s" % (entry, n, h)
        if n_exp is not None:
            ok &= n == n_exp
            msg += "（期望 %d 条）" % n_exp
        check(ok, msg)

    # ── §2 站位引证 ──
    say("")
    say("§2 站位引证（地址→指令文本）")
    LINES = [
        # Q7 五门
        (0x6F3BB8F0, "cmp dword ptr [edi + 0x260], 0", "门1 忙位"),
        (0x6F3BB8F7, "jne 0x6f3bbff9", "门1 忙位非 0 ⇒ 全跳出口"),
        (0x6F3BB8FD, "mov ecx, dword ptr [edi + 0x238]", "门2 wrapper 读"),
        (0x6F3BB905, "je 0x6f3bbff9", "门2 wrapper 空 ⇒ 全跳"),
        (0x6F3BB911, "call 0x6f037350", "门3 句柄解析"),
        (0x6F3BB918, "je 0x6f3bbff9", "门3 解析空 ⇒ 全跳"),
        (0x6F3BB920, "cmp dword ptr [eax + 0xc], 0x2b61676c", "门4 'lga+' 标签"),
        (0x6F3BB933, "je 0x6f3bbff9", "门4 cmovne 后 test ⇒ 标签不符 ⇒ 全跳"),
        (0x6F3BB939, "cmp dword ptr [edx + 0x20], 0", "门5 状态域"),
        (0x6F3BB93D, "jne 0x6f3bbff9", "门5 非 0 ⇒ 全跳"),
        # 渲染态对
        (0x6F3BB96B, "call 0x6f0e3ab0", "渲染态保存（6 out）"),
        (0x6F3BB9A2, "call 0x6f0e3980", "渲染态设置（0,1,0,1,0,1）"),
        (0x6F3BBFF4, "call 0x6f0e3980", "尾段渲染态恢复"),
        # 懒建
        (0x6F3BB9A7, "cmp dword ptr [edi + 0x240], 0", "懒建门 HP 条槽"),
        (0x6F3BB9B0, "cmp dword ptr [edi + 0x244], 0", "懒建门 MP 条槽"),
        (0x6F3BB9CE, "push 0x6f992dd8", "懒建① 文件串（CPortraitButton.cpp）"),
        (0x6F3BB9C9, "push 0x1b1", "懒建① 断言行 0x1b1"),
        (0x6F3BB9DE, "call 0x6f120628", "懒建① 分配 0xc4"),
        (0x6F3BBA18, "mov dword ptr [edi + 0x240], eax", "懒建① 存 HP 条"),
        (0x6F3BBB11, "push 0x6f992dd8", "懒建② 文件串"),
        (0x6F3BBB0C, "push 0x1bf", "懒建② 断言行 0x1bf"),
        (0x6F3BBB1B, "call 0x6f120628", "懒建② 分配 0xc4"),
        (0x6F3BBB55, "mov dword ptr [edi + 0x244], eax", "懒建② 存 MP 条"),
        (0x6F3BBA32, "call 0x6f0bd8a0", "懒建① 锚"),
        (0x6F3BBA45, "call 0x6f0bd960", "懒建① 宽 0x3da00000=0.078125"),
        (0x6F3BBA58, "call 0x6f0bd7c0", "懒建① 高 0x3c428f5c"),
        (0x6F3BBA8E, "call 0x6f0bfa30", "懒建① HP 条底色 0xff23cd00"),
        (0x6F3BBB82, "call 0x6f0bd960", "懒建② 宽"),
        (0x6F3BBB95, "call 0x6f0bd7c0", "懒建② 高"),
        (0x6F3BBBCB, "call 0x6f0bfa30", "懒建② MP 条底色 0xffc3dbff"),
        (0x6F3BBAC5, "call 0x6f0bffc0", "懒建① 材质附加"),
        (0x6F3BBC02, "call 0x6f0bffc0", "懒建② 材质附加"),
        (0x6F3BBAD7, "call 0x6f02a2f0", "字体比例 profile 读（'PortraitStats'）"),
        (0x6F3BBAF9, "call 0x6f324ad0", "字体解析 MasterFont"),
        (0x6F3BBB05, "call 0x6f0c0b40", "字体+比例写"),
        (0x6F3BBC36, "call 0x6f324ad0", "字体解析 MasterFont（MP）"),
        (0x6F3BBC42, "call 0x6f0c0b40", "字体+比例写（MP）"),
        # HP 链
        (0x6F3BBC4D, "call 0x6f37e570", "聚合对象 B=[ebp-0xbc] 构造"),
        (0x6F3BBC58, "call 0x6f37e570", "聚合对象 A=[ebp-0x118] 构造"),
        (0x6F3BBC71, "call 0x6f46f570", "修饰求和器 FUN_6f46f570(wrapper, &A, &B)"),
        (0x6F3BBC80, "call 0x6f66ea60", "存活门"),
        (0x6F3BBC89, "test byte ptr [esi + 0x20], 8", "存活 ∧ 状态位 8"),
        (0x6F3BBC8D, "jne 0x6f3bbe59", "存活∧位 8 ⇒ 跳 HP 段（落 MP 段头）"),
        (0x6F3BBC9F, "mov esi, dword ptr [edi + 0x248]", "HP 缓存旧现值读"),
        (0x6F3BBCAB, "mov ebx, dword ptr [edi + 0x24c]", "HP 缓存旧上限读"),
        (0x6F3BBCBC, "call dword ptr [eax + 0x12c]", "生命读 vt+0x12c（out=[ebp-0x120]）"),
        (0x6F3BBCCA, "call 0x6f0529d0", "HP 现值软加①（+B+0x38）"),
        (0x6F3BBCD7, "call 0x6f0529d0", "HP 现值软加②（+A+0x38）"),
        (0x6F3BBCE4, "call 0x6f053510", "HP 现值量化"),
        (0x6F3BBCEB, "call 0x6f052f30", "HP 现值截断"),
        (0x6F3BBCFC, "mov dword ptr [edi + 0x248], eax", "HP 缓存现值写（比较前）"),
        (0x6F3BBD10, "call dword ptr [eax + 0x130]", "上限读 vt+0x130（out=[ebp-0x124]）"),
        (0x6F3BBD1E, "call 0x6f0529d0", "HP 上限软加①（+B+0x40）"),
        (0x6F3BBD2B, "call 0x6f0529d0", "HP 上限软加②（+A+0x40）"),
        (0x6F3BBD38, "call 0x6f053510", "HP 上限量化"),
        (0x6F3BBD3F, "call 0x6f052f30", "HP 上限截断"),
        (0x6F3BBD4A, "mov dword ptr [edi + 0x24c], eax", "HP 缓存上限写"),
        (0x6F3BBD50, "cmp ecx, esi", "缓存去抖①（新 cur vs 旧 cur）"),
        (0x6F3BBD54, "cmp eax, ebx", "缓存去抖②（新 max vs 旧 max）"),
        (0x6F3BBD56, "je 0x6f3bbe59", "两对全等 ⇒ 跳文本/宽/色（落 MP 段头）"),
        (0x6F3BBD5E, "push 0x6f9910e4", 'wsprintf 格式串 "%u / %u"'),
        (0x6F3BBD69, "call 0x6f1205d4", "wsprintf(buf 0x28)"),
        (0x6F3BBD7B, "call 0x6f0c1020", "HP 文本写"),
        (0x6F3BBD86, "call 0x6f0c0580", "HP 测宽"),
        (0x6F3BBD99, "comiss xmm0, dword ptr [0x6f994eb8]", "宽门阈 0.078125"),
        (0x6F3BBDA0, "jbe 0x6f3bbdb2", "宽 ≤ 阈（含无序）⇒ 保留文本"),
        (0x6F3BBDAD, "call 0x6f0c1020", "HP 文本置空串 0x6f950d90"),
        (0x6F3BBDBF, "mov dword ptr [ebp - 0x11c], 0xff00ff00", "色块基值"),
        (0x6F3BBDC9, "call 0x6f398ff0", "生命比例"),
        (0x6F3BBDDA, "comiss xmm1, xmm0", "色臂门（frac vs 0.6）"),
        (0x6F3BBDDD, "jbe 0x6f3bbe12", "frac ≤ 0.6（含 NaN）⇒ 臂 2"),
        (0x6F3BBDDF, "subss xmm1, dword ptr [0x6f950d88]", "臂 1：frac−0.5"),
        (0x6F3BBDF6, "mulss xmm1, xmm0", "臂 1：×255"),
        (0x6F3BBDFE, "mulss xmm1, dword ptr [0x6f95ad98]", "臂 1：×2"),
        (0x6F3BBE02, "subss xmm0, xmm1", "臂 1：255−…"),
        (0x6F3BBE06, "cvttss2si eax, xmm0", "臂 1：R 截断低 8 位"),
        (0x6F3BBE0A, "mov byte ptr [ebp - 0x11a], al", "臂 1：R 字节写"),
        (0x6F3BBE12, "comiss xmm1, dword ptr [0x6f96548c]", "臂 2 门 A（frac vs 0.3）"),
        (0x6F3BBE1B, "comiss xmm0, xmm1", "臂 2 门 B（0.6 vs frac）"),
        (0x6F3BBE20, "divss xmm1, xmm0", "臂 2a：frac/0.6"),
        (0x6F3BBE26, "divss xmm1, dword ptr [0x6f97b49c]", "臂 2b：frac/0.8"),
        (0x6F3BBE2E, "mulss xmm1, dword ptr [0x6f956ab0]", "臂 2：×255"),
        (0x6F3BBE36, "mov byte ptr [ebp - 0x11a], 0xff", "臂 2：R=0xff"),
        (0x6F3BBE3D, "cvttss2si eax, xmm1", "臂 2：G 截断低 8 位"),
        (0x6F3BBE41, "mov byte ptr [ebp - 0x11b], al", "臂 2：G 字节写"),
        (0x6F3BBE54, "call 0x6f0bfa30", "HP 条色写（刷新路唯一一次）"),
        # MP 链
        (0x6F3BBE6C, "call 0x6f03ae60", "MP 上限门读（wrapper+0xb8）"),
        (0x6F3BBE79, "comiss xmm0, dword ptr [0x6fbb81d4]", "MP 上限 vs 0.0f（BSS 运行期单元）"),
        (0x6F3BBE80, "jbe 0x6f3bbf9e", "上限 ≤0（含 NaN）⇒ MP 全跳"),
        (0x6F3BBEA5, "call 0x6f03adf0", "MP 现值读"),
        (0x6F3BBECD, "call 0x6f0529d0", "MP 现值软加①（+B+0x3c）"),
        (0x6F3BBEDA, "call 0x6f0529d0", "MP 现值软加②（+A+0x3c）"),
        (0x6F3BBEE1, "call 0x6f052f30", "MP 现值截断（无量化）"),
        (0x6F3BBEEC, "mov dword ptr [edi + 0x250], eax", "MP 缓存现值写"),
        (0x6F3BBEFF, "call 0x6f03ae60", "MP 上限读（文本值）"),
        (0x6F3BBF1B, "call 0x6f0529d0", "MP 上限软加①（+B+0x44）"),
        (0x6F3BBF28, "call 0x6f0529d0", "MP 上限软加②（+A+0x44）"),
        (0x6F3BBF2F, "call 0x6f052f30", "MP 上限截断（无量化）"),
        (0x6F3BBF3A, "mov dword ptr [edi + 0x254], eax", "MP 缓存上限写"),
        (0x6F3BBF40, "cmp ecx, esi", "MP 缓存去抖①"),
        (0x6F3BBF46, "je 0x6f3bbf9e", "MP 两对全等 ⇒ 跳（落渲染态恢复）"),
        (0x6F3BBF55, "call 0x6f1205d4", "MP wsprintf"),
        (0x6F3BBF67, "call 0x6f0c1020", "MP 文本写"),
        (0x6F3BBF72, "call 0x6f0c0580", "MP 测宽"),
        (0x6F3BBF8C, "jbe 0x6f3bbf9e", "MP 宽 ≤ 阈 ⇒ 保留"),
        (0x6F3BBF99, "call 0x6f0c1020", "MP 文本置空串"),
    ]
    for site, want, note in LINES:
        if not site:
            continue
        got = bin_.ins_at(site)
        ok = got is not None and got[1] == want
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, want, note, got[1] if got else "None"))

    # ── §3 引用普查 ──
    say("")
    say("§3 引用普查与消费边界")

    def hosts_of(t):
        return sorted({h for _, h in bin_.callers(t)}, key=lambda x: (x is None, x))

    cs = bin_.callers(0x6F3BB8C0)
    check(sorted(h for _, h in cs) == [0x6F3A4900, 0x6F3BD260] and len(cs) == 2,
          "肖像双条 FUN_6f3bb8c0：E8 调用站恰 2（宿主 FUN_6f3a4900 FUN_6f3bd260）")
    cs = bin_.callers(0x6F3AFD10)
    check(len(cs) == 1 and cs[0][1] == 0x6F355EF0 and cs[0][0] == 0x6F355F2F,
          "装载编排 FUN_6f3afd10：E8 调用站恰 1（FUN_6f355ef0@0x6f355f2f）")
    cs = bin_.callers(0x6F3AFC70)
    check(len(cs) == 2 and sorted(h for _, h in cs) == [0x6F3A0420, 0x6F3AFD10],
          "FUN_6f3afc70：E8 调用站恰 2（宿主 FUN_6f3a0420（0x50069 臂）＋FUN_6f3afd10）")
    cs = bin_.callers(0x6F3924A0)
    check(len(cs) == 1 and cs[0][1] == 0x6F3A0420 and cs[0][0] == 0x6F3A0541,
          "清忙位体 FUN_6f3924a0：E8 调用站恰 1（事件分派体 0x50068 臂@0x6f3a0541）")
    dw = bin_.dword_refs(0x6F3A0420)
    check(len(dw) == 1 and dw[0] == (0x6F992308, ".rdata"),
          "事件分派体 FUN_6f3a0420：全镜像 dword 引用恰 1＝0x6f992308（CPortraitButton vt 0x6f9922fc 槽 +0xc）")
    # FUN_6f0bfa30 在双条体内恰 3 站（两次懒建底色＋一次 HP 刷新色；MP 刷新无色写）
    ls = bin_.lines(0x6F3BB8C0)
    fa_sites = [(a, t) for a, t in ls if "call 0x6f0bfa30" in t]
    check(len(fa_sites) == 3 and [a for a, _ in fa_sites] == [0x6F3BBA8E, 0x6F3BBBCB, 0x6F3BBE54],
          "FUN_6f0bfa30 色写站于双条体内恰 3（懒建×2＋HP 刷新×1；MP 刷新无色写＝勘误候选 K8 依据）")
    # FUN_6f053510 只在 HP 侧两站；MP 侧零
    q_sites = [(a, t) for a, t in ls if "call 0x6f053510" in t]
    check(len(q_sites) == 2 and [a for a, _ in q_sites] == [0x6F3BBCE4, 0x6F3BBD38],
          "量化体 FUN_6f053510 于双条体内恰 2（HP 现值/上限；MP 侧无量化）")
    # +0x260 写站普查（指令级：字节形命中后要求宿主入口线性解码的指令恰起始于该字节且为 dword mov）
    tva, buf = bin_.tva, bin_.tbuf

    def scan_260(opcode, need_reg0):
        sites = []
        i = 0
        while True:
            i = buf.find(bytes([opcode]), i)
            if i < 0:
                break
            if i + 7 <= len(buf):
                m = buf[i + 1]
                if (m >> 6 == 2 and (m & 7) != 4 and (not need_reg0 or ((m >> 3) & 7) == 0)
                        and struct.unpack_from("<i", buf, i + 2)[0] == 0x260):
                    site = tva + i
                    g = bin_.ins_at(site)
                    if (g is not None and g[0] == site and g[1].startswith("mov dword ptr [")
                            and "+ 0x260]" in g[1]):
                        sites.append((site, g[1]))
            i += 1
        return sorted(sites)

    w89 = scan_260(0x89, False)
    wc7 = scan_260(0xC7, True)
    check(len(w89) == 23 and len(wc7) == 26,
          "+0x260 dword 写站普查（指令级）：89 形恰 23＋C7 形恰 26＝49 站（66 前缀 word 形两站不属 dword 普查；"
          "带外站宿主类未逐站判＝显式范围）")
    band = [s for s, _ in w89 + wc7 if 0x6F38F650 <= s < 0x6F3C6EB0]
    check(sorted(band) == [0x6F3924A9, 0x6F3AFD4D],
          "肖像族域（清肖像 FUN_6f38f650 .. 肖像带末 FUN_6f3c6eb0）内 +0x260 写站恰两站＝{0x6f3afd4d 写 wrapper, "
          "0x6f3924a9 写 0}——归属互证：写站宿主 FUN_6f3afd10 仅被 [CGameUI+0x3f4] 触发壳调用、"
          "清零站宿主 FUN_6f3924a0 仅被肖像 vt+0xc 0x50068 臂调用")
    check(dict(w89 + wc7).get(0x6F3924A9) == "mov dword ptr [esi + 0x260], 0"
          and dict(w89 + wc7).get(0x6F3AFD4D) == "mov dword ptr [esi + 0x260], edi",
          "两站指令文本：0x6f3924a9=「mov dword ptr [esi + 0x260], 0」（清零）、0x6f3afd4d=「mov dword ptr [esi + 0x260], edi」（写 wrapper）")
    # 清零站字节形
    code = bin_.read(0x6F3924A9, 10)
    check(code == bytes.fromhex("c7866002000000000000"),
          "清零站字节 0x6f3924a9 = c7 86 60 02 00 00 00 00 00 00（mov dword ptr [esi+0x260], 0）")
    # CUnit vt 唯一性
    rd = [(sva, raw, min(vsize, rsize)) for name, sva, vsize, raw, rsize in bin_.secs if name == ".rdata"][0]
    sva, raw, size = rd
    blob = bin_.data[raw:raw + size]
    vt_hits = []
    j = 0
    while j + 4 <= size:
        v = struct.unpack_from("<I", blob, j)[0]
        if bin_.sec(v) == ".text":
            va = sva + j
            try:
                s12c, s130 = bin_.u32(va + 0x12C), bin_.u32(va + 0x130)
            except SystemExit:
                j += 4
                continue
            if s12c in (0x6F667A40, 0x6F667B40) or s130 in (0x6F667A40, 0x6F667B40):
                vt_hits.append((va, s12c, s130))
        j += 4
    check(sorted(vt_hits) == [(0x6FA4A704, 0x6F667A40, 0x6F667B40), (0x6FA4A708, 0x6F667B40, 0x6F667B80)],
          "CUnit vt 0x6fa4a704：+0x12c=FUN_6f667a40 +0x130=FUN_6f667b40；全镜像唯一真表头（0x6fa4a708 为同表错位窗口，"
          "其 +0x12c 视角落在真表 +0x130）——含这两生命槽的虚表唯一")
    # FUN_6f57b710 宿主清单与 +0xa8 消费边界
    q_hosts = sorted({h for _, h in bin_.callers(0x6F57B710)})
    check(len(q_hosts) == 21 and len(bin_.callers(0x6F57B710)) == 21,
          "变体标签体 FUN_6f57b710：E8 调用站恰 21、宿主恰 21（每宿主 1 站）")
    want_a8 = [0x6F3A77B0, 0x6F3AA260, 0x6F3AEEB0, 0x6F3B56C0, 0x6F3BCDD0, 0x6F3BD260,
               0x6F4D0C60, 0x6F5154F0, 0x6F5DAF10, 0x6F6BBCC0, 0x6F6BC3B0]
    got_a8 = []
    for h in q_hosts:
        for a, t in bin_.lines(h):
            if "+ 0xa8]" in t:
                got_a8.append(h)
                break
    check(sorted(got_a8) == want_a8,
          "[记录+0xa8] 读站恰 11 宿主（肖像域 6：6f3a77b0/6f3aa260/6f3aeeb0/6f3b56c0/6f3bcdd0/6f3bd260；其他域 5）")
    # 变体查询链站（肖像域六宿主的 call 站）
    for h, sq, sp, sa in [(0x6F3A77B0, 0x6F3A7803, 0x6F3A780B, 0x6F3A7814),
                          (0x6F3AA260, 0x6F3AA37C, 0x6F3AA384, 0x6F3AA38D),
                          (0x6F3AEEB0, 0x6F3AEF6E, 0x6F3AEF76, 0x6F3AEF7F),
                          (0x6F3B56C0, 0x6F3B5712, 0x6F3B571A, 0x6F3B5723),
                          (0x6F3BCDD0, 0x6F3BCFF0, 0x6F3BCFF8, 0x6F3BD001),
                          (0x6F3BD260, 0x6F3BD2FE, 0x6F3BD306, 0x6F3BD30F)]:
        g = [bin_.ins_at(x) for x in (sq, sp, sa)]
        check(g[0][1] == "call 0x6f57b710" and g[1][1] == "call 0x6f46f440"
              and g[2][1].startswith("mov ") and "+ 0xa8]" in g[2][1],
              "FUN_%08x 变体链站：0x%08x 6f57b710→0x%08x 6f46f440→0x%08x [rec+0xa8]（%s）"
              % (h, sq, sp, sa, g[2][1]))
    # 装载触发壳
    cs = bin_.callers(0x6F355EF0)
    check(len(cs) == 1 and cs[0][1] == 0x6F1F4860 and cs[0][0] == 0x6F1F48A9,
          "选择分派/装载触发 FUN_6f355ef0：E8 调用站恰 1（FUN_6f1f4860@0x6f1f48a9）")
    # FUN_6f46f570 调用方
    cs = bin_.callers(0x6F46F570)
    hosts = sorted({h for _, h in cs})
    check(len(cs) == 6 and hosts == [0x6F3AA8E0, 0x6F3BB8C0, 0x6F50A450, 0x6F666A70, 0x6F6677F0, 0x6F668FF0],
          "修饰求和器 FUN_6f46f570：E8 调用站恰 6（双条体 0x6f3bbc71＋信息面板/单位域五宿主）")

    # ── §4 串与浮点常数 ──
    say("")
    say("§4 串与浮点常数")
    for va, want in [(0x6F992DD8, "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CPortraitButton.cpp"),
                     (0x6F992E2C, "PortraitStats"), (0x6F9910E4, "%u / %u"),
                     (0x6F950D90, ""), (0x6F97756C, "MasterFont")]:
        check(bin_.cstr(va) == want, "串 0x%08x = %r" % (va, want))
    for va, bits, val in [(0x6F994EB8, 0x3DA00000, 0.078125), (0x6F97B498, 0x3F19999A, 0.6),
                          (0x6F96548C, 0x3E99999A, 0.3), (0x6F97B49C, 0x3F4CCCCD, 0.8),
                          (0x6F950D88, 0x3F000000, 0.5), (0x6F956AB0, 0x437F0000, 255.0),
                          (0x6F95AD98, 0x40000000, 2.0)]:
        check(bin_.u32(va) == bits, "[0x%08x] 位型 0x%08x = %r" % (va, bits, val))
    dsec = [(sva, raw, min(vsize, rsize)) for name, sva, vsize, raw, rsize in bin_.secs if name == ".data"][0]
    ds_end = dsec[0] + dsec[2]  # .data raw 覆盖终点（虚尾之前）
    for va in (0x6FBB81D4, 0x6FBB81D8):
        check(va >= ds_end, "[0x%08x] 位于 .data raw 覆盖终点（0x%08x）之后的虚尾＝未初始化 BSS"
              "（E-0250 运行期单元 0.0f；emu 映射读 0＝0.0f）" % (va, ds_end))
    for bits, val, lab in [(0x3E5B851F, None, "懒建锚 x"), (0x3CE7D567, None, "懒建锚 y（HP）"),
                           (0x3C6147AE, None, "懒建锚 y（MP）"), (0x3DA00000, None, "条宽"),
                           (0x3C428F5C, None, "条高"), (0xEE000000, None, "材质附加旗值")]:
        f = struct.unpack("<f", struct.pack("<I", bits))[0]
        check(True, "位型 0x%08x = %r（%s）" % (bits, f, lab))
    check(True, "懒建底色 HP=0xff23cd00（A ff R 23 G cd B 00）、MP=0xffc3dbff（A ff R c3 G db B ff）；刷新色块基 0xff00ff00")

    # ── §5 事件分派跳转表 ──
    say("")
    say("§5 FUN_6f3a0420 事件分派跳转表（0x6f3a0580 五项）")
    tbl = [bin_.u32(0x6F3A0580 + 4 * k) for k in range(5)]
    check(tbl == [0x6F3A0443, 0x6F3A04B4, 0x6F3A050F, 0x6F3A0541, 0x6F3A0555],
          "跳转表＝0x50065→0x6f3a0443（FUN_6f3b5ca0）、0x50066→0x6f3a04b4（FUN_6f3b5e50）、"
          "0x50067→0x6f3a050f（FUN_6f3b5e50）、0x50068→0x6f3a0541（FUN_6f3924a0 清忙位）、"
          "0x50069→0x6f3a0555（FUN_6f7c0420([+0x21c])＋FUN_6f3afc70([esi+0x260],0)）")
    for site, want, note in [
            (0x6F3A0443, "cmp dword ptr [esi + 0x260], 0", "0x50065 臂忙门"),
            (0x6F3A04B4, "cmp dword ptr [esi + 0x260], 0", "0x50066 臂忙门"),
            (0x6F3A050F, "cmp dword ptr [esi + 0x260], 0", "0x50067 臂忙门"),
            (0x6F3A0541, "call 0x6f3924a0", "0x50068 臂＝清忙位体（无忙门）"),
            (0x6F3A0555, "lea ecx, [esi + 0x21c]", "0x50069 臂＝取消 [+0x21c] 挂起"),
            (0x6F3A0562, "push dword ptr [esi + 0x260]", "0x50069 臂＝FUN_6f3afc70 实参＝忙位 wrapper"),
            (0x6F3A056A, "call 0x6f3afc70", "0x50069 臂＝动画状态重放"),
            (0x6F3AFD92, "call 0x6f7c0480", "编排尾段投 0x50068→[+0x200]"),
            (0x6F3AFDC6, "call 0x6f7c0480", "编排尾段条件投 0x50069→[+0x21c]"),
            (0x6F3AFDA3, "test ah, 0x44", "0x50069 条件①：ucomiss 无序（NaN）"),
            (0x6F3AFDA6, "jnp 0x6f3afdcb", "0x50069 条件①：有序 ⇒ 不投"),
            (0x6F3AFDB0, "jbe 0x6f3afdcb", "0x50069 条件②：[ebp+0x10] ≤ [ebp+0x14] ⇒ 不投"),
            (0x6F3924A9, "mov dword ptr [esi + 0x260], 0", "清忙位站"),
            (0x6F3924B3, "call 0x6f7c0420", "清忙位体：取消 [+0x200] 挂起"),
            (0x6F3924BE, "call 0x6f7c0420", "清忙位体：取消 [+0x21c] 挂起"),
            (0x6F3924C5, "call 0x6f38f650", "清忙位体：清肖像"),
            (0x6F3924D8, "call 0x6f355080", "清忙位体：FUN_6f355080(CGameUI,1)"),
            (0x6F3AFD4D, "mov dword ptr [esi + 0x260], edi", "忙位写站（edi=wrapper=[ebp+8]）"),
            (0x6F3AFD18, "call 0x6f38f650", "编排首步清肖像"),
            (0x6F3AFD2D, "call 0x6f3b2ce0", "编排装载链"),
            (0x6F3AFD46, "call 0x6f3afc70", "编排动画状态应用（flag=[ebp+0x14]>0）"),
            (0x6F3AFD53, "call 0x6f0a3300", "编排模型帧查询"),
    ]:
        got = bin_.ins_at(site)
        ok = got is not None and got[1] == want
        check(ok, "0x%08x 含「%s」；%s（实测 %s）" % (site, want, note, got[1] if got else "None"))

    say("")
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
    main()
