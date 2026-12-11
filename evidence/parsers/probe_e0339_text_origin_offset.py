# probe_e0339_text_origin_offset.py v1 -- 菜单线取证（E-0339，POPUP-TITLE-OFFSET-EV，2026-12-11）：
#   用户报障「Options 下拉框标题文字贴左沿」定因：FontJustificationOffset／FontShadowOffset 两属性的
#   定义侧归属（token→def 槽→APPLY 支→运行侧字段→消费端）全链真字节定谳；勘正 E-0275 事实⑥／
#   E-0224② 勘误二「名效倒挂」（该结论把两 token 的定义侧写站认反）。
#   通道：零桥 capstone 静态逐句钉（A／B 节）＋ Unicorn 真字节执行台（C／D 节：真属性处理器 FUN_6f081e90、
#   真 TEXT apply FUN_6f092fd0、真 CPopupMenu ctor FUN_6f0b37d0、真槽66 FUN_6f0aa2d0）＋ FDF 语料（E 节）。
#   装配复用 e0325f_chat_layout_rig（E-0325 增补四）与 probe_e0334 基座，不改动。
#   零 REA job、零启动 War3.exe、零 attach、确定性输出（摘要不含地址）。
# 用法：
#   python -I evidence/parsers/probe_e0339_text_origin_offset.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import probe_e0325e_chatroom_textarea as E25E  # noqa: E402  （PE/Dis/Report 与 E-0130 基线哈希）
from probe_e0325e_chatroom_textarea import Dis, PE, Report  # noqa: E402
import e0325f_chat_layout_rig as R  # noqa: E402
import probe_e0334_menu_text_fonts_emu as base  # noqa: E402
from probe_e0334_menu_text_fonts_emu import bits, cstr, f32, r32, rf32, w32, wf32  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL_SHA256 = E25E.GAME_DLL_SHA256
MPQ_PATCH_SHA256 = E25E.MPQ_PATCH_SHA256
MPQ_LOCAL_SHA256 = E25E.MPQ_LOCAL_SHA256
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0339-text-origin-offset.txt"))

DICT_VA, DICT_COUNT, DICT_STRIDE = 0x6F958634, 78, 24   # 关键字字典（E-0079：三 {名指针, 列值} 对／条；列值＝token+1）
TOK_JUSTOFF, TOK_SHADOW_COLOR, TOK_SHADOW_OFF = 0x172, 0x173, 0x174
VA_HANDLER, VA_W_JUSTOFF, VA_W_SHADOWOFF, VA_W_SHADOWCOLOR = 0x6F081E90, 0x6F082060, 0x6F0820B0, 0x6F082090
VA_APPLY, VA_SET_ORIGIN, VA_SET_SHADOW, VA_TESTFLAG = 0x6F092FD0, 0x6F0A9FE0, 0x6F0A9390, 0x6F0A9490
VA_SLOT66, VA_CREATE, VA_SHADOW_COPY = 0x6F0AA2D0, 0x6F17F6E0, 0x6F17F660
VA_POPUP_CTOR, VA_TITLE_CREATE, VA_TITLE_TEXT, VA_BUTTON_CTOR = 0x6F0B37D0, 0x6F0B2230, 0x6F0B2470, 0x6F0B2010
VA_JUSTH_SET, VA_JUSTV_SET, VA_SETALLPOINTS = 0x6F0A9FC0, 0x6F0AA2B0, 0x6F0BD750
VA_SET_W, VA_SET_H, VA_SET_POINT, VA_SET_SCALE, VA_SET_TEXT = 0x6F0BD960, 0x6F0BD7C0, 0x6F0BD8A0, 0x6F0BD7E0, 0x6F0AA130
VA_ADAPT_W, VA_ADAPT_H = 0x6F0A9B80, 0x6F0A9770
F_255 = 0x6F956AB0

STD_TEMPLATES = r"UI\FrameDef\Glue\StandardTemplates.fdf"
ESC_TEMPLATES = r"UI\FrameDef\UI\EscMenuTemplates.fdf"
BNET_TEMPLATES = r"UI\FrameDef\Glue\BattleNetTemplates.fdf"
OPTIONS_MENU = r"UI\FrameDef\Glue\OptionsMenu.fdf"
STD_TEMPLATES_SHA256 = "5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a"  # War3xLocal.mpq 档（E-0334 A2 锚）
ESC_TEMPLATES_SHA256 = "89467e8c1905e0894e381195225c5b0d7c7258f900d7018582694ec8193a4ea7"
OPTIONS_MENU_SHA256 = "9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85"   # War3Patch.mpq 档（E-0167 锚）

POPUP_TITLE_TEMPLATES = [  # (档, 件, 按钮模板名, 按钮帧型, 文字模板名, FontJustificationOffset, PopupButtonInset)
    ("War3xLocal.mpq", STD_TEMPLATES, "StandardPopupMenuTitleTemplate", "TEXTBUTTON", "StandardPopupMenuTitleTextTemplate", (0.01, 0.0), 0.01),
    ("War3xLocal.mpq", STD_TEMPLATES, "CampaignPopupMenuTitleTemplate", "TEXTBUTTON", "CampaignPopupMenuTitleTextTemplate", (0.015, 0.0), 0.015),
    ("War3Patch.mpq", ESC_TEMPLATES, "EscMenuPopupMenuTitleTemplate", "GLUETEXTBUTTON", "EscMenuPopupMenuTitleTextTemplate", (0.01, 0.0), 0.01),
    ("War3Patch.mpq", BNET_TEMPLATES, "BattleNetPopupMenuTitleTemplate", "TEXTBUTTON", "BattleNetPopupMenuTitleTextTemplate", (0.01, 0.0), 0.01),
]
OPTIONS_POPUPS = ["ChatSupportMenu", "ResolutionMenu", "ModelDetailMenu", "AnimQualityMenu", "TextureQualityMenu", "ParticlesMenu",
                  "LightsMenu", "ShadowsMenu", "OcclusionMenu", "SpellFilterMenu", "ProviderMenu"]
JUSTOFF_CENSUS, SHADOWOFF_CENSUS = 11, 36   # 有效源（War3Patch＞War3xLocal）全 FDF：FontJustificationOffset 11 处／FontShadowOffset 36 处
VIEW_W, VIEW_H = 800, 600                     # 参考视口（UI 域 0.8×0.6 ⇒ 1 UI 单位＝1000px）
NESTED_FRAME = re.compile(r'Frame\s+"')       # 嵌套 Frame 头（前一字符须非标识符字符）


# ---------------------------------------------------------------- 小工具
def seq(rep, dis, va, items, label):
    """自 va 起顺序步进逐指令钉（items＝(mnemonic, op_str 子串)）。"""
    try:
        cur, bad = va, []
        for mn, sub in items:
            i = dis.at(cur)
            if i.mnemonic != mn or sub not in i.op_str:
                bad.append("0x%08x=%s %s" % (cur, i.mnemonic, i.op_str))
            cur += i.size
        rep.check(not bad, label, bad[0] if bad else "")
    except Exception as exc:
        rep.check(False, label, "EXC %s" % type(exc).__name__)


