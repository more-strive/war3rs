#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe v1  2026-12-01  M11 窗菜单与胶合线纯取证收口（Q1–Q5）：零桥字节面＋Game.dll/Storm.dll 双真本体执行台

覆盖：
  A. 目标身份（Game.dll / Storm.dll / War3.exe / 四档 MPQ）
  B. Q1-A：序列候选匹配体 FUN_6f1828e0／FUN_6f182ce0／FUN_6f1818b0／FUN_6f1a1f70／FUN_6f18e410 逐指令＋语料＆10 合成向量对拍
  C. Q1-B：权重变换 FUN_6f7852b0（2^-rarity）＋选序体 FUN_6f1a2f40＋全局 RNG（0x6fbe4044）48 抽逐位对拍
  D. Q1-C：队尾推进体 FUN_6f183970／请求体 FUN_6f186590 非循环 depth=1 停驻(0x1000000)→入队衔接＋循环对照
  E. Q2：[glue+0x184] 写方勘误（DialogWar3 vs CGlueMgr）、层号勘正、全非联机核心屏状态机＋33 请求真字节表＋主菜单离屏端到端
  F. Q3：屏 7 CampaignMenu 贴图缺失成因（DecorateFileNames 皮肤键全链＋四档 MPQ 覆盖序）
  G. Q4：E-0307 未决③ 核定（G[09]/G[10]/G[05]/G[06] 单骨实证＋真 FUN_6f1aac70 矩阵 T(P)·R·T(-P) 消融）
  H. Q5：Title 屏（屏 0）专属装配静态定位（CTitle 虚表覆写、唯一子帧 CTextFrame、LOADING_PRESS_A_KEY 归属 CLoading）

用法：
  python -I probe_e0306c_screens_seq_emu.py --selftest [安装根目录]
  python -I probe_e0306c_screens_seq_emu.py --write <输出摘要.txt> [安装根目录]
断言不全过 ⇒ 退出码 1 且拒写摘要。零 REA job、零 War3.exe 启动／attach、零 crates/ 行为码改动。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_e0306b_layer_wordtable_emu as m8  # noqa: E402
import probe_e0306c_sections as secs  # noqa: E402

GAME_SHA = m8.GAME_SHA
STORM_SHA = m8.STORM_SHA
WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"

