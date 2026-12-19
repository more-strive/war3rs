# probe_menu_maplist7_ev.py -- MENU-MAPLIST7-EV（menu 台账 R509）零桥 capstone PE 直读取证探针
#   面：R508 沿留四件＝②0x6f29be80 第三 caller 宿主体 FUN_6f29be20（分辨率装载匹配体＋勘正链三件）③0x6f0b41a0
#     列表选中（SelectIndex）原语 own-body＋census＋0x6f0b4230 分体域窗 ④0x6f2a2300 测宽核心体既档复钉（E-0246
#     批 ab S15＋e0331 Q11(b) join）⑤case17/19 臂宿主语义（arm SEQ＋FUN_6f7c0e00/FUN_6f28c700 own-body 静态钉）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-maplist7-ev-r509/build_probe7.py
#   机械产出零手抄，钉值源 .local/menu-maplist7-ev-r509/pins7.json）。通道：零桥 capstone＋PE 直读；零 REA job；
#   零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist7_ev.py [--write] [--check]

import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist7-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（R508 探针 harness 复用·SUMMARY_PATH 换新） ============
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


def host_of(station, maxback=0x400):
    for back in range(1, maxback):
        cand = station - back
        b = raw(cand, 8)
        if b is None or len(b) < 8:
            return None
        if prologue_like(b) is None:
            continue
        s2, e2, k2, _ = walk(cand, maxn=20000)
        if any(int(x[0], 16) == station for x in s2) and cand <= station < e2:
            return cand, e2, k2, len(s2)
    return None


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ============ E1 ② FUN_6f29be20＝分辨率装载匹配体（R508 沿留②＋勘正链三件） ============
B20 = {"entry": "0x6f29be20", "end": "0x6f29be8e", "kind": "ret_cc2", "n": 49}
seq, end, kind, notes = walk(0x6F29BE20)
ck("E1.b20_ext", hex(end) == B20["end"] and kind == B20["kind"] and len(seq) == B20["n"], "ext")
P_B20 = [('0x6f29be20', '55', 'push', 'ebp'), ('0x6f29be21', '8bec', 'mov', 'ebp, esp'), ('0x6f29be23', '51', 'push', 'ecx'), ('0x6f29be24', '53', 'push', 'ebx'), ('0x6f29be25', '56', 'push', 'esi'), ('0x6f29be26', '8bd9', 'mov', 'ebx, ecx'), ('0x6f29be28', '57', 'push', 'edi'), ('0x6f29be29', '895dfc', 'mov', 'dword ptr [ebp - 4], ebx'), ('0x6f29be2c', 'e89fbcd8ff', 'call', '0x6f027ad0'), ('0x6f29be31', '8b8b58020000', 'mov', 'ecx, dword ptr [ebx + 0x258]'), ('0x6f29be37', '8bf0', 'mov', 'esi, eax'), ('0x6f29be39', '6a00', 'push', '0'), ('0x6f29be3b', '8b7e04', 'mov', 'edi, dword ptr [esi + 4]'), ('0x6f29be3e', 'e85d83e1ff', 'call', '0x6f0b41a0'), ('0x6f29be43', '33d2', 'xor', 'edx, edx'), ('0x6f29be45', '85ff', 'test', 'edi, edi'), ('0x6f29be47', '743c', 'je', '0x6f29be85'), ('0x6f29be49', '8b4608', 'mov', 'eax, dword ptr [esi + 8]'), ('0x6f29be4c', '8b7510', 'mov', 'esi, dword ptr [ebp + 0x10]'), ('0x6f29be4f', '8b5d0c', 'mov', 'ebx, dword ptr [ebp + 0xc]'), ('0x6f29be52', '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'), ('0x6f29be55', '394808', 'cmp', 'dword ptr [eax + 8], ecx'), ('0x6f29be58', '8b4d14', 'mov', 'ecx, dword ptr [ebp + 0x14]'), ('0x6f29be5b', '750e', 'jne', '0x6f29be6b'), ('0x6f29be5d', '39580c', 'cmp', 'dword ptr [eax + 0xc], ebx'), ('0x6f29be60', '7509', 'jne', '0x6f29be6b'), ('0x6f29be62', '397010', 'cmp', 'dword ptr [eax + 0x10], esi'), ('0x6f29be65', '7504', 'jne', '0x6f29be6b'), ('0x6f29be67', '3908', 'cmp', 'dword ptr [eax], ecx'), ('0x6f29be69', '7411', 'je', '0x6f29be7c'), ('0x6f29be6b', '42', 'inc', 'edx'), ('0x6f29be6c', '83c01c', 'add', 'eax, 0x1c'), ('0x6f29be6f', '3bd7', 'cmp', 'edx, edi'), ('0x6f29be71', '72df', 'jb', '0x6f29be52'), ('0x6f29be73', '5f', 'pop', 'edi'), ('0x6f29be74', '5e', 'pop', 'esi'), ('0x6f29be75', '5b', 'pop', 'ebx'), ('0x6f29be76', '8be5', 'mov', 'esp, ebp'), ('0x6f29be78', '5d', 'pop', 'ebp'), ('0x6f29be79', 'c21000', 'ret', '0x10'), ('0x6f29be7c', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'), ('0x6f29be7f', '52', 'push', 'edx'), ('0x6f29be80', 'e84bffffff', 'call', '0x6f29bdd0'), ('0x6f29be85', '5f', 'pop', 'edi'), ('0x6f29be86', '5e', 'pop', 'esi'), ('0x6f29be87', '5b', 'pop', 'ebx'), ('0x6f29be88', '8be5', 'mov', 'esp, ebp'), ('0x6f29be8a', '5d', 'pop', 'ebp'), ('0x6f29be8b', 'c21000', 'ret', '0x10')]
ck("E1.b20_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_B20], "seq49")
ck("E1.b20_calls", [(a, ops) for (a, hx, mn, ops) in seq if mn == "call"] ==
   [('0x6f29be2c', '0x6f027ad0'), ('0x6f29be3e', '0x6f0b41a0'), ('0x6f29be80', '0x6f29bdd0')], "table/menu/apply")
B20_CMP = [(a, ops) for (a, hx, mn, ops) in seq if mn == "cmp" and ops.startswith("dword ptr [eax")]
ck("E1.b20_match4", B20_CMP == [('0x6f29be55', 'dword ptr [eax + 8], ecx'), ('0x6f29be5d', 'dword ptr [eax + 0xc], ebx'),
                                ('0x6f29be62', 'dword ptr [eax + 0x10], esi'), ('0x6f29be67', 'dword ptr [eax], ecx')],
   "row fields +8/+0xc/+0x10/+0 vs arg1..4")
_ba20 = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq}
ck("E1.b20_reset0", _ba20[0x6F29BE31][3] == 'ecx, dword ptr [ebx + 0x258]' and
   _ba20[0x6F29BE39][3] == '0' and _ba20[0x6F29BE3E][3] == '0x6f0b41a0', "reset menu select 0")
ck("E1.b20_apply", _ba20[0x6F29BE7C][3] == 'ecx, dword ptr [ebp - 4]' and
   _ba20[0x6F29BE7F][3] == 'edx' and _ba20[0x6F29BE80][3] == '0x6f29bdd0', "apply matched row idx")
# census 三站宿主全覆盖（R508 census 复钉＋第三宿主定谳）
C_APPLY = [(1864982800, 'E8'), (1864992386, 'E8'), (1865006720, 'E8')]
ck("E1.ap_census3", census(0x6F29BDD0) == [(a, k) for a, k in C_APPLY], "3 stations")
seq_r, end_r, kind_r, _ = walk(0x6F296100)
ck("E1.host_1", any(x[0] == '0x6f296110' for x in seq_r), "0x6f296110 in rollback body")
ck("E1.host_2", 0x6F298630 <= 0x6F298682 < 0x6F29869C, "0x6f298682 in case13 arm host")
ck("E1.host_3", 0x6F29BE20 <= 0x6F29BE80 < 0x6F29BE8E, "0x6f29be80 in FUN_6f29be20")
# 装载主体唯一 caller 站＋偏好 id 0..3 读站
C_B20 = [(1864979289, 'E8')]
ck("E1.b20_census", census(0x6F29BE20) == [(a, k) for a, k in C_B20], "1 caller")
seq530, end530, kind530, _ = walk(0x6F295030)
ck("E1.a9530_ext", hex(end530) == "0x6f2957f4" and kind530 == "ret_cc12" and len(seq530) == 635, "loader extent")
SITE = [('0x6f29531a', '8bcf', 'mov', 'ecx, edi'), ('0x6f29531c', '50', 'push', 'eax'), ('0x6f29531d', '6a00', 'push', '0'), ('0x6f29531f', 'e8acebd8ff', 'call', '0x6f023ed0'), ('0x6f295324', '8d45c4', 'lea', 'eax, [ebp - 0x3c]'), ('0x6f295327', '8bcf', 'mov', 'ecx, edi'), ('0x6f295329', '50', 'push', 'eax'), ('0x6f29532a', '6a01', 'push', '1'), ('0x6f29532c', 'e89febd8ff', 'call', '0x6f023ed0'), ('0x6f295331', '8d45c0', 'lea', 'eax, [ebp - 0x40]'), ('0x6f295334', '8bcf', 'mov', 'ecx, edi'), ('0x6f295336', '50', 'push', 'eax'), ('0x6f295337', '6a02', 'push', '2'), ('0x6f295339', 'e892ebd8ff', 'call', '0x6f023ed0'), ('0x6f29533e', '8d45cc', 'lea', 'eax, [ebp - 0x34]'), ('0x6f295341', '8bcf', 'mov', 'ecx, edi'), ('0x6f295343', '50', 'push', 'eax'), ('0x6f295344', '6a03', 'push', '3'), ('0x6f295346', 'e885ebd8ff', 'call', '0x6f023ed0'), ('0x6f29534b', 'ff75cc', 'push', 'dword ptr [ebp - 0x34]'), ('0x6f29534e', '8bce', 'mov', 'ecx, esi'), ('0x6f295350', 'ff75c0', 'push', 'dword ptr [ebp - 0x40]'), ('0x6f295353', 'ff75c4', 'push', 'dword ptr [ebp - 0x3c]'), ('0x6f295356', 'ff75c8', 'push', 'dword ptr [ebp - 0x38]'), ('0x6f295359', 'e8c26a0000', 'call', '0x6f29be20'), ('0x6f29535e', '8d45d8', 'lea', 'eax, [ebp - 0x28]'), ('0x6f295361', '8bcf', 'mov', 'ecx, edi')]
ck("E1.site_rows", [tuple(x) for x in SITE] == [tuple(x) for x in [('0x6f29531a', '8bcf', 'mov', 'ecx, edi'), ('0x6f29531c', '50', 'push', 'eax'), ('0x6f29531d', '6a00', 'push', '0'), ('0x6f29531f', 'e8acebd8ff', 'call', '0x6f023ed0'), ('0x6f295324', '8d45c4', 'lea', 'eax, [ebp - 0x3c]'), ('0x6f295327', '8bcf', 'mov', 'ecx, edi'), ('0x6f295329', '50', 'push', 'eax'), ('0x6f29532a', '6a01', 'push', '1'), ('0x6f29532c', 'e89febd8ff', 'call', '0x6f023ed0'), ('0x6f295331', '8d45c0', 'lea', 'eax, [ebp - 0x40]'), ('0x6f295334', '8bcf', 'mov', 'ecx, edi'), ('0x6f295336', '50', 'push', 'eax'), ('0x6f295337', '6a02', 'push', '2'), ('0x6f295339', 'e892ebd8ff', 'call', '0x6f023ed0'), ('0x6f29533e', '8d45cc', 'lea', 'eax, [ebp - 0x34]'), ('0x6f295341', '8bcf', 'mov', 'ecx, edi'), ('0x6f295343', '50', 'push', 'eax'), ('0x6f295344', '6a03', 'push', '3'), ('0x6f295346', 'e885ebd8ff', 'call', '0x6f023ed0'), ('0x6f29534b', 'ff75cc', 'push', 'dword ptr [ebp - 0x34]'), ('0x6f29534e', '8bce', 'mov', 'ecx, esi'), ('0x6f295350', 'ff75c0', 'push', 'dword ptr [ebp - 0x40]'), ('0x6f295353', 'ff75c4', 'push', 'dword ptr [ebp - 0x3c]'), ('0x6f295356', 'ff75c8', 'push', 'dword ptr [ebp - 0x38]'), ('0x6f295359', 'e8c26a0000', 'call', '0x6f29be20'), ('0x6f29535e', '8d45d8', 'lea', 'eax, [ebp - 0x28]'), ('0x6f295361', '8bcf', 'mov', 'ecx, edi')]], "call-site window")
_sid = [(a, ops) for (a, hx, mn, ops) in SITE if mn == "push" and ops in ('0', '1', '2', '3')]
_ck = [(a, ops) for (a, hx, mn, ops) in SITE if mn == "call" and ops == '0x6f023ed0']
ck("E1.pref_ids0123", _sid == [('0x6f29531d', '0'), ('0x6f29532a', '1'), ('0x6f295337', '2'), ('0x6f295344', '3')]
   and len(_ck) == 4, "FUN_6f023ed0 reads pref 0/1/2/3")
_push = [(a, ops) for (a, hx, mn, ops) in SITE if mn == "push" and ops.startswith('dword ptr [ebp')]
ck("E1.pref_pushes", _push == [('0x6f29534b', 'dword ptr [ebp - 0x34]'), ('0x6f295350', 'dword ptr [ebp - 0x40]'),
                               ('0x6f295353', 'dword ptr [ebp - 0x3c]'), ('0x6f295356', 'dword ptr [ebp - 0x38]')],
   "arg order id3,id2,id1,id0")
ck("E1.fmt_cstr", read_cstr(0x6F97941C) == '%dx%dx%d', "mode name fmt")
ck("E1.fmt_push_raw", raw(0x6F28DA63, 5).hex() == '681c94976f', "FUN_6f28da40 pushes fmt")
# 行装载体（勘正链二）：FUN_6f299570
seq570, end570, kind570, _ = walk(0x6F299570)
ck("E1.a9570_ext", hex(end570) == "0x6f299774" and kind570 == "ret_cc12" and len(seq570) == 160, "extent")
_c570 = [(a, ops) for (a, hx, mn, ops) in seq570 if mn == "call" and ops.startswith("0x")]
ck("E1.a9570_calls", _c570 == [('0x6f299588', '0x6f027ad0'), ('0x6f2995bc', '0x6f0b3130'), ('0x6f2995db', '0x6f1205ce'), ('0x6f29962d', '0x6f324ad0'), ('0x6f299635', '0x6f09ce60'), ('0x6f29966f', '0x6f324ad0'), ('0x6f299677', '0x6f09ce60'), ('0x6f2996ca', '0x6f28da40'), ('0x6f2996e4', '0x6f0b3af0'), ('0x6f299739', '0x6f02a6e0'), ('0x6f29976b', '0x6f771125')], "table/clear/fmt/additem chain")
_f570 = [(a, ops) for (a, hx, mn, ops) in seq570 if "+ 0x258]" in ops]
ck("E1.a9570_menu5", len(_f570) == 6 and _f570[0][0] == '0x6f2995ad', "ResolutionMenu reads x6")
# slot55 装载站＋事件注册（勘正链三）
seq2c0, end2c0, kind2c0, _ = walk(0x6F2902C0)
ck("E1.a902c0_ext", hex(end2c0) == "0x6f290c8a" and kind2c0 == "ret_cc6", "slot55 extent")
_st = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq2c0}
ck("E1.store58", _st[0x6F2906C5][3] == 'ecx, 0x6f979698' and _st[0x6F2906CA][3] == '0x6f09ef40'
   and _st[0x6F2906D1][3] == 'dword ptr [esi + 0x258], eax', "by-name load ResolutionMenu")
ck("E1.name58", read_cstr(0x6F979698) == 'ResolutionMenu', "frame name")
ck("E1.reg0d", _st[0x6F290BED][3] == 'ecx, dword ptr [esi + 0x258]' and _st[0x6F290BF6][3] == '0xd'
   and _st[0x6F290BF8][3] == '0x6f0b4070', "event id 0xd registered on it")
# 判别体（模式切换原语）
seq3180, end3180, kind3180, _ = walk(0x6F0E3180)
ck("E1.e3180", hex(end3180) == '0x6f0e3186' and len(seq3180) == 2 and
   seq3180[0][3] == 'eax, dword ptr [0x6fb665c4]', "global selection getter")
seq3290, end3290, kind3290, _ = walk(0x6F0E3290)
ck("E1.e3290_ext", hex(end3290) == "0x6f0e3309" and kind3290 == "ret_cc7" and len(seq3290) == 42, "extent")
_b3290 = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq3290}
ck("E1.e3290_vt", _b3290[0x6F0E32D4][3] == 'edx' and _b3290[0x6F0E32D7][3] == 'dword ptr [eax + 0x14]',
   "video obj [0x6fbc5420] vt+0x14 mode switch")
