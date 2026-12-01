# e0300-w10-stateformula.py -- W10 世界渲染线设备态「手读式子 → 真实字节对拍」台。
#   用途：把本窗由 asm 手读出的四条式子，用 uc_emu32（unicorn 跑盘面真字节）重新导出并与手写模型比对：
#     (1) 极性 FUN_6f0ea2a0：effective = base & ~record & (1<<bit)（__thiscall ecx=base，edx=record，栈参 bit）。
#     (2) alpha 参考 FUN_6f0e5200(mode) = ALPHAREF[mode]（0x6fb66618 + mode*4）。
#     (3) 脏矩形并集 FUN_6f0e6bc0(texobj, rect*)：零/负面积→全贴图矩形；非空→逐分量 min/min/max/max 并入 texobj+4。
#     (4) 类号索引 FUN_6f737310 片段 0x6f737382..0x6f73739d：
#           state = *(u32*)(0x6fa585a0 + 4*(classId + 6*((flags>>9)&1)))，fmt = *(u32*)(0x6fa585d0 + 4*classId)。
#   纪律：纯静态，读盘面 Game.dll，零进程零 attach；只由 unicorn 解释指令语义，本件不实现任何指令。
#   用法：python -I -X utf8 e0300-w10-stateformula.py <Game.dll>    # 全 PASS 退出 0，否则退出 1。
import sys
import os

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uc_emu32 import Machine, POISON, STACK_TOP, xr  # noqa: E402

CLASS_STATE_VA = 0x6FA585A0
CLASS_FMT_VA = 0x6FA585D0
ALPHAREF_VA = 0x6FB66618

# 已 dump 的表真值（用于独立实现对拍）
CLASS_STATE = [0x9, 0x9, 0xD, 0xD, 0x8, 0xD]
CLASS_FMT = [0x2, 0x2, 0x2, 0x2, 0x2, 0x2]
ALPHAREF = [0xFF, 0xC0, 0x4, 0x4, 0x4, 0x4, 0x20, 0x0]

ok = [0, 0]


def A(cond, msg):
    ok[0 if cond else 1] += 1
    print("  [%s] %s" % ("PASS" if cond else "FAIL", msg))


def test_polarity(m):
    print("# (1) 极性 FUN_6f0ea2a0：effective = base & ~record & (1<<bit)")
    bad = 0
    n = 0
    for base in range(0, 0x80):
        for rec in range(0, 0x80):
            for bit in range(0, 7):
                eax, _ = m.call(0x6F0EA2A0, args=(bit,), ecx=base, edx=rec)
                want = 1 if (base & ~rec & (1 << bit)) & 0xFFFFFFFF else 0
                n += 1
                if eax != want:
                    bad += 1
    A(bad == 0, "极性 0x6f0ea2a0 base/record 全组合×bit0..6（%d 点）不符=%d" % (n, bad))
    # 关键实例：基态 0x7f 下回退类 state=0x8 只关 bit3（DepthMask）
    inst = []
    for bit in range(0, 7):
        eax, _ = m.call(0x6F0EA2A0, args=(bit,), ecx=0x7F, edx=0x8)
        inst.append(eax)
    A(inst == [1, 1, 1, 0, 1, 1, 1],
      "基态0x7f&类record0x8：仅 bit3 生效位转0 → %s（DepthMask 关，其余保持）" % inst)


def test_alpharef(m):
    print("# (2) alpha 参考 FUN_6f0e5200(mode) = ALPHAREF[mode]")
    bad = 0
    for mode in range(0, 8):
        eax, _ = m.call(0x6F0E5200, args=(mode,))
        if eax != ALPHAREF[mode]:
            bad += 1
            print("    mode=%d got=0x%x want=0x%x" % (mode, eax, ALPHAREF[mode]))
    A(bad == 0, "mode0..7 全等于 ALPHAREF 表（不符=%d）" % bad)


def _mk_texobj(m, w, h, rect):
    """建 texobj（首字=脏标志占位 0；+4..+0x10=当前矩形；+0x14/+0x18=尺寸）与入参矩形。"""
    t = m.alloc(0x40)
    m.w32(t, 0, rect[0], rect[1], rect[2], rect[3], 0, 0, 0)  # +0,+4,+8,+c,+10,+14,+18,+1c (后补尺寸)
    m.w32(t + 0x14, w, h)
    return t


