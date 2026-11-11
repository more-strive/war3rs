# probe_e0127_loadsrc.py v1 — E-0127 F-LOADSRC 装载序剩余三支定案探针
# 分支A med/low 质量档触发：FUN_6f020e20 尾偏好 id6(modeldetail)→FUN_6f021140(名字表 0x6fb59010/18)
#   → FUN_6f794870/FUN_6f7bc810 = Patch 注册表段写 Patches/Launcher/SrcData*3/DstData*3
# 分支B teen：归档闸 Ordinal_267("(teen)")→253/293 重开 t.mpq(0x12)/tx.mpq(0x13)；菜单侧 E-0114
#   「分级门控候选」FUN_6f2e5e00(2/3) 勘误=退出态机阶段位（非分级门）
# 分支C 版本门控失败面：FUN_6f029960 写旗标 0x6fbb80e0[2]→FUN_6f029930 归并→-1→FUN_6f0277c0(0x104)
#   → ui\startupstrings.txt 按 ecx 行显示（i<6 上限）→ FUN_6f14d670/6f14d980 MessageBoxA
# 输入：
#   零桥本地 = testdata Game.dll（PE 数据/串/调用点字节）、四 MPQ 哈希探测（算法转录 E-0006）、
#     注册表活面（winreg）、War3Patch.mpq ui\startupstrings.txt 抽取（zlib+UTF-8 BOM）
#   在库 raw 复用 = e127a/e127b（本窗两 job）、e114a（FUN_6f2ce350/6f2cf190）、
#     e113b（FUN_6f2e5e00/6f2e5df0）、p0-decompile（FUN_6f020e20/6f029960）
# 用法: python -I evidence/parsers/probe_e0127_loadsrc.py   （无参数；输出 evidence/summaries/e0127-loadsrc.txt）
import struct, sys, os, re, json, hashlib, zlib, winreg

MASK = 0xFFFFFFFF
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TD = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
RAW = os.path.join(ROOT, "evidence", "raw")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0127-loadsrc.txt")

L = []          # summary lines
FAILS = []      # assertion failures
NCHECK = 0

def ck(cond, label):
    global NCHECK
    NCHECK += 1
    if not cond:
        FAILS.append(label)
    L.append(("PASS " if cond else "FAIL ") + label)

def sec(t):
    L.append("")
    L.append("=" * 8 + " " + t + " " + "=" * 8)

def sha256(b):
    return hashlib.sha256(b).hexdigest()

# ---------------------------------------------------------------- PE helpers
gd = open(os.path.join(TD, "Game.dll"), "rb").read()
BASE = 0x6F000000
_pe = struct.unpack_from("<I", gd, 0x3C)[0]
_nsec = struct.unpack_from("<H", gd, _pe + 6)[0]
_optsz = struct.unpack_from("<H", gd, _pe + 20)[0]
SECS = []
_o = _pe + 24 + _optsz
for _i in range(_nsec):
    _nm = gd[_o:_o + 8].rstrip(b"\0").decode()
    _vs, _va, _rs, _ro = struct.unpack_from("<IIII", gd, _o + 8)
    SECS.append((_nm, _va, _vs, _ro, _rs))
    _o += 40

def va2off(va):
    rva = va - BASE
    for nm, v, vs, ro, rs in SECS:
        if v <= rva < v + max(vs, rs):
            return ro + (rva - v)
    return None

def rd(va, n):
    o = va2off(va)
    return gd[o:o + n] if o is not None else b""

def cstr_at(va):
    o = va2off(va)
    if o is None:
        return None
    return gd[o:gd.index(b"\0", o)].decode("latin1")

def u32(va):
    return struct.unpack_from("<I", gd, va2off(va))[0]

def find_e8(s_rva, e_rva, t_rva):
    s, e, t = BASE + s_rva, BASE + e_rva, BASE + t_rva
    o0 = va2off(s)
    out = []
    for i in range(e - s - 5):
        if gd[o0 + i] == 0xE8:
            rel = struct.unpack_from("<i", gd, o0 + i + 1)[0]
            if s + i + 5 + rel == t:
                out.append(s + i)
    return out

