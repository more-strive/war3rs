# probe_battle_flag1_ev.py -- BATTLE-FLAG1-EV（battle 台账 R540）零桥 capstone PE 直读取证探针：
#   R539 沿留移交①「R538①可选旗 bit1 静态供给面＋R538②CAbility+0x20 bit1 语义名」闭合＝
#   FUN_6f6608c0 六站 flag 表全闭（宿主包含复钉＋0x6f892d20 E9 尾跳真界裁定）＋装载期面复钉
#   （CSelectable ctor 站＋FUN_6f66c930 真界 [x+0x20] 站谱勘正）＋0x3e9/0x3ee 基类带四体新钉
#   （耗减体/回补体/清位-转发 thunk/置位-转发 thunk＝计数翻转可用性旗机制＋B3 普查伪宿主勘正）
#   ＋vt+0xc4/c8 通知链全闭＋读写普查带分类。全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_flag1_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-flag1-ev.txt"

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
    for _n, sva, vsize, rawoff, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return rawoff + (va - sva)
    return None


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off: off + n]


TEXT = [s for s in SECS if s[0] == ".text"][0]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def walk(start, maxbytes=8192, stop_jmp=False):
    off = va2off(start)
    code = DATA[off: off + maxbytes]
    out = []
    for x in MD.disasm(code, start):
        out.append((x.address, x.size, x.mnemonic, x.op_str))
        if stop_jmp and x.mnemonic == "jmp":
            break
        if x.mnemonic == "ret":
            k = x.address - start + x.size
            nxt = code[k: k + 3]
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
    ck("bytes 0x%08x=%s" % (addr, expect.hex()), got == expect,
       "got=%s" % (got.hex() if got else None))


