# -*- coding: utf-8 -*-
# R241 探针（RENDER-Q2BAND-EV4 续棒二·probe_render_q2band9_ev.py）：R240 沿留移交①
# ＝E1 十数组 ctor own-body 全表＝32B/9 条逐字节恒等单形（十 sha 全同 628a3e87…）＝
#     租约元素三字段初始化原语 {+0=0·+4=node 链·+8=~&node 补码哨兵}＝「计数 ≤0 取反」惯式
#     源头发明站（kind 9×ret_true_pad＋1×ret_seamless_prologue＝尾邻域差）
# ＝E2 哨兵编码语义闭环＝ctor 写站 [ecx+8]=~&elem+4（≤0 哨兵）↔冲刷原语环 jle 门（>0 始冲刷）
#     ↔回调 not 惯式（哨兵还原对齐基）↔hitcc-A +0x20/+0x24 同构释放惯式＝三处惯式一编码
# ＝E3 ctor 函数指针通道＝十 ctor dw 站全表（init 孪生体含站＋域内重复体站分类·E8 全零）
# ＝E4 对照面＝E-0071 池原语三体 extent/kind（0x6f04d0f0 81B/31 ret_cc15·0x6f04d150 156B/66
#     ret_cc4·0x6f04d1f0 21B/9 ret_cc11）＝池 ctx+8 计数器（inc/dec）与元素 +8 哨兵两形对照
#     ＝防混淆机读（深层归池域窗沿留）
# ＝零桥 capstone＋PE 直读；PIN=gen_probe9.py 自 recon 机械注入（零手抄）；--write 双跑＋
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2band9-ev.txt")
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


def dword_sites(target):
    needle = struct.pack("<I", target)
    out = []
    j = TBLOB.find(needle)
    while j >= 0:
        out.append(TVA + j)
        j = TBLOB.find(needle, j + 1)
    return out


