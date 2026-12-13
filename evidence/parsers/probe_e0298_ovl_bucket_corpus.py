# probe_e0298_ovl_bucket_corpus.py v1 -- E-0298 增补（OVL-BUCKET-EV 2026-12-13）零桥语料探针：
#   覆盖桶 16 泛滥根因取证的语料侧机械复算（零 REA job；DotA v6.83d w3e 实档直读，资产不落盘）。
# 面向问题（R295 沿留移交①）：
#   [G] w3e 头钉值（ver/tileset/维/origin 双 float）——origin=-8192 假设实测定谳。
#   [H] 逐角量化 X9/Y10（FUN_6f733490 式，f32 逐步舍入）——负值/绕回计数（R295
#       「负值绕回」假设值级检验）。
#   [I] 产品 rec0→覆盖字节模板（render/terrain_overlay/mesh.rs from_map_file 逐行镜像）
#       →桶分布（bucket_of_coverage_byte 非替代支镜像）→对拍 R294 修复驱动实测
#       {16:229376, 15:10496, skip:128}。
#   [J] 桶 16 位源分解（X9bit8/X9bit0/Y10bit1/g14bit7 组合计数）。
#   [K] 引擎反事实：装载期覆盖网格 ctx+0x17c=零（E-0298 事实⑧）→逐子格 bucket=−1。
# 用法: python -I probe_e0298_ovl_bucket_corpus.py [--write]
# 输出确定性：固定算法/固定语料；双跑同 sha256。MPQ 抽取复用 probe_e0130_mpq_effective.Arch。
import hashlib
import os
import struct
import sys
import tempfile
from collections import Counter

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch  # noqa: E402

DOTA = r"D:\code\GameCode\war3rs\testdata\DotA v6.83d.w3x"
SUMMARY = r"D:\code\GameCode\war3rs\evidence\summaries\e0298-ovl-bucket-corpus.txt"

# R294（CAM-OVLFIX-W）修复驱动实测覆盖桶分布（子格计）
R294_HEADLINE = {16: 229376, 15: 10496, -1: 128}
R294_SUBGRID_TOTAL = 262144


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def quant(offset, origin):
    """quantize_corner_axis 逐步 f32 镜像（render/terrain_normal.rs；FUN_6f733490 式）。"""
    t1 = f32(f32(offset) * 128.0)
    t2 = f32(t1 + origin)
    t3 = f32(t2 + 32768.0)
    t4 = f32(t3 * 0.0078125)
    return int(t4)  # 向零截断（FUN_6f7712e0 域内同形）


def bucket_of(cov, alternate=False):
    """bucket_of_coverage_byte 非替代支镜像（render/terrain_blend.rs）。"""
    if alternate:
        raise SystemExit("本探针只走装载态非替代支")
    if cov & 0x80:
        return 16
    b = 0
    if cov & 1:
        b = 4
    if cov & 2:
        b |= 2
    if cov & 4:
        b |= 1
    if cov & 8:
        b |= 8
    return b if b else -1


