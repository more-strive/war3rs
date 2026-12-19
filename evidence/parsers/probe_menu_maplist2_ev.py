# probe_menu_maplist2_ev.py -- MENU-MAPLIST2-EV（menu 台账 R504）零桥 capstone PE 直读取证探针
#   面：R503 沿留五件＝①SIB 模式分派体 0x6f2d9ae0 真身与类归属（CBattleNetMain slot3 case16 事件 0x10
#     OKButton 入口·E-0118 既档 join＋slot3 全表 20 项机读）②0x6f2bf8f6/0x6f2bf950 宿主定谳
#     （CSinglePlayerMenu::slot55＝R503 沿留「BNINV teardown 域」假设机读推翻）③装载体 0x6f2bbe90
#     ＝CBattleNetTeamPanel::slot55（R503「BNINV 装载站」读法精化）④分派表 case3/5/6/7 臂 own-body
#     全形（case3＝E-0340 帐户错误键选择体既档引用＋机读复钉）⑤H5/H6 callee join 全表（落档文字）。
#   勘正两笔（R503 历史节不回改）＝ⅰ R503「分派宿主 0x6f2d9940·[ecx+0xa0]」读法＝0x6f2d9940 为独立
#     case1 体（NewAccountButton·ret+cc3 与分派体隔离）·真模式分派体＝0x6f2d9ae0·模式域＝[ecx+0x2a0]；
#     ⅱ 0x6f2d9ae0 唯一 E8 入口＝0x6f2d0e16∈CBattleNetMain::slot3 case16 臂（非 0x6f2d19f6）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-maplist-ev-r504/build_probe.py
#   机械产出·零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist2_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist2-ev.txt"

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

# ============ E1 ① CBattleNetMain slot3 全表＋模式分派体真身 ============
S3 = ("0x6f2d0db0", "0x6f2d1004", "hit_cc", 207)
seq, end, kind, notes = walk(int(S3[0], 16))
ck("S3.ext", hex(end) == S3[1] and kind == S3[2] and len(seq) == S3[3],
   "end=%s kind=%s n=%d want %s/%s/%d" % (hex(end), kind, len(seq), S3[1], S3[2], S3[3]))
ck("S3.head", raw(int(S3[0], 16), 6).hex() == "558bec8b4508", raw(int(S3[0], 16), 6).hex())
ck("S3.install", find_dword_refs(0x6F2D0DB0) == [(0x6F9809F0, ".rdata")],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F2D0DB0)]))
ck("S3.slot", vt_slot_info(0x6F9809F0) == (0x6F9809E4, 3), str(vt_slot_info(0x6F9809F0)))
ck("S3.name", col_name(0x6F9809E4) == ".?AVCBattleNetMain@@", str(col_name(0x6F9809E4)))
ck("S3.jt", raw(0x6F2D0DC5, 7).hex() == "ff248d04102d6f", raw(0x6F2D0DC5, 7).hex())
S3_TBL = [0x6f2d0dcc, 0x6f2d0dd8, 0x6f2d0dfc, 0x6f2d0de4, 0x6f2d0df0, 0x6f2d0e08, 0x6f2d0e82, 0x6f2d0e5e, 0x6f2d0e6a, 0x6f2d0e76, 0x6f2d0e8f, 0x6f2d0e9c, 0x6f2d0e45, 0x6f2d0e51, 0x6f2d0e2c, 0x6f2d0e39, 0x6f2d0e14, 0x6f2d0e20, 0x6f2d0ea9, 0x6f2d0eb6]
_live_tbl = [u32(0x6F2D1004 + 4 * k) for k in range(20)]
ck("S3.table", _live_tbl == S3_TBL, str([hex(x) for x in _live_tbl]))
ck("S3.case1arm", raw(0x6F2D0DD8, 8).hex() == "8bcee8618b00005e", raw(0x6F2D0DD8, 8).hex())
ck("S3.case16arm", raw(0x6F2D0E14, 9).hex() == "8bcee8c58c00005e5d", raw(0x6F2D0E14, 9).hex())

# 臂→handler 全表机读（地址序臂界归属）
ENT = S3_TBL
BOUND = sorted((e, k) for k, e in enumerate(ENT))
ARM_CALLS = {}
_va = 0x6F2D0DB0
_cur = None
while _va < 0x6F2D1004:
    _b = raw(_va, 16)
    if _b is None:
        break
    if _b[0] == 0xCC:
        _va += 1
        continue
    try:
        _ins = next(MD.disasm(_b, _va))
    except StopIteration:
        _va += 1
        continue
    for (_e, _k) in BOUND:
        if _va == _e:
            _cur = _k
    if _ins.mnemonic == "call" and _ins.op_str.startswith("0x"):
        ARM_CALLS[_cur] = int(_ins.op_str, 16)
    _va += _ins.size
ARM_EXPECT = {0: 0x6f2dca70, 1: 0x6f2d9940, 2: 0x6f2d9d30, 3: 0x6f2c9100, 4: 0x6f2c90a0, 5: 0x6f2dc710, 6: 0x6f2d9160, 7: 0x6f2dcaf0, 8: 0x6f2dca90, 9: 0x6f2dcad0, 10: 0x6f2ccc30, 11: 0x6f2c8e90, 12: 0x6f2ce290, 13: 0x6f2cb1a0, 14: 0x6f2cf640, 15: 0x6f2cf880, 16: 0x6f2d9ae0, 17: 0x6f2c8b10, 18: 0x6f2c8370, 19: 0x6f2e6520}
ck("S3.armmap", ARM_CALLS == ARM_EXPECT, str({k: hex(v) for k, v in sorted(ARM_CALLS.items())}))
E11 = {0: 0x6f2dca70, 1: 0x6f2d9940, 2: 0x6f2d9d30, 3: 0x6f2c9100, 4: 0x6f2c90a0, 5: 0x6f2dc710,
       6: 0x6f2d9160, 7: 0x6f2dcaf0, 8: 0x6f2dca90, 9: 0x6f2dcad0, 10: 0x6f2ccc30, 11: 0x6f2c8e90,
       12: 0x6f2ce290, 13: 0x6f2cb1a0, 14: 0x6f2cf640}
ck("S3.e11join", all(ARM_CALLS.get(k) == v for k, v in E11.items()),
   str([(k, ARM_CALLS.get(k)) for k in E11]))

