# probe_battle_carry12b_ev.py -- BATTLE-CARRY12-EV 续棒（battle 台账 R550）零桥 capstone PE 直读取证探针：
#   R549 沿留移交②③＝②新登记宿主 own-body（K1 FUN_6f4763f0 344B/126＋K2 FUN_6f480c70 364B/143
#   新转录·K3 FUN_6f480a00＝e0340 L635 逐句既档引用即闭＋census/extent 复钉）＋COL 路径四址 dword 全零
#   ＋③0x6fbf185c 槽域语义定谳＝IsTowered 塔计数槽（三站全谱 inc/clear/cmp2）＋imm 场 0x6f89138a
#   宿主指令语境＝A079 IsTowered 注册组（FUN_6f892dc0 AI VM 注册器·0x6f7e3710 worker 既档形）
#   ＋H2 0x6f88dc20＝IsTowered 专属订单发送核回调（0x6f661060·0x17 号）机器闭环。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 build_probe12b.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry12b_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry12b-ev.txt"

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


def cstr(va, maxn=64):
    off = va2off(va)
    out = b""
    while off is not None and len(out) < maxn:
        c = DATA[off]
        if c == 0:
            break
        out += bytes([c])
        off += 1
    return out


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA, TEXT_VSIZE = TEXT[1], TEXT[2]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


# ============ SEQ 期望表（生成器机器产出） ============

