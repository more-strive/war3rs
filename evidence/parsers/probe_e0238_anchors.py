#!/usr/bin/env python3
"""E-0238 消费刀锚点直读：进度值生产链的字节锚（零桥，纯 PE 文件字节）。

用途：为 `crates/war3/tests/loadprogress_e0238.rs` 提供**不靠记忆**的断言字节。
四件事，全部以 Game.dll 文件字节为准：

  A. 八个体/站的原始字节 dump（hex + 小端 u32/f32 双解码），供测试逐字节钉死；
  B. 体内指令签名解算：`E8 rel32` CALL 目标、SSE 绝对址访存（MOVSS/ADDSS/COMISS
     的 mod=00 rm=101 形式，含 F3 前缀）、`C7 04 24 imm32` 浮点立即数；
  C. 时间片站点形状扫描 `51 c7 04 24 <imm32> e8 rel32→FUN_6f2b3590`，核对站数；
  D. 四个目标函数的 CALL 站全集（.text 内 E8 扫描），用于钉「谁调谁、几站」。

零桥纪律：复用 `parse_e0033_imports.Pe`，不改共用文件；输出确定性（无时间戳、
无绝对路径、双跑同哈希）→ `evidence/summaries/e0238-anchors.txt`。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0238-anchors.txt"

EXPECT_SHA256 = ("e04d1716603c075eb0c8e1e21cf1093a"
                 "664adc5249efab396bfa08d7b09d0c3a")
IMAGE_BASE = 0x6F000000

# 锚点表：(标签, VA, 长度)
ANCHORS = [
    ("callback-body", 0x6F2AEC90, 40),
    ("tween-body", 0x6F2C1360, 128),
    ("gate-body", 0x6F2B3590, 32),
    ("pump-body", 0x6F2B4FD0, 176),
    ("pump-tail", 0x6F2B5050, 40),
    ("state-set-head", 0x6F2E72B0, 32),
    ("state-set-scale", 0x6F2E7340, 48),
    ("tick-body", 0x6F2B5054, 32),
    ("station-1", 0x6F1C5BED, 24),
    ("slot55-head", 0x6F2BD430, 32),
]

# 时间片站点形状：PUSH ECX; MOV dword [ESP], imm32; CALL rel32(→FUN_6f2b3590)
STATION_SIG = bytes.fromhex("51c70424")
CALLBACK_VA = 0x6F2B3590

# SSE 双字节 opcode（0F XX）名表：仅取本链出现的算术/比较/搬移。
SSE_OPS = {
    0x10: "MOVSS",
    0x11: "MOVSS",
    0x2E: "UCOMISS",
    0x2F: "COMISS",
    0x58: "ADDSS",
    0x59: "MULSS",
    0x5C: "SUBSS",
    0x5D: "MINSS",
    0x5E: "DIVSS",
}
# 0x11 为「寄存器→内存」方向（存），其余为读。
SSE_STORE = {0x11}


def f32(b, off):
    return struct.unpack("<f", b[off:off + 4])[0]


def dump_block(pe, label, va, length):
    raw = pe.data[pe.off(va - IMAGE_BASE):][:length]
    lines = [f"[{label}] VA={va:#010x} len={length}"]
    lines.append("  hex: " + raw.hex())
    for off in range(0, min(length, 64) - 3, 4):
        word = struct.unpack("<I", raw[off:off + 4])[0]
        lines.append(f"  +{off:02x}: {raw[off:off+4].hex()}  u32={word:#010x}"
                     f"  f32={f32(raw, off)!r}")
    return lines, raw


def deref_f32(pe, abs_va):
    """绝对址处 4 字节内容的小端 f32（常量钉值用）；不可读返回 None。"""
    try:
        off = pe.off(abs_va - IMAGE_BASE)
    except ValueError:
        return None
    return struct.unpack("<f", pe.data[off:off + 4])[0]


def scan_body(va, raw, out, pe=None):
    """体内签名解算（只认绝对址形式，避免寄存器间接的误报）。"""
    n = len(raw)
    for off in range(n - 8):
        b = raw[off]
        if b == 0xE8:
            rel = struct.unpack("<i", raw[off + 1:off + 5])[0]
            out.append(f"  +{off:#04x} {va + off:#010x}: CALL {va + off + 5 + rel:#010x}")
            continue
        if raw[off:off + 3] == b"\xc7\x04\x24":
            imm = struct.unpack("<I", raw[off + 3:off + 7])[0]
            out.append(f"  +{off:#04x} {va + off:#010x}: MOV [ESP],{imm:#010x}"
                       f" = {f32(raw, off + 3)!r}")
            continue
        # SSE：可选 F3 前缀 + 0F XX + modrm(mod=00,rm=101 → disp32)
        k = off
        prefixed = False
        if b == 0xF3 and off + 2 < n and raw[off + 1] == 0x0F:
            k = off + 1
            prefixed = True
        if raw[k] == 0x0F and raw[k + 1] in SSE_OPS and (raw[k + 2] & 0xC7) == 0x05:
            absv = struct.unpack("<I", raw[k + 3:k + 7])[0]
            name = SSE_OPS[raw[k + 1]]
            kind = "store" if raw[k + 1] in SSE_STORE else "load"
            tag = "f3 " if prefixed else ""
            val = deref_f32(pe, absv) if pe else None
            out.append(f"  +{off:#04x} {va + off:#010x}: {tag}{name} {kind} [{absv:#010x}]"
                       f" 内容={val!r}")


def scan_stations(pe):
    text_rva, text_raw, text_len = pe.text_span()
    text = pe.data[text_raw:text_raw + text_len]
    hits = []
    for i in range(len(text) - 12):
        if text[i:i + 4] != STATION_SIG or text[i + 8] != 0xE8:
            continue
        rel = struct.unpack("<i", text[i + 9:i + 13])[0]
        site_va = IMAGE_BASE + text_rva + i
        if site_va + 13 + rel == CALLBACK_VA:
            hits.append((site_va, struct.unpack("<I", text[i + 4:i + 8])[0]))
    return hits


def scan_callers(pe, target_va):
    """.text 内所有 E8 rel32 指向 target_va 的站点 VA（升序）。"""
    text_rva, text_raw, text_len = pe.text_span()
    text = pe.data[text_raw:text_raw + text_len]
    sites = []
    for i in range(len(text) - 5):
        if text[i] != 0xE8:
            continue
        rel = struct.unpack("<i", text[i + 1:i + 5])[0]
        site_va = IMAGE_BASE + text_rva + i
        if site_va + 5 + rel == target_va:
            sites.append(site_va)
    return sites


def scan_jmps(pe, target_va):
    """".text 内 E9 rel32 跳到 target_va 的站点（thunk 尾跳）。"""
    text_rva, text_raw, text_len = pe.text_span()
    text = pe.data[text_raw:text_raw + text_len]
    sites = []
    for i in range(len(text) - 5):
        if text[i] != 0xE9:
            continue
        rel = struct.unpack("<i", text[i + 1:i + 5])[0]
        site_va = IMAGE_BASE + text_rva + i
        if site_va + 5 + rel == target_va:
            sites.append(site_va)
    return sites


