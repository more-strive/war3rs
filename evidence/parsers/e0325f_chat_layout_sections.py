# e0325f_chat_layout_sections.py v1 -- CHAT-LAYOUT-EV2 执行台节（E-0325 增补四；2026-12-09）。
#   B ctor 终态＋apply[24]＋行构建（屏 11 FDF 值）／C 参数矩阵（除数槽＝框高）／D 阴影对消费链／
#   E 失效环＋拉取式求值＋帧更新链／F 接收追加 case 9 真字节／G 滚到底与环映射（顺带闭）／
#   I 滚动条子定义绑定趟＋模板宽全真施加链（屏 11 运行期行宽）。
#   全部读数取自 uc_emu32 上 Game.dll 真字节；参考模型（model_rows／像素位移）为独立手写式，与真字节位型对拍。
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import e0325f_chat_layout_rig as R  # noqa: E402
from e0325f_chat_layout_rig import base, bits, f32, r32, rf32, w32, wf32  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

VT_TA, VT_TA_LAY, VT_ROW, VT_ROW_LAY = 0x6F95C610, 0x6F95C724, 0x6F95B050, 0x6F95B164
FDF = dict(W=0.461875, H=0.094375, LH=0.01, LG=0.0015, INS=0.0, MAXL=128, X=0.014375, Y=-0.453125)
SBW_CTOR, SBW_TEMPLATE, TOP_BAND = 0.03, 0.0165, 0.0165


def hx(v):
    return "0x%08x" % v


def bits_list(xs):
    return [hx(bits(f32(x))) for x in xs]


def same(a, b):
    return bits_list(a) == bits_list(b)


def text_area(m, parent, apply_log=None, **kw):
    """建区＋行构建；apply_log 收 FUN_6f095a50（滚动条定义施加）实参（相对 ta 的偏移与标志）。"""
    kw_target = [0]
    if apply_log is not None:
        def rec(mc, ab):
            e = mc.mu.reg_read(xr.UC_X86_REG_EDX)
            apply_log.append((e - kw_target[0], r32(mc, ab), r32(mc, ab + 4) - r32(mc, e + 0x20C), r32(mc, ab + 8)))
            return 3, 0
        m.add_func_hook(0x6F095A50, rec)
    ta = R.build_textarea(m, parent, **kw)
    kw_target[0] = ta
    return ta


def rows_of(m, ta):
    data, n = r32(m, ta + 0x204), r32(m, ta + 0x200)
    return [r32(m, data + 4 * i) for i in range(n)]


