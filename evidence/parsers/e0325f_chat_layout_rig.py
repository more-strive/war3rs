# e0325f_chat_layout_rig.py v1 -- CHAT-LAYOUT-EV2 执行台装配（E-0325 增补四；2026-12-09）。
#   x86-32 执行台（uc_emu32）上以真字节构造 CTextArea 及其行框：CScreenFrame 根帧真 ctor＋尺度 1.0 传播＋
#   CTextArea 真 ctor（FUN_6f0b56e0）＋真 apply[24]（FUN_6f094840；基座两 apply 与滚动条定义施加以替身代行）
#   ＋真 SetWidth/SetHeight/SetPoint（FUN_6f0bd960/6f0bd7c0/6f0bd8a0）＋真拉取式求值（布局槽1 FUN_6f0bd240）
#   ＋真行构建（FUN_6f0b5c90）。基础设施复用 probe_e0334（Storm 导入族、缺省字体槽、f32 小工具）。
#   只读盘面 Game.dll、零启动 War3.exe、确定性输出（摘要不含地址）。
# 替身（全部在探针摘要 stubs 段登记）：Storm #401/#403 分配器；#405＝C 串重分配；#501＝SStrCopy 截断拷贝；
#   #503＝有界拼接；#506＝strlen；#507＝strdup；#578＝cdecl snprintf；CRT memset/memcpy/strtol；atexit；
#   帧子链节点池静态初始化 thunk 真字节复放；失效环静态初始化桩 0x6f002e00 真字节复放（atexit 替身）。
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import probe_e0334_menu_text_fonts_emu as base  # noqa: E402
from probe_e0334_menu_text_fonts_emu import bits, f32, r32, rf32, w32, wf32  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

VA_RING_INIT = 0x6F002E00
RING_HEAD = 0x6FB6641C
RING_HEAD_PREV = 0x6FB66420
RING_DELTA = 0x6FB66418
IAT = {0x6F120628: "#401", 0x6F1205CE: "#403", 0x6F12062E: "#405", 0x6F120634: "#501", 0x6F120688: "#507",
       0x6F12070C: "#508", 0x6F1206E2: "#506", 0x6F1205D4: "#578", 0x6F12063A: "#503"}


def boot(dll_path, with_fonts=True):
    """装配执行台：Storm 导入族替身＋节点池 thunk＋失效环初始化桩真字节；不产检查行。"""
    m = base.new_machine(dll_path)
    base.install_storm(m)
    m.add_func_hook(0x6F77121F, lambda mc, ab: (0, 0))
    for pool, thunk, elem, cap in base.POOL_THUNKS:
        m.call(thunk)
    m.call(VA_RING_INIT)
    m.call(0x6F002F30)  # 布局哨兵静态初始化桩：DAT_6fbba120←DAT_6fb66530（文件值 0x7f800000＝+inf）
    if with_fonts:
        base.init_default_fonts(m)
    m.add_func_hook(0x6F771AB4, base.ret0(5))
    return m


def storm_key(m, iat):
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}
    key = names[struct.unpack_from("<I", bytes(m.mu.mem_read(iat, 6)), 2)[0]]
    assert key[1] == IAT[iat], (hex(iat), key)
    return key


def install_chat_stubs(m):
    """聊天串路径导入：#578 cdecl snprintf（%s/%d/%c/%%）、#503 有界拼接、#405 C 串重分配、#501 SStrCopy。"""

    def snprintf(mc, ab):
        dst, cap, fmt = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        f = base.cstr(mc, fmt)
        out, ai, i = "", ab + 12, 0
        while i < len(f):
            c = f[i]
            if c == "%" and i + 1 < len(f):
                n = f[i + 1]
                if n == "s":
                    out += base.cstr(mc, r32(mc, ai)) or ""
                    ai += 4
                elif n == "d":
                    v = r32(mc, ai)
                    out += str(v - (1 << 32) if v & 0x80000000 else v)
                    ai += 4
                elif n == "c":
                    out += chr(r32(mc, ai) & 0xFF)
                    ai += 4
                elif n == "%":
                    out += "%"
                i += 2
                continue
            out += c
            i += 1
        data = out.encode("latin1")[: max(cap - 1, 0)]
        mc.mu.mem_write(dst, data + bytes(1))
        return 0, len(out)
    m.set_import(storm_key(m, 0x6F1205D4), snprintf)

    def strcat(mc, ab):
        dst, src, n = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        s = ((base.cstr(mc, dst) or "") + (base.cstr(mc, src) or "")).encode("latin1")[: max(n - 1, 0)]
        mc.mu.mem_write(dst, s + bytes(1))
        return 3, dst
    m.set_import(storm_key(m, 0x6F12063A), strcat)

    def realloc(mc, ab):
        old, size = r32(mc, ab), r32(mc, ab + 4)
        new = mc.alloc(size) if size else 0
        if old and new:
            n = min(len(base.cstr(mc, old) or "") + 1, size)
            mc.mu.mem_write(new, bytes(mc.mu.mem_read(old, n)))
        return 5, new
    m.set_import(storm_key(m, 0x6F12062E), realloc)

    def sstrcopy(mc, ab):
        dst, src, cap = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        s = (base.cstr(mc, src) or "").encode("latin1")[: max(cap - 1, 0)]
        mc.mu.mem_write(dst, s + bytes(1))
        return 3, dst
    m.set_import(storm_key(m, 0x6F120634), sstrcopy)


