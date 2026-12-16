# E-0323 增补·取证窗 A（开局镜头与左上酒馆）可复现静态解析。
# 运行：python evidence/parsers/e0323-opening-camera-a.py
# 注意：PE 反汇编段需要 capstone；须用普通 python（不可用 python -I，因其隔离用户
# site-packages）。零 REA job / 零 War3.exe 启动/attach / 零视觉判读；只读样本文件。
import csv
import hashlib
import importlib.util
import os
import re
import struct
import sys
import tempfile
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, os.path.join(ROOT, "evidence", "parsers"))
from probe_e0130_mpq_effective import Arch  # 既有 MPQ 解析器（不另造）

MAP = os.path.join(ROOT, "testdata", "DotA v6.83d.w3x")
MAP2 = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Maps", "DotA v6.83d.w3x")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")

TAVERNS = ["n008", "n0GJ", "n01D", "n0LH", "n01N", "n007",
           "n005", "n0LI", "n01B", "n01P", "n0GK", "n0LJ"]
TARGETS = {
    "FUN_6f3463b0": 0x6f3463b0, "FUN_6f1cc590": 0x6f1cc590,
    "FUN_6f1c7fe0": 0x6f1c7fe0, "FUN_6f1c5bb0": 0x6f1c5bb0,
    "FUN_6f1cd100": 0x6f1cd100, "FUN_6f1cd480": 0x6f1cd480,
    "FUN_6f1c2940": 0x6f1c2940, "FUN_6f1c8400": 0x6f1c8400,
    "FUN_6f346440": 0x6f346440, "FUN_6f345420": 0x6f345420,
    "FUN_6f344ca0": 0x6f344ca0, "FUN_6f341350": 0x6f341350,
    "FUN_6f346210": 0x6f346210, "FUN_6f341a70": 0x6f341a70,
    "FUN_6f343c40": 0x6f343c40, "FUN_6f343dd0": 0x6f343dd0,
    "FUN_6f34daa0": 0x6f34daa0, "FUN_6f34dae0": 0x6f34dae0,
    "FUN_6f34f3a0": 0x6f34f3a0, "FUN_6f03b630": 0x6f03b630,
}

def sha(b):
    return hashlib.sha256(b).hexdigest()

def f32(u):
    return struct.unpack("<f", struct.pack("<I", u))[0]

# ---------------------------------------------------------------- 样本哈希
print("E-0323 OPENING-CAMERA-A STATIC SUMMARY (forensic window A, 2026-12-16)")
print("SOURCE parser=evidence/parsers/e0323-opening-camera-a.py")
print("SCOPE map/script/UnitUI/Neutral tables + Game.dll PE read; no REA job, no War3.exe start/attach")
print("LIMIT conclusions bound to sample sha256 below; no visual inference; headless binary run blocked in this environment")
print("== SAMPLES ==")
for label, path in (("War3.exe", EXE), ("Game.dll", GAME),
                    ("DotA-main", MAP), ("DotA-install", MAP2)):
    b = open(path, "rb").read()
    print("%-14s size=%-9d sha256=%s" % (label, len(b), sha(b)))
