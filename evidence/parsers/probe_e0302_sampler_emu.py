# probe_e0302_sampler_emu.py -- E-0302 增补·采样核「真实字节执行」对拍手写模型（v1，2026-11-27 菜单台账第 56 轮续作·取证窗 T3）
#   动机：第 56 轮增补的事实⑥–⑨（帧范围闭区间、采样支路全表、全局钟、四元数分量序）是「读 asm → 手写」的结论；
#   按项目通用纪律（2026-11-27）须让机器从同一段指令流重新导出并对拍。本件用 uc_emu32（unicorn）在合成对象上
#   执行 Game.dll 的真实函数体，与两套独立 Python 模型逐点对拍：
#     M1「登记原式」＝e0302.md 第 56 轮增补节文字的逐条转写；
#     M2「修正式」  ＝按执行结果修正后的模型。
#   不符点回 asm 裁定：M1 错 ⇒ 勘正证据档；M2 仍有不符 ⇒ 继续查（不得改钉值转绿）。
# 执行体（Game.dll 首选基址直映射，零桥、零进程）：
#   FUN_6f78a090 帧范围构造体（经 Storm!#401 分配替身）／FUN_6f77a940 标量采样器（→FUN_6f789eb0 定位、
#   FUN_6f77a720 分派）／FUN_6f77aad0 节点 vec3／FUN_6f77ae30 节点四元数（→FUN_6f883ca0 slerp、
#   FUN_6f883fa0 squad；CRT `_libm_sse2_{sqrt,sin}_precise` 与 x87 内联 `_CIatan2` 以替身承载）／
#   FUN_6f1aac70 四元数施加（→FUN_6f1aa2b0 排布）。
# 结论（读数见 evidence/summaries/e0302-sampler-emu.txt，登记见 e0302.md 第 56 轮续作增补节）：修正式 M2 与引擎 0 不符
#   （三族两支各 3000 例）；登记原式 M1 的不符点即第 56 轮文字的勘正项——
#   ① 帧范围：键游标跨序列只进不退，共享端点键只归前驱序列（非「亦属后继序列」）；
#   ② 标量族末键后同样回绕首键并沿回绕段插值（非「尾保持、无回绕」）；
#   ③ 全局支：重扫后帧内分＝time_g−t(重扫前的帧＝首键)；回绕跨度加的是节点当前序列长，不是全局时长；
#   ④ 定位槽钳位发生在已求值旗「清」的首遍，旗置位后信任缓存；全局支不钳位；
#   ⑤ 四元数施加 this ← S·this（this＝12 浮点行主序 3×4），S 的 9 元数列＝按 (x,y,z,w) 读的标准旋转阵；
#   ⑥ 四元数 lt=2＝squad(a.outTan, b.inTan)，lt≥3 不写；
#   ⑦ 动画对象（HANIM）+0x54 bit0x80＝构造期常量（主工厂无条件走 0x80 变体、无 or 写站、Reset 只清 0x41）
#      ⇒ 全局序列钟对一切经此工厂建的模型成立（E-0302 第 56 轮未决①闭）。
# 确定性：固定种子；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0302_sampler_emu.py <Game.dll> <输出摘要.txt>
# 依赖：uc_emu32（unicorn 2.1.4）；capstone（仅 G 节回溯反汇编调用站实参）。
import contextlib
import hashlib
import importlib.util
import io
import math
import random
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)     # 仅 G 节回溯反汇编用（调用站实参）


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


uc = _load("uc_emu32")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
GSEQ_NONE = 0xFFFFFFFF
E = {"range": 0x6F78A090, "scalar": 0x6F77A940, "vec3": 0x6F77AAD0, "quat": 0x6F77AE30, "qmat": 0x6F1AAC70}
STRIDE = {"scalar": 0x10, "vec3": 0x28, "quat": 0x34}
DIM = {"scalar": 1, "vec3": 3, "quat": 4}
N_CASES = 3000          # 每族每支随机例数
SENTINEL = 12345.0      # 出参预置哨兵（引擎未写即保持）


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def fbits(x):
    return "0x%08x" % struct.unpack("<I", struct.pack("<f", x))[0]


