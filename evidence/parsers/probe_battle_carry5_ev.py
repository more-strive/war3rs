# probe_battle_carry5_ev.py -- BATTLE-CARRY5-EV（battle 台账 R535）零桥 capstone PE 直读取证探针：
#   R534 沿留移交①「bit20 域第二写对 {0x6f89fde9/0x6f89fdf7} 宿主语义」闭合＝FUN_6f89fde0 own-body
#   （bit20 thiscall 直传型开关 setter·与 FUN_6f8944e0 bit8 同构）＋三通道零引用死码候选＋bit20 写方谱
#   全闭（活形置位唯一＝FUN_6f89e780 运行门·活形清位通道零＝静态生命周期闭）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry5_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry5-ev.txt"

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


def station_census():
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
    return hits


# ---------- S1 R534 站谱复钉（bit20 面站集合） ----------
hits = station_census()
bit20_or = sorted(h[0] for h in hits if h[3] == 0x100000 and h[1] == 0x81 and h[2] == 1)
ck("S1.or0x100000_2", bit20_or == [0x6F89E78E, 0x6F89FDE9],
   str([hex(x) for x in bit20_or]))
bit20_and = sorted(h[0] for h in hits if h[3] == 0xFFEFFFFF and h[1] == 0x81 and h[2] == 4)
ck("S1.andclr_1", bit20_and == [0x6F89FDF7], str([hex(x) for x in bit20_and]))

# ---------- S2 FUN_6f89fde0 own-body 全转录（37B/10 条·bit20 直传型开关） ----------
I2 = walk(0x6F89FDE0, 512)
end2 = I2[-1][0] + I2[-1][1]
ck("S2.extent", end2 == 0x6F89FE05 and len(I2) == 10 and end2 - 0x6F89FDE0 == 37,
   "got [0x6f89fde0,0x%08x) %d条" % (end2, len(I2)))
pin(I2, 0x6F89FDE3, "cmp", "dword ptr [ebp + 8], 0")
pin(I2, 0x6F89FDE7, "je", "0x6f89fdf7")
pin(I2, 0x6F89FDE9, "or", "dword ptr [ecx + 0x2d0], 0x100000")
pin(I2, 0x6F89FDF3, "pop", "ebp")
pin(I2, 0x6F89FDF4, "ret", "4")
pin(I2, 0x6F89FDF7, "and", "dword ptr [ecx + 0x2d0], 0xffefffff")
pin(I2, 0x6F89FE01, "pop", "ebp")
pin(I2, 0x6F89FE02, "ret", "4")
ck("S2.tail_cc11", raw(0x6F89FE05, 11) == b"\xcc" * 11,
   (raw(0x6F89FE05, 11) or b"").hex())
# 带尾既档点名 join＝0x6f89fea0 AddProduce（e0330:83）
pin_bytes(0x6F89FEA0, bytes.fromhex("558bec"))

# ---------- S3 caller/dword 三通道零引用（死码候选带界） ----------
h8, h9 = census(0x6F89FDE0)
ck("S3.e8_0", len(h8) == 0, len(h8))
ck("S3.e9_0", len(h9) == 0, len(h9))
ck("S3.dword_0", len(dword_refs(0x6F89FDE0)) == 0, "nonzero")

# ---------- S4 FUN_6f89e780 AI 运行门（e0330:169 既档复钉·bit20 活形置位唯一） ----------
I4 = walk(0x6F89E780, 256)
end4 = I4[-1][0] + I4[-1][1]
ck("S4.extent", end4 == 0x6F89E7AD and len(I4) == 11 and end4 - 0x6F89E780 == 45,
   "got [0x6f89e780,0x%08x) %d条" % (end4, len(I4)))
pin(I4, 0x6F89E780, "mov", "eax, dword ptr [0x6fbe4238]")
pin(I4, 0x6F89E785, "cmp", "dword ptr [eax + 0x3e0], 0")
pin(I4, 0x6F89E78E, "or", "dword ptr [ecx + 0x2d0], 0x100000")
pin(I4, 0x6F89E79E, "mov", "eax, dword ptr [ecx + 0x2d0]")
pin(I4, 0x6F89E7A4, "shr", "eax, 0x14")