blob = open(MAP, "rb").read()
assert blob[:4] == b"HM3W" and blob[0x200:0x204] == b"MPQ\x1a"
with tempfile.TemporaryDirectory(prefix="e0323-opening-a-") as td:
    sliced = os.path.join(td, "nested.mpq")
    with open(sliced, "wb") as f:
        f.write(blob[0x200:])
    arc = Arch("custom-DotA683d", 0, sliced)
    def member(name):
        if arc.find_neutral(name.encode("ascii")) is None:
            return None
        data, err = arc.read_file(name.encode("ascii"))
        return None if err is not None else data

    w3i = member("war3map.w3i")
    jass = member("scripts\\war3map.j")
    ui = member("Units\\UnitUI.slk")
    nstr = member("Units\\NeutralUnitStrings.txt")
    nfun = member("Units\\NeutralUnitFunc.txt")
    print("== MEMBERS ==")
    for name, data in (("war3map.w3i", w3i), ("scripts\\war3map.j", jass),
                       ("Units\\UnitUI.slk", ui),
                       ("Units\\NeutralUnitStrings.txt", nstr),
                       ("Units\\NeutralUnitFunc.txt", nfun),
                       ("war3mapUnits.doo", member("war3mapUnits.doo"))):
        print("%-34s %s" % (name, "MISSING" if data is None
              else "size=%d sha256=%s" % (len(data), sha(data))))
    assert all(x is not None for x in (w3i, jass, ui, nstr, nfun))

    spec = importlib.util.spec_from_file_location(
        "p15", os.path.join(ROOT, "evidence", "parsers", "e0212d15-parse-w3e-w3i.py"))
    p15 = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(p15)
    d = p15.parse_w3i(w3i, 3)
    print("== W3I ==")
    print("ver=%d players=%d forces=%d" % (d["version"], d["player_count"], d["force_count"]))
    for i, p in enumerate(d["players"]):
        print("P%d num=%d type=%d race=%d startidx=%d name=%r e=(%.1f,%.1f)" % (
            i, p["a"], p["b"], p["c"], p["d"], p["name"].decode("utf-8", "replace"),
            f32(p["e"]), f32(p["f"])))

    # 按 LF 切分（不能用 splitlines：样本含 0x85 会被当作行分隔符，行号 +1）
    lines = jass.decode("latin1").split("\n")
    def fn_of(lineno):
        for j in range(lineno, 0, -1):
            m = re.match(r"\s*function\s+(\w+)", lines[j - 1].strip())
            if m:
                return m.group(1)
        return "?"
    print("== SCRIPT ==")
    print("lines=%d" % len(lines))
    for i, l in enumerate(lines, 1):
        s = l.strip()
        if re.match(r"call DefineStartLocation\(\d", s) and i < 98400:
            print("DEFINE-START L%d %s" % (i, s))
        if "call SetCameraBounds(" in s:
            print("SET-CAMERA-BOUNDS L%d fn=%s %s" % (i, fn_of(i), s))
        if re.search(r"call Set(PlayerStartLocation|ForcePlayerStartLocation)\(", s):
            print("BIND-START L%d %s" % (i, s))
    for pat, tag in (("call SetCameraPosition(", "SETPOS"),
                     ("call SetCameraQuickPosition(", "QUICKPOS"),
                     ("call ResetToGameCamera(", "RESET"),
                     ("call SetCameraField(", "SETFIELD")):
        hits = [(i, lines[i-1].strip()) for i in range(1, len(lines)+1) if pat in lines[i-1]]
        for i, s in hits[:8]:
            print("%s L%d fn=%s %s" % (tag, i, fn_of(i), s[:170]))
        print("%s count=%d" % (tag, len(hits)))
    for name in ("XZ2", "SB2", "PMI", "ZG1"):
        inds = [i for i, l in enumerate(lines, 1) if re.match(r"function %s\b" % name, l.strip())]
        print("FUNC %s defline=%s" % (name, inds[:1]))

    # main 内联占位/替换段
    def rawcode(v):
        return bytes([(v >> 24) & 255, (v >> 16) & 255, (v >> 8) & 255, v & 255]).decode("latin1")
    ph = [(i, lines[i-1].strip()) for i in range(1, len(lines)+1)
          if "CreateUnit(p,1848657231," in lines[i-1].strip()]
    print("PLACEHOLDER n0EO count=%d lines=%s" % (len(ph), [i for i, _ in ph]))
    for i, s in ph:
        print("PLACEHOLDER L%d %s" % (i, s))
    for tag, needle in (("READ", "set ZH1=GetUnitX(VX)"), ("REMOVE", "call RemoveUnit(VX)")):
        hits = [i for i, l in enumerate(lines, 1) if needle in l]
        print("%s %s lines=%s" % (tag, needle, hits[:5]))
    for i, l in enumerate(lines, 1):
        m = re.match(r"\s*set (\w+)=CreateUnit\(T4I,(\d+),", l)
        if m and 93340 <= i <= 93400:
            print("REBUILD L%d %s=%s coords=%s" % (i, m.group(1),
                  rawcode(int(m.group(2))), m.group(2)))
    for i, l in enumerate(lines, 1):
        if 93395 <= i <= 93406 and "SetUnitColor" in l:
            print("COLOR L%d %s" % (i, l.strip()))
    for var in ("EI0", "E10", "EO0", "E20", "E30", "E40", "E50", "E60", "E70", "E80", "E90", "EA0"):
        acts = [(i, lines[i-1].strip()) for i in range(1, len(lines)+1)
                if re.search(r"call (ShowUnit|PauseUnit)\(%s," % var, lines[i-1])]
        print("POST %s %s" % (var, ["L%d:%s" % (i, s) for i, s in acts]))

    # UnitUI.slk（PWXL）：Y 变化开新行；X1=单位 ID；X3=file；X7=name
    t = ui.decode("latin1").split("\n")
    rows, cols, cur = {}, {}, 0
    for idx, l in enumerate(t):
        if l.startswith(("ID;", "B;")) or l.strip() in ("E", ""):
            continue
        parts = next(csv.reader([l], delimiter=";", quotechar='"'))
        kpos = next((j for j, x in enumerate(parts) if x.startswith("K")), None)
        if len(parts) < 3 or parts[0] != "C" or kpos is None:
            continue
        val = parts[kpos][1:]
        x = y = None
        for tok in parts[1:kpos]:
            if tok.startswith("X") and tok[1:].isdigit():
                x = int(tok[1:])
            elif tok.startswith("Y") and tok[1:].isdigit():
                y = int(tok[1:])
        if x is None:
            x = 1
        if idx < 53 and (y is None or y == 1):
            cols[x] = val
            continue
        if y is not None and y != cur:
            cur = y
            rows[cur] = {}
        rows.setdefault(cur, {})[x] = val
    byid = {r[1].strip('"'): r for r in rows.values() if 1 in r}
    print("== UNITUI ==")
    print("rows=%d cols=%d X3=%s X7=%s" % (len(rows), len(cols), cols.get(3), cols.get(7)))
    for code in TAVERNS + ["n0EO"]:
        r = byid.get(code)
        print("UNIT %s file=%s name=%s class=%s scale=%s modelScale=%s" % (
            code, r.get(3), r.get(7), r.get(8), r.get(22), r.get(37)))

    def sections(data):
        out = {}
        for m in re.finditer(r"^\[(\w+)\]\s*$(.*?)(?=^\[|\Z)", data.decode("latin1").replace("\r\n", "\n"), re.M | re.S):
            out[m.group(1)] = m.group(2).strip()
        return out
    ns, nf = sections(nstr), sections(nfun)
    print("== NEUTRAL ==")
    for code in TAVERNS:
        print("NEUTRAL %s name=%s sellunits=%s" % (
            code, ns.get(code, "").splitlines()[0] if code in ns else "?",
            next((l for l in nf.get(code, "").splitlines() if l.startswith("Sellunits=")), "?")))
    arc.close()

