#!/usr/bin/env python3
"""E-0322 零桥＋Unicorn 真字节对拍探针：Campaign 战役表/解锁位/难度回写、
CustomCampaign .w3f 信息面板与 CListBoxWar3 滚轮滚动全链（S6 纯取证窗）。

覆盖：
- Q1: CampaignFile_V%d 装载源（UI\\War3Skins.txt → UI\\CampaignStrings.txt / UI\\CampaignStrings_exp.txt）
      + FUN_6f2b0110/FUN_6f2b0070/FUN_6f2affd0/FUN_6f2aff30/FUN_6f2aff10
      + 64 位存档解锁位掩码读写全族 (FUN_6f214620/6f214600/6f2151f0/6f2148b0/6f215210/6f214a00/6f214fc0/
        6f229d20/6f229ce0/6f22b930/6f22ba00/6f22b540)
      + 新档案初始化 FUN_6f2199e0 (DefaultOpen → 0xC8000000_00000001 / 0x08000000_00000000)
      + 存档节名 FUN_6f215470 ("Campaign" / "Campaign1")
      + CampaignListBox / MissionList 填充 (FUN_6f2eac70 / FUN_6f2eb500)
- Q2: FUN_6f2c09e0 (DAT_6fbe5388 自定义战役门 vs DifficultySelect +0x3f0→+0x1f0 {0,1,2}→{1,2,3} 回写)
      + Difficulty/TutorialCleared/ShowScreen 读写 (FUN_6f214880/6f215510/6f216140/6f215030/6f22b480/6f22bcf0)
      + 3D 背景路径 "%s_V%d" 解析 (FUN_6f2ce650 Background 段)
- Q3: CustomCampaign case 2 (FUN_6f2db540) + FUN_6f76dd60 + .w3f 二进制解析器 (FUN_6f706cb0)
      + CampaignInfoPane 全字段 / AuthIcon (Blizzard vs Authenticated) / flags bit0 & bit2
- Q4: CListBoxWar3::vt[3] (0x6f296640 跳表 0x6f2966b0) + 滚轮 handler (0x6f297b00)
      + 滚动条范围钳制 (FUN_6f0ab3b0) + 首可见行 (FUN_6f291b10) + 对齐 (FUN_6f29b710) + 复位 (FUN_6f29b7a0)

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0322_campaign_scroll_emu.py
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
import probe_e0166_bind55 as p66  # noqa: E402

GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
GAMEDIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0322-campaign-scroll-emu.txt")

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


def read_cstr(va, maxlen=160):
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
        # uc_emu32.Machine.call 返回 (eax, esp_after)；钩子 fn(machine, argbase)->(argc 实参个数, eax)
        eax, _esp = self._m.call(entry, args=args, ecx=ecx, edx=edx)
        return eax

    def read(self, addr, n):
        return bytes(self.mu.mem_read(addr, n))

    def write(self, addr, b):
        self.mu.mem_write(addr, b)

    def ru32(self, addr):
        return struct.unpack("<I", self.mu.mem_read(addr, 4))[0]

    def wu32(self, addr, v):
        self.mu.mem_write(addr, struct.pack("<I", v & 0xFFFFFFFF))

    def rf32(self, addr):
        return struct.unpack("<f", self.mu.mem_read(addr, 4))[0]

    def wf32(self, addr, v):
        self.mu.mem_write(addr, struct.pack("<f", v))

    def rcstr(self, addr, maxlen=512):
        out = bytearray()
        for i in range(maxlen):
            b = self.mu.mem_read(addr + i, 1)[0]
            if b == 0:
                break
            out.append(b)
        return out.decode("ascii", errors="replace")

    def wcstr(self, s):
        b = s.encode("ascii") + b"\x00"
        p = self.alloc(len(b) + 4)
        self.write(p, b)
        return p

    def reg(self, name):
        return self.mu.reg_read(_REG_MAP[name])


def make_machine():
    m = EmuWrap(Machine(GAME_DLL))
    # 屏蔽 CRT 安全 cookie 校验（必须保留 EAX 返回值！）
    m.add_func_hook(0x6F771125, lambda _m, _ab: (0, _m.reg("eax")))
    return m


def run_all():
    checks = []
    lines = []

    def check(name, cond, detail=""):
        ok = bool(cond)
        checks.append((name, ok, detail))
        tag = "PASS" if ok else "FAIL"
        lines.append(f"[{tag}] {name}" + (f" | {detail}" if detail else ""))

    game_sha = hashlib.sha256(DATA).hexdigest()
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    check("B1 Game.dll sha256", game_sha == EXPECTED_GAME_SHA, game_sha)
    check("B2 War3.exe sha256", exe_sha == EXPECTED_EXE_SHA, exe_sha)

    # =========================================================================
    # Q1: Campaign 表索引/反查/电影检测/64 位解锁位掩码/新档案初值/节名/MPQ 实档
    # =========================================================================
    lines.append("\n## Q1. Campaign 战役表装载、解锁位掩码与列表填充")

    # Q1-S1: 静态串与地址钉值
    check("Q1-S1 CampaignFile string @0x6f97011c", read_cstr(0x6F97011C) == "CampaignFile")
    check("Q1-S2 CampaignList/Index strings",
          read_cstr(0x6F96FC94) == "CampaignList" and read_cstr(0x6F96FC8C) == "Index")
    check("Q1-S3 DefaultOpen/Campaign strings",
          read_cstr(0x6F96FCA4) == "DefaultOpen" and read_cstr(0x6F96FD28) == "Campaign")
    check("Q1-S4 Cinematics & Mission%d strings",
          read_cstr(0x6F97BBD0) == "IntroCinematic"
          and read_cstr(0x6F97BBE8) == "OpenCinematic"
          and read_cstr(0x6F97BC00) == "EndCinematic"
          and read_cstr(0x6F97BC10) == "Mission%d"
          and read_cstr(0x6F982ED0) == "mdl"
          and read_cstr(0x6F982ED4) == "mdx")

    # Q1-M1: 真实 MPQ 语料校验 (War3Skins.txt → CampaignStrings.txt / CampaignStrings_exp.txt)
    tables = p66.explode_tables()
    skins_src, skins_bytes = p66.read_effective(GAMEDIR, r"UI\War3Skins.txt", tables)
    skins_txt = skins_bytes.decode("utf-8-sig", errors="replace")
    skins_map = {}
    for ln in skins_txt.splitlines():
        if "=" in ln and not ln.strip().startswith("//"):
            k, v = ln.split("=", 1)
            skins_map[k.strip()] = v.strip().strip('"')
    check("Q1-M1 War3Skins CampaignFile_V0/V1",
          skins_map.get("CampaignFile_V0") == r"UI\CampaignStrings.txt"
          and skins_map.get("CampaignFile_V1") == r"UI\CampaignStrings_exp.txt",
          f"src={skins_src} V0={skins_map.get('CampaignFile_V0')} V1={skins_map.get('CampaignFile_V1')}")

    roc_src, roc_bytes = p66.read_effective(GAMEDIR, r"UI\CampaignStrings.txt", tables)
    tft_src, tft_bytes = p66.read_effective(GAMEDIR, r"UI\CampaignStrings_exp.txt", tables)
    roc_txt = roc_bytes.decode("utf-8-sig", errors="replace")
    tft_txt = tft_bytes.decode("utf-8-sig", errors="replace")
    check("Q1-M2 CampaignStrings.txt (V0) CampaignList",
          'CampaignList="Tutorial","Human","Undead","Orc","NightElf"' in roc_txt,
          f"src={roc_src} bytes={len(roc_bytes)}")
    check("Q1-M3 CampaignStrings_exp.txt (V1) CampaignList+OrcM1+UndeadM13",
          'CampaignList="","","","","NightElf","Human","Undead","","Orc"' in tft_txt
          and 'OrcX02.w3x",1' in tft_txt
          and 'ArthasIllidanFight.mdl"' in tft_txt,
          f"src={tft_src} bytes={len(tft_bytes)}")

    # Q1-E1: FUN_6f2b0110 (跳过空串按紧凑下标取战役节名) & FUN_6f2b0070 (忽略大小写反查紧凑下标)
    m = make_machine()
    tft_list = ["", "", "", "", "NightElf", "Human", "Undead", "", "Orc"]
    tft_ptrs = [m.wcstr(s) for s in tft_list]

    def hook_6f18afa0(_m, ab):
        # thiscall(key@stack0), edx=section → count
        return (1, len(tft_list))

    def hook_6f18b190(_m, ab):
        # thiscall(key@stack0, idx@stack1), edx=section → cstr ptr
        idx = _m.ru32(ab + 4)
        return (2, tft_ptrs[idx] if 0 <= idx < len(tft_ptrs) else 0)

    def hook_6f120682(_m, ab):
        # Storm#509 stdcall(a, b, max_len) case-insensitive strcmp
        sa = _m.rcstr(_m.ru32(ab)).lower()
        sb = _m.rcstr(_m.ru32(ab + 4)).lower()
        return (3, 0 if sa == sb else (1 if sa > sb else 0xFFFFFFFF))

    m.add_func_hook(0x6F18AFA0, hook_6f18afa0)
    m.add_func_hook(0x6F18B190, hook_6f18b190)
    m.add_func_hook(0x6F120682, hook_6f120682)

    camp_screen = m.alloc(0x440)
    m.wu32(camp_screen + 0x408, 0x11110000)

    got_secs = []
    for i in range(5):
        p = m.call(0x6F2B0110, args=(i,), ecx=camp_screen)
        got_secs.append(m.rcstr(p) if p else None)
    check("Q1-E1 FUN_6f2b0110 compact index skips empty strings (TFT 9→4)",
          got_secs == ["NightElf", "Human", "Undead", "Orc", None],
          f"got={got_secs}")

    q_ne = m.call(0x6F2B0070, args=(m.wcstr("nightelf"),), ecx=camp_screen)
    q_orc = m.call(0x6F2B0070, args=(m.wcstr("ORC"),), ecx=camp_screen)
    q_ud = m.call(0x6F2B0070, args=(m.wcstr("Undead"),), ecx=camp_screen)
    q_miss = m.call(0x6F2B0070, args=(m.wcstr("NoSuch"),), ecx=camp_screen)
    q_null = m.call(0x6F2B0070, args=(0,), ecx=camp_screen)
    check("Q1-E2 FUN_6f2b0070 reverse lookup case-insensitive compact idx",
          (q_ne, q_orc, q_ud, q_miss, q_null) == (0, 3, 2, 0, 0),
          f"ne={q_ne} orc={q_orc} ud={q_ud} miss={q_miss} null={q_null}")

    # Q1-E3: FUN_6f2affd0 (OpenCinematic) & FUN_6f2aff30 (EndCinematic)
    m2 = make_machine()
    m2.add_func_hook(0x6F18AFA0, lambda _m, _ab: (1, len(tft_list)))
    tft_ptrs2 = [m2.wcstr(s) for s in tft_list]
    m2.add_func_hook(0x6F18B190, lambda _m, ab: (2, tft_ptrs2[_m.ru32(ab + 4)]))
    cine_map = {
        ("NightElf", "OpenCinematic"): "IntroX",
        ("NightElf", "EndCinematic"): "",
        ("Undead", "OpenCinematic"): "",
        ("Undead", "EndCinematic"): "OutroX",
    }

    def hook_6f18afb0(_m, ab):
        # thiscall(key@stack0, out@stack1, cap@stack2, idx@stack3), edx=section
        sec = _m.rcstr(_m.reg("edx"))
        key = _m.rcstr(_m.ru32(ab))
        out_p = _m.ru32(ab + 4)
        val = cine_map.get((sec, key), "")
        _m.write(out_p, val.encode("ascii") + b"\x00")
        return (4, 1 if val else 0)

    def hook_6f1206e2(_m, ab):
        # Storm#506 strlen stdcall(s)
        return (1, len(_m.rcstr(_m.ru32(ab))))

    def hook_memset(_m, ab):
        # cdecl memset(dst, val, n)
        dst = _m.ru32(ab)
        val = _m.ru32(ab + 4) & 0xFF
        n = _m.ru32(ab + 8)
        _m.write(dst, bytes([val]) * n)
        return (0, dst)

    m2.add_func_hook(0x6F18AFB0, hook_6f18afb0)
    m2.add_func_hook(0x6F1206E2, hook_6f1206e2)
    m2.add_func_hook(0x6F7716BA, hook_memset)
    cs2 = m2.alloc(0x440)
    m2.wu32(cs2 + 0x408, 0x22220000)

    ne_open = m2.call(0x6F2AFFD0, args=(0,), ecx=cs2)
    ne_end = m2.call(0x6F2AFF30, args=(0,), ecx=cs2)
    ud_open = m2.call(0x6F2AFFD0, args=(2,), ecx=cs2)
    ud_end = m2.call(0x6F2AFF30, args=(2,), ecx=cs2)
    oob_open = m2.call(0x6F2AFFD0, args=(9,), ecx=cs2)
    check("Q1-E3 FUN_6f2affd0/6f2aff30 OpenCinematic/EndCinematic presence",
          (ne_open, ne_end, ud_open, ud_end, oob_open) == (1, 0, 0, 1, 0),
          f"ne=({ne_open},{ne_end}) ud=({ud_open},{ud_end}) oob={oob_open}")

    # Q1-E4..E6: 64 位存档位掩码读写全族 + FUN_6f2199e0 新档案初始化
    m3 = make_machine()
    profile_obj = m3.alloc(0x500)
    # 模拟 4 个战役表项 {char* name, u32 default_open}
    camp_names = ["NightElf", "Human", "Undead", "Orc"]
    camp_def_open = [1, 0, 0, 1]
    tbl_ptr = m3.alloc(len(camp_names) * 8)
    for idx, (nm, dopen) in enumerate(zip(camp_names, camp_def_open)):
        m3.wu32(tbl_ptr + idx * 8, m3.wcstr(nm))
        m3.wu32(tbl_ptr + idx * 8 + 4, dopen)
    m3.wu32(profile_obj + 0x478, len(camp_names))
    m3.wu32(profile_obj + 0x47C, tbl_ptr)
    m3.wu32(profile_obj + 0x484, 0x33330000)
    m3.write(profile_obj + 0x26C, b"Campaign1\x00")

    store_u64 = {}
    store_u32 = {}
    store_str = {}
    flushes = []

    def hook_read_u64(_m, ab):
        # FUN_6f18b0b0: thiscall(key@stack0, out_u64@stack1, idx@stack2), edx=section
        sec = _m.rcstr(_m.reg("edx"))
        key = _m.rcstr(_m.ru32(ab))
        outp = _m.ru32(ab + 4)
        lo, hi = store_u64.get((sec, key), (0, 0))
        _m.wu32(outp, lo)
        _m.wu32(outp + 4, hi)
        return (3, 1)

    def hook_write_u64(_m, ab):
        # FUN_6f18b3c0: thiscall(key@stack0, lo@stack1, hi@stack2), edx=section
        sec = _m.rcstr(_m.reg("edx"))
        key = _m.rcstr(_m.ru32(ab))
        lo = _m.ru32(ab + 4)
        hi = _m.ru32(ab + 8)
        store_u64[(sec, key)] = (lo, hi)
        return (3, 1)

    def hook_write_u32(_m, ab):
        # FUN_6f18b2d0: thiscall(key@stack0, val@stack1), edx=section
        sec = _m.rcstr(_m.reg("edx"))
        key = _m.rcstr(_m.ru32(ab))
        val = _m.ru32(ab + 4)
        store_u32[(sec, key)] = val
        return (2, 1)

    def hook_read_u32(_m, ab):
        # FUN_6f18aff0: thiscall(key@stack0, out_u32@stack1, idx@stack2), edx=section
        sec = _m.rcstr(_m.reg("edx"))
        key = _m.rcstr(_m.ru32(ab))
        outp = _m.ru32(ab + 4)
        if (sec, key) in store_u32:
            _m.wu32(outp, store_u32[(sec, key)])
            return (3, 1)
        return (3, 0)

    def hook_write_str(_m, ab):
        # FUN_6f18b250: thiscall(key@stack0, val_str@stack1), edx=section
        sec = _m.rcstr(_m.reg("edx"))
        key = _m.rcstr(_m.ru32(ab))
        val = _m.rcstr(_m.ru32(ab + 4))
        store_str[(sec, key)] = val
        return (2, 1)

    m3.add_func_hook(0x6F18B0B0, hook_read_u64)
    m3.add_func_hook(0x6F18B3C0, hook_write_u64)
    m3.add_func_hook(0x6F18B2D0, hook_write_u32)
    m3.add_func_hook(0x6F18AFF0, hook_read_u32)
    m3.add_func_hook(0x6F18B250, hook_write_str)
    m3.add_func_hook(0x6F211AA0, lambda _m, _ab: (flushes.append("save"), (0, 1))[1])
    m3.add_func_hook(0x6F22F680, lambda _m, _ab: (flushes.append("init_flush"), (0, 1))[1])

    # 运行 FUN_6f2199e0("Arthas") 初始化新档案
    m3.call(0x6F2199E0, args=(m3.wcstr("Arthas"),), ecx=profile_obj)
    check("Q1-E4 FUN_6f2199e0 DefaultOpen initial 64-bit masks",
          store_u64[("Campaign1", "NightElf")] == (0x00000001, 0xC8000000)
          and store_u64[("Campaign1", "Human")] == (0x00000000, 0x08000000)
          and store_u64[("Campaign1", "Undead")] == (0x00000000, 0x08000000)
          and store_u64[("Campaign1", "Orc")] == (0x00000001, 0xC8000000),
          f"NE={tuple(hex(x) for x in store_u64[('Campaign1','NightElf')])} HU={tuple(hex(x) for x in store_u64[('Campaign1','Human')])}")
    check("Q1-E5 FUN_6f2199e0 initial profile keys",
          store_str.get(("Campaign1", "PlayerName")) == "Arthas"
          and store_u32.get(("Campaign1", "ShowScreen")) == 0
          and store_u32.get(("Campaign1", "TutorialCleared")) == 0
          and store_u32.get(("Campaign1", "Difficulty")) == 1,
          f"str={store_str} u32={store_u32}")

    # 验证 6 个位查询函数真字节输出
    ne_unlock = m3.call(0x6F214600, args=(0,), ecx=profile_obj)  # bit 63
    hu_unlock = m3.call(0x6F214600, args=(1,), ecx=profile_obj)
    ne_open_vis = m3.call(0x6F2151F0, args=(0,), ecx=profile_obj)  # bit 62
    ne_end_vis = m3.call(0x6F2148B0, args=(0,), ecx=profile_obj)  # bit 61
    ne_open_played = m3.call(0x6F215210, args=(0,), ecx=profile_obj)  # bit 60
    ne_m0_auto = m3.call(0x6F214A00, args=(0,), ecx=profile_obj)  # bit 59
    ne_m0 = m3.call(0x6F214FC0, args=(0, 0), ecx=profile_obj)
    ne_m1 = m3.call(0x6F214FC0, args=(0, 1), ecx=profile_obj)
    check("Q1-E6 64-bit bit-query family initial state",
          (ne_unlock, hu_unlock, ne_open_vis, ne_end_vis, ne_open_played, ne_m0_auto, ne_m0, ne_m1)
          == (1, 0, 1, 0, 0, 1, 1, 0),
          f"NE=(u={ne_unlock},opVis={ne_open_vis},edVis={ne_end_vis},opPlay={ne_open_played},m0Auto={ne_m0_auto},m0={ne_m0},m1={ne_m1}) HU=(u={hu_unlock})")

    # 写位验证：解锁 Human (bit 63), 解锁 NE mission 35 (high bit 3), 标 NE OpenCinematic 已播 (bit 60), 清 NE m0Auto (bit 59)
    m3.call(0x6F229CE0, args=(1, 1), ecx=profile_obj)
    m3.call(0x6F22B930, args=(0, 35, 1), ecx=profile_obj)
    m3.call(0x6F22BA00, args=(0, 1), ecx=profile_obj)
    m3.call(0x6F22B540, args=(0, 0), ecx=profile_obj)
    hu_unlock2 = m3.call(0x6F214600, args=(1,), ecx=profile_obj)
    ne_m35 = m3.call(0x6F214FC0, args=(0, 35), ecx=profile_obj)
    ne_m64_oob = m3.call(0x6F214FC0, args=(0, 64), ecx=profile_obj)
    ne_op_played2 = m3.call(0x6F215210, args=(0,), ecx=profile_obj)
    ne_m0_auto2 = m3.call(0x6F214A00, args=(0,), ecx=profile_obj)
    check("Q1-E7 64-bit bit-write + high-word mission bit 35 + oob 64→0",
          (hu_unlock2, ne_m35, ne_m64_oob, ne_op_played2, ne_m0_auto2) == (1, 1, 0, 1, 0)
          and store_u64[("Campaign1", "NightElf")] == (0x00000001, 0xD0000008),
          f"NE_after={tuple(hex(x) for x in store_u64[('Campaign1','NightElf')])} hu={hu_unlock2} m35={ne_m35} m64={ne_m64_oob}")

    # Q1-E8: FUN_6f215470 存档节名 ("Campaign" vs "Campaign1")
    m4 = make_machine()
    m4.add_func_hook(0x6F120634, lambda _m, ab: (
        _m.write(_m.ru32(ab), _m.rcstr(_m.ru32(ab + 4)).encode("ascii") + b"\x00"),
        (3, 0),
    )[1])
    m4.add_func_hook(0x6F12063A, lambda _m, ab: (
        _m.write(_m.ru32(ab), (_m.rcstr(_m.ru32(ab)) + _m.rcstr(_m.ru32(ab + 4))).encode("ascii") + b"\x00"),
        (3, 0),
    )[1])
    # hook IAT itoa @ [0x6f94e3a8]
    itoa_stub = m4.alloc(16)
    m4.write(itoa_stub, b"\x90" * 16)
    m4.wu32(0x6F94E3A8, itoa_stub)

    def hook_itoa(_m, ab):
        val = _m.ru32(ab)
        buf = _m.ru32(ab + 4)
        radix = _m.ru32(ab + 8)
        s = format(val, "o") if radix == 8 else str(val)
        _m.write(buf, s.encode("ascii") + b"\x00")
        return (0, buf)

    m4.add_func_hook(itoa_stub, hook_itoa)
    b0, b1 = m4.alloc(64), m4.alloc(64)
    m4.call(0x6F215470, args=(b0, 64, 0), ecx=0)
    m4.call(0x6F215470, args=(b1, 64, 1), ecx=0)
    s0, s1 = m4.rcstr(b0), m4.rcstr(b1)
    check("Q1-E8 FUN_6f215470 profile section name V0='Campaign', V1='Campaign1'",
          (s0, s1) == ("Campaign", "Campaign1"),
          f"v0={s0!r} v1={s1!r}")

    # =========================================================================
    # Q2: Campaign 难度读写回写 (FUN_6f2c09e0 / 6f214880 / 6f22b480) 与 3D 背景
    # =========================================================================
    lines.append("\n## Q2. Campaign 难度读写回写与 3D 背景路径解析")

    check("Q2-S1 Difficulty / TutorialCleared / ShowScreen strings",
          read_cstr(0x6F96FD40) == "Difficulty"
          and read_cstr(0x6F96FD4C) == "TutorialCleared"
          and read_cstr(0x6F96FD34) == "ShowScreen")
    check("Q2-S2 FUN_6f2ce650 Background & Fog/Ambient keys",
          read_cstr(0x6F97BB2C) == "Background"
          and read_cstr(0x6F97BB38) == "BackgroundFogStyle"
          and read_cstr(0x6F97BB4C) == "BackgroundFogColor"
          and read_cstr(0x6F97BB60) == "BackgroundFogDensity"
          and read_cstr(0x6F97BB78) == "BackgroundFogStart"
          and read_cstr(0x6F97BB8C) == "BackgroundFogEnd"
          and read_cstr(0x6F97BBB0) == "AmbientSound")
    check("Q2-M1 War3Skins Background V0/V1 mapping for TFT 4 campaigns",
          skins_map.get("NightElfBackdrop_V1") == r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl"
          and skins_map.get("HumanBackdrop_V1") == r"UI\Glues\SinglePlayer\Alliance_Exp\Alliance_Exp.mdl"
          and skins_map.get("UndeadBackdrop_V1") == r"UI\Glues\SinglePlayer\Undead3D_Exp\Undead3D_Exp.mdl"
          and skins_map.get("OrcBackdrop_V1") == r"UI\Glues\SinglePlayer\Orc_Exp\Orc_Exp.mdl")

    # Q2-E1: FUN_6f214880 / FUN_6f216140 / FUN_6f215030 / FUN_6f22b480 / FUN_6f22bcf0 读写直测
    d_init = m3.call(0x6F214880, args=(), ecx=profile_obj)
    t_init = m3.call(0x6F216140, args=(), ecx=profile_obj)
    m3.call(0x6F22B480, args=(2,), ecx=profile_obj)
    m3.call(0x6F22BCF0, args=(1,), ecx=profile_obj)
    d_after = m3.call(0x6F214880, args=(), ecx=profile_obj)
    t_after = m3.call(0x6F216140, args=(), ecx=profile_obj)
    check("Q2-E1 Difficulty/TutorialCleared round-trip via FUN_6f214880/6f22b480/6f216140/6f22bcf0",
          (d_init, t_init, d_after, t_after) == (1, 0, 2, 1),
          f"diff:{d_init}->{d_after} tut:{t_init}->{t_after}")

    # Q2-E2: FUN_6f2c09e0 四向量（普通战役 0/1/2/99 映射并回写 + 自定义战役 DAT_6fbe5388 非空分支）
    m5 = make_machine()
    written_diffs = []
    custom_diff_calls = []
    m5.add_func_hook(0x6F214220, lambda _m, _ab: (0, 0x44440000))
    m5.add_func_hook(0x6F209810, lambda _m, _ab: (0, 0x55550000))
    m5.add_func_hook(0x6F22B480, lambda _m, ab: (written_diffs.append(_m.ru32(ab)), (1, 0))[1])
    m5.add_func_hook(0x6F20E230, lambda _m, ab: (
        custom_diff_calls.append(_m.rcstr(_m.ru32(ab))),
        (2, 0x66660000),
    )[1])
    m5.add_func_hook(0x6F214890, lambda _m, _ab: (0, 2))

    c_scr = m5.alloc(0x440)
    popup = m5.alloc(0x240)
    m5.wu32(c_scr + 0x3F0, popup)

    # 分支 A: DAT_6fbe5388 为空（官方战役）
    m5.write(0x6FBE5388, b"\x00" * 32)
    outs = []
    for sel in (0, 1, 2, 99):
        m5.wu32(popup + 0x1F0, sel)
        outs.append(m5.call(0x6F2C09E0, args=(), ecx=c_scr))
    check("Q2-E2 FUN_6f2c09e0 standard campaign {0,1,2,99}→{1,2,3,1} + writeback",
          outs == [1, 2, 3, 1] and written_diffs == [1, 2, 3, 1],
          f"outs={outs} written={written_diffs}")

    # 分支 B: DAT_6fbe5388 非空（自定义战役路径门）
    m5.write(0x6FBE5388, b"Campaigns\\Demo.w3n\x00")
    out_custom = m5.call(0x6F2C09E0, args=(), ecx=c_scr)
    check("Q2-E3 FUN_6f2c09e0 custom campaign gate (DAT_6fbe5388 non-empty → FUN_6f214890)",
          out_custom == 2 and custom_diff_calls == [r"Campaigns\Demo.w3n"],
          f"ret={out_custom} calls={custom_diff_calls}")

    # =========================================================================
    # Q3: CustomCampaign case 2 (FUN_6f2db540) + .w3f 二进制解析器 (FUN_6f706cb0)
    # =========================================================================
    lines.append("\n## Q3. CustomCampaign .w3f 二进制解析与 CampaignInfoPane 字段全链")

    check("Q3-S1 AuthIcon Blizzard vs Authenticated paths",
          read_cstr(0x6F97C02C) == r"ui\widgets\glues\Icon-Map-Blizzard.blp"
          and read_cstr(0x6F97C000) == r"ui\widgets\glues\Icon-Map-Authenticated.blp")
    check("Q3-S2 VARIABLE string & war3campaign/.w3f strings",
          read_cstr(0x6F9861D0) == "VARIABLE"
          and read_cstr(0x6F950D24) == "war3campaign"
          and read_cstr(0x6FA56D88) == ".w3f")
    # 校验 case 2 关键指令：auth==1 选 Blizzard (0x6f2db7bd: 83 7a 18 01) 与 flags&1 门 (0x6f2db956: f6 85 80 f9 ff ff 01)
    check("Q3-S3 CustomCampaign case 2 auth==1 & flags&1 bytecode pins",
          read_bytes(0x6F2DB7BD, 4) == b"\x83\x7a\x18\x01"
          and read_bytes(0x6F2DB956, 7) == b"\xf6\x85\x80\xf9\xff\xff\x01"
          and read_bytes(0x6F76DC34, 7) == b"\xf6\x85\xa0\xfc\xff\xff\x04",
          "auth==1, flags&1 (variable diff), flags&4 (minimap archive)")

    # Q3-E1..E3: 真字节执行 FUN_6f706cb0 解析合成的 v1 / v0 / v2(非法) .w3f 二进制流
    def build_w3f_bytes(version):
        buf = bytearray()
        buf += struct.pack("<III", version, 7, 6059)
        buf += b"Founding of Durotar\x00"
        buf += b"Normal\x00"
        buf += b"Blizzard Entertainment\x00"
        buf += b"Lead Rexxar across Kalimdor.\x00"
        buf += struct.pack("<Ii", 0x05, 3)  # flags = bit0(varDiff)|bit2(mapMinimap), bg_idx = 3
        buf += b"CustomBg.mdx\x00"
        buf += b"MinimapMap.w3x\x00"
        buf += struct.pack("<i", 2)  # ambient_idx = 2
        buf += b"AmbSound.mp3\x00"
        if version >= 1:
            buf += struct.pack("<ifffIi", 1, 100.0, 2500.0, 0.25, 0xFF336699, 1)
        # buttons (2 entries)
        buf += struct.pack("<i", 2)
        buf += struct.pack("<I", 1) + b"Act I\x00" + b"To Tame a Land\x00" + b"OrcX01.w3x\x00"
        buf += struct.pack("<I", 0) + b"Act II\x00" + b"Old Hatreds\x00" + b"OrcX02.w3x\x00"
        # maps (1 entry)
        buf += struct.pack("<i", 1)
        buf += struct.pack("<B", 1) + b"OrcX01.w3x\x00"
        return bytes(buf)

    def run_w3f_parse(raw_bytes, detail_level):
        mw = make_machine()
        cursor = [0]

        def rd(n):
            chunk = raw_bytes[cursor[0] : cursor[0] + n]
            cursor[0] += n
            return chunk

        def h_u32(_m, ab):
            _m.write(_m.ru32(ab), rd(4))
            return (1, 1)

        def h_u8(_m, ab):
            _m.write(_m.ru32(ab), rd(1))
            return (1, 1)

        def h_cstr(_m, ab):
            dst = _m.ru32(ab)
            cap = _m.ru32(ab + 4)
            z = raw_bytes.index(b"\x00", cursor[0])
            s = raw_bytes[cursor[0] : z + 1]
            cursor[0] = z + 1
            if len(s) > cap:
                s = s[: cap - 1] + b"\x00"
            _m.write(dst, s)
            return (2, 1)

        # FUN_6f04d490 (u32), 6f04d460 (i32), 6f04d520 (f32), 6f04d4f0 (color u32), 6f04d3b0 (u8), 6f04dcb0 (cstr)
        for va in (0x6F04D490, 0x6F04D460, 0x6F04D520, 0x6F04D4F0):
            mw.add_func_hook(va, h_u32)
        mw.add_func_hook(0x6F04D3B0, h_u8)
        mw.add_func_hook(0x6F04DCB0, h_cstr)

        # 数组扩容钩子：按钮数组 0x6f6f3720 (elem 0x1cc) 与 地图数组 0x6f6fca60 (elem 0x220)
        def h_btn_grow(_m, ab):
            n = _m.ru32(ab)
            vec = _m.reg("ecx")
            bufp = _m.alloc(max(1, n) * 0x1CC)
            _m.wu32(vec + 0, n)
            _m.wu32(vec + 8, bufp)
            return (1, 1)

        def h_map_grow(_m, ab):
            n = _m.ru32(ab)
            vec = _m.reg("ecx")
            bufp = _m.alloc(max(1, n) * 0x220)
            _m.wu32(vec + 0, n)
            _m.wu32(vec + 4, n)
            _m.wu32(vec + 8, bufp)
            return (1, 1)

        mw.add_func_hook(0x6F6EBDB0, lambda _m, _ab: (1, 4))
        mw.add_func_hook(0x6F6F3720, h_btn_grow)
        mw.add_func_hook(0x6F1BBD70, lambda _m, _ab: (0, 0))
        mw.add_func_hook(0x6F6FCA60, h_map_grow)

        info = mw.alloc(0x800)
        ret = mw.call(0x6F706CB0, args=(detail_level,), ecx=0x77770000, edx=info)
        res = {"ret": ret}
        if ret:
            res["save_count"] = mw.ru32(info + 0x00)
            res["editor_ver"] = mw.ru32(info + 0x04)
            res["name"] = mw.rcstr(info + 0x08)
            res["difficulty"] = mw.rcstr(info + 0x75)
            res["author"] = mw.rcstr(info + 0xA6)
            res["desc"] = mw.rcstr(info + 0x107)
            res["flags"] = mw.ru32(info + 0x408)
            res["bg_idx"] = struct.unpack("<i", mw.read(info + 0x40C, 4))[0]
            res["bg_path"] = mw.rcstr(info + 0x410)
            res["minimap_path"] = mw.rcstr(info + 0x514)
            res["amb_idx"] = struct.unpack("<i", mw.read(info + 0x618, 4))[0]
            res["amb_path"] = mw.rcstr(info + 0x61C)
            res["fog_style"] = struct.unpack("<i", mw.read(info + 0x720, 4))[0]
            res["fog_start"] = mw.rf32(info + 0x724)
            res["fog_end"] = mw.rf32(info + 0x728)
            res["fog_density"] = mw.rf32(info + 0x72C)
            res["fog_color"] = mw.ru32(info + 0x730)
            res["cursor_race"] = struct.unpack("<i", mw.read(info + 0x734, 4))[0]
            res["btn_count"] = mw.ru32(info + 0x73C)
            btn_base = mw.ru32(info + 0x740)
            btns = []
            for bi in range(res["btn_count"]):
                bp = btn_base + bi * 0x1CC
                btns.append((mw.ru32(bp), mw.rcstr(bp + 4), mw.rcstr(bp + 0x65), mw.rcstr(bp + 0xC6)))
            res["btns"] = btns
            res["map_count"] = mw.ru32(info + 0x74C)
            map_base = mw.ru32(info + 0x750)
            maps = []
            for mi in range(res["map_count"]):
                mp = map_base + mi * 0x220
                maps.append((mw.read(mp, 1)[0], mw.rcstr(mp + 1)))
            res["maps"] = maps
        return res

    r_v1 = run_w3f_parse(build_w3f_bytes(1), 2)
    check("Q3-E1 FUN_6f706cb0 v1 header+strings+flags+fog exact layout",
          r_v1["ret"] == 1
          and r_v1["save_count"] == 7 and r_v1["editor_ver"] == 6059
          and r_v1["name"] == "Founding of Durotar"
          and r_v1["difficulty"] == "Normal"
          and r_v1["author"] == "Blizzard Entertainment"
          and r_v1["desc"] == "Lead Rexxar across Kalimdor."
          and r_v1["flags"] == 5 and r_v1["bg_idx"] == 3
          and r_v1["bg_path"] == "CustomBg.mdx"
          and r_v1["minimap_path"] == "MinimapMap.w3x"
          and r_v1["fog_style"] == 1 and r_v1["fog_start"] == 100.0
          and r_v1["fog_end"] == 2500.0 and r_v1["fog_density"] == 0.25
          and r_v1["fog_color"] == 0xFF336699 and r_v1["cursor_race"] == 1,
          f"name={r_v1['name']!r} flags={r_v1['flags']} fog=({r_v1['fog_style']},{r_v1['fog_start']},{r_v1['fog_end']})")
    check("Q3-E2 FUN_6f706cb0 v1 buttons(0x1cc) + maps(0x220)",
          r_v1["btn_count"] == 2
          and r_v1["btns"] == [
              (1, "Act I", "To Tame a Land", "OrcX01.w3x"),
              (0, "Act II", "Old Hatreds", "OrcX02.w3x"),
          ]
          and r_v1["map_count"] == 1
          and r_v1["maps"] == [(1, "OrcX01.w3x")],
          f"btns={r_v1['btns']} maps={r_v1['maps']}")

    r_v0 = run_w3f_parse(build_w3f_bytes(0), 1)
    check("Q3-E3 FUN_6f706cb0 v0 fallback fog_style=-1 cursor_race=0",
          r_v0["ret"] == 1 and r_v0["fog_style"] == -1 and r_v0["cursor_race"] == 0 and r_v0["btn_count"] == 2,
          f"fog_style={r_v0['fog_style']} cursor={r_v0['cursor_race']} btns={r_v0['btn_count']}")

    r_v2 = run_w3f_parse(build_w3f_bytes(2), 2)
    check("Q3-E4 FUN_6f706cb0 version>1 rejected (ret=0)", r_v2["ret"] == 0, f"ret={r_v2['ret']}")

    # =========================================================================
    # Q4: CListBoxWar3 vt[3] / 滚轮 / 滚动条钳制 / 首可见行 / 对齐 / 复位
    # =========================================================================
    lines.append("\n## Q4. CListBoxWar3 滚轮、反向滚动条值域、首可见行与对齐/复位")

    jt = [read_u32(0x6F2966B0 + i * 4) for i in range(6)]
    check("Q4-S1 CListBoxWar3::vt[3] jump table 0x6f2966b0 (6 entries)",
          jt == [0x6F29666D, 0x6F296651, 0x6F2966A9, 0x6F29667C, 0x6F29668C, 0x6F29669C],
          f"jt={[hex(x) for x in jt]}")
    check("Q4-S2 CMapList vtable[19] (+0x4c) == 0x6f297b00 (wheel handler)",
          read_u32(0x6F9785FC + 0x4C) == 0x6F297B00,
          f"vt[19]={hex(read_u32(0x6F9785FC + 0x4C))}")

    # Q4-E1: FUN_6f296640 跳表真字节派发（验证 ev.type=5 调 vt+0x4c，ev.type=4 调 vt+0x118，ev.type=1→1，ev.type=2/6→0）
    m6 = make_machine()
    m6.add_func_hook(0x6F0BE360, lambda _m, _ab: (1, 1))  # enabled gate = 1
    vt_log = []
    fake_vt = m6.alloc(0x160)

    def make_vt_stub(tag, argc_bytes, ret_val):
        stub = m6.alloc(16)
        m6.write(stub, b"\x90" * 16)
        m6.add_func_hook(stub, lambda _m, _ab: (vt_log.append(tag), (argc_bytes, ret_val))[1])
        return stub

    m6.wu32(fake_vt + 0x4C, make_vt_stub("wheel_4c", 1, 11))
    m6.wu32(fake_vt + 0x110, make_vt_stub("slot_110", 0, 12))
    m6.wu32(fake_vt + 0x114, make_vt_stub("slot_114", 1, 13))
    m6.wu32(fake_vt + 0x118, make_vt_stub("dbl_118", 1, 14))
    lb = m6.alloc(0x280)
    m6.wu32(lb, fake_vt)
    ev = m6.alloc(0x40)
    rets = []
    for et in (0, 1, 2, 3, 4, 5, 6):
        m6.wu32(ev + 8, et)
        rets.append(m6.call(0x6F296640, args=(ev,), ecx=lb))
    check("Q4-E1 FUN_6f296640 dispatch ev.type 0..6",
          rets == [12, 1, 0, 13, 14, 11, 0]
          and vt_log == ["slot_110", "slot_114", "dbl_118", "wheel_4c"],
          f"rets={rets} log={vt_log}")

    # Q4-E2: FUN_6f0ab3b0 (滚动条钳制) + FUN_6f297b00 (滚轮步进方向) + FUN_6f291b10 (首可见行反向计算)
    m7 = make_machine()
    sb_vt = m7.alloc(0x140)
    refresh_calls = []
    fire_calls = []
    st_ref = m7.alloc(16)
    m7.write(st_ref, b"\x90" * 16)
    m7.add_func_hook(st_ref, lambda _m, _ab: (refresh_calls.append(1), (0, 0))[1])
    m7.wu32(sb_vt + 0x108, st_ref)
    m7.add_func_hook(0x6F0AB060, lambda _m, ab: (fire_calls.append(_m.rf32(ab)), (1, 0))[1])
    m7.add_func_hook(0x6F28DDB0, lambda _m, _ab: (fire_calls.append("ev6"), (0, 0))[1])

    lb2 = m7.alloc(0x280)
    sb = m7.alloc(0x240)
    m7.wu32(sb, sb_vt)
    m7.wu32(lb2 + 0x238, sb)
    m7.wu32(lb2 + 0x1F0, 25)  # total_rows = 25
    m7.wu32(lb2 + 0x224, 15)  # visible_rows = 15
    m7.wu32(sb + 0xB0, 0)     # enabled & visible (&3 == 0)
    m7.wf32(sb + 0x1EC, 0.0)  # min = 0.0
    m7.wf32(sb + 0x1F0, 10.0) # max = 25 - 15 = 10.0
    m7.wf32(sb + 0x1F4, 10.0) # cur = 10.0 (top!)
    m7.wf32(sb + 0x1F8, 1.0)  # step = 1.0

    # 首可见行：顶(10)→0, 中(7.0)→3, 底(0)→10
    f_top = m7.call(0x6F291B10, args=(), ecx=lb2)
    m7.wf32(sb + 0x1F4, 7.0)
    f_mid = m7.call(0x6F291B10, args=(), ecx=lb2)
    m7.wf32(sb + 0x1F4, 0.0)
    f_bot = m7.call(0x6F291B10, args=(), ecx=lb2)
    m7.wu32(sb + 0xB0, 1)  # hidden
    f_hid = m7.call(0x6F291B10, args=(), ecx=lb2)
    m7.wu32(sb + 0xB0, 0)
    check("Q4-E2 FUN_6f291b10 reversed first_visible = max - cur",
          (f_top, f_mid, f_bot, f_hid) == (0, 3, 10, 0),
          f"top={f_top} mid={f_mid} bot={f_bot} hidden={f_hid}")

    # 滚轮：从顶部 cur=10 向上滚 (+120) 钳制回 10；向下滚 (-120) 三次 → 9, 8, 7 (first_visible=3)；
    # 隐藏时滚轮返 0 且不改 cur
    m7.wf32(sb + 0x1F4, 10.0)
    ev2 = m7.alloc(0x40)
    m7.wu32(ev2 + 0x2C, 120)
    r_up_clamp = m7.call(0x6F297B00, args=(ev2,), ecx=lb2)
    v_up_clamp = m7.rf32(sb + 0x1F4)

    m7.wu32(ev2 + 0x2C, 0xFFFFFF88)  # -120
    for _ in range(3):
        m7.call(0x6F297B00, args=(ev2,), ecx=lb2)
    v_down3 = m7.rf32(sb + 0x1F4)
    f_down3 = m7.call(0x6F291B10, args=(), ecx=lb2)

    m7.wu32(ev2 + 0x2C, 120)
    m7.call(0x6F297B00, args=(ev2,), ecx=lb2)
    v_up1 = m7.rf32(sb + 0x1F4)
    f_up1 = m7.call(0x6F291B10, args=(), ecx=lb2)

    m7.wu32(sb + 0xB0, 2)  # disabled
    r_dis = m7.call(0x6F297B00, args=(ev2,), ecx=lb2)
    m7.wu32(sb + 0xB0, 0)
    check("Q4-E3 FUN_6f297b00 wheel step & direction (delta>0→+step up, <=0→-step down) + clamp",
          r_up_clamp == 1 and v_up_clamp == 10.0
          and v_down3 == 7.0 and f_down3 == 3
          and v_up1 == 8.0 and f_up1 == 2
          and r_dis == 0,
          f"upClamp={v_up_clamp} down3={v_down3}(f={f_down3}) up1={v_up1}(f={f_up1}) dis={r_dis}")

    # Q4-E4: FUN_6f29b710 选中行对齐三支（在视野内不动、sel < first 上对顶、sel > first+vis-1 下对底）
    m7.wf32(sb + 0x1F4, 6.0)  # first = 4, visible = 4..18
    m7.wu32(lb2 + 0x1F8, 10)  # in view
    m7.call(0x6F29B710, args=(), ecx=lb2)
    v_in = m7.rf32(sb + 0x1F4)

    m7.wu32(lb2 + 0x1F8, 2)  # sel < first(4) → cur = 10 - 2 = 8 (first = 2)
    m7.call(0x6F29B710, args=(), ecx=lb2)
    v_above = m7.rf32(sb + 0x1F4)
    f_above = m7.call(0x6F291B10, args=(), ecx=lb2)

    m7.wu32(lb2 + 0x1F8, 22)  # sel > first(2)+14=16 → cur = 10 - 22 + 14 = 2 (first = 8, vis 8..22)
    m7.call(0x6F29B710, args=(), ecx=lb2)
    v_below = m7.rf32(sb + 0x1F4)
    f_below = m7.call(0x6F291B10, args=(), ecx=lb2)
    check("Q4-E4 FUN_6f29b710 align selected row (in-view / above / below)",
          v_in == 6.0 and (v_above, f_above) == (8.0, 2) and (v_below, f_below) == (2.0, 8),
          f"in={v_in} above=({v_above},f={f_above}) below=({v_below},f={f_below})")

    # Q4-E5: FUN_6f29b7a0 选中末项并滚动到底 (cur=0.0, sel=total-1=24, fire ev6)
    head_ptr = m7.alloc(16)
    tail_node = m7.alloc(16)
    m7.wu32(head_ptr, tail_node)
    m7.wu32(tail_node + 4, 0x12340000)  # non-zero tail prev/ptr (>0)
    m7.wu32(lb2 + 0x1E8, head_ptr)
    fire_calls.clear()
    m7.call(0x6F29B7A0, args=(), ecx=lb2)
    sel_end = m7.ru32(lb2 + 0x1F8)
    v_end = m7.rf32(sb + 0x1F4)
    f_end = m7.call(0x6F291B10, args=(), ecx=lb2)
    check("Q4-E5 FUN_6f29b7a0 select last & scroll to bottom (cur=0.0, first=max)",
          sel_end == 24 and v_end == 0.0 and f_end == 10 and "ev6" in fire_calls,
          f"sel={sel_end} cur={v_end} first={f_end} fired={fire_calls}")

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    header = [
        "==============================================================================",
        f"E-0322 Campaign/CustomCampaign(.w3f)/CListBoxWar3 Scroll Probe ({passed}/{total} PASS)",
        f"Game.dll sha256: {game_sha}",
        f"War3.exe sha256: {exe_sha}",
        "==============================================================================",
    ]
    out_text = "\n".join(header + lines + ["", f"TOTAL: {passed}/{total} PASS"]) + "\n"
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(out_text)
    print(f"SUMMARY_SHA256={out_sha}")
    if passed != total:
        sys.exit(1)


if __name__ == "__main__":
    run_all()
