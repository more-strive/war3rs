# probe_battle_carry7_ev.py -- BATTLE-CARRY7-EV（battle 台账 R538）零桥 capstone PE 直读取证探针：
#   R537 沿留移交①「ctor callee 四名 own-body」闭合＝CObserver ctor 0x6f055c90 复钉对账（两既档记法
#   23B vs 12B 真字节裁定）＋0x6f3ca890/0x6f896860/0x6f51a500 三空洞体全转录＋caller 三通道普查与
#   宿主 extent 区间包含核验＋FloatMini/CObserver RTTI 机器走查 join＋CCompAI ctor 站位语境与布局
#   紧邻互证。全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry7_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry7-ev.txt"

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


def rd32(va):
    b = raw(va, 4)
    return struct.unpack("<I", b)[0] if b else None


TEXT = [s for s in SECS if s[0] == ".text"][0]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def walk(start, maxbytes=8192):
    off = va2off(start)
    code = DATA[off: off + maxbytes]
    out = []
    for x in MD.disasm(code, start):
        out.append((x.address, x.size, x.mnemonic, x.op_str))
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


def dword_refs(target):
    tb = struct.pack("<I", target)
    out = []
    for _n, sva, vsize, rawoff, rsize in SECS:
        img = DATA[rawoff: rawoff + rsize]
        pos = 0
        while True:
            j = img.find(tb, pos)
            if j < 0:
                break
            out.append((sva + j, _n))
            pos = j + 1
    return out


def rtti(vt):
    col = rd32(vt - 4)
    if col is None or rd32(col) != 0:
        return None
    td = rd32(col + 12)
    nb = raw(td + 8, 96)
    return col, td, nb.split(b"\x00")[0].decode("ascii", "replace")


def ck_rtti(vt, exp_col, exp_td, exp_name):
    got = rtti(vt)
    ok = got is not None and got[0] == exp_col and got[1] == exp_td and got[2] == exp_name
    ck("rtti 0x%08x=%s" % (vt, exp_name), ok, "got=%s" % (got,))


def host_contain(station, expect_entry, expect_end, win=0x3000):
    lo = max(TEXT[1], station - win)
    off = va2off(lo)
    img = DATA[off: off + (station - lo)]
    cands = [lo + j for j in range(len(img) - 2) if img[j: j + 3] == b"\x55\x8b\xec"]
    hit = None
    for ent in reversed(cands):
        try:
            body = walk(ent)
            end = body[-1][0] + body[-1][1]
            if body[0][0] <= station < end:
                hit = (ent, end, len(body))
                break
        except Exception:
            pass
    ok = hit is not None and hit[0] == expect_entry and hit[1] == expect_end
    ck("host 0x%08x in [0x%08x,0x%08x)" % (station, expect_entry, expect_end), ok,
       "got=%s" % (hit,))


# ---------- S1 CObserver ctor 0x6f055c90 复钉对账（既档两记法 23B vs 12B 真字节裁定） ----------
I1 = walk(0x6F055C90)
end1 = I1[-1][0] + I1[-1][1]
ck("S1.extent", end1 == 0x6F055CA7 and len(I1) == 5 and end1 - 0x6F055C90 == 23,
   "got [0x6f055c90,0x%08x) %d条" % (end1, len(I1)))
pin_bytes(0x6F055C90, bytes.fromhex("c74104000000008bc1c7011c65956fc7410800000000c3"))
pin(I1, 0x6F055C90, "mov", "dword ptr [ecx + 4], 0")
pin(I1, 0x6F055C97, "mov", "eax, ecx")
pin(I1, 0x6F055C99, "mov", "dword ptr [ecx], 0x6f95651c")
pin(I1, 0x6F055C9F, "mov", "dword ptr [ecx + 8], 0")
pin(I1, 0x6F055CA6, "ret", "")
ck_rtti(0x6F95651C, 0x6FA6CE08, 0x6FB79EB4, ".?AVCObserver@@")
h8, h9 = census(0x6F055C90)
dr = dword_refs(0x6F055C90)
ck("S1.e8_319", len(h8) == 319, len(h8))
ck("S1.e9_0", len(h9) == 0, len(h9))
ck("S1.dword_0", len(dr) == 0, len(dr))
ck("S1.stations_ccompai", 0x6F8969FC in h8 and 0x6F896A1F in h8,
   "%s" % ([hex(a) for a in (0x6F8969FC, 0x6F896A1F)]))

