# -*- coding: utf-8 -*-
"""
menu-ev9-emu.py — MENU-EV9（E-0334 增补，2026-12-08）Unicorn 真字节执行对拍
各节使用独立 Machine（避免同址重复挂钩）；基础设施复用 probe_e0334_menu_text_fonts_emu.py：
  E1  FUN_6f090bc0 写 [0x6fbb9ca8]=0x6f2b7040 ＋ FUN_6f2b7040（命中/未命中/空串）＋
      FUN_6f0959a0 四门组合真字节（DecorateFileNames × FrameFont × 回调非零）
  E2  FUN_6f06ea10（FRAME INHERITS 拷贝 StandardFrameTemplate→屏根 def）→ FUN_6f0959a0
      → 真字节父链 FUN_6f0999b0/FUN_6f0999d0（含真字节 FUN_6f17fb40/FUN_6f0cf000/FUN_6f78a2d0）：
      屏 8/3/版本串（Y=600→15px/0.015f；Y=768→19px/0.01484375f）vs EditTextHeight(FUN_6f0854e0→FUN_6f0b0500)
      分支 1 压倒 vs 无模板裸根（CTitle）分支 4 落 0.012f
  E3  FUN_6f153e10（sprintf "Fonts\\%s"）＋ FUN_6f175da0 槽 0/1 覆写真字节（FRIZQT→Misc\\FontTexture dfst，
      释放旧柄＋写入新柄，FUN_6f175f00/FUN_6f175f10 真字节读出）
  E4  FUN_6f2a1f40（偏好 0x4e→FUN_6f2a1ee0→ChatFonts→回退 MasterFont）真字节 4 支
  E5  CChatEditBar ctor FUN_6f37f380 真字节全链（含真字节 CChatEditBox ctor FUN_6f37f790→FUN_6f288fa0→
      FUN_6f0ae290、真字节 FUN_6f0b0350 写入全部 8 内建帧 +0x30 且 +0x34=0、真字节 FUN_6f0ae8a0 4 帧旗标）
用法：
  python -I evidence/parsers/menu-ev9-emu.py [--write|--check]
"""
import argparse
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "menu-ev9-emu.txt")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import probe_e0334_menu_text_fonts_emu as e334  # noqa: E402
from uc_emu32 import xr  # noqa: E402

r32, rf32, w32, wf32, bits, cstr = e334.r32, e334.rf32, e334.w32, e334.wf32, e334.bits, e334.cstr

STATE = {"pass": 0, "fail": 0}
BUF = []
STUBS = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def quiet_boot():
    class _R:
        def check(self, c, l, d=""):
            if not c:
                raise RuntimeError("boot fail: %s %s" % (l, d))
    return e334.boot(GAME_DLL, _R())


def put_cstr(m, s):
    b = s.encode("latin-1") + b"\0"
    ptr = m.alloc(len(b))
    m.mu.mem_write(ptr, b)
    return ptr


def put_rcstr(m, rc_va, s):
    """写 RCString 节点：[rc+8]=node，[node+4]=1，[node+0x1c]=cstr（FUN_6f0516f0/6f0512e0 真字节直读）。"""
    node = m.alloc(0x28)
    w32(m, node + 4, 1)
    w32(m, node + 0x1C, put_cstr(m, s))
    w32(m, rc_va + 8, node)
    return node


def make_handle_with_px(m, px_h):
    """合成句柄 h：[h+0x20]=CGxFont，[CGxFont+0x1b0]=px_h（供真字节 FUN_6f17fb40→FUN_6f0cf000 读取）。"""
    gx = m.alloc(0x1E0)
    w32(m, gx + 0x1B0, px_h)
    w32(m, gx + 0xA4, px_h)
    h = m.alloc(0x30)
    w32(m, h + 0x20, gx)
    return h


def hook_skin(m, table, log):
    def impl(mc, ab):
        key = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX))
        val = table.get(key)
        log.append((key, val))
        return 0, put_cstr(mc, val) if val is not None else 0
    m.add_func_hook(0x6F324AD0, impl)