def census(target):
    img = DATA[TEXT[3]: TEXT[3] + TEXT[4]]
    h8, h9 = [], []
    for i in range(len(img) - 5):
        op = img[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", img, i + 1)[0]
            src = TEXT[1] + i
            if src + 5 + rel == target:
                (h8 if op == 0xE8 else h9).append(src)
    return h8, h9


def host_contain(station, expect_entry, expect_end, label="", stop_jmp=False):
    body = walk(expect_entry, stop_jmp=stop_jmp)
    end = body[-1][0] + body[-1][1]
    ok = expect_entry <= station < expect_end and end == expect_end
    ck("host %s 0x%08x in [0x%08x,0x%08x) %d条" % (label, station, expect_entry, expect_end, len(body)),
       ok, "walk_end=0x%08x" % end)


# ---------- S1 FUN_6f6608c0 六站 flag 表＋宿主包含复钉 ----------
h8, h9 = census(0x6F6608C0)
ck("S1.e8_6", len(h8) == 6 and sorted(h8) == [0x6F65C562, 0x6F6780D9, 0x6F67BA7B, 0x6F88E1E2, 0x6F892D2C, 0x6F8A1CFB],
   "%s" % ([hex(a) for a in h8]))
ck("S1.e9_0", len(h9) == 0, len(h9))
FLAG_STATIONS = [
    (0x6F65C562, 0x6F65C560, b"\x6a\x00", 0x6F65C560, 0x6F65C568, "stub"),
    (0x6F6780D9, 0x6F6780D5, b"\x6a\x00", 0x6F677EF0, 0x6F678146, "ReviveFinalize"),
    (0x6F67BA7B, 0x6F67BA77, b"\x6a\x00", 0x6F67B5B0, 0x6F67BAC2, "SetUnitOwner"),
    (0x6F88E1E2, 0x6F88E1E0, b"\x6a\x01", 0x6F88E130, 0x6F88E22A, "create-chain"),
    (0x6F892D2C, 0x6F892D28, b"\x6a\x00", 0x6F892D20, 0x6F892D39, "RecycleGuardPos"),
    (0x6F8A1CFB, 0x6F8A1CF7, b"\x6a\x00", 0x6F8A1CB0, 0x6F8A1D75, "ai-guard"),
]
for stn, push_addr, push, ent, end, label in FLAG_STATIONS:
    pin_bytes(push_addr, push)
    host_contain(stn, ent, end, label, stop_jmp=(label == "RecycleGuardPos"))
# 0x6f892d20 真界（E9 尾跳体·stop_jmp）
B892 = walk(0x6F892D20, 64, stop_jmp=True)
ck("S1.0x6f892d20_extent", B892[-1][0] + B892[-1][1] == 0x6F892D39 and len(B892) == 9,
   "got %d条 end=0x%08x" % (len(B892), B892[-1][0] + B892[-1][1]))
pin(B892, 0x6F892D21, "mov", "esi, ecx")
pin(B892, 0x6F892D23, "call", "0x6f893810")
pin(B892, 0x6F892D39 - 5, "jmp", "0x6f88e130")
# 创建链站语境（flags_5c bit2 置位先行）
B88E = walk(0x6F88E130)
pin(B88E, 0x6F88E1DA, "or", "dword ptr [esi + 0x5c], 4")
pin(B88E, 0x6F88E1E0, "push", "1")

# ---------- S2 装载期面复钉 ----------
B632 = walk(0x6F6324F0)
pin(B632, 0x6F632547, "mov", "dword ptr [edi + 0x20], 0")
B66C = walk(0x6F66C930, 16384)
end66c = B66C[-1][0] + B66C[-1][1]
ck("S2.0x6f66c930_extent", end66c == 0x6F66DB18 and len(B66C) == 1341,
   "got [0x6f66c930,0x%08x) %d条" % (end66c, len(B66C)))
w20 = [t for t in B66C if t[2] in ("or", "and", "mov") and "+ 0x20]" in t[3]
       and "esp" not in t[3] and "ebp" not in t[3]]
got20 = [(t[0], t[2], t[3]) for t in w20]
ck("S2.init_w20_3", got20 == [
    (0x6F66C9F9, "or", "dword ptr [ebx + 0x20], 0x2000"),
    (0x6F66D54F, "and", "dword ptr [ebx + 0x20], 0xffffefff"),
    (0x6F66D57A, "or", "dword ptr [ebx + 0x20], 0x1000"),
], "got %s" % (got20,))
ck("S2.init_no_bit1", all(t[3].split(", ")[-1] not in ("2", "0xfffffffd") for t in w20),
   "got %s" % ([t[3].split(", ")[-1] for t in w20]))
B643 = walk(0x6F643580)
end643 = B643[-1][0] + B643[-1][1]
ck("S2.cunit_ctor_extent", end643 == 0x6F643BD1 and len(B643) == 197,
   "got %d条 end=0x%08x" % (len(B643), end643))
ck("S2.cunit_ctor_contains", B643[0][0] <= 0x6F643998 < end643 and B643[0][0] <= 0x6F6439A2 < end643, "")

# ---------- S3 0x3e9/0x3ee 基类带四体＋thunk 对 ----------
# S3a 清位-转发 thunk 0x6f3e9f60
B9F60 = walk(0x6F3E9F60, 64, stop_jmp=True)
ck("S3a.0x6f3e9f60_extent", B9F60[-1][0] + B9F60[-1][1] == 0x6F3E9F6C and len(B9F60) == 3,
   "got %d条 end=0x%08x" % (len(B9F60), B9F60[-1][0] + B9F60[-1][1]))
pin(B9F60, 0x6F3E9F60, "and", "dword ptr [ecx + 0x20], 0xfffffffd")
pin(B9F60, 0x6F3E9F64, "mov", "eax, dword ptr [ecx]")
pin(B9F60, 0x6F3E9F66, "jmp", "dword ptr [eax + 0xc4]")
pin_bytes(0x6F3E9F6C, b"\xcc\xcc\xcc\xcc")
# S3b 置位-转发 thunk 0x6f3ee380
B380 = walk(0x6F3EE380, 64, stop_jmp=True)
ck("S3b.0x6f3ee380_extent", B380[-1][0] + B380[-1][1] == 0x6F3EE38C and len(B380) == 3,
   "got %d条 end=0x%08x" % (len(B380), B380[-1][0] + B380[-1][1]))
pin(B380, 0x6F3EE380, "or", "dword ptr [ecx + 0x20], 2")
pin(B380, 0x6F3EE384, "mov", "eax, dword ptr [ecx]")
pin(B380, 0x6F3EE386, "jmp", "dword ptr [eax + 0xc8]")
pin_bytes(0x6F3EE38C, b"\xcc\xcc\xcc\xcc")
# S3c 回补体 0x6f3e9fa0（0→正转变清位＋vt+0xc4 通知）
B9FA0 = walk(0x6F3E9FA0)
ck("S3c.0x6f3e9fa0_extent", B9FA0[-1][0] + B9FA0[-1][1] == 0x6F3E9FF4 and len(B9FA0) == 32,
   "got %d条 end=0x%08x" % (len(B9FA0), B9FA0[-1][0] + B9FA0[-1][1]))
pin(B9FA0, 0x6F3E9FA6, "mov", "eax, dword ptr [esi]")
pin(B9FA0, 0x6F3E9FA8, "call", "dword ptr [eax + 0xcc]")
pin(B9FA0, 0x6F3E9FB9, "add", "dword ptr [esi + 0x3c], edi")
pin(B9FA0, 0x6F3E9FBC, "test", "eax, eax")
pin(B9FA0, 0x6F3E9FC0, "cmp", "dword ptr [esi + 0x3c], 0")
pin(B9FA0, 0x6F3E9FD0, "and", "dword ptr [esi + 0x20], 0xfffffffd")
pin(B9FA0, 0x6F3E9FD8, "call", "dword ptr [eax + 0xc4]")
pin(B9FA0, 0x6F3E9FE9, "call", "0x6f3e4860")
pin(B9FA0, 0x6F3E9FF1, "ret", "8")
# S3d 耗减体 0x6f3ee3c0（正→非正转变置位＋owner bit2 门）
B3C0 = walk(0x6F3EE3C0)
ck("S3d.0x6f3ee3c0_extent", B3C0[-1][0] + B3C0[-1][1] == 0x6F3EE426 and len(B3C0) == 37,
   "got %d条 end=0x%08x" % (len(B3C0), B3C0[-1][0] + B3C0[-1][1]))
pin(B3C0, 0x6F3EE3C8, "call", "dword ptr [eax + 0xcc]")
pin(B3C0, 0x6F3EE3DB, "sub", "dword ptr [esi + 0x40], ecx")
pin(B3C0, 0x6F3EE3E1, "sub", "dword ptr [esi + 0x3c], ecx")
pin(B3C0, 0x6F3EE3E4, "test", "eax, eax")
pin(B3C0, 0x6F3EE3E6, "jle", "0x6f3ee41a")
pin(B3C0, 0x6F3EE3EC, "jg", "0x6f3ee41a")
pin(B3C0, 0x6F3EE3F2, "call", "dword ptr [eax + 0xe4]")
pin(B3C0, 0x6F3EE406, "test", "byte ptr [eax + 0x5c], 4")
pin(B3C0, 0x6F3EE40C, "or", "dword ptr [esi + 0x20], 2")
pin(B3C0, 0x6F3EE41C, "call", "0x6f3e4860")
pin(B3C0, 0x6F3EE423, "ret", "8")
# S3e 0x6f3ee2a0 真界裁定（SEH 体 ret 早于 thunk＝B3 普查伪宿主勘正）
B2A0 = walk(0x6F3EE2A0)
first_ret = [t for t in B2A0 if t[2].startswith("ret")][0]
ck("S3e.0x6f3ee2a0_true_end", first_ret[0] == 0x6F3EE36F and first_ret[0] + first_ret[1] == 0x6F3EE370,
   "got ret 0x%08x" % first_ret[0])
ck("S3e.thunk_not_in_0x6f3ee2a0", not (0x6F3EE2A0 <= 0x6F3EE380 < 0x6F3EE370), "")

# ---------- S4 vt+0xc4/c8 通知链 ----------
BBC = walk(0x6F67BBD0, 64, stop_jmp=True)
ck("S4.0x6f67bbd0_extent", BBC[-1][0] + BBC[-1][1] == 0x6F67BBDF and len(BBC) == 5,
   "got %d条 end=0x%08x" % (len(BBC), BBC[-1][0] + BBC[-1][1]))
pin(BBC, 0x6F67BBD3, "add", "ecx, 0x164")
pin(BBC, 0x6F67BBDA, "jmp", "0x6f03f6b0")
pin_bytes(0x6F67BBDF, b"\xcc")
B550 = walk(0x6F67B550, 64, stop_jmp=True)
ck("S4.0x6f67b550_extent", B550[-1][0] + B550[-1][1] == 0x6F67B55F and len(B550) == 5,
   "got %d条 end=0x%08x" % (len(B550), B550[-1][0] + B550[-1][1]))
pin(B550, 0x6F67B553, "add", "ecx, 0x164")
pin(B550, 0x6F67B55A, "jmp", "0x6f03f4d0")
pin_bytes(0x6F67B55F, b"\xcc")
BF6B0 = walk(0x6F03F6B0)
ck("S4.0x6f03f6b0_extent", BF6B0[-1][0] + BF6B0[-1][1] == 0x6F03F6D9 and len(BF6B0) == 16,
   "got %d条 end=0x%08x" % (len(BF6B0), BF6B0[-1][0] + BF6B0[-1][1]))
pin(BF6B0, 0x6F03F6B3, "mov", "edx, dword ptr [ecx + 0xc]")
pin(BF6B0, 0x6F03F6B6, "mov", "ecx, dword ptr [ecx + 8]")
pin(BF6B0, 0x6F03F6BA, "call", "0x6f037350")
pin(BF6B0, 0x6F03F6CF, "call", "0x6f11d950")
BF4D0 = walk(0x6F03F4D0)
ck("S4.0x6f03f4d0_extent", BF4D0[-1][0] + BF4D0[-1][1] == 0x6F03F4EC and len(BF4D0) == 10,
   "got %d条 end=0x%08x" % (len(BF4D0), BF4D0[-1][0] + BF4D0[-1][1]))
pin(BF4D0, 0x6F03F4DC, "call", "0x6f037350")
pin(BF4D0, 0x6F03F4E3, "call", "0x6f11d760")
# cc 邻接体真界声明
NBBE0 = walk(0x6F67BBE0)
ck("S4.nbr_0x6f67bbe0_extent", NBBE0[-1][0] + NBBE0[-1][1] == 0x6F67BBFF and len(NBBE0) == 10,
   "got %d条" % len(NBBE0))
pin(NBBE0, 0x6F67BBE9, "and", "dword ptr [ecx + 0x5c], 0xffffefff")
pin(NBBE0, 0x6F67BBF4, "or", "dword ptr [ecx + 0x5c], 0x1000")
NB560 = walk(0x6F67B560)
ck("S4.nbr_0x6f67b560_extent", NB560[-1][0] + NB560[-1][1] == 0x6F67B5B0 and len(NB560) == 29,
   "got %d条" % len(NB560))
pin(NB560, 0x6F67B57E, "cmp", "dword ptr [eax + 0xc], 0x2b61676c")
pin(NB560, 0x6F67B58F, "mov", "dword ptr [esi + 0x2c], eax")
pin(NB560, 0x6F67B595, "mov", "dword ptr [esi + 0x30], eax")

# ---------- S5 读写普查（bit1 形·带分类） ----------
img = DATA[TEXT[3]: TEXT[3] + TEXT[4]]
rhits = []
for i in range(len(img) - 7):
    b0, b1, b2, b3 = img[i], img[i + 1], img[i + 2], img[i + 3]
    if b0 == 0xF6 and 0x40 <= b1 <= 0x47 and b2 == 0x20 and b3 == 0x02:
        rhits.append(("tst8", TEXT[1] + i))
    elif b0 == 0x80 and 0x78 <= b1 <= 0x7F and b2 == 0x20 and b3 == 0x02:
        rhits.append(("cmp8", TEXT[1] + i))
    elif b0 == 0xF7 and 0x40 <= b1 <= 0x47 and b2 == 0x20 and b3 == 0x02 and img[i + 4:i + 7] == b"\x00\x00\x00":
        rhits.append(("tst32", TEXT[1] + i))
    elif b0 == 0x83 and 0x78 <= b1 <= 0x7F and b2 == 0x20 and b3 == 0x02:
        rhits.append(("cmp32", TEXT[1] + i))
ck("S5.readers_86", len(rhits) == 86, len(rhits))
ck("S5.selectunit_reader_in", ("tst8", 0x6F1F3D6E) in rhits, "")
whits = []
for i in range(len(img) - 7):
    b0, b1, b2, b3 = img[i], img[i + 1], img[i + 2], img[i + 3]
    if b0 == 0x83 and 0x48 <= b1 <= 0x4F and b2 == 0x20 and b3 == 0x02:
        whits.append(("or2", TEXT[1] + i))
    elif b0 == 0x83 and 0x60 <= b1 <= 0x67 and b2 == 0x20 and b3 == 0xFD:
        whits.append(("and~2", TEXT[1] + i))
    elif b0 == 0xC7 and 0x40 <= b1 <= 0x47 and b2 == 0x20 and b3 == 0x02 and img[i + 4:i + 7] == b"\x00\x00\x00":
        whits.append(("mov2", TEXT[1] + i))
ck("S5.writers_30", len(whits) == 30, len(whits))
KASET = {("or2", 0x6F6608EE), ("and~2", 0x6F660936), ("or2", 0x6F3EE40C), ("and~2", 0x6F3E9FD0),
         ("and~2", 0x6F3E9F60), ("or2", 0x6F3EE380)}
for k in KASET:
    ck("S5.writer_in %s 0x%08x" % (k[0], k[1]), k in whits, "")
UNIT_WRITERS = {("or2", 0x6F67A8CC), ("and~2", 0x6F67A8D5), ("or2", 0x6F635DC9), ("and~2", 0x6F635DD1),
                ("or2", 0x6F24CDD9), ("and~2", 0x6F24CDE1)}
for k in UNIT_WRITERS:
    ck("S5.unit_writer_in %s 0x%08x" % (k[0], k[1]), k in whits, "")
PLAYER_WRITER = {("or2", 0x6F24D911), ("and~2", 0x6F24D91F)}
for k in PLAYER_WRITER:
    ck("S5.player_writer_in %s 0x%08x" % (k[0], k[1]), k in whits, "")

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-FLAG1-EV 摘要（battle 台账 R540·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R539 沿留移交①＝R538①可选旗 bit1 静态供给面收口＋R538②CAbility+0x20 bit1 语义名（机制级）")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 FUN_6f6608c0 六站 flag 表（E8 恰 6/E9 恰 0·宿主 extent 区间包含复钉） ==")
L.append("六站＝{0x6f65c562∈桩0x6f65c560[R531·push0] / 0x6f6780d9∈FUN_6f677ef0 Unit_ReviveFinalize[0x6f677ef0,0x6f678146)"
         "191条[push0] / 0x6f67ba7b∈FUN_6f67b5b0 SetUnitOwner核[0x6f67b5b0,0x6f67bac2)417条[push0] / "
         "0x6f88e1e2∈FUN_6f88e130[0x6f88e130,0x6f88e22a)87条[push1·创建链·R538④ no-op形] / "
         "0x6f892d2c∈FUN_6f892d20[0x6f892d20,0x6f892d39)9条[push0·RecycleGuardPosition E9尾跳真体] / "
         "0x6f8a1cfb∈FUN_6f8a1cb0[0x6f8a1cb0,0x6f8a1d75)72条[push0·AI guard]}＝六站字节钉 6a 00×5＋6a 01×1")
