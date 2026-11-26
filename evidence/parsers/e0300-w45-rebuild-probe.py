#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w45-rebuild-probe.py v1 — W3 契约 2 落码窗语料探针（w44② 消费刀）。

目的：E-0300 增补六「契约 2 定稿」（CliffWaterNibbleRebuild，FUN_6f741980 重建
终段）三图预期值机械生成——重建后 byte8 高 nibble 分布/走 ref 映射支的角清单/
tile 表增长/槽选择，供 Rust 测试钉值转录（不手算）。

身份：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
      （开工核对 testdata 基准；零桥只读，不触 REA）。
确定性：固定三图/固定算法/无时间戳；双跑输出逐字节同（--check self）。

转录面（契约↔asm；判读 asm 先行）：
  FUN_6f741980 全尸（raw e0249s-rebuild-ri9a 在档）：
    逐角（x 外环/y 内环；块界 [x0,x1] 含端——读域全为装载态 ⇒ 序无关，
    FUN_6f725350 asm 0x6f725437 读 [rec+0xa] 非 [rec+8]）：
    - cliff：FUN_6f72e390(x,y,0) 真∧FUN_6f72e390(x,y,1) 真→uVar8=
      FUN_6f726c70(cell)（自身+四正交邻 cliff cell 全角层最大者的 byte10>>4；
      邻偏移表 (0,0),(1,0),(−1,0),(0,1),(0,−1)——0x6f726c70 local_30/local_c）。
    - water：FUN_6f72e210→FUN_6f725350(tile 号：cell 四角序 (0,0),(1,0),(0,1),
      (1,1) 首个 byte10&0xf0≠0xf0 的 >>4；回退=角标 [c−2..c+2]×[r−2..r+2]
      x 外环 y 内环同条件；再回退 0)+FUN_6f7262b0(=四角层 min)；
      槽选=(本角 byte10&0xf)==min→+0x1c(groundTile) 否则 +0x20(upperTile)。
    - bit3：邻 cell 角0 +0xc bit3（装载态=0 ⇒ 不可达，转录保留）→byte10>>4。
    - 终段：uVar8<ref 计数→FUN_6f725520 行→'NOTH'→|0xf0；否则 fourCC→
      FUN_6f722f10(fourcc,1)（查→miss append）→byte8=(idx&0xf)<<4|低。
      fourCC=0→idx=−1→（char 截断）0xf0|低。uVar8≥计数/未分类→0xe0|低。
  列映射（增补六 N 终裁）：+0x1c=groundTile（field5）、+0x20=upperTile
  （field6，空/`_` 回落 groundTile）。
  低 nibble=装载钳制（FUN_6f733490：nibble≥ctx+0xf0→0）。

用法: python -I e0300-w45-rebuild-probe.py [--check]
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
MAPS = ["(2)BootyBay.w3m", "(12)IceCrown.w3m", "(3)Forestwalk.w3m"]
CASCADE = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
GAMEDLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
L = []


def out(s=""):
    L.append(s)


def sha(b):
    return hashlib.sha256(b).hexdigest()


class Mpq:
    def __init__(self):
        self.cache = {}

    def arc(self, mpq):
        if mpq not in self.cache:
            self.cache[mpq] = Arch(mpq, 0, os.path.join(CORPUS, mpq))
        return self.cache[mpq]

    def effective(self, name):
        for m in CASCADE:
            data, err = self.arc(m).read_file(name)
            if data is not None:
                return m, data
        raise SystemExit("missing %r" % name)


def parse_slk(b):
    grid = {}
    x = y = 1
    for raw in b.decode("latin-1").splitlines():
        if not raw.startswith("C;"):
            continue
        x0 = y0 = None
        val = None
        for cell in raw.split(";"):
            if cell.startswith("X"):
                x0 = int(cell[1:])
            elif cell.startswith("Y"):
                y0 = int(cell[1:])
            elif cell.startswith("K"):
                val = cell[1:]
        if x0 is not None:
            x = x0
        if y0 is not None:
            y = y0
        if val is not None:
            if len(val) >= 2 and val[0] == '"' and val[-1] == '"':
                val = val[1:-1].replace('""', '"')
            grid[(x, y)] = val
    return grid


