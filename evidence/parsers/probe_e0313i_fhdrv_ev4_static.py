#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313i_fhdrv_ev4_static.py — E-0313 增补（FHDRV-EV4）静态取证探针（零桥 capstone 纯字节读）

INPUT-W4（R186，消费注记十）沿留六件的零桥取证面：
  §0 目标身份：Game.dll sha256 与节表
  §1 ①世界拾取内层 FUN_6f36ec40 深体：体界、SEH 帧、[wf+0x168] 锁门、[+0x3e0] 门、
     四模式使能链、光标类计算、FUN_6f366950 站、三分支、[wf+0x1c4]=0 写站 0x6f36ef68、
     TRefCnt 释放族、wf slot4 fire 站族、事件 ctor 族
  §2 ②缓存坐标第二臂 FUN_6f36f210 深体：体界、9e04/9e0c 访问形、FUN_6f36ec40 站、
     E8 callers、imm32 引用面
  §3 ③CFrame 槽10 FUN_6f0a22b0 深体其余门位：体界、[wf+0x108] 门、坐标读、尾调
     FUN_6f0bd460 与 add ecx,0xb4 形
  §4 ⑤帧树递归分发 FUN_6f0996e0 全体：体界、slot10 派发站（0x6f09978b/0x6f09984f）、
     焦点安装/释放臂（0x6f0998e0/0x6f099900）、子链读站、焦点全局触点、E8 callers、ret
  §5 ④CGameUI 注入链上游：FUN_6f09be30 头窗＋尾窗（渲染根槽9 站 0x6f09bf29 与
     FUN_6f0996e0 站 0x6f09bf3b 的实参窗与先后序）、层回调注册 imm32 站
  §6 ⑥选圈贴地归口与 world_entry 帧走查驱动：FUN_6f637730/6f637630 E8 callers、
     FUN_6f76f550 九站复钉
