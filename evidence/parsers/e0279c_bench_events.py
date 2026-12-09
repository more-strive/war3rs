# -*- coding: utf-8 -*-
"""E-0279c 执行台②③（AUDIO-EV3）：模型事件对象分派族的音频到达面——真分派器 FUN_6f765130、真第二站
0x6f76c6f0、真 SPL/FPT 臂 FUN_6f7646d0、真解析器 FUN_6f33b210、真回调安装 FUN_6f12f960（＋薄包装
FUN_6f186d30）、真逐事件调用体 FUN_6f77cdd0。

② SPL/FPT 臂的音频门：节点+0x35（SplatData 的 Sound 列，5 字符）≠"NULL" 才送解析器；经真分派器以
   事件对象名「SPLx<贴花名>／FPTx<贴花名>」整链驱动（贴花查表以替身返回合成节点，节点字段取真档 SplatData 记录）。
③ 安装与调用：回调经 FUN_6f12f960 落 [内容体+0xcc]/[+0xd0]（即时形；bit4 队列形递归传子模型）；
   FUN_6f77cdd0 以 ECX=事件记录+0x58（内联事件名）调用之；第二站只处理 'SND'（三字节掩码，第四字符任意），
   SPL/SPN 等零调用；与第一站（全七臂）同一事件记录对照。
桩面（被替体真实 ret n 见括注）：FUN_6f76e630(裸)/6f76e7d0(裸)/6f1859d0(裸)/6f76a410(ret 4)/6f76e5d0(裸)/
6f87c410(ret 8)/6f789eb0(ret 8)/6f789c60(ret 0x1c)/6f1aaaf0(ret 4)；观察用 site 钩不改 EIP。
预期值＝真档 AnimLookups/SplatData 语料，不取自本台输出。
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import e0279c_bench_common as C  # noqa: E402
from uc_emu32 import xr  # noqa: E402

DISPATCH = 0x6F765130
STATION2 = 0x6F76C6F0
CB_A = 0x6F76C6D0
ARM_SPL = 0x6F7646D0
SET_CB = 0x6F12F960
SET_CB_WRAP = 0x6F186D30
FIRE = 0x6F77CDD0
RESOLVER = 0x6F33B210


class Events:
    def __init__(self, m):
        self.m = m
        self.node = None
        self.fpt_ok = 0
        self.geo_calls = [0]
        self.arm_calls = [0]
        self.st2_calls = []  # 第二站调解析器时的 (ecx, edx, 栈参×2)
        m.add_func_hook(0x6F76E630, lambda mm, ab: (0, 0))                 # 地面高度查询（SPL 路返回 0＝不调高）
        m.add_func_hook(0x6F76E7D0, lambda mm, ab: (0, self.fpt_ok))       # FPT 专属门
        m.add_func_hook(0x6F1859D0, lambda mm, ab: (0, 0))                 # 属主矩阵取值
        m.add_func_hook(0x6F76A410, self.h_lookup)                         # 贴花注册表查询（第二注册表 0x6fbee0d4）
        m.add_func_hook(0x6F76E5D0, lambda mm, ab: (0, 0))                 # 贴花类型取值
        m.add_func_hook(0x6F87C410, self.h_geo)                            # 四点几何累加
        m.add_func_hook(0x6F789EB0, lambda mm, ab: (2, 0))                 # 事件位置变换
        m.add_func_hook(0x6F789C60, lambda mm, ab: (7, 1))                 # 事件可见性门（恒过）
        m.add_func_hook(0x6F1AAAF0, lambda mm, ab: (1, 0))                 # 全局矩阵变换（不写出参）
        m.add_site_hook(ARM_SPL, lambda mm: self.arm_calls.__setitem__(0, self.arm_calls[0] + 1))

        def st2(mm):
            esp = mm.mu.reg_read(C.ESPr)
            self.st2_calls.append((mm.mu.reg_read(C.ECXr), mm.mu.reg_read(C.EDXr), mm.r32(esp), mm.r32(esp + 4)))

        m.add_site_hook(0x6F76C705, st2)                                   # 第二站 call FUN_6f33b210 站（esp 指向两栈参）

    def h_lookup(self, mm, ab):
        return 1, self.node

    def h_geo(self, mm, ab):
        self.geo_calls[0] += 1
        return 2, 0

    def set_node(self, label, ready=1):
        n = self.m.alloc(0x80)
        self.m.w32(n + 0x20, 0, 0)
        self.m.w32(n + 0x28, self.m.alloc(0x10))
        self.m.wf(n + 0x2C, 1.0)
        self.m.w(n + 0x30, b"XXXXX\0")
        self.m.w(n + 0x35, label.encode("latin-1")[:5] + b"\0")
        self.m.w32(n + 0x3C, ready)
        self.node = n
        return n


def make_machine(rows, cat=0xFF):
    m = C.make_machine(cat=cat)
    C.init_animlookups(m)
    C.load_table(m, rows)
    return m, Events(m)


def _dispatch(m, name, owner=0x1111):
    pos = m.alloc(12)
    m.wf(pos, 10.0, 20.0, 30.0)
    return m.call(DISPATCH, args=(owner,), ecx=C.putstr(m, name), edx=pos)[0]


def bench_arm(check, w, big, small):
    """big/small＝AnimLookups 中 AWBS/AWST 的真档标签。"""
    m, ev = make_machine([("AWBS", big), ("AWST", small), ("DPES", "PeasantDeath")], cat=0xFF)
    cap = C.LabelCapture(m)
    # S1 经真分派器整链：SPLx<贴花名> → 臂 → 节点+0x35 标签 → 解析器 → 送达
    ev.set_node("AWBS")
    ret = _dispatch(m, "SPLxWSL0")
    check("b2:S1-spl-dispatch", ret == 1 and cap.labels == [big] and ev.arm_calls[0] == 1 and ev.geo_calls[0] == 1,
          "%s %s" % (ret, cap.labels))
    check("b2:S1-station2-not-involved", ev.st2_calls == [])
    # S2 FPT 臂（分派器按名首三字节取 p2=1）：FPT 专属门过 → 同形送达
    cap.labels = []
    ev.set_node("AWST")
    ev.fpt_ok = 1
    ret = _dispatch(m, "FPTxWSS0")
    check("b2:S2-fpt-gate-open", ret == 1 and cap.labels == [small], "%s %s" % (ret, cap.labels))
    # S3 FPT 专属门关 → 不送达（返回 1；几何体不被调用）
    cap.labels = []
    geo_before = ev.geo_calls[0]
    ev.fpt_ok = 0
    ret = _dispatch(m, "FPTxWSS0")
    check("b2:S3-fpt-gate-closed", ret == 1 and cap.labels == [] and ev.geo_calls[0] == geo_before, "%s %s" % (ret, cap.labels))
    # S4 SPL 臂节点标签 "NULL" → 不调解析器
    ev.set_node("NULL")
    cap.labels, cap.hits = [], [0]
    ret = _dispatch(m, "SPLxHBL1")
    check("b2:S4-spl-null-label", ret == 1 and cap.labels == [] and cap.hits[0] == 0, "%s %s %s" % (ret, cap.labels, cap.hits))
    # S5 表外码 INIT（真档 SplatData 的 INIT 记录）：解析器被调用、未送达
    ev.set_node("INIT")
    cap.labels, cap.hits = [], [0]
    ret = _dispatch(m, "SPLxINIT")
    check("b2:S5-spl-code-miss", ret == 1 and cap.labels == [] and cap.hits[0] == 1, str(cap.hits))
    # S6 节点未就绪（+0x3c==0）→ 臂返回 0、不送达
    ev.set_node("AWBS", ready=0)
    cap.labels, cap.hits = [], [0]
    ret = _dispatch(m, "SPLxWSL0")
    check("b2:S6-node-not-ready", ret == 0 and cap.labels == [] and cap.hits[0] == 0, str(ret))
    # S7 类别门：贴花音码首字母 'A' 需 DAT_6fb694a4 bit7；初值 0x7f（bit7 清）拒
    ev.set_node("AWBS")
    m.w32(C.CAT_WORD, 0x7F)
    cap.labels, cap.hits = [], [0]
    ret = _dispatch(m, "SPLxWSL0")
    check("b2:S7-splat-a-gate-init-mask", ret == 1 and cap.labels == [] and cap.hits[0] == 1, str(cap.hits))
    m.w32(C.CAT_WORD, 0xFF)
    # S8 直调臂（kind=0）同 S1
    cap.labels, cap.hits = [], [0]
    pos = m.alloc(12)
    m.wf(pos, 1.0, 2.0, 3.0)
    ret = m.call(ARM_SPL, args=(0x2222, 0), ecx=C.putstr(m, "WSL0"), edx=pos)[0]
    check("b2:S8-direct-arm", ret == 1 and cap.labels == [big], "%s %s" % (ret, cap.labels))
    # S9 分派器其余臂：SND 送达；无臂名（'MDL'）零调用
    cap.labels, cap.hits = [], [0]
    _dispatch(m, "SNDXDPES")
    snd = (cap.labels[:], cap.hits[0])
    cap.labels, cap.hits = [], [0]
    _dispatch(m, "MDLxABC")
    check("b2:S9-dispatch-snd-and-noarm", snd == (["PeasantDeath"], 1) and cap.hits[0] == 0, str(snd))
    w("执行台②（真分派器 FUN_6f765130＋真 SPL/FPT 臂 FUN_6f7646d0＋真解析器；贴花查表替身返回合成节点）：")
    w("  SPLxWSL0→节点标签 AWBS→%r；FPTxWSS0（FPT 门开）→AWST→%r；FPT 门关→零送达" % (big, small))
    w("  标签 NULL→零调用解析器；表外码 INIT→调用未送达；节点+0x3c==0→臂返回 0；类别字 0x7f（bit7 清）→AWBS 被首字 'A' 门拒")
    return ev


def _ctx(m, flags):
    c = m.alloc(0x200)
    m.w32(c + 0x54, flags)
    m.w32(c + 0x8, m.alloc(0x100))    # 节点旗数组（[节点*16+4] bit31＝抑制；全零）
    m.w32(c + 0xB4, m.alloc(0x100))
    return c


def _rec(m, name):
    """事件记录合成件：[rec+0xac]=骨矩阵号 0、[rec+0xc4..]=3 浮点位置向量、[rec+0xd0]=节点表（[+4] 非零＝有目标节点）、
    [rec+0xd8]=-1（走节点表路）、[rec+0x58]=内联事件名。"""
    r = m.alloc(0x100)
    t = m.alloc(8)
    m.w32(t + 4, 1)
    m.w32(r + 0xD0, t)
    m.w32(r + 0xD8, 0xFFFFFFFF)
    m.w(r + 0x58, name.encode("latin-1") + b"\0")
    return r


def bench_station(check, w, big, agmt_label):
    m, ev = make_machine([("DPES", "PeasantDeath"), ("AGMT", agmt_label), ("AWBS", big)])
    cap = C.LabelCapture(m)
    # I1 即时形：FUN_6f12f960(模型, 回调, 参) → [内容体+0xcc]=回调、[+0xd0]=参（内容体 bit7 门开）
    model, ctx = m.alloc(0x100), _ctx(m, 0x80)
    m.w32(model + 0x98, ctx)
    arg = 0x33334444
    m.call(SET_CB, args=(arg,), ecx=model, edx=STATION2)
    check("b3:I1-install-immediate", m.r32(ctx + 0xCC) == STATION2 and m.r32(ctx + 0xD0) == arg,
          "%x %x" % (m.r32(ctx + 0xCC), m.r32(ctx + 0xD0)))
    # I2 内容体 bit7 门关 → 不写
    model2, ctx2 = m.alloc(0x100), _ctx(m, 0x00)
    m.w32(model2 + 0x98, ctx2)
    m.call(SET_CB, args=(arg,), ecx=model2, edx=STATION2)
    check("b3:I2-install-gated", m.r32(ctx2 + 0xCC) == 0 and m.r32(ctx2 + 0xD0) == 0)
    # I3 模型无内容体（[模型+0x98]==0）：即时路跳过，无副作用
    model3 = m.alloc(0x100)
    m.call(SET_CB, args=(arg,), ecx=model3, edx=STATION2)
    check("b3:I3-install-no-content", m.r32(ctx + 0xCC) == STATION2 and m.r32(ctx2 + 0xCC) == 0)
    # I4 队列形（[模型+0x94] bit4）：队列 {计数 +0xc4, 基 +0xc8}；子节点 +0xc bit0 置者递归安装
    mq, cc1, cc2 = m.alloc(0x100), _ctx(m, 0x80), _ctx(m, 0x80)
    mc1, mc2 = m.alloc(0x100), m.alloc(0x100)
    m.w32(mc1 + 0x98, cc1)
    m.w32(mc2 + 0x98, cc2)
    m.w32(mq + 0x94, 0x10)
    base = m.alloc(12)
    n1, n2 = m.alloc(16), m.alloc(16)
    m.w32(mq + 0xC4, 1)
    m.w32(mq + 0xC8, base)
    m.w32(base + 8, n1)
    m.w32(n1, 0, n2, mc1, 1)
    m.w32(n2, 0, 0, mc2, 0)
    m.call(SET_CB, args=(arg,), ecx=mq, edx=STATION2)
    check("b3:I4-install-queue", m.r32(cc1 + 0xCC) == STATION2 and m.r32(cc1 + 0xD0) == arg and m.r32(cc2 + 0xCC) == 0,
          "%x %x" % (m.r32(cc1 + 0xCC), m.r32(cc2 + 0xCC)))
    # I5 薄包装 FUN_6f186d30(对象, 回调, 参=对象)：[对象+0x20]=内层模型
    obj = m.alloc(0x40)
    m.w32(obj + 0x20, model)
    m.call(SET_CB_WRAP, args=(obj,), ecx=obj, edx=STATION2)
    check("b3:I5-wrap-arg-is-owner", m.r32(ctx + 0xCC) == STATION2 and m.r32(ctx + 0xD0) == obj)

    holder = m.alloc(4)
    m.w32(holder, ctx)
    ev.st2_calls = []

    def fire(name, flags=0x80, cb=STATION2):
        m.w32(ctx + 0x54, flags)
        m.w32(ctx + 0xCC, cb)
        cap.labels, cap.hits = [], [0]
        ev.st2_calls = []
        r = _rec(m, name)
        m.call(FIRE, ecx=holder, edx=r)
        return r

    # J1 第二站：SNDX<码> → 真解析器 → 送达
    r = fire("SNDXDPES")
    check("b3:J1-station2-snd", cap.labels == ["PeasantDeath"] and cap.hits[0] == 1 and len(ev.st2_calls) == 1, str(cap.labels))
    ecx, edx, a1, a2 = ev.st2_calls[0]
    check("b3:J1-ecx-is-name-plus-4", ecx == r + 0x58 + 4 and a1 == 0 and a2 == 0, "%x %x %x %x" % (ecx, edx, a1, a2))
    check("b3:J1-edx-points-float3", m.rf(edx, 3) == [0.0, 0.0, 0.0], str(m.rf(edx, 3)))
    fire("SNDXAGMT")
    check("b3:J2-station2-second-code", cap.labels == [agmt_label], str(cap.labels))
    # J3/J4 第二站对其余事件对象零调用
    for name in ("SPLxHBL1", "SPNxHBP0", "MRFxABC", "UBRxXYZ"):
        fire(name)
        check("b3:J3-station2-ignores-%s" % name[:3], cap.labels == [] and cap.hits[0] == 0 and ev.st2_calls == [], name)
    # J5 第四字符任意（三字节掩码）：小写 x 同样分派
    fire("SNDxAGMT")
    check("b3:J5-fourth-char-free", cap.labels == [agmt_label], str(cap.labels))
    # J6 内容体 bit3 置 → 不调；J7 回调槽空 → 不调
    fire("SNDXDPES", flags=0x88)
    check("b3:J6-flag-bit3-suppresses", cap.labels == [] and ev.st2_calls == [], str(cap.labels))
    fire("SNDXDPES", cb=0)
    check("b3:J7-null-callback", cap.labels == [] and ev.st2_calls == [], str(cap.labels))
    # J8 表外码：解析器被调用未送达
    fire("SNDXZZZZ")
    check("b3:J8-miss", cap.labels == [] and cap.hits[0] == 1 and len(ev.st2_calls) == 1, str(cap.hits))
    # J9 第一站对照（同一事件记录、同一调用体）：SND 同形；SPL 走臂（节点标签 NULL→零送达但臂被调用）
    ev.set_node("NULL")
    g0 = ev.geo_calls[0]
    fire("SNDXDPES", cb=DISPATCH)
    snd = cap.labels[:]
    fire("SPLxHBL1", cb=DISPATCH)
    check("b3:J9-station1-snd", snd == ["PeasantDeath"], str(snd))
    check("b3:J9-station1-spl-runs-arm", cap.labels == [] and ev.geo_calls[0] == g0 + 1 and ev.st2_calls == [],
          "%d %d" % (g0, ev.geo_calls[0]))
    ev.set_node("AWBS")
    fire("SPLxWSL0", cb=DISPATCH)
    w("执行台③（真 FUN_6f12f960/6f186d30/6f77cdd0/0x6f76c6f0/FUN_6f765130）：")
    w("  安装：即时形写 [内容体+0xcc]=回调/[+0xd0]=参（bit7 门）；队列形递归传 bit0 子模型；薄包装以对象自身为参")
    w("  调用：ECX=记录+0x58+4、EDX=&3 浮点位置、栈参 (0,0)；第二站 SNDXDPES→PeasantDeath、SNDXAGMT→%r；SPL/SPN/MRF/UBR 零调用" % agmt_label)
    w("  第四字符任意（SNDx 同样分派）；内容体 bit3 置或回调槽空→不调；第一站对照：SND 同形、SPLxWSL0→臂→AWBS→%r" % big)
    return {"big": cap.labels[:]}


def run(check, w, big, small, agmt_label):
    tail = bench_arm(check, w, big, small)
    res = bench_station(check, w, big, agmt_label)
    # 第一站 SPLxWSL0 → 臂 → AWBS → BigWaterStep（与第二站同名的 SPL 事件零送达相对照）
    check("b2:J9-station1-spl-delivers", res["big"] == [big], str(res))
    return tail
