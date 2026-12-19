# probe_battle_carry14_ev.py -- BATTLE-CARRY15-EV（battle 台账 R553）零桥 capstone PE 直读取证探针
#   件名沿 battle carry 探针谱下一号（carry13b 之后＝carry14）；窗名＝CARRY15（R552 沿留移交主面）。
#   面：R552 沿留①0x6f5dd920 own-body（真界 208B/81＝线性 walk 328B 缝合假界勘正＋无缝邻体 FUN_6f5dd9f0 120B/44 新登记）
#     ③FUN_6f47fb50 555B/172 SEH 帧 SEQ＋FUN_6f476cc0 699B/234 SEQ＋XH caller 两站宿主 containment
#     ⑦FUN_6f8a58c0 491B/140 own-body（T6 宿主）＋枚举回调 FUN_6f8a5ab0 330B/116
#     余力④0x6f673b30 244B/76（＝任务栈弹出体·伪码既档 E-0258 job f 复钉＋串锚）＋0x6f660a00 39B/11
#     ⑥枚举回调体 FUN_6f88eae0 37B/9＋FUN_6f89ac30 53B/21（FUN_6f8a5e90＝e0250:1653 既档引用即闭）
#     ②五订单 id imm32 站 38 处宿主 containment＋订单分派器（CUnit vt+0xc 槽 FUN_6f672d60）选择子/跳转表机器解码
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 .local/battle-carry15-ev/build_probe15.py 机械产出·SEQ 零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry14_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry14-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, cond, detail))
    if not cond:
        FAILS.append((name, detail))


DATA = open(GAME_DLL, "rb").read()
sha = hashlib.sha256(DATA).hexdigest()
ck("P0.game_dll_sha256", sha == EXPECT_SHA256, sha)

_e = struct.unpack_from("<I", DATA, 0x3C)[0]
_nsec = struct.unpack_from("<H", DATA, _e + 6)[0]
_optsz = struct.unpack_from("<H", DATA, _e + 20)[0]
_base = struct.unpack_from("<I", DATA, _e + 24 + 28)[0]
_tbl = _e + 24 + _optsz
SECS = []
for _i in range(_nsec):
    _s = DATA[_tbl + 40 * _i: _tbl + 40 * (_i + 1)]
    SECS.append((_s[0:8].rstrip(bytes.fromhex("00")).decode("ascii", "replace"), _base + struct.unpack_from("<I", _s, 12)[0],
                 struct.unpack_from("<I", _s, 8)[0], struct.unpack_from("<I", _s, 20)[0], struct.unpack_from("<I", _s, 16)[0]))
TEXT = [_s for _s in SECS if _s[0] == ".text"][0]
TEXT_VA = TEXT[1]


def va2off(va):
    for _n, _sva, _vsize, _r0, _rsize in SECS:
        if _sva <= va < _sva + min(_vsize, _rsize):
            return _r0 + (va - _sva)
    return None


def raw(va, n):
    _off = va2off(va)
    return None if _off is None else DATA[_off:_off + n]


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


def decomp(va, n):
    _off = va2off(va)
    return [(hex(_i.address), _i.bytes.hex(), _i.mnemonic, _i.op_str) for _i in MD.disasm(DATA[_off:_off + n], va)]


def census(target):
    _tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    _st = []
    for _op in (b"\xe8", b"\xe9"):
        _i = 0
        while True:
            _i = _tb.find(_op, _i)
            if _i < 0:
                break
            if TEXT_VA + _i + 5 + struct.unpack_from("<i", _tb, _i + 1)[0] == target:
                _st.append((TEXT_VA + _i, "E8" if _op == b"\xe8" else "E9"))
            _i += 1
    _dws = []
    for _n, _sva, _vsize, _r0, _rsize in SECS:
        if _r0 == 0 or _rsize == 0:
            continue
        _blob = DATA[_r0:_r0 + _rsize]
        _j = 0
        _tgt = struct.pack("<I", target)
        while True:
            _j = _blob.find(_tgt, _j)
            if _j < 0:
                break
            _dws.append((_sva + _j, _n))
            _j += 1
    return _st, _dws


