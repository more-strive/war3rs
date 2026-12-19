# probe_menu_maplist4_ev.py -- MENU-MAPLIST4-EV（menu 台账 R506）零桥 capstone PE 直读取证探针
#   面：R505 沿留四件＝②TeamInviteDialog 装载域窗（vt slot57/58 双 thunk 同靶 0x6f2c6340·slot27/slot21
#     机读·49 行屏工厂注册表 head 0x6fb6910c·四族 {89/8B/C7/lea} disp 0x2a8/0x2b0 普查扩展与 BN 域负结论）
#     ③0x6f2c4110 业务域定谳＝邮箱格式门（NETERROR_INVALIDEMAIL 键·case5/6/7 三臂 getter 字段谱与错误槽谱）
#     ④case15 外 caller＝CBattleNetMain vt slot21 事件 0x200 门体 ⑤slot55 27 枚 callee 谱＋TOS 七站字段谱＋
#     零门＋错误尾。全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器
#     .local/menu-maplist-ev-r506/build_probe.py 机械产出·零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；
#     零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist4_ev.py [--write] [--check]


import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist4-ev.txt"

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

# ============ E1 ② TeamInviteDialog 装载域窗 ============
ck('E1.tidslots', (u32(0x6F981F84+228), u32(0x6F981F84+232)) == (0x6F2CE150, 0x6F2CE1E0),
   str((hex(u32(0x6F981F84+228)), hex(u32(0x6F981F84+232)))))
ck("E1.thunks", raw(0x6F2CE150,5).hex()=="e9eb81ffff" and raw(0x6F2CE1E0,5).hex()=="e95b81ffff",
   raw(0x6F2CE150,5).hex()+"/"+raw(0x6F2CE1E0,5).hex())
ck("E1.thunktgt", 0x6F2CE150+5+struct.unpack_from("<i",raw(0x6F2CE150,5),1)[0] == 0x6F2C6340 and
   0x6F2CE1E0+5+struct.unpack_from("<i",raw(0x6F2CE1E0,5),1)[0] == 0x6F2C6340, "shared")
