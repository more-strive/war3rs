# probe_e0300_splat_ev_emu.py -- SPLAT-EV2（E-0300 增补，w44 第 33 轮，2026-12-08）uc_emu32 真字节执行台对拍
# 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 对拍向量（全部直接执行盘面 Game.dll x86-32 真实机器码，每向量使用独立 Machine 防 hook 干扰）：
#   E1  FUN_6f7290b0        UberSplat 建站（正常三段＋birth=0/pause=0 无限驻留原版契约）
#   E2  FUN_6f7376b0/6f7369f0 站 19 前置色刷（逆序遍历、三态插值/直传、零脏位零时间修改）
#   E3  FUN_6f7426d0/6f73ec80/6f73eb00 帧推进状态机（dt<=1/256 早退、同帧级联穿透销毁入空闲栈、paused 冻结、Finish 中途冻结平滑衰变）
#   E4  FUN_6f7373d0        站 21 单槽无条件强刷（无视隐藏/不可视/非脏、先 6f740f10 后 6f737310、不清 bit3）
#   E5  FUN_6f73ca20/6f1964a0 缺口①纹理安装 flags（6 类×脏栈残值→低 6 位 0x01/0x02）＋缓存键忽略高 26 位
#   E6  FUN_6f704970/6f0e5840/6f0e5220/6f0eb230 缺口②+⑤绑定块→脏检查门→unit0 GL_MODULATE/unit1 关/blend/GEQUAL(0x3c808081)
#   E7  FUN_6f0f17a0/6f0f1370/6f0f12f0 缺口③格式(0,3) 逐顶点 stride=4 与单常量 stride=0 BGRA→RGBA 字节洗牌与 GL 调用流
#   E8  FUN_6f725d90/6f725e80/6f7231a0 缺口④b 战争迷雾 LUT 查色（32bpp 表2/边界表3/位9关/16bpp ARGB4444 展开/越界 0xff）
#   E9  FUN_6f7261d0        缺口④c + SPLAT-EV G 节重大勘误铁证（毒 edx=0xDEADBEEF 零崩，实为 slot.color×ShadowImageColor）
#   E10 FUN_6f0eac20        缺口④a 硬件 GL_FOG 差量同步（TerrainZFog 首跑五发＋次跑幂等零发）
# 用法：PYTHONPATH=.local/pylib python -I evidence/parsers/probe_e0300_splat_ev_emu.py <Game.dll>
#       [--write <摘要路径> | --check <摘要路径>]
import hashlib
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.path.insert(0, str(Path(__file__).resolve().parent))
from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
LINES = []
PASS_N = 0
FAIL_N = 0


def out(s):
    LINES.append(s)


def check(name, ok, detail=""):
    global PASS_N, FAIL_N
    if ok:
        PASS_N += 1
    else:
        FAIL_N += 1
    out(("[PASS] " if ok else "[FAIL] ") + name + (("  " + detail) if detail else ""))


def f32_bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bits_f32(u):
    return struct.unpack("<f", struct.pack("<I", u & 0xFFFFFFFF))[0]


def f32(x):
    return bits_f32(f32_bits(x))


def magic_div_byte(a, b):
    q = a * b
    return (q * 0x80808081) >> 39


def magic_div_argb(c1, c2):
    res = 0
    for shift in (0, 8, 16, 24):
        res |= magic_div_byte((c1 >> shift) & 0xFF, (c2 >> shift) & 0xFF) << shift
    return res


def lerp_argb_model(base_u32, deltas_argb, num_u32, den_u32):
    """镜像 FUN_6f7369f0: t = f32(f64(u32 num)) / f32(f64(u32 den)); c_k = u8(int(f32(base_k) + f32(delta_k) * t))."""
    t = f32(f32(float(num_u32 & 0xFFFFFFFF)) / f32(float(den_u32 & 0xFFFFFFFF)))
    out_bytes = [0, 0, 0, 0]
    # deltas_argb = (dA, dR, dG, dB) corresponding to byte offsets (3, 2, 1, 0)
    for idx, b_off in enumerate((3, 2, 1, 0)):
        b = (base_u32 >> (b_off * 8)) & 0xFF
        val = f32(f32(float(b)) + f32(f32(float(deltas_argb[idx])) * t))
        out_bytes[b_off] = int(val) & 0xFF
    return out_bytes[0] | (out_bytes[1] << 8) | (out_bytes[2] << 16) | (out_bytes[3] << 24)


