# probe_e0150_raster_origin.py v1 — E-0150 F-FONT-RASTER 字体栅格化器本体（零桥，本地解析）
# 任务：栅格化器身份定案（静态链接 FreeType 2）的活档字节背书 + face 装载链/Glyph 缓存/
#      truetype 串来源/E-0096 注册表填充侧候选收敛，全量可复核。
# 前置：E-0128（GDI/IMM 消费面+字形带界标）、E-0096（未决①③）、E-0077（未决⑥⑦）、
#      E-0042（Mpq 直读基建）。
# 桥侧事实（e150a-g raw，subject 逐份钉 Game.dll e04d1716）：FUN_6f0e1bd0 编排/汇编、
#      FUN_6f7c3b30 表检索体、FUN_6f7c1980/2350 虚分派、FACEDATA/GLYPHBITMAPDATA 容器族。
# 用法: python -X utf8 probe_e0150_raster_origin.py <安装根目录> <输出摘要.txt>
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq, ARCHIVES

GAME_DLL = "Game.dll"
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_MPQ_SHA256 = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c"  # E-0006/E-0042 基准档

FRIZQT = "Fonts\\FRIZQT__.TTF"

FT_SERVICE_STRINGS = [b"sfnt\x00", b"psnames\x00", b"get_sfnt\x00", b"glyph_name\x00"]
# 真身串以 ord 构造防转写换位（实测 Game.dll 字节 49 47 78 75 …，即 I,G,x,u 序）
IGXU_FONT_GLYPH_CPP = bytes([0x49, 0x47, 0x78, 0x75, 0x46, 0x6F, 0x6E, 0x74,
                             0x47, 0x6C, 0x79, 0x70, 0x68, 0x2E, 0x63, 0x70, 0x70])
FT_ENCODING_UNICODE = 0x756E6963  # FT_MAKE_TAG('u','n','i','c')
MOV_EDX_UNIC_AT = 0x6F0E1C59  # FUN_6f0e1bd0 内 `MOV EDX, 0x756e6963`（e150f 汇编）
TRUETYPE_STR_VA = 0x6FA62EE4
TRUETYPE_RDATA_REF = 0x6FA62E88  # FT 驱动类名引用（数据引用恰 1）
FACEDATA_VTABLE = 0x6F95D6EC
FACEDATA_CTOR = 0x6F0E1580
FACEDATA_NAME_POOL_STR = 0x6F95D70C  # "HFACE"（FUN_6f0e1bd0 池分配名）
FACEDATA_VT_SLOTS = [0x6F0E19A0, 0x6F0E2170, 0x6F0E1CF0]
GLYPH_FACE_REGISTRY = 0x6FBC53F8  # 全局 face 缓存（stpl 哈希+LRU）
FONT_ENGINE_BAND = (0x6F7C0000, 0x6F7C8000)
TTF_TAGS = [b"head", b"hhea", b"maxp", b"glyf", b"loca", b"cmap", b"hmtx", b"cvt ", b"fpgm", b"OS/2", b"prep", b"name"]
REGISTRY_FILL_FNS = [0x6F0C8460, 0x6F0C5C50, 0x6F153FC0]
REGISTRY_FILL_EXPECT = {0x6F0C8460: [0x6F0C88A9, 0x6F0C8B5D], 0x6F0C5C50: [], 0x6F153FC0: []}
FONTS_STRINGS = [0x6F97963C, 0x6F95A2CE, 0x6FA63597]

PASS = 0
FAIL = 0
LINES = []


def check(cond, label):
    global PASS, FAIL
    mark = "PASS" if cond else "FAIL"
    if cond:
        PASS += 1
    else:
        FAIL += 1
    LINES.append(f"  {mark} {label}")


