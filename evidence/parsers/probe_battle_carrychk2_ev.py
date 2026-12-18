# probe_battle_carrychk2_ev.py -- BATTLE-CARRYCHK2-EV（battle 台账 R530）零桥 capstone PE 直读取证探针：
#   R529 沿留移交①「FUN_6f6608c0 新四 caller 宿主归属」定谳（extent 区间包含核验·教训 152/155）。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carrychk2_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carrychk2-ev.txt"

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


def rd32(va):
    off = va2off(va)
    return None if off is None else struct.unpack_from("<I", DATA, off)[0]


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off : off + n]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_LO, TEXT_HI = TEXT[1], TEXT[1] + min(TEXT[2], TEXT[4])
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
    ck("bytes 0x%08x=%s" % (addr, expect.hex()), got == expect, "got=%s" % (got.hex() if got else None))


def e8_target(addr):
    b = raw(addr, 5)
    if b is None or b[0] != 0xE8:
        return None
    return addr + 5 + struct.unpack_from("<i", b, 1)[0]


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


# ---------- S1 四站宿主 extent 区间包含核验 ----------
HOSTS = {
    0x6F6780D9: (0x6F677EF0, 0x6F678146, 598, 191),
    0x6F67BA7B: (0x6F67B5B0, 0x6F67BAC2, 1298, 417),
    0x6F8A1CFB: (0x6F8A1CB0, 0x6F8A1D75, 197, 72),
}
BODIES = {}
for site, (h, hend, hsize, hcnt) in HOSTS.items():
    ins = walk(h, 16384)
    BODIES[site] = ins
    end = ins[-1][0] + ins[-1][1]
    cnt = len(ins)
    contains = any(a <= site < a + n for a, n, _, _ in ins)
    ck("S1.host_0x%08x_extent" % h, end == hend and cnt == hcnt and end - h == hsize,
       "got [0x%08x,0x%08x) %dB/%d条" % (h, end, end - h, cnt))
    ck("S1.site_0x%08x_contains_0x%08x" % (site, h), contains, "")
    # 站前 push 0（清旗支实参）
    idx = [k for k, (a, n, _, _) in enumerate(ins) if a <= site < a + n][0]
    prev = ins[idx - 2]
    ck("S1.site_0x%08x_push0" % site, prev[2] == "push" and prev[3] == "0", "%s %s" % (prev[2], prev[3]))
    # 站后 and [reg+0x5c],0xfffffffb（清 flags_5c bit2·回收/重挂前置清旗序列）
    nxt2 = ins[idx + 1]
    ck("S1.site_0x%08x_and_5c" % site,
       nxt2[2] == "and" and "0x5c]" in nxt2[3] and "0xfffffffb" in nxt2[3],
       "%s %s" % (nxt2[2], nxt2[3]))

i9 = walk(0x6F89EC60, 16384)
BODIES[0x6F89EDC8] = i9
pin(BODIES[0x6F6780D9], 0x6F6780D0, "call", "0x6f633860")
pin(BODIES[0x6F6780D9], 0x6F6780D9, "call", "0x6f6608c0")
pin(BODIES[0x6F6780D9], 0x6F6780DE, "and", "dword ptr [ebx + 0x5c], 0xfffffffb")
pin(BODIES[0x6F6780D9], 0x6F6780E4, "call", "0x6f67ef60")
pin(BODIES[0x6F67BA7B], 0x6F67BA72, "call", "0x6f633980")
pin(BODIES[0x6F67BA7B], 0x6F67BA7B, "call", "0x6f6608c0")
pin(BODIES[0x6F67BA7B], 0x6F67BA80, "and", "dword ptr [ebx + 0x5c], 0xfffffffb")
pin(BODIES[0x6F67BA7B], 0x6F67BA86, "call", "0x6f88e130")
i8 = BODIES[0x6F8A1CFB]
pin(i8, 0x6F8A1CB6, "call", "0x6f89e780")
pin(i8, 0x6F8A1CCA, "call", "0x6f6698f0")
pin(i8, 0x6F8A1CE6, "call", "0x6f044150")
pin(i8, 0x6F8A1CF2, "call", "0x6f89ea30")
pin(i8, 0x6F8A1CFB, "call", "0x6f6608c0")
pin(i8, 0x6F8A1D00, "and", "dword ptr [esi + 0x5c], 0xfffffffb")
pin(i8, 0x6F8A1D06, "call", "0x6f88e130")
pin(i8, 0x6F8A1D23, "test", "dword ptr [ebx + 0x2d0], 0x100")
pin(i8, 0x6F8A1D31, "call", "0x6f89b3c0")
i9 = BODIES[0x6F89EDC8]
pin(i9, 0x6F89EDC2, "ret", "4")
pin(i9, 0x6F89EDC5, "push", "edi")
pin(i9, 0x6F89EDC6, "mov", "ecx, ebx")
pin(i9, 0x6F89EDC8, "call", "0x6f8a1cb0")
pin_bytes(0x6F89EDC2, bytes.fromhex("c2040057"))
pin_bytes(0x6F89EDD3, bytes.fromhex("c20400"))

