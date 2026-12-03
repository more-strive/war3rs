# probe_e0328_supp1_sse_crt_emu.py -- E-0328 增补一（2026-12-03 对局线 R80 写码窗「补录」循环；
#   纯消费窗内发现 M2-W 首版把三处浮点调用点一律按截断式软浮点建模，读盘反汇编证伪其中两处）：
#   用 uc_emu32 真字节执行台对拍下列调用点的算术语义，给消费侧位级向量：
#     A. CRT 浮点转整 0x6f7712e0（E-0324 D1-EV 定名 __ftoui3：float→无符号，输入 xmm0、输出 eax）
#     B. PreloadEnd 0x6f1f2050：[mgr+0x10] = __ftoui3(timeout * 1000.0f)   ← SSE mulss（IEEE 就近）
#     C. DisplayTextToPlayer 0x6f1dfce0：duration = (float)(u32)strlen(msg) * 0.1f + 3.0f
#        ← SSE cvtdq2pd/addsd/cvtpd2ps/mulss/addss（IEEE 就近）
#     D. CreateCorpse 0x6f1ddab0：facing_rad = soft_mul(face_deg, [0x6fb5943c]=0x3c8efa35)
#        ← 软浮点助手 FUN_6f0527e0（截断式）——确认首版建模正确
#   每项同时给「SSE/IEEE 参考模型」与「截断软浮点参考模型」两组对照值（两套独立 Python 实现），
#   真字节落在哪一侧即判该调用点的算术通道；PASS 判「落在该调用点静态反汇编所示的通道」。
# 用法：python -I probe_e0328_supp1_sse_crt_emu.py [Game.dll]  → 摘要打印到 stdout
# 依赖：unicorn（.local/pylib 自装，不入全局）、uc_emu32.py（同目录）。
import hashlib
import math
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(ROOT, ".local", "pylib"))

import unicorn.x86_const as xr

from uc_emu32 import Machine

GAME_DLL = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def f32u(x):
    return struct.unpack("<I", struct.pack("<f", float(x)))[0]


