# probe_e0328_um18_rng_emu.py -- E-0328 U-M18 终裁／E-0253 增补二执行通道（2026-12-03 RNG-EV 纯取证窗，对局线）。
#   用 uc_emu32.py 把盘面 Game.dll 的真实字节跑起来，对拍手写模型；只读盘面文件，不启动任何进程、不碰共享桥。
#   运行前须先过标定：python -I evidence/parsers/uc_emu32.py <Game.dll> --selftest
#   两个待裁模型：
#     M1＝E-0253 §7 读法（产品 script_runtime/jass_rng.rs 转录形）：回绕后的计数器值当 272 词表的 dword 元素下标；
#     M2＝字节偏移读法（产品 render/particle2.rs StormRng、E-0306 SpriteRng 形）：计数器值当 0x6f964e48 的字节偏移，读 4 字节。
#   节：
#     E1 rng_init 0x6f1ae7e0 真字节 vs 模型（指定种子＋素数边界＋批量）＋在档钉值
#     E2 rng_step 0x6f199400 五种子 32 步 u32 向量 vs M2／vs M1；U-M18／E-0322 Q6 钉值复核；产品自指钉状态向量
#     E3 非对齐索引字：unicorn 内存读钩子记真字节表读地址＝非 4 对齐字节偏移
#     E4 批量形 0x6f1ae890 与长程（10 万步）
#     E5 GetRandomInt 0x6f1e43e0 真字节：端点向量、倒序、等值、整型沿
#     E6 GetRandomReal 0x6f1e4420 真字节：运行期 −1.0f 槽（真初始化器 0x6f001d80）vs 文件镜像零；软浮点三原语 vs IEEE f32
#     E7 SetRandomSeed 0x6f1f64b0 真字节：JASS 单例状态＋45 条 TLS 流（合成 TLS）；0x6f675f30 流抽取
# 用法：python -I probe_e0328_um18_rng_emu.py [Game.dll]  → 结果打印到 stdout
# 依赖：unicorn 2.1.4（.local/pylib 自装，uc_emu32 自动加路径）。
import hashlib
import math
import os
import random
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import uc_emu32 as E  # noqa: E402

GAME_DLL = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

TABLE = 0x6F964E48
SINGLETON = 0x6FBC5FB0
TLS_INDEX_SLOT = 0x6FBB8628
NEG1_SLOT = 0x6FBB81D0
F_INIT, F_STEP, F_FILL = 0x6F1AE7E0, 0x6F199400, 0x6F1AE890
F_SEED45, F_RANGE = 0x6F675FE0, 0x6F675F30
F_SETSEED, F_GETINT, F_GETREAL = 0x6F1F64B0, 0x6F1E43E0, 0x6F1E4420
F_SOFT_ADD, F_SOFT_SUB, F_SOFT_MUL, F_I2F, F_CRT_NEG1 = 0x6F0529D0, 0x6F0528B0, 0x6F0527E0, 0x6F053B90, 0x6F001D80
IAT_TLS_GET, IAT_GET_LASTERR = 0x6F94E2F4, 0x6F94E198
SEEDS = [0, 1, 12345, 0x7FFFFFFF, 0x12345678]
MASK = 0xFFFFFFFF


def rol(v, n):
    return ((v << n) | (v >> (32 - n))) & MASK


def fbits(b):
    return struct.unpack("<f", struct.pack("<I", b & MASK))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def f32(x):
    """IEEE 单精度舍入（双精度精确积/和就近舍入到 f32；操作数均为 f32 时积精确、和可能双舍——E6 另以真字节对拍）。"""
    try:
        return struct.unpack("<f", struct.pack("<f", x))[0]
    except OverflowError:
        return float("inf") if x > 0 else float("-inf")


def init_model(seed):
    return [seed & MASK, (((seed % 61) << 2) | ((seed % 59) << 10) | ((seed % 53) << 18) | ((seed % 47) << 26)) & MASK]


def offs(w):
    """四计数器减步长并回绕（真字节 0x6f19942d..0x6f19946f）：返回 (b24, b16, b8, b0) 字节偏移。"""
    o24 = (w >> 24) - 4
    if o24 < 0:
        o24 += 0xBC
    o16 = ((w >> 16) & 0xFF) - 0xC
    if o16 < 0:
        o16 += 0xD4
    o8 = ((w >> 8) & 0xFF) - 0x18
    if o8 < 0:
        o8 += 0xEC
    o0 = (w & 0xFF) - 0x1C
    if o0 < 0:
        o0 += 0xF4
    return o24, o16, o8, o0


def m2_step(st, tb):
    """M2：字节偏移读法（tb＝表字节串，至少 0x100 B）。"""
    o24, o16, o8, o0 = offs(st[1])
    rd = lambda o: struct.unpack_from("<I", tb, o)[0]
    mixed = rol(rd(o8), 3) ^ rol(rd(o16), 2) ^ rd(o0) ^ rol(rd(o24), 1)
    return [(st[0] + mixed) & MASK, (o24 << 24) | (o16 << 16) | (o8 << 8) | o0]


