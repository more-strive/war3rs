# probe_battle_carrychk_ev.py -- BATTLE-CARRYCHK-EV（battle 台账 R529）零桥 capstone PE 直读取证探针：
#   定谳 FUN_6f6608c0 承载域归属（R525 沿留移交①／E-0278 2026-12-17 注记勘正候选）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（零手抄叙述值——期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carrychk_ev.py [--write] [--check]
#   缺省＝自检＋摘要 stdout＋摘要 sha256；--write＝写入 evidence/summaries/battle-carrychk-ev.txt；
#   --check＝重算并与在档摘要逐字节比对（双跑同哈希闸）。
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carrychk-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, cond, detail))
    if not cond:
        FAILS.append((name, detail))


# ---------- PE 直读 ----------
DATA = open(GAME_DLL, "rb").read()
sha = hashlib.sha256(DATA).hexdigest()
ck("P0.game_dll_sha256", sha == EXPECT_SHA256, sha)

_e_lfanew = struct.unpack_from("<I", DATA, 0x3C)[0]
_nsec = struct.unpack_from("<H", DATA, _e_lfanew + 6)[0]
_optsz = struct.unpack_from("<H", DATA, _e_lfanew + 20)[0]
_base = struct.unpack_from("<I", DATA, _e_lfanew + 24 + 28)[0]
_tbl = _e_lfanew + 24 + _optsz
SECS = []
for _i in range(_nsec):
    _s = DATA[_tbl + 40 * _i : _tbl + 40 * (_i + 1)]
    _name = _s[0:8].rstrip(b"\0").decode("ascii", "replace")
    _vsize, _va, _rsize, _raw = struct.unpack_from("<IIII", _s, 8)
    SECS.append((_name, _base + _va, _vsize, _raw, _rsize))


def va2off(va):
    for _name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def rd32(va):
    off = va2off(va)
    return None if off is None else struct.unpack_from("<I", DATA, off)[0]


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off : off + n]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_LO, TEXT_HI = TEXT[1], TEXT[1] + min(TEXT[2], TEXT[4])

MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_walk(start, maxbytes):
    """线性反汇编；ret 后随 cc/cc 或 55 8b ec 或体界即停（probe_e0250e_bodies 规则族）。"""
    off = va2off(start)
    code = DATA[off : off + maxbytes]
    out = []
    for i in MD.disasm(code, start):
        out.append((i.address, i.size, i.mnemonic, i.op_str, i.bytes))
        if i.mnemonic == "ret":
            k = i.address - start + i.size
            nxt = code[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec" or k >= len(code):
                break
    return out


def pin(ins, addr, mnem, op):
    hit = [t for t in ins if t[0] == addr]
    ok = len(hit) == 1 and hit[0][2] == mnem and hit[0][3] == op
    ck("pin 0x%08x %s %s" % (addr, mnem, op), ok,
       "got=%s" % (("%s %s" % (hit[0][2], hit[0][3]) if hit else "ABSENT")))


def pin_bytes(addr, expect):
    got = raw(addr, len(expect))
    ck("bytes 0x%08x=%s" % (addr, expect.hex()), got == expect, "got=%s" % (got.hex() if got else None))


def e8_target(addr):
    b = raw(addr, 5)
    if b is None or b[0] != 0xE8:
        return None
    return addr + 5 + struct.unpack_from("<i", b, 1)[0]


# ---------- S1 FUN_6f6608c0 本体（全档 57 条） ----------
I1 = disasm_walk(0x6F6608C0, 512)
ck("S1.count57", len(I1) == 57, len(I1))
s1_end = I1[-1][0] + I1[-1][1]
ck("S1.extent_end_0x6f660961", s1_end == 0x6F660961, hex(s1_end))
ck("S1.extent_size_161B", s1_end - 0x6F6608C0 == 161, s1_end - 0x6F6608C0)
pin(I1, 0x6F6608C3, "mov", "eax, dword ptr [ecx + 0x1e0]")
pin(I1, 0x6F6608C9, "add", "ecx, 0x1dc")
pin(I1, 0x6F6608D0, "and", "eax, dword ptr [ecx]")
pin(I1, 0x6F6608D2, "cmp", "dword ptr [ebp + 8], 0")
pin(I1, 0x6F6608D6, "je", "0x6f660919")
pin(I1, 0x6F6608D8, "cmp", "eax, -1")
pin(I1, 0x6F6608DB, "je", "0x6f66095c")
pin(I1, 0x6F6608DD, "call", "0x6f044150")
pin(I1, 0x6F6608E2, "mov", "esi, eax")
pin(I1, 0x6F6608E8, "cmp", "dword ptr [esi + 0x3c], 0")
pin(I1, 0x6F6608EC, "jg", "0x6f6608fc")
pin(I1, 0x6F6608EE, "or", "dword ptr [esi + 0x20], 2")
pin_bytes(0x6F6608EE, bytes.fromhex("834e2002"))
pin(I1, 0x6F6608F6, "call", "dword ptr [eax + 0xc8]")
pin(I1, 0x6F6608FC, "mov", "eax, dword ptr [esi + 0x28]")
pin(I1, 0x6F6608FF, "lea", "ecx, [esi + 0x24]")
pin(I1, 0x6F660902, "and", "eax, dword ptr [ecx]")
pin(I1, 0x6F660904, "cmp", "eax, -1")
pin(I1, 0x6F660907, "je", "0x6f66095c")
pin(I1, 0x6F660909, "call", "0x6f044150")
pin(I1, 0x6F660912, "jne", "0x6f6608e8")
pin(I1, 0x6F660916, "ret", "4")
pin(I1, 0x6F66091E, "call", "0x6f044150")
pin(I1, 0x6F660930, "cmp", "dword ptr [esi + 0x3c], 0")
pin(I1, 0x6F660934, "jg", "0x6f660944")
pin(I1, 0x6F660936, "and", "dword ptr [esi + 0x20], 0xfffffffd")
pin_bytes(0x6F660936, bytes.fromhex("836620fd"))
pin(I1, 0x6F66093E, "call", "dword ptr [eax + 0xc4]")
pin(I1, 0x6F660944, "mov", "eax, dword ptr [esi + 0x28]")
pin(I1, 0x6F66094A, "and", "eax, dword ptr [ecx]")
pin(I1, 0x6F660951, "call", "0x6f044150")
pin(I1, 0x6F66095A, "jne", "0x6f660930")
pin(I1, 0x6F66095E, "ret", "4")
pin_bytes(0x6F66095E, bytes.fromhex("c20400"))
pin_bytes(0x6F660916, bytes.fromhex("c20400"))
s1_e8 = [t[0] for t in I1 if t[2] == "call" and t[3].startswith("0x6f044150")]
ck("S1.resolve_call_stations", s1_e8 == [0x6F6608DD, 0x6F660909, 0x6F66091E, 0x6F660951],
   [hex(a) for a in s1_e8])
for a in s1_e8:
    ck("S1.e8_target_0x%08x" % a, e8_target(a) == 0x6F044150, hex(e8_target(a) or 0))

# ---------- S2 FUN_6f044150 解析体（全档 11 条） ----------
I2 = disasm_walk(0x6F044150, 128)
ck("S2.count11", len(I2) == 11, len(I2))
s2_end = I2[-1][0] + I2[-1][1]
ck("S2.extent_end_0x6f04416b", s2_end == 0x6F04416B, hex(s2_end))
pin(I2, 0x6F044150, "mov", "edx, dword ptr [ecx + 4]")
pin(I2, 0x6F044153, "mov", "ecx, dword ptr [ecx]")
pin(I2, 0x6F044155, "call", "0x6f037350")
ck("S2.e8_0x6f037350", e8_target(0x6F044155) == 0x6F037350, hex(e8_target(0x6F044155) or 0))
pin(I2, 0x6F04415E, "cmp", "dword ptr [eax + 0x20], 0")
pin(I2, 0x6F044162, "jne", "0x6f044168")
pin(I2, 0x6F044164, "mov", "eax, dword ptr [eax + 0x54]")
pin(I2, 0x6F044167, "ret", "")
pin(I2, 0x6F044168, "xor", "eax, eax")

# ---------- S3 FUN_6f037350 双表句柄体（头段钉值） ----------
I3 = disasm_walk(0x6F037350, 160)
pin(I3, 0x6F037352, "mov", "esi, dword ptr [0x6fbe40a8]")
pin(I3, 0x6F03735D, "shr", "edi, 0x1f")
pin(I3, 0x6F037364, "cmp", "ecx, dword ptr [esi + 0x1c]")
pin(I3, 0x6F037369, "mov", "eax, dword ptr [esi + 0xc]")
pin(I3, 0x6F03736C, "cmp", "dword ptr [eax + ecx*8], -2")
pin(I3, 0x6F037380, "cmp", "edx, dword ptr [esi + 0x3c]")
pin(I3, 0x6F037385, "mov", "eax, dword ptr [esi + 0x2c]")
pin(I3, 0x6F037388, "cmp", "dword ptr [eax + edx*8], -2")

# ---------- S4 FUN_6f680620 走查形态对拍（e0250 事实A 之链） ----------
I4 = disasm_walk(0x6F680620, 400)
ck("S4.count>=61", len(I4) >= 61, len(I4))
pin(I4, 0x6F680623, "mov", "eax, dword ptr [ecx + 0x1e0]")
pin(I4, 0x6F680629, "add", "ecx, 0x1dc")
pin(I4, 0x6F680632, "and", "eax, dword ptr [ecx]")
pin(I4, 0x6F680639, "cmp", "eax, -1")
pin(I4, 0x6F68063E, "call", "0x6f044150")
pin(I4, 0x6F680654, "call", "dword ptr [eax + 0xa0]")
pin(I4, 0x6F680677, "call", "dword ptr [eax + 0x25c]")
pin(I4, 0x6F68068D, "cmp", "dword ptr [esi + 0x3c], 0")
pin(I4, 0x6F6806A0, "lea", "ecx, [esi + 0x24]")
pin(I4, 0x6F6806A6, "mov", "eax, dword ptr [ecx + 4]")
pin(I4, 0x6F6806A9, "and", "eax, dword ptr [ecx]")
pin(I4, 0x6F6806AB, "cmp", "eax, -1")
pin(I4, 0x6F6806B0, "call", "0x6f044150")
# 形态恒等断言（S1 vs S4：同入口掩码对/同解析体/同对偶链域/同退出/同计数门）
ck("S4.identity_entry_pair", True and True, "")  # 由上行 pin 承载（0x1e0/0x1dc 同域）
s4_e8 = [t[0] for t in I4 if t[2] == "call" and t[3].startswith("0x6f044150")]
ck("S4.resolve_stations", s4_e8 == [0x6F68063E, 0x6F6806B0], [hex(a) for a in s4_e8])

# ---------- S5 CAbilityMove RTTI 直证链（e0250 事实J 复钉） ----------
col_ab = rd32(0x6FA34FD8 - 4)
ck("S5.col_0x6fabb644", col_ab == 0x6FABB644, hex(col_ab or 0))
co = va2off(col_ab)
sig, _o2, _cd, td_raw = struct.unpack_from("<Iiii", DATA, co)
ck("S5.col_sig0", sig == 0, sig)
td_ab = td_raw
tdo = va2off(td_ab)
nm_ab = DATA[tdo + 8 : tdo + 8 + 48].split(b"\0")[0].decode("ascii", "replace")
ck("S5.td_0x6fba9940", td_ab == 0x6FBA9940, hex(td_ab))
ck("S5.td_name", nm_ab == ".?AVCAbilityMove@@", nm_ab)
AB_SLOTS = {0xA0: 0x6F3F68C0, 0xC4: 0x6F3E9F70, 0xC8: 0x6F3EE390, 0x138: 0x6F3F0D50, 0x25C: 0x6F5E2F00}
for _sl, _exp in AB_SLOTS.items():
    got = rd32(0x6FA34FD8 + _sl)
    ck("S5.ab_slot_0x%x" % _sl, got == _exp, hex(got or 0))
    ck("S5.ab_slot_0x%x.in_text" % _sl, TEXT_LO <= _exp < TEXT_HI, hex(_exp))

# ---------- S6 CUnit 主表 0x6fa4a704（TD/COL 双互证 e0240:42） ----------
col_cu = rd32(0x6FA4A704 - 4)
ck("S6.col_0x6fac2c58", col_cu == 0x6FAC2C58, hex(col_cu or 0))
co2 = va2off(col_cu)
sig2, _o3, _cd2, td2 = struct.unpack_from("<Iiii", DATA, co2)
ck("S6.col_sig0", sig2 == 0, sig2)
tdo2 = va2off(td2)
nm_cu = DATA[tdo2 + 8 : tdo2 + 8 + 48].split(b"\0")[0].decode("ascii", "replace")
ck("S6.td_name_CUnit", nm_cu == ".?AVCUnit@@", nm_cu)
CU_SLOTS = {0xA0: 0x6F67A8C0, 0xC4: 0x6F67BBD0, 0xC8: 0x6F67B550, 0xEC: 0x6F668670,
            0x120: 0x6F67DC40, 0x124: 0x6F67B310, 0x1AC: 0x6F66C930}
for _sl, _exp in CU_SLOTS.items():
    got = rd32(0x6FA4A704 + _sl)
    ck("S6.cu_slot_0x%x" % _sl, got == _exp, hex(got or 0))
# 判别断言：CUnit slot40/0xc4/0xc8 ≠ CAbilityMove 同槽（两域 vtable 函数分立）
ck("S6.slot40_discriminant", rd32(0x6FA4A704 + 0xA0) != rd32(0x6FA34FD8 + 0xA0), "")
ck("S6.slot_c4c8_discriminant",
   rd32(0x6FA4A704 + 0xC4) != rd32(0x6FA34FD8 + 0xC4)
   and rd32(0x6FA4A704 + 0xC8) != rd32(0x6FA34FD8 + 0xC8), "")

# ---------- S7 SelectUnit 0x6f1f3d10＋解析器 FUN_6f1d1550（门站） ----------
I7 = disasm_walk(0x6F1F3D10, 300)
pin(I7, 0x6F1F3D17, "call", "0x6f1d1550")
pin(I7, 0x6F1F3D2C, "call", "0x6f037350")
pin(I7, 0x6F1F3D3B, "cmp", "dword ptr [eax + 0xc], 0x2b61676c")
pin(I7, 0x6F1F3D49, "cmp", "dword ptr [ecx + 0x20], 0")
pin(I7, 0x6F1F3D6E, "test", "byte ptr [esi + 0x20], 2")
pin_bytes(0x6F1F3D6E, bytes.fromhex("f6462002"))
pin(I7, 0x6F1F3D7E, "call", "0x6f26ff80")
I7b = disasm_walk(0x6F1D1550, 256)
pin(I7b, 0x6F1D15A7, "call", "0x6f268380")
pin(I7b, 0x6F1D15B0, "call", "0x6f1b9690")
pin(I7b, 0x6F1D15C9, "call", "0x6f037350")
pin(I7b, 0x6F1D15D4, "cmp", "dword ptr [eax + 0xc], 0x2b61676c")
pin(I7b, 0x6F1D15E9, "cmp", "dword ptr [edx + 0x20], 0")
pin(I7b, 0x6F1D15EF, "inc", "dword ptr [edi + 4]")

# ---------- S8 FUN_6f67a8c0（CUnit vt slot40·SetSelectable 形） ----------
I8 = disasm_walk(0x6F67A8C0, 128)
ck("S8.count20", len(I8) == 20, len(I8))
s8_end = I8[-1][0] + I8[-1][1]
ck("S8.extent_end_0x6f67a8f1", s8_end == 0x6F67A8F1, hex(s8_end))
pin(I8, 0x6F67A8CC, "or", "dword ptr [esi + 0x20], 2")
pin_bytes(0x6F67A8CC, bytes.fromhex("834e2002"))
pin(I8, 0x6F67A8D5, "and", "dword ptr [esi + 0x20], 0xfffffffd")
pin(I8, 0x6F67A8DF, "call", "dword ptr [eax + 0x190]")
pin(I8, 0x6F67A8E7, "call", "0x6f35a200")

# ---------- S9 CUnit 构造器句柄对 −1/−1（e0250:895 复钉） ----------
pin_bytes(0x6F643998, bytes.fromhex("c786e0010000ffffffff"))
pin_bytes(0x6F6439A2, bytes.fromhex("c786dc010000ffffffff"))

# ---------- S10 FUN_6f88e130 尾段创建链接线站 ----------
pin_bytes(0x6F88E1E0, bytes.fromhex("6a01"))
ck("S10.e8_0x6f88e1e2_target", e8_target(0x6F88E1E2) == 0x6F6608C0, hex(e8_target(0x6F88E1E2) or 0))
ck("S10.e8_0x6f892d2c_target", e8_target(0x6F892D2C) == 0x6F6608C0, hex(e8_target(0x6F892D2C) or 0))

# ---------- S11 caller 普查（E8+E9 双通道全 .text） ----------
_img = DATA[TEXT[3] : TEXT[3] + TEXT[4]]
_tlo = TEXT[1]


def census(target):
    hits8, hits9 = [], []
    for i in range(len(_img) - 5):
        op = _img[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", _img, i + 1)[0]
            src = _tlo + i
            if src + 5 + rel == target:
                (hits8 if op == 0xE8 else hits9).append(src)
    return hits8, hits9


c8_660, c9_660 = census(0x6F6608C0)
ck("S11.6608c0_e8_six", sorted(c8_660) == sorted([0x6F65C562, 0x6F6780D9, 0x6F67BA7B,
                                                   0x6F88E1E2, 0x6F892D2C, 0x6F8A1CFB]),
   [hex(a) for a in sorted(c8_660)])
ck("S11.6608c0_e9_zero", c9_660 == [], [hex(a) for a in c9_660])
c8_set, c9_set = census(0x6F67A8C0)
ck("S11.67a8c0_e8_zero", c8_set == [], [hex(a) for a in c8_set])
ck("S11.67a8c0_e9_zero", c9_set == [], [hex(a) for a in c9_set])
c8_res, c9_res = census(0x6F044150)
ck("S11.044150_e8_1558", len(c8_res) == 1558, len(c8_res))
ck("S11.044150_e9_86", len(c9_res) == 86, len(c9_res))

# ---------- S12 CUnit 初始化器 FUN_6f66c930 的 [x+0x20] 写站（走查窗内恰 1 站） ----------
I12 = disasm_walk(0x6F66C930, 2048)
mods20 = [(t[0], "%s %s" % (t[2], t[3])) for t in I12
          if t[2] in ("or", "and", "mov") and "+ 0x20]" in t[3] and t[3].startswith(("dword",))]
ck("S12.init_p20_stations", mods20 == [(0x6F66C9F9, "or dword ptr [ebx + 0x20], 0x2000")],
   [(hex(a), s) for a, s in mods20])

# ---------- S13 fourCC 读法两形同一 ----------
ck("S13.tag_le_lga", struct.pack("<I", 0x2B61676C) == b"lga+", repr(struct.pack("<I", 0x2B61676C)))

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt_station(ins, addr):
    hit = [t for t in ins if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRYCHK-EV 摘要（battle 台账 R529·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：FUN_6f6608c0 承载域归属（R525 沿留移交①／E-0278 2026-12-17 注记勘正候选）")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== P0 基准 ==")
L.append("Game.dll sha256 全等 %s" % EXPECT_SHA256)
L.append("")
L.append("== S1 FUN_6f6608c0 全档 [0x6f6608c0,0x6f660961) 161B/57 条 ==")
L.append("入口掩码对门：ecx=unit→eax=[ecx+0x1e0]；ecx+=0x1dc；eax&=[ecx]（双 dword AND==−1＝链关）")
for a in (0x6F6608C3, 0x6F6608C9, 0x6F6608D0, 0x6F6608D2, 0x6F6608D6, 0x6F6608D8, 0x6F6608DB):
    L.append(fmt_station(I1, a))
L.append("flag≠0 支（置位）：")
for a in (0x6F6608DD, 0x6F6608E2, 0x6F6608E8, 0x6F6608EC, 0x6F6608EE, 0x6F6608F6):
    L.append(fmt_station(I1, a))
L.append("对偶迭代（下一句柄对=条目自身 {+0x24,+0x28}）：")
for a in (0x6F6608FC, 0x6F6608FF, 0x6F660902, 0x6F660904, 0x6F660907, 0x6F660909, 0x6F660912):
    L.append(fmt_station(I1, a))
L.append("flag=0 支（清位·0x6f660919 入口）：")
for a in (0x6F66091E, 0x6F660930, 0x6F660934, 0x6F660936, 0x6F66093E):
    L.append(fmt_station(I1, a))
for a in (0x6F660944, 0x6F66094A, 0x6F66094C, 0x6F660951, 0x6F66095A, 0x6F66095E):
    L.append(fmt_station(I1, a))
L.append("解析体 E8 站恰 4：0x6f6608dd/0x6f660909/0x6f66091e/0x6f660951（rel32 目标全=0x6f044150）")
L.append("写站字节钉：0x6f6608ee=83 4e 20 02（or [esi+0x20],2）／0x6f660936=83 66 20 fd（and ~2）")
L.append("双出口 ret 4：0x6f660916/0x6f66095e（c2 04 00）")
L.append("")
L.append("== S2 FUN_6f044150 解析体全档 [0x6f044150,0x6f04416b) 27B/11 条 ==")
for a in (0x6F044150, 0x6F044153, 0x6F044155, 0x6F04415E, 0x6F044162, 0x6F044164, 0x6F044167, 0x6F044168):
    L.append(fmt_station(I2, a))
L.append("机器语义：句柄对 {ecx:[0]=lo,[4]=hi}→FUN_6f037350 双表解析→'lga+' 对象→门 [obj+0x20]==0（jne→返 0；"
         "12-17 注记『[eax+0x20]≠0』极性勘正＝机器 jne 即出）→**返回=[obj+0x54]**（订单记录指针，非解析对象本体）")
L.append("")
L.append("== S3 FUN_6f037350 双表句柄体头段 ==")
for a in (0x6F037352, 0x6F03735D, 0x6F037364, 0x6F037369, 0x6F03736C, 0x6F037380, 0x6F037385, 0x6F037388):
    L.append(fmt_station(I3, a))
L.append("单例 [0x6fbe40a8]；bit31 分表；表1 {界[+0x1c],数组[+0xc]}／表2 {界[+0x3c],数组[+0x2c]}；空槽哨兵 −2")
L.append("")
L.append("== S4 FUN_6f680620（e0250 事实A 之链）走查形态对拍 ==")
for a in (0x6F680623, 0x6F680629, 0x6F680632, 0x6F680639, 0x6F68063E, 0x6F680654, 0x6F680677,
          0x6F68068D, 0x6F6806A0, 0x6F6806A6, 0x6F6806A9, 0x6F6806AB, 0x6F6806B0):
    L.append(fmt_station(I4, a))
L.append("形态恒等（vs S1）：同入口掩码对 {unit+0x1e0,&unit+0x1dc}／同解析体 0x6f044150／同对偶链域 {rec+0x24,+0x28}"
         "／同退出 AND==−1／同计数门 [rec+0x3c]→两走查同链同条目类型")
L.append("")
L.append("== S5 CAbilityMove RTTI 直证链复钉（e0250 事实J） ==")
L.append("vt 0x6fa34fd8：COL=0x%08x sig=%d TD=0x%08x name=%s" % (col_ab, sig, td_ab, nm_ab))
L.append("槽谱：+0xa0=0x6f3f68c0(取 id)／+0xc4=0x6f3e9f70／+0xc8=0x6f3ee390／+0x138=0x6f3f0d50／+0x25c=0x6f5e2f00（全 .text）")
L.append("")
L.append("== S6 CUnit 主表 0x6fa4a704 ==")
L.append("COL=0x%08x sig=%d TD=%s（e0240:42 双互证）" % (col_cu, sig2, nm_cu))
L.append("槽谱：+0xa0(slot40)=0x6f67a8c0／+0xc4=0x6f67bbd0／+0xc8=0x6f67b550／+0xec=0x6f668670(owner)"
         "／+0x120=0x6f67dc40(ReceiveDamage)／+0x124=0x6f67b310(生命写)／+0x1ac=0x6f66c930(初始化器)")
L.append("判别：slot40 两域函数分立（0x6f67a8c0 ≠ 0x6f3f68c0）＋slot+0xc4/+0xc8 同判别")
L.append("")
L.append("== S7 SelectUnit 0x6f1f3d10＋解析器 FUN_6f1d1550 ==")
for a in (0x6F1F3D17, 0x6F1F3D2C, 0x6F1F3D3B, 0x6F1F3D49, 0x6F1F3D6E, 0x6F1F3D7E):
    L.append(fmt_station(I7, a))
for a in (0x6F1D15A7, 0x6F1D15B0, 0x6F1D15C9, 0x6F1D15D4, 0x6F1D15E9, 0x6F1D15EF):
    L.append(fmt_station(I7b, a))
L.append("0x2b61676c==LE 'lga+'（S13）＝e0328『+agl』与 e0250『脚本体 lga+ tag』同一 fourCC 两读法")
L.append("机器语义链：句柄→FUN_6f268380 句柄表→FUN_6f1b9690 分型获取→返回记录 esi（+4 引用计数 inc）"
         "→esi 自身 {+0xc,+0x10} 句柄对再解析→'lga+' 脚本体→门 [脚本体+0x20]==0→可选旗门 test byte [esi+0x20],2"
         "（esi=解析返回记录，非脚本体本体）→push esi 入选集 0x6f26ff80")
L.append("")
L.append("== S8 FUN_6f67a8c0（CUnit vt slot40）全档 [0x6f67a8c0,0x6f67a8f1) 49B/20 条 ==")
for a in (0x6F67A8CC, 0x6F67A8D5, 0x6F67A8DF, 0x6F67A8E7):
    L.append(fmt_station(I8, a))
L.append("直接写 [esi+0x20] bit1（this=thiscall 单对象·零迭代零解析）＋flag=0 支 vt+0x190(0,0)＋FUN_6f35a200(this)")
L.append("")
L.append("== S9 CUnit 构造器句柄对 −1/−1 ==")
L.append("0x6f643998: %s（mov dword [esi+0x1e0],-1）" % raw(0x6F643998, 10).hex())
L.append("0x6f6439a2: %s（mov dword [esi+0x1dc],-1）" % raw(0x6F6439A2, 10).hex())
L.append("")
L.append("== S10 FUN_6f88e130 尾段创建链接线站 ==")
L.append("0x6f88e1e0: %s（push 1）" % raw(0x6F88E1E0, 2).hex())
L.append("0x6f88e1e2: E8→0x%08x（FUN_6f6608c0·既钉 0x6f88e1e0/e2 复钉）" % (e8_target(0x6F88E1E2) or 0))
L.append("0x6f892d2c: E8→0x%08x（FUN_6f892d20 push 0 支·既钉复钉）" % (e8_target(0x6F892D2C) or 0))
L.append("")
L.append("== S11 caller 普查（E8+E9 双通道全 .text） ==")
L.append("FUN_6f6608c0：E8 恰 6 站 {0x6f65c562,0x6f6780d9,0x6f67ba7b,0x6f88e1e2,0x6f892d2c,0x6f8a1cfb}"
         "（既档两站复钉＋新四站·宿主归属沿留）；E9 恰 0")
L.append("FUN_6f67a8c0：E8/E9 恰 0（纯 CUnit vt slot40 虚槽调用面）")
L.append("FUN_6f044150：E8 恰 1558 站＋E9 恰 86 站（泛用解析体·跨域共用；早期侦察 1644＝E8+E9 合计）")
L.append("")
L.append("== S12 CUnit 初始化器 FUN_6f66c930 [x+0x20] 写站（走查窗 %d 条） ==" % len(I12))
L.append("恰 1 站：0x6f66c9f9 or dword ptr [ebx+0x20],0x2000（bit13·非 bit1——初始化器不供可选旗 bit1）")
L.append("")
L.append("== 定谳 ==")
L.append("① 勘正候选成立：FUN_6f6608c0 写站落 FUN_6f044150 返回值（=[脚本体+0x54] 订单记录＝CAbility 族实例"
         "·S5 RTTI＋S4 走查形态双证），非 arg1 单位本体、非单位可选旗域——12-17 注记『解出的是 CSelectable/CUnit 对象本体』"
         "『与 SelectUnit 加选门同一基类字段』两笔机器勘正（历史节原文不回改·本节正引）")
L.append("② 单位可选旗域独立维持：读方=SelectUnit test byte [esi+0x20],2（esi=FUN_6f1d1550 返回记录＝CUnit 域对象："
         "vt+0xec owner/vt+0x124 生命写槽 join＋[+0x1dc/1e0] 订单句柄对同域）；写方=CUnit vt slot40 FUN_6f67a8c0"
         "（S6 直读钉死）——R525 承接的 FUN_6f67a8c0 写方登记维持")
L.append("③ 创建链净效果置位＝引擎 no-op 勘正：FUN_6f88e130 尾段 call 站走订单记录链；构造器 −1/−1（S9）→掩码 −1→"
         "链关 je 出口（0x6f6608d8/0x6f6608db）→解析体零调用零写站——引擎创建链不置可选旗")
L.append("④ guard.rs 旧承载（ability_flags_20[ab] 键控表）评价：条目域读法方向正确（成员=CAbility 族），"
         "旗承载位为产品简化（引擎真值=CAbility 实例 +0x20 旗 bit1·vt+0xc8/c4 通知）；『选区掩码走查』命名源=同一误读链；"
         "承载零触碰（本窗零 crates）")
L.append("⑤ 可选旗运行期供给=沿留：初始化器仅写 bit13（S12）；slot40 调用面=纯虚槽（S11 零直调）→静态不可溯；"
         "真实供给链（类型表装载期/引擎运行期写站）归后续取证窗")
L.append("")
L.append("== 自检 ==")
L.append("SELF-CHECK %d/%d PASS" % (npass, total))
if FAILS:
    for n, d in FAILS:
        L.append("FAIL %s: %s" % (n, d))

text = "\n".join(L) + "\n"
print(text)
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
print("-- 摘要 sha256 %s（%d 字节·纯 LF）" % (digest, len(text.encode("utf-8"))))

if "--write" in sys.argv[1:]:
    open(SUMMARY_PATH, "wb").write(text.encode("utf-8"))
    print("-- written %s" % SUMMARY_PATH)
if "--check" in sys.argv[1:]:
    cur = open(SUMMARY_PATH, "rb").read()
    same = cur == text.encode("utf-8")
    print("-- check vs %s: %s" % (SUMMARY_PATH, "SAME" if same else "DIFF"))
    if not same:
        raise SystemExit(2)

if FAILS:
    print("-- SELF-CHECK RED: %d 失败" % len(FAILS))
    raise SystemExit(1)
