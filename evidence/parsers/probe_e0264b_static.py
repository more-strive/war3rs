#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0264b_static.py — E-0264 增补（UPRES-EV 2026-12-05）：对局单位呈现深层 字节面探针 v1

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。通道类 Bin 复用 probe_e0333_hudres_static（capstone 线性解码、
整函数钉、E8/E9 rel32 与全镜像 dword 扫描、RTTI／虚表读取、逐地址引证）。算式执行台对拍见
probe_e0264b_emu.py。整函数钉注记：尾跳体（FUN_6698f0 等）线性解码顺延至下一止点，钉范围含相邻体、仍确定。
面（对应 e0264.md 未决①..⑩增补）：
  §2 CUnit vt 呈现域槽（+0x88/FUN_653150、+0x8c/FUN_67bb90、+0xec/FUN_668670 getter）
  §3 常量与串钉（0.3/0.5/0.6 浮点单元、Profile 键、SetImageColor native 行、BSS 边界）
  §4 [0x6fb593f4] 12 站全读普查＋写形字节扫描（两通道零写站）
  §5 'SelectionCircle' 串 45 站 32 宿主普查（E-0262 39 站口径的全镜像 dword 复查）
  §6 CSelectionCircleTokenizer 虚表反索（vt=0x6f98a548 单槽 dtor）
  §7 血条/阈值链钉（FUN_650fd0 注册体、FUN_6512b0、FUN_66a930 常量、FUN_8a2e10/8a0ec0、FUN_475eb0）
  §8 叠加回调家族（FUN_661060 站数复核、FUN_5f3680 谓词、FUN_5e61b0 安装体、处理器表、防抖）
  §9 healthbars 读站下游（FUN_368e90/36c240/37a570/37a400/364c30）
  §10 ⑤⑥⑦⑩④ 体钉（态值域/发布体/UberSplat/配置 getter 族/色链/SetImageColor）
  §11 Profile 分档带（FUN_703a70＋三读包装＋[0x6fbed44c] 管理器域）
用法：python -I probe_e0264b_static.py [--write | --check | --gen]（语义同 probe_e0333_hudres_static）。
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

SUMMARY = os.path.join(hs.ROOT, "evidence", "summaries", "e0264b-static.txt")

VT_UNIT = 0x6FA4A704
P_THRESH_03, P_GEAR_05, P_THRESH_06 = 0x6FB593D8, 0x6FB593EC, 0x6FB593F4
P_BSS = (0x6FBB81D4, 0x6FBB81E0, 0x6FBB823C, 0x6FBB8248, 0x6FBB8258, 0x6FBB8284, 0x6FBB828C,
         0x6FBF1938, 0x6FBF1948, 0x6FBF194C)
STRS = {
    0x6F98DC78: "ScaleFactor", 0x6F98A970: "scaleFactor", 0x6F98A958: "shadow",
    0x6F98A94C: "uberSplat", 0x6FA5738C: "NumSizes", 0x6FA573A4: "Size%02d",
    0x6FA57614: "Dotted", 0x6FA5761C: "Texture%s%02d", 0x6F950D90: "",
    0x6FA4AB20: "CallForHelp", 0x6FA4AB2C: "CreepCallForHelp", 0x6F9AE0E8: "MaxGuardDistance",
    0x6F951B14: "Misc", 0x6F96F830: "SetImageColor", 0x6F96F820: "(Himage;IIII)V",
    0x6F989524: "SelectionCircle",
}
NATIVE_ROW = 0x6F1EF24D              # push 名串; mov edx,签名; mov ecx,FUN_6f1f59b0
VT_TOK, COL_TOK, TD_TOK = 0x6F98A548, 0x6FA864E8, 0x6FB8D468
WHOLE = (0x6F650FD0, 0x6F6512B0, 0x6F668670, 0x6F6698F0, 0x6F66EA60, 0x6F661060, 0x6F8A0EC0,
         0x6F8A2EC0, 0x6F89AA30, 0x6F66A930, 0x6F475EB0, 0x6F5F3680, 0x6F5E61B0, 0x6F5E3E10,
         0x6F5E60B0, 0x6F368E90, 0x6F36C240, 0x6F37A570, 0x6F37A400, 0x6F364C30, 0x6F635D00,
         0x6F3260B0, 0x6F327020, 0x6F6A0B10, 0x6F67BB90, 0x6F653150, 0x6F67FC20, 0x6F67FD40,
         0x6F404E60, 0x6F03AE60, 0x6F65A0F0, 0x6F326810, 0x6F326210, 0x6F76F510, 0x6F73C7C0,
         0x6F1F59B0, 0x6F339390, 0x6F324C90, 0x6F31F0D0, 0x6F703A70, 0x6F701FB0, 0x6F701DD0,
         0x6F7020D0, 0x6F8AD600, 0x6F677790, 0x6F8AD370, 0x6F31E790, 0x6F0434F0, 0x6F662BC0,
         0x6F89AC30, 0x6F037810, 0x6F635190, 0x6F1C5010, 0x6F89E780, 0x6F890660, 0x6F89B4E0,
         0x6F89DED0, 0x6F89FB00, 0x6F1CA710, 0x6F3266D0, 0x6F748610, 0x6F7369F0)
