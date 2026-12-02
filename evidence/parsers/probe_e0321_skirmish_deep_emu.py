#!/usr/bin/env python3
"""E-0321 零桥＋Unicorn 真字节对拍探针：Skirmish 深层三子面板全链（S5 纯取证窗）。

覆盖：
- Q1: CSkirmish 面板切换 (FUN_6f2c7160/6f2d9540/6f2e94c0) + CAdvancedOptionsPane::slot55 (0x6f2b7180)
      + 七对帧使能开关 (FUN_6f2b4730) + 旗标打包器 (FUN_6f2c1510, 勘正 E-0229⑤)
- Q2: CPlayerSlot::slot55 (0x6f290c90) 10 帧名 + 9B 槽记录带解码 (FUN_6f29a690, 闭 E-0277 未决③)
      + 5 setter 真字节执行 (FUN_6f29c5d0/6f29c260/6f29d1c0/6f29cd20/6f29c670, 精化 E-0277②)
      + 观战门下拉构造 (FUN_6f29eac0, 闭 E-0277 未决④)
- Q3: WorldEditData 3 份运行时配置档表 (0x6fb6a310..0x6fb6a4d0) + FUN_6f701fe0 (MapSizes)
      + FUN_6f702230 (TileSets) + MinimapImage 预览优先级链 (FUN_6f294f60/6f76e450/6f6e90d0/6f29c760,
      闭 E-0317 未决①)

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0321_skirmish_deep_emu.py
"""

import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "evidence", "parsers"))

from uc_emu32 import Machine  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0321-skirmish-deep-emu.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

DATA = open(GAME_DLL, "rb").read()
PE_OFF = struct.unpack_from("<I", DATA, 0x3C)[0]
N_SEC = struct.unpack_from("<H", DATA, PE_OFF + 6)[0]
OPT_SZ = struct.unpack_from("<H", DATA, PE_OFF + 20)[0]
IMAGE_BASE = struct.unpack_from("<I", DATA, PE_OFF + 24 + 28)[0]
SEC_OFF = PE_OFF + 24 + OPT_SZ
SECS = []
for _i in range(N_SEC):
    _o = SEC_OFF + _i * 40
    _vsz, _rva, _rsz, _raw = struct.unpack_from("<4I", DATA, _o + 8)
    SECS.append((_rva, max(_vsz, _rsz), _raw, _rsz))


def va_to_off(va):
    rva = va - IMAGE_BASE
    for srva, _svsz, sraw, srsz in SECS:
        if srva <= rva < srva + srsz:
            return sraw + (rva - srva)
    return None


def read_bytes(va, n):
    off = va_to_off(va)
    return DATA[off : off + n]


def read_u32(va):
    return struct.unpack_from("<I", DATA, va_to_off(va))[0]


def read_cstr(va, maxlen=128):
    off = va_to_off(va)
    end = DATA.find(b"\x00", off, off + maxlen)
    return DATA[off:end].decode("ascii")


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


def make_machine():
    m = EmuWrap(Machine(GAME_DLL))
    # 屏蔽安全 cookie 校验，避免合成栈帧触发 CRT 失败
    m.add_func_hook(0x6F771125, lambda _m, _ab: (0, 0))
    return m


def w_cstr(m, addr, text):
    m.write(addr, text.encode("ascii") + b"\x00")


def r_cstr(m, addr, maxlen=128):
    raw = m.read(addr, maxlen)
    idx = raw.find(b"\x00")
    return raw[:idx].decode("ascii", errors="replace") if idx >= 0 else raw.decode("ascii", errors="replace")


def fmt_c_printf(m, fmt, arg_va):
    """最小 cdecl snprintf 模拟：支持 %s / %u / %c / %02d / %s %u。"""
    out = []
    i = 0
    ap = arg_va
    while i < len(fmt):
        if fmt[i] == "%" and i + 1 < len(fmt):
            if fmt[i : i + 4] == "%02d":
                v = m.ru32(ap)
                ap += 4
                out.append(f"{v:02d}")
                i += 4
                continue
            ch = fmt[i + 1]
            if ch == "s":
                p = m.ru32(ap)
                ap += 4
                out.append(r_cstr(m, p) if p else "")
                i += 2
                continue
            if ch == "u":
                v = m.ru32(ap)
                ap += 4
                out.append(str(v))
                i += 2
                continue
            if ch == "c":
                v = m.ru32(ap) & 0xFF
                ap += 4
                out.append(chr(v))
                i += 2
                continue
        out.append(fmt[i])
        i += 1
    return "".join(out)


def install_storm_string_hooks(m):
    def h_strcpy(m, ab):
        dst = m.ru32(ab)
        src = m.ru32(ab + 4)
        cap = m.ru32(ab + 8)
        s = r_cstr(m, src, min(cap, 512)) if src else ""
        if cap > 0:
            s = s[: cap - 1]
            w_cstr(m, dst, s)
        return (3, len(s))

    def h_snprintf(m, ab):
        # cdecl: caller cleans stack -> argc = 0
        dst = m.ru32(ab)
        cap = m.ru32(ab + 4)
        fmt_p = m.ru32(ab + 8)
        fmt = r_cstr(m, fmt_p)
        res = fmt_c_printf(m, fmt, ab + 12)
        if cap > 0:
            res = res[: cap - 1]
            w_cstr(m, dst, res)
        return (0, len(res))

    m.add_func_hook(0x6F120634, h_strcpy)
    m.add_func_hook(0x6F1205D4, h_snprintf)


