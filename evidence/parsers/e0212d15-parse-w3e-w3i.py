# parse_e0212d15_w3e_w3i.py v1 — E-0212 刀15 引擎读法走查探针（零桥；消费 raw 伪码转录）
#
# 依据（伪码全文见 evidence/raw/out-2026111302*-e0212d15-*.json）：
#   w3e: FUN_6f72ee70（读翼：逐字节魔法查表 DAT_6fa583ac + 版本门 (1<ver)&&(ver-3<9)）
#        + FUN_6f733230（头读体）+ FUN_6f733490（tile 读体）+ FUN_6f743820（v>=0xb tile 字段）
#        + 读原语族 d380(1B)/d3e0(2B)/d3b0(1B)/d460=d490=d520=d4c0=d4f0(4B)/dcb0(cstr)
#   w3i: FUN_6f708620 全文（版本门 ver>0x19 拒；分段字段流；param_1 分段门）
# 语料按名提取复用 probe_e0130_mpq_effective.Arch（资产不落盘，纯内存）。
# 输出确定性：固定样本集/固定算法；双跑同 sha256。
# 用法: python -I parse_e0212d15_w3e_w3i.py
import os
import struct
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0130_mpq_effective import Arch

CORPUS = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
DOTA = r"D:\code\GameCode\war3rs\testdata\DotA v6.83d.w3x"

SAMPLES = [
    ("roc-melee-2p-BootyBay", "war3.mpq", "(2)BootyBay.w3m"),
    ("roc-melee-8p-Battleground", "war3.mpq", "(8)Battleground.w3m"),
    ("roc-campaign-Human01", "war3.mpq", "Maps\\Campaign\\Human01.w3m"),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-6p-GnollWood", "War3x.mpq", "(6)GnollWood.w3x"),
    ("custom-DotA683d", None, None),
]

W3E_MAGIC = b"W3E!"  # DAT_6fa583ac 4B 查表（FUN_6f72ee70 逐字节比对）


class Cur:
    """引擎流游标：FUN_6f04d310 边界检查失败=软缺省（不消费不写入），镜像原语语义。"""

    def __init__(self, b):
        self.b = b
        self.p = 0

    def u8(self):
        if self.p + 1 > len(self.b):
            return None  # d310 边界失败：跳过
        v = self.b[self.p]
        self.p += 1
        return v

    def u16(self):
        if self.p + 2 > len(self.b):
            return None
        v = struct.unpack_from("<H", self.b, self.p)[0]
        self.p += 2
        return v

    def u32(self):
        if self.p + 4 > len(self.b):
            return None
        v = struct.unpack_from("<I", self.b, self.p)[0]
        self.p += 4
        return v

    def cstr(self, cap):
        # FUN_6f04dcb0：逐字节拷贝至 NUL（含 NUL 消费）或 cap 封顶；EOF=软缺省
        out = bytearray()
        while len(out) < cap:
            if self.p >= len(self.b):
                return bytes(out), False
            c = self.b[self.p]
            self.p += 1
            if c == 0:
                return bytes(out), True
            out.append(c)
        return bytes(out), True

    def fourcc(self):
        if self.p + 4 > len(self.b):
            return None
        v = bytes(self.b[self.p:self.p + 4])
        self.p += 4
        return v


def parse_w3e(b):
    """FUN_6f72ee70+733230+733490+743820 读序（v11 主径；旧版分支按伪码形状）。"""
    c = Cur(b)
    magic = bytes([c.u8() for _ in range(4)])
    if magic != W3E_MAGIC:
        raise ValueError("magic %r" % magic)
    ver = c.u32()
    if not (1 < ver and ver - 3 < 9):
        raise ValueError("version %d out of gate 3..11" % ver)
    h = {"version": ver}
    if ver >= 6:
        h["letter"] = c.u8()          # -> ctx+0x1d0
        h["flag"] = c.u32()           # -> ctx+0x1cc（0=字母路径，非0=逐id装载）
    else:
        h["letter"], h["flag"] = 0, 1
    n = c.u32()
    h["tilesets"] = [c.fourcc() for _ in range(n)]
    refs = []
    if ver > 6:
        rn = c.u32()
        refs = [c.fourcc() for _ in range(rn)]
    h["refs"] = refs
    w = c.u32()
    ht = c.u32()
    h["w"], h["h"] = w, ht
    tail = None
    if ver > 10:
        t1, t2 = c.u32(), c.u32()
        tail = (t1, t2)
    h["tail"] = tail
    h["tiles_off"] = c.p
    total = w * ht
    if ver > 10:
        tiles = []
        for _ in range(total):
            sa = c.u16()
            sb = c.u16()
            fb = c.u8()
            b9 = c.u8()
            b10 = c.u8()
            tiles.append((sa, sb, fb, b9, b10))
        h["tiles"] = tiles
        h["tile_stride"] = 7
    else:
        h["tiles"] = None
        h["tile_stride"] = None  # 旧版 stride 本刀未取（FUN_6f7438d0 形状待后续刀）
    h["end"] = c.p
    h["size"] = len(b)
    return h


