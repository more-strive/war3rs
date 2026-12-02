# -*- coding: utf-8 -*-
"""E-0323 真字节执行探针（uc_emu32）：镜头 Camera（≥30 组）＋ 战争迷雾/可见性 Fog（≥20 组）。

用法：
  python -I evidence/parsers/probe_e0323_camera_fog_emu.py          # 运行并打印全部断言
  python -I evidence/parsers/probe_e0323_camera_fog_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0323_camera_fog_emu.py --check  # 校验摘要字节一致

只读盘面 Game.dll 1.27.0.52240，经 unicorn 映射真实指令流对拍独立参考模型；
零 REA job、零 crates/ 改动、零 War3.exe 启动或 attach。
"""
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
_PYLIB = os.path.join(ROOT, ".local", "pylib")
if os.path.isdir(_PYLIB) and _PYLIB not in sys.path:
    sys.path.insert(0, _PYLIB)

import uc_emu32 as uc  # noqa: E402
from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_EDX  # noqa: E402
from probe_e0308_hero_static import GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "e0323-camera-fog-emu.txt")
GAME_PATH = os.path.join(ROOT, GAME_DLL_REL)
PI_F32 = struct.unpack("<f", struct.pack("<I", 0x40490fdb))[0]
TWO_PI_F32 = struct.unpack("<f", struct.pack("<I", 0x40c90fdb))[0]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", float(x)))[0]


def u32f(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def f32u(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xffffffff))[0]


def make_machine():
    m = uc.Machine(GAME_PATH)
    names = {slot: (d, n) for d, n, slot, _ in m.imports}

    def tslot(va):
        assert m.r(va, 2) == b"\xff\x25", hex(va)
        return m.r32(va + 2)

    m.install_engine_alloc(names[tslot(0x6F120628)], names[tslot(0x6F1205CE)])
    realloc_key = names[tslot(0x6F12062E)]

    def _realloc(mm, ab):
        old, size = mm.r32(ab), mm.r32(ab + 4)
        p = mm.alloc(max(size, 4))
        if old and size:
            mm.mu.mem_write(p, bytes(mm.mu.mem_read(old, size)))
        return 5, p

    m.set_import(realloc_key, _realloc)

    def _memset(mm, ab):
        dst, val, n = mm.r32(ab), mm.r32(ab + 4) & 0xff, mm.r32(ab + 8)
        if n:
            mm.mu.mem_write(dst, bytes([val]) * n)
        return 0, dst

    m.set_import(("MSVCR120.dll", "memset"), _memset)
    # 0 页供 SEH fs:[0] 读写（不改动任何逻辑）
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xffffffff)
    # 置全局零浮点 DAT_6fbb81d4 = 0.0f
    m.w32(0x6fbb81d4, 0)
    orig_call = m.call
    m.call = lambda entry, args=(), ecx=None, edx=None, max_insns=2000000: orig_call(
        entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns
    )[0]
    return m


def call_x87_f32(m, target, args=(), ecx=0, edx=0, cdecl=True):
    """调用返回值为 x87 st(0) 的函数，经小跳板 `call target; fstp [out]; ret` 捕获精确 f32。"""
    out_va = m.alloc(8)
    stub = m.alloc(0x40)
    # 若 cdecl，先按栈参压入；更简：由 Machine.call 直接调一个 cdecl 包装（参数在 [esp+4..]），
    # 但此处直接在 stub 内 mov ecx/edx + push args + call target + (add esp) + fstp [out_va] + ret
    code = bytearray()
    code += b"\xb9" + struct.pack("<I", ecx & 0xffffffff)  # mov ecx, imm32
    code += b"\xba" + struct.pack("<I", edx & 0xffffffff)  # mov edx, imm32
    for a in reversed(args):
        code += b"\x68" + struct.pack("<I", a & 0xffffffff)  # push imm32
    call_ip = stub + len(code)
    rel = (target - (call_ip + 5)) & 0xffffffff
    code += b"\xe8" + struct.pack("<I", rel)  # call target
    if cdecl and args:
        code += b"\x83\xc4" + bytes([4 * len(args)])  # add esp, 4*n
    code += b"\xd9\x1d" + struct.pack("<I", out_va)  # fstp dword ptr [out_va]
    code += b"\xc3"  # ret
    m.mu.mem_write(stub, bytes(code))
    m.call(stub)
    return m.rf(out_va)