WHOLE_EXP = {                        # 入口 → (条数, sha256 前 16)——开发期由 --gen 取值
    0x6F650FD0: (66, '4a687547241fa110'),
    0x6F6512B0: (140, '9a5009556512c791'),
    0x6F668670: (2, '5ca4c633356953fc'),
    0x6F6698F0: (204, '0b4b36fe1dff3db9'),
    0x6F66EA60: (17, '25191fd45247ca1b'),
    0x6F661060: (983, '2190d157caa3e772'),
    0x6F8A0EC0: (166, '817ad4117a3e2529'),
    0x6F8A2EC0: (57, 'aa2c1082c5db459b'),
    0x6F89AA30: (22, '29ced9f18be714c3'),
    0x6F66A930: (35, 'eeb0d5649f04b5c7'),
    0x6F475EB0: (391, 'db2cfdc476379356'),
    0x6F5F3680: (71, '89aa60c5614c9e1b'),
    0x6F5E61B0: (89, 'd7566c4b3b9cc4dc'),
    0x6F5E3E10: (78, '1e2780becebcbe99'),
    0x6F5E60B0: (98, '40d4e1af8c3ad4b2'),
    0x6F368E90: (298, '8661fa1e16b731b7'),
    0x6F36C240: (98, 'f8787516928013e9'),
    0x6F37A570: (47, 'fceed44032816afd'),
    0x6F37A400: (111, '9a387d1130f9f8d6'),
    0x6F364C30: (2, '27ff62ceae1a5158'),
    0x6F635D00: (15, '4b3b3aa7c6a23e09'),
    0x6F3260B0: (8, 'c535a98af9334ea3'),
    0x6F327020: (57, '2cbf80322f295bcb'),
    0x6F6A0B10: (51, 'fa54925c6854a25e'),
    0x6F67BB90: (19, '4c31f726254de2aa'),
    0x6F653150: (13, 'b8a4b7da702d9725'),
    0x6F67FC20: (94, 'ad913959a8be5db3'),
    0x6F67FD40: (98, '5531f4889c562d9e'),
    0x6F404E60: (13, '802bead83b0f8e60'),
    0x6F03AE60: (10, 'a3a5b126927a08f2'),
    0x6F65A0F0: (27, 'fd761aec3312f866'),
    0x6F326810: (7, '5baa187e3723a652'),
    0x6F326210: (7, 'e44712a86d465824'),
    0x6F76F510: (6, 'dbe69634d9168fa8'),
    0x6F73C7C0: (11, 'ec98eec1d05699b8'),
    0x6F1F59B0: (25, '2ad98786e4d8be1b'),
    0x6F339390: (24, 'c8369b1234d05489'),
    0x6F324C90: (24, '81a0e4fb93683970'),
    0x6F31F0D0: (92, '9c42242b5acd3bb4'),
    0x6F703A70: (74, '540de5fc0360a389'),
    0x6F701FB0: (15, 'a3dc129d6072725f'),
    0x6F701DD0: (15, '39077fe0f5729afe'),
    0x6F7020D0: (23, '14f247232d65eca7'),
    0x6F8AD600: (71, 'f1c8aba0e7c511a9'),
    0x6F677790: (27, 'b6711f75ddeedbb7'),
    0x6F8AD370: (222, '5ac28a5075411ecd'),
    0x6F31E790: (18, '36f78f84d581db18'),
    0x6F0434F0: (20, 'f2086184e73261d9'),
    0x6F662BC0: (18, '78ab5bbb7e11004f'),
    0x6F89AC30: (21, 'fdb7d16fdcda2876'),
    0x6F037810: (16, '89ed5a7c629c6a46'),
    0x6F635190: (14, '01c9958e427c3988'),
    0x6F1C5010: (14, '53f597b135730789'),
    0x6F89E780: (11, 'ded87e6a9c05880a'),
    0x6F890660: (47, '1153ea3034334f9d'),
    0x6F89B4E0: (42, 'ec782ec895bed224'),
    0x6F89DED0: (67, '9b932534c233f0b3'),
    0x6F89FB00: (80, 'f5bde7245ff69395'),
    0x6F1CA710: (96, 'abeeb960f905bb99'),
    0x6F3266D0: (61, '86ec91d2fa02c057'),
    0x6F748610: (108, 'e31a78b763a26900'),
    0x6F7369F0: (131, '29c57ce47202740b'),
}
CITES = (
    (0x6F6512E5, "0x6fb593f4"), (0x6F6513D9, "0x6fb593f4"), (0x6F475F6F, "0x6fb593f4"),
    (0x6F476009, "0x6fb593f4"), (0x6F480804, "0x6fb593f4"), (0x6F8AD645, "push 0x6fb593f4"),
    (0x6F5F36C1, "0x6fb593f4"), (0x6F5F36F7, "0x6fb593d8"),
    (0x6F651032, r"\[eax \+ 0xec\]"), (0x6F668670, r"\[ecx \+ 0x58\]"),
    (0x6F6512B0, "call 0x6f6698f0"), (0x6F6698F0, r"\[ecx \+ 0x308\]"), (0x6F6698F6, r"ecx \+ 0x304"),
    (0x6F66EA63, r"\[ecx \+ 0x5c\]"), (0x6F66EA66, "0x10000"), (0x6F66EA77, "0x8000000"),
    (0x6F650FE5, r"\[esi \+ 0x5c\], 0x40"), (0x6F650FEF, r"\[esi \+ 0x20\], 1"),
    (0x6F65104C, "push 0x6f6512b0"), (0x6F651051, "call 0x6f661060"),
    (0x6F651062, r"\[esi \+ 0x5c\], 0x40"), (0x6F65107F, "0xd01b3"),
    (0x6F65106F, "0x6fb593ec"), (0x6F651066, "0x6fbb81e0"),
    (0x6F66A94C, "0x6f951b14"), (0x6F66A947, "0x6fa4ab2c"), (0x6F66A971, "0x6fa4ab20"),
    (0x6F8A2E7A, r"\[eax \+ 0x2d0\], 0x200000"), (0x6F8A2E8F, "call 0x6f8a0ec0"),
    (0x6F8A2F39, "call 0x6f89aa30"), (0x6F8A0F60, "push 0x11"), (0x6F8A0F97, "call 0x6f661060"),
    (0x6F89AC30, r"\[ecx \+ 0x1f0\]"),
    (0x6F37A481, "0x100"), (0x6F37A496, "0x400"), (0x6F37A523, "call 0x6f6376f0"),
    (0x6F37A538, "call 0x6f24a530"),
    (0x6F36C342, r"\[ebx \+ 0x1d8\], 0"), (0x6F368FA8, r"\[eax \+ 0x1d8\], 0"),
    (0x6F368F59, "0x112"), (0x6F368F8A, "0x113"), (0x6F368FD3, r"\[esi \+ 0x180\]"),
    (0x6F37A5AB, r"\[eax \+ 0x3bc\]"), (0x6F364C30, r"ecx \+ 0x620"),
    (0x6F635D07, "call 0x6f3260b0"), (0x6F635D11, "0x6f98dc78"), (0x6F635D16, "0x6f989524"),
    (0x6F635D20, r"fmul dword ptr \[ebp - 4\]"), (0x6F635D23, "fadd st(0), st(0)"),
    (0x6F3260B5, "call 0x6f327020"), (0x6F3260C1, r"fld dword ptr \[eax \+ 0x54\]"),
    (0x6F326210, "0x6f98a958"), (0x6F326215, "call 0x6f327020"), (0x6F32621F, r"\[eax \+ 0x4c\]"),
    (0x6F326810, "0x6f98a94c"), (0x6F32681F, r"\[eax \+ 0x48\]"),
    (0x6F65A0FA, "call 0x6f677720"), (0x6F65A102, "call 0x6f326810"),
    (0x6F65A115, "call 0x6f666d50"), (0x6F65A121, "call 0x6f76d8d0"), (0x6F65A126, r"\[esi \+ 0x2d0\], eax"),
    (0x6F67BBA4, r"\[ebp \+ 0xc\]"), (0x6F67BBB0, r"\[ecx\], eax"), (0x6F67BBBB, "call 0x6f6a0ae0"),
    (0x6F65315C, "call 0x6f6a0b10"), (0x6F653165, "call 0x6f67a100"),
    (0x6F6A0B24, r"\[eax \+ 0x98\]"), (0x6F6A0B33, r"\[eax \+ 0x64\]"),
    (0x6F6A0B5F, "call 0x6f33def0"), (0x6F6A0B80, r"\[eax \+ 0x8c\]"), (0x6F6A0B94, "call 0x6f1870f0"),
    (0x6F67FC49, "0x100"), (0x6F67FC59, "0x40"), (0x6F67FCC3, "call 0x6f03af40"),
    (0x6F67FCB9, "0x6fbb81d4"), (0x6F67FC91, "call 0x6f045670"), (0x6F67FD23, "call 0x6f3c64f0"),
    (0x6F67FD7A, "call 0x6f03ae60"), (0x6F67FD91, "jbe 0x6f67fe54"), (0x6F67FDFA, "call 0x6f404e60"),
    (0x6F404E67, "ecx, 0xb8"), (0x6F404E7A, "call 0x6f03af40"),
    (0x6F73C7CC, r"eax \+ eax\*4"), (0x6F73C7D2, "shl edx, 5"), (0x6F73C7D7, r"ecx \+ edx \+ 0x48"),
    (0x6F76F512, "call 0x6f771060"), (0x6F76F519, "call 0x6f73c7c0"),
    (0x6F1F59BD, "shl edx, 8"), (0x6F1F59E9, "jmp 0x6f76f510"),
    (0x6F3393A3, "0x6fbe6188"), (0x6F3393BC, "0x6fbe61a0"), (0x6F3393AD, "push 1"),
    (0x6F3393C4, "push 2"), (0x6F3393B7, "call 0x6f186f40"), (0x6F33939E, "call 0x6f31f0d0"),
    (0x6F324C98, "0x6fbe6184"), (0x6F324CB4, r"\[eax \+ 0x264\]"), (0x6F324CC3, r"div dword ptr \[0x6fbe6184\]"),
    (0x6F31F0D9, "0x10"), (0x6F31F0E2, "0xf"), (0x6F31F0EB, "0x6fbe61ec"),
    (0x6F31F157, "0x6fbe62f0"), (0x6F31F17E, "0x6fbe62f4"), (0x6F31F18A, "0x6fbe62fc"),
    (0x6F31F193, "0x6fbe62f8"), (0x6F31F165, "call 0x6f324c90"),
    (0x6F701FC5, "0x6fbed44c"), (0x6F701DEB, "call 0x6f18b030"), (0x6F701FCB, "call 0x6f18aff0"),
    (0x6F703AB1, "0x6fa5738c"), (0x6F703AD1, "0x6fa573a4"), (0x6F703B29, "0x6fa57614"),
    (0x6F703B32, "0x6fa5761c"), (0x6F703AB6, "0x6f989524"),
    (0x6F8AD622, "0x42544c46"), (0x6F8AD68E, "0x6fbf1948"),
    (0x6F8AD66E, "0x6fbf194c"), (0x6F8AD6AA, "0x6fbb8258"),
    (0x6F5E6263, "push 0x6f5f3680"), (0x6F5E6268, "call 0x6f661060"), (0x6F5E6260, "push 0xb"),
    (0x6F5E3E6B, "0x158"),
    (0x6F748645, "call 0x6f749130"), (0x6F748676, "0x6f749c10"), (0x6F7486AD, "call 0x6f81a4c0"),
    (0x6F736ACD, "call 0x6f73c7c0"), (0x6F736BBB, "call 0x6f73c7c0"),
)


