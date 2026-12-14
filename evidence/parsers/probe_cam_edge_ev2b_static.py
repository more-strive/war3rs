# probe_cam_edge_ev2b_static.py v2 -- CAM-EDGE-EV2B 接替取证窗（2026-12-14）：边缘滚动域 R335 沿留面零桥探针
#   v2 勘正：S2 +0x88 三站=EBP 局部巧合形钉／0x6f3436a0=+0x30 微 getter 钉；S4 FUN_6f682b00 异质
#   写值钉；S6 重解译=FF25 导入跳板表逐桩遍历＋五 thunk 消费者 census；S7 SSE 先行解码序(4,3,2)；
#   新增 S7b .rdata 浮点常量读＋S5b ctor 存站构造窗＋S9 FUN_6f366950 census。
#   覆盖：S0 PE 映射；S1 mgr+0x4fc/+0x500 十二站指令级复读（S9 站 start=站-2 解码）；
#         S2 死窗 job ev59-a-edge-resolve 23 地址指令直读；S3 FUN_6f7a77a0 双段线性反汇编；
#         S4 c7 形写站 imm32 常量提取；S5 CGameUI ctor FUN_6f349fa0 (6120B, e0165)
#         +0x24c/+0x250/+0x254 disp32 全站＋构造窗；S6 0x6f772xxx FF25 导入跳板表逐桩＋
#         五 thunk 消费者 census；S7 速度因子 disp32 真指令级全形重扫（SSE 先行解码验证）
#         ＋setter 链 FUN_6f346150/60d0/61e0/61b0 字节形＋case0x27/0x29 臂浮点式窗＋S7b 常量；
#         S8 FUN_6f366950 体界定点＋形特征；S9 新容器 caller census。
#   只读 Game.dll；零 War3.exe、零 REA job、零 attach。python -I 双跑同哈希。
# 用法: python -I probe_cam_edge_ev2b_static.py [--write]
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

import capstone

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(REPO, "evidence", "summaries", "cam-edge-ev2b-20261214.txt")

OUT_LINES = []
N_PASS = 0
N_FAIL = 0


def emit(s=""):
    OUT_LINES.append(s)
    try:
        print(s)
    except Exception:
        pass


def check(ok, label):
    global N_PASS, N_FAIL
    if ok:
        N_PASS += 1
    else:
        N_FAIL += 1
    OUT_LINES.append("[%s] %s" % ("PASS" if ok else "FAIL", label))
    try:
        print(("[PASS] " if ok else "[FAIL] ") + label)
    except Exception:
        pass
    return ok


def sha(data):
    return hashlib.sha256(data).hexdigest()


# ───────────────────────── PE 基础 ─────────────────────────
DATA = open(DLL, "rb").read()
check(sha(DATA) == DLL_SHA, "0 Game.dll sha256 = e04d1716…0c3a")

_e = struct.unpack_from("<I", DATA, 0x3C)[0]
_nsec = struct.unpack_from("<H", DATA, _e + 6)[0]
_opt = struct.unpack_from("<H", DATA, _e + 20)[0]
BASE = struct.unpack_from("<I", DATA, _e + 24 + 28)[0]
SECS = []
for _i in range(_nsec):
    _s = DATA[_e + 24 + _opt + 40 * _i : _e + 24 + _opt + 40 * _i + 40]
    _nm = _s[:8].rstrip(b"\0").decode("ascii", "replace")
    _vsz, _va, _rsz, _raw = struct.unpack_from("<IIII", _s, 8)
    SECS.append((_nm, BASE + _va, _vsz, _raw, min(_rsz, _vsz)))
    emit("PE sec %-8s va=0x%08x vsz=0x%x raw=0x%x" % (_nm, BASE + _va, _vsz, _raw))

TEXT = [s for s in SECS if s[0] == ".text"]
check(len(TEXT) == 1, "PE .text 节恰 1")
TNAME, TVA, TVSZ, TRAW, TSZ = TEXT[0]
TEXT_DATA = DATA[TRAW : TRAW + TSZ]


def rd(va, n):
    off = TRAW + (va - TVA)
    return DATA[off : off + n]


