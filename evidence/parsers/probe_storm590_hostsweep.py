#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""STORM-HOSTSWEEP-EV 主探针（storm 线纯取证窗 2026-12-18；tr-storm 前沿行沿留⑥现取；
E-0221 域窗增补）：Game.dll Ordinal_590 调用面宿主表其余 299 站无缝复核＝E-0221 未决 11 收口。
  S0 身份（Game.dll 哈希门）；
  S1 EV3 表复现双钉（站谱 sha 19ec8cbf…＋宿主表 sha 5af03810…＝含 EV3 双笔覆盖的历史表）；
  S2 全 .text 分瓦普查（cc>=2 边界瓦/分支目标/ call 目标/desync 瓦计数钉）；
  S3 逐站顺序链走查引擎（标签感知＋call 目标位流中切分＋数据区重同步）→ 终表钉
     （AGREE 266/DIFF 35/唯一宿主 287/终表 sha ce1e2738…/extent 包含 301/301）；
  S4 EV3「无缝正名两笔」撤回勘正＝机器铁证
     （站 0x6f12b6bf 真宿主 0x6f12b6a0＝体内 jne 0x6f12b6b9 慢径标签＋e0302 事实 93 既档名
     ＋call 0x6f12d061/jmp 0x6f12b734 双入口证据；站 0x6f76335a 真宿主 0x6f762ef0＝体内
     je ×2 瞄准 0x6f7632e7 缺省支带标签〔E-0279 ㉔①「缺省支带」本名即标签语义〕＋SEH 序言）；
  S5 34 真无缝段站（35 缝站含 b6bf）逐站钉（终宿主＋切分点字节/形态/call 源数）；
  S6 通道 B（55 锚＋入口资格）291/301 对合＋零命中 8 站带界＋数据遮蔽 2 站注记；
     19 处既档站-宿主 join 全对合（含 FUN_6f07a930 站2/站3 勘正→0x6f07a990）；
  S7 结论与沿留。
