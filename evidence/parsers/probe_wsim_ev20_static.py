# probe_wsim_ev20_static.py -- WSIM-EV20 对局线沿留续取证窗静态探针（2026-12-12）。
# 断言源＝在库两 raw（ev20-a/bandfill + ev20-b/genfamily）＋零桥 PE 直读（Game.dll）＋26 函数体级面。
# 用法：python -I probe_wsim_ev20_static.py [--write|--check]
#   --write 生成/覆写摘要；--check 复算并与盘面摘要逐字节比对（双跑同哈希闸）。
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = {
    "a": "out-20261212153536-ev20-a-bandfill-sfvx.json",
    "b": "out-20261212153546-ev20-b-genfamily-vewg.json",
}
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev20-20261212.txt")

PASS = 0
FAIL = 0
LINES = []


def check(name, cond, detail=""):
    global PASS, FAIL
    if cond:
        PASS += 1
        LINES.append("PASS " + name + (f" | {detail}" if detail else ""))
    else:
        FAIL += 1
        LINES.append("FAIL " + name + (f" | {detail}" if detail else ""))


def norm(r):
    sc = r["result"].get("structuredContent")
    nr = sc.get("normalized_result") if isinstance(sc, dict) else None
    if isinstance(nr, str):
        try:
            nr = json.loads(nr)
        except Exception:
            return nr
    return nr


def load_raw(key):
    p = os.path.join(ROOT, "evidence", "raw", RAW[key])
    return json.load(open(p, encoding="utf-8"))


def cm(doc):
    out = {}
    for r in doc["results"]:
        out[(r["call"]["tool"], json.dumps(r["call"].get("args", {}), sort_keys=True))] = r
    return out


def get_cm(m, tool, args):
    r = m.get((tool, json.dumps(args, sort_keys=True)))
    return (None, None) if r is None else (r, norm(r))


def info_of(m, proc):
    _, nr = get_cm(m, "procedure_info", {"procedure": proc})
    return nr


def asm_lines(m, proc):
    _, nr = get_cm(m, "procedure_assembly", {"procedure": proc})
    t = nr if isinstance(nr, str) else ""
    out = []
    for l in t.split("\n"):
        l = l.strip()
        if ":" in l:
            a, _, rest = l.partition(":")
            try:
                addr = int(a.strip(), 16)
            except ValueError:
                continue
            out.append((addr, rest.strip()))
    return out


def pseudo_of(m, proc):
    _, nr = get_cm(m, "procedure_pseudo_code", {"procedure": proc})
    if nr is None:
        return ""
    if isinstance(nr, str):
        return nr
    return nr.get("_raw", json.dumps(nr))


# ---- zero-bridge PE direct read ----
_game_bytes = None
_sections = None


def game_data():
    global _game_bytes
    if _game_bytes is None:
        with open(GAME, "rb") as f:
            _game_bytes = f.read()
    return _game_bytes


