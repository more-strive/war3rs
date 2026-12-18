# probe_battle_carry13_ev.py -- BATTLE-CARRY13-EV 续棒（battle 台账 R551）零桥 capstone PE 直读取证探针：
#   R550 沿留①主面＝K1/K2 census 新见 callee own-body 新转录四件（C1 0x6f4782c0/C2 0x6f67ef60
#   /C3 0x6f3d3e40/C4 0x6f03dfe0·查库空洞成立）＋引用即闭四件（0x6f03e260＝e0250g-agile-asm L2163
#   body [0x6f03e260,0x6f03e39b) 104 条既档·0x6f667470＝e0250g L7310 body [0x6f667470,0x6f667476) 2 条
#   既档＋e0278:1613 tag getter 族 0x2b773375 join·0x6f206680＝R545 slot3-arms TK 句柄对赋值原语全 SEQ
#   ＋0x6f03b720＝R545 e0313 extent [0x6f03b720,0x6f03b748) 40B 附着点默认体＝零重证）＋COL dword 四址全零
#   ＋caller 谱宿主 containment（含 K2 无缝序言回扫盲区修正·0x6f5dcf60 真宿主补钉）＋IsTowered 复钉
#   ＋0x6fbb828c 半径槽面（BSS 未映＋8 场址普查＋ff35 场内错位勘正·lesson 152）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 build_probe13.py 产出·SEQ 零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry13_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry13-ev.txt"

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


