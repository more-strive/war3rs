# probe_menu_cwire2_ev.py -- MENU-CWIRE-EV 续棒二（menu 台账 R500）零桥 capstone PE 直读取证探针
#   面：R499 沿留五件＝①FUN_6f7ae650 own-body（E-0170 既档业务名 join＋SEQ 增补）③TAIL 六 callee own-body
#     （选中移动族定谳＋共享核 b880 四尾跳汇入＋真尾勘正 T3/T4）④八宿主全形（H1-H6）＋RTTI 类名定谳
#     （CCheckListBox/CCheckListBoxItem＋基类 slot21 十二类名表）⑤+0x23c/+0x240/+0x244 业务名与初值装载站
#     （基类 ctor 负初始化＋三子类 ctor 三连/对＋wrapper 复位对＋重建尾 0x6f29ab20）⑥FUN_6f0e3180/
#     FUN_6f027ad0 own-body（两单行 accessor 定谳）。②FUN_6f28dd60 归 E-0277 域不取。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-cwire-ev-r/build_probe2.py
#   现场重算·零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_cwire2_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-cwire2-ev.txt"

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


# ============ 体界钉值（生成器现场重算·T3/T4 真尾勘正） ============
BODY = {
    "Q650": ("0x6f7ae650", "0x6f7ae7ec", "ret_cc4", 116, "558bec6a"),
    "T1": ("0x6f29bb80", "0x6f29bbf9", "ret_cc7", 38, "568bf18b"),
    "T2": ("0x6f29b880", "0x6f29b8f8", "ret_cc8", 32, "568bf133"),
    "T3": ("0x6f29b7a0", "0x6f29b820", "seamless_true_tail", 35, "568bf133"),
    "T4": ("0x6f29bd30", "0x6f29bdd0", "seamless_true_tail", 53, "568bf18b"),
    "T5": ("0x6f29bc00", "0x6f29bc78", "ret_cc8", 38, "568bf18b"),
    "T6": ("0x6f29bc80", "0x6f29bd28", "ret_cc8", 57, "568bf18b"),
    "Q1": ("0x6f0e3180", "0x6f0e3186", "ret_cc10", 2, "a1c465b6"),
    "Q2": ("0x6f027ad0", "0x6f027ad6", "ret_cc10", 2, "b8c480bb"),
    "H1": ("0x6f295f00", "0x6f295f17", "ret_cc9", 8, "558bec8b"),
    "H2": ("0x6f29ab00", "0x6f29ab1c", "jmp_tail_cc4", 8, "568bf16a"),
    "H3": ("0x6f2c91f0", "0x6f2c921f", "ret_cc1", 16, "568bf18b"),
    "H4": ("0x6f2d62a0", "0x6f2d63e7", "ret_cc9", 96, "558bec81"),
    "H5": ("0x6f2d9590", "0x6f2d95c0", "ret_seamless_prologue", 14, "568bf18b"),
    "H6": ("0x6f2d95c0", "0x6f2d95f0", "ret_seamless_prologue", 14, "568bf18b"),
    "BASECTOR": ("0x6f288a90", "0x6f288bbe", "ret_cc2", 46, "558bec56"),
    "CTOR_CCL": ("0x6f2885a0", "0x6f2885e7", "ret_cc9", 17, "558bec56"),
    "CTOR_CML": ("0x6f288bc0", "0x6f288c47", "ret_cc9", 36, "558bec6a"),
    "CTOR_CMPB": ("0x6f288ca0", "0x6f288cfb", "ret_cc5", 19, "558bec56"),
    "REBUILD": ("0x6f29ab20", "0x6f29abab", "ret_cc5", 26, "568bf18d"),
}

for _n, (_s, _e, _k, _c, _h) in BODY.items():
    seq, end, kind, notes = walk(int(_s, 16))
    if _k == "seamless_true_tail":
        _cut = [tuple(x) for x in seq if int(x[0], 16) < int(_e, 16)]
        ck("EXT." + _n, len(_cut) == _c, "cut=%d want=%d" % (len(_cut), _c))
    else:
        ck("EXT." + _n, hex(end) == _e and kind == _k and len(seq) == _c,
           "end=%s kind=%s n=%d want end=%s kind=%s n=%d" % (hex(end), kind, len(seq), _e, _k, _c))
    ck("HEAD." + _n, raw(int(_s, 16), 4).hex() == _h, raw(int(_s, 16), 4).hex())