# =====================================================================================================================
# 一、合成对象（布局取自 e0303_keyrange_extract.py 的逐指令断言）
# =====================================================================================================================
class World:
    def __init__(self, m):
        self.m = m
        self.node = m.alloc(0x100)
        self.data = m.alloc(0x100)
        self.ctx = m.alloc(0x80)
        self.secrecs = m.alloc(0x8c * 8)       # 数据段+0x18：序列记录 {+0 start,+4 end}，0x8c 步
        self.gdur = m.alloc(64)                # 数据段+0x20：全局序列时长表
        self.gtime = m.alloc(64)               # 节点+0x5c：全局序列时间数组
        self.srects = m.alloc(0x10 * 8)        # 节点+8：逐序列 0x10 步记录（+0=当前时刻，绝对轴）
        self.slot = m.alloc(16)                # 定位槽 {+0 帧 a,+4 帧 b,+8 帧内分（整数）}
        self.out = m.alloc(64)
        self.dflt = m.alloc(16)
        m.w32(self.ctx, self.node, self.data)
        m.w32(self.node + 8, self.srects)
        m.w32(self.node + 0x5C, self.gtime)
        m.w32(self.data + 0x18, self.secrecs)
        m.w32(self.data + 0x20, self.gdur)
        names = {slot: (dll, nm) for dll, nm, slot, _ in m.imports}
        m.install_engine_alloc(names[m.r32(0x6F120628 + 2)], names[m.r32(0x6F1205CE + 2)])
        m.install_msvcr_math()
        m.add_site_hook(0x6F883E96, self._ci_atan2_site)
        m.add_site_hook(0x6F883EC2, self._skip_fstp)

    @staticmethod
    def _ci_atan2_site(m):
        """FUN_6f883ca0 一般路径（dot<0.9）：0x6f883e96..0x6f883eab＝`fld [esp+0x10]（sin_o,double）；cvtps2pd xmm0,[esp+8]（dot）；
        movsd；fld；call _CIatan2（x87 内联：ST0←atan2(ST1,ST0) 并弹栈）`。替身：omega=atan2(sin_o,dot) 直接写入 [esp+8]，
        跳到 0x6f883eac（call 的下一条）；x87 栈不压。"""
        esp = m.mu.reg_read(uc.xr.UC_X86_REG_ESP)
        sin_o = struct.unpack("<d", m.r(esp + 0x10, 8))[0]
        dot = m.rf(esp + 8)
        m.wf(esp + 8, math.atan2(sin_o, dot))
        m.mu.reg_write(uc.xr.UC_X86_REG_EIP, 0x6F883EAC)

    @staticmethod
    def _skip_fstp(m):
        """同路径 0x6f883ec2＝`fstp dword [esp+8]`（原意把 _CIatan2 留在 ST0 的 omega 弹到 [esp+8]）——omega 已由上一替身写入，
        且 x87 栈未压，此条跳过（0x6f883ec6 起 `movss [esp+0x10], xmm0`＝1/sin_o 落位）。"""
        m.mu.reg_write(uc.xr.UC_X86_REG_EIP, 0x6F883EC6)

    def setup(self, seqs, seq_idx, time, flags, durs=(), gtimes=()):
        m = self.m
        for i, (s, e) in enumerate(seqs):
            m.w32(self.secrecs + 0x8c * i, s, e)
        m.w32(self.data + 0x1C, len(seqs))
        m.w32(self.srects + 0x10 * seq_idx, time)
        m.w32(self.node + 0x54, flags)
        m.w32(self.node + 0x58, seq_idx)
        if durs:
            m.w32(self.gdur, *durs)
            m.w32(self.gtime, *gtimes)
        m.w32(self.node + 0x60, len(durs))

    def track(self, fam, lt, gseq, keys):
        """键记录 {time i32, 值 dim×f32, inTan dim×f32, outTan dim×f32}；轨 {+0 键基,+4 键数,+8 步长,+c 逐序列域,
        +10 序列数,+14 全局号,+18 插值类型}。非全局轨的逐序列域由引擎 FUN_6f78a090 自建。"""
        m = self.m
        stride = STRIDE[fam]
        d = DIM[fam]
        trk = m.alloc(0x20)
        base = m.alloc(stride * (len(keys) + 1))
        for i, k in enumerate(keys):
            a = base + stride * i
            z = (0.0,) * d
            m.w32(a, k[0])
            m.wf(a + 4, *k[1])
            m.wf(a + 4 + 4 * d, *(k[2] if len(k) > 2 and k[2] is not None else z))
            m.wf(a + 4 + 8 * d, *(k[3] if len(k) > 3 and k[3] is not None else z))
        m.w32(trk, base, len(keys), stride, 0, 0, gseq, lt)
        if gseq == GSEQ_NONE:
            m.call(E["range"], args=(self.data + 0x18,), ecx=trk)
        return trk

    def ranges(self, trk):
        m = self.m
        n = m.r32(trk + 0x10)
        if n == 0:
            return None
        p = m.r32(trk + 0xC)
        return [(m.r32(p + 8 * i), m.r32(p + 8 * i + 4)) for i in range(n)]

    def set_flags(self, flags):
        self.m.w32(self.node + 0x54, flags)

    def sample(self, fam, trk, slot_a=None, slot_b=None, default=0.0):
        """跑一次采样器。返回 (ret, out 浮点列表, 槽 [a,b,num])。out 预置哨兵；槽在给出 slot_a 时复位为 (a,b,0)，
        否则沿用上一次留下的槽（旗标置位后的「信任缓存」遍）。"""
        m = self.m
        if slot_a is not None:
            m.w32(self.slot, slot_a, slot_b, 0)
        m.wf(self.out, *([SENTINEL] * 4))
        if fam == "scalar":
            m.wf(self.dflt, default)
            ret, _ = m.call(E["scalar"], args=(self.ctx, self.slot, self.dflt, self.out), ecx=trk)
        elif fam == "vec3":
            ret, _ = m.call(E["vec3"], args=(self.slot, self.out, struct.unpack("<I", struct.pack("<f", default))[0]),
                            ecx=trk, edx=self.ctx)
        else:
            ret, _ = m.call(E["quat"], args=(self.slot, self.out), ecx=trk, edx=self.ctx)
        return ret, m.rf(self.out, DIM[fam]), m.r32(self.slot, 3)


# =====================================================================================================================
# 二、独立 Python 模型（float64；与引擎执行互为独立通道）
# =====================================================================================================================
def rng_scan(keys, s, e, closed=True):
    """逐序列独立扫描：域={键 | s ≤ t ≤ e}（closed=False 为半开）。返回 (lo, hi_excl)。"""
    lo = 0
    while lo < len(keys) and keys[lo][0] < s:
        lo += 1
    hi = lo
    while hi < len(keys) and (keys[hi][0] <= e if closed else keys[hi][0] < e):
        hi += 1
    return lo, hi


def rng_cursor(keys, seqs):
    """游标单调闭区间（FUN_6f78a090 执行形）：键游标跨序列只进不退 ⇒ 共享端点键归前驱序列。返回 [(首帧,帧数)]。"""
    out = []
    cur = 0
    n = len(keys)
    for s, e in seqs:
        while cur < n and keys[cur][0] <= e and keys[cur][0] < s:
            cur += 1
        first = cur
        cnt = 0
        while cur < n and keys[cur][0] <= e:
            cnt += 1
            cur += 1
        out.append((first, cnt))
    return out


def scan_le(keys, time, lo, hi):
    """域内时刻≤time 的末键下标（无则 lo）。"""
    a = lo
    for i in range(lo, hi):
        if keys[i][0] <= time:
            a = i
    return a


def eval_pair(lt, ka, kb, f):
    """E-0276 事实①式（独立转写）：0=帧 A；1=线性；2=Hermite；3=Bezier；>3=不写（None）。键=(t, 值, inTan, outTan)。"""
    av, bv = ka[1], kb[1]
    if lt > 3:
        return None
    if lt == 0:
        return tuple(av)
    if lt == 1:
        return tuple(x * (1.0 - f) + y * f for x, y in zip(av, bv))
    if lt == 2:
        u = f
        p0, p1, p2, p3 = (2 * u ** 3 - 3 * u ** 2 + 1, u ** 3 - 2 * u ** 2 + u, u ** 3 - u ** 2, -2 * u ** 3 + 3 * u ** 2)
    else:
        p0, p1, p2, p3 = ((1 - f) ** 3, 3 * f * (1 - f) ** 2, 3 * f ** 2 * (1 - f), f ** 3)
    return tuple(av[i] * p0 + ka[3][i] * p1 + kb[2][i] * p2 + bv[i] * p3 for i in range(len(av)))


def slerp(a, b, f):
    """slerp（与 FUN_6f883ca0 同阈：线性化 0.9、sinω 下限 2^-21；点积<0 取短弧＝末项变号）。"""
    dot = sum(x * y for x, y in zip(a, b))
    if dot < 0.9:
        d, sign = (-dot, -1.0) if dot < 0.0 else (dot, 1.0)
        sin_o = math.sqrt(abs(1.0 - d * d))
        if abs(sin_o) < 4.7683716e-07:
            return tuple(a)
        omega = math.atan2(sin_o, d)
        return tuple(x * (math.sin((1.0 - f) * omega) / sin_o) + y * (math.sin(f * omega) / sin_o) * sign
                     for x, y in zip(a, b))
    out = [x * (1.0 - f) + y * f for x, y in zip(a, b)]
    nrm = math.sqrt(sum(x * x for x in out)) or 1.0
    return tuple(x / nrm for x in out)


def squad(a, b, ta, tb, f):
    """squad：slerp(slerp(a,b,f), slerp(a.outTan,b.inTan,f), 2f(1−f))。"""
    return slerp(slerp(a, b, f), slerp(ta, tb, f), 2.0 * f * (1.0 - f))


