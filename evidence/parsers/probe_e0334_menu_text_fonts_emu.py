# probe_e0334_menu_text_fonts_emu.py v1 -- 菜单文字面证据洞（M-TEXT-EV，纯取证）：编辑框文字帧字体/对齐/色、展开菜单项帧、
#   字体父链缺省档、逐码点适配内环。静态字节校验 + Unicorn 真字节执行台对拍（零桥、零启动 War3.exe、确定性输出）。
#   一切式子由 uc_emu32 执行盘面 Game.dll 真实字节重新导出并与本件手写模型对拍；被替换的叶子体在摘要「替身清单」点名。
# 覆盖：
#   A: 目标身份、vtable/RTTI、属性名表、常量
#   A2: FDF 语料（两档有效源 War3Patch.mpq／War3xLocal.mpq，档 sha256 对 E-0130 基线；扇区压缩 zlib／PKWARE explode）：编辑框族帧、
#       编辑框文字模板、EditTextFrame 解析普查、弹出菜单模板、MenuItem 第二值普查；尾段＝负结论第二通道（子串直数）
#   B: Q1 CEditBox ctor FUN_6f0ae290 全链真字节：内建帧类/父指针/旗标/对齐/色终态＋SetPoint 站＋槽66 测宽实参＋第 4 栈参＝初始文本
#   B-s: Q1 负结论通道一（字节级，不经执行台）：ctor 真体域 [0x6f0ae290,0x6f0ae858) Capstone 调用站普查——直调全集／间接 7 站＝槽52 隐藏／
#       零字体写方与零 +0x30/+0x34 操作数／写站→帧槽→实参／内联分配站／尾段字节／深度 1 体扫描／写体自身字节面／全 .text 取针追踪
#   C: Q1 写方：EditTextHeight→FUN_6f0b0500、EDITBOX apply[10] FUN_6f0937d0、FUN_6f0b0350（字体柄）、EditTextFrame 通道、编辑框自身 FrameFont
#   D: Q3 字体父链 FUN_6f0999d0/6f0999b0 四分支＋缺省档槽初始化 FUN_6f175e20/6f175da0＋CTextButtonFrame ctor FUN_6f0b2010
#   D-s: Q3 b 负结论通道一（字节级）：CTextButtonFrame ctor 真体域 +0xc 写站普查（唯一写站作用于内帧；基 ctor 体零写）
#   E: Q2 CMenu 项帧 CListBoxItem：ctor/AddItem/InsertItem 终态＋FUN_6f0b3740/6f0b3790＋apply[21] FUN_6f0945a0＋颜色属性解析序
#   F: Q4 逐码点适配内环 FUN_6f0db5c0（预算/累计/首超/CJK/换行/色码/斜体/FIXEDSIZE/字距）＋步进项 FUN_6f0d76d0/6f0d7870
#      ＋旗标重映射 FUN_6f17e9c0＋包装体 FUN_6f17fa90/6f0cefa0/6f0cf0a0/6f17fb90 实参变换
#   G: Q5 标题帧 JustV=1 静态字节（只登记不扩证）
# 依赖：unicorn（经 uc_emu32 自举）＋capstone（系统 site-packages；缺失时自动加 <仓库>/.local/pylib）。
# 用法：
#   python -I evidence/parsers/probe_e0334_menu_text_fonts_emu.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]
#   两档须为 E-0130 基线件（testdata/WarcraftIIIFrozenThrone/ 下同目录四档），sha256 不符即红。
#   缺省只打印 PASS/FAIL/sha256；--write 全 PASS 时写 evidence/summaries/e0334-menu-text-fonts-emu.txt；
#   --check 与既有摘要逐字节比对（须用与 --write 相同的 MPQ 实参）。MPQ 缺席时语料节 SKIP。
import hashlib
import math
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from uc_emu32 import EmuError, Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402
try:
    import capstone  # noqa: E402
    from capstone import x86_const as cx  # noqa: E402
except ModuleNotFoundError:  # 与 unicorn 同法：附加包目录
    sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "..", ".local", "pylib")))
    import capstone  # noqa: E402
    from capstone import x86_const as cx  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STD_TEMPLATES = r"UI\FrameDef\Glue\StandardTemplates.fdf"
SUMMARY_OUT = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0334-menu-text-fonts-emu.txt"))
# 帧子链表等全局节点池的静态初始化 thunk（CRT 静态初始化；执行台顶层复放其真实字节，atexit 替身）
POOL_THUNKS = [
    (0x6FBB8770, 0x6F002470, 0x8, 0x400), (0x6FBB8784, 0x6F002430, 0x10, 0x400), (0x6FBB8798, 0x6F002450, 0x10, 0x100),
    (0x6FBB9E38, 0x6F002B50, 0x10, 0x80), (0x6FBBA0D4, 0x6F002DE0, 0x14, 0x100), (0x6FBBA138, 0x6F002F70, 0x14, 0x40),
]
VT = {"CFrame": 0x6F95A760, "CScrollFrame": 0x6F95A9D4, "CHighlightFrame": 0x6F95ADD4, "CTextFrame": 0x6F95B050,
      "CListBoxItem": 0x6F95B9DC, "CEditBox": 0x6F95BCBC, "CTextButtonFrame": 0x6F95BF60, "CMenu": 0x6F95C204}


# ---------------------------------------------------------------- 基础小工具
def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


def r32(m, va):
    return struct.unpack("<I", m.mu.mem_read(va & 0xFFFFFFFF, 4))[0]


def rf32(m, va):
    return struct.unpack("<f", m.mu.mem_read(va & 0xFFFFFFFF, 4))[0]


def w32(m, va, *vals):
    m.mu.mem_write(va & 0xFFFFFFFF, struct.pack("<%dI" % len(vals), *[v & 0xFFFFFFFF for v in vals]))


def wf32(m, va, v):
    m.mu.mem_write(va & 0xFFFFFFFF, struct.pack("<f", v))


def cstr(m, va, cap=512):
    if not va:
        return None
    out = bytearray()
    while len(out) < cap:
        c = m.mu.mem_read((va + len(out)) & 0xFFFFFFFF, 1)[0]
        if c == 0:
            break
        out.append(c)
    return bytes(out).decode("latin-1")


def st0(m):
    """取 x87 ST(0) 为 float32（执行 `fstp dword [scratch]; ret` 小桩）。"""
    code, out = m.alloc(0x20), m.alloc(8)
    m.mu.mem_write(code, b"\xd9\x1d" + struct.pack("<I", out) + b"\xc3")
    m.call(code)
    return rf32(m, out)


def st0_stub(m, va):
    """把返回 float 于 ST(0) 的叶子体（执行台内存镜像内）替换为 `fld dword [slot]; ret`；返回 slot 地址。"""
    slot = m.alloc(8)
    m.mu.mem_write(va, b"\xd9\x05" + struct.pack("<I", slot) + b"\xc3")
    return slot


class Report:
    def __init__(self):
        self.lines, self.passed, self.failed, self.skipped, self.stubs = [], 0, 0, 0, []

    def head(self, s):
        self.lines.append(s)

    def note(self, s):
        self.lines.append("  " + s)

    def check(self, cond, label, detail=""):
        if cond:
            self.passed += 1
            tag = "PASS"
        else:
            self.failed += 1
            tag = "FAIL"
        self.lines.append("  [%s] %s%s" % (tag, label, (" | " + detail) if detail else ""))

    def skip(self, label):
        self.skipped += 1
        self.lines.append("  [SKIP] %s" % label)

    def section(self, title, fn):
        """单节执行（节标题由节内自印；单节故障不掩他节）。"""
        try:
            fn()
        except Exception as ex:
            self.check(False, "节执行异常（%s）" % title, "%s: %s" % (type(ex).__name__, str(ex)[:300]))


# ---------------------------------------------------------------- 执行台装配
def new_machine(dll_path):
    """执行台：0 页承接 SEH 序言的 fs:[0]（uc_emu32 FS 基址 0）；MXCSR/FPCW 对齐真实进程缺省。"""
    m = Machine(dll_path)
    m.mu.mem_map(0, 0x1000)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    return m


def install_storm(m):
    """引擎分配器族替身（Storm 序号导入；调用点未见栈清理 ⇒ 被调方自清）＋ CRT 内存原语（cdecl）。"""
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}

    def slot_key(va):
        if bytes(m.mu.mem_read(va, 2)) != b"\xff\x25":
            raise RuntimeError("0x%08x 不是导入转跳" % va)
        return names.get(r32(m, va + 2))

    k401, k403, k405 = slot_key(0x6F120628), slot_key(0x6F1205CE), slot_key(0x6F12062E)
    k501, k507, k508, k506 = slot_key(0x6F120634), slot_key(0x6F120688), slot_key(0x6F12070C), slot_key(0x6F1206E2)
    assert k401[1] == "#401" and k403[1] == "#403" and k405[1] == "#405", (k401, k403, k405)

    def alloc(mc, ab):
        size = r32(mc, ab)
        return 4, mc.alloc(size) if size else 0

    def smemcpy(mc, ab):
        # 调用点（0x6f0b0486 后紧接 `mov eax,[esi+0x1e4]`）无栈清理 ⇒ 自清 3 栈参；(dst, src, n)
        dst, src, n = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        if n:
            mc.mu.mem_write(dst, bytes(mc.mu.mem_read(src, n)))
        return 3, dst

    def strdup(mc, ab):
        s = cstr(mc, r32(mc, ab)).encode("latin-1")
        p = mc.alloc(len(s) + 1)
        mc.mu.mem_write(p, s + b"\0")
        return 3, p

    def strlen(mc, ab):
        return 1, len(cstr(mc, r32(mc, ab)))

    def strnicmp(mc, ab):
        a, b, n = cstr(mc, r32(mc, ab)) or "", cstr(mc, r32(mc, ab + 4)) or "", r32(mc, ab + 8)
        x, y = a[:n].lower(), b[:n].lower()
        return 3, (x > y) - (x < y)

    def memset(mc, ab):
        dst, c, n = r32(mc, ab), r32(mc, ab + 4) & 0xFF, r32(mc, ab + 8)
        if n:
            mc.mu.mem_write(dst, bytes([c]) * n)
        return 0, dst

    def memcpy(mc, ab):
        dst, src, n = r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8)
        if n:
            mc.mu.mem_write(dst, bytes(mc.mu.mem_read(src, n)))
        return 0, dst

    def strtol(mc, ab):
        s = (cstr(mc, r32(mc, ab)) or "")[:2]
        try:
            return 0, int(s, 16) & 0xFFFFFFFF
        except ValueError:
            return 0, 0

    m.set_import(k401, alloc)
    m.set_import(k403, lambda mc, ab: (4, 0))
    m.set_import(k405, lambda mc, ab: (5, 0))  # 数组再分配（旧指针,字节数,文件,行,旗标,0）：返失败 ⇒ 引擎走 #401 分配＋自拷贝环（容器面，不入证据）
    m.set_import(k501, smemcpy)
    m.set_import(k507, strdup)
    m.set_import(k508, strnicmp)
    m.set_import(k506, strlen)
    for dll, nm, slot, _ in m.imports:
        if not dll.lower().startswith("msvcr"):
            continue
        if nm == "memset":
            m.set_import((dll, nm), memset)
        elif nm in ("memcpy", "memmove"):
            m.set_import((dll, nm), memcpy)
        elif nm == "strtol":
            m.set_import((dll, nm), strtol)


def boot(dll_path, rep):
    """装配执行台并复放节点池静态初始化 thunk 真字节；守卫：任一未初始化池（容量 0）被压入即报错。"""
    m = new_machine(dll_path)
    install_storm(m)
    m.add_func_hook(0x6F77121F, lambda mc, ab: (0, 0))  # atexit（cdecl）
    for pool, thunk, elem, cap in POOL_THUNKS:
        m.call(thunk)
        rep.check(r32(m, pool) == elem and r32(m, pool + 4) == cap, "节点池 0x%08x 经 thunk 0x%08x 初始化" % (pool, thunk),
                  "elem=0x%x cap=0x%x" % (r32(m, pool), r32(m, pool + 4)))

    def guard(mu, address, size, ud):
        pool = mu.reg_read(xr.UC_X86_REG_ECX)
        if r32(m, pool + 4) == 0:
            m.pending_error = EmuError("未初始化节点池 0x%08x 被压入（POOL_THUNKS 清单不全）" % pool)
            mu.emu_stop()

    import unicorn
    m.mu.hook_add(unicorn.UC_HOOK_CODE, guard, begin=0x6F04D150, end=0x6F04D150)
    return m


def ret0(argc):
    return lambda mc, ab: (argc, 0)


def setpoint_logger(m, log):
    def impl(mc, ab):
        log.append((mc.mu.reg_read(xr.UC_X86_REG_ECX), r32(mc, ab), r32(mc, ab + 4), r32(mc, ab + 8),
                    bits(rf32(mc, ab + 12)), bits(rf32(mc, ab + 16)), r32(mc, ab + 20)))
        return 6, 0
    m.add_func_hook(0x6F0BD8A0, impl)


def measure_hook(m, log, width_of=lambda ln: 0.0):
    """替换 FUN_6f17fb90（测宽体；ecx=字体柄、edx=串；栈参 len/h/&w/spacing/flags，ret 0x14=5 栈参）。"""
    def impl(mc, ab):
        edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
        ecx = mc.mu.reg_read(xr.UC_X86_REG_ECX)
        ln, h, outp, spacing, flags = r32(mc, ab), rf32(mc, ab + 4), r32(mc, ab + 8), rf32(mc, ab + 12), r32(mc, ab + 16)
        wf32(mc, outp, width_of(ln))
        log.append((ecx, ln, bits(h), bits(spacing), flags))
        return 5, 0
    m.add_func_hook(0x6F17FB90, impl)


def new_parent(m):
    parent = m.alloc(0x180)
    m.call(0x6F097050, args=(0, 0, 0), ecx=parent)
    return parent


def init_default_fonts(m, langid=0, has_config=True, log=None):
    """复放缺省档槽字体静态初始化 FUN_6f175e20（CRT 静态初始化对象；调用方未取证，此处直接调用）。
    叶子替身：字体系统初始化、config.txt 读取、路径拼装、字体创建（返回合成柄 0x11110000）。"""
    log = log if log is not None else []
    fake_cfg, name_buf = 0x22220000, m.alloc(0x104)
    m.add_func_hook(0x6F0CF220, ret0(0))
    m.add_func_hook(0x6F18AE80, (lambda mc, ab: (0, fake_cfg)) if has_config else ret0(0))
    m.add_func_hook(0x6F18B1D0, lambda mc, ab: (1, 1 if has_config else 0))  # [Game] 节存在→1
    # FUN_6f18aff0(配置, edx="Game", 栈=("LANGID", &out int, 缺省 0)) ret 0xc：出参在第二栈参（真字节写入由替身承担）
    m.add_func_hook(0x6F18AFF0, lambda mc, ab: (w32(mc, r32(mc, ab + 4), langid), 3, 0)[1:])
    m.add_func_hook(0x6F04F1A0, ret0(0))

    def set_locale(mc, ab):
        log.append(("6f0da200", mc.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 0
    m.add_func_hook(0x6F0DA200, set_locale)

    def build_path(mc, ab):
        edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
        mc.mu.mem_write(edx, cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX)).encode("latin-1") + b"\0")
        return 1, 0
    m.add_func_hook(0x6F153E10, build_path)

    def create_font(mc, ab):
        log.append(("6f17f870", cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX)), mc.mu.reg_read(xr.UC_X86_REG_EDX), bits(rf32(mc, ab))))
        return 1, 0x11110000
    m.add_func_hook(0x6F17F870, create_font)
    m.call(0x6F175E20)
    return log