# ---------------------------------------------------------------- MPQ probe (E-0006 algorithm transcription)
class Crypt:
    def __init__(self):
        self.table = [0] * 0x500
        v = 0x100001
        for i in range(0x100):
            v = (v * 125 + 3) % 0x2AAAAB
            v2 = (v * 125 + 3) % 0x2AAAAB
            self.table[i + 0x000] = ((v << 16) | (v2 & 0xFFFF)) & MASK
            v3 = (v2 * 125 + 3) % 0x2AAAAB
            v4 = (v3 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x100] = ((v3 << 16) | (v4 & 0xFFFF)) & MASK
            v5 = (v4 * 125 + 3) % 0x2AAAAB
            v6 = (v5 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x200] = ((v5 << 16) | (v6 & 0xFFFF)) & MASK
            v7 = (v6 * 125 + 3) % 0x2AAAAB
            v8 = (v7 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x300] = ((v7 << 16) | (v8 & 0xFFFF)) & MASK
            v9 = (v8 * 125 + 3) % 0x2AAAAB
            v10 = (v9 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x400] = ((v9 << 16) | (v10 & 0xFFFF)) & MASK
            v = v10

    def hash_string(self, s, typ):
        s1, s2 = 0x7FED7FED, 0xEEEEEEEE
        for ch in s:
            if ch == 0:
                break
            c = ch
            if ord("a") <= c <= ord("z"):
                c -= 0x20
            s1 = ((s1 + s2) ^ self.table[typ * 0x100 + c]) & MASK
            s2 = (c + s1 + s2 * 33 + 3) & MASK
        return s1

    def decrypt(self, data, key):
        ch = 0xEEEEEEEE
        for i in range(len(data) >> 2):
            ch = (ch + self.table[0x400 + (key & 0xFF)]) & MASK
            d = struct.unpack_from("<I", data, i * 4)[0]
            d = (d ^ ((ch + key) & MASK)) & MASK
            struct.pack_into("<I", data, i * 4, d)
            ch = (ch * 33 + 3 + d) & MASK
            key = ((key >> 11) | (((~key & MASK) << 21) + 0x11111111) & MASK) & MASK
        return data

class Mpq:
    def __init__(self, path):
        self.blob = open(path, "rb").read()
        magic, hs, asz, ver, shift, hpos, bpos, hn, bc = struct.unpack_from(
            "<4sIIHHIIII", self.blob, 0)
        assert magic == b"MPQ\x1a"
        self.asz, self.hn, self.bc = asz, hn, bc
        c = Crypt()
        hb = bytearray(self.blob[hpos:hpos + hn * 16])
        c.decrypt(hb, c.hash_string(b"(hash table)", 3))
        bb = bytearray(self.blob[bpos:bpos + bc * 16])
        c.decrypt(bb, c.hash_string(b"(block table)", 3))
        self.c, self.hb, self.bb = c, hb, bb

    def find(self, name):
        nb = name.encode("ascii")
        n1 = self.c.hash_string(nb, 1)
        n2 = self.c.hash_string(nb, 2)
        idx = self.c.hash_string(nb, 0) & (self.hn - 1)
        start = idx
        while True:
            e1, e2, lp, bi = struct.unpack_from("<4I", self.hb, idx * 16)
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                off, sz4, sz8, fl = struct.unpack_from("<4I", self.bb, bi * 16)
                return dict(slot=idx, block=bi, off=off, sz4=sz4, sz8=sz8,
                            flags=fl, locale=lp)
            idx = (idx + 1) & (self.hn - 1)
            if idx == start:
                return None

    def raw(self, blk, n):
        return self.blob[blk["off"]:blk["off"] + n]

    def extract_zlib_single(self, blk):
        # flags 0x200 family, single sector: sector table [t0,t1), zlib flag byte + stream
        t0, t1 = struct.unpack_from("<II", self.blob, blk["off"])
        sec = self.blob[blk["off"] + t0: blk["off"] + t1]
        assert sec[0] == 0x02
        return zlib.decompress(sec[1:])

ARCHIVES = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]

def rj(fname):
    doc = json.load(open(os.path.join(RAW, fname), encoding="utf-8"))
    got = {}
    for r in doc["results"]:
        if r["call"]["tool"] != "batch_decompile":
            continue
        inner = json.loads(r["result"]["content"][0]["text"])
        nr = inner.get("normalized_result", inner)
        if not isinstance(nr, dict):
            continue
        for it in nr.get("items", []):
            p = it.get("procedure", {}) or {}
            nm = p.get("name") or ""
            if nm.startswith("FUN_") and it.get("status") == "ok" and it.get("pseudocode"):
                got.setdefault(nm, it["pseudocode"].replace("\r\n", "\n").strip())
    return got

