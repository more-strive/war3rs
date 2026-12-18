#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""AUDIO-OPENCHAIN-EV 主探针（audio 台账轮 83·纯取证窗 2026-12-18）：静音带沿留两件——
  ① 开跑站链相对带界：带宿主 FUN_6f1c7fe0（E-0238 extent [0x6f1c7fe0,0x6f1c83f6)）E8/E9 全谱
     ∩ 开跑站链站 {FUN_6f3107d0/6f310870/6f310990/6f310900} ∪ {记录流走查 FUN_6f3098d0/
     观察者分发 FUN_6f30ada0/暂停 FUN_6f30d880/恢复 FUN_6f30d910/时钟泵 FUN_6f30ff00} ＝ ∅
     ＋开跑站触发源链字节复钉（跳表 0x6f30acd0 槽 [0x1b]（frame 0x1c GameReady，frame-1 索引）
     块 cb push 0x6f310900＋类键串 push 0x6f987550='CNetEventGameReady'＋宿主包装 call
     0x6f2f7850＋包装体类键站 mov [ebp-0x1c],0x4009007f；GameStart 发送站 0x6f2bd99c 三钉＝
     E-0338 字节裁决同形·宿主 FUN_6f2bd430）＝E-0231 增补跳表行机械复核；
  ② FUN_6f339520 own-body/站级＋产品对位：own-body 同组重钉（e0279d_static 1a:progress-setter）
     ＋E8 恰三站 [0x6f1c5be8(=0),0x6f1c8026(=0),0x6f352a24(=1)]＋E9/imm 全零＝三站全谱闭
     ＋[0x6fb69498] 全 .text 恰 4 站（写 1 读 3·cmp-0 门）＋文件后备初值 1＋第三站宿主
     FUN_6f352800＝CGameUI 惰性单例带（E-0167 事实④ join）尾链钉（FUN_6f354fc0 通知→置 1→
     call FUN_6f33d840 音频广播门）＝语义勘正素材（「进度域」→UI 装载忙位）＋产品侧
     SLICE_START=0.01 对位与缺席面（源码文本断言）。
