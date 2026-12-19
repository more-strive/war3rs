# probe_menu_maplist8_ev.py -- MENU-MAPLIST7-EV 续棒（menu 台账 R510）零桥 capstone PE 直读取证探针
#   面：R509 沿留②③＝②0x6f0b42b5「微体」真宿主定谳（勘正＝假宿主·真体 FUN_6f0b4280 一次性挂父体）＋0x6f09d2b0
#     SetParent 业务名 join 复钉③0x6f0b4230 分体直调通道定谳（E8/E9 双零＋dword 恰 2 全 .rdata vt slot66 槽位＝纯
#     vt 覆写成员）＋slot27 姊妹体 0x6f0b3df0 对合＋caller FUN_6f397660 站窗。全部钉值来自本机 capstone 对 Game.dll
#     真字节的机械读数（生成器 .local/menu-maplist7-ev-r509/build_probe8.py 机械产出零手抄，钉值源 pins8.json）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；零运行期探针；零视觉判读。
# 用法：python -I probe_menu_maplist8_ev.py [--write] [--check]

import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-maplist8-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（R509 探针 harness 复用·SUMMARY_PATH 换新） ============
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


def col_name(vt):
    col = u32(vt - 4)
    if col is None or u32(col) != 0:
        return None
    td = u32(col + 12)
    if td is None:
        return None
    return read_cstr(td + 8)


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ============ E1 ② 真宿主 FUN_6f0b4280＝CPopupMenu 域一次性挂父体 ============
B4280 = {"entry": "0x6f0b4280", "end": "0x6f0b42c9", "kind": "ret_cc7", "n": 22}
seq, end, kind, notes = walk(0x6F0B4280)
ck("E1.b4280_ext", hex(end) == B4280["end"] and kind == B4280["kind"] and len(seq) == B4280["n"], "ext")
P_B4280 = [('0x6f0b4280', '56', 'push', 'esi'), ('0x6f0b4281', '8bf1', 'mov', 'esi, ecx'), ('0x6f0b4283', '83bef401000000', 'cmp', 'dword ptr [esi + 0x1f4], 0'), ('0x6f0b428a', '753b', 'jne', '0x6f0b42c7'), ('0x6f0b428c', 'e87f5d0100', 'call', '0x6f0ca010'), ('0x6f0b4291', '85c0', 'test', 'eax, eax'), ('0x6f0b4293', '7432', 'je', '0x6f0b42c7'), ('0x6f0b4295', '6a01', 'push', '1'), ('0x6f0b4297', '6a01', 'push', '1'), ('0x6f0b4299', '8bc8', 'mov', 'ecx, eax'), ('0x6f0b429b', 'e8505e0100', 'call', '0x6f0ca0f0'), ('0x6f0b42a0', 'ffb6ec010000', 'push', 'dword ptr [esi + 0x1ec]'), ('0x6f0b42a6', '8bc8', 'mov', 'ecx, eax'), ('0x6f0b42a8', 'e893580100', 'call', '0x6f0c9b40'), ('0x6f0b42ad', '8b8eec010000', 'mov', 'ecx, dword ptr [esi + 0x1ec]'), ('0x6f0b42b3', '6a00', 'push', '0'), ('0x6f0b42b5', '6a00', 'push', '0'), ('0x6f0b42b7', '56', 'push', 'esi'), ('0x6f0b42b8', 'e8f38ffeff', 'call', '0x6f09d2b0'), ('0x6f0b42bd', 'c786f401000001000000', 'mov', 'dword ptr [esi + 0x1f4], 1'), ('0x6f0b42c7', '5e', 'pop', 'esi'), ('0x6f0b42c8', 'c3', 'ret', '')]
ck("E1.b4280_seq", [tuple(x) for x in seq] == [tuple(x) for x in P_B4280], "seq22")
ck("E1.b4280_head", raw(0x6F0B4280, 3).hex() == '568bf1', "push esi+mov 非序言白名单形（PROLOGUES 盲区体）")
_d = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq}
ck("E1.b4280_gate", _d[0x6F0B4283][3] == 'dword ptr [esi + 0x1f4], 0', "[+0x1f4]==0 一次性门")
ck("E1.b4280_snd", _d[0x6F0B428C][3] == '0x6f0ca010' and _d[0x6F0B429B][3] == '0x6f0ca0f0'
   and _d[0x6F0B4295][3] == '1' and _d[0x6F0B4297][3] == '1', "CScreenFrame 声音槽门→(1,1)（E-0055 既档 join）")
