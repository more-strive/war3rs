#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333_portrait_static.py — E-0333 对局肖像／信息面板与 HP·MP 条字节面探针 v1（2026-12-05 HUD-EV 取证窗 Q3＋Q4）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线 e04d1716…09d0c3a）。只读盘面、零 REA job、
零 War3.exe 启动／attach、零 crates\\ 触碰。通道类 Bin（capstone 线性解码、入口表、E8／E9 rel32 与全镜像 dword 扫描、
RTTI／虚表读取）复用 probe_e0333_hudres_static；算式的执行台对拍见 probe_e0333_portrait_emu.py。
§5 内含 CGameUI+0x1d8（profile 'healthbars'）读者的污点扫描：只解码函数体内含字节模式 d8 01 00 00 的函数，
  源＝call FUN_6f34f3a0（CGameUI 取用体，479 调用站）的 eax 与直接读 [0x6fbe6350]（全镜像 5 处引用），
  传播 mov reg,eax／mov reg,[全局]／lea／add／sub，call 清 caller-saved；分块函数自主入口按地址序续扫、污点跨块保留；
  未追踪二级间接（自 CGameUI 指针读出的指针再 +0x1d8）逐站列出。
用法：python -I probe_e0333_portrait_static.py [--write | --check | --gen]（语义同 hudres_static）。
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
from capstone import x86_const as xr  # noqa: E402

SUMMARY = os.path.join(hs.ROOT, "evidence", "summaries", "e0333-portrait-static.txt")

# ═══════════════════ 地址（Game.dll 首选基址） ═══════════════════
VT_PBTN, VT_IBAR, VT_UNIT = 0x6F9922FC, 0x6F99197C, 0x6FA4A704
F_SETUNIT, F_SWITCH, F_GETIDX, JT_DETAIL = 0x6F3BD260, 0x6F3B1220, 0x6F398DD0, 0x6F398E30
F_PATH, F_LOOKUP, F_LOADMODEL, F_CLEAR = 0x6F324CD0, 0x6F327020, 0x6F3B2CE0, 0x6F38F650
F_FRAC, F_DIV, F_MUL, F_RECIP, F_MAXSTAT = 0x6F398FF0, 0x6F052AF0, 0x6F0527E0, 0x6F053FF0, 0x6F03AE60
F_MASK_CTOR, F_IND_CTOR = 0x6F3837F0, 0x6F3835C0
F_HIDE, F_SHOW, F_UNLINK, F_LINK = 0x6F0BF8D0, 0x6F0BFA70, 0x6F0B9D30, 0x6F0B92E0
F_REG_CB, F_PERFRAME, F_IND_SHOW, F_IND_HIDE, F_IND_SET, F_IND_DEAD, F_IND_ALT, F_IND_FLAG = (
    0x6F650FD0, 0x6F6512B0, 0x6F8A2E10, 0x6F8A2EC0, 0x6F8A0EC0, 0x6F89AA30, 0x6F8A2DC0, 0x6F894360)
F_OVERLAY_REG, F_BARS_VIS, F_BARS_VIS2, F_PREF_SET = 0x6F661060, 0x6F368E90, 0x6F36C240, 0x6F023310
P_CGUI, F_GETCGUI = 0x6FBE6350, 0x6F34F3A0
P_BUCKETS, P_MASK, P_NODEMGR = 0x6FBE6130, 0x6FBE6138, 0x6FBE6114
T_RECIP, T_HASH4 = 0x6F952FC0, 0x6F964420
P_ZERO, P_LIFETHRESH = 0x6FBB81D4, 0x6FB593F4
WHOLE = (F_SETUNIT, F_SWITCH, F_GETIDX, F_PATH, F_LOOKUP, F_LOADMODEL, 0x6F38F4C0, F_FRAC, F_DIV, F_MUL, F_RECIP, F_MAXSTAT,
         0x6F354FC0, F_MASK_CTOR, F_HIDE, F_SHOW, F_UNLINK, F_LINK, F_REG_CB, F_PERFRAME, F_IND_SHOW, F_IND_HIDE, F_IND_SET,
         F_IND_DEAD, F_IND_ALT, F_IND_FLAG, F_BARS_VIS, F_PREF_SET, 0x6F667A40, 0x6F667B40, 0x6F57B710, 0x6F256B50)
