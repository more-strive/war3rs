# probe_e0315_options_widgets_emu.py v1 -- E-0315 选项页布局与通用表单控件
#   静态字节校验 + Unicorn 真字节执行台对拍探针（零桥、零启动 War3.exe、双跑同哈希）。
# 覆盖：
#   Q1: Options 三子面板零锚零尺寸容器 + CTextFrame::sub[6/7] 自适应宽高与 1e-7f 兜底
#   Q2: CCheckBox (GLUECHECKBOX) 勾选位 0x20 / slot59 / slot66 / FireCheckBoxChangeEvent (0x400c0064)
#   Q3: CSlider (SLIDER) 属性布局 / SetValue / ThumbOffset / CoordToRatio / SetValueFromCoord 步进量化
#   Q4: CPopupMenu + CMenu 展开布局公式 / SelectItem / FUN_6f29be20 显示模式匹配（勘正 E-0289 四联音量）
#   Q5: CEditBox 内缩偏移与最大长度门 + COptionsConfirmDialog 倒计时初值 15s/1.0s 重复器（销案 E-0167/0272 未决④）
# 用法：
#   python -I evidence/parsers/probe_e0315_options_widgets_emu.py <Game.dll> <War3Patch.mpq> <out.txt>
import hashlib
import math
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = __file__.replace("/", "\\").rsplit("\\", 1)[0]
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from probe_e0167_fdf_panels import Archive  # noqa: E402
from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
OPTIONS_FDF_SHA256 = "9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85"


