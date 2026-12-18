# probe_battle_carrychk3_ev.py -- BATTLE-CARRYCHK3-EV（battle 台账 R532）零桥 capstone PE 直读取证探针：
#   R531 沿留移交①「FUN_6f8a1cb0 深体语义」闭合＝全转录（尾段补全）＋FUN_6f89e780/FUN_6f89b3c0 既档复钉
#   ＋arg1=AI 对象定谳（FUN_6f5f2f40 机械链）＋caller 普查。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carrychk3_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carrychk3-ev.txt"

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
    ck("bytes 0x%08x=%s" % (addr, expect.hex()), got == expect, "got=%s" % (got.hex() if got else None))


def br_target(addr, op0):
    b = raw(addr, 5)
    if b is None or b[0] != op0:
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


# ---------- S1 FUN_6f8a1cb0 全转录（197B/72 条·双段） ----------
I1 = walk(0x6F8A1CB0, 512)
end1 = I1[-1][0] + I1[-1][1]
ck("S1.extent", end1 == 0x6F8A1D75 and len(I1) == 72 and end1 - 0x6F8A1CB0 == 197,
   "got [0x6f8a1cb0,0x%08x) %d条" % (end1, len(I1)))
# 头段（R531 既钉复钉）
pin(I1, 0x6F8A1CB6, "call", "0x6f89e780")
pin(I1, 0x6F8A1CCA, "call", "0x6f6698f0")
pin(I1, 0x6F8A1CE1, "cmp", "edx, -1")
pin(I1, 0x6F8A1CE6, "call", "0x6f044150")
pin(I1, 0x6F8A1CF2, "call", "0x6f89ea30")
pin(I1, 0x6F8A1CFB, "call", "0x6f6608c0")
pin(I1, 0x6F8A1D00, "and", "dword ptr [esi + 0x5c], 0xfffffffb")
pin(I1, 0x6F8A1D06, "call", "0x6f88e130")
pin(I1, 0x6F8A1D11, "and", "eax, dword ptr [ecx]")
pin(I1, 0x6F8A1D16, "jne", "0x6f8a1d1c")
pin(I1, 0x6F8A1D18, "xor", "edi, edi")
pin(I1, 0x6F8A1D1C, "call", "0x6f044150")
# 尾段（本刀新转录）
pin(I1, 0x6F8A1D23, "test", "dword ptr [ebx + 0x2d0], 0x100")
pin(I1, 0x6F8A1D2D, "je", "0x6f8a1d52")
pin(I1, 0x6F8A1D31, "call", "0x6f89b3c0")
pin(I1, 0x6F8A1D36, "mov", "ebx, eax")
pin(I1, 0x6F8A1D38, "cmp", "edi, ebx")
pin(I1, 0x6F8A1D3A, "je", "0x6f8a1d6e")
pin(I1, 0x6F8A1D3C, "test", "edi, edi")
pin(I1, 0x6F8A1D3E, "je", "0x6f8a1d48")
pin(I1, 0x6F8A1D40, "push", "esi")
pin(I1, 0x6F8A1D41, "mov", "ecx, edi")
pin(I1, 0x6F8A1D43, "call", "0x6f8aa520")
pin(I1, 0x6F8A1D48, "push", "esi")
pin(I1, 0x6F8A1D49, "mov", "ecx, ebx")
pin(I1, 0x6F8A1D4B, "call", "0x6f8a4580")
pin(I1, 0x6F8A1D50, "jmp", "0x6f8a1d5e")
pin(I1, 0x6F8A1D52, "test", "edi, edi")
pin(I1, 0x6F8A1D54, "je", "0x6f8a1d5e")
pin(I1, 0x6F8A1D56, "push", "esi")
pin(I1, 0x6F8A1D57, "mov", "ecx, edi")
pin(I1, 0x6F8A1D59, "call", "0x6f8aa520")
pin(I1, 0x6F8A1D5E, "push", "1")
pin(I1, 0x6F8A1D60, "mov", "ecx, esi")
pin(I1, 0x6F8A1D62, "call", "0x6f662cc0")
pin(I1, 0x6F8A1D67, "mov", "ecx, esi")
pin(I1, 0x6F8A1D69, "call", "0x6f675d20")
pin(I1, 0x6F8A1D6E, "pop", "edi")
pin(I1, 0x6F8A1D72, "ret", "4")
pin_bytes(0x6F8A1D72, bytes.fromhex("c20400"))
tailpad = raw(0x6F8A1D75, 4)
ck("S1.tail_cc", tailpad == b"\xcc\xcc\xcc\xcc", tailpad.hex() if tailpad else None)