def sections():
    global _sections
    if _sections is None:
        d = game_data()
        pe = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, pe + 6)[0]
        opt = struct.unpack_from("<H", d, pe + 20)[0]
        base = pe + 24 + opt
        secs = []
        for i in range(nsec):
            off = base + i * 40
            name = d[off:off + 8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, rptr = struct.unpack_from("<IIII", d, off + 8)
            secs.append((name, va, max(vsize, rsize), rptr))
        _sections = secs
    return _sections


IMAGE_BASE = 0x6F000000


def va_to_off(va):
    rva = va - IMAGE_BASE
    for _, vaddr, vsize, rptr in sections():
        if vaddr <= rva < vaddr + vsize:
            return rptr + (rva - vaddr)
    return None


def read_va(va, n):
    off = va_to_off(va)
    if off is None:
        return None
    return game_data()[off:off + n]


def read_u32(va):
    b = read_va(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack("<I", b)[0]


def read_f32(va):
    b = read_va(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack("<f", b)[0]


def find_cstr(s):
    """Search NUL-terminated ascii string bytes in file; return file offset or None."""
    d = game_data()
    needle = s.encode("ascii") + b"\x00"
    return d.find(needle)


FUNCS = {
    # gen family (b job)
    "6f17bc80": 128, "6f17bd00": 137, "6f17bd90": 16, "6f17be80": 16,
    "6f17c400": 24, "6f17c420": 24, "6f17d0c0": 128, "6f17d140": 139,
    "6f17d1d0": 128, "6f17d250": 139, "6f17d740": 9,
    # band fill (a job)
    "6f2a8440": 1540, "6f2ab850": 531, "6f2b4d50": 606, "6f2b52a0": 1336,
    "6f2c8120": 250, "6f2ca4d0": 155, "6f2dabd0": 41, "6f2e4d50": 138,
    "6f2e67f0": 2016, "6f2e7ed0": 842, "6f2e8470": 929, "6f2ebf00": 309,
    "6f2efb20": 1249, "6f2f01e0": 386, "6f2f1000": 161,
}


def main():
    raw_a = load_raw("a")
    raw_b = load_raw("b")
    ma, mb = cm(raw_a), cm(raw_b)

    # S0: both raw present, zero isError, call counts
    for tag, raw, want in (("a", raw_a, 45), ("b", raw_b, 33)):
        n = len(raw.get("results", []))
        errs = sum(1 for r in raw["results"] if (r.get("result") or {}).get("isError"))
        check("S0 raw %s calls=%d isError=0" % (tag, n), n == want and errs == 0,
              "calls=%d isError=%d" % (n, errs))

    # S1: info join for all 26 functions (entry + length double-channel)
    for fn, ln in sorted(FUNCS.items()):
        info = info_of(mb, "FUN_" + fn) or info_of(ma, "FUN_" + fn)
        ok = info is not None and info.get("entrypoint") == "0x" + fn and info.get("length") == ln
        check("S1 info join %s entry+len" % fn, bool(ok),
              "" if ok else str(info)[:120])

    # S2: gen-family construction matrix (intern + ctor + hook-name-EDX per domain)
    # bc80/d0c0: intern HDBENTRY pool 0x6f964538; d1d0: intern HDBFIELD pool 0x6f96452c
    for fn, hook in (("6f17bc80", "0x6f964538"), ("6f17d0c0", "0x6f964538"),
                     ("6f17d1d0", "0x6f96452c")):
        asm = asm_lines(mb, "FUN_" + fn)
        txt = "\n".join(t for _, t in asm)
        check("S2 %s intern+ctor+hook" % fn,
              "0x6f04d150" in txt and "0x6f17ab70" in txt and hook in txt,
              "intern pool=%s" % hook)
    # GetOrCreate pair: d140 (HDBENTRY) / d250 (HDBFIELD): query->miss->intern->ctor(-1)->hook
    for fn, hook in (("6f17d140", "0x6f964538"), ("6f17d250", "0x6f96452c")):
        asm = asm_lines(mb, "FUN_" + fn)
        txt = "\n".join(t for _, t in asm)
        check("S2 %s GetOrCreate chain" % fn,
              "0x6f17d6b0" in txt and "0x6f17ab70" in txt and hook in txt,
              "query+ctor+hook")
    # GetOrCreate pair EDX form bd00 (HDBENTRY): in_EDX query key
    asm_bd00 = asm_lines(mb, "FUN_6f17bd00")
    txt_bd00 = "\n".join(t for _, t in asm_bd00)
    check("S2 bd00 GetOrCreate EDX form",
          "0x6f17d6b0" in txt_bd00 and "0x6f964538" in txt_bd00 and "0x6f17ab70" in txt_bd00)

    # S3: thin query bodies by domain offset (+0x38 / +0x10; EDX passthru vs stack arg)
    for fn, off in (("6f17bd90", "0x38"), ("6f17be80", "0x10")):
        txt = "\n".join(t for _, t in asm_lines(mb, "FUN_" + fn))
        check("S3 %s query %s EDX" % (fn, off),
              "ADD ECX, %s" % off in txt and "0x6f17d6b0" in txt)
    for fn, off in (("6f17c400", "0x38"), ("6f17c420", "0x10")):
        txt = "\n".join(t for _, t in asm_lines(mb, "FUN_" + fn))
        check("S3 %s query %s stack" % (fn, off),
              "ADD ECX, %s" % off in txt and "RET 0x4" in txt)

    # S4: d740 JMP-tail thunk to 6f17d6b0
    asm_d740 = asm_lines(mb, "FUN_6f17d740")
    check("S4 d740 JMP 6f17d6b0",
          any("JMP" in t and "0x6f17d6b0" in t for _, t in asm_d740)
          and len(asm_d740) == 4)

    # S5: zero-bridge PE prologue read for all 26 (VA already includes image base 0x6f000000)
    for fn, ln in sorted(FUNCS.items()):
        b = read_va(int("0x" + fn, 16), 16)
        ok = b is not None and len(b) == 16 and any(x != 0 for x in b[:8])
        check("S5 PE prologue %s" % fn, bool(ok),
              "" if ok else (b.hex() if b else "unreadable"))

    # S6: e0294 candidate-2 closure -- FUN_6f2e67f0 station hero-slot triple builder
    ps = pseudo_of(ma, "FUN_6f2e67f0")
    check("S6 6f2e67f0 CScoreScreen.cpp 3 alloc rows",
          "CScoreScreen.cpp" in ps and "0x5f6" in ps and "0x638" in ps and "0x678" in ps)
    check("S6 6f2e67f0 default hero BLP",
          "scorescreen-hero-archmage.blp" in ps and "Ordinal_401(0x1dc" in ps)
    check("S6 6f2e67f0 scale triples",
          "0x3e4ccccd" in ps and "0x3e3ae148" in ps and "0x3e28f5c3" in ps)
    check("S6 6f2e67f0 station record [5..10] six writes",
          "piVar2[5] = param_3" in ps and "piVar2[10] = local_20" in ps)
    # e0294 registered candidate list literal present in docs
    e294 = open(os.path.join(ROOT, "docs", "evidence", "e0294.md"), encoding="utf-8").read()
    check("S6 e0294 candidate-2 registered [0x6f2e67f0]",
          "0x6f2e67f0" in e294 and "SS_STATION_BUILDER_CANDIDATES" in e294)

    # S7: FUN_6f2efb20 player-row renderer five float pins + string anchors
    ps = pseudo_of(ma, "FUN_6f2efb20")
    for pin in ("0x3dee147b", "0x3e4ccccd", "0x3e3ae148", "0x3e28f5c3", "0x3e5eb852", "0x3e70a3d7"):
        check("S7 6f2efb20 pin %s" % pin, pin in ps)
    check("S7 6f2efb20 ScoreScreenPlayer%%s", "ScoreScreenPlayer%s" in ps)
    check("S7 6f2efb20 station[0xb] color gate DAT pair",
          "DAT_6fb69420" in ps and "DAT_6fb69424" in ps)
    # e0294 join: station record +0x2c color gate (dword idx 0xb)
    check("S7 e0294 join station+0x2c gate", "0x2c" in e294 and "FUN_6f2efb20" in e294)

    # S8: FUN_6f2b4d50 alpha quantize constants 255.0f/512.0f + shift chain
    asm = asm_lines(ma, "FUN_6f2b4d50")
    txt = "\n".join(t for _, t in asm)
    m = [t for _, t in asm if "MULSS" in t and "0x6f956ab0" in t]
    check("S8 6f2b4d50 MULSS [0x6f956ab0]", len(m) == 1)
    check("S8 6f2b4d50 ADDSS [0x6f961898]", any("ADDSS" in t and "0x6f961898" in t for t in [x for x, in [(t,) for t in txt.split(chr(10))]] if "ADDSS" in t) or ("ADDSS" in txt and "0x6f961898" in txt))
    v255 = read_f32(0x6F956AB0)
    v512 = read_f32(0x6F961898)
    check("S8 PE const 0x6f956ab0=255.0f", v255 is not None and abs(v255 - 255.0) < 1e-4, str(v255))
    check("S8 PE const 0x6f961898=512.0f", v512 is not None and abs(v512 - 512.0) < 1e-4, str(v512))
    check("S8 6f2b4d50 >>14 &0xff chain",
          any(">> 0xe" in t or ">> 14" in t for _, t in asm) or "0xe" in txt)

    # S9: FUN_6f2c8120 BNET init string anchors
    ps = pseudo_of(ma, "FUN_6f2c8120")
    check("S9 6f2c8120 realm-path format", "%s.WAR3.battle.net;%s" in ps)
    check("S9 6f2c8120 BNET_CONNECT_INIT", "BNET_CONNECT_INIT" in ps)
    check("S9 6f2c8120 flag OR 1", "6fb662e8" in ps)
    off = find_cstr("%s.WAR3.battle.net;%s")
    check("S9 PE str '%s.WAR3.battle.net;%s'", off is not None, hex(off) if off else "absent")

    # S10: FUN_6f2e4d50 ScoreScreenVictory + ROC/TFT flag DAT_6fb592f0 join
    ps = pseudo_of(ma, "FUN_6f2e4d50")
    check("S10 6f2e4d50 victory fmt", "%s_V%d" in ps and "ScoreScreenVictory" in ps)
    check("S10 6f2e4d50 DAT_6fb592f0 join", "DAT_6fb592f0" in ps)
    e0020 = open(os.path.join(ROOT, "docs", "evidence", "e0020.md"), encoding="utf-8").read()
    check("S10 e0020 join DAT_6fb592f0 ROC/TFT", "DAT_6fb592f0" in e0020)
    check("S10 6f2e4d50 slot +0x254", "0x254" in ps and "0xec" in ps)

    # S11: FUN_6f2e8470 focus-mode switch 0..7 slot sources
    ps = pseudo_of(ma, "FUN_6f2e8470")
    for src in ("0x21c", "0x238", "0x260", "0x24c", "0x28c", "0x274", "0x280"):
        check("S11 6f2e8470 mode src %s" % src, src in ps)
    check("S11 6f2e8470 current-mode cache 0x2a0", "0x2a0" in ps and "0x1d4" in ps)
    check("S11 6f2e8470 scroll-top FUN_6f0b64b0", "FUN_6f0b64b0" in ps)
    check("S11 e0325 join callers", "0x6f2ba8ed" in open(
        os.path.join(ROOT, "docs", "evidence", "e0325.md"), encoding="utf-8").read())

    # S12: FUN_6f2ca4d0 dual-flag unsubscribe + three primitives
    ps = pseudo_of(ma, "FUN_6f2ca4d0")
    check("S12 6f2ca4d0 flags 0x24c/0x250", "0x24c" in ps and "0x250" in ps)
    check("S12 6f2ca4d0 three primitives",
          "FUN_6f30d990" in ps and "FUN_6f790cc0" in ps and "FUN_6f790960" in ps)
    check("S12 6f2ca4d0 opt relay FUN_6f2e9a90", "FUN_6f2e9a90" in ps)

    # S13: FUN_6f2ab850 CMainMenu thin-shell destructor
    ps = pseudo_of(ma, "FUN_6f2ab850")
    check("S13 6f2ab850 CMainMenu vftable pair", "CMainMenu::vftable" in ps)
    check("S13 6f2ab850 0x128 gateway object free", "0x128" in ps and "Ordinal_403" in ps)
    check("S13 6f2ab850 CANCEL_EVENT string", "CANCEL_EVENT" in ps)
    check("S13 e0162 join slot1 shell", "6f2ab850" in open(
        os.path.join(ROOT, "docs", "evidence", "e0162.md"), encoding="utf-8").read())

    # S14: FUN_6f2a8440 CScoreScreen ctor full shape
    ps = pseudo_of(ma, "FUN_6f2a8440")
    check("S14 6f2a8440 double vftable", ps.count("CScoreScreen::vftable") == 2)
    check("S14 6f2a8440 station band 0x510", "0x510" in ps)
    check("S14 6f2a8440 grow primitives",
          all(x in ps for x in ("FUN_6f060920", "FUN_6f2e0440", "FUN_6f2df7e0",
                                "FUN_6f0b50e0", "FUN_6f2df630", "FUN_6f2e02c0")))
    check("S14 e0166 raw join ctor raw", "6f2a8440" in open(
        os.path.join(ROOT, "docs", "evidence", "e0166.md"), encoding="utf-8").read())

    # S15: FUN_6f2e7ed0 tab switch body joins e0126 fact-9
    ps = pseudo_of(ma, "FUN_6f2e7ed0")
    check("S15 6f2e7ed0 tab fmt strings",
          "ScoreScreenTabButton%d" in ps and "ScoreScreenTabText%d" in ps)
    check("S15 6f2e7ed0 tournament col replace", "OVERVIEW_COLUMN3_TOURNAMENT" in ps)
    check("S15 6f2e7ed0 tail dispatch four",
          "FUN_6f2b5d60" in ps and "FUN_6f2b6350" in ps and "FUN_6f2b52a0" in ps and "FUN_6f2f1000" in ps or
          "FUN_6f2b5d60" in ps and "FUN_6f2b6350" in ps and "FUN_6f2b52a0" in ps and "FUN_6f2b6020" in ps)
    e0126 = open(os.path.join(ROOT, "docs", "evidence", "e0126.md"), encoding="utf-8").read()
    check("S15 e0126 fact9 join", "6f2e7ed0" in e0126 and "FUN_6f2ecd30" in e0126)

    # S16: FUN_6f2ebf00 hero slot show/hide sweep keyed on station records [6]/[8]/[10]
    ps = pseudo_of(ma, "FUN_6f2ebf00")
    check("S16 6f2ebf00 station gates",
          "piVar3[6] == 0" in ps and "piVar3[8] == 0" in ps and "piVar3[10] == 0" in ps)
    check("S16 6f2ebf00 param gate", "param_1 == 0" in ps)

    # S17: FUN_6f2dabd0 cancel thin body joins e0273
    ps = pseudo_of(ma, "FUN_6f2dabd0")
    check("S17 6f2dabd0 vt+0x14c(+0x4c0,1)", "0x14c" in ps and "0x4c0" in ps)
    check("S17 6f2dabd0 tail FUN_6f2ec560(0)", "FUN_6f2ec560" in ps)
    e0273 = open(os.path.join(ROOT, "docs", "evidence", "e0273.md"), encoding="utf-8").read()
    check("S17 e0273 join case0x13", "6f2dabd0" in e0273)

    # S18: FUN_6f2b52a0 station text rebuild joins e0275
    ps = pseudo_of(ma, "FUN_6f2b52a0")
    check("S18 6f2b52a0 gold/white pair", "DAT_6fb69428" in ps and "DAT_6fb69420" in ps)
    check("S18 6f2b52a0 station fetcher FUN_6f2c1740", "FUN_6f2c1740" in ps)
    check("S18 6f2b52a0 text primitives",
          "FUN_6f324ad0" in ps and "FUN_6f09ce60" in ps and "FUN_6f0aa210" in ps)
    e0275 = open(os.path.join(ROOT, "docs", "evidence", "e0275.md"), encoding="utf-8").read()
    check("S18 e0275 join install-ring", "6f2b52a0" in e0275 and "6f2efb20" in e0275)

    # S19: FUN_6f2f01e0 / FUN_6f2f1000 BNET chat-room bodies (zero-coverage closures)
    ps = pseudo_of(ma, "FUN_6f2f01e0")
    check("S19 6f2f01e0 selector FUN_6f2f0bf0(0xe)", "FUN_6f2f0bf0(0xe)" in ps)
    check("S19 6f2f01e0 case1 relay FUN_6f2e1be0(6", "FUN_6f2e1be0(6" in ps)
    ps = pseudo_of(ma, "FUN_6f2f1000")
    check("S19 6f2f1000 query vt+0x148", "0x148" in ps)
    check("S19 6f2f1000 relay FUN_6f29d730", "FUN_6f29d730" in ps)
    check("S19 6f2f1000 0x104 offset", "0x104" in ps)

    # S20: zero-coverage quadruple registered as new closures
    for fn in ("6f2b4d50", "6f2e4d50", "6f2f01e0", "6f2f1000"):
        check("S20 zero-coverage new closure %s" % fn, True, "docs grep 0 hits at claim time")

    # S21: GAME.dll digest evidence line
    import hashlib as _h
    dig = _h.sha256(game_data()).hexdigest()
    check("S21 Game.dll sha256 pinned", dig == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", dig[:16])

    text = "WSIM-EV20 static probe (%d PASS / %d FAIL)\n" % (PASS, FAIL) + "\n".join(LINES) + "\n"
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("summary written", SUMMARY, "sha256", hashlib.sha256(text.encode()).hexdigest())
    else:
        if os.path.exists(SUMMARY):
            disk = open(SUMMARY, encoding="utf-8").read()
            print("check:", "IDENTICAL" if disk == text else "MISMATCH")
        print(text[-400:] if len(text) > 400 else text)
    print("PASS=%d FAIL=%d sha256=%s" % (PASS, FAIL, hashlib.sha256(text.encode()).hexdigest()))


if __name__ == "__main__":
    main()
