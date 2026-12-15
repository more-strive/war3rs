# -*- coding: utf-8 -*-
"""
probe_prefs_fontflag_ev.py — PREFS-FONTFLAG-EV（e0287 增补 P，2026-12-16）字体旗位名＋[FontHeights]
ChatroomHeaders 语料数值闭合窗
承接 e0287 增补 L 沿留⑤ → 增补 M 沿留③ → 增补 O 沿留④ 接转件：
  §0 目标二进制（War3.exe / Game.dll）身份锚
  §1 位名面：FontFlags 八名表 0x6f959c98 复钉全 8 名（E-0111 事实③ join）＋strtok 分隔串＋
      势力标题帧字体旗写站族字节（增补 L 事实㊿ c-flags 继承复钉＋rel32 靶解析）＋色站族 join 锚
  §2 消费面：FUN_6f0a9490 旗标块解引位测试原语体 0x1A 字节（新钉：测试源＝[帧+0x1f0]->flags 非
      合成值）＋slot66 FUN_6f0aa2d0 体 push+call→6f0a9490 恰 2 站 {0x80,0x200}（无 0x100）＋
      FUN_6f0a93e0 置旗原语体头（|=（mask|old|arg）＋delta→FUN_6f0a9e70＋脏位 [esi+0x224]=1）
  §3 语料面：UI\\MiscUI.txt [FontHeights] ChatroomHeaders=0.011 三版本同值（新证；三 sha 继承
      复钉）＋原行注释 "team headers in the pre-game chatroom"＋读站字节复钉＋0.003f 高加项位型
      0x3b449ba6@0x6f97b458（join）＋EV9 15 核心键子集继承复钉
用法：
  python -I evidence/parsers/probe_prefs_fontflag_ev.py            # stdout
  python -I evidence/parsers/probe_prefs_fontflag_ev.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/probe_prefs_fontflag_ev.py --check    # 与在档摘要逐字节比对
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "prefs-fontflag-ev.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import probe_e0130_mpq_effective as e130  # noqa: E402
import probe_e0167_fdf_panels as mpqmod  # noqa: E402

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


D, SECS = load_pe(GAME_DLL)
DW, SECSW = load_pe(WAR3_EXE)


def va2off(va, dd=None, ss=None):
    dd = D if dd is None else dd
    ss = SECS if ss is None else ss
    for _, sva, vsize, raw, rsize in ss:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def sha_exe(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def rel32_target(call_va):
    b = bb(call_va, 5)
    assert b[0] == 0xE8, ("非 E8 站", hex(call_va), b.hex())
    rel = struct.unpack_from("<i", b, 1)[0]
    return (call_va + 5 + rel) & 0xFFFFFFFF


def cstr_at(va, maxn=160):
    off = va2off(va)
    end = D.find(b"\0", off, off + maxn)
    return D[off:end].decode("latin-1", "replace") if end != -1 else ""


def u32(va):
    return struct.unpack_from("<I", D, va2off(va))[0]


def h(b):
    return b.hex()


# ---------------------------------------------------------------- §0
def sec0():
    p("\n## §0 目标身份锚")
    w = sha_exe(WAR3_EXE)
    g = sha_exe(GAME_DLL)
    chk("S0.war3_sha", w == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % w)
    chk("S0.game_sha", g == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % g)


# ---------------------------------------------------------------- §1 位名面
FONTFLAGS_TABLE_VA = 0x6F959C98
EXPECTED_PAIRS = [
    ("FIXEDSIZE", 0x8),
    ("PASSWORDFIELD", 0x100),
    ("FIXEDCOLOR", 0x10),
    ("NONPROPORTIONAL", 0x20),
    ("HIGHLIGHTONMOUSEOVER", 0x200),
    ("NOWRAP", 0x1),
    ("IGNORECOLORCODES", 0x1000),
    ("IGNORENEWLINES", 0x2000),
]


def sec1():
    p("\n## §1 位名面：FontFlags 八名表＋strtok 分隔串＋势力标题帧写站族（join 增补 L 事实㊿）")
    tab = bb(FONTFLAGS_TABLE_VA, 64)
    pairs = []
    for i in range(8):
        name_ptr, flag = struct.unpack_from("<II", tab, 8 * i)
        pairs.append((cstr_at(name_ptr), flag))
    chk("S1.table_pairs", pairs == EXPECTED_PAIRS,
        "八名表 0x6f959c98 全 8 {名,旗标位} 对（E-0111 事实③ join 复钉）：%s" %
        ", ".join("%s=0x%x" % (n, f) for n, f in pairs))
    chk("S1.verdict_names",
        dict(pairs).get("HIGHLIGHTONMOUSEOVER") == 0x200 and dict(pairs).get("FIXEDSIZE") == 0x8,
        "本窗裁定位名：字体旗 0x200=HIGHLIGHTONMOUSEOVER（表[4]）、0x8=FIXEDSIZE（表[0]）")
    chk("S1.table_raw", h(tab) ==
        "d89c956f08000000e49c956f00010000f49c956f10000000"
        "009d956f20000000" + "049c956f00020000" + "6497956f01000000"
        "109d956f00100000" + "249d956f00200000",
        "八名表 64B 原字节钉：%s" % h(tab))
    chk("S1.strtok_sep", bb(0x6F956D8C, 4) == b"\x20\x7c\x00\x00",
        "FUN_6f081920 strtok 分隔串 @0x6f956d8c = ' |'（空格+竖线，E-0111 join）")
    # 写站族：c-flags（增补 L c-flags 探针钉继承复钉）
    cf = bb(0x6F299C0D, 0x15)
    chk("S1.cflags_bytes", h(cf) == "68000200008bcee8c7f7e0ff6a088bcee8bef7e0ff",
        "势力标题帧字体旗站 0x6f299c0d–c22：push 0x200；mov ecx,esi；call；push 8；mov ecx,esi；call")
    t1 = rel32_target(0x6F299C14)
    t2 = rel32_target(0x6F299C1D)
    chk("S1.cflags_targets", t1 == 0x6F0A93E0 and t2 == 0x6F0A93E0,
        "两 call 靶 0x%08x/0x%08x = FUN_6f0a93e0（置旗原语·E-0224 APPLY 序既档）" % (t1, t2))
    # 色站族 join 锚（主色/高亮色/禁用色 imm32）
    mc = bb(0x6F299BCB, 10)
    hl = bb(0x6F299BE3, 10)
    dis = bb(0x6F299BFB, 10)
    chk("S1.color_stations",
        h(mc) == "c78508ffffff12d3feff" and h(hl) == "c78508ffffffffff" + "ffff"
        and h(dis) == "c78508ffffff666666ff",
        "色站族 mov [ebp-0xf8],imm32：主色 0xfffed312／高亮色 0xffffffff／禁用色 0xff666666"
        "（增补 L 事实㊿ 表 join；高亮色即 HIGHLIGHTONMOUSEOVER 生效时的替换色）")
    # 影偏 imm32 join 锚
    sh = bb(0x6F299C22, 0x27)
    chk("S1.shadow_imms",
        "c785bcfeffff6f12833a" in h(sh) and "c785c0feffff6f1283ba" in h(sh),
        "影偏对 mov [ebp-0x144],0x3a83126f(+0.001)／mov [ebp-0x140],0xba83126f(-0.001)（join）")


# ---------------------------------------------------------------- §2 消费面
def sec2():
    p("\n## §2 消费面：FUN_6f0a9490 旗标块解引位测试＋slot66 两测试站＋FUN_6f0a93e0 置旗原语体")
    body = bb(0x6F0A9490, 0x1A)
    chk("S2.a9490_body", h(body) == "558bec8b81f00100008b1033c02355083b55080f94c05dc20400",
        "FUN_6f0a9490 体 0x1A=26B：mov eax,[ecx+0x1f0]→mov edx,[eax]（块[0]=flags）→and edx,"
        "[ebp+8]→cmp edx,[ebp+8]→sete al→ret 4＝测试源=旗标块解引非合成值（本窗新钉）")
    # slot66 体两测试站
    st200 = bb(0x6F0AA37C, 0x10)
    chk("S2.slot66_200_station",
        h(st200) == "6800020000e80af1ffff" + "85c0740d" + "6a10",
        "slot66 高亮支站 0x6f0aa37c：push 0x200；call FUN_6f0a9490；test eax,eax；je +0xd（跳过高亮"
        "支）；push 0x10（态门 FUN_6f0be360(0x10) 首参）＝0x200 真才走态门（本窗新钉）")
    chk("S2.slot66_200_target", rel32_target(0x6F0AA381) == 0x6F0A9490,
        "0x200 测试 call 靶 = FUN_6f0a9490")
    st80 = bb(0x6F0AA356, 0x0E)
    chk("S2.slot66_80_station",
        h(st80) == "6880000000e830f1ffff" + "85c07408",
        "slot66 禁用标记站 0x6f0aa356：push 0x80；call FUN_6f0a9490；test；je +8（E-0224 禁用色"
        "标记位 join）")
    chk("S2.slot66_80_target", rel32_target(0x6F0AA35B) == 0x6F0A9490,
        "0x80 测试 call 靶 = FUN_6f0a9490")
    # slot66 体 push+call→6f0a9490 全普查：恰 2 站且无 0x100（PASSWORDFIELD 不在此体）
    sl_start, sl_len = 0x6F0AA2D0, 0x1400
    sl = bb(sl_start, sl_len)
    hits = []
    for i in range(len(sl) - 10):
        if sl[i] == 0x68 and sl[i + 5] == 0xE8:
            imm = struct.unpack_from("<I", sl, i + 1)[0]
            tgt = (sl_start + i + 10 + struct.unpack_from("<i", sl, i + 6)[0]) & 0xFFFFFFFF
            if tgt == 0x6F0A9490:
                hits.append((hex(sl_start + i), imm))
    chk("S2.slot66_census", hits == [("0x6f0aa356", 0x80), ("0x6f0aa37c", 0x200)],
        "slot66 体 push+call→FUN_6f0a9490 恰 2 站 {0x80,0x200}＝无 0x100（PASSWORDFIELD 不在"
        "色三态挑支·E-0224 重建路既档）")
    # 置旗原语体头：|=（mask|old|arg）＋delta 通知＋脏位
    head = bb(0x6F0A93E0, 0x30)
    chk("S2.a93e0_head",
        h(head) == "558bec568bf18b86f00100008b108b48040bca0b4d08890833ca7408518bcee86c0a00"
                   "00c7862402000001000000c786",
        "FUN_6f0a93e0 体头 0x2E=46B：mov eax,[esi+0x1f0]→edx=[eax](old)→ecx=[eax+4](mask)→"
        "or ecx,edx→or ecx,[ebp+8]→mov [eax],ecx＝块[0] flags|=(mask|old|arg)（E-0224「|= 入参|"
        "块[1]」字节级坐实）；xor ecx,edx; je +8＝delta 零跳过通知（本窗新钉）")
    chk("S2.a93e0_delta_target", rel32_target(0x6F0A93FF) == 0x6F0A9E70,
        "delta 通知 call 靶 = FUN_6f0a9e70（E-0224「delta→FUN_6f0a9e70」join）")
    chk("S2.a93e0_dirty", h(bb(0x6F0A9404, 10)) == "c7862402000001000000",
        "置旗后脏位写 mov dword [esi+0x224],1（旗标缓存脏位·E-0224 +0x224 域 join）")


# ---------------------------------------------------------------- §3 语料面
def sec3():
    p("\n## §3 语料面：UI\\MiscUI.txt [FontHeights] ChatroomHeaders 数值（本窗新证）")
    tables = None
    import importlib.util as ilu

    def load_mod(fname, asname):
        path = os.path.join(HERE, fname)
        spec = ilu.spec_from_file_location(asname, path)
        mod = ilu.module_from_spec(spec)
        mod.__file__ = path
        spec.loader.exec_module(mod)
        return mod

    e334 = load_mod("probe_e0334_menu_text_fonts_emu.py", "pff_e334")
    ev10 = load_mod("menu-ev10-static-corpus.py", "pff_ev10")
    parse_font_heights = ev10.parse_font_heights
    tables = e334.load_explode_tables()
    ar_w3 = e130.Arch("war3.mpq", 0, os.path.join(DATA_DIR, "war3.mpq"))
    ar_x = e130.Arch("War3x.mpq", 1, os.path.join(DATA_DIR, "War3x.mpq"))
    ar_loc = mpqmod.Archive(os.path.join(DATA_DIR, "War3xLocal.mpq"))
    ar_pat = mpqmod.Archive(os.path.join(DATA_DIR, "War3Patch.mpq"))

    def mui(ar, is_e130):
        if is_e130:
            r = ar.read_file(b"UI\\MiscUI.txt")
            return r[0] if isinstance(r, tuple) else r
        raw, _ = e334.read_any(ar, "UI\\MiscUI.txt", tables)
        return raw

    ver = {}
    for mname, ar, is_e130 in (("war3.mpq", ar_w3, True), ("War3x.mpq", ar_x, True),
                               ("War3xLocal.mpq", ar_loc, False),
                               ("War3Patch.mpq", ar_pat, False)):
        raw = mui(ar, is_e130)
        ver[mname] = None if raw is None else (hashlib.sha256(raw).hexdigest(), len(raw), raw)
    chk("S3.x_absent", ver["War3x.mpq"] is None, "War3x.mpq 无 MiscUI.txt（E-0334 B.1 join）")
    chk("S3.war3_sha",
        ver["war3.mpq"][0] == "2e639b077943576a93c3eb19cc0f80b6cdbb903326682d706a9e618e5f1b6468"
        and ver["war3.mpq"][1] == 5843,
        "war3.mpq 版 5843B sha 复钉符（E-0334 B.1 join）")
    chk("S3.loc_sha",
        ver["War3xLocal.mpq"][0] == "24124c19d3281ad4dddcc1aba44216ee80932edd897fee6b4f846d0f1a425cc3"
        and ver["War3xLocal.mpq"][1] == 6345,
        "War3xLocal 版 6345B sha 复钉符（E-0334 B.1 join）")
    chk("S3.patch_sha",
        ver["War3Patch.mpq"][0] == "d9ed958d99793d9cf54b85bc234dff6bbde7ed2bc4686e2d61642ebc24696f3b"
        and ver["War3Patch.mpq"][1] == 6348,
        "War3Patch 版 6348B sha 复钉符（生效源·E-0334 B.1 join）")
    fh = {}
    for mname in ("war3.mpq", "War3xLocal.mpq", "War3Patch.mpq"):
        fh[mname] = dict(parse_font_heights(ver[mname][2].decode("utf-8-sig", "replace")))
    allv = {fh[m].get("ChatroomHeaders") for m in fh}
    chk("S3.chatroomheaders_value", allv == {"0.011"},
        "ChatroomHeaders=0.011 三版本同值（本窗新证·E-0334 B.2 42 键在谱数值首读）：%s" %
        {m: fh[m].get("ChatroomHeaders") for m in fh})
    line_ok = True
    for mname in fh:
        txt = ver[mname][2].decode("utf-8-sig", "replace")
        ln = [x for x in txt.splitlines() if x.startswith("ChatroomHeaders")]
        if not (len(ln) == 1 and ln[0].strip().startswith("ChatroomHeaders=0.011")
                and "team headers in the pre-game chatroom" in ln[0]):
            line_ok = False
    chk("S3.raw_line_comment", line_ok,
        "三版本原行均 ChatroomHeaders=0.011＋注释 'team headers in the pre-game chatroom'"
        "（原版自带业务名佐证·本窗新录）")
    # EV9 15 核心键子集继承复钉（join）
    core = {"ChatEditBar": "0.013", "ChatroomChatEditBox": "0.015", "ChatroomTextArea": "0.011",
            "ChatHistory": "0.011", "GlueToolTip": "0.011", "ListBoxItem": "0.013"}
    ok = all(fh["War3Patch.mpq"].get(k) == v for k, v in core.items())
    chk("S3.join_core_vals", ok,
        "EV9 15 核心键子集继承复钉（E-0334 B.4 值 join）：%s" %
        {k: fh["War3Patch.mpq"].get(k) for k in core})
    # 读站字节＋高加项位型（join）
    rd = bb(0x6F299B45, 0x29)
    chk("S3.read_station_bytes",
        h(rd) == "8b0db88fb66f8bf06a00ba8c9f976f89b5c4feffffe89107d9ffd80558b4976f518d8eb4000000d91c",
        "ChatroomHeaders 读站 0x6f299b45–66：mov ecx,[0x6fb68fb8](节 cell)→mov esi,eax→push 0"
        "（缺省 0.0f）→mov edx,0x6f979f8c('ChatroomHeaders')→call FUN_6f02a2f0（增补 L 事实㊿ join）")
    chk("S3.read_station_call", rel32_target(0x6F299B5A) == 0x6F02A2F0,
        "读站 call 靶 = FUN_6f02a2f0（偏好浮点读器·E-0223 事实④既档）")
    bits = u32(0x6F97B458)
    fval = struct.unpack("<f", struct.pack("<I", bits))[0]
    chk("S3.fadd_bits", bits == 0x3B449BA6 and abs(fval - 0.003) < 1e-9,
        "fadd 位型 0x6f97b458=0x3b449ba6(+0.003f 高加项·增补 L 浮点钉 join)；"
        "生效标题高=0.011+0.003=0.014（UI 域）")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    p("# PREFS-FONTFLAG-EV（e0287 增补 P·menu 台账 R421·2026-12-16）零桥字节钉＋MPQ 语料直读摘要")
    p("# 面：字体旗 0x200／8 位名（HIGHLIGHTONMOUSEOVER／FIXEDSIZE）＋[FontHeights] ChatroomHeaders"
      " 语料数值闭合")
    sec0()
    sec1()
    sec2()
    sec3()
    p("\n总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            raise SystemExit("存在 FAIL，拒绝写摘要")
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("written:", SUMMARY_OUT)
        print(out.splitlines()[-1])
    elif args.check:
        with open(SUMMARY_OUT, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        same = old == out
        print("check same =", same)
        if not same:
            import difflib
            for ln in list(difflib.unified_diff(old.splitlines(), out.splitlines(),
                                                lineterm=""))[:40]:
                print(ln)
        raise SystemExit(0 if same else 1)
    else:
        print(out)


if __name__ == "__main__":
    main()
