# probe_menu_cwire_ev.py -- MENU-CWIRE-EV（menu 台账本窗节）零桥 capstone PE 直读取证探针
#   面：menu 台账 R497 沿留③六件＝①OK 可见门零支 FUN_6f2dac00 ②MM slot21 空栈支 FUN_6f2d78a0
#     ③BN init ==-1 支续链 FUN_6f2c8120 ④gateway 失败支取串键 FUN_6f2f1190 ⑤档案行 +0x48 语义
#     （FUN_6f2975d0/FUN_6f28cd40/FUN_6f291d50/0x6f28eb80 setter/0x6f291e00 thunk）
#     ⑥Options case0x17/0x18 体语义（FUN_6f2960d0/FUN_6f296100/FUN_6f29bdd0/FUN_6f292240）
#   附：0x6f297690 档案板转发体（toggle 无条件尾站·跳表 7 dword）＋FUN_6f791920/FUN_6f30d990
#     网关会话查询对＋FUN_6f29e8f0 弹窗调用站寄存器形对拍（Delete vs Gateway）＋caller 普查 host_of。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-cwire-ev-r/build_probe.py
#   现场重算产出·零手抄；伪码母本＝E-0273 既有 raw e270c/e270i/e270g/e116a/e116b/e270k＋p0-decompile）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_cwire_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-cwire-ev.txt"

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


# ============ 体界钉值（生成器现场重算） ============
BODY = {
    "OK": ("0x6f2dac00", "0x6f2dac4e", "ret_cc2", 24, "568bf16a"),
    "SLOT21": ("0x6f2d78a0", "0x6f2d793e", "ret_cc2", 52, "558bec8b"),
    "BINIT": ("0x6f2c8120", "0x6f2c821a", "ret_cc6", 70, "558bec81"),
    "GWDLG": ("0x6f2f1190", "0x6f2f1388", "ret_cc8", 142, "558bec6a"),
    "TOGGLE": ("0x6f2975d0", "0x6f297628", "ret_cc8", 31, "558bec56"),
    "OPT17": ("0x6f2960d0", "0x6f2960fa", "ret_cc6", 11, "568bf1e8"),
    "OPT18": ("0x6f296100", "0x6f29614b", "ret_cc5", 21, "568bf1e8"),
    "APPLY": ("0x6f29bdd0", "0x6f29be1c", "ret_cc4", 33, "558bec53"),
    "CHK": ("0x6f28cd40", "0x6f28cda5", "ret_cc11", 34, "558bec8b"),
    "SEL": ("0x6f291d50", "0x6f291e1f", "ret_cc1", 77, "558bec6a"),
    "TAIL": ("0x6f297690", "0x6f297788", "hit_cc", 93, "558bec56"),
    "GWQ": ("0x6f791920", "0x6f7919c6", "ret_cc10", 63, "558bec83"),
    "GWS": ("0x6f30d990", "0x6f30d9ba", "ret_cc6", 12, "b90d0000"),
}

for _n, (_s, _e, _k, _c, _h) in BODY.items():
    seq, end, kind, notes = walk(int(_s, 16))
    ck("EXT." + _n, hex(end) == _e and kind == _k and len(seq) == _c,
       "end=%s kind=%s n=%d want end=%s kind=%s n=%d notes=%s" % (hex(end), kind, len(seq), _e, _k, _c, notes[-2:]))
    ck("HEAD." + _n, raw(int(_s, 16), 4).hex() == _h, raw(int(_s, 16), 4).hex())

# ============ 全 SEQ 逐元组对拍 ============
SEQ_OK = [
    ("0x6f2dac00", "56", "push", "esi"),
    ("0x6f2dac01", "8bf1", "mov", "esi, ecx"),
    ("0x6f2dac03", "6a01", "push", "1"),
    ("0x6f2dac05", "8b8e2c020000", "mov", "ecx, dword ptr [esi + 0x22c]"),
    ("0x6f2dac0b", "e85037deff", "call", "0x6f0be360"),
    ("0x6f2dac10", "85c0", "test", "eax, eax"),
    ("0x6f2dac12", "7433", "je", "0x6f2dac47"),
    ("0x6f2dac14", "83bea804000000", "cmp", "dword ptr [esi + 0x4a8], 0"),
    ("0x6f2dac1b", "7521", "jne", "0x6f2dac3e"),
    ("0x6f2dac1d", "8b8ea0040000", "mov", "ecx, dword ptr [esi + 0x4a0]"),
    ("0x6f2dac23", "e8d86dfeff", "call", "0x6f2c1a00"),
    ("0x6f2dac28", "6a01", "push", "1"),
    ("0x6f2dac2a", "8bce", "mov", "ecx, esi"),
    ("0x6f2dac2c", "8986c0040000", "mov", "dword ptr [esi + 0x4c0], eax"),
    ("0x6f2dac32", "e829190100", "call", "0x6f2ec560"),
    ("0x6f2dac37", "b801000000", "mov", "eax, 1"),
    ("0x6f2dac3c", "5e", "pop", "esi"),
    ("0x6f2dac3d", "c3", "ret", ""),
    ("0x6f2dac3e", "6a00", "push", "0"),
    ("0x6f2dac40", "8bce", "mov", "ecx, esi"),
    ("0x6f2dac42", "e819190100", "call", "0x6f2ec560"),
    ("0x6f2dac47", "b801000000", "mov", "eax, 1"),
    ("0x6f2dac4c", "5e", "pop", "esi"),
    ("0x6f2dac4d", "c3", "ret", ""),
]

