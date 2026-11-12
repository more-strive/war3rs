#!/usr/bin/env python3
"""E-0178: F-DLG-JASS 通用对话框脚本域残项——零桥静态面。

  §1 CAgent vt 0x6f950bd0 24 槽槽值直读 + COL/CHD 基类链解析（H2 前置）；
  §2 59 槽族同型判等（H4）：CDialog/CFrame 基表定位 + QuickReplay/QuickReplayConfirm/
     GameResult/Splash/Suspend/Unresponsive 六类主次表 vs CDialog 基表逐槽差分；
  §3 CNetCommandDialogClick/ButtonClick 2 槽壳槽值 + 无定义带 0x6f24fd56/0x6f24fda6
     字节直读 + 全 .text 引用扫描（H3 前置，E-0084 未决⑤）；
  §4 CRT 桩带 10 处（Ghidra 无定义带）字节直读与 InstanceGenerator 关联（H1）；
  §5 E8 rel32 全 .text 扫描：call FUN_6f04d0a0 全调用点 + call 0x6f28fcf0 调用点（H1）；
  §6 0x6f28fcf0 头部字节（CDialogWar3 装配入口，H1 前置）。

RTTI 约定=E-0031/E-0084 vt-4 链（locate_class 与 probe_e0083_dialog_family.py v1 同构）。
用法: python -X utf8 -I probe_e0178_static.py [安装根目录] [输出摘要.txt]
"""
import hashlib
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = Path(sys.argv[1] if len(sys.argv) > 1 else str(ROOT / "testdata" / "WarcraftIIIFrozenThrone")) / "Game.dll"
OUT = Path(sys.argv[2] if len(sys.argv) > 2 else str(ROOT / "evidence" / "summaries" / "e0178-static.txt"))
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


# ---------- PE 装载（E-0083 同构） ----------
blob = GAME.read_bytes()
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 baseline")
pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    SECS.append((name, image_base + vaddr, vsize, raddr, rsize))
TEXT = next(s for s in SECS if s[0] == ".text")
RDATA = next(s for s in SECS if s[0] == ".rdata")
DATA = next(s for s in SECS if s[0] == ".data")


def va_off(va):
    for name, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return ra + (va - sva)
    return None


def off_va(off):
    for name, sva, vsz, ra, rs in SECS:
        if ra <= off < ra + rs:
            return sva + (off - ra)
    return None


def read(va, n):
    o = va_off(va)
    return blob[o:o + n] if o is not None else b""


def u32(va):
    b = read(va, 4)
    return struct.unpack_from("<I", b, 0)[0] if len(b) == 4 else 0


def cstr(va, cap=200):
    o = va_off(va)
    if o is None:
        return None
    end = blob.find(b"\0", o, o + cap)
    return blob[o:end if end >= 0 else o + cap].decode("latin1", "replace")


def in_text(va):
    return TEXT[1] <= va < TEXT[1] + TEXT[2]


def find_all(pat, lo_off, hi_off):
    out = []
    i = blob.find(pat, lo_off, hi_off)
    while i != -1:
        out.append(i)
        i = blob.find(pat, i + 1, hi_off)
    return out


def find_ref_dword(value, sec):
    lo, hi = sec[3], sec[3] + sec[4]
    return [off_va(o) for o in find_all(struct.pack("<I", value), lo, hi)]


RTTI_SECS = (RDATA, DATA)


def find_ref_dword_wide(value):
    out = []
    for sec in RTTI_SECS:
        out += find_ref_dword(value, sec)
    return out


def vtable_slot_count(vt):
    n = 0
    while True:
        d = u32(vt + 4 * n)
        if d == 0 or not in_text(d):
            return n
        n += 1


def vtable_slots(vt, cap=140):
    out = []
    for i in range(cap):
        d = u32(vt + 4 * i)
        if d == 0 or not in_text(d):
            break
        out.append(d)
    return out


def locate_class(mangled_tail):
    """与 probe_e0083 v1 同构：类名串→TD→COL→vtable。"""
    res = []
    for prefix in (b".?AV", b".?AU"):
        pat = prefix + mangled_tail
        for off in find_all(pat, DATA[3], DATA[3] + DATA[4]):
            nv = off_va(off)
            td = nv - 8
            cols = []
            for ref in find_ref_dword_wide(td):
                col = ref - 12
                if u32(col) != 0:
                    continue
                obj_off = u32(col + 4)
                for vref in find_ref_dword_wide(col):
                    vt = vref + 4
                    cols.append({"col": col, "offset": obj_off, "vt": vt,
                                 "slots": vtable_slot_count(vt)})
            res.append({"prefix": prefix.decode(), "name_va": nv, "td": td, "cols": cols})
    return res


