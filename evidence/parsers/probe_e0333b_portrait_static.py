#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333b_portrait_static.py — E-0333 增补（HUD-EV2 Q-B）肖像链路/解析域/五站/选择→脏链/图标 Update 字节面探针 v1（2026-12-05 HUD-EV2）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe、零 crates\\。
Bin 复用 probe_e0333_hudres_static。覆盖（E-0333 未决⑤）：
  'lga+' 句柄域 FUN_6f037350（池 [0x6fbe40a8]；条目 +0x18＝标签槽；对象自身 +0xc 标签——E-0333 SetUnit 检查）、
  单位状态域归属（[u+0x20] 位域＝IsUnitHidden &1（E-0259④）域；[u+0x5c]&0x100＝E-0259 抑制门③同域）、
  相机通道回调 FUN_6f3a7760（通道 6＝FUN_6f18ead0(obj,6)）／FUN_6f3a77b0（通道 5＝变体查询→FUN_6f18ead0(obj,5)）、
  信息面板分派 FUN_6f3ad030（E8 恰 1 站＝FUN_6f3a9d20；五处 FUN_6f3b1220 调用＝Detail 索引 5/6/3/2/1）、
  选择→脏链（FUN_6f354fc0 30 站源清单→FUN_6f352bf0 零 E8（轮询消费）→FUN_6f34e780 两站）、
  图标 Update（FUN_6f399720／6f3997c0 各 3 站：FUN_6f39a510／FUN_6f3ac790／FUN_6f3b5010）、
  'DisplayEnemyInventory' Misc 键与 [world+0x334] 门（FUN_6f3ad030 内）。
