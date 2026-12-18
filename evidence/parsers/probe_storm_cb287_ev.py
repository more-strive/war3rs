#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""STORM-CB287-EV 主探针（storm 线纯取证窗 2026-12-19；E-0221 沿留2/E-0181 未决2 余半「另刀」）：
Storm!287 七参转发体（0x23670→0x23260）业务身份与调用方全谱＝导出表逐项对合＋双体转录＋三通道 caller 复钉。
  S0 身份（Storm.dll/Game.dll 哈希门＋image_base）；
  S1 Storm 导出表逐项对合（目录字段/460 非空全表重算 vs e0033 摘要逐行/全表 sha/邻域行钉/
     具名 54 不覆盖两靶；勘正候选：267=0x22a90 vs E-0181 事实⑤「非导出」）；
  S2 Storm!287 own-body 全转录（[0x23670,0x23690) 13 条三元组/ret 0x18 尾〔勘正 E-0181 ret 0x1c〕/
     push 形状＝6 实参＋插 0/callee 视角参序/紧邻 295 零垫）；
  S3 Storm!291 own-body extent/census（[0x23260,0x23664)＝7 参 stdcall 核/5×ret 0x1c/int3×12 尾垫/
     call census 12 站〔0x7de0=E-0181 事实①哈希原语 join/0x1c790 logger/0x2be40 堆释放 e0061 join〕/
     IAT 引用机械解析/data 常量普查〔CS 0x1504c2fc〕）；
  S4 Storm.dll caller 三通道（0x23670: E8/E9/imm32 全零；0x23260: E8 恰 10 站逐站边界验证＋宿主归属
     〔导出锚：0x23687∈287/0x23256∈269〔own-body 13 条转录·ret 0x14〕/0x22775∈292；其余 7 站 cc 回扫＋线性可达〕
     ＋push 窗口 8 形/269＝Storm 内部热用恰 15 站逐站解码验证）；
  S5 Game.dll 三通道（Storm 序号导入 112 重解 vs e0033 升序集合全等/287∉·291∈·269∈·267∈·288∈/
     291 IAT 槽 0x6f94e71c＋jmp thunk 0x6f819196 字节钉/thunk E8 恰一站 0x6f6f0ed9＋E9=0/
     slot/thunk/两 Storm VA 全文件 dword 面）；
  S6 结论与沿留。