seq8630, end8630, kind8630, _ = walk(0x6F298630)
ck("E1.a8630_ext", hex(end8630) == "0x6f29869c" and kind8630 == "ret_cc4" and len(seq8630) == 34, "extent")
_b8630 = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq8630}
ck("E1.a8630_sel", _b8630[0x6F298644][3] == 'ecx, dword ptr [eax + 0x1f0]' and
   _b8630[0x6F298650][3] == 'edi, dword ptr [eax + ecx*4]' and
   _b8630[0x6F29866D][3] == 'ecx, dword ptr [eax + ecx*4 + 0x18]', "menu sel idx -> mode array -> row+0x18")
ck("E1.a8630_branch", _b8630[0x6F298671][3] == '0x6f0e3290' and _b8630[0x6F298682][3] == '0x6f29bdd0'
   and _b8630[0x6F29868F][3] == '0x6f29e790', "switch ok->apply / fail->confirm spawner")

# ============ E2 ③ FUN_6f0b41a0＝列表选中（SelectIndex）原语 ============
seq41, end41, kind41, _ = walk(0x6F0B41A0)
ck("E2.b41a0_ext", hex(end41) == "0x6f0b4230" and kind41 == "ret_seamless_prologue" and len(seq41) == 46, "ext")
P_B41A0 = [('0x6f0b41a0', '55', 'push', 'ebp'), ('0x6f0b41a1', '8bec', 'mov', 'ebp, esp'), ('0x6f0b41a3', '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'), ('0x6f0b41a6', '56', 'push', 'esi'), ('0x6f0b41a7', '8bf1', 'mov', 'esi, ecx'), ('0x6f0b41a9', '50', 'push', 'eax'), ('0x6f0b41aa', '8b8eec010000', 'mov', 'ecx, dword ptr [esi + 0x1ec]'), ('0x6f0b41b0', '8986f0010000', 'mov', 'dword ptr [esi + 0x1f0], eax'), ('0x6f0b41b6', 'e825f5ffff', 'call', '0x6f0b36e0'), ('0x6f0b41bb', '6800010000', 'push', '0x100'), ('0x6f0b41c0', '8bce', 'mov', 'ecx, esi'), ('0x6f0b41c2', 'e8b9a10000', 'call', '0x6f0be380'), ('0x6f0b41c7', '85c0', 'test', 'eax, eax'), ('0x6f0b41c9', '7560', 'jne', '0x6f0b422b'), ('0x6f0b41cb', '8b86f0010000', 'mov', 'eax, dword ptr [esi + 0x1f0]'), ('0x6f0b41d1', '83f8ff', 'cmp', 'eax, -1'), ('0x6f0b41d4', '751c', 'jne', '0x6f0b41f2'), ('0x6f0b41d6', '8b8ee4010000', 'mov', 'ecx, dword ptr [esi + 0x1e4]'), ('0x6f0b41dc', '68900d956f', 'push', '0x6f950d90'), ('0x6f0b41e1', 'e88ae2ffff', 'call', '0x6f0b2470'), ('0x6f0b41e6', '8bc8', 'mov', 'ecx, eax'), ('0x6f0b41e8', 'e8435fffff', 'call', '0x6f0aa130'), ('0x6f0b41ed', '5e', 'pop', 'esi'), ('0x6f0b41ee', '5d', 'pop', 'ebp'), ('0x6f0b41ef', 'c20400', 'ret', '4'), ('0x6f0b41f2', '8b8eec010000', 'mov', 'ecx, dword ptr [esi + 0x1ec]'), ('0x6f0b41f8', '57', 'push', 'edi'), ('0x6f0b41f9', '50', 'push', 'eax'), ('0x6f0b41fa', 'e8f1f0ffff', 'call', '0x6f0b32f0'), ('0x6f0b41ff', '8b8ee4010000', 'mov', 'ecx, dword ptr [esi + 0x1e4]'), ('0x6f0b4205', '8bf8', 'mov', 'edi, eax'), ('0x6f0b4207', '57', 'push', 'edi'), ('0x6f0b4208', 'e863e2ffff', 'call', '0x6f0b2470'), ('0x6f0b420d', '8bc8', 'mov', 'ecx, eax'), ('0x6f0b420f', 'e81c5fffff', 'call', '0x6f0aa130'), ('0x6f0b4214', '85ff', 'test', 'edi, edi'), ('0x6f0b4216', '7412', 'je', '0x6f0b422a'), ('0x6f0b4218', '6a00', 'push', '0'), ('0x6f0b421a', '68af000000', 'push', '0xaf'), ('0x6f0b421f', '6890c4956f', 'push', '0x6f95c490'), ('0x6f0b4224', '57', 'push', 'edi'), ('0x6f0b4225', 'e8a4c30600', 'call', '0x6f1205ce'), ('0x6f0b422a', '5f', 'pop', 'edi'), ('0x6f0b422b', '5e', 'pop', 'esi'), ('0x6f0b422c', '5d', 'pop', 'ebp'), ('0x6f0b422d', 'c20400', 'ret', '4')]
ck("E2.b41a0_seq", [tuple(x) for x in seq41] == [tuple(x) for x in P_B41A0], "seq46")
ck("E2.b41a0_bytes", raw(0x6F0B41A6, 4).hex() == '568bf150', "56 8b f1 mid-body（e0328-ev36 假命中解释机证）")
B41_CALLS = [(a, ops) for (a, hx, mn, ops) in seq41 if mn == "call"]
ck("E2.b41a0_calls", B41_CALLS == [('0x6f0b41b6', '0x6f0b36e0'), ('0x6f0b41c2', '0x6f0be380'),
                                   ('0x6f0b41e1', '0x6f0b2470'), ('0x6f0b41e8', '0x6f0aa130'),
                                   ('0x6f0b41fa', '0x6f0b32f0'), ('0x6f0b4208', '0x6f0b2470'),
                                   ('0x6f0b420f', '0x6f0aa130'), ('0x6f0b4225', '0x6f1205ce')],
   "inner SelectIndex/notify/strwrap/SetText/GetItemText/delete")