用法：python -I probe_e0333b_portrait_static.py [--write | --check]
"""
import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333b-portrait-static.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import probe_e0333_hudres_static as B  # noqa: E402

SHA_GAME = B.GAME_SHA
F_LOAD = 0x6F3B2CE0
F_RESOLVE = 0x6F037350
F_DISPATCH = 0x6F3AD030
F_DIRTY_SET = 0x6F354FC0
F_DIRTY_POLL = 0x6F352BF0
F_PORTRAIT_SCHED = 0x6F34E780
F_ICON_A, F_ICON_B = 0x6F399720, 0x6F3997C0
F_CAMCB6, F_CAMCB5 = 0x6F3A7760, 0x6F3A77B0
F_DETAIL_SWITCH = 0x6F3B1220
P_POOL = 0x6FBE40A8

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what)
    return ok


def main():
    bin_ = B.Bin(B.GAME)
    bin_.build_entries()
    check(hashlib.sha256(bin_.data).hexdigest() == SHA_GAME, "Game.dll sha256 = 基线")

    say("E-0333 增补（HUD-EV2 Q-B）肖像链路/解析域/五站/选择→脏链/图标 Update 字节面探针 v1（2026-12-05 HUD-EV2）")
    say("")
    say("§1 整函数钉")
    for entry, n_exp, h_exp in [
            (F_LOAD, 39, "fea0fdfe57de84fe"), (F_RESOLVE, 47, "364201929ce2e2a3"),
            (F_DISPATCH, 366, "255f66493abd2004"), (F_DIRTY_SET, 7, "4ebf2ff0b32940d4"),
            (F_CAMCB6, 29, "ef4c174bbeee099e"), (F_CAMCB5, 70, "a1baa77ae20d28f7"),
            (0x6F3A7880, 15, "9497875a199d031c")]:
        n, h = bin_.whole(entry)
        check(n == n_exp and h == h_exp, "FUN_%08x：%d 条 %s" % (entry, n, h))
    say("")
    say("§2 逐地址引证")
    LINES = [
        (0x6F3B2CF2, "call 0x6f1850d0", "装载链①：FUN_6f1850d0(1)→临时模型容器"),
        (0x6F3B2D05, "call 0x6f35a2f0", "装载链②：FUN_6f35a2f0(esi, −1, FUN_6f765130)"),
        (0x6F3B2D0B, "call 0x6f6a7730", "装载链③④⑤：6f6a7730→6f6a7760→6f6a7700（句柄链，E-0279 增补⑤同族）"),
        (0x6F3B2D22, "call 0x6f33def0", "装载⑥：FUN_6f33def0(ecx=mgr, edx=路径, 栈=链值)"),
        (0x6F3B2D2F, "call 0x6f339390", "装载⑦：FUN_6f339390(ecx=mgr, edx=−1, 栈=[ebp+0xc])＝TeamColor 槽写（idx=−1 无队色）"),
        (0x6F3B2D3E, "call 0x6f0a3a10", "装载⑧：FUN_6f0a3a10(ecx=肖像, mgr, 0, FUN_6f765130)＝模型存入肖像"),
        (0x6F3B2D45, "call 0x6f04f1a0", "装载⑨：FUN_6f04f1a0(mgr)＝临时容器释放"),
        (0x6F3B2CE3, "cmp dword ptr [ebp + 8], 0", "路径 0 ⇒ 全静"),
        (0x6F037352, "mov esi, dword ptr [0x6fbe40a8]", "解析体：池单例 [0x6fbe40a8]"),
        (0x6F037364, "cmp ecx, dword ptr [esi + 0x1c]", "低界 +0x1c"),
        (0x6F037369, "mov eax, dword ptr [esi + 0xc]", "低表 +0xc"),
        (0x6F037380, "cmp edx, dword ptr [esi + 0x3c]", "负界 +0x3c（idx=ecx&0x7fffffff）"),
        (0x6F037385, "mov eax, dword ptr [esi + 0x2c]", "负表 +0x2c"),
        (0x6F0373A3, "cmp dword ptr [ecx + 0x18], ebx", "条目 +0x18＝类型标签槽（ebx=edx=标签）"),
        (0x6F3A7770, "call 0x6f037350", "相机回调门＝FUN_6f037350([wrapper+0xc],[wrapper+0x10])（句柄对）"),
        (0x6F3A777B, "cmp dword ptr [eax + 0xc], 0x2b61676c", "对象 +0xc == 'lga+'（E-0333 SetUnit 同检查）"),
        (0x6F3A77A1, "call 0x6f18ead0", "通道 6＝FUN_6f18ead0(obj, 6)（edx=6）→ [edi]=eax"),
        (0x6F3A780B, "call 0x6f46f440", "通道 5 前置：变体查询 FUN_6f57b710→FUN_6f46f440（非 0 ⇒ [变体+0xa8]）"),
        (0x6F3AD1AC, "mov edx, 0x6f98ea34", "FUN_6f3ad030：'DisplayEnemyInventory'（Misc）经 FUN_6f02a380，门 [world+0x334]≠0"),
        (0x6F3AD1A1, "cmp dword ptr [eax + 0x334], 0", None),
        (0x6F3AD0E1, "call 0x6f3b1220", "五站 Detail 索引＝push 5／6／3／2／1（Item/Destructable/Cargo/Building/Unit）"),
        (0x6F3AD1F8, "mov ebx, 1", None),
        (0x6F3AD207, "test eax, 0x2000000", "单位 +0x5c 位 0x2000000/0x4000000 门"),
    ]
    for site, frag, note in LINES:
        ent = bin_.func_of(site)
        ls = bin_.lines(ent) if ent else []
        txt = next((t for a, t in ls if a == site), None)
        good = txt is not None and frag in txt
        check(good, "0x%08x 含 '%s'%s" % (site, frag, ("；" + note) if note else ""))
    say("")
    say("§3 引用普查与链路枚举")
    cs = bin_.callers(F_DISPATCH)
    check(len(cs) == 1 and cs[0][1] == 0x6F3A9D20, "FUN_6f3ad030 E8 调用站恰 1（宿主 FUN_6f3a9d20＝信息面板总刷新）；全镜像 dword 引用 0")
    sites = [(a, t) for a, t in bin_.lines(F_DISPATCH) if "call 0x6f3b1220" in t]
    idxs = []
    for a, t in sites:
        ent = bin_.lines(F_DISPATCH)
        i = next(k for k, (aa, _) in enumerate(ent) if aa == a)
        push = next(t for aa, t in reversed(ent[:i]) if t.startswith("push"))
        idxs.append((("0x%08x" % a), push.split()[-1]))
    check([p for _, p in idxs] == ["5", "6", "3", "2", "1"],
          "FUN_6f3ad030 内五处 FUN_6f3b1220 的 Detail 索引＝5/6/3/2/1（%r）" % (idxs,))
    cs = bin_.callers(F_DIRTY_SET)
    check(len(cs) == 30, "脏标志写方 FUN_6f354fc0 E8 调用站 30（选择事件源全集；0x6f23/24/25/34/35/38/39/3c 带）")
    cs = bin_.callers(F_DIRTY_POLL)
    dr = bin_.dword_refs(F_DIRTY_POLL)
    check(len(cs) == 0 and len(dr) == 1 and dr[0][0] == 0x6F98C418,
          "消费体 FUN_6f352bf0：E8/E9 引用 0、dword 引用恰 1＝.rdata 帧回调表站 0x6f98c418（邻槽含 FUN_6f0a22b0＝CMinimap Update——每帧 handler 表注册进入，静态无直调）")
    cs = bin_.callers(F_PORTRAIT_SCHED)
    check(sorted(h for _, h in cs) == sorted([F_DIRTY_POLL, 0x6F3B4E60]),
          "肖像总调度 FUN_6f34e780 E8 调用站恰 2：FUN_6f352bf0（脏链）＋FUN_6f3b4e60")
    for f in (F_ICON_A, F_ICON_B):
        cs = bin_.callers(f)
        check(sorted(h for _, h in cs) == sorted([0x6F39A510, 0x6F3AC790, 0x6F3B5010]),
              "图标 Update FUN_%08x E8 调用站恰 3：FUN_6f39a510／6f3ac790（tooltip 邻体 0x6f3ac790）／6f3b5010" % f)
    n = bin_.data.count(b"DisplayEnemyInventory")
    check(n == 1, "串 'DisplayEnemyInventory' 全档恰 1（.rdata 0x6f98ea34）")
    say("")
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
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