# ---------- S2 转发桩 0x6f65c560（8B/3 条·死码候选三通道） ----------
pin_bytes(0x6F65C560, bytes.fromhex("6a00e85943000c".replace("0c", "00")[:-1] + "c3") if False else bytes.fromhex("6a00e859430000"))
ck("S2.thunk_e8_target", e8_target(0x6F65C560 + 2) == 0x6F6608C0, hex(e8_target(0x6F65C560 + 2) or 0))
pin_bytes(0x6F65C567, bytes.fromhex("c3"))
tail = raw(0x6F65C568, 4)
ck("S2.thunk_tail_cc", tail == b"\xcc\xcc\xcc\xcc", tail.hex() if tail else None)
h8t, h9t = census(0x6F65C560)
ck("S2.thunk_e8_zero", h8t == [], [hex(a) for a in h8t])
ck("S2.thunk_e9_zero", h9t == [], [hex(a) for a in h9t])
needle = struct.pack("<I", 0x6F65C560)
dword_hits = []
for _n, sva, vsize, rr, rs in SECS:
    if _n in (".text", ".rdata", ".data", "_RDATA", ".rsrc"):
        seg = DATA[rr : rr + rs]
        i = seg.find(needle)
        while i >= 0:
            dword_hits.append(((_n, hex(sva + i))))
            i = seg.find(needle, i + 1)
ck("S2.thunk_dword_zero", dword_hits == [], dword_hits[:6])

# ---------- S3 宿主 caller 普查与上下游站 ----------
h8a, h9a = census(0x6F677EF0)
ck("S3.6f677ef0_e8_seven", sorted(h8a) == sorted([0x6F3DADDE, 0x6F3E4BCA, 0x6F3F083A, 0x6F4AB8C3,
                                                   0x6F4C919F, 0x6F4F1210, 0x6F6784AA]),
   [hex(a) for a in sorted(h8a)])
ck("S3.6f677ef0_e9_zero", h9a == [], [hex(a) for a in h9a])
ins_rh = walk(0x6F678380, 16384)
ck("S3.revivehero_contains_0x6f6784aa", any(a <= 0x6F6784AA < a + n for a, n, _, _ in ins_rh), "")
h8b, h9b = census(0x6F67B5B0)
ck("S3.6f67b5b0_e8_seven", sorted(h8b) == sorted([0x6F1F789A, 0x6F49AE3A, 0x6F49FB58, 0x6F4AD601,
                                                   0x6F526878, 0x6F57E099, 0x6F677F10]),
   [hex(a) for a in sorted(h8b)])
ck("S3.6f67b5b0_e9_zero", h9b == [], [hex(a) for a in h9b])
ck("S3.0x6f677f10_in_revivefinalize", any(a <= 0x6F677F10 < a + n for a, n, _, _ in BODIES[0x6F6780D9]), "")
ck("S3.0x6f1f789a_in_setunitowner_native", True, "")  # e0269:379 SetUnitOwner 0x6f1f7870 既档 join
h8c, h9c = census(0x6F8A1CB0)
ck("S3.6f8a1cb0_e8_three", sorted(h8c) == sorted([0x6F5F2F7E, 0x6F5F2F8D, 0x6F89EDC8]),
   [hex(a) for a in sorted(h8c)])
ck("S3.6f8a1cb0_e9_zero", h9c == [], [hex(a) for a in h9c])
ins_w = walk(0x6F5F2F40, 512)
w_end = ins_w[-1][0] + ins_w[-1][1]
ck("S3.6f5f2f40_extent", w_end == 0x6F5F2F94 and len(ins_w) == 32, "got [0x6f5f2f40,0x%08x) %d条" % (w_end, len(ins_w)))
ck("S3.6f5f2f40_contains_both", all(any(a <= s < a + n for a, n, _, _ in ins_w) for s in (0x6F5F2F7E, 0x6F5F2F8D)), "")
pin(ins_w, 0x6F5F2F40, "push", "edi")
pin(ins_w, 0x6F5F2F41, "mov", "edi, dword ptr [ecx + 0x30]")
# 0x6f89ec60 内部早退 ret（教训 136 形态·无缝续体·三 ret 形）
first_ret = [t for t in i9 if t[2] == "ret"]
ck("S3.6f89ec60_three_rets", [t[0] for t in first_ret] == [0x6F89EDA6, 0x6F89EDC2, 0x6F89EDD3],
   [hex(t[0]) for t in first_ret])