def hook_sprintf(m):
    """Storm!578 / 0x6f1205d4 简易 snprintf 替身：支持 %s\\%s 与 %s%u（cdecl：调方 add esp）。"""
    def impl(mc, ab):
        dst, cap, fmt = r32(mc, ab), r32(mc, ab + 4), cstr(mc, r32(mc, ab + 8))
        if fmt == "%s\\%s":
            out = "%s\\%s" % (cstr(mc, r32(mc, ab + 12)), cstr(mc, r32(mc, ab + 16)))
        elif fmt == "%s%u":
            out = "%s%u" % (cstr(mc, r32(mc, ab + 12)), r32(mc, ab + 16))
        else:
            out = fmt
        raw = out.encode("latin-1")[:max(0, cap - 1)] + b"\0"
        mc.mu.mem_write(dst, raw)
        return 0, len(raw) - 1
    m.add_func_hook(0x6F1205D4, impl)


def sec_e1():
    p("\n## E1. FUN_6f090bc0 → FUN_6f2b7040 → FUN_6f0959a0 真字节闭环")
    m = quiet_boot()
    skin_log, sf_log = [], []
    hook_skin(m, {"MasterFont": "Fonts\\dfst-m3u.ttf"}, skin_log)

    def sf_hook(mc, ab):
        sf_log.append((mc.mu.reg_read(xr.UC_X86_REG_ECX), cstr(mc, r32(mc, ab)), bits(rf32(mc, ab + 4)), r32(mc, ab + 8)))
        return 3, 0
    m.add_func_hook(0x6F09CE60, sf_hook)

    # 1. FUN_6f090bc0 安装 FUN_6f2b7040
    m.call(0x6F090BC0, ecx=0x6F2B7040)
    chk("E1.install_9ca8", r32(m, 0x6FBB9CA8) == 0x6F2B7040, "[0x6fbb9ca8]=0x%08x" % r32(m, 0x6FBB9CA8))

    # 2. FUN_6f2b7040 命中/未命中/空串三支
    buf = m.alloc(0x104)
    m.call(0x6F2B7040, args=(buf, 0x104), ecx=put_cstr(m, "MainMenuFrame"), edx=put_cstr(m, "MasterFont"))
    chk("E1.cb_hit", cstr(m, buf) == "Fonts\\dfst-m3u.ttf" and skin_log == [("MasterFont", "Fonts\\dfst-m3u.ttf")],
        "FUN_6f2b7040 命中：%r" % cstr(m, buf))
    skin_log.clear()
    m.mu.mem_write(buf, b"XXXX\0")
    m.call(0x6F2B7040, args=(buf, 0x104), ecx=put_cstr(m, "MainMenuFrame"), edx=put_cstr(m, "MissingKey"))
    chk("E1.cb_miss", cstr(m, buf) == "" and skin_log == [("MissingKey", None)], "未命中支：*buf=0")
    skin_log.clear()
    m.mu.mem_write(buf, b"YYYY\0")
    m.call(0x6F2B7040, args=(buf, 0x104), ecx=put_cstr(m, "MainMenuFrame"), edx=put_cstr(m, ""))
    chk("E1.cb_empty", cstr(m, buf) == "" and skin_log == [], "空键支：不调 skin，*buf=0")

    # 3. FUN_6f0959a0 四门组合
    frame = m.alloc(0x180)
    d = m.alloc(0x120)
    put_rcstr(m, d + 0x1C, "MainMenuFrame")
    put_rcstr(m, d + 0x74, "MasterFont")
    wf32(m, d + 0x8C, 0.015)
    w32(m, d + 0x94, 0)
    # 3a: Decorate=1, FrameFont=1, cb=6f2b7040
    w32(m, d + 0x54, 1)
    w32(m, d + 0x50, 4)
    sf_log.clear(), skin_log.clear()
    m.call(0x6F0959A0, ecx=d, edx=frame)
    chk("E1.apply_dec1_ff1", sf_log == [(frame, "Fonts\\dfst-m3u.ttf", bits(0.015), 0)],
        "Decorate=1 ∧ FrameFont=1 → 回调解析后 SetFont(\"Fonts\\dfst-m3u.ttf\", 0.015, 0)")
    # 3b: Decorate=0, FrameFont=1
    w32(m, d + 0x54, 0)
    sf_log.clear(), skin_log.clear()
    m.call(0x6F0959A0, ecx=d, edx=frame)
    chk("E1.apply_dec0_ff1", sf_log == [(frame, "MasterFont", bits(0.015), 0)] and skin_log == [],
        "Decorate=0 ∧ FrameFont=1 → 跳过回调，原样传 \"MasterFont\"")
    # 3c: Decorate=1, FrameFont=0（+0x50 bit2 清）
    w32(m, d + 0x54, 1)
    w32(m, d + 0x50, 0)
    sf_log.clear(), skin_log.clear()
    m.call(0x6F0959A0, ecx=d, edx=frame)
    chk("E1.apply_dec1_ff0", sf_log == [],
        "Decorate=1 ∧ FrameFont=0 → 不调 SetFont（无 FrameFont 帧不经此路写 +0x30）")
    # 3d: 回调=0, Decorate=1, FrameFont=1
    m.call(0x6F090BC0, ecx=0)
    w32(m, d + 0x50, 4)
    sf_log.clear(), skin_log.clear()
    m.call(0x6F0959A0, ecx=d, edx=frame)
    chk("E1.apply_cb0", sf_log == [(frame, "MasterFont", bits(0.015), 0)] and skin_log == [],
        "[0x6fbb9ca8]=0 时跳过回调，原样传 \"MasterFont\"")
    STUBS.append("E1：FUN_6f324ad0（表替身）、FUN_6f09ce60（捕获替身）；FUN_6f090bc0/6f2b7040/6f0959a0/6f0516f0 均真字节")


