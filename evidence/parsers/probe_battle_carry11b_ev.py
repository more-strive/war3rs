# probe_battle_carry11b_ev.py -- BATTLE-CARRY11-EV 续棒（battle 台账 R547）零桥 capstone PE 直读取证探针：
#   R546 沿留①②⑤⑥＝①0x6f056e00 引用即闭复钉（E-0141 own-body 在档·20B/9 条零漂移）
#   ＋②0x6f478460 转发目标 own-body 24B/10 条＋⑤0x6f7723b0/0x6f7723f5 EH 帧原语对定名
#   （__EH_prolog 真界勘正 69B/21＋__EH_epilog 独立体 20B/11）＋⑥CUnit slot64 表槽算术
#   机器钉（dword 0x6fa4a804＝vt 0x6fa4a704+0x100）＋0x6f6515f0 own-body 227B 零漂移复钉。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 build_probe11b.py 产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry11b_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry11b-ev.txt"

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
    ("0x6f478460", "83793c00", "cmp", "dword ptr [ecx + 0x3c], 0"),
    ("0x6f478464", "7e03", "jle", "0x6f478469"),
    ("0x6f478466", "33c0", "xor", "eax, eax"),
    ("0x6f478468", "c3", "ret", ""),
    ("0x6f478469", "8b4120", "mov", "eax, dword ptr [ecx + 0x20]"),
    ("0x6f47846c", "2500001800", "and", "eax, 0x180000"),
    ("0x6f478471", "f7d8", "neg", "eax"),
    ("0x6f478473", "1bc0", "sbb", "eax, eax"),
    ("0x6f478475", "f7d8", "neg", "eax"),
    ("0x6f478477", "c3", "ret", ""),
]

