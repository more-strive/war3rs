#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333_hudres_emu.py — E-0333 对局 HUD·资源条链＋四态背板联动 真字节执行对拍探针 v1（2026-12-05 HUD-EV 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。
通道：uc_emu32（unicorn x86-32）执行 Game.dll 真实字节。被测体（全部真字节）：
  读原语 FUN_6f247d30／6f248080／6f247d20／6f247ce0、格读取壳 FUN_6f1c3360（容器+0x40+idx×16）／6f1c3330、食物上限 FUN_6f029ec0、
  维护阈值表 FUN_6f02ac00（缺省装填＋缓存＋注册表两源查找 FUN_6f022250／6f022080）、维护档位 FUN_6f3beb90、
  维护文案 FUN_6f3bec10（含本地化查表 FUN_6f090b00 真字节）、资源条文本站 FUN_6f0c1020、置色 FUN_6f0bfa30、
  四读数站 FUN_6f3b0e00／6f3b1560／6f3b3960／6f3b4960、本机观察者门 FUN_6f350ac0、
  联盟槽 setter FUN_6f38d250／6f38d400、钳制臂 FUN_6f3a5820、累加域清零 0x6f38f9b0、
  观察者原语 FUN_6f056af0／6f0562e0／6f056300／6f056340／6f056e00（含惰建 FUN_6f0565e0／构造 FUN_6f055d30）、
  六键绑定体 FUN_6f24baf0／6f24bc80／6f24bba0／6f24bd30／6f24b930／6f24ba10、解绑体六件、广播体 FUN_6f3b2860（含尾刷新 FUN_6f3b9220）、
  发射站 FUN_6f24a5d0、处理器转发 FUN_6f3a0870、分发器 FUN_6f3a07d0、tick FUN_6f3a4980、
  资源盖 CResourceCover 槽 +0x5c／+0x60（FUN_6f3a2460／6f3a29c0）与悬停处理 FUN_6f3a7400；
  四态联动（§11–§14）：控制族使能槽 vt+0x10c＝FUN_6f0a95f0、状态位测／置／清 FUN_6f0be360／6f0be2d0／6f0bf2f0、能力位测 FUN_6f0be380、
  定义标志测 FUN_6f0a9490、变化槽 vt+0xf0＝FUN_6f0befd0、事件 FUN_6f0be4f0、四态背板切换体 FUN_6f0bf4f0（CControl 槽 vt+0x108）、
  灰度体 FUN_6f0a9700、文本帧状态色前段 FUN_6f0aa2d0（入口至 0x6f0aa3c2 止，站点钩止行）、
  联盟槽显隐臂 FUN_6f39ed80／FUN_6f392290、复位 FUN_6f38f820、对话框刷新 FUN_6f3a8fc0、本机槽判定 FUN_6f249300、子对象取 FUN_6f23de10。
替身面（头注如实列出，皆非被测算式）：CAgentPtr 句柄解析 FUN_6f037350（回传首参并校验标签）、点击音 FUN_6f33b410、
  整数→帧文本 FUN_6f0aa0e0、按键态查询 FUN_6f0576f0、IntegerListener 建立助手五体（6f24bac0／6f24bc50／6f24bde0／6f24b9e0／6f24b900）、
  布局刷新 FUN_6f0bd630、帧旗 FUN_6f0b95b0、本地化表查找 FUN_6f06b030（合成条目）、玩家名 FUN_6f24a890、
  tooltip 构建体 FUN_6f3ac2c0、偏好管理器 FUN_6f023e00／6f023ed0、配置根 FUN_6f04efb0、键存在 FUN_6f6d5df0(源, 节, 键)／按下标取值 FUN_6f6cf080(源, 节, 键, 下标)、
  维护率帧 FUN_6f35a2d0、名字截断体 FUN_6f2a2540（站点钩：仅记实参并写入名字前 size−1 字节）、
  文本帧虚槽 +0x18（替身＝弹出 st0 后 fld1，恒回 1.0f）、同步内存池 FUN_6f04d150／6f04d1f0、
  发射站 kind4／kind7 支 FUN_6f241d30／6f24a7c0、FPS／内存文本体 FUN_6f3b0bc0／6f3b18e0；
  四态联动节：FUN_6f09cca0（变化位含 1 的悬停分支）、观察者查询 FUN_6f0566d0（回 rig.obs_q）、四态预建 FUN_6f0be5a0（回填首槽）、
  控件虚槽 vt+0x10／+0x104 与背板帧虚槽 vt+0／+0xd0／+0xd4／+0xd8（记日志）、[this+0xb4]→+0x10 矩形求值函数指针（恒回 1）、
  键串查表 FUN_6f324ad0（回传键指针）、提示写 FUN_6f0a62a0、刷新 FUN_6f0ac320、FUN_6f3b2950／6f391fb0（§14 记日志）、
  FUN_6f392290（§14 记日志；§13 用真字节）；文本帧状态色后段（文字重排）未对拍，只做静态钉。
  Storm 导入 #401/#403（分配器）、#501 SStrCopy／#503 SStrCat／#506 SStrLength／#507 SStrDup／#578 SStrPrintf、MSVCR120!memcpy。
合成内存：宿主、玩家容器（真虚表 0x6f9716f4）、值对象、CResourceBar（真虚表 0x6f993e54）、处理器（真虚表 0x6f993e38）、
  CResourceCover（真虚表 0x6f993dc8）、文本帧、Misc 注册表对象（真虚表 0x6f950ce8）、CGameUI 合成对象（[0x6fbe6350]）；
  四态联动节：控件（合成虚表，vt+0xf0／+0x108 指真字节）、四态背板帧、高亮／按下子帧、文本帧、联盟槽帧（+0x16c 槽帧数组、+0x18c..+0x1a4 七帧）、旗帧。
对拍：每节带独立 Python 模型，逐例比对。确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
用法：python -I probe_e0333_hudres_emu.py [--write | --check]
      默认只打印；--write 断言全过后写 evidence/summaries/e0333-hudres-emu.txt；--check 与在档摘要逐字节比对。