SEQ_SLOT21 = [
    ("0x6f2d78a0", "55", "push", "ebp"),
    ("0x6f2d78a1", "8bec", "mov", "ebp, esp"),
    ("0x6f2d78a3", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f2d78a6", "56", "push", "esi"),
    ("0x6f2d78a7", "8bf1", "mov", "esi, ecx"),
    ("0x6f2d78a9", "81781000020000", "cmp", "dword ptr [eax + 0x10], 0x200"),
    ("0x6f2d78b0", "0f8581000000", "jne", "0x6f2d7937"),
    ("0x6f2d78b6", "83bed805000000", "cmp", "dword ptr [esi + 0x5d8], 0"),
    ("0x6f2d78bd", "7416", "je", "0x6f2d78d5"),
    ("0x6f2d78bf", "e83c3c0600", "call", "0x6f33b500"),
    ("0x6f2d78c4", "8bce", "mov", "ecx, esi"),
    ("0x6f2d78c6", "e8856affff", "call", "0x6f2ce350"),
    ("0x6f2d78cb", "b801000000", "mov", "eax, 1"),
    ("0x6f2d78d0", "5e", "pop", "esi"),
    ("0x6f2d78d1", "5d", "pop", "ebp"),
    ("0x6f2d78d2", "c20400", "ret", "4"),
    ("0x6f2d78d5", "8b8eb4040000", "mov", "ecx, dword ptr [esi + 0x4b4]"),
    ("0x6f2d78db", "85c9", "test", "ecx, ecx"),
    ("0x6f2d78dd", "740e", "je", "0x6f2d78ed"),
    ("0x6f2d78df", "8b86b8040000", "mov", "eax, dword ptr [esi + 0x4b8]"),
    ("0x6f2d78e5", "8d0488", "lea", "eax, [eax + ecx*4]"),
    ("0x6f2d78e8", "83c0fc", "add", "eax, -4"),
    ("0x6f2d78eb", "eb02", "jmp", "0x6f2d78ef"),
    ("0x6f2d78ed", "33c0", "xor", "eax, eax"),
    ("0x6f2d78ef", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f2d78f1", "83e800", "sub", "eax, 0"),
    ("0x6f2d78f4", "742d", "je", "0x6f2d7923"),
    ("0x6f2d78f6", "8bce", "mov", "ecx, esi"),
    ("0x6f2d78f8", "48", "dec", "eax"),
    ("0x6f2d78f9", "7414", "je", "0x6f2d790f"),
    ("0x6f2d78fb", "e8f04fffff", "call", "0x6f2cc8f0"),
    ("0x6f2d7900", "e8fb3b0600", "call", "0x6f33b500"),
    ("0x6f2d7905", "b801000000", "mov", "eax, 1"),
    ("0x6f2d790a", "5e", "pop", "esi"),
    ("0x6f2d790b", "5d", "pop", "ebp"),
    ("0x6f2d790c", "c20400", "ret", "4"),
    ("0x6f2d790f", "e8bc320000", "call", "0x6f2dabd0"),
    ("0x6f2d7914", "e8e73b0600", "call", "0x6f33b500"),
    ("0x6f2d7919", "b801000000", "mov", "eax, 1"),
    ("0x6f2d791e", "5e", "pop", "esi"),
    ("0x6f2d791f", "5d", "pop", "ebp"),
    ("0x6f2d7920", "c20400", "ret", "4"),
    ("0x6f2d7923", "e8f8fed7ff", "call", "0x6f057820"),
    ("0x6f2d7928", "e8d33b0600", "call", "0x6f33b500"),
    ("0x6f2d792d", "b801000000", "mov", "eax, 1"),
    ("0x6f2d7932", "5e", "pop", "esi"),
    ("0x6f2d7933", "5d", "pop", "ebp"),
    ("0x6f2d7934", "c20400", "ret", "4"),
    ("0x6f2d7937", "33c0", "xor", "eax, eax"),
    ("0x6f2d7939", "5e", "pop", "esi"),
    ("0x6f2d793a", "5d", "pop", "ebp"),
    ("0x6f2d793b", "c20400", "ret", "4"),
]

SEQ_BINIT = [
    ("0x6f2c8120", "55", "push", "ebp"),
    ("0x6f2c8121", "8bec", "mov", "ebp, esp"),
    ("0x6f2c8123", "81ec08010000", "sub", "esp, 0x108"),
    ("0x6f2c8129", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f2c812e", "33c5", "xor", "eax, ebp"),
    ("0x6f2c8130", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f2c8133", "56", "push", "esi"),
    ("0x6f2c8134", "8bf1", "mov", "esi, ecx"),
    ("0x6f2c8136", "57", "push", "edi"),
    ("0x6f2c8137", "8b8e48020000", "mov", "ecx, dword ptr [esi + 0x248]"),
    ("0x6f2c813d", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f2c813f", "ff9048010000", "call", "dword ptr [eax + 0x148]"),
    ("0x6f2c8145", "8bf8", "mov", "edi, eax"),
    ("0x6f2c8147", "e87486ffff", "call", "0x6f2c07c0"),
    ("0x6f2c814c", "8bce", "mov", "ecx, esi"),
    ("0x6f2c814e", "e87d3a0200", "call", "0x6f2ebbd0"),
    ("0x6f2c8153", "83ffff", "cmp", "edi, -1"),
    ("0x6f2c8156", "754e", "jne", "0x6f2c81a6"),
    ("0x6f2c8158", "e813e1e8ff", "call", "0x6f156270"),
    ("0x6f2c815d", "8b8ea0040000", "mov", "ecx, dword ptr [esi + 0x4a0]"),
    ("0x6f2c8163", "8985f8feffff", "mov", "dword ptr [ebp - 0x108], eax"),
    ("0x6f2c8169", "e882ecfeff", "call", "0x6f2b6df0"),
    ("0x6f2c816e", "8b8ea0040000", "mov", "ecx, dword ptr [esi + 0x4a0]"),
    ("0x6f2c8174", "50", "push", "eax"),
    ("0x6f2c8175", "e8268fffff", "call", "0x6f2c10a0"),
    ("0x6f2c817a", "83c004", "add", "eax, 4"),
    ("0x6f2c817d", "50", "push", "eax"),
    ("0x6f2c817e", "8d85f8feffff", "lea", "eax, [ebp - 0x108]"),
    ("0x6f2c8184", "50", "push", "eax"),
    ("0x6f2c8185", "68a455986f", "push", "0x6f9855a4"),
    ("0x6f2c818a", "8d85fcfeffff", "lea", "eax, [ebp - 0x104]"),
    ("0x6f2c8190", "6800010000", "push", "0x100"),
    ("0x6f2c8195", "50", "push", "eax"),
    ("0x6f2c8196", "e83984e5ff", "call", "0x6f1205d4"),
    ("0x6f2c819b", "83c414", "add", "esp, 0x14"),
    ("0x6f2c819e", "8dbdfcfeffff", "lea", "edi, [ebp - 0x104]"),
    ("0x6f2c81a4", "eb1b", "jmp", "0x6f2c81c1"),
    ("0x6f2c81a6", "8b8ea0040000", "mov", "ecx, dword ptr [esi + 0x4a0]"),
    ("0x6f2c81ac", "57", "push", "edi"),
    ("0x6f2c81ad", "e89e110200", "call", "0x6f2e9350"),
    ("0x6f2c81b2", "8b8ea0040000", "mov", "ecx, dword ptr [esi + 0x4a0]"),
    ("0x6f2c81b8", "57", "push", "edi"),
    ("0x6f2c81b9", "e8e28effff", "call", "0x6f2c10a0"),
    ("0x6f2c81be", "8d7804", "lea", "edi, [eax + 4]"),
    ("0x6f2c81c1", "68bc55986f", "push", "0x6f9855bc"),
    ("0x6f2c81c6", "8bce", "mov", "ecx, esi"),
    ("0x6f2c81c8", "e8a3820200", "call", "0x6f2f0470"),
    ("0x6f2c81cd", "6a00", "push", "0"),
    ("0x6f2c81cf", "56", "push", "esi"),
    ("0x6f2c81d0", "ba1b000000", "mov", "edx, 0x1b"),
    ("0x6f2c81d5", "b9c8000940", "mov", "ecx, 0x400900c8"),
    ("0x6f2c81da", "e8c16b0400", "call", "0x6f30eda0"),
    ("0x6f2c81df", "8bd7", "mov", "edx, edi"),
    ("0x6f2c81e1", "b954454e42", "mov", "ecx, 0x424e4554"),
    ("0x6f2c81e6", "e825640400", "call", "0x6f30e610"),
    ("0x6f2c81eb", "8bce", "mov", "ecx, esi"),
    ("0x6f2c81ed", "e81eaffeff", "call", "0x6f2b3110"),
    ("0x6f2c81f2", "830de862b66f01", "or", "dword ptr [0x6fb662e8], 1"),
    ("0x6f2c81f9", "ba00020000", "mov", "edx, 0x200"),
    ("0x6f2c81fe", "8bce", "mov", "ecx, esi"),
    ("0x6f2c8200", "e8fb44ddff", "call", "0x6f09c700"),
    ("0x6f2c8205", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"),
    ("0x6f2c8208", "b801000000", "mov", "eax, 1"),
    ("0x6f2c820d", "5f", "pop", "edi"),
    ("0x6f2c820e", "33cd", "xor", "ecx, ebp"),
    ("0x6f2c8210", "5e", "pop", "esi"),
    ("0x6f2c8211", "e80f8f4a00", "call", "0x6f771125"),
    ("0x6f2c8216", "8be5", "mov", "esp, ebp"),
    ("0x6f2c8218", "5d", "pop", "ebp"),
    ("0x6f2c8219", "c3", "ret", ""),
]

SEQ_GWDLG = [
    ("0x6f2f1190", "55", "push", "ebp"),
    ("0x6f2f1191", "8bec", "mov", "ebp, esp"),
    ("0x6f2f1193", "6aff", "push", "-1"),
    ("0x6f2f1195", "68773e8d6f", "push", "0x6f8d3e77"),
    ("0x6f2f119a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f2f11a0", "50", "push", "eax"),
    ("0x6f2f11a1", "81ec0c020000", "sub", "esp, 0x20c"),
    ("0x6f2f11a7", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f2f11ac", "33c5", "xor", "eax, ebp"),
    ("0x6f2f11ae", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f2f11b1", "53", "push", "ebx"),
    ("0x6f2f11b2", "56", "push", "esi"),
    ("0x6f2f11b3", "57", "push", "edi"),
    ("0x6f2f11b4", "50", "push", "eax"),
    ("0x6f2f11b5", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f2f11b8", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f2f11be", "8bd9", "mov", "ebx, ecx"),
    ("0x6f2f11c0", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f2f11c3", "8db300060000", "lea", "esi, [ebx + 0x600]"),
    ("0x6f2f11c9", "6804010000", "push", "0x104"),
    ("0x6f2f11ce", "81c724010000", "add", "edi, 0x124"),
    ("0x6f2f11d4", "57", "push", "edi"),
    ("0x6f2f11d5", "56", "push", "esi"),
    ("0x6f2f11d6", "e859f4e2ff", "call", "0x6f120634"),
    ("0x6f2f11db", "8d83e8050000", "lea", "eax, [ebx + 0x5e8]"),
    ("0x6f2f11e1", "50", "push", "eax"),
    ("0x6f2f11e2", "e8a9c70100", "call", "0x6f30d990"),
    ("0x6f2f11e7", "8bd7", "mov", "edx, edi"),
    ("0x6f2f11e9", "8bc8", "mov", "ecx, eax"),
    ("0x6f2f11eb", "e830074a00", "call", "0x6f791920"),
    ("0x6f2f11f0", "8bf0", "mov", "esi, eax"),
    ("0x6f2f11f2", "8bce", "mov", "ecx, esi"),
    ("0x6f2f11f4", "49", "dec", "ecx"),
    ("0x6f2f11f5", "745a", "je", "0x6f2f1251"),
    ("0x6f2f11f7", "8d95f0fdffff", "lea", "edx, [ebp - 0x210]"),
    ("0x6f2f11fd", "6800020000", "push", "0x200"),
    ("0x6f2f1202", "83e904", "sub", "ecx, 4"),
    ("0x6f2f1205", "7421", "je", "0x6f2f1228"),
    ("0x6f2f1207", "83e909", "sub", "ecx, 9"),
    ("0x6f2f120a", "7415", "je", "0x6f2f1221"),
    ("0x6f2f120c", "b91857976f", "mov", "ecx, 0x6f975718"),
    ("0x6f2f1211", "e8eaf8d9ff", "call", "0x6f090b00"),
    ("0x6f2f1216", "83fe01", "cmp", "esi, 1"),
    ("0x6f2f1219", "0f844b010000", "je", "0x6f2f136a"),
    ("0x6f2f121f", "eb11", "jmp", "0x6f2f1232"),
    ("0x6f2f1221", "b968f4976f", "mov", "ecx, 0x6f97f468"),
    ("0x6f2f1226", "eb05", "jmp", "0x6f2f122d"),
    ("0x6f2f1228", "b90057976f", "mov", "ecx, 0x6f975700"),
    ("0x6f2f122d", "e8cef8d9ff", "call", "0x6f090b00"),
    ("0x6f2f1232", "6a01", "push", "1"),
    ("0x6f2f1234", "6a04", "push", "4"),
    ("0x6f2f1236", "6a00", "push", "0"),
    ("0x6f2f1238", "6a00", "push", "0"),
    ("0x6f2f123a", "6a00", "push", "0"),
    ("0x6f2f123c", "8d95f0fdffff", "lea", "edx, [ebp - 0x210]"),
    ("0x6f2f1242", "b901000000", "mov", "ecx, 1"),
    ("0x6f2f1247", "e8a4d6faff", "call", "0x6f29e8f0"),
    ("0x6f2f124c", "e919010000", "jmp", "0x6f2f136a"),
    ("0x6f2f1251", "6a00", "push", "0"),
    ("0x6f2f1253", "684d090000", "push", "0x94d"),
    ("0x6f2f1258", "687052986f", "push", "0x6f985270"),
    ("0x6f2f125d", "68a4020000", "push", "0x2a4"),
    ("0x6f2f1262", "e8c1f3e2ff", "call", "0x6f120628"),
    ("0x6f2f1267", "8985e8fdffff", "mov", "dword ptr [ebp - 0x218], eax"),
    ("0x6f2f126d", "8985ecfdffff", "mov", "dword ptr [ebp - 0x214], eax"),
    ("0x6f2f1273", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f2f127a", "85c0", "test", "eax, eax"),
    ("0x6f2f127c", "740e", "je", "0x6f2f128c"),
    ("0x6f2f127e", "6a00", "push", "0"),
    ("0x6f2f1280", "6a00", "push", "0"),
    ("0x6f2f1282", "53", "push", "ebx"),
    ("0x6f2f1283", "8bc8", "mov", "ecx, eax"),
    ("0x6f2f1285", "e81654dbff", "call", "0x6f0a66a0"),
    ("0x6f2f128a", "eb02", "jmp", "0x6f2f128e"),
    ("0x6f2f128c", "33c0", "xor", "eax, eax"),
    ("0x6f2f128e", "6a01", "push", "1"),
    ("0x6f2f1290", "8db3b4000000", "lea", "esi, [ebx + 0xb4]"),
    ("0x6f2f1296", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f2f129d", "56", "push", "esi"),
    ("0x6f2f129e", "8d88b4000000", "lea", "ecx, [eax + 0xb4]"),
    ("0x6f2f12a4", "8983f4050000", "mov", "dword ptr [ebx + 0x5f4], eax"),
    ("0x6f2f12aa", "e8a1c4dcff", "call", "0x6f0bd750"),
    ("0x6f2f12af", "8b8bf4050000", "mov", "ecx, dword ptr [ebx + 0x5f4]"),
    ("0x6f2f12b5", "6a02", "push", "2"),
    ("0x6f2f12b7", "e8b45bdbff", "call", "0x6f0a6e70"),
    ("0x6f2f12bc", "51", "push", "ecx"),
    ("0x6f2f12bd", "8bc4", "mov", "eax, esp"),
    ("0x6f2f12bf", "c700000000aa", "mov", "dword ptr [eax], 0xaa000000"),
    ("0x6f2f12c5", "8b8bf4050000", "mov", "ecx, dword ptr [ebx + 0x5f4]"),
    ("0x6f2f12cb", "e8705bdbff", "call", "0x6f0a6e40"),
    ("0x6f2f12d0", "8b8bf4050000", "mov", "ecx, dword ptr [ebx + 0x5f4]"),
    ("0x6f2f12d6", "8bd3", "mov", "edx, ebx"),
    ("0x6f2f12d8", "6a00", "push", "0"),
    ("0x6f2f12da", "6a00", "push", "0"),
    ("0x6f2f12dc", "6a00", "push", "0"),
    ("0x6f2f12de", "8b410c", "mov", "eax, dword ptr [ecx + 0xc]"),
    ("0x6f2f12e1", "83e0fd", "and", "eax, 0xfffffffd"),
    ("0x6f2f12e4", "0b4110", "or", "eax, dword ptr [ecx + 0x10]"),
    ("0x6f2f12e7", "89410c", "mov", "dword ptr [ecx + 0xc], eax"),
    ("0x6f2f12ea", "b9b8c3976f", "mov", "ecx, 0x6f97c3b8"),
    ("0x6f2f12ef", "e8ccf6d9ff", "call", "0x6f0909c0"),
    ("0x6f2f12f4", "6a01", "push", "1"),
    ("0x6f2f12f6", "83ec08", "sub", "esp, 8"),
    ("0x6f2f12f9", "8983f8050000", "mov", "dword ptr [ebx + 0x5f8], eax"),
    ("0x6f2f12ff", "8d88b4000000", "lea", "ecx, [eax + 0xb4]"),
    ("0x6f2f1305", "c744240400000000", "mov", "dword ptr [esp + 4], 0"),
    ("0x6f2f130d", "c7042400000000", "mov", "dword ptr [esp], 0"),
    ("0x6f2f1314", "6a04", "push", "4"),
    ("0x6f2f1316", "56", "push", "esi"),
    ("0x6f2f1317", "6a04", "push", "4"),
    ("0x6f2f1319", "e882c5dcff", "call", "0x6f0bd8a0"),
    ("0x6f2f131e", "8b8bf8050000", "mov", "ecx, dword ptr [ebx + 0x5f8]"),
    ("0x6f2f1324", "6a01", "push", "1"),
    ("0x6f2f1326", "53", "push", "ebx"),
    ("0x6f2f1327", "6a21", "push", "0x21"),
    ("0x6f2f1329", "e862addbff", "call", "0x6f0ac090"),
    ("0x6f2f132e", "8b8bf8050000", "mov", "ecx, dword ptr [ebx + 0x5f8]"),
    ("0x6f2f1334", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f2f1336", "ff90d4000000", "call", "dword ptr [eax + 0xd4]"),
    ("0x6f2f133c", "6a00", "push", "0"),
    ("0x6f2f133e", "53", "push", "ebx"),
    ("0x6f2f133f", "ba1d000000", "mov", "edx, 0x1d"),
    ("0x6f2f1344", "c783d805000001000000", "mov", "dword ptr [ebx + 0x5d8], 1"),
    ("0x6f2f134e", "b9cd000940", "mov", "ecx, 0x400900cd"),
    ("0x6f2f1353", "e848da0100", "call", "0x6f30eda0"),
    ("0x6f2f1358", "6a00", "push", "0"),
    ("0x6f2f135a", "53", "push", "ebx"),
    ("0x6f2f135b", "ba1e000000", "mov", "edx, 0x1e"),
    ("0x6f2f1360", "b9ce000940", "mov", "ecx, 0x400900ce"),
    ("0x6f2f1365", "e836da0100", "call", "0x6f30eda0"),
    ("0x6f2f136a", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f2f136d", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f2f1374", "59", "pop", "ecx"),
    ("0x6f2f1375", "5f", "pop", "edi"),
    ("0x6f2f1376", "5e", "pop", "esi"),
    ("0x6f2f1377", "5b", "pop", "ebx"),
    ("0x6f2f1378", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f2f137b", "33cd", "xor", "ecx, ebp"),
    ("0x6f2f137d", "e8a3fd4700", "call", "0x6f771125"),
    ("0x6f2f1382", "8be5", "mov", "esp, ebp"),
    ("0x6f2f1384", "5d", "pop", "ebp"),
    ("0x6f2f1385", "c20400", "ret", "4"),
]

SEQ_TOGGLE = [
    ("0x6f2975d0", "55", "push", "ebp"),
    ("0x6f2975d1", "8bec", "mov", "ebp, esp"),
    ("0x6f2975d3", "56", "push", "esi"),
    ("0x6f2975d4", "57", "push", "edi"),
    ("0x6f2975d5", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f2975d8", "8bf1", "mov", "esi, ecx"),
    ("0x6f2975da", "817f1001020000", "cmp", "dword ptr [edi + 0x10], 0x201"),
    ("0x6f2975e1", "7537", "jne", "0x6f29761a"),
    ("0x6f2975e3", "e868a7ffff", "call", "0x6f291d50"),
    ("0x6f2975e8", "8bc8", "mov", "ecx, eax"),
    ("0x6f2975ea", "85c9", "test", "ecx, ecx"),
    ("0x6f2975ec", "742c", "je", "0x6f29761a"),
    ("0x6f2975ee", "83be4402000000", "cmp", "dword ptr [esi + 0x244], 0"),
    ("0x6f2975f5", "7506", "jne", "0x6f2975fd"),
    ("0x6f2975f7", "83794800", "cmp", "dword ptr [ecx + 0x48], 0"),
    ("0x6f2975fb", "741d", "je", "0x6f29761a"),
    ("0x6f2975fd", "33c0", "xor", "eax, eax"),
    ("0x6f2975ff", "394148", "cmp", "dword ptr [ecx + 0x48], eax"),
    ("0x6f297602", "0f94c0", "sete", "al"),
    ("0x6f297605", "894148", "mov", "dword ptr [ecx + 0x48], eax"),
    ("0x6f297608", "8bce", "mov", "ecx, esi"),
    ("0x6f29760a", "50", "push", "eax"),
    ("0x6f29760b", "e83057ffff", "call", "0x6f28cd40"),
    ("0x6f297610", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29761a", "57", "push", "edi"),
    ("0x6f29761b", "8bce", "mov", "ecx, esi"),
    ("0x6f29761d", "e86e000000", "call", "0x6f297690"),
    ("0x6f297622", "5f", "pop", "edi"),
    ("0x6f297623", "5e", "pop", "esi"),
    ("0x6f297624", "5d", "pop", "ebp"),
    ("0x6f297625", "c20400", "ret", "4"),
]

SEQ_OPT17 = [
    ("0x6f2960d0", "56", "push", "esi"),
    ("0x6f2960d1", "8bf1", "mov", "esi, ecx"),
    ("0x6f2960d3", "e868c1ffff", "call", "0x6f292240"),
    ("0x6f2960d8", "8b8658020000", "mov", "eax, dword ptr [esi + 0x258]"),
    ("0x6f2960de", "8b90f0010000", "mov", "edx, dword ptr [eax + 0x1f0]"),
    ("0x6f2960e4", "8b8664020000", "mov", "eax, dword ptr [esi + 0x264]"),
    ("0x6f2960ea", "8b0490", "mov", "eax, dword ptr [eax + edx*4]"),
    ("0x6f2960ed", "8986ec010000", "mov", "dword ptr [esi + 0x1ec], eax"),
    ("0x6f2960f3", "b801000000", "mov", "eax, 1"),
    ("0x6f2960f8", "5e", "pop", "esi"),
    ("0x6f2960f9", "c3", "ret", ""),
]

SEQ_OPT18 = [
    ("0x6f296100", "56", "push", "esi"),
    ("0x6f296101", "8bf1", "mov", "esi, ecx"),
    ("0x6f296103", "e838c1ffff", "call", "0x6f292240"),
    ("0x6f296108", "ffb6ec010000", "push", "dword ptr [esi + 0x1ec]"),
    ("0x6f29610e", "8bce", "mov", "ecx, esi"),
    ("0x6f296110", "e8bb5c0000", "call", "0x6f29bdd0"),
    ("0x6f296115", "e866d0e4ff", "call", "0x6f0e3180"),
    ("0x6f29611a", "83f8ff", "cmp", "eax, -1"),
    ("0x6f29611d", "7425", "je", "0x6f296144"),
    ("0x6f29611f", "e8ac19d9ff", "call", "0x6f027ad0"),
    ("0x6f296124", "8b8eec010000", "mov", "ecx, dword ptr [esi + 0x1ec]"),
    ("0x6f29612a", "3b4804", "cmp", "ecx, dword ptr [eax + 4]"),
    ("0x6f29612d", "7315", "jae", "0x6f296144"),
    ("0x6f29612f", "8d14cd00000000", "lea", "edx, [ecx*8]"),
    ("0x6f296136", "2bd1", "sub", "edx, ecx"),
    ("0x6f296138", "8b4808", "mov", "ecx, dword ptr [eax + 8]"),
    ("0x6f29613b", "8b4c9118", "mov", "ecx, dword ptr [ecx + edx*4 + 0x18]"),
    ("0x6f29613f", "e84cd1e4ff", "call", "0x6f0e3290"),
    ("0x6f296144", "b801000000", "mov", "eax, 1"),
    ("0x6f296149", "5e", "pop", "esi"),
    ("0x6f29614a", "c3", "ret", ""),
]

SEQ_APPLY = [
    ("0x6f29bdd0", "55", "push", "ebp"),
    ("0x6f29bdd1", "8bec", "mov", "ebp, esp"),
    ("0x6f29bdd3", "53", "push", "ebx"),
    ("0x6f29bdd4", "8bd9", "mov", "ebx, ecx"),
    ("0x6f29bdd6", "33c0", "xor", "eax, eax"),
    ("0x6f29bdd8", "56", "push", "esi"),
    ("0x6f29bdd9", "8bb360020000", "mov", "esi, dword ptr [ebx + 0x260]"),
    ("0x6f29bddf", "85f6", "test", "esi, esi"),
    ("0x6f29bde1", "7433", "je", "0x6f29be16"),
    ("0x6f29bde3", "8b9364020000", "mov", "edx, dword ptr [ebx + 0x264]"),
    ("0x6f29bde9", "57", "push", "edi"),
    ("0x6f29bdea", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f29bded", "8d4900", "lea", "ecx, [ecx]"),
    ("0x6f29bdf0", "393a", "cmp", "dword ptr [edx], edi"),
    ("0x6f29bdf2", "740f", "je", "0x6f29be03"),
    ("0x6f29bdf4", "40", "inc", "eax"),
    ("0x6f29bdf5", "83c204", "add", "edx, 4"),
    ("0x6f29bdf8", "3bc6", "cmp", "eax, esi"),
    ("0x6f29bdfa", "72f4", "jb", "0x6f29bdf0"),
    ("0x6f29bdfc", "5f", "pop", "edi"),
    ("0x6f29bdfd", "5e", "pop", "esi"),
    ("0x6f29bdfe", "5b", "pop", "ebx"),
    ("0x6f29bdff", "5d", "pop", "ebp"),
    ("0x6f29be00", "c20400", "ret", "4"),
    ("0x6f29be03", "8b8b58020000", "mov", "ecx, dword ptr [ebx + 0x258]"),
    ("0x6f29be09", "50", "push", "eax"),
    ("0x6f29be0a", "e89183e1ff", "call", "0x6f0b41a0"),
    ("0x6f29be0f", "89bbec010000", "mov", "dword ptr [ebx + 0x1ec], edi"),
    ("0x6f29be15", "5f", "pop", "edi"),
    ("0x6f29be16", "5e", "pop", "esi"),
    ("0x6f29be17", "5b", "pop", "ebx"),
    ("0x6f29be18", "5d", "pop", "ebp"),
    ("0x6f29be19", "c20400", "ret", "4"),
]

SEQ_CHK = [
    ("0x6f28cd40", "55", "push", "ebp"),
    ("0x6f28cd41", "8bec", "mov", "ebp, esp"),
    ("0x6f28cd43", "8b913c020000", "mov", "edx, dword ptr [ecx + 0x23c]"),
    ("0x6f28cd49", "53", "push", "ebx"),
    ("0x6f28cd4a", "33db", "xor", "ebx, ebx"),
    ("0x6f28cd4c", "85d2", "test", "edx, edx"),
    ("0x6f28cd4e", "7409", "je", "0x6f28cd59"),
    ("0x6f28cd50", "399140020000", "cmp", "dword ptr [ecx + 0x240], edx"),
    ("0x6f28cd56", "0f94c3", "sete", "bl"),
    ("0x6f28cd59", "33c0", "xor", "eax, eax"),
    ("0x6f28cd5b", "394508", "cmp", "dword ptr [ebp + 8], eax"),
    ("0x6f28cd5e", "0f95c0", "setne", "al"),
    ("0x6f28cd61", "8d0445ffffffff", "lea", "eax, [eax*2 - 1]"),
    ("0x6f28cd68", "018140020000", "add", "dword ptr [ecx + 0x240], eax"),
    ("0x6f28cd6e", "8b8140020000", "mov", "eax, dword ptr [ecx + 0x240]"),
    ("0x6f28cd74", "85d2", "test", "edx, edx"),
    ("0x6f28cd76", "7412", "je", "0x6f28cd8a"),
    ("0x6f28cd78", "3bc2", "cmp", "eax, edx"),
    ("0x6f28cd7a", "750e", "jne", "0x6f28cd8a"),
    ("0x6f28cd7c", "5b", "pop", "ebx"),
    ("0x6f28cd7d", "c7450800000000", "mov", "dword ptr [ebp + 8], 0"),
    ("0x6f28cd84", "5d", "pop", "ebp"),
    ("0x6f28cd85", "e9f61d0000", "jmp", "0x6f28eb80"),
    ("0x6f28cd8a", "85db", "test", "ebx, ebx"),
    ("0x6f28cd8c", "7412", "je", "0x6f28cda0"),
    ("0x6f28cd8e", "3bc2", "cmp", "eax, edx"),
    ("0x6f28cd90", "730e", "jae", "0x6f28cda0"),
    ("0x6f28cd92", "5b", "pop", "ebx"),
    ("0x6f28cd93", "c7450801000000", "mov", "dword ptr [ebp + 8], 1"),
    ("0x6f28cd9a", "5d", "pop", "ebp"),
    ("0x6f28cd9b", "e9e01d0000", "jmp", "0x6f28eb80"),
    ("0x6f28cda0", "5b", "pop", "ebx"),
    ("0x6f28cda1", "5d", "pop", "ebp"),
    ("0x6f28cda2", "c20400", "ret", "4"),
]

SEQ_SEL = [
    ("0x6f291d50", "55", "push", "ebp"),
    ("0x6f291d51", "8bec", "mov", "ebp, esp"),
    ("0x6f291d53", "6aff", "push", "-1"),
    ("0x6f291d55", "6869fb8c6f", "push", "0x6f8cfb69"),
    ("0x6f291d5a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f291d60", "50", "push", "eax"),
    ("0x6f291d61", "83ec08", "sub", "esp, 8"),
    ("0x6f291d64", "53", "push", "ebx"),
    ("0x6f291d65", "56", "push", "esi"),
    ("0x6f291d66", "57", "push", "edi"),
    ("0x6f291d67", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f291d6c", "33c5", "xor", "eax, ebp"),
    ("0x6f291d6e", "50", "push", "eax"),
    ("0x6f291d6f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f291d72", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f291d78", "c745ec00000000", "mov", "dword ptr [ebp - 0x14], 0"),
    ("0x6f291d7f", "8bb1f4010000", "mov", "esi, dword ptr [ecx + 0x1f4]"),
    ("0x6f291d85", "85f6", "test", "esi, esi"),
    ("0x6f291d87", "741e", "je", "0x6f291da7"),
    ("0x6f291d89", "8b7608", "mov", "esi, dword ptr [esi + 8]"),
    ("0x6f291d8c", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f291d8f", "85f6", "test", "esi, esi"),
    ("0x6f291d91", "7403", "je", "0x6f291d96"),
    ("0x6f291d93", "ff4604", "inc", "dword ptr [esi + 4]"),
    ("0x6f291d96", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f291d99", "bb01000000", "mov", "ebx, 1"),
    ("0x6f291d9e", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f291da5", "eb0d", "jmp", "0x6f291db4"),
    ("0x6f291da7", "33c9", "xor", "ecx, ecx"),
    ("0x6f291da9", "bb02000000", "mov", "ebx, 2"),
    ("0x6f291dae", "894df0", "mov", "dword ptr [ebp - 0x10], ecx"),
    ("0x6f291db1", "8b75f0", "mov", "esi, dword ptr [ebp - 0x10]"),
    ("0x6f291db4", "8d7df0", "lea", "edi, [ebp - 0x10]"),
    ("0x6f291db7", "8b3f", "mov", "edi, dword ptr [edi]"),
    ("0x6f291db9", "f6c302", "test", "bl, 2"),
    ("0x6f291dbc", "7413", "je", "0x6f291dd1"),
    ("0x6f291dbe", "83e3fd", "and", "ebx, 0xfffffffd"),
    ("0x6f291dc1", "895dec", "mov", "dword ptr [ebp - 0x14], ebx"),
    ("0x6f291dc4", "85c9", "test", "ecx, ecx"),
    ("0x6f291dc6", "7409", "je", "0x6f291dd1"),
    ("0x6f291dc8", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f291dcb", "7504", "jne", "0x6f291dd1"),
    ("0x6f291dcd", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f291dcf", "ff10", "call", "dword ptr [eax]"),
    ("0x6f291dd1", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f291dd8", "f6c301", "test", "bl, 1"),
    ("0x6f291ddb", "740f", "je", "0x6f291dec"),
    ("0x6f291ddd", "85f6", "test", "esi, esi"),
    ("0x6f291ddf", "740b", "je", "0x6f291dec"),
    ("0x6f291de1", "ff4e04", "dec", "dword ptr [esi + 4]"),
    ("0x6f291de4", "7506", "jne", "0x6f291dec"),
    ("0x6f291de6", "8b16", "mov", "edx, dword ptr [esi]"),
    ("0x6f291de8", "8bce", "mov", "ecx, esi"),
    ("0x6f291dea", "ff12", "call", "dword ptr [edx]"),
    ("0x6f291dec", "8bc7", "mov", "eax, edi"),
    ("0x6f291dee", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f291df1", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f291df8", "59", "pop", "ecx"),
    ("0x6f291df9", "5f", "pop", "edi"),
    ("0x6f291dfa", "5e", "pop", "esi"),
    ("0x6f291dfb", "5b", "pop", "ebx"),
    ("0x6f291dfc", "8be5", "mov", "esp, ebp"),
    ("0x6f291dfe", "5d", "pop", "ebp"),
    ("0x6f291dff", "c3", "ret", ""),
    ("0x6f291e00", "e84bffffff", "call", "0x6f291d50"),
    ("0x6f291e05", "85c0", "test", "eax, eax"),
    ("0x6f291e07", "7404", "je", "0x6f291e0d"),
    ("0x6f291e09", "83c048", "add", "eax, 0x48"),
    ("0x6f291e0c", "c3", "ret", ""),
    ("0x6f291e0d", "33c0", "xor", "eax, eax"),
    ("0x6f291e0f", "c3", "ret", ""),
    ("0x6f291e10", "8b81f4010000", "mov", "eax, dword ptr [ecx + 0x1f4]"),
    ("0x6f291e16", "85c0", "test", "eax, eax"),
    ("0x6f291e18", "7501", "jne", "0x6f291e1b"),
    ("0x6f291e1a", "c3", "ret", ""),
    ("0x6f291e1b", "8b4008", "mov", "eax, dword ptr [eax + 8]"),
    ("0x6f291e1e", "c3", "ret", ""),
]

SEQ_TAIL = [
    ("0x6f297690", "55", "push", "ebp"),
    ("0x6f297691", "8bec", "mov", "ebp, esp"),
    ("0x6f297693", "56", "push", "esi"),
    ("0x6f297694", "6a01", "push", "1"),
    ("0x6f297696", "8bf1", "mov", "esi, ecx"),
    ("0x6f297698", "e8c36ce2ff", "call", "0x6f0be360"),
    ("0x6f29769d", "85c0", "test", "eax, eax"),
    ("0x6f29769f", "0f84bd000000", "je", "0x6f297762"),
    ("0x6f2976a5", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f2976a8", "8b4010", "mov", "eax, dword ptr [eax + 0x10]"),
    ("0x6f2976ab", "3d05020000", "cmp", "eax, 0x205"),
    ("0x6f2976b0", "774a", "ja", "0x6f2976fc"),
    ("0x6f2976b2", "7437", "je", "0x6f2976eb"),
    ("0x6f2976b4", "83f820", "cmp", "eax, 0x20"),
    ("0x6f2976b7", "0f8494000000", "je", "0x6f297751"),
    ("0x6f2976bd", "3d01020000", "cmp", "eax, 0x201"),
    ("0x6f2976c2", "0f859a000000", "jne", "0x6f297762"),
    ("0x6f2976c8", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f2976ca", "8bce", "mov", "ecx, esi"),
    ("0x6f2976cc", "ff9048010000", "call", "dword ptr [eax + 0x148]"),
    ("0x6f2976d2", "85c0", "test", "eax, eax"),
    ("0x6f2976d4", "780b", "js", "0x6f2976e1"),
    ("0x6f2976d6", "56", "push", "esi"),
    ("0x6f2976d7", "6a01", "push", "1"),
    ("0x6f2976d9", "50", "push", "eax"),
    ("0x6f2976da", "8bce", "mov", "ecx, esi"),
    ("0x6f2976dc", "e87f66ffff", "call", "0x6f28dd60"),
    ("0x6f2976e1", "b801000000", "mov", "eax, 1"),
    ("0x6f2976e6", "5e", "pop", "esi"),
    ("0x6f2976e7", "5d", "pop", "ebp"),
    ("0x6f2976e8", "c20400", "ret", "4"),
    ("0x6f2976eb", "8bce", "mov", "ecx, esi"),
    ("0x6f2976ed", "e80e450000", "call", "0x6f29bc00"),
    ("0x6f2976f2", "b801000000", "mov", "eax, 1"),
    ("0x6f2976f7", "5e", "pop", "esi"),
    ("0x6f2976f8", "5d", "pop", "ebp"),
    ("0x6f2976f9", "c20400", "ret", "4"),
    ("0x6f2976fc", "2d07020000", "sub", "eax, 0x207"),
    ("0x6f297701", "83f806", "cmp", "eax, 6"),
    ("0x6f297704", "775c", "ja", "0x6f297762"),
    ("0x6f297706", "ff24856c77296f", "jmp", "dword ptr [eax*4 + 0x6f29776c]"),
    ("0x6f29770d", "8bce", "mov", "ecx, esi"),
    ("0x6f29770f", "e86c440000", "call", "0x6f29bb80"),
    ("0x6f297714", "b801000000", "mov", "eax, 1"),
    ("0x6f297719", "5e", "pop", "esi"),
    ("0x6f29771a", "5d", "pop", "ebp"),
    ("0x6f29771b", "c20400", "ret", "4"),
    ("0x6f29771e", "8bce", "mov", "ecx, esi"),
    ("0x6f297720", "e85b410000", "call", "0x6f29b880"),
    ("0x6f297725", "b801000000", "mov", "eax, 1"),
    ("0x6f29772a", "5e", "pop", "esi"),
    ("0x6f29772b", "5d", "pop", "ebp"),
    ("0x6f29772c", "c20400", "ret", "4"),
    ("0x6f29772f", "8bce", "mov", "ecx, esi"),
    ("0x6f297731", "e86a400000", "call", "0x6f29b7a0"),
    ("0x6f297736", "b801000000", "mov", "eax, 1"),
    ("0x6f29773b", "5e", "pop", "esi"),
    ("0x6f29773c", "5d", "pop", "ebp"),
    ("0x6f29773d", "c20400", "ret", "4"),
    ("0x6f297740", "8bce", "mov", "ecx, esi"),
    ("0x6f297742", "e8e9450000", "call", "0x6f29bd30"),
    ("0x6f297747", "b801000000", "mov", "eax, 1"),
    ("0x6f29774c", "5e", "pop", "esi"),
    ("0x6f29774d", "5d", "pop", "ebp"),
    ("0x6f29774e", "c20400", "ret", "4"),
    ("0x6f297751", "8bce", "mov", "ecx, esi"),
    ("0x6f297753", "e828450000", "call", "0x6f29bc80"),
    ("0x6f297758", "b801000000", "mov", "eax, 1"),
    ("0x6f29775d", "5e", "pop", "esi"),
    ("0x6f29775e", "5d", "pop", "ebp"),
    ("0x6f29775f", "c20400", "ret", "4"),
    ("0x6f297762", "33c0", "xor", "eax, eax"),
    ("0x6f297764", "5e", "pop", "esi"),
    ("0x6f297765", "5d", "pop", "ebp"),
    ("0x6f297766", "c20400", "ret", "4"),
    ("0x6f297769", "8d4900", "lea", "ecx, [ecx]"),
    ("0x6f29776c", "0d77296f62", "or", "eax, 0x626f2977"),
    ("0x6f297771", "7729", "ja", "0x6f29779c"),
    ("0x6f297773", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f297774", "627729", "bound", "esi, qword ptr [edi + 0x29]"),
    ("0x6f297777", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f297778", "1e", "push", "ds"),
    ("0x6f297779", "7729", "ja", "0x6f2977a4"),
    ("0x6f29777b", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f29777c", "2f", "das", ""),
    ("0x6f29777d", "7729", "ja", "0x6f2977a8"),
    ("0x6f29777f", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f297780", "40", "inc", "eax"),
    ("0x6f297781", "7729", "ja", "0x6f2977ac"),
    ("0x6f297783", "6f", "outsd", "dx, dword ptr [esi]"),
    ("0x6f297784", "51", "push", "ecx"),
    ("0x6f297785", "7729", "ja", "0x6f2977b0"),
    ("0x6f297787", "6f", "outsd", "dx, dword ptr [esi]"),
]

SEQ_GWQ = [
    ("0x6f791920", "55", "push", "ebp"),
    ("0x6f791921", "8bec", "mov", "ebp, esp"),
    ("0x6f791923", "83ec08", "sub", "esp, 8"),
    ("0x6f791926", "57", "push", "edi"),
    ("0x6f791927", "8bf9", "mov", "edi, ecx"),
    ("0x6f791929", "8955fc", "mov", "dword ptr [ebp - 4], edx"),
    ("0x6f79192c", "85ff", "test", "edi, edi"),
    ("0x6f79192e", "0f8486000000", "je", "0x6f7919ba"),
    ("0x6f791934", "53", "push", "ebx"),
    ("0x6f791935", "8bdf", "mov", "ebx, edi"),
    ("0x6f791937", "83e301", "and", "ebx, 1"),
    ("0x6f79193a", "56", "push", "esi"),
    ("0x6f79193b", "6a00", "push", "0"),
    ("0x6f79193d", "8d345b", "lea", "esi, [ebx + ebx*2]"),
    ("0x6f791940", "8d04b578e6be6f", "lea", "eax, [esi*4 + 0x6fbee678]"),
    ("0x6f791947", "8bc8", "mov", "ecx, eax"),
    ("0x6f791949", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f79194c", "e8ef5e9cff", "call", "0x6f157840"),
    ("0x6f791951", "8b0cb598e6be6f", "mov", "ecx, dword ptr [esi*4 + 0x6fbee698]"),
    ("0x6f791958", "85c9", "test", "ecx, ecx"),
    ("0x6f79195a", "7e10", "jle", "0x6f79196c"),
    ("0x6f79195c", "8d642400", "lea", "esp, [esp]"),
    ("0x6f791960", "39790c", "cmp", "dword ptr [ecx + 0xc], edi"),
    ("0x6f791963", "741f", "je", "0x6f791984"),
    ("0x6f791965", "8b4908", "mov", "ecx, dword ptr [ecx + 8]"),
    ("0x6f791968", "85c9", "test", "ecx, ecx"),
    ("0x6f79196a", "7ff4", "jg", "0x6f791960"),
    ("0x6f79196c", "8b4df8", "mov", "ecx, dword ptr [ebp - 8]"),
    ("0x6f79196f", "6a00", "push", "0"),
    ("0x6f791971", "e8ea6a9cff", "call", "0x6f158460"),
    ("0x6f791976", "5e", "pop", "esi"),
    ("0x6f791977", "5b", "pop", "ebx"),
    ("0x6f791978", "b805000000", "mov", "eax, 5"),
    ("0x6f79197d", "5f", "pop", "edi"),
    ("0x6f79197e", "8be5", "mov", "esp, ebp"),
    ("0x6f791980", "5d", "pop", "ebp"),
    ("0x6f791981", "c20400", "ret", "4"),
    ("0x6f791984", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f791987", "ff75fc", "push", "dword ptr [ebp - 4]"),
    ("0x6f79198a", "e8c1cc0100", "call", "0x6f7ae650"),
    ("0x6f79198f", "8bf0", "mov", "esi, eax"),
    ("0x6f791991", "83fbff", "cmp", "ebx, -1"),
    ("0x6f791994", "7419", "je", "0x6f7919af"),
    ("0x6f791996", "83fb02", "cmp", "ebx, 2"),
    ("0x6f791999", "1bc0", "sbb", "eax, eax"),
    ("0x6f79199b", "83e301", "and", "ebx, 1"),
    ("0x6f79199e", "40", "inc", "eax"),
    ("0x6f79199f", "50", "push", "eax"),
    ("0x6f7919a0", "8d045b", "lea", "eax, [ebx + ebx*2]"),
    ("0x6f7919a3", "8d0c8578e6be6f", "lea", "ecx, [eax*4 + 0x6fbee678]"),
    ("0x6f7919aa", "e8b16a9cff", "call", "0x6f158460"),
    ("0x6f7919af", "8bc6", "mov", "eax, esi"),
    ("0x6f7919b1", "5e", "pop", "esi"),
    ("0x6f7919b2", "5b", "pop", "ebx"),
    ("0x6f7919b3", "5f", "pop", "edi"),
    ("0x6f7919b4", "8be5", "mov", "esp, ebp"),
    ("0x6f7919b6", "5d", "pop", "ebp"),
    ("0x6f7919b7", "c20400", "ret", "4"),
    ("0x6f7919ba", "b805000000", "mov", "eax, 5"),
    ("0x6f7919bf", "5f", "pop", "edi"),
    ("0x6f7919c0", "8be5", "mov", "esp, ebp"),
    ("0x6f7919c2", "5d", "pop", "ebp"),
    ("0x6f7919c3", "c20400", "ret", "4"),
]

SEQ_GWS = [
    ("0x6f30d990", "b90d000000", "mov", "ecx, 0xd"),
    ("0x6f30d995", "e81616d4ff", "call", "0x6f04efb0"),
    ("0x6f30d99a", "8b4010", "mov", "eax, dword ptr [eax + 0x10]"),
    ("0x6f30d99d", "8b4008", "mov", "eax, dword ptr [eax + 8]"),
    ("0x6f30d9a0", "85c0", "test", "eax, eax"),
    ("0x6f30d9a2", "7413", "je", "0x6f30d9b7"),
    ("0x6f30d9a4", "81b88822000054454e42", "cmp", "dword ptr [eax + 0x2288], 0x424e4554"),
    ("0x6f30d9ae", "7507", "jne", "0x6f30d9b7"),
    ("0x6f30d9b0", "8b808c220000", "mov", "eax, dword ptr [eax + 0x228c]"),
    ("0x6f30d9b6", "c3", "ret", ""),
    ("0x6f30d9b7", "33c0", "xor", "eax, eax"),
    ("0x6f30d9b9", "c3", "ret", ""),
]

for _n in BODY:
    _live = [tuple(x) for x in walk(int(BODY[_n][0], 16))[0]]
    _want = [tuple(x) for x in globals()["SEQ_" + _n]]
    _d = next((str((x, y)) for x, y in zip(_live, _want) if x != y), None)
    ck("SEQ." + _n, _live == _want and len(_live) == len(_want), "diff=%s" % _d)

# ============ 六件关键站级 pin ============
def ins_at(va):
    return next(MD.disasm(raw(va, 16), va))

# ①OK FUN_6f2dac00：门零支＝je 0x6f2dac47 落 mov eax,1;pop esi;ret 纯返 1
_i = ins_at(0x6F2DAC12)
ck("OK.gate_je", _i.mnemonic == "je" and _i.op_str == "0x6f2dac47" and _i.bytes.hex() == "7433", _i.bytes.hex())
ck("OK.zerobranch", raw(0x6F2DAC47, 6).hex() == "b8010000005e", raw(0x6F2DAC47, 6).hex())
ck("OK.qry_recv", ins_at(0x6F2DAC1D).bytes.hex() == "8b8ea0040000" and ins_at(0x6F2DAC1D).op_str == "ecx, dword ptr [esi + 0x4a0]", ins_at(0x6F2DAC1D).op_str)
ck("OK.gate_recv", ins_at(0x6F2DAC05).bytes.hex() == "8b8e2c020000" and ins_at(0x6F2DAC05).op_str == "ecx, dword ptr [esi + 0x22c]", ins_at(0x6F2DAC05).op_str)
ck("OK.store_4c0", ins_at(0x6F2DAC2C).bytes.hex() == "8986c0040000", ins_at(0x6F2DAC2C).bytes.hex())
ck("OK.ret_val", raw(0x6F2DAC37, 5).hex() == "b801000000", raw(0x6F2DAC37, 5).hex())

# ②slot21 FUN_6f2d78a0：空栈支＝xor eax,eax 后 mov eax,[eax] 无条件解引用（读 [0]）
ck("S21.evt_gate", raw(0x6F2D78A9, 7).hex() == "81781000020000", raw(0x6F2D78A9, 7).hex())
ck("S21.d8_gate", raw(0x6F2D78B6, 7).hex() == "83bed805000000", raw(0x6F2D78B6, 7).hex())
ck("S21.null_path", raw(0x6F2D78ED, 4).hex() == "33c08b00", raw(0x6F2D78ED, 4).hex())
ck("S21.top_calc", raw(0x6F2D78E5, 3).hex() == "8d0488" and raw(0x6F2D78E8, 3).hex() == "83c0fc", raw(0x6F2D78E5, 6).hex())
ck("S21.arms", raw(0x6F2D78FB, 5).hex() == "e8f04fffff" and raw(0x6F2D790F, 5).hex() == "e8bc320000" and raw(0x6F2D7923, 5).hex() == "e8f8fed7ff", "arms")
ck("S21.b500_first", raw(0x6F2D78BF, 5).hex() == "e83c3c0600", raw(0x6F2D78BF, 5).hex())

# ③BN init FUN_6f2c8120：==-1 支构造缺省串→edi=&buf[ebp-0x104]；else 支 edi=名+4；汇合 FUN_6f30e610(ecx=0x424e4554, edx=edi)
ck("BI.vt_call", raw(0x6F2C813F, 6).hex() == "ff9048010000", raw(0x6F2C813F, 6).hex())
ck("BI.m1_gate", raw(0x6F2C8153, 3).hex() == "83ffff" and ins_at(0x6F2C8156).op_str == "0x6f2c81a6", raw(0x6F2C8153, 3).hex())
ck("BI.fmt_ptr", raw(0x6F2C8185, 5).hex() == "68a455986f", raw(0x6F2C8185, 5).hex())
ck("BI.iat578", raw(0x6F2C8196, 5).hex() == "e83984e5ff", raw(0x6F2C8196, 5).hex())
ck("BI.edi_buf", raw(0x6F2C819E, 6).hex() == "8dbdfcfeffff", raw(0x6F2C819E, 6).hex())
ck("BI.edi_name", raw(0x6F2C81BE, 3).hex() == "8d7804", raw(0x6F2C81BE, 3).hex())
ck("BI.callee_edx", raw(0x6F2C81DF, 2).hex() == "8bd7", raw(0x6F2C81DF, 2).hex())
ck("BI.fourcc", raw(0x6F2C81E1, 5).hex() == "b954454e42", raw(0x6F2C81E1, 5).hex())
ck("BI.eda0_ecx", raw(0x6F2C81D5, 5).hex() == "b9c8000940", raw(0x6F2C81D5, 5).hex())
ck("BI.susp", raw(0x6F2C81F2, 7).hex() == "830de862b66f01", raw(0x6F2C81F2, 7).hex())
ck("BI.c700_edx", raw(0x6F2C81F9, 5).hex() == "ba00020000", raw(0x6F2C81F9, 5).hex())

# ④gateway FUN_6f2f1190：取串键＝FUN_6f090b00 的 ECX＝键串指针；0x200＝缓冲界；code1 支＝死码保形；
#   成功支八步＋双注册 id 对 {0x400900cd/0x1d, 0x400900ce/0x1e}＋+0x5d8=1 写站
ck("GW.copy501", raw(0x6F2F11D6, 5).hex() == "e859f4e2ff", raw(0x6F2F11D6, 5).hex())
ck("GW.qry_call", raw(0x6F2F11EB, 5).hex() == "e830074a00", raw(0x6F2F11EB, 5).hex())
ck("GW.key_def", raw(0x6F2F120C, 5).hex() == "b91857976f", raw(0x6F2F120C, 5).hex())
ck("GW.key_e", raw(0x6F2F1221, 5).hex() == "b968f4976f", raw(0x6F2F1221, 5).hex())
ck("GW.key_5", raw(0x6F2F1228, 5).hex() == "b90057976f", raw(0x6F2F1228, 5).hex())
ck("GW.fetch_buf", raw(0x6F2F11F7, 6).hex() == "8d95f0fdffff", raw(0x6F2F11F7, 6).hex())
ck("GW.dead_cmp1", raw(0x6F2F1216, 3).hex() == "83fe01", raw(0x6F2F1216, 3).hex())
ck("GW.popup_push", raw(0x6F2F1232, 10).hex() == "6a016a046a006a006a00", raw(0x6F2F1232, 10).hex())
ck("GW.popup_ecx", raw(0x6F2F1242, 5).hex() == "b901000000", raw(0x6F2F1242, 5).hex())
ck("GW.mark_d8", raw(0x6F2F1344, 10).hex() == "c783d805000001000000", raw(0x6F2F1344, 10).hex())
ck("GW.eda0cd", raw(0x6F2F134E, 5).hex() == "b9cd000940", raw(0x6F2F134E, 5).hex())
ck("GW.eda0ce", raw(0x6F2F1360, 5).hex() == "b9ce000940", raw(0x6F2F1360, 5).hex())
ck("GW.factory_ecx", raw(0x6F2F12EA, 5).hex() == "b9b8c3976f", raw(0x6F2F12EA, 5).hex())
ck("GW.assert_call", raw(0x6F2F1262, 5).hex() == "e8c1f3e2ff", raw(0x6F2F1262, 5).hex())

# ⑤档案行 +0x48：toggle 门＝+0x244!=0 ∨ +0x48!=0；sete 翻转；FUN_6f28cd40(ecx=this, push 新值)；无条件尾站
ck("TG.gate244", raw(0x6F2975EE, 6).hex() == "83be44020000", raw(0x6F2975EE, 6).hex())
ck("TG.gate48", raw(0x6F2975F7, 3).hex() == "837948", raw(0x6F2975F7, 3).hex())
ck("TG.sete", raw(0x6F297602, 3).hex() == "0f94c0", raw(0x6F297602, 3).hex())
ck("TG.store48", raw(0x6F297605, 3).hex() == "894148", raw(0x6F297605, 3).hex())
ck("TG.chk_call", raw(0x6F29760B, 5).hex() == "e83057ffff", raw(0x6F29760B, 5).hex())
ck("TG.dirty210", raw(0x6F297610, 10).hex() == "c7861002000001000000", raw(0x6F297610, 10).hex())
ck("TG.tail", raw(0x6F29761D, 5).hex() == "e86e000000", raw(0x6F29761D, 5).hex())

# ⑥Options case0x17/0x18：+0x1ec＝[[+0x264][[[+0x258]+0x1f0]]]；case0x18 刷新＝id<[q+4] 门→[[[q+8]+id*28+0x18]]→FUN_6f0e3290
ck("O17.idx", raw(0x6F2960D8, 6).hex() == "8b8658020000", raw(0x6F2960D8, 6).hex())
ck("O17.f1f0", raw(0x6F2960DE, 6).hex() == "8b90f0010000", raw(0x6F2960DE, 6).hex())
ck("O17.store", raw(0x6F2960ED, 6).hex() == "8986ec010000", raw(0x6F2960ED, 6).hex())
ck("O18.stride", raw(0x6F29612F, 7).hex() == "8d14cd00000000", raw(0x6F29612F, 7).hex())
ck("O18.sub", raw(0x6F296136, 2).hex() == "2bd1", raw(0x6F296136, 2).hex())
ck("O18.elem", raw(0x6F29613B, 4).hex() == "8b4c9118", raw(0x6F29613B, 4).hex())
ck("O18.bound", raw(0x6F29612A, 3).hex() == "3b4804", raw(0x6F29612A, 3).hex())

# FUN_6f29bdd0：线性扫 [+0x264]（界 [+0x260]）→命中 FUN_6f0b41a0(ecx=[+0x258], idx)＋[+0x1ec]=id；miss 纯返
ck("AP.cnt", raw(0x6F29BDD9, 6).hex() == "8bb360020000", raw(0x6F29BDD9, 6).hex())
ck("AP.hit_recv", raw(0x6F29BE03, 6).hex() == "8b8b58020000", raw(0x6F29BE03, 6).hex())
ck("AP.store", raw(0x6F29BE0F, 6).hex() == "89bbec010000", raw(0x6F29BE0F, 6).hex())

# FUN_6f28cd40：+0x240±1（arg?+1:-1）＋到阈→[ebp+8]=0 尾跳 0x6f28eb80；从阈回落→[ebp+8]=1 尾跳；0x6f28eb80＝[+0x244]=arg＋[+0x210]=1
ck("CK.ld23c", raw(0x6F28CD43, 6).hex() == "8b913c020000", raw(0x6F28CD43, 6).hex())
ck("CK.lea", raw(0x6F28CD61, 7).hex() == "8d0445ffffffff", raw(0x6F28CD61, 7).hex())
ck("CK.add240", raw(0x6F28CD68, 6).hex() == "018140020000", raw(0x6F28CD68, 6).hex())
ck("CK.tail_e9", raw(0x6F28CD85, 5).hex() == "e9f61d0000" and 0x6F28CD85 + 5 + 7670 == 0x6F28EB80, hex(0x6F28CD85 + 5 + 7670))
ck("SET244.body", raw(0x6F28EB86, 6).hex() == "898144020000" and raw(0x6F28EB8C, 10).hex() == "c7811002000001000000", raw(0x6F28EB86, 6).hex())

# FUN_6f291d50＝[+0x1f4][+8] 选中行对象 getter（引用计数管理）；thunk 0x6f291e00＝&选中行+0x48；thunk 0x6f291e10＝[[+0x1f4]+8]
ck("SEL.f1f4", raw(0x6F291D7F, 6).hex() == "8bb1f4010000", raw(0x6F291D7F, 6).hex())
ck("SEL.payload", raw(0x6F291D89, 3).hex() == "8b7608", raw(0x6F291D89, 3).hex())
ck("SEL.addref", raw(0x6F291D93, 3).hex() == "ff4604", raw(0x6F291D93, 3).hex())
ck("THUNK48.add", raw(0x6F291E09, 3).hex() == "83c048", raw(0x6F291E09, 3).hex())
ck("THUNK8.body", raw(0x6F291E10, 6).hex() == "8b81f4010000", raw(0x6F291E10, 6).hex())

# 0x6f297690＝档案板转发体：可见门→{0x205→29bc00, 0x20/0x20d→29bc80, 0x201→vt+0x148→FUN_6f28dd60(idx,1,this),
#   0x207/0x20a/0x20b/0x20c→29bb80/29b880/29b7a0/29bd30, 空臂 0x208/0x209→返 0, default→返 0}
ck("TL.vt148", raw(0x6F2976CC, 6).hex() == "ff9048010000", raw(0x6F2976CC, 6).hex())
ck("TL.dd60", raw(0x6F2976DC, 5).hex() == "e87f66ffff", raw(0x6F2976DC, 5).hex())
ck("TL.jt", raw(0x6F297706, 7).hex() == "ff24856c77296f", raw(0x6F297706, 7).hex())
JT = [0x6f29770d, 0x6f297762, 0x6f297762, 0x6f29771e, 0x6f29772f, 0x6f297740, 0x6f297751]
ck("TL.jt_rows", [struct.unpack_from("<I", raw(0x6F29776C, 28), i * 4)[0] for i in range(7)] == JT,
   str([hex(x) for x in struct.unpack("<7I", raw(0x6F29776C, 28))]))
ck("TL.arms", raw(0x6F29770F, 5).hex() == "e86c440000" and raw(0x6F297720, 5).hex() == "e85b410000" and raw(0x6F297731, 5).hex() == "e86a400000" and raw(0x6F297742, 5).hex() == "e8e9450000" and raw(0x6F297753, 5).hex() == "e828450000", "arms")

# FUN_6f791920＝BN 会话状态查询：ecx=会话 id，edx=名串；奇偶二桶表 {0x6fbee678, 0x6fbee698}；无会话/查无→返 5；命中→FUN_6f7ae650
ck("QW.tbl1", raw(0x6F791940, 7).hex() == "8d04b578e6be6f", raw(0x6F791940, 7).hex())
ck("QW.tbl2", raw(0x6F791951, 7).hex() == "8b0cb598e6be6f", raw(0x6F791951, 7).hex())
ck("QW.eval", raw(0x6F79198A, 5).hex() == "e8c1cc0100", raw(0x6F79198A, 5).hex())
ck("QW.ret5_a", raw(0x6F791978, 5).hex() == "b805000000", raw(0x6F791978, 5).hex())
ck("QW.ret5_b", raw(0x6F7919BA, 5).hex() == "b805000000", raw(0x6F7919BA, 5).hex())

# FUN_6f30d990＝BN 会话 id getter：管理器(id=0xd)→[+0x10][+8]→[obj+0x2288]==0x424e4554→返 [obj+0x228c]
ck("WS.head", raw(0x6F30D990, 5).hex() == "b90d000000", raw(0x6F30D990, 5).hex())
ck("WS.fourcc", raw(0x6F30D9A4, 10).hex() == "81b88822000054454e42", raw(0x6F30D9A4, 10).hex())
ck("WS.sid", raw(0x6F30D9B0, 6).hex() == "8b808c220000", raw(0x6F30D9B0, 6).hex())

# FUN_6f29e8f0 弹窗调用站寄存器形对拍：五栈参（栈首=kind）＋ecx/edx 寄存器实参（Delete ecx=2 / Gateway ecx=1，edx＝文本缓冲址）
ck("POP.del_ecx", raw(0x6F2CDFE2, 5).hex() == "b902000000", raw(0x6F2CDFE2, 5).hex())
ck("POP.del_push", raw(0x6F2CDFE7, 9).hex() == "6a016a046a02566a0e", raw(0x6F2CDFE7, 9).hex())
ck("POP.del_call", raw(0x6F2CDFF0, 5).hex() == "e8fb08fdff", raw(0x6F2CDFF0, 5).hex())
ck("POP.gw_push", raw(0x6F2F1232, 10).hex() == "6a016a046a006a006a00", raw(0x6F2F1232, 10).hex())

# 串 pin（read_cstr 断言）
ck("STR.GWKEY_5", read_cstr(0x6F975700) == 'ERROR_ID_NOTINITIALIZED', str(read_cstr(0x6F975700)))
ck("STR.GWKEY_E", read_cstr(0x6F97F468) == 'ERROR_ID_NOTCONNECTED', str(read_cstr(0x6F97F468)))
ck("STR.GWKEY_DEF", read_cstr(0x6F975718) == 'NETERROR_DEFAULTERROR', str(read_cstr(0x6F975718)))
ck("STR.FMT", read_cstr(0x6F9855A4) == '%s.WAR3.battle.net;%s', str(read_cstr(0x6F9855A4)))
ck("STR.EVT", read_cstr(0x6F9855BC) == 'BNET_CONNECT_INIT', str(read_cstr(0x6F9855BC)))
ck("STR.CPP", read_cstr(0x6F985270) == 'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\Glue/CMainMenu.cpp', str(read_cstr(0x6F985270)))

# caller 普查（E8/E9 双码）＋站宿主回扫（extent 包含核验）
CEN_OK = [("0x6f2d2628", "E8")]
CEN_SLOT21 = []
CEN_BINIT = [("0x6f2d25f5", "E8")]
CEN_GWDLG = [("0x6f2cc69e", "E8")]
CEN_TOGGLE = []
CEN_OPT17 = [("0x6f296a5c", "E8")]
CEN_OPT18 = [("0x6f296a66", "E8")]
CEN_APPLY = [("0x6f296110", "E8"), ("0x6f298682", "E8"), ("0x6f29be80", "E8")]
CEN_CHK = [("0x6f295f09", "E8"), ("0x6f29760b", "E8")]
CEN_SEL = [("0x6f291e00", "E8"), ("0x6f2975e3", "E8"), ("0x6f297843", "E8"), ("0x6f2c91f9", "E8"), ("0x6f2cdf25", "E8"), ("0x6f2cdf9d", "E8"), ("0x6f2d62bd", "E8"), ("0x6f2dc069", "E8")]
CEN_TAIL = [("0x6f29761d", "E8"), ("0x6f297805", "E8"), ("0x6f297896", "E8")]
CEN_GWQ = [("0x6f2f11eb", "E8")]
CEN_GWS = [("0x6f291f69", "E8"), ("0x6f2b01f2", "E8"), ("0x6f2b02c7", "E8"), ("0x6f2b03ee", "E8"), ("0x6f2b054e", "E8"), ("0x6f2b0933", "E8"), ("0x6f2b09f7", "E8"), ("0x6f2b0b60", "E8"), ("0x6f2b0d86", "E8"), ("0x6f2b0f86", "E8"), ("0x6f2b17ea", "E8"), ("0x6f2b235c", "E8"), ("0x6f2b30f2", "E8"), ("0x6f2b43e0", "E8"), ("0x6f2b44d6", "E8"), ("0x6f2b4593", "E8"), ("0x6f2b4604", "E8"), ("0x6f2b494f", "E8"), ("0x6f2c0a87", "E8"), ("0x6f2c0b77", "E8"), ("0x6f2c0d2b", "E8"), ("0x6f2c11d5", "E8"), ("0x6f2c1e67", "E8"), ("0x6f2c2c2e", "E8"), ("0x6f2c41c6", "E8"), ("0x6f2c4527", "E8"), ("0x6f2c4a14", "E8"), ("0x6f2c4ad1", "E8"), ("0x6f2c4b92", "E8"), ("0x6f2c56e0", "E8"), ("0x6f2c719d", "E8"), ("0x6f2c866d", "E8"), ("0x6f2c89c6", "E8"), ("0x6f2ca020", "E8"), ("0x6f2ca44c", "E8"), ("0x6f2ca4a2", "E8"), ("0x6f2ca505", "E8"), ("0x6f2ca539", "E8"), ("0x6f2cab60", "E8"), ("0x6f2cb1af", "E8"), ("0x6f2ce450", "E8"), ("0x6f2ce4b4", "E8"), ("0x6f2cf2c4", "E8"), ("0x6f2cfac7", "E8"), ("0x6f2d9666", "E8"), ("0x6f2d989d", "E8"), ("0x6f2d9c01", "E8"), ("0x6f2dc797", "E8"), ("0x6f2dccec", "E8"), ("0x6f2ddca3", "E8"), ("0x6f2e3267", "E8"), ("0x6f2e519c", "E8"), ("0x6f2e7084", "E8"), ("0x6f2ed924", "E8"), ("0x6f2eda54", "E8"), ("0x6f2edb64", "E8"), ("0x6f2ee36c", "E8"), ("0x6f2ee41e", "E8"), ("0x6f2ee523", "E8"), ("0x6f2ef219", "E8"), ("0x6f2f0dce", "E8"), ("0x6f2f11e2", "E8"), ("0x6f34dfe0", "E8")]
ck("CEN.OK", [("0x%x" % a, k) for a, k in census(0x6F2DAC00)] == [tuple(x) for x in CEN_OK], str([hex(a) for a, _ in census(0x6F2DAC00)]))
ck("CEN.SLOT21", [("0x%x" % a, k) for a, k in census(0x6F2D78A0)] == [tuple(x) for x in CEN_SLOT21], str([hex(a) for a, _ in census(0x6F2D78A0)]))
ck("CEN.BINIT", [("0x%x" % a, k) for a, k in census(0x6F2C8120)] == [tuple(x) for x in CEN_BINIT], str([hex(a) for a, _ in census(0x6F2C8120)]))
ck("CEN.GWDLG", [("0x%x" % a, k) for a, k in census(0x6F2F1190)] == [tuple(x) for x in CEN_GWDLG], str([hex(a) for a, _ in census(0x6F2F1190)]))
ck("CEN.TOGGLE", [("0x%x" % a, k) for a, k in census(0x6F2975D0)] == [tuple(x) for x in CEN_TOGGLE], str([hex(a) for a, _ in census(0x6F2975D0)]))
ck("CEN.OPT17", [("0x%x" % a, k) for a, k in census(0x6F2960D0)] == [tuple(x) for x in CEN_OPT17], str([hex(a) for a, _ in census(0x6F2960D0)]))
ck("CEN.OPT18", [("0x%x" % a, k) for a, k in census(0x6F296100)] == [tuple(x) for x in CEN_OPT18], str([hex(a) for a, _ in census(0x6F296100)]))
ck("CEN.APPLY", [("0x%x" % a, k) for a, k in census(0x6F29BDD0)] == [tuple(x) for x in CEN_APPLY], str([hex(a) for a, _ in census(0x6F29BDD0)]))
ck("CEN.CHK", [("0x%x" % a, k) for a, k in census(0x6F28CD40)] == [tuple(x) for x in CEN_CHK], str([hex(a) for a, _ in census(0x6F28CD40)]))
ck("CEN.SEL", [("0x%x" % a, k) for a, k in census(0x6F291D50)] == [tuple(x) for x in CEN_SEL], str([hex(a) for a, _ in census(0x6F291D50)]))
ck("CEN.TAIL", [("0x%x" % a, k) for a, k in census(0x6F297690)] == [tuple(x) for x in CEN_TAIL], str([hex(a) for a, _ in census(0x6F297690)]))
ck("CEN.GWQ", [("0x%x" % a, k) for a, k in census(0x6F791920)] == [tuple(x) for x in CEN_GWQ], str([hex(a) for a, _ in census(0x6F791920)]))
ck("CEN.GWS", [("0x%x" % a, k) for a, k in census(0x6F30D990)] == [tuple(x) for x in CEN_GWS], str([hex(a) for a, _ in census(0x6F30D990)]))

HOST_WANT = {
    "0x6f295f09": ("0x6f295f00", "0x6f295f17", "ret_cc9"),
    "0x6f296a5c": ("0x6f296850", "0x6f296ad4", "hit_cc"),
    "0x6f296a66": ("0x6f296850", "0x6f296ad4", "hit_cc"),
    "0x6f297805": ("0x6f297790", "0x6f297828", "hit_cc"),
    "0x6f297843": ("0x6f297830", "0x6f2978a1", "ret_cc15"),
    "0x6f297896": ("0x6f297830", "0x6f2978a1", "ret_cc15"),
    "0x6f29ab0f": ("0x6f29ab00", "0x6f29ab1c", "jmp_tail_cc4"),
    "0x6f2c91f9": ("0x6f2c91f0", "0x6f2c921f", "ret_cc1"),
    "0x6f2cdf25": ("0x6f2cdf10", "0x6f2cdf72", "ret_cc14"),
    "0x6f2cdf9d": ("0x6f2cdf80", "0x6f2ce005", "ret_cc11"),
    "0x6f2d62bd": ("0x6f2d62a0", "0x6f2d63e7", "ret_cc9"),
    "0x6f2d95a4": ("0x6f2d9590", "0x6f2d95c0", "ret_seamless_prologue"),
    "0x6f2d95d4": ("0x6f2d95c0", "0x6f2d95f0", "ret_seamless_prologue"),
    "0x6f2dc069": ("0x6f2dc060", "0x6f2dc096", "jmp_tail_cc10"),
}

for _st, _w in HOST_WANT.items():
    _h = host_of(int(_st, 16))
    if _w is None:
        ck("HOST." + _st, _h is None, str(_h))
    else:
        ck("HOST." + _st, _h is not None and hex(_h[0]) == _w[0] and hex(_h[1]) == _w[1] and _h[2] == _w[2],
           "got=%s want=%s" % (str(_h), str(_w)))

# ============ 摘要 ============
CEN_ORDER = ["OK", "SLOT21", "BINIT", "GWDLG", "TOGGLE", "OPT17", "OPT18", "APPLY", "CHK", "SEL", "TAIL", "GWQ", "GWS"]


def build_summary():
    Ls = []
    Ls.append("# MENU-CWIRE-EV 摘要（menu 台账本窗节·零桥 capstone PE 直读·机械生成）")
    Ls.append("# 源数据：Game.dll sha256=" + SHA)
    Ls.append("# 面：R497 沿留③六件（OK 门零支/slot21 空栈/init==-1 续链/gateway 取串键/+0x48 语义/Options case0x17-0x18）")
    Ls.append("# ＋0x6f297690 转发体＋GWQ/GWS 会话查询对＋弹窗调用站对拍＋普查 host_of")
    Ls.append("# 计数：体 %d 全 SEQ %d 元组＋串 %d＋跳表 7＋普查 %d 站＋宿主回扫 %d 站" % (
        len(BODY), sum(len(globals()["SEQ_" + _n]) for _n in BODY), 6,
        85, 14))
    Ls.append("")
    Ls.append("== OK 0x6F2DAC00..0x6F2DAC4E kind=ret_cc2 insns=24 head=568bf16a ==")
    for (a, hx, mn, ops) in SEQ_OK:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== SLOT21 0x6F2D78A0..0x6F2D793E kind=ret_cc2 insns=52 head=558bec8b ==")
    for (a, hx, mn, ops) in SEQ_SLOT21:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== BINIT 0x6F2C8120..0x6F2C821A kind=ret_cc6 insns=70 head=558bec81 ==")
    for (a, hx, mn, ops) in SEQ_BINIT:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== GWDLG 0x6F2F1190..0x6F2F1388 kind=ret_cc8 insns=142 head=558bec6a ==")
    for (a, hx, mn, ops) in SEQ_GWDLG:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== TOGGLE 0x6F2975D0..0x6F297628 kind=ret_cc8 insns=31 head=558bec56 ==")
    for (a, hx, mn, ops) in SEQ_TOGGLE:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== OPT17 0x6F2960D0..0x6F2960FA kind=ret_cc6 insns=11 head=568bf1e8 ==")
    for (a, hx, mn, ops) in SEQ_OPT17:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== OPT18 0x6F296100..0x6F29614B kind=ret_cc5 insns=21 head=568bf1e8 ==")
    for (a, hx, mn, ops) in SEQ_OPT18:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== APPLY 0x6F29BDD0..0x6F29BE1C kind=ret_cc4 insns=33 head=558bec53 ==")
    for (a, hx, mn, ops) in SEQ_APPLY:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== CHK 0x6F28CD40..0x6F28CDA5 kind=ret_cc11 insns=34 head=558bec8b ==")
    for (a, hx, mn, ops) in SEQ_CHK:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== SEL 0x6F291D50..0x6F291E1F kind=ret_cc1 insns=77 head=558bec6a ==")
    for (a, hx, mn, ops) in SEQ_SEL:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== TAIL 0x6F297690..0x6F297788 kind=hit_cc insns=93 head=558bec56 ==")
    for (a, hx, mn, ops) in SEQ_TAIL:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== GWQ 0x6F791920..0x6F7919C6 kind=ret_cc10 insns=63 head=558bec83 ==")
    for (a, hx, mn, ops) in SEQ_GWQ:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== GWS 0x6F30D990..0x6F30D9BA kind=ret_cc6 insns=12 head=b90d0000 ==")
    for (a, hx, mn, ops) in SEQ_GWS:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== 串 pin ==")
    Ls.append("  GWKEY_5 @0x6F975700 = " + repr(read_cstr(0x6F975700)))
    Ls.append("  GWKEY_E @0x6F97F468 = " + repr(read_cstr(0x6F97F468)))
    Ls.append("  GWKEY_DEF @0x6F975718 = " + repr(read_cstr(0x6F975718)))
    Ls.append("  FMT @0x6F9855A4 = " + repr(read_cstr(0x6F9855A4)))
    Ls.append("  EVT @0x6F9855BC = " + repr(read_cstr(0x6F9855BC)))
    Ls.append("  CPP @0x6F985270 = " + repr(read_cstr(0x6F985270)))
    Ls.append("")
    Ls.append("== 跳表 0x6f29776c ==")
    for i, v in enumerate(JT):
        Ls.append("  [%d] event=0x%x -> 0x%x" % (i, 0x207 + i, v))
    Ls.append("")
    Ls.append("== 普查站 ==")
    for _n in CEN_ORDER:
        Ls.append("  " + _n + ": " + str([(a, k) for a, k in globals()["CEN_" + _n]]))
    Ls.append("")
    Ls.append("== 站宿主 ==")
    for _st, _w in sorted(HOST_WANT.items()):
        Ls.append("  " + _st + " -> " + str(_w))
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
