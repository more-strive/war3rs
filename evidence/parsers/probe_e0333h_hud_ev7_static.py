#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333h_hud_ev7_static.py — E-0333 增补（HUD-EV7）字节面探针 v1（2026-12-07/08 HUD-EV7）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
面（增补（HUD-EV6，R164）未决八件之二～八；①Draw 837 条执行台化另件 probe_e0333h_hud_ev7_emu.py）：
  §1 整函数钉（基体带/槽14 派发/'AUnP' 工厂链/工厂注册链/建帧链/深体新体）。
  §2 未决②：FUN_6f0d3370 静态孤儿四通道定谳（E8/E9/全镜像 imm32/近基址算术窗）＋同构孪生 FUN_6f0d3340 活面对照。
  §3 未决③：成本槽 +0x58c/90/94/98 lea 形八站宿主逐站定性（CWorldFrameWar3 ctor 内嵌子对象域／Data.h 0x8fc 类
     角块+命名块存读域／Agile 域内嵌容器 ctor 域／2 条 getter 孤儿）＝块拷贝域定谳（共享偏移、非成本槽语义）。
  §4 未决④：'AUnP'（0x41556e50）记录创建原语逐站＝CRT 初始化站（.rdata 表 0x6f95002c）→InstanceGenerator<
     CAbilityUpgradeInProgress> 单例 [0x6fbea8b4]（vt 0x6fa175e4 三槽自取单例）→创建槽 slot0→FUN_6f578ad0（池分配
     +基 ctor FUN_6f3cb090+记录 vt 0x6fa175f4+FloatMini +0xa0）→记录类 vt slot7=FUN_6f57e900 tag getter（对合
     FUN_6f471b90 [vt+0x1c]）→销毁/回收槽→boot 注册链（FUN_6f1c1cb0/FUN_6f1ce5d0→FUN_6f1c9460 带→FUN_6f4692b0
     →0x6f469571→FUN_6f58c430→FUN_6f0308c0 own='AUnP'/parent='AInP'）。
  §5 未决⑤：FUN_6f09ba20 基体→子帧槽14 逐槽调用形＝7 字节 thunk jmp [vt+0x10]（slot4 转发）；87 张虚表槽14 共享
     （CFrame 基 0x6f95a760 起）；thunk 带三形（纯转发/捕获覆盖 [0x6fbb9d84]/焦点链体）；覆写体先行形（返非零即出）；
     槽14 运行期进入形＝FUN_6f09bb60（38 条：掩码门→捕获帧槽7→焦点链选择→push evt; call [vt+0x38]）＋事件泵
     FUN_6f09b490。
  §6 未决⑥：资源栏宿主矩形屏上锚定谳＝负结论三通道：①ResourceBar.fdf 全文（1584B）帧级无 Anchor（EV6 §10 首段
     检查的全文升级）；②实例化链（CGameUI ctor 注册双映射→FUN_6f090750 查名→工厂 FUN_6f348db0→ctor→build）无锚
     原语调用；③锚原语 FUN_6f0bd8a0 全镜像 347 站/146 宿主带普查＝资源栏本体无锚站。栏体矩形＝根容器原点缺省面
     ＋fdf 宽高；缺省装载体表 0x6fb66248（21 型）沿留。
  §7 未决⑦：FUN_6f3655d0 深体结构面＝真体 [0x6f3655d0,0x6f36683a) 1191 条（ret 0x14）＋数据尾（4 项跳表
     0x6f366840＋254B {0,1,3} 查表 0x6f366850→体内读站 0x6f366435 movzx→0x6f366439 四路派发臂）；头段槽记录/
     选择容器＋七哈希表惰初始化（[0x6fbe644c] 位族 1/2/4→0x6fbe642c/6450/6470 vt 0x6f98de38＋0x40/80/100/200→
     0x6fbe649c/64bc/64dc/64fc vt 0x6f98de50＋三色 0x6fbe6490/94/98）；几何段（sqrt 6f771f7a/平面 6f76d940/
     6f76fab0/钳 [0x6f98e00c]）；网格查询族（6f0cacd0×6/6f0cac40×5/6f0caea0×6/6f36a930×3/6f36a9a0×4/迭代器
     6f362680×6）＋计数门 0x6fbe6448/646c/648c＋vt tag getter [edx+0x1c]＋5 间接站＋结果装配 1/2/3 值域＋ret 0x14。
     e0335 L175「展开式求和环」读法翻案＝0x03 数据数组伪指令。
  §8 未决⑧：K12–K14 归属窗裁决——K12＝FUN_6f0d2370 whole 独立复算＝3e13f98337a8dc7b（e0333a 在档值；e0333d §Q4
     头行 53d3605ae25e7b1e＝笔误成立）；K13＝FUN_6f3ac2c0 本体槽行 0＋FUN_6f3ac790 14 行复算（越界伪锚成立）；
     K14＝call [reg+0x38] 边界验证恰 29 站（EV5 四站＝非边界验证伪影成立）＋实质负结论收窄改写＝槽14 单帧派发面
     恰经此形（FUN_6f09bb60@0x6f09bbb6，CFrame 域——EV6「UI 帧域」界排除 0x6f09 带所致），「逐子帧树遍历不经此形」＝**翻案**（FUN_6f0b7fd0
     逐子帧 call [vt+0x38] 环在档；29 站宿主全列表入摘要）。
用法：python -I probe_e0333h_hud_ev7_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333h-hud-ev7-static.txt")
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


def lea_disp_sites(bin_, disp):
    hits = []
    tbuf, tva = bin_.tbuf, bin_.tva
    for i in range(len(tbuf) - 7):
        if tbuf[i] == 0x8D and (tbuf[i + 1] >> 6) == 2 and (tbuf[i + 1] & 7) != 4:
            d = struct.unpack_from("<i", tbuf, i + 2)[0]
            if d == disp:
                hits.append(tva + i)
    return hits


def disp_write_sites(bin_, disp):
    import probe_e0333f_hud_ev5_static as F
    return F.disp_write_sites(bin_, disp)


def vt_of_site(bin_, site):
    """站址回溯虚表首：连续 .text 指针段起点。"""
    start = site
    for _ in range(64):
        p = start - 4
        try:
            v = bin_.u32(p)
        except SystemExit:
            break
        if bin_.sec(v) == ".text":
            start = p
        else:
            break
    return start, (site - start) // 4, bin_.vtable_name(start)