# case1 handler 独立体（勘正ⅰ前半）
CT1 = ("0x6f2d9940", "0x6f2d996d", "ret_cc3", 12)
seq, end, kind, notes = walk(int(CT1[0], 16))
ck("CT1.ext", hex(end) == CT1[1] and kind == CT1[2] and len(seq) == CT1[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("CT1.field", raw(0x6F2D9945, 7).hex() == "c786e001000001", raw(0x6F2D9945, 7).hex())
ck("CT1.pad", raw(0x6F2D996D, 3).hex() == "cccccc", raw(0x6F2D996D, 3).hex())
ck("CT1.census", census(0x6F2D9940) == [(0x6F2D0DDA, "E8")], str(census(0x6F2D9940)))

# 模式分派体独立（勘正ⅰ后半＋ⅱ）
ck("DISP.seam", raw(0x6F2D9ADC, 4).hex() == "cccccccc", raw(0x6F2D9ADC, 4).hex())
DISPSEQ = walk(0x6F2D9AE0)[0]
ck("DISP.head", raw(0x6F2D9AE0, 21).hex() == "8b81a002000083c0fd83f8047720ff2485149b2d6f", raw(0x6F2D9AE0, 21).hex())
ck("DISP.field2a0", DISPSEQ[0][3] == "eax, dword ptr [ecx + 0x2a0]", DISPSEQ[0][3])
ck("DISP.census", census(0x6F2D9AE0) == [(0x6F2D0E16, "E8")], str(census(0x6F2D9AE0)))
ck("DISP.e8bytes", raw(0x6F2D0E16, 5).hex() == "e8c58c0000", raw(0x6F2D0E16, 5).hex())
DISP_TBL = [0x6f2d9afa, 0x6f2d9af5, 0x6f2d9b09, 0x6f2d9aff, 0x6f2d9b04]
ck("DISP.table", [u32(0x6F2D9B14 + 4 * k) for k in range(5)] == DISP_TBL,
   str([hex(x) for x in [u32(0x6F2D9B14 + 4 * k) for k in range(5)]]))
ck("DISP.default", raw(0x6F2D9B0E, 6).hex() == "b801000000c3", raw(0x6F2D9B0E, 6).hex())

# ============ E2 ④ 五臂 own-body（case3＝E-0340 既档引用＋复钉） ============
C3 = ("0x6f2c8880", "0x6f2c8ab6", "ret_cc10", 143)
C5 = ("0x6f2cf240", "0x6f2cf3b7", "ret_cc9", 102)
C6 = ("0x6f2c8540", "0x6f2c8801", "ret_cc15", 178)
C7 = ("0x6f2d9b80", "0x6f2d9d30", "ret_seamless_prologue", 119)
for _nm, _t, _cs in (("C3", C3, (0x6F2D9AFA, "E9")), ("C5", C5, (0x6F2D9B09, "E9")),
                     ("C6", C6, (0x6F2D9AFF, "E9")), ("C7", C7, (0x6F2D9B04, "E9"))):
    seq, end, kind, notes = walk(int(_t[0], 16))
    ck(_nm + ".ext", hex(end) == _t[1] and kind == _t[2] and len(seq) == _t[3],
       "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
    ck(_nm + ".head", raw(int(_t[0], 16), 4).hex() == "558bec81", raw(int(_t[0], 16), 4).hex())
    ck(_nm + ".census", census(int(_t[0], 16)) == [_cs], str(census(int(_t[0], 16))))
    ck(_nm + ".refs", find_dword_refs(int(_t[0], 16)) == [], str(find_dword_refs(int(_t[0], 16))))
SEQ_C3 = [
    ("0x6f2c8880", "55", "push", "ebp"),
    ("0x6f2c8881", "8bec", "mov", "ebp, esp"),
    ("0x6f2c8883", "81ec0c020000", "sub", "esp, 0x20c"),
    ("0x6f2c8889", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f2c888e", "33c5", "xor", "eax, ebp"),
    ("0x6f2c8890", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f2c8893", "53", "push", "ebx"),
    ("0x6f2c8894", "56", "push", "esi"),
    ("0x6f2c8895", "57", "push", "edi"),
    ("0x6f2c8896", "8bf9", "mov", "edi, ecx"),
    ("0x6f2c8898", "8b8f50020000", "mov", "ecx, dword ptr [edi + 0x250]"),
    ("0x6f2c889e", "e84d65deff", "call", "0x6f0aedf0"),
    ("0x6f2c88a3", "8b8f54020000", "mov", "ecx, dword ptr [edi + 0x254]"),
    ("0x6f2c88a9", "8bf0", "mov", "esi, eax"),
    ("0x6f2c88ab", "e84065deff", "call", "0x6f0aedf0"),
    ("0x6f2c88b0", "8b8f58020000", "mov", "ecx, dword ptr [edi + 0x258]"),
    ("0x6f2c88b6", "8985f8fdffff", "mov", "dword ptr [ebp - 0x208], eax"),
    ("0x6f2c88bc", "e82f65deff", "call", "0x6f0aedf0"),
    ("0x6f2c88c1", "8b8f5c020000", "mov", "ecx, dword ptr [edi + 0x25c]"),
    ("0x6f2c88c7", "8bd8", "mov", "ebx, eax"),
    ("0x6f2c88c9", "e82265deff", "call", "0x6f0aedf0"),
    ("0x6f2c88ce", "85f6", "test", "esi, esi"),
    ("0x6f2c88d0", "0f8490010000", "je", "0x6f2c8a66"),
    ("0x6f2c88d6", "803e00", "cmp", "byte ptr [esi], 0"),
    ("0x6f2c88d9", "0f8487010000", "je", "0x6f2c8a66"),
    ("0x6f2c88df", "8b8df8fdffff", "mov", "ecx, dword ptr [ebp - 0x208]"),
    ("0x6f2c88e5", "85c9", "test", "ecx, ecx"),
    ("0x6f2c88e7", "0f845c010000", "je", "0x6f2c8a49"),
    ("0x6f2c88ed", "803900", "cmp", "byte ptr [ecx], 0"),
    ("0x6f2c88f0", "0f8453010000", "je", "0x6f2c8a49"),
    ("0x6f2c88f6", "85db", "test", "ebx, ebx"),
    ("0x6f2c88f8", "0f842e010000", "je", "0x6f2c8a2c"),
    ("0x6f2c88fe", "803b00", "cmp", "byte ptr [ebx], 0"),
    ("0x6f2c8901", "0f8425010000", "je", "0x6f2c8a2c"),
    ("0x6f2c8907", "85c0", "test", "eax, eax"),
    ("0x6f2c8909", "0f8400010000", "je", "0x6f2c8a0f"),
    ("0x6f2c890f", "803800", "cmp", "byte ptr [eax], 0"),
    ("0x6f2c8912", "0f84f7000000", "je", "0x6f2c8a0f"),
    ("0x6f2c8918", "68ffffff7f", "push", "0x7fffffff"),
    ("0x6f2c891d", "50", "push", "eax"),
    ("0x6f2c891e", "53", "push", "ebx"),
    ("0x6f2c891f", "e85e7de5ff", "call", "0x6f120682"),
    ("0x6f2c8924", "85c0", "test", "eax, eax"),
    ("0x6f2c8926", "7444", "je", "0x6f2c896c"),
    ("0x6f2c8928", "b9d00c986f", "mov", "ecx, 0x6f980cd0"),
    ("0x6f2c892d", "6800020000", "push", "0x200"),
    ("0x6f2c8932", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8938", "e8c381dcff", "call", "0x6f090b00"),
    ("0x6f2c893d", "8b8f58020000", "mov", "ecx, dword ptr [edi + 0x258]"),
    ("0x6f2c8943", "6a01", "push", "1"),
    ("0x6f2c8945", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c894a", "e8017bdeff", "call", "0x6f0b0450"),
    ("0x6f2c894f", "8b8f5c020000", "mov", "ecx, dword ptr [edi + 0x25c]"),
    ("0x6f2c8955", "6a01", "push", "1"),
    ("0x6f2c8957", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c895c", "e8ef7adeff", "call", "0x6f0b0450"),
    ("0x6f2c8961", "8b8758020000", "mov", "eax, dword ptr [edi + 0x258]"),
    ("0x6f2c8967", "e915010000", "jmp", "0x6f2c8a81"),
    ("0x6f2c896c", "68ffffff7f", "push", "0x7fffffff"),
    ("0x6f2c8971", "53", "push", "ebx"),
    ("0x6f2c8972", "56", "push", "esi"),
    ("0x6f2c8973", "e80a7de5ff", "call", "0x6f120682"),
    ("0x6f2c8978", "85c0", "test", "eax, eax"),
    ("0x6f2c897a", "7507", "jne", "0x6f2c8983"),
    ("0x6f2c897c", "b9f00c986f", "mov", "ecx, 0x6f980cf0"),
    ("0x6f2c8981", "ebaa", "jmp", "0x6f2c892d"),
    ("0x6f2c8983", "53", "push", "ebx"),
    ("0x6f2c8984", "e8597de5ff", "call", "0x6f1206e2"),
    ("0x6f2c8989", "83f803", "cmp", "eax, 3"),
    ("0x6f2c898c", "7307", "jae", "0x6f2c8995"),
    ("0x6f2c898e", "b9100d986f", "mov", "ecx, 0x6f980d10"),
    ("0x6f2c8993", "eb98", "jmp", "0x6f2c892d"),
    ("0x6f2c8995", "8d8fec010000", "lea", "ecx, [edi + 0x1ec]"),
    ("0x6f2c899b", "e870854f00", "call", "0x6f7c0f10"),
    ("0x6f2c89a0", "6a00", "push", "0"),
    ("0x6f2c89a2", "8d8fec010000", "lea", "ecx, [edi + 0x1ec]"),
    ("0x6f2c89a8", "e873824f00", "call", "0x6f7c0c20"),
    ("0x6f2c89ad", "6a00", "push", "0"),
    ("0x6f2c89af", "57", "push", "edi"),
    ("0x6f2c89b0", "ba0b000000", "mov", "edx, 0xb"),
    ("0x6f2c89b5", "b9cc000940", "mov", "ecx, 0x400900cc"),
    ("0x6f2c89ba", "e8e1630400", "call", "0x6f30eda0"),
    ("0x6f2c89bf", "53", "push", "ebx"),
    ("0x6f2c89c0", "ffb5f8fdffff", "push", "dword ptr [ebp - 0x208]"),
    ("0x6f2c89c6", "e8c54f0400", "call", "0x6f30d990"),
    ("0x6f2c89cb", "8bd6", "mov", "edx, esi"),
    ("0x6f2c89cd", "8bc8", "mov", "ecx, eax"),
    ("0x6f2c89cf", "e8fc7a4c00", "call", "0x6f7904d0"),
    ("0x6f2c89d4", "8b8f54020000", "mov", "ecx, dword ptr [edi + 0x254]"),
    ("0x6f2c89da", "6a01", "push", "1"),
    ("0x6f2c89dc", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c89e1", "e86a7adeff", "call", "0x6f0b0450"),
    ("0x6f2c89e6", "8b8f58020000", "mov", "ecx, dword ptr [edi + 0x258]"),
    ("0x6f2c89ec", "6a01", "push", "1"),
    ("0x6f2c89ee", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c89f3", "e8587adeff", "call", "0x6f0b0450"),
    ("0x6f2c89f8", "8b8f5c020000", "mov", "ecx, dword ptr [edi + 0x25c]"),
    ("0x6f2c89fe", "6a01", "push", "1"),
    ("0x6f2c8a00", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c8a05", "e8467adeff", "call", "0x6f0b0450"),
    ("0x6f2c8a0a", "e991000000", "jmp", "0x6f2c8aa0"),
    ("0x6f2c8a0f", "6800020000", "push", "0x200"),
    ("0x6f2c8a14", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8a1a", "b9b40c986f", "mov", "ecx, 0x6f980cb4"),
    ("0x6f2c8a1f", "e8dc80dcff", "call", "0x6f090b00"),
    ("0x6f2c8a24", "8b875c020000", "mov", "eax, dword ptr [edi + 0x25c]"),
    ("0x6f2c8a2a", "eb55", "jmp", "0x6f2c8a81"),
    ("0x6f2c8a2c", "6800020000", "push", "0x200"),
    ("0x6f2c8a31", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8a37", "b99c0c986f", "mov", "ecx, 0x6f980c9c"),
    ("0x6f2c8a3c", "e8bf80dcff", "call", "0x6f090b00"),
    ("0x6f2c8a41", "8b8758020000", "mov", "eax, dword ptr [edi + 0x258]"),
    ("0x6f2c8a47", "eb38", "jmp", "0x6f2c8a81"),
    ("0x6f2c8a49", "6800020000", "push", "0x200"),
    ("0x6f2c8a4e", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8a54", "b9800c986f", "mov", "ecx, 0x6f980c80"),
    ("0x6f2c8a59", "e8a280dcff", "call", "0x6f090b00"),
    ("0x6f2c8a5e", "8b8754020000", "mov", "eax, dword ptr [edi + 0x254]"),
    ("0x6f2c8a64", "eb1b", "jmp", "0x6f2c8a81"),
    ("0x6f2c8a66", "6800020000", "push", "0x200"),
    ("0x6f2c8a6b", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8a71", "b9c40b986f", "mov", "ecx, 0x6f980bc4"),
    ("0x6f2c8a76", "e88580dcff", "call", "0x6f090b00"),
    ("0x6f2c8a7b", "8b8750020000", "mov", "eax, dword ptr [edi + 0x250]"),
    ("0x6f2c8a81", "6a01", "push", "1"),
    ("0x6f2c8a83", "6a04", "push", "4"),
    ("0x6f2c8a85", "6a00", "push", "0"),
    ("0x6f2c8a87", "57", "push", "edi"),
    ("0x6f2c8a88", "6a0c", "push", "0xc"),
    ("0x6f2c8a8a", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8a90", "8987d0010000", "mov", "dword ptr [edi + 0x1d0], eax"),
    ("0x6f2c8a96", "b901000000", "mov", "ecx, 1"),
    ("0x6f2c8a9b", "e8505efdff", "call", "0x6f29e8f0"),
    ("0x6f2c8aa0", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"),
    ("0x6f2c8aa3", "b801000000", "mov", "eax, 1"),
    ("0x6f2c8aa8", "5f", "pop", "edi"),
    ("0x6f2c8aa9", "5e", "pop", "esi"),
    ("0x6f2c8aaa", "33cd", "xor", "ecx, ebp"),
    ("0x6f2c8aac", "5b", "pop", "ebx"),
    ("0x6f2c8aad", "e873864a00", "call", "0x6f771125"),
    ("0x6f2c8ab2", "8be5", "mov", "esp, ebp"),
    ("0x6f2c8ab4", "5d", "pop", "ebp"),
    ("0x6f2c8ab5", "c3", "ret", ""),
]
SEQ_C5 = [
    ("0x6f2cf240", "55", "push", "ebp"),
    ("0x6f2cf241", "8bec", "mov", "ebp, esp"),
    ("0x6f2cf243", "81ec04020000", "sub", "esp, 0x204"),
    ("0x6f2cf249", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f2cf24e", "33c5", "xor", "eax, ebp"),
    ("0x6f2cf250", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f2cf253", "53", "push", "ebx"),
    ("0x6f2cf254", "56", "push", "esi"),
    ("0x6f2cf255", "8bf1", "mov", "esi, ecx"),
    ("0x6f2cf257", "57", "push", "edi"),
    ("0x6f2cf258", "8b8e84020000", "mov", "ecx, dword ptr [esi + 0x284]"),
    ("0x6f2cf25e", "e88dfbddff", "call", "0x6f0aedf0"),
    ("0x6f2cf263", "8b8e88020000", "mov", "ecx, dword ptr [esi + 0x288]"),
    ("0x6f2cf269", "8bf8", "mov", "edi, eax"),
    ("0x6f2cf26b", "e880fbddff", "call", "0x6f0aedf0"),
    ("0x6f2cf270", "8bd8", "mov", "ebx, eax"),
    ("0x6f2cf272", "85ff", "test", "edi, edi"),
    ("0x6f2cf274", "0f84ed000000", "je", "0x6f2cf367"),
    ("0x6f2cf27a", "803f00", "cmp", "byte ptr [edi], 0"),
    ("0x6f2cf27d", "0f84e4000000", "je", "0x6f2cf367"),
    ("0x6f2cf283", "85db", "test", "ebx, ebx"),
    ("0x6f2cf285", "0f84bf000000", "je", "0x6f2cf34a"),
    ("0x6f2cf28b", "803b00", "cmp", "byte ptr [ebx], 0"),
    ("0x6f2cf28e", "0f84b6000000", "je", "0x6f2cf34a"),
    ("0x6f2cf294", "57", "push", "edi"),
    ("0x6f2cf295", "8bce", "mov", "ecx, esi"),
    ("0x6f2cf297", "e8744effff", "call", "0x6f2c4110"),
    ("0x6f2cf29c", "85c0", "test", "eax, eax"),
    ("0x6f2cf29e", "750a", "jne", "0x6f2cf2aa"),
    ("0x6f2cf2a0", "b9700d986f", "mov", "ecx, 0x6f980d70"),
    ("0x6f2cf2a5", "e9c2000000", "jmp", "0x6f2cf36c"),
    ("0x6f2cf2aa", "68ffffff7f", "push", "0x7fffffff"),
    ("0x6f2cf2af", "53", "push", "ebx"),
    ("0x6f2cf2b0", "57", "push", "edi"),
    ("0x6f2cf2b1", "e8cc13e5ff", "call", "0x6f120682"),
    ("0x6f2cf2b6", "85c0", "test", "eax, eax"),
    ("0x6f2cf2b8", "740a", "je", "0x6f2cf2c4"),
    ("0x6f2cf2ba", "b9e80d986f", "mov", "ecx, 0x6f980de8"),
    ("0x6f2cf2bf", "e9a8000000", "jmp", "0x6f2cf36c"),
    ("0x6f2cf2c4", "e8c7e60300", "call", "0x6f30d990"),
    ("0x6f2cf2c9", "8bd7", "mov", "edx, edi"),
    ("0x6f2cf2cb", "8bc8", "mov", "ecx, eax"),
    ("0x6f2cf2cd", "e87e104c00", "call", "0x6f790350"),
    ("0x6f2cf2d2", "8bf8", "mov", "edi, eax"),
    ("0x6f2cf2d4", "8bcf", "mov", "ecx, edi"),
    ("0x6f2cf2d6", "49", "dec", "ecx"),
    ("0x6f2cf2d7", "741f", "je", "0x6f2cf2f8"),
    ("0x6f2cf2d9", "83e923", "sub", "ecx, 0x23"),
    ("0x6f2cf2dc", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2cf2e2", "6800020000", "push", "0x200"),
    ("0x6f2cf2e7", "b91857976f", "mov", "ecx, 0x6f975718"),
    ("0x6f2cf2ec", "7505", "jne", "0x6f2cf2f3"),
    ("0x6f2cf2ee", "b954e6976f", "mov", "ecx, 0x6f97e654"),
    ("0x6f2cf2f3", "e80818dcff", "call", "0x6f090b00"),
    ("0x6f2cf2f8", "8b8e84020000", "mov", "ecx, dword ptr [esi + 0x284]"),
    ("0x6f2cf2fe", "6a01", "push", "1"),
    ("0x6f2cf300", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2cf305", "c786dc01000001000000", "mov", "dword ptr [esi + 0x1dc], 1"),
    ("0x6f2cf30f", "e83c11deff", "call", "0x6f0b0450"),
    ("0x6f2cf314", "8b8e88020000", "mov", "ecx, dword ptr [esi + 0x288]"),
    ("0x6f2cf31a", "6a01", "push", "1"),
    ("0x6f2cf31c", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2cf321", "e82a11deff", "call", "0x6f0b0450"),
    ("0x6f2cf326", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2cf32c", "83ff01", "cmp", "edi, 1"),
    ("0x6f2cf32f", "755d", "jne", "0x6f2cf38e"),
    ("0x6f2cf331", "6800020000", "push", "0x200"),
    ("0x6f2cf336", "b9000e986f", "mov", "ecx, 0x6f980e00"),
    ("0x6f2cf33b", "e8c017dcff", "call", "0x6f090b00"),
    ("0x6f2cf340", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2cf346", "33c9", "xor", "ecx, ecx"),
    ("0x6f2cf348", "eb49", "jmp", "0x6f2cf393"),
    ("0x6f2cf34a", "6800020000", "push", "0x200"),
    ("0x6f2cf34f", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2cf355", "b9d00d986f", "mov", "ecx, 0x6f980dd0"),
    ("0x6f2cf35a", "e8a117dcff", "call", "0x6f090b00"),
    ("0x6f2cf35f", "8b8688020000", "mov", "eax, dword ptr [esi + 0x288]"),
    ("0x6f2cf365", "eb1b", "jmp", "0x6f2cf382"),
    ("0x6f2cf367", "b9bc0d986f", "mov", "ecx, 0x6f980dbc"),
    ("0x6f2cf36c", "6800020000", "push", "0x200"),
    ("0x6f2cf371", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2cf377", "e88417dcff", "call", "0x6f090b00"),
    ("0x6f2cf37c", "8b8684020000", "mov", "eax, dword ptr [esi + 0x284]"),
    ("0x6f2cf382", "8986d0010000", "mov", "dword ptr [esi + 0x1d0], eax"),
    ("0x6f2cf388", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2cf38e", "b901000000", "mov", "ecx, 1"),
    ("0x6f2cf393", "6a01", "push", "1"),
    ("0x6f2cf395", "6a04", "push", "4"),
    ("0x6f2cf397", "6a00", "push", "0"),
    ("0x6f2cf399", "56", "push", "esi"),
    ("0x6f2cf39a", "6a0c", "push", "0xc"),
    ("0x6f2cf39c", "e84ff5fcff", "call", "0x6f29e8f0"),
    ("0x6f2cf3a1", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"),
    ("0x6f2cf3a4", "b801000000", "mov", "eax, 1"),
    ("0x6f2cf3a9", "5f", "pop", "edi"),
    ("0x6f2cf3aa", "5e", "pop", "esi"),
    ("0x6f2cf3ab", "33cd", "xor", "ecx, ebp"),
    ("0x6f2cf3ad", "5b", "pop", "ebx"),
    ("0x6f2cf3ae", "e8721d4a00", "call", "0x6f771125"),
    ("0x6f2cf3b3", "8be5", "mov", "esp, ebp"),
    ("0x6f2cf3b5", "5d", "pop", "ebp"),
    ("0x6f2cf3b6", "c3", "ret", ""),
]
SEQ_C6 = [
    ("0x6f2c8540", "55", "push", "ebp"),
    ("0x6f2c8541", "8bec", "mov", "ebp, esp"),
    ("0x6f2c8543", "81ec0c020000", "sub", "esp, 0x20c"),
    ("0x6f2c8549", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f2c854e", "33c5", "xor", "eax, ebp"),
    ("0x6f2c8550", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f2c8553", "53", "push", "ebx"),
    ("0x6f2c8554", "56", "push", "esi"),
    ("0x6f2c8555", "8bf1", "mov", "esi, ecx"),
    ("0x6f2c8557", "57", "push", "edi"),
    ("0x6f2c8558", "8b8e64020000", "mov", "ecx, dword ptr [esi + 0x264]"),
    ("0x6f2c855e", "e88d68deff", "call", "0x6f0aedf0"),
    ("0x6f2c8563", "8b8e68020000", "mov", "ecx, dword ptr [esi + 0x268]"),
    ("0x6f2c8569", "8985f8fdffff", "mov", "dword ptr [ebp - 0x208], eax"),
    ("0x6f2c856f", "e87c68deff", "call", "0x6f0aedf0"),
    ("0x6f2c8574", "8b8e6c020000", "mov", "ecx, dword ptr [esi + 0x26c]"),
    ("0x6f2c857a", "8bd8", "mov", "ebx, eax"),
    ("0x6f2c857c", "e86f68deff", "call", "0x6f0aedf0"),
    ("0x6f2c8581", "8b8e70020000", "mov", "ecx, dword ptr [esi + 0x270]"),
    ("0x6f2c8587", "8bf8", "mov", "edi, eax"),
    ("0x6f2c8589", "e86268deff", "call", "0x6f0aedf0"),
    ("0x6f2c858e", "8b8df8fdffff", "mov", "ecx, dword ptr [ebp - 0x208]"),
    ("0x6f2c8594", "8985f4fdffff", "mov", "dword ptr [ebp - 0x20c], eax"),
    ("0x6f2c859a", "85c9", "test", "ecx, ecx"),
    ("0x6f2c859c", "0f840f020000", "je", "0x6f2c87b1"),
    ("0x6f2c85a2", "803900", "cmp", "byte ptr [ecx], 0"),
    ("0x6f2c85a5", "0f8406020000", "je", "0x6f2c87b1"),
    ("0x6f2c85ab", "85db", "test", "ebx, ebx"),
    ("0x6f2c85ad", "0f84e1010000", "je", "0x6f2c8794"),
    ("0x6f2c85b3", "803b00", "cmp", "byte ptr [ebx], 0"),
    ("0x6f2c85b6", "0f84d8010000", "je", "0x6f2c8794"),
    ("0x6f2c85bc", "85ff", "test", "edi, edi"),
    ("0x6f2c85be", "0f84b3010000", "je", "0x6f2c8777"),
    ("0x6f2c85c4", "803f00", "cmp", "byte ptr [edi], 0"),
    ("0x6f2c85c7", "0f84aa010000", "je", "0x6f2c8777"),
    ("0x6f2c85cd", "85c0", "test", "eax, eax"),
    ("0x6f2c85cf", "0f8485010000", "je", "0x6f2c875a"),
    ("0x6f2c85d5", "803800", "cmp", "byte ptr [eax], 0"),
    ("0x6f2c85d8", "0f847c010000", "je", "0x6f2c875a"),
    ("0x6f2c85de", "57", "push", "edi"),
    ("0x6f2c85df", "8bce", "mov", "ecx, esi"),
    ("0x6f2c85e1", "e82abbffff", "call", "0x6f2c4110"),
    ("0x6f2c85e6", "85c0", "test", "eax, eax"),
    ("0x6f2c85e8", "7520", "jne", "0x6f2c860a"),
    ("0x6f2c85ea", "6800020000", "push", "0x200"),
    ("0x6f2c85ef", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c85f5", "b9700d986f", "mov", "ecx, 0x6f980d70"),
    ("0x6f2c85fa", "e80185dcff", "call", "0x6f090b00"),
    ("0x6f2c85ff", "8b866c020000", "mov", "eax, dword ptr [esi + 0x26c]"),
    ("0x6f2c8605", "e9c2010000", "jmp", "0x6f2c87cc"),
    ("0x6f2c860a", "53", "push", "ebx"),
    ("0x6f2c860b", "8bce", "mov", "ecx, esi"),
    ("0x6f2c860d", "e8febaffff", "call", "0x6f2c4110"),
    ("0x6f2c8612", "85c0", "test", "eax, eax"),
    ("0x6f2c8614", "7520", "jne", "0x6f2c8636"),
    ("0x6f2c8616", "6800020000", "push", "0x200"),
    ("0x6f2c861b", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8621", "b9700d986f", "mov", "ecx, 0x6f980d70"),
    ("0x6f2c8626", "e8d584dcff", "call", "0x6f090b00"),
    ("0x6f2c862b", "8b8668020000", "mov", "eax, dword ptr [esi + 0x268]"),
    ("0x6f2c8631", "e996010000", "jmp", "0x6f2c87cc"),
    ("0x6f2c8636", "68ffffff7f", "push", "0x7fffffff"),
    ("0x6f2c863b", "ffb5f4fdffff", "push", "dword ptr [ebp - 0x20c]"),
    ("0x6f2c8641", "57", "push", "edi"),
    ("0x6f2c8642", "e83b80e5ff", "call", "0x6f120682"),
    ("0x6f2c8647", "85c0", "test", "eax, eax"),
    ("0x6f2c8649", "7420", "je", "0x6f2c866b"),
    ("0x6f2c864b", "6800020000", "push", "0x200"),
    ("0x6f2c8650", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8656", "b9880d986f", "mov", "ecx, 0x6f980d88"),
    ("0x6f2c865b", "e8a084dcff", "call", "0x6f090b00"),
    ("0x6f2c8660", "8b866c020000", "mov", "eax, dword ptr [esi + 0x26c]"),
    ("0x6f2c8666", "e961010000", "jmp", "0x6f2c87cc"),
    ("0x6f2c866b", "57", "push", "edi"),
    ("0x6f2c866c", "53", "push", "ebx"),
    ("0x6f2c866d", "e81e530400", "call", "0x6f30d990"),
    ("0x6f2c8672", "8b95f8fdffff", "mov", "edx, dword ptr [ebp - 0x208]"),
    ("0x6f2c8678", "8bc8", "mov", "ecx, eax"),
    ("0x6f2c867a", "e851ad4c00", "call", "0x6f7933d0"),
    ("0x6f2c867f", "8bf8", "mov", "edi, eax"),
    ("0x6f2c8681", "8bcf", "mov", "ecx, edi"),
    ("0x6f2c8683", "49", "dec", "ecx"),
    ("0x6f2c8684", "741a", "je", "0x6f2c86a0"),
    ("0x6f2c8686", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c868c", "6800020000", "push", "0x200"),
    ("0x6f2c8691", "83e90d", "sub", "ecx, 0xd"),
    ("0x6f2c8694", "741e", "je", "0x6f2c86b4"),
    ("0x6f2c8696", "b91857976f", "mov", "ecx, 0x6f975718"),
    ("0x6f2c869b", "e86084dcff", "call", "0x6f090b00"),
    ("0x6f2c86a0", "83ff01", "cmp", "edi, 1"),
    ("0x6f2c86a3", "7428", "je", "0x6f2c86cd"),
    ("0x6f2c86a5", "6a01", "push", "1"),
    ("0x6f2c86a7", "6a04", "push", "4"),
    ("0x6f2c86a9", "6a00", "push", "0"),
    ("0x6f2c86ab", "6a00", "push", "0"),
    ("0x6f2c86ad", "6a00", "push", "0"),
    ("0x6f2c86af", "e927010000", "jmp", "0x6f2c87db"),
    ("0x6f2c86b4", "b968f4976f", "mov", "ecx, 0x6f97f468"),
    ("0x6f2c86b9", "e84284dcff", "call", "0x6f090b00"),
    ("0x6f2c86be", "6a01", "push", "1"),
    ("0x6f2c86c0", "6a04", "push", "4"),
    ("0x6f2c86c2", "6a00", "push", "0"),
    ("0x6f2c86c4", "6a00", "push", "0"),
    ("0x6f2c86c6", "6a00", "push", "0"),
    ("0x6f2c86c8", "e90e010000", "jmp", "0x6f2c87db"),
    ("0x6f2c86cd", "8b8e64020000", "mov", "ecx, dword ptr [esi + 0x264]"),
    ("0x6f2c86d3", "6a01", "push", "1"),
    ("0x6f2c86d5", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c86da", "e8717ddeff", "call", "0x6f0b0450"),
    ("0x6f2c86df", "8b8e68020000", "mov", "ecx, dword ptr [esi + 0x268]"),
    ("0x6f2c86e5", "6a01", "push", "1"),
    ("0x6f2c86e7", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c86ec", "e85f7ddeff", "call", "0x6f0b0450"),
    ("0x6f2c86f1", "8b8e6c020000", "mov", "ecx, dword ptr [esi + 0x26c]"),
    ("0x6f2c86f7", "6a01", "push", "1"),
    ("0x6f2c86f9", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c86fe", "e84d7ddeff", "call", "0x6f0b0450"),
    ("0x6f2c8703", "8b8e70020000", "mov", "ecx, dword ptr [esi + 0x270]"),
    ("0x6f2c8709", "6a01", "push", "1"),
    ("0x6f2c870b", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2c8710", "e83b7ddeff", "call", "0x6f0b0450"),
    ("0x6f2c8715", "8b86fc010000", "mov", "eax, dword ptr [esi + 0x1fc]"),
    ("0x6f2c871b", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8721", "6800020000", "push", "0x200"),
    ("0x6f2c8726", "b9a40d986f", "mov", "ecx, 0x6f980da4"),
    ("0x6f2c872b", "c786dc01000001000000", "mov", "dword ptr [esi + 0x1dc], 1"),
    ("0x6f2c8735", "c786a402000001000000", "mov", "dword ptr [esi + 0x2a4], 1"),
    ("0x6f2c873f", "8986d0010000", "mov", "dword ptr [esi + 0x1d0], eax"),
    ("0x6f2c8745", "e8b683dcff", "call", "0x6f090b00"),
    ("0x6f2c874a", "6a01", "push", "1"),
    ("0x6f2c874c", "6a04", "push", "4"),
    ("0x6f2c874e", "6a00", "push", "0"),
    ("0x6f2c8750", "56", "push", "esi"),
    ("0x6f2c8751", "6a0c", "push", "0xc"),
    ("0x6f2c8753", "33c9", "xor", "ecx, ecx"),
    ("0x6f2c8755", "e986000000", "jmp", "0x6f2c87e0"),
    ("0x6f2c875a", "6800020000", "push", "0x200"),
    ("0x6f2c875f", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8765", "b9580d986f", "mov", "ecx, 0x6f980d58"),
    ("0x6f2c876a", "e89183dcff", "call", "0x6f090b00"),
    ("0x6f2c876f", "8b8670020000", "mov", "eax, dword ptr [esi + 0x270]"),
    ("0x6f2c8775", "eb55", "jmp", "0x6f2c87cc"),
    ("0x6f2c8777", "6800020000", "push", "0x200"),
    ("0x6f2c877c", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c8782", "b9440d986f", "mov", "ecx, 0x6f980d44"),
    ("0x6f2c8787", "e87483dcff", "call", "0x6f090b00"),
    ("0x6f2c878c", "8b866c020000", "mov", "eax, dword ptr [esi + 0x26c]"),
    ("0x6f2c8792", "eb38", "jmp", "0x6f2c87cc"),
    ("0x6f2c8794", "6800020000", "push", "0x200"),
    ("0x6f2c8799", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c879f", "b9300d986f", "mov", "ecx, 0x6f980d30"),
    ("0x6f2c87a4", "e85783dcff", "call", "0x6f090b00"),
    ("0x6f2c87a9", "8b8668020000", "mov", "eax, dword ptr [esi + 0x268]"),
    ("0x6f2c87af", "eb1b", "jmp", "0x6f2c87cc"),
    ("0x6f2c87b1", "6800020000", "push", "0x200"),
    ("0x6f2c87b6", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c87bc", "b9c40b986f", "mov", "ecx, 0x6f980bc4"),
    ("0x6f2c87c1", "e83a83dcff", "call", "0x6f090b00"),
    ("0x6f2c87c6", "8b8664020000", "mov", "eax, dword ptr [esi + 0x264]"),
    ("0x6f2c87cc", "6a01", "push", "1"),
    ("0x6f2c87ce", "6a04", "push", "4"),
    ("0x6f2c87d0", "6a00", "push", "0"),
    ("0x6f2c87d2", "56", "push", "esi"),
    ("0x6f2c87d3", "8986d0010000", "mov", "dword ptr [esi + 0x1d0], eax"),
    ("0x6f2c87d9", "6a0c", "push", "0xc"),
    ("0x6f2c87db", "b901000000", "mov", "ecx, 1"),
    ("0x6f2c87e0", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2c87e6", "e80561fdff", "call", "0x6f29e8f0"),
    ("0x6f2c87eb", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"),
    ("0x6f2c87ee", "b801000000", "mov", "eax, 1"),
    ("0x6f2c87f3", "5f", "pop", "edi"),
    ("0x6f2c87f4", "5e", "pop", "esi"),
    ("0x6f2c87f5", "33cd", "xor", "ecx, ebp"),
    ("0x6f2c87f7", "5b", "pop", "ebx"),
    ("0x6f2c87f8", "e828894a00", "call", "0x6f771125"),
    ("0x6f2c87fd", "8be5", "mov", "esp, ebp"),
    ("0x6f2c87ff", "5d", "pop", "ebp"),
    ("0x6f2c8800", "c3", "ret", ""),
]
SEQ_C7 = [
    ("0x6f2d9b80", "55", "push", "ebp"),
    ("0x6f2d9b81", "8bec", "mov", "ebp, esp"),
    ("0x6f2d9b83", "81ec04020000", "sub", "esp, 0x204"),
    ("0x6f2d9b89", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f2d9b8e", "33c5", "xor", "eax, ebp"),
    ("0x6f2d9b90", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f2d9b93", "53", "push", "ebx"),
    ("0x6f2d9b94", "56", "push", "esi"),
    ("0x6f2d9b95", "8bf1", "mov", "esi, ecx"),
    ("0x6f2d9b97", "57", "push", "edi"),
    ("0x6f2d9b98", "8b8e78020000", "mov", "ecx, dword ptr [esi + 0x278]"),
    ("0x6f2d9b9e", "e84d52ddff", "call", "0x6f0aedf0"),
    ("0x6f2d9ba3", "8b8e7c020000", "mov", "ecx, dword ptr [esi + 0x27c]"),
    ("0x6f2d9ba9", "8bd8", "mov", "ebx, eax"),
    ("0x6f2d9bab", "e84052ddff", "call", "0x6f0aedf0"),
    ("0x6f2d9bb0", "8bf8", "mov", "edi, eax"),
    ("0x6f2d9bb2", "85db", "test", "ebx, ebx"),
    ("0x6f2d9bb4", "0f8426010000", "je", "0x6f2d9ce0"),
    ("0x6f2d9bba", "803b00", "cmp", "byte ptr [ebx], 0"),
    ("0x6f2d9bbd", "0f841d010000", "je", "0x6f2d9ce0"),
    ("0x6f2d9bc3", "85ff", "test", "edi, edi"),
    ("0x6f2d9bc5", "0f84f8000000", "je", "0x6f2d9cc3"),
    ("0x6f2d9bcb", "803f00", "cmp", "byte ptr [edi], 0"),
    ("0x6f2d9bce", "0f84ef000000", "je", "0x6f2d9cc3"),
    ("0x6f2d9bd4", "57", "push", "edi"),
    ("0x6f2d9bd5", "8bce", "mov", "ecx, esi"),
    ("0x6f2d9bd7", "e834a5feff", "call", "0x6f2c4110"),
    ("0x6f2d9bdc", "85c0", "test", "eax, eax"),
    ("0x6f2d9bde", "7520", "jne", "0x6f2d9c00"),
    ("0x6f2d9be0", "6800020000", "push", "0x200"),
    ("0x6f2d9be5", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d9beb", "b9700d986f", "mov", "ecx, 0x6f980d70"),
    ("0x6f2d9bf0", "e80b6fdbff", "call", "0x6f090b00"),
    ("0x6f2d9bf5", "8b867c020000", "mov", "eax, dword ptr [esi + 0x27c]"),
    ("0x6f2d9bfb", "e9fb000000", "jmp", "0x6f2d9cfb"),
    ("0x6f2d9c00", "57", "push", "edi"),
    ("0x6f2d9c01", "e88a3d0300", "call", "0x6f30d990"),
    ("0x6f2d9c06", "8bd3", "mov", "edx, ebx"),
    ("0x6f2d9c08", "8bc8", "mov", "ecx, eax"),
    ("0x6f2d9c0a", "e871984b00", "call", "0x6f793480"),
    ("0x6f2d9c0f", "8bf8", "mov", "edi, eax"),
    ("0x6f2d9c11", "8bcf", "mov", "ecx, edi"),
    ("0x6f2d9c13", "49", "dec", "ecx"),
    ("0x6f2d9c14", "741a", "je", "0x6f2d9c30"),
    ("0x6f2d9c16", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d9c1c", "6800020000", "push", "0x200"),
    ("0x6f2d9c21", "83e90d", "sub", "ecx, 0xd"),
    ("0x6f2d9c24", "741e", "je", "0x6f2d9c44"),
    ("0x6f2d9c26", "b91857976f", "mov", "ecx, 0x6f975718"),
    ("0x6f2d9c2b", "e8d06edbff", "call", "0x6f090b00"),
    ("0x6f2d9c30", "83ff01", "cmp", "edi, 1"),
    ("0x6f2d9c33", "7428", "je", "0x6f2d9c5d"),
    ("0x6f2d9c35", "6a01", "push", "1"),
    ("0x6f2d9c37", "6a04", "push", "4"),
    ("0x6f2d9c39", "6a00", "push", "0"),
    ("0x6f2d9c3b", "6a00", "push", "0"),
    ("0x6f2d9c3d", "6a00", "push", "0"),
    ("0x6f2d9c3f", "e9c6000000", "jmp", "0x6f2d9d0a"),
    ("0x6f2d9c44", "b968f4976f", "mov", "ecx, 0x6f97f468"),
    ("0x6f2d9c49", "e8b26edbff", "call", "0x6f090b00"),
    ("0x6f2d9c4e", "6a01", "push", "1"),
    ("0x6f2d9c50", "6a04", "push", "4"),
    ("0x6f2d9c52", "6a00", "push", "0"),
    ("0x6f2d9c54", "6a00", "push", "0"),
    ("0x6f2d9c56", "6a00", "push", "0"),
    ("0x6f2d9c58", "e9ad000000", "jmp", "0x6f2d9d0a"),
    ("0x6f2d9c5d", "8b8e78020000", "mov", "ecx, dword ptr [esi + 0x278]"),
    ("0x6f2d9c63", "6a01", "push", "1"),
    ("0x6f2d9c65", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2d9c6a", "e8e167ddff", "call", "0x6f0b0450"),
    ("0x6f2d9c6f", "8b8e7c020000", "mov", "ecx, dword ptr [esi + 0x27c]"),
    ("0x6f2d9c75", "6a01", "push", "1"),
    ("0x6f2d9c77", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2d9c7c", "e8cf67ddff", "call", "0x6f0b0450"),
    ("0x6f2d9c81", "8b86fc010000", "mov", "eax, dword ptr [esi + 0x1fc]"),
    ("0x6f2d9c87", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d9c8d", "6800020000", "push", "0x200"),
    ("0x6f2d9c92", "b9180e986f", "mov", "ecx, 0x6f980e18"),
    ("0x6f2d9c97", "c786dc01000001000000", "mov", "dword ptr [esi + 0x1dc], 1"),
    ("0x6f2d9ca1", "c786a402000001000000", "mov", "dword ptr [esi + 0x2a4], 1"),
    ("0x6f2d9cab", "8986d0010000", "mov", "dword ptr [esi + 0x1d0], eax"),
    ("0x6f2d9cb1", "e84a6edbff", "call", "0x6f090b00"),
    ("0x6f2d9cb6", "6a01", "push", "1"),
    ("0x6f2d9cb8", "6a04", "push", "4"),
    ("0x6f2d9cba", "6a00", "push", "0"),
    ("0x6f2d9cbc", "56", "push", "esi"),
    ("0x6f2d9cbd", "6a0c", "push", "0xc"),
    ("0x6f2d9cbf", "33c9", "xor", "ecx, ecx"),
    ("0x6f2d9cc1", "eb4c", "jmp", "0x6f2d9d0f"),
    ("0x6f2d9cc3", "6800020000", "push", "0x200"),
    ("0x6f2d9cc8", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d9cce", "b9bc0d986f", "mov", "ecx, 0x6f980dbc"),
    ("0x6f2d9cd3", "e8286edbff", "call", "0x6f090b00"),
    ("0x6f2d9cd8", "8b867c020000", "mov", "eax, dword ptr [esi + 0x27c]"),
    ("0x6f2d9cde", "eb1b", "jmp", "0x6f2d9cfb"),
    ("0x6f2d9ce0", "6800020000", "push", "0x200"),
    ("0x6f2d9ce5", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d9ceb", "b9c40b986f", "mov", "ecx, 0x6f980bc4"),
    ("0x6f2d9cf0", "e80b6edbff", "call", "0x6f090b00"),
    ("0x6f2d9cf5", "8b8678020000", "mov", "eax, dword ptr [esi + 0x278]"),
    ("0x6f2d9cfb", "6a01", "push", "1"),
    ("0x6f2d9cfd", "6a04", "push", "4"),
    ("0x6f2d9cff", "6a00", "push", "0"),
    ("0x6f2d9d01", "56", "push", "esi"),
    ("0x6f2d9d02", "8986d0010000", "mov", "dword ptr [esi + 0x1d0], eax"),
    ("0x6f2d9d08", "6a0c", "push", "0xc"),
    ("0x6f2d9d0a", "b901000000", "mov", "ecx, 1"),
    ("0x6f2d9d0f", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d9d15", "e8d64bfcff", "call", "0x6f29e8f0"),
    ("0x6f2d9d1a", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"),
    ("0x6f2d9d1d", "b801000000", "mov", "eax, 1"),
    ("0x6f2d9d22", "5f", "pop", "edi"),
    ("0x6f2d9d23", "5e", "pop", "esi"),
    ("0x6f2d9d24", "33cd", "xor", "ecx, ebp"),
    ("0x6f2d9d26", "5b", "pop", "ebx"),
    ("0x6f2d9d27", "e8f9734900", "call", "0x6f771125"),
    ("0x6f2d9d2c", "8be5", "mov", "esp, ebp"),
    ("0x6f2d9d2e", "5d", "pop", "ebp"),
    ("0x6f2d9d2f", "c3", "ret", ""),
]
ck("C3.seq", [tuple(x) for x in walk(int(C3[0], 16))[0]] == [tuple(x) for x in SEQ_C3], "diff")
ck("C5.seq", [tuple(x) for x in walk(int(C5[0], 16))[0]] == [tuple(x) for x in SEQ_C5], "diff")
ck("C6.seq", [tuple(x) for x in walk(int(C6[0], 16))[0]] == [tuple(x) for x in SEQ_C6], "diff")
ck("C7.seq", [tuple(x) for x in walk(int(C7[0], 16))[0]] == [tuple(x) for x in SEQ_C7], "diff")

# ============ E3 ② 宿主定谳＝CSinglePlayerMenu::slot55（R503 假设推翻） ============
TEAR = ("0x6f2bf6c0", "0x6f2bfccc", "ret_cc4", 433)
seq, end, kind, notes = walk(int(TEAR[0], 16))
ck("TEAR.ext", hex(end) == TEAR[1] and kind == TEAR[2] and len(seq) == TEAR[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("TEAR.install", find_dword_refs(0x6F2BF6C0) == [(0x6F983ED0, ".rdata")],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F2BF6C0)]))
ck("TEAR.slot", vt_slot_info(0x6F983ED0) == (0x6F983DF4, 55), str(vt_slot_info(0x6F983ED0)))
ck("TEAR.name", col_name(0x6F983DF4) == ".?AVCSinglePlayerMenu@@", str(col_name(0x6F983DF4)))
ck("TEAR.st2b0", raw(0x6F2BF8F6, 6).hex() == "89b7b0020000", raw(0x6F2BF8F6, 6).hex())
ck("TEAR.st2a8", raw(0x6F2BF950, 6).hex() == "89b7a8020000", raw(0x6F2BF950, 6).hex())
ck("TEAR.names", [read_cstr(v) for v in (0x6F986058, 0x6F986064, 0x6F986070, 0x6F986080, 0x6F986090)]
   == ["CancelPanel", "MainPanel", "ProfileNameText", "CampaignButton", "LoadSavedButton"],
   str([read_cstr(v) for v in (0x6F986058, 0x6F986064, 0x6F986070, 0x6F986080, 0x6F986090)]))
ck("TEAR.census", census(0x6F2BF6C0) == [], str(census(0x6F2BF6C0)))

# ============ E4 ③ 装载体＝CBattleNetTeamPanel::slot55（R503 读法精化） ============
LOAD = ("0x6f2bbe90", "0x6f2bc759", "ret_cc7", 526)
seq, end, kind, notes = walk(int(LOAD[0], 16))
ck("LOAD.ext", hex(end) == LOAD[1] and kind == LOAD[2] and len(seq) == LOAD[3],
   "end=%s kind=%s n=%d" % (hex(end), kind, len(seq)))
ck("LOAD.install", find_dword_refs(0x6F2BBE90) == [(0x6F9821D0, ".rdata")],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F2BBE90)]))
ck("LOAD.slot", vt_slot_info(0x6F9821D0) == (0x6F9820F4, 55), str(vt_slot_info(0x6F9821D0)))
ck("LOAD.name", col_name(0x6F9820F4) == ".?AVCBattleNetTeamPanel@@", str(col_name(0x6F9820F4)))
ck("LOAD.fwd", u32(0x6F9820F4 + 220) == 0x6F2BBE90, hex(u32(0x6F9820F4 + 220)))
ck("LOAD.census", census(0x6F2BBE90) == [], str(census(0x6F2BBE90)))
ck("LOAD.fac_pane", raw(0x6F2BC2AA, 5).hex() == "b9e0ba976f" and raw(0x6F2BC2AF, 5).hex() == "e80c47ddff", "MapInfoPane factory")
ck("LOAD.st2a8", raw(0x6F2BC2B6, 6).hex() == "8987a8020000", raw(0x6F2BC2B6, 6).hex())
ck("LOAD.st2ac", raw(0x6F2BC2CE, 6).hex() == "8987ac020000", raw(0x6F2BC2CE, 6).hex())
ck("LOAD.fac_pref", raw(0x6F2BC2D4, 5).hex() == "b928bd976f" and raw(0x6F2BC2D9, 5).hex() == "e8e246ddff", "MapPreferenceBox factory")
ck("LOAD.st2b0", raw(0x6F2BC2E0, 6).hex() == "8987b0020000", raw(0x6F2BC2E0, 6).hex())
ck("LOAD.name1", read_cstr(0x6F97BAE0) == "MapInfoPane", repr(read_cstr(0x6F97BAE0)))
ck("LOAD.name2", read_cstr(0x6F97BD28) == "MapPreferenceBox", repr(read_cstr(0x6F97BD28)))
ck("BININV.slot55.install", find_dword_refs(0x6F2BBCC0) == [(0x6F982060, ".rdata")],
   str([(hex(a), n) for a, n in find_dword_refs(0x6F2BBCC0)]))
ck("BININV.slot55.slot", vt_slot_info(0x6F982060) == (0x6F981F84, 55), str(vt_slot_info(0x6F982060)))
ck("BININV.slot55.name", col_name(0x6F981F84) == ".?AVCBattleNetTeamInviteDialog@@", str(col_name(0x6F981F84)))

# ============ E5 ⑤ H5/H6 复钉（callee join 落档文字·R503 SEQ 既钉） ============
ck("H5.reext", hex(walk(0x6F2D1270)[1]) == "0x6f2d13e7" and len(walk(0x6F2D1270)[0]) == 129, "H5")
ck("H6.reext", hex(walk(0x6F2D1430)[1]) == "0x6f2d176c" and len(walk(0x6F2D1430)[0]) == 315, "H6")

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST2-EV 摘要（menu 台账 R504·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R503 沿留五件（①模式分派体真身＋类归属 ②teardown 宿主 ③装载体 ④五臂 own-body ⑤callee join）")
    A.append("# 勘正两笔＝ⅰ 0x6f2d9940 与 0x6f2d9ae0 两函数独立（缝判读 ret+cc3）·模式域＝[ecx+0x2a0]（非 0xa0）")
    A.append("#           ⅱ 0x6f2d9ae0 唯一 E8 入口＝0x6f2d0e16∈CBattleNetMain::slot3 case16 臂（0x6f2d19f6＝R504 侦察手算假站撤回）")
    A.append("# 计数：slot3 207 条＋case1 12 条＋c3 143 条＋c5 102 条＋c6 178 条＋c7 119 条＋teardown 433 条＋loader 526 条")
    A.append("")
    A.append("== ① CBattleNetMain::slot3（[0x6f2d0db0,0x6f2d1004) hit_cc 207 条·安装 0x6f9809f0＝vt 0x6f9809e4 slot3·COL 走查 .?AVCBattleNetMain@@） ==")
    A.append("  事件跳表 0x6f2d1004 二十项（E-0118「Main slot3 case 表」既档 join·case0..14 十五 handler 全数机读对合＋case15..19 新钉）")
    A.append("  臂→handler 机读全表 " + str({k: hex(v) for k, v in sorted(ARM_CALLS.items())}))
    A.append("  case1 臂（事件 1＝NewAccountButton·E-0118 行为名 join）＝mov ecx,esi; call 0x6f2d9940（注册面板族·独立 12 条体）")
    A.append("  case16 臂（事件 0x10＝OKButton·E-0118 case-semantics「OKButton 0x10→连接流程族」join）＝mov ecx,esi; call 0x6f2d9ae0（模式分派体）")
    A.append("")
    A.append("== ① 模式分派体 0x6f2d9ae0 [0x6f2d9ae0,0x6f2d9b28)（独立函数·前邻 cc×4·E-0118 case 10 记法真身） ==")
    for (a, hx, mn, ops) in walk(0x6F2D9AE0)[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("  模式域＝[ecx+0x2a0]∈{3,4,5,6,7}（勘正·R503 误读 0xa0）·跳表 0x6f2d9b14 五项·default mov eax,1;ret")
    A.append("  census E8 恰 1 站 0x6f2d0e16∈CBattleNetMain::slot3 case16 臂＝唯一进入通道")
    A.append("")
    A.append("== ④ 五臂 own-body（this＝CBattleNetMain·esi 透传·census E9 各恰 1 站＝分派表独占） ==")
    A.append("  case3 0x6f2c8880 [0x6f2c8880,0x6f2c8ab6) ret_cc10 143 条＝**E-0340 帐户错误键选择体既档全形引用＋机读复钉**")
    A.append("  case5 0x6f2cf240 [0x6f2cf240,0x6f2cf3b7) ret_cc9 102 条·case6 0x6f2c8540 [0x6f2c8540,0x6f2c8801) ret_cc15 178 条·case7 0x6f2d9b80 [0x6f2d9b80,0x6f2d9d30) ret_seamless_prologue 119 条")
    A.append("  0x6f2c4110（case5/6/7 共用）own-body 26 条零在档新钉；0x6f79 带 per-arm callee {0x6f7904d0/0x6f790350/0x6f7933d0/0x6f793480/0x6f7913f0}＝e0341 BN sink 族既档全谱 join")
    A.append("  case3 SEQ 143 条：")
    for (a, hx, mn, ops) in walk(0x6F2C8880)[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("  case5 SEQ 102 条：")
    for (a, hx, mn, ops) in walk(0x6F2CF240)[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("  case6 SEQ 178 条：")
    for (a, hx, mn, ops) in walk(0x6F2C8540)[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("  case7 SEQ 119 条：")
    for (a, hx, mn, ops) in walk(0x6F2D9B80)[0]:
        A.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    A.append("")
    A.append("== ② 0x6f2bf8f6/0x6f2bf950 宿主＝CSinglePlayerMenu::slot55（R503「BNINV teardown 域」假设机读推翻·E-0152 口径三度） ==")
    A.append("  体 0x6f2bf6c0 [0x6f2bf6c0,0x6f2bfccc) ret_cc4 433 条（SEH+cookie 0x6fb6a774·按名子帧重绑定带）")
    A.append("  安装 0x6f983ed0＝vt 0x6f983df4 slot55·COL 走查 .?AVCSinglePlayerMenu@@·census 零＝纯 vt 安装面")
    A.append("  子帧名串机读 {CancelPanel,MainPanel,ProfileNameText,CampaignButton,LoadSavedButton}＝单人主菜单控件带")
    A.append("  引用交换门形＝旧引用 dec [ecx+4]→零则 call [ecx]（vt slot0 释放）→存新：站 0x6f2bf8f6 [edi+0x2b0]·0x6f2bf950 [edi+0x2a8]")
    A.append("")
    A.append("== ③ 装载体 0x6f2bbe90 [0x6f2bbe90,0x6f2bc759) ret_cc7 526 条＝CBattleNetTeamPanel::slot55（R503「BNINV 装载站」读法精化） ==")
    A.append("  安装 0x6f9821d0＝vt 0x6f9820f4 slot55·COL 走查 .?AVCBattleNetTeamPanel@@·正向读 u32(vt+220)=0x6f2bbe90 复钉·census 零")
    A.append("  装载对偶＝MapInfoPane→[edi+0x2a8]@0x6f2bc2b6·MapPreferenceBox→[edi+0x2b0]@0x6f2bc2e0·StyleMenu→[edi+0x2ac]@0x6f2bc2ce")
    A.append("  CBattleNetTeamInviteDialog 自身 slot55＝0x6f2bbcc0（安装 0x6f982060 机读·CheckListBox 按名建制）＝其 +0x2a8/+0x2b0 装载体未钉＝新沿留")
    A.append("")
    A.append("== ⑤ H5/H6 callee join 全表（落档文字·R503 SEQ 既钉复钉 H5 129/H6 315 零漂移） ==")
    A.append("  多档引用＝{0x6f2c8ba0/0x6f2d61d0/0x6f2dcbd0→e0179（退场编排族·两宿主语义沿留）·0x6f2dc8f0/0x6f2dd750→e0340（网格域刷新链/计数到期收尾）·0x6f2b4b40→e0277（薄壳）·0x6f02a2f0→e0122/e0134（偏好读原语）·0x6f3222b0→e0114（音频应用 tag 对表）·0x6f7c0e00→e0126/e0121（timer 域）·0x6f2c79d0→e0255（OnAnonGameJoin BN 匿名加入路）·0x6f09cca0→E-0061（焦点移交）·0x6f2c8bc0/0x6f2dab40/0x6f2da530/0x6f2d4f90/0x6f2c83f0/0x6f2dad80→e0213}")
    A.append("  零在档名单＝{0x6f2d9d90·0x6f2da780·0x6f2dd570·0x6f2aefb0·0x6f2dacd0·0x6f2dad50·0x6f2d5e70·0x6f2c8bb0·0x6f2af000·0x6f2f03b0·0x6f2d9eb0·0x6f2dc990·0x6f2d60d0·0x6f2dc250·0x6f2dcbd0*·0x6f2c9240·0x6f2c9880·0x6f2dd7f0·0x6f2d36d0·0x6f2d3fd0·0x6f2d4cf0·0x6f2d38e0·0x6f2dd140·0x6f2d5870·0x6f2c6fe0}（*＝e0179 点名沿留·业务名归域窗）")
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