class Recorder:
    def __init__(self):
        self.lines = []
        self.passed = 0
        self.total = 0

    def log(self, line=""):
        self.lines.append(line)

    def check(self, tag, cond, detail):
        self.total += 1
        status = "PASS" if cond else "FAIL"
        if cond:
            self.passed += 1
        self.lines.append(f"[{status}] {tag}: {detail}")
        if not cond:
            raise AssertionError(f"{tag} FAILED: {detail}")


def run_all():
    rec = Recorder()
    game_sha = hashlib.sha256(DATA).hexdigest()
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    rec.log("# E-0321 Skirmish 深层三子面板全链零桥＋Unicorn 真字节对拍摘要（S5 纯取证窗）")
    rec.log(f"War3.exe sha256 = {exe_sha}")
    rec.log(f"Game.dll sha256 = {game_sha}")
    rec.check("HASH-01", game_sha == EXPECTED_GAME_SHA, "Game.dll SHA-256 吻合")
    rec.check("HASH-02", exe_sha == EXPECTED_EXE_SHA, "War3.exe SHA-256 吻合")

    # =====================================================================
    # Q1: Skirmish 面板切换 + CAdvancedOptionsPane 7 对控件与旗标打包器
    # =====================================================================
    rec.log("\n## Q1: CSkirmish 面板切换 + CAdvancedOptionsPane (slot55/FUN_6f2b4730/FUN_6f2c1510)")

    # Q1-S1: case9 (FUN_6f2c7160) 推 0 / case10 (FUN_6f2d9540) 推 1 调 FUN_6f2e94c0
    b_c9 = read_bytes(0x6F2C7160, 7)
    b_c10 = read_bytes(0x6F2D9540, 7)
    rec.check(
        "Q1-S1",
        b_c9[:2] == b"\x6a\x00" and b_c10[:2] == b"\x6a\x01",
        f"FUN_6f2c7160={b_c9.hex()} (push 0), FUN_6f2d9540={b_c10.hex()} (push 1)",
    )

    # Q1-S2: CSkirmish::slot55 按钮注册对 (AdvancedOptionsButton=9, MapInfoButton=10) 及构造尾置 +0x440=0
    b_adv_btn = read_bytes(0x6F2BFE45, 7)
    b_init_panel = read_bytes(0x6F2BFF4C, 16)
    rec.check(
        "Q1-S2",
        b_adv_btn[:2] == b"\x6a\x09"
        and struct.unpack_from("<I", b_adv_btn, 3)[0] == 0x6F980054
        and read_cstr(0x6F980054) == "AdvancedOptionsButton"
        and b_init_panel[6:16] == b"\xc7\x86\x40\x04\x00\x00\x00\x00\x00\x00",
        "CSkirmish::slot55 注册 AdvancedOptionsButton=9 并在构造尾写 [+0x440]=0 (MapInfoPanel)",
    )

    # Q1-E1/E2/E3: Unicorn 实跑 FUN_6f2e94c0(0 / 1 / 同态早退)
    m = make_machine()
    skirm = m.alloc(0x500)
    map_info_panel = 0x11110000
    adv_opt_panel = 0x22220000
    m.wu32(skirm + 0x2E8, map_info_panel)
    m.wu32(skirm + 0x2F4, adv_opt_panel)
    m.wu32(skirm + 0x438, map_info_panel)
    m.wu32(skirm + 0x43C, 0)
    m.wu32(skirm + 0x440, 0)
    m.wu32(0x6FB662E8, 1)

    fade_calls = []
    m.add_func_hook(0x6F7C0F10, lambda _m, _ab: (0, 0))
    m.add_func_hook(0x6F7C0C20, lambda _m, _ab: (1, 0))
    # FUN_6f02a2f0 返回浮点在 ST(0)，写成 fldz; ret 4 (d9 ee c2 04 00)
    m.write(0x6F02A2F0, b"\xd9\xee\xc2\x04\x00")

    def h_fade(m, ab):
        panel = m.ru32(ab)
        dur = m.ru32(ab + 4)
        target = m.ru32(ab + 8)
        tag = m.ru32(ab + 12)
        fade_calls.append((panel, dur, target, tag))
        return (4, 0)

    m.add_func_hook(0x6F3225F0, h_fade)

    # 同态早退：当前 +0x440 == 0，传 0 应不触发淡出
    m.call(0x6F2E94C0, args=(0,), ecx=skirm)
    rec.check(
        "Q1-E1",
        len(fade_calls) == 0 and m.ru32(skirm + 0x440) == 0 and m.ru32(0x6FB662E8) == 1,
        "FUN_6f2e94c0(0) 当 [+0x440]==0 早退，不触发淡出、不清挂起旗",
    )

    # 切到 AdvancedOptionsPanel (panel_id=1)
    m.call(0x6F2E94C0, args=(1,), ecx=skirm)
    rec.check(
        "Q1-E2",
        len(fade_calls) == 1
        and fade_calls[0][0] == map_info_panel
        and fade_calls[0][3] == 7
        and m.ru32(skirm + 0x43C) == map_info_panel
        and m.ru32(skirm + 0x438) == adv_opt_panel
        and m.ru32(skirm + 0x440) == 1
        and (m.ru32(0x6FB662E8) & 1) == 0,
        "FUN_6f2e94c0(1) 淡出旧 MapInfoPanel (tag=7)，+0x438→AdvancedOptionsPanel, +0x440=1, 清挂起旗",
    )

    # 切回 MapInfoPanel (panel_id=0)
    m.call(0x6F2E94C0, args=(0,), ecx=skirm)
    rec.check(
        "Q1-E3",
        len(fade_calls) == 2
        and fade_calls[1][0] == adv_opt_panel
        and fade_calls[1][3] == 7
        and m.ru32(skirm + 0x43C) == adv_opt_panel
        and m.ru32(skirm + 0x438) == map_info_panel
        and m.ru32(skirm + 0x440) == 0,
        "FUN_6f2e94c0(0) 淡出旧 AdvancedOptionsPanel (tag=7)，+0x438→MapInfoPanel, +0x440=0",
    )

    # Q1-E4: CAdvancedOptionsPane::slot55 (0x6f2b7180) 14 帧精确名称与偏移对拍
    m = make_machine()
    adv = m.alloc(0x200)
    found_names = []
    fake_frames = {}

    def h_find_frame(m, _ab):
        name = r_cstr(m, m.reg("ecx"))
        found_names.append(name)
        fr = m.alloc(0x200)
        # 填 +0x1e4/+0x1e8 供末尾 FUN_6f0be300 调
        m.wu32(fr + 0x1E4, m.alloc(0x20))
        m.wu32(fr + 0x1E8, m.alloc(0x20))
        fake_frames[name] = fr
        return (0, fr)

    m.add_func_hook(0x6F09EF40, h_find_frame)
    m.add_func_hook(0x6F0BE300, lambda _m, _ab: (1, 0))
    default_flags = []
    m.add_func_hook(0x6F2E76B0, lambda m, ab: (default_flags.append(m.ru32(ab)), (1, 0))[1])
    ret_adv, _ = m.call(0x6F2B7180, args=(0, 0), ecx=adv)
    expected_labels = [
        ("LockTeamsLabel", 0x168),
        ("TeamsTogetherLabel", 0x16C),
        ("AdvSharedControlLabel", 0x170),
        ("RandomRacesLabel", 0x174),
        ("RandomHeroLabel", 0x178),
        ("ObserversLabel", 0x17C),
        ("MapVisibilityLabel", 0x180),
    ]
    expected_ctrls = [
        ("LockTeamsCheckBox", 0x184),
        ("TeamsTogetherCheckBox", 0x188),
        ("AdvSharedControlCheckBox", 0x18C),
        ("RandomRacesCheckBox", 0x190),
        ("RandomHeroCheckBox", 0x194),
        ("ObserversMenu", 0x198),
        ("MapVisibilityMenu", 0x19C),
    ]
    ok_pairs = ret_adv == 1 and all(
        m.ru32(adv + off) == fake_frames[nm] for nm, off in expected_labels + expected_ctrls
    )
    rec.check(
        "Q1-E4",
        ok_pairs and len(found_names) == 14 and default_flags == [0x648],
        f"CAdvancedOptionsPane::slot55 绑定 7 Label + 7 Control 且尾调 FUN_6f2e5de0→FUN_6f2e76b0(0x648) 默认旗标={default_flags}",
    )

    # Q1-E5: FUN_6f2b4730 七对使能开关真字节执行 (idx=0..6 + 越界 7)
    m = make_machine()
    adv = m.alloc(0x200)
    enable_log = []
    stub_vt = m.alloc(0x140)
    stub_fn = m.alloc(0x20)
    m.write(stub_fn, b"\xc2\x04\x00")  # ret 4
    m.wu32(stub_vt + 0x10C, stub_fn)

    def h_enable(m, ab):
        enable_log.append((m.reg("ecx"), m.ru32(ab)))
        return (1, 0)

    m.add_func_hook(stub_fn, h_enable)
    pair_objs = []
    for i in range(7):
        lbl = m.alloc(0x10)
        ctl = m.alloc(0x10)
        m.wu32(lbl, stub_vt)
        m.wu32(ctl, stub_vt)
        m.wu32(adv + 0x168 + i * 4, lbl)
        m.wu32(adv + 0x184 + i * 4, ctl)
        pair_objs.append((lbl, ctl))
    for i in range(7):
        m.call(0x6F2B4730, args=(i, i & 1), ecx=adv)
    m.call(0x6F2B4730, args=(7, 1), ecx=adv)  # 越界早退
    ok_en = len(enable_log) == 14 and all(
        enable_log[i * 2] == (pair_objs[i][0], i & 1) and enable_log[i * 2 + 1] == (pair_objs[i][1], i & 1)
        for i in range(7)
    )
    rec.check(
        "Q1-E5",
        ok_en,
        "FUN_6f2b4730(0..6, en) 逐对调 (Label, Control)->vt+0x10c(en)，idx=7 越界早退",
    )

    # Q1-E6..E10: FUN_6f2c1510 旗标打包器全组合对拍（勘正 E-0229⑤）
    m = make_machine()
    adv = m.alloc(0x200)
    cbs = [m.alloc(0x200) for _ in range(5)]
    obs_menu = m.alloc(0x200)
    vis_menu = m.alloc(0x200)
    for idx, cb in enumerate(cbs):
        m.wu32(adv + 0x184 + idx * 4, cb)
    m.wu32(adv + 0x198, obs_menu)
    m.wu32(adv + 0x19C, vis_menu)

    cb_state = {cb: 0 for cb in cbs}
    m.add_func_hook(0x6F0BE360, lambda m, _ab: (1, cb_state.get(m.reg("ecx"), 0)))

    # 全关 + obs=0 + vis=0 -> 0x30 | 0x8 = 0x38
    m.wu32(obs_menu + 0x1F0, 0)
    m.wu32(vis_menu + 0x1F0, 0)
    f0, _ = m.call(0x6F2C1510, args=(), ecx=adv)
    rec.check("Q1-E6", f0 == 0x38, f"全关 + Observers=0(0x30) + Visibility=0(0x8) -> 0x{f0:x}")

    # 5 Checkbox 逐位测试
    expected_cb_bits = [0x600, 0x40, 0x10000, 0x40000, 0x20000]
    m.wu32(obs_menu + 0x1F0, 99)  # default -> 0
    m.wu32(vis_menu + 0x1F0, 99)  # >3 -> 0
    cb_got = []
    for idx, cb in enumerate(cbs):
        for k in cb_state:
            cb_state[k] = 0
        cb_state[cb] = 1
        fv, _ = m.call(0x6F2C1510, args=(), ecx=adv)
        cb_got.append(fv)
    rec.check(
        "Q1-E7",
        cb_got == expected_cb_bits,
        f"5 CheckBox 位码 = {[hex(x) for x in cb_got]} (LockTeams/TeamsTogether/AdvShared/RandomRaces/RandomHero)",
    )

    # ObserversMenu 0/1/2 + MapVisibilityMenu 0/1/2/3 全枚举
    for k in cb_state:
        cb_state[k] = 0
    m.wu32(vis_menu + 0x1F0, 99)
    obs_got = []
    for v in (0, 1, 2):
        m.wu32(obs_menu + 0x1F0, v)
        obs_got.append(m.call(0x6F2C1510, args=(), ecx=adv)[0])
    m.wu32(obs_menu + 0x1F0, 99)
    vis_got = []
    for v in (0, 1, 2, 3):
        m.wu32(vis_menu + 0x1F0, v)
        vis_got.append(m.call(0x6F2C1510, args=(), ecx=adv)[0])
    rec.check("Q1-E8", obs_got == [0x30, 0x20, 0x400000], f"ObserversMenu 0/1/2 -> {[hex(x) for x in obs_got]}")
    rec.check("Q1-E9", vis_got == [0x8, 0x1, 0x2, 0x4], f"MapVisibilityMenu 0/1/2/3 -> {[hex(x) for x in vis_got]}")

    # =====================================================================
    # Q2: CPlayerSlot 10 帧名 + 9B 槽记录带 (FUN_6f29a690) + 5 setter + 观战门
    # =====================================================================
    rec.log("\n## Q2: CTeamSetup / CPlayerSlot 9B 槽记录带 + 10 帧名 + 5 setter + 观战门 (闭 E-0277 未决③④)")

    # Q2-S1: CPlayerSlot::slot55 (0x6f290c90) 10 帧名常量核对
    ps_names_va = [
        (0x6F979D48, "DownloadValue", 0x19C),
        (0x6F979D58, "NameMenu", 0x1A0),
        (0x6F979D64, "RaceMenu", 0x1A4),
        (0x6F979D70, "TeamButton", 0x1A8),
        (0x6F979D8C, "TeamButtonArrow", 0x1AC),
        (0x6F979D7C, "TeamButtonTitle", 0x1B0),
        (0x6F979D9C, "ColorButton", 0x1B4),
        (0x6F979DA8, "ColorButtonValue", 0x1B8),
        (0x6F979DBC, "ColorButtonArrow", 0x1BC),
        (0x6F979DD0, "HandicapMenu", 0x1C0),
    ]
    rec.check(
        "Q2-S1",
        all(read_cstr(va) == nm for va, nm, _ in ps_names_va),
        "CPlayerSlot::slot55 10 帧名串常量逐一吻合 (+0x19c..+0x1c0)",
    )

    # Q2-E1/E2: Unicorn 实跑 FUN_6f29a690(slot, rec_9b, session, idx) — 普通玩家槽 & 观战槽(team=0x0c)
    m = make_machine()
    ts_obj = m.alloc(0x200)
    m.wu32(ts_obj + 0x190, 1)  # editable
    slot_obj = m.alloc(0x200)
    rec_buf = m.alloc(0x20)
    calls_9b = []

    m.add_func_hook(0x6F30E020, lambda m, _ab: (0, m.reg("ecx") & 0xFF))
    m.add_func_hook(0x6F30E100, lambda _m, _ab: (0, 0xCAFE0001))
    m.add_func_hook(0x6F29C5D0, lambda m, ab: (calls_9b.append(("download", m.ru32(ab))), (1, 0))[1])
    m.add_func_hook(
        0x6F29CFE0,
        lambda m, ab: (
            calls_9b.append(("name", m.ru32(ab), m.ru32(ab + 4), m.ru32(ab + 8), m.ru32(ab + 12))),
            (4, 0),
        )[1],
    )
    m.add_func_hook(0x6F29D1C0, lambda m, ab: (calls_9b.append(("team", m.ru32(ab))), (1, 0))[1])
    m.add_func_hook(0x6F29C260, lambda m, ab: (calls_9b.append(("color", m.ru32(ab))), (1, 0))[1])
    m.add_func_hook(0x6F29CD20, lambda m, ab: (calls_9b.append(("race", m.ru32(ab))), (1, 0))[1])
    m.add_func_hook(0x6F29C670, lambda m, ab: (calls_9b.append(("handicap", m.ru32(ab))), (1, 0))[1])
    m.add_func_hook(0x6F29C2A0, lambda _m, _ab: (calls_9b.append(("clear_color",)), (0, 0))[1])
    m.add_func_hook(0x6F29CDE0, lambda _m, _ab: (calls_9b.append(("clear_race",)), (0, 0))[1])
    m.add_func_hook(0x6F29C710, lambda _m, _ab: (calls_9b.append(("clear_handicap",)), (0, 0))[1])
    m.add_func_hook(0x6F30E890, lambda _m, _ab: (0, 0))  # offline
    m.add_func_hook(0x6F30DB40, lambda _m, _ab: (0, 0))  # local player_id=0
    m.add_func_hook(0x6F2821E0, lambda _m, _ab: (0, 0xBEEF0001))
    m.add_func_hook(0x6F282960, lambda m, ab: (4, 1 if m.ru32(ab) in (0, 1, 2) else 0))
    enable_bits = []
    m.add_func_hook(0x6F28E9F0, lambda m, ab: (enable_bits.append((m.ru32(ab), m.ru32(ab + 4))), (2, 0))[1])

    # 普通槽: [pid=1, dl=100, status=2(occ), comp=1, team=3, color=5, race=8(NE), ai=2(Insane), hcap=80]
    m.write(rec_buf, bytes([1, 100, 2, 1, 3, 5, 8, 2, 80]))
    m.call(0x6F29A690, args=(slot_obj, rec_buf, 0x1000, 4), ecx=ts_obj)
    rec.check(
        "Q2-E1",
        calls_9b
        == [
            ("download", 100),
            ("name", 2, 1, 2, 0xCAFE0001),
            ("team", 3),
            ("color", 5),
            ("race", 8),
            ("handicap", 80),
        ]
        and enable_bits == [(1, 1), (2, 1), (4, 1), (8, 0), (0x10, 0)],
        f"普通 9B 槽解包+5 控件使能位完全吻合: {calls_9b}",
    )

    # 观战槽: team=0x0c -> 跳过 color/race/handicap setter，走清隐三连
    calls_9b.clear()
    enable_bits.clear()
    m.write(rec_buf, bytes([2, 0xFF, 2, 0, 0x0C, 0, 1, 1, 100]))
    m.call(0x6F29A690, args=(slot_obj, rec_buf, 0x1000, 5), ecx=ts_obj)
    rec.check(
        "Q2-E2",
        calls_9b
        == [
            ("download", 0xFF),
            ("name", 2, 0, 1, 0xCAFE0001),
            ("team", 0x0C),
            ("clear_color",),
            ("clear_race",),
            ("clear_handicap",),
        ],
        f"观战槽 (rec[4]==0x0c) 走清隐三连: {calls_9b}",
    )

    # Q2-E3: FUN_6f29c5d0 (DownloadValue setter) 4 态真字节执行
    m = make_machine()
    install_storm_string_hooks(m)
    slot = m.alloc(0x200)
    dl_frame = m.alloc(0x20)
    m.wu32(slot + 0x19C, dl_frame)
    dl_texts = []
    m.add_func_hook(
        0x6F090B00,
        lambda m, ab: (
            w_cstr(m, m.reg("edx"), r_cstr(m, m.reg("ecx"))[: m.ru32(ab) - 1]),
            (1, m.reg("edx")),
        )[1],
    )
    m.add_func_hook(0x6F0AA130, lambda m, ab: (dl_texts.append(r_cstr(m, m.ru32(ab))), (1, 0))[1])
    for v in (0xFF, 0xFE, 42, 100):
        m.call(0x6F29C5D0, args=(v,), ecx=slot)
    rec.check(
        "Q2-E3",
        dl_texts == ["FIL", "FIL", "42", ""],  # cap=4 -> 3 chars + NUL 经 FUN_6f090b00 截断；42 -> "42"；100 -> ""
        f"FUN_6f29c5d0(0xff/0xfe/42/100) SetText = {dl_texts} (0xff=FILEPROGRESS_UNKNOWN, 0xfe=FILEPROGRESS_ERROR, <100='%u', >=100='')",
    )

    # Q2-E4: FUN_6f29d1c0 (Team setter) 正常队/越界/Observer/Referee 4 态真字节执行
    m = make_machine()
    install_storm_string_hooks(m)
    slot = m.alloc(0x200)
    team_title = m.alloc(0x20)
    m.wu32(slot + 0x1B0, team_title)
    m.wu32(slot + 0x168, 4)  # team_count = 4
    m.wu32(slot + 0x170, 0)  # is_referee = 0
    team_texts = []
    m.add_func_hook(
        0x6F090B00,
        lambda m, ab: (w_cstr(m, m.reg("edx"), r_cstr(m, m.reg("ecx"))), (1, m.reg("edx")))[1],
    )
    m.add_func_hook(0x6F0AA130, lambda m, ab: (team_texts.append(r_cstr(m, m.ru32(ab))), (1, 0))[1])
    m.call(0x6F29D1C0, args=(0,), ecx=slot)
    m.call(0x6F29D1C0, args=(3,), ecx=slot)
    m.call(0x6F29D1C0, args=(4,), ecx=slot)  # >= team_count 忽略
    m.call(0x6F29D1C0, args=(0x0C,), ecx=slot)  # OBSERVER
    m.wu32(slot + 0x170, 1)  # is_referee = 1
    m.call(0x6F29D1C0, args=(0x0C,), ecx=slot)  # REFEREE
    rec.check(
        "Q2-E4",
        team_texts == ["TEAM 1", "TEAM 4", "OBSERVER", "REFEREE"],
        f"FUN_6f29d1c0(0/3/4/0xc-obs/0xc-ref) = {team_texts}",
    )

    # Q2-E5: FUN_6f29cd20 (Race setter) & FUN_6f29c670 (Handicap setter) 真字节全表对拍
    m = make_machine()
    slot = m.alloc(0x200)
    m.wu32(slot + 0x1A4, 0x33330000)
    m.wu32(slot + 0x1C0, 0x44440000)
    sel_log = []
    m.add_func_hook(0x6F0B41A0, lambda m, ab: (sel_log.append((m.reg("ecx"), m.ru32(ab))), (1, 0))[1])
    for rc in (1, 2, 4, 8, 0x20, 0x41, 0x48, 0):
        m.call(0x6F29CD20, args=(rc,), ecx=slot)
    race_got = [idx for _c, idx in sel_log]
    sel_log.clear()
    for hc in (100, 99, 90, 89, 80, 79, 70, 69, 60, 59, 50, 0):
        m.call(0x6F29C670, args=(hc,), ecx=slot)
    hc_got = [idx for _c, idx in sel_log]
    rec.check(
        "Q2-E5",
        race_got == [1, 2, 4, 3, 0, 1, 3, 0],
        f"FUN_6f29cd20(1/2/4/8/0x20/0x41/0x48/0) -> menu idx {race_got}",
    )
    rec.check(
        "Q2-E6",
        hc_got == [0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 5],
        f"FUN_6f29c670(100..0) -> menu idx {hc_got} (精化: [60,69]->4, <60->5)",
    )

    # Q2-E7: FUN_6f29c260 (Color setter) <12 写色 & >=12 忽略
    m = make_machine()
    slot = m.alloc(0x200)
    m.wu32(slot + 0x1B8, 0x55550000)
    color_slot = m.alloc(0x10)
    color_writes = []
    m.add_func_hook(
        0x6F3266A0,
        lambda m, _ab: (m.wu32(color_slot, 0xFF000000 | (m.reg("ecx") + 1)), (1, color_slot))[1],
    )
    m.add_func_hook(0x6F0A6320, lambda m, ab: (color_writes.append((m.reg("ecx"), m.ru32(ab))), (1, 0))[1])
    m.call(0x6F29C260, args=(0,), ecx=slot)
    m.call(0x6F29C260, args=(11,), ecx=slot)
    m.call(0x6F29C260, args=(12,), ecx=slot)
    rec.check(
        "Q2-E7",
        color_writes == [(0x55550000, 0xFF000001), (0x55550000, 0xFF00000C)],
        f"FUN_6f29c260(0/11/12) 写 ColorButtonValue (+0x1b8), >=12 忽略: {color_writes}",
    )

    # Q2-S2: FUN_6f29eac0 观战门静态常量核对 (TEAM / %s %u / REFEREE / OBSERVER)
    rec.check(
        "Q2-S2",
        read_cstr(0x6F979CBC) == "TEAM"
        and read_cstr(0x6F979CC4) == "%s %u"
        and read_cstr(0x6F979CA0) == "REFEREE"
        and read_cstr(0x6F979CA8) == "OBSERVER"
        and read_cstr(0x6F979CF8) == "NA",
        "FUN_6f29eac0/6f29cde0/6f29c710 串表键 TEAM / %s %u / REFEREE / OBSERVER / NA 全部直证",
    )

    # =====================================================================
    # Q3: WorldEditData 运行时配置表 + MapSizes/TileSets + MinimapImage 优先级
    # =====================================================================
    rec.log("\n## Q3: WorldEditData 3 份运行时配置档 + FUN_6f701fe0/6f702230 + MinimapImage 优先级 (闭 E-0317 未决①)")

    # Q3-S1: 0x6fb6a310..0x6fb6a4d0 配置档表中 flag==1 的全部项
    rt_configs = []
    total_configs = 0
    for va in range(0x6FB6A310, 0x6FB6A4D0, 8):
        fl = read_u32(va)
        p = read_u32(va + 4)
        s = read_cstr(p)
        total_configs += 1
        if fl != 0:
            rt_configs.append(s)
    rec.check(
        "Q3-S1",
        total_configs == 56
        and rt_configs == ["UI\\MiscData.txt", "UI\\WorldEditData.txt", "UI\\WorldEditGameStrings.txt"],
        f"配置表共 {total_configs} 项，游戏运行态(flag=1) 恰 3 项: {rt_configs}",
    )

    # Q3-E1: Unicorn 实跑 FUN_6f701fe0 (MapSizes 面积分级 + 超界 WESTRING_UNKNOWN)
    m = make_machine()
    install_storm_string_hooks(m)
    m.wu32(0x6FBED44C, 0x77770000)
    # 模拟 WorldEditData.txt [MapSizes]
    fake_sizes = [
        (4096, "WESTRING_MAPSIZE_EXTRASMALL"),
        (9216, "WESTRING_MAPSIZE_SMALL"),
        (16384, "WESTRING_MAPSIZE_MEDIUM"),
        (25600, "WESTRING_MAPSIZE_LARGE"),
        (36864, "WESTRING_MAPSIZE_EXTRALARGE"),
        (65536, "WESTRING_MAPSIZE_EPIC"),
    ]

    def h_cfg_int(m, ab):
        key = r_cstr(m, m.ru32(ab))
        out_p = m.ru32(ab + 4)
        if key == "NumSizes":
            m.wu32(out_p, len(fake_sizes))
        elif key.startswith("Size"):
            idx = int(key[4:])
            m.wu32(out_p, fake_sizes[idx][0])
        return (3, 1)

    def h_cfg_str(m, ab):
        key = r_cstr(m, m.ru32(ab))
        out_p = m.ru32(ab + 4)
        cap = m.ru32(ab + 8)
        field_idx = m.ru32(ab + 12)
        if key.startswith("Size") and field_idx == 1:
            idx = int(key[4:])
            w_cstr(m, out_p, fake_sizes[idx][1][: cap - 1])
            return (4, 1)
        if len(key) == 1 and field_idx == 0:
            w_cstr(m, out_p, f"WESTRING_TILESET_{key}")
            return (4, 1)
        return (4, 0)

    def h_we_expand(m, _ab):
        # 模拟 FUN_6f7002c0 原地展开 WESTRING_* -> "[EXP]" + key
        p = m.reg("ecx")
        s = r_cstr(m, p)
        w_cstr(m, p, "EXP:" + s)
        return (0, 1)

    def h_we_getstr(m, ab):
        key = r_cstr(m, m.reg("ecx"))
        out = m.reg("edx")
        w_cstr(m, out, "EXP:" + key)
        return (2, 1)

    m.add_func_hook(0x6F18AFF0, h_cfg_int)
    m.add_func_hook(0x6F18AFB0, h_cfg_str)
    m.add_func_hook(0x6F7002C0, h_we_expand)
    m.add_func_hook(0x6F700320, h_we_getstr)

    out_buf = m.alloc(0x100)
    size_results = []
    for w, h in [(64, 64), (96, 96), (128, 128), (160, 160), (192, 192), (256, 256), (300, 300)]:
        m.call(0x6F701FE0, args=(out_buf, 0x100), ecx=w, edx=h)
        size_results.append(r_cstr(m, out_buf))
    rec.check(
        "Q3-E1",
        size_results
        == [
            "EXP:WESTRING_MAPSIZE_EXTRASMALL",
            "EXP:WESTRING_MAPSIZE_SMALL",
            "EXP:WESTRING_MAPSIZE_MEDIUM",
            "EXP:WESTRING_MAPSIZE_LARGE",
            "EXP:WESTRING_MAPSIZE_EXTRALARGE",
            "EXP:WESTRING_MAPSIZE_EPIC",
            "EXP:WESTRING_UNKNOWN",
        ],
        f"FUN_6f701fe0 面积分级+超界回退全中: {size_results}",
    )

    # Q3-E2: Unicorn 实跑 FUN_6f702230 (TileSets 单字符键查表)
    ts_results = []
    for ch in ("L", "A", "N"):
        m.call(0x6F702230, args=(0x100,), ecx=ord(ch), edx=out_buf)
        ts_results.append(r_cstr(m, out_buf))
    rec.check(
        "Q3-E2",
        ts_results == ["EXP:WESTRING_TILESET_L", "EXP:WESTRING_TILESET_A", "EXP:WESTRING_TILESET_N"],
        f"FUN_6f702230('L'/'A'/'N') 查 [TileSets] 索引0+展开: {ts_results}",
    )

    # Q3-E3..E6: Unicorn 实跑 FUN_6f294f60 (MinimapImage 四路行为)
    m = make_machine()
    mm_frame = m.alloc(0x200)
    path_buf = m.alloc(0x100)
    w_cstr(m, path_buf, "Maps\\Test.w3x")
    mm_events = []

    m.add_func_hook(0x6F0A3A10, lambda m, ab: (mm_events.append(("set_tex", m.ru32(ab))), (3, 0))[1])
    m.add_func_hook(0x6F1BB730, lambda _m, _ab: (0, 0))
    hide_flag = [0]

    def h_read_mapinfo(m, _ab):
        info_ptr = m.reg("edx")
        # FUN_6f294f60 检验 [ebp-0x3444] & 1，相对于 info_ptr ([ebp-0x3884]) 偏移为 +0x440
        m.wu32(info_ptr + 0x440, hide_flag[0])
        return (3, 1)

    m.add_func_hook(0x6F76E060, h_read_mapinfo)
    m.add_func_hook(
        0x6F76E450,
        lambda m, ab: (
            mm_events.append(("load_preview", r_cstr(m, m.reg("ecx")), m.reg("edx"))),
            m.wu32(m.ru32(ab), 0x88880001),
            (1, 1),
        )[2],
    )
    m.add_func_hook(
        0x6F29C760,
        lambda m, ab: (mm_events.append(("apply_tex", m.ru32(ab))), (1, 0))[1],
    )
    m.add_func_hook(0x6F04F1A0, lambda _m, _ab: (0, 0))

    # E3: path == NULL -> 直接清空贴图 (FUN_6f0a3a10(0,-1,0))
    m.call(0x6F294F60, args=(0, 1, 0), ecx=mm_frame)
    rec.check("Q3-E3", mm_events == [("set_tex", 0)], f"path=NULL 直接清空: {mm_events}")

    # E4: 正常地图 (flags&1 == 0) -> 调 FUN_6f76e450 加载预览 -> apply_tex(0x88880001)
    mm_events.clear()
    hide_flag[0] = 0
    m.call(0x6F294F60, args=(path_buf, 1, 0), ecx=mm_frame)
    rec.check(
        "Q3-E4",
        mm_events == [("load_preview", "Maps\\Test.w3x", 1), ("apply_tex", 0x88880001)],
        f"正常图加载预览并应用: {mm_events}",
    )

    # E5: 隐藏小地图旗标 (flags&1 == 1) -> 跳过 FUN_6f76e450 -> apply_tex(0) (落 Minimap-Unknown.blp)
    mm_events.clear()
    hide_flag[0] = 1
    m.call(0x6F294F60, args=(path_buf, 1, 0), ecx=mm_frame)
    rec.check(
        "Q3-E5",
        mm_events == [("apply_tex", 0)],
        f"MAP_HIDE_MINIMAP(flags&1) 跳过预览加载，落占位贴图 apply_tex(0): {mm_events}",
    )

    # E6: force_unknown == 1 -> 跳过加载直接落占位贴图 apply_tex(0)
    mm_events.clear()
    hide_flag[0] = 0
    m.call(0x6F294F60, args=(path_buf, 1, 1), ecx=mm_frame)
    rec.check(
        "Q3-E6",
        mm_events == [("apply_tex", 0)],
        f"force_unknown=1 跳过预览加载，落占位贴图 apply_tex(0): {mm_events}",
    )

    # Q3-S2: 小地图预览优先级文件后缀与占位贴图串常量核对
    rec.check(
        "Q3-S2",
        read_cstr(0x6F950D34) == "war3map"
        and read_cstr(0x6FA56D7C) == "Preview.tga"
        and read_cstr(0x6FA56D74) == "Map.tga"
        and read_cstr(0x6F975D14) == "UI\\Widgets\\Glues\\Minimap-Unknown.blp",
        "预览链常量: war3map + Preview.tga > Map.tga (+ .mmp 0x6f6ee3d0) > UI\\Widgets\\Glues\\Minimap-Unknown.blp",
    )

    rec.log(f"\nSUMMARY: {rec.passed}/{rec.total} PASS")
    return "\n".join(rec.lines) + "\n", rec.passed, rec.total


def main():
    txt1, p1, t1 = run_all()
    txt2, p2, t2 = run_all()
    h1 = hashlib.sha256(txt1.encode("utf-8")).hexdigest()
    h2 = hashlib.sha256(txt2.encode("utf-8")).hexdigest()
    assert txt1 == txt2 and h1 == h2, f"dual-run hash mismatch: {h1} != {h2}"
    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(txt1)
    print(f"E-0321 PROBE OK: {p1}/{t1} PASS, dual-run sha256 = {h1}")
    print(f"wrote {SUMMARY_OUT}")


if __name__ == "__main__":
    main()