ck("E2.b41a0_fields", any(ops == 'dword ptr [esi + 0x1f0], eax' and a == '0x6f0b41b0' for (a, hx, mn, ops) in seq41)
   and any(a == '0x6f0b41aa' and ops == 'ecx, dword ptr [esi + 0x1ec]' for (a, hx, mn, ops) in seq41)
   and any(a == '0x6f0b41d6' and ops == 'ecx, dword ptr [esi + 0x1e4]' for (a, hx, mn, ops) in seq41),
   "selected_index/inner CMenu/text frame")
C_41 = [(1864961913, 'E8'), (1864979144, 'E8'), (1864979375, 'E8'), (1864979402, 'E8'), (1864979429, 'E8'), (1864979456, 'E8'), (1864979483, 'E8'), (1864979510, 'E8'), (1864979537, 'E8'), (1864979564, 'E8'), (1864980301, 'E8'), (1864991121, 'E8'), (1865006602, 'E8'), (1865006654, 'E8'), (1865011319, 'E8'), (1865011379, 'E8'), (1865115887, 'E8'), (1865117034, 'E8'), (1865140536, 'E8'), (1865177034, 'E8'), (1865267993, 'E8'), (1865279268, 'E8'), (1865279692, 'E8'), (1865281926, 'E8'), (1865290382, 'E8'), (1865310472, 'E8'), (1865310519, 'E8'), (1865310581, 'E8'), (1865310603, 'E8'), (1865310635, 'E8'), (1865310667, 'E8'), (1865310701, 'E8'), (1865316387, 'E8'), (1865316411, 'E8'), (1865316443, 'E8'), (1865316472, 'E8'), (1865324008, 'E8'), (1866001883, 'E8'), (1866001936, 'E8'), (1866001989, 'E8'), (1866002042, 'E8'), (1866063977, 'E8'), (1866064004, 'E8'), (1866064031, 'E8'), (1866064058, 'E8'), (1866110065, 'E8'), (1866196815, 'E8'), (1865008781, 'E9'), (1865008809, 'E9'), (1865008837, 'E9'), (1865008865, 'E9'), (1865008897, 'E9'), (1865010514, 'E9'), (1865010534, 'E9'), (1865010554, 'E9'), (1865010574, 'E9'), (1865010591, 'E9')]
_c = census(0x6F0B41A0)
ck("E2.b41a0_census", len(_c) == 57 and sum(1 for _, k in _c if k == 'E8') == 47
   and sum(1 for _, k in _c if k == 'E9') == 10, "census 57=E8 47+E9 10（R508『60 站面』机器读数勘正候选）")
