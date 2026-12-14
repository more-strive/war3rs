# probe_cam_edge_ev_static.py v2 -- CAM-EDGE-EV 取证窗（2026-12-14）：边缘滚动/对局光标域零桥普查探针
#   v2 增补：S8 微写体 caller census／S9 mgr 速度因子 +0x4fc/+0x500 与 [reg+0x84]=1 站。
#   覆盖：S1 user32 输入 IAT ff15 站普查（GetCursorPos/SetCursorPos/ClipCursor/SetCursor/ShowCursor）；
#         S2 DAT_6fbede80（光标 xy 块）全 dword 站普查＋前字节分型（WRES-EV §2 六通道定谳复读）；
#         S3 0x1a0068 dword 站普查（E-0335 Q2「恰 10」复读）；S4 0x80262..0x80272 事件键 imm32 全表；
#         S5 平移系统对象带 {6fbe4fa0/f94/f98/fbc/fc0/fc4/fc8/fd0, 6fbb81cc/81d4/81d8/81dc/82c4,
#         6fb5939c/593ec, 6fbb9e04/08/0c 鼠标缓存} 全 dword 站普查；S6 E8 直调普查
#         {FUN_6f023310 偏好分发, FUN_6f344420/FUN_6f344750 平移核, FUN_6f363020 光标形状选择体,
#         FUN_6f398520 CGameUI 别名, FUN_6f666d50 目标缓存读出}；S7 FUN_6f398520 字节形直读。
#   只读 Game.dll；零 War3.exe、零 REA job。python -I 双跑同哈希。
# 用法: python -I probe_cam_edge_ev_static.py [--write]
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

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


def off2va(off):
    for _nm, sva, vsz, raw, size in SECS:
        if raw <= off < raw + size:
            return sva + (off - raw)
    return None


def scan_dword_global(value):
    """全镜像节内扫 LE dword；返回 [(va, prev1, prev2, secname)]，va=imm32/disp32 dword 起始位。"""
    pat = struct.pack("<I", value)
    out = []
    for _nm, sva, vsz, raw, size in SECS:
        start = raw
        end = raw + size
        idx = DATA.find(pat, start, end)
        while idx != -1:
            p1 = DATA[idx - 1] if idx >= 1 else 0
            p2 = DATA[idx - 2] if idx >= 2 else 0
            out.append((sva + (idx - raw), p1, p2, _nm))
            idx = DATA.find(pat, idx + 1, end)
    return out


def scan_ff15(slot_va):
    """call/jmp [abs] 形（ff 15/ff 25 <abs>）；返回 va=abs 操作数位的站表。"""
    out = []
    for va, p1, p2, nm in scan_dword_global(slot_va):
        if nm == ".text" and p1 == 0x15 and p2 == 0xFF:
            out.append(va)
        elif nm == ".text" and p1 == 0x25 and p2 == 0xFF:
            out.append(va)
    return sorted(out)


def scan_e8(target_va):
    """E8 rel32 直调站（返回调用指令起始 VA）＋E9 尾跳站。"""
    calls = []
    jmps = []
    for i in range(len(TEXT_DATA) - 5):
        b = TEXT_DATA[i]
        if b == 0xE8 or b == 0xE9:
            rel = struct.unpack_from("<i", TEXT_DATA, i + 1)[0]
            site = TVA + i
            if site + 5 + rel == target_va:
                (calls if b == 0xE8 else jmps).append(site)
    return calls, jmps


FORM = {
    0x68: "push",
    0xB8: "mov_eax", 0xB9: "mov_ecx", 0xBA: "mov_edx", 0xBB: "mov_ebx",
    0xBC: "mov_esp", 0xBD: "mov_ebp", 0xBE: "mov_esi", 0xBF: "mov_edi",
    0x3D: "cmp_eax",
    0x05: "add_eax", 0x0D: "or_eax", 0x15: "adc_eax?", 0x1D: "sbb_eax",
    0x25: "and_eax?", 0x2D: "sub_eax", 0x35: "xor_eax",
    0xA1: "abs_ld_eax", 0xA3: "abs_st_eax",
}


def fmt_stations(sts):
    lines = []
    for va, p1, p2, nm in sts:
        f = FORM.get(p1)
        if f is None:
            if p2 == 0xFF and p1 == 0x15:
                f = "call_[abs]"
            elif p2 == 0xFF and p1 == 0x25:
                f = "jmp_[abs]"
            else:
                f = "modrm?%02x%02x" % (p2, p1)
        lines.append("    0x%08x  %-10s ctx=%02x %02x  [%s]" % (va, f, p2, p1, nm))
    return lines


