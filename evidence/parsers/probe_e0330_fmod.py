# probe_e0330_fmod.py -- E-0330 增补三（FMODEV，2026-12-04 纯取证窗）FUN_6f053df0 位级复核探针 v1
#   复用 uc_emu32.py 台架与 probe_e0328_um18_rng_emu.py 已验证软浮点加/乘模型；零桥、零 REA job、零 War3.exe 启动/attach。
#   对拍五节：
#     S) 静态钉形：0x6f053df0 体关键指令／0x6f053ff0 rcp 表法体／0x6f053b30 frac 体／0x6f052f30 f32→i32 截断转换器／
#        StartCore@0x6f0430d0 分块计数（int(dur) idiv int(120.0f)）与 fmod 调用站实参接线／OnExpire@0x6f043b70 尾段门
#     R) rcp 表法模型：真表字节（emu 视图 0x6f952fc0）+ 逐指令模型对 20000 随机 rcp 真字节执行全等；
#        软浮点乘/加/减模型对 2000 随机真字节复确认（承 E-0253 增补二）
#     V) fmod 验收向量谱：120s 边界与相邻位型／整倍数／250.5 邻位／连续分段尾／符号与恒等／退化域
#        ——真字节执行 vs 位级模型（全等）vs IEEE fmod（差异=非 IEEE 钉证）
#     D) 12 ULP 归因：250.5/120 全中间位型（rcp 值／商／frac／积）与误差贡献分解（Fraction 精确）
#     T) CAgentTimer 集成：ScheduleTimer 250.5/240.0/0.0/-150.0 四钉 + OnExpire 整倍数尾段到期门实测
#   用法：python -I evidence/parsers/probe_e0330_fmod.py [--write]
import hashlib
import math
import os
import random
import struct
import sys
from fractions import Fraction

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import capstone  # noqa: E402
from uc_emu32 import Machine, MAGIC, xr  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0330-fmod-vectors.txt")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

FMOD = 0x6F053DF0
RCP = 0x6F053FF0
FRACF = 0x6F053B30
MUL = 0x6F0527E0
SUB = 0x6F0528B0
ADD = 0x6F0529D0
F2I = 0x6F052F30
STARTCORE = 0x6F0430D0
SCHED = 0x6F892360
ONEXPIRE = 0x6F043B70
G_TIMER_MGR = 0x6FBB82BC
G_FLOAT_ZERO = 0x6FBB81D4
G_FLOAT_120 = 0x6FBB8324
G_EV_0 = 0x6FB59828
RCP_TABLE = 0x6F952FC0
TWO_PI_ADDR = 0x6FB5945C
VT_CAI_THREAD = 0x6FA6A42C
VT_FLOAT_STAT = 0x6F96FD80
VT_CAGENT_TIMER = 0x6F952AA0
G_WORLD = 0x6FBE4238

MASK32 = 0xFFFFFFFF

OUT, OK = [], []