# ---------- S5 CCompAI ctor（0x6f8969d0）＝[ai+0x2d0] 构造期清零真源＋RTTI 类名走查 ----------
def rd32(va):
    o = va2off(va)
    return struct.unpack_from("<I", DATA, o)[0] if o is not None else None


def name_at_td(td):
    o = va2off(td + 8)
    end = DATA.find(b"\0", o, o + 64)
    return DATA[o : end].decode("ascii", "replace")


I5 = walk(0x6F8969D0, 4096)
end5 = I5[-1][0] + I5[-1][1]
ck("S5.ctor_extent", end5 == 0x6F896EF6 and len(I5) == 175 and end5 - 0x6F8969D0 == 1318,
   "got [0x6f8969d0,0x%08x) %d条" % (end5, len(I5)))
pin(I5, 0x6F8969D3, "push", "-1")
pin(I5, 0x6F896A0B, "mov", "dword ptr [edi], 0x6f950bd0")
pin(I5, 0x6F896A2E, "mov", "dword ptr [edi], 0x6fa6a57c")
pin(I5, 0x6F896DF1, "mov", "dword ptr [edi + 0x2d0], 0")
pin(I5, 0x6F896EF5, "ret", "")
# RTTI 全名走查（vt−4→COL sig0→+12 TD→TD+8 名串·零桥教训 142 配方）
col = rd32(0x6FA6A57C - 4)
td = rd32(col + 12)
ck("S5.rtti_col_sig0", rd32(col) == 0, hex(rd32(col) or 0))
ck("S5.rtti_name", name_at_td(td) == ".?AVCCompAI@@",
   repr(name_at_td(td)))
col_b = rd32(0x6F950BD0 - 4)
td_b = rd32(col_b + 12)
ck("S5.rtti_base_name", name_at_td(td_b) == ".?AVCAgent@@",
   repr(name_at_td(td_b)))
# AI 带整 dword 写站谱（C7 形）恰 2＝{ctor 清零真源, Init 二次清零}
ai_c7 = sorted(h[0] for h in hits if h[1] == 0xC7 and 0x6F890000 <= h[0] < 0x6F8B0000)
ck("S5.ai_c7_2", ai_c7 == [0x6F896DF1, 0x6F89CAA2], str([hex(x) for x in ai_c7]))

# ---------- S6 FUN_6f8944e0 同构对拍复钉（R534 既钉·37B/10 条同构） ----------
I6 = walk(0x6F8944E0, 512)
end6 = I6[-1][0] + I6[-1][1]
ck("S6.extent", end6 == 0x6F894505 and len(I6) == 10 and end6 - 0x6F8944E0 == 37,
   "got [0x6f8944e0,0x%08x) %d条" % (end6, len(I6)))
shape2 = [(t[2], t[1]) for t in I2]
shape6 = [(t[2], t[1]) for t in I6]
ck("S6.isomorphic_shape", shape2 == shape6,
   "mnemonic/size shape differs: %s vs %s" % (shape2[:3], shape6[:3]))
pin(I6, 0x6F8944E7, "je", "0x6f8944f7")
pin(I6, 0x6F8944E9, "or", "dword ptr [ecx + 0x2d0], 0x100")
pin(I6, 0x6F8944F7, "and", "dword ptr [ecx + 0x2d0], 0xfffffeff")

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRY5-EV 摘要（battle 台账 R535·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R534 沿留移交①「bit20 域第二写对 {0x6f89fde9/0x6f89fdf7} 宿主语义」闭合")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 R534 站谱复钉（bit20 面） ==")
L.append("or 0x100000 恰 2 {0x6f89e78e(FUN_6f89e780 运行门内·既档), 0x6f89fde9(FUN_6f89fde0 内·本刀)}／and 0xffefffff 恰 1 {0x6f89fdf7}")
L.append("")
L.append("== S2 FUN_6f89fde0 own-body 全转录 [0x6f89fde0,0x6f89fe05) 37B/10 条（bit20 thiscall 直传型开关 setter） ==")
for t in I2:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("  尾后 cc×11＋0x89f 微体带（0x6f89fe10 起 bit0/CAiCaptain+0x6c 微原语群·域外沿留）＋带尾 0x6f89fea0=AddProduce（e0330:83 既档点名·55 8b ec 序言钉）")
L.append("")
L.append("== S3 caller/dword 三通道零引用 ==")
L.append("FUN_6f89fde0：E8 恰 0/E9 恰 0＋全节 dword 恰 0＝静态零引用死码候选（带界 [0x6f89fde0,0x6f89fe05)）")
L.append("")
L.append("== S4 FUN_6f89e780 AI 运行门（e0330:169 既档零重证复钉·[0x6f89e780,0x6f89e7ad) 45B/11 条） ==")
for a in (0x6F89E780, 0x6F89E785, 0x6F89E78E, 0x6F89E79E, 0x6F89E7A4):
    L.append(fmt(I4, a))
