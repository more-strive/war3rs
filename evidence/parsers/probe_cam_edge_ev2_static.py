# probe_cam_edge_ev2_static.py v1 -- CAM-EDGE-EV2 取证窗（2026-12-14）：滚动速度域/CCameraWar3 记录类/滚动事件臂零桥探针
#   覆盖：S1 CCameraWar3 记录类 vt/RTTI/vt 写站＋InstanceGenerator 邻接表；S2 相机 ctor 偏好装填面
#         (id 0x29/0x27/0x28)；S3 速度域 [mgr+0x4fc]/[mgr+0x500]/[mgr+0x30] 真指令级站表（勘 R335 扫描形态漏）；
#         S4 FUN_6f342730 滚动施加原语 caller census（恰 5 全在 FUN_6f343dd0）＋邻域 census；
#         S5 门/Getter 微体字节（FUN_6f3436a0/FUN_6f374ae0/FUN_6f343450 tag/FUN_6f3436b0）；
#         S6 [CDragScrollManager+0x88] 读写闭环（FUN_6f37c520 读站＋R335 三候选站排除）；
#         S7 0x6f772xxx 五 IAT thunk 连排带销案；S8 键 handler 附加通道（FUN_6f357810/FUN_6f343460/ctor 自注册）；
#         S9 偏好表语料直读（id 0x27/0x28/0x29 名串）；S10 双跳表边界；S11 ev59 resolve 容器钉值复读；
#         S12 CDragScroll 补面（FUN_6f3739e0/FUN_6f37c520/FUN_6f37a1d0 census＋双 ctor 唯一 caller）；
#         S13 ctor +0x254 相机 TRef 装载站。
#   只读 Game.dll；零 War3.exe、零 REA job。python -I 双跑同哈希。
# 用法: python -I probe_cam_edge_ev2_static.py [--write]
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


def va2off(va):
    for _nm, sva, vsz, raw, size in SECS:
        if sva <= va < sva + vsz:
            return raw + (va - sva)
    return None


def bytes_at(va, n):
    o = va2off(va)
    return DATA[o : o + n]


def rd_dwords(va, n):
    o = va2off(va)
    return [struct.unpack_from("<I", DATA, o + 4 * k)[0] for k in range(n)]


def cstr_at(va, n=96):
    o = va2off(va)
    end = DATA.find(b"\x00", o, o + n)
    return DATA[o:end].decode("ascii", "replace")


def td_name_via_col(col_va):
    o = va2off(col_va)
    td = struct.unpack_from("<I", DATA, o + 12)[0]
    return td, cstr_at(td + 8)


def scan_e8_e9(target_va):
    calls, jmps = [], []
    for i in range(len(TEXT_DATA) - 5):
        b = TEXT_DATA[i]
        if b == 0xE8 or b == 0xE9:
            rel = struct.unpack_from("<i", TEXT_DATA, i + 1)[0]
            site = TVA + i
            if site + 5 + rel == target_va:
                (calls if b == 0xE8 else jmps).append(site)
    return calls, jmps


def scan_dword_in_text(value):
    pat = struct.pack("<I", value)
    out = []
    idx = TEXT_DATA.find(pat)
    while idx != -1:
        out.append(TVA + idx)
        idx = TEXT_DATA.find(pat, idx + 1)
    return out


# ───────────────────────── S1 CCameraWar3 记录类 ─────────────────────────
emit("## S1 CCameraWar3 记录类 vt/RTTI/vt 写站＋InstanceGenerator 邻接表")
VT_REC = 0x6F98B37C
VT_GEN = 0x6F98B36C
slots = rd_dwords(VT_REC, 17)
emit("  CCameraWar3 vt 0x6f98b37c 槽表(17): " + " ".join("0x%08x" % v for v in slots))
check(slots[0] == 0x6F0218C0, "S1 vt slot0=0x6f0218c0 AddRef 形（模式族公共基）")
check(slots[2] == 0x6F056AF0, "S1 vt slot2=0x6f056af0（E-0108 注册体形）")
check(slots[3] == 0x6F343DD0, "S1 vt slot3=0x6f343dd0＝滚动/键事件臂（本窗定谳）")
check(slots[4] == 0x6F0562E0 and slots[5] == 0x6F056300, "S1 vt slot4/5=0x6f0562e0/0x6f056300（模式族形）")
check(slots[7] == 0x6F343450, "S1 vt slot7=0x6f343450 tag getter")
check(slots[8] == 0x6F3428E0, "S1 vt slot8=0x6f3428e0 缺省初始化器（CAM-EV4 在档）")
check(slots[9] == 0x6F341950, "S1 vt slot9=0x6f341950 快照序列化器（CAM-EV4 在档）")
check(slots[13] == 0x6F342DB0 and slots[14] == 0x6F344DC0 and slots[15] == 0x6F3437D0,
      "S1 vt slot13/14/15=0x6f342db0/0x6f344dc0/0x6f3437d0（复位/载体收集/载体初始化）")