def base_hierarchy(col):
    """COL→CHD→BCA→BCD 基类链（名字, 对象内偏移 mdisp）。x86 COL: pCHD@+0x10（+0x14 为 x64 pSelf）。"""
    chd = u32(col + 0x10)
    if chd == 0:
        return None
    num = u32(chd + 8)
    bca = u32(chd + 0xC)
    if num == 0 or num > 32 or bca == 0:
        return None
    out = []
    for i in range(num):
        bcd = u32(bca + 4 * i)
        if bcd == 0:
            out.append(("?", 0))
            continue
        td = u32(bcd)
        mdisp = u32(bcd + 4)
        name = cstr(td + 8) if td else "?"
        out.append((name, mdisp))
    return out


def fmt_bh(bh):
    """基类链显示；mdisp 字段在本编译器=继承层级深（2/1/0 递减，非字节偏移），只显名不解读。"""
    return " ; ".join(n for n, _ in bh) if bh else "?"


lines = []
A = lines.append
A("E-0178 探针摘要（probe_e0178_static.py v1，零桥本地提取）")
A("目标: Game.dll sha256 %s" % GAME_SHA256)
A("")

# ============================== §1 CAgent 24 槽（H2 前置） ==============================
A("== 1. CAgent vt 0x6f950bd0 24 槽槽值直读（H2 前置） ==")
r = locate_class(b"CAgent@@\x00")
ck(len(r) == 1, "CAgent RTTI 唯一命中")
h = r[0]
ck(h["td"] == 0x6FB79E9C, "CAgent TD 0x6fb79e9c（E-0083 §6b）")
main = [c for c in h["cols"] if c["offset"] == 0]
ck(len(main) == 1 and main[0]["col"] == 0x6FA6AFD4 and main[0]["vt"] == 0x6F950BD0 and main[0]["slots"] == 24,
   "CAgent COL 0x6fa6afd4 off=0 -> vt 0x6f950bd0 24 槽（E-0083 §6b）")
agent_vt = 0x6F950BD0
slots = vtable_slots(agent_vt, 24)
ck(len(slots) == 24, "CAgent 24 槽全 .text 落段")
A("CAgent TD 0x%08x COL 0x%08x off=0 vt 0x%08x（%d 槽）" % (h["td"], main[0]["col"], agent_vt, len(slots)))
for i, s in enumerate(slots):
    A("  slot[%2d] 0x%08x" % (i, s))
bh = base_hierarchy(main[0]["col"])
A("  COL+0x10 基类链: %s" % fmt_bh(bh))
ck(bh and bh[0][0] == ".?AVCAgent@@", "CAgent CHD 首基=自身")

# ============================== §2 59 槽族同型判等（H4） ==============================
A("")
A("== 2. 59 槽族同型判等（H4）：CDialog 基表 vs 六类主/次表逐槽差分 ==")
fam = {}
for name in ("CDialog", "CFrame"):
    rr = locate_class((name + "@@\x00").encode())
    ck(len(rr) == 1, "%s RTTI 唯一命中" % name)
    m = [c for c in rr[0]["cols"] if c["offset"] == 0]
    ck(len(m) == 1, "%s 主 COL 唯一" % name)
    fam[name] = m[0]
    A("%-24s TD 0x%08x -> COL 0x%08x off=0 vt 0x%08x（%d 槽）"
      % (name, rr[0]["td"], m[0]["col"], m[0]["vt"], m[0]["slots"]))

DIALOG59 = {
    "QuickReplayDialog": "CQuickReplayDialog",
    "QuickReplayConfirmDialog": "CQuickReplayConfirmDialog",
    "GameResultDialog": "CGameResultDialog",
    "GameSaveSplashDialog": "CGameSaveSplashDialog",
    "SuspendDialog": "CSuspendDialog",
    "UnresponsiveDialog": "CUnresponsiveDialog",
}
EXPECT = {
    "QuickReplayDialog": 0x6F983A60,
    "QuickReplayConfirmDialog": 0x6F983B78,
    "GameResultDialog": 0x6F990C08,
    "GameSaveSplashDialog": 0x6F9903E8,
    "SuspendDialog": 0x6F994314,
    "UnresponsiveDialog": 0x6F994A90,
}
EXPECT_SUB = {
    "QuickReplayDialog": 0x6F983B50,
    "QuickReplayConfirmDialog": 0x6F983C68,
    "GameResultDialog": 0x6F990CF8,
    "GameSaveSplashDialog": 0x6F9904D8,
    "SuspendDialog": 0x6F994404,
    "UnresponsiveDialog": 0x6F994B80,
}
base_main = vtable_slots(fam["CDialog"]["vt"], 80)
ck(fam["CDialog"]["slots"] == 59, "CDialog 基表 59 槽（E-0164 ctor 定界/59 槽族）")
A("CDialog 基表槽值: %s" % " ".join("0x%08x" % s for s in base_main))