def pin(name, addr, hx, note=""):
    ck(name, raw(addr, len(hx) // 2).hex() == hx, note)


def ends_at(seq, end):
    return bool(seq) and int(seq[-1][0], 16) + len(seq[-1][1]) // 2 == end


def on_boundary(seq, x):
    return any(int(_a, 16) <= x < int(_a, 16) + len(_h) // 2 for (_a, _h, _m, _o) in seq)

# ============ 体表（entry, end, cnt, sha, tail_cc, tail_next, pre_cc, pre_next） ============
BODIES = {
    "A1": (0x6F5DD920, 0x6F5DD9F0, 81, "111063353d8209da565d9bece27651a0fd89c1d61237fecec1a2fb740c7ed48e", 0, "568bf2", 13, "33c0c3"),
    "A2": (0x6F5DD9F0, 0x6F5DDA68, 44, "cfe3f8e5fe6660396fd36fbe69a7e5632317e8dc2566fbbf84ba60806594ec78", 8, "558bec", 0, "c20800"),
    "B": (0x6F47FB50, 0x6F47FD7B, 172, "304b188cef6e75a17c5fe9fd164d35c536be372aea53efa7d985cb73410db1e9", 5, "558bec", 4, "bcffc3"),
    "C": (0x6F476CC0, 0x6F476F7B, 234, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3", 5, "558bec", 14, "c20400"),
    "D": (0x6F8A58C0, 0x6F8A5AAB, 140, "7df4168b59b9b96fd87249331eef444983dac1c6526cd95f643508559bd7b035", 5, "558bec", 0, "005ec3"),
    "CB": (0x6F8A5AB0, 0x6F8A5BFA, 116, "7c0fd2bfa84fae5787e90e0328714b6f2f8a88b2f1964ae6006d7c94e1155c35", 6, "c70560", 5, "e55dc3"),
    "CB3": (0x6F88EAE0, 0x6F88EB05, 9, "b726ea728b285fda869976e16de89582c35a7d4639879396bf3125e450db0a42", 11, "558bec", 0, "33c0c3"),
    "CB5": (0x6F89AC30, 0x6F89AC65, 21, "a4a8170f93e7eb3d28b9ce043dd885bede2a194359d3d04cbae8007b5374df4e", 11, "8b4120", 9, "887aff"),
    "E1": (0x6F673B30, 0x6F673C24, 76, "64ac7fbcb49c5e9524ceef9c32584e8fba8df9a83ac3866338950d1cdf8b6282", 12, "558bec", 1, "c20400"),
    "E2": (0x6F660A00, 0x6F660A27, 11, "5aa58c6fac1ec6367c5e6c6dd2753842540e3658e2435e5948c1e8e0bb7f561e", 9, "558bec", 4, "fdffff"),
    "CB7": (0x6F8A5E90, 0x6F8A5F34, 60, "1527c61eee234809458742b89963fc27a8c5889f6747c2c116f280c11b57b8ca", 12, "558bec", 2, "005ec3"),
    "XH": (0x6F479A60, 0x6F479AED, 46, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160", 3, "816120", 8, "ffffc3"),
}
# ============ SEQ 期望表（生成器机械注入） ============
SEQ_A1 = [
    ("0x6f5dd920", "55", "push", "ebp"),
    ("0x6f5dd921", "8bec", "mov", "ebp, esp"),
    ("0x6f5dd923", "53", "push", "ebx"),
    ("0x6f5dd924", "57", "push", "edi"),
    ("0x6f5dd925", "8bf9", "mov", "edi, ecx"),
    ("0x6f5dd927", "8b5f30", "mov", "ebx, dword ptr [edi + 0x30]"),
    ("0x6f5dd92a", "85db", "test", "ebx, ebx"),
    ("0x6f5dd92c", "7507", "jne", "0x6f5dd935"),
    ("0x6f5dd92e", "e8adb1a5ff", "call", "0x6f038ae0"),
    ("0x6f5dd933", "8bd8", "mov", "ebx, eax"),
    ("0x6f5dd935", "837f7c00", "cmp", "dword ptr [edi + 0x7c], 0"),
    ("0x6f5dd939", "7e08", "jle", "0x6f5dd943"),
    ("0x6f5dd93b", "5f", "pop", "edi"),
    ("0x6f5dd93c", "33c0", "xor", "eax, eax"),
    ("0x6f5dd93e", "5b", "pop", "ebx"),
    ("0x6f5dd93f", "5d", "pop", "ebp"),
    ("0x6f5dd940", "c20800", "ret", "8"),
    ("0x6f5dd943", "837d0800", "cmp", "dword ptr [ebp + 8], 0"),
    ("0x6f5dd947", "7409", "je", "0x6f5dd952"),
    ("0x6f5dd949", "f7472000020000", "test", "dword ptr [edi + 0x20], 0x200"),
    ("0x6f5dd950", "75e9", "jne", "0x6f5dd93b"),
    ("0x6f5dd952", "33c0", "xor", "eax, eax"),
    ("0x6f5dd954", "39473c", "cmp", "dword ptr [edi + 0x3c], eax"),
    ("0x6f5dd957", "0f9fc0", "setg", "al"),
    ("0x6f5dd95a", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("0x6f5dd95e", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f5dd961", "7504", "jne", "0x6f5dd967"),
    ("0x6f5dd963", "85c0", "test", "eax, eax"),
    ("0x6f5dd965", "747e", "je", "0x6f5dd9e5"),
    ("0x6f5dd967", "56", "push", "esi"),
    ("0x6f5dd968", "6a01", "push", "1"),
    ("0x6f5dd96a", "6a01", "push", "1"),
    ("0x6f5dd96c", "6a00", "push", "0"),
    ("0x6f5dd96e", "6a00", "push", "0"),
    ("0x6f5dd970", "686c735542", "push", "0x4255736c"),
    ("0x6f5dd975", "8bcb", "mov", "ecx, ebx"),
    ("0x6f5dd977", "e8c41ae9ff", "call", "0x6f46f440"),
    ("0x6f5dd97c", "6a01", "push", "1"),
    ("0x6f5dd97e", "6a01", "push", "1"),
    ("0x6f5dd980", "6a00", "push", "0"),
    ("0x6f5dd982", "6a01", "push", "1"),
    ("0x6f5dd984", "8bf0", "mov", "esi, eax"),
    ("0x6f5dd986", "e8a5a1f1ff", "call", "0x6f4f7b30"),
    ("0x6f5dd98b", "50", "push", "eax"),
    ("0x6f5dd98c", "8bcb", "mov", "ecx, ebx"),
    ("0x6f5dd98e", "e8ad1ae9ff", "call", "0x6f46f440"),
    ("0x6f5dd993", "85f6", "test", "esi, esi"),
    ("0x6f5dd995", "5e", "pop", "esi"),
    ("0x6f5dd996", "750e", "jne", "0x6f5dd9a6"),
    ("0x6f5dd998", "85c0", "test", "eax, eax"),
    ("0x6f5dd99a", "7406", "je", "0x6f5dd9a2"),
    ("0x6f5dd99c", "f6402080", "test", "byte ptr [eax + 0x20], 0x80"),
    ("0x6f5dd9a0", "7504", "jne", "0x6f5dd9a6"),
    ("0x6f5dd9a2", "33c9", "xor", "ecx, ecx"),
    ("0x6f5dd9a4", "eb05", "jmp", "0x6f5dd9ab"),
    ("0x6f5dd9a6", "b901000000", "mov", "ecx, 1"),
    ("0x6f5dd9ab", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("0x6f5dd9af", "7404", "je", "0x6f5dd9b5"),
    ("0x6f5dd9b1", "85c9", "test", "ecx, ecx"),
    ("0x6f5dd9b3", "7586", "jne", "0x6f5dd93b"),
    ("0x6f5dd9b5", "837d0800", "cmp", "dword ptr [ebp + 8], 0"),
    ("0x6f5dd9b9", "742a", "je", "0x6f5dd9e5"),
    ("0x6f5dd9bb", "8b473c", "mov", "eax, dword ptr [edi + 0x3c]"),
    ("0x6f5dd9be", "85c9", "test", "ecx, ecx"),
    ("0x6f5dd9c0", "7401", "je", "0x6f5dd9c3"),
    ("0x6f5dd9c2", "48", "dec", "eax"),
    ("0x6f5dd9c3", "8b4b5c", "mov", "ecx, dword ptr [ebx + 0x5c]"),
    ("0x6f5dd9c6", "f7c100001000", "test", "ecx, 0x100000"),
    ("0x6f5dd9cc", "750e", "jne", "0x6f5dd9dc"),
    ("0x6f5dd9ce", "837b5400", "cmp", "dword ptr [ebx + 0x54], 0"),
    ("0x6f5dd9d2", "7f08", "jg", "0x6f5dd9dc"),
    ("0x6f5dd9d4", "f7c100002000", "test", "ecx, 0x200000"),
    ("0x6f5dd9da", "7401", "je", "0x6f5dd9dd"),
    ("0x6f5dd9dc", "48", "dec", "eax"),
    ("0x6f5dd9dd", "85c0", "test", "eax, eax"),
    ("0x6f5dd9df", "0f8f56ffffff", "jg", "0x6f5dd93b"),
    ("0x6f5dd9e5", "5f", "pop", "edi"),
    ("0x6f5dd9e6", "b801000000", "mov", "eax, 1"),
    ("0x6f5dd9eb", "5b", "pop", "ebx"),
    ("0x6f5dd9ec", "5d", "pop", "ebp"),
    ("0x6f5dd9ed", "c20800", "ret", "8"),
]
SEQ_A2 = [
    ("0x6f5dd9f0", "56", "push", "esi"),
    ("0x6f5dd9f1", "8bf2", "mov", "esi, edx"),
    ("0x6f5dd9f3", "57", "push", "edi"),
    ("0x6f5dd9f4", "8bf9", "mov", "edi, ecx"),
    ("0x6f5dd9f6", "85f6", "test", "esi, esi"),
    ("0x6f5dd9f8", "7505", "jne", "0x6f5dd9ff"),
    ("0x6f5dd9fa", "5f", "pop", "edi"),
    ("0x6f5dd9fb", "33c0", "xor", "eax, eax"),
    ("0x6f5dd9fd", "5e", "pop", "esi"),
    ("0x6f5dd9fe", "c3", "ret", ""),
    ("0x6f5dd9ff", "f7864802000000040000", "test", "dword ptr [esi + 0x248], 0x400"),
    ("0x6f5dda09", "75ef", "jne", "0x6f5dd9fa"),
    ("0x6f5dda0b", "f7465c00000008", "test", "dword ptr [esi + 0x5c], 0x8000000"),
    ("0x6f5dda12", "75e6", "jne", "0x6f5dd9fa"),
    ("0x6f5dda14", "83beec01000000", "cmp", "dword ptr [esi + 0x1ec], 0"),
    ("0x6f5dda1b", "74dd", "je", "0x6f5dd9fa"),
    ("0x6f5dda1d", "8bce", "mov", "ecx, esi"),
    ("0x6f5dda1f", "e86cae0800", "call", "0x6f668890"),
    ("0x6f5dda24", "8d8800010000", "lea", "ecx, [eax + 0x100]"),
    ("0x6f5dda2a", "e831bea5ff", "call", "0x6f039860"),
    ("0x6f5dda2f", "85c0", "test", "eax, eax"),
    ("0x6f5dda31", "75c7", "jne", "0x6f5dd9fa"),
    ("0x6f5dda33", "56", "push", "esi"),
    ("0x6f5dda34", "8bcf", "mov", "ecx, edi"),
    ("0x6f5dda36", "e8f50b0900", "call", "0x6f66e630"),
    ("0x6f5dda3b", "85c0", "test", "eax, eax"),
    ("0x6f5dda3d", "75bb", "jne", "0x6f5dd9fa"),
    ("0x6f5dda3f", "6a01", "push", "1"),
    ("0x6f5dda41", "6a01", "push", "1"),
    ("0x6f5dda43", "50", "push", "eax"),
    ("0x6f5dda44", "50", "push", "eax"),
    ("0x6f5dda45", "6870727741", "push", "0x41777270"),
    ("0x6f5dda4a", "8bce", "mov", "ecx, esi"),
    ("0x6f5dda4c", "e8ef19e9ff", "call", "0x6f46f440"),
    ("0x6f5dda51", "85c0", "test", "eax, eax"),
    ("0x6f5dda53", "740b", "je", "0x6f5dda60"),
    ("0x6f5dda55", "8bc8", "mov", "ecx, eax"),
    ("0x6f5dda57", "e80407e4ff", "call", "0x6f41e160"),
    ("0x6f5dda5c", "85c0", "test", "eax, eax"),
    ("0x6f5dda5e", "759a", "jne", "0x6f5dd9fa"),
    ("0x6f5dda60", "5f", "pop", "edi"),
    ("0x6f5dda61", "b801000000", "mov", "eax, 1"),
    ("0x6f5dda66", "5e", "pop", "esi"),
    ("0x6f5dda67", "c3", "ret", ""),
]
SEQ_B = [
    ("0x6f47fb50", "55", "push", "ebp"),
    ("0x6f47fb51", "8bec", "mov", "ebp, esp"),
    ("0x6f47fb53", "6aff", "push", "-1"),
    ("0x6f47fb55", "68885c8f6f", "push", "0x6f8f5c88"),
    ("0x6f47fb5a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f47fb60", "50", "push", "eax"),
    ("0x6f47fb61", "83ec38", "sub", "esp, 0x38"),
    ("0x6f47fb64", "53", "push", "ebx"),
    ("0x6f47fb65", "56", "push", "esi"),
    ("0x6f47fb66", "57", "push", "edi"),
    ("0x6f47fb67", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f47fb6c", "33c5", "xor", "eax, ebp"),
    ("0x6f47fb6e", "50", "push", "eax"),
    ("0x6f47fb6f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f47fb72", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f47fb78", "8bf1", "mov", "esi, ecx"),
    ("0x6f47fb7a", "f6462004", "test", "byte ptr [esi + 0x20], 4"),
    ("0x6f47fb7e", "0f84e3010000", "je", "0x6f47fd67"),
    ("0x6f47fb84", "8b7e30", "mov", "edi, dword ptr [esi + 0x30]"),
    ("0x6f47fb87", "85ff", "test", "edi, edi"),
    ("0x6f47fb89", "7507", "jne", "0x6f47fb92"),
    ("0x6f47fb8b", "e8508fbbff", "call", "0x6f038ae0"),
    ("0x6f47fb90", "8bf8", "mov", "edi, eax"),
    ("0x6f47fb92", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f47fb94", "8bcf", "mov", "ecx, edi"),
    ("0x6f47fb96", "ff92ec000000", "call", "dword ptr [edx + 0xec]"),
    ("0x6f47fb9c", "83f80c", "cmp", "eax, 0xc"),
    ("0x6f47fb9f", "7d06", "jge", "0x6f47fba7"),
    ("0x6f47fba1", "f6476004", "test", "byte ptr [edi + 0x60], 4"),
    ("0x6f47fba5", "7409", "je", "0x6f47fbb0"),
    ("0x6f47fba7", "6a00", "push", "0"),
    ("0x6f47fba9", "8bce", "mov", "ecx, esi"),
    ("0x6f47fbab", "e840ffffff", "call", "0x6f47faf0"),
    ("0x6f47fbb0", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("0x6f47fbb4", "c745f000000000", "mov", "dword ptr [ebp - 0x10], 0"),
    ("0x6f47fbbb", "c745dc00000000", "mov", "dword ptr [ebp - 0x24], 0"),
    ("0x6f47fbc2", "c745d800000000", "mov", "dword ptr [ebp - 0x28], 0"),
    ("0x6f47fbc9", "c745d400000000", "mov", "dword ptr [ebp - 0x2c], 0"),
    ("0x6f47fbd0", "751a", "jne", "0x6f47fbec"),
    ("0x6f47fbd2", "f7462000000400", "test", "dword ptr [esi + 0x20], 0x40000"),
    ("0x6f47fbd9", "0f84db000000", "je", "0x6f47fcba"),
    ("0x6f47fbdf", "f7472000020000", "test", "dword ptr [edi + 0x20], 0x200"),
    ("0x6f47fbe6", "0f85ce000000", "jne", "0x6f47fcba"),
    ("0x6f47fbec", "8b4670", "mov", "eax, dword ptr [esi + 0x70]"),
    ("0x6f47fbef", "8d4e6c", "lea", "ecx, [esi + 0x6c]"),
    ("0x6f47fbf2", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f47fbf4", "83f8ff", "cmp", "eax, -1"),
    ("0x6f47fbf7", "7504", "jne", "0x6f47fbfd"),
    ("0x6f47fbf9", "33db", "xor", "ebx, ebx"),
    ("0x6f47fbfb", "eb07", "jmp", "0x6f47fc04"),
    ("0x6f47fbfd", "e84e45bcff", "call", "0x6f044150"),
    ("0x6f47fc02", "8bd8", "mov", "ebx, eax"),
    ("0x6f47fc04", "53", "push", "ebx"),
    ("0x6f47fc05", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f47fc08", "e8839ad3ff", "call", "0x6f1b9690"),
    ("0x6f47fc0d", "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"),
    ("0x6f47fc10", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f47fc17", "85db", "test", "ebx, ebx"),
    ("0x6f47fc19", "0f8487000000", "je", "0x6f47fca6"),
    ("0x6f47fc1f", "85c9", "test", "ecx, ecx"),
    ("0x6f47fc21", "7409", "je", "0x6f47fc2c"),
    ("0x6f47fc23", "f7412000008000", "test", "dword ptr [ecx + 0x20], 0x800000"),
    ("0x6f47fc2a", "757a", "jne", "0x6f47fca6"),
    ("0x6f47fc2c", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f47fc2e", "8bcb", "mov", "ecx, ebx"),
    ("0x6f47fc30", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f47fc36", "683c82bb6f", "push", "0x6fbb823c"),
    ("0x6f47fc3b", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f47fc3e", "51", "push", "ecx"),
    ("0x6f47fc3f", "8bc8", "mov", "ecx, eax"),
    ("0x6f47fc41", "e8fadbbbff", "call", "0x6f03d840"),
    ("0x6f47fc46", "50", "push", "eax"),
    ("0x6f47fc47", "8d45e8", "lea", "eax, [ebp - 0x18]"),
    ("0x6f47fc4a", "8bce", "mov", "ecx, esi"),
    ("0x6f47fc4c", "50", "push", "eax"),
    ("0x6f47fc4d", "e83eb2ffff", "call", "0x6f47ae90"),
    ("0x6f47fc52", "8bd0", "mov", "edx, eax"),
    ("0x6f47fc54", "8d4de4", "lea", "ecx, [ebp - 0x1c]"),
    ("0x6f47fc57", "e8742dbdff", "call", "0x6f0529d0"),
    ("0x6f47fc5c", "8bd0", "mov", "edx, eax"),
    ("0x6f47fc5e", "8d4de0", "lea", "ecx, [ebp - 0x20]"),
    ("0x6f47fc61", "e86a2dbdff", "call", "0x6f0529d0"),
    ("0x6f47fc66", "8bcb", "mov", "ecx, ebx"),
    ("0x6f47fc68", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f47fc6a", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f47fc6d", "8d45c8", "lea", "eax, [ebp - 0x38]"),
    ("0x6f47fc70", "50", "push", "eax"),
    ("0x6f47fc71", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f47fc73", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f47fc79", "8bc8", "mov", "ecx, eax"),
    ("0x6f47fc7b", "e8a0babbff", "call", "0x6f03b720"),
    ("0x6f47fc80", "8b45c8", "mov", "eax, dword ptr [ebp - 0x38]"),
    ("0x6f47fc83", "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"),
    ("0x6f47fc86", "8945bc", "mov", "dword ptr [ebp - 0x44], eax"),
    ("0x6f47fc89", "8b45cc", "mov", "eax, dword ptr [ebp - 0x34]"),
    ("0x6f47fc8c", "8945c0", "mov", "dword ptr [ebp - 0x40], eax"),
    ("0x6f47fc8f", "f30f7e45bc", "movq", "xmm0, qword ptr [ebp - 0x44]"),
    ("0x6f47fc94", "8b45d0", "mov", "eax, dword ptr [ebp - 0x30]"),
    ("0x6f47fc97", "660fd645d4", "movq", "qword ptr [ebp - 0x2c], xmm0"),
    ("0x6f47fc9c", "8945dc", "mov", "dword ptr [ebp - 0x24], eax"),
    ("0x6f47fc9f", "c745f001000000", "mov", "dword ptr [ebp - 0x10], 1"),
    ("0x6f47fca6", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f47fcad", "85c9", "test", "ecx, ecx"),
    ("0x6f47fcaf", "7409", "je", "0x6f47fcba"),
    ("0x6f47fcb1", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f47fcb4", "7504", "jne", "0x6f47fcba"),
    ("0x6f47fcb6", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f47fcb8", "ff10", "call", "dword ptr [eax]"),
    ("0x6f47fcba", "816620fffffbff", "and", "dword ptr [esi + 0x20], 0xfffbffff"),
    ("0x6f47fcc1", "8bce", "mov", "ecx, esi"),
    ("0x6f47fcc3", "e80881f6ff", "call", "0x6f3e7dd0"),
    ("0x6f47fcc8", "8bce", "mov", "ecx, esi"),
    ("0x6f47fcca", "e821aaffff", "call", "0x6f47a6f0"),
    ("0x6f47fccf", "6a01", "push", "1"),
    ("0x6f47fcd1", "57", "push", "edi"),
    ("0x6f47fcd2", "8bce", "mov", "ecx, esi"),
    ("0x6f47fcd4", "e8079dffff", "call", "0x6f4799e0"),
    ("0x6f47fcd9", "816620ffefffff", "and", "dword ptr [esi + 0x20], 0xffffefff"),
    ("0x6f47fce0", "837d0800", "cmp", "dword ptr [ebp + 8], 0"),
    ("0x6f47fce4", "7527", "jne", "0x6f47fd0d"),
    ("0x6f47fce6", "8b467c", "mov", "eax, dword ptr [esi + 0x7c]"),
    ("0x6f47fce9", "234678", "and", "eax, dword ptr [esi + 0x78]"),
    ("0x6f47fcec", "83f8ff", "cmp", "eax, -1"),
    ("0x6f47fcef", "742a", "je", "0x6f47fd1b"),
    ("0x6f47fcf1", "8d4e78", "lea", "ecx, [esi + 0x78]"),
    ("0x6f47fcf4", "e85744bcff", "call", "0x6f044150"),
    ("0x6f47fcf9", "85c0", "test", "eax, eax"),
    ("0x6f47fcfb", "741e", "je", "0x6f47fd1b"),
    ("0x6f47fcfd", "6a00", "push", "0"),
    ("0x6f47fcff", "6a01", "push", "1"),
    ("0x6f47fd01", "50", "push", "eax"),
    ("0x6f47fd02", "8bce", "mov", "ecx, esi"),
    ("0x6f47fd04", "e8a794ffff", "call", "0x6f4791b0"),
    ("0x6f47fd09", "85c0", "test", "eax, eax"),
    ("0x6f47fd0b", "740e", "je", "0x6f47fd1b"),
    ("0x6f47fd0d", "c74678ffffffff", "mov", "dword ptr [esi + 0x78], 0xffffffff"),
    ("0x6f47fd14", "c7467cffffffff", "mov", "dword ptr [esi + 0x7c], 0xffffffff"),
    ("0x6f47fd1b", "6a02", "push", "2"),
    ("0x6f47fd1d", "8bcf", "mov", "ecx, edi"),
    ("0x6f47fd1f", "e8cc711f00", "call", "0x6f676ef0"),
    ("0x6f47fd24", "8bcf", "mov", "ecx, edi"),
    ("0x6f47fd26", "e8d5d31f00", "call", "0x6f67d100"),
    ("0x6f47fd2b", "f6462004", "test", "byte ptr [esi + 0x20], 4"),
    ("0x6f47fd2f", "7436", "je", "0x6f47fd67"),
    ("0x6f47fd31", "8bce", "mov", "ecx, esi"),
    ("0x6f47fd33", "e8289dffff", "call", "0x6f479a60"),
    ("0x6f47fd38", "836620fb", "and", "dword ptr [esi + 0x20], 0xfffffffb"),
    ("0x6f47fd3c", "85c0", "test", "eax, eax"),
    ("0x6f47fd3e", "7427", "je", "0x6f47fd67"),
    ("0x6f47fd40", "837df000", "cmp", "dword ptr [ebp - 0x10], 0"),
    ("0x6f47fd44", "741a", "je", "0x6f47fd60"),
    ("0x6f47fd46", "6a00", "push", "0"),
    ("0x6f47fd48", "8d45ec", "lea", "eax, [ebp - 0x14]"),
    ("0x6f47fd4b", "8bcf", "mov", "ecx, edi"),
    ("0x6f47fd4d", "50", "push", "eax"),
    ("0x6f47fd4e", "8d45d8", "lea", "eax, [ebp - 0x28]"),
    ("0x6f47fd51", "50", "push", "eax"),
    ("0x6f47fd52", "8d45d4", "lea", "eax, [ebp - 0x2c]"),
    ("0x6f47fd55", "50", "push", "eax"),
    ("0x6f47fd56", "686c010d00", "push", "0xd016c"),
    ("0x6f47fd5b", "e8904c1f00", "call", "0x6f6749f0"),
    ("0x6f47fd60", "8bcf", "mov", "ecx, edi"),
    ("0x6f47fd62", "e8690a1e00", "call", "0x6f6607d0"),
    ("0x6f47fd67", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f47fd6a", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f47fd71", "59", "pop", "ecx"),
    ("0x6f47fd72", "5f", "pop", "edi"),
    ("0x6f47fd73", "5e", "pop", "esi"),
    ("0x6f47fd74", "5b", "pop", "ebx"),
    ("0x6f47fd75", "8be5", "mov", "esp, ebp"),
    ("0x6f47fd77", "5d", "pop", "ebp"),
    ("0x6f47fd78", "c20800", "ret", "8"),
]
SEQ_C = [
    ("0x6f476cc0", "55", "push", "ebp"),
    ("0x6f476cc1", "8bec", "mov", "ebp, esp"),
    ("0x6f476cc3", "83ec20", "sub", "esp, 0x20"),
    ("0x6f476cc6", "53", "push", "ebx"),
    ("0x6f476cc7", "8bd9", "mov", "ebx, ecx"),
    ("0x6f476cc9", "56", "push", "esi"),
    ("0x6f476cca", "57", "push", "edi"),
    ("0x6f476ccb", "8b7b30", "mov", "edi, dword ptr [ebx + 0x30]"),
    ("0x6f476cce", "85ff", "test", "edi, edi"),
    ("0x6f476cd0", "7507", "jne", "0x6f476cd9"),
    ("0x6f476cd2", "e8091ebcff", "call", "0x6f038ae0"),
    ("0x6f476cd7", "8bf8", "mov", "edi, eax"),
    ("0x6f476cd9", "8b4b70", "mov", "ecx, dword ptr [ebx + 0x70]"),
    ("0x6f476cdc", "234b6c", "and", "ecx, dword ptr [ebx + 0x6c]"),
    ("0x6f476cdf", "83f9ff", "cmp", "ecx, -1"),
    ("0x6f476ce2", "7504", "jne", "0x6f476ce8"),
    ("0x6f476ce4", "33c0", "xor", "eax, eax"),
    ("0x6f476ce6", "eb08", "jmp", "0x6f476cf0"),
    ("0x6f476ce8", "8d4b6c", "lea", "ecx, [ebx + 0x6c]"),
    ("0x6f476ceb", "e860d4bcff", "call", "0x6f044150"),
    ("0x6f476cf0", "816320fffffbff", "and", "dword ptr [ebx + 0x20], 0xfffbffff"),
    ("0x6f476cf7", "85c0", "test", "eax, eax"),
    ("0x6f476cf9", "0f84c6000000", "je", "0x6f476dc5"),
    ("0x6f476cff", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f476d02", "3bc6", "cmp", "eax, esi"),
    ("0x6f476d04", "0f8468020000", "je", "0x6f476f72"),
    ("0x6f476d0a", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476d0c", "e8df390000", "call", "0x6f47a6f0"),
    ("0x6f476d11", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476d13", "e8482d0000", "call", "0x6f479a60"),
    ("0x6f476d18", "85c0", "test", "eax, eax"),
    ("0x6f476d1a", "0f8452020000", "je", "0x6f476f72"),
    ("0x6f476d20", "56", "push", "esi"),
    ("0x6f476d21", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f476d24", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476d26", "50", "push", "eax"),
    ("0x6f476d27", "e8c4400000", "call", "0x6f47adf0"),
    ("0x6f476d2c", "f30f1005fc79be6f", "movss", "xmm0, dword ptr [0x6fbe79fc]"),
    ("0x6f476d34", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f476d37", "0f2f45fc", "comiss", "xmm0, dword ptr [ebp - 4]"),
    ("0x6f476d3b", "b8fc79be6f", "mov", "eax, 0x6fbe79fc"),
    ("0x6f476d40", "0f46c1", "cmovbe", "eax, ecx"),
    ("0x6f476d43", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476d45", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f476d47", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f476d4a", "e8e13f0000", "call", "0x6f47ad30"),
    ("0x6f476d4f", "8bf0", "mov", "esi, eax"),
    ("0x6f476d51", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f476d54", "8bc8", "mov", "ecx, eax"),
    ("0x6f476d56", "8b10", "mov", "edx, dword ptr [eax]"),
    ("0x6f476d58", "ff92b8000000", "call", "dword ptr [edx + 0xb8]"),
    ("0x6f476d5e", "6a01", "push", "1"),
    ("0x6f476d60", "50", "push", "eax"),
    ("0x6f476d61", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f476d64", "8bce", "mov", "ecx, esi"),
    ("0x6f476d66", "50", "push", "eax"),
    ("0x6f476d67", "e83476bcff", "call", "0x6f03e3a0"),
    ("0x6f476d6c", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f476d6f", "85c0", "test", "eax, eax"),
    ("0x6f476d71", "7513", "jne", "0x6f476d86"),
    ("0x6f476d73", "56", "push", "esi"),
    ("0x6f476d74", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476d76", "e8a5430000", "call", "0x6f47b120"),
    ("0x6f476d7b", "8bc8", "mov", "ecx, eax"),
    ("0x6f476d7d", "e89e7d1f00", "call", "0x6f66eb20"),
    ("0x6f476d82", "85c0", "test", "eax, eax"),
    ("0x6f476d84", "7408", "je", "0x6f476d8e"),
    ("0x6f476d86", "a17894b56f", "mov", "eax, dword ptr [0x6fb59478]"),
    ("0x6f476d8b", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f476d8e", "6a00", "push", "0"),
    ("0x6f476d90", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f476d93", "8bcf", "mov", "ecx, edi"),
    ("0x6f476d95", "50", "push", "eax"),
    ("0x6f476d96", "56", "push", "esi"),
    ("0x6f476d97", "686f010d00", "push", "0xd016f"),
    ("0x6f476d9c", "e8dfe11f00", "call", "0x6f674f80"),
    ("0x6f476da1", "6a00", "push", "0"),
    ("0x6f476da3", "68d481bb6f", "push", "0x6fbb81d4"),
    ("0x6f476da8", "56", "push", "esi"),
    ("0x6f476da9", "6868010d00", "push", "0xd0168"),
    ("0x6f476dae", "8bcf", "mov", "ecx, edi"),
    ("0x6f476db0", "e8cbe11f00", "call", "0x6f674f80"),
    ("0x6f476db5", "8bcf", "mov", "ecx, edi"),
    ("0x6f476db7", "e8149a1e00", "call", "0x6f6607d0"),
    ("0x6f476dbc", "5f", "pop", "edi"),
    ("0x6f476dbd", "5e", "pop", "esi"),
    ("0x6f476dbe", "5b", "pop", "ebx"),
    ("0x6f476dbf", "8be5", "mov", "esp, ebp"),
    ("0x6f476dc1", "5d", "pop", "ebp"),
    ("0x6f476dc2", "c20400", "ret", "4"),
    ("0x6f476dc5", "8b4320", "mov", "eax, dword ptr [ebx + 0x20]"),
    ("0x6f476dc8", "a900080000", "test", "eax, 0x800"),
    ("0x6f476dcd", "7414", "je", "0x6f476de3"),
    ("0x6f476dcf", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f476dd2", "8d4b78", "lea", "ecx, [ebx + 0x78]"),
    ("0x6f476dd5", "e8a6f8d8ff", "call", "0x6f206680"),
    ("0x6f476dda", "5f", "pop", "edi"),
    ("0x6f476ddb", "5e", "pop", "esi"),
    ("0x6f476ddc", "5b", "pop", "ebx"),
    ("0x6f476ddd", "8be5", "mov", "esp, ebp"),
    ("0x6f476ddf", "5d", "pop", "ebp"),
    ("0x6f476de0", "c20400", "ret", "4"),
    ("0x6f476de3", "a900000002", "test", "eax, 0x2000000"),
    ("0x6f476de8", "7410", "je", "0x6f476dfa"),
    ("0x6f476dea", "a900040000", "test", "eax, 0x400"),
    ("0x6f476def", "7509", "jne", "0x6f476dfa"),
    ("0x6f476df1", "6a00", "push", "0"),
    ("0x6f476df3", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476df5", "e8f68c0000", "call", "0x6f47faf0"),
    ("0x6f476dfa", "8bb794010000", "mov", "esi, dword ptr [edi + 0x194]"),
    ("0x6f476e00", "8975fc", "mov", "dword ptr [ebp - 4], esi"),
    ("0x6f476e03", "83fe01", "cmp", "esi, 1"),
    ("0x6f476e06", "7408", "je", "0x6f476e10"),
    ("0x6f476e08", "56", "push", "esi"),
    ("0x6f476e09", "8bcf", "mov", "ecx, edi"),
    ("0x6f476e0b", "e860e21f00", "call", "0x6f675070"),
    ("0x6f476e10", "85f6", "test", "esi, esi"),
    ("0x6f476e12", "7556", "jne", "0x6f476e6a"),
    ("0x6f476e14", "684b010d00", "push", "0xd014b"),
    ("0x6f476e19", "8bcf", "mov", "ecx, edi"),
    ("0x6f476e1b", "e8d0d91f00", "call", "0x6f6747f0"),
    ("0x6f476e20", "8d45e0", "lea", "eax, [ebp - 0x20]"),
    ("0x6f476e23", "8bcf", "mov", "ecx, edi"),
    ("0x6f476e25", "50", "push", "eax"),
    ("0x6f476e26", "8b07", "mov", "eax, dword ptr [edi]"),
    ("0x6f476e28", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f476e2e", "8bc8", "mov", "ecx, eax"),
    ("0x6f476e30", "e8eb48bcff", "call", "0x6f03b720"),
    ("0x6f476e35", "8b45e0", "mov", "eax, dword ptr [ebp - 0x20]"),
    ("0x6f476e38", "8bcf", "mov", "ecx, edi"),
    ("0x6f476e3a", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f476e3d", "8b45e4", "mov", "eax, dword ptr [ebp - 0x1c]"),
    ("0x6f476e40", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f476e43", "8b45e8", "mov", "eax, dword ptr [ebp - 0x18]"),
    ("0x6f476e46", "56", "push", "esi"),
    ("0x6f476e47", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f476e4a", "8d45f0", "lea", "eax, [ebp - 0x10]"),
    ("0x6f476e4d", "68007abe6f", "push", "0x6fbe7a00"),
    ("0x6f476e52", "50", "push", "eax"),
    ("0x6f476e53", "8d45ec", "lea", "eax, [ebp - 0x14]"),
    ("0x6f476e56", "50", "push", "eax"),
    ("0x6f476e57", "686c010d00", "push", "0xd016c"),
    ("0x6f476e5c", "e88fdb1f00", "call", "0x6f6749f0"),
    ("0x6f476e61", "6a07", "push", "7"),
    ("0x6f476e63", "8bcf", "mov", "ecx, edi"),
    ("0x6f476e65", "e806e21f00", "call", "0x6f675070"),
    ("0x6f476e6a", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f476e6d", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f476e70", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476e72", "50", "push", "eax"),
    ("0x6f476e73", "e8783f0000", "call", "0x6f47adf0"),
    ("0x6f476e78", "f30f1005fc79be6f", "movss", "xmm0, dword ptr [0x6fbe79fc]"),
    ("0x6f476e80", "8d4df8", "lea", "ecx, [ebp - 8]"),
    ("0x6f476e83", "0f2f45f8", "comiss", "xmm0, dword ptr [ebp - 8]"),
    ("0x6f476e87", "b8fc79be6f", "mov", "eax, 0x6fbe79fc"),
    ("0x6f476e8c", "0f46c1", "cmovbe", "eax, ecx"),
    ("0x6f476e8f", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476e91", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f476e93", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f476e96", "e8953e0000", "call", "0x6f47ad30"),
    ("0x6f476e9b", "8bf0", "mov", "esi, eax"),
    ("0x6f476e9d", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f476ea0", "8bc8", "mov", "ecx, eax"),
    ("0x6f476ea2", "8b10", "mov", "edx, dword ptr [eax]"),
    ("0x6f476ea4", "ff92b8000000", "call", "dword ptr [edx + 0xb8]"),
    ("0x6f476eaa", "6a01", "push", "1"),
    ("0x6f476eac", "50", "push", "eax"),
    ("0x6f476ead", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f476eb0", "8bce", "mov", "ecx, esi"),
    ("0x6f476eb2", "50", "push", "eax"),
    ("0x6f476eb3", "e8e874bcff", "call", "0x6f03e3a0"),
    ("0x6f476eb8", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f476ebb", "85c0", "test", "eax, eax"),
    ("0x6f476ebd", "7513", "jne", "0x6f476ed2"),
    ("0x6f476ebf", "56", "push", "esi"),
    ("0x6f476ec0", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476ec2", "e859420000", "call", "0x6f47b120"),
    ("0x6f476ec7", "8bc8", "mov", "ecx, eax"),
    ("0x6f476ec9", "e8527c1f00", "call", "0x6f66eb20"),
    ("0x6f476ece", "85c0", "test", "eax, eax"),
    ("0x6f476ed0", "7408", "je", "0x6f476eda"),
    ("0x6f476ed2", "a17894b56f", "mov", "eax, dword ptr [0x6fb59478]"),
    ("0x6f476ed7", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f476eda", "6848010d00", "push", "0xd0148"),
    ("0x6f476edf", "8bcf", "mov", "ecx, edi"),
    ("0x6f476ee1", "e80ad91f00", "call", "0x6f6747f0"),
    ("0x6f476ee6", "686a010d00", "push", "0xd016a"),
    ("0x6f476eeb", "8bcf", "mov", "ecx, edi"),
    ("0x6f476eed", "e8fed81f00", "call", "0x6f6747f0"),
    ("0x6f476ef2", "6a00", "push", "0"),
    ("0x6f476ef4", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f476ef7", "8bcf", "mov", "ecx, edi"),
    ("0x6f476ef9", "50", "push", "eax"),
    ("0x6f476efa", "56", "push", "esi"),
    ("0x6f476efb", "686f010d00", "push", "0xd016f"),
    ("0x6f476f00", "e87be01f00", "call", "0x6f674f80"),
    ("0x6f476f05", "837dfc01", "cmp", "dword ptr [ebp - 4], 1"),
    ("0x6f476f09", "8bcf", "mov", "ecx, edi"),
    ("0x6f476f0b", "7429", "je", "0x6f476f36"),
    ("0x6f476f0d", "6863010d00", "push", "0xd0163"),
    ("0x6f476f12", "e8d9d81f00", "call", "0x6f6747f0"),
    ("0x6f476f17", "6a00", "push", "0"),
    ("0x6f476f19", "68d481bb6f", "push", "0x6fbb81d4"),
    ("0x6f476f1e", "56", "push", "esi"),
    ("0x6f476f1f", "6868010d00", "push", "0xd0168"),
    ("0x6f476f24", "8bcf", "mov", "ecx, edi"),
    ("0x6f476f26", "e855e01f00", "call", "0x6f674f80"),
    ("0x6f476f2b", "6a01", "push", "1"),
    ("0x6f476f2d", "8bcf", "mov", "ecx, edi"),
    ("0x6f476f2f", "e83ce11f00", "call", "0x6f675070"),
    ("0x6f476f34", "eb12", "jmp", "0x6f476f48"),
    ("0x6f476f36", "6a00", "push", "0"),
    ("0x6f476f38", "68d481bb6f", "push", "0x6fbb81d4"),
    ("0x6f476f3d", "56", "push", "esi"),
    ("0x6f476f3e", "6868010d00", "push", "0xd0168"),
    ("0x6f476f43", "e838e01f00", "call", "0x6f674f80"),
    ("0x6f476f48", "8b87a0010000", "mov", "eax, dword ptr [edi + 0x1a0]"),
    ("0x6f476f4e", "8d8f9c010000", "lea", "ecx, [edi + 0x19c]"),
    ("0x6f476f54", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f476f56", "83f8ff", "cmp", "eax, -1"),
    ("0x6f476f59", "7409", "je", "0x6f476f64"),
    ("0x6f476f5b", "e8f0d1bcff", "call", "0x6f044150"),
    ("0x6f476f60", "85c0", "test", "eax, eax"),
    ("0x6f476f62", "7507", "jne", "0x6f476f6b"),
    ("0x6f476f64", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476f66", "e88512f6ff", "call", "0x6f3d81f0"),
    ("0x6f476f6b", "8bcf", "mov", "ecx, edi"),
    ("0x6f476f6d", "e85e981e00", "call", "0x6f6607d0"),
    ("0x6f476f72", "5f", "pop", "edi"),
    ("0x6f476f73", "5e", "pop", "esi"),
    ("0x6f476f74", "5b", "pop", "ebx"),
    ("0x6f476f75", "8be5", "mov", "esp, ebp"),
    ("0x6f476f77", "5d", "pop", "ebp"),
    ("0x6f476f78", "c20400", "ret", "4"),
]
SEQ_D = [
    ("0x6f8a58c0", "55", "push", "ebp"),
    ("0x6f8a58c1", "8bec", "mov", "ebp, esp"),
    ("0x6f8a58c3", "6aff", "push", "-1"),
    ("0x6f8a58c5", "68b81f946f", "push", "0x6f941fb8"),
    ("0x6f8a58ca", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a58d0", "50", "push", "eax"),
    ("0x6f8a58d1", "83ec0c", "sub", "esp, 0xc"),
    ("0x6f8a58d4", "56", "push", "esi"),
    ("0x6f8a58d5", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a58da", "33c5", "xor", "eax, ebp"),
    ("0x6f8a58dc", "50", "push", "eax"),
    ("0x6f8a58dd", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a58e0", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a58e6", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a58e8", "814e6c00100000", "or", "dword ptr [esi + 0x6c], 0x1000"),
    ("0x6f8a58ef", "8d8e14010000", "lea", "ecx, [esi + 0x114]"),
    ("0x6f8a58f5", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a58f7", "234104", "and", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a58fa", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a58fd", "7409", "je", "0x6f8a5908"),
    ("0x6f8a58ff", "e84ce879ff", "call", "0x6f044150"),
    ("0x6f8a5904", "85c0", "test", "eax, eax"),
    ("0x6f8a5906", "7525", "jne", "0x6f8a592d"),
    ("0x6f8a5908", "8b8620010000", "mov", "eax, dword ptr [esi + 0x120]"),
    ("0x6f8a590e", "8d8e20010000", "lea", "ecx, [esi + 0x120]"),
    ("0x6f8a5914", "234104", "and", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a5917", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a591a", "0f847b010000", "je", "0x6f8a5a9b"),
    ("0x6f8a5920", "e82be879ff", "call", "0x6f044150"),
    ("0x6f8a5925", "85c0", "test", "eax, eax"),
    ("0x6f8a5927", "0f846e010000", "je", "0x6f8a5a9b"),
    ("0x6f8a592d", "a1d481bb6f", "mov", "eax, dword ptr [0x6fbb81d4]"),
    ("0x6f8a5932", "6a1f", "push", "0x1f"),
    ("0x6f8a5934", "a35419bf6f", "mov", "dword ptr [0x6fbf1954], eax"),
    ("0x6f8a5939", "a35819bf6f", "mov", "dword ptr [0x6fbf1958], eax"),
    ("0x6f8a593e", "a35c19bf6f", "mov", "dword ptr [0x6fbf195c], eax"),
    ("0x6f8a5943", "8d4644", "lea", "eax, [esi + 0x44]"),
    ("0x6f8a5946", "50", "push", "eax"),
    ("0x6f8a5947", "ff358c82bb6f", "push", "dword ptr [0x6fbb828c]"),
    ("0x6f8a594d", "6a08", "push", "8"),
    ("0x6f8a594f", "ff7668", "push", "dword ptr [esi + 0x68]"),
    ("0x6f8a5952", "68b05a8a6f", "push", "0x6f8a5ab0"),
    ("0x6f8a5957", "e804b7dbff", "call", "0x6f661060"),
    ("0x6f8a595c", "83c418", "add", "esp, 0x18"),
    ("0x6f8a595f", "8d4dec", "lea", "ecx, [ebp - 0x14]"),
    ("0x6f8a5962", "ba5c19bf6f", "mov", "edx, 0x6fbf195c"),
    ("0x6f8a5967", "682c19bf6f", "push", "0x6fbf192c"),
    ("0x6f8a596c", "e86fce7aff", "call", "0x6f0527e0"),
    ("0x6f8a5971", "f30f10055819bf6f", "movss", "xmm0, dword ptr [0x6fbf1958]"),
    ("0x6f8a5979", "0f2f00", "comiss", "xmm0, dword ptr [eax]"),
    ("0x6f8a597c", "0f8612010000", "jbe", "0x6f8a5a94"),
    ("0x6f8a5982", "f30f10055419bf6f", "movss", "xmm0, dword ptr [0x6fbf1954]"),
    ("0x6f8a598a", "0f2f05d481bb6f", "comiss", "xmm0, dword ptr [0x6fbb81d4]"),
    ("0x6f8a5991", "0f8304010000", "jae", "0x6f8a5a9b"),
    ("0x6f8a5997", "682819bf6f", "push", "0x6fbf1928"),
    ("0x6f8a599c", "ba5c19bf6f", "mov", "edx, 0x6fbf195c"),
    ("0x6f8a59a1", "8d4dec", "lea", "ecx, [ebp - 0x14]"),
    ("0x6f8a59a4", "e837ce7aff", "call", "0x6f0527e0"),
    ("0x6f8a59a9", "f30f10055819bf6f", "movss", "xmm0, dword ptr [0x6fbf1958]"),
    ("0x6f8a59b1", "0f2f00", "comiss", "xmm0, dword ptr [eax]"),
    ("0x6f8a59b4", "0f87e1000000", "ja", "0x6f8a5a9b"),
    ("0x6f8a59ba", "8b86b0000000", "mov", "eax, dword ptr [esi + 0xb0]"),
    ("0x6f8a59c0", "8d8eac000000", "lea", "ecx, [esi + 0xac]"),
    ("0x6f8a59c6", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a59c8", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a59cb", "7504", "jne", "0x6f8a59d1"),
    ("0x6f8a59cd", "33c0", "xor", "eax, eax"),
    ("0x6f8a59cf", "eb05", "jmp", "0x6f8a59d6"),
    ("0x6f8a59d1", "e87ae779ff", "call", "0x6f044150"),
    ("0x6f8a59d6", "50", "push", "eax"),
    ("0x6f8a59d7", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f8a59da", "e8211ecfff", "call", "0x6f597800"),
    ("0x6f8a59df", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a59e2", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f8a59e9", "85c9", "test", "ecx, ecx"),
    ("0x6f8a59eb", "7477", "je", "0x6f8a5a64"),
    ("0x6f8a59ed", "e8ee3079ff", "call", "0x6f038ae0"),
    ("0x6f8a59f2", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a59f4", "85c9", "test", "ecx, ecx"),
    ("0x6f8a59f6", "7469", "je", "0x6f8a5a61"),
    ("0x6f8a59f8", "eb06", "jmp", "0x6f8a5a00"),
    ("0x6f8a59fa", "8d9b00000000", "lea", "ebx, [ebx]"),
    ("0x6f8a5a00", "8b4130", "mov", "eax, dword ptr [ecx + 0x30]"),
    ("0x6f8a5a03", "c1e818", "shr", "eax, 0x18"),
    ("0x6f8a5a06", "83c0bf", "add", "eax, -0x41"),
    ("0x6f8a5a09", "83f819", "cmp", "eax, 0x19"),
    ("0x6f8a5a0c", "771f", "ja", "0x6f8a5a2d"),
    ("0x6f8a5a0e", "f7415c00000040", "test", "dword ptr [ecx + 0x5c], 0x40000000"),
    ("0x6f8a5a15", "7516", "jne", "0x6f8a5a2d"),
    ("0x6f8a5a17", "8d45e8", "lea", "eax, [ebp - 0x18]"),
    ("0x6f8a5a1a", "50", "push", "eax"),
    ("0x6f8a5a1b", "e8d035afff", "call", "0x6f398ff0"),
    ("0x6f8a5a20", "f30f1000", "movss", "xmm0, dword ptr [eax]"),
    ("0x6f8a5a24", "0f2f054419bf6f", "comiss", "xmm0, dword ptr [0x6fbf1944]"),
    ("0x6f8a5a2b", "7762", "ja", "0x6f8a5a8f"),
    ("0x6f8a5a2d", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a5a30", "83c124", "add", "ecx, 0x24"),
    ("0x6f8a5a33", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a5a36", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a5a38", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a5a3b", "7504", "jne", "0x6f8a5a41"),
    ("0x6f8a5a3d", "33c0", "xor", "eax, eax"),
    ("0x6f8a5a3f", "eb05", "jmp", "0x6f8a5a46"),
    ("0x6f8a5a41", "e80ae779ff", "call", "0x6f044150"),
    ("0x6f8a5a46", "50", "push", "eax"),
    ("0x6f8a5a47", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f8a5a4a", "e891e7cfff", "call", "0x6f5a41e0"),
    ("0x6f8a5a4f", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a5a52", "85c9", "test", "ecx, ecx"),
    ("0x6f8a5a54", "740e", "je", "0x6f8a5a64"),
    ("0x6f8a5a56", "e8853079ff", "call", "0x6f038ae0"),
    ("0x6f8a5a5b", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a5a5d", "85c9", "test", "ecx, ecx"),
    ("0x6f8a5a5f", "759f", "jne", "0x6f8a5a00"),
    ("0x6f8a5a61", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a5a64", "81666cffefffff", "and", "dword ptr [esi + 0x6c], 0xffffefff"),
    ("0x6f8a5a6b", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a5a72", "85c9", "test", "ecx, ecx"),
    ("0x6f8a5a74", "7425", "je", "0x6f8a5a9b"),
    ("0x6f8a5a76", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a5a79", "7520", "jne", "0x6f8a5a9b"),
    ("0x6f8a5a7b", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a5a7d", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a5a7f", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a5a82", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a5a89", "59", "pop", "ecx"),
    ("0x6f8a5a8a", "5e", "pop", "esi"),
    ("0x6f8a5a8b", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5a8d", "5d", "pop", "ebp"),
    ("0x6f8a5a8e", "c3", "ret", ""),
    ("0x6f8a5a8f", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a5a92", "ebd7", "jmp", "0x6f8a5a6b"),
    ("0x6f8a5a94", "81666cffefffff", "and", "dword ptr [esi + 0x6c], 0xffffefff"),
    ("0x6f8a5a9b", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a5a9e", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a5aa5", "59", "pop", "ecx"),
    ("0x6f8a5aa6", "5e", "pop", "esi"),
    ("0x6f8a5aa7", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5aa9", "5d", "pop", "ebp"),
    ("0x6f8a5aaa", "c3", "ret", ""),
]
SEQ_CB = [
    ("0x6f8a5ab0", "55", "push", "ebp"),
    ("0x6f8a5ab1", "8bec", "mov", "ebp, esp"),
    ("0x6f8a5ab3", "83ec0c", "sub", "esp, 0xc"),
    ("0x6f8a5ab6", "56", "push", "esi"),
    ("0x6f8a5ab7", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a5ab9", "57", "push", "edi"),
    ("0x6f8a5aba", "8bfa", "mov", "edi, edx"),
    ("0x6f8a5abc", "f7465c00000040", "test", "dword ptr [esi + 0x5c], 0x40000000"),
    ("0x6f8a5ac3", "0f8526010000", "jne", "0x6f8a5bef"),
    ("0x6f8a5ac9", "0fb64633", "movzx", "eax, byte ptr [esi + 0x33]"),
    ("0x6f8a5acd", "83c0bf", "add", "eax, -0x41"),
    ("0x6f8a5ad0", "83f819", "cmp", "eax, 0x19"),
    ("0x6f8a5ad3", "7770", "ja", "0x6f8a5b45"),
    ("0x6f8a5ad5", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f8a5ad8", "50", "push", "eax"),
    ("0x6f8a5ad9", "e81235afff", "call", "0x6f398ff0"),
    ("0x6f8a5ade", "50", "push", "eax"),
    ("0x6f8a5adf", "8bce", "mov", "ecx, esi"),
    ("0x6f8a5ae1", "e83a1fdcff", "call", "0x6f667a20"),
    ("0x6f8a5ae6", "8bd0", "mov", "edx, eax"),
    ("0x6f8a5ae8", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f8a5aeb", "e8a0e07aff", "call", "0x6f053b90"),
    ("0x6f8a5af0", "8bd0", "mov", "edx, eax"),
    ("0x6f8a5af2", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f8a5af5", "e8e6cc7aff", "call", "0x6f0527e0"),
    ("0x6f8a5afa", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a5b00", "56", "push", "esi"),
    ("0x6f8a5b01", "57", "push", "edi"),
    ("0x6f8a5b02", "e809f591ff", "call", "0x6f1c5010"),
    ("0x6f8a5b07", "85c0", "test", "eax, eax"),
    ("0x6f8a5b09", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f8a5b0c", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f8a5b0f", "ba5419bf6f", "mov", "edx, 0x6fbf1954"),
    ("0x6f8a5b14", "50", "push", "eax"),
    ("0x6f8a5b15", "7517", "jne", "0x6f8a5b2e"),
    ("0x6f8a5b17", "e894cd7aff", "call", "0x6f0528b0"),
    ("0x6f8a5b1c", "5f", "pop", "edi"),
    ("0x6f8a5b1d", "5e", "pop", "esi"),
    ("0x6f8a5b1e", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a5b20", "a35419bf6f", "mov", "dword ptr [0x6fbf1954], eax"),
    ("0x6f8a5b25", "b801000000", "mov", "eax, 1"),
    ("0x6f8a5b2a", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5b2c", "5d", "pop", "ebp"),
    ("0x6f8a5b2d", "c3", "ret", ""),
    ("0x6f8a5b2e", "e89dce7aff", "call", "0x6f0529d0"),
    ("0x6f8a5b33", "5f", "pop", "edi"),
    ("0x6f8a5b34", "5e", "pop", "esi"),
    ("0x6f8a5b35", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a5b37", "a35419bf6f", "mov", "dword ptr [0x6fbf1954], eax"),
    ("0x6f8a5b3c", "b801000000", "mov", "eax, 1"),
    ("0x6f8a5b41", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5b43", "5d", "pop", "ebp"),
    ("0x6f8a5b44", "c3", "ret", ""),
    ("0x6f8a5b45", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a5b48", "50", "push", "eax"),
    ("0x6f8a5b49", "e8a234afff", "call", "0x6f398ff0"),
    ("0x6f8a5b4e", "50", "push", "eax"),
    ("0x6f8a5b4f", "8bce", "mov", "ecx, esi"),
    ("0x6f8a5b51", "e8ca1edcff", "call", "0x6f667a20"),
    ("0x6f8a5b56", "8bd0", "mov", "edx, eax"),
    ("0x6f8a5b58", "8d4df8", "lea", "ecx, [ebp - 8]"),
    ("0x6f8a5b5b", "e830e07aff", "call", "0x6f053b90"),
    ("0x6f8a5b60", "8bd0", "mov", "edx, eax"),
    ("0x6f8a5b62", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f8a5b65", "e876cc7aff", "call", "0x6f0527e0"),
    ("0x6f8a5b6a", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a5b70", "56", "push", "esi"),
    ("0x6f8a5b71", "57", "push", "edi"),
    ("0x6f8a5b72", "e899f491ff", "call", "0x6f1c5010"),
    ("0x6f8a5b77", "85c0", "test", "eax, eax"),
    ("0x6f8a5b79", "755c", "jne", "0x6f8a5bd7"),
    ("0x6f8a5b7b", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f8a5b7d", "8bce", "mov", "ecx, esi"),
    ("0x6f8a5b7f", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f8a5b85", "83f80c", "cmp", "eax, 0xc"),
    ("0x6f8a5b88", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f8a5b8b", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f8a5b8e", "50", "push", "eax"),
    ("0x6f8a5b8f", "7c2a", "jl", "0x6f8a5bbb"),
    ("0x6f8a5b91", "ba0c94b56f", "mov", "edx, 0x6fb5940c"),
    ("0x6f8a5b96", "e845cc7aff", "call", "0x6f0527e0"),
    ("0x6f8a5b9b", "50", "push", "eax"),
    ("0x6f8a5b9c", "ba5c19bf6f", "mov", "edx, 0x6fbf195c"),
    ("0x6f8a5ba1", "8d4df8", "lea", "ecx, [ebp - 8]"),
    ("0x6f8a5ba4", "e827ce7aff", "call", "0x6f0529d0"),
    ("0x6f8a5ba9", "5f", "pop", "edi"),
    ("0x6f8a5baa", "5e", "pop", "esi"),
    ("0x6f8a5bab", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a5bad", "a35c19bf6f", "mov", "dword ptr [0x6fbf195c], eax"),
    ("0x6f8a5bb2", "b801000000", "mov", "eax, 1"),
    ("0x6f8a5bb7", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5bb9", "5d", "pop", "ebp"),
    ("0x6f8a5bba", "c3", "ret", ""),
    ("0x6f8a5bbb", "ba5c19bf6f", "mov", "edx, 0x6fbf195c"),
    ("0x6f8a5bc0", "e80bce7aff", "call", "0x6f0529d0"),
    ("0x6f8a5bc5", "5f", "pop", "edi"),
    ("0x6f8a5bc6", "5e", "pop", "esi"),
    ("0x6f8a5bc7", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a5bc9", "a35c19bf6f", "mov", "dword ptr [0x6fbf195c], eax"),
    ("0x6f8a5bce", "b801000000", "mov", "eax, 1"),
    ("0x6f8a5bd3", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5bd5", "5d", "pop", "ebp"),
    ("0x6f8a5bd6", "c3", "ret", ""),
    ("0x6f8a5bd7", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f8a5bda", "ba5819bf6f", "mov", "edx, 0x6fbf1958"),
    ("0x6f8a5bdf", "50", "push", "eax"),
    ("0x6f8a5be0", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f8a5be3", "e8e8cd7aff", "call", "0x6f0529d0"),
    ("0x6f8a5be8", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a5bea", "a35819bf6f", "mov", "dword ptr [0x6fbf1958], eax"),
    ("0x6f8a5bef", "5f", "pop", "edi"),
    ("0x6f8a5bf0", "b801000000", "mov", "eax, 1"),
    ("0x6f8a5bf5", "5e", "pop", "esi"),
    ("0x6f8a5bf6", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5bf8", "5d", "pop", "ebp"),
    ("0x6f8a5bf9", "c3", "ret", ""),
]
SEQ_CB3 = [
    ("0x6f88eae0", "f6814802000040", "test", "byte ptr [ecx + 0x248], 0x40"),
    ("0x6f88eae7", "750f", "jne", "0x6f88eaf8"),
    ("0x6f88eae9", "8179306c6f6775", "cmp", "dword ptr [ecx + 0x30], 0x75676f6c"),
    ("0x6f88eaf0", "7406", "je", "0x6f88eaf8"),
    ("0x6f88eaf2", "b801000000", "mov", "eax, 1"),
    ("0x6f88eaf7", "c3", "ret", ""),
    ("0x6f88eaf8", "c7056018bf6f01000000", "mov", "dword ptr [0x6fbf1860], 1"),
    ("0x6f88eb02", "33c0", "xor", "eax, eax"),
    ("0x6f88eb04", "c3", "ret", ""),
]
SEQ_CB5 = [
    ("0x6f89ac30", "8b81f0010000", "mov", "eax, dword ptr [ecx + 0x1f0]"),
    ("0x6f89ac36", "56", "push", "esi"),
    ("0x6f89ac37", "8bf2", "mov", "esi, edx"),
    ("0x6f89ac39", "85c0", "test", "eax, eax"),
    ("0x6f89ac3b", "741a", "je", "0x6f89ac57"),
    ("0x6f89ac3d", "8d486c", "lea", "ecx, [eax + 0x6c]"),
    ("0x6f89ac40", "e81bec79ff", "call", "0x6f039860"),
    ("0x6f89ac45", "40", "inc", "eax"),
    ("0x6f89ac46", "99", "cdq", ""),
    ("0x6f89ac47", "2bc2", "sub", "eax, edx"),
    ("0x6f89ac49", "d1f8", "sar", "eax, 1"),
    ("0x6f89ac4b", "83c004", "add", "eax, 4"),
    ("0x6f89ac4e", "0106", "add", "dword ptr [esi], eax"),
    ("0x6f89ac50", "b801000000", "mov", "eax, 1"),
    ("0x6f89ac55", "5e", "pop", "esi"),
    ("0x6f89ac56", "c3", "ret", ""),
    ("0x6f89ac57", "e8a4c4dcff", "call", "0x6f667100"),
    ("0x6f89ac5c", "0106", "add", "dword ptr [esi], eax"),
    ("0x6f89ac5e", "b801000000", "mov", "eax, 1"),
    ("0x6f89ac63", "5e", "pop", "esi"),
    ("0x6f89ac64", "c3", "ret", ""),
]
SEQ_E1 = [
    ("0x6f673b30", "53", "push", "ebx"),
    ("0x6f673b31", "8bd9", "mov", "ebx, ecx"),
    ("0x6f673b33", "8b8378010000", "mov", "eax, dword ptr [ebx + 0x178]"),
    ("0x6f673b39", "238374010000", "and", "eax, dword ptr [ebx + 0x174]"),
    ("0x6f673b3f", "56", "push", "esi"),
    ("0x6f673b40", "8db374010000", "lea", "esi, [ebx + 0x174]"),
    ("0x6f673b46", "57", "push", "edi"),
    ("0x6f673b47", "83f8ff", "cmp", "eax, -1"),
    ("0x6f673b4a", "0f84c2000000", "je", "0x6f673c12"),
    ("0x6f673b50", "8bce", "mov", "ecx, esi"),
    ("0x6f673b52", "e8f9059dff", "call", "0x6f044150"),
    ("0x6f673b57", "8bf8", "mov", "edi, eax"),
    ("0x6f673b59", "85ff", "test", "edi, edi"),
    ("0x6f673b5b", "0f84b1000000", "je", "0x6f673c12"),
    ("0x6f673b61", "8b4f28", "mov", "ecx, dword ptr [edi + 0x28]"),
    ("0x6f673b64", "234f24", "and", "ecx, dword ptr [edi + 0x24]"),
    ("0x6f673b67", "83f9ff", "cmp", "ecx, -1"),
    ("0x6f673b6a", "7438", "je", "0x6f673ba4"),
    ("0x6f673b6c", "8d4f24", "lea", "ecx, [edi + 0x24]"),
    ("0x6f673b6f", "e8dc059dff", "call", "0x6f044150"),
    ("0x6f673b74", "85c0", "test", "eax, eax"),
    ("0x6f673b76", "742c", "je", "0x6f673ba4"),
    ("0x6f673b78", "8b5010", "mov", "edx, dword ptr [eax + 0x10]"),
    ("0x6f673b7b", "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"),
    ("0x6f673b7e", "e8cd379cff", "call", "0x6f037350"),
    ("0x6f673b83", "85c0", "test", "eax, eax"),
    ("0x6f673b85", "741d", "je", "0x6f673ba4"),
    ("0x6f673b87", "33c9", "xor", "ecx, ecx"),
    ("0x6f673b89", "81780c6c67612b", "cmp", "dword ptr [eax + 0xc], 0x2b61676c"),
    ("0x6f673b90", "0f44c8", "cmove", "ecx, eax"),
    ("0x6f673b93", "85c9", "test", "ecx, ecx"),
    ("0x6f673b95", "740d", "je", "0x6f673ba4"),
    ("0x6f673b97", "8b4114", "mov", "eax, dword ptr [ecx + 0x14]"),
    ("0x6f673b9a", "8906", "mov", "dword ptr [esi], eax"),
    ("0x6f673b9c", "8b4118", "mov", "eax, dword ptr [ecx + 0x18]"),
    ("0x6f673b9f", "894604", "mov", "dword ptr [esi + 4], eax"),
    ("0x6f673ba2", "eb0d", "jmp", "0x6f673bb1"),
    ("0x6f673ba4", "c74604ffffffff", "mov", "dword ptr [esi + 4], 0xffffffff"),
    ("0x6f673bab", "c706ffffffff", "mov", "dword ptr [esi], 0xffffffff"),
    ("0x6f673bb1", "8b4730", "mov", "eax, dword ptr [edi + 0x30]"),
    ("0x6f673bb4", "3d6b010d00", "cmp", "eax, 0xd016b"),
    ("0x6f673bb9", "743f", "je", "0x6f673bfa"),
    ("0x6f673bbb", "3d6c010d00", "cmp", "eax, 0xd016c"),
    ("0x6f673bc0", "7438", "je", "0x6f673bfa"),
    ("0x6f673bc2", "3d6d010d00", "cmp", "eax, 0xd016d"),
    ("0x6f673bc7", "7431", "je", "0x6f673bfa"),
    ("0x6f673bc9", "3d6e010d00", "cmp", "eax, 0xd016e"),
    ("0x6f673bce", "742a", "je", "0x6f673bfa"),
    ("0x6f673bd0", "3d6f010d00", "cmp", "eax, 0xd016f"),
    ("0x6f673bd5", "7423", "je", "0x6f673bfa"),
    ("0x6f673bd7", "3d71010d00", "cmp", "eax, 0xd0171"),
    ("0x6f673bdc", "741c", "je", "0x6f673bfa"),
    ("0x6f673bde", "3d70010d00", "cmp", "eax, 0xd0170"),
    ("0x6f673be3", "7415", "je", "0x6f673bfa"),
    ("0x6f673be5", "3d72010d00", "cmp", "eax, 0xd0172"),
    ("0x6f673bea", "740e", "je", "0x6f673bfa"),
    ("0x6f673bec", "3d74010d00", "cmp", "eax, 0xd0174"),
    ("0x6f673bf1", "7407", "je", "0x6f673bfa"),
    ("0x6f673bf3", "3d73010d00", "cmp", "eax, 0xd0173"),
    ("0x6f673bf8", "7507", "jne", "0x6f673c01"),
    ("0x6f673bfa", "8bcb", "mov", "ecx, ebx"),
    ("0x6f673bfc", "e84f2efeff", "call", "0x6f656a50"),
    ("0x6f673c01", "8b07", "mov", "eax, dword ptr [edi]"),
    ("0x6f673c03", "8bcf", "mov", "ecx, edi"),
    ("0x6f673c05", "ff505c", "call", "dword ptr [eax + 0x5c]"),
    ("0x6f673c08", "5f", "pop", "edi"),
    ("0x6f673c09", "5e", "pop", "esi"),
    ("0x6f673c0a", "8bcb", "mov", "ecx, ebx"),
    ("0x6f673c0c", "5b", "pop", "ebx"),
    ("0x6f673c0d", "e9eecdfeff", "jmp", "0x6f660a00"),
    ("0x6f673c12", "5f", "pop", "edi"),
    ("0x6f673c13", "5e", "pop", "esi"),
    ("0x6f673c14", "ba03000000", "mov", "edx, 3"),
    ("0x6f673c19", "b94ccea46f", "mov", "ecx, 0x6fa4ce4c"),
    ("0x6f673c1e", "5b", "pop", "ebx"),
    ("0x6f673c1f", "e9dc8eb1ff", "jmp", "0x6f18cb00"),
]
SEQ_E2 = [
    ("0x6f660a00", "56", "push", "esi"),
    ("0x6f660a01", "8bf1", "mov", "esi, ecx"),
    ("0x6f660a03", "8d8e80010000", "lea", "ecx, [esi + 0x180]"),
    ("0x6f660a09", "e8e22a9eff", "call", "0x6f0434f0"),
    ("0x6f660a0e", "f6868002000040", "test", "byte ptr [esi + 0x280], 0x40"),
    ("0x6f660a15", "740e", "je", "0x6f660a25"),
    ("0x6f660a17", "8bce", "mov", "ecx, esi"),
    ("0x6f660a19", "e832730100", "call", "0x6f677d50"),
    ("0x6f660a1e", "83a680020000bf", "and", "dword ptr [esi + 0x280], 0xffffffbf"),
    ("0x6f660a25", "5e", "pop", "esi"),
    ("0x6f660a26", "c3", "ret", ""),
]
# ============ caller 宿主 containment 表（station, kind, host, end, cnt, sha） ============
CALLERS = {
    "A1": [
        (0x6F47FFB6, "E8", 0x6F47FF50, 0x6F4809FB, 768, "d2e9b87088737978ead952e5157e734d4f2ef8a2fe6a3955c8eff9b36381009d"),
        (0x6F5DCD0C, "E8", 0x6F5DCCE0, 0x6F5DCE88, 143, "cb43ae98e8ce4a04482013674919cbcb3401735ea99eb834ac65ff80927b8e31"),
        (0x6F5DF000, "E8", 0x6F5DEF20, 0x6F5DF03E, 100, "8ed09c16246ed8ba8f7c1fc47b5f322be18cd456d7eed1c0905671a59c494d73"),
        (0x6F5E08FD, "E8", 0x6F5E08D0, 0x6F5E0A77, 137, "d6713cd325f2be389b277c7553efa9fcb545f3c31fd94a523a1abf326c0017ab"),
        (0x6F5E22D5, "E8", 0x6F5E2190, 0x6F5E23AE, 181, "c339b19c5183d747b08f9f19ec0c6a23a17828eb1b6aedc83fecffe8fb358ab9"),
        (0x6F5E256A, "E8", 0x6F5E2440, 0x6F5E2722, 241, "6838ffd40d45efe247b2c617cf4998d3cd3a394ac8a6edcfdd471070abc97958"),
        (0x6F5E285D, "E8", 0x6F5E2850, 0x6F5E28D1, 53, "b247c9acab8d03a2aaf705a8175f2b06a69ab06d8888925712132c11d96dd0a8"),
        (0x6F651914, "E9", 0x6F651900, 0x6F651919, 10, "3c6977e6fde96e28cd89d379767a16a1bfcef671193e79f07d0cd1aa0b9298dd"),
    ],
    "A2": [
        (0x6F5DE63B, "E8", 0x6F5DE3B0, 0x6F5DE66D, 224, "c403e0f7e807c12e5bb8b522f0773745a7a32a86d905d12881035d48378fb665"),
        (0x6F5E0B24, "E8", 0x6F5E0A80, 0x6F5E0C38, 157, "1ca5e15af662c6550b5cddd2072220785efeb1ea288b958fae95d683c1d9e774"),
    ],
    "B": [
        (0x6F476BE3, "E8", 0x6F476B60, 0x6F476C19, 67, "f79fe1474ee00e6ceca50053bc535865e6c9ca3f39246ed6f0a1edcb0a613dc4"),
        (0x6F477C74, "E8", 0x6F477A50, 0x6F477E44, 341, "929d000725efad5197415ffbd715505a68a78f2a2fec3bdde60e5ee248c7e527"),
        (0x6F477CF0, "E8", 0x6F477A50, 0x6F477E44, 341, "929d000725efad5197415ffbd715505a68a78f2a2fec3bdde60e5ee248c7e527"),
        (0x6F47A478, "E8", 0x6F47A470, 0x6F47A4E0, 39, "a8862c68047e4a36124a6df13856e9e6d94749ecb5c2310ce118f7df2a6e18fb"),
        (0x6F47A6D6, "E8", 0x6F47A670, 0x6F47A6EF, 44, "d7bbd0c01af52b884c347b4ef4c85f65069e4e9c7169dfe1ce023e863196e8b3"),
        (0x6F47A9C7, "E8", 0x6F47A9C0, 0x6F47A9D7, 10, "3aa77379970080b62c735561568fffb81eadc9b0a63abcf605494f84b3d64c88"),
        (0x6F47BC2A, "E8", 0x6F47BBE0, 0x6F47BC7E, 66, "68fcda6d064b67079900ccc4a48c00871a0cfa5d78f7cd145b07384fc06f0d20"),
        (0x6F47CCCF, "E8", 0x6F47CC60, 0x6F47CDBF, 129, "e3c3bf8b9d542bf553179a357f1cbbeefe3b7d450e85f91bb9e2692d9b7631a0"),
        (0x6F47DB10, "E8", 0x6F47DA30, 0x6F47DB3F, 99, "d752344c711fe900516b28fd9bcb96b7f047fddb07c796a188f49117d817b1f8"),
        (0x6F47DE5F, "E8", 0x6F47DCF0, 0x6F47DEE6, 176, "55d4dd61a5bbb2359a75bb6eeb3254138b45b1a49deb1d21b51f6014a049e085"),
        (0x6F47F796, "E8", 0x6F47F380, 0x6F47F805, 365, "05739ba55c2886bc46932615a4d03e524ca0164e9e5eacdffedc59587169f57a"),
        (0x6F47F7DC, "E8", 0x6F47F380, 0x6F47F805, 365, "05739ba55c2886bc46932615a4d03e524ca0164e9e5eacdffedc59587169f57a"),
        (0x6F480F92, "E8", 0x6F480F80, 0x6F480FFB, 42, "7fc5666cdaf0d0513e87521fbfbc923c05c4767b2c1c8cf644ac4e3c5184b062"),
        (0x6F56F5D6, "E8", 0x6F56F570, 0x6F56F6F0, 134, "88f674a5ecb79ca325b89c62f6fc8b45f1639e4afe708ea301fc3f70e9d2597b"),
        (0x6F5CA9C8, "E8", 0x6F5CA8D0, 0x6F5CAAE7, 169, "695de410dfa12a421aee0e8d07946bea458b443d48e8dcae456d5368e29cab6c"),
        (0x6F5DEB25, "E8", 0x6F5DEA00, 0x6F5DEB57, 110, "7a58e0b9aa1c81caf4734c176833f2e9b26a570cd6245e2593f80bb4bb3db36c"),
        (0x6F60B32D, "E8", 0x6F60B2E0, 0x6F60B33C, 34, "0f09bd5c442f616f349618423f1e6aeca1f1dc1cae59d27a5d04d8fceb49d723"),
    ],
    "C": [
        (0x6F4763C2, "E8", 0x6F475EB0, 0x6F4763EC, 391, "4caac23bb1b4b3f0a28a897a22d41f12f70ec43c8d67e1e24d1aef7ad28149b3"),
        (0x6F4769CE, "E8", 0x6F4768C0, 0x6F476AAD, 165, "3889c2aae06732c4f7ea86f8c843da7760d681e32cfc1927acfd1c8ad1e7077d"),
        (0x6F480C3E, "E8", 0x6F480A00, 0x6F480C70, 194, "fb1d2f9ce6ee160a6cc71bc39099754ae0b81cc340d03cb7aaa6a15f2a84448c"),
    ],
    "D": [
        (0x6F8ACB9D, "E8", 0x6F8ACA10, 0x6F8ACE4C, 365, "0c3d834481e9eb215449da79e4f862ec1b7d619bcf4584893b6b196f7992eaba"),
    ],
    "E1": [
        (0x6F3DD24C, "E8", 0x6F3DD180, 0x6F3DD312, 131, "cb32c389490291705937a24faee3f2ebd48e65f146ef22ecb84b3b2913ff449d"),
        (0x6F3DD29C, "E8", 0x6F3DD180, 0x6F3DD312, 131, "cb32c389490291705937a24faee3f2ebd48e65f146ef22ecb84b3b2913ff449d"),
        (0x6F3DD356, "E8", 0x6F3DD320, 0x6F3DD563, 194, "27d183e9d34dcd1fe108507b777795cb6f782ea3dcc86d888da3451ba3cbc401"),
        (0x6F3E9468, "E8", 0x6F3E9450, 0x6F3E9475, 12, "2127dacec84d0080f742c62245d0d74b7b34ebdf12c2b2362a0525d126279ad3"),
        (0x6F3E9498, "E8", 0x6F3E9480, 0x6F3E94A5, 12, "2e5a8c114caeaeb1f24fce43eedbebdb08ef4ea77f5f038d15ce069e20d4f894"),
        (0x6F3E9E96, "E8", 0x6F3E9E60, 0x6F3E9EB6, 25, "3a20a92e7a34ddecdfa61700b974d252b1f9b82e2743b3b35c95f1e6fe21d5a6"),
        (0x6F3E9F49, "E8", 0x6F3E9EC0, 0x6F3E9F5A, 47, "caa41c9a0561978df3ba06c7bbfa2464a861a115836750aaa4f529495d04be1e"),
        (0x6F3F0CCB, "E8", 0x6F3F0C60, 0x6F3F0CDC, 40, "6296a7987d1a124b53504cc185ee6aad10197ad2e2e75c038f8147b936e3924b"),
        (0x6F3F0DB2, "E8", 0x6F3F0D60, 0x6F3F0DC3, 36, "c76941412b5c2fedc73f15178dc777a8a8309db106f3c9ea69d096c55bda9456"),
        (0x6F3F0DFD, "E8", 0x6F3F0DD0, 0x6F3F0E2C, 33, "7a64637237285b806698de77957cc67f70266c64609b8a4166516aa5f211138e"),
        (0x6F3FAE83, "E8", 0x6F3FAE40, 0x6F3FAF06, 70, "a56d1ae328cbc56a2e43b4cc20da90819f371aeaf29dbc9fb49a9e53e01745e1"),
        (0x6F3FAFB0, "E8", 0x6F3FAF20, 0x6F3FB00F, 79, "670a561a291667be948af78d72079f93df896708ed7c749d016cd57c449fb1ac"),
        (0x6F405000, "E8", 0x6F404F20, 0x6F405038, 96, "710ffaec599db9b036b819d40858fb374705579c150dfadd09a881380dba8ced"),
        (0x6F40F312, "E8", 0x6F40F240, 0x6F40F346, 89, "aa6222b5f774fa03ee5bef0962a19c9a37d37819c22cbe428643f76c533396db"),
        (0x6F4195AC, "E8", 0x6F419560, 0x6F4195BD, 29, "4b8ca29f1d402ee75e7ecd3500417a8abf56bebf15838eb85c4aae4a7bf20b4e"),
        (0x6F41A140, "E8", 0x6F41A090, 0x6F41A200, 122, "2c04211abd9847ec40cf986bd904662622d6c664cc68d44b1b07bcc236d9b037"),
        (0x6F41A253, "E8", 0x6F41A250, 0x6F41A260, 6, "46b15822093c654b0e2683f31b0c7247d691678b510394d4af31ec7c383cc043"),
        (0x6F41B076, "E8", 0x6F41AF40, 0x6F41B137, 164, "3470afbd77eadde2b36bf09081d9d79ff2aa0ae030705fc046381d76be51c561"),
        (0x6F41B0A5, "E8", 0x6F41AF40, 0x6F41B137, 164, "3470afbd77eadde2b36bf09081d9d79ff2aa0ae030705fc046381d76be51c561"),
        (0x6F41B31F, "E8", 0x6F41B140, 0x6F41B37E, 174, "3e8b09706e55e868592bc87e04c8aa931aabc3c492e9f925d100295c5f92801b"),
        (0x6F479A8E, "E8", 0x6F479A60, 0x6F479AED, 46, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
        (0x6F479AA2, "E8", 0x6F479A60, 0x6F479AED, 46, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
        (0x6F479AC0, "E8", 0x6F479A60, 0x6F479AED, 46, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
        (0x6F479ADC, "E8", 0x6F479A60, 0x6F479AED, 46, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
        (0x6F47A4AD, "E8", 0x6F47A470, 0x6F47A4E0, 39, "a8862c68047e4a36124a6df13856e9e6d94749ecb5c2310ce118f7df2a6e18fb"),
        (0x6F47CCA9, "E8", 0x6F47CC60, 0x6F47CDBF, 129, "e3c3bf8b9d542bf553179a357f1cbbeefe3b7d450e85f91bb9e2692d9b7631a0"),
        (0x6F47DCB8, "E8", 0x6F47DCA0, 0x6F47DCC5, 12, "3013ef3c2973f9510cc9a3080125e2af93d88202d48099dcb9715837e4e2e8e3"),
        (0x6F4814BA, "E8", 0x6F4813D0, 0x6F4815E1, 175, "0a09e934b4cf21b47b285c81802fb2eb09adbf549df18bb38f30f99835772e5e"),
        (0x6F49F944, "E8", 0x6F49F8C0, 0x6F49F957, 57, "e80af4ddcb396e1c59ae0c9d359f7c9f0719ac7aa82e6cde49910eb72bde0306"),
        (0x6F5439B1, "E8", 0x6F543980, 0x6F5439E5, 38, "14757a3a9548317830bed3d27a745f8bdd43dd3bfa9f8b9e7562199dd71617aa"),
        (0x6F54973B, "E8", 0x6F549670, 0x6F54974D, 82, "e3e5212275a423127c2e97387d2512e416c00d3827f7f3c54c8767e21a7be9b1"),
        (0x6F54D2A5, "E8", 0x6F54D1D0, 0x6F54D2E2, 102, "f36767bb9ba843a3888326cded4fbc123671fe0bb09d21c88124ba79541493d1"),
        (0x6F54D733, "E8", 0x6F54D610, 0x6F54D7BA, 146, "2d07ddf01107d58ae540a6fecb99abe6221d08b436edb542298c97db24f29b76"),
        (0x6F54D993, "E8", 0x6F54D7C0, 0x6F54DA69, 222, "4dd34756d227fd627fb2dda737212dd418ad6d4ee92cdac9c6ddcdcc3e6de401"),
        (0x6F563CCC, "E8", 0x6F563C50, 0x6F563CDC, 39, "9c7655e6db5e60c5b00db8590c04e159ae734f268bbaf54c5bd68a8064fde1d9"),
        (0x6F57DA68, "E8", 0x6F57DA30, 0x6F57DABD, 53, "e82a294176636bc6c9afc1dd54588c812fad8805e1b548f933145b6c84ad1965"),
        (0x6F58D310, "E8", 0x6F58D220, 0x6F58D344, 94, "cdeff00ceb7fadcfa8d5914c3c21e5198554d52a2d03b0e31a7651d7b967eba1"),
        (0x6F592663, "E8", 0x6F592630, 0x6F592673, 23, "f8bc1fb9d1558b5071988bc4da493116f1f883344170ac98a257e298031860d1"),
        (0x6F5D770F, "E8", 0x6F5D7700, 0x6F5D773A, 20, "2cd5c012bbb6c97b9e4a7a60e2e0c405b600624ee83001f066f812c57e7f0c8d"),
        (0x6F5D7716, "E8", 0x6F5D7700, 0x6F5D773A, 20, "2cd5c012bbb6c97b9e4a7a60e2e0c405b600624ee83001f066f812c57e7f0c8d"),
        (0x6F5D7729, "E8", 0x6F5D7700, 0x6F5D773A, 20, "2cd5c012bbb6c97b9e4a7a60e2e0c405b600624ee83001f066f812c57e7f0c8d"),
        (0x6F5DD205, "E8", 0x6F5DD080, 0x6F5DD222, 131, "5cfde70514c1bbe5cebb6b8664875daabf596efa6f05f75821e46e52cd98d6dc"),
        (0x6F5DDCB5, "E8", 0x6F5DDA70, 0x6F5DDD36, 241, "62e9c27764d8a7a1e2fc08d35f43eef65efe75f7f6faa8b6eb6c4d77b4d577c8"),
        (0x6F5DEAEF, "E8", 0x6F5DEA00, 0x6F5DEB57, 110, "7a58e0b9aa1c81caf4734c176833f2e9b26a570cd6245e2593f80bb4bb3db36c"),
        (0x6F5E14E1, "E8", 0x6F5E1440, 0x6F5E14F3, 65, "73ccea14b118b718d3e85d69a788f24d5babee41253fda09f46123515711347d"),
        (0x6F5E2A92, "E8", 0x6F5E2960, 0x6F5E2B83, 187, "40f12b8484292f1716fa742cf71c780fc55bd5f8fdbc38f2b6f5c1459bae09b0"),
        (0x6F5E2E9E, "E8", 0x6F5E2E70, 0x6F5E2EAF, 23, "9196550118852354fa6320a0ccb3c7cd48b4de80d4b2adc673703a7f4b4a1fb1"),
        (0x6F66086E, "E8", 0x6F6607D0, 0x6F66089E, 60, "8ec0c2e82b22b7aab3b9f89c60718e85ad80904aa0d8ea816a02c485837d15e4"),
        (0x6F6609EF, "E8", 0x6F6609B0, 0x6F6609FC, 21, "c857fa4954568f8008205d135b4958aa7ed5d4441c8b77162e27ece1f47020f5"),
        (0x6F672F96, "E8", 0x6F672D60, 0x6F672FE8, 221, "6a323958ac8cbee4a17a684d370d6db5005ef498ba3bf2c0817d1e80821a0a9f"),
        (0x6F6780F2, "E8", 0x6F677EF0, 0x6F678146, 191, "8ca2b91bb9cf395c4f399a0e19ee43cd646baf3d6a2a290c4c3e8bc5726ef870"),
        (0x6F892664, "E8", 0x6F8925E0, 0x6F8926A8, 69, "f35636d1b30680509d80708d0b5e0db96d992be2004d8f9d99afab2adfa83090"),
        (0x6F892681, "E8", 0x6F8925E0, 0x6F8926A8, 69, "f35636d1b30680509d80708d0b5e0db96d992be2004d8f9d99afab2adfa83090"),
        (0x6F892699, "E8", 0x6F8925E0, 0x6F8926A8, 69, "f35636d1b30680509d80708d0b5e0db96d992be2004d8f9d99afab2adfa83090"),
    ],
    "E2": [
        (0x6F479AB9, "E8", 0x6F479A60, 0x6F479AED, 46, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
        (0x6F54DBF1, "E8", 0x6F54DBD0, 0x6F54DBFE, 14, "0098ca35462b5fd0653c7fd9ae0453c6d6dc06fcca66c339e44e740dd0fb5d2a"),
        (0x6F656A08, "E8", 0x6F6568B0, 0x6F656A3F, 125, "9e07f6833bd56b03ad1eaf6ea1f4614662243bdefb4f3542ea036ccadce4203f"),
        (0x6F6609C0, "E8", 0x6F6609B0, 0x6F6609FC, 21, "c857fa4954568f8008205d135b4958aa7ed5d4441c8b77162e27ece1f47020f5"),
        (0x6F66B61C, "E8", 0x6F66B600, 0x6F66B65E, 34, "fb803197451c37ebaa897512200dc98adb92c096efed86f4ef9a92f3be04bfed"),
        (0x6F67EEE7, "E8", 0x6F67EEE0, 0x6F67EF52, 37, "026dd7b07a83543bc1ac868b00adaa4ebf7abb0d437ba819859862e1d3235029"),
        (0x6F54DA9B, "E9", 0x6F54DA70, 0x6F54DAA2, 17, "819b29c2b2f47677b698e47a609426706ef188ffb9227a3027117d3fb1a51da6"),
        (0x6F673C0D, "E9", 0x6F673B30, 0x6F673C24, 76, "64ac7fbcb49c5e9524ceef9c32584e8fba8df9a83ac3866338950d1cdf8b6282"),
    ],
}
# ============ 五订单 id imm32 站表（oid, field, host, end, cnt, ins mn/op, off, sha） ============
IDSITES = [
    (0xD0163, 0x6F476F0E, 0x6F476CC0, 0x6F476F7B, 234, "push 0xd0163", 1, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3"),
    (0xD0163, 0x6F479AB1, 0x6F479A60, 0x6F479AED, 46, "cmp dword ptr [eax + 0x30], 0xd0163", 3, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
    (0xD0163, 0x6F47D596, 0x6F47D250, 0x6F47D7CC, 427, "push 0xd0163", 1, "78fa4d1a23e8ec5c1ce60ca2f536c74ed2d0a62c31ee02f66d78d3d51f5c3abb"),
    (0xD0163, 0x6F47E0C2, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0163", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0163, 0x6F47E0C7, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0163", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0163, 0x6F47E2B1, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0163", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0168, 0x6F476DAA, 0x6F476CC0, 0x6F476F7B, 234, "push 0xd0168", 1, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3"),
    (0xD0168, 0x6F476F20, 0x6F476CC0, 0x6F476F7B, 234, "push 0xd0168", 1, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3"),
    (0xD0168, 0x6F476F3F, 0x6F476CC0, 0x6F476F7B, 234, "push 0xd0168", 1, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3"),
    (0xD0168, 0x6F479A9A, 0x6F479A60, 0x6F479AED, 46, "cmp ecx, 0xd0168", 2, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
    (0xD0168, 0x6F47D5AE, 0x6F47D250, 0x6F47D7CC, 427, "push 0xd0168", 1, "78fa4d1a23e8ec5c1ce60ca2f536c74ed2d0a62c31ee02f66d78d3d51f5c3abb"),
    (0xD0168, 0x6F47E042, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0168", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0168, 0x6F47E047, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0168", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0168, 0x6F47E245, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0168", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0168, 0x6F48156E, 0x6F4813D0, 0x6F4815E1, 175, "push 0xd0168", 1, "0a09e934b4cf21b47b285c81802fb2eb09adbf549df18bb38f30f99835772e5e"),
    (0xD0169, 0x6F479A86, 0x6F479A60, 0x6F479AED, 46, "cmp ecx, 0xd0169", 2, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
    (0xD0169, 0x6F47D918, 0x6F47D7D0, 0x6F47D9B5, 158, "push 0xd0169", 1, "941779013fe153dc8eecf37062a3ad256ccebd44bcb0180b3e60f618ce25cedd"),
    (0xD0169, 0x6F47E062, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0169", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0169, 0x6F47E067, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0169", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD0169, 0x6F47E260, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd0169", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD016A, 0x6F476EE7, 0x6F476CC0, 0x6F476F7B, 234, "push 0xd016a", 1, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3"),
    (0xD016A, 0x6F479A7E, 0x6F479A60, 0x6F479AED, 46, "cmp ecx, 0xd016a", 2, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
    (0xD016A, 0x6F47D572, 0x6F47D250, 0x6F47D7CC, 427, "push 0xd016a", 1, "78fa4d1a23e8ec5c1ce60ca2f536c74ed2d0a62c31ee02f66d78d3d51f5c3abb"),
    (0xD016A, 0x6F47E082, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd016a", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD016A, 0x6F47E087, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd016a", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD016A, 0x6F47E27B, 0x6F47E020, 0x6F47E3F1, 333, "push 0xd016a", 1, "f253ec525ac052cd164ece97a3d55bcdf0b4ab6b65e607b7fbbb61cdc544f034"),
    (0xD016A, 0x6F481547, 0x6F4813D0, 0x6F4815E1, 175, "push 0xd016a", 1, "0a09e934b4cf21b47b285c81802fb2eb09adbf549df18bb38f30f99835772e5e"),
    (0xD016F, 0x6F476D98, 0x6F476CC0, 0x6F476F7B, 234, "push 0xd016f", 1, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3"),
    (0xD016F, 0x6F476EFC, 0x6F476CC0, 0x6F476F7B, 234, "push 0xd016f", 1, "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3"),
    (0xD016F, 0x6F479ACF, 0x6F479A60, 0x6F479AED, 46, "cmp dword ptr [eax + 0x30], 0xd016f", 3, "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160"),
    (0xD016F, 0x6F47D588, 0x6F47D250, 0x6F47D7CC, 427, "push 0xd016f", 1, "78fa4d1a23e8ec5c1ce60ca2f536c74ed2d0a62c31ee02f66d78d3d51f5c3abb"),
    (0xD016F, 0x6F48155C, 0x6F4813D0, 0x6F4815E1, 175, "push 0xd016f", 1, "0a09e934b4cf21b47b285c81802fb2eb09adbf549df18bb38f30f99835772e5e"),
    (0xD016F, 0x6F5DCFC7, 0x6F5DCF60, 0x6F5DD039, 69, "cmp ecx, 0xd016f", 2, "dc367ee880ca9b93477603dcc919b9e3bca414ed50849526c764b460e1bf8efe"),
    (0xD016F, 0x6F5DD1BA, 0x6F5DD080, 0x6F5DD222, 131, "cmp eax, 0xd016f", 1, "5cfde70514c1bbe5cebb6b8664875daabf596efa6f05f75821e46e52cd98d6dc"),
    (0xD016F, 0x6F5E1022, 0x6F5E0F80, 0x6F5E143D, 413, "push 0xd016f", 1, "3d785fa421ba01d83a8a699decf507de022e71c708f80d08097d05ddd1b6544f"),
    (0xD016F, 0x6F5E1027, 0x6F5E0F80, 0x6F5E143D, 413, "push 0xd016f", 1, "3d785fa421ba01d83a8a699decf507de022e71c708f80d08097d05ddd1b6544f"),
    (0xD016F, 0x6F5E1291, 0x6F5E0F80, 0x6F5E143D, 413, "push 0xd016f", 1, "3d785fa421ba01d83a8a699decf507de022e71c708f80d08097d05ddd1b6544f"),
    (0xD016F, 0x6F673BD1, 0x6F673B30, 0x6F673C24, 76, "cmp eax, 0xd016f", 1, "64ac7fbcb49c5e9524ceef9c32584e8fba8df9a83ac3866338950d1cdf8b6282"),
]
# ============ 分派器跳转表 25 项（生成器机械注入） ============
JT_EXP = [
    0x6F672F52,
    0x6F672F63,
    0x6F672F30,
    0x6F672F41,
    0x6F672E41,
    0x6F672E52,
    0x6F672E63,
    0x6F672E74,
    0x6F672E85,
    0x6F672E96,
    0x6F672EA7,
    0x6F672EB8,
    0x6F672EC9,
    0x6F672EDA,
    0x6F672EEB,
    0x6F672EFC,
    0x6F672F0D,
    0x6F672F1F,
    0x6F672F94,
    0x6F672F83,
    0x6F672FCF,
    0x6F672FBD,
    0x6F672F75,
    0x6F672FAC,
    0x6F672FE1,
]
SEL_EXP = "000102181818031818181818180405060708090a0b0c0d0e0f18181810181118181818181818181818181818181818181818181818181818181818181818181818181818181818181818181818181818181818181818181218131814181815181818181818181818181818181816181818181818181818181818181818181818181818181818181818181818181817"

# ============ 断言 ============
for _tg in ("A1", "A2", "B", "C", "D", "CB", "CB3", "CB5", "E1", "E2"):
    _e, _end, _cnt, _sha, _tcc, _tnext, _pcc, _pnext = BODIES[_tg]
    _seq = decomp(_e, _end - _e)
    ck("%s.seq_n" % _tg, len(_seq) == _cnt, "read=%d" % len(_seq))
    ck("%s.seq_tuples" % _tg, _seq == globals()["SEQ_" + _tg], "first=%s" % [i for i, (_g, _w) in enumerate(zip(_seq, globals()["SEQ_" + _tg])) if _g != _w][:1])
    ck("%s.body_sha256" % _tg, hashlib.sha256(raw(_e, _end - _e)).hexdigest() == _sha, "")
    ck("%s.tail_pad" % _tg, raw(_end, _tcc) == bytes.fromhex("cc") * _tcc and raw(_end + _tcc, 3).hex() == _tnext, "tail cc x%d＋tail_next" % _tcc)
    ck("%s.pre_pad" % _tg, raw(_e - _pcc, _pcc) == bytes.fromhex("cc") * _pcc and raw(_e - _pcc - 3, 3).hex() == _pnext, "pre cc x%d＋pre_next" % _pcc)
    _st, _dw = census(_e)
    _rows = CALLERS.get(_tg, [])
    ck("%s.census_e8" % _tg, sorted(s for s, k in _st if k == "E8") == sorted(s for s, k, *_ in _rows if k == "E8"), "read=%d" % len(_st))
    ck("%s.census_e9" % _tg, sorted(s for s, k in _st if k == "E9") == sorted(s for s, k, *_ in _rows if k == "E9"), "")
    ck("%s.dword_zero" % _tg, _dw == ([(0x6F8A5953, ".text")] if _tg == "CB" else ([(0x6F89040F, ".text")] if _tg == "CB3" else ([(0x6F8A0F93, ".text")] if _tg == "CB5" else []))), "read=%s" % [(hex(x), s) for x, s in _dw])
# 既有钉零漂移：XH FUN_6f479a60（R552）＋CB7 FUN_6f8a5e90（e0250:1653 AI 布点回调体·引用即闭）
for _tg in ("XH", "CB7"):
    _e, _end, _cnt, _sha, _tcc, _tnext, _pcc, _pnext = BODIES[_tg]
    ck("%s.body_sha256" % _tg, hashlib.sha256(raw(_e, _end - _e)).hexdigest() == _sha and len(decomp(_e, _end - _e)) == _cnt, "extent/sha 零漂移")
    ck("%s.tail_pad" % _tg, raw(_end, _tcc) == bytes.fromhex("cc") * _tcc and raw(_end + _tcc, 3).hex() == _tnext, "")
_st, _dw = census(0x6F8A5E90)
ck("CB7.refs", _st == [] and _dw == [(0x6F8AD15C, ".text"), (0x6F8AD192, ".text")], "read=%s" % [(hex(x), s) for x, s in _dw])
# caller 站 containment：宿主定窗线性解码末条恰止于 end·站址在指令边界·站 opcode＋rel32 目标＝体入口·宿主 sha/条数
N_ROWS = 0
for _tg, _rows in CALLERS.items():
    _entry = BODIES[_tg][0]
    for (_s, _k, _host, _end, _cnt, _hsha) in _rows:
        N_ROWS += 1
        _seq = decomp(_host, _end - _host)
        ck("%s.host_end_%x" % (_tg, _s), ends_at(_seq, _end), "宿主 [0x%x,0x%x) 末条恰止于 end" % (_host, _end))
        ck("%s.host_sha_%x" % (_tg, _s), hashlib.sha256(raw(_host, _end - _host)).hexdigest() == _hsha and len(_seq) == _cnt, "宿主 sha＋条数")
        ck("%s.boundary_%x" % (_tg, _s), on_boundary(_seq, _s), "站址在宿主线性解码的指令边界上")
        ck("%s.target_%x" % (_tg, _s), raw(_s, 1) == (b"\xe8" if _k == "E8" else b"\xe9") and _s + 5 + struct.unpack("<i", raw(_s + 1, 4))[0] == _entry, "站 opcode＋rel32 目标")
ck("CALLERS.total", N_ROWS == 93, "read=%d" % N_ROWS)
# XH caller 两站宿主 containment 补核（R552 仅区间不等式·本窗补边界＋opcode）
_c = decomp(0x6F476CC0, 0x2BB)
_b = decomp(0x6F47FB50, 0x22B)
ck("XH.caller_c", on_boundary(_c, 0x6F476D13) and raw(0x6F476D13, 1) == b"\xe8" and 0x6F476D18 + struct.unpack("<i", raw(0x6F476D14, 4))[0] == 0x6F479A60, "0x6f476d13∈FUN_6f476cc0 站边界＋call XH")
ck("XH.caller_b", on_boundary(_b, 0x6F47FD33) and raw(0x6F47FD33, 1) == b"\xe8" and 0x6F47FD38 + struct.unpack("<i", raw(0x6F47FD34, 4))[0] == 0x6F479A60, "0x6f47fd33∈FUN_6f47fb50 站边界＋call XH")
# ============ 钉值（字节＝二进制现读·期望串生成期已校） ============
pin("A1.prologue", 0x6F5DD920, "558bec5357", "push ebp|mov ebp, esp|push ebx|push edi")
pin("A1.owner_lazy", 0x6F5DD925, "8bf98b5f3085db7507e8adb1a5ff8bd8", "mov edi, ecx|mov ebx, dword ptr [edi + 0x30]|test ebx, ebx|jne 0x6f5dd935|call 0x6f038ae0|mov ebx, eax")
pin("A1.gate_7c", 0x6F5DD935, "837f7c007e08", "cmp dword ptr [edi + 0x7c], 0|jle 0x6f5dd943")
pin("A1.ret0", 0x6F5DD93B, "5f33c05b5dc20800", "pop edi|xor eax, eax|pop ebx|pop ebp|ret 8")
pin("A1.flag_200", 0x6F5DD949, "f7472000020000", "test dword ptr [edi + 0x20], 0x200")
pin("A1.setg_3c", 0x6F5DD952, "33c039473c0f9fc083", "xor eax, eax|cmp dword ptr [edi + 0x3c], eax|setg al")
pin("A1.arg1_overwrite", 0x6F5DD95A, "837d0c00894508750485c0747e", "cmp dword ptr [ebp + 0xc], 0|mov dword ptr [ebp + 8], eax|jne 0x6f5dd967|test eax, eax|je 0x6f5dd9e5")
pin("A1.tag_BUsl", 0x6F5DD967, "566a016a016a006a00686c7355428bcbe8c41ae9ff", "push esi|push 1|push 1|push 0|push 0|push 0x4255736c|mov ecx, ebx|call 0x6f46f440")
pin("A1.call_4f7b30", 0x6F5DD97C, "6a016a016a006a018bf0e8a5a1f1ff", "push 1|push 1|push 0|push 1|mov esi, eax|call 0x6f4f7b30")
pin("A1.second_46f440", 0x6F5DD98B, "508bcbe8ad1ae9ff", "push eax|mov ecx, ebx|call 0x6f46f440")
pin("A1.sel", 0x6F5DD993, "85f65e750e85c07406f6402080750433c9eb05b901000000", "test esi, esi|pop esi|jne 0x6f5dd9a6|test eax, eax|je 0x6f5dd9a2|test byte ptr [eax + 0x20], 0x80|jne 0x6f5dd9a6|xor ecx, ecx|jmp 0x6f5dd9ab|mov ecx, 1")
pin("A1.count_adj", 0x6F5DD9BB, "8b473c85c97401488b4b5cf7c100001000750e837b54007f08f7c10000200074014885c00f8f56ffffff", "mov eax, dword ptr [edi + 0x3c]|test ecx, ecx|je 0x6f5dd9c3|dec eax|mov ecx, dword ptr [ebx + 0x5c]|test ecx, 0x100000|jne 0x6f5dd9dc|cmp dword ptr [ebx + 0x54], 0|jg 0x6f5dd9dc|test ecx, 0x200000|je 0x6f5dd9dd|dec eax|test eax, eax|jg 0x6f5dd93b")
pin("A1.ret1", 0x6F5DD9E5, "5fb8010000005b5dc20800", "pop edi|mov eax, 1|pop ebx|pop ebp|ret 8")
pin("A2.prologue_ret0", 0x6F5DD9F0, "568bf2578bf985f675055f33c05ec3", "push esi|mov esi, edx|push edi|mov edi, ecx|test esi, esi|jne 0x6f5dd9ff|pop edi|xor eax, eax|pop esi|ret")
pin("A2.gates", 0x6F5DD9FF, "f786480200000004000075eff7465c0000000875e683beec0100000074dd", "test dword ptr [esi + 0x248], 0x400|jne 0x6f5dd9fa|test dword ptr [esi + 0x5c], 0x8000000|jne 0x6f5dd9fa|cmp dword ptr [esi + 0x1ec], 0|je 0x6f5dd9fa")
pin("A2.probe_calls", 0x6F5DDA1D, "8bcee86cae08008d8800010000e831bea5ff85c075c7", "mov ecx, esi|call 0x6f668890|lea ecx, [eax + 0x100]|call 0x6f039860|test eax, eax|jne 0x6f5dd9fa")
pin("A2.call_66e630", 0x6F5DDA33, "568bcfe8f50b090085c075bb", "push esi|mov ecx, edi|call 0x6f66e630|test eax, eax|jne 0x6f5dd9fa")
pin("A2.tag_Arwp", 0x6F5DDA3F, "6a016a01505068707277418bcee8ef19e9ff85c0740b", "push 1|push 1|push eax|push eax|push 0x41777270|mov ecx, esi|call 0x6f46f440|test eax, eax|je 0x6f5dda60")
pin("A2.call_41e160", 0x6F5DDA55, "8bc8e80407e4ff85c0759a", "mov ecx, eax|call 0x6f41e160|test eax, eax|jne 0x6f5dd9fa")
pin("A2.ret1", 0x6F5DDA60, "5fb8010000005ec3", "pop edi|mov eax, 1|pop esi|ret")
pin("B.seh_frame", 0x6F47FB53, "6aff68885c8f6f64a1000000005083ec38", "push -1|push 0x6f8f5c88|mov eax, dword ptr fs:[0]|push eax|sub esp, 0x38")
pin("B.gate_bit2", 0x6F47FB7A, "f6462004", "test byte ptr [esi + 0x20], 4")
pin("B.owner_vt_ec", 0x6F47FB84, "8b7e3085ff7507e8508fbbff8bf88b178bcfff92ec00000083f80c", "mov edi, dword ptr [esi + 0x30]|test edi, edi|jne 0x6f47fb92|call 0x6f038ae0|mov edi, eax|mov edx, dword ptr [edi]|mov ecx, edi|call dword ptr [edx + 0xec]|cmp eax, 0xc")
pin("B.faf0_call", 0x6F47FBA7, "6a008bcee840ffffff", "push 0|mov ecx, esi|call 0x6f47faf0")
pin("B.handle_6c", 0x6F47FBEC, "8b46708d4e6c2301", "mov eax, dword ptr [esi + 0x70]|lea ecx, [esi + 0x6c]|and eax, dword ptr [ecx]")
pin("B.resolve_6c", 0x6F47FBF9, "33dbeb07e84e45bcff8bd8", "xor ebx, ebx|jmp 0x6f47fc04|call 0x6f044150|mov ebx, eax")
pin("B.err_obj", 0x6F47FC04, "538d4d0ce8839ad3ff8b4d0c", "push ebx|lea ecx, [ebp + 0xc]|call 0x6f1b9690|mov ecx, dword ptr [ebp + 0xc]")
pin("B.slot_823c", 0x6F47FC36, "683c82bb6f", "push 0x6fbb823c")
pin("B.call_d840", 0x6F47FC3B, "8d4df0518bc8e8fadbbbff508d45e88bce50", "lea ecx, [ebp - 0x10]|push ecx|mov ecx, eax|call 0x6f03d840|push eax|lea eax, [ebp - 0x18]|mov ecx, esi|push eax")
pin("B.call_d3_softadd", 0x6F47FC4D, "e83eb2ffff8bd08d4de4e8742dbdff8bd08d4de0e86a2dbdff", "call 0x6f47ae90|mov edx, eax|lea ecx, [ebp - 0x1c]|call 0x6f0529d0|mov edx, eax|lea ecx, [ebp - 0x20]|call 0x6f0529d0")
pin("B.copy_pos", 0x6F47FC8F, "f30f7e45bc8b45d0660fd645d48945dcc745f001000000c7", "movq xmm0, qword ptr [ebp - 0x44]|mov eax, dword ptr [ebp - 0x30]|movq qword ptr [ebp - 0x2c], xmm0|mov dword ptr [ebp - 0x24], eax|mov dword ptr [ebp - 0x10], 1")
pin("B.release", 0x6F47FCB1, "ff490475048b01ff10", "dec dword ptr [ecx + 4]|jne 0x6f47fcba|mov eax, dword ptr [ecx]|call dword ptr [eax]")
pin("B.clear_40000", 0x6F47FCBA, "816620fffffbff", "and dword ptr [esi + 0x20], 0xfffbffff")
pin("B.issue_check", 0x6F47FCE6, "8b467c23467883f8ff742a8d4e78e85744bcff85c0741e", "mov eax, dword ptr [esi + 0x7c]|and eax, dword ptr [esi + 0x78]|cmp eax, -1|je 0x6f47fd1b|lea ecx, [esi + 0x78]|call 0x6f044150|test eax, eax|je 0x6f47fd1b")
pin("B.err91b0", 0x6F47FCFD, "6a006a01508bcee8a794ffff85c0740e", "push 0|push 1|push eax|mov ecx, esi|call 0x6f4791b0|test eax, eax|je 0x6f47fd1b")
pin("B.reset_78", 0x6F47FD0D, "c74678ffffffffc7467cffffffff", "mov dword ptr [esi + 0x78], 0xffffffff|mov dword ptr [esi + 0x7c], 0xffffffff")
pin("B.owner_calls", 0x6F47FD1B, "6a028bcfe8cc711f008bcfe8d5d31f00", "push 2|mov ecx, edi|call 0x6f676ef0|mov ecx, edi|call 0x6f67d100")
pin("B.xh_gate", 0x6F47FD2B, "f646200474368bcee8289dffff836620fb85c07427", "test byte ptr [esi + 0x20], 4|je 0x6f47fd67|mov ecx, esi|call 0x6f479a60|and dword ptr [esi + 0x20], 0xfffffffb|test eax, eax|je 0x6f47fd67")
pin("B.issue_d016c", 0x6F47FD46, "6a008d45ec8bcf508d45d8508d45d450686c010d00e8904c1f00", "push 0|lea eax, [ebp - 0x14]|mov ecx, edi|push eax|lea eax, [ebp - 0x28]|push eax|lea eax, [ebp - 0x2c]|push eax|push 0xd016c|call 0x6f6749f0")
pin("B.tail_6607d0", 0x6F47FD60, "8bcfe8690a1e00", "mov ecx, edi|call 0x6f6607d0")
pin("B.ret8", 0x6F47FD67, "8b4df464890d00000000595f5e5b8be55dc20800", "mov ecx, dword ptr [ebp - 0xc]|mov dword ptr fs:[0], ecx|pop ecx|pop edi|pop esi|pop ebx|mov esp, ebp|pop ebp|ret 8")
pin("C.xh_call", 0x6F476D0A, "8bcbe8df3900008bcbe8482d000085c00f8452020000", "mov ecx, ebx|call 0x6f47a6f0|mov ecx, ebx|call 0x6f479a60|test eax, eax|je 0x6f476f72")
pin("C.range_probe", 0x6F476D20, "568d45fc8bcb50e8c4400000", "push esi|lea eax, [ebp - 4]|mov ecx, ebx|push eax|call 0x6f47adf0")
pin("C.clamp", 0x6F476D2C, "f30f1005fc79be6f8d4dfc0f2f45fcb8fc79be6f0f46c18bcb8b008945fc", "movss xmm0, dword ptr [0x6fbe79fc]|lea ecx, [ebp - 4]|comiss xmm0, dword ptr [ebp - 4]|mov eax, 0x6fbe79fc|cmovbe eax, ecx|mov ecx, ebx|mov eax, dword ptr [eax]|mov dword ptr [ebp - 4], eax")
pin("C.ad30", 0x6F476D4A, "e8e13f00008bf0", "call 0x6f47ad30|mov esi, eax")
pin("C.range_cmp", 0x6F476D6C, "8b750885c07513568bcbe8a54300008bc8e89e7d1f0085c07408", "mov esi, dword ptr [ebp + 8]|test eax, eax|jne 0x6f476d86|push esi|mov ecx, ebx|call 0x6f47b120|mov ecx, eax|call 0x6f66eb20|test eax, eax|je 0x6f476d8e")
pin("C.issue_d016f_a", 0x6F476D86, "a17894b56f8945fc6a008d45fc8bcf5056686f010d00e8dfe11f00", "mov eax, dword ptr [0x6fb59478]|mov dword ptr [ebp - 4], eax|push 0|lea eax, [ebp - 4]|mov ecx, edi|push eax|push esi|push 0xd016f|call 0x6f674f80")
pin("C.issue_d0168_a", 0x6F476DA1, "6a0068d481bb6f566868010d008bcfe8cbe11f008bcfe8149a1e00", "push 0|push 0x6fbb81d4|push esi|push 0xd0168|mov ecx, edi|call 0x6f674f80|mov ecx, edi|call 0x6f6607d0")
pin("C.ret4_a", 0x6F476DBC, "5f5e5b8be55dc20400", "pop edi|pop esi|pop ebx|mov esp, ebp|pop ebp|ret 4")
pin("C.flag_gates", 0x6F476DC5, "8b4320a9000800007414ff75088d4b78e8a6f8d8ff5f5e5b8be55dc20400", "mov eax, dword ptr [ebx + 0x20]|test eax, 0x800|je 0x6f476de3|push dword ptr [ebp + 8]|lea ecx, [ebx + 0x78]|call 0x6f206680|pop edi|pop esi|pop ebx|mov esp, ebp|pop ebp|ret 4")
pin("C.flag2", 0x6F476DE3, "a9000000027410a90004000075096a008bcbe8f68c0000", "test eax, 0x2000000|je 0x6f476dfa|test eax, 0x400|jne 0x6f476dfa|push 0|mov ecx, ebx|call 0x6f47faf0")
pin("C.timer_194", 0x6F476DFA, "8bb7940100008975fc83fe017408568bcfe860e21f0085f67556", "mov esi, dword ptr [edi + 0x194]|mov dword ptr [ebp - 4], esi|cmp esi, 1|je 0x6f476e10|push esi|mov ecx, edi|call 0x6f675070|test esi, esi|jne 0x6f476e6a")
pin("C.issue_d014b", 0x6F476E14, "684b010d008bcfe8d0d91f008d45e08bcf50", "push 0xd014b|mov ecx, edi|call 0x6f6747f0|lea eax, [ebp - 0x20]|mov ecx, edi|push eax")
pin("C.point_d016c", 0x6F476E46, "568945f48d45f068007abe6f508d45ec50686c010d00e88fdb1f00", "push esi|mov dword ptr [ebp - 0xc], eax|lea eax, [ebp - 0x10]|push 0x6fbe7a00|push eax|lea eax, [ebp - 0x14]|push eax|push 0xd016c|call 0x6f6749f0")
pin("C.timer7", 0x6F476E61, "6a078bcfe806e21f00ff", "push 7|mov ecx, edi|call 0x6f675070")
pin("C.range_probe_b", 0x6F476E6A, "ff75088d45f88bcb50e8783f0000", "push dword ptr [ebp + 8]|lea eax, [ebp - 8]|mov ecx, ebx|push eax|call 0x6f47adf0")
pin("C.issue_d0148_16a", 0x6F476EDA, "6848010d008bcfe80ad91f00686a010d008bcfe8fed81f00", "push 0xd0148|mov ecx, edi|call 0x6f6747f0|push 0xd016a|mov ecx, edi|call 0x6f6747f0")
pin("C.issue_d016f_b", 0x6F476EF2, "6a008d45f88bcf5056686f010d00e87be01f00", "push 0|lea eax, [ebp - 8]|mov ecx, edi|push eax|push esi|push 0xd016f|call 0x6f674f80")
pin("C.sel_1", 0x6F476F05, "837dfc018bcf7429", "cmp dword ptr [ebp - 4], 1|mov ecx, edi|je 0x6f476f36")
pin("C.issue_d0163", 0x6F476F0D, "6863010d00e8d9d81f006a", "push 0xd0163|call 0x6f6747f0")
pin("C.issue_d0168_b", 0x6F476F17, "6a0068d481bb6f566868010d008bcfe855e01f006a018bcfe83ce11f00eb12", "push 0|push 0x6fbb81d4|push esi|push 0xd0168|mov ecx, edi|call 0x6f674f80|push 1|mov ecx, edi|call 0x6f675070|jmp 0x6f476f48")
pin("C.issue_d0168_c", 0x6F476F36, "6a0068d481bb6f566868010d00e838e01f00", "push 0|push 0x6fbb81d4|push esi|push 0xd0168|call 0x6f674f80")
pin("C.pair_19c", 0x6F476F48, "8b87a00100008d8f9c010000230183f8ff7409e8f0d1bcff85c07507", "mov eax, dword ptr [edi + 0x1a0]|lea ecx, [edi + 0x19c]|and eax, dword ptr [ecx]|cmp eax, -1|je 0x6f476f64|call 0x6f044150|test eax, eax|jne 0x6f476f6b")
pin("C.anim_reset", 0x6F476F64, "8bcbe88512f6ff8bcfe85e981e00", "mov ecx, ebx|call 0x6f3d81f0|mov ecx, edi|call 0x6f6607d0")
pin("C.ret4_tail", 0x6F476F72, "5f5e5b8be55dc20400", "pop edi|pop esi|pop ebx|mov esp, ebp|pop ebp|ret 4")
pin("D.seh", 0x6F8A58C3, "6aff68b81f946f64a1000000005083ec0c", "push -1|push 0x6f941fb8|mov eax, dword ptr fs:[0]|push eax|sub esp, 0xc")
pin("D.flag_1000", 0x6F8A58E6, "8bf1814e6c001000008d8e14010000", "mov esi, ecx|or dword ptr [esi + 0x6c], 0x1000|lea ecx, [esi + 0x114]")
pin("D.pair_114", 0x6F8A58F5, "8b0123410483f8ff7409", "mov eax, dword ptr [ecx]|and eax, dword ptr [ecx + 4]|cmp eax, -1|je 0x6f8a5908")
pin("D.enum_args", 0x6F8A592D, "a1d481bb6f6a1fa35419bf6fa35819bf6fa35c19bf6f8d464450ff358c82bb6f6a08ff766868b05a8a6fe804b7dbff83c418", "mov eax, dword ptr [0x6fbb81d4]|push 0x1f|mov dword ptr [0x6fbf1954], eax|mov dword ptr [0x6fbf1958], eax|mov dword ptr [0x6fbf195c], eax|lea eax, [esi + 0x44]|push eax|push dword ptr [0x6fbb828c]|push 8|push dword ptr [esi + 0x68]|push 0x6f8a5ab0|call 0x6f661060|add esp, 0x18")
pin("D.thresh1", 0x6F8A595F, "8d4decba5c19bf6f682c19bf6fe86fce7afff30f10055819bf6f0f2f000f8612010000", "lea ecx, [ebp - 0x14]|mov edx, 0x6fbf195c|push 0x6fbf192c|call 0x6f0527e0|movss xmm0, dword ptr [0x6fbf1958]|comiss xmm0, dword ptr [eax]|jbe 0x6f8a5a94")
pin("D.thresh2", 0x6F8A5982, "f30f10055419bf6f0f2f05d481bb6f0f8304010000682819bf6fba5c19bf6f", "movss xmm0, dword ptr [0x6fbf1954]|comiss xmm0, dword ptr [0x6fbb81d4]|jae 0x6f8a5a9b|push 0x6fbf1928|mov edx, 0x6fbf195c")
pin("D.thresh3", 0x6F8A59A1, "8d4dece837ce7afff30f10055819bf6f0f2f000f87e1000000", "lea ecx, [ebp - 0x14]|call 0x6f0527e0|movss xmm0, dword ptr [0x6fbf1958]|comiss xmm0, dword ptr [eax]|ja 0x6f8a5a9b")
pin("D.pair_ac", 0x6F8A59BA, "8b86b00000008d8eac000000230183f8ff750433c0eb05", "mov eax, dword ptr [esi + 0xb0]|lea ecx, [esi + 0xac]|and eax, dword ptr [ecx]|cmp eax, -1|jne 0x6f8a59d1|xor eax, eax|jmp 0x6f8a59d6")
pin("D.chain_head", 0x6F8A59D6, "508d4df0e8211ecfff8b4df0c745fc00000000", "push eax|lea ecx, [ebp - 0x10]|call 0x6f597800|mov ecx, dword ptr [ebp - 0x10]|mov dword ptr [ebp - 4], 0")
pin("D.loop_head", 0x6F8A5A00, "8b4130c1e81883c0bf83f819771f", "mov eax, dword ptr [ecx + 0x30]|shr eax, 0x18|add eax, -0x41|cmp eax, 0x19|ja 0x6f8a5a2d")
pin("D.loop_flag", 0x6F8A5A0E, "f7415c0000004075168d45e850e8d035affff30f10000f2f054419bf6f7762", "test dword ptr [ecx + 0x5c], 0x40000000|jne 0x6f8a5a2d|lea eax, [ebp - 0x18]|push eax|call 0x6f398ff0|movss xmm0, dword ptr [eax]|comiss xmm0, dword ptr [0x6fbf1944]|ja 0x6f8a5a8f")
pin("D.next", 0x6F8A5A2D, "8b4df083c1248b4104230183f8ff750433c0eb05e80ae779ff508d4df0e891e7cfff8b4df085c9740ee8853079ff8bc885c9759f", "mov ecx, dword ptr [ebp - 0x10]|add ecx, 0x24|mov eax, dword ptr [ecx + 4]|and eax, dword ptr [ecx]|cmp eax, -1|jne 0x6f8a5a41|xor eax, eax|jmp 0x6f8a5a46|call 0x6f044150|push eax|lea ecx, [ebp - 0x10]|call 0x6f5a41e0|mov ecx, dword ptr [ebp - 0x10]|test ecx, ecx|je 0x6f8a5a64|call 0x6f038ae0|mov ecx, eax|test ecx, ecx|jne 0x6f8a5a00")
pin("D.clear_flag_a", 0x6F8A5A64, "81666cffefffffc745fcffffffff85c97425", "and dword ptr [esi + 0x6c], 0xffffefff|mov dword ptr [ebp - 4], 0xffffffff|test ecx, ecx|je 0x6f8a5a9b")
pin("D.release", 0x6F8A5A76, "ff490475208b01ff108b4df464890d00000000595e8be55dc3", "dec dword ptr [ecx + 4]|jne 0x6f8a5a9b|mov eax, dword ptr [ecx]|call dword ptr [eax]|mov ecx, dword ptr [ebp - 0xc]|mov dword ptr fs:[0], ecx|pop ecx|pop esi|mov esp, ebp|pop ebp|ret")
pin("D.early_jmp", 0x6F8A5A8F, "8b4df0ebd7", "mov ecx, dword ptr [ebp - 0x10]|jmp 0x6f8a5a6b")
pin("D.clear_flag_b", 0x6F8A5A94, "81666cffefffff", "and dword ptr [esi + 0x6c], 0xffffefff")
pin("D.ret_tail", 0x6F8A5A9B, "8b4df464890d00000000595e8be55dc3", "mov ecx, dword ptr [ebp - 0xc]|mov dword ptr fs:[0], ecx|pop ecx|pop esi|mov esp, ebp|pop ebp|ret")
pin("CB.prologue", 0x6F8A5AB3, "83ec0c568bf1578bfa", "sub esp, 0xc|push esi|mov esi, ecx|push edi|mov edi, edx")
pin("CB.gate", 0x6F8A5ABC, "f7465c00000040", "test dword ptr [esi + 0x5c], 0x40000000")
pin("CB.class", 0x6F8A5AC9, "0fb6463383c0bf83f819", "movzx eax, byte ptr [esi + 0x33]|add eax, -0x41|cmp eax, 0x19")
pin("CB.path1_val", 0x6F8A5AD5, "8d45f850e81235afff508bcee83a1fdcff8bd08d4df4e8a0e07aff8bd08d4dfce8e6cc7aff8b0d3842be6f5657e809f591ff85c0", "lea eax, [ebp - 8]|push eax|call 0x6f398ff0|push eax|mov ecx, esi|call 0x6f667a20|mov edx, eax|lea ecx, [ebp - 0xc]|call 0x6f053b90|mov edx, eax|lea ecx, [ebp - 4]|call 0x6f0527e0|mov ecx, dword ptr [0x6fbe4238]|push esi|push edi|call 0x6f1c5010|test eax, eax")
pin("CB.path1_sub", 0x6F8A5B09, "8d4df48d45fcba5419bf6f507517e894cd7aff5f5e8b00a35419bf6fb8010000008be55dc3", "lea ecx, [ebp - 0xc]|lea eax, [ebp - 4]|mov edx, 0x6fbf1954|push eax|jne 0x6f8a5b2e|call 0x6f0528b0|pop edi|pop esi|mov eax, dword ptr [eax]|mov dword ptr [0x6fbf1954], eax|mov eax, 1|mov esp, ebp|pop ebp|ret")
pin("CB.path1_add", 0x6F8A5B2E, "e89dce7aff5f5e8b00a35419bf6fb8010000008be55dc3", "call 0x6f0529d0|pop edi|pop esi|mov eax, dword ptr [eax]|mov dword ptr [0x6fbf1954], eax|mov eax, 1|mov esp, ebp|pop ebp|ret")
pin("CB.path2_val", 0x6F8A5B45, "8d45f450e8a234afff508bcee8ca1edcff8bd08d4df8e830e07aff8bd08d4dfce876cc7aff8b0d3842be6f5657e899f491ff85c0755c", "lea eax, [ebp - 0xc]|push eax|call 0x6f398ff0|push eax|mov ecx, esi|call 0x6f667a20|mov edx, eax|lea ecx, [ebp - 8]|call 0x6f053b90|mov edx, eax|lea ecx, [ebp - 4]|call 0x6f0527e0|mov ecx, dword ptr [0x6fbe4238]|push esi|push edi|call 0x6f1c5010|test eax, eax|jne 0x6f8a5bd7")
pin("CB.path2_vt", 0x6F8A5B7B, "8b068bceff90ec00000083f80c8d4df48d45fc", "mov eax, dword ptr [esi]|mov ecx, esi|call dword ptr [eax + 0xec]|cmp eax, 0xc|lea ecx, [ebp - 0xc]|lea eax, [ebp - 4]")
pin("CB.path2_ge", 0x6F8A5B8E, "507c2aba0c94b56fe845cc7aff50ba5c19bf6f8d4df8e827ce7aff5f5e8b00a35c19bf6fb8010000008be55dc3", "push eax|jl 0x6f8a5bbb|mov edx, 0x6fb5940c|call 0x6f0527e0|push eax|mov edx, 0x6fbf195c|lea ecx, [ebp - 8]|call 0x6f0529d0|pop edi|pop esi|mov eax, dword ptr [eax]|mov dword ptr [0x6fbf195c], eax|mov eax, 1|mov esp, ebp|pop ebp|ret")
pin("CB.path2_lt", 0x6F8A5BBB, "ba5c19bf6fe80bce7aff5f5e8b00a35c19bf6fb8010000008be55dc3", "mov edx, 0x6fbf195c|call 0x6f0529d0|pop edi|pop esi|mov eax, dword ptr [eax]|mov dword ptr [0x6fbf195c], eax|mov eax, 1|mov esp, ebp|pop ebp|ret")
pin("CB.path2_rel", 0x6F8A5BD7, "8d45fcba5819bf6f508d4df4e8e8cd7aff8b00a35819bf6f", "lea eax, [ebp - 4]|mov edx, 0x6fbf1958|push eax|lea ecx, [ebp - 0xc]|call 0x6f0529d0|mov eax, dword ptr [eax]|mov dword ptr [0x6fbf1958], eax")
pin("CB.ret1", 0x6F8A5BEF, "5fb8010000005e8be55dc3", "pop edi|mov eax, 1|pop esi|mov esp, ebp|pop ebp|ret")
pin("CB3.body", 0x6F88EAE0, "f6814802000040750f8179306c6f67757406b801000000c3c7056018bf6f0100000033c0c3", "test byte ptr [ecx + 0x248], 0x40|jne 0x6f88eaf8|cmp dword ptr [ecx + 0x30], 0x75676f6c|je 0x6f88eaf8|mov eax, 1|ret|mov dword ptr [0x6fbf1860], 1|xor eax, eax|ret")
pin("CB5.body", 0x6F89AC30, "8b81f0010000568bf285c0741a8d486ce81bec79ff40992bc2d1f883c0040106b8010000005ec3e8a4c4dcff0106b8010000005ec3", "mov eax, dword ptr [ecx + 0x1f0]|push esi|mov esi, edx|test eax, eax|je 0x6f89ac57|lea ecx, [eax + 0x6c]|call 0x6f039860|inc eax|cdq|sub eax, edx|sar eax, 1|add eax, 4|add dword ptr [esi], eax|mov eax, 1|pop esi|ret|call 0x6f667100|add dword ptr [esi], eax|mov eax, 1|pop esi|ret")
pin("E1.head", 0x6F673B30, "538bd98b8378010000238374010000568db3740100005783f8ff", "push ebx|mov ebx, ecx|mov eax, dword ptr [ebx + 0x178]|and eax, dword ptr [ebx + 0x174]|push esi|lea esi, [ebx + 0x174]|push edi|cmp eax, -1")
pin("E1.resolve", 0x6F673B4A, "0f84c20000008bcee8f9059dff8bf885ff0f84b1000000", "je 0x6f673c12|mov ecx, esi|call 0x6f044150|mov edi, eax|test edi, edi|je 0x6f673c12")
pin("E1.next_pair", 0x6F673B61, "8b4f28234f2483f9ff7438", "mov ecx, dword ptr [edi + 0x28]|and ecx, dword ptr [edi + 0x24]|cmp ecx, -1|je 0x6f673ba4")
pin("E1.next_resolve", 0x6F673B6C, "8d4f24e8dc059dff85c0742c8b50108b480ce8cd379cff85c0741d", "lea ecx, [edi + 0x24]|call 0x6f044150|test eax, eax|je 0x6f673ba4|mov edx, dword ptr [eax + 0x10]|mov ecx, dword ptr [eax + 0xc]|call 0x6f037350|test eax, eax|je 0x6f673ba4")
pin("E1.lga_copy", 0x6F673B87, "33c981780c6c67612b0f44c885c9740d8b411489068b4118894604eb0dc74604ffffffffc706ffffffff", "xor ecx, ecx|cmp dword ptr [eax + 0xc], 0x2b61676c|cmove ecx, eax|test ecx, ecx|je 0x6f673ba4|mov eax, dword ptr [ecx + 0x14]|mov dword ptr [esi], eax|mov eax, dword ptr [ecx + 0x18]|mov dword ptr [esi + 4], eax|jmp 0x6f673bb1|mov dword ptr [esi + 4], 0xffffffff|mov dword ptr [esi], 0xffffffff")
pin("E1.id_chain", 0x6F673BB1, "8b47303d6b010d00743f3d6c010d0074383d6d010d0074313d6e010d00742a3d6f010d0074233d71010d00741c3d70010d0074153d72010d00740e3d74010d0074073d73010d0075078bcbe84f2efeff", "mov eax, dword ptr [edi + 0x30]|cmp eax, 0xd016b|je 0x6f673bfa|cmp eax, 0xd016c|je 0x6f673bfa|cmp eax, 0xd016d|je 0x6f673bfa|cmp eax, 0xd016e|je 0x6f673bfa|cmp eax, 0xd016f|je 0x6f673bfa|cmp eax, 0xd0171|je 0x6f673bfa|cmp eax, 0xd0170|je 0x6f673bfa|cmp eax, 0xd0172|je 0x6f673bfa|cmp eax, 0xd0174|je 0x6f673bfa|cmp eax, 0xd0173|jne 0x6f673c01|mov ecx, ebx|call 0x6f656a50")
pin("E1.release_tail", 0x6F673C08, "5f5e8bcb5be9eecdfeff", "pop edi|pop esi|mov ecx, ebx|pop ebx|jmp 0x6f660a00")
pin("E1.err_tail", 0x6F673C12, "5f5eba03000000b94ccea46f5be9dc8eb1ff", "pop edi|pop esi|mov edx, 3|mov ecx, 0x6fa4ce4c|pop ebx|jmp 0x6f18cb00")
pin("E2.body", 0x6F660A00, "568bf18d8e80010000e8e22a9efff6868002000040740e8bcee83273010083a680020000bf5ec3", "push esi|mov esi, ecx|lea ecx, [esi + 0x180]|call 0x6f0434f0|test byte ptr [esi + 0x280], 0x40|je 0x6f660a25|mov ecx, esi|call 0x6f677d50|and dword ptr [esi + 0x280], 0xffffffbf|pop esi|ret")
pin("DSP.dispatch", 0x6F672E23, "2d46010d003d8e0000000f87ae0100000fb6804c30676fff2485e82f676f", "sub eax, 0xd0146|cmp eax, 0x8e|ja 0x6f672fe1|movzx eax, byte ptr [eax + 0x6f67304c]|jmp dword ptr [eax*4 + 0x6f672fe8]")
pin("DSP.default_arm", 0x6F672FE1, "33c05e5dc20400", "xor eax, eax|pop esi|pop ebp|ret 4")
pin("DSP.arm_d019d", 0x6F672F94, "8bcee8950b00008bcee82ed8feffb8010000005e5dc20400", "mov ecx, esi|call 0x6f673b30|mov ecx, esi|call 0x6f6607d0|mov eax, 1|pop esi|pop ebp|ret 4")
# ---- A1 无缝界证据（线性 walk 缝合假界勘正：真尾 0x6f5dd9f0·次体自有 census）
ck("A1.seam", raw(0x6F5DD9F0, 1) != bytes.fromhex("cc") and raw(0x6F5DD9ED, 3) == bytes.fromhex("c20800"), "A1 尾 ret 8 后零填充直落次序言")
_a1 = decomp(0x6F5DD920, 0xD0)
_a2 = decomp(0x6F5DD9F0, 0x78)
_tg1 = [int(o, 16) for (a, h, m, o) in _a1 if m in ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe", "js", "jns", "jo", "jno", "jp", "jnp") and o.startswith("0x")]
_tg2 = [int(o, 16) for (a, h, m, o) in _a2 if m in ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe", "js", "jns", "jo", "jno", "jp", "jnp") and o.startswith("0x")]
ck("A1.branch_domain", max(_tg1) == 0x6F5DD9E5 and min(_tg2) == 0x6F5DD9FA, "A1 分支目标全在 0x6f5dd9f0 前·A2 分支目标全在 0x6f5dd9f0 后")
_st, _ = census(0x6F5DD9F0)
ck("A2.own_census", sorted(s for s, k in _st) == [0x6F5DE63B, 0x6F5E0B24], "次体自有 caller＝独立函数")
# ---- SEH handler funclet 头（标准 __ehhandler 形）
pin("B.handler_funclet", 0x6F8F5C88, "8b5424088d420c", "mov edx,[esp+8]; lea eax,[edx+0xc]")
pin("D.handler_funclet", 0x6F941FB8, "8b5424088d420c", "mov edx,[esp+8]; lea eax,[edx+0xc]")
# ---- BSS 软浮点常量：静态初始化函数表（.rdata 槽→16 条小函数＝int→f32 构造×2＋soft_div）＝R552 X6 thunk 通道之外的第二通道 join（e0134:175）
ck("INIT_6fbf1928", struct.unpack("<I", raw(0x6F950A50, 4))[0] == 0x6F0197B0 and hashlib.sha256(raw(0x6F0197B0, 0x31)).hexdigest() == "852a36c3a6f0b14b3de7a72c0c47287177485526c56d769023007611c32902b2" and census(0x6F0197B0) == ([], [(0x6F950A50, ".rdata")]), "静态初始化函数表槽 0x6F950A50→FUN_6f0197b0（soft_div(15.0f, 10.0f)→[0x6fbf1928]·零 E8/E9·唯一 dword 引用＝.rdata 表槽")
ck("INIT_6fbf192c", struct.unpack("<I", raw(0x6F950A54, 4))[0] == 0x6F019770 and hashlib.sha256(raw(0x6F019770, 0x31)).hexdigest() == "ca7eaa41f7b1eb961479e7ef6542da44686462320e06e10590eb4656b1bac8a1" and census(0x6F019770) == ([], [(0x6F950A54, ".rdata")]), "静态初始化函数表槽 0x6F950A54→FUN_6f019770（soft_div(6.0f, 10.0f)→[0x6fbf192c]·零 E8/E9·唯一 dword 引用＝.rdata 表槽")
ck("INIT_6fbf1944", struct.unpack("<I", raw(0x6F950A6C, 4))[0] == 0x6F019680 and hashlib.sha256(raw(0x6F019680, 0x31)).hexdigest() == "7fd180d611950a947dfd385a26ca85f2dc485a7a0ce91b150c7fa47280cab6e3" and census(0x6F019680) == ([], [(0x6F950A6C, ".rdata")]), "静态初始化函数表槽 0x6F950A6C→FUN_6f019680（soft_div(4.0f, 10.0f)→[0x6fbf1944]·零 E8/E9·唯一 dword 引用＝.rdata 表槽")
# ---- BSS 常量 thunk（R552 X6 三件形 join）
ck("THUNK_6fbb823c", raw(0x6F001C80, 1) == bytes.fromhex("ba") and struct.unpack("<I", raw(0x6F001C81, 4))[0] == 0x32 and raw(0x6F001C85, 1) == bytes.fromhex("b9") and struct.unpack("<I", raw(0x6F001C86, 4))[0] == 0x6FBB823C and raw(0x6F001C8A, 1) == bytes.fromhex("e9") and 0x6F001C8F + struct.unpack("<i", raw(0x6F001C8B, 4))[0] == 0x6F053B90, "thunk 0x6f001c80: mov edx,0x32; mov ecx,0x6fbb823c; jmp 0x6f053b90")
ck("THUNK_6fbb828c", raw(0x6F001A90, 1) == bytes.fromhex("ba") and struct.unpack("<I", raw(0x6F001A91, 4))[0] == 0x4B0 and raw(0x6F001A95, 1) == bytes.fromhex("b9") and struct.unpack("<I", raw(0x6F001A96, 4))[0] == 0x6FBB828C and raw(0x6F001A9A, 1) == bytes.fromhex("e9") and 0x6F001A9F + struct.unpack("<i", raw(0x6F001A9B, 4))[0] == 0x6F053B90, "thunk 0x6f001a90: mov edx,0x4B0; mov ecx,0x6fbb828c; jmp 0x6f053b90")
ck("THUNK_6fbe7a00", raw(0x6F00B5E0, 1) == bytes.fromhex("ba") and struct.unpack("<I", raw(0x6F00B5E1, 4))[0] == 0x32 and raw(0x6F00B5E5, 1) == bytes.fromhex("b9") and struct.unpack("<I", raw(0x6F00B5E6, 4))[0] == 0x6FBE7A00 and raw(0x6F00B5EA, 1) == bytes.fromhex("e9") and 0x6F00B5EF + struct.unpack("<i", raw(0x6F00B5EB, 4))[0] == 0x6F053B90, "thunk 0x6f00b5e0: mov edx,0x32; mov ecx,0x6fbe7a00; jmp 0x6f053b90")
ck("SLOT.static", struct.unpack("<I", raw(0x6FB59478, 4))[0] == 0x7F7FFFFF and struct.unpack("<I", raw(0x6FB5940C, 4))[0] == 0x3F666666, "[0x6fb59478]=FLT_MAX·[0x6fb5940c]=0.9f")
# ---- E1 串锚＋错误报告核
ck("E1.err_string", raw(0x6FA4CE4C, 34) == b"ERROR! Pop() of empty task stack!" + bytes.fromhex("00"), "任务栈空弹出错误串")
_st, _dw = census(0x6FA4CE4C)
ck("E1.err_string_ref", _st == [] and _dw == [(0x6F673C1A, ".text")], "串唯一引用＝E1 尾 0x6f673c19 mov ecx")
# ---- 枚举回调引用形（imm32 push·零 E8/E9）
ck("CB.refs", census(0x6F8A5AB0) == ([], [(0x6F8A5953, ".text")]) and raw(0x6F8A5952, 5).hex() == "68b05a8a6f", "CB 唯一引用＝D 内 push 0x6f8a5ab0")
ck("CB3.refs", census(0x6F88EAE0) == ([], [(0x6F89040F, ".text")]), "CB3 唯一引用＝GetNextExpansion FUN_6f890110 内 push（e0330:151 join）")
ck("CB5.refs", census(0x6F89AC30) == ([], [(0x6F8A0F93, ".text")]), "CB5 唯一引用＝FUN_6f8a0ec0 内 push（e0264:120 join）")
# ============ 五订单 id imm32 站宿主 containment（38 站） ============
N_ID = 0
for (_oid, _f, _host, _end, _cnt, _ins, _off, _hsha) in IDSITES:
    N_ID += 1
    _seq = decomp(_host, _end - _host)
    ck("ID.host_%x_%x" % (_oid, _f), ends_at(_seq, _end) and hashlib.sha256(raw(_host, _end - _host)).hexdigest() == _hsha and len(_seq) == _cnt, "宿主定窗·sha·条数")
    _hit = [(a, m, o) for (a, h, m, o) in _seq if int(a, 16) <= _f < int(a, 16) + len(h) // 2]
    ck("ID.ins_%x_%x" % (_oid, _f), len(_hit) == 1 and (_hit[0][1] + ((" " + _hit[0][2]) if _hit[0][2] else "")) == _ins and int(_hit[0][0], 16) + _off == _f, "场址指令形＋场偏")
    ck("ID.bytes_%x_%x" % (_oid, _f), raw(_f, 4) == struct.pack("<I", _oid), "imm32 四字节＝订单 id")
ck("ID.total", N_ID == 38 and sorted(set(o for o, *_ in IDSITES)) == [0xD0163, 0xD0168, 0xD0169, 0xD016A, 0xD016F], "read=%d" % N_ID)
_oid_n = {o: sum(1 for x in IDSITES if x[0] == o) for o in (0xD0163, 0xD0168, 0xD0169, 0xD016A, 0xD016F)}
ck("ID.per_oid", _oid_n == {0xd0163: 6, 0xd0168: 9, 0xd0169: 5, 0xd016a: 7, 0xd016f: 11}, "read=%s" % _oid_n)
ck("ID.forms", sorted(i[5].split(" ")[0] for i in IDSITES) == sorted(["push"] * 30 + ["cmp"] * 8), "push 下发实参 30＋cmp 判别 8")
ck("ID.all_text", all(s == ".text" for o in (0xD0163, 0xD0168, 0xD0169, 0xD016A, 0xD016F) for x, s in census(o)[1]) and all(census(o)[0] == [] for o in (0xD0163, 0xD0168, 0xD0169, 0xD016A, 0xD016F)), "五 id 全节 dword 场全在 .text·零 E8/E9")
# ============ 订单分派器＝CUnit vt+0xc 槽 FUN_6f672d60（E-0247:248／E-0250／E-0256／E-0332 既档·机器解码 join） ============
ck("DSP.vt_slot", struct.unpack("<I", raw(0x6FA4A710, 4))[0] == 0x6F672D60 and 0x6FA4A704 + 0xC == 0x6FA4A710, "CUnit vt 0x6fa4a704+0xc 槽＝dword 唯一引用")
ck("DSP.body", hashlib.sha256(raw(0x6F672D60, 0x288)).hexdigest() == "6a323958ac8cbee4a17a684d370d6db5005ef498ba3bf2c0817d1e80821a0a9f" and ends_at(decomp(0x6F672D60, 0x288), 0x6F672FE8), "FUN_6f672d60 [0x6f672d60,0x6f672fe8) 648B/221 条真尾（walk 吞跳表过尾勘正）")
ck("DSP.true_end", decomp(0x6F672D60, 0x288)[-1] == ("0x6f672fe5", "c20400", "ret", "4") and len(decomp(0x6F672D60, 0x288)) == 221, "末条＝缺省臂尾 ret 4")
_jt = [struct.unpack("<I", raw(0x6F672FE8 + 4 * i, 4))[0] for i in range(25)]
ck("DSP.jumptbl", _jt == JT_EXP and raw(0x6F672FE8 + 100, 4) == bytes.fromhex("00010218"), "跳转表 [0x6f672fe8,0x6f67304c) 25 项·表尾紧邻选择子表首 4 字节")
_sel = raw(0x6F67304C, 143)
ck("DSP.selector", _sel.hex() == SEL_EXP and raw(0x6F67304C + 143, 5) == bytes.fromhex("cccccccccc"), "选择子表 [0x6f67304c, +143) u8×143 后接 cc")
ARMS_EXP = [
    (0x6F672F52, [0xD0146], "mov ecx, esi|call 0x6f67ee40|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F63, [0xD0147], "push ecx|mov ecx, esi|call 0x6f67ece0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F30, [0xD0148], "or dword ptr [esi + 0x20], 0x200|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F41, [0xD014C], "and dword ptr [esi + 0x20], 0xfffffdff|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672E41, [0xD0153], "mov ecx, esi|call 0x6f67ead0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672E52, [0xD0154], "mov ecx, esi|call 0x6f67ecb0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672E63, [0xD0155], "mov ecx, esi|call 0x6f67e7b0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672E74, [0xD0156], "mov ecx, esi|call 0x6f67e840|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672E85, [0xD0157], "mov ecx, esi|call 0x6f67e860|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672E96, [0xD0158], "mov ecx, esi|call 0x6f67e8c0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672EA7, [0xD0159], "mov ecx, esi|call 0x6f67e9d0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672EB8, [0xD015A], "mov ecx, esi|call 0x6f67eac0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672EC9, [0xD015B], "mov ecx, esi|call 0x6f67eb90|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672EDA, [0xD015C], "mov ecx, esi|call 0x6f67ed90|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672EEB, [0xD015D], "mov ecx, esi|call 0x6f67e740|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672EFC, [0xD015E], "mov ecx, esi|call 0x6f67e780|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F0D, [0xD0162], "push ecx|mov ecx, esi|call 0x6f67a7a0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F1F, [0xD0164], "mov ecx, esi|call 0x6f67edd0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F94, [0xD019D], "mov ecx, esi|call 0x6f673b30|mov ecx, esi|call 0x6f6607d0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F83, [0xD019F], "mov ecx, esi|call 0x6f65c480|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672FCF, [0xD01A1], "push ecx|mov ecx, esi|call 0x6f6730e0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672FBD, [0xD01A4], "push ecx|mov ecx, esi|call 0x6f67e4f0|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672F75, [0xD01B3], "and dword ptr [esi + 0x5c], 0xffffffbf|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672FAC, [0xD01D4], "mov ecx, esi|call 0x6f66e050|mov eax, 1|pop esi|pop ebp|ret 4"),
    (0x6F672FE1, [0xD0149, 0xD014A, 0xD014B, 0xD014D, 0xD014E, 0xD014F, 0xD0150, 0xD0151, 0xD0152, 0xD015F, 0xD0160, 0xD0161, 0xD0163, 0xD0165, 0xD0166, 0xD0167, 0xD0168, 0xD0169, 0xD016A, 0xD016B, 0xD016C, 0xD016D, 0xD016E, 0xD016F, 0xD0170, 0xD0171, 0xD0172, 0xD0173, 0xD0174, 0xD0175, 0xD0176, 0xD0177, 0xD0178, 0xD0179, 0xD017A, 0xD017B, 0xD017C, 0xD017D, 0xD017E, 0xD017F, 0xD0180, 0xD0181, 0xD0182, 0xD0183, 0xD0184, 0xD0185, 0xD0186, 0xD0187, 0xD0188, 0xD0189, 0xD018A, 0xD018B, 0xD018C, 0xD018D, 0xD018E, 0xD018F, 0xD0190, 0xD0191, 0xD0192, 0xD0193, 0xD0194, 0xD0195, 0xD0196, 0xD0197, 0xD0198, 0xD0199, 0xD019A, 0xD019B, 0xD019C, 0xD019E, 0xD01A0, 0xD01A2, 0xD01A3, 0xD01A5, 0xD01A6, 0xD01A7, 0xD01A8, 0xD01A9, 0xD01AA, 0xD01AB, 0xD01AC, 0xD01AD, 0xD01AE, 0xD01AF, 0xD01B0, 0xD01B1, 0xD01B2, 0xD01B4, 0xD01B5, 0xD01B6, 0xD01B7, 0xD01B8, 0xD01B9, 0xD01BA, 0xD01BB, 0xD01BC, 0xD01BD, 0xD01BE, 0xD01BF, 0xD01C0, 0xD01C1, 0xD01C2, 0xD01C3, 0xD01C4, 0xD01C5, 0xD01C6, 0xD01C7, 0xD01C8, 0xD01C9, 0xD01CA, 0xD01CB, 0xD01CC, 0xD01CD, 0xD01CE, 0xD01CF, 0xD01D0, 0xD01D1, 0xD01D2, 0xD01D3], "xor eax, eax|pop esi|pop ebp|ret 4"),
]
for _k, (_arm, _ids, _txt) in enumerate(ARMS_EXP):
    _seq = []
    for _i in MD.disasm(raw(_arm, 48), _arm):
        _seq.append((_i.mnemonic, _i.op_str))
        if _i.mnemonic == "ret":
            break
    ck("DSP.arm_%d" % _k, _jt[_k] == _arm and "|".join(m + ((" " + o) if o else "") for (m, o) in _seq) == _txt, "臂 0x%x 转录" % _arm)
    _ids2 = [0xD0146 + _i for _i in range(143) if _sel[_i] == _k]
    ck("DSP.arm_ids_%d" % _k, _ids2 == _ids, "选择子→订单 id 集")
for _oid in (0xD0163, 0xD0168, 0xD0169, 0xD016A, 0xD016F):
    _idx = _oid - 0xD0146
    ck("DSP.five_%x" % _oid, _idx <= 0x8E and _sel[_idx] == 0x18 and _jt[0x18] == 0x6F672FE1, "id 0x%x → idx 0x%x → 选择子 0x18 → 缺省臂 0x6f672fe1" % (_oid, _idx))
for _oid in (0xD016B, 0xD016C, 0xD016D, 0xD016E, 0xD0170, 0xD0171, 0xD0172, 0xD0173, 0xD0174):
    ck("DSP.e1ids_%x" % _oid, _sel[_oid - 0xD0146] == 0x18, "E1 十订单 id 集成员 0x%x 同落缺省臂" % _oid)
N_DSP = 0
for _k in range(24):
    N_DSP += 1
ck("DSP.arms_n", N_DSP == 24 and _jt[24] == 0x6F672FE1, "24 处理器臂＋缺省臂")
_st, _dw = census(0x6F67304C)
ck("DSP.sel_ref", _st == [] and _dw == [(0x6F672E36, ".text")], "选择子表唯一引用＝movzx 站 0x6f672e33")
_st, _dw = census(0x6F672FE8)
ck("DSP.jt_ref", _st == [] and _dw == [(0x6F672E3D, ".text")], "跳转表唯一引用＝jmp 站 0x6f672e3a")
_st, _dw = census(0x6F672D60)
ck("DSP.census", _st == [] and _dw == [(0x6FA4A710, ".rdata")], "FUN_6f672d60 零 E8/E9（vt-only）·唯一 dword＝vt 槽")
# ============ 摘要叙述常量（生成器注入） ============
SUM_A1 = '== S-A1 FUN_6f5dd920 own-body 全转录（208B/81 条·sha 11106335…d48e·push ebp 序言·pre cc×13·**真尾＝0x6f5dd9f0**：线性 walk 至 0x6f5dda68 的 328B/125 系缝合假界＝尾 `pop edi; mov eax,1; pop ebx; pop ebp; ret 8`@0x6f5dd9e5 后零填充直落 0x6f5dd9f0 次序言〔lesson 136/144 族·R552 沿留① extent 首钉〕）＝thiscall 2 栈参许可门体：[edi+0x30] owner 惰取 0x6f038ae0→[this+0x7c]>0 返 0→〔arg1≠0∧[this+0x20]&0x200〕返 0→setg([this+0x3c]>0) 覆写 arg1→〔arg2==0∧arg1(新)≤0〕返 1→tag 0x4255736c（内存串『lsUB』·BE 读『BUsl』）查 0x6f46f440＋0x6f4f7b30＋0x6f46f440→三路选择 ecx∈{0,1}→〔arg2≠0∧ecx≠0〕返 0→〔arg1(新)==0〕返 1→[this+0x3c]−(ecx?1:0)−(owner[+0x5c]&0x100000 ∨ owner[+0x54]>0 ∨ owner[+0x5c]&0x200000 ?1:0)>0 返 0 否则返 1·census E8 恰 7＋E9 恰 1 {0x6f651914(E9)∈D5 FUN_6f651900 尾跳转发 R552 既钉零漂移／0x6f47ffb6∈H1 FUN_6f47ff50 R549 既钉 sha d2e9b870… 零漂移／余 6 站宿主 {0x6f5dcce0 424B／0x6f5def20 286B／0x6f5e08d0 423B／0x6f5e2190 542B／0x6f5e2440 738B／0x6f5e2850 129B}＝caller containment 8 站全过}·dword 0） =='
SUM_A2 = '== S-A2 FUN_6f5dd9f0 own-body 新登记（无缝邻体·120B/44 条·sha cfe3f8e5…ec78·ret_cc8·push esi/mov esi,edx 寄存器参形序言）＝ecx/edx 双寄存器参许可门体：edx==0 返 0→〔[esi+0x248]&0x400〕∨〔[esi+0x5c]&0x8000000〕∨〔[esi+0x1ec]==0〕返 0→0x6f668890(esi)→0x6f039860(+0x100)≠0 返 0→0x6f66e630(edi)≠0 返 0→tag 0x41777270（内存串『prwA』·BE 读『Arwp』）查 0x6f46f440→命中→0x6f41e160≠0 返 0 否则返 1·census E8 恰 2 {0x6f5de63b∈FUN_6f5de3b0 701B／0x6f5e0b24∈FUN_6f5e0a80 440B＝containment 全过}·E-0213 摘要仅作地址表元素提及·own-body 零在档＝新钉·dword 0） =='
SUM_B = '== S-B FUN_6f47fb50 own-body 全转录（555B/172 条·sha 304b188c…db1e9＝R552 既钉零漂移·SEH 帧 handler 0x6f8f5c88〔标准 __ehhandler funclet〕·单 ret 8）＝订单收尾通知体：门 byte[this+0x20]&4→〔owner vt+0xec()≥0xc ∨ (byte[owner+0x60]&4)≠0〕→FUN_6f47faf0(this,0)→[this+0x6c/0x70] 句柄对→0x6f044150→0x6f1b9690〔订单错误对象既档〕→目标 vt+0xb8→0x6f03d840(位置对象,&[ebp-0x10],&槽 0x6fbb823c〔thunk 初值 50.0f·byref 实参〕)→D3 FUN_6f47ae90〔R552 既钉〕→soft_add×2→位置快照 [ebp-0x2c..]＋局部旗 [ebp-0x10]=1→引用计数释放（dec [ecx+4]→vt slot0）→清 [this+0x20] bit 0x40000→0x6f3e7dd0／0x6f47a6f0／FUN_6f4799e0(this,owner,1)→清 bit 0x100000→〔arg1≠0 ∨ (arg1==0∧[this+0x78/0x7c] 对可解析∧0x6f4791b0(this,obj,1,0)≠0)〕→[this+0x78/0x7c] 置 −1 对→0x6f676ef0(owner,2)＋0x6f67d100(owner)→bit2 仍置→**XH FUN_6f479a60(this) 门**→清 bit2→XH 返真→〔局部旗≠0〕FUN_6f6749f0(owner,0xd016c,&[ebp-0x2c],&[ebp-0x28],&[ebp-0x14],0)〔点订单下发原语 e0258-f 伪码既档〕→0x6f6607d0(owner)·census E8 恰 17 {0x6f47f796/0x6f47f7dc∈FUN_6f47f380 1157B〔e0257 攻击域·dump 6f47f380.txt:140/152 `FUN_6f47fb50(0,0)`＝e0340:588『射程核 fail』落点 join〕／0x6f477c74/0x6f477cf0∈FUN_6f477a50 1012B／余 13 站各 1（含 push esi 序言 ccrun 宿主 4）＝containment 17 站全过}·dword 0） =='
SUM_C = '== S-C FUN_6f476cc0 own-body 全转录（699B/234 条·sha 2fb7fdc2…60a3＝R552 既钉零漂移·ret 4×3＝thiscall 1 栈参 target·e0340 L635 尾链成员）＝订单推进体：清 [this+0x20] bit 0x40000→[this+0x6c/0x70] 对解析 eax→〔eax≠0 支〕eax==target→返／0x6f47a6f0(this)→**XH 门控站 0x6f476d13**（返假→直接返）→射程核 A {0x6f47adf0→DAT_6fbe79fc comiss/cmovbe 上钳〔e0340 join〕→D7 0x6f47ad30〔R552〕→target vt+0xb8→0x6f03e3a0(…,1)〔C3 R546〕≠0→FLT_MAX 0x6fb59478／0x6f47b120→0x6f66eb20≠0→FLT_MAX}→FUN_6f674f80(owner,0xd016f,target,&out,0)＋FUN_6f674f80(owner,0xd0168,target,[0x6fbb81d4],0)＋0x6f6607d0(owner)→返→〔eax==0 支〕〔[this+0x20]&0x800→0x6f206680(&[this+0x78],target) 返／([this+0x20]&0x2000000)∧!(&0x400)→FUN_6f47faf0(this,0)〕→[owner+0x194]≠1→0x6f675070(owner,n)；==0→FUN_6f6747f0(owner,0xd014b)＋位置快照→FUN_6f6749f0(owner,0xd016c,&x,&y,&槽 0x6fbe7a00〔thunk 初值 50.0f·byref 实参〕,0)→0x6f675070(owner,7)→射程核 B（同 A 形）→FUN_6f6747f0×2 {0xd0148／0xd016a}→FUN_6f674f80(owner,0xd016f,target,&out,0)→[owner+0x194]==1→FUN_6f674f80(owner,0xd0168,target,[0x6fbb81d4],0)／否则→FUN_6f6747f0(owner,0xd0163)＋同前 0xd0168 下发＋0x6f675070(owner,1)→[owner+0x19c/0x1a0] 对解析为空→0x6f3d81f0(this)〔e0258 动画复位 join〕→0x6f6607d0(owner)（下发族三原语 FUN_6f674f80×5／FUN_6f6747f0×4／FUN_6f6749f0×1＝e0258-f 伪码既档）·census E8 恰 3 {0x6f4763c2∈FUN_6f475eb0 1340B/391〔e0223ev86 既档函数·sha 4caac23b…49b3 首钉〕／0x6f4769ce∈FUN_6f4768c0 493B／0x6f480c3e∈K3 FUN_6f480a00 624B R550 既钉 sha fb1d2f9c… 零漂移＝R552『caller 三站中两站宿主未核』闭合}·dword 0） =='
SUM_D = "== S-D FUN_6f8a58c0 own-body 全转录（491B/140 条·sha 7df4168b…b035＝R552 T6 宿主既钉零漂移·SEH 帧 handler 0x6f941fb8·pre cc×0＝前邻 `pop esi; ret` 无缝·ret×2）＝邻域枚举评估体：[this+0x6c] |= 0x1000→[this+0x114/0x118] 对可解析 ∨ [this+0x120/0x124] 对可解析（皆空→返）→**6 参枚举查询** `(cb=0x6f8a5ab0,[this+0x68],8,[0x6fbb828c]＝1200.0f,&[this+0x44],0x1f)`→call 0x6f661060〔枚举查询核 e0250:471/714 join〕→add esp,0x18（三累加器 [0x6fbf1954/1958/195c] 先置 [0x6fbb81d4]＝0.0f）→阈值门 {acc58 ≤ acc5c×[0x6fbf192c](0.6f)→清 bit0x1000 返 ∣ acc54 ≥ 0.0 返 ∣ acc58 > acc5c×[0x6fbf1928](1.5f) 返}→[this+0xac/0xb0] 对→0x6f597800→链走查 0x6f5a41e0(next)〔步进 0x24 句柄对〕：owner 字节 [owner+0x30]>>24∈'A'..'Z' ∧ !(owner[+0x5c]&0x40000000)→位置读 0x6f398ff0 x>[0x6fbf1944](0.4f)→早退清旗→引用计数释放·BSS 常量三件＝静态初始化函数表（.rdata 0x6f950a50/54/6c→FUN_6f0197b0/0x6f019770/0x6f019680 各 16 条＝int→f32×2＋soft_div：15/10／6/10／4/10·soft_div ABI e0231:1907 join）·census E8 恰 1 {0x6f8acb9d∈FUN_6f8aca10 1084B/365＝containment 过}·dword 0） =="
SUM_CB = "== S-CB FUN_6f8a5ab0 own-body 全转录（330B/116 条·sha 7c0fd2bf…5c35·ret×5·ecx=枚举对象 esi／edx=累加上下文 edi 寄存器参形）＝枚举回调体（T6 cb）：门 [esi+0x5c]&0x40000000→返 1→字节类 [esi+0x33]∈'A'..'Z' 分两路：val＝float(FUN_6f667a20(esi))×(*位置读 0x6f398ff0)→关系判定 FUN_6f1c5010([0x6fbe4238],esi,edi)→〔字类〕关系判定≠0→soft_add／==0→soft_sub 入 [0x6fbf1954]；〔非字类〕≠0→soft_add 入 [0x6fbf1958]／==0→vt+0xec()（CUnit 槽＝[esi+0x58]·R552 IT.vt_slot join）≥0xc→soft_mul([0x6fb5940c]＝0.9f) 否则原值→soft_add 入 [0x6fbf195c]→恒返 1·唯一引用＝D 内 push imm32@0x6f8a5952（零 E8/E9）·e0333-portrait-static:151 生命比例调用站宿主表成员 join·own-body 零在档＝新钉·dword 场恰 1） =="
SUM_CB3 = '== S-CB3 FUN_6f88eae0 own-body 全转录（37B/9 条·sha b726ea72…0a42·pre cc×0 无缝·ret×2·ecx 单寄存器参形）＝枚举回调体（T3 cb·GetNextExpansion FUN_6f890110 内 push@0x6f89040e）：〔byte[ecx+0x248]&0x40〕∨〔[ecx+0x30]==0x75676f6c（内存串『logu』·BE 读『ugol』）〕→[0x6fbf1860] 置 1 返 0 否则返 1·唯一引用＝push imm32·dword 场恰 1·own-body 零在档＝新钉） =='
SUM_CB5 = '== S-CB5 FUN_6f89ac30 own-body 全转录（53B/21 条·sha a4a8170f…df4e·ret×2·ecx=枚举对象／edx=累加指针 esi）＝枚举回调体（T5 cb·FUN_6f8a0ec0 内 push@0x6f8a0f92）：eax=[ecx+0x1f0]≠0→0x6f039860(&[eax+0x6c])→(v+1)/2(向零)+4 累加 [esi]；==0→FUN_6f667100(ecx) 累加 [esi]→恒返 1·唯一引用＝push imm32·dword 场恰 1·own-body 零在档＝新钉） =='
SUM_CB7 = '== S-CB7 FUN_6f8a5e90 引用即闭（e0250:1653『AI 布点回调体』164B/10blk 伪码既档＋ev24-20261213 S2 PASS 钉·本窗 extent/sha 零漂移复核 [0x6f8a5e90,0x6f8a5f34) 164B/60 条 sha 1527c61eee234809458742b89963fc27a8c5889f6747c2c116f280c11b57b8ca·dword 引用恰 2 {0x6f8ad15c/0x6f8ad192∈FUN_6f8ace50＝T7 宿主 e0340:552 join}·不重录） =='
SUM_E1 = "== S-E1 FUN_6f673b30 own-body 全转录（244B/76 条·sha 64ac7fbc…6282＝R552 既钉零漂移·jmp_tail_cc12·push ebx 序言）＝**任务栈弹出体**（伪码既档 join：E-0258 job f helpers dump evidence/parsers/_dump/e0258-f/0x6f673b30.c·串锚 0x6fa4ce4c＝『ERROR! Pop() of empty task stack!』）：[this+0x178]&[this+0x174]==-1→错误报告尾（edx=3·ecx=串·jmp FUN_6f18cb00）／0x6f044150(&[this+0x174])==0 同→栈顶任务 edi 的 [+0x24/0x28] 对→0x6f044150→0x6f037350→对象 [+0xc]=='lga+'→其 [+0x14/0x18] 对回写栈顶（否则置 −1 对）→弹出任务 id∈{0xd016b..0xd016f,0xd0170..0xd0174}→0x6f656a50(this)→任务对象 vt+0x5c 释放→尾跳 FUN_6f660a00（E2）·census E8 恰 54 {XH 四站∈FUN_6f479a60／分派器 0xD019D 臂 0x6f672f96∈FUN_6f672d60〔＝e0247:248『0xD019D→6f673b30＋FUN_6f6607d0』机器坐实〕／e0258 采集/落账体 0x6f3fae40·0x6f3faf20·0x6f41b140 等／余＝containment 54 站全过（含 lesson 131 族假宿主勘正 1：站 0x6f3f0db2 真宿主 [0x6f3f0d60,0x6f3f0dc3)·ccrun 回扫误停于 call rel32 内 0xcc 字节）＋walk 吞跳表过尾勘正 1：宿主 FUN_6f5dda70 真尾 0x6f5ddd36}·dword 0） =="
SUM_E2 = '== S-E2 FUN_6f660a00 own-body 全转录（39B/11 条·sha 5aa58c6f…561e＝R552 既钉零漂移·push esi 序言·ret_cc9）＝0x6f0434f0(&[this+0x180]) 清旧→byte[this+0x280]&0x40→FUN_6f677d50(this)→清 bit 0x40＝e0264:53『腐化布防旗清除』语义 join·census E8 恰 6＋E9 恰 2 {0x6f479ab9∈XH／0x6f673c0d(E9)∈E1 尾跳／0x6f67eee7∈FUN_6f67eee0〔e0264:53 腐化布防体 join〕／余 5 站＝containment 8 站全过}·dword 0） =='
SUM_ID = '== S-ID 五订单 id {0xd0163/0xd0168/0xd0169/0xd016a/0xd016f} imm32 站全表（全节 dword 场恰 38 全 .text·零 E8/E9·push 下发实参 30＋cmp 判别 8·逐 id 6/9/5/7/11）＝宿主 containment 38 站全过：本窗转录体内 13 站 {C 7：push 0xd016f@0x6f476d97/0x6f476efb·0xd0168@0x6f476da9/0x6f476f1f/0x6f476f3e·0xd016a@0x6f476ee6·0xd0163@0x6f476f0d／XH 5：cmp@0x6f479a7e/0x6f479a86/0x6f479a9a/0x6f479ab1/0x6f479acf／E1 1：cmp@0x6f673bd1}＋他体 25 站宿主 {FUN_6f47d250 1404B／FUN_6f47e020 977B×12／FUN_6f47d7d0 485B／FUN_6f4813d0 529B×3／FUN_6f5dcf60 217B／FUN_6f5dd080 418B／FUN_6f5e0f80 1229B×3}＝业务名仍沿留（订单名域窗）·机器新证＝订单分派器 **CUnit vt+0xc 槽 FUN_6f672d60 [0x6f672d60,0x6f672fe8) 648B/221 条**（E-0247:248 映射＋E-0250g／E-0256-rtti／E-0332 摘要既档·walk 吞跳表过尾勘正）：`sub eax,0xd0146; cmp eax,0x8e; ja 缺省臂; movzx al,[eax+0x6f67304c]; jmp [eax*4+0x6f672fe8]`＝u8 选择子表×143〔idx=id−0xD0146〕×25 项跳转表·24 处理器臂（各 `call 处理器; mov eax,1; pop esi; pop ebp; ret 4`·内联臂 3）＋缺省臂 0x6f672fe1 `xor eax,eax; ret 4`＝**五订单 id 与 E1 十订单 id 集全落缺省臂（选择子 0x18）＝该分派器不特判之**·e0247:248 映射 24 行逐臂机器对合（0xD019D 臂＝call 0x6f673b30＋call 0x6f6607d0） =='

# ============ 摘要（机器生成） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY15-EV 摘要（battle 台账 R553·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R552 沿留①③⑦主面＋余力④⑥②＝0x6f5dd920 真界勘正＋无缝邻体／FUN_6f47fb50／FUN_6f476cc0／FUN_6f8a58c0＋回调 FUN_6f8a5ab0／0x6f673b30 任务栈弹出体／0x6f660a00／回调 0x6f88eae0·0x6f89ac30／五订单 id 38 站＋分派器解码")
    L.append("# 计数：体 10 全转录＋引用即闭 2（XH／CB7）＋caller containment 93 站＋订单 id 站 containment 38＋分派器臂 25")
    L.append(SUM_A1)
    L.append("")
    L.append(SUM_A2)
    L.append("")
    L.append(SUM_B)
    L.append("")
    L.append(SUM_C)
    L.append("")
    L.append(SUM_D)
    L.append("")
    L.append(SUM_CB)
    L.append("")
    L.append(SUM_CB3)
    L.append("")
    L.append(SUM_CB5)
    L.append("")
    L.append(SUM_CB7)
    L.append("")
    L.append(SUM_E1)
    L.append("")
    L.append(SUM_E2)
    L.append("")
    L.append(SUM_ID)
    L.append("")
    L.append("== 验证 ==")
    L.append("  checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok, _ in CHECKS if ok), len(FAILS)))
    return chr(10).join(L) + chr(10)


if "--write" in sys.argv:
    open(SUMMARY_PATH, "w", encoding="utf-8", newline=chr(10)).write(build_summary())
    print("written:", SUMMARY_PATH)

print("checks=%d fail=%d" % (len(CHECKS), len(FAILS)))
for _n, _d in FAILS:
    print("FAIL:", _n, _d)
if FAILS:
    sys.exit(1)
print("SELF-CHECK ALL PASS")