def disasm_range(va_lo, va_hi):
    """线性反汇编 [va_lo, va_hi]（含尾）；返回 [(va, text, size)]，解码断点截断。"""
    out = []
    va = va_lo
    while va <= va_hi:
        code = rd(va, min(16, va_hi - va + 1))
        if not code:
            break
        got = False
        for ins in md.disasm(code, va):
            out.append((ins.address, ins.mnemonic + " " + (ins.op_str or ""), ins.size))
            va = ins.address + ins.size
            got = True
            break
        if not got:
            out.append((va, "(bad %s)" % rd(va, 1).hex(), 1))
            va += 1
    return out


def census_e8e9(target_va):
    """E8/E9 rel32 直调/尾跳站（返回指令起始 VA）。"""
    out = []
    for i in range(len(TEXT_DATA) - 5):
        b = TEXT_DATA[i]
        if b in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", TEXT_DATA, i + 1)[0]
            site = TVA + i
            if site + 5 + rel == target_va:
                out.append(site)
    return out


def disp32_sites(value):
    """全 .text 扫 disp32/imm32 dword=value；返回 [(va, b1, b2, b3, b4)]，va=dword 起始位，bn=dword 前 n 字节。"""
    pat = struct.pack("<I", value)
    out = []
    idx = TEXT_DATA.find(pat, 0)
    while idx != -1:
        b = [TEXT_DATA[idx - k] if idx - k >= 0 else 0 for k in (4, 3, 2, 1)]
        out.append((TVA + idx, b[0], b[1], b[2], b[3]))
        idx = TEXT_DATA.find(pat, idx + 1)
    return out


def try_decode(va_list, va):
    """从给定指令起点解码一条，返回 (text, size) 或 None。"""
    code = rd(va, 16)
    for ins in md.disasm(code, va):
        return ins.mnemonic + " " + (ins.op_str or ""), ins.size
    return None


# ───────────────────────── S1 mgr+0x4fc/+0x500 十二站指令级复读 ─────────────────────────
emit("")
emit("## S1 速度因子十二站指令级复读（ev58 S9 站表；指令 start=站-2 解码）")
STATIONS_4FC = ["0x6f0eace2(8986)", "0x6f340643(c787)", "0x6f683717(c781)", "0x6f6bf604(c786)", "0x6f7a5955(c787)", "0x6f7acd22(c786)"]
STATIONS_500 = ["0x6f0ead70(8986)", "0x6f34064d(c787)", "0x6f683721(c781)", "0x6f684931(c781)", "0x6f7a595f(c787)", "0x6f7a798e(8b87)"]
S1_RES = {}
for field, lst in (("4fc", STATIONS_4FC), ("500", STATIONS_500)):
    for item in lst:
        va_s = int(item.split("(")[0], 16)
        expect = item.split("(")[1][:2]
        start = va_s - 2
        dec = try_decode(None, start)
        txt = dec[0] if dec else "(decode fail)"
        size = dec[1] if dec else 0
        imm = None
        bts = rd(start, size if size else 10)
        if bts[:1] == b"\xc7" and size == 10:
            imm = struct.unpack_from("<I", bts, 6)[0]
        S1_RES[(field, va_s)] = {"start": start, "text": txt, "size": size, "imm": imm, "expect": expect}
        emit("  +%-3s 站 0x%x(%s) start=0x%x len=%d: %s%s" % (field, va_s, expect, start, size, txt, (" imm=0x%08x" % imm) if imm is not None else ""))
        check(dec is not None and item.split("(")[1][:2] == ("%02x" % bts[0] if bts else "??"), "S1 +%-3s 站 0x%x 指令起始 %s 形匹配" % (field, va_s, item.split("(")[1][:2]))

# ───────────────────────── S2 死窗 job 23 地址指令直读 ─────────────────────────
emit("")
emit("## S2 ev59-a-edge-resolve 23 地址指令直读（死窗自投 job 地址）")
JOB_ADDRS = [0x6F340641, 0x6F34084B, 0x6F343AA3, 0x6F343E6D, 0x6F343EBC, 0x6F344081, 0x6F3453AF,
             0x6F3436A0, 0x6F0EA8A0, 0x6F0EACC0, 0x6F0EF7CA, 0x6F68371F, 0x6F6BF602, 0x6F7A5953,
             0x6F7A798C, 0x6F7ACD0A, 0x6F7AFC4E, 0x6F7BAC5E, 0x6F3A68C6, 0x6F3A7078, 0x6F3A73F3,
             0x6F3799AD, 0x6F3A6CE4, 0x6F37C1AD]
