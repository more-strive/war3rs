# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝T2（TSHashTable<CAnimList,HASHKEY_STRI>·0x6fbe401c）插体/工厂
两段舞步与查体走链执行级对拍（2026-12-17，音频线轮 76 AUDIO-TAIL76-EV；消费轮 74/75
沿留③；零桥 unicorn 执行台通道·分段单实例·内存护栏纪律）。

任务面＝对拍纪律收口：轮 71 CALIST-EV 事实㉝㉞ 的静态站级转录（插体 FUN_6f1a2940
Insert(node,hash) 桶框+表框两段舞步／工厂 vt+4 FUN_6f1a2a30／查体 FUN_6f1a3080 哈希门
+折叠门+走链／摘除体 FUN_6f1a3700）在 T2 布局（头框加数 0xc·槽加数 4·节点两框
{+4/+8,+0xc/+0x10}·+0=哈希）下的执行级验证；写入序规则表由实跑观察定谳（非手推）。

方法＝真代码驱动＋合成状态（轮 67 bench_e0281_link_ev.py 台架同形，T2 域版）：
  - 真 FUN_6f1a1580（T2 ctor）建表；真 FUN_6f1a2750 惰建（槽阵 FUN_6f1a35c0 全真链）；
    真 FUN_6f1a2940×3 插入（合成节点 0x2cB：调用侧填 +0=哈希 +0x14=名串址，
    同取用体 FUN_6f1a2e60 miss 支调用侧内业）；真 FUN_6f1a3700 摘除；真 FUN_6f1a3080
    查询（命中/走链/折叠/缺席/mask==-1 早出）；真 FUN_6f1a2a30 工厂直接调用
    （分配/零带/桶框链接·头插 vs 插体尾插链序定谳·毒 ecx 免疫=vt 槽形 this 忽略佐证）。
  - Storm 替身：#590＝E-0221 位精确转录公式级承载（splatkeys.rs 同源·与轮 67 台架
    同款自检向量 N0000→e0318022/空串→bd49d10d）；#509＝ASCII 折叠等值；#401/#405/
    #403＝合成堆（e0279c 台架同形）；栈 cookie/atexit 桩沿 make_machine。
  - 分段单实例（内存护栏纪律·每段独立进程＋独立输出）：
    SEG A＝变更段（ctor＋三插＋摘中节点＋全字段转储＋摘后链重接断言＋摘后查询）；
    SEG B＝查询段（重建同态＋五查询＋空表 mask==-1 早出）；
    SEG C＝工厂段（惰建＋工厂空桶/非空桶两连＋链序验证＋vt+4 槽字节复钉）；
    SEG D＝静态段（零 unicorn·capstone 直读：call [reg+4] 30 站零 T2/vt 邻接＝工厂
    虚调静态第五通道零＋T2/vt 字面量 census 复钉轮 70 零漂移）。