def m1_step(st, t272):
    """M1：E-0253 §7 读法（jass_rng.rs::next 逐行转录）——回绕后的值当 272 词表的元素下标。"""
    w = st[1]
    # 伪码形（也是 jass_rng.rs 的写法）：下溢时取「原值 + 常量」，不是 (值−步长)+常量
    i24 = (w >> 24) - 4
    if i24 < 0:
        i24 = (w >> 24) + 0xB8
    i16 = ((w >> 16) & 0xFF) - 0xC
    if i16 < 0:
        i16 = ((w >> 16) & 0xFF) + 200
    i8 = ((w >> 8) & 0xFF) - 0x18
    if i8 < 0:
        i8 = ((w >> 8) & 0xFF) + 0xD4
    i0 = (w & 0xFF) - 0x1C
    if i0 < 0:
        i0 = (w & 0xFF) + 0xD8
    mixed = rol(t272[i8], 3) ^ rol(t272[i16], 2) ^ t272[i0] ^ rol(t272[i24], 1)
    return [(st[0] + mixed) & MASK, (i24 << 24) | (i16 << 16) | (i8 << 8) | i0]


def m2_step_al(st, tb):
    """E3 判别用变体（非候选读法）：字节偏移向下对齐到词再读。真字节若是对齐语义，其值会与此变体相同。"""
    o24, o16, o8, o0 = offs(st[1])
    rd = lambda o: struct.unpack_from("<I", tb, o & ~3)[0]
    mixed = rol(rd(o8), 3) ^ rol(rd(o16), 2) ^ rd(o0) ^ rol(rd(o24), 1)
    return [(st[0] + mixed) & MASK, (o24 << 24) | (o16 << 16) | (o8 << 8) | o0]


def sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def si(x):
    return x - (1 << 32) if x & 0x80000000 else x


def seq(step, st, n, tb):
    out = []
    for _ in range(n):
        st = step(st, tb)
        out.append(st[0])
    return out


def real_init(m, seed, st=None):
    if st is None:
        st = m.alloc(8)
    m.call(F_INIT, args=(seed,), ecx=st)
    return m.r32(st, 2)


def real_step(m, st):
    return m.call(F_STEP, ecx=st)[0] & MASK


def hexes(v):
    return " ".join("%08x" % x for x in v)


def s32(v):
    v &= MASK
    return v - (1 << 32) if v & 0x80000000 else v


def soft_add_model(x, y):
    """0x6f0529d0 加法模型（按 asm 逐句）：指数域 0 的操作数视同零（直返对侧）；|指数差|≥23 直返大者；
    25 位有符号有效数（隐位左移一位）对齐用 SAR（负数向 −∞ 截断）、相加后变移位归一、无舍入。"""
    ex, ey = x & 0x7F800000, y & 0x7F800000
    if ex == 0:
        return y & MASK
    if ey == 0:
        return x & MASK
    ax = -1 if x & 0x80000000 else 0
    ay = -1 if y & 0x80000000 else 0
    sx = s32((((x & 0x7FFFFF) | 0x800000) << 1) ^ ax) - ax
    sy = s32((((y & 0x7FFFFF) | 0x800000) << 1) ^ ay) - ay
    d = s32(ey - ex)
    if d > 0:
        if d >= 0x0B800000:
            return y & MASK
        big = ey
        sx >>= d >> 23
    else:
        if d <= -0x0B800000:
            return x & MASK
        big = ex
        sy >>= (ex - ey) >> 23
    s = s32(sy + sx)
    if s == 0:
        return 0
    sign = s & 0x80000000
    m = abs(s)
    sh = (m.bit_length() - 1) - 23            # edx = idx − 23
    m = (m >> sh) if sh >= 0 else ((m << (-sh)) & MASK)
    return (((((sh - 1) & MASK) << 23) + big) & MASK | (m & 0x7FFFFF) | sign) & MASK


def soft_mul_model(x, y):
    """0x6f0527e0 乘法模型（按 asm 逐句）：24 位有效数相乘取高 32 位，bit63 进位右移 1，再 >>7 取 23 位（向零截断无舍入）；
    指数域 0 → 0；尾数域 0 → 指数合成臂；指数和 <1 → 0（无非正规数）。"""
    sign = (x ^ y) & 0x80000000
    ex, ey = x & 0x7F800000, y & 0x7F800000
    mx, my = x & 0x7FFFFF, y & 0x7FFFFF
    esi = (ex + ey - 0x3F800000) & MASK
    gate = MASK if esi >= 0x800000 else 0
    if my == 0 or mx == 0:
        if ey == 0 or ex == 0:
            return 0
        return (esi | mx | my | sign) & gate
    p = (((mx | 0xFF800000) << 8) & MASK) * (((my | 0xFF800000) << 8) & MASK)
    hi = p >> 32
    b63 = hi >> 31
    hi >>= b63
    return ((((hi >> 7) & 0x7FFFFF) | (((b63 << 23) + esi) & MASK) | sign) & gate) & MASK


def run(step, st, n, tb):
    """模型走 n 步：返回 (值序列, 末状态)。"""
    out = []
    for _ in range(n):
        st = step(st, tb)
        out.append(st[0])
    return out, st


