# probe_e0250h_walk_emu.py -- unicorn 执行台「单位行走步进链」真字节向量（v1，2026-11-30 B5 取证窗，E-0250 增补六）
#   复用 uc_emu32.py 的 Machine，跑 Game.dll 真实字节：真构造器（管理器/句柄表/格族/provider/簇生成器/CMoveReq）、
#   真时钟 walker、真管理器帧更新、真下单链。输入面：
#     · 替身（uc_emu32 既定，均与步进语义无关）：Storm 分配器两槽＝Machine.install_engine_alloc 的堆；
#       MSVCR120!isdigit＝纯函数（Float(字符串) 解析用）。
#     · 合成输入（显式列出，不读任何运行期值）：Agile 矩形四字段与速度上限 [Agile+0x80]、格族 768×384、provider 起点/朝向、
#       速度 190、目标、dt=0.025s、每帧速度增量（ramp 场景）。
#   场景：straight＝直线到点；facing＝初始朝向 π（原地转向）；ramp＝每帧速度增量 1.0 < 上限。
#   输出：静态 cell 真值（执行初始化 thunk 取得，不手抄）、逐帧位型表、到点帧与停止位型、关键函数调用计数、
#         邻位驱动 FUN_6f03be10 的格心吸附向量、独立 IEEE 参考模型的逐帧数值对拍（最大偏差）。
#   自检（任一不满足即退出码 3）：
#     a) 零页探测器零命中（SEH 之外的空指针解引用）
#     b) 再施加族/投射步进核/沿路径后退搬移体调用数全 0（三场景合计）
#     c) straight 到点帧＝103、停止世界坐标＝(−7766.80029, 1567.99170)（位型）；facing 前 5 帧速度 0 且朝向每帧 −0.4；
#        ramp 速度位型序列＝3f800000、≈2/3/4/5（3ffffffb/403ffffb/407ffff2/409ffffb）、40be0000
#     d) 参考模型对拍在容差内（世界位置 0.1〔直线行走 y 向 ±0.025 抖动〕、速度 0.04、朝向 0.02 rad、速度标量 1e-4）
#     e) FUN_6f03be10 向量：五个输入均返回 1 且输出＝所在格格心
#     f) 角度原语钉值：轴对齐向量配「略大的软开方模长」输出非零角（直线行走朝向 ±0.005 rad 抖动的来源）
#   不启动/不 attach War3.exe；不碰共享桥。输出确定性；末行给出此前全部输出的 sha256（双跑须同值）。
# 用法：python -I probe_e0250h_walk_emu.py <Game.dll>
import hashlib
import importlib.util
import math
import re
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_here = Path(__file__).resolve().parent


def _load(n):
    s = importlib.util.spec_from_file_location(n, _here / (n + ".py"))
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


UC = _load("uc_emu32")
OUT = []
OK = []


def W(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W("  自检失败：%s" % msg)


f32 = lambda b: struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]
bits = lambda v: struct.unpack("<I", struct.pack("<f", float(v)))[0]

