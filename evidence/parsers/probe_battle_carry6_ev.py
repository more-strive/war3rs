# probe_battle_carry6_ev.py -- BATTLE-CARRY6-EV（battle 台账 R537）零桥 capstone PE 直读取证探针：
#   R535 沿留移交①「0x89f 微体带＋CCompAI ctor own-body 逐句」闭合＝ctor 0x6f8969d0 175 条全转录
#   （结构断言＋关键站钉值）＋0x89f 微体带 7 体全转录＋整带三通道零引用死码候选族＋e0330 既档 join。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry6_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry6-ev.txt"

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


# ---------- S1 CCompAI ctor own-body（R535 既钉 extent＋结构断言＋关键站 pin 集） ----------
I1 = walk(0x6F8969D0, 4096)
end1 = I1[-1][0] + I1[-1][1]
ck("S1.extent", end1 == 0x6F896EF6 and len(I1) == 175 and end1 - 0x6F8969D0 == 1318,
   "got [0x6f8969d0,0x%08x) %d条" % (end1, len(I1)))
# 结构断言（防漂移）：call 恰 5／ret 恰 1／vt 双连／movdqu 恰 6／哨兵串 0x6f95254c 恰 7
calls = [t for t in I1 if t[2] == "call"]
rets = [t for t in I1 if t[2] == "ret"]
mdqus = [t for t in I1 if t[2].startswith("movdqu")]
sents = [t for t in I1 if t[3] == "dword ptr [edi + 0x1c8], 0x6f95254c"
         or t[3].endswith(", 0x6f95254c")]
ck("S1.calls_5", len(calls) == 5, len(calls))
ck("S1.rets_1", len(rets) == 1, len(rets))
ck("S1.movdqu_6", len(mdqus) == 6, len(mdqus))
ck("S1.sentinel_0x6f95254c_8", len(sents) == 8, len(sents))
vtw = [t for t in I1 if t[2] == "mov" and t[3] == "dword ptr [edi], 0x6f950bd0"]
vtw2 = [t for t in I1 if t[2] == "mov" and t[3] == "dword ptr [edi], 0x6fa6a57c"]
ck("S1.vt_write_cagent", len(vtw) == 1, len(vtw))
ck("S1.vt_write_ccompai", len(vtw2) == 1, len(vtw2))
pin(I1, 0x6F8969D3, "push", "-1")
pin(I1, 0x6F8969D5, "push", "0x6f9411b5")
pin(I1, 0x6F8969FC, "call", "0x6f055c90")
pin(I1, 0x6F896A01, "lea", "ecx, [edi + 0x14]")
pin(I1, 0x6F896A1F, "call", "0x6f055c90")
pin(I1, 0x6F896A0B, "mov", "dword ptr [edi], 0x6f950bd0")
pin(I1, 0x6F896A2E, "mov", "dword ptr [edi], 0x6fa6a57c")
pin(I1, 0x6F896B4D, "call", "0x6f3ca890")
pin(I1, 0x6F896B58, "call", "0x6f896860")
pin(I1, 0x6F896D3C, "call", "0x6f51a500")
pin(I1, 0x6F896DF1, "mov", "dword ptr [edi + 0x2d0], 0")
pin(I1, 0x6F896E08, "mov", "dword ptr [eax], eax")
pin(I1, 0x6F896EF5, "ret", "")

# ---------- S2 0x89f 微体带 7 体全转录 ----------
M1 = walk(0x6F89FE10, 64)
ck("S2.0x6f89fe10_extent", M1[-1][0] + M1[-1][1] == 0x6F89FE2F and len(M1) == 10,
   "got %d条" % len(M1))
pin(M1, 0x6F89FE17, "je", "0x6f89fe24")
pin(M1, 0x6F89FE19, "or", "dword ptr [ecx + 0x2d0], 1")
pin(M1, 0x6F89FE24, "and", "dword ptr [ecx + 0x2d0], 0xfffffffe")
M2 = walk(0x6F89FE30, 64)
ck("S2.0x6f89fe30_extent", M2[-1][0] + M2[-1][1] == 0x6F89FE49 and len(M2) == 10,
   "got %d条" % len(M2))
pin(M2, 0x6F89FE39, "or", "dword ptr [ecx + 0x6c], 1")
pin(M2, 0x6F89FE41, "and", "dword ptr [ecx + 0x6c], 0xfffffffe")
M3 = walk(0x6F89FE50, 32)
ck("S2.0x6f89fe50_extent", M3[-1][0] + M3[-1][1] == 0x6F89FE5B and len(M3) == 2,
   "got %d条" % len(M3))