td, name = td_name_via_col(0x6FA86630)
check(name == ".?AVCCameraWar3@@", "S1 vt[-1] COL 0x6fa86630 → TD 0x%08x 名=%s" % (td, name))
td2, name2 = td_name_via_col(0x6FA86684)
check(name2 == ".?AV?$InstanceGenerator@VCCameraWar3@@@@",
      "S1 邻接 generator vt 0x6f98b36c COL 0x6fa86684 → TD 0x%08x 名=%s" % (td2, name2))
gen_slots = rd_dwords(VT_GEN, 3)
check(gen_slots == [0x6F342F10, 0x6F342D80, 0x6F342710],
      "S1 generator vt 3 槽 {0x6f342f10 create, 0x6f342d80, 0x6f342710 recycle}")
check(bytes_at(0x6F33FE28, 6).hex() == "c7077cb3986f",
      "S1 ctor vt 写站 0x6f33fe28 = c7 07 7c b3 98 6f（mov [edi],0x6f98b37c，.text 唯一 dword 引用）")
check(scan_dword_in_text(VT_REC) == [0x6F33FE2A], "S1 全 .text dword 引用 0x6f98b37c 恰 {0x6f33fe2a}（操作数位）")

# ───────────────────────── S2 相机 ctor 偏好装填面 ─────────────────────────
emit("## S2 相机 ctor FUN_6f33fdd0 偏好装填面（id 0x29→+0x500 / 0x27→+0x4fc / 0x28→+0x30）")
PINS2 = [
    (0x6F340807, "e8", "call FUN_6f023e00（偏好缓存管理器取用，E-0127 在档）"),
    (0x6F340812, "6a29", "push 0x29（keyscroll id）"),
    (0x6F340816, "e8", "call FUN_6f023ed0（缓存读）"),
    (0x6F34084B, "e8", "call FUN_6f3461b0（keyscroll setter → [mgr+0x500]）"),
    (0x6F340856, "6a27", "push 0x27（mousescroll id）"),
    (0x6F34088D, "e8", "call FUN_6f3461e0（mousescroll setter → [mgr+0x4fc]）"),
    (0x6F340898, "6a28", "push 0x28（mousescrolldisable id）"),
    (0x6F3408A2, "894730", "mov [edi+0x30],eax（mousescrolldisable 直写）"),
]
for va, hexpin, label in PINS2:
    b = bytes_at(va, len(bytes.fromhex(hexpin)))
    check(b.hex() == hexpin, "S2 0x%08x %s [%s]" % (va, label, b.hex()))
f100 = struct.unpack_from("<f", DATA, va2off(0x6F9517B8))[0]
check(f100 == 100.0, "S2 除数 [0x6f9517b8]=100.0f（v/100 换算）")

# ───────────────────────── S3 速度域真指令级站表 ─────────────────────────
emit("## S3 速度域真指令级站表（capstone 解码甄别；勘 R335『mov 形扫描』形态漏）")
sys.path.insert(0, os.path.join(REPO, ".local", "pylib"))
import capstone  # noqa: E402

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def true_insn_at_disp(disp_va):
    """回扫同步：解码包含 disp_va 的真指令（投票取最多一致解）。"""
    off = disp_va - TVA
    votes = {}
    for back in range(24, 12, -1):
        start = max(0, off - back)
        end = min(len(TEXT_DATA), off + 16)
        for ins in md.disasm(TEXT_DATA[start:end], TVA + start):
            if ins.address < disp_va and disp_va + 4 <= ins.address + ins.size:
                key = (ins.address, ins.size, ins.mnemonic, ins.op_str, ins.bytes.hex())
                votes[key] = votes.get(key, 0) + 1
                break
    if not votes:
        return None
    return max(votes.items(), key=lambda kv: (kv[1], kv[0][1]))[0]


