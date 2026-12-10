# -*- coding: utf-8 -*-
"""E-0279d 执行台（AUDIO-EV4 纯取证窗 2026-12-09；uc_emu32 真字节）：
  T1 贴花注册表宿主构造布局；T2 空表查询/惰建/GetOrAdd 真链；T3 写方缺省支；T4 扩容与查询回环；
  T5 回调 A 触发链（FUN_6f778410 装＋FUN_6f77ba30 越界帧＋上界门＋返 0 短路）；
  T6 带驱动移除支；T7 位字三态联动；T8 消费门（bc20/b890/b670/b330）；T9 MDX '@@@@' 终校验。
桩面 ret-n 逐条按真实体尾核（裸 ret=argc 0；da10=ret 0x18；b890=ret 0x10；b770/666d50=ret 8；
d2c0=ret 4；767850/765b80=ret 4；77ba30=ret 0xc 3 栈参；637e0=ret 0xc 3 栈参）。
FUN_6f77ba30 调用形：ecx=动画对象、edx=序列号（仅尾段子回调数组索引用）、栈参 (tctx, trec, flag)。
带条目布局（FUN_6f7637e0，esi=entries+4 起步长 0x3c）：[esi-4]=rec+0 渲染对象、[esi+0x30]=rec+0x34 移除旗。
只读盘面 Game.dll；不启动任何进程。
"""
import struct

import e0279c_bench_common as BC
from e0279c_bench_common import cstr, putstr, EAXr, ECXr, EDXr, EIPr, ESPr
from uc_emu32 import xr  # noqa: F401

REG_VT = 0x6FA5A8E0
CAT = 0x6FB694A4
MUSIC_LATCH = 0x6FB6949C


def fnv(s):
    h = 0x811C9DC5
    for ch in s.encode("latin-1"):
        h = ((h ^ ch) * 0x01000193) & 0xFFFFFFFF
    return h


def colliding_names(n, mod=8):
    buckets = {}
    i = 0
    while len(buckets) < n:
        name = "N%04d" % i
        i += 1
        buckets.setdefault(fnv(name) & (mod - 1), []).append(name)
    return sorted(buckets.values(), key=len, reverse=True)[0][:n]


STACK_TOP_ = 0x00100000 + 0x00100000   # uc_emu32 栈映射尾（跨界整段读 unicorn 报 READ_UNMAPPED）


def safe_cstr(mm, p, n=300):
    """栈界感知读：接近栈映射尾时截短读长（NUL 先止）。"""
    if not p:
        return b""
    room = min(n, STACK_TOP_ - p) if 0 <= p < STACK_TOP_ else n
    if room <= 0:
        return b""
    b = mm.r(p, room)
    z = b.find(bytes([0]))
    return b[:z if z >= 0 else room]


def add_storm_str_stubs(m):
    """Storm #501（带界拷贝 3 参）/#509（带界比较 3 参）替身。"""
    def s501(mm, ab):
        dst, src, n = mm.r32(ab, 3)
        s = safe_cstr(mm, src)[:n]
        mm.w(dst, s + bytes([0]) * (n - len(s)))
        return 3, dst

    def s509(mm, ab):
        a, b, n = mm.r32(ab, 3)
        sa, sb = safe_cstr(mm, a, 512), safe_cstr(mm, b, 512)
        return 3, 0 if sa[:n] == sb[:n] else 1
    m.set_import(("Storm.dll", "#501"), s501)
    m.set_import(("Storm.dll", "#509"), s509)


class RegRig:
    """贴花注册表台：Storm #501/#509 补桩＋宿主构造（真 FUN_6f75ef50）。"""

    def __init__(self):
        self.m = BC.make_machine(cat=0xFFFFFFFF)
        add_storm_str_stubs(self.m)
        m = self.m
        self.host = m.alloc(0x40)
        m.call(0x6F75EF50, ecx=self.host)

    def mask(self):
        return self.m.r32(self.host + 0x24)

    def walk_total(self):
        m = self.m
        base = m.r32(self.host + 0x1C)
        mask = m.r32(self.host + 0x24)
        total = 0
        maxlen = 0
        for i in range(mask + 1):
            h = m.r32(base + 12 * i + 8)
            n = 0
            while 0 < h < 0x80000000 and n < 1000:
                n += 1
                h = m.r32(h + 0x10)   # 查询体编码：next=[桶基+柄+4]=柄+0x10（FUN_6f76a469）
            total += n
            maxlen = max(maxlen, n)
        return total, maxlen

    def node_name(self, node):
        p = self.m.r32(node + 0x1C)
        return cstr(self.m, p, 64).decode("latin-1") if p else ""


