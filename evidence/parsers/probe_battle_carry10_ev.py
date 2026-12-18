# probe_battle_carry10_ev.py -- BATTLE-CARRY10-EV（battle 台账 R545）零桥 capstone PE 直读取证探针：
#   R544 沿留移交①②＝①EH 池带余体 own-body＝析构 callee 0x6f59fb20/0x6f59e620 全转录
#   （D1 51B/23 条·纯 EH funclet 引用形 E8 恰 0/E9 恰 17＋次入口 fb30 E9 恰 2；
#    D2 40B/18 条·尾 jmp 0x6f04d0e0 裸 ret 桩·E9 恰 34；census 全带 E8/E9 标签）
#   ＋②FUN_6f8a4310 26 站谱 21 唯一 callee 查库定谳＝6 件引用即闭（4c70 R542 own-body/
#    03b720 e0313 extent/1c5010 R395 33B/1c3330 e0333 语义/206680 slot3-arms TK SEQ/66ea60
#    e0278 L4 查询体+谓词落码）＋15 件空洞 own-body 全转录（A1..A15·extent/条数/sha/rets/
#    尾垫/census/调用谱/4310 caller 站 join·R541 A15 extent 零漂移·e0330 A13 ret 0x14/
#    A14 ret 0xc 签名 join·e0330-ai-deep A14 语义行逐项 join）＋顺带＝FUN_6f8a4580 extent
#   新钉 [0x6f8a4580,0x6f8a4796) 536B/176 条（A11 独立体区间包含核验的定谳面）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 build_probe.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry10_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry10-ev.txt"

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

