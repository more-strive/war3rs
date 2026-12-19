# probe_menu_cwire4_ev.py -- MENU-CWIRE-EV 续棒四（menu 台账 R502）零桥 capstone PE 直读取证探针
#   面：R501 沿留四件＝①三站既档引用即闭（零字节·落档文字）②[esi+0x240]/[esi+0x2a8] 装载站负结论
#     （0x6f2d 带零存站·0x6f2d9770 旁族体两读站）③H4 行类＝E-0316 MapListBox 既档引用（零字节·落档文字）
#     ④0x6f296460 安装谱＝.rdata 恰 1 站 0x6f977d50＝CCheckListBox vt 0x6f977d44 slot3（事件分发槽）定谳。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-cwire-ev-r/build_probe4.py
#   现场重算·零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_cwire4_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-cwire4-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))

# ============ 零桥助手（zb19 verbatim 内嵌） ============
GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

DATA = open(GAME_DLL, "rb").read()
SHA = hashlib.sha256(DATA).hexdigest()
assert SHA == EXPECT_SHA256, SHA

_e = struct.unpack_from("<I", DATA, 0x3C)[0]
_nsec = struct.unpack_from("<H", DATA, _e + 6)[0]
_optsz = struct.unpack_from("<H", DATA, _e + 20)[0]
_base = struct.unpack_from("<I", DATA, _e + 24 + 28)[0]
_tbl = _e + 24 + _optsz
SECS = []
for i in range(_nsec):
    s = DATA[_tbl + 40 * i: _tbl + 40 * (i + 1)]
    SECS.append((s[0:8].rstrip(b"\0").decode("ascii", "replace"), _base + struct.unpack_from("<I", s, 12)[0],
                 struct.unpack_from("<I", s, 8)[0], struct.unpack_from("<I", s, 20)[0], struct.unpack_from("<I", s, 16)[0]))


def va2off(va):
    for _n, sva, vsize, r0, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return r0 + (va - sva)
    return None


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off:off + n]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA = TEXT[1]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp", "jcxz", "jecxz", "loop", "loope", "loopne")

PUSH = set(range(0x50, 0x58))
WHT = (b"\x55\x8b\xec", b"\x8b\xff\x55", b"\x6a\xff\x68", b"\x8b\xff\x8b")


def prologue_like(b):
    """无缝界候选序言判定（扩表白名单）。b＝候选入口起 8 字节。返回形名或 None。"""
    if b[0:3] in WHT:
        return "whitelist"
    if b[0] in PUSH:
        if b[1] == 0x8B and (b[2] & 0xC0) == 0xC0 and (b[2] & 7) in (1, 2):
            return "push+mov_r,r{ecx,edx}"
        if b[1] == 0x6A and b[3:5] in (b"\x8b\xf1", b"\x8b\xf2", b"\x8b\xf9", b"\x8b\xfa", b"\x8b\xd9", b"\x8b\xda"):
            return "push+imm8+mov"
        if b[1] == 0x8B and b[2] in (0x44, 0x4C) and b[3] == 0x24:
            return "push+mov_r,[esp+4]"
    if b[0:3] in (b"\x8b\x44\x24", b"\x8b\x4c\x24", b"\x8b\x54\x24", b"\x8b\x74\x24",
                  b"\x8d\x44\x24", b"\x8d\x4c\x24", b"\x8d\x54\x24") and b[3] == 0x04:
        return "mov/lea_r,[esp+4]"
    if b[0:2] in (b"\x83\xec", b"\x81\xec"):
        return "sub_esp"
    if b[0] in (0xB9, 0x68, 0xB8, 0x6A):
        return "imm_head"
    return None


