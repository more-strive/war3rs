#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313h_fhdrv_ev3_static.py — E-0313 增补（FHDRV-EV3）静态取证探针（零桥 capstone 纯字节读）

增补（FHDRV-EV2，R171）§H 沿留十件的零桥取证面：
  §1 ⑩slot10 FUN_6f3683f0 逐句锚：门常量 [0x6f98dffc] 值钉、[wf+0x1c4] 写方普查、门翻转体
     FUN_6f34ebd0 复钉、FUN_6f36ec40 E8 callers、第二 caller FUN_6f36f210 头窗、slot10 派发站
  §2 ①wf 树挂接体：渲染根 vt 0x6f95a5c0/LAYERNODE vt 0x6f95a5b8 全镜像构造站、渲染根 setter
     FUN_6f09c9f0 体与 E8 callers、节点 ctor FUN_6f0ca900 体、wf ctor 第三节点窗、
     [wf+0x168]/[+0x16c] disp8 补扫、LAYERNODE 池 0x6fbb9e38/0x6fb66300 站、[reg+0x1c] 写站
  §3 ⑤第二构造通道：FUN_6f361130/FUN_6f3602f0 双体 dump＋双 dword 全镜像逐节分类
  §4 ⑥FUN_6f009410/0x6fbe6394 域：体 dump＋E8 callers＋0x6fbe6394 abs 读写站
  §5 ③剪裁推弹体：FUN_6f098690/FUN_6f78a1d0 全体＋FUN_6f0e3980 头窗＋E8 callers 复钉
  §6 ④视口四值 DAT_6fbb9e28..34：全镜像逐节分类＋16B/qword 覆盖形＋byte 写形＋读站普查
  §7 ⑦0x6f09d3 域：函数枚举＋逐体 dump＋9e18 清零站归属＋E8 callers
  §8 ⑧FUN_6f098c20 帧时差测量体：全体＋E8 callers＋FUN_6f09be30 头窗
  §9 ②帧数据[1] 负值域下游：FUN_6f0a2300 尾窗、FUN_6f190170 体、FUN_6f18f030 头窗、
     [reg+0x13c] 读站普查、[wf+0x140] 写站、帧数据[1] 域 0x6fbb9dd0 读站
  §10 ⑨slot12 选圈边界体：FUN_6f3621e0 体、FUN_6f76f550 体、[+0x664]/[+0x660] 写站普查、
     slot12 尾窗复钉