def section_b(dll_path, rep):
    rep.head("\n## B. 执行台：ctor 终态＋apply[24]＋行构建（屏 11 FDF 值；除数槽与宽高归属定谳）")
    m = R.boot(dll_path)
    m.add_func_hook(0x6F08CFF0, base.ret0(0))
    m.add_func_hook(0x6F092C50, base.ret0(3))
    parent = R.new_root(m)
    ta = m.alloc(0x240)
    m.mu.mem_write(ta, bytes(0x240))
    m.call(0x6F0B56E0, args=(parent, 0, 0), ecx=ta)
    sw = r32(m, ta + 0x20C)
    rep.check(r32(m, ta) == VT_TA and r32(m, ta + 0xB4) == VT_TA_LAY and r32(m, ta + 0x20) == parent,
              "ctor：主虚表 0x6f95c610／布局子对象虚表 0x6f95c724／父＝根帧", "vt=%s lay=%s" % (hx(r32(m, ta)), hx(r32(m, ta + 0xB4))))
    rep.check([rf32(m, ta + o) for o in (0x210, 0x214, 0x218)] == [f32(0.015), f32(0.0), f32(0.01)]
              and r32(m, ta + 0x21C) == 1 and r32(m, ta + 0x1F8) == 0
              and [r32(m, ta + o) for o in (0x220, 0x224, 0x228, 0x22C, 0x230, 0x1E4, 0x1E8, 0x1EC, 0x1F0, 0x1FC, 0x200, 0x204, 0x208)] == [0] * 13,
              "ctor：三槽 0.015／0／0.01、+0x21c=1、MaxLines=0、十容器槽与脏位全 0", "slots=%s" % [rf32(m, ta + o) for o in (0x210, 0x214, 0x218)])
    rep.check(rf32(m, sw + 0xB4 + 0x58) == f32(SBW_CTOR) and rf32(m, sw + 0xB4 + 0x5C) == 0.0 and r32(m, sw + 0x20) == ta
              and rf32(m, sw + 0x1F0) == 1.0 and rf32(m, sw + 0x1F4) == 1.0 and rf32(m, sw + 0x1F8) == 1.0 and r32(m, sw + 0x1EC) == 0
              and (r32(m, sw + 0xB0) & 3) != 0,
              "ctor：内嵌滚动条帧（父＝文本区）宽因子 0.03＝`FUN_6f0bd960(0.03f)` 所写（宽 setter，非高）、高因子 0、构造即隐藏",
              "w=%r h=%r +0x1f0=%r +0x1f4=%r +0x1f8=%r" % (rf32(m, sw + 0xB4 + 0x58), rf32(m, sw + 0xB4 + 0x5C), rf32(m, sw + 0x1F0), rf32(m, sw + 0x1F4), rf32(m, sw + 0x1F8)))
    # 真 SetWidth/SetHeight/SetPoint（FDF Width/Height/SetPoint）＋拉取求值
    m.call(0x6F0BD960, args=(bits(f32(FDF["W"])),), ecx=ta + 0xB4)
    m.call(0x6F0BD7C0, args=(bits(f32(FDF["H"])),), ecx=ta + 0xB4)
    m.call(0x6F0BD8A0, args=(0, parent + 0xB4, 0, bits(f32(FDF["X"])), bits(f32(FDF["Y"])), 1), ecx=ta + 0xB4)
    lay = ta + 0xB4
    rep.check(r32(m, lay + 0x54) == 0 and rf32(m, lay + 0x58) == f32(FDF["W"]) and rf32(m, lay + 0x5C) == f32(FDF["H"]),
              "SetWidth(0.461875)→+0x58、SetHeight(0.094375)→+0x5c；施锚后 +0x54=0（待求值）",
              "valid=%d w=%r h=%r" % (r32(m, lay + 0x54), rf32(m, lay + 0x58), rf32(m, lay + 0x5C)))
    got = R.eval_layout(m, lay)
    rep.check(got == 1 and r32(m, lay + 0x54) == 1 and same(R.rect(m, lay), [FDF["Y"] - FDF["H"], FDF["X"], FDF["Y"], f32(FDF["X"] + FDF["W"])]),
              "拉取求值（布局槽1）后矩形 {c0=−0.5475, c1=0.014375, c2=−0.453125, c3=0.47625}：c2=锚 y（首行边/上）、c0=c2−高（末行边/下）",
              "rect=%s" % R.rect(m, lay))
    # 真 apply[24]（合成定义记录：+0x19c 预置子定义指针→走查器 FUN_6f095a50 以替身记录实参；位 1/2/4/8 全置；
    # 绑定趟 FUN_6f08cff0 与基座 CONTROL apply 在 B–G 节为替身〔节首两钩〕，全真见 I 节）
    alog = []
    m.add_func_hook(0x6F095A50, lambda mc, ab: (alog.append((mc.mu.reg_read(xr.UC_X86_REG_EDX) - ta, r32(mc, ab), r32(mc, ab + 4) - r32(mc, mc.mu.reg_read(xr.UC_X86_REG_EDX) + 0x20C), r32(mc, ab + 8))), 3, 0)[1:])
    d = m.alloc(0x200)
    m.mu.mem_write(d, bytes(0x200))
    w32(m, d + 0x19C, m.alloc(4))
    w32(m, d + 0x1A0, bits(f32(FDF["LH"])), bits(f32(FDF["LG"])), bits(f32(FDF["INS"])), FDF["MAXL"])
    w32(m, d + 0x1B0, 0x0F)
    m.call(0x6F094840, args=(0, 0, 0), ecx=d, edx=ta)
    rep.check(alog == [(0, 0, 0, 0)], "apply[24]：`+0x19c`（滚动条子定义指针）非零→`FUN_6f095a50(ECX=子定义[def+0x19c], EDX=运行帧, apply 第2参, [rt+0x20c] 内嵌滚动条帧对象, apply 第3参)`（增补三记「runtime+0x20c」勘正为帧对象值；+0x19c 由首站绑定趟写入，见 I 节）",
              "log=(EDX−rt, arg1, arg2−[rt+0x20c], arg3)=%s" % (alog,))
    rep.check([rf32(m, ta + o) for o in (0x210, 0x214, 0x218)] == [f32(0.01), f32(0.0015), f32(0.0)] and r32(m, ta + 0x1F8) == 128
              and r32(m, ta + 0x220) == 1 and r32(m, ta + 0x224) == 1,
              "apply[24]：+0x210=0.01／+0x214=0.0015／+0x218=0／+0x1f8=128；置脏 +0x220=1、+0x224=1",
              "slots=%s maxl=%d f220=%d f224=%d" % ([rf32(m, ta + o) for o in (0x210, 0x214, 0x218)], r32(m, ta + 0x1F8), r32(m, ta + 0x220), r32(m, ta + 0x224)))
    # 行构建（滚动条宽＝ctor 0.03）
    m.call(0x6F0B5C90, ecx=ta)
    n, tw, rows_model, inner_h = R.model_rows(R.rect(m, lay), FDF["LH"], FDF["LG"], FDF["INS"], SBW_CTOR)
    cap, cnt, data, stride = (r32(m, ta + 0x1FC + o) for o in (0, 4, 8, 0xC))
    rep.check(cnt == 8 and n == 8 and cap >= 8 and r32(m, ta + 0x220) == 1 and r32(m, ta + 0x224) == 0,
              "行构建后 [+0x200]＝8 行（步长 0.0115、除数＝内高＝框高−2×内缩＝0.094375：floor(0.094375/0.0115)=8）；+0x224 清、+0x220 置",
              "count=%d cap=%d stride=%d f220=%d f224=%d | 字面读(÷框宽)=%d 语义读(÷0.047875)=%d" % (cnt, cap, stride, r32(m, ta + 0x220), r32(m, ta + 0x224), int(f32(FDF["W"] / f32(0.0115))), int(f32(0.047875 / f32(0.0115)))))
    rep.check(rf32(m, sw + 0xB4 + 0x5C) == inner_h and rf32(m, sw + 0xB4 + 0x58) == f32(SBW_CTOR)
              and [r32(m, sw + 0xB4 + 8 + 4 * k) != 0 for k in range(9)] == [False, False, True] + [False] * 6,
              "行构建首调＝`FUN_6f0bd7c0(滚动条布局, 内高＝e2−e0−2×内缩≈0.094375)`（滚动条高 setter，非行框亦非文本宽）＋锚 TOPRIGHT(2)←文本区 TOPRIGHT(2) 偏移 (−内缩,−内缩)",
              "scroll h=%r w=%r anchorslots=%s" % (rf32(m, sw + 0xB4 + 0x5C), rf32(m, sw + 0xB4 + 0x58), [k for k in range(9) if r32(m, sw + 0xB4 + 8 + 4 * k)]))
    rows = rows_of(m, ta)
    ok = len(rows) == 8 and all(
        r32(m, q) == VT_ROW and r32(m, q + 0xB4) == VT_ROW_LAY and r32(m, q + 0x20) == ta
        and rf32(m, q + 0xB4 + 0x58) == tw and rf32(m, q + 0xB4 + 0x5C) == f32(FDF["LH"]) and rf32(m, q + 0xB4 + 0x60) == f32(1.0)
        and r32(m, q + 0xB4 + 0x54) == 0 and r32(m, q + 0xC) == 2 and r32(m, q + 0x10) == 0 and (r32(m, q + 0xB0) & 3) != 0
        and [k for k in range(9) if r32(m, q + 0xB4 + 8 + 4 * k)] == [0] for q in rows)
    rep.check(ok, "行框×8＝CTextFrame（父＝文本区）：宽因子 0.415375＝框宽−滚动条宽 0.03−2×内缩 0−0.0165、高因子 0.01＝行高、尺度 1.0、"
                  "锚仅 TOPLEFT(0)、旗 `[+0xc]|=+0x10|2`、构造即隐藏、+0x54=0",
              "w=%r h=%r" % (rf32(m, rows[0] + 0xB4 + 0x58), rf32(m, rows[0] + 0xB4 + 0x5C)))
    rep.check(tw == f32(0.415375), "行宽参考：(e3−e1)≈0.461875−0.03−2×0−0.0165＝0.415375（非 R150 所记「文本宽 0.461875」）", "tw=%r" % tw)
    for q in rows:
        R.eval_layout(m, q + 0xB4)
    got_rows = [R.rect(m, q + 0xB4) for q in rows]
    rep.check(all(same(g, w) for g, w in zip(got_rows, rows_model)),
              "行框矩形×8（拉取求值）＝参考模型逐位：行 i {c0=−0.463125−0.0115i, c1=0.014375, c2=−0.453125−0.0115i, c3=0.42975}",
              "row0=%s row7=%s" % (got_rows[0], got_rows[7]))
    R.eval_layout(m, sw + 0xB4)
    tr = R.rect(m, lay)
    sb_c3, sb_c2 = f32(tr[3] + f32(-FDF["INS"])), f32(tr[2] + f32(-FDF["INS"]))
    sb_want = [f32(2.0 * f32(sb_c2 - inner_h * 0.5) - sb_c2), f32(2.0 * f32(sb_c3 - SBW_CTOR * 0.5) - sb_c3), sb_c2, sb_c3]
    rep.check(same(R.rect(m, sw + 0xB4), sb_want) and sb_want[3] == tr[3] and sb_want[2] == tr[2],
              "滚动条矩形＝参考模型逐位：锚 TOPRIGHT(2) 绑右/上边（右＝文本区右缘−0、上＝文本区上缘−0）、宽 0.03（左边推导）、高＝内高（下边推导）", "rect=%s" % R.rect(m, sw + 0xB4))
    rep.note("定谳：`[ebp-8]`＝e2−e0−2×内缩＝内高（e2−e0＝矩形 c2−c0＝框高；矩形四分量序 {c0 末行边, c1 左, c2 首行边, c3 右}），"
             "行预算＝floor(内高÷步长)；行框宽＝e3−e1−滚动条宽−2×内缩−0.0165。"
             "R150「字面 40 行／语义 4 行」两读同源于把 e2−e0 读成框宽、把 e3−e1−滚动条宽−2·内缩−0.0165 读成可用高——二者实为（内）高与行框宽。")