def run_e1_ubersplat_create(dll):
    out("# E1: FUN_6f7290b0 UberSplat 建站真字节（正常三段＋birth=0/pause=0 无限驻留契约）")
    m = Machine(dll)
    create_calls = []

    def hk_create_slot(m_, ab):
        fn_p, sz_p, org_p, pos_p, img_t = m_.r32(ab, 5)
        create_calls.append(
            (img_t, m_.rf(sz_p, 2), m_.rf(org_p, 2), m_.rf(pos_p, 3))
        )
        return 5, 7  # return slot idx 7

    m.add_func_hook(0x6F713250, hk_create_slot)
    terrain = m.alloc(0x400)
    item = m.alloc(0x60)
    m.w32(item + 0x2C, 0xFFFFFFFF)
    pos = m.alloc(0x10)
    m.wf(pos, 128.0, 256.0, 0.0)
    fname = m.alloc(0x20)
    m.w(fname, b"splat.blp\0")
    # args: pos, radius, start, mid, end, birth, pause, decay, fname, terrain
    eax, _ = m.call(
        0x6F7290B0,
        args=(
            pos, f32_bits(64.0), 0x00102030, 0xFF406080, 0x00000000,
            f32_bits(1.0), f32_bits(2.0), f32_bits(0.5), fname, terrain,
        ),
        ecx=item,
    )
    deltas0 = [struct.unpack("<i", m.r(item + 0x0C + 4 * k, 4))[0] for k in range(4)]
    deltas1 = [struct.unpack("<i", m.r(item + 0x1C + 4 * k, 4))[0] for k in range(4)]
    ok1 = (
        eax == 1
        and m.r32(item + 0x00) == terrain
        and m.r32(item + 0x04) == 0
        and m.r32(item + 0x08) == 896
        and m.r32(item + 0x2C) == 7
        and m.r32(item + 0x3C) == 256
        and m.r32(item + 0x40) == 512
        and m.r32(item + 0x44) == 128
        and m.r32(item + 0x48) == 0
        and m.r32(item + 0x4C) == 0
        and deltas0 == [0xFF, 0x30, 0x40, 0x50]
        and deltas1 == [-0xFF, -0x40, -0x60, -0x80]
        and create_calls == [(4, [128.0, 128.0], [64.0, 64.0], [128.0, 256.0, 0.0])]
    )
    check(
        "E1a FUN_6f7290b0 正常三段(1s/2s/0.5s→256/512/128,total=896,type=4,size=2r,origin=r)",
        ok1,
        f"slot={m.r32(item+0x2c)} ticks=({m.r32(item+0x3c)},{m.r32(item+0x40)},{m.r32(item+0x44)}) d0={deltas0} d1={deltas1}",
    )
    # Case 1b: birth=0, pause=0 -> state=1, paused(+0x48)=1 (infinite hold)
    item2 = m.alloc(0x60)
    m.w32(item2 + 0x2C, 0xFFFFFFFF)
    eax2, _ = m.call(
        0x6F7290B0,
        args=(
            pos, f32_bits(32.0), 0xFFFFFFFF, 0xFF808080, 0x00000000,
            f32_bits(0.0), f32_bits(0.0), f32_bits(1.0), fname, terrain,
        ),
        ecx=item2,
    )
    check(
        "E1b FUN_6f7290b0 birth=0∧pause=0 → 初态 state=1, paused(+0x48)=1(无限驻留)",
        eax2 == 1 and m.r32(item2 + 0x4C) == 1 and m.r32(item2 + 0x48) == 1 and m.r32(item2 + 0x08) == 256,
        f"state={m.r32(item2+0x4c)} paused={m.r32(item2+0x48)} total={m.r32(item2+0x08)}",
    )


def run_e2_station19_color_brush(dll):
    out("# E2: FUN_6f7376b0 + FUN_6f7369f0 站 19 前置色刷真字节（逆序遍历/三态精确色/零脏位）")
    m = Machine(dll)
    terrain = m.alloc(0x400)
    slots = m.alloc(4 * 0xA0)
    m.w32(terrain + 0x2CC, slots)
    for k in range(3):
        m.w32(slots + k * 0xA0 + 0x04, 0x03)  # flags without dirty bit3
        m.w32(slots + k * 0xA0 + 0x48, 0x11111111)
    writes = []

    def make_item(slot_idx, state, elapsed, birth, pause, decay, c_start, c_mid, c_end):
        p = m.alloc(0x60)
        m.w32(p + 0x00, terrain)
        m.w32(p + 0x04, elapsed)
        m.w32(p + 0x08, birth + pause + decay)
        for k, sh in enumerate((24, 16, 8, 0)):
            d0 = ((c_mid >> sh) & 0xFF) - ((c_start >> sh) & 0xFF)
            d1 = ((c_end >> sh) & 0xFF) - ((c_mid >> sh) & 0xFF)
            m.w32(p + 0x0C + 4 * k, d0 & 0xFFFFFFFF)
            m.w32(p + 0x1C + 4 * k, d1 & 0xFFFFFFFF)
        m.w32(p + 0x2C, slot_idx & 0xFFFFFFFF)
        m.w32(p + 0x30, c_start)
        m.w32(p + 0x34, c_mid)
        m.w32(p + 0x38, c_end)
        m.w32(p + 0x3C, birth)
        m.w32(p + 0x40, pause)
        m.w32(p + 0x44, decay)
        m.w32(p + 0x4C, state)
        return p

    # Record call order via site hook on FUN_6f73c7c0 entry without replacing it
    def on_c7c0(m_):
        esp = m_.mu.reg_read(xr.UC_X86_REG_ESP)
        sidx, col_p = m_.r32(esp + 4, 2)
        writes.append((sidx, m_.r32(col_p)))

    m.add_site_hook(0x6F73C7C0, on_c7c0)
    it0 = make_item(0, 0, 128, 256, 512, 128, 0x00102030, 0xFF406080, 0x00000000)
    it1 = make_item(1, 1, 400, 256, 512, 128, 0x00102030, 0xCC556677, 0x00000000)
    it2 = make_item(2, 2, 832, 256, 512, 128, 0x00102030, 0xFF406080, 0x00102030)
    it3 = make_item(-1, 0, 64, 256, 512, 128, 0x00000000, 0xFFFFFFFF, 0x00000000)
    arr = m.alloc(16)
    m.w32(arr, it0, it1, it2, it3)
    mgr = m.alloc(0x30)
    m.w32(mgr + 0x00, terrain)
    m.w32(mgr + 0x08, 4)
    m.w32(mgr + 0x0C, arr)

    m.call(0x6F7376B0, ecx=mgr)
    w0 = lerp_argb_model(0x00102030, (0xFF, 0x30, 0x40, 0x50), 128, 256)
    w1 = 0xCC556677
    w2 = lerp_argb_model(0xFF406080, (-0xFF, -0x30, -0x40, -0x50), 832 - 512 - 256, 128)
    got_colors = [m.r32(slots + k * 0xA0 + 0x48) for k in range(3)]
    flags_untouched = all(m.r32(slots + k * 0xA0 + 0x04) == 0x03 for k in range(3))
    time_untouched = (m.r32(it0 + 4) == 128 and m.r32(it1 + 4) == 400 and m.r32(it2 + 4) == 832)
    check(
        "E2 FUN_6f7376b0 逆序色刷(跳过dead槽3→2→1→0;三态位级全同;零脏位/零时间推进)",
        writes == [(2, w2), (1, w1), (0, w0)]
        and got_colors == [w0, w1, w2]
        and flags_untouched
        and time_untouched,
        f"writes={[(s, hex(c)) for s, c in writes]} want={[hex(w2), hex(w1), hex(w0)]}",
    )


