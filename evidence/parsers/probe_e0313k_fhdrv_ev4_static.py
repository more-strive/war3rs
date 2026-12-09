#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313k_fhdrv_ev4_static.py — E-0313 增补（FHDRV-W2 沿留清账）静态取证探针（零桥 capstone 纯字节读）

消费注记九（FHDRV-W2，R185）未决①–⑥的零桥取证面：
  §0 目标身份：Game.dll sha256 与节表
  §1 ②[+0x23c] 写方定谳：帧头读/清站复钉＋全 .text 写覆盖扫描（4B/8B/16B/2B/1B 形）
     ＋写方站窗口与容器归属＋值源窗
  §2 ③FUN_6f0a27a0 全体：体界、全 disasm、E8 callees/callers、.rdata vt 槽站、
     [+0x13c] 站复钉、0x6f094a00/0x6f094be0 邻域容器身份
  §3 ④0.8/0.6 异除数几何：[0x6f97b498/9c] 字节与节、imm32 全镜像普查、
     FUN_6f78a2d0 全体＋callers、帧数据矩形 A/B 绝对写方、渲染设备单例 vt+0x48
  §4 ⑤槽 46/47/48 callee 体：48/30 空桩复钉、46/47 bit3-置位支窗口全录、
     [0x6f95a590] 常数、e94a 取值链行机械锚
  §5 ⑥FUN_6f0a2300 全体：体界、全 disasm、E8 callees、析构支（E8→6f361130/6f3602f0
     ＋call [reg+4] 站）、帧宿主施加体调用窗（ecx 装载/返回值处理）
  §6 ①根派发站归属：FUN_6f09be30 imm 引用站与 FUN_6f09a430 注册窗、wf vt 槽 16..31
     （slot6 包装/slot28/29 通知槽）、become-root 挂接站有界扫描（CGameUI ctor/
     create 访问器/wf 装配体内 call [reg+0x18]）、HLAYER ctx 0x6fbb9e20 读者
用法：
  python -I evidence/parsers/probe_e0313k_fhdrv_ev4_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313k-fhdrv-ev4-static.txt（双跑同哈希）。
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313k-fhdrv-ev4-static.txt")