def model(fam, keys, lt, gseq, seqs, seq_idx, time, flags, durs, gtimes, default, v2):
    """返回 dict(ret, value, a, b, num)。value：浮点列表；'default'＝写缺省；None＝不写（出参保持）。
    v2=False：登记原式 M1；v2=True：修正式 M2。"""
    n_all = len(keys)
    scalar = fam == "scalar"
    first_pass = (flags & 1) == 0
    if n_all == 0:
        return dict(ret=0, value=None)                     # 两式同：轨键数==0 → 返 0（不写）
    if gseq == GSEQ_NONE:
        s, e = seqs[seq_idx]
        if v2:
            lo, cnt = rng_cursor(keys, seqs)[seq_idx]
        else:
            lo, hi = rng_scan(keys, s, e, True)
            cnt = hi - lo
        hi = lo + cnt
        n = cnt
        if n == 0:
            if scalar:                                     # 标量：首遍写缺省（返 1），旗置位后返 0
                return dict(ret=int(first_pass), value=("default" if first_pass else None))
            return dict(ret=0, value="default")            # 节点族：域内无键一律返 0（出参＝入口所置缺省）
        if n == 1:
            wr = first_pass or not scalar
            return dict(ret=int(wr), value=(list(keys[lo][1]) if wr else None), a=lo, b=lo, num=time - keys[lo][0])
        a = scan_le(keys, time, lo, hi)
        num = time - keys[a][0]
        if a == lo and keys[lo][0] > time:
            a = scan_le(keys, e, lo, hi)
            num = time - keys[lo][0]
        if scalar and not v2:                              # M1 标量行：帧 B=min(a+1,末键)，无回绕、尾保持
            b = min(a + 1, hi - 1)
            span = keys[b][0] - keys[a][0]
        else:
            b = lo if a == hi - 1 else a + 1
            span = keys[b][0] - keys[a][0]
            if span < 0:
                span += e - s
    else:
        dur = durs[gseq]
        tg = gtimes[gseq] % dur if dur else 0
        n = n_all
        if n == 1:
            wr = first_pass or not scalar
            return dict(ret=int(wr), value=(list(keys[0][1]) if wr else None), a=0, b=0, num=tg - keys[0][0])
        a = scan_le(keys, tg, 0, n)
        num = tg - keys[a][0]
        if a == 0 and keys[0][0] > tg:
            a = scan_le(keys, dur, 0, n)
            if v2:
                num = tg - keys[0][0]
        b = 0 if a == n - 1 else a + 1
        span = keys[b][0] - keys[a][0]
        if span < 0:
            if v2:
                s, e = seqs[seq_idx]
                span += e - s
            else:
                span += dur
    lt_eff = lt if span != 0 else 0
    # 引擎帧内分＝float32 除法（cvtdq2ps 后 divss，IEEE 就近舍入）——模型取同一 float32 值，消除主导舍入差
    frac = f32(num / span) if span != 0 else 0.0
    amp = 1.0
    if lt_eff > 3:
        val = None
    elif lt_eff == 0:
        val = list(keys[a][1])
    elif fam == "quat":
        if lt_eff >= 3:
            val = None                                            # 四元数：类型 ≥3 不写（出参保持恒等）
        elif lt_eff == 2 and v2:
            val = list(squad(keys[a][1], keys[b][1], keys[a][3], keys[b][2], frac))
            amp = 1.0 + abs(2.0 * frac * (1.0 - frac))
        else:
            val = list(slerp(keys[a][1], keys[b][1], frac))     # M1 的 lt=2 按空桩（slerp）
            amp = 1.0 + abs(frac)
    else:
        val = list(eval_pair(lt_eff, keys[a], keys[b], frac))
        amp = 1.0 + (abs(frac) if lt_eff == 1 else abs(frac) ** 3)
    ret = 1
    if scalar and not first_pass and n <= 1:
        ret = 0
        val = None
    return dict(ret=ret, value=val, a=a, b=b, num=num, f=frac, amp=amp)


NUMSTAT = {"n": 0, "rel_ge": 0, "max_abs": 0.0, "max_rel": 0.0, "max_absq_relge": 0.0}
# ｜帧内分｜≤2 区间内 M2 对引擎的数值读数：分量数／相对误差≥1e-5 的分量数／最大绝对误差／最大相对误差／
# 相对误差≥1e-5 者的最大｜模型值｜（应全为近零抵消例）


def close(a, b):
    return math.isclose(a, b, rel_tol=3e-5, abs_tol=3e-5)


def closev(x, y):
    return len(x) == len(y) and all(close(p, q) for p, q in zip(x, y))


def check(fam, ret, got, slot, mr, default, record=False):
    """引擎读数 vs 模型。返回不符类别或 None。期望出参：标量返 0＝不写（哨兵保持）、'default'＝写缺省；
    节点族采样器入口即把出参置缺省（vec3=缺省铺三分量、quat=恒等），返 0 或不写时保持缺省。
    容差＝3e-5×放大倍数（外推区｜帧内分｜大时 float32 中间量的舍入被放大；放大倍数按式子结构估计）。"""
    if ret != mr["ret"]:
        return "ret"
    v = mr["value"]
    if fam == "scalar":
        want = [SENTINEL] if (ret == 0 or v is None) else ([default] if v == "default" else v)
    else:
        base = [default] * 3 if fam == "vec3" else [0.0, 0.0, 0.0, 1.0]
        want = base if v is None or v == "default" else v
    if isinstance(v, list) and "a" in mr and slot[:2] != [mr["a"], mr["b"]]:
        return "slot a/b"
    tol = 3e-5 * mr.get("amp", 1.0)
    ok = all(math.isclose(p, q, rel_tol=tol, abs_tol=tol) for p, q in zip(got, want))
    if record and ok and isinstance(v, list) and abs(mr.get("f", 0.0)) <= 2.0:
        for p, q in zip(got, v):
            NUMSTAT["n"] += 1
            d = abs(p - q)
            NUMSTAT["max_abs"] = max(NUMSTAT["max_abs"], d)
            if q != 0.0 and math.isfinite(q):
                r = d / abs(q)
                NUMSTAT["max_rel"] = max(NUMSTAT["max_rel"], r)
                if r >= 1e-5:
                    NUMSTAT["rel_ge"] += 1
                    NUMSTAT["max_absq_relge"] = max(NUMSTAT["max_absq_relge"], abs(q))
    return None if ok else "value"


