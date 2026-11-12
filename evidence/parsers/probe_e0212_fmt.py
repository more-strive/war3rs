# probe_e0212_fmt.py v1 — E-0212 地图嵌套 MPQ 按名提取 + war3map.* 格式头字节面（零桥）
#
# 纪律：
#   - listfile ≠ 全貌：逐格式按名 extract（E-0130/E-0132 口径），与 listfile 命中并列呈现。
#   - 提取产物属游戏资产：落仓外临时目录（%TEMP%/e0212_fmt/），不入库不提交；
#     本报告只记 SHA-256 / 大小 / 头部十六进制摘录 / 机械判读字段。
#   - 机械判读仅限字节序可定的 LE 整数/float/定长串；语义未证处标 UNPROVEN。
#     w3i 引擎读法以 E-0212 REA 面（FUN_6f708620 版本门构造器，raw e0212i）为旁证。
#   - 档读取器复用 probe_e0130_mpq_effective.Arch（E-0130 独立第二实现；
#     0x02 zlib 解码 / 0x08 explode 委托报错——地图条目实测 stored/zlib，未触发）。
# 用法: python -I probe_e0212_fmt.py
# 输出确定性：固定采样集+固定名表+全表排序；连续两次运行同 sha256（stdout 由调用方落 summaries）。

import hashlib
import os
import struct
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
DOTA = r"D:\code\GameCode\war3rs\testdata\DotA v6.83d.w3x"

# (显示名, 归属, 归档或路径, 档内路径)
SAMPLES = [
    ("roc-melee-2p-BootyBay", "war3.mpq", "(2)BootyBay.w3m"),
    ("roc-melee-8p-Battleground", "war3.mpq", "(8)Battleground.w3m"),
    ("roc-campaign-Human01", "war3.mpq", "Maps\\Campaign\\Human01.w3m"),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-6p-GnollWood", "War3x.mpq", "(6)GnollWood.w3x"),
    ("custom-DotA683d", None, None),  # 磁盘 DotA v6.83d.w3x
]

NAMES = [
    "war3map.w3e", "war3map.w3i", "war3map.w3u", "war3map.w3t", "war3map.w3b",
    "war3map.w3h", "war3map.w3d", "war3map.w3a", "war3map.w3q",
    "war3map.doo", "war3map.wpm", "war3map.shd", "war3map.j",
    "war3map.wtg", "war3map.wct", "war3map.wts", "war3map.imp",
    "war3mapMap.blp", "war3mapMap.tga", "war3mapPreview.blp", "war3mapPreview.tga",
    "war3map.txt", "war3map.doos", "war3mapExtra.txt",
]


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def u32(b, off):
    return struct.unpack_from("<I", b, off)[0]


def f32(b, off):
    return struct.unpack_from("<f", b, off)[0]


def hexdump(b, n=64):
    n = min(n, len(b))
    rows = []
    for i in range(0, n, 16):
        chunk = b[i:i + 16]
        hh = " ".join("%02x" % c for c in chunk)
        aa = "".join(chr(c) if 32 <= c < 127 else "." for c in chunk)
        rows.append("    %04x  %s  |%s|" % (i, hh, aa))
    return rows


def cstr4(b, off):
    return b[off:off + 4].decode("latin-1")


def w3i_strings_u16(b, start, count=3):
    """w3i 字符串域机械读（u16 长度前缀样式）：返回（行, 下一个偏移）。"""
    out = []
    off = start
    for i in range(count):
        if off + 2 > len(b):
            break
        n = struct.unpack_from("<H", b, off)[0]
        s = b[off + 2:off + 2 + n]
        out.append("@%d u16len=%d %r" % (off, n, s[:60]))
        off += 2 + n
    return out, off


def w3i_strings_cstr(b, start, count=3):
    """w3i 字符串域机械读（NUL 结尾样式）。"""
    out = []
    off = start
    for i in range(count):
        end = b.find(b"\x00", off)
        if end < 0:
            break
        s = b[off:end]
        out.append("@%d cstr=%r" % (off, s[:60]))
        off = end + 1
    return out, off


def open_map_container(disp, blob, tmp):
    """地图容器（HM3W 头 + 内嵌 MPQ）→ 切出 MPQ 起始落盘 → Arch 打开。
    返回 (arc, mpq_off, head_info 行列表)。资产落仓外 tmp。"""
    heads = []
    magic = blob[:4]
    mpq_off = blob.find(b"MPQ\x1a")
    heads.append("  容器头 4B=%r；MPQ 头偏移=0x%x" % (magic, mpq_off if mpq_off >= 0 else 0xFFFFFFFF))
    if magic == b"HM3W":
        heads.append("  HM3W 头机械读: @4 u32=%d；@8 名称串=%r；@0x18 u32=%d（UNPROVEN：外层头字段语义）" % (
            u32(blob, 4), blob[8:24].split(b"\x00")[0], u32(blob, 0x18)))
    if mpq_off < 0:
        return None, mpq_off, heads
    sliced = os.path.join(tmp, "container__%s.mpq" % disp.replace("/", "_"))
    with open(sliced, "wb") as f:
        f.write(blob[mpq_off:])
    arc = Arch("container-" + disp, 0, sliced)
    return arc, mpq_off, heads