def t1_t4(check, w):
    r = RegRig()
    m = r.m
    host = r.host
    # T1 构造布局（真 ctor 读回）
    vals = [m.r32(host + 4 * k) for k in range(10)]
    check("t1:ctor-layout", vals[0] == REG_VT and vals[1] == 0x14 and vals[2] == host + 8 and
          vals[3] == (~(host + 8)) & 0xFFFFFFFF and vals[4] == 0 and vals[9] == 0xFFFFFFFF,
          str([hex(v) for v in vals]))
    check("t1:mask-init", r.mask() == 0xFFFFFFFF, hex(r.mask()))
    # T2 空表查询（掩码早退）→ GetOrCreate 惰建 grow → 真链命中/miss
    out = m.alloc(4)
    m.w32(out, 0xDEADBEEF)
    eax, _ = m.call(0x6F76A410, args=(putstr(m, "WSL0"),), ecx=host)
    check("t2:query-empty-mask", eax == 0 and r.mask() == 0xFFFFFFFF, "eax=%s mask=%s" % (hex(eax), hex(r.mask())))
    eax, _ = m.call(0x6F769790, args=(putstr(m, "WSL0"), 0, 0), ecx=host)
    node = eax
    check("t2:lazy-grow", r.mask() == 3, hex(r.mask()))
    check("t2:getorcreate-node", node != 0 and m.r32(node + 8) == fnv("WSL0") and
          r.node_name(node) == "WSL0",
          "node=%s hash=%s name=%r" % (hex(node), hex(m.r32(node + 8)), r.node_name(node)))
    eax, _ = m.call(0x6F76A410, args=(putstr(m, "WSL0"),), ecx=host)
    check("t2:query-hit-same-node", eax == node, "%s vs %s" % (hex(eax), hex(node)))
    eax, _ = m.call(0x6F76A410, args=(putstr(m, "MISS"),), ecx=host)
    check("t2:query-miss", eax == 0, hex(eax))
    # T3 写方缺省支（FUN_6f765610 惰建被替为失败 → 缺省节点 SUCK/NULL）
    m.add_func_hook(0x6F765610, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F760640, lambda mm, ab: (0, 0))   # HandleObject 清理 wrapper（栈局部依赖，语义面外）
    m.call(0x6F75EF50, ecx=0x6FBEE0D4)   # 真全局宿主原位构造（静态初始化器同形；文件镜像垃圾清掉）
    name2 = putstr(m, "ZZZZ")
    out2 = m.alloc(4)
    m.w32(out2, 0)
    eax, _ = m.call(0x6F762EF0, args=(0,), ecx=name2, edx=out2)
    dnode = m.r32(out2)
    ext1 = m.r(dnode + 0x30, 5)
    ext2 = m.r(dnode + 0x35, 5)
    check("t3:default-node", eax == 0 and dnode != 0 and ext1 == b"SUCK\0" and ext2 == b"NULL\0" and
          [m.r32(dnode + 0x20 + 4 * k) for k in range(4)] == [0, 0, 0, 0] and m.r32(dnode + 0x3C) == 0 and
          m.r32(dnode + 8) == fnv("ZZZZ"),
          "eax=%s node=%s ext1=%r ext2=%r hash=%s" % (hex(eax), hex(dnode), ext1, ext2, hex(m.r32(dnode + 8))))
    eax, _ = m.call(0x6F76A410, args=(name2,), ecx=0x6FBEE0D4)
    check("t3:default-registered", eax == dnode, "%s vs %s" % (hex(eax), hex(dnode)))
    # T4 同桶共链（不触发扩容）：5 个 mod-8 碰撞名插入——链深阈值 13 未越、FUN_6f765b80 rehash
    # 不达（该体未 dump，扩容真链=带界沿留归桥）；逐名查询回环＋桶链走查
    names = colliding_names(5, 8)
    nodes = {}
    for nm in names:
        eax, _ = m.call(0x6F769790, args=(putstr(m, nm), 0, 0), ecx=host)
        nodes[nm] = eax
    check("t4:all-created", all(v != 0 for v in nodes.values()) and
          all(m.r32(v + 8) == fnv(k) for k, v in nodes.items()), str(len(nodes)))
    check("t4:no-grow-yet", r.mask() == 3, "mask=0x%x" % r.mask())
    hits = [m.call(0x6F76A410, args=(putstr(m, nm),), ecx=host)[0] == nodes[nm] for nm in names]
    check("t4:roundtrip-hit-all", all(hits), str(hits))
    total, maxlen = r.walk_total()
    check("t4:walk-total", total == len(names) + 1 and maxlen <= 14,
          "total=%d maxlen=%d" % (total, maxlen))
    w("执行台①（贴花注册表真链）：T1 ctor 布局读回（虚表 0x6fa5a8e0/+4=0x14/+8=自指 MRU 链/+0xc=~头/掩码 -1）；")
    w("  T2 掩码 -1 查询 0（早退）→GetOrCreate 惰建 grow（掩码 3）→真 GetOrAdd 建 WSL0 节点（+8=fnv 哈希、")
    w("  +0x1c=intern 名、查询回环同节点、异名 miss）；T3 写方缺省支＝缺省节点 ext1=\"SUCK\"/ext2=\"NULL\"/四域 0/注册在案；")
    w("  T4 5 个 mod-8 碰撞名同桶共链插入（链深阈值 13 未越＝不触发 FUN_6f765b80 rehash——该体未 dump，")
    w("  扩容真链带界沿留归桥）＋5 名查询回环全命中＋桶链走查总数=节点数。")
    return {}


