#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev15_static.py — WSIM-EV15 对局线沿留续取证窗 R261 静态探针

断言机械取自：
  - 本窗 5 job raw（evidence/raw/out-20261212100640-ev15-a-core-lnr9.json 等 5 件）
  - 在库 raw join（out-20261212084908-wsimev14-d / bsev13-i / bsev13-j / bstat-b10）
  - 零桥 PE 直读（testdata/WarcraftIIIFrozenThrone/Game.dll，sha256
    e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a）
  - 在库文档锚（docs/evidence/e0193.md / evidence/summaries/e0209-hud-static.txt）

用法：
  python -I evidence/parsers/probe_wsim_ev15_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev15_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev15_static.py --check    # 对摘要核哈希
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW = {
    "a": "out-20261212100640-ev15-a-core-lnr9.json",
    "b": "out-20261212100815-ev15-b-chained-69s5.json",
    "c": "out-20261212100924-ev15-c-dtor-ufnt.json",
    "d": "out-20261212101012-ev15-d-dtor2-rirl.json",
    "e": "out-20261212101043-ev15-e-hosts-yfcj.json",
    "wsimev14d": "out-20261212084908-wsimev14-d-fpinsert-9yf5.json",
    "bsev13i": "out-20261212072734-bsev13-i-fp-insert-callers-oyj6.json",
    "bsev13j": "out-20261212073439-bsev13-j-fp-tag-callers-jqgg.json",
    "bstatb10": "out-20261212050720-bstat-b10-append-callers-gn5s.json",
}
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev15-20261212.txt")

PASS = 0
FAIL = 0
LINES = []


def check(name, cond, detail=""):
    global PASS, FAIL
    if cond:
        PASS += 1
        LINES.append(f"PASS {name}" + (f" | {detail}" if detail else ""))
    else:
        FAIL += 1
        LINES.append(f"FAIL {name}" + (f" | {detail}" if detail else ""))


def load_raw(key):
    p = os.path.join(ROOT, "evidence", "raw", RAW[key])
    return json.load(open(p, encoding="utf-8"))


def call_map(doc):
    """tool+args -> (isError, normalized_result)"""
    out = {}
    for r in doc["results"]:
        c = r["call"]
        res = r["result"]
        sc = res.get("structuredContent") or {}
        nr = sc.get("normalized_result")
        if isinstance(nr, str) and len(nr) > 2:
            try:
                nr = json.loads(nr)
            except Exception:
                pass
        out[(c["tool"], json.dumps(c.get("args", {}), sort_keys=True))] = (
            res.get("isError"),
            nr,
        )
    return out


def get_cm(cm, tool, args):
    return cm.get((tool, json.dumps(args, sort_keys=True)))


# ---------- PE 直读基元 ----------
_b = open(DLL, "rb").read()
_pe = struct.unpack_from("<I", _b, 0x3C)[0]
_nsec = struct.unpack_from("<H", _b, _pe + 6)[0]
_opt = struct.unpack_from("<H", _b, _pe + 20)[0]
_imgbase = struct.unpack_from("<I", _b, _pe + 24 + 28)[0]
_secs = []
for _i in range(_nsec):
    _off = _pe + 24 + _opt + _i * 40
    _vs, _va, _rs, _ra = struct.unpack_from("<IIII", _b, _off + 8)
    _secs.append((_va, _vs, _ra, _rs))


def rd(va, n):
    rva = va - _imgbase
    for va0, vs, ra, rs in _secs:
        if va0 <= rva < va0 + max(vs, rs):
            o = ra + (rva - va0)
            return _b[o : o + n]
    return None


def dw(va):
    return struct.unpack("<I", rd(va, 4))[0]


def col_class(col):
    td = dw(col + 0xC)
    if not (0x6FB00000 <= td < 0x6FC00000):
        return None
    return rd(td + 8, 48).split(b"\x00")[0].decode(errors="replace")


def vt_of(slot, span=0x1000):
    for back in range(4, span, 4):
        c = dw(slot - back)
        if 0x6FA60000 <= c < 0x6FA98000:
            return slot - back + 4, c
    return None, None


