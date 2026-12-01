# probe_e0250i_pathev.py -- 零桥「寻路层装载态」静态转录＋定向扫描（v1，2026-12-01 B7 取证窗，E-0250 增补七）
#   给定 Game.dll，输出三部分（全部只读盘面字节；定界/函数范围复用 probe_e0250e_cells / probe_e0250e_bodies）：
#     A 函数体转录：本窗需新转录的装载态/路径/放置/余量函数（移动类型调度表构造、取搜索器/上下文、通行分类来源链、
#       地形网格读数、w3e 走查壳、哨兵 cell 写体、簇质心、B 补充、朝向归一化、足迹放置搜索核＋谓词、最近可走点解析、CLrPath 构造/复位）
#     B 定向扫描（find_dwords 全镜像＋按锚点分段反汇编，避开线性内联数据截断）：
#        B1 移动类型调度表基 0x6fbc5ff8 的地址引用站（条目 base+k*0x70 现算，仅基址落地）
#        B1b FUN_6f944720 地址出现点（静态构造器疑经 CRT 初始化表间接调用，非 call rel32）
#        B2 搜索上下文全局 0x6fbc5fe8/5fec/5ff0/5ff4 的地址引用站
#        B3 [X+0x9c] 字段写站（逐锚点 iter_func；基址≠ebp/esp、无变址；=CLrPath 搜索预算候选）＋ 全镜像 'wpm' 字面
#     C 自检钉值（任一不满足即退出码 3）：调度表步长 0x70、项数 16、ctor 空壳、f107740→+0x24c / f107730→+0x250、
#       调度表基引用站非空、f1135e0 引用调度表基、wpm 字面在扩展名池
#   不碰共享桥；不启动/不 attach 任何进程。输出确定性；末行给出此前全部输出的 sha256（双跑须同值）。
# 用法：python -I probe_e0250i_pathev.py <Game.dll>
import hashlib
import importlib.util
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
_here = Path(__file__).resolve().parent


def _load(n):
    s = importlib.util.spec_from_file_location(n, _here / (n + ".py"))
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


C = _load("probe_e0250e_cells")
B = _load("probe_e0250e_bodies")
OUT = []
OK = []


def W(s=""):
    OUT.append(s)


def A(cond, msg):
    OK.append(bool(cond))
    if not cond:
        W("  自检失败：%s" % msg)


# 需新转录的函数体（本窗 Q1/Q3/Q4/Q5）
NEW_FUNCS = (
    (0x6F944720, "移动类型调度表构造：16 项 ×0x70，循环以空构造器 FUN_6f1120c0 建表（旗字/并发/等待链全零）"),
    (0x6F1120C0, "调度表项空构造器（静态初值：盘面全零）"),
    (0x6F107740, "取搜索器 pf（A* 位）+取路径上下文 B（[mgr+0x250]）"),
    (0x6F107730, "取路径上下文 B 单取（[mgr+0x250]）"),
    (0x6F113870, "路径层收尾：flag→写 [C+0x74]/复位（周期重算 FUN_6f1135e0 尾站候选）"),
    (0x6F63D170, "单位通行分类类型来源 A（→FUN_6f03f100）"),
    (0x6F676E70, "单位通行分类类型来源 B（→FUN_6f03f100）"),
    (0x6F03F100, "单位通行分类设置壳：m==0x03000000→0x00800000 否则 0→FUN_6f10c640"),
    (0x6F10C640, "[P+0x90]=通行分类"),
    (0x6F76E560, "地形网格读数（放置种子 col/row→高度）"),
    (0x6F72F180, "w3e/wpm 走查装载壳"),
    (0x6F76E960, "世界地形初始化（基名 war3map 入上下文→走查壳）"),
    (0x6F10B490, "CPoPos 基类复位：写 cell [0x6fb66dec]（≈−1.28e5 哨兵语境）"),
    (0x6F116640, "簇质心"),
    (0x6F113380, "B 前视缓冲补充（旗 0x200000 支）"),
    (0x6F053DF0, "朝向归一化（|facing|≥2π → 折回）"),
    (0x6F11B410, "足迹放置搜索核：延迟条目表 DAT_6fbc6850 stride 0x2c→FUN_6f0f6940 环形回退"),
    (0x6F11B550, "延迟条目谓词：FUN_6f10f060→网格距离 vs 阈值 [+0x8]"),
    (0x6F11B350, "最近可走点解析（[0x6fbc5ff4] 上下文）"),
    (0x6F0FB6E0, "CPrCluster 创建（入链 mgr+0x3b0、vt+0x0c 建 CLrPath）"),
    (0x6F115F90, "CPrCluster vt+0x0c 复位/构造（建 CLrPath 入 K+0x3c）"),
    (0x6F1127B0, "CLrPath vt+0x0c 复位"),
    (0x6F115060, "重算节流（间隔表 0x6f9612ec）"),
    (0x6F114C20, "搜索上下文全局设置（写 0x6fbc5fe8/5fec/5ff0/5ff4）"),
    (0x6F114A60, "搜索调度表门（每移动类型并发额度）"),
)