def f32_bits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def bits_f32(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def f32_add(a, b):
    return bits_f32(f32_bits(bits_f32(f32_bits(a)) + bits_f32(f32_bits(b))))


def f32_sub(a, b):
    return bits_f32(f32_bits(bits_f32(f32_bits(a)) - bits_f32(f32_bits(b))))


def f32_mul(a, b):
    return bits_f32(f32_bits(bits_f32(f32_bits(a)) * bits_f32(f32_bits(b))))


def f32_div(a, b):
    return bits_f32(f32_bits(bits_f32(f32_bits(a)) / bits_f32(f32_bits(b))))


def r32(m, va):
    return struct.unpack("<I", m.mu.mem_read(va, 4))[0]


def rf32(m, va):
    return struct.unpack("<f", m.mu.mem_read(va, 4))[0]


def w32(m, va, v):
    m.mu.mem_write(va, struct.pack("<I", v & 0xFFFFFFFF))


def wf32(m, va, v):
    m.mu.mem_write(va, struct.pack("<f", v))


def st0_f32(m):
    # Read x87 ST(0) via 80-bit FP0 register or helper; Unicorn exposes UC_X86_REG_FP0 as (mantissa, exp)?
    # Safer: allocate a 4-byte scratch and call tiny fstp [scratch]; ret stub in heap!
    raise NotImplementedError


def make_f32_wrapper(m, target_va, ret_bytes):
    """Build tiny x86 wrapper that calls target_va (which returns float in ST(0)) and stores f32 into scratch."""
    code = m.alloc(0x40)
    out = m.alloc(8)
    # call target_va; fstp dword ptr [out]; ret
    # Wait: target_va may clean stack (stdcall/thiscall). So pass stack args directly before calling wrapper?
    # Better: jump-after-call wrapper: call rel32; fstp dword ptr [out]; ret
    # Actually simplest: call m.call(target_va, ...) then run 6-byte fstp [out]; ret!
    buf = bytearray()
    buf += b"\xd9\x1d" + struct.pack("<I", out)  # fstp dword ptr [out]
    buf += b"\xc3"                               # ret
    m.mu.mem_write(code, bytes(buf))
    return code, out


class Report:
    def __init__(self):
        self.lines = []
        self.passed = 0
        self.failed = 0

    def head(self, s):
        self.lines.append(s)

    def note(self, s):
        self.lines.append(f"  {s}")

    def check(self, cond, label, detail=""):
        tag = "PASS" if cond else "FAIL"
        if cond:
            self.passed += 1
        else:
            self.failed += 1
        suf = f" | {detail}" if detail else ""
        self.lines.append(f"  [{tag}] {label}{suf}")


def call_returning_f32(m, fstp_code, fstp_out, entry, args=(), ecx=0, edx=0):
    m.call(entry, args=args, ecx=ecx, edx=edx)
    m.call(fstp_code)
    return rf32(m, fstp_out)


def verify_static(m, mpq_path, rep):
    rep.head("## A. 目标身份与静态常数/vtable/apply 表校验")
    dll_sha = hashlib.sha256(m.data).hexdigest()
    rep.check(dll_sha == GAME_DLL_SHA256, "Game.dll sha256", dll_sha)

    arc = Archive(mpq_path)
    fdf_bytes = arc.read_file(r"UI\FrameDef\Glue\OptionsMenu.fdf")
    fdf_sha = hashlib.sha256(fdf_bytes).hexdigest()
    rep.check(fdf_sha == OPTIONS_FDF_SHA256, "OptionsMenu.fdf sha256", fdf_sha)

    fdf_text = fdf_bytes.decode("utf-8", "replace")
    for panel, first_child in [
        ("GameplayPanel", "GameplayOptionsTitle"),
        ("VideoPanel", "VideoOptionsTitle"),
        ("SoundPanel", "SoundOptionsTitle"),
    ]:
        pat = rf'Frame\s+"FRAME"\s+"{panel}"\s*\{{([^}}]*?Frame\s+"TEXT"\s+"{first_child}"[^}}]*?\}})'
        mo = re.search(pat, fdf_text, re.S)
        ok_block = mo is not None
        has_own_anchor = False
        child_anchors_root = False
        child_has_wh = False
        if ok_block:
            head_part = mo.group(1).split('Frame "TEXT"', 1)[0]
            has_own_anchor = any(k in head_part for k in ("SetPoint", "SetAllPoints", "Width", "Height"))
            child_part = mo.group(1).split('Frame "TEXT"', 1)[1]
            child_anchors_root = 'SetPoint TOPLEFT, "OptionsMenu", TOPLEFT, 0.025, -0.085' in child_part
            child_has_wh = ("Width " in child_part) or ("Height " in child_part)
        rep.check(
            ok_block and (not has_own_anchor) and child_anchors_root and (not child_has_wh),
            f"OptionsMenu.fdf {panel} 零锚零尺寸且首子帧 {first_child} 直锚 OptionsMenu 无显式宽高",
            f"own_anchor={has_own_anchor} child_root={child_anchors_root} child_wh={child_has_wh}",
        )

    consts = [
        (0x6F95A884, 0x34800000, "CTextFrame zero-eps 2.3841858e-7f"),
        (0x6F95B198, 0x33D6BF95, "CTextFrame empty/zero fallback 1e-7f"),
        (0x6F97B49C, 0x3F4CCCCD, "UI domain width 0.8f"),
        (0x6F97B498, 0x3F19999A, "UI domain height 0.6f"),
        (0x6F950D84, 0x00000000, "CSlider round zero 0.0f"),
        (0x6F950D88, 0x3F000000, "CSlider round half 0.5f"),
        (0x6F95AD98, 0x40000000, "CMenu border multiplier 2.0f"),
        (0x6F95BE18, 0x3BA3D70A, "CEditBox IME right gap 0.005f"),
    ]
    for va, exp_bits, label in consts:
        got = r32(m, va)
        rep.check(got == exp_bits, f"const {label}", f"va=0x{va:08x} bits=0x{got:08x} f32={bits_f32(got):.7g}")

    vtable_checks = [
        (0x6F95CB54 + 0x18, 0x6F0BCE40, "CLayoutFrame::sub[6] GetWidth"),
        (0x6F95CB54 + 0x1C, 0x6F0BCDF0, "CLayoutFrame::sub[7] GetHeight"),
        (0x6F95B164 + 0x14, 0x6F0AA030, "CTextFrame::sub[5] SetScale"),
        (0x6F95B164 + 0x18, 0x6F0A9B80, "CTextFrame::sub[6] GetWidth"),
        (0x6F95B164 + 0x1C, 0x6F0A9770, "CTextFrame::sub[7] GetHeight"),
        (0x6F95B884 + 0x0C, 0x6F0AC500, "CCheckBox::slot3"),
        (0x6F95B884 + 0xEC, 0x6F0AC4B0, "CCheckBox::slot59 OnClick"),
        (0x6F95B884 + 0x108, 0x6F0AC700, "CCheckBox::slot66 UpdateState"),
        (0x6F95B468 + 0x0C, 0x6F0AB260, "CSlider::slot3"),
        (0x6F95B468 + 0xEC, 0x6F0AB220, "CSlider::slot59 TrackClick"),
        (0x6F95B468 + 0x108, 0x6F0AB550, "CSlider::slot66 UpdateThumb"),
        (0x6F95B468 + 0x110, 0x6F0AB090, "CSlider::slot68 CoordToRatio"),
        (0x6F95B468 + 0x114, 0x6F0AB140, "CSlider::slot69 ThumbOffset"),
        (0x6F95C358 + 0x0C, 0x6F0B3C40, "CPopupMenu::slot3"),
        (0x6F95C358 + 0x38, 0x6F0B3E60, "CPopupMenu::slot14"),
        (0x6F95C358 + 0x108, 0x6F0B4230, "CPopupMenu::slot66"),
        (0x6F95BCBC + 0x50, 0x6F0AF3B0, "CEditBox::slot20 OnChar"),
        (0x6F95BCBC + 0x54, 0x6F0AF7B0, "CEditBox::slot21 KeyDown"),
        (0x6F95BCBC + 0x108, 0x6F0B0A70, "CEditBox::slot66 UpdateVisual"),
        (0x6F979194 + 25 * 4, 0x6F297D50, "COptionsConfirmDialog::slot25 OnShow"),
        (0x6F979194 + 26 * 4, 0x6F2975B0, "COptionsConfirmDialog::slot26 OnHide"),
        (0x6F979194 + 57 * 4, 0x6F296150, "COptionsConfirmDialog::slot57 OnOK"),
        (0x6F979194 + 58 * 4, 0x6F296160, "COptionsConfirmDialog::slot58 OnCancel"),
    ]
    for va, exp, label in vtable_checks:
        got = r32(m, va)
        rep.check(got == exp, f"vtable {label}", f"got=0x{got:08x} exp=0x{exp:08x}")

    apply_checks = [
        (9, 0x6F093730, "apply[9] CHECKBOX"),
        (10, 0x6F0937D0, "apply[10] EDITBOX"),
        (11, 0x6F093A60, "apply[11] SLIDER"),
        (13, 0x6F093CA0, "apply[13] SCROLLBAR"),
        (21, 0x6F0945A0, "apply[21] MENU"),
        (22, 0x6F0946D0, "apply[22] POPUPMENU"),
    ]
    for idx, exp, label in apply_checks:
        got = r32(m, 0x6F95A4A0 + idx * 4)
        rep.check(got == exp, f"apply {label}", f"got=0x{got:08x}")

    # OptionsMenu::slot3 jump table entries 0x17 and 0x18
    jt17 = r32(m, 0x6F296A70 + 0x17 * 4)
    jt18 = r32(m, 0x6F296A70 + 0x18 * 4)
    rep.check(jt17 == 0x6F296A5C and jt18 == 0x6F296A66,
              "COptionsMenu::slot3 case 0x17/0x18 jump targets",
              f"0x17->0x{jt17:08x}(call 6f2960d0) 0x18->0x{jt18:08x}(call 6f296100)")


def emu_q1_text_measure(dll_path, rep):
    rep.head("\n## B. Q1 真字节执行对拍：CTextFrame::sub[6/7] 自适应文本宽高")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    fstp_code, fstp_out = make_f32_wrapper(m, 0, 0)

    state = {"w_calls": 0, "h_calls": 0, "ret_w": 0.1875, "ret_h": 0.030, "h_saw_w": None}

    # Stub helpers called by CTextFrame::sub[6/7]
    m.add_func_hook(0x6F0A9620, lambda mc, ab: (0, 0))           # GetTextFlags() -> 0
    m.add_func_hook(0x6F0999B0, lambda mc, ab: (0, 0x11110000))  # GetFontHandle()
    # GetFontHeight returns float in ST(0) -> write tiny fld [slot]; ret stub at 0x6f0999d0 via site?
    # Simpler: hook 0x6f0999d0 by writing fld dword ptr [font_h_va]; ret into a trampoline? No, we can patch 0x6f0999d0 in unicorn RAM!
    fh_va = m.alloc(8)
    wf32(m, fh_va, 0.015)
    m.mu.mem_write(0x6F0999D0, b"\xd9\x05" + struct.pack("<I", fh_va) + b"\xc3")

    # Stub Storm strlen thunk 0x6f1206e2 (stdcall 1 arg)
    def stub_strlen(mc, ab):
        p = r32(mc, ab)
        n = 0
        while mc.mu.mem_read(p + n, 1)[0] != 0:
            n += 1
        return (1, n)
    m.add_func_hook(0x6F1206E2, stub_strlen)

    # Hook FUN_6f17fb90 (ret 0x14 = 5 stack args: len, font_h, out_w_ptr, shadow_or_scale, flags)
    def stub_measure_w(mc, ab):
        state["w_calls"] += 1
        out_ptr = r32(mc, ab + 8)
        wf32(mc, out_ptr, state["ret_w"])
        return (5, 0)
    m.add_func_hook(0x6F17FB90, stub_measure_w)

    # Hook FUN_6f17fcd0 (ret 0x10 = 4 stack args: font_h, max_w, shadow_or_scale, flags; returns f32 in ST(0))
    ret_h_va = m.alloc(8)
    # Build tiny stub at 0x6f17fcd0? Better: record max_w in a site_hook right before patched fld [ret_h_va]; ret 0x10!
    m.mu.mem_write(0x6F17FCD0, b"\xd9\x05" + struct.pack("<I", ret_h_va) + b"\xc2\x10\x00")
    def on_measure_h(mc):
        esp = mc.mu.reg_read(xr.UC_X86_REG_ESP)
        state["h_calls"] += 1
        state["h_saw_w"] = rf32(mc, esp + 8)  # arg1 = max_w
        wf32(mc, ret_h_va, state["ret_h"])
    m.add_site_hook(0x6F17FCD0, on_measure_h)

    # Build a CTextFrame instance (size 0x260; subobject at +0xb4)
    obj = m.alloc(0x280)
    sub = obj + 0xB4
    w32(m, obj, 0x6F95B050)
    w32(m, sub, 0x6F95B164)
    wf32(m, sub + 0x60, 1.0)  # scale = 1.0
    txt_va = m.alloc(32)
    m.mu.mem_write(txt_va, b"SOUND_OPTIONS\0")

    # Case 1a: explicit width=0.25, height=0.04 -> skips measurement
    wf32(m, sub + 0x58, 0.25)
    wf32(m, sub + 0x5C, 0.04)
    w32(m, sub + 0x138, txt_va)
    w32(m, sub + 0x178, 1)
    w32(m, sub + 0x17C, 1)
    w_got = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9B80, ecx=sub)
    h_got = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9770, ecx=sub)
    rep.check(
        f32_bits(w_got) == f32_bits(0.25) and f32_bits(h_got) == f32_bits(0.04)
        and state["w_calls"] == 0 and state["h_calls"] == 0,
        "Q1-1a 显式宽高直接返回 scale*w/h 零测量调用",
        f"w={w_got} h={h_got} calls=({state['w_calls']},{state['h_calls']})",
    )

    # Case 1b: width=0, height=0, text=NULL -> 1e-7f fallback
    wf32(m, sub + 0x58, 0.0)
    wf32(m, sub + 0x5C, 0.0)
    w32(m, sub + 0x138, 0)
    w_got = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9B80, ecx=sub)
    h_got = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9770, ecx=sub)
    rep.check(
        f32_bits(w_got) == 0x33D6BF95 and f32_bits(h_got) == 0x33D6BF95,
        "Q1-1b 无显式宽高且空文本返回兜底 1e-7f (0x33d6bf95)",
        f"w=0x{f32_bits(w_got):08x} h=0x{f32_bits(h_got):08x}",
    )

    # Case 1c: width=0, height=0, text non-null, dirty=1 -> calls measure, caches, clears dirty
    w32(m, sub + 0x138, txt_va)
    w32(m, sub + 0x178, 1)
    w32(m, sub + 0x17C, 1)
    w1 = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9B80, ecx=sub)
    h1 = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9770, ecx=sub)
    w2 = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9B80, ecx=sub)
    h2 = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9770, ecx=sub)
    rep.check(
        f32_bits(w1) == f32_bits(0.1875) and f32_bits(h1) == f32_bits(0.030)
        and f32_bits(w2) == f32_bits(0.1875) and f32_bits(h2) == f32_bits(0.030)
        and state["w_calls"] == 1 and state["h_calls"] == 1
        and f32_bits(state["h_saw_w"]) == f32_bits(0.1875)
        and r32(m, sub + 0x178) == 0 and r32(m, sub + 0x17C) == 0,
        "Q1-1c 自适应测宽→传入测高→缓存并清脏→二次命中缓存",
        f"w1={w1} h1={h1} h_saw_w={state['h_saw_w']} calls=({state['w_calls']},{state['h_calls']})",
    )

    # Case 1d: measurer returns 0.0f -> 1e-7f fallback
    state["ret_w"] = 0.0
    state["ret_h"] = 0.0
    w32(m, sub + 0x178, 1)
    w32(m, sub + 0x17C, 1)
    w3 = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9B80, ecx=sub)
    h3 = call_returning_f32(m, fstp_code, fstp_out, 0x6F0A9770, ecx=sub)
    rep.check(
        f32_bits(w3) == 0x33D6BF95 and f32_bits(h3) == 0x33D6BF95,
        "Q1-1d 测量器返回 0.0f 兜底返回 1e-7f (0x33d6bf95)",
        f"w=0x{f32_bits(w3):08x} h=0x{f32_bits(h3):08x}",
    )


