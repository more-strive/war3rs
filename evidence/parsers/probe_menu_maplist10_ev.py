# probe_menu_maplist10_ev.py -- MENU-MAPLIST8-EV（menu 台账 R512·证据节名 MENU-MAPLIST10-EV）零桥 capstone PE 直读取证探针
#   面：R511 沿留①②＝①FUN_6f397660 329 条 SEQ 全展开（CReplayPanel::slot9＝帧建主体·八段拆分全钉·R511 CControl slot9 错接勘正）
#     ②0x6f3bae40 业务名（回放速度倍率标签刷新体·e0246 批 ab S12 既档 41 条零漂移 join＋语义精化）。全部钉值来自本机 capstone 对
#     Game.dll 真字节的机械读数（生成器 .local/menu-maplist8-ev-r512/build_probe10.py 机械产出零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist10_ev.py [--write] [--check]

import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist10-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（R511 探针 harness 复用·SUMMARY_PATH 换新） ============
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


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])


def contiguity(seq, start):
    va = start
    for (a, hx, mn, ops) in seq:
        if int(a, 16) != va:
            return False, va - start
        va += len(hx) // 2
    return True, va - start


def sec_of(va):
    for (_n, sva, vsize, r0, rsize) in SECS:
        if sva <= va < sva + vsize:
            return _n
    return None


def is_text_ptr(v):
    return v is not None and 0x6F001000 <= v < 0x6F94E000 and sec_of(v) == ".text"


def vt_slots(vt):
    out = []
    a = vt
    while True:
        v = u32(a)
        if not is_text_ptr(v):
            break
        out.append(v)
        a += 4
        if len(out) > 400:
            break
    return out


def rtti_bases(vt):
    col = u32(vt - 4)
    if col is None or u32(col) != 0:
        return None, None
    td = u32(col + 12)
    name = read_cstr(td + 8, 80)
    chd = u32(col + 16)
    nb = u32(chd + 8)
    arr = u32(chd + 12)
    bases = []
    for i in range(nb):
        bcd = u32(arr + 4 * i)
        bases.append((read_cstr(u32(bcd) + 8, 80), struct.unpack("<i", struct.pack("<I", u32(bcd + 8)))[0]))
    return name, bases


def iat_name(iat_va):
    imp_rva = struct.unpack_from("<I", DATA, _e + 24 + 96 + 8)[0]
    o = va2off(_base + imp_rva)
    while o is not None:
        oft, _ts, _fc, name, ft = struct.unpack_from("<IIIII", DATA, o)
        if oft == 0 and ft == 0:
            break
        t = va2off(_base + (oft or ft))
        k = 0
        while True:
            v = struct.unpack_from("<I", DATA, t + 4 * k)[0]
            if v == 0:
                break
            if _base + ft + 4 * k == iat_va:
                dll = read_cstr(_base + name, 64)
                return "%s!%s" % (dll, ("#%d" % (v & 0xFFFF)) if v & 0x80000000 else read_cstr(_base + v + 2, 128))
            k += 1
        o += 20
    return None


def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None