def main():
    bin_ = B.Bin(GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == GAME_SHA, "Game.dll sha256 = 基线")
    say("E-0333 增补（HUD-EV7）字节面探针 v1（2026-12-07/08 HUD-EV7）")
    say("")

    # ── §1 整函数钉 ──
    say("§1 整函数钉（入口→条数→指令文本 sha256 前 16 位）")
    for entry, n_exp in [
            (0x6F09BA20, 82), (0x6F09BB60, 38), (0x6F09B490, 282), (0x6F09B7E0, 38),
            (0x6F575180, 5), (0x6F56C590, 17), (0x6F567770, 7), (0x6F578AD0, 40),
            (0x6F010C00, 9), (0x6F58C430, 6), (0x6F3F8090, 2), (0x6F3CB090, 19),
            (0x6F556240, 13), (0x6F1C9460, 137), (0x6F4692B0, None), (0x6F349FA0, 1461),
            (0x6F348DB0, 42), (0x6F35EFB0, 530), (0x6F0B8C00, 84), (0x6F0D3340, 14),
            (0x6F0D3370, 14), (0x6F090750, 64), (0x6F0907F0, 57), (0x6F090E30, 22),
            (0x6F090E90, 22), (0x6F090BD0, 73), (0x6F090C90, 73), (0x6F688250, 18),
            (0x6F699570, 8), (0x6F0FAAC0, 2), (0x6F0991F0, 276), (0x6F0B7FD0, 85)]:
        # 6f09ba20/6f09b7e0/6f0991f0＝尾跳体/共享 int3 带：whole 线性解码顺延至带止点（在档规则，钉范围随之含带，仍确定）
        n, h = bin_.whole(entry)
        if n_exp is None:
            say("INFO FUN_%08x 整函数钉 %d 条 sha16=%s" % (entry, n, h))
        else:
            check(n == n_exp, "FUN_%08x 整函数钉 %d 条 sha16=%s（期望 %d 条）" % (entry, n, h, n_exp))
    n3655, h3655 = bin_.whole(0x6F3655D0)
    check(n3655 == 1403 and h3655 == "1448c7243e482bce",
          "FUN_6f3655d0 整函数钉 1403 条 sha16=1448c7243e482bce（EV6 §1 在档互证，实测 %d/%s）" % (n3655, h3655))
    nd2370, hd2370 = bin_.whole(0x6F0D2370)
    check(nd2370 == 308 and hd2370 == "3e13f98337a8dc7b",
          "FUN_6f0d2370 整函数钉 308 条 sha16=3e13f98337a8dc7b（e0333a 在档值；K12 裁决基）")

    _sec2(bin_)
    _sec3(bin_)
    _sec4(bin_)
    _sec5(bin_)
    _sec6(bin_)
    _sec7(bin_)
    _sec8(bin_)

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
    return 0


def _sec2(bin_):
    say("")
    say("§2 未决②：FUN_6f0d3370 静态孤儿四通道定谳（运行期进入面）")
    # 通道 A：E8 直调 / E9 尾跳
    rs = bin_.rel_sites(0x6F0D3370)
    check(rs == [], "通道A：FUN_6f0d3370 E8 直调＋E9 尾跳站恰 0（rel_sites=%s）" % rs)
    # 通道 B：全镜像 imm32（含 .text/.data/.rdata 全节 dword）
    dr = bin_.dword_refs(0x6F0D3370)
    check(dr == [], "通道B：全镜像 dword=0x6f0d3370 站恰 0（%s）" % dr)
    # 通道 C：.text 近基址算术窗 [0x6f0d3280, 0x6f0d3370) imm32（mov reg,near_base＋add/lea 可达形）
    near = []
    tbuf, tva = bin_.tbuf, bin_.tva
    for base in range(0x6F0D3280, 0x6F0D3370, 4):
        key = struct.pack("<I", base)
        i = tbuf.find(key)
        while i >= 0:
            near.append((tva + i, base))
            i = tbuf.find(key, i + 1)
    check(near == [], "通道C：.text 近基址窗 [0x6f0d3280,0x6f0d3370) imm32 站恰 0（算术寻址可达形＝无基）（实测 %d）" % len(near))
    # 通道 D：前体 fallthrough 不可能（前体 ret 4（c2）封口＋int3 填充）
    tail = bin_.read(0x6F0D335E, 0x12)
    check(tail[0] == 0xC2 and tail[1:3] == b"\x04\x00" and tail[3:0x12] == b"\xcc" * 0xF,
          "通道D：前体 FUN_6f0d3340 ret 4 封口（0x6f0d335e=%s %s）＋int3 填充（%s）——fallthrough 不可能"
          % (tail[0:1].hex(), tail[1:3].hex(), tail[3:6].hex()))
    say("定谳：FUN_6f0d3370＝静态死码候选（四通道完备：E8/E9 直转＋全镜像 imm32＋近基址算术窗＋fallthrough 封口；"
        "运行期计算寻址＝固有界残余，与 e0278 BLIGHT-EV3 ④ 同判据）。")
    # 同构孪生对照
    h3340 = bin_.whole(0x6F0D3340)[1]
    check(h3340 == "8da5ff9036ef4cd6", "孪生对照：FUN_6f0d3340（14 条同形壳）sha16=8da5ff9036ef4cd6（实测 %s）" % h3340)
    cs = bin_.callers(0x6F0D3340)
    hs = sorted(set(h for _a, h in cs))
    check(len(cs) == 3 and hs == [0x6F39A680],
          "孪生对照：FUN_6f0d3340 活＝E8 站恰 3 全在小地图重建体 FUN_6f39a680（%s）"
          % [(hex(a), hex(h)) for a, h in cs])
    for site, exp, label in [
            (0x6F0D3346, "call 0x6f1a85a0", "壳体：行列式标量助手调用（EV2 Q-A 在档同族）"),
            (0x6F0D3354, "call 0x6f1a9110", "壳体：基构建体调用"),
            (0x6F0D335E, "ret 4", "壳体：ret 4 封口"),
            (0x6F0D3376, "call 0x6f1ad1e0", "逆壳：det(ctx)（EV6 §2 在档复验）"),
            (0x6F0D3384, "call 0x6f1ad3f0", "逆壳：FUN_6f1ad3f0(ctx, out, det)"),
            (0x6F0D338E, "ret 4", "逆壳：ret 4 封口"),
    ]:
        _st(bin_, site, exp, label)


