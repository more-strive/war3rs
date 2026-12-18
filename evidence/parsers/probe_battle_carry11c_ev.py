# probe_battle_carry11c_ev.py -- BATTLE-CARRY11-EV 末棒（battle 台账 R548）零桥 capstone PE 直读取证探针：
#   R547 沿留④主面＝C3 getter 对三体 own-body 全转录（IsUnitInRange/位置域）：
#   E1 0x6f10d790 管理器现位读薄门（真界勘正 32B/13 条）＋E2 0x6f03ebf0 provider
#   参数化位置读 123B/48 条＋E3 0x6f0529d0 soft_add 软浮点加 274B/108 条定谳实锤
#   （e0231『时间源读』读法勘正·e0253 soft_add 标注机器坐实）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 build_probe11c.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry11c_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry11c-ev.txt"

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


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA, TEXT_VSIZE = TEXT[1], TEXT[2]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


# ============ SEQ 期望表（生成器机器产出） ============

E1_SEQ = [
    ("0x6f10d790", "55", "push", "ebp"),
    ("0x6f10d791", "8bec", "mov", "ebp, esp"),
    ("0x6f10d793", "ff7174", "push", "dword ptr [ecx + 0x74]"),
    ("0x6f10d796", "8d4170", "lea", "eax, [ecx + 0x70]"),
    ("0x6f10d799", "50", "push", "eax"),
    ("0x6f10d79a", "51", "push", "ecx"),
    ("0x6f10d79b", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f10d79e", "8b0db05fbc6f", "mov", "ecx, dword ptr [0x6fbc5fb0]"),
    ("0x6f10d7a4", "e867b6ffff", "call", "0x6f108e10"),
    ("0x6f10d7a9", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f10d7ac", "5d", "pop", "ebp"),
    ("0x6f10d7ad", "c20400", "ret", "4"),
]

E2_SEQ = [
    ("0x6f03ebf0", "55", "push", "ebp"),
    ("0x6f03ebf1", "8bec", "mov", "ebp, esp"),
    ("0x6f03ebf3", "83ec1c", "sub", "esp, 0x1c"),
    ("0x6f03ebf6", "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"),
    ("0x6f03ebf9", "53", "push", "ebx"),
    ("0x6f03ebfa", "8bd9", "mov", "ebx, ecx"),
    ("0x6f03ebfc", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f03ebff", "56", "push", "esi"),
    ("0x6f03ec00", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f03ec02", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f03ec05", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f03ec08", "8d9384000000", "lea", "edx, [ebx + 0x84]"),
    ("0x6f03ec0e", "57", "push", "edi"),
    ("0x6f03ec0f", "8d45f0", "lea", "eax, [ebp - 0x10]"),
    ("0x6f03ec12", "50", "push", "eax"),
    ("0x6f03ec13", "e8c83b0100", "call", "0x6f0527e0"),
    ("0x6f03ec18", "8bf0", "mov", "esi, eax"),
    ("0x6f03ec1a", "8d9380000000", "lea", "edx, [ebx + 0x80]"),
    ("0x6f03ec20", "8d45ec", "lea", "eax, [ebp - 0x14]"),
    ("0x6f03ec23", "50", "push", "eax"),
    ("0x6f03ec24", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f03ec27", "e8b43b0100", "call", "0x6f0527e0"),
    ("0x6f03ec2c", "8d537c", "lea", "edx, [ebx + 0x7c]"),
    ("0x6f03ec2f", "8b08", "mov", "ecx, dword ptr [eax]"),
    ("0x6f03ec31", "894de4", "mov", "dword ptr [ebp - 0x1c], ecx"),
    ("0x6f03ec34", "8d4df8", "lea", "ecx, [ebp - 8]"),
    ("0x6f03ec37", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f03ec39", "8945e8", "mov", "dword ptr [ebp - 0x18], eax"),
    ("0x6f03ec3c", "8d45e8", "lea", "eax, [ebp - 0x18]"),
    ("0x6f03ec3f", "50", "push", "eax"),
    ("0x6f03ec40", "e88b3d0100", "call", "0x6f0529d0"),
    ("0x6f03ec45", "8bf0", "mov", "esi, eax"),
    ("0x6f03ec47", "8d5378", "lea", "edx, [ebx + 0x78]"),
    ("0x6f03ec4a", "8d45e4", "lea", "eax, [ebp - 0x1c]"),
    ("0x6f03ec4d", "50", "push", "eax"),
    ("0x6f03ec4e", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f03ec51", "e87a3d0100", "call", "0x6f0529d0"),
    ("0x6f03ec56", "5f", "pop", "edi"),
    ("0x6f03ec57", "8b08", "mov", "ecx, dword ptr [eax]"),
    ("0x6f03ec59", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f03ec5c", "8908", "mov", "dword ptr [eax], ecx"),
    ("0x6f03ec5e", "8b0e", "mov", "ecx, dword ptr [esi]"),
    ("0x6f03ec60", "5e", "pop", "esi"),
    ("0x6f03ec61", "894804", "mov", "dword ptr [eax + 4], ecx"),
    ("0x6f03ec64", "5b", "pop", "ebx"),
    ("0x6f03ec65", "8be5", "mov", "esp, ebp"),
    ("0x6f03ec67", "5d", "pop", "ebp"),
    ("0x6f03ec68", "c20800", "ret", "8"),
]

E3_SEQ = [
    ("0x6f0529d0", "55", "push", "ebp"),
    ("0x6f0529d1", "8bec", "mov", "ebp, esp"),
    ("0x6f0529d3", "83ec08", "sub", "esp, 8"),
    ("0x6f0529d6", "53", "push", "ebx"),
    ("0x6f0529d7", "56", "push", "esi"),
    ("0x6f0529d8", "8b32", "mov", "esi, dword ptr [edx]"),
    ("0x6f0529da", "8bde", "mov", "ebx, esi"),
    ("0x6f0529dc", "8975f8", "mov", "dword ptr [ebp - 8], esi"),
    ("0x6f0529df", "57", "push", "edi"),
    ("0x6f0529e0", "8bf9", "mov", "edi, ecx"),
    ("0x6f0529e2", "81e30000807f", "and", "ebx, 0x7f800000"),
    ("0x6f0529e8", "0f84e2000000", "je", "0x6f052ad0"),
    ("0x6f0529ee", "8b5508", "mov", "edx, dword ptr [ebp + 8]"),
    ("0x6f0529f1", "8b12", "mov", "edx, dword ptr [edx]"),
    ("0x6f0529f3", "8bca", "mov", "ecx, edx"),
    ("0x6f0529f5", "81e10000807f", "and", "ecx, 0x7f800000"),
    ("0x6f0529fb", "894dfc", "mov", "dword ptr [ebp - 4], ecx"),
    ("0x6f0529fe", "0f84bf000000", "je", "0x6f052ac3"),
    ("0x6f052a04", "8bc6", "mov", "eax, esi"),
    ("0x6f052a06", "2bcb", "sub", "ecx, ebx"),
    ("0x6f052a08", "81e6ffff7f00", "and", "esi, 0x7fffff"),
    ("0x6f052a0e", "c1f81f", "sar", "eax, 0x1f"),
    ("0x6f052a11", "81ce00008000", "or", "esi, 0x800000"),
    ("0x6f052a17", "03f6", "add", "esi, esi"),
    ("0x6f052a19", "33f0", "xor", "esi, eax"),
    ("0x6f052a1b", "2bf0", "sub", "esi, eax"),
    ("0x6f052a1d", "8bc2", "mov", "eax, edx"),
    ("0x6f052a1f", "81e2ffff7f00", "and", "edx, 0x7fffff"),
    ("0x6f052a25", "c1f81f", "sar", "eax, 0x1f"),
    ("0x6f052a28", "81ca00008000", "or", "edx, 0x800000"),
    ("0x6f052a2e", "03d2", "add", "edx, edx"),
    ("0x6f052a30", "33d0", "xor", "edx, eax"),
    ("0x6f052a32", "2bd0", "sub", "edx, eax"),
    ("0x6f052a34", "85c9", "test", "ecx, ecx"),
    ("0x6f052a36", "7e16", "jle", "0x6f052a4e"),
    ("0x6f052a38", "81f90000800b", "cmp", "ecx, 0xb800000"),
    ("0x6f052a3e", "0f8d8c000000", "jge", "0x6f052ad0"),
    ("0x6f052a44", "8b5dfc", "mov", "ebx, dword ptr [ebp - 4]"),
    ("0x6f052a47", "c1e917", "shr", "ecx, 0x17"),
    ("0x6f052a4a", "d3fe", "sar", "esi, cl"),
    ("0x6f052a4c", "eb12", "jmp", "0x6f052a60"),
    ("0x6f052a4e", "81f9000080f4", "cmp", "ecx, 0xf4800000"),
    ("0x6f052a54", "7e6a", "jle", "0x6f052ac0"),
    ("0x6f052a56", "8bcb", "mov", "ecx, ebx"),
    ("0x6f052a58", "2b4dfc", "sub", "ecx, dword ptr [ebp - 4]"),
    ("0x6f052a5b", "c1e917", "shr", "ecx, 0x17"),
    ("0x6f052a5e", "d3fa", "sar", "edx, cl"),
    ("0x6f052a60", "8d0432", "lea", "eax, [edx + esi]"),
    ("0x6f052a63", "85c0", "test", "eax, eax"),
    ("0x6f052a65", "750d", "jne", "0x6f052a74"),
    ("0x6f052a67", "8907", "mov", "dword ptr [edi], eax"),
    ("0x6f052a69", "8bc7", "mov", "eax, edi"),
    ("0x6f052a6b", "5f", "pop", "edi"),
    ("0x6f052a6c", "5e", "pop", "esi"),
    ("0x6f052a6d", "5b", "pop", "ebx"),
    ("0x6f052a6e", "8be5", "mov", "esp, ebp"),
    ("0x6f052a70", "5d", "pop", "ebp"),
    ("0x6f052a71", "c20400", "ret", "4"),
    ("0x6f052a74", "8bc8", "mov", "ecx, eax"),
    ("0x6f052a76", "99", "cdq", ""),
    ("0x6f052a77", "8bf0", "mov", "esi, eax"),
    ("0x6f052a79", "81e100000080", "and", "ecx, 0x80000000"),
    ("0x6f052a7f", "33f2", "xor", "esi, edx"),
    ("0x6f052a81", "894d08", "mov", "dword ptr [ebp + 8], ecx"),
    ("0x6f052a84", "2bf2", "sub", "esi, edx"),
    ("0x6f052a86", "8bce", "mov", "ecx, esi"),
    ("0x6f052a88", "e8c3000000", "call", "0x6f052b50"),
    ("0x6f052a8d", "ba08000000", "mov", "edx, 8"),
    ("0x6f052a92", "2bd0", "sub", "edx, eax"),
    ("0x6f052a94", "8bca", "mov", "ecx, edx"),
    ("0x6f052a96", "7804", "js", "0x6f052a9c"),
    ("0x6f052a98", "d3fe", "sar", "esi, cl"),
    ("0x6f052a9a", "eb04", "jmp", "0x6f052aa0"),
    ("0x6f052a9c", "f7d9", "neg", "ecx"),
    ("0x6f052a9e", "d3e6", "shl", "esi, cl"),
    ("0x6f052aa0", "8d42ff", "lea", "eax, [edx - 1]"),
    ("0x6f052aa3", "81e6ffff7f00", "and", "esi, 0x7fffff"),
    ("0x6f052aa9", "c1e017", "shl", "eax, 0x17"),
    ("0x6f052aac", "03c3", "add", "eax, ebx"),
    ("0x6f052aae", "0bc6", "or", "eax, esi"),
    ("0x6f052ab0", "0b4508", "or", "eax, dword ptr [ebp + 8]"),
    ("0x6f052ab3", "8907", "mov", "dword ptr [edi], eax"),
    ("0x6f052ab5", "8bc7", "mov", "eax, edi"),
    ("0x6f052ab7", "5f", "pop", "edi"),
    ("0x6f052ab8", "5e", "pop", "esi"),
    ("0x6f052ab9", "5b", "pop", "ebx"),
    ("0x6f052aba", "8be5", "mov", "esp, ebp"),
    ("0x6f052abc", "5d", "pop", "ebp"),
    ("0x6f052abd", "c20400", "ret", "4"),
    ("0x6f052ac0", "8b75f8", "mov", "esi, dword ptr [ebp - 8]"),
    ("0x6f052ac3", "8937", "mov", "dword ptr [edi], esi"),
    ("0x6f052ac5", "8bc7", "mov", "eax, edi"),
    ("0x6f052ac7", "5f", "pop", "edi"),
    ("0x6f052ac8", "5e", "pop", "esi"),
    ("0x6f052ac9", "5b", "pop", "ebx"),
    ("0x6f052aca", "8be5", "mov", "esp, ebp"),
    ("0x6f052acc", "5d", "pop", "ebp"),
    ("0x6f052acd", "c20400", "ret", "4"),
    ("0x6f052ad0", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f052ad3", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f052ad5", "8907", "mov", "dword ptr [edi], eax"),
    ("0x6f052ad7", "8bc7", "mov", "eax, edi"),
    ("0x6f052ad9", "5f", "pop", "edi"),
    ("0x6f052ada", "5e", "pop", "esi"),
    ("0x6f052adb", "5b", "pop", "ebx"),
    ("0x6f052adc", "8be5", "mov", "esp, ebp"),
    ("0x6f052ade", "5d", "pop", "ebp"),
    ("0x6f052adf", "c20400", "ret", "4"),
]


# ============ 体元数据（机器读数） ============
BODIES = {
    "E1":  dict(start=0x6F10D790, end=0x6F10D7B0, cnt=12, sha="24f97251d16bcead1a84d9b4d0866ad4f385cc0a6e0ca7d5179c649725d2029d", tail_cc=0, next="8b410c", rets=1),  # 0x6f10d790 32B {0x6f10d7ad ret 4} kind=ret_cc12
    "E2":  dict(start=0x6F03EBF0, end=0x6F03EC6B, cnt=48, sha="84bf8cd63b0d5a301ec92c1253ed5617fa81c0fb448b2c7ebebfce0bae2e33d6", tail_cc=5, next="8d4178", rets=1),  # 0x6f03ebf0 123B {0x6f03ec68 ret 8} kind=ret_cc5
    "E3":  dict(start=0x6F0529D0, end=0x6F052AE2, cnt=108, sha="f970aaef169f28d3d737ba0eb8b94ed25db2e6732a4aff55f6812cbb7f629158", tail_cc=14, next="558bec", rets=4),  # 0x6f0529d0 274B {0x6f052a71 ret 4/0x6f052abd ret 4/0x6f052acd ret 4/0x6f052adf ret 4} kind=ret_cc14
}

# census 机器读数全表（构建器机械转录 census_t11c.json）
CENSUS = {"E1":[["0x6f03ae0a","0x6f03afca","0x6f03b0fd","0x6f03b17d","0x6f03b5be","0x6f03b5d5","0x6f03b67e","0x6f03b695","0x6f03c96e","0x6f03d7aa","0x6f03dcd5","0x6f03dcec","0x6f03de96","0x6f03e064","0x6f03e18b","0x6f03e32a","0x6f03e452","0x6f03e469","0x6f03ea8a","0x6f03ebcb","0x6f03ef2a","0x6f03f0a4","0x6f03f64f","0x6f10b26b","0x6f10bdbf","0x6f10bfe3","0x6f10c29e","0x6f10cb32","0x6f10e011","0x6f10ea0b","0x6f10ea9e","0x6f11569c","0x6f115e07","0x6f116675","0x6f116bdd","0x6f117034","0x6f11708f","0x6f117948","0x6f117ac2","0x6f117dc9","0x6f117f86","0x6f118098","0x6f1183af","0x6f118683","0x6f1186e3","0x6f118b60","0x6f118e8d","0x6f11936a","0x6f119502","0x6f11960e","0x6f1198bf","0x6f11a609","0x6f11b18d","0x6f11c73b","0x6f11c865","0x6f11cac0","0x6f11cb1f","0x6f11d0c7","0x6f11fbec","0x6f11fd4a","0x6f11fdf3","0x6f12009c","0x6f1200fe","0x6f1202a0","0x6f1205a4","0x6f36af81","0x6f36b02c","0x6f36b0b1","0x6f36b50d","0x6f36b746","0x6f36b7d0","0x6f36b8c7","0x6f36b941","0x6f36b967","0x6f773fd4"],[]],"E2":[["0x6f03b5ca","0x6f03b5e1","0x6f03b68a","0x6f03b6a1","0x6f03c97b","0x6f03d7b6","0x6f03dce1","0x6f03dcf8","0x6f03dea2","0x6f03e070","0x6f03e197","0x6f03e336","0x6f03e45e","0x6f03e475","0x6f03ea96","0x6f03ebd6","0x6f03ef36","0x6f03f0b0","0x6f03f65b","0x6f10b277","0x6f10bdcb","0x6f10bfef","0x6f10c2aa","0x6f1156a8","0x6f115e13","0x6f117041","0x6f11709c","0x6f117dd5","0x6f117f92","0x6f1180a4","0x6f11868f","0x6f1186ef","0x6f118b6c","0x6f11950e","0x6f11961a","0x6f1198cb","0x6f11a615","0x6f11b199","0x6f11c747","0x6f11c871","0x6f11cacc","0x6f11cb2b","0x6f11d0d3","0x6f11fbf8","0x6f11fd57","0x6f11fdff","0x6f1200b2","0x6f120113","0x6f1202ac","0x6f1205b0","0x6f36af8d","0x6f36b038","0x6f36b0bd","0x6f36b519","0x6f36b752","0x6f36b7dc","0x6f36b8d3","0x6f36b94d","0x6f36b973","0x6f773fe0"],[]],"E3":[["0x6f02aef7","0x6f02af01","0x6f02b036","0x6f02b040","0x6f02b263","0x6f02b26d","0x6f031121","0x6f03114e","0x6f036464","0x6f0364d4","0x6f036544","0x6f0365b4","0x6f036e8c","0x6f036f2c","0x6f036fcc","0x6f03706c","0x6f03795c","0x6f0379cc","0x6f03ae22","0x6f03afe2","0x6f03b115","0x6f03b195","0x6f03b1ec","0x6f03b80b","0x6f03b818","0x6f03b871","0x6f03b884","0x6f03b8ae","0x6f03bb70","0x6f03bdad","0x6f03bde2","0x6f03bec5","0x6f03bed6","0x6f03bf8f","0x6f03bfa3","0x6f03c003","0x6f03c038","0x6f03c0a6","0x6f03c0c6","0x6f03c6b6","0x6f03c6f7","0x6f03ca6f","0x6f03cd33","0x6f03cd77","0x6f03cdb9","0x6f03cdfd","0x6f03ce51","0x6f03ce9b","0x6f03d057","0x6f03d0da","0x6f03d0ee","0x6f03d1e8","0x6f03d22c","0x6f03d26e","0x6f03d2b2","0x6f03d319","0x6f03d363","0x6f03d530","0x6f03d53a","0x6f03d7e3","0x6f03d810","0x6f03d95e","0x6f03d987","0x6f03db13","0x6f03db33","0x6f03db91","0x6f03dbbe","0x6f03dbeb","0x6f03dc18","0x6f03dd72","0x6f03df04","0x6f03e2a4","0x6f03e3f5","0x6f03e412","0x6f03e619","0x6f03e650","0x6f03e696","0x6f03e7f8","0x6f03e834","0x6f03ec40","0x6f03ec51","0x6f03ef8a","0x6f03ef9e","0x6f03f856","0x6f03fa5b","0x6f03fa6c","0x6f03fc07","0x6f03fd1b","0x6f03fd2c","0x6f03fec7","0x6f03ffcb","0x6f03ffdc","0x6f040177","0x6f04029b","0x6f0402ac","0x6f04053b","0x6f04054c","0x6f0407cb","0x6f0407dc","0x6f04304d","0x6f04318a","0x6f0431d9","0x6f043295","0x6f043436","0x6f043646","0x6f04395e","0x6f043987","0x6f0439a2","0x6f043ca0","0x6f046ddf","0x6f046df0","0x6f052b84","0x6f052b94","0x6f052bcb","0x6f052c10","0x6f052cb8","0x6f052ccc","0x6f052ce0","0x6f052cf4","0x6f052d08","0x6f052da2","0x6f05330d","0x6f053432","0x6f053443","0x6f05347f","0x6f05349f","0x6f0534c9","0x6f053dd5","0x6f053e8f","0x6f05406f","0x6f0f446f","0x6f0f448a","0x6f0f4550","0x6f0f456b","0x6f0f4710","0x6f0f472b","0x6f0f68cd","0x6f0f68fa","0x6f0f6b7f","0x6f0f6b9b","0x6f0f7784","0x6f0f77b7","0x6f0f853a","0x6f0f8576","0x6f0f9189","0x6f0f9725","0x6f0f9a0e","0x6f1072f0","0x6f107310","0x6f1095bc","0x6f10964c","0x6f109e92","0x6f10a3b5","0x6f10a884","0x6f10b260","0x6f10b326","0x6f10b376","0x6f10be1e","0x6f10be71","0x6f10c029","0x6f10c03a","0x6f10c3e9","0x6f10c6c8","0x6f10c779","0x6f10c7dd","0x6f10c827","0x6f10c927","0x6f10cb70","0x6f10cb80","0x6f10cb9c","0x6f10cbaa","0x6f10cc55","0x6f10cc66","0x6f10cda3","0x6f10cdb8","0x6f10ce48","0x6f10ce62","0x6f10ce92","0x6f10d069","0x6f10e029","0x6f10e265","0x6f10e2de","0x6f10e6f7","0x6f10ea23","0x6f10eab6","0x6f10f1b8","0x6f10f227","0x6f10f244","0x6f10f3b0","0x6f10f3cb","0x6f111a97","0x6f111ab2","0x6f11292a","0x6f11293a","0x6f1141df","0x6f1141f9","0x6f1142d0","0x6f1142ea","0x6f1149fc","0x6f114af7","0x6f114b67","0x6f115519","0x6f11552a","0x6f1155e4","0x6f115cec","0x6f115cfa","0x6f115e67","0x6f115e91","0x6f116615","0x6f1166bc","0x6f1166cd","0x6f1166e5","0x6f1166f8","0x6f116c24","0x6f116c35","0x6f116c90","0x6f116e73","0x6f116f59","0x6f117992","0x6f1179a3","0x6f1179fe","0x6f117b27","0x6f117b3e","0x6f117bae","0x6f117bf1","0x6f117dbe","0x6f1181ad","0x6f1182d0","0x6f1182e3","0x6f1183f6","0x6f118407","0x6f1184a4","0x6f1184b1","0x6f118634","0x6f118641","0x6f118bbd","0x6f118ed4","0x6f118ee5","0x6f118f40","0x6f1193b3","0x6f1193c4","0x6f119442","0x6f119520","0x6f11952e","0x6f11974d","0x6f1199f4","0x6f119a5f","0x6f119a95","0x6f11a08a","0x6f11a9c8","0x6f11a9d8","0x6f11af43","0x6f11b0ba","0x6f11bdad","0x6f11c6c1","0x6f11c71a","0x6f11c756","0x6f11c764","0x6f11cb7c","0x6f11cbd9","0x6f11cc4a","0x6f11cc5e","0x6f11cc95","0x6f11cdb2","0x6f11ceba","0x6f11cf0d","0x6f11d008","0x6f11d070","0x6f11d11e","0x6f11d12d","0x6f11df92","0x6f11e012","0x6f11e175","0x6f11e6e6","0x6f11e738","0x6f11e75c","0x6f11e888","0x6f11e8eb","0x6f11eaaf","0x6f11eb01","0x6f11f2b3","0x6f11f302","0x6f11f68c","0x6f11f9bd","0x6f11fb2e","0x6f11fb66","0x6f11fb70","0x6f11fce3","0x6f11ff58","0x6f1200a6","0x6f120108","0x6f12023f","0x6f1ae0f4","0x6f1ae145","0x6f1b3c21","0x6f1b3c34","0x6f1b3c48","0x6f1b3c88","0x6f1b3cf8","0x6f1b3d87","0x6f1b3db0","0x6f1b3ed6","0x6f1b40ae","0x6f1b4376","0x6f1b43b0","0x6f1b43e8","0x6f1b45b0","0x6f1b45bd","0x6f1b45ca","0x6f1b4622","0x6f1b462f","0x6f1b463c","0x6f1b4694","0x6f1b46a1","0x6f1b46ae","0x6f1b4702","0x6f1b470f","0x6f1b471c","0x6f1b47b2","0x6f1b47bf","0x6f1b47cc","0x6f1b4824","0x6f1b4831","0x6f1b483e","0x6f1b4896","0x6f1b48a3","0x6f1b48b0","0x6f1b4908","0x6f1b4915","0x6f1b4922","0x6f1b4989","0x6f1b4996","0x6f1b49a5","0x6f1b49e3","0x6f1b4c57","0x6f1b4c97","0x6f1b4ccf","0x6f1b4f52","0x6f1b4f5f","0x6f1b4f6c","0x6f1b4fcc","0x6f1b4fd9","0x6f1b4fe6","0x6f1b5047","0x6f1b5054","0x6f1b5061","0x6f1b50c2","0x6f1b50cf","0x6f1b50dc","0x6f1b52ce","0x6f1b52db","0x6f1b52e8","0x6f1b5348","0x6f1b5355","0x6f1b5362","0x6f1b53c3","0x6f1b53d0","0x6f1b53dd","0x6f1b543e","0x6f1b544b","0x6f1b5458","0x6f1b54dc","0x6f1b54e9","0x6f1b54f6","0x6f1b5557","0x6f1b5564","0x6f1b5571","0x6f1b55d2","0x6f1b55df","0x6f1b55ec","0x6f1b5653","0x6f1b5660","0x6f1b566d","0x6f1b56f9","0x6f1b5706","0x6f1b5715","0x6f1b5776","0x6f1b5783","0x6f1b5790","0x6f1b57f1","0x6f1b57fe","0x6f1b580b","0x6f1b58c9","0x6f1b58d6","0x6f1b58e3","0x6f1b5978","0x6f1b5985","0x6f1b5992","0x6f1b59f3","0x6f1b5a00","0x6f1b5a0d","0x6f1b5ac5","0x6f1b5ad2","0x6f1b5adf","0x6f1b5d01","0x6f1b5d40","0x6f1b5d4d","0x6f1b5d83","0x6f1b5dc2","0x6f1b5dcf","0x6f1b5e00","0x6f1b5e3f","0x6f1b5e4c","0x6f1b5e75","0x6f1b61a2","0x6f1b61cb","0x6f1b6203","0x6f1b621b","0x6f1b628b","0x6f1b6295","0x6f1b629f","0x6f1b62f1","0x6f1b62fb","0x6f1b6308","0x6f1b637e","0x6f1b6388","0x6f1b6395","0x6f1b63e7","0x6f1b63f1","0x6f1b63fe","0x6f1b6416","0x6f1b642c","0x6f1b649e","0x6f1b64a8","0x6f1b64b2","0x6f1b6666","0x6f1b66be","0x6f1b66c8","0x6f1b66d2","0x6f1b66f1","0x6f1b688e","0x6f1b6943","0x6f1b69dc","0x6f1b6ad4","0x6f1b6aea","0x6f1b6aff","0x6f1b6b14","0x6f1b6b72","0x6f1b6b86","0x6f1b6b9b","0x6f1b6bad","0x6f1b6c0b","0x6f1b6c1f","0x6f1b6c34","0x6f1b6c46","0x6f1b6ca4","0x6f1b6cba","0x6f1b6ccc","0x6f1b6cde","0x6f1d9227","0x6f1d9247","0x6f1db46c","0x6f1db48c","0x6f1db4af","0x6f1db4cd","0x6f1e449e","0x6f1e44b8","0x6f1e44fb","0x6f1e4519","0x6f1e4557","0x6f1e4577","0x6f1e60ac","0x6f1f0f77","0x6f1f0f97","0x6f1f0fe3","0x6f1f0ff6","0x6f1f100a","0x6f1f101e","0x6f1f1755","0x6f1f1767","0x6f1f1778","0x6f1f178b","0x6f1f6a3c","0x6f1f6a5c","0x6f1f6a7f","0x6f1f6a9d","0x6f20af04","0x6f210dff","0x6f210e3f","0x6f210e50","0x6f210e88","0x6f210f1d","0x6f210f31","0x6f210f4e","0x6f210f62","0x6f2115e9","0x6f21162a","0x6f21163e","0x6f2118c7","0x6f211905","0x6f222860","0x6f2228a4","0x6f2228c7","0x6f222950","0x6f222994","0x6f2229b7","0x6f22d211","0x6f22d223","0x6f22ef35","0x6f22ef49","0x6f22f6e8","0x6f264918","0x6f2660fd","0x6f2661b0","0x6f2684b5","0x6f27d463","0x6f27d715","0x6f343b96","0x6f343ba0","0x6f345db6","0x6f346573","0x6f34657d","0x6f346a46","0x6f346a50","0x6f36234b","0x6f36238c","0x6f3b6c24","0x6f3bbcca","0x6f3bbcd7","0x6f3bbd1e","0x6f3bbd2b","0x6f3bbecd","0x6f3bbeda","0x6f3bbf1b","0x6f3bbf28","0x6f3d3dfc","0x6f3d3e2d","0x6f3d3e5c","0x6f3d40e4","0x6f3d8022","0x6f3d83eb","0x6f3d840d","0x6f3d842f","0x6f3d8451","0x6f3d8a8f","0x6f3d8a99","0x6f3d8dff","0x6f3d8e09","0x6f3d8f8f","0x6f3d8f99","0x6f3d90b6","0x6f3d90c0","0x6f3da15b","0x6f3da34e","0x6f3dc2c8","0x6f3dc342","0x6f3dc3ee","0x6f3dc468","0x6f3de13c","0x6f3de16c","0x6f3de205","0x6f3de295","0x6f3de3b5","0x6f3e2f7c","0x6f3e4801","0x6f3ea5a2","0x6f3ead73","0x6f3ecb1f","0x6f3ed4b1","0x6f3ed4c1","0x6f3ed784","0x6f3ed798","0x6f3ed874","0x6f3ed888","0x6f3edc0d","0x6f3ee310","0x6f3eeea4","0x6f3ef2a2","0x6f3ef953","0x6f3efc43","0x6f3efdf3","0x6f3f0fe6","0x6f3f6b7d","0x6f3f793d","0x6f3f7b63","0x6f3fa831","0x6f3fa883","0x6f3fb0b6","0x6f3fb130","0x6f3fb286","0x6f3fb300","0x6f3fe3e9","0x6f3fec10","0x6f3fec2e","0x6f3fee06","0x6f400811","0x6f404796","0x6f404810","0x6f404966","0x6f4049e0","0x6f404e1f","0x6f405f68","0x6f405f72","0x6f406499","0x6f409a07","0x6f40c75e","0x6f40c772","0x6f414845","0x6f418086","0x6f4180d6","0x6f4180ff","0x6f41811a","0x6f41944d","0x6f41a557","0x6f41a5a2","0x6f41a5d2","0x6f41a5e7","0x6f41bf52","0x6f41bf80","0x6f41e1bc","0x6f41e1d7","0x6f46f896","0x6f46f8b1","0x6f46f8e1","0x6f46f8fb","0x6f46f93d","0x6f46f95b","0x6f46f98e","0x6f46f9ac","0x6f46f9ca","0x6f46f9e8","0x6f46fa03","0x6f46fa1e","0x6f46fa39","0x6f46fa54","0x6f46fa6f","0x6f46fa8a","0x6f46faa5","0x6f46fae1","0x6f46fafc","0x6f46fb17","0x6f46fb32","0x6f46fb4d","0x6f46fb68","0x6f46fb83","0x6f46fb9e","0x6f46fbb9","0x6f470193","0x6f4701ae","0x6f4701d6","0x6f4701ee","0x6f47021e","0x6f470236","0x6f470251","0x6f470269","0x6f470281","0x6f470299","0x6f4702b4","0x6f4702cf","0x6f4702e7","0x6f4721a1","0x6f4721d8","0x6f472234","0x6f472341","0x6f472375","0x6f472416","0x6f47242a","0x6f472569","0x6f4725c1","0x6f472618","0x6f472677","0x6f4727b1","0x6f4727de","0x6f472c1e","0x6f472c37","0x6f472dca","0x6f472e2b","0x6f472e7b","0x6f473001","0x6f473013","0x6f473026","0x6f473039","0x6f4731ef","0x6f473250","0x6f4732ab","0x6f4733c2","0x6f4733d4","0x6f47342a","0x6f47343e","0x6f473464","0x6f4734a1","0x6f473516","0x6f473527","0x6f47354d","0x6f473588","0x6f473747","0x6f47375e","0x6f473778","0x6f473792","0x6f4738c3","0x6f4738da","0x6f4738f4","0x6f47390e","0x6f473996","0x6f4739ab","0x6f473b75","0x6f473b87","0x6f476795","0x6f477055","0x6f4770c4","0x6f477784","0x6f4778bf","0x6f477b9b","0x6f477eac","0x6f477ecb","0x6f478310","0x6f478791","0x6f4787f8","0x6f478849","0x6f478ae2","0x6f478b82","0x6f478be2","0x6f47b006","0x6f47f587","0x6f47f5a1","0x6f47f5ba","0x6f47f5c4","0x6f47fc57","0x6f47fc61","0x6f48085a","0x6f49b1df","0x6f49c2c8","0x6f49c457","0x6f49cd2a","0x6f49cd3e","0x6f49dd1f","0x6f49e00b","0x6f49eee8","0x6f49ef16","0x6f49ef73","0x6f49effd","0x6f49f41e","0x6f49f445","0x6f49f606","0x6f49f641","0x6f4a0e7d","0x6f4a86f2","0x6f4aae33","0x6f4abb5e","0x6f4abc78","0x6f4abd09","0x6f4ac08e","0x6f4ac175","0x6f4ac79a","0x6f4ac88c","0x6f4ac9e8","0x6f4acd28","0x6f4acde8","0x6f4acee5","0x6f4ad48e","0x6f4ad8ea","0x6f4ad90d","0x6f4ad9da","0x6f4adafb","0x6f4add3b","0x6f4ae0b9","0x6f4ae326","0x6f4ae61f","0x6f4ae637","0x6f4af6f4","0x6f4af75d","0x6f4af771","0x6f4af86d","0x6f4afac1","0x6f4afb54","0x6f4afb62","0x6f4afb75","0x6f4afb81","0x6f4afbf6","0x6f4aff50","0x6f4aff61","0x6f4b0114","0x6f4b0351","0x6f4b816d","0x6f4b858d","0x6f4b8603","0x6f4ba9cd","0x6f4bb216","0x6f4bb22f","0x6f4bb2fb","0x6f4bcbdb","0x6f4be314","0x6f4bf63c","0x6f4bf857","0x6f4bf9d7","0x6f4bfb0f","0x6f4bfc9f","0x6f4c5849","0x6f4c90e6","0x6f4cbe4c","0x6f4cbfa3","0x6f4d13f7","0x6f4d183c","0x6f4d190e","0x6f4d1937","0x6f4d29cd","0x6f4d2a85","0x6f4d2ac1","0x6f4df57c","0x6f4df586","0x6f4df5c8","0x6f4df5d2","0x6f4df612","0x6f4df61c","0x6f4e3719","0x6f4e3950","0x6f4e454d","0x6f4e5842","0x6f4e58ec","0x6f4eae96","0x6f4ed906","0x6f4edb5b","0x6f4edd6b","0x6f4edfaf","0x6f4ee1ee","0x6f4ee2ae","0x6f4ee63b","0x6f4eea28","0x6f4eec18","0x6f4eedc4","0x6f4ef14e","0x6f4ef2f6","0x6f4ef574","0x6f4ef771","0x6f4ef966","0x6f4efac2","0x6f4efc6a","0x6f4efd0b","0x6f4efd1f","0x6f4efd33","0x6f4efd5f","0x6f4efd6e","0x6f4f0b13","0x6f4f0eef","0x6f4f136c","0x6f4f139b","0x6f4f1442","0x6f4f1459","0x6f4f1470","0x6f4f1487","0x6f4f149e","0x6f4f14b5","0x6f4f1786","0x6f4f737d","0x6f4f7469","0x6f4fa9ca","0x6f4fca43","0x6f4fcc0c","0x6f500263","0x6f5045f0","0x6f5045fa","0x6f5047a0","0x6f5047aa","0x6f507836","0x6f50864c","0x6f508776","0x6f508a93","0x6f508ed4","0x6f508f4a","0x6f508ff4","0x6f50906a","0x6f50ab18","0x6f50aba6","0x6f50b13a","0x6f50c5ac","0x6f50cd26","0x6f50cf80","0x6f50d0ad","0x6f50d22a","0x6f511e0b","0x6f511e2a","0x6f511e56","0x6f524284","0x6f525b34","0x6f525b77","0x6f52b78d","0x6f5301a4","0x6f5301e0","0x6f530334","0x6f530916","0x6f530d71","0x6f530f67","0x6f531058","0x6f5311b6","0x6f531379","0x6f53153a","0x6f531565","0x6f531639","0x6f531645","0x6f5323ca","0x6f5326d8","0x6f53b2bd","0x6f53cdcb","0x6f53cdd5","0x6f53cded","0x6f53ce03","0x6f53d208","0x6f53d231","0x6f53d618","0x6f53d641","0x6f5400f5","0x6f5404a4","0x6f546f86","0x6f547372","0x6f549785","0x6f5497b3","0x6f54c7ad","0x6f54c7b9","0x6f561182","0x6f56194f","0x6f5619ab","0x6f561b8e","0x6f561d5b","0x6f56204b","0x6f562cd7","0x6f5680d4","0x6f56d5ed","0x6f56d620","0x6f56d631","0x6f56d69e","0x6f56dd13","0x6f56e2b6","0x6f56e543","0x6f56e715","0x6f56e7b7","0x6f56e90e","0x6f56eb50","0x6f56ee4e","0x6f56f11a","0x6f56f3f1","0x6f56f4ae","0x6f56f74a","0x6f571236","0x6f5712f3","0x6f57132e","0x6f571385","0x6f5713c0","0x6f571514","0x6f57154c","0x6f5715a3","0x6f5715de","0x6f5723f8","0x6f57255d","0x6f57398b","0x6f5739ab","0x6f57c4af","0x6f57d7a8","0x6f57d7bb","0x6f57d84f","0x6f57d8a3","0x6f57d8de","0x6f57d98e","0x6f580dda","0x6f581808","0x6f581914","0x6f581931","0x6f581940","0x6f58195d","0x6f581ae7","0x6f587a4b","0x6f587ff7","0x6f588011","0x6f588d3d","0x6f588d7b","0x6f590976","0x6f590e8e","0x6f590f05","0x6f5910b6","0x6f59298e","0x6f592a5d","0x6f592aad","0x6f592e8b","0x6f592ed0","0x6f5a481e","0x6f5a482f","0x6f5a483d","0x6f5a84c3","0x6f5a85c0","0x6f5a8d01","0x6f5aa717","0x6f5ab7f8","0x6f5b29f3","0x6f5b2ba6","0x6f5b2bba","0x6f5b32a2","0x6f5b32fa","0x6f5b339b","0x6f5b3461","0x6f5b34f6","0x6f5b3503","0x6f5b3538","0x6f5b35f1","0x6f5b35fe","0x6f5b362e","0x6f5b363b","0x6f5b3894","0x6f5b3a73","0x6f5b3a91","0x6f5b6f78","0x6f5b739d","0x6f5b7981","0x6f5b79aa","0x6f5b79d3","0x6f5b7cda","0x6f5b7e7c","0x6f5b88c4","0x6f5b8b28","0x6f5b8e17","0x6f5b8e2b","0x6f5b8e3e","0x6f5b8edc","0x6f5b91ee","0x6f5b9348","0x6f5b93ec","0x6f5b9628","0x6f5b97be","0x6f5b99f7","0x6f5b9b33","0x6f5b9d00","0x6f5b9db0","0x6f5b9efb","0x6f5ba2cc","0x6f5ba47e","0x6f5ba5fd","0x6f5ba6c1","0x6f5baa36","0x6f5baafe","0x6f5baede","0x6f5bb04d","0x6f5bb884","0x6f5bc949","0x6f5bca5c","0x6f5bcf7a","0x6f5bd3d6","0x6f5bd4e9","0x6f5bd537","0x6f5bd56f","0x6f5bd5e8","0x6f5bd602","0x6f5bd658","0x6f5c866d","0x6f5c8772","0x6f5c8866","0x6f5c8e05","0x6f5c8e21","0x6f5ca10f","0x6f5ca11f","0x6f5cb5fa","0x6f5cd936","0x6f5d1c3b","0x6f5d7615","0x6f5d769b","0x6f5daa3e","0x6f5daa74","0x6f5dab0e","0x6f5daba5","0x6f5dabaf","0x6f5dabc2","0x6f5dabcc","0x6f5dad0e","0x6f5dad44","0x6f5dadde","0x6f5dae75","0x6f5dae7f","0x6f5dae92","0x6f5dae9c","0x6f5db20c","0x6f5db29f","0x6f5dc28d","0x6f5dc29d","0x6f5dc2ed","0x6f5de039","0x6f5de126","0x6f5ded27","0x6f5ded31","0x6f5dee62","0x6f5deed3","0x6f5deee3","0x6f5df220","0x6f5df4e1","0x6f5df4ee","0x6f5e0bbf","0x6f5e3250","0x6f5e389c","0x6f5e38af","0x6f5e5434","0x6f5e620a","0x6f5e792d","0x6f5e8bb0","0x6f5e8fc3","0x6f5e9373","0x6f5e95d0","0x6f5e9950","0x6f5e9a1e","0x6f5ea9cf","0x6f5eabf8","0x6f5eac02","0x6f5ebd37","0x6f5ebd41","0x6f5ec50b","0x6f5eddd2","0x6f5edde2","0x6f5ede25","0x6f5ee526","0x6f5ee5b4","0x6f5ef12d","0x6f5ef207","0x6f5ef9ac","0x6f5f0dfc","0x6f5f18cc","0x6f5f18ea","0x6f5f1905","0x6f5f1959","0x6f5f1d62","0x6f5f1d72","0x6f5f1db5","0x6f5f252e","0x6f5f2543","0x6f5f275f","0x6f5f3613","0x6f600e17","0x6f6067a5","0x6f606e3f","0x6f6077cb","0x6f610977","0x6f6113ec","0x6f611508","0x6f6115ab","0x6f61165f","0x6f61167f","0x6f6116d8","0x6f6118a6","0x6f61196b","0x6f611abe","0x6f611ba6","0x6f611c86","0x6f611ea8","0x6f611fc9","0x6f612079","0x6f612669","0x6f6128ed","0x6f612a6b","0x6f612b9e","0x6f612dd6","0x6f612f27","0x6f612fdd","0x6f6131c2","0x6f61332a","0x6f613356","0x6f6134a2","0x6f613563","0x6f614bf2","0x6f614e42","0x6f61b53d","0x6f61e6de","0x6f61e6f7","0x6f61e95b","0x6f61ea91","0x6f61eac5","0x6f61eae5","0x6f61eb05","0x6f61f493","0x6f61f4e3","0x6f61ffe8","0x6f624857","0x6f6249b4","0x6f626197","0x6f6261b9","0x6f628550","0x6f62858a","0x6f62860e","0x6f628637","0x6f62e0bb","0x6f62e2b4","0x6f62e2cc","0x6f62e2e2","0x6f62f604","0x6f62f67a","0x6f62f724","0x6f62f79a","0x6f633055","0x6f633081","0x6f6330e7","0x6f633129","0x6f633185","0x6f6331c4","0x6f63326c","0x6f634467","0x6f63447b","0x6f636a7f","0x6f636abe","0x6f636bc7","0x6f636bee","0x6f636bf8","0x6f636c2a","0x6f636c51","0x6f636c5b","0x6f639955","0x6f64c0c3","0x6f64fc37","0x6f650de9","0x6f650dff","0x6f650f3a","0x6f651218","0x6f651eea","0x6f651f04","0x6f65226b","0x6f652288","0x6f6522b2","0x6f6522bf","0x6f6522fd","0x6f652327","0x6f652334","0x6f652c5c","0x6f652e60","0x6f652ecc","0x6f652f3e","0x6f652f7c","0x6f652ff2","0x6f65305a","0x6f6530a4","0x6f6530e7","0x6f6534e7","0x6f660b2e","0x6f660b72","0x6f662eda","0x6f669c60","0x6f669c74","0x6f669c89","0x6f669de1","0x6f66a522","0x6f66a52c","0x6f66a68c","0x6f66a696","0x6f66ab66","0x6f66b791","0x6f66ee38","0x6f66ee49","0x6f66ee59","0x6f6742d7","0x6f6742e1","0x6f674513","0x6f675fc9","0x6f6774db","0x6f67c89b","0x6f67ca55","0x6f67ca83","0x6f67daf5","0x6f67db23","0x6f67f99b","0x6f680ef4","0x6f689b89","0x6f68c8ae","0x6f699295","0x6f6a2fe5","0x6f6b191d","0x6f6b203b","0x6f6b216e","0x6f6b2677","0x6f6b27c5","0x6f6b28fe","0x6f6b2d99","0x6f6b2ebd","0x6f6b4f69","0x6f6b4f73","0x6f6b4fcb","0x6f6b4fdc","0x6f6b4fed","0x6f6b50d9","0x6f6b5293","0x6f6b533b","0x6f6b534c","0x6f6b5396","0x6f6b5e32","0x6f6b5ea0","0x6f6b5ec9","0x6f6b5ef0","0x6f6b5f79","0x6f6b5f8d","0x6f6b5fa1","0x6f6b61dc","0x6f6b626c","0x6f6b6280","0x6f6b62ac","0x6f6b62bd","0x6f6b6307","0x6f6b6817","0x6f6b7428","0x6f6b7532","0x6f6b89c9","0x6f6b89d3","0x6f6b9aa6","0x6f6b9ab0","0x6f6bb4d7","0x6f6bbffa","0x6f6bc2da","0x6f7203fb","0x6f726be4","0x6f726c0f","0x6f727b2d","0x6f727b52","0x6f727b5c","0x6f72b4af","0x6f72b4d2","0x6f767204","0x6f767218","0x6f76722c","0x6f767240","0x6f7738c9","0x6f7738f6","0x6f773de9","0x6f773df3","0x6f773ede","0x6f773ee8","0x6f7f25a6","0x6f7fb92a","0x6f8806c4","0x6f88130a","0x6f881314","0x6f88135c","0x6f881369","0x6f8813ab","0x6f8813b5","0x6f881409","0x6f881416","0x6f88145b","0x6f881465","0x6f8814a1","0x6f8814ab","0x6f8814f1","0x6f8814fe","0x6f88154c","0x6f881559","0x6f8815a5","0x6f8815b2","0x6f881c66","0x6f881c70","0x6f8827e7","0x6f88282a","0x6f88284a","0x6f88286d","0x6f8828cb","0x6f8828f0","0x6f88304e","0x6f88305a","0x6f883087","0x6f883093","0x6f883170","0x6f883315","0x6f88331f","0x6f883329","0x6f883371","0x6f88337b","0x6f883385","0x6f8833ac","0x6f8833de","0x6f8833f2","0x6f883406","0x6f883458","0x6f883462","0x6f883494","0x6f88bee4","0x6f88bf05","0x6f88d14b","0x6f88d173","0x6f88def3","0x6f88df3b","0x6f88dfd5","0x6f88dfdf","0x6f8903c9","0x6f8903d3","0x6f891daf","0x6f891df5","0x6f892a55","0x6f892ae1","0x6f892b2f","0x6f894e71","0x6f894e98","0x6f894ee7","0x6f894f1c","0x6f89ccde","0x6f89cd2e","0x6f89ee63","0x6f8a5650","0x6f8a568d","0x6f8a56a8","0x6f8a5b2e","0x6f8a5ba4","0x6f8a5bc0","0x6f8a5be3","0x6f8a6d33","0x6f8a6d53","0x6f8a6ee3","0x6f8a7e2c","0x6f8a9dff","0x6f8a9f1b","0x6f8aa232","0x6f8aa2da","0x6f8aa2f9","0x6f8aa322","0x6f8aa358","0x6f8aa377","0x6f8aa3a0","0x6f8aa3c3","0x6f8ad662","0x6f8ad6b5"],[]]}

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
    ck("%s.dword_zero" % _k, _dws == [], repr([hex(x) for x in _dws[:6]]))

# ============ E1 现位读薄门专属＝e0250 既档逐站对合 ============
ck("S-E1.frame_push", any(t[1] == "ff7174" for t in E1_SEQ), "push [ecx+0x74] 帧计数（e0250 asm 既档）")
ck("S-E1.anchor_lea", any(t[1] == "8d4170" for t in E1_SEQ), "lea eax,[ecx+0x70] 锚点对（e0250 asm 既档）")
ck("S-E1.mgr_singleton", any(t[1] == "8b0db05fbc6f" for t in E1_SEQ), "mov ecx,[0x6fbc5fb0] 单例（e0250 DAT_6fbc5fb0 join）")
ck("S-E1.chain_call", any(t[0] == "0x6f10d7a4" and t[3] == "0x6f108e10" for t in E1_SEQ),
   "call 0x6f108e10＝e0250 调用链第一层 join")
ck("S-E1.ret4_out", any(t[0] == "0x6f10d7ad" and t[3] == "4" for t in E1_SEQ), "ret 4 返 out")
ck("S-E1.extent_fix", BODIES["E1"]["end"] == 0x6F10D7B0 and BODIES["E1"]["cnt"] == 12,
   "真界 32B/12 条＝walk 无缝吞尾段勘正（0x6f10d7b0 起 5B 微体 mov eax,[ecx+0xc]; ret）")
ck("S-E1.tail_micro", raw(0x6F10D7B0, 5) == bytes.fromhex("8b410cc3cc"),
   "尾段微体字节 8b410cc3＋cc 垫（机器钉）")
ck("S-E1.census75", len(CENSUS["E1"][0]) == 75 and CENSUS["E1"][1] == [], "位置读全域 E8 75/E9 0")

# ============ E2 参数化位置读专属＝e0250 对解逐项对合 ============
ck("S-E2.dir_mul", sum(1 for t in E2_SEQ if t[3] == "0x6f0527e0") == 2, "软乘 ×2＝dir·v")
ck("S-E2.base_add", sum(1 for t in E2_SEQ if t[3] == "0x6f0529d0") == 2, "soft_add ×2＝base+dir·v")
ck("S-E2.dir_fields", any(t[1] == "8d9384000000" for t in E2_SEQ) and any(t[1] == "8d9380000000" for t in E2_SEQ),
   "lea edx,[ebx+0x84]/[ebx+0x80] 方向域")
ck("S-E2.base_fields", any(t[1] == "8d537c" for t in E2_SEQ) and any(t[1] == "8d5378" for t in E2_SEQ),
   "lea edx,[ebx+0x7c]/[ebx+0x78] 基点域")
ck("S-E2.out_write", any(t[1] == "8908" for t in E2_SEQ) and any(t[1] == "894804" for t in E2_SEQ),
   "[arg1]=x/[arg1+4]=y 双写")
ck("S-E2.ret8", any(t[0] == "0x6f03ec68" and t[3] == "8" for t in E2_SEQ), "ret 8 尾站")
ck("S-E2.e0250e_join", "0x6f1205b0" in CENSUS["E2"][0], "E8 站 0x6f1205b0＝e0250e 既档 dump 站 join")
ck("S-E2.census60", len(CENSUS["E2"][0]) == 60 and CENSUS["E2"][1] == [], "位置读广域 E8 60/E9 0")

# ============ E3 soft_add 定谳专属 ============
ck("S-E3.exp_gate", any(t[1] == "81e30000807f" for t in E3_SEQ) and any(t[1] == "81e10000807f" for t in E3_SEQ),
   "and 0x7f800000 双指数门")
ck("S-E3.mantissa", any(t[1] == "81e6ffff7f00" for t in E3_SEQ) and any(t[1] == "81ca00008000" for t in E3_SEQ),
   "尾数装配 0x7fffff/0x800000")
ck("S-E3.expdiff_bounds", any(t[1] == "81f90000800b" for t in E3_SEQ) and any(t[1] == "81f9000080f4" for t in E3_SEQ),
   "指数差界门 0xb800000/0xf4800000")
ck("S-E3.normalize_call", any(t[0] == "0x6f052a88" and t[3] == "0x6f052b50" for t in E3_SEQ),
   "call 0x6f052b50 归一化（e0264/C3 既档 join）")
ck("S-E3.spec8", any(t[1] == "ba08000000" for t in E3_SEQ) and any(t[1] == "c1e017" for t in E3_SEQ),
   "mov edx,8 8-exp 规格化＋shl eax,0x17")
ck("S-E3.rets4", len([t for t in E3_SEQ if t[2] == "ret"]) == 4 and all(t[3] == "4" for t in E3_SEQ if t[2] == "ret"),
   "rets 四站全 ret 4＝零/无穷/零和/正常四出口")
ck("S-E3.census1406", len(CENSUS["E3"][0]) == 1406 and CENSUS["E3"][1] == [], "软浮点全域 E8 1406/E9 0")
ck("S-E3.out_ret", any(t[1] == "8bc7" and t[2] == "mov" and t[3] == "eax, edi" for t in E3_SEQ), "mov eax,edi 返 out")

# ============ X 跨档段＝R546 C3 调用形 join＋e0231 读法勘正机器依据 ============
# R546 C3 SEQ 调用形 join：0x6f0529d0 (ecx=[ebp-0xc] out, edx=[ebp+0xc], push=[obj+0x90])＝soft_add 三参形
ck("X.c3_shape_note", len(CENSUS["E3"][0]) == 1406, "E3 全域通道含 R546 C3 双站（SEQ 在档）")
# e0231 四族步进体语境：FUN_6f0529d0 的『时间源读』粗读勘正依据＝体为 soft_add（本窗 SEQ 定谳）
ck("X.e0231_fix_basis", any(t[1] == "8b32" for t in E3_SEQ) and any(t[1] == "8bf9" for t in E3_SEQ),
   "体首 mov esi,[edx]/mov edi,ecx＝(a,out) 参数形＝soft_add 非时间源读")
# E2/E3 谱内 join：E2 内两站 call 0x6f0529d0（站 0x6f03ec40/0x6f03ec51）
ck("X.e2_e3_join", any(t[0] == "0x6f03ec40" and t[3] == "0x6f0529d0" for t in E2_SEQ)
   and any(t[0] == "0x6f03ec51" and t[3] == "0x6f0529d0" for t in E2_SEQ), "E2→E3 双站谱内 join")


# ============ 摘要（机器生成·语义叙述按 SEQ 机器读数判读） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY11-EV 末棒摘要（battle 台账 R548·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R547 沿留④主面＝C3 getter 对三体 own-body 全转录（位置域）")
    L.append("")
    L.append('== S-E1 0x6f10d790 运动/位置管理器现位读薄门（真界 32B/12 条＝walk 无缝吞尾段勘正·0x6f10d7b0 起 5B 微体）＝push [prov+0x74] 帧＋lea [prov+0x70] 锚对＋out 三 push→ecx=[0x6fbc5fb0] 单例→call 0x6f108e10（e0250 事实R asm 逐站对合·ret 4 返 out·census E8 恰 75 位置读全域） ==')
    L.append("  [0x6F10D790,0x6F10D7B0) 32B/12 条·sha256 %s"
                 "·rets {0x6f10d7ad ret 4}·尾 cc×0＋next 8b410c·E8 %d/E9 %d·dword 0"
                 % (BODIES["E1"]["sha"], len(CENSUS["E1"][0]), len(CENSUS["E1"][1])))
    L.append("")
    L.append('== S-E2 0x6f03ebf0 provider 参数化位置读体（123B/48 条·两路 0x6f0527e0 软乘 dir{+0x80/+0x84}·v＋两路 0x6f0529d0 soft_add base{+0x78/+0x7c}＝{x,y}={base+dir·v}·out 双写 ret 8·e0250 对解既档逐项对合·census E8 恰 60＝e0250e 站 0x6f1205b0 既档 join） ==')
    L.append("  [0x6F03EBF0,0x6F03EC6B) 123B/48 条·sha256 %s"
                 "·rets {0x6f03ec68 ret 8}·尾 cc×5＋next 8d4178·E8 %d/E9 %d·dword 0"
                 % (BODIES["E2"]["sha"], len(CENSUS["E2"][0]), len(CENSUS["E2"][1])))
    L.append("")
    L.append('== S-E3 0x6f0529d0 soft_add 软浮点加原语定谳实锤（274B/108 条·thiscall (out=ecx,a=edx,b=栈) ret 4·指数门/尾数装配/指数差移位/相加/0x6f052b50 归一（e0264 既档 join）/8-exp 规格化·rets 四站＝零/无穷/零和/正常四出口·census E8 恰 1406＝软浮点全域·e0253 soft_add 标注机器坐实＝e0231『时间源读』读法勘正） ==')
    L.append("  [0x6F0529D0,0x6F052AE2) 274B/108 条·sha256 %s"
                 "·rets {0x6f052a71 ret 4/0x6f052abd ret 4/0x6f052acd ret 4/0x6f052adf ret 4}·尾 cc×14＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["E3"]["sha"], len(CENSUS["E3"][0]), len(CENSUS["E3"][1])))
    L.append("")
    L.append("== 跨档 join ==")
    L.append("  E1＝e0250 事实R asm 逐站对合（PUSH [p+0x74]/LEA [p+0x70]/单例 6fbc5fb0/6f108e10 链）·真界勘正＝walk 无缝吞尾段（0x6f10d7b0 起 5B 微体）")
    L.append("  E2＝e0250 对解既档逐项对合（{x,y}={base{+0x78/+0x7c}+dir{+0x80/+0x84}·v}）·e0250e 站 0x6f1205b0 join")
    L.append("  E3＝soft_add 定谳实锤（e0253 标注机器坐实＝e0231『时间源读』读法勘正·0x6f052b50 归一 e0264/C3 join·R546 C3 双站调用形 join）")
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