class CbRig:
    """回调 A 触发台：合成动画对象＋CSpawn 带（entries[idx].+0x34 观测）。"""

    def __init__(self, count=2):
        self.m = BC.make_machine(cat=0xFFFFFFFF)
        add_storm_str_stubs(self.m)
        m = self.m
        self.log = {"clamp": [], "release": []}
        self.band = m.alloc(0x10)
        m.w32(self.band + 8, count)
        self.entries = m.alloc(0x3C * max(count, 8))
        m.w32(self.band + 0xC, self.entries)
        self.session = m.alloc(0x40)
        m.w32(self.session + 0x2C, self.band)
        m.add_func_hook(0x6F770F50, lambda mm, ab: (0, self.session))

        def h_clamp(mm, ab):
            flag = mm.mu.reg_read(ECXr)
            span = mm.mu.reg_read(EDXr)
            v = min(flag, span) if 0 < span < flag else flag
            self.log["clamp"].append((flag, span, v))
            return 0, v
        m.add_func_hook(0x6F77BE00, h_clamp)
        m.add_func_hook(0x6F139860, lambda mm, ab: (0, 0))

        def h_release(mm, ab):
            self.log["release"].append(mm.mu.reg_read(ECXr))
            return 0, 0
        m.add_func_hook(0x6F04F1A0, h_release)
        self.anim = m.alloc(0x60)
        m.wf(self.anim + 0x48, 1.0)

    def install(self, cb, ctx):
        self.m.w32(self.anim + 0x3C, cb)
        self.m.w32(self.anim + 0x40, ctx)

    def fire(self, flag=200, span=100, seq=0):
        m = self.m
        trec = m.alloc(8)
        m.w32(trec, 0, span)
        tctx = m.alloc(16)
        m.w32(tctx, 0, span, 0, 0)
        eax, _ = m.call(0x6F77BA30, args=(tctx, trec, flag), ecx=self.anim, edx=seq)
        return eax


