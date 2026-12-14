# -*- coding: utf-8 -*-
"""MENU-EV41（E-0341 增补 EV21）探针：EV20 新沿留四件清账。

零桥 capstone + PE 直读 + IAT 走链 + 在档 raw 消费（ev56-a..f 本窗 6 job 57 调用；
E-0092 887950 zlib uncompress join、E20-① RTTI 释放串 join、E20-③ 157530 join、
E20-④ 166640/163020 join、E-0210 CDataStore 原语族 join 均在库零重证）。
运行：python -I evidence/parsers/probe_e0341ev41_residues.py --write|--check
摘要：evidence/summaries/e0341ev41-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev41-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAW_DIR = os.path.join("evidence", "raw")
RAW_JOBS = [
    "out-20261214040446-ev56-a-dns-iopool-osfp.json",
    "out-20261214040447-ev56-b-044-decoders-3xc4.json",
    "out-20261214040448-ev56-c-7bbe33-slot3-amhy.json",
    "out-20261214041135-ev56-d-w2-hosts-x3wd.json",
    "out-20261214041136-ev56-e-w2-readers-r5ak.json",
    "out-20261214041546-ev56-f-w3-iocore-jzjp.json",
]

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def dw(va):
    return struct.unpack_from("<I", img.data, img.va2off(va))[0]


def cstr(va):
    o = img.va2off(va)
    return img.data[o:img.data.find(b"\x00", o)].decode("ascii", errors="replace")


def census_in_range(lo, hi, op_bytes):
    """Scan [lo,hi) bytes for op prefix and return list of (site, operand)."""
    hits = []
    o0 = img.va2off(lo)
    n = hi - lo
    for k in range(n - 5):
        if img.data[o0 + k:o0 + k + 2] == op_bytes:
            site = lo + k
            op = struct.unpack_from("<I", img.data, o0 + k + 2)[0]
            hits.append((site, op))
    return hits


def e8_targets(lo, hi):
    """E8 rel32 sites within [lo,hi): return list of (site, target)."""
    hits = []
    o0 = img.va2off(lo)
    n = hi - lo
    for k in range(n - 4):
        if img.data[o0 + k] == 0xE8:
            site = lo + k
            rel = struct.unpack_from("<i", img.data, o0 + k + 1)[0]
            hits.append((site, site + 5 + rel))
    return hits


def text_op_census(op_byte, target):
    data = img.data[img.traw:img.traw + img.tn]
    hits = []
    for k in range(len(data) - 4):
        if data[k] == op_byte:
            if img.tva + k + 5 + struct.unpack_from("<i", data, k + 1)[0] == target:
                hits.append(img.tva + k)
    return hits


def dword_census_text(value):
    pat = struct.pack("<I", value)
    data = img.data[img.traw:img.traw + img.tn]
    hits = []
    pos = 0
    while True:
        k = data.find(pat, pos)
        if k < 0:
            break
        hits.append(img.tva + k)
        pos = k + 1
    return hits


def parse_iat():
    pe_off = struct.unpack_from("<I", img.data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", img.data, pe_off + 0x80)[0]
    cur = img.va2off(img.base + imp_rva)
    out = {}
    while True:
        ot, _ts, _fw, nrva, ft = struct.unpack_from("<5I", img.data, cur)
        if ot == 0 and nrva == 0 and ft == 0:
            break
        dll = cstr(img.base + nrva)
        to = img.va2off(img.base + (ot or ft))
        i = 0
        while True:
            v = struct.unpack_from("<I", img.data, to + i * 4)[0]
            if v == 0:
                break
            slot = img.base + ft + i * 4
            out[slot] = f"{dll}!#{v & 0xFFFF}" if (v & 0x80000000) else f"{dll}!{cstr(img.base + v + 2)}"
            i += 1
        cur += 20
    return out


def load_raws():
    bodies, infos, callers, resolves = {}, {}, {}, {}
    stats = {"calls": 0, "isError": 0, "open": 0, "bd_items": 0, "pi": 0, "pc": 0, "rcp": 0}
    for fn in RAW_JOBS:
        with open(os.path.join(RAW_DIR, fn), "r", encoding="utf-8") as f:
            d = json.load(f)
        for r in d["results"]:
            stats["calls"] += 1
            if r.get("result", {}).get("isError"):
                stats["isError"] += 1
            tool = r["call"]["tool"]
            args = r["call"]["args"]
            obj = json.loads(r["result"]["content"][0]["text"])
            nr = obj.get("normalized_result")
            if tool == "open_binary":
                stats["open"] += 1
            elif tool == "batch_decompile":
                for it in nr["items"]:
                    if it.get("status") == "ok" and it.get("pseudocode"):
                        bodies[int(it["address"], 16)] = it["pseudocode"]
                        stats["bd_items"] += 1
            elif tool == "procedure_info":
                stats["pi"] += 1
                infos[int(nr["entrypoint"], 16)] = nr
            elif tool == "procedure_callers":
                stats["pc"] += 1
                callers[int(args["procedure"], 16)] = sorted(int(x, 16) for x in nr)
            elif tool == "resolve_containing_procedure":
                stats["rcp"] += 1
                p = nr.get("procedure", {})
                resolves[int(args["address"], 16)] = (
                    int(p["address"], 16),
                    p.get("body", {}).get("total_bytes"),
                    p.get("body", {}).get("ranges"),
                )
    return bodies, infos, callers, resolves, stats


BODIES, INFOS, CALLERS, RESOLVES, STATS = load_raws()
IAT = parse_iat()


def rng(addr):
    b = INFOS[addr]["body"]["ranges"]
    return [(int(r["start"], 16), int(r["end"], 16) + 1) for r in b]


def total_len(addr):
    return INFOS[addr]["body"]["total_bytes"]


def in_range_ff15_names(addr):
    names = set()
    for lo, hi in rng(addr):
        for _site, op in census_in_range(lo, hi, b"\xff\x15"):
            if op in IAT:
                names.add(IAT[op])
    return sorted(names)


def main():
    emit("MENU-EV41 probe (E-0341 EV21) — EV20 新沿留四件清账，零桥+PE 直读+IAT+ev56-a..f raw 消费")
    emit("targets: War3.exe(本窗零启动) / Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
    emit("")

    # S0 目标哈希
    with open(GAME, "rb") as f:
        check("S0.Game.dll.sha256", hashlib.sha256(f.read()).hexdigest() == GAME_DLL_SHA256)

    # S1 raw 普查
    check("S1.raw.calls60", STATS["calls"] == 60, f"calls={STATS['calls']}")
    check("S1.raw.noIsError", STATS["isError"] == 0, f"isError={STATS['isError']}")
    check("S1.raw.open6", STATS["open"] == 6)
    check("S1.raw.bodies25", STATS["bd_items"] == 25, f"bd_items={STATS['bd_items']}")
    check("S1.raw.pi27.pc19.rcp3",
          STATS["pi"] == 27 and STATS["pc"] == 19 and STATS["rcp"] == 3,
          f"pi={STATS['pi']} pc={STATS['pc']} rcp={STATS['rcp']}")

    # S2 E21-① DNS 线程体 FUN_6f160bf0
    check("S2.160bf0.info", total_len(0x6F160BF0) == 709 and len(rng(0x6F160BF0)) == 2,
          f"len={total_len(0x6F160BF0)} ranges={rng(0x6F160BF0)}")
    ghn = [n for n in in_range_ff15_names(0x6F160BF0) if n.endswith("WS2_32.dll!#52")]
    check("S2.160bf0.gethostbyname", len(ghn) == 1, f"{ghn}(WS2_32!#52=gethostbyname 知名序号；FF15 直调)")
    setevt = [n for n in in_range_ff15_names(0x6F160BF0) if n.endswith("SetEvent")]
    check("S2.160bf0.SetEvent", len(setevt) == 1, f"{setevt}")
    pseudo = BODIES[0x6F160BF0]
    check("S2.160bf0.pseudo.consts",
          "0x620" in pseudo and "0x54c" in pseudo and "gethostbyname" in pseudo)
    check("S2.160bf0.zeroE8", CALLERS[0x6F160BF0] == [], "纯 _beginthreadex 启动零 E8")
    check("S2.160bf0.pushSite", dword_census_text(0x6F160BF0) == [0x6F160AF9],
          f"dword .text sites={[hex(x) for x in dword_census_text(0x6F160BF0)]}(push imm32 位)")

    # S3 E21-② 1620a0 池插入原语
    check("S3.1620a0.info", total_len(0x6F1620A0) == 140 and INFOS[0x6F1620A0]["basicblock_count"] == 9)
    pseudo = BODIES[0x6F1620A0]
    check("S3.1620a0.pseudo",
          pseudo.count("InterlockedIncrement") == 2 and "+ 0x10" in pseudo and "+ 0x2c" in pseudo,
          "CS [+0x10]/计数 [+0x28][+0x2c]")
    check("S3.1620a0.callers3", CALLERS[0x6F1620A0] == [0x6F160860, 0x6F1630E0, 0x6F166640],
          f"{[hex(x) for x in CALLERS[0x6F1620A0]]}")

    # S4 E21-② I/O 轮询双模式
    check("S4.160860.wake54c", "0x54c" in BODIES[0x6F160860] and total_len(0x6F160860) == 83)
    check("S4.1630e0.wake24", "0x24" in BODIES[0x6F1630E0] and total_len(0x6F1630E0) == 55)
    check("S4.160860.caller1607a0", CALLERS[0x6F160860] == [0x6F1607A0])
    check("S4.1630e0.caller163020", CALLERS[0x6F1630E0] == [0x6F163020])
    iocore = in_range_ff15_names(0x6F161BF0)
    check("S4.161bf0.iocp", total_len(0x6F161BF0) == 336
          and any("GetQueuedCompletionStatus" in n for n in iocore),
          f"IAT={iocore}")
    check("S4.161d40.tail", total_len(0x6F161D40) == 37 and "6f161bf0" in BODIES[0x6F161D40].replace("0x6f161bf0", "6f161bf0"),
          "161d40(37B)=161bf0(0xffffffff) 阻塞泵入口")
    check("S4.161bf0.callers", CALLERS[0x6F161BF0] == [0x6F161D40, 0x6F164B00],
          f"{[hex(x) for x in CALLERS[0x6F161BF0]]}")
    check("S4.165d40.poll", total_len(0x6F165D40) == 1168
          and "Sleep(100)" in BODIES[0x6F165D40] and "+ 0x528" in BODIES[0x6F165D40],
          "100ms 轮询变体 CS [+0x528]")
    check("S4.162a50.keeper", total_len(0x6F162A50) == 495
          and "Sleep(1000)" in BODIES[0x6F162A50] and "0x528" in BODIES[0x6F162A50]
          and CALLERS[0x6F162A50] == [], "看守线程 1s tick，零 E8")
    b166 = BODIES[0x6F1668D0]
    check("S4.1668d0.starter", total_len(0x6F1668D0) == 170
          and "6f162a50" in b166.replace("FUN_6f162a50", "6f162a50")
          and "6f166fe0" in b166.replace("FUN_6f166fe0", "6f166fe0")
          and "0x618" in b166 and "+ 0x514" in b166 and "+ 0x1c" in b166 and "+ 0x18" in b166,
          "守护启动体：无 IOCP 才 164b70；param&2 起 162a50→[+0x514]；恒起 166fe0→[+0x18]")
    check("S4.1668d0.caller", CALLERS[0x6F1668D0] == [0x6F161340], f"{[hex(x) for x in CALLERS[0x6F1668D0]]}")
    check("S4.164b70.callers", CALLERS[0x6F164B70] == [0x6F161B70, 0x6F1668D0],
          f"{[hex(x) for x in CALLERS[0x6F164B70]]}")
    check("S4.164bb8.cmovpair",
          rb(0x6F164B91, 5) == bytes.fromhex("be401d166f")
          and rb(0x6F164BAB, 5) == bytes.fromhex("b8405d166f")
          and rb(0x6F164BB0, 3) == bytes.fromhex("0f45c6"),
          "mov esi,0x6f161d40@b91 + mov eax,0x6f165d40@bab + cmovne eax,esi@bb0")
    check("S4.1607a0.fileconnect", total_len(0x6F1607A0) == 178
          and "FILECONNECT" in BODIES[0x6F1607A0] and "CreateFileA" in BODIES[0x6F1607A0]
          and CALLERS[0x6F1607A0] == [0x6F1642C0],
          "FILECONNECT 工厂 CreateFileA(+FILE_FLAG_OVERLAPPED 于 IOCP)→160860 入池")

    # S5 E21-③ zlib 第三消费者
    ra, rb_bytes, rranges = RESOLVES[0x6F7BBE33]
    check("S5.resolve7bbe33", ra == 0x6F7BBD70 and rb_bytes == 244 and len(rranges) == 1,
          f"host={hex(ra)} bytes={rb_bytes} ranges={rranges}")
    site, tgt = [(s, t) for s, t in e8_targets(0x6F7BBE33, 0x6F7BBE38)][0]
    check("S5.7bbe33.e8to887950", tgt == 0x6F887950, f"site={hex(site)} target={hex(tgt)}")
    check("S5.7bbd70.callers5", CALLERS[0x6F7BBD70] == [0x6F794EC0, 0x6F794FB0, 0x6F7950A0, 0x6F795190, 0x6F795410],
          f"{[hex(x) for x in CALLERS[0x6F7BBD70]]}")
    for dec in (0x6F794EC0, 0x6F794FB0, 0x6F7950A0, 0x6F795190, 0x6F795410):
        lo, hi = rng(dec)[0]
        tg = [t for _s, t in e8_targets(lo, hi) if t == 0x6F7BBD70]
        check(f"S5.{hex(dec)}.e8to7bbd70", len(tg) == 1, f"sites={len(tg)}")

    # S6 E21-④ 六读取器＝函数体（勘误：非数组）
    READERS = [(0x6F78C990, 171), (0x6F78CA40, 176), (0x6F78CAF0, 171),
               (0x6F78CBA0, 176), (0x6F78CCD0, 171), (0x6F78CC50, 115)]
    for va, ln in READERS:
        check(f"S6.{hex(va)}.funcprolog", rb(va, 3) == bytes.fromhex("558bec") and total_len(va) == ln,
              f"55 8B EC 函数序言 len={total_len(va)}")
    RTTI = [(0x6FB89A58, ".?AUANONPROFILE_CLANLADDER@BattleNet@@", "78c990"),
            (0x6FB89A88, ".?AUANONPROFILE_CLANRACE@BattleNet@@", "78ca40"),
            (0x6FB899D4, ".?AUANONPROFILE_LADDER@BattleNet@@", "78caf0"),
            (0x6FB89A00, ".?AUANONPROFILE_RACE@BattleNet@@", "78cba0"),
            (0x6FB8A9D0, ".?AUICONDATA@BattleNet@@", "78ccd0")]
    for va, s, tag in RTTI:
        check(f"S6.rtti.{tag}", cstr(va) == s, f"{cstr(va)!r}")
    check("S6.readers.callers",
          CALLERS[0x6F78C990] == [0x6F78DA80, 0x6F7B33A0]
          and CALLERS[0x6F78CA40] == [0x6F78DA80, 0x6F7B33A0]
          and CALLERS[0x6F78CAF0] == [0x6F78DA30, 0x6F7B3270]
          and CALLERS[0x6F78CBA0] == [0x6F78DA30, 0x6F7B3270]
          and CALLERS[0x6F78CCD0] == [0x6F78E410, 0x6F7B5AF0]
          and CALLERS[0x6F78CC50] == [0x6F78DA30, 0x6F7B3270],
          "case4={78caf0,78cba0,78cc50}/case8={78c990,78ca40}/case9={78ccd0}＋复合宿主三件")

    # S7 五枚 FourCC 解码器＝压缩字段读模板
    DECS = [(0x6F794EC0, 230, "0x1824"), (0x6F794FB0, 230, "0x1824"), (0x6F7950A0, 230, "0x1824"),
            (0x6F795190, 230, "0x1824"), (0x6F795410, 225, "0x183c")]
    for va, ln, freeline in DECS:
        pseudo = BODIES[va]
        check(f"S7.{hex(va)}.template", total_len(va) == ln
              and freeline in pseudo and "6f04de90" in pseudo.replace("FUN_6f04de90", "6f04de90"),
              f"SEH 尾清 04de90＋Ordinal_403 {freeline} len={total_len(va)}")
    check("S7.7a8a10.fields", total_len(0x6F7A8A10) == 137
          and "0x20" in BODIES[0x6F7A8A10] and "0x80" in BODIES[0x6F7A8A10]
          and BODIES[0x6F7A8A10].count("FUN_6f04dcb0") == 3,
          "场列表条目：4×u32+Int64+3 定长 cstr{0x20,0x10,0x80}")
    check("S7.7aa960.put", total_len(0x6F7AA960) == 17 and "6f04e350" in BODIES[0x6F7AA960],
          "17B {ptr,len} 写壳→04e350")

    # S8 E21-⑤ slot3 双通道负观察
    check("S8.slot3.reaZeroE8", CALLERS[0x6F8473D0] == [], "BNET slot3 零 E8 caller（REA 通道）")
    dc = dword_census_text(0x6F8473D0)
    check("S8.slot3.dwordZero", dc == [], f".text dword sites={[hex(x) for x in dc]}")
    check("S8.slot3.vftslot", dw(0x6FA6758C) == 0x6F8473D0, "vft 0x6fa67580 slot3(+0x0c)=8473d0（E20-③ join）")

    # S9 E21-⑥ _beginthreadex 全谱普查
    btex = None
    for slot, nm in IAT.items():
        if nm.endswith("!_beginthreadex"):
            btex = slot
    data = img.data[img.traw:img.traw + img.tn]
    sites = []
    for k in range(len(data) - 5):
        if data[k] == 0xFF and data[k + 1] == 0x15:
            if struct.unpack_from("<I", data, k + 2)[0] == btex:
                sites.append(img.tva + k)
    check("S9.btex.sites8", len(sites) == 8, f"sites={[hex(s) for s in sites]}")
    EXPECT = {0x6F157540: "dyn-edx(157530)", 0x6F15AF12: 0x6F166C80, 0x6F15DF0E: 0x6F15DF40,
              0x6F160B01: 0x6F160BF0, 0x6F163253: 0x6F163420, 0x6F164BB8: "cmov(161d40|165d40)",
              0x6F166906: 0x6F162A50, 0x6F16695E: 0x6F166FE0}
    md2 = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    ok_all = True
    det = []
    for s in sites:
        o0, o1 = img.va2off(s - 96), img.va2off(s) + 6
        pushes = []
        for ins in md2.disasm(img.data[o0:o1], s - 96):
            if ins.mnemonic == "push" and ins.op_str.startswith("0x"):
                pushes.append(int(ins.op_str, 16))
            if ins.mnemonic == "mov" and ins.op_str.startswith(("eax, 0x", "esi, 0x")):
                pushes.append(int(ins.op_str.split(", ")[1], 16))
            if ins.address >= s:
                break
        imms = [v for v in pushes if 0x6F000000 <= v < 0x70000000]
        exp = EXPECT[s]
        if s == 0x6F157540:
            ok = len(imms) == 0
        elif s == 0x6F164BB8:
            ok = 0x6F165D40 in imms
        else:
            ok = exp in imms
        ok_all = ok_all and ok
        det.append(f"{hex(s)}->{exp if isinstance(exp, str) else hex(exp)}:{'ok' if ok else 'MISS'}")
    check("S9.btex.procmap", ok_all, " ".join(det))
    check("S9.157530.join", 0x6F7AFD40 in CALLERS[0x6F157530]
          and CALLERS[0x6F157530] == [0x6F05E110, 0x6F05E410, 0x6F154680, 0x6F169B10, 0x6F7AFD40],
          "通用线程包装 5 站＝E20-③ BnetConnect join")

    # 摘录（自足性）
    emit("")
    emit("== 摘录（消费窗免回读 raw）==")
    for va, tag in [(0x6F160BF0, "E21-① DNS 工作线程"), (0x6F1620A0, "E21-② 池插入原语"),
                    (0x6F161BF0, "E21-② IOCP 泵体"), (0x6F1668D0, "E21-② 池守护启动体"),
                    (0x6F1607A0, "E21-② FILECONNECT 工厂"), (0x6F7BBD70, "E21-③ 压缩 blob 读器"),
                    (0x6F794EC0, "E21-④ FourCC 解码器模板(URL idx0)"), (0x6F78CAF0, "E21-④ 数组读模板(LADDER)")]:
        emit(f"-- {tag} FUN_{va:08x}（len={total_len(va)}）")
        for line in BODIES[va].splitlines()[:48]:
            emit("  | " + line)
        emit("")

    npass = sum(1 for _n, ok, _d in CHECKS if ok)
    emit("")
    emit(f"TOTAL {npass}/{len(CHECKS)} PASS")
    text = "\n".join(EMIT_LINES) + "\n"
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if MODE == "--write":
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        emit(f"written {SUMMARY_REL} sha256={digest}")
        print(f"written {SUMMARY_REL}")
    print("sha256:", digest)
    bad = [n for n, ok, _d in CHECKS if not ok]
    print("FAILS:", bad if bad else "none")
    print(f"{npass}/{len(CHECKS)} PASS")
    return 0 if not bad else 1


if __name__ == "__main__":
    sys.exit(main())
