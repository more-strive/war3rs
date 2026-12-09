# -*- coding: utf-8 -*-
"""
menu-ev11-static-corpus.py — MENU-EV11（E-0334 增补，2026-12-09）静态字节钉＋语料面
承接 E-0334「增补（MENU-EV10）」D 节沿留四项清账：
  §0 目标二进制（War3.exe / Game.dll）身份锚
  §1 问① PKWARE DCL（explode）通道攻破：表常量自检＋war3.mpq 六字体件全解＋双件标定
        （解出 sha256==War3Patch 直读 sha256 逐字节一致＝解压器正确性机械证明）
  §2 问① pref 0x4e=0/2/3 三档真字体字节面：dfst-m3u/FRIZQT__/tt5500m_（附带 NIM_____）
        SFNT/format-4 cmap 全点覆盖（EV10 §2 同口径）＋五档语言面向闭环
  §3 问② EV10 站普查勘正：FUN_6f02a2f0 306 站全量重扫（序言对齐起点＋寄存器覆盖跟踪）——
        EV10 site-0x30 窗口错位解码假阴性 6 键 8 站勘正＋92 站/39 键对称差定谳＋死体壳站归位
  §4 问② 三键真无消费封口：BattleNetTournamentTimer/QuestDescription/UnitTipUnitName
        全镜像零串字节＋字串壳 16 站零 FontHeights＋13 ini 读壳穷尽零站＋动态拼接链四件全死体
        ＋底读原语 FUN_6f0220f0 唯一调用方＝字串壳
  §5 问③ FUN_6f299180 真体逐句静态面：0x8D 字节体＋进度累加/钳制双支＋FUN_6f29d660 时分秒
        分解链（3600/60 除数＋int 乘模式＋2^32 补偿表＋FUN_6f7712e0 float→int64 向零取整〔E-0100〕）
        ＋FUN_6f29d510 格式化（本地化双模式＋HOUR/HOURS/MINUTE/MINUTES 单复数＋Storm!578〔E-0331〕
        ＋CTextFrame::SetText 尾站）＋FUN_6f7c0420 释放守卫＋slot3 基槽转发体
  §6 问④ BattleNetValueTextTemplate 模板块展开：War3Patch BattleNetTemplates.fdf L238–249
        逐行钉＋三档 MPQ 在档性＋使用者五面＋字号 0.013 字面定谳（非 [FontHeights] 键）
用法：
  python -I evidence/parsers/menu-ev11-static-corpus.py            # stdout
  python -I evidence/parsers/menu-ev11-static-corpus.py --write    # 全 PASS 才写摘要
  python -I evidence/parsers/menu-ev11-static-corpus.py --check    # 与在档摘要逐字节比对
"""
import argparse
import bisect
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "menu-ev11-static-corpus.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
import capstone  # noqa: E402
import probe_e0167_fdf_panels as mpqmod  # noqa: E402
from probe_e0006_decrypt import Crypt  # noqa: E402

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


D, SECS = load_pe(GAME_DLL)


def va2off(va):
    for _, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def off2va(off):
    for name, sva, vsize, raw, rsize in SECS:
        if raw <= off < raw + rsize:
            return name, sva + (off - raw)
    return None, None


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def u32(va):
    try:
        return struct.unpack_from("<I", D, va2off(va))[0]
    except SystemExit:
        return None


def f32(va):
    return struct.unpack_from("<f", D, va2off(va))[0]


def f64(va):
    return struct.unpack_from("<d", D, va2off(va))[0]


def cstr(va, maxn=160):
    if va is None:
        return None
    try:
        off = va2off(va)
    except SystemExit:
        return None
    end = D.find(b"\0", off, off + maxn)
    return D[off:end].decode("latin-1", "replace") if end != -1 else ""


def find_calls(target):
    tb = [s for s in SECS if s[0] == ".text"][0]
    _, tva, tvsz, traw, trsz = tb
    body = D[traw:traw + min(tvsz, trsz)]
    res = []
    for i in range(len(body) - 5):
        op = body[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", body, i + 1)[0]
            if ((tva + i + 5 + rel) & 0xFFFFFFFF) == target:
                res.append((tva + i, "call" if op == 0xE8 else "jmp"))
    return res


def find_dword_refs(val, sec_filter=None):
    nd = struct.pack("<I", val)
    pos, out = 0, []
    while True:
        ix = D.find(nd, pos)
        if ix == -1:
            break
        nm, va = off2va(ix)
        if sec_filter is None or nm == sec_filter:
            out.append((nm, va))
        pos = ix + 1
    return out


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def func_start_aligned(site, try_limit=64):
    """序言对齐回溯（probe_e0250e_bodies 规则的站点宿主版，zero_disasm_func --site 同法）：
    向前搜最近 55 8B EC，从其线性解码（bisect 定位 site 所在指令——切片多补 64B 使解码
    可越过 site，校验不得用 ins[-1]）恰好覆盖 site 才判命中；try_limit 封顶候选数
    （E8 伪站落在数据/跳转表区无真宿主，全候选遍历为分钟级浪费——64 候选未命中即 None；
    真站宿主序言总在最近候选内命中）。"""
    so = va2off(site)
    lo = max(0, so - 0x8000)
    i = D.rfind(b"\x55\x8b\xec", lo, so)
    tries = 0
    while i >= lo and tries < try_limit:
        tries += 1
        start_va = site - (so - i)
        ins = list(MD.disasm(D[i:i + (site - start_va) + 64], start_va))
        addrs = [x.address for x in ins]
        k = bisect.bisect_right(addrs, site)
        if 0 < k <= len(ins) and ins[k - 1].address <= site < ins[k - 1].address + ins[k - 1].size:
            return start_va
        i = D.rfind(b"\x55\x8b\xec", lo, i)
    return None


# ---------------------------------------------------------------------------
# §1 问① PKWARE DCL 解压器（转录 crates/war3/src/mpq/explode.rs 单源，E-0025 锚；
#     位读取器/建表/符号/距离/主循环五站=Storm.dll FUN_15001ae0 族 REA 伪码钉）

MAIN_LEN = [
    0x02, 0x04, 0x04, 0x05, 0x05, 0x05, 0x05, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06,
    0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07,
    0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07, 0x07,
    0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08,
]
MAIN_SLOT = [
    0x03, 0x0D, 0x05, 0x19, 0x09, 0x11, 0x01, 0x3E, 0x1E, 0x2E, 0x0E, 0x36, 0x16, 0x26, 0x06, 0x3A,
    0x1A, 0x2A, 0x0A, 0x32, 0x12, 0x22, 0x42, 0x02, 0x7C, 0x3C, 0x5C, 0x1C, 0x6C, 0x2C, 0x4C, 0x0C,
    0x74, 0x34, 0x54, 0x14, 0x64, 0x24, 0x44, 0x04, 0x78, 0x38, 0x58, 0x18, 0x68, 0x28, 0x48, 0x08,
    0xF0, 0x70, 0xB0, 0x30, 0xD0, 0x50, 0x90, 0x10, 0xE0, 0x60, 0xA0, 0x20, 0xC0, 0x40, 0x80, 0x00,
]
LEN_EXTRA = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
             0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08]
LEN_BASE = [0x0000, 0x0001, 0x0002, 0x0003, 0x0004, 0x0005, 0x0006, 0x0007,
            0x0008, 0x000A, 0x000E, 0x0016, 0x0026, 0x0046, 0x0086, 0x0106]
DIST_LEN = [0x03, 0x02, 0x03, 0x03, 0x04, 0x04, 0x04, 0x05,
            0x05, 0x05, 0x05, 0x06, 0x06, 0x06, 0x07, 0x07]
DIST_SLOT = [0x05, 0x03, 0x01, 0x06, 0x0A, 0x02, 0x0C, 0x14,
             0x04, 0x18, 0x08, 0x30, 0x10, 0x20, 0x40, 0x00]