def u32f(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def u32i(u):
    u &= 0xFFFFFFFF
    return u - (1 << 32) if u & 0x80000000 else u


def f32(x):
    """round-to-nearest-even 落到 f32（struct 往返，无 numpy 依赖）。"""
    return u32f(f32u(x))


def soft_mul_trunc(a, b):
    """截断式软浮点乘参考模型（与 FUN_6f0527e0 同义）：两 f32 之积在 double 中精确（24+24=48 位 ≤ 53），
    再把尾数向零截到 24 位。特殊值（0/inf/nan）直接取 IEEE 积。"""
    if a == 0.0 or b == 0.0 or not math.isfinite(a) or not math.isfinite(b):
        return f32(a * b)
    prod = float(a) * float(b)
    m, e = math.frexp(prod)
    mant = math.floor(abs(m) * float(1 << 24))
    return f32(math.ldexp(-mant if m < 0 else mant, e - 24))


def soft_add_trunc(a, b):
    """截断式软浮点加参考模型：和对齐后尾数向零截到 24 位（两 f32 之和在 double 中精确）。"""
    s = float(a) + float(b)
    if s == 0.0 or not math.isfinite(s):
        return f32(s)
    m, e = math.frexp(s)
    mant = math.floor(abs(m) * float(1 << 24))
    return f32(math.ldexp(-mant if m < 0 else mant, e - 24))


TEXT_PER_CHAR = u32f(0x3DCCCCCD)      # [0x6f96fc34] = 0.1f（盘上常量）
TEXT_BASE = u32f(0x40400000)          # [0x6f95fe7c] = 3.0f（盘上常量）
PRELOAD_SCALE = u32f(0x447A0000)      # [0x6f95668c] = 1000.0f（盘上常量）
CORPSE_DEG2RAD = u32f(0x3C8EFA35)     # [0x6fb5943c]（盘上常量）


def ieee_duration(n):
    """SSE 参考模型：(float)(u32)n → * 0.1f → + 3.0f，每步就近舍入。"""
    return f32(f32(f32(float(n)) * TEXT_PER_CHAR) + TEXT_BASE)


def soft_duration(n):
    """截断软浮点参考模型。"""
    return soft_add_trunc(soft_mul_trunc(f32(float(n)), TEXT_PER_CHAR), TEXT_BASE)


def ftoui3_reference(x):
    """__ftoui3 参考模型：有限值→向零截断后取低 32 位（无符号回绕）；inf/nan → 0。"""
    if math.isnan(x) or math.isinf(x):
        return 0
    t = math.trunc(x)
    return t & 0xFFFFFFFF


def main():
    digest = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    print("Game.dll sha256 = %s  %s" % (digest, "OK" if digest == GAME_SHA256 else "MISMATCH(非标定目标)"))
    m = Machine(GAME_DLL)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    # CRT BSS 浮点常量：文件镜像为零，静态初始化器写入（摘录见 e0328-supp1-static-asm.txt）：
    #   0x6f001d80 or edx,-1 → [0x6fbb81d0]=-1.0f    0x6f001a30 xor edx,edx → [0x6fbb81d4]=0.0f
    #   0x6f001b35 mov edx,1 → [0x6fbb81d8]=1.0f     0x6f001be5 mov edx,2 → [0x6fbb81dc]=2.0f
    #   0x6f001c30 mov edx,3 → [0x6fbb81e0]=3.0f     0x6f001c25 mov edx,32 → [0x6fbb8238]=32.0f
    #   0x6f001a65 mov edx,100 → [0x6fbb8248]=100.0f
    #   0x6f017b90 mov edx,0x80 → [0x6fbede70]=128.0f   0x6f017ba0 mov edx,0x40 → [0x6fbede74]=64.0f
    m.wf(0x6FBB81D0, -1.0)
    m.wf(0x6FBB81D4, 0.0)
    m.wf(0x6FBB81D8, 1.0)
    m.wf(0x6FBB81DC, 2.0)
    m.wf(0x6FBB81E0, 3.0)
    m.wf(0x6FBB8238, 32.0)
    m.wf(0x6FBB8248, 100.0)
    m.wf(0x6FBEDE70, 128.0)
    m.wf(0x6FBEDE74, 64.0)
    m.set_import(("MSVCR120.dll", "_except1"), lambda mm, ab: (0, 0))
    results = []

    def chk(vid, ok, msg):
        results.append((vid, ok))
        print("  [%s] %s  %s" % ("PASS" if ok else "FAIL", vid, msg))

    # ---------------- A. __ftoui3 0x6f7712e0 ----------------
    print("== A. CRT float->unsigned 0x6f7712e0（xmm0 入 / eax 出）")
    p_in = m.alloc(4)
    stub = m.alloc(16)
    m.w(stub, b"\xf3\x0f\x10\x05" + struct.pack("<I", p_in)            # movss xmm0, [p_in]
        + b"\xe8" + struct.pack("<i", 0x6F7712E0 - (stub + 13)) + b"\xc3")   # call __ftoui3 ; ret
    ftol_vectors = [0.0, -0.0, 0.5, -0.5, 0.9999, 12.5, -3.9, 28.999998092651367, 2147483520.0,
                    2147483648.0, -2147483648.0, -2147483904.0, 1e10, -1e10, float("inf"), float("-inf"),
                    float("nan")]
    for k, x in enumerate(ftol_vectors, 1):
        m.w32(p_in, f32u(x))
        eax, _ = m.call(stub)
        got = eax & 0xFFFFFFFF
        want = ftoui3_reference(f32(x))
        chk("FTOUI-%02d" % k, got == want, "in=0x%08x -> eax=0x%08x  [参考=0x%08x]" % (f32u(x), got, want))

    # ---------------- B. PreloadEnd 0x6f1f2050 ----------------
    print("== B. PreloadEnd 0x6f1f2050：[mgr+0x10] = __ftoui3(timeout * 1000.0f)（mulss）")
    mgr = m.alloc(0x40)
    getter_calls = []

    def get_mgr(mm, ab):
        getter_calls.append(1)
        # 首调取管理器单例；其后（收尾迭代循环）返 0
        return 0, (mgr if len(getter_calls) == 1 else 0)

    m.add_func_hook(0x6F2141C0, get_mgr)
    m.add_func_hook(0x6F22BF50, lambda mm, ab: (0, 0))
    # 收尾循环 0x6f1f2080..90：`call 0x6f226580(ecx, -1)`；`je 0x6f1f2080`——返回 0 继续迭代、非 0 退出。
    m.add_func_hook(0x6F226580, lambda mm, ab: (1, 1))
    p_time = m.alloc(8)
    preload_vectors = [0.0, 1.0, 12.5, 2.5, 0.029, 0.001, 1000000.0, -1.0, 2147483.648, 0.0005, 3.3]
    for k, t in enumerate(preload_vectors, 1):
        getter_calls.clear()
        m.wf(p_time, t)
        m.call(0x6F1F2050, args=(p_time,))
        got = m.r32(mgr + 0x10)
        tf = f32(t)
        sse = ftoui3_reference(f32(tf * PRELOAD_SCALE))
        soft = ftoui3_reference(soft_mul_trunc(tf, PRELOAD_SCALE))
        side = "SSE" if got == sse and got != soft else ("SOFT" if got == soft and got != sse else "同值")
        print("    PRE-%02d timeout=%r -> 0x%08x   [SSE参考=0x%08x, 软浮点参考=0x%08x] 通道=%s" % (k, tf, got, sse, soft, side))
        chk("PRE-%02d" % k, got == sse, "PreloadEnd 与 SSE 参考一致（in=%r got=0x%08x sse=0x%08x soft=0x%08x）"
            % (tf, got, sse, soft))

    # ---------------- C. DisplayTextToPlayer 0x6f1dfce0 ----------------
    print("== C. DisplayTextToPlayer 0x6f1dfce0：duration = (float)(u32)strlen(msg)*0.1f + 3.0f（mulss/addss）")
    fake_player = m.alloc(0x100)
    m.add_func_hook(0x6F1D03D0, lambda mm, ab: (0, fake_player))       # 玩家句柄解析替身
    cstr_box = {}
    m.add_func_hook(0x6F1FBA20, lambda mm, ab: (0, cstr_box["p"]))     # 串句柄解析替身 → C 串

    def imp_sstrlen(mm, ab):
        # Storm!#506 串长（调用点 0x6f1dfd05 后无清栈 ⇒ 被调方自清 1 实参）
        p, n = mm.r32(ab), 0
        while mm.r(p + n, 1)[0]:
            n += 1
        return 1, n

    m.set_import(("Storm.dll", "#506"), imp_sstrlen)
    m.add_func_hook(0x6F249300, lambda mm, ab: (0, 0))                 # 非本地玩家：算完时长即退出
    dur_box = {}

    def grab_dur(mm):
        ebp = mm.mu.reg_read(xr.UC_X86_REG_EBP)
        dur_box["bits"] = mm.r32(ebp - 4)                              # [ebp-4] = movss 落盘的时长

    m.add_site_hook(0x6F1DFD37, grab_dur)
    px, py = m.alloc(8), m.alloc(8)
    m.wf(px, 0.0)
    m.wf(py, 0.0)
    msg_buf = m.alloc(1 << 21)
    lens = [0, 1, 2, 5, 7, 14, 15, 100, 255, 1000, 10000, 100000, (1 << 24) + 1]
    for k, n in enumerate(lens, 1):
        m.w(msg_buf, b"x" * n + b"\0")
        cstr_box["p"] = msg_buf
        m.call(0x6F1DFCE0, args=(0x30000001, px, py, 0x1))
        got = dur_box["bits"]
        sse = f32u(ieee_duration(n))
        soft = f32u(soft_duration(n))
        side = "SSE" if got == sse and got != soft else ("SOFT" if got == soft and got != sse else "同值")
        print("    TXT-%02d len=%d -> duration=0x%08x (%r)   [SSE参考=0x%08x, 软浮点参考=0x%08x] 通道=%s"
              % (k, n, got, u32f(got), sse, soft, side))
        chk("TXT-%02d" % k, got == sse, "DisplayTextToPlayer 时长与 SSE 参考一致（len=%d got=0x%08x sse=0x%08x soft=0x%08x）"
            % (n, got, sse, soft))

    # ---------------- D. CreateCorpse 0x6f1ddab0 ----------------
    print("== D. CreateCorpse 0x6f1ddab0：facing_rad = soft_mul(face_deg, 0x3c8efa35)（FUN_6f0527e0）")
    rad_box = {}

    def grab_rad(mm, ab):
        # 0x6f630f20(ecx=玩家序号, edx=unitId, 栈参: x, y, &[ebp-4] 弧度)：记弧度后替身返 0 → 原版早退
        rad_box["bits"] = mm.r32(mm.r32(ab + 8))
        return 3, 0

    m.add_func_hook(0x6F630F20, grab_rad)
    m.w32(fake_player + 0x30, 0)                                       # byte[player+0x30] = 玩家序号 0
    p_id, p_x, p_y, p_face = m.alloc(4), m.alloc(4), m.alloc(4), m.alloc(4)
    m.w32(p_id, 0x68666F6F)
    m.wf(p_x, 10.0)
    m.wf(p_y, 20.0)
    facing_vectors = [0.0, 90.0, 180.0, 270.0, 45.0, 360.0, 359.9, 123.456, -90.0, 1.5, 7.0]
    for k, deg in enumerate(facing_vectors, 1):
        m.wf(p_face, deg)
        m.call(0x6F1DDAB0, args=(0x30000001, p_id, p_x, p_y, p_face))
        got = rad_box["bits"]
        soft = f32u(soft_mul_trunc(f32(deg), CORPSE_DEG2RAD))
        ieee = f32u(f32(f32(deg) * CORPSE_DEG2RAD))
        side = "SOFT" if got == soft and got != ieee else ("IEEE" if got == ieee and got != soft else "同值")
        print("    CORPSE-%02d face=%r -> rad=0x%08x   [软浮点参考=0x%08x, IEEE参考=0x%08x] 通道=%s"
              % (k, f32(deg), got, soft, ieee, side))
        chk("CORPSE-%02d" % k, got == soft, "CreateCorpse 朝向与软浮点参考一致（face=%r got=0x%08x soft=0x%08x）"
            % (f32(deg), got, soft))

    n_ok = sum(1 for _, ok in results if ok)
    print("== 合计 %d/%d" % (n_ok, len(results)))


main()