钉值纪律：期望值全部机械摘自本窗探索实跑（.local/storm-cb287-ev/ explore1–4）与在档证据
（E-0221 事实①/勘正候选①/E-0181 事实④⑤/E-0033 摘要/E-0044/E-0061/E-0098/E-0172 事实2③）。
零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates/。
用法：python -I probe_storm_cb287_ev.py [--write]（--write 需 FAIL=0；双跑同 sha256）
摘要：evidence/summaries/storm-cb287-ev.txt（纯 LF；无时间戳/无环境值）。
"""
import hashlib
import os
import re
import struct
import sys
from bisect import bisect_left

from capstone import Cs, CS_ARCH_X86, CS_MODE_32

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "storm-cb287-ev.txt")
STORM_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
GAME_PATH = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
E0033_ORD = os.path.join(ROOT, "evidence", "summaries", "e0033-storm-ordinals.txt")
E0033_IMP = os.path.join(ROOT, "evidence", "summaries", "e0033-gamedll-imports.txt")

SHA_STORM = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

T287 = 0x15023670   # Storm!287
T291 = 0x15023260   # Storm!291
T269 = 0x15023240   # Storm!269（转发同族邻位）
FAILS = []
LINES = []
NCHECK = [0]


def check(name, ok, detail=""):
    NCHECK[0] += 1
    if not ok:
        FAILS.append("%s :: %s" % (name, detail))
    print("[%s] %s%s" % ("PASS" if ok else "FAIL", name, "" if ok else " :: " + str(detail)))


def out(line=""):
    LINES.append(line)
    print(line)


def load_pe(path):
    data = open(path, "rb").read()
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return data, base, secs


def va2off(secs, va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def parse_exports(data, base, secs):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    dd = e + 24 + 96
    exp_rva, exp_sz = struct.unpack_from("<II", data, dd)
    eo = va2off(secs, base + exp_rva)
    ordb = struct.unpack_from("<I", data, eo + 16)[0]
    nfuncs, nnames = struct.unpack_from("<II", data, eo + 20)
    afun = va2off(secs, base + struct.unpack_from("<I", data, eo + 28)[0])
    anam = va2off(secs, base + struct.unpack_from("<I", data, eo + 32)[0])
    aord = va2off(secs, base + struct.unpack_from("<I", data, eo + 36)[0])
    table = {}
    for i in range(nfuncs):
        rva = struct.unpack_from("<I", data, afun + i * 4)[0]
        if rva:
            table[ordb + i] = base + rva
    named = {}
    for j in range(nnames):
        nrva = struct.unpack_from("<I", data, anam + j * 4)[0]
        no = va2off(secs, base + nrva)
        nm = data[no:data.index(b"\0", no)].decode("ascii", "replace")
        oi = struct.unpack_from("<H", data, aord + j * 2)[0]
        named[ordb + oi] = nm
    return dict(rva=exp_rva, size=exp_sz, base=ordb, nfuncs=nfuncs, nnames=nnames,
                table=table, named=named)


def parse_storm_imports(data, base, secs):
    e = struct.unpack_from("<I", data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", data, e + 24 + 96 + 8)[0]
    io = va2off(secs, base + imp_rva)
    iat_names = {}
    while True:
        oft, _, _, nmrva, ft = struct.unpack_from("<IIIII", data, io)
        if nmrva == 0 and ft == 0:
            break
        dll = "?"
        if nmrva:
            no = va2off(secs, base + nmrva)
            dll = data[no:data.index(b"\0", no)].decode("ascii", "replace")
        iat_rva = struct.unpack_from("<I", data, io + 16)[0]
        src = oft if oft else ft
        oo = va2off(secs, base + src)
        k = 0
        while True:
            thunk = struct.unpack_from("<I", data, oo + k * 4)[0]
            if thunk == 0:
                break
            if thunk & 0x80000000:
                nm = "#%d" % (thunk & 0x7FFFFFFF)
            else:
                hno = va2off(secs, base + thunk)
                nm = data[hno + 2:data.index(b"\0", hno + 2)].decode("ascii", "replace")
            iat_names[base + iat_rva + k * 4] = "%s!%s" % (dll, nm)
            k += 1
        io += 20
    return iat_names


def parse_game_storm_import(data, base, secs):
    """返回 (升序序号列表, {slot_va: ordinal})"""
    e = struct.unpack_from("<I", data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", data, e + 24 + 96 + 8)[0]
    io = va2off(secs, base + imp_rva)
    while True:
        oft, _, _, nmrva, _ft = struct.unpack_from("<IIIII", data, io)
        if nmrva == 0 and oft == 0 and struct.unpack_from("<I", data, io + 12)[0] == 0:
            break
        no = va2off(secs, base + nmrva)
        dll = data[no:data.index(b"\0", no)].decode("ascii", "replace")
        if dll.lower().startswith("storm"):
            iat_rva = struct.unpack_from("<I", data, io + 16)[0]
            oo = va2off(secs, base + oft)
            slot_ord = {}
            k = 0
            while True:
                thunk = struct.unpack_from("<I", data, oo + k * 4)[0]
                if thunk == 0:
                    break
                if thunk & 0x80000000:
                    slot_ord[base + iat_rva + k * 4] = thunk & 0x7FFFFFFF
                k += 1
            return sorted(slot_ord.values()), slot_ord
        io += 20
    return [], {}


def rel32_scan(data, secs, targets, only_text=True):
    """raw E8/E9 扫描（含边界前样本），返回 {target: [(station, kind)]}"""
    hits = {}
    for tgt in targets:
        hits[tgt] = []
    for nm, sva, vsize, raw, rsize in secs:
        if only_text and nm != ".text":
            continue
        blob = data[raw:raw + rsize]
        for j in range(len(blob) - 5):
            if blob[j] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", blob, j + 1)[0]
                t = sva + j + 5 + rel
                if t in hits:
                    hits[t].append((sva + j, "call" if blob[j] == 0xE8 else "jmp"))
    return hits


def imm32_scan(data, secs, targets):
    """全映像（按节 raw 区）4 字节 LE 绝对引用，返回 {target: [(off, secname)]}"""
    hits = {}
    for tgt in targets:
        pat = struct.pack("<I", tgt)
        found = []
        for nm, sva, vsize, raw, rsize in secs:
            blob = data[raw:raw + rsize]
            start = 0
            while True:
                k = blob.find(pat, start)
                if k < 0:
                    break
                found.append((raw + k, nm))
                start = k + 1
        hits[tgt] = found
    return hits


def cc_back_host(data, va2off_f, secs, st, md, limit=0x2000):
    """站宿主候选：自站向前回扫（跳过非 cc 字节→cc 垫→候选=垫后首非 cc 字节）；再线性可达验证。
    注意 cc=1 单字节对齐垫会产生假候选（零桥教训 152）；导出锚归属优先于本候选。
    返回 (candidate, cc_run_len, reach_ok, prev_instr)"""
    o = va2off_f(secs, st)
    k = 0
    while k < limit and data[o - k - 1] != 0xCC:
        k += 1
    if k >= limit:
        return None, k, False, None
    j = k
    while j < limit and data[o - j - 1] == 0xCC:
        j += 1
    cand = st - j - 1
    blob = data[va2off_f(secs, cand): o + 16]
    reach = False
    prev = None
    for ins in md.disasm(blob, cand):
        pos = ins.address + ins.size
        if pos == st:
            reach = True
            prev = ins
            break
        if ins.address >= st or pos > st:
            break
    return cand, j - k, reach, prev


def push_window(data, va2off_f, secs, st, md, back=0x28):
    o = va2off_f(secs, st - back)
    seq = []
    for ins in md.disasm(data[o:o + back + 8], st - back):
        if ins.address >= st:
            break
        seq.append(ins)
    pushes = [i for i in seq if i.mnemonic == "push"]
    return pushes[-8:]


def fmt_ins(ins):
    return "0x%08x|%s|%s|%s" % (ins.address, ins.bytes.hex(" "), ins.mnemonic, ins.op_str)


def main():
    storm = open(STORM_PATH, "rb").read()
    game = open(GAME_PATH, "rb").read()
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    sh_s = hashlib.sha256(storm).hexdigest()
    sh_g = hashlib.sha256(game).hexdigest()

    out("# STORM-CB287-EV：Storm!287 七参转发体业务身份与调用方全谱（零桥）")
    out("subject: Storm.dll sha256=%s / Game.dll sha256=%s" % (sh_s, sh_g))
    check("S0.storm-hash", sh_s == SHA_STORM, sh_s)
    check("S0.game-hash", sh_g == SHA_GAME, sh_g)

    sb, ssec = None, None
    data_s, sb, ssec = load_pe(STORM_PATH)
    data_g, gb, gsec = load_pe(GAME_PATH)
    out("storm image_base=0x%08x / game image_base=0x%08x" % (sb, gb))
    check("S0.bases", sb == 0x15000000 and gb == 0x6F000000, "0x%08x/0x%08x" % (sb, gb))

    # ============ S1 导出表逐项对合 ============
    exp = parse_exports(data_s, sb, ssec)
    out("")
    out("## S1 Storm 导出表逐项对合")
    out("directory: rva=0x%x size=0x%x Base=%d NumberOfFunctions=%d NumberOfNames=%d nonempty=%d"
        % (exp["rva"], exp["size"], exp["base"], exp["nfuncs"], exp["nnames"], len(exp["table"])))
    check("S1.dir", (exp["rva"], exp["size"], exp["base"], exp["nfuncs"], exp["nnames"]) ==
          (0x45DC0, 0x154A, 101, 814, 54), "")
    check("S1.nonempty460", len(exp["table"]) == 460, len(exp["table"]))

    # e0033 摘要逐行对拍（全表 460 行；具名行带名字串尾列）
    rows = {}
    in_sec = False
    with open(E0033_ORD, "r", encoding="utf-8") as fh:
        for ln in fh:
            ln = ln.rstrip("\n")
            if ln.startswith("## 全量"):
                in_sec = True
                continue
            if in_sec and ln.startswith("## "):
                break
            if in_sec:
                m = re.match(r"^(\d+)\s+0x([0-9a-fA-F]+)\s*(.*)$", ln)
                if m:
                    rows[int(m.group(1))] = int(m.group(2), 16)
    check("S1.e0033-rows460", len(rows) == 460, len(rows))
    mine = {o: exp["table"][o] for o in sorted(exp["table"])}
    check("S1.e0033-full-eq", rows == mine,
          "diff=%s" % [(o, hex(rows.get(o, 0)), hex(mine.get(o, 0)))
                       for o in set(rows) | set(mine) if rows.get(o) != mine.get(o)][:8])

    tbl_sha = hashlib.sha256(
        ("\n".join("%d 0x%08x" % (o, mine[o]) for o in sorted(mine)) + "\n").encode("utf-8")
    ).hexdigest()
    out("full-table sha256 (ordinal va, ascending, LF): %s" % tbl_sha)

    NEIGH = (267, 284, 285, 286, 287, 288, 289, 290, 291, 292, 293, 294, 295, 296, 300)
    for o in NEIGH:
        va = exp["table"].get(o)
        out("  ordinal %d -> 0x%08x%s" % (o, va, ("  name=%s" % exp["named"][o]) if o in exp["named"] else ""))
    for o, want in ((267, 0x15022A90), (287, 0x15023670), (288, 0x15022250),
                    (291, 0x15023260), (292, 0x150226B0), (295, 0x15023690), (300, 0x15023070)):
        check("S1.ord%d" % o, exp["table"].get(o) == want, hex(exp["table"].get(o, 0)))
    named_hit = [o for o in exp["named"] if exp["table"].get(o) in (T287, T291)]
    check("S1.named-not-cover", named_hit == [], named_hit)
    check("S1.named54", len(exp["named"]) == 54, len(exp["named"]))
    out("  勘正候选（归属 E-0181 事实⑤/归属域窗复核）：导出表 267→0x15022a90（机械两源：本表＋e0033 摘要）"
        "＝「0x22a90 内部函数非导出」读法反证；288→0x15022250（存在性查询体，E-0172 #288@0x22253 站一致）。")

    # ============ S2 Storm!287 own-body 全转录 ============
    out("")
    out("## S2 Storm!287 own-body 全转录")
    off = va2off(ssec, T287)
    body = data_s[off:off + (0x15023690 - T287)]
    ins_l = list(md.disasm(body, T287))
    out("extent [0x15023670, 0x15023690) instrs=%d" % len(ins_l))
    check("S2.count12", len(ins_l) == 12, len(ins_l))
    EXPECT_287 = [
        (0x15023670, "55", "push", "ebp"),
        (0x15023671, "8b ec", "mov", "ebp, esp"),
        (0x15023673, "ff 75 1c", "push", "dword ptr [ebp + 0x1c]"),
        (0x15023676, "6a 00", "push", "0"),
        (0x15023678, "ff 75 18", "push", "dword ptr [ebp + 0x18]"),
        (0x1502367b, "ff 75 14", "push", "dword ptr [ebp + 0x14]"),
        (0x1502367e, "ff 75 10", "push", "dword ptr [ebp + 0x10]"),
        (0x15023681, "ff 75 0c", "push", "dword ptr [ebp + 0xc]"),
        (0x15023684, "ff 75 08", "push", "dword ptr [ebp + 8]"),
        (0x15023687, "e8 d4 fb ff ff", "call", "0x15023260"),
        (0x1502368c, "5d", "pop", "ebp"),
        (0x1502368d, "c2 18 00", "ret", "0x18"),
    ]
    for (a, by, mn, op), ins in zip(EXPECT_287, ins_l):
        got = (ins.address, ins.bytes.hex(" "), ins.mnemonic, ins.op_str)
        check("S2.seq@0x%08x" % a, got == (a, by, mn, op), str(got))
        out("  SEQ|%s" % fmt_ins(ins))
    check("S2.retn18", ins_l[-1].op_str == "0x18", ins_l[-1].op_str)
    check("S2.call-target", ins_l[9].op_str == "0x15023260", ins_l[9].op_str)
    # 紧邻 295 零垫：0x2368f 尾字节后直接 0x23690=55（295 序言首字节）
    check("S2.no-pad-to-295", body[-1] == 0x00 and data_s[va2off(ssec, 0x15023690)] == 0x55, "")
    check("S2.cc-before-287", data_s[va2off(ssec, 0x15023664):va2off(ssec, 0x15023670)] == b"\xCC" * 12, "")
    out("  参形：stdcall 6 栈参 [ebp+8..0x1c]＋插 0；push 执行序 [ebp+0x1c],0,[ebp+0x18],[ebp+0x14],"
        "[ebp+0x10],[ebp+0xc],[ebp+0x8] → callee(291) 视角 p1=[ebp+8], p2=0, p3..p7=[ebp+0xc..0x1c]")
    out("  勘正候选（归属 E-0181 事实④）：「0x23670 带 ret 0x1c 大壳」→ 机器读数 ret 0x18（c2 18 00）"
        "＝stdcall 6 参；「七参体」＝7 push（6 实参＋1 字面 0）非 7 栈参。")

    # ============ S3 Storm!291 own-body extent/census ============
    out("")
    out("## S3 Storm!291 own-body extent/census")
    EXT291_END = 0x15023664   # 真尾 ret 之后 int3×12 起点
    off = va2off(ssec, T291)
    body = data_s[off:va2off(ssec, EXT291_END)]
    ins_l = list(md.disasm(body, T291))
    out("extent [0x15023260, 0x15023664) size=0x%x instrs=%d" % (EXT291_END - T291, len(ins_l)))
    end_addr = ins_l[-1].address + ins_l[-1].size
    check("S3.extent-consumed", end_addr == EXT291_END, hex(end_addr))
    check("S3.count337", len(ins_l) == 337, len(ins_l))
    check("S3.prologue", body[:7].hex(" ") == "55 8b ec 83 ec 30 53", body[:7].hex(" "))
    rets = [i for i in ins_l if i.mnemonic == "ret"]
    ret_pin = [(0x15023287, "0x1c"), (0x150232c5, "0x1c"), (0x15023301, "0x1c"),
               (0x15023644, "0x1c"), (0x15023661, "0x1c")]
    got_rets = [(i.address, i.op_str) for i in rets]
    check("S3.rets", got_rets == ret_pin, str(got_rets))
    out("  ret census（5 站全 ret 0x1c＝stdcall 7 参核）: " +
        " ".join("0x%08x %s" % r for r in got_rets))
    check("S3.final-ret-bytes", body[got_rets[-1][0] - T291: got_rets[-1][0] - T291 + 3].hex(" ") == "c2 1c 00", "")
    check("S3.tail-int3x12", data_s[va2off(ssec, EXT291_END):va2off(ssec, 0x15023670)] == b"\xCC" * 12, "")
    calls = [(i.address, int(i.op_str, 16)) for i in ins_l
             if i.mnemonic == "call" and i.op_str.startswith("0x")]
    CALL_PIN = [(0x1502327c, 0x1501D770), (0x150232E7, 0x150208F0), (0x15023330, 0x1503F200),
                (0x15023408, 0x15020110), (0x15023442, 0x15007DE0), (0x15023470, 0x1501F3B0),
                (0x1502352B, 0x150203C0), (0x15023598, 0x1501E6E0), (0x150235A9, 0x1502BE40),
                (0x150235C4, 0x1503F200), (0x15023629, 0x1501C790), (0x15023649, 0x1501D770)]
    check("S3.calls", calls == CALL_PIN, str([c for c in calls if c not in CALL_PIN]))
    out("  call census（12 站）: " + " | ".join("0x%08x->0x%08x" % c for c in calls))
    out("  join：0x15007de0=E-0181 事实① Storm 哈希原语（第二密码表 0x15049000）＝读路径哈希面；"
        "0x1501c790=logger（E-0181 事实②同址）；0x1502be40=堆释放（E-0061 同址）；"
        "0x1501d770×2=错误码上报体候选（push 0x57 两路，0x57=87 数值面）")

    iat_names = parse_storm_imports(data_s, sb, ssec)
    HEX = re.compile(r"0x[0-9a-fA-F]+")
    iat_refs = {}
    consts = set()
    for ins in ins_l:
        for tok in HEX.findall(ins.op_str):
            v = int(tok, 16)
            if v in iat_names:
                iat_refs.setdefault(v, []).append(ins.address)
            elif 0x15041000 <= v < 0x15050000:
                consts.add(v)
    out("  IAT refs: " + (" | ".join("[0x%08x]=%s @%s" % (v, iat_names[v],
        " ".join("0x%08x" % a for a in iat_refs[v])) for v in sorted(iat_refs)) or "ZERO"))
    out("  data consts(0x15041000..0x15050000): " +
        (" ".join("0x%08x" % v for v in sorted(consts)) or "ZERO"))
    check("S3.cs-slot", 0x1504C2FC in consts, sorted(hex(v) for v in consts))
    return sb, ssec, data_s, data_g, gb, gsec, exp, iat_names


def main2(ctx):
    sb, ssec, data_s, data_g, gb, gsec, exp, iat_names = ctx
    md = Cs(CS_ARCH_X86, CS_MODE_32)

    # ============ S4 Storm.dll caller 三通道 ============
    out("")
    out("## S4 Storm.dll caller 三通道")
    rel = rel32_scan(data_s, ssec, [T287, T291, T269])
    imm = imm32_scan(data_s, ssec, [T287, T291, T269])
    for t in (T287, T291, T269):
        e8 = [h for h in rel[t] if h[1] == "call"]
        e9 = [h for h in rel[t] if h[1] == "jmp"]
        out("  0x%08x: E8=%d %s / E9=%d / imm32=%d %s" % (
            t, len(e8), " ".join("0x%08x" % h[0] for h in e8),
            len(e9), len(imm[t]), " ".join("off=0x%x[%s]" % h for h in imm[t]) or ""))
    check("S4.287-e8", len(rel[T287]) == 0, rel[T287])
    check("S4.287-imm", len(imm[T287]) == 0, imm[T287])
    check("S4.269-imm", len(imm[T269]) == 0, imm[T269])
    # 269 同族 caller 面（新钉；与 287 全零形成锐利对照）
    E269_PIN = [0x1500F5F6, 0x1500F622, 0x1500F67E, 0x1500F72F, 0x1500F8E2, 0x1500F9C9,
                0x1500FA45, 0x1500FBF3, 0x1500FD39, 0x1500FD97, 0x15010E30, 0x15011198,
                0x1503018E, 0x15033A2E, 0x15033BB2]
    got269 = sorted(h[0] for h in rel[T269] if h[1] == "call")
    check("S4.269-e8-15", got269 == E269_PIN, str(got269))
    for st in E269_PIN:
        o = va2off(ssec, st)
        dec = next(md.disasm(data_s[o:o + 8], st))
        okdec = dec.mnemonic == "call" and dec.op_str == "0x15023240"
        cand, ccrun, reach, prev = cc_back_host(data_s, va2off, ssec, st, md)
        out("    269-station 0x%08x dec=%s cand=0x%08x cc=%d reach=%s" % (
            st, "OK" if okdec else "BAD", cand or 0, ccrun, reach))
        check("S4.269-station-dec-0x%08x" % st, okdec, dec.op_str)
    E8_291_PIN = [0x1501F6FF, 0x1501F7AF, 0x15020718, 0x1502187B, 0x150218E3,
                  0x15022775, 0x15023256, 0x15023687, 0x1502434D, 0x15025A9F]
    got_e8 = [h[0] for h in rel[T291] if h[1] == "call"]
    check("S4.291-e8-10", sorted(got_e8) == E8_291_PIN, str(sorted(got_e8)))
    check("S4.291-e9", len([h for h in rel[T291] if h[1] == "jmp"]) == 0, "")
    check("S4.291-imm", len(imm[T291]) == 0, imm[T291])
    check("S4.291-e0221-join", sorted(got_e8) == [0x1501f6ff, 0x1501f7af, 0x15020718, 0x1502187b,
                                                  0x150218e3, 0x15022775, 0x15023256, 0x15023687,
                                                  0x1502434d, 0x15025a9f], "E-0221 事实① ②节 10 站同值")

    # 站点字节/边界/宿主归属（导出锚＋线性可达为准；cc 回扫候选为辅）
    EXPORT_ANCHOR = {0x15023687: T287, 0x15023256: T269, 0x15022775: 0x150226B0}
    out("  站点逐站（字节钉＋指令解码＋宿主：导出锚线性可达 / cc 回扫候选辅证）:")
    HOSTS = {}
    for st in E8_291_PIN:
        o = va2off(ssec, st)
        raw = data_s[o:o + 5]
        dec = next(md.disasm(data_s[o:o + 8], st))
        okdec = dec.mnemonic == "call" and dec.op_str == "0x15023260"
        cand, ccrun, reach, prev = cc_back_host(data_s, va2off, ssec, st, md)
        HOSTS[st] = (cand, ccrun, reach, prev)
        if st in EXPORT_ANCHOR:
            anchor = EXPORT_ANCHOR[st]
            ao = va2off(ssec, anchor)
            areach = False
            for ins in md.disasm(data_s[ao:o + 16], anchor):
                pos = ins.address + ins.size
                if pos == st:
                    areach = True
                    break
                if pos > st:
                    break
            HOSTS[st] = (anchor, ccrun, areach, prev)
            out("    station 0x%08x bytes=%s dec=%s | anchor=0x%08x(#export) anchor_reach=%s | cc_cand=0x%08x(cc=%d)" % (
                st, raw.hex(" "), "OK" if okdec else "BAD", anchor, areach, cand or 0, ccrun))
            check("S4.station-dec-0x%08x" % st, okdec, raw.hex(" "))
            check("S4.station-anchor-reach-0x%08x" % st, areach, hex(anchor))
        else:
            out("    station 0x%08x bytes=%s dec=%s | cc_cand=0x%08x cc_run=%d reach=%s | prev=%s" % (
                st, raw.hex(" "), "OK" if okdec else "BAD", cand or 0, ccrun, reach,
                ("%s %s" % (prev.mnemonic, prev.op_str)) if prev else "-"))
            check("S4.station-dec-0x%08x" % st, okdec, raw.hex(" "))
            check("S4.station-reach-0x%08x" % st, reach, "cand=0x%08x" % (cand or 0))
    check("S4.host-0x23687-in-287", HOSTS[0x15023687][0] == T287, hex(HOSTS[0x15023687][0]))
    check("S4.host-0x23256-in-269", HOSTS[0x15023256][0] == T269, hex(HOSTS[0x15023256][0]))
    check("S4.host-0x22775-in-292", HOSTS[0x15022775][0] == 0x150226B0, hex(HOSTS[0x15022775][0]))

    # 269 own-body 全转录（转发同族邻位；宿主归属 0x23256 依赖）
    out("  Storm!269 own-body 全转录（0x15023240..0x15023260）:")
    off = va2off(ssec, T269)
    body = data_s[off:va2off(ssec, T291)]
    ins_l = list(md.disasm(body, T269))
    EXPECT_269 = [
        (0x15023240, "55", "push", "ebp"),
        (0x15023241, "8b ec", "mov", "ebp, esp"),
        (0x15023243, "6a 00", "push", "0"),
        (0x15023245, "6a 00", "push", "0"),
        (0x15023247, "ff 75 18", "push", "dword ptr [ebp + 0x18]"),
        (0x1502324a, "ff 75 14", "push", "dword ptr [ebp + 0x14]"),
        (0x1502324d, "ff 75 10", "push", "dword ptr [ebp + 0x10]"),
        (0x15023250, "ff 75 0c", "push", "dword ptr [ebp + 0xc]"),
        (0x15023253, "ff 75 08", "push", "dword ptr [ebp + 8]"),
        (0x15023256, "e8 05 00 00 00", "call", "0x15023260"),
        (0x1502325b, "5d", "pop", "ebp"),
        (0x1502325c, "c2 14 00", "ret", "0x14"),
        (0x1502325f, "cc", "int3", ""),
    ]
    check("S3b.269-count", len(ins_l) == 13, len(ins_l))
    for (a, by, mn, op), ins in zip(EXPECT_269, ins_l):
        got = (ins.address, ins.bytes.hex(" "), ins.mnemonic, ins.op_str)
        check("S3b.seq@0x%08x" % a, got == (a, by, mn, op), str(got))
        out("    SEQ|%s" % fmt_ins(ins))
    out("    参形：stdcall 5 栈参，插双 0（callee p2=p3=0）；e0098「0x23240 五参转发」同值；"
        "尾垫 int3×1 @0x2325f（291@0x23260 紧接）")

    # push 窗口（8 形）
    out("  站点 push 窗口（执行序≤8）：")
    for st in E8_291_PIN:
        pw = push_window(data_s, va2off, ssec, st, md)
        out("    0x%08x: %s" % (st, " | ".join("%s %s" % (i.mnemonic, i.op_str) for i in pw)))

    # ============ S5 Game.dll 三通道 ============
    out("")
    out("## S5 Game.dll 三通道")
    ords, slot_ord = parse_game_storm_import(data_g, gb, gsec)
    out("storm import: %d ordinals / 287 in set=%s / 291 in set=%s" % (
        len(ords), 287 in ords, 291 in ords))
    check("S5.count112", len(ords) == 112, len(ords))
    check("S5.287-not-imported", 287 not in ords, "")
    check("S5.291-imported", 291 in ords, "")
    for o in (267, 269, 288):
        check("S5.%d-imported" % o, o in ords, "")
    # e0033 升序集合全等
    with open(E0033_IMP, "r", encoding="utf-8") as fh:
        txt = fh.read()
    m = re.search(r"## Storm\.dll 按序号导入集合（112 个，升序）\n([\d,\n]+)", txt)
    ref = sorted(int(x) for x in m.group(1).replace("\n", ",").split(",") if x)
    check("S5.e0033-set-eq", ref == ords, "n_ref=%d n_mine=%d" % (len(ref), len(ords)))

    slot291 = [s for s, o in slot_ord.items() if o == 291][0]
    out("  ordinal 291 -> IAT slot 0x%08x" % slot291)
    check("S5.slot291", slot291 == 0x6F94E71C, hex(slot291))
    THUNK291 = 0x6F819196
    toff = va2off(gsec, THUNK291)
    thunk_bytes = data_g[toff:toff + 6]
    check("S5.thunk-bytes", thunk_bytes.hex(" ") == "ff 25 1c e7 94 6f", thunk_bytes.hex(" "))
    out("  jmp thunk @0x%08x bytes=%s (jmp [0x6f94e71c])" % (THUNK291, thunk_bytes.hex(" ")))

    relg = rel32_scan(data_g, gsec, [THUNK291])
    gotg = [h[0] for h in relg[THUNK291] if h[1] == "call"]
    check("S5.thunk-e8-1", gotg == [0x6F6F0ED9], str(gotg))
    check("S5.thunk-e9-zero", len([h for h in relg[THUNK291] if h[1] == "jmp"]) == 0, "")
    # 站宿主（Game.dll 无具名导出锚——cc 回扫＋线性可达）＋push 窗口
    for st in gotg:
        cand, ccrun, reach, prev = cc_back_host(data_g, va2off, gsec, st, md)
        out("  game station 0x%08x(call thunk) host-cand=0x%08x cc=%d reach=%s" % (
            st, cand or 0, ccrun, reach))
        check("S5.game-station-reach", reach, hex(cand or 0))
        pw = push_window(data_g, va2off, gsec, st, md)
        out("  game station push 窗口: %s" % " | ".join("%s %s" % (i.mnemonic, i.op_str) for i in pw))
    # slot dword 全文件面
    for val, tag, want in ((THUNK291, "thunk291", 0), (0x6F94E71C, "slot291", 1),
                           (0x6F94E614, "slot295", 1)):
        pat = struct.pack("<I", val)
        cnt = 0
        start = 0
        while True:
            k = data_g.find(pat, start)
            if k < 0:
                break
            cnt += 1
            start = k + 1
        out("  game whole-file dword 0x%08x(%s): %d" % (val, tag, cnt))
        check("S5.dword-%s" % tag, cnt == want, cnt)
    immg = imm32_scan(data_g, gsec, [T287, T291])
    check("S5.game-imm-287", len(immg[T287]) == 0, immg[T287])
    check("S5.game-imm-291", len(immg[T291]) == 0, immg[T291])
    out("  slot291 唯一 .text 引用＝thunk 0x6f819196 的 ff25 操作数；FF15 直呼零；E8→thunk 恰一站"
        " 0x6f6f0ed9＝Game.dll 对 291 读核的全部消费面")

    # ============ S6 结论 ============
    out("")
    out("## S6 结论")
    out("  287＝Storm!291 读核的 6 参插零转发导出：stdcall(a,b,c,d,e,f)→291(a,0,b,c,d,e,f)；")
    out("  269＝同族 5 参插双零转发：stdcall(a,b,c,d,e)→291(a,0,0,b,c,d,e)＝Storm 内部热用（恰 15 站）；")
    out("  291＝7 参 stdcall 读核 [0x15023260,0x15023664)，5×ret 0x1c；")
    out("  292（0x150226b0）＝E-0061 整档读出便捷函数（268 开档→CS 取尺寸→401 分配→291 读→关→出参）；")
    out("  caller 谱＝287 全通道零（Storm .text E8/E9=0、全映像 imm32=0、Game.dll 未导入＋全文件 imm32=0）＝")
    out("  「全库零引用」带界复钉成立；291＝Storm 内部恰 10 站＋Game.dll 恰一站 0x6f6f0ed9（E8→thunk）。")
    out("  业务身份：导出表纯序号（具名 54 不覆盖）、体内零名串＝外部 API 名 UNPROVEN；")
    out("  在库业务身份按 E-0061 链＝读整档主体（读核）；287＝其插零转发别名导出（冷导出）。")
    out("")
    out("PASS=%d FAIL=%d" % (NCHECK[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            out("FAILDETAIL :: " + f)
    return len(FAILS) == 0


if __name__ == "__main__":
    ctx = main()
    ok = main2(ctx)
    if WRITE:
        if not ok:
            print(" refusing --write: FAIL != 0", file=sys.stderr)
            sys.exit(2)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(LINES) + "\n")
        print("written: %s" % SUMM)
    sys.exit(0 if ok else 1)
