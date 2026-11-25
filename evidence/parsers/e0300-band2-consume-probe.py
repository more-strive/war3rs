#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-band2-consume-probe.py v1 — W3 第二批消费窗语料探针（w43①）。

目的：E-0300 增补五「第二批消费契约」第 1/3/4/5 条的三图预期值机械生成
（零写码；预期值供 Rust 测试钉值转录，不手算）+ 契约 2（CliffWaterNibbleRebuild
半壁）的语料佐证（ref fourCC 集=CliffTypes groundTile∈表，与 w3e ref_ids 对拍）。

身份：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
      （开工核对 testdata 基准；本轮探针零桥只读，不触 REA）。
确定性：固定三图/固定算法/无时间戳；双跑输出逐字节同（self-check）。

转录面（契约↔asm）：
  1（SlotNormalFill）——数据面等价性由 Rust 侧既有位级断言承载（build 内联拷贝
    ≡ FUN_6f740cb0 逐格 4 角拷贝；本探针不重复）。
  3（TileTableLetterPath）——FUN_6f72f640/6f6d1860/6f6d18d0（字母路径=同首字母
    行收集序）+FUN_6f722f80（直方图 argmax→同字母行全等→合法）+FUN_6f73d020
    （表=输入列表序+重映射环+尾段 groundTile 匹配）。
  4（CliffTypeHeight）——FUN_6f72d1d0（4 记录 {(c-dx,r-dy)} cliff 层 min/max→
    本角==max；min 初值=ctx+0x988 层号上限）、FUN_6f727010（{−1,0,1,2}）、
    FUN_6f726e80（A/B/H/L/R/S/!）、FUN_6f71cc30（四角位 {0,2,6,8} L/H 三型+
    T 表 {0,0,0,2,2,0,2,2}）、FUN_6f726f10（'H'∧gate→128/'R'→64/'S'→{32,96,64}；
    高度读出站第三参 PUSH 0——零桥字节 6f7279f1 复核）。
  5（TileVariantFlagSource）——FUN_6f713e90 asm CMP/SETG=两出参有符号互比；
    出参=装载对象 +0x18/+0x20（数值命名沿留）⇒ 语料形态断言=纹理宽>高。

用法: python -I e0300-band2-consume-probe.py [--check]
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


class Mpq:
    def __init__(self):
        self.arcs = {}

    def arc(self, mpq):
        if mpq not in self.arcs:
            self.arcs[mpq] = Arch(mpq, 0, os.path.join(CORPUS, mpq))
        return self.arcs[mpq]

    def effective(self, name):
        for mpq in CASCADE:
            if not os.path.exists(os.path.join(CORPUS, mpq)):
                continue
            data, _ = self.arc(mpq).read_file(name)
            if data is not None:
                return mpq, data
        return None, None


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
    """FUN_6f733490 装载形记录域：cliff=flag_byte bit4、level=byte10&0xf。"""

    def __init__(self, d):
        self.w, self.h = d["w"], d["h"]
        self.W, self.H = d["w"] - 1, d["h"] - 1
        self.n = self.w * self.h
        t = d["tiles"]
        self.cliff = [(x[2] & 0x10) != 0 for x in t]
        self.level = [x[4] & 0xf for x in t]
        self.tiles = t

    def idx(self, c, r):
        return r * self.w + c