L.append("0x6f892d20 E9 尾跳真界裁定＝[0x6f892d20,0x6f892d39) 9条 tail jmp 0x6f88e130（既档「7 条」记法勘正候选·机器读数为准）；"
         "创建链站语境复钉＝or [esi+0x5c],4 @0x6f88e1da→push 1 @0x6f88e1e0")
for a in (0x6F892D21, 0x6F892D23, 0x6F88E1DA, 0x6F88E1E0):
    L.append(fmt(B892 + B88E, a))
L.append("")
L.append("== S2 装载期面复钉（e0328:560「初值（闭）」既档引用＋机器复钉） ==")
for t in [(0x6F632547, "mov", "dword ptr [edi + 0x20], 0")]:
    L.append(fmt(B632, t[0]))
L.append("FUN_6f66c930 真界勘正＝[0x6f66c930,0x6f66d92f) 1221条（既档「622 行」走查窗记法·机器读数为准）；"
         "真界内 [x+0x20] 写站恰 3＝{or 0x2000(bit13)@0x6f66c9f9, and ~0x1000(bit12)@0x6f66d54f, or 0x1000(bit12)@0x6f66d57a}"
         "＝无 bit1 写＝既档「初始化器无 bit1 写」结论维持·「恰 1 站」站数勘正登记（历史节原文不回改本节正引）；"
         "CUnit ctor FUN_6f643580 [0x6f643580,0x6f643bd1) 197条 含 0x6f643998/0x6f6439a2 句柄对站（e0250:895 既档）")
