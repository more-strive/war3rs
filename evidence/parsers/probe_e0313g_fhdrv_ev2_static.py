#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313g_fhdrv_ev2_static.py — E-0313 增补（FHDRV-EV2）静态取证探针（零桥 capstone 纯字节读）

消费注记八（FHDRV-W，R161）沿留六件的零桥取证面：
  §1 vt 表值定谳：CWorldFrameWar3/CGameUI 族 vt 0x6f98dcd0 全 57 槽 dump；渲染根/CSpriteFrame/
     CFrame 关键槽对照
  §2 走查体 FUN_6f099210 站位机械锚（e94a raw 伪码逐行对合）：槽 46/47/48/11/12/13/30 派发站、
     dt 递减站、latch 回存站、旗门站、DAT_6fbb9dfc/e00 交换站、剪裁带 callee 站
  §3 槽 12 FUN_6f3681c0：体界、FUN_6f363020 21 站、逐站实参指令普查（e0268 序 vs e0335 kind
     集仲裁）、slot10 全体窗（+0x390 读站归属勘误面）
  §4 槽 13 FUN_6f0a2270 全体＋E8 callee 集
  §5 槽 46/47 基体＋槽 48（=xor eax,eax;ret 4 空桩）＋槽 30（焦点安装+or bit4）＋bit4 清除镜像体
  §6 旗域写方普查：[reg+disp32 0xb0] 写站全 .text＋[reg+0xc] bit3 置站＋单例旗域绝对面
  §7 DAT 写方普查（全寄存器编码＋x87/SIB 形＋最长前缀优先）：9e14/9e18/9dfc/9e00/视口四值/
     帧数据/渲染根；9e14·9e18 读站面
  §8 `call [reg+0x24]`（槽 9 派发）全 .text 普查（已知站钉；容器分组）
  §9 树挂接：SMemAlloc(0x1c) 节点族（[wf+0x168]/[+0x16c]）、+0x168/+0x16c 站普查、渲染根写方、
     FUN_6f3602f0 调用方、CGameUI ctor wf 存放窗
  §10 p2→[+0x13c] 接线链（走查派发→帧宿主→施加体全窗）
  §11 FUN_6f09be30 根派发站窗
用法：
  python -I evidence/parsers/probe_e0313g_fhdrv_ev2_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313g-fhdrv-ev2-static.txt（双跑同哈希）。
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313g-fhdrv-ev2-static.txt")