L.append("")
L.append("== S5 CCompAI ctor（0x6f8969d0）＝[ai+0x2d0] 构造期清零真源 [0x6f8969d0,0x6f896ef6) 1318B/175 条（SEH 体） ==")
for a in (0x6F8969D3, 0x6F896A0B, 0x6F896A2E, 0x6F896DF1, 0x6F896EF5):
    L.append(fmt(I5, a))
L.append("RTTI 全名走查（vt−4→COL sig0→+12 TD→TD+8 名串）：vt 0x6fa6a57c='.?AVCCompAI@@'／基类 vt 0x6f950bd0='.?AVCAgent@@'")
L.append("AI 带整 dword 写站谱（C7 形）恰 2 {0x6f896df1＝ctor 清零真源（本刀新登记）, 0x6f89caa2＝Init 二次清零（R534 既钉 join）}")
L.append("")
L.append("== S6 FUN_6f8944e0 同构对拍复钉（R534 既钉·[0x6f8944e0,0x6f894505) 37B/10 条） ==")
L.append("两体逐条 mnemonic/size 序列恒等（结构性同构·imm 位值异 0x100 vs 0x100000·je 目标址必然异不参与对拍）")
for a in (0x6F8944E7, 0x6F8944E9, 0x6F8944F7):
    L.append(fmt(I6, a))
L.append("")
L.append("== 定谳 ==")
L.append("① R534 沿留①闭合＝FUN_6f89fde0 own-body 37B/10 条全转录＝**bit20（0x100000）thiscall 直传型开关 setter**（arg≠0 or 0x100000／"
         "arg==0 and 0xffefffff 清位·双出口无缝续体·第一 ret 假界形态）＝与 FUN_6f8944e0（bit8·R534 定谳③）37B/10 条逐条形状同构（仅 imm 位值异）")
L.append("② caller 面＝E8 恰 0/E9 恰 0＋全节 dword 恰 0＝**静态零引用死码候选**（带界登记·0x894 直传型同构族第二例——bit8 对 0x6f8944e0 全零先例同形）")
L.append("③ bit20 写方谱全闭＝or 0x100000 恰 2 {0x6f89e78e 活形＝FUN_6f89e780 AI 运行门内·e0330:169 既档 join／0x6f89fde9 死码候选}＋"
         "and 0xffefffff 恰 1 {0x6f89fdf7 死码候选内}＝**活形逐位清位通道全库零**")
L.append("④ bit20 静态生命周期闭＝**CCompAI ctor 0x6f8969d0（RTTI 全名 '.?AVCCompAI@@' 走查钉·基类 CAgent 链·域称谓 CAiPlayer/'AI-1' 构造体）"
         "mov [edi+0x2d0],0 @0x6f896df1（构造期清零真源·本刀新登记·R534 定谳④「Init＝初值站宿主」叙事精化＝历史节原文不回改本节正引）**→"
         "Init 0x6f89ca20 二次清零＋slot 条件 or 0x80181（R534 既钉）→运行门一次性置位（[world 0x6fbe4238+0x3e0]!=0 触发·e0330:169 A11 阻断语境既档）"
         "→此后逐位谱上无清除站＝一次性旗语义面闭；运行期整 dword 覆写可能性未证＝沿留如实登记")
L.append("⑤ 0x89f 微体带观察（域外沿留·不展开）＝0x6f89fe10 起 bit0/CAiCaptain+0x6c 微原语群 {or [ecx+0x2d0],1 开关对/or 1 微原语/or 0x80 微原语/"
         "CAiCaptain+0x6c bit0 开关对/[ecx+0x24]/[ecx+0x28] 域原语}＋带尾 0x6f89fea0=AddProduce（e0330:83 既档点名）")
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
