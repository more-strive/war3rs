"""E-0250 增补四落码契约 C3 消费探针：acos 核 FUN_6f052db0 的独立位级模型。

用途：给产品转录 `crates/war3/src/world_runtime/motion_angle.rs::soft_acos` 一个
**独立于 Rust 代码**的 oracle——本脚本只照 asm（B1 入库产物
`evidence/summaries/e0250e-bodies-asm.txt` 的函数体 0x6f052db0..0x6f052f28 与
0x6f052f30..0x6f052f79）与两表逐句写，不参考 Rust 实现；Rust 测试读本脚本的
摘要产物逐位对拍（`motion_angle::tests::acos_matches_independent_model`）。

模型覆盖的指令语义（全部出自 asm 直读）：
- FUN_6f052f30：float→int 向零截断（指数域<0x7f→0；移位量 `0x96−exp`，负则
  `neg; shl`——x86 移位计数对 32 取模）。
- FUN_6f053b90：int32→f32 截断式构造（NLZ 归一、尾数 24 位、指数 `0x9e−nlz`）。
- FUN_6f052b50：前导零数（e0211／e0250／e0257 三档一致登记）。
- 指数域缩放位型式：`and 0x7f800000; neg; sbb eax,eax; and n<<23; sub`。
- FUN_6f0528b0（尾支负数折叠 `sub(dst, a=&π, b=ebx)`）：25 位带符号有效数对阶
  （小方算术右移截断）→带符号和→NLZ 归一→尾数 AND 截尾。本调用点 a=π（指数 1）、
  b=缩放后值（|b|≤0.11）⇒ 结果与 a 同指数，等价于把精确差按 a 的 ulp（2^−22）
  向零截断——模型按此式写，并在下方断言结果指数不变的前提。

用法（python -I，在仓库根）：
    python -I evidence/parsers/probe_e0250f_acos_model.py
产物：`evidence/summaries/e0250f-acos-model.txt`（确定性，双跑同哈希，LF）。
"""
import hashlib
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "evidence" / "summaries" / "e0250e-bodies-asm.txt"
OUT = ROOT / "evidence" / "summaries" / "e0250f-acos-model.txt"

M = 0xFFFFFFFF
PI29 = 0x6487ED51
PI_BITS = 0x40490FDB
FIRST_BRANCH_MAX_ABS = 0x3F7E8000  # = 0.994140625 (509/512)
SWEEP_STRIDE = 8  # 摘要每 8 点收 1 点（16001→2001 行）

sys.stdout.reconfigure(encoding="utf-8")


def load_table(header: str) -> list[int]:
    words: list[int] = []
    inside = False
    for raw in SRC.read_text(encoding="utf-8").splitlines():
        if raw.startswith("==== "):
            inside = raw.startswith(header)
            continue
        if not inside:
            continue
        parts = raw.split(": ", 1)
        if len(parts) != 2:
            continue
        for w in parts[1].split():
            if len(w) != 8:
                break
            try:
                words.append(int(w, 16))
            except ValueError:
                break
    return words


T1 = load_table("==== 常量/表 0x6f954fd0 起 1025 字")
T3 = load_table("==== 常量/表 0x6f955fd8 起 160 字")
assert len(T1) == 1025 and len(T3) == 160, (len(T1), len(T3))


def f32(x: float) -> float:
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x: float) -> int:
    return struct.unpack("<I", struct.pack("<f", f32(x)))[0]


def from_bits(b: int) -> float:
    return struct.unpack("<f", struct.pack("<I", b & M))[0]


def fixed_trunc(fb: int) -> int:
    exp = (fb >> 23) & 0xFF
    if exp < 0x7F:
        return 0
    mant = (fb & 0x7FFFFF) | 0x800000
    if 0x96 - exp >= 0:
        m = mant >> ((0x96 - exp) & 31)
    else:
        m = (mant << ((exp - 0x96) & 31)) & M
    if fb >> 31 & 1:
        m = (-m) & M
    return m - (1 << 32) if m & 0x80000000 else m


