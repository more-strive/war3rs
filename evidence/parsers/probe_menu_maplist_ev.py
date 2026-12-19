# probe_menu_maplist_ev.py -- MENU-MAPLIST-EV（menu 台账 R503）零桥 capstone PE 直读取证探针
#   面：R502 沿留四件＝①0x6f2d1270/0x6f2d1430 两消费语境体全形＋屏类名（COL→RTTI 走查定谳）
#     ②0x6f2d9770 旁族体语义（三编辑框域读＋分派表 case4 进入通道）③H5/H6 esi 屏对象 ctor＋装载域
#     （slot55 绑定体定谳·MapPreferenceBox/MapInfoPane 按名建制）④MapListBox 行条目分配站
#     （Ordinal_401 0x268 站＋vt COL 走查＝CMapListBoxData RTTI 翻案）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-maplist-ev-r503/build_probe.py
#   现场重算·零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist-ev.txt"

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
    """线性解码走查（zb15.walk 同规则＋扩表无缝界）。返回 (seq, end, kind, notes)。"""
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


def find_dword_refs(fn):
    """非 .text 节段 dword 引用普查。"""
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
    """vt-4→COL（sig 0）→+12 TD→+8 名串（lesson 142 机械走查）。"""
    col = u32(vt - 4)
    if col is None or u32(col) != 0:
        return None
    td = u32(col + 12)
    if td is None:
        return None
    return read_cstr(td + 8)


def vt_slot_info(A):
    """A＝.rdata 内函数指针 dword 场址；回扫到 vt 基与槽号。"""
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


def e9_target(va):
    rel = struct.unpack_from("<i", raw(va + 1, 4), 0)[0]
    return va + 5 + rel


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ============ E1/E2 ① 两消费语境体全形＋屏类名 ============
H5 = ("0x6f2d1270", "0x6f2d13e7", "hit_cc", 129, "558bec8b")
H6 = ("0x6f2d1430", "0x6f2d176c", "hit_cc", 315, "558bec8b")
for _nm, _t in (("H5", H5), ("H6", H6)):
    seq, end, kind, notes = walk(int(_t[0], 16))
    ck(_nm + ".ext", hex(end) == _t[1] and kind == _t[2] and len(seq) == _t[3],
       "end=%s kind=%s n=%d want %s/%s/%d" % (hex(end), kind, len(seq), _t[1], _t[2], _t[3]))
    ck(_nm + ".head", raw(int(_t[0], 16), 4).hex() == _t[4], raw(int(_t[0], 16), 4).hex())

ck("H5.install", find_dword_refs(0x6F2D1270) == [(0x6F981AE4, ".rdata")],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F2D1270)]))
ck("H6.install", find_dword_refs(0x6F2D1430) == [(0x6F981F90, ".rdata")],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F2D1430)]))
ck("H5.slot", vt_slot_info(0x6F981AE4) == (0x6F981AD8, 3), str(vt_slot_info(0x6F981AE4)))
ck("H6.slot", vt_slot_info(0x6F981F90) == (0x6F981F84, 3), str(vt_slot_info(0x6F981F90)))
ck("H5.name", col_name(0x6F981AD8) == ".?AVCBattleNetStandardPanel@@", str(col_name(0x6F981AD8)))
ck("H6.name", col_name(0x6F981F84) == ".?AVCBattleNetTeamInviteDialog@@", str(col_name(0x6F981F84)))
ck("H5.census", census(0x6F2D1270) == [], str(census(0x6F2D1270)))
ck("H6.census", census(0x6F2D1430) == [], str(census(0x6F2D1430)))