def section_c(dll_path, rep):
    rep.head("\n## C. 执行台：参数矩阵（除数槽＝内高＝框高−2×内缩；行宽＝框宽−滚动条宽−2·内缩−0.0165）")
    m = R.boot(dll_path, with_fonts=False)
    m.add_func_hook(0x6F08CFF0, base.ret0(0))
    m.add_func_hook(0x6F092C50, base.ret0(3))
    parent = R.new_root(m)
    W, H, LH, LG, INS, X, Y = FDF["W"], FDF["H"], FDF["LH"], FDF["LG"], FDF["INS"], FDF["X"], FDF["Y"]
    cases = [
        ("屏 11 FDF 值", dict(), SBW_CTOR, 8),
        ("宽高互换 W=0.094375/H=0.461875", dict(W=H, H=W), SBW_CTOR, 40),
        ("框宽×2、框高不变", dict(W=2 * W), SBW_CTOR, 8),
        ("框高×2", dict(H=2 * H), SBW_CTOR, 16),
        ("框高 0.0459（不足 4 步）", dict(H=0.0459), SBW_CTOR, 3),
        ("框高＝1 步 0.0115", dict(H=0.0115), SBW_CTOR, 1),
        ("框高 0.0114（不足 1 步）", dict(H=0.0114), SBW_CTOR, 0),
        ("行高 0.02、行距 0", dict(LH=0.02, LG=0.0), SBW_CTOR, 4),
        ("内缩 0.005（内高 0.084375）", dict(INS=0.005), SBW_CTOR, 7),
        ("滚动条宽＝模板 0.0165", dict(), SBW_TEMPLATE, 8),
        ("零框高（ctor 态）", dict(H=0.0), SBW_CTOR, 0),
    ]
    for name, over, sbw, want in cases:
        kw = dict(W=W, H=H, LH=LH, LG=LG, INS=INS, sbw=sbw, x=X, y=Y)
        kw.update(over)
        ta = R.build_textarea(m, parent, **kw)
        m.call(0x6F0B5C90, ecx=ta)
        cnt = r32(m, ta + 0x200)
        n, tw, rows_model, inner_h = R.model_rows(R.rect(m, ta + 0xB4), kw["LH"], kw["LG"], kw["INS"], sbw)
        sw = r32(m, ta + 0x20C)
        sb_h = rf32(m, sw + 0xB4 + 0x5C)
        rows = rows_of(m, ta)
        for q in rows:
            R.eval_layout(m, q + 0xB4)
        got = [R.rect(m, q + 0xB4) for q in rows]
        wf = [rf32(m, q + 0xB4 + 0x58) for q in rows]
        rep.check(cnt == want == n and sb_h == inner_h and (not rows or (all(w == tw for w in wf) and all(same(g, w) for g, w in zip(got, rows_model)))),
                  "%s → 行数 %d%s、滚动条高＝内高 %r" % (name, want, ("、行宽 %r" % tw) if rows else "", inner_h),
                  "count=%d model=%d w=%s" % (cnt, n, bits_list(wf[:1])))


def _shadow_run(m, pair, color, base_alpha, vw, vh, flag70=0):
    w32(m, 0x6FBBD354, vw)
    w32(m, 0x6FBBD358, vh)
    ctx = m.alloc(0x100)
    m.mu.mem_write(ctx, bytes(0x100))
    m.mu.mem_write(ctx + 0x2F, bytes([base_alpha, 0, 0, 0xFF]))
    w32(m, ctx + 0x70, flag70)
    handle = m.alloc(0x20)
    w32(m, handle + 8, ctx)
    src = m.alloc(36)
    srcv = ((100.25, 200.5, 0.5), (110.0, 210.0, 0.0), (90.0, -3.5, 1.0))
    for k, v in enumerate(srcv):
        m.mu.mem_write(src + 12 * k, struct.pack("<fff", *v))
    entry = m.alloc(0x40)
    w32(m, entry + 0xC, 3, src)
    etab, page, ptab = m.alloc(4), m.alloc(0x20), m.alloc(4)
    w32(m, etab, entry)
    w32(m, page + 0xC, 1, etab)
    w32(m, ptab, page)
    w32(m, ctx + 0x50, 1, ptab)
    p = m.alloc(8)
    wf32(m, p, pair[0])
    wf32(m, p + 4, pair[1])
    m.call(0x6F17F660, args=(color,), ecx=handle, edx=p)
    dst = r32(m, entry + 0x20)
    out = [struct.unpack("<fff", bytes(m.mu.mem_read(dst + 12 * k, 12))) for k in range(3)]
    return dict(pair=(rf32(m, ctx + 0x34), rf32(m, ctx + 0x38)), color=r32(m, ctx + 0x30), a33=m.mu.mem_read(ctx + 0x33, 1)[0],
                f70=r32(m, ctx + 0x70), out=out)


def px(x, axis):
    """FUN_6f0d0380/0310 无上下文支：v＝f32(x×轴长)；trunc(v＋符号×0.5)。"""
    v = f32(x * float(axis))
    return int(v + (0.5 if v >= 0 else -0.5))


def section_d(dll_path, rep):
    rep.head("\n## D. 阴影对：`FUN_6f0a9390(帧, 影色, &{x,y})` 写站与消费链真字节（视口比例→整像素）")
    m = R.boot(dll_path)
    parent = R.new_root(m)
    row, _ = m.call(0x6F0A9560, args=(0,), edx=0, ecx=parent)
    fb = r32(m, row + 0x1F0)
    rep.check(r32(m, row + 0x200) == 0xFF000000 and [rf32(m, row + o) for o in (0x210, 0x214, 0x218)] == [f32(0.015), f32(-0.015), f32(0.0)]
              and r32(m, fb) == 0 and r32(m, fb + 4) == 0 and m.call(0x6F0A9490, args=(4,), ecx=row)[0] == 0,
              "CTextFrame ctor 缺省：影色 0xff000000、位移对 (+0.015,−0.015)、间距 0、旗标块 {0,0}→位4 未置（阴影未启用）",
              "c200=%08x pair=%r/%r" % (r32(m, row + 0x200), rf32(m, row + 0x210), rf32(m, row + 0x214)))
    p = m.alloc(8)
    wf32(m, p, 0.001)
    wf32(m, p + 4, -0.001)
    m.call(0x6F0A9390, args=(0xFF000000, p), ecx=row)
    rep.check(r32(m, row + 0x200) == 0xFF000000 and [rf32(m, row + o) for o in (0x210, 0x214)] == [f32(0.001), f32(-0.001)]
              and r32(m, r32(m, row + 0x1F0)) == 4 and m.call(0x6F0A9490, args=(4,), ecx=row)[0] != 0 and r32(m, row + 0x23C) == 1
              and (row + 0xB4) in R.ring_layouts(m),
              "真体 FUN_6f0a9390(帧, 0xff000000, &{0.001,−0.001})：+0x200=影色、+0x210/+0x214=位移对、旗标块 |=4（阴影开）、"
              "+0x23c=1、布局经 FUN_6f0bd630(1) 入失效环", "flags=%08x test4=%d" % (r32(m, r32(m, row + 0x1F0)), m.call(0x6F0A9490, args=(4,), ecx=row)[0]))
    rep.check(rf32(m, row + 0x218) == 0.0, "+0x218（字符间距）不被 FUN_6f0a9390 触碰（E-0334 C「+0x214/+0x218 项文字位置偏移链」读法的 +0x218 半边无写方）")
    table = []
    for vw, vh, want in ((800, 600, (1, -1)), (1024, 768, (1, -1)), (1280, 1024, (1, -1)), (1600, 1200, (2, -1)),
                         (1920, 1080, (2, -1)), (2560, 1440, (3, -1)), (640, 480, (1, 0))):
        r = _shadow_run(m, (0.001, -0.001), 0xFF000000, 0x80, vw, vh)
        d = (round(r["out"][0][0] - 100.25), round(r["out"][0][1] - 200.5))
        table.append("%dx%d→(%+d,%+d)" % (vw, vh, d[0], d[1]))
        rep.check(d == want == (px(0.001, vw), -px(0.001, vh)) and r["out"][0][2] == 0.5 and r["pair"] == (f32(0.001), f32(-0.001))
                  and r["color"] == 0x80000000 and r["a33"] == 0x80 and (r["f70"] & 1) != 0 and (r["f70"] & 0x80) == 0,
                  "视口 %d×%d：阴影拷贝顶点＝源顶点＋(%+d,%+d) px、z 不变；ctx+0x34/+0x38=位移对、ctx+0x30=影色（其 A 字节原位钳成 min(0xff,基色 0x80)＝0x80）、ctx+0x70|=1" % (vw, vh, d[0], d[1]),
                  "model=(%+d,%+d)" % (px(0.001, vw), -px(0.001, vh)))
    rep.note("位移＝FUN_6f0d0380/0310 无上下文支（调用前 `xor ecx,ecx`）：trunc(±0.001×视口宽/高 ∓ 0.5)——参考宽 800/高 600 处恰 1 px；" + "；".join(table))
    for pair, want in (((0.0, 0.0), (0, 0)), ((0.002, -0.002), (2, -1)), ((0.015, -0.015), (12, -9)), ((-0.001, 0.001), (-1, 1))):
        r = _shadow_run(m, pair, 0xFF123456, 0xFF, 800, 600)
        d = (round(r["out"][0][0] - 100.25), round(r["out"][0][1] - 200.5))
        rep.check(d == want == (px(pair[0], 800), px(pair[1], 600)) and r["a33"] == 0xFF,
                  "位移对 %s@800×600 → (%+d,%+d) px（影色 0xff123456 的 A 字节即 ctx+0x33）" % (list(pair), d[0], d[1]))
    r = _shadow_run(m, (0.001, -0.001), 0xFF000000, 0x80, 800, 600, flag70=0x80)
    rep.check(r["out"][0][2] == -0.5 and r["out"][2][2] == 0.0, "ctx+0x70 位 0x80（斜体支，静态入口不可达）置位时拷贝 z 再 −1.0", "z=%r" % (r["out"][0][2],))