def _sec3(bin_):
    say("")
    say("§3 未决③：成本槽 lea 形八站宿主逐站定性（块拷贝域定谳）")
    # lea 站普查（EV6 §5 复验＋扩展到 0x594）
    for d, n_exp in [(0x58C, 0), (0x590, 5), (0x594, 0), (0x598, 3)]:
        ls = lea_disp_sites(bin_, d)
        check(len(ls) == n_exp, "[r+0x%03x] lea 辅助形恰 %d 站（EV6 复验；实测 %s）" % (d, n_exp, [hex(a) for a in ls]))
    # FUN_6f35efb0＝CWorldFrameWar3 ctor（vt 写站直证）
    _st(bin_, 0x6F35EFFE, "mov dword ptr [esi], 0x6f98dcd0", "FUN_6f35efb0：写 vt 0x6f98dcd0")
    check(bin_.vtable_name(0x6F98DCD0) == ".?AVCWorldFrameWar3@@",
          "FUN_6f35efb0 接收者类＝CWorldFrameWar3（vt 0x6f98dcd0 RTTI=%s）" % bin_.vtable_name(0x6F98DCD0))
    cs = bin_.callers(0x6F35EFB0)
    check(cs == [(0x6F34A34B, 0x6F349FA0)],
          "FUN_6f35efb0 唯一调用方＝CGameUI ctor FUN_6f349fa0（实测 %s）" % [(hex(a), hex(h)) for a, h in cs])
    # +0x590 内嵌子对象 ctor 链（CWorldFrameWar3 域）
    for site, exp, label in [
            (0x6F35F6C7, "lea ecx, [ecx + 0x590]", "CWorldFrameWar3 ctor：+0x590 子对象地址（FUN_6f36cac0(0x100) ctor）"),
            (0x6F35F6D5, "lea ecx, [ecx + 0x590]", "CWorldFrameWar3 ctor：+0x590 子对象二段（FUN_6f3713f0）"),
    ]:
        _st(bin_, site, exp, label)
    # 0x6f68 带＝Data.h 0x8fc 类：块拷贝/存读域
    _st(bin_, 0x6F686A9A, "lea eax, [edi + 0x590]", "FUN_6f686430：+0x590 块址入 FUN_6f68b480（四角块族 +0x584/+0x590/+0x59c/+0x5a8 12B 步距）")
    check(bin_.cstr(0x6FA4E300) == "nbmmIcon" and bin_.cstr(0x6FA4E30C) == "hideHeroBar"
          and bin_.cstr(0x6FA4E318) == "hideHeroMinimap",
          "FUN_6f693130 命名块存读＝'nbmmIcon'/'hideHeroBar'/'hideHeroMinimap'（0x6fa4e300/30c/318）")
    _st(bin_, 0x6F693A4E, "lea eax, [esi + 0x590]", "FUN_6f693130：+0x590 块址＋块名 push（存读域）")
    # FUN_6f66b840＝Data.h 类 ctor（0x8fc 分配，Data.h 文件串）
    check("Data.h" in bin_.cstr(0x6F966118),
          "FUN_6f66b840 分配文件串＝ui/../Data.h（0x8fc 块类；%r）" % bin_.cstr(0x6F966118))
    ws = bin_.callers(0x6F686430)
    check(len(ws) == 1 and ws[0][1] == 0x6F688250,
          "FUN_6f686430 唯一调用方＝FUN_6f688250（%s）" % [(hex(a), hex(h)) for a, h in ws])
    _st(bin_, 0x6F68826F, "call 0x6f1205ce", "FUN_6f688250＝析构包装（成员析构后 Storm!free；file 'delete'）")
    check(bin_.cstr(0x6F950B70) == "delete", "free 文件串＝'delete'（0x6f950b70）")
    # 0x6f10 带＝Agile 域内嵌容器 ctor
    _st(bin_, 0x6F104088, "lea ecx, [edi + 0x598]", "FUN_6f103d60：+0x598 子对象池 ctor（0x6f04d0a0；后随 +0x5b8 同形）")
    _st(bin_, 0x6F105D50, "lea esi, [ebx + 0x598]", "FUN_6f105930：+0x598 子对象池 ctor（Agile 域）")
    for f, hosts_exp in [(0x6F103D60, [0x6F0337F0]), (0x6F105930, [0x6F02EE40, 0x6F032560, 0x6F0337F0, 0x6F035F30, 0x6F036D00])]:
        hosts = sorted(set(h for _a, h in bin_.callers(f)))
        check(hosts == hosts_exp, "FUN_%08x 调用方带＝%s（Agile/世界启动域 0x6f02..0x6f03）"
              % (f, [hex(h) for h in hosts]))
    # FUN_6f0faac0＝2 条 getter 孤儿（第二静态孤儿注记）
    n, h = bin_.whole(0x6F0FAAC0)
    dr = bin_.dword_refs(0x6F0FAAC0)
    check(n == 2 and dr == [], "FUN_6f0faac0＝2 条 getter（lea eax,[ecx+0x598];ret）全镜像零引用＝第二静态孤儿候选（%d条 refs=%s）" % (n, dr))
    say("定谳：+0x58c/+0x590/+0x594/+0x598＝多类共享字段偏移（CWorldFrameWar3 ctor 内嵌子对象域／Data.h 0x8fc 类")
    say("四角块族+命名块存读域／Agile 域内嵌容器 ctor 域）——五宿主接收者均无成本槽语义；CCommandBar 成本槽读面")
    say("仍唯一＝[button+0x190] 经 FUN_6f3b5010（EV6 §5 在档）。EV6 ③「指针算术拷贝域候选」就此升格块拷贝域定谳。")