# ================================================================ A. identity
sec("A. corpus identity")
ck(sha256(gd).startswith("e04d1716"), "Game.dll sha256 prefix e04d1716 (got %s)" % sha256(gd)[:8])
mpqs = {}
for a in ARCHIVES:
    b = open(os.path.join(TD, a), "rb").read()
    mpqs[a] = Mpq(os.path.join(TD, a))
    L.append("sha256 %-16s %s  size=%d" % (a, sha256(b), len(b)))
ck(len(mpqs) == 4, "four archives loaded")

# ================================================================ B. Game.dll data surface
sec("B. Game.dll data surface (VA -> file offset per section)")
tbl = [cstr_at(u32(0x6FB59000 + i * 4)) if u32(0x6FB59000 + i * 4) else None
       for i in range(12)]
expect_tbl = ["War3.mpq", "War3X.mpq", None, "War3XLocal.mpq", "War3_low.mpq",
              "War3X_low.mpq", "War3_med.mpq", "War3X_med.mpq", None, None,
              "t.mpq", "tx.mpq"]
for i, (g, e) in enumerate(zip(tbl, expect_tbl)):
    ck(g == e, "name table [%d] @0x%08x = %r" % (i, 0x6FB59000 + i * 4, e))
ck(u32(0x6FB592C8) == 1 and u32(0x6FB592CC) == 2, "version thresholds 0x6fb592c8=[1,2]")
ck(cstr_at(u32(0x6FB592D0)) == "War3.mpq" and cstr_at(u32(0x6FB592D4)) == "War3X.mpq",
   "version gate names 0x6fb592d0=[War3.mpq,War3X.mpq]")
ev = struct.unpack_from("<6I", gd, va2off(0x6FB592D8))
ck(list(ev) == [0xE, 0xF, 0x10, 0x12, 0x13, 0x0],
   "expected version ids 0x6fb592d8=[0xe,0xf,0x10 / 0x12,0x13,0x0] (got %s)" % ([hex(x) for x in ev],))
ck(u32(0x6FB592F0) == 0xFFFFFFFF and u32(0x6FB592F4) == 0xFFFFFFFF,
   "0x6fb592f0/0x6fb592f4 init = 0xffffffff (unknown)")
ck(struct.unpack_from("<2I", gd, va2off(0x6FBB80E0)) == (0, 0),
   "version flags 0x6fbb80e0[2] file init = 0,0")
ck(struct.unpack_from("<2I", gd, va2off(0x6FBB7FFC)) == (0, 0xFFFFFFFF),
   "quality slots file init: 0x6fbb7ffc=0 (empty), 0x6fbb8000=0xffffffff (invalid-handle sentinel)")
ck(u32(0x6FBB8004) == 0xFFFFF, "quality state 0x6fbb8004 file init = 0xfffff")
ck(cstr_at(0x6F951DEC) == "\n\r", "line delimiter @0x6f951dec = '\\n\\r'")
ck(cstr_at(0x6F952D1C) == "%s%s", "DstData fmt @0x6f952d1c = '%%s%%s'")
ck(cstr_at(0x6F951C24) == ".w3g", "replay ext @0x6f951c24 = '.w3g'")
ck(cstr_at(0x6F950BB4) == "(teen)", "teen probe name @0x6f950bb4 = '(teen)'")
for va, nm in [(0x6F950B10, "War3_low.mpq"), (0x6F950B20, "War3X_low.mpq"),
               (0x6F950B30, "War3_med.mpq"), (0x6F950B40, "War3X_med.mpq"),
               (0x6F950B50, "t.mpq"), (0x6F950B58, "tx.mpq")]:
    ck(cstr_at(va) == nm, "string @0x%08x = %r" % (va, nm))
ck(cstr_at(0x6F9856FC) == "War3Patch_low.mpq" and cstr_at(0x6F985710) == "War3Patch_med.mpq",
   "War3Patch_{low,med}.mpq literals @0x6f9856fc/0x6f985710 (FUN_6f794870 family)")

# ================================================================ C. string scans
sec("C. Game.dll whole-file string scans")
def count(pat):
    return len(re.findall(pat, gd, re.IGNORECASE if pat.islower() and pat.isalpha() else 0))
ck(gd.count(b"(teen)") == 1, "literal '(teen)' whole-file count == 1")
ck(gd.count(b"ESRB") == 0, "literal 'ESRB' whole-file count == 0 (no rating strings)")
ck(gd.count(b"gamequality") == 0, "literal 'gamequality' whole-file count == 0")
for k in [b"modeldetail", b"animquality", b"texquality", b"miplevel"]:
    ck(gd.count(k) >= 1, "quality pref name %r present" % k.decode())