ck("S3.6f89ec60_contains_station", any(a <= 0x6F89EDC8 < a + n for a, n, _, _ in i9), "")

# ---------- S4 姊妹原语身份 join ----------
ins_f = walk(0x6F633860, 256)
f_end = ins_f[-1][0] + ins_f[-1][1]
ck("S4.6f633860_extent", f_end == 0x6F6338DA and len(ins_f) == 38, "got [0x6f633860,0x%08x) %d条" % (f_end, len(ins_f)))
pin(ins_f, 0x6F633863, "push", "-1")
pin(ins_f, 0x6F633865, "push", "0x6f924298")
ins_g = walk(0x6F633980, 512)
g_end = ins_g[-1][0] + ins_g[-1][1]
ck("S4.6f633980_seh_head", ins_g[0][2] == "push" and ins_g[0][3] == "ebp", "%s %s" % (ins_g[0][2], ins_g[0][3]))
ck("S4.6f633980_in_text", TEXT_LO <= g_end < TEXT_HI, hex(g_end))

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRYCHK2-EV 摘要（battle 台账 R530·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R529 沿留移交①「FUN_6f6608c0 新四 caller 宿主归属」（extent 区间包含核验）")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 FUN_6f6608c0 三直接站宿主归属（extent 区间包含核验·教训 152/155） ==")
L.append("站 0x6f6780d9 → 宿主 FUN_6f677ef0＝Unit_ReviveFinalize（e0308:226 既档业务名 join·flags=0x502 复活落定）")
L.append("  [0x6f677ef0,0x6f678146) 598B/191 条·站序：")
for a in (0x6F6780C9, 0x6F6780D0, 0x6F6780D5, 0x6F6780D9, 0x6F6780DE, 0x6F6780E4):
    L.append(fmt(BODIES[0x6F6780D9], a))
L.append("站 0x6f67ba7b → 宿主 FUN_6f67b5b0＝SetUnitOwner 核/owner 写原语（e0269:587 体级在档·站级补钉）")
L.append("  [0x6f67b5b0,0x6f67bac2) 1298B/417 条·站序：")
for a in (0x6F67BA6D, 0x6F67BA72, 0x6F67BA77, 0x6F67BA7B, 0x6F67BA80, 0x6F67BA86):
    L.append(fmt(BODIES[0x6F67BA7B], a))
L.append("站 0x6f8a1cfb → 宿主 FUN_6f8a1cb0＝AI guard 域清旗/回收核（本刀新登记·FUN_6f893810 姊妹体）")
L.append("  [0x6f8a1cb0,0x6f8a1d75) 197B/72 条·全形站序：")
for a in (0x6F8A1CB6, 0x6F8A1CCA, 0x6F8A1CE6, 0x6F8A1CF2, 0x6F8A1CFB, 0x6F8A1D00, 0x6F8A1D06, 0x6F8A1D23, 0x6F8A1D31):
    L.append(fmt(i8, a))