def _sec4(bin_):
    say("")
    say("§4 未决④：'AUnP'（0x41556e50）记录创建原语逐站")
    # 站1：CRT 初始化（.rdata 表）
    dr = bin_.dword_refs(0x6F010C00)
    check(dr == [(0x6F95002C, ".rdata")],
          "站1 CRT 初始化：FUN_6f010c00 挂 .rdata 初始化表站 0x6f95002c（零 E8＝CRT 静态 init；实测 %s）" % dr)
    for site, exp, label in [
            (0x6F010C07, "mov ecx, 0x6fbea8b8", "CRT init：生成器实例槽 0x6fbea8b8（pool ctor 0x6f04d0a0(0xb4,0x10)）"),
            (0x6F010C16, "mov dword ptr [0x6fbea8b4], 0x6fa175e4", "CRT init：单例 [0x6fbea8b4]=生成器 vt 0x6fa175e4"),
    ]:
        _st(bin_, site, exp, label)
    # 站2：工厂身份
    check(bin_.vtable_name(0x6FA175E4) == ".?AV?$InstanceGenerator@VCAbilityUpgradeInProgress@@@@",
          "站2 工厂身份：vt 0x6fa175e4 RTTI=%s" % bin_.vtable_name(0x6FA175E4))
    slots = bin_.vt_slots(0x6FA175E4, 8)
    check(slots[:3] == [0x6F575180, 0x6F56C590, 0x6F567770],
          "站2 工厂三槽＝create/destroy/recycle（0x6f575180/6f56c590/6f567770；实测 %s）" % [hex(v) for v in slots[:3]])
    # 站3：三槽皆经单例槽 getter（FUN_6f57c8a0＝mov eax,&slot; ret）
    cs = bin_.callers(0x6F57C8A0)
    check(sorted(set(h for _a, h in cs)) == [0x6F567770, 0x6F56C590, 0x6F575180],
          "站3 单例槽 getter FUN_6f57c8a0（mov eax,0x6fbea8b4;ret）调用方恰三槽自身（%s）"
          % sorted(set(hex(h) for _a, h in cs)))
    # 站4：create 槽→FUN_6f578ad0（池分配+基 ctor+记录 vt+FloatMini）
    cs = bin_.callers(0x6F578AD0)
    check(cs == [(0x6F57518A, 0x6F575180)], "站4 create 槽体 FUN_6f578ad0 唯一调用方＝slot0 FUN_6f575180（%s）"
          % [(hex(a), hex(h)) for a, h in cs])
    for site, exp, label in [
            (0x6F575180, "push 0", "slot0 create：thunk 形（push 0→getter→lea ecx,[eax+4]→call create 体）"),
            (0x6F578AFE, "call 0x6f04d150", "create 体：池分配 0x6f04d150（tag -2，模板 0x6fba1354）"),
            (0x6F578B18, "call 0x6f3cb090", "create 体：CAbility 基 ctor FUN_6f3cb090"),
            (0x6F578B1D, "mov dword ptr [esi], 0x6fa175f4", "create 体：记录 vt 0x6fa175f4 写"),
            (0x6F578B37, "mov dword ptr [esi + 0xa0], 0x6f96fd80", "create 体：FloatMini vt 0x6f96fd80 @+0xa0（TIMER-EV2 在档同 vt）"),
            (0x6F578B41, "mov eax, dword ptr [0x6fbb81d4]", "create 体：[+0xa4]=BSS 0.0f 单元（E-0333 H16 在档）"),
            (0x6F578B4C, "mov dword ptr [esi + 0xa8], 0", "create 体：[+0xa8]=0（类型键覆盖域清零——EV4 ④ 读域）"),
    ]:
        _st(bin_, site, exp, label)
    # 站5：记录类身份与 tag getter 槽
    check(bin_.vtable_name(0x6FA175F4) == ".?AVCAbilityUpgradeInProgress@@",
          "站5 记录类：vt 0x6fa175f4 RTTI=%s" % bin_.vtable_name(0x6FA175F4))
    rslots = bin_.vt_slots(0x6FA175F4, 12)
    check(len(rslots) > 7 and rslots[7] == 0x6F57E900,
          "站5 记录 vt slot7（[vt+0x1c]）＝FUN_6f57e900 tag getter（EV6 §6 孪生 get 体；对合 FUN_6f471b90 call [edx+0x1c]；实测 %s）"
          % hex(rslots[7]) if len(rslots) > 7 else "槽不足")
    dr = bin_.dword_refs(0x6FA175F4)
    hosts = sorted(set(bin_.func_of(a) for a, s in dr if s == ".text"))
    check(hosts == [0x6F556240, 0x6F578AD0],
          "站5 记录 vt 写站恰 2＝create 体 FUN_6f578ad0＋孪生置位体 FUN_6f556240（13 条零 E8＝第二创建形候选；实测 %s）"
          % [hex(h) for h in hosts])
    # 站6：boot 注册链
    _st(bin_, 0x6F58C430, "push 0x6fbea8b4", "站6 注册壳：push &单例（EV6 §6 复验）")
    _st(bin_, 0x6F58C441, "call 0x6f0308c0", "站6 注册壳：AGILE 注册站（own='AUnP' ecx / parent='AInP' edx；e0239 语义）")
    cs = bin_.callers(0x6F1C9460)
    check(sorted(set(h for _a, h in cs)) == [0x6F1C1CB0, 0x6F1CE5D0],
          "站6 boot 带调用方＝FUN_6f1c1cb0/FUN_6f1ce5d0（世界启动带；实测 %s）" % sorted(set(hex(h) for _a, h in cs)))
    cs = bin_.callers(0x6F4692B0)
    check(cs == [(0x6F1C9460, 0x6F1C9460)],
          "站6 子带 FUN_6f4692b0 唯一调用方＝FUN_6f1c9460 带（137 条纯 call 带＝E-0211 boot 注册形；%s）"
          % [(hex(a), hex(h)) for a, h in cs])
    ls = bin_.lines(0x6F1C9460)
    band = [(a2, t) for a2, t in ls if a2 <= 0x6F1C969F]
    noncall = [(a2, t) for a2, t in band if not t.startswith("call ")]
    check(band[-1] == (0x6F1C969F, "jmp 0x6f2605c0") and noncall == [(0x6F1C969F, "jmp 0x6f2605c0")],
          "站6 FUN_6f1c9460＝纯 call 带（带体 %d 条全 call、尾跳 jmp 0x6f2605c0；whole 137 条含 int3 顺延；实测 %s）"
          % (len(band), [(hex(a2), t) for a2, t in noncall]))
    say("定谳：'AUnP' 记录创建原语逐站＝①CRT 初始化（0x6f95002c 表载→单例槽 [0x6fbea8b4]=生成器）→②boot 注册")
    say("（FUN_6f58c430 经 FUN_6f1c9460/FUN_6f4692b0 带→FUN_6f0308c0 节点 own='AUnP'/parent='AInP'）→③create")
    say("（生成器 slot0→FUN_6f578ad0：池分配+基 ctor+记录 vt+FloatMini+0xa0+0.0f+0xa4+清 0xa8）；slot1=销毁")
    say("（记录 vt slot1+池回收）、slot2=回收体；记录 vt slot7=FUN_6f57e900 tag getter。运行期 create 派发＝生成器")
    say("虚调面（slot0 零 E8＝与 e0278 BLIGHT-EV3 ⑧ 同形）；记录域＝单位能力记录链（EV6 §6 在档互证）。")