AGILE = (-12544.0, -6400.0, 12032.0, 5888.0)   # 合成输入：矩形 (minx,miny,maxx,maxy)（E-0250 C11 Booty Bay 同值）
SPEED_CAP = 522.0                              # 合成输入：[Agile+0x80] 速度上限钳
START = (-8256.0, 1568.0)                      # 合成输入：provider 起点（世界）＝provider 域 (134, 249)
TARGET = (-7744.0, 1568.0)                     # 合成输入：目标（世界）＝provider 域 (150, 249)
SPEED = 190.0                                  # 合成输入：单位速度（世界单位/秒）→ 190/32＝5.9375
DT = 0.025                                     # 合成输入：GameTick 步长（秒）（E-0231：25ms/turn）
COUNTED = (                                    # (名, 入口) 调用计数
    ("6b6700", 0x6F6B6700), ("6b2480", 0x6F6B2480), ("6b2c70", 0x6F6B2C70), ("6b2dd0", 0x6F6B2DD0), ("6b57d0", 0x6F6B57D0),
    ("773bf0", 0x6F773BF0), ("773bb0", 0x6F773BB0), ("11fba0", 0x6F11FBA0), ("11fde0", 0x6F11FDE0), ("115650", 0x6F115650),
    ("116ee0", 0x6F116EE0), ("11c320", 0x6F11C320), ("11b060", 0x6F11B060), ("11cfd0", 0x6F11CFD0), ("11c570", 0x6F11C570),
    ("10bf30", 0x6F10BF30), ("10cb20", 0x6F10CB20), ("112460", 0x6F112460), ("112890", 0x6F112890), ("1135e0", 0x6F1135E0),
    ("f4860", 0x6F0F4860), ("f7170", 0x6F0F7170), ("f6c20", 0x6F0F6C20), ("f4390", 0x6F0F4390), ("f4250", 0x6F0F4250),
)


def build(dll):
    m = UC.Machine(dll)
    mu = m.mu
    mu.mem_map(0, 0x1000)
    names = {slot: (dll_, nm) for dll_, nm, slot, _ in m.imports}

    def tslot(va):
        assert m.r(va, 2) == b"\xff\x25"
        return m.r32(va + 2)

    m.install_engine_alloc(names[tslot(0x6F120628)], names[tslot(0x6F1205CE)])
    m.set_import(("MSVCR120.dll", "isdigit"), lambda mm, ab: (0, 1 if 0x30 <= (mm.r32(ab) & 0xFF) <= 0x39 else 0))
    susp = []

    def memhook(mu_, access, address, size, value, ud):
        if 4 <= address < 0x1000:
            susp.append((address, access))
        return True

    mu.hook_add(UC.unicorn.UC_HOOK_MEM_READ | UC.unicorn.UC_HOOK_MEM_WRITE | UC.unicorn.UC_HOOK_MEM_FETCH, memhook, begin=4, end=0xFFF)
    return m, susp


def run_thunks(m):
    """执行 .text 首部的静态初始化 thunk（mov edx,imm32; mov ecx,cell; jmp FUN_6f053b90＝Float(int)）与移动类型表构造壳。"""
    found = set()
    for lo, hi in ((0x6F001A00, 0x6F001E80), (0x6F003400, 0x6F0039A0), (0x6F006E00, 0x6F006F80)):
        data = m.r(lo, hi - lo)
        for mm in re.finditer(rb"\xba(.{4})\xb9(.{4})\xe9", data, re.S):
            found.add((lo + mm.start(), struct.unpack("<i", mm.group(1))[0], struct.unpack("<I", mm.group(2))[0]))
    for va, _imm, _cell in sorted(found):
        m.call(va, max_insns=2000)
    m.call(0x6F944720, max_insns=200000)
    return sorted(found)


def call(m, entry, args=(), ecx=None, edx=None):
    return m.call(entry, args=args, ecx=ecx, edx=edx, max_insns=8000000)[0]


def setup(m):
    call(m, 0x6F0337F0, ecx=0x69707365)                 # 管理器创建 → [0x6fbc5fb0]
    mgr = m.r32(0x6FBC5FB0)
    call(m, 0x6F033890)                                 # 句柄表
    ag = m.alloc(0x90)
    m.w32(0x6FBB82BC, ag)
    m.wf(ag + 0x6C, *AGILE)
    m.wf(ag + 0x80, SPEED_CAP)
    wh = m.alloc(8)
    m.w32(wh, 768, 384)
    call(m, 0x6F1072B0, args=(0x11223344, wh), ecx=mgr)  # 格族（mgr+0x234..+0x250）
    return mgr


def new_provider(m):
    pv = m.alloc(0x200)
    call(m, 0x6F0FC190, ecx=pv)                        # CPoPosCl 构造器
    m.w32(pv + 4, 0, 0)
    call(m, 0x6F11B1C0, args=(0,), ecx=pv)             # 复位 vt+0x0c：0.8/0.75/0.4/1.2
    return pv


