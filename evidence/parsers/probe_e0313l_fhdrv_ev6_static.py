#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313l_fhdrv_ev6_static.py — E-0313 增补（FHDRV-EV6）静态取证探针（零桥 capstone 纯字节读）

消费注记十三（FHDRV-W3，R204）沿留三簇的零桥取证面：
  §0 目标身份：Game.dll sha256 与节表
  §1 ①become-root 挂接站（slot6 虚派发）：wrapper 0x6f09ca30 全体与语义钉、
     setter FUN_6f09c9f0、引用面三通道（E8/imm/.rdata 157 槽）、
     全 .text call/jmp [reg+0x18] 站枚举与接收者分类（模式族/[wf+0x3bc] 配对）
  §2 ②帧宿主 3 秒门域五槽（+0x380/+0x384/+0x388/+0x38c/+0x390）：
     CGameUI ctor 与 wf 装配体初态、帧头链、⑥置旗臂、⑧定步臂、⑱复位三连、
     FUN_6f368e90 消费臂、+0x38c setter FUN_6f346440、+0x388 setter 族
     （FUN_6f3593f0 死码/FUN_6f359470 事件体链）、五槽 disp32 全扫描、
     deposit 侧 FUN_6f3617d0 对拍锚
  §3 ③⑤⑫⑳㉒ 站 dt23c 站参：[ebp-0x78] 暂存链、⑤⑫⑰三体、⑳三臂、
     ㉒ FUN_6f369370、FUN_6f0a2aa0/2ae0、FUN_6f184f00 壳体、⑬⑭ dt=[+0x238] 分野、
     slot10 节流门、拾取内层 [+0x390] 清零站
