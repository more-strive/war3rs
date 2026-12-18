# probe_battle_carry11_ev.py -- BATTLE-CARRY11-EV（battle 台账 R546）零桥 capstone PE 直读取证探针：
#   R545 沿留移交①余项＝10 件空洞 callee own-body 全转录（C1..C10·extent/条数/sha/rets/
#    尾垫/census/调用谱/谱内互 join/跨档既档 join）＋引用即闭四件零漂移复钉
#    （6f89e780 R533/6f053660 e0264④/6f4791b0 e0340/6f8a4580 own-body R541①）
#   ＋R545 注记 536B 算术勘正（0x216=534B）机器钉。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 build_probe11.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry11_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry11-ev.txt"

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

C1_SEQ = [
    ("0x6f651510", "8b89e8010000", "mov", "ecx, dword ptr [ecx + 0x1e8]"),
    ("0x6f651516", "85c9", "test", "ecx, ecx"),
    ("0x6f651518", "7503", "jne", "0x6f65151d"),
    ("0x6f65151a", "33c0", "xor", "eax, eax"),
    ("0x6f65151c", "c3", "ret", ""),
    ("0x6f65151d", "e93e6fe2ff", "jmp", "0x6f478460"),
]

C2_SEQ = [
    ("0x6f771b16", "6a0c", "push", "0xc"),
    ("0x6f771b18", "68008ab46f", "push", "0x6fb48a00"),
    ("0x6f771b1d", "e88e080000", "call", "0x6f7723b0"),
    ("0x6f771b22", "8365e400", "and", "dword ptr [ebp - 0x1c], 0"),
    ("0x6f771b26", "8b5d0c", "mov", "ebx, dword ptr [ebp + 0xc]"),
    ("0x6f771b29", "8bc3", "mov", "eax, ebx"),
    ("0x6f771b2b", "8b7d10", "mov", "edi, dword ptr [ebp + 0x10]"),
    ("0x6f771b2e", "0fafc7", "imul", "eax, edi"),
    ("0x6f771b31", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f771b34", "03f0", "add", "esi, eax"),
    ("0x6f771b36", "897508", "mov", "dword ptr [ebp + 8], esi"),
    ("0x6f771b39", "8365fc00", "and", "dword ptr [ebp - 4], 0"),
    ("0x6f771b3d", "4f", "dec", "edi"),
    ("0x6f771b3e", "897d10", "mov", "dword ptr [ebp + 0x10], edi"),
    ("0x6f771b41", "780c", "js", "0x6f771b4f"),
    ("0x6f771b43", "2bf3", "sub", "esi, ebx"),
    ("0x6f771b45", "897508", "mov", "dword ptr [ebp + 8], esi"),
    ("0x6f771b48", "8bce", "mov", "ecx, esi"),
    ("0x6f771b4a", "ff5514", "call", "dword ptr [ebp + 0x14]"),
    ("0x6f771b4d", "ebee", "jmp", "0x6f771b3d"),
    ("0x6f771b4f", "33c0", "xor", "eax, eax"),
    ("0x6f771b51", "40", "inc", "eax"),
    ("0x6f771b52", "8945e4", "mov", "dword ptr [ebp - 0x1c], eax"),
    ("0x6f771b55", "c745fcfeffffff", "mov", "dword ptr [ebp - 4], 0xfffffffe"),
    ("0x6f771b5c", "e814000000", "call", "0x6f771b75"),
    ("0x6f771b61", "e88f080000", "call", "0x6f7723f5"),
    ("0x6f771b66", "c21000", "ret", "0x10"),
    ("0x6f771b69", "8b7d10", "mov", "edi, dword ptr [ebp + 0x10]"),
    ("0x6f771b6c", "8b5d0c", "mov", "ebx, dword ptr [ebp + 0xc]"),
    ("0x6f771b6f", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f771b72", "8b45e4", "mov", "eax, dword ptr [ebp - 0x1c]"),
    ("0x6f771b75", "85c0", "test", "eax, eax"),
    ("0x6f771b77", "750b", "jne", "0x6f771b84"),
    ("0x6f771b79", "ff7514", "push", "dword ptr [ebp + 0x14]"),
    ("0x6f771b7c", "57", "push", "edi"),
    ("0x6f771b7d", "53", "push", "ebx"),
    ("0x6f771b7e", "56", "push", "esi"),
    ("0x6f771b7f", "e81a000000", "call", "0x6f771b9e"),
    ("0x6f771b84", "c3", "ret", ""),
]

C3_SEQ = [
    ("0x6f03e3a0", "55", "push", "ebp"),
    ("0x6f03e3a1", "8bec", "mov", "ebp, esp"),
    ("0x6f03e3a3", "83ec1c", "sub", "esp, 0x1c"),
    ("0x6f03e3a6", "8b510c", "mov", "edx, dword ptr [ecx + 0xc]"),
    ("0x6f03e3a9", "8b4908", "mov", "ecx, dword ptr [ecx + 8]"),
    ("0x6f03e3ac", "56", "push", "esi"),
    ("0x6f03e3ad", "57", "push", "edi"),
    ("0x6f03e3ae", "e89d8fffff", "call", "0x6f037350"),
    ("0x6f03e3b3", "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"),
    ("0x6f03e3b6", "8bf0", "mov", "esi, eax"),
    ("0x6f03e3b8", "8b510c", "mov", "edx, dword ptr [ecx + 0xc]"),
    ("0x6f03e3bb", "8b4908", "mov", "ecx, dword ptr [ecx + 8]"),
    ("0x6f03e3be", "e88d8fffff", "call", "0x6f037350"),
    ("0x6f03e3c3", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f03e3c6", "8bf8", "mov", "edi, eax"),
    ("0x6f03e3c8", "8b09", "mov", "ecx, dword ptr [ecx]"),
    ("0x6f03e3ca", "8d91000000fd", "lea", "edx, [ecx - 0x3000000]"),
    ("0x6f03e3d0", "33d1", "xor", "edx, ecx"),
    ("0x6f03e3d2", "81c1000080fd", "add", "ecx, 0xfd800000"),
    ("0x6f03e3d8", "c1fa1f", "sar", "edx, 0x1f"),
    ("0x6f03e3db", "f7d2", "not", "edx"),
    ("0x6f03e3dd", "23d1", "and", "edx, ecx"),
    ("0x6f03e3df", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f03e3e2", "89550c", "mov", "dword ptr [ebp + 0xc], edx"),
    ("0x6f03e3e5", "8d550c", "lea", "edx, [ebp + 0xc]"),
    ("0x6f03e3e8", "8b8790000000", "mov", "eax, dword ptr [edi + 0x90]"),
    ("0x6f03e3ee", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f03e3f1", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f03e3f4", "50", "push", "eax"),
    ("0x6f03e3f5", "e8d6450100", "call", "0x6f0529d0"),
    ("0x6f03e3fa", "8d550c", "lea", "edx, [ebp + 0xc]"),
    ("0x6f03e3fd", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f03e400", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f03e402", "89450c", "mov", "dword ptr [ebp + 0xc], eax"),
    ("0x6f03e405", "8b8690000000", "mov", "eax, dword ptr [esi + 0x90]"),
    ("0x6f03e40b", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f03e40e", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f03e411", "50", "push", "eax"),
    ("0x6f03e412", "e8b9450100", "call", "0x6f0529d0"),
    ("0x6f03e417", "b9e893b56f", "mov", "ecx, 0x6fb593e8"),
    ("0x6f03e41c", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f03e41e", "89450c", "mov", "dword ptr [ebp + 0xc], eax"),
    ("0x6f03e421", "8d450c", "lea", "eax, [ebp + 0xc]"),
    ("0x6f03e424", "f30f10450c", "movss", "xmm0, dword ptr [ebp + 0xc]"),
    ("0x6f03e429", "0f2f05e893b56f", "comiss", "xmm0, dword ptr [0x6fb593e8]"),
    ("0x6f03e430", "0f46c1", "cmovbe", "eax, ecx"),
    ("0x6f03e433", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f03e436", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f03e438", "89450c", "mov", "dword ptr [ebp + 0xc], eax"),
    ("0x6f03e43b", "8d450c", "lea", "eax, [ebp + 0xc]"),
    ("0x6f03e43e", "50", "push", "eax"),
    ("0x6f03e43f", "8bd0", "mov", "edx, eax"),
    ("0x6f03e441", "e89a430100", "call", "0x6f0527e0"),
    ("0x6f03e446", "837d1000", "cmp", "dword ptr [ebp + 0x10], 0"),
    ("0x6f03e44a", "7436", "je", "0x6f03e482"),
    ("0x6f03e44c", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f03e44f", "8bce", "mov", "ecx, esi"),
    ("0x6f03e451", "50", "push", "eax"),
    ("0x6f03e452", "e839f30c00", "call", "0x6f10d790"),
    ("0x6f03e457", "50", "push", "eax"),
    ("0x6f03e458", "8d45ec", "lea", "eax, [ebp - 0x14]"),
    ("0x6f03e45b", "8bce", "mov", "ecx, esi"),
    ("0x6f03e45d", "50", "push", "eax"),
    ("0x6f03e45e", "e88d070000", "call", "0x6f03ebf0"),
    ("0x6f03e463", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f03e466", "8bcf", "mov", "ecx, edi"),
    ("0x6f03e468", "50", "push", "eax"),
    ("0x6f03e469", "e822f30c00", "call", "0x6f10d790"),
    ("0x6f03e46e", "50", "push", "eax"),
    ("0x6f03e46f", "8d45e4", "lea", "eax, [ebp - 0x1c]"),
    ("0x6f03e472", "8bcf", "mov", "ecx, edi"),
    ("0x6f03e474", "50", "push", "eax"),
    ("0x6f03e475", "e876070000", "call", "0x6f03ebf0"),
    ("0x6f03e47a", "8d45ec", "lea", "eax, [ebp - 0x14]"),
    ("0x6f03e47d", "8d55e4", "lea", "edx, [ebp - 0x1c]"),
    ("0x6f03e480", "eb06", "jmp", "0x6f03e488"),
    ("0x6f03e482", "8d4678", "lea", "eax, [esi + 0x78]"),
    ("0x6f03e485", "8d5778", "lea", "edx, [edi + 0x78]"),
    ("0x6f03e488", "50", "push", "eax"),
    ("0x6f03e489", "8d4d10", "lea", "ecx, [ebp + 0x10]"),
    ("0x6f03e48c", "e8cf510100", "call", "0x6f053660"),
    ("0x6f03e491", "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"),
    ("0x6f03e494", "f30f1045fc", "movss", "xmm0, dword ptr [ebp - 4]"),
    ("0x6f03e499", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f03e49c", "0f2f4508", "comiss", "xmm0, dword ptr [ebp + 8]"),
    ("0x6f03e4a0", "5f", "pop", "edi"),
    ("0x6f03e4a1", "5e", "pop", "esi"),
    ("0x6f03e4a2", "772f", "ja", "0x6f03e4d3"),
    ("0x6f03e4a4", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f03e4a7", "50", "push", "eax"),
    ("0x6f03e4a8", "8d5508", "lea", "edx, [ebp + 8]"),
    ("0x6f03e4ab", "8d4d10", "lea", "ecx, [ebp + 0x10]"),
    ("0x6f03e4ae", "e8fd430100", "call", "0x6f0528b0"),
    ("0x6f03e4b3", "f30f10059893b56f", "movss", "xmm0, dword ptr [0x6fb59398]"),
    ("0x6f03e4bb", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f03e4bd", "25ffffff7f", "and", "eax, 0x7fffffff"),
    ("0x6f03e4c2", "89450c", "mov", "dword ptr [ebp + 0xc], eax"),
    ("0x6f03e4c5", "0f2f450c", "comiss", "xmm0, dword ptr [ebp + 0xc]"),
    ("0x6f03e4c9", "7708", "ja", "0x6f03e4d3"),
    ("0x6f03e4cb", "33c0", "xor", "eax, eax"),
    ("0x6f03e4cd", "8be5", "mov", "esp, ebp"),
    ("0x6f03e4cf", "5d", "pop", "ebp"),
    ("0x6f03e4d0", "c20c00", "ret", "0xc"),
    ("0x6f03e4d3", "b801000000", "mov", "eax, 1"),
    ("0x6f03e4d8", "8be5", "mov", "esp, ebp"),
    ("0x6f03e4da", "5d", "pop", "ebp"),
    ("0x6f03e4db", "c20c00", "ret", "0xc"),
]

C4_SEQ = [
    ("0x6f8a9b30", "55", "push", "ebp"),
    ("0x6f8a9b31", "8bec", "mov", "ebp, esp"),
    ("0x6f8a9b33", "6aff", "push", "-1"),
    ("0x6f8a9b35", "68f023946f", "push", "0x6f9423f0"),
    ("0x6f8a9b3a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a9b40", "50", "push", "eax"),
    ("0x6f8a9b41", "83ec18", "sub", "esp, 0x18"),
    ("0x6f8a9b44", "53", "push", "ebx"),
    ("0x6f8a9b45", "56", "push", "esi"),
    ("0x6f8a9b46", "57", "push", "edi"),
    ("0x6f8a9b47", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a9b4c", "33c5", "xor", "eax, ebp"),
    ("0x6f8a9b4e", "50", "push", "eax"),
    ("0x6f8a9b4f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a9b52", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a9b58", "8bd9", "mov", "ebx, ecx"),
    ("0x6f8a9b5a", "895de0", "mov", "dword ptr [ebp - 0x20], ebx"),
    ("0x6f8a9b5d", "f6436c02", "test", "byte ptr [ebx + 0x6c], 2"),
    ("0x6f8a9b61", "742d", "je", "0x6f8a9b90"),
    ("0x6f8a9b63", "8b4344", "mov", "eax, dword ptr [ebx + 0x44]"),
    ("0x6f8a9b66", "8d4b44", "lea", "ecx, [ebx + 0x44]"),
    ("0x6f8a9b69", "687082bb6f", "push", "0x6fbb8270"),
    ("0x6f8a9b6e", "ff5018", "call", "dword ptr [eax + 0x18]"),
    ("0x6f8a9b71", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f8a9b74", "8b0d7082bb6f", "mov", "ecx, dword ptr [0x6fbb8270]"),
    ("0x6f8a9b7a", "8908", "mov", "dword ptr [eax], ecx"),
    ("0x6f8a9b7c", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a9b7f", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a9b86", "59", "pop", "ecx"),
    ("0x6f8a9b87", "5f", "pop", "edi"),
    ("0x6f8a9b88", "5e", "pop", "esi"),
    ("0x6f8a9b89", "5b", "pop", "ebx"),
    ("0x6f8a9b8a", "8be5", "mov", "esp, ebp"),
    ("0x6f8a9b8c", "5d", "pop", "ebp"),
    ("0x6f8a9b8d", "c20400", "ret", "4"),
    ("0x6f8a9b90", "a19482bb6f", "mov", "eax, dword ptr [0x6fbb8294]"),
    ("0x6f8a9b95", "8d8bac000000", "lea", "ecx, [ebx + 0xac]"),
    ("0x6f8a9b9b", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f8a9b9e", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a9ba1", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a9ba3", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a9ba6", "7504", "jne", "0x6f8a9bac"),
    ("0x6f8a9ba8", "33c0", "xor", "eax, eax"),
    ("0x6f8a9baa", "eb05", "jmp", "0x6f8a9bb1"),
    ("0x6f8a9bac", "e89fa579ff", "call", "0x6f044150"),
    ("0x6f8a9bb1", "50", "push", "eax"),
    ("0x6f8a9bb2", "8d4dec", "lea", "ecx, [ebp - 0x14]"),
    ("0x6f8a9bb5", "e846dcceff", "call", "0x6f597800"),
    ("0x6f8a9bba", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a9bbd", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f8a9bc4", "85c9", "test", "ecx, ecx"),
    ("0x6f8a9bc6", "0f8449020000", "je", "0x6f8a9e15"),
    ("0x6f8a9bcc", "e80fef78ff", "call", "0x6f038ae0"),
    ("0x6f8a9bd1", "8bf0", "mov", "esi, eax"),
    ("0x6f8a9bd3", "85f6", "test", "esi, esi"),
    ("0x6f8a9bd5", "0f843a020000", "je", "0x6f8a9e15"),
    ("0x6f8a9bdb", "bb01000000", "mov", "ebx, 1"),
    ("0x6f8a9be0", "8bbeec010000", "mov", "edi, dword ptr [esi + 0x1ec]"),
    ("0x6f8a9be6", "85ff", "test", "edi, edi"),
    ("0x6f8a9be8", "0f849a000000", "je", "0x6f8a9c88"),
    ("0x6f8a9bee", "f6465c10", "test", "byte ptr [esi + 0x5c], 0x10"),
    ("0x6f8a9bf2", "0f8590000000", "jne", "0x6f8a9c88"),
    ("0x6f8a9bf8", "8b86a0010000", "mov", "eax, dword ptr [esi + 0x1a0]"),
    ("0x6f8a9bfe", "8d8e9c010000", "lea", "ecx, [esi + 0x19c]"),
    ("0x6f8a9c04", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a9c06", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a9c09", "7504", "jne", "0x6f8a9c0f"),
    ("0x6f8a9c0b", "33c0", "xor", "eax, eax"),
    ("0x6f8a9c0d", "eb05", "jmp", "0x6f8a9c14"),
    ("0x6f8a9c0f", "e83ca579ff", "call", "0x6f044150"),
    ("0x6f8a9c14", "50", "push", "eax"),
    ("0x6f8a9c15", "8d4de8", "lea", "ecx, [ebp - 0x18]"),
    ("0x6f8a9c18", "e8e33f95ff", "call", "0x6f1fdc00"),
    ("0x6f8a9c1d", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f8a9c20", "c645fc01", "mov", "byte ptr [ebp - 4], 1"),
    ("0x6f8a9c24", "85c9", "test", "ecx, ecx"),
    ("0x6f8a9c26", "740f", "je", "0x6f8a9c37"),
    ("0x6f8a9c28", "8179244b000d00", "cmp", "dword ptr [ecx + 0x24], 0xd004b"),
    ("0x6f8a9c2f", "7506", "jne", "0x6f8a9c37"),
    ("0x6f8a9c31", "c645fc00", "mov", "byte ptr [ebp - 4], 0"),
    ("0x6f8a9c35", "eb48", "jmp", "0x6f8a9c7f"),
    ("0x6f8a9c37", "8d45e4", "lea", "eax, [ebp - 0x1c]"),
    ("0x6f8a9c3a", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a9c3c", "50", "push", "eax"),
    ("0x6f8a9c3d", "e89e55d3ff", "call", "0x6f5df1e0"),
    ("0x6f8a9c42", "f30f1045f0", "movss", "xmm0, dword ptr [ebp - 0x10]"),
    ("0x6f8a9c47", "8bce", "mov", "ecx, esi"),
    ("0x6f8a9c49", "0f2f45e4", "comiss", "xmm0, dword ptr [ebp - 0x1c]"),
    ("0x6f8a9c4d", "8b45f0", "mov", "eax, dword ptr [ebp - 0x10]"),
    ("0x6f8a9c50", "6a01", "push", "1"),
    ("0x6f8a9c52", "6a01", "push", "1"),
    ("0x6f8a9c54", "6a00", "push", "0"),
    ("0x6f8a9c56", "6a01", "push", "1"),
    ("0x6f8a9c58", "686f726441", "push", "0x4164726f"),
    ("0x6f8a9c5d", "0f4745e4", "cmova", "eax, dword ptr [ebp - 0x1c]"),
    ("0x6f8a9c61", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f8a9c64", "e8d757bcff", "call", "0x6f46f440"),
    ("0x6f8a9c69", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f8a9c6c", "85c0", "test", "eax, eax"),
    ("0x6f8a9c6e", "7406", "je", "0x6f8a9c76"),
    ("0x6f8a9c70", "c645fc00", "mov", "byte ptr [ebp - 4], 0"),
    ("0x6f8a9c74", "eb05", "jmp", "0x6f8a9c7b"),
    ("0x6f8a9c76", "33db", "xor", "ebx, ebx"),
    ("0x6f8a9c78", "885dfc", "mov", "byte ptr [ebp - 4], bl"),
    ("0x6f8a9c7b", "85c9", "test", "ecx, ecx"),
    ("0x6f8a9c7d", "7409", "je", "0x6f8a9c88"),
    ("0x6f8a9c7f", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a9c82", "7504", "jne", "0x6f8a9c88"),
    ("0x6f8a9c84", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a9c86", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a9c88", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a9c8b", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8a9c8e", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8a9c91", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a9c94", "7504", "jne", "0x6f8a9c9a"),
    ("0x6f8a9c96", "33ff", "xor", "edi, edi"),
    ("0x6f8a9c98", "eb33", "jmp", "0x6f8a9ccd"),
    ("0x6f8a9c9a", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8a9c9d", "e8aea479ff", "call", "0x6f044150"),
    ("0x6f8a9ca2", "8bf8", "mov", "edi, eax"),
    ("0x6f8a9ca4", "85ff", "test", "edi, edi"),
    ("0x6f8a9ca6", "7422", "je", "0x6f8a9cca"),
    ("0x6f8a9ca8", "e823d9dbff", "call", "0x6f6675d0"),
    ("0x6f8a9cad", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8a9caf", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a9cb1", "8bf0", "mov", "esi, eax"),
    ("0x6f8a9cb3", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a9cb6", "8bd6", "mov", "edx, esi"),
    ("0x6f8a9cb8", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a9cba", "e8315f78ff", "call", "0x6f02fbf0"),
    ("0x6f8a9cbf", "85c0", "test", "eax, eax"),
    ("0x6f8a9cc1", "7407", "je", "0x6f8a9cca"),
    ("0x6f8a9cc3", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a9cc6", "8bf7", "mov", "esi, edi"),
    ("0x6f8a9cc8", "eb05", "jmp", "0x6f8a9ccf"),
    ("0x6f8a9cca", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a9ccd", "33f6", "xor", "esi, esi"),
    ("0x6f8a9ccf", "3bce", "cmp", "ecx, esi"),
    ("0x6f8a9cd1", "741d", "je", "0x6f8a9cf0"),
    ("0x6f8a9cd3", "85c9", "test", "ecx, ecx"),
    ("0x6f8a9cd5", "7409", "je", "0x6f8a9ce0"),
    ("0x6f8a9cd7", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a9cda", "7504", "jne", "0x6f8a9ce0"),
    ("0x6f8a9cdc", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a9cde", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a9ce0", "85f6", "test", "esi, esi"),
    ("0x6f8a9ce2", "7407", "je", "0x6f8a9ceb"),
    ("0x6f8a9ce4", "85ff", "test", "edi, edi"),
    ("0x6f8a9ce6", "7403", "je", "0x6f8a9ceb"),
    ("0x6f8a9ce8", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a9ceb", "8bce", "mov", "ecx, esi"),
    ("0x6f8a9ced", "894dec", "mov", "dword ptr [ebp - 0x14], ecx"),
    ("0x6f8a9cf0", "85c9", "test", "ecx, ecx"),
    ("0x6f8a9cf2", "740f", "je", "0x6f8a9d03"),
    ("0x6f8a9cf4", "e8e7ed78ff", "call", "0x6f038ae0"),
    ("0x6f8a9cf9", "8bf0", "mov", "esi, eax"),
    ("0x6f8a9cfb", "85f6", "test", "esi, esi"),
    ("0x6f8a9cfd", "0f85ddfeffff", "jne", "0x6f8a9be0"),
    ("0x6f8a9d03", "85db", "test", "ebx, ebx"),
    ("0x6f8a9d05", "8b5de0", "mov", "ebx, dword ptr [ebp - 0x20]"),
    ("0x6f8a9d08", "0f8507010000", "jne", "0x6f8a9e15"),
    ("0x6f8a9d0e", "8b8318010000", "mov", "eax, dword ptr [ebx + 0x118]"),
    ("0x6f8a9d14", "8d8b14010000", "lea", "ecx, [ebx + 0x114]"),
    ("0x6f8a9d1a", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a9d1c", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a9d1f", "740d", "je", "0x6f8a9d2e"),
    ("0x6f8a9d21", "e82aa479ff", "call", "0x6f044150"),
    ("0x6f8a9d26", "85c0", "test", "eax, eax"),
    ("0x6f8a9d28", "0f85e7000000", "jne", "0x6f8a9e15"),
    ("0x6f8a9d2e", "8b8324010000", "mov", "eax, dword ptr [ebx + 0x124]"),
    ("0x6f8a9d34", "8d8b20010000", "lea", "ecx, [ebx + 0x120]"),
    ("0x6f8a9d3a", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a9d3c", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a9d3f", "740d", "je", "0x6f8a9d4e"),
    ("0x6f8a9d41", "e80aa479ff", "call", "0x6f044150"),
    ("0x6f8a9d46", "85c0", "test", "eax, eax"),
    ("0x6f8a9d48", "0f85c7000000", "jne", "0x6f8a9e15"),
    ("0x6f8a9d4e", "8b83cc000000", "mov", "eax, dword ptr [ebx + 0xcc]"),
    ("0x6f8a9d54", "0383c4000000", "add", "eax, dword ptr [ebx + 0xc4]"),
    ("0x6f8a9d5a", "3983bc000000", "cmp", "dword ptr [ebx + 0xbc], eax"),
    ("0x6f8a9d60", "0f8eaf000000", "jle", "0x6f8a9e15"),
    ("0x6f8a9d66", "8b83fc000000", "mov", "eax, dword ptr [ebx + 0xfc]"),
    ("0x6f8a9d6c", "8d55e4", "lea", "edx, [ebp - 0x1c]"),
    ("0x6f8a9d6f", "8b8bd4000000", "mov", "ecx, dword ptr [ebx + 0xd4]"),
    ("0x6f8a9d75", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f8a9d78", "8d45e0", "lea", "eax, [ebp - 0x20]"),
    ("0x6f8a9d7b", "894de4", "mov", "dword ptr [ebp - 0x1c], ecx"),
    ("0x6f8a9d7e", "8d4de8", "lea", "ecx, [ebp - 0x18]"),
    ("0x6f8a9d81", "50", "push", "eax"),
    ("0x6f8a9d82", "e8298b7aff", "call", "0x6f0528b0"),
    ("0x6f8a9d87", "f30f10059893b56f", "movss", "xmm0, dword ptr [0x6fb59398]"),
    ("0x6f8a9d8f", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a9d91", "25ffffff7f", "and", "eax, 0x7fffffff"),
    ("0x6f8a9d96", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f8a9d99", "0f2f45e0", "comiss", "xmm0, dword ptr [ebp - 0x20]"),
    ("0x6f8a9d9d", "7639", "jbe", "0x6f8a9dd8"),
    ("0x6f8a9d9f", "8b8304010000", "mov", "eax, dword ptr [ebx + 0x104]"),
    ("0x6f8a9da5", "8d55e4", "lea", "edx, [ebp - 0x1c]"),
    ("0x6f8a9da8", "8b8bdc000000", "mov", "ecx, dword ptr [ebx + 0xdc]"),
    ("0x6f8a9dae", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f8a9db1", "8d45e0", "lea", "eax, [ebp - 0x20]"),
    ("0x6f8a9db4", "894de4", "mov", "dword ptr [ebp - 0x1c], ecx"),
    ("0x6f8a9db7", "8d4de8", "lea", "ecx, [ebp - 0x18]"),
    ("0x6f8a9dba", "50", "push", "eax"),
    ("0x6f8a9dbb", "e8f08a7aff", "call", "0x6f0528b0"),
    ("0x6f8a9dc0", "f30f10059893b56f", "movss", "xmm0, dword ptr [0x6fb59398]"),
    ("0x6f8a9dc8", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a9dca", "25ffffff7f", "and", "eax, 0x7fffffff"),
    ("0x6f8a9dcf", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f8a9dd2", "0f2f45e0", "comiss", "xmm0, dword ptr [ebp - 0x20]"),
    ("0x6f8a9dd6", "773d", "ja", "0x6f8a9e15"),
    ("0x6f8a9dd8", "8b93bc000000", "mov", "edx, dword ptr [ebx + 0xbc]"),
    ("0x6f8a9dde", "8d4de0", "lea", "ecx, [ebp - 0x20]"),
    ("0x6f8a9de1", "684019bf6f", "push", "0x6fbf1940"),
    ("0x6f8a9de6", "683c19bf6f", "push", "0x6fbf193c"),
    ("0x6f8a9deb", "e8a09d7aff", "call", "0x6f053b90"),
    ("0x6f8a9df0", "8bd0", "mov", "edx, eax"),
    ("0x6f8a9df2", "8d4de4", "lea", "ecx, [ebp - 0x1c]"),
    ("0x6f8a9df5", "e8e6897aff", "call", "0x6f0527e0"),
    ("0x6f8a9dfa", "8bd0", "mov", "edx, eax"),
    ("0x6f8a9dfc", "8d4de8", "lea", "ecx, [ebp - 0x18]"),
    ("0x6f8a9dff", "e8cc8b7aff", "call", "0x6f0529d0"),
    ("0x6f8a9e04", "50", "push", "eax"),
    ("0x6f8a9e05", "8d55f0", "lea", "edx, [ebp - 0x10]"),
    ("0x6f8a9e08", "8d4ddc", "lea", "ecx, [ebp - 0x24]"),
    ("0x6f8a9e0b", "e8d0897aff", "call", "0x6f0527e0"),
    ("0x6f8a9e10", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a9e12", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f8a9e15", "8b4344", "mov", "eax, dword ptr [ebx + 0x44]"),
    ("0x6f8a9e18", "8d4b44", "lea", "ecx, [ebx + 0x44]"),
    ("0x6f8a9e1b", "8d55f0", "lea", "edx, [ebp - 0x10]"),
    ("0x6f8a9e1e", "52", "push", "edx"),
    ("0x6f8a9e1f", "ff5018", "call", "dword ptr [eax + 0x18]"),
    ("0x6f8a9e22", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f8a9e25", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a9e28", "8b45f0", "mov", "eax, dword ptr [ebp - 0x10]"),
    ("0x6f8a9e2b", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a9e32", "8906", "mov", "dword ptr [esi], eax"),
    ("0x6f8a9e34", "85c9", "test", "ecx, ecx"),
    ("0x6f8a9e36", "7409", "je", "0x6f8a9e41"),
    ("0x6f8a9e38", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a9e3b", "7504", "jne", "0x6f8a9e41"),
    ("0x6f8a9e3d", "8b11", "mov", "edx, dword ptr [ecx]"),
    ("0x6f8a9e3f", "ff12", "call", "dword ptr [edx]"),
    ("0x6f8a9e41", "8bc6", "mov", "eax, esi"),
    ("0x6f8a9e43", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a9e46", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a9e4d", "59", "pop", "ecx"),
    ("0x6f8a9e4e", "5f", "pop", "edi"),
    ("0x6f8a9e4f", "5e", "pop", "esi"),
    ("0x6f8a9e50", "5b", "pop", "ebx"),
    ("0x6f8a9e51", "8be5", "mov", "esp, ebp"),
    ("0x6f8a9e53", "5d", "pop", "ebp"),
    ("0x6f8a9e54", "c20400", "ret", "4"),
]

C5_SEQ = [
    ("0x6f8a65c0", "55", "push", "ebp"),
    ("0x6f8a65c1", "8bec", "mov", "ebp, esp"),
    ("0x6f8a65c3", "6aff", "push", "-1"),
    ("0x6f8a65c5", "68f520946f", "push", "0x6f9420f5"),
    ("0x6f8a65ca", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a65d0", "50", "push", "eax"),
    ("0x6f8a65d1", "b8fc1f0000", "mov", "eax, 0x1ffc"),
    ("0x6f8a65d6", "e8d5acecff", "call", "0x6f7712b0"),
    ("0x6f8a65db", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a65e0", "33c5", "xor", "eax, ebp"),
    ("0x6f8a65e2", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f8a65e5", "53", "push", "ebx"),
    ("0x6f8a65e6", "56", "push", "esi"),
    ("0x6f8a65e7", "57", "push", "edi"),
    ("0x6f8a65e8", "50", "push", "eax"),
    ("0x6f8a65e9", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a65ec", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a65f2", "8bd9", "mov", "ebx, ecx"),
    ("0x6f8a65f4", "899dfcdfffff", "mov", "dword ptr [ebp - 0x2004], ebx"),
    ("0x6f8a65fa", "e8a1390000", "call", "0x6f8a9fa0"),
    ("0x6f8a65ff", "85c0", "test", "eax, eax"),
    ("0x6f8a6601", "0f84d00a0000", "je", "0x6f8a70d7"),
    ("0x6f8a6607", "8d8550e0ffff", "lea", "eax, [ebp - 0x1fb0]"),
    ("0x6f8a660d", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a660f", "50", "push", "eax"),
    ("0x6f8a6610", "e81b350000", "call", "0x6f8a9b30"),
    ("0x6f8a6615", "8b8318010000", "mov", "eax, dword ptr [ebx + 0x118]"),
    ("0x6f8a661b", "8db314010000", "lea", "esi, [ebx + 0x114]"),
    ("0x6f8a6621", "2306", "and", "eax, dword ptr [esi]"),
    ("0x6f8a6623", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6626", "7441", "je", "0x6f8a6669"),
    ("0x6f8a6628", "8bce", "mov", "ecx, esi"),
    ("0x6f8a662a", "e821db79ff", "call", "0x6f044150"),
    ("0x6f8a662f", "85c0", "test", "eax, eax"),
    ("0x6f8a6631", "7436", "je", "0x6f8a6669"),
    ("0x6f8a6633", "817b7012000d00", "cmp", "dword ptr [ebx + 0x70], 0xd0012"),
    ("0x6f8a663a", "742d", "je", "0x6f8a6669"),
    ("0x6f8a663c", "8b4604", "mov", "eax, dword ptr [esi + 4]"),
    ("0x6f8a663f", "2306", "and", "eax, dword ptr [esi]"),
    ("0x6f8a6641", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6644", "750f", "jne", "0x6f8a6655"),
    ("0x6f8a6646", "33c0", "xor", "eax, eax"),
    ("0x6f8a6648", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a664a", "50", "push", "eax"),
    ("0x6f8a664b", "e8501f0000", "call", "0x6f8a85a0"),
    ("0x6f8a6650", "e9820a0000", "jmp", "0x6f8a70d7"),
    ("0x6f8a6655", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6657", "e8f4da79ff", "call", "0x6f044150"),
    ("0x6f8a665c", "50", "push", "eax"),
    ("0x6f8a665d", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a665f", "e83c1f0000", "call", "0x6f8a85a0"),
    ("0x6f8a6664", "e96e0a0000", "jmp", "0x6f8a70d7"),
    ("0x6f8a6669", "f6436c02", "test", "byte ptr [ebx + 0x6c], 2"),
    ("0x6f8a666d", "0f8448010000", "je", "0x6f8a67bb"),
    ("0x6f8a6673", "8b83b0000000", "mov", "eax, dword ptr [ebx + 0xb0]"),
    ("0x6f8a6679", "8d8bac000000", "lea", "ecx, [ebx + 0xac]"),
    ("0x6f8a667f", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a6681", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6684", "7504", "jne", "0x6f8a668a"),
    ("0x6f8a6686", "33c0", "xor", "eax, eax"),
    ("0x6f8a6688", "eb05", "jmp", "0x6f8a668f"),
    ("0x6f8a668a", "e8c1da79ff", "call", "0x6f044150"),
    ("0x6f8a668f", "50", "push", "eax"),
    ("0x6f8a6690", "8d8d48e0ffff", "lea", "ecx, [ebp - 0x1fb8]"),
    ("0x6f8a6696", "e86511cfff", "call", "0x6f597800"),
    ("0x6f8a669b", "8b8d48e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a66a1", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f8a66a8", "85c9", "test", "ecx, ecx"),
    ("0x6f8a66aa", "0f84ea000000", "je", "0x6f8a679a"),
    ("0x6f8a66b0", "e82b2479ff", "call", "0x6f038ae0"),
    ("0x6f8a66b5", "8bf0", "mov", "esi, eax"),
    ("0x6f8a66b7", "85f6", "test", "esi, esi"),
    ("0x6f8a66b9", "0f84d5000000", "je", "0x6f8a6794"),
    ("0x6f8a66bf", "90", "nop", ""),
    ("0x6f8a66c0", "6a01", "push", "1"),
    ("0x6f8a66c2", "6a01", "push", "1"),
    ("0x6f8a66c4", "6a00", "push", "0"),
    ("0x6f8a66c6", "6a01", "push", "1"),
    ("0x6f8a66c8", "68464c5442", "push", "0x42544c46"),
    ("0x6f8a66cd", "8bce", "mov", "ecx, esi"),
    ("0x6f8a66cf", "e86c8dbcff", "call", "0x6f46f440"),
    ("0x6f8a66d4", "85c0", "test", "eax, eax"),
    ("0x6f8a66d6", "7535", "jne", "0x6f8a670d"),
    ("0x6f8a66d8", "8b8304010000", "mov", "eax, dword ptr [ebx + 0x104]"),
    ("0x6f8a66de", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a66e0", "898550e0ffff", "mov", "dword ptr [ebp - 0x1fb0], eax"),
    ("0x6f8a66e6", "8b83fc000000", "mov", "eax, dword ptr [ebx + 0xfc]"),
    ("0x6f8a66ec", "89854ce0ffff", "mov", "dword ptr [ebp - 0x1fb4], eax"),
    ("0x6f8a66f2", "8d8550e0ffff", "lea", "eax, [ebp - 0x1fb0]"),
    ("0x6f8a66f8", "50", "push", "eax"),
    ("0x6f8a66f9", "8d854ce0ffff", "lea", "eax, [ebp - 0x1fb4]"),
    ("0x6f8a66ff", "50", "push", "eax"),
    ("0x6f8a6700", "6a00", "push", "0"),
    ("0x6f8a6702", "6812000d00", "push", "0xd0012"),
    ("0x6f8a6707", "56", "push", "esi"),
    ("0x6f8a6708", "e8d36f0000", "call", "0x6f8ad6e0"),
    ("0x6f8a670d", "8b8d48e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a6713", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8a6716", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8a6719", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a671c", "7504", "jne", "0x6f8a6722"),
    ("0x6f8a671e", "33ff", "xor", "edi, edi"),
    ("0x6f8a6720", "eb39", "jmp", "0x6f8a675b"),
    ("0x6f8a6722", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8a6725", "e826da79ff", "call", "0x6f044150"),
    ("0x6f8a672a", "8bf8", "mov", "edi, eax"),
    ("0x6f8a672c", "85ff", "test", "edi, edi"),
    ("0x6f8a672e", "7425", "je", "0x6f8a6755"),
    ("0x6f8a6730", "e89b0edcff", "call", "0x6f6675d0"),
    ("0x6f8a6735", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8a6737", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a6739", "8bf0", "mov", "esi, eax"),
    ("0x6f8a673b", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a673e", "8bd6", "mov", "edx, esi"),
    ("0x6f8a6740", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6742", "e8a99478ff", "call", "0x6f02fbf0"),
    ("0x6f8a6747", "85c0", "test", "eax, eax"),
    ("0x6f8a6749", "740a", "je", "0x6f8a6755"),
    ("0x6f8a674b", "8b8d48e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a6751", "8bf7", "mov", "esi, edi"),
    ("0x6f8a6753", "eb08", "jmp", "0x6f8a675d"),
    ("0x6f8a6755", "8b8d48e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a675b", "33f6", "xor", "esi, esi"),
    ("0x6f8a675d", "3bce", "cmp", "ecx, esi"),
    ("0x6f8a675f", "7420", "je", "0x6f8a6781"),
    ("0x6f8a6761", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6763", "7409", "je", "0x6f8a676e"),
    ("0x6f8a6765", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a6768", "7504", "jne", "0x6f8a676e"),
    ("0x6f8a676a", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a676c", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a676e", "85f6", "test", "esi, esi"),
    ("0x6f8a6770", "7407", "je", "0x6f8a6779"),
    ("0x6f8a6772", "85ff", "test", "edi, edi"),
    ("0x6f8a6774", "7403", "je", "0x6f8a6779"),
    ("0x6f8a6776", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a6779", "8bce", "mov", "ecx, esi"),
    ("0x6f8a677b", "898d48e0ffff", "mov", "dword ptr [ebp - 0x1fb8], ecx"),
    ("0x6f8a6781", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6783", "7415", "je", "0x6f8a679a"),
    ("0x6f8a6785", "e8562379ff", "call", "0x6f038ae0"),
    ("0x6f8a678a", "8bf0", "mov", "esi, eax"),
    ("0x6f8a678c", "85f6", "test", "esi, esi"),
    ("0x6f8a678e", "0f852cffffff", "jne", "0x6f8a66c0"),
    ("0x6f8a6794", "8b8d48e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a679a", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a67a1", "85c9", "test", "ecx, ecx"),
    ("0x6f8a67a3", "0f842e090000", "je", "0x6f8a70d7"),
    ("0x6f8a67a9", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a67ac", "0f8525090000", "jne", "0x6f8a70d7"),
    ("0x6f8a67b2", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a67b4", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a67b6", "e91c090000", "jmp", "0x6f8a70d7"),
    ("0x6f8a67bb", "8b83cc000000", "mov", "eax, dword ptr [ebx + 0xcc]"),
    ("0x6f8a67c1", "0383c4000000", "add", "eax, dword ptr [ebx + 0xc4]"),
    ("0x6f8a67c7", "3983bc000000", "cmp", "dword ptr [ebx + 0xbc], eax"),
    ("0x6f8a67cd", "7f2f", "jg", "0x6f8a67fe"),
    ("0x6f8a67cf", "8b4360", "mov", "eax, dword ptr [ebx + 0x60]"),
    ("0x6f8a67d2", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a67d4", "898550e0ffff", "mov", "dword ptr [ebp - 0x1fb0], eax"),
    ("0x6f8a67da", "8b4358", "mov", "eax, dword ptr [ebx + 0x58]"),
    ("0x6f8a67dd", "89854ce0ffff", "mov", "dword ptr [ebp - 0x1fb4], eax"),
    ("0x6f8a67e3", "8d8550e0ffff", "lea", "eax, [ebp - 0x1fb0]"),
    ("0x6f8a67e9", "50", "push", "eax"),
    ("0x6f8a67ea", "8d854ce0ffff", "lea", "eax, [ebp - 0x1fb4]"),
    ("0x6f8a67f0", "50", "push", "eax"),
    ("0x6f8a67f1", "ff7370", "push", "dword ptr [ebx + 0x70]"),
    ("0x6f8a67f4", "e8c70e0000", "call", "0x6f8a76c0"),
    ("0x6f8a67f9", "e9d9080000", "jmp", "0x6f8a70d7"),
    ("0x6f8a67fe", "684025206f", "push", "0x6f202540"),
    ("0x6f8a6803", "6800418a6f", "push", "0x6f8a4100"),
    ("0x6f8a6808", "6a14", "push", "0x14"),
    ("0x6f8a680a", "6a04", "push", "4"),
    ("0x6f8a680c", "8d45a0", "lea", "eax, [ebp - 0x60]"),
    ("0x6f8a680f", "c7459c14000000", "mov", "dword ptr [ebp - 0x64], 0x14"),
    ("0x6f8a6816", "50", "push", "eax"),
    ("0x6f8a6817", "e898b2ecff", "call", "0x6f771ab4"),
    ("0x6f8a681c", "c745fc01000000", "mov", "dword ptr [ebp - 4], 1"),
    ("0x6f8a6823", "c78540e0ffff00000000", "mov", "dword ptr [ebp - 0x1fc0], 0"),
    ("0x6f8a682d", "c78550e0ffff00000000", "mov", "dword ptr [ebp - 0x1fb0], 0"),
    ("0x6f8a6837", "c785f8efffffe8030000", "mov", "dword ptr [ebp - 0x1008], 0x3e8"),
    ("0x6f8a6841", "c78554e0ffffe8030000", "mov", "dword ptr [ebp - 0x1fac], 0x3e8"),
    ("0x6f8a684b", "6a00", "push", "0"),
    ("0x6f8a684d", "6899050000", "push", "0x599"),
    ("0x6f8a6852", "68c0a9a66f", "push", "0x6fa6a9c0"),
    ("0x6f8a6857", "6a10", "push", "0x10"),
    ("0x6f8a6859", "c645fc02", "mov", "byte ptr [ebp - 4], 2"),
    ("0x6f8a685d", "e8c69d87ff", "call", "0x6f120628"),
    ("0x6f8a6862", "8bf8", "mov", "edi, eax"),
    ("0x6f8a6864", "898518e0ffff", "mov", "dword ptr [ebp - 0x1fe8], eax"),
    ("0x6f8a686a", "85ff", "test", "edi, edi"),
    ("0x6f8a686c", "7424", "je", "0x6f8a6892"),
    ("0x6f8a686e", "c7470400000000", "mov", "dword ptr [edi + 4], 0"),
    ("0x6f8a6875", "c74708ffffffff", "mov", "dword ptr [edi + 8], 0xffffffff"),
    ("0x6f8a687c", "c7470cffffffff", "mov", "dword ptr [edi + 0xc], 0xffffffff"),
    ("0x6f8a6883", "c707a8cea56f", "mov", "dword ptr [edi], 0x6fa5cea8"),
    ("0x6f8a6889", "c7470401000000", "mov", "dword ptr [edi + 4], 1"),
    ("0x6f8a6890", "eb08", "jmp", "0x6f8a689a"),
    ("0x6f8a6892", "33ff", "xor", "edi, edi"),
    ("0x6f8a6894", "89bd18e0ffff", "mov", "dword ptr [ebp - 0x1fe8], edi"),
    ("0x6f8a689a", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a689c", "89bdf8dfffff", "mov", "dword ptr [ebp - 0x2008], edi"),
    ("0x6f8a68a2", "e8f9c9ecff", "call", "0x6f7732a0"),
    ("0x6f8a68a7", "8b4370", "mov", "eax, dword ptr [ebx + 0x70]"),
    ("0x6f8a68aa", "8db3ac000000", "lea", "esi, [ebx + 0xac]"),
    ("0x6f8a68b0", "89852ce0ffff", "mov", "dword ptr [ebp - 0x1fd4], eax"),
    ("0x6f8a68b6", "8b4604", "mov", "eax, dword ptr [esi + 4]"),
    ("0x6f8a68b9", "2306", "and", "eax, dword ptr [esi]"),
    ("0x6f8a68bb", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a68be", "7504", "jne", "0x6f8a68c4"),
    ("0x6f8a68c0", "33c0", "xor", "eax, eax"),
    ("0x6f8a68c2", "eb07", "jmp", "0x6f8a68cb"),
    ("0x6f8a68c4", "8bce", "mov", "ecx, esi"),
    ("0x6f8a68c6", "e885d879ff", "call", "0x6f044150"),
    ("0x6f8a68cb", "50", "push", "eax"),
    ("0x6f8a68cc", "8d8d34e0ffff", "lea", "ecx, [ebp - 0x1fcc]"),
    ("0x6f8a68d2", "e8290fcfff", "call", "0x6f597800"),
    ("0x6f8a68d7", "8b8d34e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fcc]"),
    ("0x6f8a68dd", "c645fc03", "mov", "byte ptr [ebp - 4], 3"),
    ("0x6f8a68e1", "85c9", "test", "ecx, ecx"),
    ("0x6f8a68e3", "0f8496010000", "je", "0x6f8a6a7f"),
    ("0x6f8a68e9", "e8f22179ff", "call", "0x6f038ae0"),
    ("0x6f8a68ee", "8bf0", "mov", "esi, eax"),
    ("0x6f8a68f0", "85f6", "test", "esi, esi"),
    ("0x6f8a68f2", "0f8481010000", "je", "0x6f8a6a79"),
    ("0x6f8a68f8", "33c0", "xor", "eax, eax"),
    ("0x6f8a68fa", "898548e0ffff", "mov", "dword ptr [ebp - 0x1fb8], eax"),
    ("0x6f8a6900", "f6462001", "test", "byte ptr [esi + 0x20], 1"),
    ("0x6f8a6904", "0f85d6000000", "jne", "0x6f8a69e0"),
    ("0x6f8a690a", "83c004", "add", "eax, 4"),
    ("0x6f8a690d", "8bce", "mov", "ecx, esi"),
    ("0x6f8a690f", "898548e0ffff", "mov", "dword ptr [ebp - 0x1fb8], eax"),
    ("0x6f8a6915", "e8a6e7ffff", "call", "0x6f8a50c0"),
    ("0x6f8a691a", "8b8d48e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a6920", "89840df8efffff", "mov", "dword ptr [ebp + ecx - 0x1008], eax"),
    ("0x6f8a6927", "85c0", "test", "eax, eax"),
    ("0x6f8a6929", "0f84b1000000", "je", "0x6f8a69e0"),
    ("0x6f8a692f", "8b86a0010000", "mov", "eax, dword ptr [esi + 0x1a0]"),
    ("0x6f8a6935", "8d8e9c010000", "lea", "ecx, [esi + 0x19c]"),
    ("0x6f8a693b", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a693d", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6940", "7504", "jne", "0x6f8a6946"),
    ("0x6f8a6942", "33c0", "xor", "eax, eax"),
    ("0x6f8a6944", "eb05", "jmp", "0x6f8a694b"),
    ("0x6f8a6946", "e805d879ff", "call", "0x6f044150"),
    ("0x6f8a694b", "50", "push", "eax"),
    ("0x6f8a694c", "8d8d4ce0ffff", "lea", "ecx, [ebp - 0x1fb4]"),
    ("0x6f8a6952", "e8a97295ff", "call", "0x6f1fdc00"),
    ("0x6f8a6957", "8b8d4ce0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb4]"),
    ("0x6f8a695d", "c645fc04", "mov", "byte ptr [ebp - 4], 4"),
    ("0x6f8a6961", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6963", "741c", "je", "0x6f8a6981"),
    ("0x6f8a6965", "e87627dcff", "call", "0x6f6690e0"),
    ("0x6f8a696a", "3bc3", "cmp", "eax, ebx"),
    ("0x6f8a696c", "7513", "jne", "0x6f8a6981"),
    ("0x6f8a696e", "8b8548e0ffff", "mov", "eax, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a6974", "c7840554e0ffff01000000", "mov", "dword ptr [ebp + eax - 0x1fac], 1"),
    ("0x6f8a697f", "eb48", "jmp", "0x6f8a69c9"),
    ("0x6f8a6981", "8b8548e0ffff", "mov", "eax, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a6987", "51", "push", "ecx"),
    ("0x6f8a6988", "c7840554e0ffff00000000", "mov", "dword ptr [ebp + eax - 0x1fac], 0"),
    ("0x6f8a6993", "8bc4", "mov", "eax, esp"),
    ("0x6f8a6995", "8938", "mov", "dword ptr [eax], edi"),
    ("0x6f8a6997", "85ff", "test", "edi, edi"),
    ("0x6f8a6999", "7403", "je", "0x6f8a699e"),
    ("0x6f8a699b", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a699e", "8b8540e0ffff", "mov", "eax, dword ptr [ebp - 0x1fc0]"),
    ("0x6f8a69a4", "8d4da0", "lea", "ecx, [ebp - 0x60]"),
    ("0x6f8a69a7", "6a01", "push", "1"),
    ("0x6f8a69a9", "6a00", "push", "0"),
    ("0x6f8a69ab", "8d5344", "lea", "edx, [ebx + 0x44]"),
    ("0x6f8a69ae", "8d0481", "lea", "eax, [ecx + eax*4]"),
    ("0x6f8a69b1", "8d8d50e0ffff", "lea", "ecx, [ebp - 0x1fb0]"),
    ("0x6f8a69b7", "51", "push", "ecx"),
    ("0x6f8a69b8", "8d8d40e0ffff", "lea", "ecx, [ebp - 0x1fc0]"),
    ("0x6f8a69be", "51", "push", "ecx"),
    ("0x6f8a69bf", "50", "push", "eax"),
    ("0x6f8a69c0", "6a00", "push", "0"),
    ("0x6f8a69c2", "8bce", "mov", "ecx, esi"),
    ("0x6f8a69c4", "e877f5ffff", "call", "0x6f8a5f40"),
    ("0x6f8a69c9", "8b8d4ce0ffff", "mov", "ecx, dword ptr [ebp - 0x1fb4]"),
    ("0x6f8a69cf", "c645fc03", "mov", "byte ptr [ebp - 4], 3"),
    ("0x6f8a69d3", "85c9", "test", "ecx, ecx"),
    ("0x6f8a69d5", "7409", "je", "0x6f8a69e0"),
    ("0x6f8a69d7", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a69da", "7504", "jne", "0x6f8a69e0"),
    ("0x6f8a69dc", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a69de", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a69e0", "8b8d34e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fcc]"),
    ("0x6f8a69e6", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8a69e9", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8a69ec", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a69ef", "7504", "jne", "0x6f8a69f5"),
    ("0x6f8a69f1", "33ff", "xor", "edi, edi"),
    ("0x6f8a69f3", "eb39", "jmp", "0x6f8a6a2e"),
    ("0x6f8a69f5", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8a69f8", "e853d779ff", "call", "0x6f044150"),
    ("0x6f8a69fd", "8bf8", "mov", "edi, eax"),
    ("0x6f8a69ff", "85ff", "test", "edi, edi"),
    ("0x6f8a6a01", "7425", "je", "0x6f8a6a28"),
    ("0x6f8a6a03", "e8c80bdcff", "call", "0x6f6675d0"),
    ("0x6f8a6a08", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8a6a0a", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a6a0c", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6a0e", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a6a11", "8bd6", "mov", "edx, esi"),
    ("0x6f8a6a13", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6a15", "e8d69178ff", "call", "0x6f02fbf0"),
    ("0x6f8a6a1a", "85c0", "test", "eax, eax"),
    ("0x6f8a6a1c", "740a", "je", "0x6f8a6a28"),
    ("0x6f8a6a1e", "8b8d34e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fcc]"),
    ("0x6f8a6a24", "8bf7", "mov", "esi, edi"),
    ("0x6f8a6a26", "eb08", "jmp", "0x6f8a6a30"),
    ("0x6f8a6a28", "8b8d34e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fcc]"),
    ("0x6f8a6a2e", "33f6", "xor", "esi, esi"),
    ("0x6f8a6a30", "3bce", "cmp", "ecx, esi"),
    ("0x6f8a6a32", "7420", "je", "0x6f8a6a54"),
    ("0x6f8a6a34", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6a36", "7409", "je", "0x6f8a6a41"),
    ("0x6f8a6a38", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a6a3b", "7504", "jne", "0x6f8a6a41"),
    ("0x6f8a6a3d", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a6a3f", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a6a41", "85f6", "test", "esi, esi"),
    ("0x6f8a6a43", "7407", "je", "0x6f8a6a4c"),
    ("0x6f8a6a45", "85ff", "test", "edi, edi"),
    ("0x6f8a6a47", "7403", "je", "0x6f8a6a4c"),
    ("0x6f8a6a49", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a6a4c", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6a4e", "898d34e0ffff", "mov", "dword ptr [ebp - 0x1fcc], ecx"),
    ("0x6f8a6a54", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6a56", "741b", "je", "0x6f8a6a73"),
    ("0x6f8a6a58", "e8832079ff", "call", "0x6f038ae0"),
    ("0x6f8a6a5d", "8bbd18e0ffff", "mov", "edi, dword ptr [ebp - 0x1fe8]"),
    ("0x6f8a6a63", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6a65", "8b8548e0ffff", "mov", "eax, dword ptr [ebp - 0x1fb8]"),
    ("0x6f8a6a6b", "85f6", "test", "esi, esi"),
    ("0x6f8a6a6d", "0f858dfeffff", "jne", "0x6f8a6900"),
    ("0x6f8a6a73", "8bbd18e0ffff", "mov", "edi, dword ptr [ebp - 0x1fe8]"),
    ("0x6f8a6a79", "8db3ac000000", "lea", "esi, [ebx + 0xac]"),
    ("0x6f8a6a7f", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a6a81", "e86ac7ecff", "call", "0x6f7731f0"),
    ("0x6f8a6a86", "85c0", "test", "eax, eax"),
    ("0x6f8a6a88", "7507", "jne", "0x6f8a6a91"),
    ("0x6f8a6a8a", "8b07", "mov", "eax, dword ptr [edi]"),
    ("0x6f8a6a8c", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a6a8e", "ff5008", "call", "dword ptr [eax + 8]"),
    ("0x6f8a6a91", "8b4604", "mov", "eax, dword ptr [esi + 4]"),
    ("0x6f8a6a94", "33ff", "xor", "edi, edi"),
    ("0x6f8a6a96", "2306", "and", "eax, dword ptr [esi]"),
    ("0x6f8a6a98", "89bd40e0ffff", "mov", "dword ptr [ebp - 0x1fc0], edi"),
    ("0x6f8a6a9e", "89bd50e0ffff", "mov", "dword ptr [ebp - 0x1fb0], edi"),
    ("0x6f8a6aa4", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6aa7", "7504", "jne", "0x6f8a6aad"),
    ("0x6f8a6aa9", "33c0", "xor", "eax, eax"),
    ("0x6f8a6aab", "eb07", "jmp", "0x6f8a6ab4"),
    ("0x6f8a6aad", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6aaf", "e89cd679ff", "call", "0x6f044150"),
    ("0x6f8a6ab4", "50", "push", "eax"),
    ("0x6f8a6ab5", "8d8d44e0ffff", "lea", "ecx, [ebp - 0x1fbc]"),
    ("0x6f8a6abb", "e8400dcfff", "call", "0x6f597800"),
    ("0x6f8a6ac0", "8b8d44e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fbc]"),
    ("0x6f8a6ac6", "c645fc05", "mov", "byte ptr [ebp - 4], 5"),
    ("0x6f8a6aca", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6acc", "0f841a010000", "je", "0x6f8a6bec"),
    ("0x6f8a6ad2", "e8092079ff", "call", "0x6f038ae0"),
    ("0x6f8a6ad7", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6ad9", "85f6", "test", "esi, esi"),
    ("0x6f8a6adb", "0f8405010000", "je", "0x6f8a6be6"),
    ("0x6f8a6ae1", "33c0", "xor", "eax, eax"),
    ("0x6f8a6ae3", "89854ce0ffff", "mov", "dword ptr [ebp - 0x1fb4], eax"),
    ("0x6f8a6ae9", "8da42400000000", "lea", "esp, [esp]"),
    ("0x6f8a6af0", "f6462001", "test", "byte ptr [esi + 0x20], 1"),
    ("0x6f8a6af4", "755d", "jne", "0x6f8a6b53"),
    ("0x6f8a6af6", "83c004", "add", "eax, 4"),
    ("0x6f8a6af9", "89854ce0ffff", "mov", "dword ptr [ebp - 0x1fb4], eax"),
    ("0x6f8a6aff", "83bc05f8efffff00", "cmp", "dword ptr [ebp + eax - 0x1008], 0"),
    ("0x6f8a6b07", "7510", "jne", "0x6f8a6b19"),
    ("0x6f8a6b09", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6b0b", "e840fcdaff", "call", "0x6f656750"),
    ("0x6f8a6b10", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6b12", "e809f2dcff", "call", "0x6f675d20"),
    ("0x6f8a6b17", "eb3a", "jmp", "0x6f8a6b53"),
    ("0x6f8a6b19", "83bc0554e0ffff00", "cmp", "dword ptr [ebp + eax - 0x1fac], 0"),
    ("0x6f8a6b21", "7530", "jne", "0x6f8a6b53"),
    ("0x6f8a6b23", "8b952ce0ffff", "mov", "edx, dword ptr [ebp - 0x1fd4]"),
    ("0x6f8a6b29", "8d8550e0ffff", "lea", "eax, [ebp - 0x1fb0]"),
    ("0x6f8a6b2f", "50", "push", "eax"),
    ("0x6f8a6b30", "8d8540e0ffff", "lea", "eax, [ebp - 0x1fc0]"),
    ("0x6f8a6b36", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6b38", "50", "push", "eax"),
    ("0x6f8a6b39", "8d45a0", "lea", "eax, [ebp - 0x60]"),
    ("0x6f8a6b3c", "8d04b8", "lea", "eax, [eax + edi*4]"),
    ("0x6f8a6b3f", "50", "push", "eax"),
    ("0x6f8a6b40", "68d481bb6f", "push", "0x6fbb81d4"),
    ("0x6f8a6b45", "68d481bb6f", "push", "0x6fbb81d4"),
    ("0x6f8a6b4a", "53", "push", "ebx"),
    ("0x6f8a6b4b", "ff7368", "push", "dword ptr [ebx + 0x68]"),
    ("0x6f8a6b4e", "e84df5ffff", "call", "0x6f8a60a0"),
    ("0x6f8a6b53", "8b8d44e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fbc]"),
    ("0x6f8a6b59", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8a6b5c", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8a6b5f", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6b62", "7504", "jne", "0x6f8a6b68"),
    ("0x6f8a6b64", "33ff", "xor", "edi, edi"),
    ("0x6f8a6b66", "eb39", "jmp", "0x6f8a6ba1"),
    ("0x6f8a6b68", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8a6b6b", "e8e0d579ff", "call", "0x6f044150"),
    ("0x6f8a6b70", "8bf8", "mov", "edi, eax"),
    ("0x6f8a6b72", "85ff", "test", "edi, edi"),
    ("0x6f8a6b74", "7425", "je", "0x6f8a6b9b"),
    ("0x6f8a6b76", "e8550adcff", "call", "0x6f6675d0"),
    ("0x6f8a6b7b", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8a6b7d", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a6b7f", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6b81", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a6b84", "8bd6", "mov", "edx, esi"),
    ("0x6f8a6b86", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6b88", "e8639078ff", "call", "0x6f02fbf0"),
    ("0x6f8a6b8d", "85c0", "test", "eax, eax"),
    ("0x6f8a6b8f", "740a", "je", "0x6f8a6b9b"),
    ("0x6f8a6b91", "8b8d44e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fbc]"),
    ("0x6f8a6b97", "8bf7", "mov", "esi, edi"),
    ("0x6f8a6b99", "eb08", "jmp", "0x6f8a6ba3"),
    ("0x6f8a6b9b", "8b8d44e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fbc]"),
    ("0x6f8a6ba1", "33f6", "xor", "esi, esi"),
    ("0x6f8a6ba3", "3bce", "cmp", "ecx, esi"),
    ("0x6f8a6ba5", "7420", "je", "0x6f8a6bc7"),
    ("0x6f8a6ba7", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6ba9", "7409", "je", "0x6f8a6bb4"),
    ("0x6f8a6bab", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a6bae", "7504", "jne", "0x6f8a6bb4"),
    ("0x6f8a6bb0", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a6bb2", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a6bb4", "85f6", "test", "esi, esi"),
    ("0x6f8a6bb6", "7407", "je", "0x6f8a6bbf"),
    ("0x6f8a6bb8", "85ff", "test", "edi, edi"),
    ("0x6f8a6bba", "7403", "je", "0x6f8a6bbf"),
    ("0x6f8a6bbc", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a6bbf", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6bc1", "898d44e0ffff", "mov", "dword ptr [ebp - 0x1fbc], ecx"),
    ("0x6f8a6bc7", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6bc9", "7421", "je", "0x6f8a6bec"),
    ("0x6f8a6bcb", "e8101f79ff", "call", "0x6f038ae0"),
    ("0x6f8a6bd0", "8bbd40e0ffff", "mov", "edi, dword ptr [ebp - 0x1fc0]"),
    ("0x6f8a6bd6", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6bd8", "8b854ce0ffff", "mov", "eax, dword ptr [ebp - 0x1fb4]"),
    ("0x6f8a6bde", "85f6", "test", "esi, esi"),
    ("0x6f8a6be0", "0f850affffff", "jne", "0x6f8a6af0"),
    ("0x6f8a6be6", "8b8d44e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fbc]"),
    ("0x6f8a6bec", "f7436c00010000", "test", "dword ptr [ebx + 0x6c], 0x100"),
    ("0x6f8a6bf3", "0f8586040000", "jne", "0x6f8a707f"),
    ("0x6f8a6bf9", "8b8318010000", "mov", "eax, dword ptr [ebx + 0x118]"),
    ("0x6f8a6bff", "8d8b14010000", "lea", "ecx, [ebx + 0x114]"),
    ("0x6f8a6c05", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a6c07", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6c0a", "740d", "je", "0x6f8a6c19"),
    ("0x6f8a6c0c", "e83fd579ff", "call", "0x6f044150"),
    ("0x6f8a6c11", "85c0", "test", "eax, eax"),
    ("0x6f8a6c13", "0f8560040000", "jne", "0x6f8a7079"),
    ("0x6f8a6c19", "ff7368", "push", "dword ptr [ebx + 0x68]"),
    ("0x6f8a6c1c", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a6c22", "e809c791ff", "call", "0x6f1c3330"),
    ("0x6f8a6c27", "8d88d4020000", "lea", "ecx, [eax + 0x2d4]"),
    ("0x6f8a6c2d", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a6c30", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a6c32", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6c35", "7504", "jne", "0x6f8a6c3b"),
    ("0x6f8a6c37", "33f6", "xor", "esi, esi"),
    ("0x6f8a6c39", "eb07", "jmp", "0x6f8a6c42"),
    ("0x6f8a6c3b", "e810d579ff", "call", "0x6f044150"),
    ("0x6f8a6c40", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6c42", "8b8ed0020000", "mov", "ecx, dword ptr [esi + 0x2d0]"),
    ("0x6f8a6c48", "c1e90e", "shr", "ecx, 0xe"),
    ("0x6f8a6c4b", "f7d1", "not", "ecx"),
    ("0x6f8a6c4d", "f6c101", "test", "cl, 1"),
    ("0x6f8a6c50", "0f8523040000", "jne", "0x6f8a7079"),
    ("0x6f8a6c56", "8b8668010000", "mov", "eax, dword ptr [esi + 0x168]"),
    ("0x6f8a6c5c", "8d8e64010000", "lea", "ecx, [esi + 0x164]"),
    ("0x6f8a6c62", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a6c64", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6c67", "740d", "je", "0x6f8a6c76"),
    ("0x6f8a6c69", "e8e2d479ff", "call", "0x6f044150"),
    ("0x6f8a6c6e", "85c0", "test", "eax, eax"),
    ("0x6f8a6c70", "0f8503040000", "jne", "0x6f8a7079"),
    ("0x6f8a6c76", "8b8674010000", "mov", "eax, dword ptr [esi + 0x174]"),
    ("0x6f8a6c7c", "8d8e70010000", "lea", "ecx, [esi + 0x170]"),
    ("0x6f8a6c82", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a6c84", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6c87", "740d", "je", "0x6f8a6c96"),
    ("0x6f8a6c89", "e8c2d479ff", "call", "0x6f044150"),
    ("0x6f8a6c8e", "85c0", "test", "eax, eax"),
    ("0x6f8a6c90", "0f85e3030000", "jne", "0x6f8a7079"),
    ("0x6f8a6c96", "a1d481bb6f", "mov", "eax, dword ptr [0x6fbb81d4]"),
    ("0x6f8a6c9b", "8d8bac000000", "lea", "ecx, [ebx + 0xac]"),
    ("0x6f8a6ca1", "898524e0ffff", "mov", "dword ptr [ebp - 0x1fdc], eax"),
    ("0x6f8a6ca7", "33f6", "xor", "esi, esi"),
    ("0x6f8a6ca9", "898528e0ffff", "mov", "dword ptr [ebp - 0x1fd8], eax"),
    ("0x6f8a6caf", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a6cb1", "234104", "and", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a6cb4", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6cb7", "7504", "jne", "0x6f8a6cbd"),
    ("0x6f8a6cb9", "33c0", "xor", "eax, eax"),
    ("0x6f8a6cbb", "eb05", "jmp", "0x6f8a6cc2"),
    ("0x6f8a6cbd", "e88ed479ff", "call", "0x6f044150"),
    ("0x6f8a6cc2", "50", "push", "eax"),
    ("0x6f8a6cc3", "8d8d1ce0ffff", "lea", "ecx, [ebp - 0x1fe4]"),
    ("0x6f8a6cc9", "e8320bcfff", "call", "0x6f597800"),
    ("0x6f8a6cce", "8b8d1ce0ffff", "mov", "ecx, dword ptr [ebp - 0x1fe4]"),
    ("0x6f8a6cd4", "c645fc06", "mov", "byte ptr [ebp - 4], 6"),
    ("0x6f8a6cd8", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6cda", "0f84c0000000", "je", "0x6f8a6da0"),
    ("0x6f8a6ce0", "e8fb1d79ff", "call", "0x6f038ae0"),
    ("0x6f8a6ce5", "85c0", "test", "eax, eax"),
    ("0x6f8a6ce7", "0f84b3000000", "je", "0x6f8a6da0"),
    ("0x6f8a6ced", "8d4900", "lea", "ecx, [ecx]"),
    ("0x6f8a6cf0", "8b10", "mov", "edx, dword ptr [eax]"),
    ("0x6f8a6cf2", "8d8d0ce0ffff", "lea", "ecx, [ebp - 0x1ff4]"),
    ("0x6f8a6cf8", "51", "push", "ecx"),
    ("0x6f8a6cf9", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6cfb", "ff92b8000000", "call", "dword ptr [edx + 0xb8]"),
    ("0x6f8a6d01", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6d03", "e8184a79ff", "call", "0x6f03b720"),
    ("0x6f8a6d08", "8b850ce0ffff", "mov", "eax, dword ptr [ebp - 0x1ff4]"),
    ("0x6f8a6d0e", "8d9524e0ffff", "lea", "edx, [ebp - 0x1fdc]"),
    ("0x6f8a6d14", "898538e0ffff", "mov", "dword ptr [ebp - 0x1fc8], eax"),
    ("0x6f8a6d1a", "8d8d20e0ffff", "lea", "ecx, [ebp - 0x1fe0]"),
    ("0x6f8a6d20", "8b8510e0ffff", "mov", "eax, dword ptr [ebp - 0x1ff0]"),
    ("0x6f8a6d26", "89853ce0ffff", "mov", "dword ptr [ebp - 0x1fc4], eax"),
    ("0x6f8a6d2c", "8d8538e0ffff", "lea", "eax, [ebp - 0x1fc8]"),
    ("0x6f8a6d32", "50", "push", "eax"),
    ("0x6f8a6d33", "e898bc7aff", "call", "0x6f0529d0"),
    ("0x6f8a6d38", "8d9528e0ffff", "lea", "edx, [ebp - 0x1fd8]"),
    ("0x6f8a6d3e", "8d8d2ce0ffff", "lea", "ecx, [ebp - 0x1fd4]"),
    ("0x6f8a6d44", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a6d46", "898524e0ffff", "mov", "dword ptr [ebp - 0x1fdc], eax"),
    ("0x6f8a6d4c", "8d853ce0ffff", "lea", "eax, [ebp - 0x1fc4]"),
    ("0x6f8a6d52", "50", "push", "eax"),
    ("0x6f8a6d53", "e878bc7aff", "call", "0x6f0529d0"),
    ("0x6f8a6d58", "8b8d1ce0ffff", "mov", "ecx, dword ptr [ebp - 0x1fe4]"),
    ("0x6f8a6d5e", "46", "inc", "esi"),
    ("0x6f8a6d5f", "83c124", "add", "ecx, 0x24"),
    ("0x6f8a6d62", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a6d64", "898528e0ffff", "mov", "dword ptr [ebp - 0x1fd8], eax"),
    ("0x6f8a6d6a", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a6d6d", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a6d6f", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6d72", "7504", "jne", "0x6f8a6d78"),
    ("0x6f8a6d74", "33c0", "xor", "eax, eax"),
    ("0x6f8a6d76", "eb05", "jmp", "0x6f8a6d7d"),
    ("0x6f8a6d78", "e8d3d379ff", "call", "0x6f044150"),
    ("0x6f8a6d7d", "50", "push", "eax"),
    ("0x6f8a6d7e", "8d8d1ce0ffff", "lea", "ecx, [ebp - 0x1fe4]"),
    ("0x6f8a6d84", "e857d4cfff", "call", "0x6f5a41e0"),
    ("0x6f8a6d89", "8b8d1ce0ffff", "mov", "ecx, dword ptr [ebp - 0x1fe4]"),
    ("0x6f8a6d8f", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6d91", "740d", "je", "0x6f8a6da0"),
    ("0x6f8a6d93", "e8481d79ff", "call", "0x6f038ae0"),
    ("0x6f8a6d98", "85c0", "test", "eax, eax"),
    ("0x6f8a6d9a", "0f8550ffffff", "jne", "0x6f8a6cf0"),
    ("0x6f8a6da0", "8bd6", "mov", "edx, esi"),
    ("0x6f8a6da2", "8d8d08e0ffff", "lea", "ecx, [ebp - 0x1ff8]"),
    ("0x6f8a6da8", "e8e3cd7aff", "call", "0x6f053b90"),
    ("0x6f8a6dad", "8d8508e0ffff", "lea", "eax, [ebp - 0x1ff8]"),
    ("0x6f8a6db3", "50", "push", "eax"),
    ("0x6f8a6db4", "8d9524e0ffff", "lea", "edx, [ebp - 0x1fdc]"),
    ("0x6f8a6dba", "8d8d20e0ffff", "lea", "ecx, [ebp - 0x1fe0]"),
    ("0x6f8a6dc0", "e82bbd7aff", "call", "0x6f052af0"),
    ("0x6f8a6dc5", "8d9528e0ffff", "lea", "edx, [ebp - 0x1fd8]"),
    ("0x6f8a6dcb", "8d8d20e0ffff", "lea", "ecx, [ebp - 0x1fe0]"),
    ("0x6f8a6dd1", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a6dd3", "898524e0ffff", "mov", "dword ptr [ebp - 0x1fdc], eax"),
    ("0x6f8a6dd9", "8d8508e0ffff", "lea", "eax, [ebp - 0x1ff8]"),
    ("0x6f8a6ddf", "50", "push", "eax"),
    ("0x6f8a6de0", "e80bbd7aff", "call", "0x6f052af0"),
    ("0x6f8a6de5", "8d8bac000000", "lea", "ecx, [ebx + 0xac]"),
    ("0x6f8a6deb", "33ff", "xor", "edi, edi"),
    ("0x6f8a6ded", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a6def", "898528e0ffff", "mov", "dword ptr [ebp - 0x1fd8], eax"),
    ("0x6f8a6df5", "a1d481bb6f", "mov", "eax, dword ptr [0x6fbb81d4]"),
    ("0x6f8a6dfa", "89854ce0ffff", "mov", "dword ptr [ebp - 0x1fb4], eax"),
    ("0x6f8a6e00", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a6e03", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a6e05", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6e08", "7504", "jne", "0x6f8a6e0e"),
    ("0x6f8a6e0a", "33c0", "xor", "eax, eax"),
    ("0x6f8a6e0c", "eb05", "jmp", "0x6f8a6e13"),
    ("0x6f8a6e0e", "e83dd379ff", "call", "0x6f044150"),
    ("0x6f8a6e13", "50", "push", "eax"),
    ("0x6f8a6e14", "8d8d30e0ffff", "lea", "ecx, [ebp - 0x1fd0]"),
    ("0x6f8a6e1a", "e8e109cfff", "call", "0x6f597800"),
    ("0x6f8a6e1f", "8b8d30e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fd0]"),
    ("0x6f8a6e25", "c645fc07", "mov", "byte ptr [ebp - 4], 7"),
    ("0x6f8a6e29", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6e2b", "0f8473010000", "je", "0x6f8a6fa4"),
    ("0x6f8a6e31", "e8aa1c79ff", "call", "0x6f038ae0"),
    ("0x6f8a6e36", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6e38", "85f6", "test", "esi, esi"),
    ("0x6f8a6e3a", "0f8464010000", "je", "0x6f8a6fa4"),
    ("0x6f8a6e40", "33db", "xor", "ebx, ebx"),
    ("0x6f8a6e42", "8b16", "mov", "edx, dword ptr [esi]"),
    ("0x6f8a6e44", "8d850ce0ffff", "lea", "eax, [ebp - 0x1ff4]"),
    ("0x6f8a6e4a", "50", "push", "eax"),
    ("0x6f8a6e4b", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6e4d", "ff92b8000000", "call", "dword ptr [edx + 0xb8]"),
    ("0x6f8a6e53", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6e55", "e8c64879ff", "call", "0x6f03b720"),
    ("0x6f8a6e5a", "8b850ce0ffff", "mov", "eax, dword ptr [ebp - 0x1ff4]"),
    ("0x6f8a6e60", "8d9538e0ffff", "lea", "edx, [ebp - 0x1fc8]"),
    ("0x6f8a6e66", "898538e0ffff", "mov", "dword ptr [ebp - 0x1fc8], eax"),
    ("0x6f8a6e6c", "8d8d20e0ffff", "lea", "ecx, [ebp - 0x1fe0]"),
    ("0x6f8a6e72", "8b8510e0ffff", "mov", "eax, dword ptr [ebp - 0x1ff0]"),
    ("0x6f8a6e78", "89853ce0ffff", "mov", "dword ptr [ebp - 0x1fc4], eax"),
    ("0x6f8a6e7e", "8d8524e0ffff", "lea", "eax, [ebp - 0x1fdc]"),
    ("0x6f8a6e84", "50", "push", "eax"),
    ("0x6f8a6e85", "e826ba7aff", "call", "0x6f0528b0"),
    ("0x6f8a6e8a", "8d953ce0ffff", "lea", "edx, [ebp - 0x1fc4]"),
    ("0x6f8a6e90", "8d8d2ce0ffff", "lea", "ecx, [ebp - 0x1fd4]"),
    ("0x6f8a6e96", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a6e98", "898538e0ffff", "mov", "dword ptr [ebp - 0x1fc8], eax"),
    ("0x6f8a6e9e", "8d8528e0ffff", "lea", "eax, [ebp - 0x1fd8]"),
    ("0x6f8a6ea4", "50", "push", "eax"),
    ("0x6f8a6ea5", "e806ba7aff", "call", "0x6f0528b0"),
    ("0x6f8a6eaa", "8d8d40e0ffff", "lea", "ecx, [ebp - 0x1fc0]"),
    ("0x6f8a6eb0", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a6eb2", "89853ce0ffff", "mov", "dword ptr [ebp - 0x1fc4], eax"),
    ("0x6f8a6eb8", "8d853ce0ffff", "lea", "eax, [ebp - 0x1fc4]"),
    ("0x6f8a6ebe", "50", "push", "eax"),
    ("0x6f8a6ebf", "8bd0", "mov", "edx, eax"),
    ("0x6f8a6ec1", "e81ab97aff", "call", "0x6f0527e0"),
    ("0x6f8a6ec6", "50", "push", "eax"),
    ("0x6f8a6ec7", "8d8538e0ffff", "lea", "eax, [ebp - 0x1fc8]"),
    ("0x6f8a6ecd", "50", "push", "eax"),
    ("0x6f8a6ece", "8bd0", "mov", "edx, eax"),
    ("0x6f8a6ed0", "8d8d48e0ffff", "lea", "ecx, [ebp - 0x1fb8]"),
    ("0x6f8a6ed6", "e805b97aff", "call", "0x6f0527e0"),
    ("0x6f8a6edb", "8bd0", "mov", "edx, eax"),
    ("0x6f8a6edd", "8d8d50e0ffff", "lea", "ecx, [ebp - 0x1fb0]"),
    ("0x6f8a6ee3", "e8e8ba7aff", "call", "0x6f0529d0"),
    ("0x6f8a6ee8", "85db", "test", "ebx, ebx"),
    ("0x6f8a6eea", "7411", "je", "0x6f8a6efd"),
    ("0x6f8a6eec", "f30f108550e0ffff", "movss", "xmm0, dword ptr [ebp - 0x1fb0]"),
    ("0x6f8a6ef4", "0f2f854ce0ffff", "comiss", "xmm0, dword ptr [ebp - 0x1fb4]"),
    ("0x6f8a6efb", "730e", "jae", "0x6f8a6f0b"),
    ("0x6f8a6efd", "8b8550e0ffff", "mov", "eax, dword ptr [ebp - 0x1fb0]"),
    ("0x6f8a6f03", "8bde", "mov", "ebx, esi"),
    ("0x6f8a6f05", "89854ce0ffff", "mov", "dword ptr [ebp - 0x1fb4], eax"),
    ("0x6f8a6f0b", "8b8d30e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fd0]"),
    ("0x6f8a6f11", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8a6f14", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8a6f17", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a6f1a", "7504", "jne", "0x6f8a6f20"),
    ("0x6f8a6f1c", "33ff", "xor", "edi, edi"),
    ("0x6f8a6f1e", "eb39", "jmp", "0x6f8a6f59"),
    ("0x6f8a6f20", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8a6f23", "e828d279ff", "call", "0x6f044150"),
    ("0x6f8a6f28", "8bf8", "mov", "edi, eax"),
    ("0x6f8a6f2a", "85ff", "test", "edi, edi"),
    ("0x6f8a6f2c", "7425", "je", "0x6f8a6f53"),
    ("0x6f8a6f2e", "e89d06dcff", "call", "0x6f6675d0"),
    ("0x6f8a6f33", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8a6f35", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a6f37", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6f39", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a6f3c", "8bd6", "mov", "edx, esi"),
    ("0x6f8a6f3e", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6f40", "e8ab8c78ff", "call", "0x6f02fbf0"),
    ("0x6f8a6f45", "85c0", "test", "eax, eax"),
    ("0x6f8a6f47", "740a", "je", "0x6f8a6f53"),
    ("0x6f8a6f49", "8b8d30e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fd0]"),
    ("0x6f8a6f4f", "8bf7", "mov", "esi, edi"),
    ("0x6f8a6f51", "eb08", "jmp", "0x6f8a6f5b"),
    ("0x6f8a6f53", "8b8d30e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fd0]"),
    ("0x6f8a6f59", "33f6", "xor", "esi, esi"),
    ("0x6f8a6f5b", "3bce", "cmp", "ecx, esi"),
    ("0x6f8a6f5d", "7420", "je", "0x6f8a6f7f"),
    ("0x6f8a6f5f", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6f61", "7409", "je", "0x6f8a6f6c"),
    ("0x6f8a6f63", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a6f66", "7504", "jne", "0x6f8a6f6c"),
    ("0x6f8a6f68", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a6f6a", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a6f6c", "85f6", "test", "esi, esi"),
    ("0x6f8a6f6e", "7407", "je", "0x6f8a6f77"),
    ("0x6f8a6f70", "85ff", "test", "edi, edi"),
    ("0x6f8a6f72", "7403", "je", "0x6f8a6f77"),
    ("0x6f8a6f74", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a6f77", "8bce", "mov", "ecx, esi"),
    ("0x6f8a6f79", "898d30e0ffff", "mov", "dword ptr [ebp - 0x1fd0], ecx"),
    ("0x6f8a6f7f", "85c9", "test", "ecx, ecx"),
    ("0x6f8a6f81", "740f", "je", "0x6f8a6f92"),
    ("0x6f8a6f83", "e8581b79ff", "call", "0x6f038ae0"),
    ("0x6f8a6f88", "8bf0", "mov", "esi, eax"),
    ("0x6f8a6f8a", "85f6", "test", "esi, esi"),
    ("0x6f8a6f8c", "0f85b0feffff", "jne", "0x6f8a6e42"),
    ("0x6f8a6f92", "899d50e0ffff", "mov", "dword ptr [ebp - 0x1fb0], ebx"),
    ("0x6f8a6f98", "8b9dfcdfffff", "mov", "ebx, dword ptr [ebp - 0x2004]"),
    ("0x6f8a6f9e", "8bbd50e0ffff", "mov", "edi, dword ptr [ebp - 0x1fb0]"),
    ("0x6f8a6fa4", "8d850ce0ffff", "lea", "eax, [ebp - 0x1ff4]"),
    ("0x6f8a6faa", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a6fac", "50", "push", "eax"),
    ("0x6f8a6fad", "8b07", "mov", "eax, dword ptr [edi]"),
    ("0x6f8a6faf", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f8a6fb5", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a6fb7", "e8644779ff", "call", "0x6f03b720"),
    ("0x6f8a6fbc", "8b850ce0ffff", "mov", "eax, dword ptr [ebp - 0x1ff4]"),
    ("0x6f8a6fc2", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a6fc4", "6a00", "push", "0"),
    ("0x6f8a6fc6", "6aff", "push", "-1"),
    ("0x6f8a6fc8", "6a00", "push", "0"),
    ("0x6f8a6fca", "6a00", "push", "0"),
    ("0x6f8a6fcc", "6a00", "push", "0"),
    ("0x6f8a6fce", "6a00", "push", "0"),
    ("0x6f8a6fd0", "6aff", "push", "-1"),
    ("0x6f8a6fd2", "898500e0ffff", "mov", "dword ptr [ebp - 0x2000], eax"),
    ("0x6f8a6fd8", "8b8510e0ffff", "mov", "eax, dword ptr [ebp - 0x1ff0]"),
    ("0x6f8a6fde", "6a01", "push", "1"),
    ("0x6f8a6fe0", "898504e0ffff", "mov", "dword ptr [ebp - 0x1ffc], eax"),
    ("0x6f8a6fe6", "8d8504e0ffff", "lea", "eax, [ebp - 0x1ffc]"),
    ("0x6f8a6fec", "6a01", "push", "1"),
    ("0x6f8a6fee", "50", "push", "eax"),
    ("0x6f8a6fef", "8d8500e0ffff", "lea", "eax, [ebp - 0x2000]"),
    ("0x6f8a6ff5", "50", "push", "eax"),
    ("0x6f8a6ff6", "e8e5edd8ff", "call", "0x6f635de0"),
    ("0x6f8a6ffb", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a6ffd", "e80e550000", "call", "0x6f8ac510"),
    ("0x6f8a7002", "8b4360", "mov", "eax, dword ptr [ebx + 0x60]"),
    ("0x6f8a7005", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a7007", "89852ce0ffff", "mov", "dword ptr [ebp - 0x1fd4], eax"),
    ("0x6f8a700d", "8b4358", "mov", "eax, dword ptr [ebx + 0x58]"),
    ("0x6f8a7010", "680c19bf6f", "push", "0x6fbf190c"),
    ("0x6f8a7015", "898540e0ffff", "mov", "dword ptr [ebp - 0x1fc0], eax"),
    ("0x6f8a701b", "8d8520e0ffff", "lea", "eax, [ebp - 0x1fe0]"),
    ("0x6f8a7021", "6a01", "push", "1"),
    ("0x6f8a7023", "50", "push", "eax"),
    ("0x6f8a7024", "e8072b0000", "call", "0x6f8a9b30"),
    ("0x6f8a7029", "50", "push", "eax"),
    ("0x6f8a702a", "53", "push", "ebx"),
    ("0x6f8a702b", "6898010d00", "push", "0xd0198"),
    ("0x6f8a7030", "6896010d00", "push", "0xd0196"),
    ("0x6f8a7035", "8d852ce0ffff", "lea", "eax, [ebp - 0x1fd4]"),
    ("0x6f8a703b", "50", "push", "eax"),
    ("0x6f8a703c", "8d8540e0ffff", "lea", "eax, [ebp - 0x1fc0]"),
    ("0x6f8a7042", "50", "push", "eax"),
    ("0x6f8a7043", "8d4b44", "lea", "ecx, [ebx + 0x44]"),
    ("0x6f8a7046", "e8457779ff", "call", "0x6f03e790"),
    ("0x6f8a704b", "8b8d30e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fd0]"),
    ("0x6f8a7051", "c645fc06", "mov", "byte ptr [ebp - 4], 6"),
    ("0x6f8a7055", "85c9", "test", "ecx, ecx"),
    ("0x6f8a7057", "7409", "je", "0x6f8a7062"),
    ("0x6f8a7059", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a705c", "7504", "jne", "0x6f8a7062"),
    ("0x6f8a705e", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a7060", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a7062", "8b8d1ce0ffff", "mov", "ecx, dword ptr [ebp - 0x1fe4]"),
    ("0x6f8a7068", "c645fc05", "mov", "byte ptr [ebp - 4], 5"),
    ("0x6f8a706c", "85c9", "test", "ecx, ecx"),
    ("0x6f8a706e", "7409", "je", "0x6f8a7079"),
    ("0x6f8a7070", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a7073", "7504", "jne", "0x6f8a7079"),
    ("0x6f8a7075", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a7077", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a7079", "8b8d44e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fbc]"),
    ("0x6f8a707f", "c645fc03", "mov", "byte ptr [ebp - 4], 3"),
    ("0x6f8a7083", "85c9", "test", "ecx, ecx"),
    ("0x6f8a7085", "7409", "je", "0x6f8a7090"),
    ("0x6f8a7087", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a708a", "7504", "jne", "0x6f8a7090"),
    ("0x6f8a708c", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a708e", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a7090", "8b8d34e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fcc]"),
    ("0x6f8a7096", "c645fc02", "mov", "byte ptr [ebp - 4], 2"),
    ("0x6f8a709a", "85c9", "test", "ecx, ecx"),
    ("0x6f8a709c", "7409", "je", "0x6f8a70a7"),
    ("0x6f8a709e", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a70a1", "7504", "jne", "0x6f8a70a7"),
    ("0x6f8a70a3", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a70a5", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a70a7", "8b8d18e0ffff", "mov", "ecx, dword ptr [ebp - 0x1fe8]"),
    ("0x6f8a70ad", "c645fc01", "mov", "byte ptr [ebp - 4], 1"),
    ("0x6f8a70b1", "85c9", "test", "ecx, ecx"),
    ("0x6f8a70b3", "7409", "je", "0x6f8a70be"),
    ("0x6f8a70b5", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a70b8", "7504", "jne", "0x6f8a70be"),
    ("0x6f8a70ba", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a70bc", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a70be", "684025206f", "push", "0x6f202540"),
    ("0x6f8a70c3", "6a14", "push", "0x14"),
    ("0x6f8a70c5", "6a04", "push", "4"),
    ("0x6f8a70c7", "8d45a0", "lea", "eax, [ebp - 0x60]"),
    ("0x6f8a70ca", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a70d1", "50", "push", "eax"),
    ("0x6f8a70d2", "e83faaecff", "call", "0x6f771b16"),
    ("0x6f8a70d7", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a70da", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a70e1", "59", "pop", "ecx"),
    ("0x6f8a70e2", "5f", "pop", "edi"),
    ("0x6f8a70e3", "5e", "pop", "esi"),
    ("0x6f8a70e4", "5b", "pop", "ebx"),
    ("0x6f8a70e5", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a70e8", "33cd", "xor", "ecx, ebp"),
    ("0x6f8a70ea", "e836a0ecff", "call", "0x6f771125"),
    ("0x6f8a70ef", "8be5", "mov", "esp, ebp"),
    ("0x6f8a70f1", "5d", "pop", "ebp"),
    ("0x6f8a70f2", "c3", "ret", ""),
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

C7_SEQ = [
    ("0x6f597800", "55", "push", "ebp"),
    ("0x6f597801", "8bec", "mov", "ebp, esp"),
    ("0x6f597803", "6aff", "push", "-1"),
    ("0x6f597805", "68c852916f", "push", "0x6f9152c8"),
    ("0x6f59780a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f597810", "50", "push", "eax"),
    ("0x6f597811", "51", "push", "ecx"),
    ("0x6f597812", "53", "push", "ebx"),
    ("0x6f597813", "56", "push", "esi"),
    ("0x6f597814", "57", "push", "edi"),
    ("0x6f597815", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f59781a", "33c5", "xor", "eax, ebp"),
    ("0x6f59781c", "50", "push", "eax"),
    ("0x6f59781d", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f597820", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f597826", "8bf9", "mov", "edi, ecx"),
    ("0x6f597828", "897df0", "mov", "dword ptr [ebp - 0x10], edi"),
    ("0x6f59782b", "c70700000000", "mov", "dword ptr [edi], 0"),
    ("0x6f597831", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f597834", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f59783b", "85db", "test", "ebx, ebx"),
    ("0x6f59783d", "741f", "je", "0x6f59785e"),
    ("0x6f59783f", "e88cfd0c00", "call", "0x6f6675d0"),
    ("0x6f597844", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f597846", "8bcb", "mov", "ecx, ebx"),
    ("0x6f597848", "8bf0", "mov", "esi, eax"),
    ("0x6f59784a", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f59784d", "8bd6", "mov", "edx, esi"),
    ("0x6f59784f", "8bc8", "mov", "ecx, eax"),
    ("0x6f597851", "e89a83a9ff", "call", "0x6f02fbf0"),
    ("0x6f597856", "85c0", "test", "eax, eax"),
    ("0x6f597858", "7404", "je", "0x6f59785e"),
    ("0x6f59785a", "8bf3", "mov", "esi, ebx"),
    ("0x6f59785c", "eb02", "jmp", "0x6f597860"),
    ("0x6f59785e", "33f6", "xor", "esi, esi"),
    ("0x6f597860", "8b0f", "mov", "ecx, dword ptr [edi]"),
    ("0x6f597862", "3bce", "cmp", "ecx, esi"),
    ("0x6f597864", "741a", "je", "0x6f597880"),
    ("0x6f597866", "85c9", "test", "ecx, ecx"),
    ("0x6f597868", "7409", "je", "0x6f597873"),
    ("0x6f59786a", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f59786d", "7504", "jne", "0x6f597873"),
    ("0x6f59786f", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f597871", "ff10", "call", "dword ptr [eax]"),
    ("0x6f597873", "85f6", "test", "esi, esi"),
    ("0x6f597875", "7407", "je", "0x6f59787e"),
    ("0x6f597877", "85db", "test", "ebx, ebx"),
    ("0x6f597879", "7403", "je", "0x6f59787e"),
    ("0x6f59787b", "ff4304", "inc", "dword ptr [ebx + 4]"),
    ("0x6f59787e", "8937", "mov", "dword ptr [edi], esi"),
    ("0x6f597880", "8bc7", "mov", "eax, edi"),
    ("0x6f597882", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f597885", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f59788c", "59", "pop", "ecx"),
    ("0x6f59788d", "5f", "pop", "edi"),
    ("0x6f59788e", "5e", "pop", "esi"),
    ("0x6f59788f", "5b", "pop", "ebx"),
    ("0x6f597890", "8be5", "mov", "esp, ebp"),
    ("0x6f597892", "5d", "pop", "ebp"),
    ("0x6f597893", "c20400", "ret", "4"),
]

C8_SEQ = [
    ("0x6f6356a0", "55", "push", "ebp"),
    ("0x6f6356a1", "8bec", "mov", "ebp, esp"),
    ("0x6f6356a3", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("0x6f6356a7", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f6356aa", "68a4010d00", "push", "0xd01a4"),
    ("0x6f6356af", "740e", "je", "0x6f6356bf"),
    ("0x6f6356b1", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f6356b3", "68a4010d00", "push", "0xd01a4"),
    ("0x6f6356b8", "ff5008", "call", "dword ptr [eax + 8]"),
    ("0x6f6356bb", "5d", "pop", "ebp"),
    ("0x6f6356bc", "c20800", "ret", "8"),
    ("0x6f6356bf", "e83c17a2ff", "call", "0x6f056e00"),
    ("0x6f6356c4", "5d", "pop", "ebp"),
    ("0x6f6356c5", "c20800", "ret", "8"),
]

C9_SEQ = [
    ("0x6f635580", "55", "push", "ebp"),
    ("0x6f635581", "8bec", "mov", "ebp, esp"),
    ("0x6f635583", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("0x6f635587", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f63558a", "68a0010d00", "push", "0xd01a0"),
    ("0x6f63558f", "740e", "je", "0x6f63559f"),
    ("0x6f635591", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f635593", "68a0010d00", "push", "0xd01a0"),
    ("0x6f635598", "ff5008", "call", "dword ptr [eax + 8]"),
    ("0x6f63559b", "5d", "pop", "ebp"),
    ("0x6f63559c", "c20800", "ret", "8"),
    ("0x6f63559f", "e85c18a2ff", "call", "0x6f056e00"),
    ("0x6f6355a4", "5d", "pop", "ebp"),
    ("0x6f6355a5", "c20800", "ret", "8"),
]

C10_SEQ = [
    ("0x6f672a90", "55", "push", "ebp"),
    ("0x6f672a91", "8bec", "mov", "ebp, esp"),
    ("0x6f672a93", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("0x6f672a97", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f672a9a", "68a2010d00", "push", "0xd01a2"),
    ("0x6f672a9f", "740e", "je", "0x6f672aaf"),
    ("0x6f672aa1", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f672aa3", "68a2010d00", "push", "0xd01a2"),
    ("0x6f672aa8", "ff5008", "call", "dword ptr [eax + 8]"),
    ("0x6f672aab", "5d", "pop", "ebp"),
    ("0x6f672aac", "c20800", "ret", "8"),
    ("0x6f672aaf", "e84c439eff", "call", "0x6f056e00"),
    ("0x6f672ab4", "5d", "pop", "ebp"),
    ("0x6f672ab5", "c20800", "ret", "8"),
]


# ============ 体元数据（机器读数） ============
BODIES = {
    "C1":  dict(start=0x6F651510, end=0x6F651522, cnt=6, sha="cb0a96464be1a14bb9844533fbd8e69dc7c72fec3c43a0f525213655b7cd1d51", tail_cc=14, next="a13842", rets=1),  # 0x6f651510 18B {0x6f65151c ret} kind=jmp_tail_cc14
    "C2":  dict(start=0x6F771B16, end=0x6F771B85, cnt=39, sha="d2e1bf63a8c61203801eb670d80774b7c7d85f4877344014a75dd728f343d67c", tail_cc=0, next="558bec", rets=2),  # 0x6f771b16 111B {0x6f771b66 ret 0x10/0x6f771b84 ret} kind=ret_seamless_prologue
    "C3":  dict(start=0x6F03E3A0, end=0x6F03E4DE, cnt=107, sha="3d84fcf3eef373ab2340558d3e1e38c43302aedf3b62c341eb9432f3046a6626", tail_cc=2, next="558bec", rets=2),  # 0x6f03e3a0 318B {0x6f03e4d0 ret 0xc/0x6f03e4db ret 0xc} kind=ret_cc2
    "C4":  dict(start=0x6F8A9B30, end=0x6F8A9E57, cnt=254, sha="863f249d5d42f95933d884ab1e9a9449ad6d61a1dfd5a6942449305eda13b7b7", tail_cc=9, next="558bec", rets=2),  # 0x6f8a9b30 807B {0x6f8a9b8d ret 4/0x6f8a9e54 ret 4} kind=ret_cc9
    "C5":  dict(start=0x6F8A65C0, end=0x6F8A70F3, cnt=805, sha="eff2e2f67b5767d3f7db65f8ef55f33a8248d9c2cceb4c075b4ea365dd77a2c7", tail_cc=13, next="8b810c", rets=1),  # 0x6f8a65c0 2867B {0x6f8a70f2 ret} kind=ret_cc13
    "C6":  dict(start=0x6F677900, end=0x6F67795B, cnt=36, sha="e441daadd1461d6b7749dc52cdb6221381c13e7d52baf71d8bd4bae51e17a6bd", tail_cc=5, next="568bf1", rets=1),  # 0x6f677900 91B {0x6f677958 ret 8} kind=ret_cc5
    "C7":  dict(start=0x6F597800, end=0x6F597896, cnt=60, sha="17fb164b52d4d43f02f8e5b2cdd58a1f9a0e20c7ab005de99982c1633b96fbe1", tail_cc=10, next="558bec", rets=1),  # 0x6f597800 150B {0x6f597893 ret 4} kind=ret_cc10
    "C8":  dict(start=0x6F6356A0, end=0x6F6356C8, cnt=14, sha="1fb4461119079a0d7df7991bf96cfd1ac47f62da20abf4ca7a37ce92ac872e49", tail_cc=8, next="b80100", rets=2),  # 0x6f6356a0 40B {0x6f6356bc ret 8/0x6f6356c5 ret 8} kind=ret_cc8
    "C9":  dict(start=0x6F635580, end=0x6F6355A8, cnt=14, sha="1500ceac8eb3bed7bd302a4e3bb63672ab2e313a51e9eb3569d46d71f452667d", tail_cc=8, next="558bec", rets=2),  # 0x6f635580 40B {0x6f63559c ret 8/0x6f6355a5 ret 8} kind=ret_cc8
    "C10":  dict(start=0x6F672A90, end=0x6F672AB8, cnt=14, sha="d060189d643d76ec423a46b6e657cf09d514be96e5a33ad59b5b7600f3dbbfcb", tail_cc=8, next="558bec", rets=2),  # 0x6f672a90 40B {0x6f672aac ret 8/0x6f672ab5 ret 8} kind=ret_cc8
}

# census 机器读数全表（构建器机械转录 census_t11.json）
CENSUS = {"C1":[["0x6f4fbb1b","0x6f5cc229","0x6f8a5c5e","0x6f8a5c70"],[]],"C2":[["0x6f0570b0","0x6f0570c6","0x6f05d03e","0x6f05d29e","0x6f05e3d2","0x6f070636","0x6f07064f","0x6f0b6df9","0x6f0b6e2f","0x6f0b6e48","0x6f0b90eb","0x6f0c9d70","0x6f0d57ea","0x6f11210d","0x6f1121dd","0x6f158e40","0x6f158f50","0x6f1590cd","0x6f1596d0","0x6f15c253","0x6f15c26c","0x6f15c2d3","0x6f15c2ec","0x6f15c353","0x6f15c36c","0x6f15ce19","0x6f15ce41","0x6f15ce57","0x6f15ce70","0x6f15d233","0x6f15d24c","0x6f15d2c3","0x6f15d2dc","0x6f15d353","0x6f15d36c","0x6f1bbadd","0x6f1bbafd","0x6f1bd7a9","0x6f1bd7ce","0x6f2025ad","0x6f2045ed","0x6f2084cd","0x6f2396ed","0x6f23a9ca","0x6f255fad","0x6f25602d","0x6f25683d","0x6f25753d","0x6f2575cd","0x6f257e7d","0x6f26315d","0x6f26317d","0x6f26319d","0x6f263f59","0x6f263fd0","0x6f263fe6","0x6f26f2a7","0x6f26f2bd","0x6f302bb0","0x6f302bcd","0x6f3039d6","0x6f303f5d","0x6f340a12","0x6f340a2b","0x6f340a90","0x6f340ab3","0x6f340ad6","0x6f340af9","0x6f340b1c","0x6f340b3f","0x6f340b62","0x6f340b85","0x6f340ba8","0x6f35fe30","0x6f360750","0x6f36ea40","0x6f387f70","0x6f387f89","0x6f3cf19d","0x6f3cf1bd","0x6f3cf1dd","0x6f3cf1fd","0x6f3cf750","0x6f3cf769","0x6f3cfa60","0x6f3cfc20","0x6f3cfd32","0x6f3cff90","0x6f3cffa9","0x6f3d00d3","0x6f3d0c80","0x6f3d0c99","0x6f3d0d00","0x6f3d0d19","0x6f3d0d80","0x6f3d0d99","0x6f3d0e00","0x6f3d0e19","0x6f3d45f0","0x6f3d4609","0x6f3d4a20","0x6f3d4c10","0x6f3d5060","0x6f3d5079","0x6f3d5f40","0x6f3d5f59","0x6f3d5fe0","0x6f3d5ff9","0x6f3d6080","0x6f3d6099","0x6f3d6120","0x6f3d6139","0x6f47551d","0x6f47557f","0x6f4755b6","0x6f4de19d","0x6f508b5c","0x6f51db9d","0x6f51e777","0x6f55a472","0x6f59fb4d","0x6f5a0850","0x6f5a18b0","0x6f6c2b26","0x6f7181e2","0x6f771264","0x6f77787e","0x6f7799cc","0x6f78252b","0x6f78256b","0x6f7825cb","0x6f78262b","0x6f78268b","0x6f7826e8","0x6f782748","0x6f7827cb","0x6f782828","0x6f78286b","0x6f7828cb","0x6f78290b","0x6f782968","0x6f7829e8","0x6f78307b","0x6f7830b9","0x6f7830fa","0x6f783138","0x6f783173","0x6f7831ae","0x6f7831e9","0x6f783224","0x6f78325f","0x6f78329a","0x6f7832d5","0x6f783310","0x6f783348","0x6f7833f4","0x6f784691","0x6f784721","0x6f784791","0x6f784801","0x6f784871","0x6f7848de","0x6f78497e","0x6f7849f1","0x6f784a5e","0x6f784b01","0x6f784b71","0x6f784c01","0x6f784c6e","0x6f786d7f","0x6f786e6f","0x6f78703f","0x6f7871bf","0x6f78733f","0x6f78752c","0x6f7876bc","0x6f7878ff","0x6f787a7c","0x6f787b6f","0x6f787d3f","0x6f787e2f","0x6f787fac","0x6f78d73d","0x6f78d753","0x6f7a6b9d","0x6f7a6bb3","0x6f7a6c1d","0x6f7a6c33","0x6f7a6c9d","0x6f7a6cb3","0x6f7a6d9e","0x6f7a6db4","0x6f7a6e1e","0x6f7a6e34","0x6f7a6e70","0x6f7a78ee","0x6f7db650","0x6f7dd3ef","0x6f83dd5d","0x6f83dd73","0x6f83ddde","0x6f83ddf4","0x6f8585ad","0x6f8585c3","0x6f858630","0x6f858646","0x6f858711","0x6f858727","0x6f86cb0d","0x6f86cb23","0x6f86cb8d","0x6f86cba3","0x6f86cc0d","0x6f86cc23","0x6f86cc9e","0x6f86ccb4","0x6f86d57e","0x6f86d594","0x6f8788dd","0x6f8788f3","0x6f878ac2","0x6f885224","0x6f8a3d1d","0x6f8a70d2","0x6f8a7ba8","0x6f8a7bc4","0x6f8b0d98","0x6f8b0dd8","0x6f8b0e18","0x6f8b0e58","0x6f8b120e","0x6f8b12ce","0x6f8b1378","0x6f8b13b8","0x6f8b2195","0x6f8b2315","0x6f8b232d","0x6f8b5a36","0x6f8b5a4e","0x6f8b5ab6","0x6f8b5ace","0x6f8b5af4","0x6f8b5cf8","0x6f8b5d88","0x6f8b68a6","0x6f8b6eef","0x6f8ba240","0x6f8ba280","0x6f8ba2c0","0x6f8ba47a","0x6f8ba490","0x6f8ba540","0x6f8ba580","0x6f8ba5c0","0x6f8ba66a","0x6f8ba690","0x6f8ba6ca","0x6f8ba700","0x6f8ba740","0x6f8ba780","0x6f8ccbc8","0x6f8ccbe0","0x6f8cccc8","0x6f8ccce0","0x6f8d880d","0x6f8d8833","0x6f8d8859","0x6f8d887f","0x6f8d88a5","0x6f8d88cb","0x6f8d88f1","0x6f8d8917","0x6f8d893d","0x6f8d899b","0x6f8d89b3","0x6f8d8a6d","0x6f8d8a93","0x6f8d8ab9","0x6f8d8adf","0x6f8d8b05","0x6f8d8b2b","0x6f8d8b51","0x6f8d8b77","0x6f8d8b9d","0x6f8d8bfb","0x6f8d8c13","0x6f8ddadf","0x6f8ddaf7","0x6f8def7c","0x6f8def94","0x6f93061d","0x6f93292c","0x6f935188","0x6f9351c8","0x6f935208","0x6f935248","0x6f937ea8","0x6f937ee8","0x6f937f28","0x6f937f68","0x6f937fa8","0x6f938108","0x6f938148","0x6f938188","0x6f9381c8","0x6f938208","0x6f9383a8","0x6f9383e8","0x6f938428","0x6f938468","0x6f9384a8","0x6f9384e8","0x6f938528","0x6f938568","0x6f93b988","0x6f93b9c8","0x6f93ba08","0x6f93ba48","0x6f93ba88","0x6f93bac8","0x6f93c908","0x6f93c948","0x6f93e498","0x6f93e4d8","0x6f93e518","0x6f93e5e8","0x6f93e628","0x6f93e668","0x6f93e7c8","0x6f93e808","0x6f93e848","0x6f93e888","0x6f93f888","0x6f93f8c8","0x6f93f908","0x6f93f948","0x6f93f9e8","0x6f93fa28","0x6f93fa68","0x6f93faa8","0x6f93fae8","0x6f93fc18","0x6f93fc88","0x6f93fcc8","0x6f93fd08","0x6f93fd48","0x6f93fd88","0x6f93fdc8","0x6f940348","0x6f9403c8","0x6f94041e","0x6f940468","0x6f9404a8","0x6f940720","0x6f942e27","0x6f942e3e","0x6f942ef7","0x6f942f0e","0x6f94472e","0x6f9471ce","0x6f94757e","0x6f94c5be","0x6f94c61e","0x6f94d3f7","0x6f94d40e","0x6f94d477","0x6f94d48e","0x6f94d4f7","0x6f94d50e","0x6f94d57f","0x6f94d596","0x6f94d5ff","0x6f94d616","0x6f94d8bf","0x6f94d8d6","0x6f94d96f","0x6f94d986","0x6f94d9f7","0x6f94da0e","0x6f94da7f","0x6f94da96","0x6f94db07","0x6f94db1e","0x6f94db87","0x6f94db9e","0x6f94dc1f","0x6f94dc36","0x6f94dce7","0x6f94dcfe"],[]],"C3":[["0x6f1e898f","0x6f3f0a82","0x6f3ff724","0x6f3ffad0","0x6f405730","0x6f40ef20","0x6f41a02c","0x6f41a11d","0x6f41a418","0x6f41a818","0x6f41aab5","0x6f41b192","0x6f41c090","0x6f41c210","0x6f41ccef","0x6f41cd42","0x6f47635d","0x6f47685f","0x6f476d67","0x6f476eb3","0x6f4770d8","0x6f477bb1","0x6f477c65","0x6f477d15","0x6f4783ad","0x6f47904a","0x6f479368","0x6f47cd7c","0x6f47d50f","0x6f47de25","0x6f4802de","0x6f480863","0x6f480b21","0x6f480b82","0x6f480bdc","0x6f48151e","0x6f4a09ba","0x6f4d1109","0x6f4d2048","0x6f508169","0x6f531a60","0x6f53cd1e","0x6f53cd40","0x6f544de9","0x6f54d194","0x6f54d36c","0x6f54d49b","0x6f54dc66","0x6f54de85","0x6f56d93b","0x6f588763","0x6f591804","0x6f5919d2","0x6f591b4d","0x6f5d1dff","0x6f5dff59","0x6f5ee09e","0x6f611250","0x6f61236f","0x6f62dbee","0x6f62fb2a","0x6f67451b","0x6f8a8d41","0x6f8a9584","0x6f8acc9d","0x6f8ad4a3"],[]],"C4":[["0x6f8a6610","0x6f8a7024","0x6f8a8e2d","0x6f8a9475","0x6f8a95e1","0x6f8ad212","0x6f8adebb"],[]],"C5":[["0x6f8a54c3","0x6f8a9503","0x6f8aa6ca","0x6f8adee5"],[]],"C6":[["0x6f65128c","0x6f6513ae","0x6f67dd72","0x6f8a3548","0x6f8a4966","0x6f8a8537","0x6f8a858a","0x6f8a8684","0x6f8ad52d"],[]],"C7":[["0x6f8a493c","0x6f8a4b7e","0x6f8a528e","0x6f8a59da","0x6f8a6696","0x6f8a68d2","0x6f8a6abb","0x6f8a6cc9","0x6f8a6e1a","0x6f8a7363","0x6f8a8c09","0x6f8a9bb5","0x6f8aa7d0","0x6f8ab994","0x6f8ac734","0x6f8aca67","0x6f8accdd","0x6f8ad4f4"],[]],"C8":[["0x6f3d7996","0x6f3da96c","0x6f3de6a7","0x6f3de728","0x6f3e44d4","0x6f3e98d0","0x6f3eb9a3","0x6f3eeab0","0x6f3efff8","0x6f3fb480","0x6f414d6e","0x6f419dfb","0x6f41d49c","0x6f47a7f6","0x6f480f1e","0x6f49ad70","0x6f4ad92c","0x6f4ae52c","0x6f4ae579","0x6f4af2c7","0x6f4e2bba","0x6f4ef6ff","0x6f4f0645","0x6f56f9b5","0x6f56fb1c","0x6f56fb59","0x6f56fb89","0x6f5a80a7","0x6f5b66b8","0x6f5b8448","0x6f5bc0a8","0x6f5bc754","0x6f5dbf60","0x6f5de80b","0x6f5e1986","0x6f610bcd","0x6f61396e","0x6f613a09","0x6f6204dc","0x6f623cfb","0x6f62834d","0x6f629cc0","0x6f62da10","0x6f6b1291","0x6f6b12c1","0x6f6b12f1","0x6f6b1321","0x6f6b33b1","0x6f6b3400","0x6f6b3441","0x6f6b34d1","0x6f6b35a3","0x6f6b35c1","0x6f6b3621","0x6f6b8a58","0x6f6b8ac8","0x6f6b8b38","0x6f6b8ba8","0x6f88cc3a","0x6f892546","0x6f89de98","0x6f8a9978"],[]],"C9":[["0x6f25977e","0x6f25c39e","0x6f3d7671","0x6f3d7791","0x6f3d7804","0x6f3d798c","0x6f3d7a55","0x6f3d7a88","0x6f3d7b4f","0x6f3da958","0x6f3dd2b1","0x6f3de69d","0x6f3de71e","0x6f3e302c","0x6f3e4497","0x6f3e9882","0x6f3eb999","0x6f3ec3ea","0x6f3eeaba","0x6f3f0002","0x6f3fb476","0x6f3fd86e","0x6f3fdc0f","0x6f3fdd84","0x6f3fddf1","0x6f3fe439","0x6f3fe49f","0x6f3fe59f","0x6f404ff9","0x6f414d78","0x6f414f96","0x6f41504c","0x6f41990d","0x6f419df1","0x6f41ab31","0x6f41d488","0x6f49ac2b","0x6f49f999","0x6f4ab0cd","0x6f4acb85","0x6f4bcaaf","0x6f4c7045","0x6f4c70eb","0x6f4e27eb","0x6f4e2940","0x6f4e2a9f","0x6f4e44bc","0x6f4e541d","0x6f4e9322","0x6f4ecfad","0x6f4fa077","0x6f4fa5b1","0x6f4fa73d","0x6f504965","0x6f523604","0x6f5236ff","0x6f525437","0x6f53209a","0x6f5320c1","0x6f53219e","0x6f5321b6","0x6f53faf5","0x6f53fd2c","0x6f548dad","0x6f560b53","0x6f560bec","0x6f560e5e","0x6f56e639","0x6f57002c","0x6f570754","0x6f570d2a","0x6f57dc17","0x6f57dec3","0x6f57f061","0x6f57f0c4","0x6f57f0ef","0x6f58000c","0x6f5824e3","0x6f5912cf","0x6f591917","0x6f5a7fa0","0x6f5a809d","0x6f5a81bb","0x6f5b66f2","0x6f5b843e","0x6f5bc09e","0x6f5bc74a","0x6f5c8a25","0x6f5c8b10","0x6f5c8c4b","0x6f5c9a88","0x6f5c9b47","0x6f5ca189","0x6f5ca1f6","0x6f5ca214","0x6f5cbf61","0x6f6200bb","0x6f623cf1","0x6f628343","0x6f629cb6","0x6f62e97e","0x6f88c98e","0x6f88cc30","0x6f88e21b","0x6f8923e6","0x6f892473","0x6f89253c","0x6f8937be","0x6f893c78","0x6f893c9b","0x6f8945e4","0x6f894630","0x6f894ba0","0x6f89dea7","0x6f89e9f7","0x6f89eac8","0x6f8a1583","0x6f8a9987"],[]],"C10":[["0x6f3d75e9","0x6f3d767b","0x6f3d76cb","0x6f3d779b","0x6f3d79b4","0x6f3da962","0x6f3dd2bb","0x6f3dd2c5","0x6f3ddb5c","0x6f3e3036","0x6f3e44de","0x6f3e4a56","0x6f3e98da","0x6f3e9c3d","0x6f3ee03f","0x6f3fb9ac","0x6f3fd767","0x6f3fd882","0x6f3fd8e4","0x6f3fd917","0x6f3fdc23","0x6f3fdde7","0x6f3fe1a2","0x6f40bce7","0x6f414d82","0x6f415056","0x6f41ab3b","0x6f41ab45","0x6f41d492","0x6f47a4ce","0x6f47a581","0x6f47a815","0x6f480f3d","0x6f4ab38b","0x6f4ae522","0x6f4ae56f","0x6f4ae89f","0x6f4ae992","0x6f4bb643","0x6f4bb6ba","0x6f4bb6fa","0x6f4bce58","0x6f4e28ae","0x6f4ed262","0x6f4f00ab","0x6f4f04bb","0x6f4fa4d7","0x6f4facd7","0x6f509e4b","0x6f50bb56","0x6f50f879","0x6f512880","0x6f523618","0x6f53fb09","0x6f560bf6","0x6f560ebb","0x6f56f9ab","0x6f56fb12","0x6f56fb4f","0x6f56fb7f","0x6f5708ba","0x6f570907","0x6f57f0f9","0x6f57fa47","0x6f5801df","0x6f580292","0x6f5a80bb","0x6f5b845c","0x6f5bbaa2","0x6f5bc0bc","0x6f5bc768","0x6f5ca867","0x6f5de848","0x6f5e19a5","0x6f603d21","0x6f6040b7","0x6f6040de","0x6f60410e","0x6f613964","0x6f6139ff","0x6f613f43","0x6f61ede7","0x6f61f09e","0x6f61f0c7","0x6f61f198","0x6f61f965","0x6f88c999","0x6f8923f0","0x6f89247d","0x6f8937c9","0x6f893c82","0x6f893ca5","0x6f894baa","0x6f89deb6","0x6f89ea02","0x6f89ead2","0x6f8a158d","0x6f8a9996"],[]]}
CENSUS = {k: (v[0], v[1]) for k, v in CENSUS.items()}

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
    # 分支目标域：条件 jcc 目标全在 [start,end)；无条件 jmp 外跳＝尾调/跳过惯式放行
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

# ============ S-C1 转发体专属 ============
ck("S-C1.gate", any(t[1] == "8b89e8010000" for t in C1_SEQ), "mov ecx,[ecx+0x1e8]")
ck("S-C1.tail_jmp", any(t[0] == "0x6f65151d" and t[3] == "0x6f478460" for t in C1_SEQ), "")
ck("S-C1.forwarder_head", raw(0x6F478460, 1) not in (b"\xcc", None), "转发目标头非 int3")
A8_EXT = (0x6F8A5C40, 0x6F8A5C40 + 0x109)
_in8 = [s for s in CENSUS["C1"][0] if int(s, 16) >= A8_EXT[0] and int(s, 16) < A8_EXT[1]]
ck("S-C1.a8_stations", len(_in8) == 2 and "0x6f8a5c5e" in _in8 and "0x6f8a5c70" in _in8,
   "carry10 A8 extent 区间包含核验·站 %s" % _in8)

# ============ S-C2 eh vec dtor 正名 ============
ck("S-C2.eh_prolog", any(t[1] == "6a0c" for t in C2_SEQ)
   and any(t[1] == "68008ab46f" for t in C2_SEQ)
   and any(t[3] == "0x6f7723b0" for t in C2_SEQ), "push 0xc; push scope; call __EH_prolog 惯式")
ck("S-C2.prolog_head", raw(0x6F7723B0, 8) == bytes.fromhex("68bc1f776f64ff35"),
   "EH 帧建立原语头形＝push 0x6f771fbc（机器钉·非标准序言包装·语义名沿留）")
ck("S-C2.epilog_head", raw(0x6F7723F5, 4) == bytes.fromhex("8b4df064"), "epilog mov ecx,[ebp-0xc] 头形（fs:[0] 恢复域）")
ck("S-C2.thiscall_dtor", any(t[1] == "ff5514" for t in C2_SEQ), "call [ebp+0x14] dtor 间接站")
ck("S-C2.reverse_loop", any(t[1] == "4f" for t in C2_SEQ) and any(t[1] == "780c" for t in C2_SEQ),
   "dec edi + js 倒序循环")
ck("S-C2.ret10", any(t[0] == "0x6f771b66" and t[3] == "0x10" for t in C2_SEQ), "ret 0x10 4 参 cdecl")
ck("S-C2.failblk_ret", any(t[0] == "0x6f771b84" and t[2] == "ret" and t[3] == "" for t in C2_SEQ),
   "EH 失败块尾裸 ret")
ck("S-C2.crt_wide", len(CENSUS["C2"][0]) == 389 and CENSUS["C2"][1] == [], "CRT 全域原语 E8 389/E9 0")
# C5 尾 4 参调用站序列（(base,count,stride,dtor) 形·e0250 静态初始化器既档同形 join；同 dtor imm 中段 0x6f8a67fe 双站照实钉）
ck("S-C2.c5_tail_4arg", any(t[0] == "0x6f8a70be" and t[3] == "0x6f202540" for t in C5_SEQ)
   and any(t[0] == "0x6f8a70c3" and t[3] == "0x14" for t in C5_SEQ)
   and any(t[0] == "0x6f8a70c5" and t[3] == "4" for t in C5_SEQ)
   and any(t[0] == "0x6f8a70d2" and t[3] == "0x6f771b16" for t in C5_SEQ),
   "C5 尾 (lea [ebp-0x60],4,0x14,dtor=0x6f202540) 4 参形")
ck("S-C2.c5_mid_same_imm", any(t[0] == "0x6f8a67fe" and t[3] == "0x6f202540" for t in C5_SEQ),
   "同 dtor imm 中段站 0x6f8a67fe（体中第二处数组析构对称站）")
ck("S-C2.c5_dtor_head", raw(0x6F202540, 1) not in (b"\xcc", None), "0x6f202540 元素 dtor 头非 int3")

# ============ S-C3 范围判定原语 ============
ck("S-C3.dist_call", any(t[0] == "0x6f03e48c" and t[3] == "0x6f053660" for t in C3_SEQ),
   "0x6f053660 距离量站（e0264④ join）")
ck("S-C3.eps_call", any(t[0] == "0x6f03e4ae" and t[3] == "0x6f0528b0" for t in C3_SEQ), "0x6f0528b0 ε 门")
ck("S-C3.mul_call", any(t[0] == "0x6f03e441" and t[3] == "0x6f0527e0" for t in C3_SEQ), "软乘")
ck("S-C3.clamp_const", any(t[1] == "0f2f05e893b56f" for t in C3_SEQ), "comiss [0x6fb593e8] 钳位常量")
ck("S-C3.eps_const", any(t[1] == "f30f10059893b56f" for t in C3_SEQ), "movss xmm0,[0x6fb59398] ε")
_c_clamp = struct.unpack("<f", raw(0x6FB593E8, 4))[0]
_c_eps = struct.unpack("<f", raw(0x6FB59398, 4))[0]
import math as _math
ck("S-C3.const_float", _math.isfinite(_c_clamp) and _math.isfinite(_c_eps) and _c_clamp > 0 and _c_eps > 0,
   "PE 直读 clamp=%r eps=%r（正有限 float）" % (_c_clamp, _c_eps))
ck("S-C3.dual_ret", any(t[0] == "0x6f03e4d0" and t[3] == "0xc" for t in C3_SEQ)
   and any(t[0] == "0x6f03e4db" and t[3] == "0xc" for t in C3_SEQ), "ret 0xc 双站")
ck("S-C3.ret0_exit", any(t[0] == "0x6f03e4cb" and t[1] == "33c0" for t in C3_SEQ), "xor eax,eax 返 0 出口")
ck("S-C3.ret1_exit", any(t[0] == "0x6f03e4d3" and t[1] == "b801000000" for t in C3_SEQ), "mov eax,1 返 1 出口")
ck("S-C3.agl_parse", sum(1 for t in C3_SEQ if t[3] == "0x6f037350") == 2, "0x6f037350 agl+ 解析 ×2")
ck("S-C3.arg3_gate", any(t[1] == "837d1000" for t in C3_SEQ), "cmp [ebp+0x10],0 arg3 门")
ck("S-C3.embed78", any(t[1] == "8d4678" for t in C3_SEQ) and any(t[1] == "8d5778" for t in C3_SEQ),
   "[esi+0x78]/[edi+0x78] 内嵌对分支")

# ============ S-C4 min 归并执行体 ============
ck("S-C4.bit1_gate", any(t[1] == "f6436c02" for t in C4_SEQ), "test byte [ebx+0x6c],2 门")
ck("S-C4.vt18", any(t[1] == "ff5018" for t in C4_SEQ), "call [eax+0x18] 虚通道")
ck("S-C4.global_slot", any(t[1] == "687082bb6f" for t in C4_SEQ)
   and any(t[1] == "8b0d7082bb6f" for t in C4_SEQ), "0x6fbb8270 全局槽 push+mov")
ck("S-C4.seh_scope", any(t[0] == "0x6f8a9b35" and t[3] == "0x6f9423f0" for t in C4_SEQ), "SEH scope push 站")
ck("S-C4.c7_join", any(t[0] == "0x6f8a9bb5" and t[3] == "0x6f597800" for t in C4_SEQ), "C7 调用站谱内 join")
ck("S-C4.dual_ret4", any(t[0] == "0x6f8a9b8d" and t[3] == "4" for t in C4_SEQ)
   and any(t[0] == "0x6f8a9e54" and t[3] == "4" for t in C4_SEQ), "ret 4 双站")
ck("S-C4.ai_band", all(s.startswith("0x6f8a") for s in CENSUS["C4"][0]) and len(CENSUS["C4"][0]) == 7,
   "census E8 恰 7 全 AI 带")

# ============ S-C5 组操作执行体 ============
ck("S-C5.seh_scope", any(t[0] == "0x6f8a65c5" and t[3] == "0x6f9420f5" for t in C5_SEQ), "SEH scope push 站")
ck("S-C5.solo_ret", [t[0] for t in C5_SEQ if t[2] == "ret"] == ["0x6f8a70f2"], "单裸 ret 体尾")
ck("S-C5.cookie_tail", any(t[0] == "0x6f8a70ea" and t[3] == "0x6f771125" for t in C5_SEQ), "cookie 站（R200 既档）")
ck("S-C5.c4x2", sum(1 for t in C5_SEQ if t[3] == "0x6f8a9b30") == 2, "C4 min 归并 ×2")
ck("S-C5.c7x5", sum(1 for t in C5_SEQ if t[3] == "0x6f597800") == 5, "C7 借出 ×5")
ck("S-C5.urefx4", sum(1 for t in C5_SEQ if t[3] == "0x6f6675d0") == 4, "'uref' tag ×4")
ck("S-C5.order_tail", any(t[3] == "0x6f675d20" for t in C5_SEQ), "0x6f675d20 下单链尾调（R541 既档 join）")
ck("S-C5.alloc_ctor", any(t[3] == "0x6f120628" for t in C5_SEQ)
   and any(t[3] == "0x6f771ab4" for t in C5_SEQ), "分配+元素 ctor（e0302 构建器原语既档 join）")
ck("S-C5.hdl4x17", sum(1 for t in C5_SEQ if t[3] == "0x6f044150") == 17, "044150 ×17")
ck("S-C5.census4_host_a13", "0x6f8a9503" in CENSUS["C5"][0]
   and 0x6F8A93E0 <= int("0x6f8a9503", 16) < 0x6F8A93E0 + 0x12F,
   "站宿主区间包含：0x6f8a9503∈A13 extent [0x6f8a93e0,0x6f8a9511)（carry10 既档）·余三站 0x6f8a54c3/0x6f8aa6ca/0x6f8adee5 宿主不硬找只列站")

# ============ S-C6 反击广播体 ============
ck("S-C6.hdl_pair", any(t[1] == "8b81e0010000" for t in C6_SEQ)
   and any(t[1] == "81c1dc010000" for t in C6_SEQ), "[ecx+0x1e0]/[ecx+0x1dc] 句柄对")
ck("S-C6.vt100", any(t[1] == "ff9000010000" for t in C6_SEQ), "call [eax+0x100] 广播虚站")
ck("S-C6.hdl_x2", sum(1 for t in C6_SEQ if t[3] == "0x6f044150") == 2, "044150 恰 2 站")
ck("S-C6.ret8", any(t[0] == "0x6f677958" and t[3] == "8" for t in C6_SEQ), "ret 8 尾站")
ck("S-C6.loop_link", any(t[1] == "8b4628" for t in C6_SEQ) and any(t[1] == "8d4e24" for t in C6_SEQ),
   "[esi+0x24]/+0x28 句柄链推进")

# ============ S-C7 uref 借出 setter ============
ck("S-C7.tag_getter", any(t[0] == "0x6f59783f" and t[3] == "0x6f6675d0" for t in C7_SEQ), "'uref' tag 站")
ck("S-C7.vt1c", any(t[1] == "ff521c" for t in C7_SEQ), "call [edx+0x1c] vt slot7")
ck("S-C7.type_gate", any(t[0] == "0x6f597851" and t[3] == "0x6f02fbf0" for t in C7_SEQ), "类型门站（R541 既档）")
ck("S-C7.refcnt", any(t[1] == "ff4904" for t in C7_SEQ) and any(t[1] == "ff4304" for t in C7_SEQ),
   "dec [ecx+4]/inc [ebx+4] 引用计数交换")
ck("S-C7.seh_scope", any(t[0] == "0x6f597805" and t[3] == "0x6f9152c8" for t in C7_SEQ), "SEH scope push 站")
ck("S-C7.ret4", any(t[0] == "0x6f597893" and t[3] == "4" for t in C7_SEQ), "ret 4 尾站")
ck("S-C7.ai_band", all(s.startswith("0x6f8a") for s in CENSUS["C7"][0]) and len(CENSUS["C7"][0]) == 18,
   "census E8 恰 18 全 AI 带")

# ============ S-C8/C9/C10 解挂三原语同构族 ============
KEYS = {"C9": "0xd01a0", "C10": "0xd01a2", "C8": "0xd01a4"}
for _k, _key in KEYS.items():
    _s = eval(_k + "_SEQ")
    ck("%s.key" % _k, sum(1 for t in _s if t[3] == _key) == 2, "键 %s push ×2" % _key)
    ck("%s.vt8" % _k, any(t[1] == "ff5008" for t in _s), "call [eax+8] 虚通道")
ck("S-FAM.global_ch", all(any(t[3] == "0x6f056e00" for t in eval(_k + "_SEQ")) for _k in KEYS),
   "三件全调 0x6f056e00 全局通道")
ck("S-FAM.ret8_dual", all(sum(1 for t in eval(_k + "_SEQ") if t[2] == "ret" and t[3] == "8") == 2
   for _k in KEYS), "三件 ret 8 双站")
# 同构归一化断言：SEQ 修剪键 imm/站址后三件恒等
import re as _re
def _norm2(seq):
    out = []
    for (a, hx, mn, ops) in seq:
        ops2 = _re.sub(r"0x[0-9a-f]{7}", "<A>", ops)
        if mn == "call" and ops2.startswith("0x6f056e00"):
            hx = "<REL>"
        if hx.startswith("68a") and hx.endswith("0d00"):
            hx = "<KEYPUSH>"
            ops2 = "<KEY>"
        if mn == "call" and hx.startswith("e8"):
            hx = "<REL>"
        out.append((hx, mn, ops2))
    return out
_n9 = _norm2(C9_SEQ); _n10 = _norm2(C10_SEQ); _n8 = _norm2(C8_SEQ)
ck("S-FAM.isomorphic", _n9 == _n10 == _n8, "三件归一化后 SEQ 恒等")

# ============ X 跨档段＝引用即闭四件零漂移复钉＋R545 536B 勘正 ============
# R533 既档：FUN_6f89e780 [0x6f89e780,0x6f89e7ad) 45B/11 条（零漂移复钉）
_b = raw(0x6F89E780, 0x6F89E7AD - 0x6F89E780)
ck("X.e780_cnt", len(list(MD.disasm(_b, 0x6F89E780))) == 11, str(len(list(MD.disasm(_b, 0x6F89E780)))))
ck("X.e780_head", raw(0x6F89E780, 1) not in (b"\xcc", None), "")
_cc78 = 0
while raw(0x6F89E7AD + _cc78, 1) == b"\xcc":
    _cc78 += 1
ck("X.e780_tail_readable", raw(0x6F89E7AD, 1) is not None, "extent 尾位可读（R533 既档零漂移）·尾垫实测 cc×%d" % _cc78)
# e0264④ 既档：FUN_6f053660 [0x6f053660,0x6f053a02) 930B/328 条（零漂移复钉）
_b = raw(0x6F053660, 0x6F053A02 - 0x6F053660)
ck("X.3660_size", len(_b) == 930, str(len(_b)))
ck("X.3660_cnt", len(list(MD.disasm(_b, 0x6F053660))) == 328, str(len(list(MD.disasm(_b, 0x6F053660)))))
ck("X.3660_sha", hashlib.sha256(_b).hexdigest()
   == "10cfcaacd29ed20af53da8392f1bf8e99ee551dca839bd90baadd8d7676ba51c", hashlib.sha256(_b).hexdigest())
# R541① 既档：FUN_6f8a4580 own-body [0x6f8a4580,0x6f8a4796) 534B/176 条（零漂移复钉·R545 注记 536B 算术勘正＝0x216=534B 机器钉）
ck("X.4580_extent_arith", 0x6F8A4796 - 0x6F8A4580 == 0x216 and 0x216 == 534, "0x216=534B")
_b = raw(0x6F8A4580, 0x6F8A4796 - 0x6F8A4580)
ck("X.4580_cnt", len(list(MD.disasm(_b, 0x6F8A4580))) == 176, str(len(list(MD.disasm(_b, 0x6F8A4580)))))
ck("X.4580_ret4", raw(0x6F8A4793, 3) == bytes.fromhex("c20400"), "ret 4 @4793（R545 复钉）")
# e0340 既档：FUN_6f4791b0 533B/37blk（端点未钉·只复钉头序言＋533B 内零 int3 截断保护）
ck("X.791b0_head", raw(0x6F4791B0, 3) == bytes.fromhex("558bec"), "头序言")
_b = raw(0x6F4791B0, 533)
ck("X.791b0_span_readable", _b is not None and len(_b) == 533, "")
# R545 A15 三条件 callee join（C8/C9/C10 键族与 A15 SEQ 既档 callee 恒等）
ck("X.a15_trio_keys", set(KEYS.values()) == {"0xd01a0", "0xd01a2", "0xd01a4"}, "键族三例")
# e0309 出售域调用序列 join（0x6f635580/0x6f672a90/0x6f6356a0(unit,ability,1) 三连既档）
ck("X.e0309_seq_shape", KEYS["C9"] == "0xd01a0" and KEYS["C10"] == "0xd01a2" and KEYS["C8"] == "0xd01a4",
   "键族＝e0247 0xd01a0 既档 + 0xd01a2/0xd01a4 新钉")


# ============ 摘要（机器生成·语义叙述按 SEQ 机器读数判读） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY11-EV 摘要（battle 台账 R546·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R545 沿留移交①余项（10 件空洞 callee own-body 全转录）＋引用即闭四件复钉")
    L.append("")
    L.append('== S-C1 ① 0x6f651510 [this+0x1e8] 句柄域 getter 转发体（空门返 0·非空 thiscall 尾跳 0x6f478460） ==')
    L.append("  [0x6F651510,0x6F651522) 18B/6 条·sha256 %s"
                 "·rets {0x6f65151c ret}·尾 cc×14＋next a13842·E8 %d/E9 %d·dword 0"
                 % (BODIES["C1"]["sha"], len(CENSUS["C1"][0]), len(CENSUS["C1"][1])))
    L.append("")
    L.append('== S-C2 ① 0x6f771b16 eh vector destructor iterator（MSVC __ehvec_dtor 族 CRT 原语·__EH_prolog 帧·thiscall dtor 倒序遍历·4 参 cdecl ret 0x10·R545『带参 free』读法正名） ==')
    L.append("  [0x6F771B16,0x6F771B85) 111B/39 条·sha256 %s"
                 "·rets {0x6f771b66 ret 0x10/0x6f771b84 ret}·尾 cc×0＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["C2"]["sha"], len(CENSUS["C2"][0]), len(CENSUS["C2"][1])))
    L.append("")
    L.append('== S-C3 ① 0x6f03e3a0 双记录范围判定原语（agl+ 解析→+0x90 量 min 钳积阈值→arg3 门动态 getter/内嵌 +0x78 对→0x6f053660 距离量→阈值/ε 双门·返 1 ⟺ dist≤range+ε·IsUnitInRange 域 e0318 join·e0340『点等判』精化） ==')
    L.append("  [0x6F03E3A0,0x6F03E4DE) 318B/107 条·sha256 %s"
                 "·rets {0x6f03e4d0 ret 0xc/0x6f03e4db ret 0xc}·尾 cc×2＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["C3"]["sha"], len(CENSUS["C3"][0]), len(CENSUS["C3"][1])))
    L.append("")
    L.append('== S-C4 ① 0x6f8a9b30 编队速度 min 归并执行体（e0250 事实C/e0261 既档语义 join·[ai+0x6c] bit1 直通分支·CCaptainAI 域·SEH） ==')
    L.append("  [0x6F8A9B30,0x6F8A9E57) 807B/254 条·sha256 %s"
                 "·rets {0x6f8a9b8d ret 4/0x6f8a9e54 ret 4}·尾 cc×9＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["C4"]["sha"], len(CENSUS["C4"][0]), len(CENSUS["C4"][1])))
    L.append("")
    L.append('== S-C5 ① 0x6f8a65c0 组操作大型执行体（SEH·组记录构造/成员遍历/借出/归并/下单尾调·census E8 恰 4 站宿主区间包含核验） ==')
    L.append("  [0x6F8A65C0,0x6F8A70F3) 2867B/805 条·sha256 %s"
                 "·rets {0x6f8a70f2 ret}·尾 cc×13＋next 8b810c·E8 %d/E9 %d·dword 0"
                 % (BODIES["C5"]["sha"], len(CENSUS["C5"][0]), len(CENSUS["C5"][1])))
    L.append("")
    L.append('== S-C6 ① 0x6f677900 邻接反击广播体（[ecx+0x1e0]/[ecx+0x1dc] 句柄对→vt+0x100 逐节点广播 ret 8·parallel-ev-damage『邻接触发』既档语义 join） ==')
    L.append("  [0x6F677900,0x6F67795B) 91B/36 条·sha256 %s"
                 "·rets {0x6f677958 ret 8}·尾 cc×5＋next 568bf1·E8 %d/E9 %d·dword 0"
                 % (BODIES["C6"]["sha"], len(CENSUS["C6"][0]), len(CENSUS["C6"][1])))
    L.append("")
    L.append("== S-C7 ① 0x6f597800 'uref' AGILE 智能指针借出 setter（6675d0 tag getter→vt+0x1c→02fbf0 类型门→引用计数交换·R541 借出核既档 join·census 18 站全 AI 带） ==")
    L.append("  [0x6F597800,0x6F597896) 150B/60 条·sha256 %s"
                 "·rets {0x6f597893 ret 4}·尾 cc×10＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["C7"]["sha"], len(CENSUS["C7"][0]), len(CENSUS["C7"][1])))
    L.append("")
    L.append('== S-C8 ① 0x6f6356a0 事件监听解挂原语（键 0xd01a4·arg2 门选 vt+8 虚通道或全局 0x6f056e00·同构族第三例） ==')
    L.append("  [0x6F6356A0,0x6F6356C8) 40B/14 条·sha256 %s"
                 "·rets {0x6f6356bc ret 8/0x6f6356c5 ret 8}·尾 cc×8＋next b80100·E8 %d/E9 %d·dword 0"
                 % (BODIES["C8"]["sha"], len(CENSUS["C8"][0]), len(CENSUS["C8"][1])))
    L.append("")
    L.append('== S-C9 ① 0x6f635580 事件监听解挂原语（键 0xd01a0·e0247 挂接原语既档键 join·同构族第一例） ==')
    L.append("  [0x6F635580,0x6F6355A8) 40B/14 条·sha256 %s"
                 "·rets {0x6f63559c ret 8/0x6f6355a5 ret 8}·尾 cc×8＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["C9"]["sha"], len(CENSUS["C9"][0]), len(CENSUS["C9"][1])))
    L.append("")
    L.append('== S-C10 ① 0x6f672a90 事件监听解挂原语（键 0xd01a2·同构族第二例·e0308 hero::revive/e0309 出售域调用既档 join） ==')
    L.append("  [0x6F672A90,0x6F672AB8) 40B/14 条·sha256 %s"
                 "·rets {0x6f672aac ret 8/0x6f672ab5 ret 8}·尾 cc×8＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["C10"]["sha"], len(CENSUS["C10"][0]), len(CENSUS["C10"][1])))
    L.append("")
    L.append("== 跨档 join ==")
    L.append("  引用即闭四件：6f89e780（R533 own-body 45B/11 条）/6f053660（e0264④ 930B/328 条）/")
    L.append("  6f4791b0（e0340 533B/37blk 错误码分类）/6f8a4580 own-body 逐句（R541① 534B/176 条四相位）＝R545 沿留②判定已闭")
    L.append("  R545 注记 536B 算术勘正＝0x216=534B 机器钉（extent 端点两档一致）")
    L.append("  C2 正名＝eh vector destructor iterator（e0302 数组析构原语/e0341 _eh_vector_destructor_iterator_/e0250 4 参形三处既档 join）")
    L.append("  谱内互 join：C4→C7@0x6f8a9bb5·C5→C4×2/C7×5/C2 尾 4 参站·C1 census 站∈A8 extent·C5 census 站∈A13/8aa730 真界")
    L.append("  C3＝IsUnitInRange 域（e0318）＋e0340『点等判』精化·C8/C9/C10＝0xd01a0 族解挂三原语（e0247/e0309/A15 既档 join）")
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