FC4 = 0x4FC
F50 = 0x500
EXPECT_4FC = {
    0x6F0EA8A0: "movss r", 0x6F0EACC0: "ucomiss r", 0x6F0EACE0: "mov w",
    0x6F0EF7CA: "push r", 0x6F340641: "mov 1.0f w", 0x6F343AA3: "lea",
    0x6F343EBC: "movss r", 0x6F3453AF: "movss r", 0x6F346192: "movss w",
    0x6F34619E: "movss w", 0x6F6BF602: "mov 0 w", 0x6F7A5953: "mov 0 w",
    0x6F7ACD0A: "push r", 0x6F7ACD20: "mov 0 w", 0x6F7AFC4E: "mov r",
    0x6F7AFC90: "push r",
}
EXPECT_500 = {
    0x6F0EA538: "movzx r byte", 0x6F0EACED: "cmp r", 0x6F0EAD6E: "mov w",
    0x6F0EF7DB: "push r", 0x6F34064B: "mov 1.0f w", 0x6F343AB1: "lea",
    0x6F344081: "movss r", 0x6F3440BA: "movss r", 0x6F3440E1: "movss r",
    0x6F344109: "movss r", 0x6F3453C4: "movss r", 0x6F346112: "movss w",
    0x6F34611E: "movss w", 0x6F68371F: "mov 0 w", 0x6F6869F2: "lea",
    0x6F69395E: "lea", 0x6F698343: "lea", 0x6F731091: "lea",
    0x6F7A595D: "mov 0 w", 0x6F7A798C: "mov r", 0x6F7ACD12: "push r",
    0x6F7AFC96: "push r", 0x6F7BAC5E: "push r",
}
for disp_val, expect, tag in ((FC4, EXPECT_4FC, "0x4fc mousescroll"), (F50, EXPECT_500, "0x500 keyscroll")):
    pat = struct.pack("<I", disp_val)
    got = {}
    idx = TEXT_DATA.find(pat)
    while idx != -1:
        disp_va = TVA + idx
        ins = true_insn_at_disp(disp_va)
        if ins and ("0x%x" % disp_val) in ins[3] and "[" in ins[3]:
            got[ins[0]] = ins  # 键=指令起始 VA
        idx = TEXT_DATA.find(pat, idx + 1)
    ok = set(got.keys()) == set(expect.keys())
    check(ok, "S3 %s 真指令站集恰 %d 站（实测 %d）" % (tag, len(expect), len(got)))
    for va in sorted(expect.keys()):
        ins = got.get(va)
        detail = ("%s %s [%s]" % (ins[2], ins[3], ins[4])) if ins else "MISS"
        check(ins is not None and va in got, "S3   0x%08x %s → %s" % (va, expect[va], detail))
    cam_band = [va for va in got if 0x6F33F000 <= va < 0x6F350000]
    emit("  相机带 [0x6f33f000,0x6f350000) %s 站: %s" % (tag, ["0x%08x" % v for v in sorted(cam_band)]))
check(bytes_at(0x6F343E6D, 3).hex() == "394630", "S3 [mgr+0x30] cmp 站 0x6f343e6d = 39 46 30（FUN_6f343dd0 事件臂 mousescrolldisable 门）")

# ───────────────────────── S4 滚动施加原语 census ─────────────────────────
emit("## S4 FUN_6f342730 滚动方向施加原语 census＋邻域 census")
c, j = scan_e8_e9(0x6F342730)
check(c == [0x6F343ED4, 0x6F344096, 0x6F3440CE, 0x6F3440F6, 0x6F34411E] and not j,
      "S4 FUN_6f342730 E8 恰 5 站全在 FUN_6f343dd0 体界 [0x6f343dd0,+1357)＝唯一宿主（键盘 4+鼠标尾臂 1）")
c, j = scan_e8_e9(0x6F343DD0)
check(not c and not j, "S4 FUN_6f343dd0 事件臂直调站零（E8/E9 census 0＝纯 vt slot3 派发）")
c, j = scan_e8_e9(0x6F3436B0)
check(c == [0x6F343745, 0x6F343E60, 0x6F343F23, 0x6F343F99, 0x6F347636] and not j,
      "S4 FUN_6f3436b0 [mgr+0x464] 句柄门 E8 恰 5 {slot15 内 1＋事件臂内 3＋0x6f347xxx 目标选择体 1}")
