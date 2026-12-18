# probe_battle_carry4_ev.py -- BATTLE-CARRY4-EV（battle 台账 R534）零桥 capstone PE 直读取证探针：
#   R533 沿留移交①「ai+0x2d0 旗 dword bit8=0x100 语义名」闭合＝语义名定谳（GroupTimedLife·e0330:102
#   16 枚表既档 join＋C07 真字节既档 join）＋写方 own-body 全转录（0x6f890a90 AI VM 真实现·体级补全）
#   ＋0x6f8944e0 直传型原语新登记＋CAiPlayer::Init 初值站 extent 钉＋全库 [reg+0x2d0] imm32 站谱普查。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry4_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry4-ev.txt"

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
    s = DATA[_tbl + 40 * i : _tbl + 40 * (i + 1)]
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
    return None if off is None else DATA[off : off + n]


TEXT = [s for s in SECS if s[0] == ".text"][0]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def walk(start, maxbytes):
    off = va2off(start)
    code = DATA[off : off + maxbytes]
    out = []
    for x in MD.disasm(code, start):
        out.append((x.address, x.size, x.mnemonic, x.op_str))
        if x.mnemonic == "ret":
            k = x.address - start + x.size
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
    ck("bytes 0x%08x=%s" % (addr, expect.hex()), got == expect,
       "got=%s" % (got.hex() if got else None))


