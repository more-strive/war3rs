#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""e0219d16-ade0-checksum-probe.py v1 (刀16 定谳探针, 2026-11-13)

FUN_6f30ade0 0x1e/0x1f 记录校验和逐字转录 + 0x1f/0x1e 帧载荷/泵批次文法构造向量。
证据源（evidence/raw/，subject.digest=e04d1716…）：
- out-20261113021335-e0219d16-a-ade0bac0-5gi5.json  procedure_pseudo_code 0x6f30ade0
  （LAB_6f30aeb2: rotate3 dword 循环 + 尾字节循环 + 0x7a2d 四字节折叠 + env+0x227c 折叠）
- out-20261113023847-e0219d16-b-b940pump-owgn.json  procedure_assembly 0x6f30b940 /
  0x6f3086a0（记录对象字段 + 泵批次头提取）
- out-20261113024834-e0219d16-c-bac0asm-es1d.json   procedure_assembly 0x6f30bac0
  （0x1e/0x1f 分支: 6f04d420 读 u16 N → 6f83f8e0 分配 → 6f04d5d0 读 N 字节 → b940 装链）
转录自 raw 的伪码/汇编写侧语义，不读外部真档；全部向量为自有构造。
"""

MASK = 0x7A2D


def rotl3_xor_dword(acc, d):
    """dword 步：acc = rotl32(acc ^ d, 3)（伪码 (uVar7^uVar1)<<3 | (uVar7^uVar1)>>0x1d）。"""
    x = (acc ^ d) & 0xFFFFFFFF
    return ((x << 3) | (x >> 0x1D)) & 0xFFFFFFFF


def rotl3_xor_byte(acc, b):
    """尾字节步：伪码 (acc^b)<<3 | acc>>0x1d（高 3 位取 acc 原值）。因 b≤0xff 只触
    位 0..7，(acc^b)>>0x1d == acc>>0x1d 恒成立——该形与 rotl32(acc^b,3) 代数等价
    （向量 D' 钉定），转录取伪码原形。"""
    return (((acc ^ b) << 3) | (acc >> 0x1D)) & 0xFFFFFFFF


def mix_byte(b):
    """0x7a2d 字节折叠：(b * 0x7a2d) ^ b（b 为零扩字节值，u32 算术）。"""
    return ((b * MASK) ^ b) & 0xFFFFFFFF


def time_event_checksum(subcode, payload):
    """FUN_6f30ade0 0x1e/0x1f 记录校验值（local_28）：
    acc=0 → len>>2 个 dword 逐 rotl3_xor_dword → len&3 个尾字节逐 rotl3_xor_byte
    → value = subcode + Σ mix_byte(acc 四字节 b3,b2,b1,b0)。"""
    acc = 0
    n_dword = len(payload) >> 2
    n_tail = len(payload) & 3
    for i in range(n_dword):
        d = int.from_bytes(payload[i * 4:i * 4 + 4], "little")
        acc = rotl3_xor_dword(acc, d)
    for i in range(n_tail):
        acc = rotl3_xor_byte(acc, payload[n_dword * 4 + i])
    b0 = acc & 0xFF
    b1 = (acc >> 8) & 0xFF
    b2 = (acc >> 16) & 0xFF
    b3 = (acc >> 24) & 0xFF
    return (subcode + mix_byte(b3) + mix_byte(b2) + mix_byte(b1) + mix_byte(b0)) & 0xFFFFFFFF


def fold_value_into_running(running, value):
    """param_1!=0 折叠支：running(+0x227c) += Σ mix_byte(value 四字节)。"""
    total = 0
    for s in (0, 8, 16, 24):
        total += mix_byte((value >> s) & 0xFF)
    return (running + total) & 0xFFFFFFFF