def W(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W("  自检失败：%s" % msg)


def f2u(v):
    return struct.unpack("<I", struct.pack("<f", float(v)))[0]


def u2f(u):
    return struct.unpack("<f", struct.pack("<I", u & MASK32))[0]


def s32(v):
    v &= MASK32
    return v - (1 << 32) if v & 0x80000000 else v


# ---------------- 独立参考模型（承 probe_e0328_um18_rng_emu.py 已验证加/乘；rcp/frac 按 asm 逐句） ----------------
def soft_add_model(x, y):
    ex, ey = x & 0x7F800000, y & 0x7F800000
    if ex == 0:
        return y & MASK32
    if ey == 0:
        return x & MASK32
    ax = -1 if x & 0x80000000 else 0
    ay = -1 if y & 0x80000000 else 0
    sx = s32((((x & 0x7FFFFF) | 0x800000) << 1) ^ ax) - ax
    sy = s32((((y & 0x7FFFFF) | 0x800000) << 1) ^ ay) - ay
    d = s32(ey - ex)
    if d > 0:
        if d >= 0x0B800000:
            return y & MASK32
        big = ey
        sx >>= d >> 23
    else:
        if d <= -0x0B800000:
            return x & MASK32
        big = ex
        sy >>= (ex - ey) >> 23
    s = s32(sy + sx)
    if s == 0:
        return 0
    sign = s & 0x80000000
    m = abs(s)
    sh = (m.bit_length() - 1) - 23
    m = (m >> sh) if sh >= 0 else ((m << (-sh)) & MASK32)
    return (((((sh - 1) & MASK32) << 23) + big) & MASK32 | (m & 0x7FFFFF) | sign) & MASK32


def soft_sub_model(x, y):
    return soft_add_model(x, (y ^ 0x80000000) & MASK32)


def soft_mul_model(x, y):
    sign = (x ^ y) & 0x80000000
    ex, ey = x & 0x7F800000, y & 0x7F800000
    mx, my = x & 0x7FFFFF, y & 0x7FFFFF
    esi = (ex + ey - 0x3F800000) & MASK32
    gate = MASK32 if esi >= 0x800000 else 0
    if my == 0 or mx == 0:
        if ey == 0 or ex == 0:
            return 0
        return (esi | mx | my | sign) & gate
    p = (((mx | 0xFF800000) << 8) & MASK32) * (((my | 0xFF800000) << 8) & MASK32)
    hi = p >> 32
    b63 = hi >> 31
    hi >>= b63
    return ((((hi >> 7) & 0x7FFFFF) | (((b63 << 23) + esi) & MASK32) | sign) & gate) & MASK32


def soft_rcp_model(x, tbl):
    """0x6f053ff0 逐句：idx=m>>13；f=((m<<19)|(m<<6))>>13|(m<<19)；T[i]−hi32((T[i]−T[i+1])·f)−exp+0x7e800000。"""
    m = x & 0x7FFFFF
    idx = m >> 13
    base = tbl[idx]
    nxt = tbl[idx + 1]
    esi = (m << 19) & MASK32
    ecx = ((esi >> 13) | esi) & MASK32
    ecx = ((ecx >> 13) | esi) & MASK32
    prod = ((base - nxt) & MASK32) * ecx
    edi = (base - (prod >> 32)) & MASK32
    edi = (edi - (x & 0x7F800000)) & MASK32
    edi = (edi + 0x7E800000) & MASK32
    keep = MASK32 if ((edi - 0x800000) & MASK32) < 0x80000000 else 0
    return ((edi | (x & 0x80000000)) & keep) if keep else 0


def frac_model(q):
    """0x6f053b30 逐句：e<0 直返；e>=23 返 0；掩码 [23-e..31] 取整数部分位型后软减（Sterbenz 精确）。"""
    e = ((q >> 23) & 0xFF) - 127
    if e < 0:
        return q & MASK32
    if e >= 23:
        return 0
    k = e + 8
    mask = ((-(1 << 31)) >> k) & MASK32
    return soft_sub_model(q & MASK32, q & mask)


def fmod_model(x, y, tbl):
    """0x6f053df0 逐句：r=soft_mul(frac(soft_mul(x,rcp(|y|))),|y|)；r<=0 且 -|y|>=r 加 -|y|；r>0 且 r>=|y| 减 |y|。"""
    ay = y & 0x7FFFFFFF
    r = soft_rcp_model(ay, tbl)
    t = soft_mul_model(x & MASK32, r)
    f = frac_model(t)
    out = soft_mul_model(f, ay)
    if out == 0 or (out & 0x80000000):
        may = (ay ^ 0x80000000) & MASK32
        if not (u2f(may) < u2f(out)):
            out = soft_add_model(out, may)
    else:
        if not (u2f(out) < u2f(ay)):
            out = soft_sub_model(out, ay)
    return out


# ---------------- 静态反汇编 ----------------
def pe_sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((base + va, vsize, raw, rsize))
    return secs


def va2off(secs, va):
    for sva, vs, raw, rs in secs:
        if sva <= va < sva + min(vs, rs):
            return raw + (va - sva)
    return None


def disasm(secs, data, va, nbytes):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    off = va2off(secs, va)
    return list(md.disasm(data[off:off + nbytes], va))


def run_static(secs, data):
    W("\n================ Sec S 静态钉形 ================")
    ins_f = disasm(secs, data, FMOD, 0xB8)
    key = {ins.address: (ins.mnemonic, ins.op_str) for ins in ins_f}
    for addr, mn, op in (
        (0x6F053E08, "and", "esi, 0x7fffffff"),
        (0x6F053E11, "call", "0x6f053ff0"),
        (0x6F053E1B, "call", "0x6f0527e0"),
        (0x6F053E29, "call", "0x6f053b30"),
        (0x6F053E33, "call", "0x6f0527e0"),
        (0x6F053E3F, "mov", "dword ptr [ebx], eax"),
        (0x6F053E47, "je", "0x6f053e70"),
        (0x6F053E5C, "call", "0x6f0528b0"),
        (0x6F053E8F, "call", "0x6f0529d0"),
        (0x6F053EA0, "ret", "4"),
    ):
        got = key.get(addr)
        A(got == (mn, op), "0x%08x 期望 %s %s 实测 %s" % (addr, mn, op, got))
    W("  S1 0x6f053df0 十站关键指令全中（|x|清符→rcp→mul→frac→mul→零/夹回双臂→ret 4；72 条直线无环）")

    ins_r = disasm(secs, data, RCP, 0x70)
    rt = {ins.address: (ins.mnemonic, ins.op_str) for ins in ins_r}
    for addr, mn, op in (
        (0x6F054008, "shr", "edx, 0xd"),
        (0x6F054013, "mov", "edi, dword ptr [edx*4 + 0x6f952fc0]"),
        (0x6F05401C, "sub", "eax, dword ptr [edx*4 + 0x6f952fc4]"),
        (0x6F054028, "mul", "ecx"),
        (0x6F054034, "sub", "edi, edx"),
        (0x6F05403E, "add", "edi, 0x7e800000"),
        (0x6F054046, "lea", "eax, [edi - 0x800000]"),
        (0x6F05405D, "ret", ""),
    ):
        got = rt.get(addr)
        A(got == (mn, op), "rcp 0x%08x 期望 %s %s 实测 %s" % (addr, mn, op, got))
    W("  S2 0x6f053ff0 rcp 表法定形：idx=尾数>>13，表 u32 stride 4（base=T[i], next=T[i+1]），"
      "f=(m<<19) 链式 32 位分数，base−hi32((base−next)·f)−指数域+0x7e800000，下溢(<0x800000)清零臂")

    ins_c = disasm(secs, data, FRACF, 0x5A)
    ct = {ins.address: (ins.mnemonic, ins.op_str) for ins in ins_c}
    for addr, mn, op in (
        (0x6F053B3C, "shr", "ecx, 0x17"),
        (0x6F053B45, "sub", "ecx, 0x7f"),
        (0x6F053B54, "cmp", "ecx, 0x17"),
        (0x6F053B59, "add", "ecx, 8"),
        (0x6F053B61, "sar", "eax, cl"),
        (0x6F053B7C, "mov", "dword ptr [esi], 0"),
    ):
        got = ct.get(addr)
        A(got == (mn, op), "frac 0x%08x 期望 %s %s 实测 %s" % (addr, mn, op, got))
    W("  S3 0x6f053b30 frac 定形：e<0 直返／e>=23 返 0／0x80000000 sar (e+8)=掩码 [23-e..31] 取整部分位型→软减")

    ins_v = disasm(secs, data, F2I, 0x4A)
    vt = {ins.address: (ins.mnemonic, ins.op_str) for ins in ins_v}
    A(vt.get(0x6F052F3D) == ("cmp", "eax, 0x7f") and vt.get(0x6F052F42) == ("xor", "eax, eax")
      and vt.get(0x6F052F60) == ("shr", "edx, cl") and vt.get(0x6F052F71) == ("shl", "edx, cl"),
      "0x6f052f30 f32→i32 形不符：%s %s" % (vt.get(0x6F052F3D), vt.get(0x6F052F60)))
    W("  S4 0x6f052f30 f32→i32=纯位操作截断转换（exp<127→0； significand 移位；无 FPU、无舍入模式依赖）")

    ins_sc = disasm(secs, data, STARTCORE, 0x140)
    st = {ins.address: (ins.mnemonic, ins.op_str) for ins in ins_sc}
    checks = (
        (0x6F043110, "call", "0x6f052f30"),
        (0x6F043126, "idiv", "ecx"),
        (0x6F04312B, "lea", "ecx, [ebp + 0xc]"),
        (0x6F04312E, "push", "0x6fbb8324"),
        (0x6F043133, "mov", "word ptr [ebx + 0x14], ax"),
        (0x6F043137, "call", "0x6f053df0"),
        (0x6F043146, "mov", "dword ptr [ebx + 0x18], eax"),
        (0x6F043149, "mov", "word ptr [ebx + 0x16], cx"),
        (0x6F043150, "cmp", "ecx, 1"),
        (0x6F043153, "jb", "0x6f0431a9"),
        (0x6F043155, "or", "dword ptr [ebx + 0x10], 0x10"),
    )
    for addr, mn, op in checks:
        got = st.get(addr)
        A(got == (mn, op), "StartCore 0x%08x 期望 %s %s 实测 %s" % (addr, mn, op, got))
    W("  S5 StartCore 分块定谳：esi=int(dur)(0x6f052f30 截断)→eax=int(120.0f)→cdq/idiv 有符号整除→"
      "[+0x14]=ax(总块) [+0x16]=cx(余块)；fmod 调用站 ecx=&[ebp+0xc](出参槽复用) edx=dur_ptr 栈参=&0x6fbb8324；"
      "chunks>=1→bit4 0x10；chunks==0→清 bit4 步长=max(tail,0.0001f)")
    W("  S5a StartCore 头部（0x6f0430d0..0x6f0430fe）：无 dur 钳位——0.0001f 下界只作用于入队步长（max），"
      "负 dur<-120 时 idiv 商为负→word 0xFFFF 走分块路径（域界，Sec T 实测钉）")

    ins_oe = disasm(secs, data, ONEXPIRE, 0x140)
    ot = {ins.address: (ins.mnemonic, ins.op_str) for ins in ins_oe}
    for addr, mn, op in (
        (0x6F043BC1, "test", "cl, 0x10"),
        (0x6F043BCB, "add", "word ptr [edi + 0x16], si"),
        (0x6F043BD5, "movss", "xmm0, dword ptr [edi + 0x18]"),
        (0x6F043BDD, "comiss", "xmm0, dword ptr [0x6fbb81d4]"),
        (0x6F043BE4, "jb", "0x6f043c20"),
        (0x6F043BF2, "or", "dword ptr [eax + 0x10], 0x10000"),
        (0x6F043C04, "call", "0x6f043260"),
    ):
        got = ot.get(addr)
        A(got == (mn, op), "OnExpire 0x%08x 期望 %s %s 实测 %s" % (addr, mn, op, got))
    W("  S6 OnExpire 尾段门定谳：bit4 分支内 rem(+0x16) 减 1；归零→comiss tail(+0x18) vs 0.0f，"
      "tail<0.0f→直接走 fire 面（不排余段）；tail>=0.0f→旧节点 |=0x10000、清 bit4、0x6f043260 排余段（内含 max(tail,0.0001f)）")


# ---------------- Sec R：rcp 表法模型 + 软浮点原语复确认 ----------------
def new_machine():
    m = Machine(GAME_DLL)
    m.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
    m.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
    m.mu.mem_map(0, 0x1000)
    m.w32(0, 0xFFFFFFFF)
    # CRT 初始化器写的 BSS 浮点常量（本机不跑 CRT init，按 E-0330 T 班同款显式供给）
    m.w32(G_FLOAT_ZERO, 0)
    m.w32(G_FLOAT_120, f2u(120.0))
    m.w32(0x6FB59394, 0x38D1B717)
    m.w32(TWO_PI_ADDR, 0x40C90FDB)
    m.add_func_hook(0x6F771125, lambda mm, ab: (0, mm.mu.reg_read(xr.UC_X86_REG_EAX)))
    return m


def op3(m, entry, x, y, bufs):
    px, py, pd = bufs
    m.w32(px, x & MASK32)
    m.w32(py, y & MASK32)
    m.call(entry, args=(py,), ecx=pd, edx=px)
    return m.r32(pd)


def run_rcp(m):
    W("\n================ Sec R rcp 表法模型与软浮点原语复确认 ================")
    tbl = list(struct.unpack_from("<%dI" % 1025, m.mu.mem_read(RCP_TABLE, 1025 * 4)))
    W("  R1 rcp 表 emu 视图 0x6f952fc0 起 1025×u32（4100B）：[0]=0x%08x [1]=0x%08x [1023]=0x%08x [1024]=0x%08x"
      % (tbl[0], tbl[1], tbl[1023], tbl[1024]))
    A(tbl[0] == 0x00800000 and tbl[1] == 0x007fc011 and tbl[1024] == 0,
      "rcp 表钉值异常：[0]=0x%08x [1]=0x%08x [1024]=0x%08x" % (tbl[0], tbl[1], tbl[1024]))

    rng = random.Random(0x60F3DF0)
    bufs = (m.alloc(4), m.alloc(4), m.alloc(4))
    n = 20000
    bad = 0
    bad_rows = []
    for i in range(n):
        e = rng.randint(-30, 30)
        xbits = (f2u(math.ldexp(rng.uniform(1.0, 2.0), e))) | (MASK32 if rng.random() < 0.5 else 0)
        xbits &= MASK32
        m.w32(bufs[0], xbits)
        m.call(RCP, ecx=bufs[2], edx=bufs[0])
        got = m.r32(bufs[2])
        exp = soft_rcp_model(xbits, tbl)
        if got != exp:
            bad += 1
            if len(bad_rows) < 5:
                bad_rows.append((xbits, got, exp))
    A(bad == 0, "rcp 模型 20000 对不符 %d 例，首例 %s" % (bad, bad_rows))
    W("  R2 rcp 逐指令模型 vs 真字节 20000/20000 全等（随机源 0x60F3DF0，指数域 [-30,30] 正负各半）")

    n2 = 2000
    ba = bm = 0
    for i in range(n2):
        xb = f2u(math.ldexp(rng.uniform(1.0, 2.0), rng.randint(-30, 30))) & MASK32
        yb = f2u(math.ldexp(rng.uniform(1.0, 2.0), rng.randint(-30, 30))) & MASK32
        if rng.random() < 0.5:
            xb ^= 0x80000000
        if rng.random() < 0.5:
            yb ^= 0x80000000
        ra = op3(m, ADD, xb, yb, bufs)
        rm = op3(m, MUL, xb, yb, bufs)
        ba += ra != soft_add_model(xb, yb)
        bm += rm != soft_mul_model(xb, yb)
    A(ba == 0 and bm == 0, "软浮点加/乘模型复确认不符 %d/%d" % (ba, bm))
    rs = op3(m, SUB, f2u(120.0), f2u(117.0), bufs)
    A(rs == soft_sub_model(f2u(120.0), f2u(117.0)) and rs == f2u(3.0), "soft_sub 120-117 抽测不符 0x%08x" % rs)
    W("  R3 加/减/乘模型 vs 真字节 %d 对全等（承 E-0253 增补二谱）＋soft_sub(120,117)=3.0f 抽测" % n2)
    return tbl


# ---------------- Sec V：fmod 验收向量谱 ----------------
def u_adj(bits, k):
    """同指数域内 ±k mantissa ulp 的相邻位型。"""
    return (bits + k) & MASK32


def run_vectors(m, tbl):
    W("\n================ Sec V fmod 验收向量谱（真字节 vs 位级模型 vs IEEE） ================")
    bufs = (m.alloc(4), m.alloc(4), m.alloc(4))

    def call_fmod(xb, yb):
        m.w32(bufs[0], xb & MASK32)
        m.w32(bufs[1], yb & MASK32)
        m.call(FMOD, args=(bufs[1],), ecx=bufs[2], edx=bufs[0])
        return m.r32(bufs[2])

    y120 = f2u(120.0)
    two_pi = m.r32(TWO_PI_ADDR)
    W("  V0 常量：120.0f=0x%08x（[0x6fbb8324] emu 视图） 2π=0x%08x（[0x6fb5945c]）" % (m.r32(G_FLOAT_120), two_pi))
    A(m.r32(G_FLOAT_120) == y120, "[0x6fbb8324] emu 视图非 120.0f")

    vecs = [("V1 核钉", "250.5/120", f2u(250.5), y120, 0x4128000C)]
    b120 = f2u(120.0)
    for k in (1, 2):
        vecs.append(("V2 边界邻位", "120%+dulp/120" % k, u_adj(b120, k), y120, None))
        vecs.append(("V2 边界邻位", "120%+dulp/120" % (-k), u_adj(b120, -k), y120, None))
    b240 = f2u(240.0)
    vecs.append(("V2 边界邻位", "240.0/120", b240, y120, None))
    vecs.append(("V2 边界邻位", "240+1ulp/120", u_adj(b240, 1), y120, None))
    vecs.append(("V2 边界邻位", "240-1ulp/120", u_adj(b240, -1), y120, None))
    for k in list(range(1, 13)) + [15, 16, 20, 24, 30, 48, 100, 500]:
        vecs.append(("V3 整倍数", "%d*120/120" % k, f2u(120.0 * k), y120, None))
    b250 = f2u(250.5)
    for k in (1, 2, -1, -2):
        vecs.append(("V4 250.5邻位", "250.5%+dulp/120" % k, u_adj(b250, k), y120, None))
    vecs.append(("V4 250.5邻位", "250.501/120", f2u(250.501), y120, None))
    vecs.append(("V4 250.5邻位", "250.499/120", f2u(250.499), y120, None))
    for d in (121.0, 121.5, 180.0, 180.5, 240.5, 300.0, 300.5, 360.0, 360.25,
              480.0, 600.0, 600.5, 900.0, 1200.0, 1800.0, 3600.0, 7200.0, 300000.0):
        vecs.append(("V5 连续分段尾", "%g/120" % d, f2u(d), y120, None))
    vecs += [
        ("V6 符号", "-250.5/120", f2u(-250.5), y120, None),
        ("V6 符号", "-120.0/120", f2u(-120.0), y120, None),
        ("V6 符号", "-240.0/120", f2u(-240.0), y120, None),
        ("V6 恒等", "90.0/120", f2u(90.0), y120, None),
        ("V6 恒等", "-90.0/120", f2u(-90.0), y120, None),
        ("V6 恒等", "60.0/120", f2u(60.0), y120, None),
        ("V6 恒等", "0.0001/120", 0x38D1B717, y120, None),
        ("V6 零", "0.0/120", 0, y120, None),
        ("V6 零", "-0.0/120", 0x80000000, y120, None),
        ("V6 负模", "250.5/-120", f2u(250.5), f2u(-120.0), None),
        ("V7 域界", "1e10/120", f2u(1e10), y120, None),
        ("V7 域界", "1e30/120", f2u(1e30), y120, None),
        ("V7 域界", "0.5/120", f2u(0.5), y120, None),
        ("V7 域界", "5.0/0.0001", f2u(5.0), 0x38D1B717, None),
        ("V7 域界", "300000/0.0001", f2u(300000.0), 0x38D1B717, None),
        ("V7 域界", "5.0/0.0", f2u(5.0), 0, None),
        ("V7 交叉E-0250", "100/2pi", f2u(100.0), two_pi, 0x40B81245),
        ("V7 交叉E-0250", "-7/2pi", f2u(-7.0), two_pi, 0xBF378137),
        ("V7 交叉E-0328", "4224.0/128", f2u(4224.0), f2u(128.0), None),
        ("V7 交叉E-0328", "4161.0/128", f2u(4161.0), f2u(128.0), None),
    ]

    n_model_bad = n_ieee_diff = n_sign_bad = n_range_bad = 0
    for tag, label, xb, yb, pin in vecs:
        got = call_fmod(xb, yb)
        mdl = fmod_model(xb, yb, tbl)
        if pin is not None:
            A(got == pin, "%s %s 真字节 0x%08x != 钉值 0x%08x" % (tag, label, got, pin))
        if got != mdl:
            n_model_bad += 1
            W("  模型失配 %s %s：真字节 0x%08x 模型 0x%08x" % (tag, label, got, mdl))
        ieee = None if u2f(yb) == 0.0 else math.fmod(u2f(xb), u2f(yb))
        if ieee is None:
            if got not in (0, 0x80000000):
                n_ieee_diff += 1
        elif got != f2u(ieee):
            n_ieee_diff += 1
        r_f = u2f(got)
        ay_f = u2f(yb & 0x7FFFFFFF)
        if ay_f > 0.0 and abs(r_f) >= ay_f:
            n_range_bad += 1
            W("  越界 %s %s：|out|=%g >= |y|=%g" % (tag, label, r_f, ay_f))
        if u2f(xb) != 0.0 and r_f != 0.0 and ((got >> 31) != (xb >> 31)):
            n_sign_bad += 1
            W("  符号失配 %s %s" % (tag, label))
    A(n_model_bad == 0, "模型 vs 真字节失配 %d 例" % n_model_bad)
    A(n_range_bad == 0, "越界 %d 例" % n_range_bad)
    A(n_sign_bad == 0, "非零结果符号失配 %d 例" % n_sign_bad)
    A(n_ieee_diff > 0, "向量谱与 IEEE 全等？异常（预期非 IEEE）")
    W("  V 全谱 %d 向量：真字节=位级模型 100%%；|out|<|y| 全谱成立；非零结果符号=x 符号成立；"
      "与 IEEE 位型不符 %d 例（截断式软浮点钉证）" % (len(vecs), n_ieee_diff))
    for tag, label, xb, yb, _ in vecs:
        got = call_fmod(xb, yb)
        ieee = "undefined" if u2f(yb) == 0.0 else "%+.7f" % math.fmod(u2f(xb), u2f(yb))
        W("    %-10s %-16s = 0x%08x (%+.7f)  ieee=%s" % (tag, label, got, u2f(got), ieee))
    return vecs


# ---------------- Sec D：12 ULP 归因 ----------------
def run_attribution(m, tbl):
    W("\n================ Sec D 12 ULP 归因（250.5/120.0） ================")
    bufs = (m.alloc(4), m.alloc(4), m.alloc(4))
    x, y = f2u(250.5), f2u(120.0)
    ay = y & 0x7FFFFFFF
    m.w32(bufs[0], ay)
    m.call(RCP, ecx=bufs[2], edx=bufs[0])
    r_bits = m.r32(bufs[2])
    A(r_bits == soft_rcp_model(ay, tbl), "rcp(120) 真字节 0x%08x != 模型" % r_bits)
    t_bits = soft_mul_model(x, r_bits)
    f_bits = frac_model(t_bits)
    r2_bits = soft_mul_model(f_bits, ay)
    fin = fmod_model(x, y, tbl)
    A(fin == r2_bits == 0x4128000C, "中间位型链推不出钉值 0x%08x" % fin)

    F = Fraction
    r_val, t_val, f_val, r2_val = F(u2f(r_bits)), F(u2f(t_bits)), F(u2f(f_bits)), F(u2f(r2_bits))
    q_true = F(2505, 10) / 120
    rcp_true = F(1, 120)
    c1 = (t_val - q_true) * 120
    c2 = r2_val - f_val * 120
    total = r2_val - F(105, 10)
    A(c1 + c2 == total, "贡献分解不闭合：%s + %s != %s" % (c1, c2, total))
    ulp105 = F(1, 1 << 20)
    W("  D1 rcp(120.0f)=0x%08x（%.9f；真值 %s；相对差 %+.3e）" % (
        r_bits, u2f(r_bits), float(rcp_true), float((r_val - rcp_true) / rcp_true)))
    W("  D2 q=soft_mul(250.5,rcp)=0x%08x（%.9f；真商 %s）" % (t_bits, u2f(t_bits), float(q_true)))
    W("  D3 frac(q)=0x%08x（%.9f）——位掩码+Sterbenz 精确，无舍入" % (f_bits, u2f(f_bits)))
    W("  D4 r=soft_mul(frac,120)=0x%08x（%.9f；IEEE 10.5=0x41280000）" % (r2_bits, u2f(r2_bits)))
    W("  D5 误差分解（单位=ulp(10.5)=2^-20）：商偏差(rcp+截断乘) %+.3f、尾乘截断 %+.3f、合计 %+.3f（=尾数 0xC=12 ulp）"
      % (float(c1 / ulp105), float(c2 / ulp105), float(total / ulp105)))
    W("  D6 归因：12 ulp 全部来自 q=soft_mul(250.5, rcp_table(120)) 的商偏差（rcp 表插值近似 × 24 位截断乘），"
      "frac 与尾乘自身舍入仅贡献 <1 ulp；产品 soft_sub(250.5−2·120)=10.5 精确，缺商偏差项——替换点=按本模型复算商")


# ---------------- Sec T：CAgentTimer 集成 ----------------
def run_timer(m):
    W("\n================ Sec T CAgentTimer 集成（ScheduleTimer 路径） ================")
    world = m.alloc(0x400)
    m.w32(world + 0x3E0, 1)
    m.w32(G_WORLD, world)
    tmgr = m.alloc(0x80)
    fam1 = m.alloc(0x80)
    fam2 = m.alloc(0x80)
    m.w32(tmgr + 0x08, 1)
    m.w32(tmgr + 0x40, fam1)
    m.w32(tmgr + 0x44, fam2)
    m.wf(fam1 + 0x40, 10.0)
    m.w32(fam1 + 0x50, 100)
    m.w32(G_TIMER_MGR, tmgr)
    ai_p = m.alloc(0x400)
    m.w32(ai_p + 0x1D8, 0)

    ins_rec, runs = [], []

    def h_aiplayer(mm, ab):
        # 0x6f044150：按 ecx 处线程 vm-id 对（th+0x2c）返回所属 CAiPlayer（承 drive 班同款钩法）
        return 0, ai_p

    def h_sp(mm, ab):
        out = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        obj = mm.r32(ab)
        mm.w32(out, obj)
        if obj:
            mm.w32(obj + 4, mm.r32(obj + 4) + 1)
        return 1, out

    node_pool = [m.alloc(0x40) for _ in range(16)]
    node_idx = [0]

    def h_tins(mm, ab):
        fam = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        t_obj, eid_ptr, step_bits, dl_ptr, seq = mm.r32(ab, 5)
        nd = node_pool[node_idx[0]]
        node_idx[0] += 1
        m.w32(nd + 0x0C, fam)
        m.w32(nd + 0x10, 0)
        m.w32(nd + 0x12, 0)
        m.w32(nd + 0x18, t_obj)
        m.w32(nd + 0x1C, mm.r32(eid_ptr))
        ins_rec.append((fam, t_obj, mm.r32(eid_ptr), step_bits, mm.rf(dl_ptr), seq, nd))
        return 5, nd

    m.add_func_hook(0x6F037CA0, h_sp)
    m.add_func_hook(0x6F038AD0, lambda mm, ab: (0, 0x41497472))
    m.add_func_hook(0x6F02FBF0, lambda mm, ab: (0, 1))
    m.add_func_hook(0x6F044150, h_aiplayer)
    m.add_func_hook(0x6F043670, h_tins)
    # 0x6f043260（排余量体）不钩——真体在内部做 max(tail,0.0001f) 与 now+step 软加，尾段步长经 h_tins 记录
    m.add_func_hook(0x6F890960, lambda mm, ab: (runs.append(mm.mu.reg_read(xr.UC_X86_REG_ECX)) or 0, 0))

    def mk_thread():
        th = m.alloc(0x80)
        m.w32(th + 0x00, VT_CAI_THREAD)
        m.w32(th + 0x04, 5)
        m.w32(th + 0x24, VT_FLOAT_STAT)
        m.w32(th + 0x2C, 0x301, 0x302)
        m.w32(th + 0x44, VT_CAGENT_TIMER)
        return th

    def arm(th, dur):
        db = m.alloc(0x10)
        m.wf(db, dur)
        m.call(SCHED, args=(db,), ecx=th)
        return ins_rec[-1], db

    th2 = mk_thread()
    (fam, tobj, eid, sbits, dl, seq, nd), _ = arm(th2, 250.5)
    chunks_tot = m.r32(th2 + 0x44 + 0x14) & 0xFFFF
    chunks_rem = (m.r32(th2 + 0x44 + 0x14) >> 16) & 0xFFFF
    tail_bits = m.r32(th2 + 0x44 + 0x18)
    A(chunks_tot == 2 and chunks_rem == 2 and tail_bits == 0x4128000C and sbits == f2u(120.0)
      and dl == 130.0 and eid == 0xD01BF and (m.r32(th2 + 0x44 + 0x10) & 0x10) != 0,
      "Ta 250.5 分块不符：tot=%d rem=%d tail=0x%08x step=0x%08x dl=%s" % (chunks_tot, chunks_rem, tail_bits, sbits, dl))
    W("  T1 Ta ScheduleTimer(250.5s)：chunks=2/2、tail=0x4128000c(10.5000114s)、首段=120.0s、dl=130.0、bit4 置——"
      "与 E-0330 T03 钉值同（独立复跑）")

    th3 = mk_thread()
    ins_rec.clear()
    arm(th3, 240.0)
    t3_tot = m.r32(th3 + 0x44 + 0x14) & 0xFFFF
    t3_tail = m.r32(th3 + 0x44 + 0x18)
    nd3 = ins_rec[-1][6]
    A(t3_tot == 2, "Tb 240.0 chunks=%d" % t3_tot)
    n_before = len(ins_rec)
    runs.clear()
    m.call(ONEXPIRE, args=(nd3,), ecx=th3 + 0x44)
    m.call(ONEXPIRE, args=(nd3,), ecx=th3 + 0x44)
    fired = len(runs)
    tail_neg = (t3_tail & 0x80000000) != 0
    if tail_neg:
        A(fired == 1 and len(ins_rec) == n_before,
          "Tb 240.0（tail<0 预期末段直接 fire）：fired=%d resched=%d" % (fired, len(ins_rec) - n_before))
        W("  T2 Tb ScheduleTimer(240.0s)：chunks=2、tail=0x%08x（%.9f，负）→第2次到期走 fire 面不排余段（门 comiss<0.0f 生效）"
          % (t3_tail, u2f(t3_tail)))
    else:
        tail_step = ins_rec[-1][3] if len(ins_rec) > n_before else None
        A(fired == 0 and len(ins_rec) == n_before + 1 and tail_step == max(t3_tail, 0x38D1B717),
          "Tb 240.0（tail>=0 预期排余段）：fired=%d resched=%d step=%s" % (fired, len(ins_rec) - n_before, hex(tail_step or 0)))
        W("  T2 Tb ScheduleTimer(240.0s)：chunks=2、tail=0x%08x（%.9f，非负）→第2次到期经 0x6f043260 排余段，"
          "步长=max(tail,0.0001f)=0x%08x（整倍数尾 +0.0 → 排 0.0001f 微段，到期门 comiss>=0.0f 放行）"
          % (t3_tail, u2f(t3_tail), tail_step))

    th4 = mk_thread()
    arm(th4, 0.0)
    A((m.r32(th4 + 0x44 + 0x14) & 0xFFFF) == 0 and m.r32(th4 + 0x44 + 0x18) == 0
      and ins_rec[-1][3] == 0x38D1B717, "Tc 0.0 钳位不符 step=0x%08x" % ins_rec[-1][3])
    W("  T3 Tc ScheduleTimer(0.0s)：chunks=0/0、tail=0、步长=max(0,0.0001f)=0x38d1b717（与 E-0330 T02 同）")

    th5 = mk_thread()
    ins_rec.clear()
    arm(th5, -150.0)
    c5 = m.r32(th5 + 0x44 + 0x14) & 0xFFFF
    t5 = m.r32(th5 + 0x44 + 0x18)
    A(c5 == 0xFFFF and ((m.r32(th5 + 0x44 + 0x14) >> 16) & 0xFFFF) == 0xFFFF
      and ins_rec[-1][3] == f2u(120.0) and (t5 & 0x80000000) != 0,
      "Td -150 域界不符：chunks=0x%04x step=0x%08x tail=0x%08x" % (c5, ins_rec[-1][3], t5))
    W("  T4 Td ScheduleTimer(-150.0s)：int(-150)/120=idiv 商 -1→word 0xFFFF 走分块路径（无符号比较 65535>=1），"
      "首段=120.0s、tail=0x%08x（%.1f，负→到期后不排余段）——负 dur<-120 域界实测钉（合同域外，仅供边界认知）"
      % (t5, u2f(t5)))


# ---------------- main ----------------
def main():
    write = "--write" in sys.argv
    data = open(GAME_DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    secs = pe_sections(data)
    W("probe_e0330_fmod v1（unicorn 真字节执行台＋capstone 静态；Game.dll 真字节）")
    W("Game.dll sha256 %s" % sha)
    A(sha == GAME_SHA, "Game.dll sha256 不符基线")

    m = new_machine()
    run_static(secs, data)
    tbl = run_rcp(m)
    run_vectors(m, tbl)
    run_attribution(m, tbl)
    run_timer(m)

    W("\n================ 自检汇总 ================")
    W("自检通过 %d / %d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    h = hashlib.sha256(body.encode("utf-8")).hexdigest()
    full = body + ("输出 sha256 %s\n" % h)
    if not all(OK):
        sys.stdout.write(full)
        sys.exit(3)
    if write:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(full)
        print("Wrote %s (%d lines, %d/%d PASS, sha256=%s)" % (SUMMARY_OUT, len(OUT) + 2, sum(OK), len(OK), h))
    else:
        sys.stdout.write(full)


if __name__ == "__main__":
    main()