c, j = scan_e8_e9(0x6F343C00)
check(c == [0x6F342F00, 0x6F3441A9, 0x6F3442E1, 0x6F34430A] and not j,
      "S4 FUN_6f343c00 缩放模式设置体 E8 恰 4 {slot13 内 1＋事件臂内 3}")
c, j = scan_e8_e9(0x6F344350)
check(c == [0x6F34413B] and not j, "S4 FUN_6f344350 kind0x20 周期臂 E8 恰 1（事件臂内）")
c, j = scan_e8_e9(0x6F343BC0)
check(c == [0x6F343F61, 0x6F343F7C, 0x6F344283, 0x6F3442AE] and not j,
      "S4 FUN_6f343bc0 组切换臂 E8 恰 4（全在事件臂内）")

# ───────────────────────── S5 门/Getter 微体字节 ─────────────────────────
emit("## S5 门/Getter 微体字节")
check(bytes_at(0x6F3436A0, 4).hex() == "8b4130c3",
      "S5 FUN_6f3436a0 = 8b 41 30 c3（[mgr+0x30] mousescrolldisable 4B getter；E8/E9 census 0）")
c, j = scan_e8_e9(0x6F3436A0)
check(not c and not j, "S5 FUN_6f3436a0 引用面 E8/E9=0（直呼内联/未见站＝getter 微体）")
check(bytes_at(0x6F374AE0, 7).hex() == "8b8184000000c3",
      "S5 FUN_6f374ae0 = 8b 81 84 00 00 00 c3（[mgr+0x84] 拖拽进行旗 7B getter）")
c, j = scan_e8_e9(0x6F374AE0)
check(c == [0x6F27D4FE, 0x6F343EAF, 0x6F376D23, 0x6F3A6896, 0x6F3A7040] and not j,
      "S5 FUN_6f374ae0 E8 站恰 5（容器 1:1 REA ev59-a callers {FUN_6f27d450 平移施加/FUN_6f343dd0 滚动事件臂/FUN_6f376d00 模态恢复/FUN_6f3a62a0 右键三参/FUN_6f3a6af0 右键二参}）")
check(bytes_at(0x6F343450, 7).hex() == "b86d61632bc3cc",
      "S5 FUN_6f343450 = mov eax,0x2b63616d; ret（tag getter；LE 字节 6d 61 63 2b='mac+' 形）")
check(bytes_at(0x6F3436B0, 6).hex() == "8b8964040000",
      "S5 FUN_6f3436b0 头 = mov ecx,[ecx+0x464]（句柄域门，体尾 FUN_6f037350 解析）")

# ───────────────────────── S6 [CDragScrollManager+0x88] 闭环 ─────────────────────────
emit("## S6 [mgr+0x88] 读写闭环（R335 C⑤ 沿留收口）")
check(bytes_at(0x6F37C539, 4).hex() == "83bf8800",
      "S6 唯一读站 0x6f37c539 = 83 bf 88 00（cmp dword [edi+0x88],0 ∈ FUN_6f37c520 提交臂，CAM-EV3 T6 在档体级）")
c, j = scan_e8_e9(0x6F37C520)
check(c == [0x6F368597] and not j, "S6 FUN_6f37c520 E8 恰 1 = 0x6f368597（∈FUN_6f368480 CWorldFrameWar3 slot11 鼠标状态更新臂；REA ev59-a callers 1:1）")
EXC = [(0x6F3799AD, "8d4588", "lea eax,[ebp-0x78] ∈ FUN_6f379560"),
       (0x6F37C1AD, "894588", "mov [ebp-0x78],eax ∈ FUN_6f37be80"),
       (0x6F3A6CE4, "894588", "mov [ebp-0x78],eax ∈ FUN_6f3a6af0")]
for va, hexpin, label in EXC:
    check(bytes_at(va, 3).hex() == hexpin, "S6 R335 候选站 0x%08x 排除＝%s（disp8 0x88=ebp-0x78 巧合）" % (va, label))
c, j = scan_e8_e9(0x6F37A1D0)
check(c == [0x6F3681A1] and not j, "S6 FUN_6f37a1d0 置 1 原语 E8 恰 1 = 0x6f3681a1（slot16，R335 复读）")