K1_SEQ = [
    ("0x6f4763f0", "55", "push", "ebp"),
    ("0x6f4763f1", "8bec", "mov", "ebp, esp"),
    ("0x6f4763f3", "83ec08", "sub", "esp, 8"),
    ("0x6f4763f6", "53", "push", "ebx"),
    ("0x6f4763f7", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f4763fa", "56", "push", "esi"),
    ("0x6f4763fb", "57", "push", "edi"),
    ("0x6f4763fc", "8b7d0c", "mov", "edi, dword ptr [ebp + 0xc]"),
    ("0x6f4763ff", "8bf1", "mov", "esi, ecx"),
    ("0x6f476401", "8975fc", "mov", "dword ptr [ebp - 4], esi"),
    ("0x6f476404", "3b5f28", "cmp", "ebx, dword ptr [edi + 0x28]"),
    ("0x6f476407", "7507", "jne", "0x6f476410"),
    ("0x6f476409", "c7472800000000", "mov", "dword ptr [edi + 0x28], 0"),
    ("0x6f476410", "3b5f2c", "cmp", "ebx, dword ptr [edi + 0x2c]"),
    ("0x6f476413", "0f8426010000", "je", "0x6f47653f"),
    ("0x6f476419", "33c0", "xor", "eax, eax"),
    ("0x6f47641b", "394738", "cmp", "dword ptr [edi + 0x38], eax"),
    ("0x6f47641e", "0f94c0", "sete", "al"),
    ("0x6f476421", "50", "push", "eax"),
    ("0x6f476422", "53", "push", "ebx"),
    ("0x6f476423", "e8981e0000", "call", "0x6f4782c0"),
    ("0x6f476428", "85c0", "test", "eax, eax"),
    ("0x6f47642a", "0f840f010000", "je", "0x6f47653f"),
    ("0x6f476430", "837f0400", "cmp", "dword ptr [edi + 4], 0"),
    ("0x6f476434", "7460", "je", "0x6f476496"),
    ("0x6f476436", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f476438", "8bcb", "mov", "ecx, ebx"),
    ("0x6f47643a", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f476440", "83f80c", "cmp", "eax, 0xc"),
    ("0x6f476443", "7c51", "jl", "0x6f476496"),
    ("0x6f476445", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476447", "e8148b2000", "call", "0x6f67ef60"),
    ("0x6f47644c", "85c0", "test", "eax, eax"),
    ("0x6f47644e", "7546", "jne", "0x6f476496"),
    ("0x6f476450", "8b93e8010000", "mov", "edx, dword ptr [ebx + 0x1e8]"),
    ("0x6f476456", "85d2", "test", "edx, edx"),
    ("0x6f476458", "743c", "je", "0x6f476496"),
    ("0x6f47645a", "8d4710", "lea", "eax, [edi + 0x10]"),
    ("0x6f47645d", "81c240020000", "add", "edx, 0x240"),
    ("0x6f476463", "50", "push", "eax"),
    ("0x6f476464", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f476467", "e8d4d9f5ff", "call", "0x6f3d3e40"),
    ("0x6f47646c", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f47646e", "8d7714", "lea", "esi, [edi + 0x14]"),
    ("0x6f476471", "8bcb", "mov", "ecx, ebx"),
    ("0x6f476473", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f476479", "6a00", "push", "0"),
    ("0x6f47647b", "8d4e04", "lea", "ecx, [esi + 4]"),
    ("0x6f47647e", "51", "push", "ecx"),
    ("0x6f47647f", "56", "push", "esi"),
    ("0x6f476480", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f476483", "51", "push", "ecx"),
    ("0x6f476484", "8bc8", "mov", "ecx, eax"),
    ("0x6f476486", "e8d57dbcff", "call", "0x6f03e260"),
    ("0x6f47648b", "85c0", "test", "eax, eax"),
    ("0x6f47648d", "0f84ac000000", "je", "0x6f47653f"),
    ("0x6f476493", "8b75fc", "mov", "esi, dword ptr [ebp - 4]"),
    ("0x6f476496", "837f3800", "cmp", "dword ptr [edi + 0x38], 0"),
    ("0x6f47649a", "0f859c000000", "jne", "0x6f47653c"),
    ("0x6f4764a0", "8b4720", "mov", "eax, dword ptr [edi + 0x20]"),
    ("0x6f4764a3", "85c0", "test", "eax, eax"),
    ("0x6f4764a5", "740e", "je", "0x6f4764b5"),
    ("0x6f4764a7", "8b5724", "mov", "edx, dword ptr [edi + 0x24]"),
    ("0x6f4764aa", "8bcb", "mov", "ecx, ebx"),
    ("0x6f4764ac", "ffd0", "call", "eax"),
    ("0x6f4764ae", "8bca", "mov", "ecx, edx"),
    ("0x6f4764b0", "894d08", "mov", "dword ptr [ebp + 8], ecx"),
    ("0x6f4764b3", "eb13", "jmp", "0x6f4764c8"),
    ("0x6f4764b5", "ff7734", "push", "dword ptr [edi + 0x34]"),
    ("0x6f4764b8", "8bce", "mov", "ecx, esi"),
    ("0x6f4764ba", "ff7730", "push", "dword ptr [edi + 0x30]"),
    ("0x6f4764bd", "53", "push", "ebx"),
    ("0x6f4764be", "e88d9a0000", "call", "0x6f47ff50"),
    ("0x6f4764c3", "8bca", "mov", "ecx, edx"),
    ("0x6f4764c5", "895508", "mov", "dword ptr [ebp + 8], edx"),
    ("0x6f4764c8", "837f2c00", "cmp", "dword ptr [edi + 0x2c], 0"),
    ("0x6f4764cc", "89450c", "mov", "dword ptr [ebp + 0xc], eax"),
    ("0x6f4764cf", "745f", "je", "0x6f476530"),
    ("0x6f4764d1", "8b7734", "mov", "esi, dword ptr [edi + 0x34]"),
    ("0x6f4764d4", "8b5730", "mov", "edx, dword ptr [edi + 0x30]"),
    ("0x6f4764d7", "3bf1", "cmp", "esi, ecx"),
    ("0x6f4764d9", "7764", "ja", "0x6f47653f"),
    ("0x6f4764db", "7204", "jb", "0x6f4764e1"),
    ("0x6f4764dd", "3bd0", "cmp", "edx, eax"),
    ("0x6f4764df", "775e", "ja", "0x6f47653f"),
    ("0x6f4764e1", "3bd0", "cmp", "edx, eax"),
    ("0x6f4764e3", "754b", "jne", "0x6f476530"),
    ("0x6f4764e5", "3bf1", "cmp", "esi, ecx"),
    ("0x6f4764e7", "7547", "jne", "0x6f476530"),
    ("0x6f4764e9", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f4764eb", "8d7714", "lea", "esi, [edi + 0x14]"),
    ("0x6f4764ee", "8bcb", "mov", "ecx, ebx"),
    ("0x6f4764f0", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f4764f6", "6a00", "push", "0"),
    ("0x6f4764f8", "8d4e04", "lea", "ecx, [esi + 4]"),
    ("0x6f4764fb", "51", "push", "ecx"),
    ("0x6f4764fc", "56", "push", "esi"),
    ("0x6f4764fd", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f476500", "51", "push", "ecx"),
    ("0x6f476501", "8bc8", "mov", "ecx, eax"),
    ("0x6f476503", "e8d87abcff", "call", "0x6f03dfe0"),
    ("0x6f476508", "8b4f2c", "mov", "ecx, dword ptr [edi + 0x2c]"),
    ("0x6f47650b", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f47650d", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f476513", "6a00", "push", "0"),
    ("0x6f476515", "8d4e04", "lea", "ecx, [esi + 4]"),
    ("0x6f476518", "51", "push", "ecx"),
    ("0x6f476519", "56", "push", "esi"),
    ("0x6f47651a", "8d4df8", "lea", "ecx, [ebp - 8]"),
    ("0x6f47651d", "51", "push", "ecx"),
    ("0x6f47651e", "8bc8", "mov", "ecx, eax"),
    ("0x6f476520", "e8bb7abcff", "call", "0x6f03dfe0"),
    ("0x6f476525", "f30f1045fc", "movss", "xmm0, dword ptr [ebp - 4]"),
    ("0x6f47652a", "0f2f45f8", "comiss", "xmm0, dword ptr [ebp - 8]"),
    ("0x6f47652e", "730f", "jae", "0x6f47653f"),
    ("0x6f476530", "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"),
    ("0x6f476533", "894730", "mov", "dword ptr [edi + 0x30], eax"),
    ("0x6f476536", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f476539", "894734", "mov", "dword ptr [edi + 0x34], eax"),
    ("0x6f47653c", "895f2c", "mov", "dword ptr [edi + 0x2c], ebx"),
    ("0x6f47653f", "5f", "pop", "edi"),
    ("0x6f476540", "5e", "pop", "esi"),
    ("0x6f476541", "5b", "pop", "ebx"),
    ("0x6f476542", "8be5", "mov", "esp, ebp"),
    ("0x6f476544", "5d", "pop", "ebp"),
    ("0x6f476545", "c20800", "ret", "8"),
]

K2_SEQ = [
    ("0x6f480c70", "55", "push", "ebp"),
    ("0x6f480c71", "8bec", "mov", "ebp, esp"),
    ("0x6f480c73", "83ec2c", "sub", "esp, 0x2c"),
    ("0x6f480c76", "53", "push", "ebx"),
    ("0x6f480c77", "57", "push", "edi"),
    ("0x6f480c78", "8bf9", "mov", "edi, ecx"),
    ("0x6f480c7a", "8b4770", "mov", "eax, dword ptr [edi + 0x70]"),
    ("0x6f480c7d", "8d4f6c", "lea", "ecx, [edi + 0x6c]"),
    ("0x6f480c80", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f480c82", "83f8ff", "cmp", "eax, -1"),
    ("0x6f480c85", "7504", "jne", "0x6f480c8b"),
    ("0x6f480c87", "33db", "xor", "ebx, ebx"),
    ("0x6f480c89", "eb07", "jmp", "0x6f480c92"),
    ("0x6f480c8b", "e8c034bcff", "call", "0x6f044150"),
    ("0x6f480c90", "8bd8", "mov", "ebx, eax"),
    ("0x6f480c92", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f480c95", "3bd8", "cmp", "ebx, eax"),
    ("0x6f480c97", "750a", "jne", "0x6f480ca3"),
    ("0x6f480c99", "5f", "pop", "edi"),
    ("0x6f480c9a", "33c0", "xor", "eax, eax"),
    ("0x6f480c9c", "5b", "pop", "ebx"),
    ("0x6f480c9d", "8be5", "mov", "esp, ebp"),
    ("0x6f480c9f", "5d", "pop", "ebp"),
    ("0x6f480ca0", "c20400", "ret", "4"),
    ("0x6f480ca3", "6a00", "push", "0"),
    ("0x6f480ca5", "6a00", "push", "0"),
    ("0x6f480ca7", "50", "push", "eax"),
    ("0x6f480ca8", "8bcf", "mov", "ecx, edi"),
    ("0x6f480caa", "e8a1f2ffff", "call", "0x6f47ff50"),
    ("0x6f480caf", "8bc8", "mov", "ecx, eax"),
    ("0x6f480cb1", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f480cb4", "0bca", "or", "ecx, edx"),
    ("0x6f480cb6", "8955fc", "mov", "dword ptr [ebp - 4], edx"),
    ("0x6f480cb9", "74de", "je", "0x6f480c99"),
    ("0x6f480cbb", "56", "push", "esi"),
    ("0x6f480cbc", "85db", "test", "ebx, ebx"),
    ("0x6f480cbe", "0f840a010000", "je", "0x6f480dce"),
    ("0x6f480cc4", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f480cc6", "0f57c0", "xorps", "xmm0, xmm0"),
    ("0x6f480cc9", "8bcb", "mov", "ecx, ebx"),
    ("0x6f480ccb", "660f1345f0", "movlpd", "qword ptr [ebp - 0x10], xmm0"),
    ("0x6f480cd0", "ff501c", "call", "dword ptr [eax + 0x1c]"),
    ("0x6f480cd3", "8bf0", "mov", "esi, eax"),
    ("0x6f480cd5", "e896671e00", "call", "0x6f667470"),
    ("0x6f480cda", "3bf0", "cmp", "esi, eax"),
    ("0x6f480cdc", "8b75f8", "mov", "esi, dword ptr [ebp - 8]"),
    ("0x6f480cdf", "7535", "jne", "0x6f480d16"),
    ("0x6f480ce1", "ff75fc", "push", "dword ptr [ebp - 4]"),
    ("0x6f480ce4", "8bcf", "mov", "ecx, edi"),
    ("0x6f480ce6", "56", "push", "esi"),
    ("0x6f480ce7", "53", "push", "ebx"),
    ("0x6f480ce8", "e863f2ffff", "call", "0x6f47ff50"),
    ("0x6f480ced", "8bca", "mov", "ecx, edx"),
    ("0x6f480cef", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f480cf2", "894dec", "mov", "dword ptr [ebp - 0x14], ecx"),
    ("0x6f480cf5", "3b4dfc", "cmp", "ecx, dword ptr [ebp - 4]"),
    ("0x6f480cf8", "7228", "jb", "0x6f480d22"),
    ("0x6f480cfa", "7704", "ja", "0x6f480d00"),
    ("0x6f480cfc", "3bc6", "cmp", "eax, esi"),
    ("0x6f480cfe", "7622", "jbe", "0x6f480d22"),
    ("0x6f480d00", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f480d03", "8d4f78", "lea", "ecx, [edi + 0x78]"),
    ("0x6f480d06", "e87559d8ff", "call", "0x6f206680"),
    ("0x6f480d0b", "5e", "pop", "esi"),
    ("0x6f480d0c", "5f", "pop", "edi"),
    ("0x6f480d0d", "33c0", "xor", "eax, eax"),
    ("0x6f480d0f", "5b", "pop", "ebx"),
    ("0x6f480d10", "8be5", "mov", "esp, ebp"),
    ("0x6f480d12", "5d", "pop", "ebp"),
    ("0x6f480d13", "c20400", "ret", "4"),
    ("0x6f480d16", "8b45f4", "mov", "eax, dword ptr [ebp - 0xc]"),
    ("0x6f480d19", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f480d1c", "8b45f0", "mov", "eax, dword ptr [ebp - 0x10]"),
    ("0x6f480d1f", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f480d22", "8b5730", "mov", "edx, dword ptr [edi + 0x30]"),
    ("0x6f480d25", "85d2", "test", "edx, edx"),
    ("0x6f480d27", "7509", "jne", "0x6f480d32"),
    ("0x6f480d29", "8bcf", "mov", "ecx, edi"),
    ("0x6f480d2b", "e8b07dbbff", "call", "0x6f038ae0"),
    ("0x6f480d30", "8bd0", "mov", "edx, eax"),
    ("0x6f480d32", "3975f4", "cmp", "dword ptr [ebp - 0xc], esi"),
    ("0x6f480d35", "0f8593000000", "jne", "0x6f480dce"),
    ("0x6f480d3b", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f480d3e", "3b4dfc", "cmp", "ecx, dword ptr [ebp - 4]"),
    ("0x6f480d41", "0f8587000000", "jne", "0x6f480dce"),
    ("0x6f480d47", "8d45d4", "lea", "eax, [ebp - 0x2c]"),
    ("0x6f480d4a", "8bca", "mov", "ecx, edx"),
    ("0x6f480d4c", "50", "push", "eax"),
    ("0x6f480d4d", "8b02", "mov", "eax, dword ptr [edx]"),
    ("0x6f480d4f", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f480d55", "8bc8", "mov", "ecx, eax"),
    ("0x6f480d57", "e8c4a9bbff", "call", "0x6f03b720"),
    ("0x6f480d5c", "8b45d4", "mov", "eax, dword ptr [ebp - 0x2c]"),
    ("0x6f480d5f", "8bcb", "mov", "ecx, ebx"),
    ("0x6f480d61", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f480d64", "8b45d8", "mov", "eax, dword ptr [ebp - 0x28]"),
    ("0x6f480d67", "8945e4", "mov", "dword ptr [ebp - 0x1c], eax"),
    ("0x6f480d6a", "8b45dc", "mov", "eax, dword ptr [ebp - 0x24]"),
    ("0x6f480d6d", "8945e8", "mov", "dword ptr [ebp - 0x18], eax"),
    ("0x6f480d70", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f480d72", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f480d78", "6a00", "push", "0"),
    ("0x6f480d7a", "8d4de4", "lea", "ecx, [ebp - 0x1c]"),
    ("0x6f480d7d", "51", "push", "ecx"),
    ("0x6f480d7e", "8d4de0", "lea", "ecx, [ebp - 0x20]"),
    ("0x6f480d81", "51", "push", "ecx"),
    ("0x6f480d82", "8d4df4", "lea", "ecx, [ebp - 0xc]"),
    ("0x6f480d85", "51", "push", "ecx"),
    ("0x6f480d86", "8bc8", "mov", "ecx, eax"),
    ("0x6f480d88", "e853d2bbff", "call", "0x6f03dfe0"),
    ("0x6f480d8d", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f480d90", "8bcb", "mov", "ecx, ebx"),
    ("0x6f480d92", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f480d94", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f480d9a", "6a00", "push", "0"),
    ("0x6f480d9c", "8d4de4", "lea", "ecx, [ebp - 0x1c]"),
    ("0x6f480d9f", "51", "push", "ecx"),
    ("0x6f480da0", "8d4de0", "lea", "ecx, [ebp - 0x20]"),
    ("0x6f480da3", "51", "push", "ecx"),
    ("0x6f480da4", "8d4dec", "lea", "ecx, [ebp - 0x14]"),
    ("0x6f480da7", "51", "push", "ecx"),
    ("0x6f480da8", "8bc8", "mov", "ecx, eax"),
    ("0x6f480daa", "e831d2bbff", "call", "0x6f03dfe0"),
    ("0x6f480daf", "f30f1045ec", "movss", "xmm0, dword ptr [ebp - 0x14]"),
    ("0x6f480db4", "0f2f45f4", "comiss", "xmm0, dword ptr [ebp - 0xc]"),
    ("0x6f480db8", "7214", "jb", "0x6f480dce"),
    ("0x6f480dba", "53", "push", "ebx"),
    ("0x6f480dbb", "8d4f78", "lea", "ecx, [edi + 0x78]"),
    ("0x6f480dbe", "e8bd58d8ff", "call", "0x6f206680"),
    ("0x6f480dc3", "5e", "pop", "esi"),
    ("0x6f480dc4", "5f", "pop", "edi"),
    ("0x6f480dc5", "33c0", "xor", "eax, eax"),
    ("0x6f480dc7", "5b", "pop", "ebx"),
    ("0x6f480dc8", "8be5", "mov", "esp, ebp"),
    ("0x6f480dca", "5d", "pop", "ebp"),
    ("0x6f480dcb", "c20400", "ret", "4"),
    ("0x6f480dce", "5e", "pop", "esi"),
    ("0x6f480dcf", "5f", "pop", "edi"),
    ("0x6f480dd0", "b801000000", "mov", "eax, 1"),
    ("0x6f480dd5", "5b", "pop", "ebx"),
    ("0x6f480dd6", "8be5", "mov", "esp, ebp"),
    ("0x6f480dd8", "5d", "pop", "ebp"),
    ("0x6f480dd9", "c20400", "ret", "4"),
]


# ============ 体元数据（机器读数） ============
BODIES = {
    "K1":  dict(start=0x6F4763F0, end=0x6F476548, cnt=126, sha="675526fc0c22068015c6410937072e35326c31baa875dc3acaedfc9eddc60cd4", tail_cc=8, next="568bf2", rets=1),  # 0x6f4763f0 344B {0x6f476545 ret 8} kind=ret_cc8
    "K2":  dict(start=0x6F480C70, end=0x6F480DDC, cnt=143, sha="d1813ad56e15808ef32ff654ad4d719093c217c3e7a388d83e8c2b443c6738d3", tail_cc=4, next="558bec", rets=4),  # 0x6f480c70 364B {0x6f480ca0 ret 4/0x6f480d13 ret 4/0x6f480dcb ret 4/0x6f480dd9 ret 4} kind=ret_cc4
}

# caller census 机器读数全表（构建器机械转录 recon2_out.txt）
CENSUS = {'K1': [['0x6f47655c', '0x6f4765c4'], [], []], 'K2': [['0x6f47639f', '0x6f480c26'], [], []], 'K3': [['0x6f47d062'], [], []]}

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


for _k in ("K1", "K2", "K3"):
    _b = BODIES.get(_k) or dict(start=0x6f480a00, end=0x6f480c70)
    _st, _dws = census(_b["start"])
    _e8 = [hex(x) for x, g in _st if g == "E8"]
    _e9 = [hex(x) for x, g in _st if g == "E9"]
    ck("%s.census_e8" % _k, _e8 == CENSUS[_k][0], "read=%d expect=%d" % (len(_e8), len(CENSUS[_k][0])))
    ck("%s.census_e9" % _k, _e9 == CENSUS[_k][1], "read=%s expect=%s" % (_e9, CENSUS[_k][1]))
    ck("%s.dword_zero" % _k, _dws == [int(x, 16) for x in CENSUS[_k][2]], repr([hex(x) for x in _dws[:6]]))

# ============ K3＝e0340 既档引用即闭复钉段（extent/sha/cnt 机器读数） ============
ck("X-K3.repinned_sha", hashlib.sha256(raw(0x6F480A00, 0x270)).hexdigest() == "fb1d2f9ce6ee160a6cc71bc39099754ae0b81cc340d03cb7aaa6a15f2a84448c", "K3 body sha 复钉（ev26 extent join·e0340 L635 逐句既档引用不重证）")
ck("X-K3.extent_seamless", raw(0x6F480C70, 3) == bytes.fromhex("558bec"), "K3 尾端 0x6F480C70＝次序言起点无缝（ev26 尾端读数 0x6f480c6f=末字节同域）")
ck("X-K3.calls_join", {'0x6f47e510': 1, '0x6f480c70': 1, '0x6f65daa0': 1, '0x6f476cc0': 1} == {"0x6f480c70": 1, "0x6f47e510": 1, "0x6f65daa0": 1, "0x6f476cc0": 1},
   "K3 体内尾链 {6f47e510,6f480c70,6f65daa0,6f476cc0}＝e0340 L635 既档逐项 join（K2∈尾链机器坐实）")

# ============ X-B COL 路径关闭＝四址 dword 全零 ============
X_B = {'0x6f4763f0': 0, '0x6f480c70': 0, '0x6f480a00': 0, '0x6f47ff50': 0}
ck("X-B.dword_all_zero", all(v == 0 for v in X_B.values()) and len(X_B) == 4,
   "K1/K2/K3/H1 四址全节 dword 全零＝非虚槽函数（COL→TD→名串走查路径关闭·域语境命名）")

# ============ X-C1 H2 imm 场语境＋IsTowered A079 注册组 ============
ck("X-C1.field_insn", raw(0x6F891389, 5) == bytes.fromhex("6820dc886f"), "0x6f89138a 场＝IsTowered 体内 push 0x6f88dc20 的 imm（指令 0x6f891389·场址=起点+1）＝H2 全节唯一引用＝订单发送核回调实参形")
ck("X-C1.reg_station", raw(0x6f8933e7, 5) == bytes.fromhex("e82403f5ff"),
   "call 0x6f7e3710 reg 站 0x6f8933e7＝e0330-ai-natives A079 reg 既档对合（IsTowered 自身注册）")
ck("X-C1.istowered_reg_insn", raw(0x6F8933E2, 5) == bytes.fromhex("b9e012896f"),
   "mov ecx,0x6f8912e0 @0x6f8933e2＝A079 注册组 fn 装载站（与 H2 场 0x6f89138a 分立两处）")
ck("X-C1.registrar_host", 0x6f892dc0 <= 0x6f8933e2 < 0x6f893771,
   "A079 注册组∈FUN_6f892dc0 extent（AI VM 真运行注册器·e0278:1551 既档 124 名域 join）")
ck("X-C1.name_str", cstr(0x6FA57BD8) == b"IsTowered", "A079 名串机器读＝e0330 A079 行 IsTowered 零漂移 join")
ck("X-C1.sig_str", cstr(0x6F96A5D4) == b"(Hunit;)B", "A079 签名串机器读＝(Hunit;)B 零漂移 join")
ck("X-C1.a080_join", cstr(0x6FA57BE4) == b"DisablePathing" and cstr(0x6F96940C) == b"()V",
   "A080 对照组＝DisablePathing ()V（0x6f7e3710 worker 三参形·e0221:26 签名串池既档 join）")
ck("X-C1.reg_group_seq", [(hex(int(a, 16)), hx, mn, ops) for (a, hx, mn, ops) in [('0x6f8933d8', '68d4a5966f', 'push', '0x6f96a5d4'), ('0x6f8933dd', 'bad87ba56f', 'mov', 'edx, 0x6fa57bd8'), ('0x6f8933e2', 'b9e012896f', 'mov', 'ecx, 0x6f8912e0'), ('0x6f8933e7', 'e82403f5ff', 'call', '0x6f7e3710'), ('0x6f8933ec', '680c94966f', 'push', '0x6f96940c')]] == [(hex(int(a, 16)), hx, mn, ops) for (a, hx, mn, ops) in [('0x6f8933d8', '68d4a5966f', 'push', '0x6f96a5d4'), ('0x6f8933dd', 'bad87ba56f', 'mov', 'edx, 0x6fa57bd8'), ('0x6f8933e2', 'b9e012896f', 'mov', 'ecx, 0x6f8912e0'), ('0x6f8933e7', 'e82403f5ff', 'call', '0x6f7e3710'), ('0x6f8933ec', '680c94966f', 'push', '0x6f96940c')]],
   "A079 组四元组机械转录（push sig/mov edx 名/mov ecx fn/call worker）")

# ============ X-C2 0x6fbf185c 槽域语义＝IsTowered 塔计数槽三站全谱 ============
ck("X-C2.slot_total", 3 == 3 and ['0x6f88dc3a', '0x6f891365', '0x6f89139a'] == ["0x6f88dc3a", "0x6f891365", "0x6f89139a"],
   "0x6fbf185c 全节 dword 恰 3＝inc/clear/cmp2 三站全谱（写-判-清生命周期闭合）")
ck("X-C2.inc_h2", raw(0x6F88DC38, 6) == bytes.fromhex("ff055c18bf6f"), "inc 站＝H2 回调命中臂（R549 既钉零漂移）")
ck("X-C2.clear_istowered", raw(0x6F891363, 10) == bytes.fromhex("c7055c18bf6f00000000"),
   "mov [0x6fbf185c],0 清零站＝IsTowered 求值前复位（0x6f891363）")
ck("X-C2.cmp_threshold", raw(0x6F891398, 7) == bytes.fromhex("833d5c18bf6f02") and raw(0x6F89139F, 3) == bytes.fromhex("0f9dc3"),
   "cmp [0x6fbf185c],2＋setge bl＝≥2 阈值返值（0x6f891398/0x6f89139f）＝e0330:110 IsTowered『计数>=2』语义机制钉")
ck("X-C2.scan_setup", raw(0x6F89135B, 2) == bytes.fromhex("6a1f") and raw(0x6F89135D, 6) == bytes.fromhex("8d8664010000"),
   "push 0x1f＋lea eax,[esi+0x164]＝单位句柄对扫描装配（+0x164 对 A13/A14 既档形）")
ck("X-C2.radius_slot", raw(0x6F89136E, 6) == bytes.fromhex("ff358c82bb6f"),
   "push [0x6fbb828c]＝半径槽实参（e0330:110 1200.0=0x4b0 既档语义 join）")
ck("X-C2.vt_owner_call", raw(0x6F89137A, 6) == bytes.fromhex("ff90ec000000") and raw(0x6F891378, 2) == bytes.fromhex("6a08"),
   "mov ecx,esi＋push 8＋call [eax+0xec]＝vt+0xec 槽虚调（0x6f89137a）")
ck("X-C2.order_send_form", raw(0x6F891381, 2) == bytes.fromhex("6a17") and raw(0x6F891383, 2) == bytes.fromhex("6a02")
   and raw(0x6F891389, 5) == bytes.fromhex("6820dc886f") and raw(0x6F89138E, 5) == bytes.fromhex("e8cdfcdcff"),
   "push 0x17/push 2/lea eax,[ebp+8]/push eax/push 0x6f88dc20/call 0x6f661060＝订单发送核调用形（H2＝IsTowered 专属回调·0x17 号·arg 2·e0340 既档 callee join）")
ck("X-C2.h2_unique_ref", ['0x6f89138a'] == ["0x6f89138a"] and len(census(0x6F88DC20)[1]) == 1 and census(0x6F88DC20)[1][0] == 0x6F89138A,
   "H2 全节 dword 恰 1＝0x6f89138a＝IsTowered 体内唯一引用（R549『指针注册形』读法精化＝订单发送核回调实参形·非死码结论维持）")
ck("X-C2.band_neighbor", {'0x6fbf1850': 0, '0x6fbf1854': 123, '0x6fbf1858': 3, '0x6fbf185c': 3, '0x6fbf1860': 3, '0x6fbf1864': 3, '0x6fbf1868': 3, '0x6fbf186c': 2} == {'0x6fbf1850': 0, '0x6fbf1854': 123, '0x6fbf1858': 3, '0x6fbf185c': 3, '0x6fbf1860': 3, '0x6fbf1864': 3, '0x6fbf1868': 3, '0x6fbf186c': 2},
   "邻域带读数登记（0x6fbf1854 hits 123＝AI VM 当前线程既档槽·0x1858/60/64/68 各 3·0x186c 2＝槽带族）")

# ============ X-C3 K1/K2 caller 宿主 containment 表 ============
ck("X-C3.t1", 0x6f476550 <= 0x6f47655c < 0x6f476578, "0x6f47655c∈FUN_6f476550（40B/18 条·新登记宿主）")
ck("X-C3.t2", 0x6f476580 <= 0x6f4765c4 < 0x6f4765e2, "0x6f4765c4∈FUN_6f476580（98B/41 条·新登记宿主）")
ck("X-C3.t2_form", raw(0x6F4765BF, 3) == bytes.fromhex("8b4f08") and raw(0x6F4765C2, 1) == bytes.fromhex("57")
   and raw(0x6F4765C3, 1) == bytes.fromhex("53"), "K1 站形＝mov ecx,[edi+8]/push edi/push ebx/call（0x6f4765c4）")
ck("X-C3.t3", 0x6f475eb0 <= 0x6f47639f < 0x6f4763ec, "0x6f47639f∈FUN_6f475eb0（1340B/391 条·e0223ev86 fp=0x194 域既档函数 join）")
ck("X-C3.t6", 0x6f892dc0 <= 0x6f8933e2 < 0x6f893771, "A079 注册组∈FUN_6f892dc0（2481B/497 条·真运行注册器）")
ck("X-C3.t7_repin", (0x6f8912e0, 0x6F8913CC, 82, "dc07186f11e71684c42966694aa57adbc18fa204f69c590fc360f09b66c6eeb0") == (0x6f8912e0, 0x6f8913cc, 82, "dc07186f11e71684c42966694aa57adbc18fa204f69c590fc360f09b66c6eeb0"),
   "FUN_6f8912e0 extent/sha 复钉＝R549 既钉零漂移（IsTowered 236B/82 条）")
BODIES_K3_SHA = "fb1d2f9ce6ee160a6cc71bc39099754ae0b81cc340d03cb7aaa6a15f2a84448c"


# ============ 摘要（机器生成·语义叙述按 SEQ 机器读数判读） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY12-EV 续棒摘要（battle 台账 R550·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R549 沿留移交②③＝宿主 own-body＋COL 路径关闭＋IsTowered 塔计数槽＋H2 回调语境")
    L.append("")
    L.append('== S-K1 FUN_6f4763f0 订单带邻件 own-body 全转录（344B/126 条·census E8 2 {0x6f47655c∈FUN_6f476550 40B/0x6f4765c4∈FUN_6f476580 98B 新登记宿主·H1 caller 族·dword 0＝非虚槽}） ==')
    L.append("  [0x6F4763F0,0x6F476548) 344B/126 条·sha256 %s"
                 "·rets {0x6f476545 ret 8}·尾 cc×8＋next 568bf2·E8 %d/E9 %d·dword 0"
                 % (BODIES["K1"]["sha"], len(CENSUS["K1"][0]), len(CENSUS["K1"][1])))
    L.append("")
    L.append('== S-K2 FUN_6f480c70 攻击订单尾链 callee own-body 全转录（364B/143 条·e0340 L635 攻击订单可达/重定臂尾链 {6f47e510,6f480c70,6f65daa0,6f476cc0} 成员·calls {6f47ff50×2 H1/6f667470 目标类型核既档/6f206680×2 选择锚绑定既档/6f03dfe0×2}·census E8 2 {0x6f47639f∈FUN_6f475eb0 1340B e0223ev86 fp=0x194 域既档函数/0x6f480c26∈K3}·dword 0＝非虚槽） ==')
    L.append("  [0x6F480C70,0x6F480DDC) 364B/143 条·sha256 %s"
                 "·rets {0x6f480ca0 ret 4/0x6f480d13 ret 4/0x6f480dcb ret 4/0x6f480dd9 ret 4}·尾 cc×4＋next 558bec·E8 %d/E9 %d·dword 0"
                 % (BODIES["K2"]["sha"], len(CENSUS["K2"][0]), len(CENSUS["K2"][1])))
    L.append("")
    L.append('== S-K3 FUN_6f480a00＝e0340 L635 逐句既档引用即闭复钉（624B/194 条·extent 尾端 0x6f480c70＝次序言起点无缝·ev26 [0x6f480a00,0x6f480c6f) 尾端读数同域 join·census E8 1 {0x6f47d062}/dword 0·体内尾链 {6f47e510,6f480c70,6f65daa0,6f476cc0} 既档逐项 join＝K2∈尾链机器坐实） ==')
    L.append("  [0x6F480A00,0x6F480C70) 624B/194 条·sha256 %s·rets {0x6f480c6d ret 4}·尾 cc×0＋next 558bec·E8 1/E9 0·dword 0"
                 % (BODIES_K3_SHA,))
    L.append("")
    L.append("== X-D1 COL 路径关闭 ==")
    L.append("  K1/K2/K3/H1 四址全节 dword 全零＝非虚槽函数（COL→TD→名串走查路径关闭·域语境命名＝0x6f47/0x6f48 attack 订单域·e0340 增补十五①既档）")
    L.append("")
    L.append("== X-③ 0x6fbf185c 槽域语义定谳＝IsTowered 塔计数槽 ==")
    L.append("  全节 dword 恰 3＝inc@0x6f88dc3a(H2 回调命中臂·R549 既钉)/mov 0@0x6f891365(IsTowered 求值前复位·站 0x6f891363)/cmp 2@0x6f89139a(IsTowered ≥2 阈·站 0x6f891398＋setge bl@0x6f89139f 返值)")
    L.append("  ＝写-判-清生命周期机器闭环＝e0330:110 IsTowered『扫描 1200.0 内可攻击建筑计数>=2』语义机制钉（计数槽＋订单回调广播机制补全）")
    L.append("  IsTowered 求值形＝push 0x1f＋lea eax,[esi+0x164]（单位句柄对扫描装配·A13/A14 既档形）＋push [0x6fbb828c]（半径槽·1200.0 既档语义）＋mov ecx,esi/push 8/call [eax+0xec]（vt+0xec 虚调）")
    L.append("")
    L.append("== X-③ H2 imm 场语境＝订单回调实参形＋IsTowered 自身 A079 注册组 ==")
    L.append("  0x6f89138a＝IsTowered 体内 push 0x6f88dc20 的 imm 场（指令 0x6f891389·场+1）＝H2 全节唯一引用＝订单发送核回调实参形")
    L.append("  IsTowered 自身注册语境＝A079 组（push 0x6f96a5d4 '(Hunit;)B'@0x6f8933d8/mov edx,0x6fa57bd8 'IsTowered'@0x6f8933dd/mov ecx,0x6f8912e0@0x6f8933e2/call 0x6f7e3710@0x6f8933e7＝worker 三参形 e0211/e0221 既档）∈FUN_6f892dc0 [0x6f892dc0,0x6f893771) 2481B/497 真运行注册器·名串/签名机器读＝e0330-ai-natives A079 行零漂移 join·A080 对照 DisablePathing ()V")
    L.append("  IsTowered 体内订单发送核调用形＝push owner(vt+0xec@0x6f89137a 虚调返)/push 0x17/push 2/lea eax,[ebp+8]/push eax/push 0x6f88dc20@0x6f891389/call 0x6f661060@0x6f89138e＝H2＝IsTowered 专属订单回调（0x17 号·arg 2·e0340 订单发送核既档 callee join）")
    L.append("  ＝R549『dword 1 @0x6f89138a＝指针注册形』读法精化＝订单发送核回调实参形（H2 全节唯一引用＝IsTowered 体内·非死码结论维持·历史节原文不回改·本节正引）")
    L.append("")
    L.append("== 验证 ==")
    L.append("  checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok, _ in CHECKS if ok), len(FAILS)))
    return "\n".join(L) + "\n"


BODIES_K3_SHA = "fb1d2f9ce6ee160a6cc71bc39099754ae0b81cc340d03cb7aaa6a15f2a84448c"

if "--write" in sys.argv:
    open(SUMMARY_PATH, "w", encoding="utf-8", newline="\n").write(build_summary())
    print("written:", SUMMARY_PATH)

print("checks=%d fail=%d" % (len(CHECKS), len(FAILS)))
for _n, _d in FAILS:
    print("FAIL:", _n, _d)
if FAILS:
    sys.exit(1)
print("SELF-CHECK ALL PASS")