def run_camera_suite(chk, emit):
    emit("")
    emit("[A] 镜头 Camera 真字节向量（uc_emu32）")
    m = make_machine()

    # 合成 CGameUI / CCameraWar3 / CCameraSetup 对象与状态记录器
    gameui = m.alloc(0x400)
    cam = m.alloc(0x700)
    cam_scene = m.alloc(0x100)
    m.w32(gameui + 0x254, cam)
    m.w32(cam + 0x34, cam_scene)
    m.w32(cam + 0x40, cam_scene)

    state = {
        "stats": {},          # stat_va -> f32
        "cancels": [],        # field ids passed to FUN_6f346ae0
        "tweens": [],         # (field, dur, rate) passed to FUN_6f341600
        "pan_calls": [],      # ('pan'|'pan_timed', x, y, z_or_dur, ...)
        "set_field_log": [],  # (field, val, dur, is_deg) captured via hook on CameraSetupApply test
        "handle_map": {},     # handle -> ptr
        "eye_vec": (111.0, 222.0, 333.0),
        "tgt_vec": (444.0, 555.0, 666.0),
        "last_vec3_set": None,
        "reset_pan_cancel": 0,
    }

    # 挂接 GetGameUI / GetCameraMgr
    m.add_func_hook(0x6f34f3a0, lambda mm, ab: (0, gameui))
    m.add_func_hook(0x6f34da20, lambda mm, ab: (0, cam))

    # FloatStat get/set：直接读写 state["stats"][ecx]
    def hk_fget(mm, ab):
        ecx = mm.mu.reg_read(UC_X86_REG_ECX)
        out = mm.r32(ab)
        val = state["stats"].get(ecx, 0.0)
        mm.wf(out, val)
        return (1, out)

    def hk_fset(mm, ab):
        ecx = mm.mu.reg_read(UC_X86_REG_ECX)
        vptr = mm.r32(ab)
        state["stats"][ecx] = mm.rf(vptr)
        return (1, ecx)

    # AngleStat get/set：走真实 FUN_6f045760 包回 [0, 2pi)！
    def hk_aget(mm, ab):
        ecx = mm.mu.reg_read(UC_X86_REG_ECX)
        out = mm.r32(ab)
        val = state["stats"].get(ecx, 0.0)
        # 复现 FUN_6f045880: wrap [0, 2pi)
        w = val % TWO_PI_F32
        if w < 0.0:
            w += TWO_PI_F32
        mm.wf(out, f32(w))
        return (1, out)

    def hk_aset(mm, ab):
        ecx = mm.mu.reg_read(UC_X86_REG_ECX)
        vptr = mm.r32(ab)
        val = mm.rf(vptr)
        w = val % TWO_PI_F32
        if w < 0.0:
            w += TWO_PI_F32
        state["stats"][ecx] = f32(w)
        return (1, ecx)

    m.add_func_hook(0x6f03adf0, hk_fget)
    m.add_func_hook(0x6f03afb0, hk_fset)
    m.add_func_hook(0x6f045740, hk_aget)
    m.add_func_hook(0x6f045720, hk_aset)
    m.add_func_hook(0x6f346ae0, lambda mm, ab: (state["cancels"].append(mm.r32(ab)), (1, 0))[1])
    m.add_func_hook(0x6f341600, lambda mm, ab: (
        state["tweens"].append((mm.r32(ab), mm.rf(ab + 4), mm.rf(ab + 8))), (3, 0))[1])
    m.add_func_hook(0x6f346ff0, lambda mm, ab: (state.__setitem__("reset_pan_cancel", state["reset_pan_cancel"] + 1), (0, 0))[1])
    m.add_func_hook(0x6f0434f0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6f02a2f0, lambda mm, ab: (1, 0))  # MiscData listener default -> 0.0 (st0 untouched, safe in reset)

    def hk_xform_get(mm, ab):
        slot = mm.mu.reg_read(UC_X86_REG_EDX)
        out = mm.r32(ab)
        vx, vy, vz = state["eye_vec"] if slot == 7 else state["tgt_vec"]
        mm.wf(out, vx)
        mm.wf(out + 4, vy)
        mm.wf(out + 8, vz)
        return (1, out)

    m.add_func_hook(0x6f18ea90, hk_xform_get)
    m.add_func_hook(0x6f03b630, lambda mm, ab: (
        state.__setitem__("last_vec3_set", (mm.rf(mm.r32(ab)), mm.rf(mm.r32(ab) + 4), mm.rf(mm.r32(ab) + 8))),
        (1, 0))[1])
    m.add_func_hook(0x6f1ced50, lambda mm, ab: (0, state["handle_map"].get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6f1d1550, lambda mm, ab: (0, state["handle_map"].get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6f347330, lambda mm, ab: (1, 0))

    def mk_farg(val):
        p = m.alloc(4)
        m.wf(p, val)
        return p

    # --- A1: CameraSetSmoothingFactor (4) ---
    for i, (inp, exp) in enumerate([(-5.0, 0.0), (0.0, 0.0), (3.5, 3.5), (25.0, 10.0)], 1):
        m.call(0x6f1daa60, [mk_farg(inp)])
        got = m.rf(cam + 0x5bc)
        chk("A1.%d CameraSetSmoothingFactor(%r) -> +0x5bc==%r" % (i, inp, exp), got == exp, "got=%r" % got)

    # --- A2: Source/Target Noise + Ex + disable threshold (6) ---
    m.call(0x6f1daa90, [mk_farg(10.0), mk_farg(2.0)])
    chk("A2.1 SourceNoise(10,2) enables & scales",
        m.r32(cam + 0x31c) == 1 and m.r32(cam + 0x320) == 0
        and m.rf(cam + 0x3c4) == -10.0 and m.rf(cam + 0x3c8) == 2.5
        and m.rf(cam + 0x3d4) == -2.5 and m.rf(cam + 0x3d8) == 10.0
        and abs(m.rf(cam + 0x3f4) - 1.6) < 1e-6 and m.rf(cam + 0x3f8) == 2.0
        and abs(m.rf(cam + 0x3fc) - 0.02) < 1e-6 and abs(m.rf(cam + 0x400) - 0.02) < 1e-6)

    m.call(0x6f1dab30, [mk_farg(10.0), mk_farg(2.0), 1])
    chk("A2.2 SourceNoiseEx(10,2,1) sets vertOnly(+0x320)=1", m.r32(cam + 0x31c) == 1 and m.r32(cam + 0x320) == 1)

    m.call(0x6f1daa90, [mk_farg(0.0), mk_farg(2.0)])
    chk("A2.3 SourceNoise(0,2) disables (+0x31c=0 via FUN_6f347310)", m.r32(cam + 0x31c) == 0)

    m.call(0x6f1dabd0, [mk_farg(8.0), mk_farg(5.0)])
    chk("A2.4 TargetNoise(8,5) enables & scales",
        m.r32(cam + 0x1e4) == 1 and m.r32(cam + 0x1e8) == 0
        and m.rf(cam + 0x28c) == -8.0 and m.rf(cam + 0x290) == 2.0
        and m.rf(cam + 0x29c) == -2.0 and m.rf(cam + 0x2a0) == 8.0
        and abs(m.rf(cam + 0x2bc) - 4.0) < 1e-5 and m.rf(cam + 0x2c0) == 5.0
        and abs(m.rf(cam + 0x2c4) - 0.05) < 1e-6)

    m.call(0x6f1dac80, [mk_farg(8.0), mk_farg(5.0), 1])
    chk("A2.5 TargetNoiseEx(8,5,1) sets vertOnly(+0x1e8)=1", m.r32(cam + 0x1e4) == 1 and m.r32(cam + 0x1e8) == 1)

    m.call(0x6f1dabd0, [mk_farg(0.0), mk_farg(5.0)])
    chk("A2.6 TargetNoise(0,5) disables (+0x1e4=0 via FUN_6f347320)", m.r32(cam + 0x1e4) == 0)

    # --- A3: 真实角度回卷 & 最短角差 FUN_6f3426a0 / FUN_6f045760 / FUN_6f11fe70 (6) ---
    # FUN_6f3426a0 原版不对称门：x < -2pi 或 x < +2pi 才跳回卷体，x >= +2pi 直返原值（Blizzard 原生怪癖）
    w1 = call_x87_f32(m, 0x6f3426a0, [u32f(7.0)], cdecl=False)  # ret 4
    chk("A3.1 FUN_6f3426a0(7.0) >= +2pi returns 7.0 unwrapped (original jb-quirk)", w1 == 7.0, "got=%r" % w1)
    w2 = call_x87_f32(m, 0x6f3426a0, [u32f(-7.0)], cdecl=False)
    chk("A3.2 FUN_6f3426a0(-7.0) < -2pi wraps to -7.0 + 2pi", abs(w2 - (-7.0 + TWO_PI_F32)) < 1e-5, "got=%r" % w2)

    out_p = m.alloc(4)
    m.call(0x6f045760, [], ecx=out_p, edx=mk_farg(-0.5))
    chk("A3.3 FUN_6f045760(-0.5) wraps to 2pi-0.5", abs(m.rf(out_p) - (TWO_PI_F32 - 0.5)) < 1e-5, "got=%r" % m.rf(out_p))
    m.call(0x6f045760, [], ecx=out_p, edx=mk_farg(7.5))
    chk("A3.4 FUN_6f045760(7.5) wraps to 7.5-2pi", abs(m.rf(out_p) - (7.5 - TWO_PI_F32)) < 1e-5, "got=%r" % m.rf(out_p))

    m.call(0x6f11fe70, [mk_farg(6.2)], ecx=out_p, edx=mk_farg(0.1))
    chk("A3.5 FUN_6f11fe70(cur=0.1,tgt=6.2) shortest arc ~ -0.1832",
        abs(m.rf(out_p) - (6.2 - 0.1 - TWO_PI_F32)) < 1e-4, "got=%r" % m.rf(out_p))
    m.call(0x6f11fe70, [mk_farg(0.1)], ecx=out_p, edx=mk_farg(6.2))
    chk("A3.6 FUN_6f11fe70(cur=6.2,tgt=0.1) shortest arc ~ +0.1832",
        abs(m.rf(out_p) - (0.1 - 6.2 + TWO_PI_F32)) < 1e-4, "got=%r" % m.rf(out_p))

    # --- A4: SetCameraField / AdjustCameraField / GetCameraField (10) ---
    state["cancels"].clear()
    state["tweens"].clear()
    m.call(0x6f1f4170, [0, mk_farg(2000.0), mk_farg(0.0)])
    gf0 = f32u(m.call(0x6f1e19f0, [0]))
    chk("A4.1 SetCameraField(DIST=0, 2000, dur=0) immediate & GetCameraField(0)==2000",
        gf0 == 2000.0 and state["cancels"] == [0] and len(state["tweens"]) == 0, "gf0=%r" % gf0)

    state["cancels"].clear()
    m.call(0x6f1f4170, [2, mk_farg(304.0), mk_farg(0.0)])
    gf2 = f32u(m.call(0x6f1e19f0, [2]))
    exp_304_rad = f32(f32(304.0 * PI_F32) / 180.0)
    chk("A4.2 SetCameraField(AOA=2, 304deg, 0) -> GetCameraField(2) returns RADIANS",
        abs(gf2 - exp_304_rad) < 1e-5, "got=%r exp=%r" % (gf2, exp_304_rad))

    m.call(0x6f1f4170, [5, mk_farg(450.0), mk_farg(0.0)])
    gf5 = f32u(m.call(0x6f1e19f0, [5]))
    chk("A4.3 SetCameraField(ROT=5, 450deg, 0) wraps to pi/2 rad",
        abs(gf5 - PI_F32 / 2.0) < 1e-5, "got=%r" % gf5)

    state["tweens"].clear()
    m.call(0x6f1f4170, [0, mk_farg(2500.0), mk_farg(2.0)])
    chk("A4.4 SetCameraField(DIST=0, 2500, dur=2) tweens rate=250/s",
        len(state["tweens"]) == 1 and state["tweens"][0][0] == 0
        and state["tweens"][0][1] == 2.0 and abs(state["tweens"][0][2] - 250.0) < 1e-5,
        str(state["tweens"]))

    # ROT shortest-arc tween: cur=10 deg -> tgt=350 deg over 2s => delta=-20 deg => rate=-10 deg/s in rad
    m.call(0x6f1f4170, [5, mk_farg(10.0), mk_farg(0.0)])
    state["tweens"].clear()
    m.call(0x6f1f4170, [5, mk_farg(350.0), mk_farg(2.0)])
    exp_rate = f32((-20.0 * PI_F32 / 180.0) / 2.0)
    chk("A4.5 SetCameraField(ROT=5, 10->350deg, dur=2) shortest-arc rate=-10deg/s",
        len(state["tweens"]) == 1 and state["tweens"][0][0] == 5
        and abs(state["tweens"][0][2] - exp_rate) < 1e-4, "got=%s exp=%r" % (state["tweens"], exp_rate))

    state["tweens"].clear()
    m.call(0x6f1f4170, [0, mk_farg(1800.0), mk_farg(-1.0)])
    chk("A4.6 SetCameraField(dur=-1.0): |-1|>=0.001 enters tween branch (NOT immediate)",
        len(state["tweens"]) == 1 and state["tweens"][0][1] == -1.0, str(state["tweens"]))

    state["tweens"].clear()
    m.call(0x6f1f4170, [0, mk_farg(1800.0), mk_farg(0.0005)])
    chk("A4.7 SetCameraField(dur=0.0005): |dur|<0.001 immediate write 1800",
        len(state["tweens"]) == 0 and f32u(m.call(0x6f1e19f0, [0])) == 1800.0)

    # AdjustCameraField: immediate angle add + timed float add
    m.call(0x6f1f4170, [2, mk_farg(300.0), mk_farg(0.0)])
    m.call(0x6f1da6c0, [2, mk_farg(10.0), mk_farg(0.0)])
    gf2_adj = f32u(m.call(0x6f1e19f0, [2]))
    chk("A4.8 AdjustCameraField(AOA=2, +10deg, 0) -> 310deg in rad",
        abs(gf2_adj - (310.0 * PI_F32 / 180.0)) < 1e-4, "got=%r" % gf2_adj)

    state["tweens"].clear()
    m.call(0x6f1da6c0, [1, mk_farg(500.0), mk_farg(2.5)])
    chk("A4.9 AdjustCameraField(FARZ=1, +500, dur=2.5) -> tween rate=200/s",
        len(state["tweens"]) == 1 and state["tweens"][0][0] == 1
        and abs(state["tweens"][0][2] - 200.0) < 1e-5, str(state["tweens"]))

    gf99 = f32u(m.call(0x6f1e19f0, [99]))
    chk("A4.10 GetCameraField(99) out-of-range returns 0.0f", gf99 == 0.0, "got=%r" % gf99)

    # --- A5: CCameraSetup 构造/读写/Apply ROLL 时长怪癖/null 门 (10) ---
    cs = m.alloc(0x200)
    state["handle_map"][0x101] = cs
    m.call(0x6f21a190, [], ecx=cs)  # CCameraSetup defaults
    d_vals = [f32u(m.call(0x6f1dae90, [0x101, fid])) for fid in range(8)]
    chk("A5.1 CCameraSetup init defaults == [1650,5000,304,70,0,90,0,100]",
        d_vals == [1650.0, 5000.0, 304.0, 70.0, 0.0, 90.0, 0.0, 100.0], str(d_vals))

    m.call(0x6f1daf20, [0x101, 2, mk_farg(315.0), mk_farg(1.5)])
    cs_aoa = f32u(m.call(0x6f1dae90, [0x101, 2]))
    chk("A5.2 CameraSetupSetField/GetField(AOA=2, 315, 1.5) stores RAW degrees + dur@+0x100",
        cs_aoa == 315.0 and state["stats"][cs + 0x100] == 1.5, "val=%r dur=%r" % (cs_aoa, state["stats"].get(cs + 0x100)))

    # ROLL=4 dur=3.25 vs FOV=3 dur=0.75 -> CameraSetupApply(doPan=0, force=0)
    m.call(0x6f1daf20, [0x101, 3, mk_farg(60.0), mk_farg(0.75)])
    m.call(0x6f1daf20, [0x101, 4, mk_farg(15.0), mk_farg(3.25)])
    chk("A5.3 CameraSetupSetField(ROLL=4, dur=3.25) writes dur@+0x110",
        state["stats"][cs + 0x110] == 3.25 and state["stats"][cs + 0xe0] == 0.75)

    # 独立小机挂接 FUN_6f345760 / 6f344420 / 6f344750 截获 CameraSetupApply* 全实参
    m2 = make_machine()
    m2.add_func_hook(0x6f34f3a0, lambda mm, ab: (0, gameui))
    m2.add_func_hook(0x6f34da20, lambda mm, ab: (0, cam))
    cs2 = m2.alloc(0x200)
    cs2_stats = {}
    m2.add_func_hook(0x6f03adf0, lambda mm, ab: (mm.wf(mm.r32(ab), cs2_stats.get(mm.mu.reg_read(UC_X86_REG_ECX), 0.0)), (1, mm.r32(ab)))[1])
    m2.add_func_hook(0x6f03afb0, lambda mm, ab: (cs2_stats.__setitem__(mm.mu.reg_read(UC_X86_REG_ECX), mm.rf(mm.r32(ab))), (1, 0))[1])
    m2.add_func_hook(0x6f1ced50, lambda mm, ab: (0, cs2 if mm.mu.reg_read(UC_X86_REG_ECX) == 0x202 else 0))
    sf_calls = []
    pan_calls = []
    m2.add_func_hook(0x6f345760, lambda mm, ab: (
        sf_calls.append((mm.r32(ab), mm.rf(ab + 4), mm.rf(ab + 8), mm.r32(ab + 12))), (4, 0))[1])
    m2.add_func_hook(0x6f344420, lambda mm, ab: (
        pan_calls.append(("pan", mm.rf(ab), mm.rf(ab + 4), mm.rf(ab + 8), mm.r32(ab + 12))), (4, 0))[1])
    m2.add_func_hook(0x6f344750, lambda mm, ab: (
        pan_calls.append(("pan_timed", mm.rf(ab), mm.rf(ab + 4), mm.rf(ab + 8), mm.rf(ab + 12), mm.r32(ab + 16))), (5, 0))[1])

    def mk_f2(v):
        p = m2.alloc(4)
        m2.wf(p, v)
        return p

    m2.call(0x6f21a190, [], ecx=cs2)
    m2.call(0x6f1daf20, [0x202, 3, mk_f2(60.0), mk_f2(0.75)])
    m2.call(0x6f1daf20, [0x202, 4, mk_f2(15.0), mk_f2(3.25)])
    m2.call(0x6f1daed0, [0x202, mk_f2(128.0), mk_f2(-256.0), mk_f2(1.25)])

    sf_calls.clear()
    pan_calls.clear()
    m2.call(0x6f1dad30, [0x202, 0, 0])  # CameraSetupApply(doPan=0, force=0)
    by_f = {c[0]: c for c in sf_calls}
    chk("A5.4 CameraSetupApply(0,0) ROLL(4) reads FOV dur +0xe0=0.75 (NOT +0x110=3.25!)",
        len(sf_calls) == 8 and by_f[4][1] == 15.0 and by_f[4][2] == 0.75 and by_f[3][2] == 0.75 and len(pan_calls) == 0,
        "roll_call=%s" % (by_f.get(4),))

    sf_calls.clear()
    pan_calls.clear()
    m2.call(0x6f1dad60, [0x202, 0, mk_f2(4.0)])  # CameraSetupApplyForceDuration(doPan=0, dur=4.0)
    chk("A5.5 CameraSetupApplyForceDuration(0, 4.0) forces all 8 fields dur==4.0",
        len(sf_calls) == 8 and all(c[2] == 4.0 and c[3] == 1 for c in sf_calls))

    sf_calls.clear()
    pan_calls.clear()
    m2.call(0x6f1dadc0, [0x202, mk_f2(250.0)])  # CameraSetupApplyWithZ(z=250)
    chk("A5.6 CameraSetupApplyWithZ(250) pans timed with z=250, dur=dest_dur(1.25)",
        len(pan_calls) == 1 and pan_calls[0] == ("pan_timed", 128.0, -256.0, 1.25, 250.0, 1), str(pan_calls))

    gx = f32u(m2.call(0x6f1dae40, [0x202]))
    gy = f32u(m2.call(0x6f1dae70, [0x202]))
    chk("A5.7 CameraSetupSetDestPosition(128,-256,1.25) -> GetDestX/Y & dur@+0x130",
        gx == 128.0 and gy == -256.0 and cs2_stats[cs2 + 0x130] == 1.25)

    # Null handle gates on CameraSetup (0)
    sf_calls.clear()
    pan_calls.clear()
    m2.call(0x6f1dad30, [0, 1, 1])
    m2.call(0x6f1daf20, [0, 0, mk_f2(999.0), mk_f2(1.0)])
    m2.call(0x6f1daed0, [0, mk_f2(1.0), mk_f2(2.0), mk_f2(3.0)])
    chk("A5.8 CameraSetupApply/SetField/SetDestPosition(null=0) silent no-op",
        len(sf_calls) == 0 and len(pan_calls) == 0)
    chk("A5.9 CameraSetupGetDestPositionX/Y(null=0) return 0.0f",
        f32u(m2.call(0x6f1dae40, [0])) == 0.0 and f32u(m2.call(0x6f1dae70, [0])) == 0.0)
    chk("A5.10 CameraSetupGetField(null=0, 0) returns 0.0f",
        f32u(m2.call(0x6f1dae90, [0, 0])) == 0.0)

    # --- A6: StopCamera / ResetToGameCamera / Eye&Target Pos / Controller null gate (4) ---
    state["cancels"].clear()
    state["reset_pan_cancel"] = 0
    m.call(0x6f1f81d0, [])  # StopCamera
    chk("A6.1 StopCamera cancels pan + all 10 fields (0..9)",
        state["reset_pan_cancel"] == 1 and sorted(state["cancels"]) == list(range(10)), str(state["cancels"]))

    m.w32(cam + 0x20, 3)
    m.w32(cam + 0x24, 2)
    m.w32(cam + 0x1e4, 1)
    m.w32(cam + 0x31c, 1)
    m.w32(cam + 0x1cc, 1)
    m.call(0x6f1f3110, [mk_farg(0.0)])  # ResetToGameCamera(0.0)
    chk("A6.2 ResetToGameCamera(0) clears noise/zoom/preset & restores defaults (1650/5000/304d/70d/0/90d/0)",
        m.r32(cam + 0x20) == 0 and m.r32(cam + 0x24) == 0
        and m.r32(cam + 0x1e4) == 0 and m.r32(cam + 0x31c) == 0 and m.r32(cam + 0x1cc) == 0
        and f32u(m.call(0x6f1e19f0, [0])) == 1650.0
        and f32u(m.call(0x6f1e19f0, [1])) == 5000.0
        and abs(f32u(m.call(0x6f1e19f0, [2])) - exp_304_rad) < 1e-5
        and abs(f32u(m.call(0x6f1e19f0, [3])) - f32(70.0 * PI_F32 / 180.0)) < 1e-4
        and f32u(m.call(0x6f1e19f0, [4])) == 0.0
        and abs(f32u(m.call(0x6f1e19f0, [5])) - PI_F32 / 2.0) < 1e-5
        and f32u(m.call(0x6f1e19f0, [6])) == 0.0)

    ex = f32u(m.call(0x6f1e1930, []))
    ey = f32u(m.call(0x6f1e1970, []))
    ez = f32u(m.call(0x6f1e19b0, []))
    tx = f32u(m.call(0x6f1e1ae0, []))
    ty = f32u(m.call(0x6f1e1b20, []))
    tz = f32u(m.call(0x6f1e1b60, []))
    chk("A6.3 GetCameraEye/TargetPositionX..Z read transform slot 7 & slot 8",
        (ex, ey, ez) == (111.0, 222.0, 333.0) and (tx, ty, tz) == (444.0, 555.0, 666.0))

    m.w32(cam + 0x48, 1)
    m.w32(cam + 0x4c, 1)
    m.call(0x6f1f42f0, [0, mk_farg(10.0), mk_farg(20.0), 1])  # SetCameraTargetController(null_unit) -> silent no-op!
    chk("A6.4 SetCameraTargetController(null_unit) silent no-op (preserves +0x48/+0x4c)",
        m.r32(cam + 0x48) == 1 and m.r32(cam + 0x4c) == 1)

    m.call(0x6f345e70, [0, 0, 0, 0, 0], ecx=cam)  # Reset/Pan direct clear
    chk("A6.5 FUN_6f345e70(null_unit) clears +0x44/+0x48/+0x4c",
        m.r32(cam + 0x44) == 0 and m.r32(cam + 0x48) == 0 and m.r32(cam + 0x4c) == 0)


def py_bresenham_spans(r):
    """独立纯 Python 参考模型：镜像 FUN_6f2331d0 + FUN_6f231ea0。"""
    x, y = 0, r
    d = 3 - 2 * r
    dE, dSE = 6, 10 - 4 * r
    octant = []
    while x <= y:
        if d >= 0:
            d += dSE
            dSE += 8
            octant.append(x)
            y -= 1
        else:
            d += dE
            dSE += 4
        dE += 4
        x += 1
    spans = [[0, 0] for _ in range(2 * r + 1)]
    spans[r] = [-r, r]
    top, bot = r - 1, r + 1
    cur_v = 1
    dx_hi = r
    dx_lo = -r
    for i, w in enumerate(octant):
        spans[i] = [-w, w]
        spans[2 * r - i] = [-w, w]
        if cur_v <= w:
            cnt = w - cur_v + 1
            cur_v += cnt
            for _ in range(cnt):
                spans[top] = [dx_lo, dx_hi]
                spans[bot] = [dx_lo, dx_hi]
                top -= 1
                bot += 1
        dx_lo += 1
        dx_hi -= 1
    return spans


def run_fog_suite(chk, emit):
    emit("")
    emit("[B] 战争迷雾与可见性 Fog/Visibility 真字节向量（uc_emu32）")
    m = make_machine()

    W, H, SHIFT = 64, 64, 6
    STRIDE = 1 << SHIFT  # 64
    NCELLS = H * STRIDE
    host = m.alloc(0x100)
    fog = m.alloc(0x100)
    masked_buf = m.alloc(NCELLS * 2 + 0x40)
    vis_buf = m.alloc(NCELLS * 2 + 0x40)
    noise_buf = m.alloc(NCELLS * 2 + 0x40)
    gameui = m.alloc(0x400)
    world_frame = m.alloc(0x400)
    z_fog_obj = m.alloc(0x100)
    m.w32(0x6fbe4238, host)
    m.w32(host + 0x34, fog)
    m.w32(gameui + 0x3bc, world_frame)
    m.w32(world_frame + 0x334, z_fog_obj)

    m.w32(fog + 0x10, 1)  # FogMaskEnable = 1
    m.w32(fog + 0x14, 1)  # FogEnable = 1
    m.w32(fog + 0x24, 0)
    m.w32(fog + 0x2c, masked_buf)
    m.w32(fog + 0x30, vis_buf)
    m.w32(fog + 0x34, noise_buf)
    m.w32(fog + 0x3c, 1)
    m.wf(fog + 0x44, -4096.0)        # origin Y
    m.wf(fog + 0x48, -4096.0)        # origin X
    m.w32(fog + 0x60, W)
    m.w32(fog + 0x64, STRIDE)
    m.w32(fog + 0x68, SHIFT)
    m.w32(fog + 0x6c, H)
    m.wf(fog + 0x70, 1.0 / 128.0)    # inv cell X
    m.wf(fog + 0x74, 1.0 / 128.0)    # inv cell Y

    # 玩家槽对象表
    players = {}
    for slot in range(16):
        p = m.alloc(0x300)
        m.mu.mem_write(p + 0x30, bytes([slot]))
        m.mu.mem_write(p + 0x2e0, struct.pack("<H", (1 << slot) | (0x0003 if slot == 0 else 0)))
        players[slot] = p

    fstate = {
        "players_by_h": {0x300 + s: players[s] for s in range(16)},
        "locs_by_h": {},
        "rects_by_h": {},
        "fgms_by_h": {},
        "zfog_calls": [],
        "rend_fog": [],
        "fgm_apply_log": [],
    }

    m.add_func_hook(0x6f34f3a0, lambda mm, ab: (0, gameui))
    m.add_func_hook(0x6f1c3330, lambda mm, ab: (1, players[mm.r32(ab) & 0xf]))
    m.add_func_hook(0x6f1d03d0, lambda mm, ab: (0, fstate["players_by_h"].get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6f1d0010, lambda mm, ab: (0, fstate["locs_by_h"].get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6f1d0790, lambda mm, ab: (0, fstate["rects_by_h"].get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6f1cf610, lambda mm, ab: (0, fstate["fgms_by_h"].get(mm.mu.reg_read(UC_X86_REG_ECX), 0)))
    m.add_func_hook(0x6f02f150, lambda mm, ab: (0, mm.mu.reg_read(UC_X86_REG_ECX)))
    m.add_func_hook(0x6f36ffb0, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6f76f4a0, lambda mm, ab: (fstate["rend_fog"].append(mm.mu.reg_read(UC_X86_REG_ECX)), (0, 0))[1])
    m.add_func_hook(0x6f770730, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6f770710, lambda mm, ab: (3, 0))
    m.add_func_hook(0x6f18ed90, lambda mm, ab: (fstate["zfog_calls"].append(("int", mm.mu.reg_read(UC_X86_REG_EDX), mm.r32(ab))), (1, 0))[1])
    m.add_func_hook(0x6f18ed50, lambda mm, ab: (fstate["zfog_calls"].append(("f32", mm.mu.reg_read(UC_X86_REG_EDX), mm.rf(ab))), (1, 0))[1])
    m.add_func_hook(0x6f18ebc0, lambda mm, ab: (fstate["zfog_calls"].append(("col", mm.mu.reg_read(UC_X86_REG_EDX), mm.r32(mm.r32(ab)))), (1, 0))[1])

    def reset_grid(masked_val=0xffff, vis_val=0x0000):
        m.mu.mem_write(masked_buf, struct.pack("<H", masked_val) * NCELLS)
        m.mu.mem_write(vis_buf, struct.pack("<H", vis_val) * NCELLS)

    def read_planes():
        mb = struct.unpack("<%dH" % NCELLS, bytes(m.mu.mem_read(masked_buf, NCELLS * 2)))
        vb = struct.unpack("<%dH" % NCELLS, bytes(m.mu.mem_read(vis_buf, NCELLS * 2)))
        return mb, vb

    def mk_f(v):
        p = m.alloc(4)
        m.wf(p, v)
        return p

    # --- B1: FUN_6f1ce680 世界→格网坐标换算与四向钳位 (5) ---
    gx_p, gy_p = m.alloc(4), m.alloc(4)
    for idx, (wx, wy, ex, ey) in enumerate([
        (-4096.0, -4096.0, 0, 0),
        (0.0, 0.0, 32, 32),
        (127.9, -128.1, 32, 30),
        (-99999.0, -99999.0, 0, 0),
        (99999.0, 99999.0, 63, 63),
    ], 1):
        m.call(0x6f1ce680, [mk_f(wx), mk_f(wy), gx_p, gy_p], ecx=fog)
        gx, gy = m.r32(gx_p), m.r32(gy_p)
        chk("B1.%d FUN_6f1ce680(%r,%r) -> (%d,%d)" % (idx, wx, wy, ex, ey), (gx, gy) == (ex, ey), "got=(%d,%d)" % (gx, gy))

    # --- B2: FUN_6f1f5180 矩形写核（三态 + 半开区间 + 玩家位隔离 + SSE2 宽路 + 钳位）(6) ---
    reset_grid(0xffff, 0x0000)
    m.call(0x6f1f5180, [4, 0x0001, 2, 3, 5, 6], ecx=fog)  # VISIBLE on [2,5) x [3,6)
    mb, vb = read_planes()
    vis_cells = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1)}
    unmask_cells = {(c, r) for r in range(H) for c in range(W) if not (mb[r * STRIDE + c] & 1)}
    exp_rect = {(c, r) for r in range(3, 6) for c in range(2, 5)}
    chk("B2.1 FUN_6f1f5180(VIS=4, [2,5)x[3,6)) half-open 9 cells exact", vis_cells == exp_rect and unmask_cells == exp_rect, "n=%d" % len(vis_cells))

    m.call(0x6f1f5180, [2, 0x0001, 3, 4, 5, 6], ecx=fog)  # FOGGED on [3,5) x [4,6)
    mb, vb = read_planes()
    vis2 = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1)}
    unmask2 = {(c, r) for r in range(H) for c in range(W) if not (mb[r * STRIDE + c] & 1)}
    exp_fog = {(c, r) for r in range(4, 6) for c in range(3, 5)}
    chk("B2.2 FUN_6f1f5180(FOG=2, [3,5)x[4,6)) clears vis & keeps unmasked", vis2 == (exp_rect - exp_fog) and unmask2 == exp_rect)

    m.call(0x6f1f5180, [1, 0x0001, 2, 3, 4, 5], ecx=fog)  # MASKED on [2,4) x [3,5)
    mb, vb = read_planes()
    remask = {(c, r) for r in range(3, 5) for c in range(2, 4)}
    chk("B2.3 FUN_6f1f5180(MASK=1, [2,4)x[3,5)) re-masks & clears vis",
        all((mb[r * STRIDE + c] & 1) and not (vb[r * STRIDE + c] & 1) for c, r in remask))

    m.call(0x6f1f5180, [4, 0x0004, 10, 10, 12, 12], ecx=fog)  # player 2 isolated
    mb2, vb2 = read_planes()
    p0_same = all((mb2[i] & 1) == (mb[i] & 1) and (vb2[i] & 1) == (vb[i] & 1) for i in range(NCELLS))
    p2_cells = {(c, r) for r in range(H) for c in range(W) if (vb2[r * STRIDE + c] & 4)}
    chk("B2.4 Multi-player bitmask isolation (p2 does not clobber p0)", p0_same and p2_cells == {(10, 10), (11, 10), (10, 11), (11, 11)})

    reset_grid(0xffff, 0x0000)
    m.call(0x6f1f5180, [4, 0x0002, 4, 10, 24, 12], ecx=fog)  # width=20 >= 16 -> SSE2 fast path
    mb, vb = read_planes()
    sse_cells = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 2)}
    chk("B2.5 FUN_6f1f5180 SSE2 wide path (width=20) == exact 40 cells",
        sse_cells == {(c, r) for r in range(10, 12) for c in range(4, 24)}, "n=%d" % len(sse_cells))

    reset_grid(0xffff, 0x0000)
    m.call(0x6f1f5180, [4, 0x0001, -10, -10, 100, 100], ecx=fog)  # clamps x1/y1 to W-1/H-1=63 -> [0,63)x[0,63)
    mb, vb = read_planes()
    oob_cnt = sum(1 for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1))
    chk("B2.6 FUN_6f1f5180 OOB (-10,-10,100,100) clamps to [0,63)x[0,63) (3969 cells)",
        oob_cnt == 63 * 63 and not (vb[63 * STRIDE + 0] & 1) and not (vb[0 * STRIDE + 63] & 1), "cnt=%d" % oob_cnt)

    # --- B3: FUN_6f1f4dd0 圆域写核 R=0,1,2,3,5 + 边界裁切 (6) ---
    def run_circle(cx, cy, rad_world, mode=4, mask=1):
        reset_grid(0xffff, 0x0000)
        vec = m.alloc(12)
        m.wf(vec, -4096.0 + cx * 128.0 + 1.0)
        m.wf(vec + 4, -4096.0 + cy * 128.0 + 1.0)
        m.wf(vec + 8, 0.0)
        m.call(0x6f1f4dd0, [mode, mask, vec, mk_f(rad_world)], ecx=fog)
        return read_planes()

    _, vb = run_circle(32, 32, 64.0)  # R = trunc(64/128) = 0
    c0 = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1)}
    chk("B3.1 FUN_6f1f4dd0 R=0 (r=64) writes 0 cells", len(c0) == 0, "n=%d" % len(c0))

    _, vb = run_circle(32, 32, 128.0)  # R = 1 -> FUN_6f1f5180(31,31,33,33) = 2x2 HALF-OPEN!
    c1 = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1)}
    chk("B3.2 FUN_6f1f4dd0 R=1 writes 2x2 half-open [cx-1,cx+1)x[cy-1,cy+1) (4 cells, corrects E-0259 '3x3')",
        c1 == {(31, 31), (32, 31), (31, 32), (32, 32)}, "got=%s" % sorted(c1))

    _, vb = run_circle(32, 32, 256.0)  # R = 2 -> 2x2 + 4 arms (cx+-2,cy), (cx,cy+-2)
    c2 = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1)}
    exp_c2 = {(31, 31), (32, 31), (31, 32), (32, 32), (30, 32), (34, 32), (32, 30), (32, 34)}
    chk("B3.3 FUN_6f1f4dd0 R=2 writes 2x2 + 4 arms = 8 cells exact", c2 == exp_c2, "got=%s" % sorted(c2))

    # R = 3 (Bresenham span path)
    _, vb = run_circle(32, 32, 384.0)
    c3 = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1)}
    sp3 = py_bresenham_spans(3)
    # 注意 FUN_6f1f4dd0 循环 y in [cy-R, min(cy+R, H)) (2R 行，不含 cy+R！)，行内 FUN_6f233570 闭区间 [x0, x1]
    exp_c3 = set()
    for dy_i in range(0, 2 * 3):
        yy = 32 - 3 + dy_i
        dx0, dx1 = sp3[dy_i]
        for xx in range(max(0, 32 + dx0), min(W - 1, 32 + dx1) + 1):
            exp_c3.add((xx, yy))
    chk("B3.4 FUN_6f1f4dd0 R=3 matches Bresenham span model (2R rows x inclusive [x0,x1])",
        c3 == exp_c3, "got_n=%d exp_n=%d" % (len(c3), len(exp_c3)))

    # R = 5 MASKED(1) & FOGGED(2)
    reset_grid(0x0000, 0xffff)
    vec = m.alloc(12)
    m.wf(vec, -4096.0 + 32 * 128.0 + 1.0)
    m.wf(vec + 4, -4096.0 + 32 * 128.0 + 1.0)
    m.wf(vec + 8, 0.0)
    m.call(0x6f1f4dd0, [1, 0x0001, vec, mk_f(640.0)], ecx=fog)  # R=5 MASKED
    mb5, vb5 = read_planes()
    sp5 = py_bresenham_spans(5)
    exp_c5 = {(xx, 32 - 5 + i) for i in range(10) for xx in range(32 + sp5[i][0], 32 + sp5[i][1] + 1)}
    got_m5 = {(c, r) for r in range(H) for c in range(W) if (mb5[r * STRIDE + c] & 1)}
    got_v5_clr = {(c, r) for r in range(H) for c in range(W) if not (vb5[r * STRIDE + c] & 1)}
    chk("B3.5 FUN_6f1f4dd0 R=5 MASKED=1 exact match (%d cells)" % len(exp_c5), got_m5 == exp_c5 and got_v5_clr == exp_c5)

    # Boundary clip at (1,1) with R=4
    _, vb = run_circle(1, 1, 512.0)
    cb = {(c, r) for r in range(H) for c in range(W) if (vb[r * STRIDE + c] & 1)}
    sp4 = py_bresenham_spans(4)
    exp_cb = set()
    for yy in range(0, 1 + 4):
        idx_s = yy - (1 - 4)
        dx0, dx1 = sp4[idx_s]
        for xx in range(max(0, 1 + dx0), min(W - 1, 1 + dx1) + 1):
            exp_cb.add((xx, yy))
    chk("B3.6 FUN_6f1f4dd0 corner clip (1,1) R=4 exact (%d cells)" % len(exp_cb), cb == exp_cb)

    # --- B4: 三态查询真值表 + JASS 原语回读 + 槽 12..15 哨兵 (6) ---
    expected_mat = [
        (0, 0, [4, 4, 4]),
        (1, 0, [4, 4, 1]),
        (0, 1, [4, 2, 2]),
        (1, 1, [4, 2, 1]),
    ]
    mat_ok = True
    for mask_en, fog_en, exp_row in expected_mat:
        m.w32(fog + 0x10, mask_en)
        m.w32(fog + 0x14, fog_en)
        # (vis_word, masked_word, pmask): vis=(1,0), fog=(0,0), masked=(0,1)
        got_row = [
            m.call(0x6f1c3010, [0x0001, 0x0000, 0x0001], ecx=fog),
            m.call(0x6f1c3010, [0x0000, 0x0000, 0x0001], ecx=fog),
            m.call(0x6f1c3010, [0x0000, 0x0001, 0x0001], ecx=fog),
        ]
        if got_row != exp_row:
            mat_ok = False
    m.w32(fog + 0x10, 1)
    m.w32(fog + 0x14, 1)
    chk("B4.1 FUN_6f1c3010 full 4x3 (FogMaskEnable x FogEnable x 3-state) matrix exact", mat_ok)

    # JASS SetFogStateRect -> IsVisibleToPlayer / IsFoggedToPlayer / IsMaskedToPlayer roundtrip
    reset_grid(0xffff, 0x0000)
    rect_obj = m.alloc(0x40)
    # CRect: +0x24=min_y, +0x28=min_x, +0x2c=max_y, +0x30=max_x
    m.wf(rect_obj + 0x24, 0.0)
    m.wf(rect_obj + 0x28, 0.0)
    m.wf(rect_obj + 0x2c, 512.0)
    m.wf(rect_obj + 0x30, 512.0)
    fstate["rects_by_h"][0x401] = rect_obj
    m.call(0x6f1f55a0, [0x300, 4, 0x401, 0])  # SetFogStateRect(p0, VIS=4, rect, shared=0)
    v_in = m.call(0x6f1e8f50, [mk_f(128.0), mk_f(128.0), 0x300])  # IsVisibleToPlayer
    f_in = m.call(0x6f1e7a10, [mk_f(128.0), mk_f(128.0), 0x300])  # IsFoggedToPlayer
    k_in = m.call(0x6f1e7ef0, [mk_f(128.0), mk_f(128.0), 0x300])  # IsMaskedToPlayer
    chk("B4.2 SetFogStateRect(VIS) -> IsVisible==1, IsFogged==0, IsMasked==0", (v_in, f_in, k_in) == (1, 0, 0))

    m.call(0x6f1f55a0, [0x300, 2, 0x401, 0])  # FOGGED
    v_f = m.call(0x6f1e8f50, [mk_f(128.0), mk_f(128.0), 0x300])
    f_f = m.call(0x6f1e7a10, [mk_f(128.0), mk_f(128.0), 0x300])
    k_f = m.call(0x6f1e7ef0, [mk_f(128.0), mk_f(128.0), 0x300])
    chk("B4.3 SetFogStateRect(FOG) -> IsVisible==0, IsFogged==1, IsMasked==0", (v_f, f_f, k_f) == (0, 1, 0))

    # Location 查询三件套 (at unrevealed (-1000, -1000) -> MASKED)
    loc_obj = m.alloc(0x40)
    m.wf(loc_obj + 0x24, -1000.0)
    m.wf(loc_obj + 0x28, -1000.0)
    fstate["locs_by_h"][0x501] = loc_obj
    lv = m.call(0x6f1e7de0, [0x501, 0x300])  # IsLocationVisibleToPlayer
    lf = m.call(0x6f1e7d20, [0x501, 0x300])  # IsLocationFoggedToPlayer
    lm = m.call(0x6f1e7da0, [0x501, 0x300])  # IsLocationMaskedToPlayer
    chk("B4.4 IsLocation{Visible,Fogged,Masked}ToPlayer on masked cell == (0,0,1)", (lv, lf, lm) == (0, 0, 1))

    # 共享视野掩码 FUN_6f2321d0：slot=0 shared=0 -> 0x0001; shared=1 -> player[0]+0x2e0 = 0x0003
    pm0 = m.call(0x6f2321d0, [0, 0])
    pm1 = m.call(0x6f2321d0, [0, 1])
    chk("B4.5 FUN_6f2321d0(slot=0, shared=0/1) == (0x0001, 0x0003)", (pm0, pm1) == (0x0001, 0x0003), "%x/%x" % (pm0, pm1))

    # 槽 12..15 恒可见哨兵（vis_word | 0xf000）
    v_p12 = m.call(0x6f1e8f50, [mk_f(-1000.0), mk_f(-1000.0), 0x300 + 12])
    chk("B4.6 Neutral slot 12 (0xf000 sentinel) always IsVisibleToPlayer==1", v_p12 == 1)

    # --- B5: CFogModifier 位域/启停 + FogEnable/FogMaskEnable + SetTerrainFogEx + null 门 (7) ---
    fgm = m.alloc(0x80)
    # 建一个最简虚槽表用于 fgm+0x28（半径 FloatStat）与截获 FUN_6f234420
    rad_vt = m.alloc(0x10)
    rad_setter = m.alloc(0x10)
    # 放 `ret 8`（c2 08 00）并钩住以读出写入的 radius
    m.mu.mem_write(rad_setter, b"\xc2\x08\x00")
    m.w32(rad_vt, rad_setter)
    m.w32(fgm + 0x28, rad_vt)
    m.add_func_hook(0x6f234420, lambda mm, ab: (fstate["fgm_apply_log"].append((mm.r32(ab), mm.r32(ab + 4))), (2, 0))[1])

    # FUN_6f21aa60 Rect modifier init: (mask=1, state=4, &rect4, shared=1, afterUnits=1, active=0)
    m.call(0x6f21aa60, [0x0001, 4, rect_obj + 0x24, 1, 1, 0], ecx=fgm)
    chk("B5.1 CFogModifier::InitRect sets flags=4|0x08|0x80|0x100=0x18c (ACTIVE=0) & copies rect[4]",
        m.r32(fgm + 0x20) == 0x18c and m.r32(fgm + 0x24) == 1
        and m.rf(fgm + 0x30) == 0.0 and m.rf(fgm + 0x3c) == 512.0
        and len(fstate["fgm_apply_log"]) == 1 and fstate["fgm_apply_log"][0] == (fgm, 0xffff),
        "flags=0x%x" % m.r32(fgm + 0x20))

    # FogModifierStart / FogModifierStop
    fstate["fgms_by_h"][0x601] = fgm
    m.call(0x6f1e0bc0, [0x601])  # Start -> |= 0x40
    fl_on = m.r32(fgm + 0x20)
    m.call(0x6f1e0be0, [0x601])  # Stop -> &= ~0x40
    fl_off = m.r32(fgm + 0x20)
    chk("B5.2 FogModifierStart/Stop toggles +0x20 bit 0x40 (0x18c -> 0x1cc -> 0x18c)",
        fl_on == 0x1cc and fl_off == 0x18c, "0x%x/0x%x" % (fl_on, fl_off))

    # FUN_6f21a9a0 Radius modifier init: (mask=2, state=2, &vec3, &rad, shared=0, afterUnits=1, active=0)
    fgm2 = m.alloc(0x80)
    m.w32(fgm2 + 0x28, rad_vt)
    pt3 = m.alloc(12)
    m.wf(pt3, 50.0)
    m.wf(pt3 + 4, 75.0)
    m.wf(pt3 + 8, 0.0)
    m.call(0x6f21a9a0, [0x0002, 2, pt3, mk_f(512.0), 0, 1, 0], ecx=fgm2)
    chk("B5.3 CFogModifier::InitRadius sets flags=2|0x10|0x100=0x112 & center=(50,75,0)",
        m.r32(fgm2 + 0x20) == 0x112 and m.r32(fgm2 + 0x24) == 2
        and m.rf(fgm2 + 0x40) == 50.0 and m.rf(fgm2 + 0x44) == 75.0, "flags=0x%x" % m.r32(fgm2 + 0x20))

    # FogEnable(0) 清 +0x30 且写 +0x14=0；FogMaskEnable(0) 写 +0x10=0 且不清 +0x2c
    reset_grid(0x5555, 0xaaaa)
    m.call(0x6f1e0b70, [0])  # FogEnable(false)
    mb_e, vb_e = read_planes()
    chk("B5.4 FogEnable(0) sets +0x14=0 & zeros vis plane (+0x30) leaving masked intact",
        m.r32(fog + 0x14) == 0 and all(v == 0 for v in vb_e) and all(v == 0x5555 for v in mb_e))

    m.call(0x6f1e0ba0, [0])  # FogMaskEnable(false) -> passes clear=0
    mb_m, _ = read_planes()
    chk("B5.5 FogMaskEnable(0) sets +0x10=0 & preserves masked plane (+0x2c, clear=0)",
        m.r32(fog + 0x10) == 0 and all(v == 0x5555 for v in mb_m))
    m.w32(fog + 0x10, 1)
    m.w32(fog + 0x14, 1)

    # SetTerrainFogEx ARGB color packing + 5 slot writes
    fstate["zfog_calls"].clear()
    m.call(0x6f1f6bb0, [0, mk_f(1000.0), mk_f(5000.0), mk_f(0.5), mk_f(1.0), mk_f(0.5), mk_f(0.0)])
    # r=255=0xff, g=trunc(0.5*255)=127=0x7f, b=0 -> 0xff_ff_7f_00
    chk("B5.6 SetTerrainFogEx packs ARGB=0xffff7f00 & writes slots 1,3,4,2,0",
        fstate["zfog_calls"] == [
            ("int", 1, 0),
            ("f32", 3, 1000.0),
            ("f32", 4, 5000.0),
            ("f32", 2, 0.5),
            ("col", 0, 0xffff7f00),
        ], str(fstate["zfog_calls"]))

    # Null 句柄门群测（6 个入口全安全返 0 / 无副作用）
    r_cm = m.call(0x6f1ddcf0, [0, 4, mk_f(0.0), mk_f(0.0), mk_f(128.0), 0, 0])  # CreateFogModifierRadius(null player)
    m.call(0x6f1df600, [0])  # DestroyFogModifier(0)
    m.call(0x6f1e0bc0, [0])  # FogModifierStart(0)
    m.call(0x6f1e0be0, [0])  # FogModifierStop(0)
    r_if = m.call(0x6f1e7a10, [mk_f(0.0), mk_f(0.0), 0])  # IsFoggedToPlayer(0,0,null)
    r_lv = m.call(0x6f1e7de0, [0, 0x300])  # IsLocationVisibleToPlayer(null loc, p0)
    chk("B5.7 Fog null handle gates (Create/Destroy/Start/Stop/IsFogged/IsLocVis) return 0 / no-op",
        (r_cm, r_if, r_lv) == (0, 0, 0))