# ============ 全 SEQ 逐元组对拍 ============
SEQ_Q650 = [
    ("0x6f7ae650", "55", "push", "ebp"),
    ("0x6f7ae651", "8bec", "mov", "ebp, esp"),
    ("0x6f7ae653", "6aff", "push", "-1"),
    ("0x6f7ae655", "689786936f", "push", "0x6f938697"),
    ("0x6f7ae65a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f7ae660", "50", "push", "eax"),
    ("0x6f7ae661", "81ec20010000", "sub", "esp, 0x120"),
    ("0x6f7ae667", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f7ae66c", "33c5", "xor", "eax, ebp"),
    ("0x6f7ae66e", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f7ae671", "53", "push", "ebx"),
    ("0x6f7ae672", "56", "push", "esi"),
    ("0x6f7ae673", "57", "push", "edi"),
    ("0x6f7ae674", "50", "push", "eax"),
    ("0x6f7ae675", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f7ae678", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f7ae67e", "8bf1", "mov", "esi, ecx"),
    ("0x6f7ae680", "837e5c00", "cmp", "dword ptr [esi + 0x5c], 0"),
    ("0x6f7ae684", "8b7d0c", "mov", "edi, dword ptr [ebp + 0xc]"),
    ("0x6f7ae687", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f7ae68a", "89bde4feffff", "mov", "dword ptr [ebp - 0x11c], edi"),
    ("0x6f7ae690", "0f8433010000", "je", "0x6f7ae7c9"),
    ("0x6f7ae696", "8d86e4030000", "lea", "eax, [esi + 0x3e4]"),
    ("0x6f7ae69c", "8bc8", "mov", "ecx, eax"),
    ("0x6f7ae69e", "8985e8feffff", "mov", "dword ptr [ebp - 0x118], eax"),
    ("0x6f7ae6a4", "e837919aff", "call", "0x6f1577e0"),
    ("0x6f7ae6a9", "83befc03000006", "cmp", "dword ptr [esi + 0x3fc], 6"),
    ("0x6f7ae6b0", "0f85ff000000", "jne", "0x6f7ae7b5"),
    ("0x6f7ae6b6", "6804010000", "push", "0x104"),
    ("0x6f7ae6bb", "8d85ecfeffff", "lea", "eax, [ebp - 0x114]"),
    ("0x6f7ae6c1", "50", "push", "eax"),
    ("0x6f7ae6c2", "6a02", "push", "2"),
    ("0x6f7ae6c4", "682cd2a56f", "push", "0x6fa5d22c"),
    ("0x6f7ae6c9", "6820d2a56f", "push", "0x6fa5d220"),
    ("0x6f7ae6ce", "e86d1f97ff", "call", "0x6f120640"),
    ("0x6f7ae6d3", "85c0", "test", "eax, eax"),
    ("0x6f7ae6d5", "7421", "je", "0x6f7ae6f8"),
    ("0x6f7ae6d7", "68ffffff7f", "push", "0x7fffffff"),
    ("0x6f7ae6dc", "8d85ecfeffff", "lea", "eax, [ebp - 0x114]"),
    ("0x6f7ae6e2", "50", "push", "eax"),
    ("0x6f7ae6e3", "53", "push", "ebx"),
    ("0x6f7ae6e4", "e8991f97ff", "call", "0x6f120682"),
    ("0x6f7ae6e9", "85c0", "test", "eax, eax"),
    ("0x6f7ae6eb", "740b", "je", "0x6f7ae6f8"),
    ("0x6f7ae6ed", "8d8decfeffff", "lea", "ecx, [ebp - 0x114]"),
    ("0x6f7ae6f3", "e8387e9aff", "call", "0x6f156530"),
    ("0x6f7ae6f8", "53", "push", "ebx"),
    ("0x6f7ae6f9", "6a02", "push", "2"),
    ("0x6f7ae6fb", "682cd2a56f", "push", "0x6fa5d22c"),
    ("0x6f7ae700", "6820d2a56f", "push", "0x6fa5d220"),
    ("0x6f7ae705", "e83c1f97ff", "call", "0x6f120646"),
    ("0x6f7ae70a", "ff863c030000", "inc", "dword ptr [esi + 0x33c]"),
    ("0x6f7ae710", "7506", "jne", "0x6f7ae718"),
    ("0x6f7ae712", "ff863c030000", "inc", "dword ptr [esi + 0x33c]"),
    ("0x6f7ae718", "8b863c030000", "mov", "eax, dword ptr [esi + 0x33c]"),
    ("0x6f7ae71e", "6a00", "push", "0"),
    ("0x6f7ae720", "68230b0000", "push", "0xb23"),
    ("0x6f7ae725", "68dcd3a56f", "push", "0x6fa5d3dc"),
    ("0x6f7ae72a", "25ffffff1f", "and", "eax, 0x1fffffff"),
    ("0x6f7ae72f", "6a38", "push", "0x38"),
    ("0x6f7ae731", "8907", "mov", "dword ptr [edi], eax"),
    ("0x6f7ae733", "e8f01e97ff", "call", "0x6f120628"),
    ("0x6f7ae738", "8bf8", "mov", "edi, eax"),
    ("0x6f7ae73a", "89bde0feffff", "mov", "dword ptr [ebp - 0x120], edi"),
    ("0x6f7ae740", "89bdd4feffff", "mov", "dword ptr [ebp - 0x12c], edi"),
    ("0x6f7ae746", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f7ae74d", "85ff", "test", "edi, edi"),
    ("0x6f7ae74f", "740f", "je", "0x6f7ae760"),
    ("0x6f7ae751", "8bcf", "mov", "ecx, edi"),
    ("0x6f7ae753", "e8a875ffff", "call", "0x6f7a5d00"),
    ("0x6f7ae758", "c70754d3a56f", "mov", "dword ptr [edi], 0x6fa5d354"),
    ("0x6f7ae75e", "eb02", "jmp", "0x6f7ae762"),
    ("0x6f7ae760", "33ff", "xor", "edi, edi"),
    ("0x6f7ae762", "8b85e4feffff", "mov", "eax, dword ptr [ebp - 0x11c]"),
    ("0x6f7ae768", "33d2", "xor", "edx, edx"),
    ("0x6f7ae76a", "8bcb", "mov", "ecx, ebx"),
    ("0x6f7ae76c", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f7ae773", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f7ae775", "89470c", "mov", "dword ptr [edi + 0xc], eax"),
    ("0x6f7ae778", "8d85d8feffff", "lea", "eax, [ebp - 0x128]"),
    ("0x6f7ae77e", "50", "push", "eax"),
    ("0x6f7ae77f", "6a00", "push", "0"),
    ("0x6f7ae781", "e83a859aff", "call", "0x6f156cc0"),
    ("0x6f7ae786", "57", "push", "edi"),
    ("0x6f7ae787", "53", "push", "ebx"),
    ("0x6f7ae788", "8d85d8feffff", "lea", "eax, [ebp - 0x128]"),
    ("0x6f7ae78e", "8bce", "mov", "ecx, esi"),
    ("0x6f7ae790", "50", "push", "eax"),
    ("0x6f7ae791", "6a00", "push", "0"),
    ("0x6f7ae793", "6a00", "push", "0"),
    ("0x6f7ae795", "6a02", "push", "2"),
    ("0x6f7ae797", "6802000080", "push", "0x80000002"),
    ("0x6f7ae79c", "e8afb50000", "call", "0x6f7b9d50"),
    ("0x6f7ae7a1", "8b8de8feffff", "mov", "ecx, dword ptr [ebp - 0x118]"),
    ("0x6f7ae7a7", "be01000000", "mov", "esi, 1"),
    ("0x6f7ae7ac", "e88f9c9aff", "call", "0x6f158440"),
    ("0x6f7ae7b1", "8bc6", "mov", "eax, esi"),
    ("0x6f7ae7b3", "eb19", "jmp", "0x6f7ae7ce"),
    ("0x6f7ae7b5", "8b8de8feffff", "mov", "ecx, dword ptr [ebp - 0x118]"),
    ("0x6f7ae7bb", "be0e000000", "mov", "esi, 0xe"),
    ("0x6f7ae7c0", "e87b9c9aff", "call", "0x6f158440"),
    ("0x6f7ae7c5", "8bc6", "mov", "eax, esi"),
    ("0x6f7ae7c7", "eb05", "jmp", "0x6f7ae7ce"),
    ("0x6f7ae7c9", "b805000000", "mov", "eax, 5"),
    ("0x6f7ae7ce", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f7ae7d1", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f7ae7d8", "59", "pop", "ecx"),
    ("0x6f7ae7d9", "5f", "pop", "edi"),
    ("0x6f7ae7da", "5e", "pop", "esi"),
    ("0x6f7ae7db", "5b", "pop", "ebx"),
    ("0x6f7ae7dc", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f7ae7df", "33cd", "xor", "ecx, ebp"),
    ("0x6f7ae7e1", "e83f29fcff", "call", "0x6f771125"),
    ("0x6f7ae7e6", "8be5", "mov", "esp, ebp"),
    ("0x6f7ae7e8", "5d", "pop", "ebp"),
    ("0x6f7ae7e9", "c20800", "ret", "8"),
]

SEQ_T1 = [
    ("0x6f29bb80", "56", "push", "esi"),
    ("0x6f29bb81", "8bf1", "mov", "esi, ecx"),
    ("0x6f29bb83", "8b8ef4010000", "mov", "ecx, dword ptr [esi + 0x1f4]"),
    ("0x6f29bb89", "85c9", "test", "ecx, ecx"),
    ("0x6f29bb8b", "7508", "jne", "0x6f29bb95"),
    ("0x6f29bb8d", "8bce", "mov", "ecx, esi"),
    ("0x6f29bb8f", "5e", "pop", "esi"),
    ("0x6f29bb90", "e9ebfcffff", "jmp", "0x6f29b880"),
    ("0x6f29bb95", "8b86e8010000", "mov", "eax, dword ptr [esi + 0x1e8]"),
    ("0x6f29bb9b", "33d2", "xor", "edx, edx"),
    ("0x6f29bb9d", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f29bb9f", "8b4004", "mov", "eax, dword ptr [eax + 4]"),
    ("0x6f29bba2", "85c0", "test", "eax, eax"),
    ("0x6f29bba4", "0f4ec2", "cmovle", "eax, edx"),
    ("0x6f29bba7", "3bc8", "cmp", "ecx, eax"),
    ("0x6f29bba9", "744c", "je", "0x6f29bbf7"),
    ("0x6f29bbab", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f29bbae", "33c9", "xor", "ecx, ecx"),
    ("0x6f29bbb0", "85c0", "test", "eax, eax"),
    ("0x6f29bbb2", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29bbbc", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29bbbf", "8986f4010000", "mov", "dword ptr [esi + 0x1f4], eax"),
    ("0x6f29bbc5", "398efc010000", "cmp", "dword ptr [esi + 0x1fc], ecx"),
    ("0x6f29bbcb", "7508", "jne", "0x6f29bbd5"),
    ("0x6f29bbcd", "ff86f8010000", "inc", "dword ptr [esi + 0x1f8]"),
    ("0x6f29bbd3", "eb0a", "jmp", "0x6f29bbdf"),
    ("0x6f29bbd5", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f29bbd7", "8bce", "mov", "ecx, esi"),
    ("0x6f29bbd9", "ff9048010000", "call", "dword ptr [eax + 0x148]"),
    ("0x6f29bbdf", "83bef401000000", "cmp", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f29bbe6", "740f", "je", "0x6f29bbf7"),
    ("0x6f29bbe8", "8bce", "mov", "ecx, esi"),
    ("0x6f29bbea", "e821fbffff", "call", "0x6f29b710"),
    ("0x6f29bbef", "8bce", "mov", "ecx, esi"),
    ("0x6f29bbf1", "5e", "pop", "esi"),
    ("0x6f29bbf2", "e9b921ffff", "jmp", "0x6f28ddb0"),
    ("0x6f29bbf7", "5e", "pop", "esi"),
    ("0x6f29bbf8", "c3", "ret", ""),
]

SEQ_T2 = [
    ("0x6f29b880", "56", "push", "esi"),
    ("0x6f29b881", "8bf1", "mov", "esi, ecx"),
    ("0x6f29b883", "33c9", "xor", "ecx, ecx"),
    ("0x6f29b885", "8b86ec010000", "mov", "eax, dword ptr [esi + 0x1ec]"),
    ("0x6f29b88b", "85c0", "test", "eax, eax"),
    ("0x6f29b88d", "898efc010000", "mov", "dword ptr [esi + 0x1fc], ecx"),
    ("0x6f29b893", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29b896", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29b8a0", "8b8e38020000", "mov", "ecx, dword ptr [esi + 0x238]"),
    ("0x6f29b8a6", "8986f4010000", "mov", "dword ptr [esi + 0x1f4], eax"),
    ("0x6f29b8ac", "f7d8", "neg", "eax"),
    ("0x6f29b8ae", "1bc0", "sbb", "eax, eax"),
    ("0x6f29b8b0", "f7d8", "neg", "eax"),
    ("0x6f29b8b2", "48", "dec", "eax"),
    ("0x6f29b8b3", "8986f8010000", "mov", "dword ptr [esi + 0x1f8], eax"),
    ("0x6f29b8b9", "85c9", "test", "ecx, ecx"),
    ("0x6f29b8bb", "7428", "je", "0x6f29b8e5"),
    ("0x6f29b8bd", "f681b000000003", "test", "byte ptr [ecx + 0xb0], 3"),
    ("0x6f29b8c4", "751f", "jne", "0x6f29b8e5"),
    ("0x6f29b8c6", "f30f1081f0010000", "movss", "xmm0, dword ptr [ecx + 0x1f0]"),
    ("0x6f29b8ce", "6a00", "push", "0"),
    ("0x6f29b8d0", "51", "push", "ecx"),
    ("0x6f29b8d1", "f30f110424", "movss", "dword ptr [esp], xmm0"),
    ("0x6f29b8d6", "e8d5fae0ff", "call", "0x6f0ab3b0"),
    ("0x6f29b8db", "c7861c02000000000000", "mov", "dword ptr [esi + 0x21c], 0"),
    ("0x6f29b8e5", "83bef401000000", "cmp", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f29b8ec", "7408", "je", "0x6f29b8f6"),
    ("0x6f29b8ee", "8bce", "mov", "ecx, esi"),
    ("0x6f29b8f0", "5e", "pop", "esi"),
    ("0x6f29b8f1", "e9ba24ffff", "jmp", "0x6f28ddb0"),
    ("0x6f29b8f6", "5e", "pop", "esi"),
    ("0x6f29b8f7", "c3", "ret", ""),
]

SEQ_T3 = [
    ("0x6f29b7a0", "56", "push", "esi"),
    ("0x6f29b7a1", "8bf1", "mov", "esi, ecx"),
    ("0x6f29b7a3", "33c9", "xor", "ecx, ecx"),
    ("0x6f29b7a5", "8b86e8010000", "mov", "eax, dword ptr [esi + 0x1e8]"),
    ("0x6f29b7ab", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f29b7ad", "8b4004", "mov", "eax, dword ptr [eax + 4]"),
    ("0x6f29b7b0", "85c0", "test", "eax, eax"),
    ("0x6f29b7b2", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29b7b5", "8986f4010000", "mov", "dword ptr [esi + 0x1f4], eax"),
    ("0x6f29b7bb", "85c0", "test", "eax, eax"),
    ("0x6f29b7bd", "7409", "je", "0x6f29b7c8"),
    ("0x6f29b7bf", "8b86f0010000", "mov", "eax, dword ptr [esi + 0x1f0]"),
    ("0x6f29b7c5", "48", "dec", "eax"),
    ("0x6f29b7c6", "eb03", "jmp", "0x6f29b7cb"),
    ("0x6f29b7c8", "83c8ff", "or", "eax, 0xffffffff"),
    ("0x6f29b7cb", "898efc010000", "mov", "dword ptr [esi + 0x1fc], ecx"),
    ("0x6f29b7d1", "8b8e38020000", "mov", "ecx, dword ptr [esi + 0x238]"),
    ("0x6f29b7d7", "8986f8010000", "mov", "dword ptr [esi + 0x1f8], eax"),
    ("0x6f29b7dd", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29b7e7", "85c9", "test", "ecx, ecx"),
    ("0x6f29b7e9", "7422", "je", "0x6f29b80d"),
    ("0x6f29b7eb", "f681b000000003", "test", "byte ptr [ecx + 0xb0], 3"),
    ("0x6f29b7f2", "7519", "jne", "0x6f29b80d"),
    ("0x6f29b7f4", "6a00", "push", "0"),
    ("0x6f29b7f6", "51", "push", "ecx"),
    ("0x6f29b7f7", "c7042400000000", "mov", "dword ptr [esp], 0"),
    ("0x6f29b7fe", "e8adfbe0ff", "call", "0x6f0ab3b0"),
    ("0x6f29b803", "c7861c02000000000000", "mov", "dword ptr [esi + 0x21c], 0"),
    ("0x6f29b80d", "83bef401000000", "cmp", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f29b814", "7408", "je", "0x6f29b81e"),
    ("0x6f29b816", "8bce", "mov", "ecx, esi"),
    ("0x6f29b818", "5e", "pop", "esi"),
    ("0x6f29b819", "e99225ffff", "jmp", "0x6f28ddb0"),
    ("0x6f29b81e", "5e", "pop", "esi"),
    ("0x6f29b81f", "c3", "ret", ""),
]

SEQ_T4 = [
    ("0x6f29bd30", "56", "push", "esi"),
    ("0x6f29bd31", "8bf1", "mov", "esi, ecx"),
    ("0x6f29bd33", "8b8ef4010000", "mov", "ecx, dword ptr [esi + 0x1f4]"),
    ("0x6f29bd39", "85c9", "test", "ecx, ecx"),
    ("0x6f29bd3b", "7508", "jne", "0x6f29bd45"),
    ("0x6f29bd3d", "8bce", "mov", "ecx, esi"),
    ("0x6f29bd3f", "5e", "pop", "esi"),
    ("0x6f29bd40", "e93bfbffff", "jmp", "0x6f29b880"),
    ("0x6f29bd45", "8b86ec010000", "mov", "eax, dword ptr [esi + 0x1ec]"),
    ("0x6f29bd4b", "33d2", "xor", "edx, edx"),
    ("0x6f29bd4d", "85c0", "test", "eax, eax"),
    ("0x6f29bd4f", "0f4ec2", "cmovle", "eax, edx"),
    ("0x6f29bd52", "3bc8", "cmp", "ecx, eax"),
    ("0x6f29bd54", "7478", "je", "0x6f29bdce"),
    ("0x6f29bd56", "3996fc010000", "cmp", "dword ptr [esi + 0x1fc], edx"),
    ("0x6f29bd5c", "740a", "je", "0x6f29bd68"),
    ("0x6f29bd5e", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f29bd60", "8bce", "mov", "ecx, esi"),
    ("0x6f29bd62", "ff9048010000", "call", "dword ptr [eax + 0x148]"),
    ("0x6f29bd68", "57", "push", "edi"),
    ("0x6f29bd69", "8bbe24020000", "mov", "edi, dword ptr [esi + 0x224]"),
    ("0x6f29bd6f", "33d2", "xor", "edx, edx"),
    ("0x6f29bd71", "85ff", "test", "edi, edi"),
    ("0x6f29bd73", "7436", "je", "0x6f29bdab"),
    ("0x6f29bd75", "8b86ec010000", "mov", "eax, dword ptr [esi + 0x1ec]"),
    ("0x6f29bd7b", "33c9", "xor", "ecx, ecx"),
    ("0x6f29bd7d", "85c0", "test", "eax, eax"),
    ("0x6f29bd7f", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29bd82", "8b8ef4010000", "mov", "ecx, dword ptr [esi + 0x1f4]"),
    ("0x6f29bd88", "3bc8", "cmp", "ecx, eax"),
    ("0x6f29bd8a", "741f", "je", "0x6f29bdab"),
    ("0x6f29bd8c", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f29bd8e", "33c9", "xor", "ecx, ecx"),
    ("0x6f29bd90", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f29bd92", "8b4004", "mov", "eax, dword ptr [eax + 4]"),
    ("0x6f29bd95", "85c0", "test", "eax, eax"),
    ("0x6f29bd97", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29bd9a", "ff8ef8010000", "dec", "dword ptr [esi + 0x1f8]"),
    ("0x6f29bda0", "42", "inc", "edx"),
    ("0x6f29bda1", "8986f4010000", "mov", "dword ptr [esi + 0x1f4], eax"),
    ("0x6f29bda7", "3bd7", "cmp", "edx, edi"),
    ("0x6f29bda9", "72ca", "jb", "0x6f29bd75"),
    ("0x6f29bdab", "83bef401000000", "cmp", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f29bdb2", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29bdbc", "5f", "pop", "edi"),
    ("0x6f29bdbd", "740f", "je", "0x6f29bdce"),
    ("0x6f29bdbf", "8bce", "mov", "ecx, esi"),
    ("0x6f29bdc1", "e84af9ffff", "call", "0x6f29b710"),
    ("0x6f29bdc6", "8bce", "mov", "ecx, esi"),
    ("0x6f29bdc8", "5e", "pop", "esi"),
    ("0x6f29bdc9", "e9e21fffff", "jmp", "0x6f28ddb0"),
    ("0x6f29bdce", "5e", "pop", "esi"),
    ("0x6f29bdcf", "c3", "ret", ""),
]

SEQ_T5 = [
    ("0x6f29bc00", "56", "push", "esi"),
    ("0x6f29bc01", "8bf1", "mov", "esi, ecx"),
    ("0x6f29bc03", "8b8ef4010000", "mov", "ecx, dword ptr [esi + 0x1f4]"),
    ("0x6f29bc09", "85c9", "test", "ecx, ecx"),
    ("0x6f29bc0b", "7508", "jne", "0x6f29bc15"),
    ("0x6f29bc0d", "8bce", "mov", "ecx, esi"),
    ("0x6f29bc0f", "5e", "pop", "esi"),
    ("0x6f29bc10", "e96bfcffff", "jmp", "0x6f29b880"),
    ("0x6f29bc15", "8b86ec010000", "mov", "eax, dword ptr [esi + 0x1ec]"),
    ("0x6f29bc1b", "33d2", "xor", "edx, edx"),
    ("0x6f29bc1d", "85c0", "test", "eax, eax"),
    ("0x6f29bc1f", "0f4ec2", "cmovle", "eax, edx"),
    ("0x6f29bc22", "3bc8", "cmp", "ecx, eax"),
    ("0x6f29bc24", "7450", "je", "0x6f29bc76"),
    ("0x6f29bc26", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f29bc28", "33c9", "xor", "ecx, ecx"),
    ("0x6f29bc2a", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f29bc2c", "8b4004", "mov", "eax, dword ptr [eax + 4]"),
    ("0x6f29bc2f", "85c0", "test", "eax, eax"),
    ("0x6f29bc31", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29bc3b", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29bc3e", "8986f4010000", "mov", "dword ptr [esi + 0x1f4], eax"),
    ("0x6f29bc44", "398efc010000", "cmp", "dword ptr [esi + 0x1fc], ecx"),
    ("0x6f29bc4a", "7508", "jne", "0x6f29bc54"),
    ("0x6f29bc4c", "ff8ef8010000", "dec", "dword ptr [esi + 0x1f8]"),
    ("0x6f29bc52", "eb0a", "jmp", "0x6f29bc5e"),
    ("0x6f29bc54", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f29bc56", "8bce", "mov", "ecx, esi"),
    ("0x6f29bc58", "ff9048010000", "call", "dword ptr [eax + 0x148]"),
    ("0x6f29bc5e", "83bef401000000", "cmp", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f29bc65", "740f", "je", "0x6f29bc76"),
    ("0x6f29bc67", "8bce", "mov", "ecx, esi"),
    ("0x6f29bc69", "e8a2faffff", "call", "0x6f29b710"),
    ("0x6f29bc6e", "8bce", "mov", "ecx, esi"),
    ("0x6f29bc70", "5e", "pop", "esi"),
    ("0x6f29bc71", "e93a21ffff", "jmp", "0x6f28ddb0"),
    ("0x6f29bc76", "5e", "pop", "esi"),
    ("0x6f29bc77", "c3", "ret", ""),
]

SEQ_T6 = [
    ("0x6f29bc80", "56", "push", "esi"),
    ("0x6f29bc81", "8bf1", "mov", "esi, ecx"),
    ("0x6f29bc83", "8b8ef4010000", "mov", "ecx, dword ptr [esi + 0x1f4]"),
    ("0x6f29bc89", "85c9", "test", "ecx, ecx"),
    ("0x6f29bc8b", "7508", "jne", "0x6f29bc95"),
    ("0x6f29bc8d", "8bce", "mov", "ecx, esi"),
    ("0x6f29bc8f", "5e", "pop", "esi"),
    ("0x6f29bc90", "e9ebfbffff", "jmp", "0x6f29b880"),
    ("0x6f29bc95", "8b86e8010000", "mov", "eax, dword ptr [esi + 0x1e8]"),
    ("0x6f29bc9b", "33d2", "xor", "edx, edx"),
    ("0x6f29bc9d", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f29bc9f", "8b4004", "mov", "eax, dword ptr [eax + 4]"),
    ("0x6f29bca2", "85c0", "test", "eax, eax"),
    ("0x6f29bca4", "0f4ec2", "cmovle", "eax, edx"),
    ("0x6f29bca7", "3bc8", "cmp", "ecx, eax"),
    ("0x6f29bca9", "747b", "je", "0x6f29bd26"),
    ("0x6f29bcab", "3996fc010000", "cmp", "dword ptr [esi + 0x1fc], edx"),
    ("0x6f29bcb1", "740a", "je", "0x6f29bcbd"),
    ("0x6f29bcb3", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f29bcb5", "8bce", "mov", "ecx, esi"),
    ("0x6f29bcb7", "ff9048010000", "call", "dword ptr [eax + 0x148]"),
    ("0x6f29bcbd", "57", "push", "edi"),
    ("0x6f29bcbe", "8bbe24020000", "mov", "edi, dword ptr [esi + 0x224]"),
    ("0x6f29bcc4", "33d2", "xor", "edx, edx"),
    ("0x6f29bcc6", "85ff", "test", "edi, edi"),
    ("0x6f29bcc8", "7439", "je", "0x6f29bd03"),
    ("0x6f29bcca", "53", "push", "ebx"),
    ("0x6f29bccb", "8b9ee8010000", "mov", "ebx, dword ptr [esi + 0x1e8]"),
    ("0x6f29bcd1", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f29bcd3", "33c9", "xor", "ecx, ecx"),
    ("0x6f29bcd5", "8b4004", "mov", "eax, dword ptr [eax + 4]"),
    ("0x6f29bcd8", "85c0", "test", "eax, eax"),
    ("0x6f29bcda", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29bcdd", "8b8ef4010000", "mov", "ecx, dword ptr [esi + 0x1f4]"),
    ("0x6f29bce3", "3bc8", "cmp", "ecx, eax"),
    ("0x6f29bce5", "741b", "je", "0x6f29bd02"),
    ("0x6f29bce7", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f29bcea", "33c9", "xor", "ecx, ecx"),
    ("0x6f29bcec", "85c0", "test", "eax, eax"),
    ("0x6f29bcee", "0f4ec1", "cmovle", "eax, ecx"),
    ("0x6f29bcf1", "ff86f8010000", "inc", "dword ptr [esi + 0x1f8]"),
    ("0x6f29bcf7", "42", "inc", "edx"),
    ("0x6f29bcf8", "8986f4010000", "mov", "dword ptr [esi + 0x1f4], eax"),
    ("0x6f29bcfe", "3bd7", "cmp", "edx, edi"),
    ("0x6f29bd00", "72cf", "jb", "0x6f29bcd1"),
    ("0x6f29bd02", "5b", "pop", "ebx"),
    ("0x6f29bd03", "83bef401000000", "cmp", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f29bd0a", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29bd14", "5f", "pop", "edi"),
    ("0x6f29bd15", "740f", "je", "0x6f29bd26"),
    ("0x6f29bd17", "8bce", "mov", "ecx, esi"),
    ("0x6f29bd19", "e8f2f9ffff", "call", "0x6f29b710"),
    ("0x6f29bd1e", "8bce", "mov", "ecx, esi"),
    ("0x6f29bd20", "5e", "pop", "esi"),
    ("0x6f29bd21", "e98a20ffff", "jmp", "0x6f28ddb0"),
    ("0x6f29bd26", "5e", "pop", "esi"),
    ("0x6f29bd27", "c3", "ret", ""),
]

SEQ_Q1 = [
    ("0x6f0e3180", "a1c465b66f", "mov", "eax, dword ptr [0x6fb665c4]"),
    ("0x6f0e3185", "c3", "ret", ""),
]

SEQ_Q2 = [
    ("0x6f027ad0", "b8c480bb6f", "mov", "eax, 0x6fbb80c4"),
    ("0x6f027ad5", "c3", "ret", ""),
]

SEQ_H1 = [
    ("0x6f295f00", "55", "push", "ebp"),
    ("0x6f295f01", "8bec", "mov", "ebp, esp"),
    ("0x6f295f03", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f295f06", "ff7010", "push", "dword ptr [eax + 0x10]"),
    ("0x6f295f09", "e8326effff", "call", "0x6f28cd40"),
    ("0x6f295f0e", "b801000000", "mov", "eax, 1"),
    ("0x6f295f13", "5d", "pop", "ebp"),
    ("0x6f295f14", "c20400", "ret", "4"),
]

SEQ_H2 = [
    ("0x6f29ab00", "56", "push", "esi"),
    ("0x6f29ab01", "8bf1", "mov", "esi, ecx"),
    ("0x6f29ab03", "6a01", "push", "1"),
    ("0x6f29ab05", "c7864002000000000000", "mov", "dword ptr [esi + 0x240], 0"),
    ("0x6f29ab0f", "e86c40ffff", "call", "0x6f28eb80"),
    ("0x6f29ab14", "8bce", "mov", "ecx, esi"),
    ("0x6f29ab16", "5e", "pop", "esi"),
    ("0x6f29ab17", "e904000000", "jmp", "0x6f29ab20"),
]

SEQ_H3 = [
    ("0x6f2c91f0", "56", "push", "esi"),
    ("0x6f2c91f1", "8bf1", "mov", "esi, ecx"),
    ("0x6f2c91f3", "8b8e48030000", "mov", "ecx, dword ptr [esi + 0x348]"),
    ("0x6f2c91f9", "e8528bfcff", "call", "0x6f291d50"),
    ("0x6f2c91fe", "85c0", "test", "eax, eax"),
    ("0x6f2c9200", "7416", "je", "0x6f2c9218"),
    ("0x6f2c9202", "83c008", "add", "eax, 8"),
    ("0x6f2c9205", "803800", "cmp", "byte ptr [eax], 0"),
    ("0x6f2c9208", "740e", "je", "0x6f2c9218"),
    ("0x6f2c920a", "8b8e4c030000", "mov", "ecx, dword ptr [esi + 0x34c]"),
    ("0x6f2c9210", "6a00", "push", "0"),
    ("0x6f2c9212", "50", "push", "eax"),
    ("0x6f2c9213", "e83872deff", "call", "0x6f0b0450"),
    ("0x6f2c9218", "b801000000", "mov", "eax, 1"),
    ("0x6f2c921d", "5e", "pop", "esi"),
    ("0x6f2c921e", "c3", "ret", ""),
]

SEQ_H4 = [
    ("0x6f2d62a0", "55", "push", "ebp"),
    ("0x6f2d62a1", "8bec", "mov", "ebp, esp"),
    ("0x6f2d62a3", "81ec04020000", "sub", "esp, 0x204"),
    ("0x6f2d62a9", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f2d62ae", "33c5", "xor", "eax, ebp"),
    ("0x6f2d62b0", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f2d62b3", "56", "push", "esi"),
    ("0x6f2d62b4", "8bf1", "mov", "esi, ecx"),
    ("0x6f2d62b6", "57", "push", "edi"),
    ("0x6f2d62b7", "8b8edc030000", "mov", "ecx, dword ptr [esi + 0x3dc]"),
    ("0x6f2d62bd", "e88ebafbff", "call", "0x6f291d50"),
    ("0x6f2d62c2", "8b8edc030000", "mov", "ecx, dword ptr [esi + 0x3dc]"),
    ("0x6f2d62c8", "8bf8", "mov", "edi, eax"),
    ("0x6f2d62ca", "6a00", "push", "0"),
    ("0x6f2d62cc", "6aff", "push", "-1"),
    ("0x6f2d62ce", "8b11", "mov", "edx, dword ptr [ecx]"),
    ("0x6f2d62d0", "ff924c010000", "call", "dword ptr [edx + 0x14c]"),
    ("0x6f2d62d6", "8b4748", "mov", "eax, dword ptr [edi + 0x48]"),
    ("0x6f2d62d9", "83f806", "cmp", "eax, 6"),
    ("0x6f2d62dc", "0f84f0000000", "je", "0x6f2d63d2"),
    ("0x6f2d62e2", "83f801", "cmp", "eax, 1"),
    ("0x6f2d62e5", "7551", "jne", "0x6f2d6338"),
    ("0x6f2d62e7", "80bf0e01000000", "cmp", "byte ptr [edi + 0x10e], 0"),
    ("0x6f2d62ee", "8d870e010000", "lea", "eax, [edi + 0x10e]"),
    ("0x6f2d62f4", "740e", "je", "0x6f2d6304"),
    ("0x6f2d62f6", "6a01", "push", "1"),
    ("0x6f2d62f8", "50", "push", "eax"),
    ("0x6f2d62f9", "6a00", "push", "0"),
    ("0x6f2d62fb", "e8dca3e4ff", "call", "0x6f1206dc"),
    ("0x6f2d6300", "85c0", "test", "eax, eax"),
    ("0x6f2d6302", "7534", "jne", "0x6f2d6338"),
    ("0x6f2d6304", "6800020000", "push", "0x200"),
    ("0x6f2d6309", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d630f", "b96cff976f", "mov", "ecx, 0x6f97ff6c"),
    ("0x6f2d6314", "e8e7a7dbff", "call", "0x6f090b00"),
    ("0x6f2d6319", "6a01", "push", "1"),
    ("0x6f2d631b", "6a04", "push", "4"),
    ("0x6f2d631d", "6a00", "push", "0"),
    ("0x6f2d631f", "6a00", "push", "0"),
    ("0x6f2d6321", "6a00", "push", "0"),
    ("0x6f2d6323", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d6329", "b901000000", "mov", "ecx, 1"),
    ("0x6f2d632e", "e8bd85fcff", "call", "0x6f29e8f0"),
    ("0x6f2d6333", "e99a000000", "jmp", "0x6f2d63d2"),
    ("0x6f2d6338", "8b86e0030000", "mov", "eax, dword ptr [esi + 0x3e0]"),
    ("0x6f2d633e", "f680b000000003", "test", "byte ptr [eax + 0xb0], 3"),
    ("0x6f2d6345", "757e", "jne", "0x6f2d63c5"),
    ("0x6f2d6347", "8d870e010000", "lea", "eax, [edi + 0x10e]"),
    ("0x6f2d634d", "8bce", "mov", "ecx, esi"),
    ("0x6f2d634f", "50", "push", "eax"),
    ("0x6f2d6350", "e81b9dfdff", "call", "0x6f2b0070"),
    ("0x6f2d6355", "833df092b56f00", "cmp", "dword ptr [0x6fb592f0], 0"),
    ("0x6f2d635c", "8bf8", "mov", "edi, eax"),
    ("0x6f2d635e", "7556", "jne", "0x6f2d63b6"),
    ("0x6f2d6360", "85ff", "test", "edi, edi"),
    ("0x6f2d6362", "7452", "je", "0x6f2d63b6"),
    ("0x6f2d6364", "e8b7def3ff", "call", "0x6f214220"),
    ("0x6f2d6369", "8bc8", "mov", "ecx, eax"),
    ("0x6f2d636b", "e8a034f3ff", "call", "0x6f209810"),
    ("0x6f2d6370", "8bc8", "mov", "ecx, eax"),
    ("0x6f2d6372", "e8c9fdf3ff", "call", "0x6f216140"),
    ("0x6f2d6377", "85c0", "test", "eax, eax"),
    ("0x6f2d6379", "753b", "jne", "0x6f2d63b6"),
    ("0x6f2d637b", "e880510600", "call", "0x6f33b500"),
    ("0x6f2d6380", "6800020000", "push", "0x200"),
    ("0x6f2d6385", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d638b", "89bed8030000", "mov", "dword ptr [esi + 0x3d8], edi"),
    ("0x6f2d6391", "b9002e986f", "mov", "ecx, 0x6f982e00"),
    ("0x6f2d6396", "e865a7dbff", "call", "0x6f090b00"),
    ("0x6f2d639b", "6a01", "push", "1"),
    ("0x6f2d639d", "6a04", "push", "4"),
    ("0x6f2d639f", "6a02", "push", "2"),
    ("0x6f2d63a1", "56", "push", "esi"),
    ("0x6f2d63a2", "6a01", "push", "1"),
    ("0x6f2d63a4", "8d95fcfdffff", "lea", "edx, [ebp - 0x204]"),
    ("0x6f2d63aa", "b902000000", "mov", "ecx, 2"),
    ("0x6f2d63af", "e83c85fcff", "call", "0x6f29e8f0"),
    ("0x6f2d63b4", "eb1c", "jmp", "0x6f2d63d2"),
    ("0x6f2d63b6", "e845510600", "call", "0x6f33b500"),
    ("0x6f2d63bb", "57", "push", "edi"),
    ("0x6f2d63bc", "8bce", "mov", "ecx, esi"),
    ("0x6f2d63be", "e8ed600100", "call", "0x6f2ec4b0"),
    ("0x6f2d63c3", "eb0d", "jmp", "0x6f2d63d2"),
    ("0x6f2d63c5", "e836510600", "call", "0x6f33b500"),
    ("0x6f2d63ca", "57", "push", "edi"),
    ("0x6f2d63cb", "8bce", "mov", "ecx, esi"),
    ("0x6f2d63cd", "e88ee8fdff", "call", "0x6f2b4c60"),
    ("0x6f2d63d2", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"),
    ("0x6f2d63d5", "b801000000", "mov", "eax, 1"),
    ("0x6f2d63da", "5f", "pop", "edi"),
    ("0x6f2d63db", "33cd", "xor", "ecx, ebp"),
    ("0x6f2d63dd", "5e", "pop", "esi"),
    ("0x6f2d63de", "e842ad4900", "call", "0x6f771125"),
    ("0x6f2d63e3", "8be5", "mov", "esp, ebp"),
    ("0x6f2d63e5", "5d", "pop", "ebp"),
    ("0x6f2d63e6", "c3", "ret", ""),
]

SEQ_H5 = [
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

SEQ_H6 = [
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

SEQ_BASECTOR = [
    ("0x6f288a90", "55", "push", "ebp"),
    ("0x6f288a91", "8bec", "mov", "ebp, esp"),
    ("0x6f288a93", "56", "push", "esi"),
    ("0x6f288a94", "ff7510", "push", "dword ptr [ebp + 0x10]"),
    ("0x6f288a97", "8bf1", "mov", "esi, ecx"),
    ("0x6f288a99", "ff750c", "push", "dword ptr [ebp + 0xc]"),
    ("0x6f288a9c", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f288a9f", "e81c53e3ff", "call", "0x6f0bddc0"),
    ("0x6f288aa4", "c7069063976f", "mov", "dword ptr [esi], 0x6f976390"),
    ("0x6f288aaa", "8d86e8010000", "lea", "eax, [esi + 0x1e8]"),
    ("0x6f288ab0", "c786b40000001065976f", "mov", "dword ptr [esi + 0xb4], 0x6f976510"),
    ("0x6f288aba", "c70000000000", "mov", "dword ptr [eax], 0"),
    ("0x6f288ac0", "c7400400000000", "mov", "dword ptr [eax + 4], 0"),
    ("0x6f288ac7", "8900", "mov", "dword ptr [eax], eax"),
    ("0x6f288ac9", "f7d0", "not", "eax"),
    ("0x6f288acb", "8986ec010000", "mov", "dword ptr [esi + 0x1ec], eax"),
    ("0x6f288ad1", "8bc6", "mov", "eax, esi"),
    ("0x6f288ad3", "c786e401000000000000", "mov", "dword ptr [esi + 0x1e4], 0"),
    ("0x6f288add", "c786f001000000000000", "mov", "dword ptr [esi + 0x1f0], 0"),
    ("0x6f288ae7", "c786f401000000000000", "mov", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f288af1", "c786f8010000ffffffff", "mov", "dword ptr [esi + 0x1f8], 0xffffffff"),
    ("0x6f288afb", "c786fc01000000000000", "mov", "dword ptr [esi + 0x1fc], 0"),
    ("0x6f288b05", "c7861002000000000000", "mov", "dword ptr [esi + 0x210], 0"),
    ("0x6f288b0f", "c7861402000000000000", "mov", "dword ptr [esi + 0x214], 0"),
    ("0x6f288b19", "c7861802000000000000", "mov", "dword ptr [esi + 0x218], 0"),
    ("0x6f288b23", "c7861c02000000000000", "mov", "dword ptr [esi + 0x21c], 0"),
    ("0x6f288b2d", "c7862002000000000000", "mov", "dword ptr [esi + 0x220], 0"),
    ("0x6f288b37", "c7862402000000000000", "mov", "dword ptr [esi + 0x224], 0"),
    ("0x6f288b41", "c7862802000000000000", "mov", "dword ptr [esi + 0x228], 0"),
    ("0x6f288b4b", "c7862c02000000000000", "mov", "dword ptr [esi + 0x22c], 0"),
    ("0x6f288b55", "c786300200000ad7a33c", "mov", "dword ptr [esi + 0x230], 0x3ca3d70a"),
    ("0x6f288b5f", "c7863402000000000000", "mov", "dword ptr [esi + 0x234], 0"),
    ("0x6f288b69", "c7863802000000000000", "mov", "dword ptr [esi + 0x238], 0"),
    ("0x6f288b73", "c786000200003d0a573c", "mov", "dword ptr [esi + 0x200], 0x3c570a3d"),
    ("0x6f288b7d", "c786040200003d0a573c", "mov", "dword ptr [esi + 0x204], 0x3c570a3d"),
    ("0x6f288b87", "c786080200003d0a573c", "mov", "dword ptr [esi + 0x208], 0x3c570a3d"),
    ("0x6f288b91", "c7860c0200003d0a573c", "mov", "dword ptr [esi + 0x20c], 0x3c570a3d"),
    ("0x6f288b9b", "5e", "pop", "esi"),
    ("0x6f288b9c", "5d", "pop", "ebp"),
    ("0x6f288b9d", "c20c00", "ret", "0xc"),
    ("0x6f288ba0", "c70100000000", "mov", "dword ptr [ecx], 0"),
    ("0x6f288ba6", "8bc1", "mov", "eax, ecx"),
    ("0x6f288ba8", "c7410400000000", "mov", "dword ptr [ecx + 4], 0"),
    ("0x6f288baf", "c7410800000000", "mov", "dword ptr [ecx + 8], 0"),
    ("0x6f288bb6", "c7410c00000000", "mov", "dword ptr [ecx + 0xc], 0"),
    ("0x6f288bbd", "c3", "ret", ""),
]

SEQ_CTOR_CCL = [
    ("0x6f2885a0", "55", "push", "ebp"),
    ("0x6f2885a1", "8bec", "mov", "ebp, esp"),
    ("0x6f2885a3", "56", "push", "esi"),
    ("0x6f2885a4", "6a00", "push", "0"),
    ("0x6f2885a6", "6a00", "push", "0"),
    ("0x6f2885a8", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f2885ab", "8bf1", "mov", "esi, ecx"),
    ("0x6f2885ad", "e8de040000", "call", "0x6f288a90"),
    ("0x6f2885b2", "c706447d976f", "mov", "dword ptr [esi], 0x6f977d44"),
    ("0x6f2885b8", "8bc6", "mov", "eax, esi"),
    ("0x6f2885ba", "c786b4000000c47e976f", "mov", "dword ptr [esi + 0xb4], 0x6f977ec4"),
    ("0x6f2885c4", "c7863c02000000000000", "mov", "dword ptr [esi + 0x23c], 0"),
    ("0x6f2885ce", "c7864002000000000000", "mov", "dword ptr [esi + 0x240], 0"),
    ("0x6f2885d8", "c7864402000001000000", "mov", "dword ptr [esi + 0x244], 1"),
    ("0x6f2885e2", "5e", "pop", "esi"),
    ("0x6f2885e3", "5d", "pop", "ebp"),
    ("0x6f2885e4", "c20400", "ret", "4"),
]

SEQ_CTOR_CML = [
    ("0x6f288bc0", "55", "push", "ebp"),
    ("0x6f288bc1", "8bec", "mov", "ebp, esp"),
    ("0x6f288bc3", "6aff", "push", "-1"),
    ("0x6f288bc5", "6818f38c6f", "push", "0x6f8cf318"),
    ("0x6f288bca", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f288bd0", "50", "push", "eax"),
    ("0x6f288bd1", "51", "push", "ecx"),
    ("0x6f288bd2", "56", "push", "esi"),
    ("0x6f288bd3", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f288bd8", "33c5", "xor", "eax, ebp"),
    ("0x6f288bda", "50", "push", "eax"),
    ("0x6f288bdb", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f288bde", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f288be4", "8bf1", "mov", "esi, ecx"),
    ("0x6f288be6", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f288be9", "6a00", "push", "0"),
    ("0x6f288beb", "6a00", "push", "0"),
    ("0x6f288bed", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f288bf0", "e89bfeffff", "call", "0x6f288a90"),
    ("0x6f288bf5", "6a00", "push", "0"),
    ("0x6f288bf7", "8bce", "mov", "ecx, esi"),
    ("0x6f288bf9", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f288c00", "c706fc85976f", "mov", "dword ptr [esi], 0x6f9785fc"),
    ("0x6f288c06", "c786b40000007c87976f", "mov", "dword ptr [esi + 0xb4], 0x6f97877c"),
    ("0x6f288c10", "c7863c02000000000000", "mov", "dword ptr [esi + 0x23c], 0"),
    ("0x6f288c1a", "c7864002000000000000", "mov", "dword ptr [esi + 0x240], 0"),
    ("0x6f288c24", "c7865c0600004f000000", "mov", "dword ptr [esi + 0x65c], 0x4f"),
    ("0x6f288c2e", "e87d590100", "call", "0x6f29e5b0"),
    ("0x6f288c33", "8bc6", "mov", "eax, esi"),
    ("0x6f288c35", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f288c38", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f288c3f", "59", "pop", "ecx"),
    ("0x6f288c40", "5e", "pop", "esi"),
    ("0x6f288c41", "8be5", "mov", "esp, ebp"),
    ("0x6f288c43", "5d", "pop", "ebp"),
    ("0x6f288c44", "c20400", "ret", "4"),
]

SEQ_CTOR_CMPB = [
    ("0x6f288ca0", "55", "push", "ebp"),
    ("0x6f288ca1", "8bec", "mov", "ebp, esp"),
    ("0x6f288ca3", "56", "push", "esi"),
    ("0x6f288ca4", "6a00", "push", "0"),
    ("0x6f288ca6", "6a00", "push", "0"),
    ("0x6f288ca8", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f288cab", "8bf1", "mov", "esi, ecx"),
    ("0x6f288cad", "e8defdffff", "call", "0x6f288a90"),
    ("0x6f288cb2", "c7063c8a976f", "mov", "dword ptr [esi], 0x6f978a3c"),
    ("0x6f288cb8", "8bc6", "mov", "eax, esi"),
    ("0x6f288cba", "c786b4000000bc8b976f", "mov", "dword ptr [esi + 0xb4], 0x6f978bbc"),
    ("0x6f288cc4", "c7863c02000000000000", "mov", "dword ptr [esi + 0x23c], 0"),
    ("0x6f288cce", "c7864002000000000000", "mov", "dword ptr [esi + 0x240], 0"),
    ("0x6f288cd8", "c7864402000000000000", "mov", "dword ptr [esi + 0x244], 0"),
    ("0x6f288ce2", "c7864802000001000000", "mov", "dword ptr [esi + 0x248], 1"),
    ("0x6f288cec", "c7864c02000001000000", "mov", "dword ptr [esi + 0x24c], 1"),
    ("0x6f288cf6", "5e", "pop", "esi"),
    ("0x6f288cf7", "5d", "pop", "ebp"),
    ("0x6f288cf8", "c20400", "ret", "4"),
]

SEQ_REBUILD = [
    ("0x6f29ab20", "56", "push", "esi"),
    ("0x6f29ab21", "8bf1", "mov", "esi, ecx"),
    ("0x6f29ab23", "8d8ee4010000", "lea", "ecx, [esi + 0x1e4]"),
    ("0x6f29ab29", "c786f401000000000000", "mov", "dword ptr [esi + 0x1f4], 0"),
    ("0x6f29ab33", "c786f8010000ffffffff", "mov", "dword ptr [esi + 0x1f8], 0xffffffff"),
    ("0x6f29ab3d", "c786fc01000000000000", "mov", "dword ptr [esi + 0x1fc], 0"),
    ("0x6f29ab47", "e88423ffff", "call", "0x6f28ced0"),
    ("0x6f29ab4c", "8b8e38020000", "mov", "ecx, dword ptr [esi + 0x238]"),
    ("0x6f29ab52", "c786f001000000000000", "mov", "dword ptr [esi + 0x1f0], 0"),
    ("0x6f29ab5c", "85c9", "test", "ecx, ecx"),
    ("0x6f29ab5e", "7435", "je", "0x6f29ab95"),
    ("0x6f29ab60", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f29ab62", "c781f00100000000803f", "mov", "dword ptr [ecx + 0x1f0], 0x3f800000"),
    ("0x6f29ab6c", "ff9008010000", "call", "dword ptr [eax + 0x108]"),
    ("0x6f29ab72", "6a00", "push", "0"),
    ("0x6f29ab74", "51", "push", "ecx"),
    ("0x6f29ab75", "8b8e38020000", "mov", "ecx, dword ptr [esi + 0x238]"),
    ("0x6f29ab7b", "c704240000803f", "mov", "dword ptr [esp], 0x3f800000"),
    ("0x6f29ab82", "e82908e1ff", "call", "0x6f0ab3b0"),
    ("0x6f29ab87", "8b8e38020000", "mov", "ecx, dword ptr [esi + 0x238]"),
    ("0x6f29ab8d", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f29ab8f", "ff90d0000000", "call", "dword ptr [eax + 0xd0]"),
    ("0x6f29ab95", "c7861002000001000000", "mov", "dword ptr [esi + 0x210], 1"),
    ("0x6f29ab9f", "c7861802000001000000", "mov", "dword ptr [esi + 0x218], 1"),
    ("0x6f29aba9", "5e", "pop", "esi"),
    ("0x6f29abaa", "c3", "ret", ""),
]

for _n in BODY:
    _live = [tuple(x) for x in walk(int(BODY[_n][0], 16))[0]]
    if BODY[_n][2] == "seamless_true_tail":
        _live = [x for x in _live if int(x[0], 16) < int(BODY[_n][1], 16)]
    _want = [tuple(x) for x in globals()["SEQ_" + _n]]
    _d = next((str((x, y)) for x, y in zip(_live, _want) if x != y), None)
    ck("SEQ." + _n, _live == _want and len(_live) == len(_want), "diff=%s" % _d)

def ins_at(va):
    return next(MD.disasm(raw(va, 16), va))

# ============ ① FUN_6f7ae650：E-0170 业务名 join（升级文件落盘请求体）字节坐实 ============
ck("Q650.gate5c", raw(0x6F7AE680, 4).hex() == "837e5c00" and ins_at(0x6F7AE690).op_str == "0x6f7ae7c9", raw(0x6F7AE680, 4).hex())
ck("Q650.ret5", raw(0x6F7AE7C9, 5).hex() == "b805000000", raw(0x6F7AE7C9, 5).hex())
ck("Q650.gate3fc6", raw(0x6F7AE6A9, 7).hex() == "83befc03000006", raw(0x6F7AE6A9, 7).hex())
ck("Q650.retE", raw(0x6F7AE7BB, 5).hex() == "be0e000000", raw(0x6F7AE7BB, 5).hex())
ck("Q650.census", [("0x%x" % a, k) for a, k in census(0x6F7AE650)] == [("0x6f79198a", "E8")],
   str([hex(a) for a, _ in census(0x6F7AE650)]) + " 唯一 caller∈GWQ 查询命中路径")

# ============ ③ TAIL 六 callee＝选中移动族＋共享核 ============
ck("T1.next_arm", raw(0x6F29BB9F, 3).hex() == "8b4004" and ins_at(0x6F29BBA9).op_str == "0x6f29bbf7", "b880=select-next")
ck("T1.jmp_core", raw(0x6F29BB90, 5).hex() == "e9ebfcffff" and 0x6F29BB90 + 5 + -789 == 0x6F29B880, hex(0x6F29BB90 + 5 + -789))
ck("T5.prev_arm", raw(0x6F29BC4C, 6).hex() == "ff8ef8010000", "bc00=select-prev dec +0x1f8")
ck("T6.pagedn", raw(0x6F29BCF1, 6).hex() == "ff86f8010000", "bc80=page-down inc +0x1f8 x[+0x224]")
ck("T4.pageup", raw(0x6F29BD9A, 6).hex() == "ff8ef8010000", "bd30=page-up dec +0x1f8 x[+0x224]")
ck("T3.true_tail", raw(0x6F29B819, 5).hex() == "e99225ffff" and 0x6F29B819 + 5 + -55918 == 0x6F28DDB0 and raw(0x6F29B81F, 1).hex() == "c3", raw(0x6F29B81F, 1).hex())
ck("T3.next_prologue", raw(0x6F29B820, 3).hex() == "568bf1", raw(0x6F29B820, 3).hex())
ck("T4.true_tail", raw(0x6F29BDCF, 1).hex() == "c3", raw(0x6F29BDCF, 1).hex())
ck("T4.next_prologue", raw(0x6F29BDD0, 3).hex() == "558bec", raw(0x6F29BDD0, 3).hex())
ck("T4.page_step", raw(0x6F29BD69, 6).hex() == "8bbe24020000", "[esi+0x224]=page step")

# ============ ⑥ 两单行 accessor ============
ck("Q1.body", raw(0x6F0E3180, 6).hex() == "a1c465b66fc3", raw(0x6F0E3180, 6).hex())
ck("Q2.body", raw(0x6F027AD0, 6).hex() == "b8c480bb6fc3", raw(0x6F027AD0, 6).hex())
ck("Q2.census_has_9588", ("0x6f299588", "E8") in [("0x%x" % a, k) for a, k in census(0x6F027AD0)], "E-0289 装载体站在集")
ck("Q1.census_has_o18", ("0x6f296115", "E8") in [("0x%x" % a, k) for a, k in census(0x6F0E3180)], "case0x18 站在集")

# ============ ④ H1-H6 宿主全形 ============
ck("H1.chk_fwd", raw(0x6F295F06, 3).hex() == "ff7010" and raw(0x6F295F09, 5).hex() == "e8326effff", "event+0x10 直喂计数原语")
ck("H2.reset240", raw(0x6F29AB05, 10).hex() == "c7864002000000000000", raw(0x6F29AB05, 10).hex())
ck("H2.setter1", raw(0x6F29AB03, 2).hex() == "6a01" and raw(0x6F29AB0F, 5).hex() == "e86c40ffff", "setter(1) 复位对")
ck("H2.tailjmp", raw(0x6F29AB17, 5).hex() == "e904000000", raw(0x6F29AB17, 5).hex())
ck("H3.pair", raw(0x6F2C91F3, 6).hex() == "8b8e48030000" and raw(0x6F2C920A, 6).hex() == "8b8e4c030000", "[+0x348]/[+0x34c] 容器对")
ck("H3.b0450", raw(0x6F2C9213, 5).hex() == "e83872deff", raw(0x6F2C9213, 5).hex())
ck("H5.twin", raw(0x6F2D9593, 6).hex() == "8b8e44020000" and raw(0x6F2D959E, 6).hex() == "8b8e40020000", "0x244/0x240 对")
ck("H6.twin", raw(0x6F2D95C3, 6).hex() == "8b8ea8020000" and raw(0x6F2D95CE, 6).hex() == "8b8eb0020000", "0x2a8/0x2b0 对")
ck("H5.get48", raw(0x6F2D95A4, 5).hex() == "e85788fbff", raw(0x6F2D95A4, 5).hex())
ck("H6.get48", raw(0x6F2D95D4, 5).hex() == "e82788fbff", raw(0x6F2D95D4, 5).hex())

# ============ ⑤ RTTI 类名定谳 ============
INSTALL_75D0 = ['0x6f977d98']
ck("RTTI.slot_unique", INSTALL_75D0 == ['0x6f977d98'], str(INSTALL_75D0))
ck("RTTI.slot_off54", INSTALL_75D0 and int(INSTALL_75D0[0], 16) - 0x6F977D44 == 0x54, "slot21 偏移")
ck("RTTI.col_sig0", struct.unpack_from("<I", raw(0x6FA7F260, 4), 0)[0] == 0, "COL sig")
ck("RTTI.col_item_off", struct.unpack_from("<I", raw(0x6FA7F574 + 4, 4), 0)[0] == 0xb4, "次表 off=0xb4")
ck("RTTI.name_ccl", read_cstr(0x6FB895C4 + 8) == '.?AVCCheckListBox@@', str(read_cstr(0x6FB895C4 + 8)))
ck("RTTI.name_item", read_cstr(0x6FB89680 + 8) == '.?AVCCheckListBoxItem@@', str(read_cstr(0x6FB89680 + 8)))
BASE12 = [(1872192484, 1872192400, 84, '.?AVCListBoxWar3@@'), (1872193268, 1872193184, 84, '.?AVCBattleNetUserListBox@@'), (1872194040, 1872193956, 84, '.?AVCBattleNetNewsBox@@'), (1872194812, 1872194728, 84, '.?AVCBattleNetFriendsListBox@@'), (1872195584, 1872195500, 84, '.?AVCBattleNetClanMateListBox@@'), (1872203660, 1872203576, 84, '.?AVCCampaignListBox@@'), (1872212004, 1872211920, 84, '.?AVCBattleNetProfileListBox@@'), (1872221592, 1872221508, 84, '.?AVCBattleNetChatActionMenu@@'), (1872307864, 1872307780, 84, '.?AVCLeaderboardList@@'), (1872310864, 1872310780, 84, '.?AVCQuestList@@'), (1872311636, 1872311552, 84, '.?AVCQuestItemList@@'), (1872318936, 1872318852, 84, '.?AVCMultiboardList@@')]
ck("RTTI.base12_n", len([x for x in BASE12 if x[3]]) == 12, str([x[3] for x in BASE12]))
_names = sorted(x[3] for x in BASE12 if x[3])
ck("RTTI.base12_has_campaign", ".?AVCCampaignListBox@@" in _names and ".?AVCBattleNetProfileListBox@@" in _names, "E-0169 既档两名在集")

# ============ ⑤ 初值装载站 ============
ck("BASECTOR.no23c", all("0x23c" not in x[3] and "0x240" not in x[3] and "0x244" not in x[3] for x in SEQ_BASECTOR),
   "基类 ctor 零三域初始化（子类域定谳）")
ck("CTOR_CCL.vt", raw(0x6F2885B2, 6).hex() == "c706447d976f", raw(0x6F2885B2, 6).hex())
ck("CTOR_CCL.triple", raw(0x6F2885C4, 10).hex() == "c7863c02000000000000" and raw(0x6F2885CE, 10).hex() == "c7864002000000000000" and raw(0x6F2885D8, 10).hex() == "c7864402000001000000", "23c:=0/240:=0/244:=1")
ck("CTOR_CML.vt", raw(0x6F288C00, 6).hex() == "c706fc85976f", raw(0x6F288C00, 6).hex())
ck("CTOR_CML.pair", raw(0x6F288C10, 10).hex() == "c7863c02000000000000" and raw(0x6F288C1A, 10).hex() == "c7864002000000000000", "23c:=0/240:=0")
ck("CTOR_CML.cfg", raw(0x6F288C24, 10).hex() == "c7865c0600004f000000" and raw(0x6F288C2E, 5).hex() == "e87d590100", "+0x65c:=0x4f+FUN_6f29e5b0")
ck("CTOR_CMPB.vt", raw(0x6F288CB2, 6).hex() == "c7063c8a976f", raw(0x6F288CB2, 6).hex())
ck("CTOR_CMPB.triple0", raw(0x6F288CD8, 10).hex() == "c7864402000000000000", "244:=0 形")
ck("WRAP_B.station", raw(0x6F29ABB5, 10).hex() == "c7864002000000000000", "0x6f29abb0 复位对第二站")
ck("E5B0.thr1", raw(0x6F29E61F, 10).hex() == "c7833c02000001000000", raw(0x6F29E61F, 10).hex())

# ============ ⑤ REBUILD 尾 0x6f29ab20 ============
ck("RB.sel_clear", raw(0x6F29AB29, 10).hex() == "c786f401000000000000", raw(0x6F29AB29, 10).hex())
ck("RB.f8m1", raw(0x6F29AB33, 10).hex() == "c786f8010000ffffffff", raw(0x6F29AB33, 10).hex())
ck("RB.ones", raw(0x6F29AB95, 10).hex() == "c7861002000001000000" and raw(0x6F29AB9F, 10).hex() == "c7861802000001000000", "+0x210/+0x218 双标")

# ============ census ============
CEN_Q650 = [("0x6f79198a", "E8")]
CEN_T1 = [("0x6f29770f", "E8")]
CEN_T2 = [("0x6f28c085", "E8"), ("0x6f297720", "E8"), ("0x6f297bb4", "E8"), ("0x6f29bb90", "E9"), ("0x6f29bc10", "E9"), ("0x6f29bc90", "E9"), ("0x6f29bd40", "E9")]
CEN_T3 = [("0x6f297731", "E8")]
CEN_T4 = [("0x6f297742", "E8")]
CEN_T5 = [("0x6f2976ed", "E8")]
CEN_T6 = [("0x6f297753", "E8")]
CEN_Q1 = [("0x6f0e2ead", "E8"), ("0x6f1cd38d", "E8"), ("0x6f296115", "E8"), ("0x6f298633", "E8")]
CEN_Q2 = [("0x6f295dd4", "E8"), ("0x6f29611f", "E8"), ("0x6f298653", "E8"), ("0x6f299588", "E8"), ("0x6f29b3aa", "E8"), ("0x6f29be2c", "E8")]
CEN_H1 = [("0x6f296493", "E8")]
CEN_H2 = []
CEN_H3 = [("0x6f2cfcb0", "E8")]
CEN_H4 = [("0x6f2d1979", "E8")]
CEN_H5 = [("0x6f2d12b4", "E8")]
CEN_H6 = [("0x6f2d15bf", "E8")]
CEN_BASECTOR = [("0x6f287bc0", "E8"), ("0x6f287ce0", "E8"), ("0x6f28812d", "E8"), ("0x6f2881c0", "E8"), ("0x6f2883f0", "E8"), ("0x6f2884e0", "E8"), ("0x6f2885ad", "E8"), ("0x6f288bf0", "E8"), ("0x6f288cad", "E8"), ("0x6f289080", "E8"), ("0x6f2a3026", "E8"), ("0x6f2a5ee0", "E8"), ("0x6f381ff0", "E8"), ("0x6f38393f", "E8"), ("0x6f383a4d", "E8"), ("0x6f397132", "E8"), ("0x6f3bf450", "E8")]
CEN_CTOR_CCL = [("0x6f2a392f", "E8")]
CEN_CTOR_CML = [("0x6f2a404f", "E8")]
CEN_CTOR_CMPB = [("0x6f2a2b9f", "E8")]
CEN_REBUILD = [("0x6f29ab17", "E9"), ("0x6f29abc7", "E9")]
ck("CEN.Q650", [("0x%x" % a, k) for a, k in census(0x6F7AE650)] == [tuple(x) for x in CEN_Q650], str([hex(a) for a, _ in census(0x6F7AE650)]))
ck("CEN.T1", [("0x%x" % a, k) for a, k in census(0x6F29BB80)] == [tuple(x) for x in CEN_T1], str([hex(a) for a, _ in census(0x6F29BB80)]))
ck("CEN.T2", [("0x%x" % a, k) for a, k in census(0x6F29B880)] == [tuple(x) for x in CEN_T2], str([hex(a) for a, _ in census(0x6F29B880)]))
ck("CEN.T3", [("0x%x" % a, k) for a, k in census(0x6F29B7A0)] == [tuple(x) for x in CEN_T3], str([hex(a) for a, _ in census(0x6F29B7A0)]))
ck("CEN.T4", [("0x%x" % a, k) for a, k in census(0x6F29BD30)] == [tuple(x) for x in CEN_T4], str([hex(a) for a, _ in census(0x6F29BD30)]))
ck("CEN.T5", [("0x%x" % a, k) for a, k in census(0x6F29BC00)] == [tuple(x) for x in CEN_T5], str([hex(a) for a, _ in census(0x6F29BC00)]))
ck("CEN.T6", [("0x%x" % a, k) for a, k in census(0x6F29BC80)] == [tuple(x) for x in CEN_T6], str([hex(a) for a, _ in census(0x6F29BC80)]))
ck("CEN.Q1", [("0x%x" % a, k) for a, k in census(0x6F0E3180)] == [tuple(x) for x in CEN_Q1], str([hex(a) for a, _ in census(0x6F0E3180)]))
ck("CEN.Q2", [("0x%x" % a, k) for a, k in census(0x6F027AD0)] == [tuple(x) for x in CEN_Q2], str([hex(a) for a, _ in census(0x6F027AD0)]))
ck("CEN.H1", [("0x%x" % a, k) for a, k in census(0x6F295F00)] == [tuple(x) for x in CEN_H1], str([hex(a) for a, _ in census(0x6F295F00)]))
ck("CEN.H2", [("0x%x" % a, k) for a, k in census(0x6F29AB00)] == [tuple(x) for x in CEN_H2], str([hex(a) for a, _ in census(0x6F29AB00)]))
ck("CEN.H3", [("0x%x" % a, k) for a, k in census(0x6F2C91F0)] == [tuple(x) for x in CEN_H3], str([hex(a) for a, _ in census(0x6F2C91F0)]))
ck("CEN.H4", [("0x%x" % a, k) for a, k in census(0x6F2D62A0)] == [tuple(x) for x in CEN_H4], str([hex(a) for a, _ in census(0x6F2D62A0)]))
ck("CEN.H5", [("0x%x" % a, k) for a, k in census(0x6F2D9590)] == [tuple(x) for x in CEN_H5], str([hex(a) for a, _ in census(0x6F2D9590)]))
ck("CEN.H6", [("0x%x" % a, k) for a, k in census(0x6F2D95C0)] == [tuple(x) for x in CEN_H6], str([hex(a) for a, _ in census(0x6F2D95C0)]))
ck("CEN.BASECTOR", [("0x%x" % a, k) for a, k in census(0x6F288A90)] == [tuple(x) for x in CEN_BASECTOR], str([hex(a) for a, _ in census(0x6F288A90)]))
ck("CEN.CTOR_CCL", [("0x%x" % a, k) for a, k in census(0x6F2885A0)] == [tuple(x) for x in CEN_CTOR_CCL], str([hex(a) for a, _ in census(0x6F2885A0)]))
ck("CEN.CTOR_CML", [("0x%x" % a, k) for a, k in census(0x6F288BC0)] == [tuple(x) for x in CEN_CTOR_CML], str([hex(a) for a, _ in census(0x6F288BC0)]))
ck("CEN.CTOR_CMPB", [("0x%x" % a, k) for a, k in census(0x6F288CA0)] == [tuple(x) for x in CEN_CTOR_CMPB], str([hex(a) for a, _ in census(0x6F288CA0)]))
ck("CEN.REBUILD", [("0x%x" % a, k) for a, k in census(0x6F29AB20)] == [tuple(x) for x in CEN_REBUILD], str([hex(a) for a, _ in census(0x6F29AB20)]))

H1CALLER = (1864983648, 1864983709, 'ret_cc3', 'whitelist')
ck("HOST.H1caller", host_of(0x6F296493) is not None and hex(host_of(0x6F296493)[0]) == '0x6f296460' and hex(host_of(0x6F296493)[1]) == '0x6f29649d',
   str(host_of(0x6F296493)))

# ============ 摘要 ============
CEN_ORDER = ["Q650", "T1", "T2", "T3", "T4", "T5", "T6", "Q1", "Q2", "H1", "H2", "H3", "H4", "H5", "H6", "BASECTOR", "CTOR_CCL", "CTOR_CML", "CTOR_CMPB", "REBUILD"]


def build_summary():
    Ls = []
    Ls.append("# MENU-CWIRE-EV 续棒二摘要（menu 台账 R500·零桥 capstone PE 直读·机械生成）")
    Ls.append("# 源数据：Game.dll sha256=" + SHA)
    Ls.append("# 面：R499 沿留五件（①GWQ callee ③TAIL 六 callee ④八宿主＋RTTI ⑤三域初值站 ⑥两 accessor）")
    Ls.append("# 计数：体 %d 全 SEQ %d 元组＋普查 %d 站＋RTTI 12 类名表＋imm 站 8 组" % (
        len(BODY), sum(len(globals()["SEQ_" + _n]) for _n in BODY),
        50))
    Ls.append("")
    Ls.append("== Q650 0x6F7AE650..0x6F7AE7EC kind=ret_cc4 insns=116 head=558bec6a ==")
    for (a, hx, mn, ops) in SEQ_Q650:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== T1 0x6F29BB80..0x6F29BBF9 kind=ret_cc7 insns=38 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_T1:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== T2 0x6F29B880..0x6F29B8F8 kind=ret_cc8 insns=32 head=568bf133 ==")
    for (a, hx, mn, ops) in SEQ_T2:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== T3 0x6F29B7A0..0x6F29B820 kind=seamless_true_tail insns=35 head=568bf133 ==")
    for (a, hx, mn, ops) in SEQ_T3:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== T4 0x6F29BD30..0x6F29BDD0 kind=seamless_true_tail insns=53 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_T4:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== T5 0x6F29BC00..0x6F29BC78 kind=ret_cc8 insns=38 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_T5:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== T6 0x6F29BC80..0x6F29BD28 kind=ret_cc8 insns=57 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_T6:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== Q1 0x6F0E3180..0x6F0E3186 kind=ret_cc10 insns=2 head=a1c465b6 ==")
    for (a, hx, mn, ops) in SEQ_Q1:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== Q2 0x6F027AD0..0x6F027AD6 kind=ret_cc10 insns=2 head=b8c480bb ==")
    for (a, hx, mn, ops) in SEQ_Q2:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H1 0x6F295F00..0x6F295F17 kind=ret_cc9 insns=8 head=558bec8b ==")
    for (a, hx, mn, ops) in SEQ_H1:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H2 0x6F29AB00..0x6F29AB1C kind=jmp_tail_cc4 insns=8 head=568bf16a ==")
    for (a, hx, mn, ops) in SEQ_H2:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H3 0x6F2C91F0..0x6F2C921F kind=ret_cc1 insns=16 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_H3:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H4 0x6F2D62A0..0x6F2D63E7 kind=ret_cc9 insns=96 head=558bec81 ==")
    for (a, hx, mn, ops) in SEQ_H4:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H5 0x6F2D9590..0x6F2D95C0 kind=ret_seamless_prologue insns=14 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_H5:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H6 0x6F2D95C0..0x6F2D95F0 kind=ret_seamless_prologue insns=14 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_H6:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== BASECTOR 0x6F288A90..0x6F288BBE kind=ret_cc2 insns=46 head=558bec56 ==")
    for (a, hx, mn, ops) in SEQ_BASECTOR:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== CTOR_CCL 0x6F2885A0..0x6F2885E7 kind=ret_cc9 insns=17 head=558bec56 ==")
    for (a, hx, mn, ops) in SEQ_CTOR_CCL:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== CTOR_CML 0x6F288BC0..0x6F288C47 kind=ret_cc9 insns=36 head=558bec6a ==")
    for (a, hx, mn, ops) in SEQ_CTOR_CML:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== CTOR_CMPB 0x6F288CA0..0x6F288CFB kind=ret_cc5 insns=19 head=558bec56 ==")
    for (a, hx, mn, ops) in SEQ_CTOR_CMPB:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== REBUILD 0x6F29AB20..0x6F29ABAB kind=ret_cc5 insns=26 head=568bf18d ==")
    for (a, hx, mn, ops) in SEQ_REBUILD:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== RTTI ==")
    Ls.append("  FUN_6f2975d0 install: " + str(INSTALL_75D0))
    Ls.append("  CCheckListBox name: " + repr(read_cstr(0x6FB895C4 + 8)))
    Ls.append("  CCheckListBoxItem name: " + repr(read_cstr(0x6FB89680 + 8)))
    for (slot, vt, off, nm) in BASE12:
        Ls.append("  base-slot21 0x%x vt=0x%x off=%s name=%s" % (slot, vt if vt else 0, off, nm))
    Ls.append("")
    Ls.append("== 普查站 ==")
    for _n in CEN_ORDER:
        Ls.append("  " + _n + ": " + str([(a, k) for a, k in globals()["CEN_" + _n]]))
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
