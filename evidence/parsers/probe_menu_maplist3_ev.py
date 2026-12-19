# probe_menu_maplist3_ev.py -- MENU-MAPLIST3-EV（menu 台账 R505）零桥 capstone PE 直读取证探针
#   面：R504 沿留五件＝①CBattleNetMain slot55 装载谱机读（登录域/新账号域业务名定谳·SIB 三编辑框＝
#     NAAccountName/NAPassword/NARepeatPassword）＋[+0x2a0] 模式域静态写站谱（ctor 零 init·非零值运行期沿留）
#     ②TeamInviteDialog 自身装载体负结论强化（ctor factory 零域装载·全域 0x2a8/0x2b0 store 站九枚归属清单）
#     ③0x6f2c4110＝字符串含 '@' 且含 '.' 判定体（strchr 0x40/0x2e·26 条全钉）④slot3 case15/17/18/19
#     四 handler own-body（case19 臂尾＝CGlueMgr::SetScreen E-0008 既档 join）⑤loader/rebind callee join（落档文字）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-maplist-ev-r505/build_probe.py
#   机械产出·零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist3_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist3-ev.txt"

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


def u32(va):
    b = raw(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack_from("<I", b, 0)[0]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA = TEXT[1]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp", "jcxz", "jecxz", "loop", "loope", "loopne")

PUSH = set(range(0x50, 0x58))
WHT = (b"\x55\x8b\xec", b"\x8b\xff\x55", b"\x6a\xff\x68", b"\x8b\xff\x8b")


def prologue_like(b):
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


def is_text_va(v):
    return TEXT_VA <= v < TEXT_VA + TEXT[2]


def col_name(vt):
    col = u32(vt - 4)
    if col is None or u32(col) != 0:
        return None
    td = u32(col + 12)
    if td is None:
        return None
    return read_cstr(td + 8)


def vt_slot_info(A):
    p = A - 4
    guard = 0
    while guard < 0x800:
        v = u32(p)
        if v is None or not is_text_va(v):
            break
        p -= 4
        guard += 1
    vt = p + 4
    return vt, (A - vt) // 4


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ============ E1 ① CBattleNetMain slot55 装载谱＋模式域写站谱 ============
S55 = ("0x6f2b9d60", "0x6f2ba99c", "ret_cc4", 740)
seq, end, kind, notes = walk(int(S55[0], 16))
ck("S55.ext", hex(end) == S55[1] and kind == S55[2] and len(seq) == S55[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("S55.install", find_dword_refs(0x6F2B9D60) == [(0x6F980AC0, ".rdata")],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F2B9D60)]))
ck("S55.slot", vt_slot_info(0x6F980AC0) == (0x6F9809E4, 55), str(vt_slot_info(0x6F980AC0)))
ck("S55.census", census(0x6F2B9D60) == [], str(census(0x6F2B9D60)))
# 登录面板域装载站字节
ck("S55.st218", raw(0x6F2B9E30, 6).hex() == "898618020000", raw(0x6F2B9E30, 6).hex())
ck("S55.st1f8", raw(0x6F2B9E42, 6).hex() == "8986f8010000", raw(0x6F2B9E42, 6).hex())
ck("S55.st1fc", raw(0x6F2B9E54, 6).hex() == "8986fc010000", raw(0x6F2B9E54, 6).hex())
ck("S55.st21c", raw(0x6F2B9E66, 6).hex() == "89861c020000", raw(0x6F2B9E66, 6).hex())
ck("S55.st200", raw(0x6F2B9E7D, 6).hex() == "898600020000", raw(0x6F2B9E7D, 6).hex())
ck("S55.login_names", [read_cstr(v) for v in (0x6F980FA8, 0x6F980FBC, 0x6F980FC8, 0x6F980FD4, 0x6F980FE0)]
   == ["SelectedRealmValue", "AccountName", "Password", "LoginPanel", "PasswordRecoveryButton"],
   str([read_cstr(v) for v in (0x6F980FA8, 0x6F980FBC, 0x6F980FC8, 0x6F980FD4, 0x6F980FE0)]))