def section_e(dll_path, rep):
    rep.head("\n## E. 重算链：setter→FUN_6f0bd630 入失效环（惰性）→消费点拉取式求值（槽1→瀑布→提交）→帧更新链")
    m = R.boot(dll_path, with_fonts=False)
    m.add_func_hook(0x6F08CFF0, base.ret0(0))
    m.add_func_hook(0x6F092C50, base.ret0(3))
    rep.check(r32(m, R.RING_DELTA) == 0x30 and r32(m, R.RING_HEAD) == R.RING_HEAD and r32(m, R.RING_HEAD_PREV) == ((~R.RING_HEAD) & 0xFFFFFFFF) and R.ring_layouts(m) == [],
              "失效环初始化桩 0x6f002e00 真字节后：环节点＝布局+0x30（DAT_6fb66418=0x30）、空环头自指、尾哨兵＝按位取反", "")
    parent = R.new_root(m)
    ta = R.build_textarea(m, parent, **{k: FDF[k] for k in ("W", "H", "LH", "LG", "INS", "MAXL")}, sbw=SBW_CTOR, x=FDF["X"], y=FDF["Y"])
    lay = ta + 0xB4
    rep.check(lay in R.ring_layouts(m), "真 setter/施锚（FUN_6f0bd960/7c0/8a0 尾调 FUN_6f0bd630(0)）后布局在失效环内；拉取求值不离环", "ring=%d" % len(R.ring_layouts(m)))
    m.call(0x6F0B5C90, ecx=ta)
    rows = rows_of(m, ta)
    r0 = rows[0] + 0xB4
    rep.check(r32(m, r0 + 0x54) == 0 and r0 in R.ring_layouts(m) and all((q + 0xB4) in R.ring_layouts(m) for q in rows),
              "行构建后 8 行框 +0x54=0 且全部在环内（FUN_6f0a9390 的 bd630(1) 求值失败→入环；三 setter 续入）")
    R.eval_layout(m, r0)
    stale = R.rect(m, r0)
    m.call(0x6F0BD960, args=(bits(f32(0.2)),), ecx=r0)
    out = m.alloc(16)
    got_gate = m.call(0x6F0BCE10, args=(out,), ecx=r0)[0]
    gr = list(struct.unpack("<4f", bytes(m.mu.mem_read(out, 16))))
    rep.check(rf32(m, r0 + 0x58) == f32(0.2) and r32(m, r0 + 0x54) == 1 and same(gr, stale) and got_gate == 1 and R.rect(m, r0) == stale,
              "SetWidth(0.2) 后：因子即写、+0x54 仍 1、矩形仍旧值（GetRect 槽4 照旧上报 c3=0.42975）——setter 不重算、不置无效",
              "GetRect c3=%r" % gr[3])
    R.eval_layout(m, r0)
    rep.check(R.rect(m, r0)[3] == f32(FDF["X"] + 0.2) and r32(m, r0 + 0x54) == 1,
              "消费点拉取（槽1）后矩形才更新：c3＝0.014375＋0.2＝0.214375", "c3=%r" % R.rect(m, r0)[3])
    fresh, _ = m.call(0x6F0A9560, args=(0,), edx=0, ecx=ta)
    fl = fresh + 0xB4
    rep.check(r32(m, fl + 0x54) == 0 and fl not in R.ring_layouts(m), "新建 CTextFrame：+0x54=0 且不在环内")
    cnt = len(R.ring_layouts(m))
    m.call(0x6F0BD630, args=(1,), ecx=fl)
    rep.check(r32(m, fl + 0x54) == 0 and fl in R.ring_layouts(m) and len(R.ring_layouts(m)) == cnt + 1,
              "FUN_6f0bd630(1)＝先试求值（槽1）：失败（仍无效）→入环")
    m.call(0x6F0BD630, args=(1,), ecx=fl)
    rep.check(len(R.ring_layouts(m)) == cnt + 1, "FUN_6f0bd630(1) 再调：先摘后插，环内不重复")
    m.call(0x6F0BD630, args=(0,), ecx=r0)
    rep.check(R.ring_layouts(m).count(r0) == 1 and len(R.ring_layouts(m)) == cnt + 1, "FUN_6f0bd630(0)＝不试求值直接摘出重插于环首（无重复）")
    m.call(0x6F0BD7E0, args=(bits(f32(2.0)),), ecx=r0)
    rep.check(r32(m, r0 + 0x54) == 0 and rf32(m, r0 + 0x60) == f32(2.0), "唯尺度 setter FUN_6f0bd7e0 清 +0x54（|Δ|≥2.3841858e-07 时）并写 +0x60")
    # 帧更新链 FUN_6f0b6120
    order = []
    m.add_func_hook(0x6F0B6520, lambda mc, ab: (order.append("parse"), 0, 0)[1:])
    m.add_func_hook(0x6F0B6180, lambda mc, ab: (order.append("redraw"), 0, 0)[1:])
    m.add_func_hook(0x6F0A3680, lambda mc, ab: (order.append("base"), 3, 0)[1:])
    m.add_site_hook(0x6F0B612F, lambda mc: order.append("build"))
    for f224, f228, f220, want in ((1, 0, 0, ["build", "redraw", "base"]), (1, 1, 1, ["build", "parse", "redraw", "base"]), (0, 0, 0, ["base"])):
        order.clear()
        w32(m, ta + 0x224, f224)
        w32(m, ta + 0x228, f228)
        w32(m, ta + 0x220, f220)
        m.call(0x6F0B6120, args=(0, 0, 0), ecx=ta)
        rep.check(order == want and r32(m, ta + 0x224) == 0 and r32(m, ta + 0x220) == (1 if f224 else f220),
                  "帧更新体 FUN_6f0b6120(+0x224=%d,+0x228=%d,+0x220=%d) → %s" % (f224, f228, f220, "→".join(want)))
    # 环泵（E-0297 复引；本窗真字节读数）：新例——行框 SetWidth 后不拉取，改调真环泵 FUN_6f0bd6b0 一次
    ta2 = R.build_textarea(m, parent, **{k: FDF[k] for k in ("W", "H", "LH", "LG", "INS", "MAXL")}, sbw=SBW_CTOR, x=FDF["X"], y=FDF["Y"])
    m.call(0x6F0B5C90, ecx=ta2)
    r2 = rows_of(m, ta2)[0] + 0xB4
    for q in rows_of(m, ta2):
        R.eval_layout(m, q + 0xB4)
    m.call(0x6F0BD960, args=(bits(f32(0.2)),), ecx=r2)
    n_ring = len(R.ring_layouts(m))
    m.call(0x6F0BD6B0)
    rep.check(n_ring >= 1 and R.ring_layouts(m) == [] and r32(m, r2 + 0x54) == 1 and R.rect(m, r2)[3] == f32(FDF["X"] + 0.2),
              "环泵 FUN_6f0bd6b0 真字节：SetWidth(0.2) 后不拉取、调泵一次 → 环清空（%d→0）、该行框 +0x54=1 且矩形更新 c3＝0.214375（消费点拉取之外的另一重算点；每帧回调先泵环见 E-0297）" % n_ring,
              "ring=%d c3=%r" % (len(R.ring_layouts(m)), R.rect(m, r2)[3]))