def run_e3_ubersplat_advance(dll):
    out("# E3: FUN_6f7426d0 / FUN_6f73ec80 / FUN_6f73eb00 帧推进状态机与 Finish 真字节")
    m = Machine(dll)
    removed = []
    m.add_func_hook(0x6F736750, lambda m_, ab: (removed.append(m_.r32(ab)), (1, 0))[1])
    terrain = m.alloc(0x400)

    def make_item(slot_idx, state, paused, elapsed, birth, pause, decay, c_start, c_mid, c_end):
        p = m.alloc(0x60)
        m.w32(p + 0x00, terrain)
        m.w32(p + 0x04, elapsed)
        m.w32(p + 0x08, birth + pause + decay)
        for k, sh in enumerate((24, 16, 8, 0)):
            m.w32(p + 0x0C + 4 * k, (((c_mid >> sh) & 0xFF) - ((c_start >> sh) & 0xFF)) & 0xFFFFFFFF)
            m.w32(p + 0x1C + 4 * k, (((c_end >> sh) & 0xFF) - ((c_mid >> sh) & 0xFF)) & 0xFFFFFFFF)
        m.w32(p + 0x2C, slot_idx)
        m.w32(p + 0x30, c_start)
        m.w32(p + 0x34, c_mid)
        m.w32(p + 0x38, c_end)
        m.w32(p + 0x3C, birth)
        m.w32(p + 0x40, pause)
        m.w32(p + 0x44, decay)
        m.w32(p + 0x48, paused)
        m.w32(p + 0x4C, state)
        return p

    # E3a: dt == 1/256.0 early return
    it_a = make_item(10, 0, 0, 10, 256, 256, 256, 0, 0xFFFFFFFF, 0)
    r_a, _ = m.call(0x6F73EC80, args=(0x3B800000,), ecx=it_a)
    check("E3a FUN_6f73ec80 dt==1/256.0f 早退(elapsed不变,返1)", r_a == 1 and m.r32(it_a + 4) == 10, f"ret={r_a} el={m.r32(it_a+4)}")

    # E3b: single big dt cascades 0->1->2->destroy and pushes index onto manager free stack
    it_b = make_item(11, 0, 0, 0, 256, 512, 128, 0, 0xFFFFFFFF, 0)  # total = 896 (3.5s)
    it_c = make_item(12, 1, 1, 256, 256, 0, 128, 0, 0xFFFFFFFF, 0)  # paused=1 infinite hold
    arr = m.alloc(16)
    m.w32(arr, it_b, it_c)
    freestack = m.alloc(64)
    mgr = m.alloc(0x30)
    m.w32(mgr + 0x00, terrain)
    m.w32(mgr + 0x08, 2)
    m.w32(mgr + 0x0C, arr)
    m.w32(mgr + 0x14, 16)  # free stack cap
    m.w32(mgr + 0x18, 0)   # free stack count
    m.w32(mgr + 0x1C, freestack)
    m.call(0x6F7426D0, args=(f32_bits(3.5),), ecx=mgr)
    check(
        "E3b FUN_6f7426d0 大dt=3.5s同帧级联销毁0号(slot→-1/调6f736750/压空闲栈)+paused1号冻结",
        m.r32(it_b + 0x2C) == 0xFFFFFFFF
        and m.r32(it_b + 4) == 0
        and removed == [11]
        and m.r32(mgr + 0x18) == 1
        and m.r32(freestack) == 0
        and m.r32(it_c + 0x2C) == 12
        and m.r32(it_c + 0x4C) == 1
        and m.r32(it_c + 4) == 256,
        f"removed={removed} freecnt={m.r32(mgr+0x18)} free[0]={m.r32(freestack)} c_state={m.r32(it_c+0x4c)}",
    )

    # E3c: FinishUberSplat FUN_6f73eb00 mid-birth freezes interpolated color into mid(+0x34) & recomputes delta1
    it_f = make_item(13, 0, 1, 128, 256, 512, 128, 0x00102030, 0xFF406080, 0x00000000)
    m.call(0x6F73EB00, ecx=it_f)
    frozen = lerp_argb_model(0x00102030, (0xFF, 0x30, 0x40, 0x50), 128, 256)
    d1_got = [struct.unpack("<i", m.r(it_f + 0x1C + 4 * k, 4))[0] for k in range(4)]
    d1_want = [-((frozen >> sh) & 0xFF) for sh in (24, 16, 8, 0)]
    check(
        "E3c FUN_6f73eb00 Finish birth中途冻结当前色入mid+重算delta1+置state=2/paused=0/elapsed=birth+pause",
        m.r32(it_f + 0x34) == frozen
        and d1_got == d1_want
        and m.r32(it_f + 0x48) == 0
        and m.r32(it_f + 0x4C) == 2
        and m.r32(it_f + 0x04) == 768,
        f"frozen=0x{frozen:08x} d1={d1_got} el={m.r32(it_f+4)}",
    )