def place_and_order(m, pv, facing=None, accel=None):
    wp = m.alloc(0x40)
    m.w32(wp, 0x6F995710, 1, m.r32(pv + 0x14), m.r32(pv + 0x18))   # SmartPosition 包装器（真自身句柄对）
    pos = m.alloc(12)
    m.wf(pos, START[0], START[1], 0.0)
    call(m, 0x6F03F020, args=(pos, 0), ecx=wp)          # 设置位置
    call(m, 0x6F03EC80, args=(0,), ecx=wp)              # 惰建 CLrPath
    capw = m.alloc(8)
    m.wf(capw, SPEED)
    call(m, 0x6F03F3E0, args=(capw,), ecx=wp)           # SmartPosition vt+0x18：cap=accel=min(speed,[Agile+0x80])÷32
    call(m, 0x6F11DA90, args=(1, 0, 0, 0, 0, 0, 0), ecx=pv)   # 复位站
    if facing is not None:
        m.w32(pv + 0x8C, bits(facing))                  # 合成输入：初始朝向
    outp = m.alloc(8)
    m.w32(outp, 0)
    call(m, 0x6F03B250, args=(1,), ecx=outp, edx=0)     # 新建 CPrClusterGen
    pg = m.r32(outp)
    req = m.alloc(0x10)
    call(m, 0x6F200970, ecx=req)                        # CMoveReq 构造器
    call(m, 0x6F11A570, args=(req,), ecx=pg)
    m.w32(req + 8, m.r32(pg + 0x14), m.r32(pg + 0x18))
    call(m, 0x6F773630, args=(bits(TARGET[0]), bits(TARGET[1]), 0), ecx=req)   # 设目标（按值 {x,y,0}）
    call(m, 0x6F773230, args=(pv,), ecx=req)            # 登记成员
    call(m, 0x6F119FA0, args=(pv, 1), ecx=pg)           # 激活槽条目
    call(m, 0x6F7737F0, ecx=req)                        # 分派 → FUN_6f118440
    if accel is not None:
        m.w32(pv + 0xB4, bits(accel))                   # 合成输入：每帧速度增量
    k = m.r32(m.r32(0x6FBC5FB0) + 0x3B8)
    return wp, k, m.r32(k + 0x3C)


def read_world(m, wp):
    out = m.alloc(16)
    call(m, 0x6F03D790, args=(out,), ecx=wp)            # GetUnitX/Y 核心
    return m.r32(out, 2)


def wrap(a):
    """角度差折回 FUN_6f11fe70(out, edx=&y, 栈=&x)＝fold(x−y)：|d|≤π 原值；d>π 减 2π；d<−π 加 2π（只折一次，±π 不动）。
    执行台黑盒：fold(π)=π、fold(−π)=−π、fold(6)=−0.28319、fold(12)=5.71681。"""
    if a > math.pi:
        return a - 2 * math.pi
    if a < -math.pi:
        return a + 2 * math.pi
    return a


def ref_model(facing0, accel, nframes, rad=0.8, gate=1.2, turn=0.4):
    """独立 IEEE 参考模型（纯 Python；不读盘面任何表）。帧序＝引擎：先在 pos(now) 判到点，再积分速度/朝向，速度作用于下一区间。"""
    cap = SPEED / 32.0
    x = (START[0] - AGILE[0]) / 32.0
    y = (START[1] - AGILE[1]) / 32.0
    ax = (TARGET[0] - AGILE[0]) / 32.0
    ay = (TARGET[1] - AGILE[1]) / 32.0
    f = facing0
    spd = 0.0
    vx = vy = 0.0
    rows = []
    stop = None
    for fr in range(nframes):
        dist = math.hypot(ax - x, ay - y)
        diff = wrap(math.atan2(ay - y, ax - x) - f)
        if dist <= rad:
            spd = 0.0
            vx = vy = 0.0
            stop = fr
            rows.append((x, y, 0.0, 0.0, spd, f))
            break
        # 引擎的累加基数是「当前速度向量的模」（软开方；真字节里受三角表范数误差影响，略小于上一帧标量），
        # 不是上一帧的速度标量；IEEE 模型里二者之差 ≤1e-6。
        spd = 0.0 if abs(diff) >= gate else min(math.hypot(vx, vy) + accel, cap)
        if diff != 0.0:
            f = wrap(f + math.copysign(min(abs(diff), turn), diff))
        vx, vy = spd * math.cos(f), spd * math.sin(f)
        rows.append((x, y, vx, vy, spd, f))
        x += vx * DT
        y += vy * DT
    return rows, stop