def test_dirty_union(m):
    print("# (3) 脏矩形并集 FUN_6f0e6bc0：空→全贴图；非空→逐分量 min/min/max/max")
    cases = [
        # cur x0,y0,x1,y1 ; w,h ; in x0,y0,x1,y1 ; expect（纯逐分量 min/min/max/max；
        # 当前矩形不特殊「未置」——全零当前即锚到原点）
        (0, 0, 0, 0, 64, 32, 10, 5, 20, 15, (0, 0, 20, 15)),       # 全零当前：min 拉回原点
        (10, 5, 20, 15, 64, 32, 12, 7, 18, 25, (10, 5, 20, 25)),   # 相交扩 y1
        (10, 5, 20, 25, 64, 32, 2, 3, 40, 12, (2, 3, 40, 25)),     # 扩 x0/y0/x1
        (10, 5, 20, 15, 64, 32, 20, 5, 30, 9, (10, 5, 30, 15)),    # x0/x1 右扩
    ]
    bad = 0
    for (cx0, cy0, cx1, cy1, w, h, ix0, iy0, ix1, iy1, exp) in cases:
        t = _mk_texobj(m, w, h, (cx0, cy0, cx1, cy1))
        r = m.alloc(0x10)
        m.w32(r, ix0, iy0, ix1, iy1)
        m.call(0x6F0E6BC0, args=(t, r))
        got = tuple(m.r32(t + 4, 4))
        flag = m.r32(t)
        if got != exp or flag != 1:
            bad += 1
            print("    case cur=(%d,%d,%d,%d) in=(%d,%d,%d,%d) got=%s want=%s flag=%d" %
                  (cx0, cy0, cx1, cy1, ix0, iy0, ix1, iy1, got, exp, flag))
    A(bad == 0, "并集四例（含首并/扩左上/扩右下/邻接）不符=%d" % bad)

    # 空入参（零面积）→ 全贴图矩形 {0,0, +0x18(x extent), +0x14(y extent)}
    bad = 0
    for (ix0, iy0, ix1, iy1) in [(0, 0, 0, 0), (5, 5, 5, 9), (9, 2, 3, 8)]:
        t = _mk_texobj(m, 48, 24, (10, 10, 12, 12))
        r = m.alloc(0x10)
        m.w32(r, ix0, iy0, ix1, iy1)
        m.call(0x6F0E6BC0, args=(t, r))
        got = tuple(m.r32(t + 4, 4))
        # 全贴图：x0=0,y0=0,x1=texobj+0x18(=w=48 此处后者视实现),y1=texobj+0x14
        # 实测按 +0x18→x1, +0x14→y1（见反汇编 0x6f0e6c23 段）
        exp = (0, 0, m.r32(t + 0x18), m.r32(t + 0x14))
        if got != exp:
            bad += 1
            print("    empty in=(%d,%d,%d,%d) got=%s want=%s" % (ix0, iy0, ix1, iy1, got, exp))
    A(bad == 0, "零/负面积入参→全贴图矩形（三例）不符=%d" % bad)


def micro_class_index(m, class_id, flags):
    """跑真字节 0x6f737382..0x6f73739d（不含结尾 call），返回 (edx=state, 栈顶被 push 的 fmt)。"""
    mu = m.mu
    obj = m.alloc(0x60)
    m.w32(obj, class_id)          # +0 = 类号
    m.w32(obj + 4, flags)         # +4 = 标志
    m.w32(obj + 0x4C, 0)          # +0x4c = texobj（不影响索引）
    esp = STACK_TOP - 0x200
    mu.reg_write(xr.UC_X86_REG_ESI, obj)
    mu.reg_write(xr.UC_X86_REG_ESP, esp)
    mu.reg_write(xr.UC_X86_REG_EAX, POISON)
    mu.reg_write(xr.UC_X86_REG_ECX, POISON)
    mu.reg_write(xr.UC_X86_REG_EDX, POISON)
    # 在 0x6f7373a4（结尾 call 前）停：end 地址
    mu.emu_start(0x6F737382, 0x6F7373A4, 0, 100)
    edx = mu.reg_read(xr.UC_X86_REG_EDX)
    esp_after = mu.reg_read(xr.UC_X86_REG_ESP)
    pushed_fmt = m.r32(esp_after)   # push [ecx*4+0x6fa585d0] 压栈后 esp 指向它
    return edx, pushed_fmt