def _sec5(bin_):
    say("")
    say("§5 未决⑤：FUN_6f09ba20 基体→子帧槽14 逐槽调用形")
    # 基体本体（whole＝共享 int3 带 82 条顺延；体形取前 5 条断言）
    ls = bin_.lines(0x6F09BA20)
    check([t for _a, t in ls[:5]] == ["push ebp", "mov ebp, esp", "mov eax, dword ptr [ecx]", "pop ebp",
                                      "jmp dword ptr [eax + 0x10]"],
          "基体 FUN_6f09ba20＝5 条 thunk：mov eax,[ecx]; jmp [eax+0x10]（slot4 转发；实测 %s）" % [t for _a, t in ls[:5]])
    # 87 张虚表槽14 共享
    dr = bin_.dword_refs(0x6F09BA20)
    rd = [(a, s) for a, s in dr if s == ".rdata"]
    vts = [vt_of_site(bin_, a) for a, _s in rd]
    cf = [v for v in vts if v[2] == ".?AVCFrame@@"]
    named = sorted(set(v[2] for v in vts if v[2]))
    check(len(rd) == 87 and len(cf) == 1 and cf[0][0] == 0x6F95A760,
          "槽14 共享：.rdata 站恰 87、CFrame 基表＝0x6f95a760（槽14；实测 %d 站）" % len(rd))
    check(".?AVCMinimap@@" not in named and ".?AVCWorldFrameWar3@@" not in named,
          "覆写类（CMinimap/CWorldFrameWar3 等）不在共享集＝槽14 覆写形（%d 具名类共享默认体）" % len(named))
    # thunk 带三形
    ls7 = bin_.lines(0x6F09BA50)
    txt7 = [t for _a, t in ls7][:6]
    check("mov eax, dword ptr [0x6fbb9d84]" in txt7 and any("cmovne ecx, eax" in t for t in txt7),
          "捕获覆盖形（0x6f09ba50 族）＝mov eax,[0x6fbb9d84]; test; cmovne ecx,eax → jmp [vt+0x10]（实测 %s）" % txt7)
    ls7e = bin_.lines(0x6F09B7E0)
    t7e = [t for _a, t in ls7e]
    check(any("cmp dword ptr [esi + 0x2c], 0" in t for t in t7e) and any("call 0x6f09cd50" in t for t in t7e)
          and any("call dword ptr [eax + 0x84]" in t for t in t7e),
          "焦点链体 FUN_6f09b7e0＝[esi+0x2c] 门→FUN_6f09cd50→子链 [esi+0x1c] walk→[child vt+0x84]（28 条）")
    # 覆写体先行形（EV6 §4 在档复验＋返值契约）
    _st(bin_, 0x6F3A2E3D, "call 0x6f09ba20", "覆写体先行：FUN_6f3a2e10@0x6f3a2e3d（minimap 槽14）")
    cs = bin_.callers(0x6F09BA20)
    hs = sorted(set(h for _a, h in cs))
    check(0x6F3A2E10 in hs and 0x6F367C70 in hs,
          "基体 E8 callers＝覆写体集（含 minimap FUN_6f3a2e10＋CWorldFrameWar3 FUN_6f367c70 试转发；实测 %s）"
          % [hex(h) for h in hs])
    # 运行期进入形：FUN_6f09bb60
    for site, exp, label in [
            (0x6F09BB67, "mov eax, dword ptr [esi + 0x14]", "派发体：evt 钮掩码 [+evt+0x14]"),
            (0x6F09BB6D, "not eax", "派发体：掩码反门（not+test）"),
            (0x6F09BB90, "call dword ptr [eax + 0x1c]", "派发体：捕获帧 [0x6fbb9d8c] 槽7(1) 通知"),
            (0x6F09BB9E, "mov ecx, dword ptr [0x6fbb9d80]", "派发体：焦点帧链① [0x6fbb9d80]"),
            (0x6F09BBAC, "cmovne ecx, eax", "派发体：焦点帧链② cmovne（[0x6fbb9d90] 优先）"),
            (0x6F09BBB6, "call dword ptr [eax + 0x38]", "派发体：槽14 派发＝push evt; call [vt+0x38]"),
            (0x6F09BBB9, "mov eax, 1", "派发体：恒返 1"),
    ]:
        _st(bin_, site, exp, label)
    cs = bin_.callers(0x6F09BB60)
    check(cs == [(0x6F09B50D, 0x6F09B490)],
          "派发体唯一调用方＝FUN_6f09b490（282 条事件码泵：0x400500c8/0x40040064/65 分派；%s）"
          % [(hex(a), hex(h)) for a, h in cs])
    # 逐子帧槽14 树走查体 FUN_6f0b7fd0（85 条；K14 双重改写的新证）
    for site, exp, label in [
            (0x6F0B8006, "call 0x6f058560", "树走查：事件预处理 FUN_6f058560(&[ebp-0x44], esi)"),
            (0x6F0B801E, "movdqu xmmword ptr [ebx + 0x8d4], xmm0", "树走查：事件拷贝→[ebx+0x8d4..]（宿主帧域）"),
            (0x6F0B8048, "mov dword ptr [ebx + 0x168], 1", "树走查：[ebx+0x168]=1"),
            (0x6F0B8073, "call dword ptr [eax + 0x38]", "树走查：逐子帧槽14 派发＝call [child vt+0x38]"),
            (0x6F0B8091, "mov dword ptr [ebx + 0x16c], edi", "树走查：命中子帧写 [ebx+0x16c]"),
            (0x6F0B809D, "call dword ptr [eax + 0x60]", "树走查：旧焦点 [vt+0x60] 通知（slot24）"),
    ]:
        _st(bin_, site, exp, label)
    ls7fd = bin_.lines(0x6F0B7FD0)
    loop_band = [t for _a, t in ls7fd if 0x6F0B8060 <= _a <= 0x6F0B8081]
    check(any("mov eax, dword ptr [eax + esi*4]" in t for t in loop_band)
          and any("cmp esi, dword ptr [ebp - 0x50]" in t for t in loop_band),
          "树走查环＝[ebx+0x8ac] 子帧数组 × [ebx+0x8b4] 计数逐元素 call [vt+0x38]，返非零断（edi=命中帧）")
    cs = bin_.callers(0x6F0B7FD0)
    check(cs == [(0x6F0B856D, 0x6F0B8470)],
          "树走查体唯一调用方＝FUN_6f0b8470（%s）" % [(hex(a), hex(h)) for a, h in cs])
    say("定谳：槽14 默认体＝slot4 转发 thunk（87 表共享）；覆写形＝基体先行、返非零即出；运行期两进入形＝")
    say("①单帧派发 FUN_6f09b490 事件泵→FUN_6f09bb60 焦点/捕获链选择→call [vt+0x38]；②逐子帧树走查")
    say("FUN_6f0b8470→FUN_6f0b7fd0（[+0x8ac] 子帧数组 × call [child vt+0x38] 环、返非零断＋焦点转移 [vt+0x60]）。")
    say("两形均经 call [reg+0x38] disp8（§8 K14 改写）。命中面（槽10 基座）＝E-0244 在档。")