def push_only(sts):
    return sorted(va for va, p1, p2, nm in sts if nm == ".text" and p1 == 0x68)


# ───────────────────────── S1 user32 输入 IAT ff15 ─────────────────────────
emit("## S1 user32 输入 IAT call [abs] 站普查（槽锚=E-0130 光标面）")
IAT = {
    "GetCursorPos": 0x6F94E7F8,
    "SetCursorPos": 0x6F94E7F4,
    "ClipCursor": 0x6F94E7FC,
    "SetCursor": 0x6F94E7EC,
    "ShowCursor": 0x6F94E870,
}
gcp = None
for name, slot in IAT.items():
    sts = scan_ff15(slot)
    emit("  %s @0x%08x 站 %d:" % (name, slot, len(sts)))
    for va in sts:
        emit("    0x%08x" % va)
    if name == "GetCursorPos":
        gcp = sts
check(gcp is not None and 0x6F0E2F1F + 2 in gcp, "S1 GetCursorPos 站含 e0056 锚 0x6f0e2f1f+2=0x6f0e2f21（锚=call 操作码位，本探针=操作数位；ClipCursor 辅助体 FUN_6f0e2e90）")

# ───────────────────────── S2 DAT_6fbede80 全站 ─────────────────────────
emit("## S2 DAT_6fbede80（光标 xy 块候选，BSS 无初值=WRES-EV §2）全 dword 站分型")
s2 = scan_dword_global(0x6FBEDE80)
emit("  全镜像站 %d（按节）:" % len(s2))
for ln in fmt_stations(s2):
    emit(ln)
s2_push = push_only(s2)
check(len(s2_push) == 11, "S2 DAT_6fbede80 .text push 站恰 11（WRES-EV §2 钉）")
b9s = sorted(va for va, p1, p2, nm in s2 if nm == ".text" and p1 == 0xB9)
check(b9s == [0x6F017C76], "S2 mov_ecx 站恰 {0x6f017c76}（int→float 死 thunk，WRES-EV §2 钉）")

# ───────────────────────── S3 0x1a0068 站 ─────────────────────────
emit("## S3 0x1a0068 dword 站普查（E-0335 Q2「恰 10」复读）")
s3 = [x for x in scan_dword_global(0x1A0068) if x[3] == ".text"]
emit("  .text 站 %d:" % len(s3))
for ln in fmt_stations(s3):
    emit(ln)
s3_data = [x for x in scan_dword_global(0x1A0068) if x[3] != ".text"]
if s3_data:
    emit("  非 .text 站 %d:" % len(s3_data))
    for ln in fmt_stations(s3_data):
        emit(ln)
check(len(s3) == 10, "S3 0x1a0068 .text dword 站恰 10（E-0335 Q2 钉）")

# ───────────────────────── S4 0x80262..0x80272 事件键 imm32 全表 ─────────────────────────
emit("## S4 0x8026x 事件键 imm32 全表（勘正面：带内=昼夜/特效句柄/定时器/rotate 观察者）")
for key in range(0x80262, 0x80273):
    sts = [x for x in scan_dword_global(key) if x[3] == ".text"]
    if sts:
        emit("  0x%x 站 %d:" % (key, len(sts)))
        for ln in fmt_stations(sts):
            emit(ln)
s8026a = [va for va, p1, p2, nm in scan_dword_global(0x8026A) if nm == ".text"]
check(s8026a == [0x6F26DE6F], "S4 0x8026a imm32 站恰 {0x6f26de6f}（E-0213 增补#3 钉）")