def part_e1_e4(m, gdata, secs, chk):
    def file_bytes(va, n):
        off = va2off(secs, va)
        return gdata[off:off + n]

    tb = file_bytes(TABLE, 0x100)
    t272 = list(struct.unpack("<272I", file_bytes(TABLE, 1088)))

    # ---------- E1 ----------
    print("\n## E1 rng_init 0x6f1ae7e0 真字节 vs 模型：value=seed；idx=(seed%61)<<2 | (seed%59)<<10 | (seed%53)<<18 | (seed%47)<<26")
    rng = random.Random(0x5EED)
    seeds = SEEDS + [0x69707365, 0x53705269, 0xFFFFFFFF, 0x80000000, 0x80000001, 0xFFFFFFFE, 0x7FFFFFFE, 2, 61, 62, 183, 59, 118,
                     53, 106, 47, 94, 141, 46, 52, 58, 60, 0x10000, 0xFFFF0000]
    seeds += [rng.getrandbits(32) for _ in range(4000)] + [rng.getrandbits(8) for _ in range(1000)] + [rng.getrandbits(16) << 16 for _ in range(1000)]
    bad, first, ret_bad = 0, None, 0
    for s in seeds:
        st = m.alloc(8)
        _eax, esp = m.call(F_INIT, args=(s,), ecx=st)
        ret_bad += esp != E.STACK_TOP - 0x100
        got = m.r32(st, 2)
        if got != init_model(s):
            bad += 1
            first = first or (hex(s), [hex(x) for x in got], [hex(x) for x in init_model(s)])
    chk("E1 init 对拍", bad == 0, "%d 个种子真字节 {value,idx} 全等于模型%s" % (len(seeds), "" if not bad else "；不符例 %r" % (first,)))
    chk("E1 ret 4", ret_bad == 0, "rng_init 每次调用后 ESP 回到返回哨兵位（被调方自清 4 字节栈参＝ret 4）%d/%d" % (len(seeds) - ret_bad, len(seeds)))
    st = m.alloc(8)
    m.call(F_INIT, args=(0x53705269,), ecx=st)
    chk("E1 E-0306 钉", m.r32(st, 2) == [0x53705269, 0x387C2070], "init(0x53705269)= %s（E-0306 所载 [0x53705269, 0x387c2070]）" % hexes(m.r32(st, 2)))
    m.call(F_INIT, args=(0x12345678,), ecx=st)
    chk("E1 E-0322 钉", m.r32(st, 2) == [0x12345678, 0x7C746084], "init(0x12345678)= %s（E-0322 Q6／E-0326 所载 init_idx=0x7c746084）" % hexes(m.r32(st, 2)))

    # ---------- E2 ----------
    print("\n## E2 rng_step 0x6f199400 五种子各 32 步 u32 向量（真字节 vs M2 字节偏移／vs M1 元素下标）")
    pins = {0: 0x16BE8AA9, 12345: 0xA04D0406, 0x7FFFFFFF: 0x7736E4C0}
    m1pins = {0: 0x3EEA5665, 12345: 0x2565E979, 0x7FFFFFFF: 0x1C2E07E3}
    ok2 = ok_state = ok_pins = ok_q6 = ok_jr = True
    m1_first = {}
    # 产品 script_runtime/jass_rng.rs 的实跑输出（2026-12-03 用 rustc 只读直编该文件驱动，8 步）：证明 M1 转录≡产品 JassRng
    jr = {0: "3eea5665 5667c839 a66d3975 2d9988c4 098cce5f 0b4aa598 420d346c 6ec84922",
          12345: "2565e979 fb9bba2d 8d0ae151 91cb3f06 94b68297 441b54b3 9346cead 5b2d1acf",
          0x7FFFFFFF: "1c2e07e3 9f4526f8 c60e40fb 747c5833 61e756f4 d235f010 34057c2a c5b9295a"}
    for s in SEEDS:
        st = m.alloc(8)
        m.call(F_INIT, args=(s,), ecx=st)
        real = [real_step(m, st) for _ in range(32)]
        real_state = m.r32(st, 2)
        v2, s2 = run(m2_step, init_model(s), 32, tb)
        v1, _ = run(m1_step, init_model(s), 32, t272)
        k = next((i for i in range(32) if real[i] != v1[i]), None)
        m1_first[s] = (k, v1[0], sum(1 for i in range(32) if real[i] == v1[i]))
        ok2 = ok2 and real == v2
        ok_state = ok_state and real_state == s2
        if s in pins:
            ok_pins = ok_pins and real[0] == pins[s]
            ok_jr = ok_jr and hexes(v1[:8]) == jr[s] and v1[0] == m1pins[s]
        if s == 0x12345678:
            ok_q6 = real[:4] == [0x28EAC7B8, 0xCCBC2DEB, 0x2889AD69, 0x0E718081]
        print("    seed=0x%08x 真字节 32 步：" % s)
        for i in range(0, 32, 8):
            print("        " + hexes(real[i:i + 8]))
        print("    ⇒ 与 M2 32/32 全等＝%s；末状态真字节=%s 模型=%s；M1 自第 %s 步起不符（M1 首步值 %08x；32 步中相同 %d 步）" % (
            real == v2, hexes(real_state), hexes(s2), "—" if k is None else k, v1[0], m1_first[s][2]))
    chk("E2 M2 全等", ok2 and ok_state, "五种子×32 步值序列与末状态 {value,idx} 全等于 M2（字节偏移读法、64 词表）")
    chk("E2 U-M18 钉", ok_pins, "真字节首步 0→%08x、12345→%08x、0x7fffffff→%08x（E-0328 U-M18 所载 StormRng 侧）；M1 首步 0→%08x、12345→%08x、0x7fffffff→%08x（U-M18 所载 JassRng 侧）⇒ M1 转录即产品 JassRng" % (
        pins[0], pins[12345], pins[0x7FFFFFFF], m1_first[0][1], m1_first[12345][1], m1_first[0x7FFFFFFF][1]))
    chk("E2 E-0322 Q6 钉", ok_q6, "seed 0x12345678 前 4 步＝28eac7b8 ccbc2deb 2889ad69 0e718081（E-0322 Q6／E-0326 所载）")
    chk("E2 M1 不符", all(v[0] is not None for v in m1_first.values()),
        "M1 在五种子上均与真字节不符（首个不符步：" + "；".join("0x%08x→%s" % (s, m1_first[s][0]) for s in SEEDS) + "）")
    st = m.alloc(8)
    m.w32(st, 1, 0x040C181C)
    vec = [real_step(m, st) for _ in range(8)]
    s8 = m.r32(st, 2)
    v2, s2 = run(m2_step, [1, 0x040C181C], 8, tb)
    v1, s1 = run(m1_step, [1, 0x040C181C], 8, t272)
    v1_8 = hexes(v1)
    chk("E2 产品自指钉状态", vec == v2 and s8 == s2 and vec[0] == v1[0] and vec[1] != v1[1],
        "产品测试自指状态 {1, 0x040c181c} 真字节 8 步＝%s；末状态＝%s（M2 全等；M1 仅首步相同——首步四偏移全 0，第二步起 0xb8/0xc8/0xd4/0xd8 被当元素下标）" % (
            hexes(vec), hexes(s8)))
    chk("E2 M1≡产品 JassRng", ok_jr and v1_8 == "06cdcbde 45b82243 5d359417 ad3b0553 346754a2 105a9a3d 12187176 48db004a",
        "M1 转录前 8 步＝产品 jass_rng.rs 实跑输出（种子 0／12345／0x7fffffff 及状态 {1, 0x040c181c}，共 32 值全等）⇒ U-M18 所记 JassRng 侧数值即 M1 读法之果")

    # ---------- E3 ----------
    print("\n## E3 非对齐索引字：unicorn UC_HOOK_MEM_READ 记真字节对表区 [0x6f964e48,0x6f964f58) 的读")
    reads = []

    def on_read(mu, acc, addr, size, val, ud):
        if TABLE <= addr < TABLE + 0x110:
            reads.append((addr, size))

    hread = m.mu.hook_add(E.unicorn.UC_HOOK_MEM_READ, on_read)   # 句柄保活（unicorn 2：句柄被回收即脱钩）
    m.mu.ctl_flush_tb()   # 已翻译块须重译，迟挂的内存读钩子才生效（unicorn 2；不刷则仅首个全新代码块触发）
    al_ok, mx = True, 0
    for s in SEEDS:
        st = m.alloc(8)
        m.call(F_INIT, args=(s,), ecx=st)
        reads.clear()
        for _ in range(200):
            real_step(m, st)
        mx = max(mx, max(a - TABLE for a, _n in reads))
        al_ok = al_ok and all((a - TABLE) % 4 == 0 for a, _n in reads)
    chk("E3 初始化态读址", al_ok and mx == 0xF0, "五种子各 200 步共 %d 次调用：表读偏移全为 4 的倍数、最大偏移 0x%x（＝61 词内；初始化只产 4 的倍数偏移）" % (5 * 200, mx))
    cases = [(0xDEADBEEF, 0x01020304), (0x11223344, 0x05F9FBFD), (0xCAFEBABE, 0x070A0D0E)]
    e3_ok = True
    for val, idx in cases:
        st = m.alloc(8)
        m.w32(st, val, idx)
        reads.clear()
        v = real_step(m, st)
        exp = m2_step([val, idx], tb)
        o = offs(idx)
        got = sorted(reads)
        al = m2_step_al([val, idx], tb)
        e3_ok = e3_ok and v == exp[0] and m.r32(st, 2) == exp and got == sorted((TABLE + x, 4) for x in o) and al[0] != v
        print("    状态 {%08x, %08x}：真字节读址＝%s；新值 %08x（M2 %08x；对齐变体 %08x）；新索引字 %08x" % (
            val, idx, " ".join("+0x%x" % (a - TABLE) for a, _n in got), v, exp[0], al[0], m.r32(st + 4)))
    m.mu.hook_del(hread)
    chk("E3 非对齐读", e3_ok, "三个非对齐状态：真字节恰在 TABLE+{b24,b16,b8,b0} 各读 4 字节（含非 4 对齐地址），值与 M2 全等、与「偏移向下对齐到词」变体不等 ⇒ 字节偏移且非对齐读")

    # ---------- E4 ----------
    print("\n## E4 批量形 0x6f1ae890（ecx=dst, edx=count, 栈参=&状态；ret 4）与长程")
    st = m.alloc(8)
    m.call(F_INIT, args=(12345,), ecx=st)
    dst = m.alloc(100 * 4)
    m.call(F_FILL, args=(st,), ecx=dst, edx=100)
    got = m.r32(dst, 100)
    exp, sexp = run(m2_step, init_model(12345), 100, tb)
    st2 = m.alloc(8)
    m.call(F_INIT, args=(12345,), ecx=st2)
    single = [real_step(m, st2) for _ in range(100)]
    chk("E4 批量形 100", got == exp and single == got and m.r32(st, 2) == sexp and m.r32(st2, 2) == sexp,
        "批量 100 值＝模型 100 步＝100 次单步真字节；两种走法末状态相同 %s" % hexes(m.r32(st, 2)))
    n = 100000
    big = m.alloc(n * 4)
    st3 = m.alloc(8)
    m.call(F_INIT, args=(0x7FFFFFFF,), ecx=st3)
    m.call(F_FILL, args=(st3,), ecx=big, edx=n, max_insns=80000000)
    bg = m.r32(big, n)
    be, bs = run(m2_step, init_model(0x7FFFFFFF), n, tb)
    st4 = m.alloc(8)
    m.call(F_INIT, args=(0x7FFFFFFF,), ecx=st4)
    sg = [real_step(m, st4) for _ in range(5000)]
    chk("E4 长程", bg == be and m.r32(st3, 2) == bs and sg == be[:5000] and m.r32(st4, 2) != 0,
        "seed 0x7fffffff：批量 %d 步＝模型全等（末值 %08x）；另 5000 次单步调用＝模型前 5000 步" % (n, bg[-1]))
    return tb, t272