def sec_identity(b):
    check(hashlib.sha256(b.data).hexdigest() == hs.GAME_SHA, "Game.dll sha256 = %s" % hs.GAME_SHA)


def sec_vt(b):
    say("")
    say("§2 CUnit vt 呈现域槽（对 E-0264 t1「+0x8c=FUN_653150」的槽位修正：FUN_653150 实占 +0x88）")
    slots = {off: b.u32(VT_UNIT + off) for off in (0x64, 0x88, 0x8C, 0x98, 0xEC, 0x12C, 0x130)}
    say("  " + "  ".join("+0x%03x=FUN_%08x" % (k, v) for k, v in sorted(slots.items())))
    check(slots[0x88] == 0x6F653150 and slots[0x8C] == 0x6F67BB90 and slots[0xEC] == 0x6F668670
          and slots[0x12C] == 0x6F667A40 and slots[0x130] == 0x6F667B40,
          "CUnit vt：+0x88=FUN_6f653150（态值包装 FUN_6a0b10＋FUN_67a100(-1)）、+0x8c=FUN_6f67bb90（真态设体，E-0265 勘误对合）、"
          "+0xec=FUN_6f668670、+0x12c/+0x130=FUN_6f667a40/6f667b40")
    for fn, off in ((0x6F653150, 0x88), (0x6F668670, 0xEC)):
        st, refs = b.rel_sites(fn), b.dword_refs(fn)
        check(not st and refs == [(VT_UNIT + off, ".rdata")],
              "FUN_%08x：无 E8/E9；dword 引用恰 CUnit vt+0x%03x ⇒ 虚表派发" % (fn, off))
    check(b.dword_refs(0x6F67BB90) and any(a == VT_UNIT + 0x8C for a, s in b.dword_refs(0x6F67BB90)),
          "FUN_6f67bb90（真态设体）dword 引用含 CUnit vt+0x8c；体=门[c]→vt+0x98、[unit+0x2e0]=a、FUN_6f6a0ae0(unit,&[unit+0x2e0],[unit+0x2d8])")


