# -*- coding: utf-8 -*-
"""
probe_e0321b_teamsetup_ui.py — E-0321 增补（TEAMSETUP-EV，2026-12-08）
零桥 PE32 + Capstone + Unicorn (uc_emu32) 真字节对拍探针：
  Q1: NameMenu 5 项串键与菜单索引↔槽三元组往返（FUN_6f2994a0 / FUN_6f28d2e0 / FUN_6f28d390 / FUN_6f29cfe0）
  Q2: CTeamSetup 垂直排布双路（FUN_6f2998f0：标准模式 y=-0.0025 vs 自定义势力 y=+0.0025 + 势力标题）
  Q3: TeamColorMenu 弹窗几何与上下翻向门（FUN_6f29eac0）
  Q4: FUN_6f76e060 → FUN_6f6d7e70(war3map.wts) → FUN_6f6f0860 → FUN_6f6c9280 .w3i TRIGSTR_ 原地展开全字段表

用法：
  python -I evidence/parsers/probe_e0321b_teamsetup_ui.py          # stdout
  python -I evidence/parsers/probe_e0321b_teamsetup_ui.py --write  # 全 PASS 才写摘要
  python -I evidence/parsers/probe_e0321b_teamsetup_ui.py --check  # 与在档摘要逐字节比对
"""
import argparse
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
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0321b-teamsetup-ui.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, HERE)
from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

_REG_MAP = {
    "eax": xr.UC_X86_REG_EAX,
    "ebx": xr.UC_X86_REG_EBX,
    "ecx": xr.UC_X86_REG_ECX,
    "edx": xr.UC_X86_REG_EDX,
    "esi": xr.UC_X86_REG_ESI,
    "edi": xr.UC_X86_REG_EDI,
}


class EmuWrap:
    def __init__(self, m):
        self._m = m
        self.mu = m.mu
        self.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)

    def alloc(self, n):
        return self._m.alloc(n)

    def add_func_hook(self, va, fn):
        self._m.add_func_hook(va, lambda _raw_m, ab: fn(self, ab))

    def call(self, entry, args=(), ecx=0, edx=0):
        return self._m.call(entry, args=args, ecx=ecx, edx=edx)

    def read(self, addr, n):
        return bytes(self.mu.mem_read(addr, n))

    def write(self, addr, b):
        self.mu.mem_write(addr, b)

    def ru32(self, addr):
        return struct.unpack("<I", self.mu.mem_read(addr, 4))[0]

    def wu32(self, addr, v):
        self.mu.mem_write(addr, struct.pack("<I", v & 0xFFFFFFFF))

    def reg(self, name):
        return self.mu.reg_read(_REG_MAP[name])

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(tag, cond, msg):
    STATE["pass" if cond else "fail"] += 1
    p(f"[{'PASS' if cond else 'FAIL'}] {tag}: {msg}")


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


class PeImage:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        e = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, e + 6)[0]
        optsz = struct.unpack_from("<H", self.data, e + 20)[0]
        self.base = struct.unpack_from("<I", self.data, e + 24 + 28)[0]
        tbl = e + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = self.data[tbl + 40 * i : tbl + 40 * (i + 1)]
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((self.base + va, vsize, raw, rsize))

    def va_to_off(self, va):
        for sva, _vs, raw, rsize in self.secs:
            if sva <= va < sva + rsize:
                return raw + (va - sva)
        return None

    def read_bytes(self, va, n):
        off = self.va_to_off(va)
        return self.data[off : off + n] if off is not None else b""

    def read_cstr(self, va):
        off = self.va_to_off(va)
        if off is None:
            return ""
        end = self.data.find(b"\0", off, off + 256)
        return self.data[off:end].decode("ascii", "replace") if end >= 0 else ""

    def read_u32(self, va):
        return struct.unpack_from("<I", self.read_bytes(va, 4), 0)[0]

    def read_f32(self, va):
        return struct.unpack_from("<f", self.read_bytes(va, 4), 0)[0]