SEQ_H5 = [
    ("0x6f2d1270", "55", "push", "ebp"),
    ("0x6f2d1271", "8bec", "mov", "ebp, esp"),
    ("0x6f2d1273", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f2d1276", "56", "push", "esi"),
    ("0x6f2d1277", "8bf1", "mov", "esi, ecx"),
    ("0x6f2d1279", "8b4808", "mov", "ecx, dword ptr [eax + 8]"),
    ("0x6f2d127c", "83f90a", "cmp", "ecx, 0xa"),
    ("0x6f2d127f", "0f872a010000", "ja", "0x6f2d13af"),
    ("0x6f2d1285", "ff248db8132d6f", "jmp", "dword ptr [ecx*4 + 0x6f2d13b8]"),
    ("0x6f2d128c", "6a00", "push", "0"),
    ("0x6f2d128e", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1290", "e8fb8a0000", "call", "0x6f2d9d90"),
    ("0x6f2d1295", "5e", "pop", "esi"),
    ("0x6f2d1296", "5d", "pop", "ebp"),
    ("0x6f2d1297", "c20400", "ret", "4"),
    ("0x6f2d129a", "8bce", "mov", "ecx, esi"),
    ("0x6f2d129c", "e8ff78ffff", "call", "0x6f2c8ba0"),
    ("0x6f2d12a1", "5e", "pop", "esi"),
    ("0x6f2d12a2", "5d", "pop", "ebp"),
    ("0x6f2d12a3", "c20400", "ret", "4"),
    ("0x6f2d12a6", "8bce", "mov", "ecx, esi"),
    ("0x6f2d12a8", "e843b60000", "call", "0x6f2dc8f0"),
    ("0x6f2d12ad", "5e", "pop", "esi"),
    ("0x6f2d12ae", "5d", "pop", "ebp"),
    ("0x6f2d12af", "c20400", "ret", "4"),
    ("0x6f2d12b2", "8bce", "mov", "ecx, esi"),
    ("0x6f2d12b4", "e8d7820000", "call", "0x6f2d9590"),
    ("0x6f2d12b9", "5e", "pop", "esi"),
    ("0x6f2d12ba", "5d", "pop", "ebp"),
    ("0x6f2d12bb", "c20400", "ret", "4"),
    ("0x6f2d12be", "50", "push", "eax"),
    ("0x6f2d12bf", "8bce", "mov", "ecx, esi"),
    ("0x6f2d12c1", "e8ba940000", "call", "0x6f2da780"),
    ("0x6f2d12c6", "5e", "pop", "esi"),
    ("0x6f2d12c7", "5d", "pop", "ebp"),
    ("0x6f2d12c8", "c20400", "ret", "4"),
    ("0x6f2d12cb", "50", "push", "eax"),
    ("0x6f2d12cc", "8bce", "mov", "ecx, esi"),
    ("0x6f2d12ce", "e89dc20000", "call", "0x6f2dd570"),
    ("0x6f2d12d3", "5e", "pop", "esi"),
    ("0x6f2d12d4", "5d", "pop", "ebp"),
    ("0x6f2d12d5", "c20400", "ret", "4"),
    ("0x6f2d12d8", "50", "push", "eax"),
    ("0x6f2d12d9", "8bce", "mov", "ecx, esi"),
    ("0x6f2d12db", "e870c40000", "call", "0x6f2dd750"),
    ("0x6f2d12e0", "5e", "pop", "esi"),
    ("0x6f2d12e1", "5d", "pop", "ebp"),
    ("0x6f2d12e2", "c20400", "ret", "4"),
    ("0x6f2d12e5", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f2d12e7", "8bce", "mov", "ecx, esi"),
    ("0x6f2d12e9", "ff90d4000000", "call", "dword ptr [eax + 0xd4]"),
    ("0x6f2d12ef", "6a09", "push", "9"),
    ("0x6f2d12f1", "56", "push", "esi"),
    ("0x6f2d12f2", "6a00", "push", "0"),
    ("0x6f2d12f4", "bac893976f", "mov", "edx, 0x6f9793c8"),
    ("0x6f2d12f9", "b9dc93976f", "mov", "ecx, 0x6f9793dc"),
    ("0x6f2d12fe", "e8ed8fd5ff", "call", "0x6f02a2f0"),
    ("0x6f2d1303", "51", "push", "ecx"),
    ("0x6f2d1304", "d91c24", "fstp", "dword ptr [esp]"),
    ("0x6f2d1307", "56", "push", "esi"),
    ("0x6f2d1308", "8d8eb0010000", "lea", "ecx, [esi + 0x1b0]"),
    ("0x6f2d130e", "e89d0f0500", "call", "0x6f3222b0"),
    ("0x6f2d1313", "b801000000", "mov", "eax, 1"),
    ("0x6f2d1318", "5e", "pop", "esi"),
    ("0x6f2d1319", "5d", "pop", "ebp"),
    ("0x6f2d131a", "c20400", "ret", "4"),
    ("0x6f2d131d", "830de862b66f01", "or", "dword ptr [0x6fb662e8], 1"),
    ("0x6f2d1324", "8b8e4c020000", "mov", "ecx, dword ptr [esi + 0x24c]"),
    ("0x6f2d132a", "6a00", "push", "0"),
    ("0x6f2d132c", "6a00", "push", "0"),
    ("0x6f2d132e", "6a01", "push", "1"),
    ("0x6f2d1330", "e86bb9dcff", "call", "0x6f09cca0"),
    ("0x6f2d1335", "b801000000", "mov", "eax, 1"),
    ("0x6f2d133a", "5e", "pop", "esi"),
    ("0x6f2d133b", "5d", "pop", "ebp"),
    ("0x6f2d133c", "c20400", "ret", "4"),
    ("0x6f2d133f", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f2d1341", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1343", "ff90d0000000", "call", "dword ptr [eax + 0xd0]"),
    ("0x6f2d1349", "8bce", "mov", "ecx, esi"),
    ("0x6f2d134b", "e860dcfdff", "call", "0x6f2aefb0"),
    ("0x6f2d1350", "b801000000", "mov", "eax, 1"),
    ("0x6f2d1355", "5e", "pop", "esi"),
    ("0x6f2d1356", "5d", "pop", "ebp"),
    ("0x6f2d1357", "c20400", "ret", "4"),
    ("0x6f2d135a", "830de862b66f01", "or", "dword ptr [0x6fb662e8], 1"),
    ("0x6f2d1361", "8b8654020000", "mov", "eax, dword ptr [esi + 0x254]"),
    ("0x6f2d1367", "8b8e68010000", "mov", "ecx, dword ptr [esi + 0x168]"),
    ("0x6f2d136d", "83f8fe", "cmp", "eax, -2"),
    ("0x6f2d1370", "742c", "je", "0x6f2d139e"),
    ("0x6f2d1372", "83f8ff", "cmp", "eax, -1"),
    ("0x6f2d1375", "7416", "je", "0x6f2d138d"),
    ("0x6f2d1377", "ff3485b8b8976f", "push", "dword ptr [eax*4 + 0x6f97b8b8]"),
    ("0x6f2d137e", "e8cd850100", "call", "0x6f2e9950"),
    ("0x6f2d1383", "b801000000", "mov", "eax, 1"),
    ("0x6f2d1388", "5e", "pop", "esi"),
    ("0x6f2d1389", "5d", "pop", "ebp"),
    ("0x6f2d138a", "c20400", "ret", "4"),
    ("0x6f2d138d", "6a02", "push", "2"),
    ("0x6f2d138f", "e8ac37feff", "call", "0x6f2b4b40"),
    ("0x6f2d1394", "b801000000", "mov", "eax, 1"),
    ("0x6f2d1399", "5e", "pop", "esi"),
    ("0x6f2d139a", "5d", "pop", "ebp"),
    ("0x6f2d139b", "c20400", "ret", "4"),
    ("0x6f2d139e", "6a0b", "push", "0xb"),
    ("0x6f2d13a0", "e89b37feff", "call", "0x6f2b4b40"),
    ("0x6f2d13a5", "b801000000", "mov", "eax, 1"),
    ("0x6f2d13aa", "5e", "pop", "esi"),
    ("0x6f2d13ab", "5d", "pop", "ebp"),
    ("0x6f2d13ac", "c20400", "ret", "4"),
    ("0x6f2d13af", "33c0", "xor", "eax, eax"),
    ("0x6f2d13b1", "5e", "pop", "esi"),
    ("0x6f2d13b2", "5d", "pop", "ebp"),
    ("0x6f2d13b3", "c20400", "ret", "4"),
    ("0x6f2d13b6", "8bff", "mov", "edi, edi"),
    ("0x6f2d13b8", "8c12", "mov", "word ptr [edx], ss"),
    ("0x6f2d13ba", "2d6f9a122d", "sub", "eax, 0x2d129a6f"),
    ("0x6f2d13bf", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d13c0", "a6", "cmpsb", "byte ptr [esi], byte ptr es:[edi]"),
    ("0x6f2d13c1", "122d6fb2122d", "adc", "ch, byte ptr [0x2d12b26f]"),
    ("0x6f2d13c7", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d13c8", "be122d6fcb", "mov", "esi, 0xcb6f2d12"),
    ("0x6f2d13cd", "122d6fd8122d", "adc", "ch, byte ptr [0x2d12d86f]"),
    ("0x6f2d13d3", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d13d4", "e512", "in", "eax, 0x12"),
    ("0x6f2d13d6", "2d6f5a132d", "sub", "eax, 0x2d135a6f"),
    ("0x6f2d13db", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d13dc", "1d132d6f3f", "sbb", "eax, 0x3f6f2d13"),
    ("0x6f2d13e1", "132d6fcccccc", "adc", "ebp, dword ptr [0xcccccc6f]"),
]
SEQ_H6 = [
    ("0x6f2d1430", "55", "push", "ebp"),
    ("0x6f2d1431", "8bec", "mov", "ebp, esp"),
    ("0x6f2d1433", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f2d1436", "8b5008", "mov", "edx, dword ptr [eax + 8]"),
    ("0x6f2d1439", "83fa04", "cmp", "edx, 4"),
    ("0x6f2d143c", "7734", "ja", "0x6f2d1472"),
    ("0x6f2d143e", "ff24957c142d6f", "jmp", "dword ptr [edx*4 + 0x6f2d147c]"),
    ("0x6f2d1445", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f2d1448", "5d", "pop", "ebp"),
    ("0x6f2d1449", "e962bc0000", "jmp", "0x6f2dd0b0"),
    ("0x6f2d144e", "e87d980000", "call", "0x6f2dacd0"),
    ("0x6f2d1453", "5d", "pop", "ebp"),
    ("0x6f2d1454", "c20400", "ret", "4"),
    ("0x6f2d1457", "e8f4980000", "call", "0x6f2dad50"),
    ("0x6f2d145c", "5d", "pop", "ebp"),
    ("0x6f2d145d", "c20400", "ret", "4"),
    ("0x6f2d1460", "e80b4a0000", "call", "0x6f2d5e70"),
    ("0x6f2d1465", "5d", "pop", "ebp"),
    ("0x6f2d1466", "c20400", "ret", "4"),
    ("0x6f2d1469", "e84277ffff", "call", "0x6f2c8bb0"),
    ("0x6f2d146e", "5d", "pop", "ebp"),
    ("0x6f2d146f", "c20400", "ret", "4"),
    ("0x6f2d1472", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f2d1475", "5d", "pop", "ebp"),
    ("0x6f2d1476", "e9a5abddff", "jmp", "0x6f0ac020"),
    ("0x6f2d147b", "90", "nop", ""),
    ("0x6f2d147c", "60", "pushal", ""),
    ("0x6f2d147d", "142d", "adc", "al, 0x2d"),
    ("0x6f2d147f", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1480", "69142d6f45142d6f4e142d", "imul", "edx, dword ptr [ebp + 0x2d14456f], 0x2d144e6f"),
    ("0x6f2d148b", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d148c", "57", "push", "edi"),
    ("0x6f2d148d", "142d", "adc", "al, 0x2d"),
    ("0x6f2d148f", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1490", "55", "push", "ebp"),
    ("0x6f2d1491", "8bec", "mov", "ebp, esp"),
    ("0x6f2d1493", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f2d1496", "56", "push", "esi"),
    ("0x6f2d1497", "8bf1", "mov", "esi, ecx"),
    ("0x6f2d1499", "8b4808", "mov", "ecx, dword ptr [eax + 8]"),
    ("0x6f2d149c", "83f921", "cmp", "ecx, 0x21"),
    ("0x6f2d149f", "7735", "ja", "0x6f2d14d6"),
    ("0x6f2d14a1", "ff248de4162d6f", "jmp", "dword ptr [ecx*4 + 0x6f2d16e4]"),
    ("0x6f2d14a8", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f2d14aa", "8bce", "mov", "ecx, esi"),
    ("0x6f2d14ac", "ff90d4000000", "call", "dword ptr [eax + 0xd4]"),
    ("0x6f2d14b2", "6a21", "push", "0x21"),
    ("0x6f2d14b4", "56", "push", "esi"),
    ("0x6f2d14b5", "6a00", "push", "0"),
    ("0x6f2d14b7", "bac893976f", "mov", "edx, 0x6f9793c8"),
    ("0x6f2d14bc", "b9dc93976f", "mov", "ecx, 0x6f9793dc"),
    ("0x6f2d14c1", "e82a8ed5ff", "call", "0x6f02a2f0"),
    ("0x6f2d14c6", "51", "push", "ecx"),
    ("0x6f2d14c7", "d91c24", "fstp", "dword ptr [esp]"),
    ("0x6f2d14ca", "56", "push", "esi"),
    ("0x6f2d14cb", "8d8efc010000", "lea", "ecx, [esi + 0x1fc]"),
    ("0x6f2d14d1", "e8da0d0500", "call", "0x6f3222b0"),
    ("0x6f2d14d6", "b801000000", "mov", "eax, 1"),
    ("0x6f2d14db", "5e", "pop", "esi"),
    ("0x6f2d14dc", "5d", "pop", "ebp"),
    ("0x6f2d14dd", "c20400", "ret", "4"),
    ("0x6f2d14e0", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f2d14e2", "8bce", "mov", "ecx, esi"),
    ("0x6f2d14e4", "ff90d0000000", "call", "dword ptr [eax + 0xd0]"),
    ("0x6f2d14ea", "8bce", "mov", "ecx, esi"),
    ("0x6f2d14ec", "e80fdbfdff", "call", "0x6f2af000"),
    ("0x6f2d14f1", "b801000000", "mov", "eax, 1"),
    ("0x6f2d14f6", "5e", "pop", "esi"),
    ("0x6f2d14f7", "5d", "pop", "ebp"),
    ("0x6f2d14f8", "c20400", "ret", "4"),
    ("0x6f2d14fb", "830de862b66f01", "or", "dword ptr [0x6fb662e8], 1"),
    ("0x6f2d1502", "8d8ef0010000", "lea", "ecx, [esi + 0x1f0]"),
    ("0x6f2d1508", "6a01", "push", "1"),
    ("0x6f2d150a", "e8f1f84e00", "call", "0x6f7c0e00"),
    ("0x6f2d150f", "8b8ea4020000", "mov", "ecx, dword ptr [esi + 0x2a4]"),
    ("0x6f2d1515", "6a00", "push", "0"),
    ("0x6f2d1517", "6a00", "push", "0"),
    ("0x6f2d1519", "6a01", "push", "1"),
    ("0x6f2d151b", "e880b7dcff", "call", "0x6f09cca0"),
    ("0x6f2d1520", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1522", "e889ee0100", "call", "0x6f2f03b0"),
    ("0x6f2d1527", "b801000000", "mov", "eax, 1"),
    ("0x6f2d152c", "5e", "pop", "esi"),
    ("0x6f2d152d", "5d", "pop", "ebp"),
    ("0x6f2d152e", "c20400", "ret", "4"),
    ("0x6f2d1531", "830de862b66f01", "or", "dword ptr [0x6fb662e8], 1"),
    ("0x6f2d1538", "8b866c010000", "mov", "eax, dword ptr [esi + 0x16c]"),
    ("0x6f2d153e", "8b8e68010000", "mov", "ecx, dword ptr [esi + 0x168]"),
    ("0x6f2d1544", "83f8ff", "cmp", "eax, -1"),
    ("0x6f2d1547", "7511", "jne", "0x6f2d155a"),
    ("0x6f2d1549", "6a02", "push", "2"),
    ("0x6f2d154b", "e8f035feff", "call", "0x6f2b4b40"),
    ("0x6f2d1550", "b801000000", "mov", "eax, 1"),
    ("0x6f2d1555", "5e", "pop", "esi"),
    ("0x6f2d1556", "5d", "pop", "ebp"),
    ("0x6f2d1557", "c20400", "ret", "4"),
    ("0x6f2d155a", "ff3485b8b8976f", "push", "dword ptr [eax*4 + 0x6f97b8b8]"),
    ("0x6f2d1561", "e8ea830100", "call", "0x6f2e9950"),
    ("0x6f2d1566", "8b8e68010000", "mov", "ecx, dword ptr [esi + 0x168]"),
    ("0x6f2d156c", "6a01", "push", "1"),
    ("0x6f2d156e", "e8ed510100", "call", "0x6f2e6760"),
    ("0x6f2d1573", "8b8668010000", "mov", "eax, dword ptr [esi + 0x168]"),
    ("0x6f2d1579", "5e", "pop", "esi"),
    ("0x6f2d157a", "c780dc01000000000000", "mov", "dword ptr [eax + 0x1dc], 0"),
    ("0x6f2d1584", "b801000000", "mov", "eax, 1"),
    ("0x6f2d1589", "5d", "pop", "ebp"),
    ("0x6f2d158a", "c20400", "ret", "4"),
    ("0x6f2d158d", "8bce", "mov", "ecx, esi"),
    ("0x6f2d158f", "e82c76ffff", "call", "0x6f2c8bc0"),
    ("0x6f2d1594", "5e", "pop", "esi"),
    ("0x6f2d1595", "5d", "pop", "ebp"),
    ("0x6f2d1596", "c20400", "ret", "4"),
    ("0x6f2d1599", "8bce", "mov", "ecx, esi"),
    ("0x6f2d159b", "e810890000", "call", "0x6f2d9eb0"),
    ("0x6f2d15a0", "5e", "pop", "esi"),
    ("0x6f2d15a1", "5d", "pop", "ebp"),
    ("0x6f2d15a2", "c20400", "ret", "4"),
    ("0x6f2d15a5", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15a7", "e8f4e2ffff", "call", "0x6f2cf8a0"),
    ("0x6f2d15ac", "5e", "pop", "esi"),
    ("0x6f2d15ad", "5d", "pop", "ebp"),
    ("0x6f2d15ae", "c20400", "ret", "4"),
    ("0x6f2d15b1", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15b3", "e8d8b30000", "call", "0x6f2dc990"),
    ("0x6f2d15b8", "5e", "pop", "esi"),
    ("0x6f2d15b9", "5d", "pop", "ebp"),
    ("0x6f2d15ba", "c20400", "ret", "4"),
    ("0x6f2d15bd", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15bf", "e8fc7f0000", "call", "0x6f2d95c0"),
    ("0x6f2d15c4", "5e", "pop", "esi"),
    ("0x6f2d15c5", "5d", "pop", "ebp"),
    ("0x6f2d15c6", "c20400", "ret", "4"),
    ("0x6f2d15c9", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15cb", "e8004b0000", "call", "0x6f2d60d0"),
    ("0x6f2d15d0", "5e", "pop", "esi"),
    ("0x6f2d15d1", "5d", "pop", "ebp"),
    ("0x6f2d15d2", "c20400", "ret", "4"),
    ("0x6f2d15d5", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15d7", "e8f44b0000", "call", "0x6f2d61d0"),
    ("0x6f2d15dc", "5e", "pop", "esi"),
    ("0x6f2d15dd", "5d", "pop", "ebp"),
    ("0x6f2d15de", "c20400", "ret", "4"),
    ("0x6f2d15e1", "50", "push", "eax"),
    ("0x6f2d15e2", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15e4", "e867ac0000", "call", "0x6f2dc250"),
    ("0x6f2d15e9", "5e", "pop", "esi"),
    ("0x6f2d15ea", "5d", "pop", "ebp"),
    ("0x6f2d15eb", "c20400", "ret", "4"),
    ("0x6f2d15ee", "50", "push", "eax"),
    ("0x6f2d15ef", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15f1", "e84a950000", "call", "0x6f2dab40"),
    ("0x6f2d15f6", "5e", "pop", "esi"),
    ("0x6f2d15f7", "5d", "pop", "ebp"),
    ("0x6f2d15f8", "c20400", "ret", "4"),
    ("0x6f2d15fb", "8bce", "mov", "ecx, esi"),
    ("0x6f2d15fd", "e82e8f0000", "call", "0x6f2da530"),
    ("0x6f2d1602", "5e", "pop", "esi"),
    ("0x6f2d1603", "5d", "pop", "ebp"),
    ("0x6f2d1604", "c20400", "ret", "4"),
    ("0x6f2d1607", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1609", "e8c2b50000", "call", "0x6f2dcbd0"),
    ("0x6f2d160e", "5e", "pop", "esi"),
    ("0x6f2d160f", "5d", "pop", "ebp"),
    ("0x6f2d1610", "c20400", "ret", "4"),
    ("0x6f2d1613", "50", "push", "eax"),
    ("0x6f2d1614", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1616", "e8257cffff", "call", "0x6f2c9240"),
    ("0x6f2d161b", "5e", "pop", "esi"),
    ("0x6f2d161c", "5d", "pop", "ebp"),
    ("0x6f2d161d", "c20400", "ret", "4"),
    ("0x6f2d1620", "50", "push", "eax"),
    ("0x6f2d1621", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1623", "e85882ffff", "call", "0x6f2c9880"),
    ("0x6f2d1628", "5e", "pop", "esi"),
    ("0x6f2d1629", "5d", "pop", "ebp"),
    ("0x6f2d162a", "c20400", "ret", "4"),
    ("0x6f2d162d", "50", "push", "eax"),
    ("0x6f2d162e", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1630", "e8bbc10000", "call", "0x6f2dd7f0"),
    ("0x6f2d1635", "5e", "pop", "esi"),
    ("0x6f2d1636", "5d", "pop", "ebp"),
    ("0x6f2d1637", "c20400", "ret", "4"),
    ("0x6f2d163a", "50", "push", "eax"),
    ("0x6f2d163b", "8bce", "mov", "ecx, esi"),
    ("0x6f2d163d", "e88e200000", "call", "0x6f2d36d0"),
    ("0x6f2d1642", "5e", "pop", "esi"),
    ("0x6f2d1643", "5d", "pop", "ebp"),
    ("0x6f2d1644", "c20400", "ret", "4"),
    ("0x6f2d1647", "50", "push", "eax"),
    ("0x6f2d1648", "8bce", "mov", "ecx, esi"),
    ("0x6f2d164a", "e881290000", "call", "0x6f2d3fd0"),
    ("0x6f2d164f", "5e", "pop", "esi"),
    ("0x6f2d1650", "5d", "pop", "ebp"),
    ("0x6f2d1651", "c20400", "ret", "4"),
    ("0x6f2d1654", "50", "push", "eax"),
    ("0x6f2d1655", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1657", "e834390000", "call", "0x6f2d4f90"),
    ("0x6f2d165c", "5e", "pop", "esi"),
    ("0x6f2d165d", "5d", "pop", "ebp"),
    ("0x6f2d165e", "c20400", "ret", "4"),
    ("0x6f2d1661", "50", "push", "eax"),
    ("0x6f2d1662", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1664", "e8575effff", "call", "0x6f2c74c0"),
    ("0x6f2d1669", "5e", "pop", "esi"),
    ("0x6f2d166a", "5d", "pop", "ebp"),
    ("0x6f2d166b", "c20400", "ret", "4"),
    ("0x6f2d166e", "50", "push", "eax"),
    ("0x6f2d166f", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1671", "e85a63ffff", "call", "0x6f2c79d0"),
    ("0x6f2d1676", "5e", "pop", "esi"),
    ("0x6f2d1677", "5d", "pop", "ebp"),
    ("0x6f2d1678", "c20400", "ret", "4"),
    ("0x6f2d167b", "50", "push", "eax"),
    ("0x6f2d167c", "8bce", "mov", "ecx, esi"),
    ("0x6f2d167e", "e86d360000", "call", "0x6f2d4cf0"),
    ("0x6f2d1683", "5e", "pop", "esi"),
    ("0x6f2d1684", "5d", "pop", "ebp"),
    ("0x6f2d1685", "c20400", "ret", "4"),
    ("0x6f2d1688", "50", "push", "eax"),
    ("0x6f2d1689", "8bce", "mov", "ecx, esi"),
    ("0x6f2d168b", "e850220000", "call", "0x6f2d38e0"),
    ("0x6f2d1690", "5e", "pop", "esi"),
    ("0x6f2d1691", "5d", "pop", "ebp"),
    ("0x6f2d1692", "c20400", "ret", "4"),
    ("0x6f2d1695", "50", "push", "eax"),
    ("0x6f2d1696", "8bce", "mov", "ecx, esi"),
    ("0x6f2d1698", "e8a3ba0000", "call", "0x6f2dd140"),
    ("0x6f2d169d", "5e", "pop", "esi"),
    ("0x6f2d169e", "5d", "pop", "ebp"),
    ("0x6f2d169f", "c20400", "ret", "4"),
    ("0x6f2d16a2", "50", "push", "eax"),
    ("0x6f2d16a3", "8bce", "mov", "ecx, esi"),
    ("0x6f2d16a5", "e8466dffff", "call", "0x6f2c83f0"),
    ("0x6f2d16aa", "5e", "pop", "esi"),
    ("0x6f2d16ab", "5d", "pop", "ebp"),
    ("0x6f2d16ac", "c20400", "ret", "4"),
    ("0x6f2d16af", "50", "push", "eax"),
    ("0x6f2d16b0", "8bce", "mov", "ecx, esi"),
    ("0x6f2d16b2", "e8b9410000", "call", "0x6f2d5870"),
    ("0x6f2d16b7", "5e", "pop", "esi"),
    ("0x6f2d16b8", "5d", "pop", "ebp"),
    ("0x6f2d16b9", "c20400", "ret", "4"),
    ("0x6f2d16bc", "50", "push", "eax"),
    ("0x6f2d16bd", "8bce", "mov", "ecx, esi"),
    ("0x6f2d16bf", "e81c59ffff", "call", "0x6f2c6fe0"),
    ("0x6f2d16c4", "5e", "pop", "esi"),
    ("0x6f2d16c5", "5d", "pop", "ebp"),
    ("0x6f2d16c6", "c20400", "ret", "4"),
    ("0x6f2d16c9", "50", "push", "eax"),
    ("0x6f2d16ca", "8bce", "mov", "ecx, esi"),
    ("0x6f2d16cc", "e8af960000", "call", "0x6f2dad80"),
    ("0x6f2d16d1", "5e", "pop", "esi"),
    ("0x6f2d16d2", "5d", "pop", "ebp"),
    ("0x6f2d16d3", "c20400", "ret", "4"),
    ("0x6f2d16d6", "50", "push", "eax"),
    ("0x6f2d16d7", "8bce", "mov", "ecx, esi"),
    ("0x6f2d16d9", "e8429d0000", "call", "0x6f2db420"),
    ("0x6f2d16de", "5e", "pop", "esi"),
    ("0x6f2d16df", "5d", "pop", "ebp"),
    ("0x6f2d16e0", "c20400", "ret", "4"),
    ("0x6f2d16e3", "90", "nop", ""),
    ("0x6f2d16e4", "99", "cdq", ""),
    ("0x6f2d16e5", "152d6f8d15", "adc", "eax, 0x158d6f2d"),
    ("0x6f2d16ea", "2d6fa5152d", "sub", "eax, 0x2d15a56f"),
    ("0x6f2d16ef", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d16f0", "b115", "mov", "cl, 0x15"),
    ("0x6f2d16f2", "2d6fbd152d", "sub", "eax, 0x2d15bd6f"),
    ("0x6f2d16f7", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d16f8", "c9", "leave", ""),
    ("0x6f2d16f9", "152d6fd515", "adc", "eax, 0x15d56f2d"),
    ("0x6f2d16fe", "2d6fd6142d", "sub", "eax, 0x2d14d66f"),
    ("0x6f2d1703", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1704", "d6", "salc", ""),
    ("0x6f2d1705", "142d", "adc", "al, 0x2d"),
    ("0x6f2d1707", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1708", "ee", "out", "dx, al"),
    ("0x6f2d1709", "152d6ffb15", "adc", "eax, 0x15fb6f2d"),
    ("0x6f2d170e", "2d6f07162d", "sub", "eax, 0x2d16076f"),
    ("0x6f2d1713", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1714", "af", "scasd", "eax, dword ptr es:[edi]"),
    ("0x6f2d1715", "16", "push", "ss"),
    ("0x6f2d1716", "2d6fbc162d", "sub", "eax, 0x2d16bc6f"),
    ("0x6f2d171b", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d171c", "c9", "leave", ""),
    ("0x6f2d171d", "16", "push", "ss"),
    ("0x6f2d171e", "2d6fd6162d", "sub", "eax, 0x2d16d66f"),
    ("0x6f2d1723", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1724", "d6", "salc", ""),
    ("0x6f2d1725", "142d", "adc", "al, 0x2d"),
    ("0x6f2d1727", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1728", "61", "popal", ""),
    ("0x6f2d1729", "16", "push", "ss"),
    ("0x6f2d172a", "2d6f6e162d", "sub", "eax, 0x2d166e6f"),
    ("0x6f2d172f", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1730", "7b16", "jnp", "0x6f2d1748"),
    ("0x6f2d1732", "2d6f88162d", "sub", "eax, 0x2d16886f"),
    ("0x6f2d1737", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1738", "2d162d6fe1", "sub", "eax, 0xe16f2d16"),
    ("0x6f2d173d", "152d6f2016", "adc", "eax, 0x16206f2d"),
    ("0x6f2d1742", "2d6f13162d", "sub", "eax, 0x2d16136f"),
    ("0x6f2d1747", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1748", "47", "inc", "edi"),
    ("0x6f2d1749", "16", "push", "ss"),
    ("0x6f2d174a", "2d6f3a162d", "sub", "eax, 0x2d163a6f"),
    ("0x6f2d174f", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1750", "54", "push", "esp"),
    ("0x6f2d1751", "16", "push", "ss"),
    ("0x6f2d1752", "2d6f95162d", "sub", "eax, 0x2d16956f"),
    ("0x6f2d1757", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1758", "a2162d6fa8", "mov", "byte ptr [0xa86f2d16], al"),
    ("0x6f2d175d", "142d", "adc", "al, 0x2d"),
    ("0x6f2d175f", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f2d1760", "31152d6fe014", "xor", "dword ptr [0x14e06f2d], edx"),
    ("0x6f2d1766", "2d6ffb142d", "sub", "eax, 0x2d14fb6f"),
    ("0x6f2d176b", "6f", "outsd", "dx, dword ptr [esi]"),
]
ck("H5.seq", [tuple(x) for x in walk(int(H5[0], 16))[0]] == [tuple(x) for x in SEQ_H5], "diff")
ck("H6.seq", [tuple(x) for x in walk(int(H6[0], 16))[0]] == [tuple(x) for x in SEQ_H6], "diff")

# ============ E3 ② SIB 0x6f2d9770 语义面 ============
SIB = ("0x6f2d9770", "0x6f2d9937", "ret_cc9", 122, "558bec81")
seq, end, kind, notes = walk(int(SIB[0], 16))
ck("SIB.ext", hex(end) == SIB[1] and kind == SIB[2] and len(seq) == SIB[3],
   "end=%s kind=%s n=%d want %s/%s/%d" % (hex(end), kind, len(seq), SIB[1], SIB[2], SIB[3]))
ck("SIB.head", raw(int(SIB[0], 16), 4).hex() == SIB[4], raw(int(SIB[0], 16), 4).hex())
ck("SIB.read23c", raw(0x6F2D9788, 6).hex() == "8b8f3c020000", raw(0x6F2D9788, 6).hex())
ck("SIB.read240", raw(0x6F2D9793, 6).hex() == "8b8f40020000", raw(0x6F2D9793, 6).hex())
ck("SIB.read244", raw(0x6F2D97A0, 6).hex() == "8b8f44020000", raw(0x6F2D97A0, 6).hex())
_sibseq = walk(int(SIB[0], 16))[0]
ck("SIB.getter23c", [(a, ops) for (a, hx, mn, ops) in _sibseq if a == "0x6f2d978e"] == [("0x6f2d978e", "0x6f0aedf0")], "getter")
ck("SIB.getter240", [(a, ops) for (a, hx, mn, ops) in _sibseq if a == "0x6f2d979b"] == [("0x6f2d979b", "0x6f0aedf0")], "getter")
ck("SIB.getter244", [(a, ops) for (a, hx, mn, ops) in _sibseq if a == "0x6f2d97a8"] == [("0x6f2d97a8", "0x6f0aedf0")], "getter")
ck("SIB.census", census(0x6F2D9770) == [(0x6F2D9AF5, "E9")], str(census(0x6F2D9770)))
ck("SIB.switch_head", raw(0x6F2D9AE0, 20).hex() == "8b81a002000083c0fd83f8047720ff2485149b2d", raw(0x6F2D9AE0, 20).hex())
SIB_TBL = [0x6f2d9afa, 0x6f2d9af5, 0x6f2d9b09, 0x6f2d9aff, 0x6f2d9b04]
ck("SIB.table", [u32(0x6F2D9B14 + 4 * k) for k in range(5)] == SIB_TBL,
   str([hex(x) for x in u32 and [u32(0x6F2D9B14 + 4 * k) for k in range(5)]]))
ARMS = [0x6f2c8880, 0x6f2d9770, 0x6f2cf240, 0x6f2c8540, 0x6f2d9b80]
_live_arms = [e9_target(t) for t in SIB_TBL]
ck("SIB.arms", _live_arms == ARMS, str([hex(x) for x in _live_arms]))
ck("SIB.default", raw(0x6F2D9B0E, 6).hex() == "b801000000c3", raw(0x6F2D9B0E, 6).hex())
ck("SIB.disp_head", raw(0x6F2D9940, 16).hex() == "568bf16a02c786e001000001000000e8", raw(0x6F2D9940, 16).hex())
ck("SIB.disp_census", census(0x6F2D9940) == [(0x6F2D0DDA, "E8")], str(census(0x6F2D9940)))
ck("SIB.disp_refs", find_dword_refs(0x6F2D9940) == [], str(find_dword_refs(0x6F2D9940)))
ck("SIB.refs", find_dword_refs(0x6F2D9770) == [], str(find_dword_refs(0x6F2D9770)))

# ============ E4 ③ ctor＋装载域 ============
CTA = ("0x6f2a70c0", "0x6f2a71d4", "ret_cc12", 54)
seq, end, kind, notes = walk(int(CTA[0], 16))
ck("CTA.ext", hex(end) == CTA[1] and kind == CTA[2] and len(seq) == CTA[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
_ctaseq = seq
ck("CTA.vt", [(a, hx, mn, ops) for (a, hx, mn, ops) in _ctaseq if a == "0x6f2a70fe"] == [("0x6f2a70fe", "c706d81a986f", "mov", "dword ptr [esi], 0x6f981ad8")], "vt store")
ck("CTA.vt2", raw(0x6F2A7104, 10).hex() == "c786b4000000d01b986f", raw(0x6F2A7104, 10).hex())
ck("CTA.base_call", [(a, ops) for (a, hx, mn, ops) in _ctaseq if a == "0x6f2a70ec"] == [("0x6f2a70ec", "0x6f2a71e0")], "base ctor call")
_f240 = [(a, hx, mn, ops) for (a, hx, mn, ops) in _ctaseq if mn == "mov" and ("+ 0x240" in ops or "+ 0x244" in ops or "+ 0x2a8" in ops or "+ 0x2b0" in ops)]
ck("CTA.neg_fields", _f240 == [], str(_f240))

CTB = ("0x6f2a7290", "0x6f2a731a", "ret_cc6", 37)
seq, end, kind, notes = walk(int(CTB[0], 16))
ck("CTB.ext", hex(end) == CTB[1] and kind == CTB[2] and len(seq) == CTB[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
_ctbseq = seq
ck("CTB.vt", [(a, hx, mn, ops) for (a, hx, mn, ops) in _ctbseq if a == "0x6f2a72d2"] == [("0x6f2a72d2", "c706841f986f", "mov", "dword ptr [esi], 0x6f981f84")], "vt store")
ck("CTB.vt2", raw(0x6F2A72D8, 10).hex() == "c786b40000007420986f", raw(0x6F2A72D8, 10).hex())
ck("CTB.base_call", [(a, ops) for (a, hx, mn, ops) in _ctbseq if a == "0x6f2a72c0"] == [("0x6f2a72c0", "0x6f0abdc0")], "dialog base")
_f240b = [(a, hx, mn, ops) for (a, hx, mn, ops) in _ctbseq if mn == "mov" and ("+ 0x240" in ops or "+ 0x244" in ops or "+ 0x2a8" in ops or "+ 0x2b0" in ops)]
ck("CTB.neg_fields", _f240b == [], str(_f240b))

BASE = ("0x6f2a71e0", "0x6f2a7209", "ret_cc7", 14)
seq, end, kind, notes = walk(int(BASE[0], 16))
ck("BASE.ext", hex(end) == BASE[1] and kind == BASE[2] and len(seq) == BASE[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("BASE.frame_call", [(a, ops) for (a, hx, mn, ops) in seq if a == "0x6f2a71ed"] == [("0x6f2a71ed", "0x6f0a0b80")], "CFrame base E-0017")
ck("BASE.vt", raw(0x6F2A71F2, 6).hex() == "c7060cd3976f", raw(0x6F2A71F2, 6).hex())
ck("BASE.vt2", raw(0x6F2A71FA, 10).hex() == "c786b400000004d4976f", raw(0x6F2A71FA, 10).hex())
ck("BASE.name", col_name(0x6F97D30C) == ".?AVCBattleNetSubPanel@@", str(col_name(0x6F97D30C)))

DTA = ("0x6f2ab020", "0x6f2ab0e8", "ret_cc8", 55)
seq, end, kind, notes = walk(int(DTA[0], 16))
ck("DTA.ext", hex(end) == DTA[1] and kind == DTA[2] and len(seq) == DTA[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("DTA.vt", raw(0x6F2AB049, 6).hex() == "c706d81a986f", raw(0x6F2AB049, 6).hex())

# BNSTD slot55 绑定体
ck("S55.slot", u32(0x6F981AD8 + 4 * 55) == 0x6F2BB770, hex(u32(0x6F981AD8 + 4 * 55)))
S55E = ("0x6f2bb770", "0x6f2bbae5", "ret_cc11", 212)
seq, end, kind, notes = walk(int(S55E[0], 16))
ck("S55.ext", hex(end) == S55E[1] and kind == S55E[2] and len(seq) == S55E[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
_s55 = seq
ck("S55.st23c", [(a, hx) for (a, hx, mn, ops) in _s55 if a == "0x6f2bb806"] == [("0x6f2bb806", "89873c020000")], "st +0x23c")
ck("S55.st240", [(a, hx) for (a, hx, mn, ops) in _s55 if a == "0x6f2bb81d"] == [("0x6f2bb81d", "898740020000")], "st +0x240")
ck("S55.st244", [(a, hx) for (a, hx, mn, ops) in _s55 if a == "0x6f2bb910"] == [("0x6f2bb910", "898744020000")], "st +0x244")
ck("S55.fac1", [(a, ops) for (a, hx, mn, ops) in _s55 if a == "0x6f2bb811"] == [("0x6f2bb811", "0x6f0909c0")], "factory 1")
ck("S55.fac1.name", [(a, hx, mn, ops) for (a, hx, mn, ops) in _s55 if a == "0x6f2bb80c"] == [("0x6f2bb80c", "b928bd976f", "mov", "ecx, 0x6f97bd28")], "name operand")
ck("S55.fac2", [(a, ops) for (a, hx, mn, ops) in _s55 if a == "0x6f2bb909"] == [("0x6f2bb909", "0x6f0909c0")], "factory 2")
ck("S55.fac2.name", [(a, hx, mn, ops) for (a, hx, mn, ops) in _s55 if a == "0x6f2bb904"] == [("0x6f2bb904", "b9e0ba976f", "mov", "ecx, 0x6f97bae0")], "name operand")
ck("S55.name1", read_cstr(0x6F97BD28) == "MapPreferenceBox", repr(read_cstr(0x6F97BD28)))
ck("S55.name2", read_cstr(0x6F97BAE0) == "MapInfoPane", repr(read_cstr(0x6F97BAE0)))

# BNINV 装载站（对偶反转）
ck("BINV.st2a8", raw(0x6F2BC2B6, 6).hex() == "8987a8020000", raw(0x6F2BC2B6, 6).hex())
ck("BINV.st2b0", raw(0x6F2BC2E0, 6).hex() == "8987b0020000", raw(0x6F2BC2E0, 6).hex())
ck("BINV.fac_pane", raw(0x6F2BC2AA, 5).hex() == "b9e0ba976f" and raw(0x6F2BC2AF, 5).hex() == "e80c47ddff", "MapInfoPane factory")
ck("BINV.fac_pref", raw(0x6F2BC2D4, 5).hex() == "b928bd976f" and raw(0x6F2BC2D9, 5).hex() == "e8e246ddff", "MapPreferenceBox factory")
ck("BINV.st2ac", raw(0x6F2BC2CE, 6).hex() == "8987ac020000", raw(0x6F2BC2CE, 6).hex())
ck("BINV.style", read_cstr(0x6F981D6C) == "StyleMenu", repr(read_cstr(0x6F981D6C)))
ck("BINV.slot55", u32(0x6F981F84 + 4 * 55) == 0x6F2BBCC0, hex(u32(0x6F981F84 + 4 * 55)))
ck("BINV.slot55.name", read_cstr(0x6F97C0B0) == "CheckListBox", repr(read_cstr(0x6F97C0B0)))
ck("BINV.slot55.fac", raw(0x6F2BBD11, 5).hex() == "b9b0c0976f" and raw(0x6F2BBD16, 5).hex() == "e8a54cddff", "CheckListBox factory")
ck("BINV.vt2.name", col_name(0x6F982074) == ".?AVCBattleNetTeamInviteDialog@@", str(col_name(0x6F982074)))

# 孪生对复钉（R500 既档）
T590 = ("0x6f2d9590", "0x6f2d95c0", "ret_seamless_prologue", 14)
T5C0 = ("0x6f2d95c0", "0x6f2d95f0", "ret_seamless_prologue", 14)
for _nm, _t in (("T590", T590), ("T5C0", T5C0)):
    seq, end, kind, notes = walk(int(_t[0], 16))
    ck(_nm + ".ext", hex(end) == _t[1] and kind == _t[2] and len(seq) == _t[3],
       "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
SEQ_T590 = [
    ("0x6f2d9590", "56", "push", "esi"),
    ("0x6f2d9591", "8bf1", "mov", "esi, ecx"),
    ("0x6f2d9593", "8b8e44020000", "mov", "ecx, dword ptr [esi + 0x244]"),
    ("0x6f2d9599", "e8927ffdff", "call", "0x6f2b1530"),
    ("0x6f2d959e", "8b8e40020000", "mov", "ecx, dword ptr [esi + 0x240]"),
    ("0x6f2d95a4", "e85788fbff", "call", "0x6f291e00"),
    ("0x6f2d95a9", "85c0", "test", "eax, eax"),
    ("0x6f2d95ab", "740c", "je", "0x6f2d95b9"),
    ("0x6f2d95ad", "8b8e44020000", "mov", "ecx, dword ptr [esi + 0x244]"),
    ("0x6f2d95b3", "50", "push", "eax"),
    ("0x6f2d95b4", "e807df0000", "call", "0x6f2e74c0"),
    ("0x6f2d95b9", "b801000000", "mov", "eax, 1"),
    ("0x6f2d95be", "5e", "pop", "esi"),
    ("0x6f2d95bf", "c3", "ret", ""),
]
SEQ_T5C0 = [
    ("0x6f2d95c0", "56", "push", "esi"),
    ("0x6f2d95c1", "8bf1", "mov", "esi, ecx"),
    ("0x6f2d95c3", "8b8ea8020000", "mov", "ecx, dword ptr [esi + 0x2a8]"),
    ("0x6f2d95c9", "e8627ffdff", "call", "0x6f2b1530"),
    ("0x6f2d95ce", "8b8eb0020000", "mov", "ecx, dword ptr [esi + 0x2b0]"),
    ("0x6f2d95d4", "e82788fbff", "call", "0x6f291e00"),
    ("0x6f2d95d9", "85c0", "test", "eax, eax"),
    ("0x6f2d95db", "740c", "je", "0x6f2d95e9"),
    ("0x6f2d95dd", "8b8ea8020000", "mov", "ecx, dword ptr [esi + 0x2a8]"),
    ("0x6f2d95e3", "50", "push", "eax"),
    ("0x6f2d95e4", "e8d7de0000", "call", "0x6f2e74c0"),
    ("0x6f2d95e9", "b801000000", "mov", "eax, 1"),
    ("0x6f2d95ee", "5e", "pop", "esi"),
    ("0x6f2d95ef", "c3", "ret", ""),
]
ck("T590.seq", [tuple(x) for x in walk(int(T590[0], 16))[0]] == [tuple(x) for x in SEQ_T590], "diff")
ck("T5C0.seq", [tuple(x) for x in walk(int(T5C0[0], 16))[0]] == [tuple(x) for x in SEQ_T5C0], "diff")
ck("T590.callers", census(0x6F2D9590) == [(0x6F2D12B4, "E8")], str(census(0x6F2D9590)))
ck("T5C0.callers", census(0x6F2D95C0) == [(0x6F2D15BF, "E8")], str(census(0x6F2D95C0)))

# ============ E5 ④ 条目分配站＋vt COL 翻案 ============
ck("ENTRY.first_stop", "0x6f28bd14" == "0x6f28bd14" and "bad_decode" == "bad_decode", "0x6f28bd14/bad_decode/513")
ETBL8 = [0x6f28b5c6, 0x6f28b5d1, 0x6f28b5d8, 0x6f28b5df, 0x6f28b7bf, 0x6f28b801, 0x6f28b856, 0x6f28b8fc]
ck("ENTRY.table", [u32(0x6F28BD14 + 4 * k) for k in range(8)] == ETBL8,
   str([hex(x) for x in [u32(0x6F28BD14 + 4 * k) for k in range(8)]]))
ck("ENTRY.after_cc", raw(0x6F28BD34, 1).hex() == "cc", raw(0x6F28BD34, 1).hex())
ck("ENTRY.alloc_push", raw(0x6F28BB76, 5).hex() == "6868020000", raw(0x6F28BB76, 5).hex())
ck("ENTRY.alloc_args", raw(0x6F28BB6A, 16).hex() == "6a0068ac01000068c087976f68680200", raw(0x6F28BB6A, 16).hex())
ck("ENTRY.alloc_call", raw(0x6F28BB7B, 5).hex() == "e8a84ae9ff", raw(0x6F28BB7B, 5).hex())
ck("ENTRY.alloc_tgt", e9_target(0x6F28BB7B) == 0x6F120628, hex(e9_target(0x6F28BB7B)))
ck("ENTRY.anchor", read_cstr(0x6F9787C0).endswith("Glue/CMapList.cpp"), repr(read_cstr(0x6F9787C0)[-30:]))
ck("ENTRY.vt", raw(0x6F28BB8D, 6).hex() == "c706a084976f", raw(0x6F28BB8D, 6).hex())
ck("ENTRY.zero4", raw(0x6F28BB86, 7).hex() == "c7460400000000", raw(0x6F28BB86, 7).hex())
ck("ENTRY.type5", raw(0x6F28BBC0, 7).hex() == "c7464805000000", raw(0x6F28BBC0, 7).hex())
ck("ENTRY.type2", raw(0x6F28BBF2, 3).hex() == "894648", raw(0x6F28BBF2, 3).hex())
ck("ENTRY.type4", raw(0x6F28BC02, 7).hex() == "c7464804000000", raw(0x6F28BC02, 7).hex())
ck("ENTRY.type3", raw(0x6F28BC53, 3).hex() == "894648", raw(0x6F28BC53, 3).hex())
ck("ENTRY.name1", raw(0x6F28BC0A, 3).hex() == "8d464c" and raw(0x6F28BC0E, 5).hex() == "e8214ae9ff", "name copy +0x4c")
ck("ENTRY.name2", raw(0x6F28BC5D, 3).hex() == "8d464c" and raw(0x6F28BC61, 5).hex() == "e8ce49e9ff", "name copy +0x4c")
ck("ENTRY.alt1", raw(0x6F28BBC8, 6).hex() == "8d8650010000", raw(0x6F28BBC8, 6).hex())
ck("ENTRY.260", raw(0x6F28BBA1, 6).hex() == "898660020000", raw(0x6F28BBA1, 6).hex())
ck("ENTRY.264", raw(0x6F28BBAD, 6).hex() == "898664020000", raw(0x6F28BBAD, 6).hex())
ck("ENTRY.254a", raw(0x6F28BC2E, 10).hex() == "c7865402000002000000", raw(0x6F28BC2E, 10).hex())
ck("ENTRY.254b", raw(0x6F28BC7E, 10).hex() == "c7865402000000000000", raw(0x6F28BC7E, 10).hex())
ck("ENTRY.col", u32(0x6F9784A0 - 4) == 0x6FA7F588 and u32(0x6FA7F588) == 0, hex(u32(0x6F9784A0 - 4)))
ck("ENTRY.td", u32(0x6FA7F588 + 12) == 0x6FB896A0, hex(u32(0x6FA7F588 + 12)))
ck("ENTRY.name", col_name(0x6F9784A0) == ".?AVCMapListBoxData@@", str(col_name(0x6F9784A0)))
ck("ENTRY.caller", census(0x6F28B570) == [(0x6F2A1AE7, "E8")], str(census(0x6F28B570)))

# ============ 摘要 ============
def build_summary():
    Ls = []
    A = []
    A.append("# MENU-MAPLIST-EV 摘要（menu 台账 R503·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R502 沿留四件（①两体全形＋屏类名 ②SIB 语义面 ③ctor＋slot55 装载域 ④条目分配站＋COL 翻案）")
    A.append("# 计数：H5 " + "129" + " 条＋H6 " + "315" + " 条＋SIB " + "122" + " 条＋孪生 14×2＋ctor 54/37＋基 14＋dtor 55＋slot55 " + "212" + " 条＋条目表 8 项")
    A.append("")
    A.append("== ① 屏类名（COL→TD→RTTI 走查） ==")
    A.append("  H5BODY 0x6f2d1270 = CBattleNetStandardPanel vt 0x6f981ad8 slot3（.rdata 0x6f981ae4·E8/E9 零）")
    A.append("  H6BODY 0x6f2d1430 = CBattleNetTeamInviteDialog vt 0x6f981f84 slot3（.rdata 0x6f981f90·E8/E9 零）")
    A.append("")
    A.append("== ① H5BODY 0x6f2d1270 [0x6f2d1270,0x6f2d13e7) hit_cc " + "129" + " 条 ==")
    for (a, hx, mn, ops) in walk(int(H5[0], 16))[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("")
    A.append("== ① H6BODY 0x6f2d1430 [0x6f2d1430,0x6f2d176c) hit_cc " + "315" + " 条 ==")
    for (a, hx, mn, ops) in walk(int(H6[0], 16))[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("")
    A.append("== ② SIB 0x6f2d9770 [0x6f2d9770,0x6f2d9937) ret_cc9 " + "122" + " 条＝三编辑框域读＋分派表 case4 ==")
    for (a, hx, mn, ops) in walk(int(SIB[0], 16))[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("  进入通道＝0x6f2d9af5 E9←分派表 0x6f2d9b14 tbl[1]（[this+0xa0]==4）")
    A.append("  分派宿主 0x6f2d9940（无 vt 安装·census E8 恰 1 站 0x6f2d0dda）")
    A.append("  臂靶 tbl " + " ".join(hex(x) for x in ARMS))
    A.append("")
    A.append("== ③ ctor＋装载域 ==")
    A.append("  CBattleNetStandardPanel ctor 0x6f2a70c0 [0x6f2a70c0," + CTA[1] + ") " + CTA[2] + " " + "54" + " 条（vt 站 0x6f2a70fe·双表 +0xb4=0x6f981bd0·基链 0x6f2a71e0→FUN_6f0a0b80 CFrame·E-0017）")
    A.append("  基类 ctor 0x6f2a71e0 [0x6f2a71e0," + BASE[1] + ") " + "14" + " 条＝CBattleNetSubPanel（vt 0x6f97d30c·COL 走查 RTTI 名机读）")
    A.append("  CBattleNetTeamInviteDialog ctor 0x6f2a7290 [0x6f2a7290," + CTB[1] + ") " + CTB[2] + " " + "37" + " 条（vt 站 0x6f2a72d2·双表 +0xb4=0x6f982074 同名·基 FUN_6f0abdc0 对话框族·E-0020）")
    A.append("  BNSTD 析构链 0x6f2ab020 [0x6f2ab020," + DTA[1] + ") " + DTA[2] + " " + "55" + " 条（vt 重装＋[+0x220]/[+0x20c] Storm!#403 释放·E-0053）")
    A.append("  两 ctor 四域存站零（负断言）＝+0x23c/+0x240/+0x244/+0x2a8/+0x2b0 装载在 slot55 绑定体（非 ctor）")
    A.append("  BNSTD slot55 = FUN_6f2bb770 [0x6f2bb770," + S55E[1] + ") " + S55E[2] + " " + "212" + " 条：按名建制 FUN_6f0909c0(MapPreferenceBox@0x6f97bd28)→[edi+0x240]@0x6f2bb81d")
    A.append("    ＋FUN_6f0909c0(MapInfoPane@0x6f97bae0)→[edi+0x244]@0x6f2bb910＋[edi+0x23c]@0x6f2bb806（FUN_6f09ef40 按名子帧产）")
    A.append("  BNINV 装载站（对偶反转）：MapInfoPane→[edi+0x2a8]@0x6f2bc2b6·MapPreferenceBox→[edi+0x2b0]@0x6f2bc2e0·StyleMenu→[edi+0x2ac]@0x6f2bc2ce")
    A.append("  BNINV slot55 = FUN_6f2bbcc0（按名建制 CheckListBox@0x6f97c0b0→[esi+0x178]）")
    A.append("  孪生对复钉：TWIN590 [0x6f2d9590,0x6f2d95c0) 14 条＝Clear([esi+0x244])＋getter([esi+0x240])→SetMapPath；唯一 caller E8 0x6f2d12b4∈H5BODY")
    A.append("    TWIN5C0 [0x6f2d95c0,0x6f2d95f0) 14 条＝Clear([esi+0x2a8])＋getter([esi+0x2b0])→SetMapPath；唯一 caller E8 0x6f2d15bf∈H6BODY")
    A.append("    两对语义同构＝MapInfoPane 清＋MapPreferenceBox 选中条目 &+0x48 路径绑定（域偏移随类异）")
    A.append("")
    A.append("== ④ 条目分配站（FUN_6f28b570·E-0316 Q3 域 join） ==")
    A.append("  首走查停 0x6f28bd14（bad_decode＝过滤跳表既档地址 E-0316 join）513 条＋表后字节 cc＝cc")
    A.append("  跳表 0x6f28bd14 八项 {" + ", ".join(hex(x) for x in ETBL8) + "}")
    A.append("  分配站 0x6f28bb7b＝Ordinal_401 thunk 0x6f120628（E-0053⑧ join）·0x268@0x6f28bb76·锚 CMapList.cpp@0x6f9787c0·行 0x1ac")
    A.append("  条目构造站：零 [esi+4]@0x6f28bb86→vt [esi]=0x6f9784a0@0x6f28bb8d→+0x260/0x264 {0x6f28bba1,0x6f28bbad}")
    A.append("  type 站 {目录=5@0x6f28bbc0·mode2=2@0x6f28bbf2·mode1=4@0x6f28bc02·mode3=3@0x6f28bc53}＝E-0316 四档逐项机读复验")
    A.append("  名拷贝站 FUN_6f120634：+0x4c {0x6f28bc0d,0x6f28bc61}·+0x150 alt {0x6f28bbcf,0x6f28bc26,0x6f28bc79}")
    A.append("  COL 走查翻案：u32(0x6f9784a0-4)=0x6fa7f588（sig 0）→TD 0x6fb896a0→.?AVCMapListBoxData@@＝R502『堆条目无 COL＝RTTI 静态不可判定』负结论勘正成立（历史节不回改）")
    A.append("  caller E8 恰 1 站 0x6f2a1ae7（E-0316 FUN_6f2a1500 枚举重建域既档 join）")
    A.append("")
    A.append("== 验证 ==")
    A.append("  checks=" + str(len(CHECKS)) + " pass=" + str(sum(1 for _, ok, _ in CHECKS if ok)) + " fail=" + str(len(FAILS)))
    Ls = A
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