# ---------- S2 FUN_6f89e780 AI 运行门（e0330:169 既档复钉·45B/11 条） ----------
I2 = walk(0x6F89E780, 256)
end2 = I2[-1][0] + I2[-1][1]
ck("S2.extent", end2 == 0x6F89E7AD and len(I2) == 11 and end2 - 0x6F89E780 == 45,
   "got [0x6f89e780,0x%08x) %d条" % (end2, len(I2)))
pin(I2, 0x6F89E780, "mov", "eax, dword ptr [0x6fbe4238]")
pin(I2, 0x6F89E785, "cmp", "dword ptr [eax + 0x3e0], 0")
pin(I2, 0x6F89E78C, "je", "0x6f89e79e")
pin(I2, 0x6F89E78E, "or", "dword ptr [ecx + 0x2d0], 0x100000")
pin(I2, 0x6F89E798, "mov", "eax, 1")
pin(I2, 0x6F89E79D, "ret", "")
pin(I2, 0x6F89E79E, "mov", "eax, dword ptr [ecx + 0x2d0]")
pin(I2, 0x6F89E7A4, "shr", "eax, 0x14")
pin(I2, 0x6F89E7A7, "not", "eax")
pin(I2, 0x6F89E7A9, "and", "eax, 1")

# ---------- S3 FUN_6f89b3c0 attack-captain getter（e0330 摘要既档复钉·39B/15 条） ----------
I3 = walk(0x6F89B3C0, 256)
# 真界＝尾跳 jmp 结束处 0x6f89b3db（后随 cc×5 垫·walk 越 int3 垫过界为已知形态——界取字节级断言）
real3 = [t for t in I3 if t[0] < 0x6F89B3DB]
ck("S3.extent", len(real3) == 8 and real3[-1][0] + real3[-1][1] == 0x6F89B3DB,
   "got %d 条 真界 0x%08x" % (len(real3), real3[-1][0] + real3[-1][1]))
pin(I3, 0x6F89B3C0, "mov", "eax, dword ptr [ecx + 0x2b0]")
pin(I3, 0x6F89B3C6, "add", "ecx, 0x2ac")
pin(I3, 0x6F89B3CC, "and", "eax, dword ptr [ecx]")
pin(I3, 0x6F89B3CE, "cmp", "eax, -1")
pin(I3, 0x6F89B3D1, "jne", "0x6f89b3d6")
pin(I3, 0x6F89B3D3, "xor", "eax, eax")
ck("S3.tailjmp_target", br_target(0x6F89B3D6, 0xE9) == 0x6F044150,
   hex(br_target(0x6F89B3D6, 0xE9) or 0))
pin_bytes(0x6F89B3DB, bytes.fromhex("cc" * 5))
pin_bytes(0x6F89B3E0, bytes.fromhex("8b81f4010000"))
pin_bytes(0x6F89B3E6, bytes.fromhex("c3"))

# ---------- S4 FUN_6f5f2f40 wrapper（arg1=AI 对象定谳机械链·84B/32 条） ----------
I4 = walk(0x6F5F2F40, 512)
end4 = I4[-1][0] + I4[-1][1]
ck("S4.extent", end4 == 0x6F5F2F94 and len(I4) == 32 and end4 - 0x6F5F2F40 == 84,
   "got [0x6f5f2f40,0x%08x) %d条" % (end4, len(I4)))
