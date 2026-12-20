# -*- coding: utf-8 -*-
# AUDIO-STUBUP-EV 探针（audio 台账轮 101·probe_audio_stubup_ev.py）：e0291 轮 99 沿留①
# ＝S0 基线＋轮 96/99 既档锚 import 复用零手抄（import probe_audio_pooldeep_ev 走 PIN 链）
# ＝S1 形 D 桩 0x6f16ea3d 体 11B/3 ret_cc8 逐句＋前 9B push 前缀/后 8B cc
# ＝S2 桩面全通道零普查＝E8 0/E9 0/dw 全文件 0/rel8+jcc32 0
# ＝S3 宿主岛 F [0x6f16ea10,0x6f16ea48) 56B/15 ret_cc8 逐句＝三 TSHashTable 族清链
#   {0x6fbe37b0→0x6f16f5f0/0x6fbe37d8→0x6f16f710/0x6fbe3788→0x6f16f680}＋池 drain 尾块
#   {push 1; push -2; push 0x6fb810a8; mov ecx,0x6fbe3a10; call d0f0}＋ret
# ＝S4 F 入口普查＝E8 恰 1 站 0x6f145cc1/E9 0/dw 0/全 interior 0/rel8 2 raw 全非指令边界
# ＝S5 noin 机理＝前置缝邻体 0x6f16e9f0 E9 尾跳（walk 停 0x6f16ea0b→0x6f16f420·缝接逻辑
#   函数 201B/52 仅缝跳入口）＋缝链 body_facts 跨 F
# ＝S6 对 F 入口 walk 的 k=13 嵌体形 replay（win3→tag 0x6fb810a8 NODENAMECOUNT 静态解析）
# ＝S7 同池孤置死桩两件＝直呼桩 0x6f16d240（15B/5 ret_cc1）＋复合桩 0x6f16d350（20B/6
#   ret_cc12）·E8/E9/dw/rel8 全通道零
# ＝S8 轮 99 spec join＝band 0x6f16 三站三宿主逐位＋两常规站 win3 tag 复合＋band 0x6f14 h4s5
# ＝S9 池生命周期＝注册桩 0x6f005100（注记八注册形）＋dtor thunk 0x6f945550 10B 尾跳→空 dtor
#   0x6f04d0e0（轮 99 勘正④ join·dw 恰 1）＋d1f0 0x6f04d1f0 21B put-back＋alloc 0x6f04d150
#   156B＋生产包装两体 {0x6f16f7a0/0x6f16f870}
# ＝S10 上游链＝island A [0x6f145a60,0x6f145d36) 726B/206（E8 恰 1 站 0x6f33d4f8·自持 2 站
#   {SNDOBJECT 池 978/SOUNDIDHASH 池 98c}·spec join）←anchor 0x6f33d380 1181B/311（轮 99 既档
#   锚宿主·自持 3 站 spec join·E8 [0x6f2980db]＋E9 [0x6f029706]＝面边界）
# ＝S11 死桩族纹理＝三 8B 清链包装桩/0x6f16bf83/farm 0x6f945783 全零引用＋清链体 caller 三表
#   ＋RTTI 名 6 件＋BSS 空读 4 件
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-stubup-ev-r101/pins.py 自 Game.dll 机械读数注入零手抄；
#   --write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_pooldeep_ev as R99  # noqa: E402  模块级零副作用＝R96 PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-stubup-ev.txt")
NL = chr(10)

R96 = R99.R96
data, base, secs = R96.data, R96.base, R96.secs
md = R96.md
rb = R96.rb
cstr = R96.cstr
IDX8 = R96.IDX8
IDX9 = R96.IDX9
SPEC = R96.PIN["d0f0_spec"]
STATIONS = SPEC["stations"]

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def hx(v):
    return "0x%08x" % v


def emit(s):
    OUT.append(s)


def dwfind_all(target):
    tb = struct.pack("<I", target)
    out = []
    i = data.find(tb)
    while i >= 0:
        out.append(i)
        i = data.find(tb, i + 1)
    return out


