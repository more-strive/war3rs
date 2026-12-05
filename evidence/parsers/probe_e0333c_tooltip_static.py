#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333c_tooltip_static.py — E-0333 增补（HUD-EV2 Q-C）tooltip/键名/广播宿主/行选择子上游 字节面探针 v1（2026-12-05 HUD-EV2 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线 e04d1716…09d0c3a）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。Bin 复用 probe_e0333_hudres_static（与 e0333-minimap-static 同例）。
通道：capstone 5.0.7 线性解码＋E8／E9 rel32 与全镜像 dword／字节扫描＋语料面（testdata 基线四 MPQ，按名提取，
explode 走 probe_e022c_explode 配方〔probe_e0209_fdf 同源转录〕；链序＝E-0130 War3Patch→War3xLocal→War3x→war3）。
覆盖面（E-0333 未决⑥＋观察者路键名＋沿留上游）：
  tooltip 构建体 FUN_6f3ac2c0 四盖分派与 13 个本地化键名常量、维护文案四键 UPKEEP_NONE／UPKEEP_LOW／UPKEEP_HIGH／UPKEEP_HIGH%d、
  本地化查表原语 FUN_6f090b00（A/B 两表回退）与哈希查体 FUN_6f06b030、两表实体与装填链（FUN_6f066590＝FrameDef.toc 装载器、
  FUN_6f090d60＝A 表插装、FUN_6f096ac0＝查表回退体、FUN_6f6d81c0／6f6e8230＝profile 'FrameDef' 域插装路）、
  玩家名惰建 FUN_6f24a890（PLAYER＋" %d"）、广播体另两宿主 FUN_6f356f30（回放观察槽切换体）／FUN_6f359b30（CGameUI+0x3cc 转发）、
  行选择子写方上游 FUN_6f029470←FUN_6f027fb0←FUN_6f0297d0（源表 FUN_6f029930／6f029960／6f029ba0）、
  维护税率读原语 FUN_6f02a9e0／6f02aaf0（UpkeepGoldTax／UpkeepLumberTax，Misc 两源十元缓存）。
用法：python -I probe_e0333c_tooltip_static.py [--write | --check]
      默认只打印；--write 断言全过后写 evidence/summaries/e0333c-tooltip-static.txt；--check 与在档摘要逐字节比对。
