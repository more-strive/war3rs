#!/usr/bin/env python3
"""E-0329 Unicorn 真字节执行台探针：单人菜单收官五项尾项闭合（S7-EV 纯取证窗）。

覆盖：
- Q1: Campaigns.w3p 64 位掩码 %I64d 序列化 (FUN_6f18b3c0) 与 _atoi64 反序列化 (FUN_6f18b0b0) 往返真字节对拍
- Q2: CustomCampaign OK 写入全局路径与 -3 哨兵 (FUN_6f2e5d40) 真字节对拍
- Q3: MapInfoPane::SetMapPath (FUN_6f2e74c0) 写入 +0x198 / +0x3a4 / +0x3b8 真字节对拍
- Q4: war3map.mmp 图标着染 (FUN_6f63e110) 与 16x16 BGRA 光栅叠加 (FUN_6f6f1720) 12 组真字节像素对拍
- Q5: CPlayerSlot 5 组控件使能权限矩阵 (FUN_6f282960) 1600 组穷举真字节对拍

运行：
  PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0329_menu_sp_closure_emu.py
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0329-menu-sp-closure-emu.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"


class EmuWrap:
    def __init__(self, m):
        self._m = m
        self.mu = m.mu
        self.mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        self.mu.reg_write(xr.UC_X86_REG_FPCW, 0x027F)
        # 屏蔽 CRT 安全 cookie 校验（保留 EAX）
        self.add_func_hook(0x6F771125, lambda w, _ab: (0, w.mu.reg_read(xr.UC_X86_REG_EAX)))

    def alloc(self, n):
        return self._m.alloc(n)

    def add_func_hook(self, va, fn):
        self._m.add_func_hook(va, lambda _raw_m, ab: fn(self, ab))

    def call(self, entry, args=(), ecx=0, edx=0):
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


def py_tint_bgra(icon_u32, color_u32):
    out = 0
    for shift in (0, 8, 16, 24):
        a = (icon_u32 >> shift) & 0xFF
        b = (color_u32 >> shift) & 0xFF
        out |= ((a * b) // 255) << shift
    return out


def f32(x):
    """IEEE-754 单精度舍入（每步运算后 round-to-nearest），复现 cvtdq2ps/mulss/addss/subss/divss 链。"""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def py_blend_channel(src_c, dst_c, a, inv_a):
    return int(f32(f32(f32(src_c) * a) + f32(f32(dst_c) * inv_a))) & 0xFF


def py_overlay_mmp(w, h, dst_buf, icons, icon_textures):
    buf = bytearray(dst_buf)
    for icon_type, x, y, color in icons:
        if icon_type > 4:
            continue
        tex = icon_textures.get(icon_type)
        if tex is None:
            continue
        need_tint = (color != 0xFFFFFFFF)
        # asm: col0 = max(0, min(w, x-8))；row0 = max(0, min(h, y-8))
        dx0 = max(0, min(w, x - 8))
        dy0 = max(0, min(h, y - 8))
        for iy in range(16):
            dy = dy0 + iy
            if dy < 0 or dy >= h:
                continue
            for ix in range(16):
                dx = dx0 + ix
                if dx < 0 or dx >= w:
                    continue
                src = tex[iy * 16 + ix]
                if need_tint:
                    src = py_tint_bgra(src, color)
                a = f32(f32((src >> 24) & 0xFF) / f32(255.0))
                inv_a = f32(1.0 - a)
                off = (dy * w + dx) * 4
                # asm 序：[ebx+1]=G、[ebx]=B、[ebx-1]=R；目标 alpha 不变
                buf[off + 1] = py_blend_channel((src >> 8) & 0xFF, buf[off + 1], a, inv_a)
                buf[off + 0] = py_blend_channel(src & 0xFF, buf[off + 0], a, inv_a)
                buf[off + 2] = py_blend_channel((src >> 16) & 0xFF, buf[off + 2], a, inv_a)
    return bytes(buf)


def py_slot_perm(ctrl_id, is_host, is_local, status, is_comp_flag, team, race,
                 is_custom_forces, slot_fixed_player, is_random_races, allow_edit):
    is_comp = (status == 2 and is_comp_flag != 0)
    can_edit = (is_local != 0) or (is_host != 0 and is_comp)
    is_obs = (team == 0x0C)
    race_sel = ((race >> 6) & 1) != 0
    locked_game = (allow_edit == 0)
    if ctrl_id == 0:
        return int(is_host != 0 and is_local == 0 and not (is_custom_forces and slot_fixed_player) and not locked_game)
    if ctrl_id == 1:
        return int((not is_custom_forces or race_sel) and can_edit and not is_obs and not is_random_races and not locked_game)
    if ctrl_id == 2:
        return int(not locked_game and ((not is_custom_forces and can_edit) or is_local != 0))
    if ctrl_id == 3:
        return int(not is_custom_forces and can_edit and not is_obs and not locked_game)
    if ctrl_id == 4:
        return int(not locked_game and not is_obs and ((not is_custom_forces and can_edit) or is_local != 0))
    return 0


def main():
    lines = []
    passed = 0
    total = 0

    def check(tag, cond, detail):
        nonlocal passed, total
        total += 1
        status = "PASS" if cond else "FAIL"
        if cond:
            passed += 1
        lines.append(f"[{status}] {tag}: {detail}")

    game_sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    exe_sha = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    check("BIN-GAME", game_sha == EXPECTED_GAME_SHA, f"Game.dll sha256={game_sha}")
    check("BIN-EXE", exe_sha == EXPECTED_EXE_SHA, f"War3.exe sha256={exe_sha}")

    m = EmuWrap(Machine(GAME_DLL))

    # ------------------------------------------------------------------
    # Q1: FUN_6f18b3c0 (write %I64d) + FUN_6f18b0b0 (read _atoi64)
    # ------------------------------------------------------------------
    captured_str = {}

    def hook_sprintf(w, ab):
        dst = w.ru32(ab)
        cap = w.ru32(ab + 4)
        fmt_p = w.ru32(ab + 8)
        lo = w.ru32(ab + 12)
        hi = w.ru32(ab + 16)
        fmt = w.rcstr(fmt_p)
        val_i64 = struct.unpack("<q", struct.pack("<II", lo, hi))[0]
        s = str(val_i64) if fmt == "%I64d" else fmt
        b = (s[: cap - 1] + "\x00").encode("ascii")
        w.write(dst, b)
        return (0, len(b) - 1)  # cdecl

    def hook_set_string(w, ab):
        key = w.rcstr(w.ru32(ab))
        val = w.rcstr(w.ru32(ab + 4))
        captured_str[key] = val
        return (4, 1)

    def hook_get_string(w, ab):
        key = w.rcstr(w.ru32(ab))
        val = captured_str.get(key)
        if val is None:
            return (2, 0)
        return (2, w.wcstr(val))

    m.add_func_hook(0x6F1205D4, hook_sprintf)       # cdecl SStrPrintf(dst,cap,fmt,...)
    m.add_func_hook(0x6F189B20, hook_set_string)     # __fastcall (this@ecx, sec@edx, key, val, 1, 0)
    m.add_func_hook(0x6F1897B0, hook_get_string)     # __fastcall (this@ecx, sec@edx, key, idx)
    # Storm.dll!#577 = _atoi64（cdecl，64 位结果走 EDX:EAX；见 E-0236：506=strlen·578=snprintf）
    def import_atoi64(mm, ab):
        s = bytearray()
        p = mm.r32(ab)
        while True:
            c = mm.mu.mem_read(p, 1)[0]
            if c == 0:
                break
            s.append(c)
            p += 1
        val = int(s.decode("ascii").strip() or "0")
        val &= 0xFFFFFFFFFFFFFFFF
        mm.mu.reg_write(xr.UC_X86_REG_EDX, val >> 32)
        return (1, val & 0xFFFFFFFF)
    m._m.set_import(("Storm.dll", "#577"), import_atoi64)

    q1_vecs = [
        ("NewDefaultOpen", 0x00000001, 0xC8000000, "-4035225266123964415"),
        ("NewLocked", 0x00000000, 0x08000000, "576460752303423488"),
        ("Zero", 0x00000000, 0x00000000, "0"),
        ("AllOnes", 0xFFFFFFFF, 0xFFFFFFFF, "-1"),
    ]
    sec_p = m.wcstr("Campaign1")
    out_i64 = m.alloc(16)
    for name, lo, hi, exp_s in q1_vecs:
        key_p = m.wcstr(name)
        captured_str.clear()
        m.call(0x6F18B3C0, args=[key_p, lo, hi], ecx=0x1000, edx=sec_p)
        got_s = captured_str.get(name)
        m.write(out_i64, b"\x00" * 8)
        ret = m.call(0x6F18B0B0, args=[key_p, out_i64, 0], ecx=0x1000, edx=sec_p)
        r_lo, r_hi = struct.unpack("<II", m.read(out_i64, 8))
        check(f"Q1-RT-{name}", got_s == exp_s and ret == 1 and r_lo == lo and r_hi == hi,
              f"str={got_s!r}, roundtrip=({r_lo:#x},{r_hi:#x})")

    # ------------------------------------------------------------------
    # Q2: FUN_6f2e5d40 (write DAT_6fbe5388 & [0x6fb69018]=-3)
    # ------------------------------------------------------------------
    def hook_strcpy(w, ab):
        dst, src, cap = w.ru32(ab), w.ru32(ab + 4), w.ru32(ab + 8)
        s = w.rcstr(src)[: cap - 1]
        w.write(dst, s.encode("ascii") + b"\x00")
        return (3, len(s))

    m.add_func_hook(0x6F120634, hook_strcpy)

    m.write(0x6FBE5388, b"\x00" * 0x40)
    m.wu32(0x6FB69018, 0)
    p_w3n = m.wcstr("Campaigns\\Demo.w3n")
    m.call(0x6F2E5D40, args=[], ecx=p_w3n)
    got_path = m.rcstr(0x6FBE5388)
    got_sent = m.ru32(0x6FB69018)
    check("Q2-E1", got_path == "Campaigns\\Demo.w3n" and got_sent == 0xFFFFFFFD,
          f"DAT_6fbe5388={got_path!r}, [0x6fb69018]={got_sent:#x}")

    m.wu32(0x6FB69018, 0x1234)
    m.call(0x6F2E5D40, args=[], ecx=0)
    check("Q2-E2", m.ru32(0x6FB69018) == 0x1234, "NULL path leaves [0x6fb69018] unchanged")

    # ------------------------------------------------------------------
    # Q3: FUN_6f2e74c0 (CMapInfoPane::SetMapPath)
    # ------------------------------------------------------------------
    m.add_func_hook(0x6F154D30, lambda w, _ab: (0, 5000))
    pane = m.alloc(0x400)
    m.write(pane, b"\x00" * 0x400)
    m.wu32(pane + 0x3B8, 4900)
    p_map = m.wcstr("Maps\\(2)BootyBay.w3m")
    m.call(0x6F2E74C0, args=[p_map], ecx=pane)
    check("Q3-E1",
          m.rcstr(pane + 0x198) == "Maps\\(2)BootyBay.w3m"
          and m.ru32(pane + 0x3A4) == 1
          and m.ru32(pane + 0x3B8) == 5000,
          f"path={m.rcstr(pane + 0x198)!r}, dirty={m.ru32(pane + 0x3A4)}, tick={m.ru32(pane + 0x3B8)}")

    # ------------------------------------------------------------------
    # Q4: FUN_6f63e110 (tint) + FUN_6f6f1720 (war3map.mmp 16x16 overlay)
    # ------------------------------------------------------------------
    out_c = m.alloc(4)
    in_c1 = m.alloc(4)
    in_c2 = m.alloc(4)
    tint_vecs = [
        (0xFF804020, 0xFFFFFFFF),
        (0xFF804020, 0x80FF0080),
        (0xC07F55AA, 0x40CC9933),
        (0x00112233, 0xFF445566),
    ]
    for idx, (c1, c2) in enumerate(tint_vecs):
        m.wu32(in_c1, c1)
        m.wu32(in_c2, c2)
        m.call(0x6F63E110, args=[in_c2], ecx=out_c, edx=in_c1)
        got = m.ru32(out_c)
        exp = py_tint_bgra(c1, c2)
        check(f"Q4-TINT-{idx}", got == exp, f"tint({c1:#010x},{c2:#010x})={got:#010x} (exp {exp:#010x})")

    m.add_func_hook(0x6F7082B0, lambda w, _ab: (0, 0))
    icon_textures = {}
    for itype in range(5):
        tex_p = m.alloc(16 * 16 * 4)
        tex = []
        for y in range(16):
            for x in range(16):
                a = 0xFF if (4 <= x <= 11 and 4 <= y <= 11) else (0x80 if (x + y) % 2 == 0 else 0x00)
                r = (itype * 40 + x * 12) & 0xFF
                g = (itype * 30 + y * 12) & 0xFF
                b = ((x ^ y) * 15) & 0xFF
                tex.append((a << 24) | (r << 16) | (g << 8) | b)
        m.write(tex_p, struct.pack("<256I", *tex))
        entry_va = 0x6FBEDA10 + itype * 16
        m.wu32(entry_va + 0, 256)
        m.wu32(entry_va + 4, 256)
        m.wu32(entry_va + 8, tex_p)
        m.wu32(entry_va + 12, 0)
        icon_textures[itype] = tex

    W, H = 32, 32
    base_pixels = bytes([(i * 37 + 13) & 0xFF for i in range(W * H * 4)])
    dst_arr_hdr = m.alloc(16)
    dst_pix_p = m.alloc(W * H * 4)
    m.wu32(dst_arr_hdr + 8, dst_pix_p)

    mmp_cases = [
        ("Gold_Center_White", [(0, 16, 16, 0xFFFFFFFF)]),
        ("Neutral_TintRed", [(1, 16, 16, 0xFFFF0000)]),
        ("StartLoc_TopLeftClamp", [(2, 2, 3, 0xFF00FF00)]),
        ("CreepSmall_BottomRightClip", [(3, 30, 29, 0xFF0080FF)]),
        ("CreepLarge_NegCoordClamp", [(4, -5, -2, 0x80FFFFFF)]),
        ("InvalidType5_Skip", [(5, 16, 16, 0xFFFFFFFF)]),
        ("Multi_3Icons", [(0, 10, 10, 0xFFFFFFFF), (2, 14, 14, 0xFFFF4020), (4, 20, 20, 0xC020FF40)]),
        ("RightEdge_Out", [(1, 40, 16, 0xFFFFFFFF)]),
    ]
    vec_hdr = m.alloc(16)
    vec_data = m.alloc(16 * 16)
    for cname, icons in mmp_cases:
        m.write(dst_pix_p, base_pixels)
        raw_icons = b"".join(struct.pack("<IiiI", t, x, y, c) for (t, x, y, c) in icons)
        m.write(vec_data, raw_icons)
        m.wu32(vec_hdr + 0, len(icons))
        m.wu32(vec_hdr + 4, len(icons))
        m.wu32(vec_hdr + 8, vec_data)
        m.call(0x6F6F1720, args=[H, dst_arr_hdr], ecx=vec_hdr, edx=W)
        got_pix = m.read(dst_pix_p, W * H * 4)
        exp_pix = py_overlay_mmp(W, H, base_pixels, icons, icon_textures)
        check(f"Q4-MMP-{cname}", got_pix == exp_pix,
              f"len={len(got_pix)}, sha256={hashlib.sha256(got_pix).hexdigest()[:16]}")

    # ------------------------------------------------------------------
    # Q5: FUN_6f282960 exhaustive 1600-vector truth matrix
    # ------------------------------------------------------------------
    fixed_flag = [0]
    m.add_func_hook(0x6F281BA0, lambda w, _ab: (1, fixed_flag[0]))
    obj = m.alloc(0x100)
    recs = m.alloc(0x80)
    m.write(obj, b"\x00" * 0x100)
    m.wu32(obj + 0x30, 1)
    m.wu32(obj + 0x1C, 2)
    m.wu32(obj + 0x20, recs)

    slot_profiles = [
        ("Open", 0, 0, 0, 0x01),
        ("Closed", 1, 0, 0, 0x01),
        ("Human", 2, 0, 0, 0x01),
        ("Computer", 2, 1, 0, 0x01),
        ("Observer", 2, 0, 0x0C, 0x01),
    ]
    q5_total = 0
    q5_match = 0
    for ctrl_id in range(5):
        for is_host in (0, 1):
            for is_local in (0, 1):
                for _sname, st, comp, team, base_race in slot_profiles:
                    for custom_forces in (0, 1):
                        for rand_races in (0, 1):
                            for race_sel in (0, 1):
                                for allow_edit in (0, 1):
                                    fixed_flag[0] = custom_forces
                                    m.wu32(obj + 0x0C, allow_edit)
                                    flags = (2 if custom_forces else 0) | (4 if rand_races else 0)
                                    m.wu32(obj + 0x28, flags)
                                    race = base_race | (0x40 if race_sel else 0)
                                    rec = bytes([0, 100, st, comp, team, 0, race, 1, 100])
                                    m.write(recs, rec)
                                    got = m.call(0x6F282960, args=[ctrl_id, 0, is_host, is_local], ecx=obj)
                                    exp = py_slot_perm(
                                        ctrl_id, is_host, is_local, st, comp, team, race,
                                        custom_forces, custom_forces, rand_races, allow_edit
                                    )
                                    q5_total += 1
                                    if got == exp:
                                        q5_match += 1
    check("Q5-MATRIX-1600", q5_match == q5_total == 1600,
          f"FUN_6f282960 exhaustive match={q5_match}/{q5_total}")

    header = [
        f"E-0329 Unicorn Emu Probe Summary: {passed}/{total} PASS",
        f"Game.dll SHA-256: {game_sha}",
        f"War3.exe SHA-256: {exe_sha}",
        "",
    ]
    out_text = "\n".join(header + lines) + "\n"
    os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
    with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Wrote {SUMMARY_OUT} ({passed}/{total} PASS), sha256={sha}")
    if passed != total:
        sys.exit(1)


if __name__ == "__main__":
    main()