WHOLE_EXP = {                        # 入口 → (条数, sha256 前 16)——开发期由 --gen 取值
    0x6F3BD260: (168, '7863138d15654a2c'),
    0x6F3B1220: (31, 'd7f12c0c98e46351'),
    0x6F398DD0: (40, '895926ac9cec3540'),
    0x6F324CD0: (7, '27110119b0fe850c'),
    0x6F327020: (57, '2cbf80322f295bcb'),
    0x6F3B2CE0: (39, 'fea0fdfe57de84fe'),
    0x6F38F4C0: (18, '4109a3cfbde07941'),
    0x6F398FF0: (42, '835c65bbbcb4b1c1'),
    0x6F052AF0: (27, '433aa288f6830fce'),
    0x6F0527E0: (78, '33cf1bf7aa99ad51'),
    0x6F053FF0: (42, 'a9cb0d1a5344cd7b'),
    0x6F03AE60: (10, 'a3a5b126927a08f2'),
    0x6F354FC0: (7, '4ebf2ff0b32940d4'),
    0x6F3837F0: (74, 'f20725163b84e037'),
    0x6F0BF8D0: (11, 'fc96b6f997ef5227'),
    0x6F0BFA70: (11, '5a755bb57d5b906e'),
    0x6F0B9D30: (44, '1978a69711668c4a'),
    0x6F0B92E0: (64, 'dfb6d13727e6a13d'),
    0x6F650FD0: (66, '4a687547241fa110'),
    0x6F6512B0: (140, '9a5009556512c791'),
    0x6F8A2E10: (59, '313ef8314a8425bc'),
    0x6F8A2EC0: (57, 'aa2c1082c5db459b'),
    0x6F8A0EC0: (166, '817ad4117a3e2529'),
    0x6F89AA30: (22, '29ced9f18be714c3'),
    0x6F8A2DC0: (26, 'e77972fdaf37a136'),
    0x6F894360: (21, '67a10170ed51bf0e'),
    0x6F368E90: (298, '8661fa1e16b731b7'),
    0x6F023310: (518, '235e5d245e364592'),
    0x6F667A40: (13, 'edfcf5e2c3a8fce6'),
    0x6F667B40: (8, '2f35d619c49a4b18'),
    0x6F57B710: (2, 'a334417af8911c66'),
    0x6F256B50: (44, '179843794aec7591'),
}
# 逐地址引证（址, 指令文本须含片段）
CITES = (
    (0x6F3BD2BB, r"\[eax \+ 0xc\], 0x2b61676c"), (0x6F3BD2D4, r"\[edx \+ 0x20\], 0"), (0x6F3BD2DE, r"\[esi \+ 0x5c\], 0x100"),
    (0x6F3BD2E9, "call 0x6f38f650"), (0x6F3BD2F3, r"\[esi \+ 0x30\]"), (0x6F3BD30F, r"\[eax \+ 0xa8\]"), (0x6F3BD330, "call 0x6f324cd0"),
    (0x6F3BD33A, "call 0x6f3b2ce0"), (0x6F3BD34B, r"\[ecx \+ 4\]"), (0x6F3BD3AC, r"\[edi \+ 0x23c\], ebx"), (0x6F3BD3B2, "call 0x6f3bb8c0"),
    (0x6F3BD3C6, r"\[ebx \+ 0x20\], 8"), (0x6F3BD3D2, "call 0x6f0bf8d0"), (0x6F3BD3DF, "call 0x6f0bfa70"), (0x6F3BD3F0, "call 0x6f03ae60"),
    (0x6F3BD3FA, "0x6fbb81d4"), (0x6F3BD407, "jbe 0x6f3bd410"), (0x6F3BD409, "call 0x6f0bfa70"), (0x6F3BD410, "call 0x6f0bf8d0"),
    (0x6F3BD437, "call 0x6f18edb0"), (0x6F3BD451, "call 0x6f18ec00"), (0x6F3BD464, r"\[esi \+ 4\]"),
    (0x6F324CD5, "call 0x6f327020"), (0x6F324CDF, r"\[eax \+ 0x38\]"), (0x6F32706C, "push 0"), (0x6F327071, "mov ecx, 0x6fbe6114"),
    (0x6F327076, "call 0x6f32d970"), (0x6F327080, r"\[esi \+ 4\], edi"), (0x6F327086, r"\[esi \+ 0x18\], ecx"), (0x6F32708B, "call dword ptr [edx]"),
    (0x6F3B122A, r"\[esi \+ 0x128\], edi"), (0x6F3B1232, "test edi, edi"), (0x6F3B1242, r"\[ecx \+ 0x90\], 0"), (0x6F3B124C, "call dword ptr [eax + 0x64]"),
    (0x6F3B1252, "call 0x6f398dd0"), (0x6F3B1259, r"\[esi \+ 0x128\], edi"), (0x6F3B125F, r"\[esi \+ 0x12c\], ecx"), (0x6F3B126B, r"\[ecx \+ 0x90\], 1"),
    (0x6F3B1275, "call dword ptr [eax + 0x68]"), (0x6F398DD8, "cmp edx, 7"), (0x6F398DDD, "jmp dword ptr [edx*4 + 0x6f398e30]"),
    (0x6F38F4CC, "push 7"), (0x6F38F4CE, "call 0x6f3b1220"),
    (0x6F39900C, "ucomiss xmm0, dword ptr [0x6fbb81d4]"), (0x6F399017, "jnp 0x6f399043"), (0x6F399030, "call 0x6f052af0"), (0x6F399043, "mov eax, dword ptr [0x6fbb81d4]"),
    (0x6F052B1D, r"\[esi\], 0x3f800000"), (0x6F052B0F, "call 0x6f0527e0"), (0x6F054013, "0x6f952fc0"), (0x6F05401C, "0x6f952fc4"), (0x6F05403E, "0x7e800000"),
    (0x6F3BBDBF, "0xff00ff00"), (0x6F3BBDC9, "call 0x6f398ff0"), (0x6F3BBDCE, "0x6f97b498"), (0x6F3BBDDF, "0x6f950d88"), (0x6F3BBDFA, "0x6f95ad98"),
    (0x6F3BBE20, "divss xmm1, xmm0"), (0x6F3BBE26, "0x6f97b49c"), (0x6F3BBE2E, "0x6f956ab0"), (0x6F3BBE54, "call 0x6f0bfa30"),
    (0x6F3BBD99, "0x6f994eb8"), (0x6F3BBE79, "0x6fbb81d4"), (0x6F0BF8E0, "call 0x6f0b9d30"), (0x6F0BFA80, "call 0x6f0b92e0"),
    (0x6F650FE5, r"\[esi \+ 0x5c\], 0x40"), (0x6F650FEF, r"\[esi \+ 0x20\], 1"), (0x6F651032, "call dword ptr [eax + 0xec]"), (0x6F65104C, "push 0x6f6512b0"),
    (0x6F651051, "call 0x6f661060"), (0x6F6512E0, "call 0x6f398ff0"), (0x6F6512E5, "0x6fb593f4"), (0x6F6512F3, "seta al"), (0x6F6512FC, "call dword ptr [eax + 0xec]"),
    (0x6F651306, "call 0x6f8a2e10"), (0x6F651321, "call 0x6f8a2ec0"), (0x6F651428, "call 0x6f8a2dc0"), (0x6F8A2E7A, r"\[eax \+ 0x2d0\], 0x200000"),
    (0x6F8A2E8F, "call 0x6f8a0ec0"), (0x6F8A2F39, "call 0x6f89aa30"), (0x6F894388, r"\[eax \+ 0x2d0\], 0x200000"),
    (0x6F368FA3, "call 0x6f34f3a0"), (0x6F368FA8, r"\[eax \+ 0x1d8\], 0"), (0x6F368FBC, r"\[esi \+ 0x180\], eax"), (0x6F368FCD, r"\[esi \+ 0x17c\], eax"),
    (0x6F36C342, r"\[ebx \+ 0x1d8\], 0"), (0x6F36C36F, "call 0x6f37a570"), (0x6F0237CA, r"\[ecx \+ 0x1d8\], eax"), (0x6F0237A5, r"\[ecx \+ 0x1d0\], eax"),
)
STRS = {0x6F98A938: "portraitModelPath", 0x6F9910E4: "%u / %u", 0x6F950D90: "", 0x6F9919E8: "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CInfoBar.cpp", 0x6F992DD8: "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CPortraitButton.cpp"}
CONSTS = {0x6F97B498: 0x3F19999A, 0x6F950D88: 0x3F000000, 0x6F956AB0: 0x437F0000, 0x6F95AD98: 0x40000000, 0x6F96548C: 0x3E99999A,
          0x6F97B49C: 0x3F4CCCCD, 0x6F994EB8: 0x3DA00000, 0x6FB593F4: 0x3F19999A, 0x6F952FC0: 0x00800000, 0x6F952FC4: 0x007FC011}