def run_e4_station21_force_refresh(dll):
    out("# E4: FUN_6f7373d0 站 21 单槽无条件强刷真字节（无视标志/不清 bit3）")
    m = Machine(dll)
    seq = []
    m.add_func_hook(0x6F740F10, lambda m_, ab: (seq.append(("fill", m_.r32(ab))), (1, 0))[1])
    m.add_func_hook(0x6F737310, lambda m_, ab: (seq.append(("draw", m_.r32(ab))), (1, 0))[1])
    host = m.alloc(0x400)
    slots = m.alloc(4 * 0xA0)
    m.w32(host + 0x2CC, slots)
    target_slot = slots + 2 * 0xA0
    m.w32(target_slot + 0x00, 5)     # class 5
    m.w32(target_slot + 0x04, 0x09)  # active|dirty, bit1=0 hidden, bit2=0 invisible
    m.call(0x6F7373D0, args=(2,), ecx=host)
    check(
        "E4 FUN_6f7373d0 无条件先调6f740f10后6f737310(无视bit1/2,且不清除bit3脏位)",
        seq == [("fill", target_slot), ("draw", target_slot)] and m.r32(target_slot + 0x04) == 0x09,
        f"seq={[(k, hex(v)) for k, v in seq]} flags_after=0x{m.r32(target_slot+4):x}",
    )


def run_e5_gap1_texture_flags(dll):
    out("# E5: 缺口① FUN_6f73ca20 纹理 flags(6类×脏栈)＋FUN_6f1964a0 缓存键忽略高26位真字节")
    m = Machine(dll)
    load_calls = []

    def s_copy(m_, ab):
        dst, src, mx = m_.r32(ab, 3)
        raw = m_.r(src, 256).split(b"\0", 1)[0][: mx - 1]
        m_.w(dst, raw + b"\0")
        return 3, len(raw)

    def s_cat(m_, ab):
        dst, src, mx = m_.r32(ab, 3)
        cur = m_.r(dst, 256).split(b"\0", 1)[0]
        add = m_.r(src, 256).split(b"\0", 1)[0]
        res = (cur + add)[: mx - 1]
        m_.w(dst, res + b"\0")
        return 3, len(res)

    def s_dup(m_, ab):
        src = m_.r32(ab)
        raw = m_.r(src, 256).split(b"\0", 1)[0]
        p = m_.alloc(len(raw) + 1)
        m_.w(p, raw + b"\0")
        return 3, p

    m.set_import(("Storm.dll", "#501"), s_copy)
    m.set_import(("Storm.dll", "#503"), s_cat)
    m.set_import(("Storm.dll", "#590"), lambda m_, ab: (1, 0x12345678))
    m.set_import(("Storm.dll", "#507"), s_dup)
    m.set_import(("Storm.dll", "#403"), lambda m_, ab: (4, 0))
    m.add_func_hook(0x6F732E50, lambda m_, ab: (1, 0))
    m.add_func_hook(0x6F72C1B0, lambda m_, ab: (3, m_.alloc(0x24)))
    m.add_func_hook(0x6F04F1A0, lambda m_, ab: (0, 0))
    m.add_func_hook(0x6F04F200, lambda m_, ab: (0, m_.mu.reg_read(xr.UC_X86_REG_ECX)))

    def hk_load(m_, ab):
        path_p = m_.mu.reg_read(xr.UC_X86_REG_ECX)
        flags_p = m_.mu.reg_read(xr.UC_X86_REG_EDX)
        arg3, arg4 = m_.r32(ab, 2)
        path_s = m_.r(path_p, 256).split(b"\0", 1)[0].decode("latin-1")
        fl = m_.r32(flags_p)
        load_calls.append((path_s, fl & 0x3F, arg3, arg4))
        return 2, 0xABCD0000 + len(load_calls)

    m.add_func_hook(0x6F6FE6D0, hk_load)
    host = m.alloc(0x400)
    slots = m.alloc(6 * 0xA0)
    m.w32(host + 0x2CC, slots)
    fn_buf = m.alloc(0x40)
    m.w(fn_buf, b"foo.blp\0")
    # Pre-dirty stack region below call frame to prove bits 0..5 stay exact regardless of stack garbage
    m.w32(0x6FBED448, 1)  # load_flag = 1
    for t in range(6):
        m.w32(slots + t * 0xA0 + 0x00, t)
        m.w(0x001FFC00, b"\xFF" * 0x200)  # dirty stack with 0xFF
        m.call(0x6F73CA20, args=(t, fn_buf), ecx=host)
    want = [
        ("ReplaceableTextures\\Shadows\\foo.blp", 0x01, 0, 1),
        ("foo.blp", 0x01, 0, 1),
        ("foo.blp", 0x01, 0, 1),
        ("foo.blp", 0x01, 0, 1),
        ("foo.blp", 0x02, 1, 1),
        ("foo.blp", 0x01, 0, 1),
    ]
    check(
        "E5a FUN_6f73ca20 6类×脏栈0xFF: class0拼Shadows前缀/非4低6位=0x01/class4低6位=0x02且arg3=load_flag",
        load_calls == want,
        str([(p.split("\\")[-1], hex(f), a3, a4) for p, f, a3, a4 in load_calls]),
    )
    # E5b: FUN_6f1964a0 cache lookup ignores upper 26 bits of flags
    m2 = Machine(dll)
    m2.set_import(("Storm.dll", "#509"), lambda m_, ab: (3, 0))  # equal strings
    tbl = m2.alloc(0x40)
    buckets = m2.alloc(0x20)
    node = m2.alloc(0x40)
    name_p = m2.alloc(0x20)
    m2.w(name_p, b"foo.blp\0")
    m2.w32(tbl + 0x1C, buckets)
    m2.w32(tbl + 0x24, 0)         # mask = 0 (1 bucket)
    m2.w32(buckets + 0x00, 0)     # link offset 0
    m2.w32(buckets + 0x08, node)  # head = node
    m2.w32(node + 0x00, 0xCAFEBABE)  # hash
    m2.w32(node + 0x04, 0)           # next = 0
    m2.w32(node + 0x14, name_p)
    m2.w32(node + 0x18, 0x00000001)  # stored flags = 0x01
    q1 = m2.alloc(0x10)
    m2.w32(q1, name_p, 0xDEADBEC1)   # upper 26 bits garbage, low 6 bits == 0x01
    q2 = m2.alloc(0x10)
    m2.w32(q2, name_p, 0x00000002)   # low 6 bits == 0x02 (mismatch)
    hit1, _ = m2.call(0x6F1964A0, args=(0xCAFEBABE, q1), ecx=tbl)
    hit2, _ = m2.call(0x6F1964A0, args=(0xCAFEBABE, q2), ecx=tbl)
    check(
        "E5b FUN_6f1964a0 缓存键仅比低6位: 0xDEADBEC1(高26位垃圾)命中 / 0x02未命中",
        hit1 == node and hit2 == 0,
        f"hit1=0x{hit1:08x}(node=0x{node:08x}) hit2=0x{hit2:08x}",
    )


