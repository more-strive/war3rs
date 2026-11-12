#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0017 F2 增补（并行窗F2，2026-11-12）：零桥字节面取证。

面①（Storm.dll 序号 421 逐参语义，E-0017 未决「枚举 vs 查询」收口）：
  * 序号 421 @ RVA 0x36480（e0033-storm-ordinals.txt 在库锚）+ 423 @ 0x36570 交叉；
  * 工装 0x15035e20 头/尾两窗（HKCU/HKLM 双根尝试 + provider 表调用）；
  * 前缀串 0x15043e64/0x15043e7c 直读断言。

面②（Game.dll 调用点字节面）：
  * CFrame 构造 FUN_6f0a0b80：三 call 锚 + vftable imm + alpha 传播调用点
    （movss xmm0,[eax+0x114] / lea ecx,[esi+0xb4]）——E-0017「this[8]+0x114」
    挂接语义勘误为父帧 alpha 继承、this=帧+0xb4 副对象（-0x98=CLayer+0x1c
    子链表头）的字节级证据；
  * CMainMenu 构造 FUN_6f2a7e20 三装载调用点（0x6f2a8048/0x6f2a805e/0x6f2a8070）：
    push 实参串解析 + `mov [esi+0x4a0],eax` / `mov ecx,[esi+0x4a0]` ——
    CBattleNetGateways 状态对象 = CMainMenu+0x4a0（dword 0x128）40B。

零桥纪律：不投共享队列、不占 REA 会话。基建复用 parse_e0033_imports.Pe +
probe_e0038_storm_registry / probe_e0046_boot_outer 解码核（E-0058 配方）。
确定性：无时间戳；连续两次运行输出 sha256 一致（UTF-8+LF）。
输出：evidence/summaries/e0017-f2-zero.txt。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
import probe_e0038_storm_registry as p38                # noqa: E402
import probe_e0046_boot_outer as e46                    # noqa: E402


def _cmp_modrm(b, i):
    op = b[i]
    modrm = b[i + 1]
    if (modrm >> 6) != 3:
        raise ValueError("cmp modrm mod!=3")
    reg = (modrm >> 3) & 7
    rm = modrm & 7
    R8 = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"]
    R32 = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
    byte = op < 0x3A
    lhs_first = op in (0x3A, 0x3B)
    L, R = (R8 if byte else R32)[reg], (R8 if byte else R32)[rm]
    return 2, "cmp", ("%s, %s" % (L, R)) if lhs_first else ("%s, %s" % (R, L))


def decode_one(b, i, va):
    """E-0058 decode_union 同构：46 核 → 38-3B mod=11 → 38 核。"""
    try:
        return e46.decode_one46(b, i, va)
    except Exception:
        pass
    if b[i] in (0x38, 0x39, 0x3A, 0x3B):
        try:
            return _cmp_modrm(b, i)
        except ValueError:
            pass
    return p38.decode_one(b, i, va)


# E-0058 配方：运行时替换 cfg 走查的解码核（不改共享文件）
p38.decode_one = decode_one


ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

OUT = []
FAIL = []
CHECKS = [0]


def check(cond, msg):
    CHECKS[0] += 1
    if not cond:
        FAIL.append(msg)
    OUT.append(("  [OK] " if cond else "  [FAIL] ") + msg)


def emit(s=""):
    OUT.append(s)


def iat_names(pe):
    """E-0058 iat_names 同构：descriptor 5 字段×20B → IAT VA→导入名。"""
    out = {}
    rva_imp, _ = pe.dir(1)
    o = pe.off(rva_imp)
    while True:
        oft, _tds, _fwd, name, first = struct.unpack_from("<5I", pe.data, o)
        if not (oft or name):
            break
        idx = 0
        iat = oft or first
        while True:
            t = struct.unpack_from("<I", pe.data, pe.off(iat) + 4 * idx)[0]
            if not t:
                break
            if t & 0x80000000:
                nm = "#%d" % (t & 0xFFFF)
            else:
                nm = pe.data[pe.off(t) + 2:pe.off(t) + 2 + 64].split(b"\0")[0].decode("latin1")
            out[pe.image_base + iat + 4 * idx] = nm
            idx += 1
        o += 20
    return out