JT_DETAIL_EXP = [0x6F398DE4, 0x6F398DEE, 0x6F398DF8, 0x6F398E02, 0x6F398E0C, 0x6F398E16, 0x6F398E20, 0x6F398E2A]
EXPECT_1D8 = [(0x6F0237CA, "mov dword ptr [ecx + 0x1d8], eax", "ecx"), (0x6F368FA8, "cmp dword ptr [eax + 0x1d8], 0", "eax"),
              (0x6F36C342, "cmp dword ptr [ebx + 0x1d8], 0", "ebx")]
EXPECT_2ND = [(0x6F368591, 0x250), (0x6F379A74, 0x3C8), (0x6F379AAA, 0x3C8), (0x6F39A6CC, 0x3BC), (0x6F3BB008, 0x3BC),
              (0x6F3BB44E, 0x3BC), (0x6F3BDA0E, 0x3BC), (0x6F3BDFE3, 0x3BC)]
PAT_1D8 = struct.pack("<I", 0x1D8)
GPR = ("eax", "ecx", "edx", "ebx", "esi", "edi")


def scan_1d8(b, md, ent, end, taint, res):
    """自 ent 线性解码到 end 并维护污点表；res＝(命中, 二级间接) 累加器。"""
    try:
        code = b.read(ent, end - ent)
    except SystemExit:
        return
    for ins in md.disasm(code, ent):
        if ins.address in hs.JT_BASES:
            break
        m, ops = ins.mnemonic, ins.operands
        for op in ops:
            if op.type == xr.X86_OP_MEM and op.mem.disp == 0x1D8 and op.mem.index == 0:
                baserg = ins.reg_name(op.mem.base) if op.mem.base else None
                if baserg in GPR and taint.get(baserg) is not None:
                    res[0].append((ins.address, "%s %s" % (m, ins.op_str), baserg))
        if m == "call":
            imm = ops[0].imm if ops and ops[0].type == xr.X86_OP_IMM else None
            taint["eax"] = 0 if imm == F_GETCGUI else None
            taint["ecx"] = None
            taint["edx"] = None
            continue
        if m in ("jmp", "ret"):
            if m == "ret":
                nxt = code[ins.address - ent + ins.size:ins.address - ent + ins.size + 3]
                if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                    break
            continue
        if m == "mov" and len(ops) == 2 and ops[0].type == xr.X86_OP_REG and ops[1].type == xr.X86_OP_REG:
            d, s = ins.reg_name(ops[0].reg), ins.reg_name(ops[1].reg)
            if d in GPR and s in GPR:
                if taint.get(s) is not None:
                    taint[d] = taint[s]
                else:
                    taint.pop(d, None)
                continue
        if m == "mov" and len(ops) == 2 and ops[0].type == xr.X86_OP_REG and ops[1].type == xr.X86_OP_MEM and ops[1].mem.base == 0 and ops[1].mem.index == 0 and ops[1].mem.disp == P_CGUI:
            taint[ins.reg_name(ops[0].reg)] = 0
            continue
        if m == "lea" and len(ops) == 2 and ops[0].type == xr.X86_OP_REG and ops[1].type == xr.X86_OP_MEM and ops[1].mem.index == 0 and ops[1].mem.base:
            d, s = ins.reg_name(ops[0].reg), ins.reg_name(ops[1].mem.base)
            if d in GPR and s in GPR and taint.get(s) is not None:
                taint[d] = taint[s] + ops[1].mem.disp
                continue
        if m in ("add", "sub") and len(ops) == 2 and ops[0].type == xr.X86_OP_REG and ops[1].type == xr.X86_OP_IMM:
            d = ins.reg_name(ops[0].reg)
            if d in GPR and taint.get(d) is not None:
                taint[d] += ops[1].imm if m == "add" else -ops[1].imm
                continue
        if m == "mov" and len(ops) == 2 and ops[0].type == xr.X86_OP_REG and ops[1].type == xr.X86_OP_MEM and ops[1].mem.base and not ops[1].mem.index and ops[1].mem.disp:
            s = ins.reg_name(ops[1].mem.base)
            if s in GPR and taint.get(s) is not None:
                res[1].append((ins.address, ops[1].mem.disp))
        try:
            _, written = ins.regs_access()
        except Exception:  # noqa: BLE001
            continue
        for r in written:
            nm = ins.reg_name(r)
            if nm in GPR:
                taint.pop(nm, None)