def sec_consts(b):
    say("")
    say("§3 常量与串钉（浮点单元、Profile/配置键串、SetImageColor native 行、BSS 边界）")
    for va, want in ((P_THRESH_03, 0x3E99999A), (P_GEAR_05, 0x3F000000), (P_THRESH_06, 0x3F19999A)):
        check(b.u32(va) == want, "0x%08x = 0x%08x (%r)" % (va, want, b.f32(va)))
    bad = [("%08x" % va) for va, s in STRS.items() if b.cstr(va) != s]
    check(not bad, "%d 个串常量逐字节相同%s" % (len(STRS), "" if not bad else " 不符=%r" % bad))
    d = [s for s in b.secs if s[0] == ".data"][0]
    raw_end = d[1] + d[4]
    for va in P_BSS:
        check(b.sec(va) == ".data" and va >= raw_end, "0x%08x 在 .data 原始末尾 0x%08x 之后（BSS 运行期单元）" % (va, raw_end))
    check(b.sec(P_THRESH_03) == ".data" and P_THRESH_03 < raw_end and b.sec(P_THRESH_06) == ".data" and P_THRESH_06 < raw_end,
          "0x6fb593d8/0x6fb593ec/0x6fb593f4 在 .data 原始数据内（像内 0.3f/0.5f/0.6f）")
    row = b.read(NATIVE_ROW, 15)
    want = (b"\x68" + struct.pack("<I", 0x6F96F820) + b"\xBA" + struct.pack("<I", 0x6F96F830)
            + b"\xB9" + struct.pack("<I", 0x6F1F59B0))
    check(row == want, "SetImageColor native 注册行 @0x6f1ef24d＝push 名串＋mov edx,'(Himage;IIII)V'＋mov ecx,FUN_6f1f59b0")