ck(gd.count(b"_med.mpq") == 3 and gd.count(b"_low.mpq") == 3,
   "_med.mpq/_low.mpq literal counts == 3/3 (table + Patch pair)")

# ================================================================ D. call-site bytes
sec("D. call-site bytes (zero bridge)")
sites = find_e8(0x20E20, 0x20FA0, 0x21140)
ck(len(sites) == 1 and sites[0] == BASE + 0x20F42,
   "FUN_6f020e20 -> FUN_6f021140 single call site @0x6f020f42")
if sites:
    o = va2off(sites[0])
    ck(gd[o - 3:o] == bytes([0x8B, 0x4D, 0xF4]),
       "mov ecx,[ebp-0xc] immediately before call 0x21140 (bytes 8b 4d f4)")
sites2 = find_e8(0x2CE350, 0x2CE560, 0x794870)
ck(len(sites2) == 1 and sites2[0] == BASE + 0x2CE45D,
   "FUN_6f2ce350 -> FUN_6f794870 single call site @0x6f2ce45d")
if sites2:
    o = va2off(sites2[0])
    ck(gd[o - 8:o] == bytes([0x8D, 0x97, 0x00, 0x06, 0x00, 0x00, 0x8B, 0xC8]),
       "lea edx,[edi+0x600]; mov ecx,eax before call 0x794870")
g1 = find_e8(0x29470, 0x29500, 0x29960)
g2 = find_e8(0x29470, 0x29500, 0x29930)
ck(len(g1) == 1 and g1[0] == BASE + 0x29475, "gate 0x29470 calls FUN_6f029960 first @0x6f029475")
ck(len(g2) == 1 and g2[0] == BASE + 0x2947A, "gate 0x29470 calls FUN_6f029930 next @0x6f02947a")
ck(g1 and g2 and g2[0] == g1[0] + 5, "call order 0x6f029960 -> 0x6f029930 back-to-back")

# ================================================================ E. MPQ probes
sec("E. MPQ hash-table probes (E-0006 algorithm)")
teen_res = {}
for a in ARCHIVES:
    r = mpqs[a].find("(teen)")
    teen_res[a] = r
    ck(r is None, "(teen) miss in %s" % a)
tx_res = {}
for a in ARCHIVES:
    r = mpqs[a].find("tx.mpq")
    tx_res[a] = r
    ck(r is None, "tx.mpq miss in %s" % a)
t_w3 = mpqs["war3.mpq"].find("t.mpq")
ck(t_w3 is not None and t_w3["block"] == 6527 and t_w3["off"] == 0x1025FD97
   and t_w3["sz4"] == 203516 and t_w3["flags"] == 0x80000000,
   "t.mpq hit in war3.mpq block#6527 off=0x1025fd97 sz4=203516 flags=0x80000000")
ck(mpqs["war3.mpq"].raw(t_w3, 4) == b"MPQ\x1a",
   "t.mpq payload in war3.mpq starts MPQ\\x1a (nested MPQ)")
t_wx = mpqs["War3x.mpq"].find("t.mpq")
ck(t_wx is not None and t_wx["block"] == 3806 and t_wx["off"] == 0x0CC34F6F
   and t_wx["sz4"] == 991637 and t_wx["flags"] == 0x80000000,
   "t.mpq hit in War3x.mpq block#3806 off=0xcc34f6f sz4=991637 flags=0x80000000")
ck(mpqs["War3x.mpq"].raw(t_wx, 4) == b"MPQ\x1a",
   "t.mpq payload in War3x.mpq starts MPQ\\x1a (nested MPQ)")
ck(mpqs["War3xLocal.mpq"].find("t.mpq") is None, "t.mpq miss in War3xLocal.mpq")
ck(mpqs["War3Patch.mpq"].find("t.mpq") is None, "t.mpq miss in War3Patch.mpq")

ss_w3 = mpqs["war3.mpq"].find("ui\\startupstrings.txt")
ck(ss_w3 is not None and ss_w3["off"] == 0x13485873 and ss_w3["sz4"] == 243
   and ss_w3["sz8"] == 296 and ss_w3["flags"] == 0x80030200,
   "ui\\startupstrings.txt in war3.mpq off=0x13485873 243->296 flags=0x80030200 (0x10000 sector-key family: NOT extractable here)")
ss_p = mpqs["War3Patch.mpq"].find("ui\\startupstrings.txt")
ck(ss_p is not None and ss_p["off"] == 0x28E6067 and ss_p["sz4"] == 321
   and ss_p["sz8"] == 577 and ss_p["flags"] == 0x80000200,
   "ui\\startupstrings.txt in War3Patch.mpq off=0x28e6067 321->577 flags=0x80000200")