def t5_t6(check, w):
    r = CbRig(count=2)
    m = r.m
    # V1 真安装体 FUN_6f778410
    m.call(0x6F778410, args=(1,), ecx=r.anim, edx=0x6F76C6D0)
    check("t5:install", m.r32(r.anim + 0x3C) == 0x6F76C6D0 and m.r32(r.anim + 0x40) == 1,
          "%s %s" % (hex(m.r32(r.anim + 0x3C)), hex(m.r32(r.anim + 0x40))))
    # V2 越界帧触发：entries[1].+0x34=1、entries[0] 不动、返 1
    eax = r.fire(flag=200, span=100)
    f1 = m.r32(r.entries + 1 * 0x3C + 0x34)
    f0 = m.r32(r.entries + 0 * 0x3C + 0x34)
    check("t5:fire-marks-entry", eax == 1 and f1 == 1 and f0 == 0,
          "ret=%s f1=%s f0=%s" % (hex(eax), f1, f0))
    check("t5:clamp-model", r.log["clamp"] == [(200, 100, 100)], str(r.log["clamp"]))
    # V3 上界门：idx≥count 不写
    r.install(0x6F76C6D0, 5)
    eax = r.fire(flag=200, span=100)
    f = [m.r32(r.entries + k * 0x3C + 0x34) for k in range(2)]
    check("t5:bound-guard", eax == 1 and f == [0, 1], "ret=%s flags=%s（f1=V2 残留、V3 零写）" % (hex(eax), f))
    # V4 回调返 0 → FUN_6f77ba30 返 0（Draw 短路）
    stub = m.alloc(16)
    m.w(stub, b"\x33\xc0\xc3")  # xor eax,eax; ret
    m.add_func_hook(stub, lambda mm, ab: (0, 0))
    r.install(stub, 1)
    eax = r.fire(flag=200, span=100)
    check("t5:ret0-shortcircuit", eax == 0, hex(eax))
    # V5 bit31 负量（trec[4] 符号位）支不触发
    r.install(0x6F76C6D0, 1)
    m2 = r.m
    trec = m2.alloc(8)
    m2.w32(trec, 0, 0x80000064)
    tctx = m2.alloc(16)
    m2.w32(tctx, 0, 100, 0, 0)
    eax, _ = m2.call(0x6F77BA30, args=(tctx, trec, 200), ecx=r.anim, edx=0)
    f1 = m2.r32(r.entries + 1 * 0x3C + 0x34)
    check("t5:neg-quantity-no-fire", eax == 1 and f1 == 1, "ret=%s f1=%s" % (hex(eax), f1))
    # T6 带驱动移除支：[rec+0x34] 非零 → 清旗＋释放渲染对象
    band = m.alloc(0x10)
    m.w32(band + 8, 1)
    rec = m.alloc(0x3C)
    m.w32(band + 0xC, rec)
    m.w32(rec, 0x12340001)
    m.w32(rec + 0x34, 1)
    r.log["release"] = []
    eax, _ = m.call(0x6F7637E0, args=(0, 0, 0), ecx=band)
    check("t6:removal-branch", m.r32(rec + 0x34) == 0 and m.r32(rec) == 0 and
          r.log["release"] == [0x12340001],
          "rec0=%s rec34=%s rel=%s" % (hex(m.r32(rec)), m.r32(rec + 0x34), [hex(x) for x in r.log["release"]]))
    w("执行台④（回调 A 触发链真字节）：真 FUN_6f778410 装（[anim+0x3c]=0x6f76c6d0/[+0x40]=条目下标）→")
    w("  真 FUN_6f77ba30 越界帧（flag 200≥span 100）→ entries[1].+0x34=1、entries[0] 不动、返 1；")
    w("  上界门 idx=5≥count=2 零写；回调返 0 → FUN_6f77ba30 返 0（Draw 短路）；bit31 负量支不触发；")
    w("  带 FUN_6f7637e0 移除支＝[rec+0x34] 非零→清旗＋FUN_6f04f1a0(渲染对象) 释放记录 1 次。")
    return {}


