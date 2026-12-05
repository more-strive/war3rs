#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333_minimap_static.py — E-0333 对局小地图（CMinimap）字节面探针 v1（2026-12-05 HUD-EV 取证窗 Q2）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线 e04d1716…09d0c3a）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。通道类 Bin（capstone 线性解码、入口表、E8／E9 rel32 与全镜像 dword 扫描、
RTTI／虚表读取）复用 probe_e0333_hudres_static；换算式的执行台对拍见 probe_e0333_minimap_emu.py。
用法：python -I probe_e0333_minimap_static.py [--write | --check | --gen]（语义同 hudres_static）。
"""
import hashlib
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_e0333_hudres_static as hs  # noqa: E402
from probe_e0333_hudres_static import Bin, say, check, GAME  # noqa: E402

SUMMARY = os.path.join(hs.ROOT, "evidence", "summaries", "e0333-minimap-static.txt")

# ═══════════════════ 地址（Game.dll 首选基址） ═══════════════════
VT_MINIMAP = 0x6F99244C
F_CTOR, F_DTOR, F_CLEANUP = 0x6F382140, 0x6F38AC20, 0x6F3913B0
F_SLOT28, F_UPDATE, F_DRAW = 0x6F0A22B0, 0x6F3A45A0, 0x6F3A3120
F_PRESS, F_RELEASE, F_MOVE, F_SLOT68 = 0x6F3A2E10, 0x6F3A30D0, 0x6F3A2FA0, 0x6F3A2D90
F_REBUILD, F_RINGINIT = 0x6F39A680, 0x6F395480
F_PING_N, F_PINGEX_N, F_PINGWRITE = 0x6F1F1BD0, 0x6F1F1C30, 0x6F393280
F_EV_CTOR_CLICK, F_EV_CTOR_DRAG, F_EV_CTOR_BASE = 0x6F383100, 0x6F383130, 0x6F383170
F_ROUTER, F_DRAGPROC, F_PANCAM, F_PANUNIT, F_MOVECAM = 0x6F3A0920, 0x6F3A0250, 0x6F34DAA0, 0x6F34DAE0, 0x6F346440
F_CLICKPROC, F_SELECT, F_DRAGBIG = 0x6F3A4AA0, 0x6F3A76D0, 0x6F3A54F0
F_MATMUL, F_MATBUILD, F_VECXFM, F_W2S = 0x6F1A8140, 0x6F0D3340, 0x6F0D0C20, 0x6F1AB2D0
F_MAPFILE_REG, F_FOG_CB = 0x6F027FB0, 0x6F3BACC0
P_ALPHA_PERIOD = 0x6FB69BAC           # .data 浮点：alpha 脉冲周期（像内初值只记录位型，运行期写方未证）
WHOLE = (F_CTOR, F_DTOR, F_CLEANUP, F_SLOT28, F_UPDATE, F_DRAW, F_PRESS, F_RELEASE, F_MOVE, F_SLOT68, F_REBUILD, F_RINGINIT,
         F_PING_N, F_PINGEX_N, F_PINGWRITE, F_EV_CTOR_CLICK, F_EV_CTOR_DRAG, F_EV_CTOR_BASE, F_ROUTER, F_DRAGPROC, F_PANCAM,
         F_PANUNIT, F_MOVECAM, F_CLICKPROC, F_SELECT, F_DRAGBIG, F_MATMUL, F_MATBUILD, F_VECXFM, F_W2S, F_MAPFILE_REG, F_FOG_CB)
WHOLE_EXP = {                        # 入口 → (条数, sha256 前 16)——开发期由 --gen 取值
    0x6F382140: (697, '08d09aac57f9f051'),
    0x6F38AC20: (18, '660f8420737f5fa7'),
    0x6F3913B0: (84, '66e476e40011e8f5'),
    0x6F0A22B0: (21, '276b7c841ad3a104'),
    0x6F3A45A0: (252, '284ea3e3093d1282'),
    0x6F3A3120: (837, '2071ec7cf82fb960'),
    0x6F3A2E10: (106, '7db1bf3bfc6faee5'),
    0x6F3A30D0: (27, 'b5875e9428fa7a0c'),
    0x6F3A2FA0: (83, 'c5b6b6ed165e0102'),
    0x6F3A2D90: (6, '41a70722407779ae'),
    0x6F39A680: (982, '697161bb12fab044'),
    0x6F395480: (380, '86f1482ebd329347'),
    0x6F1F1BD0: (28, 'a7a9a3537e36fd05'),
    0x6F1F1C30: (41, '571e93a613446ad4'),
    0x6F393280: (181, 'c331d721a19dfcf0'),
    0x6F383100: (8, '8d5a11d0441fa4dc'),
    0x6F383130: (8, '161034c32fb9d541'),
    0x6F383170: (7, 'cc79f072b3171bb7'),
    0x6F3A0920: (56, 'e9d4ed845e5f2aec'),
    0x6F3A0250: (25, '9ff743bc39230e25'),
    0x6F34DAA0: (20, '4f185a386301688f'),
    0x6F34DAE0: (51, 'f379c86871cccc1e'),
    0x6F346440: (121, 'a8fadda886cef925'),
    0x6F3A4AA0: (25, 'efc53b7ed4b50575'),
    0x6F3A76D0: (15, '88c6eabe6ea28dea'),
    0x6F3A54F0: (19, '51536a654b779e77'),
    0x6F1A8140: (93, '2eab642383e8c481'),
    0x6F0D3340: (14, '8da5ff9036ef4cd6'),
    0x6F0D0C20: (36, 'b4641bad8e7f9256'),
    0x6F1AB2D0: (35, 'a304e83796265713'),
    0x6F027FB0: (73, 'c26916af470234c3'),
    0x6F3BACC0: (18, '77df4da7cf8180f7'),
}
# 逐地址引证（址, 指令文本须含片段）
CITES = (
    (0x6F382178, r"\[edi\], 0x6f99244c"), (0x6F34AA1D, "call 0x6f382140"),
    (0x6F3A3236, r"\[edi \+ 0x75c\]"), (0x6F3A323E, r"\[edi \+ 0x750\]"), (0x6F3A325E, r"\[edi \+ 0x768\]"), (0x6F3A326E, r"\[edi \+ 0x754\]"),
    (0x6F3A328A, r"\[edi \+ 0x76c\]"), (0x6F3A329A, r"\[edi \+ 0x758\]"), (0x6F3A32AA, r"\[edi \+ 0x770\]"),
    (0x6F3932DE, r"\[ebp \+ 0xc\]"), (0x6F3932E6, r"\[ebp \+ 8\]"), (0x6F3932EB, r"\[ebx \+ 0x75c\]"), (0x6F3932F3, r"\[ebx \+ 0x750\]"),
    (0x6F3932FB, r"\[ebx \+ 0x754\]"), (0x6F393303, r"\[ebx \+ 0x758\]"), (0x6F393332, r"\[ebx \+ 0x768\]"), (0x6F39334A, r"\[ebx \+ 0x76c\]"),
    (0x6F393359, r"\[ebx \+ 0x770\]"), (0x6F393361, r"\[ecx \+ 8\], xmm5"), (0x6F39336E, r"\[ecx \+ 0x10\], eax"), (0x6F39337C, r"\[edi \+ esi\*8 \+ 0x10\], 0"),
    (0x6F393384, r"\[ebx \+ 0x644\]"), (0x6F39338C, "comiss xmm1, xmm0"), (0x6F393397, "ja 0x6f3933a6"), (0x6F39338F, r"\[ebx \+ 0x64c\]"),
    (0x6F393399, "comiss xmm0, xmm2"), (0x6F39339C, "jbe 0x6f3933a3"), (0x6F3933A6, r"\[ebx \+ 0x648\]"), (0x6F3933AE, "comiss xmm0, xmm3"),
    (0x6F3933B9, "ja 0x6f3933c8"), (0x6F3933B1, r"\[ebx \+ 0x650\]"), (0x6F3933BB, "comiss xmm3, xmm2"), (0x6F3933BE, "jbe 0x6f3933c5"),
    (0x6F3933CB, r"\[ecx \+ 8\], xmm0"), (0x6F3933D0, r"\[edi \+ esi\*8 \+ 0xc\], xmm1"), (0x6F3933D6, r"\[edi \+ esi\*8 \+ 0x20\], 1"),
    (0x6F3A2EBF, r"\[esi \+ 0x738\]"), (0x6F3A2ECA, r"\[edi \+ 0x28\]"), (0x6F3A2ECF, r"\[esi \+ 0x72c\]"), (0x6F3A2ED7, r"\[edi \+ 0x24\]"),
    (0x6F3A2EE0, r"\[esi \+ 0x73c\]"), (0x6F3A2EED, r"\[esi \+ 0x744\]"), (0x6F3A2EF5, r"\[ebp \+ 8\], xmm3"), (0x6F3A2EFA, r"\[esi \+ 0x730\]"),
    (0x6F3A2F0B, r"\[esi \+ 0x748\]"), (0x6F3A2F13, r"\[ebp - 0x10\], xmm3"), (0x6F3A2F18, "call 0x6f383100"), (0x6F3A2F28, r"\[ebp - 0x1c\], eax"),
    (0x6F3A2F2D, r"\[ebp - 0x18\], xmm0"), (0x6F3A2F41, r"\[ebp - 0x14\], xmm0"), (0x6F3A2F46, r"call dword ptr \[eax \+ 0x10\]"),
    (0x6F3A2E61, r"\[esi \+ 0x608\]"), (0x6F3A2E71, r"\[esi \+ 0x60c\], eax"), (0x6F3A2E77, "call 0x6f0bc8d0"), (0x6F3A2E7C, "push 0x10064"),
    (0x6F3A2E83, "call 0x6f0566d0"), (0x6F3A2E90, r"\[esi \+ 0x604\]"), (0x6F3A2EB2, "call 0x6f343250"), (0x6F3A2F4B, "cmp edi, 1"), (0x6F3A2F58, r"\[esi \+ 0x60c\], 0"),
    (0x6F3A301B, r"\[esi \+ 0x72c\]"), (0x6F3A3023, r"\[esi \+ 0x738\]"), (0x6F3A302B, r"\[edi \+ 0x24\]"), (0x6F3A3033, r"\[edi \+ 0x28\]"),
    (0x6F3A3038, "0x10065"), (0x6F3A303F, r"\[esi \+ 0x730\]"), (0x6F3A3053, "0x6f992578"), (0x6F3A305A, r"\[esi \+ 0x73c\]"), (0x6F3A3067, r"\[esi \+ 0x744\]"),
    (0x6F3A3073, r"\[esi \+ 0x748\]"), (0x6F3A3081, r"\[esi \+ 0x60c\]"), (0x6F3A308F, r"\[ebp - 0x14\], xmm4"), (0x6F3A3094, r"\[ebp - 0x10\], xmm3"),
    (0x6F3A3099, r"call dword ptr \[eax \+ 0x10\]"), (0x6F3A2FEE, r"\[esi \+ 0x60c\], 0"),
    (0x6F3A34B5, r"\[edi \+ 0x75c\]"), (0x6F3A34BF, r"\[edi \+ 0x750\]"), (0x6F3A34C7, r"\[ebp - 0xe8\]"), (0x6F3A34D9, r"\[ebp - 0xe4\]"),
    (0x6F3A34E7, r"\[edi \+ 0x760\]"), (0x6F3A350D, r"\[edi \+ 0x754\]"), (0x6F3A3515, r"\[ebp - 0xe8\]"), (0x6F3A351D, r"\[ebp - 0x104\]"),
    (0x6F3A3525, r"\[edi \+ 0x760\]"), (0x6F3A3539, r"\[ebp - 0x108\]"), (0x6F3A3541, r"\[edi \+ 0x768\]"), (0x6F3A3549, r"\[ebp - 0x104\]"),
    (0x6F3A3551, r"\[edi \+ 0x76c\]"), (0x6F3A355D, r"\[edi \+ 0x754\]"), (0x6F3A3565, r"\[ebp - 0x108\]"), (0x6F3A356D, r"\[edi \+ 0x768\]"),
    (0x6F3A3579, "0x6f950d88"), (0x6F3A3581, "subss xmm5, xmm2"), (0x6F3A358D, "mulss xmm5, xmm0"), (0x6F3A3591, "subss xmm4, xmm1"),
    (0x6F3A3598, "0x6f95a590"), (0x6F3A359F, "mulss xmm4, xmm0"), (0x6F3A35B4, r"\[edi \+ 0x584\], xmm0"), (0x6F3A35CF, r"\[edi \+ 0x590\], xmm2"),
    (0x6F3A35F0, r"\[edi \+ 0x59c\], xmm0"), (0x6F3A3611, r"\[edi \+ 0x5a8\], xmm5"),
    (0x6F3A377D, r"\[edi \+ 0x404\]"), (0x6F3A3785, "0x6fb69bac"), (0x6F3A378D, "comiss xmm1, xmm2"), (0x6F3A3796, "jbe 0x6f3a37a6"),
    (0x6F3A3798, "0x6f95ad98"), (0x6F3A37A0, "subss xmm0, xmm1"), (0x6F3A37A9, "divss xmm0, xmm2"), (0x6F3A37B0, "0x6f9641c0"),
    (0x6F3A37B8, "0x6f95d80c"), (0x6F3A37C0, "cvttss2si eax, xmm0"), (0x6F3A37C4, "movzx eax, al"), (0x6F3A37C7, "shl eax, 0x18"),
    (0x6F3A45DA, r"\[edi \+ 0x404\]"), (0x6F3A461D, "call 0x6f0a2300"), (0x6F3A4647, r"\[eax \+ 0xe4\]"), (0x6F3A47CB, "call 0x6f3b89f0"), (0x6F3A47E7, "call 0x6f0e38a0"),
    (0x6F3A31BA, r"\[edi \+ 0xb0\], 3"), (0x6F3A31D4, r"\[edi \+ 0x1cc\]"), (0x6F3A361F, "call 0x6f0e38e0"), (0x6F3A3648, "call 0x6f197840"), (0x6F3A3778, "call 0x6f197840"),
    (0x6F3A38E5, "call 0x6f1ab2d0"), (0x6F3A38F5, "call 0x6f0e3540"), (0x6F3A3940, r"\[edi \+ 0x7c4\]"), (0x6F3A3A6B, "call 0x6f197840"),
    (0x6F39ACE3, r"\[esi \+ 0x72c\], xmm0"), (0x6F39AD2B, r"\[esi \+ 0x750\], xmm0"), (0x6F39AD5F, r"\[esi \+ 0x774\], xmm0"), (0x6F39AEF7, r"\[edi \+ 0x798\], xmm0"), (0x6F39AC28, "call 0x6f0d3340"),
    (0x6F39AC5C, "call 0x6f0d3340"), (0x6F39AC8E, "call 0x6f0d3340"), (0x6F39AF5D, "0x6f951d9c"), (0x6F39AF41, "call 0x6f6fe6d0"), (0x6F39AF69, "call 0x6f6fea00"),
    (0x6F38310C, "0x10064"), (0x6F3A0290, "call 0x6f398520"), (0x6F3A0297, "call 0x6f34daa0"), (0x6F34DAD6, "call 0x6f346440"),
)
STRS = {0x6F951D8C: "war3mapMap.blp", 0x6F951D9C: "war3mapMap.tga", 0x6F992C08: "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CMinimap.cpp",
        0x6F992C54: "MapPing", 0x6F98B894: "PingColor", 0x6F98B8A0: "PingAttackColor", 0x6F992B1C: "MinimapIndicator", 0x6F992B30: "MinimapWaypoint",
        0x6F992B40: "MinimapCreepCamp", 0x6F992B54: "MinimapCreepCampTough", 0x6F967058: "CameraMargins", 0x6F98C4F8: "CGameUI.cpp"}
CONSTS = {0x6F950D84: 0x00000000, 0x6F950D88: 0x3F000000, 0x6F950D8C: 0x3F800000, 0x6F95AD98: 0x40000000, 0x6F951E30: 0x7F800000,
          0x6F98E014: 0xFF800000, 0x6F994ED0: 0x43800000, 0x6F95BE1C: 0x3C23D70A, 0x6F9641C0: 0x42FE0000, 0x6F95D80C: 0x43000000,
          0x6F95FE7C: 0x40400000, 0x6F95D544: 0x3FC00000, 0x6F95A590: 0x80000000}
JT_SHA = "REPLACE_JT"


def sec_identity(b):
    got = hashlib.sha256(b.data).hexdigest()
    check(got == hs.GAME_SHA, "Game.dll sha256 = %s" % got)


def sec_vtable(b):
    say("")
    say("§1 虚表与 RTTI")
    slots = b.vt_slots(VT_MINIMAP)
    keys = {0x04: F_DTOR, 0x28: F_SLOT28, 0x2C: F_UPDATE, 0x30: F_DRAW, 0x38: F_PRESS, 0x3C: F_RELEASE, 0x40: F_MOVE, 0x68: F_SLOT68, 0xE4: F_REBUILD}
    say("  .?AVCMinimap@@ vt 0x%08x %d 槽：%s" % (VT_MINIMAP, len(slots), " ".join("+0x%02x=%08x" % (4 * i, v) for i, v in enumerate(slots) if 4 * i in keys or 4 * i < 0x08)))
    ok = b.vtable_name(VT_MINIMAP) == ".?AVCMinimap@@" and all(slots[o // 4] == f for o, f in keys.items())
    check(ok, "CMinimap 虚表 0x%08x：%d 槽；%s" % (VT_MINIMAP, len(slots), "、".join("+0x%02x=FUN_%08x" % (o, f) for o, f in keys.items())))
    for fn, off in ((F_UPDATE, 0x2C), (F_DRAW, 0x30), (F_PRESS, 0x38), (F_RELEASE, 0x3C), (F_MOVE, 0x40), (F_SLOT68, 0x68), (F_REBUILD, 0xE4)):
        st, refs = b.rel_sites(fn), b.dword_refs(fn)
        check(not st and refs == [(VT_MINIMAP + off, ".rdata")],
              "槽 +0x%02x FUN_%08x：无 E8／E9；dword 引用恰虚表槽 ⇒ 只经虚表派发进入" % (off, fn))


def sec_whole(b):
    say("")
    say("§2 整函数钉（自入口线性解码到 ret 或在册跳转表基址：指令条数＋全文 sha256 前 16 位）")
    bad = []
    for ent in WHOLE:
        n, h = b.whole(ent)
        if WHOLE_EXP.get(ent) != (n, h):
            bad.append((ent, n, h))
        say("  FUN_%08x %4d 条 %s" % (ent, n, h))
    check(not bad, "%d 体整函数钉与在档期望逐项相同%s" % (len(WHOLE), "" if not bad else " 不符=%r" % bad[:4]))


def sec_cites(b):
    say("")
    say("§3 逐地址引证（该址指令文本须含片段；指令全文见整函数钉）")
    bad = []
    for addr, frag in CITES:
        ins = b.ins_at(addr)
        txt = ins[1] if ins else None
        if txt is None or not re.search(frag, txt):
            bad.append((addr, frag, txt))
        else:
            say("    0x%08x  %s" % (addr, txt))
    check(not bad, "%d 条逐地址引证全部命中%s" % (len(CITES), "" if not bad else " 未中=%r" % bad[:6]))


def sec_census(b):
    say("")
    say("§4 引用普查与负结论（E8／E9 rel32 与全镜像字节扫描）")
    for fn, label, va, name in ((F_PING_N, "PingMinimap 原生 FUN_6f1f1bd0", 0x6F1EDD2C, "PingMinimap"), (F_PINGEX_N, "PingMinimapEx 原生 FUN_6f1f1c30", 0x6F1EDD40, "PingMinimapEx")):
        st, refs = b.rel_sites(fn), b.dword_refs(fn)
        code = b.read(va - 6, 10)
        ins = ["%08x %s %s" % (i.address, i.mnemonic, i.op_str) for i in b.md.disasm(code, va - 6)]
        got = b.cstr(b.u32(va - 5)) if code[0] == 0xBA and code[5] == 0xB9 else None
        say("    %s：dword 引用 0x%08x（.text）；两邻指令：%s" % (label, va, "；".join(ins)))
        check(not st and refs == [(va, ".text")] and code[0] == 0xBA and code[5] == 0xB9 and got == name,
              "%s：无 E8／E9；dword 引用恰 1 处＝原生注册序列「mov edx, 串 %s」＋「mov ecx, 本函数」＋call（0x%08x）⇒ 只经原生表进入" % (label, name, va))
    cs = sorted({h for a, h in b.callers(F_PINGWRITE)})
    for a, h in b.callers(F_PINGWRITE):
        say("    ping 写入调用站 0x%08x 宿主 FUN_%s" % (a, "%08x" % h if h else "?"))
    check(cs == [0x6F1F1BD0, F_PINGEX_N, 0x6F2511D0, 0x6F35A010], "ping 写入 FUN_6f393280 的 E8 调用站宿主恰四：PingMinimap、PingMinimapEx、FUN_6f2511d0、FUN_6f35a010")
    cs = b.callers(F_PANCAM)
    hosts = sorted({h for a, h in cs})
    for a, h in cs:
        say("    PanCameraTo 调用站 0x%08x 宿主 FUN_%08x" % (a, h or 0))
    check(hosts == [0x6F376D70, 0x6F376E40, F_DRAGPROC, F_CLICKPROC, 0x6F3C3040],
          "CGameUI::PanCameraTo FUN_6f34daa0 的 E8 调用站宿主恰五：FUN_6f376d70、FUN_6f376e40、拖拽处理 FUN_6f3a0250、点击处理 FUN_6f3a4aa0、FUN_6f3c3040")
    check(b.rel_sites(F_CLICKPROC) == [(0x6F3A094D, "jmp", F_ROUTER)] and not b.dword_refs(F_CLICKPROC),
          "点击处理 FUN_6f3a4aa0：唯一引用＝路由器 FUN_6f3a0920 内 E9 尾跳 0x6f3a094d，无 E8、无 dword 引用")
    cs = b.callers(F_SELECT)
    hosts = sorted({h for a, h in cs})
    say("  世界点选取 FUN_6f3a76d0：E8 调用站 %d 宿主 %s" % (len(cs), " ".join("FUN_%08x" % h for h in hosts)))
    check(F_CLICKPROC in hosts, "世界点选取 FUN_6f3a76d0 的 E8 调用站宿主含点击处理 FUN_6f3a4aa0（其余：%s）" % " ".join("FUN_%08x" % h for h in hosts if h != F_CLICKPROC))
    data = b.data
    hits = [m.start() for m in re.finditer(b"war3mapMap", data)]
    names = sorted({data[i:i + 16].split(b"\0", 1)[0].decode("latin-1") for i in hits})
    check(names == ["war3mapMap.blp", "war3mapMap.tga"], "全镜像串 \"war3mapMap\" 命中 %d 处，名集恰 {war3mapMap.blp, war3mapMap.tga}（无 .bmp）" % len(hits))
    blob = b.read(P_ALPHA_PERIOD, 4)
    say("  [0x%08x] 像内位型＝%s（%r）" % (P_ALPHA_PERIOD, blob.hex(), struct.unpack("<f", blob)[0]))
    check(b.sec(P_ALPHA_PERIOD) == ".data", "alpha 脉冲周期 [0x6fb69bac] 位于 .data（运行期值未证，执行台按输入处理）")


def sec_consts(b):
    say("")
    say("§5 串常量与浮点常量位型")
    bad = [va for va, s in STRS.items() if b.cstr(va) != s]
    check(not bad, "%d 个串常量逐字节相同（war3mapMap.blp／.tga、CMinimap.cpp 路径、MapPing、PingColor、PingAttackColor、MinimapIndicator／Waypoint／CreepCamp／CreepCampTough、CameraMargins、CGameUI.cpp）%s" % (
        len(STRS), "" if not bad else " 不符=%r" % bad))
    bad = [va for va, v in CONSTS.items() if b.u32(va) != v]
    for va, v in sorted(CONSTS.items()):
        say("  0x%08x = 0x%08x (%r)" % (va, v, struct.unpack("<f", struct.pack("<I", v))[0]))
    check(not bad, "%d 个常量位型逐 dword 相同（0.0／0.5／1.0／2.0／+inf／−inf／256.0／0.01／127.0／128.0／3.0／1.5／符号掩码）%s" % (
        len(CONSTS), "" if not bad else " 不符=%r" % bad))


def main(argv):
    b = Bin(GAME)
    if "--gen" in argv:
        for ent in WHOLE:
            n, h = b.whole(ent)
            print("    0x%08X: (%d, %r)," % (ent, n, h))
        return 0
    say("E-0333 对局小地图（CMinimap）字节面探针 v1（HUD-EV Q2，2026-12-05）")
    say("对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll；通道：capstone %s 线性解码＋E8／E9 rel32 与全镜像字节扫描（Bin 复用 hudres_static）；零 REA job、零 War3.exe 启动" % hs.capstone.__version__)
    sec_identity(b)
    sec_vtable(b)
    sec_whole(b)
    sec_cites(b)
    sec_census(b)
    sec_consts(b)
    say("")
    say("断言 %d/%d" % (hs.COUNT[0], hs.COUNT[0] + hs.COUNT[1]))
    text = "\n".join(hs.OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0333-minimap-static.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if hs.COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % hs.COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0333-minimap-static.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if hs.COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