def scenario(dll, name, nframes, facing=None, accel=None, show=()):
    m, susp = build(dll)
    mgr = setup(m)
    pv = new_provider(m)
    wp, k, c = place_and_order(m, pv, facing, accel)
    cnt = {}

    def mk(n):
        def cb(mu_, address, size, ud):
            cnt[n] = cnt.get(n, 0) + 1
        return cb

    for n, va in COUNTED:
        m.mu.hook_add(UC.unicorn.UC_HOOK_CODE, mk(n), begin=va, end=va)
    dt = m.alloc(4)
    m.w32(dt, bits(DT))
    head = mgr + 0x14
    rows = []
    for fr in range(nframes):
        call(m, 0x6F032600, args=(dt,), ecx=head)       # 时钟 walker
        call(m, 0x6F030850)                             # 管理器帧更新
        r = m.r32(m.r32(mgr + 0x3B8) + 0x28)
        wx, wy = read_world(m, wp)
        rows.append({"fr": fr, "carry": m.r32(head + 0x40), "fno": m.r32(head + 0x44), "wx": wx, "wy": wy,
                     "vx": m.r32(pv + 0x80), "vy": m.r32(pv + 0x84), "bx": m.r32(pv + 0x78), "by": m.r32(pv + 0x7C),
                     "spd": m.r32(r + 0x20), "hdg": m.r32(r + 0x24), "fl": m.r32(r + 0x28), "k5c": m.r32(k + 0x5C),
                     "an": m.r32(c + 0x50), "bn": m.r32(c + 0x70)})
    W("\n==== 场景 %s（帧数 %d；初始朝向 %s；每帧速度增量 %s） ====" % (name, nframes, "0" if facing is None else "π", "缺省=cap" if accel is None else "%g" % accel))
    W("P: cap[P+0x88]=%08x accel[P+0xb4]=%08x 半径[P+0xb0]=%08x 最大转向[P+0xb8]=%08x 角度门[P+0xbc]=%08x" % tuple(m.r32(pv + o) for o in (0x88, 0xB4, 0xB0, 0xB8, 0xBC)))
    W("C: 搜索预算[C+0x9c]=%08x 通行掩码[C+0xb4]=%08x 字[C+0x84]=%08x 字[C+0x86]=%04x 旗[C+0x88]=%08x" % (m.r32(c + 0x9C), m.r32(c + 0xB4), m.r32(c + 0x84), m.r32(c + 0x86) & 0xFFFF, m.r32(c + 0x88)))
    W("帧 | carry 帧号 | 世界 x y（位型） | 速度 x y（位型） | 基点 x y（位型） | 记录 spd hdg fl | A 计数 B 计数")
    for d in rows:
        if d["fr"] in show:
            W("%3d | %08x %d | %12.5f %12.5f (%08x %08x) | %11.6f %11.6f (%08x %08x) | %08x %08x | %08x %08x %08x | %d %d" % (
                d["fr"], d["carry"], d["fno"], f32(d["wx"]), f32(d["wy"]), d["wx"], d["wy"], f32(d["vx"]), f32(d["vy"]), d["vx"], d["vy"],
                d["bx"], d["by"], d["spd"], d["hdg"], d["fl"], d["an"], d["bn"]))
    stop = next((d for d in rows if d["fr"] > 0 and (d["fl"] & 0x10000)), None)
    if stop is not None:
        W("到点帧＝%d：世界 (%.5f, %.5f) 位型 (%08x, %08x)；记录旗 %08x；下一帧簇清空＝%s" % (
            stop["fr"], f32(stop["wx"]), f32(stop["wy"]), stop["wx"], stop["wy"], stop["fl"],
            "是" if stop["fr"] + 1 < len(rows) and rows[stop["fr"] + 1]["bn"] == 0 and m.r32(c + 0x74) == 0xFFFFFFFF else "否/未观测"))
    W("调用计数：%s" % " ".join("%s=%d" % (n, cnt.get(n, 0)) for n, _v in COUNTED))
    W("零页探测命中：%d" % len(susp))
    A(not susp, "零页探测命中 %d" % len(susp))
    for n in ("6b6700", "6b2480", "6b2c70", "6b2dd0", "6b57d0", "773bf0", "773bb0", "11fba0", "11fde0", "115650"):
        A(cnt.get(n, 0) == 0, "场景 %s 中 %s 调用数期望 0 实得 %d" % (name, n, cnt.get(n, 0)))
    ref, _s = ref_model(facing or 0.0, accel if accel is not None else SPEED / 32.0, nframes)
    dp = dv = dh = ds = 0.0
    nbit = 0
    for d, rr in zip(rows, ref):
        px, py = f32(d["wx"]), f32(d["wy"])
        dp = max(dp, abs(px - (AGILE[0] + 32 * rr[0])), abs(py - (AGILE[1] + 32 * rr[1])))
        dv = max(dv, abs(f32(d["vx"]) - rr[2]), abs(f32(d["vy"]) - rr[3]))
        dh = max(dh, abs(wrap(f32(d["hdg"]) - rr[5])))
        ds = max(ds, abs(f32(d["spd"]) - rr[4]))
        nbit += 1 if d["spd"] == bits(rr[4]) else 0
    W("参考模型对拍（%d 帧）：最大偏差 世界位置 %.5f、速度 %.5f、朝向 %.5f rad、速度标量 %.6f；速度位型逐位相等帧数 %d/%d" % (
        min(len(rows), len(ref)), dp, dv, dh, ds, nbit, min(len(rows), len(ref))))
    A(dp <= 0.1, "场景 %s 世界位置偏差 %.5f 超容差" % (name, dp))
    A(dv <= 0.04, "场景 %s 速度偏差 %.5f 超容差" % (name, dv))
    A(dh <= 0.02, "场景 %s 朝向偏差 %.5f 超容差" % (name, dh))
    A(ds <= 1e-4, "场景 %s 速度标量偏差 %.6f 超容差" % (name, ds))
    return rows, cnt, m