def section_f(dll_path, rep):
    rep.head("\n## F. 接收追加：case 9 `FUN_6f2c92e0(屏, 事件)` 真字节（入参构造站）")
    m = R.boot(dll_path)
    R.install_chat_stubs(m)
    m.add_func_hook(0x6F08CFF0, base.ret0(0))
    m.add_func_hook(0x6F092C50, base.ret0(3))
    parent = R.new_root(m)
    ta = R.build_textarea(m, parent, **{k: FDF[k] for k in ("W", "H", "LH", "LG", "INS", "MAXL")}, sbw=SBW_CTOR, x=FDF["X"], y=FDF["Y"])
    m.call(0x6F0B5C90, ecx=ta)
    rep.check(base.cstr(m, 0x6F98281C) == "|CFFFED312%s:|R %s" and base.cstr(m, 0x6F982818) == "?", "格式串 0x6f98281c＝|CFFFED312%s:|R %s；无名兜底串 0x6f982818＝\"?\"", base.cstr(m, 0x6F982818))

    def xf(text, cap=0xFF):
        src = base.put(m, text)
        out = m.alloc(0x600)
        m.mu.mem_write(out, b"\xcc" * 0x600)
        ln = m.call(0x6F1206E2, args=(src,))[0]
        eax, _ = m.call(0x6F2A2300, args=(out, cap), ecx=src, edx=ln)
        raw = bytes(m.mu.mem_read(out, 0x600))
        n = raw.index(b"\0")
        return eax, raw[:n].decode("latin1")
    for text, want in ((b"hello", (0, "hello")), (b"|cffff0000red|r plain", (1, "red plain")), (b"line1|nline2", (1, "line1line2")),
                       (b"|Htext|h", (0, "|Htext|h")), (b"%s %d", (0, "%s %d")), (b"a" * 300, (0, "a" * 254))):
        eax, got = xf(text)
        rep.check((eax, got) == want, "规整体 FUN_6f2a2300(串, 长, 出, 上限 0xff) %r → %r%s" % ((text[:24] + b"...") if len(text) > 24 else text, (got[:24] + "...") if len(got) > 24 else got, "（剥 |c…/|r/|n，返 1）" if eax else ""),
                  "ret=%d len=%d" % (eax, len(got)))
    screen = m.alloc(0x400)
    m.mu.mem_write(screen, bytes(0x400))
    w32(m, screen + 0x1FC, ta)
    names = {2: base.put(m, b"PlayerTwo"), 0xFF: base.put(m, b"Host")}
    m.add_func_hook(0x6F30E100, lambda mc, ab: (0, names.get(mc.mu.reg_read(xr.UC_X86_REG_ECX) & 0xFF, 0)))

    def recv(pid, text):
        evt = m.alloc(0x200)
        m.mu.mem_write(evt, bytes(0x200))
        w32(m, evt + 8, 9)
        m.mu.mem_write(evt + 0x15, bytes([pid]))
        m.mu.mem_write(evt + 0x18, text + bytes(1))
        w32(m, ta + 0x228, 0)
        w32(m, ta + 0x22C, 0)
        m.call(0x6F2C92E0, args=(evt,), ecx=screen)
        return base.cstr(m, r32(m, ta + 0x230)), r32(m, ta + 0x228), r32(m, ta + 0x22C), base.cstr(m, evt + 0x18)
    chain = []
    for pid, text, line in ((2, b"hi there", "|CFFFED312PlayerTwo:|R hi there"), (0xFF, b"gg", "|CFFFED312Host:|R gg"),
                            (7, b"x", "|CFFFED312?:|R x"), (2, b"|cffff0000red|r|nline2", "|CFFFED312PlayerTwo:|R redline2")):
        got, f228, f22c, src = recv(pid, text)
        chain.append(line)
        rep.check(got == "\n".join(chain) and f228 == 1 and f22c == 1 and src == text.decode("latin1"),
                  "case 9 事件{+8=9, +0x15=发送者 pid %d, +0x18=消息} → 追加 %r；缓存＝旧+\\n+新；+0x228/+0x22c 置 1；事件消息缓冲不被改写" % (pid, line))
    r = recv(2, b"a" * 300)[0]
    tail = len(r) - len("\n".join(chain)) - 1
    rep.check(tail == 254 + len("|CFFFED312PlayerTwo:|R "), "超长消息经规整体截到 254 字节后才进格式串（行缓冲上限 0x14f）", "tail=%d" % tail)