# ---------- S2 SUB1 0x6f3ca890 own-body 全转录（8 组 {-1,-1,0} 槽组数组 ctor） ----------
I2 = walk(0x6F3CA890)
end2 = I2[-1][0] + I2[-1][1]
ck("S2.extent", end2 == 0x6F3CA948 and len(I2) == 28 and end2 - 0x6F3CA890 == 184,
   "got [0x6f3ca890,0x%08x) %d条" % (end2, len(I2)))
pin(I2, 0x6F3CA890, "mov", "dword ptr [ecx], 8")
pin(I2, 0x6F3CA896, "mov", "eax, ecx")
pin(I2, 0x6F3CA947, "ret", "")
ck("S2.calls_0", len([t for t in I2 if t[2] == "call"]) == 0, "")
ck("S2.rets_1", len([t for t in I2 if t[2] == "ret"]) == 1, "")
# 槽组模式：8 组，组 i 基址 4+12i，写集 {base:-1, base+4:-1, base+8:0}；组 0 的 base+8 冗余双写
wops = []
for t in I2:
    if t[2] == "mov" and t[3].startswith("dword ptr [ecx"):
        lhs, rhs = t[3].split(", ")
        off_s = lhs[len("dword ptr [ecx"):]
        off_s = off_s.strip(" []")
        off = int(off_s.replace("+ ", ""), 16) if off_s else 0
        v = int(rhs, 16)
        wops.append((off, v))
NEG1 = 0xFFFFFFFF
expect = [(0, 8), (12, 0), (4, NEG1), (8, NEG1), (12, 0)]  # 计数写→组 0 c 位先行冗余→组 0 {a,b,c}
for i in range(1, 8):
    b = 4 + 12 * i
    expect.extend([(b + 4, NEG1), (b, NEG1), (b + 8, 0)])  # 组 i≥1 体序 {b+4, b, b+8}
ck("S2.slot_pattern", wops == expect, "got %d writes" % len(wops))
pin(I2, 0x6F3CA898, "mov", "dword ptr [ecx + 0xc], 0")
pin(I2, 0x6F3CA8AD, "mov", "dword ptr [ecx + 0xc], 0")
h8, h9 = census(0x6F3CA890)
dr = dword_refs(0x6F3CA890)
ck("S2.e8_3", len(h8) == 3 and sorted(h8) == [0x6F3CB7FE, 0x6F474EE3, 0x6F896B4D],
   "%s" % ([hex(a) for a in h8]))
ck("S2.e9_0", len(h9) == 0, len(h9))
ck("S2.dword_0", len(dr) == 0, len(dr))
host_contain(0x6F3CB7FE, 0x6F3CB7C0, 0x6F3CB89E)
host_contain(0x6F474EE3, 0x6F4747F0, 0x6F474FB7)
host_contain(0x6F896B4D, 0x6F8969D0, 0x6F896EF6)

# ---------- S3 SUB2 0x6f896860 own-body 全转录（FloatMini[8] 数组 ctor） ----------
I3 = walk(0x6F896860)
end3 = I3[-1][0] + I3[-1][1]
ck("S3.extent", end3 == 0x6F8968E1 and len(I3) == 27 and end3 - 0x6F896860 == 129,
   "got [0x6f896860,0x%08x) %d条" % (end3, len(I3)))
pin(I3, 0x6F896860, "mov", "dword ptr [ecx], 8")
pin(I3, 0x6F8968DE, "mov", "eax, ecx")
pin(I3, 0x6F8968E0, "ret", "")
ck("S3.calls_0", len([t for t in I3 if t[2] == "call"]) == 0, "")
ck("S3.rets_1", len([t for t in I3 if t[2] == "ret"]) == 1, "")
# 8 组 {vt=0x6f96fd80, 值=[0x6fbb81d4]}：组 i 基址 4+8i（capstone 位移 <10 十进制裸形）
def disp(b):
    return str(b) if b < 10 else "0x%x" % b