# ───────────────────────── S7 0x6f772xxx 五 IAT thunk 销案 ─────────────────────────
emit("## S7 0x6f772xxx 五 IAT thunk 连排带（R335 ⑥ 沿留销案）")
THUNKS = [
    (0x6F772DD0, 0x6F94E7F4, "SetCursorPos"),
    (0x6F772DD6, 0x6F94E7F8, "GetCursorPos"),
    (0x6F772DDC, 0x6F94E7FC, "ClipCursor"),
    (0x6F772E8A, 0x6F94E870, "ShowCursor"),
    (0x6F772FBC, 0x6F94E7EC, "SetCursor"),
]
for tva, slot, name in THUNKS:
    b = bytes_at(tva, 6)
    expect = bytes([0xFF, 0x25]) + struct.pack("<I", slot)
    check(b == expect, "S7 %s thunk 0x%08x = jmp [0x%08x]（6B ff 25 形）" % (name, tva, slot))
    c, j = scan_e8_e9(tva)
    drefs = scan_dword_in_text(tva)
    check(not c and not j and not drefs, "S7 %s thunk E8/E9/dword 引用全零＝纯跳板（直呼走 ff 15 IAT）" % name)

# ───────────────────────── S8 键 handler 附加通道 ─────────────────────────
emit("## S8 键 handler 附加通道（FUN_6f357810/FUN_6f343460/ctor 自注册）")
c, j = scan_e8_e9(0x6F357810)
check(c == [0x6F34B69D, 0x6F350EE5, 0x6F350F09, 0x6F355814] and not j,
      "S8 FUN_6f357810 键装卸体 E8 恰 4 {CGameUI ctor 相机附加 0x6f34b69d/FUN_6f350ed0 ×2/FUN_6f355730 域}")
KEYPINS = [(0x6F35781F, 0x40060064), (0x6F357839, 0x40060065), (0x6F35784B, 0x40060066), (0x6F35785F, 0x400500CD)]
for va, key in KEYPINS:
    check(struct.unpack_from("<I", bytes_at(va + 1, 4))[0] == key and bytes_at(va, 1) == b"\x68",
          "S8 FUN_6f357810 注册键 push 0x%x @0x%08x" % (key, va))
c, j = scan_e8_e9(0x6F343460)
check(c == [0x6F34A409, 0x6F355805] and not j,
      "S8 FUN_6f343460 相机缺省复位器 E8 恰 2 {CGameUI ctor 0x6f34a409/FUN_6f355730 域}（CAM-EV4 在档对合）")
SELFREG = [0x6F34A50B, 0x6F34A51D, 0x6F34A52F, 0x6F34A541, 0x6F34A553, 0x6F34A565]
for va in SELFREG:
    check(bytes_at(va, 1) == b"\xe8", "S8 CGameUI ctor 自注册站 0x%08x（call FUN_6f056af0，键 {0x40060064/65/66/67,0x400500c8,0x40040065}）" % va)

# ───────────────────────── S9 偏好表语料直读 ─────────────────────────
emit("## S9 偏好表语料直读（表基 0x6f950dc8，16B 项 {名*,子键,类型,默认*}，E-0032 在档布局）")
PREF = [(0x27, "mousescroll", "50"), (0x28, "mousescrolldisable", "0"), (0x29, "keyscroll", "50")]
for pid, pname, pdef in PREF:
    ent = 0x6F950DC8 + pid * 16
    o = va2off(ent)
    namep, sub, kind, defp = struct.unpack_from("<IIII", DATA, o)
    check(cstr_at(namep) == pname and cstr_at(defp) == pdef and sub == 2,
          "S9 id 0x%02x: name='%s' default='%s' subkey=2(Gameplay) [名串 0x%08x]" % (pid, cstr_at(namep), cstr_at(defp), namep))

