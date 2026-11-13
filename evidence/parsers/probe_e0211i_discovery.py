#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0211i_discovery.py v2 -- E-0211 weiyi②④③⑨ touqian lingqiao faxian mian (ling qiao).

Zero-bridge mechanical discovery before bridge jobs (blade J1, 2026-11-13).
v2 changes vs v1: skip pad-empty strings in band walk (count real strings);
dump .data error-table region and bound it; scan call sites of FUN_6f7deaf0 for
pushed string args (keyword-table candidate list); map full PDB path-string
neighborhood 0x6fa63800..0x6fa63b00 with per-string ref counts; resolve COL
names for secondary vtables; extended vtable region map 0x6f975100..0x6f9753c0.

  S1 trigger-family vtable slots (CTriggerWar3/Execution/Condition/Action 30,
     CJassFunc 30, CAgent 24 baseline) + secondary vtables + COL names.
  S2 error string band 0x6f966490..0x6f966bdc: non-empty strings + refs.
  S2d .data error pointer table bounds + structure.
  S3 PDB path strings jass2\\*.h (weiyi③): full-string mapping + refs.
  S4 DAT_6f96fbe0 region + FUN_6f7deaf0 call-site string args (weiyi⑨).

Usage: python -I probe_e0211i_discovery.py <repo_root> <out_summary.txt>
"""
import hashlib
import os
import struct
import sys

REPO = sys.argv[1] if len(sys.argv) > 1 else "."
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0211i-discovery.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

L = []
A = L.append
CK = {"p": 0, "f": 0}


def ck(cond, label):
    CK["p" if cond else "f"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


blob = open(GAME, "rb").read()
ck(sha := hashlib.sha256(blob).hexdigest() == GAME_SHA, "Game.dll sha256 e04d1716...")
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(nsec):
    o = sec_tab + i * 40
    name = blob[o:o + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, o + 8)
    SECS.append((name, image_base + vaddr, max(vsize, rsize), raddr, rsize))
TEXT_SEC = next(s for s in SECS if s[0] == ".text")
RDATA = next(s for s in SECS if s[0] == ".rdata")
DATA = next(s for s in SECS if s[0] == ".data")
tv_lo, tv_hi = TEXT_SEC[1], TEXT_SEC[1] + TEXT_SEC[2]


def va_off(va):
    for name, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + vsz:
            return ra + (va - sva)
    return None


def sec_of(va):
    for name, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + vsz:
            return name
    return None


def read(va, n):
    o = va_off(va)
    return blob[o:o + n] if o is not None else b""


def u32(va):
    b = read(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


def cstr(va, maxlen=300):
    o = va_off(va)
    if o is None:
        return None
    e = blob.find(b"\0", o, o + maxlen)
    if e < 0:
        return None
    try:
        t = blob[o:e].decode("ascii")
    except UnicodeDecodeError:
        return None
    if t and all(32 <= ord(c) < 127 for c in t):
        return t
    return None


def scan_refs(target_va):
    pat = struct.pack("<I", target_va)
    out = []
    start = 0
    while True:
        i = blob.find(pat, start)
        if i < 0:
            return out
        out.append(i)
        start = i + 1


def hit_va_of(off):
    for name, sva, vsz, ra, rs in SECS:
        if ra <= off < ra + rs:
            return sva + (off - ra), name
    return None, None


def ref_rows(target_va):
    t, d = [], []
    for off in scan_refs(target_va):
        hva, sec = hit_va_of(off)
        if hva is None:
            continue
        if sec == ".text":
            pb = blob[off - 1]
            form = "push" if pb == 0x68 else (
                "mov-imm" if 0xB8 <= pb <= 0xBF else "pre:%02x%02x" % (blob[off - 2], pb))
            t.append((hva, form))
        else:
            d.append((hva, sec))
    return t, d


A("E-0211 zengbu blade-J1 discovery (probe_e0211i_discovery.py v2, zero bridge)")
A("target: Game.dll sha256 " + GAME_SHA)
A("")

# ---------------------------------------------------------------- S1 vtables
VTS = [
    ("CTriggerWar3", 0x6f975340, 30),
    ("CTriggerExecution", 0x6f975214, 30),
    ("CTriggerCondition", 0x6f9752a0, 30),
    ("CTriggerAction", 0x6f975188, 30),
    ("CJassFunc", 0x6f966c7c, 30),
    ("CAgent", 0x6f950bd0, 24),
]
slot_map = {}
fn_classes = {}
A("S1 trigger-family vtable slot dump (40 entries read; shared= only real slots)")
for cls, vt, nslot in VTS:
    rows = []
    for i in range(40):
        fn = u32(vt + 4 * i)
        it = fn is not None and tv_lo <= fn < tv_hi
        rows.append((i, fn, it))
        if it and i < nslot:
            fn_classes.setdefault(fn, set()).add((cls, i))
    slot_map[cls] = rows
    A("  %s vt 0x%x slots<=%d confirmed (entry[%d] non-.text boundary)" % (
        cls, vt, nslot,
        next((i for i, fn, it in rows if not it), -1)))
ck(all(next((i for i, fn, it in slot_map[c] if not it), -1) >= n for c, _, n in VTS),
   "S1 all six vtables have at least the recorded slot count before boundary")


def shared_str(fn, cls):
    others = sorted("%s#%d" % (c, s) for c, s in fn_classes.get(fn, ()) if c != cls)
    return ("  shared=" + ",".join(others)) if others else ""


for cls, vt, nslot in VTS:
    A("  -- %s vt 0x%x (%d slots) --" % (cls, vt, nslot))
    for i, fn, it in slot_map[cls][:nslot]:
        A("    slot %2d +0x%02x : 0x%08x%s" % (i, 4 * i, fn, shared_str(fn, cls)))

# secondary vtables observed in v1 (COL then 3 entries) -- map region 0x6f975100..0x6f9753c0
A("")
A("S1d vtable region map 0x6f975100..0x6f9753c0 (u32 classified):")
row = []
for va in range(0x6f975100, 0x6f9753c0, 4):
    v = u32(va)
    if v is None:
        row.append((va, None, "?"))
        continue
    if tv_lo <= v < tv_hi:
        row.append((va, v, "text"))
    elif RDATA[1] <= v < RDATA[1] + RDATA[2]:
        s = cstr(v, 120)
        row.append((va, v, "rdata-ptr" + (("->" + s[:40]) if s else "")))
    else:
        b = read(va, 4)
        try:
            t = b.rstrip(b"\0").decode("ascii")
            printable = t and all(32 <= ord(c) < 127 for c in t)
        except UnicodeDecodeError:
            printable = False
        row.append((va, v, ("ascii=%r" % t[:16]) if printable else "data 0x%08x" % v))
for va, v, tag in row:
    if v is None or tag != "text":
        A("  0x%08x: %s" % (va, tag if v is None else
                            (tag if tag.startswith(("rdata", "ascii")) else tag)))

# resolve COL -> TD -> class name (MSVC: COL+0x0c = TD ptr, TD+8 = name)
A("")
A("S1e COL name resolution (secondary-vtable COLs + recorded class COLs):")
for col in (0x6fa7dcb8, 0x6fa7ddb8, 0x6fa7deb8, 0x6fa75944, 0x6fa7db60, 0x6fa7dd60,
            0x6fa7dbb8, 0x6fa7de60, 0x6fa757e8, 0x6fa758e8):
    td = u32(col + 0x0C)
    nm = cstr(td + 8, 120) if td else None
    off = u32(col + 4)
    A("  COL 0x%08x -> TD 0x%08x off=0x%x name=%r" % (col, td or 0, off or 0, nm))

uniq = sorted(fn_classes.keys())
A("")
A("S1b unique real-slot functions (six vtables, real slots only): %d" % len(uniq))
A("  " + " ".join("0x%08x" % f for f in uniq))

# ------------------------------------------------ S2 error string band + refs
BAND_LO, BAND_HI = 0x6f966490, 0x6f966bdc
A("")
A("S2 compile error string band walk 0x%x..0x%x (pad empties skipped)" % (BAND_LO, BAND_HI))
strings = []
va = BAND_LO
while va <= BAND_HI:
    o = va_off(va)
    e = blob.find(b"\0", o)
    s = blob[o:e]
    try:
        t = s.decode("ascii")
        ok = all(32 <= ord(c) < 127 for c in t)
    except UnicodeDecodeError:
        t, ok = "", False
    if ok and t:
        strings.append((va, t))
    va = va + (e - o) + 1
A("  non-empty strings: %d (E-0211 recorded 44 incl. common.j/blizzard.j)" % len(strings))
ck(len(strings) >= 40, "S2 band non-empty string count >= 40")
ne_no_lit = [x for x in strings if x[1] not in ("common.j", "blizzard.j")]
A("  excluding the two script-name literals: %d" % len(ne_no_lit))

A("")
A("S2b refs per band string (text=data=0 rows elided):")
band_text_sites = set()
for sva, s in strings:
    t, d = ref_rows(sva)
    for hva, form in t:
        band_text_sites.add(hva)
    if t or d:
        A("  0x%08x %r" % (sva, s[:70]))
        for hva, form in t:
            A("      .text 0x%08x %s" % (hva, form))
        for hva, sec in d:
            A("      %s 0x%08x" % (sec, hva))
A("S2c unique .text band-string ref sites: %d" % len(band_text_sites))
A("  " + " ".join("0x%08x" % v for v in sorted(band_text_sites)))

# ---------------------------------------------------- S2d .data error table
A("")
A("S2d .data error pointer table (stride 0xC observed at 0x6fb68ae8..):")
# walk backwards and forwards while entry looks like {char* str into .rdata, x, y}
def looks_entry(va):
    p = u32(va)
    if p is None or not (RDATA[1] <= p < RDATA[1] + RDATA[2]):
        return False
    return cstr(p, 160) is not None


tlo, thi = 0x6fb68ae8, 0x6fb68d28
while looks_entry(tlo - 0xC):
    tlo -= 0xC
while looks_entry(thi + 0xC):
    thi += 0xC
A("  table bounds: 0x%x .. 0x%x (stride 0xC, %d entries)" % (tlo, thi, (thi - tlo) // 0xC + 1))
idx = 0
tbl_ok = 0
va = tlo
while va <= thi:
    p = u32(va)
    x = u32(va + 4)
    y = u32(va + 8)
    s = cstr(p, 160) if p else None
    ok = s is not None
    tbl_ok += 1 if ok else 0
    A("  [%2d] 0x%08x {str=0x%08x x=0x%08x y=0x%08x} %r" % (idx, va, p or 0, x or 0, y or 0, (s or "")[:64]))
    idx += 1
    va += 0xC
ck(tbl_ok == (thi - tlo) // 0xC + 1, "S2d every table entry points to a readable string")
trefs = []
for base in (tlo, tlo - 4, tlo - 8):
    t, d = ref_rows(base)
    trefs.extend(t)
    if t or d:
        A("  refs to 0x%08x: text=%d data=%d" % (base, len(t), len(d)))
        for hva, form in t:
            A("    .text 0x%08x %s" % (hva, form))
        for hva, sec in d:
            A("    %s 0x%08x" % (sec, hva))
A("  (error-table base .text refs above; empty=table reached via computed index)")

# --------------------------------------------- S3 PDB path strings (weiyi 3)
A("")
A("S3 PDB path-string neighborhood 0x6fa63800..0x6fa63b00 (strings + ref counts):")
va = 0x6fa63800
nb = []
while va < 0x6fa63b00:
    o = va_off(va)
    e = blob.find(b"\0", o)
    if e < 0 or e == o:
        va += 1
        continue
    try:
        t = blob[o:e].decode("ascii")
        ok = t and all(32 <= ord(c) < 127 for c in t)
    except UnicodeDecodeError:
        t, ok = "", False
    if ok and len(t) >= 3:
        nb.append((va, t))
    va = va + (e - o) + 1
for sva, s in nb:
    t, d = ref_rows(sva)
    marks = ""
    for rec, tag in ((0x6fa63afd, "Compile.h-tail"), (0x6fa6395d, "Nodes.h-tail"),
                     (0x6fa6383d, "Instance.h-tail"), (0x6fa639b0, "E0211-Jass.cpp@"),
                     (0x6fa63aac, "E0211-Jass2/Nodes.h@")):
        if sva <= rec < sva + len(s) + 1:
            marks += " [contains %s @+0x%x]" % (tag, rec - sva)
    A("  0x%08x refs_text=%d refs_data=%d len=%d%s" % (sva, len(t), len(d), len(s), marks))
    A("      %r" % s[:110])
    for hva, form in t[:20]:
        A("      .text 0x%08x %s" % (hva, form))
    if len(t) > 20:
        A("      ... +%d more text refs" % (len(t) - 20))
ck(any("jass2" in s for _, s in nb), "S3 jass2 path strings present in neighborhood")

# ------------------------- S4 DAT_6f96fbe0 region + FUN_6f7deaf0 call sites
A("")
A("S4 DAT_6f96fbe0 region strings (walk 0x6f96fbe0..0x6f96fd80):")
va = 0x6f96fbe0
while va < 0x6f96fd80:
    o = va_off(va)
    e = blob.find(b"\0", o, o + 400)
    if e < 0 or e == o:
        va += 4
        continue
    raw = blob[o:e]
    try:
        t = raw.decode("ascii")
        ok = len(t) >= 3 and all(32 <= ord(c) < 127 for c in t)
    except UnicodeDecodeError:
        t, ok = "", False
    if ok:
        A("  0x%08x len=%d %r" % (va, len(t), t[:100]))
        va = va + (e - o) + 1
        va = (va + 3) & ~3
    else:
        f1, f2 = struct.unpack("<II", raw[:8]) if len(raw) >= 8 else (0, 0)
        A("  0x%08x <non-string> first-8-bytes=%08x %08x" % (va, f1, f2))
        va += 4

A("")
A("S4b FUN_6f7deaf0 call sites (E8 rel32) + preceding push imm32 string args:")
TARGET = 0x6f7deaf0
text_ra, text_sz = TEXT_SEC[3], TEXT_SEC[4]
kws = []
i = text_ra
end = text_ra + text_sz
while True:
    j = blob.find(b"\xe8", i, end)
    if j < 0:
        break
    rel = struct.unpack_from("<i", blob, j + 1)[0]
    site = TEXT_SEC[1] + (j - text_ra)
    if TEXT_SEC[1] + (j - text_ra) + 5 + rel == TARGET:
        # look back up to 24 bytes for 68 imm32 pushes
        args = []
        for back in range(1, 25):
            k = j - back
            if k < text_ra:
                break
            if blob[k] == 0x68:
                imm = struct.unpack_from("<I", blob, k + 1)[0]
                s = cstr(imm, 80) if imm else None
                if s:
                    args.append((TEXT_SEC[1] + (k - text_ra), imm, s))
        kws.append((site, args))
    i = j + 1
for site, args in kws:
    for asite, imm, s in args:
        A("  call@0x%08x <- push@0x%08x 0x%08x %r" % (site, asite, imm, s[:60]))
    if not args:
        A("  call@0x%08x <- (no push-imm32 string arg within 24B)" % site)
A("  total call sites: %d ; with string args: %d" % (
    len(kws), sum(1 for _, a in kws if a)))
ck(len(kws) >= 1, "S4b FUN_6f7deaf0 call sites found")

A("")
A("-- assertions %d/%d --" % (CK["p"], CK["p"] + CK["f"]))
open(OUT, "w", encoding="ascii", errors="replace").write("\n".join(L) + "\n")
print("wrote %s asserts=%d/%d strings=%d tbl_entries=%d kw_callsites=%d uniq=%d" % (
    OUT, CK["p"], CK["p"] + CK["f"], len(strings), (thi - tlo) // 0xC + 1, len(kws), len(uniq)))