# ---- 0x1e/0x1f 帧外层文法（bac0 asm 定谳）：[子码 u8][N u16 LE][N 字节载荷] ----
def parse_frames(block):
    """按 bac0 0x1e/0x1f 文法走帧：仅 0x1e/0x1f 帧有 N/载荷定界（其余子码载荷
    =schema 域不解析，走帧即止）。返回 [(pos, subcode, n, payload)]，截断即止。"""
    out = []
    pos = 0
    while pos < len(block):
        sub = block[pos]
        if sub not in (0x1E, 0x1F):
            break
        if pos + 3 > len(block):
            break
        n = int.from_bytes(block[pos + 1:pos + 3], "little")
        if pos + 3 + n > len(block):
            break
        out.append((pos, sub, n, block[pos + 3:pos + 3 + n]))
        pos += 3 + n
    return out


# ---- 泵批次文法（FUN_6f3086a0 asm 定谳）：[key u8][len u16 LE][len 字节命令流] ----
def parse_batches(payload):
    """泵批次迭代：批次=3+len 字节，命令流首字节=子码（逐 case 体=E-0210 域不解析）。
    截断批次（如真档样本 `6d 00`）返回 None 即止——泵侧=探测退出容忍。"""
    out = []
    pos = 0
    while pos < len(payload):
        if pos + 3 > len(payload):
            break
        key = payload[pos]
        blen = int.from_bytes(payload[pos + 1:pos + 3], "little")
        if pos + 3 + blen > len(payload):
            break
        out.append((key, blen, payload[pos + 3:pos + 3 + blen]))
        pos += 3 + blen
    return out