tables = {}
for label, cls in sorted(DIALOG59.items()):
    rr = locate_class((cls + "@@\x00").encode())
    ck(len(rr) == 1, "%s RTTI 唯一命中" % label)
    m = [c for c in rr[0]["cols"] if c["offset"] == 0]
    s = [c for c in rr[0]["cols"] if c["offset"] == 0xB4]
    ck(len(m) == 1 and m[0]["vt"] == EXPECT[label] and m[0]["slots"] == 59,
       "%s 主表 0x%08x 59 槽" % (label, EXPECT[label]))
    ck(len(s) >= 1 and s[0]["vt"] == EXPECT_SUB[label] and s[0]["slots"] == 9,
       "%s 次表 0x%08x 9 槽 @+0xb4" % (label, EXPECT_SUB[label]))
    tmain = vtable_slots(m[0]["vt"], 80)
    tsub = vtable_slots(s[0]["vt"], 12)
    tables[label] = (m[0], s[0], tmain, tsub)
    diff = [i for i in range(59) if tmain[i] != base_main[i]]
    A("%-24s 主表 0x%08x（%d 槽） 次 0x%08x（%d） vs CDialog 基表差分槽位=%s"
      % (label, m[0]["vt"], len(tmain), s[0]["vt"], len(tsub),
         ("{" + ",".join("%d:0x%08x" % (i, tmain[i]) for i in diff) + "}") if diff else "∅ 全等"))

# 次表互差分（首类基线）
sub_base_label = "QuickReplayDialog"
A("次表（9 槽）互差分 vs %s 次表:" % sub_base_label)
for label in sorted(tables):
    a = tables[sub_base_label][3]
    b = tables[label][3]
    d = [i for i in range(9) if a[i] != b[i]]
    A("  %-24s %s" % (label, ("{" + ",".join("%d:0x%08x" % (i, b[i]) for i in d) + "}") if d else "∅ 全等"))

# 判等断言：全部六类 vs CDialog 差分槽数 <= 10（族覆写面小集）
for label, (m, s, tmain, tsub) in tables.items():
    diff = [i for i in range(59) if tmain[i] != base_main[i]]
    ck(len(diff) <= 10, "%s 覆写面小集（≤10 槽）" % label)
# 共享槽等值断言：非差分槽全部与 CDialog 一致已由差分定义保证；判等核心=共享槽占绝对多数
ck(all(len([i for i in range(59) if tables[l][2][i] != base_main[i]]) <= 10 for l in tables),
   "六类 59 槽共享 CDialog 基表（同基类判等，非平行演化）")

# 次表槽2 adjustor thunk 解码（QuickReplay 次表槽2 应为 sub ecx,0xb4; jmp <析构>）
for label in ("QuickReplayDialog", "GameResultDialog"):
    tsub = tables[label][3]
    t = tsub[2]
    body = read(t, 8)
    A("%s 次表 slot2 0x%08x 字节: %s" % (label, t, body.hex(" ")))
    ck(body[0:2] == b"\x81\xe9" and struct.unpack_from("<I", body, 2)[0] == 0xB4,
       "%s 次表 slot2 = sub ecx,0xb4 adjustor thunk" % label)

# CFrame 基表（57 槽）作对照：59 槽族前 57 槽与 CFrame 是否同源（族历史问题，如实记录）
fr = vtable_slots(fam["CFrame"]["vt"], 80)
same = [i for i in range(57) if fr[i] == base_main[i]]
fdiff = [i for i in range(57) if fr[i] != base_main[i]]
A("CFrame 基表（%d 槽）vs CDialog 基表前 57 槽同值数=%d 差分槽位=%s"
  % (len(fr), len(same), "{" + ",".join("%d:frame=0x%08x/dialog=0x%08x" % (i, fr[i], base_main[i]) for i in fdiff) + "}"))

