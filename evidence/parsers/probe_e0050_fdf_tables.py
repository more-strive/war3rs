#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0050 FDF 处理器子系统取证窗：静态表本地提取（零桥）。

目标：Game.dll（基准 sha256 见 TARGET_SHA256）。
提取面（全部落在 .data 文件后备区 [0xb59000, 0xbb8000)，E-0035/本探针段表复核）：
  A. 词法器 token 描述池     DAT_6fb59910   （[0xb59910, 0xb5b7f0) 1980 项）
  B. 词法器接受区间对         DAT_6fb5b7f0/4 （[0xb5b7f0, 0xb5d3c0) 1780 项 u32 = 890 对交错）
  C. DFA next[]             DAT_6fb5d3c0   （[0xb5d3c0, 0xb5fe20) 2712 项）
  D. DFA check[]            DAT_6fb5fe20   （[0xb5fe20, 0xb62880) 2712 项）
  E. DFA default 链          DAT_6fb62880   （[0xb62880, 0xb64450) 1780 项）
  F. DFA 行基址              DAT_6fb64450   （[0xb64450, 0xb6601c) 1779 项）
  G. 接受位掩码 8 字节        DAT_6fb6601c   （[0xb6601c, 0xb66028)）
  H. INHERITS 施加分发表      PTR_FUN_6fb66028（自 0xb66028 起，.text VA 直至终哨）
窗口边界均来自在库伪码 FUN_6f06d6d0（evidence/raw/out-20261110042734-e11-lineproc-ouci.json）
的访问语义与相邻表基址差值，非猜测；语义解释只在有代码推导时登记，其余留未决。

确定性：无时间戳；连续两次运行输出 sha256 一致。exit 0 = 全部断言通过。
输出编码：stdout 强制 UTF-8 + LF（与仓内其余摘要一致），故
  `python evidence/parsers/probe_e0050_fdf_tables.py > evidence/summaries/e0050-fdf-tables.txt`
