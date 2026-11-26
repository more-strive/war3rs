#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44d-static-pins-probe.py v1 — 世界渲染 w44④ 消费窗零桥静态钉值探针。

目的：cliff/水面带装载链、装配体与 MDX 文件体对账所依赖的 Game.dll 静态数据
逐字节钉值（不触 REA、不启动、零写入目标），供 Rust 测试锚 transcription。

身份：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
     （开工核对 testdata 基准；不符即 MISMATCH 如实登记）。
确定性：纯静态读、固定序、无时间戳；双跑输出逐字节同（--check 对摘要档）。

钉值面（地址↔消费方）：
  1. GEOS 定序表 @0x6fb77fc0（8×0x10：{kind u32, tag u32, 名指针 u32, 记录容器偏移 u32}）
     —— FUN_6f82de30（FUN_6f82dc70 子段循环；ppuVar2=&PTR_s_vertex_6fb77fc8=项内 tag
     字段地址、ppuVar2[-2]=kind、*ppuVar2=tag、ppuVar2[1]=偏移即 +0xc；+8 为标签串指针）。
     E-0300 增补七未决 5 销案；增补七 S 节「NRMS→+0x00/VRTX→+0x80」记反的勘正依据。
  2. 方位表 @0x6fa58408（16×0x18：{code[4], code2[4], int, int, dx, dy}）
     —— FUN_6f733040 线性匹配 code；FUN_6f713700 取 +0x10/+0x14（dx/dy）
     （asm：[EDX*8+0x6fa58418]/[EDX*8+0x6fa5841c]）。
  3. 纹理扩展名表 @0x6fa53854（5 字节步进，上界 0x6fa5385e）—— FUN_6f6fe6d0
     （去扩展名后依次拼接尝试）。
  4. 格式串与常量串：0x6fa58abc（FUN_6f713700 "%s\\%s%c%c%c%c%d%s"）、
     0x6fa589e0（"Doodads\\Terrain"）、0x6f970c50（".mdl"）、0x6f970c48（".mdx"，
     FUN_6f726570 回退扩展名）、0x6f962da4（FUN_6f6c8330/6f6df090 行串槽自拼接
     "%s\\%s"——asm e0300s PUSH 0x6f962da4）。
  5. 常量：DAT_6fb6a66c（π/180，FUN_6f742080/6f73f610 旋转角因子）、
     DAT_6fb6a6a4（128.0）、DAT_6fb6a674（512.0）、内缩表 0x6fb6a62c/0x6fb6a64c、
     角偏移表 0x6fa583c4/0x6fa583d4。
  6. BSS 核对：DAT_6fbede6c（运行期值，E-0249 R3）不在原始字节——如实登记
     「无原始字节」，不伪造值。