ck("E2.b41a0_callers", (0x6F29BE0A, 'E8') in _c and (0x6F29BE3E, 'E8') in _c, "apply body + matcher stations")
# 分体域窗（e0328-ev36 真宿主 0x6f0b4230）
seq4230, end4230, kind4230, _ = walk(0x6F0B4230)
ck("E2.b4230_ext", hex(end4230) == "0x6f0b427a" and kind4230 == "jmp_tail_cc6" and len(seq4230) == 22, "extent")
ck("E2.b4230_stations", 0x6F0B4230 <= 0x6F0B4261 < 0x6F0B427A and census(0x6F0B4230) == [],
   "0x6f0b4261(e0325m host 行勘正候选=0x6f0b4230 分体非 0x6f0b41a0)·E8/E9 零直调")
_h = {"entry": '0x6f0b42b5', "end": '0x6f0b42c9', "kind": 'ret_cc7', "n": 6}
_hh = host_of(0x6F0B42B8)
ck("E2.host_42b8", _hh and _hh[0] == int(_h["entry"], 16) and _hh[1] == int(_h["end"], 16) and _hh[2] == _h["kind"],
   "e0313h heur host 勘正=0x6f0b42b5 微体")

# ============ E3 ④ FUN_6f2a2300＝色码剥离规整核心体（E-0246 批 ab S15 复钉＋e0331 Q11(b) join） ============
seq30, end30, kind30, _ = walk(0x6F2A2300)
ck("E3.a2300_ext", hex(end30) == "0x6f2a23c7" and kind30 == "ret_cc9" and len(seq30) == 69, "ext 199B/69")
P_A2300 = [('0x6f2a2300', '55', 'push', 'ebp'), ('0x6f2a2301', '8bec', 'mov', 'ebp, esp'), ('0x6f2a2303', '81ec08040000', 'sub', 'esp, 0x408'), ('0x6f2a2309', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f2a230e', '33c5', 'xor', 'eax, ebp'), ('0x6f2a2310', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'), ('0x6f2a2313', '56', 'push', 'esi'), ('0x6f2a2314', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'), ('0x6f2a2317', '57', 'push', 'edi'), ('0x6f2a2318', '85f6', 'test', 'esi, esi'), ('0x6f2a231a', '740d', 'je', '0x6f2a2329'), ('0x6f2a231c', '8b7d0c', 'mov', 'edi, dword ptr [ebp + 0xc]'), ('0x6f2a231f', '85ff', 'test', 'edi, edi'), ('0x6f2a2321', '7406', 'je', '0x6f2a2329'), ('0x6f2a2323', '85c9', 'test', 'ecx, ecx'), ('0x6f2a2325', '7516', 'jne', '0x6f2a233d'), ('0x6f2a2327', '880e', 'mov', 'byte ptr [esi], cl'), ('0x6f2a2329', '5f', 'pop', 'edi'), ('0x6f2a232a', '33c0', 'xor', 'eax, eax'), ('0x6f2a232c', '5e', 'pop', 'esi'), ('0x6f2a232d', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'), ('0x6f2a2330', '33cd', 'xor', 'ecx, ebp'), ('0x6f2a2332', 'e8eeed4c00', 'call', '0x6f771125'), ('0x6f2a2337', '8be5', 'mov', 'esp, ebp'), ('0x6f2a2339', '5d', 'pop', 'ebp'), ('0x6f2a233a', 'c20800', 'ret', '8'), ('0x6f2a233d', '53', 'push', 'ebx'), ('0x6f2a233e', '8d85f8fbffff', 'lea', 'eax, [ebp - 0x408]'), ('0x6f2a2344', '33db', 'xor', 'ebx, ebx'), ('0x6f2a2346', '50', 'push', 'eax'), ('0x6f2a2347', '57', 'push', 'edi'), ('0x6f2a2348', '56', 'push', 'esi'), ('0x6f2a2349', '6800060000', 'push', '0x600'), ('0x6f2a234e', '899df8fbffff', 'mov', 'dword ptr [ebp - 0x408], ebx'), ('0x6f2a2354', 'e897d1e2ff', 'call', '0x6f0cf4f0'), ('0x6f2a2359', '399df8fbffff', 'cmp', 'dword ptr [ebp - 0x408], ebx'), ('0x6f2a235f', '7451', 'je', '0x6f2a23b2'), ('0x6f2a2361', 'bb01000000', 'mov', 'ebx, 1'), ('0x6f2a2366', 'eb08', 'jmp', '0x6f2a2370'), ('0x6f2a2368', '8da42400000000', 'lea', 'esp, [esp]'), ('0x6f2a236f', '90', 'nop', ''), ('0x6f2a2370', '6800040000', 'push', '0x400'), ('0x6f2a2375', '56', 'push', 'esi'), ('0x6f2a2376', '8d85fcfbffff', 'lea', 'eax, [ebp - 0x404]'), ('0x6f2a237c', '50', 'push', 'eax'), ('0x6f2a237d', 'e8b2e2e7ff', 'call', '0x6f120634'), ('0x6f2a2382', '8d85f8fbffff', 'lea', 'eax, [ebp - 0x408]'), ('0x6f2a2388', '50', 'push', 'eax'), ('0x6f2a2389', '57', 'push', 'edi'), ('0x6f2a238a', '56', 'push', 'esi'), ('0x6f2a238b', '6800060000', 'push', '0x600'), ('0x6f2a2390', '8d85fcfbffff', 'lea', 'eax, [ebp - 0x404]'), ('0x6f2a2396', '50', 'push', 'eax'), ('0x6f2a2397', 'e846e3e7ff', 'call', '0x6f1206e2'), ('0x6f2a239c', '8bd0', 'mov', 'edx, eax'), ('0x6f2a239e', '8d8dfcfbffff', 'lea', 'ecx, [ebp - 0x404]'), ('0x6f2a23a4', 'e847d1e2ff', 'call', '0x6f0cf4f0'), ('0x6f2a23a9', '83bdf8fbffff00', 'cmp', 'dword ptr [ebp - 0x408], 0'), ('0x6f2a23b0', '75be', 'jne', '0x6f2a2370'), ('0x6f2a23b2', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'), ('0x6f2a23b5', '8bc3', 'mov', 'eax, ebx'), ('0x6f2a23b7', '5b', 'pop', 'ebx'), ('0x6f2a23b8', '5f', 'pop', 'edi'), ('0x6f2a23b9', '33cd', 'xor', 'ecx, ebp'), ('0x6f2a23bb', '5e', 'pop', 'esi'), ('0x6f2a23bc', 'e864ed4c00', 'call', '0x6f771125'), ('0x6f2a23c1', '8be5', 'mov', 'esp, ebp'), ('0x6f2a23c3', '5d', 'pop', 'ebp'), ('0x6f2a23c4', 'c20800', 'ret', '8')]
ck("E3.a2300_seq", [tuple(x) for x in seq30] == [tuple(x) for x in P_A2300], "seq69")
_rets = [(a, ops) for (a, hx, mn, ops) in seq30 if mn == "ret"]
ck("E3.a2300_rets", _rets == [('0x6f2a233a', '8'), ('0x6f2a23c4', '8')], "ret 8 x2（E-0294 对合）")
_c30 = [(a, ops) for (a, hx, mn, ops) in seq30 if mn == "call" and ops.startswith("0x")]
ck("E3.a2300_calls6", _c30 == [('0x6f2a2332', '0x6f771125'), ('0x6f2a2354', '0x6f0cf4f0'),
                               ('0x6f2a237d', '0x6f120634'), ('0x6f2a2397', '0x6f1206e2'),
                               ('0x6f2a23a4', '0x6f0cf4f0'), ('0x6f2a23bc', '0x6f771125')],
   "E-0246 批 ab S12『E8 6 站』join")
_b30 = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq30}
ck("E3.a2300_600", _b30[0x6F2A2349][3] == '0x600', "flags 0x600（e0331 Q11(b)）")
ck("E3.a2300_400", _b30[0x6F2A2370][3] == '0x400', "copy cap 0x400")
ck("E3.a2300_loop", _b30[0x6F2A2359][3] == 'dword ptr [ebp - 0x408], ebx' and
   _b30[0x6F2A23A9][3] == 'dword ptr [ebp - 0x408], 0', "strip loop until clean")
_c30c = census(0x6F2A2300)
ck("E3.a2300_census", len(_c30c) == 27 and all(k == 'E8' for _, k in _c30c)
   and (0x6F2A258A, 'E8') in _c30c and (0x6F351750, 'E8') in _c30c, "27 E8 callers·含 0x6f2a2540/e246ab 站")

# ============ E4 ⑤ case17/19 臂宿主语义 ============
P_ARM17 = [('0x6f2968ab', '6a01', 'push', '1'), ('0x6f2968ad', '8d8e70010000', 'lea', 'ecx, [esi + 0x170]'), ('0x6f2968b3', 'e848a55200', 'call', '0x6f7c0e00'), ('0x6f2968b8', '8b8ee4010000', 'mov', 'ecx, dword ptr [esi + 0x1e4]'), ('0x6f2968be', '6a00', 'push', '0'), ('0x6f2968c0', '6a00', 'push', '0'), ('0x6f2968c2', 'e88961e0ff', 'call', '0x6f09ca50'), ('0x6f2968c7', '8b8ee4010000', 'mov', 'ecx, dword ptr [esi + 0x1e4]'), ('0x6f2968cd', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f2968cf', 'ff90d4000000', 'call', 'dword ptr [eax + 0xd4]'), ('0x6f2968d5', '6a00', 'push', '0'), ('0x6f2968d7', 'bac893976f', 'mov', 'edx, 0x6f9793c8'), ('0x6f2968dc', 'b9dc93976f', 'mov', 'ecx, 0x6f9793dc'), ('0x6f2968e1', 'e80a3ad9ff', 'call', '0x6f02a2f0'), ('0x6f2968e6', '6a10', 'push', '0x10'), ('0x6f2968e8', '56', 'push', 'esi'), ('0x6f2968e9', '51', 'push', 'ecx'), ('0x6f2968ea', 'd95d08', 'fstp', 'dword ptr [ebp + 8]'), ('0x6f2968ed', 'f30f104508', 'movss', 'xmm0, dword ptr [ebp + 8]'), ('0x6f2968f2', '8d8ea0010000', 'lea', 'ecx, [esi + 0x1a0]'), ('0x6f2968f8', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'), ('0x6f2968fd', 'ffb6e4010000', 'push', 'dword ptr [esi + 0x1e4]'), ('0x6f296903', 'e8a8b90800', 'call', '0x6f3222b0'), ('0x6f296908', 'b801000000', 'mov', 'eax, 1'), ('0x6f29690d', '5e', 'pop', 'esi'), ('0x6f29690e', '5d', 'pop', 'ebp'), ('0x6f29690f', 'c20400', 'ret', '4')]
seqa, enda, kinda, _ = walk(0x6F2968AB)
ck("E4.arm17_seg", [tuple(x) for x in seqa[:len(P_ARM17)]] == [tuple(x) for x in P_ARM17]
   and P_ARM17[-1][0] == '0x6f29690f' and P_ARM17[-1][2] == 'ret', "case17 arm [0x6f2968ab,0x6f296912)")
_c17 = [(a, ops) for (a, hx, mn, ops) in P_ARM17 if mn == "call"]
ck("E4.arm17_calls", _c17 == [('0x6f2968b3', '0x6f7c0e00'), ('0x6f2968c2', '0x6f09ca50'),
                              ('0x6f2968cf', 'dword ptr [eax + 0xd4]'), ('0x6f2968e1', '0x6f02a2f0'),
                              ('0x6f296903', '0x6f3222b0')], "e0114 case17 机制定 join")
P_ARM19 = [('0x6f29695d', '8b8e7c010000', 'mov', 'ecx, dword ptr [esi + 0x17c]'), ('0x6f296963', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f296965', 'ff90d0000000', 'call', 'dword ptr [eax + 0xd0]'), ('0x6f29696b', '8bce', 'mov', 'ecx, esi'), ('0x6f29696d', 'e88e5dffff', 'call', '0x6f28c700'), ('0x6f296972', 'b801000000', 'mov', 'eax, 1'), ('0x6f296977', '5e', 'pop', 'esi'), ('0x6f296978', '5d', 'pop', 'ebp'), ('0x6f296979', 'c20400', 'ret', '4')]
seqb, endb, kindb, _ = walk(0x6F29695D)
ck("E4.arm19_seg", [tuple(x) for x in seqb[:len(P_ARM19)]] == [tuple(x) for x in P_ARM19]
   and P_ARM19[-1][0] == '0x6f296979' and P_ARM19[-1][2] == 'ret', "case19 arm [0x6f29695d,0x6f29697c)")
_c19 = [(a, ops) for (a, hx, mn, ops) in P_ARM19 if mn == "call"]
ck("E4.arm19_calls", _c19 == [('0x6f296965', 'dword ptr [eax + 0xd0]'), ('0x6f29696d', '0x6f28c700')],
   "e0114 case19 join")
# FUN_6f7c0e00 own-body（e0121 事实⑤ 静态钉）
seqc0, endc0, kindc0, _ = walk(0x6F7C0E00)
ck("E4.c0e00_ext", hex(endc0) == "0x6f7c0e92" and kindc0 == "ret_cc14" and len(seqc0) == 55, "ext 146B/55")
P_C0E00 = [('0x6f7c0e00', '55', 'push', 'ebp'), ('0x6f7c0e01', '8bec', 'mov', 'ebp, esp'), ('0x6f7c0e03', '6aff', 'push', '-1'), ('0x6f7c0e05', '685092936f', 'push', '0x6f939250'), ('0x6f7c0e0a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f7c0e10', '50', 'push', 'eax'), ('0x6f7c0e11', '51', 'push', 'ecx'), ('0x6f7c0e12', '53', 'push', 'ebx'), ('0x6f7c0e13', '56', 'push', 'esi'), ('0x6f7c0e14', '57', 'push', 'edi'), ('0x6f7c0e15', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f7c0e1a', '33c5', 'xor', 'eax, ebp'), ('0x6f7c0e1c', '50', 'push', 'eax'), ('0x6f7c0e1d', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f7c0e20', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f7c0e26', '8b7108', 'mov', 'esi, dword ptr [ecx + 8]'), ('0x6f7c0e29', '8d4104', 'lea', 'eax, [ecx + 4]'), ('0x6f7c0e2c', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'), ('0x6f7c0e2f', '85f6', 'test', 'esi, esi'), ('0x6f7c0e31', '7e4b', 'jle', '0x6f7c0e7e'), ('0x6f7c0e33', '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'), ('0x6f7c0e36', '8bdf', 'mov', 'ebx, edi'), ('0x6f7c0e38', '83e301', 'and', 'ebx, 1'), ('0x6f7c0e3b', '83e702', 'and', 'edi, 2'), ('0x6f7c0e3e', '8bff', 'mov', 'edi, edi'), ('0x6f7c0e40', '85db', 'test', 'ebx, ebx'), ('0x6f7c0e42', '740e', 'je', '0x6f7c0e52'), ('0x6f7c0e44', '8b4e10', 'mov', 'ecx, dword ptr [esi + 0x10]'), ('0x6f7c0e47', 'ff7608', 'push', 'dword ptr [esi + 8]'), ('0x6f7c0e4a', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f7c0e4c', 'ff900c010000', 'call', 'dword ptr [eax + 0x10c]'), ('0x6f7c0e52', '85ff', 'test', 'edi, edi'), ('0x6f7c0e54', '7419', 'je', '0x6f7c0e6f'), ('0x6f7c0e56', '837e0c00', 'cmp', 'dword ptr [esi + 0xc], 0'), ('0x6f7c0e5a', '8b4e10', 'mov', 'ecx, dword ptr [esi + 0x10]'), ('0x6f7c0e5d', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f7c0e5f', '7408', 'je', '0x6f7c0e69'), ('0x6f7c0e61', 'ff90d4000000', 'call', 'dword ptr [eax + 0xd4]'), ('0x6f7c0e67', 'eb06', 'jmp', '0x6f7c0e6f'), ('0x6f7c0e69', 'ff90d0000000', 'call', 'dword ptr [eax + 0xd0]'), ('0x6f7c0e6f', '8b45f0', 'mov', 'eax, dword ptr [ebp - 0x10]'), ('0x6f7c0e72', '85f6', 'test', 'esi, esi'), ('0x6f7c0e74', '0f45c6', 'cmovne', 'eax, esi'), ('0x6f7c0e77', '8b7004', 'mov', 'esi, dword ptr [eax + 4]'), ('0x6f7c0e7a', '85f6', 'test', 'esi, esi'), ('0x6f7c0e7c', '7fc2', 'jg', '0x6f7c0e40'), ('0x6f7c0e7e', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f7c0e81', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f7c0e88', '59', 'pop', 'ecx'), ('0x6f7c0e89', '5f', 'pop', 'edi'), ('0x6f7c0e8a', '5e', 'pop', 'esi'), ('0x6f7c0e8b', '5b', 'pop', 'ebx'), ('0x6f7c0e8c', '8be5', 'mov', 'esp, ebp'), ('0x6f7c0e8e', '5d', 'pop', 'ebp'), ('0x6f7c0e8f', 'c20400', 'ret', '4')]
ck("E4.c0e00_seq", [tuple(x) for x in seqc0] == [tuple(x) for x in P_C0E00], "seq55")
_cc0 = [(a, ops) for (a, hx, mn, ops) in seqc0 if mn == "call"]
ck("E4.c0e00_vt", _cc0 == [('0x6f7c0e4c', 'dword ptr [eax + 0x10c]'), ('0x6f7c0e61', 'dword ptr [eax + 0xd4]'),
                           ('0x6f7c0e69', 'dword ptr [eax + 0xd0]')], "bit0->slot67 / bit1->vt52/53（e0121 事实⑤）")
_c0c = census(0x6F7C0E00)
ck("E4.c0e00_census", len(_c0c) == 59 and all(k == 'E8' for _, k in _c0c), "59 E8 callers")
# FUN_6f28c700 own-body（e0114/e0306/e0338 join）
seqc7, endc7, kindc7, _ = walk(0x6F28C700)
ck("E4.c700_ext", hex(endc7) == "0x6f28c782" and kindc7 == "ret_cc14" and len(seqc7) == 40, "ext 130B/40")
P_C700 = [('0x6f28c700', '55', 'push', 'ebp'), ('0x6f28c701', '8bec', 'mov', 'ebp, esp'), ('0x6f28c703', '83ec18', 'sub', 'esp, 0x18'), ('0x6f28c706', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f28c70b', '33c5', 'xor', 'eax, ebp'), ('0x6f28c70d', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'), ('0x6f28c710', '56', 'push', 'esi'), ('0x6f28c711', '8bf1', 'mov', 'esi, ecx'), ('0x6f28c713', '83be6c01000003', 'cmp', 'dword ptr [esi + 0x16c], 3'), ('0x6f28c71a', '7507', 'jne', '0x6f28c723'), ('0x6f28c71c', 'b904000000', 'mov', 'ecx, 4'), ('0x6f28c721', 'eb31', 'jmp', '0x6f28c754'), ('0x6f28c723', '6a00', 'push', '0'), ('0x6f28c725', '6a00', 'push', '0'), ('0x6f28c727', '6a00', 'push', '0'), ('0x6f28c729', '6a03', 'push', '3'), ('0x6f28c72b', '8d55f0', 'lea', 'edx, [ebp - 0x10]'), ('0x6f28c72e', 'c745f017000000', 'mov', 'dword ptr [ebp - 0x10], 0x17'), ('0x6f28c735', 'b901000000', 'mov', 'ecx, 1'), ('0x6f28c73a', 'c745f403000000', 'mov', 'dword ptr [ebp - 0xc], 3'), ('0x6f28c741', 'c745f804000000', 'mov', 'dword ptr [ebp - 8], 4'), ('0x6f28c748', 'e813cf0500', 'call', '0x6f2e9660'), ('0x6f28c74d', 'ddd8', 'fstp', 'st(0)'), ('0x6f28c74f', 'b902000000', 'mov', 'ecx, 2'), ('0x6f28c754', '6a16', 'push', '0x16'), ('0x6f28c756', '56', 'push', 'esi'), ('0x6f28c757', '6a00', 'push', '0'), ('0x6f28c759', '6a02', 'push', '2'), ('0x6f28c75b', '8d55e8', 'lea', 'edx, [ebp - 0x18]'), ('0x6f28c75e', 'c745e817000000', 'mov', 'dword ptr [ebp - 0x18], 0x17'), ('0x6f28c765', 'c745ec01000000', 'mov', 'dword ptr [ebp - 0x14], 1'), ('0x6f28c76c', 'e8efce0500', 'call', '0x6f2e9660'), ('0x6f28c771', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'), ('0x6f28c774', 'ddd8', 'fstp', 'st(0)'), ('0x6f28c776', '33cd', 'xor', 'ecx, ebp'), ('0x6f28c778', '5e', 'pop', 'esi'), ('0x6f28c779', 'e8a7494e00', 'call', '0x6f771125'), ('0x6f28c77e', '8be5', 'mov', 'esp, ebp'), ('0x6f28c780', '5d', 'pop', 'ebp'), ('0x6f28c781', 'c3', 'ret', '')]
ck("E4.c700_seq", [tuple(x) for x in seqc7] == [tuple(x) for x in P_C700], "seq40")
_bc7 = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seqc7}
ck("E4.c700_gate", _bc7[0x6F28C713][3] == 'dword ptr [esi + 0x16c], 3', "+0x16c!=3 门（e0114 join）")
ck("E4.c700_calls", [ops for (a, hx, mn, ops) in seqc7 if mn == "call" and ops.startswith("0x")] ==
   ['0x6f2e9660', '0x6f2e9660', '0x6f771125'], "两 0x6f2e9660 站（(3,0)/(2,0,this,0x16)）")
_c7c = census(0x6F28C700)
ck("E4.c700_census", _c7c == [(0x6F29696D, 'E8')], "census 恰 1＝case19 臂站（e0338 触发码族域）")

# ============ E5 母本 provenance join（HEAD blob） ============
def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None

ck("E5.r508_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist6_ev.py") or b"").hexdigest()
   == "f6c84e736af611385a813f5f576d795ec2b9ce1f230581bc5e6bd45bb8d6b097", "sha256")
ck("E5.r508_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist6-ev.txt") or b"").hexdigest()
   == "dda0966110bdabec2f9ceec28092e21bb903aeffa401dfe6ab9661c8d651cbe1", "sha256")
