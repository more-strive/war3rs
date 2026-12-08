# -*- coding: utf-8 -*-
"""
menu-ev9-static-corpus.py — MENU-EV9（E-0334 增补，2026-12-08）静态字节钉＋4-MPQ 语料全量普查
承接 R129（9814dcdb EDITBOX-CJK-W）沿留三项：
  §0 目标二进制（War3.exe / Game.dll）与 4 档 MPQ 身份锚
  §1 问① 编辑框字号链静态钉（EditTextHeight/FontHeight/FrameFont 解析＋FRAME INHERITS 拷贝＋apply[10]＋
        4 档 MPQ 168 份全 FDF 普查＋11 个 StandardFrameTemplate 屏根＋本地 6 编辑框落点表）
  §2 问② HUD 局内聊天框字体面静态钉（槽 0xd UI\\MiscUI.txt 装载体＋[FontHeights]/[ChatFonts] 全值＋
        FUN_6f2a1f40 恰 7 站＋FUN_6f0b0350 恰 4 站＋CChatEditBar/CChatEditBox/WorldFrameChatMessage/ChatHistory）
  §3 问③ 两记勘误真字节钉（DAT_6fbb9ca8 唯一写站 0x6f090bc0←CGlueMgr 0x6f2a7951←FUN_6f2b7040；
        FUN_6f0280e0 读 Misc\\FontTexture 经 FUN_6f175f20 覆写槽 0/1）＋全 .text FUN_6f0a9560（43 站/27 宿主）
        与 FUN_6f0a9000（3 站）逐帧普查＋唯一硬编码 FRIZQT__.TTF 特例 FUN_6f0ca1d0
用法：
  python -I evidence/parsers/menu-ev9-static-corpus.py            # stdout
  python -I evidence/parsers/menu-ev9-static-corpus.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/menu-ev9-static-corpus.py --check    # 与在档摘要逐字节比对
"""
import argparse
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "menu-ev9-static-corpus.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import probe_e0130_mpq_effective as e130  # noqa: E402
import probe_e0167_fdf_panels as mpqmod  # noqa: E402
import probe_e0334_menu_text_fonts_emu as e334  # noqa: E402

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