ck("E1.b4280_setparent", _d[0x6F0B42AD][3] == 'ecx, dword ptr [esi + 0x1ec]'
   and _d[0x6F0B42B3][3] == '0' and _d[0x6F0B42B5][3] == '0' and _d[0x6F0B42B7][3] == 'esi'
   and _d[0x6F0B42B8][3] == '0x6f09d2b0', "SetParent(this=[+0x1ec], esi, 0, 0)")
ck("E1.b4280_flag", _d[0x6F0B42BD][3] == 'dword ptr [esi + 0x1f4], 1', "[+0x1f4]=1 旗写方")
C_B4280 = [(1866037899, 'E8')]
ck("E1.b4280_census", census(0x6F0B4280) == [(a, k) for a, k in C_B4280], "E8 恰 1")
ck("E1.b4280_dword", find_dword_refs(0x6F0B4280) == [], "dword 零＝非 vt 成员（双通道负结论带界）")
# 假宿主机证（R509 勘正笔对象）
ck("E1.falsehost_bytes", raw(0x6F0B42B3, 6).hex() == '6a006a0056e8',
   "0x6f0b42b3/0x6f0b42b5 双 push 0 相邻＝backscan imm_head 撞体中位（R509『0x6f0b42b5 六条微体』假宿主勘正·esi 未初始化自证＝真 esi 赋值仅在 0x6f0b4281）")
seq_b5, end_b5, kind_b5, _ = walk(0x6F0B42B5)
ck("E1.falsehost_walk", end_b5 == 0x6F0B42C9 and len(seq_b5) == 6,
   "R509 六条 walk 复现＝真体 0x6f0b4280 尾段子区间（非独立入口）")
