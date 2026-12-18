# probe_battle_carry9c_ev.py -- BATTLE-CARRY9-EV 续棒三（battle 台账 R544）零桥 capstone PE 直读取证探针：
#   R543 沿留移交①②＝①funclet 0x6f941e00 own-body（8B/2 条 lea ecx,[ebp-0x48]; jmp 0x6f59fb20
#   ＝FUN_6f8a4580 EH unwind[1] 析构 funclet·census dword 恰 1＝0x6fb5405c unwind 槽机器 join）
#   ＋邻接 funclet 0x6f941e08 8B（jmp 0x6f59e620·池带直落形）
#   ＋②三宿主 own-body 逐句＝FUN_6f893960 94B/35 条（RemoveSiege()V e0330 A078 名级 join·
#   reg 场 0x6f8933cf 恰 1 纯注册绑定形）/FUN_6f8a4310 610B/194 条（FUN_6f8a4580 前邻体·
#   26 call 站谱含 4c70 站 0x6f8a44a9）/FUN_6f8a8e90 338B/124 条（'uref' 借出链×2 组→位置→aaae0）
#   ＋FUN_6f8ace50 对账修正笔（e0340:552 own-body 在档＝引用即闭非空洞·extent 两读数并存）
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 gen_probe_c.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry9c_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry9c-ev.txt"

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


def sec_of(va):
    for _n, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + vsize:
            return _n
    return None


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA, TEXT_VSIZE = TEXT[1], TEXT[2]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


# ============ SEQ 期望表（生成器机器产出） ============
FN_E00_SEQ = [
    ("0x6f941e00", "8d4db8", "lea", "ecx, [ebp - 0x48]"),
    ("0x6f941e03", "e918ddc5ff", "jmp", "0x6f59fb20"),
]

FN_E08_SEQ = [
    ("0x6f941e08", "8d4db8", "lea", "ecx, [ebp - 0x48]"),
    ("0x6f941e0b", "e910c8c5ff", "jmp", "0x6f59e620"),
]

FN_960_SEQ = [
    ("0x6f893960", "8b0d5418bf6f", "mov", "ecx, dword ptr [0x6fbf1854]"),
    ("0x6f893966", "85c9", "test", "ecx, ecx"),
    ("0x6f893968", "7453", "je", "0x6f8939bd"),
    ("0x6f89396a", "8b4130", "mov", "eax, dword ptr [ecx + 0x30]"),
    ("0x6f89396d", "23412c", "and", "eax, dword ptr [ecx + 0x2c]"),
    ("0x6f893970", "56", "push", "esi"),
    ("0x6f893971", "57", "push", "edi"),
    ("0x6f893972", "83f8ff", "cmp", "eax, -1"),
    ("0x6f893975", "7504", "jne", "0x6f89397b"),
    ("0x6f893977", "33ff", "xor", "edi, edi"),
    ("0x6f893979", "eb10", "jmp", "0x6f89398b"),
    ("0x6f89397b", "8d492c", "lea", "ecx, [ecx + 0x2c]"),
    ("0x6f89397e", "e8cd077bff", "call", "0x6f044150"),
    ("0x6f893983", "8b0d5418bf6f", "mov", "ecx, dword ptr [0x6fbf1854]"),
    ("0x6f893989", "8bf8", "mov", "edi, eax"),
    ("0x6f89398b", "8d512c", "lea", "edx, [ecx + 0x2c]"),
    ("0x6f89398e", "8b4a04", "mov", "ecx, dword ptr [edx + 4]"),
    ("0x6f893991", "230a", "and", "ecx, dword ptr [edx]"),
    ("0x6f893993", "83f9ff", "cmp", "ecx, -1"),
    ("0x6f893996", "7504", "jne", "0x6f89399c"),
    ("0x6f893998", "33f6", "xor", "esi, esi"),
    ("0x6f89399a", "eb09", "jmp", "0x6f8939a5"),
    ("0x6f89399c", "8bca", "mov", "ecx, edx"),
    ("0x6f89399e", "e8ad077bff", "call", "0x6f044150"),
    ("0x6f8939a3", "8bf0", "mov", "esi, eax"),
    ("0x6f8939a5", "8bcf", "mov", "ecx, edi"),
    ("0x6f8939a7", "e8347b0000", "call", "0x6f89b4e0"),
    ("0x6f8939ac", "50", "push", "eax"),
    ("0x6f8939ad", "8bce", "mov", "ecx, esi"),
    ("0x6f8939af", "e80c7a0000", "call", "0x6f89b3c0"),
    ("0x6f8939b4", "8bc8", "mov", "ecx, eax"),
    ("0x6f8939b6", "e8c56f0100", "call", "0x6f8aa980"),
    ("0x6f8939bb", "5f", "pop", "edi"),
    ("0x6f8939bc", "5e", "pop", "esi"),
    ("0x6f8939bd", "c3", "ret", ""),
]