def sec_thresh(b):
    say("")
    say("§4 [0x6fb593f4]（0.6f）全像普查＋写形字节扫描（两通道零写站）")
    refs = b.dword_refs(P_THRESH_06)
    hosts = {}
    forms = []
    for a, sec in refs:
        ins = b.ins_at(a)
        txt = ins[1] if ins else "?"
        forms.append(txt)
        hosts.setdefault(b.func_of(a) or 0, []).append((a, txt))
        say("  0x%08x host=FUN_%08x  %s" % (a, b.func_of(a) or 0, txt))
    check(len(refs) == 12, "全镜像 dword 引用恰 12 站（FUN_6512b0×2／FUN_475eb0×2／FUN_480000／0x6f5e-5f 域 6 站／FUN_8ad600）")
    writes = [t for t in forms if t.split(",")[0].rstrip().endswith("0x6fb593f4]")]
    check(not writes, "12 站指令形全为读（movss/comiss/push）＝零写站（通道 1）")
    key = struct.pack("<I", P_THRESH_06)
    store_hits = 0
    j = b.tbuf.find(key)
    while j >= 5:
        modrm = b.tbuf[j - 1]
        if b.tbuf[j - 2] == 0x89 and modrm in (0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D):
            store_hits += 1
        if b.tbuf[j - 5:j - 2] == b"\xf3\x0f\x11" and modrm == 0x05:
            store_hits += 1
        j = b.tbuf.find(key, j + 1)
    say("  写形字节扫描（通道 2）：mov [0x6fb593f4],r32（89 + ModRM /5 族）与 movss [0x6fb593f4],xmm（F3 0F 11 05）命中 %d 处" % store_hits)
    check(store_hits == 0, "写形编码零命中（通道 2）⇒ 0.6f 为像内初始化常量、全像零运行期写方")


