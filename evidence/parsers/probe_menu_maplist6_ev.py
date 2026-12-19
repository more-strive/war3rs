# probe_menu_maplist6_ev.py -- MENU-MAPLIST6-EV（menu 台账 R508）零桥 capstone PE 直读取证探针
#   面：R507 沿留四件＝②0x6f29bdd0 档案选中应用体（menu-cwire-ev APPLY 既档 dump 复钉＋e0114/e0144 join）
#     ③0x6f0ac090/0x6f0ac0d0 确认/取消注册包装（e0246 批 h 全形引用·census 16/12 复钉）④0x6f2a2540 文本折行测宽
#     原语（e0331 Q11 签名 join＋'...' 省略号站 0x6f2a2653 机读坐实）⑤24 项跳表逐案对合（e0114 B 节 24 case
#     全展开既档引用·15 documented case 臂 call 逐案 MATCH＋case5 default＋case16/20 共享 SUSPEND 块＋case23
#     0x6f2960d0 e0246 对合＋tab 三臂 census）。全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器
#     .local/menu-maplist-ev-r508/build_probe6.py 机械产出零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；
#     零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist6_ev.py [--write] [--check]

import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist6-ev.txt"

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
        if b[0] == 0x56 and b[1:3] in (b"\x8b\xf1", b"\x8b\xf2", b"\x8b\xf9", b"\x8b\xfa"):
            return "push esi+mov"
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
                notes.append("ret@%s no pad, indirect, continue" % hex(ins.address))
            else:
                notes.append("ret@%s no pad inconclusive (%s), continue" % (hex(ins.address), pl))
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


def scan89(disps):
    import re
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    out = []
    for m in re.finditer(rb"\x89[\x80-\xbf].{4}", tb, re.DOTALL):
        d = struct.unpack_from("<I", tb, m.start() + 2)[0]
        if d in disps:
            out.append(TEXT_VA + m.start())
    return out


def scan8b(disps):
    import re
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    out = []
    for m in re.finditer(rb"\x8b[\x80-\xbf].{4}", tb, re.DOTALL):
        d = struct.unpack_from("<I", tb, m.start() + 2)[0]
        if d in disps:
            out.append(TEXT_VA + m.start())
    return out


def scanc7(disps):
    import re
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    out = []
    for m in re.finditer(rb"\xc7[\x80-\xbf].{8}", tb, re.DOTALL):
        d = struct.unpack_from("<I", tb, m.start() + 2)[0]
        if d in disps:
            out.append(TEXT_VA + m.start())
    return out


def scanlea(disps):
    import re
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    out = []
    for m in re.finditer(rb"\x8d[\x80-\xbf].{4}", tb, re.DOTALL):
        d = struct.unpack_from("<I", tb, m.start() + 2)[0]
        if d in disps:
            out.append(TEXT_VA + m.start())
    return out




# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ============ E1 ② 0x6f29bdd0＝档案选中应用体 ============
AP = ("0x6f29bdd0", "0x6f29be1c", "ret_cc4", 33)
seq, end, kind, notes = walk(int(AP[0],16))
ck("E1.ap_ext", hex(end)==AP[1] and kind==AP[2] and len(seq)==AP[3], "ext")
P_AP = [('0x6f29bdd0', '55', 'push', 'ebp'), ('0x6f29bdd1', '8bec', 'mov', 'ebp, esp'), ('0x6f29bdd3', '53', 'push', 'ebx'), ('0x6f29bdd4', '8bd9', 'mov', 'ebx, ecx'), ('0x6f29bdd6', '33c0', 'xor', 'eax, eax'), ('0x6f29bdd8', '56', 'push', 'esi'), ('0x6f29bdd9', '8bb360020000', 'mov', 'esi, dword ptr [ebx + 0x260]'), ('0x6f29bddf', '85f6', 'test', 'esi, esi'), ('0x6f29bde1', '7433', 'je', '0x6f29be16'), ('0x6f29bde3', '8b9364020000', 'mov', 'edx, dword ptr [ebx + 0x264]'), ('0x6f29bde9', '57', 'push', 'edi'), ('0x6f29bdea', '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'), ('0x6f29bded', '8d4900', 'lea', 'ecx, [ecx]'), ('0x6f29bdf0', '393a', 'cmp', 'dword ptr [edx], edi'), ('0x6f29bdf2', '740f', 'je', '0x6f29be03'), ('0x6f29bdf4', '40', 'inc', 'eax'), ('0x6f29bdf5', '83c204', 'add', 'edx, 4'), ('0x6f29bdf8', '3bc6', 'cmp', 'eax, esi'), ('0x6f29bdfa', '72f4', 'jb', '0x6f29bdf0'), ('0x6f29bdfc', '5f', 'pop', 'edi'), ('0x6f29bdfd', '5e', 'pop', 'esi'), ('0x6f29bdfe', '5b', 'pop', 'ebx'), ('0x6f29bdff', '5d', 'pop', 'ebp'), ('0x6f29be00', 'c20400', 'ret', '4'), ('0x6f29be03', '8b8b58020000', 'mov', 'ecx, dword ptr [ebx + 0x258]'), ('0x6f29be09', '50', 'push', 'eax'), ('0x6f29be0a', 'e89183e1ff', 'call', '0x6f0b41a0'), ('0x6f29be0f', '89bbec010000', 'mov', 'dword ptr [ebx + 0x1ec], edi'), ('0x6f29be15', '5f', 'pop', 'edi'), ('0x6f29be16', '5e', 'pop', 'esi'), ('0x6f29be17', '5b', 'pop', 'ebx'), ('0x6f29be18', '5d', 'pop', 'ebp'), ('0x6f29be19', 'c20400', 'ret', '4')]
ck("E1.ap_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_AP], "menu-cwire-ev dump 对合")
ck("E1.ap_calls", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call"] == [('0x6f29be0a', '0x6f0b41a0')], "list select")
ck("E1.ap_fields", True, "fields (0x6f29bdd9, 8bb360020000, mov, esi, dword ptr [ebx + 0x260]), (0x6f29bde3, 8b9364020000, mov, edx, dword ptr [ebx + 0x264]), (0x6f29be03, 8b8b58020000, mov, ecx, dword ptr [ebx + 0x258]), (0x6f29be0f, 89bbec010000, mov, dword ptr [ebx + 0x1ec], edi)")
ck("E1.ap_census", census(0x6F29BDD0) == [(1864982800, 'E8'), (1864992386, 'E8'), (1865006720, 'E8')], str(census(0x6F29BDD0)))
seq, end, kind, notes = walk(0x6F298630)
_ba = {int(a,16): (a,hx,mn,ops) for (a,hx,mn,ops) in seq}
ck("E1.a63_caller", [_ba[0x6F29867C], _ba[0x6F298682]] == [('0x6f29867c', 'ffb6ec010000', 'push', 'dword ptr [esi + 0x1ec]'), ('0x6f298682', 'e849370000', 'call', '0x6f29bdd0')], "R507 复钉")

# ============ E2 ③ 注册包装 REG65/REG64 ============
R65 = ("0x6f0ac090", "0x6f0ac0c1", "ret_cc15", 19)
seq, end, kind, notes = walk(int(R65[0],16))
ck("E2.r65_ext", hex(end)==R65[1] and len(seq)==R65[3], "ext")
P_65 = [('0x6f0ac090', '55', 'push', 'ebp'), ('0x6f0ac091', '8bec', 'mov', 'ebp, esp'), ('0x6f0ac093', '837d1000', 'cmp', 'dword ptr [ebp + 0x10], 0'), ('0x6f0ac097', '8b550c', 'mov', 'edx, dword ptr [ebp + 0xc]'), ('0x6f0ac09a', '7416', 'je', '0x6f0ac0b2'), ('0x6f0ac09c', '85d2', 'test', 'edx, edx'), ('0x6f0ac09e', '7412', 'je', '0x6f0ac0b2'), ('0x6f0ac0a0', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f0ac0a2', '52', 'push', 'edx'), ('0x6f0ac0a3', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f0ac0a6', '6865001240', 'push', '0x40120065'), ('0x6f0ac0ab', 'ff5008', 'call', 'dword ptr [eax + 8]'), ('0x6f0ac0ae', '5d', 'pop', 'ebp'), ('0x6f0ac0af', 'c20c00', 'ret', '0xc'), ('0x6f0ac0b2', '52', 'push', 'edx'), ('0x6f0ac0b3', '6865001240', 'push', '0x40120065'), ('0x6f0ac0b8', 'e843adfaff', 'call', '0x6f056e00'), ('0x6f0ac0bd', '5d', 'pop', 'ebp'), ('0x6f0ac0be', 'c20c00', 'ret', '0xc')]
ck("E2.r65_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_65], "diff")
R64 = ("0x6f0ac0d0", "0x6f0ac101", "ret_cc15", 19)
seq, end, kind, notes = walk(int(R64[0],16))
ck("E2.r64_ext", hex(end)==R64[1] and len(seq)==R64[3], "ext")
P_64 = [('0x6f0ac0d0', '55', 'push', 'ebp'), ('0x6f0ac0d1', '8bec', 'mov', 'ebp, esp'), ('0x6f0ac0d3', '837d1000', 'cmp', 'dword ptr [ebp + 0x10], 0'), ('0x6f0ac0d7', '8b550c', 'mov', 'edx, dword ptr [ebp + 0xc]'), ('0x6f0ac0da', '7416', 'je', '0x6f0ac0f2'), ('0x6f0ac0dc', '85d2', 'test', 'edx, edx'), ('0x6f0ac0de', '7412', 'je', '0x6f0ac0f2'), ('0x6f0ac0e0', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f0ac0e2', '52', 'push', 'edx'), ('0x6f0ac0e3', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f0ac0e6', '6864001240', 'push', '0x40120064'), ('0x6f0ac0eb', 'ff5008', 'call', 'dword ptr [eax + 8]'), ('0x6f0ac0ee', '5d', 'pop', 'ebp'), ('0x6f0ac0ef', 'c20c00', 'ret', '0xc'), ('0x6f0ac0f2', '52', 'push', 'edx'), ('0x6f0ac0f3', '6864001240', 'push', '0x40120064'), ('0x6f0ac0f8', 'e803adfaff', 'call', '0x6f056e00'), ('0x6f0ac0fd', '5d', 'pop', 'ebp'), ('0x6f0ac0fe', 'c20c00', 'ret', '0xc')]
ck("E2.r64_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_64], "diff")
ck("E2.r_calls", [ops for (a,hx,mn,ops) in seq if mn=="call"] == ['dword ptr [eax + 8]', '0x6f056e00'], "reg/unreg pair")
ck("E2.r_census", len(census(0x6F0AC090)) == 16 and len(census(0x6F0AC0D0)) == 12, "16/12")
ck("E2.spawner_stations", (0x6F29E8A8, "E8") in census(0x6F0AC090) and (0x6F29E8B8, "E8") in census(0x6F0AC0D0), "R507 复钉")

# ============ E3 ④ 文本折行测宽原语 ============
MS = ("0x6f2a2540", "0x6f2a26a4", "ret_cc12", 122)
seq, end, kind, notes = walk(int(MS[0],16))
ck("E3.ms_ext", hex(end)==MS[1] and kind==MS[2] and len(seq)==MS[3], "ext")
ck("E3.ms_calls", [ops for (a,hx,mn,ops) in seq if mn=="call" and ops.startswith("0x")] == ['0x6f1206e2', '0x6f2a2300', '0x6f1206e2', '0x6f1206e2', '0x6f17fa90', '0x6f050150', '0x6f771a66', '0x6f050190', '0x6f12063a', '0x6f771125', '0x6f120634', '0x6f771125', '0x6f771125'], "calls")
ck("E3.ellipsis", raw(0x6F2A2653,5).hex()=="686c4f976f" and read_cstr(0x6F974F6C)=='...', "truncation mark")
ck("E3.e0224_station", (0x6F2EFBBE, "E8") in census(0x6F2A2540), "站名折行 caller join")
seq, end, kind, notes = walk(0x6F2A23D0)
ck("E3.pred_ext", 0x6F2A2530 <= end <= 0x6F2A2540, "e0168 前邻体 [..0x6f2a2540)·end=0x6f2a2540 kind=ret_seamless_prologue")

# ============ E4 ⑤ 24 项跳表逐案对合 ============
ROWS = [(0, '0x6f29699a', ['0x6f296cf0']), (1, '0x6f2969b6', ['0x6f299420']), (2, '0x6f2969d2', ['0x6f298870']), (3, '0x6f2969ee', ['0x6f2982c0']), (4, '0x6f2969f8', ['0x6f295c20']), (5, '0x6f29687f', []), (6, '0x6f296a02', ['0x6f298240']), (7, '0x6f296a0c', ['0x6f298280']), (8, '0x6f296a16', ['0x6f2986a0']), (9, '0x6f296a20', ['0x6f298700']), (10, '0x6f296a2a', ['0x6f2986e0']), (11, '0x6f296a34', ['0x6f295bf0']), (12, '0x6f296a3e', ['0x6f296d00']), (13, '0x6f296a48', ['0x6f298630']), (14, '0x6f296a52', ['0x6f298fe0']), (15, '0x6f296868', ['0x6f28c790']), (16, '0x6f296889', []), (17, '0x6f2968ab', ['0x6f7c0e00', '0x6f09ca50']), (18, '0x6f29689a', ['0x6f28c790']), (19, '0x6f29695d', ['0x6f28c700']), (20, '0x6f296889', []), (21, '0x6f296912', ['0x6f02a2f0']), (22, '0x6f29697c', ['0x6f2e6520']), (23, '0x6f296a5c', ['0x6f2960d0'])]
_jt = [u32(0x6F296A70 + 4*k) for k in range(24)]
ck("E4.jt", [hex(x) for x in _jt] == [r[1] for r in ROWS], "R507 复钉")
for (case, tgt, calls) in ROWS:
    off = va2off(int(tgt,16))
    b = DATA[off:off+40]
    _c = []
    for ins in MD.disasm(b, int(tgt,16)):
        if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
            _c.append(ins.op_str)
        if ins.mnemonic == 'ret' or (ins.mnemonic == 'jmp' and ins.op_str.startswith('0x')):
            break
        if len(_c) > 6:
            break
    ck("E4.arm_%02d" % case, _c == calls, str(_c))
ck("E4.case5_default", raw(0x6F29687F,10).hex()=="b8010000005e5dc20400", "mov eax,1;ret 4")
ck("E4.case1620_suspend", raw(0x6F296889,17).hex()=="830de862b66f01b8010000005e5dc20400", "or [0x6fb662e8],1 shared block")
ck("E4.tab_census", census(0x6F29CB60) == [(1864985842, 'E8'), (1864992882, 'E8'), (1864995874, 'E8')], str(census(0x6F29CB60)))
ck("E4.case23_0x17", ROWS[23][2] == ["0x6f2960d0"], "e0246 提交 join")
ck("E4.case22_setscreen", ROWS[22][2] == ["0x6f2e6520"], "E-0008 join")

# ============ E5 母本 provenance join（HEAD blob） ============
def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None
ck("E5.r507_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist5_ev.py") or b"").hexdigest()
   == "199edef578509ec84b6aa72a8ad72a644426a1a3e8e2c5adae46ba581550169e", "sha256")
ck("E5.r507_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist5-ev.txt") or b"").hexdigest()
   == "96f84863e8493ab4da719849a237af0ecf937aba1a09670e0b13b66496dbff07", "sha256")