pin(I4, 0x6F5F2F41, "mov", "edi, dword ptr [ecx + 0x30]")
pin(I4, 0x6F5F2F48, "call", "0x6f038ae0")
pin(I4, 0x6F5F2F5A, "call", "dword ptr [edx + 0xec]")
pin(I4, 0x6F5F2F63, "call", "0x6f1c3330")
pin(I4, 0x6F5F2F69, "lea", "ecx, [eax + 0x2d4]")
pin(I4, 0x6F5F2F74, "cmp", "eax, -1")
pin(I4, 0x6F5F2F79, "xor", "eax, eax")
ck("S4.closed_branch_target", br_target(0x6F5F2F7E, 0xE8) == 0x6F8A1CB0,
   hex(br_target(0x6F5F2F7E, 0xE8) or 0))
pin(I4, 0x6F5F2F85, "call", "0x6f044150")
ck("S4.open_branch_target", br_target(0x6F5F2F8D, 0xE8) == 0x6F8A1CB0,
   hex(br_target(0x6F5F2F8D, 0xE8) or 0))

# ---------- S5 caller 普查 ----------
for tgt, e8, e9 in ((0x6F89E780, 11, 1), (0x6F89B3C0, 55, 0), (0x6F8AA520, 15, 0),
                    (0x6F8A4580, 8, 0), (0x6F662CC0, 32, 0), (0x6F675D20, 71, 4)):
    h8, h9 = census(tgt)
    ck("S5.0x%08x_e8_%d" % (tgt, e8), len(h8) == e8, len(h8))
    ck("S5.0x%08x_e9_%d" % (tgt, e9), len(h9) == e9, len(h9))

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRYCHK3-EV 摘要（battle 台账 R532·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R531 沿留移交①「FUN_6f8a1cb0 深体语义」闭合（全转录＋既档复钉＋arg1=AI 对象定谳）")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 FUN_6f8a1cb0 全转录 [0x6f8a1cb0,0x6f8a1d75) 197B/72 条（尾段补全） ==")
L.append("头段（R531 既钉复钉）：")
for a in (0x6F8A1CB6, 0x6F8A1CCA, 0x6F8A1CE6, 0x6F8A1CF2, 0x6F8A1CFB, 0x6F8A1D00, 0x6F8A1D06):
    L.append(fmt(I1, a))
L.append("pair2 {edi+0x30,+0x34}→record2：")
for a in (0x6F8A1D11, 0x6F8A1D16, 0x6F8A1D18, 0x6F8A1D1C):
    L.append(fmt(I1, a))
L.append("尾段（本刀新转录）＝[ai+0x2d0]&0x100（bit8）门→attack-captain 让位分支：")
for a in (0x6F8A1D23, 0x6F8A1D2D, 0x6F8A1D31, 0x6F8A1D36, 0x6F8A1D38, 0x6F8A1D3A,
          0x6F8A1D3C, 0x6F8A1D3E, 0x6F8A1D43, 0x6F8A1D4B, 0x6F8A1D59):
    L.append(fmt(I1, a))
L.append("共尾＝打断指令清场＋收尾：")
for a in (0x6F8A1D5E, 0x6F8A1D62, 0x6F8A1D69, 0x6F8A1D72):
    L.append(fmt(I1, a))
L.append("")
L.append("== S2 FUN_6f89e780 AI 运行门（e0330:169 既档零重证复钉·逐字对合） [0x6f89e780,0x6f89e7ad) 45B/11 条 ==")
for a in (0x6F89E780, 0x6F89E785, 0x6F89E78C, 0x6F89E78E, 0x6F89E798, 0x6F89E79D,
          0x6F89E79E, 0x6F89E7A4, 0x6F89E7A7, 0x6F89E7A9):
    L.append(fmt(I2, a))
L.append("")
L.append("== S3 FUN_6f89b3c0 attack-captain getter（e0330 AI-deep 摘要既档复钉·真界 [0x6f89b3c0,0x6f89b3db) 27B/8 条＋cc×5 垫） ==")
for a in (0x6F89B3C0, 0x6F89B3C6, 0x6F89B3CC, 0x6F89B3CE, 0x6F89B3D1, 0x6F89B3D3):
    L.append(fmt(I3, a))