def new_root(m):
    """CScreenFrame 根帧真 ctor（FUN_6f0c9bf0）＋尺度 1.0 经布局槽5 传播＋根矩形 {c0=−0.6, c1=0, c2=0, c3=0.8} 有效。"""
    parent = m.alloc(0x400)
    m.mu.mem_write(parent, bytes(0x400))
    m.call(0x6F0C9BF0, ecx=parent)
    m.call(r32(m, r32(m, parent + 0xB4) + 0x14), args=(bits(f32(1.0)),), ecx=parent + 0xB4)
    play = parent + 0xB4
    wf32(m, play + 0x44, f32(-0.6))
    wf32(m, play + 0x48, f32(0.0))
    wf32(m, play + 0x4C, f32(0.0))
    wf32(m, play + 0x50, f32(0.8))
    w32(m, play + 0x54, 1)
    return parent


def eval_layout(m, lay):
    """拉取式求值：布局槽1（经虚表；CTextArea 布局表为覆写体 FUN_6f0b6050，行框为基体 FUN_6f0bd240）。"""
    return m.call(r32(m, r32(m, lay) + 4), ecx=lay)[0]


def rect(m, lay):
    return [rf32(m, lay + o) for o in (0x44, 0x48, 0x4C, 0x50)]


def build_textarea(m, parent, W=0.461875, H=0.094375, LH=0.01, LG=0.0015, INS=0.0, MAXL=128, sbw=0.03,
                   x=0.014375, y=-0.453125, mask=0x0F, sb_name=0):
    """真 ctor → 真 SetWidth/SetHeight/SetPoint → 拉取求值 → 真 apply[24]（合成定义记录）→ 滚动条宽经真 SetWidth。"""
    ta = m.alloc(0x240)
    m.mu.mem_write(ta, bytes(0x240))
    m.call(0x6F0B56E0, args=(parent, 0, 0), ecx=ta)
    m.call(0x6F0BD960, args=(bits(f32(W)),), ecx=ta + 0xB4)
    m.call(0x6F0BD7C0, args=(bits(f32(H)),), ecx=ta + 0xB4)
    m.call(0x6F0BD8A0, args=(0, parent + 0xB4, 0, bits(f32(x)), bits(f32(y)), 1), ecx=ta + 0xB4)
    eval_layout(m, ta + 0xB4)
    d = m.alloc(0x200)
    m.mu.mem_write(d, bytes(0x200))
    w32(m, d + 0x19C, sb_name)
    w32(m, d + 0x1A0, bits(f32(LH)), bits(f32(LG)), bits(f32(INS)), MAXL)
    w32(m, d + 0x1B0, mask)
    m.call(0x6F094840, args=(0, 0, 0), ecx=d, edx=ta)
    sw = r32(m, ta + 0x20C)
    m.call(0x6F0BD960, args=(bits(f32(sbw)),), ecx=sw + 0xB4)
    return ta


def ring_layouts(m):
    """自环头 0x6fb6641c 沿 next 行至环头/零：返回环节点所属布局地址（节点＝布局+0x30）列表。"""
    out, n, guard = [], r32(m, RING_HEAD), 0
    while n not in (0, RING_HEAD) and guard < 4096:
        out.append(n - r32(m, RING_DELTA))
        n = r32(m, n)
        guard += 1
    return out


def model_rows(rect, LH, LG, INS, sbw, n_max=64):
    """行框几何参考模型（f32 同序；输入 rect＝文本区已求值矩形 {c0,c1,c2,c3}，即行构建体经 GetRect 读到的四分量）。
    内高 inner_h＝(c2−c0)−2·内缩；行数 n＝floor(内高÷步长)；行宽 tw＝(c3−c1)−滚动条宽−2·内缩−0.0165；
    锚：c1＝矩形左＋内缩、c2＝矩形上−(内缩+i·步长)；对侧边走求解器推导（执行台实测定式，x87 扩展精度算、压栈/落盘处舍入）：
    中值＝f32(c2−行高/2)、c0＝f32(2·中值−c2)（FUN_6f0bc840→bca40→bd980→bda10）；c3 镜像（中值＝f32(c1+行宽/2)）。"""
    two = f32(2.0)
    half = 0.5  # ×0.5 在二进制浮点恒精确
    W = f32(rect[3] - rect[1])
    inner_h = f32(f32(rect[2] - rect[0]) - f32(INS * two))
    step = f32(LG + LH)
    v = f32(inner_h / step)
    n = int(v) if v >= 0 else -int(f32(f32(0.99999) - v))
    if n < 0 or n > n_max:
        return n, None, None, inner_h
    tw = f32(f32(f32(W - sbw) - f32(INS * two)) - f32(0.0165))
    rows = []
    for i in range(n):
        yoff = f32(-(INS + f32(step * f32(float(i)))))
        c1 = f32(rect[1] + INS)
        c2 = f32(rect[2] + yoff)
        c0 = f32(2.0 * f32(c2 - LH * half) - c2)
        c3 = f32(2.0 * f32(c1 + tw * half) - c1)
        rows.append([c0, c1, c2, c3])
    return n, tw, rows, inner_h