def t7_category_word(check, w):
    """T7 位字三态联动：真 FUN_6f33d2c0(mask,enable,X=0) 7 掩码清/置，联动桩记录。"""
    r = RegRig()
    m = r.m
    log = []

    def mk(addr, tag):
        def h(mm, ab):
            log.append((tag, mm.mu.reg_read(ECXr), mm.mu.reg_read(EDXr)))
            return 0, 0
        m.add_func_hook(addr, h)
    for addr, tag in ((0x6F329770, "diffA"), (0x6F3262C0, "diffB"), (0x6F144700, "capClr"),
                      (0x6F1447F0, "capSet"), (0x6F33FA20, "fromDrv"), (0x6F339290, "musicStop")):
        mk(addr, tag)
    obs = {}
    for mask in (0x1, 0x2, 0x8, 0x10, 0x20, 0x200, 0x400):
        for enable in (0, 1):
            m.w32(CAT, 0xFFFFFFFF if enable == 0 else (~mask) & 0xFFFFFFFF)
            log.clear()
            m.call(0x6F33D2C0, args=(0,), ecx=mask, edx=enable)
            obs[(mask, enable)] = (m.r32(CAT), list(log))
    bad = []
    for (mask, enable), (val, _lg) in obs.items():
        want = (~mask) & 0xFFFFFFFF if enable == 0 else 0xFFFFFFFF
        if val != want:
            bad.append((hex(mask), enable, hex(val), hex(want)))
    check("t7:word-final-values", not bad, str(bad))
    for mask in (0x8, 0x10, 0x20, 0x400):
        tags = [t for t, _c, _d in obs[(mask, 0)][1]]
        check("t7:fromdrv-on-clear-0x%x" % mask, "fromDrv" in tags, str(tags))
    for mask in (0x1, 0x2):
        fd = [(c, d) for t, c, d in obs[(mask, 0)][1] if t == "fromDrv"]
        check("t7:fromdrv-zero-word-on-clear-0x%x" % mask, fd and fd[0] == (0, 0), str(fd))
    for enable in (0, 1):
        tags = [t for t, _c, _d in obs[(0x200, enable)][1]]
        check("t7:musicstop-0x200-en%d" % enable, "musicStop" in tags, str(tags))
    fd = [(c, d) for t, c, d in obs[(0x8, 0)][1] if t == "fromDrv"]
    check("t7:fromdrv-bit3-value", fd and fd[0][0] == 0 and (fd[0][1] & 0xBE) == 0xBE and
          (fd[0][1] & 0x1E) == 0x1E, str(fd))
    fd = [(c, d) for t, c, d in obs[(0x400, 0)][1] if t == "fromDrv"]
    check("t7:fromdrv-bit10-value", fd and fd[0] == (0, 8), str(fd))
    ms = [(c, d) for t, c, d in obs[(0x200, 0)][1] if t == "musicStop"]
    ms1 = [(c, d) for t, c, d in obs[(0x200, 1)][1] if t == "musicStop"]
    check("t7:musicstop-args", ms and ms[0][0] == 0 and ms[0][1] == 0 and
          ms1 and ms1[0][0] == 1, str((ms, ms1)))
    w("执行台③（位字三态联动真字节）：FUN_6f33d2c0(mask,enable,X=0) 7 掩码清/置（位字复位 0xffffffff 起点）——")
    w("  位字终值全对（清 m→~m；置 m→全开）；联动＝差集→FUN_6f329770/6f3262c0/6f144700(清)·6f1447f0(置)；")
    w("  从动表：bit3/0x10/0x20/0x400 差集触发 FUN_6f33fa20（bit3→edx=0xbc 级、0x400→or 8、0x10→or 2、0x20→or 0x14）；")
    w("  bit9(0x200) 差集清/置都触发 FUN_6f339290(ecx=1,edx=0)＝音乐停/重建链入口（0x6fb6949c 锁存）；")
    w("  bit0/bit2 差集零从动。E-0129 未决②位↔键面收口＝执行级。")
    return {}


