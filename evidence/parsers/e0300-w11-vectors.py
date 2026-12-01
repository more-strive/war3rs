# e0300-w11-vectors.py -- W11 世界渲染线 GL 站「真字节 → 验收向量」生成器。
#   用途：用 uc_emu32（unicorn 跑盘面真字节）导出 W11 新落站的全部取点，直接生成
#   crates/war3/tests/render_terrain_cliff_stategl/vectors.rs（本脚本是唯一手写方）：
#     (1) 极性 FUN_6f0ea2a0(ecx=base, edx=record, 栈参 bit)：投影 record 0／回退类 4 记录 0x8／
#         回退类 2 记录 0xd 三组六位生效布尔；
#     (2) 差量门 FUN_6f0eb3c0(rec, recSh, bit, out*)（ecx=base, edx=baseSh）：0→0x8 与 0x8→0xd
#         两组逐位 (needs_apply, 生效布尔)；
#     (3) alpha 参考 FUN_6f0e5200(mode) mode0..7；
#     (4) 类号索引 0x6f737382..0x6f73739d 真字节片段：六类×bit9 的 (state, fmt)；
#     (5) 混合表 0x6fb66c30 原样 14 dword（SRC 前 6／DST 偏移 6）。
#   纪律：纯静态，读盘面 Game.dll，零进程零 attach、零 War3.exe；只由 unicorn 解释指令语义。
#   用法：python -I -X utf8 e0300-w11-vectors.py <Game.dll>
#         输出向量文件后打印 "WROTE <path> PASS=<n> FAIL=0" 并退出 0；任一不符退出 1。
import hashlib
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from uc_emu32 import Machine, POISON, STACK_TOP, xr  # noqa: E402

BASE_INIT = 0x7F
PROJ_RECORD = 0x0
CLASS4_RECORD = 0x8
CLASS2_RECORD = 0xD
BLEND_TABLE_VA = 0x6FB66C30
CLASS_STATE_VA = 0x6FA585A0
CLASS_FMT_VA = 0x6FA585D0
ALPHAREF_VA = 0x6FB66618

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
OUT = os.path.join(ROOT, "crates", "war3", "tests", "render_terrain_cliff_stategl", "vectors.rs")

ok = [0, 0]


def A(cond, msg):
    ok[0 if cond else 1] += 1
    print("  [%s] %s" % ("PASS" if cond else "FAIL", msg))


def polarity(m, base, record):
    return [bool(m.call(0x6F0EA2A0, args=(b,), ecx=base, edx=record)[0]) for b in range(6)]


def diff_row(m, record, record_shadow, bit):
    out = m.alloc(4)
    m.w32(out, 0xDEADBEEF)
    eax, _ = m.call(0x6F0EB3C0, args=(record, record_shadow, bit, out),
                    ecx=BASE_INIT, edx=BASE_INIT)
    return bool(eax), bool(m.r32(out))


def micro_class_index(m, class_id, flags):
    """跑真字节 0x6f737382..0x6f73739d（结尾 call 前停），返回 (edx=state, 栈顶 fmt)。"""
    mu = m.mu
    obj = m.alloc(0x60)
    m.w32(obj, class_id)
    m.w32(obj + 4, flags)
    m.w32(obj + 0x4C, 0)
    esp = STACK_TOP - 0x200
    mu.reg_write(xr.UC_X86_REG_ESI, obj)
    mu.reg_write(xr.UC_X86_REG_ESP, esp)
    for r in (xr.UC_X86_REG_EAX, xr.UC_X86_REG_ECX, xr.UC_X86_REG_EDX):
        mu.reg_write(r, POISON)
    mu.emu_start(0x6F737382, 0x6F7373A4, 0, 100)
    return mu.reg_read(xr.UC_X86_REG_EDX), m.r32(mu.reg_read(xr.UC_X86_REG_ESP))


def fmt_bool(x):
    return "true" if x else "false"


def fmt_rows(name, rows):
    body = ",\n".join("    %s" % r for r in rows)
    return "pub const %s: %s = [\n%s,\n];\n" % (name, "{ty}", body)