def sha_file(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


# ---------- R0 raw 摘要钉 ----------
LINES.append("== R0 raw sha256 ==")
for k, fn in RAW.items():
    p = os.path.join(ROOT, "evidence", "raw", fn)
    LINES.append(f"R0 {k} {fn} sha256={sha_file(p)}")
check("R0 dll digest", sha_file(DLL) == DLL_SHA)

# ---------- S1 ev15-a ----------
cm = call_map(load_raw("a"))
LINES.append("== S1 ev15-a core ==")
err, nr = get_cm(cm, "procedure_callers", {"procedure": "FUN_6f246760"})
check("S1a factory6210 callers empty", err is None and nr == [], repr(nr))
err, nr = get_cm(cm, "procedure_callers", {"procedure": "FUN_6f247b90"})
check("S1b factory7b90 callers empty", err is None and nr == [], repr(nr))
err, nr = get_cm(cm, "procedure_callers", {"procedure": "FUN_6f0f4830"})
check("S1c 6f0f4830 callers=={6f0f5230}", nr == ["0x6f0f5230"], repr(nr))
for fn, ln, blk, callers in [
    ("FUN_6f1126f0", 134, 6, ["0x6f11b180"]),
    ("FUN_6f1139e0", 99, 7, ["0x6f1123b0"]),
]:
    err, nr = get_cm(cm, "procedure_info", {"procedure": fn})
    ok = err is None and nr.get("length") == ln and nr.get("basicblock_count") == blk
    check(f"S1d {fn} info {ln}B/{blk}blk", ok, repr(nr.get("length")))
    err, nr = get_cm(cm, "procedure_callers", {"procedure": fn})
    check(f"S1e {fn} callers=={callers}", nr == callers, repr(nr))
hosts = [
    "0x6f3aa8e0", "0x6f3b6b70", "0x6f3d7dc0", "0x6f3d7e50",
    "0x6f3d7ee0", "0x6f526530", "0x6f57dac0",
]
for h in hosts:
    err, nr = get_cm(cm, "resolve_containing_procedure", {"address": h})
    proc = (nr or {}).get("procedure") or {}
    check(f"S1f resolve {h} entry {proc.get('name')}",
          (nr or {}).get("found") is True and proc.get("address") == h,
          repr(proc.get("name")))
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f68ca80"})
check("S1g 6f68ca80 72B/1blk", nr.get("length") == 72 and nr.get("basicblock_count") == 1)
err, nr = get_cm(cm, "procedure_pseudo_code", {"procedure": "FUN_6f68ca80"})
ok = err is None and "FUN_6f6cbb20" in nr and "local_14" in nr and "in_ECX + 4" in nr
check("S1h 6f68ca80 body delegate 6f6cbb20/ret out5[1]", ok)
for addr, expect in [
    ("0x6fbc6724", ["0x6f0038d5", "0x6f116dda", "0x6f116de8", "0x6f11ac1f", "0x6f11ac2a"]),
    ("0x6fbc6730", ["0x6f0038e5", "0x6f116dce", "0x6f116de8", "0x6f11ac1a", "0x6f11ac2a"]),
]:
    err, nr = get_cm(cm, "xrefs", {"address": addr})
    check(f"S1i xrefs {addr}=={expect}", nr == expect, repr(nr))
err, nr = get_cm(cm, "read_bytes", {"address": "0x6fbc6704", "length": 96})
check("S1j read_bytes 0x6fbc6704 96B all-zero", nr.get("bytes_hex") == "00" * 96,
      repr(nr.get("bytes_hex", ""))[:60])
err, nr = get_cm(cm, "procedure_callers", {"procedure": "FUN_6f044150"})
first11 = ["0x6f1df560", "0x6f1df710", "0x6f1e2a90", "0x6f1e42d0", "0x6f1e4310",
           "0x6f1e5f80", "0x6f1e7c30", "0x6f1e98b0", "0x6f1f1bb0", "0x6f1f5cb0",
           "0x6f1f5d90"]
ok = err is None and isinstance(nr, list) and nr[:11] == first11 and "0x6f247c10" in nr
check("S1k 6f044150 callers prefix11+6f247c10 member", ok, repr(nr[:3]))
err, nr = get_cm(cm, "procedure_callers", {"procedure": "FUN_6f667900"})
gate5 = ["0x6f3d7dc0", "0x6f3d7e50", "0x6f3d7ee0", "0x6f526530", "0x6f57dac0"]
check("S1l 6f667900 callers==gate5", nr == gate5, repr(nr))
for a, fn in [("0x6f1f29a0", "FUN_6f1f29a0"), ("0x6f1f2a50", "FUN_6f1f2a50"),
              ("0x6f633340", "FUN_6f633340"), ("0x6f635410", "FUN_6f635410"),
              ("0x6f042b10", "FUN_6f042b10"), ("0x6f0fa240", "FUN_6f0fa240"),
              ("0x6f0f9930", "FUN_6f0f9930"), ("0x6f0f9760", "FUN_6f0f9760")]:
    err, nr = get_cm(cm, "resolve_containing_procedure", {"address": a})
    proc = (nr or {}).get("procedure") or {}
    check(f"S1m resolve {a}=={fn}", proc.get("address") == a and proc.get("name") == fn)

# ---------- S2 ev15-b ----------
cm = call_map(load_raw("b"))
LINES.append("== S2 ev15-b chained ==")
err, nr = get_cm(cm, "xrefs", {"address": "0x6f9716f4"})
check("S2a xrefs CPlayerWar3 vt=={ctor6f238811,6f23a7fb}", nr == ["0x6f238811", "0x6f23a7fb"], repr(nr))
err1, _ = get_cm(cm, "xrefs", {"address": "FUN_6f246760"})
err2, _ = get_cm(cm, "xrefs", {"address": "FUN_6f247b90"})
check("S2b xrefs by symbol name rejected (err)", err1 is True and err2 is True)
for a, found, name in [("0x6f0038d5", False, None), ("0x6f0038e5", False, None),
                       ("0x6f11ac1a", True, "FUN_6f11ac10"),
                       ("0x6f11ac2a", True, "FUN_6f11ac10"),
                       ("0x6f11b180", True, "FUN_6f11b180")]:
    err, nr = get_cm(cm, "resolve_containing_procedure", {"address": a})
    got = (nr or {}).get("found")
    proc = (nr or {}).get("procedure") or {}
    ok = err is None and got is found and proc.get("name") == name
    check(f"S2c resolve {a} found={found} {name}", ok, f"got={got} {proc.get('name')}")
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f11b180"})
check("S2d 6f11b180 55B/1blk", nr.get("length") == 55 and nr.get("basicblock_count") == 1)
err, nr = get_cm(cm, "procedure_callers", {"procedure": "FUN_6f11b180"})
check("S2e 6f11b180 callers=={6f03bad0}", nr == ["0x6f03bad0"], repr(nr))
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f6cbb20"})
check("S2f 6f6cbb20 1121B/51blk", nr.get("length") == 1121 and nr.get("basicblock_count") == 51)
err, nr = get_cm(cm, "procedure_pseudo_code", {"procedure": "FUN_6f526530"})
toks = ["FUN_6f24d520", "FUN_6f23ddd0", "FUN_6f662960", "FUN_6f23dac0",
        "FUN_6f662900", "FUN_6f039900", "+ 0x248", "FUN_6f667900", "FUN_6f67b290",
        "& 0x400", "& 0x800", "& 0x1000", "& 0x2000"]
missing = [t for t in toks if t not in nr]
check("S2g 6f526530 body morph-reset tokens", err is None and not missing, repr(missing))
for fn, ln, blk in [("FUN_6f1f29a0", 32, 3), ("FUN_6f1f2a50", 32, 3),
                    ("FUN_6f633340", 50, 3), ("FUN_6f635410", 50, 3)]:
    err, nr = get_cm(cm, "procedure_info", {"procedure": fn})
    check(f"S2h {fn} {ln}B/{blk}blk", nr.get("length") == ln and nr.get("basicblock_count") == blk)

# ---------- S3 ev15-c ----------
cm = call_map(load_raw("c"))
LINES.append("== S3 ev15-c dtor round ==")
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f11ac10"})
check("S3a 6f11ac10 34B/1blk", nr.get("length") == 34 and nr.get("basicblock_count") == 1)
err, nr = get_cm(cm, "procedure_pseudo_code", {"procedure": "FUN_6f11ac10"})
ok = err is None and "DAT_6fbc6724" in nr and "DAT_6fbc6730" in nr and "& 0x20" in nr
check("S3b 6f11ac10 anchor-pair getter bit0x20", ok)
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f03bad0"})
check("S3c 6f03bad0 22B/1blk", nr.get("length") == 22 and nr.get("basicblock_count") == 1)
err, nr = get_cm(cm, "procedure_callers", {"procedure": "FUN_6f03bad0"})
nine = ["0x6f41a090", "0x6f41a3a0", "0x6f41b140", "0x6f4d1fc0", "0x6f52f980",
        "0x6f5917b0", "0x6f591970", "0x6f591af0", "0x6f66eb20"]
check("S3d 6f03bad0 callers==9-set", nr == nine, repr(nr))
err, nr = get_cm(cm, "procedure_assembly", {"procedure": "FUN_6f11b180"})
ok = err is None and "CALL 0x6f1126f0" in nr and "ESI + 0xa8" in nr and "CALL 0x6f03ebf0" in nr
check("S3e 6f11b180 asm 6f10d790/6f03ebf0/6f1126f0([ESI+0xa8])", ok)
err, nr = get_cm(cm, "xrefs", {"address": "0x6f246760"})
check("S3f xrefs 6f246760=={0x6f9716e4}", nr == ["0x6f9716e4"], repr(nr))
err, nr = get_cm(cm, "xrefs", {"address": "0x6f247b90"})
check("S3g xrefs 6f247b90 empty", nr == [], repr(nr))
err, nr = get_cm(cm, "procedure_pseudo_code", {"address": "0x6f23a7fb"})
check("S3h pseudo by interior addr rejected", err is True)

# ---------- S4 ev15-d ----------
cm = call_map(load_raw("d"))
LINES.append("== S4 ev15-d pool closure ==")
err, nr = get_cm(cm, "resolve_containing_procedure", {"address": "0x6f23a7fb"})
proc = (nr or {}).get("procedure") or {}
check("S4a dtor container FUN_6f23a7d0", proc.get("name") == "FUN_6f23a7d0", repr(proc.get("name")))
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f241b90"})
check("S4b 6f241b90 39B/1blk", nr.get("length") == 39 and nr.get("basicblock_count") == 1)
err, nr = get_cm(cm, "procedure_pseudo_code", {"procedure": "FUN_6f241b90"})
ok = err is None and "FUN_6f248680" in nr and "FUN_6f04d1f0" in nr and "param_1 + 4" in nr
check("S4c 6f241b90 destroy factory body (vt+4/6f248680/6f04d1f0)", ok)
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f23f6b0"})
check("S4d 6f23f6b0 23B/1blk", nr.get("length") == 23 and nr.get("basicblock_count") == 1)
err, nr = get_cm(cm, "procedure_pseudo_code", {"procedure": "FUN_6f23f6b0"})
ok = err is None and "s___AVCPlayerWar3___6fb84d18" in nr and "FUN_6f248680" in nr \
    and "FUN_6f04d0f0" in nr and "0xfffffffe" in nr
check("S4e 6f23f6b0 prewarm factory body", ok)
err, nr = get_cm(cm, "read_bytes", {"address": "0x6fa7818c", "length": 16})
check("S4f read_bytes 0x6fa7818c hex pin", nr.get("bytes_hex") == "000000000000000000000000f454b86f")
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f67b290"})
check("S4g 6f67b290 92B/5blk", nr.get("length") == 92 and nr.get("basicblock_count") == 5)

# ---------- S5 ev15-e ----------
cm = call_map(load_raw("e"))
LINES.append("== S5 ev15-e host vtables ==")
err, nr = get_cm(cm, "procedure_info", {"procedure": "FUN_6f23a7d0"})
check("S5a dtor 596B/53blk", nr.get("length") == 596 and nr.get("basicblock_count") == 53)
for fn, slots in [
    ("0x6f3d7dc0", ["0x6f99a014"]),
    ("0x6f3d7e50", ["0x6f999908"]),
    ("0x6f3d7ee0", ["0x6f999c90"]),
    ("0x6f57dac0", ["0x6f9b588c", "0x6f9c77b8", "0x6f9f81ac", "0x6fa1bdd0", "0x6fa4117c"]),
    ("0x6f3aa8e0", ["0x6f991664"]),
    ("0x6f3b6b70", ["0x6f9913ac"]),
]:
    err, nr = get_cm(cm, "xrefs", {"address": fn})
    check(f"S5b xrefs {fn}=={slots}", nr == slots, repr(nr))
err, nr = get_cm(cm, "xrefs", {"address": "0x6f67b290"})
x15 = ["0x6f3d7e41", "0x6f3d7ed1", "0x6f3d7f61", "0x6f49ae42", "0x6f4d25d8",
       "0x6f4e29f3", "0x6f4e9346", "0x6f4fc074", "0x6f4fc3c7", "0x6f502648",
       "0x6f52665d", "0x6f57dc49", "0x6f5b6afe", "0x6f5b70d2", "0x6f5ba848"]
check("S5c xrefs 6f67b290==15-set", nr == x15, repr(nr)[:80])

# ---------- S6 PE 直读 byte pins ----------
LINES.append("== S6 PE direct-read pins ==")
head = rd(0x6F2387B0, 72).hex()
expect_head = ("558bec6aff68c9568c6f64a1000000005083ec185657a174a7b66f33c550"
               "8d45f464a3000000008bf9897df0e8afd4e1ff8d4f14c745fc00000000"
               "c707d00b956fc7470cffffffff")
check("S6a ctor head 72B pin (REA read_bytes 对拍)", head == expect_head)
tail = rd(0x6F2387E0, 0x90)
imm2 = None
i = 0
while i < len(tail) - 5:
    if tail[i] == 0xC7 and tail[i + 1] == 0x07:
        imm2 = struct.unpack_from("<I", tail, i + 2)[0]
    i += 1
check("S6b ctor second c7 07 imm==CPlayerWar3 vt 0x6f9716f4", imm2 == 0x6F9716F4, hex(imm2 or 0))
check("S6c CAgent vt imm==0x6f950bd0 (ctor head +61)",
      struct.unpack_from("<I", rd(0x6F2387B0, 72), 61)[0] == 0x6F950BD0)
thunk = rd(0x6F0038B0, 0x50)
ok = (thunk[0x00:0x05].hex() == "ba5415966f" and thunk[0x05:0x0A].hex() == "b91867bc6f"
      and thunk[0x10:0x15].hex() == "ba5815966f" and thunk[0x15:0x1A].hex() == "b91c67bc6f"
      and thunk[0x20:0x25].hex() == "ba6815966f" and thunk[0x25:0x2A].hex() == "b92467bc6f"
      and thunk[0x30:0x35].hex() == "ba6815966f" and thunk[0x35:0x3A].hex() == "b93067bc6f"
      and thunk[0x40:0x45].hex() == "ba7015966f" and thunk[0x45:0x4A].hex() == "b92c67bc6f")
check("S6d thunk band mov edx/ecx pattern (6718/671c/6724/6730/672c)", ok, thunk.hex()[:60])
jmptgt = struct.unpack_from("<I", thunk, 0x2B)[0]
check("S6e thunk3 jmp target==0x6f053bf0 (atof 装填体)",
      0x6F0038B0 + 0x2F + jmptgt == 0x6F053BF0, hex(jmptgt))
for a, s in [(0x6F961554, b"4.0"), (0x6F961558, b"0.95"), (0x6F961568, b"5.5"), (0x6F961570, b"2.5")]:
    check(f"S6f constpool 0x{a:x}=={s.decode()}", rd(a, 5).split(b"\x00")[0] == s, repr(rd(a, 5)))
desc = rd(0x6F9716C8, 0x30)
check("S6g descriptor PDB string IntegerListener.h",
      desc[0:0x14] == b"le\\IntegerListener.h", repr(desc[0:0x14]))
check("S6h descriptor slots {6fa7818c,6f246760,6f241b90,6f23f6b0}",
      dw(0x6F9716E0) == 0x6FA7818C and dw(0x6F9716E4) == 0x6F246760
      and dw(0x6F9716E8) == 0x6F241B90 and dw(0x6F9716EC) == 0x6F23F6B0)
check("S6i COL@0x6f9716f0==0x6fa780e0 -> TD 0x6fb84d10",
      dw(0x6F9716F0) == 0x6FA780E0 and dw(0x6FA780E0 + 0xC) == 0x6FB84D10)
check("S6j TD+8 name .?AVCPlayerWar3@@",
      rd(0x6FB84D18, 20).split(b"\x00")[0] == b".?AVCPlayerWar3@@", repr(rd(0x6FB84D18, 20)))
vtclasses = {
    "0x6f99a014": ("CBuffAuraBlightRegen", 158),
    "0x6f999908": ("CBuffAuraRegenLife", 158),
    "0x6f999c90": ("CBuffAuraRegenMana", 158),
    "0x6f9b588c": ("CAbilityCargoHold", 195),
    "0x6f9c77b8": ("CAbilityBunker", 195),
    "0x6f991664": ("CInfoPanelUnitDetail", 27),
    "0x6f9913ac": ("CInfoPanelIconArmor", 27),
}
for slot, (cls, idx) in vtclasses.items():
    s = int(slot, 16)
    vt, col = vt_of(s)
    name = col_class(col) if col else None
    ok = vt is not None and name == f".?AV{cls}@@" and (s - vt) // 4 == idx
    check(f"S6k vtable chase {slot}=={cls} slot{idx}", ok,
          f"vt={hex(vt) if vt else None} name={name} idx={(s - vt) // 4 if vt else None}")

# ---------- S7 在库 join ----------
LINES.append("== S7 in-repo joins ==")
cmj = call_map(load_raw("bsev13i"))
for fn, expect in [
    ("FUN_6f0fa140", ["0x6f042680", "0x6f042a50", "0x6f046c80", "0x6f046d80", "0x6f0fa0c0"]),
    ("FUN_6f0f9a40", ["0x6f0f9810", "0x6f0f9ae0"]),
    ("FUN_6f0f9ff0", ["0x6f0f4250"]),
    ("FUN_6f0fa540", ["0x6f0f9a40", "0x6f0f9ff0", "0x6f0fa140", "0x6f0fa530"]),
]:
    err, nr = get_cm(cmj, "procedure_callers", {"procedure": fn})
    check(f"S7a bsev13-i callers {fn}=={expect}", nr == expect, repr(nr))
cmj = call_map(load_raw("bsev13j"))
for fn, expect in [
    ("FUN_6f042680", []),
    ("FUN_6f042a50", ["0x6f1f29a0", "0x6f1f2a50"]),
    ("FUN_6f046c80", ["0x6f633340", "0x6f635410"]),
    ("FUN_6f046d80", []),
    ("FUN_6f0fa0c0", ["0x6f042b10", "0x6f0fa240", "0x6f0faed0"]),
    ("FUN_6f0f9810", ["0x6f0f9930"]),
    ("FUN_6f0f9ae0", ["0x6f0f9760"]),
]:
    err, nr = get_cm(cmj, "procedure_callers", {"procedure": fn})
    check(f"S7b bsev13-j callers {fn}=={expect}", nr == expect, repr(nr))
cmj = call_map(load_raw("wsimev14d"))
err, nr = get_cm(cmj, "procedure_callers", {"procedure": "FUN_6f112a60"})
check("S7c wsimev14-d callers 6f112a60=={6f1126f0,6f1139e0}", nr == ["0x6f1126f0", "0x6f1139e0"], repr(nr))
cmj = call_map(load_raw("bstatb10"))
err, nr = get_cm(cmj, "procedure_callers", {"procedure": "FUN_6f0f4cb0"})
check("S7d bstat-b10 callers 6f0f4cb0=={6f0f4830,6f0f4ca0,6f0f5230}",
      nr == ["0x6f0f4830", "0x6f0f4ca0", "0x6f0f5230"], repr(nr))
e0193 = open(os.path.join(ROOT, "docs", "evidence", "e0193.md"), encoding="utf-8").read()
check("S7e e0193 CGameUI ctor FUN_6f349fa0 in-repo anchor",
      "CGameUI ctor FUN_6f349fa0" in e0193)
e0209 = open(os.path.join(ROOT, "evidence", "summaries", "e0209-hud-static.txt"),
             encoding="utf-8").read()
check("S7f e0209 slot27=6f3b71a0 anchor", "slot27=6f3b71a0" in e0209)

# ---------- 汇总 ----------
head_txt = (
    "WSIM-EV15 对局线沿留续取证窗 R261 静态探针摘要\n"
    f"target Game.dll sha256={DLL_SHA}\n"
    "jobs: ev15-a/b/c/d/e (5 job 65 调用) + 零桥 PE 直读 + 在库 join\n"
    f"PASS={PASS} FAIL={FAIL}\n"
)
body = head_txt + "\n".join(LINES) + "\n"
if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print(f"written {SUMMARY}")
    print(f"sha256={hashlib.sha256(open(SUMMARY,'rb').read()).hexdigest()}")
elif "--check" in sys.argv:
    got = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest()
    print(f"check sha256={got}")
else:
    print(body)
print(f"PASS={PASS} FAIL={FAIL}")
sys.exit(1 if FAIL else 0)