def test_class_index(m):
    print("# (4) 类号索引 0x6f737382..0x6f73739d：state[classId+6*bit9] / fmt[classId]")
    bad = 0
    n = 0
    for cid in range(6):
        for bit9 in (0, 1):
            flags = bit9 << 9
            edx, fmt = micro_class_index(m, cid, flags)
            want_state = CLASS_STATE[cid]           # bit9 不改 state（两行同值）
            want_fmt = CLASS_FMT[cid]
            n += 1
            if edx != want_state or fmt != want_fmt:
                bad += 1
                print("    cid=%d bit9=%d state=0x%x(want0x%x) fmt=0x%x(want0x%x)" %
                      (cid, bit9, edx, want_state, fmt, want_fmt))
    A(bad == 0, "六类×双子模（%d 点）state/fmt 对拍不符=%d" % (n, bad))
    A(CLASS_STATE[4] == 0x8, "地形裙回退类=4 → state=0x8（仅 bit3 深写关，Lighting 留基态 ON）")


def test_diffgate(m):
    print("# (5) 差量门 FUN_6f0eb3c0：needs_apply=(base&~rec&bit)!=(baseSh&~recSh&bit)，out=生效布尔")
    bad = 0
    n = 0
    cases = [
        # base, baseSh, rec, recSh, bit
        (0x7F, 0x7E, 0x00, 0x00, 3),   # base 新增 bit3（0x7E 无 bit0? 0x7e 有 bit0..6 除 bit0）→ 见公式
        (0x7F, 0x7F, 0x08, 0x00, 3),   # rec 新压 bit3 → 生效 1→0，needs
        (0x7F, 0x7F, 0x08, 0x08, 3),   # 无变化 → 不 needs，out=0
        (0x7F, 0x7F, 0x00, 0x00, 2),   # 无变化 → out=1 恒等
        (0x7F, 0x73, 0x00, 0x00, 0),   # base shadow 变（0x73 无 bit0..3? 有 bit0,1,4,5,6）
    ]
    for (base, baseSh, rec, recSh, bit) in cases:
        out = m.alloc(4)
        m.w32(out, 0xDEADBEEF)
        eax, _ = m.call(0x6F0EB3C0, args=(rec, recSh, bit, out), ecx=base, edx=baseSh)
        eff_now = 1 if (base & ~rec & (1 << bit)) & 0xFFFFFFFF else 0
        eff_prev = 1 if (baseSh & ~recSh & (1 << bit)) & 0xFFFFFFFF else 0
        want_apply = 1 if eff_now != eff_prev else 0
        got_out = m.r32(out)
        n += 1
        if eax != want_apply or got_out != eff_now:
            bad += 1
            print("    base=0x%x baseSh=0x%x rec=0x%x recSh=0x%x bit=%d -> eax=%d(want%d) out=%d(want%d)" %
                  (base, baseSh, rec, recSh, bit, eax, want_apply, got_out, eff_now))
    # 随机广泛对拍
    import random
    rnd = random.Random(0x5A17)
    for _ in range(4000):
        base = rnd.randint(0, 0x7F)
        baseSh = rnd.randint(0, 0x7F)
        rec = rnd.randint(0, 0x7F)
        recSh = rnd.randint(0, 0x7F)
        bit = rnd.randint(0, 6)
        out = m.alloc(4)
        m.w32(out, 0)
        eax, _ = m.call(0x6F0EB3C0, args=(rec, recSh, bit, out), ecx=base, edx=baseSh)
        eff_now = 1 if (base & ~rec & (1 << bit)) & 0xFFFFFFFF else 0
        eff_prev = 1 if (baseSh & ~recSh & (1 << bit)) & 0xFFFFFFFF else 0
        want_apply = 1 if eff_now != eff_prev else 0
        n += 1
        if eax != want_apply or m.r32(out) != eff_now:
            bad += 1
    A(bad == 0, "差量门 定例5 + 随机4000 点对拍不符=%d" % bad)