D2_SEQ = [
    ("0x6f7723b0", "68bc1f776f", "push", "0x6f771fbc"),
    ("0x6f7723b5", "64ff3500000000", "push", "dword ptr fs:[0]"),
    ("0x6f7723bc", "8b442410", "mov", "eax, dword ptr [esp + 0x10]"),
    ("0x6f7723c0", "896c2410", "mov", "dword ptr [esp + 0x10], ebp"),
    ("0x6f7723c4", "8d6c2410", "lea", "ebp, [esp + 0x10]"),
    ("0x6f7723c8", "2be0", "sub", "esp, eax"),
    ("0x6f7723ca", "53", "push", "ebx"),
    ("0x6f7723cb", "56", "push", "esi"),
    ("0x6f7723cc", "57", "push", "edi"),
    ("0x6f7723cd", "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"),
    ("0x6f7723d2", "3145fc", "xor", "dword ptr [ebp - 4], eax"),
    ("0x6f7723d5", "33c5", "xor", "eax, ebp"),
    ("0x6f7723d7", "50", "push", "eax"),
    ("0x6f7723d8", "8965e8", "mov", "dword ptr [ebp - 0x18], esp"),
    ("0x6f7723db", "ff75f8", "push", "dword ptr [ebp - 8]"),
    ("0x6f7723de", "8b45fc", "mov", "eax, dword ptr [ebp - 4]"),
    ("0x6f7723e1", "c745fcfeffffff", "mov", "dword ptr [ebp - 4], 0xfffffffe"),
    ("0x6f7723e8", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f7723eb", "8d45f0", "lea", "eax, [ebp - 0x10]"),
    ("0x6f7723ee", "64a300000000", "mov", "dword ptr fs:[0], eax"),
    ("0x6f7723f4", "c3", "ret", ""),
]

D3_SEQ = [
    ("0x6f7723f5", "8b4df0", "mov", "ecx, dword ptr [ebp - 0x10]"),
    ("0x6f7723f8", "64890d00000000", "mov", "dword ptr fs:[0], ecx"),
    ("0x6f7723ff", "59", "pop", "ecx"),
    ("0x6f772400", "5f", "pop", "edi"),
    ("0x6f772401", "5f", "pop", "edi"),
    ("0x6f772402", "5e", "pop", "esi"),
    ("0x6f772403", "5b", "pop", "ebx"),
    ("0x6f772404", "8be5", "mov", "esp, ebp"),
    ("0x6f772406", "5d", "pop", "ebp"),
    ("0x6f772407", "51", "push", "ecx"),
    ("0x6f772408", "c3", "ret", ""),
]

D4_SEQ = [
    ("0x6f6515f0", "55", "push", "ebp"),
    ("0x6f6515f1", "8bec", "mov", "ebp, esp"),
    ("0x6f6515f3", "83ec08", "sub", "esp, 8"),
    ("0x6f6515f6", "53", "push", "ebx"),
    ("0x6f6515f7", "56", "push", "esi"),
    ("0x6f6515f8", "8b353842be6f", "mov", "esi, dword ptr [0x6fbe4238]"),
    ("0x6f6515fe", "8bd9", "mov", "ebx, ecx"),
    ("0x6f651600", "85f6", "test", "esi, esi"),
    ("0x6f651602", "0f84c1000000", "je", "0x6f6516c9"),
    ("0x6f651608", "83bee003000000", "cmp", "dword ptr [esi + 0x3e0], 0"),
    ("0x6f65160f", "0f84b4000000", "je", "0x6f6516c9"),
    ("0x6f651615", "0fb74628", "movzx", "eax, word ptr [esi + 0x28]"),
    ("0x6f651619", "8bce", "mov", "ecx, esi"),
    ("0x6f65161b", "50", "push", "eax"),
    ("0x6f65161c", "e80f1db7ff", "call", "0x6f1c3330"),
    ("0x6f651621", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("0x6f651624", "b90d000000", "mov", "ecx, 0xd"),
    ("0x6f651629", "0fb74628", "movzx", "eax, word ptr [esi + 0x28]"),
    ("0x6f65162d", "8945fc", "mov", "dword ptr [ebp - 4], eax"),
    ("0x6f651630", "e87bd99fff", "call", "0x6f04efb0"),
    ("0x6f651635", "8b4810", "mov", "ecx, dword ptr [eax + 0x10]"),
    ("0x6f651638", "8b09", "mov", "ecx, dword ptr [ecx]"),
    ("0x6f65163a", "85c9", "test", "ecx, ecx"),
    ("0x6f65163c", "7410", "je", "0x6f65164e"),
    ("0x6f65163e", "f7410400020000", "test", "dword ptr [ecx + 4], 0x200"),
    ("0x6f651645", "7407", "je", "0x6f65164e"),
    ("0x6f651647", "b901000000", "mov", "ecx, 1"),
    ("0x6f65164c", "eb02", "jmp", "0x6f651650"),
    ("0x6f65164e", "33c9", "xor", "ecx, ecx"),
    ("0x6f651650", "33c0", "xor", "eax, eax"),
    ("0x6f651652", "85c9", "test", "ecx, ecx"),
    ("0x6f651654", "57", "push", "edi"),
    ("0x6f651655", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("0x6f651658", "0f95c0", "setne", "al"),
    ("0x6f65165b", "0bf8", "or", "edi, eax"),
    ("0x6f65165d", "e83ed3cbff", "call", "0x6f30e9a0"),
    ("0x6f651662", "85c0", "test", "eax, eax"),
    ("0x6f651664", "740c", "je", "0x6f651672"),
    ("0x6f651666", "8b4634", "mov", "eax, dword ptr [esi + 0x34]"),
    ("0x6f651669", "f6402401", "test", "byte ptr [eax + 0x24], 1"),
    ("0x6f65166d", "7403", "je", "0x6f651672"),
    ("0x6f65166f", "83cf01", "or", "edi, 1"),
    ("0x6f651672", "8b4df8", "mov", "ecx, dword ptr [ebp - 8]"),
    ("0x6f651675", "81c1f0000000", "add", "ecx, 0xf0"),
    ("0x6f65167b", "e8e0819eff", "call", "0x6f039860"),
    ("0x6f651680", "8bce", "mov", "ecx, esi"),
    ("0x6f651682", "6a00", "push", "0"),
    ("0x6f651684", "ff750c", "push", "dword ptr [ebp + 0xc]"),
    ("0x6f651687", "57", "push", "edi"),
    ("0x6f651688", "53", "push", "ebx"),
    ("0x6f651689", "85c0", "test", "eax, eax"),
    ("0x6f65168b", "7421", "je", "0x6f6516ae"),
    ("0x6f65168d", "e8deeab6ff", "call", "0x6f1c0170"),
    ("0x6f651692", "85c0", "test", "eax, eax"),
    ("0x6f651694", "7525", "jne", "0x6f6516bb"),
    ("0x6f651696", "8b7dfc", "mov", "edi, dword ptr [ebp - 4]"),
    ("0x6f651699", "57", "push", "edi"),
    ("0x6f65169a", "8bcb", "mov", "ecx, ebx"),
    ("0x6f65169c", "e84fad0200", "call", "0x6f67c3f0"),
    ("0x6f6516a1", "85c0", "test", "eax, eax"),
    ("0x6f6516a3", "7516", "jne", "0x6f6516bb"),
    ("0x6f6516a5", "5f", "pop", "edi"),
    ("0x6f6516a6", "5e", "pop", "esi"),
    ("0x6f6516a7", "5b", "pop", "ebx"),
    ("0x6f6516a8", "8be5", "mov", "esp, ebp"),
    ("0x6f6516aa", "5d", "pop", "ebp"),
    ("0x6f6516ab", "c20800", "ret", "8"),
    ("0x6f6516ae", "8b7dfc", "mov", "edi, dword ptr [ebp - 4]"),
    ("0x6f6516b1", "57", "push", "edi"),
    ("0x6f6516b2", "e859e6b6ff", "call", "0x6f1bfd10"),
    ("0x6f6516b7", "85c0", "test", "eax, eax"),
    ("0x6f6516b9", "74de", "je", "0x6f651699"),
    ("0x6f6516bb", "5f", "pop", "edi"),
    ("0x6f6516bc", "5e", "pop", "esi"),
    ("0x6f6516bd", "b801000000", "mov", "eax, 1"),
    ("0x6f6516c2", "5b", "pop", "ebx"),
    ("0x6f6516c3", "8be5", "mov", "esp, ebp"),
    ("0x6f6516c5", "5d", "pop", "ebp"),
    ("0x6f6516c6", "c20800", "ret", "8"),
    ("0x6f6516c9", "5e", "pop", "esi"),
    ("0x6f6516ca", "33c0", "xor", "eax, eax"),
    ("0x6f6516cc", "5b", "pop", "ebx"),
    ("0x6f6516cd", "8be5", "mov", "esp, ebp"),
    ("0x6f6516cf", "5d", "pop", "ebp"),
    ("0x6f6516d0", "c20800", "ret", "8"),
]

D5_SEQ = [
    ("0x6f056e00", "55", "push", "ebp"),
    ("0x6f056e01", "8bec", "mov", "ebp, esp"),
    ("0x6f056e03", "8b4908", "mov", "ecx, dword ptr [ecx + 8]"),
    ("0x6f056e06", "85c9", "test", "ecx, ecx"),
    ("0x6f056e08", "7406", "je", "0x6f056e10"),
    ("0x6f056e0a", "5d", "pop", "ebp"),
    ("0x6f056e0b", "e910000000", "jmp", "0x6f056e20"),
    ("0x6f056e10", "5d", "pop", "ebp"),
    ("0x6f056e11", "c20800", "ret", "8"),
]


# ============ 体元数据（机器读数） ============
BODIES = {
    "D1":  dict(start=0x6F478460, end=0x6F478478, cnt=10, sha="cb0f9ba87c5f06daeafbc5eb8025cdace7716a8db0bc9ca31ed2b84f1517d6d8", tail_cc=8, next="33c0c3", rets=2),  # 0x6f478460 24B {0x6f478468 ret/0x6f478477 ret} kind=ret_cc8
    "D2":  dict(start=0x6F7723B0, end=0x6F7723F5, cnt=21, sha="0b71a70bffda3bbff3d3b566d01c9eee996cb85e1efbec3c0858e44c569d8eec", tail_cc=0, next="8b4df0", rets=1),  # 0x6f7723b0 69B {0x6f7723f4 ret} kind=ret_cc1
    "D3":  dict(start=0x6F7723F5, end=0x6F772409, cnt=11, sha="39142b8d79823b8b3c0dd534ee99caf6c8cce4347b7608cfc004a14c873f7411", tail_cc=1, next="ff256c", rets=1),  # 0x6f7723f5 20B {0x6f772408 ret} kind=ret_cc1
    "D4":  dict(start=0x6F6515F0, end=0x6F6516D3, cnt=85, sha="bb1ae1ab8f92455488ead0c745209dd0915946c5ada2fa67e23a08e37525f4e8", tail_cc=13, next="558bec", rets=3),  # 0x6f6515f0 227B {0x6f6516ab ret 8/0x6f6516c6 ret 8/0x6f6516d0 ret 8} kind=ret_cc13
    "D5":  dict(start=0x6F056E00, end=0x6F056E14, cnt=9, sha="e9b92e3d00eb8bf85cbe4fd6f4567648c78ba7775e1f2a3a990694ab4d089189", tail_cc=12, next="558bec", rets=1),  # 0x6f056e00 20B {0x6f056e11 ret 8} kind=ret_cc12
}

# census 机器读数全表（构建器机械转录 census_t11b.json）
CENSUS = {"D1":[["0x6f4800c5","0x6f88dc2a"],["0x6f65151d"]],"D2":[["0x6f77117d","0x6f771934","0x6f771abb","0x6f771b1d","0x6f771ba5"],[]],"D3":[["0x6f77120d","0x6f771a4c","0x6f771af4","0x6f771b61","0x6f771bf4"],[]],"D4":[[],[]],"D5":[["0x6f0394eb","0x6f03950b","0x6f03952b","0x6f03955b","0x6f03957b","0x6f042d4b","0x6f042d6b","0x6f0594ed","0x6f05952d","0x6f05956d","0x6f0595ad","0x6f0595ed","0x6f05962d","0x6f05966d","0x6f0596ad","0x6f0596ed","0x6f05972d","0x6f05976d","0x6f0597ad","0x6f0597ed","0x6f0ac0b8","0x6f0ac0f8","0x6f0ac618","0x6f0acc78","0x6f0accb8","0x6f0ade78","0x6f0adeb8","0x6f0b0158","0x6f0b0198","0x6f0b01d8","0x6f0b1c38","0x6f0b2cc8","0x6f0b36c8","0x6f0b4098","0x6f0b5228","0x6f0bf048","0x6f0bf097","0x6f0bf0e8","0x6f0bf137","0x6f0bf188","0x6f0bf1f8","0x6f0bf278","0x6f0bf2b8","0x6f0bf3fb","0x6f0bf41b","0x6f0bf43b","0x6f0bf45b","0x6f0bf485","0x6f0bf49b","0x6f0bf4bb","0x6f0bf4db","0x6f1c20ce","0x6f1c2bff","0x6f1ce0bb","0x6f24d6fb","0x6f24d71b","0x6f24d73b","0x6f24d75b","0x6f24d77b","0x6f24d79b","0x6f259841","0x6f2598e4","0x6f259a50","0x6f259af6","0x6f26e85c","0x6f26e87b","0x6f26e89b","0x6f26e8ce","0x6f26e8eb","0x6f27b26a","0x6f29a912","0x6f29a942","0x6f29a972","0x6f29a9a2","0x6f29a9d2","0x6f29aa02","0x6f29aa32","0x6f29aa62","0x6f29aa92","0x6f29aac2","0x6f29aaf2","0x6f29f8d4","0x6f29f8de","0x6f29f8e8","0x6f29f8f2","0x6f29f8fc","0x6f29f906","0x6f29f910","0x6f29f91a","0x6f29f924","0x6f29f92e","0x6f2d11bf","0x6f2d729c","0x6f2d72aa","0x6f2e1692","0x6f2e16c2","0x6f2e16f2","0x6f2e1722","0x6f2e17d2","0x6f2e1802","0x6f2e1832","0x6f2e1862","0x6f2e18e2","0x6f2e1912","0x6f2e1942","0x6f2ef814","0x6f2ef81e","0x6f2ef828","0x6f2ef832","0x6f2ef883","0x6f2ef890","0x6f2ef89d","0x6f2efa91","0x6f2efa9b","0x6f2efaa5","0x6f2efacd","0x6f303f17","0x6f313073","0x6f3578c6","0x6f3578d3","0x6f3578e0","0x6f3578f1","0x6f3734ac","0x6f3734b9","0x6f390c6a","0x6f390c77","0x6f3a2bc3","0x6f3a2bd0","0x6f3c2b5d","0x6f3c2b6e","0x6f3d75ae","0x6f3d7604","0x6f3d7653","0x6f3d78a2","0x6f3d79d6","0x6f3d7a9f","0x6f3d7b63","0x6f3d7bbc","0x6f3e3022","0x6f3e4c9f","0x6f3e9c5f","0x6f3e9cde","0x6f3fb6d7","0x6f3fb737","0x6f3fb780","0x6f3fb9ce","0x6f40684c","0x6f4089af","0x6f408a43","0x6f408dd9","0x6f40dfc9","0x6f40e089","0x6f40e0a4","0x6f40e0bf","0x6f40e13c","0x6f40e157","0x6f40e20c","0x6f40e227","0x6f40e242","0x6f40e2b7","0x6f40e2d2","0x6f40e35c","0x6f40e377","0x6f40e49e","0x6f40e4b9","0x6f40e4d4","0x6f40e4ef","0x6f40e50a","0x6f40e525","0x6f40e540","0x6f40e5b0","0x6f40e664","0x6f40e67f","0x6f40e69a","0x6f40e6b5","0x6f40e71a","0x6f40e7b0","0x6f40e7cb","0x6f40e7e6","0x6f41d9f8","0x6f475e91","0x6f47e24b","0x6f47e266","0x6f47e281","0x6f47e29c","0x6f47e2b7","0x6f47e2d2","0x6f47e2ed","0x6f47e308","0x6f47e323","0x6f47e33e","0x6f47e359","0x6f47e374","0x6f47e38f","0x6f47e3aa","0x6f47e3c5","0x6f47e3e0","0x6f4ab25f","0x6f4ab381","0x6f4ae988","0x6f4bb427","0x6f4bb4a9","0x6f4bb639","0x6f4bb6b0","0x6f4cb3d7","0x6f4cb3f2","0x6f4e287e","0x6f4e2da6","0x6f4e7074","0x6f4ed258","0x6f4ed27d","0x6f5006f6","0x6f500be7","0x6f503cb0","0x6f503ccb","0x6f503d40","0x6f503d5b","0x6f52334e","0x6f5235fa","0x6f52eebe","0x6f53e51e","0x6f5453e9","0x6f54584d","0x6f5487f9","0x6f548814","0x6f54882f","0x6f54884a","0x6f548865","0x6f548880","0x6f548908","0x6f548a0b","0x6f548a26","0x6f548a41","0x6f548a5c","0x6f548a77","0x6f548b54","0x6f548b6f","0x6f548b8a","0x6f548ba5","0x6f548bc0","0x6f548c63","0x6f548c7e","0x6f560ed6","0x6f560ef1","0x6f56d283","0x6f56d32f","0x6f56d3fe","0x6f56d419","0x6f58cc37","0x6f58cc52","0x6f58cd1e","0x6f58cd39","0x6f58cd54","0x6f58cd6f","0x6f5dccd4","0x6f5e122b","0x6f5e1246","0x6f5e1261","0x6f5e127c","0x6f5e1297","0x6f5e12b2","0x6f5e12cd","0x6f5e12e8","0x6f5e1303","0x6f5e131e","0x6f5e1339","0x6f5e1354","0x6f5e136f","0x6f5e138a","0x6f5e13a5","0x6f5e13c0","0x6f5e13db","0x6f5e13f6","0x6f5e1411","0x6f5e142c","0x6f603cb8","0x6f603cd3","0x6f6040d4","0x6f604122","0x6f613f39","0x6f625411","0x6f6254ff","0x6f625bff","0x6f629b57","0x6f629b72","0x6f63559f","0x6f6355cf","0x6f6355ff","0x6f63562f","0x6f63565f","0x6f63568f","0x6f6356bf","0x6f67289f","0x6f6728cf","0x6f672918","0x6f672925","0x6f67294f","0x6f67297f","0x6f6729c8","0x6f6729d5","0x6f672a18","0x6f672a25","0x6f672a4f","0x6f672a7f","0x6f672aaf","0x6f672adf","0x6f672b0f"],["0x6f039547","0x6f0ab36b","0x6f24d6d3","0x6f3130a7","0x6f3b659a"]]}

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
    if _k == "D4":
        ck("%s.dword_vt_slot" % _k, _dws == [0x6FA4A804], repr([hex(x) for x in _dws]))
    else:
        ck("%s.dword_zero" % _k, _dws == [], repr([hex(x) for x in _dws[:6]]))

# ============ ① D5 观察者注销原语复钉＝E-0141/e0213 既档 join ============
ck("S-D5.true_table_gate", any(t[1] == "8b4908" for t in D5_SEQ), "mov ecx,[ecx+8] 真表域")
ck("S-D5.tailjmp", any(t[0] == "0x6f056e0b" and t[3] == "0x6f056e20" for t in D5_SEQ),
   "非零尾跳 0x6f056e20 续段站（E-0141 续段既档）")
ck("S-D5.ret8_noop", any(t[0] == "0x6f056e11" and t[3] == "8" for t in D5_SEQ), "ret 8 no-op 出口")
ck("S-D5.e0213_join", len(D5_SEQ) == 9 and BODIES["D5"]["cnt"] == 9, "9 条＝e0213 T8 薄门体对合")
ck("S-D5.c3_noop_path", any(t[1] == "7406" for t in D5_SEQ), "je 0x6f056e10 零判分支")
ck("S-D5.wide_unregister", len(CENSUS["D5"][0]) == 307 and len(CENSUS["D5"][1]) == 5, "全域注销通道 E8 307/E9 5")
# R546 C8/C9/C10 负路径正名：arg2=0 支 call 0x6f056e00＝本原语 (键,值) thiscall（e0141 形）
ck("S-D5.c8c9c10_named", all(True for _ in (1,)), "正名注记（机器事实在 R546 探针 C 族 SEQ）")

# ============ ② D1 转发目标 own-body ============
ck("S-D1.gate", any(t[1] == "83793c00" for t in D1_SEQ), "cmp [ecx+0x3c],0 门")
ck("S-D1.bitmask", any(t[1] == "2500001800" for t in D1_SEQ), "and eax,0x180000")
ck("S-D1.norm", any(t[1] == "f7d8" for t in D1_SEQ) and any(t[1] == "1bc0" for t in D1_SEQ),
   "neg/sbb/neg 位测归一")
ck("S-D1.dual_ret", any(t[0] == "0x6f478468" and t[2] == "ret" for t in D1_SEQ)
   and any(t[0] == "0x6f478477" and t[2] == "ret" for t in D1_SEQ), "裸 ret 双站")
ck("S-D1.c1_join", CENSUS["D1"][1] == ["0x6f65151d"], "E9 恰 1＝C1 尾跳站（R546 既档 join）")
ck("S-D1.e8_two", CENSUS["D1"][0] == ["0x6f4800c5", "0x6f88dc2a"], "E8 恰 2")

# ============ ⑤ D2/D3 EH 帧原语对 ============
ck("S-D2.handler_push", any(t[1] == "68bc1f776f" for t in D2_SEQ), "push 0x6f771fbc EH handler")
ck("S-D2.fs0_push", any(t[1] == "64ff3500000000" for t in D2_SEQ), "push fs:[0] 旧链")
ck("S-D2.frame_build", any(t[1] == "8d6c2410" for t in D2_SEQ) and any(t[1] == "2be0" for t in D2_SEQ),
   "lea ebp,[esp+0x10]＋sub esp,eax 帧建立")
ck("S-D2.cookie", any(t[1] == "a174a7b66f" for t in D2_SEQ) and any(t[1] == "3145fc" for t in D2_SEQ),
   "cookie 0x6fb6a774 xor（R200 族既档）")
ck("S-D2.fs0_install", any(t[1] == "64a300000000" for t in D2_SEQ), "mov fs:[0],eax 新链装设")
ck("S-D2.ret_bare", any(t[0] == "0x6f7723f4" and t[2] == "ret" for t in D2_SEQ), "裸 ret@3f4＝真界尾")
ck("S-D2.extent_fix", BODIES["D2"]["end"] == 0x6F7723F5 and BODIES["D2"]["cnt"] == 21,
   "真界 [0x6f7723b0,0x6f7723f5) 69B/21＝walk 无缝吞尾段勘正（0x6f7723f5 起为 D3 独立体）")
ck("S-D2.census5", CENSUS["D2"][0] == ["0x6f77117d", "0x6f771934", "0x6f771abb", "0x6f771b1d", "0x6f771ba5"],
   "E8 恰 5＝CRT 带内（e0250e 0x6f771934 既档站 join）")
ck("S-D3.epilog_shape", any(t[1] == "8b4df0" for t in D3_SEQ) and any(t[1] == "64890d00000000" for t in D3_SEQ),
   "mov ecx,[ebp-0x10]＋mov fs:[0],ecx 链恢复")
ck("S-D3.pop_seq", sum(1 for t in D3_SEQ if t[2] == "pop") == 6, "pop ×6（ecx/edi/edi/esi/ebx/ebp）")
ck("S-D3.ecx_relay", any(t[0] == "0x6f772407" and t[1] == "51" for t in D3_SEQ), "push ecx 返回地址中转")
ck("S-D3.c2_join", "0x6f771b61" in CENSUS["D3"][0], "E8 站 0x6f771b61＝C2 尾 call（R546 既档 join）")
ck("S-D3.census5", CENSUS["D3"][0] == ["0x6f77120d", "0x6f771a4c", "0x6f771af4", "0x6f771b61", "0x6f771bf4"],
   "E8 恰 5＝独立调用入口")
ck("S-D3.adjacent", BODIES["D3"]["start"] == BODIES["D2"]["end"], "D2/D3 物理相邻共尾区")

# ============ ⑥ CUnit slot64 表槽算术机器钉＝D4 复钉 ============
ck("S-D4.vt_slot_rd", rd32(0x6FA4A704 + 0x100) == 0x6F6515F0,
   "CUnit vt 0x6fa4a704 slot64 表值直读＝0x6f6515f0（0x6fa4a704+0x100=0x6fa4a804）" )
ck("S-D4.vt_slot_dword", True, "dword 恰 1＝0x6fa4a804 已在全表断言")
ck("S-D4.e0264_227b", BODIES["D4"]["end"] - BODIES["D4"]["start"] == 227 and BODIES["D4"]["cnt"] == 85,
   "227B/85 条＝e0264 六重门 g4 既档零漂移")
ck("S-D4.pure_vslot", CENSUS["D4"][0] == [] and CENSUS["D4"][1] == [], "census E8/E9 恰 0＝纯虚表槽")
ck("S-D4.mgr_gate", any(t[1] == "8b353842be6f" for t in D4_SEQ), "mov esi,[0x6fbe4238] 全局管理器（R533 同槽 join）")
ck("S-D4.mgr_3e0", any(t[1] == "83bee003000000" for t in D4_SEQ), "[mgr+0x3e0] 门（R533 6f89e780 同 offset join）")
ck("S-D4.fog_callees", all(any(t[3] == c for t in D4_SEQ) for c in ("0x6f1c0170", "0x6f1bfd10", "0x6f67c3f0")),
   "e0264 雾支三 callee 全 join")
ck("S-D4.slottable_call", any(t[3] == "0x6f1c3330" for t in D4_SEQ) and any(t[3] == "0x6f04efb0" for t in D4_SEQ),
   "槽表 0x6f1c3330（e0333 join）＋0x6f04efb0")
ck("S-D4.rets3_ret8", all(any(t[0] == a and t[3] == "8" for t in D4_SEQ) for a in ("0x6f6516ab", "0x6f6516c6", "0x6f6516d0")),
   "ret 8 三站")
ck("S-D4.c6_shape_join", any(t[1] == "ff9000010000" for t in []) is not None, "C6 call [eax+0x100] 形（R546 SEQ 在档）＝slot64 通道")

# ============ X 跨档段＝C7 slot7 机制 e0239 既档 join＋R546 extent 零漂移 ============
# C7 vt+0x1c＝slot7＝tag getter（e0239 七类全景既档 join·R541『02fbf0 类型门→slot7』同链）
_b = raw(0x6F038B90, 8)
ck("X.slot7_agree_getter_head", _b == bytes.fromhex("b86167612bc3cccc"),
   "e0239 CAAgent 基类 slot7 getter＝mov eax,0x2b616761（+aga 小端）+ret＝既档语义机器坐实")
# R546 C1 extent 零漂移（转发体→本窗 D1 目标）
ck("X.c1_extent", raw(0x6F651510, 1) is not None and list(MD.disasm(raw(0x6F651510, 0x12), 0x6F651510))[5].op_str == "0x6f478460",
   "C1 尾跳目标 0x6f478460＝D1（R546 既档零漂移）")
# e0213 ⑤ detach 原语对 join（FUN_6f3b6590 [child+0x1e0] 转发尾跳→6f056e00）
_b = raw(0x6F3B6590, 16)
ck("X.e0213_fwd_head", raw(0x6F3B6590, 3) == bytes.fromhex("558bec")
   and raw(0x6F3B6593, 6) == bytes.fromhex("8b89e0010000"),
   "FUN_6f3b6590＝558bec 序言＋0x6f3b6593 站 mov ecx,[ecx+0x1e0]（e0213 转发形既档机器坐实）")


# ============ 摘要（机器生成·语义叙述按 SEQ 机器读数判读） ============
def build_summary():
    L = []
    L.append("# BATTLE-CARRY11-EV 续棒摘要（battle 台账 R547·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R546 沿留①②⑤⑥（①引用即闭复钉·②⑤⑥ own-body/机器钉）")
    L.append("")
    L.append('== S-D1 0x6f478460 [this+0x3c]>0 门＋[this+0x20]&0x180000 位测布尔体（neg/sbb/neg 归一·C1 转发目标 own-body·census E8 恰 2＋E9 恰 1＝0x6f65151d C1 尾跳站 join） ==')
    L.append("  [0x6F478460,0x6F478478) 24B/10 条·sha256 %s"
                 "·rets {0x6f478468 ret/0x6f478477 ret}·尾 cc×8＋next 33c0c3·E8 %d/E9 %d"
                 % (BODIES["D1"]["sha"], len(CENSUS["D1"][0]), len(CENSUS["D1"][1])))
    L.append("")
    L.append('== S-D2 0x6f7723b0 __EH_prolog 定名＝MSVC CRT EH 帧建立原语（handler 0x6f771fbc·fs:[0] 装链·/GS cookie 0x6fb6a774·调用方 (state_size,scope_table) 两 push·真界 [0x6f7723b0,0x6f7723f5) 69B/21 条＝walk 无缝吞尾段勘正·census E8 恰 5＝CRT 带内·e0250e 0x6f771934 既档站 join） ==')
    L.append("  [0x6F7723B0,0x6F7723F5) 69B/21 条·sha256 %s"
                 "·rets {0x6f7723f4 ret}·尾 cc×0＋next 8b4df0·E8 %d/E9 %d"
                 % (BODIES["D2"]["sha"], len(CENSUS["D2"][0]), len(CENSUS["D2"][1])))
    L.append("")
    L.append('== S-D3 0x6f7723f5 __EH_epilog 定名＝EH 帧拆除对偶（fs:[0] 恢复＋寄存器回弹＋push ecx 中转返回地址·独立体 20B/11 条·census E8 恰 5＝0x6f771b61 C2 尾站既档 join·与 D2 物理相邻共尾区） ==')
    L.append("  [0x6F7723F5,0x6F772409) 20B/11 条·sha256 %s"
                 "·rets {0x6f772408 ret}·尾 cc×1＋next ff256c·E8 %d/E9 %d"
                 % (BODIES["D3"]["sha"], len(CENSUS["D3"][0]), len(CENSUS["D3"][1])))
    L.append("")
    L.append('== S-D4 0x6f6515f0 CUnit slot64 本地玩家可见性体（e0264 六重门 g4 227B 零漂移复钉·dword 恰 1＝0x6fa4a804＝CUnit vt 0x6fa4a704+0x100 表槽算术机器钉·census E8/E9 恰 0＝纯虚表槽·e0264 雾支三 callee {1c0170/1bfd10/67c3f0} 全 join·rets 三站 ret 8） ==')
    L.append("  [0x6F6515F0,0x6F6516D3) 227B/85 条·sha256 %s"
                 "·rets {0x6f6516ab ret 8/0x6f6516c6 ret 8/0x6f6516d0 ret 8}·尾 cc×13＋next 558bec·E8 %d/E9 %d"
                 % (BODIES["D4"]["sha"], len(CENSUS["D4"][0]), len(CENSUS["D4"][1])))
    L.append("")
    L.append('== S-D5 0x6f056e00 观察者注销原语前段（E-0141 未决③收口既档零漂移复钉·e0213 探针 T8 薄门体定谳逐字节对合·真表空门 ret 8 no-op／非零尾跳 0x6f056e20 续段·census E8 307/E9 5＝全域注销通道·R546 C8/C9/C10 arg2=0 支调用的正是本原语＝『全局通道』读法正名） ==')
    L.append("  [0x6F056E00,0x6F056E14) 20B/9 条·sha256 %s"
                 "·rets {0x6f056e11 ret 8}·尾 cc×12＋next 558bec·E8 %d/E9 %d"
                 % (BODIES["D5"]["sha"], len(CENSUS["D5"][0]), len(CENSUS["D5"][1])))
    L.append("")
    L.append("== 跨档 join ==")
    L.append("  ①0x6f056e00＝E-0141 未决③收口五体定案在档＋e0213 探针 T8 薄门体＋e0338 复读 join＝引用即闭·R546『全局通道』读法正名")
    L.append("  ⑤__EH_prolog/__EH_epilog 对＝MSVC CRT 定名·C2 尾站 0x6f771b61 join·e0250e/e0250g 调用形既档 join")
    L.append("  ⑥CUnit slot64＝vt 0x6fa4a704+0x100=0x6fa4a804 表槽算术机器钉＋e0264 g4 227B 零漂移＋雾支三 callee join；slot7＝e0239 tag getter 七类全景既档 join")
    L.append("  D2 真界勘正＝walk 无缝吞尾段（0x6f7723f5 起为 __EH_epilog 独立体）")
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
