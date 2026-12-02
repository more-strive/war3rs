# probe_e0328_misc_ui_flow_emu.py -- E-0328 真字节执行探针（uc_emu32，M1-EV 纯取证窗，2026-12-03）
#   覆盖：数学/字符串/StringHash(Storm.dll!#590)/SubString/R2SW/S2R/SetRandomSeed/Waygate/电影滤镜/选择/科技/对局流程 ≥80 组真字节向量
#   只读盘面 Game.dll 与 Storm.dll，全部数值由 x86-32 真字节经 Unicorn 执行产出；双跑同 SHA-256。
# 用法：python -I evidence/parsers/probe_e0328_misc_ui_flow_emu.py [Game.dll] [Storm.dll]
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_DLL_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"


def f32u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u32f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def u32i(u):
    return struct.unpack("<i", struct.pack("<I", u & 0xFFFFFFFF))[0]


def w_cstr(m, b):
    if isinstance(b, str):
        b = b.encode("latin-1")
    p = m.alloc(len(b) + 8)
    m.w(p, b + b"\0")
    return p


def r_cstr(m, addr, maxlen=256):
    return m.r(addr, maxlen).split(b"\0", 1)[0].decode("latin-1")


def py_jenkins_lookup2(data_bytes, initval=0):
    """独立 Python 实现 Bob Jenkins lookup2（用于与 Storm.dll!#590 真字节逐位对拍）。"""
    mask = 0xFFFFFFFF
    norm = bytearray()
    for ch in data_bytes:
        if len(norm) >= 0x3FF:
            break
        if 0x61 <= ch <= 0x7A:
            norm.append(ch - 0x20)
        elif ch == 0x2F:
            norm.append(0x5C)
        else:
            norm.append(ch)
    length = len(norm)
    a = b = 0x9E3779B9
    c = initval & mask

    def mix(a, b, c):
        a = (a - b - c) & mask; a ^= (c >> 13)
        b = (b - c - a) & mask; b ^= (a << 8) & mask
        c = (c - a - b) & mask; c ^= (b >> 13)
        a = (a - b - c) & mask; a ^= (c >> 12)
        b = (b - c - a) & mask; b ^= (a << 16) & mask
        c = (c - a - b) & mask; c ^= (b >> 5)
        a = (a - b - c) & mask; a ^= (c >> 3)
        b = (b - c - a) & mask; b ^= (a << 10) & mask
        c = (c - a - b) & mask; c ^= (b >> 15)
        return a, b, c

    pos = 0
    rem = length
    while rem >= 12:
        a = (a + norm[pos] + (norm[pos + 1] << 8) + (norm[pos + 2] << 16) + (norm[pos + 3] << 24)) & mask
        b = (b + norm[pos + 4] + (norm[pos + 5] << 8) + (norm[pos + 6] << 16) + (norm[pos + 7] << 24)) & mask
        c = (c + norm[pos + 8] + (norm[pos + 9] << 8) + (norm[pos + 10] << 16) + (norm[pos + 11] << 24)) & mask
        a, b, c = mix(a, b, c)
        pos += 12
        rem -= 12
    c = (c + length) & mask
    if rem >= 11: c = (c + (norm[pos + 10] << 24)) & mask
    if rem >= 10: c = (c + (norm[pos + 9] << 16)) & mask
    if rem >= 9:  c = (c + (norm[pos + 8] << 8)) & mask
    if rem >= 8:  b = (b + (norm[pos + 7] << 24)) & mask
    if rem >= 7:  b = (b + (norm[pos + 6] << 16)) & mask
    if rem >= 6:  b = (b + (norm[pos + 5] << 8)) & mask
    if rem >= 5:  b = (b + norm[pos + 4]) & mask
    if rem >= 4:  a = (a + (norm[pos + 3] << 24)) & mask
    if rem >= 3:  a = (a + (norm[pos + 2] << 16)) & mask
    if rem >= 2:  a = (a + (norm[pos + 1] << 8)) & mask
    if rem >= 1:  a = (a + norm[pos]) & mask
    a, b, c = mix(a, b, c)
    return c


