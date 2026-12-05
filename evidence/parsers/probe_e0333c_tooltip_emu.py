#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333c_tooltip_emu.py — E-0333 增补（HUD-EV2 Q-C）tooltip 构建体／维护文案真键名／玩家名惰建 真字节执行对拍探针 v1（2026-12-05 HUD-EV2 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。
通道：uc_emu32（unicorn x86-32）执行 Game.dll 真实字节。被测体（全部真字节）：
  tooltip 构建体 FUN_6f3ac2c0（四盖分派 +0x134/+0x138/+0x13c/+0x140；黄金／木材 /10；维护＝FUN_6f3beb90→FUN_6f3bec10→
  "COLON_GOLD_INCOME_RATE|COLON_LUMBER_INCOME_RATE %s %d%%"→RESOURCE_UBERTIP_UPKEEP＋INFO/WOOD 逐档环；
  食物＝COLON_FOOD "%s %s%d/%d%s"｜CFFFF0000/|R；尾段＝FUN_6f3b3f40(行1,行2,行3,0,0,0,0)＋[tip+0x90]=1＋vt+0x68＋
  [bar+0x158]=1／[bar+0x15c]=盖）、维护文案 FUN_6f3bec10（真键名 UPKEEP_NONE／UPKEEP_LOW／UPKEEP_HIGH／
  sprintf("UPKEEP_HIGH%d",档−2) 构造与 UPKEEP_HIGH+" %d" 回退；观察者路＝FUN_6f24a890→FUN_6f2a2540）、
  本地化查表原语 FUN_6f090b00（A/B 两表回退真字节；两表实体为替身登记）、玩家名惰建 FUN_6f24a890
  （l10n 'PLAYER'＋sprintf(" %d",槽+1)→SStrCat→名字域写）、税率读原语 FUN_6f02a9e0／6f02aaf0（缓存命中支）、
  软浮点乘 FUN_6f0527e0、浮点→整 FUN_6f052f30、维护档位 FUN_6f3beb90、食物上限 FUN_6f247ce0／FUN_6f029ec0（缓存支）、
  格读取 FUN_6f039860／FUN_6f1c3360／FUN_6f1c3330／FUN_6f247d20、观察者门 FUN_6f350ac0。
替身面（头注如实列出，皆非被测算式）：CAgentPtr 句柄解析 FUN_6f037350（同 E-0333 口径）、CGameUI 取用 FUN_6f34f3a0、
  tooltip 帧取用 FUN_6f34f8b0、本地化哈希查体 FUN_6f06b030（合成条目登记：键→值，两表分域）、tooltip 行装填 FUN_6f3b3f40、
  名字域取／写 FUN_6f0516f0／6f051310、名字截断体 FUN_6f2a2540（argc=4：记 (ecx 名, edx, f1, f0, buf, size) 并写名字前 size−1 字节）、
  维护帧虚槽 vt+0x18（替身字节 fstp st0；fld1；ret＝恒回 1.0f）、tooltip 帧虚槽 vt+0x68／vt+0x74（记日志）；
  Storm 导入 #501/#503/#506/#507/#578、MSVCR120!memcpy／memset、引擎分配 #401/#403。
合成内存：宿主 [0x6fbe4238]（+0x28 本机槽 u16、+0x58 槽记录数组）、玩家容器（真虚表 0x6f9716f4；格 +0x40..+0x120、
  OBSERVER 格内嵌于资源条 +0xf0）、CResourceBar（真虚表 0x6f993e54；+0x124..+0x130 四文本帧、+0x134..+0x140 四盖、
  +0x150 观察槽、+0x158/+0x15c 悬停旗）、四盖（真虚表 0x6f993dc8）、tooltip 帧（合成虚表；+0x8c/+0x90 两槽供维护帧复用）、
  维护文本帧（合成；+0x8c 名指针、+0x90 浮点）、本地化值（语料原文 UTF-8 字节：UI\\FrameDef\\GlobalStrings.fdf／
  InfoPanelStrings.fdf（War3Patch.mpq 生效档）的 UPKEEP_*／RESOURCE_UBERTIP_*／COLON_*／PLAYER 行原文）。
