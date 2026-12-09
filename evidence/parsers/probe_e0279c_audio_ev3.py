#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279c 主探针（AUDIO-EV3 纯取证窗 2026-12-09）：模型事件音源族清账——第二 SND 站触发宿主链、SPL/FPT 臂
音频切片、警报体标签实参回溯、FELLBACK 旗（DAT_6fbe5944 bit0）置位站、AnimLookups 桶链第二节点。

段组成（查库先行：五臂体 raw 早在库 e134b/e124b/e0297f——本班零 REA job，全部零桥 capstone＋uc_emu32 真字节）：
  S1 静态甲 e0279c_static_a：④ 旗全普查＋③ 第二站安装/调用链＋⑥ 声音选项位字位↔偏好键（相邻面）；
  S2 静态乙 e0279c_static_b：② 分派臂族音频切片＋⑤ 警报体与 bc20 控件归属＋① 表机制体；
  S3 语料   e0279c_corpus：AnimLookups/Splats 三表/war3skins/SoundInfo 表族/spawn 模型 EVTS；
  S4 执行台① e0279c_bench_table：真表＋真装载＋真查询＋真消费端（合成最小例＋真档全量）；
  S5 执行台②③ e0279c_bench_events：真分派器/第二站/安装体/调用体；
  S6 执行台④ e0279c_bench_provider：真提供者回退环/枚举回调/重建体/拆除体。
