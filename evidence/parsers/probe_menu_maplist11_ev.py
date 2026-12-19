# probe_menu_maplist11_ev.py -- MENU-MAPLIST8-EV 续棒（menu 台账 R514·证据节名 MENU-MAPLIST11-EV）零桥 capstone PE 直读取证探针
#   面：R512 沿留①②④＝①slot9 钩调用契约（帧工厂 FUN_6f0907f0 站 0x6f09084d·CSimpleFrame 族 19 覆写体全表·CReplayPanel 创建路径）
#     ②观察者分派体 FUN_6f3a0660 own-body（跳表 9 臂·0xe0064..0x6c 消费臂）④FUN_6f0bba40 91 条全 SEQ。全部钉值来自本机 capstone 对
#     Game.dll 真字节的机械读数（生成器 .local/menu-maplist8-ev-r514/build_probe11.py 机械产出零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist11_ev.py [--write] [--check]

import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist11-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（R512 探针 harness 复用·SUMMARY_PATH 换新） ============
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


# ============ 共享助手（zb2 源整段内嵌·builder 与探针同源） ============
import struct


def sec_of(va):
    for (_n, sva, vsize, r0, rsize) in SECS:
        if sva <= va < sva + vsize:
            return _n
    return None


def is_text_ptr(v):
    return v is not None and 0x6F001000 <= v < 0x6F94E000 and sec_of(v) == ".text"


def rva_backed(va):
    for (_n, sva, vsize, r0, rsize) in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return True
    return False


def insns_from(start, stop_va, maxn=20000):
    seq = []
    va = start
    while va <= stop_va:
        b = raw(va, 16)
        if b is None or len(b) < 1 or b[0] == 0xCC:
            return seq, False
        try:
            ins = next(MD.disasm(b, va))
        except StopIteration:
            return seq, False
        seq.append((hex(ins.address), ins.bytes.hex(), ins.mnemonic, ins.op_str))
        if va == stop_va:
            return seq, True
        va += ins.size
        if len(seq) > maxn:
            return seq, False
    return seq, False