pin(M3, 0x6F89FE50, "or", "dword ptr [ecx + 0x2d0], 0x10000")
M4 = walk(0x6F89FE60, 32)
ck("S2.0x6f89fe60_extent", M4[-1][0] + M4[-1][1] == 0x6F89FE65 and len(M4) == 2,
   "got %d条" % len(M4))
pin(M4, 0x6F89FE60, "or", "dword ptr [ecx + 0x28], 0x40")
M5 = walk(0x6F89FE70, 32)
ck("S2.0x6f89fe70_extent", M5[-1][0] + M5[-1][1] == 0x6F89FE7D and len(M5) == 6,
   "got %d条" % len(M5))
pin(M5, 0x6F89FE76, "mov", "dword ptr [ecx + 0x24], eax")
M6 = walk(0x6F89FE80, 32)
ck("S2.0x6f89fe80_extent", M6[-1][0] + M6[-1][1] == 0x6F89FE8B and len(M6) == 2,
   "got %d条" % len(M6))
pin(M6, 0x6F89FE80, "or", "dword ptr [ecx + 0x2d0], 0x8000")
M7 = walk(0x6F89FE90, 32)
ck("S2.0x6f89fe90_extent", M7[-1][0] + M7[-1][1] == 0x6F89FE95 and len(M7) == 2,
   "got %d条" % len(M7))
pin(M7, 0x6F89FE90, "and", "dword ptr [ecx + 0x28], 0xffffffdf")

# ---------- S3 微体带 caller 三通道普查（整带零引用＝死码候选族） ----------
for tgt in (0x6F89FE10, 0x6F89FE30, 0x6F89FE50, 0x6F89FE60, 0x6F89FE70, 0x6F89FE80, 0x6F89FE90):
    h8, h9 = census(tgt)
    dr = dword_refs(tgt)
    ck("S3.0x%08x_e8_0" % tgt, len(h8) == 0, len(h8))
    ck("S3.0x%08x_e9_0" % tgt, len(h9) == 0, len(h9))
    ck("S3.0x%08x_dword_0" % tgt, len(dr) == 0, len(dr))

# ---------- S4 e0330 既档 join 复钉（难度位活形＝Create 内站） ----------
I4A = walk(0x6F89A440, 256)
pin(I4A, 0x6F89A486, "or", "dword ptr [esi + 0x2d0], 0x10000")
pin(I4A, 0x6F89A492, "or", "dword ptr [esi + 0x2d0], 0x8000")

# ---------- S5 R535 既钉复钉（轻量） ----------
I5 = walk(0x6F89FDE0, 128)
pin(I5, 0x6F89FDE9, "or", "dword ptr [ecx + 0x2d0], 0x100000")
pin_bytes(0x6F89FEA0, bytes.fromhex("558bec"))

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRY6-EV 摘要（battle 台账 R537·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R535 沿留移交①「0x89f 微体带＋CCompAI ctor own-body 逐句」闭合")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 CCompAI ctor own-body [0x6f8969d0,0x6f896ef6) 1318B/175 条（全转录·结构断言＋关键站） ==")
L.append("结构断言＝call 恰 5／ret 恰 1／movdqu 恰 6／哨兵串 0x6f95254c 写站恰 8／vt 双连 {0x6f950bd0 CAgent→0x6fa6a57c CCompAI}")
for a in (0x6F8969D3, 0x6F8969D5, 0x6F8969FC, 0x6F896A01, 0x6F896A1F, 0x6F896A0B,
          0x6F896A2E, 0x6F896B4D, 0x6F896B58, 0x6F896D3C, 0x6F896DF1, 0x6F896E08, 0x6F896EF5):
    L.append(fmt(I1, a))
L.append("callee 面＝{0x6f055c90 ×2（0x6f8969fc 头/0x6f896a1f [edi+0x14] 子对象）, 0x6f3ca890（0x6f896b4d [edi+0xa8]）, "
         "0x6f896860（0x6f896b58 [edi+0x10c]）, 0x6f51a500（0x6f896d3c [edi+0x250]）}＝own-body 全库零在档＝体级沿留（域窗按需）")