def rel_scan(lo, hi):
    TEXT = next(s for s in secs if s[0] == ".text")
    TVA, TROFF, TRSZ = TEXT[1], TEXT[3], TEXT[4]
    T0 = TVA - base
    TB = data[TROFF:TROFF + TRSZ]
    out = []
    i = 0
    while i + 2 <= len(TB):
        op = TB[i]
        if op == 0xEB or 0x70 <= op <= 0x7F:
            t = TVA + i + 2 + struct.unpack_from("<b", TB, i + 1)[0]
            if lo <= t < hi:
                out.append(base + T0 + i)
        i += 1
    i = 0
    while i + 6 <= len(TB):
        if TB[i] == 0x0F and 0x80 <= TB[i + 1] <= 0x8F:
            t = TVA + i + 6 + struct.unpack_from("<i", TB, i + 1)[0]
            if lo <= t < hi:
                out.append(base + T0 + i)
        i += 1
    return out


def boundaries(start, end):
    va = start
    bs = set()
    while va < end:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            va += 1
            continue
        ins = next(md.disasm(b, va))
        bs.add(va)
        va += ins.size
    return bs


STUB = 0x6F16EA3D
HANDLE = 0x6FBE3A10


def run():
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 96/99 既档锚 import 复用零手抄")

    # ---- S1 桩体 ----
    bf = R96.body_facts(STUB)
    chk(bf["start"] == STUB and bf["iend"] == 0x6F16EA48 and bf["size"] == 11
        and bf["count"] == 3 and bf["kind"] == "ret_cc8", "S1 stub extent")
    chk(bf["sha256"] == "56b16fd532953d46daf476ff8dd127f54b328d067616df43c62dd32ae6e7105c",
        "S1 stub sha")
    chk(bf["pre_cc"] == 0, "S1 stub pre_cc 0")
    pre16 = rb(STUB - 16, 16)
    chk(pre16[-9:] == bytes.fromhex("6a016afe68a810b86f"), "S1 stub pre push{1,-2,TAG} prefix")
    chk(rb(0x6F16EA48, 8) == b"\xcc" * 8, "S1 stub post cc x8")
    seq = {a: (m, o) for a, h, m, o in bf["seq"]}
    chk(seq[STUB] == ("mov", "ecx, 0x6fbe3a10"), "S1 mov ecx handle")
    chk(seq[0x6F16EA42] == ("call", "0x6f04d0f0"), "S1 call d0f0")
    chk(seq[0x6F16EA47] == ("ret", ""), "S1 ret")
    emit("[S1] 形 D 桩 0x6f16ea3d 体机读＝[0x6f16ea3d,0x6f16ea48) 11B/3 ret_cc8 pre_cc0 "
         "sha 56b16fd5…7105c＝mov ecx,0x6fbe3a10; call 0x6f04d0f0; ret＋前 9B push{1,-2,"
         ".?AUNODENAMECOUNT@@} 前缀＋后 8B cc 垫")

    # ---- S2 桩面全通道零 ----
    chk(IDX8.get(STUB, []) == [], "S2 stub E8 0")
    chk(IDX9.get(STUB, []) == [], "S2 stub E9 0")
    chk(dwfind_all(STUB) == [], "S2 stub dw wholefile 0")
    chk(rel_scan(STUB, 0x6F16EA48) == [], "S2 stub rel8/jcc32 0")
    emit("[S2] 桩面全通道零普查＝E8 0＋E9 0＋dw 全文件 0＋rel8/jcc32 短跳 0＝函数指针表/尾跳"
         "引用双通道零＝非独立进入目标")

    # ---- S3 F 岛体 ----
    bF = R96.body_facts(0x6F16EA10)
    chk(bF["start"] == 0x6F16EA10 and bF["iend"] == 0x6F16EA48 and bF["size"] == 56
        and bF["count"] == 15 and bF["kind"] == "ret_cc8" and bF["pre_cc"] == 0, "S3 F extent")
    chk(bF["sha256"] == "c261fb0361b9b25b27c121a4839ea900c438f84f848fae3aeb97c946616ad337",
        "S3 F sha")
    fseq = {a: (m, o) for a, h, m, o in bF["seq"]}
    chk(fseq[0x6F16EA10] == ("push", "0") and fseq[0x6F16EA12] == ("mov", "ecx, 0x6fbe37b0")
        and fseq[0x6F16EA17] == ("call", "0x6f16f5f0"), "S3 clear1")
    chk(fseq[0x6F16EA1C] == ("push", "0") and fseq[0x6F16EA1E] == ("mov", "ecx, 0x6fbe37d8")
        and fseq[0x6F16EA23] == ("call", "0x6f16f710"), "S3 clear2")
    chk(fseq[0x6F16EA28] == ("push", "0") and fseq[0x6F16EA2A] == ("mov", "ecx, 0x6fbe3788")
        and fseq[0x6F16EA2F] == ("call", "0x6f16f680"), "S3 clear3")
    chk(fseq[0x6F16EA34] == ("push", "1") and fseq[0x6F16EA36] == ("push", "-2")
        and fseq[0x6F16EA38] == ("push", "0x6fb810a8"), "S3 drain pushes")
    chk(fseq[0x6F16EA3D] == ("mov", "ecx, 0x6fbe3a10")
        and fseq[0x6F16EA42] == ("call", "0x6f04d0f0")
        and fseq[0x6F16EA47] == ("ret", ""), "S3 drain tail")
    emit("[S3] 宿主岛 F＝[0x6f16ea10,0x6f16ea48) 56B/15 ret_cc8 pre_cc0 sha c261fb03…d337＝"
         "三 TSHashTable 族清链 {0x6fbe37b0→0x6f16f5f0/0x6fbe37d8→0x6f16f710/"
         "0x6fbe3788→0x6f16f680·各 push 0}＋池 drain 尾块 {push 1; push -2; push "
         "0x6fb810a8; mov ecx,0x6fbe3a10; call d0f0}＋ret＝NODENAMECOUNT 子系统 teardown 序列")

    # ---- S4 F 入口普查 ----
    chk(IDX8.get(0x6F16EA10, []) == [0x6F145CC1], "S4 F E8 == [0x6f145cc1]")
    chk(IDX9.get(0x6F16EA10, []) == [], "S4 F E9 0")
    chk(dwfind_all(0x6F16EA10) == [], "S4 F dw 0")
    inter = [va for va in range(0x6F16EA11, 0x6F16EA48)
             if IDX8.get(va, []) or IDX9.get(va, []) or dwfind_all(va)]
    chk(inter == [], "S4 F interior 0")
    relF = rel_scan(0x6F16EA10, 0x6F16EA48)
    chk(relF == [0x6F16EA01, 0x6F16EA8C], "S4 F rel8 raw 2")
    bounds = boundaries(0x6F16E9F0, 0x6F16EA48) | boundaries(0x6F16EA50, 0x6F16EA90)
    chk(all(s not in bounds for s in relF), "S4 F rel8 both non-boundary")
    emit("[S4] F 入口普查＝E8 恰 1 站 0x6f145cc1（直呼通道·非间接）＋E9 0＋dw 全文件 0＋"
         "F 全 interior 地址 35 个零引用＋rel8/jcc32 raw 2 站 {0x6f16ea01/0x6f16ea8c} 全为"
         "操作数字节假阳性（边界集合机验非指令起点）＝桩地址与其宿主岛零间接通道")

    # ---- S5 noin 机理 ----
    wl = R99.walk_lin(0x6F16E9F0)
    chk(len(wl) == 10 and wl[-1][0] == 0x6F16EA0B, "S5 walk_lin stops at 0x6f16ea0b")
    chk(wl[-1][2] == "jmp" and wl[-1][3] == "0x6f16f420", "S5 E9 tail target 0x6f16f420")
    bT = R96.body_facts(0x6F16F420)
    chk(bT["size"] == 201 and bT["count"] == 52 and bT["kind"] == "ret_cc7", "S5 f420 extent")
    chk(IDX8.get(0x6F16F420, []) == [] and IDX9.get(0x6F16F420, []) == [0x6F16EA0B]
        and dwfind_all(0x6F16F420) == [], "S5 f420 seam-only entry")
    bC = R96.body_facts(0x6F16E9F0)
    chk(bC["iend"] == 0x6F16EA48 and bC["size"] == 88, "S5 seam chain spans F")
    emit("[S5] noin 机理机读＝前置缝邻体 0x6f16e9f0 体 walk 停 E9 尾跳 0x6f16ea0b→0x6f16f420"
         "（缝接逻辑函数 201B/52 ret_cc7·E8 0＋E9 仅缝跳＋dw 0＝尾跳独占入口）＝轮 99 spec "
         "宿主归容 0x6f16e9f0 为线性回扫宿主跨缝（缝链 body_facts [e9f0,ea48) 88B 含 F）＝"
         "形 D『例外』实为 E9 缝伪影")

    # ---- S6 对 F 入口 walk 的 k=13 replay ----
    seqF = R99.walk_lin(0x6F16EA10)
    ai = {a: k for k, (a, h, m, o) in enumerate(seqF)}
    k = ai.get(0x6F16EA42)
    chk(k == 13, "S6 station index k==13")
    ps = R99.win3(seqF, k)
    t = R99.pval(ps[2]) if len(ps) == 3 else None
    chk(ps == ["1", "-2", "0x6fb810a8"], "S6 win3 [1,-2,TAG]")
    chk(t == 0x6FB810A8 and cstr(t) == ".?AUNODENAMECOUNT@@", "S6 tag NODENAMECOUNT")
    emit("[S6] 对 F 入口 walk 的形 D 站 replay＝站 0x6f16ea42 索引 k=13（嵌体形）＋win3＝"
         "[1,-2,TAG]→tag 0x6fb810a8 .?AUNODENAMECOUNT@@ 静态解析＝tag 非『栈参透传自上游』"
         "（常量 push 在 F 体内）＝轮 99 事实③『上游间接通道〔函数指针/尾跳引用〕·栈参透传"
         "自上游』读法精化（勘正候选·历史节原文不回改）")

    # ---- S7 同池孤置死桩两件 ----
    b1 = R96.body_facts(0x6F16D240)
    chk(b1["size"] == 15 and b1["count"] == 5 and b1["kind"] == "ret_cc1"
        and b1["pre_cc"] == 10, "S7 d240 extent")
    chk(b1["sha256"] == "7fd61ecaece66a153ce65b7b84f4a96794058c54d3425d443bb48e6880d081ce",
        "S7 d240 sha")
    s1 = {a: (m, o) for a, h, m, o in b1["seq"]}
    chk(s1[0x6F16D240] == ("push", "1") and s1[0x6F16D242] == ("push", "-2")
        and s1[0x6F16D244] == ("push", "0x6fb810a8")
        and s1[0x6F16D249] == ("call", "0x6f04d0f0")
        and s1[0x6F16D24E] == ("ret", ""), "S7 d240 seq")
    b2 = R96.body_facts(0x6F16D350)
    chk(b2["size"] == 20 and b2["count"] == 6 and b2["kind"] == "ret_cc12"
        and b2["pre_cc"] == 2, "S7 d350 extent")
    chk(b2["sha256"] == "3fed0457296b296ea6df334b53a6f0d8f25dceeb18b715311c0722251c2d5fbb",
        "S7 d350 sha")
    s2 = {a: (m, o) for a, h, m, o in b2["seq"]}
    chk(s2[0x6F16D350] == ("push", "1") and s2[0x6F16D352] == ("push", "-2")
        and s2[0x6F16D354] == ("push", "0x6fb810a8")
        and s2[0x6F16D359] == ("mov", "ecx, 0x6fbe3a10")
        and s2[0x6F16D35E] == ("call", "0x6f04d0f0")
        and s2[0x6F16D363] == ("ret", ""), "S7 d350 seq")
    chk(IDX8.get(0x6F16D240, []) == [] and IDX9.get(0x6F16D240, []) == []
        and dwfind_all(0x6F16D240) == [], "S7 d240 channels 0")
    chk(IDX8.get(0x6F16D350, []) == [] and IDX9.get(0x6F16D350, []) == []
        and dwfind_all(0x6F16D350) == [], "S7 d350 channels 0")
    chk(rel_scan(0x6F16D240, 0x6F16D24F) == [], "S7 d240 rel8 0")
    chk(rel_scan(0x6F16D350, 0x6F16D364) == [], "S7 d350 rel8 0")
    emit("[S7] 同池 drain 三站族全谱＝直呼桩 0x6f16d240（15B/5 ret_cc1 pre_cc10 sha "
         "7fd61eca…81ce·零 caller）＋复合桩 0x6f16d350（20B/6 ret_cc12 pre_cc2 sha "
         "3fed0457…5fbb·零 caller）＋F 尾块站（活链·S4）＝两死桩 {mov ecx 前直呼/"
         "20B 自含复合} E8/E9/dw/rel8 全通道零＝R236『未入表副本』死桩形池域变体"
         "（死代码候选·不发明运行期结论·承运行期他机）＝轮 99『每池恰 2 drain 站』主模式"
         "例外族（本池 3 站·2 死 1 活）")

    # ---- S8 spec join ----
    chk(STATIONS.get("0x6f16d240") == [0x6F16D249]
        and STATIONS.get("0x6f16d350") == [0x6F16D35E]
        and STATIONS.get("0x6f16e9f0") == [0x6F16EA42], "S8 band16 spec join")
    h16 = [hh for hh in STATIONS if hh.startswith("0x6f16")]
    chk(sorted(h16) == ["0x6f16d240", "0x6f16d350", "0x6f16e9f0"], "S8 band16 3 hosts")
    seqA = R99.walk_lin(0x6F16D240)
    aiA = {a: k for k, (a, h, m, o) in enumerate(seqA)}
    psA = R99.win3(seqA, aiA[0x6F16D249])
    seqB = R99.walk_lin(0x6F16D350)
    aiB = {a: k for k, (a, h, m, o) in enumerate(seqB)}
    psB = R99.win3(seqB, aiB[0x6F16D35E])
    chk(R99.pval(psA[2]) == 0x6FB810A8 and R99.pval(psB[2]) == 0x6FB810A8,
        "S8 both regular stations tag NODENAMECOUNT")
    band14 = {hh: len(sites) for hh, sites in STATIONS.items() if hh.startswith("0x6f14")}
    chk(band14 == {"0x6f1413a0": 1, "0x6f141480": 1, "0x6f1414b0": 1, "0x6f145a60": 2},
        "S8 band14 h4s5 join")
    emit("[S8] 轮 99 spec join＝band 0x6f16 三宿主三站逐位 {0x6f16d240:[0x6f16d249]/"
         "0x6f16d350:[0x6f16d35e]/0x6f16e9f0:[0x6f16ea42]}＋两常规站 win3 tag 复合 "
         ".?AUNODENAMECOUNT@@（k=3 直呼形/k=4 嵌体形）＋band 0x6f14 h4s5 join "
         "{0x6f145a60 两站}＝引用即闭＋live 复核")

    # ---- S9 池生命周期 ----
    seqR, _, _, _ = R96.walk(0x6F005100)
    rmap = {a: (m, o) for a, h, m, o in seqR}
    chk(len(seqR) == 8 and rmap[0x6F005100] == ("push", "0x20")
        and rmap[0x6F005102] == ("push", "0x1c")
        and rmap[0x6F005104] == ("mov", "ecx, 0x6fbe3a10")
        and rmap[0x6F005109] == ("call", "0x6f04d0a0"), "S9 reg ctor block")
    chk(rmap[0x6F00510E] == ("push", "0x6f945550")
        and rmap[0x6F005113] == ("call", "0x6f77121f")
        and rmap[0x6F005118] == ("pop", "ecx") and rmap[0x6F005119] == ("ret", ""),
        "S9 reg atexit block")
    th = rb(0x6F945550, 10)
    chk(th == bytes.fromhex("b9103abe6fe9867b70ff"), "S9 dtor thunk bytes")
    ins = next(md.disasm(rb(0x6F945555, 16), 0x6F945555))
    jt = 0x6F94555A + struct.unpack_from("<i", rb(0x6F945556, 4), 0)[0]
    chk(ins.mnemonic == "jmp" and jt == 0x6F04D0E0, "S9 dtor thunk jmp target d0e0")
    chk(rb(0x6F04D0E0, 1) == b"\xc3", "S9 d0e0 bare ret join")
    thdw = dwfind_all(0x6F945550)
    thdwva = []
    for o in thdw:
        for nm, va0, vs, ro, rs in secs:
            if ro <= o < ro + max(vs, rs):
                thdwva.append(va0 + (o - ro))
                break
    chk(thdwva == [0x6F00510F], "S9 dtor thunk dw == [0x6f00510f] registration only")
    chk(0x6F944278 <= 0x6F945550 < 0x6F94DE9A, "S9 thunk in farm extent")
    bD = R96.body_facts(0x6F04D1F0)
    chk(bD["size"] == 21 and bD["count"] == 9 and bD["kind"] == "ret_cc11"
        and bD["sha256"] == "1727aa9ff8eaf1bfa0490cf974bf748651cc11b9106e2413f8f3f20aa352b394",
        "S9 d1f0 extent")
    seqD, _, _, _ = R96.walk(0x6F04D1F0)
    dmap = {a: (m, o) for a, h, m, o in seqD}
    chk(dmap[0x6F04D1F3] == ("mov", "edx, dword ptr [ebp + 8]")
        and dmap[0x6F04D1F6] == ("mov", "eax, dword ptr [ecx + 0x10]")
        and dmap[0x6F04D1FB] == ("dec", "dword ptr [ecx + 8]")
        and dmap[0x6F04D1FE] == ("mov", "dword ptr [ecx + 0x10], edx")
        and dmap[0x6F04D202] == ("ret", "0xc"), "S9 d1f0 seq {+8 DEC, +0x10 push}")
    bAl = R96.body_facts(0x6F04D150)
    chk(bAl["size"] == 156 and bAl["count"] == 66 and bAl["kind"] == "ret_cc4"
        and bAl["pre_cc"] == 15, "S9 alloc extent")
    chk(bAl["sha256"] == "88aed99ec78e79171e21be50264794a09f71933b8455a710e9c7de28e6d8d0a4",
        "S9 alloc sha")
    amap = {a: (m, o) for a, h, m, o in bAl["seq"]}
    chk(amap[0x6F04D191] == ("call", "0x6f120628")
        and amap[0x6F04D1E1] == ("inc", "dword ptr [esi + 8]")
        and amap[0x6F04D1E9] == ("ret", "0xc"), "S9 alloc spots")
    bP = R96.body_facts(0x6F16F7A0)
    chk(bP["size"] == 32 and bP["count"] == 11 and bP["kind"] == "ret_seamless_prologue",
        "S9 putwrap extent")
    seqP, _, _, _ = R96.walk(0x6F16F7A0, jmax_skip_jmp=True)
    pmap = {a: (m, o) for a, h, m, o in seqP}
    chk(pmap[0x6F16F7A6] == ("call", "0x6f16bdf0")
        and pmap[0x6F16F7AB] == ("push", "0") and pmap[0x6F16F7AD] == ("push", "0")
        and pmap[0x6F16F7B7] == ("call", "0x6f04d1f0"), "S9 putwrap seq")
    bQ = R96.body_facts(0x6F16F870)
    chk(bQ["size"] == 195 and bQ["count"] == 72 and bQ["kind"] == "ret_cc13", "S9 allocwrap extent")
    seqQ, _, _, _ = R96.walk(0x6F16F870, jmax_skip_jmp=True)
    chk(any(a == 0x6F16F884 and m == "call" and o == "0x6f04d150" for a, h, m, o in seqQ),
        "S9 allocwrap station")
    emit("[S9] 池生命周期补全＝注册桩 0x6f005100 {push 0x20; push 0x1c; mov ecx,0x6fbe3a10;"
         " call 0x6f04d0a0 ctor; push 0x6f945550; call 0x6f77121f atexit; pop ecx; ret}"
         "＝注记八注册形 join＋dtor thunk 0x6f945550 10B 尾跳 b9<池柄>; jmp 0x6f04d0e0"
         "（空 dtor·轮 99 勘正④ join·farm [0x6f944278,0x6f94de9a) 1427 族一员·dw 全文件恰 1"
         "＝恰注册站）＋池原语 d1f0 0x6f04d1f0 21B/9 put-back {+8 DEC, +0x10 push}"
         "（e0223ev93 ① join·本窗体级新钉）＋alloc 0x6f04d150 156B/66 ret_cc4 pre_cc15"
         "（grow 分支 0x6f120628＋+8 INC·本窗 shape 新钉）＋生产包装两体 {put-back 包装"
         " 0x6f16f7a0 32B/11（先 call 0x6f16bdf0 再 d1f0·站 0x6f16f7b7）／alloc 包装 "
         "0x6f16f870 195B/72 ret_cc13（站 0x6f16f884→alloc·push{1,TAG,-2} 常量）}")

    # ---- S10 上游链 ----
    bA = R96.body_facts(0x6F145A60)
    chk(bA["pre_cc"] == 15 and bA["size"] == 726 and bA["count"] == 206
        and bA["kind"] == "ret_cc10", "S10 islandA extent")
    chk(bA["sha256"] == "1a38200c7436bde920dfa0f953a3a806437dab7cf19b86ebf35314fbb73e530a",
        "S10 islandA sha")
    seqW, _, _, _ = R96.walk(0x6F145A60, jmax_skip_jmp=True)
    wmap = {a: (m, o) for a, h, m, o in seqW}
    chk(wmap[0x6F145CC1] == ("call", "0x6f16ea10"), "S10 islandA calls F at 0x6f145cc1")
    stA = [a for a, h, m, o in seqW if m == "call" and o == "0x6f04d0f0"]
    chk(stA == [0x6F145CF2, 0x6F145D0F], "S10 islandA own d0f0 stations")
    chk(STATIONS.get("0x6f145a60") == [0x6F145CF2, 0x6F145D0F], "S10 islandA spec join")
    chk(IDX8.get(0x6F145A60, []) == [0x6F33D4F8] and IDX9.get(0x6F145A60, []) == []
        and dwfind_all(0x6F145A60) == [], "S10 islandA entry census")
    chk(cstr(0x6FB80404) == ".?AVSNDOBJECT@@" and cstr(0x6FB8041C) == ".?AUSOUNDIDHASH@@",
        "S10 islandA pool tags")
    cs = [a for a, h, m, o in seqW if m == "call" and o == "0x6f1577e0"]
    sCore = [a for a, h, m, o in seqW if m == "call" and o == "0x6f146130"]
    storm = [a for a, h, m, o in seqW if m == "call" and o == "0x6f1205ce"]
    chk(len(cs) >= 2 and len(sCore) == 1 and len(storm) == 3, "S10 islandA texture")
    chk(wmap[0x6F145C1C] == ("push", "0x6fb80438"), "S10 islandA HANDLENODE tag push")
    bN = R96.body_facts(0x6F33D380)
    chk(bN["pre_cc"] == 6 and bN["size"] == 1181 and bN["count"] == 311
        and bN["kind"] == "ret_cc3", "S10 anchor extent")
    chk(bN["sha256"] == "4f24fc028a98cde664cdb729e5789786b27bc6001676e5f340f374d0ca962f50",
        "S10 anchor sha")
    seqN, _, _, _ = R96.walk(0x6F33D380, jmax_skip_jmp=True)
    chk(any(a == 0x6F33D4F8 and m == "call" and o == "0x6f145a60" for a, h, m, o in seqN),
        "S10 anchor calls islandA")
    stN = [a for a, h, m, o in seqN if m == "call" and o == "0x6f04d0f0"]
    chk(stN == [0x6F33D451, 0x6F33D5B8, 0x6F33D6B8] == STATIONS.get("0x6f33d380"),
        "S10 anchor 3 stations == spec join")
    chk(IDX8.get(0x6F33D380, []) == [0x6F2980DB], "S10 anchor E8 == [0x6f2980db]")
    chk(IDX9.get(0x6F33D380, []) == [0x6F029706], "S10 anchor E9 == [0x6f029706]")
    chk(dwfind_all(0x6F33D380) == [], "S10 anchor dw 0")
    emit("[S10] 上游链四层机读＝F←E8 0x6f145cc1∈island A [0x6f145a60,0x6f145d36) 726B/206 "
         "ret_cc10 pre_cc15 sha 1a38200c…530a（声域关停序列：EnterCS 垫 0x6f1577e0 ×%d"
         "＋S 核 0x6f146130 回收＋Storm!403 ×3 {tag .?AUDLSOBJECT@@/.?AUHANDLENODE@@/"
         ".?AUCHANNELINFO@@}·自持 2 d0f0 站 {0x6f145cf2→池 0x6fbda978 .?AVSNDOBJECT@@/"
         "0x6f145d0f→池 0x6fbda98c .?AUSOUNDIDHASH@@}＝注记八二真池 join·spec join 逐位）"
         "←E8 0x6f33d4f8∈anchor 0x6f33d380 1181B/311 ret_cc3 pre_cc6 sha 4f24fc02…2f50"
         "（轮 99 既档锚宿主·自持 3 站 {0x6f33d451/0x6f33d5b8/0x6f33d6b8} spec join 逐位）"
         "←锚岛入口 E8 [0x6f2980db]（0x6f29 带）＋E9 [0x6f029706]（0x6f02 boot 带）＋dw 0"
         "＝顶层上游两站＝本面边界（宿主归容域窗按需）"
         % len(cs))

    # ---- S11 死桩族纹理 ----
    w3 = []
    for w0 in (0x6F16D2D0, 0x6F16D2E0, 0x6F16D2F0):
        bW = R96.body_facts(w0)
        w3.append((bW["size"], bW["count"], bW["kind"]))
        chk(bW["size"] == 8 and bW["count"] == 3 and bW["kind"] == "ret_cc8",
            "S11 wrapper extent %s" % hx(w0))
        chk(IDX8.get(w0, []) == [] and IDX9.get(w0, []) == [] and dwfind_all(w0) == [],
            "S11 wrapper channels %s" % hx(w0))
    chk(IDX8.get(0x6F16BF83, []) == [] and dwfind_all(0x6F16BF83) == [], "S11 bf83 channels 0")
    chk(IDX8.get(0x6F945783, []) == [] and dwfind_all(0x6F945783) == [], "S11 farm783 channels 0")
    chk(IDX8.get(0x6F16F680, []) == [0x6F16BFB8, 0x6F16D2E2, 0x6F16DA15, 0x6F16EA2F, 0x6F9457BA],
        "S11 clear body 0x6f16f680 callers")
    chk(IDX8.get(0x6F16F5F0, []) == [0x6F16BF28, 0x6F16D2D2, 0x6F16D9D5, 0x6F16EA17, 0x6F94570A],
        "S11 clear body 0x6f16f5f0 callers")
    chk(IDX8.get(0x6F16F710, []) == [0x6F16C048, 0x6F16D2F2, 0x6F16DA55, 0x6F16E9FA,
                                     0x6F16EA23, 0x6F94587A], "S11 clear body 0x6f16f710 callers")
    names = {hex(v): cstr(v) for v in (0x6FB810A8, 0x6FB8108C, 0x6FB80438, 0x6FB8048C,
                                       0x6FB80404, 0x6FB8041C)}
    chk(names == {"0x6fb810a8": ".?AUNODENAMECOUNT@@", "0x6fb8108c": ".?AUHANDLENODE@@",
                  "0x6fb80438": ".?AUDLSOBJECT@@", "0x6fb8048c": ".?AUCHANNELINFO@@",
                  "0x6fb80404": ".?AVSNDOBJECT@@", "0x6fb8041c": ".?AUSOUNDIDHASH@@"},
        "S11 RTTI names")
    chk(all(rb(v, 8) == b"" for v in (HANDLE, 0x6FBE37B0, 0x6FBE37D8, 0x6FBE3788)),
        "S11 BSS empty reads")
    emit("[S11] 死桩族纹理＝三 8B 清链包装桩 {0x6f16d2d0→f5f0/0x6f16d2e0→f680/"
         "0x6f16d2f0→f710·push 0; call; ret} E8/E9/dw 全零＝死桩族＋0x6f16bf83（141B 清链"
         "caller 体）＋farm 0x6f945783（165B 拆卸体·dw 0＝未入表副本形）全零引用＝"
         "NODENAMECOUNT 子系统 teardown 家族仅 S10 链一条活径＝清链体 caller 三表机读"
         "{f5f0×5/f680×5/f710×6}＋RTTI 名六件机读＋池/表柄四件 BSS 空读（文件零字节）")

    # ---- 沿留 ----
    emit("[沿留] ①锚岛顶层上游两站宿主归容（0x6f2980db E8∈0x6f29 带/0x6f029706 E9∈0x6f02 "
         "boot 带·域窗按需）②island A 前段声域关停序列逐句业务名（0x6f142860/0x6f144400/"
         "0x6f144520/0x6f141290/0x6f1699b0 族·声域窗按需）③0x6f339xxx 无缝岛入口定谳"
         "（cc 操作数字节伪影勘正法·域窗按需）④alloc 0x6f04d150 体级逐句（本窗 shape 新钉·"
         "池域窗按需）⑤轮 99 沿留②③④承原样（flavor 行号/pool_get 族/tag==0 站）＋运行期"
         "件他机承原样＋轮 100 沿留①-⑤承原样（接线刀/检查体/旗门 edx/native 入口/死体通道）")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
    print(NL.join(OUT))
    if FAILS:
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
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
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
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