def census(target):
    img = DATA[TEXT[3] : TEXT[3] + TEXT[4]]
    h8, h9 = [], []
    for i in range(len(img) - 5):
        op = img[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", img, i + 1)[0]
            src = TEXT[1] + i
            if src + 5 + rel == target:
                (h8 if op == 0xE8 else h9).append(src)
    return h8, h9


def dword_refs(target):
    tb = struct.pack("<I", target)
    out = []
    for _n, sva, vsize, rawoff, rsize in SECS:
        img = DATA[rawoff : rawoff + rsize]
        pos = 0
        while True:
            j = img.find(tb, pos)
            if j < 0:
                break
            out.append((sva + j, _n))
            pos = j + 1
    return out


def start_verified(station):
    """站址起点核验：从站址前 k 字节各起一次线性解码，站址须作为某次解码的指令起点出现。"""
    for k in range(1, 17):
        base = station - k
        off = va2off(base)
        if off is None:
            continue
        code = DATA[off : off + 64]
        addrs = set()
        for x in MD.disasm(code, base):
            addrs.add(x.address)
            if x.address > station:
                break
        if station in addrs:
            return True
    return False


# ---------- S1 R533 既钉读站复钉（FUN_6f8a1cb0） ----------
I1 = walk(0x6F8A1CB0, 512)
end1 = I1[-1][0] + I1[-1][1]
ck("S1.extent", end1 == 0x6F8A1D75 and len(I1) == 72 and end1 - 0x6F8A1CB0 == 197,
   "got [0x6f8a1cb0,0x%08x) %d条" % (end1, len(I1)))
pin(I1, 0x6F8A1D23, "test", "dword ptr [ebx + 0x2d0], 0x100")
pin(I1, 0x6F8A1D31, "call", "0x6f89b3c0")
pin(I1, 0x6F8A1D43, "call", "0x6f8aa520")
pin(I1, 0x6F8A1D72, "ret", "4")

# ---------- S2 0x6f890a90 AI VM GroupTimedLife 真实现 own-body 全转录（61B/19 条） ----------
I2 = walk(0x6F890A90, 512)
end2 = I2[-1][0] + I2[-1][1]
ck("S2.extent", end2 == 0x6F890ACD and len(I2) == 19 and end2 - 0x6F890A90 == 61,
   "got [0x6f890a90,0x%08x) %d条" % (end2, len(I2)))
pin(I2, 0x6F890A93, "mov", "ecx, dword ptr [0x6fbf1854]")
pin(I2, 0x6F890A99, "add", "ecx, 0x2c")
pin(I2, 0x6F890A9C, "mov", "eax, dword ptr [ecx + 4]")
pin(I2, 0x6F890A9F, "and", "eax, dword ptr [ecx]")
pin(I2, 0x6F890AA1, "cmp", "eax, -1")
pin(I2, 0x6F890AA4, "jne", "0x6f890aaa")
pin(I2, 0x6F890AA6, "xor", "eax, eax")
pin(I2, 0x6F890AAA, "call", "0x6f044150")
pin(I2, 0x6F890AAF, "cmp", "dword ptr [ebp + 8], 0")
pin(I2, 0x6F890AB3, "je", "0x6f890ac1")
pin(I2, 0x6F890AB5, "or", "dword ptr [eax + 0x2d0], 0x100")
pin(I2, 0x6F890ABF, "pop", "ebp")
pin(I2, 0x6F890AC0, "ret", "")
pin(I2, 0x6F890AC1, "and", "dword ptr [eax + 0x2d0], 0xfffffeff")
pin(I2, 0x6F890ACB, "pop", "ebp")
pin(I2, 0x6F890ACC, "ret", "")
ck("S2.tail_cc3", raw(0x6F890ACD, 3) == b"\xcc\xcc\xcc",
   (raw(0x6F890ACD, 3) or b"").hex())
pin_bytes(0x6F890AD0, bytes.fromhex("558bec"))

# ---------- S3 0x6f8944e0 thiscall 直传型开关 setter（37B/10 条·双出口无缝续体）＋0x6f8944d0 掩码参数化原语 ----------
I3 = walk(0x6F8944E0, 512)
end3 = I3[-1][0] + I3[-1][1]
ck("S3.extent", end3 == 0x6F894505 and len(I3) == 10 and end3 - 0x6F8944E0 == 37,
   "got [0x6f8944e0,0x%08x) %d条" % (end3, len(I3)))
pin(I3, 0x6F8944E3, "cmp", "dword ptr [ebp + 8], 0")
pin(I3, 0x6F8944E7, "je", "0x6f8944f7")
pin(I3, 0x6F8944E9, "or", "dword ptr [ecx + 0x2d0], 0x100")
pin(I3, 0x6F8944F3, "pop", "ebp")
pin(I3, 0x6F8944F4, "ret", "4")
pin(I3, 0x6F8944F7, "and", "dword ptr [ecx + 0x2d0], 0xfffffeff")
pin(I3, 0x6F894501, "pop", "ebp")
pin(I3, 0x6F894502, "ret", "4")
I3B = walk(0x6F8944D0, 64)
end3b = I3B[-1][0] + I3B[-1][1]
ck("S3b.extent", end3b == 0x6F8944E0 and len(I3B) == 6 and end3b - 0x6F8944D0 == 16,
   "got [0x6f8944d0,0x%08x) %d条" % (end3b, len(I3B)))
pin(I3B, 0x6F8944D3, "mov", "eax, dword ptr [ebp + 8]")
pin(I3B, 0x6F8944D6, "or", "dword ptr [ecx + 0x2d0], eax")
pin(I3B, 0x6F8944DD, "ret", "4")
# 族面活形对照＝0x6f894510（0x20·SetGroupsFlee·null 线程守卫形）
I3C = walk(0x6F894510, 128)
pin(I3C, 0x6F894513, "mov", "eax, dword ptr [0x6fbf1854]")
pin(I3C, 0x6F894518, "test", "eax, eax")
pin(I3C, 0x6F894538, "or", "dword ptr [eax + 0x2d0], 0x20")
pin(I3C, 0x6F894541, "and", "dword ptr [eax + 0x2d0], 0xffffffdf")

# ---------- S4 CAiPlayer::Init extent＋初值站（e0330:42 点名 extent 补钉·e0330:58 机器 join） ----------
I4 = walk(0x6F89CA20, 1024)
end4 = I4[-1][0] + I4[-1][1]
ck("S4.extent", end4 == 0x6F89CBA6 and len(I4) == 85 and end4 - 0x6F89CA20 == 390,
   "got [0x6f89ca20,0x%08x) %d条" % (end4, len(I4)))
pin(I4, 0x6F89CAA2, "mov", "dword ptr [esi + 0x2d0], 0")
pin(I4, 0x6F89CADE, "cmp", "eax, 0xc")
pin(I4, 0x6F89CAE1, "je", "0x6f89caed")
pin(I4, 0x6F89CAE3, "or", "dword ptr [esi + 0x2d0], 0x80181")
pin(I4, 0x6F89CBA3, "ret", "4")
pin_bytes(0x6F89CBB0, bytes.fromhex("558bec"))

# ---------- S5 caller/dword 引用普查 ----------
for tgt, e8, e9 in ((0x6F890A90, 0, 0), (0x6F8944E0, 0, 0), (0x6F8944D0, 0, 0)):
    h8, h9 = census(tgt)
    ck("S5.0x%08x_e8_%d" % (tgt, e8), len(h8) == e8, len(h8))
    ck("S5.0x%08x_e9_%d" % (tgt, e9), len(h9) == e9, len(h9))
refs_a90 = dword_refs(0x6F890A90)
ck("S5.0x6f890a90_dword_1", len(refs_a90) == 1 and refs_a90[0][0] == 0x6F8932A3
   and refs_a90[0][1] == ".text", str([(hex(a), n) for a, n in refs_a90]))
ck("S5.0x6f8944e0_dword_0", len(dword_refs(0x6F8944E0)) == 0, "nonzero")
ck("S5.0x6f8944d0_dword_0", len(dword_refs(0x6F8944D0)) == 0, "nonzero")

# ---------- S6 全库 [reg+0x2d0] imm32 站谱普查（81/F7/C7 形·起点核验） ----------
img = DATA[TEXT[3] : TEXT[3] + TEXT[4]]
tva = TEXT[1]
hits = []
for i in range(len(img) - 10):
    op = img[i]
    if op not in (0x81, 0xF7, 0xC7):
        continue
    modrm = img[i + 1]
    if (modrm & 0xC0) != 0x80:
        continue
    rm = modrm & 7
    do = i + 3 if rm == 4 else i + 2
    if struct.unpack_from("<I", img, do)[0] != 0x2D0:
        continue
    regf = (modrm >> 3) & 7
    imm = struct.unpack_from("<I", img, do + 4)[0]
    hits.append((tva + i, op, regf, imm))
ck("S6.total_79", len(hits) == 79, len(hits))
ai_band = [h for h in hits if 0x6F890000 <= h[0] < 0x6F8B0000]
ck("S6.ai_band_69", len(ai_band) == 69, len(ai_band))
ck("S6.off_band_10", len(hits) - len(ai_band) == 10, len(hits) - len(ai_band))
for va, _op, _regf, _imm in hits:
    ck("S6.start_ok_0x%08x" % va, start_verified(va), "not instruction start")
bit8_or = sorted(h[0] for h in hits if h[3] == 0x100 and h[1] == 0x81 and h[2] == 1)
ck("S6.or0x100_2", bit8_or == [0x6F890AB5, 0x6F8944E9],
   str([hex(x) for x in bit8_or]))
bit8_and = sorted(h[0] for h in hits if h[3] == 0xFFFFFEFF and h[1] == 0x81 and h[2] == 4)
ck("S6.andclr_2", bit8_and == [0x6F890AC1, 0x6F8944F7],
   str([hex(x) for x in bit8_and]))
bit8_test = sorted(h[0] for h in hits if h[3] == 0x100 and h[1] == 0xF7 and h[2] == 0)
ck("S6.test0x100_1", bit8_test == [0x6F8A1D23], str([hex(x) for x in bit8_test]))
init_or = sorted(h[0] for h in hits if h[3] == 0x80181 and h[1] == 0x81 and h[2] == 1)
ck("S6.or0x80181_1", init_or == [0x6F89CAE3], str([hex(x) for x in init_or]))
pin_bytes(0x6F890AB5, bytes.fromhex("8188d002000000010000"))
pin_bytes(0x6F8944E9, bytes.fromhex("8189d002000000010000"))
pin_bytes(0x6F8A1D23, bytes.fromhex("f783d002000000010000"))
pin_bytes(0x6F89CAE3, bytes.fromhex("818ed002000081010800"))

# ---------- S7 0x6f70a0c0 语法检查器统一空桩（e0330 Q1 既档复钉·字节钉） ----------
pin_bytes(0x6F70A0C0, bytes.fromhex("33c0c3"))
ck("S7.stub_pad_int3", raw(0x6F70A0C3, 4) == b"\xcc\xcc\xcc\xcc",
   (raw(0x6F70A0C3, 4) or b"").hex())

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRY4-EV 摘要（battle 台账 R534·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R533 沿留移交①「ai+0x2d0 旗 dword bit8=0x100 语义名」闭合（语义名定谳＋写方体级＋站谱普查）")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 R533 既钉读站复钉（FUN_6f8a1cb0 extent 197B/72 条零重证） ==")
for a in (0x6F8A1D23, 0x6F8A1D31, 0x6F8A1D43, 0x6F8A1D72):
    L.append(fmt(I1, a))
