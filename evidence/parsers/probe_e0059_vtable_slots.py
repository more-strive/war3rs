# probe v1  2026-11-10  E-0059 CGlueMgr 主 vtable 57 槽本地提取（零桥）
# 输入: testdata/WarcraftIIIFrozenThrone/Game.dll (sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a)
#       evidence/summaries/e0008-screenenum.txt（前 42 槽历史值锚定源）
# 用法: python -I probe_e0059_vtable_slots.py <game_dll> <e0008_summary> <输出摘要>
# 作用: 逐槽读 0x6f97c3f8 起 .text 指针（遇非 .text 即表尾），断言恰 57 槽；
#       表尾值走 RTTI COL→TypeDescriptor 链断言 .?AVCGlueMgr@@（与 E-0031 rtti.rs 同构）；
#       前 42 槽与 E-0008 摘要逐值比对；断言无槽址落入已收口 INHERITS 带
#       [0x6f06f000,0x6f08e000)（E-0052 让路面）。纯本地字节读取，不占桥。
# 已知语义锚: vt0=标量删除析构 shim 0x6f031fb0(E-0008)；vt1=标量析构(E-0004b)；
#       vt11=渲染覆写(E-0004b)；vt12=thunk(E-0031)；vt54=vtable+0xd8 卸载槽(E-0008)。
import hashlib
import re
import struct
import sys

EXPECT_DLL = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = 0x6F000000
VT = 0x6F97C3F8
EXPECT_SLOTS = 57
EXPECT_END = 0x6FA8018C
EXPECT_TD = 0x6FB89EEC
EXPECT_CHD = 0x6FA80140
EXPECT_COL_OFFSET = 0xB4
EXPECT_NAME = ".?AVCGlueMgr@@"
AVOID_LO, AVOID_HI = 0x6F06F000, 0x6F08E000  # E-0052 让路面（已收口 INHERITS 带）

KNOWN = {
    0: "标量删除析构 shim（E-0008：(**(this_vt+4))(1)）",
    1: "标量析构 0x6f2adf70（E-0004b）",
    11: "渲染覆写 0x6f2d8110（E-0004b：3D 背景分支后转发基类）",
    12: "thunk 0x6f2d7e50（E-0031）",
    54: "+0xd8 卸载槽（E-0008：旧屏经 vtable+0xd8(1) 卸载）",
}


