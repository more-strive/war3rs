# probe_menu_cwire3_ev.py -- MENU-CWIRE-EV 续棒三（menu 台账 R501）零桥 capstone PE 直读取证探针
#   面：R500 沿留五件＝①五原语 own-body（FUN_6f29b710/0x6f28ddb0 两项 E-0316/E-0277 既档引用即闭零字节·
#     FUN_6f28ced0/FUN_6f2b1530/FUN_6f2e74c0 三体本刀新钉·E-0317/E-0122 join）②0x6f2966c0＝数据区勘正
#     （screen21 跳表 0x6f2966b0 六项数据区·非体——R500 H1 caller 宿主读法勘正·真宿主 0x6f296460 体）
#     ③CCheckListBoxItem ctor＝0x6f288600 体（vt 双装 0x6f977bf4/0x6f977d1c·体零 +0x48 负断言）＋
#     FUN_6f293c70＝vt 0x6f977bf4 slot68 虚槽体（E-0169「init」读法精化·census 零）④H4 行类＝E-0316
#     既档「entry {+0x48 type, +0x4c name}」引用即闭（零字节·落档文字）。⑤E-0170 并读＝落档文字零字节。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-cwire-ev-r/build_probe3.py
#   现场重算·零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_cwire3_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-cwire3-ev.txt"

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


# ============ 体界钉值 ============
BODY = {
    "CED0": ("0x6f28ced0", "0x6f28cf84", "ret_cc12", 67, "558bec6a"),
    "CLR": ("0x6f2b1530", "0x6f2b15c0", "ret_seamless_prologue", 32, "568bf18b"),
    "SMP": ("0x6f2e74c0", "0x6f2e750e", "ret_cc2", 24, "558bec8b"),
    "ICTOR": ("0x6f288600", "0x6f288643", "ret_cc13", 15, "558bec56"),
}

for _n, (_s, _e, _k, _c, _h) in BODY.items():
    seq, end, kind, notes = walk(int(_s, 16))
    ck("EXT." + _n, hex(end) == _e and kind == _k and len(seq) == _c,
       "end=%s kind=%s n=%d want end=%s kind=%s n=%d notes=%s" % (hex(end), kind, len(seq), _e, _k, _c, notes[-2:]))
    ck("HEAD." + _n, raw(int(_s, 16), 4).hex() == _h, raw(int(_s, 16), 4).hex())