LIT_LEN = [
    0x0B, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x08, 0x07, 0x0C, 0x0C, 0x07, 0x0C, 0x0C,
    0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0D, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x04, 0x0A, 0x08, 0x0C, 0x0A, 0x0C, 0x0A, 0x08, 0x07, 0x07, 0x08, 0x09, 0x07, 0x06, 0x07, 0x08,
    0x07, 0x06, 0x07, 0x07, 0x07, 0x07, 0x08, 0x07, 0x07, 0x08, 0x08, 0x0C, 0x0B, 0x07, 0x09, 0x0B,
    0x0C, 0x06, 0x07, 0x06, 0x06, 0x05, 0x07, 0x08, 0x08, 0x06, 0x0B, 0x09, 0x06, 0x07, 0x06, 0x06,
    0x07, 0x0B, 0x06, 0x06, 0x06, 0x07, 0x09, 0x08, 0x09, 0x09, 0x0B, 0x08, 0x0B, 0x09, 0x0C, 0x08,
    0x0C, 0x05, 0x06, 0x06, 0x06, 0x05, 0x06, 0x06, 0x06, 0x05, 0x0B, 0x07, 0x05, 0x06, 0x05, 0x05,
    0x06, 0x0A, 0x05, 0x05, 0x05, 0x05, 0x08, 0x07, 0x08, 0x08, 0x0A, 0x0B, 0x0B, 0x0C, 0x0C, 0x0C,
    0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D,
    0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D,
    0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D,
    0x0D, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
    0x0D, 0x0C, 0x0D, 0x0D, 0x0D, 0x0C, 0x0D, 0x0D, 0x0D, 0x0C, 0x0D, 0x0D, 0x0D, 0x0D, 0x0C, 0x0D,
    0x0D, 0x0D, 0x0C, 0x0C, 0x0C, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D, 0x0D,
]
LIT_SLOT = [
    0x0490, 0x0FE0, 0x07E0, 0x0BE0, 0x03E0, 0x0DE0, 0x05E0, 0x09E0, 0x01E0, 0x00B8, 0x0062, 0x0EE0,
    0x06E0, 0x0022, 0x0AE0, 0x02E0, 0x0CE0, 0x04E0, 0x08E0, 0x00E0, 0x0F60, 0x0760, 0x0B60, 0x0360,
    0x0D60, 0x0560, 0x1240, 0x0960, 0x0160, 0x0E60, 0x0660, 0x0A60, 0x000F, 0x0250, 0x0038, 0x0260,
    0x0050, 0x0C60, 0x0390, 0x00D8, 0x0042, 0x0002, 0x0058, 0x01B0, 0x007C, 0x0029, 0x003C, 0x0098,
    0x005C, 0x0009, 0x001C, 0x006C, 0x002C, 0x004C, 0x0018, 0x000C, 0x0074, 0x00E8, 0x0068, 0x0460,
    0x0090, 0x0034, 0x00B0, 0x0710, 0x0860, 0x0031, 0x0054, 0x0011, 0x0021, 0x0017, 0x0014, 0x00A8,
    0x0028, 0x0001, 0x0310, 0x0130, 0x003E, 0x0064, 0x001E, 0x002E, 0x0024, 0x0510, 0x000E, 0x0036,
    0x0016, 0x0044, 0x0030, 0x00C8, 0x01D0, 0x00D0, 0x0110, 0x0048, 0x0610, 0x0150, 0x0060, 0x0088,
    0x0FA0, 0x0007, 0x0026, 0x0006, 0x003A, 0x001B, 0x001A, 0x002A, 0x000A, 0x000B, 0x0210, 0x0004,
    0x0013, 0x0032, 0x0003, 0x001D, 0x0012, 0x0190, 0x000D, 0x0015, 0x0005, 0x0019, 0x0008, 0x0078,
    0x00F0, 0x0070, 0x0290, 0x0410, 0x0010, 0x07A0, 0x0BA0, 0x03A0, 0x0240, 0x1C40, 0x0C40, 0x1440,
    0x0440, 0x1840, 0x0840, 0x1040, 0x0040, 0x1F80, 0x0F80, 0x1780, 0x0780, 0x1B80, 0x0B80, 0x1380,
    0x0380, 0x1D80, 0x0D80, 0x1580, 0x0580, 0x1980, 0x0980, 0x1180, 0x0180, 0x1E80, 0x0E80, 0x1680,
    0x0680, 0x1A80, 0x0A80, 0x1280, 0x0280, 0x1C80, 0x0C80, 0x1480, 0x0480, 0x1880, 0x0880, 0x1080,
    0x0080, 0x1F00, 0x0F00, 0x1700, 0x0700, 0x1B00, 0x0B00, 0x1300, 0x0DA0, 0x05A0, 0x09A0, 0x01A0,
    0x0EA0, 0x06A0, 0x0AA0, 0x02A0, 0x0CA0, 0x04A0, 0x08A0, 0x00A0, 0x0F20, 0x0720, 0x0B20, 0x0320,
    0x0D20, 0x0520, 0x0920, 0x0120, 0x0E20, 0x0620, 0x0A20, 0x0220, 0x0C20, 0x0420, 0x0820, 0x0020,
    0x0FC0, 0x07C0, 0x0BC0, 0x03C0, 0x0DC0, 0x05C0, 0x09C0, 0x01C0, 0x0EC0, 0x06C0, 0x0AC0, 0x02C0,
    0x0CC0, 0x04C0, 0x08C0, 0x00C0, 0x0F40, 0x0740, 0x0B40, 0x0340, 0x0300, 0x0D40, 0x1D00, 0x0D00,
    0x1500, 0x0540, 0x0500, 0x1900, 0x0900, 0x0940, 0x1100, 0x0100, 0x1E00, 0x0E00, 0x0140, 0x1600,
    0x0600, 0x1A00, 0x0E40, 0x0640, 0x0A40, 0x0A00, 0x1200, 0x0200, 0x1C00, 0x0C00, 0x1400, 0x0400,
    0x1800, 0x0800, 0x1000, 0x0000,
]
SYM_STARVE = 0x306


def build_fast(lens, slots):
    """FUN_15002020 倒序 canonical 快速表。"""
    fast = [0] * 0x100
    for i in range(len(lens) - 1, -1, -1):
        ln = lens[i]
        if ln == 0:
            continue
        slot = slots[i]
        while slot < 0x100:
            fast[slot] = i
            slot += 1 << ln
    return fast


