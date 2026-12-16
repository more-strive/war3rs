#!/usr/bin/env python3
# -*- coding: utf-8 -*-
r"""
probe_render_tail4b_ev.py — RENDER-TAIL4-EV 第二刀（R125）e0264 域 U-2/U-4/U-5/U-6 四件 零桥探针。

面（render/worldrender 台账 R125；消费 R124 沿留移交「R122 沿留③」之 U-2/U-4/U-5/U-6；
零桥 PE 直读＋capstone；零 REA job、零 crates、零 War3.exe 启动/attach、零运行期探针、
零视觉判读、零新 E-ID）：
  U-2（wf+0xb4 副对象 9 槽副表逐槽体与 CTextArea 实例 rect 写方）：
   - CWorldFrameWar3 +0xb4 MI 副基类名闭＝COL 0x6fa86c34 {sig=0, offset=0xb4, cdOffset=0,
     pTD=0x6fb8da98('.?AVCWorldFrameWar3@@'), CHD=0x6fa86bec{sig=0, attrs=1, n=6,
     pBCA=0x6fa86bfc}}；BCD 链 6 项＝{CWorldFrameWar3, CFrame, CLayer, CObserver, TRefCnt,
     CLayoutFrame(where=180=+0xb4)}——与 e0223 CFrame 次基 CLayoutFrame@+0xb4 同构对合；
     消费注记十「CTextArea」暂称＝正名 CLayoutFrame 次基（勘误候选·暂称销案）。
   - 副表 0x6f98ddb8 9 槽＝{0x6f0a1f00, 0x6f0bd240, 0x6f360b77(MI thunk: sub ecx,0xb4;
     jmp 0x6f361130), 0x6f0a2730, 0x6f0bce10, 0x6f0a26b0, 0x6f0bce40, 0x6f0bcdf0,
     0x6f0a1b70}；slot4 getter=[+0x54] 门→movdqu [+0x44] 16B 出参→返 1；slot6/7=
     fld [+0x60]·fmul [+0x58]/[+0x5c] 薄积；slot8=(主对象[-0xa8]>>3)&1 位读。
   - slot3＝[+0x54] 旗写方（两支站 0x6f0a274d mov [esi+0x54],eax／0x6f0a2752 mov dword
     [esi+0x54],1·主对象 bit6 门 test byte [esi-0xa8],0x40→FUN_6f0a1600 计算/置 1）；
   - rect [+0x44] 16B 写方＝FUN_6f0bd920（22 条 ret 4·旗站 0x6f0bd92d [+0x54]=1·
     movdqu 写站 0x6f0bd93e [+0x44]·[+0x64] 门→FUN_6f0bc8d0 脏传播）＝slot4 getter 配对；
     CLayoutFrame 子对象方法邻域 [0x44] 写站零（普查负结论通道）。
   - slot0＝rect 入参 16B 存全局带 {[0x6fb66358], [0x6fb66360]=0x40080064(2.1250238f),
     [0x6fb66368..77] rect}＋主对象 vt+0x10＋FUN_6f0bd310(107 条数学臂)；slot5＝
     |arg−[+0x60]|>eps([0x6f95a884]=2.3841858e-07) 门→FUN_6f0bd7e0＋子列表递归传播。
  U-4（[cargo+0x50] 数据字段号与 [Adro+0xf8]/[+0x100] 写方）：
   - 'Adro'=CAbilityCargoDrop vt 0x6fa1365c（在档）；vt+0x3cc 体 0x6f418230＝
     *out=[ecx+0xf8] 薄 getter（7 条 ret 4）；vt+0x3d0 体 0x6f418270＝*out=[ecx+0x100]；
   - 写方＝基 ctor FUN_6f3cc960（vt 0x6f9981b4 层）双站：0x6f3cc9af mov [esi+0xf8],eax／
     0x6f3cc9c4 mov [esi+0x100],eax（eax=[0x6fbb81d4] BSS 全局·初值拷贝形态）——
     域形态精化＝双句柄对 {[+0xf4]=0x6f96fd80, [+0xf8]=值}/{[+0xfc], [+0x100]}＝
     「卸在 Adro 目标点坐标」读法存疑（勘误候选·句柄对值成员形态）；
   - [cargo+0x50] 写方＝ctor 链层 2 FUN_6f3cac90（vt 0x6f9957ec 层）站 0x6f3cacfb
     mov dword [esi+0x50], 0＝ctor 缺省 0 初值；实际字段号＝运行期能力数据装载链承载
     （静态闭包外·负结论双通道：CargoDrop ctor FUN_6f555200 52 条零写三域＋基链逐层
     只有上述三站）；消费 join＝FUN_6f3f6920/FUN_6f3f7410/FUN_6f3f78b0 按字段号取值族
     （E-0310 'AEbl' Q2 AbilityDataLevel 在档）。
  U-5（FUN_6f38e220 缺省粒度计算体）＝21 条 ret 4＝arg<0x40：n&(n-1) 迭代收敛上取整
   2 幂（<1→cmovb 1）→返回；arg≥0x40：[ecx+0xc]=0x40 上限写入＋返 0x40——粒度上限
   承载 [pool+0xc]（与音频域 FUN_6f6ebeb0 容量规整体同构对合）。
  U-6（FUN_6f03d790 位置填充体）＝查库核转销案＝e0231:1626/e0250:45/671/852/920 多面
   在档定谳（GetUnitX/Y 读核·位置模型全闭）＝「未在档」沿留陈旧·零新取证。
零桥：只读盘面 Game.dll 字节；不启动任何进程、不 attach、零运行期探针、零视觉判读、
零 REA job、零 crates 触碰。

运行：python -I evidence/parsers/probe_render_tail4b_ev.py [--write|--check]
摘要：evidence/summaries/render-tail4b-ev.txt（确定性双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

DLL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join("evidence", "summaries", "render-tail4b-ev.txt")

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


def disasm_func(data, secs, entry_va, maxbytes=0x800):
    off = va2off(secs, entry_va)
    code = data[off:off + maxbytes]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    ins = []
    for i in md.disasm(code, entry_va):
        ins.append((i.address, i.size, i.mnemonic, i.op_str))
        if i.mnemonic == "ret":
            k = i.address - entry_va + i.size
            nxt = code[k:k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def td_name(data, secs, td_va):
    off = va2off(secs, td_va)
    return data[off + 8:off + 8 + 80].split(b"\0")[0].decode("ascii", "replace")


def main():
    data = open(DLL, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    check("T0.dll_sha256", sha == DLL_SHA, sha)
    base, secs = sections(data)

    # ---------- T1 U-2a COL/CHD/BCD 继承链 ----------
    off = va2off(secs, 0x6FA86C34)
    sig, ofs, cdofs, ptd, pchd = struct.unpack_from("<IIIII", data, off)
    check("T1.col_sig", sig == 0, sig)
    check("T1.col_offset_b4", ofs == 0xB4, hex(ofs))
    check("T1.col_cdofs0", cdofs == 0, cdofs)
    check("T1.col_td_name", td_name(data, secs, ptd) == ".?AVCWorldFrameWar3@@", td_name(data, secs, ptd))
    off = va2off(secs, pchd)
    csig, cattrs, nbase, pbca = struct.unpack_from("<IIII", data, off)
    check("T1.chd", (csig, cattrs, nbase, pbca) == (0, 1, 6, 0x6FA86BFC),
          "%d %d %d 0x%08x" % (csig, cattrs, nbase, pbca))
    off = va2off(secs, pbca)
    want_chain = [".?AVCWorldFrameWar3@@", ".?AVCFrame@@", ".?AVCLayer@@",
                  ".?AVCObserver@@", ".?AVTRefCnt@@", ".?AVCLayoutFrame@@"]
    got = []
    wheres = []
    for k in range(6):
        pbcd = struct.unpack_from("<I", data, off + 4 * k)[0]
        ob = va2off(secs, pbcd)
        ptd, ncb, where, vdisp, disp, battrs, pchd2 = struct.unpack_from("<IIIII II".replace(" ", ""), data, ob)[:7]
        got.append(td_name(data, secs, ptd))
        wheres.append(where)
    check("T1.bcd_chain", got == want_chain, "got %s" % got)
    check("T1.bcd5_where_180", wheres[5] == 180, wheres[5])

    # ---------- T2 U-2b 副表 9 槽 ----------
    off = va2off(secs, 0x6F98DDB8)
    slots = struct.unpack_from("<9I", data, off)
    want_slots = (0x6F0A1F00, 0x6F0BD240, 0x6F360B77, 0x6F0A2730, 0x6F0BCE10,
                  0x6F0A26B0, 0x6F0BCE40, 0x6F0BCDF0, 0x6F0A1B70)
    check("T2.slots9", slots == want_slots, tuple(hex(x) for x in slots))
    # slot2 = MI thunk（sub ecx,0xb4; jmp rel32）
    off = va2off(secs, slots[2])
    check("T2.slot2_thunk_bytes", data[off:off + 6] == bytes.fromhex("81e9b4000000"),
          data[off:off + 6].hex())
    # slot4 getter 全形（13 条·双支）
    b4 = disasm_func(data, secs, slots[4])
    check("T2.slot4_count", len(b4) == 13, len(b4))
    seq4 = ["%s %s" % (m, o) for _, _, m, o in b4]
    check("T2.slot4_seq", seq4 == ["push ebp", "mov ebp, esp",
                                   "cmp dword ptr [ecx + 0x54], 0", "jne 0x6f0bce1f",
                                   "xor eax, eax", "pop ebp", "ret 4",
                                   "mov eax, dword ptr [ebp + 8]",
                                   "movdqu xmm0, xmmword ptr [ecx + 0x44]",
                                   "movdqu xmmword ptr [eax], xmm0",
                                   "mov eax, 1", "pop ebp", "ret 4"],
          "got %s" % seq4)
    # slot6/7 薄积
    b6 = disasm_func(data, secs, slots[6])
    check("T2.slot6_seq", [("%s %s" % (m, o)).strip() for _, _, m, o in b6] ==
          ["fld dword ptr [ecx + 0x60]", "fmul dword ptr [ecx + 0x58]", "ret"],
          "got %s" % [("%s %s" % (m, o)).strip() for _, _, m, o in b6])
    b7 = disasm_func(data, secs, slots[7])
    check("T2.slot7_seq", [("%s %s" % (m, o)).strip() for _, _, m, o in b7] ==
          ["fld dword ptr [ecx + 0x60]", "fmul dword ptr [ecx + 0x5c]", "ret"],
          "got %s" % [("%s %s" % (m, o)).strip() for _, _, m, o in b7])
    # slot8 位读
    b8 = disasm_func(data, secs, slots[8])
    check("T2.slot8_seq", [("%s %s" % (m, o)).strip() for _, _, m, o in b8] ==
          ["mov eax, dword ptr [ecx - 0xa8]", "shr eax, 3", "and eax, 1", "ret"],
          "got %s" % [("%s %s" % (m, o)).strip() for _, _, m, o in b8])

    # ---------- T3 U-2c 旗写方＋rect 写方 ----------
    b3 = disasm_func(data, secs, slots[3])
    check("T3.slot3_count", len(b3) == 21, len(b3))
    p3 = {a: ("%s %s" % (m, o)).strip() for a, _, m, o in b3}
    check("T3.slot3_bit6_gate", p3.get(0x6F0A2736) == "test byte ptr [esi - 0xa8], 0x40",
          p3.get(0x6F0A2736))
    check("T3.slot3_flag_calc", p3.get(0x6F0A274D) == "mov dword ptr [esi + 0x54], eax",
          p3.get(0x6F0A274D))
    check("T3.slot3_flag_one", p3.get(0x6F0A2752) == "mov dword ptr [esi + 0x54], 1",
          p3.get(0x6F0A2752))
    check("T3.slot3_recalc_call", p3.get(0x6F0A2764) == "call 0x6f0bd920", p3.get(0x6F0A2764))
    # FUN_6f0bd920 rect 写方全形
    bw = disasm_func(data, secs, 0x6F0BD920)
    check("T3.bd920_count", len(bw) == 22, len(bw))
    pw = {a: ("%s %s" % (m, o)).strip() for a, _, m, o in bw}
    check("T3.bd920_flag1", pw.get(0x6F0BD92D) == "mov dword ptr [edi + 0x54], 1",
          pw.get(0x6F0BD92D))
    check("T3.bd920_vt0_call", pw.get(0x6F0BD934) == "call dword ptr [eax]", pw.get(0x6F0BD934))
    check("T3.bd920_rect_read", pw.get(0x6F0BD93A) == "movdqu xmm0, xmmword ptr [esi]",
          pw.get(0x6F0BD93A))
    check("T3.bd920_rect_write", pw.get(0x6F0BD93E) == "movdqu xmmword ptr [edi + 0x44], xmm0",
          pw.get(0x6F0BD93E))
    check("T3.bd920_dirty_gate", pw.get(0x6F0BD936) == "cmp dword ptr [edi + 0x64], 0",
          pw.get(0x6F0BD936))
    check("T3.bd920_dirty_call", pw.get(0x6F0BD949) == "call 0x6f0bc8d0", pw.get(0x6F0BD949))
    check("T3.bd920_ret_flag", pw.get(0x6F0BD94E) == "mov eax, dword ptr [edi + 0x54]",
          pw.get(0x6F0BD94E))
    # slot0 全局带
    b0 = disasm_func(data, secs, slots[0])
    check("T3.slot0_count", len(b0) == 20, len(b0))
    p0 = {a: ("%s %s" % (m, o)).strip() for a, _, m, o in b0}
    check("T3.slot0_back_to_main", p0.get(0x6F0A1F0A) == "lea ecx, [edi - 0xb4]",
          p0.get(0x6F0A1F0A))
    check("T3.slot0_glob_const", p0.get(0x6F0A1F14) == "mov dword ptr [0x6fb66360], 0x40080064",
          p0.get(0x6F0A1F14))
    check("T3.slot0_glob_ptr", p0.get(0x6F0A1F1E) == "push 0x6fb66358", p0.get(0x6F0A1F1E))
    check("T3.slot0_glob_rect", p0.get(0x6F0A1F23) == "movdqu xmmword ptr [0x6fb66368], xmm0",
          p0.get(0x6F0A1F23))
    # eps 常量
    off = va2off(secs, 0x6F95A884)
    check("T3.eps_val", struct.unpack_from("<f", data, off)[0] == 2.384185791015625e-07,
          struct.unpack_from("<f", data, off)[0])
    off = va2off(secs, 0x6F95A890)
    check("T3.abs_mask", data[off:off + 16] == bytes.fromhex("ffffffffffffff7fffffffffffffff7f")[:16],
          data[off:off + 16].hex())

    # ---------- T4 U-5 FUN_6f38e220 ----------
    b5 = disasm_func(data, secs, 0x6F38E220)
    check("T4.count", len(b5) == 21, len(b5))
    check("T4.ret4", b5[-1][2] == "ret" and b5[-1][3] == "4", b5[-1][2:4])
    p5 = {a: ("%s %s" % (m, o)).strip() for a, _, m, o in b5}
    check("T4.cmp_0x40", p5.get(0x6F38E226) == "cmp eax, 0x40", p5.get(0x6F38E226))
    check("T4.pow2_iter1", p5.get(0x6F38E22B) == "lea ecx, [eax - 1]", p5.get(0x6F38E22B))
    check("T4.pow2_iter2", p5.get(0x6F38E22E) == "and ecx, eax", p5.get(0x6F38E22E))
    check("T4.pow2_loop", p5.get(0x6F38E232) == "mov eax, ecx", p5.get(0x6F38E232))
    check("T4.min_one", p5.get(0x6F38E242) == "cmovb eax, ecx", p5.get(0x6F38E242))
    check("T4.cap_write", p5.get(0x6F38E249) == "mov dword ptr [ecx + 0xc], 0x40",
          p5.get(0x6F38E249))
    check("T4.cap_ret", p5.get(0x6F38E250) == "mov eax, 0x40", p5.get(0x6F38E250))

    # ---------- T5 U-4a vt 槽体 ----------
    vt = 0x6FA1365C
    off = va2off(secs, vt + 0x348)
    check("T5.vt348", struct.unpack_from("<I", data, off)[0] == 0x6F418180,
          hex(struct.unpack_from("<I", data, off)[0]))
    off = va2off(secs, vt + 0x3CC)
    check("T5.vt3cc", struct.unpack_from("<I", data, off)[0] == 0x6F418230,
          hex(struct.unpack_from("<I", data, off)[0]))
    off = va2off(secs, vt + 0x3D0)
    check("T5.vt3d0", struct.unpack_from("<I", data, off)[0] == 0x6F418270,
          hex(struct.unpack_from("<I", data, off)[0]))
    bc1 = disasm_func(data, secs, 0x6F418230)
    s1 = ["%s %s" % (m, o) for _, _, m, o in bc1]
    check("T5.getter_f8", s1 == ["push ebp", "mov ebp, esp",
                                 "mov eax, dword ptr [ebp + 8]",
                                 "mov ecx, dword ptr [ecx + 0xf8]",
                                 "mov dword ptr [eax], ecx",
                                 "pop ebp", "ret 4"], "got %s" % s1)
    bc2 = disasm_func(data, secs, 0x6F418270)
    s2 = ["%s %s" % (m, o) for _, _, m, o in bc2]
    check("T5.getter_100", s2 == ["push ebp", "mov ebp, esp",
                                  "mov eax, dword ptr [ebp + 8]",
                                  "mov ecx, dword ptr [ecx + 0x100]",
                                  "mov dword ptr [eax], ecx",
                                  "pop ebp", "ret 4"], "got %s" % s2)

    # ---------- T6 U-4b ctor 链写站 ----------
    bct = disasm_func(data, secs, 0x6F555200)
    check("T6.ctor_count", len(bct) == 52, len(bct))
    wt = ["%s %s" % (m, o) for _, _, m, o in bct]
    check("T6.ctor_vt", "mov dword ptr [esi], 0x6fa1365c" in wt, "vt store missing")
    check("T6.ctor_no_f8_100_50",
          not any(("+ 0xf8]" in w or "+ 0x100]" in w or "+ 0x50]" in w) and w.startswith("mov dword ptr [esi") for w in wt),
          "unexpected ctor writes")
    bl0 = disasm_func(data, secs, 0x6F3CC960)
    pl = {a: ("%s %s" % (m, o)).strip() for a, _, m, o in bl0}
    check("T6.base_vt", pl.get(0x6F3CC968) == "mov dword ptr [esi], 0x6f9981b4",
          pl.get(0x6F3CC968))
    check("T6.base_pair1_head", pl.get(0x6F3CC9A0) == "mov dword ptr [esi + 0xf4], 0x6f96fd80",
          pl.get(0x6F3CC9A0))
    check("T6.base_glob_load",
          "mov eax, dword ptr [0x6fbb81d4]" in list(pl.values()),
          "glob load missing: %s" % [v for k, v in sorted(pl.items()) if "6fbb81d4" in v][:2])
    check("T6.base_f8_write", pl.get(0x6F3CC9AF) == "mov dword ptr [esi + 0xf8], eax",
          pl.get(0x6F3CC9AF))
    check("T6.base_pair2_head", pl.get(0x6F3CC9B5) == "mov dword ptr [esi + 0xfc], 0x6f96fd80",
          pl.get(0x6F3CC9B5))
    check("T6.base_100_write", pl.get(0x6F3CC9C4) == "mov dword ptr [esi + 0x100], eax",
          pl.get(0x6F3CC9C4))
    bl2 = disasm_func(data, secs, 0x6F3CAC90)
    check("T6.layer2_vt", any("mov dword ptr [esi], 0x6f9957ec" == ("%s %s" % (m, o)).strip()
                              for _, _, m, o in bl2), "layer2 vt missing")
    check("T6.plus50_zero_init",
          any(("mov dword ptr [esi + 0x50], 0" == ("%s %s" % (m, o)).strip())
              for _, _, m, o in bl2),
          "[esi+0x50]=0 init missing")

    # ---------- 反汇编全文留盘 ----------
    LOCAL_DUMP = os.path.join(".local", "render-tail4-ev")
    os.makedirs(LOCAL_DUMP, exist_ok=True)
    for label, st in [("wf_slot0_6f0a1f00", slots[0]), ("wf_slot1_6f0bd240", slots[1]),
                      ("wf_slot3_6f0a2730", slots[3]), ("wf_slot5_6f0a26b0", slots[5]),
                      ("bd920_rect_write", 0x6F0BD920), ("gran_6f38e220", 0x6F38E220),
                      ("adro_ctor_6f555200", 0x6F555200), ("adro_base_6f3cc960", 0x6F3CC960),
                      ("adro_layer2_6f3cac90", 0x6F3CAC90)]:
        bb = disasm_func(data, secs, st)
        with open(os.path.join(LOCAL_DUMP, "b_disasm_%s.txt" % label), "w",
                  encoding="utf-8", newline="\n") as fh:
            fh.write("entry 0x%08x  count %d\n" % (st, len(bb)))
            for a, _, m, o in bb:
                fh.write("0x%08x: %s %s\n" % (a, m, o))

    # ---------- 摘要 ----------
    SUM = []
    SUM.append("RENDER-TAIL4-EV 第二刀 render/worldrender 台账 R125（e0264 域 U-2/U-4/U-5/U-6 四件）")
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