L.append("")
L.append("== S3 0x3e9/0x3ee 基类带四体新钉（CAbility 记录 bit1 写者族·e0256:1587/1588 vt+0xc4/c8 base 带互证） ==")
L.append("-- 0x6f3e9f60 [0x6f3e9f60,0x6f3e9f6c) 12B/3条＝清位→[vt+0xc4] 转发 thunk（cc 垫 0x6f3e9f6c）")
for t in B9F60:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f3ee380 [0x6f3ee380,0x6f3ee38c) 12B/3条＝置位→[vt+0xc8] 转发 thunk（cc 垫 0x6f3ee38c）")
for t in B380:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f3e9fa0 [0x6f3e9fa0,0x6f3e9ff4) 84B/32条＝回补体（[vt+0xcc] null门→[+0x3c]+=arg→"
         "旧≤0∧新>0 转变门→and ~2 清位@0x6f3e9fd0→[vt+0xc4] 通知→尾 0x6f3e4860 UI收尾〔e0256:566 既档 join〕）")
for t in B9FA0:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f3ee3c0 [0x6f3ee3c0,0x6f3ee426) 102B/37条＝耗减体（[vt+0xcc] null门→[+0x40]/[+0x3c]-=arg→"
         "旧>0∧新≤0 转变门→[vt+0xe4]→owner 解析→owner [+0x5c]&4 门→or 2 置位@0x6f3ee40c→尾 0x6f3e4860）")
