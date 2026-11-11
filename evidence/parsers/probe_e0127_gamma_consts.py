#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0127 gamma 换算常量本地字节复核（零桥，纯读档）。

背景：e0032 raw 反编译文本把 case 5 (gamma) 的换算式写作
`(100-v)/100.0 + 0.2`，而 e0106-gamma-chain.txt 的汇编转录取
`divss [0x6f9517b8] (÷100.0f)` + `addss [0x6f9517bc] (+0.0f)`。
两处证据矛盾，本脚本直读 Game.dll .rdata 字节定案：

- VA 0x6f9517b8 (f32) = 100.0  → 除数
- VA 0x6f9517bc (f32) = 0.0    → 加法项（+0.2 为反编译器伪影）
- VA 0x6f9517c0 (f64) = 0.0    → 无符号→double 修正（v ≥ 0 加 0）

RVA→文件偏移按 .rdata 节表换算（delta 0xc00，与 E-0009 记载一致）：
.rdata RVA 0x94e000 / 文件偏移 0x94d400。

用法：python -I probe_e0127_gamma_consts.py <Game.dll 路径>
退出码非 0 = 字节与结论不符。
"""
import struct
import sys

IMAGE_BASE = 0x6F000000
RDATA_RVA = 0x94E000
RDATA_OFF = 0x94D400


def rva_to_off(rva: int) -> int:
    delta = RDATA_RVA - RDATA_OFF  # 0xc00
    return rva - delta


def read_at(data: bytes, va: int, size: int) -> bytes:
    off = rva_to_off(va - IMAGE_BASE)
    return data[off : off + size]


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    data = open(sys.argv[1], "rb").read()

    div_f32 = struct.unpack("<f", read_at(data, 0x6F9517B8, 4))[0]
    add_f32 = struct.unpack("<f", read_at(data, 0x6F9517BC, 4))[0]
    corr_f64 = struct.unpack("<d", read_at(data, 0x6F9517C0, 8))[0]

    print(f"0x6f9517b8 f32 = {div_f32!r}")
    print(f"0x6f9517bc f32 = {add_f32!r}")
    print(f"0x6f9517c0 f64 = {corr_f64!r}")

    ok = div_f32 == 100.0 and add_f32 == 0.0 and corr_f64 == 0.0
    print("结论：gamma = (100 - v) / 100.0f（+0.0），e0032 raw 文本 '+0.2' 为反编译器伪影"
          if ok else "结论：字节与预期不符，勘误不成立")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