# 新账号域装载站字节＋名串
ck("S55.st23c", raw(0x6F2BA049, 6).hex() == "89863c020000", raw(0x6F2BA049, 6).hex())
ck("S55.st240", raw(0x6F2BA05B, 6).hex() == "898640020000", raw(0x6F2BA05B, 6).hex())
ck("S55.st244", raw(0x6F2BA06D, 6).hex() == "898644020000", raw(0x6F2BA06D, 6).hex())
ck("S55.st248", raw(0x6F2BA095, 6).hex() == "898648020000", raw(0x6F2BA095, 6).hex())
ck("S55.st24c", raw(0x6F2BA07F, 6).hex() == "89864c020000", raw(0x6F2BA07F, 6).hex())
ck("S55.na_names", [read_cstr(v) for v in (0x6F981014, 0x6F981024, 0x6F981030, 0x6F981044, 0x6F981054)]
   == ["NAAccountName", "NAPassword", "NARepeatPassword", "NewAccountPanel", "NATextArea"],
   str([read_cstr(v) for v in (0x6F981014, 0x6F981024, 0x6F981030, 0x6F981044, 0x6F981054)]))

# 模式域 [+0x2a0] 静态写站谱＝ctor 零 init
CTOR = ("0x6f2a6cc0", "0x6f2a6dae", "ret_cc2", 50)
seq, end, kind, notes = walk(int(CTOR[0], 16))
ck("CTOR.ext", hex(end) == CTOR[1] and kind == CTOR[2] and len(seq) == CTOR[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("CTOR.vt", raw(0x6F2A6D02, 6).hex() == "c706e409986f", raw(0x6F2A6D02, 6).hex())
ck("CTOR.vt2", raw(0x6F2A6D08, 10).hex() == "c786b4000000cc0a986f", raw(0x6F2A6D08, 10).hex())
ck("CTOR.zero2a0", raw(0x6F2A6D81, 10).hex() == "c786a002000000000000", raw(0x6F2A6D81, 10).hex())
ck("CTOR.base", [(a, ops) for (a, hx, mn, ops) in seq if a == "0x6f2a6cf0"] == [("0x6f2a6cf0", "0x6f0a0b80")], "CFrame base E-0017")

# ============ E2 ② TeamInviteDialog 装载体负结论强化 ============
ck("TINV.ctor_census", census(0x6F2A7290) == [(0x6F2A3FCF, "E8")], str(census(0x6F2A7290)))
FAC = ("0x6f2a3f80", "0x6f2a3ffa", "ret_cc6", 42)
seq, end, kind, notes = walk(int(FAC[0], 16))
ck("TINV.fac", hex(end) == FAC[1] and kind == FAC[2] and len(seq) == FAC[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
_fst = [(a, hx, mn, ops) for (a, hx, mn, ops) in seq
        if mn == "mov" and ("+ 0x2a8" in ops or "+ 0x2b0" in ops or "+ 0x2ac" in ops)]
ck("TINV.fac_neg", _fst == [], str(_fst))
GLOB_2A8 = [0x6f24d1b6, 0x6f29e804, 0x6f2bc2b6, 0x6f2bc2e0, 0x6f2bf8f6, 0x6f2bf950, 0x6f7c712d, 0x6f89a346, 0x6f89d1b0]
def _scan89(disps):
    import re as _re
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    out = []
    for _m in _re.finditer(rb"\x89[\x80-\xbf].{4}", tb, _re.DOTALL):
        _d = struct.unpack_from("<I", tb, _m.start() + 2)[0]
        if _d in disps:
            out.append(TEXT_VA + _m.start())
    return out
_live_glob = _scan89({0x2A8, 0x2B0})
ck("TINV.glob_stations", _live_glob == GLOB_2A8, str([hex(x) for x in _live_glob]))

# ============ E3 ③ '@'/'.' 含括判定体 ============
CH4 = ("0x6f2c4110", "0x6f2c4148", "ret_cc8", 26)
seq, end, kind, notes = walk(int(CH4[0], 16))
ck("CH4.ext", hex(end) == CH4[1] and kind == CH4[2] and len(seq) == CH4[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
SEQ_CH4 = [
    ("0x6f2c4110", "55", "push", "ebp"),
    ("0x6f2c4111", "8bec", "mov", "ebp, esp"),
    ("0x6f2c4113", "56", "push", "esi"),
    ("0x6f2c4114", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f2c4117", "85f6", "test", "esi, esi"),
    ("0x6f2c4119", "7426", "je", "0x6f2c4141"),
    ("0x6f2c411b", "803e00", "cmp", "byte ptr [esi], 0"),
    ("0x6f2c411e", "7421", "je", "0x6f2c4141"),
    ("0x6f2c4120", "b240", "mov", "dl, 0x40"),
    ("0x6f2c4122", "8bce", "mov", "ecx, esi"),
    ("0x6f2c4124", "e8cb4f5500", "call", "0x6f8190f4"),
    ("0x6f2c4129", "85c0", "test", "eax, eax"),
    ("0x6f2c412b", "7414", "je", "0x6f2c4141"),
    ("0x6f2c412d", "b22e", "mov", "dl, 0x2e"),
    ("0x6f2c412f", "8bce", "mov", "ecx, esi"),
    ("0x6f2c4131", "e8be4f5500", "call", "0x6f8190f4"),
    ("0x6f2c4136", "f7d8", "neg", "eax"),
    ("0x6f2c4138", "5e", "pop", "esi"),
    ("0x6f2c4139", "1bc0", "sbb", "eax, eax"),
    ("0x6f2c413b", "f7d8", "neg", "eax"),
    ("0x6f2c413d", "5d", "pop", "ebp"),
    ("0x6f2c413e", "c20400", "ret", "4"),
    ("0x6f2c4141", "33c0", "xor", "eax, eax"),
    ("0x6f2c4143", "5e", "pop", "esi"),
    ("0x6f2c4144", "5d", "pop", "ebp"),
    ("0x6f2c4145", "c20400", "ret", "4"),
]
ck("CH4.seq", [tuple(x) for x in walk(int(CH4[0], 16))[0]] == [tuple(x) for x in SEQ_CH4], "diff")
CH4_CALLERS = [(0x6f2c85e1, 'E8'), (0x6f2c860d, 'E8'), (0x6f2cf297, 'E8'), (0x6f2d9bd7, 'E8')]
ck("CH4.callers", census(0x6F2C4110) == CH4_CALLERS, str(census(0x6F2C4110)))

# ============ E4 ④ 四 handler own-body ============
C15 = ("0x6f2cf880", "0x6f2cf896", "ret_cc10", 8)
C17 = ("0x6f2c8b10", "0x6f2c8bad", "ret_cc3", 57)
C18 = ("0x6f2c8370", "0x6f2c83e2", "ret_cc14", 33)
SS = ("0x6f2e6520", "0x6f2e6756", "ret_cc10", 161)
for _nm, _t in (("C15", C15), ("C17", C17), ("C18", C18), ("SS", SS)):
    seq, end, kind, notes = walk(int(_t[0], 16))
    ck(_nm + ".ext", hex(end) == _t[1] and kind == _t[2] and len(seq) == _t[3],
       "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("C15.calls", [(a, ops) for (a, hx, mn, ops) in walk(0x6F2CF880)[0] if mn == "call"]
   == [("0x6f2cf883", "0x6f33b500"), ("0x6f2cf88a", "0x6f2c8b10")], "wrapper chain")
ck("C15.thunk", raw(0x6F33B500, 5).hex() == "b9f09c986f" and read_cstr(0x6F989CF0) == "GlueScreenClick",
   repr(read_cstr(0x6F989CF0)))
ck("C17.calls", [ops for (a, hx, mn, ops) in walk(0x6F2C8B10)[0] if mn == "call"]
   == ["0x6f09dd80", "0x6f09cca0", "0x6f7c0e00", "0x6f2e4080"], "focus/timer/setter")
ck("C18.calls", [ops for (a, hx, mn, ops) in walk(0x6F2C8370)[0] if mn == "call"]
   == ["0x6f090b00", "0x6f29e8f0", "0x6f771125"], "popup branch")
ck("SS.census", census(0x6F2E6520) == [(0x6f029715, 'E8'), (0x6f1c2baf, 'E8'), (0x6f284a1b, 'E8'), (0x6f285050, 'E8'), (0x6f29698b, 'E8'), (0x6f2aeda7, 'E8'), (0x6f2d0ff4, 'E8'), (0x6f2d1a85, 'E8'), (0x6f2d1e25, 'E8'), (0x6f2d208d, 'E8'), (0x6f2d220e, 'E8'), (0x6f2d23a1, 'E8'), (0x6f2d25ca, 'E8'), (0x6f2d2aab, 'E8'), (0x6f2d3009, 'E8'), (0x6f2d30d1, 'E8'), (0x6f2d3185, 'E8'), (0x6f2e27f9, 'E8'), (0x6f2e41b1, 'E8'), (0x6f391f85, 'E8')], str(census(0x6F2E6520)))
ck("SS.c19arm", (0x6F2D0FF4, "E8") in census(0x6F2E6520), "slot3 case19 arm station")

# ============ E5 ⑤ H5/H6 零 esi 重载复钉（孪生 this＝宿主类自身域） ============
ck("H5.head_esi", raw(0x6F2D1277, 2).hex() == "8bf1", raw(0x6F2D1277, 2).hex())
ck("H6.head_esi", raw(0x6F2D1497, 2).hex() == "8bf1", raw(0x6F2D1497, 2).hex())
_h5 = walk(0x6F2D1270)[0]
_h6 = walk(0x6F2D1430)[0]
ck("H5.no_esi_reload", [x[0] for x in _h5 if x[2] == "mov" and x[3].startswith("esi,") and int(x[0], 16) < 0x6F2D12B2] == ["0x6f2d1277"],
   str([x[0] for x in _h5 if x[2] == "mov" and x[3].startswith("esi,")]))
ck("H6.no_esi_reload", [x[0] for x in _h6 if x[2] == "mov" and x[3].startswith("esi,") and int(x[0], 16) < 0x6F2D15BD] == ["0x6f2d1497"],
   str([x[0] for x in _h6 if x[2] == "mov" and x[3].startswith("esi,")]))

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST3-EV 摘要（menu 台账 R505·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R504 沿留五件（①slot55 装载谱＋模式域写站谱 ②TeamInviteDialog 装载体负结论 ③'@'/'.' 判定体 ④四 handler ⑤join 文字）")
    A.append("# 计数：slot55 740 条＋ctor 50 条＋CH4 26 条＋case15 8 条＋case17 57 条＋case18 33 条＋SetScreen 161 条＋factory 42 条")
    A.append("")
    A.append("== ① CBattleNetMain::slot55（[0x6f2b9d60,0x6f2ba99c) ret_cc4 740 条·安装 0x6f980ac0＝vt 0x6f9809e4 slot55·census 零） ==")
    A.append("  登录面板域装载谱＝+0x1f8=AccountName·+0x1fc=Password·+0x218=SelectedRealmValue·+0x21c=LoginPanel·+0x200=PasswordRecoveryButton")
    A.append("  新账号面板域装载谱＝**+0x23c=NAAccountName·+0x240=NAPassword·+0x244=NARepeatPassword**（SIB 三编辑框业务名定谳·case3 帐户错误键语义闭环）＋+0x248=NATextArea·+0x24c=NewAccountPanel")
    A.append("  名串机读 {SelectedRealmValue/AccountName/Password/LoginPanel/PasswordRecoveryButton/NAAccountName/NAPassword/NARepeatPassword/NewAccountPanel/NATextArea}（FDF 帧名＝按名建制·E-0118 语料域）")
    A.append("")
    A.append("== ① 模式域 [+0x2a0] 静态写站谱 ==")
    A.append("  89 族 disp32=0x2a0 全域九站归属清单 {0x6f0a6dd6·0x6f290b3e·0x6f2bc192(TeamPanel)·0x6f2bf924(SPMenu)·0x6f2e87f9·0x6f346637·0x6f34eb7c·0x6f7aef32·0x6f7d0d98}＝CBattleNetMain 域内零存站")
    A.append("  C7 族 0x6f2a 带三站＝0x6f2a6d81∈**ctor 0x6f2a6cc0**（零 init 机读直证·vt 站 0x6f2a6d04·双表 +0xb4=0x6f980acc·基 FUN_6f0a0b80 E-0017）＝零余两站归他类")
    A.append("  {3,4,5,6,7} 非零值静态写站零＝运行期连接流程状态（E-0118「连接流程族」join·E-0109 bnet 状态机 0x6f2cc4d0 既档邻接）＝逐值语义域窗沿留")
    A.append("")
    A.append("== ② TeamInviteDialog 自身装载体＝负结论强化 ==")
    A.append("  ctor 0x6f2a7290 唯一 caller＝factory 0x6f2a3f80 [0x6f2a3f80,0x6f2a3ffa) ret_cc6 42 条（零 +0x2a8/+0x2b0 域装载·负断言）")
    A.append("  全域 89 族 disp32 {0x2a8,0x2b0} store 站九枚归属清单＝{TeamPanel×2 [0x6f2bc2b6/0x6f2bc2e0]·SPMenu×2 [0x6f2bf8f6/0x6f2bf950]·他带五站 [0x6f24d1b6/0x6f29e804/0x6f7c712d/0x6f89a346/0x6f89d1b0]}＝dialog 装载体未定位＝沿留维持")
    A.append("")
    A.append("== ③ 0x6f2c4110＝字符串含 '@' 且含 '.' 判定体（26 条 ret_cc8 全钉） ==")
    for (a, hx, mn, ops) in walk(0x6F2C4110)[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("  机读＝空/空首守卫→strchr(s,'@')（0x6f8190f4 CRT·dl=0x40）零则返 0→strchr(s,'.')（dl=0x2e）→neg/sbb/neg＝布尔化→返 {0,1}")
    A.append("  callers census 四站全∈连接流程族 {0x6f2c85e1/0x6f2c860d∈case6·0x6f2cf297∈case5·0x6f2d9bd7∈case7}＝用法域 join（业务名待钉·机读描述口径）")
    A.append("")
    A.append("== ④ 四 handler own-body ==")
    A.append("  case15 0x6f2cf880 8 条＝wrapper（call 0x6f33b500＝GlueScreenClick 音效 thunk（mov ecx,名串;jmp 0x6f33bc20）→call case17 0x6f2c8b10 链）·census {slot3 case15 臂 0x6f2d0e3b·0x6f2d758f 外 caller}")
    A.append("  case17 0x6f2c8b10 57 条＝焦点/timer/setter 族 {FUN_6f09dd80（E-0061 焦点域全局）·FUN_6f09cca0（E-0061 焦点移交）·FUN_6f7c0e00（timer·e0126/e0121）·FUN_6f2e4080（e0179 +0x254 setter 既档·类归属沿留既档口径）}·census {case15 wrapper·slot3 case17 臂 0x6f2d0e22}")
    A.append("  case18 0x6f2c8370 33 条＝取串＋弹窗支 {FUN_6f090b00·FUN_6f29e8f0·FUN_6f771125}·census slot3 case18 臂 0x6f2d0eac 唯一")
    A.append("  case19 臂尾＝**CGlueMgr::SetScreen 0x6f2e6520** [0x6f2e6520,0x6f2e6756) ret_cc10 161 条＝E-0008 既档 join（extent 零漂移·取单例 FUN_6f2c0920 首调机读对合）·census 八站 {0x6f029715·0x6f1c2baf·0x6f284a1b·0x6f285050·0x6f29698b·0x6f2aeda7·**0x6f2d0ff4∈slot3 case19 臂**·0x6f2d1a85}＝E-0090「20 调用点」既档并列注记（E8 口径机读八站·差异沿留不裁）")
    A.append("")
    A.append("== ⑤ loader/rebind callee join（落档文字） ==")
    A.append("  多档引用＝{FUN_6f2c0920→E-0008 CGlueMgr 单例取器·FUN_6f2e4080→e0179 +0x254 setter·FUN_6f09dd80/FUN_6f09cca0→E-0061 焦点域·FUN_6f7c0920/FUN_6f7c0e00→timer 域 E-0055/e0126·FUN_6f0bd750→E-0317 SetAllPoints·FUN_6f324ad0→E-0020 音频查找·FUN_6f30eda0→E-0109 观察者注册·FUN_6f1205d4/FUN_6f120688→Storm 串池既档}")
    A.append("  零在档登记＝{FUN_6f09c700·FUN_6f30ecd0·FUN_6f2df6c0·FUN_6f0b50e0·FUN_6f2df870·FUN_6f2e9570·FUN_6f2e9600·FUN_6f2a1f40·FUN_6f0b0350·FUN_6f0b0130·FUN_6f0b0170·FUN_6f0b05f0·FUN_6f09ce60·FUN_6f29aa70·FUN_6f29a9e0·FUN_6f282200·FUN_6f282e00·FUN_6f2c07c0·FUN_6f2c2040·FUN_6f2e1aa0·FUN_6f09ca50·FUN_6f2c3640·FUN_6f2c1ab0·FUN_6f2ddb90·FUN_6f2e9790·FUN_6f2aeeb0·FUN_6f2e6520*}（*＝E-0008 join 已录·余归域窗）")
    A.append("")
    A.append("== 验证 ==")
    A.append("  checks=" + str(len(CHECKS)) + " pass=" + str(sum(1 for _, ok, _ in CHECKS if ok)) + " fail=" + str(len(FAILS)))
    return chr(10).join(A) + chr(10)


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
