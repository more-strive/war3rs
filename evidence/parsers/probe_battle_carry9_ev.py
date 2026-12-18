# probe_battle_carry9_ev.py -- BATTLE-CARRY9-EV（battle 台账 R542）零桥 capstone PE 直读取证探针：
#   R541 沿留移交①③④⑤闭合＝①[ai+0x6c] 宿主类 RTTI 走查定名（CCaptainAI·COL→TD→名串机器实读）
#   ＋③FUN_6f8a4b00/FUN_6f8a2c10/FUN_6f675d60/FUN_6f40ebd0 own-body 四体全转录
#   ＋④SEH handler 0x6f941e10/0x6f941ec8 cookie-thunk own-body 两体全转录
#   ＋⑤FUN_6f8aa730 own-body 全转录＝真界三函数勘正（R541 1089B 折叠读数的独立入口引用＋cc 分隔勘正·
#     新登记 FUN_6f8aa980 337B/126 条＋FUN_6f8aaae0 145B/40 条）
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 gen_probe.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry9_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry9-ev.txt"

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


# ============ S1 ① [ai+0x6c] 宿主类 RTTI 走查定名 ============
AI_FAMILY = {'CThreadAI': {'vt': 1873191980, 'col': 1873608492, 'td': 1874557680, 'name': '.?AVCThreadAI@@'}, 'CGuardPost': {'vt': 1873192120, 'col': 1873608404, 'td': 1874557784, 'name': '.?AVCGuardPost@@'}, 'CCompAI': {'vt': 1873192316, 'col': 1873609004, 'td': 1874558008, 'name': '.?AVCCompAI@@'}, 'CTownSpot': {'vt': 1873192456, 'col': 1873608916, 'td': 1874558056, 'name': '.?AVCTownSpot@@'}, 'CCreepSpot': {'vt': 1873192596, 'col': 1873609428, 'td': 1874558080, 'name': '.?AVCCreepSpot@@'}, 'CUnitAI': {'vt': 1873192808, 'col': 1873609684, 'td': 1874558400, 'name': '.?AVCUnitAI@@'}, 'CCaptainAI': {'vt': 1873193012, 'col': 1873609940, 'td': 1874558544, 'name': '.?AVCCaptainAI@@'}}

NEG_EXPECT = {'.?AVCAi': 0, '.?AVCAiCaptain': 0, '.?AVCAiPlayer': 0}
_neg = {}
for _tag in [b".?AVCAi", b".?AVCAiCaptain", b".?AVCAiPlayer"]:
    _c = 0
    for _n, sva, vsize, r0, rsize in SECS:
        if r0 == 0 or rsize == 0:
            continue
        blob = DATA[r0:r0 + rsize]
        _j = 0
        while True:
            _j = blob.find(_tag, _j)
            if _j < 0:
                break
            _c += 1
            _j += 1
    _neg[_tag.decode()] = _c
ck("S1.neg_cai_prefix_absent", _neg[".?AVCAi"] == 0, repr(_neg))
ck("S1.neg_captain_absent", _neg[".?AVCAiCaptain"] == 0, repr(_neg))
ck("S1.neg_player_absent", _neg[".?AVCAiPlayer"] == 0, repr(_neg))

for _nm, _f in AI_FAMILY.items():
    _col = rd32(_f["vt"] - 4)
    ck("S1.%s.col" % _nm, _col == _f["col"],
       "vt=%s col read=%s expect=%s" % (hex(_f["vt"]), hex(_col) if _col else None, hex(_f["col"])))
    ck("S1.%s.sig" % _nm, _col is not None and rd32(_col) == 0, "")
    _td = rd32(_col + 12)
    ck("S1.%s.td" % _nm, _td == _f["td"],
       "td read=%s expect=%s" % (hex(_td) if _td else None, hex(_f["td"])))
    _nb = raw(_td + 8, 64)
    _z = _nb.find(b"\0")
    _nmread = _nb[:_z].decode("ascii", "replace")
    ck("S1.%s.name" % _nm, _nmread == _f["name"], "name read=%s expect=%s" % (_nmread, _f["name"]))

# slot86 头 SEQ（CCaptainAI 虚槽旗查询 getter 读 [ecx+0x6c]）
SLOT86_HEAD = [('0x6f8a7510', '8b416c', 'mov', 'eax, dword ptr [ecx + 0x6c]'), ('0x6f8a7513', 'a900400000', 'test', 'eax, 0x4000'), ('0x6f8a7518', '750e', 'jne', '0x6f8a7528'), ('0x6f8a751a', 'a808', 'test', 'al, 8'), ('0x6f8a751c', '740a', 'je', '0x6f8a7528'), ('0x6f8a751e', '33d2', 'xor', 'edx, edx'), ('0x6f8a7520', '8d4a02', 'lea', 'ecx, [edx + 2]'), ('0x6f8a7523', 'e9d811dcff', 'jmp', '0x6f668700')]
_h = []
for _ins in MD.disasm(raw(0x6F8A7510, 24), 0x6F8A7510):
    _h.append((hex(_ins.address), _ins.bytes.hex(), _ins.mnemonic, _ins.op_str))
    if _ins.mnemonic == "ret":
        break
ck("S1.slot86_head_seq", _h == SLOT86_HEAD,
   "first-diff=%s" % str([ (i, a, b) for i, (a, b) in enumerate(zip(_h, SLOT86_HEAD)) if a != b ][:1]))
ck("S1.slot86_reads_0x6c", any("ecx + 0x6c" in t[3] and t[2] == "mov" for t in SLOT86_HEAD), "")

# 共享基实现三站群（CThreadAI/CGuardPost/CCompAI 槽函数头 256B 内 [..+0x6c]）
SHARED_6C = {'CThreadAI': ['0x6f89abe0', '0x6f89cf20', '0x6f89cf30', '0x6f89f070'], 'CGuardPost': ['0x6f89abe0', '0x6f89cf20', '0x6f89cf30', '0x6f89f070'], 'CCompAI': ['0x6f89abe0', '0x6f89cf20', '0x6f89cf30', '0x6f89f070']}


# ============ 七体 extent/SEQ 期望表（生成器机器产出） ============