# ============ E1 ① FUN_6f397660 体界与线性解码自洽 ============
A = 0x6F397660
seqA, endA, kindA, _ = walk(A)
_dA = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seqA}
ck("E1.ext", endA == 0x6F397B5E and kindA == "ret_cc2" and len(seqA) == 329 and endA - A == 1278, "ext 1278B/329 ret_cc2")
ck("E1.head", raw(A, 3).hex() == "558bec", "55 8b ec")
_okc, _cov = contiguity(seqA, A)
ck("E1.contig", _okc and _cov == 1278, "线性解码首尾相接零空洞零重叠")
_rets = [(a, ops) for (a, hx, mn, ops) in seqA if mn.startswith("ret")]
ck("E1.ret1", _rets == [('0x6f397b5b', '8')], "单 ret（尾 ret 8）")
_bounds = set(_dA)
_ends = {int(a, 16) + len(hx) // 2 for (a, hx, mn, ops) in seqA}
_jcc = [(a, mn, ops) for (a, hx, mn, ops) in seqA if mn in JCC and ops.startswith("0x")]
_bad = [r for r in _jcc if int(r[2], 16) not in _bounds or int(r[2], 16) not in _ends]
_ext = [r for r in _jcc if not (A <= int(r[2], 16) < endA)]
ck("E1.jcc", len(_jcc) == 14 and not _bad and not _ext, "14 体内条件/无条件跳转站·靶全落指令边界·零外靶")
_tg = sorted({int(r[2], 16) for r in _jcc})
ck("E1.targets", [hex(t) for t in _tg] == ['0x6f397731', '0x6f397733', '0x6f3977fb', '0x6f3977fd', '0x6f3978bf', '0x6f3978c1', '0x6f397986', '0x6f397988', '0x6f397ad1', '0x6f397ad6', '0x6f397b05', '0x6f397b3b', '0x6f397b40'], "分支靶地址表")
ck("E1.pad", raw(endA, 12).hex() == "cccc558bec6aff68e6028e6f", "尾垫 cc2 后即次体序言 55 8b ec 6a ff 68")
ck("E1.sha", hashlib.sha256(raw(A, 1278)).hexdigest() == "da1252e608cb1f0417fe3b1c59aeb3432436752efffbfb755d936fdedf33db04", "体字节 sha256")
_stack_reads = [ops for (a, hx, mn, ops) in seqA if "[ebp + 8]" in ops or "[ebp + 0xc]" in ops]
ck("E1.args_unused", _stack_reads == [], "ret 8 两栈参体内零读")
_icall = [(a, ops) for (a, hx, mn, ops) in seqA if mn == "call" and not ops.startswith("0x")]
ck("E1.icall1", _icall == [('0x6f3976fa', 'dword ptr [eax + 0x6c]')], "唯一间接调用（vt+0x6c）")
_censusA = census(A)
_dwA = find_dword_refs(A)
ck("E1.channel", _censusA == [] and [(hex(a), n) for a, n in _dwA] == [('0x6f993b58', '.rdata')], "census E8/E9 双零＋dword 恰 1（纯 vt 槽位）")

# ============ E2 ① SEQ 全展开＝八段拆分全钉（段边界取 call 站相界） ============
SEGS = [[('0x6f397660', '55', 'push', 'ebp'), ('0x6f397661', '8bec', 'mov', 'ebp, esp'), ('0x6f397663', '6aff', 'push', '-1'), ('0x6f397665', '684c028e6f', 'push', '0x6f8e024c'), ('0x6f39766a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f397670', '50', 'push', 'eax'), ('0x6f397671', '81ec0c010000', 'sub', 'esp, 0x10c'), ('0x6f397677', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f39767c', '33c5', 'xor', 'eax, ebp'), ('0x6f39767e', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'), ('0x6f397681', '53', 'push', 'ebx'), ('0x6f397682', '56', 'push', 'esi'), ('0x6f397683', '57', 'push', 'edi'), ('0x6f397684', '50', 'push', 'eax'), ('0x6f397685', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f397688', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f39768e', '8bf1', 'mov', 'esi, ecx')], [('0x6f397690', '33d2', 'xor', 'edx, edx'), ('0x6f397692', 'b9bc3b996f', 'mov', 'ecx, 0x6f993bbc'), ('0x6f397697', 'e83419d3ff', 'call', '0x6f0c8fd0'), ('0x6f39769c', '898630010000', 'mov', 'dword ptr [esi + 0x130], eax'), ('0x6f3976a2', '85c0', 'test', 'eax, eax'), ('0x6f3976a4', '0f8496040000', 'je', '0x6f397b40'), ('0x6f3976aa', 'e81178f7ff', 'call', '0x6f30eec0'), ('0x6f3976af', '8b8e30010000', 'mov', 'ecx, dword ptr [esi + 0x130]'), ('0x6f3976b5', '83ec08', 'sub', 'esp, 8'), ('0x6f3976b8', '660f6ec0', 'movd', 'xmm0, eax'), ('0x6f3976bc', 'f30fe6c0', 'cvtdq2pd', 'xmm0, xmm0'), ('0x6f3976c0', 'c1e81f', 'shr', 'eax, 0x1f'), ('0x6f3976c3', 'f20f5804c5c017956f', 'addsd', 'xmm0, qword ptr [eax*8 + 0x6f9517c0]'), ('0x6f3976cc', '660f5ac0', 'cvtpd2ps', 'xmm0, xmm0'), ('0x6f3976d0', 'f30f59057866956f', 'mulss', 'xmm0, dword ptr [0x6f956678]'), ('0x6f3976d8', 'f30f11442404', 'movss', 'dword ptr [esp + 4], xmm0'), ('0x6f3976de', 'c7042400000000', 'mov', 'dword ptr [esp], 0'), ('0x6f3976e5', 'e8864bd2ff', 'call', '0x6f0bc270'), ('0x6f3976ea', '8b8e30010000', 'mov', 'ecx, dword ptr [esi + 0x130]'), ('0x6f3976f0', '51', 'push', 'ecx'), ('0x6f3976f1', 'c7042400000000', 'mov', 'dword ptr [esp], 0'), ('0x6f3976f8', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f3976fa', 'ff506c', 'call', 'dword ptr [eax + 0x6c]')], [('0x6f3976fd', '6a00', 'push', '0'), ('0x6f3976ff', '6a69', 'push', '0x69'), ('0x6f397701', '68d03b996f', 'push', '0x6f993bd0'), ('0x6f397706', '6888020000', 'push', '0x288'), ('0x6f39770b', 'e8188fd8ff', 'call', '0x6f120628'), ('0x6f397710', '8985e8feffff', 'mov', 'dword ptr [ebp - 0x118], eax'), ('0x6f397716', '8985ecfeffff', 'mov', 'dword ptr [ebp - 0x114], eax'), ('0x6f39771c', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f397723', '85c0', 'test', 'eax, eax'), ('0x6f397725', '740a', 'je', '0x6f397731'), ('0x6f397727', '56', 'push', 'esi'), ('0x6f397728', '8bc8', 'mov', 'ecx, eax'), ('0x6f39772a', 'e831c4feff', 'call', '0x6f383b60'), ('0x6f39772f', 'eb02', 'jmp', '0x6f397733'), ('0x6f397731', '33c0', 'xor', 'eax, eax'), ('0x6f397733', '6a00', 'push', '0'), ('0x6f397735', '50', 'push', 'eax'), ('0x6f397736', '8bce', 'mov', 'ecx, esi'), ('0x6f397738', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f39773f', '898634010000', 'mov', 'dword ptr [esi + 0x134], eax'), ('0x6f397745', 'e876400000', 'call', '0x6f39b7c0'), ('0x6f39774a', '33d2', 'xor', 'edx, edx'), ('0x6f39774c', 'b9203c996f', 'mov', 'ecx, 0x6f993c20'), ('0x6f397751', 'e87ad3f8ff', 'call', '0x6f324ad0'), ('0x6f397756', '8b8e34010000', 'mov', 'ecx, dword ptr [esi + 0x134]'), ('0x6f39775c', '50', 'push', 'eax'), ('0x6f39775d', '6a01', 'push', '1'), ('0x6f39775f', 'e8dc42d2ff', 'call', '0x6f0bba40'), ('0x6f397764', '33d2', 'xor', 'edx, edx'), ('0x6f397766', 'b9303c996f', 'mov', 'ecx, 0x6f993c30'), ('0x6f39776b', 'e860d3f8ff', 'call', '0x6f324ad0'), ('0x6f397770', '8b8e34010000', 'mov', 'ecx, dword ptr [esi + 0x134]'), ('0x6f397776', '50', 'push', 'eax'), ('0x6f397777', '6a00', 'push', '0'), ('0x6f397779', 'e8c242d2ff', 'call', '0x6f0bba40'), ('0x6f39777e', '8b8e34010000', 'mov', 'ecx, dword ptr [esi + 0x134]'), ('0x6f397784', '8dbe24010000', 'lea', 'edi, [esi + 0x124]'), ('0x6f39778a', '57', 'push', 'edi'), ('0x6f39778b', '6864000e00', 'push', '0xe0064'), ('0x6f397790', 'e87b40d2ff', 'call', '0x6f0bb810'), ('0x6f397795', '6800010000', 'push', '0x100'), ('0x6f39779a', '8d95f0feffff', 'lea', 'edx, [ebp - 0x110]'), ('0x6f3977a0', 'b9483c996f', 'mov', 'ecx, 0x6f993c48'), ('0x6f3977a5', 'e85693cfff', 'call', '0x6f090b00'), ('0x6f3977aa', '8b8634010000', 'mov', 'eax, dword ptr [esi + 0x134]'), ('0x6f3977b0', '8d8df0feffff', 'lea', 'ecx, [ebp - 0x110]'), ('0x6f3977b6', '6800010000', 'push', '0x100'), ('0x6f3977bb', '51', 'push', 'ecx'), ('0x6f3977bc', '0588010000', 'add', 'eax, 0x188'), ('0x6f3977c1', '50', 'push', 'eax'), ('0x6f3977c2', 'e86d8ed8ff', 'call', '0x6f120634')], [('0x6f3977c7', '6a00', 'push', '0'), ('0x6f3977c9', '6a72', 'push', '0x72'), ('0x6f3977cb', '68d03b996f', 'push', '0x6f993bd0'), ('0x6f3977d0', '6888020000', 'push', '0x288'), ('0x6f3977d5', 'e84e8ed8ff', 'call', '0x6f120628'), ('0x6f3977da', '8985ecfeffff', 'mov', 'dword ptr [ebp - 0x114], eax'), ('0x6f3977e0', '8985e8feffff', 'mov', 'dword ptr [ebp - 0x118], eax'), ('0x6f3977e6', 'c745fc01000000', 'mov', 'dword ptr [ebp - 4], 1'), ('0x6f3977ed', '85c0', 'test', 'eax, eax'), ('0x6f3977ef', '740a', 'je', '0x6f3977fb'), ('0x6f3977f1', '56', 'push', 'esi'), ('0x6f3977f2', '8bc8', 'mov', 'ecx, eax'), ('0x6f3977f4', 'e867c3feff', 'call', '0x6f383b60'), ('0x6f3977f9', 'eb02', 'jmp', '0x6f3977fd'), ('0x6f3977fb', '33c0', 'xor', 'eax, eax'), ('0x6f3977fd', '6a01', 'push', '1'), ('0x6f3977ff', '50', 'push', 'eax'), ('0x6f397800', '8bce', 'mov', 'ecx, esi'), ('0x6f397802', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f397809', '898638010000', 'mov', 'dword ptr [esi + 0x138], eax'), ('0x6f39780f', 'e8ac3f0000', 'call', '0x6f39b7c0'), ('0x6f397814', '33d2', 'xor', 'edx, edx'), ('0x6f397816', 'b9603c996f', 'mov', 'ecx, 0x6f993c60'), ('0x6f39781b', 'e8b0d2f8ff', 'call', '0x6f324ad0'), ('0x6f397820', '8b8e38010000', 'mov', 'ecx, dword ptr [esi + 0x138]'), ('0x6f397826', '50', 'push', 'eax'), ('0x6f397827', '6a01', 'push', '1'), ('0x6f397829', 'e81242d2ff', 'call', '0x6f0bba40'), ('0x6f39782e', '33d2', 'xor', 'edx, edx'), ('0x6f397830', 'b9743c996f', 'mov', 'ecx, 0x6f993c74'), ('0x6f397835', 'e896d2f8ff', 'call', '0x6f324ad0'), ('0x6f39783a', '8b8e38010000', 'mov', 'ecx, dword ptr [esi + 0x138]'), ('0x6f397840', '50', 'push', 'eax'), ('0x6f397841', '6a00', 'push', '0'), ('0x6f397843', 'e8f841d2ff', 'call', '0x6f0bba40'), ('0x6f397848', '8b8e38010000', 'mov', 'ecx, dword ptr [esi + 0x138]'), ('0x6f39784e', '57', 'push', 'edi'), ('0x6f39784f', '6865000e00', 'push', '0xe0065'), ('0x6f397854', 'e8b73fd2ff', 'call', '0x6f0bb810'), ('0x6f397859', '6800010000', 'push', '0x100'), ('0x6f39785e', '8d95f0feffff', 'lea', 'edx, [ebp - 0x110]'), ('0x6f397864', 'b9903c996f', 'mov', 'ecx, 0x6f993c90'), ('0x6f397869', 'e89292cfff', 'call', '0x6f090b00'), ('0x6f39786e', '8b8638010000', 'mov', 'eax, dword ptr [esi + 0x138]'), ('0x6f397874', '8d8df0feffff', 'lea', 'ecx, [ebp - 0x110]'), ('0x6f39787a', '6800010000', 'push', '0x100'), ('0x6f39787f', '51', 'push', 'ecx'), ('0x6f397880', '0588010000', 'add', 'eax, 0x188'), ('0x6f397885', '50', 'push', 'eax'), ('0x6f397886', 'e8a98dd8ff', 'call', '0x6f120634')], [('0x6f39788b', '6a00', 'push', '0'), ('0x6f39788d', '6a7b', 'push', '0x7b'), ('0x6f39788f', '68d03b996f', 'push', '0x6f993bd0'), ('0x6f397894', '6888020000', 'push', '0x288'), ('0x6f397899', 'e88a8dd8ff', 'call', '0x6f120628'), ('0x6f39789e', '8985ecfeffff', 'mov', 'dword ptr [ebp - 0x114], eax'), ('0x6f3978a4', '8985e8feffff', 'mov', 'dword ptr [ebp - 0x118], eax'), ('0x6f3978aa', 'c745fc02000000', 'mov', 'dword ptr [ebp - 4], 2'), ('0x6f3978b1', '85c0', 'test', 'eax, eax'), ('0x6f3978b3', '740a', 'je', '0x6f3978bf'), ('0x6f3978b5', '56', 'push', 'esi'), ('0x6f3978b6', '8bc8', 'mov', 'ecx, eax'), ('0x6f3978b8', 'e8a3c2feff', 'call', '0x6f383b60'), ('0x6f3978bd', 'eb02', 'jmp', '0x6f3978c1'), ('0x6f3978bf', '33c0', 'xor', 'eax, eax'), ('0x6f3978c1', '6a02', 'push', '2'), ('0x6f3978c3', '50', 'push', 'eax'), ('0x6f3978c4', '8bce', 'mov', 'ecx, esi'), ('0x6f3978c6', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f3978cd', '89863c010000', 'mov', 'dword ptr [esi + 0x13c], eax'), ('0x6f3978d3', 'e8e83e0000', 'call', '0x6f39b7c0'), ('0x6f3978d8', '33d2', 'xor', 'edx, edx'), ('0x6f3978da', 'b9a83c996f', 'mov', 'ecx, 0x6f993ca8'), ('0x6f3978df', 'e8ecd1f8ff', 'call', '0x6f324ad0'), ('0x6f3978e4', '8b8e3c010000', 'mov', 'ecx, dword ptr [esi + 0x13c]'), ('0x6f3978ea', '50', 'push', 'eax'), ('0x6f3978eb', '6a01', 'push', '1'), ('0x6f3978ed', 'e84e41d2ff', 'call', '0x6f0bba40'), ('0x6f3978f2', '33d2', 'xor', 'edx, edx'), ('0x6f3978f4', 'b9bc3c996f', 'mov', 'ecx, 0x6f993cbc'), ('0x6f3978f9', 'e8d2d1f8ff', 'call', '0x6f324ad0'), ('0x6f3978fe', '8b8e3c010000', 'mov', 'ecx, dword ptr [esi + 0x13c]'), ('0x6f397904', '50', 'push', 'eax'), ('0x6f397905', '6a00', 'push', '0'), ('0x6f397907', 'e83441d2ff', 'call', '0x6f0bba40'), ('0x6f39790c', '8b8e3c010000', 'mov', 'ecx, dword ptr [esi + 0x13c]'), ('0x6f397912', '57', 'push', 'edi'), ('0x6f397913', '6866000e00', 'push', '0xe0066'), ('0x6f397918', 'e8f33ed2ff', 'call', '0x6f0bb810'), ('0x6f39791d', '6800010000', 'push', '0x100'), ('0x6f397922', '8d95f0feffff', 'lea', 'edx, [ebp - 0x110]'), ('0x6f397928', 'b9d83c996f', 'mov', 'ecx, 0x6f993cd8'), ('0x6f39792d', 'e8ce91cfff', 'call', '0x6f090b00'), ('0x6f397932', '8b863c010000', 'mov', 'eax, dword ptr [esi + 0x13c]'), ('0x6f397938', '8d8df0feffff', 'lea', 'ecx, [ebp - 0x110]'), ('0x6f39793e', '6800010000', 'push', '0x100'), ('0x6f397943', '51', 'push', 'ecx'), ('0x6f397944', '0588010000', 'add', 'eax, 0x188'), ('0x6f397949', '50', 'push', 'eax'), ('0x6f39794a', 'e8e58cd8ff', 'call', '0x6f120634')], [('0x6f39794f', '6a00', 'push', '0'), ('0x6f397951', '6884000000', 'push', '0x84'), ('0x6f397956', '68d03b996f', 'push', '0x6f993bd0'), ('0x6f39795b', '6888020000', 'push', '0x288'), ('0x6f397960', 'e8c38cd8ff', 'call', '0x6f120628'), ('0x6f397965', '8985ecfeffff', 'mov', 'dword ptr [ebp - 0x114], eax'), ('0x6f39796b', '8985e8feffff', 'mov', 'dword ptr [ebp - 0x118], eax'), ('0x6f397971', 'c745fc03000000', 'mov', 'dword ptr [ebp - 4], 3'), ('0x6f397978', '85c0', 'test', 'eax, eax'), ('0x6f39797a', '740a', 'je', '0x6f397986'), ('0x6f39797c', '56', 'push', 'esi'), ('0x6f39797d', '8bc8', 'mov', 'ecx, eax'), ('0x6f39797f', 'e8dcc1feff', 'call', '0x6f383b60'), ('0x6f397984', 'eb02', 'jmp', '0x6f397988'), ('0x6f397986', '33c0', 'xor', 'eax, eax'), ('0x6f397988', '6a03', 'push', '3'), ('0x6f39798a', '50', 'push', 'eax'), ('0x6f39798b', '8bce', 'mov', 'ecx, esi'), ('0x6f39798d', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f397994', '898640010000', 'mov', 'dword ptr [esi + 0x140], eax'), ('0x6f39799a', 'e8213e0000', 'call', '0x6f39b7c0'), ('0x6f39799f', '33d2', 'xor', 'edx, edx'), ('0x6f3979a1', 'b9f43c996f', 'mov', 'ecx, 0x6f993cf4'), ('0x6f3979a6', 'e825d1f8ff', 'call', '0x6f324ad0'), ('0x6f3979ab', '8b8e40010000', 'mov', 'ecx, dword ptr [esi + 0x140]'), ('0x6f3979b1', '50', 'push', 'eax'), ('0x6f3979b2', '6a01', 'push', '1'), ('0x6f3979b4', 'e88740d2ff', 'call', '0x6f0bba40'), ('0x6f3979b9', '33d2', 'xor', 'edx, edx'), ('0x6f3979bb', 'b9083d996f', 'mov', 'ecx, 0x6f993d08'), ('0x6f3979c0', 'e80bd1f8ff', 'call', '0x6f324ad0'), ('0x6f3979c5', '8b8e40010000', 'mov', 'ecx, dword ptr [esi + 0x140]'), ('0x6f3979cb', '50', 'push', 'eax'), ('0x6f3979cc', '6a00', 'push', '0'), ('0x6f3979ce', 'e86d40d2ff', 'call', '0x6f0bba40'), ('0x6f3979d3', '8b8e40010000', 'mov', 'ecx, dword ptr [esi + 0x140]'), ('0x6f3979d9', '57', 'push', 'edi'), ('0x6f3979da', '6867000e00', 'push', '0xe0067'), ('0x6f3979df', 'e82c3ed2ff', 'call', '0x6f0bb810'), ('0x6f3979e4', '6800010000', 'push', '0x100'), ('0x6f3979e9', '8d95f0feffff', 'lea', 'edx, [ebp - 0x110]'), ('0x6f3979ef', 'b9243d996f', 'mov', 'ecx, 0x6f993d24'), ('0x6f3979f4', 'e80791cfff', 'call', '0x6f090b00'), ('0x6f3979f9', '6800010000', 'push', '0x100'), ('0x6f3979fe', '8d85f0feffff', 'lea', 'eax, [ebp - 0x110]'), ('0x6f397a04', '50', 'push', 'eax'), ('0x6f397a05', '8b8640010000', 'mov', 'eax, dword ptr [esi + 0x140]'), ('0x6f397a0b', '0588010000', 'add', 'eax, 0x188'), ('0x6f397a10', '50', 'push', 'eax'), ('0x6f397a11', 'e81e8cd8ff', 'call', '0x6f120634')], [('0x6f397a16', '33d2', 'xor', 'edx, edx'), ('0x6f397a18', 'b93c3d996f', 'mov', 'ecx, 0x6f993d3c'), ('0x6f397a1d', 'e8ce14d3ff', 'call', '0x6f0c8ef0'), ('0x6f397a22', '68900d956f', 'push', '0x6f950d90'), ('0x6f397a27', '8bc8', 'mov', 'ecx, eax'), ('0x6f397a29', '898650010000', 'mov', 'dword ptr [esi + 0x150], eax'), ('0x6f397a2f', 'e8ec95d2ff', 'call', '0x6f0c1020'), ('0x6f397a34', '33d2', 'xor', 'edx, edx'), ('0x6f397a36', 'b9503d996f', 'mov', 'ecx, 0x6f993d50'), ('0x6f397a3b', 'e8b014d3ff', 'call', '0x6f0c8ef0'), ('0x6f397a40', '8bce', 'mov', 'ecx, esi'), ('0x6f397a42', '898654010000', 'mov', 'dword ptr [esi + 0x154], eax'), ('0x6f397a48', 'e8f3330200', 'call', '0x6f3bae40'), ('0x6f397a4d', '33d2', 'xor', 'edx, edx'), ('0x6f397a4f', 'b9683d996f', 'mov', 'ecx, 0x6f993d68'), ('0x6f397a54', 'e8e774d0ff', 'call', '0x6f09ef40'), ('0x6f397a59', '898658010000', 'mov', 'dword ptr [esi + 0x158], eax'), ('0x6f397a5f', '6880000000', 'push', '0x80'), ('0x6f397a64', '8b88e4010000', 'mov', 'ecx, dword ptr [eax + 0x1e4]'), ('0x6f397a6a', 'e89168d2ff', 'call', '0x6f0be300'), ('0x6f397a6f', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397a75', '6880000000', 'push', '0x80'), ('0x6f397a7a', '8b89e8010000', 'mov', 'ecx, dword ptr [ecx + 0x1e8]'), ('0x6f397a80', 'e87b68d2ff', 'call', '0x6f0be300'), ('0x6f397a85', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397a8b', 'e8f0c7d1ff', 'call', '0x6f0b4280'), ('0x6f397a90', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397a96', '6a01', 'push', '1'), ('0x6f397a98', 'e823c6d1ff', 'call', '0x6f0b40c0'), ('0x6f397a9d', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397aa3', '6a01', 'push', '1'), ('0x6f397aa5', '57', 'push', 'edi'), ('0x6f397aa6', '6869000e00', 'push', '0xe0069'), ('0x6f397aab', 'e8c0c5d1ff', 'call', '0x6f0b4070'), ('0x6f397ab0', '6a01', 'push', '1'), ('0x6f397ab2', '8bce', 'mov', 'ecx, esi'), ('0x6f397ab4', 'e8076b0200', 'call', '0x6f3be5c0'), ('0x6f397ab9', 'a13842be6f', 'mov', 'eax, dword ptr [0x6fbe4238]'), ('0x6f397abe', '8b4034', 'mov', 'eax, dword ptr [eax + 0x34]'), ('0x6f397ac1', '83781000', 'cmp', 'dword ptr [eax + 0x10], 0'), ('0x6f397ac5', '750a', 'jne', '0x6f397ad1'), ('0x6f397ac7', '83781400', 'cmp', 'dword ptr [eax + 0x14], 0'), ('0x6f397acb', '7504', 'jne', '0x6f397ad1'), ('0x6f397acd', '33db', 'xor', 'ebx, ebx'), ('0x6f397acf', 'eb05', 'jmp', '0x6f397ad6'), ('0x6f397ad1', 'bb01000000', 'mov', 'ebx, 1'), ('0x6f397ad6', '33d2', 'xor', 'edx, edx'), ('0x6f397ad8', 'b97c3d996f', 'mov', 'ecx, 0x6f993d7c'), ('0x6f397add', 'e8ee14d3ff', 'call', '0x6f0c8fd0'), ('0x6f397ae2', '898648010000', 'mov', 'dword ptr [esi + 0x148], eax'), ('0x6f397ae8', '85c0', 'test', 'eax, eax'), ('0x6f397aea', '7419', 'je', '0x6f397b05'), ('0x6f397aec', '57', 'push', 'edi'), ('0x6f397aed', '686a000e00', 'push', '0xe006a'), ('0x6f397af2', '8bc8', 'mov', 'ecx, eax'), ('0x6f397af4', 'e8173dd2ff', 'call', '0x6f0bb810'), ('0x6f397af9', '8b8e48010000', 'mov', 'ecx, dword ptr [esi + 0x148]'), ('0x6f397aff', '53', 'push', 'ebx'), ('0x6f397b00', 'e80b43d2ff', 'call', '0x6f0bbe10'), ('0x6f397b05', '33d2', 'xor', 'edx, edx'), ('0x6f397b07', 'b9903d996f', 'mov', 'ecx, 0x6f993d90'), ('0x6f397b0c', 'e8bf14d3ff', 'call', '0x6f0c8fd0'), ('0x6f397b11', '89864c010000', 'mov', 'dword ptr [esi + 0x14c], eax'), ('0x6f397b17', '85c0', 'test', 'eax, eax'), ('0x6f397b19', '7420', 'je', '0x6f397b3b'), ('0x6f397b1b', '57', 'push', 'edi'), ('0x6f397b1c', '686c000e00', 'push', '0xe006c'), ('0x6f397b21', '8bc8', 'mov', 'ecx, eax'), ('0x6f397b23', 'e8e83cd2ff', 'call', '0x6f0bb810'), ('0x6f397b28', '8b8e4c010000', 'mov', 'ecx, dword ptr [esi + 0x14c]'), ('0x6f397b2e', '33c0', 'xor', 'eax, eax'), ('0x6f397b30', '85db', 'test', 'ebx, ebx'), ('0x6f397b32', '0f94c0', 'sete', 'al'), ('0x6f397b35', '50', 'push', 'eax'), ('0x6f397b36', 'e8d542d2ff', 'call', '0x6f0bbe10')], [('0x6f397b3b', 'b801000000', 'mov', 'eax, 1'), ('0x6f397b40', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f397b43', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f397b4a', '59', 'pop', 'ecx'), ('0x6f397b4b', '5f', 'pop', 'edi'), ('0x6f397b4c', '5e', 'pop', 'esi'), ('0x6f397b4d', '5b', 'pop', 'ebx'), ('0x6f397b4e', '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'), ('0x6f397b51', '33cd', 'xor', 'ecx, ebp'), ('0x6f397b53', 'e8cd953d00', 'call', '0x6f771125'), ('0x6f397b58', '8be5', 'mov', 'esp, ebp'), ('0x6f397b5a', '5d', 'pop', 'ebp'), ('0x6f397b5b', 'c20800', 'ret', '8')]]
_BOUNDS = [0, 17, 40, 91, 141, 191, 241, 316, 329]
ck("E2.bounds", _BOUNDS == [0, 17, 40, 91, 141, 191, 241, 316, 329] and len(SEGS) == 8, "八段界")
for _k, _sq in enumerate(SEGS):
    _sl = seqA[_BOUNDS[_k]:_BOUNDS[_k + 1]]
    ck("E2.seg%d" % _k, [tuple(x) for x in _sl] == [tuple(x) for x in _sq], "段 %d＝#%d..#%d %d 条" % (_k, _BOUNDS[_k], _BOUNDS[_k + 1] - 1, len(_sq)))
ck("E2.concat", [tuple(x) for x in sum(SEGS, [])] == [tuple(x) for x in seqA], "八段拼接＝全 329 条")
_ph = []
for _b in _BOUNDS[1:-1]:
    _ph.append(seqA[_b - 1][2])
ck("E2.phase", _ph == ["mov", "call", "call", "call", "call", "call", "call"], "段界前序：序言尾 mov esi,ecx＋六处 call 站相界")
ck("E2.total", sum(len(_sq) for _sq in SEGS) == 329, "条数守恒")

# ============ E3 结构站（语义站·生成器机械提取） ============
SEM = [('pro_push_m1', '0x6f397663', '-1'), ('pro_push_handler', '0x6f397665', '0x6f8e024c'), ('pro_fs_load', '0x6f39766a', 'eax, dword ptr fs:[0]'), ('pro_sub', '0x6f397671', 'esp, 0x10c'), ('pro_cookie_load', '0x6f397677', 'eax, dword ptr [0x6fb6a774]'), ('pro_cookie_store', '0x6f39767e', 'dword ptr [ebp - 0x10], eax'), ('pro_fs_store', '0x6f397688', 'dword ptr fs:[0], eax'), ('pro_this', '0x6f39768e', 'esi, ecx'), ('gate_name', '0x6f397692', 'ecx, 0x6f993bbc'), ('gate_call', '0x6f397697', '0x6f0c8fd0'), ('gate_store', '0x6f39769c', 'dword ptr [esi + 0x130], eax'), ('gate_je', '0x6f3976a4', '0x6f397b40'), ('dur_call', '0x6f3976aa', '0x6f30eec0'), ('dur_cvt_i2d', '0x6f3976bc', 'xmm0, xmm0'), ('dur_u32_fix', '0x6f3976c3', 'xmm0, qword ptr [eax*8 + 0x6f9517c0]'), ('dur_mul', '0x6f3976d0', 'xmm0, dword ptr [0x6f956678]'), ('rng_arg0', '0x6f3976de', 'dword ptr [esp], 0'), ('rng_call', '0x6f3976e5', '0x6f0bc270'), ('vt27_arg', '0x6f3976f1', 'dword ptr [esp], 0'), ('vt27_call', '0x6f3976fa', 'dword ptr [eax + 0x6c]'), ('b0_new_flag', '0x6f3976fd', '0'), ('b0_new_line', '0x6f3976ff', '0x69'), ('b0_new_file', '0x6f397701', '0x6f993bd0'), ('b0_new_size', '0x6f397706', '0x288'), ('b0_new_call', '0x6f39770b', '0x6f120628'), ('b0_eh_u118', '0x6f397710', 'dword ptr [ebp - 0x118], eax'), ('b0_eh_u114', '0x6f397716', 'dword ptr [ebp - 0x114], eax'), ('b0_eh_state', '0x6f39771c', 'dword ptr [ebp - 4], 0'), ('b0_ctor_owner', '0x6f397727', 'esi'), ('b0_ctor_this', '0x6f397728', 'ecx, eax'), ('b0_ctor_call', '0x6f39772a', '0x6f383b60'), ('b0_eh_clear', '0x6f397738', 'dword ptr [ebp - 4], 0xffffffff'), ('b0_member', '0x6f39773f', 'dword ptr [esi + 0x134], eax'), ('b0_lay_idx', '0x6f3976fd', '0'), ('b0_lay_this', '0x6f397736', 'ecx, esi'), ('b0_lay_call', '0x6f397745', '0x6f39b7c0'), ('b0_res1_zero', '0x6f39774a', 'edx, edx'), ('b0_res1_name', '0x6f39774c', 'ecx, 0x6f993c20'), ('b0_res1_call', '0x6f397751', '0x6f324ad0'), ('b0_res1_this', '0x6f397756', 'ecx, dword ptr [esi + 0x134]'), ('b0_res1_arg', '0x6f39775c', 'eax'), ('b0_tex1_state', '0x6f39775d', '1'), ('b0_tex1_call', '0x6f39775f', '0x6f0bba40'), ('b0_res2_zero', '0x6f397764', 'edx, edx'), ('b0_res2_name', '0x6f397766', 'ecx, 0x6f993c30'), ('b0_res2_call', '0x6f39776b', '0x6f324ad0'), ('b0_res2_this', '0x6f397770', 'ecx, dword ptr [esi + 0x134]'), ('b0_res2_arg', '0x6f397776', 'eax'), ('b0_tex2_state', '0x6f397777', '0'), ('b0_tex2_call', '0x6f397779', '0x6f0bba40'), ('b0_evt_prev', '0x6f397784', 'edi, [esi + 0x124]'), ('b0_evt_handler', '0x6f39778a', 'edi'), ('b0_evt_id', '0x6f39778b', '0xe0064'), ('b0_evt_call', '0x6f397790', '0x6f0bb810'), ('b0_tip_cap', '0x6f397795', '0x100'), ('b0_tip_buf', '0x6f39779a', 'edx, [ebp - 0x110]'), ('b0_tip_key', '0x6f3977a0', 'ecx, 0x6f993c48'), ('b0_tip_call', '0x6f3977a5', '0x6f090b00'), ('b0_cp_cap', '0x6f3977b6', '0x100'), ('b0_cp_buf', '0x6f3977b0', 'ecx, [ebp - 0x110]'), ('b0_cp_dst', '0x6f3977c1', 'eax'), ('b0_cp_add', '0x6f3977bc', 'eax, 0x188'), ('b0_cp_call', '0x6f3977c2', '0x6f120634'), ('b1_new_flag', '0x6f3977c7', '0'), ('b1_new_line', '0x6f3977c9', '0x72'), ('b1_new_file', '0x6f3977cb', '0x6f993bd0'), ('b1_new_size', '0x6f3977d0', '0x288'), ('b1_new_call', '0x6f3977d5', '0x6f120628'), ('b1_eh_u118', '0x6f3977e0', 'dword ptr [ebp - 0x118], eax'), ('b1_eh_u114', '0x6f3977da', 'dword ptr [ebp - 0x114], eax'), ('b1_eh_state', '0x6f3977e6', 'dword ptr [ebp - 4], 1'), ('b1_ctor_owner', '0x6f3977f1', 'esi'), ('b1_ctor_this', '0x6f3977f2', 'ecx, eax'), ('b1_ctor_call', '0x6f3977f4', '0x6f383b60'), ('b1_eh_clear', '0x6f397802', 'dword ptr [ebp - 4], 0xffffffff'), ('b1_member', '0x6f397809', 'dword ptr [esi + 0x138], eax'), ('b1_lay_idx', '0x6f3977fd', '1'), ('b1_lay_this', '0x6f397800', 'ecx, esi'), ('b1_lay_call', '0x6f39780f', '0x6f39b7c0'), ('b1_res1_zero', '0x6f397814', 'edx, edx'), ('b1_res1_name', '0x6f397816', 'ecx, 0x6f993c60'), ('b1_res1_call', '0x6f39781b', '0x6f324ad0'), ('b1_res1_this', '0x6f397820', 'ecx, dword ptr [esi + 0x138]'), ('b1_res1_arg', '0x6f397826', 'eax'), ('b1_tex1_state', '0x6f397827', '1'), ('b1_tex1_call', '0x6f397829', '0x6f0bba40'), ('b1_res2_zero', '0x6f39782e', 'edx, edx'), ('b1_res2_name', '0x6f397830', 'ecx, 0x6f993c74'), ('b1_res2_call', '0x6f397835', '0x6f324ad0'), ('b1_res2_this', '0x6f39783a', 'ecx, dword ptr [esi + 0x138]'), ('b1_res2_arg', '0x6f397840', 'eax'), ('b1_tex2_state', '0x6f397841', '0'), ('b1_tex2_call', '0x6f397843', '0x6f0bba40'), ('b1_evt_prev', '0x6f397848', 'ecx, dword ptr [esi + 0x138]'), ('b1_evt_handler', '0x6f39784e', 'edi'), ('b1_evt_id', '0x6f39784f', '0xe0065'), ('b1_evt_call', '0x6f397854', '0x6f0bb810'), ('b1_tip_cap', '0x6f397859', '0x100'), ('b1_tip_buf', '0x6f39785e', 'edx, [ebp - 0x110]'), ('b1_tip_key', '0x6f397864', 'ecx, 0x6f993c90'), ('b1_tip_call', '0x6f397869', '0x6f090b00'), ('b1_cp_cap', '0x6f39787a', '0x100'), ('b1_cp_buf', '0x6f397874', 'ecx, [ebp - 0x110]'), ('b1_cp_dst', '0x6f397885', 'eax'), ('b1_cp_add', '0x6f397880', 'eax, 0x188'), ('b1_cp_call', '0x6f397886', '0x6f120634'), ('b2_new_flag', '0x6f39788b', '0'), ('b2_new_line', '0x6f39788d', '0x7b'), ('b2_new_file', '0x6f39788f', '0x6f993bd0'), ('b2_new_size', '0x6f397894', '0x288'), ('b2_new_call', '0x6f397899', '0x6f120628'), ('b2_eh_u118', '0x6f3978a4', 'dword ptr [ebp - 0x118], eax'), ('b2_eh_u114', '0x6f39789e', 'dword ptr [ebp - 0x114], eax'), ('b2_eh_state', '0x6f3978aa', 'dword ptr [ebp - 4], 2'), ('b2_ctor_owner', '0x6f3978b5', 'esi'), ('b2_ctor_this', '0x6f3978b6', 'ecx, eax'), ('b2_ctor_call', '0x6f3978b8', '0x6f383b60'), ('b2_eh_clear', '0x6f3978c6', 'dword ptr [ebp - 4], 0xffffffff'), ('b2_member', '0x6f3978cd', 'dword ptr [esi + 0x13c], eax'), ('b2_lay_idx', '0x6f3978c1', '2'), ('b2_lay_this', '0x6f3978c4', 'ecx, esi'), ('b2_lay_call', '0x6f3978d3', '0x6f39b7c0'), ('b2_res1_zero', '0x6f3978d8', 'edx, edx'), ('b2_res1_name', '0x6f3978da', 'ecx, 0x6f993ca8'), ('b2_res1_call', '0x6f3978df', '0x6f324ad0'), ('b2_res1_this', '0x6f3978e4', 'ecx, dword ptr [esi + 0x13c]'), ('b2_res1_arg', '0x6f3978ea', 'eax'), ('b2_tex1_state', '0x6f3978eb', '1'), ('b2_tex1_call', '0x6f3978ed', '0x6f0bba40'), ('b2_res2_zero', '0x6f3978f2', 'edx, edx'), ('b2_res2_name', '0x6f3978f4', 'ecx, 0x6f993cbc'), ('b2_res2_call', '0x6f3978f9', '0x6f324ad0'), ('b2_res2_this', '0x6f3978fe', 'ecx, dword ptr [esi + 0x13c]'), ('b2_res2_arg', '0x6f397904', 'eax'), ('b2_tex2_state', '0x6f397905', '0'), ('b2_tex2_call', '0x6f397907', '0x6f0bba40'), ('b2_evt_prev', '0x6f39790c', 'ecx, dword ptr [esi + 0x13c]'), ('b2_evt_handler', '0x6f397912', 'edi'), ('b2_evt_id', '0x6f397913', '0xe0066'), ('b2_evt_call', '0x6f397918', '0x6f0bb810'), ('b2_tip_cap', '0x6f39791d', '0x100'), ('b2_tip_buf', '0x6f397922', 'edx, [ebp - 0x110]'), ('b2_tip_key', '0x6f397928', 'ecx, 0x6f993cd8'), ('b2_tip_call', '0x6f39792d', '0x6f090b00'), ('b2_cp_cap', '0x6f39793e', '0x100'), ('b2_cp_buf', '0x6f397938', 'ecx, [ebp - 0x110]'), ('b2_cp_dst', '0x6f397949', 'eax'), ('b2_cp_add', '0x6f397944', 'eax, 0x188'), ('b2_cp_call', '0x6f39794a', '0x6f120634'), ('b3_new_flag', '0x6f39794f', '0'), ('b3_new_line', '0x6f397951', '0x84'), ('b3_new_file', '0x6f397956', '0x6f993bd0'), ('b3_new_size', '0x6f39795b', '0x288'), ('b3_new_call', '0x6f397960', '0x6f120628'), ('b3_eh_u118', '0x6f39796b', 'dword ptr [ebp - 0x118], eax'), ('b3_eh_u114', '0x6f397965', 'dword ptr [ebp - 0x114], eax'), ('b3_eh_state', '0x6f397971', 'dword ptr [ebp - 4], 3'), ('b3_ctor_owner', '0x6f39797c', 'esi'), ('b3_ctor_this', '0x6f39797d', 'ecx, eax'), ('b3_ctor_call', '0x6f39797f', '0x6f383b60'), ('b3_eh_clear', '0x6f39798d', 'dword ptr [ebp - 4], 0xffffffff'), ('b3_member', '0x6f397994', 'dword ptr [esi + 0x140], eax'), ('b3_lay_idx', '0x6f397988', '3'), ('b3_lay_this', '0x6f39798b', 'ecx, esi'), ('b3_lay_call', '0x6f39799a', '0x6f39b7c0'), ('b3_res1_zero', '0x6f39799f', 'edx, edx'), ('b3_res1_name', '0x6f3979a1', 'ecx, 0x6f993cf4'), ('b3_res1_call', '0x6f3979a6', '0x6f324ad0'), ('b3_res1_this', '0x6f3979ab', 'ecx, dword ptr [esi + 0x140]'), ('b3_res1_arg', '0x6f3979b1', 'eax'), ('b3_tex1_state', '0x6f3979b2', '1'), ('b3_tex1_call', '0x6f3979b4', '0x6f0bba40'), ('b3_res2_zero', '0x6f3979b9', 'edx, edx'), ('b3_res2_name', '0x6f3979bb', 'ecx, 0x6f993d08'), ('b3_res2_call', '0x6f3979c0', '0x6f324ad0'), ('b3_res2_this', '0x6f3979c5', 'ecx, dword ptr [esi + 0x140]'), ('b3_res2_arg', '0x6f3979cb', 'eax'), ('b3_tex2_state', '0x6f3979cc', '0'), ('b3_tex2_call', '0x6f3979ce', '0x6f0bba40'), ('b3_evt_prev', '0x6f3979d3', 'ecx, dword ptr [esi + 0x140]'), ('b3_evt_handler', '0x6f3979d9', 'edi'), ('b3_evt_id', '0x6f3979da', '0xe0067'), ('b3_evt_call', '0x6f3979df', '0x6f0bb810'), ('b3_tip_cap', '0x6f3979e4', '0x100'), ('b3_tip_buf', '0x6f3979e9', 'edx, [ebp - 0x110]'), ('b3_tip_key', '0x6f3979ef', 'ecx, 0x6f993d24'), ('b3_tip_call', '0x6f3979f4', '0x6f090b00'), ('b3_cp_cap', '0x6f3979f9', '0x100'), ('b3_cp_buf', '0x6f3979fe', 'eax, [ebp - 0x110]'), ('b3_cp_dst', '0x6f397a10', 'eax'), ('b3_cp_add', '0x6f397a0b', 'eax, 0x188'), ('b3_cp_call', '0x6f397a11', '0x6f120634'), ('el_zero', '0x6f397a16', 'edx, edx'), ('el_name', '0x6f397a18', 'ecx, 0x6f993d3c'), ('el_call', '0x6f397a1d', '0x6f0c8ef0'), ('el_empty', '0x6f397a22', '0x6f950d90'), ('el_store', '0x6f397a29', 'dword ptr [esi + 0x150], eax'), ('el_text', '0x6f397a2f', '0x6f0c1020'), ('sm_zero', '0x6f397a34', 'edx, edx'), ('sm_name', '0x6f397a36', 'ecx, 0x6f993d50'), ('sm_call', '0x6f397a3b', '0x6f0c8ef0'), ('sm_this', '0x6f397a40', 'ecx, esi'), ('sm_store', '0x6f397a42', 'dword ptr [esi + 0x154], eax'), ('sm_refresh', '0x6f397a48', '0x6f3bae40'), ('vm_zero', '0x6f397a4d', 'edx, edx'), ('vm_name', '0x6f397a4f', 'ecx, 0x6f993d68'), ('vm_call', '0x6f397a54', '0x6f09ef40'), ('vm_store', '0x6f397a59', 'dword ptr [esi + 0x158], eax'), ('vm_flag1_arg', '0x6f397a5f', '0x80'), ('vm_flag1_obj', '0x6f397a64', 'ecx, dword ptr [eax + 0x1e4]'), ('vm_flag1', '0x6f397a6a', '0x6f0be300'), ('vm_flag2_arg', '0x6f397a75', '0x80'), ('vm_flag2_obj', '0x6f397a7a', 'ecx, dword ptr [ecx + 0x1e8]'), ('vm_flag2', '0x6f397a80', '0x6f0be300'), ('vm_attach', '0x6f397a8b', '0x6f0b4280'), ('vm_arrow_arg', '0x6f397a96', '1'), ('vm_arrow', '0x6f397a98', '0x6f0b40c0'), ('vm_route_flag', '0x6f397aa3', '1'), ('vm_route_handler', '0x6f397aa5', 'edi'), ('vm_route_id', '0x6f397aa6', '0xe0069'), ('vm_route', '0x6f397aab', '0x6f0b4070'), ('vm_refill_arg', '0x6f397ab0', '1'), ('vm_refill_this', '0x6f397ab2', 'ecx, esi'), ('vm_refill', '0x6f397ab4', '0x6f3be5c0'), ('ebx_g', '0x6f397ab9', 'eax, dword ptr [0x6fbe4238]'), ('ebx_p34', '0x6f397abe', 'eax, dword ptr [eax + 0x34]'), ('ebx_c10', '0x6f397ac1', 'dword ptr [eax + 0x10], 0'), ('ebx_j1', '0x6f397ac5', '0x6f397ad1'), ('ebx_c14', '0x6f397ac7', 'dword ptr [eax + 0x14], 0'), ('ebx_j2', '0x6f397acb', '0x6f397ad1'), ('ebx_0', '0x6f397acd', 'ebx, ebx'), ('ebx_jmp', '0x6f397acf', '0x6f397ad6'), ('ebx_1', '0x6f397ad1', 'ebx, 1'), ('fog_zero', '0x6f397ad6', 'edx, edx'), ('fog_name', '0x6f397ad8', 'ecx, 0x6f993d7c'), ('fog_call', '0x6f397add', '0x6f0c8fd0'), ('fog_store', '0x6f397ae2', 'dword ptr [esi + 0x148], eax'), ('fog_je', '0x6f397aea', '0x6f397b05'), ('fog_route_handler', '0x6f397aec', 'edi'), ('fog_route_id', '0x6f397aed', '0xe006a'), ('fog_route', '0x6f397af4', '0x6f0bb810'), ('fog_set_arg', '0x6f397aff', 'ebx'), ('fog_set', '0x6f397b00', '0x6f0bbe10'), ('cam_zero', '0x6f397b05', 'edx, edx'), ('cam_name', '0x6f397b07', 'ecx, 0x6f993d90'), ('cam_call', '0x6f397b0c', '0x6f0c8fd0'), ('cam_store', '0x6f397b11', 'dword ptr [esi + 0x14c], eax'), ('cam_je', '0x6f397b19', '0x6f397b3b'), ('cam_route_id', '0x6f397b1c', '0xe006c'), ('cam_route', '0x6f397b23', '0x6f0bb810'), ('cam_zero_eax', '0x6f397b2e', 'eax, eax'), ('cam_test', '0x6f397b30', 'ebx, ebx'), ('cam_sete', '0x6f397b32', 'al'), ('cam_set_arg', '0x6f397b35', 'eax'), ('cam_route_handler', '0x6f397b1b', 'edi'), ('cam_set', '0x6f397b36', '0x6f0bbe10'), ('ep_eax1', '0x6f397b3b', 'eax, 1'), ('ep_merge', '0x6f397b40', 'ecx, dword ptr [ebp - 0xc]'), ('ep_fs_restore', '0x6f397b43', 'dword ptr fs:[0], ecx'), ('ep_cookie_load', '0x6f397b4e', 'ecx, dword ptr [ebp - 0x10]'), ('ep_cookie_xor', '0x6f397b51', 'ecx, ebp'), ('ep_cookie_chk', '0x6f397b53', '0x6f771125'), ('ep_ret', '0x6f397b5b', '8')]
for (_nm, _ad, _ops) in SEM:
    _r = _dA.get(int(_ad, 16))
    ck("E3." + _nm, _r is not None and _r[3] == _ops, "%s %s" % (_ad, _ops))
# 按钮四件参数表：(序, 行号, 事件码, 成员偏移, 常态图标名, 禁用图标名, 提示键)
BT = [(0, 105, '0xe0064', 308, ('0x6f993c20', 'ReplayPauseIcon'), ('0x6f993c30', 'ReplayPauseIconDisabled'), ('0x6f993c48', 'REPLAY_TOOLTIP_PAUSE')), (1, 114, '0xe0065', 312, ('0x6f993c60', 'ReplaySpeedUpIcon'), ('0x6f993c74', 'ReplaySpeedUpIconDisabled'), ('0x6f993c90', 'REPLAY_TOOLTIP_SPEED_UP')), (2, 123, '0xe0066', 316, ('0x6f993ca8', 'ReplaySpeedDownIcon'), ('0x6f993cbc', 'ReplaySpeedDownIconDisabled'), ('0x6f993cd8', 'REPLAY_TOOLTIP_SPEED_DOWN')), (3, 132, '0xe0067', 320, ('0x6f993cf4', 'ReplayRestartIcon'), ('0x6f993d08', 'ReplayRestartIconDisabled'), ('0x6f993d24', 'REPLAY_TOOLTIP_RESTART'))]
ck("E3.btn4", len(BT) == 4 and [r[0] for r in BT] == [0, 1, 2, 3], "四钮参数表")
for (_k, _ln, _ev, _off, _n1, _n0, _tip) in BT:
    ck("E3.btn_names%d" % _k, read_cstr(int(_n1[0], 16)) == _n1[1] and read_cstr(int(_n0[0], 16)) == _n0[1]
       and read_cstr(int(_tip[0], 16)) == _tip[1] and _n1[1].endswith("Icon") and _n0[1] == _n1[1] + "Disabled",
       "钮 %d 图标名对＋提示键实读" % _k)
ck("E3.btn_lines", [r[1] for r in BT] == [105, 114, 123, 132] and [r[2] for r in BT] == ["0xe0064", "0xe0065", "0xe0066", "0xe0067"]
   and [r[3] for r in BT] == [0x134, 0x138, 0x13C, 0x140], "行号 105/114/123/132·事件码 e0064..67·成员偏移 0x134..0x140")

# ============ E4 常量与串表 ============
import struct as _st
_f1 = _st.unpack("<f", raw(0x6F956678, 4))[0]
_f2 = _st.unpack("<d", raw(0x6F9517C0, 8))[0]
_f3 = _st.unpack("<d", raw(0x6F9517C8, 8))[0]
_f4 = _st.unpack("<f", raw(0x6F994E94, 4))[0]
ck("E4.k_time", abs(_f1 - 0.001) < 1e-9 and (_f2, _f3) == (0.0, 4294967296.0), "[0x6f956678]=0.001f·[0x6f9517c0]={0.0,2^32}")
ck("E4.k_space", abs(_f4 - 0.0346) < 1e-6, "[0x6f994e94]=0.0346f")
ck("E4.empty", raw(0x6F950D90, 8) == b"\0" * 8, "空串静态零对象 8B")
ST = [(1872039312, ''), (1872087576, 'CSimpleButton.cpp'), (1872313276, 'ReplayStatusBar'), (1872313296, 'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CReplayPanel.cpp'), (1872313376, 'ReplayPauseIcon'), (1872313392, 'ReplayPauseIconDisabled'), (1872313416, 'REPLAY_TOOLTIP_PAUSE'), (1872313440, 'ReplaySpeedUpIcon'), (1872313460, 'ReplaySpeedUpIconDisabled'), (1872313488, 'REPLAY_TOOLTIP_SPEED_UP'), (1872313512, 'ReplaySpeedDownIcon'), (1872313532, 'ReplaySpeedDownIconDisabled'), (1872313560, 'REPLAY_TOOLTIP_SPEED_DOWN'), (1872313588, 'ReplayRestartIcon'), (1872313608, 'ReplayRestartIconDisabled'), (1872313636, 'REPLAY_TOOLTIP_RESTART'), (1872313660, 'ReplayElapsedTime'), (1872313680, 'ReplaySpeedMultiplier'), (1872313704, 'ReplayVisionMenu'), (1872313724, 'ReplayFogCheckBox'), (1872313744, 'ReplayCameraCheckBox'), (1872313768, '%dX'), (1872313772, '%d/%dX')]
for (_va, _s) in ST:
    ck("E4.str_%x" % _va, read_cstr(_va, 200) == _s, repr(_s))
ck("E4.str_n", len(ST) == 23, "串表条数")
# 数据常量地址（值恒等）
for (_ad, _hx) in [(1872062072, '6f12833a'), (1872041920, '0000000000000000000000000000f041'), (1872318100, 'bbb80d3d'), (1872039312, '0000000000000000')]:
    ck("E4.dc_%x" % _ad, raw(_ad, len(_hx) // 2).hex() == _hx, "数据常量字节")
# 布点体/体 内联浮点立即数（小端字节→f32 值）
for (_nm, _hx, _v) in [('size_6f39b7cb', '6f12033d', 0.032), ('size_6f39b7dc', '6f12033d', 0.032), ('yoff_6f39b7fa', 'a69b443b', 0.003)]:
    ck("E4.lc_" + _nm, abs(_st.unpack("<f", bytes.fromhex(_hx))[0] - _v) < 1e-6, "内联浮点常量")

# ============ E5 小体 SEQ 全钉（业务名判读面·零在档件） ============
SMALLB = [(1865956192, 1865956226, 'ret_cc14', 12, [('0x6f383b60', '55', 'push', 'ebp'), ('0x6f383b61', '8bec', 'mov', 'ebp, esp'), ('0x6f383b63', '56', 'push', 'esi'), ('0x6f383b64', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f383b67', '8bf1', 'mov', 'esi, ecx'), ('0x6f383b69', 'e832030000', 'call', '0x6f383ea0'), ('0x6f383b6e', 'c706bc3a996f', 'mov', 'dword ptr [esi], 0x6f993abc'), ('0x6f383b74', '8bc6', 'mov', 'eax, esi'), ('0x6f383b76', 'c6868801000000', 'mov', 'byte ptr [esi + 0x188], 0'), ('0x6f383b7d', '5e', 'pop', 'esi'), ('0x6f383b7e', '5d', 'pop', 'ebp'), ('0x6f383b7f', 'c20400', 'ret', '4')]), (1866053568, 1866053679, 'ret_cc1', 34, [('0x6f39b7c0', '55', 'push', 'ebp'), ('0x6f39b7c1', '8bec', 'mov', 'ebp, esp'), ('0x6f39b7c3', '56', 'push', 'esi'), ('0x6f39b7c4', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'), ('0x6f39b7c7', '57', 'push', 'edi'), ('0x6f39b7c8', '51', 'push', 'ecx'), ('0x6f39b7c9', '8bf9', 'mov', 'edi, ecx'), ('0x6f39b7cb', 'c704246f12033d', 'mov', 'dword ptr [esp], 0x3d03126f'), ('0x6f39b7d2', '8bce', 'mov', 'ecx, esi'), ('0x6f39b7d4', 'e88721d2ff', 'call', '0x6f0bd960'), ('0x6f39b7d9', '51', 'push', 'ecx'), ('0x6f39b7da', '8bce', 'mov', 'ecx, esi'), ('0x6f39b7dc', 'c704246f12033d', 'mov', 'dword ptr [esp], 0x3d03126f'), ('0x6f39b7e3', 'e8d81fd2ff', 'call', '0x6f0bd7c0'), ('0x6f39b7e8', '8b450c', 'mov', 'eax, dword ptr [ebp + 0xc]'), ('0x6f39b7eb', '8bce', 'mov', 'ecx, esi'), ('0x6f39b7ed', '6a01', 'push', '1'), ('0x6f39b7ef', '83ec08', 'sub', 'esp, 8'), ('0x6f39b7f2', '660f6ec0', 'movd', 'xmm0, eax'), ('0x6f39b7f6', 'f30fe6c0', 'cvtdq2pd', 'xmm0, xmm0'), ('0x6f39b7fa', 'c7442404a69b443b', 'mov', 'dword ptr [esp + 4], 0x3b449ba6'), ('0x6f39b802', 'c1e81f', 'shr', 'eax, 0x1f'), ('0x6f39b805', 'f20f5804c5c017956f', 'addsd', 'xmm0, qword ptr [eax*8 + 0x6f9517c0]'), ('0x6f39b80e', '660f5ac0', 'cvtpd2ps', 'xmm0, xmm0'), ('0x6f39b812', 'f30f5905944e996f', 'mulss', 'xmm0, dword ptr [0x6f994e94]'), ('0x6f39b81a', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'), ('0x6f39b81f', '6a06', 'push', '6'), ('0x6f39b821', '57', 'push', 'edi'), ('0x6f39b822', '6a06', 'push', '6'), ('0x6f39b824', 'e87720d2ff', 'call', '0x6f0bd8a0'), ('0x6f39b829', '5f', 'pop', 'edi'), ('0x6f39b82a', '5e', 'pop', 'esi'), ('0x6f39b82b', '5d', 'pop', 'ebp'), ('0x6f39b82c', 'c20800', 'ret', '8')]), (1863038992, 1863039017, 'ret_cc7', 8, [('0x6f0bb810', '55', 'push', 'ebp'), ('0x6f0bb811', '8bec', 'mov', 'ebp, esp'), ('0x6f0bb813', '8b450c', 'mov', 'eax, dword ptr [ebp + 0xc]'), ('0x6f0bb816', '898124010000', 'mov', 'dword ptr [ecx + 0x124], eax'), ('0x6f0bb81c', '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'), ('0x6f0bb81f', '898128010000', 'mov', 'dword ptr [ecx + 0x128], eax'), ('0x6f0bb825', '5d', 'pop', 'ebp'), ('0x6f0bb826', 'c20800', 'ret', '8')]), (1863040528, 1863040580, 'ret_cc12', 17, [('0x6f0bbe10', '55', 'push', 'ebp'), ('0x6f0bbe11', '8bec', 'mov', 'ebp, esp'), ('0x6f0bbe13', '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'), ('0x6f0bbe16', '3b8168010000', 'cmp', 'eax, dword ptr [ecx + 0x168]'), ('0x6f0bbe1c', '7422', 'je', '0x6f0bbe40'), ('0x6f0bbe1e', '898168010000', 'mov', 'dword ptr [ecx + 0x168], eax'), ('0x6f0bbe24', '8b896c010000', 'mov', 'ecx, dword ptr [ecx + 0x16c]'), ('0x6f0bbe2a', '85c9', 'test', 'ecx, ecx'), ('0x6f0bbe2c', '7412', 'je', '0x6f0bbe40'), ('0x6f0bbe2e', '85c0', 'test', 'eax, eax'), ('0x6f0bbe30', '7409', 'je', '0x6f0bbe3b'), ('0x6f0bbe32', 'e8393c0000', 'call', '0x6f0bfa70'), ('0x6f0bbe37', '5d', 'pop', 'ebp'), ('0x6f0bbe38', 'c20400', 'ret', '4'), ('0x6f0bbe3b', 'e8903a0000', 'call', '0x6f0bf8d0'), ('0x6f0bbe40', '5d', 'pop', 'ebp'), ('0x6f0bbe41', 'c20400', 'ret', '4')]), (1863049984, 1863050030, 'ret_cc2', 15, [('0x6f0be300', '55', 'push', 'ebp'), ('0x6f0be301', '8bec', 'mov', 'ebp, esp'), ('0x6f0be303', '8b81cc010000', 'mov', 'eax, dword ptr [ecx + 0x1cc]'), ('0x6f0be309', '8b91d0010000', 'mov', 'edx, dword ptr [ecx + 0x1d0]'), ('0x6f0be30f', '0bd0', 'or', 'edx, eax'), ('0x6f0be311', '0b5508', 'or', 'edx, dword ptr [ebp + 8]'), ('0x6f0be314', '8991cc010000', 'mov', 'dword ptr [ecx + 0x1cc], edx'), ('0x6f0be31a', '33d0', 'xor', 'edx, eax'), ('0x6f0be31c', '740c', 'je', '0x6f0be32a'), ('0x6f0be31e', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f0be320', '895508', 'mov', 'dword ptr [ebp + 8], edx'), ('0x6f0be323', '5d', 'pop', 'ebp'), ('0x6f0be324', 'ffa0f4000000', 'jmp', 'dword ptr [eax + 0xf4]'), ('0x6f0be32a', '5d', 'pop', 'ebp'), ('0x6f0be32b', 'c20400', 'ret', '4')]), (1863041648, 1863041738, 'ret_cc6', 23, [('0x6f0bc270', '55', 'push', 'ebp'), ('0x6f0bc271', '8bec', 'mov', 'ebp, esp'), ('0x6f0bc273', 'f30f104d08', 'movss', 'xmm1, dword ptr [ebp + 8]'), ('0x6f0bc278', 'f30f109130010000', 'movss', 'xmm2, dword ptr [ecx + 0x130]'), ('0x6f0bc280', '0f2fca', 'comiss', 'xmm1, xmm2'), ('0x6f0bc283', 'f30f10450c', 'movss', 'xmm0, dword ptr [ebp + 0xc]'), ('0x6f0bc288', 'f30f118928010000', 'movss', 'dword ptr [ecx + 0x128], xmm1'), ('0x6f0bc290', 'f30f11812c010000', 'movss', 'dword ptr [ecx + 0x12c], xmm0'), ('0x6f0bc298', '7605', 'jbe', '0x6f0bc29f'), ('0x6f0bc29a', '0f28d9', 'movaps', 'xmm3, xmm1'), ('0x6f0bc29d', 'eb03', 'jmp', '0x6f0bc2a2'), ('0x6f0bc29f', '0f28da', 'movaps', 'xmm3, xmm2'), ('0x6f0bc2a2', '0f2fd8', 'comiss', 'xmm3, xmm0'), ('0x6f0bc2a5', '770d', 'ja', '0x6f0bc2b4'), ('0x6f0bc2a7', '0f2fca', 'comiss', 'xmm1, xmm2'), ('0x6f0bc2aa', '7605', 'jbe', '0x6f0bc2b1'), ('0x6f0bc2ac', '0f28c1', 'movaps', 'xmm0, xmm1'), ('0x6f0bc2af', 'eb03', 'jmp', '0x6f0bc2b4'), ('0x6f0bc2b1', '0f28c2', 'movaps', 'xmm0, xmm2'), ('0x6f0bc2b4', 'f30f118130010000', 'movss', 'dword ptr [ecx + 0x130], xmm0'), ('0x6f0bc2bc', 'c7812401000001000000', 'mov', 'dword ptr [ecx + 0x124], 1'), ('0x6f0bc2c6', '5d', 'pop', 'ebp'), ('0x6f0bc2c7', 'c20800', 'ret', '8')]), (1865477824, 1865477847, 'ret_cc9', 6, [('0x6f30eec0', 'b90d000000', 'mov', 'ecx, 0xd'), ('0x6f30eec5', 'e8e600d4ff', 'call', '0x6f04efb0'), ('0x6f30eeca', '8b4010', 'mov', 'eax, dword ptr [eax + 0x10]'), ('0x6f30eecd', '8b4008', 'mov', 'eax, dword ptr [eax + 8]'), ('0x6f30eed0', '8b80c00a0000', 'mov', 'eax, dword ptr [eax + 0xac0]'), ('0x6f30eed6', 'c3', 'ret', '')]), (1865475104, 1865475167, 'ret_cc1', 25, [('0x6f30e420', '53', 'push', 'ebx'), ('0x6f30e421', '56', 'push', 'esi'), ('0x6f30e422', '8bd9', 'mov', 'ebx, ecx'), ('0x6f30e424', 'b90d000000', 'mov', 'ecx, 0xd'), ('0x6f30e429', '57', 'push', 'edi'), ('0x6f30e42a', '8bfa', 'mov', 'edi, edx'), ('0x6f30e42c', 'e87f0bd4ff', 'call', '0x6f04efb0'), ('0x6f30e431', '8b4010', 'mov', 'eax, dword ptr [eax + 0x10]'), ('0x6f30e434', '8b7008', 'mov', 'esi, dword ptr [eax + 8]'), ('0x6f30e437', '85f6', 'test', 'esi, esi'), ('0x6f30e439', '7414', 'je', '0x6f30e44f'), ('0x6f30e43b', '8b86b4220000', 'mov', 'eax, dword ptr [esi + 0x22b4]'), ('0x6f30e441', '8903', 'mov', 'dword ptr [ebx], eax'), ('0x6f30e443', '8b86b8220000', 'mov', 'eax, dword ptr [esi + 0x22b8]'), ('0x6f30e449', '8907', 'mov', 'dword ptr [edi], eax'), ('0x6f30e44b', '5f', 'pop', 'edi'), ('0x6f30e44c', '5e', 'pop', 'esi'), ('0x6f30e44d', '5b', 'pop', 'ebx'), ('0x6f30e44e', 'c3', 'ret', ''), ('0x6f30e44f', 'c70300000000', 'mov', 'dword ptr [ebx], 0'), ('0x6f30e455', 'c70701000000', 'mov', 'dword ptr [edi], 1'), ('0x6f30e45b', '5f', 'pop', 'edi'), ('0x6f30e45c', '5e', 'pop', 'esi'), ('0x6f30e45d', '5b', 'pop', 'ebx'), ('0x6f30e45e', 'c3', 'ret', '')]), (1865766432, 1865766452, 'ret_cc12', 7, [('0x6f355620', '8b81c8030000', 'mov', 'eax, dword ptr [ecx + 0x3c8]'), ('0x6f355626', '85c0', 'test', 'eax, eax'), ('0x6f355628', '7407', 'je', '0x6f355631'), ('0x6f35562a', '8b805c010000', 'mov', 'eax, dword ptr [eax + 0x15c]'), ('0x6f355630', 'c3', 'ret', ''), ('0x6f355631', '33c0', 'xor', 'eax, eax'), ('0x6f355633', 'c3', 'ret', '')]), (1863094224, 1863094256, 'ret_cc16', 17, [('0x6f0c8fd0', '55', 'push', 'ebp'), ('0x6f0c8fd1', '8bec', 'mov', 'ebp, esp'), ('0x6f0c8fd3', '51', 'push', 'ecx'), ('0x6f0c8fd4', '8d45fc', 'lea', 'eax, [ebp - 4]'), ('0x6f0c8fd7', '50', 'push', 'eax'), ('0x6f0c8fd8', '6a00', 'push', '0'), ('0x6f0c8fda', 'e811cfffff', 'call', '0x6f0c5ef0'), ('0x6f0c8fdf', '85c0', 'test', 'eax, eax'), ('0x6f0c8fe1', '7407', 'je', '0x6f0c8fea'), ('0x6f0c8fe3', '8b4018', 'mov', 'eax, dword ptr [eax + 0x18]'), ('0x6f0c8fe6', '8be5', 'mov', 'esp, ebp'), ('0x6f0c8fe8', '5d', 'pop', 'ebp'), ('0x6f0c8fe9', 'c3', 'ret', ''), ('0x6f0c8fea', '33c0', 'xor', 'eax, eax'), ('0x6f0c8fec', '8be5', 'mov', 'esp, ebp'), ('0x6f0c8fee', '5d', 'pop', 'ebp'), ('0x6f0c8fef', 'c3', 'ret', '')]), (1863094000, 1863094032, 'ret_seamless_prologue', 17, [('0x6f0c8ef0', '55', 'push', 'ebp'), ('0x6f0c8ef1', '8bec', 'mov', 'ebp, esp'), ('0x6f0c8ef3', '51', 'push', 'ecx'), ('0x6f0c8ef4', '8d45fc', 'lea', 'eax, [ebp - 4]'), ('0x6f0c8ef7', '50', 'push', 'eax'), ('0x6f0c8ef8', '6a00', 'push', '0'), ('0x6f0c8efa', 'e851cfffff', 'call', '0x6f0c5e50'), ('0x6f0c8eff', '85c0', 'test', 'eax, eax'), ('0x6f0c8f01', '7407', 'je', '0x6f0c8f0a'), ('0x6f0c8f03', '8b4018', 'mov', 'eax, dword ptr [eax + 0x18]'), ('0x6f0c8f06', '8be5', 'mov', 'esp, ebp'), ('0x6f0c8f08', '5d', 'pop', 'ebp'), ('0x6f0c8f09', 'c3', 'ret', ''), ('0x6f0c8f0a', '33c0', 'xor', 'eax, eax'), ('0x6f0c8f0c', '8be5', 'mov', 'esp, ebp'), ('0x6f0c8f0e', '5d', 'pop', 'ebp'), ('0x6f0c8f0f', 'c3', 'ret', '')]), (1862922048, 1862922080, 'ret_seamless_prologue', 17, [('0x6f09ef40', '55', 'push', 'ebp'), ('0x6f09ef41', '8bec', 'mov', 'ebp, esp'), ('0x6f09ef43', '51', 'push', 'ecx'), ('0x6f09ef44', '8d45fc', 'lea', 'eax, [ebp - 4]'), ('0x6f09ef47', '50', 'push', 'eax'), ('0x6f09ef48', '6a00', 'push', '0'), ('0x6f09ef4a', 'e8b1000000', 'call', '0x6f09f000'), ('0x6f09ef4f', '85c0', 'test', 'eax, eax'), ('0x6f09ef51', '7407', 'je', '0x6f09ef5a'), ('0x6f09ef53', '8b4018', 'mov', 'eax, dword ptr [eax + 0x18]'), ('0x6f09ef56', '8be5', 'mov', 'esp, ebp'), ('0x6f09ef58', '5d', 'pop', 'ebp'), ('0x6f09ef59', 'c3', 'ret', ''), ('0x6f09ef5a', '33c0', 'xor', 'eax, eax'), ('0x6f09ef5c', '8be5', 'mov', 'esp, ebp'), ('0x6f09ef5e', '5d', 'pop', 'ebp'), ('0x6f09ef5f', 'c3', 'ret', '')]), (1863030352, 1863030360, 'ret_cc8', 2, [('0x6f0b9650', 'b801000000', 'mov', 'eax, 1'), ('0x6f0b9655', 'c20800', 'ret', '8')]), (1863052128, 1863052180, 'jmp_tail_cc12', 19, [('0x6f0beb60', '56', 'push', 'esi'), ('0x6f0beb61', '6a02', 'push', '2'), ('0x6f0beb63', '8bf1', 'mov', 'esi, ecx'), ('0x6f0beb65', 'e8f6f7ffff', 'call', '0x6f0be360'), ('0x6f0beb6a', '85c0', 'test', 'eax, eax'), ('0x6f0beb6c', '741e', 'je', '0x6f0beb8c'), ('0x6f0beb6e', '6a02', 'push', '2'), ('0x6f0beb70', '8bce', 'mov', 'ecx, esi'), ('0x6f0beb72', 'e879070000', 'call', '0x6f0bf2f0'), ('0x6f0beb77', '3935989dbb6f', 'cmp', 'dword ptr [0x6fbb9d98], esi'), ('0x6f0beb7d', '750d', 'jne', '0x6f0beb8c'), ('0x6f0beb7f', '6a00', 'push', '0'), ('0x6f0beb81', '6a00', 'push', '0'), ('0x6f0beb83', '6a00', 'push', '0'), ('0x6f0beb85', '8bce', 'mov', 'ecx, esi'), ('0x6f0beb87', 'e814e1fdff', 'call', '0x6f09cca0'), ('0x6f0beb8c', '8bce', 'mov', 'ecx, esi'), ('0x6f0beb8e', '5e', 'pop', 'esi'), ('0x6f0beb8f', 'e9ac49feff', 'jmp', '0x6f0a3540')]), (1862922240, 1862922389, 'ret_cc11', 60, [('0x6f09f000', '55', 'push', 'ebp'), ('0x6f09f001', '8bec', 'mov', 'ebp, esp'), ('0x6f09f003', '51', 'push', 'ecx'), ('0x6f09f004', '56', 'push', 'esi'), ('0x6f09f005', '57', 'push', 'edi'), ('0x6f09f006', '8b7d0c', 'mov', 'edi, dword ptr [ebp + 0xc]'), ('0x6f09f009', '8bf2', 'mov', 'esi, edx'), ('0x6f09f00b', '894dfc', 'mov', 'dword ptr [ebp - 4], ecx'), ('0x6f09f00e', 'c70701000000', 'mov', 'dword ptr [edi], 1'), ('0x6f09f014', 'a1ac9ebb6f', 'mov', 'eax, dword ptr [0x6fbb9eac]'), ('0x6f09f019', '83f8ff', 'cmp', 'eax, -1'), ('0x6f09f01c', '7422', 'je', '0x6f09f040'), ('0x6f09f01e', '23c6', 'and', 'eax, esi'), ('0x6f09f020', '8d0c40', 'lea', 'ecx, [eax + eax*2]'), ('0x6f09f023', 'a1a49ebb6f', 'mov', 'eax, dword ptr [0x6fbb9ea4]'), ('0x6f09f028', '8d1488', 'lea', 'edx, [eax + ecx*4]'), ('0x6f09f02b', '8b4a08', 'mov', 'ecx, dword ptr [edx + 8]'), ('0x6f09f02e', '85c9', 'test', 'ecx, ecx'), ('0x6f09f030', '7e0e', 'jle', '0x6f09f040'), ('0x6f09f032', '3931', 'cmp', 'dword ptr [ecx], esi'), ('0x6f09f034', '7429', 'je', '0x6f09f05f'), ('0x6f09f036', '8b02', 'mov', 'eax, dword ptr [edx]'), ('0x6f09f038', '8b4c0804', 'mov', 'ecx, dword ptr [eax + ecx + 4]'), ('0x6f09f03c', '85c9', 'test', 'ecx, ecx'), ('0x6f09f03e', '7ff2', 'jg', '0x6f09f032'), ('0x6f09f040', '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'), ('0x6f09f044', 'c70700000000', 'mov', 'dword ptr [edi], 0'), ('0x6f09f04a', '743f', 'je', '0x6f09f08b'), ('0x6f09f04c', '6a00', 'push', '0'), ('0x6f09f04e', '6a00', 'push', '0'), ('0x6f09f050', '56', 'push', 'esi'), ('0x6f09f051', 'b9889ebb6f', 'mov', 'ecx, 0x6fbb9e88'), ('0x6f09f056', 'e8150a0000', 'call', '0x6f09fa70'), ('0x6f09f05b', '8bc8', 'mov', 'ecx, eax'), ('0x6f09f05d', '8931', 'mov', 'dword ptr [ecx], esi'), ('0x6f09f05f', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f09f062', '8d7118', 'lea', 'esi, [ecx + 0x18]'), ('0x6f09f065', '8bce', 'mov', 'ecx, esi'), ('0x6f09f067', 'e864110000', 'call', '0x6f0a01d0'), ('0x6f09f06c', '85c0', 'test', 'eax, eax'), ('0x6f09f06e', '751d', 'jne', '0x6f09f08d'), ('0x6f09f070', '8907', 'mov', 'dword ptr [edi], eax'), ('0x6f09f072', '394508', 'cmp', 'dword ptr [ebp + 8], eax'), ('0x6f09f075', '7416', 'je', '0x6f09f08d'), ('0x6f09f077', '50', 'push', 'eax'), ('0x6f09f078', '50', 'push', 'eax'), ('0x6f09f079', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f09f07c', '8bce', 'mov', 'ecx, esi'), ('0x6f09f07e', 'e8dd0e0000', 'call', '0x6f09ff60'), ('0x6f09f083', '5f', 'pop', 'edi'), ('0x6f09f084', '5e', 'pop', 'esi'), ('0x6f09f085', '8be5', 'mov', 'esp, ebp'), ('0x6f09f087', '5d', 'pop', 'ebp'), ('0x6f09f088', 'c20800', 'ret', '8'), ('0x6f09f08b', '33c0', 'xor', 'eax, eax'), ('0x6f09f08d', '5f', 'pop', 'edi'), ('0x6f09f08e', '5e', 'pop', 'esi'), ('0x6f09f08f', '8be5', 'mov', 'esp, ebp'), ('0x6f09f091', '5d', 'pop', 'ebp'), ('0x6f09f092', 'c20800', 'ret', '8')]), (1863081712, 1863081861, 'ret_cc11', 60, [('0x6f0c5ef0', '55', 'push', 'ebp'), ('0x6f0c5ef1', '8bec', 'mov', 'ebp, esp'), ('0x6f0c5ef3', '51', 'push', 'ecx'), ('0x6f0c5ef4', '56', 'push', 'esi'), ('0x6f0c5ef5', '57', 'push', 'edi'), ('0x6f0c5ef6', '8b7d0c', 'mov', 'edi, dword ptr [ebp + 0xc]'), ('0x6f0c5ef9', '8bf2', 'mov', 'esi, edx'), ('0x6f0c5efb', '894dfc', 'mov', 'dword ptr [ebp - 4], ecx'), ('0x6f0c5efe', 'c70701000000', 'mov', 'dword ptr [edi], 1'), ('0x6f0c5f04', 'a110a1bb6f', 'mov', 'eax, dword ptr [0x6fbba110]'), ('0x6f0c5f09', '83f8ff', 'cmp', 'eax, -1'), ('0x6f0c5f0c', '7422', 'je', '0x6f0c5f30'), ('0x6f0c5f0e', '23c6', 'and', 'eax, esi'), ('0x6f0c5f10', '8d0c40', 'lea', 'ecx, [eax + eax*2]'), ('0x6f0c5f13', 'a108a1bb6f', 'mov', 'eax, dword ptr [0x6fbba108]'), ('0x6f0c5f18', '8d1488', 'lea', 'edx, [eax + ecx*4]'), ('0x6f0c5f1b', '8b4a08', 'mov', 'ecx, dword ptr [edx + 8]'), ('0x6f0c5f1e', '85c9', 'test', 'ecx, ecx'), ('0x6f0c5f20', '7e0e', 'jle', '0x6f0c5f30'), ('0x6f0c5f22', '3931', 'cmp', 'dword ptr [ecx], esi'), ('0x6f0c5f24', '7429', 'je', '0x6f0c5f4f'), ('0x6f0c5f26', '8b02', 'mov', 'eax, dword ptr [edx]'), ('0x6f0c5f28', '8b4c0804', 'mov', 'ecx, dword ptr [eax + ecx + 4]'), ('0x6f0c5f2c', '85c9', 'test', 'ecx, ecx'), ('0x6f0c5f2e', '7ff2', 'jg', '0x6f0c5f22'), ('0x6f0c5f30', '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'), ('0x6f0c5f34', 'c70700000000', 'mov', 'dword ptr [edi], 0'), ('0x6f0c5f3a', '743f', 'je', '0x6f0c5f7b'), ('0x6f0c5f3c', '6a00', 'push', '0'), ('0x6f0c5f3e', '6a00', 'push', '0'), ('0x6f0c5f40', '56', 'push', 'esi'), ('0x6f0c5f41', 'b9eca0bb6f', 'mov', 'ecx, 0x6fbba0ec'), ('0x6f0c5f46', 'e875120000', 'call', '0x6f0c71c0'), ('0x6f0c5f4b', '8bc8', 'mov', 'ecx, eax'), ('0x6f0c5f4d', '8931', 'mov', 'dword ptr [ecx], esi'), ('0x6f0c5f4f', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f0c5f52', '8d7118', 'lea', 'esi, [ecx + 0x18]'), ('0x6f0c5f55', '8bce', 'mov', 'ecx, esi'), ('0x6f0c5f57', 'e804220000', 'call', '0x6f0c8160'), ('0x6f0c5f5c', '85c0', 'test', 'eax, eax'), ('0x6f0c5f5e', '751d', 'jne', '0x6f0c5f7d'), ('0x6f0c5f60', '8907', 'mov', 'dword ptr [edi], eax'), ('0x6f0c5f62', '394508', 'cmp', 'dword ptr [ebp + 8], eax'), ('0x6f0c5f65', '7416', 'je', '0x6f0c5f7d'), ('0x6f0c5f67', '50', 'push', 'eax'), ('0x6f0c5f68', '50', 'push', 'eax'), ('0x6f0c5f69', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f0c5f6c', '8bce', 'mov', 'ecx, esi'), ('0x6f0c5f6e', 'e87d1c0000', 'call', '0x6f0c7bf0'), ('0x6f0c5f73', '5f', 'pop', 'edi'), ('0x6f0c5f74', '5e', 'pop', 'esi'), ('0x6f0c5f75', '8be5', 'mov', 'esp, ebp'), ('0x6f0c5f77', '5d', 'pop', 'ebp'), ('0x6f0c5f78', 'c20800', 'ret', '8'), ('0x6f0c5f7b', '33c0', 'xor', 'eax, eax'), ('0x6f0c5f7d', '5f', 'pop', 'edi'), ('0x6f0c5f7e', '5e', 'pop', 'esi'), ('0x6f0c5f7f', '8be5', 'mov', 'esp, ebp'), ('0x6f0c5f81', '5d', 'pop', 'ebp'), ('0x6f0c5f82', 'c20800', 'ret', '8')]), (1863081552, 1863081701, 'ret_cc11', 60, [('0x6f0c5e50', '55', 'push', 'ebp'), ('0x6f0c5e51', '8bec', 'mov', 'ebp, esp'), ('0x6f0c5e53', '51', 'push', 'ecx'), ('0x6f0c5e54', '56', 'push', 'esi'), ('0x6f0c5e55', '57', 'push', 'edi'), ('0x6f0c5e56', '8b7d0c', 'mov', 'edi, dword ptr [ebp + 0xc]'), ('0x6f0c5e59', '8bf2', 'mov', 'esi, edx'), ('0x6f0c5e5b', '894dfc', 'mov', 'dword ptr [ebp - 4], ecx'), ('0x6f0c5e5e', 'c70701000000', 'mov', 'dword ptr [edi], 1'), ('0x6f0c5e64', 'a110a1bb6f', 'mov', 'eax, dword ptr [0x6fbba110]'), ('0x6f0c5e69', '83f8ff', 'cmp', 'eax, -1'), ('0x6f0c5e6c', '7422', 'je', '0x6f0c5e90'), ('0x6f0c5e6e', '23c6', 'and', 'eax, esi'), ('0x6f0c5e70', '8d0c40', 'lea', 'ecx, [eax + eax*2]'), ('0x6f0c5e73', 'a108a1bb6f', 'mov', 'eax, dword ptr [0x6fbba108]'), ('0x6f0c5e78', '8d1488', 'lea', 'edx, [eax + ecx*4]'), ('0x6f0c5e7b', '8b4a08', 'mov', 'ecx, dword ptr [edx + 8]'), ('0x6f0c5e7e', '85c9', 'test', 'ecx, ecx'), ('0x6f0c5e80', '7e0e', 'jle', '0x6f0c5e90'), ('0x6f0c5e82', '3931', 'cmp', 'dword ptr [ecx], esi'), ('0x6f0c5e84', '7429', 'je', '0x6f0c5eaf'), ('0x6f0c5e86', '8b02', 'mov', 'eax, dword ptr [edx]'), ('0x6f0c5e88', '8b4c0804', 'mov', 'ecx, dword ptr [eax + ecx + 4]'), ('0x6f0c5e8c', '85c9', 'test', 'ecx, ecx'), ('0x6f0c5e8e', '7ff2', 'jg', '0x6f0c5e82'), ('0x6f0c5e90', '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'), ('0x6f0c5e94', 'c70700000000', 'mov', 'dword ptr [edi], 0'), ('0x6f0c5e9a', '743f', 'je', '0x6f0c5edb'), ('0x6f0c5e9c', '6a00', 'push', '0'), ('0x6f0c5e9e', '6a00', 'push', '0'), ('0x6f0c5ea0', '56', 'push', 'esi'), ('0x6f0c5ea1', 'b9eca0bb6f', 'mov', 'ecx, 0x6fbba0ec'), ('0x6f0c5ea6', 'e815130000', 'call', '0x6f0c71c0'), ('0x6f0c5eab', '8bc8', 'mov', 'ecx, eax'), ('0x6f0c5ead', '8931', 'mov', 'dword ptr [ecx], esi'), ('0x6f0c5eaf', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f0c5eb2', '8d7168', 'lea', 'esi, [ecx + 0x68]'), ('0x6f0c5eb5', '8bce', 'mov', 'ecx, esi'), ('0x6f0c5eb7', 'e824220000', 'call', '0x6f0c80e0'), ('0x6f0c5ebc', '85c0', 'test', 'eax, eax'), ('0x6f0c5ebe', '751d', 'jne', '0x6f0c5edd'), ('0x6f0c5ec0', '8907', 'mov', 'dword ptr [edi], eax'), ('0x6f0c5ec2', '394508', 'cmp', 'dword ptr [ebp + 8], eax'), ('0x6f0c5ec5', '7416', 'je', '0x6f0c5edd'), ('0x6f0c5ec7', '50', 'push', 'eax'), ('0x6f0c5ec8', '50', 'push', 'eax'), ('0x6f0c5ec9', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f0c5ecc', '8bce', 'mov', 'ecx, esi'), ('0x6f0c5ece', 'e85d1c0000', 'call', '0x6f0c7b30'), ('0x6f0c5ed3', '5f', 'pop', 'edi'), ('0x6f0c5ed4', '5e', 'pop', 'esi'), ('0x6f0c5ed5', '8be5', 'mov', 'esp, ebp'), ('0x6f0c5ed7', '5d', 'pop', 'ebp'), ('0x6f0c5ed8', 'c20800', 'ret', '8'), ('0x6f0c5edb', '33c0', 'xor', 'eax, eax'), ('0x6f0c5edd', '5f', 'pop', 'edi'), ('0x6f0c5ede', '5e', 'pop', 'esi'), ('0x6f0c5edf', '8be5', 'mov', 'esp, ebp'), ('0x6f0c5ee1', '5d', 'pop', 'ebp'), ('0x6f0c5ee2', 'c20800', 'ret', '8')])]
for (_nm, _en, _kd, _n, _sq) in SMALLB:
    _s5, _e5, _k5, _ = walk(_nm)
    ck("E5.%x_ext" % _nm, _e5 == _en and _k5 == _kd and len(_s5) == _n, "%s %d 条" % (_kd, _n))
    ck("E5.%x_seq" % _nm, [tuple(x) for x in _s5] == [tuple(x) for x in _sq], "SEQ %d" % _n)
# 三查找体＝同模板实例（全部 0x 记法地址/位移操作数掩码后指令级归一恒等·原始差异位表另钉）
def _norm_ops(ops):
    return " ".join("A" if tok.startswith("0x") else tok
                    for tok in ops.replace(",", " ").replace("[", " ").replace("]", " ").replace("+", " ").replace("*", " ").split())


_fin = []
_wr = []
for _en in (0x6F09EF40, 0x6F0C8FD0, 0x6F0C8EF0):
    _s5, _e5, _k5, _ = walk(_en)
    _fin.append([(mn, _norm_ops(ops)) for (a, hx, mn, ops) in _s5])
    _wr.append(_s5)
ck("E5.finder_twin", _fin[0] == _fin[1] == _fin[2] and len(_fin[0]) == 17, "三查找包装体指令级归一恒等 17/17")
_dfw = [[i for i in range(17) if _wr[0][i][3] != _wr[j][i][3]] for j in (1, 2)]
ck("E5.finder_wrap_diff", _dfw == [[6, 8], [6, 8]], "包装体原始操作数差异位（对 0x6f09ef40·指令下标表＝call 内层靶＋je 绝对靶）")
_tg3 = []
_raw3 = []
for _en in (0x6F09F000, 0x6F0C5EF0, 0x6F0C5E50):
    _s5, _e5, _k5, _ = walk(_en)
    _tg3.append([(mn, _norm_ops(ops)) for (a, hx, mn, ops) in _s5])
    _raw3.append([ops for (a, hx, mn, ops) in _s5])
ck("E5.finder_inner_twin", _tg3[0] == _tg3[1] == _tg3[2] and len(_tg3[0]) == 60, "三查找内层体指令级归一恒等 60/60（同模板实例）")
_s5, _e5, _k5, _ = walk(0x6F09F000)
_addrs0 = [a for (a, hx, mn, ops) in _s5]
_calc = [[i for i in range(60) if _raw3[0][i] != _raw3[j][i]] for j in (1, 2)]
ck("E5.finder_diff_sites", _calc == [[9, 11, 14, 18, 20, 24, 27, 31, 32, 38, 40, 43, 48], [9, 11, 14, 18, 20, 24, 27, 31, 32, 36, 38, 40, 43, 48]] and [[_addrs0[i] for i in _row] for _row in _calc] == [['0x6f09f014', '0x6f09f01c', '0x6f09f023', '0x6f09f030', '0x6f09f034', '0x6f09f03e', '0x6f09f04a', '0x6f09f051', '0x6f09f056', '0x6f09f067', '0x6f09f06e', '0x6f09f075', '0x6f09f07e'], ['0x6f09f014', '0x6f09f01c', '0x6f09f023', '0x6f09f030', '0x6f09f034', '0x6f09f03e', '0x6f09f04a', '0x6f09f051', '0x6f09f056', '0x6f09f062', '0x6f09f067', '0x6f09f06e', '0x6f09f075', '0x6f09f07e']],
   "内层体原始操作数差异位（对 0x6f09f000）：次体 %d 处·三体 %d 处" % (len(_calc[0]), len(_calc[1])))

# ============ E6 ② 0x6f3bae40 own-body 全钉＋既档零漂移 join（机读语义＝回放速度倍率标签刷新体） ============
B = 0x6F3BAE40
seqB, endB, kindB, _ = walk(B)
_dB = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seqB}
ck("E6.ext", endB == 0x6F3BAEB3 and kindB == "ret_cc13" and len(seqB) == 41 and endB - B == 115, "ext 115B/41 ret_cc13")
ck("E6.seq", [tuple(x) for x in seqB] == [tuple(x) for x in [('0x6f3bae40', '55', 'push', 'ebp'), ('0x6f3bae41', '8bec', 'mov', 'ebp, esp'), ('0x6f3bae43', '83ec2c', 'sub', 'esp, 0x2c'), ('0x6f3bae46', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f3bae4b', '33c5', 'xor', 'eax, ebp'), ('0x6f3bae4d', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'), ('0x6f3bae50', '56', 'push', 'esi'), ('0x6f3bae51', '8bf1', 'mov', 'esi, ecx'), ('0x6f3bae53', '8d55d4', 'lea', 'edx, [ebp - 0x2c]'), ('0x6f3bae56', '8d4dd8', 'lea', 'ecx, [ebp - 0x28]'), ('0x6f3bae59', 'e8c235f5ff', 'call', '0x6f30e420'), ('0x6f3bae5e', '8b45d4', 'mov', 'eax, dword ptr [ebp - 0x2c]'), ('0x6f3bae61', '83f801', 'cmp', 'eax, 1'), ('0x6f3bae64', '7518', 'jne', '0x6f3bae7e'), ('0x6f3bae66', 'ff75d8', 'push', 'dword ptr [ebp - 0x28]'), ('0x6f3bae69', '8d45dc', 'lea', 'eax, [ebp - 0x24]'), ('0x6f3bae6c', '68a83d996f', 'push', '0x6f993da8'), ('0x6f3bae71', '6a20', 'push', '0x20'), ('0x6f3bae73', '50', 'push', 'eax'), ('0x6f3bae74', 'e85b57d6ff', 'call', '0x6f1205d4'), ('0x6f3bae79', '83c410', 'add', 'esp, 0x10'), ('0x6f3bae7c', 'eb17', 'jmp', '0x6f3bae95'), ('0x6f3bae7e', '50', 'push', 'eax'), ('0x6f3bae7f', 'ff75d8', 'push', 'dword ptr [ebp - 0x28]'), ('0x6f3bae82', '8d45dc', 'lea', 'eax, [ebp - 0x24]'), ('0x6f3bae85', '68ac3d996f', 'push', '0x6f993dac'), ('0x6f3bae8a', '6a20', 'push', '0x20'), ('0x6f3bae8c', '50', 'push', 'eax'), ('0x6f3bae8d', 'e84257d6ff', 'call', '0x6f1205d4'), ('0x6f3bae92', '83c414', 'add', 'esp, 0x14'), ('0x6f3bae95', '8b8e54010000', 'mov', 'ecx, dword ptr [esi + 0x154]'), ('0x6f3bae9b', '8d45dc', 'lea', 'eax, [ebp - 0x24]'), ('0x6f3bae9e', '50', 'push', 'eax'), ('0x6f3bae9f', 'e87c61d0ff', 'call', '0x6f0c1020'), ('0x6f3baea4', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'), ('0x6f3baea7', '33cd', 'xor', 'ecx, ebp'), ('0x6f3baea9', '5e', 'pop', 'esi'), ('0x6f3baeaa', 'e876623b00', 'call', '0x6f771125'), ('0x6f3baeaf', '8be5', 'mov', 'esp, ebp'), ('0x6f3baeb1', '5d', 'pop', 'ebp'), ('0x6f3baeb2', 'c3', 'ret', '')]], "SEQ 41 全钉")
_okB, _covB = contiguity(seqB, B)
ck("E6.contig", _okB and _covB == 115, "线性解码首尾相接")
_shaB = hashlib.sha256(raw(B, 115)).hexdigest()
ck("E6.sha", _shaB == "e59d61e51fb232b4209dce076ebccff0842c7951e3eef5cf6a38090996f0ef8c", "体字节 sha256（e246ab 既档值）")
_ccB = 0
while raw(endB + _ccB, 1) == b"\xcc":
    _ccB += 1
ck("E6.pad", _ccB == 13, "尾垫 cc13")
_cB = census(B)
ck("E6.census", _cB == [(0x6F3535A1, "E8"), (0x6F353601, "E8"), (0x6F397A48, "E8")], "census E8 恰 3 {加/减速观察者各 1＋slot9 站 1}·E9 零")
ck("E6.dword", find_dword_refs(B) == [], "dword 零＝非 vt 成员")
SEM_B = [('cookie_load', '0x6f3bae46', 'eax, dword ptr [0x6fb6a774]'), ('cookie_store', '0x6f3bae4d', 'dword ptr [ebp - 4], eax'), ('this', '0x6f3bae51', 'esi, ecx'), ('out_den', '0x6f3bae53', 'edx, [ebp - 0x2c]'), ('out_num', '0x6f3bae56', 'ecx, [ebp - 0x28]'), ('read', '0x6f3bae59', '0x6f30e420'), ('den', '0x6f3bae5e', 'eax, dword ptr [ebp - 0x2c]'), ('cmp1', '0x6f3bae61', 'eax, 1'), ('jne', '0x6f3bae64', '0x6f3bae7e'), ('a_num', '0x6f3bae66', 'dword ptr [ebp - 0x28]'), ('a_buf', '0x6f3bae69', 'eax, [ebp - 0x24]'), ('a_fmt', '0x6f3bae6c', '0x6f993da8'), ('a_cap', '0x6f3bae71', '0x20'), ('a_ptr', '0x6f3bae73', 'eax'), ('a_fmtcall', '0x6f3bae74', '0x6f1205d4'), ('b_den', '0x6f3bae7e', 'eax'), ('b_num', '0x6f3bae7f', 'dword ptr [ebp - 0x28]'), ('b_buf', '0x6f3bae82', 'eax, [ebp - 0x24]'), ('b_fmt', '0x6f3bae85', '0x6f993dac'), ('b_cap', '0x6f3bae8a', '0x20'), ('b_ptr', '0x6f3bae8c', 'eax'), ('b_fmtcall', '0x6f3bae8d', '0x6f1205d4'), ('t_frame', '0x6f3bae95', 'ecx, dword ptr [esi + 0x154]'), ('t_buf', '0x6f3bae9b', 'eax, [ebp - 0x24]'), ('t_push', '0x6f3bae9e', 'eax'), ('t_settext', '0x6f3bae9f', '0x6f0c1020'), ('t_cookie', '0x6f3baeaa', '0x6f771125'), ('ret', '0x6f3baeb2', '')]
for (_nm, _ad, _ops) in SEM_B:
    _r = _dB.get(int(_ad, 16))
    ck("E6." + _nm, _r is not None and _r[3] == _ops, "%s %s" % (_ad, _ops))
# 既档 join：e246ab 探针行（X_3bae40／X_3be5c0）机读解析对拍
import ast
import re
_src = (_blob("evidence/parsers/probe_e246ab_armseq_ev.py") or b"").decode("utf-8", "replace")


def _row(tag):
    m = re.search(r"\('%s', (\d+), (\d+), (\d+), '([0-9a-f]{64})', (\d+), (\[[^\]]*\])," % tag, _src)
    if not m:
        return None
    return (int(m.group(1)), int(m.group(2)), int(m.group(3)), m.group(4), int(m.group(5)), ast.literal_eval(m.group(6)))


_callsB = [(int(a, 16), int(ops, 16)) for (a, hx, mn, ops) in seqB if mn == "call" and ops.startswith("0x")]
_rB = _row("X_3bae40")
ck("E6.join_e246ab", _rB == (B, endB, 41, _shaB, 13, _callsB), "e246ab S12 行＝本探针机读逐项恒等（起/止/条数/sha/垫/call 站表）")
_sC, _eC, _kC, _ = walk(0x6F3BE5C0)
_ccC = 0
while raw(_eC + _ccC, 1) == b"\xcc":
    _ccC += 1
_callsC = [(int(a, 16), int(ops, 16)) for (a, hx, mn, ops) in _sC if mn == "call" and ops.startswith("0x")]
_rC = _row("X_3be5c0")
ck("E6.join_e246ab_be5c0", _rC == (0x6F3BE5C0, _eC, len(_sC), hashlib.sha256(raw(0x6F3BE5C0, _eC - 0x6F3BE5C0)).hexdigest(), _ccC, _callsC)
   and len(_sC) == 147, "e246ab X_3be5c0 行恒等（12 槽表重填体 147 条）")
_srcW = (_blob("evidence/parsers/probe_e246w_armhosts_ev.py") or b"").decode("utf-8", "replace")
_stW = set()
for _tg in ("B_10_E8", "B_11_E8"):
    m = re.search(r"%s = (\[[^\]]*\])" % _tg, _srcW)
    if m:
        _stW |= {int(s, 16) for (s, t) in ast.literal_eval(m.group(1)) if int(t, 16) == B}
ck("E6.join_e246w", _stW == {0x6F3535A1, 0x6F353601} and _stW <= {a for (a, _k) in _cB}, "e246w B_10/B_11 站表＝本 census 加/减速观察者两站")

# ============ E7 RTTI 继承链与 vtable 槽表（R511 CControl slot9 错接勘正机读） ============
_nm, _bs = rtti_bases(0x6F993B34)
ck("E7.rtti", _nm == ".?AVCReplayPanel@@" and [b[0] for b in _bs] == ['.?AVCReplayPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'] and [b[1] for b in _bs] == [0, 0, 0, 292, 292], "CReplayPanel 基类链（含位移）")
_rp = vt_slots(0x6F993B34)
_sb = vt_slots(0x6F95C8A4)
ck("E7.rp_vt", [hex(v) for v in _rp] == ['0x6f0b99c0', '0x6f0bd240', '0x6f38b0d0', '0x6f0bd920', '0x6f0bce10', '0x6f0b9fa0', '0x6f0bce40', '0x6f0bcdf0', '0x6f0b9740', '0x6f397660', '0x6f0ba1a0', '0x6f0b9b40', '0x6f0b9ad0', '0x6f0b9b80', '0x6f0b9b50', '0x6f0b9950', '0x6f0b9a60', '0x6f0b9ae0', '0x6f0b9af0', '0x6f0b9b00', '0x6f0b9b10', '0x6f0b9b20', '0x6f0b9b30', '0x6f0b9a70', '0x6f0b9aa0', '0x6f0b96b0', '0x6f0ba100'] and len(_rp) == 27, "CReplayPanel vtable 27 槽全钉")
ck("E7.sf_name", rtti_bases(0x6F95C8A4)[0] == ".?AVCSimpleFrame@@", "CSimpleFrame 基表身份")
ck("E7.sf_vt", [hex(v) for v in _sb] == ['0x6f0b99c0', '0x6f0bd240', '0x6f0b9250', '0x6f0bd920', '0x6f0bce10', '0x6f0b9fa0', '0x6f0bce40', '0x6f0bcdf0', '0x6f0b9740', '0x6f0b9650', '0x6f0ba1a0', '0x6f0b9b40', '0x6f0b9ad0', '0x6f0b9b80', '0x6f0b9b50', '0x6f0b9950', '0x6f0b9a60', '0x6f0b9ae0', '0x6f0b9af0', '0x6f0b9b00', '0x6f0b9b10', '0x6f0b9b20', '0x6f0b9b30', '0x6f0b9a70', '0x6f0b9aa0', '0x6f0b96b0', '0x6f0ba100'] and len(_sb) == 27, "CSimpleFrame vtable 27 槽全钉")
_diff = [i for i in range(27) if _rp[i] != _sb[i]]
ck("E7.override", _diff == [2, 9] and _rp[9] == 0x6F397660 and u32(0x6F993B58) == 0x6F397660, "对基表仅覆写 slot2（删除析构）/slot9（本体）")
ck("E7.sf_slot9", raw(0x6F0B9650, 8).hex() == "b801000000c20800" and _sb[9] == 0x6F0B9650, "CSimpleFrame::slot9 缺省＝mov eax,1; ret 8")
_nm2, _bs2 = rtti_bases(0x6F95CBF4)
_ct = vt_slots(0x6F95CBF4)
ck("E7.ccontrol", _nm2 == ".?AVCControl@@" and ".?AVCSimpleFrame@@" not in [b[0] for b in _bs2] and len(_ct) == 68 and _ct[9] == 0x6F099210,
   "CControl vt 0x6f95cbf4＝另族（基链无 CSimpleFrame）·slot9=0x6f099210 渲染走查≠本族基值")
_nm3, _bs3 = rtti_bases(0x6F993ABC)
ck("E7.btn_rtti", _nm3 == ".?AVCReplayButton@@" and [b[0] for b in _bs3] == ['.?AVCReplayButton@@', '.?AVCShrinkingButton@@', '.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'], "CReplayButton 基类链")
ck("E7.btn_vt_store", raw(0x6F383B6E, 6).hex() == "c706bc3a996f", "CReplayButton ctor vt 写站 mov [esi],0x6f993abc")
_ovt = vt_slots(0x6F993BA4)
ck("E7.obs_vt", [hex(v) for v in _ovt] == ['0x6f031fb0', '0x6f389a28', '0x6f056af0', '0x6f3a0660', '0x6f0562e0', '0x6f056300'] and len(_ovt) == 6, "内嵌 CObserver 子表 0x6f993ba4（6 槽）")

# ============ E8 EH 帧（C++ EH·__CxxFrameHandler3·非 __try/__except） ============
_FI = 0x6FAFBA64
_f = [u32(_FI + 4 * k) for k in range(7)]
ck("E8.funcinfo", _f == [429065506, 4, 1873787460, 0, 0, 0, 0], "FuncInfo 七字段（magic 0x19930522·maxState 4·unwind map·nTry 0·IP map 0）")
_um = [(struct.unpack("<i", struct.pack("<I", u32(_f[2] + 8 * i)))[0], u32(_f[2] + 8 * i + 4)) for i in range(4)]
ck("E8.unwind", _um == [(-1, 1871577584), (-1, 1871577607), (-1, 1871577630), (-1, 1871577653)], "unwind map 4 项（toState -1·四 funclet）")
_s8, _e8, _k8, _ = walk(0x6F8E01F0)
ck("E8.funclets_ext", _e8 == 0x6F8E0274 and _k8 == "jmp_tail_cc12" and len(_s8) == 38, "funclet×4＋handler 桩连排 38 条")
_FLS = [[('0x6f8e01f0', '8b85e8feffff', 'mov', 'eax, dword ptr [ebp - 0x118]'), ('0x6f8e01f6', '50', 'push', 'eax'), ('0x6f8e01f7', '8b85ecfeffff', 'mov', 'eax, dword ptr [ebp - 0x114]'), ('0x6f8e01fd', '50', 'push', 'eax'), ('0x6f8e01fe', 'e8fd9773ff', 'call', '0x6f019a00'), ('0x6f8e0203', '83c408', 'add', 'esp, 8'), ('0x6f8e0206', 'c3', 'ret', '')], [('0x6f8e0207', '8b85ecfeffff', 'mov', 'eax, dword ptr [ebp - 0x114]'), ('0x6f8e020d', '50', 'push', 'eax'), ('0x6f8e020e', '8b85e8feffff', 'mov', 'eax, dword ptr [ebp - 0x118]'), ('0x6f8e0214', '50', 'push', 'eax'), ('0x6f8e0215', 'e8e69773ff', 'call', '0x6f019a00'), ('0x6f8e021a', '83c408', 'add', 'esp, 8'), ('0x6f8e021d', 'c3', 'ret', '')], [('0x6f8e021e', '8b85ecfeffff', 'mov', 'eax, dword ptr [ebp - 0x114]'), ('0x6f8e0224', '50', 'push', 'eax'), ('0x6f8e0225', '8b85e8feffff', 'mov', 'eax, dword ptr [ebp - 0x118]'), ('0x6f8e022b', '50', 'push', 'eax'), ('0x6f8e022c', 'e8cf9773ff', 'call', '0x6f019a00'), ('0x6f8e0231', '83c408', 'add', 'esp, 8'), ('0x6f8e0234', 'c3', 'ret', '')], [('0x6f8e0235', '8b85ecfeffff', 'mov', 'eax, dword ptr [ebp - 0x114]'), ('0x6f8e023b', '50', 'push', 'eax'), ('0x6f8e023c', '8b85e8feffff', 'mov', 'eax, dword ptr [ebp - 0x118]'), ('0x6f8e0242', '50', 'push', 'eax'), ('0x6f8e0243', 'e8b89773ff', 'call', '0x6f019a00'), ('0x6f8e0248', '83c408', 'add', 'esp, 8'), ('0x6f8e024b', 'c3', 'ret', '')]]
for _i in range(4):
    ck("E8.funclet%d" % _i, [tuple(x) for x in _s8[7 * _i:7 * _i + 7]] == [tuple(x) for x in _FLS[_i]], "unwind funclet %d（7 条·尾 ret）" % _i)
ck("E8.handler", [tuple(x) for x in _s8[28:]] == [tuple(x) for x in [('0x6f8e024c', '8b542408', 'mov', 'edx, dword ptr [esp + 8]'), ('0x6f8e0250', '8d420c', 'lea', 'eax, [edx + 0xc]'), ('0x6f8e0253', '8b8ae4feffff', 'mov', 'ecx, dword ptr [edx - 0x11c]'), ('0x6f8e0259', '33c8', 'xor', 'ecx, eax'), ('0x6f8e025b', 'e8c50ee9ff', 'call', '0x6f771125'), ('0x6f8e0260', '8b4afc', 'mov', 'ecx, dword ptr [edx - 4]'), ('0x6f8e0263', '33c8', 'xor', 'ecx, eax'), ('0x6f8e0265', 'e8bb0ee9ff', 'call', '0x6f771125'), ('0x6f8e026a', 'b864baaf6f', 'mov', 'eax, 0x6fafba64'), ('0x6f8e026f', 'e9c00fe9ff', 'jmp', '0x6f771234')]], "handler 桩 10 条")
ck("E8.iat", (iat_name(0x6F94E480) or "").endswith("!__CxxFrameHandler3") and raw(0x6F771234, 2).hex() == "ff25", "handler 桩尾跳 IAT=__CxxFrameHandler3")
ck("E8.handler_push", _dA[0x6F397665][3] == "0x6f8e024c" and _dA[0x6F397663][3] == "-1" and _dA[0x6F39766A][1] == "64a100000000"
   and _dA[0x6F397688][1] == "64a300000000", "序言＝push -1/push handler/fs:[0] 链安装")
ck("E8.del", [tuple(x) for x in walk(0x6F019A00)[0]] == [('0x6f019a00', 'c3', 'ret', '')] and len(census(0x6F019A00)) == 2888, "释放原语＝裸 ret 桩")
ck("E8.cookie", _dA[0x6F397677][3] == "eax, dword ptr [0x6fb6a774]" and _dA[0x6F39767E][3] == "dword ptr [ebp - 0x10], eax"
   and _dA[0x6F397684][3] == "eax" and _dA[0x6F39767C][3] == "eax, ebp", "GS cookie 取存（[0x6fb6a774]^ebp→[ebp-0x10]·副本 push eax）")
ck("E8.cookie_fn", [tuple(x) for x in walk(0x6F771125)[0]] == [('0x6f771125', '3b0d74a7b66f', 'cmp', 'ecx, dword ptr [0x6fb6a774]'), ('0x6f77112b', '7502', 'jne', '0x6f77112f'), ('0x6f77112d', 'f3c3', 'repz ret', ''), ('0x6f77112f', 'e92f0b0000', 'jmp', '0x6f771c63')], "__security_check_cookie 体")
_st = [(a, ops) for (a, hx, mn, ops) in seqA if ops.startswith("dword ptr [ebp - 4], ")]
ck("E8.states", _st == [('0x6f39771c', 'dword ptr [ebp - 4], 0'), ('0x6f397738', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f3977e6', 'dword ptr [ebp - 4], 1'), ('0x6f397802', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f3978aa', 'dword ptr [ebp - 4], 2'), ('0x6f3978c6', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f397971', 'dword ptr [ebp - 4], 3'), ('0x6f39798d', 'dword ptr [ebp - 4], 0xffffffff')], "EH 状态变量写站 8（0/-1·1/-1·2/-1·3/-1）")
_u118 = [int(a, 16) for (a, hx, mn, ops) in seqA if ops == "dword ptr [ebp - 0x118], eax"]
_u114 = [int(a, 16) for (a, hx, mn, ops) in seqA if ops == "dword ptr [ebp - 0x114], eax"]
ck("E8.unwind_slots", _u118 == [1866037008, 1866037216, 1866037412, 1866037611] and _u114 == [1866037014, 1866037210, 1866037406, 1866037605], "unwind 槽对 [ebp-0x118]/[ebp-0x114] 各 4 站")

# ============ E9 callee 表＋姊妹体＋ctor ============
CT = [(1862863616, 1862863719, 'ret_cc9', 44, 103, 745, 2, 0, ['4', '4']), (1862922048, 1862922080, 'ret_seamless_prologue', 17, 32, 726, 0, 0, ['', '']), (1863008368, 1863008417, 'ret_cc15', 19, 49, 15, 0, 0, ['0xc', '0xc']), (1863008448, 1863008594, 'ret_cc14', 42, 146, 1, 0, 0, ['4']), (1863008896, 1863008969, 'ret_cc7', 22, 73, 1, 0, 0, ['']), (1863038992, 1863039017, 'ret_cc7', 8, 25, 21, 0, 0, ['8']), (1863039552, 1863039799, 'ret_cc9', 91, 247, 33, 0, 0, ['8', '8', '8']), (1863040528, 1863040580, 'ret_cc12', 17, 52, 6, 0, 0, ['4', '4']), (1863041648, 1863041738, 'ret_cc6', 23, 90, 4, 0, 0, ['8']), (1863049984, 1863050030, 'ret_cc2', 15, 46, 222, 3, 0, ['4']), (1863061536, 1863061745, 'ret_cc15', 64, 209, 77, 3, 0, ['4']), (1863094000, 1863094032, 'ret_seamless_prologue', 17, 32, 29, 0, 0, ['', '']), (1863094224, 1863094256, 'ret_cc16', 17, 32, 12, 0, 0, ['', '']), (1863452200, 1863452518, 'ret_cc10', 55, 318, 2615, 0, 0, ['']), (1863452212, 1863452518, 'ret_cc10', 53, 306, 872, 0, 0, ['']), (1865477824, 1865477847, 'ret_cc9', 6, 23, 1, 0, 0, ['']), (1865566928, 1865567074, 'ret_cc14', 62, 146, 224, 5, 0, ['', '', '']), (1865956192, 1865956226, 'ret_cc14', 12, 34, 4, 0, 0, ['4']), (1866053568, 1866053679, 'ret_cc1', 34, 111, 4, 0, 0, ['8']), (1866182208, 1866182323, 'ret_cc13', 41, 115, 3, 0, 0, ['']), (1866196416, 1866196930, 'ret_cc14', 147, 514, 4, 0, 0, ['4']), (1870074149, 1870074164, 'jmp_tail_seamless', 4, 15, 17320, 0, 0, [])]
for (_t, _en, _kd, _n, _by, _c8, _c9, _dn, _ro) in CT:
    _s9, _e9, _k9, _ = walk(_t, maxn=20000)
    _c = census(_t)
    ck("E9.%x" % _t, _e9 == _en and _k9 == _kd and len(_s9) == _n and _e9 - _t == _by
       and sum(1 for _a, _k in _c if _k == "E8") == _c8 and sum(1 for _a, _k in _c if _k == "E9") == _c9
       and len(find_dword_refs(_t)) == _dn and [ops for (a, hx, mn, ops) in _s9 if mn.startswith("ret")] == _ro, "callee %x" % _t)
_tset = sorted({int(ops, 16) for (a, hx, mn, ops) in seqA if mn == "call" and ops.startswith("0x")})
ck("E9.callee_set", _tset == sorted([r[0] for r in CT]) and len(CT) == 22, "直调靶集 22 恰等")
_s9b, _e9b, _k9b, _ = walk(0x6F397B60)
ck("E9.sibling_resbar", _e9b == 0x6F397FB5 and _k9b == "ret_cc11" and len(_s9b) == 285 and u32(0x6F993E54 + 36) == 0x6F397B60
   and rtti_bases(0x6F993E54)[0] == ".?AVCResourceBar@@" and ".?AVCSimpleFrame@@" in [b[0] for b in rtti_bases(0x6F993E54)[1]],
   "姊妹 CResourceBar::slot9 FUN_6f397b60（1109B/285·E-0255 帧建主体）同族")
_s9b, _e9b, _k9b, _ = walk(0x6F398340)
ck("E9.sibling_cubb", _e9b == 0x6F3984D6 and _k9b == "ret_cc10" and len(_s9b) == 111 and u32(0x6F98EF64 + 36) == 0x6F398340
   and ".?AVCSimpleFrame@@" in [b[0] for b in rtti_bases(0x6F98EF64)[1]], "姊妹 CUpperButtonBar slot9 FUN_6f398340（406B/111·e0209 四子按钮装配）同族")
_s9b, _e9b, _k9b, _ = walk(0x6F383B90)
ck("E9.ctor", _e9b == 0x6F383C2A and _k9b == "ret_cc6" and len(_s9b) == 47 and [tuple(x) for x in _s9b] == [tuple(x) for x in [('0x6f383b90', '55', 'push', 'ebp'), ('0x6f383b91', '8bec', 'mov', 'ebp, esp'), ('0x6f383b93', '6aff', 'push', '-1'), ('0x6f383b95', '68e4dd8d6f', 'push', '0x6f8ddde4'), ('0x6f383b9a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f383ba0', '50', 'push', 'eax'), ('0x6f383ba1', '51', 'push', 'ecx'), ('0x6f383ba2', '53', 'push', 'ebx'), ('0x6f383ba3', '56', 'push', 'esi'), ('0x6f383ba4', '57', 'push', 'edi'), ('0x6f383ba5', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f383baa', '33c5', 'xor', 'eax, ebp'), ('0x6f383bac', '50', 'push', 'eax'), ('0x6f383bad', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f383bb0', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f383bb6', '8bd9', 'mov', 'ebx, ecx'), ('0x6f383bb8', '895df0', 'mov', 'dword ptr [ebp - 0x10], ebx'), ('0x6f383bbb', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f383bbe', 'e83d50d3ff', 'call', '0x6f0b8c00'), ('0x6f383bc3', '8dbb24010000', 'lea', 'edi, [ebx + 0x124]'), ('0x6f383bc9', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f383bd0', '8bcf', 'mov', 'ecx, edi'), ('0x6f383bd2', 'e8b920cdff', 'call', '0x6f055c90'), ('0x6f383bd7', '8d8b5c010000', 'lea', 'ecx, [ebx + 0x15c]'), ('0x6f383bdd', 'c645fc01', 'mov', 'byte ptr [ebp - 4], 1'), ('0x6f383be1', 'c703343b996f', 'mov', 'dword ptr [ebx], 0x6f993b34'), ('0x6f383be7', 'c707a43b996f', 'mov', 'dword ptr [edi], 0x6f993ba4'), ('0x6f383bed', 'e89ec64300', 'call', '0x6f7c0290'), ('0x6f383bf2', 'ff4704', 'inc', 'dword ptr [edi + 4]'), ('0x6f383bf5', '6a01', 'push', '1'), ('0x6f383bf7', '57', 'push', 'edi'), ('0x6f383bf8', '686b000e00', 'push', '0xe006b'), ('0x6f383bfd', '51', 'push', 'ecx'), ('0x6f383bfe', '8d8b5c010000', 'lea', 'ecx, [ebx + 0x15c]'), ('0x6f383c04', 'c645fc02', 'mov', 'byte ptr [ebp - 4], 2'), ('0x6f383c08', 'c704249a99993e', 'mov', 'dword ptr [esp], 0x3e99999a'), ('0x6f383c0f', 'e86cc84300', 'call', '0x6f7c0480'), ('0x6f383c14', '8bc3', 'mov', 'eax, ebx'), ('0x6f383c16', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f383c19', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f383c20', '59', 'pop', 'ecx'), ('0x6f383c21', '5f', 'pop', 'edi'), ('0x6f383c22', '5e', 'pop', 'esi'), ('0x6f383c23', '5b', 'pop', 'ebx'), ('0x6f383c24', '8be5', 'mov', 'esp, ebp'), ('0x6f383c26', '5d', 'pop', 'ebp'), ('0x6f383c27', 'c20400', 'ret', '4')]], "CReplayPanel ctor FUN_6f383b90 47 条全钉")
ck("E9.ctor_census", census(0x6F383B90) == [(0x6F348EFF, "E8")], "ctor E8 恰 1 站 0x6f348eff")
# 前邻体＝CQuestListBoxItem slot55（仅地址相邻·非本类成员）
_ps, _pe, _pk, _ = walk(0x6F397520)
ck("E9.prev", _pe == 0x6F39765F and len(_ps) == 83 and raw(0x6F39765F, 1) == b"\xcc" and find_dword_refs(0x6F397520) == [(0x6F993188, ".rdata")],
   "前邻体 [0x6f397520,0x6f39765f) 83 条＋cc1（vt 0x6f9930ac slot55 CQuestListBoxItem）＝左界钉")
# IAT thunk 名
for (_th, _nmI) in [(1863452116, 'Storm.dll!#578'), (1863452200, 'Storm.dll!#401'), (1863452212, 'Storm.dll!#501')]:
    _b0 = raw(_th, 6)
    ck("E9.iat_%x" % _th, _b0[:2].hex() == "ff25" and iat_name(struct.unpack("<I", _b0[2:6])[0]) == _nmI, "IAT thunk %x=%s" % (_th, _nmI))

# ============ E10 provenance join（HEAD blob·生成期核存在） ============
ck("E10.e0255_build", 'FUN_6f397b60=帧建主体'.encode("utf-8") in (_blob('docs/evidence/e0255.md') or b""), 'E-0255 帧建主体（CResourceBar::slot9）先例 join')
ck("E10.e0255_slot9", 'slot9=0x6f397b60'.encode("utf-8") in (_blob('docs/evidence/e0255.md') or b""), 'E-0255 vt slot9 身份 join')
ck("E10.e0209_cubb", '[9] = FUN_6f398340'.encode("utf-8") in (_blob('docs/evidence/e0209.md') or b""), 'e0209 CUpperButtonBar slot9 四子按钮装配 join')
ck("E10.e0209_fdf", 'SIMPLESTATUSBAR ReplayStatusBar'.encode("utf-8") in (_blob('evidence/summaries/e0209-hud-fdf.txt') or b""), 'FDF 子帧类型 join')
ck("E10.e0246_rows", '0x6f3be5c0 147／0x6f3bae40 41'.encode("utf-8") in (_blob('docs/evidence/e0246.md') or b""), 'e0246 批 own-body SEQ 转录行 join')
ck("E10.e0246_gate", '0x6f3bae40 通知体'.encode("utf-8") in (_blob('docs/evidence/e0246.md') or b""), 'e0246 通知体标签（本刀精化对象）join')
ck("E10.e0231_notify", 'FUN_6f3bae40 通知'.encode("utf-8") in (_blob('docs/evidence/e0231.md') or b""), 'e0231 通知标签（本刀精化对象）join')
ck("E10.e246ab_s12", '[PASS] S12 X_3bae40 [0x6f3bae40,0x6f3baeb3) 41 条·E8 5 站＝E-0231 通知体'.encode("utf-8") in (_blob('evidence/summaries/e246ab-armseq.txt') or b""), '批 ab S12 行 join')
ck("E10.e246ac_s5", '[PASS] S5 X_3bae40 体界恒等 [0x6f3bae40,0x6f3baeb3) 尾=ret 外入 E8=3 E9=0 dw=0'.encode("utf-8") in (_blob('evidence/summaries/e246ac-armseq5.txt') or b""), '批 ac S5 行 join')
ck("E10.e0009_tip", 'REPLAY_TOOLTIP_PAUSE'.encode("utf-8") in (_blob('evidence/summaries/e0009-fdf-grammar.txt') or b""), '提示键 STR join')
ck("E10.e0111_tip", 'REPLAY_TOOLTIP_SPEED_UP'.encode("utf-8") in (_blob('evidence/summaries/e0111-text-census.txt') or b""), '提示键 GlobalStrings 行 join')
ck("E10.e0333_btn", '| 0x6f993abc | CReplayButton | 0x6f3a23f0 | 0x6f3a2970 |'.encode("utf-8") in (_blob('docs/evidence/e0333.md') or b""), 'CReplayButton 表身份 join')
ck("E10.e0279_refill", '12 槽表重填'.encode("utf-8") in (_blob('docs/evidence/e0279.md') or b""), 'e0279 12 槽表重填 join')
ck("E10.e0338_setter", 'FUN_6f0bb810＝双字段 setter'.encode("utf-8") in (_blob('docs/evidence/e0338.md') or b""), 'e0338 双字段 setter 勘正 join')
ck("E10.e0264_range", 'FUN_6f0bc270(0.0f, 1.0f)'.encode("utf-8") in (_blob('docs/evidence/e0264.md') or b""), 'e0264 设范围 join')
ck("E10.e0209_lookup", '`FUN_6f090b00(0x80)` 查本地化字串'.encode("utf-8") in (_blob('docs/evidence/e0209.md') or b""), 'e0209 本地化字串查取 join')
ck("E10.e0222_layers", '四层解析'.encode("utf-8") in (_blob('docs/evidence/e0222.md') or b""), 'e0222 四层解析作用域 join')
ck("E10.e0213_check", 'FUN_6f0bbe10(0)'.encode("utf-8") in (_blob('docs/evidence/e0213.md') or b""), 'e0213 CReplayPanel 分派族置态 join')
ck("E10.e0111_text", '置渲染文本'.encode("utf-8") in (_blob('docs/evidence/e0111.md') or b""), 'e0111 FUN_6f0c1020 置渲染文本 join')
ck("E10.e0061_flags", '双标志域设置器对'.encode("utf-8") in (_blob('docs/evidence/e0061.md') or b""), 'e0061 FUN_6f0be300 双标志域设置器 join')
ck("E10.e0169_walk", '`ff 50 24`'.encode("utf-8") in (_blob('docs/evidence/e0169.md') or b""), 'e0169 根 slot9 走查站 join')
ck("E10.e0124_resolver", '版本化名解析族'.encode("utf-8") in (_blob('docs/evidence/e0124.md') or b""), 'e0124 版本化名解析族 join')
ck("E10.r511_section", '增补·MENU-MAPLIST9-EV'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R511 节 join')
ck("E10.r511_falsejoin", 'slot9 基值 0x6f099210'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R511 错接原句（本刀勘正对象·原文不回改）')
ck("E10.r511_label", '渲染覆写体'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R511 标签原句（本刀勘正对象）')
ck("E10.r511_residue1", '①FUN_6f397660 329 条 SEQ 全展开'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R511 沿留① 行（本窗消费对象）')
ck("E10.r511_residue2", '②0x6f3bae40（[esi+0x154] 源）业务名'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R511 沿留② 行（本窗消费对象）')
ck("E10.r511_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist9_ev.py") or b"").hexdigest() == 'bcf2b3557e3f4359d0ff11e4826911e971aaf807ad0e888308b39cb6b5f0213e', "R511 探针 sha256")
ck("E10.r511_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist9-ev.txt") or b"").hexdigest() == '0a9eae7d8ae1adf82cbf27c0ed152b1b2f26d6b7da24c1c5282143073878ec18', "R511 摘要 sha256")


# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST10-EV 摘要（menu 台账 R512·零桥 capstone PE 直读·机械生成）")
    A.append("# 窗名 MENU-MAPLIST8-EV（调度派工名）＝证据节名谱顺延 MAPLIST10（MAPLIST8/9 节名已被 R510/R511 占）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R511 沿留①②（①FUN_6f397660 329 条 SEQ 全展开 ②0x6f3bae40 业务名）")
    A.append("# 口径：机读＝字节/结构事实；读码推断＝语义名；join＝库内身份引用")
    A.append("")
    A.append("== ① FUN_6f397660＝CReplayPanel::slot9＝帧建主体（R511 沿留① 闭合·勘正两笔·读码推断名） ==")
    A.append("  体界 [0x6f397660,0x6f397b5e) ret_cc2 329 条 1278B＝线性解码首尾相接零空洞·单 ret 8 @0x6f397b5b·14 体内跳转站靶全落指令边界·零外靶·"
             "ret 8 两栈参体内零读·体字节 sha256=" + hashlib.sha256(raw(0x6F397660, 1278)).hexdigest())
    A.append("  通道＝census E8/E9 双零＋dword 恰 1 {0x6f993b58}＝纯 vt 槽位成员")
    A.append("  八段拆分（段界取 call 站相界·条数守恒 329）：")
    for _k, _sq in enumerate(SEGS):
        A.append("    SEG%d #%d..#%d [%s,%s) %d 条 %dB" % (_k, _BOUNDS[_k], _BOUNDS[_k + 1] - 1, _sq[0][0], hex(int(seqA[_BOUNDS[_k + 1] - 1][0], 16)
                                                          + len(seqA[_BOUNDS[_k + 1] - 1][1]) // 2), len(_sq),
                                                          int(seqA[_BOUNDS[_k + 1] - 1][0], 16) + len(seqA[_BOUNDS[_k + 1] - 1][1]) // 2 - int(_sq[0][0], 16)))
    A.append("  段语义（读码推断）：")
    A.append("    SEG0＝EH/GS 序言（push -1·push handler 0x6f8e024c·fs:[0] 链·cookie [0x6fb6a774]^ebp→[ebp-0x10]·副本 push→[ebp-0x128]·mov esi,ecx）")
    A.append("    SEG1＝查帧门 FUN_6f0c8fd0('ReplayStatusBar',0)→[esi+0x130]（未查得＝je 0x6f397b40 尾声·eax=0 支）"
             "→FUN_6f30eec0()＝模块[0xd]→[+0x10]→[+0x8]→[+0xac0] 整数→(float)×0.001f→FUN_6f0bc270(条,0,值) 设范围〔join e0264〕→条 vt[27](0)")
    A.append("    SEG2..SEG5＝四钮循环体（k=0..3）：new(0x288,CReplayPanel.cpp,行) 0x6f120628→ctor 0x6f383b60(钮,esi)〔CReplayButton·vt 0x6f993abc〕→存 [esi+0x134+4k]"
             "→布点体 0x6f39b7c0(钮,k)→版本化名解析 0x6f324ad0(名,0)〔join e0124〕×2→分态贴图 0x6f0bba40(钮,1/0,名)"
             "→点击路由 0x6f0bb810(码,&[esi+0x124])〔双字段 setter·join e0338〕→提示键 0x6f090b00(键,buf,0x100)〔join e0209〕→memcpy 0x120634(钮+0x188,buf,0x100)")
    for (_k, _ln, _ev, _off, _n1, _n0, _tip) in BT:
        A.append("      钮 %d：行 %d·事件码 %s·[esi+0x%x]·常态图标 %s@%s·禁用图标 %s@%s·提示键 %s@%s" % (_k, _ln, _ev, _off, _n1[1], _n1[0], _n0[1], _n0[0], _tip[1], _tip[0]))
    A.append("    SEG6＝按名解析 0x6f0c8ef0('ReplayElapsedTime',0)→[esi+0x150]→置渲染文本 0x6f0c1020(帧,空串)〔join e0111〕"
             "／0x6f0c8ef0('ReplaySpeedMultiplier',0)→[esi+0x154]→call 0x6f3bae40(this=esi) 速度文本刷新"
             "／查帧 0x6f09ef40('ReplayVisionMenu',0)→[esi+0x158]→域B 置位 0x6f0be300(0x80)×2（[菜单+0x1e4]/[菜单+0x1e8] 帧）〔join e0061〕"
             "→0x6f0b4280 挂父→0x6f0b40c0(1) 箭头右锚→0x6f0b4070(0xe0069,&[esi+0x124],1)→0x6f3be5c0(esi,1) 视野菜单重填〔join e0279〕"
             "→ebx=[[0x6fbe4238]+0x34]{+0x10≠0 ∨ +0x14≠0}→0x6f0c8fd0('ReplayFogCheckBox',0)→[esi+0x148]·路由 0xe006a·置态 0x6f0bbe10(框,ebx)"
             "／0x6f0c8fd0('ReplayCameraCheckBox',0)→[esi+0x14c]·路由 0xe006c·置态 0x6f0bbe10(框,!ebx)＝互斥勾选框初态〔join e0213〕")
    A.append("    SEG7＝尾声（mov eax,1 与门空支 0x6f397b40 汇合→fs:[0] 复原→pop→cookie 校验 0x6f771125→ret 8）")
    A.append("  常量：[0x6f956678]=0.001f·[0x6f9517c0]={0.0,2^32}（无符号整转 double 对）·[0x6f994e94]=0.0346f·[0x6f950d90]=空串零对象 8B"
             "·布点体 0x6f39b7c0 内联 0.032f×2／0.003f")
    A.append("  布点体 FUN_6f39b7c0(this,钮,k) [0x6f39b7c0,0x6f397b82f) ret_cc1 34 条 111B（全库零在档·本刀新钉）＝0x6f0bd960(钮,0.032f)→0x6f0bd7c0(钮,0.032f)"
             "→0x6f0bd8a0(钮,锚6,面板,锚6,x=(float)k×0.0346f,y=0.003f,1)〔六参序 join e0331〕＝四钮右锚并列布点")
    A.append("  RTTI（机读）：CReplayPanel 基类链＝" + "→".join(b[0] for b in _bs) + "（CObserver/TRefCnt 位移 0x124 多继承）")
    A.append("    vtable 0x6f993b34 27 槽＝对 CSimpleFrame 基表 0x6f95c8a4 仅覆写 slot2/slot9＝唯一核心覆写槽 slot9")
    A.append("    CSimpleFrame::slot9 缺省＝0x6f0b9650 mov eax,1; ret 8（bool 钩）")
    A.append("  勘正①（R511 错接·历史节原文不回改）：R511『CControl vt 0x6f95cbf4 slot9 基值 0x6f099210＝覆写关系·渲染覆写体』＝错接——"
             "CControl vt 0x6f95cbf4（68 槽·基链 CControl→CSpriteFrame→CFrame→CLayer→CObserver→TRefCnt→CLayoutFrame@180）无 CSimpleFrame，"
             "其 slot9=0x6f099210 渲染走查属另族；本族基值＝CSimpleFrame slot9 缺省桩")
    A.append("  勘正②（同形先例 join）：CReplayPanel::slot9＝帧建主体——姊妹 CResourceBar::slot9 FUN_6f397b60 [0x6f397b60,0x6f397fb5) 285 条"
             "『帧建主体』〔join E-0255〕＋CUpperButtonBar slot9 FUN_6f398340 [..,0x6f3984d6) 111 条『四子按钮装配』〔join e0209〕＝三例同形（四子件存 +0x134 起同偏）")
    A.append("  EH 帧（机读）：非 __try/__except——handler 0x6f8e024c 尾跳 IAT 0x6f94e480=__CxxFrameHandler3·FuncInfo 0x6fafba64"
             "＝{magic 0x19930522·maxState 4·pUnwindMap 0x6fafba44·nTryBlocks 0·nIPMap 0}＝零 catch·unwind 4 项（toState -1·funclet 0x6f8e01f0/0207/021e/0235 各 7 条"
             "＝push [ebp-0x118]/[ebp-0x114]→call 0x6f019a00 裸 ret 释放桩）·状态变量 [ebp-4] 写站 8（0/-1·1/-1·2/-1·3/-1）")
    A.append("  ctor（本刀新钉）FUN_6f383b90 [0x6f383b90,0x6f383c2a) ret_cc6 47 条 154B·E8 恰 1 {0x6f348eff}＝基构 0x6f0b8c00(arg1)→内嵌 CObserver@[esi+0x124]"
             "（vt 0x6f993ba4 6 槽·slot3=0x6f3a0660）→vt 0x6f993b34→RCString@[esi+0x15c]→inc [obs+4]→0x6f7c0480(&[esi+0x15c],0xe006b,obs,1,0.3f) 注册〔读码推断＝周期注册·注册体 join e0209〕")
    A.append("  事件码族（回放面板·本刀新钉 0xe0064/65/66/67/6a/6c·ctor 新钉 0xe006b·R511 既钉 0xe0069·名＝读码推断＝自图标名/提示键/FDF 子帧名对合）："
             "0xe0064 Pause／0xe0065 SpeedUp／0xe0066 SpeedDown／0xe0067 Restart／0xe0069 ReplayVisionMenu／0xe006a ReplayFogCheckBox／"
             "0xe006b 自身观察者周期码（0.3f）／0xe006c ReplayCameraCheckBox；0xe0068 体内与 ctor 零引用（未用·不自猜）")
    A.append("  三查找包装体＝同模板实例：0x6f09ef40/0x6f0c8fd0/0x6f0c8ef0 各 17 条指令级归一恒等（仅 call 内层靶异）；内层 0x6f09f000/0x6f0c5ef0/0x6f0c5e50 各 60 条"
             "指令级归一恒等（原始操作数差异位＝注册表全局与构造/插入 callee·对首体次体 %d 处·三体 %d 处）〔四层解析作用域 join e0222〕" % (len(_FND[0]), len(_FND[1])))
    A.append("  callee 表（直调 22 靶·探针内重推）：")
    for (_t, _en, _kd, _n, _by, _c8, _c9, _dn, _ro) in CT:
        A.append("    %x [,%x) %s n=%d %dB 外入E8=%d E9=%d dw=%d ret=%s" % (_t, _en, _kd, _n, _by, _c8, _c9, _dn, "/".join(_ro) or "-"))
    A.append("")
    A.append("== ② 0x6f3bae40＝回放速度倍率标签刷新体（R511 沿留② 闭合·既档 41 条零漂移 join＋语义精化） ==")
    A.append("  体界 [0x6f3bae40,0x6f3baeb3) ret_cc13 41 条 115B·sha256=" + _shaB + "＝e246ab 探针 X_3bae40 行逐项恒等（起/止/条数/sha/垫 13/call 站表 5）"
             "＋e246w B_10/B_11 站表恒等〔join e0246 批 ab S12／批 ac S3·S5〕")
    A.append("  体语义（读码推断）：GS cookie→esi=this→FUN_6f30e420(&num,&den) 读速度分数〔join e0231 读取体·模块[0xd]→[+0x10]→[+0x8]→[+0x22b4]/[+0x22b8]·缺席回退 0/1〕"
             "→den==1 支 格式化(buf[0x20],0x20,fmt=" + read_cstr(0x6F993DA8) + ",num)／否则 格式化(buf,0x20,fmt=" + read_cstr(0x6F993DAC) + ",num,den)"
             "（thunk 0x6f1205d4）→置渲染文本 0x6f0c1020([this+0x154],buf)〔join e0111〕→cookie 校验→ret")
    A.append("  通道＝census E8 恰 3 {0x6f3535a1∈FUN_6f353560 减速观察者·0x6f353601∈FUN_6f3535c0 加速观察者·0x6f397a48∈CReplayPanel::slot9}·E9 零·dword 零")
    A.append("  语义精化（历史节原文不回改）：e0231/e0246『通知体』＝回放速度倍率标签刷新（[this+0x154]=ReplaySpeedMultiplier 文本帧·与 slot9 存站同偏）；"
             "『门 0x6f355620』＝实例 getter〔this+0x3c8]→[+0x15c] 返 CReplayPanel（空则观察者支跳过）")
    A.append("  IAT thunk：%s" % "·".join("%x=%s" % (t, n) for (t, n) in _IAT))
    A.append("")
    A.append("== 未决登记（本窗新增·零猜测） ==")
    A.append("  ①slot9 钩调用契约（调用者/频度·两栈参语义）＝静态间接派发不收敛·沿留框架域")
    A.append("  ②观察者子表 slot3=0x6f3a0660 事件分发 own-body（0xe0064..0x6c 消费臂）＝回放面板域窗")
    A.append("  ③vt[27](0) 于 ReplayStatusBar（SIMPLESTATUSBAR 类槽语义）·0x6fbe4238+0x34 子对象 {+0x10,+0x14} 语义＝运行期/他域")
    A.append("  ④0x6f0bba40（91 条）全 SEQ＝CSimpleButton 域窗；0x6f3be5c0 语义细目＝e0246 批 w 域")
    A.append("  ⑤R511 沿留③④（0x6fbb80c4 模式表运行期填充源／0x4009xxxx ID 带）承原样")
    A.append("")
    A.append("== SEQ 全展开 FUN_6f397660（329 条·idx addr bytes mn ops） ==")
    for _i, (_a, _hx, _mn, _ops) in enumerate(seqA):
        A.append("%3d %s %-20s %-7s %s" % (_i, _a, _hx, _mn, _ops))
    A.append("")
    A.append("== SEQ 0x6f3bae40（41 条） ==")
    for _i, (_a, _hx, _mn, _ops) in enumerate(seqB):
        A.append("%3d %s %-20s %-7s %s" % (_i, _a, _hx, _mn, _ops))
    A.append("")
    A.append("== SEQ FUN_6f39b7c0 布点体（34 条） ==")
    for _i, (_a, _hx, _mn, _ops) in enumerate(walk(0x6F39B7C0)[0]):
        A.append("%3d %s %-20s %-7s %s" % (_i, _a, _hx, _mn, _ops))
    A.append("")
    A.append("== SEQ CReplayPanel ctor FUN_6f383b90（47 条） ==")
    for _i, (_a, _hx, _mn, _ops) in enumerate(walk(0x6F383B90)[0]):
        A.append("%3d %s %-20s %-7s %s" % (_i, _a, _hx, _mn, _ops))
    A.append("")
    A.append("== 验证 ==")
    A.append("  checks=" + str(len(CHECKS)) + " pass=" + str(sum(1 for _, ok, _ in CHECKS if ok)) + " fail=" + str(len(FAILS)))
    return chr(10).join(A) + chr(10)


_FND = _calc
_IAT = [(1863452116, 'Storm.dll!#578'), (1863452200, 'Storm.dll!#401'), (1863452212, 'Storm.dll!#501')]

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