def gen_case(rnd, fam, arm):
    """随机例：序列 1–3 条（含共享端点与间隙）、键 0–7 把（键池含恰落端点的时刻）、采样时刻含端点与邻域。"""
    tmax = rnd.choice([667, 2000, 33333])
    nseq = rnd.randint(1, 3)
    seqs = []
    s0 = 0
    for _ in range(nseq):
        ln = rnd.randint(100, tmax)
        seqs.append((s0, s0 + ln))
        s0 += ln + rnd.choice([0, 0, 50, 7])
    seq_idx = rnd.randrange(nseq)
    s, e = seqs[seq_idx]
    time = rnd.choice([rnd.randint(s - 30, e + 30), s, e, max(s, e - 1), s - 1, e + 1, rnd.randint(s, e)])
    flags = rnd.choice([0, 0, 1])
    dur = rnd.randint(50, 5000)
    tg = rnd.randint(0, dur - 1)
    lt = rnd.randint(0, 4)
    gseq = GSEQ_NONE if arm == "seq" else 0
    if arm == "seq":
        pool = [rnd.randint(0, tmax) for _ in range(30)] + [b for se in seqs for b in se] + [0, tmax]
    else:
        pool = [rnd.randint(0, dur) for _ in range(30)] + [0, dur]
    n = rnd.randint(0, 7)
    ts = sorted(rnd.sample(sorted(set(pool)), min(n, len(set(pool)))))
    d = DIM[fam]
    keys = []
    for t in ts:
        if fam == "quat":
            vs = []
            for _ in range(3):
                v = [rnd.gauss(0, 1) for _ in range(4)]
                nrm = math.sqrt(sum(x * x for x in v))
                vs.append(tuple(f32(x / nrm) for x in v))
        else:
            vs = [tuple(f32(rnd.uniform(-3, 3)) for _ in range(d)) for _ in range(3)]
        keys.append((t, vs[0], vs[1], vs[2]))
    return dict(seqs=seqs, seq_idx=seq_idx, time=time, flags=flags, gseq=gseq, durs=[dur], gtimes=[tg], lt=lt, keys=keys)


DEFAULT = {"scalar": 0.75, "vec3": 1.0, "quat": 0.0}


def run_family(W, rnd, fam, arm, N):
    """跑一族一支。每例两遍：首遍旗清（定位槽钳位后扫描），例带已置旗时再跑第二遍（旗置位、沿用首遍的槽＝信任缓存）。
    返回 ({M1:{类别:计数}, M2:{…}}, 不符例样本列表)。"""
    bad = {"M1": {}, "M2": {}}
    ex = []
    for _ in range(N):
        c = gen_case(rnd, fam, arm)
        W.setup(c["seqs"], c["seq_idx"], c["time"], 0, c["durs"], c["gtimes"])
        trk = W.track(fam, c["lt"], c["gseq"], c["keys"])
        passes = [(0, W.sample(fam, trk, 0, 0, DEFAULT[fam]))]
        if c["flags"] & 1:
            W.set_flags(1)
            passes.append((1, W.sample(fam, trk, None, None, DEFAULT[fam])))
        for fl, (ret, got, slot) in passes:
            for tag, v2 in (("M1", False), ("M2", True)):
                mr = model(fam, c["keys"], c["lt"], c["gseq"], c["seqs"], c["seq_idx"], c["time"], fl, c["durs"],
                           c["gtimes"], DEFAULT[fam], v2)
                why = check(fam, ret, got, slot, mr, DEFAULT[fam], record=(tag == "M2"))
                if why:
                    key = "%s/lt%d/n%d/旗%d" % (why, c["lt"], len(c["keys"]), fl)
                    bad[tag][key] = bad[tag].get(key, 0) + 1
                    if len(ex) < 60:
                        ex.append(dict(arm=arm, tag=tag, why=why, fam=fam, fl=fl, **c, ret=ret, got=got, slot=slot, mr=mr))
    return bad, ex


def slot_cache_test(W, rnd, fam, arm, N):
    """定位槽：(a) 旗清首遍——槽初值 (0,0) 对 (5,9) 结果相同（先钳位再扫描）；
    (b) 旗置位第二遍（沿用首遍的槽）——对 n≥2／节点族与首遍读数相同；标量 n≤1 返 0。返回 (旗清例数, a 不符, 置旗例数, b 不符)。"""
    n_clear = bad_clear = n_flag = bad_flag = 0
    for _ in range(N):
        c = gen_case(rnd, fam, arm)
        W.setup(c["seqs"], c["seq_idx"], c["time"], 0, c["durs"], c["gtimes"])
        trk = W.track(fam, c["lt"], c["gseq"], c["keys"])
        base = W.sample(fam, trk, 0, 0, DEFAULT[fam])
        other = W.sample(fam, trk, 5, 9, DEFAULT[fam])
        n_clear += 1
        bad_clear += base[:2] != other[:2]      # 只比返回值与出参（无键例引擎不碰槽）
        if c["flags"] & 1:
            n_flag += 1
            W.set_flags(1)
            third = W.sample(fam, trk, None, None, DEFAULT[fam])
            mr = model(fam, c["keys"], c["lt"], c["gseq"], c["seqs"], c["seq_idx"], c["time"], 1, c["durs"], c["gtimes"],
                       DEFAULT[fam], True)
            bad_flag += check(fam, third[0], third[1], third[2], mr, DEFAULT[fam]) is not None
            W.set_flags(0)
    return n_clear, bad_clear, n_flag, bad_flag


def rot_std(q):
    """标准旋转阵（列主序 3×3），q=(x,y,z,w)。"""
    x, y, z, w = q
    return [1 - 2 * (y * y + z * z), 2 * (x * y + w * z), 2 * (x * z - w * y),
            2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x),
            2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)]


def perm9(v):
    """3×3 转置（列主序下标置换）。"""
    return [v[0], v[3], v[6], v[1], v[4], v[7], v[2], v[5], v[8]]

def qmat12(m, mat, qbuf, q, this=None):
    """FUN_6f1aac70：this ← S · this。this＝12 浮点行主序 3×4（三个基向量行＋平移行）。返回 12 浮点。"""
    m.wf(mat, *(this if this is not None else [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]))
    m.wf(qbuf, *q)
    m.call(E["qmat"], args=(qbuf,), ecx=mat)
    return m.rf(mat, 12)


def rot_rows(q):
    """S 的 9 元（行主序行向量形，＝rot_std 的同一数列）按 asm 栈标量式独立写出：s0..s8。"""
    q0, q1, q2, q3 = q
    return [1 - 2 * (q1 * q1 + q2 * q2), 2 * (q0 * q1 + q2 * q3), 2 * (q0 * q2 - q1 * q3),
            2 * (q0 * q1 - q2 * q3), 1 - 2 * (q2 * q2 + q0 * q0), 2 * (q1 * q2 + q3 * q0),
            2 * (q0 * q2 + q1 * q3), 2 * (q1 * q2 - q3 * q0), 1 - 2 * (q1 * q1 + q0 * q0)]