def main():
    img = PeImage(GAME)
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def u32(va):
        return struct.unpack_from("<I", img.data, img.va2off(va))[0]

    name, tva, tvsz, traw, trsz = img.secs[0]
    td = img.data[traw:traw + trsz]

    def find_all(pat):
        out = []
        j = td.find(pat)
        while j >= 0:
            out.append(j)
            j = td.find(pat, j + 1)
        return out

    def e8_sites(target, lo=0, hi=0):
        out = []
        n = len(td) - 5
        i = 0 if lo == 0 else max(0, lo - tva)
        end = n if hi == 0 else min(n, hi - tva)
        while i < end:
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                if (tva + i + 5 + rel) & 0xFFFFFFFF == target:
                    out.append(tva + i)
            i += 1
        return out

    def next_head(va, limit=0x1000):
        for d in range(1, limit):
            off = img.va2off(va + d)
            if off is None:
                return None
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                return va + d
        return None

    def cc_head(va, maxb=0x300):
        """站前最近 int3 填充之后的字节＝真函数头（含 xor eax,eax;ret 小桩族）。"""
        for d in range(1, maxb):
            off = img.va2off(va - d)
            if off is None:
                break
            if img.data[off] == 0xCC:
                return va - d + 1
        return None

    def body_of(fn):
        """体界：[fn, 下一头)；线性 disasm 自头起，首个 int3 助记符或解码中断处＝体末。"""
        end = fn + 0x1000
        off = img.va2off(fn)
        last_end = fn
        try:
            for ins in img.md.disasm(img.data[off:off + 0x1000], fn):
                last_end = ins.address + ins.size
                if ins.mnemonic == "int3":
                    end = ins.address
                    break
        except Exception:
            end = last_end
        nh = next_head(fn)
        if nh and nh < end:
            end = nh
        return fn, end

    def disasm_lines(va, n, cap=400, vmin=0):
        out = []
        for ins in img.md.disasm(rd(va, n), va):
            if vmin and ins.address < vmin:
                continue
            out.append("  0x%08x  %-24s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if len(out) >= cap:
                break
        return out

    def back_prologue(va, maxb=0x4000):
        for d in range(1, maxb):
            off = img.va2off(va - d)
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                return va - d
        return 0

    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    chk("id_game_dll", sha == EXPECTED_GAME_SHA256, sha)
    lines.append("# E-0313 增补（FHDRV-EV2）静态取证摘要（消费注记八沿留六件：槽体六件/旗域写方/取值链交换与剪裁/DAT_6fbb9e18/根槽9派发/p2→+0x13c）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    lines.append("")

    # ---------- §1 vt 表值 ----------
    lines.append("## §1 vt 表值定谳")
    W3_VT = 0x6F98DCD0
    dump = [u32(W3_VT + 4 * i) for i in range(57)]
    lines.append("  CWorldFrameWar3/CGameUI 族 vt 0x6f98dcd0 全 57 槽（0x6f98dcd0..0x6f98ddb4）：")
    for i, v in enumerate(dump):
        lines.append("    slot%02d [+0x%02x] = 0x%08x" % (i, 4 * i, v))
    chk("s1_slot9", dump[9] == 0x6F099210, "0x%08x" % dump[9])
    chk("s1_slot11", dump[11] == 0x6F368480, "0x%08x" % dump[11])
    chk("s1_slot12", dump[12] == 0x6F3681C0, "0x%08x" % dump[12])
    chk("s1_slot13", dump[13] == 0x6F0A2270, "0x%08x" % dump[13])
    lines.append("  [OK] slot9=0x6f099210 slot11=0x6f368480 slot12=0x6f3681c0 slot13=0x6f0a2270")
    lines.append("  本窗槽值：slot30(+0x78)=0x%08x slot46(+0xb8)=0x%08x slot47(+0xbc)=0x%08x slot48(+0xc0)=0x%08x"
                 % (dump[30], dump[46], dump[47], dump[48]))
    rr_vt = 0x6F95A5C0
    rr = {o: u32(rr_vt + o) for o in (0x24, 0x2C, 0x30, 0x34, 0xB8, 0xBC, 0xC0)}
    lines.append("  渲染根 vt 0x6f95a5c0：slot9=0x%08x slot11=0x%08x slot12=0x%08x slot13=0x%08x slot46=0x%08x slot47=0x%08x slot48=0x%08x"
                 % (rr[0x24], rr[0x2C], rr[0x30], rr[0x34], rr[0xB8], rr[0xBC], rr[0xC0]))
    sf_vt = 0x6F95A8A4
    lines.append("  CSpriteFrame vt 0x6f95a8a4：slot46=0x%08x slot47=0x%08x slot48=0x%08x"
                 % (u32(sf_vt + 0xB8), u32(sf_vt + 0xBC), u32(sf_vt + 0xC0)))
    cf_vt = 0x6F95A760
    cf = {o: u32(cf_vt + o) for o in (0x2C, 0x30, 0x34)}
    chk("s1_cframe_slot11", cf[0x2C] == 0x6F0A2300, "0x%08x" % cf[0x2C])
    chk("s1_cspritef_slot13", u32(sf_vt + 0x34) == 0x6F0A2270, "0x%08x" % u32(sf_vt + 0x34))
    lines.append("  CFrame 基 vt 0x6f95a760：slot11=0x%08x（FUN_6f0a2300 施加体）slot12=0x%08x slot13=0x%08x"
                 % (cf[0x2C], cf[0x30], cf[0x34]))
    lines.append("")

    # ---------- §2 走查体站位 ----------
    lines.append("## §2 走查体 FUN_6f099210 站位机械锚（e94a raw 伪码逐行对合）")
    BODY0 = 0x6F099210
    _, BODY1 = body_of(BODY0)
    lines.append("  体界 [0x%08x, 0x%08x)（体长=%d B；e0216 口径 1014 B）" % (BODY0, BODY1, BODY1 - BODY0))

    def vt_call_sites(disp, lo, hi):
        out = []
        for i in range(lo - tva, hi - tva - 2):
            if td[i] != 0xFF:
                continue
            modrm = td[i + 1]
            if (modrm >> 6) == 1 and ((modrm >> 3) & 7) == 2 and (modrm & 7) != 4 and td[i + 2] == disp:
                out.append((tva + i, "disp8"))
            if (modrm >> 6) == 2 and ((modrm >> 3) & 7) == 2 and (modrm & 7) != 4 and \
                    struct.unpack_from("<I", td, i + 2)[0] == disp:
                out.append((tva + i, "disp32"))
        return out

    for disp, label in ((0xB8, "槽46"), (0xBC, "槽47"), (0xC0, "槽48"), (0x78, "槽30"),
                        (0x2C, "槽11"), (0x30, "槽12"), (0x34, "槽13"), (0x24, "槽9子链")):
        st = vt_call_sites(disp, BODY0, BODY1)
        chk("s2_slot_%s" % label, len(st) >= 1, "%s" % ["0x%08x/%s" % (a, k) for a, k in st])
        lines.append("  %s（vt+0x%02x）体内站：%s" % (label, disp, ["0x%08x(%s)" % (a, k) for a, k in st]))
    dtb = rd(0x6F099460, 9)
    chk("s2_dt_station", dtb[0] == 0xF3 and dtb[1] == 0x0F and dtb[2] == 0x5C and
        struct.unpack_from("<I", dtb, 4)[0] == 0x6FBB9E18, dtb.hex())
    lines.append("  dt 递减站 0x6f099460 = %s  # subss xmm0,[0x6fbb9e18]（param_1[1] 值传递减）" % dtb.hex())
    b0w = []
    for j in find_all(struct.pack("<I", 0xB0)):
        for r in range(8):
            pre = b"\x89" + bytes([0x80 | r])
            L = 2
            if j >= L and td[j - L:j] == pre and BODY0 <= tva + j - L < BODY1:
                b0w.append((tva + j - L, "mov reg"))
        for grp, kind in ((0x88, "or"), (0xA0, "and"), (0xB0, "xor"), (0xA8, "sub")):
            for r in range(8):
                pre = b"\x83" + bytes([grp | r])
                L = 2
                if j >= L and td[j - L:j] == pre and BODY0 <= tva + j - L < BODY1:
                    b0w.append((tva + j - L, "%s imm8=0x%02x" % (kind, td[j + 4])))
    chk("s2_latch_store", any(a == 0x6F0995E8 and k == "mov reg" for a, k in b0w), "%s" % b0w)
    lines.append("  体内 [reg+0xb0] 写站：%s（0x6f0995e8=mov [edi+0xb0],eax＝尾 latch |=0x20 回存站）" % b0w)
    for tgt in (0x6FBB9DFC, 0x6FBB9E00):
        st = []
        for j in find_all(struct.pack("<I", tgt)):
            if j >= 2 and td[j - 2] in (0x89, 0x8B) and (td[j - 1] >> 6) == 0 and (td[j - 1] & 7) == 5:
                va = tva + j - 2
                if BODY0 <= va < BODY1:
                    st.append((va, "mov" if td[j - 2] == 0x89 else "ldr"))
        chk("s2_swap_0x%08x" % tgt, len(st) == 2, "%s" % ["0x%08x/%s" % x for x in st])
        lines.append("  基 A 交换域 0x%08x 体内站恰 %d：%s（伪码行 57-60/164-168 两处交换对合）" % (tgt, len(st), ["0x%08x(%s)" % x for x in st]))
    for callee in (0x6F098690, 0x6F78A1D0, 0x6F0E3980):
        st_all = e8_sites(callee)
        st_body = [a for a in st_all if BODY0 <= a < BODY1]
        lines.append("  0x%08x 全 .text E8 恰 %d 站；体内站：%s" % (callee, len(st_all), ["0x%08x" % a for a in st_body]))
    st_a1d0 = e8_sites(0x6F78A1D0)
    chk("s2_a1d0_pair", len(st_a1d0) == 2 and all(BODY0 <= a < BODY1 for a in st_a1d0),
        "%s（翻转推支 0x6f099377＋还原弹支 0x6f099541＝剪裁推弹对称对，全镜像恰两站全在走查体内）" %
        ["0x%08x" % a for a in st_a1d0])
    lines.append("  头+旗门窗（0x6f099210..+0x68）：")
    for l in disasm_lines(BODY0, 0x68):
        lines.append(l)
    lines.append("  翻转/取值链窗（0x6f0992c0..0x6f099300）：")
    for l in disasm_lines(0x6F0992C0, 0x40):
        lines.append(l)
    lines.append("  派发实参窗（0x6f099414..0x6f099466）：")
    for l in disasm_lines(0x6F099414, 0x52):
        lines.append(l)
    lines.append("  子链环窗（0x6f099466..0x6f09949a）：")
    for l in disasm_lines(0x6F099466, 0x34):
        lines.append(l)
    lines.append("  latch/槽30 尾窗（0x6f0995d4..0x6f099614）：")
    for l in disasm_lines(0x6F0995D4, 0x40):
        lines.append(l)
    lines.append("")

    # ---------- §3 槽 12 / slot10 ----------
    lines.append("## §3 槽 12 FUN_6f3681c0＋slot10 FUN_6f3683f0")
    h12 = rd(0x6F3681C0, 8)
    _, b12 = body_of(0x6F3681C0)
    lines.append("  slot12 head = %s（push esi/mov esi,ecx 形）；体界 [0x6f3681c0, 0x%08x)（体长=%d B）"
                 % (h12.hex(), b12, b12 - 0x6F3681C0))
    st_all_63020 = e8_sites(0x6F363020)
    st_body = [a for a in st_all_63020 if 0x6F3681C0 <= a < b12]
    chk("s3_636020_21", len(st_body) == 21, "%d 站 %s" % (len(st_body), ["%08x" % a for a in st_body]))
    lines.append("  FUN_6f363020 全 .text E8 恰 %d 站；slot12 体界内恰 %d 站" % (len(st_all_63020), len(st_body)))
    lines.append("  逐站前 0x1c 字节内 imm 承载指令普查（层号仲裁原始材料）：")
    for site in st_body:
        seg = rd(site - 0x1C, 0x1C)
        imms = []
        for ins in img.md.disasm(seg, site - 0x1C):
            if ins.address >= site:
                break
            ops = ins.op_str.replace(" ", "")
            if ins.mnemonic == "push" and ops.startswith("0x"):
                imms.append("push %s" % ops)
            elif ins.mnemonic in ("mov", "movss") and ",0x" in ops:
                imms.append("%s %s" % (ins.mnemonic, ins.op_str))
            elif ins.mnemonic == "xor" and ops == "esi,esi":
                imms.append("xor esi,esi")
        lines.append("    0x%08x  <- %s" % (site, "; ".join(imms) if imms else "(无 imm 指令)"))
    lines.append("  slot12 全体 disasm：")
    for l in disasm_lines(0x6F3681C0, b12 - 0x6F3681C0):
        lines.append(l)
    lines.append("  slot10 FUN_6f3683f0 全体窗（+0x390 读站 0x6f36842c 归属勘误面＝EV5 §C 记 slot12、实属 slot10）：")
    for l in disasm_lines(0x6F3683F0, 0x6F368480 - 0x6F3683F0):
        lines.append(l)
    lines.append("")

    # ---------- §4 槽 13 ----------
    lines.append("## §4 槽 13 FUN_6f0a2270 全体（还原体）")
    _, b13 = body_of(0x6F0A2270)
    lines.append("  体界 [0x6f0a2270, 0x%08x)（体长=%d B）" % (b13, b13 - 0x6F0A2270))
    callees13 = []
    i = 0x6F0A2270 - tva
    while i < b13 - tva - 5:
        if td[i] == 0xE8:
            rel = struct.unpack_from("<i", td, i + 1)[0]
            callees13.append((tva + i, (tva + i + 5 + rel) & 0xFFFFFFFF))
        i += 1
    lines.append("  E8 callee 集：%s" % ["0x%08x->0x%08x" % x for x in callees13])
    chk("s4_restore_2800", (0x6F0A2298, 0x6F0A2800) in callees13,
        "%s" % ["%08x->%08x" % x for x in callees13])
    lines.append("  （e0304 事实㉛「尾 0x6f0a22a8」勘误候选：0x6f0a22a8＝0x6f0a22a3 call 后返回地址，真字节站＝0x6f0a2298→FUN_6f0a2800 与 0x6f0a22a3→FUN_6f0a2840）")
    for l in disasm_lines(0x6F0A2270, b13 - 0x6F0A2270):
        lines.append(l)
    lines.append("")

    # ---------- §5 槽体 46/47/48/30/镜像 ----------
    lines.append("## §5 槽体：46/47 基体＋48 空桩＋30 空桩＋bit4 写方两 helper")
    lines.append("  slot48 体（0x%08x）：" % dump[48])
    sb = rd(dump[48], 5)
    chk("s5_slot48_stub", sb == b"\x33\xc0\xc2\x04\x00", sb.hex())
    lines.append("    head = %s  # xor eax,eax; ret 4（return-0 空桩，e0059 槽48 return 0 字节坐实）" % sb.hex())
    sb30 = rd(dump[30], 2)
    chk("s5_slot30_ret", sb30[0] == 0xC3, sb30.hex())
    lines.append("  slot30 体（0x%08x）= %s  # 单字节 ret 空桩（0x6f09ba90/0x6f09baa0/0x6f09bab0/0x6f09bac0＝16B 对齐 1 字节 ret 桩族）"
                 % (dump[30], sb30.hex()))
    lines.append("    ⇒ 走查尾「槽 30 注册」（latch 置位后 call vt+0x78，站 0x6f0995f0）对本类＝空调用")
    for va, note in ((0x6F09BB16, "or bit4＋焦点安装臂（call FUN_6f09c170）"), (0x6F09B991, "and ~bit4＋焦点释放臂（call FUN_6f09bf80）")):
        hcc = cc_head(va)
        lines.append("  bit4 写方 helper：%s——站 0x%08x，cc_head=0x%08x" % (note, va, hcc or 0))
        if hcc:
            for l in disasm_lines(hcc, 0x30):
                lines.append(l)
    for label, fn in (("slot46", 0x6F0A20F0), ("slot47", 0x6F0A1F80), ("slot30", dump[30])):
        h0, b1 = body_of(fn)
        acc = {}
        for j in find_all(struct.pack("<I", 0xB0)) + find_all(struct.pack("<I", 0x0C)):
            for pre, tag in ((b"\x89\x87", "mov[edi+0xb0],eax"), (b"\x89\x86", "mov[esi+0xb0],esi"),
                             (b"\x89\x81", "mov[ecx+0xb0],eax"), (b"\x89\x8e", "mov[esi+0xb0],ecx"),
                             (b"\x89\x96", "mov[esi+0xb0],edx"), (b"\x89\x97", "mov[edi+0xb0],edx"),
                             (b"\x83\x8e", "OP[esi+0xb0],imm8"), (b"\x83\xa6", "OP[esi+0xb0],imm8"),
                             (b"\x83\xb6", "OP[esi+0xb0],imm8"),
                             (b"\x83\x4e", "OP[esi+0xc],imm8"), (b"\x83\x4f", "OP[edi+0xc],imm8"),
                             (b"\x83\x7e", "CMP[esi+0xc],imm8")):
                L = len(pre)
                if j >= L and td[j - L:j] == pre:
                    va = tva + j - L
                    if h0 <= va < b1:
                        acc[va] = tag + ("/0x%02x" % td[j + 4] if pre[0] == 0x83 else "")
        lines.append("  --- %s（head 0x%08x，体长=%d B）+0xb0/+0xc 访问站：%s"
                     % (label, fn, b1 - fn, sorted(("0x%08x" % k, v) for k, v in acc.items())))
        cal = []
        i = fn - tva
        while i < b1 - tva - 5 and len(cal) < 10:
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                cal.append((tva + i, (tva + i + 5 + rel) & 0xFFFFFFFF))
            i += 1
        lines.append("      E8 callee（前 10）：%s" % ["%08x->%08x" % x for x in cal])
    lines.append("  slot46 全体 disasm：")
    for l in disasm_lines(0x6F0A20F0, body_of(0x6F0A20F0)[1] - 0x6F0A20F0):
        lines.append(l)
    lines.append("  slot47 全体 disasm：")
    for l in disasm_lines(0x6F0A1F80, body_of(0x6F0A1F80)[1] - 0x6F0A1F80):
        lines.append(l)
    lines.append("")

    # ---------- §6 旗域写方普查 ----------
    lines.append("## §6 旗域写方普查（+0xb0 disp32 写站全 .text）")
    PREF = []
    for r in range(8):
        m = bytes([0x80 | r])
        PREF += [
            (b"\xc7" + m, 4, "mov imm32"),
            (b"\x89" + m, 0, "mov reg"),
            (b"\xc6" + m, 1, "mov byte"),
            (b"\x83" + bytes([0x88 | r]), 1, "or"),
            (b"\x83" + bytes([0xA0 | r]), 1, "and"),
            (b"\x83" + bytes([0xB0 | r]), 1, "xor"),
            (b"\x83" + bytes([0xA8 | r]), 1, "sub"),
            (b"\x81" + bytes([0x88 | r]), 4, "or imm32"),
            (b"\x81" + bytes([0xA0 | r]), 4, "and imm32"),
            (b"\xf3\x0f\x11" + m, 0, "movss"),
            (b"\x0f\x11" + m, 0, "movups"),
            (b"\x0f\x29" + m, 0, "movaps"),
        ]

    def scan_disp32_write(disp):
        hits = {}
        pat = struct.pack("<I", disp)
        for j in find_all(pat):
            best = None
            for pre, ilen, kind in sorted(PREF, key=lambda t: -len(t[0])):
                L = len(pre)
                if j >= L and td[j - L:j] == pre:
                    imm = 0
                    if ilen == 4:
                        imm = struct.unpack_from("<I", td, j + 4)[0]
                    elif ilen == 1:
                        imm = td[j + 4]
                    best = (tva + j - L, kind, imm)
                    break
            if best:
                hits[best[0]] = best[1:]
        return sorted((k, v[0], v[1]) for k, v in hits.items())

    b0_hits = scan_disp32_write(0xB0)
    lines.append("  [reg+disp32 0xb0] 写站恰 %d：" % len(b0_hits))
    fam_ranges = [(0x6F099210, body_of(0x6F099210)[1]), (0x6F0A20F0, body_of(0x6F0A20F0)[1]),
                  (0x6F0A1F80, body_of(0x6F0A1F80)[1]), (0x6F0A3430, body_of(0x6F0A3430)[1]),
                  (0x6F0A3BA0, body_of(0x6F0A3BA0)[1]), (dump[30], body_of(dump[30])[1]),
                  (0x6F3681C0, body_of(0x6F3681C0)[1]), (0x6F368480, body_of(0x6F368480)[1])]

    def fam_tag(va):
        for h, b in fam_ranges:
            if h <= va < b:
                return "FAMILY(0x%08x)" % h
        return "heur 0x%08x" % back_prologue(va)

    for site, kind, imm in b0_hits:
        lines.append("    0x%08x  %-9s imm=0x%x  [%s]" % (site, kind, imm, fam_tag(site)))
    s47 = any(0x6F0A1F80 <= s < body_of(0x6F0A1F80)[1] and k == "or" and im == 8 for s, k, im in b0_hits)
    s46 = any(0x6F0A20F0 <= s < body_of(0x6F0A20F0)[1] and k == "mov reg" for s, k, im in b0_hits)
    s30stub = not any(dump[30] <= s < body_of(dump[30])[1] for s, _, _ in b0_hits)
    sw = any(s == 0x6F0995E8 for s, k, im in b0_hits)
    chk("s6_slot47_or8", s47, "")
    chk("s6_slot46_store", s46, "")
    chk("s6_slot30_stub_nob0", s30stub, "slot30 体（单字节 ret）体界内零 +0xb0 站")
    chk("s6_walk_latch_store", sw, "")
    chk("s6_slot52_53_nob0", not any(body_of(0x6F0A3430)[0] <= s < body_of(0x6F0A3430)[1] or
                                     body_of(0x6F0A3BA0)[0] <= s < body_of(0x6F0A3BA0)[1] for s, _, _ in b0_hits),
        "e0059 槽52/53 位0 写法＝体界内零 +0xb0 站（未证实面）")
    lines.append("  [判定] slot47 体 or bit3(0x8)；slot46 体回存站；slot30 体＝单字节 ret 空桩（体界内零 +0xb0 站）；"
                 "walk 体 latch 回存＝0x6f0995e8；槽52/53 体界内零 +0xb0 站（e0059「槽52/53 写 +0xb0 位0」byte 级未证实＝勘误候选）；"
                 "bit4(0x10) 写方＝焦点安装/释放两 helper＋0x6f0996e0 派发体（非走查旗门域）")
    c_hits = []
    for j in find_all(b"\x0c\x08"):
        if j >= 2 and td[j - 2] == 0x83 and 0x48 <= td[j - 1] <= 0x4F:
            c_hits.append((tva + j - 2, td[j + 2]))
    lines.append("  [reg+0xc] OR bit3 站恰 %d：%s" % (len(c_hits),
                 ["0x%08x/0x%02x[%s]" % (s, im, fam_tag(s)) for s, im in sorted(c_hits)]))
    for tgt, note in ((0x6FBE6400, "[CGameUI 单例+0xb0] 旗域"), (0x6FBE635C, "[单例+0xc] 翻转位")):
        hits = scan_disp32_write(tgt)
        lines.append("  绝对 0x%08x（%s）写站恰 %d：%s" % (tgt, note, len(hits),
                     ["0x%08x/%s/0x%x" % h for h in hits]))
    lines.append("")

    # ---------- §7 DAT 写方普查 ----------
    lines.append("## §7 DAT 绝对 disp32 写方普查（全寄存器/x87/SIB 形）")
    ABS_FORMS = []
    for r in range(8):
        m = bytes([0x05 | (r << 3)])
        ABS_FORMS += [
            (b"\x89" + m, 0, "mov reg"),
            (b"\x01" + m, 0, "add reg"), (b"\x09" + m, 0, "or reg"),
            (b"\x29" + m, 0, "sub reg"), (b"\x31" + m, 0, "xor reg"),
            (b"\xf3\x0f\x11" + m, 0, "movss"),
            (b"\x0f\x11" + m, 0, "movups"), (b"\x0f\x29" + m, 0, "movaps"),
        ]
    ABS_FORMS += [
        (b"\xc7\x05", 4, "mov imm32"), (b"\xc6\x05", 1, "mov byte imm8"),
        (b"\x83\x0d", 1, "or imm8"), (b"\x83\x25", 1, "and imm8"),
        (b"\x83\x35", 1, "xor imm8"), (b"\x83\x2d", 1, "sub imm8"),
        (b"\x81\x0d", 4, "or imm32"), (b"\x81\x25", 4, "and imm32"),
        (b"\xa3", 0, "mov [m32],eax"),
        (b"\xd9\x15", 0, "fst dword"), (b"\xd9\x1d", 0, "fstp dword"),
        (b"\xdd\x1d", 0, "fstp qword"),
        (b"\xc7\x04\x25", 4, "mov imm32(sib)"), (b"\x89\x04\x25", 0, "mov reg(sib)"),
        (b"\xf3\x0f\x11\x04\x25", 0, "movss(sib)"), (b"\x0f\x29\x04\x25", 0, "movaps(sib)"),
        (b"\x0f\x11\x04\x25", 0, "movups(sib)"),
    ]

    def scan_abs(tgt):
        hits = {}
        pat = struct.pack("<I", tgt)
        for j in find_all(pat):
            best = None
            for pre, ilen, kind in sorted(ABS_FORMS, key=lambda t: -len(t[0])):
                L = len(pre)
                if j >= L and td[j - L:j] == pre:
                    imm = 0
                    if ilen == 4:
                        imm = struct.unpack_from("<I", td, j + 4)[0]
                    elif ilen == 1:
                        imm = td[j + 4]
                    best = (tva + j - L, kind, imm)
                    break
            if best:
                hits[best[0]] = best[1:]
        return sorted((k, v[0], v[1]) for k, v in hits.items())

    READ_FORMS = []
    for r in range(8):
        m = bytes([0x05 | (r << 3)])
        READ_FORMS += [(b"\x8b" + m, "mov reg"), (b"\xf3\x0f\x10" + m, "movss"),
                       (b"\x0f\x10" + m, "movups"), (b"\x0f\x28" + m, "movaps")]
    READ_FORMS += [(b"\xa1", "mov eax,[m32]"), (b"\xd9\x05", "fld")]

    def scan_abs_read(tgt):
        hits = {}
        pat = struct.pack("<I", tgt)
        for j in find_all(pat):
            best = None
            for pre, kind in sorted(READ_FORMS, key=lambda t: -len(t[0])):
                L = len(pre)
                if j >= L and td[j - L:j] == pre:
                    best = (tva + j - L, kind)
                    break
            if best:
                hits[best[0]] = best[1]
        return sorted((k, v) for k, v in hits.items())

    TARGETS = [
        (0x6FBB9E14, "DAT_6fbb9e14（帧数据[1] dt 种子）"),
        (0x6FBB9E18, "DAT_6fbb9e18（走查块 dt 步长）"),
        (0x6FBB9DFC, "DAT_6fbb9dfc（基 A 交换对 0）"),
        (0x6FBB9E00, "DAT_6fbb9e00（基 A 交换对 1）"),
        (0x6FBB9E28, "DAT_6fbb9e28（视口四值 0）"),
        (0x6FBB9E2C, "DAT_6fbb9e2c（视口四值 1）"),
        (0x6FBB9E30, "DAT_6fbb9e30（视口四值 2）"),
        (0x6FBB9E34, "DAT_6fbb9e34（视口四值 3）"),
        (0x6FBB9DCC, "DAT_6fbb9dcc（帧数据 [0]）"),
        (0x6FBB9DD0, "帧数据 [+4]"),
        (0x6FBB9D88, "渲染根全局"),
    ]
    for tgt, note in TARGETS:
        hits = scan_abs(tgt)
        lines.append("  0x%08x（%s）写站恰 %d：%s" % (tgt, note, len(hits),
                     ["0x%08x/%s/0x%x" % h for h in hits]))
    for tgt, note in ((0x6FBB9E14, "9e14 读站"), (0x6FBB9E18, "9e18 读站")):
        rh = scan_abs_read(tgt)
        lines.append("  %s 恰 %d：%s" % (note, len(rh), ["0x%08x/%s" % x for x in rh]))
    cb = rd(0x6F09CA17, 10)
    chk("s7_9e18_clear", cb[:6] == b"\xc7\x05" + struct.pack("<I", 0x6FBB9E18) and
        struct.unpack_from("<I", cb, 6)[0] == 0, cb.hex())
    lines.append("  [OK] 0x6f09ca17 = %s  # mov dword [0x6fbb9e18],0（清零站，e0335c 钉复验）" % cb.hex())
    lines.append("  [0x6f950d8c] 常量值 = %s（f32=%r）" % (
        struct.pack("<I", u32(0x6F950D8C)).hex(), struct.unpack("<f", struct.pack("<I", u32(0x6F950D8C)))[0]))
    lines.append("  9e14 覆盖形写扫描（16B/qword 形 disp∈{9e08,9e0c,9e10}＋精确 9e14 全形）：")
    cov = []
    for disp in (0x6FBB9E08, 0x6FBB9E0C, 0x6FBB9E10, 0x6FBB9E14):
        for site, kind, imm in scan_abs(disp):
            if kind in ("movups", "movaps", "movss", "fst dword", "fstp dword", "fstp qword",
                        "movups(sib)", "movaps(sib)", "movss(sib)"):
                cov.append((site, hex(disp), kind))
    lines.append("    %s" % cov)
    lines.append("  9e18 步长计算域窗（FUN_6f09be30 内 0x6f09be90..0x6f09bf30）：")
    for l in disasm_lines(0x6F09BE90, 0xA0):
        lines.append(l)
    lines.append("  9e18 写站群容器窗（0x6f09d340..0x6f09d3a0）：")
    for l in disasm_lines(0x6F09D340, 0x60):
        lines.append(l)
    lines.append("  9e18 写站 0x6f0991da 容器窗（0x6f0991a0..0x6f0991f0）：")
    for l in disasm_lines(0x6F0991A0, 0x50):
        lines.append(l)
    lines.append("")

    # ---------- §8 call [reg+0x24] 普查 ----------
    lines.append("## §8 `call [reg+0x24]`（槽 9 派发）全 .text 普查")
    plain24, sib24, d32_24 = [], [], []
    for i in range(len(td) - 3):
        if td[i] != 0xFF:
            continue
        modrm = td[i + 1]
        if (modrm >> 6) == 1 and ((modrm >> 3) & 7) == 2:
            rm = modrm & 7
            if rm == 4:
                if i + 3 <= len(td) and td[i + 3] == 0x24:
                    sib24.append(tva + i)
            elif rm != 5 and td[i + 2] == 0x24:
                plain24.append(tva + i)
    for i in range(len(td) - 6):
        if td[i] != 0xFF:
            continue
        modrm = td[i + 1]
        if (modrm >> 6) == 2 and ((modrm >> 3) & 7) == 2:
            rm = modrm & 7
            if rm == 4:
                if i + 6 <= len(td) and struct.unpack_from("<I", td, i + 3)[0] == 0x24:
                    d32_24.append(tva + i)
            elif rm != 5:
                if struct.unpack_from("<I", td, i + 2)[0] == 0x24:
                    d32_24.append(tva + i)
    all24 = sorted(plain24 + sib24 + d32_24)
    lines.append("  plain(mod=01 disp8)=%d 站；sib=%d；mod=02 disp32=%d；合计=%d" % (
        len(plain24), len(sib24), len(d32_24), len(all24)))
    groups = {}
    for va in all24:
        off = img.va2off(va)
        head = ""
        ok = False
        for ins in img.md.disasm(img.data[off:off + 9], va):
            head = "%s %s" % (ins.mnemonic, ins.op_str)
            ok = ins.mnemonic == "call" and "+0x24]" in ins.op_str.replace(" ", "")
            break
        chk("s8_decode_0x%08x" % va, ok, head)
        hc = back_prologue(va)
        groups.setdefault(hc, []).append(va)
    lines.append("  容器分组（heur 55 8b ec；站数 容器）：")
    for hc in sorted(groups):
        lines.append("    0x%08x ×%d：%s" % (hc, len(groups[hc]), " ".join("%08x" % a for a in groups[hc])))
    chk("s8_root_site", 0x6F09BF29 in all24, "")
    chk("s8_walk_site", 0x6F09947A in all24, "")
    lines.append("  [钉] 0x6f09bf29（FUN_6f09be30 根派发）∈表；0x6f09947a（走查子链）∈表；"
                 "其余站属各类自有 vt+0x24 槽派发（receiver 静态不可辨＝普查收口面）")
    lines.append("")

    # ---------- §9 树挂接 ----------
    lines.append("## §9 树挂接（SMemAlloc(0x1c) 节点族＋渲染根写方）")
    alloc_sites = [tva + j for j in find_all(b"\x68\xb0\xde\x98\x6f")]
    lines.append("  push 0x6f98deb0（SMemAlloc 名参）全 .text 恰 %d 站：%s" % (len(alloc_sites), ["0x%08x" % a for a in alloc_sites]))
    for a in alloc_sites[1:3]:
        lines.append("   站 0x%08x 前后窗：" % a)
        for l in disasm_lines(a - 0x18, 0x48):
            lines.append(l)
    for tgt, note in ((0x168, "[obj+0x168] 节点指针"), (0x16C, "[obj+0x16c] 节点指针")):
        hits = {}
        pat = struct.pack("<I", tgt)
        for j in find_all(pat):
            for r in range(8):
                for op, kind in ((0x8B, "r"), (0x89, "w")):
                    pre = bytes([op, 0x80 | r])
                    if j >= 2 and td[j - 2:j] == pre:
                        hits[tva + j - 2] = kind
        lines.append("  %s disp32 站恰 %d：%s" % (note, len(hits),
                     ["0x%08x/%s[heur 0x%08x]" % (s, k, back_prologue(s)) for s, k in sorted(hits.items())]))
    st3602 = e8_sites(0x6F3602F0)
    st3611 = e8_sites(0x6F361130)
    lines.append("  FUN_6f361130（FUN_6f3602f0 唯一调用容器）E8 调用方恰 %d：%s（容器：%s）" % (
        len(st3611), ["0x%08x" % a for a in st3611],
        ["0x%08x" % back_prologue(a) for a in st3611]))
    lines.append("  FUN_6f3602f0 E8 调用方恰 %d：%s（容器 heur：%s；cc_head：%s）" % (
        len(st3602), ["0x%08x" % a for a in st3602],
        ["0x%08x" % back_prologue(a) for a in st3602],
        ["0x%08x" % (cc_head(a) or 0) for a in st3602]))
    if st3602:
        lines.append("   首调用方前窗：")
        for l in disasm_lines(st3602[0] - 0x30, 0x38):
            lines.append(l)
    _, bctor = body_of(0x6F35EFB0)
    lines.append("  wf ctor FUN_6f35efb0 体界 [0x6f35efb0, 0x%08x)；体界内 +0x168/+0x16c 触点："
                 % bctor)
    for tgt in (0x168, 0x16C):
        pat = struct.pack("<I", tgt)
        for j in find_all(pat):
            va = tva + j - 2
            if 0x6F35EFB0 <= va < bctor and j >= 2 and (td[j - 2] >> 6) == 2 and ((td[j - 1] >> 3) & 7) != 4:
                opn = {"0x89": "mov", "0x8b": "ldr", "0xc7": "mov imm"}.get("%02x" % td[j - 2], "op%02x" % td[j - 2])
                lines.append("    0x%08x  %s [esi+0x%x]  bytes=%s" % (
                    va, opn, tgt, img.data[img.va2off(va):img.va2off(va) + 8].hex()))
    _, b8f50 = body_of(0x6F098F50)
    lines.append("  FUN_6f098f50（渲染根槽 54 卸载自摘＝e0216；体长=%d B）尾窗（0x6f099030..0x6f099100）：" % (b8f50 - 0x6F098F50))
    for l in disasm_lines(0x6F099030, 0xD0):
        lines.append(l)
    rhits = {}
    for j in find_all(struct.pack("<I", 0x6FBB9D88)):
        for r in range(8):
            for op, kind in ((0x8B, "r"), (0x89, "w")):
                pre = bytes([op, 0x05 | (r << 3)])
                if j >= 2 and td[j - 2:j] == pre:
                    rhits[tva + j - 2] = kind
    lines.append("  0x6fbb9d88 绝对 disp32 读写站恰 %d：%s" % (len(rhits),
                 ["0x%08x/%s" % (s, k) for s, k in sorted(rhits.items())]))
    lines.append("  0x6f34a34b 窗（CGameUI ctor wf 存放域）：")
    for l in disasm_lines(0x6F34A2E0, 0xB0, vmin=0x6F34A320):
        lines.append(l)
    # vt 0x6f98dcd0 全镜像 imm 字节普查（谁把它写进对象/装进表）
    lines.append("  vt 值 0x6f98dcd0 全镜像 imm32 出现普查（.text 逐站带前置字节；他节归表域）：")
    vtj = 0
    txt_hits, data_hits = [], []
    while True:
        vtj = img.data.find(struct.pack("<I", 0x6F98DCD0), vtj)
        if vtj < 0:
            break
        # 定位所属节
        secname = None
        sva = None
        for nm2, s2, vs2, r2, rs2 in img.secs:
            if r2 <= vtj < r2 + rs2:
                secname, sva = nm2, s2
                break
        va = (sva + (vtj - r2)) if sva is not None else 0
        if secname == ".text":
            pre2 = img.data[vtj - 2:vtj].hex() if vtj >= 2 else "??"
            txt_hits.append((va, pre2))
        else:
            data_hits.append((secname, va))
        vtj += 1
    for va, pre2 in txt_hits:
        lines.append("    .text 0x%08x  前2B=%s  [%s]" % (va, pre2,
                     "c7 06/07 形=mov dword [esi/edi],vt（构造站）" if pre2[:2] == "c7" and pre2[2:] in ("06", "07") else
                     ("c7 45/4d 形=栈对象构造站" if pre2[:2] == "c7" else "他形")))
    lines.append("    他节（表域引用）恰 %d 站（COL/vt 域，计数不展开）：%s" % (
        len(data_hits), sorted(set(n for n, _ in data_hits))))
    chk("s9_vt_txt_hits", len(txt_hits) >= 2, "%d 站" % len(txt_hits))
    lines.append("  FUN_6f34f3a0（EV4 §A「CGameUI 单例 getter」）体窗——单例 vs wf 归属定谳面：")
    _, bg = body_of(0x6F34F3A0)
    for l in disasm_lines(0x6F34F3A0, bg - 0x6F34F3A0):
        lines.append(l)
    lines.append("  [判定候选] FUN_6f34f3a0＝创建/清除访问器（ecx=创建旗，edx=清除旗，void 返回）——EV4 §A「单例 getter」读法勘误候选；"
                 "EV4 §A「光照域＝CGameUI 单例本身」重候选：SetDayNightModels this 装载面终裁见下窗")
    lines.append("  SetDayNightModels native 0x6f1f4940 头窗（this 装载终裁：[单例] vs [单例+0x3bc]=wf）：")
    for l in disasm_lines(0x6F1F4940, 0x48):
        lines.append(l)
    lines.append("")

    # ---------- §10 p2→[+0x13c] 链 ----------
    lines.append("## §10 p2→[+0x13c] 接线链（走查派发→帧宿主→施加体）")
    lines.append("  走查派发实参窗（0x6f099408..0x6f099466）：")
    for l in disasm_lines(0x6F099408, 0x5E):
        lines.append(l)
    lines.append("  FUN_6f368480 头窗（实参卸载）：")
    for l in disasm_lines(0x6F368480, 0x58):
        lines.append(l)
    st_2300 = e8_sites(0x6F0A2300)
    _, bhost = body_of(0x6F368480)
    inhost = [a for a in st_2300 if 0x6F368480 <= a < bhost]
    chk("s10_2300_site", 0x6F368577 in inhost, "%s" % ["%08x" % a for a in inhost])
    lines.append("  FUN_6f0a2300 全 .text E8 恰 %d 站；帧宿主体内站：%s（EV5 §C 钉 0x6f368577）" % (
        len(st_2300), ["0x%08x" % a for a in inhost]))
    lines.append("  0x6f368557..0x6f368590 窗（调用实参装填）：")
    for l in disasm_lines(0x6F368557, 0x39):
        lines.append(l)
    lines.append("  FUN_6f0a2300 存放站窗（0x6f0a2318..0x6f0a2340）：")
    for l in disasm_lines(0x6F0A2318, 0x28):
        lines.append(l)
    lines.append("")

    # ---------- §11 根派发站窗 ----------
    lines.append("## §11 FUN_6f09be30 根派发站窗")
    for l in disasm_lines(0x6F09BF10, 0x30):
        lines.append(l)
    b29 = rd(0x6F09BF29, 3)
    chk("s11_call24_bytes", b29[0] == 0xFF and (b29[1] >> 6) == 1 and ((b29[1] >> 3) & 7) == 2 and b29[2] == 0x24, b29.hex())
    lines.append("  [钉] 0x6f09bf29 = %s  # call [eax+0x24]（渲染根槽 9，实参 &帧数据）" % b29.hex())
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