def _decode_xy(rec0):
    """顶点/角格同编码：X 取 (rec0>>9)&0x7fc000，Y 取 rec0&0x7fc000，均 |0x47800000 后 −98304.0。"""
    import struct
    xa = ((rec0 >> 9) & 0x7FC000) | 0x47800000   # X9 → block+0x38
    ya = (rec0 & 0x7FC000) | 0x47800000           # Y10 → block+0x3c
    fx = struct.unpack("<f", struct.pack("<I", xa))[0] - 98304.0
    fy = struct.unpack("<f", struct.pack("<I", ya))[0] - 98304.0
    return fx, fy


def test_origin(m):
    print("# (6) 块原点写方 FUN_6f73d9f0：+0x38=X原点/+0x3c=Y原点，自块基格 X9/Y10 −98304")
    import struct
    bad = 0
    n = 0
    cases = [  # rowlen=rowh=32, 块 col/row 合法（4 格/块，col*4+4<=32）
        (2, 3, 0x12345678), (0, 0, 0x00800000), (5, 6, 0x0ABCDEF0), (7, 0, 0x1FFFFFFF),
    ]
    for (col, row, rec0) in cases:
        host = m.alloc(0x200)
        blk = m.alloc(0x94)
        cells = m.alloc(0x4000 * 4)
        RL = 32
        m.w32(host + 0xB4, RL)
        m.w32(host + 0xB8, 32)
        m.w32(host + 0xE4, cells)
        base_idx = (RL + 1) * (row * 4) + (col * 4)   # 块 4×4 角格基格
        m.w32(cells + base_idx * 0x1C, rec0)
        # 手动 cdecl 调用 FUN_6f73d9f0(block, col, row)，停在 0x6f73dab0（原点已写、循环前）
        esp = STACK_TOP - 0x200
        for v in (row, col, blk):
            esp -= 4
            m.w32(esp, v)
        esp -= 4
        m.w32(esp, 0x30000000)  # 假返回哨兵
        mu = m.mu
        mu.reg_write(xr.UC_X86_REG_ECX, host)
        mu.reg_write(xr.UC_X86_REG_ESP, esp)
        for r in (xr.UC_X86_REG_EAX, xr.UC_X86_REG_EBX, xr.UC_X86_REG_EDX,
                  xr.UC_X86_REG_ESI, xr.UC_X86_REG_EDI):
            mu.reg_write(r, POISON)
        mu.emu_start(0x6F73D9F0, 0x6F73DAB0, 0, 4000)
        o38 = m.r32(blk + 0x38)
        o3c = m.r32(blk + 0x3C)
        wx, wy = _decode_xy(rec0)
        got38 = struct.unpack("<f", struct.pack("<I", o38))[0]
        got3c = struct.unpack("<f", struct.pack("<I", o3c))[0]
        n += 1
        # +0x38=X(wx)  +0x3c=Y(wy)，浮点比较容许 ±0（同字节应严格等）
        if o38 != struct.unpack("<I", struct.pack("<f", wx))[0] or \
           o3c != struct.unpack("<I", struct.pack("<f", wy))[0]:
            bad += 1
            print("    col=%d row=%d rec0=0x%08x base_idx=%d -> +0x38=%.3f(%.3f) +0x3c=%.3f(%.3f)" %
                  (col, row, rec0, base_idx, got38, wx, got3c, wy))
    A(bad == 0, "块原点 4 例（col2/row3、0/0、5/6、7/0）字节级对拍不符=%d" % bad)


def main(argv):
    if len(argv) < 2:
        print("用法: python -I -X utf8 e0300-w10-stateformula.py <Game.dll>", file=sys.stderr)
        return 2
    m = Machine(argv[1])
    print("# uc_emu32 设备态式子对拍（ImageBase=0x%08x，入口集=真字节）" % m.base)
    test_polarity(m)
    test_alpharef(m)
    test_dirty_union(m)
    test_class_index(m)
    test_diffgate(m)
    test_origin(m)
    print("# 汇总 PASS=%d FAIL=%d" % (ok[0], ok[1]))
    return 0 if ok[1] == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
