# probe_menu_campload_ev.py -- MENU-CAMPLOAD-EV（glue 台账 menu R513）零桥 capstone PE 直读取证探针
#   面①：战役装载体 FUN_6f76dbb0 own-body 全形＋调用面＋产物域（e0316 S9ROWS-EV 余沿留「战役装载体」闭合）。
#   面②：Campaign 屏（屏 7 CCampaignMenu）[+0x3d4] 槽身份/写方/装配时机/读方谱＋与 3D 背景链关系定谳
#        （e0270 消费注记二「余 Campaign 3D 场景精灵 [+0x3d4] 未装配沿留」闭合）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/menu-campload-ev-r513/build_probe.py
#   机械产出零手抄；资源面＝生效 MPQ 链 FDF/MDX 直读）。通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe；
#   零运行期探针；零视觉判读。
# 用法：python -I evidence/parsers/probe_menu_campload_ev.py [--write] [--check]（仓根执行）

import hashlib
import importlib.util
import os
import struct
import subprocess
import sys
import zlib

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/menu-campload-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（R510/R511 探针 harness 复用形） ============
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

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


def sec_of(va):
    for s in SECS:
        if s[1] <= va < s[1] + max(s[2], s[4]):
            return s
    return None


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


def read_cstr(va, maxn=260):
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




def host_of(site):
    """cc 界分块回扫取宿主入口：自站向前找每段 cc 墙的墙后首字节（墙尾 cc 的下一字节），
    以 walk extent 区间包含核验（内联 0xCC 立即数伪墙＝walk 不含站→继续向前找）。"""
    p = site
    lim = site - 0x4000
    while p > lim:
        p -= 1
        if raw(p, 1) == b"\xcc" and raw(p + 1, 1) != b"\xcc":
            st = p + 1
            seq, end, kind, notes = walk(st)
            if st <= site < end:
                return st, end, kind, len(seq)
    return None

_CC = {}


def cx(target):
    """census 记忆化（同靶多查）。"""
    if target not in _CC:
        _CC[target] = census(target)
    return _CC[target]


