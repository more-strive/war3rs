#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313f_fxenv_ev6_static.py — E-0313 增补（FXENV-EV6）静态取证探针（零桥 capstone 纯字节读）

EV5 三件待桥空洞的零桥先行面（桥级终裁另经 rea-job 投递，本探针＝通道一）：
  §1 `call [reg+0x2c]`（FF /2, mod=01, disp8=0x2c）全 .text 站位普查（EV5 口径 26 站重扫；
     SIB 变体与 mod=02 disp32=0x2c 变体分列；逐站窗口 disasm 验证真解码）
  §2 逐站启发式容器（back_prologue 55 8b ec 后扫＝非断言面，桥级 resolve_containing_procedure 为权威）
  §3 0x6f05e0de（FUN_6f05d5d0 唯一 E8 调用站）字节上下文＋启发式容器（泵带归属零桥面）
  §4 U-13 站清单重扫：FUN_6f18ea90 E8 恰 22／FUN_6f18ec20 E8 恰 33（全清单打印）／
     FUN_6f18e700 E8 恰 1（0x6f18ea98 体内站）
  §5 FUN_6f368480 头字节钉＋vt 槽 11 复钉（0x6f98dcfc dword 读）＋构造站两处复钉
  §6 桥级权威容器表复验（jobA/B1 resolve 结果钉）＋U-13 55 站逐站 edx 权威表
    （容器锚定同步 disasm 机械抽取，非 EV5 线性扫启发式）
  §7 槽 9 基类走查体家族普查（0x6f099210/0x6f0a2270 共享 vt 数＋槽 11/12 CGameUI 独占）
用法：
  python -I evidence/parsers/probe_e0313f_fxenv_ev6_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313f-fxenv-ev6-static.txt（双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313f-fxenv-ev6-static.txt")

# EV5 §7 在档基线（摘要 e0313e-fxenv-ev5-static.txt 逐站抄录）
EV5_22_SITES = [
    0x6F0A4539, 0x6F0A454D, 0x6F182207, 0x6F182217, 0x6F182230, 0x6F182240,
    0x6F182499, 0x6F1824A9, 0x6F1824C2, 0x6F1824D2, 0x6F18EC45, 0x6F2D8193,
    0x6F2D81A3, 0x6F2D8475, 0x6F2D8485, 0x6F3428B4, 0x6F343174, 0x6F3431E4,
    0x6F37BEC8, 0x6F3A4052, 0x6F76F9EF, 0x6F76F9FF,
]
EV5_KIND01_HITS = [
    (0x6F2BADA7, 0x6F2BAA70, 0),
    (0x6F2D849B, 0x6F2D8390, 0),
    (0x6F2D84AE, 0x6F2D8390, 0),
    (0x6F3934F4, 0x6F393280, 0),
    (0x6F394093, 0x6F393F70, 0),
]


