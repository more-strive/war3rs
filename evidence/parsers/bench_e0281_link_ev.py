# -*- coding: utf-8 -*-
r"""E-0281 串/表域续＝STRINGREF 名表链接编码全字段规则表机械对拍（2026-12-16，
音频线轮 67 AUDIO-LINK-EV；消费轮 66 沿留①；零桥 unicorn 执行台通道）。

任务面＝对拍纪律收口：轮 65 TBLPRIM-EV「条目布局读法」与轮 66 沿留①「链接编码
全字段规则表」的手推模型（加数框协议 12B 框 {加数,反链,next}·~x 哨兵·节点内框
node+0xc 桶框/node+0x14 MRU 框）用 uc_emu32 真字节执行台在合成对象上逐字段对拍。

方法＝真代码驱动＋合成状态：
  - 真 FUN_6f19fb80（ctor）建表状态；真 FUN_6f1a0660（插入原语·含惰建链
    FUN_6f1a0440→FUN_6f1a0cb0→FUN_6f1a0af0 与 vt+4 条目建体 FUN_6f1a0580）
    做两次插入；真 FUN_6f1a0a40（查表原语）做命中/走链/缺席/折叠查询。
  - Storm 导入替身：#590＝E-0221 位精确转录的公式级承载（normalize+core，
    与 splatkeys.rs storm590_hash 同源；bench 内自检真值向量 N0000→e0318022/
    空串→bd49d10d）；#509＝ASCII 折叠等值（e0279 增补㉓② 承载语义）；#401/#405/
    #403＝合成堆分配/重分配/释放（e0279c 台架同形）；栈 cookie/atexit 桩沿
    e0279c_bench_common.make_machine。
  - 分段单实例（内存护栏纪律）：SEG A＝变更段（ctor＋两次插入＋全字段转储），
    SEG B＝查询段（重建同态＋四查询）；每段独立进程＋独立输出。

对拍输出＝观察规则表（由实跑写入序定谳，非手推）：
  首跑发现→钉值→--write 双跑＋--check 同哈希（确定性验证）。

用法：python -I evidence/parsers/bench_e0281_link_ev.py [--seg A|--seg B] [--write|--check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import unicorn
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
SUMM_BASE = os.path.join(ROOT, "evidence", "summaries", "e0281-link-ev")

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


# ---- Storm!590 位精确公式级承载（splatkeys.rs 同源；E-0221 增补① 转录）----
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


# 验收向量自检（E-0221 增补② 真值向量族）
VEC_OK = s590_hash("N0000") == 0xE0318022 and s590_hash("") == 0xBD49D10D

# 名对预选（同桶碰撞：真哈希 h&3 相等）
NAMES = {}
for cand in ("Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel"):
    NAMES[cand] = s590_hash(cand)
COLLIDE = None
for i, x in enumerate(sorted(NAMES)):
    for y in sorted(NAMES)[i + 1:]:
        if x != y and NAMES[x] & 3 == NAMES[y] & 3:
            COLLIDE = (x, y)
            break
    if COLLIDE:
        break
NAME1, NAME2 = COLLIDE if COLLIDE else ("Alpha", "Bravo")
H1, H2 = NAMES[NAME1], NAMES[NAME2]

ENTRY_VT = 0x6F964D5C
TBL_VT = 0x6F964D6C
F_CTOR = 0x6F19FB80
F_INSERT = 0x6F1A0660
F_LOOKUP = 0x6F1A0A40


def fold_cmp(mm, ab):
    s1 = cstr(mm, mm.r32(ab))
    s2 = cstr(mm, mm.r32(ab + 4))
    eq = len(s1) == len(s2) and all(
        (x | 0x20 if 0x41 <= x <= 0x5A else x) == (y | 0x20 if 0x41 <= y <= 0x5A else y)
        for x, y in zip(s1, s2))
    return 3, 0 if eq else 1


def real_hash(mm, ab):
    return 1, s590_hash(cstr(mm, mm.r32(ab)).decode("latin-1"))


def build_table(m, names):
    """真 ctor 建表＋逐名真 FUN_6f1a0660 插入（调用侧补 [node+8]=哈希 与 [node+0x1c]=串，
    同 FUN_6f1a0e00 miss 支@e2d/e5e 的调用侧内业）。返回 (T, nodes{名:节点}, hashes)。"""
    T = m.alloc(0x40)
    m.w(T, b"\x00" * 0x40)
    m.call(F_CTOR, (), ecx=T, max_insns=4000)
    nodes = {}
    hashes = {}
    slots_used = []
    for nm in names:
        h = s590_hash(nm)
        hashes[nm] = h
        node = m.call(F_INSERT, (h, 0, 0), ecx=T, max_insns=20000)[0]
        m.w32(node + 8, h)
        p = putstr(m, nm)
        m.w32(node + 0x1C, p)
        nodes[nm] = node
        slots_used.append(h & 3)
    return T, nodes, hashes, slots_used


def dump_table(m, T, nodes, label):
    w("  -- %s --" % label)
    f = m.r32(T, 10)
    w("  T+00 vt=%08x  T+04=%08x  T+08=%08x  T+0c=%08x  T+10=%08x  T+14=%08x  T+18=%08x"
      % (f[0], f[1], f[2], f[3], f[4], f[5], f[6]))
    w("  T+1c=%08x  T+20=%08x  T+24=%08x" % (f[7], f[8], f[9]))
    arr = f[7]
    cnt = f[6]
    for i in range(cnt):
        s = m.r32(arr + 12 * i, 3)
        w("  slot%d [%08x] = {%08x, %08x, %08x}" % (i, arr + 12 * i, s[0], s[1], s[2]))
    for nm, node in nodes.items():
        g = m.r32(node, 8)
        w("  node(%s @%08x) = {%08x, %08x, %08x, %08x, %08x, %08x, %08x, %08x}"
          % (nm, node, g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7]))
    return f


def run_seg_a():
    check("vec:storm590", VEC_OK, "N0000=%08x empty=%08x" % (s590_hash("N0000"), s590_hash("")))
    check("pick:collide", COLLIDE is not None, "%s/%s bucket %d" % (NAME1, NAME2, H1 & 3))
    w("== SEG A 变更段（真 ctor＋真 FUN_6f1a0660×2·惰建链全真）==")
    w("  storm590 向量自检＝%s；名对 %s(%08x)/%s(%08x) 同桶 %d" % (
        "OK" if VEC_OK else "MISMATCH", NAME1, H1, NAME2, H2, H1 & 3))
    m = make_machine()
    m.set_import(("Storm.dll", "#590"), real_hash)
    m.set_import(("Storm.dll", "#509"), fold_cmp)
    T, nodes, hashes, slots = build_table(m, [NAME1, NAME2])
    w("  插入返回：node(%s)=%08x  node(%s)=%08x" % (NAME1, nodes[NAME1], NAME2, nodes[NAME2]))
    f = dump_table(m, T, nodes, "插入后全字段")
    n1, n2 = nodes[NAME1], nodes[NAME2]
    # 对拍钉（观察值：首跑发现，钉值后双跑确定性验证）
    check("a:vt", f[0] == TBL_VT, "%08x" % f[0])
    check("a:addend", f[1] == 0x14, "%08x" % f[1])
    check("a:mask", f[9] == 3, "%08x" % f[9])
    arr = f[7]
    for i in range(4):
        s = m.r32(arr + 12 * i, 3)
        if i == H1 & 3:
            check("a:slot%d" % i, s[0] == 0xC and s[1] == n1 + 0xC and s[2] == n2,
                  "{%08x,%08x,%08x}" % (s[0], s[1], s[2]))
        else:
            check("a:slot%d" % i, s[0] == 0xC and s[1] == arr + 12 * i + 4
                  and s[2] == (~(arr + 12 * i + 4)) & MASK32,
                  "{%08x,%08x,%08x}" % (s[0], s[1], s[2]))
    g1 = m.r32(n1, 8)
    g2 = m.r32(n2, 8)
    check("a:n1.vt", g1[0] == ENTRY_VT, "%08x" % g1[0])
    check("a:n2.vt", g2[0] == ENTRY_VT, "%08x" % g2[0])
    check("a:n2.c0xc", g2[3] == (arr + 12 * (H2 & 3) + 4), "%08x" % g2[3])
    check("a:n1.c0xc", g1[3] == n2 + 0xC, "%08x" % g1[3])
    check("a:n2.c0xc", g2[3] == (arr + 12 * (H2 & 3) + 4), "%08x" % g2[3])
    same = (H1 & 3) == (H2 & 3)
    if same:
        check("a:chain.head", g2[4] == n1, "n2+10=%08x n1=%08x" % (g2[4], n1))
        check("a:term.old", g1[4] == (~(arr + 12 * (H1 & 3) + 4)) & MASK32,
              "n1+10=%08x" % g1[4])
        check("a:mru.head", f[2] == n2 + 0x14, "T+08=%08x n2+14=%08x" % (f[2], n2 + 0x14))
        check("a:mru.n1", m.r32(n1 + 0x14, 2) == [T + 8, n2],
              "n1+14=%08x n1+18=%08x" % (m.r32(n1 + 0x14), m.r32(n1 + 0x18)))
        check("a:mru.n2", m.r32(n2 + 0x14, 2) == [n1 + 0x14, (~(T + 8)) & MASK32],
              "n2+14=%08x n2+18=%08x" % (m.r32(n2 + 0x14), m.r32(n2 + 0x18)))
    else:
        check("a:mru.head", f[2] == n2 + 0x14, "T+08=%08x" % f[2])
    check("a:mru.tail", m.r32(T + 0xC) == n1, "T+0c=%08x" % m.r32(T + 0xC))
    check("a:decay", f[4] == 1, "T+10=%08x" % f[4])
    check("a:container", f[5] == 4 and f[6] == 4, "cap=%d cnt=%d" % (f[5], f[6]))
    w("  对拍结论（实跑观察）：框=12B {加数,正向,反向}·空框={A,&+4,~&+4}；加数=框在宿主内"
      "偏移常量（槽 0xc/表 0x14→节点桶框=节点+0xc·MRU 框=节点+0x14）；桶内走链域=节点+0x10"
      "（头=[槽+8] 绝对节点·新插头插·下一跳=[节点+0x10] 到更旧·终=~&槽+4）；桶框反向域=节点"
      "+0xc（首插=&槽+4·二插后旧节点+0xc=新框址）；MRU=框级双链（T+08=最新框址·首插后 T+0c="
      "首插节点·二插 新框 {+0=旧框址,+4=旧框+4 旧值}·旧框 +4=新节点）；衰减 [T+10] 占桶 ensure +1")


def run_seg_b():
    w("== SEG B 查询段（真 FUN_6f1a0a40·命中/二跳走链/折叠/缺席）==")
    check("vec:storm590", VEC_OK, "bench 自检")
    m = make_machine()
    m.set_import(("Storm.dll", "#590"), real_hash)
    m.set_import(("Storm.dll", "#509"), fold_cmp)
    T, nodes, hashes, slots = build_table(m, [NAME1, NAME2])
    n1, n2 = nodes[NAME1], nodes[NAME2]
    same = (H1 & 3) == (H2 & 3)
    r_head = m.call(F_LOOKUP, (putstr(m, NAME2),), ecx=T, max_insns=20000)[0]
    check("b:head", r_head == n2, "query %s -> %08x (n2=%08x)" % (NAME2, r_head, n2))
    r_fold = m.call(F_LOOKUP, (putstr(m, NAME1.upper()),), ecx=T, max_insns=20000)[0]
    check("b:fold", r_fold == n1, "query %s -> %08x (n1=%08x)" % (NAME1.upper(), r_fold, n1))
    r_walk = m.call(F_LOOKUP, (putstr(m, NAME1),), ecx=T, max_insns=20000)[0]
    if same:
        check("b:walk2", r_walk == n1, "query %s -> %08x（二跳经 [node2+0x10]）" % (NAME1, r_walk))
    else:
        check("b:walk1", r_walk == n1, "query %s -> %08x（单跳）" % (NAME1, r_walk))
    r_miss = m.call(F_LOOKUP, (putstr(m, "Zulu"),), ecx=T, max_insns=20000)[0]
    check("b:miss", r_miss == 0, "query Zulu -> %08x" % r_miss)
    w("  query %s（表头）→%08x＝%s；query %s（折叠）→%08x＝%s；query %s（走链）→%08x＝%s；"
      "query Zulu（缺席）→%08x＝%s" % (
          NAME2, r_head, "OK" if r_head == n2 else "MISMATCH",
          NAME1.upper(), r_fold, "OK" if r_fold == n1 else "MISMATCH",
          NAME1, r_walk, "OK" if (r_walk == n1) else "MISMATCH",
          r_miss, "OK" if r_miss == 0 else "MISMATCH"))
    w("  对拍结论（实跑观察）：查表走链＝头 [槽+8]（绝对节点址·空=~&槽+4 负哨兵）→哈希门"
      "[node+8]→#509 折叠门→下一跳 [[槽+0]加数+节点+4]=[节点+0x10]（到更旧节点）→命中返"
      "节点·查尽返 0；折叠查询大小写不敏感（#590 normalize 前置＋#509 fold 双折叠）＝查询"
      "双门执行级对拍过")


def main():
    if SEG == "A":
        run_seg_a()
    elif SEG == "B":
        run_seg_b()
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
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