def chain(g, cap):
    """FUN_6f726e80/6f727010/6f72d1d0/6f71cc30/6f726f10 链（asm 转录，重算形）。"""
    W, H = g.W, g.H
    memo = {}

    def is_high(c, r):
        # FUN_6f72d1d0 asm 0x6f72d252/25e：JNC 界=记录坐标 < ctx+0xb4/0xb8
        # （≤ W-1/H-1，不含末列/末行——与邻域收集 FUN_6f727b70 的 ≤W 界不同）。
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
        # asm 0x6f727189..0x6f7271ff 分派表：
        #   all=1: ¬p1∧¬p3→2；单侧→(ra≤1?1:−1)；双侧→(ra≤1?2:−1)
        #   all=0: ¬p1∧¬p3→0；单侧→(ra≤1?1:−1)；双侧→(ra≤1?2:−1)
        side = (ra <= 1)
        if not p1 and not p3:
            v = 2 if allok else 0
        elif p1 and p3:
            v = 2 if side else -1
        else:
            v = 1 if side else -1
        memo[k] = v
        return v

    T = (0, 0, 0, 2, 2, 0, 2, 2)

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

    def stype(c, r):
        k = ("s", c, r)
        if k in memo:
            return memo[k]
        if kind(c, r) != 2:
            memo[k] = -1
            return -1
        n = nb(c, r)
        ch = []
        for p in n:
            if p is None:
                memo[k] = -1
                return -1
            ch.append(char(p % g.w, p // g.w))
        corners = [ch[0], ch[2], ch[6], ch[8]]
        nL = corners
        nL = corners.count("L")
        nH = corners.count("H")
        lastL = max([q for q in range(4) if corners[q] == "L"], default=-1)
        lastH = max([q for q in range(4) if corners[q] == "H"], default=-1)
        v = -1
        if nL == 1:
            if nH == 3:
                a, b = T[2 * lastL], T[2 * lastL + 1]
                if (ch[1 + 3 * a] == "R" and ch[3 + b] == "R"
                        and ch[7 - 3 * a] == "H"):
                    v = 1 if ch[5 - b] == "H" else -1
        elif nL == 2:
            if nH == 2:
                a, b = T[2 * lastL], T[2 * lastL + 1]
                if (ch[8 - 3 * a - b] == "L" and ch[1] == "R" and ch[7] == "R"
                        and ch[3] == "R" and ch[5] == "R"):
                    v = 2
        elif nL == 3:
            if nH == 1:
                a, b = T[2 * lastH], T[2 * lastH + 1]
                if (ch[1 + 3 * a] == "R" and ch[3 + b] == "R"
                        and ch[7 - 3 * a] == "L"):
                    v = 0 if ch[5 - b] == "L" else -1
        memo[k] = v
        return v

    def addendum(c, r, gate=False):
        ch = char(c, r)
        if ch == "H":
            return 128.0 if gate else 0.0
        if ch == "R":
            return 64.0
        if ch == "S":
            return {0: 32.0, 1: 96.0, 2: 64.0}.get(stype(c, r), 0.0)
        return 0.0

    return dict(is_high=is_high, kind=kind, char=char, stype=stype,
                addendum=addendum)


def main():
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    dll = open(os.path.join(CORPUS, "Game.dll"), "rb").read()
    got = sha(dll)
    out("# e0300-band2-consume-probe（W3 第二批消费窗·三图预期值机械生成）")
    out("# Game.dll sha256=%s（基准核对=%s）" % (got, "OK" if got == GAMEDLL_SHA else "MISMATCH"))
    mpq = Mpq()

    src, tslk = mpq.effective(b"TerrainArt\Terrain.slk")
    grid = parse_slk(tslk)
    ys = sorted(set(y for (_, y) in grid))
    xs = sorted(set(x for (x, _) in grid))
    header = {x: grid.get((x, ys[0])) for x in xs}
    col = {}
    for x in xs:
        col.setdefault(header[x], x)
    rows = [grid[(col["tileID"], y)] for y in ys[1:]]
    out("# Terrain.slk effective=%s size=%d sha256=%s rows=%d"
        % (src, len(tslk), sha(tslk), len(rows)))
    letter_ids = {}
    for k in rows:
        letter_ids.setdefault(k[0], []).append(k)

    src2, cslk = mpq.effective(b"TerrainArt\CliffTypes.slk")
    cgrid = parse_slk(cslk)
    cys = sorted(set(y for (_, y) in cgrid))
    cxs = sorted(set(x for (x, _) in cgrid))
    cheader = {x: cgrid.get((x, cys[0])) for x in cxs}
    ccol = {}
    for x in cxs:
        ccol.setdefault(cheader[x], x)
    out("# CliffTypes.slk effective=%s size=%d sha256=%s rows=%d"
        % (src2, len(cslk), sha(cslk), len(crows(cgrid, ccol, cys))))

    for name in MAPS:
        blob = mpq.arc("war3.mpq").read_file(name.encode("ascii"))[0]
        tmp = os.path.join(os.environ.get("TEMP", "."),
                           "w43a_" + name.replace("(", "_").replace(")", "_"))
        with open(tmp, "wb") as f:
            f.write(blob[0x200:])
        m = Arch("map", 0, tmp)
        d = parse_w3e(m.read_file(b"war3map.w3e")[0])
        m.f.close()
        os.remove(tmp)
        g = Grid(d)
        ids = [i.decode("latin-1") for i in d["ids"]]
        refs = [i.decode("latin-1") for i in d["refs"]]
        out("")
        out("== %s ==" % name)
        out("w3e size=%d sha256=%s ver=%d letter=%s flag=%d %dx%d origin=%s"
            % (d["size"], d["sha"], d["ver"], chr(d["letter"]), d["flag"],
               d["w"], d["h"], d["origin"]))
        out("ground_ids=%s" % ",".join(ids))
        out("ref_ids=%s" % ",".join(refs))

        lp = letter_ids.get(chr(d["letter"]), [])
        out("letter_path=%s" % ",".join(lp))
        out("letter_path==ground_ids: %s" % (lp == ids))
        first_row = {}
        for i2, k in enumerate(rows):
            first_row.setdefault(k[0], i2)
        hist = [0] * len(rows)
        for t in ids:
            gi = first_row.get(t[0], -1)
            if gi != -1:
                hist[gi] += 1
        best = 0
        for i2, v in enumerate(hist):
            if hist[best] < v:
                best = i2
        c2 = letter_ids.get(rows[best][0], [])
        legal = len(c2) == len(ids) and all(a == b for a, b in zip(ids, c2))
        out("auto_select letter=%s argmax_group_row=%d legal=%s"
            % (rows[best][0], best, legal))
        out("remap_ring_identity: %s" % (lp == ids))

        refset = []
        for y in cys[1:]:
            gt = cgrid.get((ccol.get("groundTile"), y), "")
            if len(gt) >= 1 and gt != "_" and gt in ids:
                refset.append(cgrid.get((ccol.get("cliffID"), y), ""))
        out("cliff_refset(groundTile in table)=%s" % ",".join(refset))
        out("refset==ref_ids: %s" % (refset == refs))

        dims = []
        for t in ids:
            ry = None
            for y in ys[1:]:
                if grid.get((col["tileID"], y)) == t:
                    ry = y
                    break
            path = grid.get((col["dir"], ry), "") + "\\" + grid.get((col["file"], ry), "") + ".blp"
            src3, data = mpq.effective(path.encode("ascii"))
            w2, h2 = struct.unpack_from("<II", data, 12)
            dims.append((t, w2, h2, w2 > h2, src3))
        for t, w2, h2, fl, s3 in dims:
            out("tex %s %dx%d flag=%s (%s)" % (t, w2, h2, fl, s3))
        out("variant_flag_true_count=%d" % sum(1 for x in dims if x[3]))

        f = chain(g, 15)
        chars = [f["char"](i % g.w, i // g.w) for i in range(g.n)]
        ch = {}
        for c in chars:
            ch[c] = ch.get(c, 0) + 1
        adds = [f["addendum"](i % g.w, i // g.w) for i in range(g.n)]
        ah = {}
        for a in adds:
            ah[a] = ah.get(a, 0) + 1
        st = {}
        for i in range(g.n):
            if chars[i] == "S":
                t = f["stype"](i % g.w, i // g.w)
                st[t] = st.get(t, 0) + 1
        out("corner_chars=%s" % dict(sorted(ch.items())))
        out("corner_addenda=%s" % dict(sorted(ah.items())))
        out("corner_stype=%s" % dict(sorted(st.items())))
        out("cliff_corners=%d max_level=%d" % (sum(g.cliff), max(g.level)))
        f8 = chain(g, max(g.level))
        adds8 = [f8["addendum"](i % g.w, i // g.w) for i in range(g.n)]
        ah8 = {}
        for a in adds8:
            ah8[a] = ah8.get(a, 0) + 1
        out("addenda_cap=maxlevel(%d): %s" % (max(g.level), dict(sorted(ah8.items()))))

    h = sha(("\n".join(L) + "\n").encode("utf-8"))
    out("")
    out("# probe_output_sha256=%s" % h)
    text = "\n".join(L) + "\n"
    print(text)
    if "--check" in sys.argv:
        prev = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                            "summaries", "e0300-band2-consume-probe.txt")
        if os.path.exists(prev):
            old = open(prev, encoding="utf-8").read()
            same = old.split("# probe_output_sha256=")[-1].strip() == h
            print("DOUBLE-RUN:", "ALL-MATCH" if same else "MISMATCH")
            return 0 if same else 1
    return 0


def crows(cgrid, ccol, cys):
    return [cgrid.get((ccol.get("cliffID"), y), "") for y in cys[1:]]


if __name__ == "__main__":
    sys.exit(main())