def section_g(dll_path, rep):
    rep.head("\n## G. 滚到底与环映射（顺带闭：FUN_6f0b6180 真字节全支；增补三未决 6 的 +0x21c 谓词）＋SetPosition＋清空体／MaxLines 落地")
    m = R.boot(dll_path, with_fonts=False)
    m.add_func_hook(0x6F08CFF0, base.ret0(0))
    m.add_func_hook(0x6F092C50, base.ret0(3))
    parent = R.new_root(m)

    def setup(nlines, f21c, maxl=128):
        ta = R.build_textarea(m, parent, H=0.046, MAXL=maxl, **{k: FDF[k] for k in ("W", "LH", "LG", "INS")}, sbw=SBW_CTOR, x=FDF["X"], y=FDF["Y"])
        m.call(0x6F0B5C90, ecx=ta)
        rows = rows_of(m, ta)
        arr = m.alloc(4 * max(nlines, 1))
        for i in range(nlines):
            w32(m, arr + 4 * i, base.put(m, b"L%d" % i))
        w32(m, ta + 0x1E4, nlines, nlines, arr, 0)
        for q in rows:
            R.eval_layout(m, q + 0xB4)
        w32(m, ta + 0x21C, f21c)
        return ta, rows

    def sw_of(ta):
        return r32(m, ta + 0x20C)

    def view(ta, rows):
        sw = sw_of(ta)
        return (not (r32(m, sw + 0xB0) & 3), rf32(m, sw + 0x1F4), rf32(m, sw + 0x1F0), r32(m, ta + 0x22C),
                ["H" if (r32(m, q + 0xB0) & 3) else base.cstr(m, r32(m, q + 0x1E8) or 0) for q in rows])

    rep.check(len(setup(10, 1)[1]) == 4, "框高 0.046 → 4 行；环内预置 10 行 L0(旧)…L9(新)；ctor 态滚动条隐藏、位 1.0、上限 1.0", "")
    ta, rows = setup(10, 1)
    m.call(0x6F0B6180, ecx=ta)
    v = view(ta, rows)
    rep.check(v[0] and v[1] == 0.0 and v[2] == 6.0 and v[3] == 0 and v[4] == ["L6", "L7", "L8", "L9"],
              "溢出起步（隐藏→显示）＋0x21c=1：滚动条显示、位＝0.0（最新行 L6..L9）、上限＝行数−行框数＝6.0、+0x22c 清",
              "pos=%r max=%r rows=%s" % (v[1], v[2], v[4]))
    for pos, want in ((3.0, ["L3", "L4", "L5", "L6"]), (6.0, ["L0", "L1", "L2", "L3"]), (0.0, ["L6", "L7", "L8", "L9"])):
        wf32(m, sw_of(ta) + 0x1F4, pos)
        m.call(0x6F0B6180, ecx=ta)
        rep.check(view(ta, rows)[4] == want and rf32(m, sw_of(ta) + 0x1F4) == pos, "位 %r → 行框 k 显示环行 (上限−位)+k（位 0＝底/最新，位＝上限＝顶/最旧）" % pos, "rows=%s" % (view(ta, rows)[4],))
    for f21c, want_pos, want_rows in ((1, 0.0, ["L6", "L7", "L8", "L9"]), (0, 6.0, ["L0", "L1", "L2", "L3"])):
        ta, rows = setup(10, f21c)
        wf32(m, sw_of(ta) + 0x1F4, 3.0)
        m.call(0x6F0B6180, ecx=ta)
        v = view(ta, rows)
        rep.check(v[0] and v[1] == want_pos and v[4] == want_rows, "溢出起步、起步前位 3.0：+0x21c=%d → 位 %r（%s）" % (f21c, want_pos, "回到底部最新" if f21c else "置为上限 6.0＝顶/最旧"),
                  "pos=%r rows=%s" % (v[1], v[4]))
    for f22c, want_pos, want_rows in ((0, 3.0, ["L4", "L5", "L6", "L7"]), (1, 4.0, ["L3", "L4", "L5", "L6"])):
        ta, rows = setup(10, 1)
        m.call(0x6F0B6180, ecx=ta)
        wf32(m, sw_of(ta) + 0x1F4, 3.0)
        w32(m, r32(m, ta + 0x1EC) + 40, base.put(m, b"L10"))
        w32(m, ta + 0x1E8, 11)
        w32(m, ta + 0x22C, f22c)
        m.call(0x6F0B6180, ecx=ta)
        v = view(ta, rows)
        rep.check(v[1] == want_pos and v[2] == 7.0 and v[4] == want_rows and v[3] == 0,
                  "显示中、位 3.0、历史 10→11 行、+0x22c=%d → 位 %r、行框 %s、+0x22c 清（上限增长 Δ：有待处理标则位＋Δ 保持同一批行在视）" % (f22c, want_pos, want_rows),
                  "pos=%r rows=%s f22c=%d" % (v[1], v[4], v[3]))
    ta, rows = setup(10, 1)
    m.call(0x6F0B6180, ecx=ta)
    wf32(m, sw_of(ta) + 0x1F4, 3.0)
    w32(m, ta + 0x22C, 1)
    m.call(0x6F0B6180, ecx=ta)
    rep.check(rf32(m, sw_of(ta) + 0x1F4) == 3.0 and r32(m, ta + 0x22C) == 1, "显示中、行数未增、位 3.0：位与 +0x22c 原样（上限未变不进调整支）")
    ta2, rows2 = setup(3, 1)
    m.call(0x6F0B6180, ecx=ta2)
    v = view(ta2, rows2)
    rep.check(not v[0] and v[4] == ["L0", "L1", "L2", "H"], "未溢出（3 行≤4 行）：滚动条保持隐藏、行框 0..2 显示、余框隐", "rows=%s" % (v[4],))
    ta3, rows3 = setup(4, 1, maxl=4)
    w32(m, ta3 + 0x1F4, 2)
    m.call(0x6F0B6180, ecx=ta3)
    idx = [m.call(0x6F0B5C10, args=(k,), ecx=ta3)[0] for k in range(4)]
    v = view(ta3, rows3)
    rep.check(idx == [2, 3, 0, 1] and v[4] == ["L2", "L3", "L0", "L1"] and m.call(0x6F0B5C50, ecx=ta3)[0] == 0,
              "环回绕映射 FUN_6f0b5c10：行数≥MaxLines 时环下标＝(写位+逻辑行) mod MaxLines（写位 2、MaxLines 4 → [2,3,0,1]；逻辑首行＝环[写位]）", "idx=%s" % idx)
    # 在底（位 0）＋待处理标 +0x22c=1：+0x21c=1 → 清标不调整（跟随最新）；+0x21c=0 → 位＋Δ（视区保持）
    for f21c, want_pos, want_rows in ((1, 0.0, ["L7", "L8", "L9", "L10"]), (0, 1.0, ["L6", "L7", "L8", "L9"])):
        ta, rows = setup(10, f21c)
        m.call(0x6F0B6180, ecx=ta)
        wf32(m, sw_of(ta) + 0x1F4, 0.0)
        w32(m, r32(m, ta + 0x1EC) + 40, base.put(m, b"L10"))
        w32(m, ta + 0x1E8, 11)
        w32(m, ta + 0x22C, 1)
        m.call(0x6F0B6180, ecx=ta)
        v = view(ta, rows)
        rep.check(v[0] and v[1] == want_pos and v[2] == 7.0 and v[4] == want_rows and v[3] == 0,
                  "显示中、位 0（在底）、历史 10→11 行、+0x22c=1、+0x21c=%d → 位 %r、行框 %s、+0x22c 清（%s）" % (
                      f21c, want_pos, want_rows, "+0x21c≠0 且位＝0：清标不调整＝跟随最新" if f21c else "+0x21c=0：标保留→位＋Δ＝同一批行在视"),
                  "pos=%r rows=%s f22c=%d" % (v[1], v[4], v[3]))
    # SetPosition 与首逻辑行
    ta5, rows5 = setup(10, 1)
    m.call(0x6F0B6180, ecx=ta5)
    sw5 = sw_of(ta5)
    vals = []
    for x in (-3.0, 2.5, 99.0):
        m.call(0x6F0AB3B0, args=(bits(f32(x)), 0), ecx=sw5)
        vals.append(rf32(m, sw5 + 0x1F4))
    rep.check(vals == [0.0, 2.5, 6.0], "SetPosition FUN_6f0ab3b0(滚动条, 值, 通知)：位钳到 [下限 +0x1ec=0, 上限 +0x1f0]（−3→0、2.5→2.5、99→6）", "pos=%s" % vals)
    wf32(m, sw5 + 0x1F4, 2.0)
    rep.check(m.call(0x6F0B5C50, ecx=ta5)[0] == 4, "首逻辑行 FUN_6f0b5c50：显示中＝(int)上限−(int)位（6−2＝4）；隐藏时恒 0")
    # 清空体（消费窗登记洞：FUN_6f0b5b10「清空／重建行」两读）
    ta4, rows4 = setup(10, 1)
    cap4, cnt4 = r32(m, ta4 + 0x1E4), r32(m, ta4 + 0x1E8)
    w32(m, ta4 + 0x230, base.put(m, b"cache"))
    w32(m, ta4 + 0x220, 1)
    w32(m, ta4 + 0x228, 1, 1)
    m.call(0x6F0B5B10, ecx=ta4)
    rep.check(cap4 == 10 and cnt4 == 10 and [r32(m, ta4 + o) for o in (0x230, 0x1E4, 0x1E8, 0x1EC, 0x1F4)] == [0] * 5
              and rows_of(m, ta4) == rows4 and r32(m, ta4 + 0x1F8) == 128 and [r32(m, ta4 + o) for o in (0x220, 0x228, 0x22C)] == [1, 1, 1],
              "清空体 FUN_6f0b5b10（真字节）：清缓存串 +0x230、行串环 {容,数,据} 三槽与写位 +0x1f4；行框数组、MaxLines、旗位 +0x220/+0x228/+0x22c 不动",
              "cap=%d cnt=%d slots=%s" % (cap4, cnt4, [r32(m, ta4 + o) for o in (0x230, 0x1E4, 0x1E8, 0x1EC, 0x1F4)]))
    m.call(0x6F0B64D0, args=(128,), ecx=ta4)
    rep.check(r32(m, ta4 + 0x1F8) == 128 and [r32(m, ta4 + o) for o in (0x220, 0x228, 0x22C)] == [1, 1, 1], "MaxLines 落地 FUN_6f0b64d0(128)：写 +0x1f8→清空体→置 +0x220=1（设 MaxLines 即清历史）")