def main(install_root, out_txt):
    data = open(os.path.join(install_root, GAME_DLL), "rb").read()
    check(hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "sha256 前缀 e04d1716")

    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt = struct.unpack_from("<H", data, pe_off + 20)[0]
    image_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        s = pe_off + 24 + opt + i * 40
        name = data[s : s + 8].rstrip(b"\0").decode()
        vsz, va, rsz, roff = struct.unpack_from("<IIII", data, s + 8)
        secs.append((name, va, max(vsz, rsz), roff, rsz))
    by_name = {n: t for t in secs if (n := t[0])}

    def sec_of(va):
        for n, v, vs, o, r in secs:
            if v <= va - image_base < v + vs:
                return n, o + (va - image_base - v)
        return None, None

    def read(va, ln):
        _, off = sec_of(va)
        return data[off : off + ln]

    def u32(va):
        return struct.unpack("<I", read(va, 4))[0]

    text = by_name[".text"]
    text_blob = data[text[3] : text[3] + text[4]]
    text_base = image_base + text[1]

    LINES.append("## [1] FreeType 2 静态链接定案（服务串+编码常量+错误码形状）")
    rdata = by_name[".rdata"]
    rdata_base = image_base + rdata[1]
    for pat in FT_SERVICE_STRINGS:
        pos = data.find(pat, rdata[3], rdata[3] + rdata[2])
        check(pos >= 0, f"FT 服务串 {pat[:-1]!r} 在 .rdata")
        if pos >= 0:
            va = rdata_base + (pos - rdata[3])
            # 0x6f7c 引擎带内 abs32 引用该串的位点
            needle = struct.pack("<I", va)
            hits = []
            i = text_blob.find(needle, FONT_ENGINE_BAND[0] - text_base, FONT_ENGINE_BAND[1] - text_base)
            while i != -1:
                hits.append(text_base + i)
                i = text_blob.find(needle, i + 1, FONT_ENGINE_BAND[1] - text_base)
            LINES.append(f"    {pat[:-1]!r} @ {va:#x}，0x6f7c 带引用 {len(hits)} 位 {[hex(h) for h in hits[:3]]}")
    check(read(MOV_EDX_UNIC_AT, 5) == bytes([0xBA]) + struct.pack("<I", FT_ENCODING_UNICODE),
          "FUN_6f0e1bd0@0x6f0e1c59 = MOV EDX, 0x756e6963（FT_ENCODING_UNICODE=FT_MAKE_TAG('u','n','i','c')）")

    LINES.append("## [2] truetype 串=FT TT 驱动名（E-0128 未决⑤收口）")
    needle = struct.pack("<I", TRUETYPE_STR_VA)
    for n, v, vs, o, r in secs:
        if n in (".text", ".rdata", ".data"):
            blob = data[o : o + r]
            cnt = blob.count(needle)
            LINES.append(f"    {n} 引用 {cnt}")
    check(read(TRUETYPE_STR_VA, 9) == b"truetype\0", "串内容 truetype\\0")
    check(u32(TRUETYPE_RDATA_REF) == TRUETYPE_STR_VA, "驱动类名数据引用 @0x6fa62e88（FT_Module_Class.name 形态）")

    LINES.append("## [3] 引擎非自研 TTF 表解析（.text 标签立即数零命中）")
    for tag in TTF_TAGS:
        cnt = text_blob.count(tag)
        check(cnt == 0, f"{tag.decode()!r} ASCII 序列 .text 零命中（count={cnt}）")

    LINES.append("## [4] FACEDATA wrapper（RTTI+vtable 3 槽+池名+邻接串）")
    col = u32(FACEDATA_VTABLE - 4)
    check(u32(col + 0xC) == 0x6FB7E2D0, "COL→TD 0x6fb7e2d0")
    td_name = read(0x6FB7E2D0 + 8, 24).split(b"\0")[0]
    check(td_name == b".?AUFACEDATA@@", f"TD 名 {td_name!r}")
    for i, want in enumerate(FACEDATA_VT_SLOTS):
        check(u32(FACEDATA_VTABLE + i * 4) == want, f"vtable 槽{i} = {want:#x}")
    check(read(FACEDATA_VTABLE + 0xC, 4) != b"\0\0\0\0" and u32(FACEDATA_VTABLE + 0xC) > 0x6F900000,
          "槽3=非代码指针（.rdata）→ vtable 实 3 槽")
    ctor = read(FACEDATA_CTOR + 0x2C, 6)
    check(ctor == bytes([0xC7, 0x01]) + struct.pack("<I", FACEDATA_VTABLE), "ctor mov [ecx],0x6f95d6ec")
    check(read(FACEDATA_NAME_POOL_STR, 6) == b"HFACE\0", "池名串 HFACE@0x6f95d70c")
    after = read(FACEDATA_VTABLE + 0x20, 20)
    check(after.startswith(b"HFACE"), "vtable 后邻 HFACE 串")
    check(IGXU_FONT_GLYPH_CPP in read(FACEDATA_VTABLE + 0x24, 64),
          "vtable adj-str: " + IGXU_FONT_GLYPH_CPP.decode("ascii"))
    LINES.append(f"    face 全局注册表 DAT_6fbc53f8（stpl 哈希+LRU，e150f 汇编：ECX=0x6fbc53f8 直调查/插）")

    LINES.append("## [5] E-0096 未决①③：注册表填充侧/Fonts 串（E8+abs32 双口径补扫）")
    for fn, expect in REGISTRY_FILL_EXPECT.items():
        got = []
        for i in range(len(text_blob) - 5):
            if text_blob[i] == 0xE8:
                rel = struct.unpack_from("<i", text_blob, i + 1)[0]
                if text_base + i + 5 + rel == fn:
                    got.append(text_base + i)
        check(got == expect, f"E8 调用位 {fn:#x} -> {[hex(x) for x in got]}（期望 {[hex(x) for x in expect]}）")
    for sv in FONTS_STRINGS:
        cnt = text_blob.count(struct.pack("<I", sv))
        check(cnt == 0, f"Fonts 串 {sv:#x} .text abs32 零引用（{cnt}）")
    LINES.append("    OS fonts 目录回退体 FUN_6f153fc0 零调用（E-0096 三候选收敛：注册表填充侧自域/模块外）")

    LINES.append("## [6] FRIZQT__.TTF font-file identity (PKWARE-packed; content via Rust product test)")
    mpq_path = os.path.join(install_root, "war3.mpq")
    mpq_sha = hashlib.sha256(open(mpq_path, "rb").read()).hexdigest()
    check(mpq_sha == WAR3_MPQ_SHA256, "war3.mpq sha256 base")
    # zero-bridge fact: first-sector marker (after fix-key + key decrypt) = 0x08 PKWARE
    # explode; probe_e0042 read() supports only 0x02 (zlib), so no re-extraction here.
    # File identity (sha256 + TTF 1.0 signature 00010000) is verified by the product
    # test tests/font_e0105.rs via mpq explode (E-0025) - green in this session's gate.
    from probe_e0042_uidref import ARCHIVE_POS, base_name
    m = Mpq(mpq_path)
    bi = m.find(FRIZQT)
    check(bi is not None, "FRIZQT__.TTF present in war3.mpq hash table")
    if bi is not None:
        off, d4, d8, fl = struct.unpack_from("<4I", m.bb, bi * 16)
        check((fl & 0x10000) != 0 and (fl & 0x20000) != 0, "flags encrypted+fixkey")
        LINES.append(f"    block={bi} csize={d4} size={d8} flags={fl:#x}")
        n = (d8 + m.sector - 1) // m.sector
        key = m.c.hash_string(base_name(FRIZQT).encode("ascii"), 3)
        key = (((off - ARCHIVE_POS) + key) ^ d8) & 0xFFFFFFFF
        m.f.seek(off)
        raw = bytearray(m.f.read(d4))
        tbl = bytearray(raw[: 4 * (n + 1)])
        m.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), bytes(tbl))
        check(table[0] == 68 and table[1] > table[0], "sector table decrypt (first bound 68)")
        first = bytearray(raw[table[0] : table[1]])
        m.c.decrypt(first, key & 0xFFFFFFFF)
        check(first[0] == 0x08, "first sector marker 0x08 = PKWARE explode (E-0006 slot family)")
    LINES.append("## [7] 桥侧事实索引（raw 在 evidence/raw/，subject 逐份钉 e04d1716）")
    LINES.append("    e150a: face 两体+callees+GLYPHBITMAPDATA RTTI xrefs")
    LINES.append("    e150b: 名字注册/构造/缓存查/atlas 放置+8 引用位归属 6 体")
    LINES.append("    e150c: 注册表填充侧+Fonts 串 xrefs（全负）")
    LINES.append("    e150d: FUN_6f0e2180=stpl 插入机械+GLYPHBITMAPDATA 容器族")
    LINES.append("    e150e: FACEDATA 槽体（dtor/释放 thunk/getter+分配/重置助手）")
    LINES.append("    e150f: 位图源头体+FUN_6f0e1bd0 汇编+face-init callers=6f0da21b/6f0da61b")
    LINES.append("    e150g: 0x6f7c 带身份（读体 caller 恰 face 装载）")

    out = "\n".join([f"# E-0150 F-FONT-RASTER 字体栅格化器本体（FreeType 2 静态链接定案）",
                     f"# Game.dll sha256 {GAME_DLL_SHA256}",
                     "# 输入：PE 直读+e150a-g 桥侧 raw+Mpq 直读（probe_e0042_uidref 基建）", ""] + LINES
                    + ["", "## 断言", f"  PASS {PASS} / FAIL {FAIL}"])
    with open(out_txt, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"written: {out_txt} sha256: {hashlib.sha256(out.encode()).hexdigest()[:16]}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