ck("E5.e0273", _blob("docs/evidence/e0273.md") and "增补·MENU-MAPLIST6-EV".encode("utf-8") in _blob("docs/evidence/e0273.md"), "R508 节 join")
ck("E5.cwire_apply", _blob("evidence/summaries/menu-cwire-ev.txt") and "== APPLY 0x6F29BDD0".encode("utf-8") in _blob("evidence/summaries/menu-cwire-ev.txt"), "APPLY dump join")
ck("E5.e0316_fundomain", _blob("docs/evidence/e0316.md") and "Fundomain 勘正".encode("utf-8") in _blob("docs/evidence/e0316.md"), "e0316 勘正 join")
ck("E5.e0289_mislabels", _blob("docs/evidence/e0289.md") and "四联音量".encode("utf-8") in _blob("docs/evidence/e0289.md")
   and "档案行装载体".encode("utf-8") in _blob("docs/evidence/e0289.md"), "E-0289 标签 provenance（本窗勘正对象）")
ck("E5.e0009", _blob("evidence/summaries/e0009-prefs-table.txt") and all(t.encode("utf-8") in _blob("evidence/summaries/e0009-prefs-table.txt") for t in ("reswidth", "resheight", "colordepth", "adapter")), "pref id 0..3 名 join")
ck("E5.e0328_ev36", _blob("docs/evidence/e0328.md") and "0x6f0b4230 分体".encode("utf-8") in _blob("docs/evidence/e0328.md"), "分体既档 join")
ck("E5.e0313h", _blob("evidence/summaries/e0313h-fhdrv-ev3-static.txt") and "0x6f0b42b8[heur 0x6f0b41a0]".encode("utf-8") in _blob("evidence/summaries/e0313h-fhdrv-ev3-static.txt"), "heur host provenance")
ck("E5.e0325m", _blob("evidence/summaries/e0325m-focusres-ev.txt") and "host=0x6f0b41a0".encode("utf-8") in _blob("evidence/summaries/e0325m-focusres-ev.txt"), "host attribution provenance")
ck("E5.e0114", _blob("evidence/summaries/e0114-screen-event-semantics.txt") and "档案应用/错误提示".encode("utf-8") in _blob("evidence/summaries/e0114-screen-event-semantics.txt")
   and "case 0x13 ( 19) [非FDF通道] 非FDF通道 → 0x6f28c700".encode("utf-8") in _blob("evidence/summaries/e0114-screen-event-semantics.txt"), "case0x0d/case0x13 join")