def main():
    dll = sys.argv[1]
    W("probe_e0250h_walk_emu v1（unicorn %s；Game.dll 真实字节；uc_emu32.Machine）" % UC.unicorn.__version__)
    W("Game.dll sha256 %s" % hashlib.sha256(open(dll, "rb").read()).hexdigest())
    W("合成输入：Agile=%s [Agile+0x80]=%g 起点(世界)=%s 目标(世界)=%s 速度=%g dt=%g" % (AGILE, SPEED_CAP, START, TARGET, SPEED, DT))
    m0, _s = build(dll)
    th = run_thunks(m0)
    W("\n==== 静态 cell 真值（执行初始化 thunk 取得；thunk 数 %d）====" % len(th))
    cells = (0x6FBB8268, 0x6FBC5FD0, 0x6FBC5FD8, 0x6FBC5FDC, 0x6FBC6700, 0x6FBC670C, 0x6FBC6714, 0x6FBC671C, 0x6FBB8238, 0x6FBB81F4, 0x6FBB81E4, 0x6FBB822C, 0x6FBB81DC)
    for cell in cells:
        W("  [%08x] = %08x (%.9g)" % (cell, m0.r32(cell), f32(m0.r32(cell))))
    c_off = [t for t in th if t[2] == 0x6FBE4608]
    if c_off:
        W("  [%08x] = %08x (%.9g)（thunk %08x）" % (0x6FBE4608, m0.r32(0x6FBE4608), f32(m0.r32(0x6FBE4608)), c_off[0][0]))
    tab = m0.r32(0x6FBC5FF8 + 0 * 0x70)
    W("  移动类型调度表 [0x6fbc5ff8] 首 8 字＝%s（构造壳 ctor 为空 → 盘面态全零；运行期由数据装载填充＝本台未装载）" % " ".join("%08x" % m0.r32(0x6FBC5FF8 + 4 * i) for i in range(8)))
    A(m0.r32(0x6FBB8268) == 0x43960000 and m0.r32(0x6FBB8238) == 0x42000000 and m0.r32(0x6FBB81F4) == 0x41000000 and m0.r32(0x6FBB81E4) == 0x40800000,
      "cell 真值钉值不符：重同步间隔 300／钳制留界 32／邻位半宽 8／外扩步长 4")
    del tab
    # ---- 邻位驱动 FUN_6f03be10（非单位支）：空可走格上候选点＝格心 ----
    m0.w32(0x6FBEC494, 0xFFFFFFFF)
    m0.w32(0x6FBEC48C, 0xFFFFFFFF)
    setup(m0)
    qb = m0.r32(m0.r32(0x6FBC5FB0) + 0x250)
    gb = m0.r32(qb + 0x1C)
    W("路径上下文（查询对象 B＝[mgr+0x250]）+0x1c 格＝%08x：宽 %d 高 %d，+0x64=%08x (%.9g)  +0x68=%08x (%.9g)（裸格族构造器的退化态；实战由地图装载填充）" % (
        gb, m0.r32(gb + 0x3C), m0.r32(gb + 0x40), m0.r32(gb + 0x64), f32(m0.r32(gb + 0x64)), m0.r32(gb + 0x68), f32(m0.r32(gb + 0x68))))
    A(m0.r32(gb + 0x3C) == 1 and m0.r32(gb + 0x40) == 1 and m0.r32(gb + 0x64) == 0 and m0.r32(gb + 0x68) == 0x7F000000,
      "查询对象 B 的路径上下文须为裸构造态（1×1 格、+0x64=0、+0x68=FLT_MAX），否则「台内寻路层退化」的前提不成立")
    W("\n==== 邻位驱动 FUN_6f03be10(&x,&y,0.0,槽位 0)：空可走格（格值 0x00ffffff、掩码 0）上的候选点 ====")
    W("输入 provider (x,y) | 返回 | 输出 provider (x,y) | 输出位型")
    for px, py in ((134.5, 249.5), (134.3, 249.7), (134.0, 249.0), (135.25, 250.9), (134.99, 249.01)):
        xa = m0.alloc(8)
        m0.wf(xa, AGILE[0] + 32.0 * px, AGILE[1] + 32.0 * py)
        r = call(m0, 0x6F03BE10, args=(0, 0), ecx=xa, edx=xa + 4)
        ox, oy = f32(m0.r32(xa)), f32(m0.r32(xa + 4))
        W("(%8.4f, %8.4f) | %d | (%9.5f, %9.5f) | %08x %08x" % (px, py, r, (ox - AGILE[0]) / 32.0, (oy - AGILE[1]) / 32.0, m0.r32(xa), m0.r32(xa + 4)))
        A(r == 1 and abs((ox - AGILE[0]) / 32.0 - (math.floor(px) + 0.5)) < 1e-4 and abs((oy - AGILE[1]) / 32.0 - (math.floor(py) + 0.5)) < 1e-4,
          "FUN_6f03be10 向量 (%g,%g) 期望格心实得 (%.5f,%.5f) ret=%d" % (px, py, (ox - AGILE[0]) / 32.0, (oy - AGILE[1]) / 32.0, r))
    # ---- 朝向抖动来源：角度原语在轴对齐向量上的输出（实参取自帧内追踪；mag＝调用方传入的软开方模长）----
    W("\n==== 角度原语 FUN_6f1b6f70(ecx=&{x,y}, 栈:&out,&mag)：acos(dx/mag) 经表查；轴对齐向量的模长因软开方相对误差略大于 dx ====")
    W("vec x y | 传入模长 | 角度输出（位型） | IEEE acos(x/模长)")
    for vx, vy, mag, want in ((0x417DA010, 0x00000000, 0x417DA0F7, 0x3BACABDA), (0x41800000, 0x00000000, 0x41800000, 0x00000000),
                              (0x40BDFF4F, 0x3D002869, 0x40BDFFF2, 0x3BA82C62), (0x417B4020, 0xBA4C0000, 0x417B40F7, None)):
        vec = m0.alloc(8)
        out_ = m0.alloc(4)
        magp = m0.alloc(4)
        m0.w32(vec, vx, vy)
        m0.w32(magp, mag)
        r = call(m0, 0x6F1B6F70, args=(out_, magp), ecx=vec)
        got = m0.r32(r)
        W("%08x %08x | %08x (%.6f) | %08x (%.6f) | %.6f" % (vx, vy, mag, f32(mag), got, f32(got), math.acos(max(-1.0, min(1.0, f32(vx) / f32(mag))))))
        if want is not None:
            A(got == want, "角度原语钉值 vec=(%08x,%08x) mag=%08x 期望 %08x 实得 %08x" % (vx, vy, mag, want, got))
    show_s = set(range(0, 9)) | set(range(99, 110))
    rows, cnt, _m = scenario(dll, "straight", 110, show=show_s)
    stop = next((d for d in rows if d["fr"] > 0 and (d["fl"] & 0x10000)), None)
    A(stop is not None and stop["fr"] == 103, "straight 到点帧期望 103 实得 %s" % (stop["fr"] if stop else None))
    A(stop is not None and (stop["wx"], stop["wy"]) == (0xC5F2B667, 0x44C3FFBC), "straight 停止位型期望 c5f2b667/44c3ffbc 实得 %s" % ("%08x/%08x" % (stop["wx"], stop["wy"]) if stop else None))
    A(all(d["spd"] == 0x40BE0000 for d in rows[:103]), "straight 前 103 帧速度位型应恒为 40be0000")
    rows_f, _c, _m = scenario(dll, "facing", 30, facing=math.pi, show=set(range(0, 11)))
    A(all(f32(d["vx"]) == 0.0 and f32(d["vy"]) == 0.0 for d in rows_f[:5]), "facing 前 5 帧速度应为 0")
    A(all(abs(wrap(f32(rows_f[i + 1]["hdg"]) - f32(rows_f[i]["hdg"])) + 0.4) < 2e-6 for i in range(4)), "facing 前 5 帧朝向应每帧 −0.4")
    rows_r, _c, _m = scenario(dll, "ramp", 14, accel=1.0, show=set(range(0, 14)))
    A(rows_r[0]["spd"] == 0x3F800000 and rows_r[5]["spd"] == 0x40BE0000
      and all(abs(f32(d["spd"]) - v) < 1e-4 for d, v in zip(rows_r[1:5], (2.0, 3.0, 4.0, 5.0))),
      "ramp 速度位型序列不符（期望 3f800000、2/3/4/5 的邻域、40be0000）：%s" % " ".join("%08x" % d["spd"] for d in rows_r[:6]))
    W("\n==== 自检 ====")
    W("通过 %d／%d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    print(body, end="")
    print("输出 sha256=%s" % hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if all(OK) else 3


if __name__ == "__main__":
    sys.exit(main())