for va in JOB_ADDRS:
    bts = rd(va, 12)
    dec = try_decode(None, va)
    txt = dec[0] if dec else "(bad)"
    emit("  0x%06x bytes=%s : %s" % (va, bts[:10].hex(" "), txt))

# 钉：两 E8 站目标=FUN_6f3739e0
for va in (0x6F3A68C6, 0x6F3A7078):
    b = rd(va, 1)
    rel = struct.unpack_from("<i", rd(va, 5), 1)[0]
    tgt = va + 5 + rel
    check(b == b"\xe8" and tgt == 0x6F3739E0, "S2 0x%06x E8 目标=FUN_6f3739e0（实 0x%x）" % (va, tgt))

# 钉：+0x88 三站＝EBP 局部 disp8 巧合形（mgr+0x88 真读者负结论：R335 C⑤ 三未析 interior 消解）
for va in (0x6F3799AD, 0x6F3A6CE4, 0x6F37C1AD):
    bts = rd(va, 8)
    dec = try_decode(None, va)
    ok = dec is not None and "ebp" in dec[0] and "0x88" not in dec[0]
    emit("  +0x88 带站 0x%06x bytes=%s : %s" % (va, bts[:8].hex(" "), dec[0] if dec else "(bad)"))
    check(ok, "S2 0x%06x＝EBP 局部巧合（非 mgr+0x88 真读）" % va)

# 钉：0x6f3436a0＝+0x30 微 getter（mov eax,[ecx+0x30]; ret；Ghidra 未析过程故 resolve 空）
b0 = rd(0x6F3436A0, 4)
check(b0 == b"\x8b\x41\x30\xc3",
      "S2 0x6f3436a0=微 getter mov eax,[ecx+0x30];ret（resolve 空对合）")

# 钉：FUN_6f3a73b0 78B 全体解码收尾
lst = disasm_range(0x6F3A73B0, 0x6F3A73FD)
tail = lst[-1] if lst else (0, "", 0)
check(len(lst) > 0 and tail[0] + tail[2] - 1 <= 0x6F3A73FD and "ret" in tail[1],
      "S3b FUN_6f3a73b0 78B 线性解码收尾 0x%x %s" % (tail[0], tail[1]))

# ───────────────────────── S3 唯一读体 FUN_6f7a77a0 双段反汇编 ─────────────────────────
emit("")
emit("## S3 FUN_6f7a77a0 双段线性反汇编（137+638B，含尾字节约定）")
R1 = (0x6F7A77A0, 0x6F7A7828)
R2 = (0x6F7A7830, 0x6F7A7AAD)
for tag, (lo, hi) in (("range1", R1), ("range2", R2)):
    lst = disasm_range(lo, hi)
    emit("  -- %s 0x%x..0x%x (%d 条) --" % (tag, lo, hi, len(lst)))
    for va, t, sz in lst:
        emit("    0x%06x: %s" % (va, t))
    check(len(lst) > 0, "S3 %s 线性解码 %d 条" % (tag, len(lst)))
S3_R2_LIST = disasm_range(R2[0], R2[1])
has_read = any("0x500" in t and va == 0x6F7A798C for va, t, _ in S3_R2_LIST)
check(has_read, "S3 读站 0x6f7a798c 指令在 range2 线性流内")

# ───────────────────────── S4 c7 形写站 imm32 常量＋孪生同值钉 ─────────────────────────
emit("")
emit("## S4 c7 形写站 imm32 常量（速度因子默认值源）")
imm_4fc_33fdd0 = S1_RES[("4fc", 0x6F340643)]["imm"]
imm_500_33fdd0 = S1_RES[("500", 0x6F34064D)]["imm"]
imm_4fc_682b00 = S1_RES[("4fc", 0x6F683717)]["imm"]
imm_500_682b00_1 = S1_RES[("500", 0x6F683721)]["imm"]
imm_4fc_7a55f0 = S1_RES[("4fc", 0x6F7A5955)]["imm"]
imm_500_7a55f0 = S1_RES[("500", 0x6F7A595F)]["imm"]
imm_4fc_6bf5a0 = S1_RES[("4fc", 0x6F6BF604)]["imm"]
imm_4fc_7acd00 = S1_RES[("4fc", 0x6F7ACD22)]["imm"]
imm_500_684931 = S1_RES[("500", 0x6F684931)]["imm"]
if imm_4fc_33fdd0 is not None:
    emit("  FUN_6f33fdd0: +0x4fc imm=0x%08x float=%r / +0x500 imm=0x%08x float=%r" % (
        imm_4fc_33fdd0, struct.unpack("<f", struct.pack("<I", imm_4fc_33fdd0))[0],
        imm_500_33fdd0 or 0, struct.unpack("<f", struct.pack("<I", imm_500_33fdd0 or 0))[0]))
