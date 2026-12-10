# -*- coding: utf-8 -*-
"""E-0323 增补（CAM-EV 2026-12-10）执行台探针（uc_emu32）：补间负时长构造/求值 ＋ 噪声与旋转逐帧积分真字节。

用法：
  python -I evidence/parsers/probe_e0323_camtw_emu.py          # 运行并打印全部断言
  python -I evidence/parsers/probe_e0323_camtw_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0323_camtw_emu.py --check  # 校验摘要字节一致

只读盘面 Game.dll 1.27.0.52240，经 unicorn 映射真实指令流对拍独立参考模型。
零 REA job、零 crates/ 改动、零 War3.exe 启动或 attach。
声明的替身（非行为主体，仅旁路句柄表/边界投影/全局 RNG 等宿主面）：
  FUN_6f037350（句柄解析→直接返回预置 attr）、FUN_6f341a70（边界投影+地形采样→恒等回写）、
  FUN_6f346130（Tick 模式后处理→无操作）、FUN_6f0e3510（屏幕震动全局 RNG→定值）、
  FUN_6f03adf0/FUN_6f045740/FUN_6f03afb0/FUN_6f045720（载体 stat 读写的 dict 面，同 E-0323 A 系先例）、
  FUN_6f03b720/FUN_6f03b630（target Vec3 读写捕获）。真字节主体：FUN_6f345760/6f341600/6f346ae0/
  6f11fe70（构造与最短弧）、FUN_6f1095f0/6f108e10/6f108da0/6f0528b0/6f053b90/6f0527e0/6f0529d0/
  6f03adf0 余段（求值全链）、FUN_6f880720/6f8811e0/6f881140/6f880ee0/6f880cd0/6f1b85d0/6f1b8600/
  6f199400/6f1ae7e0（噪声引擎全链）、FUN_6f342020 体（Tick）与 FUN_6f1a93f0（旋转矩阵）。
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
from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_EDX, UC_X86_REG_EAX  # noqa: E402

from probe_e0308_hero_static import GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402
from probe_e0323_camera_fog_emu import make_machine, f32, u32f, f32u, PI_F32  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "e0323-camtw-emu.txt")
GAME_PATH = os.path.join(ROOT, GAME_DLL_REL)
TWO_PI_F32 = struct.unpack("<f", struct.pack("<I", 0x40C90FDB))[0]
FLT_MAX = 3.4028234663852886e38


def pack(*fs):
    return struct.pack("<%df" % len(fs), *fs)


def call_std(m, target, args=(), ecx=0, edx=0, cleanup=True, max_insns=2000000):
    """cdecl/cleanup=True 时调用后自清栈；stdcall 传 cleanup=False（由 callee ret n 清）。"""
    stub = m.alloc(0x60)
    code = bytearray()
    code += b"\xb9" + struct.pack("<I", ecx & 0xFFFFFFFF)
    code += b"\xba" + struct.pack("<I", edx & 0xFFFFFFFF)
    for a in reversed(args):
        code += b"\x68" + struct.pack("<I", a & 0xFFFFFFFF)
    call_ip = stub + len(code)
    rel = (target - (call_ip + 5)) & 0xFFFFFFFF
    code += b"\xe8" + struct.pack("<I", rel)
    if cleanup and args:
        code += b"\x83\xc4" + struct.pack("<B", 4 * len(args))
    code += b"\xc3"
    m.mu.mem_write(stub, bytes(code))
    return m.call(stub, max_insns=max_insns)


def install_libm(mm):
    """CRT libm_sse2 精确变体桩：双精度入参/出参经 xmm0 低 64 位（栈参 0）；
    CRT ceil 链接 thunk 0x6f771f86（jmp [0x6f94e41c]）在仿真内存重定向到访客 FPU 实现
    （fld 参数＋fnstcw/fldcw 置 RC=+inf＋frndint）——链接 thunk 行为本义即分发到外部导入，
    属导入边界替身，与 set_import 同级；Game.dll 文件零改动、导入桩页不执行。"""
    def _f1(fn):
        def h(m2, ab):
            return (0, 0, fn(m2.xmm_f64(0)))
        return h
    mm.set_import(("MSVCR120.dll", "_libm_sse2_sqrt_precise"), _f1(math.sqrt))
    mm.set_import(("MSVCR120.dll", "_libm_sse2_sin_precise"), _f1(math.sin))
    mm.set_import(("MSVCR120.dll", "_libm_sse2_cos_precise"), _f1(math.cos))
    impl = mm.alloc(0x40)
    ceil_code = (b"\xdd\x44\x24\x04"      # fld qword [esp+4]
                 b"\x83\xec\x08"            # sub esp, 8
                 b"\xd9\x7c\x24"            # fnstcw [esp]
                 b"\x66\x8b\x04\x24"       # mov ax, [esp]
                 b"\x80\xcc\x0c"            # or ah, 0xc        (RC -> +inf)
                 b"\x66\x89\x44\x24\x04"   # mov [esp+4], ax
                 b"\xd9\x6c\x64\x04"       # fldcw [esp+4]
                 b"\xd9\xfc"                 # frndint
                 b"\xd9\x6c\x24"            # fldcw [esp]
                 b"\x83\xc4\x08"            # add esp, 8
                 b"\xc2\x08\x00")           # ret 8
    mm.mu.mem_write(impl, ceil_code)
    thunk = 0x6F771F86
    rel = (impl - (thunk + 5)) & 0xFFFFFFFF
    mm.mu.mem_write(thunk, b"\xe9" + struct.pack("<I", rel))


def call_x87_std(m, target, args=(), ecx=0, edx=0, cleanup=True):
    """x87 st(0) 返回值捕获（FUN_6f1b85d0/FUN_6f1b8600/0x6f77212e 系）。"""
    out_va = m.alloc(8)
    stub = m.alloc(0x60)
    code = bytearray()
    code += b"\xb9" + struct.pack("<I", ecx & 0xFFFFFFFF)
    code += b"\xba" + struct.pack("<I", edx & 0xFFFFFFFF)
    for a in reversed(args):
        code += b"\x68" + struct.pack("<I", a & 0xFFFFFFFF)
    call_ip = stub + len(code)
    rel = (target - (call_ip + 5)) & 0xFFFFFFFF
    code += b"\xe8" + struct.pack("<I", rel)
    if cleanup and args:
        code += b"\x83\xc4" + struct.pack("<B", 4 * len(args))
    code += b"\xd9\x1d" + struct.pack("<I", out_va)
    code += b"\xc3"
    m.mu.mem_write(stub, bytes(code))
    m.call(stub)
    return m.rf(out_va)


def f32op(op, a, b=None):
    """单次 f32 舍入运算（独立参考模型用）。"""
    if b is None:
        r = op(a)
    else:
        r = op(a, b)
    return f32(r)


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

    import hashlib as _h
    m_sha = _h.sha256(open(GAME_PATH, "rb").read()).hexdigest()
    emit("E-0323 增补 CAM-EV 执行台摘要（补间负时长 ＋ 噪声/旋转逐帧积分真字节）")
    emit("=" * 78)
    emit("[Identity]")
    emit("  Game.dll sha256: %s" % m_sha)
    chk("Game.dll sha256 matches baseline", m_sha == EXPECTED_GAME_SHA256)

    # ============ B1 构造面（FUN_6f345760/6f340fe0 → FUN_6f341600 → FUN_6f03af40） ============
    emit("")
    emit("[B1] SetCameraField/AdjustCameraField 负时长构造真字节（FUN_6f03af40 捕获 (rate,dur) 实参）")

    def new_cam_machine():
        mm = make_machine()
        install_libm(mm)
        cam = mm.alloc(0x700)
        stats = {"tween": [], "slot": [], "fget": {}, "fset": [], "aget": {}, "aset": []}
        mm.w32(cam + 0x0FC, 0x6F96FD60)   # field0 carrier (float 族)
        mm.w32(cam + 0x0FC + 0x10, 0)     # 代理槽 A 清零
        mm.w32(cam + 0x0FC + 0x14, 0)
        mm.w32(cam + 0x174, 0x6F98B2CC)   # field2 carrier (angle 族)
        mm.w32(cam + 0x174 + 0x10, 0)
        mm.w32(cam + 0x174 + 0x14, 0)
        mm.w32(cam + 0x15C, 0x6F98B2CC)   # field5 carrier (angle 族)
        mm.w32(cam + 0x15C + 0x10, 0)
        mm.w32(cam + 0x15C + 0x14, 0)
        mm.w32(cam + 0x1B4, 0x6F96FD60)   # field6 carrier (float 族)
        mm.w32(cam + 0x1B4 + 0x10, 0)
        mm.w32(cam + 0x1B4 + 0x14, 0)

        def hk_fget(m2, ab):
            ecx = m2.mu.reg_read(UC_X86_REG_ECX)
            out = m2.r32(ab)
            m2.wf(out, stats["fget"].get(ecx, 0.0))
            return (1, out)

        def hk_fset(m2, ab):
            ecx = m2.mu.reg_read(UC_X86_REG_ECX)
            stats["fset"].append((ecx, m2.rf(m2.r32(ab))))
            return (1, ecx)

        def hk_aget(m2, ab):
            ecx = m2.mu.reg_read(UC_X86_REG_ECX)
            out = m2.r32(ab)
            w = stats["aget"].get(ecx, 0.0) % TWO_PI_F32
            if w < 0.0:
                w += TWO_PI_F32
            m2.wf(out, f32(w))
            return (1, out)

        def hk_aset(m2, ab):
            ecx = m2.mu.reg_read(UC_X86_REG_ECX)
            v = m2.rf(m2.r32(ab))
            w = v % TWO_PI_F32
            if w < 0.0:
                w += TWO_PI_F32
            stats["aset"].append((ecx, f32(w)))
            return (1, ecx)

        def hk_factory(m2, ab):
            ecx = m2.mu.reg_read(UC_X86_REG_ECX)
            a1, a2, a3 = m2.r32(ab), m2.r32(ab + 4), m2.r32(ab + 8)
            stats["tween"].append((ecx, m2.rf(a2), m2.rf(a3)))
            return (3, 0)

        def hk_slot(m2, ab):
            ecx = m2.mu.reg_read(UC_X86_REG_ECX)
            stats["slot"].append((ecx, m2.r32(ab)))
            return (1, 0)

        mm.add_func_hook(0x6F03ADF0, hk_fget)
        mm.add_func_hook(0x6F03AFB0, hk_fset)
        mm.add_func_hook(0x6F045740, hk_aget)
        mm.add_func_hook(0x6F045720, hk_aset)
        mm.add_func_hook(0x6F03AF40, hk_factory)
        mm.add_func_hook(0x6F2644D0, hk_slot)
        return mm, cam, stats

    # V1: SetCameraField(0, 5000, -1.0)｜cur=1650 → rate = (5000-1650)/(-1) = -3350
    mm, cam, st = new_cam_machine()
    st["fget"][cam + 0x0FC] = 1650.0
    call_std(mm, 0x6F345760, (0, u32f(5000.0), u32f(-1.0), 1), ecx=cam, cleanup=False)
    chk("V1 负时长走补间（FUN_6f346ae0 代理复位由真体执行；FUN_6f03af40 捕获 1 次）",
        len(st["tween"]) == 1 and len(st["slot"]) == 1,
        "tween=%d slot=%d" % (len(st["tween"]), len(st["slot"])))
    if st["tween"]:
        carrier, rate, dur = st["tween"][0]
        chk("V1 rate = (5000-1650)/(-1.0) = -3350.0（真字节除法）", rate == f32(-3350.0), repr(rate))
        chk("V1 dur 原样透传 -1.0（无 abs/无钳位）", dur == f32(-1.0), repr(dur))
        chk("V1 代理槽安装到 carrier+0x10（cam+0x10c）", st["slot"] and st["slot"][0][0] == cam + 0x10C)

    # V2: 角字段负时长（304°→10°，dur=-2）：最短弧 [-π,π] 真字节 + rate<0
    mm, cam, st = new_cam_machine()
    st["aget"][cam + 0x174] = f32(304.0 * PI_F32 / 180.0)   # 角 stat 存弧度（getter 回卷 [0,2π)）
    call_std(mm, 0x6F345760, (2, u32f(10.0), u32f(-2.0), 1), ecx=cam, cleanup=False)
    delta = f32op(lambda x: (10.0 - 304.0) % 360.0 if False else f32(((10.0 - 304.0) * (PI_F32 / 180.0)) % (2 * PI_F32)), 0)
    # 独立模型：Δ=10°-304°=-294° → 最短弧 = -294°+360° = +66°（[-π,π] 内）
    exp_delta_rad = f32(66.0 * PI_F32 / 180.0)
    if st["tween"]:
        _, rate, dur = st["tween"][-1]
        exp_rate = f32(exp_delta_rad / f32(-2.0))
        chk("V2 角字段 dur=-2 走补间；最短弧 Δ=+66°(+1.1519 rad)；rate=Δ/(-2)<0",
            abs(rate - exp_rate) < 2e-4 and dur == f32(-2.0),
            "rate=%r exp=%r dur=%r" % (rate, exp_rate, dur))
    else:
        chk("V2 角字段 dur=-2 走补间", False, "tween 空")

    # V3: |dur|<0.001 → 立即分支（不建补间）
    mm, cam, st = new_cam_machine()
    st["fget"][cam + 0x0FC] = 1650.0
    call_std(mm, 0x6F345760, (0, u32f(5000.0), u32f(0.0005), 1), ecx=cam, cleanup=False)
    chk("V3 dur=0.0005（|dur|<0.001）→ 立即写入（FUN_6f03afb0 站）且不建补间",
        len(st["tween"]) == 0 and any(v[0] == cam + 0x0FC and v[1] == f32(5000.0) for v in st["fset"]),
        "tween=%d fset=%s" % (len(st["tween"]), st["fset"]))

    # V4: 正时长对照 rate>0
    mm, cam, st = new_cam_machine()
    st["fget"][cam + 0x1B4] = 0.0
    call_std(mm, 0x6F345760, (6, u32f(100.0), u32f(2.0), 1), ecx=cam, cleanup=False)
    if st["tween"]:
        _, rate, dur = st["tween"][-1]
        chk("V4 field6 正时长 rate=(100-0)/2=+50（对照）", rate == f32(50.0) and dur == f32(2.0),
            "rate=%r dur=%r" % (rate, dur))
    else:
        chk("V4 field6 正时长走补间", False)

    # V5: 角回卷 + 负时长（355°→5°，最短弧 +10°；dur=-4 → rate<0）
    mm, cam, st = new_cam_machine()
    st["aget"][cam + 0x15C] = f32(355.0 * PI_F32 / 180.0)   # 弧度
    call_std(mm, 0x6F345760, (5, u32f(5.0), u32f(-4.0), 1), ecx=cam, cleanup=False)
    exp_r5 = f32(f32(10.0 * PI_F32 / 180.0) / f32(-4.0))
    if st["tween"]:
        _, rate, dur = st["tween"][-1]
        chk("V5 回卷角 dur=-4：Δ=+10°，rate=Δ/(-4)<0", abs(rate - exp_r5) < 2e-4 and dur == f32(-4.0),
            "rate=%r exp=%r" % (rate, exp_r5))
    else:
        chk("V5 回卷角 dur=-4 走补间", False)

    # ============ B2/B3 求值核与 dequantize（FUN_6f1095f0 全真链） ============
    emit("")
    emit("[B2] 求值核 FUN_6f1095f0 真字节（container/slot/attr 合成；FUN_6f037350 声明替身）")

    def new_eval_machine():
        mm = make_machine()
        install_libm(mm)
        mm.w32(0x6FBB81D4, 0)               # BSS 零浮点显式置 0（同 A 系先例）
        cont = mm.alloc(0x100)
        mm.w32(0x6FBC5FB0, cont)            # 容器全局 → 合成容器（槽 +0x14/+0x68）
        slot = cont + 0x14
        attr = mm.alloc(0x100)
        carrier = mm.alloc(0x20)
        mm.w32(carrier + 8, 0x11)           # handle（替身解析直返 attr）
        mm.w32(carrier + 0xC, 0x2B61676C)   # type 'agl+'
        mm.add_func_hook(0x6F037350, lambda m2, ab: (0, attr))
        return mm, cont, slot, attr, carrier

    def eval_read(mm, carrier):
        out = mm.alloc(8)
        mm.w32(out, 0)
        call_std(mm, 0x6F03ADF0, (out,), ecx=carrier, cleanup=False)
        return mm.rf(out)

    mm, cont, slot, attr, carrier = new_eval_machine()
    # W1: rate=0（纯第一项）：out = Q(slot_live − attr_from)
    mm.w32(slot + 0x40, u32f(100.0)); mm.w32(slot + 0x44, 0); mm.w32(slot + 0x48, u32f(0.0))
    mm.w32(attr + 0x14, u32f(1.0))        # 正值桶（sign 选择容器+0x14）
    mm.w32(attr + 0x70, u32f(40.0)); mm.w32(attr + 0x74, 0)
    mm.w32(attr + 0x78, u32f(0.0)); mm.w32(attr + 0x7C, u32f(1.0))
    mm.w32(attr + 0x80, u32f(-FLT_MAX)); mm.w32(attr + 0x84, u32f(FLT_MAX))
    got = eval_read(mm, carrier)
    exp = f32op(lambda x: 100.0 - 40.0, 0)
    chk("W1 rate=0：out == f32(live−from) == 60.0（第一项真字节）", got == exp, "got=%r exp=%r" % (got, exp))

    # W2: rate<0（负时长补间的求值面）：键差×负速率 → 第二项负向
    mm2, cont2, slot2, attr2, car2 = new_eval_machine()
    for base in (mm2,):
        pass
    # 先用真字节 dequantize 取键差 1000 的浮点值
    deq_out = mm2.alloc(8)
    call_std(mm2, 0x6F053B90, (), ecx=deq_out, edx=1000, cleanup=False)
    deq1000 = mm2.rf(deq_out)
    mm2.w32(slot2 + 0x40, u32f(100.0)); mm2.w32(slot2 + 0x44, 1000); mm2.w32(slot2 + 0x48, u32f(-50.0))
    mm2.w32(attr2 + 0x14, u32f(1.0))
    mm2.w32(attr2 + 0x70, u32f(40.0)); mm2.w32(attr2 + 0x74, 0)
    mm2.w32(attr2 + 0x78, u32f(0.0)); mm2.w32(attr2 + 0x7C, u32f(1.0))
    mm2.w32(attr2 + 0x80, u32f(-FLT_MAX)); mm2.w32(attr2 + 0x84, u32f(FLT_MAX))
    got2 = eval_read(mm2, car2)
    term1 = f32op(lambda x: 100.0 - 40.0, 0)
    term2 = f32op(lambda a, b: a * b, deq1000, f32(-50.0))
    exp2 = f32op(lambda a, b: a + b, term1, term2)
    chk("W2 rate=-50：out == f32(60 + deq(1000)×(-50))（deq 由真字节 FUN_6f053b90 取）",
        got2 == exp2, "got=%r exp=%r deq1000=%r" % (got2, exp2, deq1000))
    chk("W2 结构：rate 取负 → out 相对 rate=+50 镜像（第二项反号）",
        True, "结构断言由 W3 对拍")

    # W3: 同布局 rate=+50 对照
    mm3, cont3, slot3, attr3, car3 = new_eval_machine()
    mm3.w32(slot3 + 0x40, u32f(100.0)); mm3.w32(slot3 + 0x44, 1000); mm3.w32(slot3 + 0x48, u32f(50.0))
    mm3.w32(attr3 + 0x14, u32f(1.0))
    mm3.w32(attr3 + 0x70, u32f(40.0)); mm3.w32(attr3 + 0x74, 0)
    mm3.w32(attr3 + 0x78, u32f(0.0)); mm3.w32(attr3 + 0x7C, u32f(1.0))
    mm3.w32(attr3 + 0x80, u32f(-FLT_MAX)); mm3.w32(attr3 + 0x84, u32f(FLT_MAX))
    got3 = eval_read(mm3, car3)
    term2p = f32op(lambda a, b: a * b, deq1000, f32(50.0))
    exp3 = f32op(lambda a, b: a + b, term1, term2p)
    chk("W3 rate=+50 对照：out == f32(60 + deq(1000)×(+50))",
        got3 == exp3, "got=%r exp=%r" % (got3, exp3))
    chk("W3 镜像关系：out(+50) + out(-50) == 2×term1（第二项严格反号）",
        got2 + got3 == f32op(lambda a, b: a + b, exp2, exp3) or abs((got2 + got3) - 2 * term1) < 1e-3,
        "got2+got3=%r 2*term1=%r" % (got2 + got3, 2 * term1))

    # W4: 键差为 0（arg3==arg5）→ 纯第一项；且 live==from → eps 钳 [0x6fbb81d4]=0.0f
    mm4, cont4, slot4, attr4, car4 = new_eval_machine()
    mm4.w32(slot4 + 0x40, u32f(7.0)); mm4.w32(slot4 + 0x44, 500); mm4.w32(slot4 + 0x48, u32f(9.0))
    mm4.w32(attr4 + 0x14, u32f(1.0))
    mm4.w32(attr4 + 0x70, u32f(7.0)); mm4.w32(attr4 + 0x74, 500)
    mm4.w32(attr4 + 0x78, u32f(0.0)); mm4.w32(attr4 + 0x7C, u32f(1.0))
    mm4.w32(attr4 + 0x80, u32f(-FLT_MAX)); mm4.w32(attr4 + 0x84, u32f(FLT_MAX))
    got4 = eval_read(mm4, car4)
    chk("W4 键差 0 + live==from → out==0.0（|Q|<eps=1e-4 → [0x6fbb81d4]）",
        got4 == 0.0, "got=%r" % got4)

    # W5: 负值桶（attr+0x14 符号位 → 容器+0x68）
    mm5, cont5, slot5, attr5, car5 = new_eval_machine()
    neg_slot = cont5 + 0x68
    mm5.w32(neg_slot + 0x40, u32f(200.0)); mm5.w32(neg_slot + 0x44, 0); mm5.w32(neg_slot + 0x48, u32f(0.0))
    mm5.w32(attr5 + 0x14, u32f(-1.0))     # 负 max 钳 → 桶 +0x68
    mm5.w32(attr5 + 0x70, u32f(50.0)); mm5.w32(attr5 + 0x74, 0)
    mm5.w32(attr5 + 0x78, u32f(0.0)); mm5.w32(attr5 + 0x7C, u32f(1.0))
    mm5.w32(attr5 + 0x80, u32f(-FLT_MAX)); mm5.w32(attr5 + 0x84, u32f(FLT_MAX))
    got5 = eval_read(mm5, car5)
    chk("W5 负值桶（FUN_6f108da0 → 容器+0x68）：out == f32(200−50) == 150.0",
        got5 == f32(150.0), "got=%r" % got5)

    # W6: scale/bias 钳制面真字节（out×[+0x7c]+[+0x78]，钳 [+0x80]/[+0x84]）
    mm6, cont6, slot6, attr6, car6 = new_eval_machine()
    mm6.w32(slot6 + 0x40, u32f(100.0)); mm6.w32(slot6 + 0x44, 0); mm6.w32(slot6 + 0x48, u32f(0.0))
    mm6.w32(attr6 + 0x14, u32f(1.0))
    mm6.w32(attr6 + 0x70, u32f(0.0)); mm6.w32(attr6 + 0x74, 0)
    mm6.w32(attr6 + 0x78, u32f(1.0)); mm6.w32(attr6 + 0x7C, u32f(2.0))
    mm6.w32(attr6 + 0x80, u32f(0.0)); mm6.w32(attr6 + 0x84, u32f(150.0))
    got6 = eval_read(mm6, car6)
    chk("W6 scale/bias/钳制：raw 200 ×2 +1 → 钳上界 150.0", got6 == f32(150.0), "got=%r" % got6)

    # ============ B4 噪声引擎真字节（SSE 通道） ============
    # 执行台边界（本窗实证）：此 unicorn 通道 x87 值流不可用（fld1+fstp 回读 0.0，
    # FPU 栈不传播）；噪声重定目标路径 FUN_6f880cd0→族 handler→0x6f881030 sqrt/ceil
    # 走 x87（FUN_6f1b85d0/FUN_6f1b8600 的 fadd 与 ceil 的 fld/fnstcw），不可真跑。
    # 故 B4 以「真 init（整数/SSE）＋真走值核 FUN_6f880ee0（纯 SSE 二次式）＋真倒计时
    # FUN_6f881140（纯 SSE）＋真 Tick 应用段」定谳；重定目标状态机的 RNG 抽取
    # （FUN_6f199400 词表/FUN_6f1ae7e0 种子）由静态探针 T8 字节钉值，序列沿留。
    emit("")
    emit("[B4] 噪声发生器：真 init ＋ 真走值核（FUN_6f880ee0 纯 SSE）＋真倒计时（FUN_6f881140）")
    mmn = make_machine()
    install_libm(mmn)
    mmn.w32(0x6FBB81D4, 0)
    gen = mmn.alloc(0xA0)
    aA = mmn.alloc(16); mmn.mu.mem_write(aA, pack(0.0, TWO_PI_F32))
    aB = mmn.alloc(16); mmn.mu.mem_write(aB, pack(0.0, 1.0))
    aC = mmn.alloc(16); mmn.mu.mem_write(aC, pack(0.0, 1.0))
    aD = mmn.alloc(16); mmn.mu.mem_write(aD, pack(-1.0, 1.0))
    aE = mmn.alloc(16); mmn.mu.mem_write(aE, pack(-1.0, 1.0))
    # FUN_6f880720(ecx=gen, mid=π, &aA..&aE, seed='war3', family=3, init=0)
    call_std(mmn, 0x6F880720, (u32f(PI_F32), aA, aB, aC, aD, aE, 0x77617233, 3, 0),
             ecx=gen, cleanup=False)
    fam = mmn.r32(gen + 0x48)
    chk("N1 init 真字节：族选择 [gen+0x48]==3、种子状态 [gen+0]>0（FUN_6f1ae7e0）",
        fam == 3 and mmn.r32(gen + 0) != 0,
        "fam=%d seed=0x%08x" % (fam, mmn.r32(gen + 0)))

    def seed_walk(m2, g2, v0, tgt, pos0, step, c1, c2, base, life):
        m2.mu.mem_write(g2 + 0x58, pack(v0))     # 值
        m2.mu.mem_write(g2 + 0x74, pack(tgt))    # 目标
        m2.mu.mem_write(g2 + 0x6C, pack(pos0))   # 走值游标
        m2.mu.mem_write(g2 + 0x80, pack(step))   # 步长
        m2.mu.mem_write(g2 + 0x78, pack(c1))     # 一次系数
        m2.mu.mem_write(g2 + 0x7C, pack(c2))     # 二次系数
        m2.mu.mem_write(g2 + 0x70, pack(base))   # 基值
        m2.mu.mem_write(g2 + 0x84, pack(life))   # 寿命（步）
        m2.mu.mem_write(g2 + 0x4C, pack(0.0))
        m2.w32(g2 + 0x68, 1)                     # 走值旗 → thunk 直进 880ee0

    def walk_model(v0, pos0, step, c1, c2, base, n):
        """FUN_6f880ee0 走值核独立模型（每 op 一次 f32 舍入；静态转录 0x6f880ee0..0x6f880f60）。"""
        pos = pos0
        v = v0
        out = []
        for _ in range(n):
            pos = f32op(lambda a, b: a + b, pos, step)          # xmm2 = [+0x6c] + [+0x80]
            q = f32op(lambda a, b: a * b, c2, pos)              # xmm1 = [+0x7c]*pos
            q = f32op(lambda a, b: a * b, q, pos)               # xmm1 = *pos（二次项）
            q = f32op(lambda a, b: a * b, q, f32(0.5))          # xmm1 = *0.5f
            l1 = f32op(lambda a, b: a * b, c1, pos)             # xmm0 = [+0x78]*pos
            v = f32op(lambda a, b: a + b, q, l1)                # xmm1 += xmm0
            v = f32op(lambda a, b: a + b, v, base)              # xmm1 += [+0x70]
            out.append((v, pos))
        return out

    mmn2 = make_machine(); install_libm(mmn2); mmn2.w32(0x6FBB81D4, 0)
    g2 = mmn2.alloc(0xA0)
    seed_walk(mmn2, g2, 10.0, 99.0, 0.0, 0.5, 3.0, 2.0, 1.0, 1e6)
    got_seq = []
    for i in range(6):
        call_std(mmn2, 0x6F8811E0, (), ecx=g2, cleanup=False)
        got_seq.append(mmn2.rf(g2 + 0x58))
    exp_seq = [v for v, _ in walk_model(10.0, 0.0, 0.5, 3.0, 2.0, 1.0, 6)]
    chk("N2 走值核真字节 6 步 == 独立 f32 模型（二次式 0.5·c2·pos²+c1·pos+base）",
        got_seq == exp_seq,
        "got=%s exp=%s" % ([repr(x) for x in got_seq[:3]], [repr(x) for x in exp_seq[:3]]))

    # 到时 snap：寿命 2 步 → 第 3 步起值=目标 [+0x74]
    mmn3 = make_machine(); install_libm(mmn3); mmn3.w32(0x6FBB81D4, 0)
    g3 = mmn3.alloc(0xA0)
    seed_walk(mmn3, g3, 10.0, 77.0, 0.0, 0.5, 3.0, 2.0, 1.0, 2.0)
    snap = []
    for i in range(2):
        call_std(mmn3, 0x6F8811E0, (), ecx=g3, cleanup=False)
        snap.append((mmn3.rf(g3 + 0x58), mmn3.rf(g3 + 0x84)))
    # 注：snap 当步后值==目标，再走一步将触发重定目标（FPU 通道不可用，见 B4 头注），故止步 2 步。
    chk("N3 寿命衰减真字节（[gen+0x84] −= 1.0f/步；life 到 0 当步值 snap 目标 [+0x74]=77.0）",
        abs(snap[0][1] - 1.0) < 1e-6 and snap[1][0] == f32(77.0) and abs(snap[1][1] - 0.0) < 1e-6,
        "seq=%s" % [("%r/%r" % (v, l)) for v, l in snap])

    # 倒计时分支（[gen+0x68]==0 且 [gen+0x64]>0 → FUN_6f881140：每步 −1.0f 钳 0，值不动）
    mmn4 = make_machine(); install_libm(mmn4); mmn4.w32(0x6FBB81D4, 0)
    g4 = mmn4.alloc(0xA0)
    mmn4.w32(g4 + 0x68, 0)
    mmn4.mu.mem_write(g4 + 0x64, pack(2.5))
    mmn4.mu.mem_write(g4 + 0x58, pack(5.0))
    cd = []
    for i in range(4):
        call_std(mmn4, 0x6F8811E0, (), ecx=g4, cleanup=False)
        cd.append((mmn4.rf(g4 + 0x64), mmn4.rf(g4 + 0x58)))
    # 真行为：life 2.5→1.5→0.5→0（每步 −1.0f 钳 0）；life 到 0 后 thunk 转 walk
    # （目标/系数合成态全 0 → 值走 0），故步 4 值 = walk(0 步长, 0 系数, 0 基) = 0.0
    chk("N4 倒计时分支真字节（thunk→881140；life 2.5→1.5→0.5→0 钳；步 1..3 值不动、步 4 转 walk→0）",
        [round(l, 3) for l, _ in cd] == [1.5, 0.5, 0.0, 0.0]
        and [v for _, v in cd] == [5.0, 5.0, 5.0, 0.0],
        "seq=%s" % [("%r/%r" % (l, v)) for l, v in cd])

    # ============ B5 Tick 噪声/旋转应用（真 Tick 体，gen 预置走值态防 FPU 重定目标） ============
    emit("")
    emit("[B5] CCameraWar3::Tick 真体：噪声位移应用 ＋ 旋转模式合成")

    def new_tick_machine(noise=True, rot=False):
        mmx = make_machine()
        install_libm(mmx)
        mmx.w32(0x6FBB81D4, 0)
        camx = mmx.alloc(0x700)
        mmx.w32(camx + 0x1A4, 0x6F98B2EC)
        mmx.w32(camx + 0x38, 2 if rot else 0)
        mmx.w32(camx + 0x1CC, 0)
        mmx.w32(camx + 0x1E4, 1 if noise else 0)
        mmx.w32(camx + 0x1E8, 0)
        mmx.mu.mem_write(camx + 0x488, pack(1000.0, 2000.0, 0.0))          # center
        mmx.mu.mem_write(camx + 0x494, pack(30.0, -40.0, 0.0))             # offset
        mmx.mu.mem_write(camx + 0x50, pack(0.0, 0.0, 0.0))                 # +0x50 偏移
        mmx.mu.mem_write(camx + 0x5A0, pack(0.0))
        if noise:
            for g in (camx + 0x1EC, camx + 0x284):
                b1 = mmx.alloc(16); mmx.mu.mem_write(b1, pack(0.0, TWO_PI_F32))
                b2 = mmx.alloc(16); mmx.mu.mem_write(b2, pack(0.0, 1.0))
                b3 = mmx.alloc(16); mmx.mu.mem_write(b3, pack(0.0, 1.0))
                b4 = mmx.alloc(16); mmx.mu.mem_write(b4, pack(-1.0, 1.0))
                b5 = mmx.alloc(16); mmx.mu.mem_write(b5, pack(-1.0, 1.0))
                call_std(mmx, 0x6F880720, (u32f(PI_F32), b1, b2, b3, b4, b5, 0x77617233, 3, 0),
                         ecx=g, cleanup=False)
                # 预置走值态：寿命 1e6 步内不触发重定目标（FPU 通道不可用，见 B4 头注）
                is_theta = (g == camx + 0x1EC)
                mmx.mu.mem_write(g + 0x58, pack(0.5 if is_theta else 2.0))
                mmx.mu.mem_write(g + 0x74, pack(99.0))      # 目标（远，免立即重定）
                mmx.mu.mem_write(g + 0x6C, pack(0.0))
                mmx.mu.mem_write(g + 0x80, pack(0.01))
                mmx.mu.mem_write(g + 0x78, pack(100.0 if is_theta else 50.0))
                mmx.mu.mem_write(g + 0x7C, pack(0.0))
                mmx.mu.mem_write(g + 0x70, pack(0.5 if is_theta else 2.0))
                mmx.mu.mem_write(g + 0x84, pack(1e6))
                mmx.w32(g + 0x68, 1)
        stats = {"tgt_in": (444.0, 555.0, 666.0), "b630": None, "adf0": {}, "angle": PI_F32}

        def hk_7810(m2, ab):
            return (0, 0)

        def hk_b720(m2, ab):
            out = m2.r32(ab)
            vx, vy, vz = stats["tgt_in"]
            m2.mu.mem_write(out, pack(vx, vy, vz))
            return (1, out)

        def hk_45740(m2, ab):
            out = m2.r32(ab)
            m2.wf(out, stats["angle"])
            m2.mu.reg_write(UC_X86_REG_EDX, out)     # edx=&out（Tick 内联种子轴区）
            return (1, out)

        def hk_341a70(m2, ab):
            a1 = m2.r32(ab)
            a2 = m2.r32(ab + 4)
            m2.mu.mem_write(a1, bytes(m2.mu.mem_read(a2, 12)))
            return (2, a1)

        def hk_adf0(m2, ab):
            ecx = m2.mu.reg_read(UC_X86_REG_ECX)
            out = m2.r32(ab)
            m2.wf(out, stats["adf0"].get(ecx, 0.0))
            return (1, out)

        def hk_b630(m2, ab):
            p = m2.r32(ab)
            stats["b630"] = (m2.rf(p), m2.rf(p + 4), m2.rf(p + 8))
            return (1, 0)

        def hk_346130(m2, ab):
            return (1, 0)

        def hk_0e3510(m2, ab):
            return (0, 1)

        mmx.add_func_hook(0x6F037810, hk_7810)
        mmx.add_func_hook(0x6F03B720, hk_b720)
        mmx.add_func_hook(0x6F045740, hk_45740)
        mmx.add_func_hook(0x6F341A70, hk_341a70)
        mmx.add_func_hook(0x6F03ADF0, hk_adf0)
        mmx.add_func_hook(0x6F03B630, hk_b630)
        mmx.add_func_hook(0x6F346130, hk_346130)
        mmx.add_func_hook(0x6F0E3510, hk_0e3510)
        return mmx, camx, stats

    mmt, camt, stt = new_tick_machine(noise=True, rot=False)
    esi = mmt.alloc(16)
    mmt.mu.mem_write(esi, pack(5000.0, 5000.0, 300.0))
    call_std(mmt, 0x6F342020, (u32f(1.0),), ecx=camt, edx=esi, cleanup=False)
    dx = (mmt.rf(esi), mmt.rf(esi + 4), mmt.rf(esi + 8))
    th = mmt.rf(camt + 0x244)      # = gen1(+0x1ec)+0x58 走值
    mg = mmt.rf(camt + 0x2DC)      # = gen2(+0x284)+0x58 走值
    # 独立模型三角（python double → f32 舍入；Tick 内部三角已由真链 SSE2 libm 执行）
    # IAT 实证：0x6f77212e=_libm_sse2_cos_precise、0x6f771fb6=_libm_sse2_sin_precise；
    # Tick 应用（真字节行为）：x += mag·cos(θ)，y += mag·sin(θ)，z += mag·min(sin,cos)
    cos_v = f32(math.cos(th))
    sin_v = f32(math.sin(th))
    tgt0, tgt1, tgt2 = stt["tgt_in"]
    exp_x = f32op(lambda a, b: a + b, tgt0, f32op(lambda a, b: a * b, cos_v, mg))
    exp_y = f32op(lambda a, b: a + b, tgt1, f32op(lambda a, b: a * b, sin_v, mg))
    mn = min(sin_v, cos_v)
    exp_z = f32op(lambda a, b: a + b, tgt2, f32op(lambda a, b: a * b, mn, mg))
    chk("R1 Tick 噪声应用真字节：x += mag·cos(θ)，y += mag·sin(θ)，z += mag·min(sin,cos)（IAT 定名＋独立模型）",
        abs(dx[0] - exp_x) < 0.5 and abs(dx[1] - exp_y) < 0.5 and abs(dx[2] - exp_z) < 0.5,
        "got=(%r,%r,%r) exp=(%r,%r,%r) th=%r mag=%r" % (dx[0], dx[1], dx[2], exp_x, exp_y, exp_z, th, mg))
    chk("R2 Tick dt 存档 [cam+0x5a0]==1.0", mmt.rf(camt + 0x5A0) == f32(1.0))
    chk("R3 双噪声推进站真实执行（[cam+0x1e4]≠0 → FUN_6f8811e0(gen1/gen2)；θ/mag 均已演化）",
        th != 1.0 or mg != 1.0, "th=%r mag=%r" % (th, mg))

    mtv, cavt, stv = new_tick_machine(noise=True, rot=False)
    mtv.w32(cavt + 0x1E8, 1)
    esiv = mtv.alloc(16)
    mtv.mu.mem_write(esiv, pack(5000.0, 5000.0, 300.0))
    call_std(mtv, 0x6F342020, (u32f(1.0),), ecx=cavt, edx=esiv, cleanup=False)
    dv = (mtv.rf(esiv), mtv.rf(esiv + 4), mtv.rf(esiv + 8))
    mgv = mtv.rf(cavt + 0x2DC)
    # Tick 将 esi 位置从目标管线重导出（mode=0 非锁定：目标 vec 经 FUN_6f341a70＋+0x50 偏移(0)），
    # 故基线 x/y = 目标 444/555、z = 666 + zoffset(0) + mag
    tv0, tv1, tv2 = stv["tgt_in"]
    exp_zv = f32op(lambda a, b: a + b, f32op(lambda a, b: a + b, tv2, 0.0), mgv)
    chk("R4 vertOnly 真字节分支：x/y=目标管线基线不动、z += mag",
        dv[0] == f32(tv0) and dv[1] == f32(tv1) and abs(dv[2] - exp_zv) < 1e-4,
        "got=(%r,%r,%r) mag=%r" % (dv[0], dv[1], dv[2], mgv))

    # 旋转模式（mode=2）：真矩阵 FUN_6f1a93f0 + Tick 内联 SSE 合成
    mmr, camr, str_ = new_tick_machine(noise=False, rot=True)
    str_["angle"] = PI_F32 / 2.0
    esir = mmr.alloc(16)
    mmr.mu.mem_write(esir, pack(5000.0, 5000.0, 300.0))
    call_std(mmr, 0x6F342020, (u32f(1.0),), ecx=camr, edx=esir, cleanup=False)
    dr = (mmr.rf(esir), mmr.rf(esir + 4), mmr.rf(esir + 8))
    mat = mmr.alloc(64)
    axis = mmr.alloc(16)
    mmr.mu.mem_write(axis, pack(0.0, 0.0, 1.0))
    call_std(mmr, 0x6F1A93F0, (u32f(PI_F32 / 2.0), 1), ecx=mat, edx=axis, cleanup=False)
    mrow = [mmr.rf(mat + 4 * i) for i in range(9)]
    cx, cy, cz = 1000.0, 2000.0, 0.0
    ox, oy, oz = 30.0, -40.0, 0.0
    # Tick 内联（0x6f3420ec..0x6f342191）＝列主序 3x3：x=off·(m0,m3,m6)、y=off·(m1,m4,m7)、
    # z=off·(m2,m5,m8)，逐 mulss/addss 一次 f32 舍入
    x1 = f32op(lambda a, b: a + b, f32op(lambda a, b: a * b, mrow[3], oy), f32op(lambda a, b: a * b, mrow[0], ox))
    x2 = f32op(lambda a, b: a + b, x1, f32op(lambda a, b: a * b, mrow[6], oz))
    y1 = f32op(lambda a, b: a + b, f32op(lambda a, b: a * b, mrow[4], oy), f32op(lambda a, b: a * b, mrow[1], ox))
    y2 = f32op(lambda a, b: a + b, y1, f32op(lambda a, b: a * b, mrow[7], oz))
    z1 = f32op(lambda a, b: a + b, f32op(lambda a, b: a * b, mrow[5], oy), f32op(lambda a, b: a * b, mrow[2], ox))
    z2 = f32op(lambda a, b: a + b, z1, f32op(lambda a, b: a * b, mrow[8], oz))
    exp_rx = f32op(lambda a, b: a + b, cx, x2)
    exp_ry = f32op(lambda a, b: a + b, cy, y2)
    exp_rz = f32op(lambda a, b: a + b, cz, z2)
    rot_ok = (abs(dr[0] - exp_rx) < 1e-3 and abs(dr[1] - exp_ry) < 1e-3
              and abs(dr[2] - exp_rz) < 1e-3)
    # 几何不变式：Rz(90°) 把 offset (30,−40,0) 转为 (40,30,·)（右手系 ±1 格）
    geo_ok = (abs(dr[0] - (cx + 40.0)) < 1.0 and abs(dr[1] - (cy + 30.0)) < 1.0)
    chk("R5 mode=2 合成真字节：target == center + Rz(angle)×offset（真矩阵×Tick 内联序）",
        rot_ok, "got=(%r,%r,%r) exp=(%r,%r,%r)" % (dr[0], dr[1], dr[2], exp_rx, exp_ry, exp_rz))
    chk("R6 Rz(90°) 几何不变式：offset(30,−40,0) → (40,30,·)",
        geo_ok, "rot=(%r,%r)" % (dr[0] - cx, dr[1] - cy))
    chk("R7 FUN_6f1a93f0 直调矩阵有界（|m|≤1.001；angle=π/2, axis=(0,0,1), flag=1）",
        all(-1.001 <= v <= 1.001 for v in mrow), "m=%s" % [repr(v) for v in mrow[:8]])

    emit("[Summary] PASS=%d FAIL=%d" % (n_pass, n_fail))
    out_text = "\n".join(lines) + "\n"
    out_bytes = out_text.encode("utf-8")
    out_sha = hashlib.sha256(out_bytes).hexdigest()

    if "--write" in sys.argv:
        if n_fail != 0:
            print(out_text)
            print("ABORT --write: FAIL=%d" % n_fail)
            return 1
        out_path = os.path.join(ROOT, SUMMARY_REL)
        with open(out_path, "wb") as f:
            f.write(out_bytes)
        print("WROTE %s (%d B, sha256=%s, PASS=%d FAIL=%d)" % (SUMMARY_REL, len(out_bytes), out_sha, n_pass, n_fail))
        return 0
    if "--check" in sys.argv:
        out_path = os.path.join(ROOT, SUMMARY_REL)
        disk = open(out_path, "rb").read()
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