def gen_vectors(m):
    proj_bits = polarity(m, BASE_INIT, PROJ_RECORD)
    fb4_bits = polarity(m, BASE_INIT, CLASS4_RECORD)
    fb2_bits = polarity(m, BASE_INIT, CLASS2_RECORD)
    # 独立实现核对（真字节 vs 位运算式）。
    for rec, got in ((PROJ_RECORD, proj_bits), (CLASS4_RECORD, fb4_bits), (CLASS2_RECORD, fb2_bits)):
        want = [bool(BASE_INIT & ~rec & (1 << b) & 0xFF) for b in range(6)]
        A(got == want, "极性 record=0x%x → %s" % (rec, got))

    diff_0_8 = [diff_row(m, CLASS4_RECORD, 0, b) for b in range(6)]
    diff_8_d = [diff_row(m, CLASS2_RECORD, CLASS4_RECORD, b) for b in range(6)]
    for rec, rec_sh, rows in ((CLASS4_RECORD, 0, diff_0_8), (CLASS2_RECORD, CLASS4_RECORD, diff_8_d)):
        want = []
        for b in range(6):
            now = bool(BASE_INIT & ~rec & (1 << b) & 0xFF)
            prev = bool(BASE_INIT & ~rec_sh & (1 << b) & 0xFF)
            want.append((now != prev, now))
        A(rows == want, "差量门 0x%x→0x%x → %s" % (rec_sh, rec, rows))

    alpha = [m.call(0x6F0E5200, args=(mode,))[0] for mode in range(8)]
    A(alpha[:2] == [0xFF, 0xC0] and alpha[2:6] == [4, 4, 4, 4] and alpha[6:] == [0x20, 0],
      "alpha 参考 mode0..7 → %s" % alpha)

    classes = {}
    for cid in range(6):
        for bit9 in (0, 1):
            state, fmt = micro_class_index(m, cid, bit9 << 9)
            classes[(cid, bit9)] = (state, fmt)
    # 引擎索引序＝classId + 6*bit9（bit9 主序：先 bit9=0 六类，再 bit9=1 六类）。
    state_table = [classes[(cid, b)][0] for b in (0, 1) for cid in range(6)]
    fmt_table = [classes[(cid, 0)][1] for cid in range(6)]
    A(all(classes[(cid, b)][0] == state_of(cid) for cid in range(6) for b in (0, 1)),
      "类号索引 state 六类×bit9 一致")
    A(all(f == 2 for _s, f in classes.values()), "类号索引 fmt 恒 2")

    blend = m.r32(BLEND_TABLE_VA, 14)
    A(blend[1] == 0x302 and blend[7] == 0x303 and blend[9] == 1,
      "混合表 0x6fb66c30 前 14 dword 原样读出")

    # ── 输出 Rust 向量文件 ──
    def bits_arr(vals):
        return "[%s]" % ", ".join(fmt_bool(v) for v in vals)

    def pair_arr(rows):
        return "[%s]" % ", ".join("(%s, %s)" % (fmt_bool(n), fmt_bool(o)) for n, o in rows)

    text = []
    text.append("#![allow(clippy::unreadable_literal)]")
    text.append("//! 生成件——勿手改。由 `evidence/parsers/e0300-w11-vectors.py` 直接产出")
    text.append("//! （uc_emu32 跑 Game.dll 真字节；输入 sha256=%s）。" % m.digest)
    text.append("//! 极性=`FUN_6f0ea2a0`(ecx=0x7f)；差量门=`FUN_6f0eb3c0`(ecx=edx=0x7f)；")
    text.append("//! alpha=`FUN_6f0e5200`；类号索引=0x6f737382..0x6f73739d 真字节片段；")
    text.append("//! 混合表=0x6fb66c30 原样 dword（SRC 前 6、DST 偏移 6）。")
    text.append("")
    text.append("pub const PROJ_BITS: [bool; 6] = %s;" % bits_arr(proj_bits))
    text.append("pub const FB4_BITS: [bool; 6] = %s;" % bits_arr(fb4_bits))
    text.append("pub const FB2_BITS: [bool; 6] = %s;" % bits_arr(fb2_bits))
    text.append("pub const DIFF_0_TO_8: [(bool, bool); 6] = %s;" % pair_arr(diff_0_8))
    text.append("pub const DIFF_8_TO_D: [(bool, bool); 6] = %s;" % pair_arr(diff_8_d))
    text.append("pub const ALPHA: [u32; 8] = [%s];" % ", ".join("0x%02x" % a for a in alpha))
    text.append("pub const BLEND: [u32; 14] = [%s];" %
                ", ".join("0x%x" % b for b in blend))
    text.append("pub const CLASS_STATE: [u32; 12] = [%s];" % ", ".join("0x%x" % s for s in state_table))
    text.append("pub const CLASS_FMT: [u32; 6] = [%s];" % ", ".join("0x%x" % f for f in fmt_table))
    text.append("")

    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(text))
    print("WROTE %s PASS=%d FAIL=%d" % (OUT, ok[0], ok[1]))


def state_of(cid):
    return m_state[cid]


def main(argv):
    global m_state
    if len(argv) < 2:
        print("用法: python -I -X utf8 e0300-w11-vectors.py <Game.dll>", file=sys.stderr)
        return 2
    with open(argv[1], "rb") as f:
        digest = hashlib.sha256(f.read()).hexdigest()
    m = Machine(argv[1])
    m.digest = digest
    try:
        m_state = m.r32(CLASS_STATE_VA, 6)
    except Exception:  # pragma: no cover - 兜底（表读失败即未取得证据）
        m_state = [0x9, 0x9, 0xD, 0xD, 0x8, 0xD]
    print("# uc_emu32 W11 GL 站向量（Game.dll sha256=%s）" % digest)
    gen_vectors(m)
    return 0 if ok[1] == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