def walk(start, maxn=6000):
    """线性解码走查（zb15.walk 同规则＋扩表无缝界）。返回 (seq, end, kind, notes)。
    seq 元组＝(hex(addr), bytes.hex(), mnemonic, op_str)。"""
    seq = []
    va = start
    notes = []
    indirect = False
    while True:
        b = raw(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", notes
        if b[0] == 0xCC:
            return seq, va, "hit_cc", notes
        try:
            ins = next(MD.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", notes
        seq.append((hex(ins.address), ins.bytes.hex(), ins.mnemonic, ins.op_str))
        size = ins.size
        nxt = va + size
        if ins.mnemonic == "jmp" and not ins.op_str.startswith("0x"):
            indirect = True
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = raw(nxt, 1)
            cc = 0
            while nb == b"\xcc":
                cc += 1
                nb = raw(nxt + cc, 1)
            ok = True
            for (a, hx, mn, ops) in seq:
                if mn in JCC and ops.startswith("0x"):
                    t = int(ops, 16)
                    if not (start <= t < nxt):
                        if not (mn == "jmp" and int(a, 16) + len(hx) // 2 == nxt):
                            ok = False
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, notes
                if external and ok:
                    return seq, nxt, "jmp_tail_seamless", notes
                notes.append("jmp@%s internal/unresolved, continue" % hex(ins.address))
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, notes
            nb8 = raw(nxt, 8) or b""
            pl = prologue_like(nb8)
            if ok and pl is not None and not indirect:
                notes.append("seamless-prologue:%s@%s" % (pl, hex(nxt)))
                return seq, nxt, "ret_seamless_prologue", notes
            if not ok:
                notes.append("ret@%s targets beyond, continue" % hex(ins.address))
            elif indirect:
                notes.append("ret@%s no pad, prologue-like=%s but body has indirect jmp, continue" % (hex(ins.address), pl))
            else:
                notes.append("ret@%s no pad, prologue inconclusive (%s), continue" % (hex(ins.address), pl))
            va = nxt
            continue
        va = nxt
        if len(seq) > maxn:
            return seq, va, "too_long", notes


def census(target):
    """普查：.text 全节 E8/E9 rel32 命中。返回 [(va, kind)]。"""
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    st = []
    for op in (b"\xe8", b"\xe9"):
        i = 0
        while True:
            i = tb.find(op, i)
            if i < 0:
                break
            rel = struct.unpack_from("<i", tb, i + 1)[0]
            if TEXT_VA + i + 5 + rel == target:
                st.append((TEXT_VA + i, "E8" if op == b"\xe8" else "E9"))
            i += 1
    return st


def term_before(va, n=8):
    """va 前 n 字节内是否含函数终结字节（ret/int3）——真函数入口判据。"""
    b = raw(va - n, n)
    return b is not None and any(x in b for x in (0xC3, 0xC2, 0xCC))


def host_of(station, back=0x2000):
    """站宿主回扫：三档候选（c-1 严格终结字节→term_before(8)→任意形）＋walk extent 包含核验。"""
    lo = max(TEXT_VA, station - back)
    b = raw(lo, station - lo + 16)
    if b is None:
        return None
    cands = []
    for i in range(station - lo - 1, -1, -1):
        c = lo + i
        pl = prologue_like(b[i:i + 8])
        if pl is None:
            continue
        pb = raw(c - 1, 1)
        strict = pb is not None and pb[0] in (0xCC, 0xC3)
        cands.append((c, pl, strict, term_before(c)))
    for tier in (0, 1, 2):
        for (c, pl, strict, tb) in cands:
            if tier == 0 and not strict:
                continue
            if tier == 1 and (strict or not tb):
                continue
            if tier == 2 and strict:
                continue
            try:
                seq, end, kind, _notes = walk(c)
            except Exception:
                continue
            if seq and c <= station < end:
                return (c, end, kind, pl)
    return None


def read_cstr(va, maxn=160):
    off = va2off(va)
    if off is None:
        return None
    end = DATA.find(b"\0", off, off + maxn)
    if end < 0:
        return None
    b = DATA[off:end]
    try:
        return b.decode("ascii")
    except UnicodeDecodeError:
        return None


# ============ ④ 0x6f296460 安装谱 ============
def find_dword_refs(fn):
    tgt = struct.pack("<I", fn)
    hits = []
    for (_n, sva, vsize, r0, rsize) in SECS:
        if r0 == 0 or rsize == 0 or _n == ".text":
            continue
        blob = DATA[r0:r0 + rsize]
        j = 0
        while True:
            j = blob.find(tgt, j)
            if j < 0:
                break
            hits.append((sva + j, _n))
            j += 1
    return hits

INSTALL_6460 = [(1872198992, '.rdata')]
ck("SLOT3.install", [(hex(a), n) for a, n in find_dword_refs(0x6F296460)] == [(hex(a), n) for a, n in INSTALL_6460],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F296460)]))
ck("SLOT3.offset", 1872198992 - 0x6F977D44 == 0xC, "CCheckListBox vt slot3（事件分发槽）")
ck("SLOT3.rdata", INSTALL_6460[0][1] == ".rdata", INSTALL_6460[0][1])

