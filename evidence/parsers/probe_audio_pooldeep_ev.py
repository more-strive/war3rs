# -*- coding: utf-8 -*-
# AUDIO-POOLDEEP-EV 探针（audio 台账轮 99·probe_audio_pooldeep_ev.py）：e0291 轮 98 沿留①
# ＝S0 基线＋轮 96 d0f0_spec/body 既档锚 live 复核（import probe_audio_regchain2_ev 复用 PIN/框架零手抄）
# ＝S1 0x6f04d0f0 体 31 条逐句对拍＋勘正三件机读
#   ①cmovne 条件源勘正＝test eax,eax（0x6f04d0ff·栈参1/tag 非零门）非池链头门 CMP（0x6f04d0f6·只控
#     je 0x6f04d12e 尾清跳转）＝两门独立（e0223:604 并列读法勘正·本节正引）
#   ②tag==0 缺省支＝cmovne 双支不生效→ebx/edi 保持缺省 {0x6f952d74 'CDataAllocator.cpp', 0x7f}
#   ③第三栈槽 [ebp+0x10] 体零读取＝ret 0xC 三槽第三槽零语义保留（e0223ev93 ② d1f0 (0,0) 槽同型）
#   ＋drain 循环四件＝摘链先于 call（0x6f04d11e 早于 0x6f04d121 防重入形）／Ordinal_403 四参
#   {块,tag,flavor,0} 第四参恒 0／出口尾清 {+0x10=0,+8=0}／循环自然清 +0xC
# ＝S2 0x6f04d0e0 头字节 c3＋cc padding 15B＝裸 ret 桩定谳＋勘正④＝e0223:402 列址
#   {0x6fbb81b0/0x6fbba1d0/0x6fbba1bc} 落段机读（BSS/data 非代码段＝池柄非 thunk 件址·
#   jmp 0x6f04d0e0＝空析构桩靶非 drain 转发·e0281:417/e0278:1644/e0291:677 三档 join）
# ＝S3 2375 站/2339 宿主/51 带/E9 0/unresolved 0 live 复核（轮 96 引用即闭）
# ＝S4 2375 站站形分型＋tag 实参普查＝窗口 32 条（屏障 jcc）最近 3 push→{tag,flavor,X}；
#   站形谱 {k=3 直呼桩/k=5 复合桩（push{1,f,TAG};call pool_get;lea ecx,[eax+4];call d0f0·
#   e0211 既档 join）与宿主前置 push 变体/嵌体/形 D ECX 柄桩 0x6f16ea3d {mov ecx,0x6fbe3a10;
#   call; ret} 上游零 E8＝间接通道}；tag 谱＝唯一值/每 tag 站数直方图/RTTI 名站/非 RTTI 源文件名
#   tag 清单/tag==0 缺省站/flavor 值谱
# ＝S5 逐带 51 行 {band: hosts, sites, uniq tags, top tag}（band_counts live 复算对拍轮 96）
# ＝S6 既档 join 七件（SIMPLEFRAMENODE/BRFD/KERNNODE 3 站形·Jass.cpp 1 站∈top1·top1 十站 tag 谱
#   ＝池群 teardown 机读·e0310 两清状态体归容·pool_get 0x6f1e4360 e0211 join·轮 96 四锚站形）
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN＝import 轮 96 探针既档（零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_regchain2_ev as R96  # noqa: E402  模块级零副作用＝load_pe+IDX 索引

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-pooldeep-ev.txt")
NL = chr(10)

data, base, secs = R96.data, R96.base, R96.secs
md = R96.md
rb = R96.rb
cstr = R96.cstr
IDX8 = R96.IDX8
IDX9 = R96.IDX9
SPEC = R96.PIN["d0f0_spec"]
BODY = R96.PIN["d0f0_body"]

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def hx(v):
    return "0x%x" % v


def emit(s):
    OUT.append(s)


def sec_of(va):
    for nm, va0, vs, ro, rs in secs:
        if va0 <= va < va0 + max(vs, rs):
            return nm
    return None