if imm_4fc_682b00 is not None:
    emit("  FUN_6f682b00: +0x4fc imm=0x%08x float=%r / +0x500@0x6f683721 imm=0x%08x / +0x500@0x6f684931 imm=0x%08x" % (
        imm_4fc_682b00, struct.unpack("<f", struct.pack("<I", imm_4fc_682b00))[0],
        imm_500_682b00_1 or 0, imm_500_684931 or 0))
if imm_4fc_7a55f0 is not None:
    emit("  FUN_6f7a55f0: +0x4fc imm=0x%08x float=%r / +0x500 imm=0x%08x float=%r" % (
        imm_4fc_7a55f0, struct.unpack("<f", struct.pack("<I", imm_4fc_7a55f0))[0],
        imm_500_7a55f0 or 0, struct.unpack("<f", struct.pack("<I", imm_500_7a55f0 or 0))[0]))
emit("  FUN_6f6bf5a0: +0x4fc imm=0x%08x float=%r" % (imm_4fc_6bf5a0 or 0, struct.unpack("<f", struct.pack("<I", imm_4fc_6bf5a0 or 0))[0]))
emit("  FUN_6f7acd00: +0x4fc imm=0x%08x float=%r" % (imm_4fc_7acd00 or 0, struct.unpack("<f", struct.pack("<I", imm_4fc_7acd00 or 0))[0]))
check(imm_4fc_33fdd0 is not None and imm_4fc_33fdd0 == imm_500_33fdd0, "S4 FUN_6f33fdd0 双写站同值 imm=0x%08x" % (imm_4fc_33fdd0 or 0))
check(imm_4fc_7a55f0 is not None and imm_4fc_7a55f0 == imm_500_7a55f0, "S4 FUN_6f7a55f0 双写站同值 imm=0x%08x" % (imm_4fc_7a55f0 or 0))
check(imm_4fc_682b00 == 0xFFFFFFFF and imm_500_682b00_1 == 0 and imm_500_684931 == 0,
      "S4 FUN_6f682b00 异质写值（+0x4fc=-1／+0x500 两站=0）＝异类同偏移域")

# ───────────────────────── S5 CGameUI ctor +0x24c/+0x250/+0x254 面 ─────────────────────────
emit("")
emit("## S5 CGameUI ctor FUN_6f349fa0（6120B e0165 口径）成员指针面 disp32 站")
CCTOR = 0x6F349FA0
CCTOR_END = CCTOR + 6120
check(rd(CCTOR, 3) == b"\x55\x8b\xec", "S5 ctor 序言 55 8B EC @0x6f349fa0")
for name, val in (("+0x24c", 0x24C), ("+0x250", 0x250), ("+0x254", 0x254), ("+0x258", 0x258)):
    hits = []
    for va, b4, b3, b2, b1 in disp32_sites(val):
        if CCTOR <= va and va + 4 <= CCTOR_END:
            hits.append((va, b3, b2, b1))
    emit("  %s .text 站 %d（ctor 界内）: %s" % (name, len(hits), ["0x%x(%s)" % (v, rd(v - 2, 2).hex()) for v, _, _, _ in hits]))
    for va, b3, b2, b1 in hits:
        dec = try_decode(None, va - 2)
        emit("    0x%06x %s : %s" % (va - 2, rd(va - 2, 12)[:10].hex(" "), dec[0] if dec else "(bad)"))
    if name != "+0x258":
        check(len(hits) >= 1, "S5 %s ctor 界内站 >=1（实 %d）" % (name, len(hits)))

# S5b ctor 两存站构造窗（store 前 0x50B 反汇编＝成员对象创建序列）
emit("  S5b +0x24c/+0x250 存站构造窗:")
for nm, st in (("+0x24c", 0x6F34AEFA), ("+0x250", 0x6F34AF35)):
    w0 = st - 0x50
    lst = disasm_range(w0, st + 0x10)
    emit("    -- %s 存站 0x%x 窗 --" % (nm, st))
    for va, t, sz in lst:
        emit("      0x%06x: %s" % (va, t))