STORE_OPS = {0x89, 0x88, 0xC7, 0x11, 0x29, 0x7F, 0xD6}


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

    def decode_at_end(disp_addr_end):
        """disp32 结束地址回溯解码：返回全部恰在 disp 结束处收尾的指令（错位解码并存，
        语义过滤在调用方做）。"""
        endva = disp_addr_end
        out = []
        for s in range(1, 14):
            st = endva - s
            try:
                ins = None
                for ins in img.md.disasm(rd(st, s + 8), st):
                    if ins.address + ins.size >= endva:
                        break
                if ins is not None and ins.address + ins.size == endva:
                    out.append(ins)
            except Exception:
                continue
        return out

    def disp_write_scan(cands, note):
        """cands: {disp32: 说明}。扫 .text 内以该 disp32 结尾的写指令（mod=02/SIB/abs 形）。"""
        hits = []
        for dv, dnote in cands:
            pat = struct.pack("<I", dv)
            for va in find_all(pat):
                for ins in decode_at_end(va + 4):
                    ops = ins.op_str
                    if ins.mnemonic.split(".")[0] not in ("mov", "movss", "movups", "movdqu",
                                                          "movaps", "movq", "movdq2q", "movl", "movh"):
                        continue
                    if ("0x%x]" % dv) not in ops.replace(" ", ""):
                        continue
                    ci = ops.find(",")
                    bi = ops.find("]")
                    if bi < 0 or (0 <= ci < bi):
                        continue  # mem 操作数为源＝读，跳过
                    hits.append((va, dv, dnote, ins))
                    break
        return hits

    def vt_of_rdata(va):
        for d in range(0, 0x1000, 4):
            a = va - d
            off = img.va2off(a)
            if off is None:
                return None
            v = struct.unpack_from("<I", img.data, off)[0]
            if 0x6FA70000 <= v < 0x6FA90000:
                vt_base = a + 4
                col = v
                tdp = u32(col + 0xC)
                nm2 = ""
                if tdp:
                    off2 = img.va2off(tdp + 0x10)
                    if off2 is not None:
                        nm2 = img.data[off2:off2 + 96].split(b"\x00")[0].decode("ascii", "replace")
                return vt_base, (va - vt_base) // 4, col, nm2
        return None

    def container_of(va):
        c = back_prologue(va)
        if c:
            return c
        return 0

    def true_insn_from_container(container, disp_va):
        """容器头线性解码，取覆盖 [disp_va, disp_va+4) 的权威指令（错位解码裁决）。"""
        if not container:
            return "?(no-container)"
        cb, ce = body_of(container)
        limit = min(ce, disp_va + 0x10)
        if disp_va >= limit:
            return "?(outside-body)"
        for ins in img.md.disasm(rd(cb, limit - cb), cb):
            if ins.address + ins.size > disp_va + 4:
                break
            if ins.address <= disp_va and ins.address + ins.size >= disp_va + 4:
                return "%s %s" % (ins.mnemonic, ins.op_str)
        return "?(no-cover)"

    # ------------------------------------------------------------------
    lines.append("== E-0313 增补（FHDRV-W2 沿留清账）静态探针：消费注记九未决①–⑥零桥字节面 ==")
    lines.append("")

    # §0 身份
    lines.append("== §0 目标身份 ==")
    h = hashlib.sha256(img.data).hexdigest()
    lines.append("Game.dll sha256 = %s" % h)
    chk("game.sha256", h == EXPECTED_GAME_SHA256, h)
    lines.append(".text va=0x%08x vsz=0x%x raw=0x%x rsz=0x%x" % (tva, tvsz, traw, trsz))
    chk("text.section", trsz > 0x400000, "%d" % trsz)
    lines.append("")

    # §1 ②[+0x23c] 写方
    lines.append("== §1 ②[+0x23c] 写方定谳 ==")
    lines.append("-- 1a 帧头读/清站复钉（e0313d §2）--")
    b1 = rd(0x6F3684AF, 8).hex()
    b2 = rd(0x6F3684CE, 10).hex()
    lines.append("  [pin] 0x6f3684af = %s  # movss xmm1,[esi+0x23c] 取出" % b1)
    chk("dt23c.read", b1 == "f30f108e3c020000", b1)
    lines.append("  [pin] 0x6f3684ce = %s  # mov dword [esi+0x23c],0 清零" % b2)
    chk("dt23c.clear", b2 == "c7863c02000000000000", b2)
    lines.append("-- 1b 全 .text 写覆盖扫描（disp32 候选集；abs 形无意义＝wf 运行期指针）--")
    cands = {}
    for dv in (0x23C,):
        cands[dv] = "exact4"
    for dv in (0x22C, 0x230, 0x234, 0x238):
        cands[dv] = "cover8/16"
    for dv in (0x238, 0x239, 0x23A, 0x23B, 0x23D, 0x23E, 0x23F):
        cands[dv] = "sub4"
    whits = disp_write_scan(sorted(cands.items()), "dt23c")
    lines.append("  写覆盖站恰 %d（逐站容器权威线性解码；他类同偏移＝噪声面）："
                 % len(whits))
    wfdom = {}
    seen_pairs = set()
    for va, dv, dnote, ins in whits:
        c = container_of(va)
        tin = true_insn_from_container(c, va)
        key = (va, str(tin))
        if key in seen_pairs:
            continue
        seen_pairs.add(key)
        lines.append("    0x%08x  %s  容器 0x%08x" % (va, tin, c))
        if (0x6F090000 <= c < 0x6F0C0000) or (0x6F340000 <= c < 0x6F374000):
            wfdom.setdefault(c, []).append(va)
    chk("dt23c.writers.known", len(whits) >= 1, "%d" % len(whits))
    lines.append("  wf 域候选容器（[0x6f09..0x6f0c)∪[0x6f34..0x6f374)）：%s"
                 % " ".join("0x%08x" % c for c in sorted(wfdom)))
    chk("dt23c.writer.body", 0x6F3617D0 in wfdom, " ".join("0x%08x" % c for c in sorted(wfdom)))
    lines.append("-- 1c 真写方 FUN_6f3617d0 全体（累加存入体）--")
    W1 = 0x6F3617D0
    wb, we = body_of(W1)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (wb, we, we - wb))
    chk("writer.body", we - wb == 85, "%d" % (we - wb))
    for l in disasm_lines(wb, we - wb):
        lines.append(l)
    pin_ov = rd(0x6F3617EE, 7).hex()
    lines.append("  [pin] 0x6f3617ee = %s  # comiss xmm1,[0x6f95fe7c]（溢出门 3.0f）" % pin_ov)
    chk("writer.ovgate", pin_ov == "0f2f0d7cfe956f" and u32(0x6F95FE7C) == 0x40400000,
        pin_ov + "/" + "%08x" % u32(0x6F95FE7C))
    w1c = e8_sites(W1)
    lines.append("  E8 callers 恰 %d：%s" % (len(w1c), " ".join("0x%08x" % s for s in w1c)))
    chk("writer.callers", len(w1c) == 1 and w1c[0] == 0x6F34D3F8,
        " ".join("0x%08x" % s for s in w1c))
    lines.append("-- 1d handler 链全体（注册体→AsyncIdleTick handler→姊妹 IdleTick handler）--")
    for fn, fnote in ((0x6F34D3D0, "AsyncIdleTick 0x40090094 handler"),
                      (0x6F34D440, "IdleTick 0x40090093 handler"),
                      (0x6F34D430, "GameTick 0x40090092 handler"),
                      (0x6F361830, "姊妹累加体 [+0x238]+=dt"),
                      (0x6F36FFB0, "溢出臂")):
        b0, e0 = body_of(fn)
        lines.append("  0x%08x（%s）体界 [0x%08x, 0x%08x) 体长=%d B" % (fn, fnote, b0, e0, e0 - b0))
        for l in disasm_lines(b0, e0 - b0, cap=60):
            lines.append(l)
    chk("handler.idle", body_of(0x6F34D440)[1] - 0x6F34D440 == 62, "")
    chk("handler.async", body_of(0x6F34D3D0)[1] - 0x6F34D3D0 == 83, "")
    lines.append("  [win] 注册体窗 0x6f355190..0x6f355210：")
    for l in disasm_lines(0x6F355190, 0x80):
        lines.append(l)
    reg_c = e8_sites(0x6F34D3D0)
    lines.append("  FUN_6f34d3d0 E8 callers 恰 %d：%s" % (len(reg_c), " ".join("0x%08x" % s for s in reg_c)))
    chk("handler.nocall", len(reg_c) == 0, "%d" % len(reg_c))
    reg_imm = [va for va in find_all(struct.pack("<I", 0x6F34D3D0))
               if sec_of(va - tva + traw)[0] == ".text"]
    lines.append("  FUN_6f34d3d0 .text imm 引用恰 %d：%s" % (len(reg_imm), " ".join("0x%08x" % s for s in reg_imm)))
    chk("handler.reg", sorted(reg_imm) == [0x6F3551CF, 0x6F3551F7], " ".join("0x%08x" % s for s in reg_imm))
    lines.append("-- 1e 排除注记：0x6f352800 [esi+0x230..0x23c]＝指针槽惰建非 dt 槽--")
    for l in disasm_lines(0x6F35282E, 0x20):
        lines.append(l)
    lines.append("")

    lines.append("== §2 ③FUN_6f0a27a0 负分数消费者 ==")
    F = 0x6F0A27A0
    fb, fe = body_of(F)
    lines.append("体界 [0x%08x, 0x%08x) 体长=%d B；next_head=0x%08x" % (fb, fe, fe - fb, next_head(F)))
    for l in disasm_lines(fb, fe - fb, cap=300):
        lines.append(l)
    ecs = e8_sites(F)
    lines.append("E8 callers 恰 %d：%s" % (len(ecs), " ".join("0x%08x" % s for s in ecs)))
    for s in ecs:
        c = container_of(s)
        lines.append("    站 0x%08x 容器 heur 0x%08x" % (s, c))
    rdata = [va for va in find_all(struct.pack("<I", F)) if sec_of(va - tva + traw)[0] not in (".text",)]
    lines.append(".rdata/他节 dword 引用恰 %d：" % len(rdata))
    for va in rdata:
        vinfo = vt_of_rdata(va)
        lines.append("    0x%08x  → %s" % (va, vinfo))
    pin = rd(0x6F0A27DD, 8).hex()
    lines.append("[pin] 0x6f0a27dd = %s  # [+0x13c] 读站（EV3 §J）" % pin)
    chk("f13c.reader.pin", len(pin) == 16, pin)
    lines.append("-- 邻域容器 0x6f094a00/0x6f094be0 身份（bounds＋0x13c 站窗）--")
    for fn, st in ((0x6F094A00, 0x6F094A60), (0x6F094BE0, 0x6F094C23)):
        b0, b1_ = body_of(fn)
        lines.append("  0x%08x 体界 [0x%08x, 0x%08x) 体长=%d B；0x13c 站 0x%08x 窗："
                     % (fn, b0, b1_, b1_ - b0, st))
        for l in disasm_lines(st - 0x18, 0x28):
            lines.append(l)
    lines.append("-- 2b 真变换体 FUN_6f190000 全体（352 B；负分数栈参死参核验）--")
    F5 = 0x6F190000
    b5, e5 = body_of(F5)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (b5, e5, e5 - b5))
    chk("consumer.body", e5 - b5 == 352, "%d" % (e5 - b5))
    for l in disasm_lines(b5, e5 - b5, cap=160):
        lines.append(l)
    dead = 0
    for ins in img.md.disasm(rd(b5, e5 - b5), b5):
        if "ebp + 8]" in ins.op_str:
            dead += 1
    lines.append("  [dead-arg] 全体 [ebp+8]（负分数栈参）访问站恰 %d＝读入即弃" % dead)
    chk("consumer.deadarg", dead == 0, "%d" % dead)
    lines.append("  [pin] 0x6f950d88 = %08x（0.5f 中点系数）；0x6f95ac20 = %s（恒等行）；"
                 "±500.0f = 43fa0000/c3fa0000 imm 站 0x6f190096/0x6f19009e"
                 % (u32(0x6F950D88), rd(0x6F95AC20, 16).hex()))
    chk("consumer.midk", u32(0x6F950D88) == 0x3F000000, "%08x" % u32(0x6F950D88))
    lines.append("-- 2c 施加+消费组合壳 FUN_6f0a83c0 窗（施加体第二 caller）--")
    for l in disasm_lines(0x6F0A83C0, 0x50):
        lines.append(l)
    c83 = e8_sites(0x6F0A83C0)
    lines.append("  FUN_6f0a83c0 E8 callers 恰 %d：%s" % (len(c83), " ".join("0x%08x" % s for s in c83)))
    lines.append("  0x6f0a83f1 后窗（消费体调后支）：")
    for l in disasm_lines(0x6F0A83F1, 0x30):
        lines.append(l)
    lines.append("-- 2d 邻域读者下游 call 目标（0x6f0bb1e0/0x6f0c2f90 头窗）--")
    for fn in (0x6F0BB1E0, 0x6F0C2F90):
        b7, e7 = body_of(fn)
        lines.append("  0x%08x 体界 [0x%08x, 0x%08x) 体长=%d B 头窗："
                     % (fn, b7, e7, e7 - b7))
        for l in disasm_lines(b7, min(e7 - b7, 0x40), cap=16):
            lines.append(l)
    lines.append("")

    # §3 ④0.8/0.6 异除数几何
    lines.append("== §3 ④0.8/0.6 异除数几何 ==")
    lines.append("-- 3a 常数存储钉（[0x6f97b498]=0.6f／[0x6f97b49c]=0.8f）--")
    for ca, cv, cnote in ((0x6F97B498, 0x3F19999A, "0.6f Y"), (0x6F97B49C, 0x3F4CCCCD, "0.8f X")):
        v = u32(ca)
        nm, off = sec_of(img.va2off(ca))
        lines.append("  [pin] 0x%08x = 0x%08x（%s）  节=%s  ±0x18 邻域=%s"
                     % (ca, v, cnote, nm, rd(ca - 0x18, 0x30).hex()))
        chk("div.const.%08x" % ca, v == cv, "%08x" % v)
    lines.append("-- 3b imm32 全镜像普查 --")
    for cv, cnote in ((0x3F4CCCCD, "0.8f"), (0x3F19999A, "0.6f")):
        pat = struct.pack("<I", cv)
        hits_all = []
        j = img.data.find(pat)
        while j >= 0:
            nm, va = sec_of(j)
            if nm:
                hits_all.append((nm, va))
            j = img.data.find(pat, j + 1)
        txt = [va for nm, va in hits_all if nm == ".text"]
        lines.append("  0x%08x（%s）全镜像恰 %d 站（.text %d＋他节 %d）"
                     % (cv, cnote, len(hits_all), len(txt), len(hits_all) - len(txt)))
        for va in txt:
            c = container_of(va)
            cands = decode_at_end(va + 4)
            if cands:
                for ins in cands[:2]:
                    lines.append("    .text 0x%08x  %s %s  [容器 0x%08x]" % (va, ins.mnemonic, ins.op_str, c))
            else:
                lines.append("    .text 0x%08x  前2B=%s [容器 0x%08x]" % (va, rd(va - 2, 2).hex(), c))
    lines.append("-- 3c FUN_6f78a2d0 os→UI 缩放核全体 --")
    F2 = 0x6F78A2D0
    f2b, f2e = body_of(F2)
    lines.append("体界 [0x%08x, 0x%08x) 体长=%d B" % (f2b, f2e, f2e - f2b))
    for l in disasm_lines(f2b, f2e - f2b, cap=120):
        lines.append(l)
    ecs2 = e8_sites(F2)
    lines.append("E8 callers 恰 %d：%s" % (len(ecs2), " ".join("0x%08x" % s for s in ecs2)))
    for s in ecs2:
        lines.append("  站 0x%08x（容器 heur 0x%08x）前窗：" % (s, container_of(s)))
        for l in disasm_lines(s - 0x30, 0x40):
            lines.append(l)
    lines.append("-- 3d 帧数据矩形 A/B/[0xa] 绝对写方（0x6fbb9dcc..9df4 写站）--")
    absc = [(0x6FBB9DCC, "dt[0]"), (0x6FBB9DD0, "fraction[1]"), (0x6FBB9DD4, "rectA0"),
            (0x6FBB9DD8, "rectA1"), (0x6FBB9DDC, "rectA2"), (0x6FBB9DE0, "rectA3"),
            (0x6FBB9DE4, "rectB0"), (0x6FBB9DE8, "rectB1"), (0x6FBB9DEC, "rectB2"),
            (0x6FBB9DF0, "rectB3"), (0x6FBB9DF4, "fd[0xa]")]
    ahits = disp_write_scan(absc, "framedata")
    lines.append("  写站恰 %d：" % len(ahits))
    for va, dv, dnote, ins in ahits:
        c = container_of(va)
        lines.append("    0x%08x  %-22s %s %s   [%s 容器 0x%08x]"
                     % (va, ins.bytes.hex(), ins.mnemonic, ins.op_str, dnote, c))
    chk("framedata.writers", len(ahits) >= 2, "%d" % len(ahits))
    lines.append("-- 3e 渲染设备单例 [0x6fbc5420] 与 vt+0x48 目标 --")
    dhits = disp_write_scan([(0x6FBC5420, "device")], "device")
    lines.append("  [0x6fbc5420] 写站恰 %d：" % len(dhits))
    for va, dv, dnote, ins in dhits:
        c = container_of(va)
        lines.append("    0x%08x  %-22s %s %s   容器 heur 0x%08x" % (va, ins.bytes.hex(), ins.mnemonic, ins.op_str, c))
        for l in disasm_lines(va - 0x20, 0x30):
            lines.append(l)
    dev_ctor = container_of(dhits[0][0]) if dhits else 0
    if dev_ctor:
        cb, ce = body_of(dev_ctor)
        lines.append("  设备 ctor 容器 0x%08x 体界 [0x%08x, 0x%08x)" % (dev_ctor, cb, ce))
        for l in disasm_lines(cb, min(ce - cb, 0x180)):
            lines.append(l)
        vtset = []
        for ins in img.md.disasm(rd(cb, min(ce - cb, 0x300)), cb):
            if ins.mnemonic == "mov" and ins.op_str.startswith("dword ptr [e") and ", 0x6f" in ins.op_str:
                vtset.append((ins.address, ins.op_str))
        lines.append("  ctor 内对象 vt 写站（mov dword [reg],0x6f..）：%s" % vtset)
        if vtset:
            vtva = int(vtset[0][1].split(", 0x")[1].split(",")[0], 16)
            t48 = u32(vtva + 0x48)
            lines.append("  对象 vt=0x%08x → slot18 (+0x48)=0x%08x" % (vtva, t48))
            chk("device.vt48", t48 > 0x6F000000, "%08x" % t48)
            tb, te = body_of(t48)
            lines.append("  slot18 目标体界 [0x%08x, 0x%08x) 头窗：" % (tb, te))
            for l in disasm_lines(tb, min(te - tb, 0xC0), cap=60):
                lines.append(l)
    lines.append("")

    # §4 ⑤槽 46/47/48 callee 体
    lines.append("== §4 ⑤槽 46/47/48 callee 体 ==")
    lines.append("-- 4a 空桩复钉 --")
    s48 = rd(0x6F09B940, 5).hex()
    s30 = rd(0x6F09BAB0, 2).hex()
    lines.append("  [pin] slot48 0x6f09b940 = %s  # xor eax,eax; ret 4" % s48)
    chk("slot48.stub", s48 == "33c0c20400", s48)
    lines.append("  [pin] slot30 0x6f09bab0 = %s  # ret" % s30)
    chk("slot30.stub", s30 == "c3cc", s30)
    b48, e48 = body_of(0x6F0A3D00)
    lines.append("  CScrollFrame slot48 0x6f0a3d00 体界 [0x%08x, 0x%08x) 体长=%d B" % (b48, e48, e48 - b48))
    chk("slot48.scroll", e48 - b48 == 32, "%d" % (e48 - b48))
    lines.append("-- 4b slot46 FUN_6f0a20f0 体界＋bit3-置位尾支全录 --")
    b46, e46 = body_of(0x6F0A20F0)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (b46, e46, e46 - b46))
    chk("slot46.body", e46 - b46 == 374, "%d" % (e46 - b46))
    for l in disasm_lines(0x6F0A2194, 0x6F0A2268 - 0x6F0A2194):
        lines.append(l)
    lines.append("-- 4c slot47 FUN_6f0a1f80 体界＋bit3-置位支全录 --")
    b47, e47 = body_of(0x6F0A1F80)
    lines.append("  体界 [0x%08x, 0x%08x) 体长=%d B" % (b47, e47, e47 - b47))
    chk("slot47.body", e47 - b47 == 192, "%d" % (e47 - b47))
    for l in disasm_lines(0x6F0A1F92, 0x6F0A1FFE - 0x6F0A1F92):
        lines.append(l)
    lines.append("-- 4d 尺寸转换常数 [0x6f95a590]（xorps 掩码）--")
    lines.append("  [pin] 0x6f95a590 = %s  节=%s" % (rd(0x6F95A590, 16).hex(), sec_of(img.va2off(0x6F95A590))[0]))
    lines.append("-- 4e e94a 取值链行机械锚 --")
    e94a = json.load(open(os.path.join(ROOT, "evidence", "raw", "out-20261111025442-e94a-event-up1m.json"),
                          encoding="utf-8"))
    pc = e94a["results"][0]["result"]["structuredContent"]["normalized_result"]["items"][7]["pseudocode"]
    pl = pc.split("\n")
    chk("e94a.slot46", any("0xb8))(&local_58,param_1)" in l for l in pl), "")
    chk("e94a.slot47", any("0xbc))(&local_48,&local_58,param_1)" in l for l in pl), "")
    chk("e94a.flip", any("in_ECX[3] >> 3 & 1" in l for l in pl), "")
    chk("e94a.dispatch", any("(*in_ECX + 0x2c))(*param_1,param_1[1],param_1 + 6)" in l.replace(" ", "")
                             or "(*param_1,param_1[1],param_1 + 6)" in l for l in pl), "")
    lines.append("  e94a items[7] 伪码 %d 行；行 45/46/47/109 取值链/翻转源/派发锚存在性=套件钉" % len(pl))
    lines.append("")

    # §5 ⑥FUN_6f0a2300 全体与析构支
    lines.append("== §5 ⑥FUN_6f0a2300 施加体全体（析构支触发场景） ==")
    F3 = 0x6F0A2300
    b3, e3 = body_of(F3)
    lines.append("体界 [0x%08x, 0x%08x) 体长=%d B；next_head=0x%08x" % (b3, e3, e3 - b3, next_head(F3)))
    for l in disasm_lines(b3, e3 - b3, cap=260):
        lines.append(l)
    ec3 = e8_sites(F3)
    lines.append("E8 callers 恰 %d：%s" % (len(ec3), " ".join("0x%08x" % s for s in ec3)))
    callees3 = []
    for ins in img.md.disasm(rd(b3, e3 - b3), b3):
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            callees3.append((ins.address, int(ins.op_str, 16)))
    lines.append("E8 callees：%s" % " ".join("0x%08x->0x%08x" % (a, t) for a, t in callees3))
    dtor_calls = [(a, t) for a, t in callees3 if t in (0x6F361130, 0x6F3602F0)]
    vt1_calls = []
    for ins in img.md.disasm(rd(b3, e3 - b3), b3):
        if ins.mnemonic == "call" and ins.op_str.endswith("+ 4]") and "dword ptr" in ins.op_str:
            vt1_calls.append((ins.address, ins.bytes.hex(), ins.op_str))
    lines.append("体内析构通道 E8（→6f361130/6f3602f0）：%s"
                 % " ".join("0x%08x" % a for a, _ in dtor_calls))
    lines.append("体内 call dword [reg+4]（slot1 形）站：%s"
                 % " ".join("0x%08x(%s:%s)" % (a, h, o) for a, h, o in vt1_calls))
    lines.append("-- FUN_6f361130/FUN_6f3602f0 全镜像引用复钉 --")
    for fn, fnote in ((0x6F361130, "slot1 dtor 包装"), (0x6F3602F0, "析构核")):
        e = e8_sites(fn)
        imm = [va for va in find_all(struct.pack("<I", fn)) if sec_of(va - tva + traw)[0] == ".text"]
        lines.append("  0x%08x（%s）：E8 callers=%d %s；.text imm=%d %s"
                     % (fn, fnote, len(e), " ".join("0x%08x" % s for s in e), len(imm),
                        " ".join("0x%08x" % s for s in imm)))
    lines.append("-- 帧宿主施加体调用窗（0x6f368540..0x6f368590）--")
    for l in disasm_lines(0x6F368540, 0x50):
        lines.append(l)
    lines.append("-- 5b 析构通道五通道负结论（任务书「门内析构支」假设证否）--")
    pat3bc = struct.pack("<I", 0x3BC)
    rootpat = struct.pack("<I", 0x6FBB9D88)
    dtseg = rd(0x6F34BD40, 0x6F34C264 - 0x6F34BD40)
    dcnt = dtseg.count(pat3bc)
    lines.append("  A) CGameUI 析构核 FUN_6f34bd40 字节域 [0x6f34bd40,0x6f34c264) 内 0x3bc disp 站恰 %d" % dcnt)
    chk("dtor.no3bc", dcnt == 0, "%d" % dcnt)
    cbc0 = e8_sites(0x6F34CBC0)
    cbc0imm = [va for va in find_all(struct.pack("<I", 0x6F34CBC0))
               if sec_of(va - tva + traw)[0] == ".text"]
    lines.append("  B) CGameUI slot1 dtor 0x6f34cbc0：E8 callers=%d；.text imm=%d"
                 % (len(cbc0), len(cbc0imm)))
    chk("dtor.cbc0.zero", len(cbc0) == 0 and len(cbc0imm) == 0, "")
    r4n = 0
    k = 0
    while k < len(td) - 3:
        if td[k] == 0xFF and 0x50 <= td[k + 1] <= 0x57 and td[k + 2] == 0x04:
            r4n += 1
        k += 1
    paired = []
    k = 0
    while k < len(td) - 3:
        if td[k] == 0xFF and 0x50 <= td[k + 1] <= 0x57 and td[k + 2] == 0x04:
            back = td[max(0, k - 0x40):k]
            if pat3bc in back or rootpat in back:
                paired.append(tva + k)
        k += 1
    lines.append("  C) 全 .text call [reg+4] 站恰 %d；回窗 0x40B 内含 wf 装载/[0x6fbb9d88] 读的站恰 %d"
                 % (r4n, len(paired)))
    chk("dtor.paircount", r4n == 2477 and len(paired) == 1, "%d/%d" % (r4n, len(paired)))
    lines.append("  D) 唯一配对站 0x6f3c4162 误报证否窗（接收者=[esi+0x190] 非 wf；真触点=[wf+0x250]=0）：")
    for l in disasm_lines(0x6F3C411E, 0x50):
        lines.append(l)
    lines.append("  E) [wf+0x250]=0 写站 0x6f3c4131 字节钉：")
    lines.append("    %s" % rd(0x6F3C4131, 10).hex())
    lines.append("-- 5c CGameUI 析构链体界（0x6f34cbc0 包装／0x6f34bd40 析构核）--")
    for fn in (0x6F34CBC0, 0x6F34BD40):
        b8, e8x = body_of(fn)
        lines.append("  0x%08x 体界 [0x%08x, 0x%08x) 体长=%d B" % (fn, b8, e8x, e8x - b8))
    lines.append("-- 5d 帧宿主施加体调用窗（0x6f3684f8..0x6f368590；this=wf 双钉）--")
    for l in disasm_lines(0x6F3684F8, 0x6F368590 - 0x6F3684F8):
        lines.append(l)
    fh_head = rd(0x6F3684AD, 2).hex()
    lines.append("  [pin] 0x6f3684ad = %s  # mov esi,ecx（帧宿主 esi=wf）" % fh_head)
    chk("framehost.esi", fh_head == "8bf1", fh_head)
    athis = rd(0x6F368550, 2).hex()
    lines.append("  [pin] 0x6f368550 = %s  # mov ecx,esi（施加体 this=wf；EV5 §C「ecx=CGameUI」勘误候选落定）" % athis)
    chk("apply.this.wf", athis == "8bce", athis)
    lines.append("  [pin] 0x6f368548/55f = [wf+0x380]+=dt23c 内联累加（帧头段，EV4 §E ⑥站前半）")
    lines.append("")
    lines.append("== §6 ①上游根实例槽 9 派发站归属 ==")
    lines.append("-- 6a FUN_6f09be30 imm 引用站与注册窗 --")
    reg = rd(0x6F09A436, 4).hex()
    reg1 = rd(0x6F09A435, 1).hex()
    lines.append("  [pin] 0x6f09a435 = %s 0x6f09a436 = %s  # push 0x6f09be30（层回调注册，e0313i §5）"
                 % (reg1, reg))
    chk("layercb.ref", reg == "30be096f" and reg1 == "68", reg + "/" + reg1)
    for l in disasm_lines(0x6F09A400, 0x80):
        lines.append(l)
    b6, e6 = body_of(0x6F09A430)
    lines.append("  FUN_6f09a430（总装）体界 [0x%08x, 0x%08x) 体长=%d B" % (b6, e6, e6 - b6))
    ec6 = e8_sites(0x6F09A430)
    lines.append("  E8 callers 恰 %d：%s" % (len(ec6), " ".join("0x%08x" % s for s in ec6)))
    for s in ec6:
        c = container_of(s)
        lines.append("    站 0x%08x 容器 heur 0x%08x" % (s, c))
    lines.append("-- 6b wf vt 0x6f98dcd0 槽 16..31（slot6=包装/slot28/29 通知槽）--")
    for base, bnote in ((0x6F98DCD0, "wf/CGameUI 族"), (0x6F95A5C0, "渲染根 CLayer 族")):
        vals = [(base + 4 * i, u32(base + 4 * i)) for i in range(16, 32)]
        lines.append("  vt 0x%08x（%s）：" % (base, bnote))
        for a, v in vals:
            mark = ""
            if (a - base) // 4 in (6, 28, 29):
                mark = "  <== slot%d" % ((a - base) // 4)
            lines.append("    [slot +%02x] = 0x%08x%s" % (a - base, v, mark))
    lines.append("-- 6c become-root 挂接站有界扫描（wf vt slot6=0x6f09ca30 派发形）--")
    for fn, fnote in ((0x6F349FA0, "CGameUI ctor"), (0x6F34F3D0, "create 访问器"), (0x6F35EFB0, "wf 装配体")):
        fb2, fe2 = body_of(fn)
        lines.append("  0x%08x（%s）体界 [0x%08x, 0x%08x) 体长=%d B"
                     % (fn, fnote, fb2, fe2, fe2 - fb2))
        found = []
        for ins in img.md.disasm(rd(fb2, fe2 - fb2), fb2):
            if ins.mnemonic == "call" and "+ 0x18]" in ins.op_str.replace(" ", ""):
                found.append((ins.address, ins.bytes.hex(), ins.op_str))
        lines.append("    call [reg+0x18]（slot6 形）站恰 %d：%s"
                     % (len(found), " ".join("0x%08x" % a for a, _, _ in found)))
        for a, hh, oo in found:
            lines.append("      0x%08x %s %s 前窗：" % (a, hh, oo))
            for l in disasm_lines(a - 0x20, 0x28):
                lines.append(l)
    lines.append("-- 6d HLAYER ctx 0x6fbb9e20 读者（层系统运行面）--")
    ctx_hits = [va for va in find_all(struct.pack("<I", 0x6FBB9E20))
                if sec_of(va - tva + traw)[0] == ".text"]
    lines.append("  .text imm 引用恰 %d：%s" % (len(ctx_hits), " ".join("0x%08x" % s for s in ctx_hits)))
    chk("hlayer.ctx", len(ctx_hits) == 2, "%d" % len(ctx_hits))
    for va in ctx_hits:
        c = container_of(va)
        lines.append("    0x%08x 容器 heur 0x%08x 窗：" % (va, c))
        for l in disasm_lines(va - 0x20, 0x30):
            lines.append(l)
    lines.append("-- 6e become-root 挂接配对负结论（wf 装载站×call [reg+0x18] 全局配对）--")
    pat3bc = struct.pack("<I", 0x3BC)
    wloads = []
    j = td.find(pat3bc)
    while j >= 0:
        va = tva + j
        if (td[j - 1] & 0xC0) == 0x80 and td[j - 2] == 0x8B:
            wloads.append(va)
        elif (td[j - 2] & 0xC7) == 0x84 and td[j - 3] == 0x8B:
            wloads.append(va)
        j = td.find(pat3bc, j + 1)
    lines.append("  全 .text [reg+0x3bc] 装载/写站恰 %d" % len(wloads))
    m18 = 0
    mpair = []
    k = 0
    while k < len(td) - 3:
        if td[k] == 0xFF and 0x50 <= td[k + 1] <= 0x57 and td[k + 2] == 0x18:
            m18 += 1
            back = td[max(0, k - 0x40):k]
            if pat3bc in back:
                mpair.append(tva + k)
        k += 1
    lines.append("  全 .text call [reg+0x18]（slot6 形）站恰 %d；回窗 0x40B 内含 wf 装载的站恰 %d"
                 % (m18, len(mpair)))
    chk("mount.pair.zero", len(mpair) == 0, "%d" % len(mpair))
    lines.append("  [pin] wf vt slot28/29 = 0x%08x/0x%08x（渲染根 vt 同值＝通知槽共享）；"
                 "渲染根 vt slot6 = 0x%08x；wf vt slot6 = 0x%08x"
                 % (u32(0x6F98DCD0 + 0x70), u32(0x6F98DCD0 + 0x74),
                    u32(0x6F95A5C0 + 0x18), u32(0x6F98DCD0 + 0x18)))
    chk("vt.slot6.same", u32(0x6F95A5C0 + 0x18) == 0x6F09CA30 and u32(0x6F98DCD0 + 0x18) == 0x6F09CA30, "")
    chk("vt.slot2829", u32(0x6F98DCD0 + 0x70) == 0x6F09B7C0 and u32(0x6F98DCD0 + 0x74) == 0x6F09B890, "")
    lines.append("  [pin] CGameUI vt 0x6f98c3ec（ctor 站 0x6f349fe7）slot1 = 0x%08x；"
                 "ctor 次级 vt 0x6f98c4d4@+0xb4（站 0x6f349fed）" % u32(0x6F98C3EC + 4))
    chk("cg.ui.vt", u32(0x6F349FE7 + 2) == 0x6F98C3EC, rd(0x6F349FE7, 6).hex())
    lines.append("")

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