def sec_e2():
    p("\n## E2. FUN_6f06ea10（INHERITS）→ FUN_6f0959a0 → 父链 FUN_6f0999b0/6f0999d0 端到端真字节")
    skin_log, created = [], []

    def mk_font(mc, ab):
        name = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX))
        flags = mc.mu.reg_read(xr.UC_X86_REG_EDX)
        h_ui = rf32(mc, ab)
        y = r32(mc, 0x6FBBD358)
        px = int(h_ui / 0.6 * y + 0.5)
        hdl = make_handle_with_px(mc, px)
        created.append((name, flags, bits(h_ui), y, px, hdl))
        return 1, hdl

    m2 = quiet_boot()
    m2.add_func_hook(0x6F04F1A0, e334.ret0(0))
    m2.add_func_hook(0x6F17F870, mk_font)
    hook_skin(m2, {"MasterFont": "Fonts\\dfst-m3u.ttf"}, skin_log)
    m2.call(0x6F090BC0, ecx=0x6F2B7040)
    # 置全局槽 0 合成柄 0x11110000（代表 Misc\FontTexture dfst@0.012）
    w32(m2, 0x6FBE3B74, 0x11110000)

    # 1. 构造 StandardFrameTemplate def，用真字节 FUN_6f075cb0 设 FrameFont "MasterFont", 0.015, 0
    # 注意 FUN_6f075cb0 内部调 FUN_6f051310（串池 intern），此处直接写 RCString 节点并让 FUN_6f06ea10 真字节拷贝
    tpl = m2.alloc(0x120)
    put_rcstr(m2, tpl + 0x74, "MasterFont")
    w32(m2, tpl + 0x50, 4)
    w32(m2, tpl + 0x54, 1)
    wf32(m2, tpl + 0x8C, 0.015)
    w32(m2, tpl + 0x94, 0)
    # 目标屏根 def（如 LocalMultiplayerJoin / MainMenuFrame / OptionsMenu）
    scr_def = m2.alloc(0x120)
    put_rcstr(m2, scr_def + 0x1C, "LocalMultiplayerJoin")
    m2.call(0x6F06EA10, ecx=scr_def, edx=tpl)
    chk("E2.inherits_copy",
        r32(m2, scr_def + 0x50) == 4 and r32(m2, scr_def + 0x54) == 1
        and bits(rf32(m2, scr_def + 0x8C)) == bits(0.015) and r32(m2, scr_def + 0x94) == 0
        and cstr(m2, r32(m2, r32(m2, scr_def + 0x74 + 8) + 0x1C)) == "MasterFont",
        "FUN_6f06ea10 真字节拷贝 StandardFrameTemplate→屏根 def：+0x50=4/+0x54=1/+0x8c=0.015/+0x74=\"MasterFont\"")

    # 2. 在 Y=600 下跑真字节 FUN_6f0959a0 → FUN_6f09ce60 → FUN_6f099ac0 → mk_font
    w32(m2, 0x6FBBD358, 600)
    scr = e334.new_parent(m2)
    created.clear()
    m2.call(0x6F0959A0, ecx=scr_def, edx=scr)
    hdl600 = r32(m2, scr + 0x30)
    chk("E2.root_setfont_600",
        len(created) == 1 and created[0][0] == "Fonts\\dfst-m3u.ttf" and created[0][4] == 15
        and hdl600 == created[0][5] and r32(m2, scr + 0x34) == 0,
        "Y=600 屏根 FUN_6f0959a0 真字节：+0x30=dfst(15px)、+0x34=0")

    # 3. 构造屏 8 编辑框 5 层父链（+0x254 → scroll → editbox → panel → scr → NULL）
    panel = e334.new_parent(m2)
    w32(m2, panel + 0x20, scr)
    eb = e334.new_parent(m2)
    w32(m2, eb + 0x20, panel)
    scroll = e334.new_parent(m2)
    w32(m2, scroll + 0x20, eb)
    t254 = e334.new_parent(m2)
    w32(m2, t254 + 0x20, scroll)

    def f32(x):
        return struct.unpack("<f", struct.pack("<f", x))[0]

    def model_fb40(px, y):
        # FUN_6f0cf000: f32(px) / f32(y) → FUN_6f78a2d0: × 0.6f (0x3f19999a)
        return f32(f32(f32(px) / f32(y)) * f32(0.6))

    got_h_600 = e334.height_of(m2, t254)
    got_f_600 = m2.call(0x6F0999B0, ecx=t254)[0]
    want_h_600 = model_fb40(15, 600)
    chk("E2.chain_600_stdroot",
        got_f_600 == hdl600 and bits(got_h_600) == bits(want_h_600) == 0x3C75C290,
        "场景A(Y=600 屏8/3/版本串)：父链止于屏根分支2 → 柄=dfst(15px)、高=f32(f32(15/600)*0.6f)=0x%08x (%.9f)"
        % (bits(got_h_600), got_h_600))

    # 4. Y=768 像素量化回算验证（f32(f32(19/768)*0.6f) = 0x3c733334 — 区别于字面 0.015f=0x3c75c28f）
    w32(m2, 0x6FBBD358, 768)
    m2.call(0x6F0959A0, ecx=scr_def, edx=scr)
    hdl768 = r32(m2, scr + 0x30)
    got_h_768 = e334.height_of(m2, t254)
    want_h_768 = model_fb40(19, 768)
    chk("E2.chain_768_quantized",
        created[-1][4] == 19 and bits(got_h_768) == bits(want_h_768) == 0x3C733334 and bits(got_h_768) != bits(0.015),
        "场景A'(Y=768)：px=19 → 真字节 FUN_6f17fb40 回算 f32(f32(19/768)*0.6f) = %.9f (0x%08x ≠ 0.015f)"
        % (got_h_768, bits(got_h_768)))

    # 5. EditTextHeight（真字节 FUN_6f0854e0 + FUN_6f09cea0 模拟 FUN_6f0b0500 落 +0x254+0x34=0.018）→ 分支 1 压倒父链 0.015
    ed_def = m2.alloc(0x200)
    m2.call(0x6F0854E0, args=(bits(0.018),), ecx=ed_def)
    chk("E2.eth_def_write", r32(m2, ed_def + 0x190) == 0x20 and bits(rf32(m2, ed_def + 0x1D4)) == bits(0.018),
        "FUN_6f0854e0 真字节写 def+0x190=0x20、def+0x1d4=0.018f")
    m2.call(0x6F09CEA0, args=(bits(rf32(m2, ed_def + 0x1D4)),), ecx=t254)
    got_h_eth = e334.height_of(m2, t254)
    got_f_eth = m2.call(0x6F0999B0, ecx=t254)[0]
    chk("E2.eth_override",
        bits(got_h_eth) == bits(0.018) and got_f_eth == hdl768,
        "场景D(EditTextHeight=0.018)：分支1压倒父链 → 高=0.018f (0x%08x)、柄仍走父链=屏根" % bits(got_h_eth))

    # 6. 无 StandardFrameTemplate 裸根（如 CTitle）→ 分支 4 落全局槽 0 (0.012f, bits 0x3c449ba6)
    bare_root = e334.new_parent(m2)
    bare_child = e334.new_parent(m2)
    w32(m2, bare_child + 0x20, bare_root)
    got_h_bare = e334.height_of(m2, bare_child)
    got_f_bare = m2.call(0x6F0999B0, ecx=bare_child)[0]
    chk("E2.bare_root_012",
        got_f_bare == 0x11110000 and bits(got_h_bare) == 0x3C449BA6,
        "场景C(裸根如 CTitle)：父链全0→分支4 → 柄=DAT_6fbe3b74[0] (0x%x)、高=0.012f (0x%08x)" % (got_f_bare, bits(got_h_bare)))
    STUBS.append("E2：FUN_6f324ad0/FUN_6f17f870/FUN_6f04f1a0 为替身；FUN_6f06ea10/6f0959a0/6f09ce60/6f099ac0/"
                 "6f0999b0/6f0999d0/6f17fb40/6f0cf000/6f78a2d0/6f0854e0/6f09cea0/6f175f00/6f175f10 全真字节")