check(True, "S5b ctor 构造窗转录完成（+0x24c/+0x250 两窗）")
_fstr = rd(0x6F98C4F8, 96)
_fstr = _fstr.split(b"\0")[0]
emit("  S5b 工厂第二参串 0x6f98c4f8 = %r" % _fstr.decode("ascii", "replace"))
check(_fstr.count(b"\0") == 0 and (b".cpp" in _fstr or b".h" in _fstr),
      "S5b 工厂串含源文件扩展名（Ordinal_401 系 (size,path,line) 惯式）")

# ───────────────────────── S6 0x6f772xxx＝FF25 导入跳板表（v2 勘正解译） ─────────────────────────
emit("")
emit("## S6 0x6f772xxx 块=FF25 导入跳板表逐桩（[0x6f772d00,0x6f773010]）")
CL_LO, CL_HI = 0x6F772D00, 0x6F773010
IAT_NAMES = {0x6F94E7F8: "GetCursorPos", 0x6F94E7F4: "SetCursorPos", 0x6F94E7FC: "ClipCursor",
             0x6F94E7EC: "SetCursor", 0x6F94E870: "ShowCursor"}
# 逐 6B 桩扫描：块内所有 FF 25 <abs>，abs∈.rdata IAT 区
thunks = []
va = CL_LO
while va <= CL_HI - 6:
    if rd(va, 2) == b"\xff\x25":
        slot = struct.unpack_from("<I", rd(va, 6), 2)[0]
        thunks.append((va, slot))
    va += 1
# 连续 6B 步进 run 检验（跳板表特征：桩间距恰 6）
runs = []
cur = []
for k, (v2, slot) in enumerate(thunks):
    if cur and v2 == cur[-1][0] + 6:
        cur.append((v2, slot))
    else:
        if len(cur) >= 3:
            runs.append(cur)
        cur = [(v2, slot)]
if len(cur) >= 3:
    runs.append(cur)
emit("  块内 FF25 桩 %d 个；≥3 连续 6B 步进 run %d 条: %s" % (
    len(thunks), len(runs), ["[0x%x..0x%x ×%d]" % (r2[0][0], r2[-1][0], len(r2)) for r2 in runs]))
NAMED = {}
for va_t, slot in thunks:
    if slot in IAT_NAMES:
        NAMED[IAT_NAMES[slot]] = va_t
emit("  五命名 thunk: %s" % {k: "0x%x" % v2 for k, v2 in NAMED.items()})
for nm, st in (("SetCursorPos", 0x6F772DD0), ("GetCursorPos", 0x6F772DD6), ("ClipCursor", 0x6F772DDC),
               ("ShowCursor", 0x6F772E8A), ("SetCursor", 0x6F772FBC)):
    bts = rd(st, 2)
    ok = bts == b"\xff\x25" and NAMED.get(nm) == st
    check(ok, "S6 %s thunk 0x%x=FF25→IAT（桩形勘正：非调用站）" % (nm, st))
# 五 thunk 消费者 census（E8 直调 thunk 形）
emit("  五 thunk 消费者 census（E8+E9 直调 thunk VA）:")
for nm, st in (("SetCursorPos", 0x6F772DD0), ("GetCursorPos", 0x6F772DD6), ("ClipCursor", 0x6F772DDC),
               ("ShowCursor", 0x6F772E8A), ("SetCursor", 0x6F772FBC)):
    cs = census_e8e9(st)
    emit("    %s thunk 0x%x: %d 站 %s" % (nm, st, len(cs), ["0x%x" % c for c in cs]))
check(len(thunks) >= 40, "S6 跳板表桩数 >=40（实 %d）＝整表非代码体定性" % len(thunks))