用法：python -I evidence/parsers/bench_audio_tail76_ev.py [--seg A|B|C] [--write|--check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import unicorn  # noqa: F401
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import unicorn

import uc_emu32 as U  # noqa: E402
from uc_emu32 import xr  # noqa: E402
from e0279c_bench_common import make_machine, cstr, putstr  # noqa: E402

WRITE = "--write" in sys.argv
SEG = "A"
if "--seg" in sys.argv:
    SEG = sys.argv[sys.argv.index("--seg") + 1]
SUMM_BASE = os.path.join(ROOT, "evidence", "summaries", "audio-tail76-ev")

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


# ---- Storm!590 位精确公式级承载（与轮 67 台架同源）----
NORM_CAP = 0x3FF
GOLDEN = 0x9E3779B9
MASK32 = 0xFFFFFFFF


def s590_mix(a, b, c):
    a = (a - c - b) & MASK32
    a ^= (c >> 13) & MASK32
    b = (b - c - a) & MASK32
    b ^= (a << 8) & MASK32
    c = (c - a - b) & MASK32
    c ^= (b >> 13) & MASK32
    a = (a - c - b) & MASK32
    a ^= (c >> 12) & MASK32
    b = (b - c - a) & MASK32
    b ^= (a << 16) & MASK32
    c = (c - a - b) & MASK32
    c ^= (b >> 5) & MASK32
    a = (a - c - b) & MASK32
    a ^= (c >> 3) & MASK32
    b = (b - c - a) & MASK32
    b ^= (a << 10) & MASK32
    c = (c - a - b) & MASK32
    c ^= (b >> 15) & MASK32
    return a, b, c


def s590_core(n):
    length = len(n)
    a = b = GOLDEN
    c = 0
    p = 0
    rem = length
    while rem >= 12:
        a = (a + int.from_bytes(n[p:p + 4], "little")) & MASK32
        b = (b + int.from_bytes(n[p + 4:p + 8], "little")) & MASK32
        c = (c + int.from_bytes(n[p + 8:p + 12], "little")) & MASK32
        a, b, c = s590_mix(a, b, c)
        p += 12
        rem -= 12
    c = (c + length) & MASK32
    for i in range(rem):
        byte = n[p + i]
        if i < 4:
            a = (a + (byte << (8 * i))) & MASK32
        elif i < 8:
            b = (b + (byte << (8 * (i - 4)))) & MASK32
        else:
            c = (c + (byte << (8 * (i - 8) + 8))) & MASK32
    a, b, c = s590_mix(a, b, c)
    return c


def s590_normalize(name):
    out = bytearray()
    for byte in name.encode("latin-1"):
        if len(out) >= NORM_CAP or byte == 0:
            break
        out.append(byte - 0x20 if 0x61 <= byte <= 0x7A else (0x5C if byte == 0x2F else byte))
    return bytes(out)


def s590_hash(name):
    return s590_core(s590_normalize(name))


VEC_OK = s590_hash("N0000") == 0xE0318022 and s590_hash("") == 0xBD49D10D

# 名组：A1/A2 同桶（走链多跳）＋B1 异桶（独立槽）
NAMES = {}
for cand in ("Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel",
             "India", "Juliet", "Kilo", "Lima"):
    NAMES[cand] = s590_hash(cand)
PAIR = None
order = sorted(NAMES)
for i, x in enumerate(order):
    for y in order[i + 1:]:
        if NAMES[x] & 3 == NAMES[y] & 3:
            PAIR = (x, y)
            break
    if PAIR:
        break
NAME_A1, NAME_A2 = PAIR if PAIR else ("Alpha", "Bravo")
NAME_B1 = next(c for c in order if c not in PAIR and NAMES[c] & 3 != NAMES[NAME_A1] & 3)
H_A1, H_A2, H_B1 = NAMES[NAME_A1], NAMES[NAME_A2], NAMES[NAME_B1]

TBL_VT = 0x6F964D98
F_CTOR = 0x6F1A1580
F_LAZY = 0x6F1A2750
F_INSERT = 0x6F1A2940
F_LOOKUP = 0x6F1A3080
F_FACTORY = 0x6F1A2A30
F_ERASE = 0x6F1A3700


def fold_cmp(mm, ab):
    s1 = cstr(mm, mm.r32(ab))
    s2 = cstr(mm, mm.r32(ab + 4))
    eq = len(s1) == len(s2) and all(
        (x | 0x20 if 0x41 <= x <= 0x5A else x) == (y | 0x20 if 0x41 <= y <= 0x5A else y)
        for x, y in zip(s1, s2))
    return 3, 0 if eq else 1


def real_hash(mm, ab):
    return 1, s590_hash(cstr(mm, mm.r32(ab)).decode("latin-1"))


def mk_node(m, name, h):
    """合成 CAnimList 节点 0x2cB（取用体 FUN_6f1a2e60 miss 支调用侧内业同形：
    #401 分配零块→[+0]=哈希→（ctor 内业不在本台架）→插后调用侧 [+0x14]=名串址）。"""
    node = m.alloc(0x2C)
    m.w(node, b"\x00" * 0x2C)
    m.w32(node, h)
    m.w32(node + 0x14, putstr(m, name))
    return node


def build(m, names_with_hashes):
    """真 ctor 建表＋逐项真 FUN_6f1a2940 插入（ecx=T2·stdcall ret 8）。"""
    T2 = m.alloc(0x40)
    m.w(T2, b"\x00" * 0x40)
    m.call(F_CTOR, (), ecx=T2, max_insns=2000)
    nodes = {}
    for nm, h in names_with_hashes:
        node = mk_node(m, nm, h)
        m.call(F_INSERT, (node, h), ecx=T2, max_insns=60000)
        nodes[nm] = node
    return T2, nodes


def dump_t2(m, T2, nodes, label):
    w("  -- %s --" % label)
    f = m.r32(T2, 10)
    w("  T2+00 vt=%08x  T2+04=%08x  T2+08=%08x  T2+0c=%08x  T2+10=%08x  T2+14=%08x  T2+18=%08x"
      % (f[0], f[1], f[2], f[3], f[4], f[5], f[6]))
    w("  T2+1c=%08x  T2+20=%08x  T2+24=%08x" % (f[7], f[8], f[9]))
    arr = f[7]
    cnt = f[6]
    for i in range(cnt):
        s = m.r32(arr + 12 * i, 3)
        w("  slot%d [%08x] = {%08x, %08x, %08x}" % (i, arr + 12 * i, s[0], s[1], s[2]))
    for nm in sorted(nodes, key=lambda k: nodes[k]):
        node = nodes[nm]
        g = m.r32(node, 11)
        w("  node(%s @%08x) = {%08x, %08x, %08x, %08x, %08x, %08x, %08x, %08x, %08x, %08x, %08x}"
          % ((nm, node) + tuple(g)))
    return f


def seg_empty_probe():
    """SEG B 附属：空表查（ctor 后不惰建·mask==-1 早出）。独立 machine。"""
    m = make_machine()
    m.set_import(("Storm.dll", "#590"), real_hash)
    m.set_import(("Storm.dll", "#509"), fold_cmp)
    T2 = m.alloc(0x40)
    m.w(T2, b"\x00" * 0x40)
    m.call(F_CTOR, (), ecx=T2, max_insns=2000)
    r = m.call(F_LOOKUP, (putstr(m, "Alpha"),), ecx=T2, max_insns=20000)[0]
    check("b:empty.mask-1", r == 0, "query on fresh table -> %08x" % r)
    w("  空表查（ctor 后·mask==-1）→%08x＝%s（早出·零触碰桶数组）"
      % (r, "OK" if r == 0 else "MISMATCH"))


def run_seg_a():
    check("vec:storm590", VEC_OK, "N0000=%08x empty=%08x" % (s590_hash("N0000"), s590_hash("")))
    check("pick:collide", PAIR is not None, "%s/%s bucket %d" % (NAME_A1, NAME_A2, H_A1 & 3))
    check("pick:b1", NAMES[NAME_B1] & 3 != H_A1 & 3, "%s bucket %d" % (NAME_B1, NAMES[NAME_B1] & 3))
    w("== SEG A 变更段（真 ctor＋真 FUN_6f1a2940×3·惰建链全真＋真 FUN_6f1a3700 摘除）==")
    w("  storm590 向量自检＝%s；名组 %s(%08x)/%s(%08x) 同桶 %d＋%s(%08x) 桶 %d" % (
        "OK" if VEC_OK else "MISMATCH", NAME_A1, H_A1, NAME_A2, H_A2, H_A1 & 3,
        NAME_B1, H_B1, H_B1 & 3))
    m = make_machine()
    m.set_import(("Storm.dll", "#590"), real_hash)
    m.set_import(("Storm.dll", "#509"), fold_cmp)
    T2 = m.alloc(0x40)
    m.w(T2, b"\x00" * 0x40)
    m.call(F_CTOR, (), ecx=T2, max_insns=2000)
    f0 = m.r32(T2, 10)
    check("a:ctor.vt", f0[0] == TBL_VT, "%08x" % f0[0])
    check("a:ctor.addend", f0[1] == 0x0C, "%08x（ctor 尾 cmp≠0xc→37c0→重置 0xc·0xdddddddd 系瞬时值）" % f0[1])
    check("a:ctor.self", f0[2] == T2 + 8, "%08x" % f0[2])
    check("a:ctor.sentry", f0[3] == (~(T2 + 8)) & MASK32, "%08x" % f0[3])
    check("a:ctor.mask", f0[9] == 0xFFFFFFFF, "%08x" % f0[9])
    w("  ctor 后：vt=%08x 加数域=%08x 正向自指=%08x 反向哨兵=%08x mask=%08x" % (
        f0[0], f0[1], f0[2], f0[3], f0[9]))

    n1 = mk_node(m, NAME_A1, H_A1)
    m.call(F_INSERT, (n1, H_A1), ecx=T2, max_insns=60000)
    f1 = m.r32(T2, 10)
    check("a:lazy.mask", f1[9] == 3, "%08x" % f1[9])
    check("a:lazy.cap", f1[5] == 4 and f1[6] == 4, "cap=%d cnt=%d" % (f1[5], f1[6]))
    check("a:lazy.arr", f1[7] != 0, "%08x" % f1[7])
    check("a:lazy.gran", f1[8] == 0, "gran=%d" % f1[8])
    arr = f1[7]
    empt = [(arr + 12 * i + 4, (~(arr + 12 * i + 4)) & MASK32) for i in range(4)]
    for i in range(4):
        s = m.r32(arr + 12 * i, 3)
        if i == H_A1 & 3:
            check("a:lazy.slot%d.head" % i, s[1] == n1 + 4 and s[2] == n1,
                  "{%08x,%08x,%08x}" % (s[0], s[1], s[2]))
        else:
            check("a:lazy.slot%d" % i, s[0] == 4 and s[1] == empt[i][0] and s[2] == empt[i][1],
                  "{%08x,%08x,%08x}" % (s[0], s[1], s[2]))
    g1 = m.r32(n1, 6)
    slotA = arr + 12 * (H_A1 & 3)
    check("a:ins1.hash", g1[0] == H_A1, "%08x" % g1[0])
    check("a:ins1.bf0", g1[1] == slotA + 4, "%08x（桶框+0＝槽尾域自指址）" % g1[1])
    check("a:ins1.bf4", g1[2] == (~(slotA + 4)) & MASK32, "%08x（桶框+4＝负哨兵）" % g1[2])
    check("a:ins1.tf0", g1[3] == T2 + 8, "%08x（表框+0＝T2+8 自指址）" % g1[3])
    check("a:ins1.tf4", g1[4] == (~(T2 + 8)) & MASK32, "%08x（表框+4＝负哨兵）" % g1[4])
    check("a:ins1.t2p8", f1[2] == n1 + 0xC, "%08x（T2+8＝最新表框址）" % f1[2])
    check("a:ins1.t2pC", f1[3] == n1, "%08x（T2+0c＝尾锚＝首插节点）" % f1[3])
    w("  首插 %s：惰建 {mask=3,cap=4,cnt=4,gran=0}＋槽%d={4,n1框,n1}＋T2{+8=n1框,+0c=n1}"
      % (NAME_A1, H_A1 & 3))

    n2 = mk_node(m, NAME_A2, H_A2)
    m.call(F_INSERT, (n2, H_A2), ecx=T2, max_insns=60000)
    g1 = m.r32(n1, 6)
    g2 = m.r32(n2, 6)
    f2 = m.r32(T2, 10)
    check("a:ins2.slot.tail", m.r32(slotA + 4) == n2 + 4, "%08x（槽尾域＝新框址）" % m.r32(slotA + 4))
    check("a:ins2.slot.head", m.r32(slotA + 8) == n1, "%08x（槽头链＝首插节点不变）" % m.r32(slotA + 8))
    check("a:ins2.n2.bf0", g2[1] == n1 + 4, "%08x（n2 桶框+0＝前家框址）" % g2[1])
    check("a:ins2.n2.bf4", g2[2] == (~(slotA + 4)) & MASK32, "%08x（n2 桶框+4＝负哨兵）" % g2[2])
    check("a:ins2.n1.bf4", g1[2] == n2, "%08x（n1 桶框+4＝下家＝n2）" % g1[2])
    check("a:ins2.n1.bf0", g1[1] == slotA + 4, "%08x（n1 桶框+0 不变）" % g1[1])
    check("a:ins2.t2p8", f2[2] == n2 + 0xC, "%08x（T2+8 推进＝n2 框）" % f2[2])
    check("a:ins2.t2pC", f2[3] == n1, "%08x（T2+0c 尾锚不变）" % f2[3])
    check("a:ins2.n2.tf0", g2[3] == n1 + 0xC, "%08x（n2 表框+0＝前家框址）" % g2[3])
    check("a:ins2.n2.tf4", g2[4] == (~(T2 + 8)) & MASK32, "%08x（n2 表框+4＝负哨兵）" % g2[4])
    check("a:ins2.n1.tf4", g1[4] == n2, "%08x（n1 表框+4＝后家裸节点＝n2）" % g1[4])
    w("  二插 %s（同桶）：桶链＝槽+8 头链 n1→n2→哨兵（尾插·首插节点恒头）＋表框链＝T2+8 头 n2"
      "→(框+0) n1 框→T2+8 终止（新→旧）" % NAME_A2)

    n3 = mk_node(m, NAME_B1, H_B1)
    m.call(F_INSERT, (n3, H_B1), ecx=T2, max_insns=60000)
    f3 = m.r32(T2, 10)
    slotB = arr + 12 * (H_B1 & 3)
    g3 = m.r32(n3, 6)
    check("a:ins3.slotB", m.r32(slotB, 3) == [4, n3 + 4, n3],
          "{%08x,%08x,%08x}" % tuple(m.r32(slotB, 3)))
    check("a:ins3.n3.tf0", g3[3] == n2 + 0xC, "%08x（n3 表框+0＝前家＝n2 框）" % g3[3])
    check("a:ins3.t2p8", f3[2] == n3 + 0xC, "%08x（T2+8 推进＝n3 框）" % f3[2])
    check("a:ins3.t2pC", f3[3] == n1, "%08x（尾锚恒＝首插）" % f3[3])
    check("a:ins3.n2.tf0", m.r32(n2 + 0xC) == n1 + 0xC, "%08x（n2 表框+0 前家保持＝n1 框·三插不触）"
          % m.r32(n2 + 0xC))
    check("a:ins3.decay", f3[4] == 0, "T2+10=%08x（插体路径零衰减写站＝vs T 域 GetOrAdd 形语义差）" % f3[4])
    w("  三插 %s（异桶 %d）：槽B={4,n3框,n3}＋表框链 n3→n2→n1→T2+8 终止" % (NAME_B1, H_B1 & 3))
    dump_t2(m, T2, {NAME_A1: n1, NAME_A2: n2, NAME_B1: n3}, "三插后全字段")

    # 摘中节点 n2（真 FUN_6f1a3700·ecx 忽略＝毒值调用）
    m.call(F_ERASE, (n2,), max_insns=60000)
    g1 = m.r32(n1, 6)
    g2 = m.r32(n2, 6)
    g3 = m.r32(n3, 6)
    fe = m.r32(T2, 10)
    check("a:erase.n2.zero", g2[1] == 0 and g2[2] == 0 and g2[3] == 0 and g2[4] == 0,
          "n2 两框清零 {%08x,%08x,%08x,%08x}" % (g2[1], g2[2], g2[3], g2[4]))
    check("a:erase.n1.bf4", g1[2] == (~(slotA + 4)) & MASK32, "%08x（n1 桶框+4 回退哨兵）" % g1[2])
    check("a:erase.slot.tail", m.r32(slotA + 4) == n1 + 4, "%08x（槽尾域回退 n1 框）"
          % m.r32(slotA + 4))
    check("a:erase.t2p8", fe[2] == n3 + 0xC, "%08x（T2+8 头指针保持＝摘链中节点不回退头）" % fe[2])
    check("a:erase.n1.tf4", g1[4] == n3, "%08x（n1 表框+4 后家重接＝n3）" % g1[4])
    check("a:erase.n3.tf0", g3[3] == n1 + 0xC, "%08x（n3 表框+0 前家重接＝n1 框）" % g3[3])
    r_gone = m.call(F_LOOKUP, (putstr(m, NAME_A2),), ecx=T2, max_insns=60000)[0]
    r_keep = m.call(F_LOOKUP, (putstr(m, NAME_A1),), ecx=T2, max_insns=60000)[0]
    check("a:erase.query.gone", r_gone == 0, "query %s -> %08x" % (NAME_A2, r_gone))
    check("a:erase.query.keep", r_keep == n1, "query %s -> %08x" % (NAME_A1, r_keep))
    w("  摘 %s：两框清零＋链重接（桶链 n1 单节点·表框链 n1↔n3 直连·T2+8 头指针保持＝摘链中"
      "节点不回退头·Bravo 仍头）＋查 %s→0·查 %s→n1" % (NAME_A2, NAME_A2, NAME_A1))
    dump_t2(m, T2, {NAME_A1: n1, NAME_A2: n2, NAME_B1: n3}, "摘 %s 后全字段" % NAME_A2)

    # 摘链头节点 n3（此时表框链头=T2+8 所指＝n3 框）→头指针行为定谳
    m.call(F_ERASE, (n3,), max_insns=60000)
    fe2 = m.r32(T2, 10)
    g1 = m.r32(n1, 6)
    g3 = m.r32(n3, 6)
    check("a:erase2.n3.zero", g3[1] == 0 and g3[2] == 0 and g3[3] == 0 and g3[4] == 0,
          "n3 两框清零 {%08x,%08x,%08x,%08x}" % (g3[1], g3[2], g3[3], g3[4]))
    check("a:erase2.t2p8", fe2[2] == n1 + 0xC, "%08x（T2+8 头指针自动回退＝前家框·摘链头无悬空）" % fe2[2])
    check("a:erase2.slotB.tail", m.r32(slotB + 4) == slotB + 4,
          "%08x（槽B 尾域回退自指空态=&槽+4）" % m.r32(slotB + 4))
    check("a:erase2.t2pC", fe2[3] == n1, "%08x（尾锚不变＝n1）" % fe2[3])
    r_gone2 = m.call(F_LOOKUP, (putstr(m, NAME_B1),), ecx=T2, max_insns=60000)[0]
    check("a:erase2.query.gone", r_gone2 == 0, "query %s -> %08x（头链槽B 空=~哨兵早出）"
          % (NAME_B1, r_gone2))
    r_keep2 = m.call(F_LOOKUP, (putstr(m, NAME_A1),), ecx=T2, max_insns=60000)[0]
    check("a:erase2.query.keep", r_keep2 == n1, "query %s -> %08x（存者不受影响）" % (NAME_A1, r_keep2))
    w("  摘 %s（表框链头）：两框清零＋T2+8 头指针**自动回退**＝前家框（摘链写站 [后家域址]"
      "=前家 在后家=锚时恰写头槽＝摘链头无悬空面·摘除体完备）＋槽B 尾域回退自指＋查 %s→0"
      "（槽B 头链哨兵早出）·查 %s→n1" % (NAME_B1, NAME_B1, NAME_A1))
    w("  对拍结论（实跑观察）：ctor 尾自净化＝加数域重置 0xc（0xdddddddd 系瞬时值·非惰建前"
      "驻留态）；T2 插体＝桶链尾插（槽 {+4 尾框指针=最新框, +8 头链=首插节点恒定}·节点桶框 "
      "{+0 前家框址, +4 下家裸节点}·走链方向首插→最新）；表框链＝MRU 双链（T2+8=最新表框址·"
      "T2+0c=尾锚=首插节点·框+0=前家(更旧)框址·框+4=后家(更新)裸节点）；插体路径零衰减"
      "写站＝[T2+0x10] 恒 0（vs T 域 GetOrAdd 形「占桶 ensure +1」＝T/T2 衰减语义差）；"
      "摘除体＝双向摘链回挂＋两框清零（桶/表同构）·摘链中节点头指针不回退")


def run_seg_b():
    w("== SEG B 查询段（真 FUN_6f1a3080·命中/走链/折叠/缺席/空表）==")
    check("vec:storm590", VEC_OK, "bench 自检")
    m = make_machine()
    m.set_import(("Storm.dll", "#590"), real_hash)
    m.set_import(("Storm.dll", "#509"), fold_cmp)
    T2, nodes = build(m, [(NAME_A1, H_A1), (NAME_A2, H_A2), (NAME_B1, H_B1)])
    n1, n2, n3 = nodes[NAME_A1], nodes[NAME_A2], nodes[NAME_B1]
    r_head = m.call(F_LOOKUP, (putstr(m, NAME_A1),), ecx=T2, max_insns=60000)[0]
    check("b:head", r_head == n1, "query %s -> %08x（头链单跳）" % (NAME_A1, r_head))
    r_walk = m.call(F_LOOKUP, (putstr(m, NAME_A2),), ecx=T2, max_insns=60000)[0]
    check("b:walk2", r_walk == n2, "query %s -> %08x（二跳经 [n1+8]）" % (NAME_A2, r_walk))
    r_other = m.call(F_LOOKUP, (putstr(m, NAME_B1),), ecx=T2, max_insns=60000)[0]
    check("b:other", r_other == n3, "query %s -> %08x（异桶单跳）" % (NAME_B1, r_other))
    r_fold = m.call(F_LOOKUP, (putstr(m, NAME_A1.lower()),), ecx=T2, max_insns=60000)[0]
    check("b:fold", r_fold == n1, "query %s -> %08x（#590 normalize＋#509 fold 双折叠）"
          % (NAME_A1.lower(), r_fold))
    r_miss = m.call(F_LOOKUP, (putstr(m, "Zulu"),), ecx=T2, max_insns=60000)[0]
    check("b:miss", r_miss == 0, "query Zulu -> %08x（查尽返 0）" % r_miss)
    w("  query %s（头链）→%08x＝%s；query %s（二跳走链）→%08x＝%s；query %s（异桶）→%08x＝%s；"
      "query %s（折叠）→%08x＝%s；query Zulu（缺席）→%08x＝%s" % (
          NAME_A1, r_head, "OK" if r_head == n1 else "MISMATCH",
          NAME_A2, r_walk, "OK" if r_walk == n2 else "MISMATCH",
          NAME_B1, r_other, "OK" if r_other == n3 else "MISMATCH",
          NAME_A1.lower(), r_fold, "OK" if r_fold == n1 else "MISMATCH",
          r_miss, "OK" if r_miss == 0 else "MISMATCH"))
    seg_empty_probe()
    w("  对拍结论（实跑观察）：查体走链＝头 [槽+8]（绝对节点址·空=~&槽+4 负哨兵）→哈希门"
      "[node+0]→#509 折叠门 [node+0x14]→下一跳 [[槽+0]+节点+4]=[节点+8]（到更新节点·尾插序"
      "首→尾）→查尽返 0；mask==-1 早出；查询双门（#590 normalize 前置＋#509 fold）执行级对拍过")


def run_seg_c():
    w("== SEG C 工厂段（真 FUN_6f1a2a30 直接调用·空桶/非空桶·vt+4 槽字节复钉）==")
    check("vec:storm590", VEC_OK, "bench 自检")
    m = make_machine()
    m.set_import(("Storm.dll", "#590"), real_hash)
    m.set_import(("Storm.dll", "#509"), fold_cmp)
    T2, nodes = build(m, [(NAME_A1, H_A1)])
    n1 = nodes[NAME_A1]
    f = m.r32(T2, 10)
    arr = f[7]
    slotC = arr + 12 * (s590_hash("Zulu") & 3)
    s0 = m.r32(slotC, 3)
    check("c:slotC.empty", s0[0] == 4 and s0[1] == slotC + 4 and s0[2] == (~(slotC + 4)) & MASK32,
          "{%08x,%08x,%08x}" % tuple(s0))
    # 工厂空桶调用（ecx 毒值＝未传·this 忽略佐证）
    f1 = m.call(F_FACTORY, (slotC, 0, 0), max_insns=60000)[0]
    check("c:fac1.ret", f1 != 0 and f1 != 0x7DE00000, "%08x（毒 ecx 下成功＝this 忽略）" % f1)
    g1 = m.r32(f1, 11)
    check("c:fac1.zero", all(v == 0 for v in g1[3:10]),
          "+0xc..+0x24 零带（链接后 +4/+8 已覆写·单断 bf0/bf4）{%s}" % ",".join("%x" % v for v in g1[3:10]))
    s1 = m.r32(slotC, 3)
    check("c:fac1.slot", s1[0] == 4 and s1[1] == f1 + 4 and s1[2] == f1,
          "{%08x,%08x,%08x}" % tuple(s1))
    check("c:fac1.bf0", g1[1] == slotC + 4, "%08x（桶框+0＝&槽+4 恒）" % g1[1])
    check("c:fac1.bf4", g1[2] == (~(slotC + 4)) & MASK32, "%08x（桶框+4＝负哨兵）" % g1[2])
    w("  工厂①（空桶 %d）：ret=%08x·零带 +4..+0x24·槽={4,f1框,f1}（与插体首插同形）"
      % (s590_hash("Zulu") & 3, f1))
    # 工厂非空同桶二连（头插验证）
    f2 = m.call(F_FACTORY, (slotC, 0, 0), max_insns=60000)[0]
    g1 = m.r32(f1, 11)
    g2 = m.r32(f2, 11)
    s2 = m.r32(slotC, 3)
    check("c:fac2.ret", f2 != 0, "%08x" % f2)
    check("c:fac2.slot.head", s2[2] == f2, "%08x（头链＝新节点）" % s2[2])
    check("c:fac2.slot.tail", s2[1] == f1 + 4, "%08x（尾域不变＝f1 框）" % s2[1])
    check("c:fac2.f2.bf4", g2[2] == f1, "%08x（f2 桶框+4＝下家＝旧头 f1）" % g2[2])
    check("c:fac2.f2.bf0", g2[1] == slotC + 4, "%08x（f2 桶框+0＝&槽+4 恒）" % g2[1])
    check("c:fac2.f1.bf0", g1[1] == f2 + 4, "%08x（f1 桶框+0 前家改写＝f2 框）" % g1[1])
    w("  工厂②（同桶非空）：头链推进＝%08x（f2）·f2+4 域=f1·f1+0 域前家改写=f2 框＝"
      "头插（新节点插在锚与旧头之间）" % f2)
    # 工厂节点查体链序验证（台架侧填 +0/+0x14 同取用体调用侧内业；同桶同名→头插序定谳）
    hZ = s590_hash("Zulu")
    m.w32(f1, hZ)
    m.w32(f1 + 0x14, putstr(m, "ZULU"))
    m.w32(f2, hZ)
    m.w32(f2 + 0x14, putstr(m, "ZULU"))
    r_new = m.call(F_LOOKUP, (putstr(m, "Zulu"),), ecx=T2, max_insns=60000)[0]
    check("c:walk.newfirst", r_new == f2, "query Zulu -> %08x（头插·新节点 f2 单跳）" % r_new)
    m.w32(f2 + 0x14, putstr(m, "XXXXX"))
    r_old = m.call(F_LOOKUP, (putstr(m, "Zulu"),), ecx=T2, max_insns=60000)[0]
    check("c:walk.oldsecond", r_old == f1, "query Zulu -> %08x（f2 fold 门败→二跳经 [f2+8] 命中 f1）" % r_old)
    w("  工厂后查体链序：查 Zulu→%08x＝%s（f2 单跳＝头插新优先）；f2 换名后查 Zulu→%08x＝%s"
      "（二跳经 [f2+8] 命中 f1＝走链新→旧·与插体尾插旧→新方向相反）" % (
          r_new, "OK" if r_new == f2 else "MISMATCH",
          r_old, "OK" if r_old == f1 else "MISMATCH"))
    # vt+4 槽字节复钉（rdata·0x6f964d98+4）
    vtslot = struct.unpack("<I", m.r(TBL_VT + 4, 4))[0]
    check("c:vt.slot4", vtslot == F_FACTORY, "%08x（vt 0x6f964d98+4）" % vtslot)
    dump_t2(m, T2, {"%s" % NAME_A1: n1}, "工厂段锚宿主状态（仅参考节点）")
    w("  对拍结论（实跑观察）：工厂＝#401(参2+0x2c,tag,-2,参3|8) 分配＋零带 +4..+0x24＋桶框链接"
      "（框基=[锚]+节点·锚=槽基）；空桶形＝与插体首插同形；非空桶＝头插（槽+8 推进＝新节点·"
      "新框+4=旧头裸节点·旧头框+0 前家改写=新框址·槽+4 尾域不动）＝链序新→旧·与插体尾插"
      "（首→新·槽+4 推进）方向相反＝两体链语义差执行级定谳；工厂不读 this（毒 ecx 免疫）＝"
      "vt+4 槽形（thiscall 传 T2）this 忽略的执行级佐证；vt 0x6f964d98+4 槽字节复钉＝"
      "0x6f1a2a30；静态可达面＝call [reg+4] 全 .text 30 站零 T2/vt 邻接（SEG D 普查·"
      "E8/E9/dword 三通道轮 71 在档零）＝vt 槽专有＋静态零调用者（运行期间接面归他机）")


def run_seg_d():
    """SEG D＝静态段（零 unicorn·capstone 直读）：工厂 vt+4 虚调可达面第五通道普查＋
    T2/vt 字面量 census 复钉（轮 70 census 零漂移核）。"""
    w("== SEG D 静态段（capstone 直读·零 unicorn）：工厂 vt+4 虚调可达面第五通道＋census 复钉 ==")
    import struct as _st
    import capstone
    dll = os.path.normpath(os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone",
                                         "Game.dll"))
    data = open(dll, "rb").read()
    import hashlib as _h
    sha = _h.sha256(data).hexdigest()
    check("d:sha", sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
          "%s" % sha)
    e = _st.unpack_from("<I", data, 0x3C)[0]
    nsec = _st.unpack_from("<H", data, e + 6)[0]
    optsz = _st.unpack_from("<H", data, e + 20)[0]
    base = _st.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    text = None
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = _st.unpack_from("<IIII", s, 8)
        if name == ".text":
            text = (base + va, raw, min(vsize, rsize))
    tva, traw, trsz = text
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    sites = []
    for ins in md.disasm(data[traw:traw + trsz], tva):
        if ins.mnemonic == "call" and ins.op_str.startswith("dword ptr [") and " + 4]" in ins.op_str:
            sites.append(ins.address)
    check("d:sites.total", len(sites) == 30, "%d 站（call [reg+4] 全 .text）" % len(sites))
    t2b = _st.pack("<I", 0x6FBE401C)
    vtb = _st.pack("<I", 0x6F964D98)
    adj = 0
    for va in sites:
        off = traw + (va - tva)
        win = data[off - 48:off]
        if t2b in win or vtb in win:
            adj += 1
    check("d:sites.t2adj", adj == 0, "%d 站含 T2/vt 48B 邻接（＝工厂虚调静态第五通道零）" % adj)
    for label, pat, want in (("T2", t2b, 8), ("VT", vtb, 3)):
        cnt = 0
        pos = traw
        while True:
            i = data.find(pat, pos)
            if i < 0 or i >= traw + trsz:
                break
            cnt += 1
            pos = i + 1
        check("d:census.%s" % label, cnt == want, "%d（轮 70 census 恰 %d 零漂移）" % (cnt, want))
    vtslot = _st.unpack_from("<I", data,
                             traw + (TBL_VT + 4 - tva))[0] if tva <= TBL_VT + 4 < tva + trsz else None
    w("  call [reg+4] 全 .text 30 站·零 T2/vt 48B 邻接＝工厂 FUN_6f1a2a30 虚调静态第五通道零"
      "（E8/E9/dword 三通道轮 71 在档零·vt 槽专有＋静态零调用者·运行期间接面归他机）")
    w("  T2 0x6fbe401c 恰 8 站／vt 0x6f964d98 恰 3 站＝轮 70 ㉚ census 复钉零漂移")
    w("  对拍结论（静态）：工厂 vt+4 槽专有终局加强＝六通道全零静面")


def main():
    if SEG == "A":
        run_seg_a()
    elif SEG == "B":
        run_seg_b()
    elif SEG == "C":
        run_seg_c()
    elif SEG == "D":
        run_seg_d()
    else:
        print("bad seg", SEG)
        return 2
    text = "\n".join(LINES) + "\n"
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM_BASE + "-" + SEG + ".txt", "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines) sha256 %s" % (SUMM_BASE + "-" + SEG + ".txt", len(LINES), sha))
    else:
        try:
            old = open(SUMM_BASE + "-" + SEG + ".txt", "rb").read()
            ok_sum = old == text.encode("utf-8")
        except FileNotFoundError:
            ok_sum = False
        print("summary_hash_match=%s sha256 %s" % (ok_sum, sha))
        check("summary_hash", ok_sum, "vs %s-%s.txt" % (SUMM_BASE, SEG))
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 0 if not reds else 1


if __name__ == "__main__":
    sys.exit(main())