ck("E5.e0306c", _blob("evidence/summaries/e0306c-screens-seq-emu.txt") and "E5 屏 3 Options 退场 FUN_6f28c700".encode("utf-8") in _blob("evidence/summaries/e0306c-screens-seq-emu.txt"), "emu join")
ck("E5.e0338", _blob("docs/evidence/e0338.md") and "FUN_6f28c700".encode("utf-8") in _blob("docs/evidence/e0338.md"), "触发码族 join")
ck("E5.e246ab", _blob("evidence/summaries/e246ab-armseq.txt") and "S15 FUN_6f2a2300 [0x6f2a2300,0x6f2a23c7) 199B/69".encode("utf-8") in _blob("evidence/summaries/e246ab-armseq.txt"), "批 ab S15 join")
ck("E5.e246ac", _blob("evidence/summaries/e246ac-armseq5.txt") and "S3 X_2a2300 既档 extent/sha 复钉".encode("utf-8") in _blob("evidence/summaries/e246ac-armseq5.txt"), "批 ac S3 join")
ck("E5.e0331", _blob("docs/evidence/e0331.md") and "0x6f2a2540..0x6f2a26a1".encode("utf-8") in _blob("docs/evidence/e0331.md")
   and "0x600".encode("utf-8") in _blob("docs/evidence/e0331.md"), "Q11(b) join")
