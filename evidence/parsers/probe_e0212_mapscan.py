# probe_e0212_mapscan.py v2 — E-0212 地图语料盘点 + Game.dll .rdata 关键串字节面（零桥）
#
# v1：war3.mpq/War3x.mpq listfile 中 Maps\\ 与散名 w3m/w3x 盘点（listfile ≠ 全貌纪律说明）。
# v2 增补：Game.dll .rdata 关键串/扩展名表簇/派生名零桥字节读取（VA→file offset 用 PE 段表），
#          含负事实（'.doos'、'war3map.j' 全文件字节扫描 0 命中）。
# 用法: python -I probe_e0212_mapscan.py [输出目录=../summaries]
# 输出确定性（全表排序、固定键集）；连续两次运行同 sha256。

import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch  # E-0130 独立第二实现档读取器

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
GAMEDLL = os.path.join(CORPUS, "Game.dll")
ARCHIVES = ["war3.mpq", "War3x.mpq"]

# (VA, 说明) —— VA 全部来自 REA xrefs/伪码消费点（见 docs/evidence/e0212.md）
RDATA_KEYS = [
    (0x6F950D24, "war3campaign（裸前缀；FUN_6f022420/FUN_6f6f1060/FUN_6f0222d0 消费）"),
    (0x6F950D34, "war3map（裸前缀；FUN_6f1c0710 等消费）"),
    (0x6F952D1C, "Ordinal_578 格式串（FUN_6f1c0710/FUN_6f1ccd70 拼 war3map+ext）"),
    (0x6F965E58, "扩展名表槽1"),
    (0x6F965E60, "扩展名表槽2"),
    (0x6F965E68, "扩展名表槽3"),
    (0x6F965E70, "扩展名表槽4"),
    (0x6F965E78, "扩展名表槽5"),
    (0x6F965E80, "扩展名表槽6"),
    (0x6F965E88, "扩展名表槽7（getter FUN_6f68c920 返回点）"),
    (0x6F965E90, "扩展名表槽8"),
    (0x6F965E98, "种族名簇起点（Human）"),
    (0x6F965EC8, "credits 地图路径1"),
    (0x6F965EF0, "credits 地图路径2"),
    (0x6F965F10, "credits 地图路径3"),
    (0x6F965F3C, "credits 地图路径4"),
    (0x6F966490, "common.j（FUN_6f1ef8b0/FUN_6f1efac0 消费）"),
    (0x6F96649C, "blizzard.j"),
    (0x6F9670FC, "scripts\\common.j"),
    (0x6F978810, ".w3n（FUN_6f6f1060 战役文件尾缀判定）"),
    (0x6F9852F4, "Maps\\Test\\OrcVsOrc.w3m（FUN_6f2d8610）"),
    (0x6F987F44, ".w3m;.w3x（FUN_6f30e610 文件过滤器）"),
    (0x6FA522EC, "串表扩展名（FUN_6f6d7e70 尾部附加串）"),
    (0x6FA51660, "串表节键（FUN_6f6d7e70 状态机 0 首选节）"),
    (0x6FA55F78, ".w3x（FUN_6f702cd0 尾缀判定）"),
    (0x6FA55F80, ".w3m（FUN_6f702cd0 尾缀判定）"),
    (0x6FA56D74, "Map.tga（FUN_6f6e90d0 派生 war3mapMap.tga 的附加串）"),
    (0x6FA56E0C, ".w3i（FUN_6f6f0de0/FUN_6f6f0ff0 引用）"),
]
# Preview.tga 由伪码字面读取，零桥再定 VA
NEGATIVE_NEEDLES = [b".doos", b"war3map.j", b"doos", b".w3t", b".w3h", b".w3q", b".wpm", b".doo", b".w3e", b".w3u", b".w3b", b".w3d", b".w3a", b".w3i"]


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        pe = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, pe + 6)[0]
        optsz = struct.unpack_from("<H", self.data, pe + 20)[0]
        self.base = struct.unpack_from("<I", self.data, pe + 24 + 28)[0]
        self.secs = []
        for i in range(nsec):
            off = pe + 24 + optsz + i * 40
            vsz, va, rsz, rptr = struct.unpack_from("<IIII", self.data, off + 8)
            self.secs.append((va, vsz, rptr, rsz))

    def va_off(self, va):
        r = va - self.base
        for sva, vsz, rptr, rsz in self.secs:
            if sva <= r < sva + vsz:
                return rptr + (r - sva)
        return None

    def cstr(self, va, n=48):
        o = self.va_off(va)
        if o is None:
            return None
        raw = self.data[o:o + n]
        z = raw.find(b"\x00")
        return raw[:z] if z >= 0 else raw


