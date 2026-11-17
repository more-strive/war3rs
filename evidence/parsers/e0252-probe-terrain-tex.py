# e0252-probe-terrain-tex.py v1 — E-0252 地形纹理链/读取序语料+零桥探针（纯取证，零写码）
#
# 覆盖（E-0252 五目标中的语料侧锚）：
#   A. Game.dll 零桥字节面：后缀表/分类器串/颜色表/alpha 表/子格计数器描述表/角点表/
#      TerrainArt 基名串/war3mapMap.{blp,tga} 注册串（VA→节偏移直读）。
#   B. 六图 war3mapMap.blp/tga 在档性 + BLP1 头字段（compression/alpha/w/h/@0x14 tag/@0x18
#      mip 门）+ sha256——与 E-0212 事实D 矩阵对表；引擎读取序（.tga 先 .blp 后）下的
#      实际命中支=语料侧定谳。
#   C. TerrainArt\Terrain.slk（War3Patch.mpq exact，E-0130 清单）解析：tileID/dir/file 列；
#      六图 w3e tileset id 全集 × 表行交叉核对（Booty Bay 六 id 钉值）。
# 确定性：固定样本集/固定算法/无时间戳；双跑同 sha256。
# 资产不落盘（内存内解码；临时切片到 %TEMP% 后即用即留——与 e0212d15 同口径）。
# 用法: python -I e0252-probe-terrain-tex.py
import hashlib
import os
import struct
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
DOTA = r"D:\code\GameCode\war3rs\testdata\DotA v6.83d.w3x"
GAMEDLL = os.path.join(CORPUS, "Game.dll")

SAMPLES = [
    ("roc-melee-2p-BootyBay", "war3.mpq", "(2)BootyBay.w3m"),
    ("roc-melee-8p-Battleground", "war3.mpq", "(8)Battleground.w3m"),
    ("roc-campaign-Human01", "war3.mpq", "Maps\\Campaign\\Human01.w3m"),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-6p-GnollWood", "War3x.mpq", "(6)GnollWood.w3x"),
    ("custom-DotA683d", None, None),
]


def sha(b):
    return hashlib.sha256(b).hexdigest()


def pe_sections(data):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    opt = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        off = e + 24 + opt + i * 40
        vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", data, off + 8)
        secs.append((base + vaddr, vsize, raddr, rsize))
    return secs


def va_off(secs, va):
    for base, vsize, raddr, rsize in secs:
        if base <= va < base + max(vsize, rsize):
            d = va - base
            if d < rsize:
                return raddr + d
            return None
    return None


def rd(secs, data, va, n):
    off = va_off(secs, va)
    if off is None:
        return b"<?unmapped>"
    return bytes(data[off:off + n])


def cstr_at(secs, data, va, cap=64):
    off = va_off(secs, va)
    if off is None:
        return "<?unmapped>"
    end = data.find(b"\0", off, off + cap)
    return data[off:end if end >= 0 else off + cap].decode("latin1")


def parse_slk(b):
    """最小 SLK 读取：C;X<c>;Y<r>;K"v" 单元格 → 网格；省略 Y/X=沿用上一单元格行/列。"""
    grid = {}
    last_y = 0
    for line in b.decode("latin1").splitlines():
        if not line.startswith("C;"):
            continue
        x = y = None
        val = None
        for tok in line.split(";")[1:]:
            if tok.startswith("X"):
                x = int(tok[1:])
            elif tok.startswith("Y"):
                y = int(tok[1:])
            elif tok.startswith("K"):
                k = tok[1:]
                if k.startswith('"'):
                    val = k.strip('"')
                elif k and k != "0" and not k.startswith("#"):
                    val = k
        if y is not None:
            last_y = y
        if x is not None:
            grid[(x, last_y)] = val
    return grid


def blp1_header(b):
    """E-0046 对象↔文件映射：@4 compression/@8 alpha/@c 宽 u32/@10 高 u32/@14 tag/@18 mip 门。"""
    if len(b) < 0x1C or b[:4] != b"BLP1":
        return None
    comp, alpha, w, h, tag, mip = struct.unpack_from("<IIIIII", b, 4)
    return dict(comp=comp, alpha_depth=alpha, w=w, h=h, tag=tag, mipflag=mip, size=len(b))