def int_to_f32(v: int) -> int:
    if v == 0:
        return 0
    sign = v & 0x80000000
    a = (-v) & M if sign else v & M
    nlz = 32 - a.bit_length()
    shifted = (a >> (8 - nlz)) if nlz < 8 else (a << (nlz - 8))
    return (((0x9E - nlz) << 23) | (shifted & 0x7FFFFF) | sign) & M


def scale_down(fbits: int, n: int) -> int:
    adj = (n << 23) if fbits & 0x7F800000 else 0
    return (fbits - adj) & M


def sub_pi_minus(y_bits: int) -> int:
    """FUN_6f0528b0(dst, a=&π, b=&y)：精确差按 π 的 ulp（2^−22）向零截断。"""
    if y_bits & 0x7F800000 == 0:
        return PI_BITS  # b 指数域零→对侧直取
    y = from_bits(y_bits)
    assert abs(y) < 1.0, "调用点前提：|b|<1 ⇒ 结果与 a 同指数"
    ulp = 2.0**-22
    q = (from_bits(PI_BITS) - y) / ulp  # 双精度下精确
    return bits(math.trunc(q) * ulp)


def soft_acos(x: float) -> int:
    src = bits(x)
    absb = src & 0x7FFFFFFF
    if absb <= FIRST_BRANCH_MAX_ABS:
        n = fixed_trunc((src + 0x0F000000) & M)
        eax = (n + 0x3FFFFFFF) & M
        if eax <= 0x7FFFFFFE:
            ecx = n & M
        else:
            c = ((-1 if eax & 0x80000000 else 0) & M)
            ecx = (((~c) & M) & 0x7FFFFFFE) - 0x3FFFFFFF & M
        idx = (n >> 20) & 0x3FF
        shifted = (ecx << 12) & M
        frac = shifted | (shifted >> 20)
        if not ecx & 0x80000000:
            base = T1[idx]
            slope = (base - T1[idx + 1]) & M
        else:
            # 0x6f955fd0−4·idx ↔ 表内 1024−idx；0x6f955fcc−4·idx ↔ 表内 1023−idx
            base = (PI29 - T1[1024 - idx]) & M
            slope = (T1[1023 - idx] - T1[1024 - idx]) & M
        val = (base - ((slope * frac) >> 32)) & M
        f = int_to_f32(val - (1 << 32) if val & 0x80000000 else val)
        return scale_down(f, 29)
    if absb > 0x3F800000:
        absb = 0x3F800000
    edi = (0x3F800000 - absb) & M
    nlz = 32 - edi.bit_length() if edi else 32
    edi2 = 0 if nlz >= 0x20 else ((~edi & M) << nlz) & M
    ecx = (((nlz << 3) - 0x78) & M | (edi2 >> 28)) & M
    fine = (edi2 << 4) & M
    base = T3[ecx]
    slope = (base - T3[ecx + 1]) & M
    val = (base - ((slope * fine) >> 32)) & M
    f = int_to_f32(val - (1 << 32) if val & 0x80000000 else val)
    scaled = scale_down(f, 34)
    return sub_pi_minus(scaled) if src & 0x80000000 else scaled


def first_branch(x: float) -> bool:
    return bits(x) & 0x7FFFFFFF <= FIRST_BRANCH_MAX_ABS