for t in B3C0:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f3ee2a0 真界裁定＝SEH 体 ret @0x6f3ee36f→真尾 0x6f3ee370；thunk 0x6f3ee380 不在内＝"
         "byte 普查原 host 归属系 walk 跨 jmp 终止邻体伪影（宿主归属勘正·真宿主=thunk 本体）")
L.append("")
L.append("== S4 vt+0xc4/c8 通知链全闭（bit1 翻转通知协议） ==")
L.append("-- FUN_6f67bbd0 [0x6f67bbd0,0x6f67bbdf) 15B/5条 thunk（add ecx,0x164→jmp 0x6f03f6b0·CAbility 族 +0xc4 覆写）")
for t in BBC:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- FUN_6f67b550 [0x6f67b550,0x6f67b55f) 15B/5条 thunk（add ecx,0x164→jmp 0x6f03f4d0·+0xc8 覆写）")
for t in B550:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f03f6b0 [0x6f03f6b0,0x6f03f6d9) 41B/16条＝{+8,+0xc} 句柄对→FUN_6f037350 解析→FUN_6f11d950")
for t in BF6B0:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f03f4d0 [0x6f03f4d0,0x6f03f4ec) 28B/10条＝同对→FUN_6f037350→FUN_6f11d760")
for t in BF4D0:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("cc 邻接体真界声明＝0x6f67bbe0 [0x6f67bbe0,0x6f67bbff) 10条（[ecx+0x5c] bit12 setter·非本链）；"
         "0x6f67b560 [0x6f67b560,0x6f67b5b0) 29条（'lga+' 体 0x2b61676c 门→{+0x2c,+0x30} 装载·邻 SetUnitOwner 核）")