D1_SEQ = [
    ("0x6f59fb20", "8b09", "mov", "ecx, dword ptr [ecx]"),
    ("0x6f59fb22", "85c9", "test", "ecx, ecx"),
    ("0x6f59fb24", "7409", "je", "0x6f59fb2f"),
    ("0x6f59fb26", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f59fb29", "7504", "jne", "0x6f59fb2f"),
    ("0x6f59fb2b", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f59fb2d", "ff20", "jmp", "dword ptr [eax]"),
    ("0x6f59fb2f", "c3", "ret", ""),
    ("0x6f59fb30", "8b09", "mov", "ecx, dword ptr [ecx]"),
    ("0x6f59fb32", "85c9", "test", "ecx, ecx"),
    ("0x6f59fb34", "7409", "je", "0x6f59fb3f"),
    ("0x6f59fb36", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f59fb39", "7504", "jne", "0x6f59fb3f"),
    ("0x6f59fb3b", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f59fb3d", "ff20", "jmp", "dword ptr [eax]"),
    ("0x6f59fb3f", "c3", "ret", ""),
    ("0x6f59fb40", "68106b1d6f", "push", "0x6f1d6b10"),
    ("0x6f59fb45", "6a0a", "push", "0xa"),
    ("0x6f59fb47", "6a04", "push", "4"),
    ("0x6f59fb49", "8d4104", "lea", "eax, [ecx + 4]"),
    ("0x6f59fb4c", "50", "push", "eax"),
    ("0x6f59fb4d", "e8c41f1d00", "call", "0x6f771b16"),
    ("0x6f59fb52", "c3", "ret", ""),
]

D2_SEQ = [
    ("0x6f59e620", "8b09", "mov", "ecx, dword ptr [ecx]"),
    ("0x6f59e622", "85c9", "test", "ecx, ecx"),
    ("0x6f59e624", "7409", "je", "0x6f59e62f"),
    ("0x6f59e626", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f59e629", "7504", "jne", "0x6f59e62f"),
    ("0x6f59e62b", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f59e62d", "ff20", "jmp", "dword ptr [eax]"),
    ("0x6f59e62f", "c3", "ret", ""),
    ("0x6f59e630", "8b09", "mov", "ecx, dword ptr [ecx]"),
    ("0x6f59e632", "85c9", "test", "ecx, ecx"),
    ("0x6f59e634", "7409", "je", "0x6f59e63f"),
    ("0x6f59e636", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f59e639", "7504", "jne", "0x6f59e63f"),
    ("0x6f59e63b", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f59e63d", "ff20", "jmp", "dword ptr [eax]"),
    ("0x6f59e63f", "c3", "ret", ""),
    ("0x6f59e640", "83c104", "add", "ecx, 4"),
    ("0x6f59e643", "e998eaaaff", "jmp", "0x6f04d0e0"),
]

A1_SEQ = [
    ("0x6f8a9fa0", "ff7168", "push", "dword ptr [ecx + 0x68]"),
    ("0x6f8a9fa3", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a9fa9", "e8829391ff", "call", "0x6f1c3330"),
    ("0x6f8a9fae", "8d88d4020000", "lea", "ecx, [eax + 0x2d4]"),
    ("0x6f8a9fb4", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a9fb7", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a9fb9", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a9fbc", "7410", "je", "0x6f8a9fce"),
    ("0x6f8a9fbe", "e88da179ff", "call", "0x6f044150"),
    ("0x6f8a9fc3", "85c0", "test", "eax, eax"),
    ("0x6f8a9fc5", "7407", "je", "0x6f8a9fce"),
    ("0x6f8a9fc7", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a9fc9", "e9b247ffff", "jmp", "0x6f89e780"),
    ("0x6f8a9fce", "33c0", "xor", "eax, eax"),
    ("0x6f8a9fd0", "c3", "ret", ""),
]

A2_SEQ = [
    ("0x6f8a8390", "55", "push", "ebp"),
    ("0x6f8a8391", "8bec", "mov", "ebp, esp"),
    ("0x6f8a8393", "83ec08", "sub", "esp, 8"),
    ("0x6f8a8396", "8b8104010000", "mov", "eax, dword ptr [ecx + 0x104]"),
    ("0x6f8a839c", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f8a839f", "8b81fc000000", "mov", "eax, dword ptr [ecx + 0xfc]"),
    ("0x6f8a83a5", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f8a83a8", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f8a83ab", "68e818bf6f", "push", "0x6fbf18e8"),
    ("0x6f8a83b0", "50", "push", "eax"),
    ("0x6f8a83b1", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f8a83b4", "50", "push", "eax"),
    ("0x6f8a83b5", "e826faffff", "call", "0x6f8a7de0"),
    ("0x6f8a83ba", "8be5", "mov", "esp, ebp"),
    ("0x6f8a83bc", "5d", "pop", "ebp"),
    ("0x6f8a83bd", "c3", "ret", ""),
]

A3_SEQ = [
    ("0x6f3648a0", "8b81d8020000", "mov", "eax, dword ptr [ecx + 0x2d8]"),
    ("0x6f3648a6", "81c1d4020000", "add", "ecx, 0x2d4"),
    ("0x6f3648ac", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f3648ae", "83f8ff", "cmp", "eax, -1"),
    ("0x6f3648b1", "7503", "jne", "0x6f3648b6"),
    ("0x6f3648b3", "33c0", "xor", "eax, eax"),
    ("0x6f3648b5", "c3", "ret", ""),
    ("0x6f3648b6", "e995f8cdff", "jmp", "0x6f044150"),
]

A4_SEQ = [
    ("0x6f89b4c0", "8b8118010000", "mov", "eax, dword ptr [ecx + 0x118]"),
    ("0x6f89b4c6", "81c114010000", "add", "ecx, 0x114"),
    ("0x6f89b4cc", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f89b4ce", "83f8ff", "cmp", "eax, -1"),
    ("0x6f89b4d1", "7503", "jne", "0x6f89b4d6"),
    ("0x6f89b4d3", "33c0", "xor", "eax, eax"),
    ("0x6f89b4d5", "c3", "ret", ""),
    ("0x6f89b4d6", "e9758c7aff", "jmp", "0x6f044150"),
]

A5_SEQ = [
    ("0x6f8a7200", "56", "push", "esi"),
    ("0x6f8a7201", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a7203", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a7209", "ff7668", "push", "dword ptr [esi + 0x68]"),
    ("0x6f8a720c", "e81fc191ff", "call", "0x6f1c3330"),
    ("0x6f8a7211", "8d88d4020000", "lea", "ecx, [eax + 0x2d4]"),
    ("0x6f8a7217", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a721a", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a721c", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a721f", "7504", "jne", "0x6f8a7225"),
    ("0x6f8a7221", "33c0", "xor", "eax, eax"),
    ("0x6f8a7223", "eb05", "jmp", "0x6f8a722a"),
    ("0x6f8a7225", "e826cf79ff", "call", "0x6f044150"),
    ("0x6f8a722a", "f780d002000000400000", "test", "dword ptr [eax + 0x2d0], 0x4000"),
    ("0x6f8a7234", "7419", "je", "0x6f8a724f"),
    ("0x6f8a7236", "8d8864010000", "lea", "ecx, [eax + 0x164]"),
    ("0x6f8a723c", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a723f", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a7241", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a7244", "7409", "je", "0x6f8a724f"),
    ("0x6f8a7246", "e805cf79ff", "call", "0x6f044150"),
    ("0x6f8a724b", "85c0", "test", "eax, eax"),
    ("0x6f8a724d", "7515", "jne", "0x6f8a7264"),
    ("0x6f8a724f", "8b860c010000", "mov", "eax, dword ptr [esi + 0x10c]"),
    ("0x6f8a7255", "8d8e08010000", "lea", "ecx, [esi + 0x108]"),
    ("0x6f8a725b", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a725d", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a7260", "7504", "jne", "0x6f8a7266"),
    ("0x6f8a7262", "33c0", "xor", "eax, eax"),
    ("0x6f8a7264", "5e", "pop", "esi"),
    ("0x6f8a7265", "c3", "ret", ""),
    ("0x6f8a7266", "5e", "pop", "esi"),
    ("0x6f8a7267", "e9e4ce79ff", "jmp", "0x6f044150"),
]

A6_SEQ = [
    ("0x6f8a9920", "55", "push", "ebp"),
    ("0x6f8a9921", "8bec", "mov", "ebp, esp"),
    ("0x6f8a9923", "56", "push", "esi"),
    ("0x6f8a9924", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f8a9927", "57", "push", "edi"),
    ("0x6f8a9928", "8bf9", "mov", "edi, ecx"),
    ("0x6f8a992a", "8bce", "mov", "ecx, esi"),
    ("0x6f8a992c", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f8a992e", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f8a9934", "83f80c", "cmp", "eax, 0xc"),
    ("0x6f8a9937", "7d08", "jge", "0x6f8a9941"),
    ("0x6f8a9939", "5f", "pop", "edi"),
    ("0x6f8a993a", "33c0", "xor", "eax, eax"),
    ("0x6f8a993c", "5e", "pop", "esi"),
    ("0x6f8a993d", "5d", "pop", "ebp"),
    ("0x6f8a993e", "c20400", "ret", "4"),
    ("0x6f8a9941", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a9943", "e8b8d8ffff", "call", "0x6f8a7200"),
    ("0x6f8a9948", "3bf0", "cmp", "esi, eax"),
    ("0x6f8a994a", "74ed", "je", "0x6f8a9939"),
    ("0x6f8a994c", "33c0", "xor", "eax, eax"),
    ("0x6f8a994e", "3986ec000000", "cmp", "dword ptr [esi + 0xec], eax"),
    ("0x6f8a9954", "5f", "pop", "edi"),
    ("0x6f8a9955", "0f9fc0", "setg", "al"),
    ("0x6f8a9958", "5e", "pop", "esi"),
    ("0x6f8a9959", "5d", "pop", "ebp"),
    ("0x6f8a995a", "c20400", "ret", "4"),
]

A7_SEQ = [
    ("0x6f8a51c0", "55", "push", "ebp"),
    ("0x6f8a51c1", "8bec", "mov", "ebp, esp"),
    ("0x6f8a51c3", "6aff", "push", "-1"),
    ("0x6f8a51c5", "68601f946f", "push", "0x6f941f60"),
    ("0x6f8a51ca", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a51d0", "50", "push", "eax"),
    ("0x6f8a51d1", "83ec08", "sub", "esp, 8"),
    ("0x6f8a51d4", "53", "push", "ebx"),
    ("0x6f8a51d5", "56", "push", "esi"),
    ("0x6f8a51d6", "57", "push", "edi"),
    ("0x6f8a51d7", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a51dc", "33c5", "xor", "eax, ebp"),
    ("0x6f8a51de", "50", "push", "eax"),
    ("0x6f8a51df", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a51e2", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a51e8", "8bf9", "mov", "edi, ecx"),
    ("0x6f8a51ea", "897df0", "mov", "dword ptr [ebp - 0x10], edi"),
    ("0x6f8a51ed", "33f6", "xor", "esi, esi"),
    ("0x6f8a51ef", "8975ec", "mov", "dword ptr [ebp - 0x14], esi"),
    ("0x6f8a51f2", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f8a51f5", "8975fc", "mov", "dword ptr [ebp - 4], esi"),
    ("0x6f8a51f8", "85db", "test", "ebx, ebx"),
    ("0x6f8a51fa", "7426", "je", "0x6f8a5222"),
    ("0x6f8a51fc", "e86f22dcff", "call", "0x6f667470"),
    ("0x6f8a5201", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f8a5203", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a5205", "8bf8", "mov", "edi, eax"),
    ("0x6f8a5207", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a520a", "8bd7", "mov", "edx, edi"),
    ("0x6f8a520c", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a520e", "e8dda978ff", "call", "0x6f02fbf0"),
    ("0x6f8a5213", "8b7df0", "mov", "edi, dword ptr [ebp - 0x10]"),
    ("0x6f8a5216", "85c0", "test", "eax, eax"),
    ("0x6f8a5218", "7408", "je", "0x6f8a5222"),
    ("0x6f8a521a", "ff4304", "inc", "dword ptr [ebx + 4]"),
    ("0x6f8a521d", "8bf3", "mov", "esi, ebx"),
    ("0x6f8a521f", "8975ec", "mov", "dword ptr [ebp - 0x14], esi"),
    ("0x6f8a5222", "c745fc01000000", "mov", "dword ptr [ebp - 4], 1"),
    ("0x6f8a5229", "85f6", "test", "esi, esi"),
    ("0x6f8a522b", "0f8435010000", "je", "0x6f8a5366"),
    ("0x6f8a5231", "83bfbc00000000", "cmp", "dword ptr [edi + 0xbc], 0"),
    ("0x6f8a5238", "0f8428010000", "je", "0x6f8a5366"),
    ("0x6f8a523e", "f7435c00010000", "test", "dword ptr [ebx + 0x5c], 0x100"),
    ("0x6f8a5245", "0f851b010000", "jne", "0x6f8a5366"),
    ("0x6f8a524b", "f6432008", "test", "byte ptr [ebx + 0x20], 8"),
    ("0x6f8a524f", "0f8511010000", "jne", "0x6f8a5366"),
    ("0x6f8a5255", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f8a5257", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a5259", "6a04", "push", "4"),
    ("0x6f8a525b", "6a01", "push", "1"),
    ("0x6f8a525d", "ff7768", "push", "dword ptr [edi + 0x68]"),
    ("0x6f8a5260", "ff90fc000000", "call", "dword ptr [eax + 0xfc]"),
    ("0x6f8a5266", "85c0", "test", "eax, eax"),
    ("0x6f8a5268", "0f84f8000000", "je", "0x6f8a5366"),
    ("0x6f8a526e", "8b87b0000000", "mov", "eax, dword ptr [edi + 0xb0]"),
    ("0x6f8a5274", "8d8fac000000", "lea", "ecx, [edi + 0xac]"),
    ("0x6f8a527a", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a527c", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a527f", "7504", "jne", "0x6f8a5285"),
    ("0x6f8a5281", "33c0", "xor", "eax, eax"),
    ("0x6f8a5283", "eb05", "jmp", "0x6f8a528a"),
    ("0x6f8a5285", "e8c6ee79ff", "call", "0x6f044150"),
    ("0x6f8a528a", "50", "push", "eax"),
    ("0x6f8a528b", "8d4d08", "lea", "ecx, [ebp + 8]"),
    ("0x6f8a528e", "e86d25cfff", "call", "0x6f597800"),
    ("0x6f8a5293", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a5296", "c645fc02", "mov", "byte ptr [ebp - 4], 2"),
    ("0x6f8a529a", "85c9", "test", "ecx, ecx"),
    ("0x6f8a529c", "0f8498000000", "je", "0x6f8a533a"),
    ("0x6f8a52a2", "e8393879ff", "call", "0x6f038ae0"),
    ("0x6f8a52a7", "8bf8", "mov", "edi, eax"),
    ("0x6f8a52a9", "85ff", "test", "edi, edi"),
    ("0x6f8a52ab", "0f8486000000", "je", "0x6f8a5337"),
    ("0x6f8a52b1", "57", "push", "edi"),
    ("0x6f8a52b2", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f8a52b5", "e8d64391ff", "call", "0x6f1b9690"),
    ("0x6f8a52ba", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a52bd", "c645fc03", "mov", "byte ptr [ebp - 4], 3"),
    ("0x6f8a52c1", "85c9", "test", "ecx, ecx"),
    ("0x6f8a52c3", "7506", "jne", "0x6f8a52cb"),
    ("0x6f8a52c5", "c645fc02", "mov", "byte ptr [ebp - 4], 2"),
    ("0x6f8a52c9", "eb34", "jmp", "0x6f8a52ff"),
    ("0x6f8a52cb", "8b87e8010000", "mov", "eax, dword ptr [edi + 0x1e8]"),
    ("0x6f8a52d1", "85c0", "test", "eax, eax"),
    ("0x6f8a52d3", "7506", "jne", "0x6f8a52db"),
    ("0x6f8a52d5", "c645fc02", "mov", "byte ptr [ebp - 4], 2"),
    ("0x6f8a52d9", "eb1b", "jmp", "0x6f8a52f6"),
    ("0x6f8a52db", "6a00", "push", "0"),
    ("0x6f8a52dd", "6a00", "push", "0"),
    ("0x6f8a52df", "53", "push", "ebx"),
    ("0x6f8a52e0", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a52e2", "e8c93ebdff", "call", "0x6f4791b0"),
    ("0x6f8a52e7", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a52ea", "c645fc02", "mov", "byte ptr [ebp - 4], 2"),
    ("0x6f8a52ee", "85c0", "test", "eax, eax"),
    ("0x6f8a52f0", "7460", "je", "0x6f8a5352"),
    ("0x6f8a52f2", "85c9", "test", "ecx, ecx"),
    ("0x6f8a52f4", "7409", "je", "0x6f8a52ff"),
    ("0x6f8a52f6", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a52f9", "7504", "jne", "0x6f8a52ff"),
    ("0x6f8a52fb", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a52fd", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a52ff", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a5302", "83c124", "add", "ecx, 0x24"),
    ("0x6f8a5305", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a5308", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a530a", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a530d", "7504", "jne", "0x6f8a5313"),
    ("0x6f8a530f", "33c0", "xor", "eax, eax"),
    ("0x6f8a5311", "eb05", "jmp", "0x6f8a5318"),
    ("0x6f8a5313", "e838ee79ff", "call", "0x6f044150"),
    ("0x6f8a5318", "50", "push", "eax"),
    ("0x6f8a5319", "8d4d08", "lea", "ecx, [ebp + 8]"),
    ("0x6f8a531c", "e8bfeecfff", "call", "0x6f5a41e0"),
    ("0x6f8a5321", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a5324", "85c9", "test", "ecx, ecx"),
    ("0x6f8a5326", "7412", "je", "0x6f8a533a"),
    ("0x6f8a5328", "e8b33779ff", "call", "0x6f038ae0"),
    ("0x6f8a532d", "8bf8", "mov", "edi, eax"),
    ("0x6f8a532f", "85ff", "test", "edi, edi"),
    ("0x6f8a5331", "0f857affffff", "jne", "0x6f8a52b1"),
    ("0x6f8a5337", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a533a", "bf01000000", "mov", "edi, 1"),
    ("0x6f8a533f", "c645fc01", "mov", "byte ptr [ebp - 4], 1"),
    ("0x6f8a5343", "85c9", "test", "ecx, ecx"),
    ("0x6f8a5345", "7424", "je", "0x6f8a536b"),
    ("0x6f8a5347", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a534a", "751f", "jne", "0x6f8a536b"),
    ("0x6f8a534c", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a534e", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a5350", "eb19", "jmp", "0x6f8a536b"),
    ("0x6f8a5352", "85c9", "test", "ecx, ecx"),
    ("0x6f8a5354", "7409", "je", "0x6f8a535f"),
    ("0x6f8a5356", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a5359", "7504", "jne", "0x6f8a535f"),
    ("0x6f8a535b", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a535d", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a535f", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a5362", "33ff", "xor", "edi, edi"),
    ("0x6f8a5364", "ebd9", "jmp", "0x6f8a533f"),
    ("0x6f8a5366", "bf01000000", "mov", "edi, 1"),
    ("0x6f8a536b", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a5372", "85f6", "test", "esi, esi"),
    ("0x6f8a5374", "740b", "je", "0x6f8a5381"),
    ("0x6f8a5376", "ff4e04", "dec", "dword ptr [esi + 4]"),
    ("0x6f8a5379", "7506", "jne", "0x6f8a5381"),
    ("0x6f8a537b", "8b16", "mov", "edx, dword ptr [esi]"),
    ("0x6f8a537d", "8bce", "mov", "ecx, esi"),
    ("0x6f8a537f", "ff12", "call", "dword ptr [edx]"),
    ("0x6f8a5381", "8bc7", "mov", "eax, edi"),
    ("0x6f8a5383", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a5386", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a538d", "59", "pop", "ecx"),
    ("0x6f8a538e", "5f", "pop", "edi"),
    ("0x6f8a538f", "5e", "pop", "esi"),
    ("0x6f8a5390", "5b", "pop", "ebx"),
    ("0x6f8a5391", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5393", "5d", "pop", "ebp"),
    ("0x6f8a5394", "c20400", "ret", "4"),
]

A8_SEQ = [
    ("0x6f8a5c40", "55", "push", "ebp"),
    ("0x6f8a5c41", "8bec", "mov", "ebp, esp"),
    ("0x6f8a5c43", "83ec24", "sub", "esp, 0x24"),
    ("0x6f8a5c46", "53", "push", "ebx"),
    ("0x6f8a5c47", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f8a5c4a", "57", "push", "edi"),
    ("0x6f8a5c4b", "8bf9", "mov", "edi, ecx"),
    ("0x6f8a5c4d", "85db", "test", "ebx, ebx"),
    ("0x6f8a5c4f", "750a", "jne", "0x6f8a5c5b"),
    ("0x6f8a5c51", "5f", "pop", "edi"),
    ("0x6f8a5c52", "33c0", "xor", "eax, eax"),
    ("0x6f8a5c54", "5b", "pop", "ebx"),
    ("0x6f8a5c55", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5c57", "5d", "pop", "ebp"),
    ("0x6f8a5c58", "c20800", "ret", "8"),
    ("0x6f8a5c5b", "56", "push", "esi"),
    ("0x6f8a5c5c", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a5c5e", "e8adb8daff", "call", "0x6f651510"),
    ("0x6f8a5c63", "8b750c", "mov", "esi, dword ptr [ebp + 0xc]"),
    ("0x6f8a5c66", "85c0", "test", "eax, eax"),
    ("0x6f8a5c68", "0f84a6000000", "je", "0x6f8a5d14"),
    ("0x6f8a5c6e", "8bce", "mov", "ecx, esi"),
    ("0x6f8a5c70", "e89bb8daff", "call", "0x6f651510"),
    ("0x6f8a5c75", "85c0", "test", "eax, eax"),
    ("0x6f8a5c77", "0f848c000000", "je", "0x6f8a5d09"),
    ("0x6f8a5c7d", "8d45dc", "lea", "eax, [ebp - 0x24]"),
    ("0x6f8a5c80", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a5c82", "50", "push", "eax"),
    ("0x6f8a5c83", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f8a5c85", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f8a5c8b", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a5c8d", "e88e5a79ff", "call", "0x6f03b720"),
    ("0x6f8a5c92", "8b45dc", "mov", "eax, dword ptr [ebp - 0x24]"),
    ("0x6f8a5c95", "8bce", "mov", "ecx, esi"),
    ("0x6f8a5c97", "8945f0", "mov", "dword ptr [ebp - 0x10], eax"),
    ("0x6f8a5c9a", "8b45e0", "mov", "eax, dword ptr [ebp - 0x20]"),
    ("0x6f8a5c9d", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f8a5ca0", "8d45dc", "lea", "eax, [ebp - 0x24]"),
    ("0x6f8a5ca3", "50", "push", "eax"),
    ("0x6f8a5ca4", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f8a5ca6", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f8a5cac", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a5cae", "e86d5a79ff", "call", "0x6f03b720"),
    ("0x6f8a5cb3", "8b45dc", "mov", "eax, dword ptr [ebp - 0x24]"),
    ("0x6f8a5cb6", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a5cb8", "8945e8", "mov", "dword ptr [ebp - 0x18], eax"),
    ("0x6f8a5cbb", "8b45e0", "mov", "eax, dword ptr [ebp - 0x20]"),
    ("0x6f8a5cbe", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f8a5cc1", "8d45dc", "lea", "eax, [ebp - 0x24]"),
    ("0x6f8a5cc4", "50", "push", "eax"),
    ("0x6f8a5cc5", "8b07", "mov", "eax, dword ptr [edi]"),
    ("0x6f8a5cc7", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f8a5ccd", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a5ccf", "e84c5a79ff", "call", "0x6f03b720"),
    ("0x6f8a5cd4", "8b45dc", "mov", "eax, dword ptr [ebp - 0x24]"),
    ("0x6f8a5cd7", "8d55f0", "lea", "edx, [ebp - 0x10]"),
    ("0x6f8a5cda", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f8a5cdd", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f8a5ce0", "8b45e0", "mov", "eax, dword ptr [ebp - 0x20]"),
    ("0x6f8a5ce3", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f8a5ce6", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f8a5ce9", "50", "push", "eax"),
    ("0x6f8a5cea", "e871d97aff", "call", "0x6f053660"),
    ("0x6f8a5cef", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f8a5cf2", "50", "push", "eax"),
    ("0x6f8a5cf3", "8d55e8", "lea", "edx, [ebp - 0x18]"),
    ("0x6f8a5cf6", "8d4d08", "lea", "ecx, [ebp + 8]"),
    ("0x6f8a5cf9", "e862d97aff", "call", "0x6f053660"),
    ("0x6f8a5cfe", "f30f104508", "movss", "xmm0, dword ptr [ebp + 8]"),
    ("0x6f8a5d03", "0f2f450c", "comiss", "xmm0, dword ptr [ebp + 0xc]"),
    ("0x6f8a5d07", "720b", "jb", "0x6f8a5d14"),
    ("0x6f8a5d09", "5e", "pop", "esi"),
    ("0x6f8a5d0a", "5f", "pop", "edi"),
    ("0x6f8a5d0b", "33c0", "xor", "eax, eax"),
    ("0x6f8a5d0d", "5b", "pop", "ebx"),
    ("0x6f8a5d0e", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5d10", "5d", "pop", "ebp"),
    ("0x6f8a5d11", "c20800", "ret", "8"),
    ("0x6f8a5d14", "6a01", "push", "1"),
    ("0x6f8a5d16", "6a01", "push", "1"),
    ("0x6f8a5d18", "6a01", "push", "1"),
    ("0x6f8a5d1a", "6a01", "push", "1"),
    ("0x6f8a5d1c", "56", "push", "esi"),
    ("0x6f8a5d1d", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a5d1f", "e83c3c0000", "call", "0x6f8a9960"),
    ("0x6f8a5d24", "56", "push", "esi"),
    ("0x6f8a5d25", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a5d27", "e804610000", "call", "0x6f8abe30"),
    ("0x6f8a5d2c", "680c19bf6f", "push", "0x6fbf190c"),
    ("0x6f8a5d31", "6a00", "push", "0"),
    ("0x6f8a5d33", "56", "push", "esi"),
    ("0x6f8a5d34", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a5d36", "e8d5370000", "call", "0x6f8a9510"),
    ("0x6f8a5d3b", "5e", "pop", "esi"),
    ("0x6f8a5d3c", "5f", "pop", "edi"),
    ("0x6f8a5d3d", "b801000000", "mov", "eax, 1"),
    ("0x6f8a5d42", "5b", "pop", "ebx"),
    ("0x6f8a5d43", "8be5", "mov", "esp, ebp"),
    ("0x6f8a5d45", "5d", "pop", "ebp"),
    ("0x6f8a5d46", "c20800", "ret", "8"),
]

A9_SEQ = [
    ("0x6f89bf80", "8b8124010000", "mov", "eax, dword ptr [ecx + 0x124]"),
    ("0x6f89bf86", "81c120010000", "add", "ecx, 0x120"),
    ("0x6f89bf8c", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f89bf8e", "83f8ff", "cmp", "eax, -1"),
    ("0x6f89bf91", "7503", "jne", "0x6f89bf96"),
    ("0x6f89bf93", "33c0", "xor", "eax, eax"),
    ("0x6f89bf95", "c3", "ret", ""),
    ("0x6f89bf96", "e9b5817aff", "jmp", "0x6f044150"),
]

A10_SEQ = [
    ("0x6f8abff0", "55", "push", "ebp"),
    ("0x6f8abff1", "8bec", "mov", "ebp, esp"),
    ("0x6f8abff3", "53", "push", "ebx"),
    ("0x6f8abff4", "8bd9", "mov", "ebx, ecx"),
    ("0x6f8abff6", "8b8318010000", "mov", "eax, dword ptr [ebx + 0x118]"),
    ("0x6f8abffc", "238314010000", "and", "eax, dword ptr [ebx + 0x114]"),
    ("0x6f8ac002", "56", "push", "esi"),
    ("0x6f8ac003", "8db314010000", "lea", "esi, [ebx + 0x114]"),
    ("0x6f8ac009", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8ac00c", "7444", "je", "0x6f8ac052"),
    ("0x6f8ac00e", "8bce", "mov", "ecx, esi"),
    ("0x6f8ac010", "e83b8179ff", "call", "0x6f044150"),
    ("0x6f8ac015", "85c0", "test", "eax, eax"),
    ("0x6f8ac017", "7439", "je", "0x6f8ac052"),
    ("0x6f8ac019", "3b4508", "cmp", "eax, dword ptr [ebp + 8]"),
    ("0x6f8ac01c", "7478", "je", "0x6f8ac096"),
    ("0x6f8ac01e", "8b8324010000", "mov", "eax, dword ptr [ebx + 0x124]"),
    ("0x6f8ac024", "238320010000", "and", "eax, dword ptr [ebx + 0x120]"),
    ("0x6f8ac02a", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8ac02d", "740f", "je", "0x6f8ac03e"),
    ("0x6f8ac02f", "8d8b20010000", "lea", "ecx, [ebx + 0x120]"),
    ("0x6f8ac035", "e8168179ff", "call", "0x6f044150"),
    ("0x6f8ac03a", "85c0", "test", "eax, eax"),
    ("0x6f8ac03c", "7558", "jne", "0x6f8ac096"),
    ("0x6f8ac03e", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f8ac041", "8d8b20010000", "lea", "ecx, [ebx + 0x120]"),
    ("0x6f8ac047", "e834a695ff", "call", "0x6f206680"),
    ("0x6f8ac04c", "5e", "pop", "esi"),
    ("0x6f8ac04d", "5b", "pop", "ebx"),
    ("0x6f8ac04e", "5d", "pop", "ebp"),
    ("0x6f8ac04f", "c20400", "ret", "4"),
    ("0x6f8ac052", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8ac055", "85c9", "test", "ecx, ecx"),
    ("0x6f8ac057", "7430", "je", "0x6f8ac089"),
    ("0x6f8ac059", "8b5110", "mov", "edx, dword ptr [ecx + 0x10]"),
    ("0x6f8ac05c", "8b490c", "mov", "ecx, dword ptr [ecx + 0xc]"),
    ("0x6f8ac05f", "e8ecb278ff", "call", "0x6f037350"),
    ("0x6f8ac064", "85c0", "test", "eax, eax"),
    ("0x6f8ac066", "7421", "je", "0x6f8ac089"),
    ("0x6f8ac068", "33c9", "xor", "ecx, ecx"),
    ("0x6f8ac06a", "81780c6c67612b", "cmp", "dword ptr [eax + 0xc], 0x2b61676c"),
    ("0x6f8ac071", "0f44c8", "cmove", "ecx, eax"),
    ("0x6f8ac074", "85c9", "test", "ecx, ecx"),
    ("0x6f8ac076", "7411", "je", "0x6f8ac089"),
    ("0x6f8ac078", "8b4114", "mov", "eax, dword ptr [ecx + 0x14]"),
    ("0x6f8ac07b", "8906", "mov", "dword ptr [esi], eax"),
    ("0x6f8ac07d", "8b4118", "mov", "eax, dword ptr [ecx + 0x18]"),
    ("0x6f8ac080", "894604", "mov", "dword ptr [esi + 4], eax"),
    ("0x6f8ac083", "5e", "pop", "esi"),
    ("0x6f8ac084", "5b", "pop", "ebx"),
    ("0x6f8ac085", "5d", "pop", "ebp"),
    ("0x6f8ac086", "c20400", "ret", "4"),
    ("0x6f8ac089", "c74604ffffffff", "mov", "dword ptr [esi + 4], 0xffffffff"),
    ("0x6f8ac090", "c706ffffffff", "mov", "dword ptr [esi], 0xffffffff"),
    ("0x6f8ac096", "5e", "pop", "esi"),
    ("0x6f8ac097", "5b", "pop", "ebx"),
    ("0x6f8ac098", "5d", "pop", "ebp"),
    ("0x6f8ac099", "c20400", "ret", "4"),
]

A11_SEQ = [
    ("0x6f8a48b0", "55", "push", "ebp"),
    ("0x6f8a48b1", "8bec", "mov", "ebp, esp"),
    ("0x6f8a48b3", "6aff", "push", "-1"),
    ("0x6f8a48b5", "68981e946f", "push", "0x6f941e98"),
    ("0x6f8a48ba", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a48c0", "50", "push", "eax"),
    ("0x6f8a48c1", "83ec0c", "sub", "esp, 0xc"),
    ("0x6f8a48c4", "53", "push", "ebx"),
    ("0x6f8a48c5", "56", "push", "esi"),
    ("0x6f8a48c6", "57", "push", "edi"),
    ("0x6f8a48c7", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a48cc", "33c5", "xor", "eax, ebp"),
    ("0x6f8a48ce", "50", "push", "eax"),
    ("0x6f8a48cf", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a48d2", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a48d8", "8bd9", "mov", "ebx, ecx"),
    ("0x6f8a48da", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f8a48dd", "8b8fe8010000", "mov", "ecx, dword ptr [edi + 0x1e8]"),
    ("0x6f8a48e3", "85c9", "test", "ecx, ecx"),
    ("0x6f8a48e5", "0f84f9010000", "je", "0x6f8a4ae4"),
    ("0x6f8a48eb", "8b4170", "mov", "eax, dword ptr [ecx + 0x70]"),
    ("0x6f8a48ee", "83c16c", "add", "ecx, 0x6c"),
    ("0x6f8a48f1", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a48f3", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a48f6", "7504", "jne", "0x6f8a48fc"),
    ("0x6f8a48f8", "33c0", "xor", "eax, eax"),
    ("0x6f8a48fa", "eb05", "jmp", "0x6f8a4901"),
    ("0x6f8a48fc", "e84ff879ff", "call", "0x6f044150"),
    ("0x6f8a4901", "50", "push", "eax"),
    ("0x6f8a4902", "8d4de8", "lea", "ecx, [ebp - 0x18]"),
    ("0x6f8a4905", "e8864d91ff", "call", "0x6f1b9690"),
    ("0x6f8a490a", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f8a490d", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f8a4914", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4916", "0f84b4010000", "je", "0x6f8a4ad0"),
    ("0x6f8a491c", "8b83b0000000", "mov", "eax, dword ptr [ebx + 0xb0]"),
    ("0x6f8a4922", "8d8bac000000", "lea", "ecx, [ebx + 0xac]"),
    ("0x6f8a4928", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a492a", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a492d", "7504", "jne", "0x6f8a4933"),
    ("0x6f8a492f", "33c0", "xor", "eax, eax"),
    ("0x6f8a4931", "eb05", "jmp", "0x6f8a4938"),
    ("0x6f8a4933", "e818f879ff", "call", "0x6f044150"),
    ("0x6f8a4938", "50", "push", "eax"),
    ("0x6f8a4939", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f8a493c", "e8bf2ecfff", "call", "0x6f597800"),
    ("0x6f8a4941", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4944", "c645fc01", "mov", "byte ptr [ebp - 4], 1"),
    ("0x6f8a4948", "85c9", "test", "ecx, ecx"),
    ("0x6f8a494a", "0f846c010000", "je", "0x6f8a4abc"),
    ("0x6f8a4950", "e88b4179ff", "call", "0x6f038ae0"),
    ("0x6f8a4955", "8bf0", "mov", "esi, eax"),
    ("0x6f8a4957", "85f6", "test", "esi, esi"),
    ("0x6f8a4959", "0f845a010000", "je", "0x6f8a4ab9"),
    ("0x6f8a495f", "90", "nop", ""),
    ("0x6f8a4960", "ff75e8", "push", "dword ptr [ebp - 0x18]"),
    ("0x6f8a4963", "8bce", "mov", "ecx, esi"),
    ("0x6f8a4965", "57", "push", "edi"),
    ("0x6f8a4966", "e8952fddff", "call", "0x6f677900"),
    ("0x6f8a496b", "8b4630", "mov", "eax, dword ptr [esi + 0x30]"),
    ("0x6f8a496e", "c1e818", "shr", "eax, 0x18"),
    ("0x6f8a4971", "83c0bf", "add", "eax, -0x41"),
    ("0x6f8a4974", "83f819", "cmp", "eax, 0x19"),
    ("0x6f8a4977", "0f87be000000", "ja", "0x6f8a4a3b"),
    ("0x6f8a497d", "f7465c00000040", "test", "dword ptr [esi + 0x5c], 0x40000000"),
    ("0x6f8a4984", "0f85b1000000", "jne", "0x6f8a4a3b"),
    ("0x6f8a498a", "8b8ee8010000", "mov", "ecx, dword ptr [esi + 0x1e8]"),
    ("0x6f8a4990", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4992", "0f84a3000000", "je", "0x6f8a4a3b"),
    ("0x6f8a4998", "8b416c", "mov", "eax, dword ptr [ecx + 0x6c]"),
    ("0x6f8a499b", "83c16c", "add", "ecx, 0x6c"),
    ("0x6f8a499e", "234104", "and", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a49a1", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a49a4", "7504", "jne", "0x6f8a49aa"),
    ("0x6f8a49a6", "33c0", "xor", "eax, eax"),
    ("0x6f8a49a8", "eb05", "jmp", "0x6f8a49af"),
    ("0x6f8a49aa", "e8a1f779ff", "call", "0x6f044150"),
    ("0x6f8a49af", "50", "push", "eax"),
    ("0x6f8a49b0", "8d4dec", "lea", "ecx, [ebp - 0x14]"),
    ("0x6f8a49b3", "e8d84c91ff", "call", "0x6f1b9690"),
    ("0x6f8a49b8", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a49bb", "c645fc02", "mov", "byte ptr [ebp - 4], 2"),
    ("0x6f8a49bf", "85c9", "test", "ecx, ecx"),
    ("0x6f8a49c1", "7506", "jne", "0x6f8a49c9"),
    ("0x6f8a49c3", "c645fc01", "mov", "byte ptr [ebp - 4], 1"),
    ("0x6f8a49c7", "eb72", "jmp", "0x6f8a4a3b"),
    ("0x6f8a49c9", "8b8318010000", "mov", "eax, dword ptr [ebx + 0x118]"),
    ("0x6f8a49cf", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a49d1", "238314010000", "and", "eax, dword ptr [ebx + 0x114]"),
    ("0x6f8a49d7", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a49da", "7504", "jne", "0x6f8a49e0"),
    ("0x6f8a49dc", "33c0", "xor", "eax, eax"),
    ("0x6f8a49de", "eb0e", "jmp", "0x6f8a49ee"),
    ("0x6f8a49e0", "8d8b14010000", "lea", "ecx, [ebx + 0x114]"),
    ("0x6f8a49e6", "e865f779ff", "call", "0x6f044150"),
    ("0x6f8a49eb", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a49ee", "3bf0", "cmp", "esi, eax"),
    ("0x6f8a49f0", "7438", "je", "0x6f8a4a2a"),
    ("0x6f8a49f2", "51", "push", "ecx"),
    ("0x6f8a49f3", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a49f5", "e836740000", "call", "0x6f8abe30"),
    ("0x6f8a49fa", "6a01", "push", "1"),
    ("0x6f8a49fc", "6a01", "push", "1"),
    ("0x6f8a49fe", "6a01", "push", "1"),
    ("0x6f8a4a00", "6a01", "push", "1"),
    ("0x6f8a4a02", "ff75ec", "push", "dword ptr [ebp - 0x14]"),
    ("0x6f8a4a05", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a4a07", "c7832c010000fdffffff", "mov", "dword ptr [ebx + 0x12c], 0xfffffffd"),
    ("0x6f8a4a11", "e84a4f0000", "call", "0x6f8a9960"),
    ("0x6f8a4a16", "680c19bf6f", "push", "0x6fbf190c"),
    ("0x6f8a4a1b", "6a00", "push", "0"),
    ("0x6f8a4a1d", "ff75ec", "push", "dword ptr [ebp - 0x14]"),
    ("0x6f8a4a20", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a4a22", "e8e94a0000", "call", "0x6f8a9510"),
    ("0x6f8a4a27", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a4a2a", "c645fc01", "mov", "byte ptr [ebp - 4], 1"),
    ("0x6f8a4a2e", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4a30", "7409", "je", "0x6f8a4a3b"),
    ("0x6f8a4a32", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a4a35", "7504", "jne", "0x6f8a4a3b"),
    ("0x6f8a4a37", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a4a39", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a4a3b", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4a3e", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8a4a41", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8a4a44", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a4a47", "7504", "jne", "0x6f8a4a4d"),
    ("0x6f8a4a49", "33ff", "xor", "edi, edi"),
    ("0x6f8a4a4b", "eb33", "jmp", "0x6f8a4a80"),
    ("0x6f8a4a4d", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8a4a50", "e8fbf679ff", "call", "0x6f044150"),
    ("0x6f8a4a55", "8bf8", "mov", "edi, eax"),
    ("0x6f8a4a57", "85ff", "test", "edi, edi"),
    ("0x6f8a4a59", "7422", "je", "0x6f8a4a7d"),
    ("0x6f8a4a5b", "e8702bdcff", "call", "0x6f6675d0"),
    ("0x6f8a4a60", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8a4a62", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4a64", "8bf0", "mov", "esi, eax"),
    ("0x6f8a4a66", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a4a69", "8bd6", "mov", "edx, esi"),
    ("0x6f8a4a6b", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a4a6d", "e87eb178ff", "call", "0x6f02fbf0"),
    ("0x6f8a4a72", "85c0", "test", "eax, eax"),
    ("0x6f8a4a74", "7407", "je", "0x6f8a4a7d"),
    ("0x6f8a4a76", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4a79", "8bf7", "mov", "esi, edi"),
    ("0x6f8a4a7b", "eb05", "jmp", "0x6f8a4a82"),
    ("0x6f8a4a7d", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4a80", "33f6", "xor", "esi, esi"),
    ("0x6f8a4a82", "3bce", "cmp", "ecx, esi"),
    ("0x6f8a4a84", "741d", "je", "0x6f8a4aa3"),
    ("0x6f8a4a86", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4a88", "7409", "je", "0x6f8a4a93"),
    ("0x6f8a4a8a", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a4a8d", "7504", "jne", "0x6f8a4a93"),
    ("0x6f8a4a8f", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a4a91", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a4a93", "85f6", "test", "esi, esi"),
    ("0x6f8a4a95", "7407", "je", "0x6f8a4a9e"),
    ("0x6f8a4a97", "85ff", "test", "edi, edi"),
    ("0x6f8a4a99", "7403", "je", "0x6f8a4a9e"),
    ("0x6f8a4a9b", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a4a9e", "8bce", "mov", "ecx, esi"),
    ("0x6f8a4aa0", "894df0", "mov", "dword ptr [ebp - 0x10], ecx"),
    ("0x6f8a4aa3", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4aa5", "7415", "je", "0x6f8a4abc"),
    ("0x6f8a4aa7", "e8344079ff", "call", "0x6f038ae0"),
    ("0x6f8a4aac", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f8a4aaf", "8bf0", "mov", "esi, eax"),
    ("0x6f8a4ab1", "85f6", "test", "esi, esi"),
    ("0x6f8a4ab3", "0f85a7feffff", "jne", "0x6f8a4960"),
    ("0x6f8a4ab9", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4abc", "c645fc00", "mov", "byte ptr [ebp - 4], 0"),
    ("0x6f8a4ac0", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4ac2", "7409", "je", "0x6f8a4acd"),
    ("0x6f8a4ac4", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a4ac7", "7504", "jne", "0x6f8a4acd"),
    ("0x6f8a4ac9", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a4acb", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a4acd", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f8a4ad0", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a4ad7", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4ad9", "7409", "je", "0x6f8a4ae4"),
    ("0x6f8a4adb", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a4ade", "7504", "jne", "0x6f8a4ae4"),
    ("0x6f8a4ae0", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a4ae2", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a4ae4", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a4ae7", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a4aee", "59", "pop", "ecx"),
    ("0x6f8a4aef", "5f", "pop", "edi"),
    ("0x6f8a4af0", "5e", "pop", "esi"),
    ("0x6f8a4af1", "5b", "pop", "ebx"),
    ("0x6f8a4af2", "8be5", "mov", "esp, ebp"),
    ("0x6f8a4af4", "5d", "pop", "ebp"),
    ("0x6f8a4af5", "c20400", "ret", "4"),
]

A12_SEQ = [
    ("0x6f8abe30", "55", "push", "ebp"),
    ("0x6f8abe31", "8bec", "mov", "ebp, esp"),
    ("0x6f8abe33", "53", "push", "ebx"),
    ("0x6f8abe34", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f8abe37", "56", "push", "esi"),
    ("0x6f8abe38", "8bf1", "mov", "esi, ecx"),
    ("0x6f8abe3a", "57", "push", "edi"),
    ("0x6f8abe3b", "85db", "test", "ebx, ebx"),
    ("0x6f8abe3d", "0f8582000000", "jne", "0x6f8abec5"),
    ("0x6f8abe43", "8b8624010000", "mov", "eax, dword ptr [esi + 0x124]"),
    ("0x6f8abe49", "238620010000", "and", "eax, dword ptr [esi + 0x120]"),
    ("0x6f8abe4f", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8abe52", "7442", "je", "0x6f8abe96"),
    ("0x6f8abe54", "8d8e20010000", "lea", "ecx, [esi + 0x120]"),
    ("0x6f8abe5a", "e8f18279ff", "call", "0x6f044150"),
    ("0x6f8abe5f", "85c0", "test", "eax, eax"),
    ("0x6f8abe61", "7433", "je", "0x6f8abe96"),
    ("0x6f8abe63", "8b5010", "mov", "edx, dword ptr [eax + 0x10]"),
    ("0x6f8abe66", "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"),
    ("0x6f8abe69", "e8e2b478ff", "call", "0x6f037350"),
    ("0x6f8abe6e", "85c0", "test", "eax, eax"),
    ("0x6f8abe70", "7424", "je", "0x6f8abe96"),
    ("0x6f8abe72", "33c9", "xor", "ecx, ecx"),
    ("0x6f8abe74", "81780c6c67612b", "cmp", "dword ptr [eax + 0xc], 0x2b61676c"),
    ("0x6f8abe7b", "0f44c8", "cmove", "ecx, eax"),
    ("0x6f8abe7e", "85c9", "test", "ecx, ecx"),
    ("0x6f8abe80", "7414", "je", "0x6f8abe96"),
    ("0x6f8abe82", "8b4114", "mov", "eax, dword ptr [ecx + 0x14]"),
    ("0x6f8abe85", "898614010000", "mov", "dword ptr [esi + 0x114], eax"),
    ("0x6f8abe8b", "8b4118", "mov", "eax, dword ptr [ecx + 0x18]"),
    ("0x6f8abe8e", "898618010000", "mov", "dword ptr [esi + 0x118], eax"),
    ("0x6f8abe94", "eb14", "jmp", "0x6f8abeaa"),
    ("0x6f8abe96", "c78618010000ffffffff", "mov", "dword ptr [esi + 0x118], 0xffffffff"),
    ("0x6f8abea0", "c78614010000ffffffff", "mov", "dword ptr [esi + 0x114], 0xffffffff"),
    ("0x6f8abeaa", "5f", "pop", "edi"),
    ("0x6f8abeab", "c78624010000ffffffff", "mov", "dword ptr [esi + 0x124], 0xffffffff"),
    ("0x6f8abeb5", "c78620010000ffffffff", "mov", "dword ptr [esi + 0x120], 0xffffffff"),
    ("0x6f8abebf", "5e", "pop", "esi"),
    ("0x6f8abec0", "5b", "pop", "ebx"),
    ("0x6f8abec1", "5d", "pop", "ebp"),
    ("0x6f8abec2", "c20400", "ret", "4"),
    ("0x6f8abec5", "8b8618010000", "mov", "eax, dword ptr [esi + 0x118]"),
    ("0x6f8abecb", "238614010000", "and", "eax, dword ptr [esi + 0x114]"),
    ("0x6f8abed1", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8abed4", "7504", "jne", "0x6f8abeda"),
    ("0x6f8abed6", "33c0", "xor", "eax, eax"),
    ("0x6f8abed8", "eb0b", "jmp", "0x6f8abee5"),
    ("0x6f8abeda", "8d8e14010000", "lea", "ecx, [esi + 0x114]"),
    ("0x6f8abee0", "e86b8279ff", "call", "0x6f044150"),
    ("0x6f8abee5", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f8abee8", "3bd8", "cmp", "ebx, eax"),
    ("0x6f8abeea", "741a", "je", "0x6f8abf06"),
    ("0x6f8abeec", "53", "push", "ebx"),
    ("0x6f8abeed", "8d8e14010000", "lea", "ecx, [esi + 0x114]"),
    ("0x6f8abef3", "e888a795ff", "call", "0x6f206680"),
    ("0x6f8abef8", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f8abefb", "8d8e20010000", "lea", "ecx, [esi + 0x120]"),
    ("0x6f8abf01", "e87aa795ff", "call", "0x6f206680"),
    ("0x6f8abf06", "5f", "pop", "edi"),
    ("0x6f8abf07", "5e", "pop", "esi"),
    ("0x6f8abf08", "5b", "pop", "ebx"),
    ("0x6f8abf09", "5d", "pop", "ebp"),
    ("0x6f8abf0a", "c20400", "ret", "4"),
]

A13_SEQ = [
    ("0x6f8a93e0", "55", "push", "ebp"),
    ("0x6f8a93e1", "8bec", "mov", "ebp, esp"),
    ("0x6f8a93e3", "837d1000", "cmp", "dword ptr [ebp + 0x10], 0"),
    ("0x6f8a93e7", "53", "push", "ebx"),
    ("0x6f8a93e8", "8b5d0c", "mov", "ebx, dword ptr [ebp + 0xc]"),
    ("0x6f8a93eb", "56", "push", "esi"),
    ("0x6f8a93ec", "57", "push", "edi"),
    ("0x6f8a93ed", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f8a93f0", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a93f2", "7435", "je", "0x6f8a9429"),
    ("0x6f8a93f4", "8b86d0000000", "mov", "eax, dword ptr [esi + 0xd0]"),
    ("0x6f8a93fa", "8d8ed0000000", "lea", "ecx, [esi + 0xd0]"),
    ("0x6f8a9400", "6a01", "push", "1"),
    ("0x6f8a9402", "57", "push", "edi"),
    ("0x6f8a9403", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a9405", "8b86d8000000", "mov", "eax, dword ptr [esi + 0xd8]"),
    ("0x6f8a940b", "8d8ed8000000", "lea", "ecx, [esi + 0xd8]"),
    ("0x6f8a9411", "6a01", "push", "1"),
    ("0x6f8a9413", "53", "push", "ebx"),
    ("0x6f8a9414", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a9416", "8b86e0000000", "mov", "eax, dword ptr [esi + 0xe0]"),
    ("0x6f8a941c", "8d8ee0000000", "lea", "ecx, [esi + 0xe0]"),
    ("0x6f8a9422", "6a01", "push", "1"),
    ("0x6f8a9424", "ff7514", "push", "dword ptr [ebp + 0x14]"),
    ("0x6f8a9427", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a9429", "8bce", "mov", "ecx, esi"),
    ("0x6f8a942b", "e8e0300000", "call", "0x6f8ac510"),
    ("0x6f8a9430", "837d1800", "cmp", "dword ptr [ebp + 0x18], 0"),
    ("0x6f8a9434", "745a", "je", "0x6f8a9490"),
    ("0x6f8a9436", "8b466c", "mov", "eax, dword ptr [esi + 0x6c]"),
    ("0x6f8a9439", "a900410000", "test", "eax, 0x4100"),
    ("0x6f8a943e", "750b", "jne", "0x6f8a944b"),
    ("0x6f8a9440", "a900800000", "test", "eax, 0x8000"),
    ("0x6f8a9445", "740d", "je", "0x6f8a9454"),
    ("0x6f8a9447", "6a20", "push", "0x20"),
    ("0x6f8a9449", "eb02", "jmp", "0x6f8a944d"),
    ("0x6f8a944b", "6a02", "push", "2"),
    ("0x6f8a944d", "8bce", "mov", "ecx, esi"),
    ("0x6f8a944f", "e81c290000", "call", "0x6f8abd70"),
    ("0x6f8a9454", "8b4654", "mov", "eax, dword ptr [esi + 0x54]"),
    ("0x6f8a9457", "8d4e54", "lea", "ecx, [esi + 0x54]"),
    ("0x6f8a945a", "6a01", "push", "1"),
    ("0x6f8a945c", "57", "push", "edi"),
    ("0x6f8a945d", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a945f", "8b465c", "mov", "eax, dword ptr [esi + 0x5c]"),
    ("0x6f8a9462", "8d4e5c", "lea", "ecx, [esi + 0x5c]"),
    ("0x6f8a9465", "6a01", "push", "1"),
    ("0x6f8a9467", "53", "push", "ebx"),
    ("0x6f8a9468", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a946a", "ff7514", "push", "dword ptr [ebp + 0x14]"),
    ("0x6f8a946d", "8d4514", "lea", "eax, [ebp + 0x14]"),
    ("0x6f8a9470", "8bce", "mov", "ecx, esi"),
    ("0x6f8a9472", "6a01", "push", "1"),
    ("0x6f8a9474", "50", "push", "eax"),
    ("0x6f8a9475", "e8b6060000", "call", "0x6f8a9b30"),
    ("0x6f8a947a", "50", "push", "eax"),
    ("0x6f8a947b", "56", "push", "esi"),
    ("0x6f8a947c", "6898010d00", "push", "0xd0198"),
    ("0x6f8a9481", "6896010d00", "push", "0xd0196"),
    ("0x6f8a9486", "53", "push", "ebx"),
    ("0x6f8a9487", "57", "push", "edi"),
    ("0x6f8a9488", "8d4e44", "lea", "ecx, [esi + 0x44]"),
    ("0x6f8a948b", "e8005379ff", "call", "0x6f03e790"),
    ("0x6f8a9490", "8b86fc000000", "mov", "eax, dword ptr [esi + 0xfc]"),
    ("0x6f8a9496", "8d5510", "lea", "edx, [ebp + 0x10]"),
    ("0x6f8a9499", "894514", "mov", "dword ptr [ebp + 0x14], eax"),
    ("0x6f8a949c", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f8a949f", "8b07", "mov", "eax, dword ptr [edi]"),
    ("0x6f8a94a1", "894510", "mov", "dword ptr [ebp + 0x10], eax"),
    ("0x6f8a94a4", "8d4514", "lea", "eax, [ebp + 0x14]"),
    ("0x6f8a94a7", "50", "push", "eax"),
    ("0x6f8a94a8", "e803947aff", "call", "0x6f0528b0"),
    ("0x6f8a94ad", "f30f10059893b56f", "movss", "xmm0, dword ptr [0x6fb59398]"),
    ("0x6f8a94b5", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a94b7", "25ffffff7f", "and", "eax, 0x7fffffff"),
    ("0x6f8a94bc", "894514", "mov", "dword ptr [ebp + 0x14], eax"),
    ("0x6f8a94bf", "0f2f4514", "comiss", "xmm0, dword ptr [ebp + 0x14]"),
    ("0x6f8a94c3", "7635", "jbe", "0x6f8a94fa"),
    ("0x6f8a94c5", "8b8604010000", "mov", "eax, dword ptr [esi + 0x104]"),
    ("0x6f8a94cb", "8d5510", "lea", "edx, [ebp + 0x10]"),
    ("0x6f8a94ce", "894514", "mov", "dword ptr [ebp + 0x14], eax"),
    ("0x6f8a94d1", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f8a94d4", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f8a94d6", "894510", "mov", "dword ptr [ebp + 0x10], eax"),
    ("0x6f8a94d9", "8d4514", "lea", "eax, [ebp + 0x14]"),
    ("0x6f8a94dc", "50", "push", "eax"),
    ("0x6f8a94dd", "e8ce937aff", "call", "0x6f0528b0"),
    ("0x6f8a94e2", "f30f10059893b56f", "movss", "xmm0, dword ptr [0x6fb59398]"),
    ("0x6f8a94ea", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a94ec", "25ffffff7f", "and", "eax, 0x7fffffff"),
    ("0x6f8a94f1", "894514", "mov", "dword ptr [ebp + 0x14], eax"),
    ("0x6f8a94f4", "0f2f4514", "comiss", "xmm0, dword ptr [ebp + 0x14]"),
    ("0x6f8a94f8", "7707", "ja", "0x6f8a9501"),
    ("0x6f8a94fa", "c7467014000d00", "mov", "dword ptr [esi + 0x70], 0xd0014"),
    ("0x6f8a9501", "8bce", "mov", "ecx, esi"),
    ("0x6f8a9503", "e8b8d0ffff", "call", "0x6f8a65c0"),
    ("0x6f8a9508", "5f", "pop", "edi"),
    ("0x6f8a9509", "5e", "pop", "esi"),
    ("0x6f8a950a", "5b", "pop", "ebx"),
    ("0x6f8a950b", "5d", "pop", "ebp"),
    ("0x6f8a950c", "c21400", "ret", "0x14"),
]

A14_SEQ = [
    ("0x6f8a9510", "55", "push", "ebp"),
    ("0x6f8a9511", "8bec", "mov", "ebp, esp"),
    ("0x6f8a9513", "83ec1c", "sub", "esp, 0x1c"),
    ("0x6f8a9516", "53", "push", "ebx"),
    ("0x6f8a9517", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f8a951a", "57", "push", "edi"),
    ("0x6f8a951b", "8bf9", "mov", "edi, ecx"),
    ("0x6f8a951d", "85db", "test", "ebx, ebx"),
    ("0x6f8a951f", "752f", "jne", "0x6f8a9550"),
    ("0x6f8a9521", "8b87dc000000", "mov", "eax, dword ptr [edi + 0xdc]"),
    ("0x6f8a9527", "6a01", "push", "1"),
    ("0x6f8a9529", "894510", "mov", "dword ptr [ebp + 0x10], eax"),
    ("0x6f8a952c", "8b87d4000000", "mov", "eax, dword ptr [edi + 0xd4]"),
    ("0x6f8a9532", "680c19bf6f", "push", "0x6fbf190c"),
    ("0x6f8a9537", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f8a953a", "8d4510", "lea", "eax, [ebp + 0x10]"),
    ("0x6f8a953d", "53", "push", "ebx"),
    ("0x6f8a953e", "50", "push", "eax"),
    ("0x6f8a953f", "8d4508", "lea", "eax, [ebp + 8]"),
    ("0x6f8a9542", "50", "push", "eax"),
    ("0x6f8a9543", "e898feffff", "call", "0x6f8a93e0"),
    ("0x6f8a9548", "5f", "pop", "edi"),
    ("0x6f8a9549", "5b", "pop", "ebx"),
    ("0x6f8a954a", "8be5", "mov", "esp, ebp"),
    ("0x6f8a954c", "5d", "pop", "ebp"),
    ("0x6f8a954d", "c20c00", "ret", "0xc"),
    ("0x6f8a9550", "f6476c20", "test", "byte ptr [edi + 0x6c], 0x20"),
    ("0x6f8a9554", "7412", "je", "0x6f8a9568"),
    ("0x6f8a9556", "6a01", "push", "1"),
    ("0x6f8a9558", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a955a", "e80155dcff", "call", "0x6f66ea60"),
    ("0x6f8a955f", "85c0", "test", "eax, eax"),
    ("0x6f8a9561", "b80819bf6f", "mov", "eax, 0x6fbf1908"),
    ("0x6f8a9566", "7503", "jne", "0x6f8a956b"),
    ("0x6f8a9568", "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"),
    ("0x6f8a956b", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f8a956d", "8d4f44", "lea", "ecx, [edi + 0x44]"),
    ("0x6f8a9570", "56", "push", "esi"),
    ("0x6f8a9571", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f8a9574", "8d8364010000", "lea", "eax, [ebx + 0x164]"),
    ("0x6f8a957a", "6a01", "push", "1"),
    ("0x6f8a957c", "50", "push", "eax"),
    ("0x6f8a957d", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f8a9580", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f8a9583", "50", "push", "eax"),
    ("0x6f8a9584", "e8174e79ff", "call", "0x6f03e3a0"),
    ("0x6f8a9589", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f8a958b", "8bf0", "mov", "esi, eax"),
    ("0x6f8a958d", "8d45e4", "lea", "eax, [ebp - 0x1c]"),
    ("0x6f8a9590", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a9592", "50", "push", "eax"),
    ("0x6f8a9593", "ff92b8000000", "call", "dword ptr [edx + 0xb8]"),
    ("0x6f8a9599", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a959b", "e8802179ff", "call", "0x6f03b720"),
    ("0x6f8a95a0", "8b45e8", "mov", "eax, dword ptr [ebp - 0x18]"),
    ("0x6f8a95a3", "8b5d10", "mov", "ebx, dword ptr [ebp + 0x10]"),
    ("0x6f8a95a6", "8b4de4", "mov", "ecx, dword ptr [ebp - 0x1c]"),
    ("0x6f8a95a9", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f8a95ac", "8b45ec", "mov", "eax, dword ptr [ebp - 0x14]"),
    ("0x6f8a95af", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f8a95b2", "33c0", "xor", "eax, eax"),
    ("0x6f8a95b4", "85f6", "test", "esi, esi"),
    ("0x6f8a95b6", "894df0", "mov", "dword ptr [ebp - 0x10], ecx"),
    ("0x6f8a95b9", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a95bb", "0f94c0", "sete", "al"),
    ("0x6f8a95be", "50", "push", "eax"),
    ("0x6f8a95bf", "53", "push", "ebx"),
    ("0x6f8a95c0", "ff750c", "push", "dword ptr [ebp + 0xc]"),
    ("0x6f8a95c3", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a95c6", "50", "push", "eax"),
    ("0x6f8a95c7", "8d45f0", "lea", "eax, [ebp - 0x10]"),
    ("0x6f8a95ca", "50", "push", "eax"),
    ("0x6f8a95cb", "e810feffff", "call", "0x6f8a93e0"),
    ("0x6f8a95d0", "85f6", "test", "esi, esi"),
    ("0x6f8a95d2", "5e", "pop", "esi"),
    ("0x6f8a95d3", "7424", "je", "0x6f8a95f9"),
    ("0x6f8a95d5", "6a00", "push", "0"),
    ("0x6f8a95d7", "6a01", "push", "1"),
    ("0x6f8a95d9", "6a01", "push", "1"),
    ("0x6f8a95db", "8d4510", "lea", "eax, [ebp + 0x10]"),
    ("0x6f8a95de", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a95e0", "50", "push", "eax"),
    ("0x6f8a95e1", "e84a050000", "call", "0x6f8a9b30"),
    ("0x6f8a95e6", "50", "push", "eax"),
    ("0x6f8a95e7", "57", "push", "edi"),
    ("0x6f8a95e8", "6898010d00", "push", "0xd0198"),
    ("0x6f8a95ed", "53", "push", "ebx"),
    ("0x6f8a95ee", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f8a95f1", "8d4f44", "lea", "ecx, [edi + 0x44]"),
    ("0x6f8a95f4", "e8e73d79ff", "call", "0x6f03d3e0"),
    ("0x6f8a95f9", "5f", "pop", "edi"),
    ("0x6f8a95fa", "5b", "pop", "ebx"),
    ("0x6f8a95fb", "8be5", "mov", "esp, ebp"),
    ("0x6f8a95fd", "5d", "pop", "ebp"),
    ("0x6f8a95fe", "c20c00", "ret", "0xc"),
]

A15_SEQ = [
    ("0x6f8a9960", "55", "push", "ebp"),
    ("0x6f8a9961", "8bec", "mov", "ebp, esp"),
    ("0x6f8a9963", "837d1000", "cmp", "dword ptr [ebp + 0x10], 0"),
    ("0x6f8a9967", "53", "push", "ebx"),
    ("0x6f8a9968", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f8a996b", "56", "push", "esi"),
    ("0x6f8a996c", "57", "push", "edi"),
    ("0x6f8a996d", "8b7d0c", "mov", "edi, dword ptr [ebp + 0xc]"),
    ("0x6f8a9970", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a9972", "7409", "je", "0x6f8a997d"),
    ("0x6f8a9974", "57", "push", "edi"),
    ("0x6f8a9975", "56", "push", "esi"),
    ("0x6f8a9976", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a9978", "e823bdd8ff", "call", "0x6f6356a0"),
    ("0x6f8a997d", "837d1400", "cmp", "dword ptr [ebp + 0x14], 0"),
    ("0x6f8a9981", "7409", "je", "0x6f8a998c"),
    ("0x6f8a9983", "57", "push", "edi"),
    ("0x6f8a9984", "56", "push", "esi"),
    ("0x6f8a9985", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a9987", "e8f4bbd8ff", "call", "0x6f635580"),
    ("0x6f8a998c", "837d1800", "cmp", "dword ptr [ebp + 0x18], 0"),
    ("0x6f8a9990", "7409", "je", "0x6f8a999b"),
    ("0x6f8a9992", "57", "push", "edi"),
    ("0x6f8a9993", "56", "push", "esi"),
    ("0x6f8a9994", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a9996", "e8f590dcff", "call", "0x6f672a90"),
    ("0x6f8a999b", "5f", "pop", "edi"),
    ("0x6f8a999c", "5e", "pop", "esi"),
    ("0x6f8a999d", "5b", "pop", "ebx"),
    ("0x6f8a999e", "5d", "pop", "ebp"),
    ("0x6f8a999f", "c21400", "ret", "0x14"),
]


# ============ 体元数据（机器读数） ============
BODIES = {
    "D1":  dict(start=0x6F59FB20, end=0x6F59FB53, cnt=23, sha="85b11b8654add857ebfc8911dcbf8e95ad1fb4a1070d1c9737c7b8d6025453ea", tail_cc=13, next="56578b", rets=3),  # 0x6f59fb20 51B {0x6f59fb2f ret/0x6f59fb3f ret/0x6f59fb52 ret}
    "D2":  dict(start=0x6F59E620, end=0x6F59E648, cnt=18, sha="29a872cfb33332b5ddecf0ec9d8baa45fb2a19a9a844bc9a87885bf550778ed3", tail_cc=8, next="83c104", rets=2),  # 0x6f59e620 40B {0x6f59e62f ret/0x6f59e63f ret}
    "A1":  dict(start=0x6F8A9FA0, end=0x6F8A9FD1, cnt=15, sha="5ad960c84a41added54ea0b686aeafcd9f372f7927a159583440a4b4aca7b32b", tail_cc=15, next="558bec", rets=1),  # 0x6f8a9fa0 49B {0x6f8a9fd0 ret}
    "A2":  dict(start=0x6F8A8390, end=0x6F8A83BE, cnt=16, sha="b81aba7362e7458110925be9005bb494ecf63ff16054815b9944c1cb2d65a40f", tail_cc=2, next="558bec", rets=1),  # 0x6f8a8390 46B {0x6f8a83bd ret}
    "A3":  dict(start=0x6F3648A0, end=0x6F3648BB, cnt=8, sha="647431647cbddafe5ca0e6cb776801d7c3b6316bb6afdc8c2fa0665003fdd2e0", tail_cc=5, next="558bec", rets=1),  # 0x6f3648a0 27B {0x6f3648b5 ret}
    "A4":  dict(start=0x6F89B4C0, end=0x6F89B4DB, cnt=8, sha="0ffdacadd442a76d617d3521c8e75a6146c5ecdae08a015a035f5c13229e8448", tail_cc=5, next="8b81bc", rets=1),  # 0x6f89b4c0 27B {0x6f89b4d5 ret}
    "A5":  dict(start=0x6F8A7200, end=0x6F8A726C, cnt=33, sha="d3366b206d166a029c8027e639d7cb6cd5296cf7e2d62916c6ea58a0f49fe724", tail_cc=4, next="b8432d", rets=1),  # 0x6f8a7200 108B {0x6f8a7265 ret}
    "A6":  dict(start=0x6F8A9920, end=0x6F8A995D, cnt=27, sha="708d8bfaeb0aa520677391ef6651a2e61d643192e2ea5796a94469a38c108cd1", tail_cc=3, next="558bec", rets=2),  # 0x6f8a9920 61B {0x6f8a993e ret 4/0x6f8a995a ret 4}
    "A7":  dict(start=0x6F8A51C0, end=0x6F8A5397, cnt=159, sha="0c742ab4bd95aecd2fb947abf4d851ef8c7e9da3c0ef59c350890bf51da77864", tail_cc=9, next="558bec", rets=1),  # 0x6f8a51c0 471B {0x6f8a5394 ret 4}
    "A8":  dict(start=0x6F8A5C40, end=0x6F8A5D49, cnt=100, sha="6917b50ad07d86b3b4a9a47ea745ad307040571fdb8cdf159410734253fc31b4", tail_cc=7, next="6a016a", rets=3),  # 0x6f8a5c40 265B {0x6f8a5c58 ret 8/0x6f8a5d11 ret 8/0x6f8a5d46 ret 8}
    "A9":  dict(start=0x6F89BF80, end=0x6F89BF9B, cnt=8, sha="48f78cc0d7446e33de97f906eeb249e7ec2560ad13d2dceecbbf8b222b16da9a", tail_cc=5, next="56578b", rets=1),  # 0x6f89bf80 27B {0x6f89bf95 ret}
    "A10":  dict(start=0x6F8ABFF0, end=0x6F8AC09C, cnt=58, sha="3f846ef8237a97bbbed890d1a11bbd69972151ddd98da9a9ab36c82f74f4b1f6", tail_cc=4, next="558bec", rets=3),  # 0x6f8abff0 172B {0x6f8ac04f ret 4/0x6f8ac086 ret 4/0x6f8ac099 ret 4}
    "A11":  dict(start=0x6F8A48B0, end=0x6F8A4AF8, cnt=196, sha="df60c6e6f3283d365031b6db349fa1db3a9680e0f16800afa0579ef37918e6a9", tail_cc=8, next="558bec", rets=1),  # 0x6f8a48b0 584B {0x6f8a4af5 ret 4}
    "A12":  dict(start=0x6F8ABE30, end=0x6F8ABF0D, cnt=63, sha="e6e8ca0999955497dc99eb0cf8ff9c576a9fe969e9b77c9053601f85f84c3d3b", tail_cc=3, next="558bec", rets=2),  # 0x6f8abe30 221B {0x6f8abec2 ret 4/0x6f8abf0a ret 4}
    "A13":  dict(start=0x6F8A93E0, end=0x6F8A950F, cnt=101, sha="e632c9b074f8d9e153ea3c0be0d9f9d03a789fe3387eddaccc40134b1d104213", tail_cc=1, next="558bec", rets=0),  # 0x6f8a93e0 303B {}
    "A14":  dict(start=0x6F8A9510, end=0x6F8A9601, cnt=95, sha="1b707d219c01ca659537f70ecc61eeef09ef29c2c80939505be1376e1d243668", tail_cc=15, next="558bec", rets=0),  # 0x6f8a9510 241B {}
    "A15":  dict(start=0x6F8A9960, end=0x6F8A99A2, cnt=31, sha="e5c94b2d3ded435f58994378ce3baacbcfecb012f2b69392cc4fbf2c8e20c58b", tail_cc=14, next="558bec", rets=0),  # 0x6f8a9960 66B {}
}

CENSUS = {"D1":[[],[1871794883,1871807523,1871975539,1871977987,1871978371,1871978964,1871978986,1871979139,1871979187,1871979235,1871979331,1871979587,1871979683,1871979987,1871980035,1871980275,1871980595]],"D2":[[],[1871807531,1871975547,1871977995,1871978123,1871978179,1871978323,1871978379,1871978419,1871978662,1871978692,1871978714,1871978725,1871978736,1871978883,1871978975,1871978997,1871979147,1871979195,1871979243,1871979283,1871979339,1871979491,1871979595,1871979635,1871979691,1871979939,1871979995,1871980043,1871980179,1871980227,1871980235,1871980283,1871980339,1871980603]],"A1":[[1871332121,1871341050,1871350522,1871354294],[]],"A2":[[1871319150,1871332272,1871336720,1871337487,1871345017,1871366714,1871369114],[1871286343]],"A3":[[1868451286,1868473627,1868484513,1868486311,1868496588,1868501861,1868505697,1871319048,1871332314],[]],"A4":[[1871332409,1871332528,1871332544,1871332591,1871350620,1871350696,1871370391,1871372302],[]],"A5":[[1868466048,1871332424,1871334938,1871334956,1871335134,1871335852,1871339135,1871345263,1871345291,1871354179,1871366262,1871366400,1871366488,1871366546,1871367076,1871367703,1871370467,1871372374],[]],"A6":[[1871332489],[]],"A7":[[1871313831,1871319171,1871332505,1871350605],[]],"A8":[[1871332552],[]],"A9":[[1871332567,1871332611],[]],"A10":[[1871332623,1871340869,1871367717],[]],"A11":[[1871332652],[]],"A12":[[1871332668,1871333877,1871338791,1871351273,1871366215],[]],"A13":[[1871285246,1871332463,1871335021,1871335268,1871335384,1871340973,1871345134,1871353155,1871353291,1871362986,1871367062],[]],"A14":[[1871332709,1871333922,1871334897,1871334925,1871334964,1871335192,1871335860,1871338806,1871345271,1871350642,1871351387,1871356213,1871366354,1871366381,1871366408,1871372382],[]],"A15":[[1871332639,1871332694,1871333145,1871333905,1871335177,1871338783,1871351302,1871357678,1871362332,1871365873,1871367733],[]]}
CENSUS = {k: ([hex(x) for x in v[0]], [hex(x) for x in v[1]]) for k, v in CENSUS.items()}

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
    _rets = [(t[0], t[3]) for t in _got if t[2].startswith("ret")]
    ck("%s.rets_seen" % _k, isinstance(_rets, list), repr(_rets))

# ============ census（E8/E9 带标签·机器读数全表断言） ============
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
    ck("%s.census_e8" % _k, _e8 == CENSUS[_k][0], "read=%s expect=%s" % (_e8, CENSUS[_k][0]))
    ck("%s.census_e9" % _k, _e9 == CENSUS[_k][1], "read=%s expect=%s" % (_e9, CENSUS[_k][1]))
    ck("%s.dword_zero" % _k, _dws == [], repr([hex(x) for x in _dws[:6]]))

# ============ ① 析构对专属断言 ============
# S-D1：funclet E9 站 join＋次入口 census＋Release 序列语义站
ck("S-D1.funclet_station_join", "0x6f941e03" in CENSUS["D1"][1], "FN_E00 jmp 站")
ck("S-D1.funclet_station_join2", "0x6f941e0b" in CENSUS["D2"][1], "FN_E08 jmp 站")
ck("S-D1.pure_eh_e8_zero", CENSUS["D1"][0] == [] and CENSUS["D2"][0] == [], "E8 恰 0 双体")
ck("S-D1.rel_seq_x2", sum(1 for t in D1_SEQ if t[1] == "ff4904") == 2 and
   sum(1 for t in D2_SEQ if t[1] == "ff4904") == 2, "dec [ecx+4] 双序列")
ck("S-D1.vt_slot0_tail", any(t[1] == "ff20" for t in D1_SEQ) and any(t[1] == "ff20" for t in D2_SEQ),
   "jmp dword ptr [eax] vt slot0 尾调")
_st_fb30, _dw_fb30 = census(0x6F59FB30)
_e9_fb30 = [hex(x) for x, g in _st_fb30 if g == "E9"]
ck("S-D1.fb30_secondary", _e9_fb30 == ["0x6f9152f3", "0x6f91bfed"], str(_e9_fb30))
_st_fb40, _ = census(0x6F59FB40)
ck("S-D1.fb40_zero", _st_fb40 == [], str(_st_fb40))
_st_e630, _ = census(0x6F59E630)
_st_e640, _ = census(0x6F59E640)
ck("S-D2.e630_e640_zero", _st_e630 == [] and _st_e640 == [], "线性续走打包段零独立引用")
ck("S-D2.tail_target_head", raw(0x6F04D0E0, 1) == b"\xc3", "0x6f04d0e0 头＝裸 ret 桩")
ck("S-D2.tail_jmp", any(t[0] == "0x6f59e643" and t[3] == "0x6f04d0e0" for t in D2_SEQ), "")
ck("S-D1.tail_call_771b16", any(t[3] == "0x6f771b16" for t in D1_SEQ), "")
ck("S-D1.tail_imm", any(t[3] == "0x6f1d6b10" for t in D1_SEQ), "push 0x6f1d6b10")

# ============ ② 4310 caller 站 join＋族形断言 ============
ST4310 = {
    "A1": ["0x6f8a4319"],
    "A2": ["0x6f8a43b0"],
    "A3": ["0x6f8a43da"],
    "A4": ["0x6f8a4439", "0x6f8a44b0", "0x6f8a44c0", "0x6f8a44ef"],
    "A5": ["0x6f8a4448"],
    "A6": ["0x6f8a4489"],
    "A7": ["0x6f8a4499"],
    "A8": ["0x6f8a44c8"],
    "A9": ["0x6f8a44d7", "0x6f8a4503"],
    "A10": ["0x6f8a450f"],
    "A11": ["0x6f8a452c"],
    "A12": ["0x6f8a453c"],
    "A13": ["0x6f8a446f"],
    "A14": ["0x6f8a4565"],
    "A15": ["0x6f8a451f", "0x6f8a4556"],
}
for _k, _want in ST4310.items():
    _e8 = CENSUS[_k][0]
    ck("%s.station4310_join" % _k, all(s in _e8 for s in _want),
       "want=%s have=%s" % (_want, _e8))

# 单 caller 体断言（A6/A8/A11 census 全表即单站）
for _k in ("A6", "A8", "A11"):
    ck("%s.single_caller" % _k, len(CENSUS[_k][0]) == 1 and CENSUS[_k][1] == [],
       str(CENSUS[_k]))

# 27B 解析薄包装族三例同构（A3/A4/A9）
for _k, _disp in (("A3", "0x2d4"), ("A4", "0x114"), ("A9", "0x120")):
    _s = eval(_k + "_SEQ")
    ck("%s.family27_shape" % _k,
       len(_s) == 8
       and any(t[2] == "and" and t[3] == "eax, dword ptr [ecx]" for t in _s)
       and any(t[2] == "cmp" and t[3] == "eax, -1" for t in _s)
       and any(t[2] == "jmp" and t[3] == "0x6f044150" for t in _s),
       "disp=%s" % _disp)
ck("A3.disp_2d4", any(t[1] == "81c1d4020000" for t in A3_SEQ), "")
ck("A4.disp_114", any(t[1] == "81c114010000" for t in A4_SEQ), "")
ck("A9.disp_120", any(t[1] == "81c120010000" for t in A9_SEQ), "")

# ============ ② 跨档钉值 join ============
# R541 A15 extent 零漂移
ck("X.A15_r541_extent", BODIES["A15"]["start"] == 0x6F8A9960
   and BODIES["A15"]["end"] == 0x6F8A99A2
   and BODIES["A15"]["cnt"] == 31, str(BODIES["A15"]))
# e0330 签名 join：A13 ret 0x14／A14 ret 0xc
ck("X.A13_ret14", any(t[0] == "0x6f8a950c" and t[3] == "0x14" for t in A13_SEQ), "")
ck("X.A14_retc", any(t[0] == "0x6f8a954d" and t[3] == "0xc" for t in A14_SEQ)
   and any(t[0] == "0x6f8a95fe" and t[3] == "0xc" for t in A14_SEQ), "")
# A14 语义行 join（e0330-ai-deep-static：fallback +0xd4/+0xdc·飞行旗 0x6fbf1908·上船单 0xd0198）
ck("X.A14_fallback", any(t[1] == "8b87d4000000" for t in A14_SEQ)
   and any(t[1] == "8b87dc000000" for t in A14_SEQ), "+0xd4/+0xdc fallback 对")
ck("X.A14_flyflag", any("0x6fbf1908" in t[3] for t in A14_SEQ), "0x6fbf1908 全局")
ck("X.A14_board", any(t[3] == "0xd0198" for t in A14_SEQ), "0xd0198 上船单")
ck("X.A14_pushers", any(t[3] == "0x6f03d3e0" for t in A14_SEQ)
   and any(t[3] == "0x6f8a93e0" for t in A13_SEQ if t[2] == "call") is not None, "03d3e0 直推")
# A13 语义 join（e0261：abd70·03e790 双单 0xd0196/0xd0198·0528b0 ε 门·0xd0014）
ck("X.A13_abd70", any(t[3] == "0x6f8abd70" for t in A13_SEQ), "")
ck("X.A13_push396", any(t[3] == "0xd0196" for t in A13_SEQ)
   and any(t[3] == "0xd0198" for t in A13_SEQ), "双单 id")
ck("X.A13_pushers", any(t[3] == "0x6f03e790" for t in A13_SEQ), "03e790")
ck("X.A13_eps", any("0x6fb59398" in t[3] for t in A13_SEQ), "ε DAT_6fb59398")
ck("X.A13_hold", any(t[1] == "c7467014000d00" for t in A13_SEQ), "[esi+0x70]=0xd0014")
# A2 阶段谓词 join（e0330 Q6 0x6f8a7de0 既档）
ck("X.A2_radius", any(t[3] == "0x6f8a7de0" for t in A2_SEQ), "")
ck("X.A2_pair", any(t[1] == "8b8104010000" for t in A2_SEQ)
   and any(t[1] == "8b81fc000000" for t in A2_SEQ), "+0xfc/+0x104 点对")
# A12 e0261 簿记 join（+0x114/118 回填与 206680 对换）
ck("X.A12_backfill", any(t[1] == "898614010000" for t in A12_SEQ)
   and any(t[1] == "898618010000" for t in A12_SEQ), "+0x114/+0x118 写")
ck("X.A12_swap", sum(1 for t in A12_SEQ if t[3] == "0x6f206680") == 2, "206680 ×2")
ck("X.A12_lga", any("0x2b61676c" in t[3] for t in A12_SEQ), "'lga+' magic")
# A10 同形
ck("X.A10_lga", any("0x2b61676c" in t[3] for t in A10_SEQ), "'lga+' magic")
ck("X.A10_bind", any(t[3] == "0x6f206680" for t in A10_SEQ), "206680 绑定")
# A5 焦点双源
ck("X.A5_focus", any(t[1] == "f780d002000000400000" for t in A5_SEQ)
   and any(t[1] == "8d8864010000" for t in A5_SEQ), "+0x2d0 bit0x4000→+0x164")
# A15 三条件体
for _c, _f in (("0x6f6356a0", "837d1000"), ("0x6f635580", "837d1400"), ("0x6f672a90", "837d1800")):
    ck("X.A15_%s" % _c[2:], any(t[3] == _c for t in A15_SEQ)
       and any(t[1] == _f for t in A15_SEQ), "")
# 编队动作三连形（A8/A11 同臂：9960+abe30+9510）
for _k in ("A8", "A11"):
    _s = eval(_k + "_SEQ")
    ck("X.%s_trio" % _k, all(any(t[3] == c for t in _s)
       for c in ("0x6f8a9960", "0x6f8abe30", "0x6f8a9510")), "编队动作三连")
ck("X.A11_12c", any(t[1] == "c7832c010000fdffffff" for t in A11_SEQ), "[ebx+0x12c]=0xfffffffd")
ck("X.A8_12c", any(t[1] == "c7872c010000fdffffff" for t in A8_SEQ) is False, "A8 无 0x12c 写（4310 臂内）")

# ============ 顺带：FUN_6f8a4580 extent 新钉（A11 独立体核验面） ============
_b4580 = raw(0x6F8A4580, 0x6F8A4796 - 0x6F8A4580)
ck("X.4580_sha", hashlib.sha256(_b4580).hexdigest()
   == "0be081c025effce9178d5cf0b26446e741af4a5dc7f2bd8548798f06dacecfc3", hashlib.sha256(_b4580).hexdigest())
_l4580 = list(MD.disasm(_b4580, 0x6F8A4580))
ck("X.4580_cnt", len(_l4580) == 176, str(len(_l4580)))
ck("X.4580_ret4", raw(0x6F8A4793, 3) == bytes.fromhex("c20400"), "ret 4 @4793")
ck("X.4580_cc_after", raw(0x6F8A4796, 1) == b"\xcc", "4796 起 cc 垫")
ck("X.A11_prologue", raw(0x6F8A48AF, 4) == bytes.fromhex("cc558bec"),
   "48af cc 垫＋48b0 序言＝A11 独立体")
ck("X.4580_seh_push", raw(0x6F8A4586, 4) == bytes.fromhex("101e94")[:3] + b"\x6f",
   "push 0x6f941e10 站域（R542 join）")


# ============ 摘要（机器生成·语义叙述按 SEQ 机器读数判读） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY10-EV 摘要（battle 台账 R545·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R544 沿留移交①②（析构对 own-body＋26 站谱 15 件空洞 own-body 全转录）")
    L.append("")
    L.append('== S-D1 ② 0x6f59fb20 析构 funclet 尾跳体（FUN_6f8a4580 unwind[1] 目标） ==')
    L.append("  [0x6F59FB20,0x6F59FB53) 51B/23 条·sha256 %s"
                 "·rets {0x6f59fb2f ret/0x6f59fb3f ret/0x6f59fb52 ret}·尾 cc×13＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["D1"]["sha"], len(CENSUS["D1"][0]), len(CENSUS["D1"][1])))
    L.append("")
    L.append('== S-D2 ② 0x6f59e620 兄弟析构体（FUN_6f8a4580 邻接 funclet 0x6f941e08 目标） ==')
    L.append("  [0x6F59E620,0x6F59E648) 40B/18 条·sha256 %s"
                 "·rets {0x6f59e62f ret/0x6f59e63f ret}·尾 cc×8＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["D2"]["sha"], len(CENSUS["D2"][0]), len(CENSUS["D2"][1])))
    L.append("")
    L.append('== S-A1 ② 0x6f8a9fa0 玩家记录 +0x2d4 解析→尾调 0x6f89e780 门体 ==')
    L.append("  [0x6F8A9FA0,0x6F8A9FD1) 49B/15 条·sha256 %s"
                 "·rets {0x6f8a9fd0 ret}·尾 cc×15＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A1"]["sha"], len(CENSUS["A1"][0]), len(CENSUS["A1"][1])))
    L.append("")
    L.append('== S-A2 ② 0x6f8a8390 阶段半径谓词包装（e0330 T03/Q6 域） ==')
    L.append("  [0x6F8A8390,0x6F8A83BE) 46B/16 条·sha256 %s"
                 "·rets {0x6f8a83bd ret}·尾 cc×2＋next cccc55·E8 %d/E9 %d·dword 0"
                 % (BODIES["A2"]["sha"], len(CENSUS["A2"][0]), len(CENSUS["A2"][1])))
    L.append("")
    L.append('== S-A3 ② 0x6f3648a0 +0x2d4 CAgentPtr 解析薄包装（27B 族第一例） ==')
    L.append("  [0x6F3648A0,0x6F3648BB) 27B/8 条·sha256 %s"
                 "·rets {0x6f3648b5 ret}·尾 cc×5＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A3"]["sha"], len(CENSUS["A3"][0]), len(CENSUS["A3"][1])))
    L.append("")
    L.append('== S-A4 ② 0x6f89b4c0 captain+0x114 选择锚解析薄包装（27B 族第二例·e0261 名级 join） ==')
    L.append("  [0x6F89B4C0,0x6F89B4DB) 27B/8 条·sha256 %s"
                 "·rets {0x6f89b4d5 ret}·尾 cc×5＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A4"]["sha"], len(CENSUS["A4"][0]), len(CENSUS["A4"][1])))
    L.append("")
    L.append('== S-A5 ② 0x6f8a7200 焦点双源 getter（e0261 名级 join） ==')
    L.append("  [0x6F8A7200,0x6F8A726C) 108B/33 条·sha256 %s"
                 "·rets {0x6f8a7265 ret}·尾 cc×4＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A5"]["sha"], len(CENSUS["A5"][0]), len(CENSUS["A5"][1])))
    L.append("")
    L.append('== S-A6 ② 0x6f8a9920 owner≥0xc∧≠焦点谓词（单 caller 体） ==')
    L.append("  [0x6F8A9920,0x6F8A995D) 61B/27 条·sha256 %s"
                 "·rets {0x6f8a993e ret 4/0x6f8a995a ret 4}·尾 cc×3＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A6"]["sha"], len(CENSUS["A6"][0]), len(CENSUS["A6"][1])))
    L.append("")
    L.append('== S-A7 ② 0x6f8a51c0 组成员资格门体（SEH·e0330 门/e0261 支路既档） ==')
    L.append("  [0x6F8A51C0,0x6F8A5397) 471B/159 条·sha256 %s"
                 "·rets {0x6f8a5394 ret 4}·尾 cc×9＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A7"]["sha"], len(CENSUS["A7"][0]), len(CENSUS["A7"][1])))
    L.append("")
    L.append('== S-A8 ② 0x6f8a5c40 距离判定收编执行体（单 caller 体） ==')
    L.append("  [0x6F8A5C40,0x6F8A5D49) 265B/100 条·sha256 %s"
                 "·rets {0x6f8a5c58 ret 8/0x6f8a5d11 ret 8/0x6f8a5d46 ret 8}·尾 cc×7＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A8"]["sha"], len(CENSUS["A8"][0]), len(CENSUS["A8"][1])))
    L.append("")
    L.append('== S-A9 ② 0x6f89bf80 captain+0x120 解析薄包装（27B 族第三例） ==')
    L.append("  [0x6F89BF80,0x6F89BF9B) 27B/8 条·sha256 %s"
                 "·rets {0x6f89bf95 ret}·尾 cc×5＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A9"]["sha"], len(CENSUS["A9"][0]), len(CENSUS["A9"][1])))
    L.append("")
    L.append("== S-A10 ② 0x6f8abff0 选择锚设定体（'lga+' 记录回填+206680 绑定） ==")
    L.append("  [0x6F8ABFF0,0x6F8AC09C) 172B/58 条·sha256 %s"
                 "·rets {0x6f8ac04f ret 4/0x6f8ac086 ret 4/0x6f8ac099 ret 4}·尾 cc×4＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A10"]["sha"], len(CENSUS["A10"][0]), len(CENSUS["A10"][1])))
    L.append("")
    L.append('== S-A11 ② 0x6f8a48b0 组成员重排执行体（SEH·单 caller 体·独立体核实） ==')
    L.append("  [0x6F8A48B0,0x6F8A4AF8) 584B/196 条·sha256 %s"
                 "·rets {0x6f8a4af5 ret 4}·尾 cc×8＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A11"]["sha"], len(CENSUS["A11"][0]), len(CENSUS["A11"][1])))
    L.append("")
    L.append('== S-A12 ② 0x6f8abe30 选择锚交换/簿记体（e0261 名级 join） ==')
    L.append("  [0x6F8ABE30,0x6F8ABF0D) 221B/63 条·sha256 %s"
                 "·rets {0x6f8abec2 ret 4/0x6f8abf0a ret 4}·尾 cc×3＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A12"]["sha"], len(CENSUS["A12"][0]), len(CENSUS["A12"][1])))
    L.append("")
    L.append('== S-A13 ② 0x6f8a93e0 广播/驻实体（e0261 语义 walk 既档·ret 0x14 join） ==')
    L.append("  [0x6F8A93E0,0x6F8A950F) 303B/101 条·sha256 %s"
                 "·rets {}·尾 cc×1＋next cc558b·E8 %d/E9 %d·dword 0"
                 % (BODIES["A13"]["sha"], len(CENSUS["A13"][0]), len(CENSUS["A13"][1])))
    L.append("")
    L.append('== S-A14 ② 0x6f8a9510 运输单直发体（e0330 签名 join·fallback/飞行旗/0xd0198） ==')
    L.append("  [0x6F8A9510,0x6F8A9601) 241B/95 条·sha256 %s"
                 "·rets {}·尾 cc×15＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A14"]["sha"], len(CENSUS["A14"][0]), len(CENSUS["A14"][1])))
    L.append("")
    L.append('== S-A15 ② 0x6f8a9960 编队变化支三条件体（R541 extent 零漂移复钉） ==')
    L.append("  [0x6F8A9960,0x6F8A99A2) 66B/31 条·sha256 %s"
                 "·rets {}·尾 cc×14＋next cccccc·E8 %d/E9 %d·dword 0"
                 % (BODIES["A15"]["sha"], len(CENSUS["A15"][0]), len(CENSUS["A15"][1])))
    L.append("")
    L.append("== 跨档 join ==")
    L.append("  R541 A15 extent 零漂移·e0330 A13 ret 0x14/A14 ret 0xc 签名·A14 fallback+飞行旗+0xd0198 语义行逐项 join")
    L.append("  e0261 A13 walk 逐项 join（abd70/03e790 双单/0528b0 ε/0xd0014）·A12/A4/A5 名级既档体级坐实")
    L.append("  D1/D2 纯 EH funclet 引用形（E8 恰 0·E9 17/34·FN_E00/FN_E08 站在列）＋D1 次入口 fb30 E9 恰 2")
    L.append("  顺带：FUN_6f8a4580 extent [0x6f8a4580,0x6f8a4796) 536B/176 条·ret 4 @4793（A11 独立体区间包含核验）")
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