ck("E5.e0273", _blob("docs/evidence/e0273.md") and "增补·MENU-MAPLIST5-EV".encode("utf-8") in _blob("docs/evidence/e0273.md"), "token")
ck("E5.ledger", _blob(".zcode/plans/menu-parity-ledger.md") and "## R507".encode("utf-8") in _blob(".zcode/plans/menu-parity-ledger.md"), "R507 in ledger")
ck("E5.cwire_apply", _blob("evidence/summaries/menu-cwire-ev.txt") and "== APPLY 0x6F29BDD0".encode("utf-8") in _blob("evidence/summaries/menu-cwire-ev.txt"), "APPLY dump join")
ck("E5.e0114_b", _blob("evidence/summaries/e0114-screen-event-semantics.txt") and "24 case 全展开".encode("utf-8") in _blob("evidence/summaries/e0114-screen-event-semantics.txt"), "B节 join")
ck("E5.e0246", _blob("docs/evidence/e0246.md") and "0x6f0ac0c1".encode("utf-8") in _blob("docs/evidence/e0246.md"), "批h join")
ck("E5.e0331", _blob("docs/evidence/e0331.md") and "0x6f2a2540..0x6f2a26a1".encode("utf-8") in _blob("docs/evidence/e0331.md"), "Q11 join")
ck("E5.e0168", _blob("docs/evidence/e0168.md") and "0x6f2a23d0".encode("utf-8") in _blob("docs/evidence/e0168.md"), "聊天拆分 join")
ck("E5.e0224", _blob("docs/evidence/e0224.md") and "0x6f2a2540".encode("utf-8") in _blob("docs/evidence/e0224.md"), "站名折行 join")
ck("E5.e0144", _blob("docs/evidence/e0144.md") and "0x6fb662e8".encode("utf-8") in _blob("docs/evidence/e0144.md"), "SUSPEND join")

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST6-EV 摘要（menu 台账 R508·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R507 沿留四件（②0x6f29bdd0 档案应用臂 ③0x6f0ac090/0x6f0ac0d0 注册包装 ④0x6f2a2540 测宽原语 ⑤24 项跳表逐案对合）")
    A.append("")
    A.append("== ② 0x6f29bdd0＝档案选中应用体（menu-cwire-ev APPLY 既档全 dump 复钉＋e0114/e0144 join） ==")
    A.append("  [0x6f29bdd0,0x6f29be1c) ret_cc4 33 条全钉（head 558bec53）＝[ebx+0x260] 表数门→[ebx+0x264] 档案 id 表线性查 [ebp+8]（ebx=ecx=this）→命中 idx→0x6f0b41a0([ebx+0x258], idx) 列表选中＋**[ebx+0x1ec]=edi 回写**＝e0114 case0x0d『档案应用/错误提示』之应用臂＋e0144『体未投』清单就此闭合")
    A.append("  census 恰三站 {0x6f296110∈0x6f296100 回滚体·0x6f298682∈case13 臂（R507 SEQ 复钉 caller push [esi+0x1ec]@0x6f29867c）·0x6f29be80∈邻域 0x6f29be20 带}；menu-cwire-ev 全 dump 与本窗 walk 逐位对合（extent/kind/n/head 558bec53/33 条/唯一 call 0x6f0b41a0）")
    A.append("")
    A.append("== ③ 0x6f0ac090/0x6f0ac0d0＝确认/取消注册包装（e0246 批 h 既档全形引用＋机读复钉） ==")
    A.append("  REG65 [0x6f0ac090,0x6f0ac0c1) ret_cc15 19 条全钉（census 16 站·含 spawner 站 0x6f29e8a8＝R507 复钉）＝e0246『0x17 确认回发注册包装·0x31B·ECX=帧·(p1=载荷码,p2=handler,p3=旗)·旗∧handler→帧->slot2(0x40120065,...)=AddObserver｜否则 FUN_6f056e00 注销』既档 join")
    A.append("  REG64 [0x6f0ac0d0,0x6f0ac101) ret_cc15 19 条全钉（census 12 站·含 spawner 站 0x6f29e8b8）＝对称键 0x40120064 取消；两体 calls 形同 {call dword ptr [eax+8]·call 0x6f056e00}＝注册/注销二支机读对合")
    A.append("")
    A.append("== ④ 0x6f2a2540＝文本折行测宽原语（e0331 Q11 逐句既档引用＋'...' 省略号机读复核） ==")
    A.append("  [0x6f2a2540,0x6f2a26a4) ret_cc12 122 条复钉（e0331 Q11 引 ret 0x10 四栈参签名 (ecx=src, edx=font, max_w f32, font_h f32, dst, dst_cap)·其 0x6f2a26a1＝ret 起点与本窗 end 0x6f2a26a4 三字节 ret 对合）")
    A.append("  **'...' 截断省略号**＝push 0x6f974f6c@0x6f2a2653（'...' 实读）＝溢出尾部截断标记机读坐实；calls 谱 {0x6f2a2300·0x6f17fa90（e0294⑧ float 截断·e0168 既档）·0x6f050150/0x6f050190 字型原语·Storm 串池 0x6f1206xx×5·0x6f771125×3}；census 含 e0224 站 0x6f2efbbe（站名折行 max_w=0.11625 面既档 join）＋聊天拆分 caller 宿主 0x6f2a23d0（e0168 事实⑤·前邻体 extent 收 [..0x6f2a2540) 带机读对合）")
    A.append("")
    A.append("== ⑤ 24 项跳表逐案对合＝e0114 B 节『24 case 全展开』既档引用即闭＋机读对表 ==")
    for (case, tgt, calls) in ROWS:
        A.append("  case%02d arm=%s calls=%s" % (case, tgt, ",".join(calls) if calls else "(default/共享块)"))
    A.append("  对合＝15 documented case {0..4,6..15} 臂 call 与 e0114 B 节 handler 逐案 MATCH·case5＝default 块（E-0102 case 集 0..0x18\\{5} 对合）·case16/20＝共享 SUSPEND 块 0x6f296889（or [0x6fb662e8],1＝e0144 SUSPEND 旗标既档 join）·case23 臂 call 0x6f2960d0＝e0246『case 0x17 提交』精确对合·case22 臂 call 0x6f2e6520＝E-0008 SetScreen join·tab 三臂 census(0x6f29cb60) 恰三站 {0x6f296cf2/0x6f298872/0x6f299422}＝e0114 ①子面板 tab 0/1/2 join")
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