def parse_w3i(b, segments=3):
    """FUN_6f708620 全文转录（segments=param_1 门：>=1 玩家 >=2 力/科技/升级 >=3 可用性）。
    软 EOF 语义（d310/dcb0 原语边界失败=缺省跳过）；未消费尾显式登记。"""
    c = Cur(b)
    ver = c.u32()
    if ver is None or ver > 0x19:
        raise ValueError("version %s > 25 rejected" % ver)
    d = {"version": ver}
    if ver > 0xF:
        d["lead"] = (c.u32(), c.u32())  # -> struct+0/+4（未决③ 定位）
    else:
        d["lead"] = None
    d["cstr_08"] = c.cstr(0x6D)[0]
    d["cstr_a6"] = c.cstr(0x61)[0]
    d["cstr_107"] = c.cstr(0x301)[0]
    d["cstr_75"] = c.cstr(0x31)[0] if ver > 7 else None
    if ver < 4:
        if ver < 9:
            c.u32(); c.u32()  # local_160/local_144 legacy
    elif ver < 9:
        c.u32(); c.u32(); c.u32(); c.u32(); c.u32(); c.u32()  # 6×4B legacy
    d["slots"] = [(c.u32(), c.u32()) for _ in range(4)]  # +0x420..+0x440
    if ver > 0xD:
        d["pre_414"] = (c.u32(), c.u32(), c.u32(), c.u32())  # 4×d4c0 (+0x414/1c/10/18)
    else:
        d["pre_414"] = None
    if ver != 0:
        d["pre_408"] = (c.u32(), c.u32())  # 2×d4c0 (+0x408/+0x40c)
    else:
        d["pre_408"] = None
    flags = 0
    if ver > 1:
        if ver < 9:
            c.u32()  # legacy local_15c
        flags = c.u32()
        if flags is None:
            flags = 0
        if ver < 0xF:
            flags |= 0x800
    d["flags"] = flags
    d["byte_444"] = c.u8() if ver > 7 else None
    cstr_44c = None
    if ver > 9:
        d["u32_448"] = c.u32() if ver > 0x10 else None
        if ver < 0x12:
            c.cstr(0x104)  # stack（流上消费，目标弃）
        elif ver > 0x13:
            cstr_44c = c.cstr(0x104)[0]
        # ver ∈ {18,19}: 此域不读
        d["cstr_44c"] = cstr_44c
        d["cstr_642"] = c.cstr(0x1801)[0]
        if ver > 10:
            d["cstr_550"] = c.cstr(0x61)[0]
            d["cstr_5b1"] = c.cstr(0x91)[0]
    else:
        d["cstr_642"] = None
    if ver > 0xC:
        d["u32_1e44"] = c.u32() if ver > 0x10 else None
        if ver < 0x12:
            c.cstr(0x104)  # stack
        elif ver > 0x13:
            d["cstr_1e48"] = c.cstr(0x104)[0]
        else:
            d["cstr_1e48"] = None
        d["cstr_203e"] = c.cstr(0x1801)[0]
        d["cstr_1f4c"] = c.cstr(0x61)[0]
        d["cstr_1fad"] = c.cstr(0x91)[0]
    if ver > 0x12:
        d["seg3840"] = (c.u32(), c.u32(), c.u32(), c.u32(), c.u32())  # +0x3840..+0x3850
    if ver > 0x14:
        d["u32_3854"] = c.u32()
    if ver > 0x15:
        d["cstr_3858"] = c.cstr(0x20)[0]
    if ver > 0x16:
        d["byte_3878"] = c.u8()
    if ver > 0x18:
        d["u32_3879"] = c.u32()  # d4f0=4B
    if segments >= 1:
        n = c.u32()
        d["player_count"] = n
        players = []
        for _ in range(n or 0):
            p = {"a": c.u32(), "b": c.u32(), "c": c.u32(), "d": c.u32()}
            p["name"] = c.cstr(0x61)[0]
            p["e"] = c.u32()
            p["f"] = c.u32()
            if ver > 4:
                p["g"] = c.u32()
                p["h"] = c.u32()
            players.append(p)
        d["players"] = players
    if segments >= 2:
        if ver < 3:
            d["force_count"] = 0
            d["forces"] = []
        else:
            n = c.u32()
            d["force_count"] = n
            d["forces"] = []
            for _ in range(n or 0):
                d["forces"].append(
                    {"a": c.u32(), "b": c.u32(), "name": c.cstr(0x61)[0]}
                )
            if segments >= 3:
                if ver < 6:
                    d["tech_count"] = 0
                    d["teches"] = []
                else:
                    n = c.u32()
                    d["tech_count"] = n
                    d["teches"] = [
                        [c.u32() for _ in range(4)] for _ in range(n or 0)
                    ]
                if ver < 7:
                    d["upg_count"] = 0
                    d["upgrades"] = []
                else:
                    n = c.u32()
                    d["upg_count"] = n
                    d["upgrades"] = [
                        [c.u32() for _ in range(2)] for _ in range(n or 0)
                    ]
                if ver < 0xC:
                    d["avail_count"] = 0
                else:
                    n = c.u32()
                    d["avail_count"] = n
                    avails = []
                    for _ in range(n or 0):
                        a = {"a": c.u32(), "name": c.cstr(100)[0]}
                        n1 = c.u32()
                        a["n1"] = n1
                        a["ids"] = [c.u32() for _ in range(n1 or 0)]
                        m = c.u32()
                        rows = []
                        for _ in range(m or 0):
                            rows.append(
                                {"a": c.u32(), "vals": [c.u32() for _ in range(n1 or 0)]}
                            )
                        a["m"] = m
                        a["rows"] = rows
                        avails.append(a)
                    d["avails"] = avails
                if ver >= 0x18:
                    n = c.u32()
                    d["tavail_count"] = n
                    ta = []
                    for _ in range(n or 0):
                        t = {"a": c.u32(), "name": c.cstr(100)[0]}
                        n2 = c.u32()
                        groups = []
                        for _ in range(n2 or 0):
                            n3 = c.u32()
                            groups.append([c.u32() for _ in range(n3 or 0)])
                        t["n2"] = n2
                        t["groups"] = groups
                        ta.append(t)
                    d["tavails"] = ta
    d["end"] = c.p
    d["size"] = len(b)
    d["unconsumed"] = len(b) - c.p
    return d