L.append("")
L.append("== S2 FUN_6f890a90 own-body 全转录 [0x6f890a90,0x6f890acd) 61B/19 条（AI VM GroupTimedLife 真实现·体级补全） ==")
L.append("  形＝当前线程取 ai（[0x6fbf1854]+0x2c CAgentPtr·无 null 守卫＝e0330 N33 陷阱既档对合）→arg 开关：")
for t in I2:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("  尾后 cc×3＋邻体头 0x6f890ad0（55 8b ec 序言边界钉）；写站对 A＝{0x6f890ab5 or 0x100, 0x6f890ac1 and 0xfffffeff}")
L.append("")
L.append("== S3 FUN_6f8944e0 thiscall 直传型 bit8 开关 setter [0x6f8944e0,0x6f894505) 37B/10 条（双出口无缝续体） ==")
for t in I3:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("  FUN_6f8944d0 掩码参数化 or 原语 [0x6f8944d0,0x6f8944e0) 16B/6 条：")
for t in I3B:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("  族面活形对照＝FUN_6f894510（0x20·SetGroupsFlee·null 线程守卫形·test/je 有）：")
for a in (0x6F894513, 0x6F894518, 0x6F894538, 0x6F894541):
    L.append(fmt(I3C, a))
L.append("")
L.append("== S4 CAiPlayer::Init [0x6f89ca20,0x6f89cba6) 390B/85 条（e0330:42 点名 extent 补钉·e0330:58 机器 join） ==")
for a in (0x6F89CAA2, 0x6F89CADE, 0x6F89CAE1, 0x6F89CAE3, 0x6F89CBA3):
    L.append(fmt(I4, a))
