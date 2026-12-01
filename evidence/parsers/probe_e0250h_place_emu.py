# probe_e0250h_place_emu.py -- 执行台读数：引擎「设置位置→读回」对非格点坐标不恒等（放置链第④步的数值面）。
#   v1，2026-12-01 B6 写码窗（E-0250 增补六消费中发现的未接项登记材料）。
#   机制（真字节读数＋capstone）：CPoPos 基类复位 FUN_6f10b490 把 provider 基点 +0x78/+0x7c 写成 cell
#   [0x6fb66dec]（哨兵量级 ≈−1.28e5）；设置位置 FUN_6f03f020＝delta=软减(W2P(pt), pos)、基点=软加(pos, delta)
#   ——截断式软浮点在哨兵量级上的 ulp＝2^-6，delta 被截到该格，读回（FUN_6f03d790＝P2W）落在 1/128 的倍数格上
#   （世界坐标 0.25 单位格）。恰在格上的点（32 的倍数等）往返恒等。
#   对照通道：CMoveReq 设目标 FUN_6f773630＝纯 W2P（无哨兵往返），给精确换算值。
#   产品含义：单位行走链的挂接位取 W2P(放置位) 精确值——与引擎设置位置路径的读回对非格点坐标差到 0.25
#   世界单位；该量化（哨兵 cell 的写方语境、真实创建路径是否同走 FUN_6f03f020）未取证闭合，
#   产品读穿只对接过行走订单的单位作答（e0250.md 消费注记七未接项）。
#   复用 probe_e0250h_walk_emu.py 的 Machine 装配与真构造器。不启动/不 attach War3.exe；不碰共享桥。
#   自检：a) 新建 provider 基点＝cell 值；b) 格点往返恒等；c) 非格点不恒等且基点尾 7 位为零；d) 零页探测零命中。
# 用法：python -I probe_e0250h_place_emu.py <Game.dll>
import hashlib
import importlib.util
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
W = _load("probe_e0250h_walk_emu")
OUT = []
OK = []

FN_SET_POS = 0x6F03F020
FN_GET_XY = 0x6F03D790
FN_POS_RESET = 0x6F10B490
CELL_BASE_SENTINEL = 0x6FB66DEC

# (x, y, 是否格点)
POINTS = [
    (-8256.0, 1568.0, True),
    (-7744.0, 1568.0, True),
    (100.0, 100.0, True),
    (-4096.0, 0.0, True),
    (513.0, 769.0, True),
    (3599.25, 2077.0, True),
    (3600.0, 2077.0, True),
    (3599.5, 2077.5, True),
    (0.5, 0.25, True),
    (1.0, 1.0, True),
    (-20000.0, 500.0, True),
    (3599.4, 2077.1, False),
    (1234.567, -9876.543, False),
    (3599.3994, 2077.0996, False),
    (-8256.3, 1568.7, False),
]


def f32(b):
    return struct.unpack("<f", struct.pack("<I", b & 0xFFFFFFFF))[0]


def bits(v):
    return struct.unpack("<I", struct.pack("<f", float(v)))[0]


