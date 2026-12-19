# probe_menu_maplist5_ev.py -- MENU-MAPLIST5-EV（menu 台账 R507）零桥 capstone PE 直读取证探针
#   面：R506 沿留四件＝②0x6f2c6340 业务域（ID 键分发体 0x6f30fa20·arg*0x304 表序·TLS 表 0xd·census 254·
#     ID 带 {0x400900e1:4/0x400900cc:4/0x40090081:30}·e0192 注销薄壳 join）③OptionsConfirmDialog 链（COptionsMenu
#     vt 0x6f9792ac slot3→24 项跳表 case13 臂 0x6f296a48→档案应用体 0x6f298630→0x6f29e790 spawner〔PDB
#     'COptionsMenu.cpp' 锚 0x50d 行·'OptionsConfirmDialog' 名串·载荷对 0x17/0x18·e0246/e0114/e0139 join〕）
#     ④slot55 余 callee 业务谱（PDB 锚四枚 CBattleNetGlueData/CPreferencesWar3/CTextFrame/CGlueButtonWar3）
#     ⑤CBattleNetMain vt slot57＝off=0xb4 副表 COL（TD '.?AVCBattleNetMain@@'·9 槽·e0118 join）。全部钉值来自
#     本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-maplist-ev-r507/build_probe5.py 机械产出
#     零手抄）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist5_ev.py [--write] [--check]

import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist5-ev.txt"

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