L.append("  初值序＝mov [esi+0x2d0],0 →cmp eax,0xc(slot==12) →je 跳过 →or [esi+0x2d0],0x80181（0x80000|0x100|0x80|0x1 含 bit8 默认置位）")
L.append("")
L.append("== S5 caller/dword 引用普查 ==")
L.append("FUN_6f890a90：E8 恰 0/E9 恰 0＋全节 dword 恰 1（0x6f8932a3 .text＝注册 imm 场·站 0x6f8932a7−4＝e0330 A063 reg 站 join）＝纯注册绑定面")
L.append("FUN_6f8944e0：E8 恰 0/E9 恰 0＋全节 dword 恰 0＝静态零引用死码候选（带界 [0x6f8944e0,0x6f894505)）")
L.append("FUN_6f8944d0：E8 恰 0/E9 恰 0＋全节 dword 恰 0＝静态零引用死码候选（带界 [0x6f8944d0,0x6f8944e0)）")
L.append("")
L.append("== S6 全库 [reg+0x2d0] imm32 站谱（81/F7/C7 形·79 站·起点核验全过） ==")
L.append("AI 带（0x6f890000-0x6f8b0000）恰 69 站／带外恰 10 站（CUnit+0x2d0 UberSplat 域等·e0300/e0264 既档域归属·本刀不展开）")
L.append("bit8 面＝or 0x100 恰 2 {0x6f890ab5,0x6f8944e9}／and 0xfffffeff 恰 2 {0x6f890ac1,0x6f8944f7}／test 0x100 恰 1 {0x6f8a1d23}／or 0x80181 恰 1 {0x6f89cae3}")
L.append("0x894 开关器带站对全景（e0330:102 16 枚表站级印证）：0x80 对 {0x6f8942c5/d1,0x6f8942e9/f7}｜0x200000 对 {0x6f894388/94,0x6f8943a9/b7}｜"
        "0x400000 对 {0x6f8946a9/b7,0x6f8946f5/701}｜0x400 对 {0x6f894779/87,0x6f8947c8/d4}｜0x1000 对 {0x6f894808/14,0x6f894829/37}｜"
        "0x800 对 {0x6f894908/14,0x6f894929/37}｜0x80000 对 {0x6f8949d8/e4,0x6f8949f9/a07}｜0x2000 对 {0x6f894d38/44,0x6f894d59/67}")
