# e0214_w3g_parse.py v1 (2026-11-12, E-0214 录像 .w3g 链取证窗·零桥解析器)
# 依 reader 静态面（REA raw out-20261112080206/081101/082202/083538，E-0214 详情档字段表）实现 .w3g
# 容器格式读侧 + 写侧（构造样本），自洽验证：
#   头（kind 0x44 变体，FUN_6f2f2600 读侧/FUN_6f2f2c40 写侧）:
#     +0x00 (0x1c B)  "Warcraft III recorded game\x1a\0"  （0x6f9863d8 静态串 28B；Ordinal_508 前缀比对要求）
#     +0x1c u32       头尺寸 kind ∈ {0x40,0x44}（写侧恒 0x44；读侧二选一）
#     +0x20 u32       （写侧=最后写入位置低 dword；读侧 FUN_6f2f2240 用作位置界）
#     +0x24 u32       头版本 sub-kind ∈ {0,1}（写侧恒 1；0→要求 kind 0x40 且 size≥0x40；1→kind 0x44 且 size≥0x44）
#     +0x28 u32       （写侧 store+0x10；读侧 FUN_6f2f2240 local_30 位置界/展开总量判据）
#     +0x2c u32       块数（写侧 store+0x20c；读侧循环计数）
#     +0x30 u32       魔数（写侧 store+0x230←FUN_6f2f3000(param_2)=FUN_6f30e2b0()；
#                     读侧 E-0039 门：==0 或 ==0x57415233 → DAT_6fb592f0=0，否则=1）
#     +0x34 u32       版本（写侧 store+0x234 = 0x1b；读侧 FUN_6f2da7f0 检查 ==0x1b）
#     +0x38 u32       构建（写侧 store+0x238 = 0x17ab；读侧检查 ==0x17ab）
#     +0x3c u32       （写侧 store+0x23c）
#     +0x40 u32       头校验 = crc32(头[0..0x40])（写侧 FUN_6f2f1fc0→FUN_6f887830；读侧同函数复核）
#   块目录（每块：目录项 8B + 数据 csize B；FUN_6f2f2240 读侧 / FUN_6f2f2a80 写侧对称）:
#     +0 u16 压缩尺寸 csize（不得为 0；usize<csize 拒）
#     +2 u16 展开尺寸 usize（不得为 0；≤max 块界）
#     +4 u32 校验 = (data_crc16<<16)|entry_crc16，crc16=fold16(crc32)（fold=(crc>>16)^crc 取低16）
#                    entry_crc16 对「校验 u32 置 0 的 8B 目录项」计算；data_crc16 对数据体计算
#     数据 = 压缩体（写侧 deflate；usize>=csize 允许存储态）
# 本样本块用存储态（usize==csize，读侧判定允许），避免依赖 zlib 压缩实现。
# 双跑同哈希；不读任何外部真档。
import hashlib, struct, zlib, sys

MAGIC_HEAD = b"Warcraft III recorded game\x1a\x00"   # 0x6f9863d8 28B
MAGIC_WAR3 = 0x57415233                              # "WAR3"/ROC 域（E-0039 门 + FUN_6f30e2b0 DAT==0）
VER = 0x1B                                           # 27  （FUN_6f2293b0 写侧；读侧两处检查）
BUILD = 0x17AB                                       # 6059（同上）
HDR_KIND = 0x44
SUBKIND = 1

def crc32(b):
    return zlib.crc32(b) & 0xFFFFFFFF

def fold16(crc):
    return ((crc >> 16) ^ crc) & 0xFFFF

def build_header(magic, ver, build, data_pos, nblocks, field28):
    h = bytearray(0x44)
    h[0:0x1C] = MAGIC_HEAD
    struct.pack_into("<I", h, 0x1C, HDR_KIND)
    struct.pack_into("<I", h, 0x20, data_pos)
    struct.pack_into("<I", h, 0x24, SUBKIND)
    struct.pack_into("<I", h, 0x28, field28)
    struct.pack_into("<I", h, 0x2C, nblocks)
    struct.pack_into("<I", h, 0x30, magic)
    struct.pack_into("<I", h, 0x34, ver)
    struct.pack_into("<I", h, 0x38, build)
    struct.pack_into("<I", h, 0x3C, 0)
    # 读侧校验窗（FUN_6f2f2600 @0x6f2f27f3..0x6f2f2805）：ECX=头基址, EDX=0x44, [+0x40]=0 参与运算
    # 此刻 h[0x40:0x44] 仍为 0 → crc32(bytes(h)) 即「0x44B 全头、+0x40 清零」窗
    struct.pack_into("<I", h, 0x40, crc32(bytes(h)))
    return bytes(h)

def build_block_entry(csize, usize, payload):
    entry = bytearray(8)
    struct.pack_into("<H", entry, 0, csize)
    struct.pack_into("<H", entry, 2, usize)
    entry_crc = fold16(crc32(bytes(entry)))           # 校验 u32 置 0 态（恒 0 已成立）
    data_crc = fold16(crc32(payload))
    struct.pack_into("<I", entry, 4, (data_crc << 16) | entry_crc)
    return bytes(entry), struct.unpack("<I", entry[4:8])[0]