seq_ok = True
seq_detail = ""
for i in range(8):
    b = 4 + 8 * i
    exp = ((0x6F896866 + 15 * i, "mov", "dword ptr [ecx + %s], 0x6f96fd80" % disp(b)),
           (0x6F89686D + 15 * i, "mov", "eax, dword ptr [0x6fbb81d4]"),
           (0x6F896872 + 15 * i, "mov", "dword ptr [ecx + %s], eax" % disp(b + 4)))
    for addr, m, o in exp:
        hit = [t for t in I3 if t[0] == addr and t[2] == m and t[3] == o]
        if len(hit) != 1:
            seq_ok = False
            seq_detail = "0x%08x %s %s" % (addr, m, o)
ck("S3.floatmini8_seq", seq_ok, seq_detail)
ck_rtti(0x6F96FD80, 0x6FA75E04, 0x6FB833A8, ".?AVFloatMini@@")
g = rd32(0x6FBB81D4)
ck("S3.global_6fbb81d4_zerofill_tail", g is None, repr(g))
h8, h9 = census(0x6F896860)
dr = dword_refs(0x6F896860)
ck("S3.e8_1", len(h8) == 1 and h8 == [0x6F896B58], "%s" % ([hex(a) for a in h8]))
ck("S3.e9_0", len(h9) == 0, len(h9))
ck("S3.dword_0", len(dr) == 0, len(dr))
host_contain(0x6F896B58, 0x6F8969D0, 0x6F896EF6)

# ---------- S4 SUB3 0x6f51a500 own-body 全转录（6 组 {-1,-1,0} 槽组数组 ctor） ----------
I4 = walk(0x6F51A500)
end4 = I4[-1][0] + I4[-1][1]
ck("S4.extent", end4 == 0x6F51A58E and len(I4) == 22 and end4 - 0x6F51A500 == 142,
   "got [0x6f51a500,0x%08x) %d条" % (end4, len(I4)))
pin(I4, 0x6F51A500, "mov", "dword ptr [ecx], 6")
pin(I4, 0x6F51A506, "mov", "eax, ecx")
pin(I4, 0x6F51A58D, "ret", "")
ck("S4.calls_0", len([t for t in I4 if t[2] == "call"]) == 0, "")
ck("S4.rets_1", len([t for t in I4 if t[2] == "ret"]) == 1, "")
expect4 = [(0, 6), (12, 0), (4, NEG1), (8, NEG1), (12, 0)]  # 计数写→组 0 c 位先行冗余→组 0 {a,b,c}
for i in range(1, 6):
    b = 4 + 12 * i
    expect4.extend([(b + 4, NEG1), (b, NEG1), (b + 8, 0)])  # 组 i≥1 体序 {b+4, b, b+8}
wops4 = []
for t in I4:
    if t[2] == "mov" and t[3].startswith("dword ptr [ecx"):
        lhs, rhs = t[3].split(", ")
        off_s = lhs[len("dword ptr [ecx"):].strip(" []")
        off = int(off_s.replace("+ ", ""), 16) if off_s else 0
        wops4.append((off, int(rhs, 16)))
ck("S4.slot_pattern", wops4 == expect4, "got %d writes" % len(wops4))
pin(I4, 0x6F51A508, "mov", "dword ptr [ecx + 0xc], 0")
pin(I4, 0x6F51A51D, "mov", "dword ptr [ecx + 0xc], 0")
h8, h9 = census(0x6F51A500)
dr = dword_refs(0x6F51A500)
ck("S4.e8_2", len(h8) == 2 and sorted(h8) == [0x6F51B3FE, 0x6F896D3C],
   "%s" % ([hex(a) for a in h8]))
ck("S4.e9_0", len(h9) == 0, len(h9))
ck("S4.dword_0", len(dr) == 0, len(dr))
host_contain(0x6F51B3FE, 0x6F51B3C0, 0x6F51B493)
host_contain(0x6F896D3C, 0x6F8969D0, 0x6F896EF6)