钉值纪律：期望值全部机械摘自本窗探索实跑（.local/storm-hostsweep-ev/ explore1–8）与在档
证据（E-0221 事实⑤/E-0279 ㉑①㉒①㉔①/e0302 事实 93/e0328 L410/EV3 摘要）。
零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/。
用法：python -I probe_storm590_hostsweep.py [--write]（--write 需 FAIL=0；双跑同 sha256）
摘要：evidence/summaries/storm590-hostsweep.txt（纯 LF；无时间戳/无环境值）。
"""
import bisect
import hashlib
import os
import struct
import sys
import time
from collections import defaultdict

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
import capstone  # noqa: E402
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "storm590-hostsweep.txt")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

THUNK = 0x6F120694
SITES_SHA = "19ec8cbfc1d0f2500c299ff6b7b40015725ca175e9517c2342e7e85f85521df8"
HOSTS_SHA_EV3 = "5af0381064949c9164f1548a7c052f295cdd8c912062821a37f115ff63d5841a"
FINAL_SHA = "ce1e2738d46f156d9a8641e63258bc2f60f4b751e0497cfe75a6740909dc8a6e"
EV3_FIX = {0x6F12B6BF: 0x6F12B6B9, 0x6F76335A: 0x6F7632E7}   # EV3 D6 双笔（本刀撤回对象）
EV3_REVERT = {0x6F12B6BF: 0x6F12B6A0, 0x6F76335A: 0x6F762EF0}
FAILS = []
LINES = []
NCHECK = [0]


def check(name, ok, detail=""):
    NCHECK[0] += 1
    if not ok:
        FAILS.append("%s :: %s" % (name, detail))
    print("[%s] %s%s" % ("PASS" if ok else "FAIL", name, "" if ok else " :: " + str(detail)))


def w(line):
    LINES.append(line)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False
COND = ("e", "ne", "z", "nz", "s", "ns", "c", "nc", "o", "no", "p", "np",
        "a", "ae", "b", "be", "g", "ge", "l", "le")
JMN = {"jmp", "loop", "loope", "loopne", "jecxz", "jrcxz", "jcxz"} | {"j" + c for c in COND}
DATA_MARK = {"iret", "iretd", "iretw", "in", "ins", "insb", "insd", "insw", "out", "outs", "outsb",
             "outsd", "outsw", "hlt", "arpl", "enter", "into", "sldt", "str", "lldt", "lgdt", "lidt",
             "verr", "verw", "clts", "rdmsr", "wrmsr", "sgdt", "sidt"}

# ---------------- 数据装载与普查 ----------------
data, base, secs = load_pe(GAME)
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]


def find_e8(target):
    hits = []
    for i in range(len(raw_text) - 5):
        if raw_text[i] == 0xE8:
            site = sva + i
            if site + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target:
                hits.append(site)
    return hits


BOUNDS = []
_i, _n = 0, len(raw_text)
while _i < _n:
    if raw_text[_i] == 0xCC:
        _j = _i
        while _j < _n and raw_text[_j] == 0xCC:
            _j += 1
        if _j - _i >= 2:
            BOUNDS.append(_j)
        _i = _j
    else:
        _i += 1


def linear_reach(cand, site):
    co, so = cand - sva, site - sva
    for x in md.disasm(raw_text[co:so + 16], cand):
        if x.address == site:
            return True
        if x.address > site:
            break
    return False


def host_of(site):
    off = site - sva
    k = bisect.bisect_left(BOUNDS, off) - 1
    for step in range(k, max(-2, k - 10), -1):
        cand_off = BOUNDS[step] if step >= 0 else 0
        if linear_reach(sva + cand_off, site):
            return sva + cand_off
    return None


def shape_of(cont6):
    b = bytes.fromhex(cont6)
    if b[:3] == b"\x55\x8b\xec":
        return "prolog-55"
    if b[:3] == b"\x6a\xff\x68":
        return "prolog-seh"
    if b[:6] == bytes.fromhex("53578b7d0857"):
        return "tpl-53578b7d08"
    if b[:5] == bytes.fromhex("5657ff7508"):
        return "tpl-5657ff7508"
    if b[0] in (0x5F, 0x5E, 0x5B, 0x5D):
        return "epilog-pop"
    if b[0] == 0xE9:
        return "jmp-e9"
    if b[0] == 0xEB:
        return "jmp-eb"
    return "other"


ARCHIVE_JOINS = {0x6F1F8470: "e0328L410/EV5-JASS 包装"}


def main():
    t0 = time.time()
    sha_g = sha256_file(GAME)
    check("s0:game-sha", sha_g == GAME_DLL_SHA256, sha_g[:16] + "…")
    w("STORM-HOSTSWEEP-EV＝Game.dll Ordinal_590 调用面宿主表无缝复核（storm 线纯取证窗 2026-12-18·"
      "tr-storm 沿留⑥现取·E-0221 未决 11 收口）")
    w("S0＝Game.dll %s…%s（E-0058/EV11/EV3 既钉同值）。" % (sha_g[:8], sha_g[-4:]))

    sites = sorted(find_e8(THUNK))
    sites_str = ",".join("0x%08x" % s for s in sites)
    check("s1:sites-301", len(sites) == 301, len(sites))
    check("s1:sites-sha", hashlib.sha256(sites_str.encode()).hexdigest() == SITES_SHA,
          "站谱清单 sha256（EV3 D4 复现）")
    hosts_raw = {s: host_of(s) for s in sites}
    check("s1:hosts-resolved", all(hosts_raw.values()), "301 站 cc 回扫宿主全成立")
    hist = dict(hosts_raw)
    hist.update(EV3_FIX)
    uniq0 = {}
    for s, h in hist.items():
        uniq0.setdefault(h, []).append(s)
    host_str0 = ";".join("0x%08x:" % h + ",".join("0x%08x" % x for x in sorted(uniq0[h]))
                         for h in sorted(uniq0))
    check("s1:ev3-hosts-283", len(uniq0) == 283, len(uniq0))
    check("s1:ev3-hosts-sha", hashlib.sha256(host_str0.encode()).hexdigest() == HOSTS_SHA_EV3,
          "EV3 历史宿主表（含 D6 双笔覆盖）sha256 复现")
    w("S1＝EV3 表复现双钉：站谱 sha256 %s…（升序逗号串）＝EV3 D4 同值；宿主表 sha256 %s…"
      "（宿主:站分号串·含 EV3 D6 双笔覆盖的历史表）＝EV3 D5 同值——本刀基线复现零漂移。"
      % (SITES_SHA[:16], HOSTS_SHA_EV3[:16]))

    starts = sorted(set([sva] + [sva + b for b in BOUNDS]))
    check("s2:bounds-101025", len(BOUNDS) == 101025, len(BOUNDS))
    check("s2:tile-starts-101026", len(starts) == 101026, len(starts))
    call_targets = set()
    call_srcs = defaultdict(list)
    tgt_srcs = defaultdict(list)
    n_branch = [0]
    n_desync = [0]
    for ti in range(len(starts)):
        ts = starts[ti]
        te = starts[ti + 1] if ti + 1 < len(starts) else sva + ssize
        pos = ts
        for ins in md.disasm(raw_text[ts - sva:te - sva], ts):
            m = ins.mnemonic
            o = ins.op_str
            pos = ins.address + ins.size
            if (m in JMN or m == "call") and "[" not in o and ":" not in o:
                try:
                    tgt = int(o, 16)
                except ValueError:
                    continue
                if m == "call":
                    call_targets.add(tgt)
                    call_srcs[tgt].append(ins.address)
                else:
                    n_branch[0] += 1
                    tgt_srcs[tgt].append((ins.address, m))
        if pos < te:
            n_desync[0] += 1
    check("s2:jmp-branches-254750", n_branch[0] == 254750, n_branch[0])
    check("s2:uniq-jmp-targets-171823", len(tgt_srcs) == 171823, len(tgt_srcs))
    check("s2:call-targets-28610", len(call_targets) == 28610, len(call_targets))
    check("s2:desync-tiles-148", n_desync[0] == 148, n_desync[0])
    w("S2＝全 .text 分瓦普查（瓦=cc>=2 边界间；瓦界即 EV3 BOUNDS 同表）：瓦界 %d/瓦起 %d；"
      "直接分支 %d 条/唯一跳目标 %d/call 目标 %d（call 源 %d 处）；瓦内解码 desync 瓦 %d"
      "（数据区·分支 census 未覆盖＝沿留注记）。" % (
          len(BOUNDS), len(starts), n_branch[0], len(tgt_srcs), len(call_targets),
          sum(len(v) for v in call_srcs.values()), n_desync[0]))

    # ---------------- S3 逐站顺序链走查引擎 ----------------
    def _eval(P, ta, te, tk, cur, site):
        cont6 = raw_text[P - sva:P - sva + 6].hex()
        sh = shape_of(cont6)
        srcs = tgt_srcs.get(P, [])
        same = [x for x in srcs if cur <= x[0] <= te]
        cross = [x for x in srcs if x[0] < cur or x[0] > site]
        ct = P in call_targets
        if ct:
            return (P, "split", "call-target", ta, cont6, sh)
        if cross:
            return (P, "split", "cross-target", ta, cont6, sh)
        if same:
            return (P, "label", "same-body", ta, cont6, sh)
        if sh in ("prolog-55", "prolog-seh", "tpl-53578b7d08", "tpl-5657ff7508"):
            return (P, "split", "shape:" + sh, ta, cont6, sh)
        if sh in ("epilog-pop", "jmp-eb"):
            return (P, "dead", "shape:" + sh, ta, cont6, sh)
        if tk == "jmp":
            return (P, "dead", "jmp-over", ta, cont6, sh)
        if P in ARCHIVE_JOINS:
            return (P, "split", "archive", ta, cont6, sh)
        return (P, "dead", "other-dead", ta, cont6, sh)

    def resync_after_data(P, site):
        o = P - sva
        while o < site - sva:
            if raw_text[o:o + 3] == b"\x55\x8b\xec" or raw_text[o:o + 3] == b"\x6a\xff\x68":
                R = sva + o
                if R in call_targets or R in tgt_srcs:
                    return R
            o += 1
        return None

    def resolve(site):
        hcc = hosts_raw[site]
        cur = hcc
        splits = []
        events = []
        scanning = cur
        done = False
        while not done:
            o0 = scanning - sva
            o1 = site - sva + 16
            prev_term = None
            acted = False
            for ins in md.disasm(raw_text[o0:o1], scanning):
                end = ins.address + ins.size
                m = ins.mnemonic
                op = ins.op_str
                if ins.address > site:
                    done = True
                    break
                if m in DATA_MARK:
                    R = resync_after_data(ins.address, site)
                    if R is not None:
                        events.append((R, "split", "data-resync", 0, raw_text[R - sva:R - sva + 6].hex(), ""))
                        cur = R
                        splits.append(R)
                        scanning = R
                        acted = True
                    else:
                        events.append((ins.address, "data", "unresynced", ins.address, "", ""))
                        done = True
                    break
                if ins.address in call_targets and ins.address != cur and ins.address <= site:
                    events.append((ins.address, "split", "call-target-midstream", 0,
                                   raw_text[ins.address - sva:ins.address - sva + 6].hex(), ""))
                    cur = ins.address
                    splits.append(ins.address)
                    scanning = ins.address
                    acted = True
                    break
                if m == "int3":
                    if prev_term is not None:
                        _ta, _tk, _te = prev_term
                        if end < sva + ssize and raw_text[end - sva] == 0xCC:
                            prev_term = None
                        else:
                            ev = _eval(end, _ta, _te, _tk, cur, site)
                            events.append(ev)
                            if ev[1] == "split":
                                cur = end
                                splits.append(end)
                            scanning = end
                            prev_term = None
                            acted = True
                            break
                    continue
                if prev_term is not None:
                    _ta, _tk, _te = prev_term
                    ev = _eval(ins.address, _ta, _te, _tk, cur, site)
                    events.append(ev)
                    if ev[1] == "split":
                        cur = ins.address
                        splits.append(ins.address)
                    scanning = ins.address
                    prev_term = None
                    acted = True
                    break
                is_term = (m == "ret") or (m == "jmp" and "[" not in op and ":" not in op)
                if is_term:
                    prev_term = (ins.address, m, end)
            if not acted:
                done = True
            if scanning >= site:
                done = True
        return cur, splits, events

    from collections import Counter
    ev_tally = Counter()
    final = {}
    res = {}
    for s in sites:
        host, splits, events = resolve(s)
        final[s] = host
        res[s] = (host, splits, events)
        for ev in events:
            ev_tally[(ev[1], ev[2])] += 1
    uniq2 = {}
    for s, h in final.items():
        uniq2.setdefault(h, []).append(s)
    host_str2 = ";".join("0x%08x:" % h + ",".join("0x%08x" % x for x in sorted(uniq2[h]))
                         for h in sorted(uniq2))
    got_sha = hashlib.sha256(host_str2.encode()).hexdigest()
    n_agree = sum(1 for s in sites if final[s] == hosts_raw[s])
    n_diff = 301 - n_agree
    check("s3:agree-266", n_agree == 266, n_agree)
    check("s3:diff-35", n_diff == 35, n_diff)
    check("s3:uniq-287", len(uniq2) == 287, len(uniq2))
    check("s3:final-sha", got_sha == FINAL_SHA, got_sha)
    check("s3:ev3-vector-b6bf", final[0x6F12B6BF] == 0x6F12B6A0, hex(final[0x6F12B6BF]))
    check("s3:ev3-vector-35a", final[0x6F76335A] == 0x6F762EF0, hex(final[0x6F76335A]))
    tally_expect = {("label", "same-body"): 246, ("split", "shape:prolog-55"): 21,
                    ("split", "call-target"): 15, ("split", "call-target-midstream"): 8,
                    ("split", "data-resync"): 2, ("dead", "jmp-over"): 56, ("dead", "other-dead"): 2}
    check("s3:event-tally", dict(ev_tally) == tally_expect, dict(ev_tally))
    # extent 包含（终宿主独立走查：站前无真切分/无瓦界/无数据区＝站∈[终宿主,体尾)）
    def extent_contains(h, site):
        scanning = h
        budget = [0]
        while True:
            budget[0] += 1
            if budget[0] > 20000:
                return False
            prev_term = None
            nxt = None
            for ins in md.disasm(raw_text[scanning - sva:scanning - sva + 0x1000], scanning):
                end = ins.address + ins.size
                m = ins.mnemonic
                op = ins.op_str
                if m in DATA_MARK:
                    return False
                if ins.address > site:
                    return True
                if m == "int3":
                    if prev_term is not None:
                        _ta, _tk, _te = prev_term
                        if end < sva + ssize and raw_text[end - sva] == 0xCC:
                            return False
                        ev = _eval(end, _ta, _te, _tk, h, site)
                        nxt = (ev[1], end)
                        break
                    continue
                if prev_term is not None:
                    _ta, _tk, _te = prev_term
                    ev = _eval(ins.address, _ta, _te, _tk, h, site)
                    nxt = (ev[1], ins.address)
                    break
                is_term = (m == "ret") or (m == "jmp" and "[" not in op and ":" not in op)
                if is_term:
                    prev_term = (ins.address, m, end)
            if nxt is None:
                return False
            if nxt[0] == "split":
                return False
            scanning = nxt[1]
    n_efail = sum(1 for s in sites if not extent_contains(final[s], s))
    check("s3:extent-301", n_efail == 0, "extent 包含失配 %d/301" % n_efail)
    ds_zones = []
    for ti in range(len(starts)):
        ts = starts[ti]
        te = starts[ti + 1] if ti + 1 < len(starts) else sva + ssize
        pos = ts
        for ins in md.disasm(raw_text[ts - sva:te - sva], ts):
            pos = ins.address + ins.size
        if pos < te:
            ds_zones.append((pos, te))
    ds_pos = [z[0] for z in ds_zones]
    all_splits = sorted({p for s in sites for p in res[s][1]})
    n_near = 0
    for P in all_splits:
        i = bisect.bisect_left(ds_pos, P - 0x800)
        while i < len(ds_pos) and ds_pos[i] < P + 0x800:
            z = ds_zones[i]
            if not (z[1] <= P or P <= z[0]):
                n_near += 1
            i += 1
    check("s3:splits-near-desync-0", n_near == 0, n_near)
    w("S3＝逐站顺序链走查引擎（标签感知：终结符后续 P 先查 call 目标/跨界分支源/同体分支源，"
      "同体标签＝早退块越块续体不切分〔零桥教训 136/158 形态〕；未瞄准续体按形态审：prolog/"
      "模板族＝切分，epilog-pop/jmp 越跳区＝死字节；跳表数据区（ring0/系统指令伪流标记）"
      "向前重同步至 call/跳瞄准入口）：AGREE %d／改判 %d（34 真无缝段站＋b6bf 撤回）；唯一宿主 "
      "287；终表 sha256 %s…（宿主:站分号串口径）；事件计数＝同体标签 246·形态切分 21·call 目标"
      "切分 15·位流中 call 切分 8·数据区重同步 2·死字节 58；extent 区间包含 %d/301 失配；"
      "切分点 desync 邻近＝0（census 完备）。" % (
          n_agree, n_diff, FINAL_SHA[:16], n_efail))

    # ---------------- S4 EV3「无缝正名两笔」撤回勘正 ----------------
    def pin(va, hx):
        got = raw_text[va - sva:va - sva + len(bytes.fromhex(hx))].hex()
        return got == hx, got

    for va, hx in ((0x6F12B6A0, "558bec51568bf189"), (0x6F12B6AE, "7509"),
                   (0x6F12B6B6, "c20400"), (0x6F12B6B9, "53578b7d0857"),
                   (0x6F762EF0, "558bec6aff68"), (0x6F762F3B, "0f84a6030000"),
                   (0x6F762F4C, "0f8495030000"), (0x6F7632E2, "e917010000"),
                   (0x6F7632E7, "0f57c0c745cc")):
        ok, got = pin(va, hx)
        check("s4:pin-%08x" % va, ok, "%s!=%s" % (got, hx))
    # 分支源解码对拍（capstone IMM=绝对目标·零桥教训 156）
    def branch_target(va):
        for ins in md.disasm(raw_text[va - sva:va - sva + 8], va):
            return ins.mnemonic, int(ins.op_str, 16)
        return None, None
    mn, tgt = branch_target(0x6F12B6AE)
    check("s4:jne-b6ae->b6b9", mn == "jne" and tgt == 0x6F12B6B9, "%s->%s" % (mn, hex(tgt)))
    mn, tgt = branch_target(0x6F762F3B)
    check("s4:je-2f3b->32e7", mn == "je" and tgt == 0x6F7632E7, "%s->%s" % (mn, hex(tgt)))
    mn, tgt = branch_target(0x6F762F4C)
    check("s4:je-2f4c->32e7", mn == "je" and tgt == 0x6F7632E7, "%s->%s" % (mn, hex(tgt)))
    mn, tgt = branch_target(0x6F7632E2)
    check("s4:jmp-32e2->33fe", mn == "jmp" and tgt == 0x6F7633FE, "%s->%s" % (mn, hex(tgt)))
    # 0x6f12b6a0 双入口证据＋标签零 call
    call_b6a0 = [hex(x) for x in call_srcs.get(0x6F12B6A0, [])]
    check("s4:call-b6a0-from-6f12d061", call_b6a0 == ["0x6f12d061"], call_b6a0)
    jm = [x[0] for x in tgt_srcs.get(0x6F12B6A0, [])]
    check("s4:jmp-b6a0-from-6f12b734", jm == [0x6F12B734], [hex(x) for x in jm])
    check("s4:b6b9-not-call-target", 0x6F12B6B9 not in call_targets,
          "0x6f12b6b9 非 call 目标＝纯慢径标签")
    check("s4:32e7-not-call-target", 0x6F7632E7 not in call_targets,
          "0x6f7632e7 非 call 目标＝纯缺省支带标签")
    check("s4:b6b9-srcs", sorted(x[0] for x in tgt_srcs.get(0x6F12B6B9, [])) == [0x6F12B6AE],
          "0x6f12b6b9 唯一分支源＝体内 jne@0x6f12b6ae")
    check("s4:32e7-srcs", sorted(x[0] for x in tgt_srcs.get(0x6F7632E7, [])) == [0x6F762F3B, 0x6F762F4C],
          "0x6f7632e7 分支源＝体内 je@0x6f762f3b/2f4c")
    w("S4＝EV3「无缝正名两笔」撤回勘正（机器铁证·勘正连原宿主正名一起落档〔零桥教训 105〕）：")
    w("  ①站 0x6f12b6bf 真宿主＝0x6f12b6a0（EV3 D6.a 所钉 0x6f12b6b9 撤回）：0x6f12b6a0="
      "55 8b ec 51 56 8b f1 89 序言体；体内 jne 0x6f12b6b9 @0x6f12b6ae（75 09）＝快径 ret 4 "
      "@0x6f12b6b6（c2 04 00）后的慢径标签——0x6f12b6b9=53 57 8b 7d 08 57 非独立体入口"
      "（非 call 目标·唯一分支源＝体内 jne）；0x6f12b6a0 真入口证据＝call @0x6f12d061"
      "（e8 3a e6 ff ff）＋jmp @0x6f12b734（e9 67 ff ff ff）＝e0302 事实 93「shadow 键查 "
      "0x6f12b6a0」既档名回正。")
    w("  ②站 0x6f76335a 真宿主＝0x6f762ef0（EV3 D6.b 所钉 0x6f7632e7 撤回）：0x6f762ef0="
      "55 8b ec 6a ff 68（SEH 序言体）；体内 je 0x6f7632e7 @0x6f762f3b（0f 84 a6 03 00 00）"
      "与 @0x6f762f4c（0f 84 95 03 00 00）＝缺省支带标签（非 call 目标）；0x6f7632e2 jmp "
      "0x6f7633fe（e9 17 01 00 00）＝同体内转移；E-0279 ㉔①「缺省支带 0x6f7632e7」本名即"
      "标签语义＝既档与撤回读法一致。")
    w("  ③EV3 D6 勘正机理＝「ret/跳转终结符后续」被误读无缝体首——两笔实为早退块越块续体"
      "（零桥教训 136/158 形态）：EV3 的线性可达与字节钉值本身无误，缺分支源同体核查一步；"
      "EV3 D5 历史宿主表（5af03810…）在档原样保留，本刀终表（ce1e2738…）按机器读数取代。")

    # ---------------- S5 35 缝站逐站钉 ----------------
    SEAM_EXPECT = {
        0x6F04BB6C: (0x6F04BB60, [(0x6F04BB60, "shape", "558bec538b5d")]),
        0x6F060FF1: (0x6F060E80, [(0x6F060E60, "shape", "558bec8b550c"), (0x6F060E70, "shape", "558bec8b550c"), (0x6F060E80, "shape", "558bec6aff68")]),
        0x6F070DB6: (0x6F070BB0, [(0x6F070BA0, "shape", "558bec8b4508"), (0x6F070BB0, "call", "558bec6aff68")]),
        0x6F07D88C: (0x6F07D880, [(0x6F07D880, "shape", "558bec538b5d")]),
        0x6F090CD8: (0x6F090C90, [(0x6F090C90, "call", "558bec83ec08")]),
        0x6F0A01E8: (0x6F0A01D0, [(0x6F0A01D0, "call", "558bec538bd9")]),
        0x6F12AF9C: (0x6F12AF90, [(0x6F12AF90, "shape", "558bec538b5d")]),
        0x6F12B6BF: (0x6F12B6A0, [(0x6F12B6A0, "call", "558bec51568b")]),
        0x6F171D68: (0x6F171D50, [(0x6F171D50, "call", "558bec538bd9")]),
        0x6F178EDC: (0x6F178ED0, [(0x6F178ED0, "shape", "558bec538b5d")]),
        0x6F189B4F: (0x6F189B20, [(0x6F189B20, "call", "558bec83ec08")]),
        0x6F189B91: (0x6F189B20, [(0x6F189B20, "call", "558bec83ec08")]),
        0x6F18A92C: (0x6F18A920, [(0x6F18A920, "shape", "558bec538b5d")]),
        0x6F18A97C: (0x6F18A970, [(0x6F18A970, "shape", "558bec538b5d")]),
        0x6F196C8A: (0x6F196C60, [(0x6F196B10, "call", "558bec51538b"), (0x6F196C50, "call", "b22ee8af9af8"), (0x6F196C60, "call", "558bec6aff68")]),
        0x6F1A6078: (0x6F1A6060, [(0x6F1A6060, "call", "558bec538bd9")]),
        0x6F1F8485: (0x6F1F8470, [(0x6F1F8470, "shape", "558bec8b4d08")]),
        0x6F26B828: (0x6F26B810, [(0x6F26B7D0, "shape", "558bec568bf1"), (0x6F26B810, "call", "558bec538bd9")]),
        0x6F6CBDF1: (0x6F6CBB20, [(0x6F6CBB20, "call", "558becb84010")]),
        0x6F6CBEED: (0x6F6CBB20, [(0x6F6CBB20, "call", "558becb84010")]),
        0x6F6CC1DF: (0x6F6CBFB0, [(0x6F6CBB20, "call", "558becb84010"), (0x6F6CBFB0, "data-resync", "558bec81ec40")]),
        0x6F6CC2B2: (0x6F6CBFB0, [(0x6F6CBB20, "call", "558becb84010"), (0x6F6CBFB0, "data-resync", "558bec81ec40")]),
        0x6F713B8B: (0x6F713B20, [(0x6F713920, "call", "558bec83ec40"), (0x6F713B20, "call", "558bec81ec0c")]),
        0x6F762B84: (0x6F762860, [(0x6F762860, "call", "558bec6aff68")]),
        0x6F77930C: (0x6F779300, [(0x6F779300, "shape", "558bec538b5d")]),
        0x6F7DFCA6: (0x6F7DFC90, [(0x6F7DFC90, "shape", "558bec51538b")]),
        0x6F7E4D0C: (0x6F7E4D00, [(0x6F7E4D00, "shape", "558bec538b5d")]),
        0x6F7E4E3C: (0x6F7E4E30, [(0x6F7E4E30, "shape", "558bec538b5d")]),
        0x6F7E892D: (0x6F7E88C0, [(0x6F7E88C0, "call", "558bec6aff68")]),
        0x6F7EAF9C: (0x6F7EAF90, [(0x6F7EAF90, "shape", "558bec538b5d")]),
        0x6F7EE5BF: (0x6F7EE270, [(0x6F7EE1D0, "shape", "558bec535657"), (0x6F7EE270, "call", "558bec6aff68")]),
        0x6F7EE688: (0x6F7EE270, [(0x6F7EE1D0, "shape", "558bec535657"), (0x6F7EE270, "call", "558bec6aff68")]),
        0x6F7EF8EC: (0x6F7EF8E0, [(0x6F7EF8E0, "shape", "558bec538b5d")]),
        0x6F7EF93C: (0x6F7EF930, [(0x6F7EF930, "shape", "558bec538b5d")]),
        0x6F7EFBCF: (0x6F7EFBB0, [(0x6F7EFBB0, "call", "558bec51568b")]),
    }
    for s, (hf, sp) in sorted(SEAM_EXPECT.items()):
        host, splits, events = res[s]
        ok = host == hf and splits == [p for p, _w, _c in sp]
        detail = []
        if ok:
            for p, why, cont in sp:
                ev = [e for e in events if e[0] == p][0]
                tag_ok = (why == "data-resync" and ev[2] == "data-resync") or ev[2].startswith(why)
                if not tag_ok or ev[4] != cont:
                    ok = False
                    detail.append((hex(p), ev[2], ev[4], cont))
        check("s5:seam-%08x" % s, ok, detail or "%d splits" % len(sp))
    w("S5＝34 真无缝段站＋b6bf 撤回站逐站钉（站→终宿主→切分点链·形态/call 源/数据区重同步全对拍）："
      "切分入口分类＝prolog-55 形态无缝入口 20 位（55 8b ec 系·含 SEH 形 6 位）＋call 目标入口 "
      "15 位（call 源数 1..61）＋数据区重同步入口 1 位（0x6f6cbfb0＝0x6f6cbb20 体后跳表 "
      "6×dword 0x6f6cbcba..bcdd 无缝直落·序言＋栈 cookie＋sub esp,0xc40·call 源 0x6f6cc682）；"
      "0x6f1f8485 缝（0x6f1f8470）＝e0328 L410/EV⑤ 既档 JASS StringHash 包装名回正；"
      "0x6f196c8a 缝链含 0x6f196c50＝b2 2e e8 af 9a f8 非 55 形入口（call 源 0x6f194191·"
      "call 目标优先规则坐实）。")

    # ---------------- S6 通道 B＋既档 join ----------------
    def qualified(A, hcc):
        if A == hcc:
            return True
        if raw_text[A - 1 - sva] == 0xCC:
            return True
        for back in range(1, 8):
            st = A - back
            if st < hcc:
                break
            for ins in md.disasm(raw_text[st - sva:st - sva + back + 4], st):
                if ins.address + ins.size == A and ins.mnemonic in ("ret", "jmp", "int3"):
                    return True
                break
        return False

    def anchorB(s):
        hcc = hosts_raw[s]
        pos = s
        while pos > hcc:
            idx = raw_text.rfind(b"\x55\x8b\xec", hcc - sva, pos - sva)
            if idx < 0:
                return None
            A = sva + idx
            if qualified(A, hcc):
                return A
            pos = A
        return None

    n_bok = 0
    b_zero = []
    b_other = []
    for s in sites:
        B = anchorB(s)
        if B == final[s]:
            n_bok += 1
        elif B is None:
            b_zero.append(s)
        else:
            b_other.append((s, B))
    check("s6:anchorB-291", n_bok == 291, n_bok)
    check("s6:anchorB-zero-8", sorted(b_zero) == sorted(
        [0x6F04973F, 0x6F078CC2, 0x6F07A93A, 0x6F16EBD5, 0x6F1A0E17, 0x6F335537,
         0x6F7FBA4A, 0x6F7FBA54]), [hex(x) for x in sorted(b_zero)])
    check("s6:anchorB-other-2", sorted(x[0] for x in b_other) == sorted([0x6F6CC1DF, 0x6F6CC2B2])
          and all(x[1] == 0x6F6CBB20 for x in b_other),
          [(hex(s), hex(b)) for s, b in b_other])
    CALIB = [
        (0x6F332A98, 0x6F332A80, "E-0134 s5"),
        (0x6F775F9D, 0x6F775F90, "e0302 R141 事实88"),
        (0x6F7769CC, 0x6F7769C0, "e0302 R150 CONT-c"),
        (0x6F07C31D, 0x6F07C2B0, "e0325 R379③"),
        (0x6F07A93A, 0x6F07A930, "E-0221 事实⑤ 站1"),
        (0x6F07A9B7, 0x6F07A990, "E-0221 事实⑤ 站2（本刀勘正宿主）"),
        (0x6F07AA2B, 0x6F07A990, "E-0221 事实⑤ 站3（本刀勘正宿主）"),
        (0x6F17F2E8, 0x6F17F2D0, "E-0096"),
        (0x6F078F65, 0x6F078EA0, "E-0168 表1"),
        (0x6F0790B5, 0x6F078FF0, "E-0168 表2"),
        (0x6F76A428, 0x6F76A410, "E-0279 ㉒① QUERY"),
        (0x6F76979C, 0x6F769790, "E-0279 ㉑①"),
        (0x6F177183, 0x6F177160, "E-0279 intern"),
        (0x6F17942F, 0x6F179410, "E-0279 第二表"),
        (0x6F332C18, 0x6F332C00, "E-0279 环境表"),
        (0x6F776B28, 0x6F776B10, "R141 名单余下"),
        (0x6F12B6BF, 0x6F12B6A0, "e0302 事实93"),
        (0x6F1F8485, 0x6F1F8470, "e0328 L410/EV⑤"),
        (0x6F76335A, 0x6F762EF0, "E-0279 ㉔①（标签语义）"),
    ]
    n_cal_ok = sum(1 for st, exp, _lab in CALIB if final[st] == exp)
    check("s6:calibration-19", n_cal_ok == 19, "%d/19" % n_cal_ok)
    # FUN_6f07a930 站2/站3 勘正字节钉（cc 分离第二函数）
    for va, hx in ((0x6F07A930, "565733f6ffb6e86e"), (0x6F07A98D, "c3"),
                   (0x6F07A98E, "cccc"), (0x6F07A990, "558bec51")):
        ok, got = pin(va, hx)
        check("s6:pin-%08x" % va, ok, "%s!=%s" % (got, hx))
    w("S6＝通道 B（最近 55 8b ec 锚·入口资格＝瓦起∪前置 cc∪回溯 1..7B 终结符尾解码）对合："
      "291/301 锚＝终宿主；零命中 8 站＝宿主序言非 55 形（0x6f07a930=56 57 33 f6 等带界登记）；"
      "失配 2 站（0x6f6cc1df/2b2→锚读 0x6f6cbb20）＝通道 B 数据区盲（锚被跳表伪流遮蔽）"
      "——引擎 data-resync＋call 目标证据裁决（通道 B 数据盲沿留注记）。"
      "19 处既档站-宿主 join 全对合，其中三处为本刀勘正后回正：")
    w("  ①E-0221 事实⑤「FUN_6f07a930 站2/站3」（0x6f07a9b7/0x6f07aa2b）→真宿主 0x6f07a990＝"
      "勘正（字节铁证：FUN_6f07a930 体尾 ret @0x6f07a98d＋cc cc @0x6f07a98e＋55 8b ec 51 "
      "@0x6f07a990＝cc 分离第二函数；FUN_6f07a930 序言=56 57 33 f6（非 55 形）体 [..,a98e) "
      "仅含站1 0x6f07a93a；事实⑤的走查行为描述归站1 函数，站2/3 属 0x6f07a990 体〔类似查找"
      "变体〕——EV S4 消费类标 CMP_HASH 站窗读数不受影响，宿主归属勘正）。")
    w("  ②e0328 L410/EV⑤ JASS StringHash 包装 0x6f1f8470：站 0x6f1f8485 真宿主＝0x6f1f8470＝"
      "既档名回正（EV3 历史表在该站挂 0x6f1f83e0＝假宿主；切分点续体 55 8b ec 8b 4d 08="
      "SHWRAPPER 全形既钉）。")
    w("  ③e0302 事实 93「shadow 键查 0x6f12b6a0」＝站 0x6f12b6bf 真宿主＝既档名回正（EV3 D6.a "
      "撤回·见 S4①）；EV3 未决 12「e0302 extent 横跨三无缝段勘正候选」本刀裁决＝无需 extent "
      "拆分：b6b9 段为 0x6f12b6a0 体之慢径（一体两径），e0302 原文不动·此裁决随本节归档。")

    # ---------------- S7 终表与结论 ----------------
    w("S7＝终表与结论：")
    w("  终表＝301 站/287 宿主（EV3 历史表 301/283 由本表按机器读数取代）：单站宿主 274·双站 "
      "10·三站 1（0x6f7f1a20：0x6f7f1ae8/1b3e/1b7c）·四站 1（0x6f6cbb20：0x6f6cbdf1/cbeed）"
      "＋双站（0x6f6cbfb0：0x6f6cc1df/2b2）；0x6f6cbb20 call 源 61 处＝ hottest 哈希用户 helper。")
    w("  引擎口径机器可复核性＝三通道互证：①cc 回扫（EV3 BOUNDS+linear_reach 原法）②序言锚回溯"
      "（55 8b ec＋入口资格）③顺序链走查（分支源同体核查＋形态审＋call 目标位流切分＋数据区"
      "重同步）；extent 区间包含（终宿主独立走查至体尾）301/301 全过；切分点 desync 邻近零。")
    w("  未决（沿留，接原表续号）：")
    w("  15. 全 .text 体级重建（瓦界∪无缝切分∪数据区重同步全域 tiling）＝按需沿留（本刀仅对 "
      "301 站链铺开；148 desync 瓦数据区分支 census 未覆盖为已登记边界）。")
    w("  16. 通道 B 数据区盲修正（锚搜索加数据区检测）＝按需沿留（本刀两站以引擎裁决兜底）。")
    w("  17. 35 缝站宿主业务名逐个（各消费者域档按需；本刀只定谳宿主地址与入口性质）。")
    w("  逐站表（site｜H_cc｜H_final｜类）：")
    for s in sites:
        cls = "AGREE" if final[s] == hosts_raw[s] else "SEAM"
        w("    0x%08x 0x%08x 0x%08x %s" % (s, hosts_raw[s], final[s], cls))
    for s in sorted(SEAM_EXPECT):
        hf, sp = SEAM_EXPECT[s]
        txt = ";".join("0x%08x(%s,%s)" % (p, why, cont) for p, why, cont in sp)
        w("    缝 0x%08x → 0x%08x 切分[%s]" % (s, hf, txt))

    print("engine time %.1fs" % (time.time() - t0))


if __name__ == "__main__":
    main()
    if FAILS:
        print("SELF-CHECK FAIL (%d):" % len(FAILS))
        for f in FAILS:
            print("  -", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d checks)" % NCHECK[0])
    if WRITE:
        os.makedirs(os.path.dirname(SUMM), exist_ok=True)
        payload = ("\n".join(LINES) + "\n").encode("utf-8")
        with open(SUMM, "wb") as f:
            f.write(payload)
        print("summary written:", SUMM)
        print("summary sha256:", sha256_file(SUMM))
    if os.environ.get("HSW_CHECK") == "1":
        disk = open(SUMM, "rb").read()
        want = ("\n".join(LINES) + "\n").encode("utf-8")
        print("CHECK:", "SAME" if disk == want else "DIFF",
              hashlib.sha256(disk).hexdigest())
        if disk != want:
            sys.exit(2)