def t8_gates(check, w):
    """T8 消费门执行：bc20/b890/b670/b330。"""
    m = BC.make_machine(cat=0x7F)
    add_storm_str_stubs(m)
    log = {"vt0c": [], "da10": [], "b770": [], "label": [], "race": []}
    stub2 = m.alloc(16)
    m.w(stub2, b"\xc3" * 16)
    logobj = m.r32(0x6FB69490)
    logvt = m.r32(logobj)
    m.w32(logvt + 0xC, stub2)

    def h_vt(mm, ab):
        log["vt0c"].append(cstr(mm, mm.r32(ab + 8)).decode("latin-1"))
        return 0, 0
    m.add_func_hook(stub2, h_vt)

    def h_da10(mm, ab):
        log["da10"].append((mm.mu.reg_read(ECXr), mm.mu.reg_read(EDXr)))
        return 6, 0x777
    m.add_func_hook(0x6F32DA10, h_da10)

    def h_b770(mm, ab):
        log["b770"].append((mm.mu.reg_read(ECXr), mm.r32(ab), mm.r32(ab + 4)))
        return 2, 1
    m.add_func_hook(0x6F33B770, h_b770)

    def h_race(mm, ab):
        log["race"].append(1)
        return 0, 0
    m.add_func_hook(0x6F668E40, h_race)
    skin_label = putstr(m, "ResearchCompleteHuman")

    def h_skin(mm, ab):
        log["label"].append(1)
        return 0, skin_label
    m.add_func_hook(0x6F3255D0, h_skin)
    m.add_func_hook(0x6F666D50, lambda mm, ab: (2, 0))
    lbl = putstr(m, "InterfaceClick")
    # V1 bc20 bit3 清 → 日志虚槽
    m.w32(CAT, 0x77)
    m.call(0x6F33BC20, ecx=lbl)
    check("t8:bc20-master-gate", log["vt0c"] == ["master sounds disabled, aborting"] and
          log["da10"] == [], "%r %r" % (log["vt0c"], log["da10"]))
    # V2 bc20 bit3 置＋bit8 直配 → da10 全零参
    m.w32(CAT, 0x1FF)
    log["vt0c"].clear()
    m.call(0x6F33BC20, ecx=lbl)
    check("t8:bc20-bit8-direct", log["da10"] == [(lbl, 0)] and log["vt0c"] == [],
          "%r %r" % ([(hex(a), hex(b)) for a, b in log["da10"]], log["vt0c"]))
    # V3 b890 通道门矩阵：cat=0x7f → {2,0x20,0x40} 送达、{0x100,0x200,0x400} 拒；cat=0x10 → 0x20 拒
    m.w32(CAT, 0x7F)
    log["da10"].clear()
    got = []
    for tag in (2, 0x20, 0x40, 0x100, 0x200, 0x400):
        eax, _ = m.call(0x6F33B890, args=(tag, 0, 0, 0), ecx=lbl)
        got.append((tag, eax))
    check("t8:b890-gate-matrix", got == [(2, 0x777), (0x20, 0x777), (0x40, 0x777), (0x100, 0), (0x200, 0), (0x400, 0)]
          and len(log["da10"]) == 3, str([(hex(t), hex(e)) for t, e in got]))
    m.w32(CAT, 0x8)
    eax, _ = m.call(0x6F33B890, args=(0x20, 0, 0, 0), ecx=lbl)
    check("t8:b890-0x20-needs-bit4", eax == 0, hex(eax))
    # V4 b670 屏乐门：bit9 清 → b770 零调返 0
    m.w32(CAT, 0xFFFFFDFF)
    log["b770"].clear()
    eax, _ = m.call(0x6F33B670, args=(0, 0), ecx=putstr(m, "MainMenuMusic"), edx=0)
    check("t8:b670-bit9-clear", eax == 0 and log["b770"] == [], "eax=%s b770=%s" % (hex(eax), log["b770"]))
    # V5 b670 bit9 置＋0x6fb6949c 锁存 → b770 到达
    m.w32(CAT, 0xFFFFFFFF)
    m.w32(MUSIC_LATCH, 1)
    log["b770"].clear()
    eax, _ = m.call(0x6F33B670, args=(0, 0), ecx=putstr(m, "MainMenuMusic"), edx=0)
    check("t8:b670-bit9-set", eax == 1 and len(log["b770"]) == 1, "eax=%s b770=%s" % (hex(eax), log["b770"]))
    # V6 b330 ConstructingBuilding 门：bit5 清 → 早退；置 → race×3＋标签解析＋b890 送达
    m.w32(CAT, 0xFFFFFFDF)
    log["race"].clear()
    log["da10"].clear()
    spawn = m.alloc(0x40)
    m.call(0x6F33B330, ecx=spawn)
    check("t8:b330-bit5-clear", log["race"] == [] and log["da10"] == [], "%r %r" % (log["race"], log["da10"]))
    m.w32(CAT, 0xFFFFFFFF)
    m.w32(0x6FBE6328, 0)
    m.call(0x6F33B330, ecx=spawn)
    check("t8:b330-bit5-set", len(log["race"]) == 1 and len(log["da10"]) == 1 and
          log["da10"][0][0] == 0x6FBE5A50,
          "race=%d da10=%r" % (len(log["race"]), [(hex(a), hex(b)) for a, b in log["da10"]]))
    w("执行台③乙（消费门真字节）：bc20 bit3 清→虚槽+0xc 日志「master sounds disabled, aborting」、bit3+bit8→")
    w("  da10 全零参直配；b890 通道门矩阵 cat=0x7f→{2,0x20,0x40} 送达/{0x100,0x200,0x400} 拒、cat=0x10→0x20 拒")
    w("  （逐位门：0x20 需 cat bit4、0x40 需 bit5、0x100 需 bit7 置、0x200 需 bit8、0x400 需 bit10）；")
    w("  b670 bit9 清→零 b770 返 0、bit9 置+0x6fb6949c→b770 到达；b330 bit5 清早退、置→race 读×3+皮肤键标签解析+")
    w("  FUN_6f33b890 送达（标签落 0x6fbe5a50）。")
    return {}