def sec_e3():
    p("\n## E3. FUN_6f153e10（Fonts\\%s）＋ FUN_6f175da0 槽 0/1 覆写真字节")
    m = quiet_boot()
    hook_sprintf(m)
    rel_log, cr_log = [], []
    seq = [0xAA000001, 0xAA000002, 0xBB000001, 0xBB000002]

    def rel_fn(mc, ab):
        rel_log.append(mc.mu.reg_read(xr.UC_X86_REG_ECX))
        return 0, 0

    def cr_fn(mc, ab):
        h = seq.pop(0)
        cr_log.append((cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX)), mc.mu.reg_read(xr.UC_X86_REG_EDX), bits(rf32(mc, ab)), h))
        return 1, h

    m.add_func_hook(0x6F04F1A0, rel_fn)
    m.add_func_hook(0x6F17F870, cr_fn)
    buf = m.alloc(0x104)
    # 阶段 1：模拟 FUN_6f175e20（FRIZQT__.TTF）
    m.call(0x6F153E10, args=(0x104,), ecx=put_cstr(m, "FRIZQT__.TTF"), edx=buf)
    chk("E3.fmt_frizqt", cstr(m, buf) == "Fonts\\FRIZQT__.TTF", "FUN_6f153e10 真字节拼装：%r" % cstr(m, buf))
    m.call(0x6F175F20, ecx=0, edx=buf)
    m.call(0x6F175F20, ecx=1, edx=buf)
    chk("E3.init_slots",
        r32(m, 0x6FBE3B74) == 0xAA000001 and r32(m, 0x6FBE3B78) == 0xAA000002 and rel_log == [],
        "初装后 DAT_6fbe3b74[0..1]=(0xaa000001, 0xaa000002)，创建高均=0.012f(0x3c449ba6)")
    # 阶段 2：模拟 FUN_6f0280e0 读 Misc\FontTexture="dfst-m3u.ttf" 后覆写槽 0/1
    m.call(0x6F153E10, args=(0x104,), ecx=put_cstr(m, "dfst-m3u.ttf"), edx=buf)
    chk("E3.fmt_dfst", cstr(m, buf) == "Fonts\\dfst-m3u.ttf", "FUN_6f153e10 真字节拼装：%r" % cstr(m, buf))
    m.call(0x6F175F20, ecx=0, edx=buf)
    m.call(0x6F175F20, ecx=1, edx=buf)
    chk("E3.overwrite_slots",
        rel_log == [0xAA000001, 0xAA000002]
        and r32(m, 0x6FBE3B74) == 0xBB000001 and r32(m, 0x6FBE3B78) == 0xBB000002
        and cr_log[2][:3] == ("Fonts\\dfst-m3u.ttf", 0, 0x3C449BA6)
        and cr_log[3][:3] == ("Fonts\\dfst-m3u.ttf", 0, 0x3C449BA6),
        "覆写后释放旧 FRIZQT 柄 [0xaa000001, 0xaa000002]，槽0/1 变为 Fonts\\dfst-m3u.ttf @ 0.012f")
    chk("E3.getters",
        m.call(0x6F175F00, ecx=0)[0] == 0xBB000001 and m.call(0x6F175F00, ecx=1)[0] == 0xBB000002,
        "FUN_6f175f00(0/1) 真字节返回覆写后新柄")
    STUBS.append("E3：FUN_6f1205d4（snprintf 替身）、FUN_6f04f1a0（释放记录）、FUN_6f17f870（创建记录）；FUN_6f153e10/6f175f20/6f175da0/6f78a310/6f175f00 全真字节")