# (族, lt, gseq, seqs, time|time_g, dur, flags, 键 [(t, 值[, inTan, outTan])], 标签)
VECTORS = [
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 333, 0, 0, [(0, (1.0,)), (667, (0.0,))], "线性·段内"),
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 667, 0, 0, [(100, (1.0,)), (500, (0.0,))], "线性·末键后（回绕段）"),
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 50, 0, 0, [(100, (1.0,)), (500, (0.0,))], "线性·首键前（回绕段外推）"),
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 667, 0, 0, [(0, (1.0,)), (667, (0.0,))], "线性·t==end==末键"),
    ("scalar", 0, GSEQ_NONE, [(0, 667)], 600, 0, 0, [(0, (1.0,)), (300, (0.5,)), (600, (0.0,))], "阶跃·末键"),
    ("scalar", 2, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (1.0,), (0.0,), (0.0,)), (500, (0.0,), (0.0,), (0.0,))], "Hermite·段内"),
    ("scalar", 3, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (1.0,), (0.5,), (0.5,)), (500, (0.0,), (-0.5,), (-0.5,))], "Bezier·段内"),
    ("scalar", 4, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (1.0,)), (500, (0.0,))], "lt>3·返 1 不写"),
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 300, 0, 0, [(1000, (1.0,))], "域内无键·首遍写缺省"),
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 300, 0, 1, [(1000, (1.0,))], "域内无键·旗置位后返 0"),
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 300, 0, 1, [(200, (0.25,))], "单键·旗置位后返 0"),
    ("scalar", 1, GSEQ_NONE, [(0, 667)], 300, 0, 0, [], "全轨零键·返 0"),
    ("scalar", 1, 0, [(0, 667)], 100, 1000, 0, [(0, (1.0,)), (1000, (0.0,))], "全局·段内"),
    ("scalar", 1, 0, [(0, 667)], 800, 1000, 0, [(0, (1.0,)), (600, (0.0,))], "全局·末键后（跨度=序列长−0.6dur）"),
    ("scalar", 1, 0, [(0, 33333)], 800, 1000, 0, [(0, (1.0,)), (600, (0.0,))], "全局·末键后（长序列）"),
    ("scalar", 1, 0, [(0, 667)], 50, 1000, 0, [(200, (1.0,)), (900, (0.0,))], "全局·首键前"),
    ("vec3", 1, GSEQ_NONE, [(0, 667)], 333, 0, 0, [(0, (1.0, 2.0, 3.0)), (667, (5.0, 6.0, 7.0))], "线性·段内"),
    ("vec3", 1, GSEQ_NONE, [(0, 667)], 667, 0, 0, [(100, (1.0, 2.0, 3.0)), (500, (5.0, 6.0, 7.0))], "线性·末键后"),
    ("vec3", 1, GSEQ_NONE, [(0, 667)], 50, 0, 0, [(100, (1.0, 2.0, 3.0)), (500, (5.0, 6.0, 7.0))], "线性·首键前"),
    ("vec3", 2, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (1.0, 2.0, 3.0), (0.0, 0.0, 0.0), (10.0, 10.0, 10.0)),
                                                   (500, (5.0, 6.0, 7.0), (-10.0, -10.0, -10.0), (0.0, 0.0, 0.0))], "Hermite·段内"),
    ("vec3", 3, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (1.0, 2.0, 3.0), (0.5, 0.5, 0.5), (4.0, 5.0, 6.0)),
                                                   (500, (5.0, 6.0, 7.0), (2.0, 1.0, 0.0), (7.0, 7.0, 7.0))], "Bezier·段内"),
    ("vec3", 4, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (1.0, 2.0, 3.0)), (500, (5.0, 6.0, 7.0))], "lt>3·缺省保持"),
    ("vec3", 1, GSEQ_NONE, [(0, 667)], 300, 0, 0, [(1000, (1.0, 2.0, 3.0))], "域内无键·返 0"),
    ("vec3", 1, 0, [(0, 667)], 800, 1000, 0, [(0, (1.0, 2.0, 3.0)), (600, (5.0, 6.0, 7.0))], "全局·末键后"),
    ("quat", 1, GSEQ_NONE, [(0, 667)], 333, 0, 0, [(0, (0.0, 0.0, 0.0, 1.0)), (667, (0.0, 0.3826834, 0.0, 0.9238795))], "slerp·段内"),
    ("quat", 2, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0, 1.0), (0.0, 0.1, 0.0, 0.9949874)),
                                                   (500, (0.0, 0.3826834, 0.0, 0.9238795), (0.0, -0.1, 0.0, 0.9949874),
                                                    (0.0, 0.0, 0.0, 1.0))], "squad·段内"),
    ("quat", 3, GSEQ_NONE, [(0, 667)], 250, 0, 0, [(100, (0.0, 0.0, 0.0, 1.0)), (500, (0.0, 0.3826834, 0.0, 0.9238795))],
     "lt=3·恒等保持"),
    ("quat", 1, GSEQ_NONE, [(0, 667)], 300, 0, 0, [(1000, (0.0, 0.3826834, 0.0, 0.9238795))], "域内无键·返 0 恒等"),
    ("quat", 1, 0, [(0, 667)], 800, 1000, 0, [(0, (0.0, 0.0, 0.0, 1.0)), (600, (0.0, 0.3826834, 0.0, 0.9238795))],
     "全局·末键后"),
]


def fmt_keys(ks):
    out = []
    for k in ks:
        s = "%d:%s" % (k[0], ",".join("%g" % v for v in k[1]))
        if len(k) > 2 and k[2] is not None and any(v != 0.0 for v in k[2] + k[3]):
            s += "[in:%s out:%s]" % (",".join("%g" % v for v in k[2]), ",".join("%g" % v for v in k[3]))
        out.append(s)
    return "{" + "; ".join(out) + "}"


lines = []