# ============ E1 ② 0x6f30fa20＝ID 键分发体 ============
F20 = ("0x6f30fa20", "0x6f30fa52", "ret_cc14", 20)
seq, end, kind, notes = walk(int(F20[0],16))
ck("E1.f20_ext", hex(end)==F20[1] and kind==F20[2] and len(seq)==F20[3], "ext")
P_F = [('0x6f30fa20', '55', 'push', 'ebp'), ('0x6f30fa21', '8bec', 'mov', 'ebp, esp'), ('0x6f30fa23', '56', 'push', 'esi'), ('0x6f30fa24', '57', 'push', 'edi'), ('0x6f30fa25', '8bf9', 'mov', 'edi, ecx'), ('0x6f30fa27', '8bf2', 'mov', 'esi, edx'), ('0x6f30fa29', 'b90d000000', 'mov', 'ecx, 0xd'), ('0x6f30fa2e', 'e87df5d3ff', 'call', '0x6f04efb0'), ('0x6f30fa33', '694d0804030000', 'imul', 'ecx, dword ptr [ebp + 8], 0x304'), ('0x6f30fa3a', '56', 'push', 'esi'), ('0x6f30fa3b', '57', 'push', 'edi'), ('0x6f30fa3c', '8b4010', 'mov', 'eax, dword ptr [eax + 0x10]'), ('0x6f30fa3f', '83c108', 'add', 'ecx, 8'), ('0x6f30fa42', '8b4008', 'mov', 'eax, dword ptr [eax + 8]'), ('0x6f30fa45', '03c8', 'add', 'ecx, eax'), ('0x6f30fa47', 'e854360000', 'call', '0x6f3130a0'), ('0x6f30fa4c', '5f', 'pop', 'edi'), ('0x6f30fa4d', '5e', 'pop', 'esi'), ('0x6f30fa4e', '5d', 'pop', 'ebp'), ('0x6f30fa4f', 'c20400', 'ret', '4')]
ck("E1.f20_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_F], "diff")
ck("E1.f20_calls", [(a,ops) for (a,hx,mn,ops) in seq if mn=="call"] == [('0x6f30fa2e', '0x6f04efb0'), ('0x6f30fa47', '0x6f3130a0')], "calls")
ck("E1.f20_shape", raw(0x6F30FA29,5).hex()=="b90d000000" and raw(0x6F30FA33,7).hex()=="694d0804030000", "mov ecx,0xd + imul 0x304")
_fc = census(0x6F30FA20)
ck("E1.f20_census", len(_fc) == 254 and [(1865480723, 'E9'), (1865480851, 'E9')][0] in _fc and [(1865480723, 'E9'), (1865480851, 'E9')][1] in _fc, "254+E9pair")
ck("E1.f20_refs", find_dword_refs(0x6F30FA20) == [], "no table aliasing")
import struct as _s2
_tb2 = DATA[TEXT[3]:TEXT[3]+min(TEXT[2], len(DATA)-TEXT[3])]
def _ims(v):
    _p = _s2.pack(chr(60)+chr(73), v); _h = []; _i = 0
    while True:
        _i = _tb2.find(_p, _i)
        if _i < 0: break
        _h.append(TEXT_VA+_i); _i += 1
    return _h
ck("E1.e1_sites", [hex(x) for x in _ims(0x400900E1)] == ['0x6f2c1ec2', '0x6f2c6343', '0x6f2dd0b8', '0x6f2f6413'], str([hex(x) for x in _ims(0x400900E1)]))
ck("E1.cc_sites", [hex(x) for x in _ims(0x400900CC)] == ['0x6f2c89b6', '0x6f2c8ea7', '0x6f2e3f46', '0x6f2f3863'], str([hex(x) for x in _ims(0x400900CC)]))
ck("E1.h81", len(_ims(0x40090081)) == 30 and [hex(x) for x in _ims(0x40090081)][:8] == ['0x6f284709', '0x6f284818', '0x6f2848aa', '0x6f2855a2', '0x6f2855f2', '0x6f285621', '0x6f2857dd', '0x6f2cdcc4'], "30")
ck("E1.imm_verify", struct.unpack_from("<I",_tb2,0x6f2c6343-TEXT_VA)[0]==0x400900E1 and
   struct.unpack_from("<I",_tb2,0x6f2c8ea7-TEXT_VA)[0]==0x400900CC, "imm fields")
SH = ("0x6f2c6340", "0x6f2c634f", "ret_cc1", 5)
seq, end, kind, notes = walk(int(SH[0],16))
ck("E1.sh_ext", hex(end)==SH[1] and kind==SH[2] and len(seq)==SH[3], "R506 repin")
P_SH = [('0x6f2c6340', '8bd1', 'mov', 'edx, ecx'), ('0x6f2c6342', 'b9e1000940', 'mov', 'ecx, 0x400900e1'), ('0x6f2c6347', '6a00', 'push', '0'), ('0x6f2c6349', 'e8d2960400', 'call', '0x6f30fa20'), ('0x6f2c634e', 'c3', 'ret', '')]
ck("E1.sh_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_SH], "diff")
ck("E1.sh_census", census(0x6F2C6340) == [(1865248963, 'E8'), (1865212240, 'E9'), (1865212384, 'E9')], str(census(0x6F2C6340)))

# ============ E2 ③ OptionsConfirmDialog 链 ============
ck("E2.disp_ref", find_dword_refs(0x6F296850) == [(1872204472, '.rdata')], str(find_dword_refs(0x6F296850)))
ck("E2.disp_slot", vt_slot_info(0x6F9792B8) == (1872204460, 3) and col_name(0x6F9792AC)=='.?AVCOptionsMenu@@', str(vt_slot_info(0x6F9792B8)))
DSP = ("0x6f296850", "0x6f296ad4", "hit_cc", 213)
seq, end, kind, notes = walk(int(DSP[0],16))
ck("E2.disp_ext", hex(end)==DSP[1] and kind==DSP[2] and len(seq)==DSP[3], "jumptable cut")
_bd = {int(a,16): (a,hx,mn,ops) for (a,hx,mn,ops) in seq}
ck("E2.disp_head", [_bd[0x6F29685C], _bd[0x6F296861]] == [('0x6f29685c', '83f818', 'cmp', 'eax, 0x18'), ('0x6f296861', 'ff2485706a296f', 'jmp', 'dword ptr [eax*4 + 0x6f296a70]')], "cmp 0x18 + jmp table")
JT = ['0x6f29699a', '0x6f2969b6', '0x6f2969d2', '0x6f2969ee', '0x6f2969f8', '0x6f29687f', '0x6f296a02', '0x6f296a0c', '0x6f296a16', '0x6f296a20', '0x6f296a2a', '0x6f296a34', '0x6f296a3e', '0x6f296a48', '0x6f296a52', '0x6f296868', '0x6f296889', '0x6f2968ab', '0x6f29689a', '0x6f29695d', '0x6f296889', '0x6f296912', '0x6f29697c', '0x6f296a5c']
_jt = [u32(0x6F296A70 + 4*k) for k in range(24)]
ck("E2.jt", [hex(x) for x in _jt] == JT and _jt[13] == 0x6F296A48, str([hex(x) for x in _jt]))
ck("E2.arm13", raw(0x6F296A48,10).hex() == "e8e31b00005e5dc20400", raw(0x6F296A48,10).hex())
ck("E2.disp_census", census(0x6F296850) == [], "vt-only")
A63 = ("0x6f298630", "0x6f29869c", "ret_cc4", 34)
seq, end, kind, notes = walk(int(A63[0],16))
ck("E2.a63_ext", hex(end)==A63[1] and kind==A63[2] and len(seq)==A63[3], "ext")
P_A = [('0x6f298630', '56', 'push', 'esi'), ('0x6f298631', '8bf1', 'mov', 'esi, ecx'), ('0x6f298633', 'e848abe4ff', 'call', '0x6f0e3180'), ('0x6f298638', '83f8ff', 'cmp', 'eax, -1'), ('0x6f29863b', '7458', 'je', '0x6f298695'), ('0x6f29863d', '8b8658020000', 'mov', 'eax, dword ptr [esi + 0x258]'), ('0x6f298643', '57', 'push', 'edi'), ('0x6f298644', '8b88f0010000', 'mov', 'ecx, dword ptr [eax + 0x1f0]'), ('0x6f29864a', '8b8664020000', 'mov', 'eax, dword ptr [esi + 0x264]'), ('0x6f298650', '8b3c88', 'mov', 'edi, dword ptr [eax + ecx*4]'), ('0x6f298653', 'e878f4d8ff', 'call', '0x6f027ad0'), ('0x6f298658', '85ff', 'test', 'edi, edi'), ('0x6f29865a', '7838', 'js', '0x6f298694'), ('0x6f29865c', '3b7804', 'cmp', 'edi, dword ptr [eax + 4]'), ('0x6f29865f', '7333', 'jae', '0x6f298694'), ('0x6f298661', '8b4008', 'mov', 'eax, dword ptr [eax + 8]'), ('0x6f298664', '8d0cfd00000000', 'lea', 'ecx, [edi*8]'), ('0x6f29866b', '2bcf', 'sub', 'ecx, edi'), ('0x6f29866d', '8b4c8818', 'mov', 'ecx, dword ptr [eax + ecx*4 + 0x18]'), ('0x6f298671', 'e81aace4ff', 'call', '0x6f0e3290'), ('0x6f298676', '8bce', 'mov', 'ecx, esi'), ('0x6f298678', '85c0', 'test', 'eax, eax'), ('0x6f29867a', '7513', 'jne', '0x6f29868f'), ('0x6f29867c', 'ffb6ec010000', 'push', 'dword ptr [esi + 0x1ec]'), ('0x6f298682', 'e849370000', 'call', '0x6f29bdd0'), ('0x6f298687', '5f', 'pop', 'edi'), ('0x6f298688', 'b801000000', 'mov', 'eax, 1'), ('0x6f29868d', '5e', 'pop', 'esi'), ('0x6f29868e', 'c3', 'ret', ''), ('0x6f29868f', 'e8fc600000', 'call', '0x6f29e790'), ('0x6f298694', '5f', 'pop', 'edi'), ('0x6f298695', 'b801000000', 'mov', 'eax, 1'), ('0x6f29869a', '5e', 'pop', 'esi'), ('0x6f29869b', 'c3', 'ret', '')]
ck("E2.a63_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_A], "diff")
ck("E2.a63_census", census(0x6F298630) == [(1864985160, 'E8')], "single arm entry")
ck("E2.a63_refs", find_dword_refs(0x6F298630) == [], "no alias")
E79 = ("0x6f29e790", "0x6f29e8e9", "ret_cc7", 96)
seq, end, kind, notes = walk(int(E79[0],16))
ck("E2.e79_ext", hex(end)==E79[1] and kind==E79[2] and len(seq)==E79[3], "ext")
P_E = [('0x6f29e790', '55', 'push', 'ebp'), ('0x6f29e791', '8bec', 'mov', 'ebp, esp'), ('0x6f29e793', '6aff', 'push', '-1'), ('0x6f29e795', '6821008d6f', 'push', '0x6f8d0021'), ('0x6f29e79a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f29e7a0', '50', 'push', 'eax'), ('0x6f29e7a1', '83ec08', 'sub', 'esp, 8'), ('0x6f29e7a4', '56', 'push', 'esi'), ('0x6f29e7a5', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f29e7aa', '33c5', 'xor', 'eax, ebp'), ('0x6f29e7ac', '50', 'push', 'eax'), ('0x6f29e7ad', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f29e7b0', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f29e7b6', '8bf1', 'mov', 'esi, ecx'), ('0x6f29e7b8', '83bea802000000', 'cmp', 'dword ptr [esi + 0x2a8], 0'), ('0x6f29e7bf', '0f858d000000', 'jne', '0x6f29e852'), ('0x6f29e7c5', '6a00', 'push', '0'), ('0x6f29e7c7', '680d050000', 'push', '0x50d'), ('0x6f29e7cc', '682894976f', 'push', '0x6f979428'), ('0x6f29e7d1', '68a4020000', 'push', '0x2a4'), ('0x6f29e7d6', 'e84d1ee8ff', 'call', '0x6f120628'), ('0x6f29e7db', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'), ('0x6f29e7de', '8945ec', 'mov', 'dword ptr [ebp - 0x14], eax'), ('0x6f29e7e1', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f29e7e8', '85c0', 'test', 'eax, eax'), ('0x6f29e7ea', '7410', 'je', '0x6f29e7fc'), ('0x6f29e7ec', '6a00', 'push', '0'), ('0x6f29e7ee', '6a00', 'push', '0'), ('0x6f29e7f0', '56', 'push', 'esi'), ('0x6f29e7f1', '8bc8', 'mov', 'ecx, eax'), ('0x6f29e7f3', 'e8a87ee0ff', 'call', '0x6f0a66a0'), ('0x6f29e7f8', '8bc8', 'mov', 'ecx, eax'), ('0x6f29e7fa', 'eb02', 'jmp', '0x6f29e7fe'), ('0x6f29e7fc', '33c9', 'xor', 'ecx, ecx'), ('0x6f29e7fe', '8d86b4000000', 'lea', 'eax, [esi + 0xb4]'), ('0x6f29e804', '898ea8020000', 'mov', 'dword ptr [esi + 0x2a8], ecx'), ('0x6f29e80a', '6a01', 'push', '1'), ('0x6f29e80c', '50', 'push', 'eax'), ('0x6f29e80d', '81c1b4000000', 'add', 'ecx, 0xb4'), ('0x6f29e813', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f29e81a', 'e831efe1ff', 'call', '0x6f0bd750'), ('0x6f29e81f', '8b8ea8020000', 'mov', 'ecx, dword ptr [esi + 0x2a8]'), ('0x6f29e825', '6a02', 'push', '2'), ('0x6f29e827', 'e84486e0ff', 'call', '0x6f0a6e70'), ('0x6f29e82c', '51', 'push', 'ecx'), ('0x6f29e82d', '8bc4', 'mov', 'eax, esp'), ('0x6f29e82f', 'c700000000aa', 'mov', 'dword ptr [eax], 0xaa000000'), ('0x6f29e835', '8b8ea8020000', 'mov', 'ecx, dword ptr [esi + 0x2a8]'), ('0x6f29e83b', 'e80086e0ff', 'call', '0x6f0a6e40'), ('0x6f29e840', '8b8ea8020000', 'mov', 'ecx, dword ptr [esi + 0x2a8]'), ('0x6f29e846', '8b410c', 'mov', 'eax, dword ptr [ecx + 0xc]'), ('0x6f29e849', '83e0fd', 'and', 'eax, 0xfffffffd'), ('0x6f29e84c', '0b4110', 'or', 'eax, dword ptr [ecx + 0x10]'), ('0x6f29e84f', '89410c', 'mov', 'dword ptr [ecx + 0xc], eax'), ('0x6f29e852', '83bea402000000', 'cmp', 'dword ptr [esi + 0x2a4], 0'), ('0x6f29e859', '7562', 'jne', '0x6f29e8bd'), ('0x6f29e85b', '6a00', 'push', '0'), ('0x6f29e85d', '6a00', 'push', '0'), ('0x6f29e85f', '6a00', 'push', '0'), ('0x6f29e861', '8bd6', 'mov', 'edx, esi'), ('0x6f29e863', 'b97c94976f', 'mov', 'ecx, 0x6f97947c'), ('0x6f29e868', 'e85321dfff', 'call', '0x6f0909c0'), ('0x6f29e86d', '6a01', 'push', '1'), ('0x6f29e86f', '83ec08', 'sub', 'esp, 8'), ('0x6f29e872', '8986a4020000', 'mov', 'dword ptr [esi + 0x2a4], eax'), ('0x6f29e878', '8d8eb4000000', 'lea', 'ecx, [esi + 0xb4]'), ('0x6f29e87e', 'c744240400000000', 'mov', 'dword ptr [esp + 4], 0'), ('0x6f29e886', 'c7042400000000', 'mov', 'dword ptr [esp], 0'), ('0x6f29e88d', '6a04', 'push', '4'), ('0x6f29e88f', '51', 'push', 'ecx'), ('0x6f29e890', '6a04', 'push', '4'), ('0x6f29e892', '8d88b4000000', 'lea', 'ecx, [eax + 0xb4]'), ('0x6f29e898', 'e803f0e1ff', 'call', '0x6f0bd8a0'), ('0x6f29e89d', '8b8ea4020000', 'mov', 'ecx, dword ptr [esi + 0x2a4]'), ('0x6f29e8a3', '6a01', 'push', '1'), ('0x6f29e8a5', '56', 'push', 'esi'), ('0x6f29e8a6', '6a17', 'push', '0x17'), ('0x6f29e8a8', 'e8e3d7e0ff', 'call', '0x6f0ac090'), ('0x6f29e8ad', '8b8ea4020000', 'mov', 'ecx, dword ptr [esi + 0x2a4]'), ('0x6f29e8b3', '6a01', 'push', '1'), ('0x6f29e8b5', '56', 'push', 'esi'), ('0x6f29e8b6', '6a18', 'push', '0x18'), ('0x6f29e8b8', 'e813d8e0ff', 'call', '0x6f0ac0d0'), ('0x6f29e8bd', '8b8ea8020000', 'mov', 'ecx, dword ptr [esi + 0x2a8]'), ('0x6f29e8c3', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f29e8c5', 'ff90d4000000', 'call', 'dword ptr [eax + 0xd4]'), ('0x6f29e8cb', '8b8ea4020000', 'mov', 'ecx, dword ptr [esi + 0x2a4]'), ('0x6f29e8d1', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f29e8d3', 'ff90d4000000', 'call', 'dword ptr [eax + 0xd4]'), ('0x6f29e8d9', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f29e8dc', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f29e8e3', '59', 'pop', 'ecx'), ('0x6f29e8e4', '5e', 'pop', 'esi'), ('0x6f29e8e5', '8be5', 'mov', 'esp, ebp'), ('0x6f29e8e7', '5d', 'pop', 'ebp'), ('0x6f29e8e8', 'c3', 'ret', '')]
ck("E2.e79_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_E], "diff")
ck("E2.e79_census", census(0x6F29E790) == [(1864992399, 'E8')], "single caller")
_pdb = read_cstr(0x6F979428)
ck("E2.e79_pdb", _pdb is not None and "COptionsMenu.cpp" in _pdb, repr(_pdb))
ck("E2.e79_line_alloc", raw(0x6F29E7C7,5).hex()=="680d050000" and raw(0x6F29E7D1,5).hex()=="68a4020000", "line 0x50d + alloc 0x2a4")
ck("E2.e79_name", read_cstr(0x6F97947C) == 'OptionsConfirmDialog', repr(read_cstr(0x6F97947C)))
_be = {int(a,16): (a,hx,mn,ops) for (a,hx,mn,ops) in seq}
ck("E2.e79_stores", [_be[0x6F29E804], _be[0x6F29E872]] == [('0x6f29e804', '898ea8020000', 'mov', 'dword ptr [esi + 0x2a8], ecx'), ('0x6f29e872', '8986a4020000', 'mov', 'dword ptr [esi + 0x2a4], eax')], "[esi+0x2a8]/[esi+0x2a4]")
ck("E2.e79_pay17", [_be[0x6F29E8A5], _be[0x6F29E8A6], _be[0x6F29E8A8]] == [('0x6f29e8a5', '56', 'push', 'esi'), ('0x6f29e8a6', '6a17', 'push', '0x17'), ('0x6f29e8a8', 'e8e3d7e0ff', 'call', '0x6f0ac090')], "payload 0x17")
ck("E2.e79_pay18", [_be[0x6F29E8B5], _be[0x6F29E8B6], _be[0x6F29E8B8]] == [('0x6f29e8b5', '56', 'push', 'esi'), ('0x6f29e8b6', '6a18', 'push', '0x18'), ('0x6f29e8b8', 'e813d8e0ff', 'call', '0x6f0ac0d0')], "payload 0x18")
ck("E2.e79_tail", [_be[0x6F29E8BD], _be[0x6F29E8C5], _be[0x6F29E8CB], _be[0x6F29E8D3]] == [('0x6f29e8bd', '8b8ea8020000', 'mov', 'ecx, dword ptr [esi + 0x2a8]'), ('0x6f29e8c5', 'ff90d4000000', 'call', 'dword ptr [eax + 0xd4]'), ('0x6f29e8cb', '8b8ea4020000', 'mov', 'ecx, dword ptr [esi + 0x2a4]'), ('0x6f29e8d3', 'ff90d4000000', 'call', 'dword ptr [eax + 0xd4]')], "vt+0xd4 x2 show")

# ============ E3 ④ slot55 余 callee 业务谱 ============
ROWS = [('0x6f2e6200', '0x6f2e6238', 'ret_cc8', 13, ['0x6f09d040'], ''), ('0x6f2c07c0', '0x6f2c091a', 'ret_cc6', 96, ['0x6f120628', '0x6f2a6810', '0x6f2a6a50', '0x6f30eda0'], 'CBattleNetGlueData.cpp'), ('0x6f023e00', '0x6f023e34', 'ret_cc12', 17, ['0x6f022950', '0x6f120628'], 'CPreferencesWar3.cpp'), ('0x6f0aa130', '0x6f0aa20e', 'ret_cc2', 62, ['0x6f0a9440', '0x6f0a9490', '0x6f0a94b0', '0x6f0bd630', '0x6f120634', '0x6f120688', '0x6f1206e2'], 'CTextFrame.cpp'), ('0x6f29d730', '0x6f29d769', 'ret_cc7', 20, ['0x6f1205ce', '0x6f120688'], 'CGlueButtonWar3.cpp'), ('0x6f2a2540', '0x6f2a26a4', 'ret_cc12', 122, ['0x6f050150', '0x6f050190', '0x6f120634', '0x6f12063a', '0x6f1206e2', '0x6f17fa90', '0x6f2a2300', '0x6f771125', '0x6f771a66'], '...'), ('0x6f0bf020', '0x6f0bf051', 'ret_cc15', 19, ['0x6f056e00'], ''), ('0x6f0b6500', '0x6f0b651a', 'ret_cc6', 11, ['0x6f0b5a40', '0x6f0b5b10'], ''), ('0x6f023e60', '0x6f023ece', 'hit_cc', 46, ['0x6f025930', '0x6f120634'], ''), ('0x6f0999b0', '0x6f0999ce', 'jmp_tail_cc2', 11, [], ''), ('0x6f0999d0', '0x6f099a35', 'ret_cc11', 39, ['0x6f0999d0', '0x6f175f10', '0x6f17fb40', '0x6f78a2d0'], ''), ('0x6f0ab340', '0x6f0ab370', 'jmp_tail_seamless', 16, [], ''), ('0x6f7712b0', '0x6f7712db', 'hit_cc', 19, [], ''), ('0x6f7716ba', '0x6f771a78', 'hit_cc', 314, ['0x6f77121f', '0x6f771713', '0x6f77192d', '0x6f771a55', '0x6f7723b0', '0x6f7723f5', '0x6f772416', '0x6f77241c', '0x6f772480', '0x6f772578', '0x6f772614', '0x6f77263c', '0x6f77267c', '0x6f772682'], ''), ('0x6f7c0f10', '0x6f7c0f7c', 'ret_cc4', 37, ['0x6f0be360'], ''), ('0x6f2c3590', '0x6f2c35b8', 'ret_cc8', 19, ['0x6f09ef40', '0x6f0bf020'], '')]
for (fn, end_, kind_, n_, calls_, anchor_) in ROWS:
    seq, end, kind, notes = walk(int(fn,16))
    ck("E3.ext_"+fn, hex(end)==end_ and kind==kind_ and len(seq)==n_, hex(end)+" "+kind+" "+str(len(seq)))
    _cl = sorted(set(ops for (a,hx,mn,ops) in seq if mn=="call" and ops.startswith("0x")))
    ck("E3.calls_"+fn, _cl == calls_, str(_cl))
    if anchor_:
        _strs = [read_cstr(int(ops,16)) for (a,hx,mn,ops) in seq if mn=="push" and ops.startswith("0x6f9")]
        ck("E3.anchor_"+fn, any(s and anchor_ in s for s in _strs), str([s for s in _strs if s])[:120])
seq, end, kind, notes = walk(0x6F2E8470)
ck("E3.e8470_end", end == 0x6f2e8834, hex(end))
_cl = [ops for (a,hx,mn,ops) in seq if mn=="call" and ops.startswith("0x")]
ck("E3.e8470_calls", all(w in _cl for w in ["0x6f09d2b0","0x6f09ca50","0x6f0b64b0","0x6f0aa130","0x6f09cca0"]), "e0325 join")

# ============ E4 ⑤ slot57＝off=0xb4 副表 COL ============
ck("E4.slot57", u32(0x6F980AC8) == 0x6FA80FE8, hex(u32(0x6F980AC8)))
ck("E4.col", u32(0x6FA80FE8) == 0 and u32(0x6FA80FE8+12) == 0x6fb8a3d8 and
   read_cstr(0x6fb8a3d8+8) == '.?AVCBattleNetMain@@' and col_name(0x6F980ACC) == '.?AVCBattleNetMain@@', "COL/TD")
SEC9 = ['0x6f0a1f00', '0x6f0bd240', '0x6f2acf14', '0x6f0a2730', '0x6f0bce10', '0x6f0a26b0', '0x6f0bce40', '0x6f0bcdf0', '0x6f0a1b70']
_s9 = [u32(0x6F980ACC + 4*k) for k in range(9)]
ck("E4.sec9", [hex(x) for x in _s9] == SEC9, str([hex(x) for x in _s9]))
ck("E4.sec9_tail", u32(0x6F980ACC + 36) == 0x625c3a64, hex(u32(0x6F980ACC + 36)))
ck("E4.ctor_imms", (u32(0x6F2A6D04), u32(0x6F2A6D0E)) == (0x6F9809E4, 0x6F980ACC), "ctor imm fields")

# ============ E5 母本 provenance join（HEAD blob） ============
def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None
ck("E5.r506_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist4_ev.py") or b"").hexdigest()
   == "38363026c019bcd21a9057ef430e359e8bdb928bc09206dda784ea6a1fa64c8d", "sha256")
ck("E5.r506_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist4-ev.txt") or b"").hexdigest()
   == "124f5b5c7cd862d42e4d38af027f2de0eaf524f015eb0392406db79a872db3b7", "sha256")