def main() -> int:
    assert T1[0] == 0x3243F6A8 and T1[1024] == 0x00100000 and T3[0] == 0x7FFFFFFF
    # 格点锚：x=k/1024 ⇒ n=k·2^20、frac=0 ⇒ 值=int_to_f32(T1[k])·2^−29；负数
    # 走镜像表（0x6f955fd0−4·idx=T1[k]）：int_to_f32(π·2^29−T1[k])·2^−29
    for k in range(0, 1017):
        x = k / 1024.0
        assert soft_acos(x) == scale_down(int_to_f32(T1[k]), 29), ("grid", k)
        if k:
            want_n = scale_down(int_to_f32((PI29 - T1[k]) & M), 29)
            got_n = soft_acos(-x)
            assert got_n == want_n, ("grid-neg", k, hex(got_n), hex(want_n))

    sweep: list[tuple[int, int]] = []
    stats = {"first": (0.0, 0.0), "tail": (0.0, 0)}

    def note(x: float, r: int) -> None:
        v = from_bits(r)
        err = abs(v - math.acos(from_bits(bits(x))))
        branch = "first" if first_branch(x) else "tail"
        if err > stats[branch][0]:
            stats[branch] = (err, x if branch == "first" else bits(x) & 0x7FFFFFFF)

    for i in range(-4000, 4001):
        x = i / 4000.0
        r = soft_acos(x)
        sweep.append((bits(x), r))
        note(x, r)
    for k in range(1, 4001):
        d = max(1, (k * 0x17FFF) // 4000)
        for sign in (1.0, -1.0):
            x = sign * from_bits(0x3F800000 - d)
            r = soft_acos(x)
            sweep.append((bits(x), r))
            note(x, r)
    # 全程单调（含两支衔接处）：样本按 x 升序复验
    vals = sorted((from_bits(a), from_bits(b)) for a, b in sweep)
    for (x0, v0), (x1, v1) in zip(vals, vals[1:]):
        assert v1 <= v0, ("monotonic-sorted", x0, x1)

    anchors = [
        ("acos(0)", soft_acos(0.0)),
        ("acos(1)", soft_acos(1.0)),
        ("acos(-1)", soft_acos(-1.0)),
        ("acos(1-2^-24)", soft_acos(from_bits(0x3F7FFFFF))),
        ("acos(-(1-2^-24))", soft_acos(-from_bits(0x3F7FFFFF))),
        ("acos(509/512)", soft_acos(509.0 / 512.0)),
        ("acos(-(509/512))", soft_acos(-509.0 / 512.0)),
    ]
    lines = [
        "E-0250 增补四 C3：acos 核 FUN_6f052db0 独立位级模型（B2 写码窗消费探针，2026-11-26）",
        f"source: evidence/summaries/e0250e-bodies-asm.txt sha256={hashlib.sha256(SRC.read_bytes()).hexdigest()}",
        "bodies: 0x6f052db0..0x6f052f28 (acos core) + 0x6f052f30..0x6f052f79 (float->int) + FUN_6f053b90 + FUN_6f0528b0",
        f"T1: 0x6f954fd0 1025 words first={T1[0]:#010x} last={T1[1024]:#010x}",
        f"T3: 0x6f955fd8 160 words archived; addressable idx 0..137 (nlz in [15,32])",
        f"first-branch domain: |x| bits <= {FIRST_BRANCH_MAX_ABS:#010x} (=0.994140625, 509/512)",
        f"grid exact: k=0..1016 x=k/1024 -> int_to_f32(T1[k])*2^-29; negative -> mirror table int_to_f32(pi*2^29-T1[k])*2^-29",
        f"monotonic: ok over {len(sweep)} samples (sorted by x)",
        f"first_max_err={stats['first'][0]:.6e} at x={stats['first'][1]:.6f} (vs IEEE acos)",
        f"tail_max_err={stats['tail'][0]:.6e} at |x| bits={stats['tail'][1]:#010x} (vs IEEE acos)",
    ]
    lines += [f"anchor {name} = {v:#010x}" for name, v in anchors]
    kept = sweep[::SWEEP_STRIDE]
    lines.append(f"sweep: {len(kept)} of {len(sweep)} samples (every {SWEEP_STRIDE}th); format: <x f32 bits hex> <acos result f32 bits hex>")
    lines += [f"{a:08x} {b:08x}" for a, b in kept]
    text = "\n".join(lines) + "\n"
    OUT.write_bytes(text.encode("utf-8"))
    print(f"first_max_err={stats['first'][0]:.6e} at x={stats['first'][1]:.6f}")
    print(f"tail_max_err={stats['tail'][0]:.6e} at |x| bits={stats['tail'][1]:#010x}")
    print(f"anchors: " + " ".join(f"{name}={v:#010x}" for name, v in anchors))
    print(f"wrote {OUT} ({len(kept)} sweep lines) sha256={hashlib.sha256(text.encode('utf-8')).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