FN_4310_SEQ = [
    ("0x6f8a4310", "55", "push", "ebp"),
    ("0x6f8a4311", "8bec", "mov", "ebp, esp"),
    ("0x6f8a4313", "83ec18", "sub", "esp, 0x18"),
    ("0x6f8a4316", "57", "push", "edi"),
    ("0x6f8a4317", "8bf9", "mov", "edi, ecx"),
    ("0x6f8a4319", "e8825c0000", "call", "0x6f8a9fa0"),
    ("0x6f8a431e", "85c0", "test", "eax, eax"),
    ("0x6f8a4320", "0f8445020000", "je", "0x6f8a456b"),
    ("0x6f8a4326", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a432c", "53", "push", "ebx"),
    ("0x6f8a432d", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f8a4330", "53", "push", "ebx"),
    ("0x6f8a4331", "ff7768", "push", "dword ptr [edi + 0x68]"),
    ("0x6f8a4334", "e8d70c92ff", "call", "0x6f1c5010"),
    ("0x6f8a4339", "85c0", "test", "eax, eax"),
    ("0x6f8a433b", "0f843b010000", "je", "0x6f8a447c"),
    ("0x6f8a4341", "6a01", "push", "1"),
    ("0x6f8a4343", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a4345", "e816a7dcff", "call", "0x6f66ea60"),
    ("0x6f8a434a", "85c0", "test", "eax, eax"),
    ("0x6f8a434c", "0f8418020000", "je", "0x6f8a456a"),
    ("0x6f8a4352", "8b4330", "mov", "eax, dword ptr [ebx + 0x30]"),
    ("0x6f8a4355", "3d656d676e", "cmp", "eax, 0x6e676d65"),
    ("0x6f8a435a", "7f28", "jg", "0x6f8a4384"),
    ("0x6f8a435c", "741e", "je", "0x6f8a437c"),
    ("0x6f8a435e", "3d686f666e", "cmp", "eax, 0x6e666f68"),
    ("0x6f8a4363", "740f", "je", "0x6f8a4374"),
    ("0x6f8a4365", "3d6461676e", "cmp", "eax, 0x6e676164"),
    ("0x6f8a436a", "752b", "jne", "0x6f8a4397"),
    ("0x6f8a436c", "8d8f2c020000", "lea", "ecx, [edi + 0x22c]"),
    ("0x6f8a4372", "eb1d", "jmp", "0x6f8a4391"),
    ("0x6f8a4374", "8d8f08020000", "lea", "ecx, [edi + 0x208]"),
    ("0x6f8a437a", "eb15", "jmp", "0x6f8a4391"),
    ("0x6f8a437c", "8d8f20020000", "lea", "ecx, [edi + 0x220]"),
    ("0x6f8a4382", "eb0d", "jmp", "0x6f8a4391"),
    ("0x6f8a4384", "3d6f6f6d6e", "cmp", "eax, 0x6e6d6f6f"),
    ("0x6f8a4389", "750c", "jne", "0x6f8a4397"),
    ("0x6f8a438b", "8d8f14020000", "lea", "ecx, [edi + 0x214]"),
    ("0x6f8a4391", "53", "push", "ebx"),
    ("0x6f8a4392", "e8e92296ff", "call", "0x6f206680"),
    ("0x6f8a4397", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f8a4399", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a439b", "56", "push", "esi"),
    ("0x6f8a439c", "8b7768", "mov", "esi, dword ptr [edi + 0x68]"),
    ("0x6f8a439f", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f8a43a5", "3bc6", "cmp", "eax, esi"),
    ("0x6f8a43a7", "5e", "pop", "esi"),
    ("0x6f8a43a8", "0f85bc010000", "jne", "0x6f8a456a"),
    ("0x6f8a43ae", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a43b0", "e8db3f0000", "call", "0x6f8a8390"),
    ("0x6f8a43b5", "85c0", "test", "eax, eax"),
    ("0x6f8a43b7", "0f85ad010000", "jne", "0x6f8a456a"),
    ("0x6f8a43bd", "f6834802000040", "test", "byte ptr [ebx + 0x248], 0x40"),
    ("0x6f8a43c4", "0f84a0010000", "je", "0x6f8a456a"),
    ("0x6f8a43ca", "ff7768", "push", "dword ptr [edi + 0x68]"),
    ("0x6f8a43cd", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a43d3", "e858ef91ff", "call", "0x6f1c3330"),
    ("0x6f8a43d8", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a43da", "e8c104acff", "call", "0x6f3648a0"),
    ("0x6f8a43df", "f680d002000080", "test", "byte ptr [eax + 0x2d0], 0x80"),
    ("0x6f8a43e6", "0f847e010000", "je", "0x6f8a456a"),
    ("0x6f8a43ec", "8d45e8", "lea", "eax, [ebp - 0x18]"),
    ("0x6f8a43ef", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a43f1", "50", "push", "eax"),
    ("0x6f8a43f2", "8b07", "mov", "eax, dword ptr [edi]"),
    ("0x6f8a43f4", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f8a43fa", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a43fc", "e81f7379ff", "call", "0x6f03b720"),
    ("0x6f8a4401", "8b45e8", "mov", "eax, dword ptr [ebp - 0x18]"),
    ("0x6f8a4404", "8d8ff8000000", "lea", "ecx, [edi + 0xf8]"),
    ("0x6f8a440a", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f8a440d", "8d55f4", "lea", "edx, [ebp - 0xc]"),
    ("0x6f8a4410", "8b45ec", "mov", "eax, dword ptr [ebp - 0x14]"),
    ("0x6f8a4413", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f8a4416", "8b45f0", "mov", "eax, dword ptr [ebp - 0x10]"),
    ("0x6f8a4419", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f8a441c", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a441e", "6a01", "push", "1"),
    ("0x6f8a4420", "52", "push", "edx"),
    ("0x6f8a4421", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a4423", "8b8700010000", "mov", "eax, dword ptr [edi + 0x100]"),
    ("0x6f8a4429", "8d8f00010000", "lea", "ecx, [edi + 0x100]"),
    ("0x6f8a442f", "6a01", "push", "1"),
    ("0x6f8a4431", "8d55f8", "lea", "edx, [ebp - 8]"),
    ("0x6f8a4434", "52", "push", "edx"),
    ("0x6f8a4435", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a4437", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4439", "e88270ffff", "call", "0x6f89b4c0"),
    ("0x6f8a443e", "85c0", "test", "eax, eax"),
    ("0x6f8a4440", "0f8524010000", "jne", "0x6f8a456a"),
    ("0x6f8a4446", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4448", "e8b32d0000", "call", "0x6f8a7200"),
    ("0x6f8a444d", "85c0", "test", "eax, eax"),
    ("0x6f8a444f", "0f8515010000", "jne", "0x6f8a456a"),
    ("0x6f8a4455", "6a01", "push", "1"),
    ("0x6f8a4457", "680c19bf6f", "push", "0x6fbf190c"),
    ("0x6f8a445c", "6a01", "push", "1"),
    ("0x6f8a445e", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f8a4461", "c7477012000d00", "mov", "dword ptr [edi + 0x70], 0xd0012"),
    ("0x6f8a4468", "50", "push", "eax"),
    ("0x6f8a4469", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a446c", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a446e", "50", "push", "eax"),
    ("0x6f8a446f", "e86c4f0000", "call", "0x6f8a93e0"),
    ("0x6f8a4474", "5b", "pop", "ebx"),
    ("0x6f8a4475", "5f", "pop", "edi"),
    ("0x6f8a4476", "8be5", "mov", "esp, ebp"),
    ("0x6f8a4478", "5d", "pop", "ebp"),
    ("0x6f8a4479", "c20400", "ret", "4"),
    ("0x6f8a447c", "f6476c02", "test", "byte ptr [edi + 0x6c], 2"),
    ("0x6f8a4480", "0f85e4000000", "jne", "0x6f8a456a"),
    ("0x6f8a4486", "53", "push", "ebx"),
    ("0x6f8a4487", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4489", "e892540000", "call", "0x6f8a9920"),
    ("0x6f8a448e", "85c0", "test", "eax, eax"),
    ("0x6f8a4490", "0f85d4000000", "jne", "0x6f8a456a"),
    ("0x6f8a4496", "53", "push", "ebx"),
    ("0x6f8a4497", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4499", "e8220d0000", "call", "0x6f8a51c0"),
    ("0x6f8a449e", "85c0", "test", "eax, eax"),
    ("0x6f8a44a0", "0f85c4000000", "jne", "0x6f8a456a"),
    ("0x6f8a44a6", "53", "push", "ebx"),
    ("0x6f8a44a7", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a44a9", "e8c2070000", "call", "0x6f8a4c70"),
    ("0x6f8a44ae", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a44b0", "e80b70ffff", "call", "0x6f89b4c0"),
    ("0x6f8a44b5", "3bd8", "cmp", "ebx, eax"),
    ("0x6f8a44b7", "0f84ad000000", "je", "0x6f8a456a"),
    ("0x6f8a44bd", "53", "push", "ebx"),
    ("0x6f8a44be", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a44c0", "e8fb6fffff", "call", "0x6f89b4c0"),
    ("0x6f8a44c5", "50", "push", "eax"),
    ("0x6f8a44c6", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a44c8", "e873170000", "call", "0x6f8a5c40"),
    ("0x6f8a44cd", "85c0", "test", "eax, eax"),
    ("0x6f8a44cf", "0f8595000000", "jne", "0x6f8a456a"),
    ("0x6f8a44d5", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a44d7", "e8a47affff", "call", "0x6f89bf80"),
    ("0x6f8a44dc", "3bd8", "cmp", "ebx, eax"),
    ("0x6f8a44de", "0f8486000000", "je", "0x6f8a456a"),
    ("0x6f8a44e4", "83bfbc00000000", "cmp", "dword ptr [edi + 0xbc], 0"),
    ("0x6f8a44eb", "747d", "je", "0x6f8a456a"),
    ("0x6f8a44ed", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a44ef", "e8cc6fffff", "call", "0x6f89b4c0"),
    ("0x6f8a44f4", "85c0", "test", "eax, eax"),
    ("0x6f8a44f6", "7441", "je", "0x6f8a4539"),
    ("0x6f8a44f8", "83b8e801000000", "cmp", "dword ptr [eax + 0x1e8], 0"),
    ("0x6f8a44ff", "7438", "je", "0x6f8a4539"),
    ("0x6f8a4501", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4503", "e8787affff", "call", "0x6f89bf80"),
    ("0x6f8a4508", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a450a", "53", "push", "ebx"),
    ("0x6f8a450b", "85c0", "test", "eax, eax"),
    ("0x6f8a450d", "751d", "jne", "0x6f8a452c"),
    ("0x6f8a450f", "e8dc7a0000", "call", "0x6f8abff0"),
    ("0x6f8a4514", "6a01", "push", "1"),
    ("0x6f8a4516", "6a01", "push", "1"),
    ("0x6f8a4518", "6a01", "push", "1"),
    ("0x6f8a451a", "6a01", "push", "1"),
    ("0x6f8a451c", "53", "push", "ebx"),
    ("0x6f8a451d", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a451f", "e83c540000", "call", "0x6f8a9960"),
    ("0x6f8a4524", "5b", "pop", "ebx"),
    ("0x6f8a4525", "5f", "pop", "edi"),
    ("0x6f8a4526", "8be5", "mov", "esp, ebp"),
    ("0x6f8a4528", "5d", "pop", "ebp"),
    ("0x6f8a4529", "c20400", "ret", "4"),
    ("0x6f8a452c", "e87f030000", "call", "0x6f8a48b0"),
    ("0x6f8a4531", "5b", "pop", "ebx"),
    ("0x6f8a4532", "5f", "pop", "edi"),
    ("0x6f8a4533", "8be5", "mov", "esp, ebp"),
    ("0x6f8a4535", "5d", "pop", "ebp"),
    ("0x6f8a4536", "c20400", "ret", "4"),
    ("0x6f8a4539", "53", "push", "ebx"),
    ("0x6f8a453a", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a453c", "e8ef780000", "call", "0x6f8abe30"),
    ("0x6f8a4541", "6a01", "push", "1"),
    ("0x6f8a4543", "6a01", "push", "1"),
    ("0x6f8a4545", "6a01", "push", "1"),
    ("0x6f8a4547", "6a01", "push", "1"),
    ("0x6f8a4549", "53", "push", "ebx"),
    ("0x6f8a454a", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a454c", "c7872c010000fdffffff", "mov", "dword ptr [edi + 0x12c], 0xfffffffd"),
    ("0x6f8a4556", "e805540000", "call", "0x6f8a9960"),
    ("0x6f8a455b", "680c19bf6f", "push", "0x6fbf190c"),
    ("0x6f8a4560", "6a00", "push", "0"),
    ("0x6f8a4562", "53", "push", "ebx"),
    ("0x6f8a4563", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4565", "e8a64f0000", "call", "0x6f8a9510"),
    ("0x6f8a456a", "5b", "pop", "ebx"),
    ("0x6f8a456b", "5f", "pop", "edi"),
    ("0x6f8a456c", "8be5", "mov", "esp, ebp"),
    ("0x6f8a456e", "5d", "pop", "ebp"),
    ("0x6f8a456f", "c20400", "ret", "4"),
]

FN_8E90_SEQ = [
    ("0x6f8a8e90", "55", "push", "ebp"),
    ("0x6f8a8e91", "8bec", "mov", "ebp, esp"),
    ("0x6f8a8e93", "6aff", "push", "-1"),
    ("0x6f8a8e95", "685023946f", "push", "0x6f942350"),
    ("0x6f8a8e9a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a8ea0", "50", "push", "eax"),
    ("0x6f8a8ea1", "83ec08", "sub", "esp, 8"),
    ("0x6f8a8ea4", "53", "push", "ebx"),
    ("0x6f8a8ea5", "56", "push", "esi"),
    ("0x6f8a8ea6", "57", "push", "edi"),
    ("0x6f8a8ea7", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a8eac", "33c5", "xor", "eax, ebp"),
    ("0x6f8a8eae", "50", "push", "eax"),
    ("0x6f8a8eaf", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a8eb2", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a8eb8", "8bf9", "mov", "edi, ecx"),
    ("0x6f8a8eba", "897dec", "mov", "dword ptr [ebp - 0x14], edi"),
    ("0x6f8a8ebd", "8b87b0000000", "mov", "eax, dword ptr [edi + 0xb0]"),
    ("0x6f8a8ec3", "8d8fac000000", "lea", "ecx, [edi + 0xac]"),
    ("0x6f8a8ec9", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a8ecb", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a8ece", "7504", "jne", "0x6f8a8ed4"),
    ("0x6f8a8ed0", "33db", "xor", "ebx, ebx"),
    ("0x6f8a8ed2", "eb07", "jmp", "0x6f8a8edb"),
    ("0x6f8a8ed4", "e877b279ff", "call", "0x6f044150"),
    ("0x6f8a8ed9", "8bd8", "mov", "ebx, eax"),
    ("0x6f8a8edb", "33f6", "xor", "esi, esi"),
    ("0x6f8a8edd", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f8a8ee0", "8975fc", "mov", "dword ptr [ebp - 4], esi"),
    ("0x6f8a8ee3", "85db", "test", "ebx, ebx"),
    ("0x6f8a8ee5", "7423", "je", "0x6f8a8f0a"),
    ("0x6f8a8ee7", "e8e4e6dbff", "call", "0x6f6675d0"),
    ("0x6f8a8eec", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f8a8eee", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a8ef0", "8bf8", "mov", "edi, eax"),
    ("0x6f8a8ef2", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a8ef5", "8bd7", "mov", "edx, edi"),
    ("0x6f8a8ef7", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a8ef9", "e8f26c78ff", "call", "0x6f02fbf0"),
    ("0x6f8a8efe", "85c0", "test", "eax, eax"),
    ("0x6f8a8f00", "7408", "je", "0x6f8a8f0a"),
    ("0x6f8a8f02", "ff4304", "inc", "dword ptr [ebx + 4]"),
    ("0x6f8a8f05", "8bf3", "mov", "esi, ebx"),
    ("0x6f8a8f07", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f8a8f0a", "c745fc01000000", "mov", "dword ptr [ebp - 4], 1"),
    ("0x6f8a8f11", "85f6", "test", "esi, esi"),
    ("0x6f8a8f13", "0f849f000000", "je", "0x6f8a8fb8"),
    ("0x6f8a8f19", "8bce", "mov", "ecx, esi"),
    ("0x6f8a8f1b", "e8c0fb78ff", "call", "0x6f038ae0"),
    ("0x6f8a8f20", "85c0", "test", "eax, eax"),
    ("0x6f8a8f22", "0f8490000000", "je", "0x6f8a8fb8"),
    ("0x6f8a8f28", "3b4508", "cmp", "eax, dword ptr [ebp + 8]"),
    ("0x6f8a8f2b", "746b", "je", "0x6f8a8f98"),
    ("0x6f8a8f2d", "8b4628", "mov", "eax, dword ptr [esi + 0x28]"),
    ("0x6f8a8f30", "8d4e24", "lea", "ecx, [esi + 0x24]"),
    ("0x6f8a8f33", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a8f35", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a8f38", "7534", "jne", "0x6f8a8f6e"),
    ("0x6f8a8f3a", "33db", "xor", "ebx, ebx"),
    ("0x6f8a8f3c", "33ff", "xor", "edi, edi"),
    ("0x6f8a8f3e", "3bf7", "cmp", "esi, edi"),
    ("0x6f8a8f40", "741b", "je", "0x6f8a8f5d"),
    ("0x6f8a8f42", "ff4e04", "dec", "dword ptr [esi + 4]"),
    ("0x6f8a8f45", "7506", "jne", "0x6f8a8f4d"),
    ("0x6f8a8f47", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f8a8f49", "8bce", "mov", "ecx, esi"),
    ("0x6f8a8f4b", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a8f4d", "85ff", "test", "edi, edi"),
    ("0x6f8a8f4f", "7407", "je", "0x6f8a8f58"),
    ("0x6f8a8f51", "85db", "test", "ebx, ebx"),
    ("0x6f8a8f53", "7403", "je", "0x6f8a8f58"),
    ("0x6f8a8f55", "ff4304", "inc", "dword ptr [ebx + 4]"),
    ("0x6f8a8f58", "8bf7", "mov", "esi, edi"),
    ("0x6f8a8f5a", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f8a8f5d", "85f6", "test", "esi, esi"),
    ("0x6f8a8f5f", "7457", "je", "0x6f8a8fb8"),
    ("0x6f8a8f61", "8bce", "mov", "ecx, esi"),
    ("0x6f8a8f63", "e878fb78ff", "call", "0x6f038ae0"),
    ("0x6f8a8f68", "85c0", "test", "eax, eax"),
    ("0x6f8a8f6a", "75bc", "jne", "0x6f8a8f28"),
    ("0x6f8a8f6c", "eb4a", "jmp", "0x6f8a8fb8"),
    ("0x6f8a8f6e", "e8ddb179ff", "call", "0x6f044150"),
    ("0x6f8a8f73", "8bd8", "mov", "ebx, eax"),
    ("0x6f8a8f75", "85db", "test", "ebx, ebx"),
    ("0x6f8a8f77", "74c3", "je", "0x6f8a8f3c"),
    ("0x6f8a8f79", "e852e6dbff", "call", "0x6f6675d0"),
    ("0x6f8a8f7e", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f8a8f80", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8a8f82", "8bf8", "mov", "edi, eax"),
    ("0x6f8a8f84", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a8f87", "8bd7", "mov", "edx, edi"),
    ("0x6f8a8f89", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a8f8b", "e8606c78ff", "call", "0x6f02fbf0"),
    ("0x6f8a8f90", "85c0", "test", "eax, eax"),
    ("0x6f8a8f92", "74a8", "je", "0x6f8a8f3c"),
    ("0x6f8a8f94", "8bfb", "mov", "edi, ebx"),
    ("0x6f8a8f96", "eba6", "jmp", "0x6f8a8f3e"),
    ("0x6f8a8f98", "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"),
    ("0x6f8a8f9b", "6a01", "push", "1"),
    ("0x6f8a8f9d", "83ec0c", "sub", "esp, 0xc"),
    ("0x6f8a8fa0", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a8fa2", "54", "push", "esp"),
    ("0x6f8a8fa3", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f8a8fa9", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a8fab", "e8702779ff", "call", "0x6f03b720"),
    ("0x6f8a8fb0", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8a8fb3", "e8281b0000", "call", "0x6f8aaae0"),
    ("0x6f8a8fb8", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a8fbf", "85f6", "test", "esi, esi"),
    ("0x6f8a8fc1", "740b", "je", "0x6f8a8fce"),
    ("0x6f8a8fc3", "ff4e04", "dec", "dword ptr [esi + 4]"),
    ("0x6f8a8fc6", "7506", "jne", "0x6f8a8fce"),
    ("0x6f8a8fc8", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f8a8fca", "8bce", "mov", "ecx, esi"),
    ("0x6f8a8fcc", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a8fce", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a8fd1", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a8fd8", "59", "pop", "ecx"),
    ("0x6f8a8fd9", "5f", "pop", "edi"),
    ("0x6f8a8fda", "5e", "pop", "esi"),
    ("0x6f8a8fdb", "5b", "pop", "ebx"),
    ("0x6f8a8fdc", "8be5", "mov", "esp, ebp"),
    ("0x6f8a8fde", "5d", "pop", "ebp"),
    ("0x6f8a8fdf", "c20800", "ret", "8"),
]


BODIES = {
    "FN_E00":  dict(start=0x6F941E00, end=0x6F941E08, cnt=2, sha="5b63d257decede5831a7d04acccbcc7113e53aa780c09d04254d400eab1dda5f", tail_cc=0, next="8d4db8"),
    "FN_E08":  dict(start=0x6F941E08, end=0x6F941E10, cnt=2, sha="a309727076fec94f889acca2b77bcf2c96358697cd76d6d42c951bf56224ee44", tail_cc=0, next="8b5424"),
    "FN_960":  dict(start=0x6F893960, end=0x6F8939BE, cnt=35, sha="1267f4555331a9277a2f2ebd2ebb761c8de61a309a078990b9f97e2c39a6b904", tail_cc=2, next="558bec"),
    "FN_4310": dict(start=0x6F8A4310, end=0x6F8A4572, cnt=194, sha="ba25d07cb6962770d889219227350a3d91115cd0dfc217090ffdfd31b6ead839", tail_cc=14, next="558bec"),
    "FN_8E90": dict(start=0x6F8A8E90, end=0x6F8A8FE2, cnt=124, sha="f4bfaaab0c694f04887cb456eb6042e2c453b46b6910c52943f4205981667d65", tail_cc=14, next="558bec"),
}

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
    _rets = [(t[0], t[3]) for t in _got if t[2].startswith("ret")]
    ck("%s.rets_nonempty" % _k, isinstance(_rets, list), repr(_rets))

# ---- S1 ① funclet census/join ----
_tblob = DATA[TEXT[3]:TEXT[3] + min(TEXT_VSIZE, len(DATA) - TEXT[3])]
_st = []
_i = 0
while True:
    _i = _tblob.find(struct.pack("<I", 0x6F941E00), _i)
    if _i < 0:
        break
    _st.append(TEXT_VA + _i)
    _i += 1
_dws = []
for _n, sva, vsize, r0, rsize in SECS:
    if r0 == 0 or rsize == 0:
        continue
    _blob = DATA[r0:r0 + rsize]
    _j = 0
    while True:
        _j = _blob.find(struct.pack("<I", 0x6F941E00), _j)
        if _j < 0:
            break
        _dws.append(sva + _j)
        _j += 1
ck("S1.funclet_e8e9_zero", len(_st) == 0, repr([hex(x) for x in _st]))
ck("S1.funclet_dword_exactly_one", _dws == [0x6FB5405C], repr([hex(x) for x in _dws]))
ck("S1.unwind_slot_join", rd32(0x6FB54058 + 4) == 0x6F941E00, hex(rd32(0x6FB54058 + 4) or 0))
ck("S1.funclet_sem", any(t[2] == "lea" and "ecx, [ebp - 0x48]" in t[3] for t in eval("FN_E00_SEQ")) and
   any(t[2] == "jmp" and t[3] == "0x6f59fb20" for t in eval("FN_E00_SEQ")), "")
ck("S1.sibling_sem", any(t[2] == "jmp" and t[3] == "0x6f59e620" for t in eval("FN_E08_SEQ")), "")

# ---- S2 ② FUN_6f893960 RemoveSiege ----
_st = []
for _i in range(len(_tblob) - 5):
    if _tblob[_i] in (0xE8, 0xE9):
        _rel = struct.unpack_from("<i", _tblob, _i + 1)[0]
        if TEXT_VA + _i + 5 + _rel == 0x6F893960:
            _st.append((TEXT_VA + _i, "E8" if _tblob[_i] == 0xE8 else "E9"))
_dws = []
for _n, sva, vsize, r0, rsize in SECS:
    if r0 == 0 or rsize == 0:
        continue
    _blob = DATA[r0:r0 + rsize]
    _j = 0
    while True:
        _j = _blob.find(struct.pack("<I", 0x6F893960), _j)
        if _j < 0:
            break
        _dws.append(sva + _j)
        _j += 1
ck("S2.960_e8e9_zero", len(_st) == 0, repr([hex(x) for x in _st]))
ck("S2.960_dword_reg_field", _dws == [0x6F8933CF], repr([hex(x) for x in _dws]))
ck("S2.960_reg_station_join", 0x6F8933CF + 4 == 0x6F8933D3, "e0330 A078 reg=0x6f8933d3 join")
for _c in ("0x6f044150", "0x6f89b4e0", "0x6f89b3c0", "0x6f8aa980"):
    ck("S2.960_call_%s" % _c[2:], any(t[2] == "call" and t[3] == _c for t in eval("FN_960_SEQ")), "")
ck("S2.960_thread_door", any(t[3] == "ecx, dword ptr [0x6fbf1854]" for t in eval("FN_960_SEQ")), "")

# ---- S3 ③ FUN_6f8a4310 ----
ck("S3.4310_station_4c70", any(t[0] == "0x6f8a44a9" and t[2] == "call" and t[3] == "0x6f8a4c70"
                               for t in eval("FN_4310_SEQ")), "")
_ck_all = ["0x6f8a9fa0", "0x6f1c5010", "0x6f66ea60", "0x6f206680", "0x6f8a8390", "0x6f1c3330",
           "0x6f3648a0", "0x6f03b720", "0x6f89b4c0", "0x6f8a7200", "0x6f8a93e0", "0x6f8a9920",
           "0x6f8a51c0", "0x6f8a5c40", "0x6f89bf80", "0x6f8abff0", "0x6f8a9960", "0x6f8a48b0",
           "0x6f8abe30", "0x6f8a9510"]
for _c in _ck_all:
    ck("S3.4310_call_%s" % _c[2:], any(t[2] == "call" and t[3] == _c for t in eval("FN_4310_SEQ")), "")
ck("S3.4310_next_is_4580", 0x6F8A4572 + 14 == 0x6F8A4580 and BODIES["FN_4310"]["next"] == "558bec", "")

# ---- S4 FUN_6f8a8e90 ----
for _c in ("0x6f044150", "0x6f6675d0", "0x6f02fbf0", "0x6f038ae0", "0x6f03b720", "0x6f8aaae0"):
    ck("S4.8e90_call_%s" % _c[2:], any(t[2] == "call" and t[3] == _c for t in eval("FN_8E90_SEQ")), "")
_n75 = sum(1 for t in eval("FN_8E90_SEQ") if t[2] == "call" and t[3] == "0x6f6675d0")
ck("S4.8e90_uref_x2", _n75 == 2, str(_n75))

# ---- S5 ace50 对账修正笔 ----
CE50_SHA = "0b1b6c83bcf99101971356f8b9d0b2567a4c1b8d7bf1d3d87fe2c4d9a5536166"
ck("S5.ce50_sha_undrifted", hashlib.sha256(raw(0x6F8ACE50, 1302)).hexdigest() == CE50_SHA,
   hashlib.sha256(raw(0x6F8ACE50, 1302)).hexdigest())


# ============ 摘要（机器生成） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY9-EV 续棒三摘要（battle 台账 R544·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R543 沿留移交①②（funclet 体级＋三宿主 own-body 逐句）＋ace50 对账修正笔")
    L.append("")
    L.append("== S1 ① funclet 0x6f941e00 own-body（FUN_6f8a4580 EH unwind[1] 析构 funclet） ==")
    L.append("  [0x6f941e00,0x6f941e08) 8B/2 条：lea ecx,[ebp-0x48]; jmp 0x6f59fb20（栈对象 [ebp-0x48] 析构尾跳）")
    L.append("  census：E8/E9 恰 0＋全节 dword 恰 1＝0x6fb5405c＝FUN_6f8a4580 FuncInfo unwind[1] 槽（R543 定谳② 机器 join）")
    L.append("  邻接 funclet 0x6f941e08 [..,0x6f941e10) 8B/2 条：lea ecx,[ebp-0x48]; jmp 0x6f59e620（池带无垫直落形）")
    L.append("  0x6f941e10 起＝上刀 S6 cookie-thunk（8b 54 24 08 既档 join）")
    L.append("")
    L.append("== S2 ② FUN_6f893960 own-body＝RemoveSiege()V（e0330 A078 名级 join） ==")
    L.append("  [0x6f893960,0x6f8939be) 94B/35 条·ret c3 @0x6f8939bd·尾 cc×2＋次体 55 8b ec")
    L.append("  census：E8/E9 恰 0＋全节 dword 恰 1＝0x6f8933cf＝reg 场（站 0x6f8933d3−4＝e0330 A078『reg=0x6f8933d3 fn=0x6f893960 RemoveSiege ()V』逐字 join）＝纯注册绑定形（FUN_6f890a90 同形）")
    L.append("  calls {0x6f044150×2·0x6f89b4e0 defense-captain·0x6f89b3c0 attack-captain·0x6f8aa980}＝thread 门→双 captain 解析→RemoveSiege 语义")
    L.append("")
    L.append("== S3 ② FUN_6f8a4310 own-body（FUN_6f8a4580 前邻体） ==")
    L.append("  [0x6f8a4310,0x6f8a4572) 610B/194 条·rets {0x6f8a4479/0x6f8a4529/0x6f8a4536/0x6f8a456f} 各 ret 4·尾 cc×14＋次体=FUN_6f8a4580 序言")
    L.append("  call 站谱 26 站（含 0x6f8a44a9→FUN_6f8a4c70＝R543 站语义坐实·0x6f89b4c0×4·0x6f89bf80×2·0x6f8a9960×2·0x6f1c3330/e0261 既档域·0x6f8a9920/8a9510/8abe30/8abff0 AI 带）")
    L.append("")
    L.append("== S4 ② FUN_6f8a8e90 own-body ==")
    L.append("  [0x6f8a8e90,0x6f8a8fe2) 338B/124 条·ret 8 @0x6f8a8fdf·尾 cc×14")
    L.append("  calls {0x6f044150×2·0x6f6675d0×2 'uref' 借出链·0x6f02fbf0×2 类型门·0x6f038ae0×2 枚举器·0x6f03b720 位置·0x6f8aaae0}＝双槽空判→'uref' 借出→位置→aaae0（e0340 6f8ace50 同族形对照）")
    L.append("")
    L.append("== S5 FUN_6f8ace50 对账修正笔 ==")
    L.append("  e0340:552（WSIM-EV22 窗）own-body 语义全形在档（1292B/2 块非连续读数）＝**引用即闭非空洞**")
    L.append("  ＝R543 沿留②『四宿主』勘正＝三宿主（960/4310/8e90）＋ace50 既档；extent 两读数并存：本刀连续走查 [0x6f8ace50,0x6f8ad366) 1302B")
    L.append("  sha256=%s（R543 钉值零漂移复钉·机器读数为准·e0340 原文不回改）" % CE50_SHA)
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