def int_model(a, b, r):
    """GetRandomInt 模型（0x6f1e43e0）：a==b 直返；span＝按有符号大小择一的无符号差；a + ((r×(span+1))>>32)。"""
    a &= MASK
    b &= MASK
    if a == b:
        return a
    span = ((a - b) if si(a) > si(b) else (b - a)) & MASK
    return (a + ((r * ((span + 1) & MASK)) >> 32)) & MASK


class RealOps:
    """引擎软浮点三原语的真字节调用（dst=ecx，x=*edx，y=*栈参）。"""

    def __init__(self, m):
        self.m = m
        self.px, self.py, self.pd = m.alloc(4), m.alloc(4), m.alloc(4)

    def _call(self, entry, x, y):
        m = self.m
        m.w32(self.px, x)
        m.w32(self.py, y)
        m.call(entry, args=(self.py,), ecx=self.pd, edx=self.px)
        return m.r32(self.pd)

    def add(self, x, y):
        return self._call(F_SOFT_ADD, x, y)

    def sub(self, x, y):
        return self._call(F_SOFT_SUB, x, y)

    def mul(self, x, y):
        return self._call(F_SOFT_MUL, x, y)


class PyOps:
    """同一三原语的 asm 逐句模型。"""
    add = staticmethod(soft_add_model)
    mul = staticmethod(soft_mul_model)

    @staticmethod
    def sub(x, y):
        return soft_add_model(x, y ^ 0x80000000)