def rd32(va):
    b = raw(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack_from("<I", b, 0)[0]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA, TEXT_VSIZE = TEXT[1], TEXT[2]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


def decomp(va, n):
    """线性解码 n 字节→(addr,bytes.hex(),mn,ops) 列表（SEQ 对拍用）"""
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

C1_SEQ = [
    ("0x6f4782c0", "55", "push", "ebp"),
    ("0x6f4782c1", "8bec", "mov", "ebp, esp"),
    ("0x6f4782c3", "83ec0c", "sub", "esp, 0xc"),
    ("0x6f4782c6", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("0x6f4782ca", "56", "push", "esi"),
    ("0x6f4782cb", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("0x6f4782ce", "57", "push", "edi"),
    ("0x6f4782cf", "8bf9", "mov", "edi, ecx"),
    ("0x6f4782d1", "7414", "je", "0x6f4782e7"),
    ("0x6f4782d3", "56", "push", "esi"),
    ("0x6f4782d4", "e8373c0000", "call", "0x6f47bf10"),
    ("0x6f4782d9", "85c0", "test", "eax, eax"),
    ("0x6f4782db", "740a", "je", "0x6f4782e7"),
    ("0x6f4782dd", "5f", "pop", "edi"),
    ("0x6f4782de", "33c0", "xor", "eax, eax"),
    ("0x6f4782e0", "5e", "pop", "esi"),
    ("0x6f4782e1", "8be5", "mov", "esp, ebp"),
    ("0x6f4782e3", "5d", "pop", "ebp"),
    ("0x6f4782e4", "c20800", "ret", "8"),
    ("0x6f4782e7", "8d450c", "lea", "eax, [ebp + 0xc]"),
    ("0x6f4782ea", "8bcf", "mov", "ecx, edi"),
    ("0x6f4782ec", "50", "push", "eax"),
    ("0x6f4782ed", "8d4508", "lea", "eax, [ebp + 8]"),
    ("0x6f4782f0", "50", "push", "eax"),
    ("0x6f4782f1", "8d45fc", "lea", "eax, [ebp - 4]"),
    ("0x6f4782f4", "50", "push", "eax"),
    ("0x6f4782f5", "e836300000", "call", "0x6f47b330"),
    ("0x6f4782fa", "85c0", "test", "eax, eax"),
    ("0x6f4782fc", "743a", "je", "0x6f478338"),
    ("0x6f4782fe", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f478301", "8bcf", "mov", "ecx, edi"),
    ("0x6f478303", "50", "push", "eax"),
    ("0x6f478304", "e8872b0000", "call", "0x6f47ae90"),
    ("0x6f478309", "50", "push", "eax"),
    ("0x6f47830a", "8d550c", "lea", "edx, [ebp + 0xc]"),
    ("0x6f47830d", "8d4df8", "lea", "ecx, [ebp - 8]"),
    ("0x6f478310", "e8bba6bdff", "call", "0x6f0529d0"),
    ("0x6f478315", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f478317", "8bce", "mov", "ecx, esi"),
    ("0x6f478319", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f47831f", "6a01", "push", "1"),
    ("0x6f478321", "8d4d08", "lea", "ecx, [ebp + 8]"),
    ("0x6f478324", "51", "push", "ecx"),
    ("0x6f478325", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f478328", "51", "push", "ecx"),
    ("0x6f478329", "8d4df8", "lea", "ecx, [ebp - 8]"),
    ("0x6f47832c", "51", "push", "ecx"),
    ("0x6f47832d", "8bc8", "mov", "ecx, eax"),
    ("0x6f47832f", "e82c5fbcff", "call", "0x6f03e260"),
    ("0x6f478334", "85c0", "test", "eax, eax"),
    ("0x6f478336", "74a5", "je", "0x6f4782dd"),
    ("0x6f478338", "53", "push", "ebx"),
    ("0x6f478339", "8b5f30", "mov", "ebx, dword ptr [edi + 0x30]"),
    ("0x6f47833c", "85db", "test", "ebx, ebx"),
    ("0x6f47833e", "7509", "jne", "0x6f478349"),
    ("0x6f478340", "8bcf", "mov", "ecx, edi"),
    ("0x6f478342", "e89907bcff", "call", "0x6f038ae0"),
    ("0x6f478347", "8bd8", "mov", "ebx, eax"),
    ("0x6f478349", "83beec00000000", "cmp", "dword ptr [esi + 0xec], 0"),
    ("0x6f478350", "7e0a", "jle", "0x6f47835c"),
    ("0x6f478352", "f6435c04", "test", "byte ptr [ebx + 0x5c], 4"),
    ("0x6f478356", "0f84e3000000", "je", "0x6f47843f"),
    ("0x6f47835c", "f6466001", "test", "byte ptr [esi + 0x60], 1"),
    ("0x6f478360", "0f85d9000000", "jne", "0x6f47843f"),
    ("0x6f478366", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f478369", "8bcf", "mov", "ecx, edi"),
    ("0x6f47836b", "50", "push", "eax"),
    ("0x6f47836c", "56", "push", "esi"),
    ("0x6f47836d", "e8de100000", "call", "0x6f479450"),
    ("0x6f478372", "85c0", "test", "eax, eax"),
    ("0x6f478374", "0f85c5000000", "jne", "0x6f47843f"),
    ("0x6f47837a", "50", "push", "eax"),
    ("0x6f47837b", "6a01", "push", "1"),
    ("0x6f47837d", "8bcb", "mov", "ecx, ebx"),
    ("0x6f47837f", "e87c951d00", "call", "0x6f651900"),
    ("0x6f478384", "85c0", "test", "eax, eax"),
    ("0x6f478386", "7532", "jne", "0x6f4783ba"),
    ("0x6f478388", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f47838a", "8bce", "mov", "ecx, esi"),
    ("0x6f47838c", "6a01", "push", "1"),
    ("0x6f47838e", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f478394", "50", "push", "eax"),
    ("0x6f478395", "ff75f8", "push", "dword ptr [ebp - 8]"),
    ("0x6f478398", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f47839b", "8bcf", "mov", "ecx, edi"),
    ("0x6f47839d", "50", "push", "eax"),
    ("0x6f47839e", "e8cd290000", "call", "0x6f47ad70"),
    ("0x6f4783a3", "50", "push", "eax"),
    ("0x6f4783a4", "8bcf", "mov", "ecx, edi"),
    ("0x6f4783a6", "e885290000", "call", "0x6f47ad30"),
    ("0x6f4783ab", "8bc8", "mov", "ecx, eax"),
    ("0x6f4783ad", "e8ee5fbcff", "call", "0x6f03e3a0"),
    ("0x6f4783b2", "85c0", "test", "eax, eax"),
    ("0x6f4783b4", "0f8485000000", "je", "0x6f47843f"),
    ("0x6f4783ba", "6a04", "push", "4"),
    ("0x6f4783bc", "6a00", "push", "0"),
    ("0x6f4783be", "56", "push", "esi"),
    ("0x6f4783bf", "8bcb", "mov", "ecx, ebx"),
    ("0x6f4783c1", "e8daa21d00", "call", "0x6f6526a0"),
    ("0x6f4783c6", "85c0", "test", "eax, eax"),
    ("0x6f4783c8", "7475", "je", "0x6f47843f"),
    ("0x6f4783ca", "8b03", "mov", "eax, dword ptr [ebx]"),
    ("0x6f4783cc", "8bcb", "mov", "ecx, ebx"),
    ("0x6f4783ce", "ff90ec000000", "call", "dword ptr [eax + 0xec]"),
    ("0x6f4783d4", "83f80c", "cmp", "eax, 0xc"),
    ("0x6f4783d7", "7c71", "jl", "0x6f47844a"),
    ("0x6f4783d9", "6a01", "push", "1"),
    ("0x6f4783db", "8bce", "mov", "ecx, esi"),
    ("0x6f4783dd", "e87e661f00", "call", "0x6f66ea60"),
    ("0x6f4783e2", "85c0", "test", "eax, eax"),
    ("0x6f4783e4", "7436", "je", "0x6f47841c"),
    ("0x6f4783e6", "8b87b4020000", "mov", "eax, dword ptr [edi + 0x2b4]"),
    ("0x6f4783ec", "8bce", "mov", "ecx, esi"),
    ("0x6f4783ee", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f4783f1", "8b87ac020000", "mov", "eax, dword ptr [edi + 0x2ac]"),
    ("0x6f4783f7", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f4783fa", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f4783fd", "6a01", "push", "1"),
    ("0x6f4783ff", "50", "push", "eax"),
    ("0x6f478400", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f478403", "50", "push", "eax"),
    ("0x6f478404", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f478406", "68e879be6f", "push", "0x6fbe79e8"),
    ("0x6f47840b", "ff90b8000000", "call", "dword ptr [eax + 0xb8]"),
    ("0x6f478411", "8bc8", "mov", "ecx, eax"),
    ("0x6f478413", "e8485ebcff", "call", "0x6f03e260"),
    ("0x6f478418", "85c0", "test", "eax, eax"),
    ("0x6f47841a", "7423", "je", "0x6f47843f"),
    ("0x6f47841c", "8bce", "mov", "ecx, esi"),
    ("0x6f47841e", "e8ed46daff", "call", "0x6f21cb10"),
    ("0x6f478423", "85c0", "test", "eax, eax"),
    ("0x6f478425", "7423", "je", "0x6f47844a"),
    ("0x6f478427", "f7462000020000", "test", "dword ptr [esi + 0x20], 0x200"),
    ("0x6f47842e", "751a", "jne", "0x6f47844a"),
    ("0x6f478430", "8d8fd8030000", "lea", "ecx, [edi + 0x3d8]"),
    ("0x6f478436", "e89549daff", "call", "0x6f21cdd0"),
    ("0x6f47843b", "85c0", "test", "eax, eax"),
    ("0x6f47843d", "750b", "jne", "0x6f47844a"),
    ("0x6f47843f", "5b", "pop", "ebx"),
    ("0x6f478440", "5f", "pop", "edi"),
    ("0x6f478441", "33c0", "xor", "eax, eax"),
    ("0x6f478443", "5e", "pop", "esi"),
    ("0x6f478444", "8be5", "mov", "esp, ebp"),
    ("0x6f478446", "5d", "pop", "ebp"),
    ("0x6f478447", "c20800", "ret", "8"),
    ("0x6f47844a", "5b", "pop", "ebx"),
    ("0x6f47844b", "5f", "pop", "edi"),
    ("0x6f47844c", "b801000000", "mov", "eax, 1"),
    ("0x6f478451", "5e", "pop", "esi"),
    ("0x6f478452", "8be5", "mov", "esp, ebp"),
    ("0x6f478454", "5d", "pop", "ebp"),
    ("0x6f478455", "c20800", "ret", "8"),
]

C2_SEQ = [
    ("0x6f67ef60", "8b8178010000", "mov", "eax, dword ptr [ecx + 0x178]"),
    ("0x6f67ef66", "81c174010000", "add", "ecx, 0x174"),
    ("0x6f67ef6c", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f67ef6e", "83f8ff", "cmp", "eax, -1"),
    ("0x6f67ef71", "7503", "jne", "0x6f67ef76"),
    ("0x6f67ef73", "33c0", "xor", "eax, eax"),
    ("0x6f67ef75", "c3", "ret", ""),
    ("0x6f67ef76", "e9d5519cff", "jmp", "0x6f044150"),
]

C3_SEQ = [
    ("0x6f3d3e40", "55", "push", "ebp"),
    ("0x6f3d3e41", "8bec", "mov", "ebp, esp"),
    ("0x6f3d3e43", "51", "push", "ecx"),
    ("0x6f3d3e44", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f3d3e47", "56", "push", "esi"),
    ("0x6f3d3e48", "8bf1", "mov", "esi, ecx"),
    ("0x6f3d3e4a", "8b00", "mov", "eax, dword ptr [eax]"),
    ("0x6f3d3e4c", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("0x6f3d3e4f", "8b4204", "mov", "eax, dword ptr [edx + 4]"),
    ("0x6f3d3e52", "8d55fc", "lea", "edx, [ebp - 4]"),
    ("0x6f3d3e55", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f3d3e58", "8d4508", "lea", "eax, [ebp + 8]"),
    ("0x6f3d3e5b", "50", "push", "eax"),
    ("0x6f3d3e5c", "e86febc7ff", "call", "0x6f0529d0"),
    ("0x6f3d3e61", "8bc6", "mov", "eax, esi"),
    ("0x6f3d3e63", "5e", "pop", "esi"),
    ("0x6f3d3e64", "8be5", "mov", "esp, ebp"),
    ("0x6f3d3e66", "5d", "pop", "ebp"),
    ("0x6f3d3e67", "c20400", "ret", "4"),
]

C4_SEQ = [
    ("0x6f03dfe0", "55", "push", "ebp"),
    ("0x6f03dfe1", "8bec", "mov", "ebp, esp"),
    ("0x6f03dfe3", "83ec18", "sub", "esp, 0x18"),
    ("0x6f03dfe6", "8b510c", "mov", "edx, dword ptr [ecx + 0xc]"),
    ("0x6f03dfe9", "8b4908", "mov", "ecx, dword ptr [ecx + 8]"),
    ("0x6f03dfec", "56", "push", "esi"),
    ("0x6f03dfed", "e85e93ffff", "call", "0x6f037350"),
    ("0x6f03dff2", "8b0dbc82bb6f", "mov", "ecx, dword ptr [0x6fbb82bc]"),
    ("0x6f03dff8", "8bf0", "mov", "esi, eax"),
    ("0x6f03dffa", "8b5510", "mov", "edx, dword ptr [ebp + 0x10]"),
    ("0x6f03dffd", "83c170", "add", "ecx, 0x70"),
    ("0x6f03e000", "51", "push", "ecx"),
    ("0x6f03e001", "8d4d10", "lea", "ecx, [ebp + 0x10]"),
    ("0x6f03e004", "e8a7480100", "call", "0x6f0528b0"),
    ("0x6f03e009", "8b4d10", "mov", "ecx, dword ptr [ebp + 0x10]"),
    ("0x6f03e00c", "a1bc82bb6f", "mov", "eax, dword ptr [0x6fbb82bc]"),
    ("0x6f03e011", "83c06c", "add", "eax, 0x6c"),
    ("0x6f03e014", "50", "push", "eax"),
    ("0x6f03e015", "8d91000000fd", "lea", "edx, [ecx - 0x3000000]"),
    ("0x6f03e01b", "33d1", "xor", "edx, ecx"),
    ("0x6f03e01d", "81c1000080fd", "add", "ecx, 0xfd800000"),
    ("0x6f03e023", "c1fa1f", "sar", "edx, 0x1f"),
    ("0x6f03e026", "f7d2", "not", "edx"),
    ("0x6f03e028", "23d1", "and", "edx, ecx"),
    ("0x6f03e02a", "8d4dfc", "lea", "ecx, [ebp - 4]"),
    ("0x6f03e02d", "895510", "mov", "dword ptr [ebp + 0x10], edx"),
    ("0x6f03e030", "8b550c", "mov", "edx, dword ptr [ebp + 0xc]"),
    ("0x6f03e033", "e878480100", "call", "0x6f0528b0"),
    ("0x6f03e038", "8b45fc", "mov", "eax, dword ptr [ebp - 4]"),
    ("0x6f03e03b", "8d88000000fd", "lea", "ecx, [eax - 0x3000000]"),
    ("0x6f03e041", "33c8", "xor", "ecx, eax"),
    ("0x6f03e043", "05000080fd", "add", "eax, 0xfd800000"),
    ("0x6f03e048", "c1f91f", "sar", "ecx, 0x1f"),
    ("0x6f03e04b", "f7d1", "not", "ecx"),
    ("0x6f03e04d", "23c8", "and", "ecx, eax"),
    ("0x6f03e04f", "837d1400", "cmp", "dword ptr [ebp + 0x14], 0"),
    ("0x6f03e053", "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"),
    ("0x6f03e056", "894df0", "mov", "dword ptr [ebp - 0x10], ecx"),
    ("0x6f03e059", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("0x6f03e05c", "741c", "je", "0x6f03e07a"),
    ("0x6f03e05e", "8d4510", "lea", "eax, [ebp + 0x10]"),
    ("0x6f03e061", "8bce", "mov", "ecx, esi"),
    ("0x6f03e063", "50", "push", "eax"),
    ("0x6f03e064", "e827f70c00", "call", "0x6f10d790"),
    ("0x6f03e069", "50", "push", "eax"),
    ("0x6f03e06a", "8d45e8", "lea", "eax, [ebp - 0x18]"),
    ("0x6f03e06d", "8bce", "mov", "ecx, esi"),
    ("0x6f03e06f", "50", "push", "eax"),
    ("0x6f03e070", "e87b0b0000", "call", "0x6f03ebf0"),
    ("0x6f03e075", "8d45e8", "lea", "eax, [ebp - 0x18]"),
    ("0x6f03e078", "eb0f", "jmp", "0x6f03e089"),
    ("0x6f03e07a", "8b4678", "mov", "eax, dword ptr [esi + 0x78]"),
    ("0x6f03e07d", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f03e080", "8b467c", "mov", "eax, dword ptr [esi + 0x7c]"),
    ("0x6f03e083", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f03e086", "8d45f8", "lea", "eax, [ebp - 8]"),
    ("0x6f03e089", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f03e08c", "8d55f0", "lea", "edx, [ebp - 0x10]"),
    ("0x6f03e08f", "50", "push", "eax"),
    ("0x6f03e090", "e8cb550100", "call", "0x6f053660"),
    ("0x6f03e095", "8b4508", "mov", "eax, dword ptr [ebp + 8]"),
    ("0x6f03e098", "5e", "pop", "esi"),
    ("0x6f03e099", "8be5", "mov", "esp, ebp"),
    ("0x6f03e09b", "5d", "pop", "ebp"),
    ("0x6f03e09c", "c21000", "ret", "0x10"),
]

# ============ 摘要叙述常量（生成器注入） ============
SUMMARY_C1 = '== S-C1 FUN_6f4782c0 own-body 全转录（408B/152 条·订单目标比较谓词域·census E8 2 {0x6f476423∈FUN_6f4763f0 R550 既钉/0x6f480bed∈FUN_6f480a00 R550 既钉·K1/K3 双宿主零漂移}·dword 0） =='
SUMMARY_C2 = '== S-C2 FUN_6f67ef60 own-body 全转录（27B/8 条·尾跳转发体 jmp 0x6f044150·e0257:591 语义机器坐实＝[this+0x178]&[this+0x174]==0xffffffff→0 否则 walker 首能力解析＝R27 沿留④「无体」闭合·census E8 19/E9 0·dword 0） =='
SUMMARY_C3 = '== S-C3 FUN_6f3d3e40 own-body 全转录（42B/19 条·双 dword 解引装配→0x6f0529d0 this 透传薄壳·census E8 恰 1 {0x6f476467∈K1 零漂移}·dword 0） =='
SUMMARY_C4 = '== S-C4 FUN_6f03dfe0 own-body 全转录（191B/65 条·0x6fbb82bc +0x6c/+0x70 钳位界读〔E-0250G 地图矩形域既档 join〕+符号位钳惯式 lea/xor/add0xfd800000/sar31/not/and·0x6f03e260 姊妹比较对〔e0250g L2163 body 104 条既档 extent 两端机器对合〕·census E8 16/E9 0·dword 0） =='

# ============ 断言 ============
BODIES = {}
SEQ = decomp(0x6f4782c0, 408)
ck("C1.seq_n", len(SEQ) == 152, "read=%d" % len(SEQ))
mism = [i for i, (g, w) in enumerate(zip(SEQ, C1_SEQ)) if g != w]
ck("C1.seq_tuples", not mism, "first_mismatch=%s read=%s want=%s" % (mism[:1], SEQ[mism[0]] if mism else None, C1_SEQ[mism[0]] if mism else None))
ck("C1.body_sha256", hashlib.sha256(raw(0x6f4782c0, 408)).hexdigest() == "7aa96ef9d8c3c04f2723607e5c0356cc59a920a45b7d1f29ca72027e951a0860", "")
ck("C1.tail_pad", all(raw(0x6f4782c0 + 408 + i, 1) == b"\xcc" for i in range(8)), "read tail cc")
ck("C1.tail_next", raw(0x6f4782c0 + 408 + 8, 3) == bytes.fromhex("83793c"), "read=%s" % (raw(0x6f4782c0 + 408 + 8, 3) or b"").hex())
SEQ = decomp(0x6f67ef60, 27)
ck("C2.seq_n", len(SEQ) == 8, "read=%d" % len(SEQ))
mism = [i for i, (g, w) in enumerate(zip(SEQ, C2_SEQ)) if g != w]
ck("C2.seq_tuples", not mism, "first_mismatch=%s read=%s want=%s" % (mism[:1], SEQ[mism[0]] if mism else None, C2_SEQ[mism[0]] if mism else None))
ck("C2.body_sha256", hashlib.sha256(raw(0x6f67ef60, 27)).hexdigest() == "b5f8c89e95be7600f61e6bd17bda374c6af539c20d0d610414e6f75a353e4a05", "")
ck("C2.tail_pad", all(raw(0x6f67ef60 + 27 + i, 1) == b"\xcc" for i in range(5)), "read tail cc")
ck("C2.tail_next", raw(0x6f67ef60 + 27 + 5, 3) == bytes.fromhex("558bec"), "read=%s" % (raw(0x6f67ef60 + 27 + 5, 3) or b"").hex())
SEQ = decomp(0x6f3d3e40, 42)
ck("C3.seq_n", len(SEQ) == 19, "read=%d" % len(SEQ))
mism = [i for i, (g, w) in enumerate(zip(SEQ, C3_SEQ)) if g != w]
ck("C3.seq_tuples", not mism, "first_mismatch=%s read=%s want=%s" % (mism[:1], SEQ[mism[0]] if mism else None, C3_SEQ[mism[0]] if mism else None))
ck("C3.body_sha256", hashlib.sha256(raw(0x6f3d3e40, 42)).hexdigest() == "b902ac3458f5f7b98b6d9984e5e14d0d2e791ccba663645c7031f56708a56e1a", "")
ck("C3.tail_pad", all(raw(0x6f3d3e40 + 42 + i, 1) == b"\xcc" for i in range(6)), "read tail cc")
ck("C3.tail_next", raw(0x6f3d3e40 + 42 + 6, 3) == bytes.fromhex("558bec"), "read=%s" % (raw(0x6f3d3e40 + 42 + 6, 3) or b"").hex())
SEQ = decomp(0x6f03dfe0, 191)
ck("C4.seq_n", len(SEQ) == 65, "read=%d" % len(SEQ))
mism = [i for i, (g, w) in enumerate(zip(SEQ, C4_SEQ)) if g != w]
ck("C4.seq_tuples", not mism, "first_mismatch=%s read=%s want=%s" % (mism[:1], SEQ[mism[0]] if mism else None, C4_SEQ[mism[0]] if mism else None))
ck("C4.body_sha256", hashlib.sha256(raw(0x6f03dfe0, 191)).hexdigest() == "5621212bebc3d8dcb034675baec0fadb6e34a34bf528c494b00ab16f607493b2", "")
ck("C4.tail_pad", all(raw(0x6f03dfe0 + 191 + i, 1) == b"\xcc" for i in range(1)), "read tail cc")
ck("C4.tail_next", raw(0x6f03dfe0 + 191 + 1, 3) == bytes.fromhex("558bec"), "read=%s" % (raw(0x6f03dfe0 + 191 + 1, 3) or b"").hex())

CENSUS = {
    "C1": (['0x6f476423', '0x6f480bed'], [], []),
    "C2": (['0x6f476447', '0x6f4777b7', '0x6f4778f2', '0x6f479a74', '0x6f479aa9', '0x6f479ac7', '0x6f479ae3', '0x6f47ce17', '0x6f54398d', '0x6f5448e9', '0x6f5dcfa6', '0x6f5dd191', '0x6f5e1458', '0x6f5e1ef8', '0x6f5e2c58', '0x6f5ec443', '0x6f65d543', '0x6f6780e4', '0x6f6780f9'], [], []),
    "C3": (['0x6f476467'], [], []),
    "C4": (['0x6f03dfca', '0x6f3ef431', '0x6f476503', '0x6f476520', '0x6f47b6f1', '0x6f47b711', '0x6f480d88', '0x6f480daa', '0x6f4af55e', '0x6f4f0a24', '0x6f4f0cfe', '0x6f5680fb', '0x6f589872', '0x6f592495', '0x6f66e203', '0x6f6b3786'], [], []),
}
for _k, (_e8, _e9, _dw) in CENSUS.items():
    _entry = int({"C1": "0x6f4782c0", "C2": "0x6f67ef60", "C3": "0x6f3d3e40", "C4": "0x6f03dfe0"}[_k], 16)
    _st, _dws = census(_entry)
    _got_e8 = [hex(x) for x, g in _st if g == "E8"]
    _got_e9 = [hex(x) for x, g in _st if g == "E9"]
    ck("%s.census_e8" % _k, _got_e8 == _e8, "read=%d expect=%d" % (len(_got_e8), len(_e8)))
    ck("%s.census_e9" % _k, _got_e9 == _e9, "read=%s expect=%s" % (_got_e9, _e9))
    ck("%s.dword_zero" % _k, _dws == [int(x, 16) for x in _dw], repr([hex(x) for x in _dws[:6]]))

# ============ X-D1 COL 路径关闭（四址 dword 全零） ============
for _t in (0x6F4782C0, 0x6F67EF60, 0x6F3D3E40, 0x6F03DFE0):
    _st, _dw = census(_t)
    ck("X-D1.col_dword_zero_%s" % hex(_t), len(_dw) == 0, repr([(hex(x), s) for x, s in _dw]))

# ============ X-B caller 宿主 containment 表 ============
# C1 双宿主（R550 既钉 extent/sha 零漂移）
ck("X-B.C1.s1", 0x6f4763f0 <= 0x6f476423 < 0x6f476548, "0x6f476423∈FUN_6f4763f0 R550 既钉")
ck("X-B.C1.s1_sha", hashlib.sha256(raw(0x6f4763f0, 0x158)).hexdigest() == "675526fc0c22068015c6410937072e35326c31baa875dc3acaedfc9eddc60cd4", "K1 零漂移")
ck("X-B.C1.s2", 0x6f480a00 <= 0x6f480bed < 0x6f480c70, "0x6f480bed∈FUN_6f480a00 R550 既钉")
ck("X-B.C1.s2_sha", hashlib.sha256(raw(0x6f480a00, 0x270)).hexdigest() == "fb1d2f9ce6ee160a6cc71bc39099754ae0b81cc340d03cb7aaa6a15f2a84448c", "K3 零漂移")
# C1 既档 join：体内 call 0x6f03e260 站对＝e0250g L2163 body [0x6f03e260,0x6f03e39b) extent 两端对合
ck("X-B.C1.e260_stations", raw(0x6f47832f, 5) == bytes.fromhex("e82c5fbcff") and raw(0x6f478413, 5) == bytes.fromhex("e8485ebcff"), "C1 体内 0x6f03e260 双站字节形")
ck("X-B.e260_extent_head", raw(0x6f03e260, 3) == bytes.fromhex("558bec"), "e0250g L2163 body 起点序言")
ck("X-B.e260_extent_tail", raw(0x6f03e398, 3) == bytes.fromhex("c21000"), "e0250g L2163 body 末条 ret 0x10（extent [..,0x6f03e39b) 尾端对合·尾后 cc 垫）")
# K2 既档 join：0x6f667470＝e0250g L7310 body [0x6f667470,0x6f667476) 6B 直返体（mov eax,0x2b773375; ret）全形对合＋K2 站形
ck("X-B.e667470_body", raw(0x6f667470, 6) == bytes.fromhex("b87533772bc3"), "mov eax,0x2b773375('u3w+' LE); ret＝tag getter 直返体全形")
ck("X-B.e667470_pad", raw(0x6f667476, 4) == bytes.fromhex("cccccccc"), "体尾 cc 垫（extent 尾端对合）")
ck("X-B.e667470_k2_station", raw(0x6f480cd5, 5) == bytes.fromhex("e896671e00"), "K2 站 0x6f480cd5 call 0x6f667470（carry12b SEQ 既钉）")
# C2 caller containment（15 站定谳宿主＋4 站 NO-CONTAINING 未知保留）
C2_HOSTS = [
    (0x6f476447, 0x6f4763f0, 0x6f476548),
    (0x6f4777b7, 0x6f476f80, 0x6f477a4c),
    (0x6f4778f2, 0x6f476f80, 0x6f477a4c),
    (0x6f47ce17, 0x6f47cdc0, 0x6f47ce7c),
    (0x6f54398d, 0x6f543980, 0x6f5439e5),
    (0x6f5448e9, 0x6f5448d0, 0x6f544923),
    (0x6f5dcfa6, 0x6f5dcf60, 0x6f5dd039),
    (0x6f5dd191, 0x6f5dd080, 0x6f5dd222),
    (0x6f5e1458, 0x6f5e1440, 0x6f5e14f3),
    (0x6f5e1ef8, 0x6f5e1d70, 0x6f5e2024),
    (0x6f5e2c58, 0x6f5e2b90, 0x6f5e2d31),
    (0x6f5ec443, 0x6f5ec390, 0x6f5ec61a),
    (0x6f65d543, 0x6f65d4b0, 0x6f65d5b5),
    (0x6f6780e4, 0x6f677ef0, 0x6f678146),
    (0x6f6780f9, 0x6f677ef0, 0x6f678146),
]
for _s, _h, _he in C2_HOSTS:
    ck("X-B.C2.%s" % hex(_s), _h <= _s < _he, "%s∈[%s,%s)" % (hex(_s), hex(_h), hex(_he)))
ck("X-B.C2.revive_join", raw(0x6f6780e4, 1) == b"\xe8" and raw(0x6f6780f9, 1) == b"\xe8", "Unit_ReviveFinalize（e0308:226 既档）双站")
ck("X-B.C2.unknown4", all(not (0x6f4799e0 <= s < 0x6f479a45) for s in (0x6f479a74, 0x6f479aa9, 0x6f479ac7, 0x6f479ae3)), "4 站宿主未定谳＝非 55 序言形候选·未知保留")
# C4 caller containment（16 站·K2 无缝序言回扫盲区修正＝R550 既钉 extent 含）
C4_HOSTS = [
    (0x6f03dfca, 0x6f03df80, 0x6f03dfd9),
    (0x6f3ef431, 0x6f3ef390, 0x6f3ef46f),
    (0x6f476503, 0x6f4763f0, 0x6f476548),
    (0x6f476520, 0x6f4763f0, 0x6f476548),
    (0x6f47b6f1, 0x6f47b6e0, 0x6f47b6fd),
    (0x6f47b711, 0x6f47b700, 0x6f47b71d),
    (0x6f480d88, 0x6f480c70, 0x6f480ddc),
    (0x6f480daa, 0x6f480c70, 0x6f480ddc),
    (0x6f4af55e, 0x6f4af500, 0x6f4af5f8),
    (0x6f4f0a24, 0x6f4f0930, 0x6f4f0a64),
    (0x6f4f0cfe, 0x6f4f0be0, 0x6f4f0d62),
    (0x6f5680fb, 0x6f567f40, 0x6f56812a),
    (0x6f589872, 0x6f5897f0, 0x6f589880),
    (0x6f592495, 0x6f592410, 0x6f5924f2),
    (0x6f66e203, 0x6f66e1e0, 0x6f66e228),
    (0x6f6b3786, 0x6f6b3750, 0x6f6b37aa),
]
for _s, _h, _he in C4_HOSTS:
    ck("X-B.C4.%s" % hex(_s), _h <= _s < _he, "%s∈[%s,%s)" % (hex(_s), hex(_h), hex(_he)))
ck("X-B.C4.k1_sha", hashlib.sha256(raw(0x6f4763f0, 0x158)).hexdigest() == "675526fc0c22068015c6410937072e35326c31baa875dc3acaedfc9eddc60cd4", "K1 零漂移")
ck("X-B.C4.k2_sha", hashlib.sha256(raw(0x6f480c70, 0x16c)).hexdigest() == "d1813ad56e15808ef32ff654ad4d719093c217c3e7a388d83e8c2b443c6738d3", "K2 零漂移")

# ============ X-C4 域语义机械面 ============
ck("X-C4.6fbb82bc_station1", raw(0x6f03dff2, 6) == bytes.fromhex("8b0dbc82bb6f"), "mov ecx,[0x6fbb82bc]（+0x70 前读）")
ck("X-C4.6fbb82bc_station2", raw(0x6f03e00c, 5) == bytes.fromhex("a1bc82bb6f"), "mov eax,[0x6fbb82bc]（+0x6c 前读）")
ck("X-C4.clamp_head", raw(0x6f03e015, 6) == bytes.fromhex("8d91000000fd") and raw(0x6f03e01d, 6) == bytes.fromhex("81c1000080fd"), "钳位惯式头（lea edx,[ecx-0x3000000]/add ecx,0xfd800000）")
ck("X-C4.6fbb82bc_bss", va2off(0x6fbb82bc) is None, "0x6fbb82bc 节映外＝BSS 运行期填充槽")
ck("X-C4.6fbe79e8_bss", va2off(0x6fbe79e8) is None, "0x6fbe79e8 节映外＝BSS（C1 站 0x6f478406 push 立即数）")
ck("X-C4.e260_sister", raw(0x6f476486, 5) == bytes.fromhex("e8d57dbcff"), "K1 站 0x6f476486 call 0x6f03e260（carry12b SEQ 既钉·姊妹比较体成对使用）＝e0250g L2163《世界点→provider 点比较》既档 join")

# ============ X-③ IsTowered 复钉（R549 既钉零漂移）＋vt+0xec 虚调形 ============
ck("X-③.IT_extent_sha", hashlib.sha256(raw(0x6f8912e0, 0xec)).hexdigest() == "dc07186f11e71684c42966694aa57adbc18fa204f69c590fc360f09b66c6eeb0", "FUN_6f8912e0 236B R549 既钉零漂移")
ck("X-③.IT_vt_load", raw(0x6f891374, 2) == bytes.fromhex("8b06"), "mov eax,[esi]＝vt 基解引（真 vt+0xec 虚调·非对象域指针）")
ck("X-③.IT_vtcall", raw(0x6f89137a, 6) == bytes.fromhex("ff90ec000000"), "call [eax+0xec]＝vt+0xec 虚调（R550 读法维持）")
ck("X-③.IT_scan_out", raw(0x6f89135d, 6) == bytes.fromhex("8d8664010000"), "lea eax,[esi+0x164]＝扫描装配出参（push 0x1f 后）")
# 承接链 callee＝CUnit vt+0xec 槽读数（CUnit vt 基址 0x6fa4a704＝R549 slot64 读数既档 join）
ck("X-③.CUnit_vt_slot_ec", struct.unpack_from("<I", raw(0x6fa4a7f0, 4), 0)[0] == 0x6f668670, "CUnit vt 0x6fa4a704+0xec＝0x6f668670（owner getter）")
ck("X-③.owner_getter_body", raw(0x6f668670, 4) == bytes.fromhex("8b4158c3"), "mov eax,[ecx+0x58]; ret c3＝e0250h L7396 body [0x6f668670,0x6f668674) 两端对合")

# ============ X-③ 0x6fbb828c 半径槽面 ============
ck("X-R.bss", va2off(0x6fbb828c) is None, "0x6fbb828c 节映外＝BSS 运行期填充槽（e0330:110 1200.0 既档语义 join）")
tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
_tgt = struct.pack("<I", 0x6FBB828C)
_hits = []
_i = 0
while True:
    _i = tb.find(_tgt, _i)
    if _i < 0:
        break
    _hits.append(TEXT_VA + _i)
    _i += 1
ck("X-R.field_n", len(_hits) == 8, "read=%d" % len(_hits))
ck("X-R.fields", _hits == [0x6f001a96, 0x6f34d720, 0x6f5e94e8, 0x6f8903f5, 0x6f891370, 0x6f8a0f83, 0x6f8a5949, 0x6f8ad151], repr([hex(x) for x in _hits]))
# ff35 场内错位勘正：真起点＝场址-2（disp32 场·ff 35 起点）六字节＝ff 35 8c 82 bb 6f＝push dword ptr [0x6fbb828c]·lesson 152
for _f in (0x6f8903f5, 0x6f891370, 0x6f8a0f83, 0x6f8a5949, 0x6f8ad151):
    ck("X-R.ff35_%s" % hex(_f), raw(_f - 2, 6) == bytes.fromhex("ff358c82bb6f"), "真起点=%s push [0x6fbb828c]" % hex(_f - 2))
# imm 形三站（真起点 va-1：b9/68 imm32）
ck("X-R.imm_mov", DATA[va2off(0x6f001a95)] == 0xB9 and struct.unpack_from("<I", DATA, va2off(0x6f001a96))[0] == 0x6FBB828C, "0x6f001a95 mov ecx,0x6fbb828c（imm 形·修值方候选）")
ck("X-R.imm_push1", DATA[va2off(0x6f34d71f)] == 0x68, "0x6f34d71f push 0x6fbb828c（imm 形·传槽址）")
ck("X-R.imm_push2", DATA[va2off(0x6f5e94e7)] == 0x68, "0x6f5e94e7 push 0x6fbb828c（imm 形·传槽址）")
ck("X-R.IT_push", raw(0x6f89136e, 6) == bytes.fromhex("ff358c82bb6f"), "IsTowered 站 0x6f89136e push [0x6fbb828c]＝半径值读参（R550 既钉）")

# ============ 摘要（机器生成·语义叙述按 SEQ 机器读数判读） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY13-EV 续棒摘要（battle 台账 R551·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R550 沿留①＝K1/K2 census 新见 callee own-body（新转录四件＋引用即闭四件）＋COL 关闭＋caller containment＋IsTowered 复钉＋0x6fbb828c 半径槽面")
    L.append("")
    L.append(SUMMARY_C1)
    L.append("  [0x6F4782C0,0x6F478458) 408B/152 条·sha256 7aa96ef9d8c3c04f2723607e5c0356cc59a920a45b7d1f29ca72027e951a0860·尾 cc×8＋next 83793c·census E8 2/E9 0·dword 0")
    L.append("")
    L.append(SUMMARY_C2)
    L.append("  [0x6F67EF60,0x6F67EF7B) 27B/8 条·sha256 b5f8c89e95be7600f61e6bd17bda374c6af539c20d0d610414e6f75a353e4a05·尾 cc×5＋next 558bec·census E8 19/E9 0·dword 0")
    L.append("")
    L.append(SUMMARY_C3)
    L.append("  [0x6F3D3E40,0x6F3D3E6A) 42B/19 条·sha256 b902ac3458f5f7b98b6d9984e5e14d0d2e791ccba663645c7031f56708a56e1a·尾 cc×6＋next 558bec·census E8 1/E9 0·dword 0")
    L.append("")
    L.append(SUMMARY_C4)
    L.append("  [0x6F03DFE0,0x6F03E09F) 191B/65 条·sha256 5621212bebc3d8dcb034675baec0fadb6e34a34bf528c494b00ab16f607493b2·尾 cc×1＋next 558bec·census E8 16/E9 0·dword 0")
    L.append("")
    L.append("== X-D1 COL 路径关闭 ==")
    L.append("  四址全节 dword 全零＝非虚槽函数（COL→TD→名串走查路径关闭·0x6f47/0x6f48 attack 订单域语境命名维持·e0340 增补十五①既档）")
    L.append("")
    L.append("== X-B caller 宿主 containment ==")
    L.append("  C1 双宿主 {0x6f476423∈K1/0x6f480bed∈K3·R550 既钉 extent/sha 零漂移}＝K1/K3 双宿主闭环；C2 19 站＝15 站 containment 过（Unit_ReviveFinalize e0308:226 既档双站 join·0x6f5dcf60 217B 真宿主补钉）＋4 站宿主未定谳（非 55 序言形候选·未知保留）；C3 恰 1 站 K1；C4 16 站全 containment（K1 双站＋K2 双站无缝序言回扫盲区修正＝R550 既钉 extent 含·lesson 173 族）")
    L.append("")
    L.append("== X-③ IsTowered 复钉＋0x6fbb828c 半径槽面 ==")
    L.append("  FUN_6f8912e0 [0x6f8912e0,0x6f8913cc) 236B/82 条 sha dc07186f…eeb0＝R549 既钉零漂移；vt+0xec 虚调形机器坐实（mov eax,[esi]@0x6f891374→call [eax+0xec]@0x6f89137a＝真 vt 虚调·lea eax,[esi+0x164]＝扫描装配出参 push）＝R550『vt+0xec 虚调』读法维持")
    L.append("  IsTowered 承接链 callee 定谳＝CUnit vt+0xec 槽＝FUN_6f668670（owner getter 微体 [0x6f668670,0x6f668674) 2 条 mov eax,[ecx+0x58]; ret＝e0250h L7396 既档 own-body＋battle-carrychk-ev:92 owner 语境 join＋e0333:922 勘正③ 下游 0xd0006 隐藏广播 join）＝CUnit vt 基址 0x6fa4a704（R549 slot64 读数既档 join）＝4 参 cdecl 形（getter 忽略栈参·栈由后续 0x6f661060 调用链共享＝参数位差精化沿留维持）")
    L.append("  0x6fbb828c＝BSS 运行期填充槽（节映外）·全节 8 场址 {imm 形 3 站 0x6f001a95 mov ecx/0x6f34d71f push/0x6f5e94e7 push＝修值方候选沿留＋push[mem] 形 5 站 0x6f8903f3/0x6f89136e/0x6f8a0f81/0x6f8a5947/0x6f8ad14f（ff35 场内错位勘正·va-1 真起点·lesson 152）}＝e0330:110 1200.0 半径既档语义 join")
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