def run_e6_gap2_gap5_texunit_alpha(dll):
    out("# E6: 缺口②+⑤ FUN_6f704970→6f0e5840→6f0e5220→6f0eb230 真字节 GL 发射链")
    m = Machine(dll)
    gl_log = []
    m.set_import(("OPENGL32.dll", "glEnable"), lambda m_, ab: (gl_log.append(("glEnable", hex(m_.r32(ab)))), (1, 0))[1])
    m.set_import(("OPENGL32.dll", "glDisable"), lambda m_, ab: (gl_log.append(("glDisable", hex(m_.r32(ab)))), (1, 0))[1])
    m.set_import(("OPENGL32.dll", "glEnableClientState"), lambda m_, ab: (gl_log.append(("glEnableClientState", hex(m_.r32(ab)))), (1, 0))[1])
    m.set_import(("OPENGL32.dll", "glDisableClientState"), lambda m_, ab: (gl_log.append(("glDisableClientState", hex(m_.r32(ab)))), (1, 0))[1])
    m.set_import(("OPENGL32.dll", "glBindTexture"), lambda m_, ab: (gl_log.append(("glBindTexture", hex(m_.r32(ab)), m_.r32(ab + 4))), (2, 0))[1])
    m.set_import(("OPENGL32.dll", "glTexEnvi"), lambda m_, ab: (gl_log.append(("glTexEnvi", hex(m_.r32(ab)), hex(m_.r32(ab + 4)), hex(m_.r32(ab + 8)))), (3, 0))[1])
    m.set_import(("OPENGL32.dll", "glBlendFunc"), lambda m_, ab: (gl_log.append(("glBlendFunc", hex(m_.r32(ab)), hex(m_.r32(ab + 4)))), (2, 0))[1])
    m.set_import(("OPENGL32.dll", "glAlphaFunc"), lambda m_, ab: (gl_log.append(("glAlphaFunc", hex(m_.r32(ab)), hex(m_.r32(ab + 4)))), (2, 0))[1])
    # Stubs for glActiveTextureARB / glClientActiveTextureARB and dev vtable slot 0 (upload)
    act_stub = m.alloc(16)
    cact_stub = m.alloc(16)
    up_stub = m.alloc(16)
    for s in (act_stub, cact_stub, up_stub):
        m.w(s, b"\xc3")
    m.add_func_hook(act_stub, lambda m_, ab: (gl_log.append(("ActiveTex", hex(m_.r32(ab)))), (1, 0))[1])
    m.add_func_hook(cact_stub, lambda m_, ab: (gl_log.append(("ClientActiveTex", hex(m_.r32(ab)))), (1, 0))[1])
    m.add_func_hook(up_stub, lambda m_, ab: (gl_log.append(("UploadTex", hex(m_.r32(ab)))), (1, 0))[1])
    m.w32(0x6FBC5E88, act_stub)
    m.w32(0x6FBC5E8C, cact_stub)
    m.add_func_hook(0x6F0E3710, lambda m_, ab: (1, 0))  # ignore slot1 material reset here
    # Setup fake dev with vtable slot 0 = up_stub, slot 38 = 0x6f0e5840
    dev = m.alloc(0x600)
    vt = m.alloc(0x100)
    m.w32(vt + 0x00, up_stub)
    m.w32(vt + 0x98, 0x6F0E5840)
    m.w32(dev + 0x00, vt)
    m.w32(dev + 0xAC, 2)  # 2 texture units to exercise unit 0 + unit 1!
    m.w32(0x6FBC5420, dev)
    texobj = m.alloc(0x40)
    m.w32(texobj + 0x00, 0)    # dirty = 0
    m.w32(texobj + 0x30, 777)  # GL texture id = 777

    # Init bindblk 0x6fbedb08 via FUN_6f0e44a0 then call FUN_6f704970(texobj, state=0x9, fmt=2)
    m.call(0x6F0E44A0, ecx=0x6FBEDB08)
    m.call(0x6F704970, args=(2,), ecx=texobj, edx=0x9)
    blk = m.r32(0x6FBEDB08, 6)
    dirty_before = m.r32(dev + 0x520)
    # Test FUN_6f0e5220 with dirty=0 vs dirty=1
    chk0, _ = m.call(0x6F0E5220, args=(dev + 0x38C,), ecx=dev)
    m.w32(texobj + 0x00, 1)
    chk1, _ = m.call(0x6F0E5220, args=(dev + 0x38C,), ecx=dev)
    # Now run FUN_6f0eb230
    m.call(0x6F0EB230, ecx=dev)
    want_gl = [
        ("ActiveTex", "0x84c0"),
        ("ClientActiveTex", "0x84c0"),
        ("UploadTex", hex(texobj)),
        ("glEnable", "0xde1"),
        ("glBindTexture", "0xde1", 777),
        ("glTexEnvi", "0x2300", "0x2200", "0x2100"),
        ("glEnableClientState", "0x8078"),
        ("ActiveTex", "0x84c1"),
        ("ClientActiveTex", "0x84c1"),
        ("glDisable", "0xde1"),
        ("glDisableClientState", "0x8078"),
        ("glEnable", "0xbe2"),
        ("glBlendFunc", "0x302", "0x303"),
        ("glEnable", "0xbc0"),
        ("glAlphaFunc", "0x206", "0x3c808081"),
    ]
    check(
        "E6a 绑定块6字=[9,1,0,tex,0,2]+脏检查门FUN_6f0e5220(dirty0→0/dirty1→1)",
        blk == [0x9, 1, 0, texobj, 0, 2] and dirty_before == 1 and chk0 == 0 and chk1 == 1,
        f"blk={[hex(x) for x in blk]} chk=({chk0},{chk1})",
    )
    check(
        "E6b FUN_6f0eb230 真字节GL链: unit0=GL_MODULATE(0x2100)/unit1关/Blend(302,303)/Alpha(GEQUAL,0x3c808081)",
        gl_log == want_gl,
        f"n={len(gl_log)} alpha={gl_log[-1] if gl_log else None}",
    )