L.append("  0x6f89b3d6: jmp 0x%08x（E9 尾跳 FUN_6f044150＝句柄对解析体复用）" % (br_target(0x6F89B3D6, 0xE9) or 0))
L.append("  尾后 cc×5＋邻体头 0x6f89b3e0 mov eax,[ecx+0x1f4]（边界钉）")
L.append("")
L.append("== S4 FUN_6f5f2f40 wrapper（arg1=AI 对象定谳机械链·84B/32 条） ==")
for a in (0x6F5F2F41, 0x6F5F2F48, 0x6F5F2F5A, 0x6F5F2F63, 0x6F5F2F69, 0x6F5F2F74,
          0x6F5F2F79, 0x6F5F2F85):
    L.append(fmt(I4, a))
L.append("  双 call 站 0x6f5f2f7e/0x6f5f2f8d → 0x%08x / 0x%08x（同 callee FUN_6f8a1cb0）"
         % (br_target(0x6F5F2F7E, 0xE8) or 0, br_target(0x6F5F2F8D, 0xE8) or 0))
L.append("")
L.append("== S5 caller 普查（E8+E9 双通道全 .text） ==")
L.append("FUN_6f89e780：E8 恰 11（0x6f89-8a 带 10）/E9 恰 1")
L.append("FUN_6f89b3c0：E8 恰 55（带内 32）/E9 恰 0")
L.append("FUN_6f8aa520：E8 恰 15（带内 15＝纯 AI 域）/E9 恰 0（e0278 §Q6 既档第二注册 join）")
L.append("FUN_6f8a4580：E8 恰 8（带内 8＝纯 AI 域）/E9 恰 0（e0211:1298 boolexpr receiver 既档站 join·体级沿留）")
L.append("FUN_6f662cc0：E8 恰 32（带内 4）/E9 恰 0（e0318:27 SetUnitPosition 打断原语＋e0264:656 发射核接受支既档 join）")
L.append("FUN_6f675d20：E8 恰 71（带内 24）/E9 恰 4（e0330:304/e0250:1689 收尾原语既档 join·体级沿留）")
L.append("")
L.append("== 定谳 ==")
L.append("① R531① 闭合＝FUN_6f8a1cb0 全转录 72 条（尾段补全）＝**AI guard 单位指派/回收核（指令清场＋attack-captain 让位分支）**")
L.append("② arg1=AI 对象定谳＝FUN_6f5f2f40 机械链（[unit+0x30] 惰取 FUN_6f038ae0→unit vt+0xec owner→FUN_6f1c3330→"
         "[玩家+0x2d4] 句柄对→FUN_6f044150→FUN_6f8a1cb0(ai,unit)）＋FUN_6f89e780 门 [ecx+0x2d0]＋FUN_6f89b3c0 "
         "CAgentPtr {ai+0x2b0/+0x2ac}＝e0330 AI 域既档 join＝**称谓精化＝R531 定谳④/§Q6「guard 实体」实为 AI 对象**"
         "（e0330 域称谓·历史节原文不回改·本节正引）")
L.append("③ FUN_6f89e780/FUN_6f89b3c0＝e0330 既档零重证复钉（[0x6fbe4238+0x3e0]→[ai+0x2d0]|0x100000/ret1｜!(bit20)；"
         "CAgentPtr {+0x2b0/+0x2ac}→FUN_6f044150 尾跳）")
L.append("④ 尾段语义＝[ai+0x2d0]&0x100（bit8·新位登记——同 dword bit20/bit0x100000 既档 e0330:169·语义名沿留）门→"
         "captain=FUN_6f89b3c0(ai)→record2==captain 让位退出／record2≠0→FUN_6f8aa520(record2,unit) 第二注册（§Q6 既档）→"
         "FUN_6f8a4580(ai,unit)（新 callee·纯 AI 带·e0211:1298 boolexpr receiver join·体级沿留）→共尾 "
         "FUN_6f662cc0(unit,1)（打断指令清场·e0318/e0264 既档 join）→FUN_6f675d20(unit)（收尾·e0330/e0250 既档 join·体级沿留）")
L.append("⑤ 链关支观察＝FUN_6f5f2f40 玩家 [player+0x2d4] 对关（−1/−1）传 ai=0＝FUN_6f89e780 无空门潜在空引径"
         "（静态读数·运行期可达性未证＝沿留）")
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