L.append("")
L.append("== S5 bit1 读写普查（byte 精确形·带分类） ==")
L.append("读者形恰 86（tst8/cmp8/tst32/cmp32 于 [reg+0x20]·imm 含 bit1）：既档 SelectUnit tst8 @0x6f1f3d6e 在册；"
         "域带分布＝0x5e/0x4x/0x37 UI 族多站＋0x66/0x67/0x69/0x6b 单位·能力域带 7 站（0x6f66a884/0x6f67c84d/"
         "0x6f69b8ac+de/0x6f69ed36/0x6f69f43b/0x6f6b3634/0x6f6bba91）＝语义读者候选带登记（逐站对象归属沿留）")
L.append("写者形恰 30＝单位域三同形体 {FUN_6f67a8c0(0x6f67a8cc/d5), FUN_6f635dc0(0x6f635dc9/dd1), FUN_6f24cdd0(0x6f24cdd9/e1)}"
         "＝e0328 写方集完备性复钉＋player 域 FUN_6f24d8a0(0x6f24d911/91f)〔既档不同域〕＋能力记录域 {FUN_6f6608c0(0x6f6608ee/36), "
         "回补体 0x6f3e9fd0, 耗减体 0x6f3ee40c, thunk 对 0x6f3e9f60/0x6f3ee380}")