用法：
  python -I evidence/parsers/probe_e0313h_fhdrv_ev3_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313h-fhdrv-ev3-static.txt（双跑同哈希）。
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313h-fhdrv-ev3-static.txt")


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
        """站前最近 int3 填充之后的字节＝真函数头（含单字节 ret 小桩族）。"""
        for d in range(1, maxb):
            off = img.va2off(va - d)
            if off is None:
                break
            if img.data[off] == 0xCC:
                return va - d + 1
        return None

    def body_of(fn):
        """体界：[fn, 下一头)；线性 disasm 自头起，首个 int3 助记符或解码中断处＝体末。"""
        end = fn + 0x2000
        off = img.va2off(fn)
        last_end = fn
        try:
            for ins in img.md.disasm(img.data[off:off + 0x2000], fn):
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

    def sec_of(off):
        for nm2, s2, vs2, r2, rs2 in img.secs:
            if r2 <= off < r2 + rs2:
                return nm2, s2 + (off - r2)
        return None, None

    def imm32_hits(value):
        """全镜像 dword 出现：逐站带节名/VA/前置 2B。"""
        hits = []
        j = 0
        pat = struct.pack("<I", value)
        while True:
            j = img.data.find(pat, j)
            if j < 0:
                break
            nm, va = sec_of(j)
            if nm is not None:
                pre = img.data[j - 2:j].hex() if j >= 2 else "??"
                hits.append((nm, va, pre))
            j += 1
        return hits

    def dump_imm32(value, note, txt_only=False):
        hits = imm32_hits(value)
        txt = [h for h in hits if h[0] == ".text"]
        oth = [h for h in hits if h[0] != ".text"]
        lines.append("  0x%08x（%s）全镜像恰 %d 站（.text %d＋他节 %d）" % (value, note, len(hits), len(txt), len(oth)))
        for nm, va, pre in txt:
            lines.append("    .text 0x%08x  前2B=%s" % (va, pre))
        if not txt_only and oth:
            secset = sorted(set(n for n, _, _ in oth))
            lines.append("    他节（表域引用，计数不展开）：%s" % secset)
        return txt, oth

    WD8 = []
    for r in range(8):
        WD8.append((b"\x89" + bytes([0x40 | r]), "mov"))
        WD8.append((b"\xc7" + bytes([0x40 | r]), "mov imm32"))
        WD8.append((b"\xc6" + bytes([0x40 | r]), "mov byte imm8"))
        WD8.append((b"\x83" + bytes([0x48 | r]), "or"))
        WD8.append((b"\x83" + bytes([0x60 | r]), "and"))
        WD8.append((b"\x83" + bytes([0x70 | r]), "xor"))
        WD8.append((b"\xf3\x0f\x11" + bytes([0x40 | r]), "movss"))
        WD8.append((b"\x0f\x11" + bytes([0x40 | r]), "movups"))
        WD8.append((b"\x0f\x29" + bytes([0x40 | r]), "movaps"))
    WD32 = []
    for r in range(8):
        WD32.append((b"\x89" + bytes([0x80 | r]), "mov"))
        WD32.append((b"\xc7" + bytes([0x80 | r]), "mov imm32"))
        WD32.append((b"\xc6" + bytes([0x80 | r]), "mov byte imm8"))
        WD32.append((b"\x83" + bytes([0x88 | r]), "or"))
        WD32.append((b"\x83" + bytes([0xa0 | r]), "and"))
        WD32.append((b"\x83" + bytes([0xb0 | r]), "xor"))
        WD32.append((b"\xf3\x0f\x11" + bytes([0x80 | r]), "movss"))
        WD32.append((b"\x0f\x11" + bytes([0x80 | r]), "movups"))
        WD32.append((b"\x0f\x29" + bytes([0x80 | r]), "movaps"))
    RD8 = []
    for r in range(8):
        RD8.append((b"\x8b" + bytes([0x40 | r]), "mov"))
        RD8.append((b"\x3b" + bytes([0x40 | r]), "cmp"))
        RD8.append((b"\xf3\x0f\x10" + bytes([0x40 | r]), "movss"))
        RD8.append((b"\x0f\x2f" + bytes([0x40 | r]), "comiss"))
        RD8.append((b"\x8d" + bytes([0x40 | r]), "lea"))
    RD32 = []
    for r in range(8):
        RD32.append((b"\x8b" + bytes([0x80 | r]), "mov"))
        RD32.append((b"\x3b" + bytes([0x80 | r]), "cmp"))
        RD32.append((b"\x83" + bytes([0xb8 | r]), "cmp imm8"))
        RD32.append((b"\xf3\x0f\x10" + bytes([0x80 | r]), "movss"))
        RD32.append((b"\x0f\x10" + bytes([0x80 | r]), "movups"))
        RD32.append((b"\x0f\x2f" + bytes([0x80 | r]), "comiss"))
        RD32.append((b"\x8d" + bytes([0x80 | r]), "lea"))

    def scan_dform(disp, forms):
        """[reg+disp] mod=01(disp8)/mod=02(disp32) 形站扫描。disp>0x7f 时仅 mod=02。
        形按路径限 mod：d8 路径只认 modrm mod=01（0x40|r），d32 路径只认 mod=02（0x80|r）。"""
        f8 = [(pre, kind) for pre, kind in forms if len(pre) >= 2 and (pre[-1] & 0xC0) == 0x40]
        f32 = [(pre, kind) for pre, kind in forms if len(pre) >= 2 and (pre[-1] & 0xC0) == 0x80]
        hits = {}
        for pat, dlen, fset in ((bytes([disp & 0xFF]), 1, f8), (struct.pack("<I", disp), 4, f32)):
            if disp > 0x7F and dlen == 1:
                continue
            for j in find_all(pat):
                best = None
                for pre, kind in sorted(fset, key=lambda t: -len(t[0])):
                    L = len(pre)
                    if j >= L and td[j - L:j] == pre:
                        best = (tva + j - L, kind + ("/d8" if dlen == 1 else "/d32"))
                        break
                if best:
                    hits[best[0]] = best[1]
        return sorted((k, v) for k, v in hits.items())

    def scan_d8_write(disp):
        return scan_dform(disp, WD8)

    def scan_d32_write(disp):
        return scan_dform(disp, WD32)

    def scan_d32_read(disp):
        return scan_dform(disp, RD32)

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
                       (b"\x0f\x10" + m, "movups"), (b"\x0f\x28" + m, "movaps"),
                       (b"\x0f\x2f" + m, "comiss")]
    READ_FORMS += [(b"\xa1", "mov eax,[m32]"), (b"\xd9\x05", "fld"),
                   (b"\x8d\x0d", "lea ecx"), (b"\x8d\x15", "lea edx"),
                   (b"\xb8", "mov eax,imm32"), (b"\xb9", "mov ecx,imm32"),
                   (b"\xba", "mov edx,imm32"), (b"\xbe", "mov esi,imm32"),
                   (b"\xbf", "mov edi,imm32"), (b"\x68", "push imm32")]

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

    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    chk("id_game_dll", sha == EXPECTED_GAME_SHA256, sha)
    lines.append("# E-0313 增补（FHDRV-EV3）静态取证摘要（FHDRV-EV2 §H 沿留十件：slot10 逐句/wf 树挂接/剪裁推弹体/视口四值/第二构造通道/FUN_6f009410 域/0x6f09d3 域/FUN_6f098c20/帧数据[1] 下游/slot12 选圈边界体）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    lines.append("")

    # ---------- §0 常量钉 ----------
    lines.append("## §0 常量钉")
    for va, note in ((0x6F98DFFC, "slot10 门常量（e0335 读法 0.12）"), (0x6F950D8C, "步长公式分子"),
                     (0x6F950D88, "0.5f 常量（e0264 Q1 对合）"), (0x6F950D84, "FUN_6f098690 门常量"),
                     (0x6F97B498, "FUN_6f78a1d0 y 除数"), (0x6F97B49C, "FUN_6f78a1d0 x 除数")):
        raw = rd(va, 4)
        f = struct.unpack("<f", raw)[0]
        lines.append("  [0x%08x]（%s）= %s  f32=%r" % (va, note, raw.hex(), f))
    c998 = rd(0x6F98DFFC, 4)
    chk("s0_gate_const_0p12", c998 == struct.pack("<f", 0.12), "%s f32=%r" % (c998.hex(),
        struct.unpack("<f", c998)[0]))
    lines.append("")

    # ---------- §1 slot10 逐句 ----------
    lines.append("## §1 ⑩slot10 FUN_6f3683f0 逐句锚（体 dump 见 EV2 摘要 §3，本节补身份与写方）")
    lines.append("  逐句读法（EV2 摘要 §3 全体窗逐字＋e0244/e0262/e0297 语义）：")
    lines.append("    L1 p1=[ebp+8]→ebx＝事件对象；u=[ebx+0x24]/v=[ebx+0x28]＝事件坐标（e0262「事件+0x24/+0x28 坐标」）")
    lines.append("    L2 lea ecx,[esi+0xb4]＝wf 布局子对象（[wf+0xb4]）；FUN_6f0bd460(&u_v)＝矩形谓词（e0244：+0x54 门→[+0x48,+0x50]×[+0x44,+0x4c] 闭区间包含）→edi＝返值")
    lines.append("    L3 [wf+0x1c4]==0 ∧ comiss [wf+0x390],[0x6f98dffc] jb（<0.12）→跳过世界拾取；否则 FUN_6f36ec40(this=wf,u,v)＝世界拾取内层→edi")
    lines.append("    L4 FUN_6f0a22b0(this=wf,p1)＝CFrame 槽10 矩形自测壳（e0297 S5：add ecx,0xb4→FUN_6f0bd460，+0x108=+0xb4+0x54 有效标志）→≠0⇒edi=1")
    lines.append("    L5 返回 edi（三查询 OR：布局矩形命中∨世界拾取∨基类矩形自测）")
    st1c4w = scan_d32_write(0x1C4)
    lines.append("  [reg+0x1c4] 写站（mod=02 disp32 形；0x1c4>disp8 界）恰 %d：%s" % (len(st1c4w),
                 ["0x%08x/%s[heur 0x%08x]" % (s, k, back_prologue(s)) for s, k in st1c4w]))
    h_ebd0 = 0x6F34EBD0
    for d in range(0, 4):
        off = img.va2off(0x6F34EBD0 - d)
        if img.data[off:off + 3] == b"\x55\x8b\xec":
            h_ebd0 = 0x6F34EBD0 - d
            break
    _, b_ebd0 = body_of(h_ebd0)
    ebd0w = [s for s, _ in st1c4w if h_ebd0 <= s < b_ebd0]
    chk("s1_1c4_writer_ebd0", len(ebd0w) >= 1, "%s" % ["0x%08x" % s for s in ebd0w])
    lines.append("  门翻转体 FUN_6f34ebd0 体界 [0x%08x, 0x%08x)；体内 +0x1c4 写站：%s（e0335：arg0≠0→[wf+0x1c4]=1／arg0==0 支不写 0x1c4）"
                 % (h_ebd0, b_ebd0, ["0x%08x" % s for s in ebd0w]))
    st_ec40 = e8_sites(0x6F36EC40)
    chk("s1_ec40_two", len(st_ec40) == 2 and 0x6F368457 in st_ec40,
        "%s" % ["0x%08x" % a for a in st_ec40])
    lines.append("  FUN_6f36ec40（世界拾取内层）E8 恰 %d 站：%s（站 0x6f368457∈slot10 体；e0262 callers={6f3683f0,6f36f210}）"
                 % (len(st_ec40), ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_ec40]))
    for a in st_ec40:
        hc = back_prologue(a)
        if hc not in (0x6F3683F0,):
            lines.append("   第二 caller 容器 0x%08x 头窗：" % hc)
            for l in disasm_lines(hc, 0x40):
                lines.append(l)
    st_d28 = []
    for i in range(len(td) - 3):
        if td[i] != 0xFF:
            continue
        modrm = td[i + 1]
        if (modrm >> 6) == 1 and ((modrm >> 3) & 7) == 2 and (modrm & 7) != 4 and td[i + 2] == 0x28:
            st_d28.append(tva + i)
    walkfam = []
    for hc0 in (0x6F0996E0, 0x6F099210, 0x6F09BE30):
        h0 = hc0
        for d in range(0, 4):
            off = img.va2off(hc0 - d)
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                h0 = hc0 - d
                break
        walkfam.append((h0, body_of(h0)[1]))
    fam28 = [(a, h) for a in st_d28 for h, b in walkfam if h <= a < b]
    lines.append("  `call [reg+disp8 0x28]`（slot10 派发）plain 形全 .text 恰 %d 站；走查族体内站：%s（e0335 钉 0x6f0996e0 帧树递归分发）"
                 % (len(st_d28), ["0x%08x" % a for a, _ in fam28]))
    lines.append("")

    # ---------- §2 wf 树挂接体 ----------
    lines.append("## §2 ①wf 树挂接体（渲染根构造/setter/节点 ctor/wf ctor 第三节点/池站/+0x1c 写站）")
    txt_rr, oth_rr = dump_imm32(0x6F95A5C0, "渲染根 vt")
    chk("s2_rr_ctor_hits", len(txt_rr) >= 1, "%d 站" % len(txt_rr))
    txt_ln, oth_ln = dump_imm32(0x6F95A5B8, "LAYERNODE vt")
    for nm, va, pre in txt_rr + txt_ln:
        if pre[:2] in ("c7",):
            hc = back_prologue(va)
            lines.append("   构造站 0x%08x 容器 0x%08x 头窗：" % (va, hc))
            for l in disasm_lines(hc, 0x50):
                lines.append(l)
    h_c9f0 = 0x6F09C9F0
    for d in range(0, 4):
        off = img.va2off(0x6F09C9F0 - d)
        if img.data[off:off + 3] == b"\x55\x8b\xec":
            h_c9f0 = 0x6F09C9F0 - d
            break
    _, b_c9f0 = body_of(h_c9f0)
    lines.append("  渲染根 setter FUN_6f09c9f0 体界 [0x%08x, 0x%08x) 全体：" % (h_c9f0, b_c9f0))
    for l in disasm_lines(h_c9f0, b_c9f0 - h_c9f0):
        lines.append(l)
    st_c9f0 = e8_sites(h_c9f0)
    lines.append("  FUN_6f09c9f0 E8 恰 %d 站：%s" % (len(st_c9f0),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_c9f0]))
    chk("s2_c9f0_callers", len(st_c9f0) >= 1, "%d" % len(st_c9f0))
    for a in st_c9f0[:4]:
        hc = back_prologue(a)
        lines.append("   setter caller 站 0x%08x（容器 0x%08x）前窗：" % (a, hc))
        for l in disasm_lines(a - 0x28, 0x30):
            lines.append(l)
    h_ca900, b_ca900 = body_of(0x6F0CA900)
    lines.append("  节点 ctor FUN_6f0ca900 体界 [0x%08x, 0x%08x) 全体：" % (h_ca900, b_ca900))
    for l in disasm_lines(h_ca900, b_ca900 - h_ca900):
        lines.append(l)
    st_ca900 = e8_sites(0x6F0CA900)
    lines.append("  FUN_6f0ca900 E8 恰 %d 站：%s" % (len(st_ca900),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_ca900]))
    lines.append("  wf ctor FUN_6f35efb0 第三节点窗（0x6f35f06c..0x6f35f180）：")
    for l in disasm_lines(0x6F35F06C, 0x114):
        lines.append(l)
    for disp, note in ((0x168, "[obj+0x168]"), (0x16C, "[obj+0x16c]")):
        d8 = scan_d32_write(disp)
        lines.append("  %s mod=02 写站恰 %d：%s" % (note, len(d8),
                     ["0x%08x/%s[heur 0x%08x]" % (s, k, back_prologue(s)) for s, k in d8]))
    for tgt, note in ((0x6FBB9E38, "LAYERNODE 池 A"), (0x6FB66300, "LAYERNODE 池 B")):
        w = scan_abs(tgt)
        r = scan_abs_read(tgt)
        lines.append("  %s 0x%08x：写站恰 %d %s；读站恰 %d %s" % (note, tgt, len(w),
                     ["0x%08x/%s" % (s, k) for s, k, _ in w][:12], len(r),
                     ["0x%08x/%s" % x for x in r][:12]))
    lines.append("  FUN_6f098f50 池站窗（写站邻域 ±0x30）：")
    for tgt in (0x6FBB9E38, 0x6FB66300):
        for s, k, _ in scan_abs(tgt):
            if 0x6F098F50 <= s < body_of(0x6F098F50)[1]:
                lines.append("   站 0x%08x（%s）窗：" % (s, k))
                for l in disasm_lines(s - 0x18, 0x38):
                    lines.append(l)
    lines.append("  渲染根域容器 [reg+disp8 0x1c] 写站（家族范围限定，全部构造/挂接容器）：")
    fam_ctrs = []
    for va in (0x6F097050, 0x6F097250, 0x6F097B60, 0x6F097D90, 0x6F098390, 0x6F099940,
               0x6F09B040, 0x6F0C9A30, 0x6F09CA30, h_c9f0, 0x6F098F50):
        h0 = va
        for d in range(0, 4):
            off = img.va2off(va - d)
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                h0 = va - d
                break
        b1 = body_of(h0)[1]
        fam_ctrs.append((h0, b1))
    for h0, b1 in fam_ctrs:
        w19 = [(s, k) for s, k in scan_d8_write(0x1C) + scan_dform(0x1C, WD32) if h0 <= s < b1]
        lines.append("   容器 [0x%08x, 0x%08x)：%s" % (h0, b1, ["0x%08x/%s" % x for x in w19]))
    lines.append("  渲染根域构造容器头窗（0x30 each）：")
    for h0, b1 in fam_ctrs[:5]:
        lines.append("   --- 0x%08x：" % h0)
        for l in disasm_lines(h0, 0x30):
            lines.append(l)
    h_b040, b_b040 = body_of(0x6F09B040)
    lines.append("  FUN_6f09b040 体界 [0x6f09b040, 0x%08x)（%d B）全体：" % (b_b040, b_b040 - 0x6F09B040))
    for l in disasm_lines(0x6F09B040, b_b040 - 0x6F09B040):
        lines.append(l)
    st_b040 = e8_sites(0x6F09B040)
    lines.append("  FUN_6f09b040 E8 恰 %d 站：%s" % (len(st_b040),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_b040]))
    j_b040 = []
    i = 1
    n = len(td) - 5
    while i < n:
        if td[i] == 0xE9:
            rel = struct.unpack_from("<i", td, i + 1)[0]
            if (tva + i + 5 + rel) & 0xFFFFFFFF == 0x6F09B040:
                j_b040.append(tva + i)
        i += 1
    txtb040, othb040 = dump_imm32(0x6F09B040, "FUN_6f09b040 地址")
    lines.append("  FUN_6f09b040 E9 尾跳站恰 %d：%s" % (len(j_b040), ["0x%08x" % a for a in j_b040]))
    st_ca30 = e8_sites(0x6F09CA30)
    lines.append("  0x6f09ca30 E8 callers 恰 %d：%s" % (len(st_ca30),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_ca30]))
    lines.append("  vt 0x6f95a5b8（LAYERNODE）槽 0..11 值：%s" % [hex(u32(0x6F95A5B8 + 4 * k)) for k in range(12)])
    h_a1870, b_a1870 = body_of(0x6F0A1870)
    lines.append("  FUN_6f0a1870（CFrame 槽54，e0216 锚）体界 [0x6f0a1870, 0x%08x)（%d B）全体：" % (
        b_a1870, b_a1870 - 0x6F0A1870))
    for l in disasm_lines(0x6F0A1870, b_a1870 - 0x6F0A1870):
        lines.append(l)
    wa1870 = [(s, k) for s, k in scan_d8_write(0x1C) + scan_dform(0x1C, WD32)
              if 0x6F0A1870 <= s < b_a1870]
    lines.append("  FUN_6f0a1870 体内 [reg+0x1c] 写站：%s" % ["0x%08x/%s" % x for x in wa1870])
    w1c_dom = [(s, k) for s, k in scan_d8_write(0x1C) + scan_dform(0x1C, WD32)
               if 0x6F097000 <= s < 0x6F0A2000]
    lines.append("  帧域 [0x6f097000,0x6f0a2000) [reg+0x1c] 写站恰 %d：%s" % (len(w1c_dom),
                 ["0x%08x/%s[heur 0x%08x]" % (s, k, back_prologue(s)) for s, k in w1c_dom]))
    for s, k in w1c_dom:
        hc = back_prologue(s)
        if hc not in (0x6F097050, 0x6F097B60):
            lines.append("   站 0x%08x（%s，容器 0x%08x）窗：" % (s, k, hc))
            for l in disasm_lines(s - 0x20, 0x30):
                lines.append(l)
    lines.append("  FUN_6f113230 头窗（0x6fbe6394 键注册表查询）：")
    for l in disasm_lines(0x6F113230, 0x28):
        lines.append(l)
    h_8f50, b_8f50 = body_of(0x6F098F50)
    lines.append("  FUN_6f098f50 体界 [0x%08x, 0x%08x)（%d B）0x6fb66300 写站窗（±0x40）：" % (
        h_8f50, b_8f50, b_8f50 - h_8f50))
    for l in disasm_lines(0x6F098FD6, 0x40):
        lines.append(l)
    lines.append("  FUN_6f098f50 全体（头段 0x6f098f76..0x6f098fd6）：")
    for l in disasm_lines(0x6F098F76, 0x60):
        lines.append(l)
    st_8f50 = e8_sites(0x6F098F50)
    lines.append("  FUN_6f098f50 E8 恰 %d 站：%s" % (len(st_8f50),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_8f50]))
    lines.append("  0x6f09ca30（渲染根 setter 唯一 caller 容器）全体：")
    for l in disasm_lines(0x6F09CA30, 0x40):
        lines.append(l)
    st_9940 = e8_sites(0x6F099940)
    lines.append("  FUN_6f099940（LAYERNODE 分配器）E8 恰 %d 站：%s" % (len(st_9940),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_9940]))
    for va, tag in ((0x6F0A2C20, "FUN_6f0ca900 caller#1"), (0x6F39A680, "FUN_6f0ca900 caller#2 族"),
                    (0x6F943A00, "0x6fb66300 他域读站容器")):
        lines.append("  %s 0x%08x 头窗：" % (tag, va))
        for l in disasm_lines(va, 0x24):
            lines.append(l)
    lines.append("")

    # ---------- §3 第二构造通道 ----------
    lines.append("## §3 ⑤第二构造通道 FUN_6f3602f0/FUN_6f361130 可达性")
    h611 = 0x6F361130
    _, b611 = body_of(h611)
    lines.append("  FUN_6f361130 体界 [0x%08x, 0x%08x)（体长=%d B）全体：" % (h611, b611, b611 - h611))
    for l in disasm_lines(h611, b611 - h611):
        lines.append(l)
    h602, b602 = body_of(0x6F3602F0)
    lines.append("  FUN_6f3602f0 体界 [0x6f3602f0, 0x%08x)（体长=%d B）全体：" % (b602, b602 - 0x6F3602F0))
    for l in disasm_lines(0x6F3602F0, b602 - 0x6F3602F0):
        lines.append(l)
    chk("s3_611130_e8_zero", len(e8_sites(0x6F361130)) == 0, "%d" % len(e8_sites(0x6F361130)))
    chk("s3_602f0_e8_one", e8_sites(0x6F3602F0) == [0x6F361136], "%s" % e8_sites(0x6F3602F0))
    lines.append("  复钉：FUN_6f361130 E8 调用方恰 %d；FUN_6f3602f0 E8 调用方恰 %d（EV2 §E 维持）"
                 % (len(e8_sites(0x6F361130)), len(e8_sites(0x6F3602F0))))
    dump_imm32(0x6F3602F0, "FUN_6f3602f0 地址")
    txt611, oth611 = dump_imm32(0x6F361130, "FUN_6f361130 地址")
    for nm, va, pre in oth611:
        lines.append("   数据引用站 0x%08x（%s，前2B=%s）±0x10 dword 窗：" % (va, nm, pre))
        base = va - (va % 4)
        for k in range(-4, 5):
            va2 = base + 4 * k
            off = img.va2off(va2)
            if off is None:
                continue
            v2 = struct.unpack_from("<I", img.data, off)[0]
            mark = " <== FUN_6f361130" if va2 == va else ""
            lines.append("     0x%08x = 0x%08x%s" % (va2, v2, mark))
        for tname, tlo, thi in (("wf vt", 0x6F98DCD0, 0x6F98DDB4),
                                ("渲染根 vt", 0x6F95A5C0, 0x6F95A6A4)):
            if tlo <= va < thi:
                lines.append("     ⇒ 落 %s 0x%08x 表内 slot%d" % (tname, tlo, (va - tlo) // 4))
    lines.append("")

    # ---------- §4 FUN_6f009410 / 0x6fbe6394 ----------
    lines.append("## §4 ⑥FUN_6f009410/0x6fbe6394 域")
    h9410, b9410 = body_of(0x6F009410)
    lines.append("  FUN_6f009410 体界 [0x6f009410, 0x%08x)（体长=%d B）全体：" % (b9410, b9410 - 0x6F009410))
    for l in disasm_lines(0x6F009410, b9410 - 0x6F009410):
        lines.append(l)
    st9410 = e8_sites(0x6F009410)
    lines.append("  FUN_6f009410 E8 恰 %d 站：%s" % (len(st9410),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st9410]))
    w6394 = scan_abs(0x6FBE6394)
    r6394 = scan_abs_read(0x6FBE6394)
    lines.append("  0x6fbe6394 写站恰 %d：%s；读站恰 %d：%s" % (len(w6394),
                 ["0x%08x/%s" % (s, k) for s, k, _ in w6394], len(r6394),
                 ["0x%08x/%s" % x for x in r6394]))
    for s, k, _ in w6394[:6]:
        lines.append("   写站 0x%08x（%s）窗：" % (s, k))
        for l in disasm_lines(s - 0x18, 0x30):
            lines.append(l)
    j9410 = []
    i = 1
    n = len(td) - 5
    while i < n:
        if td[i] == 0xE9:
            rel = struct.unpack_from("<i", td, i + 1)[0]
            if (tva + i + 5 + rel) & 0xFFFFFFFF == 0x6F009410:
                j9410.append(tva + i)
        i += 1
    lines.append("  FUN_6f009410 E9 尾跳站恰 %d：%s" % (len(j9410), ["0x%08x" % a for a in j9410]))
    dump_imm32(0x6F009410, "FUN_6f009410 地址")
    txt9410, oth9410 = dump_imm32(0x6F009410, "FUN_6f009410 地址复扫")
    for nm, va, pre in oth9410:
        lines.append("   数据引用站 0x%08x（%s，前2B=%s）±0x10 dword 窗：" % (va, nm, pre))
        base = va - (va % 4)
        for k in range(-4, 5):
            va2 = base + 4 * k
            off = img.va2off(va2)
            if off is None:
                continue
            v2 = struct.unpack_from("<I", img.data, off)[0]
            mark = " <== FUN_6f009410" if va2 == va else ""
            lines.append("     0x%08x = 0x%08x%s" % (va2, v2, mark))
    lines.append("  0x6fbe6394 push 站窗（0x6f36b0d5/0x6f36b8e7）：")
    for va in (0x6F36B0D5, 0x6F36B8E7):
        lines.append("   --- 0x%08x 窗：" % va)
        for l in disasm_lines(va - 0x18, 0x30):
            lines.append(l)
    lines.append("  FUN_6f35e4b0 头窗（0x6fbe6394 单例方法）：")
    for l in disasm_lines(0x6F35E4B0, 0x30):
        lines.append(l)
    raw_bf0 = rd(0x6F947BF0, 0x40)
    lines.append("  [0x6f947bf0] 字节窗（FUN_6f77121f 实参域）= %s" % raw_bf0.hex())
    lines.append("")

    # ---------- §5 剪裁推弹体 ----------
    lines.append("## §5 ③剪裁推弹体 FUN_6f098690/FUN_6f78a1d0")
    h8690, b8690 = body_of(0x6F098690)
    lines.append("  FUN_6f098690 体界 [0x6f098690, 0x%08x)（体长=%d B）全体：" % (b8690, b8690 - 0x6F098690))
    for l in disasm_lines(0x6F098690, b8690 - 0x6F098690):
        lines.append(l)
    chk("s5_8690_one", e8_sites(0x6F098690) == [0x6F099342], "%s" % e8_sites(0x6F098690))
    st_a1d0 = e8_sites(0x6F78A1D0)
    chk("s5_a1d0_pair", st_a1d0 == [0x6F099377, 0x6F099541], "%s" % st_a1d0)
    lines.append("  复钉：FUN_6f098690 E8 恰 %d（0x6f099342）；FUN_6f78a1d0 E8 恰 %d（%s）"
                 % (len(e8_sites(0x6F098690)), len(st_a1d0), ["0x%08x" % a for a in st_a1d0]))
    h_a1d0, b_a1d0 = body_of(0x6F78A1D0)
    lines.append("  FUN_6f78a1d0 体界 [0x6f78a1d0, 0x%08x)（体长=%d B）全体：" % (b_a1d0, b_a1d0 - 0x6F78A1D0))
    for l in disasm_lines(0x6F78A1D0, b_a1d0 - 0x6F78A1D0):
        lines.append(l)
    h_e3980, b_e3980 = body_of(0x6F0E3980)
    lines.append("  FUN_6f0e3980 体界 [0x6f0e3980, 0x%08x)（体长=%d B）全体＋E8 callee 前 8：" % (
        b_e3980, b_e3980 - 0x6F0E3980))
    for l in disasm_lines(0x6F0E3980, b_e3980 - 0x6F0E3980):
        lines.append(l)
    cal = []
    i = 0x6F0E3980 - tva
    while i < b_e3980 - tva - 5 and len(cal) < 8:
        if td[i] == 0xE8:
            rel = struct.unpack_from("<i", td, i + 1)[0]
            cal.append((tva + i, (tva + i + 5 + rel) & 0xFFFFFFFF))
        i += 1
    lines.append("    %s" % ["%08x->%08x" % x for x in cal])
    lines.append("  FUN_6f78a1d0 调用站窗（edx=&视口四值 装载复钉）：")
    for va, tag in ((0x6F099354, "推支 edx 装载"), (0x6F0994D6, "弹支 edx 装载")):
        bb = rd(va, 5)
        chk("s6_edx_load_%s" % tag[:2], bb == b"\xba" + struct.pack("<I", 0x6FBB9E28),
            "%s %s" % (tag, bb.hex()))
        lines.append("    %s 0x%08x = %s（mov edx,0x6fbb9e28）" % (tag, va, bb.hex()))
    lines.append("")

    # ---------- §6 视口四值 ----------
    lines.append("## §6 ④视口四值 DAT_6fbb9e28..34 间接写方")
    COV16 = [(b"\x0f\x11\x0d", "movups"), (b"\x0f\x29\x0d", "movaps"), (b"\xf3\x0f\x11\x0d", "movss"),
             (b"\xdd\x1d", "fstp qword"), (b"\x89\x0d", "mov"), (b"\xc7\x05", "mov imm32"),
             (b"\x89\x1d", "mov ebx"), (b"\x89\x15", "mov edx"), (b"\x89\x35", "mov esi"),
             (b"\x89\x3d", "mov edi")]
    cov = []
    for disp in (0x6FBB9E18, 0x6FBB9E1C, 0x6FBB9E20, 0x6FBB9E24, 0x6FBB9E28):
        for pre, kind in COV16:
            pat = pre + struct.pack("<I", disp)
            j = td.find(pat)
            while j >= 0:
                cov.append((tva + j, kind, disp))
                j = td.find(pat, j + 1)
    lines.append("  16B/qword/dword 覆盖形写站（disp∈{9e18..9e28}）恰 %d：%s" % (len(cov),
                 ["0x%08x/%s/0x%08x" % x for x in cov]))
    for tgt in (0x6FBB9E28, 0x6FBB9E2C, 0x6FBB9E30, 0x6FBB9E34):
        w = scan_abs(tgt)
        lines.append("  0x%08x 精确写形恰 %d：%s" % (tgt, len(w), ["0x%08x/%s" % (s, k) for s, k, _ in w]))
    for tgt in (0x6FBB9E28, 0x6FBB9E2C, 0x6FBB9E30, 0x6FBB9E34):
        r = scan_abs_read(tgt)
        lines.append("  0x%08x 读/取址/imm 装载站恰 %d：%s" % (tgt, len(r),
                     ["0x%08x/%s" % x for x in r]))
    lines.append("  读站容器分类（heur 55 8b ec）：")
    for tgt in (0x6FBB9E28, 0x6FBB9E2C, 0x6FBB9E30, 0x6FBB9E34):
        grp = {}
        for s, k in scan_abs_read(tgt):
            grp.setdefault(back_prologue(s), []).append((s, k))
        for hc in sorted(grp):
            lines.append("    0x%08x ×%d：%s" % (hc, len(grp[hc]), " ".join("%08x/%s" % x for x in grp[hc])))
    chk("s6_viewport_reads", len(scan_abs_read(0x6FBB9E28)) >= 2,
        "%d" % len(scan_abs_read(0x6FBB9E28)))
    lines.append("")

    # ---------- §7 0x6f09d3 域 ----------
    lines.append("## §7 ⑦0x6f09d3 清零站群容器体（域 0x6f09d2b0..0x6f09d39b）")
    heads = []
    i = 0x6F09D2B0 - tva
    while i < 0x6F09D39B - tva - 3:
        if td[i:i + 3] == b"\x55\x8b\xec":
            heads.append(tva + i)
        i += 1
    lines.append("  域内 55 8b ec 头恰 %d：%s" % (len(heads), ["0x%08x" % h for h in heads]))
    dom = []
    for k2, h0 in enumerate(heads):
        b1 = heads[k2 + 1] if k2 + 1 < len(heads) else 0x6F09D39B
        dom.append((h0, b1))
    def callees_in(h0, b1):
        out = []
        i = h0 - tva
        while i < b1 - tva - 5:
            if td[i] == 0xE8:
                rel = struct.unpack_from("<i", td, i + 1)[0]
                out.append((tva + i, (tva + i + 5 + rel) & 0xFFFFFFFF))
            i += 1
        return out

    for h0, b1 in dom:
        st18 = [(s, k) for s, k, _ in scan_abs(0x6FBB9E18) if h0 <= s < b1]
        lines.append("  --- 体 [0x%08x, 0x%08x)（%d B）9e18 清零站：%s；E8 callees：%s"
                     % (h0, b1, b1 - h0, ["0x%08x" % s for s, _ in st18],
                        ["%08x->%08x" % x for x in callees_in(h0, b1)][:6]))
    for h0, b1 in dom:
        lines.append("  体 0x%08x 全体：" % h0)
        for l in disasm_lines(h0, b1 - h0):
            lines.append(l)
    for h0, _b1 in dom:
        cs = e8_sites(h0)
        lines.append("  0x%08x E8 callers 恰 %d：%s" % (h0, len(cs),
                     ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in cs]))
    lines.append("  0x6f0991da 循环体容器（heur 0x%08x）头窗＋FUN_6f09d2b0 归属：" % back_prologue(0x6F0991DA))
    hc_loop = back_prologue(0x6F0991DA)
    lines.append("  （循环体窗已入 EV2 摘要 §7：0x6f0991a0..0x6f0991e5；本域调用站 0x6f0991c6→FUN_6f09d2b0）")
    lines.append("")

    # ---------- §8 FUN_6f098c20 ----------
    lines.append("## §8 ⑧FUN_6f098c20 帧时差测量体")
    h8c20, b8c20 = body_of(0x6F098C20)
    lines.append("  FUN_6f098c20 体界 [0x6f098c20, 0x%08x)（体长=%d B）全体：" % (b8c20, b8c20 - 0x6F098C20))
    for l in disasm_lines(0x6F098C20, b8c20 - 0x6F098C20):
        lines.append(l)
    st8c20 = e8_sites(0x6F098C20)
    lines.append("  FUN_6f098c20 E8 恰 %d 站：%s" % (len(st8c20),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st8c20]))
    lines.append("  FUN_6f09be30 头窗（0x50 B；帧时差来源＝9e18 步长上游）：")
    for l in disasm_lines(0x6F09BE30, 0x50):
        lines.append(l)
    lines.append("  FUN_6f098c20 调用站窗（0x6f09bea4..0x6f09bed0；dt 实参装填）：")
    for l in disasm_lines(0x6F09BEA4, 0x2C):
        lines.append(l)
    lines.append("")

    # ---------- §9 帧数据[1] 下游 ----------
    lines.append("## §9 ②帧数据[1] 负值域下游消费（FUN_6f0a2300 尾→FUN_6f190170→FUN_6f18f030）")
    lines.append("  FUN_6f0a2300 尾窗（0x6f0a2318..0x6f0a2360；p2→[+0x13c] 后支）：")
    for l in disasm_lines(0x6F0A2318, 0x48):
        lines.append(l)
    h190170, b190170 = body_of(0x6F190170)
    lines.append("  FUN_6f190170 体界 [0x6f190170, 0x%08x)（体长=%d B）全体：" % (b190170, b190170 - 0x6F190170))
    for l in disasm_lines(0x6F190170, b190170 - 0x6F190170):
        lines.append(l)
    st190170 = e8_sites(0x6F190170)
    lines.append("  FUN_6f190170 E8 恰 %d 站：%s" % (len(st190170),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st190170]))
    chk("s9_190170_caller_2300", any(0x6F0A2300 <= a < body_of(0x6F0A2300)[1] for a in st190170),
        "%s" % ["0x%08x" % a for a in st190170])
    h18f030, b18f030 = body_of(0x6F18F030)
    lines.append("  FUN_6f18f030 头窗（0x50 B；e0216 背景子件遍历 this+0x1c 链复钉）：")
    for l in disasm_lines(0x6F18F030, 0x50):
        lines.append(l)
    r13c = scan_d32_read(0x13C)
    grp13c = {}
    for s, k in r13c:
        grp13c.setdefault(back_prologue(s), []).append((s, k))
    lines.append("  [reg+disp32 0x13c] 读站恰 %d（容器 heur 分组前 12）：" % len(r13c))
    for hc in sorted(grp13c)[:12]:
        lines.append("    0x%08x ×%d：%s" % (hc, len(grp13c[hc]), " ".join("%08x/%s" % x for x in grp13c[hc])))
    w140 = scan_d32_write(0x140)
    lines.append("  [reg+disp32 0x140] 写站恰 %d（容器 heur 分组前 8）：" % len(w140))
    grp140 = {}
    for s, k in w140:
        grp140.setdefault(back_prologue(s), []).append((s, k))
    for hc in sorted(grp140)[:8]:
        lines.append("    0x%08x ×%d：%s" % (hc, len(grp140[hc]), " ".join("%08x/%s" % x for x in grp140[hc])))
    r9dd0 = scan_abs_read(0x6FBB9DD0)
    lines.append("  帧数据[1] 域 0x6fbb9dd0 绝对读站恰 %d：%s" % (len(r9dd0),
                 ["0x%08x/%s" % x for x in r9dd0]))
    lines.append("  FUN_6f0a27a0 头窗（+0x13c CFrame 域主读者候选）：")
    for l in disasm_lines(0x6F0A27A0, 0x30):
        lines.append(l)
    st_a27a0 = e8_sites(0x6F0A27A0)
    lines.append("  FUN_6f0a27a0 E8 恰 %d 站：%s" % (len(st_a27a0),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st_a27a0]))
    for va, tag in ((0x6F094A00, "+0x13c 读站容器A"), (0x6F094BE0, "+0x13c 读站容器B")):
        lines.append("  %s 0x%08x 头窗：" % (tag, va))
        for l in disasm_lines(va, 0x20):
            lines.append(l)
    lines.append("")

    # ---------- §10 slot12 选圈边界体 ----------
    lines.append("## §10 ⑨slot12 选圈边界体 FUN_6f3621e0/FUN_6f76f550/[+0x664][+0x660]")
    h621e0, b621e0 = body_of(0x6F3621E0)
    lines.append("  FUN_6f3621e0 体界 [0x6f3621e0, 0x%08x)（体长=%d B）全体：" % (b621e0, b621e0 - 0x6F3621E0))
    for l in disasm_lines(0x6F3621E0, b621e0 - 0x6F3621E0):
        lines.append(l)
    st621e0 = e8_sites(0x6F3621E0)
    b12 = body_of(0x6F3681C0)[1]
    lines.append("  FUN_6f3621e0 E8 恰 %d 站：%s（slot12 体界内站：%s）" % (len(st621e0),
                 ["0x%08x" % a for a in st621e0],
                 ["0x%08x" % a for a in st621e0 if 0x6F3681C0 <= a < b12]))
    h76550, b76550 = body_of(0x6F76F550)
    lines.append("  FUN_6f76f550 体界 [0x6f76f550, 0x%08x)（体长=%d B）全体：" % (b76550, b76550 - 0x6F76F550))
    for l in disasm_lines(0x6F76F550, b76550 - 0x6F76F550):
        lines.append(l)
    st76550 = e8_sites(0x6F76F550)
    lines.append("  FUN_6f76f550 E8 恰 %d 站：%s" % (len(st76550),
                 ["0x%08x[heur 0x%08x]" % (a, back_prologue(a)) for a in st76550]))
    for disp, tag in ((0x664, "[+0x664]"), (0x660, "[+0x660]")):
        w = scan_d32_write(disp)
        lines.append("  %s mod=02 写站恰 %d：%s" % (tag, len(w),
                     ["0x%08x/%s[heur 0x%08x]" % (s, k, back_prologue(s)) for s, k in w]))
    lines.append("  slot12 尾窗（0x6f3683a0..0x6f3683e8；[+0x664]≠−1→FUN_6f0a2800＋复位 −1 复钉）：")
    for l in disasm_lines(0x6F3683A0, 0x48):
        lines.append(l)
    lines.append("  slot12 头窗（0x6f3681c0..0x6f368220；[+0x664]/[+0x660]=−1＋FUN_6f76f550(edx=1) 复钉）：")
    for l in disasm_lines(0x6F3681C0, 0x60):
        lines.append(l)
    COV664 = [(b"\xf3\x0f\x7e" + bytes([0x80 | r]), "movq store") for r in range(8)] + \
             [(b"\x66\x0f\xd6" + bytes([0x80 | r]), "movq store66") for r in range(8)] + \
             [(b"\xf3\x0f\x11" + bytes([0x80 | r]), "movss") for r in range(8)] + \
             [(b"\x0f\x11" + bytes([0x80 | r]), "movups16B") for r in range(8)] + \
             [(b"\x0f\x29" + bytes([0x80 | r]), "movaps16B") for r in range(8)]
    cov664 = []
    for disp in (0x654, 0x658, 0x65C, 0x660):
        for pre, kind in COV664:
            pat = pre + struct.pack("<I", disp)
            j = td.find(pat)
            while j >= 0:
                cov664.append((tva + j, kind, disp))
                j = td.find(pat, j + 1)
    lines.append("  0x664 覆盖形写站（movq/movss/movups/movaps disp∈{654,658,65c,660}）恰 %d：%s" % (len(cov664),
                 ["0x%08x/%s/0x%x" % x for x in cov664]))
    for va, tag in ((0x6F0CAE80, "[+0x170] 记录访问器A"), (0x6F0CAE90, "[+0x170] 记录访问器B"),
                    (0x6F363350, "[+0x660] 尾支 callee")):
        lines.append("  %s 0x%08x 头窗：" % (tag, va))
        for l in disasm_lines(va, 0x24):
            lines.append(l)
    lines.append("  FUN_6f186fc0 头窗（[+0x170] 记录元素处理体）：")
    for l in disasm_lines(0x6F186FC0, 0x24):
        lines.append(l)
    w300 = scan_d32_write(0x300)
    lines.append("  [reg+disp32 0x300] 写站恰 %d（容器 heur 分组前 10）：" % len(w300))
    grp300 = {}
    for s, k in w300:
        grp300.setdefault(back_prologue(s), []).append((s, k))
    for hc in sorted(grp300)[:10]:
        lines.append("    0x%08x ×%d：%s" % (hc, len(grp300[hc]), " ".join("%08x/%s" % x for x in grp300[hc])))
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