def open_map(disp, mpq, inner, tmp):
    """外层 MPQ（或磁盘 .w3x）→ 图容器 HM3W+MPQ 切片 → 嵌套 Arch。"""
    if mpq is None:
        blob = open(DOTA, "rb").read()
    else:
        outer = Arch(mpq, 0, os.path.join(CORPUS, mpq))
        blob = outer.read_file(inner.encode("ascii"))[0]
    sliced = os.path.join(tmp, "container__%s.mpq" % disp.replace("/", "_"))
    with open(sliced, "wb") as f:
        f.write(blob[0x200:])
    return Arch("container-" + disp, 0, sliced)


def main():
    lines = []
    tmp = tempfile.mkdtemp(prefix="e0212d15_")
    for disp, mpq, inner in SAMPLES:
        arc = open_map(disp, mpq, inner, tmp)
        w3e = arc.read_file(b"war3map.w3e")[0]
        w3i = arc.read_file(b"war3map.w3i")[0]
        h = parse_w3e(w3e)
        assert h["end"] == h["size"], "%s w3e 流尾 %d != %d" % (disp, h["end"], h["size"])
        d = parse_w3i(w3i, 3)
        lines.append("=== %s ===" % disp)
        lines.append(
            "w3e ver=%d letter=0x%02x flag=%d tilesets=%s refs=%s w=%d h=%d tail=%s "
            "tiles_off=%d stride=%d tiles=%d end=size OK"
            % (
                h["version"], h["letter"], h["flag"],
                b"|".join(h["tilesets"]).decode("latin1"),
                b"|".join(h["refs"]).decode("latin1"),
                h["w"], h["h"], h["tail"], h["tiles_off"], h["tile_stride"], len(h["tiles"]),
            )
        )
        # 尺寸等式：tiles_off + 7*w*h = size（六图机械锚）
        eq = h["tiles_off"] + 7 * h["w"] * h["h"] == h["size"]
        lines.append("w3e 尺寸等式 tiles_off+7*w*h==size: %s" % eq)
        assert eq
        t0 = h["tiles"][0]
        lines.append("w3e tile[0] short_a=0x%04x short_b=0x%04x flag=0x%02x b9=0x%02x b10=0x%02x" % t0)
        lines.append(
            "w3i ver=%d lead=%s flags=0x%x(byte444=%s) cstr_08=%r cstr_a6=%r cstr_107=%r cstr_75=%r"
            % (
                d["version"], d["lead"], d["flags"], d["byte_444"],
                d["cstr_08"], d["cstr_a6"], d["cstr_107"], d["cstr_75"],
            )
        )
        lines.append(
            "w3i slots=%s pre_414=%s pre_408=%s u32_448=%s cstr_44c=%s" % (
                d["slots"], d["pre_414"], d["pre_408"], d.get("u32_448"), d.get("cstr_44c"),
            )
        )
        lines.append(
            "w3i cstr_642=%r cstr_550=%r cstr_5b1=%r u32_1e44=%s cstr_1e48=%s cstr_203e=%r "
            "cstr_1f4c=%r cstr_1fad=%r" % (
                d["cstr_642"], d.get("cstr_550"), d.get("cstr_5b1"), d.get("u32_1e44"),
                d.get("cstr_1e48"), d["cstr_203e"], d["cstr_1f4c"], d["cstr_1fad"],
            )
        )
        if d["version"] > 0x12:
            lines.append(
                "w3i seg3840=%s u32_3854=%s cstr_3858=%r byte_3878=%s u32_3879=%s" % (
                    d["seg3840"], d["u32_3854"], d["cstr_3858"], d["byte_3878"], d["u32_3879"],
                )
            )
        lines.append(
            "w3i player_count=%s force_count=%s tech_count=%s upg_count=%s avail_count=%s "
            "tavail_count=%s consumed=%d unconsumed=%d" % (
                d.get("player_count"), d.get("force_count"), d.get("tech_count"),
                d.get("upg_count"), d.get("avail_count"), d.get("tavail_count"),
                d["end"], d["unconsumed"],
            )
        )
        if d["unconsumed"]:
            tail = " ".join("%02x" % x for x in w3i[d["end"]:])
            lines.append(
                "w3i 未消费尾=%s（引擎软读缺省段缺席；DotA 语料实测）" % tail
            )
        for i, p in enumerate(d["players"]):
            lines.append(
                "w3i player[%d] a=%d b=%d c=%d d=%d name=%r e=%d f=%d g=%s h=%s" % (
                    i, p["a"], p["b"], p["c"], p["d"], p["name"], p["e"], p["f"],
                    p.get("g"), p.get("h"),
                )
            )
        for i, f in enumerate(d.get("forces", [])):
            lines.append("w3i force[%d] a=%d b=%d name=%r" % (i, f["a"], f["b"], f["name"]))
    out = "\n".join(lines) + "\n"
    if len(sys.argv) > 1:
        # 显式输出路径：直写 UTF-8（python -I 隔离模式忽略 PYTHONIOENCODING，
        # 控制台重定向会落 GBK；确定性以本文件字节为准）
        with open(sys.argv[1], "w", encoding="utf-8", newline="") as f:
            f.write(out)
    else:
        sys.stdout.write(out)


if __name__ == "__main__":
    main()
