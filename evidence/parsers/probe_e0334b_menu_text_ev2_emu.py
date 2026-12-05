# probe_e0334b_menu_text_ev2_emu.py v1 -- 菜单文字面第二班（M-TEXT-EV2，纯取证）：承接 E-0334 与其两窗消费移交未决。
#   静态字节校验 + Unicorn 真字节执行台对拍（零桥、零启动 War3.exe、确定性输出）。基础设施复用 probe_e0334（boot/替身/测宽钩）。
# 覆盖：
#   A: 目标身份与本班锚（常量 0.01 边距、布局子对象 vtable 0x6f95a848 槽4=GetRect）
#   B: Q1 CEditBox 槽66 FUN_6f0b0a70 全体真字节：选区滚动算术（+0x22c 态迁移/左 15 字保留带/右越界半视口居中/
#      第三分支 min 钳）＋滚动域钳入容器 +0x168/+0x16c（+0x170..+0x17c 域）＋槽8 实参＋GetRect 门＋选区端 +0x214/+0x218 消费
#   C: Q2 CScreenFrame 真 ctor（vt 0x6f95d2e4 写站→函数域；+0x30/+0x34 字节面＋调用站普查＝负结论通道一；执行台终态）
#   D: Q3 CListBoxItem 布局求值槽与内缩写方（负结论双通道）＋悬停高亮绘制站
#   E: Q4 字形度量生成侧（GLYPHBITMAPDATA +0x28/+0x34 写站；+0xa4/+0x1b0 真字体取值关系）＋kerning 包装带真体
#      （6f7c1980/6f7c1ac0/6f0e1bb0；kern 原始单位）
#   F: Q5 光标面余项（槽8 体 FUN_6f09cf10；FUN_6f0a3680 dt 钳位写方；槽15 路由；光标帧 +0x1f0 旗标块）
#   G: Q6 余项（初始文本 SetText 调用站；6f0b0350/6f099ac0 调用站；FontFlags 源名；FUN_6f2a2540 外层；FUN_6f7712e0 域外）
# 用法：
#   python -I evidence/parsers/probe_e0334b_menu_text_ev2_emu.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import capstone  # noqa: E402
import probe_e0334_menu_text_fonts_emu as base  # noqa: E402  （基础设施：boot/build_editbox/measure_hook/setpoint_logger/Report）
from probe_e0334_menu_text_fonts_emu import bits, cstr, f32, r32, rf32, w32, wf32  # noqa: E402

GAME_DLL_SHA256 = base.GAME_DLL_SHA256
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0334b-menu-text-ev2-emu.txt"))
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = False
IMG = None  # 延迟装配：Game.dll 全文件字节＋节表（sweep/字节门用）


def load_img(dll_path):
    """PE 全文件字节＋VA→文件偏移（节表定值；E-0231 记录三段 delta 一致）。"""
    global IMG
    if IMG is not None:
        return IMG
    data = open(dll_path, "rb").read()
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base_ = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base_ + va, vsize, raw, rsize))
    IMG = (data, base_, secs)
    return IMG


def va_off(va):
    data, _, secs = IMG
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva), name
    return None, None


def img_bytes(va, n):
    o, _ = va_off(va)
    return IMG[0][o:o + n]


def img_r32(va):
    o, _ = va_off(va)
    return struct.unpack_from("<I", IMG[0], o)[0]


def disasm_range(start_va, nbytes):
    o, _ = va_off(start_va)
    out = []
    for ins in MD.disasm(IMG[0][o:o + nbytes], start_va):
        out.append((ins.address, ins.size, ins.mnemonic, ins.op_str))
        if ins.mnemonic == "ret":
            break
    return out