钉值纪律：全部期望值机械引用真实字节/真实语料/真实执行读数（先跑后钉；台架错逐条修正见任务记录）。
用法：python -I probe_e0279c_audio_ev3.py [--write]
摘要：evidence/summaries/e0279c-audio-ev3.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279c_static_a as A  # noqa: E402
import e0279c_static_b as B  # noqa: E402
import e0279c_corpus as COR  # noqa: E402
import e0279c_bench_common as C  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279c-audio-ev3.txt")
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
    check("s0:sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    A.s_flag(img, check, w)
    A.s_station(img, check, w)
    A.s_catbits(img, check, w)
    B.s_arms(img, check, w)
    B.s_alert(img, check, w)
    B.s_table(img, check, w)
    n_after_b = len(CHECKS)
    ok_static = all(ok for _n, ok in CHECKS)
    COR.s_corpus(check, w)
    n_after_corpus = len(CHECKS)
    ok_corpus = all(ok for _n, ok in CHECKS[n_after_b:])

    # 执行台（真字节；真档行由语料段同一解析取得）
    import e0279c_bench_table as BT
    import e0279c_bench_events as BE
    import e0279c_bench_provider as BP
    rows = COR.slk_table(b"UI\\SoundInfo\\AnimLookups.slk")[1]
    codes = {}
    for r in rows:
        k = r.get("AnimSoundEvent", "")
        if k:
            codes[k] = r.get("SoundLabel", "")
    last = codes
    rows_seq = []
    seen = set()
    for r in rows:
        k = r.get("AnimSoundEvent", "")
        if k:
            rows_seq.append((k, r.get("SoundLabel", "")))
            seen.add(k)
    distinct = sorted(seen)
    BT.bench_synthetic(check, w)
    BT.bench_real(check, w, rows_seq, last, distinct)
    BE.run(check, w, codes["AWBS"], codes["AWST"], codes["AGMT"])
    BP.bench_provider(check, w)
    ok_emu = all(ok for _n, ok in CHECKS[n_after_corpus:])

    ok_all = all(ok for _n, ok in CHECKS)
    w("")
    w("自检 %d/%d PASS；静态=%s 语料=%s 执行台=%s" % (
        sum(1 for _n, ok in CHECKS if ok), len(CHECKS), ok_static, ok_corpus, ok_emu))
    w("结论：")
    w("  ④ U-E8-① FELLBACK 旗＝DAT_6fbe5944 bit0（.data 未初始化区，装载清 0）：全 .text 恰 4 站＝置位 1")
    w("    （0x6f32b12c∈FUN_6f32b0c0 提供者回退环）＋清零 2（重建体 FUN_6f339df0/拆除体 FUN_6f33d380）＋读 1（FUN_6f339510，")
    w("    唯一调用站=选项槽11 state2 0x6f298141）。FUN_6f32b0c0＝AIL_enumerate_3D_providers 预填表 0x6fb694b0")
    w("    （3×0x14 记录：Dolby Surround/Miles Fast 2D/Miles Emulated 3D 显示名、EAX2 匹配名，旗={3,3,0}）→自偏好索引")
    w("    逐档向下试开 FUN_6f145610，败即置旗降档；成则 [0x6fb694ac]=档＋偏好 0x17 回写＋距离因子钳写；全败返 0。")
    w("    执行台：首选成功不置旗/降档置旗＋索引与偏好回写/全败旗 1 零偏好写/未枚举槽跳过/索引≥3 或 -1 早退；")
    w("    重建体＝Miles 成→清旗→环→能力位|=2；拆除体只清旗、能力位字零写。")
    w("  ③ 第二 SND 站 0x6f76c6f0 触发宿主链：SPN 臂（FUN_6f76c710 尾）经 FUN_6f12f960 安装到 spawn 模型内容体")
    w("    [ctx+0xcc]/[+0xd0]（即时形 bit7 门；队列形 [模型+0x94] bit4 递归传 bit0 子模型；薄包装 FUN_6f186d30 以对象")
    w("    为参）；运行期调用站唯一＝FUN_6f77cdd0 0x6f77cf2b（ECX=记录+0x58+4 交码、EDX=&位置、压参 [ctx+0xd0]；")
    w("    门=回调非空∧内容体 bit3 清∧目标节点在∧FUN_6f789c60 过）。第二站只处理 'SND'（三字节掩码，第四字符任意），")
    w("    SPL/SPN/MRF/UBR 零调用；与第一站 FUN_6f765130 占同一回调槽、宿主模型不同（第一站=单位族装载尾 4 mov edx＋")
    w("    16 push 安装站）。勘误候选：EV2『装载期内容回调』读法——分派器实为运行期逐事件经同一槽触发。")
    w("    执行台：安装即时/门关不写/无内容体零副作用/队列递归；调用 SNDXDPES→PeasantDeath、SNDXAGMT→")
    w("    GlueScreenMeteorLaunch，SPL/SPN/MRF/UBR 零调用，bit3 置或槽空调用；第一站对照 SND 同形、SPLxWSL0 走臂。")
    w("  ② SPL/FPT 臂音频切片：解析器 FUN_6f33b210 全 .text E8 调用站恰 3（SPL/FPT 臂 0x6f764aa4／第一站／第二站）。")
    w("    SPL/FPT 臂尾＝贴花节点 +0x35（5 字符）≠\"NULL\" 才送解析器（实参 (0,0)、EDX=装载记录）；节点由 FUN_6f762ef0")
    w("    解析 Splats 数据库建，+0x35＝Sound 列（列解析器 FUN_6f766dc0：SplatData/SpawnData 列族→槽 0x74/0x78、")
    w("    UberSplatData 列族→0x54/0x58）；miss 缺省节点 ext2=\"NULL\"。语料：SplatData.slk Sound 列 {NULL 114, AWBS 13,")
    w("    AWST 13, INIT 1}——带音 26 条全水面足迹族（AWBS→BigWaterStep/AWST→WaterStep）；SpawnData 无 Sound 列。")
    w("    执行台：经真分派器 SPLxWSL0→AWBS→BigWaterStep、FPTxWSS0（门开）→AWST→WaterStep、门关/NULL/表外码/")
    w("    节点未就绪各形到位；贴花音码首字 'A' 受类别门（F 需 bit4、A 需 bit7 置位、M/K 需 bit6）。")
    w("  ⑤ 警报体 FUN_6f35a010（ecx=单位、edx=标签）：E8 调用站 17，标签三源＝xor edx,edx（仅 ping，12 站）＋")
    w("    FUN_6f3255d0('ResearchComplete', 种族 0..4) 4 站＋单位能力虚槽 vt+0x34c 返回值 1 站（0x6f40a874）。")
    w("    标签构建＝种族跳表→FUN_6f324ad0 版本化名解析（CustomSkin 域对象 0x6fbe5c6c；war3skins.txt：")
    w("    ResearchComplete→{Generic,Human,NightElf,Orc,Undead}、PlaceBuilding→Default，无 Naga 映射）——非字符串拼接；")
    w("    12-03『+种族后缀』读法勘误候选（FUN_6f33b330 ConstructingBuilding 同走 FUN_6f3255d0）。")
    w("    bc20 控件归属：30 静态站宿主 7 个为帧类虚表项（RTTI：CGlueCheckBoxWar3 槽59、CCheckListBoxItem/")
    w("    CMapPreferenceBoxItem/CScoreScreen 槽3、CChatMode/CEscMenu/CQuestMode 槽9），0x6f2c77b0/9f20/aa60/dce30＝")
    w("    bnet ChatPanel 事件 case 臂（E-0118 case 0x35/31/30/2d），其余=对局/HUD 业务体——非同类对象，")
    w("    『标签表未含控件类名（需 FDF 对合另刀）』前提改述。")
    w("  ① AnimLookups 桶链第二节点（执行台练全）：宿主 0x6fbe6094 {虚表 0x6f989900［vt1=FUN_6f32c230 节点工厂,")
    w("    ANIMSOUND 池 0x6fbe6314］, 键偏移 +0x10, MRU 链 +8, 桶基 +0x1c, 掩码 +0x24}；ctor FUN_6f316d20 掩码 -1 惰建；")
    w("    GetOrAdd FUN_6f32d290＝惰建（4 桶）→保桶 FUN_6f32ffe0（链深>13 扩容 FUN_6f327470 新桶=2×(n+1)，上限")
    w("    0x2000 桶）→节点头插（桶链+MRU 链）——装载器逐行无条件插入、不查重 ⇒ 查询 FUN_6f3329f0（第一栈参=哈希）")
    w("    沿 +0xc 链找首柄 ⇒ 同桶异哈希靠 32 位完整哈希区分、重复码解析为链头＝末行（LIFO）。真档全量：613 行装入")
    w("    扩容 11 次→0x1fff 上限 8192 桶、节点 613、最深链 11；612 码真查询返回＝走查链首同哈希节点；ALSD→")
    w("    LavaSpawnSplit（首行 LightningShield 留链第二节点）。")
    w("  ⑥（相邻面）声音选项位字 DAT_6fb694a4（文件镜像初值 0xffffffff＝全类别开；勘误候选：本班先前『初值 0x7f』")
    w("    系邻字段 0x6fb694a0 错位误读）：写站恰 2＝FUN_6f3399d0（清掩码位）/FUN_6f339a60（置掩码位），调用方＝")
    w("    包装 FUN_6f33d2c0（13 站）＋按位序清位 API FUN_6f3208a0（imm32 回调登记 2 站）；偏好变更分派体")
    w("    FUN_6f023310 跳表：positional→0x1/environmental→0x2/music→0x200/sfx→0x8/ambient→0x400/movement→0x10/")
    w("    unit→0x20——0x40/0x80 无任何偏好站＝初态 1 恒保持（E-0129 未决②收窄：位 0/1/2/4/9/10 与键对面闭合，")
    w("    0x40/0x80 恒开；bit3 master/bit5 ConstructingBuilding 门另见 E-0129/12-03）。")
    w("  语料补：spawn 目标模型 96 名 74 解析到 .mdx、13 带 SNDX（14 事件对象：DUDS/AEIM/AEID/AENA/AFSH/AGMT/")
    w("    DELB/DHLB/DNBL/DULB）＝第二站语料到达面；612 码标签 606 码命中（590 独立标签全落 AnimSounds），")
    w("    6 码标签不在任何 SoundInfo 表（AntiMagicshell/BlackStagFemaleDeath/IceTrollDeath/KoboldShovelerDeath/")
    w("    SpiritOfVengeanceDeath/VengeanceDeath）。")
    w("适用范围：静态字节＋真档语料＋合成/真档执行台（unicorn 指令语义器）；运行期听感与真设备输出归 TR-HARNESS。")
    text = "\n".join(out) + "\n"
    if WRITE:
        if not ok_all:
            print("SELFTEST FAIL — 拒写摘要")
            raise SystemExit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    else:
        sys.stdout.write(text)
    print("checks %d/%d" % (sum(1 for _n, ok in CHECKS if ok), len(CHECKS)))
    raise SystemExit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