OUT = []
COUNT = [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def _pins(b, entry, table, title):
    return secs._pins(b, entry, table, title, check)


# ═══════════════════════════ 独立参考模型（Q1-A / Q1-B）═══════════════════════════

def ref_match_ce0(seq_ids_list, req_ids, exact):
    """独立纯 Python 模型：FUN_6f1828e0 + FUN_6f182ce0 + FUN_6f1818b0。"""
    n = len(req_ids)
    best_mask, best_extra, out = 0, 0xFFFFFFFF, []
    for idx, sids in enumerate(seq_ids_list):
        mask, extra = 0, 0
        for wid in sids:
            hit = False
            for j, rid in enumerate(req_ids):
                if wid == rid:
                    mask |= 1 << (n - 1 - j)
                    hit = True
            if not hit and (wid & 0x80000000) == 0:
                extra += 1
        if mask == best_mask and extra == best_extra:
            out.append(idx)
        elif mask > best_mask or (mask == best_mask and extra < best_extra):
            best_mask, best_extra, out = mask, extra, [idx]
    if not out or (best_mask & (1 << (n - 1))) == 0:
        return []
    if exact and (best_mask != ((1 << n) - 1) or best_extra != 0):
        return []

    def eq_nonhi(a, c):
        if not a and not c:
            return True
        if not a or not c:
            return False
        i = 0
        while i < len(a) and i < len(c):
            if (a[i] | c[i]) & 0x80000000:
                break
            if a[i] != c[i]:
                return False
            i += 1
        if i < len(a) and (a[i] & 0x80000000) == 0:
            return False
        if i < len(c) and (c[i] & 0x80000000) == 0:
            return False
        return True

    base = seq_ids_list[out[0]]
    k = 1
    while k < len(out):
        if eq_nonhi(base, seq_ids_list[out[k]]):
            k += 1
        else:
            out[k] = out[-1]
            out.pop()
    return out


def _rol32(v, k):
    v &= 0xFFFFFFFF
    return ((v << k) | (v >> (32 - k))) & 0xFFFFFFFF


def ref_rng_init(seed):
    seed &= 0xFFFFFFFF
    c_esi, c_ecx, c_mid = seed % 0x3B, seed % 0x3D, seed % 0x35
    q4 = ((0xAE4C415D * seed) >> 32) >> 5
    a4 = (q4 * 17 + seed) & 0xFFFFFFFF
    s1 = ((c_esi << 10) | (c_ecx << 2) | (c_mid << 18) | ((a4 << 26) & 0xFFFFFFFF)) & 0xFFFFFFFF
    return [seed, s1]


def ref_select_2f40(st, tbl_bytes, cands, weights):
    if not cands:
        return 0
    total = 0.0
    for c in cands:
        total = struct.unpack("<f", struct.pack("<f", total + weights[c]))[0]
    v = st[1]
    ecx, edx, esi, edi = (v >> 24) & 0xFF, (v >> 16) & 0xFF, (v >> 8) & 0xFF, v & 0xFF
    ecx = ecx - 4 + (0xBC if ecx < 4 else 0)
    edx = edx - 0xC + (0xD4 if edx < 0xC else 0)
    esi = esi - 0x18 + (0xEC if esi < 0x18 else 0)
    edi = edi - 0x1C + (0xF4 if edi < 0x1C else 0)
    w32 = lambda off: struct.unpack_from("<I", tbl_bytes, off)[0]
    mix = _rol32(w32(esi), 3) ^ _rol32(w32(edx), 2) ^ w32(edi) ^ _rol32(w32(ecx), 1)
    st[0] = (st[0] + mix) & 0xFFFFFFFF
    st[1] = (ecx << 24) | (edx << 16) | (esi << 8) | edi
    f01 = struct.unpack("<f", struct.pack("<I", (st[0] & 0x7FFFFF) | 0x3F800000))[0] - 1.0
    rv = struct.unpack("<f", struct.pack("<f", f01 * total))[0]
    last_c = 0
    for c in cands:
        last_c = c
        w = weights[c]
        if w > rv:
            return c
        rv = struct.unpack("<f", struct.pack("<f", rv - w))[0]
    return last_c


# ═══════════════════════════ 主节：A / B / C / D ═══════════════════════════

def sec_a_identity(gb, sb, wb):
    say("A. 目标身份与探针自检")
    check(gb.sha == GAME_SHA, "A1 Game.dll sha256=%s…（基准）" % gb.sha[:16])
    check(sb.sha == STORM_SHA, "A1 Storm.dll sha256=%s…（双真本体）" % sb.sha[:16])
    check(wb.sha == WAR3_SHA, "A1 War3.exe sha256=%s…（基准）" % wb.sha[:16])


def sec_b_q1a(b, r, corp):
    say("")
    say("B. Q1-A：序列候选匹配体 FUN_6f1828e0／FUN_6f182ce0／FUN_6f1818b0 定谳（勘定 E-0306 事实⑭ 与 M9 未决①）")
    _pins(b, 0x6F1828E0, {
        0x6F182910: "lea esi, [ecx - 1]", 0x6F182926: "mov edx, 1", 0x6F18292B: "shl edx, cl",
        0x6F182930: "or dword ptr [ecx], edx", 0x6F18294A: "test dword ptr [eax + edi*4], 0x80000000",
        0x6F182953: "inc dword ptr [esi]", 0x6F182964: "ret 0x10",
    }, "B1 打分体 FUN_6f1828e0：req[i] 置位 1<<(n-1-i)（主词最高位）；未命中且 bit31==0 计入 extra", )
    _pins(b, 0x6F182CE0, {
        0x6F182D32: "call 0x6f1828e0", 0x6F182D8E: "ja 0x6f182d96", 0x6F182D94: "jae 0x6f182dbe",
        0x6F182DE1: "mov ebx, dword ptr [ebp + 8]", 0x6F182DE4: "mov eax, 1", 0x6F182DE9: "lea ecx, [ebx - 1]",
        0x6F182DEC: "shl eax, cl", 0x6F182DEE: "test edi, eax", 0x6F182DF0: "jne 0x6f182e02",
        0x6F182DF2: "pop edi", 0x6F182DF3: "mov dword ptr [esi + 4], 0",
        0x6F182E02: "cmp dword ptr [ebp + 0x10], 0", 0x6F182E06: "je 0x6f182e1a",
        0x6F182E08: "mov eax, 1", 0x6F182E0F: "shl eax, cl", 0x6F182E12: "cmp edi, eax", 0x6F182E14: "jne 0x6f182df2",
        0x6F182E16: "test edx, edx", 0x6F182E18: "jne 0x6f182df2",
        0x6F182E1A: "mov eax, dword ptr [esi + 8]", 0x6F182E1D: "mov ebx, 1", 0x6F182E25: "mov eax, dword ptr [eax]",
        0x6F182E62: "call 0x6f1818b0", 0x6F182EDF: "jb 0x6f182e45", 0x6F182EE5: "pop edi", 0x6F182EEB: "ret 0x10",
    }, "B1 筛选体 FUN_6f182ce0@0x6f182de1–0x6f182eeb：(mask,-extra) 最大化＋主词 req[0] 必中门(0x6f182de1–df2)＋exact(flag&4) 门(0x6f182e02–e18)＋FUN_6f1818b0 同分异词剔除(0x6f182e1a–ee5)")
    _pins(b, 0x6F1818B0, {
        0x6F1818FE: "or eax, edi", 0x6F181900: "js 0x6f181924",
        0x6F181930: "and eax, 0x80000000", 0x6F181942: "and eax, 0x80000000",
    }, "B1 同词表比较体 FUN_6f1818b0：忽略 bit31 修饰词，要求非高位词序列完全相等")
    _pins(b, 0x6F1A1F70, {0x6F1A1F7D: "cmp ecx, eax", 0x6F1A1F85: "sbb eax, eax", 0x6F1A1F87: "and eax, 0xfffffffe", 0x6F1A1F8A: "inc eax"},
          "B1 qsort 比较器 FUN_6f1a1f70：无符号 32 位升序（故媒体记录内 ids 为升序排列，非查找命中序）")
    _pins(b, 0x6F18E410, {0x6F18E43C: "call 0x6f12068e", 0x6F18E44B: "call 0x6f18e000", 0x6F18E452: "jne 0x6f18e466", 0x6F18E471: "mov eax, 1"},
          "B1 分词查找 FUN_6f18e410：Storm#504 取词→查表，首遇词表外词即返 0 终止（保留前缀已解词）")

    def run_match(media, req_ids, exact=0):
        arr = r.m.alloc(4 * len(req_ids))
        r.m.w32(arr, *req_ids)
        outv = r.m.alloc(16)
        r.m.w32(outv, 0, 0, 0, 0)
        r.m.call(m8.F_MATCH, ecx=media + 0x18, args=(len(req_ids), arr, exact, outv))
        cnt, ptr = r.m.r32(outv + 4), r.m.r32(outv + 8)
        return list(r.m.r32(ptr, cnt)) if cnt and ptr else []

    c = corp["TopRightPanel-Expansion"]
    w_ov = {i: 1.0 / (2.0 ** s["rarity"]) for i, s in enumerate(c["seqs"])}
    media, recs = m8.build_media(r, m8.synth_model(r, c["seqs"], weight_override=w_ov), r.TG)
    q_want = [([6, 0], [4], "MainMenu Birth"), ([6, 2], [5], "MainMenu Stand"), ([2], [3], "Stand"),
              ([2, 4], [1], "Stand Alternate"), ([23, 0], [56], "Options Birth"), ([7, 0], [10], "SinglePlayer Birth")]
    q_got = [(rq, run_match(media, rq, 0)) for rq, _, _ in q_want]
    q_ok = all(g == w for (_, g), (_, w, _) in zip(q_got, q_want))
    empties = [i for i, rec in enumerate(recs) if not rec["ids"]]
    check(q_ok and empties == [51, 52],
          "B2 语料 TopRightPanel-Expansion 六请求全候选实测（均单命中；证伪事实⑭「{2,4} 双命中」）：%s；空 ids 序列=%s" % (
              "；".join("%s→%s(%s)" % (rq, g, c["seqs"][g[0]]["name"]) for rq, g in q_got), empties))

    # 10 synthetic discriminating vectors vs independent Python model
    def run_synth(seq_ids_list, req_ids, exact):
        m = r.m
        vec, srec = m.alloc(16), m.alloc(0x1C * len(seq_ids_list))
        for i, sids in enumerate(seq_ids_list):
            p = m.alloc(4 * len(sids)) if sids else 0
            if sids:
                m.w32(p, *sids)
            m.w32(srec + 0x1C * i, len(sids), len(sids), p, 0, 0, m8.f32(1.0), m8.f32(1.0))
        m.w32(vec, 0, len(seq_ids_list), len(seq_ids_list), srec)
        arr, outv = m.alloc(4 * len(req_ids)), m.alloc(16)
        m.w32(arr, *req_ids)
        m.w32(outv, 0, 0, 0, 0)
        m.call(m8.F_MATCH, ecx=vec, args=(len(req_ids), arr, exact, outv))
        cnt, ptr = m.r32(outv + 4), m.r32(outv + 8)
        return list(m.r32(ptr, cnt)) if cnt and ptr else []

    synth_cases = [
        ("超集回退(反驳自身⊆请求)", [[0], [0, 4, 6]], [6, 0], 0),
        ("exact=4 拒多余词", [[0], [0, 4, 6]], [6, 0], 4),
        ("主词req[0]必中清零", [[0], [2]], [6, 0], 0),
        ("请求序敏感(位权高优先)", [[4, 6], [2, 6]], [6, 2, 4], 0),
        ("同mask少extra胜", [[2, 4, 6], [2, 6]], [6, 2], 0),
        ("同分异词6f1818b0剔除", [[0, 6], [1, 6], [0, 6]], [6], 0),
        ("同词多变体全保留", [[2], [2, 4], [2], [2]], [2], 0),
        ("bit31修饰词免计extra", [[2], [2, 0x80000001], [2, 4]], [2], 0),
        ("前缀回退(反驳请求⊆自身)", [[0], [6]], [6, 0], 0),
        ("exact=4 拒前缀回退", [[0], [6]], [6, 0], 4),
    ]
    bad = []
    for nm, s_list, rq, ex in synth_cases:
        g, e = run_synth(s_list, rq, ex), ref_match_ce0(s_list, rq, ex)
        if g != e:
            bad.append((nm, g, e))
    check(not bad, "B3 10 条合成辨别向量：真字节 FUN_6f182ce0 与独立参考模型 10/10 逐项一致")
    return run_match, media


def sec_c_q1b(b, r, corp, match_fn):
    say("")
    say("C. Q1-B：权重变换 FUN_6f7852b0（2^-rarity）＋多命中选序体 FUN_6f1a2f40＋全局 RNG 定谳（闭 M9 未决②）")
    _pins(b, 0x6F7852B0, {
        0x6F7852E1: "call 0x6f7880f0", 0x6F7852E6: "mov dword ptr [edi + 0x1c], ebx", 0x6F7852ED: "imul eax, ebx, 0x8c",
        0x6F7852FA: "call 0x6f771a66", 0x6F785302: "push ebx", 0x6F785303: "lea ecx, [esi + 8]",
        0x6F785306: "call 0x6f788060", 0x6F78530B: "mov eax, ebx", 0x6F78530D: "mov dword ptr [esi + 0xc], ebx",
        0x6F785319: "call 0x6f7716ba", 0x6F785321: "cmp byte ptr [ebp + 0xb], 0", 0x6F785325: "jbe 0x6f78536f",
        0x6F785327: "mov dword ptr [ebp - 4], ebx", 0x6F78532A: "xor edi, edi", 0x6F78532C: "mov ebx, dword ptr [ebp - 8]",
        0x6F785330: "mov esi, dword ptr [ebx]",
        0x6F785332: "movsd xmm0, qword ptr [0x6f9654b0]", 0x6F78533A: "movss xmm1, dword ptr [esi + edi + 0x10]",
        0x6F785343: "call 0x6f771f98", 0x6F785348: "dec dword ptr [ebp - 4]", 0x6F78534B: "lea edi, [edi + 0x8c]",
        0x6F785351: "movss xmm1, dword ptr [0x6f950d8c]", 0x6F785359: "cvtsd2ss xmm0, xmm0",
        0x6F78535D: "divss xmm1, xmm0", 0x6F785361: "movss dword ptr [esi + edi - 0x7c], xmm1",
        0x6F785367: "jne 0x6f785330", 0x6F78536F: "push ebx", 0x6F785378: "mov dword ptr [edi + 0xc], ebx",
    }, "C1 CAnimData 装载体 FUN_6f7852b0@0x6f785330–0x6f785367：逐序列把 SEQS rarity（[rec+0x10]）原地换算为 weight = 1.0f / (float)pow(2.0, rarity) 并写回同槽")
    check(struct.unpack("<d", b.bytes(0x6F9654B0, 8))[0] == 2.0 and b.fword(0x6F950D8C) == 1.0
          and b.imports()[("MSVCR120.dll", "_libm_sse2_pow_precise")] == b.word(0x6F771F98 + 2),
          "C1 常数与导入核对：0x6f9654b0=2.0(f64)、0x6f950d8c=1.0(f32)、0x6f771f98→_libm_sse2_pow_precise")
    _pins(b, 0x6F1A2F40, {
        0x6F1A3007: "push 0x6fbe4044", 0x6F1A3011: "mov dword ptr [0x6fbe404c], 0",
        0x6F1A301B: "movss dword ptr [0x6fbe4050], xmm1", 0x6F1A3023: "call 0x6f1b85d0",
        0x6F1A3053: "comiss xmm1, xmm0", 0x6F1A3056: "ja 0x6f1a3064", 0x6F1A3059: "subss xmm0, xmm1",
    }, "C2 选序体 FUN_6f1a2f40：候选权重求和→全局 RNG 抽 [0,sum)→首遇 weight > r 命中，否则 r -= weight（全 0 落尾候选）")
    _pins(b, 0x6F005600, {0x6F005600: "push 0x53705269", 0x6F005605: "mov ecx, 0x6fbe4044", 0x6F00560A: "call 0x6f1ae7e0"},
          "C2 CRT 静态初始化 0x6f005600：以种子 0x53705269('SpRi') 初始化全局 RNG 0x6fbe4044")
    _pins(b, 0x6F1B8600, {0x6F1B8606: "call 0x6f199400", 0x6F1B860B: "and eax, 0x7fffff",
                           0x6F1B8610: "or eax, 0x3f800000", 0x6F1B861B: "fsub dword ptr [0x6f950d8c]"},
          "C2 浮点抽样 FUN_6f1b8600：RNG 23 位尾数拼 [1,2) 减 1.0f 乘 span")
    _pins(b, 0x6F1A2300, {0x6F1A231E: "xorps xmm1, xmm1", 0x6F1A2323: "movss xmm1, dword ptr [0x6f950d8c]", 0x6F1A2351: "comiss xmm1, xmm0"},
          "C2 极端权重过滤 FUN_6f1a2300（flag&0x30）：0x10 取 max weight、0x20 取 min weight（初值 1.0f 对应 rarity=0 上界）")
    r.m.call(0x6F005600)
    emu_st, py_st = list(r.m.r32(0x6FBE4044, 2)), ref_rng_init(0x53705269)
    tbl = b.bytes(0x6F964E48, 0x100)
    check(emu_st == py_st == [0x53705269, 0x387C2070], "C3 RNG 初态真字节对拍：[0x53705269, 0x387c2070] 逐位一致")
    draws_ok, summary = True, []
    for lbl, ws in (("equal_1.0", [1.0, 1.0, 1.0]), ("rarity_0_1_2", [1.0, 0.5, 0.25]), ("all_zero", [0.0, 0.0, 0.0])):
        med, recs = r.m.alloc(0x40), r.m.alloc(0x1C * 3)
        for i, w in enumerate(ws):
            r.m.wf(recs + 0x1C * i + 0x18, w)
        r.m.w32(med + 0x24, recs)
        cvec, carr = r.m.alloc(16), r.m.alloc(12)
        r.m.w32(carr, 0, 1, 2)
        r.m.w32(cvec, 3, 3, carr, 0)
        got = [r.m.call(m8.F_SEL, ecx=med, args=(cvec,))[0] for _ in range(16)]
        exp = [ref_select_2f40(py_st, tbl, [0, 1, 2], ws) for _ in range(16)]
        draws_ok &= (got == exp)
        summary.append("%s=%s" % (lbl, got[:8]))
    check(draws_ok, "C4 真字节 FUN_6f1a2f40 连续 48 次抽取（三组×16）与独立位精确模型 48/48 逐次一致（首 8 抽：%s）" % "；".join(summary))
    # Real corpus multi-candidate example: MainMenu3d.mdx has two 'Stand' sequences [0],[1]
    c3d = corp["MainMenu3d"]
    w3d = {i: 1.0 / (2.0 ** s["rarity"]) for i, s in enumerate(c3d["seqs"])}
    med3d, _ = m8.build_media(r, m8.synth_model(r, c3d["seqs"], weight_override=w3d), r.TG)
    cands3d = match_fn(med3d, [2], 0)
    check(cands3d == [0, 1], "C5 真实语料多命中样例：MainMenu3d.mdx 请求 {2}(stand) 返回双候选 [0, 1]（两条 'Stand'），均留待 FUN_6f1a2f40 等权抽取")


def sec_d_q1c(b, r, media, corp):
    say("")
    say("D. Q1-C：非循环队头播完（队列深 1 终态）与循环对照（闭 M9 未决③）")
    _pins(b, 0x6F183970, {
        0x6F1839C8: "mov eax, dword ptr [eax + ecx*4 + 0x10]", 0x6F1839CC: "not eax",
        0x6F1839CE: "test al, 1", 0x6F1839DE: "cmp byte ptr [esi + 0x34], 1",
        0x6F1839E2: "ja 0x6f1839fb", 0x6F1839E8: "or dword ptr [edx], 0x1000000",
        0x6F1839FB: "dec byte ptr [esi + 0x34]", 0x6F183A1C: "mov word ptr [esi + 0x2c], ax",
    }, "D1 队尾推进体 FUN_6f183970：非循环且 depth<=1 时不弹空队列，改置队头标志 0x1000000 并保持当前序列字直接返 1")
    _pins(b, 0x6F186590, {
        0x6F1865AE: "and dword ptr [ebp + 0xc], 0xffffff", 0x6F1865C3: "movzx eax, byte ptr [ebx + 0x36]",
        0x6F1865DA: "mov eax, dword ptr [eax + 0x10]", 0x6F1865DD: "mov eax, dword ptr [eax]",
        0x6F1865E8: "mov eax, dword ptr [esi + 0x24]", 0x6F1865EB: "mov eax, dword ptr [eax + ecx*4 + 0x10]",
        0x6F1865EF: "not eax", 0x6F1865F1: "and eax, 1", 0x6F1865F4: "mov dword ptr [ebp - 0x10], eax",
        0x6F1865F7: "cmp byte ptr [ebx + 0x34], 0", 0x6F1865FB: "mov dword ptr [ebp - 0xc], 0",
        0x6F186604: "movzx eax, byte ptr [ebx + 0x35]", 0x6F186619: "je 0x6f186625",
        0x6F18661B: "mov eax, dword ptr [eax]", 0x6F18661D: "and eax, 0x1000000",
        0x6F186622: "mov dword ptr [ebp - 0xc], eax", 0x6F186628: "call 0x6f1837e0", 0x6F186637: "and ecx, 0xfc0",
        0x6F18665B: "call 0x6f182ce0", 0x6F186663: "cmp dword ptr [eax + 0xc], 0", 0x6F186669: "dec byte ptr [ebx + 0x34]",
        0x6F186689: "test al, 3", 0x6F18668B: "jne 0x6f1866b6", 0x6F18668D: "cmp byte ptr [ebx + 0x34], 1",
        0x6F1866D9: "test dl, 8", 0x6F1866DE: "cmp dword ptr [esi + 4], 1", 0x6F1866F5: "mov dword ptr [esi + 4], 1",
        0x6F1866FC: "mov eax, dword ptr [ebp - 8]", 0x6F186702: "mov eax, dword ptr [eax]", 0x6F186704: "lea ecx, [eax*8]",
        0x6F18670B: "sub ecx, eax", 0x6F186713: "movss xmm0, dword ptr [eax + ecx*4 + 0x14]",
        0x6F186719: "movss dword ptr [ebp + 8], xmm0", 0x6F18671E: "test dl, 3", 0x6F186723: "cmp dword ptr [ebp - 0xc], 0",
        0x6F186729: "dec byte ptr [ebx + 0x34]", 0x6F186743: "mov eax, 0xfffffffe",
        0x6F18674A: "mov word ptr [ebx + 0x2c], ax", 0x6F186752: "call dword ptr [eax + 0x20]",
        0x6F186758: "cmp dword ptr [ebp - 0x10], 0", 0x6F186762: "test dl, 2", 0x6F18676B: "lea ecx, [ebx + 0x34]",
        0x6F18676E: "call 0x6f184260", 0x6F186773: "fld dword ptr [ebp + 8]", 0x6F186810: "fld dword ptr [ebp + 8]",
    }, "D1 请求体 FUN_6f186590：旧队头带 0x1000000 时新入队(flag&3)立刻弹旧切新并置 sw=0xfffe；循环旧队头下 flag=1 入队被弹、flag&2 放行；返回值=out_vec[0] 时长")
    for addr, fn in (
        (0x6F12FA70, lambda mm, ab: (1, 0)), (0x6F12F500, lambda mm, ab: (1, 0)),
        (0x6F1330D0, lambda mm, ab: (0, 0)), (0x6F139AE0, lambda mm, ab: (2, 1)),
        (0x6F134BE0, lambda mm, ab: (0, 0)), (0x6F133600, lambda mm, ab: (0, 0)),
        (0x6F12FB80, lambda mm, ab: (0, 0)), (0x6F12EE90, lambda mm, ab: (0, 0)),
        (0x6F12FAA0, lambda mm, ab: (0, 0)), (0x6F12F7E0, lambda mm, ab: (0, 0)),
    ):
        r.rehook(addr, fn)
    r.m.w32(0x6FBEE648, r.m.alloc(0x4000))
    r.m.w32(0x6FBE3D70, 0)
    S, log = m8.mk_media_sprite(r, media)

    def req_on(sp, ids, flg):
        arr = r.m.alloc(4 * len(ids))
        r.m.w32(arr, *ids)
        r.m.call(m8.F_REQ, ecx=sp, edx=arr, args=(len(ids), flg))
        return m8.x87_pop_f32(r.m)

    def state(sp):
        d, h, t = r.m.r(sp + 0x34, 3)
        sw = r.m.r32(sp + 0x2C) & 0xFFFF
        f0 = r.m.r32(r.m.r32(sp + 0x40) + 0x1C * h) if d else None
        return d, h, t, sw, f0

    req_on(S, [6, 0], 0)
    req_on(S, [6, 2], 1)
    r.m.call(m8.F_DRAW_TRAMP, ecx=S, edx=0, args=(0, 0))
    st1 = state(S)  # (2, 0, 1, 4, 0)
    r.m.call(m8.F_ENDED, ecx=S)
    r.m.call(m8.F_DRAW_TRAMP, ecx=S, edx=0, args=(0, 0))
    st2 = state(S)  # (1, 1, 1, 5, 0)
    s8_a = len(log["slot8"])
    r.m.call(m8.F_ENDED, ecx=S)
    st3 = state(S)  # (1, 1, 1, 5, 0x1000000)
    s8_b = log["slot8"][s8_a:]
    r.m.call(m8.F_DRAW_TRAMP, ecx=S, edx=0, args=(0, 0))
    st4 = state(S)  # unchanged
    s8_c = log["slot8"][s8_a:]
    req_on(S, [6, 1], 1)
    st5 = state(S)  # (1, 2, 2, 0xfffe, 0)
    r.m.call(m8.F_DRAW_TRAMP, ecx=S, edx=0, args=(0, 0))
    st6 = state(S)  # (1, 2, 2, 6, 0)
    check(st1 == (2, 0, 1, 4, 0) and st2 == (1, 1, 1, 5, 0) and st3 == (1, 1, 1, 5, 0x1000000)
          and st4 == st3 and s8_b == [] and s8_c == [] and st5 == (1, 2, 2, 0xFFFE, 0) and st6 == (1, 2, 2, 6, 0),
          "D2 非循环队列全周期真字节对拍：Birth(4)→ended(2→1)→Stand(5)→ended(depth=1 保持 sw=5/标志 0x1000000/槽 8 零调用)→重绘钳尾保持→flag=1 入队 {6,1} 自动弹旧切 Death(6)")
    # Looping control
    c_loop = [dict(x) for x in corp["TopRightPanel-Expansion"]["seqs"]]
    c_loop[5]["non_loop"] = 0
    w_ov = {i: 1.0 / (2.0 ** s["rarity"]) for i, s in enumerate(c_loop)}
    med_l, _ = m8.build_media(r, m8.synth_model(r, c_loop, weight_override=w_ov), r.TG)
    SL, logL = m8.mk_media_sprite(r, med_l)
    req_on(SL, [6, 2], 0)
    r.m.call(m8.F_DRAW_TRAMP, ecx=SL, edx=0, args=(0, 0))
    r.m.call(m8.F_ENDED, ecx=SL)
    l1 = state(SL)
    req_on(SL, [6, 1], 1)
    l2 = state(SL)
    req_on(SL, [6, 1], 3)
    l3 = state(SL)
    check(l1 == (1, 0, 0, 0xFFFE, 0) and l2 == (1, 0, 0, 0xFFFE, 0) and l3 == (2, 0, 1, 0xFFFE, 0),
          "D3 循环对照（nonLoop=0）：播完置 sw=0xfffe 重抽；flag=1 入队被弹（depth 仍 1）；flag=3(bit1) 放行入队（depth=2）")


def run(install_root, dst):
    OUT.clear()
    COUNT[0] = COUNT[1] = 0
    game = os.path.join(install_root, "Game.dll")
    storm = os.path.join(install_root, "Storm.dll")
    war3 = os.path.join(install_root, "War3.exe")
    gb, sb, wb = m8.Bin(game), m8.Bin(storm), m8.Bin(war3)
    sec_a_identity(gb, sb, wb)
    r = m8.Rig(game, storm)
    r.TG = r.m.call(m8.F_GLUE_TABLE)[0]
    corp = m8.load_corpus(install_root)
    match_fn, tr_media = sec_b_q1a(gb, r, corp)
    sec_c_q1b(gb, r, corp, match_fn)
    sec_d_q1c(gb, r, tr_media, corp)
    secs.sec_q2(gb, r, corp, say, check, match_fn)
    secs.sec_q3(gb, r, install_root, say, check)
    secs.sec_q4(r, install_root, say, check)
    secs.sec_q5(gb, say, check)
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if COUNT[1] == 0 and dst:
        open(dst, "wb").write(text.encode("utf-8"))
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stdout.write(text if COUNT[1] == 0 else text + "\n断言有失败，摘要不落盘\n")
    return COUNT[1] == 0


def main():
    args = sys.argv[1:]
    default_root = os.path.normpath(os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone"))
    dst = None
    selftest = False
    root = default_root
    i = 0
    while i < len(args):
        if args[i] == "--selftest":
            selftest = True
            i += 1
        elif args[i] == "--write" and i + 1 < len(args):
            dst = args[i + 1]
            i += 2
        else:
            root = args[i]
            i += 1
    if selftest:
        # Also verify pure-Python reference self-consistency before full binary run
        assert ref_match_ce0([[0], [0, 6]], [6, 0], 0) == [1]
        assert ref_match_ce0([[0], [2]], [6, 0], 0) == []
    return 0 if run(root, dst) else 1


if __name__ == "__main__":
    sys.exit(main())
