# probe_e0250i_pathev_emu.py -- unicorn 执行台「A* 起始估值式」真字节对拍（v1，2026-12-01 B7 取证窗，E-0250 增补七）
#   目标（Q2）：用真实 Game.dll 字节跑一次 A* 构建链（FUN_6f0f4860→FUN_6f0f74b0→FUN_6f0f7170→FUN_6f0f6c20），
#     在不装载真地图的前提下（搜索上下文 B 路径格＝裸构造 1×1 退化态；真图填充＝Q1 未决面），对拍「起节点 h 估值」的
#     整数 octile 式：由 FUN_6f0f7170 现场字节算出的 h 必须等于按同一 asm 逐步复算的 Python 模型值。这是
#     「读 asm 得出的式子须 uc_emu32 真字节对拍后入档」的落实——不是手抄常数，而是逐位比现场节点字段。
#   复用 probe_e0250h_walk_emu 的台架（build/setup/new_provider/place_and_order：真管理器/格族/provider/簇生成器/CLrPath，
#     真下发链）；本窗只加：A* 三体钩子、路径器字段快照、逐帧 A/B 航点计数、退化性钉值。
#   红线：不读任何真图/运行期地图态；合成输入沿用 walk_emu（Agile/速度/起终点/dt）；不启动/不 attach War3.exe；不碰共享桥。
#   输出确定性；末行给出此前全部输出的 sha256（双跑须同值）。
#   自检（任一不满足即退出码 3）：
#     a) 真实字节确实进入 A* 起始 FUN_6f0f7170 ≥1 次，且捕获到路径器 pf
#     b) 起节点 h（=node[+0x18]）与 Python octile 模型逐位相等（多起点分支都验一遍纯函数）
#     c) 搜索预算 [pf+0x68] == 字[C+0x84] 低 16 位（构建器把路径对象的字[C+0x84]作预算搬入路径器）
#     d) A* 在真实网格上扩展/松弛（f7ec0≥1、f6cc0≥1）；目标父链回溯到起点且链长==max(|Δx|,|Δy|)+1（直行等距无障）
#     e) 逐帧 A 计数[C+0x50]恒 0、B 计数[C+0x70]∈{0,1}（直行单前视航点；多前视切换须后续补场景）
#   用法：python -I probe_e0250i_pathev_emu.py <Game.dll>
import hashlib
import importlib.util
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_here = Path(__file__).resolve().parent


def _load(n):
    s = importlib.util.spec_from_file_location(n, _here / (n + ".py"))
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


WE = _load("probe_e0250h_walk_emu")
unicorn = WE.UC.unicorn            # uc_emu32 已把 .local/pylib 加进 sys.path
xr = WE.UC.xr
OUT = []
OK = []