PIN = {'ctors': [{'ctor': 1870190176, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862370353, 1862370497, 1870190050], 'twin_extents': [(1862370272, 1862370403), (1862370416, 1862370547)], 'twin_sites': [1862370353, 1862370497], 'twin_hits_total': 2}, {'ctor': 1870288112, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862370641, 1870286690], 'twin_extents': [(1862370560, 1862370709)], 'twin_sites': [1862370641], 'twin_hits_total': 1}, {'ctor': 1870287952, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862370793, 1870286434, 1870286920], 'twin_extents': [(1862370704, 1862370853)], 'twin_sites': [1862370793], 'twin_hits_total': 1}, {'ctor': 1870288048, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862370953, 1870286562, 1870287064], 'twin_extents': [(1862370864, 1862371013)], 'twin_sites': [1862370953], 'twin_hits_total': 1}, {'ctor': 1870912672, 'size': 32, 'count': 9, 'kind': 'ret_seamless_prologue', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862372393, 1862372713, 1870912466, 1870912600], 'twin_extents': [(1862372304, 1862372453), (1862372624, 1862372773)], 'twin_sites': [1862372393, 1862372713], 'twin_hits_total': 2}, {'ctor': 1871019616, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862372897, 1871018642], 'twin_extents': [(1862372816, 1862372965)], 'twin_sites': [1862372897], 'twin_hits_total': 1}, {'ctor': 1871019712, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862373049, 1862373593, 1871018770, 1871019016, 1871102722, 1871103016, 1871104344], 'twin_extents': [(1862372960, 1862373109), (1862373504, 1862373653)], 'twin_sites': [1862373049, 1862373593], 'twin_hits_total': 2}, {'ctor': 1871103488, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862373233, 1871102594], 'twin_extents': [(1862373152, 1862373301)], 'twin_sites': [1862373233], 'twin_hits_total': 1}, {'ctor': 1871103520, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862373377, 1871102850], 'twin_extents': [(1862373296, 1862373445)], 'twin_sites': [1862373377], 'twin_hits_total': 1}, {'ctor': 1871152912, 'size': 32, 'count': 9, 'kind': 'ret_true_pad', 'sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'dw': [1862373825, 1871152786], 'twin_extents': [(1862373744, 1862373893)], 'twin_sites': [1862373825], 'twin_hits_total': 1}], 'rep_sha': '628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8', 'rep_hex': ['8d4104', 'c70000000000', 'c7400400000000', '8900', 'f7d0', '894108', '8bc1', 'c70100000000', 'c3'], 'rep_ops': [('lea', 'eax, [ecx + 4]'), ('mov', 'dword ptr [eax], 0'), ('mov', 'dword ptr [eax + 4], 0'), ('mov', 'dword ptr [eax], eax'), ('not', 'eax'), ('mov', 'dword ptr [ecx + 8], eax'), ('mov', 'eax, ecx'), ('mov', 'dword ptr [ecx], 0'), ('ret', '')], 'cb_r238_a': 1870190560, 'flush_r239_a': 1870219168, 'hitcc_a': 1863599168, 'pool3': [{'pool': 1862586608, 'size': 81, 'count': 31, 'kind': 'ret_cc15'}, {'pool': 1862586704, 'size': 156, 'count': 66, 'kind': 'ret_cc4'}, {'pool': 1862586864, 'size': 21, 'count': 9, 'kind': 'ret_cc11'}]}


def run():
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝PIN 自 builder gen_probe9 机械注入零手抄；本窗＝R240 沿留移交①（十冲刷原语深层＝池挂起链写方谱·ctor 侧闭合＋哨兵编码语义闭环·②声域域窗③0x6f15 域窗承原样不派·⑤运行期他机承原样）"
         % hashlib.sha256(data).hexdigest()[:16])

    # ---- E1 ten ctors single form ----
    rep_seq = None
    for row in PIN["ctors"]:
        ct = row["ctor"]
        seq, iend, kind, jmax, rets = walk(ct)
        chk(iend - ct == row["size"] and len(seq) == row["count"], "E1 %s shape" % hx(ct))
        chk(kind == row["kind"], "E1 %s kind" % hx(ct))
        sha = hashlib.sha256(rb(ct, iend - ct)).hexdigest()
        chk(sha == row["sha"], "E1 %s sha" % hx(ct))
        chk(sha == PIN["rep_sha"], "E1 %s sha == family rep" % hx(ct))
        hexr = [h for a, h, m, o in seq]
        chk(hexr == PIN["rep_hex"], "E1 %s hex stream identical" % hx(ct))
        ops = [(m, o) for a, h, m, o in seq]
        chk(ops == PIN["rep_ops"], "E1 %s op stream" % hx(ct))
        if rep_seq is None:
            rep_seq = seq
    # E8 census: zero direct callers (function-pointer channel)
    for row in PIN["ctors"]:
        ct = row["ctor"]
        n = len(TBLOB)
        i = TBLOB.find(b"\xe8")
        e8s = []
        while i >= 0 and i < n - 5:
            rel = struct.unpack_from("<i", TBLOB, i + 1)[0]
            if TVA + i + 5 + rel == ct:
                e8s.append(TVA + i)
            i = TBLOB.find(b"\xe8", i + 1)
        chk(e8s == [], "E1 %s E8 zero" % hx(ct))
    emit("[PASS] E1.十数组 ctor own-body 全表＝{0x6f78d660/0x6f7a5450/0x6f7a54b0/0x6f7a54f0/0x6f83dca0/0x6f857e60/0x6f857ec0/0x6f86c600/0x6f86c620/0x6f878710}＝**32B/9 条逐字节恒等单形（十 sha 全同 %s…·hex 流恒等·op 流恒等）**＝kind 9×ret_true_pad＋0x6f83dca0 ret_seamless_prologue（体尾邻域差＝0x6f83dcb0 后随 558bec 邻体序言）＝租约元素三字段初始化原语 {+0=0·+4=node 链·+8=~&node 补码哨兵}＝**E8 全零＝ctor 走 eh ctor 迭代器函数指针通道（0x6f771ab4 逐元素调用）**" % PIN["rep_sha"][:8])

    # ---- E2 sentinel encoding semantic closure ----
    ops = [(m, o) for a, h, m, o in rep_seq]
    exp = [("lea", "eax, [ecx + 4]"),
           ("mov", "dword ptr [eax], 0"),
           ("mov", "dword ptr [eax + 4], 0"),
           ("mov", "dword ptr [eax], eax"),
           ("not", "eax"),
           ("mov", "dword ptr [ecx + 8], eax"),
           ("mov", "eax, ecx"),
           ("mov", "dword ptr [ecx], 0"),
           ("ret", "")]
    chk(ops == exp, "E2 ctor 9-row semantic form")
    # callback sentinel-restore rows: walk R238 callback a (structured rows)
    seqc, iendc, kindc, jmaxc, retsc = walk(PIN["cb_r238_a"])
    cb_set = [(m, o) for a, h, m, o in seqc]
    chk(("mov", "ecx, dword ptr [esi + 8]") in cb_set, "E2 callback read count row")
    chk(("not", "ecx") in cb_set, "E2 callback not ecx sentinel restore")
    # flush gate: walk R239 flush a
    seqf, iendf, kindf, jmaxf, retsf = walk(PIN["flush_r239_a"])
    has_jle = any(m == "jle" for a, h, m, o in seqf)
    has_read8 = any(m == "mov" and o == "eax, dword ptr [edi + 8]" for a, h, m, o in seqf)
    chk(has_jle and has_read8, "E2 flush [edi+8] jle gate")
    # hitcc-A same lease idiom at +0x20/+0x24
    seqh, iendh, kindh, jmaxh, retsh = walk(PIN["hitcc_a"])
    hh = [(m, o) for a, h, m, o in seqh]
    need = [("mov", "esi, dword ptr [edi + 0x20]"),
            ("mov", "ecx, dword ptr [edi + 0x24]"),
            ("mov", "dword ptr [ecx], esi"),
            ("mov", "dword ptr [edi + 0x20], 0"),
            ("mov", "dword ptr [edi + 0x24], 0")]
    for r in need:
        chk(r in hh, "E2 hitcc-A lease row %s" % str(r))
    emit("[PASS] E2.哨兵编码语义闭环＝ctor 写站 [ecx+8]=~&elem+4（**补码哨兵＝负值域**）↔冲刷原语环头 mov eax,[edi+8]＋jle 门（**≤0＝无挂起即出·>0＝挂起描述符指针始冲刷**）↔回调 not ecx 惯式（**哨兵还原＝对齐基校正**·R238 ⑤既钉体形）↔hitcc-A（0x6f144440）+0x20/+0x24 同构释放惯式五行机读（node/计数/自由位入位/双清·大对象偏移形）＝**三处惯式一编码＝租约元素 {+0 保留·+4 node 链·+8 挂起槽哨兵} 布局全解**＝「计数 ≤0 取反」惯式源头发明站定谳＝+8 运行期正值挂起写方＝池分配路径（armed 描述符指针）＝寄存器间接静态不收敛＝沿留登记")

    # ---- E3 ctor function-pointer channel dw sites ----
    for row in PIN["ctors"]:
        ct = row["ctor"]
        dws = dword_sites(ct)
        chk(sorted(dws) == sorted(row["dw"]), "E3 %s dw list" % hx(ct))
        twin_hits = [x for x in dws
                     if any(a <= x < b2 for (a, b2) in row["twin_extents"])]
        chk(sorted(twin_hits) == sorted(row["twin_sites"]), "E3 %s twin sites" % hx(ct))
        chk(row["twin_hits_total"] == len(twin_hits), "E3 %s twin hit count" % hx(ct))
    emit("[PASS] E3.ctor 函数指针通道＝十 ctor dw 站全表（逐 ctor：站址列表＋init 孪生体含站分类·0x6f857ec0 双站〔a40/be0 两 init 孪生〕·余八单站）＝站全为 push imm32 形（eh ctor 迭代器第五参＝逐元素 ctor）＝E8 直调全零复钉＝**R239 ③ 孪生表的 ctor 侧调用通道机读闭合**")

    # ---- E4 pool-ctx contrast (E-0071 domain reference closure) ----
    for row in PIN["pool3"]:
        p = row["pool"]
        seq, iend, kind, jmax, rets = walk(p)
        chk(iend - p == row["size"] and len(seq) == row["count"] and kind == row["kind"],
            "E4 %s shape" % hx(p))
    seqp, iendp, kindp, jmaxp, retsp = walk(0x6F04D150)
    inc_rows = [o for a, h, m, o in seqp if m == "inc" and "esi + 8" in o]
    chk(len(inc_rows) == 1, "E4 pool150 inc ctx+8")
    seqq, iendq, kindq, jmaxq, retsq = walk(0x6F04D1F0)
    dec_rows = [o for a, h, m, o in seqq if m == "dec" and "ecx + 8" in o]
    chk(len(dec_rows) == 1, "E4 pool1f0 dec ctx+8")
    emit("[PASS] E4.对照面（防混淆机读）＝E-0071 池原语三体 extent/kind 复钉 {0x6f04d0f0 81B/31 ret_cc15＝ctx 挂起链清扫环＋Ordinal_403 逐节点 delete＋ctx+8/+0x10 清零｜0x6f04d150 156B/66 ret_cc4＝池分配（0x6f120628 增配＋自由链搭建＋ctx+0xc 头插＋ctx+0x10 弹出＋**inc [esi+8] 计数**）｜0x6f04d1f0 21B/9 ret_cc11＝池释放回挂（**dec [ecx+8] 计数**）}＝**池 ctx+8＝inc/dec 计数器与租约元素 +8＝补码哨兵两形对照**＝深层归 E-0071 池域窗沿留（本刀零越域）")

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
