# probe_battle_carry13b_ev.py -- BATTLE-CARRY13-EV 续棒二（battle 台账 R552）零桥 capstone PE 直读取证探针
#   〔R552 稿由 BATTLE-CARRY14-EV 消化窗（死窗接替）预检三件全过后收编落库·件名沿 carry13b 谱·增量段 X2..X6 为消化窗产出〕：
#   R551 沿留①②＝C1/C2 census 新见 callee own-body：新转录九件（D1 0x6f47bf10/D2 0x6f47b330/D3 0x6f47ae90
#   /D4 0x6f479450/D5 0x6f651900/D6 0x6f47ad70/D7 0x6f47ad30/D8 0x6f21cb10/D9 0x6f21cdd0·查库空洞成立）
#   ＋引用即闭九件（0x6f0529d0＝e0278:1666 E3 soft_add/0x6f0528b0＝soft_sub e0264:588/0x6f10d790＝E1
#   /0x6f03ebf0＝E2/0x6f037350＝G2 句柄解析/0x6f038ae0＝e0310 Ability_OwnerUnit/0x6f053660＝e0264④ 距离量
#   /0x6f03e3a0＝e0278 C3 IsUnitInRange/0x6f6526a0＝e0250g L7253 body＝零重证）＋COL 九址 dword 全零
#   ＋caller containment 125 站＋C2 caller 4 站宿主 cc-run 回扫闭合＝FUN_6f479a60 非 55 序言真宿主新钉（XH 段全转录）（lesson 171）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（原稿构建器 build_probe13b.py＋消化窗 build_probe14.py 产出·SEQ 零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry13b_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry13b-ev.txt"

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
    for _n, sva, vsize, raw0, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw0 + (va - sva)
    return None


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off:off + n]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA, TEXT_VSIZE = TEXT[1], TEXT[2]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


def decomp(va, n):
    off = va2off(va)
    if off is None:
        return []
    out = []
    for ins in MD.disasm(DATA[off:off + n], va):
        out.append((hex(ins.address), ins.bytes.hex(), ins.mnemonic, ins.op_str))
    return out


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
    dws = []
    for _n, sva, vsize, raw0, rsize in SECS:
        if raw0 == 0 or rsize == 0:
            continue
        blob = DATA[raw0:raw0 + rsize]
        j = 0
        tgt = struct.pack("<I", target)
        while True:
            j = blob.find(tgt, j)
            if j < 0:
                break
            dws.append((sva + j, _n))
            j += 1
    return st, dws


# ============ SEQ 期望表（生成器机械产出） ============