def parse_w3e(b):
    assert b[:4] == b"W3E!"
    ver = struct.unpack_from("<I", b, 4)[0]
    letter = b[8]
    flag = struct.unpack_from("<I", b, 9)[0]
    n = struct.unpack_from("<I", b, 13)[0]
    ids = [bytes(b[17 + i * 4:21 + i * 4]) for i in range(n)]
    p = 17 + n * 4
    nref = struct.unpack_from("<I", b, p)[0]
    p += 4
    refs = [bytes(b[p + i * 4:p + i * 4 + 4]) for i in range(nref)]
    p += nref * 4
    w, h = struct.unpack_from("<II", b, p)
    p += 8
    a, bb = struct.unpack_from("<II", b, p)
    origin = (struct.unpack("<f", struct.pack("<I", a))[0],
              struct.unpack("<f", struct.pack("<I", bb))[0])
    p += 8
    tiles = []
    for i in range(w * h):
        tiles.append(struct.unpack_from("<HH3B", b, p + i * 7))
    return dict(ver=ver, letter=letter, flag=flag, ids=ids, refs=refs,
                w=w, h=h, origin=origin, tiles=tiles, size=len(b), sha=sha(b))


class Grid:
    """FUN_6f733490 装载形记录域：cliff=flag_byte bit4、level=byte10&0xf、
    tile10=byte10>>4、byte9、flags（+0xc 位域 {1,2,4,6,7}——bit3 装载态=0）。"""

    def __init__(self, d):
        self.w, self.h = d["w"], d["h"]
        self.W, self.H = d["w"] - 1, d["h"] - 1
        self.n = self.w * self.h
        t = d["tiles"]
        self.cliff = [(x[2] & 0x10) != 0 for x in t]
        self.level = [x[4] & 0xf for x in t]
        self.tile10 = [x[4] >> 4 for x in t]
        self.byte9 = [x[3] for x in t]
        self.tiles = t

    def idx(self, c, r):
        return r * self.w + c


def chain(g, cap):
    """FUN_6f726e80/6f727010/6f72d1d0 链（band2 探针同形转录，重算形）。"""
    W, H = g.W, g.H
    memo = {}

    def is_high(c, r):
        k = ("h", c, r)
        if k in memo:
            return memo[k]
        mn, mx = cap, 0
        for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
            x, y = c - dx, r - dy
            if not (0 <= x < W and 0 <= y < H):
                continue
            i = g.idx(x, y)
            if g.cliff[i]:
                lv = g.level[i]
                if lv < mn:
                    mn = lv
                if lv > mx:
                    mx = lv
        v = mn != mx and g.level[g.idx(c, r)] == mx
        memo[k] = v
        return v

    def nb(c, r):
        res = []
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                x, y = c + dx, r + dy
                res.append(g.idx(x, y) if (0 <= x <= W and 0 <= y <= H) else None)
        return res

    def kind(c, r):
        k = ("k", c, r)
        if k in memo:
            return memo[k]
        i = g.idx(c, r)
        if not g.cliff[i]:
            memo[k] = -1
            return -1
        if is_high(c, r):
            memo[k] = 0
            return 0
        n = nb(c, r)
        allok = True
        mn = mx = mnc = mxc = g.level[i]
        for p in n:
            if p is None:
                allok = False
                continue
            lv = g.level[p]
            if lv < mn:
                mn = lv
            if lv > mx:
                mx = lv
            if g.cliff[p]:
                if lv < mnc:
                    mnc = lv
                if lv > mxc:
                    mxc = lv
            else:
                allok = False
        ra, rc = mx - mn, mxc - mnc
        if allok and ra == 0:
            memo[k] = -1
            return -1
        if rc > 1:
            memo[k] = -1
            return -1
        p1 = (n[1] is not None and n[7] is not None and g.cliff[n[1]]
              and g.cliff[n[7]] and g.level[n[1]] != g.level[n[7]])
        p3 = (n[3] is not None and n[5] is not None and g.cliff[n[3]]
              and g.cliff[n[5]] and g.level[n[3]] != g.level[n[5]])
        side = (ra <= 1)
        if not p1 and not p3:
            v = 2 if allok else 0
        elif p1 and p3:
            v = 2 if side else -1
        else:
            v = 1 if side else -1
        memo[k] = v
        return v

    def char(c, r):
        k = ("c", c, r)
        if k in memo:
            return memo[k]
        i = g.idx(c, r)
        v = is_high(c, r)
        if not g.cliff[i]:
            ch = "B" if v else "A"
        elif v:
            ch = "H"
        else:
            ch = {0: "L", 1: "R", 2: "S"}.get(kind(c, r), "!")
        memo[k] = ch
        return ch

    return dict(char=char)


