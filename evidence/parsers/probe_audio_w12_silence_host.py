# -*- coding: utf-8 -*-
r"""E-0279 静音带宿主接线对账探针（音频线轮 81 AUDIO-W12-SILENCE-W·纯对账零取证·
零 REA job 零桥零 capstone；档直读＝raw JSON／在档摘要／解析器源＋产品源码钉版 git 直读）。

两项结论各由断言推出（任务记录 .zcode/plans/audio-w12-silence-20261218.md）：
  甲 引擎侧宿主站序＝在档闭：FUN_6f1c7fe0（世界启动编排本体·E-0211 J3 正名）全伪码
    raw out-20261114052555-job-qn8o.json（sha256 a5a51087…）站序＝SEH 帧→[ecx+0x3e0]=1→
    FUN_6f339520()→FUN_6f1bb270()〔保存＝带入口 0x6f1c802e〕→local_8=0〔进 try〕→…→
    FUN_6f76e960(1,1)→…→FUN_6f68b6d0()→…→LAB_6f1c8312→FUN_6f1ef710()〔main〕→
    FUN_6f26de20(1)/FUN_6f26de60(1)→credits 四图名检查→〔credits/特殊支 FUN_6f30d720()〕
    →LAB_6f1c83d6→local_8=0xffffffff→FUN_6f1bd9e0()〔恢复＝带出口 0x6f1c83e0〕；
    goto LAB_6f1c83d6 恰 2（世界初始化失败支＋非 credits 支）＋异常展开函子
    0x6f8bde40 尾跳恢复体（e0279d 1a:*）＝全出口还原；调用方＝启动体二段
    FUN_6f284f90（SetScreen(1)@0x6f285050 后 mov ecx,[0x6fbe4238]→call 0x6f28505b）。
  乙 产品侧＝结构阻塞：类别位字唯一存储＝AudioDirector.master_flags（逐实例字段；
    audio::global::MASTER_FLAGS 仅地址常量·audio/ 零 static）；唯一在役实例＝
    MenuRuntime.director——MenuApp／MenuWindowPhase.app 均 menuflow 私有且 pub 面零
    访问器；bin/game_client 三入口装配时刻均无可触达位字；silence_band 产品调用站＝0。

用法：python -I evidence/parsers/probe_audio_w12_silence_host.py [--write|--check]
"""
import hashlib
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "audio-w12-silence-host.txt")
RAW = os.path.join(ROOT, "evidence", "raw", "out-20261114052555-job-qn8o.json")
RAW_SHA = "a5a5108755372f56c121f08faad4f82b6a84c81bd5b8e0a52ecb18fe6897d7cf"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
# 产品源码钉版＝开窗基点 origin/main（crates/ 与开工 HEAD e05c0652 同树）
REV = "b7b4939f954faeee8f1ae11b36a524b8b39bac3d"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def read_rel(rel):
    with open(os.path.join(ROOT, rel), "rb") as f:
        return f.read().replace(b"\r\n", b"\n").decode("utf-8")


def norm_sp(s):
    return re.sub(r"\s+", " ", s)


def git_show(path):
    r = subprocess.run(["git", "-C", ROOT, "show", REV + ":" + path], capture_output=True)
    if r.returncode != 0:
        return None
    return r.stdout.replace(b"\r\n", b"\n").decode("utf-8")


def git_grep(patterns, pathspec, ignore_case=False):
    cmd = ["git", "-C", ROOT, "grep", "-n"]
    if ignore_case:
        cmd.append("-i")
    for p in patterns:
        cmd += ["-e", p]
    cmd += [REV, "--"] + pathspec
    r = subprocess.run(cmd, capture_output=True)
    out = r.stdout.decode("utf-8", "replace")
    rows = []
    for ln in out.split("\n"):
        if not ln.strip():
            continue
        parts = ln.split(":", 3)
        if len(parts) == 4 and parts[0] == REV:
            rows.append((parts[1], parts[3]))
    return rows


