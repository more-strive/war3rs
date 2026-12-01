# probe_e0269_trig_emu.py -- unicorn 执行台直调软浮点 sin/cos 两核（FUN_6f054090／FUN_6f0535a0），
#   读引擎真实字节的输出位型（B6 写码窗，2026-12-01，E-0269 增补段勘正；E-0250 增补六消费中发现）。
#   背景：库内 jass_math::sin_cos_core 的两处转录与 asm 不符（插值参 low*0x0101 应为 low*0x01010101；
#   偶象限斜率差方向相反），E-0269 既有五点锚值出自同源的 Python oracle——本探针以引擎字节为准重取。
#   两核签名：ECX=&dst、EDX=&x（无栈实参；体內自压 &DAT_6fb598c4 定标）。纯软浮点体，零替身。
#   不启动/不 attach War3.exe；不碰共享桥。输出确定性；末行给出此前全部输出的 sha256（双跑须同值）。
# 用法：python -I probe_e0269_trig_emu.py <Game.dll>
import hashlib
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_here = Path(__file__).resolve().parent
import importlib.util


def _load(n):
    s = importlib.util.spec_from_file_location(n, _here / (n + ".py"))
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


UC = _load("uc_emu32")
OUT = []
OK = []

FN_SIN = 0x6F054090
FN_COS = 0x6F0535A0

def f32(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def bits(v):
    return struct.unpack("<I", struct.pack("<f", float(v)))[0]


# (x, 说明)。前五点＝E-0269 测试 jass_enum_rng_e0269::sin_cos_bit_anchors 的既有锚点输入；
# 其后＝象限覆盖（四象限、特殊角、负输入、大输入）与 E-0250 增补六 C19 向量里出现过的朝向位型。
POINTS = [
    (0.5, "0.5（既有锚点）"),
    (1.0, "1.0（既有锚点）"),
    (2.0, "2.0（既有锚点）"),
    (-0.7, "-0.7（既有锚点）"),
    (0.0, "0.0（既有锚点）"),
    (0.7853981633974483, "π/4"),
    (1.5707963267948966, "π/2"),
    (2.356194490192345, "3π/4"),
    (3.141592653589793, "π"),
    (3.9269908169872414, "5π/4"),
    (4.71238898038469, "3π/2"),
    (5.497787143782138, "7π/4"),
    (6.283185307179586, "2π"),
    (-1.0, "-1.0"),
    (-2.0, "-2.0"),
    (3.0, "3.0"),
    (4.0, "4.0"),
    (5.0, "5.0"),
    (6.0, "6.0"),
    (100.0, "100.0"),
    (-100.0, "-100.0"),
    (-1.5707963267948966, "-π/2"),
    (0.005270, "C19 直线帧 1 朝向（3bacabda 邻点）"),
    (0.005132, "C19 角度钉值（3ba82c62）"),
    (0.741326, "C19 转向帧 5 朝向（3f3dd8fd）"),
    (0.003328, "C19 渐升帧 1 朝向（3b51cb66）"),
]


def W(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W("  自检失败：%s" % msg)


def main():
    dll = sys.argv[1]
    W("probe_e0269_trig_emu v1（unicorn %s；Game.dll 真实字节；uc_emu32.Machine）" % UC.unicorn.__version__)
    W("Game.dll sha256 %s" % hashlib.sha256(open(dll, "rb").read()).hexdigest())
    m = UC.Machine(dll)
    mu = m.mu
    mu.mem_map(0, 0x1000)
    dst = m.alloc(16)
    px = m.alloc(16)
    W("")
    W("==== 软浮点 sin 核 FUN_6f054090／cos 核 FUN_6f0535a0（ECX=&dst、EDX=&x）：输出位型 ====")
    W("x 位型 | x | sin 位型 | sin | cos 位型 | cos | IEEE sin / cos | 说明")
    rows = []
    for x, note in POINTS:
        xb = bits(x)
        m.w32(px, xb)
        m.w32(dst, 0xDEADBEEF, 0xDEADBEEF)
        m.call(FN_SIN, ecx=dst, edx=px)
        sb = m.r32(dst)
        m.w32(dst, 0xDEADBEEF, 0xDEADBEEF)
        m.call(FN_COS, ecx=dst, edx=px)
        cb = m.r32(dst)
        x = f32(xb)
        # IEEE 参照（双精度；仅作导航，不入锚值）
        import math

        is_, ic_ = math.sin(x), math.cos(x)
        W("%08x | %.9g | %08x | %.9g | %08x | %.9g | %.6f / %.6f | %s" % (
            xb, x, sb, f32(sb), cb, f32(cb), is_, ic_, note))
        rows.append((xb, sb, cb))
        A(m.r32(dst + 4) == 0xDEADBEEF, "出参只写 4 字节 x=%08x" % xb)
    W("")
    W("==== Rust 锚点表（jass_enum_rng_e0269::sin_cos_bit_anchors 用；x, sin_bits, cos_bits——x 为 f32 字面量） ====")
    W("const ANCHORS: [(f32, u32, u32); %d] = [" % len(rows))
    for (x, note), (xb, sb, cb) in zip(POINTS, rows):
        W("    (f32::from_bits(0x%08x), 0x%08x, 0x%08x), // %s" % (xb, sb, cb, note))
    W("];")
    # 自检：cos(0)=1−2^-24、sin(0)=0（与执行台直线帧 0 的 vel=软乘(5.9375,cos 0)=40bdffff 一致）；
    # 四象限符号；C19 帧 1 的 sin 值（vel.y/spd≈0.0052697）。
    d = {xb: (sb, cb) for xb, sb, cb in rows}
    A(d[bits(0.0)] == (0x00000000, 0x3F7FFFFF), "sin(0)/cos(0) 位型")
    A(f32(d[bits(1.5707963267948966)][0]) > 0.9999, "sin(π/2)≈1：%08x" % d[bits(1.5707963267948966)][0])
    A(abs(f32(d[bits(1.5707963267948966)][1])) < 2e-3, "cos(π/2)≈0：%08x" % d[bits(1.5707963267948966)][1])
    A(abs(f32(d[bits(3.141592653589793)][0])) < 2e-3 and f32(d[bits(3.141592653589793)][1]) < -0.999, "sin(π)≈0／cos(π)≈−1")
    A(f32(d[bits(-1.0)][0]) < -0.84 and f32(d[bits(-1.0)][0]) > -0.843 and f32(d[bits(-1.0)][1]) > 0.54, "sin(−1)≈−0.8415／cos(−1)≈0.5403")
    A(f32(d[bits(-1.5707963267948966)][0]) < -0.9999 and abs(f32(d[bits(-1.5707963267948966)][1])) < 2e-3, "sin(−π/2)≈−1／cos(−π/2)≈0")
    A(abs(f32(d[bits(0.005270)][0]) - 0.0052697) < 2e-6, "sin(3bacaff7)≈C19 帧 1 vel.y/spd（0.0052697）：%08x" % d[bits(0.005270)][0])
    W("")
    W("==== 自检 ====")
    W("通过 %d／%d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    print(body, end="")
    print("输出 sha256=%s" % hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if all(OK) else 3


if __name__ == "__main__":
    sys.exit(main())
