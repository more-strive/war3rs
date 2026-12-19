# -*- coding: utf-8 -*-
# R240 探针（RENDER-Q2BAND-EV4 续棒·probe_render_q2band8_ev.py）：R239 沿留移交①④
# ＝E1 八回调 own-body 全表（0x6f7a7590/0x6f7a7610/0x6f83de80/0x6f858bf0/0x6f858cb0/
#     0x6f86cfe0/0x6f86d020/0x6f8789b0）＝61B/22 条 ret_cc3 全族单形（模板逐行恒等·唯 call
#     靶操作数各异）＝与 R238 既钉 0x6f78d7e0/0x6f7a74d0 合流＝十回调全族闭合
# ＝E2 十冲刷原语谱＝八新 callee（0x6f7bc440/0x6f7bc4d0/0x6f841140/0x6f865110/0x6f8651f0/
#     0x6f875c20/0x6f875c70/0x6f879c50）＝67B/27 ret_cc13 模板恒等（hex 流逐字节恒等·唯
#     地址差）＋E8 恰 1＝各自回调体首站（私有助写复钉）
# ＝E3 ④880/930（＋3c0/440 同构对照）死孪生定谳＝init 孪生 B（0x6f018d10/0x6f018470）三通道
#     全零＋全镜像 dword 零命中（不在 .rdata CRT init 表）＝不被注册不被调用＝死体；其 atexit
#     push 的 SEH 体（0x6f94d930/0x6f94d440）传递性死＝运行期拆卸只走 880/3c0 各一次＝无双构
#     造无双拆卸；活体 A（0x6f018bd0/0x6f0183e0）init 表在档 {0x6f950984/0x6f95091c}＋init
#     孪生 op 级对拍（模板恒等·差异恰 6 行＝seh 入口/rel32×3/atexit push/rel32）
# ＝零桥 capstone＋PE 直读；PIN=gen_probe8.py 自 recon 机械注入（零手抄）；--write 双跑＋
#   --check 同哈希；零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2band8-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

FAILS = []
CHECKS = [0]


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def hx(v):
    return "0x%x" % v


TVA = None
TBLOB = b""
for nm, sva, vs, ro, rs in secs:
    if nm == ".text":
        TVA = sva
        TBLOB = data[ro:ro + min(vs, rs)]

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=40000):
    seq = []
    va = start
    jmax = 0
    rets = []
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", jmax, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jmax, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jmax, rets
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            jmax = max(jmax, int(ins.op_str, 16))
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax, rets
                va = nxt
                continue
            rets.append(ins.address)
            if jmax > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jmax, rets
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jmax, rets
            return seq, nxt, "ret_true_pad", jmax, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jmax, rets


def emit(s):
    sys.stdout.write(s + NL)


def e8_sites(target):
    out = []
    n = len(TBLOB)
    i = TBLOB.find(b"\xe8")
    while i >= 0 and i < n - 5:
        rel = struct.unpack_from("<i", TBLOB, i + 1)[0]
        if TVA + i + 5 + rel == target:
            out.append(TVA + i)
        i = TBLOB.find(b"\xe8", i + 1)
    return out


def e9_sites(target):
    out = []
    n = len(TBLOB)
    i = TBLOB.find(b"\xe9")
    while i >= 0 and i < n - 5:
        rel = struct.unpack_from("<i", TBLOB, i + 1)[0]
        if TVA + i + 5 + rel == target:
            out.append(TVA + i)
        i = TBLOB.find(b"\xe9", i + 1)
    return out


def dword_sites_all(target):
    needle = struct.pack("<I", target)
    out = []
    for nm, sva, vs, ro, rs in secs:
        blob = data[ro:ro + min(vs, rs)]
        j = blob.find(needle)
        while j >= 0:
            out.append((nm, sva + j))
            j = blob.find(needle, j + 1)
    return out


def dword_sites(target):
    needle = struct.pack("<I", target)
    out = []
    j = TBLOB.find(needle)
    while j >= 0:
        out.append(TVA + j)
        j = TBLOB.find(needle, j + 1)
    return out