# ───────────────────────── S5 平移系统对象带全站 ─────────────────────────
emit("## S5 平移系统对象带/常量带/鼠标缓存全 dword 站分型")
BAND = {
    "DAT_6fbe4fa0(对象链头)": 0x6FBE4FA0,
    "DAT_6fbe4f94(容器)": 0x6FBE4F94,
    "DAT_6fbe4f98(链表)": 0x6FBE4F98,
    "DAT_6fbe4fbc(占用户)": 0x6FBE4FBC,
    "DAT_6fbe4fc0": 0x6FBE4FC0,
    "DAT_6fbe4fc4(时长累加)": 0x6FBE4FC4,
    "DAT_6fbe4fc8(第二累加)": 0x6FBE4FC8,
    "DAT_6fbe4fd0(使能门)": 0x6FBE4FD0,
    "DAT_6fbb81cc(备用时长)": 0x6FBB81CC,
    "DAT_6fbb81d4(rotate tween 下限)": 0x6FBB81D4,
    "DAT_6fbb81d8(第二钳)": 0x6FBB81D8,
    "DAT_6fbb81dc": 0x6FBB81DC,
    "DAT_6fbb82c4(0.03f 周期)": 0x6FBB82C4,
    "DAT_6fb5939c(0.01f 昼夜 ε)": 0x6FB5939C,
    "DAT_6fb593ec(钳上限)": 0x6FB593EC,
    "DAT_6fbb9e04(鼠标 x 缓存)": 0x6FBB9E04,
    "DAT_6fbb9e08(鼠标 y 缓存)": 0x6FBB9E08,
    "DAT_6fbb9e0c(鼠标 z 缓存?)": 0x6FBB9E0C,
}
band_stations = {}
for name, va in BAND.items():
    sts = [x for x in scan_dword_global(va) if x[3] == ".text"]
    band_stations[name] = sts
    emit("  %s @0x%08x .text 站 %d:" % (name, va, len(sts)))
    if len(sts) > 40:
        emit("    （>40 站：低区分度/高频常量，全表略——按需零桥复扫）")
    else:
        for ln in fmt_stations(sts):
            emit(ln)
    check(len(sts) > 0, "S5 %s 站非空（%d）" % (name, len(sts)))
s82c4_push = push_only(band_stations["DAT_6fbb82c4(0.03f 周期)"])
_wres4 = {0x6F26DE73 + 1, 0x6F27D45E + 1, 0x6F27D708 + 1, 0x6F76EBD1 + 1}
check(set(s82c4_push) == _wres4,
      "S5 DAT_6fbb82c4 push 站集=WRES-EV §2 四站钉+1（操作数位约定）{6f26de74,6f27d45f,6f27d709,6f76ebd2}")

# ───────────────────────── S6 E8/E9 直调普查 ─────────────────────────
emit("## S6 E8/E9 直调普查")
TARGETS = {
    "FUN_6f023310(偏好应用分发)": 0x6F023310,
    "FUN_6f344420(平移·瞬移核)": 0x6F344420,
    "FUN_6f344750(平移·timed 核)": 0x6F344750,
    "FUN_6f363020(光标形状选择体)": 0x6F363020,
    "FUN_6f398520(CGameUI getter 别名)": 0x6F398520,
    "FUN_6f666d50(管理器目标缓存读出)": 0x6F666D50,
    "FUN_6f37a1d0(CDragScrollManager 每移臂)": 0x6F37A1D0,
    "FUN_6f373650([game+0x250] 臂)": 0x6F373650,
}
e8_map = {}
for name, va in TARGETS.items():
    calls, jmps = scan_e8(va)
    e8_map[name] = (calls, jmps)
    emit("  %s @0x%08x: E8 站 %d %s" % (name, va, len(calls), ["0x%08x" % c for c in calls]))
    if jmps:
        emit("    E9 站 %d %s" % (len(jmps), ["0x%08x" % j for j in jmps]))
c3020 = e8_map["FUN_6f363020(光标形状选择体)"][0]
check(len(c3020) == 21, "S6 FUN_6f363020 E8 站恰 21（E-0262/E-0335 勘误③ 钉）")

# ───────────────────────── S7 FUN_6f398520 字节形 ─────────────────────────
emit("## S7 FUN_6f398520 体字节直读（16B）")
o7 = None
for _nm, sva, vsz, raw, size in SECS:
    if sva <= 0x6F398520 < sva + size:
        o7 = raw + (0x6F398520 - sva)
if o7 is not None:
    b = DATA[o7 : o7 + 16]
    emit("  bytes: %s" % b.hex(" "))
    rel = struct.unpack_from("<i", b, 1)[0] if b[0] in (0xE8, 0xE9) else None
    if rel is not None:
        emit("  %s rel32 → 0x%08x（指令起 0x6f398520）" % ("E8 call" if b[0] == 0xE8 else "E9 jmp", 0x6F398520 + 5 + rel))