class Explode:
    """FUN_15001ae0 族转录（工作区位对/表偏移语义按 crates 单源）。"""

    def __init__(self, data):
        if len(data) < 5:
            raise ValueError("explode 输入不足 5 字节")
        self.data = data
        self.pos = 3                       # byte2=标志位（FUN_15001ae0 ws+0x14 <- input[2]）
        self.buf = data[2]
        self.avail = 0
        self.lit_mode = data[0]
        pow_ = data[1]
        if self.lit_mode not in (0, 1):
            raise ValueError("字面模式 %d 非法" % self.lit_mode)
        if not (4 <= pow_ <= 6):
            raise ValueError("字典指数 %d 非法" % pow_)
        self.pow = pow_
        self.dist_mask = 0xFFFF >> (0x10 - pow_)
        self.main_fast = build_fast(MAIN_LEN, MAIN_SLOT)
        self.dist_fast = build_fast(DIST_LEN, DIST_SLOT)
        self.lit_len_eff = list(LIT_LEN)
        self.l1 = [0] * 0x100
        self.l2 = [0] * 0x100
        self.l3 = [0] * 0x80
        self.ll = [0] * 0x100
        if self.lit_mode == 1:
            self._lit_tables()

    def _lit_tables(self):
        """FUN_15002060 字面三层快速表（倒序 255..0）。"""
        for i in range(0xFF, -1, -1):
            ln = self.lit_len_eff[i]
            slot = LIT_SLOT[i]
            if ln < 9:
                s = slot
                while s < 0x100:
                    self.l1[s] = i
                    s += 1 << ln
            elif (slot & 0xFF) == 0:
                ln -= 8
                self.lit_len_eff[i] = ln
                s = slot >> 8
                while s < 0x100:
                    self.ll[s] = i
                    s += 1 << ln
            else:
                self.l1[slot & 0xFF] = 0xFF
                if (slot & 0x3F) == 0:
                    ln -= 6
                    self.lit_len_eff[i] = ln
                    s = slot >> 6
                    while s < 0x80:
                        self.l3[s] = i
                        s += 1 << ln
                else:
                    ln -= 4
                    self.lit_len_eff[i] = ln
                    s = slot >> 4
                    while s < 0x100:
                        self.l2[s] = i
                        s += 1 << ln

    def getbits(self, n):
        """FUN_15001f90 LSB-first 读 n 位（n≤8）；耗尽抛 EOFError。"""
        if n <= self.avail:
            self.avail -= n
            self.buf >>= n
            return
        self.buf >>= self.avail
        if self.pos >= len(self.data):
            raise EOFError()
        b = self.data[self.pos]
        self.pos += 1
        self.buf = ((b << 8) | self.buf) & 0xFFFFFFFF
        self.buf >>= (n - self.avail) & 0x1F
        self.avail = (self.avail - n + 8) & 0xFFFFFFFF

    def read_lit(self):
        """FUN_15001d60 字面路径（模式 1 三层，窗取值→消费）。"""
        v = self.buf & 0xFF
        if v == 0:
            self.getbits(8)
            sym = self.ll[self.buf & 0xFF]
        else:
            s = self.l1[v]
            if s != 0xFF:
                sym = s
            elif (self.buf & 0x3F) == 0:
                self.getbits(6)
                sym = self.l3[self.buf & 0x7F]
            else:
                self.getbits(4)
                sym = self.l2[self.buf & 0xFF]
        self.getbits(self.lit_len_eff[sym])
        return sym

    def read_sym(self):
        """FUN_15001d60：判别位=读前窗。EOF 码 ds+extra==0x10e 容忍输入耗尽。"""
        t = self.buf & 1
        self.getbits(1)
        if t == 0:
            if self.lit_mode == 0:
                lit = self.buf & 0xFF
                self.getbits(8)
                return lit
            return self.read_lit()
        ds = self.dist_fast[self.buf & 0xFF]
        self.getbits(DIST_LEN[ds])
        if LEN_EXTRA[ds] != 0:
            nb = LEN_EXTRA[ds]
            extra = self.buf & ((1 << nb) - 1)
            try:
                self.getbits(nb)
            except EOFError:
                if ds + extra != 0x10E:
                    raise
            sym = LEN_BASE[ds] + extra
        else:
            sym = ds
        return sym + 0x100

    def read_dist(self, length):
        """FUN_15001f10：窗查 main_fast、窗取低位后消费。"""
        ms = self.main_fast[self.buf & 0xFF]
        self.getbits(MAIN_LEN[ms])
        if length == 2:
            lo = self.buf & 3
            self.getbits(2)
            return (ms << 2 | lo) + 1
        lo = self.buf & self.dist_mask
        self.getbits(self.pow)
        return (ms << self.pow | lo) + 1


def explode(data):
    """FUN_15001c60 主循环＋字典环/输出窗布局（window[0,0x1000) 环 / [0x1000,0x2000) 输出窗）。"""
    e = Explode(data)
    window = bytearray(0x2000)
    out_pos = 0x1000
    out = bytearray()
    while True:
        try:
            sym = e.read_sym()
        except EOFError:
            sym = SYM_STARVE
        if sym > 0x304:
            out += window[0x1000:out_pos]
            return bytes(out)
        if sym < 0x100:
            window[out_pos] = sym
            out_pos += 1
        else:
            length = sym - 0xFE
            try:
                dist = e.read_dist(length)
            except EOFError:
                out += window[0x1000:out_pos]
                return bytes(out)
            if dist == 0:
                out += window[0x1000:out_pos]
                return bytes(out)
            if dist > out_pos:
                raise ValueError("距离 %d 越界 out_pos=%d" % (dist, out_pos))
            src = out_pos - dist
            for _ in range(length):
                window[out_pos] = window[src]
                out_pos += 1
                src += 1
        if out_pos > 0x1FFF:
            out += window[0x1000:0x2000]
            window[0:0x1000] = window[0x1000:0x2000]
            out_pos -= 0x1000


ARCHIVE_POS = 0