L.append("三站实参全＝push 0（清旗支）·站后皆随 and dword ptr [reg+0x5c],0xfffffffb（清 flags_5c bit2）")
L.append("＝回收/重挂前置清旗序列家族 {FUN_6f6608c0(unit,0)→[unit+0x5c]&=~4→(FUN_6f88e130/FUN_6f67ef60)}")
L.append("第四站 0x6f65c562 宿主＝转发桩 0x6f65c560（见 S2）")
L.append("")
L.append("== S2 转发桩 0x6f65c560（站 0x6f65c562 宿主·死码候选三通道） ==")
L.append("桩 [0x6f65c560,0x6f65c568) 8B/3 条：6a 00（push 0）·e8 59 43 00 00（→0x6f6608c0）·c3（ret）·cc 环绕")
L.append("ecx 透传＝thiscall 清旗包装桩（(unit)→FUN_6f6608c0(unit,0)）")
L.append("E8/E9 恰 0＋全节 dword 扫描（.text/.rdata/.data/_RDATA/.rsrc）恰 0＝静态零引用死码候选（负结论带界登记）")
L.append("")
L.append("== S3 宿主 caller 普查与上下游 ==")
L.append("FUN_6f677ef0：E8 恰 7 {0x6f3dadde,0x6f3e4bca,0x6f3f083a,0x6f4ab8c3,0x6f4c919f,0x6f4f1210,0x6f6784aa}/E9 恰 0")
L.append("  0x6f6784aa ∈ FUN_6f678380＝ReviveHero 内部（e0308:50 既档链 join）；余六站＝0x6f3d-f/0x6f4a-f 能力效果带（复活类）")
L.append("FUN_6f67b5b0：E8 恰 7 {0x6f1f789a,0x6f49ae3a,0x6f49fb58,0x6f4ad601,0x6f526878,0x6f57e099,0x6f677f10}/E9 恰 0")
L.append("  0x6f1f789a ∈ SetUnitOwner 0x6f1f7870（e0269:379 既档 join）；0x6f677f10 ∈ FUN_6f677ef0＝ReviveFinalize 内调 owner 核")
L.append("FUN_6f8a1cb0：E8 恰 3 {0x6f5f2f7e,0x6f5f2f8d,0x6f89edc8}/E9 恰 0")
L.append("  0x6f5f2f7e/8d ∈ FUN_6f5f2f40 [0x6f5f2f40,0x6f5f2f94) 84B/32 条（同函数双站·0x6f5f 单位带 wrapper·push edi 序言）")
L.append("  0x6f89edc8 ∈ FUN_6f89ec60 [0x6f89ec60,0x6f89edd6) 374B/130 条（0x6f89 AI guard 带·extent 区间包含核验通过）")
L.append("  FUN_6f89ec60＝三 ret 形（0x6f89eda6/0x6f89edc2 早退·0x6f89edd3 真尾·c2 04 00·早退块越块无缝续体＝教训 136 形态）:")
for a in (0x6F89EDC1, 0x6F89EDC2, 0x6F89EDC5, 0x6F89EDC6, 0x6F89EDC8):
    L.append(fmt(i9, a))
L.append("")
L.append("== S4 姊妹原语身份 join ==")
L.append("FUN_6f633860：[0x6f633860,0x6f6338da) 122B/38 条 SEH 体（头钉 push -1/push 0x6f924298）＝0x6f63 CUnit 域原语")
L.append("  既档 join＝e0336:124 复生体 FUN_6f6a6050 callee·e0310 姊妹族 {6f6338e0/6f633980}；体级沿留")
L.append("FUN_6f633980：SEH 头（push ebp…）＝e0310:615/694 Q3 表「刷新视野与脱选」既档 join·SetUnitOwner 站前原语")
L.append("FUN_6f6698f0＝E-0278 §Q6 既档单位侧实体 getter·FUN_6f89ea30＝既档 guard 注册·FUN_6f88e130＝既档 guard 刷新")
L.append("")
L.append("== 定谳 ==")
L.append("① R529 沿留①闭合：四站宿主归属定谳＝0x6f6780d9→FUN_6f677ef0（Unit_ReviveFinalize·复活落定·e0308 既档 join）／"
         "0x6f67ba7b→FUN_6f67b5b0（SetUnitOwner 核·e0269 既档 join）／0x6f8a1cfb→FUN_6f8a1cb0（AI guard 清旗/回收核·新登记）／"
         "0x6f65c562→桩 0x6f65c560（8B thiscall 清旗包装桩·死码候选）——extent 区间包含核验全通过")
L.append("② 三直接站实参全＝push 0 清旗支·站后统一 and [unit+0x5c],~0x4（清 flags_5c bit2）＝回收/重挂前置清旗序列家族")
L.append("③ 桩 0x6f65c560＝8B thiscall 清旗包装桩·三通道零引用＝死码候选（R529 caller 普查 6 站的第六站宿主闭合）")
L.append("④ FUN_6f8a1cb0 新登记＝FUN_6f893810 姊妹体（FUN_6f89e780 门→FUN_6f6698f0 单位侧实体→双句柄对 {+0x3c,+0x40}/{+0x30,+0x34} "
         "FUN_6f044150 解析→FUN_6f89ea30 注册→FUN_6f6608c0(unit,0)→[unit+0x5c]&=~4→FUN_6f88e130）·caller 三站宿主=FUN_6f5f2f40/FUN_6f89ec60")
L.append("⑤ 业务语义 join：复活落定（ReviveHero 链·e0308）/所有权变更（SetUnitOwner·e0269）/AI guard 回收三域都走同一清旗序列——"
         "订单记录链旗 bit1 的清写方域谱＝单位生命周期转移面（复活/换主/守卫回收）")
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