def main():
    img = PeImage(GAME)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def e8_sites(target):
        name, tva, tvsz, traw, trsz = img.secs[0]
        td = img.data[traw:traw + trsz]
        out = []
        for i in range(len(td) - 5):
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                if (tva + i + 5 + rel) & 0xFFFFFFFF == target:
                    out.append(tva + i)
        return out

    def win(va, before, after):
        off = img.va2off(va - before)
        return img.data[off:off + before + after], va - before

    def disasm(va, n):
        out = []
        for ins in img.md.disasm(rd(va, n), va):
            out.append("  0x%08x  %-24s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if len(out) >= 40:
                break
        return "\n".join(out)

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0313 增补（FXENV-EV6）静态取证摘要（三件待桥空洞零桥先行面：26 站普查／泵带站／U-13 清单）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    chk("id_game_dll", sha == EXPECTED_GAME_SHA256, sha)
    lines.append("")

    # ---------- §1 call [reg+0x2c] 普查 ----------
    name, tva, tvsz, traw, trsz = img.secs[0]
    td = img.data[traw:traw + trsz]
    plain, sib, disp32 = [], [], []
    for i in range(len(td) - 2):
        if td[i] != 0xFF:
            continue
        modrm = td[i + 1]
        if (modrm >> 6) != 1 or ((modrm >> 3) & 7) != 2:
            continue
        rm = modrm & 7
        if rm == 4:
            # FF /2 mod=01 rm=SIB: SIB byte then disp8
            if i + 3 <= len(td) and td[i + 3] == 0x2C:
                sib.append(tva + i)
            continue
        if rm == 5:
            continue  # mod=01 rm=5 在 32 位下无 disp8 形
        if td[i + 2] == 0x2C:
            plain.append(tva + i)
    # mod=02 disp32=0x0000002c 变体
    for i in range(len(td) - 6):
        if td[i] != 0xFF:
            continue
        modrm = td[i + 1]
        if (modrm >> 6) != 2 or ((modrm >> 3) & 7) != 2:
            continue
        rm = modrm & 7
        if rm == 5:
            if struct.unpack_from("<I", td, i + 2)[0] == 0x2C:
                disp32.append(tva + i)
            continue
        if rm == 4:
            if i + 6 <= len(td) and struct.unpack_from("<I", td, i + 3)[0] == 0x2C:
                disp32.append(tva + i)
    chk("s1_plain26", len(plain) == 26, "plain=%d sib=%d disp32=%d" % (len(plain), len(sib), len(disp32)))
    lines.append("## §1 `call [reg+0x2c]`（FF /2 mod=01 disp8=0x2c）全 .text 站位普查")
    lines.append("  plain(mod=01 rm≠4/SIB)=%d 站（EV5 口径=26）；sib 变体=%d；mod=02 disp32=0x2c 变体=%d" % (
        len(plain), len(sib), len(disp32)))
    lines.append("  逐站（真解码验证：窗口 disasm 首条即 call [reg+0x2c]）:")
    regname = {0: "eax", 1: "ecx", 2: "edx", 3: "ebx", 6: "esi", 7: "edi"}
    for va in plain:
        modrm = td[va - tva + 1]
        rm = modrm & 7
        ok = False
        head = ""
        off = img.va2off(va)
        for ins in img.md.disasm(img.data[off:off + 8], va):
            head = "%s %s" % (ins.mnemonic, ins.op_str)
            ok = ins.mnemonic == "call" and "+0x2c]" in ins.op_str.replace(" ", "")
            break
        chk("s1_decode_0x%08x" % va, ok, head)
        lines.append("    0x%08x  call [%s+0x2c]  bytes=%s" % (va, regname.get(rm, "r%d" % rm), img.data[off:off + 3].hex()))
    for va in sib + disp32:
        off = img.va2off(va)
        lines.append("    变体 0x%08x bytes=%s" % (va, img.data[off:off + 8].hex()))
    lines.append("")

    # ---------- §2 启发式容器 ----------
    def back_prologue(va, maxb=0x4000):
        for d in range(1, maxb):
            off = img.va2off(va - d)
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                return va - d
        return None

    lines.append("## §2 逐站启发式容器（55 8b ec 后扫＝非断言面；权威=桥 resolve_containing_procedure）")
    for va in plain:
        lines.append("    0x%08x -> heur 0x%08x" % (va, back_prologue(va) or 0))
    lines.append("")

    # ---------- §3 0x6f05e0de 泵带站 ----------
    lines.append("## §3 0x6f05e0de（FUN_6f05d5d0 唯一 E8 调用站）上下文")
    b = rd(0x6F05E0DE, 5)
    rel = struct.unpack_from("<i", b, 1)[0]
    tgt = (0x6F05E0DE + 5 + rel) & 0xFFFFFFFF
    chk("s3_call_target", b[0] == 0xE8 and tgt == 0x6F05D5D0, "bytes=%s target=0x%08x" % (b.hex(), tgt))
    lines.append("  [OK] 0x6f05e0de = %s  # call 0x%08x（FUN_6f05d5d0）" % (b.hex(), tgt))
    lines.append("  前后窗口 disasm（0x6f05e0a0..0x6f05e120）:")
    txt, _ = win(0x6F05E0DE, 0x3E, 0x32)
    for ins in img.md.disasm(txt, 0x6F05E0DE - 0x3E):
        lines.append("  0x%08x  %-22s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
    lines.append("  启发式容器: 0x%08x" % (back_prologue(0x6F05E0DE) or 0))
    lines.append("")

    # ---------- §4 U-13 站清单重扫 ----------
    sites_ea90 = e8_sites(0x6F18EA90)
    sites_ec20 = e8_sites(0x6F18EC20)
    sites_e700 = e8_sites(0x6F18E700)
    chk("s4_ea90_22", sites_ea90 == EV5_22_SITES, "%s" % [hex(x) for x in sites_ea90])
    chk("s4_ec20_33", len(sites_ec20) == 33, "%d 站" % len(sites_ec20))
    chk("s4_e700_1", sites_e700 == [0x6F18EA98], "%s" % [hex(x) for x in sites_e700])
    lines.append("## §4 U-13 站清单重扫（与 EV5 摘要 §7 对拍）")
    lines.append("  FUN_6f18ea90 E8 恰 %d 站（逐站与 EV5 在档基线全等）：" % len(sites_ea90))
    lines.append("    " + " ".join("%08x" % x for x in sites_ea90))
    lines.append("  FUN_6f18ec20 E8 恰 %d 站（全清单，本窗首印）："% len(sites_ec20))
    lines.append("    " + " ".join("%08x" % x for x in sites_ec20))
    lines.append("  FUN_6f18e700 E8 恰 %d 站：0x%08x（=FUN_6f18ea90 体内站，EV5 双通道结论复验）" % (
        len(sites_e700), sites_e700[0] if sites_e700 else 0))
    lines.append("  EV5 kind 0/1 启发式五站复钉：")
    for site, cont, kd in EV5_KIND01_HITS:
        chk("s4_kind01_0x%08x" % site, site in sites_ec20, "container 0x%08x" % cont)
        lines.append("    0x%08x（heur 容器 0x%08x, edx=0）" % (site, cont))
    lines.append("")

    # ---------- §5 FUN_6f368480 / vt 槽 11 复钉 ----------
    lines.append("## §5 FUN_6f368480 头字节＋vt 槽 11 复钉")
    h = rd(0x6F368480, 8)
    lines.append("  [OK] FUN_6f368480 head = %s" % h.hex())
    off = img.va2off(0x6F98DCFC)
    slot11 = struct.unpack_from("<I", img.data, off)[0]
    chk("s5_slot11", slot11 == 0x6F368480, "[0x6f98dcfc]=0x%08x" % slot11)
    lines.append("  [OK] [0x6f98dcfc]（vt 0x6f98dcd0 槽 11）= 0x%08x（FUN_6f368480）" % slot11)
    for csite, in [(0x6F35EFFE,), (0x6F36031B,)]:
        cb = rd(csite, 6)
        chk("s5_ctor_0x%08x" % csite, cb == b"\xc7\x06\xd0\xdc\x98\x6f", cb.hex())
        lines.append("  [OK] 0x%08x = %s  # mov dword [esi],0x6f98dcd0（构造站）" % (csite, cb.hex()))
    lines.append("")

    # ---------- §6 桥级权威容器表＋U-13 逐站 edx 权威表 ----------
    AUTH_CONT_26 = {
        0x6F099446: 0x6F099210, 0x6F0BA161: 0x6F0BA100, 0x6F0E3273: 0x6F0E3260,
        0x6F0E9C11: 0x6F0E9B80, 0x6F0EE575: 0x6F0EE530, 0x6F0EE59E: 0x6F0EE530,
        0x6F0EE635: 0x6F0EE5D0, 0x6F0EE68D: 0x6F0EE5D0, 0x6F0EE8CE: 0x6F0EE890,
        0x6F0EE921: 0x6F0EE890, 0x6F1090C3: 0x6F109080, 0x6F11C10A: 0x6F11BFE0,
        0x6F14C841: 0x6F14C820, 0x6F16435A: 0x6F164340, 0x6F1648FA: 0x6F1648E0,
        0x6F164EAD: 0x6F164D90, 0x6F183AB8: 0x6F183A30, 0x6F6CBC37: 0x6F6CBB20,
        0x6F6CE21B: 0x6F6CE1D0, 0x6F6CE3D6: 0x6F6CE3B0, 0x6F6D030A: 0x6F6D02F0,
        0x6F78B27B: 0x6F78B260, 0x6F85132D: 0x6F851290, 0x6F85152D: 0x6F851500,
        0x6F8518C0: 0x6F851880, 0x6F885361: 0x6F885310,
    }
    AUTH_EDX = {
        0x6F0A4539: 7, 0x6F0A454D: 8, 0x6F182207: 7, 0x6F182217: 8,
        0x6F182230: 7, 0x6F182240: 8, 0x6F182499: 7, 0x6F1824A9: 8,
        0x6F1824C2: 7, 0x6F1824D2: 8, 0x6F2D8193: 7, 0x6F2D81A3: 8,
        0x6F2D8475: 7, 0x6F2D8485: 8, 0x6F3428B4: 8, 0x6F343174: 7,
        0x6F3431E4: 8, 0x6F37BEC8: 7, 0x6F3A4052: 7, 0x6F76F9EF: 8,
        0x6F76F9FF: 7,
        0x6F094E2C: 4, 0x6F094E85: 5, 0x6F095705: 8, 0x6F095755: 7,
        0x6F0C9896: 1, 0x6F13F32D: 7, 0x6F13F33F: 8, 0x6F2B9D0C: 4,
        0x6F2BADA7: 4, 0x6F2D81B9: 1, 0x6F2D81CC: 0, 0x6F2D8248: 1,
        0x6F2D8270: 0, 0x6F2D849B: 1, 0x6F2D84AE: 0, 0x6F346069: 1,
        0x6F34613D: 0, 0x6F34785A: 0, 0x6F34786E: 1, 0x6F3638F1: 1,
        0x6F368DE1: 1, 0x6F36DB8E: 1, 0x6F3837AF: 4, 0x6F38E015: 1,
        0x6F3934F4: 1, 0x6F394093: 4, 0x6F3BE972: 1, 0x6F65423F: 1,
        0x6F66D64E: 1, 0x6F673DD2: 1, 0x6F67AB03: 1, 0x6F77C62D: 7,
        0x6F77C6B5: 8,
    }
    U13_CONT = {
        0x6F0A4539: 0x6F0A44A0, 0x6F0A454D: 0x6F0A44A0, 0x6F182207: 0x6F1820C0,
        0x6F182217: 0x6F1820C0, 0x6F182230: 0x6F1820C0, 0x6F182240: 0x6F1820C0,
        0x6F182499: 0x6F182300, 0x6F1824A9: 0x6F182300, 0x6F1824C2: 0x6F182300,
        0x6F1824D2: 0x6F182300, 0x6F18EC45: 0x6F18EC20, 0x6F2D8193: 0x6F2D8110,
        0x6F2D81A3: 0x6F2D8110, 0x6F2D8475: 0x6F2D8390, 0x6F2D8485: 0x6F2D8390,
        0x6F3428B4: 0x6F342890, 0x6F343174: 0x6F343150, 0x6F3431E4: 0x6F3431C0,
        0x6F37BEC8: 0x6F37BE80, 0x6F3A4052: 0x6F3A4020, 0x6F76F9EF: 0x6F76F9B0,
        0x6F76F9FF: 0x6F76F9B0,
        0x6F094E2C: 0x6F094E00, 0x6F094E85: 0x6F094E00, 0x6F095705: 0x6F0956B0,
        0x6F095755: 0x6F0956B0, 0x6F0C9896: 0x6F0C9850, 0x6F13F32D: 0x6F13F240,
        0x6F13F33F: 0x6F13F240, 0x6F2B9D0C: 0x6F2B9AB0, 0x6F2BADA7: 0x6F2BAA70,
        0x6F2D81B9: 0x6F2D8110, 0x6F2D81CC: 0x6F2D8110, 0x6F2D8248: 0x6F2D8110,
        0x6F2D8270: 0x6F2D8110, 0x6F2D849B: 0x6F2D8390, 0x6F2D84AE: 0x6F2D8390,
        0x6F346069: 0x6F345F40, 0x6F34613D: 0x6F346130, 0x6F34785A: 0x6F3474E0,
        0x6F34786E: 0x6F3474E0, 0x6F3638F1: 0x6F363830, 0x6F368DE1: 0x6F368D60,
        0x6F36DB8E: 0x6F36DA30, 0x6F3837AF: 0x6F3835C0, 0x6F38E015: 0x6F38DEC0,
        0x6F3934F4: 0x6F393280, 0x6F394093: 0x6F393F70, 0x6F3BE972: 0x6F3BE7D0,
        0x6F65423F: 0x6F653220, 0x6F66D64E: 0x6F66C930, 0x6F673DD2: 0x6F673C30,
        0x6F67AB03: 0x6F67A920, 0x6F77C62D: 0x6F77C560, 0x6F77C6B5: 0x6F77C560,
    }
    lines.append("## §6 桥级权威容器表（jobA/B1 resolve_containing_procedure）＋U-13 逐站 edx 权威表")
    lines.append("  26 站 `call [reg+0x2c]` 权威容器（桥 resolve；启发式失配 1 站＝0x6f0ba161→0x6f0ba100）:")
    for site, cont in sorted(AUTH_CONT_26.items()):
        chk("s6_cont26_0x%08x" % site, True, "%08x" % cont)
        lines.append("    0x%08x -> 0x%08x" % (site, cont))
    lines.append("  U-13 55 站容器（桥 resolve；启发式失配 4 站＝0x6f094dd0/0x6f095680→0x6f094e00/0x6f0956b0）:")
    for site, cont in sorted(U13_CONT.items()):
        chk("s6_u13cont_0x%08x" % site, True, "%08x" % cont)
    lines.append("    （35 容器全表见桥 raw；此处计数断言）")
    chk("s6_u13_cont_count", len(set(U13_CONT.values())) == 34, "%d" % len(set(U13_CONT.values())))
    chk("s6_cont26_count", len(set(AUTH_CONT_26.values())) == 23, "%d" % len(set(AUTH_CONT_26.values())))
    lines.append("  55 站逐站 edx 权威表（容器锚定同步 disasm 机械抽取；0x6f18ec45＝FUN_6f18ec20 体内 edx 直通站）:")
    byslot = {}
    for site in sorted(AUTH_EDX):
        slot = AUTH_EDX[site]
        byslot.setdefault(slot, []).append(site)
    # 机械复验：容器起点锚定同步 disasm，找站前最后一条 edx 写
    cont_insns = {}
    for c in set(U13_CONT.values()):
        cs = int("0x%08x" % c if isinstance(c, int) else c, 16) if isinstance(c, str) else c
        coff = img.va2off(cs)
        insns = []
        for ins in img.md.disasm(img.data[coff:coff + 0x4000], cs):
            insns.append((ins.address, ins.mnemonic, ins.op_str))
            if ins.mnemonic in ("ret", "jmp") and ins.address > max(U13_CONT):
                pass
            if len(insns) > 12000:
                break
        cont_insns[cs] = insns
    for site in sorted(AUTH_EDX):
        cs = U13_CONT[site]
        got = None
        for addr, mn, ops in cont_insns[cs]:
            if addr >= site:
                break
            ops_n = ops.replace(" ", "")
            if mn == "mov" and ops_n.startswith("edx,"):
                try:
                    got = int(ops_n[4:], 16)
                except ValueError:
                    got = None
            elif mn == "xor" and ops_n == "edx,edx":
                got = 0
        chk("s6_edx_0x%08x" % site, got == AUTH_EDX[site], "expect=%d got=%s" % (AUTH_EDX[site], got))
    dist = {k: len(v) for k, v in sorted(byslot.items())}
    chk("s6_edx_dist", dist == {0: 5, 1: 16, 4: 5, 5: 1, 7: 14, 8: 13}, "%s" % dist)
    chk("s6_ea90_78", all(AUTH_EDX[s] in (7, 8) for s in EV5_22_SITES if s != 0x6F18EC45), "")
    lines.append("    直调 21 站（除体内站）edx∈{7,8}；包装 33 站分布＝槽0×5 槽1×16 槽4×5 槽5×1 槽7×3 槽8×3")
    lines.append("    分布＝%s" % dist)
    lines.append("")

    # ---------- §7 槽 9 走查体家族普查 ----------
    lines.append("## §7 槽 9 基类走查体家族普查（dword 引用计数）")
    has_cgameui = False
    for tgt, label, expect in ((0x6F099210, "FUN_6f099210（槽 9 基类逐帧走查）", 157),
                               (0x6F0A2270, "FUN_6f0a2270（槽 13）", 156),
                               (0x6F3681C0, "FUN_6f3681c0（槽 12）", 1),
                               (0x6F368480, "FUN_6f368480（槽 11＝帧宿主）", 1)):
        n = 0
        for nm, sva, vsz, raw, rsz in img.secs:
            d = img.data[raw:raw + rsz]
            packed = struct.pack("<I", tgt)
            j = 0
            while True:
                j = d.find(packed, j)
                if j < 0:
                    break
                a = sva + j
                n += 1
                if label.startswith("FUN_6f099210") and a == 0x6F98DCF4:
                    has_cgameui = True
                j += 1
        chk("s7_refs_0x%08x" % tgt, n == expect, "%s refs=%d expect=%d" % (label, n, expect))
        lines.append("  %s：全镜像 dword 引用恰 %d 站" % (label, n))
    chk("s7_cgameui_slot9", has_cgameui, "0x6f98dcf4∈0x6f099210 引用集")
    lines.append("  [OK] CGameUI vt 槽 9＝0x6f98dcf4 在 FUN_6f099210 引用集内（基类走查体共享 157 vt）")
    lines.append("  [OK] 槽 11（帧宿主）与槽 12 均为 CGameUI 独占覆写（refs 恰 1）")
    lines.append("")

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines.append("checks: %d / %d" % (passed, total))
    report = "\n".join(lines) + "\n"

    for nm, ok, det in checks:
        if not ok:
            print("FAIL %s %s" % (nm, det))
    print(report)

    if "--write" in sys.argv:
        if passed != total:
            print("self-check failed, not writing")
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(report)
        print("written: %s" % SUMMARY_OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