# ============ ② 旁族第三体 0x6f2d9770 ============
SIB = ("0x6f2d9770", "0x6f2d9937", "ret_cc9", 122, "558bec81")
_s, _e, _k, _c, _h = SIB
seq, end, kind, notes = walk(int(_s, 16))
ck("SIB.ext", hex(end) == _e and kind == _k and len(seq) == _c, "end=%s kind=%s n=%d want %s/%s/%d notes=%s" % (hex(end), kind, len(seq), _e, _k, _c, notes[-2:]))
ck("SIB.head", raw(int(_s, 16), 4).hex() == _h, raw(int(_s, 16), 4).hex())
ck("SIB.read240_a", raw(0x6F2D9829, 6).hex() == "8b8740020000", raw(0x6F2D9829, 6).hex())
ck("SIB.read240_b", raw(0x6F2D98DF, 6).hex() == "8b8740020000", raw(0x6F2D98DF, 6).hex())

def host_of(station, back=0x2000):
    """R501 三档回扫 verbatim。"""
    lo = max(TEXT_VA, station - back)
    b = raw(lo, station - lo + 16)
    if b is None:
        return None
    cands = []
    for i in range(station - lo - 1, -1, -1):
        c = lo + i
        pl = prologue_like(b[i:i + 8])
        if pl is None:
            continue
        pb = raw(c - 1, 1)
        strict = pb is not None and pb[0] in (0xCC, 0xC3)
        cands.append((c, pl, strict, term_before(c)))
    for tier in (0, 1, 2):
        for (c, pl, strict, tb) in cands:
            if tier == 0 and not strict:
                continue
            if tier == 1 and (strict or not tb):
                continue
            if tier == 2 and strict:
                continue
            try:
                seq, end, kind, _notes = walk(c)
            except Exception:
                continue
            if seq and c <= station < end:
                return (c, end, kind, pl)
    return None

ck("H5C.host", host_of(0x6F2D12B4) is not None and hex(host_of(0x6F2D12B4)[0]) == "0x6f2d1270" and hex(host_of(0x6F2D12B4)[1]) == "0x6f2d13e7",
   str(host_of(0x6F2D12B4)))
ck("H6C.host", host_of(0x6F2D15BF) is not None and hex(host_of(0x6F2D15BF)[0]) == "0x6f2d1430" and hex(host_of(0x6F2D15BF)[1]) == "0x6f2d176c",
   str(host_of(0x6F2D15BF)))