def scan_needles(data, needle, cap=8):
    hits = []
    start = 0
    while len(hits) < cap:
        i = data.find(needle, start)
        if i < 0:
            break
        hits.append(i)
        start = i + 1
    return hits


def main():
    outdir = sys.argv[1] if len(sys.argv) > 1 else os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries"))
    out = []
    A = out.append

    # ---- 语料盘点（v1 保留） ----
    A("E-0212 地图语料盘点（probe_e0212_mapscan.py v2，零桥）")
    A("纪律：listfile ≠ 全貌——格式面按名 extract（见 probe_e0212_fmt.py）。")
    A("")
    for label in ARCHIVES:
        arc = Arch(label, 0, os.path.join(CORPUS, label))
        data, err = arc.read_file(b"(listfile)")
        assert err is None, (label, err)
        names = data.split(b"\r\n")
        prefix = [n for n in names if n.lower().startswith(b"maps\\")]
        loose = [n for n in names
                 if n.lower().endswith((b".w3m", b".w3x"))
                 and not n.lower().startswith(b"maps\\")]
        A("=== %s: listfile=%d 名，Maps\\ 前缀=%d，散名 w3m/w3x=%d" % (
            label, len(names), len(prefix), len(loose)))
        for h in sorted(prefix):
            A("  " + h.decode("utf-8", "replace"))
        for h in sorted(loose):
            A("  (散) " + h.decode("utf-8", "replace"))
        arc.close()
    A("")
    A("注：testdata/WarcraftIIIFrozenThrone/Maps/ 目录本体为空（Windows 目录列举），")
    A("    语料地图实体全部在 war3.mpq（RoC .w3m：44 战役+44 散名对战）与 War3x.mpq（TFT .w3x/.w3m 108 散名）档内。")
    A("")

    # ---- Game.dll .rdata 字节面 ----
    A("== Game.dll .rdata 关键串/表字节面（VA→offset 用 PE 段表；消费点见 e0212.md） ==")
    pe = PE(GAMEDLL)
    import hashlib
    A("Game.dll sha256=%s" % hashlib.sha256(pe.data).hexdigest())
    A("")
    for va, note in RDATA_KEYS:
        s = pe.cstr(va)
        A("  %s  %r  # %s" % (hex(va), s, note))
    A("")
    # Preview.tga 定位（伪码字面，VA 未经 REA xref；纯字节定位）
    i = pe.data.find(b"Preview.tga\x00")
    A("  Preview.tga 字面定位: file_off=%s %s" % (
        ("0x%x" % i) if i >= 0 else "未命中", repr(pe.data[i:i + 16]) if i >= 0 else ""))
    # war3mapPreview/blp 全扫
    for pat in (b"war3mapPreview", b"war3mapMap", b"war3map.w3i", b"war3map.txt"):
        hits = scan_needles(pe.data, pat, cap=6)
        A("  全文件 %r 字节扫描: %d 处 %s" % (pat, len(hits), ["0x%x" % h for h in hits]))
    A("")
    A("== 负事实（全文件字节扫描） ==")
    for needle in (b".doos", b"doos", b"war3map.j"):
        hits = scan_needles(pe.data, needle, cap=4)
        A("  %r: %d 处%s" % (needle, len(hits), "" if not hits else " " + ["0x%x" % h for h in hits].__str__()))
    A("")

    text = "\n".join(out) + "\n"
    dst = os.path.join(outdir, "e0212-mapscan.txt")
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("E-0212 mapscan v2 完成: %s 行数=%d sha256=%s" % (
        dst, len(out), hashlib.sha256(text.encode("utf-8")).hexdigest()))


if __name__ == "__main__":
    main()