ck("E5.e0325", _blob("docs/evidence/e0325.md") and "SANITIZE_CHAT_MSG_FN=0x6f2a2300".encode("utf-8") in _blob("docs/evidence/e0325.md"), "E-0325 join")
ck("E5.e0121", _blob("docs/evidence/e0121.md") and "FUN_6f7c0e00(mask)=控制集链".encode("utf-8") in _blob("docs/evidence/e0121.md"), "e0121 事实⑤ join")
ck("E5.e0126", _blob("docs/evidence/e0126.md") and "FUN_6f7c0e00".encode("utf-8") in _blob("docs/evidence/e0126.md"), "e0126 join")
ck("E5.e0315", _blob("docs/evidence/e0315.md") and "0x6f0b36e0".encode("utf-8") in _blob("docs/evidence/e0315.md"), "CMenu::SelectIndex join")

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST7-EV 摘要（menu 台账 R509·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R508 沿留四件（②0x6f29be80 第三 caller 宿主体 ③0x6f0b41a0 列表选中原语 ④0x6f2a2300 测宽核心体复钉 ⑤case17/19 臂宿主语义）")
    A.append("")
    A.append("== ② FUN_6f29be20＝分辨率装载匹配体（R508 沿留② 闭合＋E-0289/E-0114/E-0273 标签勘正链三件） ==")
    A.append("  [0x6f29be20,0x6f29be8e) ret_cc2 49 条 110B 全 SEQ 钉（head 558bec515356）＝FUN_6f027ad0 取模式表（0x6fbb80c4·BSS 运行期填充·[+4]=数/+8]=行基 0x1c 步）→0x6f0b41a0([ebx+0x258],0) 菜单复位选 0→四字段行匹配环 {row+8==arg1,reswidth·row+0xc==arg2,resheight·row+0x10==arg3,colordepth·row+0==arg4,adapter（E-0009 表 id 0..3 名既档 join）}→命中 0x6f29bdd0(edx=行号) 应用＝R508 census 三站第三宿主就此定谳")
    A.append("  census(0x6f29bdd0)=3 E8 {0x6f296110∈0x6f296100 回滚体·0x6f298682∈0x6f298630 case13 臂宿主·0x6f29be80∈FUN_6f29be20}；census(FUN_6f29be20)=1 E8 {0x6f295359∈FUN_6f295030 装载主体}＝装载链闭环")
    A.append("  装载站窗＝FUN_6f295030 内 FUN_6f023ed0 读偏好 id {0,1,2,3} 四站 {0x6f29531f/0x6f29532c/0x6f295339/0x6f295346}→push 序 [ebp-0x34]/[-0x40]/[-0x3c]/[-0x38]（id3,id2,id1,id0）→call@0x6f295359")
    A.append("  行名格式串 0x6f97941c='%dx%dx%d'（机读直证）＝FUN_6f28da40 push@0x6f28da63（显示模式名 w×h×d）＝**E-0289 事实④『档案行装载体』勘正＝显示模式行装载体**")
    A.append("  行装载体 FUN_6f299570 [0x6f299570,0x6f299774) ret_cc12 160 条（calls {0x6f027ad0/0x6f0b3130/0x6f28da40/0x6f0b3af0/0x6f02a6e0/0x6f1205ce/0x6f324ad0/0x6f09ce60}·[ebx+0x258] 读 x6）＝行 AddItem 进 ResolutionMenu")
    A.append("  slot55 装载站＝0x6f2906d1 mov [esi+0x258],eax（名 0x6f979698='ResolutionMenu' FUN_6f09ef40 查名）＋事件注册 0x6f290bf6 push 0xd→0x6f0b4070＝w33『ResolutionMenu+0x258→0xd』映射机读直证")
    A.append("  判别体＝FUN_6f0e3180 [0x6f0e3180,0x6f0e3186) 2 条（mov eax,[0x6fb665c4] 全局选中 getter）＋FUN_6f0e3290 [0x6f0e3290,0x6f0e3309) ret_cc7 42 条（[0x6fbc5420] vt+0x14 模式切换站 0x6f0e32d7·成后 [0x6fb665c4]=新 idx）＝R507『模式重切换』读法机读坐实")
    A.append("  case13 臂宿主 FUN_6f298630 [0x6f298630,0x6f29869c) ret_cc4 34 条＝menu.selected_index [+0x258]+0x1f0→[+0x264][idx] 模式行号→表行 +0x18 视频系统模式号→FUN_6f0e3290 切换；成功==0→0x6f29bdd0([+0x1ec]) 回选中·失败→0x6f29e790 确认弹窗 spawner＝**E-0114 case0x0d『档案应用/错误提示』勘正＝显示模式应用/切换失败确认弹窗**＋**R508『档案选中应用体/档案 id 表』勘正＝ResolutionMenu 显示模式选中应用体/模式行号数组**（e0316 Fundomain 勘正机读闭环）＋**E-0289 事实⑤『四联音量 id {0,1,2,3}』勘正＝分辨率四元组（reswidth/resheight/colordepth/adapter）装载匹配**")
    A.append("")
    A.append("== ③ FUN_6f0b41a0＝列表选中（SelectIndex）原语（R508 沿留③ 闭合） ==")
    A.append("  [0x6f0b41a0,0x6f0b4230) ret_seamless_prologue 46 条 144B 全 SEQ 钉（next prologue=0x6f0b4230＝e0328-ev36『真宿主=0x6f0b4230 分体』既档机读对合）＝[+0x1f0]=idx 写选中→0x6f0b36e0([+0x1ec],idx) 内层 CMenu::SelectIndex 转发（e0315④ 三域 join {+0x1ec=内层 CMenu*/+0x1f0=selected_index}）→0x6f0be380(0x100) 门→-1 支 SetText('') / 正常支 0x6f0b32f0 取项文本→0x6f0b2470 包装→0x6f0aa130 SetText([+0x1e4] 显示文本帧)→0x6f1205ce delete 释放＝**业务名＝CPopupMenu 域组合菜单 SelectIndex 视觉选中原语**")
    A.append("  bytes@0x6f0b41a6=56 8b f1 50＝e0328-ev36『0x6f0b41a6 假命中=56 8b f1 体中位误配』解释机证")
    A.append("  census=57 站 {E8 47＋E9 10}＝**R508 沿留③『60 站面』机器读数勘正候选（57≠60·两通道机器计数）**；含本面两站 {0x6f29be0a∈0x6f29bdd0·0x6f29be3e∈FUN_6f29be20}")
    A.append("  分体域窗＝0x6f0b4230 体 [0x6f0b4230,0x6f0b427a) jmp_tail_cc6 22 条（E9 尾跳 x2 {0x6f0b4256/0x6f0b4275}→0x6f0bf4f0＝e0328-ev36 既档对合）·E8/E9 直调=0；站 0x6f0b4261（test [ecx+0xb0],3）∈本分体＝**e0325m『host=0x6f0b41a0』行勘正候选**；站 0x6f0b42b8 宿主回扫＝0x6f0b42b5 六条微体 [0x6f0b42b5,0x6f0b42c9) ret_cc7＝**e0313h『heur 0x6f0b41a0』宿主勘正候选**")
    A.append("")
    A.append("== ④ FUN_6f2a2300＝色码剥离规整核心体（E-0246 批 ab S15 既档复钉＋e0331 Q11(b) join·R508 沿留④ 闭合） ==")
    A.append("  [0x6f2a2300,0x6f2a23c7) ret_cc9 69 条 199B 全 SEQ 复钉＝E-0246 批 ab S15『199B/69 条』＋批 ac S3 复钉既档零漂移；ret 8 x2 {0x6f2a233a 早退/0x6f2a23c4 尾}＝E-0294 对合")
    A.append("  体内 E8 恰 6 站 {0x6f771125 x2 cookie/0x6f0cf4f0 x2 剥离/0x6f120634 #501/0x6f1206e2 #506}＝E-0246 批 ab S12『E8 6 站』join；flags 0x600@0x6f2a2349＋cap 0x400@0x6f2a2370＋剥净循环站 {0x6f2a2359/0x6f2a23a9}＝e0331 Q11(b)『flags 0x600·循环至无色码』机读对合；caller census=27 E8（含 0x6f2a258a∈0x6f2a2540/0x6f351750∈e246ab 站）")
    A.append("")
    A.append("== ⑤ case17/19 臂宿主语义（R508 沿留⑤ 闭合） ==")
    A.append("  case17 臂 [0x6f2968ab,0x6f296912) 27 条段 SEQ 钉＝calls {0x6f7c0e00@0x6f2968b3/0x6f09ca50@0x6f2968c2/vt+0xd4@0x6f2968cf/0x6f02a2f0@0x6f2968e1/0x6f3222b0@0x6f296903}＝e0114 case0x11『机制定』全形机读对合（e0328-ev31 已给 0x6f09ca50 own-body 72B/31 既档）")
    A.append("  case19 臂 [0x6f29695d,0x6f29697c) 9 条段 SEQ 钉＝calls {vt+0xd0@0x6f296965/0x6f28c700@0x6f29696d}＝e0114 case0x13『定』对合")
    A.append("  FUN_6f7c0e00 own-body [0x6f7c0e00,0x6f7c0e92) ret_cc14 55 条 146B 全 SEQ 钉＝体内恰三虚调 {vt+0x10c(slot67)@0x6f7c0e4c/vt+0xd4@0x6f7c0e61/vt+0xd0@0x6f7c0e69}＝e0121 事实⑤『bit0→vt+0x10c/bit1→vt+0xd0/d4』静态机读坐实（e0126 LS case0 成功支 FUN_6f7c0e00(3) join）·census 59 E8")
    A.append("  FUN_6f28c700 own-body [0x6f28c700,0x6f28c782) ret_cc14 40 条 130B 全 SEQ 钉＝cmp [esi+0x16c],3 门@0x6f28c713＋FUN_6f2e9660 两站 {0x6f28c748/0x6f28c76c}（(3,0)/(2,0,this,0x16) 入场 id 0x16）＋cookie 尾＝e0114 case0x13『定』＋e0306c E5 emu 断言（tab==3/≠3 两支）既档静态对合·census 恰 1 {0x6f29696d∈case19 臂}＝e0338 触发码族域唯一静态触发点")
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