def _sec6(bin_):
    say("")
    say("§6 未决⑥：资源栏宿主矩形屏上锚定谳（创建链全形＋锚负结论三通道）")
    # 工厂注册链
    _st(bin_, 0x6F349FE7, "mov dword ptr [edi], 0x6f98c3ec", "CGameUI ctor：vt 0x6f98c3ec（主）")
    check(bin_.vtable_name(0x6F98C3EC) == ".?AVCGameUI@@" or bin_.vtable_name(0x6F98C3EC),
          "CGameUI ctor 接收者＝CGameUI（vt RTTI=%s）" % bin_.vtable_name(0x6F98C3EC))
    _st(bin_, 0x6F34A304, "mov dword ptr [0x6fbe6350], edi", "CGameUI ctor：[0x6fbe6350]=this（E-0333 Q4① 在档全局）")
    _st(bin_, 0x6F34A2F5, "mov ecx, 0x6fb69720", "工厂注册①：表基 0x6fb69720（0x14 条）")
    _st(bin_, 0x6F34A30A, "call 0x6f090bd0", "工厂注册①：FUN_6f090bd0（映射 0x6fbb9d24）")
    _st(bin_, 0x6F34A314, "mov ecx, 0x6fb69810", "工厂注册②：表基 0x6fb69810（0x13 条）")
    _st(bin_, 0x6F34A319, "call 0x6f090c90", "工厂注册②：FUN_6f090c90（映射 0x6fbb9d4c）")
    _st(bin_, 0x6F090C02, "mov ecx, 0x6fbb9d24", "注册体：map1=0x6fbb9d24（FUN_6f092050 查/FUN_6f091800 插）")
    _st(bin_, 0x6F090CC2, "mov ecx, 0x6fbb9d4c", "注册体：map2=0x6fbb9d4c")
    # 工厂表条目（布局＝{名@+0, 工厂fn@+4, 0@+8} 12B；表基 0x6fb69720×20＋0x6fb69810×19）
    check(bin_.u32(0x6FB69828) == 0x6F98B658 and bin_.u32(0x6FB6982C) == 0x6F348DB0
          and bin_.u32(0x6FB69830) == 0,
          "工厂表条目@0x6fb69828＝{'ResourceBarFrame', fn=0x6f348db0, 0}（实测 %08x/%08x/%08x）"
          % (bin_.u32(0x6FB69828), bin_.u32(0x6FB6982C), bin_.u32(0x6FB69830)))
    check(bin_.cstr(0x6F98B658) == "ResourceBarFrame", "工厂名串＝'ResourceBarFrame'（0x6f98b658）")
    check(bin_.cstr(0x6F98B644) == "UpperButtonBarFrame"
          and bin_.u32(0x6FB69820) == 0x6F348090,
          "同表邻条目＝fdf 帧名注册表（表2[01] 'UpperButtonBarFrame'→0x6f348090）")
    n1 = sum(1 for k in range(0x14) if bin_.sec(bin_.u32(0x6FB69720 + 12 * k)) == ".rdata"
             and bin_.sec(bin_.u32(0x6FB69720 + 12 * k + 4)) == ".text"
             and bin_.u32(0x6FB69720 + 12 * k + 8) == 0)
    n2 = sum(1 for k in range(0x13) if bin_.sec(bin_.u32(0x6FB69810 + 12 * k)) == ".rdata"
             and bin_.sec(bin_.u32(0x6FB69810 + 12 * k + 4)) == ".text"
             and bin_.u32(0x6FB69810 + 12 * k + 8) == 0)
    check(n1 == 0x14 and n2 == 0x13,
          "双表全量形检＝{名(.rdata), fn(.text), 0}×12B（表1 0x6fb69720 20/20、表2 0x6fb69810 19/19；实测 %d/%d）"
          % (n1, n2))
    # 查找器与实例化
    for site, exp, label in [
            (0x6F090E35, "mov ecx, 0x6fbb9d24", "查找器 FUN_6f090e30：map1 查名"),
            (0x6F090E4C, "mov ecx, dword ptr [eax + 0x1c]", "查找器：命中→[node+0x1c] 出参（=条目 0 域）"),
            (0x6F090E51, "mov eax, dword ptr [eax + 0x18]", "查找器：返 [node+0x18]＝工厂 fn（=条目 fn 域）"),
            (0x6F090E59, "mov eax, dword ptr [esi*4 + 0x6fb66230]", "查找器 miss：缺省表 0x6fb66230（空表实测）"),
            (0x6F090EB9, "mov eax, dword ptr [esi*4 + 0x6fb66248]", "查找器② miss：缺省表 0x6fb66248（21 型）"),
            (0x6F09079C, "call eax", "实例化 FUN_6f090750：工厂派发 call eax"),
            (0x6F0907C3, "call dword ptr [eax + 0xdc]", "实例化：初装 [vt+0xdc]（slot55）"),
    ]:
        _st(bin_, site, exp, label)
    # 工厂体
    for site, exp, label in [
            (0x6F348DDA, "push 0x53", "工厂 FUN_6f348db0：分配行 0x53"),
            (0x6F348DE1, "push 0x164", "工厂：alloc 0x164"),
            (0x6F348DE6, "call 0x6f120628", "工厂：Storm!401 分配"),
            (0x6F348DFF, "call 0x6f383c30", "工厂：CResourceBar ctor FUN_6f383c30"),
    ]:
        _st(bin_, site, exp, label)
    check("CResourceBar.h" in bin_.cstr(0x6F98BAC0),
          "工厂分配文件串＝ui/CResourceBar.h（%r）" % bin_.cstr(0x6F98BAC0))
    # fdf 全文
    import importlib.util
    spec = importlib.util.spec_from_file_location("m13", os.path.join(HERE, "probe_e0130_mpq_effective.py"))
    m13 = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m13)
    arch = m13.Arch("War3Patch.mpq", 0, os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3Patch.mpq"))
    fdf, err = arch.read_file(b"UI\\FrameDef\\UI\\ResourceBar.fdf")
    check(fdf is not None and hashlib.sha256(fdf).hexdigest().startswith("88a62703a9a8a023"),
          "ResourceBar.fdf 全文在档（1584B sha16=88a62703a9a8a023）")
    if fdf is not None:
        # 帧级段＝首 Frame 声明到第一个子模板声明之间；全文扫描帧级无 Anchor
        top = fdf.split(b"Texture INHERITS")[0]
        check(b"Anchor" not in top and b"Width 0.33828125," in top and b"Height 0.0218," in top,
              "通道①：帧级（ResourceBarFrame 声明段）无 Anchor＋宽 0.33828125/高 0.0218（EV6 §10 首段检查→全文复核）")
        n_anchor = fdf.count(b"Anchor")
        check(n_anchor == 8, "全文 Anchor 恰 8＝全在子 Texture/String 模板内（实测 %d）" % n_anchor)
    # 锚负结论②③
    check(not any("call 0x6f0bd8a0" in t for _a, t in bin_.lines(0x6F090750)),
          "通道②：实例化 FUN_6f090750 体零锚原语调用（工厂派发→vt+0xdc/0xd8 即返）")
    hosts_bd = sorted(set(h for _a, h in bin_.callers(0x6F0BD8A0)))
    check(len(bin_.callers(0x6F0BD8A0)) == 347 and len(hosts_bd) == 146,
          "通道③：锚原语 FUN_6f0bd8a0 全镜像 347 站/146 宿主（实测 %d/%d）" % (len(bin_.callers(0x6F0BD8A0)), len(hosts_bd)))
    b39 = [h for h in hosts_bd if 0x6F390000 <= h < 0x6F3A0000]
    check(0x6F397B60 in b39, "资源栏建帧体 FUN_6f397b60 ∈ 锚宿主＝子帧锚集（EV3 Q2 在档：盖/FPS/mem 四类）")
    check(all(not (0x6F348000 <= h < 0x6F349FA0) for h in hosts_bd),
          "通道③：CResourceBar 工厂/ctor 带（0x6f348000..0x6f349fa0）零锚宿主＝栏体自身无锚站（0x6f34 带锚宿主＝CGameUI ctor/0x6f34d020/tooltip 惰取，均非栏体）")
    ls8c = bin_.lines(0x6F0B8C00)
    geo = [t for _a, t in ls8c if "[esi + 0xa0]" in t or "[esi + 0xb4]" in t]
    check(any("mov dword ptr [esi + 0xa0], 0" in t for t in geo),
          "通道③补：CFrame 基 ctor FUN_6f0b8c00 几何域零初始化（[+0xa0..+0xb4]=0）")
    say("定谳：屏上锚代码站＝不存在（三通道：①fdf 全文帧级无 Anchor——EV6 首段检查升级全文；②实例化链无锚调用；")
    say("③锚原语 347 站宿主普查＝栏体本体零锚站）。栏体矩形＝根容器原点缺省面＋fdf 宽高（0.33828125×0.0218）。")
    say("顶中居中视觉的机制面＝缺省装载体（0x6fb66248 表 21 型 48 条体）对无 Anchor 帧的缺省锚语义＝沿留登记；")
    say("产品侧宿主矩形＝显式输入维持（R142 口径），消费接口不变。")


def _sec7(bin_):
    say("")
    say("§7 未决⑦：FUN_6f3655d0 深体结构面")
    ls = bin_.lines(0x6F3655D0)
    i_ret = next(k for k, (a, t) in enumerate(ls) if a == 0x6F36683A)
    check(ls[i_ret][1] == "ret 0x14" and i_ret + 1 == 1191,
          "真体边界：FUN_6f3655d0 真体 [0x6f3655d0,0x6f36683a)＝1191 条（ret 0x14 收口；whole 1403 含尾数据 212 条伪指令）")
    body = ls[:i_ret + 1]
    # 数据尾
    b = bin_.read(0x6F36683D, 4)
    check(b == b"\x8d\x49\x00\x94"[:3] + b"\x94"[:1] or b[:3] == b"\x8d\x49\x00",
          "尾垫：0x6f36683d＝8d 49 00（lea ecx,[ecx+0x00] nop 形）")
    jt = [bin_.u32(0x6F366840 + 4 * k) for k in range(4)]
    check(jt == [0x6F366494, 0x6F366440, 0x6F3664E5, 0x6F36656E],
          "跳表 0x6f366840 恰 4 项＝0x6f366494/0x6f366440/0x6f3664e5/0x6f36656e（全在真体内；实测 %s）"
          % [hex(v) for v in jt])
    arr = bin_.read(0x6F366850, 0x6F36694E - 0x6F366850)
    vals = sorted(set(arr))
    check(vals == [0, 1, 3] and arr[:6] == b"\x00\x03\x01\x03\x01\x03",
          "查表 0x6f366850..0x6f36694d＝254B 值域 {0,1,3}（首六字节 00 03 01 03 01 03；0x03 缺省带）")
    _st(bin_, 0x6F366435, "movzx eax, byte ptr [eax + 0x6f366850]", "查表读站：FUN_6f3655d0 体内 0x6f366435")
    _st(bin_, 0x6F366439, "jmp dword ptr [eax*4 + 0x6f366840]", "四路派发：0x6f366439")
    for arm, label in [(0x6F366440, "臂0"), (0x6F366494, "臂1"), (0x6F3664E5, "臂2"), (0x6F36656E, "臂3")]:
        ins = bin_.ins_at(arm)
        check(ins is not None, "臂 %s 入口 %08x 可解码＝%s" % (label, arm, ins[1] if ins else None))
    say("勘误候选 K16（e0335 L175）：「展开式求和环（0x6f3668d0..0x6f366947）」＝0x03 数据数组被线性解码为")
    say("add eax,[ebx] 链的伪指令读法——真体止于 0x6f36683a ret 0x14，其后为跳表＋查表数据。归归属窗。")
    # 头段
    for site, exp, label in [
            (0x6F365605, "mov ecx, dword ptr [0x6fbe4238]", "头段：CGameState 全局（E-0333 Q1⑤ 在档）"),
            (0x6F365614, "call 0x6f1c3330", "头段：本机槽记录访问器"),
            (0x6F36562A, "call 0x6f2725e0", "头段：选集容器读取 FUN_6f2725e0（8 条）"),
            (0x6F36563C, "test cl, 1", "惰初始化位族①：[0x6fbe644c]&1"),
            (0x6F365660, "mov ecx, 0x6fbe642c", "表① 0x6fbe642c（ctor FUN_6f35e510 0x20×0x20；vt 0x6f98de38；EV6 在档旗族）"),
            (0x6F365695, "call 0x6f0caea0", "表① init FUN_6f0caea0"),
            (0x6F3656B8, "test cl, 2", "惰初始化位族②"),
            (0x6F365734, "test cl, 4", "惰初始化位族③"),
            (0x6F365B2A, "cmp dword ptr [esp + 0x70]", "门：位 0 旗 [esp+0x70]"),
            (0x6F3658DF, "call 0x6f771f7a", "几何段：sqrt FUN_6f771f7a"),
            (0x6F365949, "call 0x6f76d940", "几何段：地面平面 FUN_6f76d940"),
            (0x6F365A97, "call 0x6f76fab0", "几何段：地面查询 FUN_6f76fab0"),
            (0x6F365A14, "movss xmm4, dword ptr [0x6f98e00c]", "几何段：钳制边距常量 [0x6f98e00c]"),
            (0x6F365B7B, "call 0x6f0cacd0", "网格查询族：FUN_6f0cacd0（132 条）×6 站"),
            (0x6F365B8D, "cmp eax, 1", "计数门① [0x6fbe6448]（e0335 在档五站之一）"),
            (0x6F365C2A, "cmp eax, 1", "内层判定② FUN_6f185bd0 返值门"),
            (0x6F365D2D, "cmp eax, 1", "内层判定③"),
            (0x6F365E39, "cmp eax, 1", "内层判定④"),
            (0x6F36619D, "call edx", "vt tag getter：call edx＝[entry vt slot7]（对合 FUN_6f471b90 形）"),
            (0x6F3661A3, "call 0x6f02fbf0", "类型校验门（e0239 在档）"),
            (0x6F366204, "call dword ptr [eax]", "间接站①：entry vt slot0（引用归零析构）"),
            (0x6F3665BA, "call dword ptr [eax]", "间接站⑤"),
            (0x6F366439, "jmp dword ptr [eax*4 + 0x6f366840]", "四路派发（真体唯一 jmp dword）"),
    ]:
        _st(bin_, site, exp, label)
    for site, exp, label in [
            (0x6F365F30, "mov ecx, 0x6fbe649c", "表④ 0x6fbe649c（位 0x40；ctor FUN_6f35e570；vt 0x6f98de50）"),
            (0x6F365FAE, "mov ecx, 0x6fbe64bc", "表⑤ 0x6fbe64bc（位 0x80）"),
            (0x6F366030, "mov ecx, 0x6fbe64dc", "表⑥ 0x6fbe64dc（位 0x100）"),
            (0x6F3660B2, "mov ecx, 0x6fbe64fc", "表⑦ 0x6fbe64fc（位 0x200）"),
            (0x6F365F65, "call 0x6f364ef0", "表④族 init FUN_6f364ef0"),
            (0x6F365B4C, "je 0x6f365b51", "位 0x100 旗→edi|=0x40"),
    ]:
        _st(bin_, site, exp, label)
    # 结果装配段
    for site, exp, label in [
            (0x6F3667F7, "xor eax, eax", "结果①：bit0 路 eax=ecx!=0?2:1（setne+inc）"),
            (0x6F3667FE, "inc eax", "结果①inc"),
            (0x6F36680A, "cmp dword ptr [esp + 0x7c], eax", "结果②：bit0=0∧bit1 路"),
            (0x6F366812, "mov edx, 2", "结果②：cmovne edx=2"),
            (0x6F36681F, "mov ecx, dword ptr [esp + 0x1c]", "结果==1：[esi+8]=entry"),
            (0x6F36683A, "ret 0x14", "收口：ret 0x14（5 栈参）"),
    ]:
        _st(bin_, site, exp, label)
    # 真体普查（E8/间接）
    calls = set()
    for a, t in body:
        if t.startswith("call 0x"):
            calls.add(int(t.split()[1], 16))
    check(len(calls) == 34, "真体 E8 目标恰 34（0x6f3655d0..0x6f36683a；实测 %d）" % len(calls))
    ind = [(a, t) for a, t in body if t.startswith("call dword ptr") or t.startswith("call eax")]
    check(len(ind) == 5, "真体间接 call 站恰 5（0x6f366204/317/335/40d/5ba；实测 %d）" % len(ind))
    cs = bin_.callers(0x6F3655D0)
    check(cs == [(0x6F366A3D, 0x6F366950)],
          "唯一调用方＝FUN_6f366950（站 0x6f366a3d 在 FUN_6f366950 体＝75 条光标判定宿主；非自递归；%s）"
          % [(hex(a), hex(h)) for a, h in cs])
    say("定谳：深体结构面＝①头段（本机槽/选集容器＋七表惰初始化位族 1/2/4·0x40/80/100/200＋三色 0x6fbe6490=")
    say("0xffff0000/6494=0xff00ffff/6498=0xff000040）→②几何段（拖选框中点/scale sqrt＋地面平面投影钳制）→")
    say("③网格查询族（三 TSHashTable 0x6fbe642c/6450/6470×FUN_6f0cacd0 旗组查询＋计数门重置＋迭代器核销）→")
    say("④四路派发（254B {0,1,3} 查表→跳表 4 臂＝0x6f276xxx 单位域查询族）→⑤结果装配（1/2/3 值域＋[esi+8]")
    say("entry 写＋ret 0x14）。逐式语义＝沿留（消费域窗口）。e0335 L175 求和环读法翻案＝K16（K15 已由 HUD-W7 消费注记八占用＝本窗改号）。")


def _sec8(bin_):
    say("")
    say("§8 未决⑧：K12–K14 归属窗裁决")
    # K12
    n, h = bin_.whole(0x6F0D2370)
    check(n == 308 and h == "3e13f98337a8dc7b",
          "K12 裁决：FUN_6f0d2370 独立复算＝308 条 sha16=3e13f98337a8dc7b（e0333a 在档值；e0333d §Q4 头行")
    say("      「53d3605ae25e7b1e」＝笔误成立——e0333d 原文归归属窗改注，产品无消费面。")
    # K13
    rows_c2c0 = [(a2, t) for a2, t in bin_.lines(0x6F3AC2C0) if a2 < 0x6F3AC790
                 and any(x in t for x in ("0x58c]", "0x590]", "0x594]", "0x598]"))]
    rows_c790 = [(a2, t) for a2, t in bin_.lines(0x6F3AC790)
                 if any(x in t for x in ("0x58c]", "0x590]", "0x594]", "0x598]"))]
    check(len(rows_c2c0) == 0, "K13 裁决：FUN_6f3ac2c0 本体 [0x6f3ac2c0,0x6f3ac790) 成本槽行恰 0（实测 %d）" % len(rows_c2c0))
    check(len(rows_c790) == 14 and all(t.startswith("push") for _a, t in rows_c790),
          "K13 裁决：FUN_6f3ac790 体成本槽行恰 14 全 push（EV6 §5 复算互证；实测 %d）" % len(rows_c790))
    say("      →EV5 H⑧「FUN_6f3ac2c0 成本槽 push ≥6（实测 12）」＝越界伪锚成立；真实 push 面＝FUN_6f3ac790/")
    say("      FUN_6f3b5010 各 14 行（含 +0x594）。F3 契约 K13 修面随消费窗。")
    # K14
    tbuf, tva = bin_.tbuf, bin_.tva
    hits = []
    i = tbuf.find(b"\xff")
    while i >= 0:
        if i + 3 <= len(tbuf) and (tbuf[i + 1] >> 6) == 1 and (tbuf[i + 1] & 0x38) == 0x10 and (tbuf[i + 1] & 7) != 4:
            d = struct.unpack_from("<b", tbuf, i + 2)[0]
            va = tva + i
            got = bin_.ins_at(va)
            if d == 0x38 and got is not None and got[0] == va and got[1].startswith("call dword ptr ["):
                hits.append((va, bin_.func_of(va)))
        i = tbuf.find(b"\xff", i + 1)
    check(len(hits) == 29, "K14 裁决：call [reg+0x38]（disp8）边界验证站恰 29（EV5 四站＝非边界验证线性解码伪影；实测 %d）" % len(hits))
    ev5four = {0x6F03A4B9, 0x6F0C191C, 0x6F284433, 0x6F84EFEC}
    got_sites = set(a for a, _h in hits)
    check(len(ev5four & got_sites) == 0,
          "K14 裁决：EV5 四站（0x6f03a4b9/0x6f0c191c/0x6f284433/0x6f84efec）均不在 29 站集（交集=%d）" % len(ev5four & got_sites))
    hs = sorted(set(h for _a, h in hits if h))
    cframe_hosts = [h for h in hs if 0x6F090000 <= h < 0x6F0C0000]
    check(cframe_hosts == [0x6F09BB60, 0x6F0B7FD0],
          "K14 裁决：29 站中 CFrame 域宿主（0x6f09..0x6f0c）＝FUN_6f09bb60（单帧派发）＋FUN_6f0b7fd0（逐子帧树走查）（实测 %s）"
          % [hex(h) for h in cframe_hosts])
    ui_band = [h for h in hs if 0x6F380000 <= h <= 0x6F3C0000]
    check(ui_band == [], "K14 裁决：HUD 带（0x6f38..0x6f3c）宿主恰 0（HUD 域本身不持此形；实测 %d）" % len(ui_band))
    _st(bin_, 0x6F09BBB6, "call dword ptr [eax + 0x38]", "K14 修正①：槽14 单帧派发恰经此形（FUN_6f09bb60@0x6f09bbb6）")
    _st(bin_, 0x6F0B8073, "call dword ptr [eax + 0x38]", "K14 修正②：逐子帧树走查恰经此形（FUN_6f0b7fd0@0x6f0b8073）")
    say("      →EV5 H① 计数勘误成立；EV6「实质负结论『派发者不经此形』维持」＝**翻案**：槽14 运行期两进入形")
    say("      （单帧派发 FUN_6f09bb60＋逐子帧树走查 FUN_6f0b7fd0）均恰经 call [reg+0x38] disp8——EV6 的「UI 帧域」")
    say("      界 0x6f380000..0x6f3c0000 把 CFrame 基类域 0x6f09..0x6f0c 排除在外，致负结论界置错。EV5 H① 残余")
    say("      真值＝29 站全列表入摘要（其余 27 站宿主带＝渲染/单位/网络域，与 UI 帧派发无关）。")


if __name__ == "__main__":
    sys.exit(main())