# ---------------------------------------------------------------- 模型文件可达性
print("== MODEL-FILE REACHABILITY ==")
for fn in ("war3.mpq", "War3Patch.mpq", "War3x.mpq"):
    path = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", fn)
    try:
        a = Arch("install-" + fn, 0, path)
        for name in (b"buildings\\other\\Tavern\\Tavern.mdx",
                     b"buildings\\other\\Tavern\\Tavern.blp"):
            print("MPQ %-14s %-48s %s" % (
                fn, name.decode("ascii"),
                "FOUND" if a.find_neutral(name) is not None else "NOT-FOUND"))
        a.close()
    except Exception as e:
        print("MPQ %-14s ERROR %s" % (fn, str(e)[:100]))

# ---------------------------------------------------------------- PE 静态反汇编
print("== GAME.DLL PE ==")
data = open(GAME, "rb").read()
pe = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, pe + 6)[0]
optsz = struct.unpack_from("<H", data, pe + 20)[0]
base = struct.unpack_from("<I", data, pe + 24 + 28)[0]
secs = []
for i in range(nsec):
    off = pe + 24 + optsz + i * 40
    vsz, va, rsz, rptr = struct.unpack_from("<IIII", data, off + 8)
    secs.append((base + va, vsz, rptr, rsz, data[off:off+8]))
def va2off(va):
    for sva, vsz, rptr, rsz, nm in secs:
        if sva <= va < sva + rsz:
            o = rptr + (va - sva)
            if 0 <= o < len(data):
                return o
    return None
text = next((sva, rptr, rsz) for sva, vsz, rptr, rsz, nm in secs if nm[:4] == b".tex")
def calls_to(target):
    ts, tr, tsz = text
    out = []
    for o in range(tr, tr + tsz - 5):
        if data[o] == 0xE8:
            rel = struct.unpack_from("<i", data, o + 1)[0]
            va = ts + (o - tr)
            if va + 5 + rel == target:
                out.append(va)
    return out
for name, addr in TARGETS.items():
    cs = calls_to(addr)
    print("CALLS %-18s target=0x%08x n=%d sites=%s" % (
        name, addr, len(cs), ",".join("0x%08x" % c for c in cs[:20])))
o = va2off(0x6f1cc890)
print("JUMPTABLE 0x6f1cc890=%s" % ",".join("0x%08x" % x
      for x in struct.unpack_from("<4I", data, o)))
for addr in (0x6f965fc0, 0x6f965fc8, 0x6f965fd4):
    o = va2off(addr)
    print("STR 0x%08x=%r" % (addr, data[o:data.find(b"\0", o)]))
try:
    from capstone import Cs, CS_ARCH_X86, CS_MODE_32
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    def disasm(start, end):
        o = va2off(start)
        for ins in md.disasm(data[o:o + end - start], start):
            print("ASM 0x%08x %-8s %s" % (ins.address, ins.mnemonic, ins.op_str))
    for a, b, label in ((0x6f3463b0, 0x6f34643b, "FUN_6f3463b0"),
                        (0x6f1cc76a, 0x6f1cc7cb, "FUN_6f1cc590-slot-scan"),
                        (0x6f1cc82d, 0x6f1cc88f, "FUN_6f1cc590-tail"),
                        (0x6f1cd480, 0x6f1cd4ad, "FUN_6f1cd480"),
                        (0x6f1c2940, 0x6f1c2984, "FUN_6f1c2940")):
        print("== %s ==" % label)
        disasm(a, b)
except ImportError:
    sys.exit("CAPSTONE-UNAVAILABLE (run with plain python, not python -I)")