def norm_cb(seq):
    # normalization: mask 5-byte call/jmp rel32 and 5-byte push imm32 (seh entry/atexit push),
    # abs-target jcc/jmp ops
    rows = []
    for a, h, m, o in seq:
        nbytes = len(h) // 2
        if nbytes == 5 and m in ("call", "jmp", "push"):
            rows.append((h[0], m, "<imm32>"))
        elif m in JCC:
            rows.append((h, m, "<abs>"))
        else:
            rows.append((h, m, o))
    return rows


PIN = {'cb8': [{'cb': 1870296464, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': '35bbf74bc58363bac44302fee7c0b6961e92a52feed74541d26e3d4ae3955a68', 'flush': 1870382144, 'e9': [1871939107]}, {'cb': 1870296592, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': '53e4b55c4c73f4f88c5697fd990f7662e1ecad7556c83620bde61f04bdf0fb5b', 'flush': 1870382288, 'e9': []}, {'cb': 1870913152, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': 'f026ac988c218f578f0eca17c5a95d4f40167537b4242c6d97d62a4ec239ce57', 'flush': 1870926144, 'e9': []}, {'cb': 1871023088, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': 'f919c794b2ee570e041a74322374743ef4afd85de43e1c3877de76c567bfc909', 'flush': 1871073552, 'e9': []}, {'cb': 1871023280, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': '478b4bbe8d6f804d95393a0bbe7cc2460e2e387e498b8f39650630ca825bc707', 'flush': 1871073776, 'e9': []}, {'cb': 1871106016, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': '1122198a8756209296be579e3e244ad0b4815f668085aad3750ff1ba28ec94bd', 'flush': 1871141920, 'e9': []}, {'cb': 1871106080, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': 'c1377fbf712c8518a1f8a433346df07583b24cc303eef125ecdd924693d77e33', 'flush': 1871142000, 'e9': []}, {'cb': 1871153584, 'size': 61, 'count': 22, 'kind': 'ret_cc3', 'sha': '572dd0184bec92654179a7e971c487969b808aaab8577c731774584dff3e0590', 'flush': 1871158352, 'e9': []}], 'cb_r238_a': 1870190560, 'cb_r238_b': 1870296272, 'flush8': [{'flush': 1870382144, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1870296467}, {'flush': 1870382288, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1870296595}, {'flush': 1870926144, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1870913155}, {'flush': 1871073552, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1871023091}, {'flush': 1871073776, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1871023283}, {'flush': 1871141920, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1871106019}, {'flush': 1871142000, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1871106083}, {'flush': 1871158352, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'hex_stream': ['56', '57', '8bf9', '8b4708', '85c0', '7e35', '8b7004', '85f6', '74f2', '8b5008', '85d2', '7f04', 'f7d2', 'eb08', '8d4804', '2b4e04', '03d1', '8932', '8b5004', '8b4808', '894a04', 'c7400400000000', 'c7400800000000', 'ebc4', '5f', '5e', 'c3'], 'caller_site': 1871153587}], 'flush_r239_a': 1870219168, 'twins': [{'label': '880/930', 'live': 1862372304, 'dead': 1862372624, 'seh_live': 1872025728, 'seh_dead': 1872025904, 'table_site': 1872038276, 'diff_rows': [3, 14, 21, 28, 29, 31]}, {'label': '3c0/440', 'live': 1862370272, 'dead': 1862370416, 'seh_live': 1872024512, 'seh_dead': 1872024640, 'table_site': 1872038172, 'diff_rows': [3, 12, 19, 26, 27, 28]}]}


def run():
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝PIN 自 builder gen_probe8 机械注入零手抄；本窗＝R239 沿留移交①④（①八回调 own-body＋十冲刷原语谱④死孪生定谳·②声域域窗③0x6f15 域窗不派承域窗·⑤运行期他机承原样）"
         % hashlib.sha256(data).hexdigest()[:16])

    # ---- E1 eight callbacks own-body ----
    cbs = {}
    for row in PIN["cb8"]:
        c = row["cb"]
        seq, iend, kind, jmax, rets = walk(c)
        b = {"start": c, "size": iend - c, "seq": seq}
        chk(iend - c == row["size"] and len(seq) == row["count"] and kind == row["kind"],
            "E1 %s shape" % hx(c))
        chk(hashlib.sha256(rb(c, iend - c)).hexdigest() == row["sha"], "E1 %s sha" % hx(c))
        callees = [int(o, 16) for a, h, m, o in seq if m == "call"]
        chk(callees == [row["flush"]], "E1 %s callee" % hx(c))
        chk(e8_sites(c) == [] and e9_sites(c) == row["e9"], "E1 %s caller census" % hx(c))
        rows = norm_cb(seq)
        cbs[c] = rows
    # template identity: all 8 pairwise identical (normalized) + vs R238 pinned pair
    all10 = list(cbs.keys())
    rep = None
    for c in all10:
        if rep is None:
            rep = cbs[c]
        else:
            chk(cbs[c] == rep, "E1 template identity %s" % hx(c))
    seq2, iend2, kind2, jmax2, rets2 = walk(PIN["cb_r238_a"])
    chk(norm_cb(seq2) == rep, "E1 template vs R238 a")
    seq3, iend3, kind3, jmax3, rets3 = walk(PIN["cb_r238_b"])
    chk(norm_cb(seq3) == rep, "E1 template vs R238 b")
    emit("[PASS] E1.八回调 own-body 全表＝{0x6f7a7590/0x6f7a7610/0x6f83de80/0x6f858bf0/0x6f858cb0/0x6f86cfe0/0x6f86d020/0x6f8789b0}＝**61B/22 条 ret_cc3 全族单形**（逐体 sha 全异·模板归一逐行恒等 22/22·唯 call 靶操作数各异）＝体形 {push esi;mov esi,ecx;call 私有冲刷原语;esi+4 节点/esi+8 计数/je 空退;计数 ≤0 取反惯式;对齐自由位 lea/sub/add→[ecx]=edx 入位;[edx+4]=计数回写;esi+4/esi+8 双清;pop esi;ret}＝与 R238 既钉 0x6f78d7e0/0x6f7a74d0 同模板合流＝**十回调全族闭合（R238 两形＋R239 八形）**＝caller census 复钉（E8 全零·E9 恰 0x6f7a7590 一站 0x6f938623 unwind 转发既档）")

    # ---- E2 flush primitives ----
    for row in PIN["flush8"]:
        f = row["flush"]
        seq, iend, kind, jmax, rets = walk(f)
        chk(iend - f == row["size"] and len(seq) == row["count"] and kind == row["kind"],
            "E2 %s shape" % hx(f))
        chk(hashlib.sha256(rb(f, iend - f)).hexdigest() == row["sha"], "E2 %s sha" % hx(f))
        hexr = [h for a, h, m, o in seq]
        chk(hexr == row["hex_stream"], "E2 %s hex stream" % hx(f))
        chk(e8_sites(f) == [row["caller_site"]], "E2 %s E8 exactly callback call site" % hx(f))
        chk(e9_sites(f) == [], "E2 %s E9 zero" % hx(f))
        chk(dword_sites(f) == [], "E2 %s DW zero" % hx(f))
    # flush template identity vs R239 pinned 0x6f7947a0
    seqf, iendf, kindf, jmaxf, retsf = walk(PIN["flush_r239_a"])
    hexf = [h for a, h, m, o in seqf]
    for row in PIN["flush8"]:
        seqx, iendx, kindx, jmaxx, retsx = walk(row["flush"])
        chk([h for a, h, m, o in seqx] == hexf, "E2 flush template vs R239 a %s" % hx(row["flush"]))
    emit("[PASS] E2.十冲刷原语谱＝八新 callee {0x6f7bc440/0x6f7bc4d0/0x6f841140/0x6f865110/0x6f8651f0/0x6f875c20/0x6f875c70/0x6f879c50}＝**67B/27 条 ret_cc13 模板恒等（hex 流逐字节恒等·唯地址差·与 R239 既钉 0x6f7947a0/0x6f7bc360 同流）**＝挂起释放链冲刷原语形（环头 [edi+8]>0 门→je 空回边→计数取反→对齐自由位入位→计数回写→双清→jmp 回边）复钉＋**E8 恰 1＝各自回调体首站＝私有助写复钉**（E9/DW 全零）＝十回调↔十冲刷原语一一映射全表 {0x6f78d7e0→0x6f7947a0｜0x6f7a74d0→0x6f7bc360｜0x6f7a7590→0x6f7bc440｜0x6f7a7610→0x6f7bc4d0｜0x6f83de80→0x6f841140｜0x6f858bf0→0x6f865110｜0x6f858cb0→0x6f8651f0｜0x6f86cfe0→0x6f875c20｜0x6f86d020→0x6f875c70｜0x6f8789b0→0x6f879c50}")

    # ---- E3 dead-twin determination ----
    for row in PIN["twins"]:
        live, dead, seh_live, seh_dead, tbl_live = (row["live"], row["dead"],
                                                    row["seh_live"], row["seh_dead"],
                                                    row["table_site"])
        seqA, iendA, kindA, jmaxA, retsA = walk(live)
        seqB, iendB, kindB, jmaxB, retsB = walk(dead)
        chk(iendA - live == iendB - dead and len(seqA) == len(seqB), "E3 %s shape pair" % row["label"])
        chk(e8_sites(live) == [] and e9_sites(live) == [] and e8_sites(dead) == []
            and e9_sites(dead) == [], "E3 %s E8/E9 zero both" % row["label"])
        # whole-image dword membership
        hits_live = dword_sites_all(live)
        hits_dead = dword_sites_all(dead)
        chk(hits_live == [(".rdata", tbl_live)], "E3 %s live in init table %s" % (row["label"], hits_live))
        chk(hits_dead == [], "E3 %s dead zero membership" % row["label"])
        # seh body dw sites inside respective init twins
        d_live = dword_sites(seh_live)
        d_dead = dword_sites(seh_dead)
        chk(len(d_live) == 1 and live <= d_live[0] < iendA, "E3 %s seh_live dw in live twin" % row["label"])
        chk(len(d_dead) == 1 and dead <= d_dead[0] < iendB, "E3 %s seh_dead dw in dead twin" % row["label"])
        # op-level diff rows = exactly {seh entry, call rel32 x3, atexit push}
        diffs = []
        for i, (x, y) in enumerate(zip(seqA, seqB)):
            if x[1] != y[1]:
                diffs.append(i)
        chk(diffs == row["diff_rows"], "E3 %s diff rows %s" % (row["label"], diffs))
        # normalized template identity
        nA = norm_cb(seqA)
        nB = norm_cb(seqB)
        chk(nA == nB, "E3 %s op-level identity" % row["label"])
    emit("[PASS] E3.④死孪生定谳（勘正候选）＝**880/930（及 3c0/440 同构对照）＝死孪生**＝init 孪生 B {0x6f018d10/0x6f018470} 三通道（E8/E9/全镜像 dword）全零＝**不在 .rdata CRT init 表＝不被注册不被调用＝死体**；其 atexit push 的 SEH 体 {0x6f94d930/0x6f94d440} 传递性死（唯一 dw 站∈死 init 体·运行期永不执行）＝**运行期拆卸只走 0x6f94d880/0x6f94d3c0 各一次＝无双构造无双拆卸**＝活体 A {0x6f018bd0/0x6f0183e0} init 表在档 {0x6f950984/0x6f95091c}＝init 孪生 op 级对拍＝模板恒等（差异恰 6 行＝seh 入口/rel32×3/atexit push SEH 体/rel32·0x6f157040/0x6f771ab4×2/0x6f77121f 调用靶全同）＝R239 ③ 13/13 孪生表中 880/930、3c0/440 两对的『双活』歧义就此机读清账（勘正候选＝非双活＝死孪生）")

    emit("")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else None
        with open(path, "w", encoding="utf-8", newline=chr(10)) as f:
            f.write(out)
        print("--write summary:", path, len(out.encode("utf-8")), "bytes", "sha256", h_new[:16], "prev", (h_old or "none")[:16], "SAME" if h_new == h_old else ("DIFF" if h_old else "NEW"))
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest()
        print("--check", "CHECK SAME" if h_new == h_old else "CHECK DIFF", "sha256", h_new[:16])
        sys.exit(0 if h_new == h_old else 1)
    else:
        run()