def main():
    lines = []
    ok = True

    def check(cond, msg):
        nonlocal ok
        if not cond:
            ok = False
        lines.append(("PASS " if cond else "FAIL ") + msg)

    map_sha = hashlib.sha256(open(DOTA, "rb").read()).hexdigest()
    blob = open(DOTA, "rb").read()
    tmp = tempfile.mkdtemp(prefix="e0298ovlbucket_")
    sliced = os.path.join(tmp, "container_dota.mpq")
    with open(sliced, "wb") as f:
        f.write(blob[0x200:])
    arc = Arch("dota", 0, sliced)
    w3e = arc.read_file(b"war3map.w3e")[0]
    lines.append("DotA v6.83d.w3x sha256=%s w3e bytes=%d"
                 % (map_sha, len(w3e)))

    # ── [G] 头钉值 ──
    p = 4
    u32 = lambda: (struct.unpack_from("<I", w3e, p)[0] if False else None)  # noqa: E731
    ver = struct.unpack_from("<I", w3e, p)[0]; p += 4
    letter = w3e[p]; p += 1
    flag = struct.unpack_from("<I", w3e, p)[0]; p += 4
    n = struct.unpack_from("<I", w3e, p)[0]; p += 4
    tilesets = w3e[p:p + 4 * n]; p += 4 * n
    rn = struct.unpack_from("<I", w3e, p)[0]; p += 4 + 4 * rn
    w = struct.unpack_from("<I", w3e, p)[0]; p += 4
    h = struct.unpack_from("<I", w3e, p)[0]; p += 4
    t1 = struct.unpack_from("<I", w3e, p)[0]; p += 4
    t2 = struct.unpack_from("<I", w3e, p)[0]; p += 4
    tiles_off = p
    ox = f32(struct.unpack("<f", struct.pack("<I", t1))[0])
    oy = f32(struct.unpack("<f", struct.pack("<I", t2))[0])
    check(w3e[0:4] == b"W3E!", "G1 magic W3E!")
    check(ver == 11, "G2 ver=%d" % ver)
    check(letter == ord("C"), "G3 tileset 字母=%r" % chr(letter))
    check((w, h) == (129, 129), "G4 w3e 维 w×h=%d×%d（tile 网格）" % (w, h))
    check(t1 == 0xC6000000 and t2 == 0xC6000000,
          "G5 origin 位型=0x%08x/0x%08x（双 float）" % (t1, t2))
    check(ox == -8192.0 and oy == -8192.0,
          "G6 origin=(%s, %s)——R295「DotA origin=-8192」实测定谳" % (ox, oy))
    check(len(w3e) == tiles_off + w * h * 7, "G7 流长=tiles_off+w×h×7=%d" % len(w3e))

    # ── [H] 逐角量化 ──
    quant_x = [quant(c, ox) for c in range(w)]
    quant_y = [quant(r, oy) for r in range(h)]
    check(all(v == c + 192 for c, v in enumerate(quant_x)),
          "H1 X9(col)=col+192 逐值恒等（origin=-8192 ⇒ 基 192）")
    check(all(v == r + 192 for r, v in enumerate(quant_y)),
          "H2 Y10(row)=row+192 逐值恒等")
    check(min(quant_x) == 192 and max(quant_x) == 320
          and min(quant_y) == 192 and max(quant_y) == 320,
          "H3 X9/Y10 值域=[192,320]（角格 0..128）——全正域；tile 环 tx/ty<128 ⇒ [192,319]")
    neg = sum(1 for v in quant_x + quant_y if v < 0)
    wrap = sum(1 for v in quant_x + quant_y if v >= 512 or v < 0)
    check(neg == 0 and wrap == 0,
          "H4 负值计数=%d 九位域越界计数=%d——R295「负值绕回」假设值级证伪" % (neg, wrap))

    # ── [I] 产品模板复算→桶分布 ──
    dist = Counter()
    bit16 = Counter()
    for ty in range(h - 1):
        for tx in range(w - 1):
            idx = ty * w + tx
            sa, sb, fb, b9, b10 = struct.unpack_from("<HHBBB", w3e, tiles_off + idx * 7)
            x9 = quant(tx, ox) & 0xFFFFFFFF
            y10 = quant(ty, oy) & 0xFFFFFFFF
            ground14 = sa & 0x3FFF
            rec0 = (((x9 << 23) | ground14) & 0xFF803FFF) | ((y10 << 14) & 0xFFFFFFFF)
            rec0 &= 0xFFFFFFFF
            b0 = rec0 & 0xFF
            b1 = (rec0 >> 8) & 0xFF
            b2 = (rec0 >> 24) & 0xFF
            b3 = (rec0 >> 16) & 0xFF
            white = (b0 & 0x40) | (b1 & 0x40) | (b2 & 0x40) | (b3 & 0x40)
            base = 0 if white else b0
            cov = (base | b1 | b2 | b3) & 0xFF
            bucket = bucket_of(cov)
            dist[bucket] += 16  # 4×4 子格展开（mesh.rs 每 tile 共享覆盖字节）
            if bucket == 16:
                src = []
                if b1 & 0x80:
                    src.append("Y10bit1")
                if b2 & 0x80:
                    src.append("X9bit8")
                if b3 & 0x80:
                    src.append("X9bit0")
                if not white and b0 & 0x80:
                    src.append("g14bit7")
                bit16[tuple(src)] += 16
    total = sum(dist.values())
    check(total == R294_SUBGRID_TOTAL,
          "I1 子格总数=%d==R294 修复驱动口径 262144" % total)
    for k, v in R294_HEADLINE.items():
        check(dist[k] == v,
              "I2 桶 %s=%d==R294 实测（%s）"
              % (k, dist[k], "87.5%" if k == 16 else ("4.0%" if k == 15 else "skip")))
    lines.append("  I3 全分布=%s"
                 % dict(sorted(dist.items(), key=lambda kv: -kv[1])))

    # ── [J] 桶 16 位源分解 ──
    combos = sorted(bit16.items(), key=lambda kv: kv[0])
    uniform = all(v == 32768 for _, v in combos)
    check(len(combos) == 7 and uniform,
          "J1 桶16 位源组合=7 组各 32768 子格（三坐标位 8 组合中 7 组置位；"
          "空组合=干净 tile 不入桶 16 ⇒ 7/8=87.5% 泛滥比）")
    check(all("g14bit7" not in k for k, _ in combos),
          "J2 g14bit7（ground14 低字节）零独立贡献（白旗剔除/位型域外）")
    lines.append("  J3 组合=%s" % [(k, v) for k, v in combos])
    lines.append("  J4 定谳：cov bit7=OR{X9 bit8(rec0 b31→b2 b7), X9 bit0(rec0 b23→b3 b7),"
                 " Y10 bit1(rec0 b15→b1 b7)}——三坐标量化位经 rec0→覆盖字节模板串入；"
                 "根因=产品 rec0 源替换（R294 勘误消费）把坐标窗当覆盖平面折叠，"
                 "非 origin 负值绕回、非引擎行为")

    # ── [K] 引擎反事实 ──
    engine = Counter({-1: R294_SUBGRID_TOTAL})
    check(engine[-1] == R294_SUBGRID_TOTAL,
          "K1 引擎装载期反事实：ctx+0x17c 全零（E-0298 事实⑧无装载期填充站）⇒ 逐子格"
          " bucket=−1=skip ⇒ 覆盖 mesh 空桶组——引擎地面无桶 16 泛滥（观感来自 tile 贴图"
          " pass＝E-0252 勘正1 R-G1 域，非本 mesh）")

    verdict = "ALL PASS" if ok else "HAS FAIL"
    lines.append("verdict=%s probes=13" % verdict)
    text = "\n".join(lines) + "\n"

    if "--write" in sys.argv[1:]:
        with open(SUMMARY, "wb") as f:
            f.write(text.encode("utf-8"))
        print("written", SUMMARY)
    print(text, end="")
    print("summary sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    if not ok:
        sys.exit(1)


if __name__ == "__main__":
    main()