def W(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W("  自检失败：%s" % msg)


def octile_h(dx, dy):
    """FUN_6f0f7170 起点估值逐步复算（纯整数；镜像 asm 0x6f0f7171..0x6f0f71e7）。
    正交边权 0xf=15、对角边权 0x15=21，此处为 h 的整数 octile 近似（对角代价=min、直线余量=15×max）。"""
    a = abs(dx) & 0xFFFFFFFF
    b = abs(dy) & 0xFFFFFFFF
    ecx = (15 * a) & 0xFFFFFFFF
    edx = (15 * b) & 0xFFFFFFFF
    if ecx < edx:
        esi, ecx = edx, ecx          # esi=15*max, ecx=15*min
    else:
        esi, ecx = ecx, edx
    if (esi >> 2) >= ecx:
        return esi & 0xFFFFFFFF      # 直线分支：h=15*max
    e = ecx
    ax = esi
    e = (e >> 1) & 0xFFFFFFFF
    e = (e + ecx) & 0xFFFFFFFF
    ecx2 = e
    ax = (esi >> 4) & 0xFFFFFFFF
    e = (e >> 2) & 0xFFFFFFFF
    ecx2 = (ecx2 >> 7) & 0xFFFFFFFF
    e = (e + esi) & 0xFFFFFFFF
    ecx2 = (ecx2 - ax) & 0xFFFFFFFF
    esi = (esi >> 6) & 0xFFFFFFFF
    e = (e + ecx2) & 0xFFFFFFFF
    esi = (esi + e) & 0xFFFFFFFF
    return esi & 0xFFFFFFFF


def capture(dll, wall=None):
    """建台→（可选）在路径器网格注入不可走墙→跑 8 帧→回溯父链。
    wall：不可走格列表 [(cx,cy)]。注入法＝把格值高字节置 1（0x01ffffff），并在每次单格通行测试 FUN_6f0f5100
    入口把路径器通行掩码 [pf+0xa4] 强置 0xff000000——这样真字节里的 `(格值&掩码)&0xff000000≠0→阻` 判定命中，
    空可走格（0x00ffffff 高字节 0）与起点格（0x00000000）照常放行。这是合成输入（掩码是真实字段，判定用真字节），
    不改任何指令；只为在退化裸格族上造出「可走/不可走」两类格，得穿障/绕障向量。"""
    m, susp = WE.build(dll)
    mgr = WE.setup(m)
    pv = WE.new_provider(m)
    wp, k, c = WE.place_and_order(m, pv, facing=None, accel=None)
    pfm = m.r32(m.r32(0x6FBC5FB0) + 0x24C)
    grid = m.r32(pfm + 0x1C)
    cellbase = m.r32(grid + 0x28)
    gw, gh = m.r32(grid + 0x3C), m.r32(grid + 0x40)
    if wall:
        for (cx, cy) in wall:
            m.w32(cellbase + (gw * cy + cx) * 4, 0x01FFFFFF)

        def force_mask(mu, _a, _s, _u):
            m.w32(mu.reg_read(xr.UC_X86_REG_ECX) + 0xA4, 0xFF000000)
        m.mu.hook_add(unicorn.UC_HOOK_CODE, force_mask, begin=0x6F0F5100, end=0x6F0F5100)

    cap = {"pf": None, "start": None, "goal": None, "nx": None, "ny": None, "gx": None, "gy": None,
           "budget": None, "heap": 0, "n7170": 0, "n6c20": 0, "n7ec0": 0, "n6cc0": 0, "n4390": 0,
           "n74b0": 0, "n4500": 0, "n4520": 0, "n5100": 0, "susp": susp, "m": m, "c": c}

    def on7170(mu, addr, size, ud):
        cap["n7170"] += 1
        pf = mu.reg_read(xr.UC_X86_REG_ECX)
        cap["pf"] = pf
        cap["start"] = m.r32(pf + 0x90)
        cap["goal"] = m.r32(pf + 0x94)
        cap["nx"] = m.r32(pf + 0x80)
        cap["ny"] = m.r32(pf + 0x84)
        cap["gx"] = m.r32(pf + 0x88)
        cap["gy"] = m.r32(pf + 0x8C)
        cap["budget"] = m.r32(pf + 0x68)
        cap["heap"] = m.r32(pf + 0x60)

    def mkcnt(key):
        def cb(mu, addr, size, ud):
            cap[key] += 1
        return cb

    m.mu.hook_add(unicorn.UC_HOOK_CODE, on7170, begin=0x6F0F7170, end=0x6F0F7171)
    for key, va in (("n6c20", 0x6F0F6C20), ("n7ec0", 0x6F0F7EC0), ("n6cc0", 0x6F0F6CC0),
                    ("n4390", 0x6F0F4390), ("n74b0", 0x6F0F74B0), ("n4500", 0x6F0F4500),
                    ("n4520", 0x6F0F4520), ("n5100", 0x6F0F5100)):
        m.mu.hook_add(unicorn.UC_HOOK_CODE, mkcnt(key), begin=va, end=va + 1)

    dt = m.alloc(4)
    m.w32(dt, WE.bits(WE.DT))
    head = mgr + 0x14
    frames = []
    for fr in range(8):
        WE.call(m, 0x6F032600, args=(dt,), ecx=head)    # 时钟 walker
        WE.call(m, 0x6F030850)                          # 管理器帧更新（触发簇更新→路径重算）
        frames.append((fr, m.r32(c + 0x50), m.r32(c + 0x70), m.r32(c + 0x74)))

    chain = []
    if cap["pf"]:
        base = m.r32(cap["pf"] + 0x30)
        cur = cap["goal"]
        guard = 0
        while cur != 0xFFFFFFFF and guard < 100000:
            n = base + cur * 0x24
            chain.append((cur, m.r32(n), m.r32(n + 4), m.r32(n + 8),
                          m.r32(n + 0x14), m.r32(n + 0x18), m.r32(n + 0x1C)))
            par = m.r32(n + 0x1C)
            if par == cur:
                break
            cur = par
            guard += 1
    cap["chain"] = chain
    cap["frames"] = frames
    cap["grid"] = (cellbase, gw, gh)
    cap["C"] = c
    return cap


def _print_chain(chain):
    for (idx, cx, cy, key, gg, hh, par) in chain:
        W("  idx=%-3d cell=(%d,%d) key=%d g=%d h=%d parent=%s" % (
            idx, cx, cy, key, gg, hh, "-1" if par == 0xFFFFFFFF else str(par)))


def _g_steps_ok(chain):
    """沿父链（goal→start）逐段 g 差应等于边权 15（正交）或 21（对角）。"""
    for a, b in zip(chain[1:], chain[:-1]):           # a=父 b=子
        step = b[4] - a[4]
        if step not in (15, 21):
            return False, (b[1], b[2], step)
    return True, None


def main():
    dll = sys.argv[1]
    W("probe_e0250i_pathev_emu v2（unicorn %s；Game.dll 真实字节；复用 probe_e0250h_walk_emu 台架）" % unicorn.__version__)
    W("Game.dll sha256 %s" % hashlib.sha256(open(dll, "rb").read()).hexdigest())
    W("合成输入（同 walk_emu）：Agile=%s 起点(世界)=%s 目标(世界)=%s 速度=%g dt=%g" % (WE.AGILE, WE.START, WE.TARGET, WE.SPEED, WE.DT))

    # ---- 纯函数自检：octile 模型各分支（固定点钉值，供他机独立复核）----
    W("\n==== octile 模型纯函数钉值（供独立复核；非手抄，下面再用真字节比）====")
    for dx, dy in ((16, 0), (0, 9), (7, 7), (3, 5), (12, 4), (10, 3), (1, 1), (20, 1)):
        W("  h(dx=%d,dy=%d) = %d" % (dx, dy, octile_h(dx, dy)))
    A(octile_h(16, 0) == 240 and octile_h(0, 9) == 135 and octile_h(7, 7) == 140 and octile_h(1, 1) == 20,
      "octile 模型轴/对齐/对角钉值不符：h(16,0)=%d h(0,9)=%d h(7,7)=%d h(1,1)=%d" % (
          octile_h(16, 0), octile_h(0, 9), octile_h(7, 7), octile_h(1, 1)))

    # ================= 场景 A：退化裸格族直行（无墙）=================
    rA = capture(dll)
    m = rA["m"]
    c = rA["C"]
    cellbase, gw, gh = rA["grid"]
    W("\n==== 场景 A 直行：路径器裸格族 = [mgr+0x24c]+0x1c → 格对象 ====")
    W("  格对象 cell 数=%d×%d（+0x3c×+0x40） 格基[+0x28]=0x%08x（每格 4 字节；空可走格 0x00ffffff）" % (gw, gh, cellbase))
    W("\n  CLrPath C 装载序钉值：C=0x%08x 预算[C+0x9c]=%08x 通行掩码[C+0xb4]=%08x 字[C+0x84]=%08x 字[C+0x86]=%04x 旗[C+0x88]=%08x  A 索引[C+0x74]=%08x" % (
        c, m.r32(c + 0x9C), m.r32(c + 0xB4), m.r32(c + 0x84), m.r32(c + 0x86) & 0xFFFF, m.r32(c + 0x88), m.r32(c + 0x74)))
    W("  A* 构建链真实调用：f74b0=%d f7170=%d f6c20=%d f7ec0=%d f6cc0=%d f4390=%d f4500=%d f4520=%d 单格测试 f5100=%d" % (
        rA["n74b0"], rA["n7170"], rA["n6c20"], rA["n7ec0"], rA["n6cc0"], rA["n4390"], rA["n4500"], rA["n4520"], rA["n5100"]))
    A(rA["n7170"] >= 1 and rA["pf"] not in (None, 0), "真实字节未进入 A* 起始 FUN_6f0f7170（n=%d pf=%s）" % (rA["n7170"], rA["pf"]))
    A(rA["n7ec0"] >= 1 and rA["n6cc0"] >= 1, "A* 应在真实网格上扩展/松弛：f7ec0=%d f6cc0=%d" % (rA["n7ec0"], rA["n6cc0"]))
    pf = rA["pf"]
    dx = rA["nx"] - rA["gx"]
    dy = rA["ny"] - rA["gy"]
    base = m.r32(pf + 0x30)
    node0 = base + rA["start"] * 0x24
    h_re = m.r32(node0 + 0x18)
    h_md = octile_h(dx, dy)
    W("\n  路径器 pf=0x%08x 起[-0x90]=%d 终[-0x94]=%d 起点格(%d,%d) 终点格(%d,%d) Δ=(%d,%d)" % (
        pf, rA["start"], rA["goal"], rA["nx"], rA["ny"], rA["gx"], rA["gy"], dx, dy))
    W("  预算[pf+0x68]=%08x（%d） vs 字[C+0x84]低16位=%08x（%d）  堆[pf+0x60]=%d  节点基[pf+0x30]=0x%08x" % (
        rA["budget"], rA["budget"], m.r32(c + 0x84) & 0xFFFF, m.r32(c + 0x84) & 0xFFFF, rA["heap"], base))
    W("  起节点 node=0x%08x  g[+0x14]=%d  h[+0x18]=%d（%08x）  parent[+0x1c]=%d | Python octile h=%d（%08x）" % (
        node0, m.r32(node0 + 0x14), h_re, h_re & 0xFFFFFFFF, m.r32(node0 + 0x1C), h_md, h_md & 0xFFFFFFFF))
    W("  重算后迭代计数[pf+0x6c]=%d  堆规模[pf+0x60]=%d" % (m.r32(pf + 0x6C), m.r32(pf + 0x60)))
    A((h_re & 0xFFFFFFFF) == (h_md & 0xFFFFFFFF), "起节点 h 真字节 %08x ≠ Python octile %08x（Δ=(%d,%d)）" % (h_re & 0xFFFFFFFF, h_md & 0xFFFFFFFF, dx, dy))
    A(m.r32(node0 + 0x14) == 0 and m.r32(node0 + 0x1C) == 0xFFFFFFFF, "起节点 g 应 0、parent 应 -1")
    A(rA["budget"] == (m.r32(c + 0x84) & 0xFFFF), "路径器预算[pf+0x68]=%08x 应等于 字[C+0x84]低16位=%08x" % (rA["budget"], m.r32(c + 0x84) & 0xFFFF))
    maxcheb = max(abs(dx), abs(dy))
    W("\n==== 场景 A 父链回溯（goal→parent→…→start；node[0]=cellx、node[4]=celly）====")
    _print_chain(rA["chain"])
    chain = rA["chain"]
    starts_ok = chain and chain[-1][0] == rA["start"]
    W("  链长=%d 到达起点=%s 期望链长=max(|Δx|,|Δy|)+1=%d" % (len(chain), starts_ok, maxcheb + 1))
    A(starts_ok, "场景 A 父链未回溯到起点")
    A(len(chain) == maxcheb + 1, "场景 A 父链长 %d ≠ max+1=%d（直行等距无障）" % (len(chain), maxcheb + 1))
    steps_ok, bad = _g_steps_ok(chain)
    W("  边权步进（g 差∈{15 正交, 21 对角}）＝%s" % ("全符" if steps_ok else "违例@%s" % (bad,)))
    A(steps_ok, "场景 A 父链 g 步进非 15/21：%s" % (bad,))
    W("  逐帧 A 计数[C+0x50]＝%s  B 计数[C+0x70]＝%s" % (
        [an for _f, an, _b, _i in rA["frames"]], [bn for _f, _a, bn, _i in rA["frames"]]))
    A(all(an == 0 for _f, an, _b, _i in rA["frames"]), "退化直行 A 计数应恒 0")
    A(all(bn in (0, 1) for _f, _a, bn, _i in rA["frames"]), "退化直行 B 计数应∈{0,1}")

    # ================= 场景 B：绕障（竖向实心墙 col142 rows240..259）=================
    wallB = [(142, y) for y in range(240, 260)]
    rB = capture(dll, wall=wallB)
    W("\n==== 场景 B 绕障：竖墙 列142 行240..259 全实心（%d 格；高字节置 1＝不可走）====" % len(wallB))
    W("  A* 扩展 f7ec0=%d 单格测试 f5100=%d  路径链长=%d" % (rB["n7ec0"], rB["n5100"], len(rB["chain"])))
    _print_chain(rB["chain"])
    chB = rB["chain"]
    cellsB = [(cx, cy) for (_i, cx, cy, _k, _g, _h, _p) in chB]
    startsB = chB and chB[-1][0] == rB["start"]
    hitsB = [xy for xy in cellsB if xy in set(wallB)]
    minyB = min(cy for _cx, cy in cellsB)
    W("  到达起点=%s 链长=%d（>直行 17 表绕行）穿墙格=%d min(y)=%d（墙顶行 240；绕到其上）" % (startsB, len(chB), len(hitsB), minyB))
    A(startsB, "场景 B 父链未回溯到起点")
    A(len(chB) > maxcheb + 1, "场景 B 绕障后链长 %d 应 > 直行 %d" % (len(chB), maxcheb + 1))
    A(not hitsB, "场景 B 路径穿墙（命中的墙格 %s）" % hitsB[:6])
    A(minyB <= 239, "场景 B 应绕到墙顶(行 240)之上（min y=%d）" % minyB)
    stepsB, badB = _g_steps_ok(chB)
    W("  边权步进＝%s" % ("全符" if stepsB else "违例@%s" % (badB,)))
    A(stepsB, "场景 B 父链 g 步进非 15/21：%s" % (badB,))

    # ================= 场景 C：穿障（同墙留一个缺口 (142,245)）=================
    wallC = [(142, y) for y in range(240, 260) if y != 245]
    rC = capture(dll, wall=wallC)
    W("\n==== 场景 C 穿障：竖墙 列142 行240..259 但留缺口 (142,245)（%d 格实心）====" % len(wallC))
    W("  A* 扩展 f7ec0=%d 单格测试 f5100=%d  路径链长=%d" % (rC["n7ec0"], rC["n5100"], len(rC["chain"])))
    _print_chain(rC["chain"])
    chC = rC["chain"]
    cellsC = [(cx, cy) for (_i, cx, cy, _k, _g, _h, _p) in chC]
    startsC = chC and chC[-1][0] == rC["start"]
    hitsC = [xy for xy in cellsC if xy in set(wallC)]
    threads = (142, 245) in cellsC
    W("  到达起点=%s 链长=%d 穿实心墙格=%d 经缺口(142,245)=%s" % (startsC, len(chC), len(hitsC), threads))
    A(startsC, "场景 C 父链未回溯到起点")
    A(not hitsC, "场景 C 路径穿实心墙格（%s）" % hitsC[:6])
    A(threads, "场景 C 应经缺口 (142,245) 穿障；实得格序列不含该格")
    stepsC, badC = _g_steps_ok(chC)
    W("  边权步进＝%s" % ("全符" if stepsC else "违例@%s" % (badC,)))
    A(stepsC, "场景 C 父链 g 步进非 15/21：%s" % (badC,))

    W("\n==== 零页探测（三场景合计）====")
    nsusp = len(rA["susp"]) + len(rB["susp"]) + len(rC["susp"])
    W("  命中 %d" % nsusp)
    A(nsusp == 0, "零页探测命中 %d" % nsusp)

    W("\n==== 自检 ====")
    W("通过 %d／%d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    print(body, end="")
    print("输出 sha256=%s" % hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if all(OK) else 3


if __name__ == "__main__":
    sys.exit(main())