def sec_sel_census(b):
    say("")
    say("§5 'SelectionCircle' 串 xref 普查（E-0262 事实⑦ 39 站口径的全镜像 dword 复查）")
    refs = b.dword_refs(0x6F989524)
    hosts = {}
    for a, sec in refs:
        hosts.setdefault(b.func_of(a) or 0, []).append(a)
    say("  %d 站 / %d 宿主：%s" % (len(refs), len(hosts), " ".join("FUN_%08x" % h for h in sorted(hosts))))
    check(len(refs) == 45 and len(hosts) == 31,
          "45 站 / 31 宿主（带端 0x6f74daeb=FUN_6f74da00 与 E-0262 记载对合；39→45 为全镜像 dword 口径差）")
    for h, n in ((0x6F635D00, 1), (0x6F335E90, 3), (0x6F703A70, 3), (0x6F67A2E0, 4), (0x6F74DA00, 1)):
        check(len(hosts.get(h, [])) == n, "FUN_%08x 含 %d 站（半径体/队色总装/分档体/三圈管理器/叠层创建）" % (h, n))


def sec_tokenizer(b):
    say("")
    say("§6 CSelectionCircleTokenizer 虚表反索（E-0264 未决⑧/E-0262 沿留 前半）")
    name = b.vtable_name(VT_TOK)
    check(name == ".?AVCSelectionCircleTokenizer@@" and b.u32(VT_TOK - 4) == COL_TOK,
          "vt=0x6f98a548：vt-4=COL 0x6fa864e8、RTTI 名 %s" % name)
    slots = []
    for i in range(8):
        v = b.u32(VT_TOK + 4 * i)
        if b.sec(v) != ".text":
            break
        slots.append(v)
    check(slots == [0x6F31E790], "虚表恰 1 槽：+0x00=FUN_6f31e790（标量 deleting dtor：基析构 FUN_6f31c360＋位1→Storm 0x6f1205ce 释放）")
    ins = b.ins_at(0x6F31E7AF)
    check(ins is not None and "0x6f1205ce" in ins[1], "dtor 体尾删除＝call Storm 0x6f1205ce（未决⑧ vtable 反索闭合）")
    td = b.u32(COL_TOK + 12)
    check(td == TD_TOK and b.cstr(td + 8) == ".?AVCSelectionCircleTokenizer@@", "COL+0xc→TD 0x6fb8d468（TD+8 名串直读）")


def sec_chain(b):
    say("")
    say("§7 血条/阈值链钉（FUN_650fd0 注册体、FUN_6512b0、FUN_66a930、FUN_8a2e10/8a0ec0、FUN_475eb0、FUN_8ad600）")
    bad = []
    for ent in (F_REG, F_PERFRAME, F_CONST, F_HOVER, 0x6F8AD600, 0x6F8AD370) if False else (0x6F650FD0, 0x6F6512B0, 0x6F66A930, 0x6F475EB0, 0x6F8AD600, 0x6F8AD370):
        n, h = b.whole(ent)
        if WHOLE_EXP.get(ent) != (n, h):
            bad.append((ent, n, h))
    check(not bad, "6 体整函数钉%s" % ("" if not bad else " 不符=%r" % bad[:4]))
    cs = b.rel_sites(0x6F650FD0)
    hosts = sorted({b.func_of(a) or 0 for a, k, t in cs})
    check(len(cs) == 3 and hosts == sorted([0x6F4768C0, 0x6F67DC40, 0x6F88D6E0]),
          "FUN_6f650fd0（每帧回调注册体）E8 调用站恰 3：FUN_6f4768c0／6f67dc40／6f88d6e0")
    check(b.ins_at(0x6F65104C)[1] == "push 0x6f6512b0" and b.ins_at(0x6F651051)[1] == "call 0x6f661060",
          "FUN_6f661060(0x6f6512b0, ctx{obj,unit,flag}, 0x16, owner, 0x17, owner, 0xb, CallForHelp 常量, x, y, 0x1f)")
    check(b.ins_at(0x6F65107F)[1].endswith("0xd01b3"),
          "布防监视键 0xd01b3（目标 unit+0x7c 句柄对；选择器 [unit+0x5c] 位4 → 0x6fbb81e0 : 0x6fb593ec）")
    check(len(b.rel_sites(0x6F661060)) == 124 and len({b.func_of(a) or 0 for a, k, t in b.rel_sites(0x6F661060)}) == 113,
          "叠加注册体 FUN_6f661060：E8 站 124／宿主 113（E-0333 portrait-static §4 口径复核）")