用法: python -I e0300-w44d-static-pins-probe.py [--check]
"""
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
GAMEDLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
L = []


def out(s=""):
    L.append(s)


def sha(b):
    return hashlib.sha256(b).hexdigest()


def cstr(b):
    return b.split(b"\0")[0].decode("latin-1")


def main():
    data = open(DLL, "rb").read()
    got = sha(data)
    out("# e0300-w44d-static-pins-probe v1（世界渲染 w44④ 零桥静态钉值）")
    out("# Game.dll size=%d sha256=%s（基准核对=%s）"
        % (len(data), got, "OK" if got == GAMEDLL_SHA else "MISMATCH"))
    e_lfanew = struct.unpack_from("<I", data, 0x3c)[0]
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    opt = struct.unpack_from("<H", data, coff + 16)[0]
    ib = struct.unpack_from("<I", data, coff + 20 + 28)[0]
    so = coff + 20 + opt
    secs = []
    for i in range(nsec):
        name = data[so:so + 8].rstrip(b"\0").decode("ascii", "replace")
        vsz, va, rsz, ro = struct.unpack_from("<IIII", data, so + 8)
        secs.append((name, va, vsz, ro, rsz))
        so += 40
    out("# imagebase=0x%08x sections=%s" % (ib, ",".join(s[0] for s in secs)))

    def off(va):
        rva = va - ib
        for name, sva, vsz, ro, rsz in secs:
            if sva <= rva < sva + max(vsz, rsz):
                return (name, ro + (rva - sva)) if rva - sva < rsz else (name, None)
        return (None, None)

    def rd(va, n):
        name, o = off(va)
        if o is None:
            return None
        return data[o:o + n]

    # 1. GEOS 定序表
    base = 0x6FB77FC0
    b = rd(base, 0x80)
    out("")
    out("== 1 GEOS 定序表 @0x%08x（8×0x10）==" % base)
    out("geos_table_sha256=%s" % sha(b))
    for i in range(8):
        kind, tag, namep, rec = struct.unpack_from("<IIII", b, i * 0x10)
        nm = rd(namep, 0x40) if namep else None
        out("geos_slot[%d] kind=%d tag=%s name_ptr=0x%08x name=%r rec_off=+0x%02x"
            % (i, kind, repr(cstr(struct.pack("<I", tag))), namep,
               cstr(nm) if nm else None, rec))

    # 2. 方位表
    base = 0x6FA58408
    b = rd(base, 0x180)
    out("")
    out("== 2 方位表 @0x%08x（16×0x18，上界 0x6fa58588）==" % base)
    out("orient_table_sha256=%s" % sha(b))
    for i in range(16):
        code, code2, a, c, dx, dy = struct.unpack_from("<IIiiii", b, i * 0x18)
        out("orient[%2d] code=%s code2=%s a=%d c=%d dx=%d dy=%d"
            % (i, cstr(struct.pack("<I", code)), cstr(struct.pack("<I", code2)), a, c, dx, dy))

    # 3. 纹理扩展名表
    b = rd(0x6FA53854, 0xA)
    out("")
    out("== 3 纹理扩展名表 @0x6fa53854（5 字节步进，上界 0x6fa5385e）==")
    out("ext_candidates=%s sha256=%s" % ([cstr(b[0:5]), cstr(b[5:10])], sha(b)))

    # 4. 格式串与常量串
    out("")
    out("== 4 格式串与常量串 ==")
    for va, label in ((0x6FA58ABC, "fmt_cliff_name"), (0x6FA589E0, "doodads_terrain"),
                      (0x6F970C50, "ext_mdl"), (0x6F970C48, "ext_mdx"),
                      (0x6F962DA4, "fmt_row_slot_dbl")):
        s = cstr(rd(va, 0x40))
        out("%s @0x%08x = %r" % (label, va, s))

    # 5. 常量
    out("")
    out("== 5 常量（f32 LE 位型）==")
    for va, label in ((0x6FB6A66C, "DAT_6fb6a66c"), (0x6FB6A6A4, "DAT_6fb6a6a4"),
                      (0x6FB6A674, "DAT_6fb6a674")):
        raw = rd(va, 4)
        out("%s @0x%08x bits=%s value=%r" % (label, va, raw.hex(),
                                             struct.unpack("<f", raw)[0]))
    for va, label in ((0x6FB6A62C, "inset_u[8]"), (0x6FB6A64C, "inset_v[8]")):
        vals = struct.unpack("<8f", rd(va, 32))
        out("%s @0x%08x = %s" % (label, va, [float(v) for v in vals]))
    for va, label in ((0x6FA583C4, "corner_dx[4]"), (0x6FA583D4, "corner_dy[4]")):
        vals = struct.unpack("<4i", rd(va, 16))
        out("%s @0x%08x = %s" % (label, va, list(vals)))

    # 6. BSS 核对
    out("")
    out("== 6 BSS 核对 ==")
    for va, label in ((0x6FBEDE6C, "DAT_6fbede6c"), (0x6FBED4E0, "DAT_6fbed4e0"),
                      (0x6FBEDF5C, "DAT_6fbedf5c")):
        name, o = off(va)
        out("%s @0x%08x section=%s raw_bytes=%s"
            % (label, va, name, "no" if o is None else "yes"))

    text = "\n".join(L) + "\n"
    h = sha(text.encode("utf-8"))
    print(text + "# probe_output_sha256=%s" % h)
    if "--check" in sys.argv:
        import os
        prev = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                            "summaries", "e0300-w44d-static-pins-probe.txt")
        if os.path.exists(prev):
            old = open(prev, encoding="utf-8").read()
            same = old.split("# probe_output_sha256=")[-1].strip() == h
            print("DOUBLE-RUN:", "ALL-MATCH" if same else "MISMATCH")
            return 0 if same else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