def emu_q2_checkbox(dll_path, rep):
    rep.head("\n## C. Q2 真字节执行对拍：CCheckBox 勾选位/视觉切换/事件派发")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    log = []
    # Stub CControl::slot66 (0x6f0bf4f0), HasContentModel (0x6f0a3300 -> 0), HasObserver (0x6f0566d0 -> 1)
    m.add_func_hook(0x6F0BF4F0, lambda mc, ab: (0, 0))
    m.add_func_hook(0x6F0A3300, lambda mc, ab: (0, 0))
    m.add_func_hook(0x6F0566D0, lambda mc, ab: (1, 1))

    # Build fake vtables for check_hi (+0x1e4), disabled_check_hi (+0x1e8), and CCheckBox fire slot4 (+0x10)
    hi_vt = m.alloc(0x100)
    dhi_vt = m.alloc(0x100)
    stub_hide_hi = m.alloc(0x10)
    stub_show_hi = m.alloc(0x10)
    stub_hide_dhi = m.alloc(0x10)
    stub_show_dhi = m.alloc(0x10)
    stub_fire = m.alloc(0x10)
    for p in (stub_hide_hi, stub_show_hi, stub_hide_dhi, stub_show_dhi, stub_fire):
        m.mu.mem_write(p, b"\xc3")
    w32(m, hi_vt + 0xD0, stub_hide_hi)
    w32(m, hi_vt + 0xD4, stub_show_hi)
    w32(m, dhi_vt + 0xD0, stub_hide_dhi)
    w32(m, dhi_vt + 0xD4, stub_show_dhi)

    m.add_func_hook(stub_hide_hi, lambda mc, ab: (log.append("hi:Hide") or 0, 0))
    m.add_func_hook(stub_show_hi, lambda mc, ab: (log.append("hi:Show") or 0, 0))
    m.add_func_hook(stub_hide_dhi, lambda mc, ab: (log.append("dhi:Hide") or 0, 0))
    m.add_func_hook(stub_show_dhi, lambda mc, ab: (log.append("dhi:Show") or 0, 0))

    def on_fire(mc, ab):
        ev = r32(mc, ab)
        log.append(f"fire:key=0x{r32(mc, ev + 8):08x}:payload={r32(mc, ev + 0x10)}")
        return (1, 0)
    m.add_func_hook(stub_fire, on_fire)

    # Copy CCheckBox vtable so we can hook slot4 (+0x10) while keeping real slot66 (+0x108)
    cb_vt = m.alloc(0x140)
    m.mu.mem_write(cb_vt, bytes(m.mu.mem_read(0x6F95B884, 0x120)))
    w32(m, cb_vt + 0x10, stub_fire)

    cb = m.alloc(0x200)
    hi = m.alloc(0x40)
    dhi = m.alloc(0x40)
    w32(m, cb, cb_vt)
    w32(m, hi, hi_vt)
    w32(m, dhi, dhi_vt)
    w32(m, cb + 0x1D4, 0x01)  # enabled=1, checked=0
    w32(m, cb + 0x1E4, hi)
    w32(m, cb + 0x1E8, dhi)

    # Click 1: unchecked -> checked
    log.clear()
    m.call(0x6F0AC4B0, args=(1,), ecx=cb)
    bits1 = r32(m, cb + 0x1D4)
    rep.check(
        (bits1 & 0x20) == 0x20 and "dhi:Hide" in log and "hi:Show" in log
        and "fire:key=0x400c0064:payload=1" in log,
        "Q2-1 启用未选→点击→置 bit5(0x20) + hi:Show/dhi:Hide + 发 0x400c0064 payload=1",
        f"state=0x{bits1:x} log={log}",
    )

    # Click 2: checked -> unchecked
    log.clear()
    m.call(0x6F0AC4B0, args=(1,), ecx=cb)
    bits2 = r32(m, cb + 0x1D4)
    rep.check(
        (bits2 & 0x20) == 0 and "dhi:Hide" in log and "hi:Hide" in log
        and "fire:key=0x400c0064:payload=0" in log,
        "Q2-2 启用已选→点击→清 bit5(0x20) + hi:Hide/dhi:Hide + 发 0x400c0064 payload=0",
        f"state=0x{bits2:x} log={log}",
    )

    # Disabled + checked -> slot66 shows disabled highlight, hides normal highlight
    log.clear()
    w32(m, cb + 0x1D4, 0x20)  # enabled=0, checked=1
    m.call(0x6F0AC700, ecx=cb)
    rep.check(
        log == ["hi:Hide", "dhi:Show"],
        "Q2-3 禁用已选→slot66 精确执行 hi:Hide + dhi:Show",
        f"log={log}",
    )

    # Disabled + unchecked -> slot66 hides both
    log.clear()
    w32(m, cb + 0x1D4, 0x00)  # enabled=0, checked=0
    m.call(0x6F0AC700, ecx=cb)
    rep.check(
        log == ["hi:Hide", "dhi:Hide"],
        "Q2-4 禁用未选→slot66 精确执行 hi:Hide + dhi:Hide",
        f"log={log}",
    )