用法：
  python -I evidence/parsers/probe_e0313i_fhdrv_ev4_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313i-fhdrv-ev4-static.txt（双跑同哈希）。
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313i-fhdrv-ev4-static.txt")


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

    def find_all(pat, lo=0, hi=0):
        out = []
        start = 0 if lo == 0 else max(0, lo - tva)
        end = len(td) - len(pat) if hi == 0 else min(len(td) - len(pat), hi - tva)
        j = td.find(pat, start)
        while j >= 0 and j <= end:
            out.append(tva + j)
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

    def next_head(va, limit=0x2000):
        for d in range(1, limit):
            off = img.va2off(va + d)
            if off is None:
                return None
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                return va + d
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

    def disasm_lines(va, n, cap=500):
        out = []
        for ins in img.md.disasm(rd(va, n), va):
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

    def head_by_int3(va, maxb=0x400):
        """va 前最近 int3 之后的字节＝真函数头（无 55 8b ec 序言函数适用）。"""
        for d in range(1, maxb):
            off = img.va2off(va - d)
            if off is None:
                break
            if img.data[off] == 0xCC:
                return va - d + 1
        return None

    def vt_of_rdata(va):
        """.rdata vt 槽站 → 回溯 COL 指针（0x6fa7-0x6fa9 域，e0335 COL 域实测）→ vt 基/槽号/TD 类名。"""
        for d in range(0, 0x1000, 4):
            a = va - d
            off = img.va2off(a)
            if off is None:
                return None
            v = struct.unpack_from("<I", img.data, off)[0]
            if 0x6FA70000 <= v < 0x6FA90000:
                vt_base = a + 4
                col = v
                td = u32(col + 0xC)
                name = ""
                if td:
                    off2 = img.va2off(td + 0x10)
                    if off2 is not None:
                        raw2 = img.data[off2:off2 + 96]
                        name = raw2.split(b"\x00")[0].decode("ascii", "replace")
                return vt_base, (va - vt_base) // 4, col, name
        return None

    def dump_imm32(value, note, txt_only=False):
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
        txt = [h for h in hits if h[0] == ".text"]
        oth = [h for h in hits if h[0] != ".text"]
        lines.append("  0x%08x（%s）全镜像恰 %d 站（.text %d＋他节 %d）" % (value, note, len(hits), len(txt), len(oth)))
        for nm, va, pre in txt:
            lines.append("    .text 0x%08x  前2B=%s" % (va, pre))
        if not txt_only and oth:
            secset = sorted(set(n for n, _, _ in oth))
            lines.append("    他节（表域引用，计数不展开）：%s" % secset)
        return txt, oth

    # ------------------------------------------------------------------
    lines.append("== E-0313 增补（FHDRV-EV4）静态探针：INPUT-W4 R186 沿留六件零桥字节面 ==")
    lines.append("")

    # §0 身份
    lines.append("== §0 目标身份 ==")
    h = hashlib.sha256(img.data).hexdigest()
    lines.append("Game.dll sha256 = %s" % h)
    chk("game.sha256", h == EXPECTED_GAME_SHA256, h)
    lines.append(".text va=0x%08x vsz=0x%x raw=0x%x rsz=0x%x" % (tva, tvsz, traw, trsz))
    chk("text.section", trsz > 0x400000, "%d" % trsz)
    lines.append("")

    # §1 FUN_6f36ec40 深体
    lines.append("== §1 FUN_6f36ec40 世界拾取内层（体界与站族） ==")
    F = 0x6F36EC40
    G = 0x6F36F210  # 第二臂紧跟（体界上界候选）
    nh1 = next_head(F)
    lines.append("next_head(0x6f36ec40) = %s" % ("0x%08x" % nh1 if nh1 else "None"))
    chk("s1.next_head_is_f210", nh1 == G, "0x%08x" % (nh1 or 0))
    body_hex = rd(F, G - F)
    _, f_end = body_of(F)
    lines.append("linear body end（int3/解码中断界） = 0x%08x（体长 %d B）" % (f_end, f_end - F))
    chk("s1.linear_end_le_f210", f_end <= G, "0x%08x" % f_end)
    # SEH 帧与锁门（esi 形：cmp dword [esi+0x168],0）
    chk("s1.lock_gate_cmp168", body_hex.find(bytes.fromhex("83be68010000")) >= 0,
        "cmp dword [esi+0x168],0")
    chk("s1.cg_singleton_imm", len(find_all(struct.pack("<I", 0x6FBE4238), F, G)) >= 1,
        "[0x6fbe4238] imm 站数=%d" % len(find_all(struct.pack("<I", 0x6FBE4238), F, G)))
    lines.append("头窗（0x40B）：")
    for l in disasm_lines(F, 0x40):
        lines.append(l)
    # 早返 1 支：mov eax,1; ret 8
    chk("s1.early_ret1", body_hex.find(bytes.fromhex("b801000000")) >= 0, "mov eax,1")
    # CGameUI 单例门
    i = body_hex.find(bytes.fromhex("a13842be6f"))
    if i >= 0:
        lines.append("CGameUI 门窗（A1 站 0x%08x 起 0x30B）：" % (F + i))
        for l in disasm_lines(F + i, 0x30):
            lines.append(l)
    chk("s1.gate_3e0_read", body_hex.find(bytes.fromhex("e0030000")) >= 0, "[x+0x3e0] 读")
    # 站族
    st = {}
    for tgt, nm2 in ((0x6F35EF40, "FUN_6f35ef40 锁init"), (0x6F34F3A0, "FUN_6f34f3a0 访问器"),
                     (0x6F368D60, "FUN_6f368d60 hover/tip"), (0x6F350BB0, "FUN_6f350bb0 使能查询"),
                     (0x6F399560, "FUN_6f399560 句柄A"), (0x6F3995D0, "FUN_6f3995d0 句柄B"),
                     (0x6F366950, "FUN_6f366950 光标类"), (0x6F1D5720, "FUN_6f1d5720 换算"),
                     (0x6F1FDAA0, "FUN_6f1fdaa0 域3门"), (0x6F1D5020, "FUN_6f1d5020 解析"),
                     (0x6F0380B0, "FUN_6f0380b0 解析B"), (0x6F35EE00, "事件ctor A"),
                     (0x6F35EEA0, "事件ctor B"), (0x6F35EF60, "事件ctor C"),
                     (0x6F210B30, "事件ctor D"), (0x6F35EDB0, "泛用事件ctor")):
        st[tgt] = e8_sites(tgt, F, G)
        lines.append("E8 %s 0x%08x 恰 %d 站：%s" % (nm2, tgt, len(st[tgt]),
                     " ".join("0x%08x" % x for x in st[tgt])))
    chk("s1.lock_init", len(st[0x6F35EF40]) == 1, str(st[0x6F35EF40]))
    chk("s1.accessor", len(st[0x6F34F3A0]) == 1, str(st[0x6F34F3A0]))
    chk("s1.hovertip", len(st[0x6F368D60]) == 1, str(st[0x6F368D60]))
    chk("s1.enable_x4", len(st[0x6F350BB0]) == 4, str(st[0x6F350BB0]))
    chk("s1.cursorcls", len(st[0x6F366950]) == 1, str(st[0x6F366950]))
    chk("s1.convert", len(st[0x6F1D5720]) == 1, str(st[0x6F1D5720]))
    chk("s1.ctorA", len(st[0x6F35EE00]) == 1, str(st[0x6F35EE00]))
    chk("s1.ctorB", len(st[0x6F35EEA0]) == 1, str(st[0x6F35EEA0]))
    chk("s1.ctorC", len(st[0x6F35EF60]) == 1, str(st[0x6F35EF60]))
    chk("s1.ctorD", len(st[0x6F210B30]) == 1, str(st[0x6F210B30]))
    # 光标类常量
    chk("s1.cur_0x31", body_hex.find(bytes.fromhex("31000000")) >= 0 and
        body_hex.find(bytes.fromhex("35000000")) >= 0, "imm 0x31/0x35")
    chk("s1.cur_0x20000", body_hex.find(bytes.fromhex("00000200")) >= 0, "imm 0x20000")
    # [wf+0x1c4] 写站 0x6f36ef68
    w = rd(0x6F36EF68, 10)
    lines.append("0x6f36ef68 字节（[wf+0x1c4] 第三写站）＝ %s" % w.hex())
    chk("s1.c4_write_station", w == bytes.fromhex("c786c401000000000000"),
        "mov dword [esi+0x1c4],0")
    # [wf+0x1c4] 读站（cmp [ecx+0x1c4],0 = 83 b9 c4 01 00 00 00）
    n_c4 = len(find_all(bytes.fromhex("83bec401000000"), F, G))
    lines.append("[esi+0x1c4] cmp 读站（体内）恰 %d：%s" % (n_c4,
                 " ".join("0x%08x" % x for x in find_all(bytes.fromhex("83bec401000000"), F, G))))
    chk("s1.c4_read", n_c4 == 1, "%d" % n_c4)
    # TRefCnt 释放族：dec dword [eax+4]（ff 48 04）与 call [eax]（ff 10）
    n_dec = sum(len(find_all(bytes([0xFF, 0x48 | r, 0x04]), F, G)) for r in (0, 1, 2, 3, 6, 7))
    n_dtor = len(find_all(bytes.fromhex("ff10"), F, G))
    lines.append("dec dword [eax+4]（TRefCnt--）恰 %d；call [eax]（vt slot0 析构）恰 %d" % (n_dec, n_dtor))
    chk("s1.trefcnt_dec", n_dec >= 4, "%d" % n_dec)
    chk("s1.vt0_dtor", n_dtor >= 4, "%d" % n_dtor)
    # wf slot4 fire 站：call [ecx+0x10]（ff 51 10）
    n_fire = sum(len(find_all(bytes.fromhex(h), F, G)) for h in ("ff5010", "ff5110", "ff5210"))
    lines.append("call [eax/ecx/edx+0x10]（wf vt slot4 fire）恰 %d" % n_fire)
    chk("s1.slot4_fire", n_fire == 4, "%d" % n_fire)
    # push 0x1a0066（68 66 00 1a 00 → 操作数 4B "66001a00"）
    n_1a0066 = len(find_all(bytes.fromhex("66001a00"), F, G))
    lines.append("imm 0x1a0066 站（体内操作数形）恰 %d：%s" % (n_1a0066,
                 ["0x%08x" % x for x in find_all(bytes.fromhex("66001a00"), F, G)]))
    chk("s1.tag_1a0066", n_1a0066 >= 1, "%d" % n_1a0066)
    # 光标类调用实参窗
    cs = st[0x6F366950][0]
    lines.append("FUN_6f366950 站前实参窗（站前 0x30B）：")
    if cs - 0x30 >= F:
        for l in disasm_lines(cs - 0x30, 0x30):
            lines.append(l)
    # 尾窗：返回值与 ret
    lines.append("尾窗（线性末 0x40B）：")
    for l in disasm_lines(max(F, f_end - 0x40), min(0x40, f_end - max(F, f_end - 0x40))):
        lines.append(l)
    # 事件 ctor 族头窗＋泛用 ctor 引用
    for tgt, nm2 in ((0x6F35EE00, "A"), (0x6F35EEA0, "B"), (0x6F35EF60, "C"), (0x6F210B30, "D")):
        lines.append("事件 ctor %s 0x%08x 头窗：" % (nm2, tgt))
        for l in disasm_lines(tgt, 0x20):
            lines.append(l)
        gen = e8_sites(0x6F35EDB0, tgt, tgt + 0x60)
        lines.append("  泛用 ctor 0x6f35edb0 引用：%s" % (" ".join("0x%08x" % x for x in gen) or "（0x60B 窗内无）"))
    gen_all = e8_sites(0x6F35EDB0)
    lines.append("泛用事件 ctor 0x6f35edb0 全镜像 E8 恰 %d 站" % len(gen_all))
    lines.append("0x6f35edb0 头窗（0x20B）：")
    for l in disasm_lines(0x6F35EDB0, 0x20):
        lines.append(l)
    # 事件 tag imm32（1a006x）.text 站普查（逐站带前置 1B 以辨 mov-imm/push 形）
    lines.append("事件 tag imm32（1a006x）.text 站普查（前置 1B）：")
    for tag in (0x1A0064, 0x1A0065, 0x1A0066, 0x1A0067, 0x1A0068):
        sites = find_all(struct.pack("<I", tag))
        withpre = []
        for x in sites:
            off = img.va2off(x)
            pre = img.data[off - 1] if off and off >= 1 else 0
            withpre.append((x, pre))
        lines.append("  0x%08x 恰 %d 站：%s" % (
            tag, len(withpre), " ".join("0x%08x/%02x" % (x, pre) for x, pre in withpre[:20])))
    lines.append("")

    # §2 FUN_6f36f210 第二臂
    lines.append("== §2 FUN_6f36f210 缓存坐标第二臂 ==")
    _, g_end = body_of(G)
    lines.append("体 = [0x6f36f210, 0x%08x)（%d B）" % (g_end, g_end - G))
    lines.append("全体：")
    for l in disasm_lines(G, g_end - G):
        lines.append(l)
    b2 = rd(G, g_end - G)
    chk("s2.cache_9e04", b2.find(bytes.fromhex("049ebb6f")) >= 0, "imm [0x6fbb9e04]")
    chk("s2.cache_9e0c", b2.find(bytes.fromhex("0c9ebb6f")) >= 0, "imm [0x6fbb9e0c]")
    chk("s2.call_ec40", e8_sites(F, G, g_end) == [0x6F36F243],
        str(e8_sites(F, G, g_end)))
    lines.append("E8 callers（0x6f36f210 全镜像）恰 %d 站：%s" % (
        len(e8_sites(G)), " ".join("0x%08x[heur 0x%08x]" % (x, back_prologue(x)) for x in e8_sites(G))))
    dump_imm32(G, "FUN_6f36f210 地址引用")
    # 第二臂 caller 真身定谳（0x6f372611 所在函数＝int3 前扫头；0x6f372560=43B 前邻 vt 函数）
    lines.append("第二臂 caller 真身（call 站 0x6f372611 int3 前扫头）")
    c_head = head_by_int3(0x6F372611)
    lines.append("  真身头 = %s（heur back_prologue=0x%08x＝误归属源）" % (
        ("0x%08x" % c_head) if c_head else "未定位", back_prologue(0x6F372611)))
    if c_head:
        _, c_end = body_of(c_head)
        lines.append("  真身体 = [0x%08x, 0x%08x)（%d B）" % (c_head, c_end, c_end - c_head))
        for tag, nm2 in ((0x1A0066, "0x1a0066"), (0x1A0067, "0x1a0067")):
            t_in = [x for x in find_all(struct.pack("<I", tag), c_head, c_end)]
            lines.append("  imm %s（真身体内）恰 %d：%s" % (nm2, len(t_in), " ".join("0x%08x" % x for x in t_in)))
        lines.append("  真身 E8 callers 恰 %d 站：%s" % (
            len(e8_sites(c_head)), " ".join("0x%08x[heur 0x%08x]" % (x, back_prologue(x)) for x in e8_sites(c_head))))
        dump_imm32(c_head, "真身 %s 地址引用" % ("0x%08x" % c_head))
        lines.append("  真身头窗（0x20B）：")
        for l in disasm_lines(c_head, 0x20):
            lines.append(l)
    _, p_end = body_of(0x6F372560)
    lines.append("  前邻函数 0x6f372560 体 = [0x6f372560, 0x%08x)（%d B）" % (p_end, p_end - 0x6F372560))
    dump_imm32(0x6F372560, "0x6f372560 地址引用")
    lines.append("")

    # §3 FUN_6f0a22b0 CFrame 槽10
    lines.append("== §3 FUN_6f0a22b0 CFrame 槽10 命中区判定（其余门位） ==")
    A = 0x6F0A22B0
    _, a_end = body_of(A)
    lines.append("体 = [0x6f0a22b0, 0x%08x)（%d B）；next_head = %s" % (
        a_end, a_end - A, ("0x%08x" % next_head(A)) if next_head(A) else "None"))
    lines.append("全体：")
    for l in disasm_lines(A, a_end - A):
        lines.append(l)
    b3 = rd(A, a_end - A)
    chk("s3.gate_0x108", b3.find(bytes.fromhex("83b908010000")) >= 0, "cmp dword [ecx+0x108],0")
    chk("s3.coord_24_28", b3.find(bytes.fromhex("24")) >= 0 and b3.find(bytes.fromhex("28")) >= 0,
        "坐标读 [+0x24]/[+0x28]")
    chk("s3.rect_tail", e8_sites(0x6F0BD460, A, a_end) != [] or
        b3.find(bytes.fromhex("e9")) >= 0, "FUN_6f0bd460 尾站")
    lines.append("FUN_6f0bd460 E8 站（体内）：%s" % " ".join("0x%08x" % x for x in e8_sites(0x6F0BD460, A, a_end)))
    lines.append("add ecx,0xb4 形（81 c1 b4 00 00 00）:%s" % (
        "在" if b3.find(bytes.fromhex("81c1b4000000")) >= 0 else "无"))
    lines.append("ret 形（尾 3B）＝ %s" % rd(a_end - 3, 3).hex())
    lines.append("")

    # §4 FUN_6f0996e0 帧树递归分发全体
    lines.append("== §4 FUN_6f0996e0 帧树递归分发（体界与派发/焦点站） ==")
    W = 0x6F0996E0
    _, w_end = body_of(W)
    lines.append("体 = [0x6f0996e0, 0x%08x)（%d B）；next_head = %s" % (
        w_end, w_end - W, ("0x%08x" % next_head(W)) if next_head(W) else "None"))
    b4 = rd(W, w_end - W)
    # slot10 派发站：call [reg+disp8 0x28]
    s10 = [x for x in find_all(bytes.fromhex("ff5028"), W, w_end) + find_all(bytes.fromhex("ff5128"), W, w_end)
           + find_all(bytes.fromhex("ff5228"), W, w_end)]
    s10.sort()
    lines.append("call [reg+0x28]（slot10 派发）恰 %d 站：%s" % (len(s10), " ".join("0x%08x" % x for x in s10)))
    chk("s4.slot10_two", len(s10) == 2 and 0x6F09978B in s10 and 0x6F09984F in s10,
        str(["0x%08x" % x for x in s10]))
    for x in s10:
        lines.append("slot10 站 0x%08x 前实参窗（0x20B）：" % x)
        for l in disasm_lines(max(W, x - 0x20), x - max(W, x - 0x20)):
            lines.append(l)
    # 焦点安装/释放臂（EV2 普查站 0x6f0998e0/0x6f099900——体界后邻域，容器归属 §4b 定谳）
    REG = [w_end, next_head(W) or (w_end + 0x200)]
    or10 = []
    anef = []
    for r in (0, 1, 2, 3, 6, 7):
        or10 += find_all(bytes([0x83, 0x88 | r, 0xB0, 0x00, 0x00, 0x00, 0x10]), REG[0], REG[1])
        anef += find_all(bytes([0x83, 0xA0 | r, 0xB0, 0x00, 0x00, 0x00, 0xEF]), REG[0], REG[1])
    or10.sort()
    anef.sort()
    lines.append("邻域窗 [%s, %s)" % ("0x%08x" % REG[0], "0x%08x" % REG[1]))
    lines.append("or [reg+0xb0],0x10（焦点安装臂）恰 %d：%s" % (len(or10), " ".join("0x%08x" % x for x in or10)))
    lines.append("and [reg+0xb0],0xef（焦点释放臂）恰 %d：%s" % (len(anef), " ".join("0x%08x" % x for x in anef)))
    chk("s4.focus_or_arm", or10 == [0x6F0998E0], str(["0x%08x" % x for x in or10]))
    chk("s4.focus_and_arm", anef == [0x6F099900], str(["0x%08x" % x for x in anef]))
    for x in sorted(or10 + anef):
        lines.append("焦点臂 0x%08x 后窗（0x18B）：" % x)
        for l in disasm_lines(x, 0x18):
            lines.append(l)
    # §4b 邻域容器归属定谳（0x6f0998e0/0x6f099900 所在函数＝int3 前扫头）
    nb_head = None
    d = 1
    while d < 0x400:
        off = img.va2off(0x6F0998E0 - d)
        if off is None:
            break
        if img.data[off] == 0xCC:
            nb_head = 0x6F0998E0 - d + 1
            break
        d += 1
    lines.append("§4b 邻域容器头（0x6f0998e0 前最近 int3 之后）＝ %s" % (
        ("0x%08x" % nb_head) if nb_head else "未定位"))
    if nb_head:
        lines.append("邻域容器头窗（0x20B）：")
        for l in disasm_lines(nb_head, 0x20):
            lines.append(l)
        lines.append("邻域容器全体：")
        for l in disasm_lines(nb_head, REG[1] - nb_head, cap=80):
            lines.append(l)
    # 子链读站（容器链形：mov eax,[edi+0x18]（子容器头）＋mov ecx,[esi+0xc]（子帧））
    n_h = len(find_all(bytes.fromhex("8b4718"), W, w_end))
    n_c = len(find_all(bytes.fromhex("8b4e0c"), W, w_end))
    lines.append("[edi+0x18]（子容器头）读站恰 %d；[esi+0xc]（子帧）读站恰 %d" % (n_h, n_c))
    chk("s4.child_chain_reads", n_h >= 1 and n_c >= 1, "head=%d child=%d" % (n_h, n_c))
    dump_imm32(0x6F0998E0, "焦点安装小包装 0x6f0998e0")
    dump_imm32(0x6F099900, "焦点释放小包装 0x6f099900")
    # 头段钉：走查旗门/局部 vt 0x6f956574/0.5f/slot48 前站
    chk("s4.gate_b0_bit3", rd(0x6F099710, 7) == bytes.fromhex("f687b000000003"),
        "test byte [edi+0xb0],3")
    chk("s4.local_vt_6574", rd(0x6F099741, 7) == bytes.fromhex("c745bc746595 6f".replace(" ", "")),
        "mov dword [ebp-0x44],0x6f956574")
    chk("s4.slot48_precall", rd(0x6F099780, 6) == bytes.fromhex("ff90c0000000"),
        "call [eax+0xc0]（slot48）@0x6f099780")
    chk("s4.selfcall", e8_sites(W, W, w_end) == [0x6F099824],
        str(["0x%08x" % x for x in e8_sites(W, W, w_end)]))
    selfcall = e8_sites(W, W, w_end)
    lines.append("自递归 E8 站：%s" % (" ".join("0x%08x" % x for x in selfcall) or "无"))
    # 焦点/接管全局触点（体内 imm32）
    for g, nm2 in ((0x6FBB9D94, "焦点全局 9d94"), (0x6FBB9D8C, "接管者 9d8c"),
                   (0x6FBB9D90, "活动控件 9d90"), (0x6FBB9D98, "焦点持有 9d98"),
                   (0x6FBB9D88, "渲染根 9d88")):
        n_g = len(find_all(struct.pack("<I", g), W, w_end))
        lines.append("0x%08x（%s）体内 imm32 恰 %d" % (g, nm2, n_g))
    for tgt, nm2 in ((0x6F09CF40, "9d8c 接管者 setter"), (0x6F09CEE0, "9d94 setter"),
                     (0x6F09C170, "焦点安装槽25体"), (0x6F09BF80, "焦点释放槽26体")):
        t = e8_sites(tgt, W, w_end)
        lines.append("E8 %s 0x%08x（体内）恰 %d 站：%s" % (nm2, tgt, len(t), " ".join("0x%08x" % x for x in t)))
    lines.append("全体：")
    for l in disasm_lines(W, w_end - W, cap=420):
        lines.append(l)
    lines.append("E8 callers（0x6f0996e0 全镜像）恰 %d 站：%s" % (
        len(e8_sites(W)), " ".join("0x%08x[heur 0x%08x]" % (x, back_prologue(x)) for x in e8_sites(W))))
    dump_imm32(W, "FUN_6f0996e0 地址引用")
    lines.append("ret 形（尾 3B）＝ %s" % rd(w_end - 3, 3).hex())
    lines.append("")

    # §5 FUN_6f09be30 注入链上游（头窗＋尾窗＋层回调注册）
    lines.append("== §5 FUN_6f09be30 帧驱动层回调（头窗/尾窗/根派发/分发体站） ==")
    B = 0x6F09BE30
    _, b_end = body_of(B)
    lines.append("体 = [0x6f09be30, 0x%08x)（%d B）；next_head = %s" % (
        b_end, b_end - B, ("0x%08x" % next_head(B)) if next_head(B) else "None"))
    lines.append("头窗（0x40B）：")
    for l in disasm_lines(B, 0x40):
        lines.append(l)
    chk("s5.frame0_write", rd(0x6F09BE46, 8) == bytes.fromhex("f30f1105cc9dbb6f"),
        "movss [0x6fbb9dcc],xmm0 @0x6f09be46（e0304 ㉝ 复钉）")
    lines.append("尾窗（0x6f09bf10 起至体末）：")
    t0 = min(0x6F09BF10, b_end - 0x80) if b_end > 0x6F09BF10 else max(B, b_end - 0x80)
    for l in disasm_lines(t0, b_end - t0, cap=80):
        lines.append(l)
    chk("s5.root_slot9_call", rd(0x6F09BF29, 3) == bytes.fromhex("ff5024"),
        "call [eax+0x24] @0x6f09bf29")
    chk("s5.root_from_9d88", find_all(bytes.fromhex("8b0d889dbb6f"), B, b_end) != [],
        "mov ecx,[0x6fbb9d88]（根读站）")
    chk("s5.dispatch_call", e8_sites(W, B, b_end) == [0x6F09BF3B],
        "call FUN_6f0996e0 @0x6f09bf3b")
    lines.append("派发体站前实参窗（0x6f09bf29..0x6f09bf3b）：")
    for l in disasm_lines(0x6F09BF29, 0x6F09BF3B - 0x6F09BF29):
        lines.append(l)
    chk("s5.order_slot9_before_dispatch", 0x6F09BF29 < 0x6F09BF3B, "站序")
    chk("s5.dispatch_arg_6308", rd(0x6F09BF36, 5) == bytes.fromhex("680863b66f"),
        "push 0x6fb66308（鼠标事件镜像域头）")
    chk("s5.takeover_cmp", rd(0x6F09BF44, 6) == bytes.fromhex("39058c9dbb6f"),
        "cmp dword [0x6fbb9d8c],eax")
    chk("s5.takeover_setter", e8_sites(0x6F09CF40, B, b_end) == [0x6F09BF4E],
        str(e8_sites(0x6F09CF40, B, b_end)))
    chk("s5.slot35_notify", rd(0x6F09BF65, 6) == bytes.fromhex("ff908c000000"),
        "call [eax+0x8c]（slot35 停用通知）@0x6f09bf65")
    chk("s5.fps_gate", rd(0x6F09BE34, 7) == bytes.fromhex("833de462b66f00"),
        "cmp dword [0x6fb662e4],0（帧率门）")
    chk("s5.fd1_copy", rd(0x6F09BE4E, 8) == bytes.fromhex("f30f1005149ebb6f"),
        "movss xmm0,[0x6fbb9e14]（帧数据[1] 种子读）")
    chk("s5.ret8", rd(0x6F09BF56, 3) == bytes.fromhex("c20800"), "ret 8")
    dump_imm32(B, "FUN_6f09be30 地址引用（层回调注册）")
    lines.append("FUN_6f1759d0（CILayer 层插入体）头窗：")
    for l in disasm_lines(0x6F1759D0, 0x20):
        lines.append(l)
    lines.append("")

    # §6 选圈贴地归口与 world_entry 帧走查驱动
    lines.append("== §6 选圈贴地每帧站归口（FUN_6f637730/6f637630 callers） ==")
    for tgt, nm2 in ((0x6F637730, "选圈每帧站"), (0x6F637630, "选圈每帧站容器"), (0x6F76F550, "image 处理转发壳")):
        cs6 = e8_sites(tgt)
        lines.append("E8 %s 0x%08x 恰 %d 站" % (nm2, tgt, len(cs6)))
        grp = {}
        for x in cs6:
            grp.setdefault(back_prologue(x), []).append(x)
        for hc in sorted(grp):
            lines.append("    容器 0x%08x ×%d：%s" % (hc, len(grp[hc]), " ".join("0x%08x" % x for x in grp[hc])))
        if tgt == 0x6F76F550:
            chk("s6.f550_nine", len(cs6) == 9, "%d" % len(cs6))
    lines.append("E8 callers=0 ⇒ 表驱动：.rdata 站逐站接口表定谳（表起点＝函数域回溯界＋表尾名串）")
    for tgt, nm2 in ((0x6F637630, "选圈每帧站容器"), (0x6F637730, "选圈每帧站"),
                     (0x6F0998E0, "焦点安装小包装"), (0x6F099900, "焦点释放小包装")):
        hits = []
        j = 0
        pat = struct.pack("<I", tgt)
        while True:
            j = img.data.find(pat, j)
            if j < 0:
                break
            nm, va = sec_of(j)
            if nm is not None:
                hits.append((nm, va))
            j += 1
        lines.append("  0x%08x（%s）全镜像恰 %d 站" % (tgt, nm2, len(hits)))
        tbls = []
        for nm, va in hits:
            if nm != ".rdata":
                lines.append("    %s:0x%08x" % (nm, va))
                continue
            # 表起点：回溯至首个非函数域 dword
            start = va
            for d in range(0, 0x800, 4):
                a = va - d
                v = u32(a)
                if not (0x6F001000 <= v < 0x6FA00000):
                    start = a + 4
                    break
            # 表尾名串：终点后首个非函数域 dword 起读 C 串
            end = start
            while True:
                v = u32(end)
                if not (0x6F001000 <= v < 0x6FA00000):
                    break
                end += 4
            off3 = img.va2off(end)
            nmstr = img.data[off3:off3 + 40].split(b"\x00")[0].decode("ascii", "replace")
            lines.append("    .rdata:0x%08x → 接口表 [0x%08x..0x%08x)（%d 项）表名串=\"%s\" 本函数槽偏=+%d（slot %d）" % (
                va, start, end, (end - start) // 4, nmstr, va - start, (va - start) // 4))
            tbls.append((start, end, nmstr))
        cs_t = e8_sites(tgt)
        lines.append("    E8 callers 恰 %d 站：%s" % (len(cs_t),
                     " ".join("0x%08x[heur 0x%08x]" % (x, back_prologue(x)) for x in cs_t) or "无"))
    lines.append("")
    lines.append("")

    # §7 FUN_6f36ec40 线性体段补录（capstone 线性失同步段——e0335c 同现象；尾段经字节窗直读）
    lines.append("== §7 FUN_6f36ec40 SEH 尾段与体末（字节窗直读） ==")
    ep = body_hex.find(bytes.fromhex("64890d00000000"))
    lines.append("SEH 尾段站（mov dword fs:[0],ecx）体內 imm = %s" % (
        ("0x%08x" % (F + ep)) if ep >= 0 else "未命中"))
    if ep >= 0:
        for l in disasm_lines(F + ep, min(0x30, G - (F + ep))):
            lines.append(l)
    n_ret8 = [x for x in find_all(bytes.fromhex("c20800"), F, G)]
    lines.append("ret 8 站（c20800）恰 %d：%s" % (len(n_ret8), " ".join("0x%08x" % x for x in n_ret8)))
    chk("s1.ret8_present", len(n_ret8) >= 1, "%d" % len(n_ret8))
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