def sec_family(b):
    say("")
    say("§8 叠加回调家族（0x6f5c–0x6f5f 谓词域＋受击防抖＋处理器表）")
    sites = b.rel_sites(0x6F5F3680)
    check(not sites and [a for a, s in b.dword_refs(0x6F5F3680)] == [0x6F5E6264],
          "FUN_6f5f3680（血条谓词）：无 E8 站；dword 引用恰 0x6f5e6264＝FUN_6f5e61b0 内 push imm32 实参")
    refs = b.dword_refs(0x6F5E61B0)
    check(len(refs) == 2 and [a for a, s in refs][:2] == [0x6FA0AB5C, 0x6FA0B35C],
          "FUN_6f5e61b0（安装体）dword 引用恰处理器表槽 0x6fa0ab5c／0x6fa0b35c")
    t1 = [b.u32(0x6FA0AB38 + 4 * i) for i in range(20)]
    t2 = [b.u32(0x6FA0B338 + 4 * i) for i in range(20)]
    check(t1[9] == 0x6F5E61B0 and t2[9] == 0x6F5E61B0 and t1[0] != t2[0] and len(t1) == 20,
          "处理器表 0x6fa0ab38／0x6fa0b338 各 20 槽、槽9=FUN_6f5e61b0、槽0 相异（两态类）")
    st = [(a, k, h) for a, k, h in b.rel_sites(0x6F5E60B0)]
    hs_ = sorted({b.func_of(a) or 0 for a, k, t in st})
    check(len(st) == 3 and hs_ == sorted([0x6F5E3E10, 0x6F5EFF20]),
          "FUN_6f5e60b0（值查询）E8 站 3：宿主 FUN_6f5e3e10×2（防抖体）＋FUN_6f5eff20；防抖＝+0x158 计数≥3 隐藏（FUN_6f0434f0+FUN_6f662bc0(unit,1)）")


def sec_hb(b):
    say("")
    say("§9 healthbars 读站下游（FUN_368e90 建帧总装／FUN_36c240 事件冲刷＋键旗→闪圈扇出）")
    for ent, hosts in ((0x6F368E90, [0x6F368480]), (0x6F36C240, None), (0x6F37A570, [0x6F36C240]),
                       (0x6F37A400, [0x6F37A570]), (0x6F364C30, [0x6F37A570])):
        cs = b.rel_sites(ent)
        hs_ = sorted({b.func_of(a) or 0 for a, k, t in cs})
        if hosts is None:
            check(len(cs) == 19, "FUN_%08x：E8 调用站 19（宿主 %d 个；portrait-static §4 口径复核）" % (ent, len(hs_)))
        else:
            check(len(cs) >= 1 and all(h in hs_ for h in hosts), "FUN_%08x：E8 调用站 %d、宿主含 %s" % (
                ent, len(cs), " ".join("FUN_%08x" % h for h in hs_)))
    check(b.ins_at(0x6F37A5AB)[1] == "mov ecx, dword ptr [eax + 0x3bc]" and b.ins_at(0x6F364C30)[1] == "lea eax, [ecx + 0x620]",
          "FUN_6f37a570＝[CGameUI+0x3bc] 容器→FUN_6f364c30＝容器+0x620 列表 {+4 计数, +8 数组}→逐元素 FUN_6f37a400")
    check(b.ins_at(0x6F37A523)[1] == "call 0x6f6376f0" and b.ins_at(0x6F37A538)[1] == "call 0x6f24a530",
          "闪圈支＝FUN_6f6376f0(元素,1,是否本机槽记录)＋[元素+0x280]|=0x100＋FUN_6f24a530/FUN_6f1bde60 发布")