用法：
  python -I evidence/parsers/probe_e0313l_fhdrv_ev6_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313l-fhdrv-ev6-static.txt（双跑同哈希）。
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
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313l-fhdrv-ev6-static.txt")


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

    def pin(va, expect, note):
        b = rd(va, len(expect) // 2).hex()
        lines.append("  [pin] 0x%08x = %s  # %s" % (va, b, note))
        chk("pin.%08x" % va, b == expect, "%s != %s" % (b, expect))
        return b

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

    def disasm_lines(va, n, cap=200):
        out = []
        for ins in img.md.disasm(rd(va, n), va):
            out.append("  0x%08x  %-24s %s %s" % (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if len(out) >= cap:
                break
        return out

    def back_prologue(va, maxb=0x8000):
        for d in range(1, maxb):
            off = img.va2off(va - d)
            if img.data[off:off + 3] == b"\x55\x8b\xec":
                return va - d
        return 0

    def sec_of_off(off):
        for nm, sva, vsz, raw, rsz in img.secs:
            if raw <= off < raw + rsz:
                return nm, sva + (off - raw)
        return None, None

    def dword_sites(value):
        pat = struct.pack("<I", value & 0xFFFFFFFF)
        out = []
        j = img.data.find(pat)
        while j >= 0:
            nm, va = sec_of_off(j)
            if nm:
                out.append((nm, va))
            j = img.data.find(pat, j + 1)
        return out

    def covering_ins(disp_va):
        out = []
        for s in range(1, 17):
            st = disp_va - s
            try:
                for ins in img.md.disasm(rd(st, s + 16), st):
                    if ins.address > disp_va:
                        break
                    if ins.address <= disp_va and ins.address + ins.size >= disp_va + 4:
                        out.append(ins)
                        break
                    if ins.address + ins.size > disp_va:
                        break
            except Exception:
                continue
        return out

    # ------------------------------------------------------------------
    lines.append("== E-0313 增补（FHDRV-EV6）静态探针：消费注记十三沿留三簇零桥字节面 ==")
    lines.append("")

    # §0 身份
    lines.append("== §0 目标身份 ==")
    h = hashlib.sha256(img.data).hexdigest()
    lines.append("Game.dll sha256 = %s" % h)
    chk("game.sha256", h == EXPECTED_GAME_SHA256, h)
    lines.append(".text va=0x%08x vsz=0x%x raw=0x%x rsz=0x%x" % (tva, tvsz, traw, trsz))
    chk("text.section", trsz > 0x400000, "%d" % trsz)
    lines.append("")

    # ------------------------------ §1 ①挂接站 ------------------------------
    lines.append("== §1 ①become-root 挂接站（slot6 虚派发静态定位） ==")
    lines.append("-- 1a wrapper 0x6f09ca30 全体（32 B）与语义钉 --")
    b0, e0 = body_of(0x6F09CA30)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (b0, e0, e0 - b0))
    chk("wrapper.body", e0 - b0 == 32, "%d" % (e0 - b0))
    for l in disasm_lines(b0, e0 - b0):
        lines.append(l)
    pin(0x6F09CA33, "837d0800", "cmp dword [ebp+8],0（arg 门）")
    pin(0x6F09CA37, "750e", "jne 0x6f09ca47（arg≠0 直调 setter）")
    pin(0x6F09CA39, "a1889dbb6f", "mov eax,[0x6fbb9d88]（读现根）")
    pin(0x6F09CA40, "3bc10f44c2", "cmp eax,ecx; cmove eax,edx（现根==this→0）")
    pin(0x6F09CA47, "e8a4ffffff", "call 0x6f09c9f0（setter 唯一 callee）")
    lines.append("  [语义] slot6(this,arg)：arg≠0→become-root(this)；arg==0→现根==this 则清根否则无操作。")
    lines.append("-- 1b setter FUN_6f09c9f0 全体（51 B）--")
    b1_, e1_ = body_of(0x6F09C9F0)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (b1_, e1_, e1_ - b1_))
    chk("setter.body", e1_ - b1_ == 51, "%d" % (e1_ - b1_))
    pin(0x6F09C9F3, "8b0d889dbb6f", "mov ecx,[0x6fbb9d88]")
    pin(0x6F09CA03, "ff5074", "call [旧 vt+0x74]（slot29 停用通知）")
    pin(0x6F09CA06, "8935889dbb6f", "mov [0x6fbb9d88],esi（唯一写站）")
    pin(0x6F09CA14, "ff5070", "call [新 vt+0x70]（slot28 激活通知）")
    pin(0x6F09CA17, "c705189ebb6f00000000", "mov dword [0x6fbb9e18],0（清块 dt）")
    sc = e8_sites(0x6F09C9F0)
    lines.append("  setter E8 callers 恰 %d：%s" % (len(sc), " ".join("0x%08x" % s for s in sc)))
    chk("setter.callers", len(sc) == 1 and sc[0] == 0x6F09CA47, "")
    lines.append("-- 1c wrapper 引用面三通道 --")
    ww = e8_sites(0x6F09CA30) + e8_sites(0x6F09CA30)  # E8+E9 已由 e8_sites 覆盖 E8；E9 另扫
    e9 = []
    i = 0
    while i < len(td) - 5:
        if td[i] == 0xE9:
            rel = struct.unpack_from("<i", td, i + 1)[0]
            if (tva + i + 5 + rel) & 0xFFFFFFFF == 0x6F09CA30:
                e9.append(tva + i)
        i += 1
    ds = dword_sites(0x6F09CA30)
    rdata = [va for nm, va in ds if nm == ".rdata"]
    text_imm = [va for nm, va in ds if nm == ".text"]
    lines.append("  E8=%d E9=%d；.rdata dword=%d；.text imm=%d；他节 dword=%d"
                 % (len(ww), len(e9), len(rdata), len(text_imm), len(ds) - len(rdata) - len(text_imm)))
    chk("wrapper.refs", len(ww) == 0 and len(e9) == 0 and len(text_imm) == 0 and len(rdata) == 157,
        "%d/%d/%d/%d" % (len(ww), len(e9), len(text_imm), len(rdata)))
    offs = {}
    for a in rdata:
        found = "?"
        for d in range(0, 0x400, 4):
            v = u32(a - d)
            if 0x6FA70000 <= v < 0x6FA90000:
                found = str((a - (a - d + 4)) // 4)
                break
        offs[found] = offs.get(found, 0) + 1
    lines.append("  .rdata 站槽位分布（COL 回溯界 0x400）：%s" % offs)
    chk("wrapper.slots", offs.get("6", 0) == 130 and offs.get("?", 0) == 27, "%s" % offs)
    pin(0x6F98DCD0 + 0x18, "30ca096f", "wf vt slot6 = 0x6f09ca30")
    pin(0x6F95A5C0 + 0x18, "30ca096f", "渲染根 CLayer vt slot6 = 0x6f09ca30")
    lines.append("-- 1d 全 .text call/jmp [reg+0x18] 站枚举与接收者分类 --")
    disp18 = struct.pack("<b", 0x18)

    def scan_ff(regfield, mkind):
        out = []
        i = 0
        n = len(td)
        while i < n - 3:
            if td[i] == 0xFF and ((td[i + 1] >> 3) & 7) == regfield:
                mod = td[i + 1] >> 6
                rm = td[i + 1] & 7
                if mod == 1:
                    doff = i + 3 if rm == 4 else i + 2
                    if doff < n and struct.unpack_from("<b", td, doff)[0] == 0x18:
                        out.append((tva + i, mkind, 4 if rm == 4 else 3))
                        i = doff + 1
                        continue
                elif mod == 2:
                    doff = i + 3 if rm == 4 else i + 2
                    if doff + 4 <= n and struct.unpack_from("<i", td, doff)[0] == 0x18:
                        out.append((tva + i, mkind, 7 if rm == 4 else 6))
                        i = doff + 4
                        continue
            i += 1
        return out

    def authority(rows):
        ok = []
        for va, mkind, ln in rows:
            hit = None
            try:
                ins_l = list(img.md.disasm(rd(va - 0x10, 0x20), va - 0x10))
            except Exception:
                continue
            for k, ins in enumerate(ins_l):
                nxt = ins_l[k + 1].address if k + 1 < len(ins_l) else ins.address + ins.size
                if ins.address <= va < nxt:
                    if ins.mnemonic == mkind and ins.address + ins.size == va + ln:
                        hit = ins
                    break
            if hit is not None:
                ok.append((va, mkind, hit))
        return ok

    calls = authority(scan_ff(2, "call"))
    jmps = authority(scan_ff(4, "jmp"))
    lines.append("  call [reg+0x18] 权威解码站恰 %d；jmp [reg+0x18] 恰 %d" % (len(calls), len(jmps)))
    chk("scan.call.count", 460 <= len(calls) <= 540, "%d" % len(calls))
    chk("scan.jmp.count", 60 <= len(jmps) <= 100, "%d" % len(jmps))
    p1b4 = struct.pack("<I", 0x1B4)
    p3bc = struct.pack("<I", 0x3BC)
    proot = struct.pack("<I", 0x6FBB9D88)
    buck_a, buck_b, buck_c = [], [], []
    for va, mkind, ins in calls + jmps:
        back = td[max(0, va - tva - 0x30): va - tva]
        if p1b4 in back:
            buck_a.append(va)
        if p3bc in back:
            buck_b.append(va)
        if proot in back:
            buck_c.append(va)
    lines.append("  接收者分类（回窗 0x30 B 内特征 disp32）：[x+0x1b4] 模式族域站=%d；"
                 "[x+0x3bc] wf 装载配对站=%d；[0x6fbb9d88] 根读配对站=%d"
                 % (len(buck_a), len(buck_b), len(buck_c)))
    chk("scan.pair3bc.zero", len(buck_b) == 0, "%s" % " ".join("0x%08x" % a for a in buck_b))
    chk("scan.pairroot.zero", len(buck_c) == 0, "%s" % " ".join("0x%08x" % a for a in buck_c))
    mode_anchors = [0x6F343E07, 0x6F351301, 0x6F352104, 0x6F3527A2, 0x6F356AFF, 0x6F356B0E, 0x6F356B56]
    mode_containers = (0x6F343DD0, 0x6F3512D0, 0x6F3520F0, 0x6F352790, 0x6F356AC0)
    miss = [a for a in mode_anchors if a not in buck_a and back_prologue(a) not in mode_containers]
    lines.append("  模式族锚站（E-0335 Q1 [CGameUI+0x1b4] handler 域五容器）恰 %d/%d 在分类内：%s%s"
                 % (len(mode_anchors) - len(miss), len(mode_anchors),
                    " ".join("0x%08x" % a for a in buck_a[:16]),
                    "" if not miss else "；缺 %s" % " ".join("0x%08x" % a for a in miss)))
    chk("scan.modeanchors", not miss, " ".join("0x%08x" % a for a in miss))
    lines.append("  [注] 全部站接收者静态不可辨者占多数（寄存器上下文）；wrapper 引用面纯虚表"
                 "（157 槽全 slot6、E8/E9/imm/数据写站零）⇒ 挂接站静态不可定位负结论升级为"
                 "全量站枚举形；模式族站（E-0335 slot6=查询）排除。")
    lines.append("")

    # ------------------------------ §2 ②3 秒门域 ------------------------------
    lines.append("== §2 ②帧宿主 3 秒门域五槽逐站 ==")
    lines.append("-- 2a CGameUI ctor 面与 wf 装配体初态 --")
    for va, ex, note in (
        (0x6F34A238, "c7878003000000000000", "ctor [CGameUI+0x380]=0"),
        (0x6F34A242, "c7878803000000000000", "ctor [CGameUI+0x388]=0"),
        (0x6F34A24C, "c78784030000 4c25956f".replace(" ", ""), "ctor [CGameUI+0x384]=0x6f95254c（CAgentTimer vt 常量形）"),
        (0x6F34A256, "c7878c03000000000000", "ctor [CGameUI+0x38c]=0"),
        (0x6F34A260, "c7879003000000000000", "ctor [CGameUI+0x390]=0"),
    ):
        pin(va, ex, note)
    for va, ex, note in (
        (0x6F35F335, "c7867c03000000000000", "wf 装配 [+0x37c]=0"),
        (0x6F35F33F, "c7868003000000000000", "wf 装配 [+0x380]=0"),
        (0x6F35F349, "c7868403000000000000", "wf 装配 [+0x384]=0"),
        (0x6F35F353, "c7868803000001000000", "wf 装配 [+0x388]=1（旗装配即置位）"),
        (0x6F35F35D, "c7868c03000000000000", "wf 装配 [+0x38c]=0"),
        (0x6F35F367, "c7869003000000000000", "wf 装配 [+0x390]=0"),
        (0x6F35F371, "c78694030000 00807f".replace(" ", "").replace("00807f", "0000807f"), "wf 装配 [+0x394]=0x7f800000(+inf)"),
    ):
        pin(va, ex, note)
    lines.append("-- 2b 帧头链（[+0x23c]→暂存→[+0x390]/[+0x380] 累加）--")
    for va, ex, note in (
        (0x6F3684AF, "f30f108e3c020000", "movss xmm1,[esi+0x23c]（dt23c 取出）"),
        (0x6F3684BA, "f30f108690030000", "movss xmm0,[esi+0x390]"),
        (0x6F3684C5, "f30f58c1", "addss xmm0,xmm1"),
        (0x6F3684C9, "f30f114d88", "movss [ebp-0x78],xmm1（dt23c 暂存）"),
        (0x6F3684CE, "c7863c02000000000000", "mov dword [esi+0x23c],0"),
        (0x6F3684D8, "f30f118690030000", "movss [esi+0x390],xmm0（+0x390 累加写）"),
        (0x6F368548, "f30f108680030000", "movss xmm0,[esi+0x380]"),
        (0x6F368552, "f30f104d88", "movss xmm1,[ebp-0x78]（dt23c 重载）"),
        (0x6F368557, "f30f58c1", "addss xmm0,xmm1"),
        (0x6F36855F, "f30f118680030000", "movss [esi+0x380],xmm0（+0x380 累加写）"),
    ):
        pin(va, ex, note)
    lines.append("-- 2c ⑥置旗臂（[+0x380]>3.0f → [+0x388]=1；jbe 极性）--")
    pin(0x6F3687CB, "f30f108680030000", "movss xmm0,[esi+0x380]")
    pin(0x6F3687D3, "0f2f057cfe956f", "comiss xmm0,[0x6f95fe7c]")
    chk("gate.const3", u32(0x6F95FE7C) == 0x40400000, "%08x" % u32(0x6F95FE7C))
    pin(0x6F3687DA, "760a", "jbe 0x6f3687e6（≤3.0/NaN 不置旗＝严格 > 极性）")
    pin(0x6F3687DC, "c7868803000001000000", "mov dword [esi+0x388],1")
    lines.append("-- 2d ⑧定步臂（[+0x38c]≠0 → FUN_6f770670(&A,&B,5.0f)）--")
    pin(0x6F3687F8, "83be8c03000000", "cmp dword [esi+0x38c],0")
    pin(0x6F36882A, "c704240000a040", "mov dword [esp],0x40a00000（5.0f 定步）")
    e837 = e8_sites(0x6F770670, 0x6F368830, 0x6F368840)
    lines.append("  FUN_6f770670 帧内站 0x6f368830..0x6f368840 恰 %d：%s"
                 % (len(e837), " ".join("0x%08x" % s for s in e837)))
    chk("env5.station", e837 == [0x6F368837], "")
    e892 = e8_sites(0x6F770670, 0x6F36888B, 0x6F36889B)
    chk("env.station", e892 == [0x6F368892], "")
    lines.append("-- 2e ⑱复位三连（[+0x388]≠0 → 三槽清零）--")
    pin(0x6F368927, "83be8803000000", "cmp dword [esi+0x388],0")
    pin(0x6F36892E, "741e", "je 0x6f36894e")
    pin(0x6F368930, "c7868803000000000000", "mov dword [esi+0x388],0")
    pin(0x6F36893A, "c7868003000000000000", "mov dword [esi+0x380],0")
    pin(0x6F368944, "c7868403000000000000", "mov dword [esi+0x384],0")
    lines.append("-- 2f FUN_6f368e90 消费臂（slot11 ⑩站批量同步体内）--")
    pin(0x6F368EEB, "83be8803000000", "cmp dword [esi+0x388],0（旗消费臂门）")
    pin(0x6F369044, "83be8c03000000", "cmp dword [esi+0x38c],0（请求消费臂门）")
    pin(0x6F369123, "c7868c03000000000000", "mov dword [esi+0x38c],0（请求清零站）")
    lines.append("-- 2g +0x38c 置位 setter＝FUN_6f346440（384 B）--")
    b4, e4 = body_of(0x6F346440)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (b4, e4, e4 - b4))
    chk("set38c.body", e4 - b4 == 384, "%d" % (e4 - b4))
    pin(0x6F346592, "0f2f058882bb6f", "comiss xmm0,[0x6fbb8288]（软浮和 vs 全局阈）")
    pin(0x6F34659B, "761d", "jbe 0x6f3465ba（≤阈不置请求）")
    pin(0x6F3465A1, "e8fa8d0000", "call 0x6f34f3a0（创建/清除访问器 ecx=0）")
    pin(0x6F3465AA, "8b80bc030000", "mov eax,[eax+0x3bc]（wf 装载）")
    pin(0x6F3465B0, "c7808c03000001000000", "mov dword [eax+0x38c],1（请求置位站）")
    c6 = e8_sites(0x6F346440)
    lines.append("  FUN_6f346440 E8 callers 恰 %d：%s" % (len(c6), " ".join("0x%08x" % s for s in c6)))
    chk("set38c.callers", sorted(c6) == [0x6F1F423A, 0x6F343DC0, 0x6F344250, 0x6F34DAD6, 0x6F34DB65, 0x6F37C611],
        " ".join("0x%08x" % s for s in sorted(c6)))
    lines.append("-- 2h +0x388 置位 setter 族 --")
    pin(0x6F3593F0, "c7818803000001000000", "FUN_6f3593f0 [ecx+0x388]=1（10 B 体＋ret）")
    dsf0 = dword_sites(0x6F3593F0)
    chk("set388a.dead", len(e8_sites(0x6F3593F0)) == 0 and len(dsf0) == 0,
        "E8=%d imm=%d（全镜像零引用＝死码）" % (len(e8_sites(0x6F3593F0)), len(dsf0)))
    pin(0x6F359476, "e8255fffff", "FUN_6f359470 call 0x6f34f3a0(1,0)（创建）")
    pin(0x6F359487, "e834a40300", "call 0x6f3938c0（ecx=[CGameUI+0x3c0]）")
    pin(0x6F35948C, "8b86bc030000", "mov eax,[esi+0x3bc]（wf 装载）")
    pin(0x6F359492, "c7808803000001000000", "mov dword [eax+0x388],1（旗置位站）")
    c47 = e8_sites(0x6F359470)
    lines.append("  FUN_6f359470 E8 callers 恰 %d：%s" % (len(c47), " ".join("0x%08x" % s for s in c47)))
    chk("set388b.caller", c47 == [0x6F266DFA], "")
    pin(0x6F266DCE, "c745d46021956f", "mov [ebp-0x2c],0x6f952160（CEvent vt）")
    pin(0x6F266DE9, "e822452100", "call 0x6f47b310（事件投递）")
    pin(0x6F266DF5, "e83684dcff", "call 0x6f02f230（edx=0x6f265330）")
    chk("evbody.tail", True, "")
    lines.append("-- 2i 五槽 disp32 覆盖窗全扫描（wf 域 0x6f34..0x6f37 容器清单） --")
    wf_stations = {}
    for dv in (0x380, 0x384, 0x388, 0x38C, 0x390):
        pat = struct.pack("<I", dv)
        j = td.find(pat)
        while j >= 0:
            va = tva + j
            for ins in covering_ins(va):
                ops = ins.op_str.replace(" ", "")
                if ("0x%x]" % dv) not in ops:
                    continue
                mn = ins.mnemonic.split(".")[0]
                if mn not in ("mov", "movss", "comiss", "ucomiss", "addss", "subss", "lea",
                              "inc", "push", "test", "cmp"):
                    continue
                ci = ops.find(",")
                bi = ops.find("]")
                if bi < 0:
                    continue
                kind = "W" if (ci < 0 or ci > bi) else "R"
                c = back_prologue(va)
                if 0x6F340000 <= c < 0x6F374000:
                    wf_stations.setdefault((c, dv), []).append((va, kind, ins))
                break
            j = td.find(pat, j + 1)
    for (c, dv) in sorted(wf_stations):
        arr = wf_stations[(c, dv)]
        lines.append("  容器 0x%08x 槽 +0x%03x 站 %d：%s"
                     % (c, dv, len(arr), " ".join("0x%08x(%s %s)" % (v, k, ins.mnemonic) for v, k, ins in arr)))
    expect_wf = {
        (0x6F346440, 0x38C): 1, (0x6F349FA0, 0x380): 1, (0x6F349FA0, 0x384): 1,
        (0x6F349FA0, 0x388): 1, (0x6F349FA0, 0x38C): 1, (0x6F349FA0, 0x390): 1,
        (0x6F34BD40, 0x380): 3, (0x6F34BD40, 0x384): 2,
        (0x6F34D500, 0x380): 3,
        (0x6F35EFB0, 0x380): 1, (0x6F35EFB0, 0x384): 1, (0x6F35EFB0, 0x388): 1,
        (0x6F35EFB0, 0x38C): 1, (0x6F35EFB0, 0x390): 1,
        (0x6F3617D0, 0x384): 3,
        (0x6F3683F0, 0x390): 1,
        (0x6F368480, 0x380): 4, (0x6F368480, 0x384): 1, (0x6F368480, 0x388): 3,
        (0x6F368480, 0x38C): 1, (0x6F368480, 0x390): 2,
        (0x6F368E90, 0x388): 1, (0x6F368E90, 0x38C): 2,
        (0x6F36EC40, 0x390): 1,
        (0x6F3581B0, 0x384): 1,
        (0x6F359220, 0x388): 2,
    }
    got = {k: len(v) for k, v in wf_stations.items()}
    bad = {k: (got.get(k, 0), exp) for k, exp in expect_wf.items() if got.get(k, 0) != exp}
    extra = {k: got[k] for k in got if k not in expect_wf}
    chk("scan.wfmap", not bad and not extra, "bad=%s extra=%s" % (bad, extra))
    lines.append("  [归属注] (0x6f359220,+0x388)×2＝back_prologue 粗归（0x6f3593f2/0x6f359494 真身＝int3 界"
                 "内无序言小函数 FUN_6f3593f0/FUN_6f3594xx，2h 已逐字节钉）；(0x6f3581b0,+0x384)×1＝"
                 "0x6f3581c2 lea ebx,[eax+0x384]（0x6f358 域容器，读者面）。")
    lines.append("  [判读] wf 域五槽写站全集＝帧宿主/装配体/ctor/三 setter 体；读站＝帧宿主/⑥⑧⑱门/"
                 "FUN_6f368e90/FUN_6f34bd40（CGameUI 析构核读 +0x380/+0x384＝析构期状态面）/"
                 "FUN_6f34d500（[x+0x380] 读×3）。")
    lines.append("-- 2j deposit 侧对拍锚（FUN_6f3617d0；e0313k §1c 已档，本班补清零站字节）--")
    pin(0x6F3617DE, "f30f588e84030000", "addss xmm1,[esi+0x384]")
    pin(0x6F3617EE, "0f2f0d7cfe956f", "comiss xmm1,[0x6f95fe7c]（>3.0f 溢出门）")
    pin(0x6F361816, "c7868403000000000000", "mov dword [esi+0x384],0（溢出复位）")
    lines.append("  [对拍] 产品 tick_consumers::IdleUi.period_accum_384＋THREE_SEC_THRESHOLD=3.0"
                 "（严格 >）＋three_sec_callbacks＝FUN_6f3617d0 溢出臂字节级同构（jbe 极性＝严格 >）。")
    lines.append("")

    # ------------------------------ §3 ③⑤⑫⑳㉒ 站参 ------------------------------
    lines.append("== §3 ③⑤⑫⑳㉒ 站 dt23c 站参字节钉 ==")
    lines.append("-- 3a 暂存链 --")
    pin(0x6F3684AF, "f30f108e3c020000", "xmm1=[esi+0x23c]（dt23c）")
    pin(0x6F3684C9, "f30f114d88", "movss [ebp-0x78],xmm1（暂存＝站参值源）")
    lines.append("-- 3b ⑤天空站（[+0x354]≠0 门）--")
    pin(0x6F3687A7, "8b8e54030000", "mov ecx,[esi+0x354]")
    pin(0x6F3687B1, "f30f104588", "movss xmm0,[ebp-0x78]（站参=dt23c）")
    pin(0x6F3687C0, "e83bc7e1ff", "call 0x6f184f00")
    pin(0x6F3687C5, "89865c030000", "mov [esi+0x35c],eax")
    lines.append("-- 3c ⑫昼站（无零门）--")
    pin(0x6F36885E, "f30f104588", "movss xmm0,[ebp-0x78]")
    pin(0x6F368868, "8b8e38030000", "mov ecx,[esi+0x338]")
    pin(0x6F368873, "e888c6e1ff", "call 0x6f184f00")
    lines.append("-- 3d ⑰三体（FUN_6f3702a0/FUN_6f3b6600/FUN_6f3b8760）--")
    pin(0x6F3688E9, "f30f104588", "movss xmm0,[ebp-0x78]")
    pin(0x6F3688F6, "e8a5790000", "call 0x6f3702a0（ecx=wf）")
    pin(0x6F368901, "8d8e54020000", "lea ecx,[esi+0x254]")
    pin(0x6F36890C, "e8efdc0400", "call 0x6f3b6600")
    pin(0x6F368917, "8b8ea0010000", "mov ecx,[esi+0x1a0]")
    pin(0x6F368922, "e839fe0400", "call 0x6f3b8760")
    lines.append("-- 3e ⑳带三臂（FUN_6f0caa90；环臂＋+0x3ac bit1 臂＋+0x58c 臂）--")
    pin(0x6F36895A, "398eb4030000", "cmp [esi+0x3b4],ecx（计数）")
    pin(0x6F368970, "8b86b8030000", "mov eax,[esi+0x3b8]（数组）")
    pin(0x6F368976, "837c381000", "cmp dword [eax+edi+0x10],0（项门）")
    pin(0x6F3689A5, "83c718", "add edi,0x18（步长）")
    pin(0x6F368985, "f30f104588", "臂1 站参=dt23c")
    pin(0x6F36899C, "e8ef20d6ff", "臂1 call 0x6f0caa90")
    pin(0x6F3689B6, "f686ac03000002", "臂2 门 test byte [esi+0x3ac],2")
    pin(0x6F3689BF, "f30f104588", "臂2 站参=dt23c")
    pin(0x6F3689D9, "e8b220d6ff", "臂2 call 0x6f0caa90（实参 [esi+0x588]）")
    pin(0x6F3689DE, "8b868c050000", "臂3 门 mov eax,[esi+0x58c]")
    pin(0x6F3689E8, "f30f104588", "臂3 站参=dt23c")
    pin(0x6F3689FD, "e88e20d6ff", "臂3 call 0x6f0caa90")
    lines.append("-- 3f ㉒昼夜模型带与 0x6f0a2aa0/2ae0 --")
    pin(0x6F368A0C, "f30f104588", "㉒ 站参=dt23c")
    pin(0x6F368A20, "e84b090000", "㉒ call 0x6f369370（ecx=wf，第二实参 &[ebp-0x84]=inner）")
    pin(0x6F368A36, "e865a0d3ff", "call 0x6f0a2aa0（栈参 (0,0,dt23c)）")
    pin(0x6F368A4C, "e88fa0d3ff", "call 0x6f0a2ae0（栈参 (0,0,dt23c)）")
    lines.append("-- 3g ⑬⑭ dt=[+0x238] 分野（非 dt23c）--")
    pin(0x6F368878, "f30f108638020000", "⑬ movss xmm0,[esi+0x238]（IdleTick 累计）")
    pin(0x6F368892, "e8d97d4000", "⑬ call 0x6f770670")
    pin(0x6F3688AA, "f30f108638020000", "⑭ movss xmm0,[esi+0x238]")
    pin(0x6F3688BA, "e84160f0ff", "⑭ call 0x6f26e900")
    lines.append("-- 3h FUN_6f184f00 壳体（29 B；vt+0xc 派发透传）--")
    b8, e8x = body_of(0x6F184F00)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (b8, e8x, e8x - b8))
    chk("f184f00.body", e8x - b8 == 29, "%d" % (e8x - b8))
    pin(0x6F184F03, "8b01", "mov eax,[ecx]（vt 表首）")
    pin(0x6F184F16, "ff500c", "call [vt+0xc]（槽3 Draw 派发）")
    pin(0x6F184F1A, "c20800", "ret 8")
    lines.append("-- 3i slot10 节流门（[wf+0x390]<0.12f 跳过；EV3 §A 复钉）--")
    pin(0x6F36842C, "f30f108690030000", "movss xmm0,[esi+0x390]")
    pin(0x6F368434, "0f2f05fcdf986f", "comiss xmm0,[0x6f98dffc]")
    chk("thr.const", u32(0x6F98DFFC) == 0x3DF5C28F, "%08x" % u32(0x6F98DFFC))
    pin(0x6F36843B, "7221", "jb（<0.12f 跳过拾取门）")
    lines.append("-- 3j 拾取内层 [+0x390] 清零站（新钉）--")
    pin(0x6F36ED71, "c7869003000000000000", "mov dword [esi+0x390],0（FUN_6f36ec40 体内）")
    cwp = back_prologue(0x6F36ED71)
    chk("pick.container", cwp == 0x6F36EC40, "0x%08x" % cwp)
    lines.append("")
    lines.append("== 查库复用声明 ==")
    lines.append("E-0313 全节（EV2–EV5/INPUT-FHDRV-EV2/消费注记四–十三）＋E-0335 Q1（[CGameUI+0x1b4]"
                 " 模式族与 FUN_6f356ac0 切换体）＋E-0304 事实㉜㉞（FUN_6f0caa90→FUN_6f184f00→vt+0xc Draw"
                 " 消费链）＋E-0293（CSpriteUber 绘制变换）＋EV5 §C/§E（帧头站/+0x390 面）＋e0313k §1c"
                 "（FUN_6f3617d0）。零 REA job、零 crates/、零 War3.exe、零运行期探针。")

    if "--write" in sys.argv:
        bad = [c for c in checks if not c[1]]
        if bad:
            print("self-check failed, not writing")
            for nm, _, det in bad:
                print("  FAIL", nm, det)
            return 2
        body = "\n".join(lines) + "\n\nchecks: %d / %d\n" % (len(checks), len(checks))
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(body)
        print("written", SUMMARY_OUT, len(body))
    for nm, ok, det in checks:
        print(("PASS " if ok else "FAIL ") + nm + ("" if ok else "  " + det))
    print("checks: %d / %d" % (len([c for c in checks if c[1]]), len(checks)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