ck("E5.e0273", _blob("docs/evidence/e0273.md") and "增补·MENU-MAPLIST4-EV".encode("utf-8") in _blob("docs/evidence/e0273.md"), "token")
ck("E5.ledger", _blob(".zcode/plans/menu-parity-ledger.md") and "## R506".encode("utf-8") in _blob(".zcode/plans/menu-parity-ledger.md"), "R506 in ledger")
ck("E5.e0118", _blob("evidence/summaries/e0118-bnet-family.txt") and "COL 0x6fa80fe8".encode("utf-8") in _blob("evidence/summaries/e0118-bnet-family.txt"), "COL join")
ck("E5.e0114", _blob("evidence/summaries/e0114-screen-event-semantics.txt") and "0x6f298630".encode("utf-8") in _blob("evidence/summaries/e0114-screen-event-semantics.txt"), "case join")
ck("E5.e0139", _blob("evidence/summaries/e0139-chain-sweep.txt") and "0x6f0e3290".encode("utf-8") in _blob("evidence/summaries/e0139-chain-sweep.txt"), "reswitch join")
ck("E5.e0192", _blob("docs/evidence/e0192.md") and "0x6f30fa20".encode("utf-8") in _blob("docs/evidence/e0192.md"), "row9 join")
ck("E5.e0340", _blob("docs/evidence/e0340.md") and "0x400900cc".encode("utf-8") in _blob("docs/evidence/e0340.md"), "magic join")
ck("E5.e0325", _blob("docs/evidence/e0325.md") and "0x6f2e8470".encode("utf-8") in _blob("docs/evidence/e0325.md"), "callee join")
ck("E5.e0246", _blob("docs/evidence/e0246.md") and "OptionsConfirmDialog".encode("utf-8") in _blob("docs/evidence/e0246.md"), "spawner join")
ck("E5.e0213", _blob("evidence/summaries/e0213-state.txt") and ("FUN_6f2e6200".encode("utf-8") in _blob("evidence/summaries/e0213-state.txt") or "0x6f2e6200".encode("utf-8") in _blob("evidence/summaries/e0213-state.txt")), "join")

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST5-EV 摘要（menu 台账 R507·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R506 沿留四件（②0x6f2c6340/0x6f30fa20 ID 分发域 ③OptionsConfirmDialog 链 ④slot55 余 callee 业务谱 ⑤slot57＝副表 COL）")
    A.append("")
    A.append("== ② 0x6f2c6340/0x6f30fa20＝ID 键分发域 ==")
    A.append("  0x6f30fa20 [0x6f30fa20,0x6f30fa52) ret_cc14 20 条全钉＝mov ecx,0xd→call 0x6f04efb0（TLS 族）＋imul ecx,[ebp+8],0x304→[[eax+0x10]+8] 表基＋8→call 0x6f3130a0（edi=arg1·esi=edx）＝**arg 整型 ID×0x304 表序（非浮点·0x4009xxxx＝ID 常量带）**")
    A.append("  census 254 站（E8×252＋E9×2 {0x6f30fa13/0x6f30fa93}）＝dwordrefs 零＝纯直调面；e0192 表 row9 既档 join「FUN_6f04efb0+FUN_6f3130a0（注销薄壳）」；e0340 前置站 0x400900cc@0x6f2c8ea7∈FUN_6f2c8e90 状态文案分派表体机读对合")
    A.append("  ID 带普查＝{0x400900e1:4 站 [0x6f2c1ec2/0x6f2c6343/0x6f2dd0b8/0x6f2f6413]·0x400900cc:4 站·0x40090081:30 站}＝R506 slot57/58 同靶 0x6f2c6340（5 条复钉 census 三站）＝**ID 0x400900e1 的 0x6f30fa20 直发薄壳**（业务名沿留·ID 语义运行期）")
    A.append("")
    A.append("== ③ OptionsConfirmDialog 链＝COptionsMenu::slot3 case13 档案应用确认框 ==")
    A.append("  派发体 0x6f296850＝**COptionsMenu vt 0x6f9792ac slot3**（安装 .rdata 0x6f9792b8·COL '.?AVCOptionsMenu@@' 机读·census 零·extent hit_cc 213 条＝跳表数据区截断已知形态）＝cmp eax,0x18＋jmp [eax*4+0x6f296a70]＝**24 项跳表全钉**")
    A.append("  case13 臂 0x6f296a48（call 0x6f298630+c20400）→**档案应用体 0x6f298630** [..0x6f29869c) ret_cc4 34 条全钉（档案表 [esi+0x258]→[+0x1f0]→[esi+0x264] 索引→0x6f027ad0→**0x6f0e3290 模式重切换（e0139 既档）**≠0→0x6f29e790·==0→0x6f29bdd0([esi+0x1ec]) 应用臂＝e0114 case0x0d 逐支对合）")
    A.append("  **0x6f29e790＝OptionsConfirmDialog spawner** [0x6f29e790,0x6f29e8e9) ret_cc7 96 条全钉（census 唯一站 0x6f29868f）＝[esi+0x2a8] 零门→**FUN_6f120628 alloc 0x2a4（PDB 'COptionsMenu.cpp' 锚 0x6f979428·行 0x50d）**→[esi+0x2a8]=结果＋SetAllPoints 0x6f0bd750＋0x6f0a6e70/40（色 0xaa000000）→[esi+0x2a4] 零门→**FUN_6f0909c0 工厂 spawn 'OptionsConfirmDialog'@0x6f97947c**（edx=esi owner）→[esi+0x2a4]=框＋0x6f0bd8a0 槽位化装配（+0xb4·4,4）→**载荷对 0x17/0x18** {call 0x6f0ac090@0x6f29e8a8·call 0x6f0ac0d0@0x6f29e8b8＝e0246 既档 join 机读对合}→尾 vt+0xd4×2 双 show")
    A.append("")
    A.append("== ④ slot55 余 callee 业务谱（PDB 锚机读·零发明） ==")
    for r in ROWS:
        A.append("  " + r[0] + " [" + r[0] + "," + r[1] + ") " + r[2] + " n=" + str(r[3]) + " calls=" + ",".join(r[4]) + ("  anchor=" + r[5] if r[5] else ""))
    A.append("  0x6f2e8470 e0325 extent 复钉（[..0x6f2e8834)）＝SetParent×4＋焦点移交×2＋0x6f0aa130 既档 join callee 全验")
    A.append("")
    A.append("== ⑤ slot57＝off=0xb4 副表 COL（e0118 既档全对合） ==")
    A.append("  u32(0x6f980AC8)=0x6fa80fe8＝COL（sig 0·TD 0x6fb8a3d8→'.?AVCBattleNetMain@@'）＝**vt 0x6f9809e4 布局＝主表 57 槽（slot0..56）＋COL dword@+0xE4＋off=0xb4 副表 9 槽 @0x6f980acc**（=[esi+0xb4] 值·slot0=0x6f0a1f00 R506 已钉 20 条体·表尾哨兵 0x625c3a64）＝ctor imm 场 {0x6f2a6d04→主表·0x6f2a6d0e→副表}＝e0118『COL 0x6fa80fe8 off=0xb4 vt 0x6f980acc（9 槽）text_refs』既档逐项对合")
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