def main():
    dll, src, dst = sys.argv[1], sys.argv[2], sys.argv[3]
    h = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    assert h == EXPECT_DLL, "Game.dll sha256 mismatch: %s" % h
    blob = open(dll, "rb").read()

    pe = struct.unpack_from("<I", blob, 0x3C)[0]
    assert blob[pe:pe + 4] == b"PE\0\0"
    nsec = struct.unpack_from("<H", blob, pe + 6)[0]
    opt = struct.unpack_from("<H", blob, pe + 20)[0]
    secs = []
    for i in range(nsec):
        off = pe + 24 + opt + i * 40
        name = blob[off:off + 8].rstrip(b"\0").decode()
        vsize, va, rsize, raw = struct.unpack_from("<IIII", blob, off + 8)
        secs.append((name, va, vsize, raw, rsize))

    def va2off(va):
        rva = va - BASE
        for name, sva, vsize, raw, rsize in secs:
            if sva <= rva < sva + max(vsize, rsize):
                return name, raw + (rva - sva)
        raise ValueError("unmapped VA 0x%x" % va)

    def sec_of(va):
        return va2off(va)[0]

    # 逐槽读：槽值是 .text 指针即槽，值非 .text 即表尾（vtable 本体在 .rdata）
    slots = []
    end_dword = None
    for i in range(128):
        _, off = va2off(VT + 4 * i)
        v = struct.unpack_from("<I", blob, off)[0]
        if sec_of(v) != ".text":
            end_dword = v
            break
        slots.append(v)
    assert len(slots) == EXPECT_SLOTS, "slot count %d != %d" % (len(slots), EXPECT_SLOTS)
    assert end_dword == EXPECT_END, "table end 0x%x != 0x%x" % (end_dword, EXPECT_END)

    # RTTI COL → TypeDescriptor 链（与 rtti.rs read_locator 同构）
    sec, off = va2off(end_dword)
    assert sec == ".rdata", "COL not in .rdata: %s" % sec
    sig, col_off, cd, td, chd = struct.unpack_from("<IIIII", blob, off)
    assert sig == 0 and col_off == EXPECT_COL_OFFSET and cd == 0, "COL hdr mismatch"
    assert td == EXPECT_TD and chd == EXPECT_CHD, "td/chd mismatch: 0x%x/0x%x" % (td, chd)
    td_sec, td_off = va2off(td)
    name_raw = blob[td_off + 8:td_off + 8 + 64].split(b"\0")[0].decode("ascii")
    assert name_raw == EXPECT_NAME, "class name %r" % name_raw

    # 避让带断言（本刀不投已收口 INHERITS 带内地址）
    for i, v in enumerate(slots):
        assert not (AVOID_LO <= v < AVOID_HI), "slot %d 0x%x falls in avoid band" % (i, v)

    # 前 42 槽与 E-0008 摘要逐值锚定
    hist = []
    in_main = False
    for line in open(src, encoding="utf-8"):
        if line.startswith("== CGlueMgr 真主 vtable"):
            in_main = True
            continue
        if in_main and line.startswith("== "):
            break
        m = re.match(r"  0x[0-9a-f]+: (0x[0-9a-f]+)", line)
        if in_main and m:
            hist.append(int(m.group(1), 16))
    assert len(hist) == 42, "e0008 summary slots %d != 42" % len(hist)
    for i in range(42):
        assert slots[i] == hist[i], "slot %d mismatch: 0x%x vs 0x%x" % (i, slots[i], hist[i])

    out = []
    out.append("E-0059 探针摘要（probe_e0059_vtable_slots.py v1，零桥本地提取）")
    out.append("目标: Game.dll sha256 %s" % h)
    out.append("锚定: 表基址 0x6f97c3f8；槽位数 %d；表尾 0x%x（.rdata）" % (len(slots), end_dword))
    out.append("RTTI: COL{sig=0, offset=0x%x, cd=0, td=0x%x, chd=0x%x} -> %s（与 E-0031 rtti.rs 逐字段一致）"
               % (col_off, td, chd, name_raw))
    out.append("自检: 前 42 槽与 e0008-screenenum.txt 逐值一致 42/42；无槽址落入 [0x%x,0x%x)（INHERITS 已收口带）"
               % (AVOID_LO, AVOID_HI))
    out.append("")
    out.append("== 槽位表（idx | 槽地址 | 函数地址 | 带标注）==")
    for i, v in enumerate(slots):
        tag = "0x%02x%05x" % (v >> 24, v & 0xFFFFFF)
        tag = "0x%03x" % (v >> 16)  # 0x6f09b 形态的带前缀
        note = KNOWN.get(i, "")
        if i >= 42:
            note = (note + " " if note else "") + "[E-0008 截断后续·本刀新补]"
        out.append("%3d  0x%08x  0x%08x  %s%s" % (i, VT + 4 * i, v, tag, ("  ; " + note) if note else ""))
    out.append("")
    out.append("== 带分布 ==")
    from collections import Counter
    bands = Counter("0x%03x" % (v >> 16) for v in slots)
    out.append("  " + "  ".join("%s x%d" % (b, n) for b, n in sorted(bands.items())))
    out.append("")
    out.append("== 屏幕工厂链（本刀投桥锚点，E-0013/E-0008）==")
    out.append("  FUN_6f0909c0 就绪门(+0x48&2) / FUN_6f090750 工厂体 / FUN_6f3392c0 / FUN_6f2c2720（ScoreScreen 跳过对）")
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print("OK slots=%d bands=%s" % (len(slots), dict(bands)))


if __name__ == "__main__":
    main()