def run_e7_gap3_vertex_color(dll):
    out("# E7: 缺口③ FUN_6f0f17a0→6f0f1370→6f0f12f0 格式(0,3) 逐顶点/常量色 BGRA→RGBA 洗牌真字节")
    m = Machine(dll)
    gl_log = []
    m.set_import(("OPENGL32.dll", "glVertexPointer"), lambda m_, ab: (gl_log.append(("glVertexPointer", m_.r32(ab, 4))), (4, 0))[1])
    m.set_import(("OPENGL32.dll", "glNormalPointer"), lambda m_, ab: (gl_log.append(("glNormalPointer", m_.r32(ab, 3))), (3, 0))[1])
    m.set_import(("OPENGL32.dll", "glColorPointer"), lambda m_, ab: (gl_log.append(("glColorPointer", m_.r32(ab, 4))), (4, 0))[1])
    m.set_import(("OPENGL32.dll", "glTexCoordPointer"), lambda m_, ab: (gl_log.append(("glTexCoordPointer", m_.r32(ab, 4))), (4, 0))[1])
    m.set_import(("OPENGL32.dll", "glEnableClientState"), lambda m_, ab: (gl_log.append(("glEnableClientState", hex(m_.r32(ab)))), (1, 0))[1])
    m.set_import(("OPENGL32.dll", "glDisableClientState"), lambda m_, ab: (gl_log.append(("glDisableClientState", hex(m_.r32(ab)))), (1, 0))[1])
    m.set_import(("OPENGL32.dll", "glEnable"), lambda m_, ab: (gl_log.append(("glEnable", hex(m_.r32(ab)))), (1, 0))[1])

    dev = m.alloc(0xC00)
    cbuf = m.alloc(0x40)
    m.w32(dev + 0xAC, 1)    # 1 tex unit (no ActiveTextureARB needed)
    m.w32(dev + 0x224, 0)   # static vertex mode
    m.w32(dev + 0x228, 3)   # format 3 (pos+norm+color+uv0)
    m.w32(dev + 0xB88, 16)  # pre-sized >= 3
    m.w32(dev + 0xBA4, cbuf)
    m.w32(0x6FBC5DF8, 0)    # no glLockArraysEXT
    pos = m.alloc(36)
    norm = m.alloc(36)
    uv = m.alloc(24)
    col_arr = m.alloc(16)
    m.w32(col_arr, 0x11223344, 0xAA556677, 0xFF804020)
    # 13 args to FUN_6f0f17a0: count, pos, pos_stride, norm, norm_stride, col, col_stride, 0, 0, uv0, uv0_stride, 0, 0
    m.call(0x6F0F17A0, args=(3, pos, 12, norm, 12, col_arr, 4, 0, 0, uv, 8, 0, 0), ecx=dev)
    got_pv = m.r(cbuf, 12)
    want_pv = bytes([0x22, 0x33, 0x44, 0x11, 0x55, 0x66, 0x77, 0xAA, 0x80, 0x40, 0x20, 0xFF])
    has_cp = ("glColorPointer", [4, 0x1401, 0, cbuf]) in gl_log and ("glEnable", "0xb57") in gl_log
    check(
        "E7a 逐顶点色 stride=4: glColorPointer(4,UNSIGNED_BYTE,0)+GL_COLOR_MATERIAL+BGRA→RGBA 逐字节",
        got_pv == want_pv and has_cp,
        f"bytes={got_pv.hex()}",
    )
    # Constant color stride=0
    ccol = m.alloc(8)
    m.w32(ccol, 0xAA102030)
    m.call(0x6F0F17A0, args=(3, pos, 12, norm, 12, ccol, 0, 0, 0, uv, 8, 0, 0), ecx=dev)
    got_cc = m.r(cbuf, 12)
    want_cc = bytes([0x10, 0x20, 0x30, 0xAA] * 3)
    check(
        "E7b 单常量色 stride=0: 同一洗牌循环复制铺满 3 顶点为 [R,G,B,A]",
        got_cc == want_cc,
        f"bytes={got_cc.hex()}",
    )