def W_(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W_("  自检失败：%s" % msg)


def disasm(dll, va, maxbytes=0x100):
    import capstone

    data = open(dll, "rb").read()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    optsz = struct.unpack_from("<H", data, pe + 20)[0]
    base = struct.unpack_from("<I", data, pe + 24 + 28)[0]
    tbl = pe + 24 + optsz
    off = None
    for i in range(nsec):
        s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
        vsize, sva, rsize, raw = struct.unpack_from("<IIII", s, 8)
        if base + sva <= va < base + sva + min(vsize, rsize):
            off = raw + (va - (base + sva))
    code = data[off: off + maxbytes]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.skipdata = False
    out = []
    for ins in md.disasm(code, va):
        out.append("0x%08x: %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
        if ins.mnemonic == "ret":
            break
    return out


def main():
    dll = sys.argv[1]
    W_("probe_e0250h_place_emu v1（unicorn %s；Game.dll 真实字节；uc_emu32.Machine）" % UC.unicorn.__version__)
    W_("Game.dll sha256 %s" % hashlib.sha256(open(dll, "rb").read()).hexdigest())
    m, susp = W.build(dll)
    mgr = W.setup(m)
    cell = m.r32(CELL_BASE_SENTINEL)
    W_("")
    W_("==== CPoPos 基类复位 FUN_6f10b490（capstone 线性反汇编至首个 ret）：基点 +0x78/+0x7c ← [0x6fb66dec] ====")
    for line in disasm(dll, FN_POS_RESET):
        W_("  " + line)
    W_("  [0x%08x] = %08x (%.9g)" % (CELL_BASE_SENTINEL, cell, f32(cell)))
    W_("")
    W_("==== 设置位置 FUN_6f03f020 → 读回 FUN_6f03d790（全新 provider）；对照 CMoveReq 设目标 FUN_6f773630（纯 W2P） ====")
    W_("x y（位型）| 复位后基点 | 设置后基点（位型 值）| 读回世界（位型 值）| 往返 | 纯 W2P 目标（位型 值）")
    n_identity = 0
    n_grid = 0
    for x, y, grid in POINTS:
        pv = W.new_provider(m)
        wp = m.alloc(0x40)
        m.w32(wp, 0x6F995710, 1, m.r32(pv + 0x14), m.r32(pv + 0x18))
        pre = (m.r32(pv + 0x78), m.r32(pv + 0x7C))
        A(pre == (cell, cell), "复位后基点＝cell 值：(%.4f, %.4f)" % (x, y))
        pos = m.alloc(12)
        m.wf(pos, x, y, 0.0)
        W.call(m, FN_SET_POS, args=(pos, 0), ecx=wp)
        wx, wy = W.read_world(m, wp)
        bx, by = m.r32(pv + 0x78), m.r32(pv + 0x7C)
        outp = m.alloc(8)
        m.w32(outp, 0)
        W.call(m, 0x6F03B250, args=(1,), ecx=outp, edx=0)
        pg = m.r32(outp)
        req = m.alloc(0x10)
        W.call(m, 0x6F200970, ecx=req)
        W.call(m, 0x6F11A570, args=(req,), ecx=pg)
        m.w32(req + 8, m.r32(pg + 0x14), m.r32(pg + 0x18))
        W.call(m, 0x6F773630, args=(bits(x), bits(y), 0), ecx=req)
        tx, ty = m.r32(pg + 0xE8), m.r32(pg + 0xEC)
        same = (wx == bits(x) and wy == bits(y))
        if grid:
            n_grid += 1
            n_identity += same
        else:
            A(not same, "非格点 (%.4f, %.4f) 往返应不恒等" % (x, y))
            A(bx & 0x7F == 0 and by & 0x7F == 0, "非格点基点尾 7 位为零（delta 截断到 2^-6 格）：%08x %08x" % (bx, by))
            A(abs(f32(wx) - f32(bits(x))) < 0.5 and abs(f32(wy) - f32(bits(y))) < 0.5, "非格点读回偏差 <0.5")
        W_("%.4f %.4f (%08x %08x) | %08x %08x | %08x %08x (%.7f %.7f) | %08x %08x (%.7f %.7f) | %s | %08x %08x (%.7f %.7f)" % (
            x, y, bits(x), bits(y), pre[0], pre[1], bx, by, f32(bx), f32(by), wx, wy, f32(wx), f32(wy),
            "恒等" if same else "不恒等", tx, ty, f32(tx), f32(ty)))
    A(n_identity == n_grid, "格点往返恒等：%d/%d" % (n_identity, n_grid))
    W_("格点往返恒等 %d／%d；不恒等 %d 点（全部为非格点输入）" % (n_identity, n_grid, len(POINTS) - n_grid))
    W_("零页探测命中：%d" % len(susp))
    A(not susp, "零页探测命中 %d" % len(susp))
    W_("")
    W_("==== 自检 ====")
    W_("通过 %d／%d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    print(body, end="")
    print("输出 sha256=%s" % hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if all(OK) else 3


if __name__ == "__main__":
    sys.exit(main())