def main():
    lines = []
    lines.append("e0219d16-ade0-checksum-probe v1")

    # ---- 向量 A：零长载荷 ----
    v = time_event_checksum(0x1F, b"")
    lines.append("A subcode=0x1f payload=<> -> 0x%08x" % v)
    assert v == 0x1F, v

    # ---- 向量 B：真档登记样本形态（e0219 事实② 8B 前段前 2B=`6d 00`）----
    v = time_event_checksum(0x1F, bytes.fromhex("6d00"))
    lines.append("B subcode=0x1f payload=6d 00 -> 0x%08x" % v)
    # 逐手算复核：acc=0x368(=0x6d<<3) -> acc=0x1b40；mix(0x1b)^..+mix(0x40)^..+0x1f
    m1b = ((0x1B * MASK) ^ 0x1B) & 0xFFFFFFFF
    m40 = ((0x40 * MASK) ^ 0x40) & 0xFFFFFFFF
    assert v == (0x1F + m1b + m40) & 0xFFFFFFFF, (v, m1b, m40)
    lines.append("B' 手算复核 mix(0x1b)=0x%x mix(0x40)=0x%x sum=0x%08x" % (m1b, m40, v))

    # ---- 向量 C：4B dword 整块（rotate3 全形）----
    v = time_event_checksum(0x1E, bytes.fromhex("01020304"))
    d = int.from_bytes(bytes.fromhex("01020304"), "little")  # 0x04030201
    x = (d ^ 0) & 0xFFFFFFFF
    acc = ((x << 3) | (x >> 0x1D)) & 0xFFFFFFFF
    expect = (0x1E + mix_byte((acc >> 24) & 0xFF) + mix_byte((acc >> 16) & 0xFF)
              + mix_byte((acc >> 8) & 0xFF) + mix_byte(acc & 0xFF)) & 0xFFFFFFFF
    lines.append("C subcode=0x1e payload=01 02 03 04 acc=0x%08x -> 0x%08x" % (acc, v))
    assert v == expect, (v, expect)

    # ---- 向量 D：4+1 尾字节形（伪码原形 vs 全 rotl 等价性钉定）----
    v = time_event_checksum(0x1E, bytes.fromhex("01020304") + bytes([0x07]))
    # 独立二次转录复核
    x = int.from_bytes(bytes.fromhex("01020304"), "little")
    acc = ((x << 3) | (x >> 0x1D)) & 0xFFFFFFFF
    acc2 = (((acc ^ 0x07) << 3) | (acc >> 0x1D)) & 0xFFFFFFFF
    expect = (0x1E + mix_byte((acc2 >> 24) & 0xFF) + mix_byte((acc2 >> 16) & 0xFF)
              + mix_byte((acc2 >> 8) & 0xFF) + mix_byte(acc2 & 0xFF)) & 0xFFFFFFFF
    lines.append("D subcode=0x1e payload=01 02 03 04 07 acc2=0x%08x -> 0x%08x" % (acc2, v))
    assert v == expect, (v, expect)
    # 伪码原形（高位不异或 b）与完整 rotl(acc^b,3) 恒等（b≤0xff 不触位 29..31）
    full_rotl = (((acc ^ 0x07) << 3) | ((acc ^ 0x07) >> 0x1D)) & 0xFFFFFFFF
    lines.append("D' 尾字节步=0x%08x vs 全rotl(acc^b,3)=0x%08x 相等=%s"
                 % (acc2, full_rotl, acc2 == full_rotl))
    assert acc2 == full_rotl

    # ---- 向量 E：8B 双 dword + 折叠链 ----
    v = time_event_checksum(0x1F, bytes.fromhex("6d0022045b010554"))
    r = fold_value_into_running(0x12345678, v)
    lines.append("E subcode=0x1f payload=6d 00 22 04 5b 01 05 54 -> 0x%08x; "
                 "running 0x12345678+fold -> 0x%08x" % (v, r))

    # ---- 向量 F：帧文法构造块（bac0 定谳 [子码][N][N字节]）----
    frame = bytes([0x1F, 0x02, 0x00, 0x6D, 0x00]) + bytes([0x22, 0x04, 0x5B, 0x01, 0x05, 0x54])
    frames = parse_frames(frame)
    lines.append("F 帧 %s -> %d 条 0x1e/0x1f 帧" % (frame.hex(" "), len(frames)))
    assert len(frames) == 1, frames
    pos, sub, n, pay = frames[0]
    assert (pos, sub, n) == (0, 0x1F, 2) and pay == bytes.fromhex("6d00")
    lines.append("F' 帧0 pos=0 sub=0x1f N=2 payload=6d 00; 余 `%s`=非 0x1e/0x1f 子码域即止"
                 % frame[5:].hex(" "))

    # ---- 向量 G：泵批次构造与截断容忍 ----
    batch_ok = bytes([0x03, 0x04, 0x00, 0x75, 0x02, 0x00, 0x01])  # key=3 len=4 命令流 75 02 00 01
    batches = parse_batches(batch_ok)
    assert len(batches) == 1 and batches[0][0] == 3 and batches[0][1] == 4 \
        and batches[0][2] == bytes.fromhex("75020001"), batches
    lines.append("G 批次 key=0x03 len=4 命令流=75 02 00 01 (3+len=7B 全耗)")
    trunc = bytes.fromhex("6d00")
    assert parse_batches(trunc) == [], "截断批次须为空（泵探测退出容忍）"
    lines.append("G' 截断批次 `6d 00` -> 无完整批次（len 域不足）=泵跳过形态")

    # ---- 向量 H：双帧走查（bac0 0x1f 链续读、0x1e 断链语义的文法面）----
    two = bytes([0x1F, 0x02, 0x00, 0x6D, 0x00, 0x1F, 0x03, 0x00, 0xAA, 0xBB, 0x01,
                 0x1E, 0x00, 0x00, 0xFF, 0xEE])
    frames = parse_frames(two)
    assert [(f[1], f[2]) for f in frames] == [(0x1F, 2), (0x1F, 3), (0x1E, 0)], frames
    lines.append("H 三帧 (0x1f,N=2)(0x1f,N=3)(0x1e,N=0) 逐帧定位: %s"
                 % [(f[0], hex(f[1]), f[2]) for f in frames])

    for ln in lines:
        print(ln)
    print("ALL-ASSERTIONS-PASS")


if __name__ == "__main__":
    main()
