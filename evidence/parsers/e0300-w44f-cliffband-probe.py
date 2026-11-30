#!/usr/bin/env python -I
# -*- coding: utf-8 -*-
"""e0300-w44f-cliffband-probe.py v1 — 世界渲染 w44⑥ 消费窗语料探针（cliff 带／字母码路带的放置·变换·吸附·发射流）。

目的：E-0300 增补八 E 节 1–8（写码窗只认该节）在任务书三图（Booty Bay／Lost Temple／DotA v6.83d）真档上的
预期值机械生成——供 Rust 套件 `render_terrain_cliff_band` 钉值转录（不手算）。本探针与 Rust 互为外部真值。

身份：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（首步不符即停）。
确定性：固定三图/固定算法/无时间戳（临时文件名带 pid 即删）；双跑输出逐字节同（--check 对摘要档）。
只读盘面；不碰共享桥；不启动/不 attach 任何进程。

复用件（import，不改）：
  e0300-w44d-model-probe  Mpq／parse_slk／parse_w3e／Grid／chain（角字符链）／Cells（格谓词）／cliff_name／
                          ramp_name／strip_ext／resolve_tex／parse_mdx／assemble（FUN_6f749c10）——w44④ 装载链
                          与增补八 asm 对账一致的件（对账表见 e0300.md 消费注记七）
  e0300-w44e-f32model     Py 逐运算 f32 算术＋矩阵原语（rot_matrix／mat_mul／translate／rotate_into／xform）＋
                          snap_gate／write_back／bilinear——w44⑤ 对符号执行式求值位级对拍 474 项全同的位级模型
  e0300-w44e-zero         load_img（Game.dll 身份核对＋PE 映射）／word／f_of——常量与静态表直读

转录面（E-0300 增补八 A／B 节，判读 asm 先行）：
  E1 格记录解码   rec0=X9<<23|h14|Y10<<14（FUN_6f733490 循环内逐角量化，E-0249 事实D 勘正 5）；
                  x=f32((rec0>>9)&0x7fc000|0x47800000)−98304.0、y=f32(rec0&0x7fc000|0x47800000)−98304.0、
                  z=f32(((rec0&0x3fff)|0x22c000)<<9)−6144.0；层=byte10&0xf；格键=rec1&0x3ffff；
                  法线载荷=rec+0x10（三 f32；源=装载尾部法线刷新环 FUN_6f73cd30→FUN_6f71f570，E-0298 六期 T）
  E2 世界→格      FUN_6f722900：col/row=cvttss2si((x−ctx[0xc8])×1/128／(y−ctx[0xc4])×1/128)；无符号
                  col>W∨row>H→−1；返 records[(W+1)·row+col].rec1&0x3ffff（格键，非记录下标）；
                  ctx[0xc8]/[0xc4]=世界 x/y 下界=w3e 头原点（E-0268 面④／E-0249 事实D）
  E3 条目生成     w44④ 装载链同形枚举（自检：请求序 sha256==已登记 w44d 摘要钉值）；H/L 码路条目
                  {+0=y,+4=x,+8=y+F14,+0xc=x+F10,+0x10=1}；字母码路 {y,x,y,x,+0x10=0}；放置时方位下标按
                  FUN_6f733040 重算（四角字符线性匹配方位表）
  E4 放置原点     H/L：FUN_6f742080——四角层 min；pos.x=f32(F8)×128.0+(Xf−98304.0)、
                  pos.y=f32(Fc)×128.0+(Yf−98304.0)；字母：FUN_6f73f610——FUN_6f726380 矩形层号 min
                  （min 初值 cap；asm 无行列钳位）；pos.x=Xf−98304.0、pos.y=Yf−98304.0；两路
                  pos.z=f32(min)×128.0+DAT_6fbede6c(=128.0×−2.0)、角=(π/180)f32×(−90.0)f32
  E5 变换         FUN_6f73e130：Mv=恒等→恒等→平移写入→绕轴旋转（this:=FUN_6f1ab770(this,R)）；
                  顶点 v·Mv（含平移）；法线旗≠0 时 Mn=恒等→绕轴旋转，法线 n·Mn（就地累次旋转、无原始副本）
  E6 吸附         FUN_6f714650→FUN_6f714520→FUN_6f72c2f0：格键→(row,col)=(idx/(W+1), idx%(W+1))→四角
                  （dx/dy@0x6fa583c4/d4 钳 [0,W]/[0,H]）→高度=FUN_6f7279d0(rec,4)（基面＋附加层：空集形态恒 0）
                  →原点=records[(W+1)·row+col]→近角门 a<4∧c<4→双线性 z（门 [−0.001,1.001]，NaN 过门）
                  →snap 时法线混合归一→回写门 ε=2⁻²²（eps>|新−旧| 不回写）
  E7 重放置       静态装载态无触发（脏位 bit0 运行期置位）；本探针以「旗=0 重放置」复跑自检：位置自原始副本
                  重置、重变换、重吸附后与首次逐位相同；法线不动
  E8 绘制形       cliff 纹理面 FUN_6f736c20（未上传支：逐节点逐纹理槽绑定→本槽首次发射顶点流→画该节点
                  全部组→本槽发射过则结束批发射；统计桶 0）；类型纹理 FUN_6f725bc0（行 +0x24→FUN_6f6fe6d0
                  〔第二参=旗标指针，值=(类型号&~0x2e)|0x11，E-0252 事实③〕；失败→缺省纯色桶 色类 2／α下标3）
                  →FUN_6f748380 替换 0xb；阴影投影 pass FUN_6f737500 的节点段（UV=节点+0x64；统计桶 2、
                  conv 0、转发参 −1）——其阴影纹理对象与块级 quad 源=结构化 Unsupported 占位

规范串（ASCII；Rust 侧 `canonical_*` 同形——改其一定改其二）：
  geom  B <块列> <块行> ／ E <条目序> <hl|letter> <x> <y> <方位下标|-> <变体|tile> <模型名> ／
        T <节点序> <顶点数> <px:08x> <py:08x> <pz:08x> <角:08x> ／
        V <节点序> <顶点序> <x y z nx ny nz 各:08x>（变换后、吸附前）／
        S <节点序> <顶点序> <x y z nx ny nz 各:08x> <回写 0|1>（吸附后）
        geom_post=B/E/T/V 行；geom_final=B/E/T/S 行（块行主序、条目生成序）
  plan  P cliff ／ L <块序>（FUN_6f73a830）／ K <条目序> ／ F 0／F 2（FUN_6f0e38e0／6f0e38d0）／
        B <节点序> <槽序> <纹理键>（FUN_6f704950）／ E <节点序> <槽序> <顶点数>（FUN_6f0e35b0，步长 12/12/8）／
        D <节点序> <槽序> <组序> <mode> <count> 0 0（FUN_6f705090：桶 0、conv 0）／
        X <节点序> <槽序>（FUN_6f0e3670）／ U skirt <条目序>（FUN_6f736d50＝Unsupported 占位）
        纹理键：R:<开档名>＝Resolved／D:<色 dword:08x>＝缺省纯色桶
  shadow P shadow ／ L <块序>（FUN_6f737500）／ U shadow-texture <块序>／ U block-quad <块序>／
        N <条目序> <节点序> <顶点数>（FUN_6f0e35b0：UV=节点+0x64）／
        G <条目序> <节点序> <组序> <mode> <count> 2 0 -1 ／ X <条目序> <节点序>

用法: python -I -X utf8 e0300-w44f-cliffband-probe.py [--write | --check]
  --write  自检全过后把输出写入 evidence/summaries/e0300-w44f-cliffband-probe.txt
  --check  与在档摘要比对输出 sha256（DOUBLE-RUN: ALL-MATCH）
"""
import copy
import hashlib
import importlib.util
import math
import os
import re
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")   # python -I 忽略 PYTHONIOENCODING：显式 UTF-8
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