def run_storm_suite(storm_path):
    """在 Unicorn 里直接执行 Storm.dll!#590 (0x1503aad0) 实测 StringHash 真字节。"""
    m = Machine(storm_path)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    # 屏蔽 Storm.dll!#590 尾部的 stack cookie check (0x1503eee8)，保留原始 EAX！
    m.add_func_hook(0x1503EEE8, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_EAX)))
    rows = []

    vectors = [
        ("SH-01", b""),
        ("SH-02", b"a"),
        ("SH-03", b"A"),
        ("SH-04", b"a/b/c"),
        ("SH-05", b"A\\B\\C"),
        ("SH-06", b"hello world"),
        ("SH-07", b"abcdefghijkl"),        # 12 bytes
        ("SH-08", b"abcdefghijklm"),       # 13 bytes
        ("SH-09", b"Abilities\\Spells\\Human\\HolyBolt\\HolyBoltSpecialArt.mdl"),
        ("SH-10", b"\xc3\xa9_utf8"),
        ("SH-11", b"x" * 1023),
        ("SH-12", b"x" * 1050),            # 1023 clamp -> equals SH-11
    ]
    hashes = {}
    for vid, raw in vectors:
        p = w_cstr(m, raw)
        eax, _ = m.call(0x1503AAD0, args=(p,))
        exp = py_jenkins_lookup2(raw)
        hashes[vid] = eax
        label = raw[:28].decode("latin-1") if len(raw) <= 32 else f"len={len(raw)}"
        rows.append((vid, eax == exp, f"Storm#590({label!r}) -> 0x{eax:08x} (i32={u32i(eax)}) exp=0x{exp:08x}"))

    rows.append(("SH-EQ1", hashes["SH-02"] == hashes["SH-03"], f"case-fold 'a'=='A': 0x{hashes['SH-02']:08x}"))
    rows.append(("SH-EQ2", hashes["SH-04"] == hashes["SH-05"], f"slash-fold 'a/b/c'=='A\\\\B\\\\C': 0x{hashes['SH-04']:08x}"))
    rows.append(("SH-EQ3", hashes["SH-11"] == hashes["SH-12"], f"1023-byte clamp 'x'*1023=='x'*1050: 0x{hashes['SH-11']:08x}"))
    return rows