def calls_in(blob, vaddr, base, lo, hi):
    """窗口内 e8 rel32 直调扫描（宽松线性，仅供锚点计数/实参窗）。"""
    out = []
    i = lo - vaddr
    end = hi - vaddr
    while i < end - 5:
        if blob[i] == 0xE8:
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            out.append((base + vaddr + i, base + vaddr + i + 5 + rel))
        i += 1
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    emit("# E-0017 F2 增补零桥字节面（probe_e0017_f2.py v1，确定性重生成，无时间戳）")
    emit("# 窗口：并行班 2026-11-12 第二班 F 窗（并行窗F2）；Storm!421 逐参 + Game.dll 调用点。")
    emit("")

    # ================= Storm.dll =================
    storm = Pe(CORPUS / "Storm.dll")
    ssha = hashlib.sha256(storm.data).hexdigest()
    emit("## 身份（Storm）")
    emit("  Storm.dll sha256=%s %dB image_base=0x%x" % (ssha, len(storm.data), storm.image_base))
    check(ssha == STORM_SHA, "Storm.dll sha256 与 E-0021/E-0058 登记一致")
    check(storm.image_base == 0x15000000, "Storm image_base=0x15000000")
    name, vaddr, span, raddr, rsize = storm.sections[0]
    check(name == ".text", "Storm 第 0 节 .text")
    blob = storm.data[raddr:raddr + rsize]
    sv = storm.image_base + vaddr
    B = storm.image_base

    # 导出表复核 421/423 锚（E-0033 表 + 本探针独立重读）
    rva_dd, _sz = storm.dir(0)
    o = storm.off(rva_dd)
    (_fl, _td, _mj, _mn, _nr, base_ord, nfunc, nname,
     afunc, _an, _ao) = struct.unpack_from("<IIHHIIIIIII", storm.data, o)
    check(base_ord == 101 and nfunc == 814, "Storm 导出表形状 base=%d nfunc=%d" % (base_ord, nfunc))
    got = {}
    for i in range(nfunc):
        frva = struct.unpack_from("<I", storm.data, storm.off(afunc) + 4 * i)[0]
        if frva:
            got[frva] = base_ord + i
    check(got.get(0x36480) == 421, "RVA 0x36480 → 序号 421（E-0033 锚复核）")
    check(got.get(0x36570) == 423, "RVA 0x36570 → 序号 423（E-0033 锚复核）")
    emit("")

    IAT = iat_names(storm)
    regi = {v: k for k, v in IAT.items() if v.startswith("Reg")}
    check("RegQueryValueExA" in regi and "RegOpenKeyExA" in regi,
          "Storm IAT 含 RegQueryValueExA/RegOpenKeyExA（ADVAPI32 直连）")
    emit("  IAT Reg*：RegQueryValueExA@%s RegOpenKeyExA@%s" % (
        hex(regi.get("RegQueryValueExA", 0)), hex(regi.get("RegOpenKeyExA", 0))))
    emit("")

    def win(rows_map, lo_rva):
        for va in sorted(rows_map):
            raw, m, a = rows_map[va]
            extra = ""
            if m == "call" and a.startswith("[0x"):
                t = int(a[1:-1], 16)
                if t in IAT:
                    extra = "  ; IAT->%s" % IAT[t]
            emit("  %06x  %-18s %-8s %s%s" % (va - B, raw, m, a, extra))

    emit("## 序号 421 @ RVA 0x36480（FUN 体全解码）")
    d = p38.cfg(blob, sv, B + 0x36480, B + 0x36480 + 0xD0, limit=200)
    win(d, 0x36480)
    rows = sorted(d)
    call_args = [d[va][2] for va in rows if d[va][1] == "call"]
    check(any(d[va][1] == "ret" and d[va][2].startswith("0x18") for va in rows),
          "421 ret 0x18 → 6 个栈参（含 [ebp+8..0x1c]）")
    check("0x1501d770" in call_args, "421 断言失败路径 call 0x1501d770（断言码 0x57）在体")
    check("0x15035e20" in call_args, "421 正路径尾调工装 0x15035e20")
    check("cmovne" in " ".join(d[va][1] for va in rows) or
          any(d[va][1].startswith("cmov") for va in rows),
          "421 cmovne：arg6 非零代 &arg1（子键/键名回退）")
    emit("")

    emit("## 工装 0x15035e20 头窗（0x35e20..0x35f1a）")
    d = p38.cfg(blob, sv, B + 0x35E20, B + 0x35F1A, limit=200)
    win(d, 0x35E20)
    rows = sorted(d)
    txt = " ".join("%s %s" % (d[va][1], d[va][2]) for va in rows)
    check("0x80000001" in txt, "工装 HKCU 根 0x80000001 在体")
    check("0x20019" in txt, "工装 samDesired=KEY_QUERY_VALUE 0x20019 在体")
    check("0x104" in txt, "工装 MAX_PATH 0x104 缓冲在体")
    emit("")
    emit("## 工装 0x15035e20 尾窗（0x35f1a..0x35fbd）")
    d = p38.cfg(blob, sv, B + 0x35F1A, B + 0x35FBD, limit=200)
    win(d, 0x35F1A)
    rows = sorted(d)
    txt = " ".join("%s %s" % (d[va][1], d[va][2]) for va in rows)
    check("0x80000002" in txt, "工装 HKLM 回退根 0x80000002 在体")
    check(any(d[va][1] == "ret" and d[va][2].startswith("0x14") for va in rows),
          "工装 ret 0x14 → 5 栈参 + ecx(键名) + edx(值名)")
    check("0x15041004" in txt and "0x15041024" in txt,
          "工装经 provider 表 0x15041004(query)/0x15041024(close) 间接调用")
    emit("")

    emit("## 前缀串直读（.rdata）")
    for va, expect in ((0x15043E64, b"Software\\Battle.net\\"),
                       (0x15043E7C, b"Software\\Blizzard Entertainment\\")):
        s = storm.data[storm.off(va - B):storm.off(va - B) + 64].split(b"\0")[0]
        emit("  %s = %r" % (hex(va), s))
        check(s == expect, "前缀串 %s 内容断言" % hex(va))
    emit("")

    emit("## 序号 423 @ RVA 0x36570（交叉对照，E-0006 已证面）")
    d = p38.cfg(blob, sv, B + 0x36570, B + 0x36570 + 0xD0, limit=200)
    win(d, 0x36570)
    rows = sorted(d)
    check(any(d[va][1] == "ret" and d[va][2].startswith("0x10") for va in rows),
          "423 ret 0x10 → 4 栈参")
    check("0x15035e20" in " ".join(d[va][2] for va in rows),
          "423 同走工装 0x15035e20")
    emit("")

    # ================= Game.dll =================
    g = Pe(CORPUS / "Game.dll")
    gsha = hashlib.sha256(g.data).hexdigest()
    emit("## 身份（Game）")
    emit("  Game.dll sha256=%s %dB image_base=0x%x" % (gsha, len(g.data), g.image_base))
    check(gsha == GAME_SHA, "Game.dll sha256 与 E-0008 起登记一致")
    G = g.image_base
    gname, gvaddr, gspan, graddr, grsize = g.sections[0]
    check(gname == ".text", "Game 第 0 节 .text")
    gb = g.data[graddr:graddr + grsize]

    emit("")
    emit("## CFrame 构造 FUN_6f0a0b80 调用锚（0xa0b80..0xa0d00）")
    cs = calls_in(gb, gvaddr, G, 0xA0B80, 0xA0D00)
    tgts = sorted(hex(t) for _, t in cs)
    emit("  e8 直调：%s" % ", ".join("%s@%s" % (hex(t), hex(a)) for a, t in cs))
    want = {0x6F097050, 0x6F0BC420, 0x6F0A26B0}
    got_t = {t for _, t in cs}
    check(want <= got_t, "CFrame 构造含 call 0x6f097050(CLayer)/0x6f0bc420(seh)/0x6f0a26b0(alpha)")
    n_imm = gb[0xA0B80 - gvaddr:0xA0D00 - gvaddr].count(struct.pack("<I", 0x6F95A760))
    emit("  imm 0x6f95a760（CFrame::vftable）出现 %d 次（主表直写；副表写经寄存器）" % n_imm)
    check(n_imm >= 1, "CFrame::vftable 0x6f95a760 立即数在构造体")
    i_alpha = [a for a, t in cs if t == 0x6F0A26B0][0] - G - gvaddr
    pre = gb[i_alpha - 24:i_alpha]
    emit("  alpha 调用点前导 24B：%s" % pre.hex(" "))
    check(b"\xf3\x0f\x10\x80\x14\x01\x00\x00" in pre,
          "父帧 alpha 装载 movss xmm0,[eax+0x114] 在调用点前")
    check(b"\x8d\x8e\xb4\x00\x00\x00" in pre,
          "this=帧+0xb4 lea ecx,[esi+0xb4]（→walker 内 [this-0x98]=CLayer+0x1c）")
    emit("")

    emit("## CMainMenu 构造 FUN_6f2a7e20 装载三调用点（注册表→bnserver INI→realms INI）")
    sites = {}
    for a, t in calls_in(gb, gvaddr, G, 0x2A7E20, 0x2A7E20 + 0x704B):
        if t in (0x6F2F08A0, 0x6F2F0810):
            sites[a] = t
    expect_sites = {G + 0x2A8048: 0x6F2F08A0, G + 0x2A805E: 0x6F2F0810, G + 0x2A8070: 0x6F2F0810}
    for a in sorted(sites):
        emit("  调用点 %s -> %s" % (hex(a), hex(sites[a])))
    check(sites == expect_sites, "三装载调用点 {0x6f2a8048:08a0, 0x6f2a805e:0810, 0x6f2a8070:0810}")

    def cstr(va):
        oo = g.off(va - G)
        return g.data[oo:oo + 120].split(b"\0")[0]

    def push_imms(a, back=44):
        i = a - G - gvaddr
        pre = gb[i - back:i]
        imms = []
        j = 0
        while j < len(pre) - 4:
            if pre[j] == 0x68:
                imm = struct.unpack_from("<I", pre, j + 1)[0]
                if 0x6F900000 <= imm < 0x6FC00000:
                    imms.append(imm)
                j += 5
            else:
                j += 1
        return imms, pre

    a1 = G + 0x2A8048
    imms, pre1 = push_imms(a1)
    emit("  08a0 点 push 串：%s" % ", ".join("%s=%r" % (hex(x), cstr(x)) for x in imms))
    check([cstr(x) for x in imms[-2:]] == [b"Battle.net Gateways", b"Warcraft III"],
          "08a0 实参 (键=\"Warcraft III\", 值名=\"Battle.net Gateways\")")
    check(b"\x89\x86\xa0\x04\x00\x00" in pre1,
          "mov [esi+0x4a0],eax：状态对象存 CMainMenu+0x4a0（=dword 0x128）")
    a2 = G + 0x2A805E
    imms2, pre2 = push_imms(a2, back=36)
    emit("  0810#1 点 push 串/标志：%s" % ", ".join("%s=%r" % (hex(x), cstr(x)) for x in imms2))
    check(any(cstr(x) == b"BattleNet\\bnserver-WAR3.ini" for x in imms2),
          "0810#1 实参路径=\"BattleNet\\\\bnserver-WAR3.ini\"")
    check(b"\x6a\x00" in pre2[-10:], "0810#1 装载源标志=0（bnserver）")
    check(b"\x8b\x8e\xa0\x04\x00\x00" in pre2,
          "0810#1 this=ecx←[esi+0x4a0]（状态对象重取）")
    a3 = G + 0x2A8070
    imms3, pre3 = push_imms(a3, back=24)
    emit("  0810#2 点 push 串/标志：%s" % ", ".join("%s=%r" % (hex(x), cstr(x)) for x in imms3))
    check(any(cstr(x) == b"realms.ini" for x in imms3),
          "0810#2 实参路径=\"realms.ini\"（全库唯一字面引用，E-0106 互证）")
    check(b"\x6a\x01" in pre3[-10:], "0810#2 装载源标志=1（realms）")
    check(b"\x8b\x8e\xa0\x04\x00\x00" in pre3, "0810#2 this=ecx←[esi+0x4a0]")
    for va in (0x6F950B94, 0x6F9809CC, 0x6F9852C0, 0x6F9852DC):
        emit("  串 %s = %r" % (hex(va), cstr(va)))
    check(cstr(0x6F9852DC) == b"realms.ini", "0x6f9852dc=realms.ini（E-0106 锚）")
    emit("")

    emit("## 断言汇总：%d 项，失败 %d 项" % (CHECKS[0], len(FAIL)))
    if FAIL:
        for f in FAIL:
            emit("  FAIL: %s" % f)
        raise SystemExit(1)
    out = Path(ROOT) / "evidence" / "summaries" / "e0017-f2-zero.txt"
    out.write_text("\n".join(OUT) + "\n", encoding="utf-8", newline="\n")
    sys.stderr.write("written %s (%d lines)\n" % (out, len(OUT)))


if __name__ == "__main__":
    main()