def trunc_mul_model(x, y):
    """独立语义刻画：对精确积的 24 位有效数向零截断（对照 IEEE 就近舍入）。"""
    p = fbits(x) * fbits(y)
    if p == 0.0:
        return 0
    s = 0x80000000 if p < 0 else 0
    m, e = math.frexp(abs(p))
    m = math.floor(m * (1 << 24)) / (1 << 24)
    return bits(m * 2.0 ** e) | s


def compose(fa, fb, st, tb, slot_bits, ops):
    """GetRandomReal 数据流（0x6f1e4420）用给定三原语装配：返回 (结果 f32 位型, 新状态)；退化门不步进。"""
    d = ops.sub(bits(fa), bits(fb)) & 0x7FFFFFFF
    if not (fbits(0x3456BF95) <= abs(fbits(d))):
        return bits(fa) & MASK, st
    st = m2_step(st, tb)
    span = d if fa > fb else ops.sub(bits(fb), bits(fa)) & 0x7FFFFFFF
    frac = 0x3F800000 | (st[0] & 0x7FFFFF)
    return ops.add(bits(fa) & MASK, ops.mul(span, ops.add(frac, slot_bits))) & MASK, st


def part_e5_e6(m, tb, t272, chk):
    jass = m.alloc(16)
    m.w32(SINGLETON, jass)

    # ---------- E5 ----------
    print("\n## E5 GetRandomInt 0x6f1e43e0 真字节（cdecl；[0x6fbc5fb0]＝合成单例对象，状态由真 rng_init 置入）")
    ok = True
    for s in SEEDS:
        for a, b in ((1, 10), (0, 1)):
            m.call(F_INIT, args=(s,), ecx=jass)
            row = [m.call(F_GETINT, args=(a, b))[0] for _ in range(16)]
            st = init_model(s)
            exp = []
            for _ in range(16):
                st = m2_step(st, tb)
                exp.append(int_model(a, b, st[0]))
            ok = ok and row == exp and m.r32(jass, 2) == st
            print("    seed=0x%08x GetRandomInt(%d, %d) 连抽 16 次＝%s" % (s, a, b, " ".join("%d" % si(x) for x in row)))
    chk("E5 向量", ok, "五种子×{(1,10),(0,1)}×16 次连抽＝模型 a+((r×(span+1))>>32)（r＝逐步真核输出），每次调用恰步进一次（末状态＝模型 16 步）")
    edges = [((5, 5), 3), ((10, 1), 16), ((-5, 5), 16), ((0, 0x7FFFFFFF), 8), ((-2147483648, 0x7FFFFFFF), 4), ((0, -1), 16), ((-10, -1), 16), ((7, 6), 8)]
    e_ok = True
    for (a, b), n in edges:
        m.call(F_INIT, args=(12345,), ecx=jass)
        st0 = m.r32(jass, 2)
        row = [m.call(F_GETINT, args=(a & MASK, b & MASK))[0] for _ in range(n)]
        st = init_model(12345)
        exp = []
        for _ in range(n):
            if a != b:
                st = m2_step(st, tb)
            exp.append(int_model(a, b, st[0]))
        e_ok = e_ok and row == exp and m.r32(jass, 2) == st
        print("    GetRandomInt(%d, %d)×%d＝%s" % (a, b, n, " ".join("%d" % si(x) for x in row)))
    chk("E5 端点与沿", e_ok, "等值 (5,5)→恒 5 且连调 3 次状态不变；倒序 (10,1)∈[10,19]、(7,6)∈[7,12]（基址＝首参、span 取无符号差）；"
                             "(0,-1)→span=1 ⇒ 值域 {0,1}；(-2147483648,2147483647)→span+1=0 ⇒ 恒 -2147483648 但仍步进；全部＝模型")
    m.w32(jass, 1, 0x040C181C)
    row = [m.call(F_GETINT, args=(1, 10))[0] for _ in range(6)]
    chk("E5 产品自指钉", row == [int_model(1, 10, x) for x in seq(m2_step, [1, 0x040C181C], 6, tb)],
        "产品测试状态 {1, 0x040c181c} 真字节 GetRandomInt(1,10)×6＝%s（产品自指钉 {1,3,4,7,3,1} 待换）" % [si(x) for x in row])

    # ---------- E6 ----------
    print("\n## E6 GetRandomReal 0x6f1e4420 真字节（实参 float*；结果 f32 位型经 EAX；算术＝引擎软浮点三原语）")
    real, py = RealOps(m), PyOps
    pre = m.r32(NEG1_SLOT)
    m.call(F_CRT_NEG1)
    slot = m.r32(NEG1_SLOT)
    chk("E6 −1.0f 槽", pre == 0 and slot == 0xBF800000,
        "文件镜像 [0x6fbb81d0]=%08x；执行真初始化器 0x6f001d80（or edx,-1 → 0x6f053b90 int_to_f32）后＝%08x（−1.0f）" % (pre, slot))
    pa, pb = m.alloc(4), m.alloc(4)

    def real_real(fa, fb):
        m.wf(pa, fa)
        m.wf(pb, fb)
        return m.call(F_GETREAL, args=(pa, pb))[0] & MASK

    r_ok = True
    rcases = [(0.0, 1.0), (-5.0, 5.0), (5.0, -5.0), (100.5, 100.5), (-1.0, 1.0)]
    for s in SEEDS:
        for fa, fb in rcases:
            m.call(F_INIT, args=(s,), ecx=jass)
            row = [real_real(fa, fb) for _ in range(16)]
            st, stp, exp_r, exp_p = init_model(s), init_model(s), [], []
            for _ in range(16):
                v, st = compose(fa, fb, st, tb, slot, real)
                exp_r.append(v)
                w, stp = compose(fa, fb, stp, tb, slot, py)
                exp_p.append(w)
            span = abs(f32(fb - fa))
            rng_ok = all((fbits(x) == fa if span == 0.0 else fa <= fbits(x) < f32(fa + span)) for x in row)
            r_ok = r_ok and row == exp_r and row == exp_p and rng_ok and m.r32(jass, 2) == st == stp
            if s == 12345:
                print("    seed=12345 GetRandomReal(%r, %r)×16＝%s" % (fa, fb, " ".join("%08x" % x for x in row)))
                print("        数值＝%s" % " ".join("%.7g" % fbits(x) for x in row))
    chk("E6 向量", r_ok, "五种子×{5 组端点}×16 次连抽＝模型 *a+span×u（u＝soft_add(frac[1,2), [0x6fbb81d0]=−1.0f)∈[0,1)）：真原语装配与模型装配两路全等，"
                         "值全落 [*首参, *首参+span)；倒序 (5,−5) 落 [5,15)")
    m.call(F_INIT, args=(12345,), ecx=jass)
    before = m.r32(jass, 2)
    one_up = f32(1.0 + 2.0 ** -23)
    deg = [real_real(3.0, 3.0) == bits(3.0), real_real(3.0, f32(3.0 + 1e-8)) == bits(3.0), real_real(1.0, one_up) == bits(1.0)]
    chk("E6 退化门", all(deg) and m.r32(jass, 2) == before,
        "退化门：|*a−*b| < %r（0x3456bf95；非 1.6e-7）⇒ 返 *首参、不步进——(3,3)、(3, 3+1e-8→f32 仍＝3)、(1.0, 1.0+1ulp) 三例后状态未变" % fbits(0x3456BF95))
    m.w32(jass, 1, 0x040C181C)
    one = real_real(3.0, 5.0)
    want, _ = compose(3.0, 5.0, [1, 0x040C181C], tb, slot, py)
    chk("E6 产品自指钉", one == want, "产品测试状态 {1, 0x040c181c} 真字节 GetRandomReal(3,5)＝%08x（%r）" % (one, fbits(one)))
    m.w32(NEG1_SLOT, 0)
    m.call(F_INIT, args=(12345,), ecx=jass)
    row0 = [real_real(0.0, 1.0) for _ in range(8)]
    st = init_model(12345)
    exp0 = []
    for _ in range(8):
        v, st = compose(0.0, 1.0, st, tb, 0, py)
        exp0.append(v)
    m.call(F_CRT_NEG1)
    chk("E6 零槽对照", row0 == exp0 and all(1.0 <= fbits(x) < 2.0 for x in row0) and m.r32(NEG1_SLOT) == 0xBF800000,
        "把槽置回文件镜像值 0.0f 再抽 (0,1)×8＝%s（全落 [1,2)）⇒ 产品 `soft_add(frac, 0.0)` 路径＝零槽口径，与运行期不符" % " ".join("%08x" % x for x in row0))

    # ---------- E6b 软浮点三原语 ----------
    print("\n## E6b 软浮点原语 0x6f0529d0(加)/0x6f0528b0(减)/0x6f0527e0(乘) 真字节：对 IEEE 单精度、对 asm 逐句模型")
    rng = random.Random(0xF10A7)

    def rf():
        return f32(math.ldexp(rng.uniform(1.0, 2.0), rng.randint(-60, 60)) * rng.choice((1.0, -1.0)))

    n = 20000
    ieee = {"add": 0, "sub": 0, "mul": 0}
    mdl = {"add": 0, "sub": 0, "mul": 0}
    trunc_bad = sub_form_bad = 0
    vec = []
    for i in range(n):
        x, y = rf(), rf()
        bx, by = bits(x), bits(y)
        ra, rs, rm = real.add(bx, by), real.sub(bx, by), real.mul(bx, by)
        ieee["add"] += ra != bits(f32(x + y))
        ieee["sub"] += rs != bits(f32(x - y))
        ieee["mul"] += rm != bits(f32(x * y))
        mdl["add"] += ra != py.add(bx, by)
        mdl["mul"] += rm != py.mul(bx, by)
        sub_form_bad += rs != real.add(bx, by ^ 0x80000000)
        trunc_bad += rm != trunc_mul_model(bx, by)
        if i < 2000:
            vec.append("%08x %08x %08x %08x %08x" % (bx, by, ra, rs, rm))
    chk("E6b 非 IEEE", all(ieee.values()),
        "%d 对随机正规 f32（指数域 [−60,60]、正负各半）对 IEEE 就近舍入：加/减/乘位型不符 %d/%d/%d ⇒ 截断式软浮点，GetRandomReal 写码不可用 f32 运算" % (
            n, ieee["add"], ieee["sub"], ieee["mul"]))
    chk("E6b 模型", not any(mdl.values()), "同 %d 对：asm 逐句模型 加/乘不符 %d/%d（soft_add_model/soft_mul_model，探针内定义）" % (n, mdl["add"], mdl["mul"]))
    chk("E6b 减法形", sub_form_bad == 0, "soft_sub(x,y)＝soft_add(x, y 翻符号位)：%d 对全等" % n)
    chk("E6b 乘法语义", trunc_bad == 0, "soft_mul＝对精确积的 24 位有效数向零截断（无舍入位）：独立刻画 %d 对不符 %d" % (n, trunc_bad))
    vpath = os.path.join(ROOT, "evidence", "summaries", "e0328-um18-softfloat-vectors.txt")
    with open(vpath, "w", encoding="utf-8", newline="\n") as f:
        f.write("# E-0253 增补二 软浮点三原语真字节向量（uc_emu32 执行 Game.dll：加 0x6f0529d0／减 0x6f0528b0／乘 0x6f0527e0；dst=*x OP *y）\n")
        f.write("# 生成：python -I evidence/parsers/probe_e0328_um18_rng_emu.py（随机源种子 0xF10A7；指数域 [−60,60]、正负各半）\n")
        f.write("# 每行：x y add sub mul（均为 f32 位型，hex 无前缀）\n")
        f.write("\n".join(vec) + "\n")
    chk("E6b 向量档", len(vec) == 2000, "写 evidence/summaries/e0328-um18-softfloat-vectors.txt：%d 行（供写码窗对产品 world_runtime::softfloat 机械对拍）" % len(vec))