# ───────────────────────── S8 平移带微写体 caller census ─────────────────────────
emit("## S8 平移带微写体/输入喂入 E8 caller census（ev58 零桥定谳复读）")
S8 = {
    "FUN_6f27cca0(使能[fd0]=ecx)": 0x6F27CCA0,
    "FUN_6f27cb00(fc4=81cc 原语)": 0x6F27CB00,
    "FUN_6f27cc30(拆解)": 0x6F27CC30,
    "FUN_6f27cf10(复位)": 0x6F27CF10,
    "FUN_6f153df0(移后缓存)": 0x6F153DF0,
    "FUN_6f153650(鼠标喂入)": 0x6F153650,
    "FUN_6f37a1d0(拖拽推进标记)": 0x6F37A1D0,
    "FUN_6f373650(拖拽停用)": 0x6F373650,
    "FUN_6f3739e0(拖拽启动)": 0x6F3739E0,
}
for name, va in S8.items():
    calls, jmps = scan_e8(va)
    emit("  %s @0x%08x: E8 %d %s" % (name, va, len(calls), ["0x%08x" % c for c in calls]))
s8_cca0 = e8_calls_of(0x6F27CCA0) if False else scan_e8(0x6F27CCA0)[0]
check(s8_cca0 == [0x6F1C1F0F], "S8 FUN_6f27cca0 唯一 caller=0x6f1c1f0f（未析 wrapper 0x6f1c1f00 带内）")
check(scan_e8(0x6F27CC30)[0] == [0x6F1C1CBA], "S8 FUN_6f27cc30 唯一 caller=0x6f1c1cba（∈FUN_6f1c1cb0 序言带，E-0213 互证）")
check(len(scan_e8(0x6F37A1D0)[0]) == 1 and scan_e8(0x6F37A1D0)[0][0] == 0x6F3681A1,
      "S8 FUN_6f37a1d0 唯一 caller=0x6f3681a1（∈FUN_6f368160 slot16 体界 0x6f368160..0x6f3681b0）")

# ───────────────────────── S9 管理器速度因子/拖拽启动写站 ─────────────────────────
emit("## S9 mgr 速度因子 [reg+0x4fc]/[reg+0x500] disp32 站＋[reg+0x84]=1 disp8 站")
for val, name in ((0x4FC, "0x4fc"), (0x500, "0x500")):
    pat = struct.pack("<I", val)
    hits = []
    i = TEXT_DATA.find(pat)
    while i != -1:
        p1 = TEXT_DATA[i - 1]
        p2 = TEXT_DATA[i - 2]
        if p1 in (0x8B, 0x89) or (p2 in (0x8B, 0x89, 0xC7, 0x83) and 0x80 <= p1 <= 0x87):
            hits.append((TVA + i, p2, p1))
        i = TEXT_DATA.find(pat, i + 1)
    emit("  mgr+%s modrm 站 %d: %s" % (name, len(hits),
         ["0x%08x(%02x%02x)" % h for h in hits]))
h84 = []
for i in range(len(TEXT_DATA) - 9):
    if TEXT_DATA[i] == 0xC7 and 0x80 <= TEXT_DATA[i + 1] <= 0x87:
        if struct.unpack_from("<i", TEXT_DATA, i + 2)[0] == 0x84 and struct.unpack_from("<I", TEXT_DATA, i + 6)[0] == 1:
            h84.append(TVA + i)
    if TEXT_DATA[i] == 0xC7 and 0x40 <= TEXT_DATA[i + 1] <= 0x47 and TEXT_DATA[i + 2] == 0x84:
        if struct.unpack_from("<I", TEXT_DATA, i + 3)[0] == 1:
            h84.append(TVA + i)
emit("  mov [reg+0x84],1 站: %s" % ["0x%08x" % v for v in h84])
check(0x6F373AA2 in h84, "S9 [reg+0x84]=1 站含 0x6f373aa2（FUN_6f3739e0 体界 0x6f3739e0+217 内）")

emit("== 合计: pass=%d fail=%d ==" % (N_PASS, N_FAIL))
emit("== sha256(本摘要 stdout) 将由 --write 双跑核对 ==")

if "--write" in sys.argv:
    dst = os.path.join(REPO, "evidence", "summaries", "cam-edge-ev-20261214.txt")
    body = "\n".join(OUT_LINES) + "\n"
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print("written %s" % dst)
sys.exit(1 if N_FAIL else 0)