def run_game_suite(game_path):
    m = Machine(game_path)
    m.install_msvcr_math()
    m.install_engine_alloc(("Storm.dll", "#401"), ("Storm.dll", "#403"))
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    # 映射 0x00000000 零页以支持 x86-32 SEH fs:[0] 帧链读写
    m.mu.mem_map(0x00000000, 0x1000)
    # BSS 常用常量
    m.wf(0x6FBB81D0, -1.0)
    m.wf(0x6FBB81D4, 0.0)
    m.wf(0x6FBB81D8, 1.0)
    m.wf(0x6FBB81DC, 2.0)
    m.wf(0x6FBB81E0, 3.0)
    m.wf(0x6FBEDE70, 128.0)
    m.wf(0x6FBEDE74, 64.0)
    # stack cookie check noop（保留原始 EAX）
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_EAX)))

    # Hook MSVCR120.dll!sprintf (用于 R2SW 0x6f052fe0 的 "%d" 与 "%*d.%0*d")
    def imp_sprintf(mm, ab):
        dst = mm.r32(ab)
        fmt = r_cstr(mm, mm.r32(ab + 4))
        if fmt == "%d":
            val = u32i(mm.r32(ab + 8))
            out = f"{val}"
        elif fmt == "%*d.%0*d":
            w_int = u32i(mm.r32(ab + 8))
            v_int = u32i(mm.r32(ab + 12))
            w_frac = u32i(mm.r32(ab + 16))
            v_frac = u32i(mm.r32(ab + 20))
            out = f"{v_int:{w_int}d}.{v_frac:0{w_frac}d}"
        else:
            raise RuntimeError(f"unexpected sprintf fmt={fmt!r}")
        b = out.encode("ascii") + b"\0"
        mm.w(dst, b)
        return (0, len(b) - 1)  # __cdecl

    m.set_import(("MSVCR120.dll", "sprintf"), imp_sprintf)
    m.set_import(("MSVCR120.dll", "isdigit"), lambda mm, ab: (0, 1 if 0x30 <= (mm.r32(ab) & 0xFF) <= 0x39 else 0))
    m.set_import(("MSVCR120.dll", "isspace"), lambda mm, ab: (0, 1 if (mm.r32(ab) & 0xFF) in (0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x20) else 0))

    rows = []

    def add(vid, ok, msg):
        rows.append((vid, ok, msg))

    def pf(val):
        p = m.alloc(4)
        m.wf(p, val)
        return p

    def pu(u):
        # 按原始 u32 位型写入 float（用于 inf / 超范围向量）
        p = m.alloc(4)
        m.w32(p, u & 0xFFFFFFFF)
        return p

    # ===== §1 Q4-A 软浮点数学（27 组） =====
    for idx, deg in enumerate([0.0, 90.0, 180.0, -45.0], 1):
        eax, _ = m.call(0x6F1DF360, args=(pf(deg),))
        got = u32f(eax)
        exp = deg * (math.pi / 180.0)
        add(f"M-DEG{idx}", abs(got - exp) < 1e-4, f"Deg2Rad({deg}) -> {got:.6f} (0x{eax:08x}, exp={exp:.6f})")

    for idx, rad in enumerate([0.0, math.pi, -math.pi / 2.0], 1):
        eax, _ = m.call(0x6F1F27F0, args=(pf(rad),))
        got = u32f(eax)
        exp = rad * (180.0 / math.pi)
        add(f"M-RAD{idx}", abs(got - exp) < 1e-3, f"Rad2Deg({rad:.5f}) -> {got:.5f} (0x{eax:08x}, exp={exp:.5f})")

    for idx, (x, exp) in enumerate([(-1.0, math.pi), (0.0, math.pi / 2), (0.5, math.pi / 3), (1.0, 0.0), (1.5, 0.0)], 1):
        eax, _ = m.call(0x6F1D9B90, args=(pf(x),))
        got = u32f(eax)
        add(f"M-ACOS{idx}", abs(got - exp) < 2e-3, f"Acos({x}) -> {got:.6f} (0x{eax:08x}, exp={exp:.6f})")

    for idx, (x, exp) in enumerate([(-1.0, -math.pi / 2), (0.0, 0.0), (0.5, math.pi / 6), (1.0, math.pi / 2), (-2.0, 0.0)], 1):
        eax, _ = m.call(0x6F1DA810, args=(pf(x),))
        got = u32f(eax)
        add(f"M-ASIN{idx}", abs(got - exp) < 2e-3, f"Asin({x}) -> {got:.6f} (0x{eax:08x}, exp={exp:.6f})")

    for idx, (x, exp) in enumerate([(0.0, 0.0), (1.0, math.pi / 4), (-1.0, -math.pi / 4)], 1):
        eax, _ = m.call(0x6F1DA8D0, args=(pf(x),))
        got = u32f(eax)
        add(f"M-ATAN{idx}", abs(got - exp) < 2e-3, f"Atan({x}) -> {got:.6f} (0x{eax:08x}, exp={exp:.6f})")

    for idx, (x, exp) in enumerate([(0.0, 0.0), (math.pi / 4, 1.0)], 1):
        eax, _ = m.call(0x6F1F8AC0, args=(pf(x),))
        got = u32f(eax)
        add(f"M-TAN{idx}", abs(got - exp) < 2e-3, f"Tan({x:.5f}) -> {got:.6f} (0x{eax:08x}, exp={exp:.6f})")

    for idx, (bx, ey, exp) in enumerate([(2.0, 10.0, 1024.0), (2.0, 0.0, 1.0), (0.0, -1.0, 0.0), (9.0, 0.5, 3.0), (-2.0, 3.0, -8.0)], 1):
        eax, _ = m.call(0x6F1F1F70, args=(pf(bx), pf(ey)))
        got = u32f(eax)
        add(f"M-POW{idx}", abs(got - exp) < 2e-2, f"Pow({bx},{ey}) -> {got:.6f} (0x{eax:08x}, exp={exp:.6f})")

    for idx, iv in enumerate([0, -123456], 1):
        eax, _ = m.call(0x6F1E7230, args=(iv & 0xFFFFFFFF,))
        got = u32f(eax)
        add(f"M-I2R{idx}", got == float(iv), f"I2R({iv}) -> {got:.1f} (0x{eax:08x})")

    for idx, (fv, exp) in enumerate([(3.9, 3), (-3.9, -3), (1e20, 0x7FFFFFFF), (-1e20, -0x7FFFFFFF)], 1):
        eax, _ = m.call(0x6F1F2710, args=(pf(fv),))
        got = u32i(eax)
        ok = (got == exp) if abs(fv) < 1e10 else (got in (exp, -0x80000000))
        add(f"M-R2I{idx}", ok, f"R2I({fv}) -> {got} (0x{eax:08x})")

    # ===== §2 Q4-C R2SW / S2R / SubString / SetRandomSeed（24 组） =====
    buf = m.alloc(0x100)
    r2sw_cases = [
        ("R2SW-1", 1.5, 0, 3, "1.500"),
        ("R2SW-2", -0.25, 0, 3, "-0.250"),
        ("R2SW-3", 1.234567, 0, -1, "1.234567"),
        ("R2SW-4", 2.5, 0, -1, "2.5"),
        ("R2SW-5", 3.0, 0, -1, "3.0"),
        ("R2SW-6", 1.9999, 0, 2, "2.00"),
        ("R2SW-7", 1.5, 6, 2, "   1.50"),
    ]
    for vid, fv, w, p, exp in r2sw_cases:
        m.w(buf, b"\0" * 64)
        m.call(0x6F052FE0, args=(w & 0xFFFFFFFF, p & 0xFFFFFFFF), ecx=pf(fv), edx=buf)
        got = r_cstr(m, buf)
        add(vid, got == exp, f"R2SW({fv}, w={w}, p={p}) -> {got!r} (exp={exp!r})")

    # 溢出分支：|x| 的指数域 >= 0x4f000000（即 >= 2^31）且 >= 0x6fb59478 钉值 -> 写 "inf"/"-inf"
    r2sw_inf_cases = [
        ("R2SW-8", 0x7F800000, "inf"),    # +inf
        ("R2SW-9", 0xFF800000, "-inf"),   # -inf
        ("R2SW-10", 0x7F7FFFFF, "inf"),   # FLT_MAX
        ("R2SW-11", 0x4F000000, "2147483840.000"),  # 2^31 边界：经 /10 软浮点循环舍入得 2147483840.000
    ]
    for vid, raw, exp in r2sw_inf_cases:
        m.w(buf, b"\0" * 64)
        m.call(0x6F052FE0, args=(0, 3), ecx=pu(raw), edx=buf)
        got = r_cstr(m, buf)
        add(vid, got == exp, f"R2SW(raw=0x{raw:08x}, w=0, p=3) -> {got!r} (exp={exp!r})")

    s2r_cases = [
        ("S2R-1", "123.456", 123.456),
        ("S2R-2", "-0.125", -0.125),
        ("S2R-3", " 12.3", 0.0),         # 无前导空白跳过！
        ("S2R-4", "12.5;99", 12.5),      # 分号终止
        ("S2R-5", "1234567899", 1234567808.0),  # 9 位尾数上限 + 第 10 位仍递推指数 (*10) -> f32 舍入 1234567808.0
        ("S2R-6", "abc", 0.0),
    ]
    p_s2r_out = m.alloc(4)
    for vid, s, exp in s2r_cases:
        m.w32(p_s2r_out, 0)
        m.call(0x6F053BF0, ecx=p_s2r_out, edx=w_cstr(m, s))
        got = m.rf(p_s2r_out)
        add(vid, abs(got - exp) <= max(1e-3, abs(exp) * 1e-5), f"S2R({s!r}) -> {got:.6f} (exp={exp})")

    # SubString 核心 0x6f0524f0：hook RCString 存取，实跑 i16 截断 + 原地 NUL 哨兵逻辑
    rc_str_map = {}
    rc_assigned = []
    m.add_func_hook(0x6F0516F0, lambda mm, ab: (0, rc_str_map.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6F051310, lambda mm, ab: (
        rc_assigned.append(r_cstr(mm, mm.r32(ab))) if mm.r32(ab) else rc_assigned.append(""),
        (1, mm.mu.reg_read(xr.UC_X86_REG_ECX)),
    )[1])
    m.add_func_hook(0x6F0512E0, lambda mm, ab: (1, mm.mu.reg_read(xr.UC_X86_REG_ECX)))
    # Storm!#506 (SStrLen) 被 0x6f0524f0 调用
    def imp_sstrlen(mm, ab):
        p = mm.r32(ab)
        if not p:
            return (1, 0)
        return (1, len(r_cstr(mm, p)))
    m.set_import(("Storm.dll", "#506"), imp_sstrlen)

    sub_cases = [
        ("SUB-1", "abcdef", 1, 4, "bcd"),
        ("SUB-2", "abcdef", 0, 6, "abcdef"),
        ("SUB-3", "abcdef", 3, 99, "def"),
        ("SUB-4", "abcdef", 4, 2, "ef"),      # end < start <= len: NUL 哨兵在 str[2]，读从 str+4 起 -> "ef"
        ("SUB-5", "abcdef", 3, 3, ""),
        ("SUB-6", "abcdef", 10, 12, ""),      # start > len -> ""
        ("SUB-7", "abcdef", 0, 65538, "ab"),  # i16 truncation: 65538 & 0xffff == 2
    ]
    p_src_rc = m.alloc(0x10)
    p_dst_rc = m.alloc(0x10)
    for vid, src_s, st, ed, exp in sub_cases:
        rc_assigned.clear()
        p_cstr = w_cstr(m, src_s)
        rc_str_map[p_src_rc] = p_cstr
        m.w(p_dst_rc, b"\0" * 16)
        m.call(0x6F0524F0, args=(p_dst_rc, st & 0xFFFFFFFF, ed & 0xFFFFFFFF), ecx=p_src_rc)
        got = rc_assigned[-1] if rc_assigned else ""
        # 验证原地 NUL 哨兵恢复完整
        restored = r_cstr(m, p_cstr)
        add(vid, got == exp and restored == src_s, f"SubString({src_s!r},{st},{ed}) -> {got!r} (exp={exp!r}, src_intact={restored==src_s})")

    # SetRandomSeed (0x6f1ae7e0 init + 0x6f199400 step)
    p_rng = m.alloc(16)
    for idx, seed in enumerate([0, 12345, 0x7FFFFFFF], 1):
        m.w(p_rng, b"\0" * 16)
        m.call(0x6F1AE7E0, args=(seed,), ecx=p_rng)
        s0, s1 = m.r32(p_rng), m.r32(p_rng + 4)
        eax_step, _ = m.call(0x6F199400, ecx=p_rng)
        # 复算 4 素数字节序（经真字节标定）：(%47)*4 << 24 | (%53)*4 << 16 | (%59)*4 << 8 | (%61)*4
        a, b, c, d = (seed % 59) * 4, (seed % 61) * 4, (seed % 53) * 4, (seed % 47) * 4
        exp_s1 = (d << 24) | (c << 16) | (a << 8) | b
        add(f"RNG-{idx}", s0 == seed and s1 == exp_s1, f"Seed({seed}) -> state=(0x{s0:08x},0x{s1:08x}) step0=0x{eax_step:08x}")

    # ===== §3 Q2 选择 / 对话 / 电影滤镜（12 组） =====
    gameui = m.alloc(0x500)
    worldf = m.alloc(0x400)
    m.w32(gameui + 0x3BC, worldf)
    # 挂 CGameUI 获取器 0x6f34f3a0 -> gameui
    m.add_func_hook(0x6F34F3A0, lambda mm, ab: (0, gameui))

    # EnableDragSelect / EnablePreSelect / EnableSelect (直接跑内层真字节)
    fake_drag_box = m.alloc(0x40)
    fake_vt = m.alloc(0x40)
    m.w32(fake_drag_box, fake_vt)
    drag_clear_called = []
    # vt+0x28 指向桩地址
    stub_drag = 0x6F34EB24  # pop ebp; ret 8 — 不能直接用，改用 0x6f1f25d0 (单一 ret)
    m.w32(fake_vt + 0x28, 0x6F1F25D0)
    m.w32(gameui + 0x218, fake_drag_box)
    m.call(0x6F34EB00, args=(1, 0), ecx=gameui)
    d1, d2 = m.r32(gameui + 0x290), m.r32(gameui + 0x294)
    m.call(0x6F34EB00, args=(0, 1), ecx=gameui)
    d3, d4 = m.r32(gameui + 0x290), m.r32(gameui + 0x294)
    add("SEL-1", (d1, d2, d3, d4) == (1, 0, 0, 1), f"EnableDragSelect -> (1,0)=({d1},{d2}), (0,1)=({d3},{d4})")

    m.add_func_hook(0x6F372DF0, lambda mm, ab: (drag_clear_called.append("pre_clear"), (0, 0))[1])
    m.add_func_hook(0x6F378420, lambda mm, ab: (0, 0))
    m.w32(gameui + 0x214, 0x1234)
    m.call(0x6F34EB30, args=(1, 0), ecx=gameui)
    p1, p2 = m.r32(gameui + 0x298), m.r32(gameui + 0x29C)
    add("SEL-2", (p1, p2) == (1, 0) and "pre_clear" in drag_clear_called, f"EnablePreSelect(1,0) -> ({p1},{p2}), pre_clear={len(drag_clear_called)}")

    # EnableSelect (state=1 写 [+0x2a0/+0x2a4] 并刷新 UI 面板 0x6f37cc00 / 0x6f354fc0)
    m.add_func_hook(0x6F37CC00, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F354FC0, lambda mm, ab: (1, 0))
    m.call(0x6F34EB70, args=(1, 1), ecx=gameui)
    s1, s2 = m.r32(gameui + 0x2A0), m.r32(gameui + 0x2A4)
    add("SEL-3", (s1, s2) == (1, 1), f"EnableSelect(1,1) -> [+0x2a0,+0x2a4]=({s1},{s2})")

    # GetPlayerSelectable (0x6f1e3fc0 -> bit 6 of [player+0x25c])
    fake_player = m.alloc(0x300)
    player_map = {0x200001: fake_player}
    m.add_func_hook(0x6F1D03D0, lambda mm, ab: (0, player_map.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    m.w32(fake_player + 0x25C, 0x40)
    r_sel1, _ = m.call(0x6F1E3FC0, args=(0x200001,))
    m.w32(fake_player + 0x25C, 0x00)
    r_sel0, _ = m.call(0x6F1E3FC0, args=(0x200001,))
    r_seln, _ = m.call(0x6F1E3FC0, args=(0x999999,))
    add("SEL-4", (r_sel1, r_sel0, r_seln) == (1, 0, 0), f"GetPlayerSelectable -> bit6=1:{r_sel1}, bit6=0:{r_sel0}, null:{r_seln}")

    # DialogSetAsync (0x6f1dfbc0 -> 0x6f1d08d0 -> [dialog+0x34]=1)
    fake_dlg = m.alloc(0x60)
    m.add_func_hook(0x6F1D08D0, lambda mm, ab: (0, fake_dlg if mm.mu.reg_read(xr.UC_X86_REG_ECX) == 0x300001 else 0))
    m.call(0x6F1DFBC0, args=(0x300001,))
    add("DLG-1", m.r32(fake_dlg + 0x34) == 1, f"DialogSetAsync -> [dialog+0x34]={m.r32(fake_dlg + 0x34)}")

    # SetCineFilterBlendMode (0x6f1f43d0 -> 0x6f3af110)
    blend_log = []
    m.add_func_hook(0x6F3AF110, lambda mm, ab: (blend_log.append(mm.r32(ab)), (1, 0))[1])
    for bv in (0, 1, 2, 3, 4, 5, 6, 99):
        m.call(0x6F1F43D0, args=(bv,))
    add("CF-1", blend_log == [0, 1, 2, 3, 4, 5], f"SetCineFilterBlendMode(0..5,6,99) -> forwarded={blend_log}")

    # SetCineFilterTexMapFlags (0x6f1f47b0 -> 0x6f3b3b70 writes [CCineFilter+0x3c])
    cine_base = worldf + 0x254
    tmf_out = []
    for tv in (0, 1, 2, 3, 4):
        m.w32(cine_base + 0x3C, 0xDEAD)
        m.call(0x6F1F47B0, args=(tv,))
        tmf_out.append(m.r32(cine_base + 0x3C))
    # Formula: if tv < 4: ((tv & 1) << 2) | (tv & 0xffffffc1) | 1 -> 0->1, 1->5, 2->1, 3->5; 4->ignored(0xDEAD)
    add("CF-2", tmf_out == [1, 5, 1, 5, 0xDEAD], f"SetCineFilterTexMapFlags(0..4) -> {[hex(x) for x in tmf_out]}")

    # DisplayCineFilter / IsCineFilterDisplayed (0x6f1dfc90 / 0x6f1e7820) & SetCineFilterDuration (0x6f1f4470)
    m.call(0x6F1F4470, args=(pf(4.5),))
    cf_dur = m.rf(cine_base + 0x08)
    m.w32(cine_base + 0x0C, 0)
    r_cf0, _ = m.call(0x6F1E7820)
    m.w32(cine_base + 0x0C, 1)
    r_cf1, _ = m.call(0x6F1E7820)
    add("CF-3", abs(cf_dur - 4.5) < 1e-5 and (r_cf0, r_cf1) == (0, 1), f"CineFilter dur={cf_dur}, IsDisplayed=(0->{r_cf0},1->{r_cf1})")

    # EnableUserUI / ForceCinematicSubtitles
    m.call(0x6F1E0060, args=(1,))
    m.call(0x6F1E0CD0, args=(1,))
    add("CF-4", m.r32(gameui + 0x1B0) == 1 and m.r32(gameui + 0x28C) == 1, f"EnableUserUI={m.r32(gameui+0x1b0)}, ForceSubtitles={m.r32(gameui+0x28c)}")

    # ===== §4 Q3 传送门 Waygate & 杂项判定（9 组） =====
    # Waygate 表对象: [pathmap+0x250] = wg_mgr; [wg_mgr+0x3c] = entry_arr (stride 12 bytes)
    wg_mgr = m.alloc(0x80)
    wg_arr = m.alloc(0x400)
    wg_meta = m.alloc(0x80)
    m.w32(wg_mgr + 0x3C, wg_arr)
    m.w32(wg_mgr + 0x1C, wg_meta)
    # 设格子缩放系数 [+0x64]=1.0 (grid->local), [+0x68]=1.0 (local->grid)
    m.wf(wg_meta + 0x64, 1.0)
    m.wf(wg_meta + 0x68, 1.0)
    # 0x6f1112c0(id=3, active=1) / 0x6f111950(id=3)
    m.call(0x6F1112C0, args=(3, 1), ecx=wg_mgr)
    wg_a1, _ = m.call(0x6F111950, args=(3,), ecx=wg_mgr)
    m.call(0x6F1112C0, args=(3, 0), ecx=wg_mgr)
    wg_a0, _ = m.call(0x6F111950, args=(3,), ecx=wg_mgr)
    add("WG-1", (wg_a1, wg_a0) == (1, 0), f"Waygate bit0: set(1)->{wg_a1}, set(0)->{wg_a0} (stride=12 @ +0x24)")

    # 0x6f1112f0(id, float2*) & 0x6f111a70(out_f2*, id) 验证格子中心 +0.5f 对齐！
    # 注意 0x6f1112f0 把 [wg_arr + id*12 + 4/+8] 写入 floor(x)/floor(y)，0x6f111a70 读出并 +0.5f
    wg_pathmap = m.alloc(0x300)
    m.w32(wg_pathmap + 0x250, wg_mgr)
    p_in2 = m.alloc(8)
    p_out2 = m.alloc(8)
    for idx, (ix, iy, ex, ey) in enumerate([(10.9, 20.1, 10.5, 20.5), (0.0, 0.0, 0.5, 0.5), (5.5, 7.99, 5.5, 7.5)], 1):
        m.wf(p_in2, ix)
        m.wf(p_in2 + 4, iy)
        m.call(0x6F1094A0, args=(2, p_in2), ecx=wg_pathmap)
        m.call(0x6F109D30, args=(p_out2, 2), ecx=wg_pathmap)
        ox, oy = m.rf(p_out2), m.rf(p_out2 + 4)
        add(f"WG-XY{idx}", abs(ox - ex) < 1e-4 and abs(oy - ey) < 1e-4, f"WaygateDest({ix},{iy}) -> ({ox:.2f},{oy:.2f}) (exp=({ex},{ey}))")

    # IsSuspendedXP (0x6f1e83e0): null -> 1, illusion (+0x5c&0x40000000) -> 1, real hero -> 0x6f66eac0
    unit_map = {}
    m.add_func_hook(0x6F1D1550, lambda mm, ab: (0, unit_map.get(mm.mu.reg_read(xr.UC_X86_REG_ECX), 0)))
    # 0x6f037350 checks unit pointer validity (returns obj with [+0xc]==0x2b61676c '+agl' or unit)
    agl_ok = m.alloc(0x30)
    m.w32(agl_ok + 0x0C, 0x2B61676C)
    m.w32(agl_ok + 0x20, 0)
    m.add_func_hook(0x6F037350, lambda mm, ab: (0, agl_ok))
    m.add_func_hook(0x6F66EAC0, lambda mm, ab: (0, 0))  # hero non-suspended returns 0
    u_ill = m.alloc(0x100)
    m.w32(u_ill + 0x30, 0x4870616C)  # 'Hpal' (hero)
    m.w32(u_ill + 0x5C, 0x40000000)  # illusion bit
    u_hero = m.alloc(0x100)
    m.w32(u_hero + 0x30, 0x4870616C)  # 'Hpal' (real hero)
    m.w32(u_hero + 0x5C, 0x0)
    u_foot = m.alloc(0x100)
    m.w32(u_foot + 0x30, 0x68666F6F)  # 'hfoo' (non-hero: top byte 'h' not in 'A'..'Z')
    m.w32(u_foot + 0x5C, 0x0)
    unit_map[0x400001] = u_ill
    unit_map[0x400002] = u_hero
    unit_map[0x400003] = u_foot
    r_xp_null, _ = m.call(0x6F1E83E0, args=(0x999999,))
    r_xp_foot, _ = m.call(0x6F1E83E0, args=(0x400003,))
    r_xp_ill, _ = m.call(0x6F1E83E0, args=(0x400001,))
    r_xp_hero, _ = m.call(0x6F1E83E0, args=(0x400002,))
    add("XP-1", (r_xp_null, r_xp_foot, r_xp_ill, r_xp_hero) == (1, 1, 1, 0),
        f"IsSuspendedXP: null->{r_xp_null}, hfoo->{r_xp_foot}, Hpal(ill)->{r_xp_ill}, Hpal->{r_xp_hero}")

    # ===== §5 Q5 科技升级 / 版本兼容 / 地图标志 / 战役种族（12 组） =====
    # UnitSetUpgradeProgress (0x6f1fb2d0): 无符号 cmovb (<=100) + and-clamp -> 0x6f471b90(pct) [ret 4]
    upg_log = []
    m.add_func_hook(0x6F471B90, lambda mm, ab: (upg_log.append(mm.r32(ab)), (1, 0))[1])
    for pct in (-5, 0, 42, 100, 150):
        m.call(0x6F1FB2D0, args=(0x400002, pct & 0xFFFFFFFF))
    # 注意 0x6f1fb2ec 为无符号 cmovb：负数 0xfffffffb > 0x64 故真字节钳位至 100！
    add("TECH-1", upg_log == [100, 0, 42, 100, 100], f"UnitSetUpgradeProgress(-5,0,42,100,150) -> clamped={upg_log}")

    # GetPlayerTechCount (0x6f1e4190 -> 0x6f2486d0(tech, flags)): flags=0x10 (specificonly=1) vs 0x18 (specificonly=0)
    tech_flags = []
    m.add_func_hook(0x6F2486D0, lambda mm, ab: (tech_flags.append((mm.r32(ab), mm.r32(ab + 4))), (2, 7))[1])
    c_spec, _ = m.call(0x6F1E4190, args=(0x200001, 0x52686D65, 1))
    c_all, _ = m.call(0x6F1E4190, args=(0x200001, 0x52686D65, 0))
    add("TECH-2", tech_flags == [(0x52686D65, 0x10), (0x52686D65, 0x18)] and c_spec == 7 and c_all == 7,
        f"GetPlayerTechCount flags -> spec=0x{tech_flags[0][1]:x}, all=0x{tech_flags[1][1]:x}")

    # VersionCompatible (0x6f1fb6c0 -> 0x6f029b80): 2x2 matrix @ 0x6fb592b8 vs [0x6fb592f0]
    for cur in (0, 1):
        m.w32(0x6FB592F0, cur)
        for ver, exp in [(0, 1), (1, 1 if cur == 1 else 0)]:
            eax, _ = m.call(0x6F1FB6C0, args=(ver,))
            add(f"VER-C{cur}{ver}", eax == exp, f"VersionCompatible(cur={cur}, ver={ver}) -> {eax} (exp={exp})")

    # VersionSupported (0x6f1fb6e0 -> 0x6f029ba0)
    m.w32(0x6FBB80E0, 1)
    m.w32(0x6FBB80E4, 1)
    vs0, _ = m.call(0x6F1FB6E0, args=(0,))
    vs1, _ = m.call(0x6F1FB6E0, args=(1,))
    add("VER-S1", (vs0, vs1) == (1, 1), f"VersionSupported(0,1) -> ({vs0},{vs1})")

    # SetMapFlag (0x6f1f5ec0): [[CGameState+0x30]+0x38]
    gs = m.alloc(0x400)
    gs_cfg = m.alloc(0x100)
    m.w32(0x6FBE4238, gs)
    m.w32(gs + 0x30, gs_cfg)
    m.w32(gs_cfg + 0x38, 0)
    m.call(0x6F1F5EC0, args=(0x4000, 1))
    f_set = m.r32(gs_cfg + 0x38)
    m.call(0x6F1F5EC0, args=(0x4000, 0))
    f_clr = m.r32(gs_cfg + 0x38)
    add("MAPF-1", f_set == 0x4000 and f_clr == 0, f"SetMapFlag(0x4000): set->0x{f_set:x}, clr->0x{f_clr:x}")

    # SetCampaignMenuRace (0x6f1f4380): RoC ([0x6fb592f0]==0) swaps ORC(2)<->UNDEAD(3) via 0x6f1c1040 -> 0x6f1f43b0; TFT (==1) noop
    camp_race_log = []
    m.add_func_hook(0x6F1F43B0, lambda mm, ab: (camp_race_log.append(mm.r32(ab)), (0, 0))[1])
    m.w32(0x6FB592F0, 0)  # RoC
    for r in (1, 2, 3, 4):
        m.call(0x6F1F4380, args=(r,))
    roc_res = list(camp_race_log)
    camp_race_log.clear()
    m.w32(0x6FB592F0, 1)  # TFT
    m.call(0x6F1F4380, args=(2,))
    tft_res = list(camp_race_log)
    add("CAMP-1", roc_res == [1, 3, 2, 4] and tft_res == [], f"SetCampaignMenuRace: RoC(1,2,3,4)->{roc_res}, TFT(2)->{tft_res}")

    return rows


def main():
    root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    game_path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(root, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
    storm_path = sys.argv[2] if len(sys.argv) > 2 else os.path.join(root, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")

    gsha = hashlib.sha256(open(game_path, "rb").read()).hexdigest()
    ssha = hashlib.sha256(open(storm_path, "rb").read()).hexdigest()
    assert gsha == GAME_DLL_SHA256, f"Game.dll sha256 mismatch: {gsha}"
    assert ssha == STORM_DLL_SHA256, f"Storm.dll sha256 mismatch: {ssha}"

    print("# E-0328 uc_emu32 真字节执行对拍摘要（M1-EV：数学/字符串/StringHash/SubString/R2SW/S2R/Waygate/滤镜/选择/科技/流程）")
    print(f"Game.dll  sha256={gsha}")
    print(f"Storm.dll sha256={ssha}")

    rows = []
    print("\n## §1 Storm.dll!#590 (StringHash) 真字节对拍")
    for vid, ok, msg in run_storm_suite(storm_path):
        rows.append((vid, ok, msg))
        print(f"  [{'PASS' if ok else 'FAIL'}] {vid:8s} {msg}")

    print("\n## §2 Game.dll 真字节执行向量（数学/字符串/选择/滤镜/Waygate/科技/流程）")
    for vid, ok, msg in run_game_suite(game_path):
        rows.append((vid, ok, msg))
        print(f"  [{'PASS' if ok else 'FAIL'}] {vid:8s} {msg}")

    passed = sum(1 for _, ok, _ in rows if ok)
    failed = len(rows) - passed
    print(f"\nSUMMARY: passed={passed} failed={failed} total={len(rows)}")
    if failed != 0:
        sys.exit(1)


if __name__ == "__main__":
    main()