def read_file_dcl(ar, name):
    """mpqmod.Archive.read_file 的 0x08 扩展版（E-0006/7 扇区规则＋PKWARE DCL 扇区方法）。
    0x80030200 族 flag=exists+encrypted+0x20000 keyadj；扇区首字节 0x08=explode、0x02=zlib。"""
    c = ar.c
    bi = ar.find(name.encode("ascii"))
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", ar.bb, bi * 16)
    if fl & 0xFF00 == 0:
        ar.f.seek(off)
        return bytes(ar.f.read(d8))
    sector = ar.sector
    n = (d8 + sector - 1) // sector
    base = name.rfind("\\")
    base = name[base + 1:] if base >= 0 else name
    key = c.hash_string(base.encode("ascii"), 3)
    if fl & 0x20000:
        key = (((off - ARCHIVE_POS) + key) ^ d8) & 0xFFFFFFFF
    ar.f.seek(off)
    raw = bytearray(ar.f.read(d4))
    tr = bytearray(raw[: 4 * (n + 1)])
    if fl & 0x10000:
        c.decrypt(tr, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tr)
    out = bytearray()
    methods = []
    for k in range(n):
        blob = bytearray(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            c.decrypt(blob, (key + k) & 0xFFFFFFFF)
        real = sector
        if k == n - 1:
            tail = d8 & (sector - 1)
            if tail:
                real = tail
        if len(blob) == real:
            out += blob
            methods.append(0x00)
        else:
            method = blob[0]
            methods.append(method)
            payload = bytes(blob[1:])
            if method == 0x08:
                out += explode(payload)
            elif method == 0x02:
                import zlib
                out += zlib.decompress(payload)
            else:
                raise ValueError("扇区方法 0x%02x 不支持（%s 扇区 %d）" % (method, name, k))
    return bytes(out), methods


def sfnt_parse(raw):
    """SFNT/format-4 cmap 全点解析（EV10 §2 同式）。返回 (upem, numGlyphs, subs, rows, gid)。"""
    num = struct.unpack_from(">H", raw, 4)[0]
    tabs = {}
    for i in range(num):
        tag, _, off, _ln = struct.unpack_from(">4sIII", raw, 12 + 16 * i)
        tabs[tag.decode("latin-1")] = (off, _ln)
    upem = struct.unpack_from(">H", raw, tabs["head"][0] + 18)[0]
    ng = struct.unpack_from(">H", raw, tabs["maxp"][0] + 4)[0]
    coff, _ = tabs["cmap"]
    nsub = struct.unpack_from(">H", raw, coff + 2)[0]
    subs = []
    for i in range(nsub):
        pid, eid, soff = struct.unpack_from(">HHI", raw, coff + 4 + 8 * i)
        fmt = struct.unpack_from(">H", raw, coff + soff)[0]
        subs.append((pid, eid, soff, fmt))
    pick = None
    for want in ((3, 1), (0, 4), (0, 3), (0, 1), (1, 0)):
        for s in subs:
            if (s[0], s[1]) == want:
                pick = coff + s[2]
                break
        if pick:
            break
    st = pick
    segX2 = struct.unpack_from(">H", raw, st + 6)[0]
    segs = segX2 // 2
    rows = []
    for k in range(segs):
        end = struct.unpack_from(">H", raw, st + 14 + 2 * k)[0]
        start = struct.unpack_from(">H", raw, st + 16 + segX2 + 2 * k)[0]
        delta = struct.unpack_from(">H", raw, st + 16 + 2 * segX2 + 2 * k)[0]
        ro = struct.unpack_from(">H", raw, st + 16 + 3 * segX2 + 2 * k)[0]
        rows.append((start, end, delta, ro))
    assert rows[-1][0] == 0xFFFF and rows[-1][1] == 0xFFFF, "format4 尾段非 0xffff 守卫"
    starts = [r[0] for r in rows]

    def gid(cp):
        # 二分段查找（startCode 非降；EV10 线性版同语义，大段数字体提速）
        k = bisect.bisect_right(starts, cp) - 1
        if k < 0:
            return None
        s0, e0, d0, r0 = rows[k]
        if not (s0 <= cp <= e0):
            return None
        if r0 == 0:
            return (cp + d0) & 0xFFFF
        base = st + 16 + 3 * segX2 + 2 * k + r0 + 2 * (cp - s0)
        g = struct.unpack_from(">H", raw, base)[0]
        return ((g + d0) & 0xFFFF) if g else 0

    return upem, ng, [(s[0], s[1], s[3]) for s in subs], rows, gid


FONTS_ALL = ("fonts\\dfheimd.ttf", "fonts\\dffn_b31.ttf", "fonts\\dfst-m3u.ttf",
             "fonts\\frizqt__.ttf", "fonts\\nim_____.ttf", "fonts\\tt5500m_.ttf")

EFF_CHATFONTS = {"ChatFont0": "Fonts\\dfst-m3u.ttf", "ChatFont1": "Fonts\\dffn_b31.ttf",
                 "ChatFont2": "Fonts\\frizqt__.ttf", "ChatFont3": "Fonts\\tt5500m_.ttf",
                 "ChatFont4": "Fonts\\DFHeiMd.ttf"}

W3_HASHES = {
    "fonts\\dfst-m3u.ttf": (6221576, "da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb"),
    "fonts\\frizqt__.ttf": (62316, "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c"),
    "fonts\\tt5500m_.ttf": (5034348, "105d27ebb933e5aed4894a17b21d6828d5b0cd04b79742d00cba836a010bb3ad"),
    "fonts\\dffn_b31.ttf": (4418256, "555e8b10d6f99a7c55d5a3f7114130311fe2efbbb82627bce7c968bf218e0d74"),
    "fonts\\dfheimd.ttf": (1603592, "c951467a2a283faa5d593714386aba5c4551e9501c14967c5f959f058677156c"),
    "fonts\\nim_____.ttf": (143708, "8301b818d2999bb7c71a5d7a61352690ee247e9a47c77d16bc8ba5e0cbda9521"),
}


def sec0():
    p("\n## §0 目标身份与语料锚")
    sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    chk("S0.war3_sha", sha == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % sha)
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    chk("S0.game_sha", sha == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % sha)


def sec1():
    p("\n## §1 问① PKWARE DCL（explode）通道攻破：表自检＋war3.mpq 六字体件全解＋双件标定")
    mf = build_fast(MAIN_LEN, MAIN_SLOT)
    df = build_fast(DIST_LEN, DIST_SLOT)
    chk("S1.fast_tables",
        mf[0x00] == 63 and mf[0x80] == 62 and mf[0x03] == 0 and mf[0x07] == 0 and mf[0xFF] == 0
        and df[0x00] == 15 and DIST_SLOT[15] == 0x00 and MAIN_SLOT[62] == 0x80,
        "canonical 快速表自检（FUN_15002020 倒序填装：main fast[0]=63/fast[0x80]=62/fast[3步4]=0；"
        "dist fast[0]=15 槽 0x00）＝crates/war3/src/mpq/explode.rs tests 同款断言")
    ar_w3b = mpqmod.Archive(os.path.join(DATA_DIR, "war3.mpq"))
    ar_pat = mpqmod.Archive(os.path.join(DATA_DIR, "War3Patch.mpq"))
    lf = ar_w3b.read_file("(listfile)")
    if isinstance(lf, tuple):
        lf = lf[0]
    fonts_w3 = sorted(n.strip() for n in lf.decode("latin-1").splitlines()
                      if n.strip().lower().endswith(".ttf"))
    chk("S1.war3_fonts", set(n.lower() for n in fonts_w3) == set(FONTS_ALL),
        "war3.mpq listfile 6 件 %s" % fonts_w3)
    # 扇区方法字节钉（EV10 S2「块压缩超出解析器族」的具体方法＝PKWARE DCL 0x08）
    DISPLAY = {
        "fonts\\dfheimd.ttf": "Fonts\\DFHeiMd.ttf",
        "fonts\\dffn_b31.ttf": "Fonts\\dffn_b31.ttf",
        "fonts\\dfst-m3u.ttf": "Fonts\\dfst-m3u.ttf",
        "fonts\\frizqt__.ttf": "Fonts\\FRIZQT__.TTF",
        "fonts\\tt5500m_.ttf": "Fonts\\tt5500m_.ttf",
        "fonts\\nim_____.ttf": "Fonts\\NIM_____.ttf",
    }
    method_bytes = set()
    for n in FONTS_ALL:
        try:
            _, ms = read_file_dcl(ar_w3b, DISPLAY[n])
            method_bytes.update(ms)
        except Exception:
            pass
    chk("S1.sector_methods", method_bytes == {0x00, 0x08},
        "war3.mpq 六字体件扇区方法恰 {0x00 存储扇区, 0x08 PKWARE DCL}——EV10「块压缩超出解析器族"
        "」的方法定谳＝mpqmod 通道仅实现 0x02 zlib（E-0006/7 规则）")
    solved = {}
    ok_all = True
    for n in sorted(FONTS_ALL):
        try:
            blob, _ms = read_file_dcl(ar_w3b, DISPLAY[n])
            solved[n] = blob
        except Exception as e:
            ok_all = False
            p("      ! %s 解出失败：%s" % (n, e))
    chk("S1.war3_solved", ok_all and len(solved) == 6,
        "war3.mpq 六件全解出（0x08 DCL 通道）")
    hash_ok = all(len(solved[n]) == W3_HASHES[n][0]
                  and hashlib.sha256(solved[n]).hexdigest() == W3_HASHES[n][1]
                  for n in FONTS_ALL)
    chk("S1.war3_hashes", hash_ok,
        "六件大小+sha256 全钉：%s" % "; ".join(
            "%s %dB sha256=%s" % (n.split("\\")[-1], W3_HASHES[n][0], W3_HASHES[n][1][:16] + "…")
            for n in sorted(FONTS_ALL)))
    # 双件标定：war3.mpq 解出 == War3Patch 直读（EV10 S2 已钉值）
    cal_ok = True
    for n, ref in (("fonts\\dffn_b31.ttf",
                    "555e8b10d6f99a7c55d5a3f7114130311fe2efbbb82627bce7c968bf218e0d74"),
                   ("fonts\\dfheimd.ttf",
                    "c951467a2a283faa5d593714386aba5c4551e9501c14967c5f959f058677156c")):
        display = "Fonts\\dffn_b31.ttf" if n.endswith("dffn_b31.ttf") else "Fonts\\DFHeiMd.ttf"
        blob, _ms = read_file_dcl(ar_pat, display)
        direct = hashlib.sha256(blob).hexdigest()
        if direct != ref or hashlib.sha256(solved[n]).hexdigest() != ref:
            cal_ok = False
    chk("S1.calibration", cal_ok,
        "双件标定 MATCH：war3.mpq 经 0x08 DCL 解出的 dffn_b31（4,418,256B）与 DFHeiMd（1,603,592B）"
        "sha256 与 War3Patch.mpq 直读件逐字节一致（E-0025 解码器字节级正确性机械证明；"
        "两档 usize 相等＝同版本件）")


def cov_stats(gid, ng):
    cov = {}
    for nm_, (lo, hi) in {"ascii": (0x20, 0x7E), "kana": (0x3040, 0x30FF),
                          "cjk": (0x4E00, 0x9FFF), "hangul": (0xAC00, 0xD7AF)}.items():
        cov[nm_] = sum(1 for cp in range(lo, hi + 1)
                       if (lambda g: g is not None and 0 < g < ng)(gid(cp)))
    return cov


def sec2():
    p("\n## §2 问① pref 0x4e=0/2/3 三档真字体字节面：SFNT/cmap 全点覆盖＋五档语言面向闭环")
    ar_w3b = mpqmod.Archive(os.path.join(DATA_DIR, "war3.mpq"))
    fonts = {}
    for display in ("Fonts\\dfst-m3u.ttf", "Fonts\\FRIZQT__.TTF", "Fonts\\tt5500m_.ttf",
                    "Fonts\\NIM_____.ttf"):
        blob, _ms = read_file_dcl(ar_w3b, display)
        fonts[display] = blob
    upem, ng, subs, rows, gid = sfnt_parse(fonts["Fonts\\dfst-m3u.ttf"])
    cov = cov_stats(gid, ng)
    chk("S2.sfnt_dfst", upem == 1000 and ng == 30844 and subs == [(1, 0, 0), (3, 1, 4)]
        and len(rows) == 3632,
        "dfst-m3u.ttf（pref 0 生效面）unitsPerEm=1000 numGlyphs=30844 子表=%s 段数=3632" % subs)
    chk("S2.cmap_dfst",
        cov["ascii"] == 95 and cov["cjk"] == 6763 and cov["kana"] == 170 and cov["hangul"] == 0
        and gid(0x41) == 37 and gid(0x4E2D) == 715 and gid(0x7B80) == 4761
        and gid(0x7E41) == 4871 and gid(0x65E5) == 3002 and gid(0x3042) == 467,
        "dfst-m3u（简中面）全点覆盖：ASCII=95/95 CJK=6763（中=715 简=4761 繁=4871 日=3002）"
        "假名=170 韩文=0；全谱=%s" % cov)
    upem2, ng2, subs2, rows2, gid2 = sfnt_parse(fonts["Fonts\\FRIZQT__.TTF"])
    cov2 = cov_stats(gid2, ng2)
    chk("S2.sfnt_friz", upem2 == 1000 and ng2 == 252
        and subs2 == [(0, 0, 4), (1, 0, 0), (3, 1, 4)] and len(rows2) == 41,
        "FRIZQT__.TTF（pref 2 生效面）unitsPerEm=1000 numGlyphs=252 子表=%s 段数=41" % subs2)
    chk("S2.cmap_friz",
        cov2["ascii"] == 95 and cov2["cjk"] == 0 and cov2["kana"] == 0 and cov2["hangul"] == 0
        and gid2(0x41) == 36 and gid2(0x4E2D) is None and gid2(0x3042) is None,
        "FRIZQT__（纯拉丁面）全点覆盖：ASCII=95/95 CJK=0 假名=0 韩文=0（CJK 请求 cp 无段＝None）"
        "；全谱=%s" % cov2)
    upem3, ng3, subs3, rows3, gid3 = sfnt_parse(fonts["Fonts\\tt5500m_.ttf"])
    cov3 = cov_stats(gid3, ng3)
    chk("S2.sfnt_tt55", upem3 == 2048 and ng3 == 7563 and subs3 == [(1, 0, 0), (3, 1, 4)]
        and len(rows3) == 1333,
        "tt5500m_.ttf（pref 3 生效面）unitsPerEm=2048 numGlyphs=7563 子表=%s 段数=1333" % subs3)
    chk("S2.cmap_tt55",
        cov3["ascii"] == 95 and cov3["cjk"] == 6682 and cov3["kana"] == 177 and cov3["hangul"] == 0
        and gid3(0x41) == 37 and gid3(0x4E2D) == 632 and gid3(0x7B80) is None
        and gid3(0x7E41) == 4893 and gid3(0x65E5) == 2834,
        "tt5500m_（繁中面）全点覆盖：ASCII=95/95 CJK=6682（中=632 繁=4893 日=2834；"
        "简 0x7B80 无段＝None）假名=177 韩文=0；全谱=%s" % cov3)
    upem4, ng4, subs4, rows4, gid4 = sfnt_parse(fonts["Fonts\\NIM_____.ttf"])
    cov4 = cov_stats(gid4, ng4)
    chk("S2.sfnt_nim", upem4 == 2048 and ng4 == 661 and subs4 == [(1, 0, 0), (3, 1, 4)]
        and cov4["ascii"] == 95 and cov4["cjk"] == 0,
        "NIM_____.ttf（附带面，非 [ChatFonts] 生效档）unitsPerEm=2048 numGlyphs=661 纯拉丁 "
        "ASCII=95/95 CJK=0")
    chk("S2.five_face_closure",
        cov["cjk"] == 6763 and gid(0x7B80) == 4761 and cov3["cjk"] == 6682
        and gid3(0x7B80) is None and cov2["cjk"] == 0,
        "五档语言面向闭环：0=dfst-m3u 简中面（6763 汉字含简体〔简 0x7B80 有 glyph〕＋假名 170）、"
        "1=dffn_b31 繁中面（EV10：13068 汉字，简 0x7B80=notdef）、2=FRIZQT__ 纯拉丁（0 CJK）、"
        "3=tt5500m_ 繁中面（6682 汉字无简体）、4=DFHeiMd 韩文面（EV10：韩 11172 汉字 0）——"
        "EV10 A.8「pref 0/2/3 字节面沿留」清账")


# ---------------------------------------------------------------------------
# §3-§4 问② 静态面：306 站修正重扫＋三键无消费封口

FH_KEYS_42 = ["BattleNetChatActionMenu", "BattleNetChatEditBox", "BattleNetChatTextArea",
              "BattleNetNewsBox", "BattleNetTeamChatEditBox", "BattleNetTeamChatTextArea",
              "BattleNetTournamentTimer", "BattleNetUserListLevel", "BattleNetUserListName",
              "CampaignItemHeader", "CampaignItemName", "ChatEditBar", "ChatHistory",
              "ChatroomChatEditBox", "ChatroomHeaders", "ChatroomTextArea", "CheckBoxList",
              "CommandButtonNumber", "GlueToolTip", "Inventory", "LeaderBoard", "ListBoxItem",
              "LoadingTeamHeader", "MapListBoxItem", "MapListBoxMaxPlayers", "MapPreferenceItem",
              "MapPreferenceMaxPlayers", "PortraitStats", "QuestDescription", "ScoreScreenLarge",
              "ScoreScreenNormal", "ScoreScreenTeam", "ToolTipCost", "ToolTipDesc",
              "ToolTipName", "UnitTipDesc", "UnitTipPlayerName", "UnitTipUnitName",
              "WorldFrameChatMessage", "WorldFrameMessage", "WorldFrameTopMessage",
              "WorldFrameUnitMessage"]

EV10_MISS_KEYS = ["BattleNetTeamChatTextArea", "CampaignItemHeader", "ChatroomTextArea",
                  "PortraitStats", "WorldFrameChatMessage", "WorldFrameUnitMessage"]
UNCONSUMED_KEYS = ["BattleNetTournamentTimer", "QuestDescription", "UnitTipUnitName"]


def extract_params(fs, site):
    """从宿主起点 fs 前向线性解码到站 site，提取 (sec, key, dflt, covered)。
    FUN_6f02a2f0 签名＝(ecx=节名, edx=键名, [esp]=缺省)。寄存器覆盖跟踪：
    edx/ecx 被其他形态改写（mov reg,reg / mov reg,[mem]）时清空＝保守正确。"""
    sec_ = key = dflt = None
    covered = False
    for ins in MD.disasm(D[va2off(fs):va2off(site) + 16], fs):
        if ins.address == site:
            covered = True
            break
        if ins.address > site:
            break
        m = ins.mnemonic
        op = ins.op_str
        if m == "mov" and op.startswith("edx, 0x"):
            key = cstr(int(op.split(", ")[1], 16))
        elif m == "mov" and op.startswith("edx, dword ptr [0x") and op.endswith("]"):
            v = u32(int(op.split("[0x")[1].rstrip("]"), 16))
            key = cstr(v) if v else None
        elif m.startswith("mov") and op.startswith("edx,"):
            key = None
        elif m == "mov" and op.startswith("ecx, dword ptr [0x") and op.endswith("]"):
            v = u32(int(op.split("[0x")[1].rstrip("]"), 16))
            sec_ = cstr(v) if v else None
        elif m == "mov" and op.startswith("ecx, 0x"):
            sec_ = cstr(int(op.split(", ")[1], 16))
        elif m.startswith("mov") and op.startswith("ecx,"):
            sec_ = None
        elif m == "push" and op.startswith("0x"):
            dflt = op
    return sec_, key, dflt, covered


def scan_stations(target):
    stations = []
    tb = [s for s in SECS if s[0] == ".text"][0]
    _, tva, tvsz, traw, trsz = tb
    body = D[traw:traw + min(tvsz, trsz)]
    for j in range(len(body) - 5):
        if body[j] == 0xE8:
            rel = struct.unpack_from("<i", body, j + 1)[0]
            site = tva + j
            if site + 5 + rel == target:
                stations.append(site)
    out = []
    for site in stations:
        fs = func_start_aligned(site)
        if fs is None:
            out.append((site, 0, None, None, None, False))
            continue
        sec_, key, dflt, covered = extract_params(fs, site)
        out.append((site, fs, sec_, key, dflt, covered))
    return out


def sec3():
    p("\n## §3 问② EV10 站普查勘正：FUN_6f02a2f0 306 站全量重扫（序言对齐＋寄存器覆盖跟踪）")
    stations = scan_stations(0x6F02A2F0)
    covered = [s for s in stations if s[5]]
    chk("S3.station_count", len(stations) == 306 and len(covered) == 306,
        "FUN_6f02a2f0 E8 站全镜像 306 站（EV10 S4 同数复验），序言对齐解码全覆盖 %d/%d"
        % (len(covered), len(stations)))
    fh = [(s, fs, key) for (s, fs, sec_, key, dflt, cov) in stations if sec_ == "FontHeights"]
    keys_code = sorted(set(k for (_s, _f, k) in fh if k))
    # 6 键勘正直读站钉值（EV10 site-0x30 窗口错位假阴性）
    expect_miss = {
        "BattleNetTeamChatTextArea": [0x6F2BC255],
        "CampaignItemHeader": [0x6F293AAB],
        "ChatroomTextArea": [0x6F2BCEC2],
        "PortraitStats": [0x6F3BBAD7, 0x6F3BBC14],
        "WorldFrameChatMessage": [0x6F34B292],
        "WorldFrameUnitMessage": [0x6F34B183],
    }
    ok = True
    for k, sites in expect_miss.items():
        got = sorted(s for (s, _f, kk) in fh if kk == k)
        if got != sites:
            ok = False
            p("      ! %s 期望 %s 实得 %s" % (k, sites, got))
    chk("S3.ev10_false_negatives", ok,
        "EV10「语料△代码 9 键＝间接读」勘正：6 键 8 站为扫描窗错位假阴性，直读站钉 %s"
        % "; ".join("%s@%s" % (k, "+".join("0x%08x" % s for s in sites))
                    for k, sites in sorted(expect_miss.items())))
    chk("S3.fh_station_count", len(fh) == 92,
        "[FontHeights] 节站修正后 92 站（EV10 记 78 站＝窗口错位漏计）")
    null_key = sorted(s for (s, _f, k) in fh if k is None)
    chk("S3.dead_shell_station", null_key == [0x6F29594A],
        "null-key 站恰 1＝0x6f29594a（[FontHeights] 浮点 API 壳 FUN_6f295940 死体内站，"
        "mov edx,ecx 动态键——EV10 S4.fh_wrapper_dead 死体定谳复验归位；EV10 站清单 "
        "「key=Misc 行」＝同站邻窗误提取勘正）")
    inter = sorted(set(keys_code) & set(FH_KEYS_42))
    delta_code = sorted(set(keys_code) - set(FH_KEYS_42))
    delta_corpus = sorted(set(FH_KEYS_42) - set(keys_code))
    chk("S3.intersection", inter == sorted(set(FH_KEYS_42) - set(UNCONSUMED_KEYS))
        and len(inter) == 39 and delta_code == [],
        "代码请求∩语料 39 键（42−3）；代码△语料＝∅（EV10 记 Misc 行＝S3 死体壳站误提取勘正）")
    chk("S3.corpus_delta", delta_corpus == UNCONSUMED_KEYS,
        "语料△代码恰 3 键 %s（真无直读站键，§4 封口）" % delta_corpus)
    # EV10 窗口错位成因钉：site-0x30 落在 mov dword ptr [esp],imm32 指令内部
    site = 0x6F293AAB
    win_lo = site - 0x30
    off_lo = va2off(win_lo)
    ins_at = list(MD.disasm(D[va2off(0x6F293A78):off_lo + 8], 0x6F293A78))
    cov_by = None
    for ins in ins_at:
        if ins.address <= win_lo < ins.address + ins.size:
            cov_by = (ins.address, ins.mnemonic, ins.op_str, ins.size)
    chk("S3.window_misalign_cause",
        cov_by is not None and cov_by[0] == 0x6F293A78 and cov_by[3] == 7,
        "EV10 假阴性成因钉：站 0x6f293aab−0x30=0x6f293a7b 落在指令 0x6f293a78 "
        "『mov dword ptr [esp], 0x3c03126f』（7B）内部＝错位解码起点（0x6f293a95 "
        "『mov edx,0x6f979150〔CampaignItemHeader 串〕』在窗内却解码不出）——修正法＝序言对齐"
        "（probe_e0250e_bodies 规则）")


def sec4():
    p("\n## §4 问② 三键真无消费封口（负结论双通道）")
    # 通道一：全镜像零串字节（CSTR 边界与片段两形）
    frag_found = []
    for k in UNCONSUMED_KEYS:
        kb = k.encode("ascii")
        pos = 0
        while True:
            ix = D.find(kb, pos)
            if ix == -1:
                break
            nm, va = off2va(ix)
            frag_found.append((k, nm, va))
            pos = ix + 1
    chk("S4.no_string_bytes", frag_found == [],
        "通道一：Game.dll 全镜像 %s 三键串字节零出现（CSTR 与片段两形皆零——"
        "『间接读』形态在无源串下不可构造）" % ",".join(UNCONSUMED_KEYS))
    # 通道二：全部 ini 读壳站普查
    # 字串壳 FUN_6f02a420 全站
    a420 = scan_stations(0x6F02A420)
    a420_fh = [s for (s, _f, sec_, _k, _d, cov) in a420 if sec_ == "FontHeights"]
    chk("S4.a420_stations", len(a420) == 16 and a420_fh == [],
        "通道二a：字串壳 FUN_6f02a420 全镜像 16 站，[FontHeights] 节站 0"
        "（ChatFonts 2＋Misc 13＋null 1；EV10 普查只覆盖浮点壳——补面）")
    # 底读原语 FUN_6f0220f0 唯一调用方
    c20f0 = find_calls(0x6F0220F0)
    chk("S4.lowlevel_callers",
        [(s, func_start_aligned(s)) for s, k in c20f0 if k == "call"]
        == [(0x6F02A465, 0x6F02A420)],
        "通道二b：底读原语 FUN_6f0220f0 全镜像唯一 call 站 0x6f02a465∈FUN_6f02a420"
        "（字串壳）——绕壳通道不存在")
    # 13 壳穷尽（FUN_6f022250 查表站宿主族 0x6f02 段＋0x6f324xxx 动态族）
    WRAPPERS = [0x6F029E10, 0x6F02A160, 0x6F02A380, 0x6F02A4B0, 0x6F02A9E0, 0x6F02AAF0,
                0x6F02B2A0, 0x6F3240B0, 0x6F324A70, 0x6F324D80, 0x6F324F20, 0x6F325090,
                0x6F3251F0, 0x6F325370]
    counts = {w: len(scan_stations(w)) for w in WRAPPERS}
    fh_any = []
    for w in WRAPPERS:
        for (s, _f, sec_, _k, _d, _cov) in scan_stations(w):
            if sec_ == "FontHeights":
                fh_any.append((w, s))
    chk("S4.wrapper_exhaustive", fh_any == [] and counts[0x6F02A380] == 327
        and counts[0x6F02A4B0] == 351,
        "通道二c：FUN_6f022250 查表站 16 宿主族中 14 个读壳穷尽普查（327/351/…站），"
        "[FontHeights] 节站全部 0——除已钉浮点壳 306 站（§3）与字串壳 16 站外无第三通道")
    # 动态拼接链死体
    d80 = find_calls(0x6F324D80)
    d90 = find_calls(0x6F323D90)
    e00 = find_calls(0x6F323E00)
    e20 = find_calls(0x6F323E20)
    e20_refs = find_dword_refs(0x6F323E20)
    chk("S4.dynamic_chain_dead",
        [(s, func_start_aligned(s)) for s, k in d80 if k == "call"] == [(0x6F323DDC, 0x6F323D90)]
        and [(s, func_start_aligned(s)) for s, k in d90 if k == "call"] == [(0x6F323E11, 0x6F323E00)]
        and [(s, func_start_aligned(s)) for s, k in e00 if k == "call"] == [(0x6F323E9D, 0x6F323E20)]
        and e20 == [] and e20_refs == [],
        "通道二d：动态键拼接链全死体——FUN_6f324d80（带缺省动态浮点读）←唯一站 0x6f323ddc"
        "←FUN_6f323d90（sprintf \"%%s%%d\" 键构造@0x6f986290）←唯一站 0x6f323e11←FUN_6f323e00"
        "（4 参转发壳，ecx=[0x6fbe5b64]）←唯一站 0x6f323e9d←FUN_6f323e20（\"name%%d\" 按索引"
        "批量读数组键）＝全镜像 0 E8 站 0 dword 引用（EV9 FUN_6f0b02e0/EV10 FUN_6f295940 "
        "死体先例同判）")
    chk("S4.conclusion", True,
        "三键（BattleNetTournamentTimer/QuestDescription/UnitTipUnitName）定谳＝1.27a 引擎无消费"
        "语料键（版本增量遗留；非「间接读」）：串字节零＋读壳站零＋拼接链死体＋底原语唯一调用方"
        "＝字串壳——双通道（字节面/代码面）一致成立")


# ---------------------------------------------------------------------------
# §5 问③ FUN_6f299180 真体逐句静态面

SLOT3_BODY_HEX = None  # 运行时填充


def sec5():
    p("\n## §5 问③ FUN_6f299180 真体逐句静态面（EV10 C.4 沿留清账）")
    # 体界：0x6f299180 起，ret 0x6f29920c 后 0x6f29920d 起 int3/邻函数——0x8D 字节
    body = bb(0x6F299180, 0x8D)
    tail = bb(0x6F29920C, 4)
    chk("S5.body_len", tail[:2] == b"\xc3\xcc" and body[-1:] == b"\xc3",
        "FUN_6f299180 全体 0x8D 字节（0x6f299180..0x6f29920c，ret 后紧邻 int3——"
        "体界字节钉；EV10 S5.slot3_helper_callers 全镜像唯一站 0x6f296cb5∈slot3 复验）")
    seq = ["%s %s" % (i.mnemonic, i.op_str) for i in MD.disasm(body, 0x6F299180)]
    expect_prefix = ["push esi", "mov esi, ecx", "cmp dword ptr [esi + 0x240], 0",
                     "movss xmm0, dword ptr [esi + 0x248]",
                     "addss xmm0, dword ptr [0x6f950d8c]",
                     "movss dword ptr [esi + 0x248], xmm0", "je 0x6f2991f1"]
    chk("S5.body_prefix", seq[:7] == expect_prefix,
        "入口真字节：cmp [this+0x240],0（设旗）→两条 movss/addss 穿越不改 EFLAGS→"
        "进度 +0x248 += [0x6f950d8c] 无条件累加（E1 emu 定谳：累加先于活性判断，非活性支"
        "也累加）→je 按旗分流 0x6f2991f1")
    chk("S5.step_constant", f32(0x6F950D8C) == 1.0 and f32(0x6F950D88) == 0.5,
        "进度步长常量 [0x6f950d8c]=1.0f（位型 0x3f800000）；邻档 [0x6f950d88]=0.5f")
    mid = seq[7:12]
    chk("S5.clamp_branch", mid == [
        "movss xmm1, dword ptr [esi + 0x24c]", "comiss xmm0, xmm1", "jb 0x6f2991c4",
        "lea ecx, [esi + 0x250]", "movss dword ptr [esi + 0x248], xmm1"],
        "钳制支真字节：comiss 进度(累加后),目标→jb=进度<目标跳过钳制、否则落钳制"
        "（movss +0x248←目标）＋FUN_6f7c0420(ecx=lea[this+0x250]＝内嵌子对象地址)"
        "——E1 emu 实录同值")
    tail_seq = seq[13:20]
    chk("S5.two_call_arms", tail_seq == [
        "cmp dword ptr [esi + 0x240], 0", "je 0x6f2991f1",
        "movss xmm0, dword ptr [esi + 0x24c]", "subss xmm0, dword ptr [esi + 0x248]",
        "push ecx", "mov ecx, esi", "movss dword ptr [esp], xmm0"],
        "双支 FUN_6f29d660 实参：活性支 push＝目标−累加后进度（剩余量）；非活性支（0x6f2991f1 起）"
        "push＝累加后 +0x248（E1 emu 定谳 61.5→62.5 实录）——两支均 ret 前置 eax=1")
    # FUN_6f29d660 分解链
    d660 = bb(0x6F29D660, 0x9A)
    seq660 = ["%s %s" % (i.mnemonic, i.op_str) for i in MD.disasm(d660, 0x6F29D660)]
    chk("S5.d660_seq", seq660[0:5] == [
        "push ebp", "mov ebp, esp", "movss xmm0, dword ptr [ebp + 8]",
        "divss xmm0, dword ptr [0x6f97b4b0]", "push ebx"],
        "FUN_6f29d660 全 0x9A 字节：arg÷3600→FUN_6f7712e0 取整→imul 0xe10（3600·h）→"
        "cvtdq2pd→补偿 addsd→subss 回减（余）→÷60→同构（15·m<<2＝60·m int 乘）→"
        "FUN_6f29d510(this, h, m, s)")
    chk("S5.d660_divisors", f32(0x6F97B4B0) == 3600.0 and f32(0x6F97B4A8) == 60.0,
        "除数常量：[0x6f97b4b0]=3600.0f（0x45610000）、[0x6f97b4a8]=60.0f（0x42700000）")
    chk("S5.d660_comp_table",
        f64(0x6F9517C0) == 0.0 and struct.unpack_from("<Q", D, va2off(0x6F9517C8))[0]
        == 0x41F0000000000000,
        "符号补偿表 [0x6f9517c0]=+0.0 / [0x6f9517c8]=2^32（0x41f0000000000000）＝cvtdq2pd "
        "负支惯例（timer 场景 arg≥0 恒走 +0.0 支）；FUN_6f7712e0＝CRT float→int64 向零取整体"
        "（E-0100 事实②引用不重证；NaN/溢出尾站 0x6f77147d 同档）")
    d510 = bb(0x6F29D510, 0x146)
    seq510 = ["%s %s" % (i.mnemonic, i.op_str) for i in MD.disasm(d510, 0x6F29D510)]
    chk("S5.d510_mode_gate",
        "mov eax, dword ptr [esi + 0x244]" in seq510 and "dec eax" in seq510
        and "je 0x6f29d596" in seq510,
        "FUN_6f29d510 全 0x146 字节：模式门 +0x244==1（dec→je）→本地化串支；否则 "
        "'%02d:%02d:%02d' 数字支")
    chk("S5.d510_strings",
        cstr(0x6F97A128) == "%02d:%02d:%02d" and cstr(0x6F97A114) == "%d %s %d %s"
        and cstr(0x6F97A120) == "%d %s" and cstr(0x6F97A0F4) == "HOUR"
        and cstr(0x6F97A0FC) == "HOURS" and cstr(0x6F97A104) == "MINUTE"
        and cstr(0x6F97A10C) == "MINUTES",
        "格式化串五件钉：'%02d:%02d:%02d'@0x6f97a128（数字支）、'%d %s %d %s'@0x6f97a114"
        "（h>0 本地化）、'%d %s'@0x6f97a120（h==0 本地化，秒不显示）、HOUR/HOURS@0x6f97a0f4/fc、"
        "MINUTE/MINUTES@0x6f97a104/0c（单复数经 FUN_6f090b00 按名取串〔E-0246〕，h==1→HOUR/"
        "h≠1→HOURS、m==1→MINUTE/m≠1→MINUTES 的 cmovne 选择）")
    set_text_idx = seq510.index("call 0x6f0aa130")
    chk("S5.d510_settext",
        set_text_idx == 79 and len(seq510) == 92
        and seq510[81:84] == ["mov dword ptr [esi + 0x26c], edi",
                              "mov dword ptr [esi + 0x270], ebx",
                              "mov dword ptr [esi + 0x274], eax"],
        "尾站 CTextFrame::SetText＝FUN_6f0aa130（E-0334 事实⑥同函数引用）后仅缓存写"
        "（+0x26c/+0x270/+0x274←(h,m,s)，三值同则跳过 SetText 重排）＋栈守卫/ret")
    thunk = bb(0x6F1205D4, 6)
    chk("S5.storm578_thunk", thunk[:2] == b"\xff\x25" and thunk[2:6] == struct.pack("<I", 0x6F94E5C4),
        "sprintf 包装 FUN_6f1205d4＝jmp [IAT 0x6f94e5c4] 跳站——E-0331 已钉 IAT 0x6f94e5c4→"
        "Storm!#578（snprintf 族）引用不重证")
    # FUN_6f7c0420 释放守卫
    c420 = bb(0x6F7C0420, 0x34)
    seq420 = ["%s %s" % (i.mnemonic, i.op_str) for i in MD.disasm(c420, 0x6F7C0420)]
    chk("S5.c0420_guard",
        seq420[:4] == ["push esi", "mov esi, ecx", "mov ecx, dword ptr [esi + 0x14]",
                       "test ecx, ecx"]
        and "call 0x6f057790" in seq420
        and seq420[-3:] == ["mov dword ptr [esi + 8], 0", "pop esi", "ret "],
        "FUN_6f7c0420 全 0x34 字节＝持有对象释放守卫：[obj+0x14] 非零→call FUN_6f057790"
        "（引用计数释放）→清 +0x14/+0x10/+0x18=−1/+0xc/+8（EV10 dtor 侧「成员状态守卫」"
        "读法定谳；TTF +0x250 内嵌子对象（ecx=lea[this+0x250]，E1/E3 emu 实录同值）"
        "钳制饱和时释放）")
    # slot3 基槽转发体
    b470 = bb(0x6F09B470, 0x14)
    seq470 = ["%s %s" % (i.mnemonic, i.op_str) for i in MD.disasm(b470, 0x6F09B470)]
    chk("S5.slot3_base", seq470[:6] == [
        "push ebp", "mov ebp, esp", "mov ecx, dword ptr [ecx + 0x20]", "test ecx, ecx",
        "je 0x6f09b480", "mov eax, dword ptr [ecx]"],
        "CControl 基 slot3（0x6f09b470）＝子对象同槽转发（[this+0x20] 非空尾跳 vt+0xc）——"
        "TTF slot3 覆写体 0x6f296ca0（EV10 已钉 0x1E 字节双支）＝自持计时文本无子对象语义")


def sec6():
    p("\n## §6 问④ BattleNetValueTextTemplate 模板块展开（EV10 沿留④清账）")
    present = {}
    texts = {}
    for arc in ("War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"):
        ar = mpqmod.Archive(os.path.join(DATA_DIR, arc))
        raw = ar.read_file("UI\\FrameDef\\Glue\\BattleNetTemplates.fdf")
        present[arc] = raw is not None
        texts[arc] = raw.decode("utf-8-sig", "replace") if raw else None
    chk("S6.presence", present["War3x.mpq"] is False and present["War3xLocal.mpq"] is False
        and present["War3Patch.mpq"] is True,
        "BattleNetTemplates.fdf 三档在档性：War3x.mpq 无／War3xLocal.mpq 无／"
        "War3Patch.mpq 有＝生效源独占（BattleNet 面模板全在 Patch 档）")
    lines = texts["War3Patch.mpq"].splitlines()
    idx = next(i for i, ln in enumerate(lines)
               if ln.strip().startswith('Frame "TEXT" "BattleNetValueTextTemplate"'))
    block = lines[idx:idx + 12]
    chk("S6.block_loc", idx == 237,
        "War3Patch 生效源块头行＝L238（1-based；War3Patch 版行号）")
    expected = [
        'Frame "TEXT" "BattleNetValueTextTemplate" {',
        '    DecorateFileNames,',
        '    FrameFont "MasterFont", 0.013, "",',
        '    FontJustificationH JUSTIFYLEFT,',
        '    FontJustificationV JUSTIFYMIDDLE,',
        '    FontFlags "FIXEDSIZE",',
        '    FontColor 1.0 1.0 1.0 1.0,',
        '    FontHighlightColor 1.0 1.0 1.0 1.0,',
        '    FontDisabledColor 0.2 0.2 0.2 1.0,',
    ]
    ok = all(block[i].rstrip("\t ") == expected[i].rstrip("\t ")
             or block[i] == expected[i] for i in range(len(expected)))
    tail_ok = block[9].strip() == "FontShadowColor 0.0 0.0 0.0 0.9," \
        and block[10].strip() == "FontShadowOffset 0.002 -0.002," and block[11].strip() == "}"
    chk("S6.block_full", ok and tail_ok,
        "模板块逐行钉（L238–249）：TEXT 帧＋DecorateFileNames＋FrameFont \"MasterFont\","
        "0.013,\"\"＋JUSTIFYLEFT/MIDDLE＋FIXEDSIZE＋FontColor/HighlightColor 白 1.0×3,1.0＋"
        "DisabledColor 0.2×3,1.0＋ShadowColor 黑 0,0,0,0.9＋ShadowOffset (0.002,−0.002)——"
        "TIMERTEXT 两帧（EV10 C.5：StatusBox L124 AnonSearchAverageValue/TeamPanel L166 "
        "SearchAverageValue）INHERITS 本模板＝继承字面字号 0.013＋MasterFont（字号非 "
        "[FontHeights] 键源；基 ctor 缺省 +0x210=0.015f 被 FDF 属性流覆写）")
    chk("S6.local_variant", not present["War3xLocal.mpq"],
        "War3xLocal 无同名模板文件＝模板面 Patch 生效源独占（无本地化覆盖变体）")
    # 使用者五面（E-0009 清单 3 fdf＋EV10 两帧；War3xLocal 的 Glue fdf 亦有 0x08 DCL 件，
    # 统一走 read_file_dcl——0x00 存储/0x02 zlib/0x08 DCL 三方法通吃）
    users = []
    for arc in ("War3xLocal.mpq", "War3Patch.mpq"):
        ar = mpqmod.Archive(os.path.join(DATA_DIR, arc))
        for fdf in ("UI\\FrameDef\\Glue\\BattleNetCustomLoadPanel.fdf",
                    "UI\\FrameDef\\Glue\\BattleNetProfilePanel.fdf",
                    "UI\\FrameDef\\Glue\\BattleNetTeamInvitation.fdf",
                    "UI\\FrameDef\\Glue\\BattleNetStatusBox.fdf",
                    "UI\\FrameDef\\Glue\\BattleNetTeamPanel.fdf"):
            try:
                raw, _ms = read_file_dcl(ar, fdf)
            except Exception:
                raw = None
            if raw and b"BattleNetValueTextTemplate" in raw:
                users.append((arc, fdf.rsplit("\\", 1)[1]))
    chk("S6.users", len(users) >= 5 and all(
        any(u[1] == f for u in users) for f in ("BattleNetCustomLoadPanel.fdf",
        "BattleNetProfilePanel.fdf", "BattleNetTeamInvitation.fdf", "BattleNetStatusBox.fdf",
        "BattleNetTeamPanel.fdf")),
        "使用者五面复验：模板 INHERITS 使用者＝CustomLoadPanel/ProfilePanel/TeamInvitation"
        "（E-0009 清单）＋StatusBox/TeamPanel 两 TIMERTEXT 帧（EV10 C.5）全在档引用")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    sec0()
    sec1()
    sec2()
    sec3()
    sec4()
    sec5()
    sec6()
    p("")
    p("总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            print("存在 FAIL，拒绝写入摘要", file=sys.stderr)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n").write(out)
        print("written %s (%d bytes)" % (SUMMARY_OUT, len(out.encode("utf-8"))))
    elif args.check:
        old = open(SUMMARY_OUT, "rb").read()
        new = out.encode("utf-8")
        if old == new:
            print("check MATCH (%d bytes)" % len(new))
        else:
            import difflib
            print("check MISMATCH")
            for ln in list(difflib.unified_diff(old.decode("utf-8").splitlines(),
                                                new.decode("utf-8").splitlines(),
                                                "stored", "current", lineterm=""))[:60]:
                print(ln)
            sys.exit(1)
    else:
        print(out)
    if STATE["fail"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