钉值纪律：先零桥侦察读数后落钉（.local/audio-openchain-ev/recon.py）；零 REA job、零 unicorn、
零 War3.exe 启动/attach、零运行期探针、零视觉判读。
用法：python -I evidence/parsers/probe_audio_openchain_ev_r83.py [--write]
摘要：evidence/summaries/audio-openchain-host.txt（--write；自检全过才写；无时间戳/无环境值，
双跑同 sha256）。
"""
import hashlib
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279c_static_common as S  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-openchain-host.txt")

WS = 0x6F1C7FE0            # 带宿主＝世界启动编排本体（E-0211 J3 正名·E-0238 extent 头）
WS_END = 0x6F1C83F6        # E-0238 extent 尾（不含）
SAVE_BODY = 0x6F1BB270     # 保存体（带入口 0x6f1c802e）
RESTORE_BODY = 0x6F1BD9E0  # 恢复体（带出口 0x6f1c83e0）
SETTER = 0x6F339520        # FUN_6f339520＝[0x6fb69498] 单站写体（e0279d 1a:progress-setter）
BUSY = 0x6FB69498          # UI 装载忙位（本刀语义定谳；e0279d 旧注记「进度域姊妹全局」勘正素材）
CAT = 0x6FB694A4           # 类别位字（在档对照锚）
PROGRESS_CB = 0x6F2B3590   # 装载进度回调体（E-0238 链）
BEGIN_WORLD = 0x6F1C5BB0   # 世界启动编排十三段＝产品 begin_world 对位（E-0212/E-0231）
CGAMEUI_BAND = 0x6F352800  # CGameUI 惰性单例带（E-0167 事实④）
RUN_CHAIN = {0x6F3107D0, 0x6F310870, 0x6F310990, 0x6F310900,   # F3 转移站族（E-0231 L114）
             0x6F3098D0, 0x6F30ADA0,                            # 记录流走查/观察者分发（E-0231 §一）
             0x6F30D880, 0x6F30D910, 0x6F30FF00}                # 暂停/恢复/时钟泵（E-0231）
# E-0238 xrefs 0x6f2b3590 ∩ 带宿主 extent 的 8 站（在档列表；本刀 extent 内恒等复钉）
PROG_SITES_IN_BAND = [0x6F1C807D, 0x6F1C8134, 0x6F1C8184, 0x6F1C819A,
                      0x6F1C822D, 0x6F1C8249, 0x6F1C8280, 0x6F1C835D]
JT = 0x6F30ACD0            # 记录流跳表（E-0231 增补：frame-1 ≤0x30 索引）
GAME_READY_BLOCK = 0x6F30A428  # frame 0x1c 槽块（[JT+0x1b*4]）
GAME_READY_SEND = 0x6F2BD99C   # slot55 尾段 GameStart 发送站（E-0338 G3 字节裁决）
SLOT55_BODY = 0x6F2BD430       # 装载屏逐帧体（E-0226）

out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def main():
    img = Image(DLL)
    digest = hashlib.sha256(img.data).hexdigest()
    check("s0:digest", digest == DIGEST, digest)
    w("== AUDIO-OPENCHAIN-EV 静音带沿留两件（audio 台账轮 83·零桥 capstone 真字节）==")
    w("  S0 subject Game.dll sha256 = %s（基线哈希门过）" % digest)

    # ---------- S1 面①：开跑站链相对带界 ----------
    w("  -- S1a 带宿主 FUN_6f1c7fe0 体谱（E-0238 extent [0x6f1c7fe0,0x6f1c83f6) 机械复核）--")
    check("s1a:prologue", S.pins(img, WS, [
        (0x6F1C7FE0, "push", "ebp"), (0x6F1C7FE1, "mov", "ebp, esp"),
        (0x6F1C7FE3, "push", "-1"), (0x6F1C7FE5, "push", "0x6f8bde48")], span=0x10))
    # 保存站/恢复站/展开函子同组重钉（e0279d_static 1a:* 三钉·同一二进制连续性）
    check("s1a:save-call-site", S.pins(img, 0x6F1C8021, [
        (0x6F1C8021, "xor", "ecx,ecx"), (0x6F1C8026, "call", "0x6f339520"),
        (0x6F1C802B, "lea", "ecx,[ebp-0x18]"), (0x6F1C802E, "call", "0x6f1bb270")], span=0x14))
    check("s1a:restore-call-site", S.pins(img, 0x6F1C83D6, [
        (0x6F1C83D6, "lea", "ecx,[ebp-0x18]"), (0x6F1C83D9, "mov", "[ebp-4],0xffffffff"),
        (0x6F1C83E0, "call", "0x6f1bd9e0")], span=0x10))
    check("s1a:save-restore-callers", S.e8_sites(img, SAVE_BODY) == [0x6F1C802E] and
          S.e8_sites(img, RESTORE_BODY) == [0x6F1C83E0] and
          S.e9_sites(img, RESTORE_BODY) == [0x6F8BDE43] and S.e9_sites(img, SAVE_BODY) == [])
    calls, jmps = S.direct_callees(img, WS)
    check("s1a:e8-count", len(calls) == 58, str(len(calls)))
    check("s1a:e9-zero", jmps == [], str(jmps))
    inter = sorted(set(calls) & RUN_CHAIN)
    check("s1a:run-chain-empty", inter == [], str([hex(t) for t in inter]))
    check("s1a:setter-in-band", [t for t in calls if t == SETTER] == [SETTER])
    w("  E8 全谱 %d 目标（摘要逐条落，∩ 开跑站链/记录流/暂停恢复/时钟泵 9 体＝∅）：" % len(calls))
    w("    " + " ".join("%x" % t for t in calls))
    prog_sites = [s for s in img.find_calls(PROGRESS_CB) if WS <= s < WS_END]
    check("s1a:progress-8-sites", prog_sites == PROG_SITES_IN_BAND,
          str([hex(s) for s in prog_sites]))
    setter_sites = [s for s in img.find_calls(SETTER) if WS <= s < WS_END]
    check("s1a:setter-site-in-band", setter_sites == [0x6F1C8026], str([hex(s) for s in setter_sites]))
    w("  进度回调站（FUN_6f2b3590）∈带宿主 extent 恰 8＝E-0238 xrefs 在档列表恒等；setter 站∈带恰 1（0x6f1c8026）。")

    w("  -- S1b 开跑站触发源链（E-0231 增补跳表行＋E-0338 字节裁决·机械复核）--")
    check("s1b:ready-station-negative", img.find_calls(0x6F310900) == [] and
          S.e9_sites(img, 0x6F310900) == [])
    slot = img.u32(JT + 0x1B * 4)
    check("s1b:slot1b-block", slot == GAME_READY_BLOCK, hex(slot))
    check("s1b:ready-block", S.pins(img, GAME_READY_BLOCK, [
        (0x6F30A44E, "push", "0x6f310900"), (0x6F30A453, "push", "0x6f987550"),
        (0x6F30A467, "call", "0x6f2f7850"), (0x6F30A46C, "jmp", "0x6f30aa8d")], span=0x50))
    check("s1b:ready-class-string", img.cstr(0x6F987550) == "CNetEventGameReady", img.cstr(0x6F987550))
    check("s1b:wrapper-class-key", S.pins(img, 0x6F2F7850, [
        (0x6F2F7880, "mov", "[ebp-0x1c],0x4009007f")], span=0x60))
    check("s1b:gamestart-send", S.pins(img, 0x6F2BD995, [
        (0x6F2BD99C, "mov", "[ebx+0x1f4],eax"), (0x6F2BD9A2, "mov", "ecx,0x4009007e"),
        (0x6F2BD9A7, "call", "0x6f30eda0")], span=0x20) and
        img.host_entry(GAME_READY_SEND) == SLOT55_BODY)
    check("s1b:send-preload", S.pins(img, 0x6F2BD990, [
        (0x6F2BD990, "call", "0x6f30f560"), (0x6F2BD995, "push", "eax"),
        (0x6F2BD996, "push", "ebx"), (0x6F2BD997, "mov", "edx,1")], span=0x10))
    w("  开跑站 FUN_6f310900 E8/E9 双零（E-0338 G3 负结论复钉＋E9 新钉）＝间接承载；")
    w("  跳表槽 [0x6f30acd0+0x6c]（frame 0x1c GameReady·frame-1 索引）块 0x6f30a428＝")
    w("    push cb 0x6f310900＋push 类键串 0x6f987550 'CNetEventGameReady'＋call 宿主包装 0x6f2f7850")
    w("    ＋包装体类键站 mov [ebp-0x1c],0x4009007f＝E-0231 增补跳表行逐项机械复核；")
    w("  GameStart 发送站 0x6f2bd99c（宿主＝slot55 装载屏逐帧体 FUN_6f2bd430）三钉＝E-0338 G3 同形：")
    w("    call 0x6f30f560（[env+0x610] 读）→mov [ebx+0x1f4],eax→mov ecx,0x4009007e→call 0x6f30eda0。")

    # ---------- S2 面②：FUN_6f339520 own-body/站级 ----------
    w("  -- S2 FUN_6f339520 own-body/站级（e0279d 1a:progress-setter 同组重钉＋本刀新钉）--")
    check("s2:body", S.pins(img, SETTER, [
        (0x6F339520, "mov", "[0x6fb69498],ecx"), (0x6F339526, "ret", None)], span=0x8))
    check("s2:e8-exactly-3", S.e8_sites(img, SETTER) == [0x6F1C5BE8, 0x6F1C8026, 0x6F352A24],
          str([hex(x) for x in S.e8_sites(img, SETTER)]))
    check("s2:e9-imm-zero", S.e9_sites(img, SETTER) == [] and img.imm_refs(SETTER) == [])
    # 站一：begin_world 对位头（E-0231「FUN_6f339520+进度0.01」段·ECX 实参＝0 新钉）
    check("s2:site-begin-world-ecx0", S.pins(img, 0x6F1C5BE4, [
        (0x6F1C5BE4, "mov", "esi,ecx"), (0x6F1C5BE6, "xor", "ecx,ecx"),
        (0x6F1C5BE8, "call", "0x6f339520"), (0x6F1C5BED, "push", "ecx"),
        (0x6F1C5BEE, "mov", "[esp],0x3c23d70a")], span=0x14))
    check("s2:site-begin-world-host", img.host_entry(0x6F1C5BE8) == BEGIN_WORLD)
    # 站二：带宿主内保存站前一站（xor ecx,ecx＝消费注记十八④「FUN_6f339520(0)」形态坐实）
    check("s2:site-band-ecx0", img.host_entry(0x6F1C8026) == WS)  # s1a:save-call-site 已钉指令
    # 站三：CGameUI 惰性带尾（ECX=1 置忙位·宿主 E-0167 join）
    check("s2:site-cgameui-ecx1", S.pins(img, 0x6F352A16, [
        (0x6F352A16, "push", "0"), (0x6F352A18, "mov", "ecx,esi"),
        (0x6F352A1A, "call", "0x6f354fc0"), (0x6F352A1F, "mov", "ecx,1"),
        (0x6F352A24, "call", "0x6f339520"), (0x6F352A29, "call", "0x6f33d840")], span=0x20))
    check("s2:site-cgameui-host", img.host_entry(0x6F352A24) == CGAMEUI_BAND)
    check("s2:audio-broadcast-gate", S.pins(img, 0x6F33D840, [
        (0x6F33D840, "cmp", "byte ptr [0x6fb69510],0"), (0x6F33D849, "xor", "eax,eax"),
        (0x6F33D85D, "call", "0x6f33b540")], span=0x30))
    w("  own-body＝mov [0x6fb69498],ecx @0x6f339520＋ret（e0279d 1a 同组）；E8 恰三站＋E9/imm 双零＝全谱闭：")
    w("    站一 0x6f1c5be8 ∈FUN_6f1c5bb0（begin_world 对位·ECX=0 xor 新钉——E-0231 raw 伪码")
    w("      'FUN_6f339520(local_14)' 系 cookie 伪影）→紧邻进度 0.01 站（0x3c23d70a＝E-0238 SLICE 0.01×1）；")
    w("    站二 0x6f1c8026 ∈FUN_6f1c7fe0 带宿主（xor ecx,ecx＝保存站前一站·注记十八④「(0)」形态坐实）；")
    w("    站三 0x6f352a24 ∈FUN_6f352800＝CGameUI 惰性单例带（E-0167 事实④ join）：")
    w("      call FUN_6f354fc0（CGameUI 通知）→mov ecx,1→call setter（置忙位 1）→call FUN_6f33d840")
    w("      （音频广播门：cmp byte [0x6fb69510],0→call FUN_6f33b540·E-0129 callers 表 join）。")

    w("  -- S2b [0x6fb69498] 域语义（本刀定谳＝UI 装载忙位）--")
    refs = S.abrefs(img, BUSY)
    ref_sig = [(r[1], r[5]) for r in refs]
    expect_sig = [(0x6F315D12, "R"), (0x6F3297E2, "R"), (0x6F3298C2, "R"), (0x6F339522, "W")]
    check("s2b:refs-exactly-4", ref_sig == expect_sig, str([(hex(a), c) for a, c in ref_sig]))
    check("s2b:readers-cmp0", all("cmp" == r[3] and r[4].startswith("dword ptr [0x6fb69498], 0")
                                  for r in refs if r[5] == "R"),
          str([r[4] for r in refs if r[5] == "R"]))
    check("s2b:no-data-refs", S.data_dword_refs(img, BUSY) == [])
    check("s2b:file-backing-1", img.u32(BUSY) == 1 and img.u32(CAT) == 0xFFFFFFFF)
    w("  全 .text 绝对引用恰 4 站＝写 1（own-body 0x6f339522）＋读 3（cmp [..],0 门：")
    w("    0x6f315d12/0x6f3298c2（非 0 才遍历表族 [0x6fbe5dd0/dd8]）＋0x6f3297e2 ∈FUN_6f329770")
    w("    ＝位字差集联动回调（e0279 增补/注记既档 join））；数据节零引用；文件后备初值 1（CAT=0xffffffff 对照）。")
    w("  ⇒ 语义＝UI 装载忙位（CGameUI 惰性带置 1＝装载期 UI 建立中；begin_world 头＋带宿主头清 0＝世界启动起点）。")
    w("    勘正素材：e0279d_static 1a:progress-setter 注记「进度域置 0 的姊妹全局」与消费注记十八①")
    w("    「[0x6fb69498] 进度域置 0」的「进度域」措辞——本域≠E-0238 进度值域（DAT_6fbe5378/537c），")
    w("    独立忙位（E8 三站两清一置）；历史节原文不回改，本节为本刀勘正注记。")

    # ---------- S3 产品对位走查（源码文本断言·零取证） ----------
    w("  -- S3 产品对位走查（源码文本断言·钉版 HEAD 现读）--")

    def src_contains(rel, needle):
        with open(os.path.join(ROOT, rel), "rb") as f:
            return needle.encode("utf-8") in f.read()

    prod = [
        ("crates/war3/src/loadsrc/progress.rs", "pub const SLICE_START: f32 = 0.01;"),
        ("crates/war3/src/loadsrc/progress.rs", "0x3c23_d70a"),
        ("crates/war3/src/bin/game_client/phase.rs", "menu.pump_loading_progress(SLICE_START);"),
        ("crates/war3/src/bin/game_client/world_build.rs", "SilenceBandGuard::enter()"),
        ("crates/war3/src/bin/game_client/world_build.rs", "4.2–4.5＝静音带内"),
        ("crates/war3/src/world_entry.rs", "开跑站 FUN_6f310900 触发源：已闭合=记录流 0x1c GameReady（类键 0x4009007f）"),
        ("crates/war3/src/netsession.rs", "pub const FN_EVENT_PLAYING: u32 = 0x6f310900;"),
    ]
    for rel, needle in prod:
        ok = src_contains(rel, needle)
        check("s3:prod:%s" % os.path.basename(rel), ok, "%s !~ %r" % (rel, needle))
    w("  产品对位（begin_world 内站一 0.01 片）：loadsrc/progress.rs SLICE_START=0.01（bits 0x3c23d70a")
    w("  与引擎 imm32 恒等）＋phase.rs handoff 块 pump_loading_progress(SLICE_START)＝世界装配起点片；")
    w("  带块（world_build.rs step_9：4.2–4.5＝静音带内·SilenceBandGuard::enter）＝轮 82 落码沿守；")
    w("  触发源闭合行（world_entry.rs MISSING_INPUTS）＋FN_EVENT_PLAYING=0x6f310900（netsession.rs）在档。")
    w("  缺席面登记（不造合成位字·注记十八③ 同纪律）：产品零 [0x6fb69498] 独立忙位承载（引擎三站")
    w("  两清一置的世界启动忙位语义无产品对应站＝E-0238 产品链只承载进度值域）——世界装配起点片")
    w("  pump SLICE_START 已承载进度面，忙位面缺席＝登记沿留，不补合成站。")

    # ---------- 汇总 ----------
    fails = [n for n, ok in CHECKS if not ok]
    w("")
    w("== 自检 %d/%d（红 %d）==" % (len(CHECKS) - len(fails), len(CHECKS), len(fails)))
    for n in fails:
        w("  FAIL %s" % n)
    ok_all = not fails
    w("结论：①开跑站链相对带界＝带宿主 FUN_6f1c7fe0 全体（E8 58 目标∩开跑站链 9 体＝∅·E9=0·")
    w("  保存/恢复/展开函子三钉同组复证）＋开跑站 FUN_6f310900 由记录流跳表槽 frame 0x1c 间接驱动")
    w("  （触发源链 GameStart→GameReady→state4 PLAYING 逐字节复核·E-0231 增补/E-0338 join 零新证）")
    w("  ⇒产品「开跑站链（5）与 4.3/4.4 不入带」的带外裁决由引擎侧结构性闭合（带宿主全谱无该链任何站）。")
    w("  ②FUN_6f339520＝[0x6fb69498]（UI 装载忙位）单站写体：E8 恰三站 {begin_world 头(0),")
    w("  带宿主头(0),CGameUI 惰性带尾(1)}·E9/imm 双零；产品对位＝起点片 pump SLICE_START 承载＋忙位面缺席登记。")
    if WRITE:
        if not ok_all:
            print("SELF-CHECK FAILED: %d red" % len(fails))
            return 1
        data = "\n".join(out) + "\n"
        with open(SUMM, "wb") as f:
            f.write(data.encode("utf-8"))
        print("summary written: %s (%d bytes)" % (SUMM, len(data.encode("utf-8"))))
    print("checks: %d/%d" % (len(CHECKS) - len(fails), len(CHECKS)))
    return 0 if ok_all else 1


if __name__ == "__main__":
    sys.exit(main())