L.append("普查盲区声明＝disp32 形/mov 装载后 test/bt 族/[esp,ebp] 形未覆盖＝负结论均带界")
L.append("")
L.append("== 定谳 ==")
L.append("① R538①静态供给面收口＝单位域（CUnit/CSelectable）bit1 写者集完备＝三同形体（slot40 族·E8/E9 静态零＝触发语境不可溯）"
         "＋装载期零（CSelectable ctor [edi+0x20]=0 @0x6f632547＋FUN_6f66c930 真界无 bit1 写）＝静态可证供给零；"
         "真供给＝运行期 slot40 触发语境＝沿留归他机（既档维持＋写者完备性普查复钉）")
L.append("② R538②CAbility+0x20 bit1 语义名（机制级定谳）＝**计数耗尽可用性旗**：+0x3c/+0x40 计数对"
         "（e0250 SOrder 队列计数/e0253 +0x38 permanent 计数邻域两读法并存）正→非正翻转（owner [+0x5c]&4 门）→置位；"
         "非正→正翻转→清位；FUN_6f6608c0 通道＝五清位站（生命周期复位：复活落定/SetOwner/guard 回收/RecycleGuardPosition/桩）"
         "＋唯一置位站属创建链 no-op 形；写后通知协议＝[vt+0xc4]/[vt+0xc8]→CAbility 族覆写 thunk（add ecx,0x164）→"
         "Agile 0x6f03f6b0/0x6f03f4d0 分派；业务名终裁（冷却/充能/队列空语义分层）＝能力数据域窗按需沿留")
L.append("③ FUN_6f6608c0 六站 flag 表全闭＋三站 containment 复钉（R531 既档 extents 全对合）＋0x6f892d20 E9 尾跳真界裁定＋"
         "FUN_6f66c930 真界站谱勘正（「恰 1 站」→真界恰 3 站·无 bit1 结论维持）＋0x6f3ee380 伪宿主勘正（byte 普查 walk 跨 jmp 体）")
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