W44D = _load("e0300-w44d-model-probe")
FM = _load("e0300-w44e-f32model")
Z = _load("e0300-w44e-zero")


class PyI(FM.Py):
    """f32model.Py 的 IEEE 除法形：÷0 不抛异常（±inf／NaN），其余运算同 Py。
    吸附法线混合在「四角法线载荷全零」时 len2=0——引擎 divss 得 +inf、0·inf=NaN。"""

    name = "python-struct-ieee"

    @staticmethod
    def div(a, b):
        if b == 0.0:
            if a != a or a == 0.0:
                return float("nan")
            return math.copysign(float("inf"), a) * math.copysign(1.0, b)
        return f32(a / b)


Py = PyI
f32 = FM.f32
bits = FM.bits

LAYER_CAP = 15                       # ctx+0x988 声明值（入口既有口径；层号≤15 域内不敏感）
DX = (0, 1, 0, 1)                    # @0x6fa583c4
DY = (0, 0, 1, 1)                    # @0x6fa583d4
ORIENT_VA = 0x6FA58408               # 16×0x18 {code[4], 镜像串[4], F8, Fc, F10, F14}
S_TYPE_VA = 0x6FA59590               # 8×i32
COLOR_TABLE_VA = 0x6FB6A558          # 22 dword（下标=色类 c）
ALPHA_TABLE_VA = 0x6FA54518          # 4 byte（下标 t）
W44D_SUMMARY = ROOT / "evidence" / "summaries" / "e0300-w44d-model-probe.txt"
W44E_SUMMARY = ROOT / "evidence" / "summaries" / "e0300-w44e-matrix-probe.txt"
OUT_SUMMARY = ROOT / "evidence" / "summaries" / "e0300-w44f-cliffband-probe.txt"

L = []


def out(s=""):
    L.append(s)


def sha(b):
    return hashlib.sha256(b).hexdigest()


def hx(v):
    return "%08x" % bits(v)


def hxs(vs):
    return " ".join(hx(v) for v in vs)


def text_sha(s):
    return sha(s.encode("ascii"))


CHECKS = []


def chk(label, ok):
    CHECKS.append((label, bool(ok)))
    out("  [%s] %s" % ("OK" if ok else "FAIL", label))