# ───────────────────────── S10 双跳表边界 ─────────────────────────
emit("## S10 双跳表边界（勘误③ B 面定性勘正承载）")
jt = rd_dwords(0x6F3632D0, 22)
check(jt[21] == 0x6F363289, "S10 FUN_6f363020 跳表 0x6f3632d0 恰 22 项（kind 0..0x15）；entry[0x15]=0x6f363289")
pad = rd_dwords(0x6F3632D0 + 22 * 4, 1)
check(pad == [0xCCCCCCCC], "S10 表尾 0x6f363324 = int3 填充（表界闭合；E-0313 FHSTRIP D.1『表外体 0x6f363289 可达性』就此闭合＝表内 kind0x15 臂）")
jt2 = rd_dwords(0x6F76F148, 17)
check(jt2[0] == 0x6F76F06C and jt2[15] == 0x6F76F143 and jt2[16] == 0x6F76F121,
      "S10 FUN_6f76f060 跳表 0x6f76f148 恰 17 项（case 0..0x10 世界渲染 pass 分派器，E-0268 SPLAT-EV A 节在档对合）")

# ───────────────────────── S11 ev59 resolve 容器钉值复读 ─────────────────────────
emit("## S11 ev59-a resolve 容器钉值（REA ev59-a 定谳，本节核体界字节＋站址归属）")
RESOLVED = {
    0x6F340641: (0x6F33FDD0, 0x1000), 0x6F34084B: (0x6F33FDD0, 0x1000),
    0x6F34088D: (0x6F33FDD0, 0x1000), 0x6F3408A2: (0x6F33FDD0, 0x1000),
    0x6F343AA3: (0x6F3437D0, 831), 0x6F343AB1: (0x6F3437D0, 831),
    0x6F343E6D: (0x6F343DD0, 1357), 0x6F343EBC: (0x6F343DD0, 1357),
    0x6F344081: (0x6F343DD0, 1357), 0x6F3453AF: (0x6F344DC0, 1632),
    0x6F3453C4: (0x6F344DC0, 1632), 0x6F346192: (0x6F346150, 0x100),
    0x6F34619E: (0x6F346150, 0x100), 0x6F346112: (0x6F3460D0, 0x180),
    0x6F34611E: (0x6F3460D0, 0x180), 0x6F3A68C6: (0x6F3A62A0, 1604),
    0x6F3A7078: (0x6F3A6AF0, 1448), 0x6F3A73F3: (0x6F3A73B0, 312),
}
for site, (ent, ln) in sorted(RESOLVED.items()):
    check(ent <= site < ent + ln, "S11 0x%08x ∈ %s 体界 [+0x%x,+0x%x)（ev59-a resolve 钉）" % (site, hex(ent), ent, ent + ln))

# ───────────────────────── S12 CDragScroll 补面 ─────────────────────────
emit("## S12 CDragScroll 补面（R335 C 面沿留收口）")
c, j = scan_e8_e9(0x6F3739E0)
check(c == [0x6F376D56, 0x6F3A68C6, 0x6F3A6A30, 0x6F3A7078] and not j,
      "S12 FUN_6f3739e0 E8 恰 4（R335 复读）；后两站容器 = FUN_6f3a62a0/FUN_6f3a6af0（e0340 增补十五① 在档体级）")
c, j = scan_e8_e9(0x6F371660)
check(c == [0x6F34AF1B] and not j, "S12 CDragScrollManager ctor FUN_6f371660 E8 恰 1 = 0x6f34af1b（CGameUI ctor）")
c, j = scan_e8_e9(0x6F371AA0)
check(c == [0x6F34AEE0] and not j, "S12 CSelectionManager ctor FUN_6f371aa0 E8 恰 1 = 0x6f34aee0（CGameUI ctor）")

# ───────────────────────── S13 ctor +0x254 相机 TRef 装载站 ─────────────────────────
emit("## S13 CGameUI ctor +0x254 相机 TRef 装载站")
check(bytes_at(0x6F34A3D5, 6).hex() == "8b8f54020000",
      "S13 0x6f34a3d5 = mov ecx,[edi+0x254]（旧值读，TRef 换装前半）")
check(bytes_at(0x6F34A3FD, 6).hex() == "89b754020000",
      "S13 0x6f34a3fd = mov [edi+0x254],esi（新值写＝FUN_6f1012b0(1)→+0x54 相机对象 attach，e0193a raw L143-172）")

emit("== 合计: pass=%d fail=%d ==" % (N_PASS, N_FAIL))
emit("== sha256(本摘要 stdout) 将由 --write 双跑核对 ==")

if "--write" in sys.argv:
    dst = os.path.join(REPO, "evidence", "summaries", "cam-edge-ev2-20261214.txt")
    body = "\n".join(OUT_LINES) + "\n"
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print("written %s" % dst)
sys.exit(1 if N_FAIL else 0)