# ---------------------------------------------------------------- A
def section_a(m, rep, opts):
    sha = hashlib.sha256(m.data).hexdigest()
    rep.check(sha == GAME_DLL_SHA256, "Game.dll sha256", sha)
    for name, vt in VT.items():
        col = r32(m, vt - 4)
        got = cstr(m, r32(m, col + 0xC) + 8)
        rep.check(got == ".?AV%s@@" % name, "RTTI vt=0x%08x=%s" % (vt, name), "got=%s" % got)
    fam = {VT["CFrame"]: (0x6F09B8B0, 0x6F09B8E0, 0x6F09B7F0), VT["CScrollFrame"]: (0x6F09B8B0, 0x6F09B8E0, 0x6F09B7F0),
           VT["CEditBox"]: (0x6F09B8B0, 0x6F09B8E0, 0x6F09B7F0), VT["CMenu"]: (0x6F09B8B0, 0x6F09B8E0, 0x6F09B7F0),
           VT["CTextButtonFrame"]: (0x6F09B8B0, 0x6F09B8E0, 0x6F09B7F0), VT["CTextFrame"]: (0x6F0A9D10, 0x6F0A9D30, 0x6F09B7F0),
           VT["CListBoxItem"]: (0x6F0A9D10, 0x6F0A9D30, 0x6F09B7F0), VT["CHighlightFrame"]: (0x6F09B8B0, 0x6F09B8E0, 0x6F09B7F0)}
    for vt, want in sorted(fam.items()):
        got = (r32(m, vt + 0x7C), r32(m, vt + 0x80), r32(m, vt + 0x84))
        rep.check(got == want, "vt=0x%08x 槽31/32/33 字体广播族（仅 CTextFrame 族覆写＝基广播＋重测量）" % vt,
                  "got=%s" % " ".join("0x%08x" % g for g in got))
    attrs = [(0x6F9588F4, "EditBorderSize", 0x158), (0x6F9588FC, "EditCursorColor", 0x159), (0x6F958904, "EditText", 0x15A),
             (0x6F95890C, "EditTextColor", 0x15B), (0x6F958914, "EditTextOffset", 0x15C), (0x6F95891C, "EditTextFrame", 0x15D),
             (0x6F958924, "EditTextHeight", 0x15E), (0x6F95892C, "EditMaxChars", 0x15F), (0x6F958934, "EditSetFocus", 0x160),
             (0x6F95893C, "EditHighlightInitial", 0x161), (0x6F958944, "EditHighlightColor", 0x162),
             (0x6F958A1C, "FrameFont", 0x17D), (0x6F958A0C, "FontFlags", 0x17B), (0x6F958994, "FontColor", 0x16C),
             (0x6F958B34, "MenuItemHeight", 0x1A0), (0x6F958B3C, "MenuTextHighlightColor", 0x1A1),
             (0x6F958B44, "MenuFontHeight", 0x1A2), (0x6F958B4C, "MenuBorder", 0x1A3)]
    for va, name, tok in attrs:
        got_name, got_tok = cstr(m, r32(m, va)), r32(m, va + 4) - 1
        rep.check(got_name == name and got_tok == tok, "属性表 0x%08x %s" % (va, name), "name=%s token=0x%x" % (got_name, got_tok))
    consts = [(0x6F96439C, 0x3CA3D70A, "缺省字号槽表[0] 0.02f"), (0x6F9643A0, 0x3CA3D70A, "缺省字号槽表[1] 0.02f"),
              (0x6F9643A4, 0x7F800000, "缺省字号槽表[2] +inf"), (0x6F9643A8, 0x40490FDB, "缺省字号槽表[3] π"),
              (0x6F97B498, 0x3F19999A, "域高 0.6f"), (0x6F97B49C, 0x3F4CCCCD, "域宽 0.8f"),
              (0x6F950D84, 0x00000000, "零 0.0f"), (0x6F950D88, 0x3F000000, "半 0.5f"), (0x6F950D8C, 0x3F800000, "一 1.0f"),
              (0x6F956AB0, 0x437F0000, "255.0f"), (0x6FB66378, 0x7F800000, "+inf"), (0x6FB663D4, 0xFFFFFFFF, "CMenu 缺省文字色 ARGB 白"),
              (0x6F95BE18, 0x3BA3D70A, "CEditBox IME 右留白 0.005f"), (0x6F95A884, 0x34800000, "布局零阈 2.38e-7f")]
    for va, want, label in consts:
        got = r32(m, va)
        rep.check(got == want, "常量 %s" % label, "va=0x%08x bits=0x%08x" % (va, got))
    pairs = [(r32(m, 0x6F95D6A0 + 12 * i), r32(m, 0x6F95D6A4 + 12 * i), bits(rf32(m, 0x6F95D6A8 + 12 * i))) for i in range(3)]
    rep.check(pairs == [(49, 49, 0x3F800000), (49, 108, 0x3F800000), (108, 49, 0x3F800000)],
              "字形对偏置表 0x6f95d6a0＝{1-1,1-l,l-1}→1.0（E-0234）", "got=%s" % (pairs,))
    # Q5：标题按钮文字帧 JustV=1（只做静态控制流核对，不扩证）
    checks = [(0x6F0B38C0, "8B8EE4010000"), (0x6F0B38C6, "6A01"), (0x6F0B38CD, "8BC8")]
    for va, hexb in checks:
        got = bytes(m.mu.mem_read(va, len(hexb) // 2)).hex().upper()
        rep.check(got == hexb, "Q5 静态字节 0x%08x" % va, "got=%s" % got)
    t1 = 0x6F0B38C8 + 5 + struct.unpack("<i", m.mu.mem_read(0x6F0B38C9, 4))[0]
    t2 = 0x6F0B38CF + 5 + struct.unpack("<i", m.mu.mem_read(0x6F0B38D0, 4))[0]
    rep.check(t1 == 0x6F0B2470 and t2 == 0x6F0AA2B0, "Q5 控制流：[按钮+0x1e4]→FUN_6f0b2470 取文字帧→FUN_6f0aa2b0(1) 写 +0x21c",
              "targets=0x%08x,0x%08x" % (t1, t2))


# ---------------------------------------------------------------- A2（语料档读件＋FDF 语料）
RAW_E6 = os.path.join(HERE, "..", "raw", "out-20261110033000-e6-explode2-h7nt.json")
RAW_E22 = os.path.join(HERE, "..", "raw", "out-20261110045010-e22a-explode3-eive.json")
E0167_ANCHORS = {  # E-0167 既档锚（War3Patch.mpq 内件：字节数|sha256）——本件语料读数挂到同一批件上
    "UI\\FrameDef\\Glue\\OptionsMenu.fdf": (27371, "9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85"),
    "UI\\FrameDef\\UI\\EscMenuSaveGamePanel.fdf": (8028, "17f03b83046add9e8f6958c001a918250b99795a2a6debcf923506269d823b46"),
}


def load_explode_tables():
    """PKWARE explode 表区（E-0025 Python 转录 probe_e22c_explode；表取自 E-0130 时代 raw e6/e22a；配方同 probe_e0209_fdf.py）。"""
    import probe_e22c_explode as ex
    c40z = ex.hex_of(RAW_E6, 8)
    return (ex.hex_of(RAW_E6, 4)[:0x40], ex.hex_of(RAW_E6, 5)[:0x40], ex.hex_of(RAW_E6, 6)[:0x10], ex.hex_of(RAW_E6, 7)[:0x20],
            c40z[:0x10], c40z[0x10:0x20], ex.hex_of(RAW_E6, 9)[:0x100], ex.hex_of(RAW_E22, 1)[:0x200])


def read_any(arc, name, tables):
    """档内读件（规则同 probe_e0167_fdf_panels.Archive／probe_e0042_uidref.Mpq.read，另开 PKWARE explode 扇区支路）：
    不在档→(None,'absent')；未压缩件直读；扇区压缩＝zlib（掩码 0x02）或 explode（掩码 0x08；初始位缓冲＝marker 后第 3 字节，E-0040 勘误）。
    返回 (内容 | None, 状态)；状态记录该件用到的扇区压缩法（多法以 + 连接）。"""
    bi = arc.find(name.encode("ascii"))
    if bi is None:
        return None, "absent"
    off, d4, d8, fl = struct.unpack_from("<4I", arc.bb, bi * 16)
    if fl & 0xFF00 == 0:
        arc.f.seek(off)
        return bytes(arc.f.read(d8)), "stored"
    sector = arc.sector
    n = (d8 + sector - 1) // sector
    import zlib
    import probe_e22c_explode as ex
    from probe_e0167_fdf_panels import base_name
    key = arc.c.hash_string(base_name(name).encode("ascii"), 3)
    arc.f.seek(off)
    raw = bytearray(arc.f.read(d4))
    tr = raw[:4 * (n + 1)]
    if fl & 0x10000:
        arc.c.decrypt(tr, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tr)
    out, kinds = bytearray(), set()
    for k in range(n):
        data = bytearray(raw[table[k]:table[k + 1]])
        if fl & 0x10000:
            arc.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            out += data
            kinds.add("stored")
        elif data[0] == 0x02:
            out += zlib.decompress(bytes(data[1:]))
            kinds.add("zlib")
        elif data[0] == 0x08:
            d = ex.Explode(tables, data[1:])
            d.buf = data[3] if len(data) > 3 else 0
            d.avail = 0
            plain = d.decode()
            if len(plain) != real:
                return None, "FAIL:explode-len"
            out += plain
            kinds.add("explode")
        else:
            return None, "FAIL:mask=%#x" % data[0]
    if len(out) != d8:
        return None, "FAIL:total-len"
    return bytes(out), "+".join(sorted(kinds))


def section_corpus(rep, opts):
    rep.head("\n## A2. FDF 语料（有效源 War3Patch.mpq ＞ War3xLocal.mpq；扇区压缩 zlib／PKWARE explode）")
    if not opts.get("mpq") or not opts.get("mpq2"):
        rep.skip("语料节：未给 --mpq/--mpq2（或本机缺席）")
        return
    try:
        from probe_e0167_fdf_panels import Archive
    except Exception as ex:
        rep.skip("语料节：Archive 不可用（%s）" % ex)
        return
    # 语料档身份：两档 sha256 对 E-0130 定案的有效源基线（错档即红——语料读数不得挂在别的档上）
    for tag, key, want in (("War3Patch.mpq", "mpq", "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f"),
                           ("War3xLocal.mpq", "mpq2", "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e")):
        h = hashlib.sha256()
        with open(opts[key], "rb") as f:
            for chunk in iter(lambda: f.read(1 << 20), b""):
                h.update(chunk)
        rep.check(h.hexdigest() == want, "%s sha256 对 E-0130 有效源基线（覆盖序 War3Patch ＞ War3xLocal）" % tag, h.hexdigest())
    tables = load_explode_tables()
    arcs = {"War3Patch.mpq": Archive(opts["mpq"]), "War3xLocal.mpq": Archive(opts["mpq2"])}
    files, kinds, fails = {"War3Patch.mpq": {}, "War3xLocal.mpq": {}}, {"War3Patch.mpq": {}, "War3xLocal.mpq": {}}, []
    for tag, arc in arcs.items():
        lf, st = read_any(arc, "(listfile)", tables)
        rep.check(lf is not None and st == "zlib", "%s (listfile) 可读（扇区 %s）" % (tag, st))
        for name in [n for n in lf.decode("latin-1").split("\r\n") if n.lower().endswith(".fdf")]:
            body, st = read_any(arc, name, tables)
            if body is None:
                fails.append((tag, name, st))
                continue
            files[tag][name] = body
            kinds[tag].setdefault(st, []).append(name)
    dist = {tag: {k: len(v) for k, v in sorted(d.items())} for tag, d in kinds.items()}
    rep.check(not fails and dist == {"War3Patch.mpq": {"stored": 1, "zlib": 59}, "War3xLocal.mpq": {"explode": 37}},
              "两档全 FDF 读取闭合：War3Patch.mpq 60 件（zlib 59＋未压缩 1）／War3xLocal.mpq 37 件（全 PKWARE explode 扇区，未加密）",
              "dist=%s fails=%s" % (dist, fails))
    rep.note("War3Patch.mpq 唯一未压缩 FDF：%s" % kinds["War3Patch.mpq"].get("stored", ["-"])[0].replace(chr(92), "/"))

    def sha_of(tag, name):
        body = files[tag].get(name)
        return (len(body), hashlib.sha256(body).hexdigest()) if body is not None else None

    data = files["War3xLocal.mpq"].get(STD_TEMPLATES)
    if data is None:
        rep.check(False, "War3xLocal.mpq 含 %s" % STD_TEMPLATES)
        return
    sha = hashlib.sha256(data).hexdigest()
    rep.check(sha == "5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a", "War3xLocal.mpq StandardTemplates.fdf sha256（%dB）" % len(data), sha)
    rep.check(STD_TEMPLATES not in files["War3Patch.mpq"], "War3Patch.mpq 不覆盖 StandardTemplates.fdf（有效源＝War3xLocal 版）")
    for name, want in sorted(E0167_ANCHORS.items()):
        rep.check(sha_of("War3Patch.mpq", name) == want, "War3Patch.mpq %s 字节数|sha256 对 E-0167 锚" % name.replace("\\", "/"), "%s" % (sha_of("War3Patch.mpq", name),))
    esc = sha_of("War3Patch.mpq", "UI\\FrameDef\\UI\\EscMenuTemplates.fdf")
    rep.check(esc == (16134, "89467e8c1905e0894e381195225c5b0d7c7258f900d7018582694ec8193a4ea7"),
              "War3Patch.mpq EscMenuTemplates.fdf 字节数|sha256（本件新锚）", "%s" % (esc,))
    rep.note("War3xLocal.mpq 版 OptionsMenu.fdf（被 War3Patch 版覆盖，非有效源）：%s" % (sha_of("War3xLocal.mpq", "UI\\FrameDef\\Glue\\OptionsMenu.fdf"),))
    txt = data.decode("utf-8", "replace")

    def block(ftype, fname):
        mo = re.search(r'Frame\s+"%s"\s+"%s"' % (ftype, fname), txt)
        if not mo:
            return None
        k = txt.index("{", mo.end())
        depth = 0
        while k < len(txt):
            depth += (txt[k] == "{") - (txt[k] == "}")
            if depth == 0:
                break
            k += 1
        return txt[mo.start():k + 1]
    eb = block("EDITBOX", "StandardEditBoxTemplate")
    rep.check(eb is not None and "FrameFont" not in eb and "EditTextHeight" not in eb and "EditTextColor" not in eb
              and "EditBorderSize 0.009" in eb and "Height 0.04" in eb and "EditCursorColor 1.0 1.0 1.0" in eb,
              "StandardEditBoxTemplate 无 FrameFont／EditTextHeight／EditTextColor（仅 Height/EditBorderSize/EditCursorColor/背板）",
              (eb or "").strip().replace("\r", "").replace("\n", " ")[:160])
    mn = block("MENU", "StandardPopupMenuMenuTemplate")
    rep.check(mn is not None and 'FrameFont "MasterFont",0.011,""' in mn and "MenuTextHighlightColor 0.99 0.827 0.0705 1.0" in mn
              and "MenuItemHeight 0.014" in mn and "MenuBorder 0.009" in mn,
              "StandardPopupMenuMenuTemplate：FrameFont MasterFont 0.011／高亮色 0.99 0.827 0.0705 1.0／项高 0.014／边 0.009")
    ti = block("TEXTBUTTON", "StandardPopupMenuTitleTemplate")
    rep.check(ti is not None and 'FrameFont "MasterFont",0.011,""' in ti and "FontJustificationOffset 0.01 0.0" in ti
              and 'FontFlags "FIXEDSIZE"' in ti and "FontJustificationV" not in ti,
              "StandardPopupMenuTitleTemplate：按钮 FrameFont 0.011；子 TEXT 仅 FontJustificationOffset 0.01 0.0＋FIXEDSIZE（无 JustV 属性）")

    def blk_of(text, ftype, fname):
        mo = re.search(r'Frame\s+"%s"\s+"%s"[^{]*\{' % (ftype, re.escape(fname)), text)
        if not mo:
            return None
        k = text.index("{", mo.end() - 1)
        depth = 0
        while k < len(text):
            depth += (text[k] == "{") - (text[k] == "}")
            if depth == 0:
                break
            k += 1
        return text[mo.start():k + 1]

    # 菜单线 EDITBOX 族帧对字体/文字属性的使用面（两档全 FDF 单遍；属性名按词边界）＋MenuItem 第二值普查＋EditTextFrame 解析
    keys = ("EditTextFrame", "EditTextHeight", "FrameFont", "EditTextColor", "EditTextOffset", "EditMaxChars", "EditText")
    uses, raws, glue, etf, texts = [], {"War3Patch.mpq": [], "War3xLocal.mpq": []}, [], [], {"War3Patch.mpq": {}, "War3xLocal.mpq": {}}
    for tag in ("War3Patch.mpq", "War3xLocal.mpq"):
        for name, body in sorted(files[tag].items()):
            text = body.decode("utf-8", "replace").replace("\r", "")
            texts[tag][name] = text
            raws[tag] += [mo.group(1) for mo in re.finditer(r'\bMenuItem\s+"[^"]*"\s*(?:,\s*(-?\w+))?', text)]
            for mo in re.finditer(r'Frame\s+"([A-Z]*EDITBOX)"\s+"([^"]+)"[^{]*\{', text):
                blk = blk_of(text, mo.group(1), mo.group(2))
                if mo.group(1) != "EDITBOX":
                    glue.append((tag, name, mo.group(1), mo.group(2), blk))
                else:
                    uses.append((tag, name, mo.group(2), " ".join(a for a in keys if re.search(r"\b%s\s" % a, blk)) or "-"))
                tf = re.search(r'EditTextFrame\s+"([^"]+)"', blk)
                if tf:
                    tb = blk_of(text, "TEXT", tf.group(1))
                    tpl = re.search(r'INHERITS(?:\s+WITHCHILDREN)?\s+"([^"]+)"', tb) if tb else None
                    etf.append((tag, name, mo.group(2), tf.group(1), tpl.group(1) if tpl else ("<not-in-file>" if tb is None else "<no-inherits>")))
    rep.check(len(uses) == 55, "两档全 FDF 的 EDITBOX 帧枚举（精确类型名；属性按词边界）", "n=%d" % len(uses))
    for u in sorted(uses):
        rep.note("EDITBOX %s | %s | %s | 属性=%s" % u)
    census = {tag: (len(v), sorted(set(x if x is not None else "<none>" for x in v))) for tag, v in raws.items()}
    rep.check(census == {"War3Patch.mpq": (32, ["-2"]), "War3xLocal.mpq": (68, ["-2"])},
              "MenuItem 第二值普查：War3Patch 32 行／War3xLocal 68 行全部＝-2（尾插 ⇒ 静态菜单项序＝文件序）", "got=%s" % (census,))
    opt = "UI\\FrameDef\\Glue\\OptionsMenu.fdf"
    rep.check([(g[0], g[1], g[2], g[3]) for g in glue] == [("War3Patch.mpq", opt, "GLUEEDITBOX", "GamePortEditBox"), ("War3xLocal.mpq", opt, "GLUEEDITBOX", "GamePortEditBox")]
              and glue[0][4] == glue[1][4],
              "两档全 FDF 的 EDITBOX 族仅一件派生型且两档同文：GLUEEDITBOX GamePortEditBox（UI/FrameDef/Glue/OptionsMenu.fdf）", "n=%d" % len(glue))
    for g in glue:
        b = g[4]
        rep.check('INHERITS WITHCHILDREN "StandardEditBoxTemplate"' in b and "Width 0.08" in b and 'SetPoint LEFT, "GamePortLabel", RIGHT, 0.026875, 0.0,' in b
                  and not [a for a in keys if re.search(r"\b%s\s" % a, b)],
                  "GLUEEDITBOX GamePortEditBox 块（%s）＝INHERITS WITHCHILDREN StandardEditBoxTemplate＋Width 0.08＋SetPoint LEFT GamePortLabel RIGHT 0.026875 0.0；无任何字体/文字属性" % g[0],
                  b.strip().replace("\n", " ")[:150])
    rep.check(all(e[4] not in ("<not-in-file>", "<no-inherits>") for e in etf) and len(etf) == 41,
              "EditTextFrame 41 处（War3Patch 23／War3xLocal 18）所指 TEXT 帧均在同文件内定义且带 INHERITS（祖先链同名查找的可命中形态，见 C 节）", "n=%d" % len(etf))
    for tag in ("War3Patch.mpq", "War3xLocal.mpq"):
        for e in sorted(x for x in etf if x[0] == tag):
            rep.note("EditTextFrame %s | %s | %s → %s INHERITS %s" % e)
    want = {("War3xLocal.mpq", "SinglePlayerMenu.fdf", "NewProfileEditBox"): "StandardEditBoxTextTemplate",
            ("War3xLocal.mpq", "ScoreScreen.fdf", "SaveReplayFileEditBox"): "StandardDecoratedEditBoxTextTemplate",
            ("War3Patch.mpq", "EscMenuSaveGamePanel.fdf", "SaveGameFileEditBox"): "EscMenuEditBoxTextTemplate"}
    got = {(e[0], e[1].split("\\")[-1], e[2]): e[4] for e in etf}
    rep.check(all(got.get(k) == v for k, v in want.items()),
              "本地屏三编辑框的 EditTextFrame 指向：NewProfileEditBox→StandardEditBoxTextTemplate／SaveReplayFileEditBox→StandardDecoratedEditBoxTextTemplate／SaveGameFileEditBox→EscMenuEditBoxTextTemplate",
              "got=%s" % {"/".join(k[1:]): v for k, v in sorted(got.items()) if k in want})
    three = ("StandardEditBoxTextTemplate", "StandardDecoratedEditBoxTextTemplate", "EscMenuEditBoxTextTemplate")
    loc = sorted((e[0], e[1].split("\\")[-1], e[2], e[4]) for e in etf if "BattleNet" not in e[1])
    rep.check(all(e[3] in three for e in loc) and [e[:3] for e in loc] == sorted(want),
              "本地屏（非 BattleNet）带 EditTextFrame 的编辑框恰三件，所指模板均在下列三件之内", "local=%s" % sorted(set(loc)))
    loc = sorted((u[0], u[1].split("\\")[-1], u[2], u[3]) for u in uses if "BattleNet" not in u[1] and not u[2].endswith("Template"))
    rep.check(loc == [("War3Patch.mpq", "EscMenuSaveGamePanel.fdf", "SaveGameFileEditBox", "EditTextFrame"),
                      ("War3Patch.mpq", "LocalMultiplayerJoin.fdf", "PlayerNameEditBox", "-"),
                      ("War3xLocal.mpq", "ScoreScreen.fdf", "SaveReplayFileEditBox", "EditTextFrame"),
                      ("War3xLocal.mpq", "SinglePlayerMenu.fdf", "NewProfileEditBox", "EditTextFrame")],
              "本地屏（非 BattleNet、非模板）EDITBOX 帧恰四件：三件走 EditTextFrame、仅 LocalMultiplayerJoin.fdf PlayerNameEditBox 无任何字体/文字属性（⇒ 内建 +0x254 文字帧＝ctor 终态，见 B 节）",
              "got=%s" % (loc,))
    for tag, name, fname, base in (("War3xLocal.mpq", "UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf", "NewProfileEditBox", "StandardEditBoxTemplate"),
                                   ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\ScoreScreen.fdf", "SaveReplayFileEditBox", "StandardDecoratedEditBoxTemplate"),
                                   ("War3Patch.mpq", "UI\\FrameDef\\UI\\EscMenuSaveGamePanel.fdf", "SaveGameFileEditBox", "EscMenuEditBoxTemplate"),
                                   ("War3Patch.mpq", "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf", "PlayerNameEditBox", "StandardEditBoxTemplate")):
        b = blk_of(texts[tag][name], "EDITBOX", fname)
        rep.check(b is not None and ('INHERITS WITHCHILDREN "%s"' % base) in b,
                  "本地屏编辑框块原文 EDITBOX %s（%s；基模板 %s）" % (fname, tag, base), re.sub(r"\s+", " ", b or "")[:420])
    tpl_ok = re.compile(r'DecorateFileNames\s*,\s*FrameFont\s+"MasterFont"\s*,\s*0\.015\s*,\s*""\s*,\s*FontColor\s+1\.0\s+1\.0\s+1\.0\s*,\s*FontFlags\s+"FIXEDSIZE"')
    for tag, fname, tname, bd in (("War3xLocal.mpq", STD_TEMPLATES, "StandardEditBoxTextTemplate", "StandardEditBoxBackdrop"),
                                  ("War3xLocal.mpq", STD_TEMPLATES, "StandardDecoratedEditBoxTextTemplate", "StandardDecoratedEditBoxBackdrop"),
                                  ("War3Patch.mpq", "UI\\FrameDef\\UI\\EscMenuTemplates.fdf", "EscMenuEditBoxTextTemplate", "EscMenuEditBoxBackdrop")):
        t = texts[tag][fname]
        tb, eb = blk_of(t, "TEXT", tname), blk_of(t, "EDITBOX", tname.replace("TextTemplate", "Template"))
        rep.check(tb is not None and tpl_ok.search(tb) is not None and "Justification" not in tb and "UseString" not in tb,
                  "编辑框文字模板 TEXT %s（%s）：DecorateFileNames＋FrameFont MasterFont 0.015＋FontColor 1.0 1.0 1.0＋FontFlags FIXEDSIZE（无对齐属性）" % (tname, tag),
                  re.sub(r"\s+", " ", tb or "")[:150])
        rep.check(eb is not None and "Height 0.04" in eb and "EditBorderSize 0.009" in eb and "EditCursorColor 1.0 1.0 1.0" in eb
                  and ('ControlBackdrop "%s"' % bd) in eb and not [a for a in keys if re.search(r"\b%s\s" % a, eb)],
                  "对应 EDITBOX 模板 %s（%s）：Height 0.04／EditBorderSize 0.009／EditCursorColor 白／背板 %s；无字体/文字属性" % (tname.replace("TextTemplate", "Template"), tag, bd),
                  re.sub(r"\s+", " ", eb or "")[:150])
    for tag, name, tframe, tpl in (("War3xLocal.mpq", "UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf", "NewProfileEditBoxText", "StandardEditBoxTextTemplate"),
                                   ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\ScoreScreen.fdf", "SaveReplayFileEditBoxText", "StandardDecoratedEditBoxTextTemplate"),
                                   ("War3Patch.mpq", "UI\\FrameDef\\UI\\EscMenuSaveGamePanel.fdf", "SaveGameFileEditBoxText", "EscMenuEditBoxTextTemplate")):
        tb = blk_of(texts[tag][name], "TEXT", tframe)
        rep.check(tb is not None and ('INHERITS "%s"' % tpl) in tb and not [a for a in keys if re.search(r"\b%s\s" % a, tb)],
                  "本地屏编辑框文字帧块原文 TEXT %s（%s）＝仅 INHERITS %s、无本地覆盖属性（字体/色/旗标/对齐全取自模板）" % (tframe, tag, tpl),
                  re.sub(r"\s+", " ", tb or "")[:200])

    # 语料负结论第二通道：子串直数（不经块解析、不经正则）
    def total(tag, s):
        return sum(t.count(s) for t in texts[tag].values())

    def names_after(tag, key):
        out = []
        for nm_, t in sorted(texts[tag].items()):
            k = t.find(key)
            while k >= 0:
                out.append((nm_.split(chr(92))[-1], t[k + len(key):t.index('"', k + len(key))]))
                k = t.find(key, k + 1)
        return sorted(out)

    raw = {tag: tuple(total(tag, s) for s in ('Frame "EDITBOX" "', 'Frame "GLUEEDITBOX" "', 'EDITBOX" "', 'EditTextFrame "', 'MenuItem "')) for tag in texts}
    loc_raw = {tag: [x for x in names_after(tag, 'EDITBOX" "') if "BattleNet" not in x[0]] for tag in texts}
    bad_mi = [(tag, nm_, ln.strip()) for tag in texts for nm_, t in sorted(texts[tag].items()) for ln in t.split("\n")
              if ln.strip().startswith('MenuItem "') and not ln.strip().rstrip(",").rstrip().endswith("-2")]
    g0 = texts["War3Patch.mpq"][opt]
    gp = g0[g0.index('Frame "GLUEEDITBOX" "GamePortEditBox"'):]
    gp = gp[:gp.index("}")]
    gp_keys = [s for s in ("FrameFont", "FontColor", "FontFlags", "EditText", "EditMaxChars", "Justification", "UseString", "FontHeight") if s in gp]
    rep.check(raw == {"War3Patch.mpq": (29, 1, 30, 23, 32), "War3xLocal.mpq": (26, 1, 27, 18, 68)},
              "语料负结论第二通道（子串直数，不经块解析／正则）：`Frame \"EDITBOX\" \"`／`Frame \"GLUEEDITBOX\" \"`／任何以 EDITBOX 结尾的帧型／`EditTextFrame \"`／`MenuItem \"` 两档出现数＝29/1/30/23/32 与 26/1/27/18/68——与上列枚举（55／2／41／100）逐项相等，且 EDITBOX 族无第三种帧型",
              "got=(EDITBOX, GLUEEDITBOX, *EDITBOX, EditTextFrame, MenuItem)=%s" % (raw,))
    rep.check(loc_raw == {"War3Patch.mpq": [("EscMenuSaveGamePanel.fdf", "SaveGameFileEditBox"), ("EscMenuTemplates.fdf", "EscMenuEditBoxTemplate"),
                                            ("LocalMultiplayerJoin.fdf", "PlayerNameEditBox"), ("OptionsMenu.fdf", "GamePortEditBox")],
                           "War3xLocal.mpq": [("OptionsMenu.fdf", "GamePortEditBox"), ("ScoreScreen.fdf", "SaveReplayFileEditBox"),
                                              ("SinglePlayerMenu.fdf", "NewProfileEditBox"), ("StandardTemplates.fdf", "StandardDecoratedEditBoxTemplate"),
                                              ("StandardTemplates.fdf", "StandardEditBoxTemplate")]} and not bad_mi and not gp_keys,
              "语料负结论第二通道：非 BattleNet 文件内以 EDITBOX 结尾的帧＝{GamePortEditBox, PlayerNameEditBox, NewProfileEditBox, SaveReplayFileEditBox, SaveGameFileEditBox} 五件非模板＋三件模板；MenuItem 行全部以 -2 结尾；GamePortEditBox 块（至首个 `}`）不含 FrameFont／FontColor／FontFlags／EditText／EditMaxChars／Justification／UseString／FontHeight 任一子串",
              "非BattleNet=%s 违例MenuItem=%s 命中子串=%s" % (sorted(set(loc_raw["War3Patch.mpq"] + loc_raw["War3xLocal.mpq"])), bad_mi, gp_keys))


# ---------------------------------------------------------------- B
def build_editbox(m, sp_log, mlog, width_of=lambda ln: 0.0, text=0):
    parent = new_parent(m)
    m.add_func_hook(0x6F0BD630, ret0(1))  # 布局失效入队（纯记账；真进程为惰性，由全局失效链在布局冲刷时求值）
    setpoint_logger(m, sp_log)
    measure_hook(m, mlog, width_of)
    eb = m.alloc(0x274)
    m.call(0x6F0AE290, args=(parent, 0, 0, text), ecx=eb)  # 第 4 栈参＝初始文本指针（0 ⇒ 空串）
    return eb, parent


def section_b(dll_path, rep):
    rep.head("\n## B. Q1 CEditBox ctor FUN_6f0ae290 真字节执行：内建帧终态／SetPoint 站／槽66 测宽实参")
    m = boot(dll_path, rep)
    flog = init_default_fonts(m)
    rep.check(flog == [("6f0da200", 0), ("6f17f870", "FRIZQT__.TTF", 0, 0x3C449BA6), ("6f17f870", "FRIZQT__.TTF", 0, 0x3C449BA6)],
              "缺省档槽字体初始化：槽0/槽1＝FRIZQT__.TTF @0.012（0.02×0.6）", "got=%s" % (flog,))
    rep.stubs.append("B/D：FUN_6f175e20 叶子替身（字体系统初始化 6f0cf220／config.txt 读取 6f18ae80·6f18b1d0·6f18aff0／路径 6f153e10／建字体 6f17f870→合成柄 0x11110000）")
    sp, ml = [], []
    eb, parent = build_editbox(m, sp, ml)
    c250, f254, f258, f25c, f260, h264, f268, h26c, h270 = (r32(m, eb + o) for o in (0x250, 0x254, 0x258, 0x25C, 0x260, 0x264, 0x268, 0x26C, 0x270))
    rep.check(r32(m, c250) == VT["CScrollFrame"] and r32(m, c250 + 0x20) == eb and r32(m, c250 + 0x30) == 0 and r32(m, c250 + 0x34) == 0,
              "+0x250 文字容器＝CScrollFrame（父＝编辑框自身；ctor 内无 SetPoint；字体柄/字号 0）",
              "vt=0x%08x parent=0x%08x(+0x250=%d)" % (r32(m, c250), r32(m, c250 + 0x20), c250 + 0x20 == eb))
    rep.check([r32(m, c250 + o) for o in (0x170, 0x174, 0x178, 0x17C)] == [0xFF800000, 0xFF800000, 0x7F800000, 0x7F800000]
              and r32(m, c250 + 0x10) & 8 and r32(m, c250 + 0xC) & 8,
              "+0x250 容器滚动域 ±inf（+0x170/+0x174=−inf、+0x178/+0x17c=+inf）＋旗标 +0xc/+0x10 位 8",
              "got=%s" % [hex(r32(m, c250 + o)) for o in (0x170, 0x174, 0x178, 0x17C)])
    rep.check(r32(m, eb + 0x30) == 0 and r32(m, eb + 0x34) == 0, "编辑框自身字体柄/字号＝0（StandardEditBoxTemplate 无 FrameFont ⇒ 无写方）",
              "h30=0x%x s34=0x%x" % (r32(m, eb + 0x30), r32(m, eb + 0x34)))
    tf = {0x254: f254, 0x258: f258, 0x25C: f25c, 0x260: f260, 0x268: f268}
    for off, f in sorted(tf.items()):
        own = off in (0x260, 0x268)
        rep.check(r32(m, f) == VT["CTextFrame"] and r32(m, f + 0x20) == (eb if own else c250),
                  "+0x%x＝CTextFrame（父＝%s）" % (off, "编辑框自身" if own else "容器 +0x250"),
                  "vt=0x%08x parent=0x%08x" % (r32(m, f), r32(m, f + 0x20)))
    for off, f, want_parent in ((0x264, h264, c250), (0x26C, h26c, eb), (0x270, h270, c250)):
        rep.check(r32(m, f) == VT["CHighlightFrame"] and r32(m, f + 0x20) == want_parent,
                  "+0x%x＝CHighlightFrame（父＝%s）" % (off, "容器" if want_parent == c250 else "编辑框自身"),
                  "vt=0x%08x parent=0x%08x" % (r32(m, f), r32(m, f + 0x20)))
    fl = lambda f: r32(m, r32(m, f + 0x1F0))  # noqa: E731  文字旗标块 {flags,mask}
    rep.check(r32(m, f254 + 0x30) == 0 and r32(m, f254 + 0x34) == 0 and r32(m, f254 + 0x21C) == 2 and r32(m, f254 + 0x220) == 0
              and r32(m, f254 + 0x1F4) == 0xFFFFFFFF and fl(f254) & 0x3008 == 0x3008 and cstr(m, r32(m, f254 + 0x1E4) or 0) in ("", None),
              "+0x254 主文字帧终态：柄 0／字号 0／JustV=2(BOTTOM)／JustH=0(LEFT)／主色 0xFFFFFFFF／旗标含 0x3008",
              "h30=%x s34=%x justV=%d justH=%d color=%08x flags=%08x" % (r32(m, f254 + 0x30), r32(m, f254 + 0x34), r32(m, f254 + 0x21C),
                                                                       r32(m, f254 + 0x220), r32(m, f254 + 0x1F4), fl(f254)))
    rep.check(r32(m, f254 + 0xC) & 2 == 2 and r32(m, f258 + 0xC) & 2 == 2 and r32(m, f25c + 0xC) & 2 == 2,
              "内建文字帧旗标字 +0xc 位1 置位（ctor 习语 `[f+0xc] |= [f+0x10]|2`；命中测试站 0x6f09983e 对该位跳过自身）")
    want = {0x258: (0xFFFFFFFF, 1, "|"), 0x25C: (0xFFFFFF00, 2, None), 0x260: (0xFFFF8000, 2, None), 0x268: (0xFFFFFFFF, 0, None)}
    for off in (0x258, 0x25C, 0x260, 0x268):
        f = tf[off]
        color, text = r32(m, f + 0x1F4), cstr(m, r32(m, f + 0x1E8) or 0)   # CTextFrame：+0x1e4=文本长、+0x1e8=串指针
        rep.check((color, r32(m, f + 0x21C), text or None) == want[off] and r32(m, f + 0xB0) & 1 == 1,
                  "+0x%x 终态：主色 0x%08X／JustV=%d／文本=%r／隐藏(+0xb0 位1)" % (off, color, r32(m, f + 0x21C), text),
                  "color=%08X justV=%d text=%r hidebit=%d" % (color, r32(m, f + 0x21C), text, r32(m, f + 0xB0) & 1))
    rep.check([r32(m, h + 0x28C) for h in (h264, h26c, h270)] == [0x80C00000, 0xD0003000, 0x80FFFFFF]
              and [r32(m, h + 0x170) for h in (h264, h26c, h270)] == [2, 2, 2],
              "高亮帧色 +0x28c＝{+0x264:0x80C00000,+0x26c:0xD0003000,+0x270:0x80FFFFFF}／+0x170=2")
    cont, selfl = c250 + 0xB4, eb + 0xB4
    L = lambda f, a, r, t, x, y: (f + 0xB4, a, r, t, bits(0.0 if x == 0 else x), bits(0.0 if y == 0 else y), 1)  # noqa: E731
    want_sp = [L(h264, 1, cont, 1, 0, 0), L(h264, 7, cont, 7, 0, 0), L(h270, 1, cont, 1, 0, 0), L(h270, 7, cont, 7, 0, 0),
               (cont, 0, selfl, 0, 0x00000000, 0x80000000, 1), L(f260, 5, selfl, 5, -0.005, 0), (cont, 8, selfl, 8, 0x80000000, 0, 1),
               L(f254, 3, cont, 3, 0, 0), L(f258, 3, cont, 3, 0, 0), L(f25c, 3, cont, 3, 0, 0), L(h264, 3, cont, 3, 0, 0)]
    slot = [L(f258, 3, cont, 3, 0, 0), L(f25c, 3, cont, 3, 0, 0), L(h264, 3, cont, 3, 0, 0), L(h264, 5, cont, 3, 0, 0), L(f268, 6, selfl, 0, 0, 0)]
    got = [(a, b, c, d, e, f, g) for a, b, c, d, e, f, g in sp]
    rep.check(len(sp) == 26 and got[:4] == want_sp[:4], "SetPoint 站①—④（ctor）：+0x264/+0x270 高亮帧 TOP(1)←容器 TOP、BOTTOM(7)←容器 BOTTOM 零偏移",
              "n=%d" % len(sp))
    rep.check(got[4:11] == want_sp[4:11], "SetPoint 站⑤—⑦（UpdateTextInset(1)，边距 0）：容器 TOPLEFT(0)←自身 (ix+b, −b)；+0x260 RIGHT(5)←自身 (−b−0.005, 0)；容器 BOTTOMRIGHT(8)←自身 (−b, b+iy)",
              "got=%s" % (got[4:7],))
    rep.check(got[7:11] == want_sp[7:11], "SetPoint 站⑧—⑪：+0x254 恒置／+0x258·+0x25c·+0x264（flag≠0）LEFT(3)←容器 LEFT 零偏移", "got=%s" % (got[7:11],))
    rep.check(got[11:] == slot * 3, "SetPoint 站⑫—㉖（槽66 ×3，每轮 5 站）：光标 +0x258/尾帧 +0x25c LEFT←w；选区 +0x264 LEFT←w+影dy、RIGHT←尾宽+w+影dx；+0x268 BOTTOMLEFT(6)←自身 TOPLEFT(0)←w+影dx",
              "n=%d got[11:16]=%s" % (len(got), got[11:16]))
    rep.check(len(ml) == 3 and all(t == (0x11110000, 0, 0x3C449BA6, 0, 0xC000) for t in ml),
              "槽66 测宽实参 ×3：字体柄＝FUN_6f0999b0(+0x254)（父链尽→槽0 缺省柄）／len=游标偏移 0／高＝FUN_6f0999d0(+0x254)=0.012／间距 0／旗标 0xC000",
              "got=%s" % (ml,))
    # 带文本：前缀宽＝光标前缀宽，字距 0，旗标 0xC000
    sp.clear(), ml.clear()
    txt = m.alloc(16)
    m.mu.mem_write(txt, b"ABCDE\0")
    sp.clear(), ml.clear()
    m.call(0x6F0B0450, args=(txt, 0), ecx=eb)
    rep.check(cstr(m, r32(m, eb + 0x1E4)) == "ABCDE" and r32(m, eb + 0x1E8) == 5 and r32(m, eb + 0x21C) == r32(m, eb + 0x1E4) + 5,
              "SetText(\"ABCDE\")：+0x1e8=5、游标 +0x21c＝串首+5")
    rep.check(len(ml) == 1 and ml[0][0] == 0x11110000 and ml[0][1] == 5 and ml[0][2] == 0x3C449BA6 and ml[0][4] == 0xC000,
              "槽66 测宽 len＝游标偏移（5）", "got=%s" % (ml,))
    rep.check([(b, c, d, e) for a, b, c, d, e, f, g in sp[:1]] == [(3, cont, 3, 0x00000000)],
              "槽66 光标帧 +0x258 SetPoint(LEFT←容器 LEFT, x=w)", "got=%s" % (sp[0],))
    # 初始文本＝ctor 第 4 栈参（B-s 尾段字节：`mov eax,[ebp+0x14]` 非空则原串、空则空串 → FUN_6f0b0450(编辑框, 串, 1)）
    sp.clear(), ml.clear()
    it = m.alloc(16)
    m.mu.mem_write(it, b"INIT\0")
    eb2, _ = build_editbox(m, sp, ml, text=it)
    got_it = (cstr(m, r32(m, eb2 + 0x1E4)), r32(m, eb2 + 0x1E8), r32(m, eb2 + 0x21C) - r32(m, eb2 + 0x1E4), [t[1] for t in ml], len(sp))
    rep.check(got_it == ("INIT", 4, 4, [4, 4, 4], 26),
              "ctor 第 4 栈参＝初始文本：给 \"INIT\" ⇒ +0x1e4 文本 \"INIT\"／+0x1e8=4／游标＝串尾（+0x21c＝串首+4）／槽66 测宽 len 逐轮 4／SetPoint 26 站",
              "got=(文本, +0x1e8, 游标偏移, 槽66 测宽 len 逐轮, SetPoint 站数)=%s" % (got_it,))
    rep.stubs.append("B：FUN_6f0bd630 布局失效入队替身（1 栈参）；FUN_6f17fb90 测宽体替身（记录实参、回写合成宽）；FUN_6f0bd8a0 记录（不落锚）")


# ---------------------------------------------------------------- B-s（Q1 负结论通道一：字节级调用站普查）
CTOR = 0x6F0AE290
FONT_WRITERS = {0x6F09CE60: "SetFont(柄)", 0x6F09CEA0: "字号"}
JUST_H, JUST_V, NEW_THUNK = 0x6F0A9FC0, 0x6F0AA2B0, 0x6F120628


class Image:
    """盘面 PE 文件映像（只读；取数不经执行台——负结论第二通道的来源）。"""

    def __init__(self, data):
        self.d = data
        e = struct.unpack_from("<I", data, 0x3C)[0]
        n, o = struct.unpack_from("<H", data, e + 6)[0], struct.unpack_from("<H", data, e + 20)[0]
        self.base = struct.unpack_from("<I", data, e + 24 + 28)[0]
        self.secs = [struct.unpack_from("<IIII", data, e + 24 + o + 40 * i + 8) for i in range(n)]

    def off(self, va):
        for vs, sva, rs, raw in self.secs:
            if self.base + sva <= va < self.base + sva + rs:
                return raw + va - self.base - sva
        raise EmuError("VA 0x%08x 不在原始节内" % va)

    def read(self, va, n):
        o = self.off(va)
        return self.d[o:o + n]

    def u32(self, va):
        return struct.unpack("<I", self.read(va, 4))[0]

    def cstr(self, va):
        o = self.off(va)
        return self.d[o:self.d.index(b"\0", o)].decode("latin-1")


def sweep(md, img, entry, to_padding=False):
    """线性反汇编。to_padding：自 entry 至首个 int3 止（函数真体域；返回 (指令, 末址)）；
    否则至下一序言锚（`55 8B EC` 且前为 CC 填充／ret／ret imm16）止（返回 (指令, 解码末址, 锚址)）。"""
    if to_padding:
        ins = []
        for i in md.disasm(img.read(entry, 0x2000), entry):
            if i.mnemonic == "int3":
                break
            ins.append(i)
        return ins, ins[-1].address + ins[-1].size
    o = img.off(entry)
    a = img.d.index(b"\x55\x8b\xec", o + 1, o + 0x10000)
    while not (img.d[a - 1] in (0xCC, 0xC3) or img.d[a - 3] == 0xC2):
        a = img.d.index(b"\x55\x8b\xec", a + 1, o + 0x10000)
    end = next(img.base + sva + (a - raw) for vs, sva, rs, raw in img.secs if raw <= a < raw + rs)
    ins = list(md.disasm(img.d[o:a], entry))
    return ins, ins[-1].address + ins[-1].size, end


def calls_of(ins, lo, hi):
    """直调目标计数／间接 call·jmp (地址, 助记符, 文本)／跳出 [lo,hi) 的直跳。"""
    direct, indirect, outs = {}, [], []
    for i in ins:
        if i.mnemonic not in ("call", "jmp") or not i.operands:
            continue
        op = i.operands[0]
        if op.type == cx.X86_OP_IMM:
            if i.mnemonic == "call":
                direct[op.imm] = direct.get(op.imm, 0) + 1
            elif not (lo <= op.imm < hi):
                outs.append((i.address, op.imm))
        else:
            indirect.append((i.address, i.mnemonic, i.op_str))
    return direct, indirect, outs


def back_ctx(ins, k, n=14):
    """第 k 条（call）之前、不跨 call：最近的 `mov ecx,[esi+disp]`（this 槽）与最近的 push 立即数。"""
    this = imm = None
    for j in range(k - 1, max(-1, k - n), -1):
        p = ins[j]
        if p.mnemonic == "call":
            break
        if imm is None and p.mnemonic == "push" and p.operands[0].type == cx.X86_OP_IMM:
            imm = p.operands[0].imm
        if this is None and p.mnemonic == "mov" and p.operands[0].type == cx.X86_OP_REG and p.reg_name(p.operands[0].reg) == "ecx" \
                and p.operands[1].type == cx.X86_OP_MEM and p.reg_name(p.operands[1].mem.base) == "esi" and p.operands[1].mem.index == 0:
            this = p.operands[1].mem.disp
        if this is not None and imm is not None:
            break
    return this, imm


def pushes_before(ins, k, n=40):
    """第 k 条（call）之前、不跨 call 的 push 立即数（按压栈序）。"""
    out = []
    for j in range(k - 1, max(-1, k - n), -1):
        p = ins[j]
        if p.mnemonic == "call":
            break
        if p.mnemonic == "push" and p.operands[0].type == cx.X86_OP_IMM:
            out.append(p.operands[0].imm)
    return out[::-1]


def mem_ops(ins, disps):
    """任一操作数为 [基+disp]（disp∈disps，基非空）的指令。"""
    return [(i.address, i.mnemonic, i.op_str) for i in ins for op in i.operands
            if op.type == cx.X86_OP_MEM and op.mem.disp in disps and op.mem.base != 0]


def sites_of(ins, target):
    return [k for k, i in enumerate(ins) if i.mnemonic == "call" and i.operands[0].type == cx.X86_OP_IMM and i.operands[0].imm == target]


IMPLICIT = {"mul", "div", "idiv", "lodsb", "lodsw", "lodsd", "stosb", "stosd", "movsb", "movsd", "cpuid", "loop", "loopne", "loope", "xlatb", "popad", "popfd"}


def func_start(img, va):
    """va 所在函数的起点：向前最近的序言锚（`55 8B EC` 且前为 CC 填充／ret／ret imm16）。"""
    a, o = img.off(va), img.off(va)
    while True:
        a = img.d.rfind(b"\x55\x8b\xec", 0, a)
        if a < 0:
            return None
        if img.d[a - 1] in (0xCC, 0xC3) or img.d[a - 3] == 0xC2:
            return va - (o - a)
        a -= 1


def track_254(md, img):
    """全 .text：凡 `mov REG,[基+0x254]`（disp32 取针形；含他类的同位移字段）处前向解码——
    A＝该指针流入 ecx 后直调 FONT_WRITERS 的 call 站 (取针址, call 址, 目标, 所在函数)；B＝经该指针直写 +0x30/+0x34 的站。
    规则：条件跳不截断（空指针守卫的 fallthrough 路径）；push/cmp/test 不算改写；无条件跳／返回／call／改写该寄存器即止。"""
    vs, sva, rs, raw = next(s for s in img.secs if img.base + s[1] <= CTOR < img.base + s[1] + s[2])
    tva, blob, n, a_hits, b_hits = img.base + sva, img.d[raw:raw + rs], 0, [], []
    j = blob.find(b"\x54\x02\x00\x00")
    while j >= 3:
        k = j
        if blob[j - 2] == 0x8B and 0x80 <= blob[j - 1] <= 0xBF and (blob[j - 1] & 7) != 4:            # 8B modrm disp32（无 SIB）
            k = j - 2
        elif blob[j - 3] == 0x8B and 0x80 <= blob[j - 2] <= 0xBF and (blob[j - 2] & 7) == 4:          # 8B modrm SIB disp32
            k = j - 3
        if k < j:
            seq = list(md.disasm(blob[k:k + 128], tva + k))
            if seq and seq[0].mnemonic == "mov" and seq[0].operands[0].type == cx.X86_OP_REG and seq[0].operands[1].type == cx.X86_OP_MEM \
                    and seq[0].operands[1].mem.disp == 0x254:
                n += 1
                cur = seq[0].reg_name(seq[0].operands[0].reg)
                for ins in seq[1:17]:
                    ops = ins.operands
                    if ins.mnemonic == "call":
                        if ops and ops[0].type == cx.X86_OP_IMM and ops[0].imm in FONT_WRITERS and cur == "ecx":
                            a_hits.append((tva + k, ins.address, ops[0].imm, func_start(img, tva + k)))
                        break
                    if ins.mnemonic in ("jmp", "ret", "int3", "leave") or ins.mnemonic in IMPLICIT:
                        break
                    if ins.mnemonic in ("push", "cmp", "test") or ins.mnemonic[0] == "j":
                        continue
                    if ops and ops[0].type == cx.X86_OP_MEM and ops[0].mem.base and ins.reg_name(ops[0].mem.base) == cur \
                            and ops[0].mem.disp in (0x30, 0x34) and ops[0].mem.index == 0:
                        b_hits.append((tva + k, ins.address, ops[0].mem.disp))
                    if ops and ops[0].type == cx.X86_OP_REG:
                        d = ins.reg_name(ops[0].reg)
                        if ins.mnemonic == "mov" and d == "ecx" and len(ops) > 1 and ops[1].type == cx.X86_OP_REG and ins.reg_name(ops[1].reg) == cur:
                            cur = "ecx"
                            continue
                        if d == cur:
                            break
        j = blob.find(b"\x54\x02\x00\x00", j + 1)
    return n, sorted(set(a_hits)), sorted(set(b_hits))


def section_bs(dll_path, rep):
    rep.head("\n## B-s. Q1 负结论通道一（字节级）：CEditBox ctor FUN_6f0ae290 真体域调用站普查——盘面文件 Capstone 线性反汇编（取数不经执行台）")
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    with open(dll_path, "rb") as f:
        img = Image(f.read())
    ins, end = sweep(md, img, CTOR, True)
    last = ins[-1]
    rep.check(end - CTOR == 0x5C8 and len(ins) == 367 and (last.address, last.mnemonic, last.op_str) == (0x6F0AE855, "ret", "0x10")
              and img.read(CTOR - 11, 11).hex().upper() == "50FF52205EC3CCCCCCCCCC" and img.read(end, 12).hex().upper() == "CCCCCCCCCCCCCCCCE92BA9FF",
              "ctor 真体域＝[0x6f0ae290, 0x6f0ae858)：367 条指令、末条 ret 0x10 @0x6f0ae855；体前＝前函数 ret＋6×CC；体后＝8×CC＋跳板（非体）",
              "size=0x%x insns=%d end=0x%08x" % (end - CTOR, len(ins), end))
    direct, indirect, outs = calls_of(ins, CTOR, end)
    want_direct = {0x6F0A1290: 1, 0x6F0A3C20: 1, 0x6F0A66A0: 3, 0x6F0A6E40: 3, 0x6F0A6E70: 3, 0x6F0A93E0: 4, 0x6F0A9560: 5, 0x6F0AA130: 2, 0x6F0AA210: 2,
                   0x6F0AA2B0: 4, 0x6F0AE8E0: 1, 0x6F0B0210: 1, 0x6F0B0450: 1, 0x6F0B0A70: 1, 0x6F0BD750: 1, 0x6F0BD8A0: 4, 0x6F0BDDC0: 1, 0x6F0BF060: 1,
                   0x6F120628: 4}
    rep.check(direct == want_direct and not outs, "体内直调全集＝19 目标 43 站（无跳出体外的直跳）：" + " ".join("%x×%d" % (t, c) for t, c in sorted(direct.items())),
              "got=%s outs=%s" % (" ".join("%x×%d" % (t, c) for t, c in sorted(direct.items())), outs))
    font = [t for t in direct if t in FONT_WRITERS]
    fld = mem_ops(ins, (0x30, 0x34))
    rep.check(not font and not fld, "负结论（通道一）：体内零直调字体写方 FUN_6f09ce60（SetFont）／FUN_6f09cea0（字号）；零 +0x30/+0x34 操作数（任何指令）",
              "font=%s fld=%s" % (["0x%08x" % t for t in font], fld))
    idx = {i.address: k for k, i in enumerate(ins)}
    prev = []
    for a, mn, s in indirect:
        p2, p1 = ins[idx[a] - 2].operands, ins[idx[a] - 1].operands
        prev.append((p2[1].mem.disp if len(p2) > 1 and p2[1].type == cx.X86_OP_MEM else None, p1[1].mem.disp if len(p1) > 1 and p1[1].type == cx.X86_OP_MEM else None))
    rep.check([(a, mn, s) for a, mn, s in indirect] == [(a, "call", "dword ptr [eax + 0xd0]") for a in (0x6F0AE483, 0x6F0AE578, 0x6F0AE5D4, 0x6F0AE63C, 0x6F0AE6C3, 0x6F0AE6F8, 0x6F0AE7ED)]
              and prev == [(d, 0) for d in (0x258, 0x264, 0x25C, 0x260, 0x268, 0x26C, 0x270)],
              "体内间接调用 7 站全是 `mov ecx,[esi+槽]`→`mov eax,[ecx]`→`call [eax+0xd0]`（槽52＝隐藏，E-0059 命名）：槽＝{+0x258,+0x264,+0x25c,+0x260,+0x268,+0x26c,+0x270}；+0x254 不在其中",
              "got=%s prev=%s" % ([(hex(a), mn, s) for a, mn, s in indirect], [("+0x%x" % d, p) for d, p in prev]))
    slot52 = {name: img.u32(vt + 0xD0) for name, vt in VT.items() if name in ("CFrame", "CScrollFrame", "CHighlightFrame", "CTextFrame", "CEditBox")}
    rep.check(slot52 == {"CFrame": 0x6F09A320, "CScrollFrame": 0x6F09A320, "CHighlightFrame": 0x6F09A320, "CTextFrame": 0x6F0A3430, "CEditBox": 0x6F0A3430},
              "槽52 目标：CFrame／CScrollFrame／CHighlightFrame＝FUN_6f09a320；CTextFrame／CEditBox＝FUN_6f0a3430", "got=%s" % {k: "0x%08x" % v for k, v in slot52.items()})
    jv = [(ins[k].address,) + back_ctx(ins, k) for k in sites_of(ins, JUST_V)]
    rep.check(jv == [(0x6F0AE42B, 0x254, 2), (0x6F0AE456, 0x258, 1), (0x6F0AE5C7, 0x25C, 2), (0x6F0AE61F, 0x260, 2)] and JUST_H not in direct,
              "JustV 写站 FUN_6f0aa2b0 ×4＝{+0x254←2, +0x258←1, +0x25c←2, +0x260←2}；JustH 写体 FUN_6f0a9fc0 零调用（+0x254 的 JustH＝0 沿 CTextFrame ctor 初值）",
              "got=%s" % [(hex(a), None if t is None else hex(t), v) for a, t, v in jv])
    fl = [(ins[k].address,) + back_ctx(ins, k) for k in sites_of(ins, 0x6F0A93E0)]
    rep.check(fl == [(0x6F0AE41E, 0x254, 0x3008), (0x6F0AE466, 0x258, 0x3008), (0x6F0AE5A4, 0x25C, 8), (0x6F0AE5FC, 0x260, 8)],
              "文字旗标写站 FUN_6f0a93e0 ×4＝{+0x254←0x3008, +0x258←0x3008, +0x25c←8, +0x260←8}",
              "got=%s" % [(hex(a), None if t is None else "+0x%x" % t, "0x%x" % v) for a, t, v in fl])
    sp = [(ins[k].address,) + back_ctx(ins, k) for k in sites_of(ins, 0x6F0BD8A0)]
    rep.check(sp == [(0x6F0AE52E, 0x264, 1), (0x6F0AE56B, 0x264, 7), (0x6F0AE7A3, 0x270, 1), (0x6F0AE7E0, 0x270, 7)],
              "SetPoint 写站 FUN_6f0bd8a0 ×4＝{+0x264←锚 TOP(1), +0x264←锚 BOTTOM(7), +0x270←锚 TOP(1), +0x270←锚 BOTTOM(7)}；+0x250 容器零站",
              "got=%s" % [(hex(a), None if t is None else hex(t), v) for a, t, v in sp])
    st = [(i.address, i.operands[0].mem.disp) for i in ins if i.mnemonic == "mov" and i.operands[0].type == cx.X86_OP_MEM and i.operands[1].type == cx.X86_OP_REG
          and 0x250 <= i.operands[0].mem.disp <= 0x274 and i.operands[0].mem.index == 0]
    rep.check(st == [(0x6F0AE3F9, 0x250), (0x6F0AE404, 0x254), (0x6F0AE43F, 0x258), (0x6F0AE4C2, 0x264), (0x6F0AE58D, 0x25C), (0x6F0AE5E5, 0x260),
                     (0x6F0AE676, 0x26C), (0x6F0AE6AC, 0x268), (0x6F0AE737, 0x270)],
              "内建帧指针写站 9 处（`mov [esi+槽], reg` 各一次）：+0x250/+0x254/+0x258/+0x264/+0x25c/+0x260/+0x26c/+0x268/+0x270", "got=%s" % [(hex(a), hex(d)) for a, d in st])
    nw = []
    for k in sites_of(ins, NEW_THUNK):
        pv = pushes_before(ins, k)
        nw.append((ins[k].address, pv[-1], img.cstr(pv[-2]).replace("\\", "/").split("/")[-1]))
    rep.check(bytes(img.read(NEW_THUNK, 2)) == b"\xff\x25"
              and nw == [(0x6F0AE3CC, 0x180, "CEditBox.cpp"), (0x6F0AE49D, 0x2A4, "CHighlightFrame.h"), (0x6F0AE653, 0x2A4, "CEditBox.cpp"), (0x6F0AE712, 0x2A4, "CHighlightFrame.h")],
              "体内内联分配 4 站（operator new＝导入转跳 FUN_6f120628；实参 尺寸,源文件名,行,0）：容器 0x180 一站＋高亮帧 0x2a4 三站",
              "got=(站, 尺寸, 源文件名)=%s" % [("0x%08x" % a, "0x%x" % s, t) for a, s, t in nw])
    for va, hexb, what in ((0x6F0AE7F3, "518BC48BCEC700FFFFFFFFE80D1A0000", "FUN_6f0b0210(编辑框, &0xFFFFFFFF)（光标色＝白）"),
                           (0x6F0AE80C, "8B45148BCE6A0185C0740350EB0568900D956FE82C1C0000", "FUN_6f0b0450(编辑框, 第4栈参 ?: 空串, 1)（初始文本站）"),
                           (0x6F0AE803, "6A018BCEE8D4000000", "FUN_6f0ae8e0(编辑框, 1)（UpdateTextInset）"),
                           (0x6F0AE824, "6A028BCEE8632AFFFF", "FUN_6f0a1290(编辑框, 2)"),
                           (0x6F0AE834, "6A01566868000B408BCEE81D0801", "FUN_6f0bf060(编辑框, 0x400b0068, 编辑框, 1)"),
                           (0x6F288784, "6A006A006A00FF75088BF1E8FC5AE2FFC7", "运行时类 ctor FUN_6f288780 压 (0,0,0,父) 调基 ctor ⇒ 初始文本位＝0")):
        got = img.read(va, len(hexb) // 2).hex().upper()
        rep.check(got == hexb, "ctor 尾段静态字节 0x%08x＝%s" % (va, what), "got=%s" % got)
    # 深度 1：体内直调目标（导入转跳除外）＋槽52 两体
    ends = {0x6F0A1290: 0x6F0A12B0, 0x6F0A3C20: 0x6F0A3CE0, 0x6F0A66A0: 0x6F0A6790, 0x6F0A6E40: 0x6F0A6E70, 0x6F0A6E70: 0x6F0A6EA0, 0x6F0A93E0: 0x6F0A9490,
            0x6F0A9560: 0x6F0A95F0, 0x6F0AA130: 0x6F0AA210, 0x6F0AA210: 0x6F0AA240, 0x6F0AA2B0: 0x6F0AA4C0, 0x6F0AE8E0: 0x6F0AEBD0, 0x6F0B0210: 0x6F0B0230,
            0x6F0B0450: 0x6F0B04D0, 0x6F0B0A70: 0x6F0B0FC0, 0x6F0BD750: 0x6F0BD7C0, 0x6F0BD8A0: 0x6F0BD920, 0x6F0BDDC0: 0x6F0BDED0, 0x6F0BF060: 0x6F0BF0C0,
            0x6F09A320: 0x6F09A370, 0x6F0A3430: 0x6F0A35B0}
    rows, bad = [], []
    for en in sorted(t for t in direct if t != NEW_THUNK) + sorted(set(slot52.values())):
        i2, last2, end2 = sweep(md, img, en)
        d2, _i2, _o2 = calls_of(i2, en, end2)
        hit = [t for t in d2 if t in FONT_WRITERS] + mem_ops(i2, (0x30, 0x34))
        if (last2, end2) != (ends[en], ends[en]) or hit:
            bad.append("%x: decoded_to=%x end=%x hit=%s" % (en, last2, end2, hit))
        rows.append("%x→%x" % (en, end2))
    rep.check(len(rows) == 20 and not bad, "深度 1（18 个体内直调目标＋槽52 两体）：零直调字体写方、零 +0x30/+0x34 操作数；线性解码贴合下一序言锚", "bad=%s" % bad)
    rep.note("深度 1 体域：" + " ".join(rows))
    sf_i, sf_last, sf_end = sweep(md, img, 0x6F09CE60)
    sz_i, sz_last, sz_end = sweep(md, img, 0x6F09CEA0)
    rep.check((sf_last, sf_end, len(sf_i)) == (0x6F09CEA0, 0x6F09CEA0, 30)
              and mem_ops(sf_i, (0x30, 0x34)) == [(0x6F09CE66, "mov", "ecx, dword ptr [esi + 0x30]"), (0x6F09CE8D, "mov", "dword ptr [esi + 0x30], eax")]
              and (sz_last, sz_end, len(sz_i)) == (0x6F09CED0, 0x6F09CED0, 21)
              and mem_ops(sz_i, (0x30, 0x34)) == [(0x6F09CEA8, "ucomiss", "xmm0, dword ptr [ecx + 0x34]"), (0x6F09CEB5, "movss", "dword ptr [ecx + 0x34], xmm0")],
              "写体自身字节面：SetFont FUN_6f09ce60 体内对 +0x30/+0x34 的访问仅＝读旧柄 @0x6f09ce66、写柄 @0x6f09ce8d（不触 +0x34）；字号体 FUN_6f09cea0 仅＝ucomiss 先比 @0x6f09cea8、movss 后写 @0x6f09ceb5（不触 +0x30；同值不写的执行面见 C 节）",
              "SetFont=%s 字号体=%s" % (mem_ops(sf_i, (0x30, 0x34)), mem_ops(sz_i, (0x30, 0x34))))
    n254, ga, gb = track_254(md, img)
    rep.check(n254 == 104 and ga == [(0x6F0B0365, 0x6F0B0371, 0x6F09CE60, 0x6F0B0350), (0x6F0B0520, 0x6F0B0535, 0x6F09CEA0, 0x6F0B0500)] and gb == [],
              "全 .text 取针追踪：`mov REG,[基+0x254]` 104 站（含他类同位移字段）中，指针流入 ecx 后直调 SetFont／字号体的仅 2 站＝FUN_6f0b0350@0x6f0b0371（SetFont，八帧之首）与 FUN_6f0b0500@0x6f0b0535（字号体，六帧之二）；经该指针直写 +0x30/+0x34 零站",
              "sites=%d A=(取针址,call址,目标,所在函数)=%s B=%s" % (n254, [("0x%08x" % a, "0x%08x" % b, "0x%08x" % c, "0x%08x" % d) for a, b, c, d in ga], gb))
    rep.note("边界：更深层的传递效应与间接调用目标不静态展开，由 B 节执行台终态（真字节走完全链后柄/字号读出 0）覆盖；指针经实参外传（EditTextFrame 走查器以 edx=+0x254 交给 TEXT apply）与 EDITBOX 自身 FrameFont 两路由 C 节向量 3／5–6 承载。")


# ---------------------------------------------------------------- D-s（Q3 b 负结论通道一：CTextButtonFrame ctor 的 +0xc 写站普查）
TEXTBUTTON_CTOR, FLAG_WRITES = 0x6F0B2010, ("mov", "or", "and", "xor", "add", "sub", "inc", "dec", "not", "neg")


def section_ds(dll_path, rep):
    rep.head("\n## D-s. Q3 b 负结论通道一（字节级）：CTextButtonFrame ctor FUN_6f0b2010 真体域 +0xc 写站普查（盘面文件 Capstone 线性反汇编）")
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    with open(dll_path, "rb") as f:
        img = Image(f.read())
    ins, end = sweep(md, img, TEXTBUTTON_CTOR, True)
    direct, indirect, outs = calls_of(ins, TEXTBUTTON_CTOR, end)
    rep.check(end == 0x6F0B20F8 and len(ins) == 65 and (ins[-1].address, ins[-1].mnemonic, ins[-1].op_str) == (0x6F0B20F5, "ret", "0xc")
              and direct == {0x6F0A9560: 1, 0x6F0AAAC0: 1, 0x6F0BD750: 1} and not outs
              and [(a, s) for a, mn, s in indirect] == [(0x6F0B20BD, "dword ptr [eax]")],
              "ctor 真体域＝[0x6f0b2010, 0x6f0b20f8)：65 条指令、末条 ret 0xc；直调 3 站＝基 ctor FUN_6f0aaac0／建子文字帧 FUN_6f0a9560／SetAllPoints FUN_6f0bd750；间接 1 站＝替换旧 +0x1e4 时 call [eax]（槽0 释放）",
              "end=0x%08x insns=%d direct=%s" % (end, len(ins), " ".join("%x×%d" % kv for kv in sorted(direct.items()))))
    idx = [i.address for i in ins]
    wr = [(i.address, i.mnemonic, i.op_str) for i in ins if i.mnemonic in FLAG_WRITES and i.operands[0].type == cx.X86_OP_MEM
          and i.operands[0].mem.disp == 0xC and i.operands[0].mem.index == 0]
    k = idx.index(0x6F0B20DF)
    rep.check(wr == [(0x6F0B20DF, "or", "dword ptr [ecx + 0xc], eax")] and idx[k - 3] == 0x6F0B20D3
              and [(i.mnemonic, i.op_str) for i in ins[k - 3:k]] == [("mov", "ecx, dword ptr [esi + 0x1e4]"), ("mov", "eax, dword ptr [ecx + 0x10]"), ("or", "eax, 2")],
              "体内 +0xc 写站唯一：`mov ecx,[esi+0x1e4]`→`mov eax,[ecx+0x10]`→`or eax,2`→`or [ecx+0xc],eax` @0x6f0b20df——this 指向内帧（字节 8B8EE40100008B411083C80209410C）；对 [esi+0xc]（按钮自身）零写",
              "got=%s prev=%s" % (wr, ["%s %s" % (i.mnemonic, i.op_str) for i in ins[k - 3:k]]))
    k2 = idx.index(0x6F0B20C8)
    st = [(i.address, i.operands[0].mem.disp, i.op_str) for i in ins if i.mnemonic == "mov" and i.operands[0].type == cx.X86_OP_MEM
          and i.operands[0].mem.index == 0 and 0x1E4 <= i.operands[0].mem.disp <= 0x1F4]
    rep.check(st == [(0x6F0B2062, 0x1E4, "dword ptr [esi + 0x1e4], 0"), (0x6F0B206C, 0x1E8, "dword ptr [esi + 0x1e8], 0"),
                     (0x6F0B2078, 0x1EC, "dword ptr [esi + 0x1ec], 0"), (0x6F0B208A, 0x1F0, "dword ptr [esi + 0x1f0], 0"),
                     (0x6F0B2094, 0x1F4, "dword ptr [esi + 0x1f4], 0"), (0x6F0B20C8, 0x1E4, "dword ptr [esi + 0x1e4], edi")]
              and [(i.mnemonic, i.op_str) for i in ins[k2 - 3:k2 + 1]] == [("push", "1"), ("push", "ebx"), ("lea", "ecx, [edi + 0xb4]"), ("mov", "dword ptr [esi + 0x1e4], edi")]
              and ins[k2 + 1].mnemonic == "call" and ins[k2 + 1].operands[0].imm == 0x6F0BD750 and ins[idx.index(0x6F0B20A9)].op_str == "dword ptr [edi + 4]",
              "ctor 序：+0x1e4..+0x1f4 先清零（5 站）→建子帧（edi）→`inc [edi+4]` @0x6f0b20a9 引用＋1→SetAllPoints(edi+0xb4, 按钮锚 ebx=esi+0xb4, 1) 与 `mov [esi+0x1e4],edi` @0x6f0b20c8→槽习语",
              "stores=%s" % [(hex(a), hex(d)) for a, d, s in st])
    i2, end2 = sweep(md, img, 0x6F0AAAC0, True)
    rep.check(end2 == 0x6F0AAB34 and len(i2) == 35 and (i2[-1].address, i2[-1].mnemonic, i2[-1].op_str) == (0x6F0AAB31, "ret", "0xc")
              and not [i for i in i2 if i.mnemonic in FLAG_WRITES and i.operands[0].type == cx.X86_OP_MEM and i.operands[0].mem.disp == 0xC and i.operands[0].mem.index == 0]
              and calls_of(i2, 0x6F0AAAC0, end2)[0] == {0x6F056AF0: 1, 0x6F0BDDC0: 1},
              "基 ctor FUN_6f0aaac0 体域 [0x6f0aaac0, 0x6f0aab34)：35 条指令、末条 ret 0xc；体内 +0xc 零写；直调＝FUN_6f056af0／FUN_6f0bddc0",
              "end=0x%08x insns=%d" % (end2, len(i2)))
    rep.note("边界：按钮自身 +0xc 的终态读数（不含位 1）由 D 节执行台给出；基 ctor 更深层未静态展开。")


# ---------------------------------------------------------------- C
def synth_str(m, s):
    """内联串对象节点：节点 +0x1c → C 串（FUN_6f0516f0 读法 `[obj+8]→[node+0x1c]`）。返回节点地址（写入对象 +0x8）。"""
    node, buf = m.alloc(0x20), m.alloc(len(s) + 1)
    m.mu.mem_write(buf, s.encode("latin-1") + b"\0")
    w32(m, node + 0x1C, buf)
    return node


def blank(m, size=0x400):
    d = m.alloc(size)
    m.mu.mem_write(d, bytes(size))
    return d


def argb8(rgba):
    """apply 色打包：(int)(float32(c)×255.0f) 逐分量截断（cvttss2si），A<<24|R<<16|G<<8|B。"""
    return (int(f32(f32(rgba[0]) * f32(255.0))) << 24 | int(f32(f32(rgba[1]) * f32(255.0))) << 16
            | int(f32(f32(rgba[2]) * f32(255.0))) << 8 | int(f32(f32(rgba[3]) * f32(255.0)))) & 0xFFFFFFFF


def height_of(m, frame):
    """FUN_6f0999d0(帧) 返回 float 于 ST(0)。"""
    m.call(0x6F0999D0, ecx=frame)
    return st0(m)


def section_c(dll_path, rep):
    rep.head("\n## C. Q1 写方：EDITBOX 属性→定义侧→apply[10] FUN_6f0937d0 真字节（EditTextHeight／色／内缩／边距／文本／字数＋EditTextFrame 通道）")
    m = boot(dll_path, rep)
    flog = init_default_fonts(m)
    sp, ml, calls, ents = [], [], [], []
    eb, parent = build_editbox(m, sp, ml)
    f254, f258, f25c, f260, f264, f268 = (r32(m, eb + o) for o in (0x254, 0x258, 0x25C, 0x260, 0x264, 0x268))
    six = {0x258: f258, 0x254: f254, 0x25C: f25c, 0x264: f264, 0x268: f268, 0x260: f260}
    cont, selfl = r32(m, eb + 0x250) + 0xB4, eb + 0xB4

    def rec(name, n, eax=None):
        def impl(mc, ab):
            calls.append((name, mc.mu.reg_read(xr.UC_X86_REG_ECX), mc.mu.reg_read(xr.UC_X86_REG_EDX),
                          [r32(mc, ab + 4 * k) for k in range(n)]))
            return n, 0 if eax is None else eax(mc)
        return impl

    # 与字体/文字无关的装配叶子替身（仅记录实参）；走查链 6f0937d0→6f092c50→6f092e70→6f092a90→6f0959a0→6f09ce60 与
    # EditTextFrame 走查 6f095a50→[6f092fd0 TEXT apply]→基座 全部真字节
    m.add_func_hook(0x6F080680, rec("6f080680", 0))
    m.add_func_hook(0x6F0BE300, rec("6f0be300", 1))
    for a, n in ((0x6F095840, 0), (0x6F095B20, 2), (0x6F096A70, 0), (0x6F0956B0, 0), (0x6F095930, 0), (0x6F095690, 0),
                 (0x6F095AC0, 0), (0x6F0957B0, 2), (0x6F095AB0, 0)):
        m.add_func_hook(a, rec("6f%08x" % a, n))
    m.add_func_hook(0x6F096AC0, rec("6f096ac0", 0, lambda mc: mc.mu.reg_read(xr.UC_X86_REG_ECX)))  # 串模板解析：未命中恒等（E-0111）
    m.add_func_hook(0x6F0B0260, rec("6f0b0260", 1))    # 焦点（事件/旗标面）
    m.add_func_hook(0x6F0AF1E0, rec("6f0af1e0", 0))    # 初始高亮选区
    for a in (0x6F095A50, 0x6F092FD0, 0x6F092C50, 0x6F092E70, 0x6F092A90, 0x6F0959A0, 0x6F09CE60, 0x6F0A9D30, 0x6F09B8E0):
        m.add_site_hook(a, (lambda aa: lambda mc: ents.append(("%08x" % aa, mc.mu.reg_read(xr.UC_X86_REG_ECX), mc.mu.reg_read(xr.UC_X86_REG_EDX),
                                                              r32(mc, mc.mu.reg_read(xr.UC_X86_REG_ESP) + 4))))(a))

    def run_apply(ed):
        calls.clear(); ents.clear(); sp.clear(); ml.clear(); del flog[:]
        m.call(0x6F0937D0, args=(parent, eb, 0), ecx=ed, edx=eb)

    # 向量 1：仅 EditTextHeight（位 0x20）
    ed = blank(m)
    w32(m, ed + 0x190, 0x20)
    wf32(m, ed + 0x1D4, 0.011)
    run_apply(ed)
    rep.check(all(r32(m, f + 0x34) == bits(0.011) for f in six.values()) and r32(m, eb + 0x24C) == bits(0.011)
              and all(r32(m, f + 0x30) == 0 for f in six.values()),
              "apply 位 0x20（EditTextHeight 0.011）→FUN_6f0b0500：{+0x258,+0x254,+0x25c,+0x264,+0x268,+0x260}+0x34＝0.011、编辑框 +0x24c＝0.011；字体柄 +0x30 不动",
              "+0x34=%s eb+0x24c=%s" % ([hex(r32(m, f + 0x34)) for f in six.values()], hex(r32(m, eb + 0x24C))))
    rep.check(bits(height_of(m, f254)) == bits(0.011), "FUN_6f0999d0(+0x254)＝0.011（自身字号 >0 分支）", "got=0x%08x" % bits(height_of(m, f254)))
    n9d30 = sum(1 for e in ents if e[0] == "6f0a9d30")
    n98e0 = sum(1 for e in ents if e[0] == "6f09b8e0")
    rep.check([e[1:] for e in ents if e[0] == "6f09ce60"] == [] and n9d30 == 5 and n98e0 == 6,
              "向量 1 走查：基座→FRAME 施加→FUN_6f0959a0(ed,编辑框)（ed+0x50 位 2 未置 ⇒ 零 SetFont）；字号变更广播 CTextFrame 槽32 FUN_6f0a9d30 ×5＋基广播 FUN_6f09b8e0 ×6（+0x264 高亮帧走基广播）",
              "setFont=%s n9d30=%d n98e0=%d" % ([e[1:] for e in ents if e[0] == "6f09ce60"], n9d30, n98e0))
    run_apply(ed)
    rep.check(sum(1 for e in ents if e[0] == "6f0a9d30") == 0 and sum(1 for e in ents if e[0] == "6f09b8e0") == 0,
              "同值重复施加：FUN_6f09cea0 变值才写 ⇒ 零广播")
    # 向量 2：边距／内缩／文字色／光标色／文本／字数／焦点／初始高亮（位 1|2|4|8|0x10|0x40；尾段 +0x1e8/+0x1ec）
    port, hello = m.alloc(8), m.alloc(8)
    m.mu.mem_write(port, b"PORT\0")
    m.mu.mem_write(hello, b"HELLO\0")
    ed = blank(m)
    w32(m, ed + 0x190, 0x5F)
    for o, v in ((0x198, 0.009), (0x19C, 0.01), (0x1A0, 0.002)):
        wf32(m, ed + o, v)
    for o, v in zip((0x1A4, 0x1A8, 0x1AC, 0x1B0), (1.0, 0.8, 0.5, 0.25)):
        wf32(m, ed + o, v)
    for o, v in zip((0x1B4, 0x1B8, 0x1BC, 0x1C0), (0.5, 1.0, 0.0, 0.0)):
        wf32(m, ed + o, v)
    w32(m, ed + 0x194, port)
    w32(m, ed + 0x1D8, 5)
    w32(m, ed + 0x1E8, 1)
    w32(m, ed + 0x1EC, 1)
    run_apply(ed)
    want_text, want_cursor = argb8((1.0, 0.8, 0.5, 0.25)), argb8((0.5, 1.0, 0.0, 0.0))
    rep.check(r32(m, f254 + 0x1F4) == want_text == 0xFFCC7F3F and r32(m, f258 + 0x1F4) == want_cursor == 0x7FFF0000,
              "apply 位 4（EditTextColor A,R,G,B=(1,0.8,0.5,0.25)）→FUN_6f0b04d0 写 +0x254 与 +0x258 主色 0xFFCC7F3F；位 8（EditCursorColor）→FUN_6f0b0210 随后覆写 +0x258 为 0x7FFF0000（A<<24|R<<16|G<<8|B，各分量 (int)(c×255)）",
              "f254=%08X f258=%08X" % (r32(m, f254 + 0x1F4), r32(m, f258 + 0x1F4)))
    rep.check(cstr(m, r32(m, eb + 0x1E4)) == "PORT" and r32(m, eb + 0x1E8) == 4 and r32(m, eb + 0x1F0) == 5
              and r32(m, f254 + 0x1E4) == 4 and cstr(m, r32(m, f254 + 0x1E8) or 0) == "PORT",
              "apply 位 0x10（EditText，FUN_6f0b0450(…,1)→槽66→+0x254 文本）＋位 0x40（EditMaxChars 5→+0x1f0）：+0x1e8=4、+0x254 文本=\"PORT\"")
    rep.check([c for c in calls if c[0] in ("6f0b0260", "6f0af1e0")] == [("6f0b0260", eb, 1, [1]), ("6f0af1e0", eb, 1, [])],
              "尾段：def+0x1e8≠0→FUN_6f0b0260(编辑框,1)（焦点）；def+0x1ec≠0→FUN_6f0af1e0(编辑框)（初始高亮）", "got=%s" % ([c for c in calls if c[0] in ("6f0b0260", "6f0af1e0")],))
    rep.check(r32(m, eb + 0x220) == bits(0.009) and r32(m, eb + 0x224) == bits(0.01) and r32(m, eb + 0x228) == bits(0.002),
              "位 1 EditBorderSize→+0x220；位 2 EditTextOffset→+0x224/+0x228")
    B = lambda x: bits(0.0 if x == 0 else x)  # noqa: E731
    b, ix, iy = f32(0.009), f32(0.01), f32(0.002)
    L = lambda f, a, r, t, x, y: (f + 0xB4, a, r, t, bits(x), bits(y), 1)  # noqa: E731
    C = lambda a, t, x, y: (cont, a, selfl, t, bits(x), bits(y), 1)  # noqa: E731  容器锚←自身
    first = [C(0, 0, b, -b), L(f260, 5, selfl, 5, f32(-b - f32(0.005)), 0.0), C(8, 8, -b, b),
             C(0, 0, f32(ix + b), -b), L(f260, 5, selfl, 5, f32(-b - f32(0.005)), 0.0), C(8, 8, -b, f32(iy + b))]
    second = [L(f254, 3, cont, 3, 0, 0)]
    slot = [L(f258, 3, cont, 3, 0, 0), L(f25c, 3, cont, 3, 0, 0), L(f264, 3, cont, 3, 0, 0), L(f264, 5, cont, 3, 0, 0),
            L(f268, 6, selfl, 0, 0, 0)]
    rep.check(len(sp) == 13 and sp[0:3] == first[0:3] and sp[3] == second[0] and sp[4:7] == first[3:6] and sp[7] == second[0] and sp[8:] == slot,
              "位 1→FUN_6f0b01f0→UpdateTextInset(0) 四站：(ix+b,−b)／(−b−0.005,0)／(−b, iy+b)／+0x254 LEFT；位 2→FUN_6f0b05b0→同四站重算；位 0x10→槽66 五站",
              "n=%d" % len(sp))
    rep.check(len(ml) == 1 and ml[0][:3] == (0x11110000, 4, bits(0.011)) and ml[0][4] == 0xC000,
              "槽66 测宽实参（apply 位 0x10 时字号已是 0.011）：柄＝槽0 缺省柄／len=游标 4／高 0.011／旗标 0xC000", "got=%s" % (ml,))
    # 向量 3：EditTextFrame 通道（祖先链同名 TEXT 定义施加于 +0x254）
    anc = blank(m)
    w32(m, anc + 0x24, synth_str(m, "MyEditBoxText"))
    w32(m, anc + 0x2C, 6)       # 帧型 6＝TEXT（分发表 0x6f95a4a0[6]＝FUN_6f092fd0，E-0168/E-0188）
    w32(m, anc + 0x38, 1)       # ≠0：跳过走查器 SetName 支
    font_node = synth_str(m, "MasterFont")
    w32(m, anc + 0x7C, font_node)
    w32(m, anc + 0x50, 4)       # FrameFont 已解析位（FUN_6f0959a0 门）
    wf32(m, anc + 0x8C, 0.011)
    w32(m, anc + 0x94, 0)
    w32(m, anc + 0x190, 0x63)   # 字号｜文字色｜JustH｜JustV
    wf32(m, anc + 0x194, 0.013)
    for o, v in zip((0x198, 0x19C, 0x1A0, 0x1A4), (0.5, 0.8, 0.6, 0.4)):
        wf32(m, anc + o, v)
    w32(m, anc + 0x1F4, 1)
    w32(m, anc + 0x1F8, 0)
    w32(m, anc + 0x1E8, hello)
    ed = blank(m)
    w32(m, ed + 0x1E4, synth_str(m, "MyEditBoxText"))
    node = m.alloc(0x10)
    w32(m, node, 0, 0, 0, anc)
    w32(m, ed + 0x44, node)
    rep.check(r32(m, 0x6F95A4A0 + 4 * 6) == 0x6F092FD0 and r32(m, 0x6F95A4A0 + 4 * 10) == 0x6F0937D0, "分发表 0x6f95a4a0[6]＝FUN_6f092fd0（TEXT）、[10]＝FUN_6f0937d0（EDITBOX）")
    jh = []
    m.add_site_hook(0x6F0A9FC0, lambda mc: jh.append((mc.mu.reg_read(xr.UC_X86_REG_ECX), r32(mc, mc.mu.reg_read(xr.UC_X86_REG_ESP) + 4))))
    run_apply(ed)
    sf = [(e[0], e[1], cstr(m, e[3]) if e[0] == "6f09ce60" else e[2]) for e in ents if e[0] in ("6f095a50", "6f092fd0", "6f09ce60")]
    rep.check(r32(m, node + 8) == 1 and r32(m, ed + 0x1F0) == anc, "FUN_6f084eb0：EditTextFrame 名经祖先链(def+0x44)同名且帧型 6 的子定义命中→节点 +0x8=1（已消费）、def+0x1f0＝该 TEXT 定义")
    rep.check(sf == [("6f095a50", anc, eb), ("6f092fd0", anc, f254), ("6f09ce60", f254, "MasterFont")],
              "尾段：def+0x1f0≠0→走查器 FUN_6f095a50(TEXT 定义,编辑框,(第2参,+0x254,第3参))→TEXT apply(edx=+0x254)→基座→FRAME 施加→FUN_6f0959a0(TEXT 定义,+0x254)→SetFont(+0x254,名)",
              "got=%s" % ([(e[0], hex(e[1])) for e in sf],))
    rep.check(r32(m, f254 + 0x30) == 0x11110000 and r32(m, f254 + 0x34) == bits(0.013) and r32(m, f254 + 0x1F4) == argb8((0.5, 0.8, 0.6, 0.4))
              and r32(m, f254 + 0x21C) == 0 and r32(m, f254 + 0x220) == 0 and cstr(m, r32(m, f254 + 0x1E8) or 0) == "HELLO",
              "EditTextFrame 施加终态：+0x254 柄＝该 FrameFont／字号＝FontHeight 0.013／主色 0x%08X／JustV＝0／JustH 被尾段 FUN_6f0a9fc0(+0x254,0) 强制 0（TEXT 定义给 1）／文本=\"HELLO\"" % argb8((0.5, 0.8, 0.6, 0.4)),
              "h30=%x s34=%x col=%08X jv=%d jh=%d text=%r" % (r32(m, f254 + 0x30), r32(m, f254 + 0x34), r32(m, f254 + 0x1F4),
                                                             r32(m, f254 + 0x21C), r32(m, f254 + 0x220), cstr(m, r32(m, f254 + 0x1E8) or 0)))
    rep.check(flog[-1] == ("6f17f870", "MasterFont", 0, bits(0.011)) and jh == [(f254, 1), (f254, 0)],
              "建字体实参：(名 MasterFont, 旗标 0, 高 0.011)；JustH 写站序列＝TEXT apply FUN_6f0a9fc0(+0x254,1)→尾段 FUN_6f0a9fc0(+0x254,0)", "got=%s jh=%s" % (flog[-1], [(hex(a), v) for a, v in jh]))
    rep.check(m.call(0x6F0999B0, ecx=f254)[0] == 0x11110000, "FUN_6f0999b0(+0x254)＝自身柄 0x11110000（自身柄分支）")
    # 向量 4：CEditBox 字体转发器 FUN_6f0b0350(编辑框,名,字号,旗标)→8 内建帧 SetFont（柄写方；不写 +0x34）
    eight = {o: r32(m, eb + o) for o in (0x254, 0x258, 0x25C, 0x260, 0x264, 0x268, 0x26C, 0x270)}
    name = m.alloc(8)
    m.mu.mem_write(name, b"ChatFont\0")
    del flog[:]
    ents.clear()
    m.call(0x6F0B0350, args=(name, bits(0.015), 0), ecx=eb)
    rep.check(all(r32(m, f + 0x30) == 0x11110000 for f in eight.values()) and r32(m, f264 + 0x30) == 0x11110000
              and r32(m, f254 + 0x34) == bits(0.013) and flog == [("6f17f870", "ChatFont", 0, bits(0.015))] * 8
              and [(e[1], e[3]) for e in ents if e[0] == "6f09ce60"] == [(f, name) for f in eight.values()],
              "FUN_6f0b0350(编辑框,\"ChatFont\",0.015,0)：{+0x254,+0x258,+0x25c,+0x260,+0x264,+0x268,+0x26c,+0x270} 逐帧 FUN_6f09ce60(帧,名,字号,旗标)→+0x30＝柄；+0x34 不动",
              "fonts=%d setfont=%s" % (len(flog), [hex(e[1]) for e in ents if e[0] == "6f09ce60"]))
    for flags, want in ((0, 0), (1, 1), (2, 2), (3, 3), (0x40, 0), (0xFF, 3)):
        del flog[:]
        m.call(0x6F0B0350, args=(name, bits(0.015), flags), ecx=eb)
        rep.check(len(flog) == 8 and all(t[2] == want for t in flog), "旗标重映射 FUN_6f099ac0：dl 位0→1、位1→2（旗标 0x%02X→0x%X）" % (flags, want),
                  "got=%s" % (sorted(set(t[2] for t in flog)),))
    # 向量 5：编辑框自身 SetFont——柄只落编辑框自身，字号不写，内建帧无广播（⇒ +0x254 取字体仍走父链，D 节）
    sp.clear(), ml.clear(), ents.clear()
    del flog[:]
    eb5, _ = build_editbox(m, sp, ml)
    nine5 = {o: r32(m, eb5 + o) for o in (0x250, 0x254, 0x258, 0x25C, 0x260, 0x264, 0x268, 0x26C, 0x270)}
    m.call(0x6F09CE60, args=(name, bits(0.015), 0), ecx=eb5)
    st5 = {o: (r32(m, f + 0x30), r32(m, f + 0x34)) for o, f in nine5.items()}
    rep.check(r32(m, eb5 + 0x30) == 0x11110000 and r32(m, eb5 + 0x34) == 0 and set(st5.values()) == {(0, 0)}
              and flog == [("6f17f870", "ChatFont", 0, bits(0.015))] and [e[1] for e in ents if e[0] == "6f09ce60"] == [eb5],
              "FUN_6f09ce60(编辑框,\"ChatFont\",0.015,0) 直调：只写编辑框自身柄（+0x30），字号 +0x34 不写；{+0x250,+0x254,+0x258,+0x25c,+0x260,+0x264,+0x268,+0x26c,+0x270} 九内建帧柄/字号全 0（无广播）；建字体 1 次",
              "self=(柄 %x, 字号 %x) 内建帧(柄,字号)集合=%s flog=%s" % (r32(m, eb5 + 0x30), r32(m, eb5 + 0x34), sorted(set(st5.values())), flog))
    # 向量 6：EDITBOX 定义带 FrameFont 位（ed+0x50 位 2、+0x7c 名、+0x8c 高、+0x94 旗标）→ apply[10] 全链
    sp.clear(), ml.clear(), ents.clear()
    del flog[:]
    ed6 = blank(m)
    w32(m, ed6 + 0x7C, synth_str(m, "SelfFont"))
    w32(m, ed6 + 0x50, 4)
    wf32(m, ed6 + 0x8C, 0.015)
    w32(m, ed6 + 0x94, 0)
    m.call(0x6F0937D0, args=(parent, eb5, 0), ecx=ed6, edx=eb5)
    f254_5 = r32(m, eb5 + 0x254)
    st6 = {o: (r32(m, f + 0x30), r32(m, f + 0x34)) for o, f in nine5.items()}
    rep.check([e[0] for e in ents if e[0] in ("6f092c50", "6f092e70", "6f092a90", "6f0959a0", "6f09ce60")] == ["6f092c50", "6f092e70", "6f092a90", "6f0959a0", "6f09ce60"]
              and [(e[1], e[2]) for e in ents if e[0] == "6f0959a0"] == [(ed6, eb5)] and [(e[1], cstr(m, e[3])) for e in ents if e[0] == "6f09ce60"] == [(eb5, "SelfFont")]
              and r32(m, f254_5 + 0x30) == 0 and r32(m, f254_5 + 0x34) == 0 and set(st6.values()) == {(0, 0)}
              and flog == [("6f17f870", "SelfFont", 0, bits(0.015))] and m.call(0x6F0999B0, ecx=f254_5)[0] == 0x11110000,
              "EDITBOX 定义带 FrameFont 位：apply[10]→FUN_6f092c50→6f092e70→6f092a90→FUN_6f0959a0(ed,编辑框)→SetFont(编辑框,\"SelfFont\")——柄只落编辑框自身；内建帧（含 +0x254）柄/字号仍 0，FUN_6f0999b0(+0x254) 经父链取到编辑框柄（替身清单约束下链内无槽31/32 广播）",
              "trace=%s flog=%s" % ([e[0] for e in ents if e[0] in ("6f092c50", "6f092e70", "6f092a90", "6f0959a0", "6f09ce60")], flog))
    rep.stubs.append("C：6f095840/6f095b20/6f096a70/6f0956b0/6f095930/6f095690/6f095ac0/6f0957b0/6f095ab0（FRAME 施加内与字体无关的子体）、6f080680、6f0be300、"
                     "6f096ac0（串模板解析→恒等）、6f0b0260（焦点）、6f0af1e0（初始高亮）为记录实参的替身；定义侧记录为合成（字段偏移取自 E-0224/E-0085）")


# ---------------------------------------------------------------- D
def frame(m, parent):
    """真基础帧（FUN_6f097050 构造，vtable 0x6f95a5c0；栈参＝父帧，ctor 内经 SetParent 挂链；仅作父链载体，不参与命中）。"""
    f = m.alloc(0x180)
    m.call(0x6F097050, args=(parent, 0, 0), ecx=f)
    return f


def synth_font_handle(m, face_px, env):
    """合成字体柄：柄 +0x20→CGxFont、CGxFont+0x1b0＝面像素高（uint）；DAT_6fbbd358＝环境输入（Y 轴分辨率缩放因子 int，BSS）。"""
    h, g = m.alloc(0x40), m.alloc(0x200)
    w32(m, h + 0x20, g)
    w32(m, g + 0x1B0, face_px)
    w32(m, 0x6FBBD358, env)
    return h


def section_d(dll_path, rep):
    rep.head("\n## D. Q3 字体父链 FUN_6f0999d0／6f0999b0 分支真字节＋缺省档槽初始化 FUN_6f175e20→6f175da0＋CTextButtonFrame ctor FUN_6f0b2010")
    m = boot(dll_path, rep)
    flog = init_default_fonts(m)
    rep.check(r32(m, 0x6FBE3B74) == 0x11110000 and r32(m, 0x6FBE3B78) == 0x11110000,
              "缺省档槽表 DAT_6fbe3b74[0]/[1]＝FUN_6f17f870 返回柄（槽 0＝父链终点柄，FUN_6f175f00 取 [ecx*4+表]，父链恒 ecx=0）",
              "slot0=%x slot1=%x" % (r32(m, 0x6FBE3B74), r32(m, 0x6FBE3B78)))
    root, mid, leaf = frame(m, 0), None, None
    mid = frame(m, root)
    leaf = frame(m, mid)
    rep.check(r32(m, root + 0x20) == 0 and r32(m, mid + 0x20) == root and r32(m, leaf + 0x20) == mid
              and r32(m, root + 0x30) == 0 and r32(m, root + 0x34) == 0, "真 CFrame ctor：+0x20 父指针成链（根父 0）、根自身柄/字号 0")

    def both(f):
        return bits(height_of(m, f)), m.call(0x6F0999B0, ecx=f)[0]

    rep.check(both(leaf) == (0x3C449BA6, 0x11110000),
              "分支 根缺省：链上柄/字号全 0 → 高＝DAT_6f96439c[0] 0.02×0.6＝0.012（bits 0x3C449BA6；FUN_6f175f10→FUN_6f78a2d0 y×0.6）；柄＝DAT_6fbe3b74[0]",
              "got=(%08X,%x)" % both(leaf))
    wf32(m, leaf + 0x34, 0.011)
    rep.check(both(leaf) == (bits(0.011), 0x11110000), "分支 自身字号 >0：返回 +0x34（柄与字号两条链彼此独立：柄仍走父链→槽 0）")
    wf32(m, leaf + 0x34, -1.0)
    rep.check(bits(height_of(m, leaf)) == 0x3C449BA6, "自身字号 ≤0（−1.0）视同未设 → 下行")

    def hexp(px, env):  # FUN_6f0cf000：uint→f32 相除（divss），FUN_6f17fb40 再 ×0.6
        return f32(f32(f32(float(px)) / f32(float(env))) * f32(0.6))

    for px, env in ((17, 600), (17, 768), (24, 1080), (13, 600)):
        H = synth_font_handle(m, px, env)
        w32(m, leaf + 0x30, H)
        rep.check(both(leaf) == (bits(hexp(px, env)), H),
                  "分支 自身柄≠0 且字号 ≤0：高＝FUN_6f17fb40(柄)＝面像素高 %d÷DAT_6fbbd358 %d×0.6＝%r；柄＝自身柄" % (px, env, hexp(px, env)),
                  "got=(%08X,%x)" % both(leaf))
    w32(m, leaf + 0x30, 0)
    wf32(m, mid + 0x34, 0.013)
    rep.check(both(leaf) == (bits(0.013), 0x11110000), "分支 父递归：父字号 0.013 → 0.013；柄父链无 → 槽 0")
    H2 = synth_font_handle(m, 17, 600)
    w32(m, mid + 0x30, H2)
    rep.check(both(leaf) == (bits(0.013), H2), "柄取最近祖先柄 H2；高仍取父字号 0.013（两链独立）")
    wf32(m, mid + 0x34, 0.0)
    rep.check(both(leaf) == (bits(hexp(17, 600)), H2), "父字号 0 → 父走柄分支：高＝FUN_6f17fb40(H2)")
    w32(m, mid + 0x30, 0)
    H3 = synth_font_handle(m, 24, 1080)
    w32(m, root + 0x30, H3)
    rep.check(both(leaf) == (bits(hexp(24, 1080)), H3), "根帧柄≠0：递归止于根帧柄分支（不到全局槽表）")
    w32(m, root + 0x30, 0)
    rep.check(both(leaf) == (0x3C449BA6, 0x11110000), "根帧柄/字号 0：递归至父指针 0 → 全局槽表（屏缺省档不取任何屏对象字段）")
    for va, hexb in ((0x6F175E88, "3D1E040000"), (0x6F175E91, "3D04040000"), (0x6F175E98, "3D10040000"), (0x6F175E9F, "3D12040000"),
                     (0x6F175EF0, "3D04080000"), (0x6F175EA6, "B901000000"), (0x6F175EF7, "33C9")):
        got = bytes(m.mu.mem_read(va, len(hexb) // 2)).hex().upper()
        rep.check(got == hexb, "FUN_6f175e20 静态字节 0x%08x（LANGID 判别：0x41e/0x404/0x411/0x412/0x804→1，其余→0）" % va, "got=%s" % got)
    for langid, want in ((0, 0), (0x409, 0), (0x804, 1), (0x404, 1), (0x411, 1), (0x412, 1), (0x41E, 1), (0x410, 0), (0x413, 0)):
        m2 = boot(dll_path, Report())
        log = init_default_fonts(m2, langid=langid)
        rep.check([t for t in log if t[0] == "6f0da200"] == [("6f0da200", want)]
                  and [t for t in log if t[0] == "6f17f870"] == [("6f17f870", "FRIZQT__.TTF", 0, 0x3C449BA6)] * 2
                  and r32(m2, 0x6FBE3B74) == r32(m2, 0x6FBE3B78) == 0x11110000,
                  "FUN_6f175e20 LANGID=0x%03X → FUN_6f0da200(%d)；槽 0/槽 1 两次 FUN_6f17f870(\"FRIZQT__.TTF\",0,0.02×0.6)" % (langid, want),
                  "got=%s" % (log,))
    m2 = boot(dll_path, Report())
    log = init_default_fonts(m2, langid=0x804, has_config=False)
    rep.check([t for t in log if t[0] == "6f0da200"] == [("6f0da200", 0)], "无 config.txt（FUN_6f18ae80 返 0）→ 不读 LANGID → FUN_6f0da200(0)", "got=%s" % (log,))
    rep.stubs.append("D：字体柄对象合成（柄+0x20→CGxFont、+0x1b0 面像素高；DAT_6fbbd358 探针置环境值）；FUN_6f175e20 叶子替身同 B；命中测试的帧矩形为合成布局结果（+0x108/+0xb4 域四边＋有效位）")
    # CTextButtonFrame ctor
    m.add_func_hook(0x6F0BD630, ret0(1))
    ents = []
    m.add_site_hook(0x6F0BD750, lambda mc: ents.append((mc.mu.reg_read(xr.UC_X86_REG_ECX),
                                                       r32(mc, mc.mu.reg_read(xr.UC_X86_REG_ESP) + 4), r32(mc, mc.mu.reg_read(xr.UC_X86_REG_ESP) + 8))))
    parent = new_parent(m)
    btn = m.alloc(0x200)
    m.call(0x6F0B2010, args=(parent, 0, 0), ecx=btn)
    inner = r32(m, btn + 0x1E4)
    rep.check(r32(m, btn) == 0x6F95BF60 and r32(m, inner) == VT["CTextFrame"] and r32(m, inner + 0x20) == btn and r32(m, inner + 4) == 2
              and ents == [(inner + 0xB4, btn + 0xB4, 1)],
              "FUN_6f0b2010(按钮,父,0,0)：+0x1e4＝CTextFrame 内建文字帧（父＝按钮自身、+4 引用计数终值 2＝ctor 挂链后显式 inc）、SetAllPoints(内帧,按钮,1) 真字节",
              "vt=0x%08x inner_vt=0x%08x parent=0x%08x ref=%d ents=%s" % (r32(m, btn), r32(m, inner), r32(m, inner + 0x20), r32(m, inner + 4),
                                                                       [(hex(a), hex(b), c) for a, b, c in ents]))
    fc, f10 = r32(m, inner + 0xC), r32(m, inner + 0x10)
    rep.check(fc & 2 == 2 and fc & f10 == f10 and r32(m, btn + 0xC) & 2 == 0,
              "ctor 习语真义：[内帧+0xc] |= [内帧+0x10] | 2（位 1 置位于内帧旗标字；按钮帧自身 +0xc 不含位 1）——M-TEXT-W「inner+0x30|=inner+0x34|2」偏移勘正",
              "inner+0xc=%08x inner+0x10=%08x btn+0xc=%08x" % (fc, f10, r32(m, btn + 0xC)))
    rep.check(r32(m, inner + 0x21C) == 0 and r32(m, inner + 0x220) == 0 and r32(m, inner + 0x1F4) == 0xFFFFFFFF
              and r32(m, inner + 0x30) == 0 and r32(m, inner + 0x34) == 0,
              "内建文字帧初值：JustV(+0x21c)=0(TOP)／JustH(+0x220)=0(LEFT)／主色 0xFFFFFFFF／柄 0／字号 0（ctor FUN_6f0a9000 显式写 0 ⇒ E-0224「JustV 缺省 Top 推断级」闭合候选）",
              "jv=%d jh=%d col=%08X" % (r32(m, inner + 0x21C), r32(m, inner + 0x220), r32(m, inner + 0x1F4)))
    rep.check(m.call(0x6F0B2470, ecx=btn)[0] == inner and [r32(m, btn + o) for o in range(0x1E8, 0x1F8, 4)] == [0] * 4,
              "FUN_6f0b2470(按钮)＝[+0x1e4] 内建文字帧；+0x1e8..+0x1f4 清零")
    # 位 1 语义：命中测试 FUN_6f0996e0(帧,点) 对置位帧恒返 0
    pt = m.alloc(0x40)
    bare = m.call(0x6F0A9560, args=(0,), ecx=parent, edx=0)[0]   # 独立 CTextFrame（工厂 FUN_6f0a9560(ecx=父,edx,栈 1) 返回新帧）作对照

    def rect(f):  # 合成布局结果：[帧+0x108]≠0＋矩形 [0,1]×[0,1]（点包含体 FUN_6f0bd460 读 帧+b4 的 +0x44/+0x48/+0x4c/+0x50，+0x54≠0 有效）
        w32(m, f + 0x108, 1)
        w32(m, f + 0xB4 + 0x54, 1)
        wf32(m, f + 0xB4 + 0x44, 0.0)
        wf32(m, f + 0xB4 + 0x48, 0.0)
        wf32(m, f + 0xB4 + 0x4C, 1.0)
        wf32(m, f + 0xB4 + 0x50, 1.0)

    rect(bare)
    rect(inner)
    m.call(0x6F09D450, ecx=parent)
    m.call(0x6F09D450, ecx=btn)
    m.call(0x6F09D450, ecx=inner)
    m.call(0x6F09D450, ecx=bare)
    hid = (r32(m, inner + 0xB0) & 3, r32(m, bare + 0xB0) & 3)
    a_on = m.call(0x6F0996E0, args=(pt,), ecx=inner)[0]
    w32(m, inner + 0xC, r32(m, inner + 0xC) & ~2)
    a_on2 = m.call(0x6F0996E0, args=(pt,), ecx=inner)[0]
    w32(m, inner + 0xC, r32(m, inner + 0xC) | 2)
    a_on3 = m.call(0x6F0996E0, args=(pt,), ecx=inner)[0]
    bare_c0 = r32(m, bare + 0xC)
    w32(m, bare + 0xC, bare_c0 & ~2)
    a_off = m.call(0x6F0996E0, args=(pt,), ecx=bare)[0]
    w32(m, bare + 0xC, bare_c0 | 2)
    a_off2 = m.call(0x6F0996E0, args=(pt,), ecx=bare)[0]
    w32(m, bare + 0xC, bare_c0 & ~2)
    a_off3 = m.call(0x6F0996E0, args=(pt,), ecx=bare)[0]
    rep.check(hid == (0, 0) and a_on == 0 and a_on2 == inner and a_on3 == 0 and a_off == bare and a_off2 == 0 and a_off3 == bare,
              "命中测试 FUN_6f0996e0(帧,点)：+0xc 位 1 置位的帧自身不作命中目标（Show 后同一帧：ctor 置位→0、清位→返帧、复置→0；独立 CTextFrame 对照同形）",
              "inner: on=%x cleared=%x reon=%x | 对照 CTextFrame(+0xc 初值 %x): off=%x on=%x off2=%x | +0xb0&3=%s inner=%x bare=%x" % (a_on, a_on2, a_on3, bare_c0, a_off, a_off2, a_off3, hid, inner, bare))
    rep.check(bytes(m.mu.mem_read(0x6F09983E, 4)).hex().upper() == "F6470C02" and bytes(m.mu.mem_read(0x6F099842, 2)).hex().upper() == "7516",
              "静态字节 0x6f09983e `test byte ptr [edi+0xc],2`／0x6f099842 `jne`（子帧遍历后、矩形判定前）")


    # D-x FUN_6f0ca1d0 体形（E-0275② 记作「CScreenFrame ctor 自设 SetFont」）：真字节＝惰性取回 [this+0x168] 的 CMessageFrame 子帧并对其 SetFont，不对 this 设
    for va, hexb in ((0x6F0CA1E6, "83BE68010000"), (0x6F0CA1F4, "68F4010000"), (0x6F0CA23E, "8B411083C80209410C"), (0x6F0CA25D, "B910D4956F"),
                     (0x6F0CA276, "C704248FC2753C"), (0x6F0CA287, "8B8668010000"), (0x6F0A7F1D, "6835010000"), (0x6F0A7F22, "6834B0956F"),
                     (0x6F0A7F27, "68B4010000"), (0x6F0A7F5E, "C20400")):
        got = bytes(m.mu.mem_read(va, len(hexb) // 2)).hex().upper()
        rep.check(got == hexb, "D-x 静态字节 0x%08x" % va, "got=%s" % got)
    tg = [va + 5 + struct.unpack("<i", m.mu.mem_read(va + 1, 4))[0] for va in (0x6F0CA1FB, 0x6F0CA231, 0x6F0CA24D, 0x6F0CA262, 0x6F0CA27E)]
    rep.check(tg == [0x6F0A7EF0, 0x6F0BD750, 0x6F0A7D10, 0x6F153E10, 0x6F09CE60] and cstr(m, 0x6F95B034) == "CMessageFrame.cpp" and cstr(m, 0x6F95D410) == "FRIZQT__.TTF",
              "D-x 控制流：FUN_6f0ca1d0 → [this+0x168]==0 时 建帧包装 FUN_6f0a7ef0(…,键 0x1f4；分配实参 (0x1b4B, \"CMessageFrame.cpp\", 行 0x135, 0)、ret 4) → 锚装配 FUN_6f0bd750 → 旗标 FUN_6f0a7d10 → "
              "路径 FUN_6f153e10(\"FRIZQT__.TTF\") → SetFont FUN_6f09ce60(子帧,…,0x3c75c28f,0)；返回 [this+0x168]",
              "targets=%s" % ["0x%08x" % t for t in tg])
    host = new_parent(m)
    kid = m.alloc(0x180)
    m.call(0x6F097050, args=(0, 0, 0), ecx=kid)
    ref0, calls, sf = r32(m, kid + 4), {"create": 0}, []

    def create_wrap(mc, ab):   # FUN_6f0a7ef0(ecx,edx=0,栈=键 0x1f4；ret 4)：建帧包装替身 → 真 CFrame ctor 建的帧
        calls["create"] += 1
        return 1, kid

    def build_path2(mc, ab):
        edx = mc.mu.reg_read(xr.UC_X86_REG_EDX)
        mc.mu.mem_write(edx, cstr(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX)).encode("latin-1") + b"\0")
        return 1, 0

    def setfont_log(mc, ab):
        sf.append((mc.mu.reg_read(xr.UC_X86_REG_ECX), cstr(mc, r32(mc, ab)), "%08X" % r32(mc, ab + 4), r32(mc, ab + 8)))
        return 3, 0
    m.add_func_hook(0x6F0A7EF0, create_wrap)
    m.add_func_hook(0x6F153E10, build_path2)
    m.add_func_hook(0x6F09CE60, setfont_log)
    m.add_func_hook(0x6F0A7D10, ret0(1))
    eax, _ = m.call(0x6F0CA1D0, ecx=host)
    rep.check(eax == kid and r32(m, host + 0x168) == kid and sf == [(kid, "FRIZQT__.TTF", "3C75C28F", 0)]
              and r32(m, host + 0x30) == 0 and r32(m, host + 0x34) == 0 and r32(m, kid + 4) == ref0 + 1 and r32(m, kid + 0xC) & 2,
              "D-x FUN_6f0ca1d0(this) 真字节执行：返回 [this+0x168]＝新建子帧；SetFont 只作用于子帧（FRIZQT__.TTF @0x3c75c28f＝0.015f、旗标 0）；"
              "子帧旗标 +0xc 位 1 置位、引用计数 +1；this 自身柄/字号仍 0",
              "got: ret=%x child=%x setfont=%s host(h30=%x s34=%x) child(+0xc=%x ref+%d)" % (eax, r32(m, host + 0x168), sf, r32(m, host + 0x30),
                                                                                          r32(m, host + 0x34), r32(m, kid + 0xC), r32(m, kid + 4) - ref0))
    eax2, _ = m.call(0x6F0CA1D0, ecx=host)
    rep.check(eax2 == kid and calls["create"] == 1 and len(sf) == 1, "D-x 二次调用：子帧已建 ⇒ 不再建帧、不再 SetFont（惰性单例形）", "")
    rep.stubs.append("D-x：FUN_6f0a7ef0 建帧包装（返真 CFrame ctor 建的合成帧）／FUN_6f153e10 路径拼装／FUN_6f0a7d10 旗标体为替身；FUN_6f09ce60 SetFont 为记录替身；FUN_6f0bd750 锚装配走真字节")


# ---------------------------------------------------------------- E
def section_e(dll_path, rep):
    rep.head("\n## E. Q2 展开菜单项：CMenu ctor／AddItem FUN_6f0b2f70→CListBoxItem／项字号·高亮色 FUN_6f0b3740·6f0b3790／apply[21] FUN_6f0945a0／颜色属性解析 FUN_6f08be70")
    m = boot(dll_path, rep)
    init_default_fonts(m)
    m.add_func_hook(0x6F0BD630, ret0(1))
    m.add_func_hook(0x6F096AC0, lambda mc, ab: (0, mc.mu.reg_read(xr.UC_X86_REG_ECX)))  # 串模板解析：未命中恒等
    m.add_func_hook(0x6F092C50, ret0(3))                                                  # CONTROL 基座（与菜单项文字面无关）
    parent = new_parent(m)
    menu = m.alloc(0x220)
    m.call(0x6F0B2DC0, args=(parent, 0, 0), ecx=menu)
    rep.check(r32(m, menu) == 0x6F95C204 and r32(m, menu + 0xB4) == 0x6F95C318 and [r32(m, menu + o) for o in range(0x1E4, 0x1FC, 4)] == [1, 0, 0, 0, 0, 0]
              and r32(m, menu + 0x1FC) == bits(0.02) and r32(m, menu + 0x200) == bits(0.005) and r32(m, menu + 0x204) == 0xFFFFFFFF
              and r32(m, menu + 0x208) == 0 and r32(m, menu + 0x20C) == 0 and r32(m, menu + 0x20) == parent,
              "FUN_6f0b2dc0 CMenu ctor(父,0,0)：+0x1e4=1（需重排）／项高 +0x1fc=0.02／边 +0x200=0.005／高亮色 +0x204=[0x6fb663d4]=0xFFFFFFFF／项字号 +0x208=0／最小宽 +0x20c=0；自身柄/字号 0",
              "vt=0x%08x h30=%x s34=%x" % (r32(m, menu), r32(m, menu + 0x30), r32(m, menu + 0x34)))

    def add(text, index):
        p = m.alloc(len(text) + 1)
        m.mu.mem_write(p, text.encode("latin-1") + b"\0")
        return m.call(0x6F0B2F70, args=(p, index & 0xFFFFFFFF), ecx=menu)[0]

    def items():
        return [r32(m, r32(m, menu + 0x1F4) + 4 * k) for k in range(r32(m, menu + 0x1F0))]

    def state(it):
        fl = r32(m, r32(m, it + 0x1F0))
        return (r32(m, it), r32(m, it + 0x20), r32(m, it + 0x21C), r32(m, it + 0x220), r32(m, it + 0x1F4), r32(m, it + 0x1F8),
                r32(m, it + 0x34), r32(m, it + 0x30), cstr(m, r32(m, it + 0x1E8) or 0), r32(m, it + 0x24), fl & 0x208,
                r32(m, it + 0x1CC) & 0x210, r32(m, it + 0xC) & 2)

    it1, it2 = add("Item One", -2), add("Item Two", -2)
    rep.check(state(it1) == (0x6F95B9DC, menu, 1, 0, 0xFFFFFFFF, 0xFFFFFFFF, 0, 0, "Item One", 1, 0x208, 0x200, 0)
              and state(it2)[:10] == (0x6F95B9DC, menu, 1, 0, 0xFFFFFFFF, 0xFFFFFFFF, 0, 0, "Item Two", 2) and items() == [it1, it2] and r32(m, menu + 0x1E4) == 1,
              "FUN_6f0b2f70(菜单,文本,-2)：新建 CListBoxItem（父＝菜单）→SetText→FUN_6f0b3000：JustV=1／JustH=0／主色 ctor 白／高亮色＝菜单+0x204／菜单字号 +0x208≤0 故字号 0（柄 0⇒父链）／文字旗标 |=0x208／控制旗标置 0x200 清 0x10／序号 +0x24＝位置+1（-2＝尾插）",
              "it1=%s it2=%s items=%s dirty=%d" % (state(it1), state(it2)[:10], [hex(x) for x in items()], r32(m, menu + 0x1E4)))
    m.call(0x6F0B3740, args=(bits(0.011),), ecx=menu)
    it3 = add("Item Three", -2)
    rep.check(r32(m, menu + 0x208) == bits(0.011) and [r32(m, f + 0x34) for f in items()] == [bits(0.011)] * 3,
              "FUN_6f0b3740(菜单,0.011)：+0x208＝0.011 并对既有各项 FUN_6f09cea0；之后新增项 ctor 即取 0.011")
    argbp = m.alloc(4)
    w32(m, argbp, 0xFFFCD211)
    m.call(0x6F0B3790, args=(argbp,), ecx=menu)
    rep.check(r32(m, menu + 0x204) == 0xFFFCD211 and [r32(m, f + 0x1F8) for f in items()] == [0xFFFCD211] * 3,
              "FUN_6f0b3790(菜单,&ARGB)：+0x204＝ARGB 并对既有各项 FUN_6f0aa280（高亮色 +0x1f8）")
    it0 = add("Item Zero", 1)
    rep.check(items() == [it1, it2, it0, it3] and [r32(m, f + 0x24) for f in items()] == [1, 2, 3, 3],
              "FUN_6f0b2f70(菜单,文本,1)：定位插到位置 n+1＝1（数组后移）；+0x24＝n+2 且不随搬移更新",
              "items=%s +0x24=%s" % ([hex(x) for x in items()], [r32(m, f + 0x24) for f in items()]))
    itm = add("Minus One", -1)
    rep.check(items()[0] == itm and r32(m, itm + 0x24) == 1 and bytes(m.mu.mem_read(0x6F0B3082, 6)).hex().upper() == "8B7D0C477906",
              "FUN_6f0b2f70 第三参 n：`mov edi,[ebp+0xc]; inc edi; jns`（0x6f0b3082）⇒ n≥-1 时位置＝n+1（-1＝头插、0＝第 2 位，+0x24＝n+2）；n≤-2 时位置＝count（尾插，+0x24＝count+1）——语料 MenuItem 第二值恒 -2 ⇒ 静态序＝文件序",
              "items=%s itm=%x +0x24=%d bytes=%s" % ([hex(x) for x in items()], itm, r32(m, itm + 0x24), bytes(m.mu.mem_read(0x6F0B3082, 6)).hex().upper()))
    # apply[21]：合成 MENU 定义侧记录
    md_ = blank(m)
    tbl = m.alloc(8 * 3)
    for k, (txt, raw) in enumerate((("Alpha", 0xFFFFFFFE), ("Beta", 0xFFFFFFFE), ("Gamma", 0xFFFFFFFE))):
        p = m.alloc(16)
        m.mu.mem_write(p, txt.encode("latin-1") + b"\0")
        w32(m, tbl + 8 * k, p, raw)
    w32(m, md_ + 0x190, 0x07)
    for o, v in ((0x1A4, 0.014), (0x1B8, 0.011), (0x1BC, 0.009)):
        wf32(m, md_ + o, v)
    for o, v in zip((0x1A8, 0x1AC, 0x1B0, 0x1B4), (1.0, 0.99, 0.827, 0.0705)):
        wf32(m, md_ + o, v)
    w32(m, md_ + 0x198, 3)
    w32(m, md_ + 0x19C, tbl)
    m.call(0x6F0945A0, args=(parent, menu, 0), ecx=md_, edx=menu)
    new = items()[5:]
    rep.check(r32(m, menu + 0x1FC) == bits(0.014) and r32(m, menu + 0x200) == bits(0.009) and r32(m, menu + 0x208) == bits(0.011)
              and [cstr(m, r32(m, f + 0x1E8) or 0) for f in new] == ["Alpha", "Beta", "Gamma"]
              and [r32(m, f + 0x34) for f in new] == [bits(0.011)] * 3,
              "apply[21] FUN_6f0945a0：位 1→+0x1fc←MenuItemHeight 0.014；位 4→+0x200←MenuBorder 0.009（均置需重排）；mask&3→FUN_6f0b3740(MenuFontHeight 0.011)；逐 MenuItem（计数 +0x198／表 +0x19c，步长 8）{串,值}→FUN_6f096ac0→FUN_6f0b2f70(菜单,串,值)",
              "n=%d texts=%s" % (len(items()), [cstr(m, r32(m, f + 0x1E8) or 0) for f in new]))
    rep.check(r32(m, menu + 0x204) == argb8((1.0, 0.99, 0.827, 0.0705)) == 0xFFFCD211 and [r32(m, f + 0x1F8) for f in items()] == [0xFFFCD211] * 8,
              "apply[21] 位 2：A(+0x1a8)<<24|R(+0x1ac)<<16|G(+0x1b0)<<8|B(+0x1b4)→FUN_6f0b3790（语料值 0.99 0.827 0.0705 1.0 ⇒ A=FF R=FC G=D2 B=11 ⇒ 0xFFFCD211）",
              "+0x204=%08X hi=%s" % (r32(m, menu + 0x204), ["%X" % r32(m, f + 0x1F8) for f in items()]))
    # 颜色属性解析 FUN_6f08be70 本体真字节；三个值读取原语（E-0085 事实①：f8b0 ReadFloat／fcf0 读下一值 token／f860 consume）为替身
    slot = st0_stub(m, 0x6F07F8B0)   # ReadFloat → `fld dword [slot]; ret`
    feeds = {"floats": [], "next": None, "out": 0, "consumed": [], "i": 0}
    m.add_func_hook(0x6F07FCF0, lambda mc, ab: (w32(mc, r32(mc, ab + 4), feeds["out"]), 2, feeds["next"])[1:])
    m.add_func_hook(0x6F07F860, lambda mc, ab: (feeds["consumed"].append(r32(mc, ab)), 1, 0)[1:])

    def feed(mc):   # ReadFloat 桩取值（site hook 只挂一次：unicorn hook 叠加不去重）
        w32(mc, slot, bits(feeds["floats"][feeds["i"]]))
        feeds["i"] += 1

    m.add_site_hook(0x6F07F8B0, feed)

    def parse_color(c0, c1, c2, nxt, out):
        feeds.update(floats=[c0, c1, c2], next=nxt, out=bits(out), consumed=[], i=0)
        d = blank(m)
        rv = m.call(0x6F08BE70, args=(3, d, 0), ecx=0x1A1, edx=0)[0]
        return rv, [rf32(m, d + o) for o in (0x1A8, 0x1AC, 0x1B0, 0x1B4)], r32(m, d + 0x190), list(feeds["consumed"])

    rv, got, mask, used = parse_color(0.99, 0.827, 0.0705, 0x101, 1.0)
    rep.check(rv == 1 and got == [1.0, f32(0.99), f32(0.827), f32(0.0705)] and mask == 2 and used == [0x2C],
              "FUN_6f08be70 读到第 4 值（下一 token＝浮点 1.0）：def+0x1a8..+0x1b4＝(第4值, c0, c1, c1…)＝(A, R, G, B)；随后 consume 逗号", "got=%s used=%s" % (got, used))
    rv, got, mask, used = parse_color(1.0, 1.0, 1.0, 0x2C, 0.5)
    rep.check(rv == 1 and got == [1.0, 1.0, 1.0, 1.0] and mask == 2 and used == [],
              "FUN_6f08be70 仅 3 值（下一 token＝逗号 0x2c）：第 4 分量缺省 1.0，不再 consume ⇒ 打包 A<<24|R<<16|G<<8|B＝0xAARRGGBB（FDF 分量序 R G B [A]）",
              "got=%s used=%s" % (got, used))
    rv, got, mask, used = parse_color(0.5, 0.25, 0.125, 0x101, 0.0)
    rep.check(rv == 1 and got == [0.0, 0.5, 0.25, 0.125] and mask == 2 and used == [0x2C], "第 4 值 0.0：A=0.0（全透明）", "got=%s" % (got,))
    rep.stubs.append("E：MENU 定义侧记录为合成（字段偏移取自 E-0085／本档）；FUN_6f092c50 基座替身；FUN_6f096ac0 恒等；"
                     "FUN_6f08be70 的值读取原语 FUN_6f07f8b0（RAM 补丁 fld 桩喂值）／6f07fcf0／6f07f860 为替身（词法器读数本体＝E-0071/E-0086 既档）")


# ---------------------------------------------------------------- F
# Q4：逐码点适配内环。合成引擎字体对象（CGxFont）与字形位图数据（GLYPHBITMAPDATA）条目；FreeType 带／字形缓存槽为替身；
# 适配环 FUN_6f0db5c0、测宽环 FUN_6f0db920、对步进 FUN_6f0d76d0、等宽步进 FUN_6f0d7870、解析器 FUN_6f0d8780、取整原语
# FUN_6f0d0310／6f0d0430／6f7712e0、格式化 FUN_6f0cf4f0、分辨率缓存 FUN_6f0cf660、旗标重映射 FUN_6f17e9c0 与两包装体全部真字节。
from fractions import Fraction  # noqa: E402

GLYPHS = {ord("A"): (7, 6.2), ord("B"): (8, 8.25), ord("C"): (9, 9.0), ord("D"): (10, 10.5), ord("E"): (11, 11.0), ord("V"): (8, 8.0),
          ord("1"): (5, 5.0), ord("l"): (3, 3.0), 0x4E2D: (11, 11.0), ord("|"): (1, 1.0), ord("c"): (4, 4.0), ord("F"): (6, 6.0),
          ord("0"): (6, 6.0), ord("r"): (5, 5.0), ord("n"): (6, 6.0), ord("Z"): (9, 9.0)}
KERN = {(ord("A"), ord("V")): -64, (ord("V"), ord("A")): 64}
BONUS = {(49, 49), (49, 108), (108, 49)}
REMAP = {0x100: 1, 0x200: 4, 0x400: 8, 0x800: 0x10, 0x40: 2, 0x1000: 0x200, 0x2000: 0x400, 0x4000: 0x800, 0x8000: 0x1000}


def trunc(x):
    return int(x)


def _round_sig(fr, nbits):
    """有理数→ n 位有效数字（最近偶数；x87 扩展精度＝64 位）——仅用于 fdivr/fadd 两条指令的逐步仿真。"""
    if fr == 0:
        return fr
    neg = fr < 0
    fr = -fr if neg else fr
    e = fr.numerator.bit_length() - fr.denominator.bit_length()
    while Fraction(2) ** e > fr:
        e -= 1
    while Fraction(2) ** (e + 1) <= fr:
        e += 1
    k = nbits - 1 - e
    sc = fr * (Fraction(2) ** k) if k >= 0 else fr / (Fraction(2) ** (-k))
    q, r = divmod(sc.numerator, sc.denominator)
    if 2 * r > sc.denominator or (2 * r == sc.denominator and q & 1):
        q += 1
    out = Fraction(q) / (Fraction(2) ** k) if k >= 0 else Fraction(q) * (Fraction(2) ** (-k))
    return -out if neg else out


def f32fr(fr):
    return struct.unpack("<f", struct.pack("<f", float(_round_sig(fr, 24))))[0]


def scale_s(italic, h, Y):
    """FUN_6f0d0310(ecx=斜体位, x=h)：非斜体→x×DAT_6fbbd358 后 ±0.5 半元舍入取整；斜体→恒等。"""
    if italic:
        return h
    v = f32(f32(float(Y)) * h)
    return float(trunc(f32(v + (0.5 if v >= 0 else -0.5))))


def budget_of(max_w, px, s, X):
    """预算＝FUN_6f7712e0( ((max_w×X)×px) ÷ s ＋ 1.0 )：mulss 两次、fdivr/fadd 走 x87 扩展精度后 fstp 取 f32、再截断取整。"""
    prod = f32(f32(f32(float(X)) * max_w) * f32(float(px)))
    return trunc(f32fr(_round_sig(_round_sig(Fraction(prod) / Fraction(s), 64) + 1, 64)))


def parse_model(data, nocolor, nobreak, remaining=None):
    """解析器 FUN_6f0d8780 读码模型：返回 (code, ch, consumed)。code：0=|c 色／1=|r 复位／2=行断／4=字形或字面 '|'。"""
    b0 = data[0]
    if b0 == 0x0A:
        return 2, 10, 1
    if b0 == 0x0D:
        return (2, 10, 2) if data[1:2] == b"\n" else (2, 13, 1)        # 孤立 CR：码点留 13（CRLF 才改写为 10）
    if b0 != 0x7C:
        n = 1 if b0 < 0x80 else (2 if b0 < 0xE0 else (3 if b0 < 0xF0 else 4))
        cp = data[0] & (0x7F, 0x1F, 0x0F, 0x07)[n - 1]
        for c in data[1:n]:
            cp = cp << 6 | (c & 0x3F)
        return 4, cp, n
    b1 = data[1:2]
    hexok = len(data) >= 10 and all(c in b"0123456789abcdefABCDEF" for c in data[2:10])
    if b1 in (b"c", b"C") and not nocolor and hexok and (remaining is None or remaining >= 10):
        return 0, b1[0], 10
    if b1 in (b"r", b"R") and not nocolor:
        return 1, b1[0], 2
    if b1 in (b"n", b"N") and not nobreak:
        return 2, b1[0], 2
    return 4, 0x7C, 1


class G:
    """合成字体度量：px＝CGxFont+0xa4 面像素高（预算／首字项／used_w 回算）；pxh＝+0x1b0 面像素高（缺省高 FUN_6f0cf000／等宽步进 h；缺省同 px）；
    X/Y＝DAT_6fbbd354/358；scale＝+0x1c4；glyphs{码点:(+0x28 int 宽, +0x34 float 宽)}。"""

    def __init__(self, px=11, X=800, Y=600, scale=1.0 / 64, cjk=0, kern=KERN, glyphs=GLYPHS, nobd=(), pxh=None):
        self.px, self.X, self.Y, self.scale, self.cjk, self.kern, self.glyphs, self.nobd = px, X, Y, f32(scale), cjk, kern, glyphs, nobd
        self.pxh = px if pxh is None else pxh

    def has(self, ch):
        return ch in self.glyphs and ch not in self.nobd

    def w(self, ch):   # 环内末字宽 w(ch)：CJK→+0x34；否则 (float)(uint)+0x28
        return self.glyphs[ch][1] if self.cjk else f32(float(self.glyphs[ch][0] & 0xFFFFFFFF))

    def W(self, ch):   # 对步进里前字宽 W(prev)：CJK→+0x34；否则 min(+0x34, (float)(uint)+0x28)
        wi, wf = self.glyphs[ch]
        return wf if self.cjk else min(wf, f32(float(wi & 0xFFFFFFFF)))

    def pair(self, p, c):   # FUN_6f0d76d0(字体,(prev,cur))＝ceil( W(prev) ＋ min(kern,0)×+0x1c4 ) ＋ 字形对偏置
        k = self.kern.get((p, c), 0)
        value = f32(f32(f32(float(k if k < 0 else 0)) * self.scale) + (self.W(p) if p in self.glyphs else 0.0))
        return f32(f32(float(math.ceil(value))) + (1.0 if (p & 0xFFFF, c & 0xFFFF) in BONUS else 0.0))

    def nonprop(self, p, c):  # FUN_6f0d7870：等宽步进（两字形均在表内才计算，否则 0）
        if not (self.has(p) and self.has(c)):
            return 0.0
        h = self.pxh
        a = trunc(f32(self.glyphs[p][1] * self.scale))
        if a >= h:
            return f32(float(h))
        e = h - a
        if e & 1:
            e -= 1
        b = trunc(f32(self.glyphs[c][1] * self.scale))
        edi = h - (e >> 1)
        if b >= h:
            return f32(float(edi))
        r = h - b
        return f32(float(((r - 1) >> 1) + edi)) if r & 1 else f32(float((r >> 1) + edi))

    def step(self, p, c, nonprop):
        return 0.0 if p == 0 else (self.nonprop(p, c) if nonprop else self.pair(p, c))


def fit_model(data, h, max_w, flags, G_, ln=None, prev0=0.0):
    """FUN_6f0db5c0 读码模型：返回 (容纳字数, used_w 位模式, 已消费字节数)。"""
    ln = len(data) if ln is None else ln
    italic = flags & 0x80
    if not italic and (h == 0 or (flags & 4)):
        h = f32(f32(float(G_.pxh)) / f32(float(G_.Y)))
    s = scale_s(italic, h, G_.Y)
    budget = budget_of(max_w, G_.px, s, G_.X)
    sizekey = trunc(f32(f32(float(G_.px)) * prev0))
    pos, rem, prev, first, acc, wlast, count = 0, ln, 0, 0, 0.0, 0.0, 0
    while rem != 0 and pos < len(data):
        code, ch, n = parse_model(data[pos:], flags & 0x800, flags & 0x1000, rem)
        rem -= n
        if not G_.cjk:
            pos += n
        if code == 4 and G_.has(ch):
            kern = G_.step(prev, ch, flags & 0x10)
            sf = f32(float(sizekey * first))
            wlast = G_.w(ch)
            if f32(f32(f32(f32(kern + acc) + sf) + wlast)) > f32(float(budget)):
                if G_.cjk and first == 0:
                    pos += n
                break
            prev, count, first = ch, count + 1, 1
            acc = f32(f32(sf + kern) + acc)
        elif code == 2:
            if G_.cjk:
                pos += n
            break
        if G_.cjk:
            pos += n
    total = f32(float(math.ceil(f32(wlast + acc))))
    used = f32(total * f32(s / f32(float(G_.px))))
    return count, bits(used if italic else f32(used / f32(float(G_.X)))), pos


def measure_model(data, h, spacing, flags, G_, ln=None):
    """FUN_6f0db920 读码模型：返回 used_w 位模式（行宽取各行最大；尾恒除 X）。"""
    ln = len(data) if ln is None else ln
    italic = flags & 0x80
    if h == 0 or (flags & 4):
        h = f32(f32(float(G_.pxh)) / f32(float(G_.Y)))
    s = scale_s(italic, h, G_.Y)
    sizekey = trunc(f32(f32(float(G_.px)) * spacing))
    cur, mx, wlast, prev, first, pos, rem = 0.0, 0.0, 0.0, 0, 0, 0, ln
    while rem != 0 and pos < len(data):
        code, ch, n = parse_model(data[pos:], flags & 0x800, flags & 0x1000, rem)
        pos += n
        rem -= n
        if code == 4 and G_.has(ch):
            kern = G_.step(prev, ch, flags & 0x10)
            sf = f32(float(sizekey * first))
            wlast = G_.w(ch)
            cur = f32(f32(sf + kern) + cur)
            prev, first = ch, 1
        elif code == 2:
            mx = max(mx, f32(wlast + cur))
            cur, wlast = 0.0, 0.0
    total = max(mx, f32(wlast + cur))
    return bits(f32(f32(total * f32(s / f32(float(G_.px)))) / f32(float(G_.X))))


def synth_engine_font(m, G_):
    """合成 CGxFont：+0x38/+0x40 字形位图表（单桶链；条目 0x40B{+0 码点,+4 下一指针,+0x28 int 宽,+0x34 float 宽}）、
    +0xa4/+0x1b0 面像素高、+0x1c4 kern 缩放、+0xa0 face（+8 位 0x40＝有 kerning 表）、+0x6c 对缓存。返回 (柄, CGxFont)。"""
    font = m.alloc(0x400)
    w32(m, font + 0xA4, G_.px)
    w32(m, font + 0x1B0, G_.pxh)
    wf32(m, font + 0x1C4, G_.scale)
    arr = m.alloc(12)
    ents, nodes, keys = {}, {}, sorted(G_.glyphs)
    for ch in keys:
        e = m.alloc(0x40)
        ents[ch] = e
        w32(m, e, ch, 0)
        w32(m, e + 0x28, G_.glyphs[ch][0] & 0xFFFFFFFF)
        wf32(m, e + 0x34, G_.glyphs[ch][1])
    for a, b in zip(keys, keys[1:]):
        w32(m, ents[a] + 4, ents[b])
    w32(m, arr, 0, 0, ents[keys[0]] if keys else 0)
    w32(m, font + 0x38, arr)
    w32(m, font + 0x40, 0)
    face = m.alloc(0x40)
    m.mu.mem_write(face + 8, b"\x40")
    w32(m, font + 0xA0, face)
    handle = m.alloc(0x40)
    w32(m, handle + 0x20, font)
    for ch in keys:
        node = m.alloc(0x40)
        w32(m, node + 0x3C, ents[ch])
        nodes[ch] = node
    G_.ents, G_.nodes = ents, nodes
    return handle, font


def install_font_stubs(m, G_, cache):
    """替身：MSVCR120!ceil（x87 ST0 返回——导入桩只能回 EAX/XMM0，故把 thunk 改写为 `fld qword [slot]; ret`）、strtol（写 end）、
    字形缓存槽 FUN_6f0dd110、FreeType 包装带 6f7c1980/6f7c1ac0/6f0e1bb0、对缓存探查/建项 6f0ddeb0/6f0dc2e0。"""
    names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}
    kceil = names[0x6F94E41C]
    assert kceil[1] == "ceil", kceil
    cslot = m.alloc(8)
    m.mu.mem_write(0x6F771F86, bytes([0xDD, 0x05]) + struct.pack("<I", cslot) + bytes([0xC3]))

    def ceil_feed(mc):
        esp = mc.mu.reg_read(xr.UC_X86_REG_ESP)
        mc.mu.mem_write(cslot, struct.pack("<d", math.ceil(struct.unpack("<d", bytes(mc.mu.mem_read(esp + 4, 8)))[0])))
    m.add_site_hook(0x6F771F86, ceil_feed)

    def strtol(mc, ab):  # strtol(串,&end,16)：写真 end（解析器以 *end==0 判两位十六进制全合法）
        s, endp = r32(mc, ab), r32(mc, ab + 4)
        txt = cstr(mc, s) or ""
        k = 0
        while k < len(txt) and txt[k] in "0123456789abcdefABCDEF":
            k += 1
        if endp:
            w32(mc, endp, s + k)
        return 0, int(txt[:k] or "0", 16) & 0xFFFFFFFF
    for dll, nm, slot, _ in m.imports:
        if nm == "strtol":
            m.set_import((dll, nm), strtol)

    def glyph_node(mc, ab):   # FUN_6f0dd110(ecx=字体,栈=(码点))：字形缓存槽获取 → 合成节点（+0x3c→位图数据条目）
        return 1, G_.nodes.get(r32(mc, ab), 0)
    m.add_func_hook(0x6F0DD110, glyph_node)
    m.add_func_hook(0x6F7C1980, lambda mc, ab: (0, mc.mu.reg_read(xr.UC_X86_REG_EDX)))               # 字形索引＝码点
    m.add_func_hook(0x6F7C1AC0, lambda mc, ab: (w32(mc, r32(mc, ab + 8), G_.kern.get((mc.mu.reg_read(xr.UC_X86_REG_EDX), r32(mc, ab)), 0) & 0xFFFFFFFF), 3, 0)[1:])
    m.add_func_hook(0x6F0E1BB0, lambda mc, ab: (0, mc.mu.reg_read(xr.UC_X86_REG_ECX)))               # face 取回
    m.add_func_hook(0x6F0DDEB0, lambda mc, ab: (2, cache["hit"]))                                      # 对缓存探查（ret 8＝2 栈参）

    def pair_node(mc, ab):   # FUN_6f0dc2e0(字体+0x6c,…,(prev,0,0))＝对缓存节点分配
        cache["nodes"].append(mc.alloc(0x20))
        return 3, cache["nodes"][-1]
    m.add_func_hook(0x6F0DC2E0, pair_node)


def put(m, data):
    p = m.alloc(len(data) + 1)
    m.mu.mem_write(p, data + b"\0")
    return p


def emu_fit(m, font, data, h, max_w, flags, ln=None, prev0=0.0):
    used, cons = m.alloc(8), m.alloc(8)
    eax, _ = m.call(0x6F0DB5C0, args=(bits(h), bits(max_w), len(data) if ln is None else ln, used, bits(prev0), flags, cons),
                    ecx=font, edx=put(m, data))
    return eax, r32(m, used), r32(m, cons)


def emu_measure(m, font, data, h, spacing, flags, ln=None):
    out = m.alloc(8)
    m.call(0x6F0DB920, args=(len(data) if ln is None else ln, bits(h), out, bits(spacing), flags), ecx=font, edx=put(m, data))
    return r32(m, out)


def section_f(dll_path, rep):
    rep.head("\n## F. Q4 逐码点适配：旗标重映射 FUN_6f17e9c0／取整原语／分辨率缓存 FUN_6f0cf660／解析器 FUN_6f0d8780／格式化 FUN_6f0cf4f0"
             "／对步进 FUN_6f0d76d0·6f0d7870／适配环 FUN_6f0db5c0／测宽环 FUN_6f0db920／包装体 FUN_6f17fa90·6f17fb90")
    rep.note("合成度量（非真字体）：面像素高 11、X=800、Y=600、+0x1c4=1/64；字形条目 {码点:(+0x28, +0x34)}＝" +
             " ".join("%s:(%g,%g)" % (chr(k) if 32 < k < 127 else "U+%04X" % k, v[0], v[1]) for k, v in sorted(GLYPHS.items())) +
             "；kern：(A,V)=−64、(V,A)=+64（仅负值生效）；字形对偏置表 0x6f95d6a0（E-0234）")
    m = boot(dll_path, rep)
    G_ = G()
    handle, font = synth_engine_font(m, G_)
    cache = {"hit": 0, "nodes": []}
    install_font_stubs(m, G_, cache)
    for va, hexb in ((0x6F0DB755, "F6C210"), (0x6F0DB76D, "D95DF4"), (0x6F0DB7C6, "F30F1145F4"), (0x6F0DB7E8, "0F2FC8"), (0x6F0DB7EB, "0F87"),
                     (0x6F0DB7FD, "8945E4"), (0x6F0DB800, "C745F0"), (0x6F0DB8A6, "7521"), (0x6F0DB8C5, "F30F5ED0"), (0x6F0DBB75, "F30F5EC8"),
                     (0x6F0DB615, "A154D3BB6F"), (0x6F0D77D7, "0F2FC876030F28C8"), (0x6F0D784E, "D84508"), (0x6F0D7764, "85C90F48D1"),
                     (0x6F0D0313, "85C97407"), (0x6F0D0350, "D80D880D956F"), (0x6F0D0436, "0F2F4508"), (0x6F0CF648, "70F50C6F70F50C6FB2F50C6FD2F50C6F")):
        got = bytes(m.mu.mem_read(va, len(hexb) // 2)).hex().upper()
        rep.check(got == hexb, "F 静态字节 0x%08x" % va, "got=%s" % got)
    w32(m, 0x6FBBD354, G_.X)
    w32(m, 0x6FBBD358, G_.Y)
    w32(m, 0x6FBBD35C, 0)
    # F1 旗标重映射
    fl = [0, 0x1, 0x8, 0x40, 0x100, 0x200, 0x400, 0x800, 0x1000, 0x2000, 0x4000, 0x8000, 0xFFFF, 0x4485, 0x10040]
    got = [m.call(0x6F17E9C0, ecx=v)[0] for v in fl]
    want = [sum(o for i, o in REMAP.items() if v & i) for v in fl]
    rep.check(got == want, "F1 FUN_6f17e9c0(旗标)→引擎位：0x100→1／0x200→4／0x400→8／0x800→0x10／0x40→2／0x1000→0x200／0x2000→0x400／0x4000→0x800／0x8000→0x1000（逐位或，其余位丢弃）",
              "in=%s out=%s" % (["%X" % v for v in fl], ["%X" % v for v in got]))
    # F2 FUN_6f7712e0：float→int 截断（CRT 原语真字节）
    slot, out = m.alloc(8), m.alloc(8)
    stub = m.alloc(0x20)
    m.mu.mem_write(stub, b"\xf3\x0f\x10\x05" + struct.pack("<I", slot) + b"\xe8" + struct.pack("<i", 0x6F7712E0 - (stub + 8) - 5)
                   + b"\xa3" + struct.pack("<I", out) + b"\xc3")
    vals = (0.0, 1.0, 1.5, 1.999, 27.5, 28.5, -1.5, -0.5, 734.6667, 2147483520.0)
    got = []
    for v in vals:
        m.mu.mem_write(slot, struct.pack("<f", v))
        m.call(stub)
        got.append(struct.unpack("<i", struct.pack("<I", r32(m, out)))[0])
    rep.check(got == [int(v) for v in vals], "F2 FUN_6f7712e0(float)→int：向零截断（NaN／±inf 走 CRT _except1，不在定义域内未建模）", "in=%s got=%s" % (vals, got))
    # F3 FUN_6f0d0310
    code, o2 = m.alloc(0x20), m.alloc(8)
    m.mu.mem_write(code, b"\xd9\x1d" + struct.pack("<I", o2) + b"\xc3")

    def call_s(italic, v, Y):
        w32(m, 0x6FBBD358, Y)
        m.call(0x6F0D0310, args=(bits(v),), ecx=italic)
        m.call(code)
        return rf32(m, o2)
    vec = [(0, 0.02, 600), (0, 0.012, 600), (0, 0.015, 768), (0, 0.0115, 600), (0, 0.0125, 600), (0, 0.0, 600), (0, -0.0125, 600), (0x80, 0.02, 600)]
    got = [call_s(*t) for t in vec]
    want = [scale_s(t[0], t[1], t[2]) for t in vec]
    rep.check([bits(v) for v in got] == [bits(v) for v in want],
              "F3 FUN_6f0d0310(ecx=斜体位, x)：非斜体＝trunc(x×DAT_6fbbd358 ± 0.5) 半元舍入取整（FUN_6f0d0430＝符号原语：x<0 取 −1.0 否则 +1.0）；斜体＝恒等", "got=%s" % got)
    # F4 分辨率缓存 FUN_6f0cf660：设备矩形 (a,b,c,d) → DAT_6fbbd354＝d−b（X）／DAT_6fbbd358＝c−a（Y）；退化矩形取缺省 0x6f95d530
    rect = {"v": (0.0, 0.0, 480.0, 640.0)}
    def get_rect(mc, ab):   # FUN_6f0e2e30(ecx=&矩形)：设备矩形四分量（替身）
        w32(mc, mc.mu.reg_read(xr.UC_X86_REG_ECX), *[bits(x) for x in rect["v"]])
        return 0, 0
    m.add_func_hook(0x6F0E2E30, get_rect)

    def cf660(r):
        rect["v"] = r
        m.call(0x6F0CF660)
        return r32(m, 0x6FBBD354), r32(m, 0x6FBBD358), bits(rf32(m, 0x6FBBA21C)), bits(rf32(m, 0x6FBBA218))
    six = (640, 480, bits(f32(1.0 / 640.0)), bits(f32(1.0 / 480.0)))
    got = [cf660(r) for r in ((0.0, 0.0, 480.0, 640.0), (0.0, 0.0, 600.0, 800.0), (10.0, 20.0, 490.0, 660.0), (0.0, 0.0, 0.0, 0.0))]
    want = [six, (800, 600, bits(f32(1.0 / 800.0)), bits(f32(1.0 / 600.0))), six, six]
    rep.check(got == want and struct.unpack("<4f", bytes(m.mu.mem_read(0x6F95D530, 16))) == (0.0, 0.0, 480.0, 640.0),
              "F4 FUN_6f0cf660：设备矩形 (a,b,c,d)（FUN_6f0e2e30 取，替身）→ DAT_6fbbd354＝d−b（X 轴）、DAT_6fbbd358＝c−a（Y 轴）、DAT_6fbba21c/218＝1.0/X、1.0/Y；零尺寸取缺省常量 0x6f95d530={0,0,480,640} ⇒ X=640／Y=480",
              "got=%s" % (got,))
    w32(m, 0x6FBBD354, G_.X)
    w32(m, 0x6FBBD358, G_.Y)
    # F5 解析器 FUN_6f0d8780(ecx=串, edx=&consumed, (色出参, 禁色, 禁行断, &码点, 余长))

    def parse(data, nocolor=0, nobreak=0, color_out=0, remaining=None):
        cons, ch = m.alloc(8), m.alloc(8)
        eax, _ = m.call(0x6F0D8780, args=(color_out, nocolor, nobreak, ch, len(data) if remaining is None else remaining), ecx=put(m, data), edx=cons)
        return eax, r32(m, ch), r32(m, cons)   # (返回码, 码点, 消费字节)
    pv = [(b"A", 0, 0), (b"\xe4\xb8\xad", 0, 0), (b"|cFF0000AB", 0, 0), (b"|C00FF0000AB", 0, 0), (b"|rAB", 0, 0), (b"|RAB", 0, 0), (b"|nAB", 0, 0), (b"|NAB", 0, 0),
          (b"|xAB", 0, 0), (b"|\xc3\xa9", 0, 0), (b"\nAB", 0, 0), (b"\r\nAB", 0, 0), (b"\rAB", 0, 0), (b"|cZZ0000AB", 0, 0), (b"|c", 0, 0),
          (b"|cFF0000AB", 1, 0), (b"|rAB", 1, 0), (b"|nAB", 0, 1), (b"|nAB", 1, 1)]
    got = [parse(*t) for t in pv]
    want = [parse_model(t[0], t[1], t[2]) for t in pv]
    rep.check(got == want, "F5 解析器 FUN_6f0d8780：返回码 0=|c／|C＋8 位十六进制（全合法且余长≥10，消费 10 字节）／1=|r／|R／2=行断（裸 \\n、\\r、\\r\\n、|n、|N）／4=字形或字面 '|'；"
                           "禁色位→|c｜|r 回退字面、禁行断位→|n｜|N 回退字面（裸换行不受限）；码点经 FUN_6f0501a0 UTF-8 解码（19 向量）",
              "got=%s" % (got,))
    cout = m.alloc(8)
    got = [(parse(d, 0, 0, cout)[0], "%08X" % r32(m, cout)) for d in (b"|c12345678", b"|c00FFEE00")]
    rep.check(got == [(0, "FF345678"), (0, "FFFFEE00")], "F5 解析器色出参：FUN_6f029c80(0xff, 第 2 对, 第 3 对, 第 4 对)＝0xFF<<24|R<<16|G<<8|B（首对弃用、alpha 恒 FF；E-0111① 对合）", "got=%s" % (got,))
    # F6 格式化 FUN_6f0cf4f0(ecx=串, edx=余长, (旗标, buf, 容量, &状态))

    def fmt(data, fl_):
        buf, st = m.alloc(0x40), m.alloc(8)
        eax, _ = m.call(0x6F0CF4F0, args=(fl_, buf, 0x800, st), ecx=put(m, data), edx=len(data))
        return (True, None, r32(m, st)) if eax != buf else (False, cstr(m, buf), r32(m, st))
    fv = [(b"|cFF0000AB|rC", 0x200), (b"|cFF0000AB\r\nC", 0x400), (b"|cFF0000AB|rC", 0x800), (b"AB|nCD", 0x600), (b"A|xBC", 0x200), (b"ABC", 0)]
    got = [fmt(*t) for t in fv]
    rep.check(got == [(False, "C", 2), (False, "|cFF0000ABC", 1), (True, None, 0), (False, "ABCD", 1), (False, "A|xBC", 0), (True, None, 0)],
              "F6 格式化 FUN_6f0cf4f0：(旗标 & 0x600)==0 → 原串直通（返回原指针、buf 不写）；否则逐 token 改写进 buf 并返回 buf：色/复位 token 在旗标 0x200 置位时丢弃并 *状态++（未置位照抄）、"
              "行断 token 恒丢弃（旗标 0x400 置位时 *状态++）、其余照抄", "got=%s" % (got,))
    # F7 对步进 FUN_6f0d76d0(字体,(prev,cur)) → ST0

    def pair(p, c):
        m.call(0x6F0D76D0, args=(p, c), ecx=font)
        return st0(m)
    A, B, C, V, one, l, Q = ord("A"), ord("B"), ord("C"), ord("V"), ord("1"), ord("l"), 0x51
    pvec = ((A, B), (B, C), (A, V), (V, A), (one, l), (l, one), (one, A), (A, Q), (Q, A))
    got = [pair(*t) for t in pvec]
    want = [G_.pair(*t) for t in pvec]
    nodes = cache["nodes"][:]
    n0 = [n for n in nodes if r32(m, n) == A and r32(m, n + 0x14) == (A << 16 | B)][0]
    rep.check([bits(v) for v in got] == [bits(v) for v in want] and len(nodes) == 9 and r32(m, n0 + 0x18) == 2 and rf32(m, n0 + 0x1C) == got[0],
              "F7 FUN_6f0d76d0(字体,(prev,cur))＝ceil( W(prev) ＋ min(kern,0)×[字体+0x1c4] ) ＋ 字形对偏置(prev,cur)；W＝min(+0x34 原宽, (float)(uint)+0x28 取整宽)（非 CJK）；"
              "只取负 kern；prev 无表项→W=0；miss 时建对缓存节点 {+0 prev, +0x14 键＝prev<<16|cur&0xffff, +0x18 |=2, +0x1c 值}",
              "got=%s" % got)
    cache["hit"] = m.alloc(0x20)
    w32(m, cache["hit"] + 0x18, 2)
    wf32(m, cache["hit"] + 0x1C, 3.5)
    rep.check(pair(A, C) == 3.5 and len(cache["nodes"]) == 9, "F7 对缓存命中（节点 +0x18 位 1）→ 直接返回节点 +0x1c（不再计算）", "")
    cache["hit"] = 0
    w32(m, 0x6FBBD35C, 1)
    G_.cjk = 1
    got = [pair(*t) for t in ((A, B), (B, C), (A, V))]
    want = [G_.pair(*t) for t in ((A, B), (B, C), (A, V))]
    rep.check([bits(v) for v in got] == [bits(v) for v in want], "F7 CJK 位 DAT_6fbbd35c=1：W＝+0x34 原宽（不与 +0x28 取小），kern 门与取负不变", "got=%s" % got)
    w32(m, 0x6FBBD35C, 0)
    G_.cjk = 0
    # F8 等宽步进 FUN_6f0d7870
    wf32(m, font + 0x1C4, 1.0)
    G_.scale = 1.0

    def nonprop(p, c):
        m.call(0x6F0D7870, args=(p, c), ecx=font)
        return st0(m)
    pvec = ((A, B), (A, A), (C, B), (C, A), (ord("D"), A), (ord("E"), A), (A, Q))
    got = [nonprop(*t) for t in pvec]
    want = [G_.nonprop(*t) for t in pvec]
    rep.check([bits(v) for v in got] == [bits(v) for v in want],
              "F8 FUN_6f0d7870(字体,(prev,cur))（引擎位 0x10 等宽；此检 +0x1c4 置 1.0）：h＝+0x1b0；a＝trunc(原宽(prev)×+0x1c4)≥h→h；否则 e＝h−a 取偶、edi＝h−e/2；"
              "b＝trunc(原宽(cur)×+0x1c4)≥h→edi；否则 r＝h−b：偶→r/2＋edi、奇→(r−1)/2＋edi；任一字形无表项→0", "got=%s" % got)
    wf32(m, font + 0x1C4, f32(1.0 / 64))
    G_.scale = f32(1.0 / 64)
    # F9 适配环 FUN_6f0db5c0(字体, 串, (h, max_w, 长度, &used_w, 前字初值, 旗标, &已消费字节))
    rep.note("F9/F10/F11 各向量行：箭头右侧为读码模型值（独立于执行台手写），左为真字节执行结果全等判定")
    fvec = [(b"ABCDE", 0.02, 0.03, 0x800), (b"ABCD", 0.02, 1.0, 0x800), (b"AV", 0.02, 1.0, 0x800), (b"1l", 0.02, 1.0, 0x800), (b"l1", 0.02, 1.0, 0x800),
            (b"1A", 0.02, 1.0, 0x800), (b"|cFF0000AB", 0.02, 1.0, 0x800), (b"|cFF0000AB", 0.02, 1.0, 0), (b"AB\nCD", 0.02, 1.0, 0), (b"AB|nCD", 0.02, 1.0, 0),
            (b"AB|nCD", 0.02, 1.0, 0x1000), (b"\xe4\xb8\xadA", 0.02, 1.0, 0x800), (b"ZAZ", 0.02, 1.0, 0x800), (b"ABCDE", 0.02, 0.03, 0x88),
            (b"ABCDE", 0.02, 0.03, 0x804), (b"ABCDE", 0.0, 0.03, 0x800), (b"ABCDE", 0.02, 0.03, 0x810), (b"ABCD", 0.02, 0.03, 0x800, 3)]
    for t in fvec:
        want = fit_model(t[0], t[1], t[2], t[3], G_, *t[4:])
        got = emu_fit(m, font, *t)
        rep.check(got == want, "F9 适配环 %r h=%r max_w=%r 旗标=%#x%s → 容纳字数=%d used_w=0x%08X 已消费字节=%d"
                  % (t[0], t[1], t[2], t[3], (" 长度=%d" % t[4]) if len(t) > 4 else "", want[0], want[1], want[2]),
                  "got=%s" % (got,))
    w32(m, 0x6FBBD35C, 1)
    G_.cjk = 1
    for t in (fvec[0], fvec[1], fvec[2], (b"AB|cFF0000CD", 0.02, 0.03, 0)):
        want = fit_model(t[0], t[1], t[2], t[3], G_)
        got = emu_fit(m, font, *t)
        rep.check(got == want, "F9 适配环 CJK=1 %r h=%r max_w=%r 旗标=%#x → 容纳字数=%d used_w=0x%08X 已消费字节=%d（首超时不推进指针 ⇒ 已消费不含首超字）"
                  % (t[0], t[1], t[2], t[3], want[0], want[1], want[2]), "got=%s" % (got,))
    w32(m, 0x6FBBD35C, 0)
    G_.cjk = 0
    w32(m, G_.nodes[ord("Z")] + 0x3C, 0)
    G_.nobd = (ord("Z"),)
    want = fit_model(b"ZAZ", 0.02, 1.0, 0x800, G_)
    got = emu_fit(m, font, b"ZAZ", 0.02, 1.0, 0x800)
    rep.check(got == want and want[0] == 1 and want[1] == bits(f32(f32(7.0 * f32(12.0 / 11.0)) / 800.0)),
              "F9 字形节点在但位图数据指针（节点 +0x3c）为 0 ⇒ 该字形不计宽、不计数字、不成为前字：%r → 容纳字数=1 used_w=0x%08X（仅 A：ceil(0＋7)×12/11÷800）" % (b"ZAZ", want[1]),
              "got=%s" % (got,))
    G_.nobd = ()
    w32(m, G_.nodes[ord("Z")] + 0x3C, G_.ents[ord("Z")])
    # F9c 两处像素高的分工：+0xa4（预算／首字项／used_w 回算）与 +0x1b0（缺省高 FUN_6f0cf000／等宽步进 h）——合成字体把二者置不同值以分辨
    w32(m, font + 0x1B0, 13)
    G_.pxh = 13
    for t in ((b"ABCDE", 0.0, 0.03, 0x800), (b"ABCDE", 0.02, 0.03, 0x800), (b"ABCDE", 0.0, 0.03, 0x804), (b"ABCDE", 0.0, 1.0, 0x800)):
        want, got = fit_model(t[0], t[1], t[2], t[3], G_), emu_fit(m, font, *t)
        rep.check(got == want and (t[1] != 0.0 or want != fit_model(t[0], t[1], t[2], t[3], G(pxh=11))),
                  "F9c +0xa4=11／+0x1b0=13：适配环 %r h=%r max_w=%r 旗标=%#x → 容纳字数=%d used_w=0x%08X 已消费字节=%d（缺省高取 +0x1b0：h=13/600 ⇒ s=13；预算仍按 +0xa4）"
                  % (t[0], t[1], t[2], t[3], want[0], want[1], want[2]), "got=%s" % (got,))
    mv = ((b"ABCDE", 0.0, 0.0, 0), (b"ABCDE", 0.02, 0.0, 0))
    got = [emu_measure(m, font, *t) for t in mv]
    want = [measure_model(t[0], t[1], t[2], t[3], G_) for t in mv]
    rep.check(got == want and got[0] != measure_model(b"ABCDE", 0.0, 0.0, 0, G(pxh=11)),
              "F10c +0xa4=11／+0x1b0=13：测宽环 %r h=0 → 走 +0x1b0 缺省（宽=0x%08X）；%r h=0.02 → 缺省不动（宽=0x%08X）" % (mv[0][0], want[0], mv[1][0], want[1]), "got=%s" % (got,))
    wf32(m, font + 0x1C4, 1.0)
    G_.scale = 1.0
    got, want = nonprop(A, B), G_.nonprop(A, B)
    rep.check(bits(got) == bits(want) and want == 12.0, "F8c 等宽步进 FUN_6f0d7870 的 h 取 +0x1b0（＝13；(A,B) 由 h=11 的 10.0 变 12.0）", "got=%s" % got)
    wf32(m, font + 0x1C4, f32(1.0 / 64))
    G_.scale = f32(1.0 / 64)
    w32(m, font + 0x1B0, 11)
    G_.pxh = 11
    # F10 测宽环 FUN_6f0db920(字体, 串, (长度, h, &宽, 间距缩放, 旗标))
    mvec = [(b"ABC", 0.02, 0.0, 0), (b"AB\nCD", 0.02, 0.0, 0), (b"ABCDE", 0.0, 0.0, 0), (b"ABCDE", 0.02, 0.0, 0x810), (b"ABCDE", 0.02, 0.25, 0),
            (b"|cFF0000AB", 0.02, 0.0, 0x800), (b"\xe4\xb8\xadA", 0.02, 0.0, 0x88), (b"ABCDE", 0.02, 0.0, 0x80), (b"ABC", 0.02, 0.0, 0x4),
            (b"ABCDE", 0.0, 0.0, 0x88), (b"ABCDE", 0.0, 0.0, 0x4)]   # 测宽环缺省高门无斜体例外（与适配环不同）
    for t in mvec:
        want = measure_model(t[0], t[1], t[2], t[3], G_)
        got = emu_measure(m, font, *t)
        rep.check(got == want, "F10 测宽环 %r h=%r 间距缩放=%r 旗标=%#x → 宽=0x%08X" % (t[0], t[1], t[2], t[3], want), "got=%08X" % got)
    rep.note("F10 式：行宽＝Σ对步进(前字,当前字)＋末字宽 w（w＝CJK ? +0x34 : (float)(uint)+0x28），多行取最大；出参＝行宽 × s ÷ 面像素高 ÷ X（斜体不免除）；s 同 F3；h==0 或旗标位 2 置位 → h＝面像素高(+0x1b0)÷Y")
    # F11 包装体
    used = m.alloc(8)
    for data, fh, mw in ((b"ABCDE", 0.012, 0.03), (b"ABCDEFGHIJ", 0.012, 0.03), (b"1l1l1l", 0.015, 0.025)):
        c_, u_, _ = fit_model(data, f32(fh / f32(0.6)), f32(mw / f32(0.8)), 0x800, G_)
        w_ = bits(f32(struct.unpack("<f", struct.pack("<I", u_))[0] * f32(0.8)))
        eax, _ = m.call(0x6F17FA90, args=(bits(fh), bits(mw), len(data), used, 0, 0x800), ecx=handle, edx=put(m, data))
        rep.check((eax, r32(m, used)) == (c_, w_), "F11 FUN_6f17fa90 %r h=%r max_w=%r → 容纳字数=%d used_w(UI 域)=0x%08X" % (data, fh, mw, c_, w_), "got=%s" % ((eax, "%08X" % r32(m, used)),))
    rep.note("F11a 式（FUN_6f17fa90(柄,串,(h,max_w,长度,&used_w,前字初值,旗标))）：h÷0.6、max_w÷0.8 入引擎域 → FUN_6f0cefa0 → FUN_6f0cf4f0(旗标 0x800 ⇒ 直通) → FUN_6f0db5c0(字体+0x20, 串, (h',max_w',长度,&used_w,前字初值,0x800,0))；返回容纳字数，used_w×0.8 回 UI 域")
    out = m.alloc(8)
    for data, fh, sp, rfl in ((b"ABC", 0.012, 0.0, 0), (b"AB\nCD", 0.012, 0.0, 0), (b"ABCDE", 0.011, 0.0, 0x1000), (b"ABCDE", 0.011, 0.0, 0x800),
                              (b"|cFF0000AB", 0.011, 0.0, 0x4000), (b"|cFF0000AB", 0.011, 0.0, 0x1000), (b"ABCDE", 0.011, 0.25, 0)):
        eng = sum(o for i, o in REMAP.items() if rfl & i)
        w_ = bits(f32(struct.unpack("<f", struct.pack("<I", measure_model(data, f32(fh / f32(0.6)), sp, eng, G_)))[0] * f32(0.8)))
        m.call(0x6F17FB90, args=(len(data), bits(fh), out, bits(sp), rfl), ecx=handle, edx=put(m, data))
        rep.check(r32(m, out) == w_, "F11 FUN_6f17fb90 %r h=%r 间距缩放=%r 旗标=%#x(引擎位 %#x) → 宽(UI 域)=0x%08X" % (data, fh, sp, rfl, eng, w_), "got=%08X" % r32(m, out))
    rep.note("F11b 式（FUN_6f17fb90(柄,串,(长度,h,&宽,间距缩放,旗标))）：*宽 清零 → h÷0.6 → 旗标经 FUN_6f17e9c0 重映射 → FUN_6f0cf0a0 → FUN_6f0cf4f0(引擎位 & 0x600 ⇒ 改写，否则直通) → "
             "FUN_6f0db920(字体+0x20, 串, (长度,h',&宽,间距缩放,引擎位)) → *宽×0.8。槽66 调用间距缩放＝0 ⇒ 环内 (int)(面像素高×间距缩放) 项恒 0")
    rep.stubs.append("F：合成 CGxFont／GLYPHBITMAPDATA（度量值取自探针表，非真字体）；字形缓存槽 FUN_6f0dd110、FreeType 包装带 6f7c1980／6f7c1ac0／6f0e1bb0、"
                     "对缓存探查／建项 6f0ddeb0／6f0dc2e0、设备矩形 FUN_6f0e2e30 为替身；MSVCR120!ceil 以 x87 ST0 返回而导入桩只能回 EAX/XMM0，"
                     "故执行台内把 thunk 0x6f771f86 改写为 `fld qword [slot]; ret`（值＝Python math.ceil）；strtol 替身写真 end；DAT_6fbbd354/358/35c 探针置值")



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
        print("usage: probe_e0334_menu_text_fonts_emu.py <Game.dll> [--mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>] [--write|--check]")
        sys.exit(2)
    dll_path = args[0]
    rep = Report()
    rep.head("# 菜单文字面证据洞取证摘要（静态＋Unicorn 真字节对拍；M-TEXT-EV 纯取证窗，2026-12-05）")
    rep.note("Game.dll sha256=%s" % GAME_DLL_SHA256)
    rep.head("\n## A. 目标身份与静态校验（vtable/RTTI、属性名表、常量、静态初始化 thunk）")
    mA = boot(dll_path, rep)
    rep.section("A", lambda: section_a(mA, rep, opts))
    rep.section("A2", lambda: section_corpus(rep, opts))
    rep.section("B", lambda: section_b(dll_path, rep))
    rep.section("B-s", lambda: section_bs(dll_path, rep))
    rep.section("C", lambda: section_c(dll_path, rep))
    rep.section("D", lambda: section_d(dll_path, rep))
    rep.section("D-s", lambda: section_ds(dll_path, rep))
    rep.section("E", lambda: section_e(dll_path, rep))
    rep.section("F", lambda: section_f(dll_path, rep))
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