def decode_range(start, end):
    """[start,end) 线性解码（遇 CC/坏解即停）"""
    seq = []
    va = start
    while va < end:
        b = raw(va, 16)
        if b is None or b[0] == 0xCC:
            break
        try:
            ins = next(MD.disasm(b, va))
        except StopIteration:
            break
        seq.append((hex(ins.address), ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    return seq


def host_of_site(site):
    """站宿主：自站回扫「前置字节 0xCC·首字节非 CC·prologue_like」最近候选·线性解码须恰落站首"""
    off = va2off(site)
    for back in range(1, 0x6000):
        o = off - back
        if o < 0:
            break
        if DATA[o] != 0xCC and DATA[o - 1] == 0xCC:
            cand = site - back
            if prologue_like(raw(cand, 8)) is None:
                continue
            seq, ok = insns_from(cand, site)
            if ok:
                return cand, seq
    return None, None


REG8 = {0x50: "eax", 0x51: "ecx", 0x52: "edx", 0x53: "ebx", 0x55: "ebp", 0x56: "esi", 0x57: "edi"}


def census_slot9():
    """全 .text call dword ptr [reg+0x24] 站普查（disp8/disp32 两形·esp SIB 形排除）＋指令边界验证＋宿主归容"""
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    sites = []
    for i in range(len(tb) - 7):
        if tb[i] != 0xFF:
            continue
        m = tb[i + 1]
        if 0x50 <= m <= 0x57 and m != 0x54 and tb[i + 2] == 0x24:
            sites.append((TEXT_VA + i, "d8"))
        elif 0x90 <= m <= 0x97 and m != 0x94 and tb[i + 2:i + 6] == b"\x24\x00\x00\x00":
            sites.append((TEXT_VA + i, "d32"))
    valid = []
    for (va, form) in sites:
        b = raw(va, 8)
        reg = REG8.get(b[1] if form == "d8" else b[1] - 0x40)
        host, seq = host_of_site(va)
        if host is None:
            valid.append([va, form, reg, None, False])
            continue
        last = seq[-1]
        ok = last[2] == "call" and (("ptr [%s + 0x24]" % reg) in last[3]) and int(last[0], 16) == va
        valid.append([va, form, reg, host, bool(ok)])
    return sites, valid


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
    """vt-4 → COL（sig 0）→ TD（COL+12）→ CHD（COL+16）→ BCD 数组：[(基类名, mdisp)]"""
    col = u32(vt - 4)
    if col is None or u32(col) != 0:
        return None
    td = u32(col + 12)
    chd = u32(col + 16)
    nb = u32(chd + 8)
    arr = u32(chd + 12)
    out = []
    for i in range(nb):
        bcd = u32(arr + 4 * i)
        out.append((read_cstr(u32(bcd) + 8, 80), struct.unpack("<i", struct.pack("<I", u32(bcd + 8)))[0]))
    return out


def family_scan(base_name):
    """基链含 base_name 的类全表：.rdata/.data 内 COL 候选（sig 0·+12 TD 名 .?AV·+16 CHD sig 0）→ 主 vtable（COL 引用+4·≥10 槽）
    返回行 (类名, 基类名元组, vt, 槽数, slot9)"""
    found = {}
    for (_n, sva, vsize, r0, rsize) in SECS:
        if r0 == 0 or rsize == 0 or _n not in (".rdata", ".data"):
            continue
        for off in range(0, rsize - 16, 4):
            col = sva + off
            if u32(col) != 0:
                continue
            td = u32(col + 12)
            chd = u32(col + 16)
            if td is None or chd is None or not rva_backed(td) or not rva_backed(chd):
                continue
            nm = read_cstr(td + 8, 80)
            if not nm or not nm.startswith(".?AV"):
                continue
            if u32(chd) != 0:
                continue
            nb = u32(chd + 8)
            if not (0 < nb <= 16):
                continue
            arr = u32(chd + 12)
            bases = []
            ok = True
            for i in range(nb):
                bcd = u32(arr + 4 * i)
                if bcd is None or not rva_backed(bcd):
                    ok = False
                    break
                bases.append(read_cstr(u32(bcd) + 8, 80))
            if not ok:
                continue
            found[col] = (nm, tuple(bases))
    fam = {col: v for (col, v) in found.items() if base_name in v[1]}
    rows = []
    for col in fam:
        for (a, _n2) in find_dword_refs(col):
            vt = a + 4
            sl = vt_slots(vt)
            if len(sl) < 10:
                continue
            rows.append((fam[col][0], fam[col][1], vt, len(sl), sl[9]))
    rows.sort(key=lambda r: r[0])
    return len(found), len(fam), rows



def contiguity(seq, start):
    va = start
    for (a, hx, mn, ops) in seq:
        if int(a, 16) != va:
            return False, va - start
        va += len(hx) // 2
    return True, va - start


def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ============ E1 vt slot9（call [reg+0x24]）间接调用站全 .text 普查 ============
_sites, _valid = census_slot9()
_nv = [v for v in _valid if v[3] is not None and v[4]]
_nre = [v for v in _valid if v[3] is None]
_nbad = [v for v in _valid if v[3] is not None and not v[4]]
_hosts = {}
for v in _nv:
    _hosts.setdefault(v[3], []).append(v)
ck("E1.raw", len(_sites) == 459, "disp8/disp32 两形原始候选")
ck("E1.valid", (len(_nv), len(_nre), len(_nbad)) == (451, 8, 0), "指令边界验证 451·宿主未解 8·解码失配 0")
ck("E1.hosts", len(_hosts) == 221, "宿主函数数")
ck("E1.unres", sorted(v[0] for v in _nre) == [1863632680, 1863712093, 1864395992, 1864396008, 1866147647, 1869835252, 1870065864, 1870301952], "宿主未解站表（非白名单序言形）")
_core = sorted(h for h in _hosts if 0x6F090000 <= h < 0x6F0D0000)
ck("E1.core", [(h, sorted(v[0] for v in _hosts[h])) for h in _core] == [(1862862832, [1862862925]), (1862898192, [1862898810]), (1862909488, [1862909737]), (1863032240, [1863032277]), (1863055776, [1863055836]), (1863055920, [1863055955])], "帧核心带（0x6f09xxxx..0x6f0cxxxx）六宿主六站")
_nxt = []
for h in _core:
    for v in _hosts[h]:
        n0 = v[0] + (3 if v[1] == "d8" else 6)
        _nxt.append((v[0], decode_range(n0, n0 + 24)[:3]))
ck("E1.core_next", [(s, [tuple(x) for x in n3]) for (s, n3) in _nxt] == [(1862862925, [('0x6f090850', '85c0', 'test', 'eax, eax'), ('0x6f090852', '7514', 'jne', '0x6f090868'), ('0x6f090854', '8b07', 'mov', 'eax, dword ptr [edi]')]), (1862898810, [('0x6f09947d', '8b5b08', 'mov', 'ebx, dword ptr [ebx + 8]'), ('0x6f099480', '85db', 'test', 'ebx, ebx'), ('0x6f099482', '7ff0', 'jg', '0x6f099474')]), (1862909737, [('0x6f09bf2c', '8b0d889dbb6f', 'mov', 'ecx, dword ptr [0x6fbb9d88]'), ('0x6f09bf32', '85c9', 'test', 'ecx, ecx'), ('0x6f09bf34', '7423', 'je', '0x6f09bf59')]), (1863032277, [('0x6f0b9dd8', '8b7604', 'mov', 'esi, dword ptr [esi + 4]'), ('0x6f0b9ddb', '85f6', 'test', 'esi, esi'), ('0x6f0b9ddd', '7ff1', 'jg', '0x6f0b9dd0')]), (1863055836, [('0x6f0bf9df', 'eb16', 'jmp', '0x6f0bf9f7'), ('0x6f0bf9e1', '8b7d0c', 'mov', 'edi, dword ptr [ebp + 0xc]'), ('0x6f0bf9e4', '397e78', 'cmp', 'dword ptr [esi + 0x78], edi')]), (1863055955, [('0x6f0bfa56', '5d', 'pop', 'ebp'), ('0x6f0bfa57', 'c20400', 'ret', '4')])], "六站后续三指令（机读）")
_chk = [s for (s, n3) in _nxt if [x[2] for x in n3[:2]] == ["test", "jne"]]
ck("E1.boolchk", _chk == [1862862925], "核心带唯一「带返回值检查」站＝帧工厂钩调用")
ck("E1.outside", len(_nv) - sum(len(_hosts[h]) for h in _core) == 445, "带外站 445＝他族 vtable 同号槽（非本面）")

# ============ 结构站（ops 全部机读） ============
GRP = {'F': 1862862832, 'I': 1862862672, 'P': 1862863456, 'C': 1865940096, 'W': 1865715376, 'G': 1865476512, 'T': 1865766432, 'X': 1863039552, 'K': 1866101904, 'Z': 1866093696, 'N': 1866101504, 'M': 1866101680, 'Q': 1862879584, 'Y': 1862885728}
_GSEQ = {g: walk(e, maxn=20000)[0] for (g, e) in GRP.items()}
if True:
    _dA = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in decode_range(0x6F3A0660, 0x6F3A0697) + decode_range(0x6F3A0698, 0x6F3A07AC)}
    _GD = {g: {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq} for (g, seq) in _GSEQ.items()}
    _GD["A"] = _dA
STN = [('F', 'ctor_slot', '0x6f090802', 'eax, dword ptr [ebx + 0x12c]'), ('F', 'ctor_test', '0x6f090808', 'eax, eax'), ('F', 'name_load', '0x6f09080c', 'esi, dword ptr [ebx + 0x2c]'), ('F', 'emptystr', '0x6f09081d', 'ecx, 0x6f950d90'), ('F', 'finder', '0x6f090827', '0x6f090e90'), ('F', 'disp_ecx', '0x6f09082c', 'ecx, edi'), ('F', 'disp_call', '0x6f09082e', 'eax'), ('F', 'owner_src', '0x6f090830', 'ecx, dword ptr [ebx + 0x28]'), ('F', 'frame_eax', '0x6f090833', 'edi, eax'), ('F', 'arg1_load', '0x6f090835', 'esi, dword ptr [ebp + 8]'), ('F', 'arg1_edx', '0x6f090838', 'edx, esi'), ('F', 'push_frame', '0x6f09083a', 'edi'), ('F', 'owner_store', '0x6f09083b', 'dword ptr [edi + 0x78], ecx'), ('F', 'apply_this', '0x6f09083e', 'ecx, ebx'), ('F', 'apply_call', '0x6f090840', '0x6f096160'), ('F', 'hook_arg2', '0x6f090845', 'dword ptr [ebp - 4]'), ('F', 'hook_vt', '0x6f090848', 'edx, dword ptr [edi]'), ('F', 'hook_this', '0x6f09084a', 'ecx, edi'), ('F', 'hook_arg1', '0x6f09084c', 'esi'), ('F', 'hook_call', '0x6f09084d', 'dword ptr [edx + 0x24]'), ('F', 'hook_test', '0x6f090850', 'eax, eax'), ('F', 'hook_jne', '0x6f090852', '0x6f090868'), ('F', 'fail_vt', '0x6f090854', 'eax, dword ptr [edi]'), ('F', 'fail_this', '0x6f090856', 'ecx, edi'), ('F', 'fail_flag', '0x6f090858', '1'), ('F', 'fail_dtor', '0x6f09085a', 'dword ptr [eax + 8]'), ('F', 'fail_zero', '0x6f09085f', 'eax, eax'), ('F', 'fail_ret', '0x6f090865', '4'), ('F', 'ok_eax', '0x6f090868', 'eax, edi'), ('F', 'ok_ret', '0x6f090870', '4'), ('I', 'ctor_slot', '0x6f090767', 'eax, dword ptr [ebx + 0x100]'), ('I', 'finder', '0x6f09078f', '0x6f090e30'), ('I', 'disp_call', '0x6f09079c', 'eax'), ('I', 'setup1', '0x6f0907af', '0x6f095a50'), ('I', 'setup2', '0x6f0907b6', '0x6f091430'), ('I', 'hook_arg2', '0x6f0907bb', 'dword ptr [ebp - 4]'), ('I', 'hook_vt', '0x6f0907be', 'eax, dword ptr [ebx]'), ('I', 'hook_this', '0x6f0907c0', 'ecx, ebx'), ('I', 'hook_arg1', '0x6f0907c2', 'edi'), ('I', 'hook_call', '0x6f0907c3', 'dword ptr [eax + 0xdc]'), ('I', 'hook_test', '0x6f0907c9', 'eax, eax'), ('I', 'hook_jne', '0x6f0907cb', '0x6f0907e4'), ('I', 'fail_flag', '0x6f0907d1', '1'), ('I', 'fail_dtor', '0x6f0907d3', 'dword ptr [eax + 0xd8]'), ('I', 'fail_zero', '0x6f0907db', 'eax, eax'), ('I', 'fail_ret', '0x6f0907e1', '0x10'), ('I', 'ok_eax', '0x6f0907e6', 'eax, ebx'), ('I', 'ok_ret', '0x6f0907ec', '0x10'), ('P', 'registry', '0x6f090a65', 'ecx, 0x6fbb9cfc'), ('P', 'lookup', '0x6f090a6c', '0x6f06aef0'), ('P', 'lookup_test', '0x6f090a71', 'eax, eax'), ('P', 'lookup_je', '0x6f090a73', '0x6f090a8f'), ('P', 'bit27', '0x6f090a75', 'dword ptr [eax + 0x48], 0x8000000'), ('P', 'bit27_je', '0x6f090a7c', '0x6f090a8f'), ('P', 'push_arg', '0x6f090a7e', 'dword ptr [ebp + 8]'), ('P', 'edx_name', '0x6f090a81', 'edx, esi'), ('P', 'ecx_node', '0x6f090a83', 'ecx, eax'), ('P', 'call_factory', '0x6f090a85', '0x6f0907f0'), ('P', 'ret4', '0x6f090a8c', '4'), ('P', 'null_eax', '0x6f090a8f', 'eax, eax'), ('P', 'null_ret', '0x6f090a93', '4'), ('C', 'vt_store', '0x6f37fcc3', 'dword ptr [ebx], 0x6f990030'), ('C', 'gate_call', '0x6f37fdd9', '0x6f30e9a0'), ('C', 'gate_test', '0x6f37fdde', 'eax, eax'), ('C', 'gate_je', '0x6f37fde0', '0x6f37fdf6'), ('C', 'push_zero', '0x6f37fde2', '0'), ('C', 'edx_this', '0x6f37fde4', 'edx, ebx'), ('C', 'ecx_name', '0x6f37fde6', 'ecx, 0x6f98b7fc'), ('C', 'call_proxy', '0x6f37fdeb', '0x6f090a60'), ('C', 'store_panel', '0x6f37fdf0', 'dword ptr [ebx + 0x15c], eax'), ('C', 'eax_this', '0x6f37fdf6', 'eax, ebx'), ('C', 'ret4', '0x6f37fe09', '4'), ('C', 'loop_jb_inner', '0x6f37fdce', '0x6f37fd72'), ('C', 'loop_jb_outer', '0x6f37fdd7', '0x6f37fd70'), ('W', 'this', '0x6f348ed6', 'esi, ecx'), ('W', 'push_zero', '0x6f348ed8', '0'), ('W', 'push_line', '0x6f348eda', '0x5a'), ('W', 'push_file', '0x6f348edc', '0x6f98bdd8'), ('W', 'push_size', '0x6f348ee1', '0x1ac'), ('W', 'new_call', '0x6f348ee6', '0x6f120628'), ('W', 'ctor_arg', '0x6f348efc', 'esi'), ('W', 'ctor_this', '0x6f348efd', 'ecx, eax'), ('W', 'ctor_call', '0x6f348eff', '0x6f383b90'), ('W', 'ret', '0x6f348f13', ''), ('G', 'module', '0x6f30e9a0', 'ecx, 0xd'), ('G', 'getter', '0x6f30e9a5', '0x6f04efb0'), ('G', 'cmp610', '0x6f30e9b2', 'dword ptr [ecx + 0x610], 1'), ('G', 'sete', '0x6f30e9b9', 'al'), ('G', 'ret', '0x6f30e9bc', ''), ('T', 'p3c8', '0x6f355620', 'eax, dword ptr [ecx + 0x3c8]'), ('T', 'test', '0x6f355626', 'eax, eax'), ('T', 'je', '0x6f355628', '0x6f355631'), ('T', 'p15c', '0x6f35562a', 'eax, dword ptr [eax + 0x15c]'), ('T', 'ret', '0x6f355630', ''), ('X', 'state', '0x6f0bba68', 'ebx, dword ptr [ebp + 8]'), ('X', 'flag', '0x6f0bba6b', '0'), ('X', 'slot', '0x6f0bba6d', 'ecx, dword ptr [edi + ebx*4 + 0x158]'), ('X', 'slot_test', '0x6f0bba74', 'ecx, ecx'), ('X', 'slot_je', '0x6f0bba76', '0x6f0bba99'), ('X', 'exist_name', '0x6f0bba78', 'dword ptr [ebp + 0xc]'), ('X', 'exist_resolve', '0x6f0bba7b', '0x6f0c11e0'), ('X', 'exist_eax', '0x6f0bba80', 'eax, 1'), ('X', 'line', '0x6f0bba99', '0x80'), ('X', 'file', '0x6f0bba9e', '0x6f95ca18'), ('X', 'size', '0x6f0bbaa3', '0xe8'), ('X', 'new_call', '0x6f0bbaa8', '0x6f120628'), ('X', 'tex_c1', '0x6f0bbabe', '1'), ('X', 'tex_c2', '0x6f0bbac0', '2'), ('X', 'tex_c3', '0x6f0bbac2', '0'), ('X', 'tex_this', '0x6f0bbac4', 'ecx, eax'), ('X', 'tex_ctor', '0x6f0bbac6', '0x6f0bfbd0'), ('X', 'res_flag', '0x6f0bbad1', '0'), ('X', 'res_name', '0x6f0bbad3', 'dword ptr [ebp + 0xc]'), ('X', 'res_this', '0x6f0bbad6', 'ecx, esi'), ('X', 'res_call', '0x6f0bbadf', '0x6f0c11e0'), ('X', 'res_test', '0x6f0bbae4', 'eax, eax'), ('X', 'res_je', '0x6f0bbae6', '0x6f0bbb14'), ('X', 'anc_flag', '0x6f0bbae8', '1'), ('X', 'anc_btn', '0x6f0bbaea', 'edi'), ('X', 'anc_this', '0x6f0bbaeb', 'ecx, esi'), ('X', 'anc_call', '0x6f0bbaed', '0x6f0bd750'), ('X', 'st_tex', '0x6f0bbaf2', 'esi'), ('X', 'st_state', '0x6f0bbaf3', 'ebx'), ('X', 'st_this', '0x6f0bbaf4', 'ecx, edi'), ('X', 'st_call', '0x6f0bbaf6', '0x6f0bbb40'), ('X', 'ok_eax', '0x6f0bbafb', 'eax, 1'), ('K', 'time_call', '0x6f3a74a5', '0x6f30ee40'), ('K', 'mul001', '0x6f3a74c2', 'xmm0, dword ptr [0x6f956678]'), ('K', 'sec_store', '0x6f3a74ca', 'dword ptr [ebp - 0x70], xmm0'), ('K', 'round', '0x6f3a74cf', 'xmm0, dword ptr [0x6f950d88]'), ('K', 'ftol1', '0x6f3a74d7', '0x6f7712e0'), ('K', 'div3600', '0x6f3a74f9', 'xmm0, dword ptr [0x6f97b4b0]'), ('K', 'ftol2', '0x6f3a7501', '0x6f7712e0'), ('K', 'ftol3', '0x6f3a753f', '0x6f7712e0'), ('K', 'ftol4', '0x6f3a7571', '0x6f7712e0'), ('K', 'fmt', '0x6f3a7579', '0x6f993db4'), ('K', 'cap', '0x6f3a7581', '0x64'), ('K', 'sprintf', '0x6f3a7584', '0x6f1205d4'), ('K', 'text_frame', '0x6f3a7589', 'ecx, dword ptr [ebx + 0x150]'), ('K', 'settext', '0x6f3a7596', '0x6f0c1020'), ('K', 'bar', '0x6f3a759b', 'ecx, dword ptr [ebx + 0x130]'), ('K', 'pos', '0x6f3a75a7', 'dword ptr [esp], xmm0'), ('K', 'bar_vt', '0x6f3a75ae', 'dword ptr [eax + 0x6c]'), ('Z', 'cgui', '0x6f3a5488', '0x6f34f3a0'), ('Z', 'toggle', '0x6f3a5493', '0x6f354680'), ('Z', 'flagread', '0x6f3a5498', '0x6f30e3c0'), ('Z', 'btn', '0x6f3a549d', 'ecx, dword ptr [esi + 0x134]'), ('Z', 'test', '0x6f3a54a3', 'eax, eax'), ('Z', 'vt', '0x6f3a54a5', 'eax, dword ptr [ecx]'), ('Z', 'je', '0x6f3a54a7', '0x6f3a54b7'), ('Z', 'a1', '0x6f3a54a9', '1'), ('Z', 'a2', '0x6f3a54ab', '2'), ('Z', 'set_paused', '0x6f3a54ad', 'dword ptr [eax + 0x70]'), ('Z', 'b1', '0x6f3a54b7', '0'), ('Z', 'b2', '0x6f3a54b9', '1'), ('Z', 'set_running', '0x6f3a54bb', 'dword ptr [eax + 0x70]'), ('N', 'fog_box', '0x6f3a7309', 'eax, dword ptr [esi + 0x148]'), ('N', 'fog_chk', '0x6f3a730f', 'eax, dword ptr [eax + 0x168]'), ('N', 'fog_store', '0x6f3a7315', 'dword ptr [ebp - 4], eax'), ('N', 'arg_test', '0x6f3a731c', 'dword ptr [ebp + 8], 0'), ('N', 'cam_box', '0x6f3a7322', 'ecx, dword ptr [esi + 0x14c]'), ('N', 'cam_chk', '0x6f3a7328', 'dword ptr [ecx + 0x168], 0'), ('N', 'uncheck_cam', '0x6f3a7333', '0x6f0bbe10'), ('N', 'cam_off', '0x6f3a733c', '0x6f3a73b0'), ('N', 'cgui', '0x6f3a7346', '0x6f34f3a0'), ('N', 'game', '0x6f3a734b', 'ebx, dword ptr [0x6fbe4238]'), ('N', 'sete', '0x6f3a7358', 'dl'), ('N', 'game34', '0x6f3a735b', 'esi, dword ptr [ebx + 0x34]'), ('N', 'fog_set', '0x6f3a7361', '0x6f232d90'), ('N', 'fog_apply', '0x6f3a7368', '0x6f234e70'), ('N', 'ui3bc', '0x6f3a736d', 'esi, dword ptr [edi + 0x3bc]'), ('N', 'ui328', '0x6f3a7378', 'dword ptr [esi + 0x328], eax'), ('N', 'ui38c', '0x6f3a737e', 'dword ptr [esi + 0x38c], 1'), ('N', 'world', '0x6f3a7388', '0x6f3618f0'), ('N', 'localid', '0x6f3a738d', 'eax, word ptr [ebx + 0x28]'), ('N', 'refresh', '0x6f3a7394', '0x6f36ffb0'), ('M', 'cam_box', '0x6f3a73b7', 'eax, dword ptr [esi + 0x14c]'), ('M', 'cam_chk', '0x6f3a73bd', 'edi, dword ptr [eax + 0x168]'), ('M', 'cam_test', '0x6f3a73c3', 'edi, edi'), ('M', 'arg_test', '0x6f3a73c7', 'dword ptr [ebp + 8], 0'), ('M', 'fog_box', '0x6f3a73cd', 'ecx, dword ptr [esi + 0x148]'), ('M', 'fog_chk', '0x6f3a73d3', 'dword ptr [ecx + 0x168], 0'), ('M', 'uncheck_fog', '0x6f3a73de', '0x6f0bbe10'), ('M', 'fog_off', '0x6f3a73e7', '0x6f3a7300'), ('M', 'game', '0x6f3a73ec', 'ecx, dword ptr [0x6fbe4238]'), ('M', 'push_state', '0x6f3a73f2', 'edi'), ('M', 'setflag', '0x6f3a73f3', '0x6f1c1f00'), ('Q', 'base_call', '0x6f094971', '0x6f092a90'), ('Q', 'list', '0x6f094976', 'esi, dword ptr [esi + 0x44]'), ('Q', 'rec_test', '0x6f094980', 'dword ptr [esi + 8], 0'), ('Q', 'def_load', '0x6f094986', 'ecx, dword ptr [esi + 0xc]'), ('Q', 'bit27', '0x6f094989', 'dword ptr [ecx + 0x48], 0x8000000'), ('Q', 'bit27_je', '0x6f094990', '0x6f09499a'), ('Q', 'push_arg', '0x6f094992', 'edi'), ('Q', 'edx_zero', '0x6f094993', 'edx, edx'), ('Q', 'call_factory', '0x6f094995', '0x6f0907f0'), ('Q', 'next', '0x6f09499a', 'esi, dword ptr [esi + 4]'), ('Y', 'type_handler', '0x6f096171', 'eax, dword ptr [eax*4 + 0x6f95a4b8]'), ('Y', 'gate', '0x6f09616a', 'dword ptr [esi + 0x38], 0'), ('Y', 'name_domain', '0x6f09617d', 'ecx, [esi + 0x1c]'), ('Y', 'attach', '0x6f096194', '0x6f0b93a0'), ('Y', 'post', '0x6f09619b', '0x6f094de0'), ('Y', 'handler_push', '0x6f0961a4', 'dword ptr [ebp - 4]'), ('A', 'this', '0x6f3a0666', 'edi, ecx'), ('A', 'cgui_call', '0x6f3a066b', '0x6f34f3a0'), ('A', 'cgui_test', '0x6f3a0672', 'ecx, ecx'), ('A', 'null_ret', '0x6f3a067a', '4'), ('A', 'code_load', '0x6f3a067d', 'eax, dword ptr [ebp + 8]'), ('A', 'code_field', '0x6f3a0680', 'eax, dword ptr [eax + 8]'), ('A', 'code_add', '0x6f3a0683', 'eax, 0xfff1ff9c'), ('A', 'code_cmp', '0x6f3a0688', 'eax, 8'), ('A', 'code_ja', '0x6f3a068b', '0x6f3a07a2'), ('A', 'code_jmp', '0x6f3a0691', 'dword ptr [eax*4 + 0x6f3a07ac]'), ('A', 'default_eax', '0x6f3a07a2', 'eax, 1'), ('A', 'default_ret', '0x6f3a07a9', '4')]
for (_g, _lab, _ad, _ops) in STN:
    _r = _GD[_g].get(int(_ad, 16))
    ck("E.%s.%s" % (_g, _lab), _r is not None and _r[3] == _ops, "%s %s" % (_ad, _ops))

# ============ E2 帧工厂 FUN_6f0907f0（SIMPLE 族·slot9 初始化钩唯一通用调用者） ============
seqF, endF, kindF, _ = walk(0x6F0907F0)
ck("E2.ext", (endF, kindF, len(seqF)) == (1862862963, 'ret_cc13', 57), "57 条")
ck("E2.seq", [tuple(x) for x in seqF] == [tuple(x) for x in [('0x6f0907f0', '55', 'push', 'ebp'), ('0x6f0907f1', '8bec', 'mov', 'ebp, esp'), ('0x6f0907f3', '51', 'push', 'ecx'), ('0x6f0907f4', '53', 'push', 'ebx'), ('0x6f0907f5', '8bd9', 'mov', 'ebx, ecx'), ('0x6f0907f7', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f0907fe', '56', 'push', 'esi'), ('0x6f0907ff', '57', 'push', 'edi'), ('0x6f090800', '8bfa', 'mov', 'edi, edx'), ('0x6f090802', '8b832c010000', 'mov', 'eax, dword ptr [ebx + 0x12c]'), ('0x6f090808', '85c0', 'test', 'eax, eax'), ('0x6f09080a', '7520', 'jne', '0x6f09082c'), ('0x6f09080c', '8b732c', 'mov', 'esi, dword ptr [ebx + 0x2c]'), ('0x6f09080f', '8d4b1c', 'lea', 'ecx, [ebx + 0x1c]'), ('0x6f090812', 'e8d90efcff', 'call', '0x6f0516f0'), ('0x6f090817', '8d4dfc', 'lea', 'ecx, [ebp - 4]'), ('0x6f09081a', '85c0', 'test', 'eax, eax'), ('0x6f09081c', '51', 'push', 'ecx'), ('0x6f09081d', 'b9900d956f', 'mov', 'ecx, 0x6f950d90'), ('0x6f090822', '8bd6', 'mov', 'edx, esi'), ('0x6f090824', '0f45c8', 'cmovne', 'ecx, eax'), ('0x6f090827', 'e864060000', 'call', '0x6f090e90'), ('0x6f09082c', '8bcf', 'mov', 'ecx, edi'), ('0x6f09082e', 'ffd0', 'call', 'eax'), ('0x6f090830', '8b4b28', 'mov', 'ecx, dword ptr [ebx + 0x28]'), ('0x6f090833', '8bf8', 'mov', 'edi, eax'), ('0x6f090835', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'), ('0x6f090838', '8bd6', 'mov', 'edx, esi'), ('0x6f09083a', '57', 'push', 'edi'), ('0x6f09083b', '894f78', 'mov', 'dword ptr [edi + 0x78], ecx'), ('0x6f09083e', '8bcb', 'mov', 'ecx, ebx'), ('0x6f090840', 'e81b590000', 'call', '0x6f096160'), ('0x6f090845', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f090848', '8b17', 'mov', 'edx, dword ptr [edi]'), ('0x6f09084a', '8bcf', 'mov', 'ecx, edi'), ('0x6f09084c', '56', 'push', 'esi'), ('0x6f09084d', 'ff5224', 'call', 'dword ptr [edx + 0x24]'), ('0x6f090850', '85c0', 'test', 'eax, eax'), ('0x6f090852', '7514', 'jne', '0x6f090868'), ('0x6f090854', '8b07', 'mov', 'eax, dword ptr [edi]'), ('0x6f090856', '8bcf', 'mov', 'ecx, edi'), ('0x6f090858', '6a01', 'push', '1'), ('0x6f09085a', 'ff5008', 'call', 'dword ptr [eax + 8]'), ('0x6f09085d', '5f', 'pop', 'edi'), ('0x6f09085e', '5e', 'pop', 'esi'), ('0x6f09085f', '33c0', 'xor', 'eax, eax'), ('0x6f090861', '5b', 'pop', 'ebx'), ('0x6f090862', '8be5', 'mov', 'esp, ebp'), ('0x6f090864', '5d', 'pop', 'ebp'), ('0x6f090865', 'c20400', 'ret', '4'), ('0x6f090868', '8bc7', 'mov', 'eax, edi'), ('0x6f09086a', '5f', 'pop', 'edi'), ('0x6f09086b', '5e', 'pop', 'esi'), ('0x6f09086c', '5b', 'pop', 'ebx'), ('0x6f09086d', '8be5', 'mov', 'esp, ebp'), ('0x6f09086f', '5d', 'pop', 'ebp'), ('0x6f090870', 'c20400', 'ret', '4')]], "SEQ 57 全钉")
_dF = _GD["F"]
ck("E2.census", census(0x6F0907F0) == [(1862863493, 'E8'), (1862879637, 'E8'), (1862884617, 'E8')], "E8 恰 3 站")
ck("E2.caller_hosts", host_of_site(0x6F090A85)[0] == 0x6F090A60 and host_of_site(0x6F094995)[0] == 0x6F094960, "前两站宿主＝惰建代理／类型装填函数")
_s5, _e5, _k5, _ = walk(0x6F095CB0, maxn=20000)
ck("E2.caller_stepper", (_e5, _k5, len(_s5)) == (1862884845, 'ret_cc3', 99) and any(int(x[0], 16) == 0x6F095D09 for x in _s5), "第三站∈条件子帧实例化步进体 FUN_6f095cb0（E-0325 extent join）")
_j = [(int(a, 16), int(ops, 16)) for (a, hx, mn, ops) in seqF if mn in JCC and ops.startswith("0x")]
ck("E2.no_backjump", all(t > s for (s, t) in _j), "体内零后跳（无环）＝一次性调用形")
ck("E2.hook_once", sum(1 for (a, hx, mn, ops) in seqF if mn == "call" and ops == "dword ptr [edx + 0x24]") == 1, "vt[9] 调用恰 1")
_dF2 = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seqF}
ck("E2.failpath", _dF2[0x6F090858][3] == "1" and _dF2[0x6F09085A][3] == "dword ptr [eax + 8]" and _dF2[0x6F09085F][2] == "xor" and _dF2[0x6F090865][3] == "4"
   and _dF2[0x6F090868][3] == "eax, edi" and _dF2[0x6F090870][3] == "4", "返 0 支＝vt[2](1) 析构→xor eax→ret 4；返非 0 支＝eax=帧→ret 4")

# ============ E3 姊妹实例化 FUN_6f090750（屏/对话框族·slot55 初装）对合 ============
seqI, endI, kindI, _ = walk(0x6F090750)
ck("E3.seq", [tuple(x) for x in seqI] == [tuple(x) for x in [('0x6f090750', '55', 'push', 'ebp'), ('0x6f090751', '8bec', 'mov', 'ebp, esp'), ('0x6f090753', '83ec0c', 'sub', 'esp, 0xc'), ('0x6f090756', '53', 'push', 'ebx'), ('0x6f090757', '8bd9', 'mov', 'ebx, ecx'), ('0x6f090759', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f090760', '56', 'push', 'esi'), ('0x6f090761', '57', 'push', 'edi'), ('0x6f090762', '8bfa', 'mov', 'edi, edx'), ('0x6f090764', '895df4', 'mov', 'dword ptr [ebp - 0xc], ebx'), ('0x6f090767', '8b8300010000', 'mov', 'eax, dword ptr [ebx + 0x100]'), ('0x6f09076d', '897df8', 'mov', 'dword ptr [ebp - 8], edi'), ('0x6f090770', '85c0', 'test', 'eax, eax'), ('0x6f090772', '7520', 'jne', '0x6f090794'), ('0x6f090774', '8b732c', 'mov', 'esi, dword ptr [ebx + 0x2c]'), ('0x6f090777', '8d4b1c', 'lea', 'ecx, [ebx + 0x1c]'), ('0x6f09077a', 'e8710ffcff', 'call', '0x6f0516f0'), ('0x6f09077f', '8d4dfc', 'lea', 'ecx, [ebp - 4]'), ('0x6f090782', '85c0', 'test', 'eax, eax'), ('0x6f090784', '51', 'push', 'ecx'), ('0x6f090785', 'b9900d956f', 'mov', 'ecx, 0x6f950d90'), ('0x6f09078a', '8bd6', 'mov', 'edx, esi'), ('0x6f09078c', '0f45c8', 'cmovne', 'ecx, eax'), ('0x6f09078f', 'e89c060000', 'call', '0x6f090e30'), ('0x6f090794', 'ff750c', 'push', 'dword ptr [ebp + 0xc]'), ('0x6f090797', '8b5328', 'mov', 'edx, dword ptr [ebx + 0x28]'), ('0x6f09079a', '8bcf', 'mov', 'ecx, edi'), ('0x6f09079c', 'ffd0', 'call', 'eax'), ('0x6f09079e', '8b7514', 'mov', 'esi, dword ptr [ebp + 0x14]'), ('0x6f0907a1', '8bd8', 'mov', 'ebx, eax'), ('0x6f0907a3', '8b7d10', 'mov', 'edi, dword ptr [ebp + 0x10]'), ('0x6f0907a6', '8b55f8', 'mov', 'edx, dword ptr [ebp - 8]'), ('0x6f0907a9', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f0907ac', '56', 'push', 'esi'), ('0x6f0907ad', '53', 'push', 'ebx'), ('0x6f0907ae', '57', 'push', 'edi'), ('0x6f0907af', 'e89c520000', 'call', '0x6f095a50'), ('0x6f0907b4', '8bce', 'mov', 'ecx, esi'), ('0x6f0907b6', 'e8750c0000', 'call', '0x6f091430'), ('0x6f0907bb', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f0907be', '8b03', 'mov', 'eax, dword ptr [ebx]'), ('0x6f0907c0', '8bcb', 'mov', 'ecx, ebx'), ('0x6f0907c2', '57', 'push', 'edi'), ('0x6f0907c3', 'ff90dc000000', 'call', 'dword ptr [eax + 0xdc]'), ('0x6f0907c9', '85c0', 'test', 'eax, eax'), ('0x6f0907cb', '7517', 'jne', '0x6f0907e4'), ('0x6f0907cd', '8b03', 'mov', 'eax, dword ptr [ebx]'), ('0x6f0907cf', '8bcb', 'mov', 'ecx, ebx'), ('0x6f0907d1', '6a01', 'push', '1'), ('0x6f0907d3', 'ff90d8000000', 'call', 'dword ptr [eax + 0xd8]'), ('0x6f0907d9', '5f', 'pop', 'edi'), ('0x6f0907da', '5e', 'pop', 'esi'), ('0x6f0907db', '33c0', 'xor', 'eax, eax'), ('0x6f0907dd', '5b', 'pop', 'ebx'), ('0x6f0907de', '8be5', 'mov', 'esp, ebp'), ('0x6f0907e0', '5d', 'pop', 'ebp'), ('0x6f0907e1', 'c21000', 'ret', '0x10'), ('0x6f0907e4', '5f', 'pop', 'edi'), ('0x6f0907e5', '5e', 'pop', 'esi'), ('0x6f0907e6', '8bc3', 'mov', 'eax, ebx'), ('0x6f0907e8', '5b', 'pop', 'ebx'), ('0x6f0907e9', '8be5', 'mov', 'esp, ebp'), ('0x6f0907eb', '5d', 'pop', 'ebp'), ('0x6f0907ec', 'c21000', 'ret', '0x10')]], "SEQ 64 全钉（E-0333 ⑥ 既档体）")
ck("E3.census", len(census(0x6F090750)) == 5, "E8 恰 5 站（E-0333 普查 join）")
_dI = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seqI}
ck("E3.hook", _dI[0x6F0907C3][3] == "dword ptr [eax + 0xdc]" and _dI[0x6F0907D3][3] == "dword ptr [eax + 0xd8]" and _dI[0x6F0907C2][3] == "edi"
   and _dI[0x6F0907BB][3] == "dword ptr [ebp - 4]", "slot55 初装（edi,&局部串）·失败 slot54(1)")
ck("E3.symmetry", _dF[0x6F090845][3] == "dword ptr [ebp - 4]" and _dF[0x6F09084C][3] == "esi" and _dI[0x6F0907C2][3] == "edi"
   and _dF[0x6F090858][3] == "1" and _dI[0x6F0907D1][3] == "1", "两族同构：钩(this,透传栈参,&局部串)·失败即析构返 0")

# ============ E4 按名惰建代理 FUN_6f090a60（E-0193 既档）＋17 caller 表 ============
seqP, endP, kindP, _ = walk(0x6F090A60)
ck("E4.seq", [tuple(x) for x in seqP] == [tuple(x) for x in [('0x6f090a60', '55', 'push', 'ebp'), ('0x6f090a61', '8bec', 'mov', 'ebp, esp'), ('0x6f090a63', '56', 'push', 'esi'), ('0x6f090a64', '51', 'push', 'ecx'), ('0x6f090a65', 'b9fc9cbb6f', 'mov', 'ecx, 0x6fbb9cfc'), ('0x6f090a6a', '8bf2', 'mov', 'esi, edx'), ('0x6f090a6c', 'e87fa4fdff', 'call', '0x6f06aef0'), ('0x6f090a71', '85c0', 'test', 'eax, eax'), ('0x6f090a73', '741a', 'je', '0x6f090a8f'), ('0x6f090a75', 'f7404800000008', 'test', 'dword ptr [eax + 0x48], 0x8000000'), ('0x6f090a7c', '7411', 'je', '0x6f090a8f'), ('0x6f090a7e', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f090a81', '8bd6', 'mov', 'edx, esi'), ('0x6f090a83', '8bc8', 'mov', 'ecx, eax'), ('0x6f090a85', 'e866fdffff', 'call', '0x6f0907f0'), ('0x6f090a8a', '5e', 'pop', 'esi'), ('0x6f090a8b', '5d', 'pop', 'ebp'), ('0x6f090a8c', 'c20400', 'ret', '4'), ('0x6f090a8f', '33c0', 'xor', 'eax, eax'), ('0x6f090a91', '5e', 'pop', 'esi'), ('0x6f090a92', '5d', 'pop', 'ebp'), ('0x6f090a93', 'c20400', 'ret', '4')]], "SEQ 22 全钉")
_cP = census(0x6F090A60)
_rows = []
for (st, _k) in _cP:
    h, hs = host_of_site(st)
    nm = None
    for x in hs[-7:-1]:
        for tok in x[3].replace(",", " ").replace("[", " ").replace("]", " ").split():
            if len(tok) == 10 and tok.startswith("0x"):
                r = read_cstr(int(tok, 16), 80)
                if r and sec_of(int(tok, 16)) == ".rdata" and len(r) > 2:
                    nm = (int(tok, 16), r)
    _rows.append((st, h, nm[0], nm[1]))
ck("E4.callers", len(_cP) == 17 and _rows == [(1865721981, 1865719712, 1872283028, 'SimpleConsole'), (1865722975, 1865719712, 1872279128, 'ResourceBarFrame'), (1865723031, 1865719712, 1872279108, 'UpperButtonBarFrame'), (1865940459, 1865940096, 1872279548, 'SimpleReplayPanel'), (1865945072, 1865944896, 1872279148, 'SimpleInfoPanelUnitDetail'), (1865945092, 1865944896, 1872279176, 'SimpleInfoPanelBuildingDetail'), (1865945112, 1865944896, 1872279208, 'SimpleInfoPanelCargoDetail'), (1865945132, 1865944896, 1872279412, 'SimpleInfoPanelItemDetail'), (1865945152, 1865944896, 1872279440, 'SimpleInfoPanelDestructableDetail'), (1866032431, 1866032272, 1872279236, 'SimpleInfoPanelIconDamage'), (1866032451, 1866032272, 1872279236, 'SimpleInfoPanelIconDamage'), (1866032471, 1866032272, 1872279264, 'SimpleInfoPanelIconArmor'), (1866032491, 1866032272, 1872279292, 'SimpleInfoPanelIconRank'), (1866032511, 1866032272, 1872279316, 'SimpleInfoPanelIconFood'), (1866032531, 1866032272, 1872279340, 'SimpleInfoPanelIconGold'), (1866032551, 1866032272, 1872279364, 'SimpleInfoPanelIconHero'), (1866032571, 1866032272, 1872279388, 'SimpleInfoPanelIconAlly')], "17 caller（站·宿主·名）全表")
ck("E4.caller_names", sorted({r[3] for r in _rows}) == ['ResourceBarFrame', 'SimpleConsole', 'SimpleInfoPanelBuildingDetail', 'SimpleInfoPanelCargoDetail', 'SimpleInfoPanelDestructableDetail', 'SimpleInfoPanelIconAlly', 'SimpleInfoPanelIconArmor', 'SimpleInfoPanelIconDamage', 'SimpleInfoPanelIconFood', 'SimpleInfoPanelIconGold', 'SimpleInfoPanelIconHero', 'SimpleInfoPanelIconRank', 'SimpleInfoPanelItemDetail', 'SimpleInfoPanelUnitDetail', 'SimpleReplayPanel', 'UpperButtonBarFrame'], "17 名全互异")
ck("E4.names_read", all(read_cstr(r[2], 80) == r[3] for r in _rows), "名串回读")
_dP = _GD["P"]
ck("E4.gate", _dP[0x6F090A75][3].endswith("0x8000000") and _dP[0x6F090A65][3] == "ecx, 0x6fbb9cfc" and _dP[0x6F090A6C][3] == "0x6f06aef0"
   and _dP[0x6F090A85][3] == "0x6f0907f0", "注册表名查→bit27 门→帧工厂")
_jP = [(int(a, 16), int(ops, 16)) for (a, hx, mn, ops) in seqP if mn in JCC and ops.startswith("0x")]
ck("E4.no_backjump", all(t > s for (s, t) in _jP), "体内零后跳＝无重试环")

# ============ E5 类型装填函数表项 FUN_6f094960＋E6 apply 派发体 FUN_6f096160 ============
_tl = 0
while is_text_ptr(u32(0x6F95A4A0 + 4 * _tl)):
    _tl += 1
_t26 = (u32(0x6F95A508), 0x6F95A4A0, (0x6F95A508 - 0x6F95A4A0) // 4, _tl)
ck("E5.table26", _t26 == (1862879584, 1872077984, 26, 27) and u32(0x6F95A524) == 0x6F0949B0, "0x6f95a4a0 型处理器表第 26 项（自基起连续 27 项·子表头 0x6f95a524＝E-0188 join）")
ck("E5.census", census(0x6F094960) == [] and find_dword_refs(0x6F094960) == [(0x6F95A508, ".rdata")], "E8/E9 双零＋dword 恰 1＝纯表成员")
seqQ, endQ, kindQ, _ = walk(0x6F094960)
ck("E5.contains", any(int(x[0], 16) == 0x6F094995 for x in seqQ), "工厂调用站 0x6f094995∈FUN_6f094960")
ck("E6.census", census(0x6F096160) == [(0x6F090840, "E8")], "apply 派发体 E8 恰 1（工厂专用）")

# ============ E7 CReplayPanel 创建路径（注册表→工厂包装→CCommandBar ctor 门控惰建→getter） ============
_E = 0x6FB698E8
ck("E7.registry", (u32(_E), u32(_E + 4), u32(_E + 8)) == (1872279548, 1865715376, 0) and read_cstr(u32(_E), 60) == "SimpleReplayPanel" and rva_backed(_E),
   "对局 UI 注册表条目 {名·工厂 fn=FUN_6f348eb0·0}（E-0333 ⑥/E-0209 join）")
_dW = _GD["W"]
ck("E7.wrap", _dW[0x6F348EDA][3] == "0x5a" and _dW[0x6F348EDC][3] == "0x6f98bdd8" and _dW[0x6F348EE1][3] == "0x1ac" and _dW[0x6F348EE6][3] == "0x6f120628"
   and _dW[0x6F348EFF][3] == "0x6f383b90" and read_cstr(0x6F98BDD8, 120).endswith("CReplayPanel.h"), "工厂包装＝new(0x1AC,CReplayPanel.h:0x5a)→ctor")
ck("E7.ctor_channel", census(0x6F383B90) == [(0x6F348EFF, "E8")] and [(a, n) for a, n in find_dword_refs(0x6F348EB0)] == [(0x6FB698EC, ".data")],
   "ctor E8 恰 1（工厂包装）＋包装体 dword 恰 1（注册表条目）")
_cC = census(0x6F37FC80)
_sU, _eU, _kU, _ = walk(0x6F349FA0, maxn=20000)
ck("E7.cmdbar_caller", _cC == [(0x6F34ABFE, "E8")] and (_eU, _kU, len(_sU)) == (0x6F34B788, "ret_cc8", 1461) and any(int(x[0], 16) == 0x6F34ABFE for x in _sU),
   "CCommandBar ctor E8 恰 1∈CGameUI ctor FUN_6f349fa0（E-0333 join）")
ck("E7.cmdbar_rtti", rtti_bases(0x6F990030)[0][0] == ".?AVCCommandBar@@", "vt 0x6f990030 RTTI")
seqC = _GSEQ["C"]
_jC = [(int(a, 16), int(ops, 16)) for (a, hx, mn, ops) in seqC if mn in JCC and ops.startswith("0x")]
ck("E7.no_retry", sum(1 for (a, hx, mn, ops) in seqC if mn == "call" and ops == "0x6f090a60") == 1
   and all(t < 0x6F37FDD9 for (s, t) in _jC if t < s), "创建调用恰 1 站·后跳靶全在门之前（4×3 钮环）＝门后无环无重试")
ck("E7.gate_body", _GD["G"][0x6F30E9B2][3] == "dword ptr [ecx + 0x610], 1" and _GD["G"][0x6F30E9B9][3] == "al" and census(0x6F30E9A0) != [],
   "门＝[基址+0x610]==1 在局判定（E-0213 join）")
ck("E7.getter", _GD["T"][0x6F355620][3] == "eax, dword ptr [ecx + 0x3c8]" and _GD["T"][0x6F35562A][3] == "eax, dword ptr [eax + 0x15c]",
   "getter＝[this+0x3c8]（CCommandBar）→[+0x15c]（CReplayPanel）")

# ============ E8 CSimpleFrame 族 slot9 覆写体全表 ============
_nf, _nfam, _frows = family_scan(".?AVCSimpleFrame@@")
ck("E8.counts", (_nf, _nfam, len(_frows)) == (3569, 61, 53), "COL 候选·基链含 CSimpleFrame 类数·主表数")
ck("E8.rows", _frows == [('.?AVCBuffBar@@', ('.?AVCBuffBar@@', '.?AVCSimpleGrid@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872294376, 27, 1863030352), ('.?AVCBuffIndicator@@', ('.?AVCBuffIndicator@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872294216, 27, 1863030352), ('.?AVCBuildTimeIndicator@@', ('.?AVCBuildTimeIndicator@@', '.?AVCSimpleStatusBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872294968, 29, 1866022096), ('.?AVCCargoButton@@', ('.?AVCCargoButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872295712, 27, 1863030352), ('.?AVCCargoGrid@@', ('.?AVCCargoGrid@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872295824, 27, 1863030352), ('.?AVCCommandBar@@', ('.?AVCCommandBar@@', '.?AVCSimpleGrid@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872298032, 27, 1863030352), ('.?AVCCommandButton@@', ('.?AVCCommandButton@@', '.?AVCShrinkingButton@@', '.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872295592, 29, 1863030352), ('.?AVCHeroBar@@', ('.?AVCHeroBar@@', '.?AVCSimpleGrid@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872301784, 28, 1863030352), ('.?AVCHeroBarButton@@', ('.?AVCHeroBarButton@@', '.?AVCCommandButton@@', '.?AVCShrinkingButton@@', '.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872301636, 29, 1863030352), ('.?AVCHeroLevelBar@@', ('.?AVCHeroLevelBar@@', '.?AVCStatBar@@', '.?AVCSimpleStatusBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872302096, 32, 1866029696), ('.?AVCIconCover@@', ('.?AVCIconCover@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872302572, 27, 1863030352), ('.?AVCInfoBar@@', ('.?AVCInfoBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872304508, 27, 1863030352), ('.?AVCInfoPanel@@', ('.?AVCInfoPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872302320, 30, 1863030352), ('.?AVCInfoPanelBuildingDetail@@', ('.?AVCInfoPanelBuildingDetail@@', '.?AVCInfoPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872302444, 31, 1866029712), ('.?AVCInfoPanelCargoDetail@@', ('.?AVCInfoPanelCargoDetail@@', '.?AVCInfoPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303736, 31, 1866030704), ('.?AVCInfoPanelDestructableDetail@@', ('.?AVCInfoPanelDestructableDetail@@', '.?AVCInfoPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303992, 31, 1866030976), ('.?AVCInfoPanelGroup@@', ('.?AVCInfoPanelGroup@@', '.?AVCInfoPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872304232, 30, 1863030352), ('.?AVCInfoPanelGroupButton@@', ('.?AVCInfoPanelGroupButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872304120, 27, 1863030352), ('.?AVCInfoPanelIcon@@', ('.?AVCInfoPanelIcon@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872302684, 27, 1866031024), ('.?AVCInfoPanelIconAlly@@', ('.?AVCInfoPanelIconAlly@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303492, 28, 1866031296), ('.?AVCInfoPanelIconArmor@@', ('.?AVCInfoPanelIconArmor@@', '.?AVCInfoPanelIcon@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872302912, 28, 1866031024), ('.?AVCInfoPanelIconDamage@@', ('.?AVCInfoPanelIconDamage@@', '.?AVCInfoPanelIcon@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872302796, 28, 1866031024), ('.?AVCInfoPanelIconFood@@', ('.?AVCInfoPanelIconFood@@', '.?AVCInfoPanelIcon@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303144, 28, 1866031024), ('.?AVCInfoPanelIconGold@@', ('.?AVCInfoPanelIconGold@@', '.?AVCInfoPanelIcon@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303260, 28, 1866031024), ('.?AVCInfoPanelIconHero@@', ('.?AVCInfoPanelIconHero@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303376, 28, 1866031920), ('.?AVCInfoPanelIconRank@@', ('.?AVCInfoPanelIconRank@@', '.?AVCInfoPanelIcon@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303028, 28, 1866031024), ('.?AVCInfoPanelItemDetail@@', ('.?AVCInfoPanelItemDetail@@', '.?AVCInfoPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303864, 31, 1866032192), ('.?AVCInfoPanelUnitDetail@@', ('.?AVCInfoPanelUnitDetail@@', '.?AVCInfoPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872303608, 31, 1866032272), ('.?AVCInventoryBar@@', ('.?AVCInventoryBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872304384, 30, 1863030352), ('.?AVCOccupGrid@@', ('.?AVCOccupGrid@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872310120, 27, 1863030352), ('.?AVCOccupUI@@', ('.?AVCOccupUI@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872310232, 29, 1863030352), ('.?AVCPeonBar@@', ('.?AVCPeonBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872309344, 28, 1863030352), ('.?AVCProgressIndicator@@', ('.?AVCProgressIndicator@@', '.?AVCSimpleStatusBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872277732, 29, 1865558352), ('.?AVCReplayButton@@', ('.?AVCReplayButton@@', '.?AVCShrinkingButton@@', '.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872313020, 29, 1863030352), ('.?AVCReplayPanel@@', ('.?AVCReplayPanel@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872313140, 27, 1866036832), ('.?AVCResourceBar@@', ('.?AVCResourceBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872313940, 28, 1866038112), ('.?AVCResourceCover@@', ('.?AVCResourceCover@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872313800, 27, 1863030352), ('.?AVCShrinkingButton@@', ('.?AVCShrinkingButton@@', '.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872295344, 29, 1863030352), ('.?AVCSimpleButton@@', ('.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872087460, 29, 1863030352), ('.?AVCSimpleCheckbox@@', ('.?AVCSimpleCheckbox@@', '.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872087600, 29, 1863030352), ('.?AVCSimpleConsole@@', ('.?AVCSimpleConsole@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872309608, 27, 1863030352), ('.?AVCSimpleFadeTimer@@', ('.?AVCSimpleFadeTimer@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872271676, 27, 1863030352), ('.?AVCSimpleFrame@@', ('.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872087204, 27, 1863030352), ('.?AVCSimpleGlueFrame@@', ('.?AVCSimpleGlueFrame@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872088676, 27, 1863030352), ('.?AVCSimpleGrid@@', ('.?AVCSimpleGrid@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872087336, 27, 1863030352), ('.?AVCSimpleMessageFrame@@', ('.?AVCSimpleMessageFrame@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872088888, 28, 1863030352), ('.?AVCSimpleStatusBar@@', ('.?AVCSimpleStatusBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872087740, 29, 1863030352), ('.?AVCStatBar@@', ('.?AVCStatBar@@', '.?AVCSimpleStatusBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872295212, 32, 1863030352), ('.?AVCToolTipWar3@@', ('.?AVCToolTipWar3@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872294628, 31, 1863030352), ('.?AVCTrainableButton@@', ('.?AVCTrainableButton@@', '.?AVCShrinkingButton@@', '.?AVCSimpleButton@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872295464, 29, 1863030352), ('.?AVCUberToolTipWar3@@', ('.?AVCUberToolTipWar3@@', '.?AVCToolTipWar3@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872294756, 31, 1863030352), ('.?AVCUnitTip@@', ('.?AVCUnitTip@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@'), 1872316832, 29, 1863030352), ('.?AVCUpperButtonBar@@', ('.?AVCUpperButtonBar@@', '.?AVCSimpleFrame@@', '.?AVCLayoutFrame@@', '.?AVCObserver@@', '.?AVTRefCnt@@'), 1872293732, 27, 1866040128)], "53 主表行（类·基链·vt·槽数·slot9）")
_ov = [r for r in _frows if r[4] != 0x6F0B9650]
ck("E8.ov_n", len(_ov) == 19 and len({r[4] for r in _ov}) == 14, "覆写 slot9 类 19·distinct 体 14")
_ovc = []
for b in sorted({r[4] for r in _ov}):
    sb, eb, kb, _ = walk(b, maxn=40000)
    _ovc.append((b, eb, kb, len(sb), sum(1 for _a, x in census(b) if x == "E8"), sum(1 for _a, x in census(b) if x == "E9"), find_dword_refs(b),
                 [ops for (a, hx, mn, ops) in sb if mn.startswith("ret")]))
ck("E8.ov_channels", _ovc == [(1865558352, 1865558360, 'ret_cc8', 2, 0, 0, [(1872277768, '.rdata')], ['8']), (1866022096, 1866022104, 'ret_cc8', 2, 0, 0, [(1872295004, '.rdata')], ['8']), (1866029696, 1866029704, 'ret_cc8', 2, 0, 0, [(1872302132, '.rdata')], ['8']), (1866029712, 1866030704, 'ret_seamless_prologue', 260, 0, 0, [(1872302480, '.rdata')], ['8', '8']), (1866030704, 1866030962, 'ret_cc14', 72, 0, 0, [(1872303772, '.rdata')], ['8', '8']), (1866030976, 1866031015, 'ret_cc9', 15, 0, 0, [(1872304028, '.rdata')], ['8']), (1866031024, 1866031290, 'ret_cc6', 79, 0, 0, [(1872302720, '.rdata'), (1872302832, '.rdata'), (1872302948, '.rdata'), (1872303064, '.rdata'), (1872303180, '.rdata'), (1872303296, '.rdata')], ['8', '8']), (1866031296, 1866031910, 'ret_cc10', 169, 0, 0, [(1872303528, '.rdata')], ['8', '8']), (1866031920, 1866032189, 'ret_cc3', 79, 0, 0, [(1872303412, '.rdata')], ['8', '8']), (1866032192, 1866032265, 'ret_cc7', 23, 0, 0, [(1872303900, '.rdata')], ['8', '8']), (1866032272, 1866033816, 'ret_cc8', 350, 0, 0, [(1872303644, '.rdata')], ['8', '8']), (1866036832, 1866038110, 'ret_cc2', 329, 0, 0, [(1872313176, '.rdata')], ['8']), (1866038112, 1866039221, 'ret_cc11', 285, 0, 0, [(1872313976, '.rdata')], ['8']), (1866040128, 1866040534, 'ret_cc10', 111, 0, 0, [(1872293768, '.rdata')], ['8'])], "19 覆写体 14 distinct：extent/kind/条数/E8/E9/dword/ret 形全表（全 vt-only·全 ret 8）")
ck("E8.trivial", sorted(b for (b, _e, _k, n, _c8, _c9, _d, _r) in _ovc if n == 2) == [1865558352, 1866022096, 1866029696], "平凡覆写 3（mov eax,1; ret 8 同形）")
ck("E8.default", raw(0x6F0B9650, 8).hex() == "b801000000c20800" and census(0x6F0B9650) == [] and len(find_dword_refs(0x6F0B9650)) == 34,
   "缺省桩 mov eax,1; ret 8·dword 引用 34＝未覆写类数")
ck("E8.family_hook_shape", all(set(r) == {"8"} for (_b, _e, _k, _n, _c8, _c9, _d, r) in _ovc), "族 slot9 全体 ret 8＝两栈参形（与工厂 push esi/push [ebp-4] 对合）")

# ============ E9 观察者分派体 FUN_6f3a0660（CReplayPanel 内嵌 CObserver vt slot3·跳表 9 臂） ============
_A = decode_range(0x6F3A0660, 0x6F3A0698)
_B = decode_range(0x6F3A0698, 0x6F3A07AC)
ck("E9.seqA", [tuple(x) for x in _A] == [tuple(x) for x in [('0x6f3a0660', '55', 'push', 'ebp'), ('0x6f3a0661', '8bec', 'mov', 'ebp, esp'), ('0x6f3a0663', '33d2', 'xor', 'edx, edx'), ('0x6f3a0665', '57', 'push', 'edi'), ('0x6f3a0666', '8bf9', 'mov', 'edi, ecx'), ('0x6f3a0668', '8d4a01', 'lea', 'ecx, [edx + 1]'), ('0x6f3a066b', 'e830edfaff', 'call', '0x6f34f3a0'), ('0x6f3a0670', '8bc8', 'mov', 'ecx, eax'), ('0x6f3a0672', '85c9', 'test', 'ecx, ecx'), ('0x6f3a0674', '7507', 'jne', '0x6f3a067d'), ('0x6f3a0676', '33c0', 'xor', 'eax, eax'), ('0x6f3a0678', '5f', 'pop', 'edi'), ('0x6f3a0679', '5d', 'pop', 'ebp'), ('0x6f3a067a', 'c20400', 'ret', '4'), ('0x6f3a067d', '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'), ('0x6f3a0680', '8b4008', 'mov', 'eax, dword ptr [eax + 8]'), ('0x6f3a0683', '059cfff1ff', 'add', 'eax, 0xfff1ff9c'), ('0x6f3a0688', '83f808', 'cmp', 'eax, 8'), ('0x6f3a068b', '0f8711010000', 'ja', '0x6f3a07a2'), ('0x6f3a0691', 'ff2485ac073a6f', 'jmp', 'dword ptr [eax*4 + 0x6f3a07ac]')]], "派发段 SEQ（入口→跳表 jmp）")
ck("E9.nopad", len(_A) == 20 and int(_A[-1][0], 16) + len(_A[-1][1]) // 2 == 0x6F3A0698 and _A[-1][1] == "ff2485ac073a6f", "派发段 20 条止于臂段基 0x6f3a0698（跳表 jmp 7B·无垫）")
ck("E9.seqB", [tuple(x) for x in _B] == [tuple(x) for x in [('0x6f3a0698', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a069e', 'e8dd4d0000', 'call', '0x6f3a5480'), ('0x6f3a06a3', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06a8', '5f', 'pop', 'edi'), ('0x6f3a06a9', '5d', 'pop', 'ebp'), ('0x6f3a06aa', 'c20400', 'ret', '4'), ('0x6f3a06ad', '8b0d3842be6f', 'mov', 'ecx, dword ptr [0x6fbe4238]'), ('0x6f3a06b3', '85c9', 'test', 'ecx, ecx'), ('0x6f3a06b5', '74bf', 'je', '0x6f3a0676'), ('0x6f3a06b7', '6a01', 'push', '1'), ('0x6f3a06b9', '6a01', 'push', '1'), ('0x6f3a06bb', '6a01', 'push', '1'), ('0x6f3a06bd', '6a00', 'push', '0'), ('0x6f3a06bf', 'e87c92e2ff', 'call', '0x6f1c9940'), ('0x6f3a06c4', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06c9', '5f', 'pop', 'edi'), ('0x6f3a06ca', '5d', 'pop', 'ebp'), ('0x6f3a06cb', 'c20400', 'ret', '4'), ('0x6f3a06ce', 'e89df9faff', 'call', '0x6f350070'), ('0x6f3a06d3', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06d8', '5f', 'pop', 'edi'), ('0x6f3a06d9', '5d', 'pop', 'ebp'), ('0x6f3a06da', 'c20400', 'ret', '4'), ('0x6f3a06dd', 'e86edefaff', 'call', '0x6f34e550'), ('0x6f3a06e2', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06e7', '5f', 'pop', 'edi'), ('0x6f3a06e8', '5d', 'pop', 'ebp'), ('0x6f3a06e9', 'c20400', 'ret', '4'), ('0x6f3a06ec', '6a01', 'push', '1'), ('0x6f3a06ee', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a06f4', 'e8076c0000', 'call', '0x6f3a7300'), ('0x6f3a06f9', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06fe', '5f', 'pop', 'edi'), ('0x6f3a06ff', '5d', 'pop', 'ebp'), ('0x6f3a0700', 'c20400', 'ret', '4'), ('0x6f3a0703', '6a01', 'push', '1'), ('0x6f3a0705', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a070b', 'e8a06c0000', 'call', '0x6f3a73b0'), ('0x6f3a0710', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a0715', '5f', 'pop', 'edi'), ('0x6f3a0716', '5d', 'pop', 'ebp'), ('0x6f3a0717', 'c20400', 'ret', '4'), ('0x6f3a071a', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a0720', 'e86b6d0000', 'call', '0x6f3a7490'), ('0x6f3a0725', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a072a', '5f', 'pop', 'edi'), ('0x6f3a072b', '5d', 'pop', 'ebp'), ('0x6f3a072c', 'c20400', 'ret', '4'), ('0x6f3a072f', '8b4734', 'mov', 'eax, dword ptr [edi + 0x34]'), ('0x6f3a0732', '33d2', 'xor', 'edx, edx'), ('0x6f3a0734', '53', 'push', 'ebx'), ('0x6f3a0735', '56', 'push', 'esi'), ('0x6f3a0736', '8b80f0010000', 'mov', 'eax, dword ptr [eax + 0x1f0]'), ('0x6f3a073c', '8d4a01', 'lea', 'ecx, [edx + 1]'), ('0x6f3a073f', '8b5c8758', 'mov', 'ebx, dword ptr [edi + eax*4 + 0x58]'), ('0x6f3a0743', 'e858ecfaff', 'call', '0x6f34f3a0'), ('0x6f3a0748', '85c0', 'test', 'eax, eax'), ('0x6f3a074a', '7408', 'je', '0x6f3a0754'), ('0x6f3a074c', '53', 'push', 'ebx'), ('0x6f3a074d', '8bc8', 'mov', 'ecx, eax'), ('0x6f3a074f', 'e8dc67fbff', 'call', '0x6f356f30'), ('0x6f3a0754', '8b353842be6f', 'mov', 'esi, dword ptr [0x6fbe4238]'), ('0x6f3a075a', '8bcb', 'mov', 'ecx, ebx'), ('0x6f3a075c', 'e84f5ff8ff', 'call', '0x6f3266b0'), ('0x6f3a0761', '53', 'push', 'ebx'), ('0x6f3a0762', '8bce', 'mov', 'ecx, esi'), ('0x6f3a0764', '8b00', 'mov', 'eax, dword ptr [eax]'), ('0x6f3a0766', '894508', 'mov', 'dword ptr [ebp + 8], eax'), ('0x6f3a0769', 'e8c22be2ff', 'call', '0x6f1c3330'), ('0x6f3a076e', '8d88f0000000', 'lea', 'ecx, [eax + 0xf0]'), ('0x6f3a0774', 'e8e790c9ff', 'call', '0x6f039860'), ('0x6f3a0779', '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'), ('0x6f3a077c', '83caff', 'or', 'edx, 0xffffffff'), ('0x6f3a077f', '85c0', 'test', 'eax, eax'), ('0x6f3a0781', '0f45ca', 'cmovne', 'ecx, edx'), ('0x6f3a0784', '8d5508', 'lea', 'edx, [ebp + 8]'), ('0x6f3a0787', '894d08', 'mov', 'dword ptr [ebp + 8], ecx'), ('0x6f3a078a', '8b4f34', 'mov', 'ecx, dword ptr [edi + 0x34]'), ('0x6f3a078d', '52', 'push', 'edx'), ('0x6f3a078e', '8b89e4010000', 'mov', 'ecx, dword ptr [ecx + 0x1e4]'), ('0x6f3a0794', 'e8d71cd1ff', 'call', '0x6f0b2470'), ('0x6f3a0799', '8bc8', 'mov', 'ecx, eax'), ('0x6f3a079b', 'e8709ad0ff', 'call', '0x6f0aa210'), ('0x6f3a07a0', '5e', 'pop', 'esi'), ('0x6f3a07a1', '5b', 'pop', 'ebx'), ('0x6f3a07a2', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a07a7', '5f', 'pop', 'edi'), ('0x6f3a07a8', '5d', 'pop', 'ebp'), ('0x6f3a07a9', 'c20400', 'ret', '4')]], "臂段 SEQ（9 靶含 default）")
ck("E9.contigB", contiguity(_B, 0x6F3A0698) == (True, 0x114) and int(_B[-1][0], 16) == 0x6F3A07A9 and _B[-1][3] == "4", "臂段 276B 线性解码首尾相接至跳表基·末条＝default ret 4 @0x6f3a07a9")
ck("E9.table", [u32(0x6F3A07AC + 4 * i) for i in range(9)] == [1866073752, 1866073806, 1866073821, 1866073773, 1866074018, 1866073903, 1866073836, 1866073882, 1866073859], "跳表 9 项（码 0xe0064..0x6c）")
_t9 = [u32(0x6F3A07AC + 4 * i) for i in range(9)]
ck("E9.default", _t9[4] == 0x6F3A07A2 and all(0x6F3A0698 <= t < 0x6F3A07AC for t in _t9), "table[4]＝default（0xe0068）·全靶在臂段")
_arms = []
for st in sorted(set(_t9)):
    sq = decode_range(st, 0x6F3A07AC)
    cut = [i for i, x in enumerate(sq) if x[2].startswith("ret")]
    _arms.append([hex(st), [tuple(x) for x in sq[:cut[0] + 1]]])
ck("E9.arms", _arms == [['0x6f3a0698', [('0x6f3a0698', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a069e', 'e8dd4d0000', 'call', '0x6f3a5480'), ('0x6f3a06a3', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06a8', '5f', 'pop', 'edi'), ('0x6f3a06a9', '5d', 'pop', 'ebp'), ('0x6f3a06aa', 'c20400', 'ret', '4')]], ['0x6f3a06ad', [('0x6f3a06ad', '8b0d3842be6f', 'mov', 'ecx, dword ptr [0x6fbe4238]'), ('0x6f3a06b3', '85c9', 'test', 'ecx, ecx'), ('0x6f3a06b5', '74bf', 'je', '0x6f3a0676'), ('0x6f3a06b7', '6a01', 'push', '1'), ('0x6f3a06b9', '6a01', 'push', '1'), ('0x6f3a06bb', '6a01', 'push', '1'), ('0x6f3a06bd', '6a00', 'push', '0'), ('0x6f3a06bf', 'e87c92e2ff', 'call', '0x6f1c9940'), ('0x6f3a06c4', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06c9', '5f', 'pop', 'edi'), ('0x6f3a06ca', '5d', 'pop', 'ebp'), ('0x6f3a06cb', 'c20400', 'ret', '4')]], ['0x6f3a06ce', [('0x6f3a06ce', 'e89df9faff', 'call', '0x6f350070'), ('0x6f3a06d3', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06d8', '5f', 'pop', 'edi'), ('0x6f3a06d9', '5d', 'pop', 'ebp'), ('0x6f3a06da', 'c20400', 'ret', '4')]], ['0x6f3a06dd', [('0x6f3a06dd', 'e86edefaff', 'call', '0x6f34e550'), ('0x6f3a06e2', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06e7', '5f', 'pop', 'edi'), ('0x6f3a06e8', '5d', 'pop', 'ebp'), ('0x6f3a06e9', 'c20400', 'ret', '4')]], ['0x6f3a06ec', [('0x6f3a06ec', '6a01', 'push', '1'), ('0x6f3a06ee', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a06f4', 'e8076c0000', 'call', '0x6f3a7300'), ('0x6f3a06f9', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a06fe', '5f', 'pop', 'edi'), ('0x6f3a06ff', '5d', 'pop', 'ebp'), ('0x6f3a0700', 'c20400', 'ret', '4')]], ['0x6f3a0703', [('0x6f3a0703', '6a01', 'push', '1'), ('0x6f3a0705', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a070b', 'e8a06c0000', 'call', '0x6f3a73b0'), ('0x6f3a0710', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a0715', '5f', 'pop', 'edi'), ('0x6f3a0716', '5d', 'pop', 'ebp'), ('0x6f3a0717', 'c20400', 'ret', '4')]], ['0x6f3a071a', [('0x6f3a071a', '8d8fdcfeffff', 'lea', 'ecx, [edi - 0x124]'), ('0x6f3a0720', 'e86b6d0000', 'call', '0x6f3a7490'), ('0x6f3a0725', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a072a', '5f', 'pop', 'edi'), ('0x6f3a072b', '5d', 'pop', 'ebp'), ('0x6f3a072c', 'c20400', 'ret', '4')]], ['0x6f3a072f', [('0x6f3a072f', '8b4734', 'mov', 'eax, dword ptr [edi + 0x34]'), ('0x6f3a0732', '33d2', 'xor', 'edx, edx'), ('0x6f3a0734', '53', 'push', 'ebx'), ('0x6f3a0735', '56', 'push', 'esi'), ('0x6f3a0736', '8b80f0010000', 'mov', 'eax, dword ptr [eax + 0x1f0]'), ('0x6f3a073c', '8d4a01', 'lea', 'ecx, [edx + 1]'), ('0x6f3a073f', '8b5c8758', 'mov', 'ebx, dword ptr [edi + eax*4 + 0x58]'), ('0x6f3a0743', 'e858ecfaff', 'call', '0x6f34f3a0'), ('0x6f3a0748', '85c0', 'test', 'eax, eax'), ('0x6f3a074a', '7408', 'je', '0x6f3a0754'), ('0x6f3a074c', '53', 'push', 'ebx'), ('0x6f3a074d', '8bc8', 'mov', 'ecx, eax'), ('0x6f3a074f', 'e8dc67fbff', 'call', '0x6f356f30'), ('0x6f3a0754', '8b353842be6f', 'mov', 'esi, dword ptr [0x6fbe4238]'), ('0x6f3a075a', '8bcb', 'mov', 'ecx, ebx'), ('0x6f3a075c', 'e84f5ff8ff', 'call', '0x6f3266b0'), ('0x6f3a0761', '53', 'push', 'ebx'), ('0x6f3a0762', '8bce', 'mov', 'ecx, esi'), ('0x6f3a0764', '8b00', 'mov', 'eax, dword ptr [eax]'), ('0x6f3a0766', '894508', 'mov', 'dword ptr [ebp + 8], eax'), ('0x6f3a0769', 'e8c22be2ff', 'call', '0x6f1c3330'), ('0x6f3a076e', '8d88f0000000', 'lea', 'ecx, [eax + 0xf0]'), ('0x6f3a0774', 'e8e790c9ff', 'call', '0x6f039860'), ('0x6f3a0779', '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'), ('0x6f3a077c', '83caff', 'or', 'edx, 0xffffffff'), ('0x6f3a077f', '85c0', 'test', 'eax, eax'), ('0x6f3a0781', '0f45ca', 'cmovne', 'ecx, edx'), ('0x6f3a0784', '8d5508', 'lea', 'edx, [ebp + 8]'), ('0x6f3a0787', '894d08', 'mov', 'dword ptr [ebp + 8], ecx'), ('0x6f3a078a', '8b4f34', 'mov', 'ecx, dword ptr [edi + 0x34]'), ('0x6f3a078d', '52', 'push', 'edx'), ('0x6f3a078e', '8b89e4010000', 'mov', 'ecx, dword ptr [ecx + 0x1e4]'), ('0x6f3a0794', 'e8d71cd1ff', 'call', '0x6f0b2470'), ('0x6f3a0799', '8bc8', 'mov', 'ecx, eax'), ('0x6f3a079b', 'e8709ad0ff', 'call', '0x6f0aa210'), ('0x6f3a07a0', '5e', 'pop', 'esi'), ('0x6f3a07a1', '5b', 'pop', 'ebx'), ('0x6f3a07a2', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a07a7', '5f', 'pop', 'edi'), ('0x6f3a07a8', '5d', 'pop', 'ebp'), ('0x6f3a07a9', 'c20400', 'ret', '4')]], ['0x6f3a07a2', [('0x6f3a07a2', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a07a7', '5f', 'pop', 'edi'), ('0x6f3a07a8', '5d', 'pop', 'ebp'), ('0x6f3a07a9', 'c20400', 'ret', '4')]]], "9 臂（含 default）逐臂 SEQ（各止于 ret 4）")
ck("E9.math", struct.unpack("<i", bytes.fromhex(_GD["A"][0x6F3A0683][1][2:]))[0] == -0xE0064 and _GD["A"][0x6F3A0680][3] == "eax, dword ptr [eax + 8]"
   and _GD["A"][0x6F3A0688][3] == "eax, 8", "索引＝[event+8]−0xe0064·>8 出表")
ck("E9.vt", find_dword_refs(0x6F3A0660) == [(0x6F993BB0, ".rdata")] and census(0x6F3A0660) == [] and u32(0x6F993BA4 + 12) == 0x6F3A0660,
   "观察者子表 0x6f993ba4 slot3·E8/E9 双零·dword 恰 1（E-0300 join）")
ck("E9.next_fn", raw(0x6F3A07D0, 3).hex() == "558bec" and [u32(0x6F3A0854 + 4 * i) for i in range(7)] == [1866074088, 1866074105, 1866074153, 1866074122, 1866074122, 1866074170, 1866074170]
   and [tuple(x) for x in decode_range(0x6F3A0870, 0x6F3A087C)] == [tuple(x) for x in [('0x6f3a0870', '55', 'push', 'ebp'), ('0x6f3a0871', '8bec', 'mov', 'ebp, esp'), ('0x6f3a0873', '8b490c', 'mov', 'ecx, dword ptr [ecx + 0xc]'), ('0x6f3a0876', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f3a0878', '5d', 'pop', 'ebp'), ('0x6f3a0879', 'ff606c', 'jmp', 'dword ptr [eax + 0x6c]')]] and raw(0x6F3A087C, 4).hex() == "cccccccc",
   "右界＝邻体 FUN_6f3a07d0（CResourceBar OnEvent·7 项表 0x6f3a0854·E-0333 join）＋slot 转发 thunk 0x6f3a0870＋cc 墙 0x6f3a087c")
ck("E9.consts", struct.unpack("<f", raw(0x6F950D88, 4))[0] == 0.5 and struct.unpack("<f", raw(0x6F97B4B0, 4))[0] == 3600.0
   and struct.unpack("<f", raw(0x6F97B4A8, 4))[0] == 60.0 and abs(struct.unpack("<f", raw(0x6F956678, 4))[0] - 0.001) < 1e-9
   and read_cstr(0x6F993DB4, 60) == '%02d:%02d:%02d\n', "tick 臂常量 0.5/3600/60/0.001＋格式串")
_ac = []
for st in sorted(set(_t9)):
    sq = decode_range(st, 0x6F3A07AC)
    cut = [i for i, x in enumerate(sq) if x[2].startswith("ret")][0]
    _ac.append((hex(st), [(a, (hex(int(ops, 16)) if ops.startswith("0x") else ops)) for (a, hx, mn, ops) in sq[:cut + 1] if mn == "call"]))
ck("E9.arm_calls", _ac == [('0x6f3a0698', [('0x6f3a069e', '0x6f3a5480')]), ('0x6f3a06ad', [('0x6f3a06bf', '0x6f1c9940')]), ('0x6f3a06ce', [('0x6f3a06ce', '0x6f350070')]), ('0x6f3a06dd', [('0x6f3a06dd', '0x6f34e550')]), ('0x6f3a06ec', [('0x6f3a06f4', '0x6f3a7300')]), ('0x6f3a0703', [('0x6f3a070b', '0x6f3a73b0')]), ('0x6f3a071a', [('0x6f3a0720', '0x6f3a7490')]), ('0x6f3a072f', [('0x6f3a0743', '0x6f34f3a0'), ('0x6f3a074f', '0x6f356f30'), ('0x6f3a075c', '0x6f3266b0'), ('0x6f3a0769', '0x6f1c3330'), ('0x6f3a0774', '0x6f039860'), ('0x6f3a0794', '0x6f0b2470'), ('0x6f3a079b', '0x6f0aa210')]), ('0x6f3a07a2', [])], "臂内 call 站表（builder 机读对拍）")
EXT0 = [(1865772848, 1865773633, 'ret_cc15', 218, 4, 0, 0), (1864145216, 1864145620, 'ret_cc12', 105, 5, 0, 0), (1864113920, 1864113944, 'ret_cc8', 9, 1, 0, 0), (1865741216, 1865741350, 'ret_cc10', 44, 479, 1, 0), (1862708976, 1862709091, 'ret_cc13', 50, 5, 0, 0), (1862864528, 1862864581, 'ret_cc11', 22, 1, 0, 0), (1864576400, 1864576435, 'ret_cc13', 12, 1, 0, 0), (1864584816, 1864584875, 'jmp_tail_cc5', 19, 3, 0, 0), (1865816304, 1865816501, 'jmp_tail_cc11', 51, 7, 0, 0), (1865875376, 1865875503, 'ret_cc1', 43, 8, 0, 0), (1864119088, 1864119102, 'ret_cc2', 6, 548, 0, 0), (1862506592, 1862506607, 'ret_cc1', 5, 326, 26, 0), (1863056336, 1863056715, 'ret_cc5', 62, 26, 0, 0), (1863061984, 1863062519, 'ret_cc9', 144, 33, 0, 0), (1863046992, 1863047101, 'ret_cc3', 34, 139, 0, 0), (1870074592, 1870075005, 'ret_seamless_prologue', 99, 222, 1, 0), (1865476896, 1865476934, 'ret_cc10', 11, 7, 0, 0), (1862883920, 1862884010, 'ret_cc6', 31, 22, 0, 0), (1862865968, 1862866055, 'ret_cc9', 35, 1, 0, 0), (1863029664, 1863029772, 'ret_cc4', 40, 1, 0, 0), (1862880736, 1862880767, 'ret_cc1', 10, 2, 0, 0), (1866196416, 1866196930, 'ret_cc14', 147, 4, 0, 0), (1865758144, 1865758225, 'ret_cc15', 31, 1, 1, 0), (1865758048, 1865758129, 'ret_cc15', 31, 1, 1, 0)]
for (_te, _ee, _ke, _ne, _c8, _c9, _dn) in EXT0:
    se, ee, ke, _ = walk(_te, maxn=40000)
    ce = census(_te)
    ck("E9.ext_%x" % _te, (ee, ke, len(se), sum(1 for _a, x in ce if x == "E8"), sum(1 for _a, x in ce if x == "E9"), len(find_dword_refs(_te)))
       == (_ee, _ke, _ne, _c8, _c9, _dn), "协作者 extent/kind/条数/E8/E9/dword")

# ============ E10 分态贴图设置原语 FUN_6f0bba40（R512 沿留④） ============
seqX, endX, kindX, _ = walk(0x6F0BBA40)
ck("E10.ext", (endX, kindX, len(seqX)) == (0x6F0BBB37, "ret_cc9", 91), "91 条 247B")
_dX = _GD["X"]
ck("E10.string", _dX[0x6F0BBA9E][3] == "0x6f95ca18" and read_cstr(0x6F95CA18, 60) == "CSimpleButton.cpp" and _dX[0x6F0BBA99][3] == "0x80"
   and _dX[0x6F0BBAA3][3] == "0xe8", "alloc 锚 CSimpleButton.cpp:0x80·0xE8 字节")
ck("E10.flow", _dX[0x6F0BBA6D][3] == "ecx, dword ptr [edi + ebx*4 + 0x158]" and _dX[0x6F0BBA7B][3] == "0x6f0c11e0" and _dX[0x6F0BBAC6][3] == "0x6f0bfbd0"
   and _dX[0x6F0BBADF][3] == "0x6f0c11e0" and _dX[0x6F0BBAED][3] == "0x6f0bd750" and _dX[0x6F0BBAF6][3] == "0x6f0bbb40", "惰建→名字完成→锚装→存态四 callee")
ck("E10.census", len(census(0x6F0BBA40)) == 33 and find_dword_refs(0x6F0BBA40) == [], "census 33 E8·dword 零（R512 callee 表 join）")

# ============ E11 小体 SEQ 全钉＋provenance ============
SMALLB = [(1862862832, 1862862963, 'ret_cc13', 57, [('0x6f0907f0', '55', 'push', 'ebp'), ('0x6f0907f1', '8bec', 'mov', 'ebp, esp'), ('0x6f0907f3', '51', 'push', 'ecx'), ('0x6f0907f4', '53', 'push', 'ebx'), ('0x6f0907f5', '8bd9', 'mov', 'ebx, ecx'), ('0x6f0907f7', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f0907fe', '56', 'push', 'esi'), ('0x6f0907ff', '57', 'push', 'edi'), ('0x6f090800', '8bfa', 'mov', 'edi, edx'), ('0x6f090802', '8b832c010000', 'mov', 'eax, dword ptr [ebx + 0x12c]'), ('0x6f090808', '85c0', 'test', 'eax, eax'), ('0x6f09080a', '7520', 'jne', '0x6f09082c'), ('0x6f09080c', '8b732c', 'mov', 'esi, dword ptr [ebx + 0x2c]'), ('0x6f09080f', '8d4b1c', 'lea', 'ecx, [ebx + 0x1c]'), ('0x6f090812', 'e8d90efcff', 'call', '0x6f0516f0'), ('0x6f090817', '8d4dfc', 'lea', 'ecx, [ebp - 4]'), ('0x6f09081a', '85c0', 'test', 'eax, eax'), ('0x6f09081c', '51', 'push', 'ecx'), ('0x6f09081d', 'b9900d956f', 'mov', 'ecx, 0x6f950d90'), ('0x6f090822', '8bd6', 'mov', 'edx, esi'), ('0x6f090824', '0f45c8', 'cmovne', 'ecx, eax'), ('0x6f090827', 'e864060000', 'call', '0x6f090e90'), ('0x6f09082c', '8bcf', 'mov', 'ecx, edi'), ('0x6f09082e', 'ffd0', 'call', 'eax'), ('0x6f090830', '8b4b28', 'mov', 'ecx, dword ptr [ebx + 0x28]'), ('0x6f090833', '8bf8', 'mov', 'edi, eax'), ('0x6f090835', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'), ('0x6f090838', '8bd6', 'mov', 'edx, esi'), ('0x6f09083a', '57', 'push', 'edi'), ('0x6f09083b', '894f78', 'mov', 'dword ptr [edi + 0x78], ecx'), ('0x6f09083e', '8bcb', 'mov', 'ecx, ebx'), ('0x6f090840', 'e81b590000', 'call', '0x6f096160'), ('0x6f090845', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f090848', '8b17', 'mov', 'edx, dword ptr [edi]'), ('0x6f09084a', '8bcf', 'mov', 'ecx, edi'), ('0x6f09084c', '56', 'push', 'esi'), ('0x6f09084d', 'ff5224', 'call', 'dword ptr [edx + 0x24]'), ('0x6f090850', '85c0', 'test', 'eax, eax'), ('0x6f090852', '7514', 'jne', '0x6f090868'), ('0x6f090854', '8b07', 'mov', 'eax, dword ptr [edi]'), ('0x6f090856', '8bcf', 'mov', 'ecx, edi'), ('0x6f090858', '6a01', 'push', '1'), ('0x6f09085a', 'ff5008', 'call', 'dword ptr [eax + 8]'), ('0x6f09085d', '5f', 'pop', 'edi'), ('0x6f09085e', '5e', 'pop', 'esi'), ('0x6f09085f', '33c0', 'xor', 'eax, eax'), ('0x6f090861', '5b', 'pop', 'ebx'), ('0x6f090862', '8be5', 'mov', 'esp, ebp'), ('0x6f090864', '5d', 'pop', 'ebp'), ('0x6f090865', 'c20400', 'ret', '4'), ('0x6f090868', '8bc7', 'mov', 'eax, edi'), ('0x6f09086a', '5f', 'pop', 'edi'), ('0x6f09086b', '5e', 'pop', 'esi'), ('0x6f09086c', '5b', 'pop', 'ebx'), ('0x6f09086d', '8be5', 'mov', 'esp, ebp'), ('0x6f09086f', '5d', 'pop', 'ebp'), ('0x6f090870', 'c20400', 'ret', '4')]), (1862862672, 1862862831, 'ret_cc1', 64, [('0x6f090750', '55', 'push', 'ebp'), ('0x6f090751', '8bec', 'mov', 'ebp, esp'), ('0x6f090753', '83ec0c', 'sub', 'esp, 0xc'), ('0x6f090756', '53', 'push', 'ebx'), ('0x6f090757', '8bd9', 'mov', 'ebx, ecx'), ('0x6f090759', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f090760', '56', 'push', 'esi'), ('0x6f090761', '57', 'push', 'edi'), ('0x6f090762', '8bfa', 'mov', 'edi, edx'), ('0x6f090764', '895df4', 'mov', 'dword ptr [ebp - 0xc], ebx'), ('0x6f090767', '8b8300010000', 'mov', 'eax, dword ptr [ebx + 0x100]'), ('0x6f09076d', '897df8', 'mov', 'dword ptr [ebp - 8], edi'), ('0x6f090770', '85c0', 'test', 'eax, eax'), ('0x6f090772', '7520', 'jne', '0x6f090794'), ('0x6f090774', '8b732c', 'mov', 'esi, dword ptr [ebx + 0x2c]'), ('0x6f090777', '8d4b1c', 'lea', 'ecx, [ebx + 0x1c]'), ('0x6f09077a', 'e8710ffcff', 'call', '0x6f0516f0'), ('0x6f09077f', '8d4dfc', 'lea', 'ecx, [ebp - 4]'), ('0x6f090782', '85c0', 'test', 'eax, eax'), ('0x6f090784', '51', 'push', 'ecx'), ('0x6f090785', 'b9900d956f', 'mov', 'ecx, 0x6f950d90'), ('0x6f09078a', '8bd6', 'mov', 'edx, esi'), ('0x6f09078c', '0f45c8', 'cmovne', 'ecx, eax'), ('0x6f09078f', 'e89c060000', 'call', '0x6f090e30'), ('0x6f090794', 'ff750c', 'push', 'dword ptr [ebp + 0xc]'), ('0x6f090797', '8b5328', 'mov', 'edx, dword ptr [ebx + 0x28]'), ('0x6f09079a', '8bcf', 'mov', 'ecx, edi'), ('0x6f09079c', 'ffd0', 'call', 'eax'), ('0x6f09079e', '8b7514', 'mov', 'esi, dword ptr [ebp + 0x14]'), ('0x6f0907a1', '8bd8', 'mov', 'ebx, eax'), ('0x6f0907a3', '8b7d10', 'mov', 'edi, dword ptr [ebp + 0x10]'), ('0x6f0907a6', '8b55f8', 'mov', 'edx, dword ptr [ebp - 8]'), ('0x6f0907a9', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f0907ac', '56', 'push', 'esi'), ('0x6f0907ad', '53', 'push', 'ebx'), ('0x6f0907ae', '57', 'push', 'edi'), ('0x6f0907af', 'e89c520000', 'call', '0x6f095a50'), ('0x6f0907b4', '8bce', 'mov', 'ecx, esi'), ('0x6f0907b6', 'e8750c0000', 'call', '0x6f091430'), ('0x6f0907bb', 'ff75fc', 'push', 'dword ptr [ebp - 4]'), ('0x6f0907be', '8b03', 'mov', 'eax, dword ptr [ebx]'), ('0x6f0907c0', '8bcb', 'mov', 'ecx, ebx'), ('0x6f0907c2', '57', 'push', 'edi'), ('0x6f0907c3', 'ff90dc000000', 'call', 'dword ptr [eax + 0xdc]'), ('0x6f0907c9', '85c0', 'test', 'eax, eax'), ('0x6f0907cb', '7517', 'jne', '0x6f0907e4'), ('0x6f0907cd', '8b03', 'mov', 'eax, dword ptr [ebx]'), ('0x6f0907cf', '8bcb', 'mov', 'ecx, ebx'), ('0x6f0907d1', '6a01', 'push', '1'), ('0x6f0907d3', 'ff90d8000000', 'call', 'dword ptr [eax + 0xd8]'), ('0x6f0907d9', '5f', 'pop', 'edi'), ('0x6f0907da', '5e', 'pop', 'esi'), ('0x6f0907db', '33c0', 'xor', 'eax, eax'), ('0x6f0907dd', '5b', 'pop', 'ebx'), ('0x6f0907de', '8be5', 'mov', 'esp, ebp'), ('0x6f0907e0', '5d', 'pop', 'ebp'), ('0x6f0907e1', 'c21000', 'ret', '0x10'), ('0x6f0907e4', '5f', 'pop', 'edi'), ('0x6f0907e5', '5e', 'pop', 'esi'), ('0x6f0907e6', '8bc3', 'mov', 'eax, ebx'), ('0x6f0907e8', '5b', 'pop', 'ebx'), ('0x6f0907e9', '8be5', 'mov', 'esp, ebp'), ('0x6f0907eb', '5d', 'pop', 'ebp'), ('0x6f0907ec', 'c21000', 'ret', '0x10')]), (1862863456, 1862863510, 'ret_cc10', 22, [('0x6f090a60', '55', 'push', 'ebp'), ('0x6f090a61', '8bec', 'mov', 'ebp, esp'), ('0x6f090a63', '56', 'push', 'esi'), ('0x6f090a64', '51', 'push', 'ecx'), ('0x6f090a65', 'b9fc9cbb6f', 'mov', 'ecx, 0x6fbb9cfc'), ('0x6f090a6a', '8bf2', 'mov', 'esi, edx'), ('0x6f090a6c', 'e87fa4fdff', 'call', '0x6f06aef0'), ('0x6f090a71', '85c0', 'test', 'eax, eax'), ('0x6f090a73', '741a', 'je', '0x6f090a8f'), ('0x6f090a75', 'f7404800000008', 'test', 'dword ptr [eax + 0x48], 0x8000000'), ('0x6f090a7c', '7411', 'je', '0x6f090a8f'), ('0x6f090a7e', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f090a81', '8bd6', 'mov', 'edx, esi'), ('0x6f090a83', '8bc8', 'mov', 'ecx, eax'), ('0x6f090a85', 'e866fdffff', 'call', '0x6f0907f0'), ('0x6f090a8a', '5e', 'pop', 'esi'), ('0x6f090a8b', '5d', 'pop', 'ebp'), ('0x6f090a8c', 'c20400', 'ret', '4'), ('0x6f090a8f', '33c0', 'xor', 'eax, eax'), ('0x6f090a91', '5e', 'pop', 'esi'), ('0x6f090a92', '5d', 'pop', 'ebp'), ('0x6f090a93', 'c20400', 'ret', '4')]), (1862879584, 1862879655, 'ret_cc9', 29, [('0x6f094960', '55', 'push', 'ebp'), ('0x6f094961', '8bec', 'mov', 'ebp, esp'), ('0x6f094963', '56', 'push', 'esi'), ('0x6f094964', '57', 'push', 'edi'), ('0x6f094965', 'ff7510', 'push', 'dword ptr [ebp + 0x10]'), ('0x6f094968', '8b7d0c', 'mov', 'edi, dword ptr [ebp + 0xc]'), ('0x6f09496b', '8bf1', 'mov', 'esi, ecx'), ('0x6f09496d', '57', 'push', 'edi'), ('0x6f09496e', 'ff7508', 'push', 'dword ptr [ebp + 8]'), ('0x6f094971', 'e81ae1ffff', 'call', '0x6f092a90'), ('0x6f094976', '8b7644', 'mov', 'esi, dword ptr [esi + 0x44]'), ('0x6f094979', '85f6', 'test', 'esi, esi'), ('0x6f09497b', '7e24', 'jle', '0x6f0949a1'), ('0x6f09497d', '8d4900', 'lea', 'ecx, [ecx]'), ('0x6f094980', '837e0800', 'cmp', 'dword ptr [esi + 8], 0'), ('0x6f094984', '7514', 'jne', '0x6f09499a'), ('0x6f094986', '8b4e0c', 'mov', 'ecx, dword ptr [esi + 0xc]'), ('0x6f094989', 'f7414800000008', 'test', 'dword ptr [ecx + 0x48], 0x8000000'), ('0x6f094990', '7408', 'je', '0x6f09499a'), ('0x6f094992', '57', 'push', 'edi'), ('0x6f094993', '33d2', 'xor', 'edx, edx'), ('0x6f094995', 'e856beffff', 'call', '0x6f0907f0'), ('0x6f09499a', '8b7604', 'mov', 'esi, dword ptr [esi + 4]'), ('0x6f09499d', '85f6', 'test', 'esi, esi'), ('0x6f09499f', '7fdf', 'jg', '0x6f094980'), ('0x6f0949a1', '5f', 'pop', 'edi'), ('0x6f0949a2', '5e', 'pop', 'esi'), ('0x6f0949a3', '5d', 'pop', 'ebp'), ('0x6f0949a4', 'c20c00', 'ret', '0xc')]), (1862885728, 1862885807, 'ret_cc1', 31, [('0x6f096160', '55', 'push', 'ebp'), ('0x6f096161', '8bec', 'mov', 'ebp, esp'), ('0x6f096163', '51', 'push', 'ecx'), ('0x6f096164', '56', 'push', 'esi'), ('0x6f096165', '8bf1', 'mov', 'esi, ecx'), ('0x6f096167', '57', 'push', 'edi'), ('0x6f096168', '8bfa', 'mov', 'edi, edx'), ('0x6f09616a', '837e3800', 'cmp', 'dword ptr [esi + 0x38], 0'), ('0x6f09616e', '8b462c', 'mov', 'eax, dword ptr [esi + 0x2c]'), ('0x6f096171', '8b0485b8a4956f', 'mov', 'eax, dword ptr [eax*4 + 0x6f95a4b8]'), ('0x6f096178', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'), ('0x6f09617b', '751c', 'jne', '0x6f096199'), ('0x6f09617d', '8d4e1c', 'lea', 'ecx, [esi + 0x1c]'), ('0x6f096180', 'e86bb5fbff', 'call', '0x6f0516f0'), ('0x6f096185', '85c0', 'test', 'eax, eax'), ('0x6f096187', 'b9900d956f', 'mov', 'ecx, 0x6f950d90'), ('0x6f09618c', '57', 'push', 'edi'), ('0x6f09618d', '0f45c8', 'cmovne', 'ecx, eax'), ('0x6f096190', '51', 'push', 'ecx'), ('0x6f096191', '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'), ('0x6f096194', 'e807320200', 'call', '0x6f0b93a0'), ('0x6f096199', '8bce', 'mov', 'ecx, esi'), ('0x6f09619b', 'e840ecffff', 'call', '0x6f094de0'), ('0x6f0961a0', '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'), ('0x6f0961a3', '57', 'push', 'edi'), ('0x6f0961a4', 'ff55fc', 'call', 'dword ptr [ebp - 4]'), ('0x6f0961a7', '5f', 'pop', 'edi'), ('0x6f0961a8', '5e', 'pop', 'esi'), ('0x6f0961a9', '8be5', 'mov', 'esp, ebp'), ('0x6f0961ab', '5d', 'pop', 'ebp'), ('0x6f0961ac', 'c20400', 'ret', '4')]), (1865715376, 1865715494, 'ret_cc10', 42, [('0x6f348eb0', '55', 'push', 'ebp'), ('0x6f348eb1', '8bec', 'mov', 'ebp, esp'), ('0x6f348eb3', '6aff', 'push', '-1'), ('0x6f348eb5', '68e19d8d6f', 'push', '0x6f8d9de1'), ('0x6f348eba', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f348ec0', '50', 'push', 'eax'), ('0x6f348ec1', '83ec08', 'sub', 'esp, 8'), ('0x6f348ec4', '56', 'push', 'esi'), ('0x6f348ec5', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f348eca', '33c5', 'xor', 'eax, ebp'), ('0x6f348ecc', '50', 'push', 'eax'), ('0x6f348ecd', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f348ed0', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f348ed6', '8bf1', 'mov', 'esi, ecx'), ('0x6f348ed8', '6a00', 'push', '0'), ('0x6f348eda', '6a5a', 'push', '0x5a'), ('0x6f348edc', '68d8bd986f', 'push', '0x6f98bdd8'), ('0x6f348ee1', '68ac010000', 'push', '0x1ac'), ('0x6f348ee6', 'e83d77ddff', 'call', '0x6f120628'), ('0x6f348eeb', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'), ('0x6f348eee', '8945ec', 'mov', 'dword ptr [ebp - 0x14], eax'), ('0x6f348ef1', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f348ef8', '85c0', 'test', 'eax, eax'), ('0x6f348efa', '7418', 'je', '0x6f348f14'), ('0x6f348efc', '56', 'push', 'esi'), ('0x6f348efd', '8bc8', 'mov', 'ecx, eax'), ('0x6f348eff', 'e88cac0300', 'call', '0x6f383b90'), ('0x6f348f04', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f348f07', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f348f0e', '59', 'pop', 'ecx'), ('0x6f348f0f', '5e', 'pop', 'esi'), ('0x6f348f10', '8be5', 'mov', 'esp, ebp'), ('0x6f348f12', '5d', 'pop', 'ebp'), ('0x6f348f13', 'c3', 'ret', ''), ('0x6f348f14', '33c0', 'xor', 'eax, eax'), ('0x6f348f16', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f348f19', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f348f20', '59', 'pop', 'ecx'), ('0x6f348f21', '5e', 'pop', 'esi'), ('0x6f348f22', '8be5', 'mov', 'esp, ebp'), ('0x6f348f24', '5d', 'pop', 'ebp'), ('0x6f348f25', 'c3', 'ret', '')]), (1865940096, 1865940492, 'ret_cc4', 115, [('0x6f37fc80', '55', 'push', 'ebp'), ('0x6f37fc81', '8bec', 'mov', 'ebp, esp'), ('0x6f37fc83', '6aff', 'push', '-1'), ('0x6f37fc85', '68e3cf8d6f', 'push', '0x6f8dcfe3'), ('0x6f37fc8a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f37fc90', '50', 'push', 'eax'), ('0x6f37fc91', '83ec0c', 'sub', 'esp, 0xc'), ('0x6f37fc94', '53', 'push', 'ebx'), ('0x6f37fc95', '56', 'push', 'esi'), ('0x6f37fc96', '57', 'push', 'edi'), ('0x6f37fc97', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f37fc9c', '33c5', 'xor', 'eax, ebp'), ('0x6f37fc9e', '50', 'push', 'eax'), ('0x6f37fc9f', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f37fca2', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f37fca8', '8bd9', 'mov', 'ebx, ecx'), ('0x6f37fcaa', '895df0', 'mov', 'dword ptr [ebp - 0x10], ebx'), ('0x6f37fcad', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'), ('0x6f37fcb0', '56', 'push', 'esi'), ('0x6f37fcb1', 'e81aa8d3ff', 'call', '0x6f0ba4d0'), ('0x6f37fcb6', '8d8b60010000', 'lea', 'ecx, [ebx + 0x160]'), ('0x6f37fcbc', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f37fcc3', 'c7033000996f', 'mov', 'dword ptr [ebx], 0x6f990030'), ('0x6f37fcc9', 'c7835c01000000000000', 'mov', 'dword ptr [ebx + 0x15c], 0'), ('0x6f37fcd3', 'e8f8e5ffff', 'call', '0x6f37e2d0'), ('0x6f37fcd8', '8d8b88010000', 'lea', 'ecx, [ebx + 0x188]'), ('0x6f37fcde', 'e86de6ffff', 'call', '0x6f37e350'), ('0x6f37fce3', 'c783b001000001000000', 'mov', 'dword ptr [ebx + 0x1b0], 1'), ('0x6f37fced', '8d83b8010000', 'lea', 'eax, [ebx + 0x1b8]'), ('0x6f37fcf3', 'c70000000000', 'mov', 'dword ptr [eax], 0'), ('0x6f37fcf9', 'c7400400000000', 'mov', 'dword ptr [eax + 4], 0'), ('0x6f37fd00', '8900', 'mov', 'dword ptr [eax], eax'), ('0x6f37fd02', 'f7d0', 'not', 'eax'), ('0x6f37fd04', 'c783b401000000000000', 'mov', 'dword ptr [ebx + 0x1b4], 0'), ('0x6f37fd0e', '8983bc010000', 'mov', 'dword ptr [ebx + 0x1bc], eax'), ('0x6f37fd14', '6a04', 'push', '4'), ('0x6f37fd16', '6a03', 'push', '3'), ('0x6f37fd18', '8bcb', 'mov', 'ecx, ebx'), ('0x6f37fd1a', 'c645fc03', 'mov', 'byte ptr [ebp - 4], 3'), ('0x6f37fd1e', 'e8cdb3d3ff', 'call', '0x6f0bb0f0'), ('0x6f37fd23', '51', 'push', 'ecx'), ('0x6f37fd24', '8bcb', 'mov', 'ecx, ebx'), ('0x6f37fd26', 'c7042421b0323e', 'mov', 'dword ptr [esp], 0x3e32b021'), ('0x6f37fd2d', 'e82edcd3ff', 'call', '0x6f0bd960'), ('0x6f37fd32', '51', 'push', 'ecx'), ('0x6f37fd33', '8bcb', 'mov', 'ecx, ebx'), ('0x6f37fd35', 'c704249418043e', 'mov', 'dword ptr [esp], 0x3e041894'), ('0x6f37fd3c', 'e87fdad3ff', 'call', '0x6f0bd7c0'), ('0x6f37fd41', '6a01', 'push', '1'), ('0x6f37fd43', '83ec08', 'sub', 'esp, 8'), ('0x6f37fd46', '8bcb', 'mov', 'ecx, ebx'), ('0x6f37fd48', 'c74424046f12033b', 'mov', 'dword ptr [esp + 4], 0x3b03126f'), ('0x6f37fd50', 'c70424fca9f1bb', 'mov', 'dword ptr [esp], 0xbbf1a9fc'), ('0x6f37fd57', '6a08', 'push', '8'), ('0x6f37fd59', '56', 'push', 'esi'), ('0x6f37fd5a', '6a08', 'push', '8'), ('0x6f37fd5c', 'e83fdbd3ff', 'call', '0x6f0bd8a0'), ('0x6f37fd61', 'c7450800000000', 'mov', 'dword ptr [ebp + 8], 0'), ('0x6f37fd68', 'eb06', 'jmp', '0x6f37fd70'), ('0x6f37fd6a', '8d9b00000000', 'lea', 'ebx, [ebx]'), ('0x6f37fd70', '33ff', 'xor', 'edi, edi'), ('0x6f37fd72', '6a00', 'push', '0'), ('0x6f37fd74', '686c010000', 'push', '0x16c'), ('0x6f37fd79', '68a000996f', 'push', '0x6f9900a0'), ('0x6f37fd7e', '68b8010000', 'push', '0x1b8'), ('0x6f37fd83', 'e8a008daff', 'call', '0x6f120628'), ('0x6f37fd88', '8945ec', 'mov', 'dword ptr [ebp - 0x14], eax'), ('0x6f37fd8b', '8945e8', 'mov', 'dword ptr [ebp - 0x18], eax'), ('0x6f37fd8e', 'c645fc04', 'mov', 'byte ptr [ebp - 4], 4'), ('0x6f37fd92', '85c0', 'test', 'eax, eax'), ('0x6f37fd94', '740e', 'je', '0x6f37fda4'), ('0x6f37fd96', '6a00', 'push', '0'), ('0x6f37fd98', '53', 'push', 'ebx'), ('0x6f37fd99', '8bc8', 'mov', 'ecx, eax'), ('0x6f37fd9b', 'e870000000', 'call', '0x6f37fe10'), ('0x6f37fda0', '8bf0', 'mov', 'esi, eax'), ('0x6f37fda2', 'eb02', 'jmp', '0x6f37fda6'), ('0x6f37fda4', '33f6', 'xor', 'esi, esi'), ('0x6f37fda6', '8b06', 'mov', 'eax, dword ptr [esi]'), ('0x6f37fda8', '8bce', 'mov', 'ecx, esi'), ('0x6f37fdaa', 'c645fc03', 'mov', 'byte ptr [ebp - 4], 3'), ('0x6f37fdae', 'c7869000000000000000', 'mov', 'dword ptr [esi + 0x90], 0'), ('0x6f37fdb8', 'ff5064', 'call', 'dword ptr [eax + 0x64]'), ('0x6f37fdbb', '6a01', 'push', '1'), ('0x6f37fdbd', '56', 'push', 'esi'), ('0x6f37fdbe', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'), ('0x6f37fdc1', '8bcb', 'mov', 'ecx, ebx'), ('0x6f37fdc3', '57', 'push', 'edi'), ('0x6f37fdc4', '56', 'push', 'esi'), ('0x6f37fdc5', 'e866a9d3ff', 'call', '0x6f0ba730'), ('0x6f37fdca', '47', 'inc', 'edi'), ('0x6f37fdcb', '83ff03', 'cmp', 'edi, 3'), ('0x6f37fdce', '72a2', 'jb', '0x6f37fd72'), ('0x6f37fdd0', '46', 'inc', 'esi'), ('0x6f37fdd1', '897508', 'mov', 'dword ptr [ebp + 8], esi'), ('0x6f37fdd4', '83fe04', 'cmp', 'esi, 4'), ('0x6f37fdd7', '7297', 'jb', '0x6f37fd70'), ('0x6f37fdd9', 'e8c2ebf8ff', 'call', '0x6f30e9a0'), ('0x6f37fdde', '85c0', 'test', 'eax, eax'), ('0x6f37fde0', '7414', 'je', '0x6f37fdf6'), ('0x6f37fde2', '6a00', 'push', '0'), ('0x6f37fde4', '8bd3', 'mov', 'edx, ebx'), ('0x6f37fde6', 'b9fcb7986f', 'mov', 'ecx, 0x6f98b7fc'), ('0x6f37fdeb', 'e8700cd1ff', 'call', '0x6f090a60'), ('0x6f37fdf0', '89835c010000', 'mov', 'dword ptr [ebx + 0x15c], eax'), ('0x6f37fdf6', '8bc3', 'mov', 'eax, ebx'), ('0x6f37fdf8', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f37fdfb', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f37fe02', '59', 'pop', 'ecx'), ('0x6f37fe03', '5f', 'pop', 'edi'), ('0x6f37fe04', '5e', 'pop', 'esi'), ('0x6f37fe05', '5b', 'pop', 'ebx'), ('0x6f37fe06', '8be5', 'mov', 'esp, ebp'), ('0x6f37fe08', '5d', 'pop', 'ebp'), ('0x6f37fe09', 'c20400', 'ret', '4')]), (1865766432, 1865766452, 'ret_cc12', 7, [('0x6f355620', '8b81c8030000', 'mov', 'eax, dword ptr [ecx + 0x3c8]'), ('0x6f355626', '85c0', 'test', 'eax, eax'), ('0x6f355628', '7407', 'je', '0x6f355631'), ('0x6f35562a', '8b805c010000', 'mov', 'eax, dword ptr [eax + 0x15c]'), ('0x6f355630', 'c3', 'ret', ''), ('0x6f355631', '33c0', 'xor', 'eax, eax'), ('0x6f355633', 'c3', 'ret', '')]), (1865476512, 1865476541, 'ret_cc3', 8, [('0x6f30e9a0', 'b90d000000', 'mov', 'ecx, 0xd'), ('0x6f30e9a5', 'e80606d4ff', 'call', '0x6f04efb0'), ('0x6f30e9aa', '8b4010', 'mov', 'eax, dword ptr [eax + 0x10]'), ('0x6f30e9ad', '8b4808', 'mov', 'ecx, dword ptr [eax + 8]'), ('0x6f30e9b0', '33c0', 'xor', 'eax, eax'), ('0x6f30e9b2', '83b91006000001', 'cmp', 'dword ptr [ecx + 0x610], 1'), ('0x6f30e9b9', '0f94c0', 'sete', 'al'), ('0x6f30e9bc', 'c3', 'ret', '')]), (1865477696, 1865477719, 'ret_cc9', 6, [('0x6f30ee40', 'b90d000000', 'mov', 'ecx, 0xd'), ('0x6f30ee45', 'e86601d4ff', 'call', '0x6f04efb0'), ('0x6f30ee4a', '8b4010', 'mov', 'eax, dword ptr [eax + 0x10]'), ('0x6f30ee4d', '8b4008', 'mov', 'eax, dword ptr [eax + 8]'), ('0x6f30ee50', '8b80701c0000', 'mov', 'eax, dword ptr [eax + 0x1c70]'), ('0x6f30ee56', 'c3', 'ret', '')]), (1865475008, 1865475046, 'ret_cc10', 12, [('0x6f30e3c0', 'b90d000000', 'mov', 'ecx, 0xd'), ('0x6f30e3c5', 'e8e60bd4ff', 'call', '0x6f04efb0'), ('0x6f30e3ca', '8b4010', 'mov', 'eax, dword ptr [eax + 0x10]'), ('0x6f30e3cd', '8b4008', 'mov', 'eax, dword ptr [eax + 8]'), ('0x6f30e3d0', '85c0', 'test', 'eax, eax'), ('0x6f30e3d2', '740f', 'je', '0x6f30e3e3'), ('0x6f30e3d4', '83b8bc22000000', 'cmp', 'dword ptr [eax + 0x22bc], 0'), ('0x6f30e3db', '7406', 'je', '0x6f30e3e3'), ('0x6f30e3dd', 'b801000000', 'mov', 'eax, 1'), ('0x6f30e3e2', 'c3', 'ret', ''), ('0x6f30e3e3', '33c0', 'xor', 'eax, eax'), ('0x6f30e3e5', 'c3', 'ret', '')]), (1865762432, 1865762443, 'ret_cc5', 3, [('0x6f354680', 'e89ba4fbff', 'call', '0x6f30eb20'), ('0x6f354685', 'b801000000', 'mov', 'eax, 1'), ('0x6f35468a', 'c3', 'ret', '')]), (1866093696, 1866093765, 'ret_cc11', 26, [('0x6f3a5480', '33d2', 'xor', 'edx, edx'), ('0x6f3a5482', '56', 'push', 'esi'), ('0x6f3a5483', '8bf1', 'mov', 'esi, ecx'), ('0x6f3a5485', '8d4a01', 'lea', 'ecx, [edx + 1]'), ('0x6f3a5488', 'e8139ffaff', 'call', '0x6f34f3a0'), ('0x6f3a548d', '85c0', 'test', 'eax, eax'), ('0x6f3a548f', '742d', 'je', '0x6f3a54be'), ('0x6f3a5491', '8bc8', 'mov', 'ecx, eax'), ('0x6f3a5493', 'e8e8f1faff', 'call', '0x6f354680'), ('0x6f3a5498', 'e8238ff6ff', 'call', '0x6f30e3c0'), ('0x6f3a549d', '8b8e34010000', 'mov', 'ecx, dword ptr [esi + 0x134]'), ('0x6f3a54a3', '85c0', 'test', 'eax, eax'), ('0x6f3a54a5', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f3a54a7', '740e', 'je', '0x6f3a54b7'), ('0x6f3a54a9', '6a01', 'push', '1'), ('0x6f3a54ab', '6a02', 'push', '2'), ('0x6f3a54ad', 'ff5070', 'call', 'dword ptr [eax + 0x70]'), ('0x6f3a54b0', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a54b5', '5e', 'pop', 'esi'), ('0x6f3a54b6', 'c3', 'ret', ''), ('0x6f3a54b7', '6a00', 'push', '0'), ('0x6f3a54b9', '6a01', 'push', '1'), ('0x6f3a54bb', 'ff5070', 'call', 'dword ptr [eax + 0x70]'), ('0x6f3a54be', 'b801000000', 'mov', 'eax, 1'), ('0x6f3a54c3', '5e', 'pop', 'esi'), ('0x6f3a54c4', 'c3', 'ret', '')]), (1865744496, 1865744605, 'ret_cc3', 28, [('0x6f350070', '55', 'push', 'ebp'), ('0x6f350071', '8bec', 'mov', 'ebp, esp'), ('0x6f350073', '6aff', 'push', '-1'), ('0x6f350075', '68f8a08d6f', 'push', '0x6f8da0f8'), ('0x6f35007a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f350080', '50', 'push', 'eax'), ('0x6f350081', '83ec18', 'sub', 'esp, 0x18'), ('0x6f350084', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f350089', '33c5', 'xor', 'eax, ebp'), ('0x6f35008b', '50', 'push', 'eax'), ('0x6f35008c', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f35008f', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f350095', 'c745e000000000', 'mov', 'dword ptr [ebp - 0x20], 0'), ('0x6f35009c', 'c745e484000a00', 'mov', 'dword ptr [ebp - 0x1c], 0xa0084'), ('0x6f3500a3', 'c745e800000000', 'mov', 'dword ptr [ebp - 0x18], 0'), ('0x6f3500aa', 'c745ec02000000', 'mov', 'dword ptr [ebp - 0x14], 2'), ('0x6f3500b1', '66c745f08400', 'mov', 'word ptr [ebp - 0x10], 0x84'), ('0x6f3500b7', 'c745dc806f986f', 'mov', 'dword ptr [ebp - 0x24], 0x6f986f80'), ('0x6f3500be', '8d45dc', 'lea', 'eax, [ebp - 0x24]'), ('0x6f3500c1', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f3500c8', '50', 'push', 'eax'), ('0x6f3500c9', 'e8f2340000', 'call', '0x6f3535c0'), ('0x6f3500ce', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f3500d1', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f3500d8', '59', 'pop', 'ecx'), ('0x6f3500d9', '8be5', 'mov', 'esp, ebp'), ('0x6f3500db', '5d', 'pop', 'ebp'), ('0x6f3500dc', 'c3', 'ret', '')]), (1865737552, 1865737661, 'ret_cc3', 28, [('0x6f34e550', '55', 'push', 'ebp'), ('0x6f34e551', '8bec', 'mov', 'ebp, esp'), ('0x6f34e553', '6aff', 'push', '-1'), ('0x6f34e555', '68889f8d6f', 'push', '0x6f8d9f88'), ('0x6f34e55a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f34e560', '50', 'push', 'eax'), ('0x6f34e561', '83ec18', 'sub', 'esp, 0x18'), ('0x6f34e564', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f34e569', '33c5', 'xor', 'eax, ebp'), ('0x6f34e56b', '50', 'push', 'eax'), ('0x6f34e56c', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f34e56f', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f34e575', 'c745e000000000', 'mov', 'dword ptr [ebp - 0x20], 0'), ('0x6f34e57c', 'c745e485000a00', 'mov', 'dword ptr [ebp - 0x1c], 0xa0085'), ('0x6f34e583', 'c745e800000000', 'mov', 'dword ptr [ebp - 0x18], 0'), ('0x6f34e58a', 'c745ec02000000', 'mov', 'dword ptr [ebp - 0x14], 2'), ('0x6f34e591', '66c745f08500', 'mov', 'word ptr [ebp - 0x10], 0x85'), ('0x6f34e597', 'c745dc8c6f986f', 'mov', 'dword ptr [ebp - 0x24], 0x6f986f8c'), ('0x6f34e59e', '8d45dc', 'lea', 'eax, [ebp - 0x24]'), ('0x6f34e5a1', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f34e5a8', '50', 'push', 'eax'), ('0x6f34e5a9', 'e8b24f0000', 'call', '0x6f353560'), ('0x6f34e5ae', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f34e5b1', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f34e5b8', '59', 'pop', 'ecx'), ('0x6f34e5b9', '8be5', 'mov', 'esp, ebp'), ('0x6f34e5bb', '5d', 'pop', 'ebp'), ('0x6f34e5bc', 'c3', 'ret', '')]), (1866101904, 1866102210, 'ret_cc14', 82, [('0x6f3a7490', '55', 'push', 'ebp'), ('0x6f3a7491', '8bec', 'mov', 'ebp, esp'), ('0x6f3a7493', '83ec70', 'sub', 'esp, 0x70'), ('0x6f3a7496', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f3a749b', '33c5', 'xor', 'eax, ebp'), ('0x6f3a749d', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'), ('0x6f3a74a0', '53', 'push', 'ebx'), ('0x6f3a74a1', '56', 'push', 'esi'), ('0x6f3a74a2', '57', 'push', 'edi'), ('0x6f3a74a3', '8bd9', 'mov', 'ebx, ecx'), ('0x6f3a74a5', 'e89679f6ff', 'call', '0x6f30ee40'), ('0x6f3a74aa', '660f6ec0', 'movd', 'xmm0, eax'), ('0x6f3a74ae', 'f30fe6c0', 'cvtdq2pd', 'xmm0, xmm0'), ('0x6f3a74b2', 'c1e81f', 'shr', 'eax, 0x1f'), ('0x6f3a74b5', 'f20f5804c5c017956f', 'addsd', 'xmm0, qword ptr [eax*8 + 0x6f9517c0]'), ('0x6f3a74be', '660f5ac0', 'cvtpd2ps', 'xmm0, xmm0'), ('0x6f3a74c2', 'f30f59057866956f', 'mulss', 'xmm0, dword ptr [0x6f956678]'), ('0x6f3a74ca', 'f30f114590', 'movss', 'dword ptr [ebp - 0x70], xmm0'), ('0x6f3a74cf', 'f30f5805880d956f', 'addss', 'xmm0, dword ptr [0x6f950d88]'), ('0x6f3a74d7', 'e8049e3c00', 'call', '0x6f7712e0'), ('0x6f3a74dc', '660f6ec0', 'movd', 'xmm0, eax'), ('0x6f3a74e0', 'f30fe6c0', 'cvtdq2pd', 'xmm0, xmm0'), ('0x6f3a74e4', 'c1e81f', 'shr', 'eax, 0x1f'), ('0x6f3a74e7', 'f20f5804c5c017956f', 'addsd', 'xmm0, qword ptr [eax*8 + 0x6f9517c0]'), ('0x6f3a74f0', '660f5ac0', 'cvtpd2ps', 'xmm0, xmm0'), ('0x6f3a74f4', 'f30f114594', 'movss', 'dword ptr [ebp - 0x6c], xmm0'), ('0x6f3a74f9', 'f30f5e05b0b4976f', 'divss', 'xmm0, dword ptr [0x6f97b4b0]'), ('0x6f3a7501', 'e8da9d3c00', 'call', '0x6f7712e0'), ('0x6f3a7506', 'f30f104d94', 'movss', 'xmm1, dword ptr [ebp - 0x6c]'), ('0x6f3a750b', '8bf8', 'mov', 'edi, eax'), ('0x6f3a750d', '69cf100e0000', 'imul', 'ecx, edi, 0xe10'), ('0x6f3a7513', '660f6ec1', 'movd', 'xmm0, ecx'), ('0x6f3a7517', 'f30fe6c0', 'cvtdq2pd', 'xmm0, xmm0'), ('0x6f3a751b', 'c1e91f', 'shr', 'ecx, 0x1f'), ('0x6f3a751e', 'f20f5804cdc017956f', 'addsd', 'xmm0, qword ptr [ecx*8 + 0x6f9517c0]'), ('0x6f3a7527', '660f5ac0', 'cvtpd2ps', 'xmm0, xmm0'), ('0x6f3a752b', 'f30f5cc8', 'subss', 'xmm1, xmm0'), ('0x6f3a752f', '0f28c1', 'movaps', 'xmm0, xmm1'), ('0x6f3a7532', 'f30f114d94', 'movss', 'dword ptr [ebp - 0x6c], xmm1'), ('0x6f3a7537', 'f30f5e05a8b4976f', 'divss', 'xmm0, dword ptr [0x6f97b4a8]'), ('0x6f3a753f', 'e89c9d3c00', 'call', '0x6f7712e0'), ('0x6f3a7544', '8bf0', 'mov', 'esi, eax'), ('0x6f3a7546', 'f30f104594', 'movss', 'xmm0, dword ptr [ebp - 0x6c]'), ('0x6f3a754b', '8bce', 'mov', 'ecx, esi'), ('0x6f3a754d', 'c1e104', 'shl', 'ecx, 4'), ('0x6f3a7550', '2bce', 'sub', 'ecx, esi'), ('0x6f3a7552', 'c1e102', 'shl', 'ecx, 2'), ('0x6f3a7555', '660f6ec9', 'movd', 'xmm1, ecx'), ('0x6f3a7559', 'f30fe6c9', 'cvtdq2pd', 'xmm1, xmm1'), ('0x6f3a755d', 'c1e91f', 'shr', 'ecx, 0x1f'), ('0x6f3a7560', 'f20f580ccdc017956f', 'addsd', 'xmm1, qword ptr [ecx*8 + 0x6f9517c0]'), ('0x6f3a7569', '660f5ac9', 'cvtpd2ps', 'xmm1, xmm1'), ('0x6f3a756d', 'f30f5cc1', 'subss', 'xmm0, xmm1'), ('0x6f3a7571', 'e86a9d3c00', 'call', '0x6f7712e0'), ('0x6f3a7576', '50', 'push', 'eax'), ('0x6f3a7577', '56', 'push', 'esi'), ('0x6f3a7578', '57', 'push', 'edi'), ('0x6f3a7579', '68b43d996f', 'push', '0x6f993db4'), ('0x6f3a757e', '8d4598', 'lea', 'eax, [ebp - 0x68]'), ('0x6f3a7581', '6a64', 'push', '0x64'), ('0x6f3a7583', '50', 'push', 'eax'), ('0x6f3a7584', 'e84b90d7ff', 'call', '0x6f1205d4'), ('0x6f3a7589', '8b8b50010000', 'mov', 'ecx, dword ptr [ebx + 0x150]'), ('0x6f3a758f', '8d4598', 'lea', 'eax, [ebp - 0x68]'), ('0x6f3a7592', '83c418', 'add', 'esp, 0x18'), ('0x6f3a7595', '50', 'push', 'eax'), ('0x6f3a7596', 'e8859ad1ff', 'call', '0x6f0c1020'), ('0x6f3a759b', '8b8b30010000', 'mov', 'ecx, dword ptr [ebx + 0x130]'), ('0x6f3a75a1', 'f30f104590', 'movss', 'xmm0, dword ptr [ebp - 0x70]'), ('0x6f3a75a6', '51', 'push', 'ecx'), ('0x6f3a75a7', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'), ('0x6f3a75ac', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f3a75ae', 'ff506c', 'call', 'dword ptr [eax + 0x6c]'), ('0x6f3a75b1', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'), ('0x6f3a75b4', '5f', 'pop', 'edi'), ('0x6f3a75b5', '5e', 'pop', 'esi'), ('0x6f3a75b6', '33cd', 'xor', 'ecx, ebp'), ('0x6f3a75b8', '5b', 'pop', 'ebx'), ('0x6f3a75b9', 'e8679b3c00', 'call', '0x6f771125'), ('0x6f3a75be', '8be5', 'mov', 'esp, ebp'), ('0x6f3a75c0', '5d', 'pop', 'ebp'), ('0x6f3a75c1', 'c3', 'ret', '')]), (1866101504, 1866101666, 'ret_cc14', 52, [('0x6f3a7300', '55', 'push', 'ebp'), ('0x6f3a7301', '8bec', 'mov', 'ebp, esp'), ('0x6f3a7303', '51', 'push', 'ecx'), ('0x6f3a7304', '53', 'push', 'ebx'), ('0x6f3a7305', '56', 'push', 'esi'), ('0x6f3a7306', '8bf1', 'mov', 'esi, ecx'), ('0x6f3a7308', '57', 'push', 'edi'), ('0x6f3a7309', '8b8648010000', 'mov', 'eax, dword ptr [esi + 0x148]'), ('0x6f3a730f', '8b8068010000', 'mov', 'eax, dword ptr [eax + 0x168]'), ('0x6f3a7315', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'), ('0x6f3a7318', '85c0', 'test', 'eax, eax'), ('0x6f3a731a', '7425', 'je', '0x6f3a7341'), ('0x6f3a731c', '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'), ('0x6f3a7320', '741f', 'je', '0x6f3a7341'), ('0x6f3a7322', '8b8e4c010000', 'mov', 'ecx, dword ptr [esi + 0x14c]'), ('0x6f3a7328', '83b96801000000', 'cmp', 'dword ptr [ecx + 0x168], 0'), ('0x6f3a732f', '7410', 'je', '0x6f3a7341'), ('0x6f3a7331', '6a00', 'push', '0'), ('0x6f3a7333', 'e8d84ad1ff', 'call', '0x6f0bbe10'), ('0x6f3a7338', '6a00', 'push', '0'), ('0x6f3a733a', '8bce', 'mov', 'ecx, esi'), ('0x6f3a733c', 'e86f000000', 'call', '0x6f3a73b0'), ('0x6f3a7341', '33d2', 'xor', 'edx, edx'), ('0x6f3a7343', '8d4a01', 'lea', 'ecx, [edx + 1]'), ('0x6f3a7346', 'e85580faff', 'call', '0x6f34f3a0'), ('0x6f3a734b', '8b1d3842be6f', 'mov', 'ebx, dword ptr [0x6fbe4238]'), ('0x6f3a7351', '33d2', 'xor', 'edx, edx'), ('0x6f3a7353', '3955fc', 'cmp', 'dword ptr [ebp - 4], edx'), ('0x6f3a7356', '8bf8', 'mov', 'edi, eax'), ('0x6f3a7358', '0f94c2', 'sete', 'dl'), ('0x6f3a735b', '8b7334', 'mov', 'esi, dword ptr [ebx + 0x34]'), ('0x6f3a735e', '8bce', 'mov', 'ecx, esi'), ('0x6f3a7360', '52', 'push', 'edx'), ('0x6f3a7361', 'e82abae8ff', 'call', '0x6f232d90'), ('0x6f3a7366', '8bce', 'mov', 'ecx, esi'), ('0x6f3a7368', 'e803dbe8ff', 'call', '0x6f234e70'), ('0x6f3a736d', '8bb7bc030000', 'mov', 'esi, dword ptr [edi + 0x3bc]'), ('0x6f3a7373', '8bce', 'mov', 'ecx, esi'), ('0x6f3a7375', '8b45fc', 'mov', 'eax, dword ptr [ebp - 4]'), ('0x6f3a7378', '898628030000', 'mov', 'dword ptr [esi + 0x328], eax'), ('0x6f3a737e', 'c7868c03000001000000', 'mov', 'dword ptr [esi + 0x38c], 1'), ('0x6f3a7388', 'e863a5fbff', 'call', '0x6f3618f0'), ('0x6f3a738d', '0fb74328', 'movzx', 'eax, word ptr [ebx + 0x28]'), ('0x6f3a7391', '8bce', 'mov', 'ecx, esi'), ('0x6f3a7393', '50', 'push', 'eax'), ('0x6f3a7394', 'e8178cfcff', 'call', '0x6f36ffb0'), ('0x6f3a7399', '5f', 'pop', 'edi'), ('0x6f3a739a', '5e', 'pop', 'esi'), ('0x6f3a739b', '5b', 'pop', 'ebx'), ('0x6f3a739c', '8be5', 'mov', 'esp, ebp'), ('0x6f3a739e', '5d', 'pop', 'ebp'), ('0x6f3a739f', 'c20400', 'ret', '4')]), (1866101680, 1866101758, 'ret_cc2', 26, [('0x6f3a73b0', '55', 'push', 'ebp'), ('0x6f3a73b1', '8bec', 'mov', 'ebp, esp'), ('0x6f3a73b3', '56', 'push', 'esi'), ('0x6f3a73b4', '8bf1', 'mov', 'esi, ecx'), ('0x6f3a73b6', '57', 'push', 'edi'), ('0x6f3a73b7', '8b864c010000', 'mov', 'eax, dword ptr [esi + 0x14c]'), ('0x6f3a73bd', '8bb868010000', 'mov', 'edi, dword ptr [eax + 0x168]'), ('0x6f3a73c3', '85ff', 'test', 'edi, edi'), ('0x6f3a73c5', '7425', 'je', '0x6f3a73ec'), ('0x6f3a73c7', '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'), ('0x6f3a73cb', '741f', 'je', '0x6f3a73ec'), ('0x6f3a73cd', '8b8e48010000', 'mov', 'ecx, dword ptr [esi + 0x148]'), ('0x6f3a73d3', '83b96801000000', 'cmp', 'dword ptr [ecx + 0x168], 0'), ('0x6f3a73da', '7410', 'je', '0x6f3a73ec'), ('0x6f3a73dc', '6a00', 'push', '0'), ('0x6f3a73de', 'e82d4ad1ff', 'call', '0x6f0bbe10'), ('0x6f3a73e3', '6a00', 'push', '0'), ('0x6f3a73e5', '8bce', 'mov', 'ecx, esi'), ('0x6f3a73e7', 'e814ffffff', 'call', '0x6f3a7300'), ('0x6f3a73ec', '8b0d3842be6f', 'mov', 'ecx, dword ptr [0x6fbe4238]'), ('0x6f3a73f2', '57', 'push', 'edi'), ('0x6f3a73f3', 'e808abe1ff', 'call', '0x6f1c1f00'), ('0x6f3a73f8', '5f', 'pop', 'edi'), ('0x6f3a73f9', '5e', 'pop', 'esi'), ('0x6f3a73fa', '5d', 'pop', 'ebp'), ('0x6f3a73fb', 'c20400', 'ret', '4')]), (1865574064, 1865574092, 'ret_cc4', 10, [('0x6f3266b0', '56', 'push', 'esi'), ('0x6f3266b1', '8bf1', 'mov', 'esi, ecx'), ('0x6f3266b3', 'e8d8e5ffff', 'call', '0x6f324c90'), ('0x6f3266b8', '8bd0', 'mov', 'edx, eax'), ('0x6f3266ba', '8bce', 'mov', 'ecx, esi'), ('0x6f3266bc', 'e80f8affff', 'call', '0x6f31f0d0'), ('0x6f3266c1', '8b0d9461be6f', 'mov', 'ecx, dword ptr [0x6fbe6194]'), ('0x6f3266c7', '5e', 'pop', 'esi'), ('0x6f3266c8', '8d0481', 'lea', 'eax, [ecx + eax*4]'), ('0x6f3266cb', 'c3', 'ret', '')]), (1863001200, 1863001207, 'ret_cc9', 2, [('0x6f0b2470', '8b81e4010000', 'mov', 'eax, dword ptr [ecx + 0x1e4]'), ('0x6f0b2476', 'c3', 'ret', '')]), (1862967824, 1862967860, 'ret_cc12', 10, [('0x6f0aa210', '55', 'push', 'ebp'), ('0x6f0aa211', '8bec', 'mov', 'ebp, esp'), ('0x6f0aa213', '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'), ('0x6f0aa216', '8b00', 'mov', 'eax, dword ptr [eax]'), ('0x6f0aa218', '3981f4010000', 'cmp', 'dword ptr [ecx + 0x1f4], eax'), ('0x6f0aa21e', '7410', 'je', '0x6f0aa230'), ('0x6f0aa220', '8981f4010000', 'mov', 'dword ptr [ecx + 0x1f4], eax'), ('0x6f0aa226', 'c7813c02000001000000', 'mov', 'dword ptr [ecx + 0x23c], 1'), ('0x6f0aa230', '5d', 'pop', 'ebp'), ('0x6f0aa231', 'c20400', 'ret', '4')]), (1863039552, 1863039799, 'ret_cc9', 91, [('0x6f0bba40', '55', 'push', 'ebp'), ('0x6f0bba41', '8bec', 'mov', 'ebp, esp'), ('0x6f0bba43', '6aff', 'push', '-1'), ('0x6f0bba45', '68d15e8b6f', 'push', '0x6f8b5ed1'), ('0x6f0bba4a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'), ('0x6f0bba50', '50', 'push', 'eax'), ('0x6f0bba51', '51', 'push', 'ecx'), ('0x6f0bba52', '53', 'push', 'ebx'), ('0x6f0bba53', '56', 'push', 'esi'), ('0x6f0bba54', '57', 'push', 'edi'), ('0x6f0bba55', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), ('0x6f0bba5a', '33c5', 'xor', 'eax, ebp'), ('0x6f0bba5c', '50', 'push', 'eax'), ('0x6f0bba5d', '8d45f4', 'lea', 'eax, [ebp - 0xc]'), ('0x6f0bba60', '64a300000000', 'mov', 'dword ptr fs:[0], eax'), ('0x6f0bba66', '8bf9', 'mov', 'edi, ecx'), ('0x6f0bba68', '8b5d08', 'mov', 'ebx, dword ptr [ebp + 8]'), ('0x6f0bba6b', '6a00', 'push', '0'), ('0x6f0bba6d', '8b8c9f58010000', 'mov', 'ecx, dword ptr [edi + ebx*4 + 0x158]'), ('0x6f0bba74', '85c9', 'test', 'ecx, ecx'), ('0x6f0bba76', '7421', 'je', '0x6f0bba99'), ('0x6f0bba78', 'ff750c', 'push', 'dword ptr [ebp + 0xc]'), ('0x6f0bba7b', 'e860570000', 'call', '0x6f0c11e0'), ('0x6f0bba80', 'b801000000', 'mov', 'eax, 1'), ('0x6f0bba85', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f0bba88', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f0bba8f', '59', 'pop', 'ecx'), ('0x6f0bba90', '5f', 'pop', 'edi'), ('0x6f0bba91', '5e', 'pop', 'esi'), ('0x6f0bba92', '5b', 'pop', 'ebx'), ('0x6f0bba93', '8be5', 'mov', 'esp, ebp'), ('0x6f0bba95', '5d', 'pop', 'ebp'), ('0x6f0bba96', 'c20800', 'ret', '8'), ('0x6f0bba99', '6880000000', 'push', '0x80'), ('0x6f0bba9e', '6818ca956f', 'push', '0x6f95ca18'), ('0x6f0bbaa3', '68e8000000', 'push', '0xe8'), ('0x6f0bbaa8', 'e87b4b0600', 'call', '0x6f120628'), ('0x6f0bbaad', '894508', 'mov', 'dword ptr [ebp + 8], eax'), ('0x6f0bbab0', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'), ('0x6f0bbab3', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'), ('0x6f0bbaba', '85c0', 'test', 'eax, eax'), ('0x6f0bbabc', '7411', 'je', '0x6f0bbacf'), ('0x6f0bbabe', '6a01', 'push', '1'), ('0x6f0bbac0', '6a02', 'push', '2'), ('0x6f0bbac2', '6a00', 'push', '0'), ('0x6f0bbac4', '8bc8', 'mov', 'ecx, eax'), ('0x6f0bbac6', 'e805410000', 'call', '0x6f0bfbd0'), ('0x6f0bbacb', '8bf0', 'mov', 'esi, eax'), ('0x6f0bbacd', 'eb02', 'jmp', '0x6f0bbad1'), ('0x6f0bbacf', '33f6', 'xor', 'esi, esi'), ('0x6f0bbad1', '6a00', 'push', '0'), ('0x6f0bbad3', 'ff750c', 'push', 'dword ptr [ebp + 0xc]'), ('0x6f0bbad6', '8bce', 'mov', 'ecx, esi'), ('0x6f0bbad8', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'), ('0x6f0bbadf', 'e8fc560000', 'call', '0x6f0c11e0'), ('0x6f0bbae4', '85c0', 'test', 'eax, eax'), ('0x6f0bbae6', '742c', 'je', '0x6f0bbb14'), ('0x6f0bbae8', '6a01', 'push', '1'), ('0x6f0bbaea', '57', 'push', 'edi'), ('0x6f0bbaeb', '8bce', 'mov', 'ecx, esi'), ('0x6f0bbaed', 'e85e1c0000', 'call', '0x6f0bd750'), ('0x6f0bbaf2', '56', 'push', 'esi'), ('0x6f0bbaf3', '53', 'push', 'ebx'), ('0x6f0bbaf4', '8bcf', 'mov', 'ecx, edi'), ('0x6f0bbaf6', 'e845000000', 'call', '0x6f0bbb40'), ('0x6f0bbafb', 'b801000000', 'mov', 'eax, 1'), ('0x6f0bbb00', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f0bbb03', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f0bbb0a', '59', 'pop', 'ecx'), ('0x6f0bbb0b', '5f', 'pop', 'edi'), ('0x6f0bbb0c', '5e', 'pop', 'esi'), ('0x6f0bbb0d', '5b', 'pop', 'ebx'), ('0x6f0bbb0e', '8be5', 'mov', 'esp, ebp'), ('0x6f0bbb10', '5d', 'pop', 'ebp'), ('0x6f0bbb11', 'c20800', 'ret', '8'), ('0x6f0bbb14', '85f6', 'test', 'esi, esi'), ('0x6f0bbb16', '7409', 'je', '0x6f0bbb21'), ('0x6f0bbb18', '8b06', 'mov', 'eax, dword ptr [esi]'), ('0x6f0bbb1a', '8bce', 'mov', 'ecx, esi'), ('0x6f0bbb1c', '6a01', 'push', '1'), ('0x6f0bbb1e', 'ff5008', 'call', 'dword ptr [eax + 8]'), ('0x6f0bbb21', '33c0', 'xor', 'eax, eax'), ('0x6f0bbb23', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'), ('0x6f0bbb26', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'), ('0x6f0bbb2d', '59', 'pop', 'ecx'), ('0x6f0bbb2e', '5f', 'pop', 'edi'), ('0x6f0bbb2f', '5e', 'pop', 'esi'), ('0x6f0bbb30', '5b', 'pop', 'ebx'), ('0x6f0bbb31', '8be5', 'mov', 'esp, ebp'), ('0x6f0bbb33', '5d', 'pop', 'ebp'), ('0x6f0bbb34', 'c20800', 'ret', '8')]), (1863039808, 1863039895, 'ret_cc9', 34, [('0x6f0bbb40', '55', 'push', 'ebp'), ('0x6f0bbb41', '8bec', 'mov', 'ebp, esp'), ('0x6f0bbb43', '53', 'push', 'ebx'), ('0x6f0bbb44', '8b5d08', 'mov', 'ebx, dword ptr [ebp + 8]'), ('0x6f0bbb47', '56', 'push', 'esi'), ('0x6f0bbb48', '57', 'push', 'edi'), ('0x6f0bbb49', '8bf9', 'mov', 'edi, ecx'), ('0x6f0bbb4b', '8b8c9f58010000', 'mov', 'ecx, dword ptr [edi + ebx*4 + 0x158]'), ('0x6f0bbb52', '85c9', 'test', 'ecx, ecx'), ('0x6f0bbb54', '7407', 'je', '0x6f0bbb5d'), ('0x6f0bbb56', '8b01', 'mov', 'eax, dword ptr [ecx]'), ('0x6f0bbb58', '6a01', 'push', '1'), ('0x6f0bbb5a', 'ff5008', 'call', 'dword ptr [eax + 8]'), ('0x6f0bbb5d', '8b750c', 'mov', 'esi, dword ptr [ebp + 0xc]'), ('0x6f0bbb60', '85f6', 'test', 'esi, esi'), ('0x6f0bbb62', '740c', 'je', '0x6f0bbb70'), ('0x6f0bbb64', '6a00', 'push', '0'), ('0x6f0bbb66', '6a02', 'push', '2'), ('0x6f0bbb68', '57', 'push', 'edi'), ('0x6f0bbb69', '8bce', 'mov', 'ecx, esi'), ('0x6f0bbb6b', 'e8303e0000', 'call', '0x6f0bf9a0'), ('0x6f0bbb70', '89b49f58010000', 'mov', 'dword ptr [edi + ebx*4 + 0x158], esi'), ('0x6f0bbb77', '85f6', 'test', 'esi, esi'), ('0x6f0bbb79', '7415', 'je', '0x6f0bbb90'), ('0x6f0bbb7b', '3b9f38010000', 'cmp', 'ebx, dword ptr [edi + 0x138]'), ('0x6f0bbb81', '750d', 'jne', '0x6f0bbb90'), ('0x6f0bbb83', '8bce', 'mov', 'ecx, esi'), ('0x6f0bbb85', '89b764010000', 'mov', 'dword ptr [edi + 0x164], esi'), ('0x6f0bbb8b', 'e8e03e0000', 'call', '0x6f0bfa70'), ('0x6f0bbb90', '5f', 'pop', 'edi'), ('0x6f0bbb91', '5e', 'pop', 'esi'), ('0x6f0bbb92', '5b', 'pop', 'ebx'), ('0x6f0bbb93', '5d', 'pop', 'ebp'), ('0x6f0bbb94', 'c20800', 'ret', '8')])]
for (_nm, _en, _kd, _n, _sq) in SMALLB:
    _s5, _e5, _k5, _ = walk(_nm, maxn=20000)
    ck("E11.%x_ext" % _nm, _e5 == _en and _k5 == _kd and len(_s5) == _n, "%s %d 条" % (_kd, _n))
    ck("E11.%x_seq" % _nm, [tuple(x) for x in _s5] == [tuple(x) for x in _sq], "SEQ %d" % _n)
ck("E11.e0193_proxy", 'FUN_6f090a60(名)=按名注册表门控惰建代理'.encode("utf-8") in (_blob('docs/evidence/e0193.md') or b""), 'E-0193 惰建代理 join')
ck("E11.e0193_bit27", 'FUN_6f06aef0 名查节点+0x48 bit27 门→6f0907f0 宿主+0x12c 缓存工厂创建'.encode("utf-8") in (_blob('docs/evidence/e0193.md') or b""), 'E-0193 工厂位 join')
ck("E11.e0333_chain", '实例化 FUN_6f090750（64 条：查名→call eax 工厂派发→FUN_6f095a50/FUN_6f091430→[vt+0xdc]（slot55）初装、失败 [vt+0xd8](1)）'.encode("utf-8") in (_blob('docs/evidence/e0333.md') or b""), 'E-0333 ⑥ 姊妹实例化 slot55 初装 join')
ck("E11.e0333_callers", 'FUN_6f090750/0x6f0907f0 E8 callers 普查＝5/3 站'.encode("utf-8") in (_blob('docs/evidence/e0333.md') or b""), 'E-0333 工厂 caller 普查 join')
ck("E11.e0333_cmdbar", '唯一 E8 caller＝CGameUI ctor FUN_6f349fa0 站 0x6f34abfe'.encode("utf-8") in (_blob('docs/evidence/e0333.md') or b""), 'E-0333 CCommandBar ctor 唯一 caller join')
ck("E11.e0333_onbar", 'FUN_6f3a07d0 OnEvent'.encode("utf-8") in (_blob('docs/evidence/e0333.md') or b""), 'E-0333 姊妹分派体 join')
ck("E11.e0333_finder", '查找器 FUN_6f090e30/0x6f090e90'.encode("utf-8") in (_blob('docs/evidence/e0333.md') or b""), 'E-0333 ⑥ 查找器 join')
ck("E11.e0325_apply", 'FUN_6f096160（79B）＝apply 型处理器派发体'.encode("utf-8") in (_blob('docs/evidence/e0325.md') or b""), 'E-0325 apply 派发体 join')
ck("E11.e0325_stepper", 'FUN_6f095cb0 真体逐句'.encode("utf-8") in (_blob('docs/evidence/e0325.md') or b""), 'E-0325 步进体 extent join')
ck("E11.e0246_simple", 'finder2 FUN_6f0907f0 路 SIMPLE 族专用'.encode("utf-8") in (_blob('docs/evidence/e0246.md') or b""), 'e0246 SIMPLE 族专用 join')
ck("E11.e0209_reg", 'SimpleReplayPanel     wrap=6f348eb0 size=0x1AC ctor=6f383b90'.encode("utf-8") in (_blob('docs/evidence/e0209.md') or b""), 'e0209 注册表行 join')
ck("E11.e0310_cmdbar", 'CCommandBar_Ctor@0x6f37fc80'.encode("utf-8") in (_blob('docs/evidence/e0310.md') or b""), 'E-0310 CCommandBar ctor join')
ck("E11.e0213_ingame", '全体消费门的在局判定'.encode("utf-8") in (_blob('docs/evidence/e0213.md') or b""), 'E-0213 在局判定 join')
ck("E11.e0213_pauseflag", 'FUN_6f30eb20=异或翻转'.encode("utf-8") in (_blob('docs/evidence/e0213.md') or b""), 'E-0213 暂停旗标翻转 join')
ck("E11.e0300_dispatch", '分派体 `FUN_6f3a0660` 在虚表 `0x6f993ba4` 第 3 槽'.encode("utf-8") in (_blob('docs/evidence/e0300.md') or b""), 'E-0300 分派体槽位 join')
ck("E11.e0177_restart", 'FUN_6f1c9940(0,0,0,0) 重开请求'.encode("utf-8") in (_blob('docs/evidence/e0177.md') or b""), 'E-0177 重开请求体 join')
ck("E11.e0246_speedup", '直调 E8 恰 1 站 0x6f3500c9'.encode("utf-8") in (_blob('docs/evidence/e0246.md') or b""), 'e0246 加速直调包装 join')
ck("E11.e0246_speeddn", '直调恰 1 站 0x6f34e5a9'.encode("utf-8") in (_blob('docs/evidence/e0246.md') or b""), 'e0246 减速直调包装 join')
ck("E11.e0340_obsslot", 'FUN_6f356f30（回放观察槽切换体'.encode("utf-8") in (_blob('docs/evidence/e0340.md') or b""), 'E-0340 观察槽切换体 join')
ck("E11.e0279_refill", '12 槽表重填'.encode("utf-8") in (_blob('docs/evidence/e0279.md') or b""), 'E-0279 join')
ck("E11.e0223_texctor", 'FUN_6f0bfbd0=CSimpleTexture 构造'.encode("utf-8") in (_blob('docs/evidence/e0223.md') or b""), 'E-0223 CSimpleTexture ctor join')
ck("E11.e0223_name", 'FUN_6f0c11e0'.encode("utf-8") in (_blob('docs/evidence/e0223.md') or b""), 'E-0223 名字完成端锚 join')
ck("E11.e0070_anchor", '6f0bd750=锚点对装配'.encode("utf-8") in (_blob('docs/evidence/e0070.md') or b""), 'E-0070 锚点对装配 join')
ck("E11.r512_res1", '①slot9 钩调用契约（调用者/频度·两栈参语义·门空返 0 是否重试）'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R512 沿留① 行（本窗消费对象）')
ck("E11.r512_res2", '②观察者子表 slot3=0x6f3a0660 事件分发 own-body（0xe0064..0x6c 消费臂）'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R512 沿留② 行')
ck("E11.r512_res4", '④0x6f0bba40 91 条全 SEQ'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R512 沿留④ 行')
ck("E11.r512_section", '增补·MENU-MAPLIST10-EV'.encode("utf-8") in (_blob('docs/evidence/e0273.md') or b""), 'R512 节 join')
ck("E11.r512_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist10_ev.py") or b"").hexdigest() == '43b8211045a3fc9dbd6f47a7f08f685a3ec466d7d17c8ddec0dd1a1100a71b2e', "R512 探针 sha256")
ck("E11.r512_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist10-ev.txt") or b"").hexdigest() == '08f6f7724bc7e9b5d5f6f6f79407b6fee8d731d94b591f8831c7563376fac097', "R512 摘要 sha256")

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST11-EV 摘要（menu 台账 R514·零桥 capstone PE 直读·机械生成）")
    A.append("# 窗名 MENU-MAPLIST8-EV 续棒（调度派工名）＝证据节名谱顺延 MAPLIST11（MAPLIST10 节名为 R512）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R512 沿留①②④（①slot9 钩调用契约 ②观察者分派体 FUN_6f3a0660 ④FUN_6f0bba40 全 SEQ）")
    A.append("# 口径：机读＝字节/结构事实；读码推断＝语义名；join＝库内身份引用")
    A.append("")
    A.append("== ① slot9 钩调用契约（R512 沿留① 闭合） ==")
    A.append("  vt slot9 间接调用站普查＝全 .text call dword ptr [reg+0x24]（disp8/disp32 两形·esp SIB 排除）＝原始候选 %d＝指令边界验证 %d（宿主未解 %d·解码失配 0）·宿主函数 %d"
             % (len(_sites), len(_nv), len(_nre), len(_hosts)))
    A.append("  帧核心带（0x6f09xxxx..0x6f0cxxxx）六宿主六站＝" + "｜".join("%s∈FUN_%x" % (hex(_hosts[h][0][0]), h) for h in _core))
    A.append("  核心带唯一带返回值检查站＝%s（紧随 test eax,eax／jne）＝帧工厂钩调用；其余五站为 CControl 渲染走查／根窗走查／CSimpleTexture 族通知槽（他族同号槽）"
             % "、".join(hex(x) for x in _chk))
    A.append("  契约（机读）＝CSimpleFrame 族 slot9＝建帧期一次性初始化钩（读码推断名＝帧初装钩）：")
    A.append("    调用者＝帧工厂 FUN_6f0907f0 [0x6f0907f0,0x6f090873) ret_cc13 57 条 131B（E8 恰 3·体内零后跳）＝")
    A.append("      ① 取定义节点+0x12c 工厂 fn（缺→查找器 FUN_6f090e90 按节点名／空串补缺省〔E-0333 ⑥ join〕）→call eax 得新帧 edi")
    A.append("      ② [帧+0x78]=[节点+0x28]（属主回指针）")
    A.append("      ③ FUN_6f096160(节点,透传栈参,帧)＝apply 型处理器派发体 31 条〔E-0325 join〕＝FDF 定义施加")
    A.append("      ④ 帧->vt[9](透传栈参 esi, &局部串 [ebp-4])←站 0x6f09084d")
    A.append("      ⑤ 返非 0→eax=帧·ret 4；返 0→帧->vt[2](1) 析构·xor eax·ret 4")
    A.append("    两栈参语义＝arg1＝工厂栈参原样透传（＝惰建代理 FUN_6f090a60(名,arg1) 的 arg1＝创建者上下文）；arg2＝工厂局部串槽指针（[ebp-4]·初值 0）")
    A.append("    频度＝每建帧实例恰一次（工厂每调用建一帧调一次）；CReplayPanel 实例创建路径＝CCommandBar ctor FUN_6f37fc80（vt 0x6f990030·E-0310 join）内：")
    A.append("      4×3 命令钮环后→门 FUN_6f30e9a0()≠0（[基址+0x610]==1 在局判定·E-0213 join）→FUN_6f090a60('SimpleReplayPanel', this=CCommandBar)→[CCommandBar+0x15c]=帧或 NULL")
    A.append("      ＝创建调用恰 1 站·后跳靶全在门前（钮环）＝门后无环无重试；CCommandBar ctor E8 恰 1∈CGameUI ctor FUN_6f349fa0（直建·E-0333 join）")
    A.append("      消费侧＝getter FUN_6f355620＝[this+0x3c8]→[+0x15c]（空判）")
    A.append("    门空返 0＝帧工厂即刻析构返 NULL·惰建代理透传 NULL·CCommandBar 存 NULL·零重试（工厂／代理／ctor 三体零相关后跳机证·调用各恰 1）")
    A.append("    注册表条目＝.data 0x6fb698e8 {名 0x6f98b7fc 'SimpleReplayPanel'·工厂 fn FUN_6f348eb0·0}（E-0333 ⑥／E-0209 join）＝工厂包装 [0x6f348eb0,0x6f348f26) 42 条＝new(0x1AC,'CReplayPanel.h':0x5a,0)→ctor FUN_6f383b90(节点)")
    A.append("    工厂三入口（E8 恰 3）＝FUN_6f090a60 按名惰建代理 [0x6f090a60,0x6f090a96) 22 条（注册表 0x6fbb9cfc 名查 FUN_6f06aef0→节点+0x48 bit27 门→工厂·E-0193 join）"
             "／FUN_6f094960 29 条（型处理器表 0x6f95a4a0 第 26 项·定义表环内建帧·E-0188／e0246 join）／FUN_6f095cb0 条件子帧实例化步进体（E-0325 join）")
    A.append("    姊妹对合＝屏/对话框族实例化 FUN_6f090750 [0x6f090750,0x6f0907ef) 64 条（E8 恰 5）＝同构：vt[0xdc]（slot55）初装(edi,&局部串)·失败 vt[0xd8](1)（E-0333 ⑥ join）＝两族「初装钩·bool 返回·失败即析构」对称")
    A.append("  族普查（RTTI 基链扫描）＝COL 候选 %d·基链含 CSimpleFrame 类 %d·主表 %d·slot9 覆写 %d 类 %d distinct 体（全 E8/E9 双零·dword 仅 vtable 槽·全 ret 8）"
             % (_nf, _nfam, len(_frows), len(_ov), len({r[4] for r in _ov})))
    A.append("    平凡覆写（mov eax,1; ret 8 与缺省桩同形）＝" + "、".join(r[0] for r in _ov if r[4] in [b for (b, _e, _k, n, _c8, _c9, _d, _r) in _ovc if n == 2]))
    A.append("    实质覆写体表（类＝体 [界) 条数）：")
    _bymap = {}
    for r in _ov:
        _bymap.setdefault(r[4], []).append(r[0])
    for (b, e, k, n, c8, c9, d, r) in _ovc:
        if n == 2:
            continue
        A.append("      %s＝[0x%x,%s) %s n=%d E8=%d E9=%d dw=%d" % ("／".join(x.replace(".?AV", "").replace("@@", "") for x in _bymap[b]), b, hex(e), k, n, c8, c9, len(d)))
    A.append("    缺省桩 0x6f0b9650 mov eax,1; ret 8·dword 引用 %d＝未覆写类数" % len(find_dword_refs(0x6F0B9650)))
    A.append("  惰建代理 17 caller 名表（站·宿主·名）：")
    for (st, h, nva, nm) in _rows:
        A.append("    %s∈FUN_%x %s@%s" % (hex(st), h, nm, hex(nva)))
    A.append("")
    A.append("== ② 观察者分派体 FUN_6f3a0660（R512 沿留② 闭合） ==")
    A.append("  体界＝[0x6f3a0660,0x6f3a07d0) 368B＝派发段 [0x6f3a0660,0x6f3a0698) %d 条＋臂段 [0x6f3a0698,0x6f3a07ac) %d 条＋跳表 9×dword [0x6f3a07ac,0x6f3a07d0)·体字节 sha256=%s"
             % (len(_A), len(_B), hashlib.sha256(raw(0x6F3A0660, 0x170)).hexdigest()))
    A.append("  右界＝邻体 FUN_6f3a07d0 序言 55 8b ec（CResourceBar OnEvent·E-0333 join·7 项表 0x6f3a0854）＋slot 转发 thunk 0x6f3a0870（jmp [vt+0x6c]）＋cc 墙 0x6f3a087c")
    A.append("  通道＝观察者子表 0x6f993ba4 slot3（vt+0xc·CReplayPanel@[this+0x124] 内嵌 CObserver）·E8/E9 双零·dword 恰 1（E-0300 join）")
    A.append("  派发＝CGameUI=FUN_6f34f3a0(1)（空→返 0）→idx=[event+8]−0xe0064→(unsigned)idx>8→default→jmp [idx*4+0x6f3a07ac]")
    A.append("  臂表（名＝读码推断·机读站为准）：")
    A.append("    0xe0064 Pause → arm 0x6f3a0698：FUN_6f3a5480(panel=观察者−0x124)＝暂停切换体 26 条（FUN_6f354680→FUN_6f30eb20 暂停旗标异或翻转〔E-0213 join〕·FUN_6f30e3c0 读旗标→暂停钮 vt[28](2,1)／(1,0)）→返 1")
    A.append("    0xe0065 SpeedUp → call FUN_6f350070(this=CGameUI)＝加速直调包装 28 条·E8 恰 1（事件 0xa0084→FUN_6f3535c0〔e0246 join〕）→返 1")
    A.append("    0xe0066 SpeedDown → call FUN_6f34e550＝减速直调包装 28 条·E8 恰 1（事件 0xa0085→FUN_6f353560〔e0246 join〕）→返 1")
    A.append("    0xe0067 Restart → [0x6fbe4238] 空判→FUN_6f1c9940(game,0,1,1,1)（重开请求体〔E-0177 join〕）→返 1")
    A.append("    0xe0068 → default（无动作返 1·零引用）")
    A.append("    0xe0069 ReplayVisionMenu → arm 0x6f3a072f：idx=[菜单+0x1f0]→槽=[panel+0x17c+4*idx]（12 槽表）→FUN_6f356f30(CGameUI,槽)＝回放观察槽切换体〔E-0340 join·尾调 FUN_6f355620→FUN_6f3be5c0(槽) 12 槽表重填〕"
             "→标题帧值写（0x6f0b2470 取 [菜单+0x1e4] 文本帧→0x6f0aa210 写 [帧+0x1f4]·脏标 +0x23c）→返 1")
    A.append("    0xe006a FogCheckBox → FUN_6f3a7300(panel,1)＝迷雾开关切换体 52 条（与相机勾选框互斥→0x6f232d90(旗)／[CGameUI+0x3bc]+0x328／+0x38c=1／FUN_6f3618f0）→返 1")
    A.append("    0xe006b tick → FUN_6f3a7490(panel)＝回放计时刷新体 82 条·E8 恰 1（t=FUN_6f30ee40() ms→秒(+0.5 取整)→H／M／S 三次取整 0x6f7712e0→'%02d:%02d:%02d\\n'→置渲染文本 0x6f0c1020([panel+0x150])"
             "·[panel+0x130]->vt[27](秒 float)＝进度位置 setter）→返 1")
    A.append("    0xe006c CameraCheckBox → FUN_6f3a73b0(panel,1)＝相机开关切换体 26 条（与雾勾选框互斥→FUN_6f1c1f00(game,状态)〔E-0213 join〕）→返 1")
    A.append("  副产品＝R512 未决③ 类槽语义由 tick 臂机读闭合：ReplayStatusBar vt[27](float 秒)＝进度位置 setter（slot9 建帧期调 0＝归零）·调度令③不取＝仅登记")
    A.append("  协作者 extent 表（探针内重推）：")
    for (_te, _ee, _ke, _ne, _c8, _c9, _dn) in EXT0:
        A.append("    %x [,%x) %s n=%d E8in=%d E9in=%d dw=%d" % (_te, _ee, _ke, _ne, _c8, _c9, _dn))
    A.append("")
    A.append("== ④ 分态贴图设置原语 FUN_6f0bba40（R512 沿留④ 闭合） ==")
    A.append("  [0x6f0bba40,0x6f0bbb37) ret_cc9 91 条 247B＝FUN_6f0bba40(钮, state, 名)：")
    A.append("    ecx=[this+0x158+4*state]（分态子帧）非空→0x6f0c11e0(子帧,名,0)〔E-0223 名字完成端锚 join〕→返 1")
    A.append("    空→new(0xE8,'CSimpleButton.cpp':0x80,0)→CSimpleTexture ctor 0x6f0bfbd0(0,2,1)〔E-0223 join〕→0x6f0c11e0(名) 失败→vt[2](1) 返 0"
             "→0x6f0bd750(贴图,钮,1) 锚点对装配〔E-0070 join〕→0x6f0bbb40(钮,state,贴图) 存态→返 1")
    A.append("  census 33 E8·dword 零")
    A.append("")
    A.append("== 未决登记（本窗新增·零猜测） ==")
    A.append("  ①FUN_6f090a60 三产物类身份等 E-0193 未决②＝本刀族普查给出类名表（覆写 19 类）·逐类建帧语义归各域窗")
    A.append("  ②观察者 vt slot2 派发环（CObserver 基表 0x6f95651c）到 slot3 的事件递送形（event 结构＋[event+8] 码源）＝E-0102 事件域 join 不展开")
    A.append("  ③实质覆写 16 类逐体 SEQ＝各域窗（InfoPanel 族 9／CResourceBar／CUpperButtonBar／CInfoPanelUnitDetail 350 条等）")
    A.append("  ④R512 未决③⑤承原样（vt[27] 类槽语义已由本刀 tick 臂副产品闭合·运行期面不取）")
    A.append("")
    A.append("== SEQ 全钉清单 ==")
    for (_nm, _en, _kd, _n, _sq) in SMALLB:
        A.append("-- FUN_%x [,%x) %s n=%d" % (_nm, _en, _kd, _n))
        for _i, (_a, _hx, _mn, _ops) in enumerate(_sq):
            A.append("%3d %s %-20s %-7s %s" % (_i, _a, _hx, _mn, _ops))
        A.append("")
    A.append("-- FUN_6f3a0660 派发段 [0x6f3a0660,0x6f3a0698)")
    for _i, (_a, _hx, _mn, _ops) in enumerate(_A):
        A.append("%3d %s %-20s %-7s %s" % (_i, _a, _hx, _mn, _ops))
    A.append("-- FUN_6f3a0660 臂段 [0x6f3a0698,0x6f3a07ac)")
    for _i, (_a, _hx, _mn, _ops) in enumerate(_B):
        A.append("%3d %s %-20s %-7s %s" % (_i, _a, _hx, _mn, _ops))
    A.append("-- 跳表 @0x6f3a07ac（码 0xe0064..0x6c）＝" + " ".join(hex(x) for x in _t9))
    A.append("-- 邻体 FUN_6f3a07d0 跳表 @0x6f3a0854（7 项）＝" + " ".join(hex(x) for x in [u32(0x6F3A0854 + 4 * i) for i in range(7)]))
    A.append("-- thunk 0x6f3a0870＝" + " ; ".join("%s %s" % (mn, ops) for (a, hx, mn, ops) in decode_range(0x6F3A0870, 0x6F3A087C)))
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