def main():
    dll, out_path = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        lines.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    lines.append("# E-0302 第 56 轮续作：采样核真实字节执行对拍（uc_emu32/unicorn %s；零桥零进程）" % uc.unicorn.__version__)
    lines.append("")
    lines.append("A. 身份与工具")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    lines.append("  Game.dll sha256 = %s" % digest)
    A(digest == GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    lines.append("  ImageBase=0x%08x SizeOfImage=0x%x 导入项=%d；unicorn %s" % (m.base, m.size_of_image, len(m.imports), uc.unicorn.__version__))
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(m)
    lines.append("  模拟台标定自检：%s" % buf.getvalue().strip().splitlines()[-1])
    A(ok, "uc_emu32 标定自检全过")
    W = World(m)
    lines.append("")
    # ---------------- B. 帧范围 ----------------
    lines.append("B. 帧范围构造体 FUN_6f78a090：引擎执行 vs 三种读法（N=%d 例；序列 1–4 条含共享端点与间隙，键池含端点时刻）" % N_CASES)
    rnd = random.Random(0x5601)
    bad = {"闭·逐序列扫描": 0, "闭·游标单调": 0, "半开·逐序列扫描": 0}
    bad_closed_unexplained = 0
    ex = None
    for _ in range(N_CASES):
        nseq = rnd.randint(1, 4)
        tmax = rnd.choice([700, 5000, 40000])
        seqs = []
        s0 = 0
        for _ in range(nseq):
            ln = rnd.randint(10, tmax)
            seqs.append((s0, s0 + ln))
            s0 += ln + rnd.choice([0, 0, 1, 7, 100])
        pool = [rnd.randint(0, s0 + 10) for _ in range(40)] + [b for se in seqs for b in se] + [0]
        ts = sorted(rnd.sample(sorted(set(pool)), min(rnd.randint(1, 9), len(set(pool)))))
        keys = [(t, (0.0,), (0.0,), (0.0,)) for t in ts]
        W.setup(seqs, 0, 0, 0)
        got = [(f, c) for f, c in W.ranges(W.track("scalar", 0, GSEQ_NONE, keys))]
        scan_closed = [(a, b - a) for a, b in (rng_scan(keys, s, e, True) for s, e in seqs)]
        scan_half = [(a, b - a) for a, b in (rng_scan(keys, s, e, False) for s, e in seqs)]
        cursor = rng_cursor(keys, seqs)
        bad["闭·游标单调"] += cursor != got
        if scan_closed != got:
            bad["闭·逐序列扫描"] += 1
            shared = [i for i in range(nseq - 1) if seqs[i][1] == seqs[i + 1][0] and any(k[0] == seqs[i][1] for k in keys)]
            if not shared:
                bad_closed_unexplained += 1
            elif ex is None:
                ex = (ts, seqs, got, scan_closed)
        bad["半开·逐序列扫描"] += scan_half != got
    lines.append("  不符计数：闭·逐序列扫描=%d（其中无共享端点键者=%d）  闭·游标单调=%d  半开·逐序列扫描=%d" % (
        bad["闭·逐序列扫描"], bad_closed_unexplained, bad["闭·游标单调"], bad["半开·逐序列扫描"]))
    if ex:
        lines.append("  例：键 %s；序列 %s ⇒ 引擎 %s；逐序列闭扫描 %s" % (list(ex[0]), list(ex[1]), list(ex[2]), list(ex[3])))
    A(bad["闭·游标单调"] == 0, "读法「游标单调闭区间」与引擎 0 不符（键游标跨序列只进不退；共享端点键归前驱序列）")
    A(bad["闭·逐序列扫描"] > 0 and bad_closed_unexplained == 0,
      "登记原式「逐序列独立闭扫描」的不符全部出现在共享端点键例（不符=%d）" % bad["闭·逐序列扫描"])
    A(bad["半开·逐序列扫描"] > 0, "半开读法与引擎不同（不符=%d）⇒ t==end 端点键计入本序列" % bad["半开·逐序列扫描"])
    # 无序列的轨：单伪范围 {首帧 0, 帧数=键数}；全局轨：不建逐序列范围
    pseudo_ok = 0
    for nk in (0, 1, 3, 7):
        W.setup([], 0, 0, 0)
        trk = W.track("scalar", 0, GSEQ_NONE, [(i * 10, (0.0,), (0.0,), (0.0,)) for i in range(nk)])
        pseudo_ok += W.ranges(trk) == [(0, nk)]
        W.setup([(0, 100)], 0, 0, 0)
        W.track("scalar", 0, 0, [(i * 10, (0.0,), (0.0,), (0.0,)) for i in range(nk)]) if nk else None
    W.setup([(0, 100)], 0, 0, 0)
    glob_trk = W.track("scalar", 0, 0, [(i * 10, (0.0,), (0.0,), (0.0,)) for i in range(4)])
    A(pseudo_ok == 4 and W.ranges(glob_trk) is None, "无序列的轨＝单伪范围 {0,键数}（4/4）；全局轨不建逐序列范围（序列数 0）")
    lines.append("")
    # ---------------- C. 采样族 ----------------
    lines.append("C. 采样族对拍（每族每支 N=%d 例；每例先跑旗清首遍，例带置旗再跑信任缓存遍；M1=登记原式、M2=修正式；容差 rel/abs 3e-5）" % N_CASES)
    fam_names = {"scalar": "标量 FUN_6f77a940", "vec3": "节点 vec3 FUN_6f77aad0", "quat": "节点四元数 FUN_6f77ae30"}
    tot = {"M1": 0, "M2": 0}
    m1_kinds = {}
    samples = []
    for fam in ("scalar", "vec3", "quat"):
        for arm in ("seq", "glob"):
            rnd2 = random.Random(0x5600 + 10 * {"scalar": 0, "vec3": 1, "quat": 2}[fam] + (arm == "glob"))
            badc, exc = run_family(W, rnd2, fam, arm, N_CASES)
            n1 = sum(badc["M1"].values())
            n2 = sum(badc["M2"].values())
            tot["M1"] += n1
            tot["M2"] += n2
            lines.append("  %s｜%s：M1 不符=%d  M2 不符=%d" % (fam_names[fam], "序列支" if arm == "seq" else "全局支", n1, n2))
            for k, v in sorted(badc["M1"].items()):
                kind = k.split("/")[0]
                m1_kinds[(fam, arm, kind)] = m1_kinds.get((fam, arm, kind), 0) + v
            samples += [x for x in exc if x["tag"] == "M2"]
    lines.append("  M1 不符按类别：" + "；".join("%s|%s|%s=%d" % (f, "序列" if a == "seq" else "全局", k, v)
                                               for (f, a, k), v in sorted(m1_kinds.items())))
    A(tot["M2"] == 0, "修正式 M2 与引擎执行 0 不符（三族两支共 %d 例）" % (6 * N_CASES))
    lines.append("  ｜帧内分｜≤2 区间内 M2 对引擎的数值读数（引擎 float32 中间量、模型 float64）：分量 %d 个；最大绝对误差 %.3e；"
                 "相对误差≥1e-5 的分量 %d 个（其中最大｜值｜=%.3g＝近零抵消例），最大相对误差 %.2e" % (
                     NUMSTAT["n"], NUMSTAT["max_abs"], NUMSTAT["rel_ge"], NUMSTAT["max_absq_relge"], NUMSTAT["max_rel"]))
    # 阈值依据：float32 中间量相对舍入 ~1e-7，外推到｜帧内分｜=2 时的项量级可达 O(10²) ⇒ 绝对误差上界取 1e-4；
    # 相对误差偏大者只允许出现在结果近零的抵消例（｜值｜<0.05），且占比 ≤0.5%
    A(NUMSTAT["max_abs"] < 1e-4 and NUMSTAT["rel_ge"] * 200 <= NUMSTAT["n"] and NUMSTAT["max_absq_relge"] < 0.05,
      "正常区间（｜帧内分｜≤2）数值一致：最大绝对误差 < 1e-4，相对误差≥1e-5 者 ≤0.5% 且全为近零抵消例")
    for x in samples[:8]:
        lines.append("    M2 余留样本：%s" % {k: x[k] for k in ("fam", "arm", "fl", "why", "lt", "seqs", "seq_idx", "time", "flags", "ret", "got", "slot", "mr")})
        lines.append("      键时刻=%s 值=%s" % ([k[0] for k in x["keys"]], [tuple(round(v, 4) for v in k[1]) for k in x["keys"]]))
    A(tot["M1"] > 0, "登记原式 M1 存在不符（共 %d 点；勘正依据）" % tot["M1"])
    lines.append("")
    # ---------------- D. 定位槽 ----------------
    lines.append("D. 定位槽：序列支旗清首遍先钳位（与槽初值无关）、旗置位后信任缓存；全局支不钳位（每族每支 N=%d）" % (N_CASES // 3))
    rnd3 = random.Random(0x5700)
    glob_dep = {}
    for fam in ("scalar", "vec3", "quat"):
        for arm in ("seq", "glob"):
            n_clear, bad_clear, n_flag, bad_flag = slot_cache_test(W, rnd3, fam, arm, N_CASES // 3)
            lines.append("  %s｜%s：旗清例=%d 其中随槽初值而异=%d；置旗例=%d 其中与修正式不符=%d" % (
                fam_names[fam], "序列支" if arm == "seq" else "全局支", n_clear, bad_clear, n_flag, bad_flag))
            if arm == "seq":
                A(bad_clear == 0 and bad_flag == 0, "%s｜序列支 旗清首遍与槽初值无关、置旗第二遍与修正式一致" % fam_names[fam])
            else:
                A(bad_flag == 0, "%s｜全局支 置旗第二遍（沿用首遍的槽）与修正式一致" % fam_names[fam])
                glob_dep[fam] = bad_clear
    A(all(v > 0 for v in glob_dep.values()),
      "全局支三族的旗清首遍均不钳位：读数随槽初值而异（标量 %d／vec3 %d／quat %d 例）⇒ 全局轨首遍依赖槽的初始内容" % (
          glob_dep["scalar"], glob_dep["vec3"], glob_dep["quat"]))
    lines.append("")
    # ---------------- E. 四元数施加 ----------------
    lines.append("E. 四元数施加 FUN_6f1aac70：this ← S · this（this＝12 浮点行主序 3×4）；this=单位时取前 9 元对拍四候选式")
    mat = m.alloc(64)
    qbuf = m.alloc(16)
    rnd4 = random.Random(0x5800)
    hits = {"xyzw": 0, "wxyz": 0, "xyzw_T": 0, "wxyz_T": 0}
    nq = 64
    qs = [(0.3826834, 0.0, 0.0, 0.9238795), (0.0, 0.3826834, 0.0, 0.9238795), (0.0, 0.0, 0.3826834, 0.9238795)]
    qs += [tuple(f32(rnd4.uniform(-1, 1)) for _ in range(4)) for _ in range(nq - len(qs))]
    n_stack = 0
    for q in qs:
        got = qmat12(m, mat, qbuf, q)
        cand = {"xyzw": rot_std(q), "wxyz": rot_std((q[3], q[0], q[1], q[2])),
                "xyzw_T": perm9(rot_std(q)), "wxyz_T": perm9(rot_std((q[3], q[0], q[1], q[2])))}
        for name in hits:
            hits[name] += all(close(a, b) for a, b in zip(got[:9], cand[name]))
        n_stack += all(close(a, b) for a, b in zip(got[:9], rot_rows(q))) and all(v == 0.0 for v in got[9:12])
    lines.append("  候选式吻合数（共 %d 例，含非单位四元数）：标准式 q=(x,y,z,w)=%d；按 wxyz 读（产品现行 quat_to_mat3）=%d；"
                 "标准式转置=%d；wxyz 式转置=%d" % (nq, hits["xyzw"], hits["wxyz"], hits["xyzw_T"], hits["wxyz_T"]))
    A(hits["xyzw"] == nq and hits["wxyz"] == 0 and hits["xyzw_T"] == 0 and hits["wxyz_T"] == 0,
      "输出前 9 元＝(x,y,z,w)=(q[0],q[1],q[2],q[3]) 的标准旋转阵数列（与转置、与 wxyz 读法均可区分）")
    A(n_stack == nq, "同 9 元逐项等于 asm 栈标量式 s0..s8（独立转写），且平移行＝(0,0,0)")
    q0 = qs[0]
    this_a = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0]      # 行主序 3×4：RotZ90（行向量形）＋平移行
    got = qmat12(m, mat, qbuf, q0, this_a)
    s9 = rot_rows(q0)
    want = [sum(s9[3 * k + i] * this_a[3 * i + j] for i in range(3)) if k < 3 else this_a[9 + j]
            for k in range(4) for j in range(3)]
    A(closev(got, want), "非单位 this（RotZ90＋平移行 10,20,30）：out = S · this，平移行原样保留（旋转在局部系先施、再过 this）")
    lines.append("    this=[0,-1,0, 1,0,0, 0,0,1, 10,20,30]，q=(0.3826834,0,0,0.9238795) ⇒ out=%s" % [round(v, 6) for v in got])
    lines.append("")
    # ---------------- F. 验收向量 ----------------
    lines.append("F. 验收向量（引擎真实执行读数；浮点给 float32 位型；写码窗按同输入对拍，容差建议 rel/abs 1e-5）")
    lines.append("  记法：键 {t:值[,in:入切,out:出切]}；槽=(帧a,帧b,帧内分)；缺省：标量 0.75／vec3 1.0／quat 恒等；")
    lines.append("        flags=1 的向量先跑旗清首遍、再以置旗沿用同槽取第二遍读数")
    vec_ok = 0
    for fam, lt, gseq, seqs, t, dur, flags, ks, label in VECTORS:
        glob = gseq != GSEQ_NONE
        W.setup(seqs, 0, t, 0, [dur] if glob else [], [t] if glob else [])
        trk = W.track(fam, lt, gseq, ks)
        ret, got, slot = W.sample(fam, trk, 0, 0, DEFAULT[fam])
        if flags & 1:
            W.set_flags(1)
            ret, got, slot = W.sample(fam, trk, None, None, DEFAULT[fam])
            W.set_flags(0)
        mr = model(fam, ks, lt, gseq, seqs, 0, t, flags, [dur], [t], DEFAULT[fam], True)
        okc = check(fam, ret, got, slot, mr, DEFAULT[fam]) is None
        vec_ok += okc
        lines.append("  [%s] %-6s lt%d %s t=%d flags=%d 键%s ⇒ ret=%d out=[%s] 槽=%s ｜%s" % (
            "✓" if okc else "✗", fam, lt, "全局(dur=%d)" % dur if glob else "序列%s" % list(seqs), t, flags,
            fmt_keys(ks), ret, " ".join(fbits(v) for v in got), slot, label))
    A(vec_ok == len(VECTORS), "验收向量逐条等于修正式 M2（%d/%d）" % (vec_ok, len(VECTORS)))
    lines.append("")
    # ---------------- G. 旗标 0x80（E-0302 第 56 轮未决①） ----------------
    lines.append("G. 动画对象（分配类名 HANIM）旗标 +0x54 bit0x80 的置位条件——静态扫描＋构造体／Reset／门的真实执行")
    _, tva, tvsize, traw, trsize = [s for s in m.secs if s[0] == ".text"][0]
    tva += m.base                                # Machine.secs 的节地址是不带基址的 RVA
    tblob = m.data[traw:traw + min(tvsize, trsize)]

    def rel_sites(target):
        out = []
        for i in range(len(tblob) - 5):
            if tblob[i] in (0xE8, 0xE9) and tva + i + 5 + struct.unpack_from("<i", tblob, i + 1)[0] == target:
                out.append(tva + i)
        return sorted(out)

    def push_arg_before(site):
        """调用站前（≤12 字节）最近一条 `push imm` 的立即数——capstone 回溯反汇编：从 site−k 起线性解码，
        取指令流末端恰好落在 site（call）上的最近起点；实参压栈与 call 之间至多夹寄存器搬运。"""
        o = traw + (site - tva)                 # 盘面字节偏移
        for start in range(1, 13):
            ins = list(MD.disasm(m.data[o - start:o + 6], site - start))
            if ins and ins[-1].address == site and ins[-1].mnemonic == "call":
                args = [i for i in ins[:-1] if i.mnemonic == "push"]
                if args:
                    return int(args[-1].op_str, 16)
        return None

    def count_or80():
        n = 0
        for i in range(len(tblob) - 4):
            modrm = tblob[i + 1]
            if (tblob[i] == 0x83 and (modrm & 0xC0) == 0x40 and ((modrm >> 3) & 7) == 1 and (modrm & 7) != 4
                    and tblob[i + 2] == 0x54 and tblob[i + 3] == 0x80):
                n += 1
        return n

    base_sites = rel_sites(0x6F780F50)
    lines.append("  全 .text 指令扫描：对 [reg+0x54] 做 `or …, 0x80` 的指令数=%d（无运行期置位站）" % count_or80())
    lines.append("  基类构造体 FUN_6f780f50(this, flags→+0x54) 直呼站=%s（括号内=调用前 push 的实参）" % ", ".join(
        "0x%08x(0x%02x)" % (s, push_arg_before(s) or 0) for s in base_sites))
    lines.append("  0x80 变体构造体 FUN_6f7811a0 直呼站=%s；简单变体构造体 FUN_6f780e70 直呼站=%d" % (
        ", ".join("0x%08x" % s for s in rel_sites(0x6F7811A0)), len(rel_sites(0x6F780E70))))
    A(count_or80() == 0, "bit0x80 没有任何 or/置位写站 ⇒ 只能来自构造体实参")
    A(push_arg_before(0x6F7811A8) == 0x80 and all(push_arg_before(s) == 0 for s in base_sites if s != 0x6F7811A8),
      "基类构造体 4 个直呼站里只有 FUN_6f7811a0 传 0x80，其余三处传 0")
    A(0x6F78578D in rel_sites(0x6F7811A0) and 0x6F785B59 in rel_sites(0x6F7811A0) and len(rel_sites(0x6F780E70)) == 0,
      "主工厂 FUN_6f7855c0@0x6f78578d 与拷贝构造 FUN_6f785b30@0x6f785b59 都走 0x80 变体；简单变体构造体零直呼站")
    tag = bytes(m.r(0x6FA5CF20, 8)).split(b"\0", 1)[0]
    A(tag == b"HANIM", "两工厂分配动画对象所用的类名串 0x6fa5cf20=\"HANIM\"")
    obj = m.alloc(0x200)
    m.call(0x6F7811A0, ecx=obj)
    A(m.r32(obj + 0x54) == 0x80 and m.r32(obj + 0x58) == 0 and m.rf(obj + 0x48) == 1.0 and m.r32(obj) == 0x6FA5D028
      and m.r32(obj + 0x44) == 0, "执行 FUN_6f7811a0：+0x54=0x80、+0x44=0（数据段句柄后装）、+0x48=1.0（速率）、+0x58=0（序列号）、虚表 0x6fa5d028")
    obj2 = m.alloc(0x200)
    m.call(0x6F780F50, args=(0,), ecx=obj2)
    A(m.r32(obj2 + 0x54) == 0, "执行 FUN_6f780f50(this, 0)（另三处直呼站的实参）：+0x54=0")
    # Reset：FUN_6f7781c0；其首调 FUN_6f154930（取当前时间）以常数替身承载
    m.add_func_hook(0x6F154930, lambda mm, ab: (0, 0x1234))
    gt = m.alloc(16)
    m.w32(gt, 5, 7, 9)
    cnt = m.alloc(16)
    m.w32(cnt, 3, 4)
    recs = m.alloc(0x10 * 2)
    m.w32(recs, 111, 0xFFFFFFFF, 0x55555555, 0, 222, 0x80000000, 0x66666666, 0)
    m.w32(obj + 0x54, 0x80 | 0x41 | 0x10)
    m.w32(obj + 0x5C, gt)
    m.w32(obj + 0x60, 3)
    m.w32(obj + 0x70, cnt)
    m.w32(obj + 0x74, 2)
    m.w32(obj + 0xC, 2)
    m.w32(obj + 8, recs)
    m.w32(obj + 0x3C, 0x11111111, 0x22222222)
    m.w32(obj + 0xCC, 0x33333333, 0x44444444)
    m.call(0x6F7781C0, ecx=obj)
    A(m.r32(obj + 0x54) == 0x90 and m.r32(obj + 0x4C) == 0x1234 and m.r32(gt, 3) == [5, 7, 9]
      and m.r32(cnt, 2) == [0, 0] and m.r32(recs, 8) == [111, 0, 0, 0, 222, 0, 0, 0]
      and m.r32(obj + 0x3C, 2) == [0, 0] and m.r32(obj + 0xCC, 2) == [0, 0],
      "执行 Reset FUN_6f7781c0：+0x54 只清 0x41（0x80｜0x10 保留）、+0x4c=取时、淡变计数带与 +0xcc 清零、逐序列记录 +4/+8 清零、全局序列时间数组 +0x5c 不动")
    m.w32(obj + 0x54, 0)
    e0 = m.call(0x6F778250, args=(7,), ecx=obj)[0]
    m.w32(obj + 0x54, 0x80)
    m.w32(obj + 0x74, 0)
    m.w32(obj + 0xE4, 7)
    e1 = m.call(0x6F778250, args=(7,), ecx=obj)[0]
    A(e0 == 0, "门 FUN_6f778250：+0x54 无 0x80 ⇒ 直接返 0")
    lines.append("  门 FUN_6f778250(this, seq) 在 +0x54=0x80、+0xe4==seq、计数=0 时返 eax=0x%x（行走器分派 FUN_6f77c260 同旗：置位→FUN_6f77cc30 支）" % e1)
    lines.append("  ⇒ bit0x80 是 HANIM 对象的构造期常量（主工厂无条件走 0x80 变体），不依赖模型是否含全局序列；")
    lines.append("     全局序列钟 FUN_6f77b8a0 的每帧推进（FUN_6f77a1e0@0x6f77a27e）对一切经此工厂建的模型动画对象成立——条数为 0 时循环体不执行")
    lines.append("")
    text = "\n".join(lines) + "\n"
    n_ok = sum(asserts)
    tail = "-- 断言 %d/%d PASS\n" % (n_ok, len(asserts))
    Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n") if out_path else None
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    sys.exit(0 if n_ok == len(asserts) else 1)


if __name__ == "__main__":
    try:
        main()
    except Exception:
        print("\n".join(lines))   # 中途异常也留下已得读数
        raise