对拍：每例带独立 Python 模型，逐字节比对（行文本、printf/strcat 调用序、键名串、最终字段）。确定性：无时间戳；
连续两次运行输出同 sha256。断言不过不写摘要。
用法：python -I probe_e0333c_tooltip_emu.py [--write | --check]
"""
import hashlib
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333c-tooltip-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
unicorn = uc.unicorn  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

F_TOOLTIP = 0x6F3AC2C0
F_UPKEEP_FMT = 0x6F3BEC10
F_TIER = 0x6F3BEB90
F_L10N = 0x6F090B00
F_NAME = 0x6F24A890
F_RATE_G = 0x6F02A9E0
F_RATE_L = 0x6F02AAF0
F_MUL = 0x6F0527E0
F_F2I = 0x6F052F30
F_CELL = 0x6F1C3360
F_SLOT = 0x6F1C3330
F_FOODCAP = 0x6F247CE0
F_FOODUSED = 0x6F247D20
F_FOODCEIL = 0x6F029EC0
F_ISOBS = 0x6F350AC0
F_RESOLVE = 0x6F037350
F_CGAMEUI_GET = 0x6F34F3A0
F_TIP_GET = 0x6F34F8B0
F_LINESET = 0x6F3B3F40
F_L10N_HASH = 0x6F06B030
F_NAME_GET = 0x6F0516F0
F_NAME_SET = 0x6F051310

VT_PLAYER = 0x6F9716F4
VT_BAR = 0x6F993E54
VT_COVER = 0x6F993DC8
P_HOST = 0x6FBE4238
P_MAP_A, P_MAP_B = 0x6FBB9CD4, 0x6FBB9CAC
P_ROW = 0x6FB592F0
P_TAX_G, P_TAX_L = 0x6FBB8138, 0x6FBB8160
P_F2I_K = 0x6FBB8248
P_FOOD_SENT = 0x6FB5930C
P_UPKEEP_T = 0x6FB59310

# 语料原文（probe_e0333c_tooltip_static.py §6 逐字节钉；UTF-8）
L10N_GLOBAL = {
    "UPKEEP_NONE": "|Cff00ff00无维修费用",
    "UPKEEP_LOW": "|Cffffff00低维修费用",
    "UPKEEP_HIGH": "|Cffff0000高维修费用",
    "RESOURCE_UBERTIP_GOLD": "黄金是从金矿中采集到的。",
    "RESOURCE_UBERTIP_LUMBER": "木材是砍伐树木得到的。",
    "RESOURCE_UBERTIP_UPKEEP": "维修费用的高低取决于你目前部队所耗损的食物量。",
    "RESOURCE_UBERTIP_SUPPLY": "你目前使用的食物数量超过你所能携带的数值。",
    "PLAYER": "玩家",
    "COLON_LUMBER": "木材：",
    "COLON_LUMBER_INCOME_RATE": "木材采集率：",
}
L10N_INFO = {
    "COLON_GOLD": "黄金：",
    "COLON_FOOD": "食物：",
    "COLON_GOLD_INCOME_RATE": "黄金收入速率：",
}
L10N = dict(L10N_GLOBAL, **L10N_INFO)
L10N["RESOURCE_UBERTIP_UPKEEP_INFO"] = "|N%d-%d食物：%s|R (%d%%收入)"
L10N["RESOURCE_UBERTIP_UPKEEP_INFO_WOOD"] = "|N%d-%d 食物：%s|R (%d%% G，%d%% L)"

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    if not ok:
        import sys as _s
        _s.stderr.write("FAILNOW: " + what + "\n")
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


def u(v):
    return cstr_bytes(v).decode("utf-8")


def cstr_bytes(v):
    return v if isinstance(v, bytes) else str(v).encode("utf-8")


class Rig:
    """合成对象与替身登记；run() 间复位运行期状态。"""

    def __init__(self, dll):
        self.m = uc.Machine(dll)
        m = self.m
        self.printf_log = []
        self.strcat_log = []
        self.lines_log = []
        self.vt_log = []
        self.name_args = []
        self.l10n_keys = []
        self.l10n = dict(L10N)
        self.observer = 0
        self.tip_ok = True
        self.slot_used = 1          # 观察槽 [bar+0x150]
        self.namebuf = m.alloc(0x40)
        m.w(self.namebuf, b"\0")
        self.name_set = None
        # 零页 + SEH
        m.mu.mem_map(0, 0x1000)
        m.w32(0, 0xFFFFFFFF)
        m.install_engine_alloc(("Storm.dll", "#401"), ("Storm.dll", "#403"))
        m.set_import(("MSVCR120.dll", "memcpy"), self._memcpy)
        m.set_import(("MSVCR120.dll", "memset"), self._memset)
        m.set_import(("KERNEL32.dll", "TlsGetValue"), lambda mm, ab: (1, 0))
        m.set_import(("Storm.dll", "#506"), self._strlen)
        m.set_import(("Storm.dll", "#501"), self._strcopy)
        m.set_import(("Storm.dll", "#503"), self._strcat)
        m.set_import(("Storm.dll", "#507"), self._strdup)
        m.set_import(("Storm.dll", "#578"), self._sprintf)
        hooks = {
            F_RESOLVE: self._resolve, F_CGAMEUI_GET: self._cgameui, F_TIP_GET: self._tipget,
            F_L10N_HASH: self._l10n_hash, F_LINESET: self._lineset,
            F_NAME_GET: self._name_get, F_NAME_SET: self._name_set,}
        for addr, fn in hooks.items():
            m.add_func_hook(addr, fn)
        # 合成：宿主／槽记录数组
        self.host = m.alloc(0x100)
        m.w32(P_HOST, self.host)
        m.w32(self.host + 0x28, 1)                    # 本机槽 = 1
        self.recs = [m.alloc(0x200) for _ in range(4)]
        for i, rc in enumerate(self.recs):
            m.w32(rc, VT_PLAYER)
            m.w32(self.host + 0x58 + 4 * i, rc)
            m.w(self.rc_name_slot(rc), b"\0")         # 名字域空
        # 玩家容器＝槽记录本体：格 +0x40+idx×16（值对象 {+0x78: v}）
        self.cells = {}
        self.cgameui = m.alloc(0x400)
        self.tipframe = m.alloc(0x100)
        self.vt_tip = m.alloc(0x80)
        thunk68 = m.alloc(16)
        m.w(thunk68, b"\xc3")
        m.add_func_hook(thunk68, self._vt_call68)
        thunk74 = m.alloc(16)
        m.w(thunk74, b"\xc3")
        m.add_func_hook(thunk74, self._vt_call74)
        m.w32(self.vt_tip + 0x68, thunk68)
        m.w32(self.vt_tip + 0x74, thunk74)
        m.w32(self.tipframe, self.vt_tip)
        # 维护文本帧（+0x8c 名指针、+0x90 浮点；虚表 +0x18 槽＝fld1 桩）
        self.maint_frame = m.alloc(0x100)
        self.vt_maint = m.alloc(0x80)
        thunk18 = m.alloc(16)
        m.w(thunk18, b"\xd9\xd8\xd9\xe8\xc3")         # fstp st(0)；fld1；ret
        m.w32(self.vt_maint + 0x18, thunk18)
        m.w32(self.maint_frame, self.vt_maint)
        m.w32(self.maint_frame + 0x8c, 0xABCD1234)    # [帧+0x8c] 观察值（记录面）
        m.wf(self.maint_frame + 0x90, 0.5)            # [帧+0x90]
        # CResourceBar
        self.bar = m.alloc(0x200)
        m.w32(self.bar, VT_BAR)
        for k in range(4):
            m.w32(self.bar + 0x124 + 4 * k, 0)        # 四文本帧（+0x12c 观察者路在 reset_runtime 补维护帧）
            m.w32(self.bar + 0x134 + 4 * k, self.cover(k))
        m.w32(self.bar + 0x150, self.slot_used)
        self.obs_obj = self.mkval(0)                  # OBSERVER 格值对象
        self.wcell(self.recs[1] + 0xF0, self.obs_obj)  # 本机容器 +0xf0 内嵌 OBSERVER 格（FUN_6f350ac0 读方）
        self.reset_runtime()

    # ── 合成辅助 ──
    def rc_name_slot(self, rc):
        return rc + 0x24

    def cover(self, k):
        if not hasattr(self, "_covers"):
            self._covers = []
        while len(self._covers) <= k:
            c = self.m.alloc(0x40)
            self.m.w32(c, VT_COVER)
            self._covers.append(c)
        return self._covers[k]

    def mkval(self, v):
        o = self.m.alloc(0x80)
        self.m.w32(o + 0x78, v & 0xFFFFFFFF)
        self.m.w32(o + 0xc, o)      # _resolve 校验 [obj+0xc]==edx（edx=格+0xc=自址）
        return o

    def wcell(self, addr, obj):
        """16 字节格：{+8: obj, +0xc: obj}（_resolve 校验 [ecx+0xc]==edx 而本链 edx 未用 ⇒ 同址即可）。"""
        self.m.w32(addr + 8, obj)
        self.m.w32(addr + 0xc, obj)

    def set_cell(self, container, idx, v):
        obj = self.mkval(v)
        self.cells[(container, idx)] = v
        self.wcell(container + 0x40 + idx * 16, obj)

    def reset_runtime(self):
        m = self.m
        self.l10n = dict(L10N)
        self.printf_log = []
        self.strcat_log = []
        self.lines_log = []
        self.vt_log = []
        self.name_args = []
        self.l10n_keys = []
        self.observer = 0
        self.name_set = None
        m.w(self.namebuf, b"\0")
        for rc in self.recs:
            m.w(self.rc_name_slot(rc), b"\0")
        # 阈值表缓存：预置缺省行 0（缓存命中支；装填支不在本探针对拍面——静态读见增补节）
        m.w32(P_ROW, 0)
        m.w32(P_UPKEEP_T, 0)
        for i, v in enumerate(DEF_ROW0):
            m.w32(P_UPKEEP_T + 4 * i, v)
        m.w32(P_FOOD_SENT, 100)
        # 税率缓存：0.0 ⇒ 未初始化；测试预置非零走命中支
        m.wf(P_TAX_G, *([0.0] * 10))
        m.wf(P_TAX_L, *([0.0] * 10))
        m.wf(P_F2I_K, 1.0)
        # 容器格缺省
        self.set_cell(self.recs[1], 1, 0)   # 黄金
        self.set_cell(self.recs[1], 2, 0)   # 木材
        self.set_cell(self.recs[1], 4, 50)  # 供给
        self.set_cell(self.recs[1], 5, 0)   # 占用
        self.set_cell(self.recs[1], 6, 100)  # 上限格
        self.wcell(self.recs[1] + 0xF0, self.obs_obj)  # OBSERVER（容器 +0xf0；复用同一值对象）
        self.set_cell(self.recs[1], 13, 0)  # 黄金维护率
        self.set_cell(self.recs[1], 14, 0)  # 木材维护率
        m.w32(self.bar + 0x12c, self.maint_frame)     # 观察者路维护文本帧（FUN_6f0c0470/6f0c0460/帧 vt+0x18 消费）
        m.w32(self.bar + 0x158, 0)
        m.w32(self.bar + 0x15c, 0)
        m.w32(self.bar + 0x150, self.slot_used)
        m.w32(self.obs_obj + 0x78, 0)

    # ── 导入替身 ──
    @staticmethod
    def _memcpy(mm, ab):
        dst, src, n = mm.r32(ab, 3)
        if n:
            mm.w(dst, mm.r(src, n))
        return 0, dst

    @staticmethod
    def _memset(mm, ab):
        dst, val, n = mm.r32(ab, 3)
        if n:
            mm.w(dst, bytes([val & 0xFF]) * n)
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
        self.strcat_log.append((dst, s.decode("utf-8", "replace")))
        return 3, len(cur) + len(s)

    def _strdup(self, mm, ab):
        s = cstr(mm, mm.r32(ab))
        p = mm.alloc(len(s) + 1)
        mm.w(p, s + b"\0")
        return 3, p

    def _sprintf(self, mm, ab):
        dst, size, fmtp = mm.r32(ab, 3)
        fmt = cstr(mm, fmtp).decode("latin-1")
        out, ai, pos, rec = [], 0, 0, []          # out：bytes 片段（%s 原样透传，不解码）
        while pos < len(fmt):
            ch = fmt[pos]
            if ch != "%":
                out.append(ch.encode("latin-1"))
                pos += 1
                continue
            mt = re.match(r"%([-+0 #]*)([0-9]*)(?:\.([0-9]+))?([uds%])", fmt[pos:])
            if not mt:
                raise uc.EmuError("未建模格式符 %r" % fmt[pos:])
            flags, width, prec, conv = mt.group(1), mt.group(2), mt.group(3), mt.group(4)
            pos += mt.end()
            if conv == "%":
                out.append(b"%")
                continue
            val = mm.r32(ab + 12 + 4 * ai)
            if conv == "s":
                sb = cstr(mm, val)
                rec.append(("s", sb))
                sb = sb[:int(prec)] if prec else sb
            else:
                rec.append((conv, s32(val)))
                sb = ("%d" % (val if conv == "u" else s32(val))).encode("ascii")
                if prec:
                    sb = sb.zfill(int(prec))
            ai += 1
            if width:
                w = int(width)
                pad = b"0" if "0" in flags else b" "
                sb = sb.ljust(w, pad) if "-" in flags else sb.rjust(w, pad)
            out.append(sb)
        text = b"".join(out)
        if size:
            text = text[:size - 1]
        mm.w(dst, text + b"\0")
        self.printf_log.append((dst, fmt, rec, text))
        return 0, len(text)

    # ── 被测体外围替身 ──
    def _resolve(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        ok = ecx != 0 and mm.r32(ecx + 0xC) == edx
        return 0, (ecx if ok else 0)

    def _cgameui(self, mm, ab):
        return 0, self.cgameui

    def _tipget(self, mm, ab):
        return 0, (self.tipframe if self.tip_ok else 0)

    def _vt_call74(self, mm, ab):
        self.vt_log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), mm.r32(ab)))
        return 1, 0

    def _vt_call68(self, mm, ab):
        self.vt_log.append((mm.mu.reg_read(xr.UC_X86_REG_ECX), None))
        return 0, 0

    def _l10n_hash(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        key = cstr(mm, mm.r32(ab))
        self.l10n_keys.append(("A" if ecx == P_MAP_A else ("B" if ecx == P_MAP_B else "?"), key.decode("utf-8")))
        val = self.l10n.get(key.decode("utf-8"))
        if val is None:
            return 1, 0
        e = mm.alloc(0x20)
        kp = mm.alloc(len(key) + 1)
        mm.w(kp, key + b"\0")
        vb = val.encode("utf-8")
        vp = mm.alloc(len(vb) + 1)
        mm.w(vp, vb + b"\0")
        mm.w32(e + 0x14, kp)
        mm.w32(e + 0x1C, vp)
        return 1, e

    def _lineset(self, mm, ab):
        self.lines_log.append(tuple(mm.r32(ab + 4 * i) for i in range(7)))
        return 7, 0

    def _name_get(self, mm, ab):
        return 0, self.namebuf

    def _name_set(self, mm, ab):
        self.name_set = cstr(mm, mm.r32(ab)).decode("utf-8")
        self.m.w(self.namebuf, cstr(mm, mm.r32(ab)) + b"\0")
        return 1, 0

    def _name_trunc_unused(self, mm, ab):
        """占位（FUN_6f24a890 走真字节，不经钩）。"""
        return 0, 0

    # FUN_6f2a2540（非映像内被测体）——没有地址可挂钩：以 func 钩替换需要真地址。
    # 该体在映像内，本探针按 E-0333 口径以 func 钩替换并记参。
    def hook_name_trunc(self):
        self.m.add_func_hook(0x6F2A2540, self._name_trunc)

    def _name_trunc(self, mm, ab):
        ecx = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(xr.UC_X86_REG_EDX)
        f1, f0, buf, size = mm.r32(ab, 4)
        name = cstr(mm, ecx) if ecx else b""
        self.name_args.append((name.decode("utf-8"), edx, mm.rf(ab) [0] if False else struct.unpack("<f", struct.pack("<I", f1))[0],
                               struct.unpack("<f", struct.pack("<I", f0))[0], buf, s32(size)))
        if buf and size:
            n = min(len(name), size - 1)
            mm.w(buf, name[:n] + b"\0")
        return 4, buf


def f32mul(a, b):
    return struct.unpack("<f", struct.pack("<f", a * b))[0]


def trunc_i(x):
    return int(x)  # float32→int 向零截断（FUN_6f052f30 模型；测试值域非边角）


def m_upkeep_text(tier, table):
    if tier <= 1:
        return table["UPKEEP_NONE"]
    if tier == 2:
        return table["UPKEEP_LOW"]
    if tier == 3:
        return table["UPKEEP_HIGH"]
    v = table.get("UPKEEP_HIGH%d" % (tier - 2))
    return v if v is not None else table["UPKEEP_HIGH"] + " %d" % (tier - 2)


def m_tier(thresholds, used):
    def T(i):
        return thresholds[i] if i < len(thresholds) else 0
    i = 0
    if T(0) == 0:
        return 1
    while True:
        if T(i) >= used:
            return i + 1
        i += 1
        if T(i) == 0:
            return i + 1


DEF_ROW0 = [40, 70] + [10000] * 8
DEF_ROW1 = [50, 80] + [10000] * 8


def main():
    check(sha(GAME) == SHA_GAME, "Game.dll sha256 = 基线")
    rig = Rig(GAME)
    rig.hook_name_trunc()
    m = rig.m

    say("E-0333 增补（HUD-EV2 Q-C）tooltip／维护文案真键名／玩家名惰建 真字节执行对拍探针 v1")
    say("[PASS] Game.dll sha256 = 基线（替身清单见头注；本地化值＝语料原文 UTF-8，static 探针 §6 钉）")
    say("")

    gold_txt = L10N["COLON_GOLD"]
    lumb_txt = L10N["COLON_LUMBER"]
    food_txt = L10N["COLON_FOOD"]
    rate_g_txt = L10N["COLON_GOLD_INCOME_RATE"]
    rate_l_txt = L10N["COLON_LUMBER_INCOME_RATE"]
    tip_gold = L10N["RESOURCE_UBERTIP_GOLD"]
    tip_lumb = L10N["RESOURCE_UBERTIP_LUMBER"]
    tip_upk = L10N["RESOURCE_UBERTIP_UPKEEP"]
    bar = rig.bar
    cont = rig.recs[1]

    # ── §1 黄金／木材盖支 ──
    say("§1 tooltip FUN_6f3ac2c0 黄金／木材盖支（/10 截断、'%s %d'、UBERTIP 行、尾段字段）")
    rig.reset_runtime()
    rig.set_cell(cont, 1, 12345)
    rig.set_cell(cont, 2, 250)
    eax, _ = m.call(F_TOOLTIP, (rig.cover(0),), ecx=bar)
    check(eax == 0, "黄金盖支返回 0")
    pf0 = rig.printf_log[0] if rig.printf_log else None
    check(pf0 is not None and pf0[1] == "%s %d" and pf0[2] == [("s", gold_txt.encode("utf-8")), ("d", 1234)] and
          pf0[3] == ("%s 1234" % gold_txt).encode("utf-8"),
          "黄金支 printf＝'%%s %%d' %% (COLON_GOLD 文, 12345/10=1234)（实测 %r）" % (pf0[3] if pf0 else None,))
    check(len(rig.l10n_keys) == 2 and rig.l10n_keys[0] == ("A", "COLON_GOLD") and rig.l10n_keys[1] == ("A", "RESOURCE_UBERTIP_GOLD"),
          "黄金支查表序＝[A]COLON_GOLD→[A]RESOURCE_UBERTIP_GOLD（实测 %r）" % (rig.l10n_keys,))
    ln = rig.lines_log[-1]
    b1 = cstr(m, ln[0]) if ln[0] else b""
    b2 = cstr(m, ln[1]) if ln[1] else b""
    b3 = cstr(m, ln[2]) if ln[2] else b""
    check(b1 == ("%s 1234" % gold_txt).encode("utf-8") and ln[1] == 0 and b3 == tip_gold.encode("utf-8") and ln[3:] == (0, 0, 0, 0),
          "FUN_6f3b3f40 行＝(黄金行, NULL, UBERTIP_GOLD, 0,0,0,0)")
    check(m.r32(rig.tipframe + 0x90) == 1 and m.r32(bar + 0x158) == 1 and m.r32(bar + 0x15c) == rig.cover(0),
          "尾段：[tip+0x90]=1、[bar+0x158]=1、[bar+0x15c]=盖")
    check(rig.vt_log == [(rig.tipframe, rig.cover(0)), (rig.tipframe, None)],
          "tooltip vt 调用序＝vt+0x74(盖)→vt+0x68()（实测 %r）" % (rig.vt_log,))
    # 木材支
    rig.reset_runtime()
    rig.set_cell(cont, 2, 250)
    m.call(F_TOOLTIP, (rig.cover(1),), ecx=bar)
    check(rig.printf_log[0][1] == "%s %d" and rig.printf_log[0][2] == [("s", lumb_txt.encode("utf-8")), ("d", 25)] and
          rig.printf_log[0][3] == ("%s 25" % lumb_txt).encode("utf-8"),
          "木材支 printf＝'%%s %%d' %% (COLON_LUMBER 文, 250/10=25)（实测 %r）" % (rig.printf_log[0][3] if rig.printf_log else None,))
    check(rig.l10n_keys == [("A", "COLON_LUMBER"), ("A", "RESOURCE_UBERTIP_LUMBER")],
          "木材支查表序＝[A]COLON_LUMBER→[A]RESOURCE_UBERTIP_LUMBER")
    ln = rig.lines_log[-1]
    check((cstr(m, ln[0]) if ln[0] else b"") == ("%s 25" % lumb_txt).encode("utf-8") and
          (cstr(m, ln[2]) if ln[2] else b"") == tip_lumb.encode("utf-8"),
          "木材支行＝(木材行, NULL, UBERTIP_LUMBER, …)")
    say("")

    # ── §2 食物盖支 ──
    say("§2 食物盖支（FUN_6f247d20／6f247ce0 真字节；'%s %s%d/%d%s'；超载色 |CFFFF0000…|R）")
    rig.reset_runtime()
    rig.set_cell(cont, 5, 60)
    rig.set_cell(cont, 4, 50)
    rig.set_cell(cont, 6, 100)
    m.call(F_TOOLTIP, (rig.cover(3),), ecx=bar)
    exp = "%s |CFFFF000060/50|R" % food_txt
    check(rig.printf_log[0][1] == "%s %s%d/%d%s" and
          rig.printf_log[0][2] == [("s", food_txt.encode("utf-8")), ("s", b"|CFFFF0000"), ("d", 60), ("d", 50), ("s", b"|R")] and
          rig.printf_log[0][3] == exp.encode("utf-8"),
          "食物支超载 printf＝'%%s %%s%%d/%%d%%s'（实测 %r）" % (rig.printf_log[0][3] if rig.printf_log else None,))
    rig.reset_runtime()
    rig.set_cell(cont, 5, 30)
    rig.set_cell(cont, 4, 50)
    m.call(F_TOOLTIP, (rig.cover(3),), ecx=bar)
    check(rig.printf_log[0][2][1] == ("s", b"") and rig.printf_log[0][3] == ("%s 30/50" % food_txt).encode("utf-8"),
          "食物支未超载色＝空串（实测 %r）" % (rig.printf_log[0][3],))
    rig.reset_runtime()
    rig.set_cell(cont, 5, 60)
    rig.set_cell(cont, 4, 50)
    rig.set_cell(cont, 6, 0)
    m.call(F_TOOLTIP, (rig.cover(3),), ecx=bar)
    check(rig.printf_log[0][2][3] == ("d", 0) and rig.printf_log[0][3] == ("%s |CFFFF000060/0|R" % food_txt).encode("utf-8"),
          "上限 0 ⇒ 钳 min(50,0,100)=0（'%%s %%s%%d/%%d%%s' 分母 0；实测 %r）" % (rig.printf_log[0][3],))
    say("")

    # ── §3 维护盖支（档位→文案→税率行→INFO/WOOD 环） ──
    say("§3 维护盖支（FUN_6f3beb90→FUN_6f3bec10 真键名；%s %d%% 两税行；INFO/WOOD 逐档环；K=[0x6fbb8248] 预置 1.0）")
    rig.reset_runtime()
    rig.set_cell(cont, 5, 51)                 # 占用 51 ⇒ 缺省行 0 [40,70,…] 档 2
    rig.set_cell(cont, 13, 10)                # GOLD_UPKEEP_RATE 10 ⇒ 100−10=90%
    rig.set_cell(cont, 14, 20)                # LUMBER_UPKEEP_RATE 20 ⇒ 80%
    taxes = [100, 75, 90, 90, 100, 100, 100, 100, 100, 100]   # 档 0..9 的 UpkeepGoldTax（预置缓存，非零走命中支）
    taxl = [100, 25, 10, 10, 100, 100, 100, 100, 100, 100]
    m.wf(P_TAX_G, *taxes)
    m.wf(P_TAX_L, *taxl)
    m.call(F_TOOLTIP, (rig.cover(2),), ecx=bar)
    tier = m_tier(DEF_ROW0, 51)
    line1 = m_upkeep_text(tier, L10N)
    pct13 = 100 - rig.cells.get((cont, 13), 0)
    line2 = "%s %d%%" % (rate_g_txt, pct13)
    line2a = line2
    if rig.cells.get((cont, 14), 0) > 0:
        line2 += "|n%s %d%%" % (rate_l_txt, 100 - rig.cells.get((cont, 14), 0))
    info = L10N["RESOURCE_UBERTIP_UPKEEP_INFO"]
    wood = L10N["RESOURCE_UBERTIP_UPKEEP_INFO_WOOD"]
    tail = tip_upk
    prev = -1
    for i in range(10):
        thr = DEF_ROW0[i] if i < len(DEF_ROW0) else 0
        mm_ = min(100, thr)
        if mm_ == 0 or mm_ == -1 or mm_ == prev:
            break
        tg = trunc_i(f32mul(taxes[i], 1.0))
        tl = trunc_i(f32mul(taxl[i], 1.0))
        tt = m_upkeep_text(i + 1, L10N)
        if 100 - tl >= 100:
            tail += (info % (prev + 1, mm_, tt, 100 - tg))
        else:
            tail += (wood % (prev + 1, mm_, tt, 100 - tg, 100 - tl))
        prev = mm_
    got_pf = [(f, rec, txt.decode("utf-8") if isinstance(txt, bytes) else txt) for _, f, rec, txt in rig.printf_log]
    exp_pf = [
        ("%s %d%%", [("s", rate_g_txt.encode("utf-8")), ("d", pct13)], line2),
    ]
    check(got_pf[0][0] == "%s %d%%" and got_pf[0][1] == exp_pf[0][1] and got_pf[0][2] == line2a,
          "维护支第一 printf＝'%%s %%d%%%%' %% (COLON_GOLD_INCOME_RATE 文, 100−格13)（实测 %r）" % (got_pf[0][2] if got_pf else None,))
    check(len(got_pf) >= 2 and got_pf[1][0] == "|n%s %d%%" and got_pf[1][2] == "|n%s %d%%" % (rate_l_txt, 80),
          "第二 printf＝'|n%%s %%d%%%%' %% (COLON_LUMBER_INCOME_RATE 文, 100−格14)（实测 %r）" % (got_pf[1][2] if len(got_pf) > 1 else None,))
    # INFO/WOOD 环（首 %d＝上一档值+1 的带起点〔首档 prev=−1 ⇒ 0〕；遇 m==0／−1／与上一档同值即停）
    exp_infos = []
    prev = -1
    for i in range(10):
        thr = DEF_ROW0[i] if i < len(DEF_ROW0) else 0
        mm_ = min(100, thr)
        if mm_ == 0 or mm_ == -1 or mm_ == prev:
            break
        tt = m_upkeep_text(i + 1, L10N)
        tg = trunc_i(f32mul(taxes[i], 1.0))
        tl = trunc_i(f32mul(taxl[i], 1.0))
        if 100 - tl >= 100:
            exp_infos.append(info % (prev + 1, mm_, tt, 100 - tg))
        else:
            exp_infos.append(wood % (prev + 1, mm_, tt, 100 - tg, 100 - tl))
        prev = mm_
    got_tail_scat = [s for _, s in rig.strcat_log if s.startswith("|N") or s.startswith(info[:1]) or "%" in s]
    got_loop = [(txt.decode("utf-8") if isinstance(txt, bytes) else txt) for (dst, f, rec, txt) in rig.printf_log if f.startswith("|N%d-%d")]
    check(got_loop == exp_infos,
          "INFO/WOOD 环 %d 例逐条一致（首条 %r）" % (len(exp_infos), exp_infos[0] if exp_infos else None))
    ln = rig.lines_log[-1]
    b1 = cstr(m, ln[0]) if ln[0] else b""
    b2 = cstr(m, ln[1]) if ln[1] else b""
    b3 = cstr(m, ln[2]) if ln[2] else b""
    check(b1.decode("utf-8") == line1 and b2.decode("utf-8") == line2 and b3.decode("utf-8") == tail,
          "维护支三行＝(档文案[%s], 税率行[%s], UBERTIP+环[%d B])" % (line1[:12], line2, len(tail.encode('utf-8'))))
    say("")

    # ── §4 门与空路径 ──
    say("§4 门与空路径（tooltip 帧空／槽记录空 ⇒ 不触任何写）")
    rig.reset_runtime()
    rig.tip_ok = False
    m.call(F_TOOLTIP, (rig.cover(0),), ecx=bar)
    rig.tip_ok = True
    check(rig.printf_log == [] and rig.lines_log == [] and m.r32(bar + 0x158) == 0 and m.r32(bar + 0x15c) == 0,
          "tooltip 帧取用为 0 ⇒ 无 printf/行装填/悬停旗写")
    rig.reset_runtime()
    m.w32(rig.host + 0x58 + 4 * 1, 0)   # 槽记录空
    m.call(F_TOOLTIP, (rig.cover(0),), ecx=bar)
    m.w32(rig.host + 0x58 + 4 * 1, rig.recs[1])   # 还原槽记录（§4 空记录例）
    check(rig.printf_log == [] and rig.lines_log == [] and m.r32(bar + 0x158) == 0,
          "槽记录空 ⇒ 全静")
    say("")

    # ── §5 FUN_6f3bec10 直呼：真键名构造与回退 ──
    say("§5 FUN_6f3bec10 直呼（真键名；UPKEEP_HIGH%d 构造＝sprintf(buf,0x104,\"UPKEEP_HIGH%d\",档−2)；缺键回退 UPKEEP_HIGH+\" %d\"）")
    table = dict(L10N)
    table["UPKEEP_HIGH2"] = "X2文"
    table["UPKEEP_HIGH5"] = "X5文"
    exp_keys = {1: "UPKEEP_NONE", 2: "UPKEEP_LOW", 3: "UPKEEP_HIGH", 4: "UPKEEP_HIGH2",
                7: "UPKEEP_HIGH5", 9: "UPKEEP_HIGH7"}
    for tier in (1, 2, 3, 4, 7, 9):
        rig.reset_runtime()
        rig.l10n_keys = []
        rig.l10n = table
        buf = m.alloc(0x120)
        m.w(buf, b"\x7f" * 0x10)
        eax, _ = m.call(F_UPKEEP_FMT, (tier, buf, 0x80), ecx=bar)
        got = cstr(m, buf)
        want = m_upkeep_text(tier, table)
        want_keys = None
        k4 = "UPKEEP_HIGH%d" % (tier - 2)
        if tier <= 3:
            want_keys = [exp_keys[tier]]
        elif table.get(k4) is not None:
            want_keys = [k4]
        else:
            want_keys = [k4, k4, "UPKEEP_HIGH"]      # 缺键 ⇒ FUN_6f090b00 A/B 各查一次 + 回退键查 A
        check([k for _, k in rig.l10n_keys] == want_keys and got.decode("utf-8") == want,
              "档 %d：键序 %r、文本 %r" % (tier, [k for _, k in rig.l10n_keys], got.decode("utf-8")))
    # 全表空（无 UPKEEP 键）：档 4 ⇒ 键序 [HIGH2×2, UPKEEP_HIGH×2]、文本＝空 + " 2"
    rig.reset_runtime()
    rig.l10n = {k: v for k, v in L10N.items() if not k.startswith("UPKEEP")}
    rig.l10n_keys = []
    buf = m.alloc(0x120)
    m.call(F_UPKEEP_FMT, (4, buf, 0x80), ecx=bar)
    got = cstr(m, buf)
    check([k for _, k in rig.l10n_keys] == ["UPKEEP_HIGH2", "UPKEEP_HIGH2", "UPKEEP_HIGH", "UPKEEP_HIGH"] and
          got.decode("utf-8") == " 2",
          "无 UPKEEP 键、档 4 ⇒ 键序 [HIGH2×2, UPKEEP_HIGH×2]、文本＝空＋\" 2\"（实测 %r）" % (got.decode("utf-8"),))
    # 本地化表全空：档 0 ⇒ 跳表项 0＝UPKEEP_NONE（A/B 各查一次）、缓冲清空；档 4 ⇒ " 2"
    rig.reset_runtime()
    rig.l10n = {}
    rig.l10n_keys = []
    buf = m.alloc(0x120)
    m.w(buf, b"\x7f" * 8)
    m.call(F_UPKEEP_FMT, (0, buf, 0x80), ecx=bar)
    check(rig.l10n_keys == [("A", "UPKEEP_NONE"), ("B", "UPKEEP_NONE")] and cstr(m, buf) == b"",
          "本地化表空、档 0 ⇒ 跳表项 0＝UPKEEP_NONE（A/B 各查一次）、缓冲清空（实测 键 %r 文 %r）" % (
              rig.l10n_keys, cstr(m, buf)))
    buf = m.alloc(0x120)
    m.call(F_UPKEEP_FMT, (4, buf, 0x80), ecx=bar)
    check(cstr(m, buf) == b" 2",
          "本地化表空、档 4 ⇒ 缓冲＝\" 2\"（实测 %r）" % (cstr(m, buf),))
    say("")

    # ── §6 观察者路（FUN_6f24a890 真字节惰建名 + FUN_6f2a2540 记参） ──
    say("§6 观察者路：FUN_6f24a890 真字节（l10n 'PLAYER'＝\"玩家\"＋sprintf(\" %d\",槽+1)→SStrCat→名字域写）；FUN_6f2a2540 记参")
    rig.reset_runtime()
    rig.observer = 1
    m.w32(rig.obs_obj + 0x78, 1)             # OBSERVER 格 ≠ 0 ⇒ 观察者支
    m.w32(bar + 0x150, 2)                    # 观察槽 2
    m.w32(rig.recs[2] + 0x30, 2)             # 观察槽记录 +0x30 = 槽号字节
    buf = m.alloc(0x120)
    eax, _ = m.call(F_UPKEEP_FMT, (2, buf, 0x80), ecx=bar)
    nm = rig.name_args[-1] if rig.name_args else None
    check(nm is not None and nm[0] == "玩家 3",
          "FUN_6f2a2540 名＝\"玩家 3\"（l10n PLAYER＋' %%d' %% (槽2+1)；实测 %r）" % (nm[0] if nm else None,))
    check(rig.name_set == "玩家 3" and cstr(m, rig.namebuf).decode("utf-8") == "玩家 3",
          "名字域惰建写＝\"玩家 3\"（FUN_6f051310 记录）")
    check(nm[4] == buf and nm[5] == 0x80 and cstr(m, buf).decode("utf-8") == "玩家 3",
          "FUN_6f2a2540(buf, size)＝(文案缓冲, 0x80) 且写入名字")
    # 名字已存在 ⇒ 不重建
    rig.reset_runtime()
    rig.observer = 1
    m.w32(rig.obs_obj + 0x78, 1)
    m.w(rig.namebuf, "已改名".encode("utf-8") + b"\0")
    m.w32(bar + 0x150, 2)
    m.w32(rig.recs[2] + 0x30, 2)
    buf = m.alloc(0x120)
    m.call(F_UPKEEP_FMT, (2, buf, 0x80), ecx=bar)
    nm = rig.name_args[-1]
    check(rig.name_set is None and nm[0] == "已改名",
          "名字域非空 ⇒ 不惰建、FUN_6f2a2540 用现有名（实测 %r；set=%r）" % (nm[0], rig.name_set))
    say("")

    # ── 汇总 ──
    say("")
    say("合计：PASS %d／FAIL %d" % (COUNT[0], COUNT[1]))
    if COUNT[1]:
        print("\n".join(OUT))
        raise SystemExit("FAIL %d" % COUNT[1])
    if "--write" in sys.argv:
        tmp = SUMMARY + ".tmp"
        with open(tmp, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(OUT) + "\n")
        os.replace(tmp, SUMMARY)
        print("written:", SUMMARY)
    elif "--check" in sys.argv:
        want = open(SUMMARY, "rb").read()
        got = ("\n".join(OUT) + "\n").encode("utf-8")
        print("check:", "OK" if want == got else "MISMATCH")
        if want != got:
            raise SystemExit(1)
    else:
        print("\n".join(OUT))


if __name__ == "__main__":
    main()