def main():
    lines = []
    emit = lines.append
    n_pass = 0
    n_fail = 0

    def chk(label, cond, detail=""):
        nonlocal n_pass, n_fail
        if cond:
            n_pass += 1
            emit("  [PASS] %s%s" % (label, (" — " + detail) if detail else ""))
        else:
            n_fail += 1
            emit("  [FAIL] %s%s" % (label, (" — " + detail) if detail else ""))

    game_sha = hashlib.sha256(open(GAME_PATH, "rb").read()).hexdigest()
    emit("E-0323 真字节执行对拍摘要（uc_emu32：镜头 Camera ＋ 战争迷雾/可见性 Fog/Visibility）")
    emit("=" * 78)
    emit("[Identity]")
    emit("  Game.dll       : %s" % GAME_DLL_REL)
    emit("  Game.dll sha256: %s" % game_sha)
    chk("Game.dll sha256 matches 1.27.0.52240 baseline", game_sha == EXPECTED_GAME_SHA256)

    run_camera_suite(chk, emit)
    run_fog_suite(chk, emit)

    emit("")
    emit("[Summary] PASS=%d FAIL=%d" % (n_pass, n_fail))
    out_text = "\n".join(lines) + "\n"
    out_bytes = out_text.encode("utf-8")
    out_sha = hashlib.sha256(out_bytes).hexdigest()

    if "--write" in sys.argv:
        if n_fail != 0:
            print(out_text)
            print("ABORT --write: FAIL=%d" % n_fail)
            return 1
        with open(os.path.join(ROOT, SUMMARY_REL), "wb") as f:
            f.write(out_bytes)
        print("WROTE %s (%d B, sha256=%s, PASS=%d FAIL=%d)" % (SUMMARY_REL, len(out_bytes), out_sha, n_pass, n_fail))
        return 0
    if "--check" in sys.argv:
        disk = open(os.path.join(ROOT, SUMMARY_REL), "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        ok = (disk == out_bytes) and (n_fail == 0)
        print("CHECK %s: %s (sha256=%s, PASS=%d FAIL=%d)" % (
            SUMMARY_REL, "OK" if ok else "MISMATCH", disk_sha, n_pass, n_fail))
        return 0 if ok else 1

    print(out_text)
    print("SHA256=%s" % out_sha)
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