def body_end(pe, dis, va, span=0x1000):
    """线性反汇编到「ret 后紧跟 int3 填充或 55 8B EC 序言」的函数尾（zero_disasm_func 同规则）。"""
    for i in dis.range(va, va + span):
        if i.mnemonic == "ret":
            nxt = pe.read(i.address + i.size, 3)
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                return i.address + i.size
    raise RuntimeError("no body end at %08x" % va)


def ops_of(dis, lo, hi, disp):
    """体内操作数含 `[reg + disp]` 的指令地址列表（读写与取址全计；期望值按体逐站钉）。"""
    return [i.address for i in dis.range(lo, hi) if ("+ %#x]" % disp) in i.op_str]


def dict_name_of(pe, token):
    for i in range(DICT_COUNT):
        for j in range(3):
            b = DICT_VA + i * DICT_STRIDE + j * 8
            if pe.u32(b + 4) == token + 1:
                return pe.cstr(pe.u32(b))
    return None


def model_origin(rect, dx, dy, scale):
    """槽66 原点式（f32 逐运算舍入）：x＝f32(f32(dx×尺度)＋左沿 c1)；y＝f32(f32(dy×尺度)＋底沿 c0)。"""
    return (f32(f32(dx * scale) + rect[1]), f32(f32(dy * scale) + rect[0]))


def block_of(text, ftype, name):
    """注释剥离后的 FDF 文本里取 `Frame "<ftype>" "<name>" … { … }` 块体（花括号配平）。"""
    m = re.search(r'Frame\s+"%s"\s+"%s"([^{}]*)\{' % (re.escape(ftype), re.escape(name)), text)
    if not m:
        return None, None
    depth, i = 1, m.end()
    while i < len(text) and depth:
        depth += {"{": 1, "}": -1}.get(text[i], 0)
        i += 1
    return text[m.start():i], m.group(1).strip()


def own_props(body):
    """块体内非嵌套 Frame 的属性行（去嵌套块；`PopupTitleFrame` 等以 Frame 结尾的属性名不误判）。"""
    out, depth, cur, i, n = [], 0, [], 0, len(body)
    while i < n:
        ch = body[i]
        if depth == 1 and (i == 0 or not (body[i - 1].isalnum() or body[i - 1] == "_")) and NESTED_FRAME.match(body, i):
            while i < n and body[i] != "{":                                                           # 嵌套 Frame 头整段跳过
                i += 1
            continue
        if ch == "{":
            depth += 1
            i += 1
            continue
        if ch == "}":
            depth -= 1
            i += 1
            continue
        if depth == 1:
            cur.append(ch)
        i += 1
    lines = "".join(cur).split(",")
    return [l.strip() for l in lines if l.strip()]


def prop_value(props, name):
    for p in props:
        t = p.split()
        if t and t[0].lower() == name.lower():
            return t[1:]
    return None


# ---------------------------------------------------------------- A. 身份＋字典
def section_a(rep, pe, dis):
    rep.head("\n## A. 目标身份＋关键字字典 token↔名（E-0079 布局复引：列值＝token+1）")
    sha = hashlib.sha256(pe.raw).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256 对基线", sha)
    rep.check(pe.base == 0x6F000000, "映像基址 0x6f000000")
    for tok, want in ((0x170, "FontJustificationH"), (0x171, "FontJustificationV"), (TOK_JUSTOFF, "FontJustificationOffset"),
                      (TOK_SHADOW_COLOR, "FontShadowColor"), (TOK_SHADOW_OFF, "FontShadowOffset")):
        got = dict_name_of(pe, tok)
        rep.check(got == want, "字典：token %#x ↔ %s" % (tok, want), "got=%r" % got)