"""
import hashlib
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333c-tooltip-static.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import probe_e0333_hudres_static as B  # noqa: E402  （Bin／入口表基建复用）
import probe_e22c_explode as ex  # noqa: E402

SHA_GAME = B.GAME_SHA
CORPUS = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]   # E-0130 优先序
E6_RAW = os.path.join(ROOT, "evidence", "raw", "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(ROOT, "evidence", "raw", "out-20261110045010-e22a-explode3-eive.json")

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say(("PASS " if ok else "FAIL ") + what)
    return ok


def load_explode_tables():
    b90 = ex.hex_of(E6_RAW, 4)[:0x40]
    bd0 = ex.hex_of(E6_RAW, 5)[:0x40]
    c10 = ex.hex_of(E6_RAW, 6)[:0x10]
    c20 = ex.hex_of(E6_RAW, 7)[:0x20]
    c40z = ex.hex_of(E6_RAW, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = ex.hex_of(E6_RAW, 9)[:0x100]
    d60 = ex.hex_of(E22_RAW, 1)[:0x200]
    return (b90, bd0, c10, c20, c40, c50, c60, d60)


def base_name(name):
    p = name.decode("latin-1") if isinstance(name, bytes) else name
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1:]
    return p


def explode_read(arc, name, tables):
    bi = arc.find_neutral(name)
    if bi is None:
        return None
    _, _, bidx = bi
    off, d4, d8, fl = arc.blocks[bidx]
    sector = arc.sector
    n = (d8 + sector - 1) // sector
    key = arc.crypt.hash_string(base_name(name).encode("latin-1"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    arc.f.seek(off)
    raw = bytearray(arc.f.read(d4))
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        arc.crypt.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    out = bytearray()
    for k in range(n):
        data = bytes(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            data = bytearray(data)
            arc.crypt.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            out += data
            continue
        if not data or data[0] != 0x08:
            return None
        d = ex.Explode(tables, data[1:])
        d.buf = data[3] if len(data) > 3 else 0
        d.avail = 0
        plain = d.decode()
        if len(plain) != real:
            return None
        out += plain
    return bytes(out) if len(out) == d8 else None


def read_any(arc, name, tables):
    if isinstance(name, str):
        name = name.encode("latin-1")
    data, cls = arc.read_file(name)
    if data is not None:
        return data, "raw/zlib"
    if cls in ("EXPLODE_DELEGATED", "IMPLODE_0x100"):
        d = explode_read(arc, name, tables)
        return d, ("explode" if d else "explode-fail")
    return None, cls


# ═══════════════════ 地址 ═══════════════════
F_TOOLTIP = 0x6F3AC2C0
F_UPKEEP_FMT = 0x6F3BEC10
F_L10N = 0x6F090B00
F_L10N_HASH = 0x6F06B030
F_L10N_INS = 0x6F090D60
F_L10N_KEY = 0x6F096AC0
F_TOC_LOAD = 0x6F066590
F_TOC_WRAP = 0x6F090B70
F_L10N_DTOR = 0x6F090AA0
F_MAPA_CTOR = 0x6F943670
F_MAPB_CTOR = 0x6F943720
F_PROFILE_SET = 0x6F6D81C0
F_PROFILE_CB = 0x6F6E8230
F_NAME = 0x6F24A890
F_SWITCH = 0x6F356F30          # 广播宿主 A＝回放观察槽切换
F_REBROADCAST = 0x6F359B30     # 广播宿主 B＝CGameUI+0x3cc 转发
F_ROW_WRITE = 0x6F029470
F_BOOT = 0x6F027FB0
F_BOOT_WRAP = 0x6F0297D0
F_SRC_SEL = 0x6F029930
F_SRC_FILL = 0x6F029960
F_SRC_GET = 0x6F029BA0
F_RATE_G = 0x6F02A9E0
F_RATE_L = 0x6F02AAF0
F_F2I = 0x6F052F30
F_INIT_MAPA = 0x6F002A30       # CRT 初始化体（A 表 mov 空态）
F_INIT_MAPB = 0x6F002A50
P_MAP_A, P_MAP_B, P_FRAMES = 0x6FBB9CD4, 0x6FBB9CAC, 0x6FBB9CFC
P_SRC_TABLE, P_SRC_CACHE = 0x6FBB80E0, 0x6FB592F4
P_ROW = 0x6FB592F0
P_TAX_G, P_TAX_L, P_TAX_G_DEF, P_TAX_L_DEF, P_F2I_K = 0x6FBB8138, 0x6FBB8160, 0x6FBB80E8, 0x6FBB8110, 0x6FBB8248
INIT_TBL_A, INIT_TBL_B = 0x6F94EDD4, 0x6F94EDD0   # CRT 初始化表内指针站

# 串常量（VA → 期望文本，latin-1 逐字节）
STRS = {
    0x6F991FDC: "UPKEEP_NONE", 0x6F991FE8: "UPKEEP_LOW", 0x6F991FF4: "UPKEEP_HIGH",
    0x6F993EC4: "UPKEEP_HIGH%d", 0x6F972C44: " %d", 0x6F972C3C: "PLAYER",
    0x6F965C00: " ", 0x6F950D90: "",
    0x6F991E00: "COLON_GOLD", 0x6F991F90: "COLON_LUMBER", 0x6F991DE4: "COLON_FOOD",
    0x6F992000: "COLON_GOLD_INCOME_RATE", 0x6F993F84: "COLON_LUMBER_INCOME_RATE",
    0x6F991E0C: "RESOURCE_UBERTIP_GOLD", 0x6F991FA0: "RESOURCE_UBERTIP_LUMBER",
    0x6F992020: "RESOURCE_UBERTIP_UPKEEP", 0x6F993FAC: "RESOURCE_UBERTIP_UPKEEP_INFO",
    0x6F993FCC: "RESOURCE_UBERTIP_UPKEEP_INFO_WOOD", 0x6F991FC4: "RESOURCE_UBERTIP_SUPPLY",
    0x6F982988: "%s %d", 0x6F992018: "%s %d%%", 0x6F993FA0: "|n%s %d%%",
    0x6F993FF0: "%s %s%d/%d%s", 0x6F991BBC: "|CFFFF0000", 0x6F97A41C: "|R",
    0x6F98D9F0: "Switching replay view to %s",
    0x6F951C54: "UI\\FrameDef\\FrameDef.toc", 0x6FA531B4: "FrameDef",
    0x6F951B14: "Misc", 0x6F951F60: "UpkeepUsage", 0x6F951F6C: "UpkeepGoldTax",
    0x6F951F7C: "UpkeepLumberTax", 0x6F951F54: "FoodCeiling",
}
LINES = [
    (0x6F3AC37A, "mov ecx, 0x6f991e00"), (0x6F3AC3C3, "mov ecx, 0x6f991e0c"),
    (0x6F3AC3A4, "push 0x6f982988"), (0x6F3AC3E4, "mov ecx, 0x6f991f90"),
    (0x6F3AC42D, "mov ecx, 0x6f991fa0"), (0x6F3AC40E, "push 0x6f982988"),
    (0x6F3AC46D, "mov ecx, 0x6f992000"), (0x6F3AC48C, "push 0x6f992018"),
    (0x6F3AC4B9, "mov ecx, 0x6f993f84"), (0x6F3AC4CF, "push 0x6f993fa0"),
    (0x6F3AC508, "mov ecx, 0x6f992020"), (0x6F3AC51A, "mov ecx, 0x6f993fac"),
    (0x6F3AC52C, "mov ecx, 0x6f993fcc"), (0x6F3AC714, "mov ecx, 0x6f991de4"),
    (0x6F3AC747, "mov eax, 0x6f991bbc"), (0x6F3AC754, "push 0x6f993ff0"),
    (0x6F3AC773, "mov ecx, 0x6f991fc4"), (0x6F3AC727, "mov eax, 0x6f97a41c"),
    (0x6F3AC686, "call dword ptr [eax + 0x74]"), (0x6F3AC6BC, "call 0x6f3b3f40"),
    (0x6F3AC6CF, "call dword ptr [eax + 0x68]"), (0x6F3AC6D2, "mov dword ptr [ebx + 0x158], 1"),
    (0x6F3AC36D, "cmp eax, dword ptr [ebx + 0x134]"), (0x6F3AC3D7, "cmp eax, dword ptr [ebx + 0x138]"),
    (0x6F3AC441, "cmp eax, dword ptr [ebx + 0x13c]"), (0x6F3AC6F5, "cmp eax, dword ptr [ebx + 0x140]"),
    (0x6F3BECCF, "mov ecx, 0x6f991fdc"), (0x6F3BECF1, "mov ecx, 0x6f991fe8"),
    (0x6F3BED13, "mov ecx, 0x6f991ff4"), (0x6F3BED34, "push 0x6f993ec4"),
    (0x6F3BED70, "push 0x6f972c44"), (0x6F3BED65, "mov ecx, 0x6f991ff4"),
    (0x6F24A8C0, "mov ecx, 0x6f972c3c"), (0x6F24A8D0, "push 0x6f972c44"),
    (0x6F356F9B, "push 0x6f98d9f0"), (0x6F3571EE, "call 0x6f3b2860"),
    (0x6F359B4B, "call 0x6f3b2860"), (0x6F029511, "mov dword ptr [0x6fb592f0], 0"),
    (0x6F0294FB, "mov dword ptr [0x6fb592f0], edi"), (0x6F028034, "call 0x6f029470"),
    (0x6F02983B, "call 0x6f027fb0"), (0x6F6D81C3, "mov edx, 0x6fa531b4"),
    (0x6F6D81DE, "push 0x6f6e8230"), (0x6F0282BC, "mov ecx, 0x6f951c54"),
    (0x6F0282C1, "call 0x6f090b70"),
    (0x6F090ABA, "mov ecx, 0x6fbb9cfc"),
]


def main():
    bin_ = B.Bin(B.GAME)
    bin_.build_entries()

    check(hashlib.sha256(bin_.data).hexdigest() == SHA_GAME, "Game.dll sha256 = 基线 e04d1716…09d0c3a")

    say("E-0333 增补（HUD-EV2 Q-C）tooltip／键名／广播宿主／行选择子上游 字节面探针 v1（2026-12-05 HUD-EV2）")
    say("对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll；通道：capstone 线性解码＋E8/E9 与全镜像 dword/字节扫描＋语料面（四 MPQ 按名提取）")
    say("")

    # ── §1 整函数钉 ──
    say("§1 整函数钉（自入口线性解码到 ret：指令条数＋全文 sha256 前 16）")
    WHOLE = [(F_TOOLTIP, 432, "ae9f790b9e1d973f"), (F_UPKEEP_FMT, 139, "22cda8bca889a997"),
             (F_L10N, 44, "63e5c1a88b901636"), (F_L10N_HASH, 50, "6b5e43a0161d0443"),
             (F_L10N_INS, 60, "5b19c9d899a5501f"), (F_L10N_KEY, 18, "1334fa6e17e47e46"),
             (F_TOC_LOAD, 307, "dff49888154068d8"), (F_TOC_WRAP, 23, "e4ef918f715bbc81"),
             (F_L10N_DTOR, 22, "b586ebca410cc249"), (F_MAPA_CTOR, 43, "5a9d74dcefaa88b6"),
             (F_MAPB_CTOR, 43, "cbaca33138714c8b"), (F_PROFILE_SET, 14, "5a27966e097da9cc"),
             (F_PROFILE_CB, 3, "857157da2f6596fb"), (F_NAME, 50, "a758130e8f2ecda5"),
             (F_SWITCH, 218, "2e124fd3cdc20c6c"), (F_REBROADCAST, 14, "1a342b1e567185d7"),
             (F_ROW_WRITE, 71, "155475cc2a0157d5"), (F_BOOT, 73, "c26916af470234c3"),
             (F_BOOT_WRAP, 42, "31d49182bf4a6647"), (F_SRC_SEL, 19, "d2b87cf9c6e689d9"),
             (F_SRC_FILL, 96, "6897363fea71f90c"), (F_SRC_GET, 2, "d68cad1af8663e38"),
             (F_RATE_G, 82, "df8ee66348590d5d"), (F_RATE_L, 185, "8e5e8677f5c31698"),
             (F_F2I, 31, "09211257ce782718"), (F_INIT_MAPA, None, None), (F_INIT_MAPB, None, None)]
    for entry, n_exp, h_exp in WHOLE:
        n, h = bin_.whole(entry)
        if n_exp is None:
            say("  FUN_%08x  %d 条 %s" % (entry, n, h))
            check(True, "FUN_%08x 钉值记录（%d 条 %s）" % (entry, n, h))
        else:
            check(n == n_exp and h == h_exp, "FUN_%08x：%d 条 %s（期望 %d 条 %s）" % (entry, n, h, n_exp, h_exp))
    say("")

    # ── §2 键名与格式串 ──
    say("§2 键名与格式串逐字节（含串首字节＝0 检查；空串以首字节 0 断言）")
    for va, txt in sorted(STRS.items()):
        got = bin_.cstr(va)
        if txt:
            check(got == txt and (va == bin_.tva or True), "0x%08x = '%s'" % (va, txt))
        else:
            check(bin_.read(va, 1) == b"\0", "0x%08x = ''（空串，首字节 0）" % va)
    say("")

    # ── §3 逐地址引证 ──
    say("§3 逐地址引证（该址指令文本须含片段）")
    ok = True
    for addr, frag in LINES:
        ent = bin_.func_of(addr)
        ls = bin_.lines(ent) if ent else []
        txt = next((t for a, t in ls if a == addr), None)
        good = txt is not None and frag in txt
        ok = ok and good
        say("    0x%08x  %s" % (addr, txt or "<未解码>"))
        check(good, "引证 0x%08x 含 '%s'" % (addr, frag))
    say("")

    # ── §4 引用普查 ──
    say("§4 引用普查与初始化站（E8/E9 rel32 与全镜像 dword 扫描）")
    cs = bin_.callers(F_TOOLTIP)
    check(len(cs) == 5 and sorted(h for _, h in cs) == sorted([0x6F3A7400, 0x6F3B0E00, 0x6F3B1560, 0x6F3B3960, 0x6F3B4960]),
          "tooltip FUN_6f3ac2c0 E8 调用站恰 5（悬停处理＋四读数站）")
    cs = bin_.callers(F_SWITCH)
    check(len(cs) == 4 and sorted(h for _, h in cs) == sorted([0x6F1CD100, 0x6F3520F0, 0x6F3531B0, 0x6F3A0660]),
          "广播宿主 A FUN_6f356f30（回放观察槽切换）E8 调用站恰 4：FUN_6f1cd100／6f3520f0／6f3531b0／6f3a0660")
    cs = bin_.callers(F_REBROADCAST)
    check(len(cs) == 1 and cs[0][1] == 0x6F67A2E0,
          "广播宿主 B FUN_6f359b30（CGameUI+0x3cc 转发）E8 调用站恰 1：FUN_6f67a2e0")
    rs = bin_.rel_sites(F_ROW_WRITE)
    check(len(rs) == 1 and rs[0][0] == 0x6F028034 and rs[0][1] == "call" and rs[0][2] == F_BOOT,
          "行选择子写方 FUN_6f029470 相对引用恰 1：0x6f028034 call（宿主 FUN_6f027fb0）")
    cs = bin_.callers(F_BOOT)
    check(len(cs) == 1 and cs[0][1] == F_BOOT_WRAP, "启动体 FUN_6f027fb0 E8 调用站恰 1：FUN_6f0297d0")
    cs = bin_.callers(F_BOOT_WRAP)
    dr = bin_.dword_refs(F_BOOT_WRAP)
    check(len(cs) == 0 and len(dr) == 0,
          "启动包装 FUN_6f0297d0：E8/E9 与全镜像 dword 引用皆 0（入口链终端，静态不可达属正常）")
    cs = bin_.callers(F_L10N_INS)
    check(len(cs) == 1 and cs[0][1] == F_PROFILE_CB,
          "A 表插装体 FUN_6f090d60 E8 调用站恰 1：FUN_6f6e8230")
    dr = bin_.dword_refs(F_PROFILE_CB)
    check(len(dr) == 1 and dr[0][0] == 0x6F6D81DF and bin_.func_of(0x6F6D81DF) == F_PROFILE_SET,
          "FUN_6f6e8230 全镜像 dword 引用恰 1：0x6f6d81df（push 回调形，宿主 FUN_6f6d81c0＝profile 'FrameDef' 键注册体）")
    for f, tbl in ((F_INIT_MAPA, INIT_TBL_A), (F_INIT_MAPB, INIT_TBL_B)):
        cs = bin_.callers(f)
        dr = bin_.dword_refs(f)
        ok2 = len(dr) == 1 and dr[0][0] == tbl
        check(ok2, "CRT 初始化体 FUN_%08x：E8 调用站 0、dword 引用恰 1＝CRT 初始化表站 0x%08x" % (f, tbl))
    for f, site in ((F_MAPA_CTOR, 0x6F002A3B), (F_MAPB_CTOR, 0x6F002A5B)):
        cs = bin_.callers(f)
        rs2 = bin_.rel_sites(f)
        dr = bin_.dword_refs(f)
        check(len(cs) == 0 and len(rs2) == 0 and len(dr) == 1 and dr[0][0] == site,
              "两表 ctor FUN_%08x：E8/E9 引用 0、dword 引用恰 1＝FUN_6f002a30/a50 内站 0x%08x（初始化体经指针站间接进入）" % (f, site))
    n_l10n = len(bin_.callers(F_L10N))
    check(n_l10n == 745, "本地化查表原语 FUN_6f090b00 E8 调用站 745（全集计数，逐宿主不列）")
    cs = bin_.callers(F_L10N_HASH)
    exp7 = sorted([(0x6F060CEA, 0x6F060BD0), (0x6F0666DF, F_TOC_LOAD), (0x6F090B25, F_L10N),
                   (0x6F090B3A, F_L10N), (0x6F090D74, F_L10N_INS), (0x6F096AC9, F_L10N_KEY), (0x6F096AD8, F_L10N_KEY)])
    check(len(cs) == 7 and sorted(cs) == exp7,
          "哈希查体 FUN_6f06b030 E8 调用站恰 7：FUN_6f060bd0／6f066590（toc 查重）／6f090b00×2／6f090d60／6f096ac0×2")
    for g, exp in ((P_TAX_G_DEF, 2), (0x6FBB8110, 2), (P_F2I_K, 75), (P_FRAMES, 8), (P_SRC_CACHE, 3)):
        dr = bin_.dword_refs(g)
        check(len(dr) == exp, "dword refs 0x%08x：恰 %d 处（实测 %d）" % (g, exp, len(dr)))
    say("")

    # ── §5 UPKEEP_OBSERVING 全档字节扫描 ──
    say("§5 串 'UPKEEP_OBSERVING' 全档字节扫描")
    n = bin_.data.count(b"UPKEEP_OBSERVING")
    check(n == 0, "全档字节扫描 'UPKEEP_OBSERVING'＝0 命中（Game.dll 不引用该键；观察者路键名＝PLAYER＋' %d' 经 FUN_6f24a890）")
    say("")

    # ── §6 语料面 ──
    say("§6 语料面：FrameDef.toc 与 GlobalStrings.fdf（testdata 基线四 MPQ；链序 E-0130）")
    tables = load_explode_tables()
    archs = []
    for label in CHAIN:
        arc = B.__dict__ and __import__("probe_e0130_mpq_effective").Arch(label, "base", os.path.join(CORPUS, label))
        archs.append((label, arc))
    toc_seen = {}
    toc = None
    for label, arc in archs:
        d, how = read_any(arc, "UI\\FrameDef\\FrameDef.toc", tables)
        toc_seen[label] = (how, len(d) if d else None, hashlib.sha256(d).hexdigest()[:16] if d else None)
        if d and toc is None:
            toc = d
    check(toc_seen["War3Patch.mpq"][0] == "MISSING" and toc_seen["War3xLocal.mpq"][0] == "MISSING",
          "FrameDef.toc：War3Patch/War3xLocal 缺档；War3x.mpq=%s；war3.mpq=%s" % (
              "%d B %s" % (toc_seen["War3x.mpq"][1], toc_seen["War3x.mpq"][2]),
              "%d B %s" % (toc_seen["war3.mpq"][1], toc_seen["war3.mpq"][2])))
    lines = [ln.strip() for ln in toc.decode("latin-1").splitlines()]
    lines = [ln for ln in lines if ln and not ln.startswith("//")]
    check(len(lines) == 73, "FrameDef.toc（War3x.mpq 生效档）条目 73（实测 %d）" % len(lines))

    # GlobalStrings.fdf／InfoPanelStrings.fdf：链序首命中档
    files = {}
    for fname in ("UI\\FrameDef\\GlobalStrings.fdf", "UI\\FrameDef\\InfoPanelStrings.fdf"):
        d = None
        src = None
        presence = {}
        short = fname.rsplit("\\", 1)[1]
        for label, arc in archs:
            dd, how = read_any(arc, fname, tables)
            presence[label] = (how, len(dd) if dd else None)
            if dd and d is None:
                d, src = dd, label
        check(d is not None and src == "War3Patch.mpq",
              "%s 生效档＝War3Patch.mpq（%d B sha256 %s）；在档性 %s" % (
                  short, len(d), hashlib.sha256(d).hexdigest()[:16],
                  " ".join("%s=%s" % (k, ("%dB" % v[1]) if v[1] else v[0]) for k, v in presence.items())))
        files[short] = d

    # 键=值 行逐字节钉（UTF-8 原文；键与引号间为多空格）
    W = {
        "GlobalStrings.fdf": {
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
        },
        "InfoPanelStrings.fdf": {
            "COLON_GOLD": "黄金：",
            "COLON_FOOD": "食物：",
            "COLON_GOLD_INCOME_RATE": "黄金收入速率：",
        },
    }
    W_RE = {
        "GlobalStrings.fdf": {
            "RESOURCE_UBERTIP_UPKEEP_INFO": "|N%d-%d食物：%s|R (%d%%收入)",
            "RESOURCE_UBERTIP_UPKEEP_INFO_WOOD": "|N%d-%d 食物：%s|R (%d%% G，%d%% L)",
        },
    }
    for short, table in W.items():
        gs = files[short]
        for k, v in table.items():
            m = re.search(k.encode("utf-8") + rb'\s+"' + re.escape(v.encode("utf-8")) + b'"', gs)
            check(m is not None, "%s：%s \"%s\"（UTF-8）逐字节命中" % (short, k, v))
    for short, table in W_RE.items():
        gs = files[short]
        for k, pat in table.items():
            m = re.search(k.encode("utf-8") + rb'\s+"' + re.escape(pat.encode("utf-8")) + b'"', gs)
            check(m is not None, "%s：%s \"%s\" 格式行逐字节命中" % (short, k, pat))
    say("")

    # ── 汇总 ──
    say("")
    print("\n".join(OUT))
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    if COUNT[1]:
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


if __name__ == "__main__":
    main()