def run_e8_gap4b_fow_lut(dll):
    out("# E8: 缺口④b FUN_6f725d90→6f725e80→6f7231a0 战争迷雾 LUT 查色真字节（全零替身）")
    m = Machine(dll)
    host = m.alloc(0x2300)
    cols, rows = 4, 4
    m.w32(host + 0xB4, cols)
    m.w32(host + 0xB8, rows)
    m.wf(host + 0xC4, 0.0)   # y_min
    m.wf(host + 0xC8, 0.0)   # x_min
    m.w32(host + 0x970, 0x7D91 | 0x200)  # bit9 (0x200) = 1 (FUN_6f742ac0 迷雾查色开)
    m.w32(host + 0x21E0, 1)              # boundary check enabled
    m.w32(host + 0x21E4, 0)              # 32bpp mode
    corners = m.alloc((cols + 1) * (rows + 1) * 28)
    m.w32(host + 0xE4, corners)
    for r in range(rows + 1):
        for c in range(cols + 1):
            idx = r * (cols + 1) + c
            m.w32(corners + idx * 28 + 4, idx)  # FUN_6f7231a0 returns [corner+4]&0x3ffff
    # Mark cell (2,1) corner idx = 1*5+2 = 7 with boundary flag 0x40
    m.w32(corners + 7 * 28 + 0x0C, 0x40)
    fog_grid = m.alloc(cols * rows)
    m.w32(host + 0x9C4, fog_grid)
    m.w(fog_grid + 1 * cols + 1, bytes([0x80]))  # cell (1,1) fog=0x80
    m.w(fog_grid + 1 * cols + 2, bytes([0x40]))  # cell (2,1) boundary fog=0x40
    # Populate 32bpp LUT table 2 (+0x9dc + 2*0x400) & table 3 (+0x9dc + 3*0x400)
    m.w32(host + 0x9DC + (2 * 256 + 0x00) * 4, 0xFFFFFFFF)
    m.w32(host + 0x9DC + (2 * 256 + 0x80) * 4, 0xFF404060)  # FoggedObject
    m.w32(host + 0x9DC + (2 * 256 + 0xFF) * 4, 0xFF000000)  # BlackMaskedObject
    m.w32(host + 0x9DC + (3 * 256 + 0x40) * 4, 0xFF202030)  # Boundary table 3[0x40]
    # Populate 16bpp LUT table 2 (+0x19dc + 2*0x200) entry 0x80 = 0xA5C3 -> expands to 0xAA55CC33
    m.w(host + 0x19DC + (2 * 256 + 0x80) * 2, struct.pack("<H", 0xA5C3))

    pos = m.alloc(16)
    out_c = m.alloc(8)
    # 1) cell (1,1) at (192,192): sub 64 -> (128,128) -> col=1,row=1 -> table2[0x80]
    m.wf(pos, 192.0, 192.0, 0.0)
    m.call(0x6F725D90, args=(out_c, pos), ecx=host)
    c1 = m.r32(out_c)
    # 2) cell (2,1) boundary at (320,192): -> table3[0x40]
    m.wf(pos, 320.0, 192.0, 0.0)
    m.call(0x6F725D90, args=(out_c, pos), ecx=host)
    c2 = m.r32(out_c)
    # 3) fog bit9 off at (192,192): -> table2[0x00] = 0xFFFFFFFF
    m.w32(host + 0x970, 0x7D91)  # ctor default: bit9 = 0
    m.wf(pos, 192.0, 192.0, 0.0)
    m.call(0x6F725D90, args=(out_c, pos), ecx=host)
    c3 = m.r32(out_c)
    # 4) 16bpp mode at (192,192) with bit9 on: 0xA5C3 -> 0xAA55CC33
    m.w32(host + 0x970, 0x7D91 | 0x200)
    m.w32(host + 0x21E4, 1)
    m.call(0x6F725D90, args=(out_c, pos), ecx=host)
    c4 = m.r32(out_c)
    # 5) OOB pos (9999,9999) in 32bpp -> FUN_6f7231a0=-1 -> al=0xff -> table2[0xff] = 0xFF000000
    m.w32(host + 0x21E4, 0)
    m.wf(pos, 9999.0, 9999.0, 0.0)
    m.call(0x6F725D90, args=(out_c, pos), ecx=host)
    c5 = m.r32(out_c)
    check(
        "E8 FUN_6f725d90 5景(32bpp表2/边界表3/位9关/16bpp ARGB4444展开/越界0xff)",
        (c1, c2, c3, c4, c5) == (0xFF404060, 0xFF202030, 0xFFFFFFFF, 0xAA55CC33, 0xFF000000),
        f"got={[hex(x) for x in (c1, c2, c3, c4, c5)]}",
    )