# ============================== §3 CNetCommand 壳与无定义带（H3 前置） ==============================
A("")
A("== 3. CNetCommandDialogClick/ButtonClick 2 槽壳 + 无定义带字节（H3 前置/E-0084 未决⑤） ==")
for name, vt_expect in (("CNetCommandDialogClick", 0x6F9732C4), ("CNetCommandDialogButtonClick", 0x6F9732B8)):
    rr = locate_class((name + "@@\x00").encode())
    ck(len(rr) == 1, "%s RTTI 唯一命中" % name)
    m = [c for c in rr[0]["cols"] if c["offset"] == 0]
    ck(len(m) == 1 and m[0]["vt"] == vt_expect and m[0]["slots"] == 2,
       "%s vt 0x%08x 2 槽（E-0083 §1）" % (name, vt_expect))
    sl = vtable_slots(vt_expect, 2)
    A("%-28s vt 0x%08x slots: %s" % (name, vt_expect, " ".join("0x%08x" % s for s in sl)))
    bh = base_hierarchy(m[0]["col"])
    A("  基类链: %s" % fmt_bh(bh))
    # 两槽函数体头部字节（纯虚壳验证：预期 ret/桩）
    for i, fn in enumerate(sl):
        A("  slot[%d] 0x%08x 头 16B: %s" % (i, fn, read(fn, 16).hex(" ")))

for site in (0x6F24FD56, 0x6F24FDA6):
    lo, hi = site - 48, site + 64
    b = read(lo, hi - lo)
    A("无定义带位点 0x%08x 前后字节（0x%08x..0x%08x）:" % (site, lo, hi))
    for off in range(0, len(b), 16):
        chunk = b[off:off + 16]
        va = lo + off
        mark = " <-- 位点" if va <= site < va + 16 else ""
        A("  0x%08x  %s %s" % (va, chunk.hex(" "), " ".join(chr(c) if 32 <= c < 127 else "." for c in chunk) + mark))
# 全 .text 引用扫描（vt 立即数）
for name, vt in (("CNetCommandDialogClick", 0x6F9732C4), ("CNetCommandDialogButtonClick", 0x6F9732B8)):
    refs = find_ref_dword(vt, TEXT)
    A("%s vt 0x%08x .text 引用: %s" % (name, vt, " ".join("0x%08x" % t for t in refs) or "-"))
    ck(len(refs) >= 3, "%s vt 引用≥3（E-0083 text_refs 三处）" % name)

# ============================== §4 CRT 桩带 10 处（H1） ==============================
A("")
A("== 4. CRT 桩带 10 处字节直读（H1；Ghidra 无定义带=E-0084 事实④/CRT 桩带） ==")
CRT_REFS = [
    (0x6F0068BC, "InstanceGenerator@V<CAlliances>"),
    (0x6F006949, "InstanceGenerator@V<CDialogButton>"),
    (0x6F006B89, "InstanceGenerator@V<CQuestItem>"),
    (0x6F006BB9, "InstanceGenerator@V<CQuestManager>"),
    (0x6F006BE9, "InstanceGenerator@V<CQuest>"),
    (0x6F006C49, "InstanceGenerator@V<CScriptDialogWar3>"),
    (0x6F006CD9, "InstanceGenerator@V<CTimerDialogWar3>"),
    (0x6F007AB9, "InstanceGenerator@V<CAllianceEventReg>"),
    (0x6F007B79, "InstanceGenerator@V<CDialogButtonEventReg>"),
    (0x6F007BD9, "InstanceGenerator@V<CDialogEventReg>"),
]
for site, label in CRT_REFS:
    lo = site - 16
    b = read(lo, 96)
    A("桩 0x%08x（%s）前后 96B:" % (site, label))
    for off in range(0, len(b), 16):
        chunk = b[off:off + 16]
        va = lo + off
        mark = " <--" if va <= site < va + 16 else ""
        A("  0x%08x  %s%s" % (va, chunk.hex(" "), mark))
    # 机械解码（v2）：site 处 dword=IG vftable；site-4=全局对象地址；site-10 起 push imm32（atexit thunk）；
    # 再前 call rel32 应=FUN_6f04d0a0（哈希表构造器）
    vt_val = u32(site)
    glob = u32(site - 4)
    stub_off = va_off(site)
    # 回找桩内 call FUN_6f04d0a0 与 atexit call（site-10 之前的 16B 窗口）
    win = blob[va_off(site - 26):stub_off]
    calls = []
    for k in range(len(win) - 5):
        if win[k] == 0xE8:
            disp = struct.unpack_from("<i", win, k + 1)[0]
            calls.append((site - 26 + k + 5 + disp) & 0xFFFFFFFF)
    push_imm = u32(site - 10) if read(site - 11, 1) == b"\x68" else None
    atexit_call = None
    tail = blob[stub_off + 4:stub_off + 12]
    for k in range(len(tail) - 5):
        if tail[k] == 0xE8:
            disp = struct.unpack_from("<i", tail, k + 1)[0]
            atexit_call = (site + 4 + k + 5 + disp) & 0xFFFFFFFF
    A("  解码: mov dword [0x%08x], 0x%08x（IG vftable 写入全局）; push %s; calls=%s; atexit_call=%s"
      % (glob, vt_val, "0x%08x" % push_imm if push_imm else "?",
         " ".join("0x%08x" % c for c in calls) or "-", "0x%08x" % atexit_call if atexit_call else "-"))
    ck(0x6F04D0A0 in calls, "桩 %s 调 FUN_6f04d0a0（哈希表构造）" % label)
    ck(push_imm is not None, "桩 %s push atexit-thunk" % label)