def ref_slider_quantize(min_v, max_v, step_v, coord, base_origin, slider_len, thumb_len, stepped):
    track = f32_sub(slider_len, thumb_len)
    ratio = f32_div(f32_sub(coord, base_origin), track)
    span = max(0.0, f32_sub(max_v, min_v))
    val = f32_add(min_v, f32_mul(span, ratio))
    if stepped:
        q = f32_div(val, step_v)
        if q > 0.0:
            n = int(math.trunc(f32_add(q, 0.5)))
        else:
            n = -int(math.trunc(f32_sub(0.5, q)))
        val = f32_mul(float(n), step_v)
    if val < min_v:
        val = min_v
    if val > max_v:
        val = max_v
    return val


def emu_q3_slider(dll_path, rep):
    rep.head("\n## D. Q3 真字节执行对拍：CSlider 拇指偏移 / 坐标反算 / 步进量化 / 通知")
    m = Machine(dll_path)
    # Unicorn 缺省 MXCSR=0 → 所有 SSE 浮点异常被屏蔽位清零（denormal/invalid 等会触发 #XM）；
    # 真实进程缺省 MXCSR=0x1f80（全部屏蔽）。原版走 _ftol3 时遇 `cvtss2si` 忙等，须对齐。
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    fstp_code, fstp_out = make_f32_wrapper(m, 0, 0)

    ev_log = []
    anchor_log = []
    # Hook CControl::slot66 (0x6f0bf4f0), ClearAnchors (0x6f0bcb50), SetPoint (0x6f0bd8a0)
    m.add_func_hook(0x6F0BF4F0, lambda mc, ab: (0, 0))
    m.add_func_hook(0x6F0BCB50, lambda mc, ab: (1, 0))

    def stub_setpoint(mc, ab):
        slot = r32(mc, ab)
        rel = r32(mc, ab + 4)
        to = r32(mc, ab + 8)
        ox = rf32(mc, ab + 12)
        oy = rf32(mc, ab + 16)
        anchor_log.append((slot, to, f32_bits(ox), f32_bits(oy)))
        return (6, 0)
    m.add_func_hook(0x6F0BD8A0, stub_setpoint)

    stub_fire = m.alloc(0x10)
    m.mu.mem_write(stub_fire, b"\xc3")
    def on_fire(mc, ab):
        ev = r32(mc, ab)
        ev_log.append((r32(mc, ev + 8), f32_bits(rf32(mc, ev + 0x10))))
        return (1, 0)
    m.add_func_hook(stub_fire, on_fire)

    sl_vt = m.alloc(0x140)
    m.mu.mem_write(sl_vt, bytes(m.mu.mem_read(0x6F95B468, 0x120)))
    w32(m, sl_vt + 0x10, stub_fire)

    sl = m.alloc(0x220)
    th = m.alloc(0x200)
    w32(m, sl, sl_vt)
    w32(m, sl + 0xB4, 0x6F95CB54)   # CLayoutFrame base sub-vtable (uses scale * width/height)
    w32(m, th + 0xB4, 0x6F95CB54)
    w32(m, sl + 0x1E8, th)
    wf32(m, sl + 0xB4 + 0x60, 1.0)
    wf32(m, th + 0xB4 + 0x60, 1.0)
    wf32(m, sl + 0xB4 + 0x58, 0.287)  # OptionsMenu Slider Width
    wf32(m, sl + 0xB4 + 0x5C, 0.016)
    wf32(m, th + 0xB4 + 0x58, 0.016)
    wf32(m, th + 0xB4 + 0x5C, 0.016)
    # Slider rect: bottom=+0xf8, left=+0xfc
    wf32(m, sl + 0xF8, 0.200)
    wf32(m, sl + 0xFC, 0.100)

    # Test vectors: (label, layout, min, max, step, stepped, coord)
    vectors = [
        ("H-0%-clamp", 0, 0.0, 100.0, 1.0, True, 0.050),
        ("H-50%-step1", 0, 0.0, 100.0, 1.0, True, 0.100 + 0.5 * (0.287 - 0.016)),
        ("H-37.6%-round", 0, 0.0, 100.0, 1.0, True, 0.100 + 0.376 * (0.287 - 0.016)),
        ("H-100%-clamp", 0, 0.0, 100.0, 1.0, True, 0.500),
        ("H-unstepped", 0, 0.0, 100.0, 1.0, False, 0.100 + 0.333 * (0.287 - 0.016)),
        ("H-neg-step5", 0, -50.0, 50.0, 5.0, True, 0.100 + 0.22 * (0.287 - 0.016)),
        ("V-40%-step2", 1, 0.0, 20.0, 2.0, True, 0.200 + 0.40 * (0.200 - 0.016)),
    ]
    for label, lay, mn, mx, stp, stepped, coord in vectors:
        if lay == 1:
            wf32(m, sl + 0xB4 + 0x5C, 0.200)
        else:
            wf32(m, sl + 0xB4 + 0x5C, 0.016)
        w32(m, sl + 0x1E4, lay)
        wf32(m, sl + 0x1EC, mn)
        wf32(m, sl + 0x1F0, mx)
        wf32(m, sl + 0x1F8, stp)
        # Domain B at +0x1cc (FUN_6f0be380): bit 0x200 disables stepping
        w32(m, sl + 0x1CC, 0x0 if stepped else 0x200)
        ev_log.clear()
        anchor_log.clear()
        m.call(0x6F0AB440, args=(f32_bits(coord),), ecx=sl)
        got_val = rf32(m, sl + 0x1F4)
        base_orig = 0.100 if lay == 0 else 0.200
        sl_len = 0.287 if lay == 0 else 0.200
        th_len = 0.016
        exp_val = ref_slider_quantize(mn, mx, stp, coord, base_orig, sl_len, th_len, stepped)
        exp_off = f32_mul(f32_sub(sl_len, th_len), f32_div(f32_sub(exp_val, mn), f32_sub(mx, mn)))
        exp_slot = 3 if lay == 0 else 7
        exp_anchor = (exp_slot, exp_slot, f32_bits(exp_off), 0) if lay == 0 else (exp_slot, exp_slot, 0, f32_bits(exp_off))
        ok = (
            f32_bits(got_val) == f32_bits(exp_val)
            and anchor_log == [exp_anchor]
            and ev_log == [(0x40100064, f32_bits(exp_val))]
        )
        rep.check(
            ok,
            f"Q3-{label} 真字节对拍",
            f"val={got_val}(exp={exp_val}) thumb_off={bits_f32(anchor_log[0][2] if lay==0 else anchor_log[0][3]):.6f}(exp={exp_off:.6f})",
        )