S2_SEQ = [
    ("0x6f8a4b00", "55", "push", "ebp"),
    ("0x6f8a4b01", "8bec", "mov", "ebp, esp"),
    ("0x6f8a4b03", "6aff", "push", "-1"),
    ("0x6f8a4b05", "68c81e946f", "push", "0x6f941ec8"),
    ("0x6f8a4b0a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a4b10", "50", "push", "eax"),
    ("0x6f8a4b11", "51", "push", "ecx"),
    ("0x6f8a4b12", "56", "push", "esi"),
    ("0x6f8a4b13", "57", "push", "edi"),
    ("0x6f8a4b14", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a4b19", "33c5", "xor", "eax, ebp"),
    ("0x6f8a4b1b", "50", "push", "eax"),
    ("0x6f8a4b1c", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a4b1f", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a4b25", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a4b27", "83bebc00000000", "cmp", "dword ptr [esi + 0xbc], 0"),
    ("0x6f8a4b2e", "7513", "jne", "0x6f8a4b43"),
    ("0x6f8a4b30", "33c0", "xor", "eax, eax"),
    ("0x6f8a4b32", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a4b35", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a4b3c", "59", "pop", "ecx"),
    ("0x6f8a4b3d", "5f", "pop", "edi"),
    ("0x6f8a4b3e", "5e", "pop", "esi"),
    ("0x6f8a4b3f", "8be5", "mov", "esp, ebp"),
    ("0x6f8a4b41", "5d", "pop", "ebp"),
    ("0x6f8a4b42", "c3", "ret", ""),
    ("0x6f8a4b43", "8b4e68", "mov", "ecx, dword ptr [esi + 0x68]"),
    ("0x6f8a4b46", "e83563d4ff", "call", "0x6f5eae80"),
    ("0x6f8a4b4b", "85c0", "test", "eax, eax"),
    ("0x6f8a4b4d", "8b466c", "mov", "eax, dword ptr [esi + 0x6c]"),
    ("0x6f8a4b50", "7407", "je", "0x6f8a4b59"),
    ("0x6f8a4b52", "0d00020000", "or", "eax, 0x200"),
    ("0x6f8a4b57", "eb05", "jmp", "0x6f8a4b5e"),
    ("0x6f8a4b59", "25fffdffff", "and", "eax, 0xfffffdff"),
    ("0x6f8a4b5e", "8d8eac000000", "lea", "ecx, [esi + 0xac]"),
    ("0x6f8a4b64", "89466c", "mov", "dword ptr [esi + 0x6c], eax"),
    ("0x6f8a4b67", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a4b6a", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a4b6c", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a4b6f", "7504", "jne", "0x6f8a4b75"),
    ("0x6f8a4b71", "33c0", "xor", "eax, eax"),
    ("0x6f8a4b73", "eb05", "jmp", "0x6f8a4b7a"),
    ("0x6f8a4b75", "e8d6f579ff", "call", "0x6f044150"),
    ("0x6f8a4b7a", "50", "push", "eax"),
    ("0x6f8a4b7b", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f8a4b7e", "e87d2ccfff", "call", "0x6f597800"),
    ("0x6f8a4b83", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4b86", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f8a4b8d", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4b8f", "0f84a3000000", "je", "0x6f8a4c38"),
    ("0x6f8a4b95", "e8463f79ff", "call", "0x6f038ae0"),
    ("0x6f8a4b9a", "85c0", "test", "eax, eax"),
    ("0x6f8a4b9c", "0f8493000000", "je", "0x6f8a4c35"),
    ("0x6f8a4ba2", "f7405c00000020", "test", "dword ptr [eax + 0x5c], 0x20000000"),
    ("0x6f8a4ba9", "0f84b5000000", "je", "0x6f8a4c64"),
    ("0x6f8a4baf", "83b80002000000", "cmp", "dword ptr [eax + 0x200], 0"),
    ("0x6f8a4bb6", "0f8fa8000000", "jg", "0x6f8a4c64"),
    ("0x6f8a4bbc", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4bbf", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8a4bc2", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8a4bc5", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a4bc8", "7504", "jne", "0x6f8a4bce"),
    ("0x6f8a4bca", "33ff", "xor", "edi, edi"),
    ("0x6f8a4bcc", "eb33", "jmp", "0x6f8a4c01"),
    ("0x6f8a4bce", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8a4bd1", "e87af579ff", "call", "0x6f044150"),
    ("0x6f8a4bd6", "8bf8", "mov", "edi, eax"),
    ("0x6f8a4bd8", "85ff", "test", "edi, edi"),
    ("0x6f8a4bda", "7422", "je", "0x6f8a4bfe"),
    ("0x6f8a4bdc", "e8ef29dcff", "call", "0x6f6675d0"),
    ("0x6f8a4be1", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8a4be3", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4be5", "8bf0", "mov", "esi, eax"),
    ("0x6f8a4be7", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8a4bea", "8bd6", "mov", "edx, esi"),
    ("0x6f8a4bec", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a4bee", "e8fdaf78ff", "call", "0x6f02fbf0"),
    ("0x6f8a4bf3", "85c0", "test", "eax, eax"),
    ("0x6f8a4bf5", "7407", "je", "0x6f8a4bfe"),
    ("0x6f8a4bf7", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4bfa", "8bf7", "mov", "esi, edi"),
    ("0x6f8a4bfc", "eb05", "jmp", "0x6f8a4c03"),
    ("0x6f8a4bfe", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4c01", "33f6", "xor", "esi, esi"),
    ("0x6f8a4c03", "3bce", "cmp", "ecx, esi"),
    ("0x6f8a4c05", "741d", "je", "0x6f8a4c24"),
    ("0x6f8a4c07", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4c09", "7409", "je", "0x6f8a4c14"),
    ("0x6f8a4c0b", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a4c0e", "7504", "jne", "0x6f8a4c14"),
    ("0x6f8a4c10", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a4c12", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a4c14", "85f6", "test", "esi, esi"),
    ("0x6f8a4c16", "7407", "je", "0x6f8a4c1f"),
    ("0x6f8a4c18", "85ff", "test", "edi, edi"),
    ("0x6f8a4c1a", "7403", "je", "0x6f8a4c1f"),
    ("0x6f8a4c1c", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8a4c1f", "8bce", "mov", "ecx, esi"),
    ("0x6f8a4c21", "894df0", "mov", "dword ptr [ebp - 0x10], ecx"),
    ("0x6f8a4c24", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4c26", "7410", "je", "0x6f8a4c38"),
    ("0x6f8a4c28", "e8b33e79ff", "call", "0x6f038ae0"),
    ("0x6f8a4c2d", "85c0", "test", "eax, eax"),
    ("0x6f8a4c2f", "0f856dffffff", "jne", "0x6f8a4ba2"),
    ("0x6f8a4c35", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4c38", "be01000000", "mov", "esi, 1"),
    ("0x6f8a4c3d", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a4c44", "85c9", "test", "ecx, ecx"),
    ("0x6f8a4c46", "7409", "je", "0x6f8a4c51"),
    ("0x6f8a4c48", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a4c4b", "7504", "jne", "0x6f8a4c51"),
    ("0x6f8a4c4d", "8b11", "mov", "edx, dword ptr [ecx]"),
    ("0x6f8a4c4f", "ff12", "call", "dword ptr [edx]"),
    ("0x6f8a4c51", "8bc6", "mov", "eax, esi"),
    ("0x6f8a4c53", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a4c56", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a4c5d", "59", "pop", "ecx"),
    ("0x6f8a4c5e", "5f", "pop", "edi"),
    ("0x6f8a4c5f", "5e", "pop", "esi"),
    ("0x6f8a4c60", "8be5", "mov", "esp, ebp"),
    ("0x6f8a4c62", "5d", "pop", "ebp"),
    ("0x6f8a4c63", "c3", "ret", ""),
    ("0x6f8a4c64", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4c67", "33f6", "xor", "esi, esi"),
    ("0x6f8a4c69", "ebd2", "jmp", "0x6f8a4c3d"),
]

S2b_SEQ = [
    ("0x6f8a4c70", "55", "push", "ebp"),
    ("0x6f8a4c71", "8bec", "mov", "ebp, esp"),
    ("0x6f8a4c73", "6aff", "push", "-1"),
    ("0x6f8a4c75", "68f01e946f", "push", "0x6f941ef0"),
    ("0x6f8a4c7a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a4c80", "50", "push", "eax"),
    ("0x6f8a4c81", "83ec08", "sub", "esp, 8"),
    ("0x6f8a4c84", "53", "push", "ebx"),
    ("0x6f8a4c85", "56", "push", "esi"),
    ("0x6f8a4c86", "57", "push", "edi"),
    ("0x6f8a4c87", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a4c8c", "33c5", "xor", "eax, ebp"),
    ("0x6f8a4c8e", "50", "push", "eax"),
    ("0x6f8a4c8f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a4c92", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a4c98", "8bc1", "mov", "eax, ecx"),
    ("0x6f8a4c9a", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f8a4c9d", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a4ca3", "33f6", "xor", "esi, esi"),
    ("0x6f8a4ca5", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f8a4ca8", "894df0", "mov", "dword ptr [ebp - 0x10], ecx"),
    ("0x6f8a4cab", "eb03", "jmp", "0x6f8a4cb0"),
    ("0x6f8a4cad", "8d4900", "lea", "ecx, [ecx]"),
    ("0x6f8a4cb0", "8b4068", "mov", "eax, dword ptr [eax + 0x68]"),
    ("0x6f8a4cb3", "3bf0", "cmp", "esi, eax"),
    ("0x6f8a4cb5", "7466", "je", "0x6f8a4d1d"),
    ("0x6f8a4cb7", "50", "push", "eax"),
    ("0x6f8a4cb8", "56", "push", "esi"),
    ("0x6f8a4cb9", "e8525a92ff", "call", "0x6f1ca710"),
    ("0x6f8a4cbe", "85c0", "test", "eax, eax"),
    ("0x6f8a4cc0", "7458", "je", "0x6f8a4d1a"),
    ("0x6f8a4cc2", "8b0d3842be6f", "mov", "ecx, dword ptr [0x6fbe4238]"),
    ("0x6f8a4cc8", "56", "push", "esi"),
    ("0x6f8a4cc9", "e862e691ff", "call", "0x6f1c3330"),
    ("0x6f8a4cce", "8d88d4020000", "lea", "ecx, [eax + 0x2d4]"),
    ("0x6f8a4cd4", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8a4cd7", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8a4cd9", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a4cdc", "743c", "je", "0x6f8a4d1a"),
    ("0x6f8a4cde", "e86df479ff", "call", "0x6f044150"),
    ("0x6f8a4ce3", "8bf8", "mov", "edi, eax"),
    ("0x6f8a4ce5", "85ff", "test", "edi, edi"),
    ("0x6f8a4ce7", "7431", "je", "0x6f8a4d1a"),
    ("0x6f8a4ce9", "8b8fd0020000", "mov", "ecx, dword ptr [edi + 0x2d0]"),
    ("0x6f8a4cef", "c1e90e", "shr", "ecx, 0xe"),
    ("0x6f8a4cf2", "f7d1", "not", "ecx"),
    ("0x6f8a4cf4", "f6c101", "test", "cl, 1"),
    ("0x6f8a4cf7", "7521", "jne", "0x6f8a4d1a"),
    ("0x6f8a4cf9", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4cfb", "e8c066ffff", "call", "0x6f89b3c0"),
    ("0x6f8a4d00", "85c0", "test", "eax, eax"),
    ("0x6f8a4d02", "7416", "je", "0x6f8a4d1a"),
    ("0x6f8a4d04", "53", "push", "ebx"),
    ("0x6f8a4d05", "8bc8", "mov", "ecx, eax"),
    ("0x6f8a4d07", "e804490000", "call", "0x6f8a9610"),
    ("0x6f8a4d0c", "85c0", "test", "eax, eax"),
    ("0x6f8a4d0e", "750a", "jne", "0x6f8a4d1a"),
    ("0x6f8a4d10", "50", "push", "eax"),
    ("0x6f8a4d11", "50", "push", "eax"),
    ("0x6f8a4d12", "53", "push", "ebx"),
    ("0x6f8a4d13", "8bcf", "mov", "ecx, edi"),
    ("0x6f8a4d15", "e8e6adffff", "call", "0x6f89fb00"),
    ("0x6f8a4d1a", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8a4d1d", "8b45ec", "mov", "eax, dword ptr [ebp - 0x14]"),
    ("0x6f8a4d20", "46", "inc", "esi"),
    ("0x6f8a4d21", "83fe0c", "cmp", "esi, 0xc"),
    ("0x6f8a4d24", "7c8a", "jl", "0x6f8a4cb0"),
    ("0x6f8a4d26", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a4d29", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a4d30", "59", "pop", "ecx"),
    ("0x6f8a4d31", "5f", "pop", "edi"),
    ("0x6f8a4d32", "5e", "pop", "esi"),
    ("0x6f8a4d33", "5b", "pop", "ebx"),
    ("0x6f8a4d34", "8be5", "mov", "esp, ebp"),
    ("0x6f8a4d36", "5d", "pop", "ebp"),
    ("0x6f8a4d37", "c20400", "ret", "4"),
]

S3_SEQ = [
    ("0x6f8a2c10", "55", "push", "ebp"),
    ("0x6f8a2c11", "8bec", "mov", "ebp, esp"),
    ("0x6f8a2c13", "6aff", "push", "-1"),
    ("0x6f8a2c15", "68181b946f", "push", "0x6f941b18"),
    ("0x6f8a2c1a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8a2c20", "50", "push", "eax"),
    ("0x6f8a2c21", "56", "push", "esi"),
    ("0x6f8a2c22", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8a2c27", "33c5", "xor", "eax, ebp"),
    ("0x6f8a2c29", "50", "push", "eax"),
    ("0x6f8a2c2a", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8a2c2d", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8a2c33", "8bf1", "mov", "esi, ecx"),
    ("0x6f8a2c35", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a2c38", "85c9", "test", "ecx, ecx"),
    ("0x6f8a2c3a", "7520", "jne", "0x6f8a2c5c"),
    ("0x6f8a2c3c", "c74634ffffffff", "mov", "dword ptr [esi + 0x34], 0xffffffff"),
    ("0x6f8a2c43", "c74630ffffffff", "mov", "dword ptr [esi + 0x30], 0xffffffff"),
    ("0x6f8a2c4a", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a2c4d", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a2c54", "59", "pop", "ecx"),
    ("0x6f8a2c55", "5e", "pop", "esi"),
    ("0x6f8a2c56", "8be5", "mov", "esp, ebp"),
    ("0x6f8a2c58", "5d", "pop", "ebp"),
    ("0x6f8a2c59", "c20400", "ret", "4"),
    ("0x6f8a2c5c", "8b5110", "mov", "edx, dword ptr [ecx + 0x10]"),
    ("0x6f8a2c5f", "8b490c", "mov", "ecx, dword ptr [ecx + 0xc]"),
    ("0x6f8a2c62", "e8e94679ff", "call", "0x6f037350"),
    ("0x6f8a2c67", "85c0", "test", "eax, eax"),
    ("0x6f8a2c69", "7425", "je", "0x6f8a2c90"),
    ("0x6f8a2c6b", "33c9", "xor", "ecx, ecx"),
    ("0x6f8a2c6d", "81780c6c67612b", "cmp", "dword ptr [eax + 0xc], 0x2b61676c"),
    ("0x6f8a2c74", "0f94c1", "sete", "cl"),
    ("0x6f8a2c77", "33d2", "xor", "edx, edx"),
    ("0x6f8a2c79", "85c9", "test", "ecx, ecx"),
    ("0x6f8a2c7b", "0f45d0", "cmovne", "edx, eax"),
    ("0x6f8a2c7e", "85d2", "test", "edx, edx"),
    ("0x6f8a2c80", "740e", "je", "0x6f8a2c90"),
    ("0x6f8a2c82", "8b4214", "mov", "eax, dword ptr [edx + 0x14]"),
    ("0x6f8a2c85", "894630", "mov", "dword ptr [esi + 0x30], eax"),
    ("0x6f8a2c88", "8b4218", "mov", "eax, dword ptr [edx + 0x18]"),
    ("0x6f8a2c8b", "894634", "mov", "dword ptr [esi + 0x34], eax"),
    ("0x6f8a2c8e", "eb0e", "jmp", "0x6f8a2c9e"),
    ("0x6f8a2c90", "c74634ffffffff", "mov", "dword ptr [esi + 0x34], 0xffffffff"),
    ("0x6f8a2c97", "c74630ffffffff", "mov", "dword ptr [esi + 0x30], 0xffffffff"),
    ("0x6f8a2c9e", "c7464cffffffff", "mov", "dword ptr [esi + 0x4c], 0xffffffff"),
    ("0x6f8a2ca5", "c74648ffffffff", "mov", "dword ptr [esi + 0x48], 0xffffffff"),
    ("0x6f8a2cac", "8b4640", "mov", "eax, dword ptr [esi + 0x40]"),
    ("0x6f8a2caf", "23463c", "and", "eax, dword ptr [esi + 0x3c]"),
    ("0x6f8a2cb2", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8a2cb5", "7504", "jne", "0x6f8a2cbb"),
    ("0x6f8a2cb7", "33c0", "xor", "eax, eax"),
    ("0x6f8a2cb9", "eb08", "jmp", "0x6f8a2cc3"),
    ("0x6f8a2cbb", "8d4e3c", "lea", "ecx, [esi + 0x3c]"),
    ("0x6f8a2cbe", "e88d147aff", "call", "0x6f044150"),
    ("0x6f8a2cc3", "50", "push", "eax"),
    ("0x6f8a2cc4", "8d4d08", "lea", "ecx, [ebp + 8]"),
    ("0x6f8a2cc7", "e8e438ffff", "call", "0x6f8965b0"),
    ("0x6f8a2ccc", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a2ccf", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f8a2cd6", "85c9", "test", "ecx, ecx"),
    ("0x6f8a2cd8", "7416", "je", "0x6f8a2cf0"),
    ("0x6f8a2cda", "e881e8ffff", "call", "0x6f8a1560"),
    ("0x6f8a2cdf", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8a2ce2", "c74640ffffffff", "mov", "dword ptr [esi + 0x40], 0xffffffff"),
    ("0x6f8a2ce9", "c7463cffffffff", "mov", "dword ptr [esi + 0x3c], 0xffffffff"),
    ("0x6f8a2cf0", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8a2cf7", "85c9", "test", "ecx, ecx"),
    ("0x6f8a2cf9", "7409", "je", "0x6f8a2d04"),
    ("0x6f8a2cfb", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8a2cfe", "7504", "jne", "0x6f8a2d04"),
    ("0x6f8a2d00", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8a2d02", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8a2d04", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8a2d07", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8a2d0e", "59", "pop", "ecx"),
    ("0x6f8a2d0f", "5e", "pop", "esi"),
    ("0x6f8a2d10", "8be5", "mov", "esp, ebp"),
    ("0x6f8a2d12", "5d", "pop", "ebp"),
    ("0x6f8a2d13", "c20400", "ret", "4"),
]

S4_SEQ = [
    ("0x6f675d60", "55", "push", "ebp"),
    ("0x6f675d61", "8bec", "mov", "ebp, esp"),
    ("0x6f675d63", "6aff", "push", "-1"),
    ("0x6f675d65", "6818ad926f", "push", "0x6f92ad18"),
    ("0x6f675d6a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f675d70", "50", "push", "eax"),
    ("0x6f675d71", "83ec10", "sub", "esp, 0x10"),
    ("0x6f675d74", "53", "push", "ebx"),
    ("0x6f675d75", "56", "push", "esi"),
    ("0x6f675d76", "57", "push", "edi"),
    ("0x6f675d77", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f675d7c", "33c5", "xor", "eax, ebp"),
    ("0x6f675d7e", "50", "push", "eax"),
    ("0x6f675d7f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f675d82", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f675d88", "8bf1", "mov", "esi, ecx"),
    ("0x6f675d8a", "f7465c00010000", "test", "dword ptr [esi + 0x5c], 0x100"),
    ("0x6f675d91", "0f85da000000", "jne", "0x6f675e71"),
    ("0x6f675d97", "81beb4010000f4010000", "cmp", "dword ptr [esi + 0x1b4], 0x1f4"),
    ("0x6f675da1", "0f8fca000000", "jg", "0x6f675e71"),
    ("0x6f675da7", "8b86a8010000", "mov", "eax, dword ptr [esi + 0x1a8]"),
    ("0x6f675dad", "2386ac010000", "and", "eax, dword ptr [esi + 0x1ac]"),
    ("0x6f675db3", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f675db6", "83f8ff", "cmp", "eax, -1"),
    ("0x6f675db9", "7417", "je", "0x6f675dd2"),
    ("0x6f675dbb", "8d8ea8010000", "lea", "ecx, [esi + 0x1a8]"),
    ("0x6f675dc1", "e88ae39cff", "call", "0x6f044150"),
    ("0x6f675dc6", "85c0", "test", "eax, eax"),
    ("0x6f675dc8", "7408", "je", "0x6f675dd2"),
    ("0x6f675dca", "57", "push", "edi"),
    ("0x6f675dcb", "8bc8", "mov", "ecx, eax"),
    ("0x6f675dcd", "e83e560000", "call", "0x6f67b410"),
    ("0x6f675dd2", "57", "push", "edi"),
    ("0x6f675dd3", "8d8ea8010000", "lea", "ecx, [esi + 0x1a8]"),
    ("0x6f675dd9", "e8a208b9ff", "call", "0x6f206680"),
    ("0x6f675dde", "8b86a0010000", "mov", "eax, dword ptr [esi + 0x1a0]"),
    ("0x6f675de4", "23869c010000", "and", "eax, dword ptr [esi + 0x19c]"),
    ("0x6f675dea", "83f8ff", "cmp", "eax, -1"),
    ("0x6f675ded", "740f", "je", "0x6f675dfe"),
    ("0x6f675def", "8d8e9c010000", "lea", "ecx, [esi + 0x19c]"),
    ("0x6f675df5", "e856e39cff", "call", "0x6f044150"),
    ("0x6f675dfa", "85c0", "test", "eax, eax"),
    ("0x6f675dfc", "750c", "jne", "0x6f675e0a"),
    ("0x6f675dfe", "57", "push", "edi"),
    ("0x6f675dff", "8d8e9c010000", "lea", "ecx, [esi + 0x19c]"),
    ("0x6f675e05", "e87608b9ff", "call", "0x6f206680"),
    ("0x6f675e0a", "ff86b4010000", "inc", "dword ptr [esi + 0x1b4]"),
    ("0x6f675e10", "8d8e74010000", "lea", "ecx, [esi + 0x174]"),
    ("0x6f675e16", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f675e19", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f675e1b", "83f8ff", "cmp", "eax, -1"),
    ("0x6f675e1e", "7447", "je", "0x6f675e67"),
    ("0x6f675e20", "e82be39cff", "call", "0x6f044150"),
    ("0x6f675e25", "85c0", "test", "eax, eax"),
    ("0x6f675e27", "743e", "je", "0x6f675e67"),
    ("0x6f675e29", "c745e800000000", "mov", "dword ptr [ebp - 0x18], 0"),
    ("0x6f675e30", "c745e46021956f", "mov", "dword ptr [ebp - 0x1c], 0x6f952160"),
    ("0x6f675e37", "c745eca5020d00", "mov", "dword ptr [ebp - 0x14], 0xd02a5"),
    ("0x6f675e3e", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f675e40", "8d4de4", "lea", "ecx, [ebp - 0x1c]"),
    ("0x6f675e43", "51", "push", "ecx"),
    ("0x6f675e44", "8bce", "mov", "ecx, esi"),
    ("0x6f675e46", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f675e4d", "897df0", "mov", "dword ptr [ebp - 0x10], edi"),
    ("0x6f675e50", "ff5010", "call", "dword ptr [eax + 0x10]"),
    ("0x6f675e53", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f675e56", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f675e5d", "59", "pop", "ecx"),
    ("0x6f675e5e", "5f", "pop", "edi"),
    ("0x6f675e5f", "5e", "pop", "esi"),
    ("0x6f675e60", "5b", "pop", "ebx"),
    ("0x6f675e61", "8be5", "mov", "esp, ebp"),
    ("0x6f675e63", "5d", "pop", "ebp"),
    ("0x6f675e64", "c20400", "ret", "4"),
    ("0x6f675e67", "6a01", "push", "1"),
    ("0x6f675e69", "57", "push", "edi"),
    ("0x6f675e6a", "8bce", "mov", "ecx, esi"),
    ("0x6f675e6c", "e83f76feff", "call", "0x6f65d4b0"),
    ("0x6f675e71", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f675e74", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f675e7b", "59", "pop", "ecx"),
    ("0x6f675e7c", "5f", "pop", "edi"),
    ("0x6f675e7d", "5e", "pop", "esi"),
    ("0x6f675e7e", "5b", "pop", "ebx"),
    ("0x6f675e7f", "8be5", "mov", "esp, ebp"),
    ("0x6f675e81", "5d", "pop", "ebp"),
    ("0x6f675e82", "c20400", "ret", "4"),
]

S5_SEQ = [
    ("0x6f40ebd0", "55", "push", "ebp"),
    ("0x6f40ebd1", "8bec", "mov", "ebp, esp"),
    ("0x6f40ebd3", "51", "push", "ecx"),
    ("0x6f40ebd4", "53", "push", "ebx"),
    ("0x6f40ebd5", "8b5d08", "mov", "ebx, dword ptr [ebp + 8]"),
    ("0x6f40ebd8", "8bc1", "mov", "eax, ecx"),
    ("0x6f40ebda", "56", "push", "esi"),
    ("0x6f40ebdb", "57", "push", "edi"),
    ("0x6f40ebdc", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f40ebdf", "33ff", "xor", "edi, edi"),
    ("0x6f40ebe1", "8db0c4000000", "lea", "esi, [eax + 0xc4]"),
    ("0x6f40ebe7", "8b4604", "mov", "eax, dword ptr [esi + 4]"),
    ("0x6f40ebea", "2306", "and", "eax, dword ptr [esi]"),
    ("0x6f40ebec", "83f8ff", "cmp", "eax, -1"),
    ("0x6f40ebef", "740f", "je", "0x6f40ec00"),
    ("0x6f40ebf1", "8bce", "mov", "ecx, esi"),
    ("0x6f40ebf3", "e85855c3ff", "call", "0x6f044150"),
    ("0x6f40ebf8", "85c0", "test", "eax, eax"),
    ("0x6f40ebfa", "7404", "je", "0x6f40ec00"),
    ("0x6f40ebfc", "3bc3", "cmp", "eax, ebx"),
    ("0x6f40ebfe", "7412", "je", "0x6f40ec12"),
    ("0x6f40ec00", "47", "inc", "edi"),
    ("0x6f40ec01", "83c60c", "add", "esi, 0xc"),
    ("0x6f40ec04", "83ff07", "cmp", "edi, 7"),
    ("0x6f40ec07", "7cde", "jl", "0x6f40ebe7"),
    ("0x6f40ec09", "5f", "pop", "edi"),
    ("0x6f40ec0a", "5e", "pop", "esi"),
    ("0x6f40ec0b", "5b", "pop", "ebx"),
    ("0x6f40ec0c", "8be5", "mov", "esp, ebp"),
    ("0x6f40ec0e", "5d", "pop", "ebp"),
    ("0x6f40ec0f", "c20400", "ret", "4"),
    ("0x6f40ec12", "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"),
    ("0x6f40ec15", "6a00", "push", "0"),
    ("0x6f40ec17", "6a00", "push", "0"),
    ("0x6f40ec19", "57", "push", "edi"),
    ("0x6f40ec1a", "e8c1ebfcff", "call", "0x6f3dd7e0"),
    ("0x6f40ec1f", "5f", "pop", "edi"),
    ("0x6f40ec20", "5e", "pop", "esi"),
    ("0x6f40ec21", "5b", "pop", "ebx"),
    ("0x6f40ec22", "8be5", "mov", "esp, ebp"),
    ("0x6f40ec24", "5d", "pop", "ebp"),
    ("0x6f40ec25", "c20400", "ret", "4"),
]

S6_SEQ = [
    ("0x6f941e10", "8b542408", "mov", "edx, dword ptr [esp + 8]"),
    ("0x6f941e14", "8d420c", "lea", "eax, [edx + 0xc]"),
    ("0x6f941e17", "8b4ab0", "mov", "ecx, dword ptr [edx - 0x50]"),
    ("0x6f941e1a", "33c8", "xor", "ecx, eax"),
    ("0x6f941e1c", "e804f3e2ff", "call", "0x6f771125"),
    ("0x6f941e21", "8b4afc", "mov", "ecx, dword ptr [edx - 4]"),
    ("0x6f941e24", "33c8", "xor", "ecx, eax"),
    ("0x6f941e26", "e8faf2e2ff", "call", "0x6f771125"),
    ("0x6f941e2b", "b86840b56f", "mov", "eax, 0x6fb54068"),
    ("0x6f941e30", "e9fff3e2ff", "jmp", "0x6f771234"),
]

S7_SEQ = [
    ("0x6f941ec8", "8b542408", "mov", "edx, dword ptr [esp + 8]"),
    ("0x6f941ecc", "8d420c", "lea", "eax, [edx + 0xc]"),
    ("0x6f941ecf", "8b4af0", "mov", "ecx, dword ptr [edx - 0x10]"),
    ("0x6f941ed2", "33c8", "xor", "ecx, eax"),
    ("0x6f941ed4", "e84cf2e2ff", "call", "0x6f771125"),
    ("0x6f941ed9", "b85443b56f", "mov", "eax, 0x6fb54354"),
    ("0x6f941ede", "e951f3e2ff", "jmp", "0x6f771234"),
]

S7b_SEQ = [
    ("0x6f941ef0", "8b542408", "mov", "edx, dword ptr [esp + 8]"),
    ("0x6f941ef4", "8d420c", "lea", "eax, [edx + 0xc]"),
    ("0x6f941ef7", "8b4ae8", "mov", "ecx, dword ptr [edx - 0x18]"),
    ("0x6f941efa", "33c8", "xor", "ecx, eax"),
    ("0x6f941efc", "e824f2e2ff", "call", "0x6f771125"),
    ("0x6f941f01", "b8a045b56f", "mov", "eax, 0x6fb545a0"),
    ("0x6f941f06", "e929f3e2ff", "jmp", "0x6f771234"),
]

S8a_SEQ = [
    ("0x6f8aa730", "55", "push", "ebp"),
    ("0x6f8aa731", "8bec", "mov", "ebp, esp"),
    ("0x6f8aa733", "6aff", "push", "-1"),
    ("0x6f8aa735", "687824946f", "push", "0x6f942478"),
    ("0x6f8aa73a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8aa740", "50", "push", "eax"),
    ("0x6f8aa741", "83ec18", "sub", "esp, 0x18"),
    ("0x6f8aa744", "53", "push", "ebx"),
    ("0x6f8aa745", "56", "push", "esi"),
    ("0x6f8aa746", "57", "push", "edi"),
    ("0x6f8aa747", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8aa74c", "33c5", "xor", "eax, ebp"),
    ("0x6f8aa74e", "50", "push", "eax"),
    ("0x6f8aa74f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8aa752", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8aa758", "8bf9", "mov", "edi, ecx"),
    ("0x6f8aa75a", "897de8", "mov", "dword ptr [ebp - 0x18], edi"),
    ("0x6f8aa75d", "837d0800", "cmp", "dword ptr [ebp + 8], 0"),
    ("0x6f8aa761", "0f8405020000", "je", "0x6f8aa96c"),
    ("0x6f8aa767", "8b870c020000", "mov", "eax, dword ptr [edi + 0x20c]"),
    ("0x6f8aa76d", "8db708020000", "lea", "esi, [edi + 0x208]"),
    ("0x6f8aa773", "2306", "and", "eax, dword ptr [esi]"),
    ("0x6f8aa775", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8aa778", "7504", "jne", "0x6f8aa77e"),
    ("0x6f8aa77a", "33c0", "xor", "eax, eax"),
    ("0x6f8aa77c", "eb07", "jmp", "0x6f8aa785"),
    ("0x6f8aa77e", "8bce", "mov", "ecx, esi"),
    ("0x6f8aa780", "e8cb9979ff", "call", "0x6f044150"),
    ("0x6f8aa785", "50", "push", "eax"),
    ("0x6f8aa786", "8bcf", "mov", "ecx, edi"),
    ("0x6f8aa788", "e8e3a8ffff", "call", "0x6f8a5070"),
    ("0x6f8aa78d", "85c0", "test", "eax, eax"),
    ("0x6f8aa78f", "7418", "je", "0x6f8aa7a9"),
    ("0x6f8aa791", "8b4604", "mov", "eax, dword ptr [esi + 4]"),
    ("0x6f8aa794", "2306", "and", "eax, dword ptr [esi]"),
    ("0x6f8aa796", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8aa799", "740e", "je", "0x6f8aa7a9"),
    ("0x6f8aa79b", "8bce", "mov", "ecx, esi"),
    ("0x6f8aa79d", "e8ae9979ff", "call", "0x6f044150"),
    ("0x6f8aa7a2", "8bf0", "mov", "esi, eax"),
    ("0x6f8aa7a4", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f8aa7a7", "eb05", "jmp", "0x6f8aa7ae"),
    ("0x6f8aa7a9", "33f6", "xor", "esi, esi"),
    ("0x6f8aa7ab", "8975ec", "mov", "dword ptr [ebp - 0x14], esi"),
    ("0x6f8aa7ae", "8b87b0000000", "mov", "eax, dword ptr [edi + 0xb0]"),
    ("0x6f8aa7b4", "8d8fac000000", "lea", "ecx, [edi + 0xac]"),
    ("0x6f8aa7ba", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8aa7bc", "33db", "xor", "ebx, ebx"),
    ("0x6f8aa7be", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8aa7c1", "7504", "jne", "0x6f8aa7c7"),
    ("0x6f8aa7c3", "33c0", "xor", "eax, eax"),
    ("0x6f8aa7c5", "eb05", "jmp", "0x6f8aa7cc"),
    ("0x6f8aa7c7", "e8849979ff", "call", "0x6f044150"),
    ("0x6f8aa7cc", "50", "push", "eax"),
    ("0x6f8aa7cd", "8d4df0", "lea", "ecx, [ebp - 0x10]"),
    ("0x6f8aa7d0", "e82bd0ceff", "call", "0x6f597800"),
    ("0x6f8aa7d5", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8aa7d8", "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"),
    ("0x6f8aa7df", "85c9", "test", "ecx, ecx"),
    ("0x6f8aa7e1", "0f8471010000", "je", "0x6f8aa958"),
    ("0x6f8aa7e7", "e8f4e278ff", "call", "0x6f038ae0"),
    ("0x6f8aa7ec", "8bf8", "mov", "edi, eax"),
    ("0x6f8aa7ee", "85ff", "test", "edi, edi"),
    ("0x6f8aa7f0", "0f845f010000", "je", "0x6f8aa955"),
    ("0x6f8aa7f6", "8b4730", "mov", "eax, dword ptr [edi + 0x30]"),
    ("0x6f8aa7f9", "c1e818", "shr", "eax, 0x18"),
    ("0x6f8aa7fc", "83c0bf", "add", "eax, -0x41"),
    ("0x6f8aa7ff", "83f819", "cmp", "eax, 0x19"),
    ("0x6f8aa802", "770d", "ja", "0x6f8aa811"),
    ("0x6f8aa804", "f7475c00000040", "test", "dword ptr [edi + 0x5c], 0x40000000"),
    ("0x6f8aa80b", "0f84ad000000", "je", "0x6f8aa8be"),
    ("0x6f8aa811", "f7475c00000040", "test", "dword ptr [edi + 0x5c], 0x40000000"),
    ("0x6f8aa818", "0f85a0000000", "jne", "0x6f8aa8be"),
    ("0x6f8aa81e", "6a01", "push", "1"),
    ("0x6f8aa820", "6a01", "push", "1"),
    ("0x6f8aa822", "6a00", "push", "0"),
    ("0x6f8aa824", "6a01", "push", "1"),
    ("0x6f8aa826", "68464c5442", "push", "0x42544c46"),
    ("0x6f8aa82b", "8bcf", "mov", "ecx, edi"),
    ("0x6f8aa82d", "e80e4cbcff", "call", "0x6f46f440"),
    ("0x6f8aa832", "85c0", "test", "eax, eax"),
    ("0x6f8aa834", "0f8584000000", "jne", "0x6f8aa8be"),
    ("0x6f8aa83a", "8d45e4", "lea", "eax, [ebp - 0x1c]"),
    ("0x6f8aa83d", "8bcf", "mov", "ecx, edi"),
    ("0x6f8aa83f", "50", "push", "eax"),
    ("0x6f8aa840", "e8abe7aeff", "call", "0x6f398ff0"),
    ("0x6f8aa845", "f30f1000", "movss", "xmm0, dword ptr [eax]"),
    ("0x6f8aa849", "0f2f05ec93b56f", "comiss", "xmm0, dword ptr [0x6fb593ec]"),
    ("0x6f8aa850", "776c", "ja", "0x6f8aa8be"),
    ("0x6f8aa852", "85f6", "test", "esi, esi"),
    ("0x6f8aa854", "7441", "je", "0x6f8aa897"),
    ("0x6f8aa856", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f8aa859", "57", "push", "edi"),
    ("0x6f8aa85a", "e8c1fcffff", "call", "0x6f8aa520"),
    ("0x6f8aa85f", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8aa862", "57", "push", "edi"),
    ("0x6f8aa863", "e8189dffff", "call", "0x6f8a4580"),
    ("0x6f8aa868", "8b45e8", "mov", "eax, dword ptr [ebp - 0x18]"),
    ("0x6f8aa86b", "b912000d00", "mov", "ecx, 0xd0012"),
    ("0x6f8aa870", "6a01", "push", "1"),
    ("0x6f8aa872", "6a01", "push", "1"),
    ("0x6f8aa874", "6a00", "push", "0"),
    ("0x6f8aa876", "8b5068", "mov", "edx, dword ptr [eax + 0x68]"),
    ("0x6f8aa879", "6a00", "push", "0"),
    ("0x6f8aa87b", "68d481bb6f", "push", "0x6fbb81d4"),
    ("0x6f8aa880", "68d481bb6f", "push", "0x6fbb81d4"),
    ("0x6f8aa885", "56", "push", "esi"),
    ("0x6f8aa886", "6a00", "push", "0"),
    ("0x6f8aa888", "e8b33dddff", "call", "0x6f67e640"),
    ("0x6f8aa88d", "50", "push", "eax"),
    ("0x6f8aa88e", "8bcf", "mov", "ecx, edi"),
    ("0x6f8aa890", "e85b83dbff", "call", "0x6f662bf0"),
    ("0x6f8aa895", "eb27", "jmp", "0x6f8aa8be"),
    ("0x6f8aa897", "85db", "test", "ebx, ebx"),
    ("0x6f8aa899", "7421", "je", "0x6f8aa8bc"),
    ("0x6f8aa89b", "8d45e0", "lea", "eax, [ebp - 0x20]"),
    ("0x6f8aa89e", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8aa8a0", "50", "push", "eax"),
    ("0x6f8aa8a1", "e84ae7aeff", "call", "0x6f398ff0"),
    ("0x6f8aa8a6", "8bf0", "mov", "esi, eax"),
    ("0x6f8aa8a8", "8bcf", "mov", "ecx, edi"),
    ("0x6f8aa8aa", "8d45dc", "lea", "eax, [ebp - 0x24]"),
    ("0x6f8aa8ad", "50", "push", "eax"),
    ("0x6f8aa8ae", "e83de7aeff", "call", "0x6f398ff0"),
    ("0x6f8aa8b3", "f30f1006", "movss", "xmm0, dword ptr [esi]"),
    ("0x6f8aa8b7", "0f2f00", "comiss", "xmm0, dword ptr [eax]"),
    ("0x6f8aa8ba", "7602", "jbe", "0x6f8aa8be"),
    ("0x6f8aa8bc", "8bdf", "mov", "ebx, edi"),
    ("0x6f8aa8be", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8aa8c1", "8b4128", "mov", "eax, dword ptr [ecx + 0x28]"),
    ("0x6f8aa8c4", "234124", "and", "eax, dword ptr [ecx + 0x24]"),
    ("0x6f8aa8c7", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8aa8ca", "7504", "jne", "0x6f8aa8d0"),
    ("0x6f8aa8cc", "33ff", "xor", "edi, edi"),
    ("0x6f8aa8ce", "eb33", "jmp", "0x6f8aa903"),
    ("0x6f8aa8d0", "8d4924", "lea", "ecx, [ecx + 0x24]"),
    ("0x6f8aa8d3", "e8789879ff", "call", "0x6f044150"),
    ("0x6f8aa8d8", "8bf8", "mov", "edi, eax"),
    ("0x6f8aa8da", "85ff", "test", "edi, edi"),
    ("0x6f8aa8dc", "7422", "je", "0x6f8aa900"),
    ("0x6f8aa8de", "e8edccdbff", "call", "0x6f6675d0"),
    ("0x6f8aa8e3", "8b17", "mov", "edx, dword ptr [edi]"),
    ("0x6f8aa8e5", "8bcf", "mov", "ecx, edi"),
    ("0x6f8aa8e7", "8bf0", "mov", "esi, eax"),
    ("0x6f8aa8e9", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8aa8ec", "8bd6", "mov", "edx, esi"),
    ("0x6f8aa8ee", "8bc8", "mov", "ecx, eax"),
    ("0x6f8aa8f0", "e8fb5278ff", "call", "0x6f02fbf0"),
    ("0x6f8aa8f5", "85c0", "test", "eax, eax"),
    ("0x6f8aa8f7", "7407", "je", "0x6f8aa900"),
    ("0x6f8aa8f9", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8aa8fc", "8bf7", "mov", "esi, edi"),
    ("0x6f8aa8fe", "eb05", "jmp", "0x6f8aa905"),
    ("0x6f8aa900", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8aa903", "33f6", "xor", "esi, esi"),
    ("0x6f8aa905", "3bce", "cmp", "ecx, esi"),
    ("0x6f8aa907", "741d", "je", "0x6f8aa926"),
    ("0x6f8aa909", "85c9", "test", "ecx, ecx"),
    ("0x6f8aa90b", "7409", "je", "0x6f8aa916"),
    ("0x6f8aa90d", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8aa910", "7504", "jne", "0x6f8aa916"),
    ("0x6f8aa912", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8aa914", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8aa916", "85f6", "test", "esi, esi"),
    ("0x6f8aa918", "7407", "je", "0x6f8aa921"),
    ("0x6f8aa91a", "85ff", "test", "edi, edi"),
    ("0x6f8aa91c", "7403", "je", "0x6f8aa921"),
    ("0x6f8aa91e", "ff4704", "inc", "dword ptr [edi + 4]"),
    ("0x6f8aa921", "8bce", "mov", "ecx, esi"),
    ("0x6f8aa923", "894df0", "mov", "dword ptr [ebp - 0x10], ecx"),
    ("0x6f8aa926", "85c9", "test", "ecx, ecx"),
    ("0x6f8aa928", "7415", "je", "0x6f8aa93f"),
    ("0x6f8aa92a", "e8b1e178ff", "call", "0x6f038ae0"),
    ("0x6f8aa92f", "8b75ec", "mov", "esi, dword ptr [ebp - 0x14]"),
    ("0x6f8aa932", "8bf8", "mov", "edi, eax"),
    ("0x6f8aa934", "85ff", "test", "edi, edi"),
    ("0x6f8aa936", "0f85bafeffff", "jne", "0x6f8aa7f6"),
    ("0x6f8aa93c", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8aa93f", "85db", "test", "ebx, ebx"),
    ("0x6f8aa941", "7415", "je", "0x6f8aa958"),
    ("0x6f8aa943", "8b4de8", "mov", "ecx, dword ptr [ebp - 0x18]"),
    ("0x6f8aa946", "53", "push", "ebx"),
    ("0x6f8aa947", "e8d4fbffff", "call", "0x6f8aa520"),
    ("0x6f8aa94c", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8aa94f", "53", "push", "ebx"),
    ("0x6f8aa950", "e82b9cffff", "call", "0x6f8a4580"),
    ("0x6f8aa955", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f8aa958", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8aa95f", "85c9", "test", "ecx, ecx"),
    ("0x6f8aa961", "7409", "je", "0x6f8aa96c"),
    ("0x6f8aa963", "ff4904", "dec", "dword ptr [ecx + 4]"),
    ("0x6f8aa966", "7504", "jne", "0x6f8aa96c"),
    ("0x6f8aa968", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("0x6f8aa96a", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8aa96c", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8aa96f", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8aa976", "59", "pop", "ecx"),
    ("0x6f8aa977", "5f", "pop", "edi"),
    ("0x6f8aa978", "5e", "pop", "esi"),
    ("0x6f8aa979", "5b", "pop", "ebx"),
    ("0x6f8aa97a", "8be5", "mov", "esp, ebp"),
    ("0x6f8aa97c", "5d", "pop", "ebp"),
    ("0x6f8aa97d", "c20400", "ret", "4"),
]

S8b_SEQ = [
    ("0x6f8aa980", "55", "push", "ebp"),
    ("0x6f8aa981", "8bec", "mov", "ebp, esp"),
    ("0x6f8aa983", "6aff", "push", "-1"),
    ("0x6f8aa985", "68b024946f", "push", "0x6f9424b0"),
    ("0x6f8aa98a", "64a100000000", "mov", "eax, dword ptr fs:[0]"),
    ("0x6f8aa990", "50", "push", "eax"),
    ("0x6f8aa991", "83ec08", "sub", "esp, 8"),
    ("0x6f8aa994", "53", "push", "ebx"),
    ("0x6f8aa995", "56", "push", "esi"),
    ("0x6f8aa996", "57", "push", "edi"),
    ("0x6f8aa997", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f8aa99c", "33c5", "xor", "eax, ebp"),
    ("0x6f8aa99e", "50", "push", "eax"),
    ("0x6f8aa99f", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("0x6f8aa9a2", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f8aa9a8", "8bc1", "mov", "eax, ecx"),
    ("0x6f8aa9aa", "8945ec", "mov", "dword ptr [ebp - 0x14], eax"),
    ("0x6f8aa9ad", "8d88ac000000", "lea", "ecx, [eax + 0xac]"),
    ("0x6f8aa9b3", "8b4104", "mov", "eax, dword ptr [ecx + 4]"),
    ("0x6f8aa9b6", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8aa9b8", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8aa9bb", "7504", "jne", "0x6f8aa9c1"),
    ("0x6f8aa9bd", "33db", "xor", "ebx, ebx"),
    ("0x6f8aa9bf", "eb07", "jmp", "0x6f8aa9c8"),
    ("0x6f8aa9c1", "e88a9779ff", "call", "0x6f044150"),
    ("0x6f8aa9c6", "8bd8", "mov", "ebx, eax"),
    ("0x6f8aa9c8", "33f6", "xor", "esi, esi"),
    ("0x6f8aa9ca", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f8aa9cd", "8975fc", "mov", "dword ptr [ebp - 4], esi"),
    ("0x6f8aa9d0", "85db", "test", "ebx, ebx"),
    ("0x6f8aa9d2", "7423", "je", "0x6f8aa9f7"),
    ("0x6f8aa9d4", "e8f7cbdbff", "call", "0x6f6675d0"),
    ("0x6f8aa9d9", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f8aa9db", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8aa9dd", "8bf8", "mov", "edi, eax"),
    ("0x6f8aa9df", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8aa9e2", "8bd7", "mov", "edx, edi"),
    ("0x6f8aa9e4", "8bc8", "mov", "ecx, eax"),
    ("0x6f8aa9e6", "e8055278ff", "call", "0x6f02fbf0"),
    ("0x6f8aa9eb", "85c0", "test", "eax, eax"),
    ("0x6f8aa9ed", "7408", "je", "0x6f8aa9f7"),
    ("0x6f8aa9ef", "ff4304", "inc", "dword ptr [ebx + 4]"),
    ("0x6f8aa9f2", "8bf3", "mov", "esi, ebx"),
    ("0x6f8aa9f4", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f8aa9f7", "c745fc01000000", "mov", "dword ptr [ebp - 4], 1"),
    ("0x6f8aa9fe", "85f6", "test", "esi, esi"),
    ("0x6f8aaa00", "7474", "je", "0x6f8aaa76"),
    ("0x6f8aaa02", "8bce", "mov", "ecx, esi"),
    ("0x6f8aaa04", "e8d7e078ff", "call", "0x6f038ae0"),
    ("0x6f8aaa09", "8bf8", "mov", "edi, eax"),
    ("0x6f8aaa0b", "85ff", "test", "edi, edi"),
    ("0x6f8aaa0d", "7467", "je", "0x6f8aaa76"),
    ("0x6f8aaa0f", "90", "nop", ""),
    ("0x6f8aaa10", "8b8fe8010000", "mov", "ecx, dword ptr [edi + 0x1e8]"),
    ("0x6f8aaa16", "85c9", "test", "ecx, ecx"),
    ("0x6f8aaa18", "741b", "je", "0x6f8aaa35"),
    ("0x6f8aaa1a", "e8e1170000", "call", "0x6f8ac200"),
    ("0x6f8aaa1f", "85c0", "test", "eax, eax"),
    ("0x6f8aaa21", "7412", "je", "0x6f8aaa35"),
    ("0x6f8aaa23", "8b4dec", "mov", "ecx, dword ptr [ebp - 0x14]"),
    ("0x6f8aaa26", "57", "push", "edi"),
    ("0x6f8aaa27", "e8f4faffff", "call", "0x6f8aa520"),
    ("0x6f8aaa2c", "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"),
    ("0x6f8aaa2f", "57", "push", "edi"),
    ("0x6f8aaa30", "e84b9bffff", "call", "0x6f8a4580"),
    ("0x6f8aaa35", "8b4628", "mov", "eax, dword ptr [esi + 0x28]"),
    ("0x6f8aaa38", "8d4e24", "lea", "ecx, [esi + 0x24]"),
    ("0x6f8aaa3b", "2301", "and", "eax, dword ptr [ecx]"),
    ("0x6f8aaa3d", "83f8ff", "cmp", "eax, -1"),
    ("0x6f8aaa40", "755e", "jne", "0x6f8aaaa0"),
    ("0x6f8aaa42", "33db", "xor", "ebx, ebx"),
    ("0x6f8aaa44", "33ff", "xor", "edi, edi"),
    ("0x6f8aaa46", "3bf7", "cmp", "esi, edi"),
    ("0x6f8aaa48", "741b", "je", "0x6f8aaa65"),
    ("0x6f8aaa4a", "ff4e04", "dec", "dword ptr [esi + 4]"),
    ("0x6f8aaa4d", "7506", "jne", "0x6f8aaa55"),
    ("0x6f8aaa4f", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f8aaa51", "8bce", "mov", "ecx, esi"),
    ("0x6f8aaa53", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8aaa55", "85ff", "test", "edi, edi"),
    ("0x6f8aaa57", "7407", "je", "0x6f8aaa60"),
    ("0x6f8aaa59", "85db", "test", "ebx, ebx"),
    ("0x6f8aaa5b", "7403", "je", "0x6f8aaa60"),
    ("0x6f8aaa5d", "ff4304", "inc", "dword ptr [ebx + 4]"),
    ("0x6f8aaa60", "8bf7", "mov", "esi, edi"),
    ("0x6f8aaa62", "8975f0", "mov", "dword ptr [ebp - 0x10], esi"),
    ("0x6f8aaa65", "85f6", "test", "esi, esi"),
    ("0x6f8aaa67", "740d", "je", "0x6f8aaa76"),
    ("0x6f8aaa69", "8bce", "mov", "ecx, esi"),
    ("0x6f8aaa6b", "e870e078ff", "call", "0x6f038ae0"),
    ("0x6f8aaa70", "8bf8", "mov", "edi, eax"),
    ("0x6f8aaa72", "85ff", "test", "edi, edi"),
    ("0x6f8aaa74", "759a", "jne", "0x6f8aaa10"),
    ("0x6f8aaa76", "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f8aaa7d", "85f6", "test", "esi, esi"),
    ("0x6f8aaa7f", "740b", "je", "0x6f8aaa8c"),
    ("0x6f8aaa81", "ff4e04", "dec", "dword ptr [esi + 4]"),
    ("0x6f8aaa84", "7506", "jne", "0x6f8aaa8c"),
    ("0x6f8aaa86", "8b06", "mov", "eax, dword ptr [esi]"),
    ("0x6f8aaa88", "8bce", "mov", "ecx, esi"),
    ("0x6f8aaa8a", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8aaa8c", "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"),
    ("0x6f8aaa8f", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f8aaa96", "59", "pop", "ecx"),
    ("0x6f8aaa97", "5f", "pop", "edi"),
    ("0x6f8aaa98", "5e", "pop", "esi"),
    ("0x6f8aaa99", "5b", "pop", "ebx"),
    ("0x6f8aaa9a", "8be5", "mov", "esp, ebp"),
    ("0x6f8aaa9c", "5d", "pop", "ebp"),
    ("0x6f8aaa9d", "c20400", "ret", "4"),
    ("0x6f8aaaa0", "e8ab9679ff", "call", "0x6f044150"),
    ("0x6f8aaaa5", "8bd8", "mov", "ebx, eax"),
    ("0x6f8aaaa7", "85db", "test", "ebx, ebx"),
    ("0x6f8aaaa9", "7499", "je", "0x6f8aaa44"),
    ("0x6f8aaaab", "e820cbdbff", "call", "0x6f6675d0"),
    ("0x6f8aaab0", "8b13", "mov", "edx, dword ptr [ebx]"),
    ("0x6f8aaab2", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8aaab4", "8bf8", "mov", "edi, eax"),
    ("0x6f8aaab6", "ff521c", "call", "dword ptr [edx + 0x1c]"),
    ("0x6f8aaab9", "8bd7", "mov", "edx, edi"),
    ("0x6f8aaabb", "8bc8", "mov", "ecx, eax"),
    ("0x6f8aaabd", "e82e5178ff", "call", "0x6f02fbf0"),
    ("0x6f8aaac2", "85c0", "test", "eax, eax"),
    ("0x6f8aaac4", "0f847affffff", "je", "0x6f8aaa44"),
    ("0x6f8aaaca", "8bfb", "mov", "edi, ebx"),
    ("0x6f8aaacc", "e975ffffff", "jmp", "0x6f8aaa46"),
]

S8c_SEQ = [
    ("0x6f8aaae0", "55", "push", "ebp"),
    ("0x6f8aaae1", "8bec", "mov", "ebp, esp"),
    ("0x6f8aaae3", "53", "push", "ebx"),
    ("0x6f8aaae4", "56", "push", "esi"),
    ("0x6f8aaae5", "8bf1", "mov", "esi, ecx"),
    ("0x6f8aaae7", "8d4d08", "lea", "ecx, [ebp + 8]"),
    ("0x6f8aaaea", "8b86f8000000", "mov", "eax, dword ptr [esi + 0xf8]"),
    ("0x6f8aaaf0", "57", "push", "edi"),
    ("0x6f8aaaf1", "8dbef8000000", "lea", "edi, [esi + 0xf8]"),
    ("0x6f8aaaf7", "6a01", "push", "1"),
    ("0x6f8aaaf9", "51", "push", "ecx"),
    ("0x6f8aaafa", "8bcf", "mov", "ecx, edi"),
    ("0x6f8aaafc", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8aaafe", "8b8600010000", "mov", "eax, dword ptr [esi + 0x100]"),
    ("0x6f8aab04", "8d9e00010000", "lea", "ebx, [esi + 0x100]"),
    ("0x6f8aab0a", "6a01", "push", "1"),
    ("0x6f8aab0c", "8d4d0c", "lea", "ecx, [ebp + 0xc]"),
    ("0x6f8aab0f", "51", "push", "ecx"),
    ("0x6f8aab10", "8bcb", "mov", "ecx, ebx"),
    ("0x6f8aab12", "ff10", "call", "dword ptr [eax]"),
    ("0x6f8aab14", "837d1400", "cmp", "dword ptr [ebp + 0x14], 0"),
    ("0x6f8aab18", "c7860c010000ffffffff", "mov", "dword ptr [esi + 0x10c], 0xffffffff"),
    ("0x6f8aab22", "c78608010000ffffffff", "mov", "dword ptr [esi + 0x108], 0xffffffff"),
    ("0x6f8aab2c", "c78618010000ffffffff", "mov", "dword ptr [esi + 0x118], 0xffffffff"),
    ("0x6f8aab36", "c78614010000ffffffff", "mov", "dword ptr [esi + 0x114], 0xffffffff"),
    ("0x6f8aab40", "c78624010000ffffffff", "mov", "dword ptr [esi + 0x124], 0xffffffff"),
    ("0x6f8aab4a", "c78620010000ffffffff", "mov", "dword ptr [esi + 0x120], 0xffffffff"),
    ("0x6f8aab54", "7404", "je", "0x6f8aab5a"),
    ("0x6f8aab56", "834e6c02", "or", "dword ptr [esi + 0x6c], 2"),
    ("0x6f8aab5a", "53", "push", "ebx"),
    ("0x6f8aab5b", "57", "push", "edi"),
    ("0x6f8aab5c", "8bce", "mov", "ecx, esi"),
    ("0x6f8aab5e", "e87d120000", "call", "0x6f8abde0"),
    ("0x6f8aab63", "8bce", "mov", "ecx, esi"),
    ("0x6f8aab65", "e806caffff", "call", "0x6f8a7570"),
    ("0x6f8aab6a", "5f", "pop", "edi"),
    ("0x6f8aab6b", "5e", "pop", "esi"),
    ("0x6f8aab6c", "5b", "pop", "ebx"),
    ("0x6f8aab6d", "5d", "pop", "ebp"),
    ("0x6f8aab6e", "c21000", "ret", "0x10"),
]


BODIES = {
    "S2":  dict(start=0x6F8A4B00, end=0x6F8A4C6B, cnt=125, sha="63b2bd0cfec3373e8933b254fa30558d1f5b00b8ccffb172ae3a8eafa39e7de7", tail_cc=5),
    "S2b": dict(start=0x6F8A4C70, end=0x6F8A4D3A, cnt=76, sha="bf54ad5e4f567e61a9b8abf770a39fadcb1f052d6f718eb9b4265fb60658ad31", tail_cc=6),
    "S3":  dict(start=0x6F8A2C10, end=0x6F8A2D16, cnt=80, sha="6ac05853dbd58499abbddfb13d0ee38abb15870aa17691bcb2fd443f98913eeb", tail_cc=10),
    "S4":  dict(start=0x6F675D60, end=0x6F675E85, cnt=87, sha="d224ff97f7b021bcdc74fc52714a33c4322ea8e96f76fde94f02cd049d06deba", tail_cc=11),
    "S5":  dict(start=0x6F40EBD0, end=0x6F40EC28, cnt=42, sha="64486c988373616304110e74df65fee6340c904b67ecef0d42a203bab0b0d99e", tail_cc=8),
    "S6":  dict(start=0x6F941E10, end=0x6F941E35, cnt=10, sha="1652625cd2c3c9b92a9d26f152f6e6d2b9d8f5a15207455395e84650d501fe57", tail_cc=11),
    "S7":  dict(start=0x6F941EC8, end=0x6F941EE3, cnt=7, sha="652077ccff6c27b762395dac499a847c511611474506a09ff97b524269f2fd48", tail_cc=13),
    "S7b": dict(start=0x6F941EF0, end=0x6F941F0B, cnt=7, sha="f7fcf505c2ca23fd95e1a058cd21ebf538fea9e59638d0b1ac5e1405c97aa733", tail_cc=5),
    "S8a": dict(start=0x6F8AA730, end=0x6F8AA980, cnt=203, sha="4f21046da30a1d90c1fd5245f15c684e19020d6cb4929a13d4d721819a56f6d9", tail_cc=0),
    "S8b": dict(start=0x6F8AA980, end=0x6F8AAAD1, cnt=126, sha="f30727e80b353fa8c365e0ce372d3bad43e411b90dcb3870be286f4f6b505ebf", tail_cc=15),
    "S8c": dict(start=0x6F8AAAE0, end=0x6F8AAB71, cnt=40, sha="ac9ebe6377e4625c06741e9b6256d6236252e4a6628f8fcfcf5ebfae569737bc", tail_cc=15),
}

PROLOGUES = {
    "S2": b'U\x8b\xecj\xff',
    "S2b": b'U\x8b\xecj\xff',
    "S3": b'U\x8b\xec',
    "S4": b'U\x8b\xecj\xffh',
    "S5": b'U\x8b\xec',
    "S6": b'\x8bT$\x08',
    "S7": b'\x8bT$\x08',
    "S7b": b'\x8bT$\x08',
    "S8a": b'U\x8b\xec',
    "S8b": b'U\x8b\xecj\xff',
    "S8c": b'U\x8b\xecSV',
}

NEXT_AFTER_CC = {
    "S2": '558bec',
    "S2b": '8b81d0',
    "S3": 'c3cccc',
    "S4": '558bec',
    "S5": '558bec',
    "S6": '8b45f0',
    "S7": '8b5424',
    "S7b": '8d4df0',
    "S8a": '558bec',
    "S8b": '558bec',
    "S8c": '558bec',
}

for _k, _b in BODIES.items():
    _start, _end = _b["start"], _b["end"]
    _pro = PROLOGUES[_k]
    ck("%s.prologue" % _k, raw(_start, len(_pro)) == _pro,
       "read=%s expect=%s" % ((raw(_start, len(_pro)) or b"").hex(), _pro.hex()))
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
    _tail = _end
    _cc = 0
    while raw(_tail + _cc, 1) == b"\xcc":
        _cc += 1
    ck("%s.tail_cc" % _k, _cc == _b["tail_cc"], "read=%d expect=%d" % (_cc, _b["tail_cc"]))
    _nx = raw(_tail + _cc, len(bytes.fromhex(NEXT_AFTER_CC[_k])))
    ck("%s.next" % _k, _nx == bytes.fromhex(NEXT_AFTER_CC[_k]),
       "read=%s expect=%s" % ((_nx or b"").hex(), NEXT_AFTER_CC[_k]))


# ============ 关键站钉值 ============
S2_SEH_PUSH = "0x6f8a4b05"
S2_STATIONS = [('0x6f8a4b4d', 'mov', 'eax, dword ptr [esi + 0x6c]'), ('0x6f8a4b64', 'mov', 'dword ptr [esi + 0x6c], eax')]
S2B_SEH_PUSH = ('0x6f8a4c75', '0x6f941ef0')
S2B_E8 = [(1871332521, 'E8')]
S6_JMP_TARGET = 0x6F771234
S6_CALLS = [('0x6f941e1c', '0x6f771125'), ('0x6f941e26', '0x6f771125')]
S6_IMM = [('0x6f941e2b', 'eax, 0x6fb54068')]
S6_PUSH_FIELDS = ['0x6f8a4586']
S7_JMP_TARGET = 0x6F771234
S7_CALLS = [('0x6f941ed4', '0x6f771125')]
S7_IMM = [('0x6f941ed9', 'eax, 0x6fb54354')]
S7_PUSH_FIELDS = ['0x6f8a4b06']
S7B_JMP_TARGET = 0x6F771234
S7B_CALLS = [('0x6f941efc', '0x6f771125')]
S7B_IMM = [('0x6f941f01', 'eax, 0x6fb545a0')]
S7B_PUSH_FIELDS = ['0x6f8a4c76']
S8B_SEH_PUSH = ('0x6f8aa985', '0x6f9424b0')
S8_ENTRY_REFS = [(1871263958, 1871357744), (1871264182, 1871358336), (1871351731, 1871358688), (1871369015, 1871358688)]
S8_TAILS = {'aad1': 15, 'b71': 15, 'next': '558bec'}

# S2 SEH 帧 push 0x6f941ec8 站（CARRY8 既档 handler 面本刀体级坐实）
ck("S2.seh_push_station", any(t[0] == S2_SEH_PUSH and t[2] == "push" and t[3] == "0x6f941ec8" for t in eval("S2_SEQ")),
   S2_SEH_PUSH)
# S2 [esi+0x6c] 读改写对站（bit8=0x100 GroupTimedLife 开关·CARRY8 (丁) 既档语义·本刀体级站钉）
ck("S2.rmw_0x6c", [(t[0], t[2], t[3]) for t in eval("S2_SEQ") if "0x6c]" in t[3] and t[2] in ("mov", "or", "and")] == S2_STATIONS,
   repr(S2_STATIONS))

# S2b FUN_6f8a4c70 SEH push 0x6f941ef0 站＋E8 入口普查（勘正折叠带新体）
ck("S2b.seh_push", any(t[0] == S2B_SEH_PUSH[0] and t[3] == S2B_SEH_PUSH[1] for t in eval("S2b_SEQ")), repr(S2B_SEH_PUSH))
for _site, _kind in S2B_E8:
    _off = raw(_site, 5)
    _rel = struct.unpack_from("<i", _off, 1)[0]
    ck("S2b.entry_ref_%08X" % _site, _site + 5 + _rel == 0x6F8A4C70,
       "site=%s calc=%s" % (hex(_site), hex(_site + 5 + _rel)))

# S6/S7/S7b cookie-thunk 面定谳（call 0x6f771125 e0099 既档 cookie 钉 join＋imm32 装载＋尾 jmp＋push 站普查）
for _k, _calls, _imm, _jt, _pf in (("S6", S6_CALLS, S6_IMM, S6_JMP_TARGET, S6_PUSH_FIELDS),
                                    ("S7", S7_CALLS, S7_IMM, S7_JMP_TARGET, S7_PUSH_FIELDS),
                                    ("S7b", S7B_CALLS, S7B_IMM, S7B_JMP_TARGET, S7B_PUSH_FIELDS)):
    _seq = eval(_k + "_SEQ")
    _g_calls = [(t[0], t[3]) for t in _seq if t[2] == "call"]
    ck(_k + ".calls", _g_calls == _calls, repr(_g_calls))
    ck(_k + ".cookie_call_6f771125", any("0x6f771125" in c[1] for c in _g_calls), repr(_g_calls))
    _g_imm = [(t[0], t[3]) for t in _seq if t[2] == "mov" and t[3].startswith("eax, 0x6f")]
    ck(_k + ".imm_load", _g_imm == _imm, repr(_g_imm))
    _last = _seq[-1]
    ck(_k + ".tail_jmp", _last[2] == "jmp" and int(_last[3], 16) == _jt,
       "%s %s expect->%s" % (_last[2], _last[3], hex(_jt)))
    _tblob = DATA[TEXT[3]:TEXT[3] + min(TEXT_VSIZE, len(DATA) - TEXT[3])]
    _hits = []
    _i = 0
    # push 站普查按体自身入口地址（S6/S7/S7b 各自入口）
    _selfaddr = BODIES[_k]["start"]
    _i = 0
    while True:
        _i = _tblob.find(struct.pack("<I", _selfaddr), _i)
        if _i < 0:
            break
        _hits.append(TEXT_VA + _i)
        _i += 1
    ck(_k + ".push_fields", [hex(h) for h in _hits] == _pf, repr([hex(h) for h in _hits]))
ck("S6.stn_6f8a4585", "0x6f8a4586" in S6_PUSH_FIELDS, repr(S6_PUSH_FIELDS))

# S8 勘正三通道：独立入口引用＋cc 分隔＋站宿主重归属
for _site, _tgt in S8_ENTRY_REFS:
    _off = raw(_site, 5)
    _rel = struct.unpack_from("<i", _off, 1)[0]
    _calc = _site + 5 + _rel
    ck("S8.entry_ref_%08X" % _site, _calc == _tgt,
       "site=%s rel=%d calc=%s expect=%s" % (hex(_site), _rel, hex(_calc), hex(_tgt)))
_tops = {t for _, t in S8_ENTRY_REFS}
ck("S8.all_three_entries", 0x6F8AA730 in _tops and 0x6F8AA980 in _tops and 0x6F8AAAE0 in _tops,
   repr([hex(t) for t in sorted(_tops)]))
ck("S8.station_rehost_863", 0x6F8AA730 <= 0x6F8AA863 < 0x6F8AA980, "")
ck("S8.station_rehost_950", 0x6F8AA730 <= 0x6F8AA950 < 0x6F8AA980, "")
ck("S8.station_rehost_a30", 0x6F8AA980 <= 0x6F8AAA30 < 0x6F8AAAD1, "")
ck("S8.seamless_980", raw(0x6F8AA980, 3) == b"\x55\x8b\xec", (raw(0x6F8AA980, 3) or b"").hex())
ck("S8b.seh_push", any(t[0] == S8B_SEH_PUSH[0] and t[3] == S8B_SEH_PUSH[1] for t in eval("S8b_SEQ")), repr(S8B_SEH_PUSH))


# ============ 摘要（机器生成） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY9-EV 摘要（battle 台账 R542·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R541 沿留移交①③④⑤（[ai+0x6c] 宿主类 RTTI 定名＋四体 own-body＋SEH 双 thunk own-body＋FUN_6f8aa730 own-body/真界三函数勘正）")
    L.append("")
    L.append("== S1 ① [ai+0x6c] 宿主类＝CCaptainAI（RTTI COL→TD→名串机器走查） ==")
    L.append("  负探针：全图 .?AVCAi* 前缀=%d 处；.?AVCAiCaptain=%d；.?AVCAiPlayer=%d ＝ e0330 Group C 语义标签非 RTTI 类名" % (
        _neg[".?AVCAi"], _neg[".?AVCAiCaptain"], _neg[".?AVCAiPlayer"]))
    for _nm, _f in AI_FAMILY.items():
        L.append("  %-11s vt=%s COL=%s(sig0) TD=%s 名串=%s" % (_nm, hex(_f["vt"]), hex(_f["col"]), hex(_f["td"]), _f["name"]))
    L.append("  CCaptainAI slot86=0x6f8a7510 首指令 mov eax,[ecx+0x6c]（旗查询 getter·test 0x4000/test al,8）＝CCaptainAI 实例持有 +0x6c 旗域")
    L.append("  FUN_6f8a4b00 内 [esi+0x6c] 读改写对站 0x6f8a4b4d/0x6f8a4b64（bit8=0x100 GroupTimedLife 开关·CARRY8 (丁) 既档语义）＝ai 归 CCaptainAI")
    L.append("  对照：CThreadAI/CGuardPost/CCompAI 槽函数（共享基实现三站群 %s）亦读 +0x6c＝多类共享实现注记；+0x2d0 槽访问七类全零" % (SHARED_6C,))
    L.append("")
    for _k, _title in (
        ("S2", "FUN_6f8a4b00 own-body（R541 沿留③·真界勘正 [0x6f8a4b00,0x6f8a4c6b) 363B/125 条）"),
        ("S2b", "FUN_6f8a4c70 own-body 新登记（R541 570B 折叠带拆出·SEH handler 0x6f941ef0）"),
        ("S3", "FUN_6f8a2c10 own-body（262B/80 条·CARRY8 extent 复钉全转录）"),
        ("S4", "FUN_6f675d60 own-body（293B/87 条·CARRY8 extent 复钉全转录）"),
        ("S5", "FUN_6f40ebd0 own-body（extent 新钉·微体 0x6f675d50 callee）"),
        ("S6", "SEH cookie-thunk 0x6f941e10 own-body（6f8a4580 帧 handler·CARRY8 站级→体级）"),
        ("S7", "SEH cookie-thunk 0x6f941ec8 own-body（FUN_6f8a4b00 帧 handler·CARRY8 站级→体级）"),
        ("S7b", "SEH cookie-thunk 0x6f941ef0 own-body 新登记（FUN_6f8a4c70 帧 handler·第三枚）"),
        ("S8a", "FUN_6f8aa730 own-body（真界勘正 [0x6f8aa730,0x6f8aa980) 592B/203 条）"),
        ("S8b", "FUN_6f8aa980 own-body 新登记（337B/126 条）"),
        ("S8c", "FUN_6f8aaae0 own-body 新登记（145B/40 条·ret 0x10）"),
    ):
        _b = BODIES[_k]
        L.append("== %s ==" % _title)
        L.append("  [%s,%s) %dB/%d条 体sha256=%s" % (hex(_b["start"]), hex(_b["end"]), _b["end"] - _b["start"], _b["cnt"], _b["sha"]))
        _seq = eval(_k + "_SEQ")
        _rets = [(t[0], t[2] + (" " + t[3] if t[3] else "")) for t in _seq if t[2].startswith("ret")]
        L.append("  rets: %s" % (_rets if _rets else "none(尾 jmp)"))
        L.append("  尾后: cc×%d" % _b["tail_cc"] if _b["tail_cc"] else "  尾后: 无垫（无缝邻体）")
        L.append("")
    L.append("== S8 勘正三通道（R541 定谳⑤ 1089B 折叠读数→三独立函数） ==")
    L.append("  0x6f8aa980 独立入口 E8 站 0x6f8939b6（宿主 FUN_6f8938e0 线性包含）；0x6f8aaae0 双入口 {0x6f8a8fb3∈FUN_6f8a8e90, 0x6f8ad337∈FUN_6f8ace50}")
    L.append("  cc 分隔：aad1 起 cc×%d；b71 起 cc×%d＋后随 %s（次体序言）" % (S8_TAILS["aad1"], S8_TAILS["b71"], S8_TAILS.get("next", "")))
    L.append("  站宿主重归属：6f8a4580 caller 站 {0x6f8aa863,0x6f8aa950}∈FUN_6f8aa730；0x6f8aaa30∈FUN_6f8aa980（R541『0x6f8aa730×3』勘正候选·机器读数为准）")
    L.append("")
    L.append("== S2 折叠勘正（R541 定谳①『FUN_6f8a4b00 570B/206 条』→两独立函数） ==")
    L.append("  FUN_6f8a4b00 真体 [0x6f8a4b00,0x6f8a4c6b)：rets {0x6f8a4b42,0x6f8a4c63}＋c64 环尾（je/jg 0x6f8a4ba9/0x6f8a4bb6→0x6f8a4c64 跳目标在体内）")
    L.append("  cc×5 分隔 0x6f8a4c6b..0x6f8a4c6f＋FUN_6f8a4c70 [0x6f8a4c70,0x6f8a4d3a) 新体（SEH push 0x6f941ef0·独立 E8 入口普查见探针）")
    L.append("  4580 的 E8 站目标＝0x6f8a4b00（4b00 本体）＝CARRY8 (丁) 调用形不变·[esi+0x6c] rmw 站 0x6f8a4b4d/0x6f8a4b64 仍在 4b00 真体内")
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