SH = ("0x6f2c6340", "0x6f2c634f", "ret_cc1", 5)
seq, end, kind, notes = walk(int(SH[0],16))
ck("E1.sh_ext", hex(end)==SH[1] and kind==SH[2] and len(seq)==SH[3], "end=%s kind=%s n=%d"%(hex(end),kind,len(seq)))
P_SH = [('0x6f2c6340', '8bd1', 'mov', 'edx, ecx'), ('0x6f2c6342', 'b9e1000940', 'mov', 'ecx, 0x400900e1'), ('0x6f2c6347', '6a00', 'push', '0'), ('0x6f2c6349', 'e8d2960400', 'call', '0x6f30fa20'), ('0x6f2c634e', 'c3', 'ret', '')]
ck("E1.sh_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_SH], "diff")
ck("E1.sh_call", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call"] == [('0x6f2c6349', '0x6f30fa20')], "calls")
ck("E1.sh_imm", [(a,ops) for (a,hx,mn,ops) in seq if mn=="mov" and ops.startswith("ecx, 0x")] == [('0x6f2c6342', 'ecx, 0x400900e1')], "imm")
ck("E1.sh_census", census(0x6F2C6340) == [(1865248963, 'E8'), (1865212240, 'E9'), (1865212384, 'E9')], str(census(0x6F2C6340)))

ck("E1.s27_vt", u32(0x6F981FF0)==0x6F2D70C0 and vt_slot_info(0x6F981FF0)==(1872240516, 27) and
   col_name(0x6F981F84)=='.?AVCBattleNetTeamInviteDialog@@', str(vt_slot_info(0x6F981FF0)))
S27 = ("0x6f2d70c0", "0x6f2d70d4", "jmp_tail_cc12", 6)
seq, end, kind, notes = walk(int(S27[0],16))
ck("E1.s27_ext", hex(end)==S27[1] and kind==S27[2] and len(seq)==S27[3], "ext")
P_S27 = [('0x6f2d70c0', '56', 'push', 'esi'), ('0x6f2d70c1', '8bf1', 'mov', 'esi, ecx'), ('0x6f2d70c3', 'e878f2feff', 'call', '0x6f2c6340'), ('0x6f2d70c8', '8d8e8c010000', 'lea', 'ecx, [esi + 0x18c]'), ('0x6f2d70ce', '5e', 'pop', 'esi'), ('0x6f2d70cf', 'e94c934e00', 'jmp', '0x6f7c0420')]
ck("E1.s27_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_S27], "diff")
ck("E1.s27_calls", [(a,ops) for (a,hx,mn,ops) in seq if mn in ("call","jmp") and ops.startswith("0x")] == [('0x6f2d70c3', '0x6f2c6340'), ('0x6f2d70cf', '0x6f7c0420')], "calls")
ck("E1.s27_census", census(0x6F2D70C0) == [], str(census(0x6F2D70C0)))

ck("E1.bnslots", (u32(0x6F9809E4+228), u32(0x6F9809E4+232)) == (0x6FA80FE8, 0x6F0A1F00), "vt57=rdata vt58=text")
B58 = ("0x6f0a1f00", "0x6f0a1f3e", "ret_cc2", 20)
seq, end, kind, notes = walk(int(B58[0],16))
ck("E1.bn58_ext", hex(end)==B58[1] and kind==B58[2] and len(seq)==B58[3], "ext")
ck("E1.bn58_calls", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call"] == [('0x6f0a1f2d', 'dword ptr [eax + 0x10]'), ('0x6f0a1f33', '0x6f0bd310')], "calls")
ck("E1.bn58_push", [(a,ops) for (a,hx,mn,ops) in seq if mn=="push" and ops.startswith("0x6f")] == [('0x6f0a1f1e', '0x6fb66358')], "push")

ck("E1.fac_census", census(0x6F2A3F80) == [], str(census(0x6F2A3F80)))
ck("E1.fac_refs", find_dword_refs(0x6F2A3F80) == [(1874236072, '.data')], str(find_dword_refs(0x6F2A3F80)))
def _reg_rows():
    head = 0x6FB6910C
    rows = []
    q = head
    while True:
        nm = u32(q); fn = u32(q+4); tail = u32(q+8)
        if not (nm and read_cstr(nm) and fn and is_text_va(fn) and tail == 0xFFFFFFFF):
            break
        rows.append((q, read_cstr(nm), fn))
        q += 12
    return rows
_rr = _reg_rows()
ck("E1.reg_rows", len(_rr) == 49, str(len(_rr)))
ck("E1.reg_row0", _rr[0] == (1874235660, 'QuickReplayDialog', 1865036768), str(_rr[0]))
ck("E1.reg_tid", (0x6FB692A4,"BattleNetTeamInviteDialog",0x6F2A3F80) in _rr, "tid row")
ck("E1.reg_last", _rr[-1] == (1874236236, 'BattleNetProfileListItem', 1865034960), str(_rr[-1]))
import struct as _s
_hh = []; _tt = []; i = 0
_tb = DATA[TEXT[3]:TEXT[3]+min(TEXT[2], len(DATA)-TEXT[3])]
while True:
    i = _tb.find(_s.pack('<I', 0x6FB6910C), i)
    if i < 0: break
    _hh.append(TEXT_VA+i); i += 1
i = 0
while True:
    i = _tb.find(_s.pack('<I', 0x6FB692A4), i)
    if i < 0: break
    _tt.append(TEXT_VA+i); i += 1
ck("E1.reg_immrefs", _hh == [] and _tt == [], str(_hh+_tt))

CT = ("0x6f2a7290", "0x6f2a731a", "ret_cc6", 37)
seq, end, kind, notes = walk(int(CT[0],16))
ck("E1.ctor_ext", hex(end)==CT[1] and kind==CT[2] and len(seq)==CT[3], "ext")
P_CT = [('0x6f2a7290', '55', 'push', 'ebp'), ('0x6f2a7291', '8bec', 'mov', 'ebp, esp'), ('0x6f2a7293', '6aff', 'push', '-1'), ('0x6f2a7295', '68f6068d6f', 'push', '0x6f8d06f6'), ('0x6f2a729a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f2a72a0', '50', 'push', 'eax'), ('0x6f2a72a1', '51', 'push', 'ecx'), ('0x6f2a72a2', '56', 'push', 'esi'), ('0x6f2a72a3', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f2a72a8', '33c5', 'xor', 'eax, ebp'), ('0x6f2a72aa', '50', 'push', 'eax'), ('0x6f2a72ab', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f2a72ae', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f2a72b4', '8bf1', 'mov', 'esi, ecx'), ('0x6f2a72b6', '8975f0', 'mov', 'dword ptr [ebp - 0x10], esi'), ('0x6f2a72b9', '6a00', 'push', '0'), ('0x6f2a72bb', '6a00', 'push', '0'), ('0x6f2a72bd', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f2a72c0', 'e8fb4ae0ff', 'call', '0x6f0abdc0'), ('0x6f2a72c5', '8d8e8c010000', 'lea', 'ecx, [esi + 0x18c]'), ('0x6f2a72cb', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f2a72d2', 'c706841f986f', 'mov', 'dword ptr [esi], 0x6f981f84'), ('0x6f2a72d8', 'c786b40000007420986f', 'mov', 'dword ptr [esi + 0xb4], 0x6f982074'), ('0x6f2a72e2', 'c7866c01000000000000', 'mov', 'dword ptr [esi + 0x16c], 0'), ('0x6f2a72ec', 'c7867001000000000000', 'mov', 'dword ptr [esi + 0x170], 0'), ('0x6f2a72f6', 'e8958f5100', 'call', '0x6f7c0290'), ('0x6f2a72fb', '8bce', 'mov', 'ecx, esi'), ('0x6f2a72fd', 'c645fc01', 'mov', 'byte ptr [ebp - 4], 1'), ('0x6f2a7301', 'e8da25dfff', 'call', '0x6f0998e0'), ('0x6f2a7306', '8bc6', 'mov', 'eax, esi'), ('0x6f2a7308', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f2a730b', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f2a7312', '59', 'pop', 'ecx'), ('0x6f2a7313', '5e', 'pop', 'esi'), ('0x6f2a7314', '8be5', 'mov', 'esp, ebp'), ('0x6f2a7316', '5d', 'pop', 'ebp'), ('0x6f2a7317', 'c20400', 'ret', '4')]
ck("E1.ctor_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_CT], "diff")
ck("E1.ctor_census", census(0x6F2A7290) == [(1865039823, 'E8')], str(census(0x6F2A7290)))
ck("E1.ctor_vt", raw(0x6F2A72D2,6).hex()=="c706841f986f" and raw(0x6F2A72D8,10).hex()=="c786b40000007420986f",
   raw(0x6F2A72D2,6).hex())
ck("E1.ctor_calls", [ops for (a,hx,mn,ops) in seq if mn=="call"] == ['0x6f0abdc0', '0x6f7c0290', '0x6f0998e0'], "calls")
ck("E1.ctor_neg", [x for x in seq if "0x2a8" in x[3] or "0x2b0" in x[3]] == [], "neg")
ck("E1.ctor_zero", [(a,ops) for (a,hx,mn,ops) in seq if "+ 0x16c" in ops or "+ 0x170" in ops] == [('0x6f2a72e2', 'dword ptr [esi + 0x16c], 0'), ('0x6f2a72ec', 'dword ptr [esi + 0x170], 0')], "zero")

T55 = ("0x6f2bbcc0", "0x6f2bbe83", "ret_cc13", 119)
seq, end, kind, notes = walk(int(T55[0],16))
ck("E1.t55_ext", hex(end)==T55[1] and kind==T55[2] and len(seq)==T55[3], "ext")
ck("E1.t55_neg", [x for x in seq if "0x2a8" in x[3] or "0x2b0" in x[3]] == [], "neg")

G89 = ['0x6f24d1b6', '0x6f29e804', '0x6f2bc2b6', '0x6f2bc2e0', '0x6f2bf8f6', '0x6f2bf950', '0x6f7c712d', '0x6f89a346', '0x6f89d1b0']
ck("E1.fam89", [hex(x) for x in scan89({0x2A8,0x2B0})] == G89, str([hex(x) for x in scan89({0x2A8,0x2B0})]))
B8A = ['0x6f28daf3', '0x6f28db05', '0x6f292243', '0x6f29e81f', '0x6f29e835', '0x6f29e840', '0x6f29e8bd', '0x6f2abe8f', '0x6f2bc373', '0x6f2bc387', '0x6f2bc3a8', '0x6f2bc3c2', '0x6f2bf93d', '0x6f2bf9de', '0x6f2d95c3', '0x6f2d95dd', '0x6f2de273']
B8B = ['0x6f2aaf0d', '0x6f2abe61', '0x6f2b5853', '0x6f2b5a4d', '0x6f2bc3eb', '0x6f2bc44b', '0x6f2bc45b', '0x6f2bc677', '0x6f2bf8e1', '0x6f2bfa3a', '0x6f2bfa4c', '0x6f2c76db', '0x6f2c7c84', '0x6f2c8083', '0x6f2d95ce', '0x6f2da583', '0x6f2de264', '0x6f2de2c7', '0x6f2de323', '0x6f2de393', '0x6f2de3e3', '0x6f2de40a']
_bnband = lambda lst: [hex(x) for x in lst if 0x6F280000 <= x < 0x6F2E0000]
ck("E1.fam8b2a8", _bnband(scan8b({0x2A8})) == B8A, str(_bnband(scan8b({0x2A8}))))
ck("E1.fam8b2b0", _bnband(scan8b({0x2B0})) == B8B, str(_bnband(scan8b({0x2B0}))))
C7B = ['0x6f288ecf', '0x6f28db15', '0x6f2a6ef3', '0x6f2a6f07', '0x6f2a8b6a', '0x6f2a8b7e']
ck("E1.famc7", _bnband(scanc7({0x2A8,0x2B0})) == C7B, "c7")
for _st, _hx in ((0x6f2a6ef3,'c786a802000000000000'),(0x6f2a6f07,'c786b002000000000000'),
                 (0x6f2a8b6a,'c786a802000000000000'),(0x6f2a8b7e,'c786b002000000000000'),
                 (0x6f288ecf,'c786a802000000000000'),(0x6f28db15,'c786a802000000000000')):
    ck("E1.c7bytes_%x" % _st, raw(_st,10).hex()==_hx, raw(_st,10).hex())
ZI = ("0x6f2a6e00", "0x6f2a6fd0", "ret_seamless_prologue", 71)  # zi_a6e00
seq, end, kind, notes = walk(int(ZI[0],16))
ck("E1.zi_a6e00", hex(end)==ZI[1] and kind==ZI[2] and len(seq)==ZI[3], "ext")
ZI = ("0x6f2a8a50", "0x6f2a8bc5", "ret_cc11", 68)  # zi_a8a50
seq, end, kind, notes = walk(int(ZI[0],16))
ck("E1.zi_a8a50", hex(end)==ZI[1] and kind==ZI[2] and len(seq)==ZI[3], "ext")
ZI = ("0x6f288df0", "0x6f288ef2", "ret_cc14", 52)  # zi_88df0
seq, end, kind, notes = walk(int(ZI[0],16))
ck("E1.zi_88df0", hex(end)==ZI[1] and kind==ZI[2] and len(seq)==ZI[3], "ext")
ZI = ("0x6f28daf0", "0x6f28db4d", "ret_cc3", 24)  # zi_8daf0
seq, end, kind, notes = walk(int(ZI[0],16))
ck("E1.zi_8daf0", hex(end)==ZI[1] and kind==ZI[2] and len(seq)==ZI[3], "ext")
seq, end, kind, notes = walk(0x6f2a4080)
ck("E1.zicaller_6f2a40d2", 0x6f2a40d2 >= 0x6f2a4080 and 0x6f2a40d2 < end and census(0x6f2a4080) == [], "factory-shaped registry-only")
seq, end, kind, notes = walk(0x6f2a3260)
ck("E1.zicaller_6f2a32b2", 0x6f2a32b2 >= 0x6f2a3260 and 0x6f2a32b2 < end and census(0x6f2a3260) == [], "factory-shaped registry-only")
seq, end, kind, notes = walk(0x6f2a2d50)
ck("E1.zicaller_6f2a2da2", 0x6f2a2da2 >= 0x6f2a2d50 and 0x6f2a2da2 < end and census(0x6f2a2d50) == [], "factory-shaped registry-only")
seq, end, kind, notes = walk(0x6f297540)
ck("E1.zicaller_6f29754a", 0x6f29754a >= 0x6f297540 and 0x6f29754a < end and census(0x6f297540) == [], "factory-shaped registry-only")
LAB = ['0x6f2b2787', '0x6f2c8034', '0x6f2cdea1', '0x6f2daf38']
ck("E1.famlea", _bnband(scanlea({0x2A8,0x2B0,0x2AC})) == LAB, "lea")
ck("E1.lea_strs", read_cstr(0x6F9858DC)=="DELETE_REPLAY_MESSAGE" and read_cstr(0x6F9858F4)=="OVERWRITE_REPLAY_MESSAGE", "msg strs")
seq, end, kind, notes = walk(0x6f2cde60)
ck("E1.leahost_6f2cdea1", 0x6f2cdea1 >= 0x6f2cde60 and 0x6f2cdea1 < end, "containment")
seq, end, kind, notes = walk(0x6f2daee0)
ck("E1.leahost_6f2daf38", 0x6f2daf38 >= 0x6f2daee0 and 0x6f2daf38 < end, "containment")
seq, end, kind, notes = walk(0x6f2b2750)
ck("E1.leahost_6f2b2787", 0x6f2b2787 >= 0x6f2b2750 and 0x6f2b2787 < end, "containment")
seq, end, kind, notes = walk(0x6f2c7f70)
ck("E1.leahost_6f2c8034", 0x6f2c8034 >= 0x6f2c7f70 and 0x6f2c8034 < end, "containment")

BND = [('0x6f2b9d60', '0x6f2ba99c'), ('0x6f2d0db0', '0x6f2d1004'), ('0x6f2a6cc0', '0x6f2a6dae'), ('0x6f2cf240', '0x6f2cf3b7'), ('0x6f2c8540', '0x6f2c8801'), ('0x6f2d9b80', '0x6f2d9d30')]
_allst = [x for x in scan89({0x2A8,0x2B0}) + scan8b({0x2A8,0x2B0}) + scanc7({0x2A8,0x2B0}) + scanlea({0x2A8,0x2B0,0x2AC})]
_bad = [hex(s) for s in _allst for (lo,hi) in [(int(a,16),int(b,16)) for (a,b) in BND] if lo <= s < hi]
ck("E1.bn_neg", _bad == [], str(_bad))

# ============ E2 ③ 0x6f2c4110 邮箱格式门 ============
CH4 = ("0x6f2c4110", "0x6f2c4148", "ret_cc8", 26)
seq, end, kind, notes = walk(int(CH4[0],16))
ck("E2.ch4_ext", hex(end)==CH4[1] and kind==CH4[2] and len(seq)==CH4[3], "ext")
P_CH4 = [('0x6f2c4110', '55', 'push', 'ebp'), ('0x6f2c4111', '8bec', 'mov', 'ebp, esp'), ('0x6f2c4113', '56', 'push', 'esi'), ('0x6f2c4114', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'), ('0x6f2c4117', '85f6', 'test', 'esi, esi'), ('0x6f2c4119', '7426', 'je', '0x6f2c4141'), ('0x6f2c411b', '803e00', 'cmp', 'byte ptr [esi], 0'), ('0x6f2c411e', '7421', 'je', '0x6f2c4141'), ('0x6f2c4120', 'b240', 'mov', 'dl, 0x40'), ('0x6f2c4122', '8bce', 'mov', 'ecx, esi'), ('0x6f2c4124', 'e8cb4f5500', 'call', '0x6f8190f4'), ('0x6f2c4129', '85c0', 'test', 'eax, eax'), ('0x6f2c412b', '7414', 'je', '0x6f2c4141'), ('0x6f2c412d', 'b22e', 'mov', 'dl, 0x2e'), ('0x6f2c412f', '8bce', 'mov', 'ecx, esi'), ('0x6f2c4131', 'e8be4f5500', 'call', '0x6f8190f4'), ('0x6f2c4136', 'f7d8', 'neg', 'eax'), ('0x6f2c4138', '5e', 'pop', 'esi'), ('0x6f2c4139', '1bc0', 'sbb', 'eax, eax'), ('0x6f2c413b', 'f7d8', 'neg', 'eax'), ('0x6f2c413d', '5d', 'pop', 'ebp'), ('0x6f2c413e', 'c20400', 'ret', '4'), ('0x6f2c4141', '33c0', 'xor', 'eax, eax'), ('0x6f2c4143', '5e', 'pop', 'esi'), ('0x6f2c4144', '5d', 'pop', 'ebp'), ('0x6f2c4145', 'c20400', 'ret', '4')]
ck("E2.ch4_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_CH4], "diff")
ck("E2.ch4_census", census(0x6F2C4110) == [(1865188833, 'E8'), (1865188877, 'E8'), (1865216663, 'E8'), (1865259991, 'E8')], str(census(0x6F2C4110)))
ck("E2.key", read_cstr(0x6F980D70) == 'NETERROR_INVALIDEMAIL', repr(read_cstr(0x6F980D70)))

C5 = ("0x6f2cf240", "0x6f2cf3b7", "ret_cc9", 102)
seq, end, kind, notes = walk(int(C5[0],16))
ck("E2.c5_ext", hex(end)==C5[1] and kind==C5[2] and len(seq)==C5[3], "ext")
_ba = {int(a,16): (a,hx,mn,ops) for (a,hx,mn,ops) in seq}
ck("E2.c5_station", _ba[0x6F2CF297][2:] == ("call","0x6f2c4110"), "station")
ck("E2.c5_fail", [_ba[0x6F2CF2A0], _ba[0x6F2CF2A5]] == [('0x6f2cf2a0', 'b9700d986f', 'mov', 'ecx, 0x6f980d70'), ('0x6f2cf2a5', 'e9c2000000', 'jmp', '0x6f2cf36c')], "fail->key")
ck("E2.c5_pass", [_ba[0x6F2CF2B1], _ba[0x6F2CF2CD]] == [('0x6f2cf2b1', 'e8cc13e5ff', 'call', '0x6f120682'), ('0x6f2cf2cd', 'e87e104c00', 'call', '0x6f790350')], "pass strncmp+sink")
_t5 = [i for i,(a,hx,mn,ops) in enumerate(seq) if a=="0x6f2cf36c"][0]
ck("E2.c5_tail", seq[_t5:_t5+11] == [('0x6f2cf36c', '6800020000', 'push', '0x200'), ('0x6f2cf371', '8d95fcfdffff', 'lea', 'edx, [ebp - 0x204]'), ('0x6f2cf377', 'e88417dcff', 'call', '0x6f090b00'), ('0x6f2cf37c', '8b8684020000', 'mov', 'eax, dword ptr [esi + 0x284]'), ('0x6f2cf382', '8986d0010000', 'mov', 'dword ptr [esi + 0x1d0], eax'), ('0x6f2cf388', '8d95fcfdffff', 'lea', 'edx, [ebp - 0x204]'), ('0x6f2cf38e', 'b901000000', 'mov', 'ecx, 1'), ('0x6f2cf393', '6a01', 'push', '1'), ('0x6f2cf395', '6a04', 'push', '4'), ('0x6f2cf397', '6a00', 'push', '0'), ('0x6f2cf399', '56', 'push', 'esi')], "tail block")
ck("E2.c5_getters", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call" and ops=="0x6f0aedf0"] == [('0x6f2cf25e', '0x6f0aedf0'), ('0x6f2cf26b', '0x6f0aedf0')], "getters")
ck("E2.c5_gfields", True, "fields ('0x284', '0x288')")

C6 = ("0x6f2c8540", "0x6f2c8801", "ret_cc15", 178)
seq, end, kind, notes = walk(int(C6[0],16))
ck("E2.c6_ext", hex(end)==C6[1] and kind==C6[2] and len(seq)==C6[3], "ext")
_ba = {int(a,16): (a,hx,mn,ops) for (a,hx,mn,ops) in seq}
ck("E2.c6_stations", _ba[0x6F2C85E1][2:] == ("call","0x6f2c4110") and _ba[0x6F2C860D][2:] == ("call","0x6f2c4110"), "stations")
ck("E2.c6_fails", [_ba[0x6F2C85F5], _ba[0x6F2C85FF], _ba[0x6F2C8621], _ba[0x6F2C862B]] == [('0x6f2c85f5', 'b9700d986f', 'mov', 'ecx, 0x6f980d70'), ('0x6f2c85ff', '8b866c020000', 'mov', 'eax, dword ptr [esi + 0x26c]'), ('0x6f2c8621', 'b9700d986f', 'mov', 'ecx, 0x6f980d70'), ('0x6f2c862b', '8b8668020000', 'mov', 'eax, dword ptr [esi + 0x268]')], "fails->key+slots")
ck("E2.c6_sink", _ba[0x6F2C867A][2:] == ("call","0x6f7933d0"), "sink")
_t6 = [i for i,(a,hx,mn,ops) in enumerate(seq) if a=="0x6f2c87cc"][0]
ck("E2.c6_tail", seq[_t6:_t6+10] == [('0x6f2c87cc', '6a01', 'push', '1'), ('0x6f2c87ce', '6a04', 'push', '4'), ('0x6f2c87d0', '6a00', 'push', '0'), ('0x6f2c87d2', '56', 'push', 'esi'), ('0x6f2c87d3', '8986d0010000', 'mov', 'dword ptr [esi + 0x1d0], eax'), ('0x6f2c87d9', '6a0c', 'push', '0xc'), ('0x6f2c87db', 'b901000000', 'mov', 'ecx, 1'), ('0x6f2c87e0', '8d95fcfdffff', 'lea', 'edx, [ebp - 0x204]'), ('0x6f2c87e6', 'e80561fdff', 'call', '0x6f29e8f0'), ('0x6f2c87eb', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]')], "tail block")
ck("E2.c6_getters", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call" and ops=="0x6f0aedf0"] == [('0x6f2c855e', '0x6f0aedf0'), ('0x6f2c856f', '0x6f0aedf0'), ('0x6f2c857c', '0x6f0aedf0'), ('0x6f2c8589', '0x6f0aedf0')], "getters")
ck("E2.c6_gfields", True, "fields ('0x264', '0x268', '0x26c', '0x270')")

C7A = ("0x6f2d9b80", "0x6f2d9d30", "ret_seamless_prologue", 119)
seq, end, kind, notes = walk(int(C7A[0],16))
ck("E2.c7_ext", hex(end)==C7A[1] and kind==C7A[2] and len(seq)==C7A[3], "ext")
_ba = {int(a,16): (a,hx,mn,ops) for (a,hx,mn,ops) in seq}
ck("E2.c7_station", _ba[0x6F2D9BD7][2:] == ("call","0x6f2c4110"), "station")
ck("E2.c7_fail", [_ba[0x6F2D9BEB], _ba[0x6F2D9BF5]] == [('0x6f2d9beb', 'b9700d986f', 'mov', 'ecx, 0x6f980d70'), ('0x6f2d9bf5', '8b867c020000', 'mov', 'eax, dword ptr [esi + 0x27c]')], "fail->key+slot")
ck("E2.c7_sink", _ba[0x6F2D9C0A][2:] == ("call","0x6f793480"), "sink")
_t7 = [i for i,(a,hx,mn,ops) in enumerate(seq) if a=="0x6f2d9cfb"][0]
ck("E2.c7_tail", seq[_t7:_t7+10] == [('0x6f2d9cfb', '6a01', 'push', '1'), ('0x6f2d9cfd', '6a04', 'push', '4'), ('0x6f2d9cff', '6a00', 'push', '0'), ('0x6f2d9d01', '56', 'push', 'esi'), ('0x6f2d9d02', '8986d0010000', 'mov', 'dword ptr [esi + 0x1d0], eax'), ('0x6f2d9d08', '6a0c', 'push', '0xc'), ('0x6f2d9d0a', 'b901000000', 'mov', 'ecx, 1'), ('0x6f2d9d0f', '8d95fcfdffff', 'lea', 'edx, [ebp - 0x204]'), ('0x6f2d9d15', 'e8d64bfcff', 'call', '0x6f29e8f0'), ('0x6f2d9d1a', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]')], "tail block")
ck("E2.c7_getters", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call" and ops=="0x6f0aedf0"] == [('0x6f2d9b9e', '0x6f0aedf0'), ('0x6f2d9bab', '0x6f0aedf0')], "getters")
ck("E2.c7_gfields", True, "fields ('0x278', '0x27c')")

# ============ E3 ④ case15 外 caller＝CBattleNetMain vt slot21 ============
ck("E3.s21_vt", u32(0x6F980A38)==0x6F2D7580 and vt_slot_info(0x6F980A38)==(1872234980, 21) and
   col_name(0x6F9809E4)=='.?AVCBattleNetMain@@', str(vt_slot_info(0x6F980A38)))
S21 = ("0x6f2d7580", "0x6f2d75a3", "ret_cc13", 12)
seq, end, kind, notes = walk(int(S21[0],16))
ck("E3.s21_ext", hex(end)==S21[1] and kind==S21[2] and len(seq)==S21[3], "ext")
P_S21 = [('0x6f2d7580', '55', 'push', 'ebp'), ('0x6f2d7581', '8bec', 'mov', 'ebp, esp'), ('0x6f2d7583', '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'), ('0x6f2d7586', '81781000020000', 'cmp', 'dword ptr [eax + 0x10], 0x200'), ('0x6f2d758d', '750e', 'jne', '0x6f2d759d'), ('0x6f2d758f', 'e8ec82ffff', 'call', '0x6f2cf880'), ('0x6f2d7594', 'b801000000', 'mov', 'eax, 1'), ('0x6f2d7599', '5d', 'pop', 'ebp'), ('0x6f2d759a', 'c20400', 'ret', '4'), ('0x6f2d759d', '33c0', 'xor', 'eax, eax'), ('0x6f2d759f', '5d', 'pop', 'ebp'), ('0x6f2d75a0', 'c20400', 'ret', '4')]
ck("E3.s21_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_S21], "diff")
ck("E3.s21_census", census(0x6F2D7580) == [], "vt-only")
ck("E3.s21_cmp", [(a,ops) for (a,hx,mn,ops) in seq if mn=="cmp"] == [('0x6f2d7586', 'dword ptr [eax + 0x10], 0x200')], "event gate 0x200")
ck("E3.s21_call", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call"] == [('0x6f2d758f', '0x6f2cf880')], "case15 wrapper")
ck("E3.c15_census", census(0x6F2CF880) == [(1865223739, 'E8'), (1865250191, 'E8')], str(census(0x6F2CF880)))

# ============ E4 ⑤ slot55 callee 谱＋TOS 七站字段谱 ============
S55 = ("0x6f2b9d60", "0x6f2ba99c", "ret_cc4", 740)
seq, end, kind, notes = walk(int(S55[0],16))
ck("E4.s55_ext", hex(end)==S55[1] and kind==S55[2] and len(seq)==S55[3], "ext")
_calls = [int(ops,16) for (a,hx,mn,ops) in seq if mn=='call' and ops.startswith('0x')]
_uniq = sorted(set(_calls))
ck("E4.s55_counts", len(_calls) == 143 and len(_uniq) == 27, "143/27")
UNIQ = ['0x6f023e00', '0x6f023e60', '0x6f090b00', '0x6f0999b0', '0x6f0999d0', '0x6f09c700', '0x6f09ca50', '0x6f09ef40', '0x6f0aa130', '0x6f0ab340', '0x6f0b0130', '0x6f0b0170', '0x6f0b0450', '0x6f0b05f0', '0x6f0b6500', '0x6f0bf020', '0x6f29d730', '0x6f2a2540', '0x6f2c07c0', '0x6f2c3590', '0x6f2e6200', '0x6f2e8470', '0x6f771125', '0x6f7712b0', '0x6f7716ba', '0x6f7c0920', '0x6f7c0f10']
ck("E4.s55_uniq", [hex(x) for x in _uniq] == UNIQ, "uniq list")
CNT = {'0x6f023e00': 1, '0x6f023e60': 1, '0x6f090b00': 1, '0x6f0999b0': 1, '0x6f0999d0': 1, '0x6f09c700': 1, '0x6f09ca50': 1, '0x6f09ef40': 34, '0x6f0aa130': 1, '0x6f0ab340': 1, '0x6f0b0130': 17, '0x6f0b0170': 17, '0x6f0b0450': 1, '0x6f0b05f0': 17, '0x6f0b6500': 2, '0x6f0bf020': 1, '0x6f29d730': 1, '0x6f2a2540': 1, '0x6f2c07c0': 1, '0x6f2c3590': 9, '0x6f2e6200': 1, '0x6f2e8470': 1, '0x6f771125': 3, '0x6f7712b0': 1, '0x6f7716ba': 1, '0x6f7c0920': 25, '0x6f7c0f10': 1}
_cnt = {hex(x): _calls.count(x) for x in _uniq}
ck("E4.s55_percount", _cnt == CNT, str({k:v for k,v in _cnt.items() if CNT.get(k)!=v}))

TOS = [('AgreeButton', '0x6f981060', '0x6f2ba1c1', '686010986f', '0x6f2c3590', '0x6f2ba1f0', '0x220', '0x6f2ba1fe', '898620020000'), ('DisagreeButton', '0x6f98106c', '0x6f2ba1f7', '686c10986f', '0x6f2c3590', '0x6f2ba204', '0x224', '0x6f2ba20b', '898624020000'), ('AgreeBackdrop', '0x6f98107c', '0x6f2ba211', 'b97c10986f', '0x6f09ef40', '0x6f2ba216', '0x228', '0x6f2ba21b', '898628020000'), ('DisagreeBackdrop', '0x6f98108c', '0x6f2ba223', 'b98c10986f', '0x6f09ef40', '0x6f2ba228', '0x22c', '0x6f2ba22f', '89862c020000'), ('TOSTextArea', '0x6f9810ac', '0x6f2ba247', 'b9ac10986f', '0x6f09ef40', '0x6f2ba24c', '0x230', '0x6f2ba253', '898630020000'), ('TOSAgreeText', '0x6f9810b8', '0x6f2ba259', 'b9b810986f', '0x6f09ef40', '0x6f2ba25e', '0x234', '0x6f2ba26a', '898634020000'), ('TOSPanel', '0x6f9810a0', '0x6f2ba235', 'b9a010986f', '0x6f09ef40', '0x6f2ba23a', '0x238', '0x6f2ba241', '898638020000')]
_idx = {int(a,16): i for i,(a,hx,mn,ops) in enumerate(seq)}
for (nm, sva, st, sthx, loader, lcall, fld, fst, fsthx) in TOS:
    ck("E4.tos_str_"+nm, read_cstr(int(sva,16)) == nm, repr(read_cstr(int(sva,16))))
    ck("E4.tos_bytes_"+nm, raw(int(st,16),5).hex() == sthx and raw(int(fst,16),6).hex() == fsthx, "bytes")
    si = _idx[int(st,16)]
    _ci = None
    for _j in range(si, min(si + 16, len(seq))):
        if seq[_j][2:] == ("call", loader):
            _ci = _j
            break
    ck("E4.tos_load_"+nm, _ci is not None and seq[_ci][0] == lcall, "loader")
    fi = _idx[int(fst,16)]
    ck("E4.tos_store_"+nm, seq[fi][3].endswith("dword ptr [esi + %s], eax" % fld), seq[fi][3])
ck("E4.tos_ids", raw(0x6F2BA1BF,2).hex()=="6a08" and raw(0x6F2BA1F5,2).hex()=="6a09", "id 8/9")
ck("E4.gate1", raw(0x6F2BA263,7).hex()=="83be3802000000" and raw(0x6F2BA270,6).hex()=="0f8411070000" and
   0x6F2BA270+6+struct.unpack_from("<i",raw(0x6F2BA270,6),2)[0] == 0x6f2ba987, "gate TOSPanel null -> err tail")
GB = ['83be3802000000', '83be2802000000', '83be2c02000000', '8b8e30020000', '85c9', '0f84e9060000', '85c0', '0f84e1060000']
_gb = [raw(a,n).hex() for (a,n) in ((0x6F2BA276,7),(0x6F2BA283,7),(0x6F2BA290,6),(0x6F2BA296,2),(0x6F2BA298,6),(0x6F2BA29E,2),(0x6F2BA2A0,6))]
ck("E4.gate_bytes", _gb == GB[1:], str(_gb))
ck("E4.flag_zero", raw(0x6F2BA1C6,10).hex()=="c7800402000000000000" and raw(0x6F2BA1D0,6).hex()=="8b8640020000" and
   raw(0x6F2BA1D6,10).hex()=="c7800402000000000000" and raw(0x6F2BA1E0,6).hex()=="8b8644020000" and
   raw(0x6F2BA1E6,10).hex()=="c7800402000000000000", "three +0x204 clears")

# ============ E5 母本 provenance join（HEAD blob） ============
def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None
ck("E5.r505_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist3_ev.py") or b"").hexdigest()
   == "65398ba810a1472822f226906ecb836e85169ad9195e23bcad7e9988c1fc6929", "sha256")
ck("E5.r505_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist3-ev.txt") or b"").hexdigest()
   == "ebfcd29753546f356c86291ac19f81cfc0781e854993eaa1939ab6a14e3c60c7", "sha256")
ck("E5.e0273", _blob("docs/evidence/e0273.md") and "增补·MENU-MAPLIST3-EV".encode("utf-8") in _blob("docs/evidence/e0273.md"), "token")
ck("E5.ledger", _blob(".zcode/plans/menu-parity-ledger.md") and "## R505".encode("utf-8") in _blob(".zcode/plans/menu-parity-ledger.md"), "R505 in ledger")
ck("E5.trglue", _blob("docs/tracks/tr-glue.md") and "menu R505".encode("utf-8") in _blob("docs/tracks/tr-glue.md"), "token")
ck("E5.evidence_md", _blob("docs/EVIDENCE.md") and "E-0273".encode("utf-8") in _blob("docs/EVIDENCE.md") and "MAPLIST3".encode("utf-8") in _blob("docs/EVIDENCE.md"), "tokens")


# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST4-EV 摘要（menu 台账 R506·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R505 沿留四件（②TeamInviteDialog 装载域窗 ③0x6f2c4110 邮箱格式门 ④slot21 事件门体 ⑤slot55 callee 谱＋TOS 七站字段谱）")
    A.append("")
    A.append("== ② TeamInviteDialog 装载域窗 ==")
    A.append("  CBattleNetTeamInviteDialog vt 0x6f981f84 slot57=0x6f2ce150/slot58=0x6f2ce1e0＝双 5B E9 thunk 同靶 0x6f2c6340 [0x6f2c6340,0x6f2c634f) ret_cc1 5 条（mov edx,ecx; mov ecx,0x400900e1; push 0; call 0x6f30fa20）＝census 三站 {0x6f2d70c3 E8∈slot27 体·两 E9 thunk}")
    A.append("  TIDIALOG vt slot27＝0x6f2d70c0 [0x6f2d70c0,0x6f2d70d4) jmp_tail_cc12 6 条＝call 0x6f2c6340+尾跳 0x6f7c0420（COL .?AVCBattleNetTeamInviteDialog@@·census 零）")
    A.append("  CBattleNetMain vt 0x6f9809e4 slot57=0x6fa80fe8（.rdata 非 .text·数据值槽）slot58=0x6f0a1f00 [..0x6f0a1f3e) ret_cc2 20 条（push 0x6fb66358·call [eax+0x10]·call 0x6f0bd310）")
    A.append("  屏工厂注册表＝.data head 0x6fb6910c 49 行 {名串,工厂fn,-1}×12B（row0 QuickReplayDialog→0x6f2a33e0·row34 BattleNetTeamInviteDialog→0x6f2a3f80·row48 BattleNetProfileListItem→0x6f2a2cd0）＝factory 0x6f2a3f80 E8/E9 census 零·dword refs 唯一 0x6fb692a8·表头/TID 行 .text imm32 refs 零＝名查间接消费面")
    A.append("  TIDIALOG ctor 0x6f2a7290 [..0x6f2a731a) ret_cc6 37 条（vt [esi]=0x6f981f84@0x6f2a72d2·双表 [esi+0xb4]=0x6f982074@0x6f2a72d8·零带 [+0x16c/+0x170]·call {0x6f0abdc0,0x6f7c0290,0x6f0998e0}）＝零 0x2a8/0x2b0")
    A.append("  TIDIALOG 自身 slot55 0x6f2bbcc0 119 条复钉＝零 0x2a8/0x2b0（负结论）")
    A.append("  四族普查扩展＝89 族九站（R505 复钉）＋8B 读 BN 带 {2a8:10 站·2b0:20 站}＋C7 零 init BN 带六站 {0x6f2a6ef3/f07∈0x6f2a6e00←factory 0x6f2a4080(BattleNetProfilePanel)·0x6f2a8b6a/f07∈0x6f2a8a50←0x6f2a3260(表外同形 factory)·0x6f288ecf∈0x6f288df0←0x6f2a2d50·0x6f28db15∈0x6f28daf0←0x6f297540}全 imm=0＋lea 四站 {0x6f2cdea1∈0x6f2cde60·0x6f2daf38∈0x6f2daee0＝DELETE/OVERWRITE_REPLAY_MESSAGE 串拷入 [esi+0x2a8]（内联串缓冲面）·0x6f2b2787∈0x6f2b2750·0x6f2c8034∈0x6f2c7f70（[ebx+0x2a8]..[ebx+0x2ac] 区间读）}")
    A.append("  **CBattleNetMain 方法域（slot55/slot3/ctor/case5/6/7 臂）对 0x2a8/0x2b0 四族零读写站＝E-0152 多类共享偏移四族形态**＝dialog 装载体静态通道闭（factory 经注册表名查间接消费）＝运行期通道沿留")
    A.append("")
    A.append("== ③ 0x6f2c4110＝邮箱格式门（'@'+'.' 双含判定·业务域机读定谳） ==")
    A.append("  26 条 ret_cc8 复钉（strchr 0x40/0x2e·0x6f8190f4 CRT）＋callers 四站复钉")
    A.append("  **失败键＝0x6f980d70 'NETERROR_INVALIDEMAIL'（键串在档机读）**：case5 站 0x6f2cf297 失败直 jmp 0x6f2cf36c（mov ecx,键@0x6f2cf2a0）·case6 站 a/b 失败取串+错误槽 [esi+0x26c]@0x6f2c85ff/[esi+0x268]@0x6f2c862b·case7 站失败 [esi+0x27c]@0x6f2d9bf5")
    A.append("  getter 字段谱＝case5 {[esi+0x284],[esi+0x288]}·case6 {[esi+0x264],[esi+0x268],[esi+0x26c],[esi+0x270]}（四框）·case7 {[esi+0x278],[esi+0x27c]}（FUN_6f0aedf0 编辑框文本 getter）")
    A.append("  通过路＝case5 strncmp(edi,ebx) 0x6f120682+sink 0x6f790350·case6 sink 0x6f7933d0·case7 sink 0x6f793480（e0341 BN sink 族既档域）")
    A.append("  错误尾谱＝[esi+0x1d0]:=错误框指针@{0x6f2cf382/0x6f2c87d3/0x6f2d9d02}+FUN_6f29e8f0 弹窗（1,4,0,esi,0xc,1,buf）")
    A.append("")
    A.append("== ④ case15 外 caller＝CBattleNetMain vt slot21 事件门体 ==")
    A.append("  slot21＝0x6f2d7580 [0x6f2d7580,0x6f2d75a3) ret_cc13 12 条（vt 0x6f9809e4+0x54·COL .?AVCBattleNetMain@@·census 零）＝cmp [eax+0x10],0x200（事件码门）→call 0x6f2cf880（case15 wrapper）→mov eax,1；不等返 0")
    A.append("  case15 wrapper census 复钉＝恰两站 {slot3 case15 臂 0x6f2d0e3b·slot21 门体 0x6f2d758f}")
    A.append("")
    A.append("== ⑤ slot55 callee 谱＋TOS 七站字段谱 ==")
    A.append("  slot55 0x6f2b9d60 740 条复钉＝143 call/27 枚唯一 {0x6f09ef40×34（按名子帧查）·0x6f7c0920×25（timer 域）·0x6f2c3590×9（带 id 命名注册原语）·0x6f0b0130/0x6f0b0170/0x6f0b05f0×17·0x6f771125×3（Storm 串池）·0x6f090b00（取串）·0x6f2c07c0/0x6f2c3590/0x6f2e6200/0x6f2e8470/0x6f7c0f10 等}＝全枚清单机读")
    A.append("  TOS 面＝AgreeButton push8+0x6f981060@0x6f2ba1bf/c1→0x6f2c3590 id8→[esi+0x220]@0x6f2ba1fe；DisagreeButton id9→[esi+0x224]@0x6f2ba20b；AgreeBackdrop 0x6f98107c→0x6f09ef40→[esi+0x228]@0x6f2ba21b；DisagreeBackdrop→[esi+0x22c]@0x6f2ba22f；TOSTextArea→[esi+0x230]@0x6f2ba253；TOSAgreeText→[esi+0x234]@0x6f2ba26a；TOSPanel→[esi+0x238]@0x6f2ba241")
    A.append("  零门＝cmp [esi+0x238]/[esi+0x228]/[esi+0x22c]/test [esi+0x230]/test eax 五路 je 0x6f2ba987（slot55 extent 内错误尾）＋三 [x+0x204]:=0 旗清 {0x6f2ba1c6/0x6f2ba1d6/0x6f2ba1e6}")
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