D1_SEQ = [
    ("0x6f47bf10", "55", "push", "ebp"),
    ("0x6f47bf11", "8bec", "mov", "ebp, esp"),
    ("0x6f47bf13", "f7412000000020", "test", "dword ptr [ecx + 0x20], 0x20000000"),
    ("0x6f47bf1a", "7406", "je", "0x6f47bf22"),
    ("0x6f47bf1c", "33c0", "xor", "eax, eax"),
    ("0x6f47bf1e", "5d", "pop", "ebp"),
    ("0x6f47bf1f", "c20400", "ret", "4"),
    ("0x6f47bf22", "56", "push", "esi"),
    ("0x6f47bf23", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f47bf26", "8d81d4020000", "lea", "eax, [ecx + 0x2d4]"),
    ("0x6f47bf2c", "57", "push", "edi"),
    ("0x6f47bf2d", "33d2", "xor", "edx, edx"),
    ("0x6f47bf2f", "8b7e0c", "mov", "edi, dword ptr [esi + 0xc]"),
    ("0x6f47bf32", "3938", "cmp", "dword ptr [eax], edi"),
    ("0x6f47bf34", "7508", "jne", "0x6f47bf3e"),
    ("0x6f47bf36", "8b4804", "mov", "ecx, dword ptr [eax + 4]"),
    ("0x6f47bf39", "3b4e10", "cmp", "ecx, dword ptr [esi + 0x10]"),
    ("0x6f47bf3c", "7411", "je", "0x6f47bf4f"),
    ("0x6f47bf3e", "42", "inc", "edx"),
    ("0x6f47bf3f", "83c00c", "add", "eax, 0xc"),
    ("0x6f47bf42", "83fa08", "cmp", "edx, 8"),
    ("0x6f47bf45", "7ceb", "jl", "0x6f47bf32"),
    ("0x6f47bf47", "5f", "pop", "edi"),
    ("0x6f47bf48", "33c0", "xor", "eax, eax"),
    ("0x6f47bf4a", "5e", "pop", "esi"),
    ("0x6f47bf4b", "5d", "pop", "ebp"),
    ("0x6f47bf4c", "c20400", "ret", "4"),
    ("0x6f47bf4f", "5f", "pop", "edi"),
    ("0x6f47bf50", "b801000000", "mov", "eax, 1"),
    ("0x6f47bf55", "5e", "pop", "esi"),
    ("0x6f47bf56", "5d", "pop", "ebp"),
    ("0x6f47bf57", "c20400", "ret", "4"),
]

D2_SEQ = [
    ("0x6f47b330", "55", "push", "ebp"),
    ("0x6f47b331", "8bec", "mov", "ebp, esp"),
    ("0x6f47b333", "6aff", "push", "-1"),
    ("0x6f47b335", "68485b8f6f", "push", "0x6f8f5b48"),
    ("0x6f47b33a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f47b340", "50", "push", "eax"),
    ("0x6f47b341", "83ec28", "sub", "esp, 0x28"),
    ("0x6f47b344", "56", "push", "esi"),
    ("0x6f47b345", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f47b34a", "33c5", "xor", "eax, ebp"),
    ("0x6f47b34c", "50", "push", "eax"),
    ("0x6f47b34d", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f47b350", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f47b356", "8bf1", "mov", "esi, ecx"),
    ("0x6f47b358", "8b860c040000", "mov", "eax, dword ptr [esi + 0x40c]"),
    ("0x6f47b35e", "8d4de4", "lea", "ecx, [ebp - 0x1c]"),
    ("0x6f47b361", "8b15d481bb6f", "mov", "edx, dword ptr [0x6fbb81d4]"),
    ("0x6f47b367", "8945e8", "mov", "dword ptr [ebp - 0x18], eax"),
    ("0x6f47b36a", "8d45ec", "lea", "eax, [ebp - 0x14]"),
    ("0x6f47b36d", "8955ec", "mov", "dword ptr [ebp - 0x14], edx"),
    ("0x6f47b370", "8d55e8", "lea", "edx, [ebp - 0x18]"),
    ("0x6f47b373", "50", "push", "eax"),
    ("0x6f47b374", "e83775bdff", "call", "0x6f0528b0"),
    ("0x6f47b379", "f30f10059893b56f", "movss", "xmm0, dword ptr [0x6fb59398]"),
    ("0x6f47b381", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f47b383", "25ffffff7f", "and", "eax, 0x7fffffff"),
    ("0x6f47b388", "8945e8", "mov", "dword ptr [ebp - 0x18], eax"),
    ("0x6f47b38b", "0f2f45e8", "comiss", "xmm0, dword ptr [ebp - 0x18]"),
    ("0x6f47b38f", "0f87f1000000", "ja", "0x6f47b486"),
    ("0x6f47b395", "8b0dd481bb6f", "mov", "ecx, dword ptr [0x6fbb81d4]"),
    ("0x6f47b39b", "8b860c040000", "mov", "eax, dword ptr [esi + 0x40c]"),
    ("0x6f47b3a1", "894de8", "mov", "dword ptr [ebp - 0x18], ecx"),
    ("0x6f47b3a4", "f30f1045e8", "movss", "xmm0, dword ptr [ebp - 0x18]"),
    ("0x6f47b3a9", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f47b3ac", "0f2f45ec", "comiss", "xmm0, dword ptr [ebp - 0x14]"),
    ("0x6f47b3b0", "0f87d0000000", "ja", "0x6f47b486"),
    ("0x6f47b3b6", "8b86ec030000", "mov", "eax, dword ptr [esi + 0x3ec]"),
    ("0x6f47b3bc", "8d8eec030000", "lea", "ecx, [esi + 0x3ec]"),
    ("0x6f47b3c2", "234104", "and", "eax, dword ptr [ecx + 4]"),
    ("0x6f47b3c5", "83f8ff", "cmp", "eax, -1"),
    ("0x6f47b3c8", "7504", "jne", "0x6f47b3ce"),
    ("0x6f47b3ca", "33c0", "xor", "eax, eax"),
    ("0x6f47b3cc", "eb05", "jmp", "0x6f47b3d3"),
    ("0x6f47b3ce", "e87d8dbcff", "call", "0x6f044150"),
    ("0x6f47b3d3", "50", "push", "eax"),
    ("0x6f47b3d4", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f47b3d7", "e844a3d5ff", "call", "0x6f1d5720"),
    ("0x6f47b3dc", "8b55f0", "mov", "edx, dword ptr [ebp - 0x10]"),
    ("0x6f47b3df", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f47b3e6", "85d2", "test", "edx, edx"),
    ("0x6f47b3e8", "744e", "je", "0x6f47b438"),
    ("0x6f47b3ea", "8d45cc", "lea", "eax, [ebp - 0x34]"),
    ("0x6f47b3ed", "8bca", "mov", "ecx, edx"),
    ("0x6f47b3ef", "50", "push", "eax"),
    ("0x6f47b3f0", "8b02", "mov", "eax, dword ptr [edx]"),
    ("0x6f47b3f2", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f47b3f8", "8bc8", "mov", "ecx, eax"),
    ("0x6f47b3fa", "e82103bcff", "call", "0x6f03b720"),
    ("0x6f47b3ff", "8b45cc", "mov", "eax, dword ptr [ebp - 0x34]"),
    ("0x6f47b402", "8d8ef8030000", "lea", "ecx, [esi + 0x3f8]"),
    ("0x6f47b408", "8945d8", "mov", "dword ptr [ebp - 0x28], eax"),
    ("0x6f47b40b", "8d55d8", "lea", "edx, [ebp - 0x28]"),
    ("0x6f47b40e", "8b45d0", "mov", "eax, dword ptr [ebp - 0x30]"),
    ("0x6f47b411", "8945dc", "mov", "dword ptr [ebp - 0x24], eax"),
    ("0x6f47b414", "8b45d4", "mov", "eax, dword ptr [ebp - 0x2c]"),
    ("0x6f47b417", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f47b41a", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f47b41c", "6a01", "push", "1"),
    ("0x6f47b41e", "52", "push", "edx"),
    ("0x6f47b41f", "ff10", "call", "dword ptr [eax]"),
    ("0x6f47b421", "8b8600040000", "mov", "eax, dword ptr [esi + 0x400]"),
    ("0x6f47b427", "8d8e00040000", "lea", "ecx, [esi + 0x400]"),
    ("0x6f47b42d", "6a01", "push", "1"),
    ("0x6f47b42f", "8d55dc", "lea", "edx, [ebp - 0x24]"),
    ("0x6f47b432", "52", "push", "edx"),
    ("0x6f47b433", "ff10", "call", "dword ptr [eax]"),
    ("0x6f47b435", "8b55f0", "mov", "edx, dword ptr [ebp - 0x10]"),
    ("0x6f47b438", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f47b43b", "8b8efc030000", "mov", "ecx, dword ptr [esi + 0x3fc]"),
    ("0x6f47b441", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f47b448", "8908", "mov", "dword ptr [eax], ecx"),
    ("0x6f47b44a", "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"),
    ("0x6f47b44d", "8b8e04040000", "mov", "ecx, dword ptr [esi + 0x404]"),
    ("0x6f47b453", "8908", "mov", "dword ptr [eax], ecx"),
    ("0x6f47b455", "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"),
    ("0x6f47b458", "8b8e0c040000", "mov", "ecx, dword ptr [esi + 0x40c]"),
    ("0x6f47b45e", "8908", "mov", "dword ptr [eax], ecx"),
    ("0x6f47b460", "85d2", "test", "edx, edx"),
    ("0x6f47b462", "740b", "je", "0x6f47b46f"),
    ("0x6f47b464", "ff4a04", "dec", "dword ptr [edx + 4]"),
    ("0x6f47b467", "7506", "jne", "0x6f47b46f"),
    ("0x6f47b469", "8b02", "mov", "eax, dword ptr [edx]"),
    ("0x6f47b46b", "8bca", "mov", "ecx, edx"),
    ("0x6f47b46d", "ff10", "call", "dword ptr [eax]"),
    ("0x6f47b46f", "b801000000", "mov", "eax, 1"),
    ("0x6f47b474", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f47b477", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f47b47e", "59", "pop", "ecx"),
    ("0x6f47b47f", "5e", "pop", "esi"),
    ("0x6f47b480", "8be5", "mov", "esp, ebp"),
    ("0x6f47b482", "5d", "pop", "ebp"),
    ("0x6f47b483", "c20c00", "ret", "0xc"),
    ("0x6f47b486", "33c0", "xor", "eax, eax"),
    ("0x6f47b488", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f47b48b", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f47b492", "59", "pop", "ecx"),
    ("0x6f47b493", "5e", "pop", "esi"),
    ("0x6f47b494", "8be5", "mov", "esp, ebp"),
    ("0x6f47b496", "5d", "pop", "ebp"),
    ("0x6f47b497", "c20c00", "ret", "0xc"),
]

D3_SEQ = [
    ("0x6f47ae90", "55", "push", "ebp"),
    ("0x6f47ae91", "8bec", "mov", "ebp, esp"),
    ("0x6f47ae93", "a1d481bb6f", "mov", "eax, dword ptr [0x6fbb81d4]"),
    ("0x6f47ae98", "53", "push", "ebx"),
    ("0x6f47ae99", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f47ae9c", "56", "push", "esi"),
    ("0x6f47ae9d", "57", "push", "edi"),
    ("0x6f47ae9e", "8bf9", "mov", "edi, ecx"),
    ("0x6f47aea0", "33f6", "xor", "esi, esi"),
    ("0x6f47aea2", "8903", "mov", "dword ptr [ebx], eax"),
    ("0x6f47aea4", "56", "push", "esi"),
    ("0x6f47aea5", "8bcf", "mov", "ecx, edi"),
    ("0x6f47aea7", "e8b4110000", "call", "0x6f47c060"),
    ("0x6f47aeac", "85c0", "test", "eax, eax"),
    ("0x6f47aeae", "746d", "je", "0x6f47af1d"),
    ("0x6f47aeb0", "8b87c0020000", "mov", "eax, dword ptr [edi + 0x2c0]"),
    ("0x6f47aeb6", "8d8fbc020000", "lea", "ecx, [edi + 0x2bc]"),
    ("0x6f47aebc", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f47aebe", "83f8ff", "cmp", "eax, -1"),
    ("0x6f47aec1", "743e", "je", "0x6f47af01"),
    ("0x6f47aec3", "e88892bcff", "call", "0x6f044150"),
    ("0x6f47aec8", "85c0", "test", "eax, eax"),
    ("0x6f47aeca", "7435", "je", "0x6f47af01"),
    ("0x6f47aecc", "83feff", "cmp", "esi, -1"),
    ("0x6f47aecf", "7430", "je", "0x6f47af01"),
    ("0x6f47aed1", "8b84b7dc000000", "mov", "eax, dword ptr [edi + esi*4 + 0xdc]"),
    ("0x6f47aed8", "8b8cb718020000", "mov", "ecx, dword ptr [edi + esi*4 + 0x218]"),
    ("0x6f47aedf", "83c0fe", "add", "eax, -2"),
    ("0x6f47aee2", "83f806", "cmp", "eax, 6"),
    ("0x6f47aee5", "771a", "ja", "0x6f47af01"),
    ("0x6f47aee7", "81f980000000", "cmp", "ecx, 0x80"),
    ("0x6f47aeed", "770a", "ja", "0x6f47aef9"),
    ("0x6f47aeef", "7410", "je", "0x6f47af01"),
    ("0x6f47aef1", "49", "dec", "ecx"),
    ("0x6f47aef2", "740d", "je", "0x6f47af01"),
    ("0x6f47aef4", "83e93f", "sub", "ecx, 0x3f"),
    ("0x6f47aef7", "eb06", "jmp", "0x6f47aeff"),
    ("0x6f47aef9", "81f900010000", "cmp", "ecx, 0x100"),
    ("0x6f47aeff", "752b", "jne", "0x6f47af2c"),
    ("0x6f47af01", "8b84f758020000", "mov", "eax, dword ptr [edi + esi*8 + 0x258]"),
    ("0x6f47af08", "f30f1003", "movss", "xmm0, dword ptr [ebx]"),
    ("0x6f47af0c", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f47af0f", "8d4508", "lea", "eax, [ebp + 8]"),
    ("0x6f47af12", "0f2f4508", "comiss", "xmm0, dword ptr [ebp + 8]"),
    ("0x6f47af16", "0f47c3", "cmova", "eax, ebx"),
    ("0x6f47af19", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f47af1b", "8903", "mov", "dword ptr [ebx], eax"),
    ("0x6f47af1d", "46", "inc", "esi"),
    ("0x6f47af1e", "83fe02", "cmp", "esi, 2"),
    ("0x6f47af21", "7281", "jb", "0x6f47aea4"),
    ("0x6f47af23", "5f", "pop", "edi"),
    ("0x6f47af24", "5e", "pop", "esi"),
    ("0x6f47af25", "8bc3", "mov", "eax, ebx"),
    ("0x6f47af27", "5b", "pop", "ebx"),
    ("0x6f47af28", "5d", "pop", "ebp"),
    ("0x6f47af29", "c20400", "ret", "4"),
    ("0x6f47af2c", "8b8fcc020000", "mov", "ecx, dword ptr [edi + 0x2cc]"),
    ("0x6f47af32", "8bc3", "mov", "eax, ebx"),
    ("0x6f47af34", "5f", "pop", "edi"),
    ("0x6f47af35", "5e", "pop", "esi"),
    ("0x6f47af36", "890b", "mov", "dword ptr [ebx], ecx"),
    ("0x6f47af38", "5b", "pop", "ebx"),
    ("0x6f47af39", "5d", "pop", "ebp"),
    ("0x6f47af3a", "c20400", "ret", "4"),
]

D4_SEQ = [
    ("0x6f479450", "55", "push", "ebp"),
    ("0x6f479451", "8bec", "mov", "ebp, esp"),
    ("0x6f479453", "83ec20", "sub", "esp, 0x20"),
    ("0x6f479456", "53", "push", "ebx"),
    ("0x6f479457", "56", "push", "esi"),
    ("0x6f479458", "57", "push", "edi"),
    ("0x6f479459", "8bf9", "mov", "edi, ecx"),
    ("0x6f47945b", "8b87c0020000", "mov", "eax, dword ptr [edi + 0x2c0]"),
    ("0x6f479461", "8d8fbc020000", "lea", "ecx, [edi + 0x2bc]"),
    ("0x6f479467", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f479469", "83f8ff", "cmp", "eax, -1"),
    ("0x6f47946c", "7509", "jne", "0x6f479477"),
    ("0x6f47946e", "c745ec00000000", "mov", "dword ptr [ebp - 0x14], 0"),
    ("0x6f479475", "eb08", "jmp", "0x6f47947f"),
    ("0x6f479477", "e8d4acbcff", "call", "0x6f044150"),
    ("0x6f47947c", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f47947f", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f479482", "8bce", "mov", "ecx, esi"),
    ("0x6f479484", "e8b77d2100", "call", "0x6f691240"),
    ("0x6f479489", "33c9", "xor", "ecx, ecx"),
    ("0x6f47948b", "8945e0", "mov", "dword ptr [ebp - 0x20], eax"),
    ("0x6f47948e", "33d2", "xor", "edx, edx"),
    ("0x6f479490", "894df4", "mov", "dword ptr [ebp - 0xc], ecx"),
    ("0x6f479493", "bbdd000000", "mov", "ebx, 0xdd"),
    ("0x6f479498", "8955f0", "mov", "dword ptr [ebp - 0x10], edx"),
    ("0x6f47949b", "895df8", "mov", "dword ptr [ebp - 8], ebx"),
    ("0x6f47949e", "894de8", "mov", "dword ptr [ebp - 0x18], ecx"),
    ("0x6f4794a1", "894de4", "mov", "dword ptr [ebp - 0x1c], ecx"),
    ("0x6f4794a4", "895dfc", "mov", "dword ptr [ebp - 4], ebx"),
    ("0x6f4794a7", "390df092b56f", "cmp", "dword ptr [0x6fb592f0], ecx"),
    ("0x6f4794ad", "7431", "je", "0x6f4794e0"),
    ("0x6f4794af", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f4794b1", "8bce", "mov", "ecx, esi"),
    ("0x6f4794b3", "ff501c", "call", "dword ptr [eax + 0x1c]"),
    ("0x6f4794b6", "8bf0", "mov", "esi, eax"),
    ("0x6f4794b8", "e8b3df1e00", "call", "0x6f667470"),
    ("0x6f4794bd", "3bf0", "cmp", "esi, eax"),
    ("0x6f4794bf", "751f", "jne", "0x6f4794e0"),
    ("0x6f4794c1", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f4794c4", "33c9", "xor", "ecx, ecx"),
    ("0x6f4794c6", "39885c010000", "cmp", "dword ptr [eax + 0x15c], ecx"),
    ("0x6f4794cc", "0f9fc1", "setg", "cl"),
    ("0x6f4794cf", "894de8", "mov", "dword ptr [ebp - 0x18], ecx"),
    ("0x6f4794d2", "33c9", "xor", "ecx, ecx"),
    ("0x6f4794d4", "398858010000", "cmp", "dword ptr [eax + 0x158], ecx"),
    ("0x6f4794da", "0f9fc1", "setg", "cl"),
    ("0x6f4794dd", "894de4", "mov", "dword ptr [ebp - 0x1c], ecx"),
    ("0x6f4794e0", "33f6", "xor", "esi, esi"),
    ("0x6f4794e2", "56", "push", "esi"),
    ("0x6f4794e3", "8bcf", "mov", "ecx, edi"),
    ("0x6f4794e5", "e8762b0000", "call", "0x6f47c060"),
    ("0x6f4794ea", "85c0", "test", "eax, eax"),
    ("0x6f4794ec", "7477", "je", "0x6f479565"),
    ("0x6f4794ee", "837dec00", "cmp", "dword ptr [ebp - 0x14], 0"),
    ("0x6f4794f2", "7435", "je", "0x6f479529"),
    ("0x6f4794f4", "83feff", "cmp", "esi, -1"),
    ("0x6f4794f7", "746c", "je", "0x6f479565"),
    ("0x6f4794f9", "8b84b7dc000000", "mov", "eax, dword ptr [edi + esi*4 + 0xdc]"),
    ("0x6f479500", "8b8cb718020000", "mov", "ecx, dword ptr [edi + esi*4 + 0x218]"),
    ("0x6f479507", "83c0fe", "add", "eax, -2"),
    ("0x6f47950a", "83f806", "cmp", "eax, 6"),
    ("0x6f47950d", "7756", "ja", "0x6f479565"),
    ("0x6f47950f", "81f980000000", "cmp", "ecx, 0x80"),
    ("0x6f479515", "770a", "ja", "0x6f479521"),
    ("0x6f479517", "744c", "je", "0x6f479565"),
    ("0x6f479519", "49", "dec", "ecx"),
    ("0x6f47951a", "7449", "je", "0x6f479565"),
    ("0x6f47951c", "83e93f", "sub", "ecx, 0x3f"),
    ("0x6f47951f", "eb06", "jmp", "0x6f479527"),
    ("0x6f479521", "81f900010000", "cmp", "ecx, 0x100"),
    ("0x6f479527", "743c", "je", "0x6f479565"),
    ("0x6f479529", "8b8cb718020000", "mov", "ecx, dword ptr [edi + esi*4 + 0x218]"),
    ("0x6f479530", "83f901", "cmp", "ecx, 1"),
    ("0x6f479533", "7430", "je", "0x6f479565"),
    ("0x6f479535", "ff45f4", "inc", "dword ptr [ebp - 0xc]"),
    ("0x6f479538", "e873322100", "call", "0x6f68c7b0"),
    ("0x6f47953d", "8b94b718020000", "mov", "edx, dword ptr [edi + esi*4 + 0x218]"),
    ("0x6f479544", "8b4de0", "mov", "ecx, dword ptr [ebp - 0x20]"),
    ("0x6f479547", "0945f0", "or", "dword ptr [ebp - 0x10], eax"),
    ("0x6f47954a", "6aff", "push", "-1"),
    ("0x6f47954c", "6a00", "push", "0"),
    ("0x6f47954e", "6a00", "push", "0"),
    ("0x6f479550", "6aff", "push", "-1"),
    ("0x6f479552", "e8d9142100", "call", "0x6f68aa30"),
    ("0x6f479557", "85c0", "test", "eax, eax"),
    ("0x6f479559", "7440", "je", "0x6f47959b"),
    ("0x6f47955b", "3bd8", "cmp", "ebx, eax"),
    ("0x6f47955d", "0f4cc3", "cmovl", "eax, ebx"),
    ("0x6f479560", "8bd8", "mov", "ebx, eax"),
    ("0x6f479562", "895df8", "mov", "dword ptr [ebp - 8], ebx"),
    ("0x6f479565", "8b45fc", "mov", "eax, dword ptr [ebp - 4]"),
    ("0x6f479568", "46", "inc", "esi"),
    ("0x6f479569", "83fe02", "cmp", "esi, 2"),
    ("0x6f47956c", "0f8270ffffff", "jb", "0x6f4794e2"),
    ("0x6f479572", "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"),
    ("0x6f479575", "c701ffffffff", "mov", "dword ptr [ecx], 0xffffffff"),
    ("0x6f47957b", "3ddd000000", "cmp", "eax, 0xdd"),
    ("0x6f479580", "0f8582000000", "jne", "0x6f479608"),
    ("0x6f479586", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f479589", "83f901", "cmp", "ecx, 1"),
    ("0x6f47958c", "7478", "je", "0x6f479606"),
    ("0x6f47958e", "85c9", "test", "ecx, ecx"),
    ("0x6f479590", "755c", "jne", "0x6f4795ee"),
    ("0x6f479592", "5f", "pop", "edi"),
    ("0x6f479593", "5e", "pop", "esi"),
    ("0x6f479594", "5b", "pop", "ebx"),
    ("0x6f479595", "8be5", "mov", "esp, ebp"),
    ("0x6f479597", "5d", "pop", "ebp"),
    ("0x6f479598", "c20800", "ret", "8"),
    ("0x6f47959b", "837de800", "cmp", "dword ptr [ebp - 0x18], 0"),
    ("0x6f47959f", "8b9cb7f4000000", "mov", "ebx, dword ptr [edi + esi*4 + 0xf4]"),
    ("0x6f4795a6", "7418", "je", "0x6f4795c0"),
    ("0x6f4795a8", "8bcb", "mov", "ecx, ebx"),
    ("0x6f4795aa", "e8c1bc2100", "call", "0x6f695270"),
    ("0x6f4795af", "85c0", "test", "eax, eax"),
    ("0x6f4795b1", "740d", "je", "0x6f4795c0"),
    ("0x6f4795b3", "8b5df8", "mov", "ebx, dword ptr [ebp - 8]"),
    ("0x6f4795b6", "b836000000", "mov", "eax, 0x36"),
    ("0x6f4795bb", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f4795be", "eba8", "jmp", "0x6f479568"),
    ("0x6f4795c0", "837de400", "cmp", "dword ptr [ebp - 0x1c], 0"),
    ("0x6f4795c4", "7418", "je", "0x6f4795de"),
    ("0x6f4795c6", "8bcb", "mov", "ecx, ebx"),
    ("0x6f4795c8", "e8e3bc2100", "call", "0x6f6952b0"),
    ("0x6f4795cd", "85c0", "test", "eax, eax"),
    ("0x6f4795cf", "740d", "je", "0x6f4795de"),
    ("0x6f4795d1", "8b5df8", "mov", "ebx, dword ptr [ebp - 8]"),
    ("0x6f4795d4", "b8bc000000", "mov", "eax, 0xbc"),
    ("0x6f4795d9", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f4795dc", "eb8a", "jmp", "0x6f479568"),
    ("0x6f4795de", "8b450c", "mov", "eax, dword ptr [ebp + 0xc]"),
    ("0x6f4795e1", "5f", "pop", "edi"),
    ("0x6f4795e2", "8930", "mov", "dword ptr [eax], esi"),
    ("0x6f4795e4", "33c0", "xor", "eax, eax"),
    ("0x6f4795e6", "5e", "pop", "esi"),
    ("0x6f4795e7", "5b", "pop", "ebx"),
    ("0x6f4795e8", "8be5", "mov", "esp, ebp"),
    ("0x6f4795ea", "5d", "pop", "ebp"),
    ("0x6f4795eb", "c20800", "ret", "8"),
    ("0x6f4795ee", "8b55f0", "mov", "edx, dword ptr [ebp - 0x10]"),
    ("0x6f4795f1", "8b4de0", "mov", "ecx, dword ptr [ebp - 0x20]"),
    ("0x6f4795f4", "6aff", "push", "-1"),
    ("0x6f4795f6", "6a00", "push", "0"),
    ("0x6f4795f8", "6a00", "push", "0"),
    ("0x6f4795fa", "6aff", "push", "-1"),
    ("0x6f4795fc", "e82f142100", "call", "0x6f68aa30"),
    ("0x6f479601", "85c0", "test", "eax, eax"),
    ("0x6f479603", "0f45d8", "cmovne", "ebx, eax"),
    ("0x6f479606", "8bc3", "mov", "eax, ebx"),
    ("0x6f479608", "5f", "pop", "edi"),
    ("0x6f479609", "5e", "pop", "esi"),
    ("0x6f47960a", "5b", "pop", "ebx"),
    ("0x6f47960b", "8be5", "mov", "esp, ebp"),
    ("0x6f47960d", "5d", "pop", "ebp"),
    ("0x6f47960e", "c20800", "ret", "8"),
]

D5_SEQ = [
    ("0x6f651900", "55", "push", "ebp"),
    ("0x6f651901", "8bec", "mov", "ebp, esp"),
    ("0x6f651903", "8b89ec010000", "mov", "ecx, dword ptr [ecx + 0x1ec]"),
    ("0x6f651909", "85c9", "test", "ecx, ecx"),
    ("0x6f65190b", "7506", "jne", "0x6f651913"),
    ("0x6f65190d", "33c0", "xor", "eax, eax"),
    ("0x6f65190f", "5d", "pop", "ebp"),
    ("0x6f651910", "c20800", "ret", "8"),
    ("0x6f651913", "5d", "pop", "ebp"),
    ("0x6f651914", "e907c0f8ff", "jmp", "0x6f5dd920"),
]

D6_SEQ = [
    ("0x6f47ad70", "55", "push", "ebp"),
    ("0x6f47ad71", "8bec", "mov", "ebp, esp"),
    ("0x6f47ad73", "56", "push", "esi"),
    ("0x6f47ad74", "8bf1", "mov", "esi, ecx"),
    ("0x6f47ad76", "8b86c0020000", "mov", "eax, dword ptr [esi + 0x2c0]"),
    ("0x6f47ad7c", "8d8ebc020000", "lea", "ecx, [esi + 0x2bc]"),
    ("0x6f47ad82", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f47ad84", "57", "push", "edi"),
    ("0x6f47ad85", "8b7d0c", "mov", "edi, dword ptr [ebp + 0xc]"),
    ("0x6f47ad88", "83f8ff", "cmp", "eax, -1"),
    ("0x6f47ad8b", "744f", "je", "0x6f47addc"),
    ("0x6f47ad8d", "e8be93bcff", "call", "0x6f044150"),
    ("0x6f47ad92", "85c0", "test", "eax, eax"),
    ("0x6f47ad94", "7446", "je", "0x6f47addc"),
    ("0x6f47ad96", "83ffff", "cmp", "edi, -1"),
    ("0x6f47ad99", "7441", "je", "0x6f47addc"),
    ("0x6f47ad9b", "8b84bedc000000", "mov", "eax, dword ptr [esi + edi*4 + 0xdc]"),
    ("0x6f47ada2", "8b8cbe18020000", "mov", "ecx, dword ptr [esi + edi*4 + 0x218]"),
    ("0x6f47ada9", "83c0fe", "add", "eax, -2"),
    ("0x6f47adac", "83f806", "cmp", "eax, 6"),
    ("0x6f47adaf", "772b", "ja", "0x6f47addc"),
    ("0x6f47adb1", "81f980000000", "cmp", "ecx, 0x80"),
    ("0x6f47adb7", "770a", "ja", "0x6f47adc3"),
    ("0x6f47adb9", "7421", "je", "0x6f47addc"),
    ("0x6f47adbb", "49", "dec", "ecx"),
    ("0x6f47adbc", "741e", "je", "0x6f47addc"),
    ("0x6f47adbe", "83e93f", "sub", "ecx, 0x3f"),
    ("0x6f47adc1", "eb06", "jmp", "0x6f47adc9"),
    ("0x6f47adc3", "81f900010000", "cmp", "ecx, 0x100"),
    ("0x6f47adc9", "7411", "je", "0x6f47addc"),
    ("0x6f47adcb", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f47adce", "8b8ecc020000", "mov", "ecx, dword ptr [esi + 0x2cc]"),
    ("0x6f47add4", "5f", "pop", "edi"),
    ("0x6f47add5", "5e", "pop", "esi"),
    ("0x6f47add6", "8908", "mov", "dword ptr [eax], ecx"),
    ("0x6f47add8", "5d", "pop", "ebp"),
    ("0x6f47add9", "c20800", "ret", "8"),
    ("0x6f47addc", "8b8cfe58020000", "mov", "ecx, dword ptr [esi + edi*8 + 0x258]"),
    ("0x6f47ade3", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f47ade6", "5f", "pop", "edi"),
    ("0x6f47ade7", "5e", "pop", "esi"),
    ("0x6f47ade8", "8908", "mov", "dword ptr [eax], ecx"),
    ("0x6f47adea", "5d", "pop", "ebp"),
    ("0x6f47adeb", "c20800", "ret", "8"),
]

D7_SEQ = [
    ("0x6f47ad30", "56", "push", "esi"),
    ("0x6f47ad31", "8bf1", "mov", "esi, ecx"),
    ("0x6f47ad33", "8b86c0020000", "mov", "eax, dword ptr [esi + 0x2c0]"),
    ("0x6f47ad39", "8d8ebc020000", "lea", "ecx, [esi + 0x2bc]"),
    ("0x6f47ad3f", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f47ad41", "83f8ff", "cmp", "eax, -1"),
    ("0x6f47ad44", "7409", "je", "0x6f47ad4f"),
    ("0x6f47ad46", "e80594bcff", "call", "0x6f044150"),
    ("0x6f47ad4b", "85c0", "test", "eax, eax"),
    ("0x6f47ad4d", "750e", "jne", "0x6f47ad5d"),
    ("0x6f47ad4f", "8b4630", "mov", "eax, dword ptr [esi + 0x30]"),
    ("0x6f47ad52", "85c0", "test", "eax, eax"),
    ("0x6f47ad54", "7507", "jne", "0x6f47ad5d"),
    ("0x6f47ad56", "8bce", "mov", "ecx, esi"),
    ("0x6f47ad58", "e883ddbbff", "call", "0x6f038ae0"),
    ("0x6f47ad5d", "0564010000", "add", "eax, 0x164"),
    ("0x6f47ad62", "5e", "pop", "esi"),
    ("0x6f47ad63", "c3", "ret", ""),
]

D8_SEQ = [
    ("0x6f21cb10", "f7415c00000020", "test", "dword ptr [ecx + 0x5c], 0x20000000"),
    ("0x6f21cb17", "740f", "je", "0x6f21cb28"),
    ("0x6f21cb19", "83b90002000000", "cmp", "dword ptr [ecx + 0x200], 0"),
    ("0x6f21cb20", "7f06", "jg", "0x6f21cb28"),
    ("0x6f21cb22", "b801000000", "mov", "eax, 1"),
    ("0x6f21cb27", "c3", "ret", ""),
    ("0x6f21cb28", "33c0", "xor", "eax, eax"),
    ("0x6f21cb2a", "c3", "ret", ""),
]

D9_SEQ = [
    ("0x6f21cdd0", "8b410c", "mov", "eax, dword ptr [ecx + 0xc]"),
    ("0x6f21cdd3", "85c0", "test", "eax, eax"),
    ("0x6f21cdd5", "740c", "je", "0x6f21cde3"),
    ("0x6f21cdd7", "f6401201", "test", "byte ptr [eax + 0x12], 1"),
    ("0x6f21cddb", "7506", "jne", "0x6f21cde3"),
    ("0x6f21cddd", "b801000000", "mov", "eax, 1"),
    ("0x6f21cde2", "c3", "ret", ""),
    ("0x6f21cde3", "33c0", "xor", "eax, eax"),
    ("0x6f21cde5", "c3", "ret", ""),
]

# ============ 断言 ============
SHA_MAP = {
    "D1": "e87808e6551d1d2adb58568d289f691e7eed9c8e56dd135336f7dd46ed50292d",
    "D2": "8985830cfe64863e4f22caf4b77958aa697695bb250e63c6cc48eaa43f7671b6",
    "D3": "2c620cda268f11a0dccb0accf13430e36dd3973b6a38706266970bf16ce106e6",
    "D4": "5402ffd32416d3ce51f64f9100c2377c1e61d3877910b4509ed3af2a54cb71c5",
    "D5": "3c6977e6fde96e28cd89d379767a16a1bfcef671193e79f07d0cd1aa0b9298dd",
    "D6": "1d8c46d8bab228135eb88d3bb38eeac9ec9abf039b82c0248c02aa0a32ce33e0",
    "D7": "6eaf45ddd93c03133cccda263b4fc91fb3d4cfe85ee15b5a0ca23c0d011a357e",
    "D8": "1474d3d670e897db1bf10351ba25e01a2e8b9ef578ef64d760667768cc72f9e2",
    "D9": "0265730518239e52d34f49858db756003b287f4a1288754e11a50356c5e5be1c",
}
for _t, (_entry, _cnt, _size, _cc) in {
    "D1": (0x6f47bf10, 32, 0x4A, 6),
    "D2": (0x6f47b330, 110, 0x16A, 6),
    "D3": (0x6f47ae90, 64, 0xAD, 3),
    "D4": (0x6f479450, 155, 0x1C1, 15),
    "D5": (0x6f651900, 10, 0x19, 7),
    "D6": (0x6f47ad70, 44, 0x7E, 2),
    "D7": (0x6f47ad30, 18, 0x34, 12),
    "D8": (0x6f21cb10, 8, 0x1B, 5),
    "D9": (0x6f21cdd0, 9, 0x16, 10),
}.items():
    _exp = globals()[_t + "_SEQ"]
    _seq = decomp(_entry, _size)
    ck("%s.seq_n" % _t, len(_seq) == _cnt, "read=%d" % len(_seq))
    _mism = [i for i, (g, w) in enumerate(zip(_seq, _exp)) if g != w]
    ck("%s.seq_tuples" % _t, not _mism, "first=%s read=%s want=%s" % (_mism[:1], _seq[_mism[0]] if _mism else None, _exp[_mism[0]] if _mism else None))
    ck("%s.tail_pad" % _t, all(raw(_entry + _size + i, 1) == b"\xcc" for i in range(_cc)), "tail cc")
    ck("%s.body_sha256" % _t, hashlib.sha256(raw(_entry, _size)).hexdigest() == SHA_MAP[_t], "")

# tail_next 钉值（end+tail_cc 处 3 字节·lesson 180-182）
ck("D1.tail_next", raw(0x6f47bf10 + 0x4A + 6, 3) == bytes.fromhex("33c039"), "")
ck("D2.tail_next", raw(0x6f47b330 + 0x16A + 6, 3) == bytes.fromhex("558bec"), "")
ck("D3.tail_next", raw(0x6f47ae90 + 0xAD + 3, 3) == bytes.fromhex("558bec"), "")
ck("D4.tail_next", raw(0x6f479450 + 0x1C1 + 15, 3) == bytes.fromhex("558bec"), "")
ck("D5.tail_next", raw(0x6f651900 + 0x19 + 7, 3) == bytes.fromhex("558bec"), "")
ck("D6.tail_next", raw(0x6f47ad70 + 0x7E + 2, 3) == bytes.fromhex("558bec"), "")
ck("D7.tail_next", raw(0x6f47ad30 + 0x34 + 12, 3) == bytes.fromhex("558bec"), "")
ck("D8.tail_next", raw(0x6f21cb10 + 0x1B + 5, 3) == bytes.fromhex("558bec"), "")
ck("D9.tail_next", raw(0x6f21cdd0 + 0x16 + 10, 3) == bytes.fromhex("8b4124"), "")

# census 全表断言
CENSUS = {
    "D1": ['0x6f475f36', '0x6f4782d4'],
    "D2": ['0x6f4782f5'],
    "D3": ['0x6f47675f', '0x6f4767be', '0x6f478304', '0x6f47b778', '0x6f47d3e5', '0x6f47d76e', '0x6f47fc4d', '0x6f48157c', '0x6f4eae61', '0x6f5e58e3', '0x6f5ee092', '0x6f5ef404', '0x6f5f1469', '0x6f5f3851', '0x6f8ad49a', '0x6f8ad64e'],
    "D4": ['0x6f476c8e', '0x6f47836d', '0x6f47921b', '0x6f47943b', '0x6f47adfe', '0x6f480047', '0x6f48022e', '0x6f48027f', '0x6f480ec9', '0x6f48192b', '0x6f4e54f1', '0x6f4ed58e', '0x6f4edef4', '0x6f509502', '0x6f5ee8ce', '0x6f5eeb06', '0x6f5f0902', '0x6f8a8c6a', '0x6f8ac41c', '0x6f8ac439', '0x6f8ac456'],
    "D5": ['0x6f22f29c', '0x6f3d817c', '0x6f3dbe03', '0x6f3e0c71', '0x6f3e11db', '0x6f3e13c7', '0x6f3e5319', '0x6f40eeef', '0x6f41a89e', '0x6f41b1af', '0x6f41b245', '0x6f47616e', '0x6f4766d6', '0x6f477b19', '0x6f47837f', '0x6f478d20', '0x6f47901b', '0x6f479156', '0x6f47b78e', '0x6f47cd08', '0x6f480b42', '0x6f49b2c2', '0x6f4a0ed0', '0x6f4a172a', '0x6f4a209f', '0x6f4a21bd', '0x6f4fbab7', '0x6f52faeb', '0x6f5832d7', '0x6f591a42', '0x6f5ea5e8', '0x6f5f2c1f', '0x6f608c8d', '0x6f6090e0', '0x6f672351', '0x6f898a5a', '0x6f8acc76'],
    "D6": ['0x6f3b7251', '0x6f47708c', '0x6f477af2', '0x6f47839e', '0x6f478d65', '0x6f478de1', '0x6f47ae12', '0x6f47ae62', '0x6f47cb4c', '0x6f47cb77', '0x6f47d870', '0x6f48029b', '0x6f481091', '0x6f5caa59', '0x6f5d2a0c', '0x6f8ac216', '0x6f8ac243'],
    "D7": ['0x6f476356', '0x6f476640', '0x6f476d4a', '0x6f476e96', '0x6f47706f', '0x6f477760', '0x6f47789b', '0x6f477ad1', '0x6f4783a6', '0x6f478d77', '0x6f478e0a', '0x6f479043', '0x6f479187', '0x6f479361', '0x6f47a36b', '0x6f47cd37', '0x6f47d4f2', '0x6f47d893', '0x6f4802bf', '0x6f480b1a', '0x6f480b7b', '0x6f480bd5', '0x6f4810b4', '0x6f481501'],
    "D8": ['0x6f477c2c', '0x6f47841e', '0x6f479313', '0x6f480b94', '0x6f5e5995', '0x6f8a2437'],
    "D9": ['0x6f478436'],
}
for _k, _e8 in CENSUS.items():
    _entry = int({"D1": "0x6f47bf10", "D2": "0x6f47b330", "D3": "0x6f47ae90", "D4": "0x6f479450", "D5": "0x6f651900", "D6": "0x6f47ad70", "D7": "0x6f47ad30", "D8": "0x6f21cb10", "D9": "0x6f21cdd0"}[_k], 16)
    _st, _dws = census(_entry)
    _got = [hex(x) for x, g in _st if g == "E8"]
    ck("%s.census_e8" % _k, _got == _e8, "read=%d expect=%d" % (len(_got), len(_e8)))
    ck("%s.census_e9" % _k, [hex(x) for x, g in _st if g == "E9"] == [], "")
    ck("%s.dword_zero" % _k, _dws == [], "")

# ============ X-D COL 路径关闭（九址 dword 全零） ============
for _t in (0x6F47BF10, 0x6F47B330, 0x6F47AE90, 0x6F479450, 0x6F651900, 0x6F47AD70, 0x6F47AD30, 0x6F21CB10, 0x6F21CDD0):
    _st, _dw = census(_t)
    ck("X-D.col_dword_zero_%s" % hex(_t), len(_dw) == 0, "")

# ============ X-B caller 宿主 containment（125 站·逐站 extent 断言） ============
# 既钉零漂移 join 断言
ck("X-B.C1_r551_sha", hashlib.sha256(raw(0x6f4782c0, 0x198)).hexdigest() == "7aa96ef9d8c3c04f2723607e5c0356cc59a920a45b7d1f29ca72027e951a0860", "C1 R551 既钉零漂移")
ck("X-B.H1_r549_extent", 0x6f47ff50 <= 0x6f480047 < 0x6f4809fb and 0x6f47ff50 <= 0x6f48022e < 0x6f4809fb and 0x6f47ff50 <= 0x6f48027f < 0x6f4809fb and 0x6f47ff50 <= 0x6f4802bf < 0x6f4809fb, "H1 R549 既钉 extent 4 站")
ck("X-B.K3_r550_extent", 0x6f480a00 <= 0x6f480b1a < 0x6f480c70 and 0x6f480a00 <= 0x6f480b7b < 0x6f480c70 and 0x6f480a00 <= 0x6f480bd5 < 0x6f480c70 and 0x6f480a00 <= 0x6f480b42 < 0x6f480c70, "K3 R550 既钉 extent 4 站")

ck("X-B.C1R551_extent", 0x6f4782c0 <= 0x6f4782d4 < 0x6f478458 and 0x6f4782c0 <= 0x6f4782f5 < 0x6f478458 and 0x6f4782c0 <= 0x6f478304 < 0x6f478458 and 0x6f4782c0 <= 0x6f47836d < 0x6f478458 and 0x6f4782c0 <= 0x6f47837f < 0x6f478458 and 0x6f4782c0 <= 0x6f47839e < 0x6f478458 and 0x6f4782c0 <= 0x6f4783a6 < 0x6f478458 and 0x6f4782c0 <= 0x6f47841e < 0x6f478458 and 0x6f4782c0 <= 0x6f478436 < 0x6f478458, "C1 R551 既钉 extent 九站 join")
# 125 站 containment 表（recon PART B 直拷）
HOSTS = [
    (0x6f475f36, 0x6f475eb0, 0x6f4763ec),  # ret_cc4 1340B/391
    (0x6f4782d4, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f4782f5, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f47675f, 0x6f4765f0, 0x6f4768bb),  # ret_cc5 715B/245
    (0x6f4767be, 0x6f4765f0, 0x6f4768bb),  # ret_cc5 715B/245
    (0x6f478304, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f47b778, 0x6f47b720, 0x6f47b7a7),  # ret_cc9 135B/51
    (0x6f47d3e5, 0x6f47d250, 0x6f47d7cc),  # jmp_tail_cc4 1404B/427
    (0x6f47d76e, 0x6f47d250, 0x6f47d7cc),  # jmp_tail_cc4 1404B/427
    (0x6f47fc4d, 0x6f47fb50, 0x6f47fd7b),  # ret_cc5 555B/172
    (0x6f48157c, 0x6f4813d0, 0x6f4815e1),  # ret_cc15 529B/175
    (0x6f4eae61, 0x6f4eadb0, 0x6f4eafa7),  # ret_cc9 503B/155
    (0x6f5e58e3, 0x6f5e5850, 0x6f5e59ac),  # ret_cc4 348B/100
    (0x6f5ee092, 0x6f5ee000, 0x6f5ee140),  # ret_seamless_prologue 320B/104
    (0x6f5ef404, 0x6f5ef370, 0x6f5ef453),  # ret_cc13 227B/75
    (0x6f5f1469, 0x6f5f1400, 0x6f5f14d9),  # ret_cc7 217B/87
    (0x6f5f3851, 0x6f5f37d0, 0x6f5f38b9),  # ret_cc7 233B/79
    (0x6f8ad49a, 0x6f8ad370, 0x6f8ad5f9),  # ret_cc7 649B/222
    (0x6f8ad64e, 0x6f8ad600, 0x6f8ad6de),  # ret_cc2 222B/71
    (0x6f476c8e, 0x6f476c80, 0x6f476cb2),  # ret_cc14 50B/22
    (0x6f47836d, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f47921b, 0x6f4791b0, 0x6f4793c5),  # ret_cc11 533B/108
    (0x6f47943b, 0x6f479430, 0x6f479446),  # ret_cc10 22B/10
    (0x6f47adfe, 0x6f47adf0, 0x6f47ae3e),  # ret_cc2 78B/34
    (0x6f480047, 0x6f47ff50, 0x6f4809fb),  # ret_cc5 2731B/768
    (0x6f48022e, 0x6f47ff50, 0x6f4809fb),  # ret_cc5 2731B/768
    (0x6f48027f, 0x6f47ff50, 0x6f4809fb),  # ret_cc5 2731B/768
    (0x6f480ec9, 0x6f480de0, 0x6f480f71),  # ret_cc15 401B/133
    (0x6f48192b, 0x6f481920, 0x6f481939),  # ret_cc7 25B/11
    (0x6f4e54f1, 0x6f4e54b0, 0x6f4e5612),  # ret_cc14 354B/115
    (0x6f4ed58e, 0x6f4ed530, 0x6f4ed74f),  # ret_cc1 543B/194
    (0x6f4edef4, 0x6f4eded0, 0x6f4edf1b),  # ret_cc5 75B/31
    (0x6f509502, 0x6f5094d0, 0x6f509557),  # ret_cc9 135B/55
    (0x6f5ee8ce, 0x6f5ee880, 0x6f5ee934),  # ret_cc12 180B/65
    (0x6f5eeb06, 0x6f5eeaa0, 0x6f5eeb31),  # ret_cc15 145B/53
    (0x6f5f0902, 0x6f5f07e0, 0x6f5f094a),  # ret_cc6 362B/122
    (0x6f8a8c6a, 0x6f8a8ad0, 0x6f8a8e8b),  # ret_cc5 955B/316
    (0x6f8ac41c, 0x6f8ac2d0, 0x6f8ac50c),  # hit_cc 572B/198
    (0x6f8ac439, 0x6f8ac2d0, 0x6f8ac50c),  # hit_cc 572B/198
    (0x6f8ac456, 0x6f8ac2d0, 0x6f8ac50c),  # hit_cc 572B/198
    (0x6f22f29c, 0x6f22ef93, 0x6f22f673),  # ret_cc13 1760B/14
    (0x6f3d817c, 0x6f3d8120, 0x6f3d81a0),  # ret_seamless_prologue 128B/53
    (0x6f3dbe03, 0x6f3dbd90, 0x6f3dbe47),  # ret_cc9 183B/78
    (0x6f3e0c71, 0x6f3e0c30, 0x6f3e0ca8),  # ret_cc8 120B/49
    (0x6f3e11db, 0x6f3e1080, 0x6f3e1379),  # ret_cc7 761B/265
    (0x6f3e13c7, 0x6f3e1380, 0x6f3e1439),  # ret_cc7 185B/79
    (0x6f3e5319, 0x6f3e5110, 0x6f3e5485),  # ret_cc11 885B/313
    (0x6f40eeef, 0x6f40ee30, 0x6f40ef43),  # ret_cc13 275B/101
    (0x6f41a89e, 0x6f41a870, 0x6f41aa45),  # ret_cc11 469B/168
    (0x6f41b1af, 0x6f41b140, 0x6f41b37e),  # ret_cc2 574B/174
    (0x6f41b245, 0x6f41b140, 0x6f41b37e),  # ret_cc2 574B/174
    (0x6f47616e, 0x6f475eb0, 0x6f4763ec),  # ret_cc4 1340B/391
    (0x6f4766d6, 0x6f4765f0, 0x6f4768bb),  # ret_cc5 715B/245
    (0x6f477b19, 0x6f477a50, 0x6f477e44),  # ret_cc12 1012B/341
    (0x6f47837f, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f478d20, 0x6f478ce0, 0x6f478e93),  # ret_cc13 435B/164
    (0x6f47901b, 0x6f478ea0, 0x6f479082),  # ret_cc14 482B/170
    (0x6f479156, 0x6f479090, 0x6f4791b0),  # ret_seamless_prologue 288B/108
    (0x6f47b78e, 0x6f47b720, 0x6f47b7a7),  # ret_cc9 135B/51
    (0x6f47cd08, 0x6f47cc60, 0x6f47cdbf),  # ret_cc1 351B/129
    (0x6f480b42, 0x6f480a00, 0x6f480c70),  # ret_seamless_prologue 624B/194
    (0x6f49b2c2, 0x6f49b280, 0x6f49b2e6),  # ret_cc10 102B/46
    (0x6f4a0ed0, 0x6f4a0d30, 0x6f4a0eec),  # ret_cc4 444B/168
    (0x6f4a172a, 0x6f4a1660, 0x6f4a1782),  # ret_cc14 290B/115
    (0x6f4a209f, 0x6f4a1e80, 0x6f4a21a9),  # ret_cc7 809B/274
    (0x6f4a21bd, 0x6f4a21b0, 0x6f4a21ec),  # ret_cc4 60B/24
    (0x6f4fbab7, 0x6f4fba60, 0x6f4fbbc9),  # ret_cc7 361B/124
    (0x6f52faeb, 0x6f52f980, 0x6f52fdb1),  # ret_cc15 1073B/356
    (0x6f5832d7, 0x6f583230, 0x6f583418),  # ret_cc8 488B/195
    (0x6f591a42, 0x6f591a10, 0x6f591ae4),  # ret_cc12 212B/57
    (0x6f5ea5e8, 0x6f5ea490, 0x6f5ea81f),  # ret_cc1 911B/266
    (0x6f5f2c1f, 0x6f5f2bf0, 0x6f5f2dc3),  # ret_cc13 467B/22
    (0x6f608c8d, 0x6f608c80, 0x6f608cbc),  # ret_cc4 60B/24
    (0x6f6090e0, 0x6f6090d0, 0x6f60919f),  # ret_cc1 207B/79
    (0x6f672351, 0x6f671fd0, 0x6f6726f5),  # ret_cc11 1829B/574
    (0x6f898a5a, 0x6f898820, 0x6f898baa),  # ret_cc6 906B/298
    (0x6f8acc76, 0x6f8aca10, 0x6f8ace4c),  # ret_cc4 1084B/365
    (0x6f3b7251, 0x6f3b71a0, 0x6f3b7829),  # ret_cc7 1673B/402
    (0x6f47708c, 0x6f476f80, 0x6f477a4c),  # hit_cc 2764B/832
    (0x6f477af2, 0x6f477a50, 0x6f477e44),  # ret_cc12 1012B/341
    (0x6f47839e, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f478d65, 0x6f478ce0, 0x6f478e93),  # ret_cc13 435B/164
    (0x6f478de1, 0x6f478ce0, 0x6f478e93),  # ret_cc13 435B/164
    (0x6f47ae12, 0x6f47adf0, 0x6f47ae3e),  # ret_cc2 78B/34
    (0x6f47ae62, 0x6f47ae40, 0x6f47ae8e),  # ret_cc2 78B/34
    (0x6f47cb4c, 0x6f47cb10, 0x6f47cbb1),  # ret_cc15 161B/57
    (0x6f47cb77, 0x6f47cb10, 0x6f47cbb1),  # ret_cc15 161B/57
    (0x6f47d870, 0x6f47d7d0, 0x6f47d9b5),  # ret_cc11 485B/158
    (0x6f48029b, 0x6f47ff50, 0x6f4809fb),  # ret_cc5 2731B/768
    (0x6f481091, 0x6f481000, 0x6f481132),  # ret_cc14 306B/102
    (0x6f5caa59, 0x6f5ca8d0, 0x6f5caae7),  # ret_cc9 535B/169
    (0x6f5d2a0c, 0x6f5d2950, 0x6f5d2a6f),  # ret_cc1 287B/100
    (0x6f8ac216, 0x6f8ac200, 0x6f8ac25c),  # ret_cc4 92B/34
    (0x6f8ac243, 0x6f8ac200, 0x6f8ac25c),  # ret_cc4 92B/34
    (0x6f476356, 0x6f475eb0, 0x6f4763ec),  # ret_cc4 1340B/391
    (0x6f476640, 0x6f4765f0, 0x6f4768bb),  # ret_cc5 715B/245
    (0x6f476d4a, 0x6f476cc0, 0x6f476f7b),  # ret_cc5 699B/234
    (0x6f476e96, 0x6f476cc0, 0x6f476f7b),  # ret_cc5 699B/234
    (0x6f47706f, 0x6f476f80, 0x6f477a4c),  # hit_cc 2764B/832
    (0x6f477760, 0x6f476f80, 0x6f477a4c),  # hit_cc 2764B/832
    (0x6f47789b, 0x6f476f80, 0x6f477a4c),  # hit_cc 2764B/832
    (0x6f477ad1, 0x6f477a50, 0x6f477e44),  # ret_cc12 1012B/341
    (0x6f4783a6, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f478d77, 0x6f478ce0, 0x6f478e93),  # ret_cc13 435B/164
    (0x6f478e0a, 0x6f478ce0, 0x6f478e93),  # ret_cc13 435B/164
    (0x6f479043, 0x6f478ea0, 0x6f479082),  # ret_cc14 482B/170
    (0x6f479187, 0x6f479090, 0x6f4791b0),  # ret_seamless_prologue 288B/108
    (0x6f479361, 0x6f4791b0, 0x6f4793c5),  # ret_cc11 533B/108
    (0x6f47a36b, 0x6f47a2f0, 0x6f47a3c1),  # ret_cc15 209B/148
    (0x6f47cd37, 0x6f47cc60, 0x6f47cdbf),  # ret_cc1 351B/129
    (0x6f47d4f2, 0x6f47d250, 0x6f47d7cc),  # jmp_tail_cc4 1404B/427
    (0x6f47d893, 0x6f47d7d0, 0x6f47d9b5),  # ret_cc11 485B/158
    (0x6f4802bf, 0x6f47ff50, 0x6f4809fb),  # ret_cc5 2731B/768
    (0x6f480b1a, 0x6f480a00, 0x6f480c70),  # ret_seamless_prologue 624B/194
    (0x6f480b7b, 0x6f480a00, 0x6f480c70),  # ret_seamless_prologue 624B/194
    (0x6f480bd5, 0x6f480a00, 0x6f480c70),  # ret_seamless_prologue 624B/194
    (0x6f4810b4, 0x6f481000, 0x6f481132),  # ret_cc14 306B/102
    (0x6f481501, 0x6f4813d0, 0x6f4815e1),  # ret_cc15 529B/175
    (0x6f477c2c, 0x6f477a50, 0x6f477e44),  # ret_cc12 1012B/341
    (0x6f47841e, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
    (0x6f479313, 0x6f4791b0, 0x6f4793c5),  # ret_cc11 533B/108
    (0x6f480b94, 0x6f480a00, 0x6f480c70),  # ret_seamless_prologue 624B/194
    (0x6f5e5995, 0x6f5e5850, 0x6f5e59ac),  # ret_cc4 348B/100
    (0x6f8a2437, 0x6f8a2290, 0x6f8a252b),  # ret_cc5 667B/225
    (0x6f478436, 0x6f4782c0, 0x6f478458),  # ret_cc8 408B/152
]
for _s, _h, _he in HOSTS:
    ck("X-B.st_%s" % hex(_s), _h <= _s < _he, "%s∈[%s,%s)" % (hex(_s), hex(_h), hex(_he)))
ck("X-B.hosts_n", len(HOSTS) == 125, "read=%d" % len(HOSTS))
# D5 ccrun 站（0x6f22f29c 宿主非 55 序言形）
ck("X-B.D5_ccrun_station", 0x6f22ef93 <= 0x6f22f29c < 0x6f22f673, "0x6f22f29c∈ccrun 宿主 0x6f22ef93")

# ============ X-C C2 caller 4 站 cc-run 真宿主闭合（lesson 171） ============
ck("X-C.host_extent", raw(0x6f479a60, 1) == bytes.fromhex("56") and raw(0x6f479a61, 3) == bytes.fromhex("8b7130"), "FUN_6f479a60 push esi 序言（非 55 形）＋mov esi,[ecx+0x30]")
ck("X-C.host_e8_head", DATA[va2off(0x6f479a6b)] == 0xE8, "head call 0x6f038ae0（0x6f479a6b 站 E8）")

ck("X-C.host_sha", hashlib.sha256(raw(0x6f479a60, 0x8D)).hexdigest() == "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160", "FUN_6f479a60 141B 全 sha 钉")
for _s in (0x6f479a74, 0x6f479aa9, 0x6f479ac7, 0x6f479ae3):
    ck("X-C.st_%s" % hex(_s), 0x6f479a60 <= _s < 0x6f479aed, "%s∈FUN_6f479a60 extent" % hex(_s))


# ============ X2 消化窗增量（BATTLE-CARRY14-EV）＝FUN_6f479a60 own-body 全转录（XH·前身钉 extent/sha·SEQ 未转录沿留闭合） ============
XH_SEQ = [
    ("0x6f479a60", "56", "push", "esi"),
    ("0x6f479a61", "8b7130", "mov", "esi, dword ptr [ecx + 0x30]"),
    ("0x6f479a64", "57", "push", "edi"),
    ("0x6f479a65", "33ff", "xor", "edi, edi"),
    ("0x6f479a67", "85f6", "test", "esi, esi"),
    ("0x6f479a69", "7507", "jne", "0x6f479a72"),
    ("0x6f479a6b", "e870f0bbff", "call", "0x6f038ae0"),
    ("0x6f479a70", "8bf0", "mov", "esi, eax"),
    ("0x6f479a72", "8bce", "mov", "ecx, esi"),
    ("0x6f479a74", "e8e7542000", "call", "0x6f67ef60"),
    ("0x6f479a79", "8b4830", "mov", "ecx, dword ptr [eax + 0x30]"),
    ("0x6f479a7c", "81f96a010d00", "cmp", "ecx, 0xd016a"),
    ("0x6f479a82", "740f", "je", "0x6f479a93"),
    ("0x6f479a84", "81f969010d00", "cmp", "ecx, 0xd0169"),
    ("0x6f479a8a", "750c", "jne", "0x6f479a98"),
    ("0x6f479a8c", "8bce", "mov", "ecx, esi"),
    ("0x6f479a8e", "e89da01f00", "call", "0x6f673b30"),
    ("0x6f479a93", "5f", "pop", "edi"),
    ("0x6f479a94", "33c0", "xor", "eax, eax"),
    ("0x6f479a96", "5e", "pop", "esi"),
    ("0x6f479a97", "c3", "ret", ""),
    ("0x6f479a98", "81f968010d00", "cmp", "ecx, 0xd0168"),
    ("0x6f479a9e", "750e", "jne", "0x6f479aae"),
    ("0x6f479aa0", "8bce", "mov", "ecx, esi"),
    ("0x6f479aa2", "e889a01f00", "call", "0x6f673b30"),
    ("0x6f479aa7", "8bce", "mov", "ecx, esi"),
    ("0x6f479aa9", "e8b2542000", "call", "0x6f67ef60"),
    ("0x6f479aae", "81783063010d00", "cmp", "dword ptr [eax + 0x30], 0xd0163"),
    ("0x6f479ab5", "7515", "jne", "0x6f479acc"),
    ("0x6f479ab7", "8bce", "mov", "ecx, esi"),
    ("0x6f479ab9", "e8426f1e00", "call", "0x6f660a00"),
    ("0x6f479abe", "8bce", "mov", "ecx, esi"),
    ("0x6f479ac0", "e86ba01f00", "call", "0x6f673b30"),
    ("0x6f479ac5", "8bce", "mov", "ecx, esi"),
    ("0x6f479ac7", "e894542000", "call", "0x6f67ef60"),
    ("0x6f479acc", "8178306f010d00", "cmp", "dword ptr [eax + 0x30], 0xd016f"),
    ("0x6f479ad3", "7513", "jne", "0x6f479ae8"),
    ("0x6f479ad5", "8bce", "mov", "ecx, esi"),
    ("0x6f479ad7", "bf01000000", "mov", "edi, 1"),
    ("0x6f479adc", "e84fa01f00", "call", "0x6f673b30"),
    ("0x6f479ae1", "8bce", "mov", "ecx, esi"),
    ("0x6f479ae3", "e878542000", "call", "0x6f67ef60"),
    ("0x6f479ae8", "8bc7", "mov", "eax, edi"),
    ("0x6f479aea", "5f", "pop", "edi"),
    ("0x6f479aeb", "5e", "pop", "esi"),
    ("0x6f479aec", "c3", "ret", ""),
]
IT_SEQ = [
    ("0x6f8912e0", "55", "push", "ebp"),
    ("0x6f8912e1", "8bec", "mov", "ebp, esp"),
    ("0x6f8912e3", "6aff", "push", "-1"),
    ("0x6f8912e5", "68100d946f", "push", "0x6f940d10"),
    ("0x6f8912ea", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8912f0", "50", "push", "eax"),
    ("0x6f8912f1", "51", "push", "ecx"),
    ("0x6f8912f2", "53", "push", "ebx"),
    ("0x6f8912f3", "56", "push", "esi"),
    ("0x6f8912f4", "57", "push", "edi"),
    ("0x6f8912f5", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8912fa", "33c5", "xor", "eax, ebp"),
    ("0x6f8912fc", "50", "push", "eax"),
    ("0x6f8912fd", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f891300", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f891306", "ff7508", "push", "dword ptr [ebp + 8]"),
    ("0x6f891309", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f89130f", "e8ec1e93ff", "call", "0x6f1c3200"),
    ("0x6f891314", "8bc8", "mov", "ecx, eax"),
    ("0x6f891316", "e865709dff", "call", "0x6f268380"),
    ("0x6f89131b", "33f6", "xor", "esi, esi"),
    ("0x6f89131d", "8bd8", "mov", "ebx, eax"),
    ("0x6f89131f", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f891322", "8975fc", "mov", "dword ptr [ebp - 4], esi"),
    ("0x6f891325", "85db", "test", "ebx, ebx"),
    ("0x6f891327", "7423", "je", "0x6f89134c"),
    ("0x6f891329", "e84261ddff", "call", "0x6f667470"),
    ("0x6f89132e", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f891330", "8bcb", "mov", "ecx, ebx"),
    ("0x6f891332", "8bf8", "mov", "edi, eax"),
    ("0x6f891334", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f891337", "8bd7", "mov", "edx, edi"),
    ("0x6f891339", "8bc8", "mov", "ecx, eax"),
    ("0x6f89133b", "e8b0e879ff", "call", "0x6f02fbf0"),
    ("0x6f891340", "85c0", "test", "eax, eax"),
    ("0x6f891342", "7408", "je", "0x6f89134c"),
    ("0x6f891344", "ff4304", "inc", "dword ptr [ebx + 4]"),
    ("0x6f891347", "8bf3", "mov", "esi, ebx"),
    ("0x6f891349", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f89134c", "c745fc01000000", "mov", "dword ptr [ebp - 4], 1"),
    ("0x6f891353", "85f6", "test", "esi, esi"),
    ("0x6f891355", "7504", "jne", "0x6f89135b"),
    ("0x6f891357", "33db", "xor", "ebx, ebx"),
    ("0x6f891359", "eb47", "jmp", "0x6f8913a2"),
    ("0x6f89135b", "6a1f", "push", "0x1f"),
    ("0x6f89135d", "8d8664010000", "lea", "eax, [esi + 0x164]"),
    ("0x6f891363", "c7055c18bf6f00000000", "mov", "dword ptr [0x6fbf185c], 0"),
    ("0x6f89136d", "50", "push", "eax"),
    ("0x6f89136e", "ff358c82bb6f", "push", "dword ptr [0x6fbb828c]"),
    ("0x6f891374", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f891376", "8bce", "mov", "ecx, esi"),
    ("0x6f891378", "6a08", "push", "8"),
    ("0x6f89137a", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f891380", "50", "push", "eax"),
    ("0x6f891381", "6a17", "push", "0x17"),
    ("0x6f891383", "6a02", "push", "2"),
    ("0x6f891385", "8d4508", "lea", "eax, [ebp + 8]"),
    ("0x6f891388", "50", "push", "eax"),
    ("0x6f891389", "6820dc886f", "push", "0x6f88dc20"),
    ("0x6f89138e", "e8cdfcdcff", "call", "0x6f661060"),
    ("0x6f891393", "33db", "xor", "ebx, ebx"),
    ("0x6f891395", "83c424", "add", "esp, 0x24"),
    ("0x6f891398", "833d5c18bf6f02", "cmp", "dword ptr [0x6fbf185c], 2"),
    ("0x6f89139f", "0f9dc3", "setge", "bl"),
    ("0x6f8913a2", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8913a9", "85f6", "test", "esi, esi"),
    ("0x6f8913ab", "740b", "je", "0x6f8913b8"),
    ("0x6f8913ad", "ff4e04", "dec", "dword ptr [esi + 4]"),
    ("0x6f8913b0", "7506", "jne", "0x6f8913b8"),
    ("0x6f8913b2", "8b16", "mov", "edx, dword ptr [esi]"),
    ("0x6f8913b4", "8bce", "mov", "ecx, esi"),
    ("0x6f8913b6", "ff12", "call", "dword ptr [edx]"),
    ("0x6f8913b8", "8bc3", "mov", "eax, ebx"),
    ("0x6f8913ba", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8913bd", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8913c4", "59", "pop", "ecx"),
    ("0x6f8913c5", "5f", "pop", "edi"),
    ("0x6f8913c6", "5e", "pop", "esi"),
    ("0x6f8913c7", "5b", "pop", "ebx"),
    ("0x6f8913c8", "8be5", "mov", "esp, ebp"),
    ("0x6f8913ca", "5d", "pop", "ebp"),
    ("0x6f8913cb", "c3", "ret", ""),
]
_xh = decomp(0x6f479a60, 0x8D)
ck("XH.seq_n", len(_xh) == 46, "read=%d" % len(_xh))
ck("XH.seq_tuples", _xh == XH_SEQ, "first=%s" % [i for i, (g, w) in enumerate(zip(_xh, XH_SEQ)) if g != w][:1])
ck("XH.tail_pad", raw(0x6f479aed, 3) == b"\xcc\xcc\xcc", "tail cc x3")
ck("XH.tail_next", raw(0x6f479af0, 3) == bytes.fromhex("816120"), "")
ck("XH.pre_cc", raw(0x6f479a58, 8) == b"\xcc" * 8, "pre cc x8")
ck("XH.body_sha256", hashlib.sha256(raw(0x6f479a60, 0x8D)).hexdigest() == "abe512b081b4bf71a03a91bdb8bf5cec5a81262aa221311495977ab92fdb0160", "")
ck("XH.rets", [g for g in _xh if g[2] == "ret"] == [("0x6f479a97", "c3", "ret", ""), ("0x6f479aec", "c3", "ret", "")], "")
# owner 当前订单 id 五值分派站（[订单对象+0x30]·cmp imm32 形字节钉）
ck("XH.cmp_ids", raw(0x6f479a7c, 6) == bytes.fromhex("81f96a010d00") and raw(0x6f479a84, 6) == bytes.fromhex("81f969010d00") and raw(0x6f479a98, 6) == bytes.fromhex("81f968010d00") and raw(0x6f479aae, 7) == bytes.fromhex("81783063010d00") and raw(0x6f479acc, 7) == bytes.fromhex("8178306f010d00"), "")
ck("XH.read_slot", raw(0x6f479a79, 3) == bytes.fromhex("8b4830"), "[eax+0x30] 订单 id 读站")
ck("XH.early_ret0", raw(0x6f479a93, 5) == bytes.fromhex("5f33c05ec3"), "0xd016a 支 pop edi/xor eax,eax/pop esi/ret 早退")
ck("XH.edi1", raw(0x6f479ad7, 5) == bytes.fromhex("bf01000000") and raw(0x6f479ae8, 2) == bytes.fromhex("8bc7"), "0xd016f 支 edi=1＋尾 mov eax,edi")
for _s in (0x6f479a74, 0x6f479aa9, 0x6f479ac7, 0x6f479ae3):
    ck("XH.c2_station_%s" % hex(_s), raw(_s, 1) == b"\xe8" and _s + 5 + struct.unpack("<i", raw(_s + 1, 4))[0] == 0x6f67ef60, "call C2 0x6f67ef60")
for _s in (0x6f479a8e, 0x6f479aa2, 0x6f479ac0, 0x6f479adc):
    ck("XH.xc1_station_%s" % hex(_s), raw(_s, 1) == b"\xe8" and _s + 5 + struct.unpack("<i", raw(_s + 1, 4))[0] == 0x6f673b30, "call 0x6f673b30")
ck("XH.xc2_station", raw(0x6f479ab9, 1) == b"\xe8" and 0x6f479ab9 + 5 + struct.unpack("<i", raw(0x6f479aba, 4))[0] == 0x6f660a00, "call 0x6f660a00")
_st, _dw = census(0x6f479a60)
ck("XH.census", [hex(x) for x, g in _st if g == "E8"] == ["0x6f476d13", "0x6f47fd33"] and [x for x, g in _st if g == "E9"] == [] and _dw == [], "read=%s" % [hex(x) + ":" + g for x, g in _st])
# XH caller 宿主 containment＋extent/sha（HC1＝e0340 L635 尾链 join·HC2＝SEH 帧新钉）＋XH callee 新钉
ck("XH.HC1_body", hashlib.sha256(raw(0x6f476cc0, 0x2BB)).hexdigest() == "2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3" and raw(0x6f476cc0, 0x2BB)[-1:] != b"\xcc", "HC1 699B/234条 ret_cc5")
ck("XH.HC1_pad", raw(0x6f476f7b, 5) == b"\xcc" * 5 and raw(0x6f476f80, 3).hex() == "558bec", "tail cc/tail_next")
ck("XH.HC2_body", hashlib.sha256(raw(0x6f47fb50, 0x22B)).hexdigest() == "304b188cef6e75a17c5fe9fd164d35c536be372aea53efa7d985cb73410db1e9" and raw(0x6f47fb50, 0x22B)[-1:] != b"\xcc", "HC2 555B/172条 ret_cc5")
ck("XH.HC2_pad", raw(0x6f47fd7b, 5) == b"\xcc" * 5 and raw(0x6f47fd80, 3).hex() == "558bec", "tail cc/tail_next")
ck("XH.XC1_body", hashlib.sha256(raw(0x6f673b30, 0xF4)).hexdigest() == "64ac7fbcb49c5e9524ceef9c32584e8fba8df9a83ac3866338950d1cdf8b6282" and raw(0x6f673b30, 0xF4)[-1:] != b"\xcc", "XC1 244B/76条 jmp_tail_cc12")
ck("XH.XC1_pad", raw(0x6f673c24, 12) == b"\xcc" * 12 and raw(0x6f673c30, 3).hex() == "558bec", "tail cc/tail_next")
ck("XH.XC2_body", hashlib.sha256(raw(0x6f660a00, 0x27)).hexdigest() == "5aa58c6fac1ec6367c5e6c6dd2753842540e3658e2435e5948c1e8e0bb7f561e" and raw(0x6f660a00, 0x27)[-1:] != b"\xcc", "XC2 39B/11条 ret_cc9")
ck("XH.XC2_pad", raw(0x6f660a27, 9) == b"\xcc" * 9 and raw(0x6f660a30, 3).hex() == "558bec", "tail cc/tail_next")
ck("XH.caller_containment", 0x6f476cc0 <= 0x6f476d13 < 0x6f476f7b and 0x6f47fb50 <= 0x6f47fd33 < 0x6f47fd7b, "")
ck("XH.HC1_callers", [hex(x) for x, g in census(0x6f476cc0)[0]] == ["0x6f4763c2", "0x6f4769ce", "0x6f480c3e"] and 0x6f480a00 <= 0x6f480c3e < 0x6f480c70, "HC1 callers 三站·0x6f480c3e∈K3 R550 既钉 extent（e0340 L635 尾链 join·余两站宿主未核沿留）")
ck("XH.XC1_census_n", len(census(0x6f673b30)[0]) == 54 and len(census(0x6f660a00)[0]) == 8, "")
ck("XH.XC2_head", raw(0x6f660a03, 6) == bytes.fromhex("8d8e80010000") and raw(0x6f660a0e, 7) == bytes.fromhex("f6868002000040"), "lea ecx,[esi+0x180]＋test byte [esi+0x280],0x40＝e0264:53 腐蚀布防旗同域 join")
ck("XH.C2_head", raw(0x6f67ef60, 22).hex() == "8b817801000081c174010000230183f8ff750333c0c3", "C2 当前订单对象句柄对 [+0x174/+0x178] 读＋解析转发（R551 既钉零漂移）")

# ============ X3 IsTowered 栈参去向（R551 沿留⑥闭合·R550④『0x17 号订单』读法勘正候选） ============
_it = decomp(0x6f8912e0, 0xEC)
ck("IT.seq_n", len(_it) == 82, "read=%d" % len(_it))
ck("IT.seq_tuples", _it == IT_SEQ, "first=%s" % [i for i, (g, w) in enumerate(zip(_it, IT_SEQ)) if g != w][:1])
ck("IT.body_sha256", hashlib.sha256(raw(0x6f8912e0, 0xEC)).hexdigest() == "dc07186f11e71684c42966694aa57adbc18fa204f69c590fc360f09b66c6eeb0", "R550 既钉零漂移")
ck("IT.tail", raw(0x6f8913cc, 4) == b"\xcc" * 4 and raw(0x6f8913d0, 3).hex() == "8b81dc" and raw(0x6f8912dc, 4) == b"\xcc" * 4, "")
# 栈事件序列（机器钉）：四枚先行 push → vt+0xec 虚调（bare ret 零清栈）→五枚 push → call 0x6f661060 → add esp,0x24
EV = [(0x6f89135b, "6a1f"), (0x6f89135d, "8d8664010000"), (0x6f891363, "c7055c18bf6f00000000"), (0x6f89136d, "50"), (0x6f89136e, "ff358c82bb6f"),
     (0x6f891374, "8b06"), (0x6f891376, "8bce"), (0x6f891378, "6a08"), (0x6f89137a, "ff90ec000000"), (0x6f891380, "50"), (0x6f891381, "6a17"),
     (0x6f891383, "6a02"), (0x6f891385, "8d4508"), (0x6f891388, "50"), (0x6f891389, "6820dc886f"), (0x6f89138e, "e8cdfcdcff"), (0x6f891395, "83c424"),
     (0x6f891398, "833d5c18bf6f02"), (0x6f89139f, "0f9dc3")]
for _a, _h in EV:
    ck("IT.ev_%s" % hex(_a), raw(_a, len(_h) // 2).hex() == _h, "")
ck("IT.call_target", 0x6f89138e + 5 + struct.unpack("<i", raw(0x6f89138f, 4))[0] == 0x6f661060, "")
ck("IT.stack_account", 0x24 == 4 * 9 and [hex(a) for a, h in EV if h[:2] in ("50", "6a", "68") or h.startswith("ff35")] == ["0x6f89135b", "0x6f89136d", "0x6f89136e", "0x6f891378", "0x6f891380", "0x6f891381", "0x6f891383", "0x6f891388", "0x6f891389"], "9 参 cdecl caller 清栈（四枚先行 push＋五枚后续 push）")
# CUnit vt+0xec 目标＝FUN_6f668670 owner getter 微体（bare ret·[ecx+0x58]）
ck("IT.og_body", raw(0x6f668670, 4) == bytes.fromhex("8b4158c3") and raw(0x6f668674, 12) == b"\xcc" * 12, "mov eax,[ecx+0x58]; ret")
ck("IT.vt_slot", struct.unpack("<I", raw(0x6fa4a7f0, 4))[0] == 0x6f668670 and 0x6fa4a704 + 0xEC == 0x6fa4a7f0, "CUnit vt 0x6fa4a704+0xec 槽＝dword 唯一引用")
_st, _dw = census(0x6f668670)
ck("IT.og_census", _st == [] and [(hex(x), g) for x, g in _dw] == [("0x6fa4a7f0", ".rdata")], "read=%s" % [(hex(x), s) for x, s in _dw])
# 枚举查询核 0x6f661060 tag 跳表（e0250:714/e0264:320/e0333:922 既档 join）：循环尾 cmp ecx,0x1f; ja; jmp [ecx*4+0x6f661bf0]
ck("IT.tag_loop", raw(0x6f661167, 3) == bytes.fromhex("83f91f") and raw(0x6f66116a, 2) == bytes.fromhex("77f5") and raw(0x6f66116c, 7) == bytes.fromhex("ff248df01b666f"), "")
_tb = [struct.unpack("<I", raw(0x6f661bf0 + 4 * i, 4))[0] for i in range(32)]
ck("IT.tag_table", _tb[0x17] == 0x6f66131d and _tb[8] == 0x6f66117a and _tb[0x1F] == 0x6f6613de and all(0x6f661173 <= x < 0x6f661bf0 for x in _tb), "tag 0x17(23)→臂 0x6f66131d·8→0x6f66117a·0x1f 终结→0x6f6613de")

# ============ X4 [0x6fbb828c] 八场址定谳（R551 沿留④·唯一修值方＝CRT 初始化 thunk→FUN_6f053b90） ============
S828C = [
    ("T0", 0x6F001A96, 0x6F001A95, "b98c82bb6f", 0x6F001A90, 0xF, "2c75696dfa34f3b2edb894c5b1b3d082da0916a249be4efe61933f87907a27e1"),  # jmp_tail_cc1
    ("T1", 0x6F34D720, 0x6F34D71F, "688c82bb6f", 0x6F34D500, 0x367, "2ebab65703891ac8e5b8322769ae37f61a510e03755006822941144ce9c97666"),  # ret_cc9
    ("T2", 0x6F5E94E8, 0x6F5E94E7, "688c82bb6f", 0x6F5E94A0, 0xCB, "eaf1b7db6767ca3bb6928378c12265b90538f17d36c9707028f6de80f25cd6d7"),  # ret_cc5
    ("T3", 0x6F8903F5, 0x6F8903F3, "ff358c82bb6f", 0x6F890110, 0x4A1, "ae01194451dd8f55e3a193813500ba29e727ed79f3e0737204e20c64d0b37bf2"),  # jmp_tail_cc15
    ("T4", 0x6F891370, 0x6F89136E, "ff358c82bb6f", 0x6F8912E0, 0xEC, "dc07186f11e71684c42966694aa57adbc18fa204f69c590fc360f09b66c6eeb0"),  # ret_cc4
    ("T5", 0x6F8A0F83, 0x6F8A0F81, "ff358c82bb6f", 0x6F8A0EC0, 0x1E6, "2f5a5d0e73fe10f4abb64b02d5a3cae13b6595287e2c0c6d32b7eaa0fc615a5a"),  # ret_cc10
    ("T6", 0x6F8A5949, 0x6F8A5947, "ff358c82bb6f", 0x6F8A58C0, 0x1EB, "7df4168b59b9b96fd87249331eef444983dac1c6526cd95f643508559bd7b035"),  # ret_cc5
    ("T7", 0x6F8AD151, 0x6F8AD14F, "ff358c82bb6f", 0x6F8ACE50, 0x516, "0b1b6c83bcf99101971356f8b9d0b2567a4c1b8d7bf1d3d87fe2c4d9a5536166"),  # ret_cc10
]
_st, _dw = census(0x6fbb828c)
ck("X4.fields", [hex(x) for x, s in _dw] == [hex(r[1]) for r in S828C] and _st == [], "read=%s" % [hex(x) for x, s in _dw])
for (_t, _f, _i, _h, _hl, _hs, _hsha) in S828C:
    ck("X4.ins_%s" % _t, raw(_f, 4) == bytes.fromhex("8c82bb6f") and raw(_i, len(_h) // 2).hex() == _h, "场址四字节＋指令字节")
    ck("X4.host_%s" % _t, _hl <= _i < _hl + _hs and hashlib.sha256(raw(_hl, _hs)).hexdigest() == _hsha, "宿主 extent containment＋sha")
ck("X4.thunk", raw(0x6f001a90, 5) == bytes.fromhex("bab0040000") and raw(0x6f001a9a, 1) == b"\xe9" and 0x6f001a9f + struct.unpack("<i", raw(0x6f001a9b, 4))[0] == 0x6f053b90 and raw(0x6f001a9f, 1) == b"\xcc" and raw(0x6f001a8f, 1) == b"\xcc", "mov edx,0x4b0; mov ecx,0x6fbb828c; jmp 0x6f053b90（cc 环绕）")
ck("X4.ctor", raw(0x6f053b90, 9).hex() == "578bf985d275068917" and raw(0x6f053b97, 2) == bytes.fromhex("8917"), "FUN_6f053b90 零臂 mov [edi],edx 写站（int→f32 构造器 e0250:439 既档）")
ck("X4.t1_mul", raw(0x6f34d724, 11).hex() == "8d55088d4de0e8b150d0ff" and 0x6f34d72f + struct.unpack("<i", raw(0x6f34d72b, 4))[0] == 0x6f0527e0, "T1 push 槽址→soft_mul 0x6f0527e0 实参（byref 读）")
ck("X4.t2_call", raw(0x6f5e94ec, 10).hex() == "8d4df0518d8864010000" and 0x6f5e94fb + struct.unpack("<i", raw(0x6f5e94f7, 4))[0] == 0x6f03ee40, "T2 push 槽址→0x6f03ee40 实参（byref）")
ck("X4.t3_call", raw(0x6f8903f9, 10).hex() == "c7056018bf6f00000000" and raw(0x6f89040e, 5) == bytes.fromhex("68e0ea886f") and 0x6f890418 + struct.unpack("<i", raw(0x6f890414, 4))[0] == 0x6f661060 and raw(0x6f890418, 3) == bytes.fromhex("83c424"), "T3 计数槽 [0x6fbf1860] 清零＋cb 0x6f88eae0＋call 0x6f661060＋add esp,0x24")
ck("X4.t5_call", raw(0x6f8a0f92, 5) == bytes.fromhex("6830ac896f") and 0x6f8a0f9c + struct.unpack("<i", raw(0x6f8a0f98, 4))[0] == 0x6f661060 and raw(0x6f8a0f9c, 3) == bytes.fromhex("83c424") and raw(0x6f8a0f9f, 4) == bytes.fromhex("837dfc08"), "T5 cb 0x6f89ac30＋call＋add esp,0x24＋cmp [ebp-4],8")
ck("X4.t6_call", raw(0x6f8a5932, 2) == bytes.fromhex("6a1f") and raw(0x6f8a5952, 5) == bytes.fromhex("68b05a8a6f") and 0x6f8a595c + struct.unpack("<i", raw(0x6f8a5958, 4))[0] == 0x6f661060 and raw(0x6f8a595c, 3) == bytes.fromhex("83c418"), "T6 cb 0x6f8a5ab0＋call＋add esp,0x18（6 参形）")
ck("X4.t7_call", raw(0x6f8ad142, 2) == bytes.fromhex("6a1f") and raw(0x6f8ad15b, 5) == bytes.fromhex("68905e8a6f") and 0x6f8ad165 + struct.unpack("<i", raw(0x6f8ad161, 4))[0] == 0x6f661060 and raw(0x6f8ad168, 3) == bytes.fromhex("83c424"), "T7 cb 0x6f8a5e90＋call＋add esp,0x24（e0340:552 既档 join）")
ck("X4.bss", va2off(0x6fbb828c) is None and va2off(0x6fbb82bc) is None, "槽在 .data 原始末尾 0x6fbb8000 之后＝BSS 运行期单元（e0264b-static 既档）")
ck("X4.writer", sum(1 for (_t, _f, _i, _h, _hl, _hs, _hsha) in S828C if _h[:2] in ("a3", "89")) == 0 and decomp(0x6f001a95, 5) == [("0x6f001a95", "b98c82bb6f", "mov", "ecx, 0x6fbb828c")], "八站零绝对写形·修值方唯 CRT thunk（ecx=&槽→ctor 写）")

# ============ X5 0x6fbb82bc AGILE_DATA 单例槽全节场址读写分类（R551 沿留⑤·e0264:586 引用即闭＋机器复钉） ============

def decode_field(field):
    # 白名单前缀形：back=2（opcode＋modrm mod=00 rm=101 disp32）优先，次 back=1（A1/A3 moffs·68 push imm）
    for back in (2, 1):
        s0 = field - back
        b = raw(s0, 16)
        if back == 2 and not (b[1] & 0xC7 == 0x05 and b[0] not in (0x0F, 0x66, 0xF2, 0xF3)):
            continue
        if back == 1 and b[0] not in (0xA1, 0xA3, 0x68):
            continue
        try:
            ins = next(MD.disasm(b, s0))
        except StopIteration:
            continue
        if ins.address <= field < ins.address + ins.size and "0x6fbb82bc" in ins.op_str:
            return ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str
    return None


_st, _f = census(0x6fbb82bc)
_fld = sorted(x for x, s in _f)
ck("X5.fields_n", len(_fld) == 239 and all(s == ".text" for x, s in _f) and _st == [], "read=%d" % len(_fld))
_W, _R, _U = [], [], []
for _x in _fld:
    _d = decode_field(_x)
    if _d is None:
        _U.append(hex(_x))
    elif _d[3].split(",")[0].endswith("[0x6fbb82bc]"):
        _W.append((hex(_x),) + _d)
    else:
        _R.append(_d)
ck("X5.w_sites", [(hex(w[1]), w[2]) for w in _W] == [("0x6f02f200", "c705bc82bb6f00000000"), ("0x6f02fb67", "a3bc82bb6f")], "read=%s" % [(hex(w[1]), w[2]) for w in _W])
ck("X5.w_forms", _W[0][4] == "dword ptr [0x6fbb82bc], 0" and _W[1][4] == "dword ptr [0x6fbb82bc], eax", "")
ck("X5.r_n", len(_R) == 237 and not _U, "R=%d U=%s" % (len(_R), _U[:4]))
ck("X5.r_all_mov", sorted(set(r[2] for r in _R)) == ["mov"] and sorted(set(r[3].split(",")[1].strip() for r in _R)) == ["dword ptr [0x6fbb82bc]"], "全读形＝mov reg, dword ptr [0x6fbb82bc]")
ck("X5.w1_host", hashlib.sha256(raw(0x6f02fb10, 0xCD)).hexdigest() == "7f77a3eba11a7f5ee7bd0921a8f9da2dc8d43db41e491c1a611976afb052cd7b" and raw(0x6f02fb10, 3) == b"\x55\x8b\xec" and raw(0x6f02fbdd, 3) == b"\xcc" * 3, "A3 写站宿主 FUN_6f02fb10 创建体 205B/58 条＝e0264:586 既钉零漂移")
ck("X5.w2_host", hashlib.sha256(raw(0x6f02f1f0, 0x1B)).hexdigest() == "bdc9f8bc07e02e2f374d23e25eaa82b80e8cb695ffde9e582f473baa365b204d" and raw(0x6f02f1f0, 6).hex() == "8b0dbc82bb6f" and raw(0x6f02f1fe, 2) == bytes.fromhex("ff10"), "C705 写站宿主 FUN_6f02f1f0 27B/8 条＝mov ecx,[槽]→vt slot0(1) 析构→清零")
ck("X5.w_callers", sorted(hex(x) for x, g in census(0x6f02fb10)[0]) == ["0x6f0282d0", "0x6f1c1d1d"] and sorted(hex(x) for x, g in census(0x6f02f1f0)[0]) == ["0x6f027742", "0x6f1c1d13"], "")

# ============ X6 CRT 初始化 thunk 族三件形扫描（mov edx,imm32; mov ecx,&槽; jmp 0x6f053b90）＝e0134:175 动态初始化通道 join ============
_tb0 = raw(0x6f001600, 0xC00)
_th = []
for _i in range(len(_tb0) - 14):
    if _tb0[_i] == 0xBA and _tb0[_i + 5] == 0xB9 and _tb0[_i + 10] == 0xE9:
        _th.append((0x6f001600 + _i, struct.unpack_from("<I", _tb0, _i + 1)[0], struct.unpack_from("<I", _tb0, _i + 6)[0], 0x6f001600 + _i + 15 + struct.unpack_from("<i", _tb0, _i + 11)[0]))
ck("X6.thunk_n", len(_th) == 61 and sum(1 for t in _th if t[3] == 0x6f053b90) == 60 and sum(1 for t in _th if 0x6fbb81c0 <= t[2] < 0x6fbb8400) == 61, "read=%d" % len(_th))
ck("X6.row_828c", (0x6f001a90, 0x4b0, 0x6fbb828c, 0x6f053b90) in _th, "0x6fbb828c ← 0x4b0(1200)")
ck("X6.rows_known", any(t[2] == 0x6fbb81d8 and t[1] == 1 for t in _th) and any(t[2] == 0x6fbb8268 and t[1] == 300 for t in _th) and any(t[2] == 0x6fbb8324 and t[1] == 120 for t in _th), "1.0f/300.0f/120.0f 三既档行 join（e0257k/e0264:587/e0231:807）")

# ============ 摘要叙述常量（生成器注入） ============
SUM_D1 = '== S-D1 FUN_6f47bf10 own-body 全转录（74B/32 条·[ecx+0x20] bit29 早退门＋[ecx+0x2d4..+0x334] 8 槽×12B 双 dword 匹配谓词·census E8 恰 2 {0x6f475f36∈FUN_6f475eb0 1340B/0x6f4782d4∈C1 R551 既钉零漂移}·dword 0） =='
SUM_D2 = '== S-D2 FUN_6f47b330 own-body 全转录（362B/110 条·SEH 帧＋cookie 0x6fb6a774＋[esi+0x40c] soft_sub [0x6fbb81d4]＋|x|<1e-3f 双门＋[esi+0x3ec/0x3f0] 句柄对→0x6f044150→0x6f1d5720〔＝e0213:668 换算体既档 join·非新见〕→vt+0xb8→0x6f03b720→[esi+0x3f8/0x400] vt slot0 双调用→三出参 {[ebp+8]=+0x3fc/[ebp+0xc]=+0x404/[ebp+0x10]=+0x40c}＝三出参查询体·census E8 恰 1 {0x6f4782f5∈C1 零漂移}·dword 0） =='
SUM_D3 = '== S-D3 FUN_6f47ae90 own-body 全转录（173B/64 条·[ebx]=[0x6fbb81d4] 初值→两路 esi∈{0,1} 循环（0x6f47c060 门〔＝E-0269 武器槽有效体既档 join·非新见〕＋[edi+0x2bc/0x2c0] 句柄对＋同款槽门族 {add -2≤6·0x80/1/0x100＝e0257i 武器类型∈2..8 效果族∧武器卡∈{1,0x40,0x80,0x100} 跳过集 join}）→[edi+esi*8+0x258] vs 入参 cmov 取大→尾支 [edi+0x2cc]＝双槽现值查询 max 形·census E8 恰 16 {0x6f478304∈C1 零漂移/0x6f47675f+0x6f4767be∈FUN_6f4765f0 715B 既档 join}·dword 0） =='
SUM_D4 = '== S-D4 FUN_6f479450 own-body 全转录（449B/155 条·**＝武器槽选择体＝e0257 增补三/五既档名 join**〔e0257i-atk-slotselect 伪码全式＋e0257k-atk-asm asm 全解 R27 契约 G6 寄存器面定谳·e0257.md:310 attack_chain.rs weapon_slot_select 既落码〕＝SEQ 字节级机器复钉·原稿『空洞成立』系查库单名假阴性（消化窗对账勘正 ChkL-1）**：ebx=0xdd 失败码初值→两路 esi∈{0,1} 循环（同款槽门族）→0x6f68c7b0〔e0257j 位掩码归一化体〕→0x6f68aa30〔e0257j/k 攻击允许位掩码瀑布门〕(-1,0,0,-1)→min cmovl→0xdd 判→0x36/0xbc 码分支（0x6f695270/0x6f6952b0〔e0257j 自目标双旗判定体〕门）→出参写＝返回码族 {0 选中/0xdd 无有效槽/0x36/0xbc 自目标双旗门} e0257i:34 既档·census E8 恰 21 {0x6f47836d∈C1 零漂移/0x6f480047+0x6f48022e+0x6f48027f+0x6f4802bf∈H1 R549 既钉 2731B 零漂移}·dword 0） =='
SUM_D5 = '== S-D5 FUN_6f651900 own-body 全转录（25B/10 条·转发体＝[ecx+0x1ec] 空→0; ret 8／非空尾跳 0x6f5dd920〔R549 沿留清单成员·own-body 零在档沿留维持〕·census E8 恰 37/E9 0·dword 0） =='
SUM_D6 = '== S-D6 FUN_6f47ad70 own-body 全转录（126B/44 条·同款槽门族→命中支 [esi+0x2cc]→出参／未命中 [esi+edi*8+0x258]＝双源选择体（D3 cmov max 对偶）·census E8 恰 17 {0x6f47839e∈C1 零漂移/0x6f48029b∈H1 零漂移}·dword 0） =='
SUM_D7 = '== S-D7 FUN_6f47ad30 own-body 全转录（52B/18 条·push esi 序言〔非 55 形〕·同款门族→0x6f038ae0 惰取→add eax,0x164→bare ret＝owner+0x164 槽址取器〔IsTowered 扫描装配出参 [esi+0x164] 同域 join〕·census E8 恰 24 {0x6f4783a6∈C1 零漂移/0x6f480b1a+0x6f480b7b+0x6f480bd5∈K3 R550 既钉零漂移}·dword 0） =='
SUM_D8 = '== S-D8 FUN_6f21cb10 own-body 全转录（27B/8 条·test [ecx+0x5c],0x20000000（flags bit29）＋[ecx+0x200]>0 门→1/0＝CUnit+0x5c 旗字既档族 join 谓词体·census E8 恰 6 {0x6f47841e∈C1 零漂移/0x6f480b94∈K3 零漂移}·dword 0） =='
SUM_D9 = '== S-D9 FUN_6f21cdd0 own-body 全转录（22B/9 条·[ecx+0xc]→[eax+0x12]&1 门→1/0＝微谓词体·census E8 恰 1 {0x6f478436∈C1 零漂移}·dword 0） =='
SUM_XC = '== X-C C2 caller 4 站宿主 cc-run 回扫闭合（lesson 171）＝0x6f479a74/9aa9/9ac7/9ae3 四站真宿主＝FUN_6f479a60 [0x6f479a60,0x6f479aed) 141B/46 条 ret_cc3 sha abe512b0…b160（XH 段全 sha 钉·全转录见 XH）＝push esi 序言〔非 55 形坐实·head push esi/mov esi,[ecx+0x30]/0x6f038ae0 惰取〕＝own-body extent/sha 新钉 ＝R551 沿留③就此闭合 =='
SUM_XH = '== S-XH FUN_6f479a60 own-body 全转录（141B/46 条·sha abe512b0…b160 全钉·push esi 序言〔非 55 形〕·[ecx+0x30] owner 惰取 0x6f038ae0→C2 FUN_6f67ef60 当前订单对象解析（句柄对 [+0x174/+0x178]→0x6f044150）→[订单对象+0x30] 订单 id 五值分派 {0xd016a→返 0 早退／0xd0169、0xd0168→0x6f673b30 后落穿／0xd0163→0x6f660a00＋0x6f673b30／0xd016f→edi=1＋0x6f673b30}→返 edi∈{0,1}＝owner 当前订单门控分派体·五订单 id 值域库内零在档（hex/十进制两形全库零命中）＝订单名域沿留·calls {0x6f038ae0×1/0x6f67ef60×4/0x6f673b30×4/0x6f660a00×1}·census E8 恰 2 {0x6f476d13∈FUN_6f476cc0 [.,0x6f476f7b) 699B/234 ret 4×3＝e0340 L635 尾链 join·其 caller 三站 {0x6f480c3e∈K3 FUN_6f480a00 R550 既钉 extent／0x6f4763c2、0x6f4769ce 宿主未核沿留}／0x6f47fd33∈FUN_6f47fb50 [.,0x6f47fd7b) 555B/172 ret 8 SEH 帧＝新钉}·XH callee 新钉 {0x6f673b30 [.,0x6f673c24) 244B/76 jmp_tail_cc12＝同款句柄对 [+0x174/+0x178] 读→解析→尾跳·census E8 恰 54（含 XH 四站）／0x6f660a00 [.,0x6f660a27) 39B/11 push esi 序言＝[esi+0x180] 0x6f0434f0＋byte [esi+0x280]&0x40 门→0x6f677d50＝e0264:53 腐蚀布防旗清除语义 join·census E8/E9 恰 8}·dword 0） =='
SUM_IT = '== S-IT IsTowered FUN_6f8912e0 own-body 全转录（236B/82 条·sha dc07186f…eeb0＝R550 既钉零漂移）＋栈参去向机器定谳（R551 沿留⑥闭合）＝四枚先行 push {0x1f@0x6f89135b／&unit+0x164@0x6f89136d／[0x6fbb828c]@0x6f89136e／8@0x6f891378}→call [eax+0xec]@0x6f89137a（CUnit vt+0xec＝FUN_6f668670 `mov eax,[ecx+0x58]; ret` bare ret 零清栈＝owner getter·vt 槽 0x6fa4a7f0 唯一 dword）→五枚后续 push {owner@0x6f891380／0x17@0x6f891381／2@0x6f891383／&[ebp+8]@0x6f891388／cb 0x6f88dc20@0x6f891389}→call 0x6f661060@0x6f89138e→add esp,0x24@0x6f891395＝9 参 cdecl caller 清栈＝四枚『悬浮』栈参即枚举查询核第 5..8 参（栈共享坐实）＝实参序 (cb,&h,2,0x17,owner,8,range,&pos,0x1f)·计数槽 [0x6fbf185c] 清零站 0x6f891363／cmp 2@0x6f891398／setge bl@0x6f89139f ＝R550④『0x17 号订单』读法勘正候选（0x17＝枚举查询 tag 码·tag 跳表 0x6f661bf0 32 项·0x1f 终结 tag·e0250:714／e0264:320／e0333:922 既档 join·非订单号） =='
SUM_S828C = '== S-828C [0x6fbb828c] 八场址定谳（R551 沿留④闭合·全节 dword 场恰 8·零 E8/E9）＝T0 初始化 thunk [0x6f001a90,0x6f001a9f) 15B/3＝mov edx,0x4b0; mov ecx,0x6fbb828c; jmp 0x6f053b90＝唯一修值方（运行期初值 1200.0f·e0330:110 既档语义 join·int→f32 构造器 85B/39 条 e0250:439 既钉零漂移）／T1 0x6f34d71f push 槽址∈FUN_6f34d500 [.,0x6f34d867) 871B/270（→soft_mul 0x6f0527e0 实参 byref 读→0x6f052f30 float→int→cmp 0xbb8）／T2 0x6f5e94e7 push 槽址∈FUN_6f5e94a0 [.,0x6f5e956b) 203B/69（→0x6f03ee40 实参 byref·E8 callers 0）／T3 0x6f8903f3 push [槽]∈FUN_6f890110 [.,0x6f8905b1) 1185B/358＝GetNextExpansion 扩张评分体（e0330:151 join·计数槽 [0x6fbf1860] 清零·cb 0x6f88eae0·9 参 add esp,0x24）／T4 0x6f89136e∈IsTowered／T5 0x6f8a0f81∈FUN_6f8a0ec0 [.,0x6f8a10a6) 486B/166（e0264:120／e0333-portrait-static:37 世界血条发射链既档·166 条计数 join·cb 0x6f89ac30·9 参·cmp [ebp-4],8）／T6 0x6f8a5947∈FUN_6f8a58c0 [.,0x6f8a5aab) 491B/140（cb 0x6f8a5ab0·6 参 add esp,0x18）／T7 0x6f8ad14f∈FUN_6f8ace50 [.,0x6f8ad366) 1302B/417（e0340:552 既档·cb 0x6f8a5e90·9 参）＝五站全为 0x6f661060 枚举查询核半径实参（tag 8）·零绝对写站 =='
SUM_S82BC = '== S-82BC 0x6fbb82bc AGILE_DATA 单例槽读写分类（R551 沿留⑤＝e0264:586 引用即闭＋机器复钉·全节 dword 场恰 239 全 .text·零 E8/E9）＝写站恰 2 {A3 0x6f02fb67 `mov [槽],eax`∈FUN_6f02fb10 [0x6f02fb10,0x6f02fbdd) 205B/58 创建体（sha 7f77a3eb…cd7b 既钉零漂移·callers 0x6f0282d0/0x6f1c1d1d）／C705 0x6f02f200 `mov [槽],0`∈FUN_6f02f1f0 [0x6f02f1f0,0x6f02f20b) 27B/8 清零体（mov ecx,[槽]→vt slot0(1)→清零·callers 0x6f027742/0x6f1c1d13）}＋读站 237 全 mov reg, dword ptr [槽]·零未解形 =='
SUM_THUNK = '== S-THUNK CRT 初始化 thunk 族三件形扫描 [0x6f001600,0x6f002200)（e0134:175 动态初始化通道 join）＝mov edx,imm32; mov ecx,&槽; jmp 0x6f053b90 形 thunk 61 支（ctor 0x6f053b90 占 60／槽落 0x6fbb81c0..0x6fbb8400 带占 61）＝BSS 软浮点常量带 0x6fbb81c4.. 的运行期初值通道·0x6fbb828c←0x4b0(1200) 行在档·既档行 join {0x6fbb81d8←1／0x6fbb8268←300（e0264:587）／0x6fbb8324←120（e0231:807）} =='

# ============ 摘要（机器生成） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY13-EV 续棒二摘要（battle 台账 R552·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R551 沿留①②③＋余力④⑤⑥＝C1/C2 census callee own-body 新转录八件＋D4 武器槽选择体 SEQ 复钉＋引用即闭九件＋COL 九址全零＋containment 125 站＋FUN_6f479a60 全转录＋IsTowered 栈参去向＋[0x6fbb828c] 八场址＋0x6fbb82bc 读写分类＋初始化 thunk 族")
    L.append("")
    L.append(SUM_D1)
    L.append("")
    L.append(SUM_D2)
    L.append("")
    L.append(SUM_D3)
    L.append("")
    L.append(SUM_D4)
    L.append("")
    L.append(SUM_D5)
    L.append("")
    L.append(SUM_D6)
    L.append("")
    L.append(SUM_D7)
    L.append("")
    L.append(SUM_D8)
    L.append("")
    L.append(SUM_D9)
    L.append("")
    L.append(SUM_XC)
    L.append("")
    L.append(SUM_XH)
    L.append("")
    L.append(SUM_IT)
    L.append("")
    L.append(SUM_S828C)
    L.append("")
    L.append(SUM_S82BC)
    L.append("")
    L.append(SUM_THUNK)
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