def sweep(entry, to_padding=True):
    """真体域线性反汇编（probe_e0334 同构：ret 后 CC 填充/下一序言即止）。"""
    o, _ = va_off(entry)
    data = IMG[0]
    out = []
    for ins in MD.disasm(data[o:o + 0x40000], entry):
        out.append(ins)
        if ins.mnemonic == "ret":
            nxt = data[ins.address - entry + o + ins.size:ins.address - entry + o + ins.size + 3]
            if to_padding and (nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec"):
                break
    return out


def body_range(entry):
    ins = sweep(entry)
    return entry, ins[-1].address + ins[-1].size, len(ins)


# ---------------------------------------------------------------- A
def section_a(dll_path, rep):
    rep.head("\n## A. 目标身份与本班锚")
    data = open(dll_path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256", sha)
    load_img(dll_path)
    # 本班锚：常量与槽址
    anchors = [
        (0x6F95BE1C, bits(f32(0.01)), "槽66 右缘边距常量 0.01f"),
        (0x6F95A590, 0x80000000, "符号位掩码 -0.0"),
        (0x6F950D88, bits(f32(0.5)), "0.5f（右越界半视口居中）"),
    ]
    for va, want, label in anchors:
        got = img_r32(va)
        rep.check(got == want, "常量 %s" % label, "va=0x%08x bits=0x%08x" % (va, got))
    lvt = 0x6F95A848
    lvt_sf = 0x6F95AABC
    rep.check(img_r32(lvt + 0x10) == 0x6F0BCE10 and img_r32(lvt_sf + 0x10) == 0x6F0BCE10,
              "布局子对象 vtable（CFrame 0x6f95a848／CScrollFrame 覆写 0x6f95aabc）槽4 同体＝GetRect FUN_6f0bce10",
              "got=0x%08x/0x%08x" % (img_r32(lvt + 0x10), img_r32(lvt_sf + 0x10)))
    rep.check(img_r32(lvt + 0x18) == 0x6F0BCE40 and img_r32(lvt + 0x1C) == 0x6F0BCDF0
              and img_r32(lvt_sf + 0x18) == 0x6F0BCE40 and img_r32(lvt_sf + 0x1C) == 0x6F0BCDF0,
              "layout vt+0x18/+0x1c＝GetWidth/GetHeight 基体（0x6f0bce40/0x6f0bcdf0，两表同值）",
              "got=0x%08x/0x%08x" % (img_r32(lvt_sf + 0x18), img_r32(lvt_sf + 0x1C)))
    got = img_bytes(0x6F0A3C4E, 10).hex().upper()
    rep.check(got == "C786B4000000BCAA956F", "CScrollFrame ctor 布局表覆写站 0x6f0a3c4e＝mov [esi+0xb4],0x6f95aabc（站 0x6f0a3c54 起 4 字节＝imm32）",
              "got=%s" % got)
    s8 = img_r32(0x6F95BCBC + 0x20)
    rep.check(s8 == 0x6F09CF10, "CEditBox vt+0x20（槽8）＝FUN_6f09cf10（CScrollFrame 同槽同体＝基共享）", "got=0x%08x" % s8)
    s66t = img_r32(0x6F95B050 + 0x108)
    rep.check(s66t == 0x6F0AA2D0, "CTextFrame vt+0x108（槽66 上冒体）＝FUN_6f0aa2d0", "got=0x%08x" % s66t)
    # 槽66 真体域
    lo, hi, n = body_range(0x6F0B0A70)
    rep.check(lo == 0x6F0B0A70 and hi == 0x6F0B0FB6 and n == 363,
              "槽66 FUN_6f0b0a70 真体域＝[0x6f0b0a70,0x6f0b0fb6)（363 条指令）", "got=[0x%08x,0x%08x) %d 条" % (lo, hi, n))


# ---------------------------------------------------------------- B（Q1：槽66 选区滚动算术）
# 手写读码模型（与 asm 逐支对拍；测宽替身 width_of(ln)=ln*WPP 像素；WPP=每字节 5px）
WPP = 5.0
MARGIN = 0.01


def width_of_model(n):
    return f32(f32(WPP) * n)


def slot66_model(text_len, cursor, st22c, scroll_old, vw, wpp=WPP, margin=MARGIN):
    """槽66 滚动算术模型；返回 (new_scroll_x, new_scroll_y, st22c', w_cursor)。
    text_len=字节数；cursor=游标字节偏移；vw=视口宽（rect[3]-rect[1]）。"""
    w_cur = f32(wpp * cursor)
    w_full = f32(wpp * text_len)
    w_prev = f32(wpp * (cursor - 1)) if cursor > 1 else 0.0
    st = st22c
    if cursor <= 1:
        st = 1
    if w_full <= vw:
        new, st = 0.0, 1
    else:
        if st != 0 and w_cur > vw:
            st = 0
        if st == 0 and f32(w_full - vw) > w_prev:
            st = 1
        if f32(-scroll_old) > w_prev:
            n15 = cursor - 15 if cursor > 15 else 0
            new = f32(-f32(wpp * n15))
        else:
            if f32(f32(w_cur - vw) + margin) <= f32(-scroll_old):
                if st != 0:
                    bound = f32(-w_prev)
                    new = scroll_old if scroll_old > bound else bound
                else:
                    bound = f32(f32(vw - w_cur) - margin)
                    new = scroll_old if bound > scroll_old else bound
            else:
                new = f32(f32(vw * f32(0.5)) - w_cur)
    # 钳入容器滚动域（min_x=[+0x170], max_x=[+0x178]；scroll_y 走 +0x174/+0x17c 且候选恒 0）
    return new, 0.0, st, w_cur


def clamp_scroll(cand, mn, mx):
    """asm 钳形：lower/upper 交替 comiss（正则化即 clamp(cand,[mn,mx])；mn/mx=±inf 时透传）。"""
    lo = f32(mn if 0.0 <= mn else 0.0)
    if mx <= lo:
        return mx
    return cand if cand > mn else mn


def section_b(dll_path, rep):
    rep.head("\n## B. Q1 CEditBox 槽66 FUN_6f0b0a70 真字节：选区滚动算术／滚动域钳入／槽8 实参／GetRect 门")
    m = base.boot(dll_path, rep)
    base.init_default_fonts(m)
    sp, ml = [], []
    eb, parent = base.build_editbox(m, sp, ml, width_of=lambda ln: f32(WPP * ln))
    c250 = r32(m, eb + 0x250)
    lay = c250 + 0xB4
    rep.check(r32(m, lay) == 0x6F95AABC, "容器布局子对象 [+0x250+0xb4] vtable＝0x6f95aabc（CScrollFrame ctor 0x6f0a3c54 覆写）",
              "got=0x%08x" % r32(m, lay))
    rep.check(r32(m, eb + 0x214) == 0 and r32(m, eb + 0x218) == 0, "ctor 初始化 +0x214/+0x218（选区端实测宽）＝0（0x6f0ae339/0x6f0ae343）",
              "got=%d/%d" % (r32(m, eb + 0x214), r32(m, eb + 0x218)))
    st_init = r32(m, eb + 0x22C)
    rep.check(st_init == 0, "ctor 不写 +0x22c（滚动态）＝零初始化（BSS 零页）", "got=%d" % st_init)
    rep.stubs.append("B：FUN_6f17fb90 测宽替身（width_of(ln)=ln×5px；模型同参）；槽8 FUN_6f09cf10 记录替身（argc=1＝真体 ret 4，"
                     "真体另证于本班：FUN_6f09cf10→FUN_6f09cee0 换全局焦点帧 0x6fbb9d94）；容器布局 GetRect 走真字节（写 +0x44..+0x54 四浮点＋门 +0x54=1）")

    # 槽8 记录替身（真体＝FUN_6f09cf10→FUN_6f09cee0；ret 4 ⇒ argc=1）
    from unicorn import x86_const as xr0
    slot8_log = []
    m.add_func_hook(0x6F09CF10, lambda mc, ab: (slot8_log.append((mc.mu.reg_read(xr0.UC_X86_REG_ECX), r32(mc, ab))), 1, 0)[1:])

    def set_rect(top, left, bottom, right):
        """rect 字段序＝(top, left, bottom, right)：槽66 读 vw＝rect[3]−rect[1]＝right−left。"""
        wf32(m, lay + 0x44, top)
        wf32(m, lay + 0x48, left)
        wf32(m, lay + 0x4C, bottom)
        wf32(m, lay + 0x50, right)
        w32(m, lay + 0x54, 1)

    def clr_rect():
        w32(m, lay + 0x54, 0)

    txt = m.alloc(64)
    TEXT = b"ABCDEFGHIJKLMNOPQRSTUVWX"  # 24 字节
    m.mu.mem_write(txt, TEXT + b"\0")
    m.call(0x6F0B0450, args=(txt, 1), ecx=eb)  # SetText：+0x1e4/1e8/游标=尾
    rep.check(r32(m, eb + 0x1E8) == 24 and r32(m, eb + 0x21C) == r32(m, eb + 0x1E4) + 24,
              "SetText 24 字节：+0x1e8=24、游标＝串尾")

    def run_slot66(cursor_off, st22c, scroll_old):
        w32(m, eb + 0x21C, r32(m, eb + 0x1E4) + cursor_off)
        w32(m, eb + 0x22C, st22c)
        wf32(m, c250 + 0x168, scroll_old)
        m.call(0x6F0B0A70, ecx=eb)
        return r32(m, c250 + 0x168), rf32(m, c250 + 0x168), r32(m, eb + 0x22C)

    # V1 全文适配视口（vw=200 > 120）→ scroll=0、态=1
    set_rect(0.0, 0.0, 600.0, 200.0)
    slot8_log.clear()
    sx, sy, st = run_slot66(24, 0, -70.0)
    got = (bits(sy) if False else struct.unpack("<f", struct.pack("<I", r32(m, c250 + 0x16C)))[0],)
    want = slot66_model(24, 24, 0, -70.0, 200.0)
    rep.check((bits(rf32(m, c250 + 0x168)), st) == (bits(want[0]), want[2]) and r32(m, c250 + 0x16C) == 0x00000000,
              "V1 全文适配（vw=200）：scroll_x=0、态=1、scroll_y=0", "got scroll=%s 态=%d want=%s" % (hex(bits(rf32(m, c250 + 0x168))), st, want[:3]))
    rep.check(slot8_log == [(eb, 0)], "V1 槽8 实参＝0（域A 位2 禁用与位0x20 焦点皆清）", "got=%s" % (slot8_log,))
    # V2 右越界（vw=100，游标=尾 24，态 1→0）→ scroll=vw/2−w=−70
    set_rect(0.0, 0.0, 600.0, 100.0)
    want = slot66_model(24, 24, 1, -70.0, 100.0)
    sx, sy, st = run_slot66(24, 1, -70.0)
    rep.check((bits(rf32(m, c250 + 0x168)), st) == (bits(want[0]), want[2]),
              "V2 右越界（vw=100，游标=尾）：态 1→0、scroll=vw×0.5−w=−70", "got=(%s,%d) want=%s" % (hex(bits(rf32(m, c250 + 0x168))), st, want[:3]))
    # V3 左支（旧 scroll=−70，游标=3）→ scroll=−w(前缀 max(3−15,0)=0)=0
    want = slot66_model(24, 3, 1, -70.0, 100.0)
    run_slot66(3, 1, -70.0)
    rep.check(bits(rf32(m, c250 + 0x168)) == bits(want[0]),
              "V3 左支（scroll=−70、游标=3，前字出左缘）：scroll=−w(前缀 max(3−15,0))=0", "got=%s want=%s" % (hex(bits(rf32(m, c250 + 0x168))), hex(bits(want[0]))))
    # V4 左支带保留带（旧 scroll=−100，游标=20）→ n15=5、scroll=−25
    want = slot66_model(24, 20, 1, -100.0, 100.0)
    run_slot66(20, 1, -100.0)
    rep.check(bits(rf32(m, c250 + 0x168)) == bits(want[0]) and want[0] == -25.0,
              "V4 左支 15 字保留带（scroll=−100、游标=20）：scroll=−w(前缀 5)=−25", "got=%s" % hex(bits(rf32(m, c250 + 0x168))))
    # V5 第三分支态 1 保持（scroll=−25、游标=20：w=100 不超视口、(w−vw+c)=0.01 ≤ 25）
    want = slot66_model(24, 20, 1, -25.0, 100.0)
    sx, sy, st = run_slot66(20, 1, -25.0)
    rep.check((bits(rf32(m, c250 + 0x168)), st) == (bits(want[0]), want[2]) and want[0] == -25.0,
              "V5 第三分支态1 保持（scroll=−25、游标=20）：scroll 不变", "got=(%s,%d)" % (hex(bits(rf32(m, c250 + 0x168))), st))
    # V6 第三分支态 1 → 钳 −w_prev（scroll=−90、游标=20：−w_prev=−95 ≤ −90 → 不动？−90>−95 保持）
    want = slot66_model(24, 20, 1, -90.0, 100.0)
    sx, sy, st = run_slot66(20, 1, -90.0)
    rep.check((bits(rf32(m, c250 + 0x168)), st) == (bits(want[0]), want[2]),
              "V6 第三分支态1 min 钳（scroll=−90、游标=20，w_prev=95）：scroll=max(−90,−95)保持−90", "got=(%s,%d) want=%s" % (hex(bits(rf32(m, c250 + 0x168))), st, want[:3]))
    # V7 左支深滚动（scroll=−98、游标=20：−scroll=98 > w_prev=95 → 左支 n15=5 → scroll=−25）
    want = slot66_model(24, 20, 1, -98.0, 100.0)
    sx, sy, st = run_slot66(20, 1, -98.0)
    rep.check((bits(rf32(m, c250 + 0x168)), st) == (bits(want[0]), want[2]) and want[0] == -25.0,
              "V7 左支深滚动（scroll=−98、游标=20）：−scroll=98>w_prev=95 → scroll=−w(前缀5)=−25", "got=(%s,%d) want=%s" % (hex(bits(rf32(m, c250 + 0x168))), st, want[:3]))
    # V8 第三分支态 0 右缘钳（scroll=−70、态 0、游标=24：bound=vw−w−c=−20.01 > −70 → scroll=−20.01）
    want = slot66_model(24, 24, 0, -70.0, 100.0)
    sx, sy, st = run_slot66(24, 0, -70.0)
    rep.check((bits(rf32(m, c250 + 0x168)), st) == (bits(want[0]), want[2]),
              "V8 第三分支态0 右缘钳（scroll=−70、游标=尾）：scroll=vw−w−c=−20.01", "got=(%s,%d) want=%s" % (hex(bits(rf32(m, c250 + 0x168))), st, want[:3]))
    # V9 游标≤1：态=1、w_prev=0（scroll 保持 0）
    want = slot66_model(24, 1, 0, 0.0, 100.0)
    sx, sy, st = run_slot66(1, 0, 0.0)
    rep.check((bits(rf32(m, c250 + 0x168)), st) == (bits(want[0]), want[2]) and want[2] == 1,
              "V9 游标≤1（游标=1）：态=1、scroll=0", "got=(%s,%d)" % (hex(bits(rf32(m, c250 + 0x168))), st))
    # V10 滚动域钳入（+0x170=−10、+0x178=+8：候选 −70 → −10）
    wf32(m, c250 + 0x170, -10.0)
    wf32(m, c250 + 0x178, 8.0)
    run_slot66(24, 1, -70.0)
    rep.check(f32(struct.unpack("<f", struct.pack("<I", r32(m, c250 + 0x168)))[0]) == -10.0,
              "V10 滚动域钳入（min_x=−10、max_x=+8）：scroll=−10（候选 −70 被钳）",
              "got=%s" % hex(bits(rf32(m, c250 + 0x168))))
    wf32(m, c250 + 0x170, struct.unpack("<f", struct.pack("<I", 0xFF800000))[0])
    wf32(m, c250 + 0x178, struct.unpack("<f", struct.pack("<I", 0x7F800000))[0])
    # V11 GetRect 门：+0x54=0 → 槽66 早退（scroll 不动、槽8 不调）
    clr_rect()
    wf32(m, c250 + 0x168, -33.0)
    slot8_log.clear()
    m.call(0x6F0B0A70, ecx=eb)
    rep.check(f32(struct.unpack("<f", struct.pack("<I", r32(m, c250 + 0x168)))[0]) == -33.0 and slot8_log == [],
              "V11 GetRect 门（+0x54=0）：槽66 早退——滚动不动、槽8 不调、SetPoint 五站已发", "scroll=%s slot8=%s" % (hex(bits(rf32(m, c250 + 0x168))), slot8_log))
    # V12 槽8 实参＝1（置域A 位0x20 焦点）
    set_rect(0.0, 0.0, 600.0, 100.0)
    m.call(0x6F0BE2D0, args=(0x20,), ecx=eb)  # 域A 置位（焦点）
    slot8_log.clear()
    run_slot66(24, 1, -70.0)
    rep.check(slot8_log and slot8_log[-1] == (eb, 1), "V12 槽8 实参＝1（域A 位0x20 焦点置位）", "got=%s" % (slot8_log,))
    m.call(0x6F0BF2F0, args=(0x20,), ecx=eb)  # 清位
    # V13 选区端消费：+0x214/+0x218 进 SetPoint x（选区高亮帧锚）
    sp.clear()
    w32(m, eb + 0x214, bits(3.5))
    w32(m, eb + 0x218, bits(7.5))
    run_slot66(20, 1, -70.0)
    h264 = r32(m, eb + 0x264)
    got_sel = [(p[1], p[4]) for p in sp if p[0] == h264 + 0xB4]
    want_l = bits(f32(3.5 + f32(WPP * 20)))
    want_r = bits(f32(7.5 + f32(WPP * 20)))
    rep.check(len(got_sel) == 2 and got_sel[0] == (3, want_l) and got_sel[1] == (5, want_r),
              "V13 选区端消费：+0x264 LEFT(锚3) x=+0x214+w=103.5、RIGHT(锚5) x=+0x218+w=107.5（+0x268 同取 +0x218+w）",
              "got=%s want=[(3,%s),(5,%s)]" % ([(g[0], hex(g[1])) for g in got_sel], hex(want_l), hex(want_r)))
    rep.note("槽66 全式：①SetText(+0x254, 全文)；②柄/高链 FUN_6f0999b0/6f0999d0(+0x254)；③edi=显示文本 FUN_6f0a99a0(+0x254,1)（空→strdup \"\" 行0x271）；"
             "④w=测宽(柄,edi,len=游标偏移,h,&w,0,0xC000)；⑤SetPoint 五站（光标+0x258 与尾帧+0x25c LEFT←w；选区+0x264 LEFT←+0x214+w、RIGHT←+0x218+w；+0x268 BOTTOMLEFT←自身 TOPLEFT←+0x218+w）；"
             "⑥GetRect 门＝容器布局子对象槽4 FUN_6f0bce10（[+0x54]≠0 → 出参16B=[+0x44..+0x50] 四浮点、返1；门闭→早退）；⑦槽8(禁用|焦点)；⑧vw=rect[3]−rect[1]；"
             "⑨全文宽、w(游标−1 前缀)（游标≤1→0 且态=1）；⑩滚动算术（模型 slot66_model）；⑪scroll_x 钳入 [max(0,min_x),max_x]、scroll_y=同形钳(0)；⑫+0x254 槽66 上冒；⑬free edi（行 0x28d/0x2f5）")
    rep.note("滚动态 +0x22c 迁移（真字节）：ctor 零；Home(0x20a) 写 1（0x6f0aefb2）；游标≤1 写 1；全文适配视口写 1；溢出且（态≠0→w_cursor>vw 清 0）→（态=0 时 全文宽−vw>w_prev 置 1）；"
             "第三分支界＝态1:−w(游标−1 前缀)、态0:vw−w_cursor−0.01；右越界=vw×0.5−w_cursor；左支=−w(前缀 max(游标−15,0))；scroll_y 恒=clamp(0,[min_y,max_y])（±inf→0）")


# ---------------------------------------------------------------- C（Q2：CScreenFrame ctor）
VT_SF_CTOR = 0x6F0C9BF0


def section_c(dll_path, rep):
    rep.head("\n## C. Q2 CScreenFrame 真 ctor＝FUN_6f0c9bf0：屏帧自身柄/字号零写（负结论双通道）")
    # 静态门：ctor 体域＋字节面
    lo, hi, n = body_range(VT_SF_CTOR)
    rep.check(lo == 0x6F0C9BF0 and n == 63, "CScreenFrame ctor 真体域 [0x6f0c9bf0,…)（63 条指令）", "lo=0x%08x n=%d" % (lo, n))
    ins = sweep(VT_SF_CTOR)
    disps = set()
    calls = set()
    for i in ins:
        t = "%s %s" % (i.mnemonic, i.op_str)
        if "+ 0x30]" in t or "+ 0x34]" in t:
            disps.add(i.address)
        if i.mnemonic in ("call", "jmp") and i.op_str.startswith("0x"):
            calls.add(int(i.op_str, 16))
    rep.check(not disps, "ctor 体零 +0x30/+0x34 操作数（负结论通道一·字节面）", "hits=%s" % [hex(a) for a in sorted(disps)])
    rep.check(0x6F09CE60 not in calls and 0x6F09CEA0 not in calls,
              "ctor 体零 SetFont(6f09ce60)/字号(6f09cea0) 直调", "calls含=%s" % [hex(c) for c in sorted(calls)])
    got = img_bytes(0x6F0C9C26, 6).hex().upper()
    rep.check(got == "C703E4D2956F", "ctor vt 写站 0x6f0c9c26＝mov [ebx],0x6f95d2e4", "got=%s" % got)
    got = img_bytes(0x6F0C9C2C, 10).hex().upper()
    rep.check(got == "C783B4000000CCD3956F", "ctor 布局表写站 0x6f0c9c2c＝mov [ebx+0xb4],0x6f95d3cc", "got=%s" % got)
    got = img_bytes(0x6F0C9C3D, 10).hex().upper()
    rep.check(got == "C7836801000000000000", "ctor [ebx+0x168]=0（惰性 CMessageFrame 槽，E-0334 事实⑤ 呼应）", "got=%s" % got)
    # 三个创建点体域零字体 setter 直调（负结论通道一·补）
    for entry in (0x6F0C9FA0, 0x6F2A78C0, 0x6F349FA0):
        cs = set()
        for i in sweep(entry):
            if i.mnemonic == "call" and i.op_str.startswith("0x"):
                cs.add(int(i.op_str, 16))
        rep.check(0x6F09CE60 not in cs and 0x6F09CEA0 not in cs,
                  "创建点 0x%08x 体域零 SetFont/字号直调" % entry, "n_calls=%d" % len(cs))
    # 执行台：跑 ctor 读终态（负结论通道二）
    m = base.boot(dll_path, rep)
    m.add_func_hook(0x6F771AB4, base.ret0(5))  # vector 构造原语替身（元素构造/分配级联不入证据；+0x170..+0x17c 保持 0，ctor 尾释放环零副作用）
    rep.stubs.append("C：FUN_6f771ab4（4 槽 vector 构造原语）替身 argc=5；基 ctor FUN_6f0a0b80 及其余全真字节")
    obj = m.alloc(0x400)
    m.call(VT_SF_CTOR, ecx=obj)
    rep.check(r32(m, obj) == 0x6F95D2E4 and r32(m, obj + 0xB4) == 0x6F95D3CC,
              "ctor 后 vt=0x6f95d2e4／布局表 [+0xb4]=0x6f95d3cc",
              "vt=0x%08x lay=0x%08x" % (r32(m, obj), r32(m, obj + 0xB4)))
    rep.check(r32(m, obj + 0x30) == 0 and r32(m, obj + 0x34) == 0,
              "ctor 后屏帧自身柄 [+0x30]=0／字号 [+0x34]=0（负结论通道二·执行台）——未决③ 闭：字体父链缺省档 0.012 前提成立（屏根帧不自设字体）",
              "h30=0x%x s34=0x%x" % (r32(m, obj + 0x30), r32(m, obj + 0x34)))
    rep.check(r32(m, obj + 0x168) == 0 and r32(m, obj + 0x16C) == 0, "ctor 后 +0x168/+0x16c＝0（子帧槽清零）")


# ---------------------------------------------------------------- D（Q3：项帧布局求值槽／内缩负结论／悬停高亮绘制站）
VT_ITEM = 0x6F95B9DC
VT_ITEM_LAY = 0x6F95BAF4


def section_d(dll_path, rep):
    rep.head("\n## D. Q3 CListBoxItem：布局求值槽＝自适应宽高（无内缩项，未决② 负结论双通道）＋悬停高亮绘制站＝项 slot66→惰性高亮子件")
    # 静态门：vt 差与布局表
    diffs = {k: img_r32(VT_ITEM + k) for k in range(0, 0x120, 4) if img_r32(VT_ITEM + k) != img_r32(0x6F95B050 + k)}
    want = {0x004: 0x6F0ACA80, 0x0EC: 0x6F0ACB40, 0x108: 0x6F0ACD20, 0x110: 0x6F0ACB10, 0x114: 0x6FA6F384,
            0x118: 0x6F0A9CC0, 0x11C: 0x6F0BD240}
    rep.check(diffs == want, "CListBoxItem vt 对 CTextFrame 差集＝{+004 dtor,+0ec 槽59,+108 槽66,+110..+11c 尾表}",
              "got=%s" % {("0x%03x" % k): ("0x%08x" % v) for k, v in sorted(diffs.items())})
    rep.check(img_r32(VT_ITEM_LAY + 0x18) == 0x6F0A9B80 and img_r32(VT_ITEM_LAY + 0x1C) == 0x6F0A9770,
              "项布局子对象表 0x6f95baf4 +0x18/+0x1c＝CTextFrame 自适应宽高体（0x6f0a9b80/0x6f0a9770）——无内缩求值项",
              "got=0x%08x/0x%08x" % (img_r32(VT_ITEM_LAY + 0x18), img_r32(VT_ITEM_LAY + 0x1C)))
    got = img_bytes(0x6F0AC8A7, 8).hex().upper()
    rep.check(got == "C706DCB9956FC786", "项第二 ctor vt 写站 0x6f0ac8a7＝mov [esi],0x6f95b9dc（AddItem 内联用）", "got=%s" % got)
    got = img_bytes(0x6F0AC8B7, 10).hex().upper()
    rep.check(got == "C7864002000000000000" and img_bytes(0x6F0AC8C1, 10).hex().upper() == "C7864402000000000000",
              "项第二 ctor +0x240/+0x244（高亮条两色）写站＝清零", "got=%s" % got)
    got = img_bytes(0x6F0A90EC, 10).hex().upper()
    rep.check(got == "C786140200008FC275BC" and img_bytes(0x6F0A90FB, 10).hex().upper() == "C7861802000000000000",
              "CTextFrame ctor 0x6f0a9000 初始化 +0x214=−0.015f（0xbc75c28f）／+0x218=0——项文字位置偏移缺省（未决② 补记）", "got=%s" % got)
    # setter 死代码负结论（六通道：E8 已全档扫、E9／全档 dword）
    import struct as _s
    for t, label in ((0x6F095630, "+0x240 setter FUN_6f095630"), (0x6F095410, "+0x244 setter FUN_6f095410"),
                     (0x6F095510, "+0x214 setter FUN_6f095510"), (0x6F095540, "+0x218 setter FUN_6f095540")):
        needle = _s.pack("<I", t)
        n_dw = 0
        i = IMG[0].find(needle)
        while i >= 0:
            n_dw += 1
            i = IMG[0].find(needle, i + 1)
        code = IMG[0][0x400:0x400 + 0x94CE9A]
        e9 = sum(1 for j in range(len(code) - 5) if code[j] == 0xE9 and _s.unpack_from("<i", code, j + 1)[0] + 0x6f001000 + j + 5 == t)
        rep.check(n_dw == 0 and e9 == 0, "%s＝全档 dword/E9 零引用（未接线死体；写方活体＝FUN_6f0a9390 32 站，TEXT apply[6] 内 0x6f093062）" % label,
                  "dword=%d e9=%d" % (n_dw, e9))
    ins9390 = sweep(0x6F0A9390)
    reps = [(hex(i.address), "%s %s" % (i.mnemonic, i.op_str)) for i in ins9390 if "+ 0x214]" in i.op_str or "+ 0x210]" in i.op_str]
    rep.check(len(reps) == 2, "FUN_6f0a9390 写站：[f+0x210]=[edx+0]／[f+0x214]=[edx+4]（真体）", "got=%s" % (reps,))
    # apply 表槽位
    rep.check(img_r32(0x6F95A4DC) == 0x6F093EF0, "apply 表 [15]（0x6f95a4dc）＝FUN_6f093ef0（LISTBOXITEM 属性体：TEXT apply 先行＋色块→项 +0x240/+0x244）")
    rep.check(img_r32(0x6F95A4FC) == 0x6F0947A0, "apply 表 [23]（0x6f95a4fc）＝FUN_6f0947a0（def+0x1b0 经 +0x1b8 掩码→帧 +0x214／+0x20c）")
    # 执行台：建菜单＋AddItem＋项 slot66 高亮链
    m = base.boot(dll_path, rep)
    base.init_default_fonts(m)
    sp, ml = [], []
    parent = base.new_parent(m)
    m.add_func_hook(0x6F0BD630, base.ret0(1))
    base.setpoint_logger(m, sp)
    base.measure_hook(m, ml, lambda ln: 7.0 * ln)
    menu = m.alloc(0x300)
    m.call(0x6F0B2DC0, args=(parent, 0, 0), ecx=menu)
    txt = m.alloc(16)
    m.mu.mem_write(txt, b"ITEM1\0")
    eax, _ = m.call(0x6F0B2F70, args=(txt, -2), ecx=menu)
    item = eax
    rep.check(item and r32(m, item) == VT_ITEM, "AddItem(\"ITEM1\",−2) 经内联 ctor FUN_6f0ac870（0x6f0b2fc4 站）建 CListBoxItem＝AddItem 返回值", "item=0x%08x vt=0x%08x" % (item, r32(m, item) if item else 0))
    rep.check(r32(m, item + 0x214) == 0xBC75C28F and r32(m, item + 0x218) == 0,
              "项 +0x214=−0.015f／+0x218=0（CTextFrame ctor 缺省继承——项内缩＝文字偏移链，非逐项内缩写方）",
              "got=0x%08x/0x%x" % (r32(m, item + 0x214), r32(m, item + 0x218)))
    rep.check(r32(m, item + 0x21C) == 1 and r32(m, item + 0x220) == 0 and r32(m, item + 0x1F4) == 0xFFFFFFFF
              and r32(m, item + 0x24) == 1 and r32(m, item + 0x240) == 0 and r32(m, item + 0x244) == 0,
              "项终态：JustV=1／JustH=0／主色白／序号 +0x24=1／高亮条两色 +0x240/+0x244=0（语料菜单高亮走 +0x1f8 文字色通道）",
              "justV=%d justH=%d color=%08x idx=%d c240=%08x c244=%08x" % (r32(m, item + 0x21C), r32(m, item + 0x220),
                                                                        r32(m, item + 0x1F4), r32(m, item + 0x24), r32(m, item + 0x240), r32(m, item + 0x244)))
    rep.check(r32(m, item + 0xB4) == VT_ITEM_LAY, "项布局子对象表 [+0xb4]＝0x6f95baf4", "got=0x%08x" % r32(m, item + 0xB4))
    # 项 slot66：惰性高亮子件（非悬停）
    m.call(0x6F0ACD20, ecx=item)
    child = r32(m, item + 0x1B0)
    rep.check(child and r32(m, child) == 0x6F95ADD4, "项 slot66（非悬停）→ 惰性建高亮子件 [+0x1b0]＝CHighlightFrame（0x2a4，FUN_6f0a66a0 ctor）",
              "child=0x%08x vt=0x%08x" % (child, r32(m, child) if child else 0))
    rep.check(r32(m, child + 0x170) == 1 and r32(m, child + 0x28C) == r32(m, item + 0x244),
              "子件 +0x170=1（FUN_6f0a6e70）／色 +0x28c＝[+0x244]=0（FUN_6f0a6e40 变值才写）",
              "f170=%d c28c=%08x" % (r32(m, child + 0x170), r32(m, child + 0x28C)))
    rep.check((r32(m, child + 0xB0) & 3) != 0, "子件隐藏（+0xb0&3≠0，槽52 vt+0xd0）", "b0=%08x" % r32(m, child + 0xB0))
    # 悬停
    m.call(0x6F0BE2D0, args=(0x20,), ecx=item)  # 域A 置悬停位
    m.call(0x6F0ACD20, ecx=item)
    rep.check((r32(m, child + 0xB0) & 3) == 0, "悬停（域A 位0x20）→ slot66 vt+0xd4 显子件", "b0=%08x" % r32(m, child + 0xB0))
    w32(m, item + 0x240, 0xFF00FF00)
    m.call(0x6F0ACD20, ecx=item)
    rep.check(r32(m, child + 0x28C) == 0xFF00FF00, "悬停色通道：slot66 读 [+0x240] → FUN_6f0a6e40 写子件 +0x28c=0xFF00FF00",
              "c28c=%08x" % r32(m, child + 0x28C))
    # 域B 0x100 门（粘滞驻留实态）
    m.call(0x6F0BF2F0, args=(0x20,), ecx=item)  # 清悬停
    b_before = r32(m, item + 0x1CC)
    m.call(0x6F0BF320, args=(0x100,), ecx=item)  # 清域B cur 0x100
    b_after = r32(m, item + 0x1CC)
    m.call(0x6F0ACD20, ecx=item)
    rep.check(b_before == 0x381 and b_after == 0x281 and r32(m, child + 0x28C) == 0,
              "域B 0x100＝FUN_6f0be300 置位时入粘滞：FUN_6f0bf320 只清 cur（0x381→0x281）谓词仍真→slot66 非悬停支复写子件色=[+0x244]=0（可高亮门运行期经此对不可关）",
              "b=%08x→%08x c28c=%08x" % (b_before, b_after, r32(m, child + 0x28C)))
    rep.note("未决② 定谳（负结论双通道）：①字节级——CListBoxItem 全体域（两 ctor／6f0b2f70→6f0b3000／apply[15] FUN_6f093ef0／apply[21] FUN_6f0945a0／"
             "CMenu::Layout 6f0b3430／项 slot66 6f0acd20）零逐项内缩写站；项布局子对象表 +0x18/+0x1c＝自适应宽高无内缩项；②执行台——AddItem 后项 +0x214=−0.015f／+0x218=0（ctor 缺省）。"
             "项文字横向位置＝CTextFrame 自身偏移链（+0x214/+0x218），运行期写方＝FUN_6f0a9390（32 站，TEXT apply[6] 0x6f093062 即 FontJustificationOffset 通道）；"
             "四个独立 setter（6f095510/6f095540/6f095630/6f095410）全档零引用＝死体")
    rep.note("悬停高亮绘制站（M-TEXT-2 接线点）：项 slot66 FUN_6f0acd20＝基体 CTextFrame::slot66（0x6f0aa2d0）＋域B 0x100 门（FUN_6f0be380）＋"
             "FUN_6f0acb10→FUN_6f0be850(kind0) 惰性取/建高亮子件（+0x1b0，CHighlightFrame 0x2a4，SetAllPoints 后即隐）＋FUN_6f0a6e70(子,1)（+0x170=1）＋"
             "色选（悬停 [+0x240]／非悬停 [+0x244]）经 FUN_6f0a6e40 写子件 +0x28c（变值才写＋标脏 [+0x168]=1）＋显隐 vt+0xd4/+0xd0（禁用位2∧域B 0x10 时不隐）。"
             "语料菜单两色恒 0（第二 ctor 清零，setter 死体）——可见高亮＝+0x1f8 文字色通道（MenuTextHighlightColor→菜单 +0x204→项 +0x1f8，E-0334 事实④）")


# ---------------------------------------------------------------- E（Q4：度量生成侧＋kern 包装带）
def section_e(dll_path, rep):
    rep.head("\n## E. Q4 真字体度量链（FUN_6f0e1200）＋kern 原始单位＝字体单位（mode2）＋字形条目生成站")
    # 静态门：度量链窗
    gates = [
(0x6F0E1204, "A158D3BB6F", "DAT_6fbbd358（Y）int32 读（floor 2.0/Y 分母；探针 w32 整数写）"),
(0x6F0E1287, "F687B801000001", "test [edi+0x1b8],1（斜体旗标位0）"),
        (0x6F0E128E, "8987A4000000", "mov [edi+0xa4],eax（字号链 cap 32 后写）"),
        (0x6F0E1336, "8987B4010000", "mov [edi+0x1b4],eax（ascender 占比行值）"),
        (0x6F0E133C, "8997B0010000", "mov [edi+0x1b0],edx（＝+0xa4 直拷，E-0224 互证节落定）"),
        (0x6F0E136D, "F30F118FC4010000", "movss [edi+0x1c4],xmm1（sc 写站）"),
(0x6F0E12BD, "0FBF4E46", "movsx ecx,word [esi+0x46]（face ascender；movsx=0FBF）"),
        (0x6F0E1353, "0FB7490C", "movzx ecx,word [ecx+0xc]（x_ppem＝sc 分子）"),
(0x6F0E135B, "0FB74E44", "movzx ecx,word [esi+0x44]（face unitsPerEm＝sc 分母）"),
        (0x6F0D7752, "6A02", "push 2（kern mode=2＝原始字体单位，站 0x6f0d775a call 6f7c1ac0）"),
    ]
    for va, hx, label in gates:
        got = img_bytes(va, len(hx) // 2).hex().upper()
        rep.check(got == hx, "静态字节 0x%08x：%s" % (va, label), "got=%s" % got)
    got = img_bytes(0x6F7C1B32, 8).hex().upper()
    rep.check(got == "8B0683C02083E0C0", "FUN_6f7c1ac0 mode0＝(x+0x20)&~0x3F（26.6 半格舍入＝整像素）；mode2（引擎取）跳过缩放与舍入＝原始字体单位",
              "got=%s" % got)
    # kern 负值钳（cmovs）
    got = img_bytes(0x6F0D7762, 6).hex().upper()
    rep.check(got == "33D285C90F48", "kern 只取负值＝xor edx,edx; test ecx,ecx; cmovs edx,ecx（0x6f0d76d0 真体）", "got=%s" % got)
    # 字形条目生成站（FUN_6f0d9360）
    got = img_bytes(0x6F0D9424, 9).hex().upper()
    rep.check(got == "894628894630F687B8", "FUN_6f0d9360 生成站：[esi+0x28]=取整宽／[esi+0x30]=同值（后随旗标位0 测试）", "got=%s" % got)
    got = img_bytes(0x6F0D9453, 5).hex().upper()
    rep.check(got == "F30F114634", "生成站：movss [esi+0x34],xmm0（原宽 f32＝出参 [ebp-0x1c]）", "got=%s" % got)
    # 执行台：FUN_6f0e1200 真字节（合成 face/size；6f7c3d30 替身＝写 ppem 词）
    m = base.boot(dll_path, rep)

    def ft_req(mc, ab):
        face = mc.mu.reg_read(__import__("unicorn").x86_const.UC_X86_REG_ECX)
        size = r32(mc, face + 0x58)
        w32(mc, size + 0xC, E_PPEM[0])
        w32(mc, size + 0xE, E_PPEM[0])
        return 1, 0
    E_PPEM = [13]
    m.add_func_hook(0x6F7C3D30, ft_req)
    rep.stubs.append("E：FUN_6f7c3d30（FT_Request_Size）替身＝写 word[size+0xc/+0xe]＝E_PPEM（真体读 face/size 词再经驱动级分派，级联不入证据）；"
                     "合成对象＝font(0x300)/handle(+0xa0→H,H+0x24→face)/face{+0x44 upem,+0x46 asc,+0x48 desc,+0x58→size}/size{+0xc x_ppem,+0xe y_ppem}；"
                     "6f0e1bb0＝[ecx+0x24] 直取真体；DAT_6fbbd358 探针置值")
    Y = 600
    w32(m, 0x6FBBD358, Y)  # int32（DAT_6fbbd358＝cvtdq2ps 读形）
    font = m.alloc(0x300)
    H = m.alloc(0x40)
    face = m.alloc(0x80)
    size = m.alloc(0x20)
    w32(m, font + 0xA0, H)
    w32(m, H + 0x24, face)
    w32(m, face + 0x58, size)
    w16 = lambda va, v: m.mu.mem_write(va & 0xFFFFFFFF, struct.pack("<H", v))
    w16(face + 0x44, 1000)   # unitsPerEm
    w16(face + 0x46, 965)    # ascender
    w16(face + 0x48, 0xFF06)  # descender = −250（word 0xFF06；0xFA06＝−1530 误值教训）

    def run(req, flags=0, ppem=None):
        if ppem is not None:
            E_PPEM[0] = ppem
        wf32(m, font + 0x1BC, req)
        w32(m, font + 0x1B8, flags)
        m.call(0x6F0E1200, ecx=font)

    run(0.012, ppem=7)
    rep.check(r32(m, font + 0xA4) == 7 and r32(m, font + 0xA8) == 7,
              "V-E1 请求 0.012（Y=600→7.2px）半元取整→+0xa4=7、+0xa8=7（非斜体）",
              "a4=%d a8=%d" % (r32(m, font + 0xA4), r32(m, font + 0xA8)))
    rep.check(r32(m, font + 0x1B0) == 7 and r32(m, font + 0x1B4) == 6,
              "V-E1b +0x1b0＝+0xa4 直拷=7；+0x1b4＝trunc(965/1215×7+0.5)=6",
              "b0=%d b4=%d" % (r32(m, font + 0x1B0), r32(m, font + 0x1B4)))
    run(0.022, ppem=13)
    rep.check(r32(m, font + 0xA4) == 13 and r32(m, font + 0x1B4) == 10,
              "V-E2 请求 0.022（13.2px→13）：+0xa4=13；+0x1b4＝trunc(965/1215×13+0.5)=trunc(10.825)=10（e0236 判别锚）",
              "a4=%d b4=%d" % (r32(m, font + 0xA4), r32(m, font + 0x1B4)))
    sc = rf32(m, font + 0x1C4)
    rep.check(sc == f32(13.0 / 1000.0), "V-E2b +0x1c4＝x_ppem÷unitsPerEm＝13/1000（f32 位级）",
              "sc=%r bits=%08x" % (sc, struct.unpack("<I", struct.pack("<f", sc))[0]))
    run(0.02, flags=1, ppem=12)
    rep.check(r32(m, font + 0xA4) == 12 and r32(m, font + 0xA8) == 10 and r32(m, font + 0x1B0) == 12,
              "V-E3 斜体旗标位0：+0xa8＝+0xa4−2＝10；+0x1b0 恒＝+0xa4", "a4=%d a8=%d b0=%d" % (r32(m, font + 0xA4), r32(m, font + 0xA8), r32(m, font + 0x1B0)))
    run(0.08, ppem=48)
    rep.check(r32(m, font + 0xA4) == 32, "V-E4 请求 0.08（48px）→cap 32（字号链上限真体）", "a4=%d" % r32(m, font + 0xA4))
    rep.check(rf32(m, font + 0x1BC) == f32(0.08), "+0x1c0＝有效请求原值（floor 门只进 +0xa4 计算前的 xmm0）", "")
    rep.note("度量链全式（FUN_6f0e1200 真体）：+0xa4＝trunc(半元取整(max(请求,2.0/Y))) 上限 32（0x6f0d0310 符号 ±0.5＋0x6f7712e0 截断）；"
             "+0xa8＝+0xa4（斜体旗标位0 且 >2 时 −2）；+0x1b0＝+0xa4 直拷（0x6f0e133c）；+0x1b4＝round_half(ascender/(ascender+|descender|)×+0xa4)"
             "（face+0x46/+0x48 word、0x6f0d0430 符号链——e0236 勘误注记逐位复核）；+0x1c4＝x_ppem(word[size+0xc])÷unitsPerEm(word[face+0x44])（0x6f0e136d）。"
             "字形条目生成（FUN_6f0d9360 站 0x6f0d9424/0x6f0d9453）：+0x28＝出参[ebp-0x28]（取整宽 int）、+0x30＝同值（旗标位1→+2）、"
             "+0x34＝出参[ebp-0x1c]（原宽 f32）、+0x3c/+0x40/+0x44＝位图组（出参由 FUN_6f0e2b10＝FT 装载＋位图行取填写；FT slot 内部换算沿留）。"
             "kern（未决⑤ 闭）：对步进缺项路 0x6f0d775a call 6f7c1ac0(mode=2)＝驱动级 get_kerning 原始值（字体单位；mode2 在 FUN_6f7c2630 缩放与 "
             "(x+0x20)&~0x3F 舍入之前直返）；引擎 cmovs 只取负值后 ×sc（+0x1c4）换算像素——e0334 合成 (kern −64, sc 1/64)＝−1px 与此一致")


# ---------------------------------------------------------------- F（Q5：光标面余项）
def section_f(dll_path, rep):
    rep.head("\n## F. Q5 槽8 体（FUN_6f09cf10→FUN_6f09cee0 换焦点帧）＋dt 钳位零写方（负结论）＋光标帧旗标块＋槽15 路由（查库引 E-0244）")
    gates = [
(0x6F09CF19, "A1949DBB6F", "mov eax,[0x6fbb9d94]（全局焦点帧；A1 直址形）"),
(0x6F09CF27, "E8B4FFFFFF", "call FUN_6f09cee0（真体：旧焦点 vt+0xa0 槽40、新焦点 vt+0x9c 槽39 尾跳）"),
        (0x6F09CEEB, "7421", "FUN_6f09cee0：target==old → no-op（je 0x6f09cf0e）"),
        (0x6F09CF01, "740B", "FUN_6f09cee0：target≠0 → 不跳（后段 mov [全局],esi＋jmp vt+0x9c）"),
    ]
    for va, hx, label in gates:
        got = img_bytes(va, len(hx) // 2).hex().upper()
        rep.check(got == hx, "静态字节 0x%08x：%s" % (va, label), "got=%s" % got)
    got = img_bytes(0x6F0A3690, 8).hex().upper()
    rep.check(got == "83BFA40100000074", "FUN_6f0a3680 dt 钳位门＝cmp [+0x1a4],0 / je（clamp(dt,0,+0x1a8)，真体）", "got=%s" % got)
    # dt 钳位负结论（byte 通道：CEditBox 族构造链区间重同步扫描零写站；全 .text 同位移站属他类不断言）
    import capstone as _cp
    from capstone.x86_const import X86_OP_MEM as _OM
    code = IMG[0][0x400:0x400 + 0x94CE9A]
    md2 = _cp.Cs(_cp.CS_ARCH_X86, _cp.CS_MODE_32)
    md2.detail = True
    hits = {0x1A4: [], 0x1A8: []}
    _o = 0
    while _o < len(code):
        _adv = 0
        for ins in md2.disasm(code[_o:], 0x6f001000 + _o):
            _adv = ins.address + ins.size - (0x6f001000 + _o)
            if ins.operands:
                o1 = ins.operands[0]
                if o1.type == _OM and o1.mem.disp in hits and ins.mnemonic in ("mov", "movss"):
                    hits[o1.mem.disp].append(ins.address)
        _o += max(_adv, 1)
    ce_hits = [a for d in (0x1A4, 0x1A8) for a in hits[d] if 0x6F0AE290 <= a < 0x6F0B1300]
    rep.check(not ce_hits,
              "CEditBox 族区间 [0x6f0ae290,0x6f0b1300) 内 +0x1a4/+0x1a8 零写站（重同步扫描；使能位不写→dt 钳位门恒闭，M-CARET-W 未决4 闭）",
              "ce_hits=%s" % [hex(a) for a in ce_hits])
    got = img_bytes(0x6F0A2CDB, 10).hex().upper()
    rep.check(got == "C786A80100000000003F", "钳上限缺省写站 0x6f0a2cdb＝mov [esi+0x1a8],0x3f000000（0.5f，CFrame 族构造链）", "got=%s" % got)
    # 槽11 显隐位勘误字节（e0108 增补Z 同源，本件自含门）
    got = img_bytes(0x6F0AFC55, 17).hex().upper()
    rep.check(got == "8B8E58020000F681B0000000038B017510",
              "槽11 显隐分支＝test byte [光标帧+0xb0],3（非 +0x2c&3；e0108 摘要勘误已在档 e0108 增补Z）", "got=%s" % got)
    # 执行台：槽8 换焦点＋光标帧旗标块＋dt 钳位域零
    m = base.boot(dll_path, rep)
    base.init_default_fonts(m)
    sp, ml = [], []
    eb, parent = base.build_editbox(m, sp, ml)
    rep.check(r32(m, eb + 0x1A4) == 0 and r32(m, eb + 0x1A8) == 0x3F000000,
              "ctor 后 +0x1a4＝0（钳位门闭）／+0x1a8＝0.5f（钳上限缺省；负结论通道二）", "a4=%d a8=%08x" % (r32(m, eb + 0x1A4), r32(m, eb + 0x1A8)))
    fl = r32(m, r32(m, r32(m, eb + 0x258) + 0x1F0))
    rep.check(fl & 0x3008 == 0x3008 or fl == 0x3008,
              "光标帧 +0x258 文字旗标块 [[+0x1f0]]＝0x3008（FIXEDSIZE 8｜IGNORECOLORCODES 0x1000｜IGNORENEWLINES 0x2000——与主文字帧同族；M-CARET-W 未决9 闭）",
              "flags=%08x" % fl)
    m.call(0x6F09CF10, args=(1,), ecx=eb)
    rep.check(r32(m, 0x6FBB9D94) == eb, "槽8(1)＝FUN_6f09cee0 换全局焦点帧 0x6fbb9d94→本编辑框", "glob=0x%08x" % r32(m, 0x6FBB9D94))
    m.call(0x6F09CF10, args=(0,), ecx=eb)
    rep.check(r32(m, 0x6FBB9D94) == 0, "槽8(0) 且本框为当前焦点＝清全局（arg=0 经 cmove：非当前焦点则原样喂回＝no-op）", "glob=0x%08x" % r32(m, 0x6FBB9D94))
    rep.note("槽15 路由（M-CARET-W 未决7 闭·查库命中即引不重取）：E-0244 事实③ 鼠标族投递目标三级优先＝DAT_6fbb9d80（捕获）→DAT_6fbb9d8c（接管者）→"
             "DAT_6fbb9d90（活动控件）；事实④ CControl 槽15＝0x6f0bedf0 抬起点击（CEditBox 族覆写＝0x6f0afac0），点击门＝事件+0x14 钮掩码==this+0x1dc（同钮捕获校验）∧域B bit1==0；"
             "捕获 setter＝FUN_6f09c6f0/FUN_6f09c750（DAT_6fbb9d7c/9d80）。产品接线（第 108 轮 caret_click）路由条件补注即可")


# ---------------------------------------------------------------- G（Q6：余项）
def section_g(dll_path, rep, opts):
    rep.head("\n## G. Q6：FontFlags 八名表全录（0x200 有名／0x400 无名）＋FUN_6f2a2540 外层（省略号串）＋6f7712e0 域外路径＋初始文本来源")
    # FontFlags 名表全录
    import struct as _s
    def cstr_img(va):
        o, _ = va_off(va)
        e = IMG[0].index(b"\0", o)
        return IMG[0][o:e].decode("latin-1")
    tbl = []
    for k in range(8):
        nm, v = cstr_img(img_r32(0x6F959C98 + 8 * k)), img_r32(0x6F959C98 + 8 * k + 4)
        tbl.append((nm, v))
    want = [("FIXEDSIZE", 8), ("PASSWORDFIELD", 0x100), ("FIXEDCOLOR", 0x10), ("NONPROPORTIONAL", 0x20),
            ("HIGHLIGHTONMOUSEOVER", 0x200), ("NOWRAP", 1), ("IGNORECOLORCODES", 0x1000), ("IGNORENEWLINES", 0x2000)]
    rep.check(tbl == want, "FontFlags 名表 0x6f959c98 全录（8 项）＝FIXEDSIZE 8／PASSWORDFIELD 100／FIXEDCOLOR 10／NONPROPORTIONAL 20／"
                           "HIGHLIGHTONMOUSEOVER 200／NOWRAP 1／IGNORECOLORCODES 1000／IGNORENEWLINES 2000",
              "got=%s" % tbl)
    rep.check(0x400 not in [v for _, v in tbl], "未决⑧ 闭：格式化旗标 0x200＝HIGHLIGHTONMOUSEOVER（有名）；0x400＝名表无条目（无名，格式化改写支仅登记向量沿 E-0334）")
    got = img_bytes(0x6F974F6C, 4).hex().upper()
    rep.check(got == "2E2E2E00", "省略号串 0x6f974f6c＝\"...\"", "got=%s" % got)
    ins = sweep(0x6F2A2540)
    n_ins = len(ins)
    rep.check(0x6F2A2540 == ins[0].address and 0x6F17FA90 in set(int(i.op_str, 16) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x")),
              "FUN_6f2a2540（外层截断省略，%d 条）直调含 FUN_6f17fa90（适配环包装）" % n_ins, "")
    rep.lines.pop()
    if rep.lines[-1].startswith("  ["):
        rep.passed -= 1
    rep.lines.pop()
    calls = set(int(i.op_str, 16) for i in ins if i.mnemonic == "call" and i.op_str.startswith("0x"))
    rep.check({0x6F2A2300, 0x6F17FA90, 0x6F050150, 0x6F050190, 0x6F771A66, 0x6F120634, 0x6F12063A} <= calls,
              "FUN_6f2a2540 直调集含 {6f2a2300 改写体, 6f17fa90 适配, 6f050150/6f050190 字符界步进, 6f771a66 strncpy, 6f120634/6f12063a 拷贝/拼接}",
              "got=%s" % [hex(c) for c in sorted(calls)])
    rep.note("FUN_6f2a2540 外层全式（未决⑨ 闭）：串空→dst[0]=0；FUN_6f2a2300 改写后 FUN_6f17fa90(旗标 0x800、前字 0.0) 得 fit；"
             "fit==0→dst[0]=0；FUN_6f050150 自串首逐字符前进 fit 次得字节截点 esi（esi==0→dst[0]=0）；rawlen≤esi→整串拷贝（FUN_6f120634，钳 [ebp+0x14]）；"
             "否则 strncpy(dst,src,min(esi,limit−1))＋dst[esi]=0→按字符边界回退裁尾（先 −1 再 FUN_6f050190 至多 3 站，每站清尾）→FUN_6f12063a 拼接 \"...\"（0x6f974f6c）")
    got = img_bytes(0x6F771314, 8).hex().upper()
    rep.check(got == "3D0000807F0F834C", "FUN_6f7712e0 域外门：cmp eax,0x7f800000 / jae 0x6f77146b（NaN/±inf）", "got=%s" % got)
    got = img_bytes(0x6F77146B, 12).hex().upper()
    rep.check(got.startswith("BA08000000"), "0x6f77146b＝mov edx,8; call 0x6f77147d（CRT FP 异常通道：fnstcw 掩码测试→fldcw 强制→求值；掩码全开时返回 edx=0x80000000）",
              "got=%s" % got)
    rep.note("未决⑥（静态可及部分）闭：FUN_6f7712e0 域外（NaN/±inf、|x|≥2^52 级）＝CRT FP 异常通道 0x6f77147d（edX=8/0x10 按情形）——"
             "预算式 max_w≤0 → budget=trunc(0+1.0)=1（非异常，容纳 0–1 字）；NaN 走异常路（Rust 侧不仿真，登记即可）。预算式 x87 双舍入边界已由 R109 消费窗"
             " 64 位有效数有理数精确仿真消解（e0334 消费注记）")
    # 初始文本来源
    got = img_bytes(0x6F2952AD, 5).hex().upper()
    rep.check(got == "E89EB1E1FF", "GamePort SetText 站 0x6f2952ad＝call 0x6f0b0450（E8）", "got=%s" % got)
    rep.check(cstr_img(0x6F964E34) == "%u", "GamePortEditBox 初始文本＝FUN_6f295030（Options 装载主体）站 0x6f2952ad：FUN_6f023ed0(mgr,0x2f) 取配置值→"
              "FUN_6f1205d4 以 \"%u\"（0x6f964e34）格式化→FUN_6f0b0450 SetText([控件+0x228],1)（未决① GamePort 半闭）", "fmt=%r" % cstr_img(0x6F964E34))
    rep.note("PlayerNameEditBox 初始文本＝负结论三通道：①FUN_6f0b0450 全档 72 E8 站中 LocalMultiplayerJoin 装载带（0x6f2e/0x6f2f）零站；"
             "②ctor 第 4 栈参＝0（E-0334 事实① 运行时类 FUN_6f288780 传 0）；③FDF 块无 EditText/Text 属性（E-0334 事实③ 语料普查）。"
             "初始文本＝空（编辑框自用户输入起才非空）。CTextFrame::SetText(FUN_6f0aa130) 直写 +0x254 的旁路通道未逐站追踪（超出本问预算，沿留）")
    rep.note("FUN_6f0b0350（ChatFont 八帧柄）调用站四件＝0x6f2b7fa2（FUN_6f2b7560）／0x6f2bc203（FUN_6f2bbe90）／0x6f2bce70（FUN_6f2bcd60）〔聊天屏带，联网面出范围〕"
             "／0x6f37f661（FUN_6f37f380）（未决⑦ 前半：站已录，语义归聊天面刀）。FUN_6f099ac0（旗标重映射）调用方＝SetFont 自身 0x6f09ce83＋FUN_6f34f480 双站"
             "（0x6f34f580/0x6f34f5ad）（未决⑦ 后半：非菜单线，沿留）")


def main():
    argv = sys.argv[1:]
    opts = {"write": "--write" in argv, "check": "--check" in argv}
    for i, a in enumerate(argv):
        if a == "--mpq":
            opts["mpq"] = argv[i + 1] if os.path.exists(argv[i + 1]) else None
        if a == "--mpq2":
            opts["mpq2"] = argv[i + 1] if os.path.exists(argv[i + 1]) else None
    args = [a for k, a in enumerate(argv) if not a.startswith("--") and (k == 0 or argv[k - 1] not in ("--mpq", "--mpq2"))]
    if len(args) < 1:
        print("usage: probe_e0334b_menu_text_ev2_emu.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]")
        sys.exit(2)
    dll_path = args[0]
    rep = base.Report()
    rep.head("# 菜单文字面第二班取证摘要（静态＋Unicorn 真字节对拍；M-TEXT-EV2 纯取证窗，2026-12-06）")
    rep.note("Game.dll sha256=%s" % GAME_DLL_SHA256)
    rep.head("\n## A. 目标身份与本班锚")
    rep.section("A", lambda: section_a(dll_path, rep))
    rep.section("B", lambda: section_b(dll_path, rep))
    rep.section("C", lambda: section_c(dll_path, rep))
    rep.section("D", lambda: section_d(dll_path, rep))
    rep.section("E", lambda: section_e(dll_path, rep))
    rep.section("F", lambda: section_f(dll_path, rep))
    rep.section("G", lambda: section_g(dll_path, rep, opts))
    if rep.stubs:
        rep.head("\n## Z. 替身清单（执行台内被替换的叶子体；其余全部真字节）")
        for s in rep.stubs:
            rep.note(s)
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