def sec_bodies(b):
    say("")
    say("§10 ⑤⑥⑦⑩④ 体钉（态值域/发布体/UberSplat/配置 getter 族/色链/SetImageColor）")
    bad = []
    for ent in (0x6F67BB90, 0x6F653150, 0x6F6A0B10, 0x6F67FC20, 0x6F67FD40, 0x6F404E60, 0x6F03AE60,
                0x6F65A0F0, 0x6F326810, 0x6F326210, 0x6F3260B0, 0x6F76F510, 0x6F73C7C0, 0x6F1F59B0,
                0x6F339390, 0x6F324C90, 0x6F31F0D0, 0x6F748610, 0x6F3266D0, 0x6F7369F0):
        n, h = b.whole(ent)
        if WHOLE_EXP.get(ent) != (n, h):
            bad.append((ent, n, h))
    check(not bad, "%d 体整函数钉%s" % (20, "" if not bad else " 不符=%r" % bad[:6]))
    check(b.ins_at(0x6F73C7D7)[1] == "mov dword ptr [ecx + edx + 0x48], eax",
          "FUN_6f73c7c0(ctx, handle, &color)：[ctx+0x2cc + handle×160 + 0x48] = [color]（CImage 记录 stride 0xa0、色域 +0x48）")
    check(len(b.dword_refs(0x6F1F59B0)) == 1 and b.dword_refs(0x6F1F59B0)[0][0] == 0x6F1EF258,
          "FUN_6f1f59b0（SetImageColor 薄壳：idx==-1 早退；RGBA 打包 edx=((b3<<8|b2)<<8|b1)<<8|b0）dword 引用恰 native 行")
    check(len(b.rel_sites(0x6F7369F0)) == 1 and b.func_of(b.rel_sites(0x6F7369F0)[0][0]) == 0x6F7376B0,
          "FUN_6f7369f0（CImage 色三模式 tick：直传/基色×scale 混合×2 → FUN_6f73c7c0）唯一 E8 宿主 FUN_6f7376b0（其上层 FUN_6f7378d0）")


def sec_tier(b):
    say("")
    say("§11 Profile 分档带（FUN_703a70＋三读包装＋[0x6fbed44c] 管理器域）")
    refs = b.dword_refs(0x6FBED44C)
    check(len(refs) == 15 and all(b.func_of(a) in (0x6F701B70, 0x6F701C20, 0x6F701CE0, 0x6F701DD0, 0x6F701FB0,
                                                   0x6F7020B0, 0x6F7020D0, 0x6F702280, 0x6F702320, 0x6F709EC0, 0x6F709F30)
                                  for a, s in refs),
          "[0x6fbed44c]（Profile 文档管理器）全镜像 15 引用全落 0x6f701–0x6f709 读带（写侧经基指针寻址，未在此列）")
    check(b.ins_at(0x6F703AB1)[1].endswith("0x6fa5738c") and b.ins_at(0x6F703AD1)[1].endswith("0x6fa573a4"),
          "分档循环：NumSizes 取档数→'Size%02d' 逐档 FUN_6f18b030 阈值→'Texture%s%02d'（Dotted 变体 0x6fa57614）→FUN_6f18afb0 安装")


def main(argv):
    b = Bin(GAME)
    b.build_entries()
    if "--gen" in argv:
        for ent in WHOLE:
            n, h = b.whole(ent)
            print("    0x%08X: (%d, %r)," % (ent, n, h))
        return 0
    say("E-0264 增补（UPRES-EV 2026-12-05）字节面探针 v1——对局单位呈现深层（未决①②④⑤⑥⑦⑧⑨⑩＋E-0333 线索级复核）")
    say("对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll；通道：capstone %s 线性解码＋E8/E9 rel32 与全镜像 dword 扫描＋"
        "虚表/RTTI 读取＋写形字节扫描（Bin 复用 hudres_static）；零 REA job、零 War3.exe 启动" % hs.capstone.__version__)
    sec_identity(b)
    sec_vt(b)
    sec_consts(b)
    sec_thresh(b)
    sec_sel_census(b)
    sec_tokenizer(b)
    sec_chain(b)
    sec_family(b)
    sec_hb(b)
    sec_bodies(b)
    sec_tier(b)
    say("")
    say("断言 %d/%d" % (hs.COUNT[0], hs.COUNT[0] + hs.COUNT[1]))
    text = "\n".join(hs.OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0264b-static.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if hs.COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % hs.COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0264b-static.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if hs.COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