def main():
    out = []
    A = out.append
    A("E-0212 地图嵌套 MPQ 按名提取 + war3map.* 格式头字节面（probe_e0212_fmt.py v1，零桥）")
    A("目标 Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
    A("语料：testdata/WarcraftIIIFrozenThrone（war3.mpq/War3x.mpq 档内）+ testdata/DotA v6.83d.w3x（磁盘）")
    A("提取落点：仓外 %TEMP%\\e0212_fmt\\（资产不入库）")
    A("")

    tmp = os.path.join(tempfile.gettempdir(), "e0212_fmt")
    os.makedirs(tmp, exist_ok=True)

    # ---- 外层归档打开（war3.mpq/War3x.mpq 各一次） ----
    outer = {}
    for label in ("war3.mpq", "War3x.mpq"):
        outer[label] = Arch(label, 0, os.path.join(CORPUS, label))

    # ---- 逐图：容器读取 → 嵌套 MPQ 打开 + 按名提取 ----
    presence = {}   # (map, name) -> (size, sha) | None
    listhits = {}   # map -> set(listfile 命中名)
    for disp, arc_label, inner in SAMPLES:
        A("=== %s ===" % disp)
        if disp == "custom-DotA683d":
            blob = open(DOTA, "rb").read()
            src_name = os.path.basename(DOTA)
        else:
            blob, err0 = outer[arc_label].read_file(inner.encode("ascii"))
            assert err0 is None, (disp, err0)
            src_name = "%s:%s" % (arc_label, inner)
        A("  源 %s sha256=%s size=%d" % (src_name, sha256_bytes(blob), len(blob)))
        arc, mpq_off, heads = open_map_container(disp, blob, tmp)
        for h in heads:
            A(h)
        assert arc is not None, (disp, "MPQ 头未命中")
        lf, err = arc.read_file(b"(listfile)")
        lf_names = set()
        if err is None:
            for raw_name in lf.split(b"\r\n"):
                if raw_name:
                    lf_names.add(raw_name.decode("utf-8", "replace"))
        listhits[disp] = lf_names
        A("  嵌套 MPQ 头: hash_slots=%d block_entries=%d sector=0x%x" % (
            arc.hash_size, arc.block_count, arc.sector))
        A("  listfile 条目=%d（≠全貌，按名为准）" % len(lf_names))
        found = 0
        for name in NAMES:
            nb = name.encode("ascii")
            data, err2 = arc.read_file(nb)
            if err2 is None:
                found += 1
                presence[(disp, name)] = (len(data), sha256_bytes(data))
                dst = os.path.join(tmp, "%s__%s" % (disp.replace("/", "_"), name.replace("\\", "_")))
                with open(dst, "wb") as f:
                    f.write(data)
            else:
                presence[(disp, name)] = None
        A("  按名提取命中 %d/%d" % (found, len(NAMES)))
        arc.close()
        A("")

    # ---- 在档性矩阵 ----
    A("== 在档性矩阵（●=按名提取命中；●(L)=listfile 亦列；○=未命中）==")
    hdr = "  %-26s" % "name"
    for disp, _, _ in SAMPLES:
        hdr += " %-13s" % disp[:13]
    A(hdr)
    for name in NAMES:
        row = "  %-26s" % name
        for disp, _, _ in SAMPLES:
            hit = presence.get((disp, name))
            cell = "○" + " " * 12
            if hit:
                in_lf = name in listhits.get(disp, set())
                cell = ("●(L)" if in_lf else "●") + " " * 10
            row += " %-13s" % cell
        A(row)
    A("")

    # ---- 逐格式头字节面 ----
    A("== 格式头字节面（头 64B 十六进制 + 机械判读；语义未证处标 UNPROVEN）==")
    for disp, _, _ in SAMPLES:
        A("--- %s ---" % disp)
        for name in NAMES:
            hit = presence.get((disp, name))
            if not hit:
                continue
            size, sha = hit
            src = os.path.join(tempfile.gettempdir(), "e0212_fmt",
                               "%s__%s" % (disp.replace("/", "_"), name.replace("\\", "_")))
            b = open(src, "rb").read()
            A("  [%s] size=%d sha256=%s" % (name, size, sha))
            A("    头64B:")
            out.extend(hexdump(b, 64))
            if len(b) >= 4:
                magic0 = b[:4]
                tagged = magic0 in (b"W3E!", b"W3do", b"MP3W", b"W3o2!")
                if tagged:
                    A("    @0 魔数=%r；@4 version(LE u32)=%d" % (magic0, u32(b, 4)))
                else:
                    A("    @0 version(LE u32)=%d (%#x)（无 4CC 魔数样式）" % (u32(b, 0), u32(b, 0)))
            if name.endswith(".w3e") and len(b) >= 36:
                A("    @8 u32=%d @12 u32=%d @16 u32=%d（UNPROVEN：字段语义；字节呈现）" % (
                    u32(b, 8), u32(b, 12), u32(b, 16)))
                A("    @8..16 字节=%s（UNPROVEN：宽高域样式辨析见 e0212.md）" % (
                    " ".join("%02x" % c for c in b[8:16])))
            if name.endswith(".wpm") and len(b) >= 16:
                A("    @8 u32=%d @12 u32=%d（UNPROVEN）" % (u32(b, 8), u32(b, 12)))
            if name.endswith(".doo") and len(b) >= 12:
                A("    @8 count(LE u32)=%d（UNPROVEN：条目数）" % u32(b, 8))
            if name.split(".")[-1] in ("w3u", "w3t", "w3b", "w3h", "w3d", "w3a", "w3q") and len(b) >= 20:
                A("    @4 count(LE u32)=%d（UNPROVEN：段计数）；记录头 @8：" % u32(b, 4))
                A("      @8 orig 4CC=%r @12 次列 4B=%r @16 mod_count(u32)=%d（UNPROVEN）" % (
                    b[8:12], b[12:16], u32(b, 16)))
            if name.endswith(".w3i") and len(b) >= 16:
                A("    @4 u32=%d @8 u32=%d（UNPROVEN：版本前导双整数字段）；字符串域 cstr 样式 @12：" % (
                    u32(b, 4), u32(b, 8)))
                for ln in w3i_strings_cstr(b, 12, 4)[0]:
                    A("      " + ln)
            if name.endswith(".imp") and len(b) >= 8:
                A("    @4 u32=%d @8 u32=%d（UNPROVEN）" % (u32(b, 4), u32(b, 8)))
            if name.endswith(".j"):
                head = b[:96]
                txt = head.decode("latin-1").replace("\r", "\\r").replace("\n", "\\n")
                A("    文本头 96B=%r" % txt)
            A("")

    # ---- doos 深度：全采样 doos 在档性 + 全档 listfile doos 普查 ----
    A("== doos 深度 ==")
    any_doos = False
    for disp, _, _ in SAMPLES:
        hit = presence.get((disp, "war3map.doos"))
        A("  %s war3map.doos: %s" % (disp, ("size=%d sha256=%s" % hit) if hit else "未命中"))
        if hit:
            any_doos = True
            src = os.path.join(tempfile.gettempdir(), "e0212_fmt", disp.replace("/", "_") + "__war3map.doos")
            b = open(src, "rb").read()
            A("    头 32B: " + " ".join("%02x" % c for c in b[:32]))
    # 全档 listfile 普查
    for label in ("war3.mpq", "War3x.mpq"):
        arc = Arch(label, 0, os.path.join(CORPUS, label))
        lf, err = arc.read_file(b"(listfile)")
        hits = []
        if err is None:
            for raw_name in lf.split(b"\r\n"):
                if raw_name.lower().endswith(b"doos") or b"doos" in raw_name.lower():
                    hits.append(raw_name.decode("utf-8", "replace"))
        A("  %s listfile doos 相关: %d 条 %s" % (label, len(hits), hits[:8]))
        arc.close()
    A("  Game.dll .rdata 'doos' 子串字节普查=0 命中（probe_e0212_mapscan 域外字节扫描，见 e0212.md 事实B）")
    A("")

    for label in ("war3.mpq", "War3x.mpq"):
        outer[label].close()

    # ---- version 域稳定性表 ----
    A("== version 域跨图稳定性（战役/对战/自定义各≥1；带魔数格式读 @4）==")
    A("  %-26s %-14s %-8s %-8s %-8s %-8s %-8s %-8s" % ("map", "w3e ver", "w3i ver", "w3u ver", "w3d ver", "w3a ver", "wpm ver", "doo ver"))
    for disp, _, _ in SAMPLES:
        def ver(name):
            hit = presence.get((disp, name))
            if not hit:
                return "-"
            src = os.path.join(tempfile.gettempdir(), "e0212_fmt",
                               "%s__%s" % (disp.replace("/", "_"), name.replace("\\", "_")))
            b = open(src, "rb").read()
            if len(b) < 4:
                return "n/a"
            off = 4 if b[:4] in (b"W3E!", b"W3do", b"MP3W", b"W3o2!") else 0
            return str(u32(b, off))
        A("  %-26s %-14s %-8s %-8s %-8s %-8s %-8s %-8s" % (
            disp[:26], ver("war3map.w3e"), ver("war3map.w3i"), ver("war3map.w3u"),
            ver("war3map.w3d"), ver("war3map.w3a"), ver("war3map.wpm"), ver("war3map.doo")))
    A("")

    text = "\n".join(out) + "\n"
    dst = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                       "summaries", "e0212-mapfmt.txt")
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    sys.stdout.write("E-0212 fmt 探针完成: 输出=%s 行数=%d sha256=%s\n" % (
        dst, len(out), sha256_bytes(text.encode("utf-8"))))


if __name__ == "__main__":
    main()