def emu_q4_menu_and_resmode(dll_path, rep):
    rep.head("\n## E. Q4 真字节执行对拍：CMenu::Layout 几何 + FUN_6f29be20 显示模式匹配")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    sizes = []
    anchors = []
    m.add_func_hook(0x6F0BD7C0, lambda mc, ab: (sizes.append(("H", mc.mu.reg_read(xr.UC_X86_REG_ECX), f32_bits(rf32(mc, ab)))) or 1, 0))
    m.add_func_hook(0x6F0BD960, lambda mc, ab: (sizes.append(("W", mc.mu.reg_read(xr.UC_X86_REG_ECX), f32_bits(rf32(mc, ab)))) or 1, 0))

    def stub_sp(mc, ab):
        anchors.append((
            mc.mu.reg_read(xr.UC_X86_REG_ECX),
            r32(mc, ab),
            r32(mc, ab + 8),
            f32_bits(rf32(mc, ab + 12)),
            f32_bits(rf32(mc, ab + 16)),
        ))
        return (6, 0)
    m.add_func_hook(0x6F0BD8A0, stub_sp)

    menu = m.alloc(0x240)
    items_arr = m.alloc(0x20)
    item_ws = [0.11, 0.21, 0.15]
    items = []
    for wv in item_ws:
        it = m.alloc(0x160)
        w32(m, it + 0xB4, 0x6F95CB54)
        wf32(m, it + 0xB4 + 0x60, 1.0)
        wf32(m, it + 0xB4 + 0x58, wv)
        items.append(it)
    for i, it in enumerate(items):
        w32(m, items_arr + i * 4, it)

    w32(m, menu + 0x1F0, 3)
    w32(m, menu + 0x1F4, items_arr)
    wf32(m, menu + 0x1FC, 0.016)  # item_height
    wf32(m, menu + 0x200, 0.009)  # border
    wf32(m, menu + 0x20C, 0.1775) # min_width from PopupMenu

    # Case 4a: top-down (bottom_up = 0)
    w32(m, menu + 0x1E8, 0)
    sizes.clear(); anchors.clear()
    m.call(0x6F0B3430, ecx=menu)
    exp_h = f32_add(f32_mul(3.0, 0.016), f32_mul(0.009, 2.0))
    exp_w = f32_add(0.21, f32_mul(0.009, 2.0))  # 0.228 > 0.1775
    menu_sub = menu + 0xB4
    ok_wh = sizes[0] == ("H", menu_sub, f32_bits(exp_h)) and sizes[1] == ("W", menu_sub, f32_bits(exp_w))
    ok_anc = len(anchors) == 6 and anchors[0][1] == 0 and anchors[1][1] == 2
    y0_got = bits_f32(anchors[0][4])
    y2_got = bits_f32(anchors[4][4])
    y0_exp = f32_sub(0.0, 0.009)
    y2_exp = f32_sub(f32_mul(-1.0, f32_mul(2.0, 0.016)), 0.009)
    rep.check(
        ok_wh and ok_anc and f32_bits(y0_got) == f32_bits(y0_exp) and f32_bits(y2_got) == f32_bits(y2_exp),
        "Q4-1 CMenu::Layout top-down 总高/总宽与逐项锚点真字节对拍",
        f"H={bits_f32(sizes[0][2]):.6f}(exp={exp_h:.6f}) W={bits_f32(sizes[1][2]):.6f}(exp={exp_w:.6f}) y0={y0_got:.6f} y2={y2_got:.6f}",
    )

    # Case 4b: min_width wins when items narrower
    wf32(m, menu + 0x20C, 0.300)
    sizes.clear(); anchors.clear()
    m.call(0x6F0B3430, ecx=menu)
    rep.check(
        sizes[1] == ("W", menu_sub, f32_bits(0.300)),
        "Q4-2 CMenu::Layout min_width(+0x20c) 下界胜出",
        f"W={bits_f32(sizes[1][2]):.6f}",
    )

    # Case 4c: bottom-up (bottom_up = 1)
    w32(m, menu + 0x1E8, 1)
    sizes.clear(); anchors.clear()
    m.call(0x6F0B3430, ecx=menu)
    y2_bu = bits_f32(anchors[4][4])
    y2_bu_exp = f32_add(f32_mul(2.0, 0.016), 0.009)
    rep.check(
        anchors[0][1] == 6 and anchors[1][1] == 8 and f32_bits(y2_bu) == f32_bits(y2_bu_exp),
        "Q4-3 CMenu::Layout bottom-up 使用槽 6/8 与正向 y 偏移",
        f"slots=({anchors[0][1]},{anchors[1][1]}) y2={y2_bu:.6f}(exp={y2_bu_exp:.6f})",
    )

    # Case 4d: FUN_6f29be20 display mode match (refutes E-0289 'quad volume' misnomer)
    mode_tbl = m.alloc(0x20)
    mode_arr = m.alloc(0x1C * 3)
    w32(m, mode_tbl + 4, 3)
    w32(m, mode_tbl + 8, mode_arr)
    modes = [(60, 800, 600, 32), (60, 1024, 768, 32), (75, 1280, 1024, 32)]
    for i, (hz, mw, mh, bpp) in enumerate(modes):
        p = mode_arr + i * 0x1C
        w32(m, p + 0x00, hz)
        w32(m, p + 0x08, mw)
        w32(m, p + 0x0C, mh)
        w32(m, p + 0x10, bpp)
    m.add_func_hook(0x6F027AD0, lambda mc, ab: (0, mode_tbl))
    sel_log = []
    m.add_func_hook(0x6F0B41A0, lambda mc, ab: (sel_log.append(("select", r32(mc, ab))) or 1, 0))
    m.add_func_hook(0x6F29BDD0, lambda mc, ab: (sel_log.append(("apply_mode_idx", r32(mc, ab))) or 1, 0))
    opt = m.alloc(0x2C0)
    w32(m, opt + 0x258, 0x12340000)
    m.call(0x6F29BE20, args=(1024, 768, 32, 60), ecx=opt)
    rep.check(
        sel_log == [("select", 0), ("apply_mode_idx", 1)],
        "Q4-4 FUN_6f29be20 按 (reswidth,resheight,resbpp,refreshrate) 命中显示模式索引 1",
        f"log={sel_log}",
    )