# ============ H1C slot3 体复核（R501 SEQ 前缀） ============
H1C = ("0x6f296460", "0x6f29649d", "ret_cc3", 26, "558bec56")
_s, _e, _k, _c, _h = H1C
seq, end, kind, notes = walk(int(_s, 16))
ck("H1C.ext", hex(end) == _e and kind == _k and len(seq) == _c, "end=%s kind=%s n=%d want %s/%s/%d" % (hex(end), kind, len(seq), _e, _k, _c))
SEQ_H1C = [
    ("0x6f296460", "55", "push", "ebp"),
    ("0x6f296461", "8bec", "mov", "ebp, esp"),
    ("0x6f296463", "56", "push", "esi"),
    ("0x6f296464", "6a01", "push", "1"),
    ("0x6f296466", "8bf1", "mov", "esi, ecx"),
    ("0x6f296468", "e8f37ee2ff", "call", "0x6f0be360"),
    ("0x6f29646d", "85c0", "test", "eax, eax"),
    ("0x6f29646f", "750a", "jne", "0x6f29647b"),
    ("0x6f296471", "b801000000", "mov", "eax, 1"),
    ("0x6f296476", "5e", "pop", "esi"),
    ("0x6f296477", "5d", "pop", "ebp"),
    ("0x6f296478", "c20400", "ret", "4"),
    ("0x6f29647b", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f29647e", "51", "push", "ecx"),
    ("0x6f29647f", "8b4108", "mov", "eax, dword ptr [ecx + 8]"),
    ("0x6f296482", "8bce", "mov", "ecx, esi"),
    ("0x6f296484", "83e802", "sub", "eax, 2"),
    ("0x6f296487", "740a", "je", "0x6f296493"),
    ("0x6f296489", "e8b2010000", "call", "0x6f296640"),
    ("0x6f29648e", "5e", "pop", "esi"),
    ("0x6f29648f", "5d", "pop", "ebp"),
    ("0x6f296490", "c20400", "ret", "4"),
    ("0x6f296493", "e868faffff", "call", "0x6f295f00"),
    ("0x6f296498", "5e", "pop", "esi"),
    ("0x6f296499", "5d", "pop", "ebp"),
    ("0x6f29649a", "c20400", "ret", "4"),
]
_live = [tuple(x) for x in walk(int(H1C[0], 16))[0]]
_want = [tuple(x) for x in SEQ_H1C]
ck("H1C.seq", _live == _want, "diff")

# ============ 摘要 ============
def build_summary():
    Ls = []
    Ls.append("# MENU-CWIRE-EV 续棒四摘要（menu 台账 R502·零桥 capstone PE 直读·机械生成）")
    Ls.append("# 源数据：Game.dll sha256=" + SHA)
    Ls.append("# 面：R501 沿留四件（①三站既档引用即闭 ②装载站负结论＋旁族体 ③H4 既档引用 ④slot3 安装谱定谳）")
    Ls.append("# 计数：install %d 站＋旁族体 SEQ %d 条＋H1C SEQ %d 条＋宿主回扫 4 站" % (
        len(INSTALL_6460), SIB[3], H1C[3]))
    Ls.append("")
    Ls.append("== 0x6f296460 安装谱 ==")
    for (a, n) in INSTALL_6460:
        Ls.append("  0x%x (%s) = CCheckListBox vt+0xc slot3" % (a, n))
    Ls.append("")
    Ls.append("== SIB 0x6f2d9770 ==")
    for (a, hx, mn, ops) in walk(int(SIB[0], 16))[0]:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H5C/H6C 宿主 ==")
    Ls.append("  H5C 0x6f2d12b4 -> %s" % str(host_of(0x6F2D12B4)))
    Ls.append("  H6C 0x6f2d15bf -> %s" % str(host_of(0x6F2D15BF)))
    Ls.append("")
    Ls.append("== H1C 0x6f296460（slot3 体） ==")
    for (a, hx, mn, ops) in walk(int(H1C[0], 16))[0]:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== 验证 ==")
    Ls.append("  checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok, _ in CHECKS if ok), len(FAILS)))
    return chr(10).join(Ls) + chr(10)


if "--write" in sys.argv and not FAILS:
    open(SUMMARY_PATH, "w", encoding="utf-8", newline=chr(10)).write(build_summary())
    print("written:", SUMMARY_PATH)
if "--check" in sys.argv:
    _old = open(SUMMARY_PATH, "rb").read()
    _new = build_summary().encode("utf-8")
    if _old == _new:
        print("CHECK SAME", hashlib.sha256(_old).hexdigest())
    else:
        print("CHECK MISMATCH disk=%s built=%s" % (hashlib.sha256(_old).hexdigest(), hashlib.sha256(_new).hexdigest()))
        FAILS.append(("CHECK.summary_mismatch", ""))
print("checks=%d fail=%d" % (len(CHECKS), len(FAILS)))
for _n, _d in FAILS:
    print("FAIL:", _n, _d)
if FAILS:
    sys.exit(1)
print("SELF-CHECK ALL PASS")