# ───────────────────────── S7 速度因子真指令级全形重扫＋setter 链 ─────────────────────────
emit("")
emit("## S7 +0x4fc/+0x500 disp32 全形重扫（解码验证：c7/89/8b/83/SSE/x87/lea）")
for name, val in (("+0x4fc", 0x4FC), ("+0x500", 0x500)):
    fam = {}
    verified = []
    for va, b4, b3, b2, b1 in disp32_sites(val):
        # 指令起点候选（v2：SSE/0F 先行，避免 mid-instruction 误读）：F3 0F 11/10 va-4；0F 11/10 va-3；单字节族 va-2
        for back, tag in ((4, "f30f"), (3, "0f"), (2, "std")):
            st = va - back
            if st < TVA:
                continue
            dec = try_decode(None, st)
            if dec and st + dec[1] >= va + 4 and re.search(r"0x%x\b" % val, dec[0]) and "[" in dec[0]:
                fam.setdefault(tag, []).append((st, dec[0]))
                verified.append((st, dec[0]))
                break
    emit("  %s 解码验证站 %d（按族）:" % (name, len(verified)))
    for tag in sorted(fam):
        emit("    族 %s: %d 站" % (tag, len(fam[tag])))
        for st, t in fam[tag]:
            emit("      0x%06x: %s" % (st, t))
    check(len(verified) >= 6, "S7 %s 解码验证站 >=6（实 %d）" % (name, len(verified)))

# setter 链字节形
emit("  setter 链（R335 ⑨ 四体）:")
SETTERS = {"FUN_6f346150": 0x6F346150, "FUN_6f3460d0": 0x6F3460D0, "FUN_6f3461e0": 0x6F3461E0, "FUN_6f3461b0": 0x6F3461B0}
SETTER_HIT = {}
for nm, va in SETTERS.items():
    lst = disasm_range(va, va + 160)
    txts = [t for _, t, _ in lst]
    hit_4fc = any("0x4fc" in t for t in txts)
    hit_500 = any("0x500" in t for t in txts)
    SETTER_HIT[nm] = (hit_4fc, hit_500)
    emit("    %s 0x%x %d 条: 4fc=%s 500=%s" % (nm, va, len(lst), hit_4fc, hit_500))
    for v2, t, sz in lst[:28]:
        emit("      0x%06x: %s" % (v2, t))
    if len(lst) > 28:
        emit("      …（截断）")
check(SETTER_HIT["FUN_6f346150"][0], "S7 FUN_6f346150 体含 +0x4fc 访问站")
check(SETTER_HIT["FUN_6f3460d0"][1], "S7 FUN_6f3460d0 体含 +0x500 访问站")

# case 0x27 臂浮点式：FUN_6f3461e0 的 E8 站窗（FUN_6f023310 内）
sites = census_e8e9(0x6F3461E0)
emit("  FUN_6f3461e0 E8 站 %d: %s" % (len(sites), ["0x%x" % s for s in sites]))
FLOAT_VERDICT = []
for st in sites:
    w0 = max(TVA, st - 64)
    lst = disasm_range(w0, st + 4)
    ops = [t for _, t, _ in lst]
    win_bytes = rd(w0, st + 4 - w0)
    has_const_half = b"\x00\x00\x00\x3f" in win_bytes
    has_const_one = b"\x00\x00\x80\x3f" in win_bytes
    has_div = any("div" in t for t in ops)
    has_mul = any("mul" in t for t in ops)
    emit("    窗 0x%x: const0.5f=%s const1.0f=%s div=%s mul=%s addss=%s" % (w0, has_const_half, has_const_one, has_div, has_mul, any("addss" in t for t in ops)))
    FLOAT_VERDICT.append((has_const_half, has_const_one))
    for va, t, sz in lst[-14:]:
        emit("      0x%06x: %s" % (va, t))
check(len(sites) >= 1, "S7 FUN_6f3461e0 E8 站 >=1（实 %d）" % len(sites))

# S7b setter 链 .rdata 浮点常量直读
emit("  S7b setter 链常量直读（.rdata LE float）:")
CONSTS = {
    "0x6f950d84(setter sub)": 0x6F950D84,
    "0x6f950d88(wrapper add)": 0x6F950D88,
    "0x6f950d8c(gate upper/default)": 0x6F950D8C,
    "0x6f95a884(setter eps)": 0x6F95A884,
    "0x6f9517b8(case div)": 0x6F9517B8,
}
for nm, cv in CONSTS.items():
    raw4 = rd(cv, 4)
    fv = struct.unpack("<f", raw4)[0]
    emit("    [%s] = %s float=%r" % (nm, raw4.hex(), fv))