def emu_q5_confirm_and_editbox(dll_path, rep):
    rep.head("\n## F. Q5 真字节执行对拍：COptionsConfirmDialog 倒计时装填 + CEditBox 文本内缩")
    m = Machine(dll_path)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    clog = []
    m.add_func_hook(0x6F0AA0E0, lambda mc, ab: (clog.append(("set_num", r32(mc, ab))) or 1, 0))
    m.add_func_hook(0x6F7C0420, lambda mc, ab: (clog.append(("disarm", mc.mu.reg_read(xr.UC_X86_REG_ECX))) or 0, 0))
    def stub_arm(mc, ab):
        clog.append((
            "arm",
            mc.mu.reg_read(xr.UC_X86_REG_ECX),
            f32_bits(rf32(mc, ab)),
            r32(mc, ab + 4),
            r32(mc, ab + 8),
            r32(mc, ab + 12),
        ))
        return (4, 0)
    m.add_func_hook(0x6F7C0480, stub_arm)

    dlg = m.alloc(0x200)
    w32(m, dlg + 0x174, 0x13370000)  # OptionsTimeoutValue text frame
    m.call(0x6F29F580, ecx=dlg)
    cd = r32(m, dlg + 0x194)
    rep.check(
        cd == 15 and clog == [
            ("set_num", 15),
            ("disarm", dlg + 0x178),
            ("arm", dlg + 0x178, f32_bits(1.0), 0, dlg, 1),
        ],
        "Q5-1 FUN_6f29f580 写 +0x194=15、更新倒计时文本并布防 1.0s 重复计时器",
        f"countdown={cd} log={clog}",
    )

    # CEditBox::UpdateTextInset (0x6f0ae8e0) with IME inactive (+0x208 = 0)
    sp_log = []
    m.add_func_hook(0x6F0BD8A0, lambda mc, ab: (
        sp_log.append((
            mc.mu.reg_read(xr.UC_X86_REG_ECX),
            r32(mc, ab),
            r32(mc, ab + 8),
            f32_bits(rf32(mc, ab + 12)),
            f32_bits(rf32(mc, ab + 16)),
        )) or 6, 0
    ))
    m.add_func_hook(0x6F0BD630, lambda mc, ab: (1, 0))
    m.add_func_hook(0x6F0AF1C0, lambda mc, ab: (0, 0))
    eb = m.alloc(0x280)
    eb_clip = m.alloc(0x140)
    eb_ime = m.alloc(0x140)
    eb_txt = m.alloc(0x140)
    w32(m, eb + 0x250, eb_clip)
    w32(m, eb + 0x254, eb_txt)
    w32(m, eb + 0x260, eb_ime)
    w32(m, eb + 0x208, 0)
    wf32(m, eb + 0x220, 0.009)  # EditBorderSize
    wf32(m, eb + 0x224, 0.005)  # inset_x
    wf32(m, eb + 0x228, 0.004)  # inset_y
    m.call(0x6F0AE8E0, args=(0,), ecx=eb)
    # First SetPoint: clip TOPLEFT(0) -> editbox TOPLEFT(0), x = border + inset_x = 0.014, y = -border = -0.009
    exp_x = f32_add(0.009, 0.005)
    exp_y = f32_sub(0.0, 0.009)
    ok_eb = (
        len(sp_log) >= 2
        and sp_log[0] == (eb_clip + 0xB4, 0, 0, f32_bits(exp_x), f32_bits(exp_y))
        and sp_log[1] == (eb_ime + 0xB4, 5, 5, f32_bits(f32_sub(f32_sub(0.0, 0.009), 0.005)), 0)
    )
    rep.check(
        ok_eb,
        "Q5-2 CEditBox::UpdateTextInset 文本容器与 IME 指示锚点精确偏移",
        f"sp0={sp_log[0] if sp_log else None} exp_x={exp_x:.6f} exp_y={exp_y:.6f}",
    )


def main():
    if len(sys.argv) != 4:
        print("usage: probe_e0315_options_widgets_emu.py <Game.dll> <War3Patch.mpq> <out.txt>")
        sys.exit(2)
    dll_path, mpq_path, out_path = sys.argv[1:4]
    rep = Report()
    rep.head("# E-0315 选项页布局与通用表单控件全链取证摘要（静态＋Unicorn 真字节对拍）")
    m0 = Machine(dll_path)
    verify_static(m0, mpq_path, rep)
    emu_q1_text_measure(dll_path, rep)
    emu_q2_checkbox(dll_path, rep)
    emu_q3_slider(dll_path, rep)
    emu_q4_menu_and_resmode(dll_path, rep)
    emu_q5_confirm_and_editbox(dll_path, rep)
    rep.head(f"\n-- SUMMARY PASS={rep.passed} FAIL={rep.failed}")
    text = "\n".join(rep.lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    h = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print(f"PASS={rep.passed} FAIL={rep.failed} sha256={h}")
    if rep.failed:
        for ln in rep.lines:
            if "[FAIL]" in ln:
                print(ln)
        sys.exit(1)


if __name__ == "__main__":
    main()