def cliff_rebuild(g, ch, refs, table, tileset_count):
    """FUN_6f741980 转录（全角单遍；读域全装载态 ⇒ 序无关）。

    refs: ref_id → (ground, upper) fourCC 字符串（upper 空/`_`→None=回落）。
    table: tile 表 fourCC 字符串列表（find-or-insert 可增长）。
    返回 (byte8 列表, 事件列表)。
    """
    W, H = g.W, g.H
    char = ch["char"]
    CORNER = ((0, 0), (1, 0), (0, 1), (1, 1))
    NEAR = ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1))

    def cell_is_cliff(cx, cy):
        return any(char(cx + dx, cy + dy) in ("R", "S") for dx, dy in CORNER)

    def cell_is_complex(cx, cy):
        if not cell_is_cliff(cx, cy):
            return False
        s = [char(cx, cy + 1), char(cx + 1, cy + 1), char(cx + 1, cy), char(cx, cy)]
        v = 0
        for c in s:
            if c == "R":
                v += 1
            elif c == "S":
                v += 2
        return v > 1

    def cell_is_water(cx, cy):
        base = g.level[g.idx(cx, cy)]
        return any(g.level[g.idx(cx + dx, cy + dy)] != base
                   for dx, dy in ((1, 0), (0, 1), (1, 1)))

    def near_cell(x, y, test):
        for dx, dy in CORNER:
            cx, cy = x - dx, y - dy
            if 0 <= cx < W and 0 <= cy < H and test(cx, cy):
                return cx, cy
        return None

    def cliff_variant(cx, cy):
        if not (cell_is_cliff(cx, cy) and not cell_is_complex(cx, cy)):
            return None
        best, high = -1, None
        for ox, oy in NEAR:
            nx, ny = cx + ox, cy + oy
            if not (0 <= nx < W and 0 <= ny < H) or not cell_is_cliff(nx, ny):
                continue
            for dx, dy in CORNER:
                i = g.idx(nx + dx, ny + dy)
                lv = g.level[i]
                if lv > best:
                    best = lv
                    high = g.tile10[i]
        return high

    def water_tile_no(cx, cy):
        for dx, dy in CORNER:
            i = g.idx(cx + dx, cy + dy)
            if g.tiles[i][4] & 0xF0 != 0xF0:
                return g.tile10[i]
        for xx in range(cx - 2, cx + 3):
            for yy in range(cy - 2, cy + 3):
                if 0 <= xx <= W and 0 <= yy <= H:
                    i = g.idx(xx, yy)
                    if g.tiles[i][4] & 0xF0 != 0xF0:
                        return g.tile10[i]
        return 0

    def cell_min_layer(cx, cy):
        return min(g.level[g.idx(cx + dx, cy + dy)] for dx, dy in CORNER)

    out8 = []
    events = []
    for x in range(g.w):
        for y in range(g.h):
            i = g.idx(x, y)
            low = g.tiles[i][2] & 0xF
            if tileset_count <= low:
                low = 0
            value = None
            slot_ground = True
            branch = "-"
            if near_cell(x, y, cell_is_cliff) is not None:
                cell = near_cell(x, y, lambda a, b: cell_is_cliff(a, b)
                                 and not cell_is_complex(a, b))
                if cell is not None:
                    value = cliff_variant(*cell)
                    branch = "cliff"
            else:
                cell = near_cell(x, y, cell_is_water)
                if cell is not None:
                    value = water_tile_no(*cell)
                    slot_ground = (g.level[i] == cell_min_layer(*cell))
                    branch = "water"
                else:
                    # bit3 支：+0xc bit3 装载态=0 ⇒ near_cell 恒 None（转录保留）。
                    if near_cell(x, y, lambda a, b: False) is not None:
                        value = g.tile10[i]
                        branch = "gate3"
            if value is not None and value < len(refs):
                ground, upper = refs[value]
                fourcc = ground if slot_ground else (upper or ground)
                if fourcc == "NOTH":
                    out8.append(0xF0 | low)
                    events.append((x, y, branch, value, slot_ground, "NOTH"))
                elif fourcc == "":
                    out8.append(0xF0 | low)
                    events.append((x, y, branch, value, slot_ground, "<null>"))
                else:
                    if fourcc in table:
                        idx = table.index(fourcc)
                    else:
                        table.append(fourcc)
                        idx = len(table) - 1
                    out8.append(((idx & 0xF) << 4) | low)
                    events.append((x, y, branch, value, slot_ground,
                                   "%s@%d" % (fourcc, idx)))
            else:
                out8.append(0xE0 | low)
    return out8, events