# ---------------------------------------------------------------- B. 静态逐句钉
def section_b(rep, pe, dis):
    rep.head("\n## B. 静态逐句钉（capstone 线性反汇编，Game.dll 真字节）")
    rep.head("\n### B1. 属性处理器 FUN_6f081e90：token 分派（两浮点读＋逗号后按 token 调写站）")
    seq(rep, dis, 0x6F081EE4, [("sub", "edi, 0x172"), ("je", "0x6f081f1c"), ("sub", "edi, 2"), ("jne", "0x6f081f3c")],
        "①`sub edi,0x172; je A; sub edi,2; jne 返回 1 不写`——仅 token 0x172／0x174 两支落盘")
    seq(rep, dis, 0x6F081EF1, [("movss", "xmm0, dword ptr [ebp - 4]"), ("lea", "eax, [ebp - 8]"), ("mov", "ecx, dword ptr [ebp + 0xc]"),
                               ("movss", "dword ptr [ebp - 8], xmm0"), ("movss", "xmm0, dword ptr [ebp + 8]"), ("push", "eax"),
                               ("movss", "dword ptr [ebp - 4], xmm0"), ("call", "0x6f0820b0")],
        "②token 0x174 支：{首值,次值} 入栈＋ECX＝def → call FUN_6f0820b0")
    seq(rep, dis, 0x6F081F1C, [("movss", "xmm0, dword ptr [ebp + 8]"), ("sub", "esp, 8"), ("mov", "ecx, dword ptr [ebp + 0xc]"),
                               ("movss", "dword ptr [esp + 4], xmm0"), ("movss", "xmm0, dword ptr [ebp - 4]"),
                               ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f082060")],
        "③token 0x172 支：(首值,次值) 两栈参＋ECX＝def → call FUN_6f082060")
    seq(rep, dis, 0x6F081EB7, [("call", "0x6f07f8b0"), ("fstp", "dword ptr [ebp - 4]")], "④首值 RD_FLOAT→[ebp-4]")
    seq(rep, dis, 0x6F081EC2, [("call", "0x6f07f8b0"), ("push", "0x2c"), ("lea", "ecx, [ebp - 0x14]"), ("fstp", "dword ptr [ebp + 8]"),
                               ("call", "0x6f07f860")],
        "⑤次值 RD_FLOAT→[ebp+8]；EXPECT 0x2c（逗号）")
    rep.head("\n### B2. 两定义侧写站＋影色写站")
    seq(rep, dis, VA_W_JUSTOFF + 3, [("movss", "xmm0, dword ptr [ebp + 8]"), ("or", "dword ptr [ecx + 0x190], 8"),
                                 ("movss", "dword ptr [ecx + 0x1e0], xmm0"), ("movss", "xmm0, dword ptr [ebp + 0xc]"),
                                 ("movss", "dword ptr [ecx + 0x1e4], xmm0"), ("pop", "ebp"), ("ret", "8")],
        "FUN_6f082060（token 0x172 的写站）：def+0x1e0＝首值、def+0x1e4＝次值、掩码 |= 8")
    seq(rep, dis, VA_W_SHADOWOFF + 3, [("mov", "edx, dword ptr [ebp + 8]"), ("mov", "eax, dword ptr [edx]"), ("mov", "dword ptr [ecx + 0x1d8], eax"),
                                   ("mov", "eax, dword ptr [edx + 4]"), ("or", "dword ptr [ecx + 0x190], 0x80"),
                                   ("mov", "dword ptr [ecx + 0x1dc], eax"), ("pop", "ebp"), ("ret", "4")],
        "FUN_6f0820b0（token 0x174 的写站）：def+0x1d8＝首值、def+0x1dc＝次值、掩码 |= 0x80")
    seq(rep, dis, VA_W_SHADOWCOLOR + 3, [("movdqu", "xmmword ptr [ebp + 8]"), ("or", "dword ptr [ecx + 0x190], 0x10"),
                                     ("movdqu", "xmmword ptr [ecx + 0x1c8], xmm0"), ("pop", "ebp"), ("ret", "0x10")],
        "FUN_6f082090（token 0x173 FontShadowColor）：def+0x1c8..+0x1d4 四 float、掩码 |= 0x10")
    calls = [t for _, t in dis.calls(VA_HANDLER, body_end(pe, dis, VA_HANDLER))]
    rep.check(calls.count(VA_W_JUSTOFF) == 1 and calls.count(VA_W_SHADOWOFF) == 1,
              "FUN_6f081e90 体内对两写站各恰 1 调用（无第三分派）", "calls=%s" % [hex(c) for c in calls if c in (VA_W_JUSTOFF, VA_W_SHADOWOFF)])

    rep.head("\n### B3. TEXT apply FUN_6f092fd0：两支的门、取数槽与 setter")
    rep.check(pe.f32at(F_255) == 255.0, "常量 0x6f956ab0＝255.0f（色分量×255 截断打包）", "%r" % pe.f32at(F_255))
    seq(rep, dis, 0x6F092FE8, [("test", "byte ptr [esi + 0x190], 0x90"), ("movss", "xmm1, dword ptr [0x6f956ab0]"), ("je", "0x6f093067")],
        "①`test 掩码, 0x90`（影色 0x10｜token 0x174 位 0x80 共支）")
    seq(rep, dis, 0x6F092FF9, [("movss", "xmm0, dword ptr [esi + 0x1d4]"), ("mulss", "xmm0, xmm1"), ("cvttss2si", "ebx, xmm0"),
                               ("movss", "xmm0, dword ptr [esi + 0x1d0]"), ("mulss", "xmm0, xmm1"), ("cvttss2si", "edx, xmm0"),
                               ("movss", "xmm0, dword ptr [esi + 0x1cc]"), ("mulss", "xmm0, xmm1"), ("cvttss2si", "ecx, xmm0"),
                               ("movss", "xmm0, dword ptr [esi + 0x1c8]"), ("mulss", "xmm0, xmm1"), ("movzx", "ecx, cl")],
        "②色分量取数序：ebx←def+0x1d4、edx←+0x1d0、ecx←+0x1cc、eax←+0x1c8（各×255 截断）")
    seq(rep, dis, 0x6F093038, [("cvttss2si", "eax, xmm0"), ("movzx", "eax, al"), ("shl", "eax, 8"), ("or", "eax, ecx"),
                               ("movzx", "ecx, dl"), ("shl", "eax, 8"), ("or", "eax, ecx"), ("movzx", "ecx, bl"), ("shl", "eax, 8"),
                               ("or", "eax, ecx")],
        "③打包＝[+0x1c8]<<24│[+0x1cc]<<16│[+0x1d0]<<8│[+0x1d4]（定义侧序 A,R,G,B）")
    seq(rep, dis, 0x6F093054, [("lea", "ecx, [esi + 0x1d8]"), ("push", "ecx"), ("push", "ecx"), ("mov", "ecx, esp"),
                               ("mov", "dword ptr [ecx], eax"), ("mov", "ecx, edi"), ("call", "0x6f0a9390")],
        "④`FUN_6f0a9390(帧, 影色, &def+0x1d8)`——位移对取 def+0x1d8（token 0x174 的槽）")
    seq(rep, dis, 0x6F0930B2, [("test", "byte ptr [esi + 0x190], 8"), ("je", "0x6f0930e0"), ("movss", "xmm0, dword ptr [esi + 0x1e4]"),
                               ("sub", "esp, 8"), ("mov", "ecx, edi"), ("movss", "dword ptr [esp + 4], xmm0"),
                               ("movss", "xmm0, dword ptr [esi + 0x1e0]"), ("movss", "dword ptr [esp], xmm0"), ("call", "0x6f0a9fe0")],
        "⑤`test 掩码, 8`→`FUN_6f0a9fe0(帧, def+0x1e0, def+0x1e4)`——位移对取 def+0x1e0（token 0x172 的槽）")
    ae = body_end(pe, dis, VA_APPLY)
    r1d8 = [i.address for i in dis.range(VA_APPLY, ae) if "+ 0x1d8]" in i.op_str]
    r1e0 = [i.address for i in dis.range(VA_APPLY, ae) if "+ 0x1e0]" in i.op_str]
    r1e4 = [i.address for i in dis.range(VA_APPLY, ae) if "+ 0x1e4]" in i.op_str]
    rep.check(r1d8 == [0x6F093054] and r1e0 == [0x6F0930CE] and r1e4 == [0x6F0930BB],
              "apply 体内 def+0x1d8／+0x1e0／+0x1e4 取数站各恰 1（无第二消费点）",
              "1d8=%s 1e0=%s 1e4=%s" % ([hex(a) for a in r1d8], [hex(a) for a in r1e0], [hex(a) for a in r1e4]))

    rep.head("\n### B4. 两运行侧 setter")
    seq(rep, dis, VA_SET_ORIGIN + 6, [("movss", "xmm0, dword ptr [ebp + 8]"), ("movss", "dword ptr [ebp - 8], xmm0"), ("movss", "xmm0, dword ptr [ebp + 0xc]"),
                                  ("mov", "eax, dword ptr [ebp - 8]"), ("movss", "dword ptr [ebp - 4], xmm0"), ("mov", "dword ptr [ecx + 0x208], eax"),
                                  ("mov", "eax, dword ptr [ebp - 4]"), ("mov", "dword ptr [ecx + 0x22c], 1"), ("mov", "dword ptr [ecx + 0x230], 1"),
                                  ("mov", "dword ptr [ecx + 0x20c], eax"), ("mov", "esp, ebp"), ("pop", "ebp"), ("ret", "8")],
        "FUN_6f0a9fe0(帧, x, y)：rt+0x208＝x、rt+0x20c＝y、脏 0x22c／0x230 置 1")
    seq(rep, dis, VA_SET_SHADOW + 3, [("mov", "edx, dword ptr [ebp + 0xc]"), ("mov", "eax, dword ptr [ebp + 8]"), ("push", "esi"), ("mov", "esi, ecx"),
                                  ("push", "4"), ("mov", "dword ptr [esi + 0x200], eax"), ("mov", "eax, dword ptr [edx]"),
                                  ("mov", "dword ptr [esi + 0x210], eax"), ("mov", "eax, dword ptr [edx + 4]"), ("mov", "dword ptr [esi + 0x214], eax"),
                                  ("call", "0x6f0a93e0"), ("push", "1"), ("lea", "ecx, [esi + 0xb4]"), ("call", "0x6f0bd630"),
                                  ("mov", "dword ptr [esi + 0x23c], 1"), ("pop", "esi"), ("pop", "ebp"), ("ret", "8")],
        "FUN_6f0a9390(帧, 影色, &对)：rt+0x200＝影色、rt+0x210＝对[0]、rt+0x214＝对[1]、旗位 4 置、布局入失效环、脏 0x23c")

    rep.head("\n### B5. 槽66 FUN_6f0aa2d0：原点式（rt+0x208／+0x20c）与阴影尾（rt+0x210）")
    s66 = body_end(pe, dis, VA_SLOT66)
    seq(rep, dis, 0x6F0AA3C2, [("movss", "xmm0, dword ptr [esi + 0x114]"), ("movss", "xmm1, dword ptr [esi + 0x20c]"), ("movss", "xmm2, dword ptr [esi + 0x208]"),
                               ("mulss", "xmm1, xmm0"), ("mov", "al, byte ptr [esi + 0xac]"), ("mulss", "xmm2, xmm0"), ("push", "ecx"),
                               ("addss", "xmm1, dword ptr [esi + 0xf8]"), ("movups", "xmm0, xmmword ptr [ebp - 0x24]"), ("mov", "ecx, esi"),
                               ("mov", "byte ptr [ebp - 1], al"), ("addss", "xmm2, dword ptr [esi + 0xfc]"), ("mov", "dword ptr [ebp - 0xc], 0"),
                               ("movss", "dword ptr [ebp - 0x10], xmm1"), ("movss", "xmm1, dword ptr [ebp - 0x1c]"), ("subss", "xmm1, xmm0"),
                               ("movss", "dword ptr [ebp - 0x14], xmm2"), ("movss", "dword ptr [ebp - 8], xmm1")],
        "①origin.y＝[rt+0x20c]×[帧+0x114 尺度]＋[帧+0xf8]（＝布局 c0 底沿）；origin.x＝[rt+0x208]×尺度＋[帧+0xfc]（＝c1 左沿）→ 对落 [ebp-0x14]{x,y}；"
        "h＝c2−c0→[ebp-8]；帧 alpha 字节 +0xac 入色")
    seq(rep, dis, 0x6F0AA466, [("lea", "eax, [ebp - 0x14]"), ("mov", "ecx, esi"), ("push", "eax"), ("lea", "eax, [ebp - 4]"), ("push", "eax"),
                               ("call", "0x6f0999b0"), ("mov", "edx, dword ptr [esi + 0x1ec]"), ("mov", "ecx, eax"), ("call", "0x6f17f6e0")],
        "②`FUN_6f17f6e0(柄, 显示串, &色, &origin, 字高, w, h, 旗, 间距)`——origin 即①的原点对")
    seq(rep, dis, 0x6F0AA482, [("push", "4"), ("mov", "ecx, esi"), ("mov", "dword ptr [esi + 0x204], eax"), ("call", "0x6f0a9490"), ("test", "eax, eax"),
                               ("je", "0x6f0aa4b1"), ("mov", "eax, dword ptr [esi + 0x200]"), ("lea", "edx, [esi + 0x210]"), ("push", "ecx"),
                               ("mov", "ecx, esp"), ("mov", "dword ptr [ecx], eax"), ("mov", "ecx, dword ptr [esi + 0x204]"), ("call", "0x6f17f660")],
        "③尾：旗位 4 门→`FUN_6f17f660(块, EDX=&rt+0x210, 栈=影色)`——阴影拷贝位移对取 rt+0x210")
    rep.check(ops_of(dis, VA_SLOT66, s66, 0x208) == [0x6F0AA3D2] and ops_of(dis, VA_SLOT66, s66, 0x20C) == [0x6F0AA3CA]
              and ops_of(dis, VA_SLOT66, s66, 0x210) == [0x6F0AA49B] and ops_of(dis, VA_SLOT66, s66, 0x214) == [],
              "槽66 体内 rt+0x208／+0x20c 操作数站各恰 1（原点式 movss 读）；rt+0x210 仅 `lea` 取址 1 站（阴影尾，无直读）；rt+0x214 零站",
              "208=%s 20c=%s 210=%s" % ([hex(a) for a in ops_of(dis, VA_SLOT66, s66, 0x208)], [hex(a) for a in ops_of(dis, VA_SLOT66, s66, 0x20C)],
                                       [hex(a) for a in ops_of(dis, VA_SLOT66, s66, 0x210)]))

    rep.head("\n### B6. 自适应宽高体零读站（位移对不进帧矩形）")
    for va, nm in ((VA_ADAPT_W, "宽"), (VA_ADAPT_H, "高")):
        hi = body_end(pe, dis, va)
        hits = [hex(i.address) for i in dis.range(va, hi) for d in (0x208, 0x20C, 0x210, 0x214) if "+ %#x]" % d in i.op_str]
        rep.check(not hits, "FUN_%08x（CTextFrame 自适应%s提供者）体内零 rt+0x208/0x20c/0x210/0x214 操作数" % (va, nm), "hits=%s" % hits)

    rep.head("\n### B7. CPopupMenu ctor FUN_6f0b37d0：标题按钮填满＋内建文字帧 JustV 置位（无 JustH／原点位移写调）")
    pc_end = body_end(pe, dis, VA_POPUP_CTOR)
    seq(rep, dis, 0x6F0B3836, [("push", "1"), ("push", "edi"), ("mov", "dword ptr [esi + 0x1e4], eax"), ("lea", "ecx, [eax + 0xb4]"), ("call", "0x6f0bd750")],
        "①`SetAllPoints(标题按钮布局, 自身布局, 1)`（edi＝[esi+0xb4]）")
    seq(rep, dis, 0x6F0B38C0, [("mov", "ecx, dword ptr [esi + 0x1e4]"), ("push", "1"), ("call", "0x6f0b2470"), ("mov", "ecx, eax"), ("call", "0x6f0aa2b0")],
        "②`FUN_6f0b2470(标题按钮)` 取内建文字帧→`FUN_6f0aa2b0(内帧, 1)`＝JustV MIDDLE")
    pcalls = [t for _, t in dis.calls(VA_POPUP_CTOR, pc_end)]
    rep.check(pcalls.count(VA_JUSTV_SET) == 1 and VA_JUSTH_SET not in pcalls and VA_SET_ORIGIN not in pcalls and VA_SET_SHADOW not in pcalls,
              "ctor 体内：JustV setter 恰 1 调；JustH setter／原点位移 setter／阴影 setter 零调用",
              "justV=%d" % pcalls.count(VA_JUSTV_SET))
    seq(rep, dis, 0x6F0B225B, [("push", "0"), ("push", "0x6c"), ("push", "0x6f95c098"), ("push", "0x1f8"), ("call", "0x6f120628")],
        "③创建体 FUN_6f0b2230(this,edx,栈1)：Storm 分配 0x1f8（CTextButtonFrame 对象）")
    seq(rep, dis, 0x6F0B227F, [("push", "dword ptr [ebp + 8]"), ("mov", "ecx, eax"), ("push", "esi"), ("push", "edi"), ("call", "0x6f0b2010")],
        "④`FUN_6f0b2010(新帧, edi=this〔CPopupMenu〕, esi=edx, 栈参)`＝CTextButtonFrame ctor（父＝CPopupMenu）")


# ---------------------------------------------------------------- C／D. 执行台
def _boot(dll_path, cap):
    m = R.boot(dll_path)
    m.add_func_hook(0x6F08CFF0, base.ret0(0))                                                    # 绑定趟（帧名注册表未建模）
    m.add_func_hook(0x6F092C50, base.ret0(3))                                                    # 基座 apply（帧型通用属性，与文字面无关）
    m.add_func_hook(0x6F096AC0, lambda mc, ab: (0, mc.mu.reg_read(xr.UC_X86_REG_ECX)))           # 串模板解析：未命中恒等
    m.add_func_hook(0x6F0BF4F0, base.ret0(0))                                                    # 槽66 尾通知（文字变更广播面）

    def h_create(mc, ab):
        color_p, origin_p = r32(mc, ab), r32(mc, ab + 4)
        cap["create"].append(dict(color=r32(mc, color_p), origin=(rf32(mc, origin_p), rf32(mc, origin_p + 4)), origin_ptr=origin_p,
                                  fh=rf32(mc, ab + 8), w=rf32(mc, ab + 12), h=rf32(mc, ab + 16), flags=r32(mc, ab + 20), spacing=rf32(mc, ab + 24),
                                  text=cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_EDX)), font=mc.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 7, 0x22220000

    def h_shadow(mc, ab):
        edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
        cap["shadow"].append((edx, (rf32(mc, edx), rf32(mc, edx + 4)), r32(mc, ab), mc.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 1, 0

    m.add_func_hook(VA_CREATE, h_create)
    m.add_func_hook(VA_SHADOW_COPY, h_shadow)
    for a in (0x6F0BF020, 0x6F0BF100, 0x6F0BF0C0, 0x6F0B36A0):                                    # 事件注册原语（ret 0xc；与几何无关）
        m.add_func_hook(a, base.ret0(3))
    return m


def _handler_feed(m):
    slot = base.st0_stub(m, 0x6F07F8B0)                                                          # RD_FLOAT→`fld [slot]; ret`
    feeds = {"floats": [], "i": 0, "consumed": []}

    def feed(mc):
        w32(mc, slot, bits(feeds["floats"][feeds["i"]]))
        feeds["i"] += 1

    m.add_site_hook(0x6F07F8B0, feed)
    m.add_func_hook(0x6F07F860, lambda mc, ab: (feeds["consumed"].append(r32(mc, ab)), 1, 0)[1:])  # EXPECT
    return feeds


def _run_handler(m, feeds, token, a, b):
    d = base.blank(m)
    feeds.update(floats=[a, b], consumed=[], i=0)
    rv = m.call(VA_HANDLER, args=(0, d, 0), ecx=token, edx=0)[0]
    return rv, d


def section_c(dll_path, rep):
    rep.head("\n## C. 执行台：真属性处理器 FUN_6f081e90→定义侧记录→真 TEXT apply FUN_6f092fd0→运行侧字段")
    cap = {"create": [], "shadow": []}
    m = _boot(dll_path, cap)
    feeds = _handler_feed(m)

    def dfields(d):
        return ([rf32(m, d + o) for o in (0x1D8, 0x1DC, 0x1E0, 0x1E4)], r32(m, 0x190 + d))

    rv, d172 = _run_handler(m, feeds, TOK_JUSTOFF, 0.01, 0.0)
    v, mask = dfields(d172)
    rep.check(rv == 1 and v == [0.0, 0.0, f32(0.01), f32(0.0)] and mask == 8 and feeds["consumed"] == [0x2C],
              "真处理器 token 0x172（FontJustificationOffset 0.01 0.0）→ def+0x1e0＝0.01、+0x1e4＝0.0、+0x1d8/+0x1dc 不动、掩码＝8；逗号消费 1 次",
              "vals=%r mask=%#x consumed=%s" % (v, mask, feeds["consumed"]))
    rv, d174 = _run_handler(m, feeds, TOK_SHADOW_OFF, 0.002, -0.002)
    v, mask = dfields(d174)
    rep.check(rv == 1 and v == [f32(0.002), f32(-0.002), 0.0, 0.0] and mask == 0x80 and feeds["consumed"] == [0x2C],
              "真处理器 token 0x174（FontShadowOffset 0.002 -0.002）→ def+0x1d8＝0.002、+0x1dc＝-0.002、+0x1e0/+0x1e4 不动、掩码＝0x80",
              "vals=%r mask=%#x" % (v, mask))
    rv, dother = _run_handler(m, feeds, TOK_SHADOW_COLOR, 0.5, 0.5)
    v, mask = dfields(dother)
    rep.check(rv == 1 and v == [0.0, 0.0, 0.0, 0.0] and mask == 0,
              "对照：token 0x173 喂同两浮点→两支皆不入，返回 1 且零写（分派仅 0x172／0x174）", "vals=%r mask=%#x" % (v, mask))

    parent = R.new_root(m)
    frame, _ = m.call(0x6F0A9560, args=(0,), edx=0, ecx=parent)                                   # 独立 CTextFrame
    rep.check([rf32(m, frame + o) for o in (0x208, 0x20C)] == [0.0, 0.0] and [rf32(m, frame + o) for o in (0x210, 0x214)] == [f32(0.015), f32(-0.015)]
              and r32(m, frame + 0x200) == 0xFF000000 and m.call(VA_TESTFLAG, args=(4,), ecx=frame)[0] == 0,
              "CTextFrame ctor 初态：rt+0x208/+0x20c＝0、rt+0x210/+0x214＝(+0.015,-0.015)、影色 0xff000000、旗位 4 未置",
              "208/20c=%r/%r" % (rf32(m, frame + 0x208), rf32(m, frame + 0x20C)))

    def apply(d):
        m.call(VA_APPLY, args=(0, 0, 0), ecx=d, edx=frame)

    def rt():
        return dict(o208=rf32(m, frame + 0x208), o20c=rf32(m, frame + 0x20C), o210=rf32(m, frame + 0x210), o214=rf32(m, frame + 0x214),
                    c200=r32(m, frame + 0x200), d22c=r32(m, frame + 0x22C), d230=r32(m, frame + 0x230),
                    bit4=m.call(VA_TESTFLAG, args=(4,), ecx=frame)[0], jh=r32(m, frame + 0x220), jv=r32(m, frame + 0x21C))

    apply(d172)
    s = rt()
    rep.check(s["o208"] == f32(0.01) and s["o20c"] == 0.0 and s["d22c"] == 1 and s["d230"] == 1
              and (s["o210"], s["o214"], s["c200"], s["bit4"]) == (f32(0.015), f32(-0.015), 0xFF000000, 0),
              "真 apply（仅 FontJustificationOffset 0.01 0.0）→ rt+0x208＝0.01、rt+0x20c＝0.0、脏 0x22c/0x230＝1；rt+0x210/+0x214、影色、旗位 4 全不动",
              "got=%s" % (s,))
    rep.check((s["jh"], s["jv"]) == (0, 0), "同上：JustH/JustV 不被位移支触碰（0/0）")
    m2, _ = m.call(0x6F0A9560, args=(0,), edx=0, ecx=parent)
    dsh = base.blank(m)                                                                            # 影色＋FontShadowOffset 合成定义
    w32(m, dsh + 0x190, 0x10 | r32(m, d174 + 0x190))
    for o, v in zip((0x1C8, 0x1CC, 0x1D0, 0x1D4), (0.9, 0.0, 0.0, 0.0)):
        wf32(m, dsh + o, v)
    w32(m, dsh + 0x1D8, r32(m, d174 + 0x1D8), r32(m, d174 + 0x1DC))
    m.call(VA_APPLY, args=(0, 0, 0), ecx=dsh, edx=m2)
    rep.check(rf32(m, m2 + 0x208) == 0.0 and rf32(m, m2 + 0x20C) == 0.0 and rf32(m, m2 + 0x210) == f32(0.002) and rf32(m, m2 + 0x214) == f32(-0.002)
              and r32(m, m2 + 0x200) == 0xE5000000 and m.call(VA_TESTFLAG, args=(4,), ecx=m2)[0] != 0,
              "真 apply（FontShadowColor A=0.9＋FontShadowOffset 0.002 -0.002）→ rt+0x210/+0x214＝(0.002,-0.002)、影色 0xE5000000、旗位 4 置；rt+0x208/+0x20c 不动",
              "208/20c=%r/%r 210/214=%r/%r c=%08x bit4=%d d22c=%d" % (rf32(m, m2 + 0x208), rf32(m, m2 + 0x20C), rf32(m, m2 + 0x210), rf32(m, m2 + 0x214),
                                                               r32(m, m2 + 0x200), m.call(VA_TESTFLAG, args=(4,), ecx=m2)[0], r32(m, m2 + 0x22C)))
    apply(dsh)                                                                                     # 同帧再叠影色＋影偏
    s = rt()
    rep.check((s["o208"], s["o20c"], s["o210"], s["o214"], s["c200"], s["bit4"]) == (f32(0.01), 0.0, f32(0.002), f32(-0.002), 0xE5000000, 1),
              "同帧两支叠加：rt+0x208＝0.01（原点）与 rt+0x210＝0.002（阴影）并存互不覆写", "got=%s" % (s,))
    rep.stubs_note = ("执行台替身：Storm 导入族＋节点池 thunk（R.boot 既有）；绑定趟 FUN_6f08cff0／基座 apply FUN_6f092c50／串模板解析 FUN_6f096ac0／"
                      "槽66 尾通知 FUN_6f0bf4f0／事件注册原语四件以替身代行；RD_FLOAT FUN_6f07f8b0 为 `fld [slot]` 桩喂值、EXPECT FUN_6f07f860 为记录替身；"
                      "文字块创建 FUN_6f17f6e0 与阴影拷贝 FUN_6f17f660 为记录实参替身（两体内部＝E-0224/E-0234/E-0325f 既档）。"
                      "处理器／两写站／apply／两 setter／旗位测试／CPopupMenu ctor／CTextButtonFrame ctor／槽66／setter·施锚·拉取求值全部真字节。")


POPUP_W, POPUP_H, POPUP_X, POPUP_Y = 0.1775, 0.025, 0.1375, -0.2   # 取 OptionsPopupMenuTemplate 的 Width/Height；位置任意已知值


def _build_popup(m, parent):
    popup = m.alloc(0x2A0)
    m.mu.mem_write(popup, bytes(0x2A0))
    m.call(VA_POPUP_CTOR, args=(parent, 0, 0), ecx=popup)
    title = r32(m, popup + 0x1E4)
    inner = m.call(VA_TITLE_TEXT, ecx=title)[0]
    lay = popup + 0xB4
    m.call(VA_SET_W, args=(bits(f32(POPUP_W)),), ecx=lay)
    m.call(VA_SET_H, args=(bits(f32(POPUP_H)),), ecx=lay)
    m.call(VA_SET_POINT, args=(0, parent + 0xB4, 0, bits(f32(POPUP_X)), bits(f32(POPUP_Y)), 1), ecx=lay)
    R.eval_layout(m, lay)
    R.eval_layout(m, title + 0xB4)
    R.eval_layout(m, inner + 0xB4)
    return popup, title, inner


def section_d(dll_path, rep):
    rep.head("\n## D. 执行台：真 CPopupMenu ctor 标题链→真槽66→文字块创建原点实参（下拉标题文字落点）")
    cap = {"create": [], "shadow": []}
    m = _boot(dll_path, cap)
    feeds = _handler_feed(m)
    parent = R.new_root(m)
    popup, title, inner = _build_popup(m, parent)
    rp, rt_, ri = R.rect(m, popup + 0xB4), R.rect(m, title + 0xB4), R.rect(m, inner + 0xB4)
    rep.check(r32(m, popup) == 0x6F95C358 and r32(m, title + 0x20) == popup and r32(m, inner + 0x20) == title
              and rp == rt_ == ri and rf32(m, inner + 0x114) == 1.0,
              "真 ctor：标题按钮父＝CPopupMenu、内建文字帧父＝标题按钮；SetWidth/SetHeight/SetPoint 真 setter＋拉取求值后三者矩形相等（两级 SetAllPoints）；帧尺度 1.0",
              "rect=%r" % (ri,))
    rep.check(r32(m, inner + 0x21C) == 1 and r32(m, inner + 0x220) == 0 and rf32(m, inner + 0x208) == 0.0 and rf32(m, inner + 0x20C) == 0.0,
              "内建文字帧 ctor 终态：JustV＝1（MIDDLE，E-0334⑧）、JustH＝0（LEFT）、rt+0x208/+0x20c＝0")
    text = base.put(m, b"AB")
    m.call(VA_SET_TEXT, args=(text,), ecx=inner)
    rep.check(cstr(m, r32(m, inner + 0x1EC) or 0) == "AB", "真 SetText FUN_6f0aa130(内帧,\"AB\")：显示指针 +0x1ec＝串")

    def slot66(frame):
        cap["create"].clear()
        cap["shadow"].clear()
        m.call(VA_SLOT66, ecx=frame)
        return list(cap["create"]), list(cap["shadow"])

    def apply_pair(frame, d):
        m.call(VA_APPLY, args=(0, 0, 0), ecx=d, edx=frame)

    def pair_def(a, b):
        rv, d = _run_handler(m, feeds, TOK_JUSTOFF, a, b)
        return d

    cr, sh = slot66(inner)
    c0, c1, c2, c3 = ri
    rep.check(len(cr) == 1 and cr[0]["origin"] == (c1, c0) and sh == [] and cr[0]["text"] == "AB"
              and (cr[0]["w"], cr[0]["h"]) == (f32(c3 - c1), f32(c2 - c0)) and cr[0]["color"] == 0xFFFFFFFF and cr[0]["spacing"] == 0.0,
              "基线（无位移声明）：槽66 传文字块创建的原点＝(帧左沿 c1, 帧底沿 c0)＝%r；w/h＝帧宽高；无阴影拷贝调用" % ((c1, c0),),
              "got=%r" % (cr[0]["origin"] if cr else None,))

    def check_case(label, a, b, frame, rect, scale, want_shadow=None):
        apply_pair(frame, pair_def(a, b))
        cr, sh = slot66(frame)
        want = model_origin(rect, a, b, scale)
        ok = len(cr) == 1 and cr[0]["origin"] == want
        if want_shadow is None:
            ok = ok and sh == []
        else:
            ok = ok and len(sh) == 1
        rep.check(ok, label, "got=%r want=%r" % (cr[0]["origin"] if cr else None, want))
        return cr, sh

    check_case("FontJustificationOffset 0.01 0.0（StandardPopupMenuTitleTemplate）→ 原点＝(左沿＋0.01, 底沿)：%r" % (model_origin(ri, 0.01, 0.0, 1.0),),
               0.01, 0.0, inner, ri, 1.0)
    cr, _ = check_case("FontJustificationOffset 0.015 0.0（CampaignPopupMenuTitleTemplate）→ 原点 x＝左沿＋0.015", 0.015, 0.0, inner, ri, 1.0)
    rep.check(cr[0]["w"] == f32(c3 - c1) and cr[0]["h"] == f32(c2 - c0),
              "位移后 w/h 实参仍＝帧宽高（位移只进原点，不进尺寸；与 B6 自适应体零读站一致）")
    check_case("FontJustificationOffset 0.0 -0.002（EscMenuButtonTextTemplate 形）→ 原点 y＝底沿−0.002（x 不动）：%r"
               % (model_origin(ri, 0.0, -0.002, 1.0),), 0.0, -0.002, inner, ri, 1.0)
    check_case("FontJustificationOffset 0.01 0.001（QuestDialog 形）→ 原点＝(左沿＋0.01, 底沿＋0.001)", 0.01, 0.001, inner, ri, 1.0)

    # 阴影定义叠加：原点不动，尾段阴影拷贝取 rt+0x210
    _, d174 = _run_handler(m, feeds, TOK_SHADOW_OFF, 0.002, -0.002)
    dsh = base.blank(m)
    w32(m, dsh + 0x190, 0x10 | r32(m, d174 + 0x190))
    for o, v in zip((0x1C8, 0x1CC, 0x1D0, 0x1D4), (0.9, 0.0, 0.0, 0.0)):
        wf32(m, dsh + o, v)
    w32(m, dsh + 0x1D8, r32(m, d174 + 0x1D8), r32(m, d174 + 0x1DC))
    apply_pair(inner, dsh)
    cr, sh = slot66(inner)
    rep.check(cr[0]["origin"] == model_origin(ri, 0.01, 0.001, 1.0) and len(sh) == 1 and sh[0][0] == inner + 0x210
              and sh[0][1] == (f32(0.002), f32(-0.002)) and sh[0][2] == 0xE5000000,
              "叠加 FontShadowOffset 0.002 -0.002＋影色：文字块原点不动（仍为上一例）；尾段阴影拷贝调用 EDX＝内帧+0x210、对＝(0.002,-0.002)、影色 0xE5000000",
              "shadow=%s" % ([(hex(e), p, "%08x" % c) for e, p, c, _ in sh],))
    rep.check(m.call(VA_TESTFLAG, args=(4,), ecx=inner)[0] != 0, "同上：旗位 4 置（阴影开）——未声明影色／影偏的下拉标题此位不置 ⇒ 无阴影拷贝")

    # 帧尺度：位移×尺度
    popup2, title2, inner2 = _build_popup(m, parent)
    m.call(VA_SET_SCALE, args=(bits(f32(2.0)),), ecx=inner2 + 0xB4)
    R.eval_layout(m, inner2 + 0xB4)
    ri2 = R.rect(m, inner2 + 0xB4)
    sc = rf32(m, inner2 + 0x114)
    m.call(VA_SET_TEXT, args=(text,), ecx=inner2)
    check_case("帧尺度 2.0（真 FUN_6f0bd7e0 写 +0x114）＋FontJustificationOffset 0.01 0.0 → 原点 x＝左沿＋0.01×2.0：%r"
               % (model_origin(ri2, 0.01, 0.0, 2.0),), 0.01, 0.0, inner2, ri2, sc)
    rep.check(sc == 2.0, "同上：帧尺度读数 2.0、矩形不随尺度变 %r" % (ri2,))
    # 战役模板在尺度 1 的另一帧上复核（两帧互不串扰）
    check_case("第二帧 FontJustificationOffset 0.015 0.0 → 原点 x＝左沿＋0.015×2.0＝%r" % (model_origin(ri2, 0.015, 0.0, 2.0),), 0.015, 0.0, inner2, ri2, sc)

    px = f32(0.01 * (VIEW_W / 0.8))
    rep.note("参考视口 %d×%d（UI 域 0.8×0.6 ⇒ x/y 各 1000px／UI 单位）：Standard/EscMenu/BattleNet 下拉标题文字左内缩＝0.01×1000＝%rpx、"
             "Campaign＝0.015×1000＝%rpx；EscMenuButtonTextTemplate 纵向＝−0.002×1000＝−2px（y-up，屏幕系下移 2px）。" % (VIEW_W, VIEW_H, px, f32(0.015 * 1000)))
    if hasattr(rep, "stubs_note"):
        rep.note(rep.stubs_note)


# ---------------------------------------------------------------- E. 语料
def section_corpus(rep, opts):
    rep.head("\n## E. FDF 语料（有效源 War3Patch.mpq ＞ War3xLocal.mpq；E-0130 基线）")
    if not opts.get("mpq") or not opts.get("mpq2"):
        rep.skip("语料节：未给 --mpq/--mpq2（或本机缺席）")
        return
    from probe_e0167_fdf_panels import Archive, strip_comments
    for tag, key, want in (("War3Patch.mpq", "mpq", MPQ_PATCH_SHA256), ("War3xLocal.mpq", "mpq2", MPQ_LOCAL_SHA256)):
        h = hashlib.sha256()
        with open(opts[key], "rb") as f:
            for chunk in iter(lambda: f.read(1 << 20), b""):
                h.update(chunk)
        rep.check(h.hexdigest() == want, "%s sha256 对 E-0130 基线" % tag, h.hexdigest())
    tables = base.load_explode_tables()
    arcs = {"War3Patch.mpq": Archive(opts["mpq"]), "War3xLocal.mpq": Archive(opts["mpq2"])}
    files = {}
    for tag in ("War3xLocal.mpq", "War3Patch.mpq"):                                               # 后写＝高优先
        arc = arcs[tag]
        lf, st = base.read_any(arc, "(listfile)", tables)
        for name in [n for n in lf.decode("latin-1").split("\r\n") if n.lower().endswith(".fdf")]:
            body, st = base.read_any(arc, name, tables)
            if body is not None:
                files[name] = (tag, body)
    rep.check(len(files) == 88, "两档全 FDF 有效源合计 88 件（War3Patch 60＋War3xLocal 37−同名覆盖 9）", "n=%d" % len(files))
    for name, want in ((STD_TEMPLATES, STD_TEMPLATES_SHA256), (ESC_TEMPLATES, ESC_TEMPLATES_SHA256), (OPTIONS_MENU, OPTIONS_MENU_SHA256)):
        body = files[name][1]
        rep.check(hashlib.sha256(body).hexdigest() == want, "%s sha256 对既档锚（%s）" % (name.replace(chr(92), "/"), files[name][0]),
                  "%dB" % len(body))

    for tag, name, btn, btype, txt, just, inset in POPUP_TITLE_TEMPLATES:
        src, body = files[name]
        text = strip_comments(body.decode("latin-1").lstrip("\ufeff"))
        bblock, head = block_of(text, btype, btn)
        ok = src == tag and bblock is not None
        detail = "absent" if bblock is None else ""
        if ok:
            props = own_props(bblock)
            bt = prop_value(props, "ButtonText")
            tblock, _ = block_of(bblock, "TEXT", txt) if bt and bt[0].strip('"') == txt else (None, None)
            ok = bt is not None and bt[0].strip('"') == txt and tblock is not None
            if ok:
                tp = own_props(tblock)
                jo = prop_value(tp, "FontJustificationOffset")
                absent = all(prop_value(tp, a) is None for a in ("FontShadowOffset", "FontShadowColor", "FontJustificationH", "FontJustificationV"))
                ok = jo is not None and (float(jo[0]), float(jo[1])) == just and len(jo) == 2 and absent and prop_value(tp, "FontFlags") is not None
                detail = "just=%s absent=%s" % (jo, absent)
        rep.check(ok, "%s %s：按钮 ButtonText→%s；子 TEXT 仅 FontJustificationOffset %s %s＋FontFlags（无影偏/影色/JustH/JustV 属性）"
                  % (tag, btn, txt, just[0], just[1]), detail)

    # PopupButtonInset 与标题内缩同值（Standard／Campaign）
    src, body = files[STD_TEMPLATES]
    text = strip_comments(body.decode("latin-1").lstrip("\ufeff"))
    for pop, want in (("StandardPopupMenuTemplate", 0.01), ("CampaignPopupMenuTemplate", 0.015)):
        blk, _ = block_of(text, "POPUPMENU", pop)
        ins = prop_value(own_props(blk), "PopupButtonInset") if blk else None
        rep.check(ins is not None and float(ins[0]) == want, "%s：PopupButtonInset＝%r（箭头右内缩，与标题文字左内缩同值）" % (pop, want), "got=%s" % (ins,))

    # Options 屏链：OptionsPopupMenuTemplate→PopupMenuTitle→StandardPopupMenuTitleTemplate（无覆盖）
    src, body = files[OPTIONS_MENU]
    otext = strip_comments(body.decode("latin-1").lstrip("\ufeff"))
    blk, _ = block_of(otext, "POPUPMENU", "OptionsPopupMenuTemplate")
    props = own_props(blk) if blk else []
    ok = src == "War3Patch.mpq" and prop_value(props, "PopupTitleFrame") == ['"PopupMenuTitle"']
    tb, _ = block_of(otext, "GLUETEXTBUTTON", "PopupMenuTitle")
    ok = ok and tb is not None and 'INHERITS WITHCHILDREN "StandardPopupMenuTitleTemplate"' in tb.split("{")[0] and own_props(tb) == []
    rep.check(ok, "OptionsMenu.fdf：OptionsPopupMenuTemplate.PopupTitleFrame＝PopupMenuTitle；PopupMenuTitle INHERITS WITHCHILDREN StandardPopupMenuTitleTemplate 且块体为空（标题文字属性无本地覆盖）")
    present = []
    for nm in OPTIONS_POPUPS:
        for ft in ("POPUPMENU", "GLUEPOPUPMENU"):
            pb, ph = block_of(otext, ft, nm)
            if pb:
                present.append(nm)
                break
        if pb:
            present[-1] = (nm, 'INHERITS WITHCHILDREN "OptionsPopupMenuTemplate"' in pb.split("{", 1)[0] and 'Frame "TEXT" "PopupMenuTitle"' not in pb)
    rep.check(len(present) == 11 and all(x[1] for x in present),
              "Options 屏 11 个下拉实例全部 INHERITS WITHCHILDREN OptionsPopupMenuTemplate（无本地 PopupTitleFrame 覆写）⇒ 标题文字生效属性＝FontJustificationOffset 0.01 0.0",
              "n=%d" % len(present))

    nj = sum(len(re.findall(r"\bFontJustificationOffset\b", strip_comments(b.decode("latin-1")))) for _, b in files.values())
    ns = sum(len(re.findall(r"\bFontShadowOffset\b", strip_comments(b.decode("latin-1")))) for _, b in files.values())
    rep.check(nj == JUSTOFF_CENSUS and ns == SHADOWOFF_CENSUS,
              "有效源全 FDF 普查：FontJustificationOffset %d 处／FontShadowOffset %d 处" % (JUSTOFF_CENSUS, SHADOWOFF_CENSUS),
              "just=%d shadow=%d" % (nj, ns))
    titles = {btn: just for _, _, btn, _, _, just, _ in POPUP_TITLE_TEMPLATES}
    rep.note("四下拉标题模板 FontJustificationOffset：%s；另 7 处＝EscMenuButtonTextTemplate 0.0 -0.002／BattleNet·ButtonBarTextTemplate 0.0 -0.001×2／"
             "BattleNetStatusBox 0.0 0.0×2／QuestDialog 0.01 0.001×2。" % ("；".join("%s %s %s" % (k, v[0], v[1]) for k, v in titles.items()),))


def main():
    argv = sys.argv[1:]
    opts = {"write": "--write" in argv, "check": "--check" in argv}
    for flag in ("--mpq", "--mpq2"):
        if flag in argv:
            opts[flag[2:]] = argv[argv.index(flag) + 1] if os.path.exists(argv[argv.index(flag) + 1]) else None
    args = [a for i, a in enumerate(argv) if not a.startswith("--") and (i == 0 or argv[i - 1] not in ("--mpq", "--mpq2"))]
    if not args:
        print("usage: probe_e0339_text_origin_offset.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]")
        sys.exit(2)
    dll = args[0]
    pe = PE(dll)
    dis = Dis(pe)
    rep = Report()
    rep.head("# 下拉标题文字原点位移链定谳摘要（FontJustificationOffset／FontShadowOffset 名效勘正；E-0339，2026-12-11）")
    rep.note("Game.dll sha256=%s" % hashlib.sha256(pe.raw).hexdigest())
    rep.note("结论：FontJustificationOffset(0x172)→def+0x1e0/+0x1e4（掩码 8）→APPLY &8→FUN_6f0a9fe0→rt+0x208/+0x20c→槽66 原点＝帧原点＋对×帧尺度"
             "（整段文字位移）；FontShadowOffset(0x174)→def+0x1d8/+0x1dc（掩码 0x80）→APPLY &0x90→FUN_6f0a9390→rt+0x210/+0x214→槽66 尾阴影拷贝位移。"
             "引擎语义与属性名一致；E-0275 事实⑥／E-0224② 勘误二「名效倒挂」系两 token 定义侧写站认反，自本档起作废。")
    rep.section("A", lambda: section_a(rep, pe, dis))
    rep.section("B", lambda: section_b(rep, pe, dis))
    rep.section("C", lambda: section_c(dll, rep))
    rep.section("D", lambda: section_d(dll, rep))
    rep.section("E", lambda: section_corpus(rep, opts))
    rep.head("\n-- SUMMARY PASS=%d FAIL=%d SKIP=%d" % (rep.passed, rep.failed, rep.skipped))
    text = "\n".join(rep.lines) + "\n"
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("PASS=%d FAIL=%d SKIP=%d sha256=%s" % (rep.passed, rep.failed, rep.skipped, digest))
    if rep.failed:
        for ln in rep.lines:
            if "[FAIL]" in ln:
                print(ln)
    if opts["write"] and not rep.failed:
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%dB, sha256=%s)" % (SUMMARY_OUT, len(text.encode("utf-8")), digest))
    if opts["check"]:
        with open(SUMMARY_OUT, "rb") as f:
            same = f.read() == text.encode("utf-8")
        print("CHECK %s" % ("OK" if same else "MISMATCH"))
        sys.exit(0 if same else 1)
    sys.exit(1 if rep.failed else 0)


if __name__ == "__main__":
    main()