"""
import hashlib
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333-hudres-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402（import 失败时自动把 <仓库>/.local/pylib 并入 sys.path）
unicorn = uc.unicorn
from unicorn import x86_const as xr  # noqa: E402

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# ── 地址（Game.dll 首选基址）──
P_HOST = 0x6FBE4238            # 对局宿主全局（+0x28 本机槽 u16；+0x58 起容器槽数组）
P_ACC_G = 0x6FBE6574           # 联盟黄金累加域（全局）
P_ACC_L = 0x6FBE6578           # 联盟木材累加域（全局）
P_CGAMEUI = 0x6FBE6350         # CGameUI 全局
P_UPKEEP_SENT = 0x6FB59310     # 维护阈值表缓存哨兵（10 int 表首）
P_UPKEEP_ROW = 0x6FB592F0      # 缺省表行选择子（维护阈值表与食物上限缺省共用；写方 FUN_6f029470，字节面见静态探针）
P_FOOD_SENT = 0x6FB5930C       # 食物上限缓存哨兵
T_UPKEEP_DEF = 0x6F951E40      # 维护阈值缺省表 2 行 × 10 int
T_FOOD_DEF = 0x6F951E90        # 食物上限缺省 2 int
K_UPKEEP = "UpkeepUsage"
K_FOODCEIL = "FoodCeiling"
T_L10N_1 = 0x6FBB9CD4          # 本地化表 1（合成：查无）
T_L10N_2 = 0x6FBB9CAC          # 本地化表 2（合成条目）
EVT_COVER = 0x6FB69BB8         # CResourceCover→处理器静态事件对象（+8 码，+0xc 盖）
VT_PLAYER = 0x6F9716F4         # CPlayerWar3 虚表
VT_BAR = 0x6F993E54            # CResourceBar 虚表
VT_HANDLER = 0x6F993E38        # CResourceBarEventHandler 虚表
VT_COVER = 0x6F993DC8          # CResourceCover 虚表
VT_REGISTRY = 0x6F950CE8       # Misc 注册表对象虚表

F_READ_GOLD = 0x6F247D30
F_READ_LUMB = 0x6F248080
F_READ_FOOD_USED = 0x6F247D20
F_READ_FOOD_CAP = 0x6F247CE0
F_CELL_DIV = 0x6F1C3360
F_SLOT = 0x6F1C3330
F_FOODCEIL = 0x6F029EC0
F_UPKEEP_T = 0x6F02AC00
F_TIER = 0x6F3BEB90
F_UPKEEP_FMT = 0x6F3BEC10
F_SETTEXT = 0x6F0C1020
F_SETCOLOR = 0x6F0BFA30
F_ST_GOLD = 0x6F3B0E00
F_ST_LUMB = 0x6F3B1560
F_ST_FOOD = 0x6F3B3960
F_ST_UPKEEP = 0x6F3B4960
F_ISOBS = 0x6F350AC0          # FUN_6f350ac0：本机容器 +0xf0（PLAYER_STATE_OBSERVER 格）
F_SET_G = 0x6F38D250
F_SET_L = 0x6F38D400
F_CLAMP = 0x6F3A5820
F_ACC_RESET = 0x6F38F9B0
F_OBS_REG = 0x6F056AF0
F_OBS_UNREG = 0x6F056E00
F_BROADCAST = 0x6F3B2860
F_EMIT = 0x6F24A5D0
F_TICK = 0x6F3A4980
F_COVER_ENTER = 0x6F3A2460
F_COVER_LEAVE = 0x6F3A29C0
F_NAME_TRUNC_CALL = 0x6F3BECA3  # call 0x6f2a2540 指令地址（站点钩）
BIND_SEQ = [                   # 广播体绑定调用形（绑定体，kind，键，解绑体）——按调用站次序
    (0x6F24BAF0, 0, 0x8026B, 0x6F24D730), (0x6F24BC80, 1, 0x8026C, 0x6F24D770),
    (0x6F24BBA0, 3, 0x8026D, 0x6F24D750), (0x6F24BD30, 4, 0x8026E, 0x6F24D790),
    (0x6F24B930, 2, 0x80270, 0x6F24D6F0), (0x6F24BA10, 2, 0x8026F, 0x6F24D710)]
EMIT_KEY = {0: 0x8026B, 1: 0x8026C, 2: 0x8026D, 3: 0x8026E, 4: 0x8026F, 5: 0x80270}   # 发射站跳转表 @0x6f24a794（kind 6 不发射、7 走 FUN_6f24a7c0）
TAG = 0x5A11
F1_BITS = 0x3F800000           # 1.0f

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def cstr(mach, va):
    out = b""
    while True:
        c = mach.r(va + len(out), 1)
        if c == b"\0":
            return out
        out += c


def s32(v):
    v &= 0xFFFFFFFF
    return v - 0x100000000 if v & 0x80000000 else v


def sdiv(a, b):
    """x86 idiv：向零截断。"""
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


# ── 模型（独立手写）──
def m_cell(raw, idx):
    """FUN_6f1c3360 模型（执行台对拍后定）：idx∈{1,2} ⇒ /10；其余 ⇒ 原值。"""
    return sdiv(s32(raw), 10) if idx in (1, 2) else s32(raw)


def m_tier(t, used):
    """FUN_6f3beb90 模型：T(i)=表[i]（i≥10 恒 0）。"""
    def T(i):
        return t[i] if i < len(t) else 0
    i = 0
    if T(0) == 0:
        return 1
    while True:
        if T(i) >= used:
            return i + 1
        i += 1
        if T(i) == 0:
            return i + 1


def m_upkeep_text(tier, table):
    """table：键→文本。档 0/1 ⇒ UPKEEP_NONE；2 ⇒ UPKEEP_LOW；3 ⇒ UPKEEP_HIGH（缺键 ⇒ 该支空串）；
    档 >3 ⇒ 键 UPKEEP_HIGH%d(档−2) 命中则取之，否则「UPKEEP_HIGH 文本＋空格＋十进制(档−2)」（执行台对拍后定）。"""
    if tier <= 1:
        return table.get("UPKEEP_NONE", "")
    if tier == 2:
        return table.get("UPKEEP_LOW", "")
    if tier == 3:
        return table.get("UPKEEP_HIGH", "")
    v = table.get("UPKEEP_HIGH%d" % (tier - 2))
    return v if v is not None else table.get("UPKEEP_HIGH", "") + " %d" % (tier - 2)


def m_clamp(cur, acc, cap, step, plus):
    amt = step if plus else -step
    if cur + amt < 0:
        amt = -cur
    elif acc + amt > cap:
        amt = cap - acc
    return amt


class Rig:
    def __init__(self, dll):
        self.m = uc.Machine(dll)
        m = self.m
        self.log = []
        self.key_state = 0
        self.player_name = 0
        self.pref = {}
        self.l10n = {}
        self.entries = {}
        self.lists = {}           # 源对象 → (键, [int…])；键 ∈ {"UpkeepUsage","FoodCeiling"}
        self.listener = None
        m.mu.mem_map(0, 0x1000)      # 零页：SEH 序言读 fs:[0]（uc_emu32 FS 基址 0；先例 e0302／e0314／e0300-w12）
        m.w32(0, 0xFFFFFFFF)         # SEH 链尾
        m.install_engine_alloc(("Storm.dll", "#401"), ("Storm.dll", "#403"))
        m.set_import(("MSVCR120.dll", "memcpy"), self._memcpy)
        m.set_import(("Storm.dll", "#506"), self._strlen)
        m.set_import(("Storm.dll", "#501"), self._strcopy)
        m.set_import(("Storm.dll", "#503"), self._strcat)
        m.set_import(("Storm.dll", "#507"), self._strdup)
        m.set_import(("Storm.dll", "#578"), self._sprintf)
        hooks = {
            0x6F037350: self._resolve, 0x6F33B410: self._click, 0x6F0AA0E0: self._inttext,
            0x6F0576F0: self._keystate, 0x6F0BD630: self._ret1, 0x6F0B95B0: self._ret1,
            0x6F06B030: self._l10n_lookup, 0x6F24A890: self._name, 0x6F3AC2C0: self._tooltip,
            0x6F023E00: self._prefmgr, 0x6F023ED0: self._prefget, 0x6F04EFB0: self._cfgroot,
            0x6F6D5DF0: self._haskey, 0x6F6CF080: self._listget, 0x6F04D150: self._poolalloc,
            0x6F04D1F0: self._poolfree, 0x6F241D30: self._kind4, 0x6F24A7C0: self._kind7,
            0x6F3B0BC0: self._fps, 0x6F3B18E0: self._mem, 0x6F35A2D0: self._rateframe,
            0x6F24BAC0: self._listener_helper4, 0x6F24BC50: self._listener_helper4,
            0x6F24BDE0: self._listener_helper5, 0x6F24B9E0: self._listener_helper4,
            0x6F24B900: self._listener_helper4}
        for addr, fn in hooks.items():
            m.add_func_hook(addr, fn)
        m.add_site_hook(F_NAME_TRUNC_CALL, self._site_trunc)
        # 合成虚表与桩
        self.stub_fld1 = m.alloc(16)
        m.w(self.stub_fld1, b"\xd9\xd8\xd9\xe8\xc3")   # fstp st(0)；fld1；ret
        self.stub_plain = m.alloc(16)
        m.w(self.stub_plain, b"\xc3")
        m.add_func_hook(self.stub_plain, self._plain_call)
        self.stub_obs = m.alloc(16)
        m.w(self.stub_obs, b"\xc3")
        m.add_func_hook(self.stub_obs, self._obs_call)
        self.vt_frame = m.alloc(0x40)
        m.w32(self.vt_frame + 0x18, self.stub_fld1)
        m.w32(self.vt_frame + 0x24, self.stub_plain)
        self.vt_plain = m.alloc(0x80)
        m.w32(self.vt_plain + 0x0C, self.stub_obs)
        m.w32(self.vt_plain + 0x64, self.stub_plain)
        self.probe_obs = m.alloc(0x10)
        m.w32(self.probe_obs, self.vt_plain, 9)
        # 配置根（FUN_6f04efb0 替身返回）＋Misc 注册表对象
        self.cfg_root = m.alloc(0x40)
        self.cfg_inner = m.alloc(0x40)
        self.registry = m.alloc(0x80)
        m.w32(self.cfg_root + 0x10, self.cfg_inner)
        m.w32(self.cfg_inner + 0x4C, self.registry)
        m.w32(self.registry, VT_REGISTRY)
        self.cfg_a = m.alloc(0x20)
        self.cfg_b = m.alloc(0x20)
        self.pref_mgr = m.alloc(0x10)
        # CGameUI 合成
        self.cui = m.alloc(0x500)
        m.w32(P_CGAMEUI, self.cui)
        self.cui_flag_ptr = m.alloc(4)
        m.w32(self.cui + 0x1AC, self.cui_flag_ptr)
        self.tooltip = m.alloc(0x100)
        m.w32(self.tooltip, self.vt_plain)
        m.w32(self.cui + 0x1CC, self.tooltip)

    # ── Storm CRT 替身 ──
    @staticmethod
    def _memcpy(mm, ab):
        dst, src, n = mm.r32(ab, 3)
        if n:
            mm.w(dst, mm.r(src, n))
        return 0, dst

    def _strlen(self, mm, ab):
        return 1, len(cstr(mm, mm.r32(ab)))

    def _strcopy(self, mm, ab):
        dst, src, mx = mm.r32(ab, 3)
        s = cstr(mm, src)[:mx - 1] if mx else b""
        mm.w(dst, s + b"\0")
        return 3, len(s)

    def _strcat(self, mm, ab):
        dst, src, mx = mm.r32(ab, 3)
        cur = cstr(mm, dst)
        s = cstr(mm, src)[:max(mx - 1 - len(cur), 0)]
        mm.w(dst + len(cur), s + b"\0")
        return 3, len(cur) + len(s)

    def _strdup(self, mm, ab):
        s = cstr(mm, mm.r32(ab))
        p = mm.alloc(len(s) + 1)
        mm.w(p, s + b"\0")
        return 3, p

    @staticmethod
    def _sprintf(mm, ab):
        dst, size, fmtp = mm.r32(ab, 3)
        fmt = cstr(mm, fmtp).decode("latin-1")
        out, ai, pos = [], 0, 0
        while pos < len(fmt):
            ch = fmt[pos]
            if ch != "%":
                out.append(ch)
                pos += 1
                continue
            mt = re.match(r"%([-+0 #]*)([0-9]*)(?:\.([0-9]+))?([uds%])", fmt[pos:])
            if not mt:
                raise uc.EmuError("未建模格式符 %r" % fmt[pos:])
            flags, width, prec, conv = mt.group(1), mt.group(2), mt.group(3), mt.group(4)
            pos += mt.end()
            if conv == "%":
                out.append("%")
                continue
            val = mm.r32(ab + 12 + 4 * ai)
            ai += 1
            if conv == "s":
                s = cstr(mm, val).decode("latin-1")
                if prec:
                    s = s[:int(prec)]
            else:
                s = "%d" % (val if conv == "u" else s32(val))
                if prec:
                    s = s.zfill(int(prec))
            if width:
                w = int(width)
                s = s.ljust(w) if "-" in flags else s.rjust(w, "0" if "0" in flags else " ")
            out.append(s)
        text = "".join(out).encode("latin-1")
        if size:
            text = text[:size - 1]
        mm.w(dst, text + b"\0")
        return 0, len(text)

    # ── 被测体外围替身 ──
    def _resolve(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        ok = ecx != 0 and mm.r32(ecx + 0xC) == edx
        return 0, (ecx if ok else 0)

    def _click(self, mm, ab):
        self.log.append(("click",))
        return 0, 0

    def _inttext(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("inttext", ecx, s32(mm.r32(ab))))
        return 1, 0

    def _keystate(self, mm, ab):
        self.log.append(("keystate", mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, self.key_state

    def _ret1(self, mm, ab):
        return 1, 0

    def _l10n_lookup(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        key = cstr(mm, mm.r32(ab)).decode("latin-1")
        if ecx != T_L10N_2:
            return 1, 0
        if key not in self.l10n:
            return 1, 0
        if key not in self.entries:
            e = mm.alloc(0x20)
            t = mm.alloc(len(self.l10n[key].encode("latin-1")) + 1)
            mm.w(t, self.l10n[key].encode("latin-1") + b"\0")
            mm.w32(e + 0x1C, t)
            self.entries[key] = e
        return 1, self.entries[key]

    def _name(self, mm, ab):
        return 1, self.player_name

    def _tooltip(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        self.log.append(("tooltip", ecx, mm.r32(ab)))
        return 1, 0

    def _prefmgr(self, mm, ab):
        return 0, self.pref_mgr

    def _prefget(self, mm, ab):
        idx, out = mm.r32(ab, 2)
        mm.w32(out, self.pref.get(idx, 0))
        return 2, 1

    def _cfgroot(self, mm, ab):
        return 0, self.cfg_root

    def _haskey(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        key = cstr(mm, mm.r32(ab + 4)).decode("latin-1")
        ent = self.lists.get(ecx)
        return 2, 1 if ent and ent[0] == key else 0

    def _listget(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        idx = mm.r32(ab + 8)
        ent = self.lists.get(ecx)
        return 3, (ent[1][idx] if ent and idx < len(ent[1]) else 0)

    def _poolalloc(self, mm, ab):
        return 3, mm.alloc(0x40)

    def _poolfree(self, mm, ab):
        return 3, 0

    def _kind4(self, mm, ab):
        self.log.append(("kind4",))
        return 0, 1

    def _kind7(self, mm, ab):
        self.log.append(("kind7",))
        return 0, 1

    def _fps(self, mm, ab):
        self.log.append(("fps",))
        return 0, 0

    def _mem(self, mm, ab):
        self.log.append(("mem",))
        return 0, 0

    def _rateframe(self, mm, ab):
        self.log.append(("rateframe",))
        return 0, 0

    def _listener_helper4(self, mm, ab):     # 6f24bac0／6f24bc50／6f24b9e0／6f24b900：ret 0x10
        out = mm.r32(ab)
        mm.w32(out, self.listener)
        return 4, out

    def _listener_helper5(self, mm, ab):     # 6f24bde0（绑定体直调形）：ret 0x14
        out = mm.r32(ab)
        mm.w32(out, self.listener)
        return 5, out

    def _plain_call(self, mm, ab):
        self.log.append(("vtcall", mm.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 0

    def _obs_call(self, mm, ab):
        evt = mm.r32(ab)
        self.log.append(("obs", s32(mm.r32(evt + 8)), s32(mm.r32(evt + 0xC)), s32(mm.r32(evt + 0x10))))
        return 1, 0

    def _site_trunc(self, mm):
        esp = mm.mu.reg_read(xr.UC_X86_REG_ESP)
        f1, f0, buf, size = mm.r32(esp, 4)
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        name = cstr(mm, ecx) if ecx else b""
        self.log.append(("trunc", ecx, edx, f1, f0, buf, size))
        mm.w(buf, name[:size - 1] + b"\0")
        mm.mu.reg_write(xr.UC_X86_REG_ESP, esp + 0x10)          # 被替身 ret 0x10 的净效果（返回址压弹相抵）
        mm.mu.reg_write(xr.UC_X86_REG_EIP, F_NAME_TRUNC_CALL + 5)  # 越过 call 指令

    # ── 合成对象工厂 ──
    def frame(self, cap=0x40, width=0.05):
        f = self.m.alloc(0xC0)
        self.m.w32(f, self.vt_frame)
        self.m.w32(f + 0x8C, 0x11111111)
        self.m.wf(f + 0x90, width)
        self.m.w32(f + 0x94, cap, cap, self.m.alloc(cap + 1), 0)
        return f

    def text(self, f):
        return cstr(self.m, self.m.r32(f + 0x9C)).decode("latin-1")

    def set_text(self, f, s):
        self.m.call(F_SETTEXT, args=(self.m.alloc(len(s) + 1) if False else self._str(s),), ecx=f)

    def _str(self, s):
        p = self.m.alloc(len(s.encode("latin-1")) + 1)
        self.m.w(p, s.encode("latin-1") + b"\0")
        return p

    def color(self, f):
        b = self.m.r(f + 0x68, 4)          # [+0x68]=A、[+0x69]=B、[+0x6a]=G、[+0x6b]=R
        return (b[0] << 24) | (b[3] << 16) | (b[2] << 8) | b[1]   # 还原为 AARRGGBB

    def container(self):
        c = self.m.alloc(0x300)
        self.m.w32(c, VT_PLAYER, 2)   # +0 虚表；+4 引用计数；+8 观察者表（惰建）
        for off in (0x40, 0x50, 0x60, 0x80, 0x90, 0xA0, 0xC0, 0xF0, 0x110, 0x120):   # 状态格 0/1/2/4/5/6/8/11/13/14
            self.setval(c, off, 0)
        return c

    def setval(self, c, off, raw):
        vo = self.m.r32(c + off + 8)
        if not vo:
            vo = self.m.alloc(0x80)
            self.m.w32(vo + 0xC, TAG)
            self.m.w32(c + off + 8, vo, TAG)
        self.m.w32(vo + 0x78, raw & 0xFFFFFFFF)

    def host(self, containers, local=0):
        h = self.m.alloc(0x400)
        self.m.w32(P_HOST, h)
        self.m.w32(h + 0x58, *containers)
        self.m.w(h + 0x28, struct.pack("<H", local))
        return h

    def bar(self, slot=0xC, handler=None):
        """slot 缺省 0xc＝ctor FUN_6f383c30 @0x6f383c6a 的 +0x150 初值（非任何玩家槽 ⇒ 首 tick 广播本机槽必不早返）。"""
        b = self.m.alloc(0x180)
        self.m.w32(b, VT_BAR)
        self.m.w32(b + 0x124, self.frame(), self.frame(), self.frame(), self.frame())
        self.m.w32(b + 0x150, slot)
        self.m.w32(b + 0x160, handler or 0)
        return b

    def handler(self, b):
        h = self.m.alloc(0x10)
        self.m.w32(h, VT_HANDLER, 5, 0, b)      # +0 虚表；+4 引用计数；+0xc 回指资源条
        return h

    def buf(self, size=0x40, fill=0xAA):
        p = self.m.alloc(size)
        self.m.w(p, bytes([fill]) * size)
        return p


def sec_reads(rig):
    say("")
    say("§1 读原语与格读取壳（真字节 FUN_6f247d30／6f248080／6f247d20／6f1c3360）")
    c = rig.container()
    bad, shown = 0, []
    for raw in (0, 1, 5, 9, 10, 11, 99, 12345, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFF, 0xFFFFFFF6):
        rig.setval(c, 0x50, raw)
        rig.setval(c, 0x60, raw)
        g = s32(rig.m.call(F_READ_GOLD, ecx=c)[0])
        l = s32(rig.m.call(F_READ_LUMB, ecx=c)[0])
        want = sdiv(s32(raw), 10)
        bad += g != want or l != want
        shown.append((s32(raw), g))
    check(bad == 0, "黄金／木材读原语 12 例（含 −1／−10／INT_MIN）＝ raw/10 向零截断：%s" % shown[6:])
    bad, shown = 0, []
    for idx in (0, 1, 2, 3, 4, 13, 14):
        for raw in (0, 1, 9, 10, 21, -1, -5, -21, 101):
            vo = rig.m.alloc(0x80)
            rig.m.w32(vo + 0xC, TAG)
            cell = c + 0x40 + idx * 16
            rig.m.w32(cell + 8, vo, TAG)
            rig.m.w32(vo + 0x78, raw & 0xFFFFFFFF)
            got = s32(rig.m.call(F_CELL_DIV, args=(idx,), ecx=c)[0])
            bad += got != m_cell(raw, idx)
            if raw in (21, -21):
                shown.append((idx, raw, got))
    check(bad == 0, "FUN_6f1c3360(容器, idx)：格＝容器+0x40+idx×16；idx∈{1,2} ⇒ /10，其余 ⇒ 原值（7 idx × 9 raw）：%s" % shown)
    rig.setval(c, 0x90, 300)
    check(s32(rig.m.call(F_READ_FOOD_USED, ecx=c)[0]) == 300, "食物占用读原语 FUN_6f247d20＝容器+0x90 格原值（不 /10）")


def sec_foodcap(rig):
    say("")
    say("§2 食物上限 FUN_6f247ce0 ＝ min(+0x80, +0xa0, FUN_6f029ec0())；全局上限惰取（Misc/FoodCeiling，钳 [1,300]）")
    c = rig.container()
    base = [rig.m.r32(T_FOOD_DEF + 4 * k) for k in range(2)]
    say("  缺省表 @0x6f951e90 = %s；像内哨兵 [0x6fb5930c] = %d" % (base, s32(rig.m.r32(P_FOOD_SENT))))
    rig.setval(c, 0x80, 50)
    rig.setval(c, 0xa0, 100)
    bad = 0
    for row_sel, ceil0 in ((0, base[0]), (1, base[1]), (2, base[0]), (0xFFFFFFFF, base[0])):
        rig.m.w32(P_UPKEEP_ROW, row_sel)
        rig.m.w32(P_FOOD_SENT, 0xFFFFFFFF)
        rig.m.w32(rig.registry + 4, 0, 0)
        got = rig.m.call(F_READ_FOOD_CAP, ecx=c)[0]
        bad += got != min(50, 100, ceil0) or rig.m.r32(P_FOOD_SENT) != ceil0
    check(bad == 0, "两源皆空 ⇒ 缺省：行选择子 0／2／−1 ⇒ 行 0（%d）、1 ⇒ 行 1（%d）；FUN_6f029ec0 缓存＝缺省值" % tuple(base))
    for lst, want_ceiling in (([500], 300), ([0], 1), ([100], 100), ([], 1)):
        rig.m.w32(P_FOOD_SENT, 0xFFFFFFFF)
        rig.m.w32(rig.registry + 4, 0, rig.cfg_b)
        rig.lists[rig.cfg_b] = ("FoodCeiling", lst)
        got = rig.m.call(F_READ_FOOD_CAP, ecx=c)[0]
        bad = got != min(50, 100, want_ceiling) or rig.m.r32(P_FOOD_SENT) != want_ceiling
        if not check(not bad, "地图源 FoodCeiling=%s ⇒ 全局上限 %d；min(50,100,%d)=%d" % (lst, want_ceiling, want_ceiling, got)):
            say("    缓存=%d" % s32(rig.m.r32(P_FOOD_SENT)))
    rig.lists.pop(rig.cfg_b, None)
    rig.m.w32(rig.registry + 4, 0, 0)
    rig.m.w32(P_FOOD_SENT, 0xFFFFFFFF)
    rig.setval(c, 0x80, 120)
    rig.setval(c, 0xa0, 90)
    got = rig.m.call(F_READ_FOOD_CAP, ecx=c)[0]
    check(got == 90, "min 取三路最小：供给 120、上限格 90、全局 %d ⇒ %d" % (s32(rig.m.r32(P_FOOD_SENT)), got))


def sec_upkeep_table(rig):
    say("")
    say("§3 维护阈值表 FUN_6f02ac00：越界、缺省两行、注册表两源、十元缓存")
    def_tab = [rig.m.r32(T_UPKEEP_DEF + 4 * k) for k in range(20)]
    say("  缺省表 @0x6f951e40（2 行 × 10）= %s ‖ %s；像内哨兵 [0x6fb59310] = %d" % (s32list(def_tab[:10]), s32list(def_tab[10:]), s32(rig.m.r32(P_UPKEEP_SENT))))
    rig.m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
    check(rig.m.call(F_UPKEEP_T, ecx=10)[0] == 0 and rig.m.call(F_UPKEEP_T, ecx=11)[0] == 0 and rig.m.r32(P_UPKEEP_SENT) == 0xFFFFFFFF,
          "idx≥10 ⇒ 0，且不触发表装填（哨兵保持 −1）")
    bad = 0
    for row_sel, want in ((0, 0), (1, 1), (2, 0), (0xFFFFFFFF, 0), (7, 0)):
        rig.m.w32(P_UPKEEP_ROW, row_sel)
        rig.m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
        rig.m.w32(rig.registry + 4, 0, 0)
        got = [rig.m.call(F_UPKEEP_T, ecx=i)[0] for i in range(10)]
        bad += got != def_tab[want * 10:want * 10 + 10]
        check(got == def_tab[want * 10:want * 10 + 10], "两源皆空、行选择子 %s ⇒ 缺省行 %d = %s…（哨兵清、表缓存）" % (
            s32(row_sel) if row_sel != 0xFFFFFFFF else "−1（像内值）", want, s32list(got[:3])))
    for src_a, src_b, want in ((("UpkeepUsage", [7, 8, 9]), ("UpkeepUsage", [1, 2, 3]), [7, 8, 9] + [0] * 7),
                               (None, ("UpkeepUsage", [10000] * 8), [10000] * 8 + [0, 0]),
                               (("UpkeepUsage", [5]), None, [5] + [0] * 9),
                               (("FoodCeiling", [1, 2, 3]), ("UpkeepUsage", [4, 5]), [4, 5] + [0] * 8)):
        rig.m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
        rig.m.w32(rig.registry + 4, rig.cfg_a if src_a else 0, rig.cfg_b if src_b else 0)
        rig.lists.pop(rig.cfg_a, None)
        rig.lists.pop(rig.cfg_b, None)
        if src_a:
            rig.lists[rig.cfg_a] = src_a
        if src_b:
            rig.lists[rig.cfg_b] = src_b
        got = [rig.m.call(F_UPKEEP_T, ecx=i)[0] for i in range(10)]
        exp = want
        if not check(got == exp, "源 A=%s、源 B=%s ⇒ 表 = %s" % (
                src_a[1] if src_a and src_a[0] == "UpkeepUsage" else ("异键" if src_a else "空"),
                src_b[1] if src_b and src_b[0] == "UpkeepUsage" else ("异键" if src_b else "空"), s32list(got[:4]))):
            say("    got=%s want=%s" % (s32list(got), s32list(exp)))
    rig.lists.pop(rig.cfg_a, None)
    rig.lists.pop(rig.cfg_b, None)
    rig.m.w32(rig.registry + 4, 0, 0)
    rig.m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
    rig.m.w32(P_UPKEEP_ROW, 0xFFFFFFFF)


def s32list(v):
    return [s32(x) for x in v]


def sec_tier(rig):
    say("")
    say("§4 维护档位 FUN_6f3beb90(资源条)（食物占用 FUN_6f247d20 对阈值表逐档比较）")
    c0, c1 = rig.container(), rig.container()
    rig.host([c0, c1], local=0)
    b = rig.bar(slot=1)
    bad = 0
    rows = []
    for row_sel, t in ((1, [50, 80, 10000, 10000, 10000, 10000, 10000, 10000, 10000, 10000]),
                       (0xFFFFFFFF, [40, 70, 10000, 10000, 10000, 10000, 10000, 10000, 10000, 10000])):
        rig.m.w32(P_UPKEEP_ROW, row_sel)
        rig.m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
        rig.m.w32(rig.registry + 4, 0, 0)
        for used in (0, 40, 41, 50, 51, 70, 71, 80, 81, 10000, 10001):
            rig.setval(c0, 0x90, used)
            got = rig.m.call(F_TIER, ecx=b)[0]
            bad += got != m_tier(t, used)
            rows.append((s32(t[0]), s32(t[1]), used, got))
    check(bad == 0, "缺省两行 × 11 个占用值与模型一致：%s" % [r for r in rows if r[2] in (41, 51, 71, 81, 10001)])
    rig.m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
    rig.m.w32(rig.registry + 4, 0, rig.cfg_b)
    rig.lists[rig.cfg_b] = ("UpkeepUsage", [10000] * 8)
    t = [10000] * 8 + [0, 0]
    bad = 0
    rows = []
    for used in (0, 1, 100, 10000, 10001, 20000):
        rig.setval(c0, 0x90, used)
        got = rig.m.call(F_TIER, ecx=b)[0]
        bad += got != m_tier(t, used)
        rows.append((used, got))
    rig.lists.pop(rig.cfg_b, None)
    rig.m.w32(rig.registry + 4, 0, 0)
    check(bad == 0, "地图表 [10000×8]＋越界补 0：占用 0／1／100／10000 ⇒ 档 1；10001 ⇒ %d；20000 ⇒ %d" % (rows[4][1], rows[5][1]))
    # 容器选择：本机观察者门 FUN_6f350ac0（本机容器 +0xf0）≠ 0 ⇒ 取资源条观察槽容器
    rig.m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
    rig.setval(c0, 0x90, 5)
    rig.setval(c1, 0x90, 60)
    rig.setval(c0, 0xF0, 0)
    got_local = rig.m.call(F_TIER, ecx=b)[0]
    rig.setval(c0, 0xF0, 1)
    got_obs = rig.m.call(F_TIER, ecx=b)[0]
    rig.setval(c0, 0xF0, 0)
    rig.setval(c0, 0xF0, 1)
    gate = rig.m.call(F_ISOBS)[0]
    rig.setval(c0, 0xF0, 0)
    check(got_local == 1 and got_obs == 2 and gate == 1, "门=0 ⇒ 本机容器（占用 5 ⇒ 档 %d）；门≠0 ⇒ 观察槽容器（占用 60 ⇒ 档 %d）" % (got_local, got_obs))
    rig.m.w32(rig.registry + 4, 0, 0)


def sec_fmt(rig):
    say("")
    say("§5 维护文案 FUN_6f3bec10(资源条, 档, 缓冲, 容量)：跳转表分支、回退链、观察者路")
    c = rig.container()
    rig.host([c], local=0)
    b = rig.bar()
    rig.m.w32(P_UPKEEP_ROW, 1)
    full = {"UPKEEP_NONE": "[none]", "UPKEEP_LOW": "[low]", "UPKEEP_HIGH": "[high]", "UPKEEP_HIGH2": "[high2]"}
    bad = 0
    rows = []
    for l10n in (full, {"UPKEEP_NONE": "[none]", "UPKEEP_HIGH": "[high]"}, {}):
        rig.l10n = dict(l10n)
        for tier in (0, 1, 2, 3, 4, 7):
            p = rig.buf()
            rig.m.call(F_UPKEEP_FMT, args=(tier, p, 0x40), ecx=b)
            got = cstr(rig.m, p).decode("latin-1")
            bad += got != m_upkeep_text(tier, l10n)
            rows.append((len(l10n), tier, got))
    if bad:
        say("    实得：%s" % rows)
    check(bad == 0, "18 例与模型一致；全表：档 0/1→[none]、2→[low]、3→[high]、4→[high2]、7→\"[high] 5\"；缺 UPKEEP_LOW 的表：档 2 ⇒ 空串、7 ⇒ \"[high] 5\"")
    rig.l10n = {}
    rows = []
    for tier in (0, 1, 2, 3, 4, 7, 9):
        p = rig.buf()
        rig.m.call(F_UPKEEP_FMT, args=(tier, p, 0x40), ecx=b)
        rows.append((tier, cstr(rig.m, p).decode("latin-1")))
    check([r[1] for r in rows] == ["", "", "", "", " 2", " 5", " 7"], "本地化表空：档 0..3 ⇒ 空串；档 4／7／9 ⇒「空格＋(档−2)」：%s" % rows)
    rig.l10n = {"UPKEEP_HIGH2": "[high2]"}
    p = rig.buf()
    rig.m.call(F_UPKEEP_FMT, args=(4, p, 0x40), ecx=b)
    check(cstr(rig.m, p).decode("latin-1") == "[high2]", "键 UPKEEP_HIGH2 在表 ⇒ 档 4 取该键文本（不再追加）")
    rig.l10n = {}
    # 观察者路：FUN_6f350ac0() ≠ 0 ⇒ 观察槽玩家名（空名 ⇒ " "）经 FUN_6f2a2540（站点钩）
    f = rig.m.r32(b + 0x12C)
    rig.m.wf(f + 0x90, 0.03125)
    name = rig._str("PlayerNine")
    rows = []
    for nm, want_ecx, want_text in ((name, name, "PlayerNi"), (0, 0x6F965C00, " ")):
        rig.player_name = nm
        rig.setval(c, 0xF0, 1)
        rig.log = []
        p = rig.buf()
        rig.m.call(F_UPKEEP_FMT, args=(2, p, 9), ecx=b)
        t = [x for x in rig.log if x[0] == "trunc"]
        rows.append((t[0] if t else None, p, cstr(rig.m, p).decode("latin-1"), want_ecx, want_text))
    rig.setval(c, 0xF0, 0)
    rig.player_name = 0
    ok = (all(r[0] == ("trunc", r[3], 0x11111111, F1_BITS, 0x3D000000, r[1], 9) for r in rows)
          and rows[0][2] == rows[0][4] and rows[1][2] == rows[1][4])
    if not ok:
        say("    实得：%s" % [(tuple(hex(x) if isinstance(x, int) and x > 0xFFFFF else x for x in (r[0] or ())), r[2]) for r in rows])
    check(ok, "观察者路：FUN_6f2a2540(ecx=名／空名 ⇒ \" \"@0x6f965c00, edx=[帧+0x8c], f1=1.0（帧槽+0x18 替身）, f0=[帧+0x90], buf, size)；"
              "名 \"PlayerNine\" 容量 9 ⇒ 缓冲 %r；空名 ⇒ %r" % (rows[0][2], rows[1][2]))


def sec_setters(rig):
    say("")
    say("§6 联盟槽 setter／钳制臂／累加域（FUN_6f38d250／6f38d400／6f3a5820／0x6f38f9b0）")
    c = rig.container()
    rig.host([c], local=0)
    s = rig.m.alloc(0x200)
    m = rig.m
    m.w32(s + 0x1A0, 0x11110000, 0x22220000)
    m.w32(s + 0x17C, 0, 0)
    m.w32(P_ACC_G, 0, 0)
    rig.log = []
    m.call(F_SET_G, args=(250,), ecx=s)
    m.call(F_SET_G, args=(0,), ecx=s)
    m.call(F_SET_L, args=(-30,), ecx=s)
    ok = (m.r32(s + 0x17C) == 250 and m.r32(P_ACC_G) == 250 and s32(m.r32(s + 0x180)) == -30
          and s32(m.r32(P_ACC_L)) == -30
          and rig.log == [("click",), ("inttext", 0x11110000, 250), ("click",), ("inttext", 0x22220000, -30)])
    if not ok:
        say("    实得：槽=%d/%d 全局=%d/%d 日志=%s" % (m.r32(s + 0x17C), s32(m.r32(s + 0x180)), m.r32(P_ACC_G), s32(m.r32(P_ACC_L)), rig.log))
    check(ok, "setter：amt≠0 ⇒ 点击音→槽累加→全局累加→整数写帧（黄金帧 +0x1a0／木材帧 +0x1a4）；amt=0 ⇒ 全不做")
    m.call(F_ACC_RESET)
    check(m.r32(P_ACC_G) == 0 and m.r32(P_ACC_L) == 0, "0x6f38f9b0：两累加域清零")
    m.w32(s + 0x168, 100)          # 小步（FUN_6f0576f0(1)==0）
    m.w32(s + 0x16C, 500)          # 大步（FUN_6f0576f0(1)!=0）
    bad = 0
    rows = []
    cases = [  # (kind, 加/减, 键态, 槽累加, 全局, 黄金原值)
        (0, 1, 0, 0, 0, 1000), (0, 1, 0, 0, 950, 1000), (0, 1, 1, 0, 0, 1000), (0, 1, 1, 0, 600, 1000),
        (0, 0, 0, 30, 30, 1000), (0, 0, 0, 250, 300, 1000), (1, 1, 0, 0, 0, 2000), (1, 0, 1, 700, 700, 2000)]
    for kind, plus, key, acc, gacc, raw in cases:
        m.w32(s + 0x17C, acc)
        m.w32(s + 0x180, acc)
        m.w32(P_ACC_G, gacc)
        m.w32(P_ACC_L, gacc)
        rig.setval(c, 0x50, raw)
        rig.setval(c, 0x60, raw)
        rig.key_state = key
        rig.log = []
        ret = m.call(F_CLAMP, args=(kind, plus), ecx=s)[0]
        want = m_clamp(acc, gacc, raw // 10, 500 if key else 100, plus)
        got = s32(m.r32(s + (0x17C if kind == 0 else 0x180))) - acc
        wlog = [("keystate", 1)] + ([("click",), ("inttext", 0x11110000 if kind == 0 else 0x22220000, acc + want)] if want else [])
        bad += (ret != 1 or got != want or s32(m.r32(P_ACC_G if kind == 0 else P_ACC_L)) != gacc + want or rig.log != wlog)
        rows.append((kind, plus, key, acc, gacc, got))
    m.w32(s + 0x17C, 7)
    m.w32(s + 0x180, 7)
    rig.key_state = 0
    rig.log = []
    ret = m.call(F_CLAMP, args=(2, 1), ecx=s)[0]
    bad += ret != 1 or rig.log != [("keystate", 1)] or m.r32(s + 0x17C) != 7
    rows.append((2, 1, 0, 7, 7, "ret 1 无动作"))
    if bad:
        say("    不符例见上列；末态日志=%s" % rig.log)
    check(bad == 0, "钳制臂 9 例：(kind, 加减, 键态, 槽累加, 全局) → 实际增量 amt；"
                    "amt≠0 ⇒ 经 setter（点击音＋整数写帧）、两累加域各加 amt；kind 2 ⇒ 返回 1 无动作：%s" % rows)
    m.w32(s + 0x168, 0)
    m.w32(s + 0x16C, 0)
    m.w32(s + 0x17C, 7)
    m.w32(s + 0x180, 7)
    m.w32(P_ACC_G, 7)
    m.w32(P_ACC_L, 7)
    rig.log = []
    ret = m.call(F_CLAMP, args=(0, 1), ecx=s)[0]
    ok = ret == 1 and rig.log == [("keystate", 1)] and m.r32(s + 0x17C) == 7 and m.r32(P_ACC_G) == 7
    if not ok:
        say("    实得：ret=%d 槽=%d 全局=%d 日志=%s" % (ret, m.r32(s + 0x17C), m.r32(P_ACC_G), rig.log))
    check(ok, "步长 0／0（地图 TradingIncSmall=TradingIncLarge=0）⇒ amt 0 ⇒ setter 即返（无点击音、累加不变）")
    m.w32(s + 0x168, 100)
    m.w32(s + 0x17C, 40)
    m.w32(s + 0x180, 40)
    m.w32(P_ACC_G, 40)
    m.w32(P_ACC_L, 40)
    rig.log = []
    m.call(0x6F38F820, ecx=s)
    texts = [x[1:] for x in rig.log if x[0] == "inttext"]
    ok = (m.r32(s + 0x17C) == 0 and m.r32(s + 0x180) == 0 and m.r32(P_ACC_G) == 0 and m.r32(P_ACC_L) == 0
          and texts == [(0x11110000, 0), (0x22220000, 0)])
    if not ok:
        say("    实得：帧文本日志=%s" % [(hex(x[0]), x[1]) for x in texts])
    check(ok, "复位 FUN_6f38f820：两 setter(−槽累加) ⇒ 槽与全局同归零、两帧文本置 0")


def sec_stations(rig):
    say("")
    say("§7 四读数站（FUN_6f3b0e00／6f3b1560／6f3b3960／6f3b4960）")
    c0, c1 = rig.container(), rig.container()
    rig.host([c0, c1], local=0)
    b = rig.bar(slot=1)
    m = rig.m
    fg, fl, fu, ff = m.r32(b + 0x124, 4)
    m.w32(P_UPKEEP_ROW, 1)
    m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
    m.w32(P_FOOD_SENT, 0xFFFFFFFF)
    m.w32(rig.registry + 4, 0, 0)
    rig.l10n = {"UPKEEP_NONE": "[none]", "UPKEEP_LOW": "[low]", "UPKEEP_HIGH": "[high]"}

    def four():
        m.call(F_ST_GOLD, ecx=b)
        m.call(F_ST_LUMB, ecx=b)
        m.call(F_ST_FOOD, ecx=b)
        m.call(F_ST_UPKEEP, ecx=b)
        return (rig.text(fg), rig.text(fl), rig.text(ff), rig.text(fu), rig.color(ff))

    rig.setval(c0, 0x50, 12345)
    rig.setval(c0, 0x60, 250)
    rig.setval(c0, 0x90, 30)
    rig.setval(c0, 0x80, 50)
    rig.setval(c0, 0xa0, 100)
    got = four()
    check(got == ("1234", "25", "30/50", "[none]", 0xFFFFFFFF) and m.r32(P_FOOD_SENT) == 100,
          "门=0：黄金 \"1234\"（raw 12345）、木材 \"25\"、食物 \"30/50\" 白（0xffffffff）、维护（占用 30 ⇒ 档 1）；全局上限取缺省行 1 = 100：%s" % (got,))
    rig.setval(c0, 0x90, 60)
    rig.setval(c0, 0xa0, 0)
    rig.setval(c0, 0x80, 0)
    got = four()
    check(got[2:5] == ("60", "[low]", 0xFFFFFFFF), "上限 0 ⇒ 食物文案 \"%%u\"（仅占用）、白色；占用 60 ⇒ 维护档 2：%s" % (got[2:5],))
    rig.setval(c0, 0x80, 50)
    rig.setval(c0, 0xa0, 100)
    got = four()
    check(got[2:5] == ("60/50", "[low]", 0xFFFF0000), "占用 60 > 上限 50 ⇒ \"60/50\" 红（0xffff0000）：%s" % (got[2:5],))
    rig.setval(c1, 0x50, 7000)
    rig.setval(c1, 0x60, 300)
    rig.setval(c1, 0x90, 5)
    rig.setval(c1, 0x80, 100)
    rig.setval(c1, 0xa0, 100)
    rig.setval(c0, 0xF0, 1)
    got = four()
    check(got == ("700", "30", "5/100", " ", 0xFFFFFFFF),
          "本机观察者门≠0 ⇒ 四站改读观察槽容器：\"700\"／\"30\"／\"5/100\"；维护文案走观察者路（空名 ⇒ 单空格）：%s" % (got,))
    rig.setval(c0, 0xF0, 0)
    covers = [rig.m.alloc(0x140) for _ in range(4)]
    m.w32(b + 0x134, *covers)
    m.w32(b + 0x158, 0)
    rig.log = []
    four()
    no_hover = [x for x in rig.log if x[0] == "tooltip"] == []
    m.w32(b + 0x158, 1)
    m.w32(b + 0x15C, covers[2])
    rig.log = []
    four()
    tips = [x for x in rig.log if x[0] == "tooltip"]
    if not (no_hover and tips == [("tooltip", b, covers[2])]):
        say("    实得：无悬停 tooltip 项=%s；悬停 tooltip 项=%s" % (no_hover, tips))
    check(no_hover and tips == [("tooltip", b, covers[2])],
          "悬停旗 +0x158=0 ⇒ 不建 tooltip；=1 且 +0x15c==维护盖 ⇒ 仅维护站重建 tooltip(资源条, 该盖)")
    m.w32(b + 0x158, 0)
    rig.l10n = {}


def sec_chain(rig):
    say("")
    say("§8 绑定→发射→分发→读数站全真字节链（广播体 FUN_6f3b2860／六绑定体／发射站 FUN_6f24a5d0／观察者原语）")
    c0, c1 = rig.container(), rig.container()
    rig.host([c0, c1], local=0)
    rig.listener = rig.m.alloc(0x10)
    rig.m.w32(rig.listener, 0, 5)
    b = rig.bar()
    h = rig.handler(b)
    rig.m.w32(b + 0x160, h)
    fg, fl, fu, ff = rig.m.r32(b + 0x124, 4)
    m = rig.m
    m.w32(P_UPKEEP_ROW, 1)
    m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
    m.w32(P_FOOD_SENT, 0xFFFFFFFF)
    m.w32(rig.registry + 4, 0, 0)
    rig.l10n = {"UPKEEP_NONE": "[none]", "UPKEEP_LOW": "[low]", "UPKEEP_HIGH": "[high]"}
    for c, g, l, u, s, r13, r14 in ((c0, 11110, 2220, 10, 20, 120, 0), (c1, 7000, 300, 60, 100, 60, 40)):
        rig.setval(c, 0x50, g)
        rig.setval(c, 0x60, l)
        rig.setval(c, 0x90, u)
        rig.setval(c, 0x80, s)
        rig.setval(c, 0xa0, s)
        rig.setval(c, 0x110, r13)
        rig.setval(c, 0x120, r14)
    m.call(F_BROADCAST, args=(1,), ecx=b)
    got = (m.r32(b + 0x150), rig.text(fg), rig.text(fl), rig.text(ff), rig.text(fu))
    check(got == (1, "1111", "222", "10/20", "[none]"), "广播体(资源条, 槽 1)：绑定槽 1 六键 → [条+0x150]=1 → 尾刷新四站读本机容器：%s" % (got,))
    table = m.r32(c1 + 8)
    buckets = m.r32(m.r32(table + 4), 4) if table else []
    check(bool(table) and m.r(table, 1) == b"\x00" and m.r(table + 1, 1)[0] == 4 and all(buckets),
          "观察者表惰建：容器+8 ⇒ 表{+0 旗, +1 桶数 4, +4 桶数组}，四桶皆非空")
    for ent, kind, key, unb in BIND_SEQ:
        slot_idx = {0x6F24BAF0: 0, 0x6F24BC80: 1, 0x6F24BBA0: 2, 0x6F24BD30: 3, 0x6F24B930: 4, 0x6F24BA10: 5}[ent]
        check(m.r32(c1 + 0x280 + 4 * slot_idx) == rig.listener,
              "绑定体 %08x：注册参数 %d、键 0x%05x；监听槽 +0x%03x ＝ 建立助手产物" % (ent, kind, key, 0x280 + 4 * slot_idx))
    for key in sorted(EMIT_KEY.values()):
        m.call(F_OBS_REG, args=(key, 0x5A5A, rig.probe_obs), ecx=c1)
    rig.setval(c1, 0x50, 4321)
    rig.setval(c1, 0x60, 987)
    rig.setval(c1, 0x90, 81)
    rig.setval(c1, 0x80, 100)
    rig.setval(c1, 0xa0, 100)
    # 本机非观察者 ⇒ 四站读本机容器 c0：逐 kind 先改 c0 四值并把四帧文本置哨兵，再在 c1 上发射，看哪些站被分发到
    kindrec = m.alloc(0x10)
    rows = []
    quads = ((5000, 100, 10, 20), (6000, 200, 20, 30), (7000, 300, 50, 50), (8000, 400, 51, 60),
             (9000, 500, 60, 70), (10000, 600, 70, 80), (11000, 700, 70, 80), (12000, 800, 80, 90))
    for kind, (g, l, u, s) in zip(range(8), quads):
        for off, v in ((0x50, g), (0x60, l), (0x90, u), (0x80, s), (0xa0, s)):
            rig.setval(c0, off, v)
        for f in (fg, fl, ff, fu):
            rig.set_text(f, "ZZZ")
        m.w32(kindrec, 0, 0, kind)
        rig.log = []
        ret = m.call(F_EMIT, args=(kindrec,), ecx=c1)[0]
        obs = [x[1:] for x in rig.log if x[0] == "obs"]
        rows.append((kind, ret, obs[0] if obs else None, rig.text(fg), rig.text(fl), rig.text(ff), rig.text(fu),
                     [x[0] for x in rig.log if x[0] in ("kind4", "kind7")]))
    got = [(r[0], s32(r[2][0]), r[2][2]) for r in rows if r[0] in EMIT_KEY]
    want = [(0, 0x5A5A, 432), (1, 0x5A5A, 98), (2, 0x5A5A, 60), (3, 0x5A5A, 40), (4, 0x5A5A, 81), (5, 0x5A5A, 100)]
    if not (all(r[1] == 1 for r in rows[:7]) and got == want):
        say("    实得：%s" % got)
    check(all(r[1] == 1 for r in rows[:7]) and got == want,
          "发射站 kind→键与事件值（探针观察者所见 evt+8＝其注册参数 0x5a5a、+0xc＝0、+0x10＝值）：%s" % got)
    texts = [(r[3], r[4], r[5], r[6]) for r in rows]
    want_texts = [("500", "ZZZ", "ZZZ", "ZZZ"), ("ZZZ", "20", "ZZZ", "ZZZ"), ("ZZZ", "ZZZ", "ZZZ", "[none]"),
                  ("ZZZ", "ZZZ", "ZZZ", "[low]"), ("ZZZ", "ZZZ", "60/70", "ZZZ"), ("ZZZ", "ZZZ", "70/80", "ZZZ"),
                  ("ZZZ", "ZZZ", "ZZZ", "ZZZ"), ("ZZZ", "ZZZ", "ZZZ", "ZZZ")]
    if texts != want_texts:
        say("    实得（黄金, 木材, 食物, 维护）：%s" % texts)
    check(texts == want_texts and rows[6][7] == ["kind4"] and rows[7][7] == ["kind7"],
          "分发到读数站（四帧文本按 kind；缺省行 1 阈值表 [50,80,…]）：kind0→仅黄金；kind1→仅木材；kind2／3→仅维护（占用 50 ⇒ 档 1、51 ⇒ 档 2）；kind4／5→仅食物；"
          "kind6（FUN_6f241d30 支）与 kind7（FUN_6f24a7c0 支）不触任何站；两者返回 1")
    rig.set_text(fg, "ZZZ")
    m.call(F_BROADCAST, args=(1,), ecx=b)             # 同槽（[条+0x150] 已为 1）
    early = rig.text(fg) == "ZZZ" and m.r32(b + 0x150) == 1
    m.call(F_BROADCAST, args=(0,), ecx=b)
    fresh = m.r32(b + 0x150) == 0 and rig.text(fg) == "1200"
    m.w32(kindrec, 0, 0, 0)
    rig.log = []
    m.call(F_EMIT, args=(kindrec,), ecx=c1)
    after = [x for x in rig.log if x[0] == "obs"]
    ok = early and fresh and after == [("obs", 0x5A5A, 0, 432)]
    if not ok:
        say("    实得：early=%s 槽=%d 文=%r 日志=%s" % (early, m.r32(b + 0x150), rig.text(fg), rig.log))
    check(ok, "同槽再广播 ⇒ 早返；改播槽 0 ⇒ 解绑槽 1（真字节 FUN_6f056e00）＋绑定槽 0＋刷新 \"1200\"；"
              "此后槽 1 发射仅探针可见（值 432＝raw 4321/10），处理器已摘")
    rig.l10n = {}


def sec_cover(rig):
    say("")
    say("§9 资源盖悬停（CResourceCover +0x5c／+0x60 → 处理器 → FUN_6f3a7400）")
    c0 = rig.container()
    rig.host([c0], local=0)
    b = rig.bar()
    h = rig.handler(b)
    m = rig.m
    m.w32(b + 0x160, h)
    cover = m.alloc(0x140)
    m.w32(cover, VT_COVER, 5)
    m.w32(cover + 0x70, 0)
    m.call(0x6F3B4720, args=(5, 6, h), ecx=cover)
    check(m.r32(cover + 0x128) == 5 and m.r32(cover + 0x12c) == 6 and m.r32(cover + 0x124) == h,
          "FUN_6f3b4720(盖, 5, 6, 处理器)＝三字段写：+0x128=5、+0x12c=6、+0x124=处理器")
    rig.pref = {0x2A: 1}
    m.w32(rig.cui + 0x1AC, 0)
    rig.log = []
    m.call(F_COVER_ENTER, ecx=cover)
    a = list(rig.log)
    m.w32(rig.cui + 0x1AC, rig.cui_flag_ptr)
    rig.log = []
    m.call(F_COVER_ENTER, ecx=cover)
    bb = list(rig.log)
    ok = a == [] and bb == [("tooltip", b, cover)]
    if not ok:
        say("    实得：%s／%s" % (a, bb))
    check(ok, "进入支：CGameUI+0x1ac 字段为 0 ⇒ 不投递；非 0 且偏好开 ⇒ 静态事件{+8=5,+0xc=盖} → 处理器 → FUN_6f3a7400 ⇒ tooltip(资源条, 盖)")
    rig.pref = {}
    rig.log = []
    m.call(F_COVER_ENTER, ecx=cover)
    m.call(F_COVER_LEAVE, ecx=cover)
    check(rig.log == [], "偏好 0x2a=0 ⇒ 进入／离开均止于偏好门（无 tooltip 调用）")
    rig.pref = {0x2A: 1}
    m.w32(b + 0x158, 0)
    rig.log = []
    m.call(F_COVER_ENTER, ecx=cover)
    enter = list(rig.log)
    m.w32(b + 0x158, 1)
    m.w32(b + 0x15C, cover)
    rig.log = []
    m.call(F_COVER_LEAVE, ecx=cover)
    leave = list(rig.log)
    ok = (enter == [("tooltip", b, cover)] and leave == [("vtcall", rig.tooltip)]
          and m.r32(b + 0x158) == 0 and m.r32(b + 0x15c) == 0 and m.r32(rig.tooltip + 0x90) == 0)
    if not ok:
        say("    实得：%s／%s" % (enter, leave))
    check(ok, "偏好开：离开支（不看该字段）⇒ 静态事件{+8=6} ⇒ tooltip 帧 +0x90=0、vt+0x64、资源条悬停旗 +0x158／+0x15c 清零")
    rig.setval(c0, 0xF0, 1)
    rig.log = []
    m.call(F_COVER_ENTER, ecx=cover)
    check([x for x in rig.log if x[0] == "tooltip"] == [] and rig.m.call(F_ISOBS)[0] == 1,
          "本机观察者门≠0 ⇒ FUN_6f3a7400 即返（无 tooltip）")
    rig.setval(c0, 0xF0, 0)


def sec_tick(rig):
    say("")
    say("§10 tick FUN_6f3a4980：首 tick 布防广播一次；此后 tick 不触文本帧（无逐帧累加驱动）")
    c0, c1 = rig.container(), rig.container()
    rig.host([c0, c1], local=0)
    rig.listener = rig.m.alloc(0x10)
    rig.m.w32(rig.listener, 0, 5)
    b = rig.bar()
    h = rig.handler(b)
    m = rig.m
    m.w32(b + 0x160, h)
    m.w32(P_UPKEEP_ROW, 1)
    m.w32(P_UPKEEP_SENT, 0xFFFFFFFF)
    m.w32(P_FOOD_SENT, 0xFFFFFFFF)
    m.w32(rig.registry + 4, 0, 0)
    rig.l10n = {"UPKEEP_NONE": "[none]", "UPKEEP_LOW": "[low]", "UPKEEP_HIGH": "[high]"}
    rig.setval(c0, 0x50, 5000)
    rig.setval(c0, 0x60, 100)
    rig.setval(c0, 0x90, 10)
    rig.setval(c0, 0x80, 100)
    rig.setval(c0, 0xa0, 100)
    fg = m.r32(b + 0x124)
    m.w32(b + 0x154, 0)
    rig.log = []
    m.call(F_TICK, args=(0,), ecx=b)
    first = (m.r32(b + 0x154), m.r32(b + 0x150), rig.text(fg), [x for x in rig.log if x[0] != "vtcall"])
    if first != (1, 0, "500", []):
        say("    实得首 tick：%s" % (first,))
    rig.set_text(fg, "ZZZ")
    rig.setval(c0, 0x50, 9000)
    for _ in range(5):
        m.call(F_TICK, args=(0,), ecx=b)
    again = (m.r32(b + 0x150), rig.text(fg))
    check(first == (1, 0, "500", []) and again == (0, "ZZZ"),
          "ctor 初值 +0x150=0xc ⇒ 首 tick：+0x154 0→1、广播本机槽（+0x150=0、黄金 \"500\"）；后 5 次 tick：不再广播、文本保持 \"ZZZ\"（值变 900 不自动反映）")
    m.w32(b + 0x144, 1)
    rig.log = []
    m.call(F_TICK, args=(0,), ecx=b)
    check([x[0] for x in rig.log] == ["fps", "mem"], "+0x144≠0 ⇒ 每 tick 追加 FPS／内存文本体（替身记录）")
    rig.l10n = {}


# ═══════════════════ 四态背板联动（§11–§14；地址＝Game.dll 首选基址） ═══════════════════
F_SETEN = 0x6F0A95F0          # 控制族槽 vt+0x10c（CTextFrame／CControl／CButtonFrame／CCheckBox／CSlider／CEditBox 共享）：实参≠0 置位 1、==0 清位 1
F_STATE_TEST = 0x6F0BE360     # [this+0x1d4] 状态位测试
F_CAP_TEST = 0x6F0BE380       # [this+0x1cc] 能力位测试
F_STATE_SET = 0x6F0BE2D0      # 置位：new=(old|粘滞[+0x1d8]|mask)，有变化 ⇒ 尾调 vt+0xf0(变化位)
F_STATE_CLR = 0x6F0BF2F0      # 清位：new=(~mask&old)|粘滞，有变化 ⇒ 尾调 vt+0xf0(变化位)
F_STATE_CHANGED = 0x6F0BEFD0  # 控制族槽 vt+0xf0
F_FOURSTATE = 0x6F0BF4F0      # CControl 槽 vt+0x108：四态背板切换体
P_HOVERED = 0x6FBB9D98        # FUN_6f0befd0 与 this 比较的全局
P_EVT_KEY = 0x6FB664C4        # FUN_6f0be4f0 写的事件键全局
EVT_MOUSE = 0x6FB664BC        # 鼠标事件对象
K_MOUSE_EVT = 0x40090068
F_ALLY_ARMS = 0x6F39ED80      # 联盟槽显隐臂（FUN_6f392290 尾调；分发表 case 体）
F_ALLY_SETEABLE = 0x6F392290  # 联盟槽 (槽帧, flag)：两文本帧 vt+0x10c(flag) → [this+0x174]=flag → FUN_6f39ed80
F_ALLY_REFRESH = 0x6F3A8FC0   # 联盟对话框刷新（12 槽循环＋结盟胜利旗＋两累加域清零）
F_TXT_REGEN = 0x6F0AA2D0      # CTextFrame 槽 vt+0x108：文字重排＋状态色；尾调 FUN_6f0bf4f0
A_TXT_COLOR_END = 0x6F0AA3C2  # FUN_6f0aa2d0 色选择段止（movss xmm0,[esi+0x114] 之前）
TIP_ON_G, TIP_ON_L, TIP_OFF_G, TIP_OFF_L = 0x6F98F06C, 0x6F98F07C, 0x6F98F08C, 0x6F98F0A4   # 键串 AllianceGold／AllianceLumber／…Disa…


def mkstub(rig, fn):
    """合成桩：映像外一字节 ret＋函数钩。"""
    st = rig.m.alloc(16)
    rig.m.w(st, b"\xc3")
    rig.m.add_func_hook(st, fn)
    return st


def logger(rig, tag, argc, eax=0):
    """记日志桩工厂：日志项 (tag, ecx, 实参…)；回传 (argc, eax)。"""
    def fn(mm, ab):
        rig.log.append(tuple([tag, mm.mu.reg_read(xr.UC_X86_REG_ECX)] + [mm.r32(ab + 4 * k) for k in range(argc)]))
        return argc, eax
    return fn


def sec_fourstate(rig):
    say("")
    say("§11 控件状态位写方与四态背板切换体（FUN_6f0a95f0→6f0be2d0／6f0bf2f0→6f0befd0→6f0be4f0→vt+0x108＝FUN_6f0bf4f0）")
    m = rig.m
    vt_bd = m.alloc(0x100)
    m.w32(vt_bd, mkstub(rig, logger(rig, "destroy", 0)))
    m.w32(vt_bd + 0xD0, mkstub(rig, logger(rig, "hide", 0)), mkstub(rig, logger(rig, "show", 0)),
          mkstub(rig, logger(rig, "release", 1)))
    hl, ps = m.alloc(0x40), m.alloc(0x40)
    m.w32(hl, vt_bd, 5)
    m.w32(ps, vt_bd, 5)

    def get104(mm, ab):
        idx = mm.r32(ab)
        rig.log.append(("get104", mm.mu.reg_read(xr.UC_X86_REG_ECX), idx))
        return 1, ps if idx == 1 else hl

    def cca0(mm, ab):
        rig.log.append(("cca0", mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)))
        return 3, 0

    def obsq(mm, ab):
        rig.log.append(("obsq", mm.r32(ab)))
        return 1, rig.obs_q

    def prebuild(mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        rig.log.append(("prebuild", ecx, mm.r32(ab), mm.r32(ab + 4)))
        mm.w32(ecx + 0x1BC, rig.lazy)
        return 2, 0
    vt_ctl = m.alloc(0x120)
    m.w32(vt_ctl + 0x10, mkstub(rig, logger(rig, "evt", 1)))
    m.w32(vt_ctl + 0xF0, F_STATE_CHANGED)
    m.w32(vt_ctl + 0x104, mkstub(rig, get104))
    m.w32(vt_ctl + 0x108, F_FOURSTATE)
    for addr, fn in ((0x6F09CCA0, cca0), (0x6F0566D0, obsq), (0x6F0BE5A0, prebuild)):
        m.add_func_hook(addr, fn)
    c = m.alloc(0x240)
    m.w32(c, vt_ctl)
    rig.obs_q = 1
    rig.lazy = 0
    chain = [("obsq", K_MOUSE_EVT), ("evt", c, EVT_MOUSE)]
    m.w32(c + 0x1CC, 0)            # 能力位 0 ⇒ FUN_6f0bf4f0 不动作
    m.w32(c + 0x1D4, 0)
    m.w32(c + 0x1D8, 0x100)        # 粘滞位 0x100
    m.w32(P_HOVERED, 0)
    m.w32(P_EVT_KEY, 0)
    rig.log = []
    m.call(F_STATE_SET, args=(1,), ecx=c)
    m.call(F_STATE_SET, args=(1,), ecx=c)
    m.call(F_STATE_CLR, args=(1,), ecx=c)
    m.call(F_STATE_CLR, args=(0x100,), ecx=c)       # 粘滞位不可清
    t1 = (m.call(F_STATE_TEST, args=(1,), ecx=c)[0], m.call(F_STATE_TEST, args=(0x100,), ecx=c)[0],
          m.call(F_CAP_TEST, args=(0x20,), ecx=c)[0])
    ok = (m.r32(c + 0x1D4) == 0x100 and rig.log == chain + chain and m.r32(P_EVT_KEY) == K_MOUSE_EVT and t1 == (0, 1, 0))
    if not ok:
        say("    实得：state=%#x 日志=%s 测试=%s" % (m.r32(c + 0x1D4), rig.log, t1))
    check(ok, "置位体／清位体：state=[+0x1d4]，new=(old|粘滞[+0x1d8]|mask)／(~mask&old)|粘滞；仅变化时尾调 vt+0xf0(变化位)；"
              "FUN_6f0befd0 ⇒ FUN_6f0be4f0 ⇒ 观察者查询 0x40090068 ⇒ [0x6fb664c4]=0x40090068 ⇒ vt+0x10(0x6fb664bc) ⇒ vt+0x108；"
              "重复置／清与清粘滞位 ⇒ 无动作")
    rig.log = []
    m.call(F_SETEN, args=(7,), ecx=c)
    s1 = m.r32(c + 0x1D4)
    m.call(F_SETEN, args=(0,), ecx=c)
    ok = s1 == 0x101 and m.r32(c + 0x1D4) == 0x100 and rig.log == chain * 2
    if not ok:
        say("    实得：置后 state=%#x 清后=%#x 日志=%s" % (s1, m.r32(c + 0x1D4), rig.log))
    check(ok, "槽 vt+0x10c＝FUN_6f0a95f0：实参≠0 ⇒ 置位 1（state 0x100→0x101）；实参 0 ⇒ 清位 1（→0x100）；各经一次变化链")
    m.w32(P_HOVERED, c)
    rig.log = []
    m.call(F_STATE_CHANGED, args=(1,), ecx=c)
    ok = rig.log[:1] == [("cca0", c, 0, 0, 0)] and rig.log[1:3] == chain
    if not ok:
        say("    实得：%s" % rig.log)
    check(ok, "FUN_6f0befd0：变化位含 1 ∧ [0x6fbb9d98]==this ∧ 非 enabled 位 ⇒ 先 FUN_6f09cca0(this,0,0,0)")
    m.w32(P_HOVERED, 0)
    rig.obs_q = 0
    m.w32(P_EVT_KEY, 0x1234)
    rig.log = []
    m.call(F_STATE_CHANGED, args=(2,), ecx=c)
    ok = rig.log == chain and m.r32(P_EVT_KEY) == 0x1234
    rig.obs_q = 1
    check(ok, "观察者查询回 0 ⇒ [0x6fb664c4] 保持原值（回 1 ⇒ 写 0x40090068）；变化位不含 1 ⇒ 不调 FUN_6f09cca0")
    b = []
    for _ in range(4):
        f = m.alloc(0x40)
        m.w32(f, vt_bd, 2)        # 引用计数 2
        b.append(f)
    rig.lazy = b[0]
    m.w32(c + 0x1BC, *b)          # 四态背板槽 +0x1bc／+0x1c0／+0x1c4／+0x1c8
    m.w32(c + 0x1CC, 0x20)        # 仅四态能力位
    m.w32(c + 0x1D4, 0x101)
    m.w32(c + 0x1B8, b[0])
    rig.log = []
    steps = []
    for fn, arg in ((F_SETEN, 0), (F_STATE_SET, 4), (F_SETEN, 1), (F_STATE_CLR, 4)):
        n = len(rig.log)
        m.call(fn, args=(arg,), ecx=c)
        steps.append((rig.log[n + 2:], m.r32(c + 0x1B8)))
    refs = [m.r32(f + 4) for f in b]
    n = len(rig.log)
    m.call(F_SETEN, args=(1,), ecx=c)
    ok = (all(s[0] == [("hide", b[i]), ("show", b[j])] and s[1] == b[j] for s, (i, j) in zip(steps, ((0, 2), (2, 3), (3, 1), (1, 0))))
          and refs == [2, 2, 2, 2] and len(rig.log) == n)
    if not ok:
        say("    实得：%s refs=%s" % (steps, refs))
    check(ok, "FUN_6f0bf4f0（能力位 0x20）：选板＝enabled(位1)∧¬pushed(位4)⇒[+0x1bc]／enabled∧pushed⇒[+0x1c0]／¬enabled∧¬pushed⇒[+0x1c4]／"
              "¬enabled∧pushed⇒[+0x1c8]；与当前 [+0x1b8] 不同 ⇒ 隐旧(vt+0xd0)／显新(vt+0xd4)／引用计数一加一减／写 [+0x1b8]；相同 ⇒ 不动")
    m.w32(c + 0x1BC, 0)          # 首槽空 ⇒ 惰性预建
    rig.log = []
    m.call(F_STATE_SET, args=(4,), ecx=c)
    ok = rig.log[2:5] == [("prebuild", c, 1, 0), ("hide", b[0]), ("show", b[1])] and m.r32(c + 0x1BC) == b[0]
    if not ok:
        say("    实得：%s" % rig.log)
    check(ok, "[+0x1bc]==0 ⇒ 先 FUN_6f0be5a0(this, 1, 0)（替身回填首槽）再选板")
    m.w32(c + 0x1BC, 0, 0, 0, 0)  # 四槽清空（无能力位 0x20 时每次变化都走释放支）
    m.w32(c + 0x1CC, 0x10)        # 仅高亮能力位
    m.w32(c + 0x1D4, 0x105)
    rig.log = []
    m.call(F_STATE_SET, args=(2,), ecx=c)
    r1 = list(rig.log[2:])
    m.call(F_STATE_CLR, args=(2,), ecx=c)
    r2 = list(rig.log[4 + len(r1):])
    m.w32(c + 0x1CC, 0x40)        # 仅按下能力位
    rig.log = []
    m.call(F_STATE_SET, args=(0x10,), ecx=c)
    r3 = list(rig.log[2:])
    m.call(F_STATE_CLR, args=(1,), ecx=c)
    r4 = list(rig.log[4 + len(r3):])
    ok = (r1 == [("get104", c, 0), ("show", hl)] and r2 == [("get104", c, 0), ("hide", hl)]
          and r3 == [("get104", c, 1), ("show", ps)] and r4 == [("get104", c, 1), ("hide", ps)])
    if not ok:
        say("    实得：%s／%s／%s／%s" % (r1, r2, r3, r4))
    check(ok, "能力位 0x10：子帧 vt+0x104(this,0) 随 state 位 2 显／隐；能力位 0x40：子帧 vt+0x104(this,1) 当 enabled(位1)∧位 0x10 显，否则隐")
    m.w32(c + 0x1BC, *b)
    for f in b:
        m.w32(f + 4, 1)
    m.w32(c + 0x1CC, 0)          # 无四态能力位而四槽有背板
    rig.log = []
    m.call(F_STATE_SET, args=(8,), ecx=c)
    ok = (rig.log[2:] == [x for f in b for x in (("release", f, 1), ("destroy", f))] and m.r32(c + 0x1BC, 4) == [0, 0, 0, 0]
          and all(m.r32(f + 4) == 0 for f in b))
    if not ok:
        say("    实得：%s" % rig.log)
    check(ok, "无能力位 0x20：四槽背板逐个 vt+0xd8(1)＋引用计数减（归零 ⇒ 析构 vt+0）＋槽清零")


def sec_textcolor(rig):
    say("")
    say("§12 文本帧状态色（CTextFrame 槽 vt+0x108＝FUN_6f0aa2d0 前段：执行至 0x6f0aa3c2 止，取 [ebp-4] 色值）")
    m = rig.m
    rect = m.alloc(0x40)
    m.w32(rect + 0x10, mkstub(rig, lambda mm, ab: (0, 1)))        # [this+0xb4]→+0x10 函数指针（矩形求值，回非 0）
    deff = m.alloc(0x80)
    c = m.alloc(0x300)
    m.w32(c + 0xB4, rect)
    m.w32(c + 0x1EC, rig._str("x"))         # 文本在场
    m.w32(c + 0x1F0, deff)
    m.w32(c + 0x1F4, 0x80FF8040, 0x8040FFFF, 0x80FF00FF)   # +0x1f4／+0x1f8／+0x1fc 三色
    rig.slice = {}

    def on_entry(mm):
        if rig.slice:
            rig.slice["esp0"] = mm.mu.reg_read(xr.UC_X86_REG_ESP)

    def on_stop(mm):
        if rig.slice:
            rig.slice["color"] = mm.r32(mm.mu.reg_read(xr.UC_X86_REG_EBP) - 4)
            mm.mu.reg_write(xr.UC_X86_REG_ESP, rig.slice["esp0"] + 4)
            mm.mu.reg_write(xr.UC_X86_REG_EIP, uc.MAGIC)
    if F_TXT_REGEN not in m.site_hooks:
        m.add_site_hook(F_TXT_REGEN, on_entry)
        m.add_site_hook(A_TXT_COLOR_END, on_stop)

    def run(state, defflags, caps):
        m.w32(c + 0x1D4, state)
        m.w32(c + 0x1CC, caps)
        m.w32(deff, defflags)
        rig.slice = {"color": None}
        m.call(F_TXT_REGEN, ecx=c)
        col = rig.slice["color"]
        rig.slice = {}
        return col

    def gray(x):
        b0, b1, b2, b3 = x & 0xFF, (x >> 8) & 0xFF, (x >> 16) & 0xFF, x >> 24
        luma = (((b1 * 0x97) >> 8) + ((b2 * 0x4D) >> 8) + ((b0 * 0x1C) >> 8)) & 0xFF
        return b3 << 24 | luma << 16 | luma << 8 | luma
    rows = [(0x100, 0, 0, gray(0x80FF8040)), (0x100, 0x80, 0, 0x80FF00FF), (0x101, 0, 0, 0x80FF8040),
            (0x101, 0x200, 0, 0x80FF8040), (0x111, 0x200, 0, 0x8040FFFF), (0x103, 0, 1, 0x8040FFFF),
            (0x101, 0, 1, 0x80FF8040), (0x103, 0, 0, 0x80FF8040)]
    got = [run(*r[:3]) for r in rows]
    ok = got == [r[3] for r in rows]
    if not ok:
        say("    实得：%s" % [hex(x) for x in got])
    check(ok, "色选择（[ebp-4]）：非 enabled(位1 清) ⇒ 定义标志[[+0x1f0]]&0x80 置 ? [+0x1fc]，否则 FUN_6f0a9700([+0x1f4] 取灰度)；"
              "enabled ⇒ (定义标志&0x200 ∧ 位 0x10) ∨ (能力位 1 ∧ 位 2) ? [+0x1f8]，否则 [+0x1f4]；"
              "灰度＝((字节1×0x97)>>8)+((字节2×0x4d)>>8)+((字节0×0x1c)>>8) 三字节同值、字节 3 原样".replace("?", "则取"))


def sec_alliance(rig):
    say("")
    say("§13 联盟槽显隐臂 FUN_6f39ed80／FUN_6f392290：黄金／木材文本帧 vt+0x10c 写方与累加域复位")
    m = rig.m
    vt_en = m.alloc(0x120)
    m.w32(vt_en + 0xF0, mkstub(rig, logger(rig, "changed", 1)))
    m.w32(vt_en + 0x10C, mkstub(rig, logger(rig, "enable", 1)))
    vt_tip = m.alloc(0x120)
    m.w32(vt_tip + 0x10C, mkstub(rig, logger(rig, "enable", 1)))

    def cf(vt):
        f = m.alloc(0x300)
        m.w32(f, vt, 7)
        return f
    units, gold, av = cf(vt_en), cf(vt_en), cf(vt_en)
    gb, lb, gt, lt = cf(vt_tip), cf(vt_tip), cf(vt_tip), cf(vt_tip)
    slot = m.alloc(0x300)
    m.w32(slot + 0x18C, units, gold, av, gb, lb, gt, lt)     # +0x18c Units／+0x190 Gold／+0x194／+0x198／+0x19c／+0x1a0／+0x1a4
    rig.host([rig.container()], local=0)
    flagobj = m.alloc(0x40)
    m.w32(m.r32(P_HOST) + 0x30, flagobj)
    m.add_func_hook(0x6F324AD0, lambda mm, ab: (4, mm.mu.reg_read(xr.UC_X86_REG_ECX)))   # 键串查表替身：回传键指针（ecx）
    m.add_func_hook(0x6F0A62A0, logger(rig, "tip", 1))
    m.add_func_hook(0x6F0AC320, logger(rig, "refresh", 0))

    def run(flags, u, g, av_state, acc=(0, 0), call=None):
        for f, st in ((units, 0x20 if u else 0), (gold, 0x20 if g else 0), (av, av_state)):
            m.w32(f + 0x1D4, st)
        m.w32(flagobj + 0x38, flags)
        m.w32(slot + 0x17C, acc[0], acc[1])
        m.w32(P_ACC_G, acc[0])
        m.w32(P_ACC_L, acc[1])
        rig.log = []
        if call:
            m.call(call[0], args=(call[1],), ecx=slot)
        else:
            m.call(F_ALLY_ARMS, ecx=slot)
        return list(rig.log)
    on = [("tip", gb, TIP_ON_G), ("tip", lb, TIP_ON_L), ("enable", gt, 1), ("enable", lt, 1)]
    off = [("tip", gb, TIP_OFF_G), ("tip", lb, TIP_OFF_L), ("enable", gt, 0), ("enable", lt, 0)]
    reset = [("click",), ("inttext", gt, 0), ("click",), ("inttext", lt, 0)]
    r1 = run(0, True, True, 0x101)
    r2 = run(0, True, False, 0x20)
    r3 = run(0, False, True, 0, (250, -30))
    acc3 = (m.r32(slot + 0x17C, 2), m.r32(P_ACC_G), s32(m.r32(P_ACC_L)))
    r4 = run(0x200, False, False, 0x20, (250, -30))
    r5 = run(0x100, True, True, 0x101, (250, -30))
    r6 = run(0x100, True, True, 0x101, call=(F_ALLY_SETEABLE, 1))
    r7 = run(0x200, True, False, 0x101)
    want = [[("enable", av, 1)] + on,
            [("changed", av, 0x20), ("refresh", av), ("enable", av, 0)] + on,
            [("enable", av, 0)] + on,                                   # 开臂 ⇒ 累加不动
            [("changed", av, 0x20), ("refresh", av), ("enable", av, 0)] + reset + off,
            [("enable", av, 1)] + reset + off,
            [("enable", gt, 1), ("enable", lt, 1)] + [("enable", av, 1)] + off,        # 累加已 0 ⇒ setter 即返
            [("enable", av, 0)] + on]                                   # 位 0x200 置 ∧ Units 勾 ⇒ 开臂
    got = [r1, r2, r3, r4, r5, r6, r7]
    ok = got == want and acc3 == ([250, 0xFFFFFFE2], 250, -30) and m.r32(slot + 0x174) == 1
    if not ok:
        for k, (g_, w) in enumerate(zip(got, want)):
            if g_ != w:
                say("    例 %d 实得：%s" % (k + 1, g_))
        say("    例 3 后累加＝%s" % (acc3,))
    check(ok, "臂＝(宿主[+0x30]→[+0x38] 位 0x100 未置) ∧ (位 0x200 未置 ∨ UnitsCheckBox[+0x18c] 位 0x20) ⇒ 开臂："
              "两背板帧 [+0x198]／[+0x19c] 提示串 AllianceGold／AllianceLumber、两文本帧 [+0x1a0]／[+0x1a4] vt+0x10c(1)、[+0x174]=1、累加不动；"
              "否则闭臂：FUN_6f38f820(两 setter(−累加))＋提示串 AllianceGoldDisa…／AllianceLumberDisa…＋vt+0x10c(0)、[+0x174]=0；"
              "[+0x18c]∧[+0x190] 皆勾 ⇒ [+0x194] vt+0x10c(1)，否则（其位 0x20 置则先清位＋FUN_6f0ac320）vt+0x10c(0)")
    check(m.r32(slot + 0x174) == 1, "FUN_6f392290(槽帧, 1)（例 6）：先写两文本帧 vt+0x10c(1) 与 [+0x174]=1，再尾调 FUN_6f39ed80 按臂改写（该例闭臂 ⇒ 改 0）")


def sec_refresh(rig):
    say("")
    say("§14 联盟对话框刷新 FUN_6f3a8fc0：12 槽循环（槽帧数组 [+0x16c]）＋结盟胜利旗＋两累加域清零")
    m = rig.m
    vt_fr = m.alloc(0x120)
    m.w32(vt_fr + 0xD0, mkstub(rig, logger(rig, "hide", 0)), mkstub(rig, logger(rig, "show", 0)))
    fr = []
    for _ in range(12):
        f = m.alloc(0x100)
        m.w32(f, vt_fr, 7)
        fr.append(f)
    vt_cb = m.alloc(0x120)
    m.w32(vt_cb + 0xF0, mkstub(rig, logger(rig, "changed", 1)))
    m.w32(vt_cb + 0x10C, mkstub(rig, logger(rig, "enable", 1)))
    cb = m.alloc(0x300)
    m.w32(cb, vt_cb, 7)
    slot = m.alloc(0x300)
    m.w32(slot + 0x16C, *fr)
    m.w32(slot + 0x19C, cb)
    conts = [rig.container() for _ in range(12)]
    host = rig.host(conts, local=0)
    m.w32(host + 0x58 + 8, 0)                       # 槽 2 空容器
    for k, c in enumerate(conts):
        if k not in (2, 5, 6, 7, 8, 9, 10, 11):     # 槽 5..11：[+0x270]==0 ⇒ 跳过
            m.w32(c + 0x270, 5)
            m.w(c + 0x30, bytes([k]))               # [容器+0x30] 字节
    rig.setval(conts[3], 0xF0, 1)                   # 槽 3：观察者 ⇒ 跳过
    valobj = m.alloc(0x80)
    m.w32(valobj + 0xC, TAG)
    obj = m.alloc(0x80)
    m.w32(obj + 0x38 + 8, valobj, TAG)              # [容器+0x38]→对象+0x38 格
    m.w32(conts[0] + 0x38, obj)
    rig.setval(conts[0], 0xC0, 1)                   # 本机 PLAYER_STATE_ALLIED_VICTORY(8) 格
    flagobj = m.alloc(0x40)
    m.w32(host + 0x30, flagobj)
    m.add_func_hook(0x6F3B2950, logger(rig, "f6f3b2950", 1))
    m.add_func_hook(0x6F391FB0, logger(rig, "f6f391fb0", 1))
    m.add_func_hook(F_ALLY_SETEABLE, logger(rig, "setable", 1))

    def run(flags, mask, cb_state, allied):
        m.w32(flagobj + 0x38, flags)
        m.w32(valobj + 0x78, mask)
        m.w32(cb + 0x1D4, cb_state)
        rig.setval(conts[0], 0xC0, allied)
        m.w32(P_ACC_G, 77)
        m.w32(P_ACC_L, 88)
        rig.log = []
        m.call(F_ALLY_REFRESH, ecx=slot)
        return list(rig.log)
    hides = [("hide", f) for f in fr[2:]]

    def body(flag1, flag4, clamp=True):
        out = []
        for f, race, flag in ((fr[0], 1, flag1), (fr[1], 4, flag4)):
            out.append(("f6f3b2950", f, race))
            if clamp:
                out.append(("f6f391fb0", f, 0))
            out += [("setable", f, flag), ("show", f)]
        return out + hides
    r1 = run(0, 0xF, 0, 1)
    r2 = run(0x200, 0x10, 0x20, 1)
    r3 = run(0x500, 0xF, 0x20, 0)
    g = (m.r32(P_ACC_G), m.r32(P_ACC_L))
    want = [body(1, 1, False) + [("changed", cb, 0x20), ("refresh", cb), ("enable", cb, 1)],
            body(0, 1, False) + [("enable", cb, 1)],
            body(0, 0) + [("changed", cb, 0x20), ("refresh", cb), ("enable", cb, 0)]]
    ok = [r1, r2, r3] == want and g == (0, 0)
    if not ok:
        for k, (got_, w) in enumerate(zip((r1, r2, r3), want)):
            if got_ != w:
                say("    例 %d 实得：%s" % (k + 1, got_))
    check(ok, "逐槽：容器空／[+0x270]==0／观察者格≠0／本机槽 ⇒ 跳过；否则 FUN_6f3b2950(槽帧, [容器+0x30])；"
              "位 0x400 置 ⇒ FUN_6f391fb0(槽帧, 0)；flag＝位 0x100 未置 ? (位 0x200 未置 ? 1 : ([本机容器+0x38]→对象+0x38 格 >> 字节) & 1) : 0 "
              "⇒ FUN_6f392290(槽帧, flag)；槽帧 vt+0xd4；余下槽帧 vt+0xd0".replace("?", "则"))
    check(r1[-3:] == [("changed", cb, 0x20), ("refresh", cb), ("enable", cb, 1)] and r2[-1] == ("enable", cb, 1)
          and r3[-3:] == [("changed", cb, 0x20), ("refresh", cb), ("enable", cb, 0)],
          "尾段：本机 ALLIED_VICTORY 格≠0 ⇒ 旗帧 [+0x19c] 位 0x20 未置则置位；=0 ⇒ 已置则清位；均调 FUN_6f0ac320；"
          "旗帧 vt+0x10c(位 0x400 未置 ? 1 : 0)；末调 0x6f38f9b0 ⇒ 两累加域清零".replace("?", "则"))


def main():
    check(sha(GAME) == SHA_GAME, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    sec_reads(rig)
    sec_foodcap(rig)
    sec_upkeep_table(rig)
    sec_tier(rig)
    sec_fmt(rig)
    sec_setters(rig)
    sec_stations(rig)
    sec_chain(rig)
    sec_cover(rig)
    sec_tick(rig)
    sec_fourstate(rig)
    sec_textcolor(rig)
    sec_alliance(rig)
    sec_refresh(rig)
    say("")
    say("合计：PASS %d／FAIL %d" % (COUNT[0], COUNT[1]))
    text = "\n".join(OUT) + "\n"
    mode = [a for a in sys.argv[1:] if a in ("--write", "--check")]
    if mode and mode[0] == "--write":
        if COUNT[1]:
            print(text, end="")
            raise SystemExit("断言不过，不写摘要（FAIL=%d）" % COUNT[1])
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("已写出 %s（%d 字节，sha256 %s）" % (SUMMARY, len(text.encode("utf-8")), hashlib.sha256(text.encode("utf-8")).hexdigest()))
        return 0
    if mode and mode[0] == "--check":
        with open(SUMMARY, "rb") as f:
            want = f.read()
        if want != text.encode("utf-8"):
            raise SystemExit("--check 不一致：在档摘要与本次输出不同")
        print("--check 一致（%d 字节，sha256 %s）" % (len(want), hashlib.sha256(want).hexdigest()))
        return 0
    print(text, end="")
    return 0 if COUNT[1] == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