A("")
A("== 4b. atexit thunk 带 0x6f946190 形态（桩 push 目标=mov ecx,全局;jmp 析构） ==")
tk = read(0x6F946190, 16)
A("0x6f946190 16B: %s" % tk.hex(" "))
ck(tk[0] == 0xB9, "thunk 头 mov ecx,imm32")
thunk_glob = u32(0x6F946191)
A("  thunk 对象=0x%08x; jmp disp=0x%08x" % (thunk_glob, u32(0x6F946196)))
disp = struct.unpack_from("<i", read(0x6F946196, 4), 0)[0]
jmp_target = 0x6F946195 + 5 + disp
A("  jmp 目标=0x%08x" % (jmp_target & 0xFFFFFFFF))

# ============================== §4c. FDF 档名锚（H1；DialogWar3.fdf 在 E-0007 语料） ==============================
A("")
A("== 4c. FDF 档名锚：装配面 8+18 帧名 ↔ UI\\FrameDef\\Glue\\DialogWar3.fdf（E-0007 行 24 顶层 Frame \"DIALOG\" \"DialogWar3\"） ==")
A("（档存在性已由 E-0007 语料登记：7179B/0x80030200/3166 解压/sha b036b6b6…；本节仅锚关联，不重读 MPQ）")

# ============================== §5 E8 调用扫描（H1） ==============================
A("")
A("== 5. E8 rel32 全 .text 扫描（H1） ==")


def scan_calls(target):
    """所有 call target（E8 rel32）位点。"""
    out = []
    lo, hi = TEXT[3], TEXT[3] + TEXT[4]
    data = blob[lo:hi]
    for i in range(len(data) - 5):
        if data[i] == 0xE8:
            disp = struct.unpack_from("<i", data, i + 1)[0]
            site_va = off_va(lo + i)
            if site_va is not None and site_va + 5 + disp == target:
                out.append(site_va)
    return out


call_6f04d0a0 = scan_calls(0x6F04D0A0)
A("call FUN_6f04d0a0 全 .text 位点（%d 处）: %s" % (len(call_6f04d0a0), " ".join("0x%08x" % v for v in call_6f04d0a0)))
ck(len(call_6f04d0a0) >= 10, "FUN_6f04d0a0 调用点≥10（10 工厂+E-0075 桩带）")
call_28fcf0 = scan_calls(0x6F28FCF0)
A("call 0x6f28fcf0（CDialogWar3 装配入口）位点: %s" % (" ".join("0x%08x" % v for v in call_28fcf0) or "零（无直接 E8 调用——走指针/虚派发）"))
call_2fa030 = scan_calls(0x6F2FA030)
call_2fa110 = scan_calls(0x6F2FA110)
A("call 0x6f2fa030 位点: %s" % (" ".join("0x%08x" % v for v in call_2fa030) or "零"))
A("call 0x6f2fa110 位点: %s" % (" ".join("0x%08x" % v for v in call_2fa110) or "零"))

# ============================== §6 0x6f28fcf0 头部字节（H1 前置） ==============================
A("")
A("== 6. CDialogWar3 装配入口 0x6f28fcf0 头部 96B（H1 前置；细读靠 REA） ==")
b = read(0x6F28FCF0, 96)
for off in range(0, len(b), 16):
    chunk = b[off:off + 16]
    A("  0x%08x  %s" % (0x6F28FCF0 + off, chunk.hex(" ")))

# ============================== 断言汇总 ==============================
A("")
A("== 断言汇总 ==")
ok = sum(1 for c, _ in ASSERTS if c)
A("断言 %d/%d" % (ok, len(ASSERTS)))
for c, label in ASSERTS:
    A("  [%s] %s" % ("OK" if c else "FAIL", label))

OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))
print("written %s (%d asserts, %d/%d ok)" % (OUT, len(ASSERTS), ok, len(ASSERTS)))