def build_sample():
    payload = bytes(range(64))                        # 存储态样本块（usize==csize==64）
    entry, chk = build_block_entry(64, 64, payload)
    hdr = build_header(MAGIC_WAR3, VER, BUILD, 0x44 + 8 + 64, 1, 64)
    return hdr + entry + payload

def parse(buf):
    """按 reader 静态面解析并校验；返回字段表+块表（遇不合规抛 AssertionError）。"""
    r = {}
    assert len(buf) >= 0x28, "size<0x28 (FUN_6f2f2600 初门)"
    assert buf[0:0x1C] == MAGIC_HEAD, "头前缀 != 'Warcraft III recorded game\\x1a\\0' (Ordinal_508 比对)"
    kind, = struct.unpack_from("<I", buf, 0x1C)
    sub, = struct.unpack_from("<I", buf, 0x24)
    r["kind"] = kind; r["sub_kind"] = sub
    assert kind in (0x40, 0x44), "kind 非 0x40/0x44"
    assert sub in (0, 1), "sub-kind 非 0/1"
    if sub == 0:
        assert len(buf) >= 0x40 and kind == 0x40, "sub=0 → kind 0x40 ∧ size≥0x40"
    else:
        assert len(buf) >= 0x44 and kind == 0x44, "sub=1 → kind 0x44 ∧ size≥0x44"
    assert kind == HDR_KIND and sub == SUBKIND, "样本应为 kind 0x44/sub 1"
    if kind == 0x44:
        stored_crc, = struct.unpack_from("<I", buf, 0x40)
        # 读侧窗（0x6f2f27f3..0x6f2f2805）：头全 0x44B，+0x40 清零参与
        calc = crc32(buf[:0x40] + b"\x00\x00\x00\x00")
        assert stored_crc == calc, "头校验 +0x40 mismatch: %08x != %08x" % (stored_crc, calc)
        r["hdr_crc32_ok"] = True
    magic, = struct.unpack_from("<I", buf, 0x30)
    ver, = struct.unpack_from("<I", buf, 0x34)
    build, = struct.unpack_from("<I", buf, 0x38)
    nblocks, = struct.unpack_from("<I", buf, 0x2C)
    data_pos, = struct.unpack_from("<I", buf, 0x20)
    field28, = struct.unpack_from("<I", buf, 0x28)
    # E-0039 门复算：==0 或 ==0x57415233 → DAT=0；否则 DAT=1
    dat = 0 if (magic == 0 or magic == MAGIC_WAR3) else 1
    r.update(magic="0x%08x" % magic, version="0x%x(%d)" % (ver, ver), build="0x%x(%d)" % (build, build),
             blocks=nblocks, data_pos="0x%x" % data_pos, field28="0x%x" % field28,
             gate_DAT_6fb592f0=dat)
    assert ver == VER and build == BUILD, "版本/构建 != 0x1b/0x17ab"
    # 块目录（FUN_6f2f2240 逐块）
    maxblk = 0x10000   # 样本用上界（读侧 in_ECX[0xe] 为运行时限值，静态未取值——样本仅自洽）
    off = 0x44
    blocks = []
    for i in range(nblocks):
        assert off + 8 <= len(buf), "目录项越界"
        csize, usize = struct.unpack_from("<HH", buf, off)
        chk, = struct.unpack_from("<I", buf, off + 4)
        entry = bytearray(buf[off:off+8])
        struct.pack_into("<I", entry, 4, 0)
        e_crc = fold16(crc32(bytes(entry)))
        assert (chk & 0xFFFF) == e_crc, "块%d 目录项 crc16 mismatch" % i
        assert usize >= csize, "块%d usize<csize" % i
        assert csize != 0 and usize != 0, "块%d 尺寸为 0" % i
        assert csize <= maxblk and usize <= maxblk, "块%d 超界" % i
        payload = buf[off+8:off+8+csize]
        assert len(payload) == csize, "块%d 数据不足" % i
        d_crc = fold16(crc32(payload))
        assert (chk >> 16) == d_crc, "块%d 数据 crc16 mismatch" % i
        blocks.append({"csize": csize, "usize": usize,
                       "entry_crc16": "0x%04x" % (chk & 0xFFFF), "data_crc16": "0x%04x" % (chk >> 16),
                       "stored": usize == csize})
        off += 8 + csize
    r["block_list"] = blocks
    r["tail_bytes"] = len(buf) - off
    return r

def main():
    sample = build_sample()
    r = parse(sample)
    out = ["E-0214 w3g parser self-test v1", "sample_sha256=" + hashlib.sha256(sample).hexdigest(),
           "sample_len=%d" % len(sample)]
    for k, v in r.items():
        out.append("%s=%s" % (k, v))
    # 断言集（自洽门）
    assert r["hdr_crc32_ok"]
    assert r["gate_DAT_6fb592f0"] == 0 and r["magic"] == "0x57415233"
    assert r["blocks"] == 1 and r["block_list"][0]["stored"]
    assert r["tail_bytes"] == 0
    print("\n".join(out))
    print("ALL ASSERTIONS PASS")
    print("report_sha256=" + hashlib.sha256("\n".join(out).encode()).hexdigest())

main()
