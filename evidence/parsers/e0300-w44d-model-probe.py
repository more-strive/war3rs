#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44d-model-probe.py v1 — 世界渲染 w44④ 消费窗语料探针（cliff/水面带装载链+装配）。

目的：E-0300 装载链（FUN_6f715ff0 枚举→FUN_6f713700 拼名/FUN_6f725990 斜坡名→
FUN_6f726570 变体探测→FUN_6f748610 池→FUN_6f81ab30 仲裁→FUN_6f819a80 装载头）与
装配体（FUN_6f749c10）在任务书三图（Booty Bay／Lost Temple／DotA v6.83d）真档上的
预期值机械生成——供 Rust 套件 `render_terrain_model_load` 钉值转录（不手算）。

身份：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
确定性：固定三图/固定算法/无时间戳（临时文件名带 pid 即删）；双跑输出逐字节同
（--check 对摘要档）。

转录面（判读 asm 先行；零新 REA job）：
  - FUN_6f715ff0（raw e0249s）：块序（行主序）内 x 外环 y 内环逐格；角 +0xc bit3 置位
    跳过；FUN_6f72e020 cliff 格→FUN_6f713700；否则 FUN_6f72cf30 水格→FUN_6f712360。
  - FUN_6f713700（asm e0300e）：复杂 cliff（FUN_6f732fa0）跳过；方位串=FUN_6f726e20
    （asm e0300q：角 (x,y+1),(x+1,y+1),(x+1,y),(x,y)）→FUN_6f733040 线性匹配 16 项表
    @0x6fa58408（不中=跳过）→'R'→'L' 镜像；变体=FUN_6f726c70（0xf→0）→ref 行；
    名=sprintf("%s\\%s%c%c%c%c%d%s","Doodads\\Terrain",row+0x22c,c0..c3,0,".mdl")。
    行 +0x128/+0x22c 串槽=FUN_6f6c8330/FUN_6f6df090（asm e0300s，仅差列号 0/1）：取
    列值后 sprintf("%s\\%s",v,v) 自拼接——「Cliffs」→「Cliffs\\Cliffs」（E-0300 增补六 O
    「+0x128=field0 列值」漏此步=勘正候选）。
  - FUN_6f712360/6f712950（伪码 ev-scene-chain c/e0249t）：四角层→FUN_6f725350 出
    （tile, variant=byte9>>5）；层差>2 钳 min+2；门=max≠min ∧ max≤ctx+0x988（声明 15）；
    减 min；变体数=FUN_6f726570(tile,层)（缓存槽=(l1+1+(l2·3+l3)·3+tile·0x1c)·3+l0
    =3+3·l1+27·l2+9·l3+84·tile+l0——相对层 0..2 域内位权互不重叠=单射；探针实测
    三图碰撞=0）；v=variant%count；
    名=sprintf("%s\\%s%s%d%s","Doodads\\Terrain",row+0x128,'A'+{l2,l3,l1,l0},v,".mdl")。
  - FUN_6f726570（伪码 e0300j）：v=0..3 逐个 Ordinal_288 在档检查；不在档则去扩展名
    拼 ".mdx"（@0x6f970c48）再查；首个缺失即止；v=0 即缺→错误支（"Could not load
    cliff models: %s"）计数 0。
  - FUN_6f81ab30（伪码 e235q）：扩展名探针 '.mdl'→0→名尾改 'x' 开 .mdx；失败还原
    原名重开走文本路 FUN_6f81ad30——文本路=声明不实现（语料零 .mdl）。
  - FUN_6f819a80/6f81b330（伪码 e235f）：容器 MDLX+{tag,len,payload}；本探针独立
    转录 VERS/MODL/TEXS/MTLS/GEOS 子集（E-0235 刀1/刀2 线格式×E-0300 增补七 S 节）。
  - FUN_6f749c10（asm w44e）：节点三流（+0x34 原始位置=VRTX、+0x44 工作副本、
    +0x54 法线=NRMS）；组环=PTYP 计数×{mode=FUN_6f7499e0(PTYP[i])〔4→3/5→4/余→0〕,
    count=PCNT[i], u16 索引=PVTX 运行偏移切片}；纹理槽=材质逐层 {path[0]≠0→
    FUN_6f6fe6d0 路径（本探针只记路径，不解码），否则缺省桶（FUN_6f703b80(2)
    +FUN_6f04f200，类别未证）；+4=TEXS replaceable id；UV 集=层 +0x28（文件第 5
    u32，FUN_6f828c60 文件序 {+0x00,+0x04,+0x08,+0x24,+0x28,+0x44}）→UVAS[集] 逐顶点}。
    GEOS 定序表字节钉=本窗 e0300-w44d-static-pins-probe（VRTX+0x00/NRMS+0x10/
    PTYP+0x40/PCNT+0x50/PVTX+0x60/GNDX+0x30/MTGC+0x70/MATS+0x80）。
  - FUN_6f6fe6d0（伪码 e0252a）：去扩展名后依次拼 ".tga"/".blp"（表 @0x6fa53854）
    ——用于 ref 行组合纹理（texDir\\texFile.blp）与槽路径的在档解析。