def part_e7(m, tb, chk):
    print("\n## E7 SetRandomSeed 0x6f1f64b0 真字节：rng_init(JASS 单例, seed) → 取 JASS 首抽 → 0x6f675fe0 给 45 条 TLS 流补料（合成 TLS）")
    jass = m.alloc(16)
    m.w32(SINGLETON, jass)
    ns = 50
    slots, obja, objb = m.alloc(0x200), m.alloc(0x20), m.alloc(0x20)
    streams = m.alloc(4 + ns * 8)
    m.w32(slots + 13 * 4, obja)
    m.w32(obja + 0x10, objb)
    m.w32(objb + 0xC, streams)
    m.w32(TLS_INDEX_SLOT, 0x13572468)
    keys = {iat: (dll, name) for dll, name, iat, _stub in m.imports}
    tg, gl = keys[IAT_TLS_GET], keys[IAT_GET_LASTERR]
    args_seen = []

    def tls_get(mm, ab):
        args_seen.append(mm.r32(ab))
        return 1, slots

    m.set_import(tg, tls_get)
    m.set_import(gl, lambda mm, ab: (0, 0))
    chk("E7 导入名", tg[1] == "TlsGetValue" and gl[1] == "GetLastError" and tg[0] == gl[0],
        "IAT 0x6f94e2f4=%s!%s；0x6f94e198=%s!%s（替身：TlsGetValue 返回合成槽数组、GetLastError 返 0；合成链 tls(13)→[+0x10]→[+0xc]＝流区基）" % (tg + gl))
    ok = ok_sent = True
    for seed in (0, 12345, 0x12345678, 0x69707365, 0xFFFFFFFF):
        m.w(streams, b"\xa5" * (4 + ns * 8))
        n_calls = len(args_seen)
        m.call(F_SETSEED, args=(seed,))
        jgot = m.r32(jass, 2)
        v1 = m2_step(init_model(seed), tb)[0]
        loc = init_model(v1)
        exp = []
        for _ in range(45):
            loc = m2_step(loc, tb)
            exp.append(init_model(loc[0]))
        got = [m.r32(streams + 4 + k * 8, 2) for k in range(45)]
        ok = (ok and jgot == m2_step(init_model(seed), tb) and got == exp
              and len(args_seen) == n_calls + 1 and args_seen[-1] == 0x13572468)
        ok_sent = (ok_sent and m.r(streams, 4) == b"\xa5" * 4
                   and m.r(streams + 4 + 45 * 8, (ns - 45) * 8) == b"\xa5" * ((ns - 45) * 8))
        print("    SetRandomSeed(%d)：JASS 单例状态＝%s；流 0＝%s 流 1＝%s 流 44＝%s" % (
            seed, hexes(jgot), hexes(got[0]), hexes(got[1]), hexes(got[44])))
    chk("E7 单例与 45 流", ok, "五种子：调后 JASS 单例＝init(seed) 再步进一次（值 v_1＝首抽）；局部状态 L＝init(v_1)（以首抽值重新 init，不是单例的步后状态）；"
                              "每轮 L=step(L) 后流 k＝init(L.value)（k=0..44）；每次调用 TlsGetValue 恰一次、实参＝[0x6fbb8628]")
    chk("E7 哨兵", ok_sent, "流区基+0 的 4 字节与第 45 流之后的 5 个流位保持哨兵 0xa5 ⇒ 流 i＝基+4+i*8、恰 45 条")
    cur = m.r32(streams + 4 + 3 * 8, 2)
    nxt = m2_step(cur, tb)
    expv = ((nxt[0] * 100) >> 32) & MASK
    gotv = m.call(F_RANGE, ecx=3, edx=100)[0] & MASK
    cur44 = m.r32(streams + 4 + 44 * 8, 2)
    nxt44 = m2_step(cur44, tb)
    got44 = m.call(F_RANGE, ecx=44, edx=0xFFFFFFFF)[0] & MASK
    cur23 = m.r32(streams + 4 + 0x23 * 8, 2)
    nxt23 = m2_step(cur23, tb)
    got23 = m.call(F_RANGE, ecx=0x23, edx=1000)[0] & MASK
    chk("E7 流抽取", gotv == expv and m.r32(streams + 4 + 3 * 8, 2) == nxt and got44 == ((nxt44[0] * 0xFFFFFFFF) >> 32) & MASK
        and m.r32(streams + 4 + 44 * 8, 2) == nxt44 and got23 == ((nxt23[0] * 1000) >> 32) & MASK
        and m.r32(streams + 4 + 0x23 * 8, 2) == nxt23,
        "0x6f675f30(idx, n)＝(step(流 idx)×n)>>32（无符号）：idx=3,n=100 → %d；idx=44,n=0xffffffff → 0x%x；idx=0x23,n=1000 → %d（该流地址＝基+4+0x23×8＝基+0x11c；E-0309 所记 +0x12c 系笔误）；对应流各步进一次" % (
            gotv, got44, got23))
    m.call(F_INIT, args=(0x77617233,), ecx=jass)
    jb = m.r32(jass, 2)
    m.w(streams, b"\xa5" * (4 + ns * 8))
    m.call(0x6F632270, ecx=0x77617233)
    loc = init_model(0x77617233)
    exp = []
    for _ in range(45):
        loc = m2_step(loc, tb)
        exp.append(init_model(loc[0]))
    got = [m.r32(streams + 4 + k * 8, 2) for k in range(45)]
    chk("E7b 引擎侧通道", got == exp and m.r32(jass, 2) == jb,
        "存根 0x6f632270(ecx=seed)（开局初始化 0x6f280340/0x6f280690 所调；call 0x6f675fe0 后 jmp 0x6f656d90＝ret）："
        "L=init(seed)，每轮 L=step(L) 后流 k＝init(L.value)——以种子直接起步、不经 JASS 首抽；JASS 单例不被触碰")


def main():
    gdata = open(GAME_DLL, "rb").read()
    gsha = hashlib.sha256(gdata).hexdigest()
    results = []

    def chk(vid, ok, msg):
        results.append(bool(ok))
        print("  [%s] %s  %s" % ("PASS" if ok else "FAIL", vid, msg))

    _base, secs = sections(gdata)
    print("Game.dll  size=%d sha256=%s" % (len(gdata), gsha))
    chk("S0", gsha == GAME_SHA256, "Game.dll sha256 与基线一致" if gsha == GAME_SHA256 else "sha256 不符")
    m = E.Machine(GAME_DLL)
    tb, t272 = part_e1_e4(m, gdata, secs, chk)
    part_e5_e6(m, tb, t272, chk)
    part_e7(m, tb, chk)
    print("\nuc_emu32.call 调用数：%d" % m.calls)
    n_ok = sum(results)
    print("\n== 合计 %d/%d" % (n_ok, len(results)))
    return n_ok == len(results)


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