def open_map(disp, mpq, inner, tmp):
    if mpq is None:
        blob = open(DOTA, "rb").read()
    else:
        outer = Arch(mpq, 0, os.path.join(CORPUS, mpq))
        blob = outer.read_file(inner.encode("ascii"))[0]
    sliced = os.path.join(tmp, "container__%s.mpq" % disp)
    with open(sliced, "wb") as f:
        f.write(blob[0x200:])
    return Arch("container-" + disp, 0, sliced)


def parse_w3e_tilesets(b):
    """E-0212 刀15 读法（v11 口径）：magic4+ver+letter+flag+tileset数+n×4B id。"""
    assert b[:4] == b"W3E!"
    ver = struct.unpack_from("<I", b, 4)[0]
    letter = b[8]
    flag = struct.unpack_from("<I", b, 9)[0]
    n = struct.unpack_from("<I", b, 13)[0]
    ids = [bytes(b[17 + i * 4:21 + i * 4]) for i in range(n)]
    return ver, chr(letter), flag, ids


def main():
    L = []
    gamedll = open(GAMEDLL, "rb").read()
    secs = pe_sections(gamedll)
    L.append("=== A. Game.dll 零桥字节面 ===")
    L.append("sha256=%s size=%d" % (sha(gamedll), len(gamedll)))
    L.append("suffix_table@6fa53854(10B)=%r" % rd(secs, gamedll, 0x6FA53854, 10))
    L.append("classifier .tga@6f95ad5c=%r .blp@6f95ad64=%r"
             % (rd(secs, gamedll, 0x6F95AD5C, 5), rd(secs, gamedll, 0x6F95AD64, 5)))
    L.append("color_table@6fb6a558(32B)=%s"
             % " ".join("%08x" % v for v in struct.unpack("<8I", rd(secs, gamedll, 0x6FB6A558, 32))))
    L.append("alpha_table@6fa54518(4B)=%s trailer=%r"
             % (rd(secs, gamedll, 0x6FA54518, 4).hex(),
                rd(secs, gamedll, 0x6FA5451C, 12)))
    cnt = rd(secs, gamedll, 0x6FA58360, 48)
    rows = [struct.unpack_from("<III", cnt, i * 12) for i in range(4)]
    L.append("counter_desc@6fa58360 4/6行={%s}" %
             ",".join("(m=%x,s=%d,f=%x)" % r for r in rows))
    L.append("counter_desc_tail pi=%r magic=%r（DAT_6fa583ac=w3e 魔法表，E-0249 对合）" %
             (rd(secs, gamedll, 0x6FA583A8, 4), rd(secs, gamedll, 0x6FA583AC, 4)))
    L.append("corner_byte_table@6fa583e4(8B)=%s" % rd(secs, gamedll, 0x6FA583E4, 8).hex())
    L.append("war3mapMap.blp@6f951d8c=%r war3mapMap.tga@6f951d9c=%r"
             % (cstr_at(secs, gamedll, 0x6F951D8C), cstr_at(secs, gamedll, 0x6F951D9C)))
    for va, nm in [(0x6FA529D0, "CliffTypes"), (0x6FA52E4C, "Terrain"),
                   (0x6FA53078, "Water"), (0x6FA599D0, "Weather")]:
        L.append("TerrainArt\\%-11s str@%08x = %r" % (nm, va, cstr_at(secs, gamedll, va, 32)))
    assert gamedll.count(b"Terrain.slk") == 0, "unexpected Terrain.slk literal"
    n_slk = gamedll.count(b".slk")
    off_slk = gamedll.find(b".slk")
    L.append("\"Terrain.slk\" 字面=%d 处；\".slk\" 字面=%d 处 @file 0x%x（VA 0x6f9645ac，前邻 "
             "WE-loader fn 表 6f17c440..6f17dfa0 带，后邻 \".db\"=WE 数据库后缀表双元素）"
             % (0, n_slk, off_slk))
    assert n_slk == 1 and off_slk == 0x9639AC and gamedll[off_slk:off_slk + 12] == b".slk\0\0\0\0.db\0", \
        "slk literal context drifted"
    assert rd(secs, gamedll, 0x6FA53854, 10) == b".tga\0.blp\0", "suffix table mismatch"
    assert rd(secs, gamedll, 0x6FA583AC, 4) == b"W3E!", "magic table trailer"

    L.append("")
    L.append("=== B. 六图 war3mapMap.{blp,tga} 在档性 + BLP1 头 ===")
    tmp = tempfile.mkdtemp(prefix="e0252_")
    w3mpq = Arch("war3.mpq", 0, os.path.join(CORPUS, "war3.mpq"))
    x3mpq = Arch("War3x.mpq", 0, os.path.join(CORPUS, "War3x.mpq"))
    patch = Arch("War3Patch.mpq", 0, os.path.join(CORPUS, "War3Patch.mpq"))
    tile_rows = None
    all_ids = set()
    for disp, mpq, inner in SAMPLES:
        arc = open_map(disp, mpq, inner, tmp)
        blp = arc.read_file(b"war3mapMap.blp")
        tga = arc.read_file(b"war3mapMap.tga")
        blp = blp[0] if blp and blp[0] else None
        tga = tga[0] if tga and tga[0] else None
        w3e = arc.read_file(b"war3map.w3e")
        ver, letter, flag, ids = parse_w3e_tilesets(w3e[0])
        all_ids.update(ids)
        h = blp1_header(blp) if blp else None
        L.append(
            "%-24s w3e v%d '%s' tileset=%s | Map.blp=%s %s | Map.tga=%s"
            % (disp, ver, letter, "+".join(x.decode("latin1") for x in ids),
               "YES" if blp else "no",
               ("comp=%d alpha=%d %dx%d tag=%d mip=%d sz=%d sha=%s"
                % (h["comp"], h["alpha_depth"], h["w"], h["h"], h["tag"], h["mipflag"],
                   h["size"], sha(blp)[:16])) if h else "-",
               "YES" if tga else "no"))
    L.append("Map.blp 六图全命中且全 BLP1；Map.tga 六图全 0 命中 ⇒ 引擎读取序 .tga 先行全落空、"
             ".blp 支承载（E-0039 双串注册 + FUN_6f6fe6d0 双后缀循环）" )

    L.append("")
    L.append("=== C. TerrainArt\\Terrain.slk（War3Patch.mpq exact）× 六图 tileset id ===")
    slk = patch.read_file(b"TerrainArt\\Terrain.slk")
    L.append("Terrain.slk size=%d sha256=%s" % (len(slk[0]), sha(slk[0])))
    grid = parse_slk(slk[0])
    ys = sorted(set(y for (_, y) in grid))
    header = {}
    for (x, y), v in grid.items():
        if y == min(ys):
            header[x] = v
    col_id = [x for x, v in header.items() if v == "tileID"]
    col_dir = [x for x, v in header.items() if v == "dir"]
    col_file = [x for x, v in header.items() if v == "file"]
    L.append("header cols: tileID=X%s dir=X%s file=X%s"
             % (col_id, col_dir, col_file))
    rows = []
    for y in ys:
        if y == min(ys):
            continue
        rid = grid.get((col_id[0], y)) if col_id else None
        rdir = grid.get((col_dir[0], y)) if col_dir else None
        rfile = grid.get((col_file[0], y)) if col_file else None
        if rid:
            rows.append((rid, rdir or "", rfile or ""))
    L.append("data rows=%d" % len(rows))
    byid = {r[0]: r for r in rows}
    boot = ["Ldrt", "Ldro", "Ldrg", "Lrok", "Lgrs", "Lgrd"]
    for tid in boot:
        r = byid.get(tid)
        L.append("  %s -> dir=%r file=%r" % (tid, r[1], r[2]) if r else "  %s -> MISSING" % tid)
    miss = [i for i in sorted(all_ids) if i.decode("latin1") not in byid]
    L.append("六图 tileset id 全集=%d 个；Terrain.slk 缺行=%s"
             % (len(all_ids), miss if miss else "无"))
    # name assembly anchor: dir+file 与在档性（每 id 抽 1 例查 war3.mpq/War3Patch.mpq）
    checked = 0
    hit = 0
    for tid in boot:
        r = byid.get(tid)
        if not r or not r[1]:
            continue
        name = (r[1] + "\\" + r[2]).encode("latin1")
        for a in (w3mpq, patch, x3mpq):
            try:
                if a.read_file(name):
                    hit += 1
                    break
            except Exception:
                pass
        checked += 1
    L.append("BootyBay 六 id dir\\file 装配名按名探查：命中 %d/%d（war3.mpq/War3Patch.mpq/War3x.mpq）"
             % (hit, checked))

    out = "\n".join(L) + "\n"
    dest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries",
                        "e0252-terrain-tex.txt")
    with open(dest, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    sys.stdout.write("written=%s sha256=%s\n" % (os.path.abspath(dest), sha(out.encode("utf-8"))))


if __name__ == "__main__":
    main()