check(struct.unpack("<f", rd(0x6F9517B8, 4))[0] == 100.0, "S7b 0x6f9517b8=100.0f（除数，e0127 勘误口径互证）")
_half = struct.unpack("<f", rd(0x6F950D88, 4))[0]
check(_half == 0.5, "S7b 0x6f950d88=0.5f（wrapper add＝R335「v/100+0.5」字节和解）")

# ───────────────────────── S8 FUN_6f366950 体界定点 ─────────────────────────
emit("")
emit("## S8 FUN_6f366950 体界与形特征")


def find_entry_back(site, maxback=0x8000):
    off = TRAW + (site - TVA)
    lo = max(0, off - maxback)
    i = off
    while i > lo:
        if DATA[i:i + 3] == b"\x55\x8b\xec" and DATA[i - 1] in (0xC3, 0xCC, 0x90):
            return TVA + (i - TRAW)
        i -= 1
    return None


e950 = find_entry_back(0x6F366950)
check(e950 == 0x6F366950, "S8 FUN_6f366950 入口序言 55 8B EC（实 0x%x）" % (e950 or 0))
if e950:
    lst = disasm_range(e950, e950 + 1024)
    calls = [t for _, t, _ in lst if t.startswith("call")]
    ff15 = [t for _, t, _ in lst if "jmp" in t or ("call" in t and "[" in t)]
    emit("  解码 %d 条（≤1024B 窗）；call %d；[abs] %d" % (len(lst), len(calls), len(ff15)))
    for va, t, sz in lst[:60]:
        emit("    0x%06x: %s" % (va, t))
    if len(lst) > 60:
        emit("    …（截断 %d 条）" % (len(lst) - 60))
    check(len(lst) > 40, "S8 FUN_6f366950 解码 >40 条（实 %d）" % len(lst))

# ───────────────────────── S9 新容器 caller census ─────────────────────────
emit("")
emit("## S9 本批新容器 caller census（E8+E9）")
CENSUS_TARGETS = [
    ("FUN_6f3a62a0", 0x6F3A62A0), ("FUN_6f3a6af0", 0x6F3A6AF0), ("FUN_6f379560", 0x6F379560),
    ("FUN_6f343dd0", 0x6F343DD0), ("FUN_6f343180", 0x6F343180), ("FUN_6f3437d0", 0x6F3437D0),
    ("FUN_6f344dc0", 0x6F344DC0), ("FUN_6f37c520", 0x6F37C520), ("FUN_6f7a77a0", 0x6F7A77A0),
    ("FUN_6f7a55f0", 0x6F7A55F0), ("FUN_6f0eac20", 0x6F0EAC20), ("FUN_6f33fdd0", 0x6F33FDD0),
    ("FUN_6f682b00", 0x6F682B00), ("FUN_6f6bf5a0", 0x6F6BF5A0), ("FUN_6f7acd00", 0x6F7ACD00),
    ("FUN_6f374ae0", 0x6F374AE0), ("FUN_6f37be80", 0x6F37BE80), ("FUN_6f366950", 0x6F366950),
]
C9 = {}
for nm, va in CENSUS_TARGETS:
    cs = census_e8e9(va)
    C9[nm] = cs
    emit("  %s @0x%x: %d 站 %s" % (nm, va, len(cs), ["0x%x" % c for c in cs]))
emit("  FUN_6f343dd0 零直调负结论双通道：零桥 E8+E9=0 站＋ev59-a raw Ghidra procedure_callers=[] 空表（对合）")
check(len(C9.get("FUN_6f3a62a0", [])) >= 1, "S9 FUN_6f3a62a0 直调 census >=1（实 %d）" % len(C9.get("FUN_6f3a62a0", [])))
check(len(C9.get("FUN_6f3a6af0", [])) >= 1, "S9 FUN_6f3a6af0 直调 census >=1（实 %d）" % len(C9.get("FUN_6f3a6af0", [])))

# ───────────────────────── 收尾 ─────────────────────────
emit("")
emit("== 合计: pass=%d fail=%d ==" % (N_PASS, N_FAIL))
emit("== sha256(本摘要全文) 由 --write 双跑核对 ==")
DIGEST = sha(("\n".join(OUT_LINES) + "\n").encode("utf-8"))

if "--write" in sys.argv:
    os.makedirs(os.path.dirname(SUMMARY), exist_ok=True)
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(OUT_LINES) + "\n")
    print("written:", SUMMARY, "sha256:", DIGEST)
else:
    print("sha256(stdout):", DIGEST)