# ============ 钉值表（builder 机读注入） ============
PINS = {'DBB0_EXT': ['0x6f76dd56', 'ret_cc10', 126],
 'DBB0_SEQ': [['0x6f76dbb0', '55', 'push', 'ebp'],
              ['0x6f76dbb1', '8bec', 'mov', 'ebp, esp'],
              ['0x6f76dbb3', '6aff', 'push', '-1'],
              ['0x6f76dbb5', '687947936f', 'push', '0x6f934779'],
              ['0x6f76dbba', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'],
              ['0x6f76dbc0', '50', 'push', 'eax'],
              ['0x6f76dbc1', '81ec64070000', 'sub', 'esp, 0x764'],
              ['0x6f76dbc7', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'],
              ['0x6f76dbcc', '33c5', 'xor', 'eax, ebp'],
              ['0x6f76dbce', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'],
              ['0x6f76dbd1', '53', 'push', 'ebx'],
              ['0x6f76dbd2', '56', 'push', 'esi'],
              ['0x6f76dbd3', '57', 'push', 'edi'],
              ['0x6f76dbd4', '50', 'push', 'eax'],
              ['0x6f76dbd5', '8d45f4', 'lea', 'eax, [ebp - 0xc]'],
              ['0x6f76dbd8', '64a300000000', 'mov', 'dword ptr fs:[0], eax'],
              ['0x6f76dbde', '8bfa', 'mov', 'edi, edx'],
              ['0x6f76dbe0', '8bf1', 'mov', 'esi, ecx'],
              ['0x6f76dbe2', '85f6', 'test', 'esi, esi'],
              ['0x6f76dbe4', '0f844e010000', 'je', '0x6f76dd38'],
              ['0x6f76dbea', '803e00', 'cmp', 'byte ptr [esi], 0'],
              ['0x6f76dbed', '0f8445010000', 'je', '0x6f76dd38'],
              ['0x6f76dbf3', 'e8d8100000', 'call', '0x6f76ecd0'],
              ['0x6f76dbf8', '85c0', 'test', 'eax, eax'],
              ['0x6f76dbfa', '0f8438010000', 'je', '0x6f76dd38'],
              ['0x6f76dc00', '8d8d98f8ffff', 'lea', 'ecx, [ebp - 0x768]'],
              ['0x6f76dc06', 'e885d6a4ff', 'call', '0x6f1bb290'],
              ['0x6f76dc0b', '8d9598f8ffff', 'lea', 'edx, [ebp - 0x768]'],
              ['0x6f76dc11', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'],
              ['0x6f76dc18', '8bce', 'mov', 'ecx, esi'],
              ['0x6f76dc1a', 'e841010000', 'call', '0x6f76dd60'],
              ['0x6f76dc1f', '85c0', 'test', 'eax, eax'],
              ['0x6f76dc21', '0f84ed000000', 'je', '0x6f76dd14'],
              ['0x6f76dc27', '80bdacfdffff00', 'cmp', 'byte ptr [ebp - 0x254], 0'],
              ['0x6f76dc2e', '0f84e0000000', 'je', '0x6f76dd14'],
              ['0x6f76dc34', 'f685a0fcffff04', 'test', 'byte ptr [ebp - 0x360], 4'],
              ['0x6f76dc3b', '0f84b1000000', 'je', '0x6f76dcf2'],
              ['0x6f76dc41', 'c78594f8ffff00000000', 'mov', 'dword ptr [ebp - 0x76c], 0'],
              ['0x6f76dc4b', 'e800330000', 'call', '0x6f770f50'],
              ['0x6f76dc50', '8d8d94f8ffff', 'lea', 'ecx, [ebp - 0x76c]'],
              ['0x6f76dc56', '51', 'push', 'ecx'],
              ['0x6f76dc57', '6a04', 'push', '4'],
              ['0x6f76dc59', '6a11', 'push', '0x11'],
              ['0x6f76dc5b', '8d8dacfdffff', 'lea', 'ecx, [ebp - 0x254]'],
              ['0x6f76dc61', '51', 'push', 'ecx'],
              ['0x6f76dc62', 'ff7004', 'push', 'dword ptr [eax + 4]'],
              ['0x6f76dc65', 'e8a0299bff', 'call', '0x6f12060a'],
              ['0x6f76dc6a', '85c0', 'test', 'eax, eax'],
              ['0x6f76dc6c', '0f84a2000000', 'je', '0x6f76dd14'],
              ['0x6f76dc72', '8b3504e0be6f', 'mov', 'esi, dword ptr [0x6fbee004]'],
              ['0x6f76dc78', '85f6', 'test', 'esi, esi'],
              ['0x6f76dc7a', '7420', 'je', '0x6f76dc9c'],
              ['0x6f76dc7c', '8bce', 'mov', 'ecx, esi'],
              ['0x6f76dc7e', 'e8fdccf7ff', 'call', '0x6f6ea980'],
              ['0x6f76dc83', '6a00', 'push', '0'],
              ['0x6f76dc85', '6aff', 'push', '-1'],
              ['0x6f76dc87', '68700b956f', 'push', '0x6f950b70'],
              ['0x6f76dc8c', '56', 'push', 'esi'],
              ['0x6f76dc8d', 'e83c299bff', 'call', '0x6f1205ce'],
              ['0x6f76dc92', 'c70504e0be6f00000000', 'mov', 'dword ptr [0x6fbee004], 0'],
              ['0x6f76dc9c', '6a00', 'push', '0'],
              ['0x6f76dc9e', '6aff', 'push', '-1'],
              ['0x6f76dca0', '689420956f', 'push', '0x6f952094'],
              ['0x6f76dca5', '6a20', 'push', '0x20'],
              ['0x6f76dca7', 'e87c299bff', 'call', '0x6f120628'],
              ['0x6f76dcac', '898590f8ffff', 'mov', 'dword ptr [ebp - 0x770], eax'],
              ['0x6f76dcb2', 'c645fc01', 'mov', 'byte ptr [ebp - 4], 1'],
              ['0x6f76dcb6', '85c0', 'test', 'eax, eax'],
              ['0x6f76dcb8', '7410', 'je', '0x6f76dcca'],
              ['0x6f76dcba', '6a01', 'push', '1'],
              ['0x6f76dcbc', '68340d956f', 'push', '0x6f950d34'],
              ['0x6f76dcc1', '8bc8', 'mov', 'ecx, eax'],
              ['0x6f76dcc3', 'e808b4f7ff', 'call', '0x6f6e90d0'],
              ['0x6f76dcc8', 'eb02', 'jmp', '0x6f76dccc'],
              ['0x6f76dcca', '33c0', 'xor', 'eax, eax'],
              ['0x6f76dccc', '6a01', 'push', '1'],
              ['0x6f76dcce', '8bc8', 'mov', 'ecx, eax'],
              ['0x6f76dcd0', 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'],
              ['0x6f76dcd4', 'a304e0be6f', 'mov', 'dword ptr [0x6fbee004], eax'],
              ['0x6f76dcd9', 'e8c20ff8ff', 'call', '0x6f6eeca0'],
              ['0x6f76dcde', '8bf0', 'mov', 'esi, eax'],
              ['0x6f76dce0', '8b8594f8ffff', 'mov', 'eax, dword ptr [ebp - 0x76c]'],
              ['0x6f76dce6', '85c0', 'test', 'eax, eax'],
              ['0x6f76dce8', '741b', 'je', '0x6f76dd05'],
              ['0x6f76dcea', '50', 'push', 'eax'],
              ['0x6f76dceb', 'e8ea289bff', 'call', '0x6f1205da'],
              ['0x6f76dcf0', 'eb13', 'jmp', '0x6f76dd05'],
              ['0x6f76dcf2', '6a01', 'push', '1'],
              ['0x6f76dcf4', '6a00', 'push', '0'],
              ['0x6f76dcf6', '33d2', 'xor', 'edx, edx'],
              ['0x6f76dcf8', '8d8dacfdffff', 'lea', 'ecx, [ebp - 0x254]'],
              ['0x6f76dcfe', 'e8cd09f9ff', 'call', '0x6f6fe6d0'],
              ['0x6f76dd03', '8bf0', 'mov', 'esi, eax'],
              ['0x6f76dd05', '85ff', 'test', 'edi, edi'],
              ['0x6f76dd07', '7402', 'je', '0x6f76dd0b'],
              ['0x6f76dd09', '8937', 'mov', 'dword ptr [edi], esi'],
              ['0x6f76dd0b', '33db', 'xor', 'ebx, ebx'],
              ['0x6f76dd0d', '85f6', 'test', 'esi, esi'],
              ['0x6f76dd0f', '0f95c3', 'setne', 'bl'],
              ['0x6f76dd12', 'eb02', 'jmp', '0x6f76dd16'],
              ['0x6f76dd14', '33db', 'xor', 'ebx, ebx'],
              ['0x6f76dd16', '8d4de0', 'lea', 'ecx, [ebp - 0x20]'],
              ['0x6f76dd19', 'e852e0a4ff', 'call', '0x6f1bbd70'],
              ['0x6f76dd1e', '8b45d8', 'mov', 'eax, dword ptr [ebp - 0x28]'],
              ['0x6f76dd21', '85c0', 'test', 'eax, eax'],
              ['0x6f76dd23', '740f', 'je', '0x6f76dd34'],
              ['0x6f76dd25', '6a00', 'push', '0'],
              ['0x6f76dd27', '6afe', 'push', '-2'],
              ['0x6f76dd29', '68f427b86f', 'push', '0x6fb827f4'],
              ['0x6f76dd2e', '50', 'push', 'eax'],
              ['0x6f76dd2f', 'e89a289bff', 'call', '0x6f1205ce'],
              ['0x6f76dd34', '8bc3', 'mov', 'eax, ebx'],
              ['0x6f76dd36', 'eb02', 'jmp', '0x6f76dd3a'],
              ['0x6f76dd38', '33c0', 'xor', 'eax, eax'],
              ['0x6f76dd3a', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'],
              ['0x6f76dd3d', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'],
              ['0x6f76dd44', '59', 'pop', 'ecx'],
              ['0x6f76dd45', '5f', 'pop', 'edi'],
              ['0x6f76dd46', '5e', 'pop', 'esi'],
              ['0x6f76dd47', '5b', 'pop', 'ebx'],
              ['0x6f76dd48', '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'],
              ['0x6f76dd4b', '33cd', 'xor', 'ecx, ebp'],
              ['0x6f76dd4d', 'e8d3330000', 'call', '0x6f771125'],
              ['0x6f76dd52', '8be5', 'mov', 'esp, ebp'],
              ['0x6f76dd54', '5d', 'pop', 'ebp'],
              ['0x6f76dd55', 'c3', 'ret', '']],
 'DBB0_CALLEES': [['0x6f76ecd0', '0x6f76ed81', 'ret_cc15', 69, 13, 0],
                  ['0x6f1bb290', '0x6f1bb2ed', 'ret_cc3', 11, 8, 0],
                  ['0x6f76dd60', '0x6f76deb2', 'ret_cc14', 106, 7, 0],
                  ['0x6f770f50', '0x6f770f56', 'ret_cc10', 2, 20, 0],
                  ['0x6f12060a', '0x6f120766', 'ret_cc10', 60, 8, 0],
                  ['0x6f6ea980', '0x6f6ea9e7', 'ret_cc9', 36, 5, 0],
                  ['0x6f1205ce', '0x6f120766', 'ret_cc10', 70, 9058, 0],
                  ['0x6f120628', '0x6f120766', 'ret_cc10', 55, 2615, 0],
                  ['0x6f6e90d0', '0x6f6e92a2', 'ret_cc14', 134, 2, 0],
                  ['0x6f6eeca0', '0x6f6eecba', 'ret_cc6', 11, 2, 0],
                  ['0x6f1205da', '0x6f120766', 'ret_cc10', 68, 26, 0],
                  ['0x6f6fe6d0', '0x6f6fe849', 'ret_cc7', 103, 34, 0],
                  ['0x6f1bbd70', '0x6f1bbdc3', 'ret_cc13', 34, 18, 0],
                  ['0x6f771125', '0x6f771134', 'jmp_tail_seamless', 4, 17320, 0]],
 'DBB0_CENSUS': [['0x6f2dbacf', 'E8']],
 'CTX_GETTER': ['b850e1be6fc3', ['0x6f770f56', 'ret_cc10', 2], 20],
 'CTOR_TAIL': [['0x6f1bb2ed', 'ret_cc3', 11],
               [['0x6f1bb290', 'c7813007000000000000', 'mov', 'dword ptr [ecx + 0x730], 0'],
                ['0x6f1bb29a', '8bc1', 'mov', 'eax, ecx'],
                ['0x6f1bb29c', 'c7813807000000000000', 'mov', 'dword ptr [ecx + 0x738], 0'],
                ['0x6f1bb2a6', 'c7813c07000000000000', 'mov', 'dword ptr [ecx + 0x73c], 0'],
                ['0x6f1bb2b0', 'c7814007000000000000', 'mov', 'dword ptr [ecx + 0x740], 0'],
                ['0x6f1bb2ba', 'c7814407000000000000', 'mov', 'dword ptr [ecx + 0x744], 0'],
                ['0x6f1bb2c4', 'c7814807000000000000', 'mov', 'dword ptr [ecx + 0x748], 0'],
                ['0x6f1bb2ce', 'c7814c07000000000000', 'mov', 'dword ptr [ecx + 0x74c], 0'],
                ['0x6f1bb2d8', 'c7815007000000000000', 'mov', 'dword ptr [ecx + 0x750], 0'],
                ['0x6f1bb2e2', 'c7815407000000000000', 'mov', 'dword ptr [ecx + 0x754], 0'],
                ['0x6f1bb2ec', 'c3', 'ret', '']]],
 'MAPINFO_DTOR': [['0x6f1bbdc3', 'ret_cc13', 34],
                  [['0x6f1bbd70', '53', 'push', 'ebx'],
                   ['0x6f1bbd71', '8bd9', 'mov', 'ebx, ecx'],
                   ['0x6f1bbd73', '56', 'push', 'esi'],
                   ['0x6f1bbd74', '33f6', 'xor', 'esi, esi'],
                   ['0x6f1bbd76', '397304', 'cmp', 'dword ptr [ebx + 4], esi'],
                   ['0x6f1bbd79', '762f', 'jbe', '0x6f1bbdaa'],
                   ['0x6f1bbd7b', '57', 'push', 'edi'],
                   ['0x6f1bbd7c', '33ff', 'xor', 'edi, edi'],
                   ['0x6f1bbd7e', '8bff', 'mov', 'edi, edi'],
                   ['0x6f1bbd80', '8b4308', 'mov', 'eax, dword ptr [ebx + 8]'],
                   ['0x6f1bbd83', '8b843818020000', 'mov', 'eax, dword ptr [eax + edi + 0x218]'],
                   ['0x6f1bbd8a', '85c0', 'test', 'eax, eax'],
                   ['0x6f1bbd8c', '740f', 'je', '0x6f1bbd9d'],
                   ['0x6f1bbd8e', '6a00', 'push', '0'],
                   ['0x6f1bbd90', '6afe', 'push', '-2'],
                   ['0x6f1bbd92', '68d827b86f', 'push', '0x6fb827d8'],
                   ['0x6f1bbd97', '50', 'push', 'eax'],
                   ['0x6f1bbd98', 'e83148f6ff', 'call', '0x6f1205ce'],
                   ['0x6f1bbd9d', '46', 'inc', 'esi'],
                   ['0x6f1bbd9e', '81c720020000', 'add', 'edi, 0x220'],
                   ['0x6f1bbda4', '3b7304', 'cmp', 'esi, dword ptr [ebx + 4]'],
                   ['0x6f1bbda7', '72d7', 'jb', '0x6f1bbd80'],
                   ['0x6f1bbda9', '5f', 'pop', 'edi'],
                   ['0x6f1bbdaa', '8b4308', 'mov', 'eax, dword ptr [ebx + 8]'],
                   ['0x6f1bbdad', '5e', 'pop', 'esi'],
                   ['0x6f1bbdae', '5b', 'pop', 'ebx'],
                   ['0x6f1bbdaf', '85c0', 'test', 'eax, eax'],
                   ['0x6f1bbdb1', '740f', 'je', '0x6f1bbdc2'],
                   ['0x6f1bbdb3', '6a00', 'push', '0'],
                   ['0x6f1bbdb5', '6afe', 'push', '-2'],
                   ['0x6f1bbdb7', '681828b86f', 'push', '0x6fb82818'],
                   ['0x6f1bbdbc', '50', 'push', 'eax'],
                   ['0x6f1bbdbd', 'e80c48f6ff', 'call', '0x6f1205ce'],
                   ['0x6f1bbdc2', 'c3', 'ret', '']]],
 'ADDREF_WRAP': [['0x6f6eecba', 'ret_cc6', 11],
                 [['0x6f6eeca0', '55', 'push', 'ebp'],
                  ['0x6f6eeca1', '8bec', 'mov', 'ebp, esp'],
                  ['0x6f6eeca3', '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'],
                  ['0x6f6eeca7', '740b', 'je', '0x6f6eecb4'],
                  ['0x6f6eeca9', '8b09', 'mov', 'ecx, dword ptr [ecx]'],
                  ['0x6f6eecab', 'e8500596ff', 'call', '0x6f04f200'],
                  ['0x6f6eecb0', '5d', 'pop', 'ebp'],
                  ['0x6f6eecb1', 'c20400', 'ret', '4'],
                  ['0x6f6eecb4', '8b01', 'mov', 'eax, dword ptr [ecx]'],
                  ['0x6f6eecb6', '5d', 'pop', 'ebp'],
                  ['0x6f6eecb7', 'c20400', 'ret', '4']]],
 'PREVIEW_DTOR': [['0x6f6ea9e7', 'ret_cc9', 36],
                  [['0x6f6ea980', '55', 'push', 'ebp'],
                   ['0x6f6ea981', '8bec', 'mov', 'ebp, esp'],
                   ['0x6f6ea983', '6aff', 'push', '-1'],
                   ['0x6f6ea985', '68cb13936f', 'push', '0x6f9313cb'],
                   ['0x6f6ea98a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'],
                   ['0x6f6ea990', '50', 'push', 'eax'],
                   ['0x6f6ea991', '51', 'push', 'ecx'],
                   ['0x6f6ea992', '56', 'push', 'esi'],
                   ['0x6f6ea993', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'],
                   ['0x6f6ea998', '33c5', 'xor', 'eax, ebp'],
                   ['0x6f6ea99a', '50', 'push', 'eax'],
                   ['0x6f6ea99b', '8d45f4', 'lea', 'eax, [ebp - 0xc]'],
                   ['0x6f6ea99e', '64a300000000', 'mov', 'dword ptr fs:[0], eax'],
                   ['0x6f6ea9a4', '8bf1', 'mov', 'esi, ecx'],
                   ['0x6f6ea9a6', '8975f0', 'mov', 'dword ptr [ebp - 0x10], esi'],
                   ['0x6f6ea9a9', '8b0e', 'mov', 'ecx, dword ptr [esi]'],
                   ['0x6f6ea9ab', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'],
                   ['0x6f6ea9b2', '85c9', 'test', 'ecx, ecx'],
                   ['0x6f6ea9b4', '740b', 'je', '0x6f6ea9c1'],
                   ['0x6f6ea9b6', 'e8e54796ff', 'call', '0x6f04f1a0'],
                   ['0x6f6ea9bb', 'c70600000000', 'mov', 'dword ptr [esi], 0'],
                   ['0x6f6ea9c1', '8b4618', 'mov', 'eax, dword ptr [esi + 0x18]'],
                   ['0x6f6ea9c4', '85c0', 'test', 'eax, eax'],
                   ['0x6f6ea9c6', '740f', 'je', '0x6f6ea9d7'],
                   ['0x6f6ea9c8', '6a00', 'push', '0'],
                   ['0x6f6ea9ca', '6afe', 'push', '-2'],
                   ['0x6f6ea9cc', '68ecdfb76f', 'push', '0x6fb7dfec'],
                   ['0x6f6ea9d1', '50', 'push', 'eax'],
                   ['0x6f6ea9d2', 'e8f75ba3ff', 'call', '0x6f1205ce'],
                   ['0x6f6ea9d7', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'],
                   ['0x6f6ea9da', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'],
                   ['0x6f6ea9e1', '59', 'pop', 'ecx'],
                   ['0x6f6ea9e2', '5e', 'pop', 'esi'],
                   ['0x6f6ea9e3', '8be5', 'mov', 'esp, ebp'],
                   ['0x6f6ea9e5', '5d', 'pop', 'ebp'],
                   ['0x6f6ea9e6', 'c3', 'ret', '']]],
 'OPEN_BODY': [['0x6f76ed81', 'ret_cc15', 69],
               [['0x6f76ecd0', '55', 'push', 'ebp'],
                ['0x6f76ecd1', '8bec', 'mov', 'ebp, esp'],
                ['0x6f76ecd3', '81ec08010000', 'sub', 'esp, 0x108'],
                ['0x6f76ecd9', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'],
                ['0x6f76ecde', '33c5', 'xor', 'eax, ebp'],
                ['0x6f76ece0', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'],
                ['0x6f76ece3', '56', 'push', 'esi'],
                ['0x6f76ece4', '57', 'push', 'edi'],
                ['0x6f76ece5', '8bf1', 'mov', 'esi, ecx'],
                ['0x6f76ece7', 'e864220000', 'call', '0x6f770f50'],
                ['0x6f76ecec', '8bf8', 'mov', 'edi, eax'],
                ['0x6f76ecee', '85f6', 'test', 'esi, esi'],
                ['0x6f76ecf0', '742f', 'je', '0x6f76ed21'],
                ['0x6f76ecf2', '8b4f04', 'mov', 'ecx, dword ptr [edi + 4]'],
                ['0x6f76ecf5', '85c9', 'test', 'ecx, ecx'],
                ['0x6f76ecf7', '7428', 'je', '0x6f76ed21'],
                ['0x6f76ecf9', '6804010000', 'push', '0x104'],
                ['0x6f76ecfe', '8d85f8feffff', 'lea', 'eax, [ebp - 0x108]'],
                ['0x6f76ed04', '50', 'push', 'eax'],
                ['0x6f76ed05', '51', 'push', 'ecx'],
                ['0x6f76ed06', 'e885a40a00', 'call', '0x6f819190'],
                ['0x6f76ed0b', '68ffffff7f', 'push', '0x7fffffff'],
                ['0x6f76ed10', '56', 'push', 'esi'],
                ['0x6f76ed11', '8d85f8feffff', 'lea', 'eax, [ebp - 0x108]'],
                ['0x6f76ed17', '50', 'push', 'eax'],
                ['0x6f76ed18', 'e865199bff', 'call', '0x6f120682'],
                ['0x6f76ed1d', '85c0', 'test', 'eax, eax'],
                ['0x6f76ed1f', '744b', 'je', '0x6f76ed6c'],
                ['0x6f76ed21', '8b4704', 'mov', 'eax, dword ptr [edi + 4]'],
                ['0x6f76ed24', '83c704', 'add', 'edi, 4'],
                ['0x6f76ed27', '85c0', 'test', 'eax, eax'],
                ['0x6f76ed29', '740c', 'je', '0x6f76ed37'],
                ['0x6f76ed2b', '50', 'push', 'eax'],
                ['0x6f76ed2c', 'e8a9189bff', 'call', '0x6f1205da'],
                ['0x6f76ed31', 'c70700000000', 'mov', 'dword ptr [edi], 0'],
                ['0x6f76ed37', '85f6', 'test', 'esi, esi'],
                ['0x6f76ed39', '7431', 'je', '0x6f76ed6c'],
                ['0x6f76ed3b', '803e00', 'cmp', 'byte ptr [esi], 0'],
                ['0x6f76ed3e', '742c', 'je', '0x6f76ed6c'],
                ['0x6f76ed40', '57', 'push', 'edi'],
                ['0x6f76ed41', '6a04', 'push', '4'],
                ['0x6f76ed43', '6a0e', 'push', '0xe'],
                ['0x6f76ed45', '56', 'push', 'esi'],
                ['0x6f76ed46', '6a00', 'push', '0'],
                ['0x6f76ed48', 'e8bd189bff', 'call', '0x6f12060a'],
                ['0x6f76ed4d', '85c0', 'test', 'eax, eax'],
                ['0x6f76ed4f', '7520', 'jne', '0x6f76ed71'],
                ['0x6f76ed51', '57', 'push', 'edi'],
                ['0x6f76ed52', '6a04', 'push', '4'],
                ['0x6f76ed54', '6a0e', 'push', '0xe'],
                ['0x6f76ed56', '56', 'push', 'esi'],
                ['0x6f76ed57', 'e89c189bff', 'call', '0x6f1205f8'],
                ['0x6f76ed5c', '5f', 'pop', 'edi'],
                ['0x6f76ed5d', '5e', 'pop', 'esi'],
                ['0x6f76ed5e', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'],
                ['0x6f76ed61', '33cd', 'xor', 'ecx, ebp'],
                ['0x6f76ed63', 'e8bd230000', 'call', '0x6f771125'],
                ['0x6f76ed68', '8be5', 'mov', 'esp, ebp'],
                ['0x6f76ed6a', '5d', 'pop', 'ebp'],
                ['0x6f76ed6b', 'c3', 'ret', ''],
                ['0x6f76ed6c', 'b801000000', 'mov', 'eax, 1'],
                ['0x6f76ed71', '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'],
                ['0x6f76ed74', '5f', 'pop', 'edi'],
                ['0x6f76ed75', '33cd', 'xor', 'ecx, ebp'],
                ['0x6f76ed77', '5e', 'pop', 'esi'],
                ['0x6f76ed78', 'e8a8230000', 'call', '0x6f771125'],
                ['0x6f76ed7d', '8be5', 'mov', 'esp, ebp'],
                ['0x6f76ed7f', '5d', 'pop', 'ebp'],
                ['0x6f76ed80', 'c3', 'ret', '']]],
 'PARSE_BODY': [['0x6f76deb2', 'ret_cc14', 106],
                [['0x6f76dd60', '55', 'push', 'ebp'],
                 ['0x6f76dd61', '8bec', 'mov', 'ebp, esp'],
                 ['0x6f76dd63', '6aff', 'push', '-1'],
                 ['0x6f76dd65', '68d247936f', 'push', '0x6f9347d2'],
                 ['0x6f76dd6a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'],
                 ['0x6f76dd70', '50', 'push', 'eax'],
                 ['0x6f76dd71', '81ec64070000', 'sub', 'esp, 0x764'],
                 ['0x6f76dd77', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'],
                 ['0x6f76dd7c', '33c5', 'xor', 'eax, ebp'],
                 ['0x6f76dd7e', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'],
                 ['0x6f76dd81', '53', 'push', 'ebx'],
                 ['0x6f76dd82', '56', 'push', 'esi'],
                 ['0x6f76dd83', '57', 'push', 'edi'],
                 ['0x6f76dd84', '50', 'push', 'eax'],
                 ['0x6f76dd85', '8d45f4', 'lea', 'eax, [ebp - 0xc]'],
                 ['0x6f76dd88', '64a300000000', 'mov', 'dword ptr fs:[0], eax'],
                 ['0x6f76dd8e', '8bfa', 'mov', 'edi, edx'],
                 ['0x6f76dd90', '8bd9', 'mov', 'ebx, ecx'],
                 ['0x6f76dd92', '53', 'push', 'ebx'],
                 ['0x6f76dd93', 'b908e0be6f', 'mov', 'ecx, 0x6fbee008'],
                 ['0x6f76dd98', 'e873c7ffff', 'call', '0x6f76a510'],
                 ['0x6f76dd9d', '8bf0', 'mov', 'esi, eax'],
                 ['0x6f76dd9f', '85f6', 'test', 'esi, esi'],
                 ['0x6f76dda1', '0f85db000000', 'jne', '0x6f76de82'],
                 ['0x6f76dda7', '8bcb', 'mov', 'ecx, ebx'],
                 ['0x6f76dda9', 'e8220f0000', 'call', '0x6f76ecd0'],
                 ['0x6f76ddae', '85c0', 'test', 'eax, eax'],
                 ['0x6f76ddb0', '0f84e0000000', 'je', '0x6f76de96'],
                 ['0x6f76ddb6', '8d8d98f8ffff', 'lea', 'ecx, [ebp - 0x768]'],
                 ['0x6f76ddbc', 'e8cfd4a4ff', 'call', '0x6f1bb290'],
                 ['0x6f76ddc1', '6a01', 'push', '1'],
                 ['0x6f76ddc3', '6a02', 'push', '2'],
                 ['0x6f76ddc5', '8d9598f8ffff', 'lea', 'edx, [ebp - 0x768]'],
                 ['0x6f76ddcb', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'],
                 ['0x6f76ddd2', 'b9240d956f', 'mov', 'ecx, 0x6f950d24'],
                 ['0x6f76ddd7', 'e834e8f7ff', 'call', '0x6f6ec610'],
                 ['0x6f76dddc', '6a00', 'push', '0'],
                 ['0x6f76ddde', '6a3d', 'push', '0x3d'],
                 ['0x6f76dde0', '68e8a5a56f', 'push', '0x6fa5a5e8'],
                 ['0x6f76dde5', '6a10', 'push', '0x10'],
                 ['0x6f76dde7', 'e83c289bff', 'call', '0x6f120628'],
                 ['0x6f76ddec', '898590f8ffff', 'mov', 'dword ptr [ebp - 0x770], eax'],
                 ['0x6f76ddf2', '898594f8ffff', 'mov', 'dword ptr [ebp - 0x76c], eax'],
                 ['0x6f76ddf8', 'c645fc01', 'mov', 'byte ptr [ebp - 4], 1'],
                 ['0x6f76ddfc', '85c0', 'test', 'eax, eax'],
                 ['0x6f76ddfe', '740b', 'je', '0x6f76de0b'],
                 ['0x6f76de00', '8bc8', 'mov', 'ecx, eax'],
                 ['0x6f76de02', 'e8d924f5ff', 'call', '0x6f6c02e0'],
                 ['0x6f76de07', '8bf0', 'mov', 'esi, eax'],
                 ['0x6f76de09', 'eb02', 'jmp', '0x6f76de0d'],
                 ['0x6f76de0b', '33f6', 'xor', 'esi, esi'],
                 ['0x6f76de0d', '68240d956f', 'push', '0x6f950d24'],
                 ['0x6f76de12', '8bce', 'mov', 'ecx, esi'],
                 ['0x6f76de14', 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'],
                 ['0x6f76de18', 'e853a0f6ff', 'call', '0x6f6d7e70'],
                 ['0x6f76de1d', '8bd6', 'mov', 'edx, esi'],
                 ['0x6f76de1f', '8d8d98f8ffff', 'lea', 'ecx, [ebp - 0x768]'],
                 ['0x6f76de25', 'e8e6e5f7ff', 'call', '0x6f6ec410'],
                 ['0x6f76de2a', '85f6', 'test', 'esi, esi'],
                 ['0x6f76de2c', '7416', 'je', '0x6f76de44'],
                 ['0x6f76de2e', '8bce', 'mov', 'ecx, esi'],
                 ['0x6f76de30', 'e8bb53f5ff', 'call', '0x6f6c31f0'],
                 ['0x6f76de35', '6a00', 'push', '0'],
                 ['0x6f76de37', '6aff', 'push', '-1'],
                 ['0x6f76de39', '68700b956f', 'push', '0x6f950b70'],
                 ['0x6f76de3e', '56', 'push', 'esi'],
                 ['0x6f76de3f', 'e88a279bff', 'call', '0x6f1205ce'],
                 ['0x6f76de44', '6a00', 'push', '0'],
                 ['0x6f76de46', '6a00', 'push', '0'],
                 ['0x6f76de48', '53', 'push', 'ebx'],
                 ['0x6f76de49', 'b908e0be6f', 'mov', 'ecx, 0x6fbee008'],
                 ['0x6f76de4e', 'e8bdbaffff', 'call', '0x6f769910'],
                 ['0x6f76de53', '8bf0', 'mov', 'esi, eax'],
                 ['0x6f76de55', '8d8598f8ffff', 'lea', 'eax, [ebp - 0x768]'],
                 ['0x6f76de5b', '50', 'push', 'eax'],
                 ['0x6f76de5c', '8d4e18', 'lea', 'ecx, [esi + 0x18]'],
                 ['0x6f76de5f', 'e8bc37ffff', 'call', '0x6f761620'],
                 ['0x6f76de64', '8d4de0', 'lea', 'ecx, [ebp - 0x20]'],
                 ['0x6f76de67', 'e804dfa4ff', 'call', '0x6f1bbd70'],
                 ['0x6f76de6c', '8b45d8', 'mov', 'eax, dword ptr [ebp - 0x28]'],
                 ['0x6f76de6f', '85c0', 'test', 'eax, eax'],
                 ['0x6f76de71', '740f', 'je', '0x6f76de82'],
                 ['0x6f76de73', '6a00', 'push', '0'],
                 ['0x6f76de75', '6afe', 'push', '-2'],
                 ['0x6f76de77', '68f427b86f', 'push', '0x6fb827f4'],
                 ['0x6f76de7c', '50', 'push', 'eax'],
                 ['0x6f76de7d', 'e84c279bff', 'call', '0x6f1205ce'],
                 ['0x6f76de82', '85ff', 'test', 'edi, edi'],
                 ['0x6f76de84', '740b', 'je', '0x6f76de91'],
                 ['0x6f76de86', '8d4618', 'lea', 'eax, [esi + 0x18]'],
                 ['0x6f76de89', '8bcf', 'mov', 'ecx, edi'],
                 ['0x6f76de8b', '50', 'push', 'eax'],
                 ['0x6f76de8c', 'e88f37ffff', 'call', '0x6f761620'],
                 ['0x6f76de91', 'b801000000', 'mov', 'eax, 1'],
                 ['0x6f76de96', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'],
                 ['0x6f76de99', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'],
                 ['0x6f76dea0', '59', 'pop', 'ecx'],
                 ['0x6f76dea1', '5f', 'pop', 'edi'],
                 ['0x6f76dea2', '5e', 'pop', 'esi'],
                 ['0x6f76dea3', '5b', 'pop', 'ebx'],
                 ['0x6f76dea4', '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'],
                 ['0x6f76dea7', '33cd', 'xor', 'ecx, ebp'],
                 ['0x6f76dea9', 'e877320000', 'call', '0x6f771125'],
                 ['0x6f76deae', '8be5', 'mov', 'esp, ebp'],
                 ['0x6f76deb0', '5d', 'pop', 'ebp'],
                 ['0x6f76deb1', 'c3', 'ret', '']]],
 'DERIVE_EXT': ['0x6f6e92a2', 'ret_cc14', 134],
 'DIRECTLOAD_EXT': [['0x6f6fe849', 'ret_cc7', 103], 34],
 'ADDREF_PRIM': [['0x6f04f200', '85c9', 'test', 'ecx, ecx'],
                 ['0x6f04f202', '7503', 'jne', '0x6f04f207'],
                 ['0x6f04f204', '33c0', 'xor', 'eax, eax'],
                 ['0x6f04f206', 'c3', 'ret', ''],
                 ['0x6f04f207', 'e8d4ffffff', 'call', '0x6f04f1e0'],
                 ['0x6f04f20c', 'ff4004', 'inc', 'dword ptr [eax + 4]'],
                 ['0x6f04f20f', 'c3', 'ret', ''],
                 ['0x6f04f210', 'c3', 'ret', '']],
 'RELEASE_PRIM': [['0x6f04f1a0', 'e83b000000', 'call', '0x6f04f1e0'],
                  ['0x6f04f1a5', 'ff4804', 'dec', 'dword ptr [eax + 4]'],
                  ['0x6f04f1a8', '7507', 'jne', '0x6f04f1b1'],
                  ['0x6f04f1aa', '8b10', 'mov', 'edx, dword ptr [eax]'],
                  ['0x6f04f1ac', '8bc8', 'mov', 'ecx, eax'],
                  ['0x6f04f1ae', 'ff6204', 'jmp', 'dword ptr [edx + 4]'],
                  ['0x6f04f1b1', 'c3', 'ret', '']],
 'THUNKS': [['0x6f12060a', 'ff259ce5946f', ['Storm.dll', 'Ordinal_293']],
            ['0x6f1205f8', 'ff25ace5946f', ['Storm.dll', 'Ordinal_266']],
            ['0x6f1205da', 'ff25c0e5946f', ['Storm.dll', 'Ordinal_252']],
            ['0x6f1205ce', 'ff25c8e5946f', ['Storm.dll', 'Ordinal_403']],
            ['0x6f120628', 'ff2578e6946f', ['Storm.dll', 'Ordinal_401']],
            ['0x6f120682', 'ff25b4e6946f', ['Storm.dll', 'Ordinal_509']],
            ['0x6f819190', 'ff2524e7946f', ['Storm.dll', 'Ordinal_275']],
            ['0x6f819118', 'ff2520e7946f', ['Storm.dll', 'Ordinal_288']]],
 'CALLER_EXT': ['0x6f2dbb81', 'ret_cc15', 389],
 'CALLER_WIN': [['0x6f2dbab9', '8b8d6cf5ffff', 'mov', 'ecx, dword ptr [ebp - 0xa94]'],
                ['0x6f2dbabf', '8d9570f5ffff', 'lea', 'edx, [ebp - 0xa90]'],
                ['0x6f2dbac5', 'c78570f5ffff00000000', 'mov', 'dword ptr [ebp - 0xa90], 0'],
                ['0x6f2dbacf', 'e8dc204900', 'call', '0x6f76dbb0'],
                ['0x6f2dbad4', '33c9', 'xor', 'ecx, ecx'],
                ['0x6f2dbad6', '85c0', 'test', 'eax, eax'],
                ['0x6f2dbad8', '0f458d70f5ffff', 'cmovne', 'ecx, dword ptr [ebp - 0xa90]'],
                ['0x6f2dbadf', '51', 'push', 'ecx'],
                ['0x6f2dbae0', '8b8f48030000', 'mov', 'ecx, dword ptr [edi + 0x348]'],
                ['0x6f2dbae6', 'e8750cfcff', 'call', '0x6f29c760'],
                ['0x6f2dbaeb', '8b8d70f5ffff', 'mov', 'ecx, dword ptr [ebp - 0xa90]'],
                ['0x6f2dbaf1', '85c9', 'test', 'ecx, ecx'],
                ['0x6f2dbaf3', '7405', 'je', '0x6f2dbafa'],
                ['0x6f2dbaf5', 'e8a636d7ff', 'call', '0x6f04f1a0']],
 'CALLER_CENSUS': [['0x6f2d1abc', 'E8']],
 'CALLER_HOST': ['0x6f2db540', '0x6f2dbb81'],
 'SETTER_EXT': [['0x6f29c7de', 'ret_cc2', 50], 2],
 'SETTER_WIN': [['0x6f29c76f', '85ff', 'test', 'edi, edi'],
                ['0x6f29c771', '7516', 'jne', '0x6f29c789'],
                ['0x6f29c773', '6a01', 'push', '1'],
                ['0x6f29c775', '57', 'push', 'edi'],
                ['0x6f29c776', '33d2', 'xor', 'edx, edx'],
                ['0x6f29c778', 'b9145d976f', 'mov', 'ecx, 0x6f975d14'],
                ['0x6f29c77d', 'e84e1f4600', 'call', '0x6f6fe6d0'],
                ['0x6f29c782', '8bf8', 'mov', 'edi, eax'],
                ['0x6f29c784', 'bb01000000', 'mov', 'ebx, 1'],
                ['0x6f29c789', '6a00', 'push', '0']],
 'STRS1': {'minimap_unknown': ['0x6f975d14', 'UI\\Widgets\\Glues\\Minimap-Unknown.blp'],
           'war3map': ['0x6f950d34', 'war3map'],
           'war3campaign': ['0x6f950d24', 'war3campaign'],
           'tag_new': ['0x6f952094', 'new'],
           'tag_delete': ['0x6f950b70', 'delete'],
           'tag_screenbtn': ['0x6fb827f4', '.?AUCampaignScreenButton@@'],
           'tag_nextmap': ['0x6fb827d8', '.?AUNextMapInfo@@'],
           'tag_campaignmap': ['0x6fb82818', '.?AUCampaignMapInfo@@'],
           'tag_cimvector': ['0x6fb7dfec', '.?AVCImVector@NTempest@@']},
 'VT': {'base': '0x6f982ca0',
        'slots': [[3, '0x6f2d1770'], [21, '0x6f2d7660'], [30, '0x6f2d7c00'], [55, '0x6f2bc760']],
        'col': '0x6fa81240',
        'td': '.?AVCCampaignMenu@@'},
 'SLOT55_EXT': ['0x6f2bca53', 'ret_cc13', 195],
 'SLOT55_BIND': [['0x6f2bc7b6', '33d2', 'xor', 'edx, edx'],
                 ['0x6f2bc7b8', 'b9102e986f', 'mov', 'ecx, 0x6f982e10'],
                 ['0x6f2bc7bd', 'e87e27deff', 'call', '0x6f09ef40'],
                 ['0x6f2bc7c2', '8bf0', 'mov', 'esi, eax'],
                 ['0x6f2bc7c4', '85f6', 'test', 'esi, esi'],
                 ['0x6f2bc7c6', '7403', 'je', '0x6f2bc7cb'],
                 ['0x6f2bc7c8', 'ff4604', 'inc', 'dword ptr [esi + 4]'],
                 ['0x6f2bc7cb', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                 ['0x6f2bc7d1', '85c9', 'test', 'ecx, ecx'],
                 ['0x6f2bc7d3', '7409', 'je', '0x6f2bc7de'],
                 ['0x6f2bc7d5', 'ff4904', 'dec', 'dword ptr [ecx + 4]'],
                 ['0x6f2bc7d8', '7504', 'jne', '0x6f2bc7de'],
                 ['0x6f2bc7da', '8b01', 'mov', 'eax, dword ptr [ecx]'],
                 ['0x6f2bc7dc', 'ff10', 'call', 'dword ptr [eax]'],
                 ['0x6f2bc7de', '33d2', 'xor', 'edx, edx'],
                 ['0x6f2bc7e0', '89b7d4030000', 'mov', 'dword ptr [edi + 0x3d4], esi']],
 'SLOT55_TWIN': [['0x6f2bc9b4', 'b99c2e986f', 'mov', 'ecx, 0x6f982e9c'],
                 ['0x6f2bc9b9', 'e88225deff', 'call', '0x6f09ef40'],
                 ['0x6f2bc9be', '8bf0', 'mov', 'esi, eax'],
                 ['0x6f2bc9c0', '85f6', 'test', 'esi, esi'],
                 ['0x6f2bc9c2', '7403', 'je', '0x6f2bc9c7'],
                 ['0x6f2bc9c4', 'ff4604', 'inc', 'dword ptr [esi + 4]'],
                 ['0x6f2bc9c7', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]'],
                 ['0x6f2bc9cd', '85c9', 'test', 'ecx, ecx'],
                 ['0x6f2bc9cf', '7409', 'je', '0x6f2bc9da'],
                 ['0x6f2bc9d1', 'ff4904', 'dec', 'dword ptr [ecx + 4]'],
                 ['0x6f2bc9d4', '7504', 'jne', '0x6f2bc9da'],
                 ['0x6f2bc9d6', '8b01', 'mov', 'eax, dword ptr [ecx]'],
                 ['0x6f2bc9d8', 'ff10', 'call', 'dword ptr [eax]'],
                 ['0x6f2bc9da', '33d2', 'xor', 'edx, edx'],
                 ['0x6f2bc9dc', '89b700040000', 'mov', 'dword ptr [edi + 0x400], esi']],
 'SLOT55_LAST': ['0x6f2bca50', 'c20800', 'ret', '8'],
 'SLOT55_DWORD': [['0x6f982d7c', '.rdata']],
 'GETTER': [['0x6f0a3315', 'ret_cc11', 7],
            [['0x6f0a3300', '83b97401000000', 'cmp', 'dword ptr [ecx + 0x174], 0'],
             ['0x6f0a3307', '7409', 'je', '0x6f0a3312'],
             ['0x6f0a3309', '8b8178010000', 'mov', 'eax, dword ptr [ecx + 0x178]'],
             ['0x6f0a330f', '8b00', 'mov', 'eax, dword ptr [eax]'],
             ['0x6f0a3311', 'c3', 'ret', ''],
             ['0x6f0a3312', '33c0', 'xor', 'eax, eax'],
             ['0x6f0a3314', 'c3', 'ret', '']],
            81],
 'FOLLOW_EXT': ['0x6f2e2713', 'ret_cc13', 46],
 'FOLLOW_SEQ': [['0x6f2e2690', '55', 'push', 'ebp'],
                ['0x6f2e2691', '8bec', 'mov', 'ebp, esp'],
                ['0x6f2e2693', '51', 'push', 'ecx'],
                ['0x6f2e2694', 'a11890b66f', 'mov', 'eax, dword ptr [0x6fb69018]'],
                ['0x6f2e2699', '56', 'push', 'esi'],
                ['0x6f2e269a', '8bf1', 'mov', 'esi, ecx'],
                ['0x6f2e269c', '83f8fd', 'cmp', 'eax, -3'],
                ['0x6f2e269f', '750a', 'jne', '0x6f2e26ab'],
                ['0x6f2e26a1', 'e8fa950000', 'call', '0x6f2ebca0'],
                ['0x6f2e26a6', '5e', 'pop', 'esi'],
                ['0x6f2e26a7', '8be5', 'mov', 'esp, ebp'],
                ['0x6f2e26a9', '5d', 'pop', 'ebp'],
                ['0x6f2e26aa', 'c3', 'ret', ''],
                ['0x6f2e26ab', '83f8ff', 'cmp', 'eax, -1'],
                ['0x6f2e26ae', '7459', 'je', '0x6f2e2709'],
                ['0x6f2e26b0', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                ['0x6f2e26b6', 'c745fc02000000', 'mov', 'dword ptr [ebp - 4], 2'],
                ['0x6f2e26bd', 'e83e0cdcff', 'call', '0x6f0a3300'],
                ['0x6f2e26c2', '6a00', 'push', '0'],
                ['0x6f2e26c4', '6a01', 'push', '1'],
                ['0x6f2e26c6', '8d55fc', 'lea', 'edx, [ebp - 4]'],
                ['0x6f2e26c9', '8bc8', 'mov', 'ecx, eax'],
                ['0x6f2e26cb', 'e8c03eeaff', 'call', '0x6f186590'],
                ['0x6f2e26d0', 'a11890b66f', 'mov', 'eax, dword ptr [0x6fb69018]'],
                ['0x6f2e26d5', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2e26d7', '6a00', 'push', '0'],
                ['0x6f2e26d9', '8986d8030000', 'mov', 'dword ptr [esi + 0x3d8], eax'],
                ['0x6f2e26df', 'ddd8', 'fstp', 'st(0)'],
                ['0x6f2e26e1', 'ff351890b66f', 'push', 'dword ptr [0x6fb69018]'],
                ['0x6f2e26e7', 'e8b4350000', 'call', '0x6f2e5ca0'],
                ['0x6f2e26ec', '6a00', 'push', '0'],
                ['0x6f2e26ee', '56', 'push', 'esi'],
                ['0x6f2e26ef', '6a13', 'push', '0x13'],
                ['0x6f2e26f1', '51', 'push', 'ecx'],
                ['0x6f2e26f2', '8d8e88020000', 'lea', 'ecx, [esi + 0x288]'],
                ['0x6f2e26f8', 'c704246f12833a', 'mov', 'dword ptr [esp], 0x3a83126f'],
                ['0x6f2e26ff', 'e87cdd4d00', 'call', '0x6f7c0480'],
                ['0x6f2e2704', '5e', 'pop', 'esi'],
                ['0x6f2e2705', '8be5', 'mov', 'esp, ebp'],
                ['0x6f2e2707', '5d', 'pop', 'ebp'],
                ['0x6f2e2708', 'c3', 'ret', ''],
                ['0x6f2e2709', 'e872940000', 'call', '0x6f2ebb80'],
                ['0x6f2e270e', '5e', 'pop', 'esi'],
                ['0x6f2e270f', '8be5', 'mov', 'esp, ebp'],
                ['0x6f2e2711', '5d', 'pop', 'ebp'],
                ['0x6f2e2712', 'c3', 'ret', '']],
 'FOLLOW_CENSUS': [['0x6f2afb39', 'E8'], ['0x6f2e3805', 'E8']],
 'FOLLOW_CALLER_HOSTS': [['0x6f2afb39', ['0x6f2afa40', '0x6f2afb53']], ['0x6f2e3805', ['0x6f2e37c0', '0x6f2e380f']]],
 'ENTRY_EXT': ['0x6f2e380f', 'ret_cc1', 28],
 'ENTRY_SEQ': [['0x6f2e37c0', '55', 'push', 'ebp'],
               ['0x6f2e37c1', '8bec', 'mov', 'ebp, esp'],
               ['0x6f2e37c3', '83ec08', 'sub', 'esp, 8'],
               ['0x6f2e37c6', '56', 'push', 'esi'],
               ['0x6f2e37c7', '6a00', 'push', '0'],
               ['0x6f2e37c9', 'ba01000000', 'mov', 'edx, 1'],
               ['0x6f2e37ce', 'c745f802000000', 'mov', 'dword ptr [ebp - 8], 2'],
               ['0x6f2e37d5', '6a00', 'push', '0'],
               ['0x6f2e37d7', '8bf1', 'mov', 'esi, ecx'],
               ['0x6f2e37d9', 'c745fc04000000', 'mov', 'dword ptr [ebp - 4], 4'],
               ['0x6f2e37e0', '6a00', 'push', '0'],
               ['0x6f2e37e2', '8d4a03', 'lea', 'ecx, [edx + 3]'],
               ['0x6f2e37e5', 'e8565e0000', 'call', '0x6f2e9640'],
               ['0x6f2e37ea', '6a00', 'push', '0'],
               ['0x6f2e37ec', '6a00', 'push', '0'],
               ['0x6f2e37ee', '6a01', 'push', '1'],
               ['0x6f2e37f0', 'ddd8', 'fstp', 'st(0)'],
               ['0x6f2e37f2', '8d55f8', 'lea', 'edx, [ebp - 8]'],
               ['0x6f2e37f5', '6a02', 'push', '2'],
               ['0x6f2e37f7', 'b904000000', 'mov', 'ecx, 4'],
               ['0x6f2e37fc', 'e85f5e0000', 'call', '0x6f2e9660'],
               ['0x6f2e3801', '8bce', 'mov', 'ecx, esi'],
               ['0x6f2e3803', 'ddd8', 'fstp', 'st(0)'],
               ['0x6f2e3805', 'e886eeffff', 'call', '0x6f2e2690'],
               ['0x6f2e380a', '5e', 'pop', 'esi'],
               ['0x6f2e380b', '8be5', 'mov', 'esp, ebp'],
               ['0x6f2e380d', '5d', 'pop', 'ebp'],
               ['0x6f2e380e', 'c3', 'ret', '']],
 'ENTRY_CENSUS': [['0x6f2d7c00', 'E9']],
 'THUNK30': ['e9bbbb0000', [], [['0x6f982d18', '.rdata']]],
 'CASE13_EXT': ['0x6f2cedd6', 'ret_cc10', 477],
 'CASE13_CENSUS': [['0x6f2d1854', 'E8']],
 'CASE13_CALLER_HOST': ['0x6f2d1770', '0x6f2d19d6'],
 'CASE13_HEAD': [['0x6f2ce67e', '8bf9', 'mov', 'edi, ecx'],
                 ['0x6f2ce680', '8b9fd8030000', 'mov', 'ebx, dword ptr [edi + 0x3d8]'],
                 ['0x6f2ce686', '83fbff', 'cmp', 'ebx, -1'],
                 ['0x6f2ce689', '0f85bd000000', 'jne', '0x6f2ce74c'],
                 ['0x6f2ce68f', '8d5302', 'lea', 'edx, [ebx + 2]'],
                 ['0x6f2ce692', '8d4b05', 'lea', 'ecx, [ebx + 5]'],
                 ['0x6f2ce695', 'e8f6b00100', 'call', '0x6f2e9790'],
                 ['0x6f2ce69a', '6a00', 'push', '0']],
 'CASE13_BACK': [['0x6f2ce6e4', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                 ['0x6f2ce6ea', 'c785b8f2ffff01000000', 'mov', 'dword ptr [ebp - 0xd48], 1'],
                 ['0x6f2ce6f4', 'e8074cddff', 'call', '0x6f0a3300'],
                 ['0x6f2ce6f9', '6a00', 'push', '0'],
                 ['0x6f2ce6fb', '6a01', 'push', '1'],
                 ['0x6f2ce6fd', '8d95b8f2ffff', 'lea', 'edx, [ebp - 0xd48]'],
                 ['0x6f2ce703', '8bc8', 'mov', 'ecx, eax'],
                 ['0x6f2ce705', 'e8867eebff', 'call', '0x6f186590'],
                 ['0x6f2ce70a', '6a00', 'push', '0'],
                 ['0x6f2ce70c', '57', 'push', 'edi'],
                 ['0x6f2ce70d', '6a15', 'push', '0x15'],
                 ['0x6f2ce70f', '51', 'push', 'ecx'],
                 ['0x6f2ce710', 'd99db8f2ffff', 'fstp', 'dword ptr [ebp - 0xd48]'],
                 ['0x6f2ce716', 'f30f1085b8f2ffff', 'movss', 'xmm0, dword ptr [ebp - 0xd48]'],
                 ['0x6f2ce71e', '8d8f88020000', 'lea', 'ecx, [edi + 0x288]'],
                 ['0x6f2ce724', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'],
                 ['0x6f2ce729', 'e8521d4f00', 'call', '0x6f7c0480'],
                 ['0x6f2ce72e', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                 ['0x6f2ce734', '6a01', 'push', '1'],
                 ['0x6f2ce736', 'e8c54bddff', 'call', '0x6f0a3300'],
                 ['0x6f2ce73b', 'ba00000004', 'mov', 'edx, 0x4000000'],
                 ['0x6f2ce740', '8bc8', 'mov', 'ecx, eax'],
                 ['0x6f2ce742', 'e8f985ebff', 'call', '0x6f186d40'],
                 ['0x6f2ce747', 'e96e060000', 'jmp', '0x6f2cedba']],
 'CASE13_BG1': [['0x6f2cea27', '682cbb976f', 'push', '0x6f97bb2c'],
                ['0x6f2cea2c', 'e87fc5ebff', 'call', '0x6f18afb0'],
                ['0x6f2cea31', 'ff35f092b56f', 'push', 'dword ptr [0x6fb592f0]'],
                ['0x6f2cea37', '8d85f0fdffff', 'lea', 'eax, [ebp - 0x210]'],
                ['0x6f2cea3d', '50', 'push', 'eax'],
                ['0x6f2cea3e', '68780b956f', 'push', '0x6f950b78'],
                ['0x6f2cea43', '8d85f0fbffff', 'lea', 'eax, [ebp - 0x410]'],
                ['0x6f2cea49', '6800020000', 'push', '0x200'],
                ['0x6f2cea4e', '50', 'push', 'eax'],
                ['0x6f2cea4f', 'e8801be5ff', 'call', '0x6f1205d4'],
                ['0x6f2cea54', '83c414', 'add', 'esp, 0x14'],
                ['0x6f2cea57', '8d8df0fbffff', 'lea', 'ecx, [ebp - 0x410]'],
                ['0x6f2cea5d', '33d2', 'xor', 'edx, edx'],
                ['0x6f2cea5f', 'e86c600500', 'call', '0x6f324ad0'],
                ['0x6f2cea64', '8b8f08040000', 'mov', 'ecx, dword ptr [edi + 0x408]'],
                ['0x6f2cea6a', '8bd6', 'mov', 'edx, esi'],
                ['0x6f2cea6c', '8985b4f2ffff', 'mov', 'dword ptr [ebp - 0xd4c], eax']],
 'CASE13_BG2': [['0x6f2ceba4', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]'],
                ['0x6f2cebaa', '6a00', 'push', '0'],
                ['0x6f2cebac', '6a00', 'push', '0'],
                ['0x6f2cebae', '52', 'push', 'edx'],
                ['0x6f2cebaf', '8b01', 'mov', 'eax, dword ptr [ecx]'],
                ['0x6f2cebb1', 'ff90e8000000', 'call', 'dword ptr [eax + 0xe8]'],
                ['0x6f2cebb7', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]'],
                ['0x6f2cebbd', '8b4110', 'mov', 'eax, dword ptr [ecx + 0x10]'],
                ['0x6f2cebc0', '83c801', 'or', 'eax, 1'],
                ['0x6f2cebc3', '09410c', 'or', 'dword ptr [ecx + 0xc], eax'],
                ['0x6f2cebc6', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]'],
                ['0x6f2cebcc', '8b4110', 'mov', 'eax, dword ptr [ecx + 0x10]'],
                ['0x6f2cebcf', '83c802', 'or', 'eax, 2'],
                ['0x6f2cebd2', '09410c', 'or', 'dword ptr [ecx + 0xc], eax'],
                ['0x6f2cebd5', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]'],
                ['0x6f2cebdb', 'e82029ddff', 'call', '0x6f0a1500'],
                ['0x6f2cebe0', '83bdacf2ffff00', 'cmp', 'dword ptr [ebp - 0xd54], 0'],
                ['0x6f2cebe7', '0f8c8c000000', 'jl', '0x6f2cec79'],
                ['0x6f2cebed', 'e82e27ecff', 'call', '0x6f191320'],
                ['0x6f2cebf2', 'ffb5acf2ffff', 'push', 'dword ptr [ebp - 0xd54]'],
                ['0x6f2cebf8', '8bf0', 'mov', 'esi, eax'],
                ['0x6f2cebfa', 'ba01000000', 'mov', 'edx, 1'],
                ['0x6f2cebff', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cec01', 'e88a01ecff', 'call', '0x6f18ed90'],
                ['0x6f2cec06', '8d859cf2ffff', 'lea', 'eax, [ebp - 0xd64]'],
                ['0x6f2cec0c', '33d2', 'xor', 'edx, edx'],
                ['0x6f2cec0e', '50', 'push', 'eax'],
                ['0x6f2cec0f', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cec11', 'e8aaffebff', 'call', '0x6f18ebc0'],
                ['0x6f2cec16', 'f30f1085a4f2ffff', 'movss', 'xmm0, dword ptr [ebp - 0xd5c]'],
                ['0x6f2cec1e', 'ba02000000', 'mov', 'edx, 2'],
                ['0x6f2cec23', '51', 'push', 'ecx'],
                ['0x6f2cec24', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cec26', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'],
                ['0x6f2cec2b', 'e82001ecff', 'call', '0x6f18ed50'],
                ['0x6f2cec30', 'f30f1085a0f2ffff', 'movss', 'xmm0, dword ptr [ebp - 0xd60]'],
                ['0x6f2cec38', 'ba03000000', 'mov', 'edx, 3'],
                ['0x6f2cec3d', '51', 'push', 'ecx'],
                ['0x6f2cec3e', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cec40', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'],
                ['0x6f2cec45', 'e80601ecff', 'call', '0x6f18ed50'],
                ['0x6f2cec4a', 'f30f108598f2ffff', 'movss', 'xmm0, dword ptr [ebp - 0xd68]'],
                ['0x6f2cec52', 'ba04000000', 'mov', 'edx, 4'],
                ['0x6f2cec57', '51', 'push', 'ecx'],
                ['0x6f2cec58', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cec5a', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'],
                ['0x6f2cec5f', 'e8ec00ecff', 'call', '0x6f18ed50'],
                ['0x6f2cec64', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]'],
                ['0x6f2cec6a', '6a00', 'push', '0'],
                ['0x6f2cec6c', '56', 'push', 'esi'],
                ['0x6f2cec6d', 'e83e39ddff', 'call', '0x6f0a25b0'],
                ['0x6f2cec72', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cec74', 'e82705d8ff', 'call', '0x6f04f1a0'],
                ['0x6f2cec79', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]']],
 'CASE13_BG3': [['0x6f2cec79', '8b8f00040000', 'mov', 'ecx, dword ptr [edi + 0x400]'],
                ['0x6f2cec7f', 'e87c46ddff', 'call', '0x6f0a3300'],
                ['0x6f2cec84', '8bf0', 'mov', 'esi, eax'],
                ['0x6f2cec86', '85f6', 'test', 'esi, esi'],
                ['0x6f2cec88', '746e', 'je', '0x6f2cecf8'],
                ['0x6f2cec8a', '6a00', 'push', '0'],
                ['0x6f2cec8c', '6a01', 'push', '1'],
                ['0x6f2cec8e', '8d95b4f2ffff', 'lea', 'edx, [ebp - 0xd4c]'],
                ['0x6f2cec94', 'c785b4f2ffff00000000', 'mov', 'dword ptr [ebp - 0xd4c], 0'],
                ['0x6f2cec9e', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2ceca0', 'e8eb78ebff', 'call', '0x6f186590'],
                ['0x6f2ceca5', '6a01', 'push', '1'],
                ['0x6f2ceca7', 'ddd8', 'fstp', 'st(0)'],
                ['0x6f2ceca9', 'c785b4f2ffff02000000', 'mov', 'dword ptr [ebp - 0xd4c], 2'],
                ['0x6f2cecb3', '6a01', 'push', '1'],
                ['0x6f2cecb5', '8d95b4f2ffff', 'lea', 'edx, [ebp - 0xd4c]'],
                ['0x6f2cecbb', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cecbd', 'e8ce78ebff', 'call', '0x6f186590'],
                ['0x6f2cecc2', '6a00', 'push', '0'],
                ['0x6f2cecc4', '51', 'push', 'ecx'],
                ['0x6f2cecc5', '33d2', 'xor', 'edx, edx'],
                ['0x6f2cecc7', 'c7042400000000', 'mov', 'dword ptr [esp], 0'],
                ['0x6f2cecce', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cecd0', 'ddd8', 'fstp', 'st(0)'],
                ['0x6f2cecd2', 'e82962ebff', 'call', '0x6f184f00'],
                ['0x6f2cecd7', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cecd9', 'e82276ebff', 'call', '0x6f186300'],
                ['0x6f2cecde', 'ba01000000', 'mov', 'edx, 1'],
                ['0x6f2cece3', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cece5', 'e88681ebff', 'call', '0x6f186e70'],
                ['0x6f2cecea', '6a01', 'push', '1'],
                ['0x6f2cecec', 'ba00000004', 'mov', 'edx, 0x4000000'],
                ['0x6f2cecf1', '8bce', 'mov', 'ecx, esi'],
                ['0x6f2cecf3', 'e84880ebff', 'call', '0x6f186d40']],
 'CASE13_TAIL': [['0x6f2ced14', '53', 'push', 'ebx'],
                 ['0x6f2ced15', '8bcf', 'mov', 'ecx, edi'],
                 ['0x6f2ced17', 'e8345efeff', 'call', '0x6f2b4b50'],
                 ['0x6f2ced1c', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                 ['0x6f2ced22', 'c785b0f2ffff01000000', 'mov', 'dword ptr [ebp - 0xd50], 1'],
                 ['0x6f2ced2c', 'e8cf45ddff', 'call', '0x6f0a3300'],
                 ['0x6f2ced31', '6a00', 'push', '0'],
                 ['0x6f2ced33', '6a01', 'push', '1'],
                 ['0x6f2ced35', '8d95b0f2ffff', 'lea', 'edx, [ebp - 0xd50]'],
                 ['0x6f2ced3b', '8bc8', 'mov', 'ecx, eax'],
                 ['0x6f2ced3d', 'e84e78ebff', 'call', '0x6f186590'],
                 ['0x6f2ced42', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                 ['0x6f2ced48', 'd99db0f2ffff', 'fstp', 'dword ptr [ebp - 0xd50]'],
                 ['0x6f2ced4e', 'e8ad45ddff', 'call', '0x6f0a3300'],
                 ['0x6f2ced53', 'ba01000000', 'mov', 'edx, 1'],
                 ['0x6f2ced58', '8bc8', 'mov', 'ecx, eax'],
                 ['0x6f2ced5a', 'e81181ebff', 'call', '0x6f186e70'],
                 ['0x6f2ced5f', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                 ['0x6f2ced65', '6a01', 'push', '1'],
                 ['0x6f2ced67', 'e89445ddff', 'call', '0x6f0a3300'],
                 ['0x6f2ced6c', 'ba00000004', 'mov', 'edx, 0x4000000'],
                 ['0x6f2ced71', '8bc8', 'mov', 'ecx, eax'],
                 ['0x6f2ced73', 'e8c87febff', 'call', '0x6f186d40'],
                 ['0x6f2ced78', 'f30f1085b0f2ffff', 'movss', 'xmm0, dword ptr [ebp - 0xd50]'],
                 ['0x6f2ced80', '6a00', 'push', '0'],
                 ['0x6f2ced82', '57', 'push', 'edi'],
                 ['0x6f2ced83', '6a14', 'push', '0x14'],
                 ['0x6f2ced85', '51', 'push', 'ecx'],
                 ['0x6f2ced86', '8d8f88020000', 'lea', 'ecx, [edi + 0x288]'],
                 ['0x6f2ced8c', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'],
                 ['0x6f2ced91', 'e8ea164f00', 'call', '0x6f7c0480']],
 'DELAY_EXT': ['0x6f2eea9a', 'ret_cc6', 190],
 'DELAY_HAS_SITE': True,
 'DELAY_WIN': [['0x6f2ee962', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
               ['0x6f2ee968', 'c78594f8ffff00000000', 'mov', 'dword ptr [ebp - 0x76c], 0'],
               ['0x6f2ee972', 'e88949dbff', 'call', '0x6f0a3300'],
               ['0x6f2ee977', '6a00', 'push', '0'],
               ['0x6f2ee979', '6a01', 'push', '1'],
               ['0x6f2ee97b', '8d9594f8ffff', 'lea', 'edx, [ebp - 0x76c]'],
               ['0x6f2ee981', '8bc8', 'mov', 'ecx, eax'],
               ['0x6f2ee983', 'e8087ce9ff', 'call', '0x6f186590'],
               ['0x6f2ee988', 'd8059c17956f', 'fadd', 'dword ptr [0x6f95179c]'],
               ['0x6f2ee98e', '6a00', 'push', '0'],
               ['0x6f2ee990', '56', 'push', 'esi'],
               ['0x6f2ee991', '6a13', 'push', '0x13'],
               ['0x6f2ee993', '51', 'push', 'ecx'],
               ['0x6f2ee994', 'd99d94f8ffff', 'fstp', 'dword ptr [ebp - 0x76c]'],
               ['0x6f2ee99a', 'f30f108594f8ffff', 'movss', 'xmm0, dword ptr [ebp - 0x76c]'],
               ['0x6f2ee9a2', '8d8e88020000', 'lea', 'ecx, [esi + 0x288]'],
               ['0x6f2ee9a8', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'],
               ['0x6f2ee9ad', 'e8ce1a4d00', 'call', '0x6f7c0480'],
               ['0x6f2ee9b2', '83be0c04000000', 'cmp', 'dword ptr [esi + 0x40c], 0']],
 'DELAY_CENSUS': [['0x6f2ebb82', 'E8'], ['0x6f2ebcc4', 'E8'], ['0x6f2ec4d1', 'E8'], ['0x6f2ec60e', 'E8']],
 'DTOR_EXT': ['0x6f2ab3df', 'ret_cc1', 67],
 'DTOR_WIN': [['0x6f2ab309', 'c706a02c986f', 'mov', 'dword ptr [esi], 0x6f982ca0'],
              ['0x6f2ab30f', 'c786b4000000882d986f', 'mov', 'dword ptr [esi + 0xb4], 0x6f982d88'],
              ['0x6f2ab319', '8b8e08040000', 'mov', 'ecx, dword ptr [esi + 0x408]'],
              ['0x6f2ab31f', 'c745fc08000000', 'mov', 'dword ptr [ebp - 4], 8'],
              ['0x6f2ab326', '85c9', 'test', 'ecx, ecx'],
              ['0x6f2ab328', '7405', 'je', '0x6f2ab32f'],
              ['0x6f2ab32a', 'e8713edaff', 'call', '0x6f04f1a0'],
              ['0x6f2ab32f', '810de862b66fffff0000', 'or', 'dword ptr [0x6fb662e8], 0xffff'],
              ['0x6f2ab339', '8b8e00040000', 'mov', 'ecx, dword ptr [esi + 0x400]'],
              ['0x6f2ab33f', 'c645fc07', 'mov', 'byte ptr [ebp - 4], 7'],
              ['0x6f2ab343', '85c9', 'test', 'ecx, ecx'],
              ['0x6f2ab345', '7409', 'je', '0x6f2ab350'],
              ['0x6f2ab347', 'ff4904', 'dec', 'dword ptr [ecx + 4]'],
              ['0x6f2ab34a', '7504', 'jne', '0x6f2ab350'],
              ['0x6f2ab34c', '8b01', 'mov', 'eax, dword ptr [ecx]'],
              ['0x6f2ab34e', 'ff10', 'call', 'dword ptr [eax]'],
              ['0x6f2ab350', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
              ['0x6f2ab356', 'c645fc06', 'mov', 'byte ptr [ebp - 4], 6'],
              ['0x6f2ab35a', '85c9', 'test', 'ecx, ecx'],
              ['0x6f2ab35c', '7409', 'je', '0x6f2ab367'],
              ['0x6f2ab35e', 'ff4904', 'dec', 'dword ptr [ecx + 4]'],
              ['0x6f2ab361', '7504', 'jne', '0x6f2ab367'],
              ['0x6f2ab363', '8b01', 'mov', 'eax, dword ptr [ecx]'],
              ['0x6f2ab365', 'ff10', 'call', 'dword ptr [eax]'],
              ['0x6f2ab367', '8d8e88020000', 'lea', 'ecx, [esi + 0x288]']],
 'DTOR_CENSUS': [['0x6f2add86', 'E8']],
 'DTOR_CALLER_HOST': ['0x6f2add80', '0x6f2addab'],
 'CONSTS': {'plus_013': ['0x6f95179c', '0x3e4ccccd'], 'imm_013': '0x3a83126f'},
 'STRS2': {'SlidingDoors': ['0x6f982e10', 'SlidingDoors'],
           'CampaignBackdrop': ['0x6f982e9c', 'CampaignBackdrop'],
           'CampaignSelectFrame': ['0x6f982e20', 'CampaignSelectFrame'],
           'MissionSelectFrame': ['0x6f982e68', 'MissionSelectFrame'],
           'BackButton': ['0x6f97f0e4', 'BackButton'],
           'Background': ['0x6f97bb2c', 'Background'],
           'pct_s_v_d': ['0x6f950b78', '%s_V%d'],
           'AmbientSound': ['0x6f97bbb0', 'AmbientSound'],
           'MainMenuLogo': ['0x6f982ec0', 'MainMenuLogo']},
 'DISP': {'occ': 85,
          'mem': [['0x6f2ab350', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f2b3715', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2b3747', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2b3770', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2b3789', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2b4093', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f2b40b0', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f2b40d4', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f2b411e', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f2b4c99', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2bc7cb', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2bc7e0', '89b7d4030000', 'mov', 'dword ptr [edi + 0x3d4], esi'],
                  ['0x6f2be825', '8986d4030000', 'mov', 'dword ptr [esi + 0x3d4], eax'],
                  ['0x6f2ce6e4', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2ce72e', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2ced1c', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2ced42', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2ced5f', '8b8fd4030000', 'mov', 'ecx, dword ptr [edi + 0x3d4]'],
                  ['0x6f2e26b0', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f2ee962', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f34634e', '8981d4030000', 'mov', 'dword ptr [ecx + 0x3d4], eax'],
                  ['0x6f350181', '8986d4030000', 'mov', 'dword ptr [esi + 0x3d4], eax'],
                  ['0x6f35019d', 'ffb6d4030000', 'push', 'dword ptr [esi + 0x3d4]'],
                  ['0x6f3502a6', 'ffb6d4030000', 'push', 'dword ptr [esi + 0x3d4]'],
                  ['0x6f350361', 'ffb6d4030000', 'push', 'dword ptr [esi + 0x3d4]'],
                  ['0x6f35041c', 'ffb6d4030000', 'push', 'dword ptr [esi + 0x3d4]'],
                  ['0x6f3504d7', 'ffb6d4030000', 'push', 'dword ptr [esi + 0x3d4]'],
                  ['0x6f39e1a3', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f3ab7fe', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f3da3dc', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f3eee6c', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f4007fc', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f415cd8', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f4f07c6', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5e6426', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5e6510', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5e65c3', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5e7049', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5e707f', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5e70ba', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5e70de', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5eb81a', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5ec55a', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5ec700', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5ec723', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5eca2a', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5eca50', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5ee34a', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5ee356', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5ee399', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5ee3a6', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5eed7c', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5efbb0', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5efbd5', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5f0180', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5f0d21', 'ff92d4030000', 'call', 'dword ptr [edx + 0x3d4]'],
                  ['0x6f5f1691', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5f22ba', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f5f297a', 'ff90d4030000', 'call', 'dword ptr [eax + 0x3d4]'],
                  ['0x6f686894', '8d87d4030000', 'lea', 'eax, [edi + 0x3d4]'],
                  ['0x6f693767', '8d86d4030000', 'lea', 'eax, [esi + 0x3d4]'],
                  ['0x6f696493', '8d81d4030000', 'lea', 'eax, [ecx + 0x3d4]'],
                  ['0x6f7b0356', 'ff86d4030000', 'inc', 'dword ptr [esi + 0x3d4]'],
                  ['0x6f7b035e', 'ff86d4030000', 'inc', 'dword ptr [esi + 0x3d4]'],
                  ['0x6f7b0369', '8b8ed4030000', 'mov', 'ecx, dword ptr [esi + 0x3d4]'],
                  ['0x6f7d32ae', '8986d4030000', 'mov', 'dword ptr [esi + 0x3d4], eax'],
                  ['0x6f804a93', '898ed4030000', 'mov', 'dword ptr [esi + 0x3d4], ecx'],
                  ['0x6f804a9b', '8b86d4030000', 'mov', 'eax, dword ptr [esi + 0x3d4]'],
                  ['0x6f8070d6', '8983d4030000', 'mov', 'dword ptr [ebx + 0x3d4], eax'],
                  ['0x6f8075db', '8b83d4030000', 'mov', 'eax, dword ptr [ebx + 0x3d4]']],
          'imm': [['0x6f2be90a', 'mov', 'esi, 0x3d4'],
                  ['0x6f30928e', 'jmp', '0x6f309667'],
                  ['0x6f80b103', 'jge', '0x6f80b4dd'],
                  ['0x6f8d0837', 'add', 'ecx, 0x3d4'],
                  ['0x6f8d154f', 'add', 'ecx, 0x3d4']],
          'raw': ['0x6f15090d',
                  '0x6f2a75a0',
                  '0x6f59db57',
                  '0x6f683433',
                  '0x6f68473d',
                  '0x6f7a588a',
                  '0x6f7d39e0',
                  '0x6f7fdac7',
                  '0x6f7fdd4f',
                  '0x6f8072dd']},
 'DOMAIN': [['0x6f2ab350', ['0x6f2ab2e0', '0x6f2ab3df'], 67],
            ['0x6f2bc7cb', ['0x6f2bc760', '0x6f2bca53'], 195],
            ['0x6f2bc7e0', ['0x6f2bc760', '0x6f2bca53'], 195],
            ['0x6f2ce6e4', ['0x6f2ce650', '0x6f2cedd6'], 477],
            ['0x6f2ce72e', ['0x6f2ce650', '0x6f2cedd6'], 477],
            ['0x6f2ced1c', ['0x6f2ce650', '0x6f2cedd6'], 477],
            ['0x6f2ced42', ['0x6f2ce650', '0x6f2cedd6'], 477],
            ['0x6f2ced5f', ['0x6f2ce650', '0x6f2cedd6'], 477],
            ['0x6f2e26b0', ['0x6f2e2690', '0x6f2e2713'], 46],
            ['0x6f2ee962', ['0x6f2ee85c', '0x6f2eea9a'], 142]],
 'OTHER_GLUE': [['0x6f2b3715', 'ecx, dword ptr [edi + 0x3d4]'],
                ['0x6f2b3747', 'ecx, dword ptr [edi + 0x3d4]'],
                ['0x6f2b3770', 'ecx, dword ptr [edi + 0x3d4]'],
                ['0x6f2b3789', 'ecx, dword ptr [edi + 0x3d4]'],
                ['0x6f2b4093', 'ecx, dword ptr [esi + 0x3d4]'],
                ['0x6f2b40b0', 'ecx, dword ptr [esi + 0x3d4]'],
                ['0x6f2b40d4', 'ecx, dword ptr [esi + 0x3d4]'],
                ['0x6f2b411e', 'ecx, dword ptr [esi + 0x3d4]'],
                ['0x6f2b4c99', 'ecx, dword ptr [edi + 0x3d4]'],
                ['0x6f2be825', 'dword ptr [esi + 0x3d4], eax']],
 'STORES_ALL': [['0x6f2bc7e0', 'dword ptr [edi + 0x3d4], esi', ['0x6f2bc760', '0x6f2bca53']],
                ['0x6f2be825', 'dword ptr [esi + 0x3d4], eax', ['0x6f2be804', '0x6f2be95c']],
                ['0x6f34634e', 'dword ptr [ecx + 0x3d4], eax', ['0x6f3462e0', '0x6f3463ac']],
                ['0x6f350181', 'dword ptr [esi + 0x3d4], eax', ['0x6f350174', '0x6f3505ba']],
                ['0x6f7d32ae', 'dword ptr [esi + 0x3d4], eax', ['0x6f7d3210', '0x6f7d3327']],
                ['0x6f804a93', 'dword ptr [esi + 0x3d4], ecx', ['0x6f8049b0', '0x6f804bcc']],
                ['0x6f8070d6', 'dword ptr [ebx + 0x3d4], eax', ['0x6f8070b3', '0x6f80727f']]],
 'ASSET': {'fdf_eff': ['War3xLocal.mpq', 3040, '64466afbcc55cfa1310c7651339ff74f8da1a095ce750c1df739f950de993334'],
           'mdl_chain': [['War3Patch.mpq', None], ['War3xLocal.mpq', None], ['War3x.mpq', None], ['war3.mpq', None]],
           'mdx_chain': [['War3Patch.mpq', [528, 1752, 2147484160]],
                         ['War3xLocal.mpq', None],
                         ['War3x.mpq', [4495, 1944, 2147484160]],
                         ['war3.mpq', [7476, 1944, 2147484160]]],
           'mdx_eff': ['War3Patch.mpq', 1752, '1d4df41b3d2ae0791501f73d3e27caf63c394c723da146f15e8c0c7fdf276c4f'],
           'mdx_chunks': [['VERS', 4], ['MODL', 372], ['SEQS', 396], ['MTLS', 96], ['TEXS', 268], ['GEOS', 432], ['BONE', 104], ['PIVT', 12]],
           'mdx_seqs': [[0, 'Birth', 0, 1000], [1, 'Stand', 1333, 1667], [2, 'Death', 2000, 3000]],
           'fdf_base_info': [7176, 16778, 2147680768],
           'fdf_base': [16778, '44c78b4e00bd05d6ac8ab0bd593c71ca324e0f3e6bb00de966e396d187d9b375'],
           'fdf_eff_sliding': ['Frame "SPRITE" "SlidingDoors" {',
                               'BackgroundArt "UI\\Glues\\SinglePlayer\\Campaign-Fade\\Campaign-Fade.mdl",',
                               'SetAllPoints,',
                               '}'],
           'fdf_eff_backdrop': ['Frame "SPRITE" "CampaignBackdrop" {', 'SetAllPoints,', '}'],
           'fdf_base_sliding': ['Frame "SPRITE" "SlidingDoors" {',
                                'BackgroundArt "UI\\Glues\\SinglePlayer\\Campaign-Fade\\Campaign-Fade.mdl",',
                                'SetAllPoints,',
                                '}'],
           'fdf_base_backdrop': ['Frame "SPRITE" "CampaignBackdrop" {', 'SetAllPoints,', '}']}}

VT = int(PINS["VT"]["base"], 16)


def iat_names():
    dd = _e + 24 + 96
    imp_rva = struct.unpack_from("<I", DATA, dd + 8)[0]
    off = va2off(_base + imp_rva)
    res = {}
    i = 0
    while True:
        d = DATA[off + 20 * i: off + 20 * (i + 1)]
        if len(d) < 20 or d == bytes(20):
            break
        ilt_rva = struct.unpack_from("<I", d, 0)[0]
        name_rva = struct.unpack_from("<I", d, 12)[0]
        iat_rva = struct.unpack_from("<I", d, 16)[0]
        dll = read_cstr(_base + name_rva)
        k = 0
        while True:
            ent = u32(_base + ilt_rva + 4 * k)
            if ent is None or ent == 0:
                break
            nm = "Ordinal_%d" % (ent & 0xFFFF) if ent & 0x80000000 else read_cstr(_base + (ent & 0x7FFFFFFF) + 2)
            res[_base + iat_rva + 4 * k] = (dll, nm)
            k += 1
        i += 1
    return res


def thunk_name(va):
    b = raw(va, 6)
    if b and b[:2] == bytes([0xFF, 0x25]):
        slot = struct.unpack_from("<I", b, 2)[0]
        return [b.hex(), list(IAT.get(slot, (None, None)))]
    return [b.hex(), [None, None]]


IAT = iat_names()


def L(seq):
    return [[a, hx, mn, ops] for (a, hx, mn, ops) in seq]


def get_ext(start):
    s, e, k, n = walk(start)
    return [hex(e), k, len(s)], s


def win(seq, lo, hi):
    return [[a, hx, mn, ops] for (a, hx, mn, ops) in seq if lo <= int(a, 16) <= hi]


def dmap(seq):
    return {int(a, 16): (a, hx, mn, ops) for (a, hx, mn, ops) in seq}


def norm(row, disp):
    """孪生对拍归一：jcc 绝对目标→相对位移（站址位移伪差消除）＋disp 字段替换。"""
    ops = row[3]
    if row[2] in JCC and ops.startswith("0x"):
        ops = str(int(ops, 16) - int(row[0], 16))
    if disp is not None:
        ops = ops.replace("0x3d4", disp)
    return [row[2], ops]


def f32(v):
    return struct.unpack("<f", struct.pack("<I", v))[0]


# ============ S0 目标门 ============
ck("S0.sha", SHA == EXPECT_SHA256, SHA[:16])

# ================================================================
# 面① FUN_6f76dbb0＝CustomCampaign（屏 6）.w3f 小地图预览贴图装载体
# ================================================================
T1 = 0x6F76DBB0
ex, s1 = get_ext(T1)
ck("F1.ext", ex == PINS["DBB0_EXT"], "extent/kind/ins")
ck("F1.head", raw(T1, 3).hex() == "558bec", "55 8b ec")
d1 = dmap(s1)
ck("F1.seh", d1[0x6F76DBB5][3] == "0x6f934779" and d1[0x6F76DBB5][2] == "push", "SEH 处理器立即数")
ck("F1.seq", L(s1) == PINS["DBB0_SEQ"], "全 SEQ 逐条对拍")
ck("F1.ghidra_ext", ex[0] == "0x6f76dd56" and sum(len(x[1]) // 2 for x in PINS["DBB0_SEQ"]) == 422 and len(s1) == 126,
   "walk 尾=0x6f76dd56＝Ghidra end 0x6f76dd55＋裸 ret·422B/126 条")
ck("F1.gate_path", d1[0x6F76DBE2][3] == "esi, esi" and d1[0x6F76DBEA][3] == "byte ptr [esi], 0"
   and d1[0x6F76DBE4][3] == "0x6f76dd38" and d1[0x6F76DBED][3] == "0x6f76dd38", "path 空指针/空串→0")
ck("F1.gate_open", d1[0x6F76DBF3][3] == "0x6f76ecd0" and d1[0x6F76DBFA][3] == "0x6f76dd38", "FUN_6f76ecd0 返 0→0")
ck("F1.ctx_ctor", d1[0x6F76DC00][3] == "ecx, [ebp - 0x768]" and d1[0x6F76DC06][3] == "0x6f1bb290", "ctx=[ebp-0x768]·ctor 尾 FUN_6f1bb290")
ck("F1.parse", d1[0x6F76DC0B][3] == "edx, [ebp - 0x768]" and d1[0x6F76DC18][3] == "ecx, esi"
   and d1[0x6F76DC1A][3] == "0x6f76dd60" and d1[0x6F76DC21][3] == "0x6f76dd14", "FUN_6f76dd60(path,&ctx) 返 0→0")
ck("F1.ctx_off", (0x768 - 0x254 == 0x514) and (0x768 - 0x360 == 0x408) and (0x768 - 0x20 == 0x748) and (0x768 - 0x28 == 0x740),
   "ctx+0x514=minimap_path·ctx+0x408=flags（E-0322③ 偏移对合）·+0x748/+0x740=尾析构对象")
ck("F1.gate_minimap", d1[0x6F76DC27][3] == "byte ptr [ebp - 0x254], 0" and d1[0x6F76DC2E][3] == "0x6f76dd14", "minimap_path 空→0")
ck("F1.flags_branch", d1[0x6F76DC34][3] == "byte ptr [ebp - 0x360], 4" and d1[0x6F76DC3B][3] == "0x6f76dcf2", "flags&4 分支门")
ck("F1.nested_open", [d1[a][2] + " " + d1[a][3] for a in (0x6F76DC4B, 0x6F76DC62, 0x6F76DC65, 0x6F76DC6C)] == [
   "call 0x6f770f50", "push dword ptr [eax + 4]", "call 0x6f12060a", "je 0x6f76dd14"]
   and [d1[a][3] for a in (0x6F76DC56, 0x6F76DC57, 0x6F76DC59, 0x6F76DC5B, 0x6F76DC61)] == [
       "ecx", "4", "0x11", "ecx, [ebp - 0x254]", "ecx"]
   and d1[0x6F76DC50][3] == "ecx, [ebp - 0x76c]",
   "Storm!Ordinal_293([档ctx+4],&minimap_path,0x11,4,&h) 失败→0")
ck("F1.nested_old", [d1[a][3] for a in (0x6F76DC72, 0x6F76DC7E, 0x6F76DC87, 0x6F76DC8D, 0x6F76DC92)] == [
   "esi, dword ptr [0x6fbee004]", "0x6f6ea980", "0x6f950b70", "0x6f1205ce", "dword ptr [0x6fbee004], 0"]
   and d1[0x6F76DC78][3] == "esi, esi", "旧预览对象：析构 FUN_6f6ea980＋delete·全局槽清零")
ck("F1.nested_new", [d1[a][3] for a in (0x6F76DCA0, 0x6F76DCA5, 0x6F76DCA7, 0x6F76DCBA, 0x6F76DCBC, 0x6F76DCC3, 0x6F76DCD4)] == [
   "0x6f952094", "0x20", "0x6f120628", "1", "0x6f950d34", "0x6f6e90d0", "dword ptr [0x6fbee004], eax"],
   "new 0x20→ctor FUN_6f6e90d0(obj,war3map,1)→存全局 0x6fbee004")
ck("F1.gettex", [d1[a][3] for a in (0x6F76DCCC, 0x6F76DCD9, 0x6F76DCDE)] == ["1", "0x6f6eeca0", "esi, eax"], "FUN_6f6eeca0(obj,1)→贴图")
ck("F1.close_handle", d1[0x6F76DCEB][3] == "0x6f1205da" and d1[0x6F76DCE0][3] == "eax, dword ptr [ebp - 0x76c]", "h 非空→Storm!Ordinal_252 关闭")
ck("F1.direct", [d1[a][3] for a in (0x6F76DCF2, 0x6F76DCF4, 0x6F76DCF6, 0x6F76DCF8, 0x6F76DCFE, 0x6F76DD03)] == [
   "1", "0", "edx, edx", "ecx, [ebp - 0x254]", "0x6f6fe6d0", "esi, eax"], "flags&4==0：FUN_6f6fe6d0(&minimap_path,0,0,1) 直装")
ck("F1.out", [d1[a][3] for a in (0x6F76DD05, 0x6F76DD09, 0x6F76DD0F, 0x6F76DD14, 0x6F76DD34)] == [
   "edi, edi", "dword ptr [edi], esi", "bl", "ebx, ebx", "eax, ebx"] and d1[0x6F76DD0F][2] == "setne",
   "out 非空→*out=贴图；返=(贴图!=0)；失败支 ebx=0")
ck("F1.tail_dtor", d1[0x6F76DD16][3] == "ecx, [ebp - 0x20]" and d1[0x6F76DD19][3] == "0x6f1bbd70"
   and d1[0x6F76DD29][3] == "0x6fb827f4" and d1[0x6F76DD2F][3] == "0x6f1205ce", "局部记录尾析构")
ck("F1.callees", len(PINS["DBB0_CALLEES"]) == 14, "一级 callee 去重 14")
ck("F1.callee_ext", all(get_ext(int(c[0], 16))[0] == c[1:4] for c in PINS["DBB0_CALLEES"]), "callee extent/kind/条数复钉")
ck("F1.callee_census", all(len(cx(int(c[0], 16))) == c[4] and len(find_dword_refs(int(c[0], 16))) == c[5] for c in PINS["DBB0_CALLEES"]),
   "callee 调用面计数复钉")

ex, sc = get_ext(0x6F770F50)
ck("F1.ctx_getter", raw(0x6F770F50, 6).hex() == PINS["CTX_GETTER"][0] and L(sc) == [
   ["0x6f770f50", "b850e1be6f", "mov", "eax, 0x6fbee150"], ["0x6f770f55", "c3", "ret", ""]]
   and PINS["CTX_GETTER"][2] == 20 and PINS["CTX_GETTER"][1] == ex, "FUN_6f770f50＝mov eax,0x6fbee150;ret（档上下文 getter·callers 20）")
ex, sc = get_ext(0x6F1BB290)
_z = [o for o in PINS["CTOR_TAIL"][1] if o[3].startswith("dword ptr [ecx + 0x")]
_offs = [0x730, 0x738, 0x73C] + list(range(0x740, 0x758, 4))
ck("F1.ctor_tail", [ex, L(sc)] == PINS["CTOR_TAIL"] and len(_z) == 9 and all(o[2] == "mov" and o[3].endswith(", 0") for o in _z)
   and [int(o[3].split("+ ")[1].split("]")[0], 16) for o in _z] == _offs,
   "FUN_6f1bb290＝记录 ctor 尾：+0x730/+0x738/+0x73c..+0x754 九 dword 清零（+0x734 cursor_race 不在此清）")
ex, sc = get_ext(0x6F1BBD70)
ck("F1.mapinfo_dtor", [ex, L(sc)] == PINS["MAPINFO_DTOR"], "FUN_6f1bbd70 全 SEQ（地图表析构）")
_md = dmap(sc)
ck("F1.mapinfo_tags", PINS["STRS1"]["tag_nextmap"][1] == ".?AUNextMapInfo@@" and PINS["STRS1"]["tag_campaignmap"][1] == ".?AUCampaignMapInfo@@"
   and PINS["STRS1"]["tag_screenbtn"][1] == ".?AUCampaignScreenButton@@"
   and read_cstr(0x6FB827D8) == ".?AUNextMapInfo@@" and read_cstr(0x6FB82818) == ".?AUCampaignMapInfo@@"
   and _md[0x6F1BBD92][3] == "0x6fb827d8" and _md[0x6F1BBDB7][3] == "0x6fb82818" and _md[0x6F1BBD9E][3] == "edi, 0x220"
   and _md[0x6F1BBD83][3] == "eax, dword ptr [eax + edi + 0x218]",
   "分配标签串实读（RTTI 名复用为 debug 分配标签）·元素步长 0x220/+0x218")
ex, sc = get_ext(0x6F6EECA0)
ck("F1.addref_wrap", [ex, L(sc)] == PINS["ADDREF_WRAP"] and dmap(sc)[0x6F6EECAB][3] == "0x6f04f200"
   and sum(1 for x in PINS["ADDREF_WRAP"][1] if x[2] == "ret") == 2 and all(x[3] == "4" for x in PINS["ADDREF_WRAP"][1] if x[2] == "ret")
   and dmap(sc)[0x6F6EECA9][3] == "ecx, dword ptr [ecx]",
   "FUN_6f6eeca0(obj,flag)＝flag≠0 取 [obj] 经 FUN_6f04f200 后返·ret 4")
ex, sc = get_ext(0x6F6EA980)
ck("F1.preview_dtor", [ex, L(sc)] == PINS["PREVIEW_DTOR"] and dmap(sc)[0x6F6EA9B6][3] == "0x6f04f1a0"
   and dmap(sc)[0x6F6EA9CC][3] == "0x6fb7dfec" and read_cstr(0x6FB7DFEC) == ".?AVCImVector@NTempest@@"
   and dmap(sc)[0x6F6EA9BB][3] == "dword ptr [esi], 0",
   "FUN_6f6ea980＝预览对象析构（释放内层＋CImVector＋清槽）")
ex, sc = get_ext(0x6F04F200)
ck("F1.addref_prim", L(sc) == PINS["ADDREF_PRIM"] and dmap(sc)[0x6F04F20C][2] == "inc", "FUN_6f04f200＝引用计数增原语")
ex, sc = get_ext(0x6F04F1A0)
ck("F1.release_prim", L(sc) == PINS["RELEASE_PRIM"] and dmap(sc)[0x6F04F1A5][2] == "dec", "FUN_6f04f1a0＝引用计数减原语")
ex, sc = get_ext(0x6F76ECD0)
dd = dmap(sc)
ck("F1.open_body", [ex, L(sc)] == PINS["OPEN_BODY"], "FUN_6f76ecd0 全 SEQ")
ck("F1.open_st", [dd[a][3] for a in (0x6F76ECE7, 0x6F76ED06, 0x6F76ED18, 0x6F76ED2C, 0x6F76ED48, 0x6F76ED57)] == [
   "0x6f770f50", "0x6f819190", "0x6f120682", "0x6f1205da", "0x6f12060a", "0x6f1205f8"]
   and [dd[a][3] for a in (0x6F76ED46, 0x6F76ED45, 0x6F76ED43, 0x6F76ED41, 0x6F76ED40)] == ["0", "esi", "0xe", "4", "edi"]
   and dd[0x6F76ED6C][2] == "mov" and dd[0x6F76ED6C][3] == "eax, 1" and dd[0x6F76ED1F][3] == "0x6f76ed6c"
   and dd[0x6F76ED4F][3] == "0x6f76ed71" and dd[0x6F76ED31][3] == "dword ptr [edi], 0" and dd[0x6F76ED24][3] == "edi, 4",
   "FUN_6f76ecd0(path)＝(重)开档体：同名已开→1·否则关旧(Ordinal_252)清槽→Ordinal_293(0,path,0xe,4,&h)→失败回退 Ordinal_266")
ex, sc = get_ext(0x6F76DD60)
dd = dmap(sc)
ck("F1.parse_body", [ex, L(sc)] == PINS["PARSE_BODY"], "FUN_6f76dd60 全 SEQ")
ck("F1.parse_st", [dd[a][3] for a in (0x6F76DD93, 0x6F76DD98, 0x6F76DDA1, 0x6F76DDA9, 0x6F76DDBC, 0x6F76DDC3, 0x6F76DDC1,
                                   0x6F76DDD2, 0x6F76DDD7, 0x6F76DE4E, 0x6F76DE5F, 0x6F76DE8C, 0x6F76DE91)] == [
   "ecx, 0x6fbee008", "0x6f76a510", "0x6f76de82", "0x6f76ecd0", "0x6f1bb290", "2", "1", "ecx, 0x6f950d24",
   "0x6f6ec610", "0x6f769910", "0x6f761620", "0x6f761620", "eax, 1"]
   and dd[0x6F76DDC5][3] == "edx, [ebp - 0x768]" and dd[0x6F76DE49][3] == "ecx, 0x6fbee008",
   "记录缓存 0x6fbee008 命中→拷出返 1；未命中→开档→ctor 尾→解析(war3campaign,&ctx,2,1)→入缓存→拷出")
ck("F1.iat", all(thunk_name(int(t[0], 16)) == t[1:] for t in PINS["THUNKS"]) and len(PINS["THUNKS"]) == 8
   and [t[2][1] for t in PINS["THUNKS"]] == ["Ordinal_293", "Ordinal_266", "Ordinal_252", "Ordinal_403", "Ordinal_401", "Ordinal_509", "Ordinal_275", "Ordinal_288"]
   and all(t[2][0] == "Storm.dll" for t in PINS["THUNKS"]),
   "Storm 导入桩八枚名实读（IAT 槽→Hint/Name RVA）")
ck("F1.census", [[hex(a), k] for (a, k) in cx(T1)] == PINS["DBB0_CENSUS"] and cx(T1) == [(0x6F2DBACF, "E8")], "E8 恰 1 {0x6f2dbacf}·E9 零")
_dref = []
for (_n, sva, vsize, r0, rsize) in SECS:
    if r0 == 0 or rsize == 0:
        continue
    blob = DATA[r0:r0 + rsize]
    j = blob.find(struct.pack("<I", T1))
    while j >= 0:
        _dref.append((sva + j, _n))
        j = blob.find(struct.pack("<I", T1), j + 1)
ck("F1.dword_all", _dref == [], "全节 dword 引用零＝非 vt 成员·非函数指针")
ck("F1.strings", read_cstr(int(PINS["STRS1"]["war3map"][0], 16)) == "war3map" and read_cstr(int(PINS["STRS1"]["tag_new"][0], 16)) == "new"
   and read_cstr(int(PINS["STRS1"]["tag_delete"][0], 16)) == "delete" and read_cstr(int(PINS["STRS1"]["minimap_unknown"][0], 16)) == PINS["STRS1"]["minimap_unknown"][1]
   and PINS["STRS1"]["minimap_unknown"][1] == "UI" + chr(92) + "Widgets" + chr(92) + "Glues" + chr(92) + "Minimap-Unknown.blp"
   and d1[0x6F76DCBC][3] == "0x" + PINS["STRS1"]["war3map"][0][2:] and d1[0x6F76DD29][3] == PINS["STRS1"]["tag_screenbtn"][0],
   "串锚实读")

ex, sc = get_ext(0x6F2DB540)
ck("F1.caller_ext", ex == PINS["CALLER_EXT"], "FUN_6f2db540 extent/kind/条数")
ck("F1.caller_win", win(sc, 0x6F2DBAB9, 0x6F2DBAF5) == PINS["CALLER_WIN"], "caller 站窗逐条对拍")
dc = dmap(sc)
ck("F1.caller_st", [dc[a][3] for a in (0x6F2DBAB9, 0x6F2DBABF, 0x6F2DBAC5, 0x6F2DBACF, 0x6F2DBAD8, 0x6F2DBADF, 0x6F2DBAE0, 0x6F2DBAE6)] == [
   "ecx, dword ptr [ebp - 0xa94]", "edx, [ebp - 0xa90]", "dword ptr [ebp - 0xa90], 0", "0x6f76dbb0",
   "ecx, dword ptr [ebp - 0xa90]", "ecx", "ecx, dword ptr [edi + 0x348]", "0x6f29c760"]
   and dc[0x6F2DBAD8][2] == "cmovne" and dc[0x6F2DBAD6][3] == "eax, eax",
   "path@[ebp-0xa94]·out@[ebp-0xa90]·成功取贴图→[edi+0x348] setter FUN_6f29c760")
ck("F1.caller_release", dc[0x6F2DBAEB][3] == "ecx, dword ptr [ebp - 0xa90]" and dc[0x6F2DBAF1][3] == "ecx, ecx"
   and dc[0x6F2DBAF5][3] == "0x6f04f1a0" and len(PINS["CALLER_WIN"]) == 14, "setter 装入后 caller 释放自持引用（FUN_6f04f1a0）")
ck("F1.caller_census", [[hex(a), k] for (a, k) in cx(0x6F2DB540)] == PINS["CALLER_CENSUS"], "host 调用面")
ck("F1.caller_host", [hex(x) for x in host_of(0x6F2DBACF)[:2]] == PINS["CALLER_HOST"] and PINS["CALLER_HOST"][0] == "0x6f2db540",
   "站宿主＝cc 块起点 0x6f2db540（E-0322③ 同址）")
ex, sc = get_ext(0x6F29C760)
ck("F1.setter_ext", [ex, len(cx(0x6F29C760))] == PINS["SETTER_EXT"] and PINS["SETTER_EXT"][0][0] == "0x6f29c7de"
   and L(sc)[-1][2:] == ["ret", "4"], "FUN_6f29c760 extent·ret 4")
ck("F1.setter_win", win(sc, 0x6F29C76F, 0x6F29C789) == PINS["SETTER_WIN"], "MinimapImage setter 空贴图回退窗")
ds = dmap(sc)
ck("F1.setter_fallback", ds[0x6F29C778][3] == "ecx, " + PINS["STRS1"]["minimap_unknown"][0] and ds[0x6F29C77D][3] == "0x6f6fe6d0"
   and ds[0x6F29C76F][3] == "edi, edi" and ds[0x6F29C773][3] == "1" and ds[0x6F29C775][3] == "edi"
   and ds[0x6F29C776][3] == "edx, edx" and ds[0x6F29C784][3] == "ebx, 1",
   "贴图空→FUN_6f6fe6d0(Minimap-Unknown.blp,edi,1) 回退装·ebx=1 记所有权")


def _blob(path):
    r = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True)
    return r.stdout if r.returncode == 0 else None


_b = _blob("docs/evidence/e0322.md") or b""
ck("F1.pv_e0322", "经 `FUN_6f76dbb0`".encode("utf-8") in _b and "Minimap-Unknown.blp".encode("utf-8") in _b
   and "`+0x514`".encode("utf-8") in _b and "`+0x408`".encode("utf-8") in _b, "E-0322③ 语义既档 join")
_b = _blob("docs/evidence/e0316.md") or b""
ck("F1.pv_e0316", "战役专用装载体是另一体 `0x6f76dbb0`".encode("utf-8") in _b, "e0316 沿留行 provenance")
_b = _blob("evidence/raw/out-20261112081450-e0212c-consumers-v30q.json") or b""
ck("F1.pv_raw_c", b'"end": "0x6f76dd55"' in _b and b'"total_bytes": 422' in _b
   and b"ev_7bc5b074eaf07ef5a35aaf56393188b0bbf0767b5d6b974af7890fd9c5a4611f" in _b, "E-0212 raw c Ghidra extent join（ev_7bc5b074）")
_b = _blob("docs/evidence/e0252.md") or b""
ck("F1.pv_e0252", "FUN_6f6e90d0".encode("utf-8") in _b, "E-0252 Map.tga/Preview.tga 派生体 join")
_b = _blob("docs/evidence/e0159.md") or b""
ck("F1.pv_e0159", "FUN_6f1bb290/6f76dd60".encode("utf-8") in _b, "E-0159 .w3f 装载 join")

# ================================================================
# 面② CCampaignMenu [+0x3d4]＝SlidingDoors 帧（Campaign-Fade.mdl 淡入淡出过场精灵）
# ================================================================
ck("F2.vt", u32(VT - 4) == int(PINS["VT"]["col"], 16) and u32(u32(VT - 4)) == 0
   and read_cstr(u32(u32(VT - 4) + 12) + 8) == ".?AVCCampaignMenu@@"
   and [[s, hex(u32(VT + 4 * s))] for s in (3, 21, 30, 55)] == PINS["VT"]["slots"], "CCampaignMenu 主表 COL→TD＋槽 3/21/30/55")
ck("F2.vt_slots", PINS["VT"]["slots"][2][1] == "0x6f2d7c00" and PINS["VT"]["slots"][3][1] == "0x6f2bc760"
   and find_dword_refs(0x6F2BC760) == [(VT + 4 * 55, ".rdata")], "slot30 thunk／slot55 装配体")
ex, sc = get_ext(0x6F2BC760)
ck("F2.slot55_ext", ex == PINS["SLOT55_EXT"] and L(sc)[-1] == PINS["SLOT55_LAST"] and PINS["SLOT55_LAST"][2:] == ["ret", "8"], "slot55 extent·ret 8")
ck("F2.slot55_bind", win(sc, 0x6F2BC7B6, 0x6F2BC7E0) == PINS["SLOT55_BIND"], "SlidingDoors 绑定站窗逐条对拍")
ds5 = dmap(sc)
ck("F2.slot55_st", [ds5[a][3] for a in (0x6F2BC7B8, 0x6F2BC7BD, 0x6F2BC7C2, 0x6F2BC7C4, 0x6F2BC7C8, 0x6F2BC7CB, 0x6F2BC7D5, 0x6F2BC7DC, 0x6F2BC7E0)] == [
   "ecx, 0x6f982e10", "0x6f09ef40", "esi, eax", "esi, esi", "dword ptr [esi + 4]", "ecx, dword ptr [edi + 0x3d4]", "dword ptr [ecx + 4]",
   "dword ptr [eax]", "dword ptr [edi + 0x3d4], esi"]
   and ds5[0x6F2BC7C8][2] == "inc" and ds5[0x6F2BC7D5][2] == "dec" and ds5[0x6F2BC7DC][2] == "call" and ds5[0x6F2BC7BD][3] == "0x6f09ef40",
   "查名→AddRef→旧值 Release→写槽 0x6f2bc7e0")
_b1 = [norm(x, "0x400") for x in PINS["SLOT55_BIND"][2:]]
_b2 = [norm(x, None) for x in PINS["SLOT55_TWIN"][1:]]
ck("F2.slot55_twin", len(PINS["SLOT55_BIND"]) == 16 and len(PINS["SLOT55_TWIN"]) == 15 and _b1 == _b2 and len(_b1) == 14
   and PINS["SLOT55_TWIN"][0][3] == "ecx, 0x6f982e9c" and PINS["SLOT55_TWIN"][-1][3] == "dword ptr [edi + 0x400], esi",
   "引用计数绑定形模板恒等（CampaignBackdrop→+0x400 同模板 14 行·jcc 目标归一；twin 窗内无 xor edx 前导＝其 edx 清零在 0x6f2bc9ac 早于无关存站）")
ck("F2.slot55_census", cx(0x6F2BC760) == [] and [[hex(a), n] for (a, n) in find_dword_refs(0x6F2BC760)] == PINS["SLOT55_DWORD"],
   "slot55 E8/E9 双零＝纯 vt 槽成员")

tb0 = TEXT[3]
tb = DATA[tb0:tb0 + min(TEXT[2], len(DATA) - tb0)]
pat = struct.pack("<I", 0x3D4)
mem_sites = []
imm_sites = []
raw_sites = []
i = 0
n_occ = 0
while True:
    i = tb.find(pat, i)
    if i < 0:
        break
    n_occ += 1
    kend = i + 4
    found = None
    for back in range(1, 13):
        st = i - back
        if st < 0:
            break
        try:
            ins = next(MD.disasm(tb[st:st + 16], TEXT_VA + st))
        except StopIteration:
            continue
        if st + ins.size == kend:
            found = ins
            break
    if found is None:
        raw_sites.append(TEXT_VA + i)
    else:
        is_mem = any(op.type == capstone.x86.X86_OP_MEM and op.mem.disp == 0x3D4 for op in found.operands)
        (mem_sites if is_mem else imm_sites).append((found.address, found.bytes.hex(), found.mnemonic, found.op_str))
    i += 1
ck("F2.disp_total", n_occ == PINS["DISP"]["occ"] == 85 and len(mem_sites) == len(PINS["DISP"]["mem"]) == 70
   and len(imm_sites) == len(PINS["DISP"]["imm"]) == 5 and len(raw_sites) == len(PINS["DISP"]["raw"]) == 10
   and [hex(a) for a in raw_sites] == PINS["DISP"]["raw"], "字节出现 85＝MEM 70＋立即数 5＋无对齐解码 10")
ck("F2.disp_mem", [[hex(a), hx, mn, ops] for (a, hx, mn, ops) in mem_sites] == PINS["DISP"]["mem"], "MEM 站全表逐条对拍")
ck("F2.disp_imm", [[hex(a), mn, ops] for (a, hx, mn, ops) in imm_sites] == PINS["DISP"]["imm"], "立即数伪站五枚")
_dom = []
_domset = set(int(x[0], 16) for x in PINS["DOMAIN"])
for (a, hx, mn, ops) in mem_sites:
    if 0x6F2AB000 <= a < 0x6F2AB400 or 0x6F2BC700 <= a < 0x6F2BCB00 or 0x6F2E2690 <= a < 0x6F2E2720 \
            or 0x6F2CE650 <= a < 0x6F2CEDE0 or 0x6F2EE960 <= a < 0x6F2EE970:
        h = host_of(a)
        _dom.append([hex(a), [hex(x) for x in h[:2]], h[3]])
ck("F2.domain", _dom == PINS["DOMAIN"] and len(_dom) == 10, "CCampaignMenu 域内 +0x3d4 站恰 10（宿主块起点·条数）")
_w = [x for x in PINS["DOMAIN"] if x[0] == "0x6f2bc7e0"]
ck("F2.domain_write", _w == [["0x6f2bc7e0", ["0x6f2bc760", "0x6f2bca53"], 195]]
   and all(mn != "mov" or not ops.startswith("dword ptr [") or a == 0x6F2BC7E0 for (a, hx, mn, ops) in mem_sites if a in _domset),
   "域内唯一写站＝slot55 0x6f2bc7e0")
_r = [x[0] for x in PINS["DOMAIN"] if x[0] != "0x6f2bc7e0"]
ck("F2.domain_reads", _r == ["0x6f2ab350", "0x6f2bc7cb", "0x6f2ce6e4", "0x6f2ce72e", "0x6f2ced1c", "0x6f2ced42", "0x6f2ced5f", "0x6f2e26b0", "0x6f2ee962"],
   "域内读站九枚（析构 1＋slot55 旧值 1＋跟进 1＋case0x13 五枚＋延迟路 1）")
_og = [[hex(a), ops] for (a, hx, mn, ops) in mem_sites if a not in _domset and 0x6F2A0000 <= a < 0x6F300000]
ck("F2.other_glue", _og == PINS["OTHER_GLUE"] and len(_og) == 10, "胶合域内他类同偏站十枚（CMapInfoPane 域 SuggestedPlayersLabel 等）照录")
_st = []
for (a, hx, mn, ops) in mem_sites:
    if mn == "mov" and ops.startswith("dword ptr ["):
        h = host_of(a)
        _st.append([hex(a), ops, [hex(x) for x in h[:2]] if h else None])
ck("F2.stores_all", _st == PINS["STORES_ALL"] and len(_st) == 7, "全 .text 对 +0x3d4 的 mov 写站全表 7")

ex, sc = get_ext(0x6F0A3300)
ck("F2.getter", [ex, L(sc), len(cx(0x6F0A3300))] == PINS["GETTER"] and L(sc) == [
    ["0x6f0a3300", "83b97401000000", "cmp", "dword ptr [ecx + 0x174], 0"], ["0x6f0a3307", "7409", "je", "0x6f0a3312"],
    ["0x6f0a3309", "8b8178010000", "mov", "eax, dword ptr [ecx + 0x178]"], ["0x6f0a330f", "8b00", "mov", "eax, dword ptr [eax]"],
    ["0x6f0a3311", "c3", "ret", ""], ["0x6f0a3312", "33c0", "xor", "eax, eax"], ["0x6f0a3314", "c3", "ret", ""]],
   "FUN_6f0a3300＝帧精灵 getter（[帧+0x174]!=0→*[[帧+0x178]]·无栈参·callers 81）")
ex, sc = get_ext(0x6F2E2690)
ck("F2.follow_ext", ex == PINS["FOLLOW_EXT"] and L(sc) == PINS["FOLLOW_SEQ"], "FUN_6f2e2690 全 SEQ")
df = dmap(sc)
ck("F2.follow_seq2", [df[a][3] for a in (0x6F2E26B0, 0x6F2E26B6, 0x6F2E26BD, 0x6F2E26CB, 0x6F2E26D9, 0x6F2E26E7, 0x6F2E26EF, 0x6F2E26F2, 0x6F2E26F8, 0x6F2E26FF)] == [
   "ecx, dword ptr [esi + 0x3d4]", "dword ptr [ebp - 4], 2", "0x6f0a3300", "0x6f186590", "dword ptr [esi + 0x3d8], eax",
   "0x6f2e5ca0", "0x13", "ecx, [esi + 0x288]", "dword ptr [esp], 0x3a83126f", "0x6f7c0480"]
   and df[0x6F2E26DF][3] == "st(0)" and df[0x6F2E26DF][2] == "fstp" and df[0x6F2E269C][3] == "eax, -3" and df[0x6F2E26AB][3] == "eax, -1"
   and df[0x6F2E26A1][3] == "0x6f2ebca0" and df[0x6F2E2709][3] == "0x6f2ebb80",
   "跟进体：[-3]→FUN_6f2ebca0·[-1]→FUN_6f2ebb80·余＝[+0x3d4] 精灵发序列 {2}·时长弃(fstp st0)·arm 0x13@字面 0.001f")
_v13 = f32(int(PINS["CONSTS"]["imm_013"], 16))
ck("F2.follow_delay", PINS["CONSTS"]["imm_013"] == "0x3a83126f" and abs(_v13 - 0.001) < 1e-6, "0x3a83126f＝0.001f")
ck("F2.follow_census", [[hex(a), k] for (a, k) in cx(0x6F2E2690)] == PINS["FOLLOW_CENSUS"] and len(cx(0x6F2E2690)) == 2
   and find_dword_refs(0x6F2E2690) == [], "E8 恰 2·E9/dword 零")
_fh = [[hex(a), [hex(x) for x in host_of(a)[:2]]] for (a, k) in cx(0x6F2E2690)]
ck("F2.follow_callers", _fh == PINS["FOLLOW_CALLER_HOSTS"] and _fh[0][1][0] == "0x6f2afa40" and _fh[1][1][0] == "0x6f2e37c0",
   "两 caller 宿主＝FUN_6f2afa40 失败路＋slot30 体 FUN_6f2e37c0")
ex, sc = get_ext(0x6F2E37C0)
ck("F2.entry_ext", ex == PINS["ENTRY_EXT"] and L(sc) == PINS["ENTRY_SEQ"], "slot30 体 FUN_6f2e37c0 全 SEQ")
de = dmap(sc)
ck("F2.entry_st", [de[a][3] for a in (0x6F2E37E5, 0x6F2E37FC, 0x6F2E3805)] == ["0x6f2e9640", "0x6f2e9660", "0x6f2e2690"],
   "入场：角层 FUN_6f2e9640→FUN_6f2e9660→尾调跟进体")
ck("F2.entry_census", [[hex(a), k] for (a, k) in cx(0x6F2E37C0)] == PINS["ENTRY_CENSUS"] and cx(0x6F2E37C0) == [(0x6F2D7C00, "E9")],
   "E9 恰 1 {0x6f2d7c00}·E8 零")
ck("F2.thunk30", [raw(0x6F2D7C00, 5).hex(), [[hex(a), k] for (a, k) in cx(0x6F2D7C00)], [[hex(a), n] for (a, n) in find_dword_refs(0x6F2D7C00)]] == PINS["THUNK30"]
   and PINS["THUNK30"][0] == "e9bbbb0000" and PINS["THUNK30"][1] == [] and PINS["THUNK30"][2] == [[hex(VT + 4 * 30), ".rdata"]]
   and 0x6F2D7C00 + 5 + struct.unpack("<i", bytes.fromhex(PINS["THUNK30"][0])[1:])[0] == 0x6F2E37C0,
   "slot30 thunk＝jmp FUN_6f2e37c0·dword 恰 1＝vt slot30")
ex, sc = get_ext(0x6F2CE650)
ck("F2.case13_ext", ex == PINS["CASE13_EXT"], "FUN_6f2ce650 extent/kind/条数")
ck("F2.case13_census", [[hex(a), k] for (a, k) in cx(0x6F2CE650)] == PINS["CASE13_CENSUS"] and cx(0x6F2CE650) == [(0x6F2D1854, "E8")]
   and find_dword_refs(0x6F2CE650) == [], "E8 恰 1 {0x6f2d1854}·E9/dword 零")
ck("F2.case13_caller_host", [hex(x) for x in host_of(0x6F2D1854)[:2]] == PINS["CASE13_CALLER_HOST"] and PINS["CASE13_CALLER_HOST"][0] == "0x6f2d1770"
   and hex(u32(VT + 4 * 3)) == "0x6f2d1770", "caller 宿主＝CCampaignMenu slot3 分派体 FUN_6f2d1770（case 0x13）")
ck("F2.case13_head", win(sc, 0x6F2CE67E, 0x6F2CE69A) == PINS["CASE13_HEAD"], "mode=[+0x3d8] 读头窗")
dc13 = dmap(sc)
ck("F2.case13_mode", [dc13[a][3] for a in (0x6F2CE680, 0x6F2CE686, 0x6F2CE74C, 0x6F2CE755)] == [
   "ebx, dword ptr [edi + 0x3d8]", "ebx, -1", "ebx, -3", "ebx, -2"], "三路门：-1 Back／-3 自定义战役／-2")
ck("F2.case13_back", win(sc, 0x6F2CE6E4, 0x6F2CE747) == PINS["CASE13_BACK"], "Back(-1) 支 [+0x3d4] 站窗逐条对拍")
ck("F2.case13_back_st", [dc13[a][3] for a in (0x6F2CE6E4, 0x6F2CE6EA, 0x6F2CE6F4, 0x6F2CE705, 0x6F2CE70D, 0x6F2CE710, 0x6F2CE729,
                                           0x6F2CE72E, 0x6F2CE734, 0x6F2CE736, 0x6F2CE73B, 0x6F2CE742, 0x6F2CE747)] == [
   "ecx, dword ptr [edi + 0x3d4]", "dword ptr [ebp - 0xd48], 1", "0x6f0a3300", "0x6f186590", "0x15", "dword ptr [ebp - 0xd48]",
   "0x6f7c0480", "ecx, dword ptr [edi + 0x3d4]", "1", "0x6f0a3300", "edx, 0x4000000", "0x6f186d40", "0x6f2cedba"]
   and dc13[0x6F2CE710][2] == "fstp" and dc13[0x6F2CE747][2] == "jmp",
   "Back：序列 {1}→时长→arm 0x15(delay=时长)→旗 0x4000000→jmp 尾")
ck("F2.case13_bg", win(sc, 0x6F2CEA27, 0x6F2CEA6C) == PINS["CASE13_BG1"] and win(sc, 0x6F2CEBA4, 0x6F2CEC79) == PINS["CASE13_BG2"]
   and win(sc, 0x6F2CEC79, 0x6F2CECF3) == PINS["CASE13_BG3"], "3D 背景链三窗逐条对拍")
ck("F2.case13_bg_st", [dc13[a][3] for a in (0x6F2CEA27, 0x6F2CEA3E, 0x6F2CEA5F, 0x6F2CEBA4, 0x6F2CEBB1, 0x6F2CEC79, 0x6F2CEC7F,
                                          0x6F2CEC94, 0x6F2CECA0, 0x6F2CECA9, 0x6F2CECBD, 0x6F2CECD2, 0x6F2CECD9, 0x6F2CECE5, 0x6F2CECF3)] == [
   "0x6f97bb2c", "0x6f950b78", "0x6f324ad0", "ecx, dword ptr [edi + 0x400]", "dword ptr [eax + 0xe8]", "ecx, dword ptr [edi + 0x400]",
   "0x6f0a3300", "dword ptr [ebp - 0xd4c], 0", "0x6f186590", "dword ptr [ebp - 0xd4c], 2", "0x6f186590", "0x6f184f00",
   "0x6f186300", "0x6f186e70", "0x6f186d40"]
   and dc13[0x6F2CEA5F][3] == "0x6f324ad0" and dc13[0x6F2CEBB1][2] == "call",
   "3D 背景＝CampaignBackdrop(+0x400)：Background 键 %s_V%d→模型→vt+0xe8 设模型→其精灵序列 {0}/{2}＋旗")
_bgwin = PINS["CASE13_BG3"]
ck("F2.separation", all("0x3d4" not in x[3] for x in _bgwin) and _bgwin[0][3] == "ecx, dword ptr [edi + 0x400]"
   and sum(1 for x in _bgwin if x[3] == "0x6f0a3300") == 1 and _bgwin[-1][3] == "0x6f186d40",
   "3D 背景段（0x6f2cec79..0x6f2cecf3）零 +0x3d4 引用＝接收者全为 +0x400 精灵（与 SlidingDoors 分立）")
ck("F2.case13_tail", win(sc, 0x6F2CED14, 0x6F2CED91) == PINS["CASE13_TAIL"], "进任务尾段 [+0x3d4] 站窗逐条对拍")
ck("F2.case13_tail_st", [dc13[a][3] for a in (0x6F2CED1C, 0x6F2CED22, 0x6F2CED2C, 0x6F2CED3D, 0x6F2CED42, 0x6F2CED4E, 0x6F2CED5A,
                                            0x6F2CED5F, 0x6F2CED67, 0x6F2CED73, 0x6F2CED83, 0x6F2CED91)] == [
   "ecx, dword ptr [edi + 0x3d4]", "dword ptr [ebp - 0xd50], 1", "0x6f0a3300", "0x6f186590", "ecx, dword ptr [edi + 0x3d4]",
   "0x6f0a3300", "0x6f186e70", "ecx, dword ptr [edi + 0x3d4]", "0x6f0a3300", "0x6f186d40", "0x14", "0x6f7c0480"],
   "进任务：序列 {1}→时长→FUN_6f186e70(1)→旗 0x4000000→arm 0x14(delay=时长)")
ex, sc = get_ext(0x6F2EE7A0)
ck("F2.delay_ext", ex == PINS["DELAY_EXT"] and any(int(a, 16) == 0x6F2EE962 for (a, hx, mn, ops) in sc) == PINS["DELAY_HAS_SITE"] == True,
   "延迟路真入口 FUN_6f2ee7a0 extent·含 0x6f2ee962")
ck("F2.delay_win", win(sc, 0x6F2EE962, 0x6F2EE9B2) == PINS["DELAY_WIN"], "延迟路 [+0x3d4] 站窗逐条对拍")
dl = dmap(sc)
ck("F2.delay_st", [dl[a][3] for a in (0x6F2EE962, 0x6F2EE968, 0x6F2EE972, 0x6F2EE983, 0x6F2EE988, 0x6F2EE991, 0x6F2EE9A2, 0x6F2EE9AD)] == [
   "ecx, dword ptr [esi + 0x3d4]", "dword ptr [ebp - 0x76c], 0", "0x6f0a3300", "0x6f186590", "dword ptr [0x6f95179c]", "0x13",
   "ecx, [esi + 0x288]", "0x6f7c0480"] and dl[0x6F2EE988][2] == "fadd",
   "延迟路：序列 {0}→时长+0.2f→arm 0x13")
ck("F2.delay_const", u32(0x6F95179C) == int(PINS["CONSTS"]["plus_013"][1], 16) and abs(f32(u32(0x6F95179C)) - 0.2) < 1e-6, "[0x6f95179c]＝0.2f")
ck("F2.delay_census", [[hex(a), k] for (a, k) in cx(0x6F2EE7A0)] == PINS["DELAY_CENSUS"], "延迟路调用面")
ex, sc = get_ext(0x6F2AB2E0)
ck("F2.dtor_ext", ex == PINS["DTOR_EXT"] and win(sc, 0x6F2AB309, 0x6F2AB367) == PINS["DTOR_WIN"], "析构体 extent＋释放窗逐条对拍")
dt = dmap(sc)
ck("F2.dtor_st", dt[0x6F2AB309][3] == "dword ptr [esi], 0x6f982ca0" and dt[0x6F2AB350][3] == "ecx, dword ptr [esi + 0x3d4]"
   and dt[0x6F2AB35E][2] == "dec" and dt[0x6F2AB365][3] == "dword ptr [eax]",
   "CCampaignMenu 析构（vt 回写主表）Release [+0x3d4]")
ck("F2.dtor_census", [[hex(a), k] for (a, k) in cx(0x6F2AB2E0)] == PINS["DTOR_CENSUS"] and [hex(x) for x in host_of(0x6F2ADD86)[:2]] == PINS["DTOR_CALLER_HOST"],
   "析构体 E8 恰 1（scalar deleting dtor 宿主）")
ck("F2.strings", read_cstr(0x6F982E10) == "SlidingDoors" and read_cstr(0x6F982E9C) == "CampaignBackdrop" and read_cstr(0x6F97BB2C) == "Background"
   and read_cstr(0x6F950B78) == "%s_V%d" and PINS["STRS2"]["SlidingDoors"][1] == "SlidingDoors", "帧名/键名串实读")

# ---- 资源面：生效 FDF＋Campaign-Fade.mdx ----
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("e166", os.path.join(HERE, "probe_e0166_bind55.py"))
e166 = importlib.util.module_from_spec(spec)
sys.modules["e166"] = e166
spec.loader.exec_module(e166)
from probe_e0042_uidref import Mpq  # noqa

TABLES = e166.explode_tables()
ARCHS = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
FDF = "UI" + chr(92) + "FrameDef" + chr(92) + "Glue" + chr(92) + "CampaignMenu.fdf"
MDL = "UI" + chr(92) + "Glues" + chr(92) + "SinglePlayer" + chr(92) + "Campaign-Fade" + chr(92) + "Campaign-Fade.mdl"
MDX = "UI" + chr(92) + "Glues" + chr(92) + "SinglePlayer" + chr(92) + "Campaign-Fade" + chr(92) + "Campaign-Fade.mdx"


def mpq_info(name):
    res = []
    for a in ARCHS:
        m = Mpq(os.path.join("testdata/WarcraftIIIFrozenThrone", a))
        bi = m.find(name)
        res.append([a, None if bi is None else [bi] + list(struct.unpack_from("<II", m.bb, bi * 16 + 8))])
    return res


def read_base_fdf():
    m = Mpq(os.path.join("testdata/WarcraftIIIFrozenThrone", "war3.mpq"))
    bi = m.find(FDF)
    off, d4, d8, fl = struct.unpack_from("<4I", m.bb, bi * 16)
    key = m.c.hash_string("CampaignMenu.fdf".encode("ascii"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    m.f.seek(off)
    rawb = bytearray(m.f.read(d4))
    n = (d8 + m.sector - 1) // m.sector
    tbl = rawb[: 4 * (n + 1)]
    if fl & 0x10000:
        m.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    o2 = bytearray()
    for k in range(n):
        data = bytearray(rawb[table[k]: table[k + 1]])
        if fl & 0x10000:
            m.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        if data[0] == 0x02:
            o2 += zlib.decompress(bytes(data[1:]))
        elif data[0] == 0x08:
            d = e166.ex.Explode(TABLES, bytes(data[1:]))
            d.buf = data[3]
            d.avail = 0
            o2 += d.decode()
        else:
            o2 += data
    return [bi, d8, fl], bytes(o2)


arch, blob = e166.read_effective("testdata/WarcraftIIIFrozenThrone", FDF, TABLES)
ck("F2.fdf_eff", [arch, len(blob), hashlib.sha256(blob).hexdigest()] == PINS["ASSET"]["fdf_eff"] and len(blob) == 3040,
   "生效 CampaignMenu.fdf（War3xLocal.mpq 3040B）")
_lines = [l.strip() for l in blob.decode("utf-8", "replace").splitlines()]
_i1 = _lines.index('Frame "SPRITE" "SlidingDoors" {')
_i2 = _lines.index('Frame "SPRITE" "CampaignBackdrop" {')
ck("F2.fdf_sliding", _lines[_i1:_i1 + 4] == PINS["ASSET"]["fdf_eff_sliding"]
   and PINS["ASSET"]["fdf_eff_sliding"][1] == 'BackgroundArt "' + MDL + '",'
   and PINS["ASSET"]["fdf_eff_sliding"][2] == "SetAllPoints,",
   "SlidingDoors＝SPRITE 帧·BackgroundArt Campaign-Fade.mdl·SetAllPoints")
ck("F2.fdf_backdrop", _lines[_i2:_i2 + 3] == PINS["ASSET"]["fdf_eff_backdrop"] and PINS["ASSET"]["fdf_eff_backdrop"][1] == "SetAllPoints,",
   "CampaignBackdrop＝SPRITE 帧·FDF 无模型（运行期设）")
info, base_fdf = read_base_fdf()
_blines = [l.strip() for l in base_fdf.decode("utf-8", "replace").splitlines()]
_j1 = _blines.index('Frame "SPRITE" "SlidingDoors" {')
_j2 = _blines.index('Frame "SPRITE" "CampaignBackdrop" {')
ck("F2.fdf_base", info == PINS["ASSET"]["fdf_base_info"] and [len(base_fdf), hashlib.sha256(base_fdf).hexdigest()] == PINS["ASSET"]["fdf_base"]
   and _blines[_j1:_j1 + 4] == PINS["ASSET"]["fdf_base_sliding"] and _blines[_j2:_j2 + 3] == PINS["ASSET"]["fdf_base_backdrop"]
   and PINS["ASSET"]["fdf_base_sliding"] == PINS["ASSET"]["fdf_eff_sliding"] and len(base_fdf) == 16778,
   "基档 war3.mpq 16778B 两帧声明逐行恒等")
ck("F2.asset_mdl", mpq_info(MDL) == PINS["ASSET"]["mdl_chain"] and all(x[1] is None for x in PINS["ASSET"]["mdl_chain"]), "Campaign-Fade.mdl 四档全缺（引擎 .mdl 名→.mdx 资产）")
ck("F2.asset_mdx", mpq_info(MDX) == PINS["ASSET"]["mdx_chain"] and PINS["ASSET"]["mdx_chain"][0][0] == "War3Patch.mpq"
   and PINS["ASSET"]["mdx_chain"][0][1][1] == 1752 and PINS["ASSET"]["mdx_chain"][1][1] is None, "Campaign-Fade.mdx 生效＝War3Patch.mpq 1752B")
arch2, mdx = e166.read_effective("testdata/WarcraftIIIFrozenThrone", MDX, TABLES)
ck("F2.mdx_eff", [arch2, len(mdx), hashlib.sha256(mdx).hexdigest()] == PINS["ASSET"]["mdx_eff"] and mdx[:4] == b"MDLX", "生效 MDX sha256")
_seq = []
_chunks = []
_p = 4
while _p + 8 <= len(mdx):
    _tag = mdx[_p:_p + 4]
    _size = struct.unpack_from("<I", mdx, _p + 4)[0]
    _chunks.append([_tag.decode("ascii"), _size])
    if _tag == b"SEQS":
        for k in range(_size // 132):
            r = mdx[_p + 8 + 132 * k: _p + 8 + 132 * (k + 1)]
            _seq.append([k, r[:80].split(bytes(1))[0].decode("ascii")] + list(struct.unpack_from("<II", r, 80)))
    _p += 8 + _size
ck("F2.mdx_seqs", _chunks == PINS["ASSET"]["mdx_chunks"] and _seq == PINS["ASSET"]["mdx_seqs"] and len(_seq) == 3
   and PINS["ASSET"]["mdx_chunks"][2] == ["SEQS", 396] and [s[0] for s in _seq] == [0, 1, 2],
   "SEQS 恰 3 条（序号 0/1/2＝代码所用 {0}{1}{2}）·记录 132B")
ck("F2.mdx_dur", all(s[3] > s[2] for s in _seq) and [s[3] - s[2] for s in _seq] == [s[3] - s[2] for s in PINS["ASSET"]["mdx_seqs"]],
   "序列区间 ms 实读（end>start）")

_b = _blob("docs/evidence/e0243.md") or b""
ck("F2.pv_e0243", "SlidingDoors→+0x3d4".encode("utf-8") in _b, "E-0243 绑定表 join")
_b = _blob("docs/evidence/e0306.md") or b""
ck("F2.pv_e0306", "启战役 3D 场景精灵 `[+0x3d4]`".encode("utf-8") in _b and "Back 另对 `[+0x3d4]` 发 `{1}`".encode("utf-8") in _b, "E-0306 屏 7 两行 join")
_b = _blob("docs/evidence/e0149.md") or b""
ck("F2.pv_e0149", "FUN_6f2e2690=切屏跟进".encode("utf-8") in _b, "E-0149④ 跟进体 join")
_b = _blob("docs/evidence/e0270.md") or b""
ck("F2.pv_e0270", "Campaign(7) 3D 场景精灵 `[+0x3d4]` 尚未在 `menuflow` 装配".encode("utf-8") in _b, "e0270 消费注记二沿留行 provenance")
_b = _blob("evidence/summaries/e0332-unitanim-static.txt") or b""
ck("F2.pv_e0332", "0x6f2cece5／0x6f2ced5a".encode("utf-8") in _b, "E-0332 旗写方两站 join（摘要件）")
_b = _blob("docs/evidence/e0328.md") or b""
ck("F2.pv_e0328", "CCampaignMenu::slot55".encode("utf-8") in _b, "E-0328 R569 slot55 join")
_b = _blob("crates/war3/src/menuflow/runtime/timers.rs") or b""
ck("F2.pv_timers", "3D 场景精灵".encode("utf-8") in _b and "尚未在 `menuflow` 装配".encode("utf-8") in _b, "timers.rs 沿留注记 join")
_b = _blob("docs/evidence/e0322.md") or b""
ck("F2.pv_e0322", "NightElfBackdrop_V1".encode("utf-8") in _b and "`%s_V%d`".encode("utf-8") in _b, "E-0322② 3D 背景路径 join")


# ============ 摘要 ============
def build_summary():
    A = []
    A.append("# MENU-CAMPLOAD-EV 摘要（glue 台账 menu R513·零桥 capstone PE 直读·机械生成）")
    A.append("# 源数据：Game.dll sha256=" + SHA)
    A.append("# 面：①战役装载体 FUN_6f76dbb0 own-body＋调用面＋产物域 ②Campaign 屏 [+0x3d4] 槽身份/写方/装配时机/读方谱＋与 3D 背景链关系")
    A.append("")
    A.append("== ① FUN_6f76dbb0＝CustomCampaign（屏 6）.w3f 小地图预览贴图装载体（e0316 余沿留「战役装载体」闭合） ==")
    A.append("  [0x6f76dbb0,0x6f76dd56) ret_cc10 126 条 422B 全 SEQ 钉（head 55 8b ec·SEH 0x6f934779）＝Ghidra 在库 extent [0x6f76dbb0,0x6f76dd55) 422B（E-0212 raw c ev_7bc5b074）互证")
    A.append("  签名 (path@ecx, out_tex@edx)→bool：门序＝path 空指针/空串→0｜FUN_6f76ecd0(path) (重)开档返 0→0｜局部记录 ctx=[ebp-0x768] ctor 尾 FUN_6f1bb290｜FUN_6f76dd60(path,&ctx) 解析返 0→0｜minimap_path(ctx+0x514) 空→0｜flags(ctx+0x408)&4 分支")
    A.append("  flags&4 置（嵌套地图档）：Storm!Ordinal_293([档ctx+4],&minimap_path,0x11,4,&h) 失败→0｜旧全局预览对象 [0x6fbee004] 析构 FUN_6f6ea980＋Ordinal_403 delete 清零｜new 0x20(Ordinal_401)→ctor FUN_6f6e90d0(obj,war3map,1)（E-0252 Map.tga/Preview.tga 派生）→存全局→贴图=FUN_6f6eeca0(obj,1)（内层对象 FUN_6f04f200 引用增）｜h 非空→Ordinal_252 关闭")
    A.append("  flags&4 清（直装贴图）：贴图=FUN_6f6fe6d0(&minimap_path,0,0,1)")
    A.append("  出口：out 非空→*out=贴图；返=(贴图!=0)；尾＝局部记录析构（FUN_6f1bbd70 地图表·[ctx+0x740] 按钮数组·标签 .?AUCampaignScreenButton@@）")
    A.append("  产物域：全局槽 0x6fbee004＝战役小地图预览对象（{+0 内层贴图,+0x18 CImVector}）·记录缓存 0x6fbee008（FUN_6f76a510 查/FUN_6f769910 入）·档上下文 getter FUN_6f770f50=[0x6fbee150]")
    A.append("  调用面：census E8 恰 1 {0x6f2dbacf}·E9/dword 零＝CustomCampaign case 2 填充体 FUN_6f2db540 专用（path=[ebp-0xa94]→out=[ebp-0xa90]→[edi+0x348] MinimapImage setter FUN_6f29c760·空贴图回退 UI Minimap-Unknown.blp）")
    A.append("  Storm 导入桩（IAT 实读）：0x6f12060a=Ordinal_293·0x6f1205f8=Ordinal_266·0x6f1205da=Ordinal_252·0x6f1205ce=Ordinal_403·0x6f120628=Ordinal_401·0x6f120682=Ordinal_509·0x6f819190=Ordinal_275")
    A.append("")
    A.append("== ② CCampaignMenu [+0x3d4]＝SlidingDoors 帧＝Campaign-Fade.mdl 淡入淡出过场精灵（e0270 余沿留闭合·命名勘正候选） ==")
    A.append("  槽身份：生效 CampaignMenu.fdf（War3xLocal.mpq 3040B·基档 war3.mpq 16778B 两帧声明逐行恒等）＝Frame SPRITE SlidingDoors·BackgroundArt UI Glues SinglePlayer Campaign-Fade Campaign-Fade.mdl·SetAllPoints；资产＝Campaign-Fade.mdx 生效 War3Patch.mpq 1752B（.mdl 四档全缺）")
    A.append("  写方（唯一）：slot55 FUN_6f2bc760 0x6f2bc7e0 mov [edi+0x3d4],esi＝查名 0x6f09ef40(SlidingDoors)→AddRef→旧值 Release 的引用计数绑定形（与 CampaignBackdrop→+0x400 0x6f2bc9dc 模板恒等）；全 .text disp32 0x3d4 字节出现 85＝MEM 70＋立即数 5＋无对齐解码 10")
    A.append("  读方（域内九枚·析构 0x6f2ab350 Release 外全经帧精灵 getter FUN_6f0a3300＝*[[帧+0x178]]）：跟进体 FUN_6f2e2690 0x6f2e26b0｜case0x13 体 FUN_6f2ce650 {0x6f2ce6e4/0x6f2ce72e/0x6f2ced1c/0x6f2ced42/0x6f2ced5f}｜延迟路 FUN_6f2ee7a0 0x6f2ee962")
    A.append("  装配时机/序列：入场 slot30 thunk 0x6f2d7c00→FUN_6f2e37c0→尾调 FUN_6f2e2690＝序列 {2}·时长弃(fstp st0)·arm 0x13@字面 0.001f（0x3a83126f）｜Back(-1)＝序列 {1}→arm 0x15 delay=时长({1})→旗 0x4000000｜进任务尾＝序列 {1}→FUN_6f186e70(1)→旗 0x4000000→arm 0x14 delay=时长({1})｜延迟路＝序列 {0}→时长+0.2f→arm 0x13")
    A.append("  与 3D 背景链关系（分立定谳）：3D 背景＝CampaignBackdrop(+0x400) 帧——Background 键经 %s_V%d→FUN_6f324ad0 得模型→0x6f2cebb1 经 vt+0xe8 设模型→0x6f2cec7f 取其精灵→序列 {0}/{2}＋FUN_6f186e70/FUN_6f186d40 旗（0x6f2cece5/0x6f2cecf3 接收者＝+0x400 精灵·该段零 +0x3d4 引用）")
    A.append("  ⇒ E-0270 消费注记二「Campaign 3D 场景精灵 [+0x3d4]」命名勘正候选：[+0x3d4]＝淡入淡出过场精灵（Campaign-Fade.mdl）；(7,0x15)/(7,0x14) delay＝Campaign-Fade 序列 {1} 时长（非角层 Birth）；(7,0x13) 入场跟进站＝字面 0.001f、延迟路站＝时长({0})+0.2f")
    sq = PINS["ASSET"]["mdx_seqs"]
    A.append("  Campaign-Fade.mdx SEQS：" + "｜".join("{%d}=%s [%s,%s]ms" % (s[0], s[1], s[2], s[3]) for s in sq))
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