def run_e9_shadow_color_errata(dll):
    out("# E9: 缺口④c + SPLAT-EV G 节重大勘误铁证 FUN_6f7261d0（毒 edx=0xDEADBEEF 零崩）")
    m = Machine(dll)
    host = m.alloc(0x400)
    slot = m.alloc(0xA0)
    out_c = m.alloc(8)
    m.w32(slot + 0x00, 0)           # imageType = 0 (shadow)
    m.w32(slot + 0x48, 0xFF804020)  # slot color
    m.w32(host + 0x2FC, 0xAA000000) # MiscData [FogOfWar] ShadowImageColor = 170,0,0,0
    m.call(0x6F7261D0, args=(out_c, slot), ecx=host, edx=0xDEADBEEF)
    g1 = m.r32(out_c)
    m.w32(host + 0x2FC, 0xAA804020)
    m.call(0x6F7261D0, args=(out_c, slot), ecx=host, edx=0xDEADBEEF)
    g2 = m.r32(out_c)
    w1 = magic_div_argb(0xFF804020, 0xAA000000)
    w2 = magic_div_argb(0xFF804020, 0xAA804020)
    check(
        "E9 FUN_6f7261d0 传未映射毒edx=0xDEADBEEF仍精确返回 slot.color×ShadowImageColor(证伪链载edx)",
        g1 == w1 and g2 == w2,
        f"g1=0x{g1:08x}(want=0x{w1:08x}) g2=0x{g2:08x}(want=0x{w2:08x})",
    )


def run_e10_gap4a_glfog(dll):
    out("# E10: 缺口④a FUN_6f0eac20 硬件 GL_FOG 差量同步真字节（TerrainZFog 首跑五发＋次跑幂等）")
    m = Machine(dll)
    fog_log = []
    m.set_import(("OPENGL32.dll", "glFogi"), lambda m_, ab: (fog_log.append(("glFogi", hex(m_.r32(ab)), hex(m_.r32(ab + 4)))), (2, 0))[1])
    m.set_import(("OPENGL32.dll", "glFogf"), lambda m_, ab: (fog_log.append(("glFogf", hex(m_.r32(ab)), m_.rf(ab + 4))), (2, 0))[1])
    m.set_import(("OPENGL32.dll", "glFogfv"), lambda m_, ab: (fog_log.append(("glFogfv", hex(m_.r32(ab)), [round(x, 6) for x in m_.rf(m_.r32(ab + 4), 4)])), (2, 0))[1])
    dev = m.alloc(0x600)
    # Shadow initialized to different values so all 5 fields trigger on pass 1
    m.w32(dev + 0x4F0, 1)
    m.wf(dev + 0x4F4, 20000.0, 50000.0, 0.0)
    m.w32(dev + 0x500, 0)
    # Desired = TerrainZFog style=0(GL_LINEAR), start=3000, end=5000, density=0.5, color=0xFF102030
    m.w32(dev + 0x374, 0)
    m.wf(dev + 0x378, 3000.0, 5000.0, 0.5)
    m.w32(dev + 0x384, 0xFF102030)
    m.call(0x6F0EAC20, ecx=dev)
    pass1 = list(fog_log)
    fog_log.clear()
    m.call(0x6F0EAC20, ecx=dev)
    pass2 = list(fog_log)
    inv255 = bits_f32(0x3B808081)
    want_rgba = [round(f32(v * inv255), 6) for v in (0x10, 0x20, 0x30, 0xFF)]
    want_p1 = [
        ("glFogi", "0xb65", "0x2601"),
        ("glFogf", "0xb63", 3000.0),
        ("glFogf", "0xb64", 5000.0),
        ("glFogf", "0xb62", 0.5),
        ("glFogfv", "0xb66", want_rgba),
    ]
    check(
        "E10 FUN_6f0eac20 首跑五发(GL_LINEAR/3000/5000/0.5/ARGB→RGBAf)+次跑幂等零发",
        pass1 == want_p1 and pass2 == [],
        f"p1={pass1} p2_len={len(pass2)}",
    )


def main():
    if len(sys.argv) < 2:
        print("usage: probe_e0300_splat_ev_emu.py <Game.dll> [--write <out> | --check <out>]")
        return 2
    dll = sys.argv[1]
    sha = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    out(f"sha256 {sha}")
    check("00 Game.dll sha256 基准一致", sha == GAME_SHA, sha)
    run_e1_ubersplat_create(dll)
    run_e2_station19_color_brush(dll)
    run_e3_ubersplat_advance(dll)
    run_e4_station21_force_refresh(dll)
    run_e5_gap1_texture_flags(dll)
    run_e6_gap2_gap5_texunit_alpha(dll)
    run_e7_gap3_vertex_color(dll)
    run_e8_gap4b_fow_lut(dll)
    run_e9_shadow_color_errata(dll)
    run_e10_gap4a_glfog(dll)
    out(f"-- PASS={PASS_N} FAIL={FAIL_N}")
    body = "\n".join(LINES) + "\n"
    if len(sys.argv) >= 4 and sys.argv[2] == "--write":
        if FAIL_N != 0:
            print(body, end="")
            print(f"ERROR: FAIL={FAIL_N}, refusing --write", file=sys.stderr)
            return 1
        Path(sys.argv[3]).write_bytes(body.encode("utf-8"))
        h = hashlib.sha256(body.encode("utf-8")).hexdigest()
        print(f"WROTE {sys.argv[3]} bytes={len(body.encode('utf-8'))} PASS={PASS_N} FAIL={FAIL_N} sha256={h}")
        return 0
    if len(sys.argv) >= 4 and sys.argv[2] == "--check":
        want = Path(sys.argv[3]).read_bytes()
        got = body.encode("utf-8")
        h = hashlib.sha256(got).hexdigest()
        if want != got:
            print(f"MISMATCH against {sys.argv[3]} got_sha256={h}", file=sys.stderr)
            return 1
        print(f"CHECK OK {sys.argv[3]} bytes={len(got)} PASS={PASS_N} FAIL={FAIL_N} sha256={h}")
        return 0
    print(body, end="")
    return 0 if FAIL_N == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