def sec_identity(b):
    check(hashlib.sha256(b.data).hexdigest() == hs.GAME_SHA, "Game.dll sha256 = %s" % hs.GAME_SHA)


def sec_vtable(b):
    say("")
    say("§1 虚表与 RTTI")
    p, ib, un = b.vt_slots(VT_PBTN), b.vt_slots(VT_IBAR), b.vt_slots(VT_UNIT)
    say("  .?AVCPortraitButton@@ vt 0x%08x %d 槽：+0x110=6f3bd260 +0x114=6f3b9170 +0x118=6f3b9970 +0x11c=6f3be560 +0x120=6f3be500" % (VT_PBTN, len(p)))
    say("  .?AVCInfoBar@@ vt 0x%08x %d 槽；.?AVCUnit@@ vt 0x%08x：+0xec=6f668670 +0x12c=6f667a40 +0x130=6f667b40" % (VT_IBAR, len(ib), VT_UNIT))
    ok = (b.vtable_name(VT_PBTN) == ".?AVCPortraitButton@@" and b.vtable_name(VT_IBAR) == ".?AVCInfoBar@@" and b.vtable_name(VT_UNIT) == ".?AVCUnit@@"
          and p[0x110 // 4] == F_SETUNIT and p[0x114 // 4] == 0x6F3B9170 and p[0x118 // 4] == 0x6F3B9970
          and un[0xEC // 4] == 0x6F668670 and un[0x12C // 4] == 0x6F667A40 and un[0x130 // 4] == 0x6F667B40 and len(ib) == 27)
    check(ok, "CPortraitButton（%d 槽）+0x110=FUN_6f3bd260、+0x114=FUN_6f3b9170、+0x118=FUN_6f3b9970；CInfoBar %d 槽；CUnit +0xec=FUN_6f668670、+0x12c／+0x130=FUN_6f667a40／6f667b40" % (len(p), len(ib)))
    for fn, off, vt in ((F_SETUNIT, 0x110, VT_PBTN), (0x6F668670, 0xEC, VT_UNIT), (0x6F667A40, 0x12C, VT_UNIT), (0x6F667B40, 0x130, VT_UNIT)):
        st, refs = b.rel_sites(fn), b.dword_refs(fn)
        check(not st and refs == [(vt + off, ".rdata")], "FUN_%08x：无 E8／E9；dword 引用恰虚表槽 0x%08x ⇒ 只经虚表派发进入" % (fn, vt + off))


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
        if txt is None or not re.search(frag if "\\" in frag else re.escape(frag), txt):
            bad.append(("%08x" % addr, frag, txt))
        else:
            say("    0x%08x  %s" % (addr, txt))
    check(not bad, "%d 条逐地址引证全部命中%s" % (len(CITES), "" if not bad else " 未中=%r" % bad[:6]))


def sec_census(b):
    say("")
    say("§4 引用普查与负结论（E8／E9 rel32 与全镜像字节扫描）")
    st, refs = b.rel_sites(F_SETUNIT), b.dword_refs(F_SETUNIT)
    check(not st and refs == [(VT_PBTN + 0x110, ".rdata")], "肖像 SetUnit FUN_6f3bd260：无 E8／E9；dword 引用恰 0x6f99240c（CPortraitButton vt+0x110）⇒ 只经虚表派发进入")
    for fn, label, sites, hosts in ((F_SWITCH, "Detail 切换 FUN_6f3b1220", 12, [0x6F38F4C0, 0x6F3A9D20, 0x6F3AD030]),
                                    (F_GETIDX, "按索引取 Detail 帧 FUN_6f398dd0", 21, 19), (F_FRAC, "生命比例 FUN_6f398ff0", 52, 40),
                                    (F_PATH, "路径壳 FUN_6f324cd0", 4, [0x6F3A7880, 0x6F3AFD10, 0x6F3B3370, F_SETUNIT]),
                                    (F_LOADMODEL, "模型装载 FUN_6f3b2ce0", 4, [0x6F3AFD10, 0x6F3B9170, 0x6F3B9970, F_SETUNIT]),
                                    (F_CLEAR, "清肖像 FUN_6f38f650", 7, 7), (0x6F3BB8C0, "肖像双条 FUN_6f3bb8c0", 2, [0x6F3A4900, F_SETUNIT]),
                                    (F_REG_CB, "回调注册体 FUN_6f650fd0", 3, [0x6F4768C0, 0x6F67DC40, 0x6F88D6E0])):
        cs = b.rel_sites(fn)
        hs_ = sorted({b.func_of(a) or 0 for a, k, t in cs})
        check(len(cs) == sites and (hs_ == hosts if isinstance(hosts, list) else len(hs_) == hosts), "%s：E8 调用站 %d、宿主 %s" % (
            label, sites, " ".join("FUN_%08x" % h for h in hosts) if isinstance(hosts, list) else "%d 个" % len(hs_)))
    hosts = sorted({b.func_of(a) or 0 for a, k, t in b.rel_sites(F_FRAC)})
    say("  生命比例调用站宿主：%s" % " ".join("%08x" % h for h in hosts))
    st, refs = b.rel_sites(F_PERFRAME), b.dword_refs(F_PERFRAME)
    check(not st and refs == [(0x6F65104D, ".text")] and b.ins_at(0x6F65104D)[1] == "push 0x6f6512b0" and b.func_of(0x6F65104D) == F_REG_CB,
          "每帧回调 FUN_6f6512b0：无 E8／E9；dword 引用恰 1 处＝注册体 FUN_6f650fd0 内 `push 0x6f6512b0`（0x6f65104c，随后 call FUN_6f661060）⇒ 非静态不可达")
    check(b.rel_sites(0x6F661060) and len(b.rel_sites(0x6F661060)) == 124 and len({b.func_of(a) or 0 for a, k, t in b.rel_sites(0x6F661060)}) == 113,
          "叠加注册 FUN_6f661060：E8 调用站 124、宿主 113")
    for fn, label in ((F_IND_SHOW, "指示器显示 FUN_6f8a2e10"), (F_IND_HIDE, "指示器隐藏 FUN_6f8a2ec0"), (F_IND_SET, "FUN_6f8a0ec0"), (F_IND_DEAD, "FUN_6f89aa30")):
        cs = b.rel_sites(fn)
        hs_ = sorted({b.func_of(a) or 0 for a, k, t in cs})
        check(not b.dword_refs(fn) and all(h in (F_PERFRAME, F_IND_ALT, F_IND_SHOW, F_IND_HIDE) for h in hs_),
              "%s：E8 调用站 %d（宿主 %s），无 dword 引用" % (label, len(cs), " ".join("FUN_%08x" % h for h in hs_) or "—"))
    st, refs = b.rel_sites(F_MASK_CTOR), b.dword_refs(F_MASK_CTOR)
    check(not st and not refs, "CPortraitMask 构造 FUN_6f3837f0：无 E8／E9、无 dword 引用（全镜像）")
    check(len(b.callers(F_GETCGUI)) == 479 and len(b.dword_refs(P_CGUI)) == 5, "CGameUI 取用体 FUN_6f34f3a0：E8 调用站 479；全局 [0x6fbe6350] dword 引用恰 5")


def sec_taint(b):
    say("")
    say("§5 CGameUI+0x1d8（profile 'healthbars'）读者污点扫描")
    md = hs.capstone.Cs(hs.capstone.CS_ARCH_X86, hs.capstone.CS_MODE_32)
    md.detail = True
    ents = sorted(b.entries)
    name, sva, vsize, raw, rsize = b.secs[0]
    res, nfun = ([], []), 0
    for k, ent in enumerate(ents):
        end = ents[k + 1] if k + 1 < len(ents) else ent + 0x4000
        if not sva <= ent < sva + rsize:
            continue
        try:
            blob = b.read(ent, min(max(end - ent, 1), 0x8000))
        except SystemExit:
            continue
        if PAT_1D8 not in blob:
            continue
        nfun += 1
        root = b.func_of(ent) or ent
        taint = {}
        if root != ent and root < ent:
            starts = [root] + [e for e in ents if root < e <= ent]
            for i, s0 in enumerate(starts):
                scan_1d8(b, md, s0, starts[i + 1] if i + 1 < len(starts) else ent + 0x4000, taint, res)
        else:
            scan_1d8(b, md, ent, end, taint, res)
    tb = b.data[raw:raw + rsize]
    raw_hits = tb.count(PAT_1D8)
    say("  .text 内字节模式 d8 01 00 00：%d 处；含该模式的函数：%d 个（入口表全量筛选）" % (raw_hits, nfun))
    for a, t, base in sorted(set(res[0])):
        say("    污点命中 0x%08x  %s （基址 %s＝CGameUI 指针，宿主 FUN_%08x）" % (a, t, base, b.func_of(a) or 0))
    for a, d in sorted(set(res[1])):
        say("    二级间接（未追踪）0x%08x  自 CGameUI+0x%03x 取指针（宿主 FUN_%08x）" % (a, d, b.func_of(a) or 0))
    got = sorted(set(res[0]))
    check(got == EXPECT_1D8, "污点命中恰 3 站＝写 0x6f0237ca（FUN_6f023310 偏好写入块）＋读 0x6f368fa8（FUN_6f368e90）＋读 0x6f36c342（FUN_6f36c240）⇒「healthbars 偏好零读者」不成立%s" % (
        "" if got == EXPECT_1D8 else " 实得=%r" % (got,)))
    check(sorted(set(res[1])) == EXPECT_2ND, "二级间接 8 站逐一列出（CGameUI+0x250／+0x3c8／+0x3bc；不据此下负结论）")
    cg = [a for a, sn in b.dword_refs(P_CGUI)]
    say("  全局 [0x6fbe6350] 引用：%s" % " ".join("%08x" % a for a in cg))


def sec_consts(b):
    say("")
    say("§6 串常量、浮点常量、倒数表与跳转表")
    bad = [("%08x" % va) for va, s in STRS.items() if b.cstr(va) != s]
    check(not bad, "%d 个串常量逐字节相同（portraitModelPath／%%u / %%u／空串／CInfoBar.cpp／CPortraitButton.cpp）%s" % (len(STRS), "" if not bad else " 不符=%r" % bad))
    bad = [("%08x" % va) for va, v in CONSTS.items() if b.u32(va) != v]
    for va, v in sorted(CONSTS.items()):
        say("  0x%08x = 0x%08x (%r)" % (va, v, struct.unpack("<f", struct.pack("<I", v))[0]))
    check(not bad, "%d 个常量位型逐 dword 相同（0.6／0.5／255.0／2.0／0.3／0.8／0.078125／生命阈值单元 0.6／倒数表前两项）%s" % (len(CONSTS), "" if not bad else " 不符=%r" % bad))
    jt = [b.u32(JT_DETAIL + 4 * i) for i in range(8)]
    check(jt == JT_DETAIL_EXP, "Detail 索引跳转表 0x6f398e30 八项＝%s" % " ".join("%08x" % v for v in jt))
    tb = b.read(T_RECIP, 1025 * 4)
    words = struct.unpack("<1025I", tb)
    say("  倒数表 0x6f952fc0（1025×int，.rdata）：T[0]=0x%08x T[1]=0x%08x T[1023]=0x%08x T[1024]=0x%08x sha256=%s" % (
        words[0], words[1], words[1023], words[1024], hashlib.sha256(tb).hexdigest()))
    check(hashlib.sha256(tb).hexdigest() == "00217ccf4688f6710bf65f677a8f4a81e535ab86997bcdbb2ce76c49265269b1" and b.sec(T_RECIP) == ".rdata", "倒数表 1025 项逐字节钉（两表首尾相接：第二表项＝T[idx+1]）")
    hb = b.read(T_HASH4, 16 * 4)
    say("  四键哈希表 0x6f964420（16×int）sha256=%s" % hashlib.sha256(hb).hexdigest())
    check(hashlib.sha256(hb).hexdigest() == "1d98b6505dac9f4ff4d68980f1d923e2256493807a85164fecef88c0f2a38a1f", "四键哈希表 16 项逐字节钉")
    sec = b.sec(P_ZERO)
    d = [s for s in b.secs if s[0] == sec][0]
    check(sec == ".data" and P_ZERO >= d[1] + d[4] and P_LIFETHRESH < d[1] + d[4], "[0x6fbb81d4] 在 .data 原始数据末尾 0x%08x 之后（BSS 运行期单元，像内无初值；运行期值 0.0f 引 E-0250）；[0x6fb593f4] 在原始数据内（像内 0.6f）" % (d[1] + d[4]))
    refs = sorted({b.func_of(a) or 0 for a, sn in b.dword_refs(P_LIFETHRESH)})
    say("  [0x6fb593f4] dword 引用 %d 处，宿主：%s" % (len(b.dword_refs(P_LIFETHRESH)), " ".join("%08x" % h for h in refs)))
    check(len(b.dword_refs(P_LIFETHRESH)) == 12 and F_PERFRAME in refs and 0x6F475EB0 in refs, "[0x6fb593f4] dword 引用恰 12 处，宿主含每帧回调 FUN_6f6512b0 与 FUN_6f475eb0（像内 0.6f；运行期写方未证）")


def main(argv):
    b = Bin(GAME)
    b.build_entries()
    if "--gen" in argv:
        for ent in WHOLE:
            n, h = b.whole(ent)
            print("    0x%08X: (%d, %r)," % (ent, n, h))
        tb = b.read(T_RECIP, 1025 * 4)
        print("RECIPI %s" % hashlib.sha256(tb).hexdigest())
        print("HASH4 %s" % hashlib.sha256(b.read(T_HASH4, 64)).hexdigest())
        return 0
    say("E-0333 对局肖像／信息面板与 HP·MP 条字节面探针 v1（HUD-EV Q3＋Q4，2026-12-05）")
    say("对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll；通道：capstone %s 线性解码＋E8／E9 rel32 与全镜像字节扫描＋污点扫描（Bin 复用 hudres_static）；零 REA job、零 War3.exe 启动" % hs.capstone.__version__)
    sec_identity(b)
    sec_vtable(b)
    sec_whole(b)
    sec_cites(b)
    sec_census(b)
    sec_taint(b)
    sec_consts(b)
    say("")
    say("断言 %d/%d" % (hs.COUNT[0], hs.COUNT[0] + hs.COUNT[1]))
    text = "\n".join(hs.OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0333-portrait-static.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if hs.COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % hs.COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0333-portrait-static.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if hs.COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