def sec_e4():
    p("\n## E4. FUN_6f2a1f40（偏好 0x4e→FUN_6f2a1ee0→ChatFonts→回退 MasterFont）真字节 4 支")
    m = quiet_boot()
    hook_sprintf(m)
    pref_val = [0]
    skin_log = []
    chat_table = {
        ("ChatFonts", "ChatFont0"): "Fonts\\dfst-m3u.ttf",
        ("ChatFonts", "ChatFont2"): "Fonts\\frizqt__.ttf",
        ("ChatFonts", "ChatFont3"): "Fonts\\tt5500m_.ttf",
    }
    m.add_func_hook(0x6F023E00, lambda mc, ab: (0, 0x22220000))

    def pref_read(mc, ab):
        assert r32(mc, ab) == 0x4E
        w32(mc, r32(mc, ab + 4), pref_val[0])
        return 2, 1

    def cfg_read(mc, ab):
        sec = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX))
        key = cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_EDX))
        dst, cap = r32(mc, ab), r32(mc, ab + 4)
        val = chat_table.get((sec, key))
        if val is None:
            return 3, 0
        raw = val.encode("latin-1")[:cap - 1] + b"\0"
        mc.mu.mem_write(dst, raw)
        return 3, 1

    m.add_func_hook(0x6F023ED0, pref_read)
    m.add_func_hook(0x6F02A420, cfg_read)
    hook_skin(m, {"MasterFont": "Fonts\\dfst-m3u.ttf"}, skin_log)
    buf = m.alloc(0x104)
    for idx, want, expect_fallback in (
        (0, "Fonts\\dfst-m3u.ttf", False),
        (2, "Fonts\\frizqt__.ttf", False),
        (3, "Fonts\\tt5500m_.ttf", False),
        (9, "Fonts\\dfst-m3u.ttf", True),
    ):
        pref_val[0] = idx
        skin_log.clear()
        m.mu.mem_write(buf, b"\0" * 0x104)
        m.call(0x6F2A1F40, ecx=buf, edx=0x104)
        chk("E4.pref_%d" % idx,
            cstr(m, buf) == want and (len(skin_log) == (1 if expect_fallback else 0)),
            "偏好 0x4e=%d → %r（回退 MasterFont=%s）" % (idx, cstr(m, buf), expect_fallback))
    STUBS.append("E4：FUN_6f023e00/FUN_6f023ed0（偏好 0x4e 替身）、FUN_6f02a420（ChatFonts 表替身）、FUN_6f324ad0/FUN_6f1205d4；FUN_6f2a1f40/FUN_6f2a1ee0 真字节")