def _rcstr(m, cell, s):
    """手工 RCString（定义成员串形）：[cell+8]＝对象指针；对象 +4＝引用计数、+0x1c＝C 串（FUN_6f0516f0 只读这两级）。"""
    obj = m.alloc(0x40)
    m.mu.mem_write(obj, bytes(0x40))
    w32(m, obj + 4, 100)
    b = m.alloc(len(s) + 1)
    m.mu.mem_write(b, s.encode("latin1") + bytes(1))
    w32(m, obj + 0x1C, b)
    w32(m, cell + 8, obj)


def _new_def(m, size=0x220):
    d = m.alloc(size)
    m.mu.mem_write(d, bytes(size))
    return d


def section_i(dll_path, rep):
    rep.head("\n## I. 执行台：滚动条子定义绑定趟＋模板宽全真施加链（真 apply[24]→绑定→真 apply[13]→Width/Height 施加叶）→行构建")
    m = R.boot(dll_path, with_fonts=False)
    setnames = []

    def setname(mc, ab):
        setnames.append((mc.mu.reg_read(xr.UC_X86_REG_ECX), base.cstr(mc, r32(mc, ab))))
        return 2, 0

    # CFrame::SetName（FUN_6f0a1380，E-0173）走全局帧名注册表单例（执行台未建模）——以记录实参的替身代行；与几何无关
    m.add_func_hook(0x6F0A1380, setname)
    parent = R.new_root(m)
    # ① FDF Width/Height 定义叶（E-0069：Width＝token 0x1e0、Height＝0x180，处理器 0x6f074010 分派至此两叶）
    tpl = _new_def(m)
    m.call(0x6F075F00, args=(bits(f32(SBW_TEMPLATE)),), ecx=tpl)
    rep.check(r32(m, tpl + 0x50) == 1 and bits(rf32(m, tpl + 0x84)) == bits(f32(SBW_TEMPLATE)) and rf32(m, tpl + 0x88) == 0.0,
              "FDF Width 定义叶 `FUN_6f075f00(模板定义, 0.0165)`：旗字 `+0x50|=1`、值 `+0x84`（Height 槽 `+0x88` 不动）")
    th = _new_def(m)
    m.call(0x6F075D00, args=(bits(f32(0.02)),), ecx=th)
    rep.check(r32(m, th + 0x50) == 2 and bits(rf32(m, th + 0x88)) == bits(f32(0.02)) and rf32(m, th + 0x84) == 0.0,
              "FDF Height 定义叶 `FUN_6f075d00(定义, 0.02)`：旗字 `+0x50|=2`、值 `+0x88`（Width 槽 `+0x84` 不动）")

    # ② INHERITS 委派链（SCROLLBAR 槽 FUN_6f086550→SLIDER→CONTROL→SPRITE→FRAME→BASE）
    def sbdef(name, typ=13):
        sd = _new_def(m)
        m.call(0x6F086550, edx=tpl, ecx=sd)
        w32(m, sd + 0x2C, typ)
        _rcstr(m, sd + 0x1C, name)
        return sd

    sd = sbdef("ChatScrollBar")
    rep.check(r32(m, sd + 0x50) == 1 and r32(m, sd + 0x84) == r32(m, tpl + 0x84) and rf32(m, sd + 0x88) == 0.0,
              "INHERITS 委派链真字节 `FUN_6f086550(子定义, 模板)`：子定义得旗字 `+0x50=1` 与 Width `+0x84=0.0165`、Height `+0x88=0`（标准模板无 Height）",
              "+0x50=%d w=%r h=%r" % (r32(m, sd + 0x50), rf32(m, sd + 0x84), rf32(m, sd + 0x88)))
    bare = _new_def(m)
    m.call(0x6F086550, edx=0, ecx=bare)
    m.call(0x6F086550, edx=bare, ecx=bare)
    rep.check(r32(m, bare + 0x50) == 0 and rf32(m, bare + 0x84) == 0.0, "INHERITS 守卫：无父（EDX=0）或自继承（子＝父）→不拷贝")

    # ③ 绑定趟 FUN_6f08cff0（apply[24] 首站）
    def node(child, nxt=0):
        nd = m.alloc(0x20)
        m.mu.mem_write(nd, bytes(0x20))
        w32(m, nd + 4, nxt, 0, child)
        return nd

    def ta_def(attr, first):
        d = _new_def(m, 0x200)
        _rcstr(m, d + 0x190, attr)
        w32(m, d + 0x44, first)
        w32(m, d + 0x1A0, bits(f32(FDF["LH"])), bits(f32(FDF["LG"])), bits(f32(FDF["INS"])), FDF["MAXL"])
        w32(m, d + 0x1B0, 0x0F)
        return d

    nd = node(sd)
    d = ta_def("ChatScrollBar", nd)
    w32(m, d + 0x19C, 1)
    m.call(0x6F08CFF0, ecx=d)
    rep.check(r32(m, d + 0x19C) == sd and r32(m, nd + 8) == 1,
              "绑定趟 `FUN_6f08cff0(文本区定义)`：属性串（+0x190）非空→先清 `+0x19c`→走 `+0x44` 子链，子定义名同名（Ordinal_508）且型 id＝13 的子定义指针写入 `+0x19c`、该节点 consumed（node+8=1）")
    bad = []
    for attr, nd1 in (("ChatScrollBar", node(sbdef("ChatScrollBar", 14))), ("ChatScrollBar", node(sbdef("OtherBar"))), ("", node(sd))):
        dn = ta_def(attr, nd1)
        w32(m, dn + 0x19C, 1)
        m.call(0x6F08CFF0, ecx=dn)
        bad.append(r32(m, dn + 0x19C) == 0 and r32(m, nd1 + 8) == 0)
    rep.check(bad == [True] * 3, "绑定趟负例三则：子定义型 id≠13／子名不符／属性串空 → `+0x19c` 保持 0、节点不置 consumed")
    sbB = sbdef("ChatScrollBar")
    nB = node(sbB)
    nA = node(sbdef("ChatScrollBar", 3), nB)
    d4 = ta_def("ChatScrollBar", nA)
    m.call(0x6F08CFF0, ecx=d4)
    rep.check(r32(m, d4 + 0x19C) == sbB and r32(m, nA + 8) == 0 and r32(m, nB + 8) == 1,
              "绑定趟链上筛选：节点 A 子定义同名但型 id＝3、节点 B 同名且型 id＝13 → 绑 B、仅节点 B consumed")

    # ④ 全真施加链：真 apply[24]（真绑定趟＋真 CONTROL apply＋真 FUN_6f095a50＋真 apply[13]→SLIDER→CONTROL→SPRITE→FRAME）
    ta = m.alloc(0x240)
    m.mu.mem_write(ta, bytes(0x240))
    m.call(0x6F0B56E0, args=(parent, 0, 0), ecx=ta)
    sw = r32(m, ta + 0x20C)
    lay = ta + 0xB4
    m.call(0x6F0BD960, args=(bits(f32(FDF["W"])),), ecx=lay)
    m.call(0x6F0BD7C0, args=(bits(f32(FDF["H"])),), ecx=lay)
    m.call(0x6F0BD8A0, args=(0, parent + 0xB4, 0, bits(f32(FDF["X"])), bits(f32(FDF["Y"])), 1), ecx=lay)
    R.eval_layout(m, lay)
    m.call(0x6F094840, args=(0, 0, 0), ecx=d, edx=ta)
    rep.check(bits(rf32(m, sw + 0xB4 + 0x58)) == bits(f32(SBW_TEMPLATE)) and rf32(m, sw + 0xB4 + 0x5C) == 0.0
              and setnames == [(sw, "ChatScrollBar")] and r32(m, d + 0x19C) == sd,
              "全真施加链（无基座/走查器替身）：真 apply[24]→真绑定趟→真 CONTROL apply→真 FUN_6f095a50→真 apply[13]→SLIDER→CONTROL→SPRITE→FRAME→`FUN_6f096a70`："
              "内嵌滚动条宽因子 0.0165（ctor 0.03 被模板 Width 覆写）、高因子 0（模板无 Height）；SetName 站一次、落在内嵌滚动条帧、名＝子定义名",
              "w=%r h=%r setnames=%s" % (rf32(m, sw + 0xB4 + 0x58), rf32(m, sw + 0xB4 + 0x5C), [n for _, n in setnames]))
    rep.check([rf32(m, ta + o) for o in (0x210, 0x214, 0x218)] == [f32(FDF["LH"]), f32(FDF["LG"]), f32(FDF["INS"])] and r32(m, ta + 0x1F8) == FDF["MAXL"]
              and r32(m, ta + 0x224) == 1, "同次 apply[24]：三槽与 MaxLines 照落、`+0x224=1`（待重建行）")
    # ⑤ 行构建
    m.call(0x6F0B5C90, ecx=ta)
    rows = rows_of(m, ta)
    n, tw, rows_model, inner_h = R.model_rows(R.rect(m, lay), FDF["LH"], FDF["LG"], FDF["INS"], SBW_TEMPLATE)
    rep.check(len(rows) == 8 and n == 8 and all(bits(rf32(m, q + 0xB4 + 0x58)) == bits(tw) for q in rows) and bits(tw) == bits(f32(0.428875)),
              "行构建：8 行、行宽 0.428875＝框宽 0.461875−模板滚动条宽 0.0165−2×内缩 0−0.0165（屏 11 运行期行宽；B 节 0.415375＝ctor 宽 0.03 未被模板覆写的条件读数）",
              "count=%d w=%r" % (len(rows), rf32(m, rows[0] + 0xB4 + 0x58)))
    for q in rows:
        R.eval_layout(m, q + 0xB4)
    got_rows = [R.rect(m, q + 0xB4) for q in rows]
    rep.check(all(same(g, w) for g, w in zip(got_rows, rows_model)),
              "行框矩形×8（拉取求值）＝参考模型逐位：行 i {c0=−0.463125−0.0115i, c1=0.014375, c2=−0.453125−0.0115i, c3=0.44325}",
              "row0=%s row7=%s" % (got_rows[0], got_rows[7]))
    R.eval_layout(m, sw + 0xB4)
    tr = R.rect(m, lay)
    sb_c3, sb_c2 = f32(tr[3] + f32(-FDF["INS"])), f32(tr[2] + f32(-FDF["INS"]))
    sb_want = [f32(2.0 * f32(sb_c2 - inner_h * 0.5) - sb_c2), f32(2.0 * f32(sb_c3 - SBW_TEMPLATE * 0.5) - sb_c3), sb_c2, sb_c3]
    rep.check(same(R.rect(m, sw + 0xB4), sb_want) and rf32(m, sw + 0xB4 + 0x5C) == inner_h,
              "滚动条矩形＝参考模型逐位 [−0.5475, 0.45975, −0.453125, 0.47625]：宽＝模板 0.0165（右缘＝文本区右缘）、高＝内高 0.094375（行构建首调 FUN_6f0bd7c0 所写）",
              "rect=%s" % R.rect(m, sw + 0xB4))
    # ⑥ 对照：块内未声明 SCROLLBAR 子帧（子链空）→ 真 apply[24] 不施滚动条定义（ctor 宽留存）
    d6 = ta_def("ChatScrollBar", 0)
    w32(m, d6 + 0x19C, sd)
    ta6 = m.alloc(0x240)
    m.mu.mem_write(ta6, bytes(0x240))
    m.call(0x6F0B56E0, args=(parent, 0, 0), ecx=ta6)
    m.call(0x6F0BD960, args=(bits(f32(FDF["W"])),), ecx=ta6 + 0xB4)
    m.call(0x6F0BD7C0, args=(bits(f32(FDF["H"])),), ecx=ta6 + 0xB4)
    m.call(0x6F0BD8A0, args=(0, parent + 0xB4, 0, bits(f32(FDF["X"])), bits(f32(FDF["Y"])), 1), ecx=ta6 + 0xB4)
    R.eval_layout(m, ta6 + 0xB4)
    m.call(0x6F094840, args=(0, 0, 0), ecx=d6, edx=ta6)
    sw6 = r32(m, ta6 + 0x20C)
    m.call(0x6F0B5C90, ecx=ta6)
    rows6 = rows_of(m, ta6)
    rep.check(r32(m, d6 + 0x19C) == 0 and bits(rf32(m, sw6 + 0xB4 + 0x58)) == bits(f32(SBW_CTOR)) and len(setnames) == 1
              and len(rows6) == 8 and bits(rf32(m, rows6[0] + 0xB4 + 0x58)) == bits(f32(0.415375)),
              "对照：属性有名而块内无 SCROLLBAR 子帧（子链空）→ 真 apply[24] 清 `+0x19c`、不调走查器，滚动条宽保持 ctor 0.03、行宽 0.415375",
              "w=%r rows=%d" % (rf32(m, sw6 + 0xB4 + 0x58), len(rows6)))
    rep.note("定谳：屏 11 运行期滚动条宽＝标准模板 Width 0.0165（FDF Width→定义 +0x84／旗字 +0x50→INHERITS 拷入子定义→apply[24] 首站绑定趟按名＋型 13 绑定子定义"
             "→走查器→apply[13] 族内逐级基座施加→Width/Height 施加叶 SetWidth），行宽＝框宽−0.0165−2×内缩−0.0165＝0.428875；"
             "未声明子帧时滚动条宽保持 ctor 0.03、行宽 0.415375。")