def ordered(text, toks, tag):
    pos = [text.find(t) for t in toks]
    ok = all(p >= 0 for p in pos) and all(a < b for a, b in zip(pos, pos[1:]))
    check(tag, ok, "pos %s" % pos)
    return ok


def count_eq(text, tok, want, tag):
    got = text.count(tok)
    check(tag, got == want, "%r got %d want %d" % (tok, got, want))
    return got


def run():
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    w("== AUDIO-W12-SILENCE-W 静音带宿主接线对账（轮 81）==")

    # ---- S0 raw 身份 ----
    raw_bytes = open(RAW, "rb").read()
    raw_sha = hashlib.sha256(raw_bytes).hexdigest()
    check("s0:raw.sha", raw_sha == RAW_SHA, raw_sha)
    w("  S0 raw out-20261114052555-job-qn8o.json sha256=%s…（E-0211 J3 FUN_6f1c7fe0 全伪码"
      "·Ghidra procedure_pseudo_code·Game.dll e04d1716…）" % raw_sha[:16])

    # ---- S1 引擎侧宿主站序（raw 伪码 token 序）----
    w("  -- S1 引擎侧宿主站序（raw 伪码 token 序·机械钉）--")
    doc = json.loads(raw_bytes.decode("utf-8"))
    sc = doc["results"][0]["result"]["structuredContent"]
    check("s1:op", sc.get("operation") == "procedure_pseudo_code", sc.get("operation"))
    check("s1:proc", sc.get("parameters", {}).get("procedure") == "0x6f1c7fe0")
    check("s1:sha", sc.get("subject", {}).get("digest", {}).get("sha256") == GAME_SHA)
    check("s1:provider", sc.get("provider", {}).get("name") == "Ghidra")
    check("s1:conf", sc.get("confidence") == "observed" and sc.get("authority") == "shipped-artifact")
    pseudo = sc.get("normalized_result") or ""
    check("s1:len", len(pseudo) == 4129, len(pseudo))
    check("s1:head", pseudo.lstrip().startswith("void FUN_6f1c7fe0(void)"))
    bs2 = chr(92) * 2
    credits = ["maps" + bs2 + "campaign" + bs2 + n for n in (
        "WarcraftIIICredits.w3m", "BonusCredits.w3m",
        "War3XRegularCreditsIce.w3x", "War3XBonusCredits.w3x")]
    ordered(pseudo, [
        "puStack_c = &LAB_6f8bde48;",
        "*(undefined4 *)(in_ECX + 0x3e0) = 1;",
        "FUN_6f339520();",
        "FUN_6f1bb270();",
        "local_8 = 0;",
        "FUN_6f76e960(1,1);",
        "FUN_6f68b6d0();",
        "LAB_6f1c8312:",
        "FUN_6f1ef710();",
        "FUN_6f26de20(1);",
        "FUN_6f26de60(1);",
        "FUN_6f1c2ec0();",
    ], "s1:order.core")
    c509 = ['Ordinal_509(uVar2,"%s"' % c for c in credits]
    ordered(pseudo, ["FUN_6f1c2ec0();"] + c509 + [
        "FUN_6f30d720();", "LAB_6f1c83d6:", "FUN_6f1bd9e0();",
    ], "s1:order.tail")
    # 末现的 try 退出赋值须落在恢复标号与恢复调用之间（find 取首现＝入口那次，故用 rfind）
    lab = pseudo.rfind("LAB_6f1c83d6:")
    try_exit = pseudo.rfind("local_8 = 0xffffffff;")
    restore = pseudo.rfind("FUN_6f1bd9e0();")
    check("s1:order.try-exit", 0 <= lab < try_exit < restore, "%d %d %d" % (lab, try_exit, restore))
    for tok, want, tag in [
        ("FUN_6f1bb270();", 1, "s1:cnt.save"),
        ("FUN_6f1bd9e0();", 1, "s1:cnt.restore"),
        ("FUN_6f1ef710();", 1, "s1:cnt.main"),
        ("FUN_6f76e960(1,1);", 1, "s1:cnt.worldinit"),
        ("goto LAB_6f1c83d6", 2, "s1:cnt.goto-restore"),
        ("LAB_6f1c83d6:", 1, "s1:cnt.label-restore"),
        ("local_8 = 0xffffffff;", 2, "s1:cnt.try-exit"),
        ("FUN_6f30d720();", 1, "s1:cnt.credits-branch"),
    ]:
        count_eq(pseudo, tok, want, tag)
    for c in credits:
        count_eq(pseudo, c, 1, "s1:cnt.credits-name")
    check("s1:goto-worldinit-fail", "if (iVar3 == 0) goto LAB_6f1c83d6;" in pseudo)
    check("s1:goto-noncredits", "if ((iVar5 != 0) && (iVar3 == 0)) goto LAB_6f1c83d6;" in pseudo)
    w("  FUN_6f1c7fe0 [0x6f1c7fe0,0x6f1c83f6)（e0238 extent）＝SEH 帧（puStack_c=&LAB_6f8bde48）"
      "→[ecx+0x3e0]=1→FUN_6f339520()→FUN_6f1bb270()〔保存站 0x6f1c802e＝带入口〕→local_8=0"
      "〔进 try〕→…→FUN_6f76e960(1,1)〔世界初始化·保存之后〕→…→FUN_6f68b6d0()〔挂载链〕→…→"
      "LAB_6f1c8312→FUN_6f1ef710()〔main〕→FUN_6f26de20(1)/FUN_6f26de60(1)→credits 四图名 "
      "Ordinal_509×4→〔credits/特殊支 FUN_6f30d720()〕→LAB_6f1c83d6→local_8=0xffffffff→"
      "FUN_6f1bd9e0()〔恢复站 0x6f1c83e0＝带出口〕")
    w("  goto LAB_6f1c83d6 恰 2（世界初始化失败支 iVar3==0＋非 credits 支）＋异常展开函子 "
      "0x6f8bde40 尾跳恢复体（e0279d 1a:unwind-funclet·1a:save-callers＝恢复体 E8 恰 "
      "[0x6f1c83e0]·E9 恰 [0x6f8bde43]）＝FUN_6f1c7fe0 全出口（正常/异常）还原 bit3")

    # ---- S2 调用方链（e0063-callsites）----
    w("  -- S2 调用方链（e0063-callsites）--")
    e0063 = [ln.rstrip() for ln in read_rel("evidence/summaries/e0063-callsites.txt").split("\n")]

    def host_of(token):
        # 首列＝文件偏移（VA−0x6f000000）；命中行＝前 len(toks) 个空白分词全等
        toks = token.split()
        idx = [i for i, ln in enumerate(e0063) if ln.split()[:len(toks)] == toks]
        if not idx:
            return None, None
        i = idx[0]
        head = ""
        for j in range(i, -1, -1):
            if e0063[j].startswith("## "):
                head = e0063[j]
                break
        return i, head

    i2, h2 = host_of("28505b call 0x6f1c7fe0")
    check("s2:site.world-start", i2 is not None and "FUN_6f284f90" in h2, "%s %s" % (i2, h2))
    i1, h1 = host_of("284a31 call 0x6f1c5bb0")
    check("s2:site.world-orchestration", i1 is not None and "FUN_6f2848d0" in h1, "%s %s" % (i1, h1))
    if i2 is not None:
        # 窗＝[0x6f285041, 0x6f285063] 九行（285041/46/4b/4d/50/55/5b/60/63——调用行前 6 后 2）
        blk = [norm_sp(x.split(None, 1)[1]) if len(x.split(None, 1)) > 1 else ""
               for x in e0063[i2 - 6: i2 + 3]]
        want = ["mov ecx, 0x4", "call 0x6f2e9790", "xor edx, edx", "lea ecx, [edx+0x1]",
                "call 0x6f2e6520 ; <-- call SetScreen", "mov ecx, [0x6fbe4238]",
                "call 0x6f1c7fe0", "push [edi+0x10]", "mov edx, 0x6f284b10"]
        check("s2:seq.world-start", blk == want, "got %s" % blk)
        check("s2:setscreen-tag", blk[4].endswith("; <-- call SetScreen"), blk[4])
    if i1 is not None:
        b = norm_sp(e0063[i1 - 6].split(None, 1)[1])
        check("s2:setscreen-before-orchestration", b.startswith("call 0x6f2e6520 ; <-- call SetScreen"), b)
    w("  启动体一段 FUN_6f2848d0：SetScreen(1)@0x6f284a1b→FUN_6f1c5bb0@0x6f284a31"
      "〔十三段＝begin_world〕；二段 FUN_6f284f90：SetScreen(1)@0x6f285050→mov ecx,"
      "[0x6fbe4238]@0x6f285055→call FUN_6f1c7fe0@0x6f28505b→续体 0x6f285060（push "
      "[edi+0x10]/mov edx,0x6f284b10）")
    w("  ⇒ 带界＝FUN_6f1c7fe0 全体：产品站对位＝begin_world 成功后入带／4.2 挂载站＋相机＋"
      "4.5 main 带内／全出口恢复；开跑站链（--open-gate 显式注入·触发源未证 E-0231）相对"
      "带界未证＝不入带")

    # ---- S3 体界（e0238）----
    e0238 = read_rel("evidence/summaries/e0238-progress-hosts.txt")
    check("s3:extent", '"start": "0x6f1c7fe0"' in e0238 and '"end": "0x6f1c83f6"' in e0238)
    check("s3:in-extent", 0x6f1c7fe0 <= 0x6f1c802e < 0x6f1c83e0 < 0x6f1c83f6)
    check("s3:size", 0x6f1c83f6 - 0x6f1c7fe0 == 0x416)

    # ---- S4 e0279d 既有钉复引 ----
    w("  -- S3 e0279d 既有钉复引（零重证）--")
    ev4 = read_rel("evidence/summaries/e0279d-audio-ev4.txt").split("\n")
    check("s4:l4", "保存站 0x6f1c802e（世界初始化 FUN_6f76e960 之前）、恢复站 0x6f1c83e0"
          "（credits 四图检查/跑 main 之后）" in ev4[3], ev4[3][:120])
    check("s4:l94", ev4[93].startswith("自检 135/135 PASS"), ev4[93][:60])
    stat = norm_sp(read_rel("evidence/parsers/e0279d_static.py"))
    for tok, tag in [
        ("S.e8_sites(img, 0x6F1BB270) == [0x6F1C802E]", "s4:src.e8-save"),
        ("S.e8_sites(img, 0x6F1BD9E0) == [0x6F1C83E0]", "s4:src.e8-restore"),
        ("S.e9_sites(img, 0x6F1BD9E0) == [0x6F8BDE43]", "s4:src.e9-restore"),
        ("S.e9_sites(img, 0x6F1BB270) == []", "s4:src.e9-save-zero"),
    ]:
        check(tag, tok in stat, tok)
    w("  e0279d-audio-ev4 L4「保存站 0x6f1c802e（世界初始化 FUN_6f76e960 之前）、恢复站 "
      "0x6f1c83e0（credits 四图检查/跑 main 之后）」＝与 raw 站序逐项相合（零漂移）")

    # ---- P1 产品侧可达性 ----
    w("  -- P1 产品侧可达性（源码钉版 b7b4939f git 直读）＝结构阻塞 --")
    tr = git_show("docs/tracks/tr-audio.md")
    check("p0:task-face", tr is not None and "`audio::category::silence_band` 已落码未接线，"
          "归 game_client 世界启动序列接线窗" in tr)
    sb = git_show("crates/war3/src/audio/category/silence_band.rs")
    check("p1:def", sb is not None and "pub fn save_and_mute(word: &mut u32) -> (SavedSfxBit, "
          "CategoryApply) {" in sb and "pub fn restore(word: &mut u32, saved: SavedSfxBit) -> "
          "CategoryApply {" in sb)
    check("p1:consts", sb is not None and "pub const SAVE_CALL_SITE: u32 = 0x6f1c_802e;" in sb
          and "pub const RESTORE_CALL_SITE: u32 = 0x6f1c_83e0;" in sb
          and "pub const WORLD_START: u32 = 0x6f1c_7fe0;" in sb)
    rows = git_grep(["save_and_mute("], ["crates/"])
    check("p1:callsite.files", sorted(set(r[0] for r in rows)) == [
        "crates/war3/src/audio/category/silence_band.rs",
        "crates/war3/tests/audio_category_e0279b.rs"], sorted(set(r[0] for r in rows)))
    rows_sb = git_grep(["silence_band"], ["crates/"])
    check("p1:refs.files", sorted(set(r[0] for r in rows_sb)) == [
        "crates/war3/src/audio/category.rs",
        "crates/war3/src/audio/category/silence_band.rs",
        "crates/war3/tests/audio_category_e0279b.rs"], sorted(set(r[0] for r in rows_sb)))
    audio_rs = git_show("crates/war3/src/audio.rs")
    check("p1:master-flags-const", audio_rs is not None and "pub const MASTER_FLAGS: u32 = "
          "0x6fb6_94a4;" in audio_rs)
    rows_st = git_grep(["^static", "^pub static", "thread_local!", "OnceLock", "AtomicU32"],
                       ["crates/war3/src/audio/"])
    check("p1:no-storage", rows_st == [], rows_st[:3])
    director = git_show("crates/war3/src/audio/director.rs")
    check("p1:director-field", director is not None and "    pub master_flags: u32," in director)
    w("  类别位字唯一存储＝AudioDirector.master_flags（pub u32 字段·逐实例）；"
      "audio::global::MASTER_FLAGS＝pub const 地址常量 0x6fb6_94a4 非存储；audio/ 零 "
      "static/thread_local/OnceLock/AtomicU32")

    win = git_show("crates/war3/src/menuflow/window.rs")
    check("p2:menuapp-private", win is not None and re.search(r"^struct MenuApp \{", win, re.M)
          is not None and re.search(r"^pub(\(crate\))? struct MenuApp", win, re.M) is None)
    phase = git_show("crates/war3/src/menuflow/window/phase.rs")
    check("p2:phase.app-private", phase is not None and re.search(
        r"pub struct MenuWindowPhase \{\n    app: MenuApp,", phase) is not None)
    m = re.search(r"impl MenuWindowPhase \{(.*?)\nimpl ", phase or "", flags=re.S)
    names = re.findall(r"\n    pub(?:\(crate\))? fn (\w+)\(", m.group(1)) if m else []
    check("p2:phase.pubfns", names == [
        "new", "handoff_registered", "handoff_released", "take_handoff", "set_world_ready",
        "loading_frames_presented", "pump_loading_progress", "snap_loading_progress_full",
        "request_redraw", "take_window", "show_match_score", "exit_code"], names)
    check("p2:phase.no-accessor", not any(k in n for n in names for k in (
        "director", "category", "word", "flags", "audio", "sfx", "silence")), names)
    w("  唯一在役实例＝MenuRuntime.director（menuflow/runtime.rs）：struct MenuApp 无 pub＋"
      "字段私有（window.rs）／MenuWindowPhase.app: MenuApp 私有（window/phase.rs）／"
      "MenuWindowPhase pub fn %d 个零 director/category/word/flags 访问器" % len(names))

    rows_bin = git_grep(["AudioDirector", "master_flags", "silence_band"], ["crates/war3/src/bin/"])
    check("p3:bin.zero", rows_bin == [], rows_bin[:3])
    rows_au = git_grep(["audio"], ["crates/war3/src/bin/game_client/"], ignore_case=True)
    check("p3:bin.audio-2", len(rows_au) == 2 and sorted(set(r[0].split("/")[-1] for r in rows_au))
          == ["cli.rs", "main.rs"], rows_au)
    check("p3:bin.audio-texts", any("audio transitions" in r[1] for r in rows_au)
          and any("audio_recording: false" in r[1] for r in rows_au))
    w("  bin/game_client：AudioDirector/master_flags/silence_band 引用 0；\"audio\" 命中恰 2"
      "（cli.rs 文档行＋main.rs audio_recording:false）＝世界相位零音频消费站")

    main_rs = git_show("crates/war3/src/bin/game_client/main.rs")
    check("p4:entry.sites", main_rs is not None and all(t in main_rs for t in [
        "Some(map) => match launch_world(&args, &root, &map, None, false) {",
        "None if !args.headless => run_windowed_menu(args, root, started),",
        "match launch_world(&args, &root, &map, Some(handoff), false) {",
        "war3::menuflow::run_with_play_handoff(cfg, schedule.as_ref())",
        "run_windowed_world(launch, args, root, started)"]))
    gphase = git_show("crates/war3/src/bin/game_client/phase.rs")
    check("p4:hosted.stepper", gphase is not None and 'self.stepper.as_mut().expect("上行已判").step()'
          in gphase and gphase.count("WorldAssemblyStepper::new(") == 1)
    w("  launch_world 三入口＝--map 直进 launch_world(…,None,false)〔无 AudioDirector〕／托管"
      "菜单相位 stepper（director 封装于 Phase::Menu(MenuWindowPhase)）／无头菜单 "
      "run_with_play_handoff→launch_world(…,Some(handoff),false)〔MenuRuntime 已在库调用内"
      "消费〕＝装配时刻均无可触达位字")
    w("  silence_band 产品调用站＝0（save_and_mute 命中文件恰 {category/silence_band.rs 自身"
      "定义＋单测·tests/audio_category_e0279b.rs 套件}）")

    # ---- P2 产品世界启动序列站序 ----
    w("  -- P2 产品世界启动序列站序（world_build.rs step_9 现读·接线配方输入）--")
    wb = git_show("crates/war3/src/bin/game_client/world_build.rs")
    k = wb.find("fn step_9_world_start_and_finish") if wb else -1
    check("p5:step9", k >= 0)
    body = wb[k:] if k >= 0 else ""
    ordered(body, [
        "chain.begin_world(host, true, 0, 0)",
        "chain.install_hero_misc_constants(constants)",
        "driver.chain_mut().initialize_camera_from_player_start();",
        "script_bootstrap::run_main_at_world_start(chain)",
        "if args.open_gate {",
        ".net_join(host, 0, 1, true, &desc, 1, 7)",
        ".net_event_state3(host, 0, 1)",
        "chain.net_event_playing(host, 0, 1)",
        "HUD-MISC-SOURCES",
        "HUD-ROW-SELECTOR",
        "Ok(WorldLaunch {",
    ], "p5:order")
    w("  begin_world→install_hero_misc_constants→initialize_camera_from_player_start→"
      "run_main_at_world_start→〔if open_gate〕net_join/net_event_state3/net_event_playing→"
      "HUD-MISC-SOURCES/HUD-ROW-SELECTOR→Ok(WorldLaunch)")
    w("  ⇒ 裁决项（本窗码面仅 bin/game_client＝零落码）：位字承载形二选一——甲 "
      "MenuWindowPhase 增位字访问器（仅托管链路可接线）／乙 类别位字升进程级单源（引擎 "
      "DAT_6fb694a4 为进程全局·文件后备初值 0xffffffff；三入口均可接线）＝归 lib 侧域窗")

    text = "\n".join(LINES) + "\n"
    sha2 = hashlib.sha256(text.encode("utf-8")).hexdigest()
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines) sha256 %s" % (SUMM, len(LINES), sha2))
    else:
        try:
            old = open(SUMM, "rb").read()
            ok_sum = old == text.encode("utf-8")
        except FileNotFoundError:
            ok_sum = False
        print("summary_hash_match=%s sha256 %s" % (ok_sum, sha2))
        check("summary_hash", ok_sum, "vs %s" % SUMM)
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 0 if not reds else 1


if __name__ == "__main__":
    sys.exit(run())