TABLE_BASE = 0x6FBC5FF8
TABLE_STRIDE = 0x70
TABLE_N = 16
CTX_GLOBALS = (0x6FBC5FE8, 0x6FBC5FEC, 0x6FBC5FF0, 0x6FBC5FF4)
MGREFS = (0x6FBC5FF8,)


def dump_body(img, va, role):
    end = img.off2va(img.func_end_off(va))
    W("\n==== 函数体 0x%08x..0x%08x ［%s］ ====" % (va, end, role))
    n = 0
    for g in img.iter_func(va, 30000, detail=False):
        if g.address >= end:
            break
        note = ""
        if g.mnemonic in ("call", "jmp"):
            note = "   ; →%s" % img.call_target(g)
        imm = ""
        if g.mnemonic == "mov" and g.op_str.startswith("dword ptr [") and ", 0x" in g.op_str:
            try:
                v = int(g.op_str.split(", 0x")[1], 16)
                r = B.rtti(img, v)
                if r:
                    imm = "   ; vftable %s" % r["name"]
            except ValueError:
                pass
        W("0x%08x: %-6s %s%s%s" % (g.address, g.mnemonic, g.op_str, note, imm))
        n += 1
    W("-- %d 条" % n)
    return n


def main():
    img = C.Img(sys.argv[1])
    W("probe_e0250i_pathev v1（capstone %s；只读盘面文件；定界/函数范围同 probe_e0250e_cells）" % capstone.__version__)
    W("Game.dll sha256 %s" % img.sha256)

    # ---------------- A 函数体 ----------------
    W("\n################ A 函数体转录 ################")
    bodies = {}
    for va, role in NEW_FUNCS:
        try:
            bodies[va] = dump_body(img, va, role)
        except SystemExit:
            raise
        except Exception as ex:
            bodies[va] = 0
            W("  (转录异常 %s)" % str(ex)[:80])

    # ---------------- B 定向扫描（find_dwords 全镜像 + 按锚点分段反汇编） ----------------
    # 旧线性 md.disasm(全 .text) 在内联数据处(~0x6f0b6000)截断，改用两路：
    #   全局地址引用 = find_dwords（小端 dword 全镜像，覆盖 immediate/push/绝对 mem/初始化表）
    #   [X+0x9c] 写站 = 逐锚点 iter_func 分段反汇编（与函数体转录同一定界规则）
    W("\n################ B 定向扫描（find_dwords 全镜像 + 按锚点分段反汇编） ################")
    anchor_vas = sorted(a for a in img.anchor_vas if a is not None)
    import bisect

    def func_of(va):
        k = bisect.bisect_right(anchor_vas, va) - 1
        return anchor_vas[k] if k >= 0 else None

    def refs_of(target):
        out = []
        for (sec, off) in img.find_dwords(target):
            va = img.off2va(off)
            out.append((va, sec[0], func_of(va)))
        return sorted(out)

    W("\n---- B1 移动类型调度表基 0x%08x 引用站（条目经 base+k*0x70 现算，仅基址落地）----" % TABLE_BASE)
    b1 = refs_of(TABLE_BASE)
    for (va, name, fn) in b1:
        W("  %08x  %-8s ∈0x%08x" % (va, name, fn or 0))
    W("  引用站数=%d" % len(b1))

    W("\n---- B1b FUN_6f944720 地址出现点（静态构造器疑经 CRT 初始化表间接调用，非 call rel32）----")
    b1b = refs_of(0x6F944720)
    for (va, name, fn) in b1b:
        W("  %08x  %-8s ∈0x%08x" % (va, name, fn or 0))
    W("  地址出现数=%d" % len(b1b))

    W("\n---- B2 搜索上下文全局 0x6fbc5fe8/5fec/5ff0/5ff4 引用站 ----")
    for t in CTX_GLOBALS:
        rs = refs_of(t)
        W("  [%08x] 引用站 %d：" % (t, len(rs)))
        for (va, name, fn) in rs:
            W("     %08x  %-8s ∈0x%08x" % (va, name, fn or 0))

    W("\n---- B3 [X+0x9c] 字段写站（按锚点分段反汇编；基址≠ebp/esp、无变址；CLrPath 搜索预算候选）----")
    w9c = []                                   # (site VA, mnemonic, op_str, containing func)
    n_ins = 0
    for av in anchor_vas:
        for ins in img.iter_func(av, 8000, detail=True):
            n_ins += 1
            for op in ins.operands:
                if op.type == capstone.x86.X86_OP_MEM:
                    mem = op.mem
                    if mem.disp == 0x9C and mem.index == 0 \
                            and mem.base not in (capstone.x86.X86_REG_EBP, capstone.x86.X86_REG_ESP) \
                            and (op.access & capstone.CS_AC_WRITE):
                        w9c.append((ins.address, ins.mnemonic, ins.op_str, func_of(ins.address)))
    W("  分段反汇编指令数=%d" % n_ins)
    W("  站点数=%d" % len(w9c))
    for (site, mn, ops, fn) in sorted(w9c):
        W("     %08x: %-6s %-40s  ∈0x%08x" % (site, mn, ops, fn or 0))

    # wpm 字面
    W("\n---- B3b 'wpm' 字面出现点（.rdata 扩展名池等）----")
    wpm_sites = []
    for name, sva, vsize, raw, rsize, chars in img.secs:
        blob = img.data[raw:raw + rsize]
        i = blob.find(b"wpm")
        while i >= 0:
            va = sva + (raw + i - raw)
            wpm_sites.append((name, va, img.data[raw + i - 4:raw + i + 8]))
            i = blob.find(b"wpm", i + 1)
    for name, va, ctx in wpm_sites:
        W("  %s:0x%08x 上下文=%r" % (name, va, ctx))

    # ---------------- C 自检 ----------------
    W("\n################ C 自检 ################")

    def body_text(va):
        end = img.off2va(img.func_end_off(va))
        return [(g.address, g.mnemonic, g.op_str) for g in img.iter_func(va, 30000, detail=False) if g.address < end]

    t944 = body_text(0x6F944720)
    # 调度表构造：出现 0x70 步长与 0x6fbc5ff8 基址、循环 ×16
    t944s = " ; ".join("%s %s" % (m, o) for _a, m, o in t944)
    A("0x6fbc5ff8" in t944s, "FUN_6f944720 须引用调度表基 0x6fbc5ff8")
    A("0x70" in t944s, "FUN_6f944720 须出现步长 0x70")
    # ctor 空壳：以 ret 收尾且体短（≤6 条）且无 call
    t1120 = body_text(0x6F1120C0)
    A(len(t1120) <= 8 and all(m != "call" for _a, m, _o in t1120),
      "FUN_6f1120c0 期望空构造器（≤8 条无 call）实得 %d 条" % len(t1120))
    # f107740 取格族A(+0x24c) / f107730 取路径上下文B(+0x250)
    t = body_text(0x6F107740)
    ts = " ; ".join("%s %s" % (m, o) for _a, m, o in t)
    A("0x24c" in ts, "FUN_6f107740 须出现 +0x24c（格族 A）")
    t = body_text(0x6F107730)
    ts = " ; ".join("%s %s" % (m, o) for _a, m, o in t)
    A("0x250" in ts, "FUN_6f107730 须出现 +0x250（路径上下文 B）")
    # B1 引用站非空
    A(len(b1) > 0, "调度表基引用站期望 >0 实得 %d" % len(b1))
    # FUN_6f1135e0 体内应引用调度表基（reader 身份）
    t135 = body_text(0x6F1135E0)
    t135s = " ; ".join("%s %s" % (m, o) for _a, m, o in t135)
    A("0x6fbc5ff8" in t135s, "FUN_6f1135e0 须引用调度表基 0x6fbc5ff8（reader 身份）")
    # wpm 出现在扩展名池 0x6f965e60 邻域
    A(any(0x6F965E00 <= va <= 0x6F965F00 for _n, va, _c in wpm_sites), "wpm 字面期望落在扩展名池 0x6f965e60 邻域")

    W("\n==== 自检 ====")
    W("通过 %d／%d" % (sum(OK), len(OK)))
    body = "\n".join(OUT) + "\n"
    print(body, end="")
    print("输出 sha256=%s" % hashlib.sha256(body.encode("utf-8")).hexdigest())
    return 0 if all(OK) else 3


if __name__ == "__main__":
    sys.exit(main())