用法: python -I e0300-w44d-model-probe.py [--check]
"""
import glob
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")   # python -I 忽略 PYTHONIOENCODING：显式 UTF-8
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
GAMEDLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
CASCADE = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]   # E-0130 覆盖序
LAYER_CAP = 15                       # ctx+0x988 声明值（入口既有口径）
BS = "\\"
DOODADS = "Doodads" + BS + "Terrain"
ORIENT = [  # 0x6fa58408 16×0x18（static-pins 探针钉值；此处只列 code 供匹配）
    "HRAA", "RHAA", "AARH", "AAHR", "AHRA", "ARHA", "HAAR", "RAAH",
    "HRAB", "RHBA", "BARH", "ABHR", "BHRA", "ARHB", "HBAR", "RABH",
]
# 三图（任务书语料）：(标签, 地图档来源)。Lost Temple 取覆盖序胜出档。
MAPS = [
    ("(2)BootyBay.w3m", ("cascade", "(2)BootyBay.w3m")),
    ("(4)LostTemple.w3m", ("cascade", "(4)LostTemple.w3m")),
    ("DotA v6.83d.w3x", ("file", os.path.join(CORPUS, "..", "DotA v6.83d.w3x"))),
]
L = []


def out(s=""):
    L.append(s)


def sha(b):
    return hashlib.sha256(b).hexdigest()


def cstr(b):
    return b.split(b"\0")[0].decode("latin-1")


def u32(b, o):
    return struct.unpack_from("<I", b, o)[0]


def f32bits(v):
    return struct.unpack("<I", struct.pack("<f", v))[0]


class Mpq:
    def __init__(self):
        self.cache = {}

    def arc(self, mpq):
        if mpq not in self.cache:
            self.cache[mpq] = Arch(mpq, 0, os.path.join(CORPUS, mpq))
        return self.cache[mpq]

    def exists(self, name):
        """Ordinal_288 在档检查（覆盖序首中档名；None=不在档）。"""
        nb = name.encode("latin-1")
        for m in CASCADE:
            if self.arc(m).find_neutral(nb) is not None:
                return m
        return None

    def read(self, name):
        src = self.exists(name)
        if src is None:
            return None, None, None
        data, err = self.arc(src).read_file(name.encode("latin-1"))
        if data is None:
            raise SystemExit("unreadable %r: %s" % (name, err))
        return src, data, sha(data)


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
    ver = u32(b, 4)
    letter = b[8]
    flag = u32(b, 9)
    n = u32(b, 13)
    ids = [bytes(b[17 + i * 4:21 + i * 4]) for i in range(n)]
    p = 17 + n * 4
    nref = u32(b, p)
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
                w=w, h=h, origin=origin, tiles=tiles)


class Grid:
    """FUN_6f733490 装载形记录域（w45 探针同形）。"""

    def __init__(self, d):
        self.w, self.h = d["w"], d["h"]
        self.W, self.H = d["w"] - 1, d["h"] - 1
        t = d["tiles"]
        self.cliff = [(x[2] & 0x10) != 0 for x in t]
        self.level = [x[4] & 0xF for x in t]
        self.tile10 = [x[4] >> 4 for x in t]
        self.byte9 = [x[3] for x in t]
        # 角 +0xc u16 旗（FUN_6f743820 读序：short_b bit14→0x80；byte4 bit4/5/6/7→
        # 0x2/0x4/0x10/0x40）——装载态 bit3 恒 0（FUN_6f715ff0 的 bit3 跳过门不可达）。
        self.flags12 = [
            (0x80 if (x[1] & 0x4000) else 0) | (0x2 if (x[2] & 0x10) else 0)
            | (0x4 if (x[2] & 0x20) else 0) | (0x10 if (x[2] & 0x40) else 0)
            | (0x40 if (x[2] & 0x80) else 0) for x in t]

    def idx(self, c, r):
        return r * self.w + c


def chain(g, cap):
    """FUN_6f726e80/6f727010/6f72d1d0 链（band2/w45 探针同形转录，重算形）。"""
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


CORNER = ((0, 0), (1, 0), (0, 1), (1, 1))
NEAR = ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1))


def strip_ext(name):
    """FUN_6f726570 去扩展名：自尾向首找 '.'，先遇 '\\' 即无扩展名。"""
    i = len(name) - 1
    while i >= 0:
        if name[i] == ".":
            return name[:i]
        if name[i] == BS:
            return name
        i -= 1
    return name


class Cells:
    """格谓词（w45 探针 cliff_rebuild 内联体同形；FUN_6f72e020/6f732fa0/6f726c70/6f72cf30/6f725350）。"""

    def __init__(self, g, ch):
        self.g, self.char = g, ch["char"]

    def is_cliff(self, cx, cy):
        return any(self.char(cx + dx, cy + dy) in ("R", "S") for dx, dy in CORNER)

    def is_complex(self, cx, cy):
        if not self.is_cliff(cx, cy):
            return False
        v = 0
        for c in (self.char(cx, cy + 1), self.char(cx + 1, cy + 1),
                  self.char(cx + 1, cy), self.char(cx, cy)):
            if c == "R":
                v += 1
            elif c == "S":
                v += 2
        return v > 1

    def is_water(self, cx, cy):
        base = self.g.level[self.g.idx(cx, cy)]
        return any(self.g.level[self.g.idx(cx + dx, cy + dy)] != base
                   for dx, dy in ((1, 0), (0, 1), (1, 1)))

    def cliff_variant(self, cx, cy):
        if not (self.is_cliff(cx, cy) and not self.is_complex(cx, cy)):
            return None
        best, high = -1, None
        for ox, oy in NEAR:
            nx, ny = cx + ox, cy + oy
            if not (0 <= nx < self.g.W and 0 <= ny < self.g.H) or not self.is_cliff(nx, ny):
                continue
            for dx, dy in CORNER:
                i = self.g.idx(nx + dx, ny + dy)
                if self.g.level[i] > best:
                    best = self.g.level[i]
                    high = self.g.tile10[i]
        return high

    def water_index(self, cx, cy):
        """FUN_6f725350：(tile=byte10>>4, variant=byte9>>5)；全 0xf0→(0,0)。"""
        g = self.g
        for dx, dy in CORNER:
            i = g.idx(cx + dx, cy + dy)
            if g.tile10[i] != 0xF:
                return g.tile10[i], g.byte9[i] >> 5
        for xx in range(cx - 2, cx + 3):
            for yy in range(cy - 2, cy + 3):
                if 0 <= xx <= g.W and 0 <= yy <= g.H:
                    i = g.idx(xx, yy)
                    if g.tile10[i] != 0xF:
                        return g.tile10[i], g.byte9[i] >> 5
        return 0, 0


def row_slot(col_value):
    """行 +0x128/+0x22c 串槽=FUN_6f6c8330/FUN_6f6df090（asm e0300s，二者仅差列号
    0/1）：取列值后 sprintf("%s\\\\%s", v, v)——「Cliffs」→「Cliffs\\\\Cliffs」。"""
    return "%s%s%s" % (col_value, BS, col_value)


def cliff_name(row_dir, orient):
    s = "".join("L" if c == "R" else c for c in orient)
    return "%s%s%s%s0.mdl" % (DOODADS, BS, row_slot(row_dir), s)


def ramp_name(row_dir, rel, v):
    letters = "".join(chr((ord("A") + rel[k]) & 0xFF) for k in (2, 3, 1, 0))
    return "%s%s%s%d.mdl" % (DOODADS, BS, row_slot(row_dir) + letters, v)


def probe_slot(tile, rel):
    """FUN_6f726570 缓存槽：(l1+1+(l2·3+l3)·3+tile·0x1c)·3+l0
    =3+3·l1+27·l2+9·l3+84·tile+l0（相对层 0..2 域内单射）。"""
    return (rel[1] + 1 + (rel[2] * 3 + rel[3]) * 3 + tile * 0x1C) * 3 + rel[0]


def extension_probe(name):
    """FUN_6f819e50（伪码 e235r）：len−4 起 '.'+'M'+'D'（&0xdf 大小写不敏感）→
    'L'=0/'X'=1；其余=2。"""
    n = len(name)
    i = n - 4
    if i >= 0 and name[i] == "." and (ord(name[i + 1]) & 0xDF) == 0x4D \
            and (ord(name[i + 2]) & 0xDF) == 0x44:
        c = ord(name[i + 3]) & 0xDF
        if c == 0x4C:
            return 0
        if c == 0x58:
            return 1
    return 2


def resolve_tex(mpq, path):
    """FUN_6f6fe6d0：去扩展名→".tga"/".blp" 依次在档。"""
    base = strip_ext(path)
    for ext in (".tga", ".blp"):
        src = mpq.exists(base + ext)
        if src is not None:
            return base + ext, src
    return None, None


def parse_mdx(b):
    """FUN_6f819a80 容器+E-0235 刀1/刀2 子集独立转录（VERS/MODL/TEXS/MTLS/GEOS）。"""
    assert b[:4] == b"MDLX", "not MDLX"
    m = dict(vers=None, name=None, texs=[], mtls=[], geos=[], tags=[])
    p = 4
    while p < len(b):
        tag = b[p:p + 4]
        ln = u32(b, p + 4)
        p += 8
        end = p + ln
        assert end <= len(b)
        m["tags"].append(tag.decode("latin-1"))
        if tag == b"VERS":
            assert ln == 4
            m["vers"] = u32(b, p)
        elif tag == b"MODL":
            assert ln == 0x174
            m["name"] = cstr(b[p:p + 0x50])
        elif tag == b"TEXS":
            assert ln % 0x10C == 0
            for q in range(p, end, 0x10C):
                m["texs"].append((u32(b, q), cstr(b[q + 4:q + 4 + 0x104]), u32(b, q + 0x108)))
        elif tag == b"MTLS":
            q = p
            while q < end:
                incl = u32(b, q)
                mat = dict(prio=u32(b, q + 4), flags=u32(b, q + 8), layers=[])
                r = q + 0xC
                while r < q + incl:
                    assert b[r:r + 4] == b"LAYS"
                    cnt = u32(b, r + 4)
                    r += 8
                    for _ in range(cnt):
                        lincl = u32(b, r)
                        f = struct.unpack_from("<5I", b, r + 4)
                        af = u32(b, r + 0x18)
                        mat["layers"].append((lincl, f[0], f[1], f[2], f[3], f[4], af))
                        r += lincl
                assert r == q + incl
                m["mtls"].append(mat)
                q += incl
        elif tag == b"GEOS":
            q = p
            while q < end:
                incl = u32(b, q)
                gend = q + incl
                gs = dict(vrtx=[], nrms=[], ptyp=[], pcnt=[], pvtx=[], gndx=[],
                          mtgc=[], mats=[], tail=None, band=None, uvas=[])
                r = q + 4
                while r + 8 <= gend:
                    t = b[r:r + 4]
                    cnt = u32(b, r + 4)
                    r += 8
                    if t == b"VRTX" or t == b"NRMS":
                        for _ in range(cnt):
                            gs["vrtx" if t == b"VRTX" else "nrms"].append(
                                struct.unpack_from("<3f", b, r))
                            r += 12
                    elif t in (b"PTYP", b"PCNT", b"MTGC"):
                        for _ in range(cnt):
                            gs[{b"PTYP": "ptyp", b"PCNT": "pcnt", b"MTGC": "mtgc"}[t]].append(u32(b, r))
                            r += 4
                    elif t == b"PVTX":
                        for _ in range(cnt):
                            gs["pvtx"].append(struct.unpack_from("<H", b, r)[0])
                            r += 2
                    elif t == b"GNDX":
                        gs["gndx"] = list(b[r:r + cnt])
                        r += cnt
                    elif t == b"MATS":
                        for _ in range(cnt):
                            gs["mats"].append(u32(b, r))
                            r += 4
                        gs["tail"] = (u32(b, r), u32(b, r + 4), u32(b, r + 8),
                                      struct.unpack_from("<f", b, r + 12)[0],
                                      struct.unpack_from("<3f", b, r + 16),
                                      struct.unpack_from("<3f", b, r + 28))
                        r += 40
                        nb = u32(b, r)
                        r += 4
                        band = []
                        for _ in range(nb):
                            band.append((struct.unpack_from("<f", b, r)[0],
                                         struct.unpack_from("<3f", b, r + 4),
                                         struct.unpack_from("<3f", b, r + 16)))
                            r += 28
                        gs["band"] = band
                    elif t == b"UVAS":
                        for _ in range(cnt):
                            assert b[r:r + 4] == b"UVBS"
                            n = u32(b, r + 4)
                            r += 8
                            gs["uvas"].append([struct.unpack_from("<2f", b, r + k * 8) for k in range(n)])
                            r += n * 8
                    else:
                        raise SystemExit("unknown GEOS sub %r" % t)
                assert r == gend, "GEOS record overrun"
                m["geos"].append(gs)
                q = gend
        p = end
    assert p == len(b), "overran"
    return m


def assemble(m):
    """FUN_6f749c10（asm w44e）：节点三流+绘制组+纹理槽；返回 (nodes, flags)。"""
    flags = dict(nrm_mismatch=0, idx_overrun=0, mat_oob=0, tex_oob=0, uv_oob=0, uv_len=0)
    nodes = []
    for gs in m["geos"]:
        nv = len(gs["vrtx"])
        if len(gs["nrms"]) != nv:
            flags["nrm_mismatch"] += 1
        groups = []
        off = 0
        for i, pt in enumerate(gs["ptyp"]):
            mode = 3 if pt == 4 else (4 if pt == 5 else 0)
            cnt = gs["pcnt"][i] if i < len(gs["pcnt"]) else None
            if cnt is None or off + cnt > len(gs["pvtx"]):
                flags["idx_overrun"] += 1
                cnt = 0 if cnt is None else cnt
            idx = gs["pvtx"][off:off + cnt]
            off += cnt
            groups.append((mode, cnt, idx))
        mi = gs["tail"][0]
        if mi >= len(m["mtls"]):
            flags["mat_oob"] += 1
            slots = []
        else:
            slots = []
            for layer in m["mtls"][mi]["layers"]:
                ti = layer[3]
                if ti >= len(m["texs"]):
                    flags["tex_oob"] += 1
                    continue
                rep, path, _flags = m["texs"][ti]
                uvs = layer[5]           # 层 +0x28（文件第 5 u32）=UV 集 id
                if uvs >= len(gs["uvas"]):
                    flags["uv_oob"] += 1
                    uv = []
                else:
                    uv = gs["uvas"][uvs]
                    if len(uv) < nv:
                        flags["uv_len"] += 1
                slots.append(("P" if path != "" else "D", rep, uvs, path if path != "" else None, uv))
        nodes.append(dict(nv=nv, nrm=len(gs["nrms"]), mat=mi, groups=groups, slots=slots))
    return nodes, flags


def canon_model(name, mdxsha, nodes):
    """跨语言对拍规范串（ASCII；UV 取首/末顶点 f32 位型）。"""
    Ls = ["M %s %s %d" % (name, mdxsha, len(nodes))]
    for i, nd in enumerate(nodes):
        Ls.append("N %d %d %d %d %d" % (i, nd["nv"], nd["nrm"], nd["mat"], len(nd["groups"])))
        for mode, cnt, idx in nd["groups"]:
            Ls.append("g %d %d %s" % (mode, cnt, " ".join(str(x) for x in idx)))
        for kind, rep, uvs, path, uv in nd["slots"]:
            a = uv[0] if uv else (0.0, 0.0)
            z = uv[-1] if uv else (0.0, 0.0)
            Ls.append("t %s %d %d %s %08x %08x %08x %08x"
                      % (kind, rep, uvs, path if path is not None else "-",
                         f32bits(a[0]), f32bits(a[1]), f32bits(z[0]), f32bits(z[1])))
    return "\n".join(Ls) + "\n"


def main():
    dll = open(os.path.join(CORPUS, "Game.dll"), "rb").read()
    got = sha(dll)
    out("# e0300-w44d-model-probe v1（世界渲染 w44④·三图装载链+装配预期值机械生成）")
    out("# Game.dll sha256=%s（基准核对=%s）" % (got, "OK" if got == GAMEDLL_SHA else "MISMATCH"))
    mpq = Mpq()
    src, cslk, csha = mpq.read("TerrainArt" + BS + "CliffTypes.slk")
    cg = parse_slk(cslk)
    cys = sorted(set(y for (_, y) in cg))
    cxs = sorted(set(x for (x, _) in cg))
    chead = {x: cg.get((x, cys[0])) for x in cxs}
    ccol = {}
    for x in cxs:
        ccol.setdefault(chead[x], x)

    def cell(name, y):
        v = cg.get((ccol.get(name), y), "")
        return v.strip('"') if v.startswith('"') else v

    rows = {}
    order = []
    for y in cys[1:]:
        cid = cell("cliffID", y)
        rows[cid] = dict(cm=cell("cliffModelDir", y), rm=cell("rampModelDir", y),
                         tex=cell("texDir", y) + BS + cell("texFile", y) + ".blp")
        order.append(cid)
    out("# CliffTypes.slk effective=%s size=%d sha256=%s rows=%d" % (src, len(cslk), csha, len(rows)))
    out("# cliffModelDir 集合=%s rampModelDir 集合=%s"
        % (sorted(set(r["cm"] for r in rows.values())), sorted(set(r["rm"] for r in rows.values()))))
    out("# 扩展名探针自检：%s" % {
        "a.mdl": extension_probe("a.mdl"), "A.MDX": extension_probe("A.MDX"),
        "a.blp": extension_probe("a.blp")})

    all_models = {}      # name -> dict
    tex_cache = {}
    used_refs = set()

    for label, (kind, srcpath) in MAPS:
        if kind == "cascade":
            msrc = mpq.exists(srcpath)
            assert msrc is not None, srcpath
            blob = mpq.arc(msrc).read_file(srcpath.encode("latin-1"))[0]
        else:
            msrc = "file:" + os.path.basename(srcpath)
            blob = open(srcpath, "rb").read()
        assert blob[:4] in (b"HM3W", b"W3E!"), blob[:4]
        tmp = os.path.join(os.environ.get("TEMP", "."),
                           "w44d_%d_%s" % (os.getpid(), label.replace(" ", "_")))
        with open(tmp, "wb") as f:
            f.write(blob[0x200:])
        m = Arch("map", 0, tmp)
        w3e = m.read_file(b"war3map.w3e")[0]
        m.close()
        os.remove(tmp)
        d = parse_w3e(w3e)
        g = Grid(d)
        ch = chain(g, LAYER_CAP)
        cells = Cells(g, ch)
        ids = [i.decode("latin-1") for i in d["ids"]]
        ref_ids = [i.decode("latin-1") for i in d["refs"]]
        refs = [rows[r] if r in rows else None for r in ref_ids]
        used_refs.update(ref_ids)
        out("")
        out("== %s ==" % label)
        out("map_archive=%s w3e_size=%d w3e_sha256=%s ver=%d letter=%s flag=%d dims=%dx%d"
            % (msrc, len(w3e), sha(w3e), d["ver"], chr(d["letter"]), d["flag"], d["w"], d["h"]))
        out("tileset_ids=%s ref_ids=%s" % (",".join(ids), ",".join(ref_ids)))

        vcache = {}
        vkeys = {}
        reqs = []
        sk = dict(bit3=0, complex=0, orient=0, ref_miss=0, ramp_gate=0, no_model=0, ramp_ref=0)
        bc = (d["w"] - 1 + 3) // 4
        br = (d["h"] - 1 + 3) // 4
        for row in range(br):
            for col in range(bc):
                x0, x1 = col * 4, min(col * 4 + 4, d["w"] - 1)
                y0, y1 = row * 4, min(row * 4 + 4, d["h"] - 1)
                for x in range(x0, x1):
                    for y in range(y0, y1):
                        if g.flags12[g.idx(x, y)] & 8:
                            sk["bit3"] += 1
                            continue
                        if cells.is_cliff(x, y):
                            if cells.is_complex(x, y):
                                sk["complex"] += 1
                                continue
                            orient = [ch["char"](x, y + 1), ch["char"](x + 1, y + 1),
                                      ch["char"](x + 1, y), ch["char"](x, y)]
                            s = "".join(orient)
                            if s not in ORIENT:
                                sk["orient"] += 1
                                continue
                            var = cells.cliff_variant(x, y)
                            var = 0 if var == 0xF else var
                            if var is None or var >= len(refs) or refs[var] is None:
                                sk["ref_miss"] += 1
                                continue
                            reqs.append(("C", x, y, var, ORIENT.index(s),
                                         cliff_name(refs[var]["rm"], s)))
                        elif cells.is_water(x, y):
                            layers = [g.level[g.idx(x + dx, y + dy)] for dx, dy in CORNER]
                            tile, wv = cells.water_index(x, y)
                            mn, mx = min(layers), max(layers)
                            if mx - mn > 2:
                                mx = mn + 2
                                layers = [min(l, mx) for l in layers]
                            if mx == mn or mx > LAYER_CAP:
                                sk["ramp_gate"] += 1
                                continue
                            rel = [l - mn for l in layers]
                            slot = probe_slot(tile, rel)
                            key = (tile, tuple(rel))
                            if slot in vcache:
                                if vkeys[slot] != key:
                                    vkeys.setdefault(("collide", slot), vkeys[slot])
                                cnt = vcache[slot]
                            else:
                                cnt = 0
                                if tile < len(refs) and refs[tile] is not None:
                                    for v in range(4):
                                        nm = ramp_name(refs[tile]["cm"], rel, v)
                                        if mpq.exists(nm) is not None:
                                            cnt += 1
                                        elif mpq.exists(strip_ext(nm) + ".mdx") is not None:
                                            cnt += 1
                                        else:
                                            break
                                vcache[slot] = cnt
                                vkeys[slot] = key
                            if cnt == 0:
                                sk["no_model"] += 1
                                continue
                            if tile >= len(refs) or refs[tile] is None:
                                sk["ramp_ref"] += 1
                                continue
                            vsel = wv % cnt
                            reqs.append(("R", x, y, tile, tuple(rel), vsel,
                                         ramp_name(refs[tile]["cm"], rel, vsel)))

        cliff_n = sum(1 for r in reqs if r[0] == "C")
        out("requests cliff=%d ramp=%d skips=%s"
            % (cliff_n, len(reqs) - cliff_n, dict(sorted(sk.items()))))
        out("distinct names cliff=%d ramp=%d"
            % (len(set(r[-1] for r in reqs if r[0] == "C")),
               len(set(r[-1] for r in reqs if r[0] == "R"))))
        lines = []
        for r in reqs:
            if r[0] == "C":
                lines.append("C %d %d %s" % (r[1], r[2], r[5]))
            else:
                lines.append("R %d %d %d %s %d %s"
                             % (r[1], r[2], r[3], "".join(str(v) for v in r[4]), r[5], r[6]))
        out("request_sha256=%s" % sha(("\n".join(lines) + "\n").encode("ascii")))
        for ln in lines[:16]:
            out("  first16 %s" % ln)
        coll = sorted((k[1], v, vkeys[k]) for k in vkeys if isinstance(k, tuple) and k[0] == "collide")
        out("variant_cache slots=%d distinct_keys=%d collisions=%d %s"
            % (len(vcache), len(set(v for k, v in vkeys.items() if not (isinstance(k, tuple)))),
               len(coll), coll[:6]))
        cnts = {}
        for v in vcache.values():
            cnts[v] = cnts.get(v, 0) + 1
        out("variant_count_hist=%s" % dict(sorted(cnts.items())))

        # 池（FUN_6f748610+FUN_6f81ab30）：首请求序
        pool = []
        seen = set()
        for r in reqs:
            if r[-1] not in seen:
                seen.add(r[-1])
                pool.append(r[-1])
        stats = dict(loaded=0, missing=0, text=0, badext=0, asm_flags=dict(
            nrm_mismatch=0, idx_overrun=0, mat_oob=0, tex_oob=0, uv_oob=0, uv_len=0),
            nodes=0, groups=0, slots=0)
        slot_kinds = {}
        ptyps = {}
        for nm in pool:
            pr = extension_probe(nm)
            if pr == 2:
                stats["badext"] += 1          # FUN_6f81b6d0 失败支
                continue
            target = nm[:-1] + "x" if pr == 0 else nm
            if mpq.exists(target) is None:
                # '.mdl' 改尾失败→还原原名重开=文本路（FUN_6f81ad30，声明不实现）
                stats["text" if mpq.exists(nm) is not None else "missing"] += 1
                continue
            s, data, h = mpq.read(target)
            stats["loaded"] += 1
            mm = parse_mdx(data)
            nodes, fl = assemble(mm)
            for k in fl:
                stats["asm_flags"][k] += fl[k]
            stats["nodes"] += len(nodes)
            stats["groups"] += sum(len(nd["groups"]) for nd in nodes)
            stats["slots"] += sum(len(nd["slots"]) for nd in nodes)
            for nd in nodes:
                for mode, cnt, _idx in nd["groups"]:
                    ptyps[mode] = ptyps.get(mode, 0) + 1
                for kind, rep, _uvs, _p, _uv in nd["slots"]:
                    slot_kinds[(kind, rep)] = slot_kinds.get((kind, rep), 0) + 1
            canon = canon_model(nm, h, nodes)
            rec = all_models.setdefault(nm, dict(sha=sha(canon.encode("ascii")),
                                                 verts=sum(nd["nv"] for nd in nodes),
                                                 groups=sum(len(nd["groups"]) for nd in nodes),
                                                 nodes=len(nodes),
                                                 slots=sum(len(nd["slots"]) for nd in nodes),
                                                 src=s, size=len(data), mdxsha=h,
                                                 vers=mm["vers"], tags=mm["tags"]))
            assert rec["sha"] == sha(canon.encode("ascii")), "pool mismatch " + nm
        out("pool distinct=%d stats=%s" % (len(pool), dict(sorted(stats.items()))))
        out("group_mode_hist=%s slot_kind_hist=%s"
            % (dict(sorted(ptyps.items())), dict(sorted(slot_kinds.items()))))
        # ref 行组合纹理（FUN_6f725bc0→FUN_6f6fe6d0(1,1)）
        for ri, rid in enumerate(ref_ids):
            if rid not in rows:
                out("ref[%d]=%s ROW-MISSING" % (ri, rid))
                continue
            path = rows[rid]["tex"]
            if path not in tex_cache:
                hit, tsrc = resolve_tex(mpq, path)
                if hit is None:
                    tex_cache[path] = (None, None, None, None)
                else:
                    _s, data, h = mpq.read(hit)
                    tex_cache[path] = (hit, tsrc, len(data), h)
            out("ref[%d]=%s cm=%s rm=%s tex=%s -> %s"
                % (ri, rid, rows[rid]["cm"], rows[rid]["rm"], path, tex_cache[path]))

    out("")
    out("== 全局模型池（三图并集，按名排序）==")
    out("global_distinct_models=%d" % len(all_models))
    for nm in sorted(all_models):
        r = all_models[nm]
        out("model name=%s canon_sha256=%s nodes=%d verts=%d groups=%d slots=%d "
            "src=%s size=%d mdx_sha256=%s vers=%s tags=%s"
            % (nm, r["sha"], r["nodes"], r["verts"], r["groups"], r["slots"],
               r["src"], r["size"], r["mdxsha"], r["vers"], ",".join(r["tags"])))
    gcanon = "\n".join("%s %s" % (nm, all_models[nm]["sha"]) for nm in sorted(all_models)) + "\n"
    out("global_model_canon_sha256=%s" % sha(gcanon.encode("ascii")))
    out("used_ref_ids=%s" % ",".join(sorted(used_refs)))

    text = "\n".join(L) + "\n"
    h = sha(text.encode("utf-8"))
    print(text + "# probe_output_sha256=%s" % h)
    if "--check" in sys.argv:
        prev = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                            "summaries", "e0300-w44d-model-probe.txt")
        if os.path.exists(prev):
            old = open(prev, encoding="utf-8").read()
            same = old.split("# probe_output_sha256=")[-1].strip() == h
            print("DOUBLE-RUN:", "ALL-MATCH" if same else "MISMATCH")
            return 0 if same else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