def main():
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    dll = open(os.path.join(CORPUS, "Game.dll"), "rb").read()
    got = sha(dll)
    out("# e0300-w45-rebuild-probe（W3 契约 2 落码窗·三图预期值机械生成）")
    out("# Game.dll sha256=%s（基准核对=%s）" % (got, "OK" if got == GAMEDLL_SHA else "MISMATCH"))
    mpq = Mpq()

    src2, cslk = mpq.effective(b"TerrainArt\CliffTypes.slk")
    cgrid = parse_slk(cslk)
    cys = sorted(set(y for (_, y) in cgrid))
    cxs = sorted(set(x for (x, _) in cgrid))
    cheader = {x: cgrid.get((x, cys[0])) for x in cxs}
    ccol = {}
    for x in cxs:
        ccol.setdefault(cheader[x], x)

    def cell(name, y):
        v = cgrid.get((ccol.get(name), y), "")
        if v.startswith("\x22"):
            v = v.strip("\x22")
        return v

    rows = {}
    for y in cys[1:]:
        cid = cell("cliffID", y)
        gt = cell("groundTile", y)
        ut = cell("upperTile", y)
        rows[cid] = ("" if gt in ("", "_") else gt,
                     None if ut in ("", "_") else ut)
    out("# CliffTypes.slk effective=%s size=%d sha256=%s rows=%d"
        % (src2, len(cslk), sha(cslk), len(rows)))
    out("# 列映射钉值抽查：CLdi=(%s,%s) COrd=(%s,%s) CLdi 组合=%s"
        % (rows["CLdi"][0], rows["CLdi"][1], rows["COrd"][0], rows["COrd"][1],
           cell("texDir", next(y for y in cys[1:] if cell("cliffID", y) == "CLdi"))
           + "\\" + cell("texFile", next(y for y in cys[1:] if cell("cliffID", y) == "CLdi"))
           + ".blp"))

    for name in MAPS:
        blob = mpq.arc("war3.mpq").read_file(name.encode("ascii"))[0]
        tmp = os.path.join(os.environ.get("TEMP", "."),
                           "w45_" + name.replace("(", "_").replace(")", "_"))
        with open(tmp, "wb") as f:
            f.write(blob[0x200:])
        m = Arch("map", 0, tmp)
        d = parse_w3e(m.read_file(b"war3map.w3e")[0])
        m.f.close()
        os.remove(tmp)
        g = Grid(d)
        ids = [i.decode("latin-1") for i in d["ids"]]
        refs_ids = [i.decode("latin-1") for i in d["refs"]]
        refs = [rows[r] for r in refs_ids]
        out("")
        out("== %s ==" % name)
        out("ground_ids=%s ref_ids=%s" % (",".join(ids), ",".join(refs_ids)))
        out("ref rows ground/upper: %s" % refs)

        ch = chain(g, 15)
        table = list(ids)
        out8, events = cliff_rebuild(g, ch, refs, table, len(ids))
        hist = {}
        for b in out8:
            hist[b >> 4] = hist.get(b >> 4, 0) + 1
        out("byte8_high_hist=%s" % dict(sorted(hist.items())))
        raw = {}
        for t in g.tiles:
            v = t[4] >> 4
            raw[v] = raw.get(v, 0) + 1
        out("raw_tile10_high_hist=%s" % dict(sorted(raw.items())))
        out("tile_table_before=%d after=%d added=%s"
            % (len(ids), len(table), table[len(ids):]))
        out("ref_branch_events=%d" % len(events))
        bh = {}
        for e in events:
            bh[(e[1], e[3])] = bh.get((e[1], e[3]), 0) + 1
        out("branch_value_hist=%s" % dict(sorted(bh.items())))
        sh = sum(1 for e in events if e[4])
        out("slot_ground_count=%d/%d" % (sh, len(events)))
        for e in events[:8]:
            out("  corner(%d,%d) branch=%s value=%d slot_ground=%s -> %s" % e)

    h = sha(("\n".join(L) + "\n").encode("utf-8"))
    out("")
    out("# probe_output_sha256=%s" % h)
    text = "\n".join(L) + "\n"
    print(text)
    if "--check" in sys.argv:
        prev = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                            "summaries", "e0300-w45-rebuild-probe.txt")
        if os.path.exists(prev):
            old = open(prev, encoding="utf-8").read()
            same = old.split("# probe_output_sha256=")[-1].strip() == h
            print("DOUBLE-RUN:", "ALL-MATCH" if same else "MISMATCH")
            return 0 if same else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