def sec_e5():
    p("\n## E5. CChatEditBar ctor FUN_6f37f380 真字节全链（含真字节 CChatEditBox ctor ＋ FUN_6f0b0350 8 帧写入）")
    m = quiet_boot()
    skin_log, sf_log = [], []
    w32(m, 0x6FBE3B74, 0x11110000)
    w32(m, 0x6FBBD358, 600)
    hook_skin(m, {
        "ToolTipBorder": "UI\\Widgets\\ToolTips\\Human\\human-tooltip-border.blp",
        "ToolTipBackground": "UI\\Widgets\\ToolTips\\Human\\human-tooltip-background.blp",
        "ChatFont": "Fonts\\dfst-m3u.ttf",
    }, skin_log)
    # FUN_6f02a2f0 返回 x87 ST(0) = 0.013f（ret 4：`fld dword [slot]; ret 4`）
    slot_f = m.alloc(4)
    wf32(m, slot_f, 0.013)
    m.mu.mem_write(0x6F02A2F0, b"\xd9\x05" + struct.pack("<I", slot_f) + b"\xc2\x04\x00")
    m.add_func_hook(0x6F2A1F40, lambda mc, ab: (
        mc.mu.mem_write(mc.mu.reg_read(xr.UC_X86_REG_ECX), b"Fonts\\frizqt__.ttf\0"), 0, 0)[1:])
    m.add_func_hook(0x6F0A62A0, e334.ret0(5))  # backdrop 设贴图（ret 0x14）
    m.add_func_hook(0x6F0BD630, e334.ret0(1))  # 布局失效
    m.add_func_hook(0x6F0BD8A0, e334.ret0(6))  # SetPoint
    m.add_func_hook(0x6F17FB90, e334.ret0(5))  # 测宽（slot66）
    m.add_func_hook(0x6F392060, e334.ret0(1))  # 隐藏聊天条

    def sf_hook(mc, ab):
        frame = mc.mu.reg_read(xr.UC_X86_REG_ECX)
        name = cstr(mc, r32(mc, ab))
        h = bits(rf32(mc, ab + 4))
        fl = r32(mc, ab + 8)
        sf_log.append((frame, name, h, fl))
        # 模拟写 +0x30（不写 +0x34，与真字节 FUN_6f09ce60 一致）
        w32(mc, frame + 0x30, 0xCC000000 + len(sf_log))
        return 3, 0
    m.add_func_hook(0x6F09CE60, sf_hook)

    parent = e334.new_parent(m)
    bar = m.alloc(0x200)
    m.call(0x6F37F380, args=(parent, 0, 0x2422), ecx=bar)
    lbl = r32(m, bar + 0x1E4)
    ceb = r32(m, bar + 0x1E0)
    chk("E5.bar_and_box_vt",
        r32(m, bar) == 0x6F98FCBC and r32(m, ceb) == 0x6F98FB7C and r32(m, lbl) == 0x6F95B050,
        "真字节构造：bar vt=0x%08x (CChatEditBar)、[+0x1e0] vt=0x%08x (CChatEditBox)、[+0x1e4] vt=0x%08x (CTextFrame)"
        % (r32(m, bar), r32(m, ceb), r32(m, lbl)))
    # 验证 SetFont 调用序列：第 1 次＝前缀标签（ChatFont→dfst @ 0.013），第 2..9 次＝FUN_6f0b0350 对 8 个内建帧写入 ChatFontRes（frizqt @ 0.013）
    sub8 = [r32(m, ceb + o) for o in (0x254, 0x258, 0x25C, 0x260, 0x264, 0x268, 0x26C, 0x270)]
    chk("E5.label_vs_box_font",
        len(sf_log) == 9
        and sf_log[0] == (lbl, "Fonts\\dfst-m3u.ttf", bits(0.013), 0)
        and [x[0] for x in sf_log[1:]] == sub8
        and all(x[1:] == ("Fonts\\frizqt__.ttf", bits(0.013), 0) for x in sf_log[1:]),
        "真字节验证双路分离：[+0x1e4]标签走 ChatFont(dfst @ 0.013)；[+0x1e0]经 FUN_6f0b0350 对全部 8 内建帧设 FUN_6f2a1f40(偏好0x4e=frizqt @ 0.013)")
    chk("E5.box_s34_zero_and_props",
        all(r32(m, f + 0x34) == 0 for f in sub8)
        and r32(m, ceb + 0x1F0) == 0x7F
        and r32(m, lbl + 0x1F4) == 0xFFCCAC12 and r32(m, lbl + 0x21C) == 1
        and r32(m, sub8[0] + 0x1F4) == 0xFFFFFFFF
        and r32(m, sub8[0] + 0x200) == 0xFF000000
        and bits(rf32(m, sub8[0] + 0x210)) == 0x3A83126F and bits(rf32(m, sub8[0] + 0x214)) == 0xBA83126F,
        "终态核：8 帧 +0x34 皆 0；MaxChars=127；标签色 0xffccac12 JustV=1；输入框主文字帧白＋黑影(+0.001,-0.001)")
    STUBS.append("E5：FUN_6f02a2f0（fld 0.013f; ret 4）、FUN_6f2a1f40（固定回 Fonts\\frizqt__.ttf 以与 ChatFont=dfst 区分）、"
                 "FUN_6f324ad0/6f0a62a0/6f0bd630/6f0bd8a0/6f17fb90/6f392060/6f09ce60 替身；"
                 "CChatEditBar ctor/CChatEditBox ctor/CEditBox ctor/FUN_6f0b0350/6f0b04d0/6f0b05f0/6f0ae8a0/6f0a9390 全真字节")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    p("# MENU-EV9（E-0334 增补）Unicorn 真字节执行对拍")
    chk("E0.game_sha", sha == GAME_DLL_SHA256, "Game.dll sha256=%s" % sha)
    sec_e1()
    sec_e2()
    sec_e3()
    sec_e4()
    sec_e5()
    p("\n## Z. 替身清单（声明外一律执行 Game.dll 真字节）")
    for i, s in enumerate(STUBS, 1):
        p("  %d. %s" % (i, s))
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
        sha2 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("-- 摘要已写 %s (%dB, sha256=%s, %d/%d PASS)" % (
            SUMMARY_OUT, len(text.encode("utf-8")), sha2, STATE["pass"], STATE["pass"] + STATE["fail"]))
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