L.append("难度/其他位读站：0x8000 {0x6f891e92,0x6f89cda5}｜0x18000 {0x6f891280,0x6f891eba}｜0x10000 {0x6f89cccc,0x6f89cd1c,0x6f89cd68}｜"
        "0x4000 {0x6f8a0fd1,0x6f8a722a}｜0x200 {0x6f898696,0x6f8a0cdd/d9 对}｜0x20 {0x6f894510 体}｜0x200000 {0x6f89aa36,0x6f8a2e7a,0x6f8a2f2a}｜"
        "bit20 0x100000 {0x6f89e78e or(既档 e0330:169),0x6f89fde9/fdf7 对(本刀新读数·bit20 域沿留)}｜0x800000 读 {0x6f8abb69}")
L.append("")
L.append("== S7 0x6f70a0c0 空桩身份（e0330 Q1 既档复钉） ==")
L.append("bytes 0x6f70a0c0 = 33 c0 c3（xor eax,eax; ret）＋int3 垫×4＝语法检查器 0x6f6f5d00 统一空桩（1291/1291 binds 既档）＝非 AI VM 真实现")
L.append("")
L.append("== 定谳 ==")
L.append("① R533 沿留①闭合＝[ai+0x2d0] bit8=0x100 语义名＝**GroupTimedLife**（e0330:102 16 枚表既档＋e0330-ai-natives-emu C07 真字节"
         "「toggles +0x2d0 bit 0x100: set=0x100, clr=0x0」既档 PASS＋产品码 FLAG_BITS[7] 同值对合＝三重对合）＝R533 读站 0x6f8a1d23 门语义＝"
         "「GroupTimedLife 旗置位→AI guard 指派/回收核（FUN_6f8a1cb0）走 attack-captain 让位支」")
L.append("② 写方 own-body＝FUN_6f890a90 61B/19 条全转录（AI VM GroupTimedLife 真实现·注册站 0x6f8932a7／真运行注册器 0x6f892dc0 124 名域·"
         "e0330 A063/C07/N33 三重既档 join＋本刀体级补全）＝线程取 ai（[0x6fbf1854]+0x2c CAgentPtr·无 null 守卫＝N33 陷阱 @0x6f890a9c 精确对合）→"
         "arg 开关 or/and 0x100；caller＝E8/E9 恰 0＋dword 恰 1（注册 imm 场）＝纯注册绑定面")
L.append("③ FUN_6f8944e0 新登记 37B/10 条＝thiscall 直传型 bit8 开关 setter（arg≠0 or 0x100／arg==0 and 0xfffffeff·双出口无缝续体·第一 ret 假界形态）"
         "＋FUN_6f8944d0 16B 掩码参数化 or 原语＝两体三通道零引用（E8/E9/dword）＝静态零引用死码候选（带界·0x894 开关器带族面：活形对照 "
         "FUN_6f894510＝0x20 SetGroupsFlee null 线程守卫型）")
L.append("④ 初值站宿主＝CAiPlayer::Init extent 补钉 390B/85 条（e0330:42 点名 join）＝mov [esi+0x2d0],0 →cmp eax,0xc(slot==12 中立) je 跳过 →"
         "or 0x80181（含 bit8 默认置位）＝e0330:58 初值既档机器逐字 join")
L.append("⑤ 全库站谱＝[reg+0x2d0] imm32 形 79 站（AI 带 69＋带外 10）＝bit8 面 {or 恰 2/and 恰 2/test 恰 1/or 0x80181 恰 1} 站谱全闭＋"
         "0x894 带 16 枚开关站对全景（e0330:102 表站级印证）＋bit20 域第二写对 {0x6f89fde9/fdf7} 新读数（bit20 语义域沿留）")
L.append("⑥ 0x6f70a0c0 空桩身份精化＝语法检查器 0x6f6f5d00 统一空桩（33 c0 c3 字节复钉·e0330 Q1「1291/1291 binds to stub」既档）＝"
         "e0211:2400 表登记（0x6f6fbd11 站）为语法检查器域形＝非 AI VM 真实现（真实现 0x6f890a90）＝产品码 native_table.rs 登记地址归语法检查器域形注记（消费归写码窗·本刀零 crates）")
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