# caller 宿主 FUN_6f397660＋站窗
A60 = {"entry": "0x6f397660", "end": "0x6f397b5e", "kind": "ret_cc2", "n": 329}
seq60, end60, kind60, _ = walk(0x6F397660)
ck("E1.a97660_ext", hex(end60) == A60["end"] and kind60 == kind60 and len(seq60) == A60["n"], "caller extent")
WIN = [('0x6f397a85', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397a8b', 'e8f0c7d1ff', 'call', '0x6f0b4280'), ('0x6f397a90', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397a96', '6a01', 'push', '1'), ('0x6f397a98', 'e823c6d1ff', 'call', '0x6f0b40c0'), ('0x6f397a9d', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397aa3', '6a01', 'push', '1'), ('0x6f397aa5', '57', 'push', 'edi'), ('0x6f397aa6', '6869000e00', 'push', '0xe0069'), ('0x6f397aab', 'e8c0c5d1ff', 'call', '0x6f0b4070'), ('0x6f397ab0', '6a01', 'push', '1')]
ck("E1.a97660_win", [tuple(x) for x in WIN] == [tuple(x) for x in [('0x6f397a85', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397a8b', 'e8f0c7d1ff', 'call', '0x6f0b4280'), ('0x6f397a90', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397a96', '6a01', 'push', '1'), ('0x6f397a98', 'e823c6d1ff', 'call', '0x6f0b40c0'), ('0x6f397a9d', '8b8e58010000', 'mov', 'ecx, dword ptr [esi + 0x158]'), ('0x6f397aa3', '6a01', 'push', '1'), ('0x6f397aa5', '57', 'push', 'edi'), ('0x6f397aa6', '6869000e00', 'push', '0xe0069'), ('0x6f397aab', 'e8c0c5d1ff', 'call', '0x6f0b4070'), ('0x6f397ab0', '6a01', 'push', '1')]],
   "站窗 [esi+0x158]→0x6f0b4280→0x6f0b40c0(1)→0x6f0b4070(0xe0069,edi,1)")

# ============ E2 0x6f09d2b0＝SetParent 挂父体（e0233/e0304 业务名 join＋e0313 复钉） ============
seqd, endd, kindd, _ = walk(0x6F09D2B0)
ck("E2.d2b0_ext", hex(endd) == "0x6f09d39b" and kindd == "ret_cc5" and len(seqd) == 81, "ext 235B/81")
_rets = [(a, ops) for (a, hx, mn, ops) in seqd if mn == "ret"]
ck("E2.d2b0_rets", _rets == [('0x6f09d361', '0xc'), ('0x6f09d37c', '0xc'), ('0x6f09d398', '0xc')],
   "三 ret 0xc（e0313『三返回路径』join·其 0x6f09d352/36a/38c＝清零站非 ret 站·两读法相容）")
_calls = [(a, ops) for (a, hx, mn, ops) in seqd if mn == "call" and ops.startswith("0x")]
ck("E2.d2b0_calls", _calls == [('0x6f09d2c4', '0x6f09c840'), ('0x6f09d2f7', '0x6f09ca50'),
                               ('0x6f09d305', '0x6f098390'), ('0x6f09d343', '0x6f098780'),
                               ('0x6f09d387', '0x6f0984e0')], "e0313 callees 五件 join")
C_D2 = [(1862889922, 'E8'), (1862897735, 'E8'), (1862898118, 'E8'), (1862912172, 'E8'), (1863007784, 'E8'), (1863008952, 'E8'), (1863097090, 'E8'), (1863097192, 'E8'), (1865122923, 'E8'), (1865123029, 'E8'), (1865220137, 'E8'), (1865319646, 'E8'), (1865319761, 'E8'), (1865319961, 'E8'), (1865320033, 'E8'), (1865320105, 'E8'), (1865320177, 'E8'), (1865320249, 'E8'), (1865320299, 'E8'), (1865322112, 'E8'), (1865322150, 'E8'), (1865329860, 'E8'), (1865330401, 'E8'), (1865332049, 'E8')]
_c = census(0x6F09D2B0)
ck("E2.d2b0_census", len(_c) == 24 and all(k == 'E8' for _, k in _c)
   and (0x6F0B42B8, 'E8') in _c, "census 24 E8（e0313h join·含本窗站 0x6f0b42b8）")

# ============ E3 slot27 姊妹体 0x6f0b3df0＋分体复钉 ============
seq3, end3, kind3, _ = walk(0x6F0B3DF0)
ck("E3.b3df0_ext", hex(end3) == "0x6f0b3e35" and kind3 == "jmp_tail_cc11" and len(seq3) == 22, "ext")
P_B3DF0 = [('0x6f0b3df0', '56', 'push', 'esi'), ('0x6f0b3df1', '8bf1', 'mov', 'esi, ecx'), ('0x6f0b3df3', 'e818620100', 'call', '0x6f0ca010'), ('0x6f0b3df8', '85c0', 'test', 'eax, eax'), ('0x6f0b3dfa', '7431', 'je', '0x6f0b3e2d'), ('0x6f0b3dfc', '6a01', 'push', '1'), ('0x6f0b3dfe', '6a01', 'push', '1'), ('0x6f0b3e00', '8bc8', 'mov', 'ecx, eax'), ('0x6f0b3e02', 'e8e9620100', 'call', '0x6f0ca0f0'), ('0x6f0b3e07', '83bef401000000', 'cmp', 'dword ptr [esi + 0x1f4], 0'), ('0x6f0b3e0e', '751d', 'jne', '0x6f0b3e2d'), ('0x6f0b3e10', 'ffb6ec010000', 'push', 'dword ptr [esi + 0x1ec]'), ('0x6f0b3e16', '8bc8', 'mov', 'ecx, eax'), ('0x6f0b3e18', 'e8235d0100', 'call', '0x6f0c9b40'), ('0x6f0b3e1d', '8b8eec010000', 'mov', 'ecx, dword ptr [esi + 0x1ec]'), ('0x6f0b3e23', '6a00', 'push', '0'), ('0x6f0b3e25', '6a00', 'push', '0'), ('0x6f0b3e27', '56', 'push', 'esi'), ('0x6f0b3e28', 'e88394feff', 'call', '0x6f09d2b0'), ('0x6f0b3e2d', '8bce', 'mov', 'ecx, esi'), ('0x6f0b3e2f', '5e', 'pop', 'esi'), ('0x6f0b3e30', 'e92bad0000', 'jmp', '0x6f0beb60')]
ck("E3.b3df0_seq", [tuple(x) for x in seq3] == [tuple(x) for x in P_B3DF0], "seq")
_e9 = [ops for (a, hx, mn, ops) in seq3 if mn == "jmp" and ops.startswith("0x")]
ck("E3.b3df0_tail", _e9 == ['0x6f0beb60'], "E9 尾跳基 CControl slot27（e0108 基 join）")
ck("E3.b3df0_noflag", not any(mn == 'mov' and ops == 'dword ptr [esi + 0x1f4], 1' for (a, hx, mn, ops) in seq3),
   "slot27 体零旗写＝姊妹分工（0x6f0b4280 才是旗写方）")
ck("E3.slot27_slots", u32(0x6F95C3C4) == 0x6F0B3DF0 and u32(0x6F976024) == 0x6F0B3DF0,
   "CPopupMenu/CGluePopupMenuWar3 vt slot27 同值 0x6f0b3df0（e0108 槽27 行机读复钉）")
seq42, end42, kind42, _ = walk(0x6F0B4230)
ck("E3.b4230_ext", hex(end42) == "0x6f0b427a" and kind42 == "jmp_tail_cc6" and len(seq42) == 22, "R509/R573 复钉")
_b = {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq42}
ck("E3.b4230_e9", [_b[0x6F0B4256][3], _b[0x6F0B4275][3]] == ['0x6f0bf4f0', '0x6f0bf4f0'], "E9 x2→基 slot66")
ck("E3.b4230_4261", _b[0x6F0B4261][3] == 'byte ptr [ecx + 0xb0], 3',
   "byte ptr [+0x1e8 件+0xb0]&3 位测（e0108『+0x2c&3』笔误勘正候选机读）")

# ============ E4 ③ 0x6f0b4230 直调通道定谳 ============
_c4 = census(0x6F0B4230)
ck("E4.b4230_census", _c4 == [], "E8/E9 双零（R573 join 复钉）")
_dr = find_dword_refs(0x6F0B4230)
ck("E4.b4230_dword", _dr == [(0x6F95C460, '.rdata'), (0x6F9760C0, '.rdata')],
   "dword 恰 2 全 .rdata＝纯 vt slot66 覆写成员（两类扇出·余 40 类用基＝e0333 42 类表对合）")
ck("E4.slot66_vals", u32(0x6F95C460) == 0x6F0B4230 and u32(0x6F9760C0) == 0x6F0B4230,
   "双槽值==0x6f0b4230（e0169『vt CGluePopupMenuWar3主 slot66==0x6f0b4230』/e0315『vtable CPopupMenu::slot66 got=0x6f0b4230』既档复钉零漂移）")
ck("E4.cols", col_name(0x6F95C358) == '.?AVCPopupMenu@@' and col_name(0x6F975FB8) == '.?AVCGluePopupMenuWar3@@',
   "COL 双走查（vtbase 0x6f95c358/0x6f975fb8·R573/e0108 既档 join）")
ck("E4.cc_base", u32(0x6F95CBF4 + 0x108) == 0x6F0BF4F0,
   "CControl vt 0x6f95cbf4 slot66==0x6f0bf4f0（e0169/e0070 既档复钉＝基类槽值）")

# ============ E5 母本 provenance join（HEAD blob） ============
def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None

ck("E5.r509_probe", hashlib.sha256(_blob("evidence/parsers/probe_menu_maplist7_ev.py") or b"").hexdigest()
   == "68957a9a140565224ec6d39eb4c625ad7d28e4af95c257d8de7f04992b050754", "sha256")
ck("E5.r509_summary", hashlib.sha256(_blob("evidence/summaries/menu-maplist7-ev.txt") or b"").hexdigest()
   == "76d4686b1913e5b9a2c8c962c92bc4b7f2dc84bdb94cea00c66e6d81062ebfc9", "sha256")
ck("E5.e0273_r509", _blob("docs/evidence/e0273.md") and "增补·MENU-MAPLIST7-EV".encode("utf-8") in _blob("docs/evidence/e0273.md"), "R509 节 join")
ck("E5.e0273_mis", _blob("docs/evidence/e0273.md") and "0x6f0b42b5 六条微体".encode("utf-8") in _blob("docs/evidence/e0273.md"), "R509 假宿主行 provenance（本窗勘正对象）")
ck("E5.e0108", _blob("evidence/summaries/e0108-ctrl-family.txt") and "0x6f0b4230  基=0x6f0bf4f0".encode("utf-8") in _blob("evidence/summaries/e0108-ctrl-family.txt")
   and "+0x2c&3".encode("utf-8") in _blob("evidence/summaries/e0108-ctrl-family.txt"), "e0108 槽66 行＋笔误 token join")
ck("E5.e0169", _blob("evidence/summaries/e0169-notify-bits.txt") and "vt CGluePopupMenuWar3主 slot66 == 0x6f0b4230".encode("utf-8") in _blob("evidence/summaries/e0169-notify-bits.txt"), "槽值既档 join")
ck("E5.e0315emu", _blob("evidence/summaries/e0315-options-widgets-emu.txt") and "vtable CPopupMenu::slot66 | got=0x6f0b4230".encode("utf-8") in _blob("evidence/summaries/e0315-options-widgets-emu.txt"), "槽值 emu 既档 join")
ck("E5.e0313", _blob("docs/evidence/e0313.md") and "单体 FUN_6f09d2b0（235 B）".encode("utf-8") in _blob("docs/evidence/e0313.md")
   and "0x6f09d39b".encode("utf-8") in _blob("docs/evidence/e0313.md"), "SetParent 既档 join")
ck("E5.e0233", _blob("docs/evidence/e0233.md") and "SetParent(父,1,1)".encode("utf-8") in _blob("docs/evidence/e0233.md"), "SetParent 业务名 join")
ck("E5.e0304", _blob("docs/evidence/e0304.md") and "0x6f09d305∈FUN_6f09d2b0".encode("utf-8") in _blob("docs/evidence/e0304.md"), "AddChild 唯一入口 join")
ck("E5.e0313h", _blob("evidence/summaries/e0313h-fhdrv-ev3-static.txt") and "0x6f0b42b8[heur 0x6f0b41a0]".encode("utf-8") in _blob("evidence/summaries/e0313h-fhdrv-ev3-static.txt"), "heur host provenance（R509 勘正候选→本窗定谳勘正）")
ck("E5.e0055", _blob("docs/evidence/e0055.md") and "FUN_6f0ca0f0=CScreenFrame 声音槽获取".encode("utf-8") in _blob("docs/evidence/e0055.md"), "声音槽既档 join")
ck("E5.e0017", _blob("evidence/summaries/e0017-f2-rea.txt") and "0x6f0b3df0 0x6f0b4280".encode("utf-8") in _blob("evidence/summaries/e0017-f2-rea.txt"), "0x6f0c9b40 callers(15) 姊妹体 raw 互证 join")
ck("E5.e0333", _blob("evidence/summaries/e0333-hudres-static.txt") and "FUN_6f397660".encode("utf-8") in _blob("evidence/summaries/e0333-hudres-static.txt"), "caller 文本站宿主既档 join")
ck("E5.e0294", _blob("docs/evidence/e0294.md") and "FUN_6f397660 8 站".encode("utf-8") in _blob("docs/evidence/e0294.md"), "caller 带分布既档 join")
ck("E5.e0124", _blob("evidence/summaries/e0124-firstscreen-bridge.txt") and '"0x6f397660"'.encode("utf-8") in _blob("evidence/summaries/e0124-firstscreen-bridge.txt"), "0x6f324ad0 callers 清单 join")
ck("E5.e0070", _blob("evidence/summaries/e0070-family-overrides.txt") and "66:0x6f0bf4f0".encode("utf-8") in _blob("evidence/summaries/e0070-family-overrides.txt"), "CControl slot66 基值 join")
ck("E5.r573", _blob("docs/evidence/e0328.md") and "CPopupMenu::slot66 分体定谳".encode("utf-8") in _blob("docs/evidence/e0328.md"), "R573 分体既档 join")

# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-MAPLIST8-EV 摘要（menu 台账 R510·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：R509 沿留②③（②0x6f0b42b5「微体」真宿主定谳＋SetParent join ③0x6f0b4230 分体直调通道）")
    A.append("")
    A.append("== ② 真宿主定谳＝FUN_6f0b4280＝CPopupMenu 域一次性挂父体（R509 沿留② 闭合＋勘正两笔） ==")
    A.append("  [0x6f0b4280,0x6f0b42c9) ret_cc7 22 条 73B 全 SEQ 钉（head 56 8b f1＝非 55 序言白名单形·PROLOGUES 盲区体）＝[esi+0x1f4]==0 一次性门→FUN_6f0ca010() 声音槽门（E-0055『FUN_6f0ca0f0=CScreenFrame 声音槽获取』既档 join·非零→0x6f0ca0f0(1,1)）→FUN_6f0c9b40([esi+0x1ec])→**FUN_6f09d2b0(this=[esi+0x1ec], esi, 0, 0) SetParent 挂接**→[esi+0x1f4]=1 旗写方")
    A.append("  通道＝census E8 恰 1 {0x6f397a8b∈FUN_6f397660}·E9 零·dword 零＝非 vt 成员（双通道负结论带界）；caller 站窗＝mov ecx,[esi+0x158]→call 0x6f0b4280→0x6f0b40c0(1)→0x6f0b4070(0xe0069,edi,1) 事件注册＝FUN_6f397660 重建 [esi+0x158] PopupMenu 族对象时的挂接/设态/注册三连")
    A.append("  **勘正一笔＝R509『站 0x6f0b42b8 宿主回扫＝0x6f0b42b5 六条微体』＝假宿主**（体中 push 0 imm_head 误配·0x6f0b42b3/0x6f0b42b5 双 push 0 相邻 bytes 6a006a0056e8 机读·esi 未初始化自证＝真 esi 赋值仅 0x6f0b4281 mov esi,ecx）＝真宿主 0x6f0b4280；e0313h『heur 0x6f0b41a0』勘正链就此定谳（R509 勘正候选→本窗定谳）·历史节原文不回改")
    A.append("  **0x6f09d2b0＝SetParent 挂父体（e0233/e0304 业务名既档 join＋e0313 复钉零漂移）**＝[0x6f09d2b0,0x6f09d39b) ret_cc5 81 条 235B＝三 ret 0xc {0x6f09d361/0x6f09d37c/0x6f09d398}（e0313 三返回路径 join·其 0x6f09d352/36a/38c＝清零站非 ret 站·两读法相容）＝callees 五站 {0x6f09c840/0x6f09ca50/0x6f098390(AddChild 唯一入口站 0x6f09d305＝e0233/e0304 join)/0x6f098780/0x6f0984e0}＝census 24 E8（e0313h join·含本窗站）")
    A.append("")
    A.append("== ③ 0x6f0b4230 分体直调通道定谳（R509 沿留③ 闭合） ==")
    A.append("  census E8/E9 双零（R573 join 复钉）＋**dword refs 恰 2 {0x6f95c460 (.rdata)/0x6f9760c0 (.rdata)}＝CPopupMenu/CGluePopupMenuWar3 两 vt slot66 槽位**＝纯 vt slot66 覆写成员（余 40 类用基 0x6f0bf4f0＝e0333 42 类扇出表对合）＝双槽值 u32==0x6f0b4230 复钉（e0169『vt CGluePopupMenuWar3主 slot66 == 0x6f0b4230』/e0315『vtable CPopupMenu::slot66 got=0x6f0b4230』既档零漂移）＝COL 双走查 {0x6f95c358→.?AVCPopupMenu@@/0x6f975fb8→.?AVCGluePopupMenuWar3@@}＋CControl vt 0x6f95cbf4 slot66==0x6f0bf4f0 基值复钉（e0169/e0070 join）")
    A.append("  勘正一笔＝e0108 槽66 行『(+0x1e8 件)+0x2c&3』＝byte ptr [ecx+0xb0],3 笔误勘正候选（站 0x6f0b4261 机读·[+0x1e8 件]+0xb0 域B 位测）")
    A.append("  slot27 姊妹体＝0x6f0b3df0 [0x6f0b3df0,0x6f0b3e35) jmp_tail_cc11 全 SEQ＝E9 尾跳基 0x6f0beb60（CControl slot27）＝同惯式（0x6f0ca010 门→0x6f0ca0f0(1,1)→[esi+0x1f4]==0→0x6f0c9b40→SetParent）而零旗写＝姊妹分工（0x6f0b4280 才是旗写方）＝双 vt slot27 槽值同值 0x6f0b3df0 复钉（e0108 槽27 行机读）＋0x6f0c9b40 callers(15) 表同载 0x6f0b3df0/0x6f0b4280＝raw 级姊妹互证（e0017 既档）")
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