# ---------- S5 CCompAI ctor 站位语境复钉＋布局紧邻互证 ----------
I5 = walk(0x6F8969D0)
pin(I5, 0x6F8969F7, "mov", "edi, ecx")
pin(I5, 0x6F8969FC, "call", "0x6f055c90")
pin(I5, 0x6F896A01, "lea", "ecx, [edi + 0x14]")
pin(I5, 0x6F896A1F, "call", "0x6f055c90")
pin(I5, 0x6F896B47, "lea", "ecx, [edi + 0xa8]")
pin(I5, 0x6F896B4D, "call", "0x6f3ca890")
pin(I5, 0x6F896B52, "lea", "ecx, [edi + 0x10c]")
pin(I5, 0x6F896B58, "call", "0x6f896860")
pin(I5, 0x6F896C81, "lea", "ecx, [edi + 0x250]")
pin(I5, 0x6F896D3C, "call", "0x6f51a500")
pin(I5, 0x6F896DF1, "mov", "dword ptr [edi + 0x2d0], 0")
ck_rtti(0x6F950BD0, 0x6FA6AFD4, 0x6FB79E9C, ".?AVCAgent@@")
# 布局紧邻互证：SUB1 @+0xa8 尺寸 0x64 恰止于 +0x10c＝SUB2 起点；SUB2 0x44 止于 +0x150
ck("S5.adj_sub1_sub2", 0xA8 + 0x64 == 0x10C, hex(0xA8 + 0x64))
ck("S5.adj_sub2_end", 0x10C + 4 + 8 * 8 == 0x150, hex(0x10C + 4 + 8 * 8))
ck("S5.adj_sub3", 0x250 + 4 + 12 * 6 == 0x29C, hex(0x250 + 4 + 12 * 6))

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRY7-EV 摘要（battle 台账 R538·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R537 沿留移交①「ctor callee 四名 own-body」闭合（一名复钉对账＋三空洞体全转录）")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 CObserver ctor 0x6f055c90 复钉对账 [0x6f055c90,0x6f055ca7) 23B/5 条 ==")
L.append("真字节裁定＝e0017 事实A「23B 全字节 ret 0」正确；E-0021 增补/E-0106「体 12B {vftable,+4=0,+8=0}」"
         "记法勘误候选（12B＝对象尺寸 0xC 的混淆·e0164「0xC B 对象」同档语境）＝历史节原文不回改本节正引")
for t in I1:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("RTTI 机器走查＝vt 0x6f95651c→COL 0x6fa6ce08(sig 0)→TD 0x6fb79eb4→'.?AVCObserver@@'（e0017「CObserver "
         "0x6f95651c 6 槽」既档对合）")
L.append("caller 普查＝E8 恰 319／E9 恰 0／全节 dword 恰 0＝观察者基座活面（319 直调 callers）")
L.append("CCompAI ctor 双站在册＝0x6f8969fc（基类 this 直传·mov edi,ecx 后 ecx 未改）＋0x6f896a1f（[edi+0x14] 子对象）")
L.append("")
L.append("== S2 SUB1 0x6f3ca890 own-body 全转录 [0x6f3ca890,0x6f3ca948) 184B/28 条 ==")
L.append("形＝[ecx]=8 计数＋8 组 12B 槽组 {+4+12i=-1, +8+12i=-1, +0xc+12i=0}（无 vt 写＝纯数据数组对象）；"
         "组 0 的 +0xc 冗余双写站 0x6f3ca898/0x6f3ca8ad（体序＝组 0 c 位先行再 {a,b,c} 常序·VC6 初始化器展开形）")
for t in I2:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("caller 普查＝E8 恰 3／E9 恰 0／dword 恰 0＝{0x6f3cb7fe∈FUN_0x6f3cb7c0(0x6f3c HUD 带·e0223ev86 轨迹在册零业务名), "
         "0x6f474ee3∈FUN_6f4747f0(e0340:62 ability 域四宿主既档), 0x6f896b4d∈CCompAI ctor}＝宿主 extent 区间包含核验三站全过")
L.append("")
L.append("== S3 SUB2 0x6f896860 own-body 全转录 [0x6f896860,0x6f8968e1) 129B/27 条＝FloatMini[8] 数组 ctor ==")
L.append("形＝[ecx]=8 计数＋8 组 8B 槽组 {+4+8i=0x6f96fd80(FloatMini::vftable), +8+8i=[0x6fbb81d4](0.0f)}；"
         "mov eax,ecx 在体尾 0x6f8968de（与前两体头部置 eax 异位·VC6 展开形）")