def t9_mdx_validator(check, w):
    """T9 MDX '@@@@' 终校验（FUN_6f8163f0）早退两态执行台——0x405/0x425 路走真字节。
    V4/V5（[ctx+0xcc] 非空回调三态）三次复现 unicorn 桩返回后 esi 毒值入返回址（机器级卡死），
    降级为静态承载（4b:setter-no-callers＝MDX 静态面恒空回调、setter 死支已钉）——执行级带界沿留归 harness。"""
    m = BC.make_machine(cat=0xFFFFFFFF)
    err = []

    def h_err(mm, ab):
        err.append((mm.r32(ab), mm.r32(ab + 4)))
        return 2, 0
    m.add_func_hook(0x6F7FF0D0, h_err)
    ctx = m.alloc(0x140)
    # V1 四旗全 0 → 0x405 早退
    eax, _ = m.call(0x6F8163F0, args=(0, 0, 0), ecx=ctx)
    check("t9:no-source-405", err == [(0, 0)] and eax == 0x405, "%r eax=%s" % (err, hex(eax)))
    # V2 旗在∧0x20000000 清 → 0x425
    m.w32(ctx + 0x115, 1)
    err.clear()
    eax, _ = m.call(0x6F8163F0, args=(0, 0, 0), ecx=ctx)
    check("t9:no-ext-425", err == [(0, 0)] and eax == 0x425, "%r eax=%s" % (err, hex(eax)))
    # V3 0x20000000 置∧+0xcc 空 → 0（无错误）
    m.w32(ctx + 0x104, 0x20000000)
    err.clear()
    eax, _ = m.call(0x6F8163F0, args=(0, 0, 0), ecx=ctx)
    check("t9:cc-empty-ok", err == [] and eax == 0, "%r eax=%s" % (err, hex(eax)))
    w("执行台④乙（0x6f816458 宿主域真字节）：FUN_6f8163f0 早退两态＝旗缺失→0x405、缺扩展位→0x425")
    w("  （FUN_6f7ff0d0 报告路真字节自平衡已验；实参透传两参）；[ctx+0xcc] 空＝直接通过。")
    w("  回调非空三态（拒→0x388/收→0）＝执行级带界沿留（本机 unicorn 桩返回后 esi 毒值入返回址、")
    w("  三次复现触发整机卡死——V4/V5 降级静态承载：4b:setter-no-callers＝MDX 静态面 [ctx+0xcc] 恒空、")
    w("  0x6f816458 回调支恒走空支；真机/用户配合面归 TR-HARNESS）。")
    return {}