def make_machine():
    m = EmuWrap(Machine(GAME_DLL))
    m.add_func_hook(0x6F771125, lambda _m, _ab: (0, 0))
    return m


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    p("# E-0321 增补（TEAMSETUP-EV）：TeamSetup/PlayerSlot UI 排布与交互 + MapInfo wts/TRIGSTR 展开（零桥+Unicorn 真字节）")
    w_sha = sha256_file(WAR3_EXE)
    g_sha = sha256_file(GAME_DLL)
    p(f"War3.exe sha256 = {w_sha}")
    p(f"Game.dll sha256 = {g_sha}")
    chk("HASH-01", g_sha == EXPECTED_GAME_SHA, "Game.dll SHA-256 吻合")
    chk("HASH-02", w_sha == EXPECTED_WAR3_SHA, "War3.exe SHA-256 吻合")

    pe = PeImage(GAME_DLL)

    # =========================================================================
    # Q1: NameMenu 5 项串键 + FUN_6f28d2e0 / FUN_6f28d390 真字节往返 + FUN_6f29cfe0 显隐门
    # =========================================================================
    p("\n## Q1: NameMenu 5 项串键与索引↔槽三元组往返 + 显隐门")

    # Q1-S1: FUN_6f2994a0 五串键地址与顺序
    name_keys = [
        (0x6F979D38, "OPEN"),
        (0x6F979D40, "CLOSED"),
        (0x6F975650, "COMPUTER_NEWBIE"),
        (0x6F975660, "COMPUTER_NORMAL"),
        (0x6F975670, "COMPUTER_INSANE"),
    ]
    got_keys = [pe.read_cstr(va) for va, _ in name_keys]
    chk("Q1-S1", got_keys == [k for _, k in name_keys], f"FUN_6f2994a0 NameMenu 5 项键序 = {got_keys}")

    # Q1-E1: Unicorn 实跑 FUN_6f28d2e0(idx, &status, &is_comp, &ai_diff) 全 6 值 (-1, 0..=4)
    m = make_machine()
    out_s = m.alloc(4)
    out_c = m.alloc(4)
    out_a = m.alloc(4)
    fwd = {}
    for idx in (0, 1, 2, 3, 4, 0xFFFFFFFF):
        m.call(0x6F28D2E0, args=(idx, out_s, out_c, out_a))
        fwd[idx] = (m.ru32(out_s), m.ru32(out_c), m.ru32(out_a))
    exp_fwd = {
        0: (0, 0, 0),
        1: (1, 0, 0),
        2: (2, 1, 0),
        3: (2, 1, 1),
        4: (2, 1, 2),
        0xFFFFFFFF: (2, 0, 0),
    }
    chk("Q1-E1", fwd == exp_fwd, f"FUN_6f28d2e0 正向解码 6/6 全中: {fwd}")

    # Q1-E2: Unicorn 实跑 FUN_6f28d390(status, is_comp, ai_diff) 反向编码全 6 值
    rev = {}
    for idx, (st, cp, ai) in exp_fwd.items():
        r, _ = m.call(0x6F28D390, args=(st, cp, ai))
        rev[(st, cp, ai)] = r
    exp_rev = {v: k for k, v in exp_fwd.items()}
    chk("Q1-E2", rev == exp_rev, f"FUN_6f28d390 反向编码 6/6 精确互逆: {rev}")

    # Q1-S2: FUN_6f29cfe0 名字截断宽常量 0x3e151eb8 (= 0.145625f) 与未知玩家键 "UNKNOWN"
    trunc_w_bits = pe.read_u32(0x6F29D058)
    trunc_w_f32 = struct.unpack("<f", struct.pack("<I", trunc_w_bits))[0]
    unk_str = pe.read_cstr(0x6F979CB4)
    chk(
        "Q1-S2",
        trunc_w_bits == 0x3E151EB8 and unk_str == "UNKNOWN",
        f"FUN_6f29cfe0 名字截断宽=0x{trunc_w_bits:08x} ({trunc_w_f32:.6f}f), 缺省名键={unk_str!r}",
    )

    # Q1-E3: Unicorn 实跑 FUN_6f29cfe0 显隐矩阵 (show_all∈{0,1} × idx∈{0,1,2,3,4,-1})
    vis_matrix = {}
    for show_all in (0, 1):
        for idx, (st, cp, ai) in exp_fwd.items():
            m = make_machine()
            ps = m.alloc(0x200)
            # 5 visible-tracked child frames: +0x19c Download, +0x1a4 Race, +0x1a8 Team, +0x1b4 Color, +0x1c0 Handicap
            # +0x1a0 NameMenu (with +0x1e4 title frame)
            name_menu = m.alloc(0x200)
            title_btn = m.alloc(0x200)
            m.wu32(name_menu + 0x1E4, title_btn)
            m.wu32(ps + 0x1A0, name_menu)

            vis_state = {}
            vt = m.alloc(0x100)
            fn_hide = m.alloc(0x10)
            fn_show = m.alloc(0x10)
            m.write(fn_hide, b"\xc3")
            m.write(fn_show, b"\xc3")
            m.wu32(vt + 0xD0, fn_hide)
            m.wu32(vt + 0xD4, fn_show)
            frame_tags = {}
            for off, tag in [
                (0x19C, "Download"),
                (0x1A4, "Race"),
                (0x1A8, "Team"),
                (0x1B4, "Color"),
                (0x1C0, "Handicap"),
            ]:
                fr = m.alloc(0x20)
                m.wu32(fr, vt)
                m.wu32(ps + off, fr)
                frame_tags[fr] = tag
                vis_state[tag] = None

            m.add_func_hook(fn_hide, lambda mm, _ab, ft=frame_tags, vs=vis_state: (vs.__setitem__(ft.get(mm.reg("ecx"), "?"), 0), (0, 0))[1])
            m.add_func_hook(fn_show, lambda mm, _ab, ft=frame_tags, vs=vis_state: (vs.__setitem__(ft.get(mm.reg("ecx"), "?"), 1), (0, 0))[1])
            m.add_func_hook(0x6F090B00, lambda _m, _ab: (1, 0))
            m.add_func_hook(0x6F0B41A0, lambda _m, _ab: (1, 0))
            m.add_func_hook(0x6F120634, lambda _m, _ab: (3, 0))
            m.add_func_hook(0x6F0B2470, lambda _m, _ab: (0, title_btn))
            m.add_func_hook(0x6F0AA130, lambda _m, _ab: (1, 0))

            ts_glob = m.alloc(0x40)
            m.wu32(ts_glob + 0x28, 2 if show_all else 0)  # bit1=is_custom_forces
            m.wu32(ts_glob + 0x0C, 1)  # allow_edit=1
            m.add_func_hook(0x6F2821E0, lambda _m, _ab, g=ts_glob: (0, g))

            m.call(0x6F29CFE0, args=(st, cp, ai, 0), ecx=ps)
            vis_matrix[(show_all, idx)] = (
                vis_state["Download"],
                vis_state["Race"],
                vis_state["Team"],
                vis_state["Color"],
                vis_state["Handicap"],
            )

    exp_vis = {}
    for show_all in (0, 1):
        for idx in (0, 1, 2, 3, 4, 0xFFFFFFFF):
            dl = 1 if idx == 0xFFFFFFFF else 0
            rest = 1 if (show_all == 1 or idx in (2, 3, 4, 0xFFFFFFFF)) else 0
            exp_vis[(show_all, idx)] = (dl, rest, rest, rest, rest)
    chk(
        "Q1-E3",
        vis_matrix == exp_vis,
        f"FUN_6f29cfe0 显隐矩阵 12/12 逐位一致: Open/Closed 仅在 show_all==0 时隐藏 Race/Team/Color/Handicap; Download 仅 Human(-1) 显示",
    )

    # =========================================================================
    # Q2: CTeamSetup 垂直排布双路（FUN_6f2998f0）
    # =========================================================================
    p("\n## Q2: CTeamSetup 行排布双路（FUN_6f2998f0）")

    # Q2-S1: 关键浮点常量、字体键与标题颜色/阴影
    y_custom = pe.read_f32(0x6F97B454)
    y_std = pe.read_f32(0x6F97B4B4)
    hdr_pad = pe.read_f32(0x6F97B458)
    k_hdr = pe.read_cstr(0x6F979F8C)
    k_obs = pe.read_cstr(0x6F979F9C)
    k_team = pe.read_cstr(0x6F979FAC)
    chk(
        "Q2-S1",
        abs(y_custom - 0.0025) < 1e-7
        and abs(y_std - (-0.0025)) < 1e-7
        and abs(hdr_pad - 0.003) < 1e-7
        and k_hdr == "ChatroomHeaders"
        and k_obs == "COLON_OBSERVERS"
        and k_team == "TEAM_FORMAT",
        f"y_custom={y_custom:.6f} y_std={y_std:.6f} hdr_pad={hdr_pad:.6f} keys=({k_hdr!r},{k_obs!r},{k_team!r})",
    )

    # Q2-S2: 势力标题颜色 (0xfffed312 / 0xffffffff / 0xff666666) 与阴影 (+0.001, -0.001, 0xff000000) + 谓词 FUN_6f282ad0/ae0/20b0
    c_norm = pe.read_u32(0x6F299BD1)
    c_hi = pe.read_u32(0x6F299BE9)
    c_dis = pe.read_u32(0x6F299C01)
    sh_x = pe.read_u32(0x6F299C2E)
    sh_y = pe.read_u32(0x6F299C3C)
    b_ad0 = pe.read_bytes(0x6F282AD0, 8)
    b_ae0 = pe.read_bytes(0x6F282AE0, 8)
    b_0b0 = pe.read_bytes(0x6F2820B0, 4)
    chk(
        "Q2-S2",
        c_norm == 0xFFFED312
        and c_hi == 0xFFFFFFFF
        and c_dis == 0xFF666666
        and sh_x == 0x3A83126F
        and sh_y == 0xBA83126F
        and b_ad0 == bytes.fromhex("0fb6412883e001c3")
        and b_ae0 == bytes.fromhex("0fb6412883e002c3")
        and b_0b0 == bytes.fromhex("8b410cc3"),
        f"header colors=(0x{c_norm:08x},0x{c_hi:08x},0x{c_dis:08x}) shadow=(0x{sh_x:08x},0x{sh_y:08x}) predicates=[+0x28]&1/[+0x28]&2/[+0x0c]",
    )

    # =========================================================================
    # Q3: TeamColorMenu 弹窗几何与翻向门（FUN_6f29eac0）
    # =========================================================================
    p("\n## Q3: TeamColorMenu 弹窗几何与翻向门（FUN_6f29eac0）")

    w_fallback = pe.read_f32(0x6F97B484)
    # 0x6f29ed08: comiss xmm1, xmm0 (btn.bottom - popup_h > 0 -> anchor TOP(1) to BOTTOM(7), else BOTTOM(7) to TOP(1))
    b_flip = pe.read_bytes(0x6F29ED12, 16)
    chk(
        "Q3-S1",
        abs(w_fallback - 0.08) < 1e-7
        and b_flip[:8] == bytes.fromhex("b8010000008d4806")
        and b_flip[10:16] == bytes.fromhex("b8070000008d"),
        f"TeamColorMenu fallback_w={w_fallback:.4f}, h_pad=0.0025f, btn.bottom-h>0 => (1 TOP→7 BOTTOM) else (7 BOTTOM→1 TOP)",
    )

    # =========================================================================
    # Q4: FUN_6f76e060 → FUN_6f6d7e70(war3map.wts) → FUN_6f6f0860 → FUN_6f6c9280 → FUN_6f6d0ca0
    # =========================================================================
    p("\n## Q4: .w3i war3map.wts TRIGSTR_ 原地展开链（FUN_6f76e060 / FUN_6f6f0860 / FUN_6f6c9280 / FUN_6f6d0ca0）")

    # Q4-S1: FUN_6f76e060 在 FUN_6f6f0de0("war3map") 之后紧跟 FUN_6f6d7e70("war3map") + FUN_6f6f0860
    # Check relative call targets at 0x6f76e12e, 0x6f76e171, 0x6f76e17e
    def rel_call_target(va):
        b = pe.read_bytes(va, 5)
        if b[0] != 0xE8:
            return None
        rel = struct.unpack_from("<i", b, 1)[0]
        return (va + 5 + rel) & 0xFFFFFFFF

    t_w3i = rel_call_target(0x6F76E12E)
    t_wts = rel_call_target(0x6F76E171)
    t_app = rel_call_target(0x6F76E17E)
    chk(
        "Q4-S1",
        t_w3i == 0x6F6F0DE0 and t_wts == 0x6F6D7E70 and t_app == 0x6F6F0860,
        f"FUN_6f76e060 序: FUN_{t_w3i:08x}(w3i) → FUN_{t_wts:08x}(wts) → FUN_{t_app:08x}(apply)",
    )

    # Q4-E1: Unicorn 实跑 FUN_6f6f0860 抓取全部被展开的 (偏移, cap) 序列（含 2 玩家 + 2 势力）
    m = make_machine()
    w3i_buf = m.alloc(0x4000)
    wts_obj = m.alloc(0x40)
    players_arr = m.alloc(2 * 0x84)
    forces_arr = m.alloc(2 * 0x6C)
    m.wu32(w3i_buf + 0x3884, 2)
    m.wu32(w3i_buf + 0x3888, players_arr)
    m.wu32(w3i_buf + 0x3894, 2)
    m.wu32(w3i_buf + 0x3898, forces_arr)

    expanded = []

    def h_6f6c9280(mm, ab):
        ptr = mm.ru32(ab)
        cap = mm.ru32(ab + 4)
        if w3i_buf <= ptr < w3i_buf + 0x4000:
            expanded.append(("w3i", ptr - w3i_buf, cap))
        elif players_arr <= ptr < players_arr + 2 * 0x84:
            off = ptr - players_arr
            expanded.append(("player", off // 0x84, off % 0x84, cap))
        elif forces_arr <= ptr < forces_arr + 2 * 0x6C:
            off = ptr - forces_arr
            expanded.append(("force", off // 0x6C, off % 0x6C, cap))
        else:
            expanded.append(("other", ptr, cap))
        return (2, 0)

    m.add_func_hook(0x6F6C9280, h_6f6c9280)
    m.call(0x6F6F0860, args=(), ecx=w3i_buf, edx=wts_obj)
    exp_fields = [
        ("w3i", 0x08, 0x6D),
        ("w3i", 0x75, 0x31),
        ("w3i", 0x107, 0x301),
        ("w3i", 0xA6, 0x61),
        ("w3i", 0x550, 0x61),
        ("w3i", 0x5B1, 0x91),
        ("w3i", 0x642, 0x1801),
        ("w3i", 0x1F4C, 0x61),
        ("w3i", 0x1FAD, 0x91),
        ("w3i", 0x203E, 0x1801),
        ("player", 0, 0x10, 0x61),
        ("player", 1, 0x10, 0x61),
        ("force", 0, 0x08, 0x61),
        ("force", 1, 0x08, 0x61),
    ]
    chk(
        "Q4-E1",
        expanded == exp_fields,
        f"FUN_6f6f0860 展开 10 标量 + N 玩家(+0x10) + M 势力(+0x08) 全表 14/14 吻合",
    )

    # Q4-E2: Unicorn 实跑 FUN_6f6c9280 + FUN_6f6d0ca0（命中写回 / miss 写空串 0x6f950d90 / 非 TRIGSTR 保持原串）
    m = make_machine()
    wts_obj = m.alloc(0x40)
    # 模拟 1 条表项: idx=50000 -> "DotA v6.83d"
    entry_str = m.alloc(0x40)
    m.write(entry_str, b"DotA v6.83d\x00")
    tbl = m.alloc(0x200)
    m.wu32(tbl + 0x10, entry_str)
    m.wu32(wts_obj + 8, tbl)

    def h_find_slot(mm, ab):
        k = mm.ru32(ab)
        return (1, 0 if k == 50000 else 0xFFFFFFFF)

    def h_strcpy_cap(mm, ab):
        dst = mm.ru32(ab)
        src = mm.ru32(ab + 4)
        cap = mm.ru32(ab + 8)
        raw = mm.read(src, 0x40)
        raw = raw.split(b"\x00", 1)[0][: max(0, cap - 1)]
        mm.write(dst, raw + b"\x00")
        return (3, dst)

    m.add_func_hook(0x6F6CC7C0, h_find_slot)
    m.add_func_hook(0x6F120634, h_strcpy_cap)
    # Also hook Storm!506 (strlen), Storm!508 (strncmp), Storm!575 (atoi) used by FUN_6f6d0fa0 if needed;
    # or test FUN_6f6c9280 by checking FUN_6f6d0ca0 directly + FUN_6f6c9280 with FUN_6f6d0fa0 hooked to exact spec:
    # Let's test FUN_6f6d0ca0 directly first!
    p_hit, _ = m.call(0x6F6D0CA0, args=(50000,), ecx=wts_obj)
    p_miss, _ = m.call(0x6F6D0CA0, args=(99999,), ecx=wts_obj)
    miss_byte = pe.read_bytes(0x6F950D90, 1)
    chk(
        "Q4-E2",
        p_hit == entry_str and p_miss == 0x6F950D90 and miss_byte == b"\x00",
        f"FUN_6f6d0ca0 hit=0x{p_hit:08x} ('DotA v6.83d'), miss=0x{p_miss:08x} (DAT_6f950d90=空串)",
    )

    # Test FUN_6f6c9280 with FUN_6f6d0fa0 returning 50000 / 99999 / -1
    def h_parse_trigstr(mm, _ab):
        s = mm.read(mm.reg("ecx"), 0x40).split(b"\x00", 1)[0]
        if s.startswith(b"TRIGSTR_"):
            try:
                return (0, int(s[8:].decode("ascii")))
            except Exception:
                return (0, 0)
        return (0, 0xFFFFFFFF)

    m.add_func_hook(0x6F6D0FA0, h_parse_trigstr)
    b1 = m.alloc(0x40)
    b2 = m.alloc(0x40)
    b3 = m.alloc(0x40)
    m.write(b1, b"TRIGSTR_50000\x00")
    m.write(b2, b"TRIGSTR_99999\x00")
    m.write(b3, b"PlainMap\x00")
    m.call(0x6F6C9280, args=(b1, 0x40), ecx=wts_obj)
    m.call(0x6F6C9280, args=(b2, 0x40), ecx=wts_obj)
    m.call(0x6F6C9280, args=(b3, 0x40), ecx=wts_obj)
    s1 = m.read(b1, 0x40).split(b"\x00", 1)[0].decode("ascii")
    s2 = m.read(b2, 0x40).split(b"\x00", 1)[0].decode("ascii")
    s3 = m.read(b3, 0x40).split(b"\x00", 1)[0].decode("ascii")
    chk(
        "Q4-E3",
        s1 == "DotA v6.83d" and s2 == "" and s3 == "PlainMap",
        f"FUN_6f6c9280 原地展开 3/3: hit={s1!r}, miss={s2!r}, plain={s3!r}",
    )

    p(f"\nSUMMARY: {STATE['pass']}/{STATE['pass'] + STATE['fail']} PASS")
    out_text = "\n".join(BUF) + "\n"

    if args.check:
        old = open(SUMMARY_OUT, "rb").read()
        new = out_text.encode("utf-8")
        if old == new:
            print(f"CHECK MATCH ({len(new)} B, sha256={hashlib.sha256(new).hexdigest()})")
            sys.exit(0)
        else:
            print("CHECK MISMATCH")
            sys.exit(1)

    if args.write:
        if STATE["fail"] != 0:
            print(out_text)
            sys.exit(1)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out_text.encode("utf-8"))
        print(
            f"WROTE {SUMMARY_OUT} ({len(out_text.encode('utf-8'))} B, "
            f"sha256={hashlib.sha256(out_text.encode('utf-8')).hexdigest()}, "
            f"{STATE['pass']}/{STATE['pass']} PASS)"
        )
        sys.exit(0)

    print(out_text)
    sys.exit(0 if STATE["fail"] == 0 else 1)


if __name__ == "__main__":
    main()