def va2off(secs, va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def off2va(secs, off):
    for name, sva, vsize, raw, rsize in secs:
        if raw <= off < raw + rsize:
            return name, sva + (off - raw)
    return None, None


def bb(data, secs, va, n):
    return data[va2off(secs, va):va2off(secs, va) + n]


def u32(data, secs, va):
    return struct.unpack_from("<I", data, va2off(secs, va))[0]


def cstr(data, secs, va, maxn=128):
    off = va2off(secs, va)
    end = data.find(b"\0", off, off + maxn)
    return data[off:end].decode("ascii", "replace") if end != -1 else ""


def find_calls(data, secs, target):
    _, tva, tvsz, traw, trsz = [s for s in secs if s[0] == ".text"][0]
    tb = data[traw:traw + min(tvsz, trsz)]
    res = []
    for i in range(len(tb) - 5):
        op = tb[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", tb, i + 1)[0]
            if ((tva + i + 5 + rel) & 0xFFFFFFFF) == target:
                res.append((tva + i, "call" if op == 0xE8 else "jmp"))
    return res


def find_dword_refs(data, secs, val):
    nd = struct.pack("<I", val)
    pos, out = 0, []
    while True:
        ix = data.find(nd, pos)
        if ix == -1:
            break
        out.append(off2va(secs, ix))
        pos = ix + 1
    return out


def find_func_start(data, secs, addr):
    _, tva, _, traw, _ = [s for s in secs if s[0] == ".text"][0]
    off = va2off(secs, addr)
    for pos in range(off - 1, max(traw, off - 0x3000), -1):
        if data[pos] == 0xCC:
            cand = tva + (pos + 1 - traw)
            if (cand & 0xF) == 0:
                return cand
    return addr


def load_all_4mpq():
    tables = e334.load_explode_tables()
    ar_w3 = e130.Arch("war3.mpq", 0, os.path.join(DATA_DIR, "war3.mpq"))
    ar_x = e130.Arch("War3x.mpq", 1, os.path.join(DATA_DIR, "War3x.mpq"))
    ar_loc = mpqmod.Archive(os.path.join(DATA_DIR, "War3xLocal.mpq"))
    ar_pat = mpqmod.Archive(os.path.join(DATA_DIR, "War3Patch.mpq"))

    def rfile(mname, ar, is_e130, path):
        if is_e130:
            res = ar.read_file(path.encode("latin-1"))
            return res[0] if isinstance(res, tuple) else res
        raw, _ = e334.read_any(ar, path, tables)
        return raw

    eff, blobs, counts = {}, [], {}
    misc_ui = {}
    for mname, ar, is_e130 in (
        ("war3.mpq", ar_w3, True),
        ("War3x.mpq", ar_x, True),
        ("War3xLocal.mpq", ar_loc, False),
        ("War3Patch.mpq", ar_pat, False),
    ):
        lf = rfile(mname, ar, is_e130, "(listfile)")
        names = [n.strip() for n in lf.decode("latin-1").splitlines() if n.strip().lower().endswith(".fdf")]
        ok = 0
        for n in names:
            raw = rfile(mname, ar, is_e130, n)
            if raw is not None:
                ok += 1
                txt = raw.decode("utf-8-sig", "replace")
                eff[n.lower()] = (mname, n, txt, raw)
                blobs.append((mname, n, txt, raw))
        counts[mname] = (ok, len(names))
        mui = rfile(mname, ar, is_e130, "UI\\MiscUI.txt")
        if mui is not None:
            misc_ui[mname] = mui
    return eff, blobs, counts, misc_ui


def sec0(data):
    p("## §0 目标身份与语料锚")
    wsha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    gsha = hashlib.sha256(data).hexdigest()
    chk("S0.war3_sha", wsha == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % wsha)
    chk("S0.game_sha", gsha == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % gsha)


def sec1(data, secs, eff, blobs, counts):
    p("\n## §1 问① 编辑框字号链（解析器＋INHERITS＋APPLY＋4-MPQ 168 份全 FDF 普查）")
    # 解析器字节钉
    chk("S1.eth_setter",
        bb(data, secs, 0x6F0854E0, 27).hex()
        == "558becf30f10450883899001000020f30f1181d40100005dc20400",
        "FUN_6f0854e0（EditTextHeight tok=0x15e 经 FUN_6f0851e0）：def+0x190|=0x20、def+0x1d4=h")
    chk("S1.fh_setter",
        bb(data, secs, 0x6F082000, 24).hex()
        == "558becf30f10450883899001000001f30f1181940100005d",
        "FUN_6f082000（FontHeight tok=0x16d 经 FUN_6f081c90）：def+0x190|=1、def+0x194=h")
    chk("S1.ff_setter",
        bb(data, secs, 0x6F075CD3, 18).hex()
        == "834e5004f30f11868c000000898694000000",
        "FUN_6f075cb0（FrameFont tok=0x17d 经 FUN_6f074590）：def+0x50|=4、+0x74=名、+0x8c=h、+0x94=flags（零 +0x194 写）")
    # FRAME INHERITS 拷贝体 0x6fb66028[1] = FUN_6f06ea10
    chk("S1.inh_table", u32(data, secs, 0x6FB66028 + 4) == 0x6F06EA10 and u32(data, secs, 0x6FB66028 + 40) == 0x6F084BF0,
        "INHERITS 拷贝表 0x6fb66028：[1]=FUN_6f06ea10（FRAME）、[10]=FUN_6f084bf0（EDITBOX）")
    chk("S1.inh_copy_ff",
        bb(data, secs, 0x6F06EA5E, 6).hex() == "8b4650894750"
        and bb(data, secs, 0x6F06EB4D, 24).hex()
        == "8b46548947548b868c00000089878c0000008b8694000000",
        "FUN_6f06ea10 显式拷贝 +0x50（FrameFont 位）/+0x54（DecorateFileNames）/+0x8c（h）/+0x94（flags）/+0x74（名）")
    # apply[10] FUN_6f0937d0 序：EditTextHeight(0x6f093965) 先于 EditTextFrame(0x6f093a1a)
    chk("S1.apply10_order",
        bb(data, secs, 0x6F09394C, 7).hex() == "f6869001000020"
        and bb(data, secs, 0x6F093A1A, 7).hex() == "83be" + "f001000000",
        "apply[10] FUN_6f0937d0：bit0x20→FUN_6f0b0500(@0x6f093965) 先于 def+0x1f0 EditTextFrame→FUN_6f095a50(@0x6f093a39)")
    # 负结论通道一（全 .text 调用站计数）
    c_b0500 = find_calls(data, secs, 0x6F0B0500)
    c_cea0 = find_calls(data, secs, 0x6F09CEA0)
    c_b02e0 = find_calls(data, secs, 0x6F0B02E0)
    c_b0350 = find_calls(data, secs, 0x6F0B0350)
    chk("S1.callers_b0500", c_b0500 == [(0x6F093965, "call")],
        "FUN_6f0b0500（CEditBox::SetTextHeight）全 .text 恰 1 站：0x6f093965（apply[10]）")
    chk("S1.callers_cea0",
        [a for a, _ in c_cea0]
        == [0x6F093296, 0x6F0AA9D7, 0x6F0B051B, 0x6F0B0535, 0x6F0B054F, 0x6F0B0569,
            0x6F0B0583, 0x6F0B05A6, 0x6F0B3062, 0x6F0B3777, 0x6F0B5065],
        "FUN_6f09cea0（SetFontHeight）全 .text 恰 11 站：全在控件/apply 带，零屏幕槽 55")
    chk("S1.callers_b02e0", len(c_b02e0) == 0 and len(find_dword_refs(data, secs, 0x6F0B02E0)) == 0,
        "FUN_6f0b02e0（CEditBox 8 帧 SetFontHandle）零调用零表引用（死体）")
    chk("S1.callers_b0350",
        [a for a, _ in c_b0350] == [0x6F2B7FA2, 0x6F2BC203, 0x6F2BCE70, 0x6F37F661],
        "FUN_6f0b0350（CEditBox 8 帧 SetFont）全 .text 恰 4 站：BNChat/BNTeam/屏11 GameChatroom/HUD CChatEditBar")
    # 4 档 MPQ 全量 168 份 FDF 普查
    chk("S1.mpq4_counts",
        counts == {"war3.mpq": (71, 71), "War3x.mpq": (0, 0), "War3xLocal.mpq": (37, 37), "War3Patch.mpq": (60, 60)}
        and len(blobs) == 168 and len(eff) == 86,
        "4 档 MPQ 全量 FDF 读取闭合：war3 71＋War3x 0＋War3xLocal 37＋War3Patch 60＝168 份 / 86 唯一路径")
    eth_hits = sum(1 for _, _, txt, _ in blobs if "edittextheight" in txt.lower())
    fh_hits = sum(1 for _, _, txt, _ in eff.values() if re.search(r"\bFontHeight\b", txt))
    chk("S1.corpus_zero_eth_fh", eth_hits == 0 and fh_hits == 0,
        "4 档全 168 份 FDF 中 EditTextHeight=0、全部 86 有效 FDF 中 FontHeight=0（子串＋正则双通）")
    # StandardFrameTemplate & BattleNetFrameTemplate
    std_txt = eff["ui\\framedef\\glue\\standardtemplates.fdf"][2]
    bn_txt = eff["ui\\framedef\\glue\\battlenettemplates.fdf"][2]
    std_block = std_txt[std_txt.index('Frame "FRAME" "StandardFrameTemplate"'):]
    std_block = std_block[:std_block.index("}") + 1]
    bn_block = bn_txt[bn_txt.index('Frame "FRAME" "BattleNetFrameTemplate"'):]
    bn_block = bn_block[:bn_block.index("}") + 1]
    chk("S1.std_frame_tpl",
        "DecorateFileNames" in std_block and 'FrameFont "MasterFont", 0.015, ""' in std_block
        and "DecorateFileNames" in bn_block and 'FrameFont "MasterFont", 0.015, ""' in bn_block,
        "StandardFrameTemplate 与 BattleNetFrameTemplate 均含 DecorateFileNames ＋ FrameFont \"MasterFont\", 0.015, \"\"")
    # 枚举继承 StandardFrameTemplate / BattleNetFrameTemplate 的屏根帧
    frame_re = re.compile(r'Frame\s+"([^"]+)"\s+"([^"]+)"\s*(?:INHERITS\s+(?:WITHCHILDREN\s+)?"([^"]+)"\s*)?\{', re.I)
    std_roots, bn_roots = [], []
    local_ebs = []
    for k in sorted(eff):
        mname, path, txt, _ = eff[k]
        clean = re.sub(r"//[^\n]*", "", txt)
        for mo in frame_re.finditer(clean):
            ft, fn, inh = mo.group(1), mo.group(2), mo.group(3)
            if inh == "StandardFrameTemplate":
                std_roots.append((os.path.basename(path), fn))
            elif inh == "BattleNetFrameTemplate":
                bn_roots.append((os.path.basename(path), fn))
            if ft.upper() in ("EDITBOX", "GLUEEDITBOX", "SLASHCHATBOX"):
                st = mo.end() - 1
                d = 0
                en = st
                for j in range(st, len(clean)):
                    if clean[j] == "{":
                        d += 1
                    elif clean[j] == "}":
                        d -= 1
                        if d == 0:
                            en = j + 1
                            break
                body = clean[st:en]
                if "BattleNet" not in path and not fn.startswith("BattleNet"):
                    local_ebs.append((os.path.basename(path), ft, fn, inh, "EditTextFrame" in body))
    want_std = [
        ("CampaignMenu.fdf", "CampaignMenu"), ("CustomCampaignMenu.fdf", "CustomCampaignMenu"),
        ("LoadSavedGameScreen.fdf", "LoadSavedGameScreen"), ("LocalMultiplayerCreate.fdf", "LocalMultiplayerCreate"),
        ("LocalMultiplayerJoin.fdf", "LocalMultiplayerJoin"), ("LocalMultiplayerLoad.fdf", "LocalMultiplayerLoad"),
        ("MainMenu.fdf", "MainMenuFrame"), ("OptionsMenu.fdf", "OptionsMenu"),
        ("SinglePlayerMenu.fdf", "SinglePlayerMenu"), ("Skirmish.fdf", "Skirmish"),
        ("ViewReplayScreen.fdf", "ViewReplayScreen"),
    ]
    chk("S1.std_roots_11", std_roots == want_std and bn_roots == [("BattleNetChatroom.fdf", "BattleNetChatroom"), ("BattleNetMain.fdf", "BattleNetMainFrame")],
        "继承 StandardFrameTemplate 本地屏根帧恰 11 个＋BattleNetFrameTemplate 恰 2 个")
    want_local = [
        ("EscMenuSaveGamePanel.fdf", "EDITBOX", "SaveGameFileEditBox", "EscMenuEditBoxTemplate", True),
        ("EscMenuTemplates.fdf", "EDITBOX", "EscMenuEditBoxTemplate", None, False),
        ("GameChatroom.fdf", "SLASHCHATBOX", "ChatEditBox", "StandardEditBoxTemplate", False),
        ("LocalMultiplayerJoin.fdf", "EDITBOX", "PlayerNameEditBox", "StandardEditBoxTemplate", False),
        ("OptionsMenu.fdf", "GLUEEDITBOX", "GamePortEditBox", "StandardEditBoxTemplate", False),
        ("ScoreScreen.fdf", "EDITBOX", "SaveReplayFileEditBox", "StandardDecoratedEditBoxTemplate", True),
        ("SinglePlayerMenu.fdf", "EDITBOX", "NewProfileEditBox", "StandardEditBoxTemplate", True),
        ("StandardTemplates.fdf", "EDITBOX", "StandardDecoratedEditBoxTemplate", None, False),
        ("StandardTemplates.fdf", "EDITBOX", "StandardEditBoxTemplate", None, False),
    ]
    chk("S1.local_editboxes_9", sorted(local_ebs) == want_local,
        "全部本地/UI 编辑框（含 SLASHCHATBOX）恰 6 实体＋3 模板（屏 11 ChatEditBox 在 War3xLocal 为 SLASHCHATBOX）")
    # 屏 8 LMJoin & 屏 3 Options 槽 55 无字体调用核验
    lmjoin_body = bb(data, secs, 0x6F2BDD40, 0x3A0)
    opts_body = bb(data, secs, 0x6F2902C0, 0xA00)
    for tag, body, va0 in (("LMJoin.slot55", lmjoin_body, 0x6F2BDD40), ("Options.slot55", opts_body, 0x6F2902C0)):
        hits = []
        for tgt in (0x6F09CE60, 0x6F09CEA0, 0x6F0B0350, 0x6F0B0500):
            for a, _ in find_calls(data, secs, tgt):
                if va0 <= a < va0 + len(body):
                    hits.append((hex(a), hex(tgt)))
        chk("S1.nofont_%s" % tag, len(hits) == 0, "%s 体域零 SetFont/SetFontHeight/EditSetFont8/EditSetH" % tag)


def sec2(data, secs, misc_ui):
    p("\n## §2 问② HUD 局内聊天框字体面＋UI\\MiscUI.txt 槽 0xd 链")
    # 槽 0xd 装载表 0x6fb592f8
    tbl_strs = [cstr(data, secs, u32(data, secs, 0x6FB592F8 + 4 * i)) for i in range(5)]
    chk("S2.slot0d_table",
        tbl_strs == ["Units\\MiscData.txt", "UI\\MiscData.txt", "UI\\MiscUI.txt",
                     "UI\\SoundInfo\\MiscData.txt", "Units\\MiscGame.txt"]
        and bb(data, secs, 0x6F02A562, 10).hex() == "b90d000000e8444a0200",
        "FUN_6f02a560 槽 0xd 装载表 0x6fb592f8[0..3] 含 UI\\MiscUI.txt；FUN_6f02a5a0[+4]=Units\\MiscGame.txt")
    # UI\MiscUI.txt 有效源（War3Patch.mpq）全关键值核验
    pat_raw = misc_ui["War3Patch.mpq"]
    loc_raw = misc_ui["War3xLocal.mpq"]
    w3_raw = misc_ui["war3.mpq"]
    pat_sha = hashlib.sha256(pat_raw).hexdigest()
    chk("S2.miscui_sha",
        len(pat_raw) == 6348 and pat_sha == "d9ed958d99793d9cf54b85bc234dff6bbde7ed2bc4686e2d61642ebc24696f3b"
        and len(loc_raw) == 6345 and len(w3_raw) == 5843,
        "UI\\MiscUI.txt 生效源 War3Patch.mpq 6348B sha=%s（War3xLocal 6345B / war3 5843B）" % pat_sha)
    pat_txt = pat_raw.decode("utf-8-sig", "replace")
    kv = {}
    sec_cur = ""
    for ln in pat_txt.splitlines():
        s = ln.split("//", 1)[0].strip()
        if not s:
            continue
        if s.startswith("[") and s.endswith("]"):
            sec_cur = s[1:-1]
        elif "=" in s:
            k, v = s.split("=", 1)
            kv[(sec_cur, k.strip())] = v.strip().strip('"')
    chk("S2.miscui_fonttex", kv.get(("Misc", "FontTexture")) == "dfst-m3u.ttf",
        "[Misc] FontTexture=%r（war3/War3xLocal/War3Patch 三档同值）" % kv.get(("Misc", "FontTexture")))
    want_cf = {
        "ChatFontEnabled": "1", "ChatFontCount": "5",
        "ChatFont0": "Fonts\\dfst-m3u.ttf", "ChatFont1": "Fonts\\dffn_b31.ttf",
        "ChatFont2": "Fonts\\frizqt__.ttf", "ChatFont3": "Fonts\\tt5500m_.ttf",
        "ChatFont4": "Fonts\\DFHeiMd.ttf",
    }
    chk("S2.miscui_chatfonts", all(kv.get(("ChatFonts", k)) == v for k, v in want_cf.items()),
        "[ChatFonts] 5 档全符：0=dfst-m3u / 1=dffn_b31 / 2=frizqt__ / 3=tt5500m_ / 4=DFHeiMd")
    want_fh = {
        "ChatEditBar": "0.013", "ChatHistory": "0.011",
        "WorldFrameMessage": "0.015", "WorldFrameTopMessage": "0.024",
        "WorldFrameUnitMessage": "0.015", "WorldFrameChatMessage": "0.013",
        "ChatroomChatEditBox": "0.015", "ChatroomTextArea": "0.011",
        "BattleNetChatEditBox": "0.015", "BattleNetTeamChatEditBox": "0.015",
        "LeaderBoard": "0.007", "GlueToolTip": "0.011", "ListBoxItem": "0.013",
        "MapListBoxItem": "0.013", "ScoreScreenNormal": "0.011",
    }
    chk("S2.miscui_fontheights", all(kv.get(("FontHeights", k)) == v for k, v in want_fh.items()),
        "[FontHeights] 15 个核心字号键逐值命中（ChatEditBar=0.013 / ChatroomChatEditBox=0.015 / WorldFrameChatMessage=0.013 / ChatHistory=0.011）")
    # FUN_6f2a1f40 全镜像恰 7 站
    c_chatres = [a for a, _ in find_calls(data, secs, 0x6F2A1F40)]
    chk("S2.callers_chatres_7",
        c_chatres == [0x6F2A79E2, 0x6F2B7F68, 0x6F2BC1C9, 0x6F2BCE36, 0x6F34B23F, 0x6F37F5B2, 0x6F393E5D],
        "FUN_6f2a1f40（偏好 0x4e→ChatFonts→回退 MasterFont）全镜像恰 7 站："
        "CGlueMgr 预热/BNChat/BNTeam/屏11 GameChatroom/HUD WorldFrameChatMessage/HUD CChatEditBar/HUD ChatHistory")
    # CChatEditBar ctor FUN_6f37f380 & CChatEditBox ctor FUN_6f37f790 锚
    chk("S2.chateditbar_anchors",
        u32(data, secs, 0x6F37F3D1) == 0x6F98FCBC
        and cstr(data, secs, u32(data, secs, 0x6F37F4A6)) == "ChatEditBar"
        and cstr(data, secs, u32(data, secs, 0x6F37F4D8)) == "ChatFont"
        and u32(data, secs, 0x6F37F51B) == 0xFFCCAC12
        and bb(data, secs, 0x6F37F60E, 2).hex() == "6a7f"
        and u32(data, secs, 0x6F37F7A6) == 0x6F98FB7C,
        "CChatEditBar(vt 0x6f98fcbc)：[+0x1e4]标签=ChatFont@ChatEditBar(0.013)色0xffccac12；"
        "[+0x1e0]CChatEditBox(vt 0x6f98fb7c)=FUN_6f2a1f40@ChatEditBar(0.013)→FUN_6f0b0350＋MaxChars=127")
    # 屏 11 GameChatroom ChatEditBox 锚
    chk("S2.screen11_chateditbox",
        cstr(data, secs, u32(data, secs, 0x6F2BCE07)) == "ChatEditBox"
        and cstr(data, secs, u32(data, secs, 0x6F2BCE42)) == "ChatroomChatEditBox"
        and cstr(data, secs, u32(data, secs, 0x6F2BCEBC)) == "ChatroomTextArea",
        "屏 11 FUN_6f2bcd60：ChatEditBox→FUN_6f2a1f40＋FontHeights\\ChatroomChatEditBox(0.015)→FUN_6f0b0350（MaxChars=0xfe）")
    # CGameUI 四消息帧 + CLogDialog ChatHistory
    chk("S2.cgameui_msgs",
        cstr(data, secs, u32(data, secs, 0x6F34AF68)) == "WorldFrameMessage"
        and cstr(data, secs, u32(data, secs, 0x6F34B067)) == "WorldFrameTopMessage"
        and cstr(data, secs, u32(data, secs, 0x6F34B173)) == "WorldFrameUnitMessage"
        and cstr(data, secs, u32(data, secs, 0x6F34B282)) == "WorldFrameChatMessage"
        and cstr(data, secs, u32(data, secs, 0x6F393E69)) == "ChatHistory",
        "CGameUI 四消息帧（+0x3e4/+0x3f0/+0x3e8 走 MessageFont；+0x3ec WorldFrameChatMessage 走 FUN_6f2a1f40@0.013）＋ChatHistory@0.011")


def sec3(data, secs):
    p("\n## §3 问③ 两记核心勘误＋全 .text 代码建 CTextFrame（43＋3 站）逐帧普查")
    # 勘误一：DAT_6fbb9ca8 唯一写站 0x6f090bc0 ← CGlueMgr ctor 0x6f2a7951 ← FUN_6f2b7040
    refs_9ca8 = find_dword_refs(data, secs, 0x6FBB9CA8)
    chk("S3.errata_9ca8_count", len(refs_9ca8) == 36,
        "DAT_6fbb9ca8（a8 9c bb 6f）全镜像恰 36 处引用（E-0275③ 误搜 fb 漏检）")
    chk("S3.errata_9ca8_writer",
        bb(data, secs, 0x6F090BC0, 7).hex() == "890da89cbb6fc3"
        and find_calls(data, secs, 0x6F090BC0) == [(0x6F2A7951, "call")]
        and bb(data, secs, 0x6F2A78F9, 5).hex() == "b940702b6f",
        "唯一写站 0x6f090bc0: mov [0x6fbb9ca8], ecx；唯一调用站 CGlueMgr ctor 0x6f2a7951 传 FUN_6f2b7040")
    chk("S3.cb_6f2b7040",
        hashlib.sha256(bb(data, secs, 0x6F2B7040, 0x3B)).hexdigest()
        == "37c7625abae1293179db52676c5e4ae6f98b6ac3df6c839417edd003a741932c"
        and bb(data, secs, 0x6F2B7058, 5).hex() == "e873da0600",
        "FUN_6f2b7040（len 0x3b, sha=37c7625abae12931…）：0x6f2b7058 call FUN_6f324ad0(edx,0)→strncpy")
    # 勘误二：FUN_6f0280e0 读 Misc\FontTexture 经 FUN_6f175f20 覆写槽 0/1
    c_175f20 = [a for a, _ in find_calls(data, secs, 0x6F175F20)]
    chk("S3.errata_slot0_overwrite",
        c_175f20 == [0x6F028361, 0x6F028371, 0x6F175ECD, 0x6F175EDD]
        and cstr(data, secs, u32(data, secs, 0x6F028320)) == "FontTexture"
        and cstr(data, secs, u32(data, secs, 0x6F028326)) == "Misc",
        "FUN_6f175f20 全镜像恰 4 站：FUN_6f175e20(FRIZQT 0/1) 后被 FUN_6f0280e0(Misc\\FontTexture 0/1) 覆写")
    # 全 .text FUN_6f0a9560 43 站 + FUN_6f0a9000 3 站普查
    c_a9560 = find_calls(data, secs, 0x6F0A9560)
    c_a9000 = find_calls(data, secs, 0x6F0A9000)
    chk("S3.a9560_a9000_totals", len(c_a9560) == 43 and [a for a, _ in c_a9000] == [0x6F0A95B9, 0x6F0AC8A2, 0x6F289170],
        "FUN_6f0a9560 全 .text 恰 43 站（42 call＋1 jmp 0x6f08edd4）；FUN_6f0a9000 恰 3 站（6f0a9560/CListBoxItem/CTimerTextFrame）")
    # 按宿主分组并验证 4 类归属完整闭合
    hosts = {}
    for addr, kind in c_a9560:
        h = find_func_start(data, secs, addr)
        hosts.setdefault(h, []).append((addr, kind))
    class1_hosts = {
        0x6F288840, 0x6F292420, 0x6F292970, 0x6F292ED0, 0x6F293200, 0x6F293890,
        0x6F293C70, 0x6F294050, 0x6F294260, 0x6F294610, 0x6F294C90, 0x6F2998F0,
        0x6F2C4350, 0x6F2DDCC0, 0x6F2E67F0, 0x6F2E7B60, 0x6F2E9D40,
        0x6F37F380, 0x6F39CA70, 0x6F3BF490,
    }
    class2_hosts = {0x6F0AA8F0, 0x6F0AE290, 0x6F0B2010, 0x6F0B4DF0, 0x6F0B5C90}
    class3_hosts = {0x6F2A8CA0, 0x6F2BE270}
    factory_hosts = {0x6F08EDD0}
    all_classified = class1_hosts | class2_hosts | class3_hosts | factory_hosts
    chk("S3.hosts_28_exact",
        set(hosts.keys()) == all_classified
        and sum(len(hosts[h]) for h in class1_hosts) == 31
        and sum(len(hosts[h]) for h in class2_hosts) == 9
        and sum(len(hosts[h]) for h in class3_hosts) == 2
        and sum(len(hosts[h]) for h in factory_hosts) == 1,
        "28 宿主 43 站 100% 穷尽划分：类I 显式[Default]=20宿主31站／类II 控件内建走父链=5宿主9站／"
        "类III 裸建帧=2宿主2站（CMainMenu版本串→StandardFrameTemplate 0.015；CTitle→槽0 FontTexture 0.012）／工厂壳=1宿主1站")
    # CMainMenu 版本串（0x6f2be4e0）与 CTitle（0x6f2a8d2f）逐站字节核
    chk("S3.version_and_title",
        cstr(data, secs, u32(data, secs, 0x6F2BE4C2)) == "%d.%d.%d.%d"
        and cstr(data, secs, u32(data, secs, 0x6F2A8D99)) == "Warcraft III"
        and bb(data, secs, 0x6F2BE537, 2).hex() == "6a08"
        and bb(data, secs, 0x6F2BE544, 2).hex() == "6a02",
        "CMainMenu+0x24c 版本串（%d.%d.%d.%d 1.27.0.52240，FIXEDSIZE/JustH=RIGHT，零 SetFont，父=MainMenuFrame INHERITS StandardFrameTemplate）；"
        "CTitle（\"Warcraft III\"，零 SetFont，父=CTitle→CGlueMgr 无字体→槽0 FontTexture 0.012）")
    # 类 IV 唯一硬编码 FRIZQT__.TTF 特例 FUN_6f0ca1d0
    c_ca1d0 = [a for a, _ in find_calls(data, secs, 0x6F0CA1D0)]
    chk("S3.frizqt_sole_exception",
        c_ca1d0 == [0x6F18CBCE, 0x6F18CCF5, 0x6F18CD24]
        and len(find_dword_refs(data, secs, 0x6F95D410)) == 2,
        "\"FRIZQT__.TTF\" 全镜像仅 2 处引用（0x6f175ebb 被 FontTexture 覆写；0x6f0ca25e FUN_6f0ca1d0 仅由 0x6f18cbce/ccf5/cd24 控制台消息队列调用）")
    # 附全量 28 宿主汇总表（机械记录）
    p("\n### 全 .text FUN_6f0a9560 28 宿主 43 站分类明细")
    for h in sorted(hosts):
        cat = ("类I-显式Skin" if h in class1_hosts else
               "类II-控件内建父链" if h in class2_hosts else
               "类III-裸建帧父链" if h in class3_hosts else "工厂壳")
        p("  0x%08x [%s] (%dx): %s" % (h, cat, len(hosts[h]), ", ".join("0x%08x(%s)" % x for x in hosts[h])))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    data, secs = load_pe(GAME_DLL)
    eff, blobs, counts, misc_ui = load_all_4mpq()
    p("# MENU-EV9（E-0334 增补）静态字节钉＋4-MPQ 语料全量普查")
    sec0(data)
    sec1(data, secs, eff, blobs, counts)
    sec2(data, secs, misc_ui)
    sec3(data, secs)
    text = "\n".join([*BUF, "", "-- 自检 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"])]) + "\n"
    if not args.write and not args.check:
        print(text, end="")
    if args.write:
        if STATE["fail"]:
            print(text, end="")
            print("-- 有败，拒写摘要", file=sys.stderr)
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("-- 摘要已写 %s (%dB, sha256=%s, %d/%d PASS)" % (
            SUMMARY_OUT, len(text.encode("utf-8")), sha, STATE["pass"], STATE["pass"] + STATE["fail"]))
    if args.check:
        want = open(SUMMARY_OUT, "rb").read()
        got = text.encode("utf-8")
        if want != got:
            print("-- --check 不一致（在档 %dB vs 本次 %dB）" % (len(want), len(got)), file=sys.stderr)
            return 1
        print("-- --check 逐字节一致 (sha256=%s, %d/%d PASS)" % (
            hashlib.sha256(got).hexdigest(), STATE["pass"], STATE["pass"] + STATE["fail"]))
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