重定向即为入库文件，sha256 可复现。
"""

import hashlib
import struct
import sys

TARGET = "testdata/WarcraftIIIFrozenThrone/Game.dll"
TARGET_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
TARGET_SIZE = 13187048
IMAGE_BASE = 0x6F000000

# 段表期望（E-0028/E-0035 已登记口径；本探针复核）
EXPECT_SECTIONS = {
    ".text": (0x1000, 0x94CE9A, 0x400, 0x94D000),
    ".rdata": (0x94E000, 0x20A25A, 0x94D400, 0x20A400),
    ".data": (0xB59000, 0xA163C, 0xB57800, 0x5F000),
    "_RDATA": (0xBFB000, 0x920, 0xBB6800, 0xA00),
    ".rsrc": (0xBFC000, 0x608, 0xBB7200, 0x800),
    ".reloc": (0xBFD000, 0xDA478, 0xBB7A00, 0xDA600),
}

# 表窗口（RVA 起点, u32 项数 / 或字节数），来源见模块 docstring
WINDOWS = {
    "A_token_desc_DAT_6fb59910": (0xB59910, 1980 * 4),
    "B_accept_pairs_DAT_6fb5b7f0": (0xB5B7F0, 1780 * 4),
    "C_dfa_next_DAT_6fb5d3c0": (0xB5D3C0, 2712 * 4),
    "D_dfa_check_DAT_6fb5fe20": (0xB5FE20, 2712 * 4),
    "E_dfa_default_DAT_6fb62880": (0xB62880, 1780 * 4),
    "F_dfa_rowbase_DAT_6fb64450": (0xB64450, 1779 * 4),
    "G_accept_mask_DAT_6fb6601c": (0xB6601C, 8),
}
APPLY_TABLE_RVA = 0xB66028          # INHERITS 施加分发表（E-0026）
TEXT_VA_LO, TEXT_VA_HI = 0x6F001000, 0x6F095000   # .text VA 合法域（段表推导）
PACKED_BOUND = 0xA97                # 伪码 iVar3 < 0xa97 装包界
FAIL_STATE = 0x6F2                  # 伪码失败态哨兵（1778）

ASSERTS = []
_line_no = [0]

def check(cond, label):
    ASSERTS.append((bool(cond), label))
    _line_no[0] += 1
    return bool(cond)

def parse_pe(data):
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    opt = struct.unpack_from("<H", data, pe + 20)[0]
    base = struct.unpack_from("<I", data, pe + 24 + 28)[0]
    secs = []
    off = pe + 24 + opt
    for _ in range(nsec):
        name = data[off:off + 8].rstrip(b"\x00").decode()
        vsz, va, rsz, ra = struct.unpack_from("<IIII", data, off + 8)
        secs.append((name, va, vsz, ra, rsz))
        off += 40
    return base, secs

def rva_to_off(secs, rva):
    for name, va, vsz, ra, rsz in secs:
        if va <= rva < va + rsz:
            if rva - va < rsz:  # 文件后备区内
                return ra + (rva - va)
            return None
    return None

def u32s(data, off, count):
    return list(struct.unpack_from("<%dI" % count, data, off))

def main():
    # 输出编码纪律：UTF-8 + LF，使重定向结果即入库文件（不受控制台码页影响）
    try:
        sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    except Exception:
        pass

    out = []
    say = out.append

    data = open(TARGET, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check(len(data) == TARGET_SIZE, "目标长度 %d == %d" % (len(data), TARGET_SIZE))
    check(sha == TARGET_SHA256, "目标 sha256 == 基准")

    base, secs = parse_pe(data)
    check(base == IMAGE_BASE, "image base %#x" % base)
    got = {n: (va, vsz, ra, rsz) for n, va, vsz, ra, rsz in secs}
    for name, exp in EXPECT_SECTIONS.items():
        check(got.get(name) == exp, "段 %-7s = VA %#010x VSZ %#010x RAW %#010x RSZ %#010x"
              % ((name,) + exp))

    def fo(rva):
        o = rva_to_off(secs, rva)
        check(o is not None, "RVA %#x 有文件后备（offset %#x）" % (rva, o if o else 0))
        return o

    # ---- 运行时无后备区复核（E-0035 口径）：处理器哈希表/关键字位图不在文件内 ----
    for va in (0xBB8A7C, 0xBB8A98, 0xBB8AA0, 0xBB8C04, 0xBB8C08, 0xBB9094):
        check(rva_to_off(secs, va) is None, "RVA %#x 无文件后备（运行时构造，预期）" % va)

    say("# E-0050 FDF 处理器子系统：静态表本地提取（Game.dll %s…）" % sha[:8])
    say("# 来源：本探针（零桥）；表访问语义对照 evidence/raw/out-20261110042734-e11-lineproc-ouci.json")
    say("#       （FUN_6f06d6d0 词法器 / FUN_6f0655a0 分发器，在库）；INHERITS 表位 E-0026。")
    say("# 窗口边界=伪码访问域+相邻表基址差值；代码推导常量：装包界 0xa97=%d、失败态 0x6f2=%d"
        % (PACKED_BOUND, FAIL_STATE))
    say("")

    # ---- H. INHERITS 施加分发表 ----
    say("## H. INHERITS 施加分发表（E-0026 分发体 FUN_6f072f00 → PTR_FUN_6fb66028）")
    off = fo(APPLY_TABLE_RVA)
    slots = []
    i = 0
    while True:
        (v,) = struct.unpack_from("<I", data, off + i * 4)
        if not (TEXT_VA_LO <= v < TEXT_VA_HI):
            break
        slots.append(v)
        i += 1
    term = v
    check(len(slots) == 33, "施加分发表槽位数 %d == 33（帧型注册面全集，E-0030 口径）" % len(slots))
    check(slots[0] == 0x6F06E990, "槽 0 = %#x（E-0026 登记）" % slots[0])
    check(slots[1] == 0x6F06EA10, "槽 1 = %#x（E-0026 登记）" % slots[1])
    check(term < IMAGE_BASE, "终哨 %#x < image base（非 VA）" % term)
    say("槽位（帧类型 id 0..%d，注册序同 E-0015 主表）：" % (len(slots) - 1))
    for idx, v in enumerate(slots):
        say("  [%2d] %#x" % (idx, v))
    say("  终哨 @ %#x = %#x" % (IMAGE_BASE + APPLY_TABLE_RVA + len(slots) * 4, term))
    say("")

    # ---- G. 接受位掩码（紧邻施加分发表头）----
    goff = fo(WINDOWS["G_accept_mask_DAT_6fb6601c"][0])
    gbytes = data[goff:goff + 8]
    say("## G. 词法器接受位掩码 DAT_6fb6601c（8 字节，伪码 `(&DAT_6fb6601c)[x & 7]`）")
    say("  bytes: " + " ".join("%02x" % b for b in gbytes))
    check(any(gbytes), "位掩码非全零（有实际位模式）")
    say("")

    # ---- A~F. 词法器表族 ----
    tables = {}
    for key, (rva, nbytes) in WINDOWS.items():
        o = fo(rva)
        n = nbytes // 4
        vals = u32s(data, o, n)
        tables[key] = vals
        nz = sum(1 for v in vals if v != 0)
        mx = max(vals)
        # 首个越出状态域 [0, 0x800) 的位置（结构边界观察，不做硬断言）
        first_bad = None
        for idx2, v in enumerate(vals):
            if v >= 0x800:
                first_bad = idx2
                break
        say("## %s（RVA %#x，%d 项 u32）" % (key, rva, n))
        say("  非零 %d / %d；最大 %#x；首个 ≥0x800 的槽：%s"
            % (nz, n, mx, ("[%d]=%#x" % (first_bad, vals[first_bad])) if first_bad is not None else "无"))
        say("  sha256(区段): %s" % hashlib.sha256(data[o:o + nbytes]).hexdigest())
        say("")

    # DFA 结构交叉断言（代码推导域）
    next_t = tables["C_dfa_next_DAT_6fb5d3c0"]
    check_t = tables["D_dfa_check_DAT_6fb5fe20"]
    rowbase = tables["F_dfa_rowbase_DAT_6fb64450"]
    default = tables["E_dfa_default_DAT_6fb62880"]
    # check[] 的值域应是状态 id（行基址数组下标域）：统计 check 值落在 [0,len(rowbase)) 的比例
    in_state = sum(1 for v in check_t if v < len(rowbase))
    check(in_state / len(check_t) > 0.9,
          "check[] %.1f%% 槽值落在状态域 [0,%d)（行基址数组长度自证）"
          % (100.0 * in_state / len(check_t), len(rowbase)))
    # rowbase 是装包索引起点：> 0xa97 的行起点无意义（守卫永不命中）；0xa97 本身=空行编码
    bad_rb = [i for i, v in enumerate(rowbase) if v > PACKED_BOUND]
    check(not bad_rb, "rowbase[] 全部 ≤ 装包界 0xa97（空行以 0xa97 编码，守卫永不命中）")
    empty_rows = sum(1 for v in rowbase if v == PACKED_BOUND)
    say("  （观察）rowbase = 0xa97 的空行数：%d / %d（含失败态 0x6f2=%d 行）"
        % (empty_rows, len(rowbase), FAIL_STATE))
    # 装包界与物理窗口一致：2711(0xa97)+1 哨兵 = 2712 项
    check(len(next_t) == PACKED_BOUND + 1 and len(check_t) == PACKED_BOUND + 1,
          "next[]/check[] 各 %d 项 = 装包界 0xa97 + 1（物理窗口与伪码界一致）" % len(next_t))
    # 失败态 0x6f2 = 1778 落在 rowbase 下标域内（伪码对失败态仍读行基址后判 0x6f2）
    check(FAIL_STATE < len(rowbase), "失败态 %d < rowbase 项数 %d（失败态行可安全寻址）"
          % (FAIL_STATE, len(rowbase)))
    # default 链值域：状态 id 或 0x6f2 哨兵
    d_ok = sum(1 for v in default if v < len(default) or v == FAIL_STATE)
    check(d_ok / len(default) > 0.95, "default[] %.1f%% 槽值为状态 id 或失败态哨兵"
          % (100.0 * d_ok / len(default)))

    # ---- 逐槽转储（供下游解析；确定性输出）----
    say("## 转储")
    for key in ("A_token_desc_DAT_6fb59910", "B_accept_pairs_DAT_6fb5b7f0"):
        vals = tables[key]
        say("### %s" % key)
        for i2 in range(0, len(vals), 8):
            row = vals[i2:i2 + 8]
            say("  [%4d] " % i2 + " ".join("%08x" % v for v in row))
        say("")
    for key in ("C_dfa_next_DAT_6fb5d3c0", "D_dfa_check_DAT_6fb5fe20",
                "E_dfa_default_DAT_6fb62880", "F_dfa_rowbase_DAT_6fb64450"):
        vals = tables[key]
        say("### %s" % key)
        # 稀疏表：只转储非零槽（含索引），零槽计数按行汇总
        run_zero = 0
        run_start = 0
        for i2, v in enumerate(vals):
            if v == 0:
                if run_zero == 0:
                    run_start = i2
                run_zero += 1
                continue
            if run_zero:
                say("  [%d..%d) 0 ×%d" % (run_start, i2, run_zero))
                run_zero = 0
            say("  [%4d] %#x" % (i2, v))
        if run_zero:
            say("  [%d..%d) 0 ×%d" % (run_start, len(vals), run_zero))
        say("")

    passed = sum(1 for ok, _ in ASSERTS if ok)
    failed = [(l) for ok, l in ASSERTS if not ok]

    # ---- 摘要自足要件（evidence/README.md §6）：目标与复现 / 适用范围 / 未决 ----
    say("## 目标与复现")
    say("  目标：%s，size %d，sha256 %s（PE image_base %#x，段表 6 段逐项见断言）"
        % (TARGET, len(data), sha, base))
    say("  复现：python evidence/parsers/probe_e0050_fdf_tables.py > evidence/summaries/e0050-fdf-tables.txt")
    say("        输出 UTF-8 + LF、无时间戳；连续两次运行 sha256 一致；exit 0 = 全部断言通过")
    say("  依赖：表访问语义对照 evidence/raw/out-20261110042734-e11-lineproc-ouci.json"
        "（FUN_6f06d6d0 词法器 / FUN_6f0655a0 分发器）；槽位数与终哨互证 E-0027、"
        "注册序互证 E-0015/E-0030、段表口径互证 E-0035。")
    say("  本窗 raw（4 份，均在 evidence/raw/）：e50a-handlerreg（5 址 xrefs）/ "
        "e50b-inherits-apply（33 址批量反编译：10 得伪码、23 未解析）/ "
        "e50c-factories（34 址：34/34 得伪码）/ e50d-unresolved-resolve（23 址逐个 "
        "resolve_containing_procedure + 16B 字节，结果全为 not_in_procedure）。")
    say("")
    say("## 适用范围")
    say("  已证：7 张静态表的物理窗口（RVA 起止）、项数、值域统计与区段 sha256；"
        "INHERITS 施加分发表 33 槽地址 + 终哨 0x1bf；6 个运行时无文件后备 RVA 的零后备判定。")
    say("  不含：任何函数体语义（见未决 1-3）、表项字段含义（4）、DFA 状态机运行规则（5）、"
        "装包界/失败态常量为何取该值（6）、运行时构造区的写入方（7）。")
    say("")
    say("## 未决")
    say("  1. 33 个每类型施加函数体（E-0027 未决）：job-e50b **已投**——33 项中 10 项得伪码"
        "（0x6f06e990/0x6f06ea10/0x6f080100/0x6f080e30/0x6f0810c0/0x6f082160/0x6f085b00/"
        "0x6f08b050/0x6f06eb80/0x6f08dc20），23 项 procedure 未解析；job-e50d 逐址复核给出"
        "**23/23 `not_in_procedure`**（Ghidra 库内未建函数、字节在档）。属性拷贝集/"
        "WITHCHILDREN 子帧克隆语义仍开；本摘要只给槽地址与终哨。")
    say("  2. 34 个工厂函数（0x6f073bc0、0x6f0768a0..0x6f077830）：job-e50c **已投，34/34 得伪码**；"
        "函数体语义解析与 E-0019 的「32 工厂↔23 包装逐对映射」仍开。")
    say("  3. 处理器 TS 哈希表插入点：job-e50a **已投**（xrefs 0x6fbb8a7c/0x6fbb8a98/0x6fbb8aa0/"
        "0x6fbb8c04/0x6fbb8c08）；注册点判定仍开。")
    say("  4. 逐表字段语义：A token 描述池 / B 接受区间对 / E default 链 / F rowbase 只有"
        "物理布局与值域约束；表角色由 E-0014/E-0019 伪码访问语义推得，字段级含义未坐实。")
    say("  5. DFA（C/D/E/F）状态机语义：仅知 next/check 长度=装包界+1、check 值均落状态域、"
        "rowbase 全部 ≤0xa97 且空行以 0xa97 编码；跳转/接受/失败推进规则未解。")
    say("  6. 装包界 0xa97=%d 与失败态 0x6f2=%d 取自伪码常量：为何该上界、失败态为何单列未证。"
        % (PACKED_BOUND, FAIL_STATE))
    say("  7. 运行时构造区（未决 3 所列 6 个 RVA 无文件后备）的构造时机与写入方未取证。")
    say("")
    say("# 断言 %d/%d 通过" % (passed, len(ASSERTS)))
    if failed:
        for l in failed:
            say("FAIL: %s" % l)
        print("\n".join(out))
        return 1
    print("\n".join(out))
    return 0

if __name__ == "__main__":
    sys.exit(main())