def sha_file(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def signed(w):
    return w - (1 << 32) if w & 0x80000000 else w


# ── Game.dll 常量与静态表（直读；位型入摘要） ──
img = Z.load_img()                   # sha256 不符即 SystemExit


def cf(va):
    return Z.f_of(Z.word(img, va))


CONST_VA = [
    (0x6FB6A66C, "π/180"), (0x6FA59560, "−90.0"), (0x6FB6A6A4, "128.0"), (0x6FA59554, "98304.0"),
    (0x6FA59548, "6144.0"), (0x6F952108, "1/128"), (0x6FA59558, "K1"), (0x6FA5952C, "K2"),
    (0x6F9618B0, "4.0"), (0x6F95A884, "eps"), (0x6F95D54C, "thunk 乘数"), (0x6FA5954C, "量化偏置"),
    (0x6FB6A674, "512.0"),
]
EXPECT_BITS = {
    "π/180": 0x3C8EFA35, "−90.0": 0xC2B40000, "128.0": 0x43000000, "98304.0": 0x47C00000,
    "6144.0": 0x45C00000, "1/128": 0x3C000000, "K1": 0xBA83126F, "K2": 0x3F8020C5, "4.0": 0x40800000,
    "eps": 0x34800000, "thunk 乘数": 0xC0000000, "量化偏置": 0x47000000, "512.0": 0x44000000,
}
EXPECT_ORIENT_OFFSETS = [(0, 0), (-1, 0), (0, 0), (-1, 0), (0, -1), (0, 0), (0, -1), (0, 0),
                         (0, 0), (-1, 0), (0, 0), (-1, 0), (0, -1), (0, 0), (0, -1), (0, 0)]   # I-N-3 (F8,Fc)

K = {}
ORIENT = []            # (code, F8, Fc, F10, F14)
ORIENT_CODES = []
S_TYPE = []
DEFAULT_COLOR = None


def read_statics():
    global DEFAULT_COLOR
    for va, nm in CONST_VA:
        K[nm] = cf(va)
    K["DAT_6fbede6c"] = Py.mul(K["128.0"], K["thunk 乘数"])      # 初始化 thunk 0x6f017bb0：128.0f×(−2.0f)
    K["角"] = Py.mul(K["π/180"], K["−90.0"])
    for i in range(16):
        base = ORIENT_VA + i * 0x18
        o = img.va2off(base)
        code = img.data[o:o + 4].decode("latin-1")
        f = [signed(Z.word(img, base + k)) for k in (0x08, 0x0C, 0x10, 0x14)]
        ORIENT.append((code, f[0], f[1], f[2], f[3]))
        ORIENT_CODES.append(code)
    S_TYPE.extend(struct.unpack("<i", struct.pack("<I", Z.word(img, S_TYPE_VA + 4 * i)))[0]
                  for i in range(8))
    color = Z.word(img, COLOR_TABLE_VA + 8)                       # c=2
    alpha = img.data[img.va2off(ALPHA_TABLE_VA) + 3]              # t=3
    DEFAULT_COLOR = (color & 0x00FFFFFF) | (alpha << 24)           # FUN_6f703460：第 4 字节换成 α 表[t]


def type_flags(type_no):
    """FUN_6f725bc0：`FUN_6f6fe6d0` 的旗标指针值 `(类型号 & ~0x2e) | 0x11`（E-0252 事实③：EDX≠0→flags=*EDX）。"""
    return (type_no & 0xFFFFFFD1) | 0x11


# ── E1 格记录（装载形 0x1c 记录的消费域子集） ──

def quant(offset, origin):
    """FUN_6f733490 循环内单轴量化（E-0300 增补四 P；与 Rust quantize_corner_axis 同序）：
    trunc(((f32(offset)×128.0 + origin) + 32768.0) × 1/128)。"""
    v = Py.add(Py.add(Py.mul(f32(float(offset)), K["128.0"]), origin), K["量化偏置"])
    v = Py.mul(v, K["1/128"])
    if v != v or abs(v) >= 2.0 ** 63:      # FUN_6f7712e0 的 NaN/±inf 门与越界阈（Rust i64::MIN 同形）
        return 0x80000000
    return int(v) & 0xFFFFFFFF             # 向零截断，调用方取低 dword


class Records:
    """ctx+0xe4 记录数组：rec0／rec1（装载态）＋层号；W/H=ctx+0xb4/+0xb8；origin=ctx+0xc8/+0xc4。"""

    def __init__(self, d):
        self.w, self.h = d["w"], d["h"]
        self.W, self.H = d["w"] - 1, d["h"] - 1
        self.origin = d["origin"]
        self.g = W44D.Grid(d)
        self.rec0 = []
        self.key = []
        for i, (short_a, short_b, _flag, _byte9, _byte10) in enumerate(d["tiles"]):
            row, col = divmod(i, self.w)
            x9 = quant(col, self.origin[0])
            y10 = quant(row, self.origin[1])
            self.rec0.append((((((x9 << 23) | (short_a & 0x3FFF)) & 0xFF803FFF) | (y10 << 14))) & 0xFFFFFFFF)
            self.key.append((((short_b << 18) & 0xFFFFFFFF) | (i & 0x3FFFF)) & 0x3FFFF)

    def idx(self, c, r):
        return r * self.w + c

    def x(self, i):
        return Py.sub(Z.f_of(((self.rec0[i] >> 9) & 0x7FC000) | 0x47800000), K["98304.0"])

    def y(self, i):
        return Py.sub(Z.f_of((self.rec0[i] & 0x7FC000) | 0x47800000), K["98304.0"])

    def z(self, i):
        """FUN_6f7279d0 旗=4 的基面项（附加层=空集形态恒 0，w43① 闭合口径）。"""
        return Py.sub(Z.f_of(((self.rec0[i] & 0x3FFF) | 0x22C000) << 9), K["6144.0"])

    def layer(self, i):
        return self.g.level[i]


# ── 法线载荷（装载尾部刷新环；与 Rust terrain_normal::loadtail_normal_pass 同序） ──

def build_normals(rec, ch, cap):
    g = rec.g
    w, h = rec.w, rec.h
    char = ch["char"]
    memo_st = {}
    s_add = {0: Py.mul(K["128.0"], 0.25), 1: Py.mul(K["128.0"], 0.75), 2: Py.mul(K["128.0"], 0.5)}

    def stype(c, r):
        """FUN_6f71cc30（'S' 三型）；只在 char=='S'（kind==2）时求值。"""
        k = (c, r)
        if k in memo_st:
            return memo_st[k]
        res = -1
        nb_ok = 0 <= c - 1 and c + 1 <= rec.W and 0 <= r - 1 and r + 1 <= rec.H   # 3×3 邻域任一空→−1
        if nb_ok:
            cs = [char(c + dx, r + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)]   # 列主序 (dx+1)*3+(dy+1)
            corners = [cs[0], cs[2], cs[6], cs[8]]
            nl, nh = corners.count("L"), corners.count("H")

            def last_of(v):
                return max([i for i in range(4) if corners[i] == v] or [-1])

            if nl == 1 and nh == 3:
                ll = last_of("L")
                a, b = S_TYPE[2 * ll], S_TYPE[2 * ll + 1]
                if cs[1 + 3 * a] == "R" and cs[3 + b] == "R" and cs[7 - 3 * a] == "H":
                    res = 1 if cs[5 - b] == "H" else -1
            elif nl == 2 and nh == 2:
                ll = last_of("L")
                a, b = S_TYPE[2 * ll], S_TYPE[2 * ll + 1]
                if cs[8 - 3 * a - b] == "L" and cs[1] == "R" and cs[7] == "R" and cs[3] == "R" and cs[5] == "R":
                    res = 2
            elif nl == 3 and nh == 1:
                lh = last_of("H")
                a, b = S_TYPE[2 * lh], S_TYPE[2 * lh + 1]
                if cs[1 + 3 * a] == "R" and cs[3 + b] == "R" and cs[7 - 3 * a] == "L":
                    res = 0 if cs[5 - b] == "L" else -1
        memo_st[k] = res
        return res

    def addendum(c, r):
        """FUN_6f726f10（高度读出站第三参 PUSH 0 ⇒ 'H' 档 0）。"""
        t = char(c, r)
        if t == "R":
            return 64.0
        if t == "S":
            return s_add.get(stype(c, r), 0.0)
        return 0.0

    n = w * h
    z_full = []
    for i in range(n):
        c, r = i % w, i // w
        z = rec.z(i)
        z = Py.add(z, Py.add(Py.mul(f32(float(g.level[i])), K["128.0"]), K["DAT_6fbede6c"]))
        z_full.append(Py.add(z, addendum(c, r)))

    def corner_normal(base, a, b, c, d):
        """FUN_6f71f570（E-0298 六期 T；cliff 门=基记录 +0xc bit1）。"""
        gate = g.cliff[base]

        def wa(i, other):
            z = rec.z(i)
            if gate:
                z = Py.add(z, z_full[other if g.cliff[other] else base])
            return z

        dx = Py.sub(rec.x(b), rec.x(a))
        dy = Py.sub(rec.y(c), rec.y(d))
        dzx = Py.sub(wa(b, a), wa(a, b))
        dzy = Py.sub(wa(c, d), wa(d, c))
        nx = Py.mul(-dy, dzx)
        ny = Py.mul(-dx, dzy)
        nz = Py.mul(dx, dy)
        inv = Py.div(1.0, Py.sqrt(Py.add(Py.add(Py.mul(ny, ny), Py.mul(nx, nx)), Py.mul(nz, nz))))
        return [Py.mul(nx, inv), Py.mul(ny, inv), Py.mul(nz, inv)]

    normals = [[0.0, 0.0, 0.0] for _ in range(n)]
    zero = 0
    non256 = 0
    for r in range(h):
        for c in range(w):
            if c == 0 or r == 0 or c + 1 >= w or r + 1 >= h:     # 边界角：邻域越界=跳过刷新（零初值）
                zero += 1
                continue
            # 装载形态不变量（terrain_normal.rs 模块文档）：相邻角 X9/Y10 恒差 1 ⇒ 内部角 dx≡dy≡256。
            if (rec.x(rec.idx(c + 1, r)) - rec.x(rec.idx(c - 1, r)) != 256.0
                    or rec.y(rec.idx(c, r + 1)) - rec.y(rec.idx(c, r - 1)) != 256.0):
                non256 += 1
            normals[rec.idx(c, r)] = corner_normal(rec.idx(c, r), rec.idx(c - 1, r), rec.idx(c + 1, r),
                                                   rec.idx(c, r + 1), rec.idx(c, r - 1))
    return normals, zero, non256


# ── E2 世界→格 ──

def cvtt(v):
    """cvttss2si r32：向零截断；NaN／越界＝整数不定值 0x80000000。"""
    if v != v or v >= 2147483648.0 or v < -2147483648.0:
        return -2147483648
    return math.trunc(v)


# ── E4 放置 ──

def rect_layer_range(rec, rect, cap):
    """FUN_6f726380：矩形 {r0,c0,r1,c1} 闭区间逐格 FUN_6f7262b0（四角层 min/max）；列外环、行内环；
    min 初值 cap、max 初值 0。asm 无行列钳位——越界格=引擎越界读，返 None（结构化拒）。"""
    r_lo, r_hi = min(rect[0], rect[2]), max(rect[0], rect[2])
    c_lo, c_hi = min(rect[1], rect[3]), max(rect[1], rect[3])
    lo, hi = cap, 0
    for c in range(c_lo, c_hi + 1):
        for r in range(r_lo, r_hi + 1):
            if not (0 <= c < rec.W and 0 <= r < rec.H):
                return None
            a = [rec.layer(rec.idx(c, r)), rec.layer(rec.idx(c + 1, r)),
                 rec.layer(rec.idx(c, r + 1)), rec.layer(rec.idx(c + 1, r + 1))]
            lo = min(lo, min(a))
            hi = max(hi, max(a))
    return lo, hi


def clone_nodes(model):
    """FUN_6f748610→FUN_6f749c10 的每请求新节点链（原始位置 +0x34、工作位置 +0x44=副本、法线 +0x54）。"""
    return [dict(nv=x["nv"], groups=x["groups"], slots=x["slots"],
                 raw=[list(v) for v in x["vrtx"]], working=[list(v) for v in x["vrtx"]],
                 normals=[list(v) for v in x["nrms"]], wflag=[0] * x["nv"], pflag=[0] * x["nv"])
            for x in model]


def place_transform(rec, entry, flag):
    """E4＋E5：FUN_6f742080／FUN_6f73f610 的放置段＋FUN_6f73e130。就地改写 entry['nodes']。
    返回放置结果 dict(pos, angle, orient, min_layer) 或 None（方位表不中=不放置即返）。"""
    nodes = entry["nodes"]
    x, y = entry["x"], entry["y"]
    if entry["kind"] == "hl":
        # FUN_6f733040(col=x,row=y)：FUN_6f72e020 门＋FUN_6f726e20 方位串＋方位表线性匹配
        if not entry["cells"].is_cliff(x, y):
            return None
        s = "".join([entry["char"](x, y + 1), entry["char"](x + 1, y + 1),
                     entry["char"](x + 1, y), entry["char"](x, y)])
        if s not in ORIENT_CODES:
            return None
        idx = ORIENT_CODES.index(s)
        code, f8, fc, _f10, _f14 = ORIENT[idx]
        # 四角层 min：(row+1,col)、(row+1,col+1)、(row,col+1)、(row,col)
        j1 = rec.idx(x, y + 1)
        j2 = rec.idx(x + 1, y + 1)
        j3 = rec.idx(x + 1, y)
        j4 = rec.idx(x, y)
        min_l = min(rec.layer(j1), rec.layer(j2), rec.layer(j3), rec.layer(j4))
        rec0 = rec.rec0[j4]
        xf = Z.f_of(((rec0 >> 9) & 0x7FC000) | 0x47800000)
        yf = Z.f_of((rec0 & 0x7FC000) | 0x47800000)
        pos_x = Py.add(Py.mul(f32(float(f8)), K["128.0"]), Py.sub(xf, K["98304.0"]))
        pos_y = Py.add(Py.mul(f32(float(fc)), K["128.0"]), Py.sub(yf, K["98304.0"]))
        orient = idx
    else:
        rng = rect_layer_range(rec, entry["rect"], LAYER_CAP)
        if rng is None:
            return "RANGE"
        min_l = rng[0]
        rec0 = rec.rec0[rec.idx(x, y)]
        pos_x = Py.sub(Z.f_of(((rec0 >> 9) & 0x7FC000) | 0x47800000), K["98304.0"])
        pos_y = Py.sub(Z.f_of((rec0 & 0x7FC000) | 0x47800000), K["98304.0"])
        orient = None
    pos = [pos_x, pos_y, Py.add(Py.mul(f32(float(min_l)), K["128.0"]), K["DAT_6fbede6c"])]
    # FUN_6f73e130：逐节点 +0x34→+0x44（+0x30 个）；顶点以 Mv 变换；法线旗≠0 时法线以 Mn 变换
    mv, mn = FM.build_matrices(Py, pos, K["角"], (0.0, 0.0, 1.0), 1)
    for nd in nodes:
        nd["working"] = [FM.xform(Py, mv, v) for v in nd["raw"]]
        if flag:
            nd["normals"] = [FM.xform(Py, mn, v) for v in nd["normals"]]
    return dict(pos=pos, angle=K["角"], orient=orient, min_layer=min_l)


# ── E6 吸附 ──

def snap_entry(rec, normals, entry, flag):
    """FUN_6f714650→FUN_6f714520→FUN_6f72c2f0：逐节点逐顶点，就地改写 z／法线。
    返回计数 dict(vertices, near, written, gate_miss, oob, boundary_payload)。
    boundary_payload：snap 顶点的四角载荷含全零占位（边界角法线=装载尾部刷新环跳过的零初值；
    引擎缺省槽值未逐指令，E-0298 六期 T 沿留）——该顶点法线=继承未决，规范串打 `?`。"""
    st = dict(vertices=0, near=0, written=0, gate_miss=0, oob=0, boundary_payload=0)
    W_, H_ = rec.W, rec.H
    n_rec = len(rec.rec0)
    for nd in entry["nodes"]:
        for i in range(nd["nv"]):
            st["vertices"] += 1
            nd["pflag"][i] = 0
            pos = nd["working"][i]
            col = cvtt(Py.mul(Py.sub(pos[0], rec.origin[0]), K["1/128"]))
            row = cvtt(Py.mul(Py.sub(pos[1], rec.origin[1]), K["1/128"]))
            if (col & 0xFFFFFFFF) > W_ or (row & 0xFFFFFFFF) > H_:
                st["oob"] += 1        # FUN_6f722900 返 −1：引擎无防护→无符号除得巨行号（越界读）＝本探针记越界、不吸
                continue
            key = rec.key[row * (W_ + 1) + col]
            if key >= n_rec:
                st["oob"] += 1        # 格键非记录下标域：同上
                continue
            row2, col2 = key // (W_ + 1), key % (W_ + 1)
            heights, loads = [], []
            for k in range(4):
                cc, rr = col2 + DX[k], row2 + DY[k]
                if (cc & 0xFFFFFFFF) > W_:
                    cc = W_ if cc >= 0 else 0
                if (rr & 0xFFFFFFFF) > H_:
                    rr = H_ if rr >= 0 else 0
                j = rec.idx(cc, rr)
                heights.append(rec.z(j))     # FUN_6f7279d0(rec, 4)：基面＋附加层（空集形态恒 0）
                loads.append(normals[j])
            j0 = rec.idx(col2, row2)
            origin = (rec.x(j0), rec.y(j0), rec.z(j0))
            io = [Py.sub(pos[0], origin[0]), Py.sub(pos[1], origin[1]), pos[2]]
            snap, _a, _c = FM.snap_gate(Py, io[0], io[1], 1 if flag else 0, K["128.0"], K["4.0"])
            new_z, nnew, gate = FM.bilinear(Py, io, heights, snap, loads, K["K1"], K["K2"], K["1/128"])
            if not gate:
                st["gate_miss"] += 1
            if snap:
                st["near"] += 1
                if gate and any(p == [0.0, 0.0, 0.0] for p in loads):
                    st["boundary_payload"] += 1
                    nd["pflag"][i] = 1
            written, _diff = FM.write_back(Py, pos[2], new_z, K["eps"])
            if written:
                pos[2] = new_z
                st["written"] += 1
            nd["wflag"][i] = 1 if written else 0
            if nnew is not None:
                nd["normals"][i] = list(nnew)
    return st


# ── E3 枚举（w44d 探针 main 同形；块序行主序、块内 x 外环 y 内环） ──

def enumerate_requests(rec, refs, mpq):
    g, cells, char = rec.g, rec.cells, rec.char
    reqs = []
    sk = dict(bit3=0, complex=0, orient=0, ref_miss=0, ramp_gate=0, no_model=0)
    bc = (rec.w - 1 + 3) // 4
    br = (rec.h - 1 + 3) // 4
    vcache = {}
    for row in range(br):
        for col in range(bc):
            x0, x1 = col * 4, min(col * 4 + 4, rec.w - 1)
            y0, y1 = row * 4, min(row * 4 + 4, rec.h - 1)
            for x in range(x0, x1):
                for y in range(y0, y1):
                    if g.flags12[g.idx(x, y)] & 8:          # FUN_6f715ff0：角 +0xc bit3 置位跳过（装载态恒 0）
                        sk["bit3"] += 1
                        continue
                    if cells.is_cliff(x, y):
                        if cells.is_complex(x, y):
                            sk["complex"] += 1
                            continue
                        s = "".join([char(x, y + 1), char(x + 1, y + 1), char(x + 1, y), char(x, y)])
                        if s not in ORIENT_CODES:
                            sk["orient"] += 1
                            continue
                        var = cells.cliff_variant(x, y)
                        var = 0 if var == 0xF else var
                        if var is None or var >= len(refs) or refs[var] is None:
                            sk["ref_miss"] += 1
                            continue
                        reqs.append(dict(kind="hl", bc=col, br=row, x=x, y=y, type_no=var,
                                         orient=ORIENT_CODES.index(s), rel=None, vsel=None,
                                         name=W44D.cliff_name(refs[var]["rm"], s)))
                    elif cells.is_water(x, y):
                        layers = [g.level[g.idx(x + dx, y + dy)] for dx, dy in W44D.CORNER]
                        tile, wv = cells.water_index(x, y)
                        mn, mx = min(layers), max(layers)
                        if mx - mn > 2:
                            mx = mn + 2
                            layers = [min(l, mx) for l in layers]
                        if mx == mn or mx > LAYER_CAP:
                            sk["ramp_gate"] += 1
                            continue
                        rel = [l - mn for l in layers]
                        slot = W44D.probe_slot(tile, rel)
                        if slot not in vcache:
                            cnt = 0
                            if tile < len(refs) and refs[tile] is not None:
                                for v in range(4):
                                    nm = W44D.ramp_name(refs[tile]["cm"], rel, v)
                                    if (mpq.exists(nm) is not None
                                            or mpq.exists(W44D.strip_ext(nm) + ".mdx") is not None):
                                        cnt += 1
                                    else:
                                        break
                            vcache[slot] = cnt
                        cnt = vcache[slot]
                        if cnt == 0:
                            sk["no_model"] += 1
                            continue
                        if tile >= len(refs) or refs[tile] is None:
                            sk["ref_miss"] += 1
                            continue
                        vsel = wv % cnt
                        reqs.append(dict(kind="letter", bc=col, br=row, x=x, y=y, type_no=tile, orient=None,
                                         rel=rel, vsel=vsel, name=W44D.ramp_name(refs[tile]["cm"], rel, vsel)))
    lines = []
    for r in reqs:
        if r["kind"] == "hl":
            lines.append("C %d %d %s" % (r["x"], r["y"], r["name"]))
        else:
            lines.append("R %d %d %d %s %d %s" % (r["x"], r["y"], r["type_no"],
                                                  "".join(str(v) for v in r["rel"]), r["vsel"], r["name"]))
    return reqs, sk, lines


# ── 模型池（FUN_6f748610→FUN_6f749130→FUN_6f81ab30→FUN_6f749c10） ──

def load_model(mpq, name, cache):
    """返 (nodes, mdx_sha256, asm_flags_sum) 或 None（装载失败=空节点链条目）。"""
    if name in cache:
        return cache[name]
    res = None
    target = name[:-1] + "x" if W44D.extension_probe(name) == 0 else name
    if mpq.exists(target) is not None:
        _s, data, h = mpq.read(target)
        mm = W44D.parse_mdx(data)
        nd, fl = W44D.assemble(mm)
        nodes = [dict(nv=x["nv"], groups=x["groups"], slots=x["slots"],
                      vrtx=[tuple(v) for v in gs["vrtx"]], nrms=[tuple(v) for v in gs["nrms"]])
                 for x, gs in zip(nd, mm["geos"])]
        res = (nodes, h, sum(fl.values()))
    cache[name] = res
    return res


# ── E8 类型纹理（FUN_6f725bc0） ──

def type_texture(mpq, row, cache):
    """行 +0x24 组合纹理→FUN_6f6fe6d0（第二参=旗标指针，值=(类型号&~0x2e)|0x11）；
    返 0→缺省纯色桶（FUN_6f703b80→FUN_6f703410 色类 2；FUN_6f703460(&槽,2,3)）。返回纹理键文本。"""
    if row["tex"] not in cache:
        hit, _src = W44D.resolve_tex(mpq, row["tex"])
        cache[row["tex"]] = "R:" + hit if hit is not None else "D:%08x" % DEFAULT_COLOR
    return cache[row["tex"]]


# ── 规范串 ──

def geom_lines(blocks, final):
    ls = []
    for bi, blk in enumerate(blocks):
        ls.append("B %d %d" % (blk["bc"], blk["br"]))
        for e in blk["entries"]:
            ls.append("E %d %s %d %d %s %d %s"
                      % (e["ei"], e["kind"], e["x"], e["y"],
                         "-" if e["orient"] is None else str(e["orient"]), e["type_no"], e["name"]))
            for ni, nd in enumerate(e["nodes"]):
                ls.append("T %d %d %s %s" % (ni, nd["nv"], hxs(e["pos"]), hx(e["angle"])))
                for i in range(nd["nv"]):
                    if final:
                        nrm = ("? " * 3).strip() if nd["pflag"][i] else hxs(nd["normals"][i])
                        ls.append("S %d %d %s %s %d" % (ni, i, hxs(nd["working"][i]), nrm, nd["wflag"][i]))
                    else:
                        ls.append("V %d %d %s %s" % (ni, i, hxs(nd["pt"][i]), hxs(nd["ptn"][i])))
    return ls


def slot_key(e, slot):
    """纹理键文本：FUN_6f748380 替换后——槽 +4==0xb 者为类型纹理键；否则原键
    （装配体缺省桶=D:<色 dword>／路径未解析=P:<路径>）。"""
    if slot[1] == 0xB:
        return e["tex"]
    return ("D:%08x" % DEFAULT_COLOR) if slot[0] == "D" else "P:" + (slot[3] or "")


def plan_lines(blocks):
    """cliff 纹理面 FUN_6f736c20（未上传支、conv=0）的发射序。"""
    ls = ["P cliff"]
    c = dict(ops=0, binds=0, emits=0, draws=0, ends=0)
    for bi, blk in enumerate(blocks):
        ls.append("L %d" % bi)
        c["ops"] += 1
        for e in blk["entries"]:
            ls.append("K %d" % e["ei"])
            ls.append("F 0")
            ls.append("F 2")
            c["ops"] += 3
            for ni, nd in enumerate(e["nodes"]):
                for si, slot in enumerate(nd["slots"]):
                    ls.append("B %d %d %s" % (ni, si, slot_key(e, slot)))
                    c["ops"] += 1
                    c["binds"] += 1
                    emitted = False
                    for gi, (mode, cnt, _idx) in enumerate(nd["groups"]):
                        if not emitted:
                            ls.append("E %d %d %d" % (ni, si, nd["nv"]))
                            c["ops"] += 1
                            c["emits"] += 1
                            emitted = True
                        ls.append("D %d %d %d %d %d 0 0" % (ni, si, gi, mode, cnt))
                        c["ops"] += 1
                        c["draws"] += 1
                    if emitted:
                        ls.append("X %d %d" % (ni, si))
                        c["ops"] += 1
                        c["ends"] += 1
            ls.append("U skirt %d" % e["ei"])
            c["ops"] += 1
    return ls, c


def shadow_lines(blocks):
    """阴影投影 pass FUN_6f737500 的结构：纹理对象与块级 quad=Unsupported 占位；节点段=发射序。"""
    ls = ["P shadow"]
    c = dict(nodes=0, draws=0)
    for bi, blk in enumerate(blocks):
        ls.append("L %d" % bi)
        ls.append("U shadow-texture %d" % bi)
        ls.append("U block-quad %d" % bi)
        for e in blk["entries"]:
            for ni, nd in enumerate(e["nodes"]):
                ls.append("N %d %d %d" % (e["ei"], ni, nd["nv"]))
                c["nodes"] += 1
                for gi, (mode, cnt, _idx) in enumerate(nd["groups"]):
                    ls.append("G %d %d %d %d %d 2 0 -1" % (e["ei"], ni, gi, mode, cnt))
                    c["draws"] += 1
                ls.append("X %d %d" % (e["ei"], ni))
    return ls, c


# ── 主流程 ──

def run_map(label, kind, srcpath, mpq, rows, model_cache, tex_cache, w44d_sum):
    if kind == "cascade":
        msrc = mpq.exists(srcpath)
        assert msrc is not None, srcpath
        blob = mpq.arc(msrc).read_file(srcpath.encode("latin-1"))[0]
    else:
        msrc = "file:" + os.path.basename(srcpath)
        blob = open(srcpath, "rb").read()
    assert blob[:4] in (b"HM3W", b"W3E!"), blob[:4]
    tmp = os.path.join(os.environ.get("TEMP", "."), "w44f_%d_%s" % (os.getpid(), label.replace(" ", "_")))
    with open(tmp, "wb") as f:
        f.write(blob[0x200:])
    m = W44D.Arch("map", 0, tmp)
    w3e = m.read_file(b"war3map.w3e")[0]
    m.close()
    os.remove(tmp)
    d = W44D.parse_w3e(w3e)
    rec = Records(d)
    ch = W44D.chain(rec.g, LAYER_CAP)
    rec.char = ch["char"]
    rec.cells = W44D.Cells(rec.g, ch)
    ref_ids = [i.decode("latin-1") for i in d["refs"]]
    refs = [rows[r] if r in rows else None for r in ref_ids]
    normals, zero_corners, non256 = build_normals(rec, ch, LAYER_CAP)
    reqs, sk, req_lines = enumerate_requests(rec, refs, mpq)
    req_sha = text_sha("\n".join(req_lines) + "\n")
    hl_n = sum(1 for r in reqs if r["kind"] == "hl")

    # E3–E6：条目→放置→变换→吸附（旗=1）→类型纹理替换
    blocks = {}
    order = []
    st = dict(hl=0, letter=0, nodes=0, vertices=0, near=0, written=0, gate_miss=0, oob=0, boundary_payload=0,
              model_failed=0, range_oob=0, unplaced=0)
    min_hist = {"hl": {}, "letter": {}}
    orient_hist = {}
    for ei, r in enumerate(reqs):
        bk = (r["bc"], r["br"])
        if bk not in blocks:
            blocks[bk] = dict(bc=r["bc"], br=r["br"], entries=[])
            order.append(bk)
        model = load_model(mpq, r["name"], model_cache)
        nodes = clone_nodes(model[0]) if model is not None else []
        if model is None or model[2]:
            st["model_failed"] += 1
        x, y = r["x"], r["y"]
        if r["kind"] == "hl":
            _c, _f8, _fc, f10, f14 = ORIENT[r["orient"]]
            rect = [y, x, y + f14, x + f10]
        else:
            rect = [y, x, y, x]
        e = dict(ei=ei, kind=r["kind"], x=x, y=y, orient=r["orient"], type_no=r["type_no"], name=r["name"],
                 rect=rect, cells=rec.cells, char=rec.char, nodes=nodes, pos=None, angle=None)
        pl = place_transform(rec, e, 1)
        if pl == "RANGE":
            st["range_oob"] += 1
            pl = None
        if pl is None:
            st["unplaced"] += 1
        else:
            if r["kind"] == "hl":
                assert pl["orient"] == r["orient"], "放置时方位下标须等于请求方位下标"
            e["pos"], e["angle"] = pl["pos"], pl["angle"]
            e["orient"] = pl["orient"]
            min_hist[r["kind"]][pl["min_layer"]] = min_hist[r["kind"]].get(pl["min_layer"], 0) + 1
            if r["kind"] == "hl":
                orient_hist[pl["orient"]] = orient_hist.get(pl["orient"], 0) + 1
        for nd in nodes:
            nd["pt"] = [list(v) for v in nd["working"]]           # 变换后、吸附前快照
            nd["ptn"] = [list(v) for v in nd["normals"]]
        s1 = snap_entry(rec, normals, e, 1)
        for k in ("vertices", "near", "written", "gate_miss", "oob", "boundary_payload"):
            st[k] += s1[k]
        st["hl" if r["kind"] == "hl" else "letter"] += 1
        st["nodes"] += len(nodes)
        # E8：FUN_6f725bc0(类型号)→FUN_6f748380(条目, tex, 0xb)（替换后全部槽的纹理键=类型纹理）
        row = refs[r["type_no"]]
        e["tex"] = type_texture(mpq, row, tex_cache)
        e["flags"] = type_flags(r["type_no"])
        blocks[bk]["entries"].append(e)
    blk_list = [blocks[k] for k in order]

    # E7 自检：旗=0 重放置（FUN_6f73f750 环）——位置与首次逐位相同、法线不动（逐位比较：边界占位支的 NaN 不等于自身）
    mismatch = 0
    for blk in blk_list:
        for e in blk["entries"]:
            cp = copy.deepcopy(e)
            first = [[bits(c) for c in v] for nd in e["nodes"] for v in nd["working"]]
            first_n = [[bits(c) for c in v] for nd in e["nodes"] for v in nd["normals"]]
            pl = place_transform(rec, cp, 0)
            if (pl is None) != (e["pos"] is None):
                mismatch += 1
                continue
            if pl is not None:
                assert pl != "RANGE"
                snap_entry(rec, normals, cp, 0)
                now = [[bits(c) for c in v] for nd in cp["nodes"] for v in nd["working"]]
                now_n = [[bits(c) for c in v] for nd in cp["nodes"] for v in nd["normals"]]
                if now != first or now_n != first_n:
                    mismatch += 1

    gl_post = geom_lines(blk_list, False)
    gl_final = geom_lines(blk_list, True)
    pl_lines, pc = plan_lines(blk_list)
    sh_lines, sc = shadow_lines(blk_list)

    out("")
    out("== %s ==" % label)
    out("map_archive=%s w3e_size=%d w3e_sha256=%s ver=%d letter=%s flag=%d dims=%dx%d origin=(%r, %r)"
        % (msrc, len(w3e), sha(w3e), d["ver"], chr(d["letter"]), d["flag"], d["w"], d["h"],
           rec.origin[0], rec.origin[1]))
    out("normals nonzero=%d zero_border=%d total=%d interior_dx_or_dy_not_256=%d"
        % (len(normals) - zero_corners, zero_corners, len(normals), non256))
    chk("%s 装载形态不变量：内部角 dx≡dy≡256（法线无退化）" % label, non256 == 0)
    out("requests cliff=%d ramp=%d skips=%s" % (hl_n, len(reqs) - hl_n, dict(sorted(sk.items()))))
    out("request_sha256=%s" % req_sha)
    idx = [i for i, l in enumerate(w44d_sum) if l == "== %s ==" % label]
    seg = w44d_sum[idx[0]:idx[1] if len(idx) > 1 else None]
    pin = next(l.split("=", 1)[1].strip() for l in seg if l.startswith("request_sha256="))
    chk("%s 请求序 sha256==已登记 w44d 摘要钉值" % label, req_sha == pin)
    types = sorted({(e["type_no"], e["tex"], e["flags"]) for blk in blk_list for e in blk["entries"]})
    for t, key, fl in types:
        out("type_texture[%d]=%s flags=0x%08x" % (t, key, fl))
    out("entries hl=%d letter=%d nodes=%d vertices=%d model_failed=%d unplaced=%d range_oob=%d"
        % (st["hl"], st["letter"], st["nodes"], st["vertices"], st["model_failed"], st["unplaced"], st["range_oob"]))
    out("blocks_with_entries=%d" % len(blk_list))
    out("place min_layer_hist hl=%s letter=%s hl_orient_hist=%s"
        % (dict(sorted(min_hist["hl"].items())), dict(sorted(min_hist["letter"].items())),
           dict(sorted(orient_hist.items()))))
    out("snap near=%d written=%d gate_miss=%d oob=%d boundary_payload=%d"
        % (st["near"], st["written"], st["gate_miss"], st["oob"], st["boundary_payload"]))
    out("replace_flag0_mismatch=%d" % mismatch)
    chk("%s 旗=0 重放置：位置与首次逐位相同、法线不动" % label, mismatch == 0)
    chk("%s 吸附越界顶点数=0（FUN_6f714650 对格键 −1 无防护支不触发）" % label, st["oob"] == 0)
    chk("%s 条目全部放置（无方位不中／矩形越界）" % label, st["unplaced"] == 0 and st["range_oob"] == 0)
    chk("%s 模型全部装载且零装配旗" % label, st["model_failed"] == 0)
    out("geom_post_lines=%d geom_post_sha256=%s" % (len(gl_post), text_sha("\n".join(gl_post) + "\n")))
    out("geom_final_lines=%d geom_final_sha256=%s" % (len(gl_final), text_sha("\n".join(gl_final) + "\n")))
    out("plan ops=%d binds=%d emits=%d draws=%d ends=%d plan_lines=%d plan_sha256=%s"
        % (pc["ops"], pc["binds"], pc["emits"], pc["draws"], pc["ends"], len(pl_lines),
           text_sha("\n".join(pl_lines) + "\n")))
    out("shadow nodes=%d draws=%d shadow_lines=%d shadow_sha256=%s"
        % (sc["nodes"], sc["draws"], len(sh_lines), text_sha("\n".join(sh_lines) + "\n")))
    out("first final lines:")
    for l in [x for x in gl_final if x.startswith(("B ", "E ", "T ", "S "))][:12]:
        out("  " + l)
    # H/L 码路首个条目（含方位偏移 F8/Fc 的放置原点）抽查行
    first_hl = next((e for blk in blk_list for e in blk["entries"] if e["kind"] == "hl"), None)
    if first_hl is not None:
        tag = "E %d hl " % first_hl["ei"]
        spot = [x for x in gl_final if x.startswith(tag)]
        j = gl_final.index(spot[0])
        out("first hl entry lines (orient F8=%+d Fc=%+d F10=%+d F14=%+d):"
            % tuple(ORIENT[first_hl["orient"]][1:]))
        for l in gl_final[j:j + 5]:
            out("  " + l)
    return dict(label=label, st=st, pc=pc, sc=sc)


def main():
    dll_sha = img.sha256
    out("# e0300-w44f-cliffband-probe v1（世界渲染 w44⑥·cliff 带／字母码路带放置·变换·吸附·发射流预期值机械生成）")
    out("# Game.dll sha256=%s（基准核对=%s）" % (dll_sha, "OK" if dll_sha == Z.GAMEDLL_SHA else "MISMATCH"))
    for nm in ("e0300-w44d-model-probe.py", "e0300-w44e-f32model.py", "e0300-w44e-zero.py",
               "probe_e0130_mpq_effective.py", "probe_e0250e_cells.py", "e0300-w44f-cliffband-probe.py"):
        out("# dep %s sha256=%s" % (nm, sha_file(HERE / nm)))
    read_statics()
    out("")
    out("== 常量与静态表（Game.dll 直读）==")
    for va, nm in CONST_VA:
        out("const %-10s @0x%08x bits=%08x f32=%r" % (nm, va, Z.word(img, va), K[nm]))
    out("const DAT_6fbede6c = 128.0f × (−2.0f) = %r bits=%s" % (K["DAT_6fbede6c"], hx(K["DAT_6fbede6c"])))
    out("const 角 = (π/180)×(−90.0) = %r bits=%s" % (K["角"], hx(K["角"])))
    for L_ in range(16):
        z = Py.add(Py.mul(f32(float(L_)), K["128.0"]), K["DAT_6fbede6c"])
        out("z(层%2d) = %r bits=%s" % (L_, z, hx(z)))
    for i, (code, f8, fc, f10, f14) in enumerate(ORIENT):
        out("orient[%2d] code=%s F8=%+d Fc=%+d F10=%+d F14=%+d" % (i, code, f8, fc, f10, f14))
    out("s_type_table=%s" % S_TYPE)
    out("default_color dword=0x%08x（FUN_6f703460(c=2,t=3)：色表[2] 第 4 字节换 α 表[3]；通道命名未证）"
        % DEFAULT_COLOR)
    out("type_flags(0..15)=%s" % sorted({type_flags(t) for t in range(16)}))
    out("")
    out("== 自检 ==")
    chk("Game.dll sha256==基准", dll_sha == Z.GAMEDLL_SHA)
    for nm, b in EXPECT_BITS.items():
        chk("常量 %s 位型=%08x" % (nm, b), bits(K[nm]) == b)
    chk("DAT_6fbede6c 位型=c3800000（−256.0）", bits(K["DAT_6fbede6c"]) == 0xC3800000)
    chk("角位型=bfc90fdb", bits(K["角"]) == 0xBFC90FDB)
    chk("方位表 16 码==w44d 探针 ORIENT", ORIENT_CODES == W44D.ORIENT)
    chk("方位表放置偏移 (F8,Fc)（I-N-3）", [(o[1], o[2]) for o in ORIENT] == EXPECT_ORIENT_OFFSETS)
    chk("'S' 三型查表==[0,0,0,2,2,0,2,2]", S_TYPE == [0, 0, 0, 2, 2, 0, 2, 2])
    chk("缺省纯色桶色 dword=0xffff0000", DEFAULT_COLOR == 0xFFFF0000)
    chk("类型纹理旗标（类型号 0..15）恒 0x11", sorted({type_flags(t) for t in range(16)}) == [0x11])
    # R/Mv/Mn 锚：f32model 手写模型 vs 已登记 w44e 摘要 I-N-2 行（机械对合，不手抄）
    pos0 = (f32(1234.5), f32(-567.25), Py.add(Py.mul(f32(2.0), K["128.0"]), K["DAT_6fbede6c"]))
    mv, mn = FM.build_matrices(Py, pos0, K["角"], (0.0, 0.0, 1.0), 1)
    r = FM.rot_matrix(Py, K["角"], (0.0, 0.0, 1.0), 1)
    w44e = W44E_SUMMARY.read_text(encoding="utf-8").splitlines()
    got = {"R": hxs(r).split(), "Mv": hxs(mv).split(), "Mn": hxs(mn).split()}
    for key in ("R", "Mv", "Mn"):
        line = next(l for l in w44e if re.match(r"^    %s\s+= [0-9a-f]{8}" % key, l))
        out("  cliff 形锚 %s=%s" % (key, hxs({"R": r, "Mv": mv, "Mn": mn}[key])))
        chk("cliff 形 %s 位型==已登记 w44e 摘要 I-N-2 行" % key, line.split("=", 1)[1].split() == got[key])
    chk("cliff 形：Mv[12..14]==位置位型", [bits(v) for v in mv[12:15]] == [bits(v) for v in pos0])
    # 矩形层号扫描（FUN_6f726380 无钳位形）对 f32model.rect_min_layer：域内矩形两者同值
    # 合成层号表（I-N-5 同表）：角点列 0..5／行 0..4 ⇒ W=5、H=4（格 0..4 × 0..3）。
    lay = {(c, r): (c * 7 + r * 3) % 5 for c in range(6) for r in range(5)}
    fake = type("R", (), {"W": 5, "H": 4, "idx": staticmethod(lambda c, r: r * 6 + c),
                          "layer": staticmethod(lambda i: lay[(i % 6, i // 6)])})()
    in_range = ((1, 2, 1, 2), (3, 1, 1, 3), (0, 0, 3, 4), (2, 3, 3, 2))       # 格行 ≤3、格列 ≤4（角点 ≤(5,4)）
    ok = all(rect_layer_range(fake, rc, 15) == FM.rect_min_layer(lambda c, r: lay[(c, r)], rc, 15, 5, 4)
             for rc in in_range)
    out("  矩形层号（域内）样例 rect(3,1,1,3) cap=15 → %s" % (rect_layer_range(fake, (3, 1, 1, 3), 15),))
    chk("FUN_6f726380 域内矩形==f32model.rect_min_layer（钳位仅在域外生效）", ok)
    # 域外：rect 含格 (5,2)〔列=W〕或格 (4,4)〔行=H〕——asm 无钳位⇒本探针 None（引擎越界读）；
    # f32model.rect_min_layer 的 min(c,w)/min(r,h) 钳位是模型夹具便利、非 asm 行为（I-Q 未覆盖该体）。
    clamped = lambda c, r: lay[(min(c, 5), min(r, 4))]
    chk("FUN_6f726380 域外格=None（asm 无钳位）；f32model 钳位形给有限值 (1,4)/(0,2)",
        rect_layer_range(fake, (2, 5, 2, 5), 15) is None and rect_layer_range(fake, (4, 4, 4, 4), 2) is None
        and FM.rect_min_layer(clamped, (2, 5, 2, 5), 15, 5, 4) == (1, 4)
        and FM.rect_min_layer(clamped, (4, 4, 4, 4), 2, 5, 4) == (0, 2))

    mpq = W44D.Mpq()
    src, cslk, csha = mpq.read("TerrainArt" + W44D.BS + "CliffTypes.slk")
    cg = W44D.parse_slk(cslk)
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
    for y in cys[1:]:
        cid = cell("cliffID", y)
        rows[cid] = dict(cm=cell("cliffModelDir", y), rm=cell("rampModelDir", y),
                         tex=cell("texDir", y) + W44D.BS + cell("texFile", y) + ".blp")
    out("# CliffTypes.slk effective=%s size=%d sha256=%s rows=%d" % (src, len(cslk), csha, len(rows)))
    w44d_sum = W44D_SUMMARY.read_text(encoding="utf-8").splitlines()
    model_cache = {}
    tex_cache = {}
    for label, (kind, srcpath) in W44D.MAPS:
        run_map(label, kind, srcpath, mpq, rows, model_cache, tex_cache, w44d_sum)
    out("")
    out("-- 自检汇总：%d 项，不过 %d 项" % (len(CHECKS), sum(1 for c in CHECKS if not c[1])))
    text = "\n".join(L) + "\n"
    h = sha(text.encode("utf-8"))
    print(text + "# probe_output_sha256=%s" % h)
    ok_all = all(c[1] for c in CHECKS)
    if "--check" in sys.argv:
        if OUT_SUMMARY.exists():
            old = OUT_SUMMARY.read_text(encoding="utf-8")
            same = old.split("# probe_output_sha256=")[-1].strip() == h
            print("DOUBLE-RUN:", "ALL-MATCH" if (same and ok_all) else "MISMATCH")
            return 0 if (same and ok_all) else 1
        print("DOUBLE-RUN: NO-SUMMARY")
        return 1
    if "--write" in sys.argv:
        if not ok_all:
            print("REFUSE-WRITE: self-check failed")
            return 1
        OUT_SUMMARY.write_bytes(text.encode("utf-8") + ("# probe_output_sha256=%s\n" % h).encode("ascii"))
        print("WROTE", OUT_SUMMARY)
    return 0 if ok_all else 1


if __name__ == "__main__":
    sys.exit(main())