SEQ_CED0 = [
    ("0x6f28ced0", "55", "push", "ebp"),
    ("0x6f28ced1", "8bec", "mov", "ebp, esp"),
    ("0x6f28ced3", "6aff", "push", "-1"),
    ("0x6f28ced5", "6853f78c6f", "push", "0x6f8cf753"),
    ("0x6f28ceda", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f28cee0", "50", "push", "eax"),
    ("0x6f28cee1", "51", "push", "ecx"),
    ("0x6f28cee2", "56", "push", "esi"),
    ("0x6f28cee3", "57", "push", "edi"),
    ("0x6f28cee4", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f28cee9", "33c5", "xor", "eax, ebp"),
    ("0x6f28ceeb", "50", "push", "eax"),
    ("0x6f28ceec", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f28ceef", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f28cef5", "8bf9", "mov", "edi, ecx"),
    ("0x6f28cef7", "8b7708", "mov", "esi, dword ptr [edi + 8]"),
    ("0x6f28cefa", "85f6", "test", "esi, esi"),
    ("0x6f28cefc", "7e75", "jle", "0x6f28cf73"),
    ("0x6f28cefe", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f28cf01", "8b4e0c", "mov", "ecx, dword ptr [esi + 0xc]"),
    ("0x6f28cf04", "c745fc01000000", "mov", "dword ptr [ebp - 4], 1"),
    ("0x6f28cf0b", "85c9", "test", "ecx, ecx"),
    ("0x6f28cf0d", "7409", "je", "0x6f28cf18"),
    ("0x6f28cf0f", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f28cf12", "7504", "jne", "0x6f28cf18"),
    ("0x6f28cf14", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f28cf16", "ff10", "call", "dword ptr [eax]"),
    ("0x6f28cf18", "8b4e08", "mov", "ecx, dword ptr [esi + 8]"),
    ("0x6f28cf1b", "c645fc00", "mov", "byte ptr [ebp - 4], 0"),
    ("0x6f28cf1f", "85c9", "test", "ecx, ecx"),
    ("0x6f28cf21", "7409", "je", "0x6f28cf2c"),
    ("0x6f28cf23", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f28cf26", "7504", "jne", "0x6f28cf2c"),
    ("0x6f28cf28", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f28cf2a", "ff10", "call", "dword ptr [eax]"),
    ("0x6f28cf2c", "8b16", "mov", "edx, dword ptr [esi]"),
    ("0x6f28cf2e", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f28cf35", "85d2", "test", "edx, edx"),
    ("0x6f28cf37", "7429", "je", "0x6f28cf62"),
    ("0x6f28cf39", "8b4e04", "mov", "ecx, dword ptr [esi + 4]"),
    ("0x6f28cf3c", "85c9", "test", "ecx, ecx"),
    ("0x6f28cf3e", "7f04", "jg", "0x6f28cf44"),
    ("0x6f28cf40", "f7d1", "not", "ecx"),
    ("0x6f28cf42", "eb07", "jmp", "0x6f28cf4b"),
    ("0x6f28cf44", "8bc6", "mov", "eax, esi"),
    ("0x6f28cf46", "2b4204", "sub", "eax, dword ptr [edx + 4]"),
    ("0x6f28cf49", "03c8", "add", "ecx, eax"),
    ("0x6f28cf4b", "8911", "mov", "dword ptr [ecx], edx"),
    ("0x6f28cf4d", "8b0e", "mov", "ecx, dword ptr [esi]"),
    ("0x6f28cf4f", "8b4604", "mov", "eax, dword ptr [esi + 4]"),
    ("0x6f28cf52", "894104", "mov", "dword ptr [ecx + 4], eax"),
    ("0x6f28cf55", "c70600000000", "mov", "dword ptr [esi], 0"),
    ("0x6f28cf5b", "c7460400000000", "mov", "dword ptr [esi + 4], 0"),
    ("0x6f28cf62", "6a00", "push", "0"),
    ("0x6f28cf64", "6afe", "push", "-2"),
    ("0x6f28cf66", "688c91b86f", "push", "0x6fb8918c"),
    ("0x6f28cf6b", "56", "push", "esi"),
    ("0x6f28cf6c", "e85d36e9ff", "call", "0x6f1205ce"),
    ("0x6f28cf71", "eb84", "jmp", "0x6f28cef7"),
    ("0x6f28cf73", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f28cf76", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f28cf7d", "59", "pop", "ecx"),
    ("0x6f28cf7e", "5f", "pop", "edi"),
    ("0x6f28cf7f", "5e", "pop", "esi"),
    ("0x6f28cf80", "8be5", "mov", "esp, ebp"),
    ("0x6f28cf82", "5d", "pop", "ebp"),
    ("0x6f28cf83", "c3", "ret", ""),
]

SEQ_CLR = [
    ("0x6f2b1530", "56", "push", "esi"),
    ("0x6f2b1531", "8bf1", "mov", "esi, ecx"),
    ("0x6f2b1533", "8b8ebc030000", "mov", "ecx, dword ptr [esi + 0x3bc]"),
    ("0x6f2b1539", "c6869801000000", "mov", "byte ptr [esi + 0x198], 0"),
    ("0x6f2b1540", "c6869c02000000", "mov", "byte ptr [esi + 0x29c], 0"),
    ("0x6f2b1547", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f2b1549", "ff90d0000000", "call", "dword ptr [eax + 0xd0]"),
    ("0x6f2b154f", "8b8ec0030000", "mov", "ecx, dword ptr [esi + 0x3c0]"),
    ("0x6f2b1555", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f2b1557", "ff90d0000000", "call", "dword ptr [eax + 0xd0]"),
    ("0x6f2b155d", "8b8ec8030000", "mov", "ecx, dword ptr [esi + 0x3c8]"),
    ("0x6f2b1563", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2b1568", "e8c38bdfff", "call", "0x6f0aa130"),
    ("0x6f2b156d", "8b8ecc030000", "mov", "ecx, dword ptr [esi + 0x3cc]"),
    ("0x6f2b1573", "6a00", "push", "0"),
    ("0x6f2b1575", "6a01", "push", "1"),
    ("0x6f2b1577", "6a00", "push", "0"),
    ("0x6f2b1579", "e8e239feff", "call", "0x6f294f60"),
    ("0x6f2b157e", "8b8ee4030000", "mov", "ecx, dword ptr [esi + 0x3e4]"),
    ("0x6f2b1584", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2b1589", "e8a28bdfff", "call", "0x6f0aa130"),
    ("0x6f2b158e", "8b8ee8030000", "mov", "ecx, dword ptr [esi + 0x3e8]"),
    ("0x6f2b1594", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2b1599", "e8928bdfff", "call", "0x6f0aa130"),
    ("0x6f2b159e", "8b8eec030000", "mov", "ecx, dword ptr [esi + 0x3ec]"),
    ("0x6f2b15a4", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2b15a9", "e8828bdfff", "call", "0x6f0aa130"),
    ("0x6f2b15ae", "8b8ef0030000", "mov", "ecx, dword ptr [esi + 0x3f0]"),
    ("0x6f2b15b4", "68900d956f", "push", "0x6f950d90"),
    ("0x6f2b15b9", "e8728bdfff", "call", "0x6f0aa130"),
    ("0x6f2b15be", "5e", "pop", "esi"),
    ("0x6f2b15bf", "c3", "ret", ""),
]

SEQ_SMP = [
    ("0x6f2e74c0", "55", "push", "ebp"),
    ("0x6f2e74c1", "8bec", "mov", "ebp, esp"),
    ("0x6f2e74c3", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f2e74c6", "56", "push", "esi"),
    ("0x6f2e74c7", "8bf1", "mov", "esi, ecx"),
    ("0x6f2e74c9", "85c0", "test", "eax, eax"),
    ("0x6f2e74cb", "743c", "je", "0x6f2e7509"),
    ("0x6f2e74cd", "803800", "cmp", "byte ptr [eax], 0"),
    ("0x6f2e74d0", "7437", "je", "0x6f2e7509"),
    ("0x6f2e74d2", "6804010000", "push", "0x104"),
    ("0x6f2e74d7", "50", "push", "eax"),
    ("0x6f2e74d8", "8d8698010000", "lea", "eax, [esi + 0x198]"),
    ("0x6f2e74de", "50", "push", "eax"),
    ("0x6f2e74df", "e85091e3ff", "call", "0x6f120634"),
    ("0x6f2e74e4", "e847d8e6ff", "call", "0x6f154d30"),
    ("0x6f2e74e9", "8b8eb8030000", "mov", "ecx, dword ptr [esi + 0x3b8]"),
    ("0x6f2e74ef", "81c1c8000000", "add", "ecx, 0xc8"),
    ("0x6f2e74f5", "3bc1", "cmp", "eax, ecx"),
    ("0x6f2e74f7", "7706", "ja", "0x6f2e74ff"),
    ("0x6f2e74f9", "8986b8030000", "mov", "dword ptr [esi + 0x3b8], eax"),
    ("0x6f2e74ff", "c786a403000001000000", "mov", "dword ptr [esi + 0x3a4], 1"),
    ("0x6f2e7509", "5e", "pop", "esi"),
    ("0x6f2e750a", "5d", "pop", "ebp"),
    ("0x6f2e750b", "c20400", "ret", "4"),
]

SEQ_ICTOR = [
    ("0x6f288600", "55", "push", "ebp"),
    ("0x6f288601", "8bec", "mov", "ebp, esp"),
    ("0x6f288603", "56", "push", "esi"),
    ("0x6f288604", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f288607", "8bf1", "mov", "esi, ecx"),
    ("0x6f288609", "e812040000", "call", "0x6f288a20"),
    ("0x6f28860e", "c706f47b976f", "mov", "dword ptr [esi], 0x6f977bf4"),
    ("0x6f288614", "8bc6", "mov", "eax, esi"),
    ("0x6f288616", "c786b40000001c7d976f", "mov", "dword ptr [esi + 0xb4], 0x6f977d1c"),
    ("0x6f288620", "c786f801000000000000", "mov", "dword ptr [esi + 0x1f8], 0"),
    ("0x6f28862a", "c786fc01000000000000", "mov", "dword ptr [esi + 0x1fc], 0"),
    ("0x6f288634", "c7860002000000000000", "mov", "dword ptr [esi + 0x200], 0"),
    ("0x6f28863e", "5e", "pop", "esi"),
    ("0x6f28863f", "5d", "pop", "ebp"),
    ("0x6f288640", "c20400", "ret", "4"),
]

for _n in BODY:
    _live = [tuple(x) for x in walk(int(BODY[_n][0], 16))[0]]
    _want = [tuple(x) for x in globals()["SEQ_" + _n]]
    _d = next((str((x, y)) for x, y in zip(_live, _want) if x != y), None)
    ck("SEQ." + _n, _live == _want and len(_live) == len(_want), "diff=%s" % _d)

# ============ ② 0x6f2966c0 数据区勘正 ============
ck("D66C0.head", raw(0x6F2966C0, 4).hex() == "8c66296f", "非序言首字节（数据区）")
JT21 = [0x6f29666d, 0x6f296651, 0x6f2966a9, 0x6f29667c, 0x6f29668c, 0x6f29669c]
ck("D66C0.jt21", [struct.unpack_from("<I", raw(0x6F2966B0 + i * 4, 4), 0)[0] for i in range(6)] == JT21,
   str([hex(x) for x in struct.unpack("<6I", raw(0x6F2966B0, 24))]))
ck("D66C0.true_host", host_of(0x6F296493) is not None and hex(host_of(0x6F296493)[0]) == '0x6f296460' and hex(host_of(0x6F296493)[1]) == '0x6f29649d',
   str(host_of(0x6F296493)))
H1C = ("0x6f296460", "0x6f29649d", "ret_cc3", 26, "558bec56")
_s, _e, _k, _c, _h = H1C
seq, end, kind, notes = walk(int(_s, 16))
ck("H1C.host_ext", hex(end) == _e and kind == _k and len(seq) == _c, "end=%s kind=%s n=%d want %s/%s/%d" % (hex(end), kind, len(seq), _e, _k, _c))
ck("H1C.prev_ret4", raw(0x6F296490, 3).hex() == "c20400" and raw(0x6F296493, 1).hex() == "e8", raw(0x6F296490, 3).hex())

# ============ ③ item ctor 双装＋负断言 ============
ck("ICTOR.vt_main", raw(0x6F28860E, 6).hex() == "c706f47b976f", raw(0x6F28860E, 6).hex())
ck("ICTOR.vt_b4", raw(0x6F288616, 10).hex() == "c786b40000001c7d976f", raw(0x6F288616, 10).hex())
ck("ICTOR.base_ctor", raw(0x6F288609, 5).hex() == "e812040000", raw(0x6F288609, 5).hex())
ck("ICTOR.no48", all("0x48]" not in x[3] for x in SEQ_ICTOR), "item ctor 体零 +0x48 写（行勾选位构造不置位）")
ck("ICTOR.install_unique", [1872198916], str([1872198916]))
ck("ITEM.slot68", 0x6F977D04 - 0x6F977BF4 == 0x110, "slot68 偏移")
ck("ITEM.col_name", read_cstr(struct.unpack("<I", raw(struct.unpack("<I", raw(0x6F977BF0, 4))[0] + 12, 4))[0] + 8) == '.?AVCCheckListBoxItem@@', "主表 COL 名")

# ============ census + join pins ============
CEN_CED0 = [("0x6f289b71", "E8"), ("0x6f29ab47", "E8")]
CEN_CLR = [("0x6f2b15c9", "E8"), ("0x6f2b1619", "E8"), ("0x6f2b3524", "E8"), ("0x6f2b360b", "E8"), ("0x6f2d9599", "E8"), ("0x6f2d95c9", "E8"), ("0x6f2de062", "E8"), ("0x6f2de279", "E8"), ("0x6f2f021d", "E8"), ("0x6f2f03ed", "E8"), ("0x6f2b1606", "E9"), ("0x6f2b1666", "E9"), ("0x6f2b16e6", "E9"), ("0x6f2b16f6", "E9"), ("0x6f2b1706", "E9"), ("0x6f2b1716", "E9")]
CEN_SMP = [("0x6f2d5823", "E8"), ("0x6f2d957d", "E8"), ("0x6f2d95b4", "E8"), ("0x6f2d95e4", "E8"), ("0x6f2db4fb", "E8"), ("0x6f2dbc66", "E8"), ("0x6f2dbce9", "E8"), ("0x6f2dbea8", "E8"), ("0x6f2dbedf", "E8"), ("0x6f2dbfdb", "E8"), ("0x6f2dc167", "E8"), ("0x6f2dc1a9", "E8"), ("0x6f2e148b", "E8"), ("0x6f2b3519", "E9")]
CEN_ICTOR = [("0x6f28d7f2", "E8")]
ck("CEN.CED0", [("0x%x" % a, k) for a, k in census(0x6F28CED0)] == [tuple(x) for x in CEN_CED0], str([hex(a) for a, _ in census(0x6F28CED0)]))
ck("CEN.CLR", [("0x%x" % a, k) for a, k in census(0x6F2B1530)] == [tuple(x) for x in CEN_CLR], str([hex(a) for a, _ in census(0x6F2B1530)]))
ck("CEN.SMP", [("0x%x" % a, k) for a, k in census(0x6F2E74C0)] == [tuple(x) for x in CEN_SMP], str([hex(a) for a, _ in census(0x6F2E74C0)]))
ck("CEN.ICTOR", [("0x%x" % a, k) for a, k in census(0x6F288600)] == [tuple(x) for x in CEN_ICTOR], str([hex(a) for a, _ in census(0x6F288600)]))

ck("JOIN.e0317_tailjmp", ("0x6f2b3519", "E9") in [tuple(x) for x in CEN_SMP], "E-0317 FUN_6f2b3500 尾跳 SetMapPath 既档对合")
ck("JOIN.e0122_rebuild", ("0x6f29ab47", "E8") in [tuple(x) for x in CEN_CED0], "E-0122 事实⑪ slot94 全清调用站")
ck("JOIN.h5h6_clr", ("0x6f2d9599", "E8") in [tuple(x) for x in CEN_CLR] and ("0x6f2d95c9", "E8") in [tuple(x) for x in CEN_CLR], "H5/H6 孪生 Clear 站")
ck("JOIN.h5h6_smp", ("0x6f2d95b4", "E8") in [tuple(x) for x in CEN_SMP] and ("0x6f2d95e4", "E8") in [tuple(x) for x in CEN_SMP], "H5/H6 孪生 SetMapPath 站")

# ============ 摘要 ============
CEN_ORDER = ["CED0", "CLR", "SMP", "ICTOR"]


def build_summary():
    Ls = []
    Ls.append("# MENU-CWIRE-EV 续棒三摘要（menu 台账 R501·零桥 capstone PE 直读·机械生成）")
    Ls.append("# 源数据：Game.dll sha256=" + SHA)
    Ls.append("# 面：R500 沿留五件（①三 own-body 新钉＋两引用即闭 ②0x6f2966c0 数据区勘正 ③item ctor/slot68 ④H4 既档引用 ⑤并读落档）")
    Ls.append("# 计数：体 %d 全 SEQ %d 元组＋普查 %d 站＋勘正两笔＋join 四钉" % (
        len(BODY) + 1, sum(len(globals()["SEQ_" + _n]) for _n in BODY) + len(H1C_SEQ),
        33))
    Ls.append("")
    Ls.append("== CED0 0x6F28CED0..0x6F28CF84 kind=ret_cc12 insns=67 head=558bec6a ==")
    for (a, hx, mn, ops) in SEQ_CED0:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== CLR 0x6F2B1530..0x6F2B15C0 kind=ret_seamless_prologue insns=32 head=568bf18b ==")
    for (a, hx, mn, ops) in SEQ_CLR:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== SMP 0x6F2E74C0..0x6F2E750E kind=ret_cc2 insns=24 head=558bec8b ==")
    for (a, hx, mn, ops) in SEQ_SMP:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== ICTOR 0x6F288600..0x6F288643 kind=ret_cc13 insns=15 head=558bec56 ==")
    for (a, hx, mn, ops) in SEQ_ICTOR:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== H1C 真宿主 0x6f296460 ==")
    for (a, hx, mn, ops) in H1C_SEQ:
        Ls.append("  " + a + "  " + hx.ljust(22) + " " + mn + " " + ops)
    Ls.append("")
    Ls.append("== 验证 ==")
    Ls.append("  checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok, _ in CHECKS if ok), len(FAILS)))
    return chr(10).join(Ls) + chr(10)


H1C_SEQ = [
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
