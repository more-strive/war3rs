#!/usr/bin/env python3
# -*- coding: utf-8 -*-
r"""
probe_render_tail3_ev.py — RENDER-TAIL3-EV e0264 域 U-1 锚制数学轴名定谳 零桥探针。

面（render/worldrender 台账 w44 第 122 轮；消费 R121 沿留移交「第 120 轮沿留①＝U-1」）：
  U-1（e0264 消费注记十沿留①＝「钳制数学 rect[0..3] 与 FUN_6f0bd830 arg2/arg3 的 x/y 标签
  未解码……轴名归取证窗」）字节级定谳链：
  ① FUN_6f0bd830(this=ecx, slot=[ebp+8], v1=[ebp+0xc], v2=[ebp+0x10], inv=[ebp+0x14]) 全形
     37 条 ret 0x10：旧槽元素 [esi+slot*4+8] 非空→清理链（元素 vt+0xc 相对帧 getter→
     FUN_6f0bdd20 注销→FUN_6f0ca5b0 释放）→栈上双 float 槽 {[esp]=v1, [esp+4]=v2}→
     call FUN_6f0ca630→返回值（新节点）写回 [esi+slot*4+8]→inv!=0→FUN_6f0bd630(this,0) 失效。
  ② FUN_6f0ca630(v1=[ebp+8], v2=[ebp+0xc]) 全形 16 条 ret 8：池分配（ecx=0x6fbba124 池＋
     FUN_6f04d150 分配器＋eh 0x6fb7cc78）→非空→节点 {+0 vtable=0x6f95d45c(CFramePoint),
     +4=[ebp+8]=v1, +8=[ebp+0xc]=v2}→返回 eax。
  ③ 双 vtable 槽表：CFramePoint 0x6f95d45c（COL 0x6fa70310）＝{0x6f0ca550 析构, 0x6f0ca6c0,
     0x6f0ca7c0, 0x6f0ca610}；CFramePointRelative 0x6f95d470（COL 0x6fa7035c·E-0140 事实①
     在档互证）＝{0x6f0ca580, 0x6f0ca6d0(X求值·offsetX), 0x6f0ca7d0(Y求值·offsetY), 0x6f0ca620}。
  ④ CFramePoint 四体：槽1=0x6f0ca6c0 `fld [ecx+4]; ret 4`（X 求值位读 +4）；槽2=0x6f0ca7c0
     `fld [ecx+8]; ret 4`（Y 求值位读 +8）；槽3=0x6f0ca610 `xor eax,eax; ret`（相对帧 getter
     恒 0＝清锚点逻辑跳注销直释自洽）；槽0=0x6f0ca550 析构下转 0x6f95d448。
     槽位平行＝子类槽1=X(offsetX +0xc)/槽2=Y(offsetY +0x10)（E-0140 事实①）。
  ⑤ slot28 调用站 0x6f3abd7c 15B＝`8b ce`(mov ecx,esi) `f3 0f 11 5c 24 04`(movss [esp+4],xmm3)
     `f3 0f 11 04 24`(movss [esp],xmm0) `6a 01`(push 1=slot) `e8 rel32`(call 0x6f0bd830)
     ＝FUN_6f0bd830(1, xmm0→[ebp+0xc], xmm3→[ebp+0x10], 1)（R120 落码面② arg2=px/arg3=f10−0.004f
     参序承载对合）。
  ⑥ callers 谱＝E8 恰 9 站 {0x6f2ca60a, 0x6f2d3483, 0x6f2dd9b4, 0x6f2e4c84, 0x6f374f77
     (∈FUN_6f374e60 CPreselectUI 专有派发站·e0223 R97⑤), 0x6f378332, 0x6f378393
     (∈FUN_6f377fd0 CPreselectUI::Update 带·e0223 上游 Update 链), 0x6f3811ba, 0x6f3abd7c
     (slot28·增补八语境)}；全映像 dword 引用＝0（纯直呼·无 vtable 承载·负结论通道）。
  定谳：bd830 arg2→ca630 参1→节点+4→CFramePoint 槽1=X 求值位＝offsetX 轴（水平）；
       bd830 arg3→ca630 参2→节点+8→CFramePoint 槽2=Y 求值位＝offsetY 轴（垂直）。
       slot28＝FUN_6f0bd830(1/TOP, offsetX=px, offsetY=f10−0.004f, invalidate=1)。
       e0264 增补八「FUN_6f0bd830(1,y,x,1)」记法 y/x 标注反置＝勘误成立（真序 (1,x,y,1)）。
零桥：只读盘面 Game.dll 字节（capstone 反汇编＋原始字节钉）；不启动任何进程、不 attach、
零运行期探针、零视觉判读、零 REA job、零 crates 触碰。

运行：python -I evidence/parsers/probe_render_tail3_ev.py [--write|--check]
摘要：evidence/summaries/render-tail3-ev.txt（确定性双跑同哈希）。
反汇编全文：.local/render-tail3-ev/（留盘不入仓）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

DLL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join("evidence", "summaries", "render-tail3-ev.txt")
LOCAL_DUMP = os.path.join(".local", "render-tail3-ev")

PASS = []
FAILS = []


def check(name, cond, detail=""):
    if cond:
        PASS.append(name)
    else:
        FAILS.append("%s %s" % (name, detail))


def sections(data):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    tbl = e_lfanew + 24 + optsz
    out = []
    for i in range(nsec):
        s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        out.append((name, base + va, vsize, raw, rsize))
    return base, out


def va2off(secs, va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def disasm_func(data, secs, entry_va, maxbytes=512):
    """线性反汇编到 ret+cc/序言（先例 probe_e0250e_bodies.py 规则）。"""
    off = va2off(secs, entry_va)
    code = data[off:off + maxbytes]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    ins = []
    for i in md.disasm(code, entry_va):
        ins.append((i.address, i.size, i.mnemonic, i.op_str, code[i.address - entry_va:i.address - entry_va + i.size]))
        if i.mnemonic == "ret":
            k = i.address - entry_va + i.size
            nxt = code[k:k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def pin(ins, va, text, name):
    """站级钉：地址命中＋文本匹配＋字节非空。"""
    hit = [r for r in ins if r[0] == va]
    if not hit:
        check(name, False, "site 0x%08x not in body" % va)
        return None
    a, sz, mn, ops, bs = hit[0]
    got = ("%s %s" % (mn, ops)).strip()
    check(name, got == text, "got %r want %r" % (got, text))
    return hit[0]


def main():
    data = open(DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("S0.dll_sha256", sha == DLL_SHA, sha)
    base, secs = sections(data)

    # ---------- Q1 FUN_6f0bd830 全形 ----------
    b1 = disasm_func(data, secs, 0x6F0BD830)
    check("Q1.bd830_count", len(b1) == 37, len(b1))
    check("Q1.bd830_ret", b1[-1][2] == "ret" and b1[-1][3] == "0x10", b1[-1][2:4])
    check("Q1.bd830_entry", b1[0][4] == b"\x55" and b1[1][4] == b"\x8b\xec",
          b1[0][4].hex() + b1[1][4].hex())
    pin(b1, 0x6F0BD834, "mov ebx, dword ptr [ebp + 8]", "Q1.0x6f0bd834_slot_ebp8")
    pin(b1, 0x6F0BD83B, "mov edi, dword ptr [esi + ebx*4 + 8]", "Q1.0x6f0bd83b_slot_load")
    pin(b1, 0x6F0BD847, "call dword ptr [eax + 0xc]", "Q1.0x6f0bd847_vt0xc_relgetter")
    pin(b1, 0x6F0BD851, "call 0x6f0bdd20", "Q1.0x6f0bd851_unregister")
    pin(b1, 0x6F0BD858, "call 0x6f0ca5b0", "Q1.0x6f0bd858_release_old")
    # 参序核心：v2=[ebp+0x10]→[esp+4]，v1=[ebp+0xc]→[esp]
    r1 = pin(b1, 0x6F0BD85D, "movss xmm0, dword ptr [ebp + 0x10]", "Q1.0x6f0bd85d_load_v2")
    r2 = pin(b1, 0x6F0BD865, "movss dword ptr [esp + 4], xmm0", "Q1.0x6f0bd865_v2_to_esp4")
    r3 = pin(b1, 0x6F0BD86B, "movss xmm0, dword ptr [ebp + 0xc]", "Q1.0x6f0bd86b_load_v1")
    r4 = pin(b1, 0x6F0BD870, "movss dword ptr [esp], xmm0", "Q1.0x6f0bd870_v1_to_esp0")
    r5 = pin(b1, 0x6F0BD875, "call 0x6f0ca630", "Q1.0x6f0bd875_call_ca630")
    pin(b1, 0x6F0BD87A, "cmp dword ptr [ebp + 0x14], 0", "Q1.0x6f0bd87a_inv")
    r6 = pin(b1, 0x6F0BD87E, "mov dword ptr [esi + ebx*4 + 8], eax", "Q1.0x6f0bd87e_store_new")
    pin(b1, 0x6F0BD888, "call 0x6f0bd630", "Q1.0x6f0bd888_invalidate")
    # 链路代数：v1 走 [esp]＝ca630 栈参1；v2 走 [esp+4]＝ca630 栈参2
    check("Q1.arg_order_chain", r1 and r2 and r3 and r4 and r5 and r6,
          "sites missing")

    # ---------- Q2 FUN_6f0ca630 全形 ----------
    b2 = disasm_func(data, secs, 0x6F0CA630)
    check("Q2.ca630_count", len(b2) == 16, len(b2))
    check("Q2.ca630_ret8", b2[-1][2] == "ret" and b2[-1][3] == "8", b2[-1][2:4])
    pin(b2, 0x6F0CA635, "push 0x6fb7cc78", "Q2.0x6f0ca635_eh")
    pin(b2, 0x6F0CA63C, "mov ecx, 0x6fbba124", "Q2.0x6f0ca63c_pool")
    pin(b2, 0x6F0CA641, "call 0x6f04d150", "Q2.0x6f0ca641_allocator")
    # 槽位写序核心：参1=[ebp+8]→+4；参2=[ebp+0xc]→+8
    pin(b2, 0x6F0CA64A, "movss xmm0, dword ptr [ebp + 8]", "Q2.0x6f0ca64a_load_p1")
    pin(b2, 0x6F0CA64F, "movss dword ptr [eax + 4], xmm0", "Q2.0x6f0ca64f_p1_to_plus4")
    pin(b2, 0x6F0CA654, "movss xmm0, dword ptr [ebp + 0xc]", "Q2.0x6f0ca654_load_p2")
    pin(b2, 0x6F0CA659, "mov dword ptr [eax], 0x6f95d45c", "Q2.0x6f0ca659_vtable")
    pin(b2, 0x6F0CA65F, "movss dword ptr [eax + 8], xmm0", "Q2.0x6f0ca65f_p2_to_plus8")

    # ---------- Q3 双 vtable 槽表 ----------
    off = va2off(secs, 0x6F95D458)
    cf = struct.unpack_from("<6I", data, off)
    check("Q3.cfpoint_col", cf[0] == 0x6FA70310, hex(cf[0]))
    check("Q3.cfpoint_slots", cf[1:5] == (0x6F0CA550, 0x6F0CA6C0, 0x6F0CA7C0, 0x6F0CA610),
          tuple(hex(x) for x in cf[1:5]))
    check("Q3.cfrel_col", cf[5] == 0x6FA7035C, hex(cf[5]))
    off = va2off(secs, 0x6F95D470)
    cr = struct.unpack_from("<4I", data, off)
    check("Q3.cfrel_slots", cr == (0x6F0CA580, 0x6F0CA6D0, 0x6F0CA7D0, 0x6F0CA620),
          tuple(hex(x) for x in cr))

    # ---------- Q4 CFramePoint 四体 ----------
    b6c = disasm_func(data, secs, 0x6F0CA6C0)
    check("Q4.ca6c0_count", len(b6c) == 2, len(b6c))
    pin(b6c, 0x6F0CA6C0, "fld dword ptr [ecx + 4]", "Q4.ca6c0_read_plus4")
    check("Q4.ca6c0_ret", b6c[-1][2] == "ret" and b6c[-1][3] == "4", b6c[-1][2:4])
    b7c = disasm_func(data, secs, 0x6F0CA7C0)
    check("Q4.ca7c0_count", len(b7c) == 2, len(b7c))
    pin(b7c, 0x6F0CA7C0, "fld dword ptr [ecx + 8]", "Q4.ca7c0_read_plus8")
    check("Q4.ca7c0_ret", b7c[-1][2] == "ret" and b7c[-1][3] == "4", b7c[-1][2:4])
    b610 = disasm_func(data, secs, 0x6F0CA610)
    check("Q4.ca610_count", len(b610) == 2, len(b610))
    pin(b610, 0x6F0CA610, "xor eax, eax", "Q4.ca610_zero")
    check("Q4.ca610_ret", b610[-1][2] == "ret", b610[-1][2])
    b550 = disasm_func(data, secs, 0x6F0CA550)
    pin(b550, 0x6F0CA55A, "mov dword ptr [esi], 0x6f95d448", "Q4.ca550_dtor_downcast")
    pin(b550, 0x6F0CA553, "test byte ptr [ebp + 8], 1", "Q4.ca550_freeflag")

    # ---------- Q5 slot28 调用站 20B（0x6f3abd6d..0x6f3abd81·E8 本尊 0x6f3abd7c）----------
    off = va2off(secs, 0x6F3ABD6D)
    site = data[off:off + 20]
    check("Q5.slot28_site", site == bytes.fromhex("8bcef30f115c2404f30f1104246a01e8af1ad1ff"),
          site.hex())
    rel = struct.unpack_from("<i", data, va2off(secs, 0x6F3ABD7C) + 1)[0]
    check("Q5.slot28_target", 0x6F3ABD7C + 5 + rel == 0x6F0BD830, hex(0x6F3ABD7C + 5 + rel))

    # ---------- Q6 callers 谱 ----------
    want_sites = [0x6F2CA60A, 0x6F2D3483, 0x6F2DD9B4, 0x6F2E4C84, 0x6F374F77,
                  0x6F378332, 0x6F378393, 0x6F3811BA, 0x6F3ABD7C]
    hits = []
    for name, sva, vsize, raw, rsize in secs:
        if name != ".text":
            continue
        code = data[raw:raw + rsize]
        for i in range(len(code) - 5):
            b = code[i]
            if b == 0xE8 or b == 0xE9:
                rel = struct.unpack_from("<i", code, i + 1)[0]
                if sva + i + 5 + rel == 0x6F0BD830:
                    hits.append(sva + i)
    check("Q6.callers_9", sorted(hits) == sorted(want_sites),
          "got %s" % [hex(x) for x in sorted(hits)])
    needle = struct.pack("<I", 0x6F0BD830)
    nref = 0
    pos = 0
    while True:
        j = data.find(needle, pos)
        if j < 0:
            break
        nref += 1
        pos = j + 1
    check("Q6.dword_refs_zero", nref == 0, nref)

    # ---------- Q7 轴名联立（指令字节级槽位代数）----------
    # bd830: v1=[ebp+0xc]→[esp]（ca630 栈参1）；ca630: 栈参1=[ebp+8]→节点+4；
    # CFramePoint 槽1（X 求值位，与子类槽1=X/offsetX 槽位平行）=fld [ecx+4]→+4。
    # 指令字节钉：ca630 [eax+4]=f3 0f 11 40 04 / ca6c0 [ecx+4]=d9 41 04（disp8 同 +4）
    #            ca630 [eax+8]=f3 0f 11 48 08 / ca7c0 [ecx+8]=d9 49 08（disp8 同 +8）
    def insn_bytes(va):
        for a, sz, mn, ops, bs in b2 + b6c + b7c:
            if a == va:
                return bs
        return b""
    q7 = (r4 is not None
          and insn_bytes(0x6F0CA64F) == bytes.fromhex("f30f114004")
          and insn_bytes(0x6F0CA6C0) == bytes.fromhex("d94104"))
    check("Q7.axis_chain_modrm_x", q7, "x-axis disp8 chain mismatch: %s %s" % (
        insn_bytes(0x6F0CA64F).hex(), insn_bytes(0x6F0CA6C0).hex()))
    q7b = (insn_bytes(0x6F0CA65F) == bytes.fromhex("f30f114008")
           and insn_bytes(0x6F0CA7C0) == bytes.fromhex("d94108"))
    check("Q7.axis_chain_modrm_y", q7b, "y-axis disp8 chain mismatch: %s %s" % (
        insn_bytes(0x6F0CA65F).hex(), insn_bytes(0x6F0CA7C0).hex()))

    # ---------- 反汇编全文留盘 ----------
    os.makedirs(LOCAL_DUMP, exist_ok=True)
    for label, body, va in [("bd830", b1, 0x6F0BD830), ("ca630", b2, 0x6F0CA630),
                            ("ca6c0", b6c, 0x6F0CA6C0), ("ca7c0", b7c, 0x6F0CA7C0),
                            ("ca610", b610, 0x6F0CA610), ("ca550", b550, 0x6F0CA550)]:
        with open(os.path.join(LOCAL_DUMP, "disasm_%s.txt" % label), "w",
                  encoding="utf-8", newline="\n") as fh:
            fh.write("entry 0x%08x  count %d\n" % (va, len(body)))
            for a, sz, mn, ops, bs in body:
                fh.write("0x%08x: %s %s   ; %s\n" % (a, mn, ops, bs.hex()))

    # ---------- 摘要 ----------
    SUM = []
    SUM.append("RENDER-TAIL3-EV render/worldrender 台账 w44 第 122 轮（e0264 域 U-1 锚制数学轴名定谳）")
    SUM.append("零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 REA job 零 crates")
    SUM.append("Game.dll sha256 %s" % DLL_SHA)
    SUM.append("PASS %d / FAIL %d" % (len(PASS), len(FAILS)))
    SUM.append("")
    if FAILS:
        for f in FAILS:
            SUM.append("FAIL " + f)
    else:
        SUM.append("ALL CHECKS PASS")

    _digest_src = "\n".join(SUM) + "\n"
    _digest = hashlib.sha256(_digest_src.encode("utf-8")).hexdigest()
    SUM.append("")
    SUM.append("sha256(summary) = %s" % _digest)

    mode = "--check" if "--check" in sys.argv else ("--write" if "--write" in sys.argv else "")
    print("\n".join(SUM))
    if mode == "--write":
        os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(_digest_src)
        print("written:", SUMMARY)
    elif mode == "--check":
        with open(SUMMARY, "r", encoding="utf-8", newline="") as fh:
            prev = fh.read()
        same = hashlib.sha256(prev.encode("utf-8")).hexdigest() == _digest
        print("check same =", same)
        if not same:
            sys.exit(1)


if __name__ == "__main__":
    main()