def scan_abs_refs(pe, va):
    """全文件内 `va` 的小端 4 字节出现位置（RVA + 所在节名），用于虚表槽定位。"""
    needle = struct.pack("<I", va)
    refs = []
    start = 0
    data = pe.data
    while True:
        pos = data.find(needle, start)
        if pos < 0:
            break
        rva = pos
        sec = "?"
        for name, vaddr, span, raddr, rsize in pe.sections:
            if raddr <= pos < raddr + rsize:
                rva = vaddr + (pos - raddr)
                sec = name
                break
        refs.append((sec, rva, pos))
        start = pos + 1
    return refs


def main():
    data = DLL.read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    if sha != EXPECT_SHA256:
        raise SystemExit(f"subject sha256 mismatch: {sha}")

    pe = Pe(DLL)
    out = [
        "E-0238 进度值生产链字节锚（零桥直读）",
        f"subject Game.dll sha256={sha}",
        "",
        "== A. 体与站字节 dump ==",
    ]

    bodies = {}
    for label, va, length in ANCHORS:
        lines, raw = dump_block(pe, label, va, length)
        bodies[label] = (va, raw)
        out.extend(lines)
        out.append("")

    out.append("== B. 体内指令签名解算 ==")
    for label, _, _ in ANCHORS:
        va, raw = bodies[label]
        out.append(f"[{label}] VA={va:#010x}")
        scan_body(va, raw, out, pe)
        out.append("")

    out.append("== C. 时间片站点扫描（PUSH ECX; MOV [ESP],imm32; CALL →FUN_6f2b3590）==")
    hits = scan_stations(pe)
    out.append(f"  命中站数 = {len(hits)}")
    counts = {}
    for _, imm in hits:
        counts[imm] = counts.get(imm, 0) + 1
    for imm in sorted(counts):
        out.append(f"  imm={imm:#010x} f32={f32(struct.pack('<I', imm), 0)!r}"
                   f" × {counts[imm]}")
    for site, imm in hits:
        out.append(f"  {site:#010x} imm={imm:#010x} f32={f32(struct.pack('<I', imm), 0)!r}")
    out.append("")

    out.append("== D. 目标函数 CALL 站全集（.text 内 E8 扫描）==")
    for target, name in (
        (0x6F2C1360, "tween-body"),
        (0x6F2B4FD0, "pump-body"),
        (0x6F2B3590, "gate-body"),
        (0x6F2E72B0, "state-set"),
        (0x6F2B5054, "tick-body"),
        (0x6F2BD430, "slot55"),
        (0x6F18ED70, "bar-register"),
        (0x6F186590, "bar-query"),
    ):
        sites = scan_callers(pe, target)
        out.append(f"  →{target:#010x} ({name}) 命中 {len(sites)} 站")
        for site in sites:
            out.append(f"    {site:#010x}")
    out.append("")

    out.append("== E. 间接到达面（E9 尾跳 / 绝对指针引用）==")
    for target, name in ((0x6F2B5054, "tick-body"), (0x6F2BD430, "slot55")):
        jmps = scan_jmps(pe, target)
        out.append(f"  →{target:#010x} ({name}): E9 尾跳 {len(jmps)} 站")
        for site in jmps:
            out.append(f"    jmp {site:#010x}")
        refs = scan_abs_refs(pe, target)
        out.append(f"  →{target:#010x} ({name}): 绝对指针引用 {len(refs)} 处")
        for sec, rva, _ in refs:
            out.append(f"    {sec} rva={rva:#010x}")
    out.append("")

    text = "\n".join(out) + "\n"
    OUT.write_bytes(text.encode("utf-8"))  # 显式字节写：文件哈希 == 打印哈希
    print(f"{OUT.name} {len(text)} B  stations={len(hits)}")
    print(hashlib.sha256(text.encode()).hexdigest())


if __name__ == "__main__":
    main()
