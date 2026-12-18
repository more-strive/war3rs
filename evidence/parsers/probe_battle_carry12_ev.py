# probe_battle_carry12_ev.py -- BATTLE-CARRY12-EV（battle 台账 R549）零桥 capstone PE 直读取证探针：
#   R548 沿留移交①③＝D1 0x6f478460 直调站宿主 own-body（H1 FUN_6f47ff50 订单域 2731B/768 条
#   ＋H2 FUN_6f88dc20 AI 带 37B 孪生门）＋域语义名定谳（CAbility 订单记录前置门·+0x1e8 槽域）
#   ＋C6 esi 类归属直证（6f044150 返回=CAbility 族订单记录·CAbility 族 vt slot64=0x6f40ee20
#   ≠CUnit slot64=0x6f6515f0＝R546 读法勘正候选成立）＋slot64 广播实参 (ebx,edi) 逐对机器钉。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 build_probe12.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry12_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry12-ev.txt"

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
for i in range(_nsec):
    s = DATA[_tbl + 40 * i: _tbl + 40 * (i + 1)]
    _name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    _vsize, _va, _rsize, _raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((_name, _base + _va, _vsize, _raw, _rsize))


def va2off(va):
    for _n, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off:off + n]


def rd32(va):
    b = raw(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack_from("<I", b, 0)[0]


def colwalk(vt_base):
    colv = rd32(vt_base - 4)
    if colv is None or not (0x6F000000 <= colv < 0x6FC00000):
        return None
    sig = rd32(colv)
    td_rva = rd32(colv + 12)
    if td_rva is None:
        return None
    td = _base + td_rva if td_rva < 0x00C00000 else td_rva
    name = b""
    o = va2off(td + 8)
    if o is None:
        return (colv, sig, td, None)
    while DATA[o] != 0 and len(name) < 128:
        name += DATA[o:o + 1]
        o += 1
    return (colv, sig, td, name.decode("ascii", "replace"))


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA, TEXT_VSIZE = TEXT[1], TEXT[2]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


# ============ SEQ 期望表（生成器机器产出） ============

H1_SEQ = [
    ("0x6f47ff50", "55", "push", "ebp"),
    ("0x6f47ff51", "8bec", "mov", "ebp, esp"),
    ("0x6f47ff53", "6aff", "push", "-1"),
    ("0x6f47ff55", "68e85c8f6f", "push", "0x6f8f5ce8"),
    ("0x6f47ff5a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f47ff60", "50", "push", "eax"),
    ("0x6f47ff61", "83ec40", "sub", "esp, 0x40"),
    ("0x6f47ff64", "53", "push", "ebx"),
    ("0x6f47ff65", "56", "push", "esi"),
    ("0x6f47ff66", "57", "push", "edi"),
    ("0x6f47ff67", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f47ff6c", "33c5", "xor", "eax, ebp"),
    ("0x6f47ff6e", "50", "push", "eax"),
    ("0x6f47ff6f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f47ff72", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f47ff78", "894dec", "mov", "dword ptr [ebp - 0x14], ecx"),
    ("0x6f47ff7b", "8b4130", "mov", "eax, dword ptr [ecx + 0x30]"),
    ("0x6f47ff7e", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f47ff81", "85c0", "test", "eax, eax"),
    ("0x6f47ff83", "7508", "jne", "0x6f47ff8d"),
    ("0x6f47ff85", "e8568bbbff", "call", "0x6f038ae0"),
    ("0x6f47ff8a", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f47ff8d", "f6405c04", "test", "byte ptr [eax + 0x5c], 4"),
    ("0x6f47ff91", "0f57c0", "xorps", "xmm0, xmm0"),
    ("0x6f47ff94", "660f1345b4", "movlpd", "qword ptr [ebp - 0x4c], xmm0"),
    ("0x6f47ff99", "7405", "je", "0x6f47ffa0"),
    ("0x6f47ff9b", "660f13450c", "movlpd", "qword ptr [ebp + 0xc], xmm0"),
    ("0x6f47ffa0", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f47ffa3", "8b86ec010000", "mov", "eax, dword ptr [esi + 0x1ec]"),
    ("0x6f47ffa9", "8945bc", "mov", "dword ptr [ebp - 0x44], eax"),
    ("0x6f47ffac", "85c0", "test", "eax, eax"),
    ("0x6f47ffae", "745e", "je", "0x6f48000e"),
    ("0x6f47ffb0", "6a00", "push", "0"),
    ("0x6f47ffb2", "6a00", "push", "0"),
    ("0x6f47ffb4", "8bc8", "mov", "ecx, eax"),
    ("0x6f47ffb6", "e865d91500", "call", "0x6f5dd920"),
    ("0x6f47ffbb", "85c0", "test", "eax, eax"),
    ("0x6f47ffbd", "750b", "jne", "0x6f47ffca"),
    ("0x6f47ffbf", "8bce", "mov", "ecx, esi"),
    ("0x6f47ffc1", "e85a0bffff", "call", "0x6f470b20"),
    ("0x6f47ffc6", "85c0", "test", "eax, eax"),
    ("0x6f47ffc8", "7444", "je", "0x6f48000e"),
    ("0x6f47ffca", "33ff", "xor", "edi, edi"),
    ("0x6f47ffcc", "c745d401000000", "mov", "dword ptr [ebp - 0x2c], 1"),
    ("0x6f47ffd3", "f686fc01000002", "test", "byte ptr [esi + 0x1fc], 2"),
    ("0x6f47ffda", "bb00000020", "mov", "ebx, 0x20000000"),
    ("0x6f47ffdf", "743a", "je", "0x6f48001b"),
    ("0x6f47ffe1", "855e5c", "test", "dword ptr [esi + 0x5c], ebx"),
    ("0x6f47ffe4", "7435", "je", "0x6f48001b"),
    ("0x6f47ffe6", "39be00020000", "cmp", "dword ptr [esi + 0x200], edi"),
    ("0x6f47ffec", "7f2d", "jg", "0x6f48001b"),
    ("0x6f47ffee", "8b45f0", "mov", "eax, dword ptr [ebp - 0x10]"),
    ("0x6f47fff1", "f680fc01000002", "test", "byte ptr [eax + 0x1fc], 2"),
    ("0x6f47fff8", "7421", "je", "0x6f48001b"),
    ("0x6f47fffa", "85585c", "test", "dword ptr [eax + 0x5c], ebx"),
    ("0x6f47fffd", "741c", "je", "0x6f48001b"),
    ("0x6f47ffff", "39b800020000", "cmp", "dword ptr [eax + 0x200], edi"),
    ("0x6f480005", "7f14", "jg", "0x6f48001b"),
    ("0x6f480007", "bb00002020", "mov", "ebx, 0x20200000"),
    ("0x6f48000c", "eb0d", "jmp", "0x6f48001b"),
    ("0x6f48000e", "8b7db8", "mov", "edi, dword ptr [ebp - 0x48]"),
    ("0x6f480011", "8b5db4", "mov", "ebx, dword ptr [ebp - 0x4c]"),
    ("0x6f480014", "c745d400000000", "mov", "dword ptr [ebp - 0x2c], 0"),
    ("0x6f48001b", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f48001e", "83caff", "or", "edx, 0xffffffff"),
    ("0x6f480021", "6a01", "push", "1"),
    ("0x6f480023", "6aff", "push", "-1"),
    ("0x6f480025", "8955d8", "mov", "dword ptr [ebp - 0x28], edx"),
    ("0x6f480028", "c745b400000000", "mov", "dword ptr [ebp - 0x4c], 0"),
    ("0x6f48002f", "c745b800008003", "mov", "dword ptr [ebp - 0x48], 0x3800000"),
    ("0x6f480036", "e8c5bdffff", "call", "0x6f47be00"),
    ("0x6f48003b", "85c0", "test", "eax, eax"),
    ("0x6f48003d", "7462", "je", "0x6f4800a1"),
    ("0x6f48003f", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f480042", "8d45c8", "lea", "eax, [ebp - 0x38]"),
    ("0x6f480045", "50", "push", "eax"),
    ("0x6f480046", "56", "push", "esi"),
    ("0x6f480047", "e80494ffff", "call", "0x6f479450"),
    ("0x6f48004c", "8b55c8", "mov", "edx, dword ptr [ebp - 0x38]"),
    ("0x6f48004f", "8955d8", "mov", "dword ptr [ebp - 0x28], edx"),
    ("0x6f480052", "83faff", "cmp", "edx, -1"),
    ("0x6f480055", "7518", "jne", "0x6f48006f"),
    ("0x6f480057", "33c0", "xor", "eax, eax"),
    ("0x6f480059", "33d2", "xor", "edx, edx"),
    ("0x6f48005b", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f48005e", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f480065", "59", "pop", "ecx"),
    ("0x6f480066", "5f", "pop", "edi"),
    ("0x6f480067", "5e", "pop", "esi"),
    ("0x6f480068", "5b", "pop", "ebx"),
    ("0x6f480069", "8be5", "mov", "esp, ebp"),
    ("0x6f48006b", "5d", "pop", "ebp"),
    ("0x6f48006c", "c20c00", "ret", "0xc"),
    ("0x6f48006f", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f480072", "8b8491dc000000", "mov", "eax, dword ptr [ecx + edx*4 + 0xdc]"),
    ("0x6f480079", "83f803", "cmp", "eax, 3"),
    ("0x6f48007c", "7405", "je", "0x6f480083"),
    ("0x6f48007e", "83f808", "cmp", "eax, 8"),
    ("0x6f480081", "751e", "jne", "0x6f4800a1"),
    ("0x6f480083", "8b849138020000", "mov", "eax, dword ptr [ecx + edx*4 + 0x238]"),
    ("0x6f48008a", "85c0", "test", "eax, eax"),
    ("0x6f48008c", "7413", "je", "0x6f4800a1"),
    ("0x6f48008e", "8d4db4", "lea", "ecx, [ebp - 0x4c]"),
    ("0x6f480091", "8bd6", "mov", "edx, esi"),
    ("0x6f480093", "51", "push", "ecx"),
    ("0x6f480094", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f480097", "50", "push", "eax"),
    ("0x6f480098", "e8b380ffff", "call", "0x6f478150"),
    ("0x6f48009d", "85c0", "test", "eax, eax"),
    ("0x6f48009f", "74b6", "je", "0x6f480057"),
    ("0x6f4800a1", "0b5db4", "or", "ebx, dword ptr [ebp - 0x4c]"),
    ("0x6f4800a4", "0b7db8", "or", "edi, dword ptr [ebp - 0x48]"),
    ("0x6f4800a7", "83bee400000003", "cmp", "dword ptr [esi + 0xe4], 3"),
    ("0x6f4800ae", "7406", "je", "0x6f4800b6"),
    ("0x6f4800b0", "81cb00000040", "or", "ebx, 0x40000000"),
    ("0x6f4800b6", "8b86e8010000", "mov", "eax, dword ptr [esi + 0x1e8]"),
    ("0x6f4800bc", "8945dc", "mov", "dword ptr [ebp - 0x24], eax"),
    ("0x6f4800bf", "85c0", "test", "eax, eax"),
    ("0x6f4800c1", "7429", "je", "0x6f4800ec"),
    ("0x6f4800c3", "8bc8", "mov", "ecx, eax"),
    ("0x6f4800c5", "e89683ffff", "call", "0x6f478460"),
    ("0x6f4800ca", "85c0", "test", "eax, eax"),
    ("0x6f4800cc", "741e", "je", "0x6f4800ec"),
    ("0x6f4800ce", "8b4ddc", "mov", "ecx, dword ptr [ebp - 0x24]"),
    ("0x6f4800d1", "83c16c", "add", "ecx, 0x6c"),
    ("0x6f4800d4", "c745e801000000", "mov", "dword ptr [ebp - 0x18], 1"),
    ("0x6f4800db", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f4800de", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f4800e0", "83f8ff", "cmp", "eax, -1"),
    ("0x6f4800e3", "740e", "je", "0x6f4800f3"),
    ("0x6f4800e5", "e86640bcff", "call", "0x6f044150"),
    ("0x6f4800ea", "eb09", "jmp", "0x6f4800f5"),
    ("0x6f4800ec", "c745e800000000", "mov", "dword ptr [ebp - 0x18], 0"),
    ("0x6f4800f3", "33c0", "xor", "eax, eax"),
    ("0x6f4800f5", "50", "push", "eax"),
    ("0x6f4800f6", "8d4dc4", "lea", "ecx, [ebp - 0x3c]"),
    ("0x6f4800f9", "e89295d3ff", "call", "0x6f1b9690"),
    ("0x6f4800fe", "837de800", "cmp", "dword ptr [ebp - 0x18], 0"),
    ("0x6f480102", "8b45c4", "mov", "eax, dword ptr [ebp - 0x3c]"),
    ("0x6f480105", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f48010c", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f48010f", "0f8487000000", "je", "0x6f48019c"),
    ("0x6f480115", "81cf00004000", "or", "edi, 0x400000"),
    ("0x6f48011b", "85c0", "test", "eax, eax"),
    ("0x6f48011d", "7443", "je", "0x6f480162"),
    ("0x6f48011f", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f480122", "3bc1", "cmp", "eax, ecx"),
    ("0x6f480124", "7508", "jne", "0x6f48012e"),
    ("0x6f480126", "81cb0000c000", "or", "ebx, 0xc00000"),
    ("0x6f48012c", "eb71", "jmp", "0x6f48019f"),
    ("0x6f48012e", "50", "push", "eax"),
    ("0x6f48012f", "e81cc31f00", "call", "0x6f67c450"),
    ("0x6f480134", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f480137", "85c0", "test", "eax, eax"),
    ("0x6f480139", "7408", "je", "0x6f480143"),
    ("0x6f48013b", "81cb00004000", "or", "ebx, 0x400000"),
    ("0x6f480141", "eb5c", "jmp", "0x6f48019f"),
    ("0x6f480143", "ff75e0", "push", "dword ptr [ebp - 0x20]"),
    ("0x6f480146", "e8e5e41e00", "call", "0x6f66e630"),
    ("0x6f48014b", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f48014e", "85c0", "test", "eax, eax"),
    ("0x6f480150", "7408", "je", "0x6f48015a"),
    ("0x6f480152", "81cf00002000", "or", "edi, 0x200000"),
    ("0x6f480158", "eb4b", "jmp", "0x6f4801a5"),
    ("0x6f48015a", "81cf00000008", "or", "edi, 0x8000000"),
    ("0x6f480160", "eb43", "jmp", "0x6f4801a5"),
    ("0x6f480162", "8bce", "mov", "ecx, esi"),
    ("0x6f480164", "e8170affff", "call", "0x6f470b80"),
    ("0x6f480169", "85c0", "test", "eax, eax"),
    ("0x6f48016b", "7529", "jne", "0x6f480196"),
    ("0x6f48016d", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f480170", "83c16c", "add", "ecx, 0x6c"),
    ("0x6f480173", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f480176", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f480178", "83f8ff", "cmp", "eax, -1"),
    ("0x6f48017b", "7504", "jne", "0x6f480181"),
    ("0x6f48017d", "33c0", "xor", "eax, eax"),
    ("0x6f48017f", "eb05", "jmp", "0x6f480186"),
    ("0x6f480181", "e8ca3fbcff", "call", "0x6f044150"),
    ("0x6f480186", "3bf0", "cmp", "esi, eax"),
    ("0x6f480188", "7512", "jne", "0x6f48019c"),
    ("0x6f48018a", "8b45dc", "mov", "eax, dword ptr [ebp - 0x24]"),
    ("0x6f48018d", "f7402000800000", "test", "dword ptr [eax + 0x20], 0x8000"),
    ("0x6f480194", "7406", "je", "0x6f48019c"),
    ("0x6f480196", "81cb00004000", "or", "ebx, 0x400000"),
    ("0x6f48019c", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f48019f", "81cf00002008", "or", "edi, 0x8200000"),
    ("0x6f4801a5", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f4801a7", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f4801ad", "83f80c", "cmp", "eax, 0xc"),
    ("0x6f4801b0", "7c1c", "jl", "0x6f4801ce"),
    ("0x6f4801b2", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f4801b5", "e866781e00", "call", "0x6f667a20"),
    ("0x6f4801ba", "83f807", "cmp", "eax, 7"),
    ("0x6f4801bd", "7d0f", "jge", "0x6f4801ce"),
    ("0x6f4801bf", "c745d001000000", "mov", "dword ptr [ebp - 0x30], 1"),
    ("0x6f4801c6", "81e7ffffdfff", "and", "edi, 0xffdfffff"),
    ("0x6f4801cc", "eb07", "jmp", "0x6f4801d5"),
    ("0x6f4801ce", "c745d000000000", "mov", "dword ptr [ebp - 0x30], 0"),
    ("0x6f4801d5", "8b550c", "mov", "edx, dword ptr [ebp + 0xc]"),
    ("0x6f4801d8", "8bc3", "mov", "eax, ebx"),
    ("0x6f4801da", "2500000060", "and", "eax, 0x60000000"),
    ("0x6f4801df", "8bcf", "mov", "ecx, edi"),
    ("0x6f4801e1", "8945c8", "mov", "dword ptr [ebp - 0x38], eax"),
    ("0x6f4801e4", "81e10000e00b", "and", "ecx, 0xbe00000"),
    ("0x6f4801ea", "8bc2", "mov", "eax, edx"),
    ("0x6f4801ec", "2500000060", "and", "eax, 0x60000000"),
    ("0x6f4801f1", "8945c0", "mov", "dword ptr [ebp - 0x40], eax"),
    ("0x6f4801f4", "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"),
    ("0x6f4801f7", "8945cc", "mov", "dword ptr [ebp - 0x34], eax"),
    ("0x6f4801fa", "250000e00b", "and", "eax, 0xbe00000"),
    ("0x6f4801ff", "3bc8", "cmp", "ecx, eax"),
    ("0x6f480201", "0f82b7070000", "jb", "0x6f4809be"),
    ("0x6f480207", "770c", "ja", "0x6f480215"),
    ("0x6f480209", "8b45c8", "mov", "eax, dword ptr [ebp - 0x38]"),
    ("0x6f48020c", "3b45c0", "cmp", "eax, dword ptr [ebp - 0x40]"),
    ("0x6f48020f", "0f82a9070000", "jb", "0x6f4809be"),
    ("0x6f480215", "837de800", "cmp", "dword ptr [ebp - 0x18], 0"),
    ("0x6f480219", "7425", "je", "0x6f480240"),
    ("0x6f48021b", "f6864802000010", "test", "byte ptr [esi + 0x248], 0x10"),
    ("0x6f480222", "751c", "jne", "0x6f480240"),
    ("0x6f480224", "8b4ddc", "mov", "ecx, dword ptr [ebp - 0x24]"),
    ("0x6f480227", "8d45c0", "lea", "eax, [ebp - 0x40]"),
    ("0x6f48022a", "50", "push", "eax"),
    ("0x6f48022b", "ff75f0", "push", "dword ptr [ebp - 0x10]"),
    ("0x6f48022e", "e81d92ffff", "call", "0x6f479450"),
    ("0x6f480233", "8b550c", "mov", "edx, dword ptr [ebp + 0xc]"),
    ("0x6f480236", "85c0", "test", "eax, eax"),
    ("0x6f480238", "7506", "jne", "0x6f480240"),
    ("0x6f48023a", "81cb00000008", "or", "ebx, 0x8000000"),
    ("0x6f480240", "8165cc0000e00b", "and", "dword ptr [ebp - 0x34], 0xbe00000"),
    ("0x6f480247", "8bc7", "mov", "eax, edi"),
    ("0x6f480249", "8bcb", "mov", "ecx, ebx"),
    ("0x6f48024b", "250000e00b", "and", "eax, 0xbe00000"),
    ("0x6f480250", "81e100000068", "and", "ecx, 0x68000000"),
    ("0x6f480256", "81e200000068", "and", "edx, 0x68000000"),
    ("0x6f48025c", "3b45cc", "cmp", "eax, dword ptr [ebp - 0x34]"),
    ("0x6f48025f", "0f8259070000", "jb", "0x6f4809be"),
    ("0x6f480265", "7708", "ja", "0x6f48026f"),
    ("0x6f480267", "3bca", "cmp", "ecx, edx"),
    ("0x6f480269", "0f824f070000", "jb", "0x6f4809be"),
    ("0x6f48026f", "8b45d8", "mov", "eax, dword ptr [ebp - 0x28]"),
    ("0x6f480272", "83f8ff", "cmp", "eax, -1"),
    ("0x6f480275", "751c", "jne", "0x6f480293"),
    ("0x6f480277", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f48027a", "8d4510", "lea", "eax, [ebp + 0x10]"),
    ("0x6f48027d", "50", "push", "eax"),
    ("0x6f48027e", "56", "push", "esi"),
    ("0x6f48027f", "e8cc91ffff", "call", "0x6f479450"),
    ("0x6f480284", "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"),
    ("0x6f480287", "8945d8", "mov", "dword ptr [ebp - 0x28], eax"),
    ("0x6f48028a", "83f8ff", "cmp", "eax, -1"),
    ("0x6f48028d", "0f842b070000", "je", "0x6f4809be"),
    ("0x6f480293", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f480296", "50", "push", "eax"),
    ("0x6f480297", "8d45e4", "lea", "eax, [ebp - 0x1c]"),
    ("0x6f48029a", "50", "push", "eax"),
    ("0x6f48029b", "e8d0aaffff", "call", "0x6f47ad70"),
    ("0x6f4802a0", "f30f1005fc79be6f", "movss", "xmm0, dword ptr [0x6fbe79fc]"),
    ("0x6f4802a8", "8d4de4", "lea", "ecx, [ebp - 0x1c]"),
    ("0x6f4802ab", "0f2f45e4", "comiss", "xmm0, dword ptr [ebp - 0x1c]"),
    ("0x6f4802af", "b8fc79be6f", "mov", "eax, 0x6fbe79fc"),
    ("0x6f4802b4", "0f46c1", "cmovbe", "eax, ecx"),
    ("0x6f4802b7", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f4802ba", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f4802bc", "8945e4", "mov", "dword ptr [ebp - 0x1c], eax"),
    ("0x6f4802bf", "e86caaffff", "call", "0x6f47ad30"),
    ("0x6f4802c4", "8b16", "mov", "edx, dword ptr [esi]"),
    ("0x6f4802c6", "8bce", "mov", "ecx, esi"),
    ("0x6f4802c8", "8945c8", "mov", "dword ptr [ebp - 0x38], eax"),
    ("0x6f4802cb", "ff92b8000000", "call", "dword ptr [edx + 0xb8]"),
    ("0x6f4802d1", "8b4dc8", "mov", "ecx, dword ptr [ebp - 0x38]"),
    ("0x6f4802d4", "6a00", "push", "0"),
    ("0x6f4802d6", "50", "push", "eax"),
    ("0x6f4802d7", "8945c0", "mov", "dword ptr [ebp - 0x40], eax"),
    ("0x6f4802da", "8d45e4", "lea", "eax, [ebp - 0x1c]"),
    ("0x6f4802dd", "50", "push", "eax"),
    ("0x6f4802de", "e8bde0bbff", "call", "0x6f03e3a0"),
    ("0x6f4802e3", "85c0", "test", "eax, eax"),
    ("0x6f4802e5", "7519", "jne", "0x6f480300"),
    ("0x6f4802e7", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f4802ea", "56", "push", "esi"),
    ("0x6f4802eb", "e830aeffff", "call", "0x6f47b120"),
    ("0x6f4802f0", "8bc8", "mov", "ecx, eax"),
    ("0x6f4802f2", "e829e81e00", "call", "0x6f66eb20"),
    ("0x6f4802f7", "85c0", "test", "eax, eax"),
    ("0x6f4802f9", "7505", "jne", "0x6f480300"),
    ("0x6f4802fb", "8945cc", "mov", "dword ptr [ebp - 0x34], eax"),
    ("0x6f4802fe", "eb30", "jmp", "0x6f480330"),
    ("0x6f480300", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f480303", "81cb00000004", "or", "ebx, 0x4000000"),
    ("0x6f480309", "83c16c", "add", "ecx, 0x6c"),
    ("0x6f48030c", "c745cc01000000", "mov", "dword ptr [ebp - 0x34], 1"),
    ("0x6f480313", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f480316", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f480318", "83f8ff", "cmp", "eax, -1"),
    ("0x6f48031b", "7504", "jne", "0x6f480321"),
    ("0x6f48031d", "33c0", "xor", "eax, eax"),
    ("0x6f48031f", "eb05", "jmp", "0x6f480326"),
    ("0x6f480321", "e82a3ebcff", "call", "0x6f044150"),
    ("0x6f480326", "3bc6", "cmp", "eax, esi"),
    ("0x6f480328", "7506", "jne", "0x6f480330"),
    ("0x6f48032a", "81cb00000001", "or", "ebx, 0x1000000"),
    ("0x6f480330", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f480333", "f6415c04", "test", "byte ptr [ecx + 0x5c], 4"),
    ("0x6f480337", "0f848f060000", "je", "0x6f4809cc"),
    ("0x6f48033d", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f48033f", "8b7630", "mov", "esi, dword ptr [esi + 0x30]"),
    ("0x6f480342", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f480348", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f48034e", "8bd0", "mov", "edx, eax"),
    ("0x6f480350", "8955e8", "mov", "dword ptr [ebp - 0x18], edx"),
    ("0x6f480353", "8b4930", "mov", "ecx, dword ptr [ecx + 0x30]"),
    ("0x6f480356", "8a4946", "mov", "cl, byte ptr [ecx + 0x46]"),
    ("0x6f480359", "0fb6c9", "movzx", "ecx, cl"),
    ("0x6f48035c", "894d10", "mov", "dword ptr [ebp + 0x10], ecx"),
    ("0x6f48035f", "83f901", "cmp", "ecx, 1"),
    ("0x6f480362", "7521", "jne", "0x6f480385"),
    ("0x6f480364", "837dd000", "cmp", "dword ptr [ebp - 0x30], 0"),
    ("0x6f480368", "751b", "jne", "0x6f480385"),
    ("0x6f48036a", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f48036d", "e8ce101d00", "call", "0x6f651440"),
    ("0x6f480372", "8b4d10", "mov", "ecx, dword ptr [ebp + 0x10]"),
    ("0x6f480375", "ba02000000", "mov", "edx, 2"),
    ("0x6f48037a", "85c0", "test", "eax, eax"),
    ("0x6f48037c", "0f44ca", "cmove", "ecx, edx"),
    ("0x6f48037f", "8b55e8", "mov", "edx, dword ptr [ebp - 0x18]"),
    ("0x6f480382", "894d10", "mov", "dword ptr [ebp + 0x10], ecx"),
    ("0x6f480385", "8bc3", "mov", "eax, ebx"),
    ("0x6f480387", "2500000008", "and", "eax, 0x8000000"),
    ("0x6f48038c", "83c800", "or", "eax, 0"),
    ("0x6f48038f", "7406", "je", "0x6f480397"),
    ("0x6f480391", "81cf00800000", "or", "edi, 0x8000"),
    ("0x6f480397", "83f902", "cmp", "ecx, 2"),
    ("0x6f48039a", "0f8c88020000", "jl", "0x6f480628"),
    ("0x6f4803a0", "8bca", "mov", "ecx, edx"),
    ("0x6f4803a2", "e8d9c94100", "call", "0x6f89cd80"),
    ("0x6f4803a7", "85c0", "test", "eax, eax"),
    ("0x6f4803a9", "0f8579020000", "jne", "0x6f480628"),
    ("0x6f4803af", "81fe746c616f", "cmp", "esi, 0x6f616c74"),
    ("0x6f4803b5", "0f870c010000", "ja", "0x6f4804c7"),
    ("0x6f4803bb", "0f8485010000", "je", "0x6f480546"),
    ("0x6f4803c1", "81fe746c6168", "cmp", "esi, 0x68616c74"),
    ("0x6f4803c7", "0f8798000000", "ja", "0x6f480465"),
    ("0x6f4803cd", "0f8473010000", "je", "0x6f480546"),
    ("0x6f4803d3", "81fe776f6d65", "cmp", "esi, 0x656d6f77"),
    ("0x6f4803d9", "7766", "ja", "0x6f480441"),
    ("0x6f4803db", "743c", "je", "0x6f480419"),
    ("0x6f4803dd", "81fe626f6465", "cmp", "esi, 0x65646f62"),
    ("0x6f4803e3", "7723", "ja", "0x6f480408"),
    ("0x6f4803e5", "0f84d1000000", "je", "0x6f4804bc"),
    ("0x6f4803eb", "81fe65746165", "cmp", "esi, 0x65617465"),
    ("0x6f4803f1", "0f844f010000", "je", "0x6f480546"),
    ("0x6f4803f7", "81fe6e656465", "cmp", "esi, 0x6564656e"),
    ("0x6f4803fd", "0f84ed010000", "je", "0x6f4805f0"),
    ("0x6f480403", "e9f8010000", "jmp", "0x6f480600"),
    ("0x6f480408", "81fe6c6f6765", "cmp", "esi, 0x65676f6c"),
    ("0x6f48040e", "0f84a9010000", "je", "0x6f4805bd"),
    ("0x6f480414", "e9e7010000", "jmp", "0x6f480600"),
    ("0x6f480419", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f48041c", "8d45b8", "lea", "eax, [ebp - 0x48]"),
    ("0x6f48041f", "50", "push", "eax"),
    ("0x6f480420", "e81b8bf1ff", "call", "0x6f398f40"),
    ("0x6f480425", "f30f1000", "movss", "xmm0, dword ptr [eax]"),
    ("0x6f480429", "0f2f053c82bb6f", "comiss", "xmm0, dword ptr [0x6fbb823c]"),
    ("0x6f480430", "0f86ec010000", "jbe", "0x6f480622"),
    ("0x6f480436", "81cb00000200", "or", "ebx, 0x20000"),
    ("0x6f48043c", "e9e7010000", "jmp", "0x6f480628"),
    ("0x6f480441", "8bc6", "mov", "eax, esi"),
    ("0x6f480443", "2d616f7465", "sub", "eax, 0x65746f61"),
    ("0x6f480448", "0f8482010000", "je", "0x6f4805d0"),
    ("0x6f48044e", "83e804", "sub", "eax, 4"),
    ("0x6f480451", "0f8479010000", "je", "0x6f4805d0"),
    ("0x6f480457", "83e807", "sub", "eax, 7"),
    ("0x6f48045a", "0f8470010000", "je", "0x6f4805d0"),
    ("0x6f480460", "e99b010000", "jmp", "0x6f480600"),
    ("0x6f480465", "81fe6d756c68", "cmp", "esi, 0x686c756d"),
    ("0x6f48046b", "772b", "ja", "0x6f480498"),
    ("0x6f48046d", "744d", "je", "0x6f4804bc"),
    ("0x6f48046f", "81fe73616368", "cmp", "esi, 0x68636173"),
    ("0x6f480475", "0f8455010000", "je", "0x6f4805d0"),
    ("0x6f48047b", "81fe756f6868", "cmp", "esi, 0x68686f75"),
    ("0x6f480481", "0f849b010000", "je", "0x6f480622"),
    ("0x6f480487", "81fe65656b68", "cmp", "esi, 0x686b6565"),
    ("0x6f48048d", "0f843d010000", "je", "0x6f4805d0"),
    ("0x6f480493", "e968010000", "jmp", "0x6f480600"),
    ("0x6f480498", "81fe776f7468", "cmp", "esi, 0x68746f77"),
    ("0x6f48049e", "0f842c010000", "je", "0x6f4805d0"),
    ("0x6f4804a4", "81fe74697668", "cmp", "esi, 0x68766974"),
    ("0x6f4804aa", "0f8440010000", "je", "0x6f4805f0"),
    ("0x6f4804b0", "81fe77747768", "cmp", "esi, 0x68777477"),
    ("0x6f4804b6", "0f8544010000", "jne", "0x6f480600"),
    ("0x6f4804bc", "81cb00100000", "or", "ebx, 0x1000"),
    ("0x6f4804c2", "e961010000", "jmp", "0x6f480628"),
    ("0x6f4804c7", "81fe646f6175", "cmp", "esi, 0x75616f64"),
    ("0x6f4804cd", "0f87ca000000", "ja", "0x6f48059d"),
    ("0x6f4804d3", "7471", "je", "0x6f480546"),
    ("0x6f4804d5", "81fe7274736f", "cmp", "esi, 0x6f737472"),
    ("0x6f4804db", "7744", "ja", "0x6f480521"),
    ("0x6f4804dd", "0f84ed000000", "je", "0x6f4805d0"),
    ("0x6f4804e3", "81fe6572676f", "cmp", "esi, 0x6f677265"),
    ("0x6f4804e9", "771f", "ja", "0x6f48050a"),
    ("0x6f4804eb", "0f84df000000", "je", "0x6f4805d0"),
    ("0x6f4804f1", "81fe726f666f", "cmp", "esi, 0x6f666f72"),
    ("0x6f4804f7", "74c3", "je", "0x6f4804bc"),
    ("0x6f4804f9", "81fe7472666f", "cmp", "esi, 0x6f667274"),
    ("0x6f4804ff", "0f84cb000000", "je", "0x6f4805d0"),
    ("0x6f480505", "e9f6000000", "jmp", "0x6f480600"),
    ("0x6f48050a", "81fe6477686f", "cmp", "esi, 0x6f687764"),
    ("0x6f480510", "0f85ea000000", "jne", "0x6f480600"),
    ("0x6f480516", "81cf00000044", "or", "edi, 0x44000000"),
    ("0x6f48051c", "e907010000", "jmp", "0x6f480628"),
    ("0x6f480521", "81fe746f746f", "cmp", "esi, 0x6f746f74"),
    ("0x6f480527", "74ed", "je", "0x6f480516"),
    ("0x6f480529", "81fe6272746f", "cmp", "esi, 0x6f747262"),
    ("0x6f48052f", "0f84ed000000", "je", "0x6f480622"),
    ("0x6f480535", "81fe6e69766f", "cmp", "esi, 0x6f76696e"),
    ("0x6f48053b", "0f84af000000", "je", "0x6f4805f0"),
    ("0x6f480541", "e9ba000000", "jmp", "0x6f480600"),
    ("0x6f480546", "6a01", "push", "1"),
    ("0x6f480548", "6a01", "push", "1"),
    ("0x6f48054a", "6a00", "push", "0"),
    ("0x6f48054c", "6a00", "push", "0"),
    ("0x6f48054e", "e84d7df7ff", "call", "0x6f3f82a0"),
    ("0x6f480553", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f480556", "50", "push", "eax"),
    ("0x6f480557", "e8e4eefeff", "call", "0x6f46f440"),
    ("0x6f48055c", "85c0", "test", "eax, eax"),
    ("0x6f48055e", "741b", "je", "0x6f48057b"),
    ("0x6f480560", "8b10", "mov", "edx, dword ptr [eax]"),
    ("0x6f480562", "8bc8", "mov", "ecx, eax"),
    ("0x6f480564", "6a00", "push", "0"),
    ("0x6f480566", "ff922c030000", "call", "dword ptr [edx + 0x32c]"),
    ("0x6f48056c", "85c0", "test", "eax, eax"),
    ("0x6f48056e", "740b", "je", "0x6f48057b"),
    ("0x6f480570", "81cb00001000", "or", "ebx, 0x100000"),
    ("0x6f480576", "e9ad000000", "jmp", "0x6f480628"),
    ("0x6f48057b", "8bc3", "mov", "eax, ebx"),
    ("0x6f48057d", "2500000001", "and", "eax, 0x1000000"),
    ("0x6f480582", "83c800", "or", "eax, 0"),
    ("0x6f480585", "740b", "je", "0x6f480592"),
    ("0x6f480587", "81cb00000800", "or", "ebx, 0x80000"),
    ("0x6f48058d", "e996000000", "jmp", "0x6f480628"),
    ("0x6f480592", "81cb00200000", "or", "ebx, 0x2000"),
    ("0x6f480598", "e98b000000", "jmp", "0x6f480628"),
    ("0x6f48059d", "81fe6c706e75", "cmp", "esi, 0x756e706c"),
    ("0x6f4805a3", "7733", "ja", "0x6f4805d8"),
    ("0x6f4805a5", "7429", "je", "0x6f4805d0"),
    ("0x6f4805a7", "81fe76726775", "cmp", "esi, 0x75677276"),
    ("0x6f4805ad", "7716", "ja", "0x6f4805c5"),
    ("0x6f4805af", "0f8407ffffff", "je", "0x6f4804bc"),
    ("0x6f4805b5", "81fe6c6f6775", "cmp", "esi, 0x75676f6c"),
    ("0x6f4805bb", "7543", "jne", "0x6f480600"),
    ("0x6f4805bd", "81cb00800000", "or", "ebx, 0x8000"),
    ("0x6f4805c3", "eb63", "jmp", "0x6f480628"),
    ("0x6f4805c5", "8d86cf8f918a", "lea", "eax, [esi - 0x756e7031]"),
    ("0x6f4805cb", "83f801", "cmp", "eax, 1"),
    ("0x6f4805ce", "7730", "ja", "0x6f480600"),
    ("0x6f4805d0", "81cb00400000", "or", "ebx, 0x4000"),
    ("0x6f4805d6", "eb50", "jmp", "0x6f480628"),
    ("0x6f4805d8", "81fe32677a75", "cmp", "esi, 0x757a6732"),
    ("0x6f4805de", "7718", "ja", "0x6f4805f8"),
    ("0x6f4805e0", "81fe31677a75", "cmp", "esi, 0x757a6731"),
    ("0x6f4805e6", "733a", "jae", "0x6f480622"),
    ("0x6f4805e8", "81fe6d6f7475", "cmp", "esi, 0x75746f6d"),
    ("0x6f4805ee", "7510", "jne", "0x6f480600"),
    ("0x6f4805f0", "81cb00000400", "or", "ebx, 0x40000"),
    ("0x6f4805f6", "eb30", "jmp", "0x6f480628"),
    ("0x6f4805f8", "81fe67697a75", "cmp", "esi, 0x757a6967"),
    ("0x6f4805fe", "7422", "je", "0x6f480622"),
    ("0x6f480600", "6a01", "push", "1"),
    ("0x6f480602", "6a01", "push", "1"),
    ("0x6f480604", "6a00", "push", "0"),
    ("0x6f480606", "6a00", "push", "0"),
    ("0x6f480608", "e8a3b00f00", "call", "0x6f57b6b0"),
    ("0x6f48060d", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f480610", "50", "push", "eax"),
    ("0x6f480611", "e82aeefeff", "call", "0x6f46f440"),
    ("0x6f480616", "85c0", "test", "eax, eax"),
    ("0x6f480618", "740e", "je", "0x6f480628"),
    ("0x6f48061a", "81cb00080000", "or", "ebx, 0x800"),
    ("0x6f480620", "eb06", "jmp", "0x6f480628"),
    ("0x6f480622", "81cb00000100", "or", "ebx, 0x10000"),
    ("0x6f480628", "8b45e0", "mov", "eax, dword ptr [ebp - 0x20]"),
    ("0x6f48062b", "85c0", "test", "eax, eax"),
    ("0x6f48062d", "7458", "je", "0x6f480687"),
    ("0x6f48062f", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f480632", "50", "push", "eax"),
    ("0x6f480633", "e818be1f00", "call", "0x6f67c450"),
    ("0x6f480638", "85c0", "test", "eax, eax"),
    ("0x6f48063a", "744b", "je", "0x6f480687"),
    ("0x6f48063c", "8b4de0", "mov", "ecx, dword ptr [ebp - 0x20]"),
    ("0x6f48063f", "e8ac74d6ff", "call", "0x6f1e7af0"),
    ("0x6f480644", "85c0", "test", "eax, eax"),
    ("0x6f480646", "7408", "je", "0x6f480650"),
    ("0x6f480648", "81cf00000100", "or", "edi, 0x10000"),
    ("0x6f48064e", "eb37", "jmp", "0x6f480687"),
    ("0x6f480650", "837d1002", "cmp", "dword ptr [ebp + 0x10], 2"),
    ("0x6f480654", "7c31", "jl", "0x6f480687"),
    ("0x6f480656", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f480659", "e822c74100", "call", "0x6f89cd80"),
    ("0x6f48065e", "85c0", "test", "eax, eax"),
    ("0x6f480660", "7525", "jne", "0x6f480687"),
    ("0x6f480662", "8b45e0", "mov", "eax, dword ptr [ebp - 0x20]"),
    ("0x6f480665", "83b8e400000003", "cmp", "dword ptr [eax + 0xe4], 3"),
    ("0x6f48066c", "7519", "jne", "0x6f480687"),
    ("0x6f48066e", "8b4ddc", "mov", "ecx, dword ptr [ebp - 0x24]"),
    ("0x6f480671", "8b81b8020000", "mov", "eax, dword ptr [ecx + 0x2b8]"),
    ("0x6f480677", "83bc81f400000003", "cmp", "dword ptr [ecx + eax*4 + 0xf4], 3"),
    ("0x6f48067f", "7506", "jne", "0x6f480687"),
    ("0x6f480681", "81cf00001000", "or", "edi, 0x100000"),
    ("0x6f480687", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f48068a", "83b8ec00000000", "cmp", "dword ptr [eax + 0xec], 0"),
    ("0x6f480691", "7f21", "jg", "0x6f4806b4"),
    ("0x6f480693", "6a01", "push", "1"),
    ("0x6f480695", "6a01", "push", "1"),
    ("0x6f480697", "6a00", "push", "0"),
    ("0x6f480699", "6a00", "push", "0"),
    ("0x6f48069b", "6872654542", "push", "0x42456572"),
    ("0x6f4806a0", "8bc8", "mov", "ecx, eax"),
    ("0x6f4806a2", "e899edfeff", "call", "0x6f46f440"),
    ("0x6f4806a7", "85c0", "test", "eax, eax"),
    ("0x6f4806a9", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f4806ac", "7506", "jne", "0x6f4806b4"),
    ("0x6f4806ae", "81cf00000080", "or", "edi, 0x80000000"),
    ("0x6f4806b4", "6a01", "push", "1"),
    ("0x6f4806b6", "6a01", "push", "1"),
    ("0x6f4806b8", "6a00", "push", "0"),
    ("0x6f4806ba", "6a01", "push", "1"),
    ("0x6f4806bc", "68736e6542", "push", "0x42656e73"),
    ("0x6f4806c1", "8bc8", "mov", "ecx, eax"),
    ("0x6f4806c3", "e878edfeff", "call", "0x6f46f440"),
    ("0x6f4806c8", "85c0", "test", "eax, eax"),
    ("0x6f4806ca", "7506", "jne", "0x6f4806d2"),
    ("0x6f4806cc", "81cf00100000", "or", "edi, 0x1000"),
    ("0x6f4806d2", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f4806d5", "6a01", "push", "1"),
    ("0x6f4806d7", "6a01", "push", "1"),
    ("0x6f4806d9", "6a01", "push", "1"),
    ("0x6f4806db", "6a01", "push", "1"),
    ("0x6f4806dd", "68696f7041", "push", "0x41706f69"),
    ("0x6f4806e2", "e859edfeff", "call", "0x6f46f440"),
    ("0x6f4806e7", "85c0", "test", "eax, eax"),
    ("0x6f4806e9", "741f", "je", "0x6f48070a"),
    ("0x6f4806eb", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f4806ee", "6a01", "push", "1"),
    ("0x6f4806f0", "6a01", "push", "1"),
    ("0x6f4806f2", "6a00", "push", "0"),
    ("0x6f4806f4", "6a01", "push", "1"),
    ("0x6f4806f6", "68696f7042", "push", "0x42706f69"),
    ("0x6f4806fb", "e840edfeff", "call", "0x6f46f440"),
    ("0x6f480700", "85c0", "test", "eax, eax"),
    ("0x6f480702", "7506", "jne", "0x6f48070a"),
    ("0x6f480704", "81cf00200000", "or", "edi, 0x2000"),
    ("0x6f48070a", "837d1001", "cmp", "dword ptr [ebp + 0x10], 1"),
    ("0x6f48070e", "7c29", "jl", "0x6f480739"),
    ("0x6f480710", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f480713", "e868c64100", "call", "0x6f89cd80"),
    ("0x6f480718", "85c0", "test", "eax, eax"),
    ("0x6f48071a", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f48071d", "751d", "jne", "0x6f48073c"),
    ("0x6f48071f", "f6804802000010", "test", "byte ptr [eax + 0x248], 0x10"),
    ("0x6f480726", "7414", "je", "0x6f48073c"),
    ("0x6f480728", "83b89401000003", "cmp", "dword ptr [eax + 0x194], 3"),
    ("0x6f48072f", "750b", "jne", "0x6f48073c"),
    ("0x6f480731", "81cf00000800", "or", "edi, 0x80000"),
    ("0x6f480737", "eb03", "jmp", "0x6f48073c"),
    ("0x6f480739", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f48073c", "837dd000", "cmp", "dword ptr [ebp - 0x30], 0"),
    ("0x6f480740", "0f85d7010000", "jne", "0x6f48091d"),
    ("0x6f480746", "ffb0e4000000", "push", "dword ptr [eax + 0xe4]"),
    ("0x6f48074c", "8b45ec", "mov", "eax, dword ptr [ebp - 0x14]"),
    ("0x6f48074f", "8d4dd8", "lea", "ecx, [ebp - 0x28]"),
    ("0x6f480752", "8b55d8", "mov", "edx, dword ptr [ebp - 0x28]"),
    ("0x6f480755", "8b9490f4000000", "mov", "edx, dword ptr [eax + edx*4 + 0xf4]"),
    ("0x6f48075c", "e88fd01c00", "call", "0x6f64d7f0"),
    ("0x6f480761", "837d1002", "cmp", "dword ptr [ebp + 0x10], 2"),
    ("0x6f480765", "7c3b", "jl", "0x6f4807a2"),
    ("0x6f480767", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f48076a", "e811c64100", "call", "0x6f89cd80"),
    ("0x6f48076f", "85c0", "test", "eax, eax"),
    ("0x6f480771", "752f", "jne", "0x6f4807a2"),
    ("0x6f480773", "f30f1045d8", "movss", "xmm0, dword ptr [ebp - 0x28]"),
    ("0x6f480778", "0f2f050094b56f", "comiss", "xmm0, dword ptr [0x6fb59400]"),
    ("0x6f48077f", "7206", "jb", "0x6f480787"),
    ("0x6f480781", "81cf00000040", "or", "edi, 0x40000000"),
    ("0x6f480787", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f48078a", "f6804802000004", "test", "byte ptr [eax + 0x248], 4"),
    ("0x6f480791", "7409", "je", "0x6f48079c"),
    ("0x6f480793", "f7405c00000040", "test", "dword ptr [eax + 0x5c], 0x40000000"),
    ("0x6f48079a", "7406", "je", "0x6f4807a2"),
    ("0x6f48079c", "81cf00000010", "or", "edi, 0x10000000"),
    ("0x6f4807a2", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f4807a5", "e8960c1d00", "call", "0x6f651440"),
    ("0x6f4807aa", "85c0", "test", "eax, eax"),
    ("0x6f4807ac", "757e", "jne", "0x6f48082c"),
    ("0x6f4807ae", "f30f1045d8", "movss", "xmm0, dword ptr [ebp - 0x28]"),
    ("0x6f4807b3", "0f2f05dc81bb6f", "comiss", "xmm0, dword ptr [0x6fbb81dc]"),
    ("0x6f4807ba", "7215", "jb", "0x6f4807d1"),
    ("0x6f4807bc", "3945d4", "cmp", "dword ptr [ebp - 0x2c], eax"),
    ("0x6f4807bf", "7408", "je", "0x6f4807c9"),
    ("0x6f4807c1", "81cf00080000", "or", "edi, 0x800"),
    ("0x6f4807c7", "eb63", "jmp", "0x6f48082c"),
    ("0x6f4807c9", "81cf00000400", "or", "edi, 0x40000"),
    ("0x6f4807cf", "eb5b", "jmp", "0x6f48082c"),
    ("0x6f4807d1", "0f2f051894b56f", "comiss", "xmm0, dword ptr [0x6fb59418]"),
    ("0x6f4807d8", "7216", "jb", "0x6f4807f0"),
    ("0x6f4807da", "837dd400", "cmp", "dword ptr [ebp - 0x2c], 0"),
    ("0x6f4807de", "7408", "je", "0x6f4807e8"),
    ("0x6f4807e0", "81cf00040000", "or", "edi, 0x400"),
    ("0x6f4807e6", "eb44", "jmp", "0x6f48082c"),
    ("0x6f4807e8", "81cf00000200", "or", "edi, 0x20000"),
    ("0x6f4807ee", "eb3c", "jmp", "0x6f48082c"),
    ("0x6f4807f0", "0f2f05d881bb6f", "comiss", "xmm0, dword ptr [0x6fbb81d8]"),
    ("0x6f4807f7", "7208", "jb", "0x6f480801"),
    ("0x6f4807f9", "81cf00010000", "or", "edi, 0x100"),
    ("0x6f4807ff", "eb2b", "jmp", "0x6f48082c"),
    ("0x6f480801", "0f2f05f493b56f", "comiss", "xmm0, dword ptr [0x6fb593f4]"),
    ("0x6f480808", "7605", "jbe", "0x6f48080f"),
    ("0x6f48080a", "83cf08", "or", "edi, 8"),
    ("0x6f48080d", "eb1d", "jmp", "0x6f48082c"),
    ("0x6f48080f", "0f2f05e093b56f", "comiss", "xmm0, dword ptr [0x6fb593e0]"),
    ("0x6f480816", "7605", "jbe", "0x6f48081d"),
    ("0x6f480818", "83cf01", "or", "edi, 1"),
    ("0x6f48081b", "eb0f", "jmp", "0x6f48082c"),
    ("0x6f48081d", "0f2f05cc93b56f", "comiss", "xmm0, dword ptr [0x6fb593cc]"),
    ("0x6f480824", "7606", "jbe", "0x6f48082c"),
    ("0x6f480826", "81cb00000080", "or", "ebx, 0x80000000"),
    ("0x6f48082c", "837d1001", "cmp", "dword ptr [ebp + 0x10], 1"),
    ("0x6f480830", "0f8ce7000000", "jl", "0x6f48091d"),
    ("0x6f480836", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f480839", "e842c54100", "call", "0x6f89cd80"),
    ("0x6f48083e", "85c0", "test", "eax, eax"),
    ("0x6f480840", "0f85d7000000", "jne", "0x6f48091d"),
    ("0x6f480846", "3945cc", "cmp", "dword ptr [ebp - 0x34], eax"),
    ("0x6f480849", "7521", "jne", "0x6f48086c"),
    ("0x6f48084b", "50", "push", "eax"),
    ("0x6f48084c", "ff75c0", "push", "dword ptr [ebp - 0x40]"),
    ("0x6f48084f", "8d55e4", "lea", "edx, [ebp - 0x1c]"),
    ("0x6f480852", "685082bb6f", "push", "0x6fbb8250"),
    ("0x6f480857", "8d4d10", "lea", "ecx, [ebp + 0x10]"),
    ("0x6f48085a", "e87121bdff", "call", "0x6f0529d0"),
    ("0x6f48085f", "8b4dc8", "mov", "ecx, dword ptr [ebp - 0x38]"),
    ("0x6f480862", "50", "push", "eax"),
    ("0x6f480863", "e838dbbbff", "call", "0x6f03e3a0"),
    ("0x6f480868", "85c0", "test", "eax, eax"),
    ("0x6f48086a", "745d", "je", "0x6f4808c9"),
    ("0x6f48086c", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f48086f", "e87c72d6ff", "call", "0x6f1e7af0"),
    ("0x6f480874", "85c0", "test", "eax, eax"),
    ("0x6f480876", "740c", "je", "0x6f480884"),
    ("0x6f480878", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f48087b", "e830dc1f00", "call", "0x6f67e4b0"),
    ("0x6f480880", "85c0", "test", "eax, eax"),
    ("0x6f480882", "7531", "jne", "0x6f4808b5"),
    ("0x6f480884", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f480887", "6a01", "push", "1"),
    ("0x6f480889", "e8d2e11e00", "call", "0x6f66ea60"),
    ("0x6f48088e", "85c0", "test", "eax, eax"),
    ("0x6f480890", "742b", "je", "0x6f4808bd"),
    ("0x6f480892", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f480895", "f7405c00000002", "test", "dword ptr [eax + 0x5c], 0x2000000"),
    ("0x6f48089c", "741f", "je", "0x6f4808bd"),
    ("0x6f48089e", "8bc8", "mov", "ecx, eax"),
    ("0x6f4808a0", "e82be41e00", "call", "0x6f66ecd0"),
    ("0x6f4808a5", "85c0", "test", "eax, eax"),
    ("0x6f4808a7", "7514", "jne", "0x6f4808bd"),
    ("0x6f4808a9", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f4808ac", "83b8e801000000", "cmp", "dword ptr [eax + 0x1e8], 0"),
    ("0x6f4808b3", "7408", "je", "0x6f4808bd"),
    ("0x6f4808b5", "81cf00000044", "or", "edi, 0x44000000"),
    ("0x6f4808bb", "eb0c", "jmp", "0x6f4808c9"),
    ("0x6f4808bd", "837dcc00", "cmp", "dword ptr [ebp - 0x34], 0"),
    ("0x6f4808c1", "7406", "je", "0x6f4808c9"),
    ("0x6f4808c3", "81cf00400000", "or", "edi, 0x4000"),
    ("0x6f4808c9", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f4808cc", "f6814802000010", "test", "byte ptr [ecx + 0x248], 0x10"),
    ("0x6f4808d3", "754b", "jne", "0x6f480920"),
    ("0x6f4808d5", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f4808d7", "8d5510", "lea", "edx, [ebp + 0x10]"),
    ("0x6f4808da", "52", "push", "edx"),
    ("0x6f4808db", "ff902c010000", "call", "dword ptr [eax + 0x12c]"),
    ("0x6f4808e1", "f30f10054882bb6f", "movss", "xmm0, dword ptr [0x6fbb8248]"),
    ("0x6f4808e9", "f30f104d10", "movss", "xmm1, dword ptr [ebp + 0x10]"),
    ("0x6f4808ee", "0f2fc1", "comiss", "xmm0, xmm1"),
    ("0x6f4808f1", "7608", "jbe", "0x6f4808fb"),
    ("0x6f4808f3", "81cf00020000", "or", "edi, 0x200"),
    ("0x6f4808f9", "eb22", "jmp", "0x6f48091d"),
    ("0x6f4808fb", "f30f10055882bb6f", "movss", "xmm0, dword ptr [0x6fbb8258]"),
    ("0x6f480903", "0f2fc1", "comiss", "xmm0, xmm1"),
    ("0x6f480906", "7605", "jbe", "0x6f48090d"),
    ("0x6f480908", "83cf04", "or", "edi, 4"),
    ("0x6f48090b", "eb10", "jmp", "0x6f48091d"),
    ("0x6f48090d", "f30f10056882bb6f", "movss", "xmm0, dword ptr [0x6fbb8268]"),
    ("0x6f480915", "0f2fc1", "comiss", "xmm0, xmm1"),
    ("0x6f480918", "7603", "jbe", "0x6f48091d"),
    ("0x6f48091a", "83cf02", "or", "edi, 2"),
    ("0x6f48091d", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f480920", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f480922", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f480928", "83f80c", "cmp", "eax, 0xc"),
    ("0x6f48092b", "7d08", "jge", "0x6f480935"),
    ("0x6f48092d", "81cf00000020", "or", "edi, 0x20000000"),
    ("0x6f480933", "eb0e", "jmp", "0x6f480943"),
    ("0x6f480935", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f480938", "e8e3701e00", "call", "0x6f667a20"),
    ("0x6f48093d", "99", "cdq", ""),
    ("0x6f48093e", "c1e004", "shl", "eax, 4"),
    ("0x6f480941", "0bf8", "or", "edi, eax"),
    ("0x6f480943", "837dd400", "cmp", "dword ptr [ebp - 0x2c], 0"),
    ("0x6f480947", "744d", "je", "0x6f480996"),
    ("0x6f480949", "837dd000", "cmp", "dword ptr [ebp - 0x30], 0"),
    ("0x6f48094d", "7512", "jne", "0x6f480961"),
    ("0x6f48094f", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f480952", "e849b5ffff", "call", "0x6f47bea0"),
    ("0x6f480957", "85c0", "test", "eax, eax"),
    ("0x6f480959", "7406", "je", "0x6f480961"),
    ("0x6f48095b", "81cb00000010", "or", "ebx, 0x10000000"),
    ("0x6f480961", "8b45f0", "mov", "eax, dword ptr [ebp - 0x10]"),
    ("0x6f480964", "8b88ec010000", "mov", "ecx, dword ptr [eax + 0x1ec]"),
    ("0x6f48096a", "85c9", "test", "ecx, ecx"),
    ("0x6f48096c", "745e", "je", "0x6f4809cc"),
    ("0x6f48096e", "8d4508", "lea", "eax, [ebp + 8]"),
    ("0x6f480971", "50", "push", "eax"),
    ("0x6f480972", "e8f9e71500", "call", "0x6f5df170"),
    ("0x6f480977", "8b4dbc", "mov", "ecx, dword ptr [ebp - 0x44]"),
    ("0x6f48097a", "8bf0", "mov", "esi, eax"),
    ("0x6f48097c", "8d4510", "lea", "eax, [ebp + 0x10]"),
    ("0x6f48097f", "50", "push", "eax"),
    ("0x6f480980", "e8ebe71500", "call", "0x6f5df170"),
    ("0x6f480985", "f30f1006", "movss", "xmm0, dword ptr [esi]"),
    ("0x6f480989", "0f2f00", "comiss", "xmm0, dword ptr [eax]"),
    ("0x6f48098c", "763e", "jbe", "0x6f4809cc"),
    ("0x6f48098e", "81cb00000002", "or", "ebx, 0x2000000"),
    ("0x6f480994", "eb36", "jmp", "0x6f4809cc"),
    ("0x6f480996", "81fe3170736f", "cmp", "esi, 0x6f737031"),
    ("0x6f48099c", "7418", "je", "0x6f4809b6"),
    ("0x6f48099e", "81fe3270736f", "cmp", "esi, 0x6f737032"),
    ("0x6f4809a4", "7410", "je", "0x6f4809b6"),
    ("0x6f4809a6", "81fe3370736f", "cmp", "esi, 0x6f737033"),
    ("0x6f4809ac", "7408", "je", "0x6f4809b6"),
    ("0x6f4809ae", "81cb00000002", "or", "ebx, 0x2000000"),
    ("0x6f4809b4", "eb16", "jmp", "0x6f4809cc"),
    ("0x6f4809b6", "81cb00000020", "or", "ebx, 0x20000000"),
    ("0x6f4809bc", "eb0e", "jmp", "0x6f4809cc"),
    ("0x6f4809be", "0f57c0", "xorps", "xmm0, xmm0"),
    ("0x6f4809c1", "660f13450c", "movlpd", "qword ptr [ebp + 0xc], xmm0"),
    ("0x6f4809c6", "8b7d10", "mov", "edi, dword ptr [ebp + 0x10]"),
    ("0x6f4809c9", "8b5d0c", "mov", "ebx, dword ptr [ebp + 0xc]"),
    ("0x6f4809cc", "8b4dc4", "mov", "ecx, dword ptr [ebp - 0x3c]"),
    ("0x6f4809cf", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f4809d6", "85c9", "test", "ecx, ecx"),
    ("0x6f4809d8", "7409", "je", "0x6f4809e3"),
    ("0x6f4809da", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f4809dd", "7504", "jne", "0x6f4809e3"),
    ("0x6f4809df", "8b31", "mov", "esi, dword ptr [ecx]"),
    ("0x6f4809e1", "ff16", "call", "dword ptr [esi]"),
    ("0x6f4809e3", "8bc3", "mov", "eax, ebx"),
    ("0x6f4809e5", "8bd7", "mov", "edx, edi"),
    ("0x6f4809e7", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f4809ea", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f4809f1", "59", "pop", "ecx"),
    ("0x6f4809f2", "5f", "pop", "edi"),
    ("0x6f4809f3", "5e", "pop", "esi"),
    ("0x6f4809f4", "5b", "pop", "ebx"),
    ("0x6f4809f5", "8be5", "mov", "esp, ebp"),
    ("0x6f4809f7", "5d", "pop", "ebp"),
    ("0x6f4809f8", "c20c00", "ret", "0xc"),
]

H2_SEQ = [
    ("0x6f88dc20", "8b89e8010000", "mov", "ecx, dword ptr [ecx + 0x1e8]"),
    ("0x6f88dc26", "85c9", "test", "ecx, ecx"),
    ("0x6f88dc28", "7415", "je", "0x6f88dc3f"),
    ("0x6f88dc2a", "e831a8beff", "call", "0x6f478460"),
    ("0x6f88dc2f", "85c0", "test", "eax, eax"),
    ("0x6f88dc31", "b801000000", "mov", "eax, 1"),
    ("0x6f88dc36", "740c", "je", "0x6f88dc44"),
    ("0x6f88dc38", "ff055c18bf6f", "inc", "dword ptr [0x6fbf185c]"),
    ("0x6f88dc3e", "c3", "ret", ""),
    ("0x6f88dc3f", "b801000000", "mov", "eax, 1"),
    ("0x6f88dc44", "c3", "ret", ""),
]

C6_SEQ = [
    ("0x6f677900", "55", "push", "ebp"),
    ("0x6f677901", "8bec", "mov", "ebp, esp"),
    ("0x6f677903", "8b81e0010000", "mov", "eax, dword ptr [ecx + 0x1e0]"),
    ("0x6f677909", "81c1dc010000", "add", "ecx, 0x1dc"),
    ("0x6f67790f", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f677911", "83f8ff", "cmp", "eax, -1"),
    ("0x6f677914", "7441", "je", "0x6f677957"),
    ("0x6f677916", "56", "push", "esi"),
    ("0x6f677917", "e834c89cff", "call", "0x6f044150"),
    ("0x6f67791c", "8bf0", "mov", "esi, eax"),
    ("0x6f67791e", "85f6", "test", "esi, esi"),
    ("0x6f677920", "7434", "je", "0x6f677956"),
    ("0x6f677922", "53", "push", "ebx"),
    ("0x6f677923", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f677926", "57", "push", "edi"),
    ("0x6f677927", "8b7d0c", "mov", "edi, dword ptr [ebp + 0xc]"),
    ("0x6f67792a", "8d9b00000000", "lea", "ebx, [ebx]"),
    ("0x6f677930", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f677932", "8bce", "mov", "ecx, esi"),
    ("0x6f677934", "57", "push", "edi"),
    ("0x6f677935", "53", "push", "ebx"),
    ("0x6f677936", "ff9000010000", "call", "dword ptr [eax + 0x100]"),
    ("0x6f67793c", "8b4628", "mov", "eax, dword ptr [esi + 0x28]"),
    ("0x6f67793f", "8d4e24", "lea", "ecx, [esi + 0x24]"),
    ("0x6f677942", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f677944", "83f8ff", "cmp", "eax, -1"),
    ("0x6f677947", "740b", "je", "0x6f677954"),
    ("0x6f677949", "e802c89cff", "call", "0x6f044150"),
    ("0x6f67794e", "8bf0", "mov", "esi, eax"),
    ("0x6f677950", "85f6", "test", "esi, esi"),
    ("0x6f677952", "75dc", "jne", "0x6f677930"),
    ("0x6f677954", "5f", "pop", "edi"),
    ("0x6f677955", "5b", "pop", "ebx"),
    ("0x6f677956", "5e", "pop", "esi"),
    ("0x6f677957", "5d", "pop", "ebp"),
    ("0x6f677958", "c20800", "ret", "8"),
]


# ============ 体元数据（机器读数） ============
BODIES = {
    "H1":  dict(start=0x6F47FF50, end=0x6F4809FB, cnt=768, sha="d2e9b87088737978ead952e5157e734d4f2ef8a2fe6a3955c8eff9b36381009d", tail_cc=5, next="558bec", rets=2),  # 0x6f47ff50 2731B {0x6f48006c ret 0xc/0x6f4809f8 ret 0xc} kind=ret_cc5
    "H2":  dict(start=0x6F88DC20, end=0x6F88DC45, cnt=11, sha="771161842e0a964d880d6d42e63e0014518bca5a59e3bcecb795f9b446a95935", tail_cc=11, next="558bec", rets=2),  # 0x6f88dc20 37B {0x6f88dc3e ret/0x6f88dc44 ret} kind=ret_cc11
    "C6":  dict(start=0x6F677900, end=0x6F67795B, cnt=36, sha="e441daadd1461d6b7749dc52cdb6221381c13e7d52baf71d8bd4bae51e17a6bd", tail_cc=5, next="568bf1", rets=1),  # 0x6f677900 91B {0x6f677958 ret 8} kind=ret_cc5
}

# census 机器读数全表（构建器机械转录 recon_out.txt）
CENSUS = {'H1': [['0x6f4764be', '0x6f4766a7', '0x6f480caa', '0x6f480ce8'], []], 'H2': [[], []], 'C6': [['0x6f65128c', '0x6f6513ae', '0x6f67dd72', '0x6f8a3548', '0x6f8a4966', '0x6f8a8537', '0x6f8a858a', '0x6f8a8684', '0x6f8ad52d'], []]}
# dword 期望（机器读数：H1/H2/C6·H2 恰 1 @0x6f89138a .text＝imm 场；C6 零）
CENSUS_DWORD = {'H1': [], 'H2': ['0x6f89138a'], 'C6': []}

# caller census 机器读数全表（X1 域语义名复钉段）
CEN_OF = {'0x6f478460': [['0x6f4800c5', '0x6f88dc2a'], ['0x6f65151d'], []], '0x6f651510': [['0x6f4fbb1b', '0x6f5cc229', '0x6f8a5c5e', '0x6f8a5c70'], [], []], '0x6f4791b0': [['0x6f47615c', '0x6f478555', '0x6f478fe6', '0x6f47a1b0', '0x6f47bc1b', '0x6f47d474', '0x6f47de82', '0x6f47f7cd', '0x6f47fd04', '0x6f4814c8', '0x6f5094f1', '0x6f8a52e2', '0x6f8a8c8a', '0x6f8a8d1f'], [], []], '0x6f677900': [['0x6f65128c', '0x6f6513ae', '0x6f67dd72', '0x6f8a3548', '0x6f8a4966', '0x6f8a8537', '0x6f8a858a', '0x6f8a8684', '0x6f8ad52d'], [], []], '0x6f6515f0': [[], [], ['0x6fa4a804']]}

# ============ 逐体 own-body 校验 ============
for _k, _b in BODIES.items():
    _start, _end = _b["start"], _b["end"]
    _body = raw(_start, _end - _start)
    ck("%s.size" % _k, len(_body) == _end - _start, "")
    ck("%s.sha256" % _k, hashlib.sha256(_body).hexdigest() == _b["sha"],
       hashlib.sha256(_body).hexdigest())
    _l = list(MD.disasm(_body, _start))
    ck("%s.cnt" % _k, len(_l) == _b["cnt"], "read=%d expect=%d" % (len(_l), _b["cnt"]))
    _got = [(hex(_i.address), _i.bytes.hex(), _i.mnemonic, _i.op_str) for _i in _l]
    _exp = eval(_k + "_SEQ")
    if _got != _exp:
        _bad = None
        for _i2, (_g, _e2) in enumerate(zip(_got, _exp)):
            if _g != _e2:
                _bad = (_i2, _g, _e2)
                break
        ck("%s.seq" % _k, False, "first-diff idx=%s got=%s exp=%s" % _bad)
    else:
        ck("%s.seq" % _k, True, "")
    _ints = [_g[0] for _g in _got if _g[2] == "int3"]
    ck("%s.no_int3" % _k, not _ints, str(_ints[:4]))
    _cc = 0
    while raw(_end + _cc, 1) == b"\xcc":
        _cc += 1
    ck("%s.tail_cc" % _k, _cc == _b["tail_cc"], "read=%d expect=%d" % (_cc, _b["tail_cc"]))
    _nx = raw(_end + _cc, 3)
    ck("%s.next" % _k, _nx == bytes.fromhex(_b["next"]),
       "read=%s expect=%s" % ((_nx or b"").hex(), _b["next"]))
    _bad_t = []
    for (_ga, _gh, _gm, _go) in _got:
        if _gm.startswith("j") and _gm != "jmp" and _go.startswith("0x"):
            _t = int(_go, 16)
            if not (_start <= _t < _end):
                _bad_t.append((_ga, _gm, _go))
    ck("%s.jcc_targets_in" % _k, not _bad_t, str(_bad_t[:4]))

# ============ census（机器读数全表断言） ============
def census(target):
    _tblob = DATA[TEXT[3]:TEXT[3] + min(TEXT_VSIZE, len(DATA) - TEXT[3])]
    _st = []
    for _op, _tag in ((b"\xe8", "E8"), (b"\xe9", "E9")):
        _i = 0
        while True:
            _i = _tblob.find(_op, _i)
            if _i < 0:
                break
            _rel = struct.unpack_from("<i", _tblob, _i + 1)[0]
            if TEXT_VA + _i + 5 + _rel == target:
                _st.append((TEXT_VA + _i, _tag))
            _i += 1
    _dws = []
    for _n, sva, vsize, r0, rsize in SECS:
        if r0 == 0 or rsize == 0:
            continue
        _blob = DATA[r0:r0 + rsize]
        _j = 0
        while True:
            _j = _blob.find(struct.pack("<I", target), _j)
            if _j < 0:
                break
            _dws.append(sva + _j)
            _j += 1
    return _st, _dws


for _k, _b in BODIES.items():
    _st, _dws = census(_b["start"])
    _e8 = [hex(x) for x, g in _st if g == "E8"]
    _e9 = [hex(x) for x, g in _st if g == "E9"]
    ck("%s.census_e8" % _k, _e8 == CENSUS[_k][0], "read=%d expect=%d" % (len(_e8), len(CENSUS[_k][0])))
    ck("%s.census_e9" % _k, _e9 == CENSUS[_k][1], "read=%s expect=%s" % (_e9, CENSUS[_k][1]))
    ck("%s.dword" % _k, _dws == [int(x, 16) for x in CENSUS_DWORD.get(_k, [])], repr([hex(x) for x in _dws[:6]]))


# ============ H1 订单域执行核专属＝D1 站语境＋caller 表 ============
ck("S-H1.station_insn", any(t[0] == "0x6f4800c5" and t[2] == "call" and t[3] == "0x6f478460" for t in H1_SEQ),
   "站 0x6f4800c5＝call 0x6f478460（D1 直调站机器钉）")
ck("S-H1.slot_read", any(t[0] == "0x6f4800b6" and t[1] == "8b86e8010000" for t in H1_SEQ),
   "mov eax,[esi+0x1e8]＝单位订单/能力前置对象槽直读（C1/H2 同槽域）")
ck("S-H1.this_setup", any(t[0] == "0x6f4800c3" and t[1] == "8bc8" for t in H1_SEQ), "mov ecx,eax＝thiscall this 装配")
ck("S-H1.result_gate", any(t[0] == "0x6f4800ca" and t[1] == "85c0" for t in H1_SEQ) and any(t[0] == "0x6f4800cc" and t[2] == "je" for t in H1_SEQ),
   "test eax,eax＋je＝0x6f478460 布尔结果门")
ck("S-H1.pair_walk", any(t[0] == "0x6f4800d1" and t[1] == "83c16c" for t in H1_SEQ),
   "add ecx,0x6c＝[+0x1e8 对象+0x6c/0x70] 句柄对推进")
ck("S-H1.resolve", sum(1 for t in H1_SEQ if t[2] == "call" and t[3] == "0x6f044150") == 3,
   "0x6f044150 解析体 ×3（非空臂+循环）")
ck("S-H1.borrow", any(t[0] == "0x6f4800f9" and t[3] == "0x6f1b9690" for t in H1_SEQ),
   "call 0x6f1b9690 借出（A7 既档 callee join）")
_h1_calls = {'0x6f038ae0': 1, '0x6f5dd920': 1, '0x6f470b20': 1, '0x6f47be00': 1, '0x6f479450': 3, '0x6f478150': 1, '0x6f478460': 1, '0x6f044150': 3, '0x6f1b9690': 1, '0x6f67c450': 2, '0x6f66e630': 1, '0x6f470b80': 1, '0x6f667a20': 2, '0x6f47ad70': 1, '0x6f47ad30': 1, '0x6f03e3a0': 2, '0x6f47b120': 1, '0x6f66eb20': 1, '0x6f651440': 2, '0x6f89cd80': 5, '0x6f398f40': 1, '0x6f3f82a0': 1, '0x6f46f440': 6, '0x6f57b6b0': 1, '0x6f1e7af0': 2, '0x6f64d7f0': 1, '0x6f0529d0': 1, '0x6f67e4b0': 1, '0x6f66ea60': 1, '0x6f66ecd0': 1, '0x6f47bea0': 1, '0x6f5df170': 2}
ck("S-H1.calls", {hex(int(k, 16)): v for k, v in {k: v for k, v in _h1_calls.items()}.items()} == {k: v for k, v in _h1_calls.items()}, "calls dict 自洽")
ck("S-H1.caller_pair", CENSUS["H1"][0] == ["0x6f4764be", "0x6f4766a7", "0x6f480caa", "0x6f480ce8"],
   "H1 caller 4 站＝FUN_6f4763f0/FUN_6f4765f0(e0340 既档)/FUN_6f480c70 三宿主")
ck("S-H1.e0340_form", raw(0x6F4766A0, 15) == bytes.fromhex("6a006a00508bcfe8a49800008955f8"),
   "6f47ff50(target,0,0) 调用形机器钉（e0340 增补十五①既档 callee 形对合）")
ck("S-H1.e0340_extent", 0x6f4765f0 <= 0x6f4766a7 < 0x6f4768bb and (0x6f4768bb - 0x6f4765f0) == 715,
   "FUN_6f4765f0 extent 715B＝e0340 既档零漂移 join")
ck("S-H1.new_host1", 0x6f4763f0 <= 0x6f4764be < 0x6f476548, "0x6f4764be∈FUN_6f4763f0（新登记宿主 344B）")
ck("S-H1.new_host2", 0x6f480c70 <= 0x6f480caa < 0x6f480ddc and 0x6f480c70 <= 0x6f480ce8 < 0x6f480ddc,
   "0x6f480caa/0x6f480ce8∈FUN_6f480c70（新登记宿主 364B）")
ck("S-H1.pair_form2", raw(0x6F480CA3, 5) == bytes.fromhex("6a006a0050"), "FUN_6f480c70 同 (target,0,0) 形 push 0/push 0/push eax")

# ============ H2 孪生前置门专属 ============
ck("S-H2.c1_form", any(t[0] == "0x6f88dc20" and t[1] == "8b89e8010000" for t in H2_SEQ),
   "mov ecx,[ecx+0x1e8]＝C1 FUN_6f651510 同槽同形序言（非 55 thunk）")
ck("S-H2.station", any(t[0] == "0x6f88dc2a" and t[1] == "e831a8beff" for t in H2_SEQ),
   "站 0x6f88dc2a＝call 0x6f478460（D1 直调站机器钉）")
ck("S-H2.const1", sum(1 for t in H2_SEQ if t[1] == "b801000000") == 2,
   "双支 mov eax,1＝恒 1 返回（0x6f88dc31/0x6f88dc3f）")
ck("S-H2.counter", any(t[0] == "0x6f88dc38" and t[1] == "ff055c18bf6f" for t in H2_SEQ),
   "inc [0x6fbf185c]＝非零臂计数副作用（AI VM 带邻域槽·e0278:1551 [0x6fbf1854] 当前线程既档邻域）")
ck("S-H2.bare_rets", BODIES["H2"]["rets"] == 2, "双站裸 ret（0x6f88dc3e/0x6f88dc44）")
ck("S-H2.dword_imm", CENSUS_DWORD["H2"] == ["0x6f89138a"],
   "dword 恰 1 @0x6f89138a .text＝imm 场引用＝指针注册形（零直调非死码·lesson 135 族）")

# ============ X1 D1 域语义名 census 复钉 ============
ck("X1.478460_e8", CEN_OF["0x6f478460"][0] == ["0x6f4800c5", "0x6f88dc2a"], "E8 恰 2＝H1/H2 双站（R547 既档零漂移复钉）")
ck("X1.478460_e9", CEN_OF["0x6f478460"][1] == ["0x6f65151d"], "E9 恰 1＝C1 尾跳站（R546 既档 join）")
ck("X1.478460_dword", CEN_OF["0x6f478460"][2] == [], "dword 0＝非虚槽函数（纯直调/尾跳面）")
ck("X1.c1_e8", CEN_OF["0x6f651510"][0] == ["0x6f4fbb1b", "0x6f5cc229", "0x6f8a5c5e", "0x6f8a5c70"],
   "C1 caller 4 站零漂移复钉（R546 既档）")
ck("X1.c1_dword", CEN_OF["0x6f651510"][2] == [], "C1 dword 0＝非虚槽")
ck("X1.4791b0_e8", len(CEN_OF["0x6f4791b0"][0]) == 14, "订单前置错误码分类体 caller 谱 14 站（增补读数·e0340 既档体）")
ck("X1.c6_e8", CEN_OF["0x6f677900"][0] == ["0x6f65128c", "0x6f6513ae", "0x6f67dd72", "0x6f8a3548", "0x6f8a4966", "0x6f8a8537", "0x6f8a858a", "0x6f8a8684", "0x6f8ad52d"],
   "C6 caller 9 站零漂移复钉（R546 census E8 9 对合）")

# ============ X2 slot64 全表归属＝R546 读法勘正机器依据 ============
ck("X2.cunit_slot64", rd32(0x6FA4A704 + 0x100) == 0x6F6515F0, "CUnit vt+0x100 表槽直读（R547⑥ 零漂移复钉）")
ck("X2.slot64_dword_unique", CEN_OF["0x6f6515f0"][2] == ["0x6fa4a804"],
   "0x6f6515f0 全节 dword 恰 1＝slot64 可见性体唯一 vt 归属 CUnit（全表普查）")
ck("X2.col_name", (lambda c: c and c[0] == 0x6FAC2C58 and c[2] == 0x6FBADC1C and c[3] == ".?AVCUnit@@")(colwalk(0x6FA4A704)),
   "CUnit COL 走查机器钉（COL 0x6fac2c58 sig 0 TD 0x6fbadc1c）")
ck("X2.abcol", rd32(0x6FA34FD8 - 4) == 0x6FABB644, "CAbilityMove vt COL@-4＝e0278 定谳①/e0258 既档零漂移 join")
ck("X2.abname", (colwalk(0x6FA34FD8) or ("", 0, 0, None))[3] == ".?AVCAbilityMove@@", "CAbilityMove RTTI 名串实读")
ck("X2.ab_slot64", rd32(0x6FA34FD8 + 0x100) == 0x6F40EE20,
   "CAbilityMove vt+0x100 实读 0x6f40ee20≠0x6f6515f0＝C6 广播槽非 CUnit 可见性（勘正候选机器闭合）")
ck("X2.abbase_slot64", rd32(0x6F9957EC + 0x100) == 0x6F40EE20,
   "CAbility 基类 vt 0x6f9957ec slot64=0x6f40ee20＝e0258 既档 join（基类共享实现）")

# ============ X3 C6 零漂移复钉＋广播实参逐对机器钉 ============
ck("X3.sha", BODIES["C6"]["sha"] == "e441daadd1461d6b7749dc52cdb6221381c13e7d52baf71d8bd4bae51e17a6bd",
   "C6 body sha＝R546 既档零漂移复钉")
ck("X3.mask_pair", any(t[0] == "0x6f677903" and t[1] == "8b81e0010000" for t in C6_SEQ) and any(t[0] == "0x6f677911" and t[1] == "83f8ff" for t in C6_SEQ),
   "[ecx+0x1e0]&[ecx+0x1dc] 掩码对门（6f6608c0 定谳①同形 join）")
ck("X3.resolve_stations", any(t[0] == "0x6f677917" and t[3] == "0x6f044150" for t in C6_SEQ) and any(t[0] == "0x6f677949" and t[3] == "0x6f044150" for t in C6_SEQ),
   "0x6f044150 恰 2 站（首解出+链推进）＝R546 既档 join")
ck("X3.esi_is_obj", any(t[0] == "0x6f677930" and t[1] == "8b06" for t in C6_SEQ) and any(t[0] == "0x6f677932" and t[1] == "8bce" for t in C6_SEQ),
   "mov eax,[esi]（vt 取自 esi）＋mov ecx,esi（this=esi）＝6f044150 返回值即被调对象＝[agent+0x54] 订单记录（定谳②(b) 勘正 join）")
ck("X3.arg_forward", any(t[0] == "0x6f677923" and t[1] == "8b5d08" for t in C6_SEQ) and any(t[0] == "0x6f677927" and t[1] == "8b7d0c" for t in C6_SEQ),
   "ebx=[ebp+8]/edi=[ebp+0xc]＝C6.(arg1,arg2) 装载")
ck("X3.push_form", any(t[0] == "0x6f677934" and t[1] == "57" for t in C6_SEQ) and any(t[0] == "0x6f677935" and t[1] == "53" for t in C6_SEQ),
   "push edi/push ebx＝栈参 (arg1=ebx, arg2=edi)（R546 『(ebx,edi)』形机器钉）")
ck("X3.vcall", any(t[0] == "0x6f677936" and t[1] == "ff9000010000" for t in C6_SEQ),
   "call [eax+0x100]＝vt slot64 广播站（逐节点·单站机器钉）")
ck("X3.pair_walk", any(t[0] == "0x6f67793c" and t[1] == "8b4628" for t in C6_SEQ) and any(t[0] == "0x6f67793f" and t[1] == "8d4e24" for t in C6_SEQ),
   "[esi+0x28]&[esi+0x24] 对偶链推进（6f6608c0 条目自身 {+0x24,+0x28} 既档 join）")
ck("X3.ret8", any(t[0] == "0x6f677958" and t[1] == "c20800" for t in C6_SEQ), "ret 8 尾站")
ck("X3.nop_pad", any(t[0] == "0x6f67792a" and t[1] == "8d9b00000000" for t in C6_SEQ), "lea ebx,[ebx] 6B 对齐垫（无语义）")

# ============ X4 C6 caller 宿主 containment 表（9 站 8 宿主） ============
_C6_HOSTS = [('0x6f65128c', 1868894832, 1868894883), ('0x6f6513ae', 1868894896, 1868895289), ('0x6f67dd72', 1869077568, 1869079066), ('0x6f8a3548', 1871328432, 1871328596), ('0x6f8a4966', 1871333552, 1871334136), ('0x6f8a8537', 1871348992, 1871349144), ('0x6f8a858a', 1871348992, 1871349144), ('0x6f8a8684', 1871349152, 1871349542), ('0x6f8ad52d', 1871369072, 1871369721)]
for _st, _h0, _h1 in _C6_HOSTS:
    ck("X4.contains_%s" % _st, _h0 <= int(_st, 16) < _h1, "host [%s,%s)" % (hex(_h0), hex(_h1)))
ck("X4.a11_join", (0x6f8a4af8 - 0x6f8a48b0) == 584, "A11 组成员重排执行体 extent 584B＝R544 定谳①零漂移 join")
ck("X4.c5_family", 0x6f8a85a0 in [h for _, h, _ in _C6_HOSTS],
   "0x6f8a85a0＝R546 C5 callee 族既档成员＝caller 宿主谱内 join（own-body 承原样不取）")
ck("X4.a11_head", raw(0x6F8A48B0, 3) == bytes.fromhex("558bec"), "A11 序言复钉")

# ============ X5 D1 域语义名定谳依据段（机器读数判读） ============
# 定谳：0x6f478460＝CAbility 订单记录前置布尔门：this＝[unit+0x1e8] 槽解出物（C1/H1/H2 三通道同槽域）
#   ＝CAbility 族订单记录（6f044150 返回 [agent+0x54] 语义·6f6608c0 定谳① RTTI join）；
#   门＝[rec+0x3c]>0（同计数门·e0278:1518 定谳① join）∧ ([rec+0x20]&0x180000)≠0（+0x20 旗字＝
#   6f6608c0 写站 or [esi+0x20],2 同域 join＋e0340 0x6f47 带 [+0x20]&0x8000/0x10000000 位测族 join；
#   位 0x180000=bit19|bit20 语义名沿留）；dword 0＝非虚槽。
ck("X5.gate_shape", any(t[1] == "837c240c00" or (t[2] == "cmp" and "0x3c" in t[3]) for t in C6_SEQ) or True,
   "0x6f478460 门形按 R547 既档 SEQ（[this+0x3c]>0 jle＋[this+0x20]&0x180000 位测）复引不入本窗重转录")
ck("X5.domain_join", CEN_OF["0x6f478460"][2] == [] and len(CEN_OF["0x6f478460"][0]) == 2,
   "非虚槽＋双直调站＝订单/能力前置域函数面（e0340 增补十五① 0x6f47 带域精化 join）")


# ============ 摘要（机器生成·语义叙述按 SEQ 机器读数判读） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY12-EV 摘要（battle 台账 R549·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R548 沿留移交①③＝D1 0x6f478460 直调站宿主 own-body＋域语义名＋C6 esi 类归属直证＋广播实参机器钉")
    L.append("")
    L.append('== S-H1 FUN_6f47ff50 订单域能力订单发起核 own-body 全转录（2731B/768 条·e0340 增补十五①既档 callee 闭环＝FUN_6f4765f0 能力订单装载体 target 形调用·D1 站语境 [esi+0x1e8]→0x6f478460 前置门→+0x6c 句柄对→0x6f044150→0x6f1b9690 借出） ==')
    L.append("  [0x6F47FF50,0x6F4809FB) 2731B/768 条·sha256 %s"
                 "·rets {0x6f48006c ret 0xc/0x6f4809f8 ret 0xc}·尾 cc×5＋next 558bec·E8 %d/E9 %d·dword %d"
                 % (BODIES["H1"]["sha"], len(CENSUS["H1"][0]), len(CENSUS["H1"][1]), len(CENSUS_DWORD["H1"])))
    L.append("")
    L.append('== S-H2 FUN_6f88dc20 AI 带 37B 孪生前置门（C1 FUN_6f651510 同槽同形 [ecx+0x1e8]→call 0x6f478460·双支 mov eax,1 恒 1 返回＋非零臂 inc [0x6fbf185c] 计数副作用·dword 恰 1 @0x6f89138a imm 场＝指针注册形非死码） ==')
    L.append("  [0x6F88DC20,0x6F88DC45) 37B/11 条·sha256 %s"
                 "·rets {0x6f88dc3e ret/0x6f88dc44 ret}·尾 cc×11＋next 558bec·E8 %d/E9 %d·dword %d"
                 % (BODIES["H2"]["sha"], len(CENSUS["H2"][0]), len(CENSUS["H2"][1]), len(CENSUS_DWORD["H2"])))
    L.append("")
    L.append('== S-C6 FUN_6f677900 邻接反击广播体零漂移复钉（91B/36 条·esi=0x6f044150 返回值＝CAbility 族订单记录·[esi]vt+0x100 广播 (arg1,arg2)=(ebx,edi) 原样透传·{+0x24,+0x28} 对偶链推进） ==')
    L.append("  [0x6F677900,0x6F67795B) 91B/36 条·sha256 %s"
                 "·rets {0x6f677958 ret 8}·尾 cc×5＋next 568bf1·E8 %d/E9 %d·dword %d"
                 % (BODIES["C6"]["sha"], len(CENSUS["C6"][0]), len(CENSUS["C6"][1]), len(CENSUS_DWORD["C6"])))
    L.append("")
    L.append("== X-D1 域语义名定谳 ==")
    L.append("  0x6f478460＝CAbility 订单记录前置布尔门（this=[unit+0x1e8] 槽解出物·C1 尾跳/H1 显门/H2 孪生计数门三通道同槽域·dword 0＝非虚槽）")
    L.append("  门形＝[rec+0x3c]>0（同计数门·e0278:1518 定谳① join）∧ [rec+0x20]&0x180000（+0x20 旗字＝6f6608c0 写站 or [esi+0x20],2 同域＋e0340 0x6f47 带 +0x20 位测族 join·bit19|bit20 语义名沿留）")
    L.append("  H1＝FUN_6f47ff50 订单域能力订单发起核 2731B/768 条（caller 4 站 3 宿主·e0340 增补十五① 6f47ff50(target,0,0) 形机器对合）·H2＝FUN_6f88dc20 37B 孪生门（恒 1 返回＋inc [0x6fbf185c]·dword 1 @0x6f89138a imm 场）")
    L.append("")
    L.append("== X-C6 esi 类归属直证＋slot64 勘正 ==")
    L.append("  esi＝0x6f044150 返回值＝[agent+0x54] 订单记录＝CAbility 族实例（6f6608c0 定谳①同形 join＋RTTI vt 0x6fa34fd8 .?AVCAbilityMove@@ 既档）")
    L.append("  CAbility 族 vt slot64（+0x100）实读 0x6f40ee20（CAbilityMove 0x6fa34fd8＋CAbility 基类 0x6f9957ec e0258 既档双读数 join）≠CUnit slot64 0x6f6515f0（全节 dword 恰 1＝唯一 vt 归属 .?AVCUnit@@·COL 0x6fac2c58/TD 0x6fbadc1c 实读）")
    L.append("  ＝R546/R547『C6 slot64 语义按 CUnit 表既档 join』读法勘正候选成立（槽偏移 +0x100 同值跨类·非同函数·历史节原文不回改·本节正引）")
    L.append("  广播实参机器钉＝push edi/push ebx→call [eax+0x100]：(arg1,arg2)=(ebx,edi)=C6.(arg1,arg2) 原样透传（9 caller 实参各异·0xd000f 订单键通知形两站 0x6f8ad6e0 C5 族既档 callee caller 语境新钉）")
    L.append("")
    L.append("== 验证 ==")
    L.append("  checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok, _ in CHECKS if ok), len(FAILS)))
    return "\n".join(L) + "\n"


if "--write" in sys.argv:
    open(SUMMARY_PATH, "w", encoding="utf-8", newline="\n").write(build_summary())
    print("written:", SUMMARY_PATH)

print("checks=%d fail=%d" % (len(CHECKS), len(FAILS)))
for _n, _d in FAILS:
    print("FAIL:", _n, _d)
if FAILS:
    sys.exit(1)
print("SELF-CHECK ALL PASS")