for t in I3:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("RTTI 机器走查＝vt 0x6f96fd80→COL 0x6fa75e04(sig 0)→TD 0x6fb833a8→'.?AVFloatMini@@'；"
         "[0x6fbb81d4] 文件字节读数＝.data 零填充尾区（VA 节内偏移 0x5f1d4≥raw 0x5f000＝文件无字节·"
         "e0134 增补 AUDIO-EV22 既档机器对合）＝加载值 0.0f（动态初始化 thunk 0x6f001a30 xor edx,edx·"
         "e0245 裁定既档 join）＝全引擎热读 float 槽；e0257:90「FloatMini::vftable 各带 DAT_6fbb81d4=0.0f」同形既档对合")
L.append("caller 普查＝E8 恰 1＝{0x6f896b58∈CCompAI ctor}／E9 恰 0／dword 恰 0＝唯一 caller＝CCompAI ctor（单挂载点）")
L.append("")
L.append("== S4 SUB3 0x6f51a500 own-body 全转录 [0x6f51a500,0x6f51a58e) 142B/22 条 ==")
L.append("形＝[ecx]=6 计数＋6 组 12B 槽组（与 SUB1 同 schema 异计数＝同族模板两实例）；组 0 的 +0xc 冗余双写站 "
         "0x6f51a508/0x6f51a51d")
for t in I4:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("caller 普查＝E8 恰 2／E9 恰 0／dword 恰 0＝{0x6f51b3fe∈FUN_0x6f51b3c0(全库零在档新登记宿主), "
         "0x6f896d3c∈CCompAI ctor}＝宿主 extent 区间包含核验两站全过")
L.append("")
L.append("== S5 CCompAI ctor 站位语境复钉＋布局紧邻互证 ==")
for a in (0x6F8969F7, 0x6F8969FC, 0x6F896A01, 0x6F896A1F, 0x6F896B47, 0x6F896B4D,
          0x6F896B52, 0x6F896B58, 0x6F896C81, 0x6F896D3C, 0x6F896DF1):
    L.append(fmt(I5, a))
L.append("布局紧邻互证＝SUB1 @+0xa8 尺寸 0x64 恰止于 +0x10c＝SUB2 起点；SUB2 尺寸 0x44 止于 +0x150；"
         "SUB3 @+0x250 尺寸 0x4c 止于 +0x29c＝CAgentPtr 组清零域 +0x2a0 前沿")
L.append("基类链＝mov edi,ecx@0x6f8969f7→call 0x6f055c90@0x6f8969fc（头站 this=整对象）→"
         "lea ecx,[edi+0x14]@0x6f896a01→call 0x6f055c90@0x6f896a1f（子对象 CObserver）")
L.append("")
L.append("== 定谳 ==")
L.append("① R537 沿留①闭合＝ctor callee 四名 own-body：0x6f055c90＝CObserver ctor 23B/5 条（复钉对账·"
         "E-0106/E-0021 增补「12B」记法勘误候选登记＝对象尺寸混淆；RTTI '.?AVCObserver@@'；E8=319 活面）")
L.append("② 0x6f3ca890＝184B/28 条 8 组 {-1,-1,0} 槽组数组 ctor（无 vt·组 0 c 位冗余双写）；0x6f51a500＝142B/22 条 "
         "6 组同 schema（同族模板两实例）；两体 caller 谱全闭（3+2 站·宿主核验全过）")
L.append("③ 0x6f896860＝129B/27 条 FloatMini[8] 数组 ctor＝CCompAI 子对象组 +0x10c..+0x150（RTTI '.?AVFloatMini@@'＋"
         "[0x6fbb81d4]=0.0f 既档 join）；E8 恰 1＝CCompAI ctor 站＝单挂载点")
L.append("④ 布局互证＝+0x14 CObserver(0xC)/+0xa8 SUB1(0x64)/+0x10c FloatMini[8](0x44)/+0x250 SUB3(0x4c) 四子对象"
         "紧邻无缝（0xa8+0x64==0x10c·0x10c+0x44==0x150·0x250+0x4c==0x29c）＝CCompAI 子对象装配图封闭；"
         "外域宿主 FUN_6f4747f0=e0340:62 ability 域四宿主既档（同 FloatMini vt 互证）")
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