def walk_lin(host, cap=40000):
    s = []
    va = host
    while True:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            break
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            break
        s.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        if ins.mnemonic == "ret":
            break
        if ins.mnemonic == "jmp" and ins.op_str.startswith("0x") and ins.bytes[0] == 0xE9:
            break
        va += ins.size
        if len(s) > cap:
            break
    return s


def win3(seq, k, winmax=32):
    ps = []
    jj = k - 1
    w = 0
    while jj >= 0 and w < winmax:
        a, h, m, o = seq[jj]
        if m.startswith("j"):
            break
        if m == "push":
            ps.append(o)
        jj -= 1
        w += 1
    ps.reverse()
    if len(ps) > 3:
        ps = ps[-3:]
    return ps


def pval(o):
    try:
        if o.startswith("0x"):
            return int(o, 16)
        if o.startswith("-0x"):
            return -int(o[3:], 16)
        return int(o, 10)
    except ValueError:
        return None


STATIONS = SPEC["stations"]
SITES_ALL = sorted(s for sites in STATIONS.values() for s in sites)
SITE2HOST = {}
for hh, sites in STATIONS.items():
    for s in sites:
        SITE2HOST[s] = hh


def run():
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 96 既档锚 import 复用零手抄")

    # ---- S1 d0f0 体 31 条逐句＋勘正三件 ----
    chk(BODY["start"] == 0x6F04D0F0 and BODY["size"] == 81 and BODY["count"] == 31
        and BODY["iend"] == 0x6F04D141, "S1 extent anchor")
    f0 = R96.body_facts(0x6F04D0F0)
    chk(f0["sha256"] == BODY["sha256"], "S1 sha live vs r96 pin")
    chk(len(f0["seq"]) == 31, "S1 31 insns live")
    seq = f0["seq"]
    ft = {a: (m, o) for a, h, m, o in seq}
    emit("[S1] 0x6f04d0f0 体 31 条逐句（live 对拍轮 96 PIN sha %s…）＝%s"
         % (BODY["sha256"][:8],
            " | ".join("%s %s" % (ft[a][0], ft[a][1]) for a in
                       (0x6F04D0F0, 0x6F04D0F3, 0x6F04D0F4, 0x6F04D0F6, 0x6F04D0FA,
                        0x6F04D0FC, 0x6F04D0FF, 0x6F04D103, 0x6F04D108, 0x6F04D10D,
                        0x6F04D111, 0x6F04D114, 0x6F04D11E, 0x6F04D121, 0x6F04D126,
                        0x6F04D12A, 0x6F04D12E, 0x6F04D135, 0x6F04D13E))))
    # 勘正① cmovne 条件源
    chk(ft[0x6F04D0FF] == ("test", "eax, eax"), "S1 param gate test eax")
    between = [m for a, h, m, o in seq if 0x6F04D0FF < a < 0x6F04D10D]
    chk(between == ["push", "push", "mov", "mov"], "S1 no ZF writer between")
    chk(ft[0x6F04D0F6] == ("cmp", "dword ptr [esi + 0xc], 0")
        and ft[0x6F04D0FA] == ("je", "0x6f04d12e"), "S1 pool gate cmp+je tail")
    emit("[S1] 勘正①＝cmovne 双支（0x6f04d10d edi←[ebp+0xc]／0x6f04d111 ebx←eax）条件源＝"
         "test eax,eax（0x6f04d0ff·栈参1/tag 非零门）·中间指令机读 %s（无 ZF 写入站）＝"
         "与池链头门 CMP [esi+0xC],0（0x6f04d0f6→je 0x6f04d12e 尾清跳转·唯一控制流出口）"
         "**两门独立**＝e0223:604「CMP…分配链头门＋缺省 tag…＋cmovne 双支参数化」并列读法勘正"
         "（历史节不回改·本节正引）" % between)
    # 勘正② 缺省支
    chk(ft[0x6F04D0FC] == ("mov", "eax, dword ptr [ebp + 8]"), "S1 tag slot read")
    chk(ft[0x6F04D103] == ("mov", "edi, 0x7f") and ft[0x6F04D108] == ("mov", "ebx, 0x6f952d74"),
        "S1 defaults live")
    chk(R96.cstr(0x6F952D74) == "CDataAllocator.cpp", "S1 default tag str")
    emit("[S1] 勘正②＝tag 缺省支定谳＝eax=[ebp+8]（tag 栈参）test 后 cmovne 条件不满足"
         "（eax==0）→edi/ebx 保持缺省 {edi=0x7f, ebx='CDataAllocator.cpp'@0x6f952d74}"
         "＝**tag 栈参传 0＝走通用缺省名池**；非零→{tag=[ebp+8], flavor=[ebp+0xC]} 双支生效")
    # 勘正③ 第三槽零读取
    hits10 = [a for a, h, m, o in seq if "ebp + 0x10" in o]
    chk(len(hits10) == 0, "S1 third slot zero-read")
    chk(ft[0x6F04D13E] == ("ret", "0xc"), "S1 ret 0xc live")
    emit("[S1] 勘正③＝第三栈槽 [ebp+0x10] 体 31 条零读取站（机读命中 %d）＝ret 0xC 三槽 "
         "{tag@+8, flavor@+0xC, X@+0x10} 第三槽零语义保留（站点 push 1 形的 1 落此槽）"
         "＝e0223ev93 ② d1f0 (0,0) 双零槽同型 join" % len(hits10))
    # drain 循环四件
    chk(ft[0x6F04D114] == ("mov", "ecx, dword ptr [esi + 0xc]"), "S1 loop head read")
    chk(ft[0x6F04D11E] == ("mov", "dword ptr [esi + 0xc], eax")
        and 0x6F04D11E < 0x6F04D121, "S1 unlink before call")
    chk(ft[0x6F04D117] == ("push", "0") and ft[0x6F04D121] == ("call", "0x6f1205ce"),
        "S1 ordinal 4th arg 0 + storm403 thunk")
    chk(ft[0x6F04D12E] == ("mov", "dword ptr [esi + 0x10], 0")
        and ft[0x6F04D135] == ("mov", "dword ptr [esi + 8], 0"), "S1 tail clear")
    emit("[S1] drain 循环四件定谳＝①摘链先于 call（mov [esi+0xC],eax@0x6f04d11e 早于 "
         "call Storm!403@0x6f04d121＝防重入形·先摘后放）②逐块 Ordinal_403(块,tag,flavor,0)"
         " 四参第四参恒 0（push 0@0x6f04d117）③出口尾清 {[esi+0x10]=0@0x6f04d12e, "
         "[esi+8]=0@0x6f04d135}（+0xC 循环自然清 0·cmp/jne 0x6f04d126..a 回边）"
         "④循环体推进＝ecx=[esi+0xC] 链头→eax=[ecx] next→头写 next→call→回边＝"
         "单链逐块全释放；池对象 {+8 计数, +0xC 分配链头, +0x10 链头 2}（e0223ev93 ① d1f0 "
         "{+8 DEC, +0x10 push} 域对合＝d1f0 push 的是 +0x10 链＝drain 只冲 +0xC 链＋"
         "双链尾清）")

    # ---- S2 0x6f04d0e0 裸 ret 桩＋列址落段勘正 ----
    b_e0 = rb(0x6F04D0E0, 16)
    chk(b_e0[:1] == b"\xc3" and b_e0[1:] == b"\xcc" * 15, "S2 d0e0 bare ret stub")
    segs = {hx(v): sec_of(v) for v in (0x6FBB81B0, 0x6FBBA1D0, 0x6FBBA1BC)}
    chk(all(segs[hx(v)] not in (".text",) for v in (0x6FBB81B0, 0x6FBBA1D0, 0x6FBBA1BC)),
        "S2 listed addrs non-text")
    chk(len(IDX9.get(0x6F04D0E0, [])) >= 1, "S2 d0e0 has E9 targets")
    emit("[S2] 勘正④＝0x6f04d0e0 头字节机读 %s＝**裸 ret（c3）桩＋15B cc padding**定谳＝"
         "jmp/call 到它＝**空析构桩语义（池 dtor 靶）非 drain 转发**＝e0281:417「空体 ret」/"
         "e0278:1644「头字节 c3＝裸 ret 桩」/e0291:677「尾跳 thunk 1427 靶谱·0x6f04d0e0 "
         "池 dtor 1378 件」三档 join；**e0223:402「具名池 flush thunk 族＝FUN_6f04d0f0 同族 "
         "ECX 形转发」读法勘正**＝①列址 {0x6fbb81b0→%s, 0x6fbba1d0→%s, 0x6fbba1bc→%s}"
         " 落段机读非 .text＝**BSS/data 池柄·非 thunk 件址**（真形 thunk 在 .text stub farm"
         "·mov ecx,<池柄>; jmp 0x6f04d0e0·e0281:417 dtor 0x6f945d30/0x6f944aa0 join）"
         "②jmp 靶是空桩＝「ECX 形转发（转发到 drain）」不成立＝**空 dtor**（历史节不回改·"
         "本节正引）" % (b_e0[:1].hex(), segs["0x6fbb81b0"], segs["0x6fbba1d0"],
                         segs["0x6fbba1bc"]))

    # ---- S3 谱复核 ----
    chk(SPEC["sites_total"] == 2375 and SPEC["e9_total"] == 0, "S3 counts anchor")
    chk(SPEC["host_count"] == len(STATIONS) == 2339, "S3 hosts anchor")
    chk(SPEC["unresolved_sites"] == [], "S3 unresolved anchor")
    live_e8 = IDX8.get(0x6F04D0F0, [])
    live_e9 = IDX9.get(0x6F04D0F0, [])
    chk(sorted(live_e8) == SITES_ALL == sorted(set(live_e8)), "S3 live e8 == spec stations")
    chk(len(live_e8) == 2375 and len(live_e9) == 0, "S3 live 2375/0")
    chk(len(SPEC["band_counts"]) == 51, "S3 bands anchor")
    emit("[S3] 2375 站/2339 宿主/51 带/E9 恰 0/unresolved 0 live 复核＝轮 96 spec 机读全等"
         "（引用即闭＋live 验证）")

    # ---- S4 站形分型＋tag 实参普查 ----
    host_seq = {}
    kdist = {}
    comp = 0
    comp_poolget = {}
    reg_tag = 0
    tag_dist = {}
    flav_cnt = {}
    shapeD = []
    other_win = []
    for hh, sites in STATIONS.items():
        host = int(hh, 16)
        seq2 = host_seq.get(host)
        if seq2 is None:
            seq2 = walk_lin(host)
            host_seq[host] = seq2
        ai = {a: kk for kk, (a, h, m, o) in enumerate(seq2)}
        for s2 in sites:
            k = ai.get(s2)
            if k is None:
                # 形 D/例外：字节级转写＋上游二跳
                b5 = rb(s2 - 5, 5 + 6)
                shapeD.append([s2, b5.hex(), IDX8.get(s2 - 5, [])])
                kdist["noin"] = kdist.get("noin", 0) + 1
                continue
            kdist[k] = kdist.get(k, 0) + 1
            if (k >= 5 and seq2[k - 1][2] == "lea"
                    and seq2[k - 1][3] == "ecx, [eax + 4]" and seq2[k - 2][2] == "call"):
                comp += 1
                pg = seq2[k - 2][3]
                comp_poolget[pg] = comp_poolget.get(pg, 0) + 1
            ps = win3(seq2, k)
            if len(ps) < 3:
                other_win.append([s2, hh, len(ps)])
                continue
            t = pval(ps[2])
            fv = pval(ps[1])
            if t is None or t <= 0:
                if t == 0:
                    key = (0, "CDataAllocator.cpp(default)")
                    tag_dist[key] = tag_dist.get(key, 0) + 1
                else:
                    reg_tag += 1
            else:
                nm2 = R96.cstr(t)
                key = (t, nm2)
                tag_dist[key] = tag_dist.get(key, 0) + 1
            if fv is not None:
                flav_cnt[fv] = flav_cnt.get(fv, 0) + 1
    k3 = kdist.get(3, 0)
    k5 = kdist.get(5, 0)
    koth = sum(v for kk, v in kdist.items() if isinstance(kk, int) and kk != 3 and kk != 5)
    chk(k3 == 1125 and k5 == 1075, "S4 k3/k5 live (%d/%d)" % (k3, k5))
    chk(kdist.get("noin", 0) == 1, "S4 noin 1")
    chk(comp >= 1, "S4 composite stubs present")
    chk(0x6F1E4360 in [int(x, 16) for x in comp_poolget if x.startswith("0x")],
        "S4 pool_get 0x6f1e4360 in family")
    uniq = len(tag_dist)
    hist = {}
    for c in tag_dist.values():
        hist[c] = hist.get(c, 0) + 1
    rtti_sites = sum(c for (t, n), c in tag_dist.items() if n and n.startswith(".?A"))
    chk(uniq == 1177, "S4 unique tags %d" % uniq)
    chk(hist.get(2, 0) == 1091 and hist.get(1, 0) == 43 and hist.get(3, 0) == 42
        and hist.get(7, 0) == 1, "S4 tag hist live %s" % hist)
    chk(rtti_sites == 2340, "S4 rtti sites %d" % rtti_sites)
    nonrtti = sorted(((t, n, c) for (t, n), c in tag_dist.items()
                      if not (n and n.startswith(".?A"))), key=lambda x: (-x[2], x[0]))
    zero_sites = [x for x in nonrtti if x[0] == 0]
    chk(len(zero_sites) == 1 and zero_sites[0][2] == 2, "S4 tag==0 sites 2")
    emit("[S4] 2375 站站形分型＋tag 实参普查＝**窗口 32 条（屏障 jcc）最近 3 push**"
         "→{tag@+8, flavor@+0xC, X@+0x10}：站形谱 k 分布 {k=3: %d 直呼桩（首三指令 push×3"
         "＋call·6B 桩族）/k=5: %d（**复合桩 %d**＝push{1,f,TAG};call pool_get;lea ecx,"
         "[eax+4];call d0f0＝**按 RTTI 名取池并冲池**（e0211 既档「call 0x6f1e4360; lea ecx,"
         "[eax+4]」同形 join）＋宿主前置 push 变体）/嵌体 k 其他 %d/形 D 例外 %d}"
         % (k3, k5, comp, koth, kdist.get("noin", 0)))
    emit("[S4] pool_get 目标谱（复合桩 call 直方图）＝%s＝0x6f1e43xx 族逐池一带（每池桩独立"
         " pool_get 变体·非单一原语）＋0x6f0219e0（0x6f02 带 boot 域）"
         % str(sorted(((k2, v) for k2, v in comp_poolget.items()), key=lambda x: (-x[1], x[0]))[:10]))
    emit("[S4] tag 谱＝解析站 %d＋唯一 tag **%d**＋**每 tag 站数直方图 {2 站: %d, 1 站: %d, "
         "3 站: %d, 7 站: %d}＝主模式每 RTTI 名池恰 2 drain 站（直呼桩＋复合桩各一）**＋"
         "RTTI 名站 %d/2375＝**98.5%% 站带 RTTI 类型名 tag**"
         % (sum(tag_dist.values()), uniq, hist.get(2, 0), hist.get(1, 0), hist.get(3, 0),
            hist.get(7, 0), rtti_sites))
    emit("[S4] 非 RTTI tag 清单（源文件名/缺省·%d 种全列）＝%s"
         % (len(nonrtti),
            "；".join("0x%08x %s×%d" % (t, n or "<tag==0 缺省>", c) for t, n, c in nonrtti)))
    emit("[S4] tag==0 缺省站 2 站＝走 S1 勘正②缺省支（'CDataAllocator.cpp'/0x7f）＝"
         "通用缺省名池消费实证；寄存器/内存 tag 站 %d＝tag 运行期构造；**flavor 值谱＝"
         "-2 ×%d 站（绝对主值＝通用 flavor·e0223:387 桩形 push 0xfffffffe 既档 join）"
         "＋0 ×%d（缺省站）＋行号值 %d 个各 1 站（%s＝同池组内递增：ModelCreate.cpp 7 站 "
         "822..828 七连＝源行号/站序语义实证·e0229『断言薄体』行号读法成立·缺省 0x7f 仅"
         "缺省支）**"
         % (reg_tag, flav_cnt.get(-2, 0), flav_cnt.get(0, 0), len(flav_cnt) - 2,
            "/".join(str(f) for f in sorted(flav_cnt) if f not in (-2, 0))))
    if shapeD:
        sd = shapeD[0]
        chk(sd[1].startswith("b9") and sd[2] == [], "S4 shapeD no upstream E8")
        emit("[S4] 形 D ECX 柄桩＝站 0x%08x 前字节 %s＝mov ecx,0x6fbe3a10; call d0f0; ret"
             "（11B 桩·上游 E8 恰 0＝**间接通道**〔函数指针/尾跳引用〕·栈参透传自上游）"
             % (sd[0], sd[1][:11]))

    # ---- S5 逐带 51 行 ----
    band_rows = []
    bc_live = {}
    for hh, sites in STATIONS.items():
        bkey = hh[:6]
        bc_live[bkey] = bc_live.get(bkey, 0) + 1
    chk(bc_live == dict(SPEC["band_counts"]) and len(bc_live) == 51, "S5 band_counts live equal")
    for bkey in sorted(bc_live):
        hosts_b = [hh for hh in STATIONS if hh[:6] == bkey]
        sites_b = [s for hh in hosts_b for s in STATIONS[hh]]
        tags_b = {}
        host = int(hosts_b[0], 16)
        for hh in hosts_b:
            seq2 = host_seq.get(int(hh, 16))
            if seq2 is None:
                seq2 = walk_lin(int(hh, 16))
                host_seq[int(hh, 16)] = seq2
            ai = {a: kk for kk, (a, h, m, o) in enumerate(seq2)}
            for s2 in STATIONS[hh]:
                k = ai.get(s2)
                if k is None:
                    tags_b.setdefault(("0x%08x" % 0x6FBE3A10, "shapeD"), 0)
                    continue
                ps = win3(seq2, k)
                if len(ps) == 3:
                    t = pval(ps[2])
                    if t and t > 0:
                        tags_b[(hx(t), R96.cstr(t) or "?")] = tags_b.get((hx(t), R96.cstr(t) or "?"), 0) + 1
                    elif t == 0:
                        tags_b[("0x0", "default")] = tags_b.get(("0x0", "default"), 0) + 1
        top_t = sorted(tags_b.items(), key=lambda kv: (-kv[1], kv[0][0]))[0] if tags_b else (("?", "?"), 0)
        band_rows.append((bkey, len(hosts_b), len(sites_b), len(tags_b), top_t))
        chk(len(hosts_b) == SPEC["band_counts"][bkey], "S5 band %s hosts" % bkey)
    chk(len(band_rows) == 51, "S5 51 band rows")
    top6 = sorted(band_rows, key=lambda r: (-r[2], r[0]))[:6]
    emit("[S5] 逐带 51 行（hosts/sites/uniq_tags/top_tag·band_counts live 复算全等轮 96）＝"
         + "；".join("%s h%d s%d t%d top %s×%d" % (r[0], r[1], r[2], r[3], r[4][0][1], r[4][1])
                     for r in top6))
    emit("[S5] 全 51 带行机读（确定性排序）＝\n" + "\n".join(
        "  band %s hosts=%d sites=%d uniq_tags=%d top=%s(%s)x%d"
        % (r[0], r[1], r[2], r[3], r[4][0][1], r[4][0][0], r[4][1]) for r in band_rows))

    # ---- S6 既档 join 七件 ----
    def tag_count(t):
        return tag_dist.get((t, R96.cstr(t)), 0)

    chk(tag_count(0x6FB7CD20) == 3, "S6 SIMPLEFRAMENODE 3")
    chk(tag_count(0x6FB7DDA0) == 3 and tag_count(0x6FB7DFB0) == 3, "S6 BRFD/KERN 3")
    chk(tag_count(0x6FA639B0) == 1, "S6 Jass.cpp 1")
    chk(SITE2HOST.get(0x6F5AFAF1) == "0x6f5afae0" and SITE2HOST.get(0x6F60B181) == "0x6f60b170",
        "S6 e0310 stub hosts")
    chk(0x6F5AFAE9 in IDX8.get(0x6F5C7D80, []) and 0x6F60B179 in IDX8.get(0x6F61CF70, []),
        "S6 e0310 cleanup-body call sites")
    for anch, want in ((0x6F09D4D0, 5), (0x6F056A10, 3), (0x6F0DA310, 2), (0x6F33D380, 3)):
        got = len(STATIONS.get(hx(anch), []))
        chk(got == want, "S6 anchor %s sites=%d" % (hx(anch), got))
    # top1 十站 tag 谱
    seq70 = host_seq.get(0x6F7E2E70) or walk_lin(0x6F7E2E70)
    host_seq[0x6F7E2E70] = seq70
    ai70 = {a: kk for kk, (a, h, m, o) in enumerate(seq70)}
    t70 = []
    for s2 in STATIONS["0x6f7e2e70"]:
        k = ai70[s2]
        ps = win3(seq70, k)
        t = pval(ps[2]) if len(ps) == 3 else None
        t70.append((s2, t, pval(ps[1]) if len(ps) == 3 else None))
    jc = [x for x in t70 if x[1] == 0x6FA639B0]
    rtti70 = [x for x in t70 if x[1] and x[1] != 0x6FA639B0 and R96.cstr(x[1])
              and R96.cstr(x[1]).startswith(".?A")]
    chk(len(t70) == 10 and len(jc) == 1 and len(rtti70) == 9,
        "S6 top1 10 sites {Jass.cpp x1, RTTI x9}")
    emit("[S6] 既档 join 七件＝①SIMPLEFRAMENODE@0x6fb7cd20 恰 3 站（e0223:387 关闭体 "
         "0x6f09d4d0 桩形 join·锚宿主 5 站含此名族）②BATCHEDRENDERFONTDESC/KERNNODE 各恰 "
         "3 站（e0223ev93:605 三池 bootstrap 销毁 join）③Jass.cpp 恰 1 站∈top1 0x6f7e2e70"
         "（轮 95/98 既档）④**top1 十站 tag 谱机读＝{'Jass.cpp'×%d 站（首组 flavor 0x28c）"
         "＋RTTI 名×%d 站 %s}**＝每组 {push 1; push flavor; push RTTI 名; mov ecx,<组池柄>; "
         "call d0f0}·池柄各异＝**每 RTTI 名池一 BSS 池柄·组间穿插 call 0x6f7df130 清链域"
         "（轮 96/98 既档站 0x6f7e2e8b join）＝轮 98『JASS 静态池群 teardown 序列』读法"
         "机读承载（9 RTTI 名池＋Jass.cpp 主池逐组 drain）**"
         % (len(jc), len(rtti70),
            ";".join("%s@%s" % (R96.cstr(x[1]), hx(x[1])) for x in rtti70)))
    emit("[S6] ⑤e0310 清状态体域归容对拍＝d0f0 站 0x6f5afaf1∈桩 0x6f5afae0/0x6f60b181∈桩 "
         "0x6f60b170＋清状态体调用站机读 {0x6f5afae9→call 0x6f5c7d80, 0x6f60b179→call "
         "0x6f61cf70}＝e0310 Q5a/Q7a 同域两站对（桩紧邻清状态体·teardown 通道）⑥复合桩 "
         "pool_get 0x6f1e4360 在目标谱（e0211 既档「call 0x6f1e4360; lea ecx,[eax+4]」join）"
         "⑦轮 96 四锚站形对拍 {0x6f09d4d0: 5 站/0x6f056a10: 3 站/0x6f0da310: 2 站/"
         "0x6f33d380: 3 站}（0x6f0da310＝三池 bootstrap 销毁体·e0223ev93:605 既档 2 站 join）")

    # ---- 沿留 ----
    emit("[沿留] ①形 D 桩 0x6f16ea3d 上游间接通道（函数指针表/尾跳引用普查＝按需域窗）"
         "②flavor 行号语义源码级定谳（配对 .cpp 行号表·按需）③pool_get 0x6f1e43xx 族体级"
         "逐池变体（域窗按需·e0211 join 承原样）④tag==0 缺省站 2 站宿主域归判（按需）"
         "⑤运行期件承原样（他机）＝轮 98 沿留②③④⑤承原样（e0223 池域窗/轮 95 boot 域窗/"
         "轮 96 域窗/他机）")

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