L.append("")
L.append("== S2 0x89f 微体带 7 体全转录（101B/34 条） ==")
L.append("-- 0x6f89fe10 [0x6f89fe10,0x6f89fe2d) 31B/10 条＝bit0（采集使能）开关 setter（cmp/je/or 1/and 0xfffffffe·直传型同构第三例）＝e0330:81/102 join")
for t in M1:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f89fe30 [0x6f89fe30,0x6f89fe47) 25B/10 条＝CAiCaptain+0x6c bit0（CAPTAIN_FULL）开关 setter＝e0330:104 join")
for t in M2:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f89fe50 [0x6f89fe50,0x6f89fe5b) 11B/2 条＝MELEE_INSANE（0x10000）裸置位原语＝e0330:71 难度位 join")
for t in M3:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f89fe60 [0x6f89fe60,0x6f89fe65) 5B/2 条＝[ecx+0x28] bit6 置位（CAgent 域偏移·域归属沿留）")
for t in M4:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f89fe70 [0x6f89fe70,0x6f89fe7d) 13B/6 条＝[ecx+0x24] arg 直写原语（CAgent 域偏移·域归属沿留）")
for t in M5:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f89fe80 [0x6f89fe80,0x6f89fe8b) 11B/2 条＝MELEE_NEWBIE（0x8000）裸置位原语＝e0330:71 难度位 join")
for t in M6:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("-- 0x6f89fe90 [0x6f89fe90,0x6f89fe95) 5B/2 条＝[ecx+0x28] bit6 清位（与 0x6f89fe60 成对）")
for t in M7:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("")
L.append("== S3 微体带 caller 三通道普查（整带零引用＝死码候选族·带界逐体登记） ==")
L.append("7 体 E8/E9/全节 dword 全恰 0＝与 0x894 直传型族/FUN_6f89fde0 同形态（VC6 未引用成员函数带·R531②/R534③/R535② 先例同形）")
L.append("难度位写方活形唯一＝CAiPlayer::Create 内站（0x6f89a486/0x6f89a492·e0330:71 既档）＝0x6f89fe50/0x6f89fe80 零引用不承载运行期写")
L.append("")
L.append("== S4 e0330 既档 join 复钉（Create 难度位站·imm 值对合） ==")
for a in (0x6F89A486, 0x6F89A492):
    L.append(fmt(I4A, a))
L.append("")
L.append("== S5 R535 既钉复钉 ==")
L.append(fmt(I5, 0x6F89FDE9))
L.append("  0x6f89fea0: 55 8b ec（AddProduce 序言钉·e0330:83）")
L.append("")
L.append("== 定谳 ==")
L.append("① R535 沿留①闭合＝CCompAI ctor own-body 175 条全转录（R535 extent/关键站复钉＋本刀结构断言 call 恰 5/ret 恰 1/movdqu 恰 6/"
         "哨兵 0x6f95254c 恰 8/vt 双连）＝头 SEH（0x6f9411b5）→基类链 vt {CAgent→CCompAI}→字段初始化域（+0x20..+0xa4 零/哨兵）→"
         "子对象 ctor 三站 {[edi+0xa8]→0x6f3ca890/[edi+0x10c]→0x6f896860/[edi+0x250]→0x6f51a500}→CAgentPtr 组清零域 {+0x2a0/+0x2ac/+0x2b8}"
         "→+0x2d0 flags 清零（0x6f896df1·R535 既钉）→+0x2d4..+0x320 尾域清零→SEH 尾 ret")
L.append("② 0x89f 微体带 7 体全转录 101B/34 条＝{bit0 采集使能开关（同构第三例）, CAiCaptain+0x6c CAPTAIN_FULL 开关, MELEE_INSANE 裸置位, "
         "[+0x28] bit6 置位, [+0x24] 直写, MELEE_NEWBIE 裸置位, [+0x28] bit6 清位}＝e0330:81/104/71 既档 join 三面")
L.append("③ 整带死码候选族＝7 体三通道（E8/E9/dword 全节）全恰 0＝VC6 未引用成员函数带（R531②/R534③/R535② 先例同形第四批）；"
         "难度位写方活形唯一＝Create 内站＝0x6f89fe50/0x6f89fe80 不承载运行期写")
L.append("④ ctor callee 四名 own-body 全库零在档＝体级沿留（0x6f055c90 头+0x14 双站/0x6f3ca890/0x6f896860/0x6f51a500·域窗按需）；"
         "[ecx+0x24]/[ecx+0x28] 偏移对象域（CAgent 层）归属沿留")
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