out = mpqs["War3Patch.mpq"].extract_zlib_single(ss_p)
ck(len(out) == 577 and out[:3] == b"\xef\xbb\xbf",
   "startupstrings(War3Patch) zlib 577B with UTF-8 BOM")
lines = out.decode("utf-8-sig").splitlines()
ck(len(lines) == 6, "startupstrings(War3Patch) has exactly 6 lines (got %d)" % len(lines))
for i in range(6):
    L.append("  line%d: %s" % (i, lines[i]))
ck(lines[0].startswith("\u9b54\u517d\u4e89\u9738III\u5df2\u7ecf\u5728\u8fd0\u884c\u4e86"),
   "line0 = already-running text (exit code 0 anchor)")
ck(lines[3].startswith("\u9b54\u517d\u4e89\u9738III\u4e0d\u80fd\u6253\u5f00War3.mpq"),
   "line3 = cannot-open-War3.mpq text (archive gate exit code 3 anchor)")
ck(lines[5].startswith("\u6b64\u7248\u672c\u4e4b\u9b54\u517d\u4e89\u9738III\u9700\u8981\u7279\u5b9a\u8bed\u8a00\u7248\u672c"),
   "line5 = specific-Windows-language text (UI language gate exit code 5 anchor)")

# ================================================================ F. registry live surface
sec("F. registry live surface (HKCU\\Software\\Blizzard Entertainment\\Warcraft III)")
RK = r"Software\Blizzard Entertainment\Warcraft III"
want = ["Video", "Sound", "Gameplay", "String", "Misc", "Map"]
found_keys = []
valcounts = {}
try:
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RK) as k:
        i = 0
        while True:
            try:
                found_keys.append(winreg.EnumKey(k, i))
                i += 1
            except OSError:
                break
        for w in want:
            try:
                with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RK + "\\" + w) as sk:
                    n, _, _ = winreg.QueryInfoKey(sk)
                    valcounts[w] = n
            except OSError:
                valcounts[w] = None
except OSError:
    pass
for w in want:
    ck(w in found_keys, "subkey %s exists" % w)
    L.append("  values in %s: %s" % (w, valcounts.get(w)))
ck(all(v == 0 for v in valcounts.values()),
   "all six subkeys carry zero values on this machine (pref defaults active: modeldetail -> atol('0') = 0)")

# ================================================================ G. pseudocode excerpts (pinned raws)
sec("G. pseudocode excerpts (verbatim from pinned evidence/raw files)")
RAWS = {
    "out-20261110020848-p0-decompile-0v8q.json": ["FUN_6f020e20", "FUN_6f029960"],
    "out-20261111095454-e127a-loadsrc-nf77.json": ["FUN_6f794870", "FUN_6f021140",
        "FUN_6f029ba0", "FUN_6f029930", "FUN_6f0277c0", "FUN_6f029090", "FUN_6f0291f0"],
    "out-20261111100046-e127b-loadsrc2-5x7m.json": ["FUN_6f7bc810", "FUN_6f313340",
        "FUN_6f0545c0", "FUN_6f048b40", "FUN_6f14d670", "FUN_6f14d980", "FUN_6f027480"],
    "out-20261111081257-e114a-menu-handlers-kgxj.json": ["FUN_6f2ce350", "FUN_6f2cf190"],
    "out-20261111082211-e113b-menuinner-33em.json": ["FUN_6f2e5e00", "FUN_6f2e5df0"],
}
for fname, names in RAWS.items():
    bodies = rj(fname)
    for n in names:
        ck(n in bodies, "body %s recoverable from %s" % (n, fname))
    for n in names:
        L.append("")
        L.append("----- %s (%s) -----" % (n, fname))
        L.append(bodies.get(n, "<MISSING>"))

# ================================================================ tail
sec("H. verdict")
L.append("assertions: %d, failures: %d" % (NCHECK, len(FAILS)))
for f in FAILS:
    L.append("FAILED: " + f)
L.append("exit=%d" % (0 if not FAILS else 1))

text = "\n".join(L) + "\n"
os.makedirs(os.path.dirname(OUT), exist_ok=True)
open(OUT, "w", encoding="utf-8", newline="\n").write(text)
print("wrote %s (%d bytes, %d chars)" % (os.path.relpath(OUT, ROOT).replace("\\", "/"),
      len(text.encode("utf-8")), len(text)))
print("assertions=%d failures=%d" % (NCHECK, len(FAILS)))
sys.exit(0 if not FAILS else 1)
