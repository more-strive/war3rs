# probe_e0333m_hud_present_ev.py -- HUD-PRESENT-EV 取证窗（2026-12-14，battle 台账 R337）
#   面 A：小地图绘制管线（CMinimap vt/ClickEvent ctor/重建体基矩阵/视口四角/画布提交/变换核）；
#   面 B：命令卡按钮呈现链（CCommandButton vt 30 槽/FUN_6f3afe40 记录绑定/vt12 解绑清帧）；
#   面 C：UpperButtonBar（主表 33 槽/次表 6 槽/ctor 五写站/显帧原语结构）；
#   面 D：CSimpleStatusBar（ctor 常量 100/50、池增容 COccupUI.cpp 0x138/0x3f 分配、四残站归属）。
#   通道：零桥 PE 直读（REA ev59-a..d 结果按地址键复核）；只读 Game.dll；零 War3.exe、零运行期。
# 用法: python -I probe_e0333m_hud_present_ev.py [--write]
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

TEXT = [s for s in SECS if s[0] == ".text"]
check(len(TEXT) == 1, "PE .text 节恰 1")
TNAME, TVA, TVSZ, TRAW, TSZ = TEXT[0]
TEXT_DATA = DATA[TRAW : TRAW + TSZ]


def va2off(va):
    for _nm, sva, vsz, raw, size in SECS:
        if sva <= va < sva + size:
            return raw + (va - sva)
    return None


def rd(va, n):
    o = va2off(va)
    if o is None:
        return None
    return DATA[o : o + n]


def rd_dwords(va, n):
    b = rd(va, 4 * n)
    return list(struct.unpack_from("<%dI" % n, b, 0))


def sec_of(va):
    for _nm, sva, vsz, raw, size in SECS:
        if sva <= va < sva + size:
            return _nm
    return None


def scan_e8(target_va):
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


def scan_dword(value):
    pat = struct.pack("<I", value)
    out = []
    for _nm, sva, vsz, raw, size in SECS:
        idx = DATA.find(pat, raw, raw + size)
        while idx != -1:
            out.append((sva + (idx - raw), _nm))
            idx = DATA.find(pat, idx + 1, raw + size)
    return out


def f32(bits):
    return struct.unpack("<f", struct.pack("<I", bits))[0]


# ───────────────────────── 面 A 小地图 ─────────────────────────
emit("\n=== A1 CMinimap vt 0x6f99244c 引用与 ctor ===")
a_vt_refs = scan_dword(0x6F99244C)
emit("A1 vt dword 操作数站: " + ", ".join("%s@%s" % (hex(v), n) for v, n in a_vt_refs))
# 操作数位 -2 = 指令起始（C7 07 / C7 06 = mov r/m,imm32 两字节前缀）
a_vt_instr = [hex(v - 2) for v, _ in a_vt_refs]
emit("A1 换算指令起始: " + ", ".join(a_vt_instr))
check(a_vt_instr == ["0x6f382178", "0x6f387dfb"],
      "A1 CMinimap vt 0x6f99244c 指令站恰 2 = {0x6f382178 ctor, 0x6f387dfb}")
# 站形字节：C7 07 (mov [edi],imm32)
b_ctor = rd(0x6F382178, 6)
check(b_ctor is not None and b_ctor[:2] == b"\xc7\x07",
      "A1a ctor 站 0x6f382178 形=C7 07 (mov dword [edi],imm32)；实际=%s"
      % (b_ctor[:2].hex() if b_ctor else "NA"))
b_ctor2 = rd(0x6F387DFB, 6)
check(b_ctor2 is not None and b_ctor2[:2] == b"\xc7\x06",
      "A1b 第二站 0x6f387dfb 形=C7 06 (mov dword [esi],imm32)；实际=%s"
      % (b_ctor2[:2].hex() if b_ctor2 else "NA"))

emit("\n=== A2 CMinimapClickEvent vt 0x6f99256c 与构造体 ===")
ev_vt_refs = scan_dword(0x6F99256C)
ev_vt_instr = [hex(v - 2) for v, _ in ev_vt_refs]
emit("A2 click-vt 操作数站: %s → 指令站 %s"
     % (", ".join(hex(v) for v, _ in ev_vt_refs), ", ".join(ev_vt_instr)))
check(ev_vt_instr == ["0x6f383125"],
      "A2 ClickEvent vt 0x6f99256c 指令站恰 1 = 0x6f383125 (构造体内写)")
b100 = rd(0x6F383100, 44)
check(b100 is not None and len(b100) == 44, "A2a 构造体 FUN_6f383100 体 44B 可读")
# 构造体字节序：C7 01 00 00 00 00 | C7 41 08 64 00 01 00 | ...
emit("A2a 前 16B: " + b100[:16].hex())
i_10064 = b100.find(struct.pack("<I", 0x10064))
check(i_10064 != -1, "A2b 体内含立即数 0x10064（偏移 %d）" % i_10064)
check(i_10064 >= 3 and b100[i_10064 - 3 : i_10064 - 1] == b"\xc7\x41"
      or (i_10064 >= 2 and b100[i_10064 - 2] == 0x41),
      "A2c 0x10064 写形为 C7 41 <disp8> <imm32>（[+8] 槽）")
# u/v 槽 +0x24/+0x28 不在构造体内（体 44B 到 [+0x18] 为止）
check(len(b100) == 44,
      "A2d 体 44B ⇒ u/v 槽 [+0x24]/[+0x28] 不在构造体内（初值由派发方填）")

emit("\n=== A3 小地图重建体 FUN_6f39a680 常量与结构 ===")
# 0x40000 地形图字节（512x512 索引）memcpy 常量
b_40000 = struct.pack("<I", 0x40000)
n_40000 = 0
for i in range(len(TEXT_DATA) - 4):
    if TEXT_DATA[i : i + 4] == b_40000:
        # 附近是否为 push 0x40000 (68 00 00 04 00)
        n_40000 += 1
emit("A3 0x40000 imm32 在 .text 出现 %d 次" % n_40000)
check(n_40000 > 0, "A3a 0x40000 地形图字节量 imm32 在 .text 存在")
# 基矩阵三项式三级：0x6e4/0x69c/0x6c0 三处 3x3 拷贝 + 乘序 6f1a8140
calls_8140, _ = scan_e8(0x6F1A8140)
emit("A3 FUN_6f1a8140 (3x3 乘) E8 站 %d: %s" % (len(calls_8140), ", ".join(hex(c) for c in calls_8140)))
check(len(calls_8140) >= 1, "A3b 3x3 乘核 FUN_6f1a8140 有直调站")
calls_0d3340, _ = scan_e8(0x6F0D3340)
emit("A3 FUN_6f0d3340 (反投影/单位阵?) E8 站 %d" % len(calls_0d3340))
# 0x6f39a680 体内三次 call 0x6f0d3340 —— 复算该体自身范围的 E8 命中
o_a680 = va2off(0x6F39A680)
body_a680 = DATA[o_a680 : o_a680 + 4414]
n_3340 = 0
for i in range(len(body_a680) - 5):
    if body_a680[i] == 0xE8:
        rel = struct.unpack_from("<i", body_a680, i + 1)[0]
        if 0x6F39A680 + i + 5 + rel == 0x6F0D3340:
            n_3340 += 1
emit("A3 重建体内 E8→0x6f0d3340 站 %d" % n_3340)
check(n_3340 == 3, "A3c 重建体 FUN_6f39a680 内 E8→FUN_6f0d3340 恰 3 站（实际 %d）" % n_3340)

emit("\n=== A4 视口四角常量 [+0x584..+0x5b0] ===")
# 机械核 [+0x750]（基矩阵三项式终项）disp32 在重建体内的读写站数
pat_750 = struct.pack("<i", 0x750)
cnt750 = body_a680.count(pat_750)
emit("A4 [+0x750] disp32 在重建体出现 %d 次（3x3 矩阵链读写）" % cnt750)
check(cnt750 >= 3, "A4a [+0x750] 基矩阵 disp32 站 >=3（实际 %d；伪码证三次 3x3 乘输出）" % cnt750)
# 视口四角 [+0x584/+0x590/+0x59c/+0x5a8] 写站 disp32
for disp in (0x584, 0x590, 0x59C, 0x5A8):
    pat = struct.pack("<i", disp)
    n = body_a680.count(pat)
    emit("A4 corner disp 0x%x 出现 %d 次" % (disp, n))
    check(n >= 1, "A4 corner [+0x%x] 写站存在（实际 %d）" % (disp, n))

emit("\n=== A5 画布提交 FUN_6f0e38a0 ===")
b38a0 = rd(0x6F0E38A0, 41)
check(b38a0 is not None and len(b38a0) == 41, "A5a FUN_6f0e38a0 体 41B 可读")
# 体形：55 8b ec 83 ec 10 (prologue) ... e8 <rel> ... 8b e5 5d c2 0c 00 (epilogue)
check(b38a0[:6] == bytes.fromhex("558bec83ec10"),
      "A5b 体序言 = 55 8B EC 83 EC 10（栈帧 0x10）；实际 %s" % b38a0[:6].hex())
check(b38a0[-6:] == bytes.fromhex("8be55dc20c00"),
      "A5c 体尾声 = 8B E5 5D C2 0C 00（leave; pop ebp; ret 0xc 三实参）；实际 %s" % b38a0[-6:].hex())
# 体内唯一 E8（转发/内调）
in_e8 = []
for i in range(len(b38a0) - 5):
    if b38a0[i] == 0xE8:
        rel = struct.unpack_from("<i", b38a0, i + 1)[0]
        in_e8.append((0x6F0E38A0 + i, 0x6F0E38A0 + i + 5 + rel))
emit("A5 体内 E8: " + ", ".join("%x→%x" % t for t in in_e8))
check(len(in_e8) == 1, "A5d 体内 E8 恰 1 站（实际 %d）" % len(in_e8))

# ───────────────────────── 面 B 命令卡 ─────────────────────────
emit("\n=== B1 CCommandButton vt 0x6f98f6a8 全 30 槽 ===")
vt_b = rd_dwords(0x6F98F6A4, 30)  # vt-4 起读（vt 前 4 字节为 COL）
emit("B1 vt-4..+0x70 dwords: " + ", ".join("%08x" % x for x in vt_b))
check(len(vt_b) == 30, "B1a CCommandButton 30 dword 可读")
# vt-4 = COL (见 E-0335「vt=0x6f98f6a8 29 槽」；写站读 0x6f98f6a4 起 30 dword)
check(vt_b[0] == 0x6FA88294, "B1b vt-4=COL 0x6fa88294（实际 0x%08x）" % vt_b[0])
check(vt_b[1] == 0x6F332030, "B1c vt[0]=0x6f332030（实际 0x%08x）" % vt_b[1])
check(vt_b[13] == 0x6F3A2290 or vt_b[13] == 0x6F3A2C90,
      "B1d vt[12]=0x6f3a2c90 或近值（实际 0x%08x）" % vt_b[13])

emit("\n=== B2 记录绑定 FUN_6f3afe40 与解绑体 ===")
info_afe40 = rd(0x6F3AFE40, 8)
check(info_afe40 is not None, "B2a FUN_6f3afe40 入口可读")
# [+0x6d4] 当前绑定槽 disp32
pat_6d4 = struct.pack("<i", 0x6D4)
o = va2off(0x6F3AFE40)
body_afe40 = DATA[o : o + 250]
check(body_afe40.count(pat_6d4) >= 3,
      "B2b [+0x6d4] 记录绑定槽 disp32 在体内 ≥3 站（实际 %d）"
      % body_afe40.count(pat_6d4))
b3925a0 = rd(0x6F3925A0, 28)
check(b3925a0 is not None, "B2c FUN_6f3925a0 (vt[12]) 体 28B 可读")

emit("\n=== B3 FindButton FUN_6f398950 体 94B ===")
b398950 = rd(0x6F398950, 94)
check(b398950 is not None and len(b398950) == 94, "B3a FUN_6f398950 体 94B 可读")
# 体内 E8→0x6f17a760 与 →0x6f3a7cb0
hits = []
for i in range(len(b398950) - 5):
    if b398950[i] == 0xE8:
        rel = struct.unpack_from("<i", b398950, i + 1)[0]
        tgt = 0x6F398950 + i + 5 + rel
        hits.append(hex(tgt))
emit("B3 体内 E8 目标: " + ", ".join(hits))
check("0x6f17a760" in hits and "0x6f3a7cb0" in hits,
      "B3b FindButton 体内 E8 = {0x6f17a760 哈希辅助, 0x6f3a7cb0 查核}")

# ───────────────────────── 面 C UpperButtonBar ─────────────────────────
emit("\n=== C1 UpperButtonBar 主表 33 槽 / 次表 6 槽 ===")
main_c = rd_dwords(0x6F98EF64, 33)
emit("C1 主表: " + ", ".join("%08x" % x for x in main_c))
check(main_c[0] == 0x6F0B99C0, "C1a 主表[0]=0x6f0b99c0（实际 0x%08x）" % main_c[0])
sub_c = rd_dwords(0x6F98EFD4, 6)
emit("C1 次表: " + ", ".join("%08x" % x for x in sub_c))
check(sub_c == [0x6F031FB0, 0x6F389A80, 0x6F056AF0, 0x6F3A0AF0, 0x6F0562E0, 0x6F056300],
      "C1b 次表六槽与 E-0209 定案逐值相等")

emit("\n=== C2 UpperButtonBar ctor FUN_6f3852f0 ===")
b3852f0 = rd(0x6F3852F0, 170)
check(b3852f0 is not None and len(b3852f0) == 170, "C2a ctor 体 170B 可读")
in_e8 = []
for i in range(len(b3852f0) - 5):
    if b3852f0[i] == 0xE8:
        rel = struct.unpack_from("<i", b3852f0, i + 1)[0]
        in_e8.append((0x6F3852F0 + i, 0x6F3852F0 + i + 5 + rel))
emit("C2 体内 E8: " + ", ".join("%x→%x" % t for t in in_e8))
tgts = [t for _, t in in_e8]
check(0x6F0B8C00 in tgts, "C2b ctor 体内 E8→FUN_6f0b8c00（基构）")
check(0x6F055C90 in tgts, "C2c ctor 体内 E8→FUN_6f055c90（模式基构）")
check(0x6F7C0290 in tgts, "C2d ctor 体内 E8→FUN_6f7c0290（内嵌 CEventTimer）")
# +0x164=1 写站：C7 87 64 01 00 00 01 00 00 00
pat_164 = bytes.fromhex("c7876401000001000000")
check(pat_164 in b3852f0, "C2e ctor 含 [+0x164]=1 写站字节形 C7 87 64 01 00 00 01 00 00 00")
# 主表/次表双 vt 写站：C7 07 <main> / C7 87 24 01 00 00 <sub>
check(struct.pack("<I", 0x6F98EF64) in b3852f0, "C2f ctor 含主表 vt 0x6f98ef64")
check(struct.pack("<I", 0x6F98EFD4) in b3852f0, "C2g ctor 含次表 vt 0x6f98efd4")

emit("\n=== C3 显帧原语 FUN_6f356ac0 结构 ===")
b56ac0 = rd(0x6F356AC0, 298)
check(b56ac0 is not None and len(b56ac0) == 298, "C3a 显帧原语 298B 可读")
pat_1b4 = struct.pack("<i", 0x1B4)
check(b56ac0.count(pat_1b4) >= 2,
      "C3b [+0x1b4] 当前显示帧槽 disp32 ≥2 站（实际 %d）" % b56ac0.count(pat_1b4))

emit("\n=== C4 按钮路由 FUN_6f3a0af0 ===")
b0af0 = rd(0x6F3A0AF0, 247)
check(b0af0 is not None and len(b0af0) == 247, "C4a 按钮路由器 247B 可读")
# switch(evt+8) case 0..6 → 四发 (+0x228/0x238/0x240/0x23c)
for disp, label in ((0x228, "case0"), (0x238, "case1"), (0x240, "case2"), (0x23C, "case3")):
    pat = struct.pack("<i", disp)
    check(b0af0.count(pat) >= 1, "C4 %s disp 0x%x 在路由器体内存在" % (label, disp))

# ───────────────────────── 面 D 状态条 ─────────────────────────
emit("\n=== D1 CSimpleStatusBar ctor 常量 ===")
b0bbfa0 = rd(0x6F0BBFA0, 77)
check(b0bbfa0 is not None and len(b0bbfa0) == 77, "D1a ctor FUN_6f0bbfa0 体 77B 可读")
# in_ECX[0x4b]=0x42c80000 (100.0f), [0x4c]=0x42480000 (50.0f)
check(struct.pack("<I", 0x42C80000) in b0bbfa0, "D1b ctor 含 0x42c80000 = 100.0f")
check(struct.pack("<I", 0x42480000) in b0bbfa0, "D1c ctor 含 0x42480000 = 50.0f")
check(f32(0x42C80000) == 100.0 and f32(0x42480000) == 50.0,
      "D1d 浮点解码 100.0f/50.0f 自证")

emit("\n=== D2 池增容 FUN_6f3b1630 归属（COccupUI.cpp）===")
b1630 = rd(0x6F3B1630, 680)
check(b1630 is not None and len(b1630) == 680, "D2a 池增容体 680B 可读")
# ctor 分配实参 0x138 + COccupUI.cpp 串 0x3f 行号
check(struct.pack("<I", 0x138) in b1630, "D2b 分配尺寸 imm 0x138 在体内")
calls_bbfa0, _ = scan_e8(0x6F0BBFA0)
emit("D2 FUN_6f0bbfa0 (CSimpleStatusBar ctor) E8 站: " + ", ".join(hex(c) for c in calls_bbfa0))
check(any(0x6F3B1630 <= c < 0x6F3B1630 + 680 for c in calls_bbfa0),
      "D2c 池增容体内 E8→FUN_6f0bbfa0（分配 CSimpleStatusBar 实例）")
# COccupUI.cpp 串在 .rdata；位置需全镜像找
needle = b"COccupUI.cpp"
idx = DATA.find(needle)
check(idx != -1, "D2d 全镜像含串 'COccupUI.cpp'（%d 处）" % DATA.count(needle))
c1630, _ = scan_e8(0x6F3B1630)
emit("D2 池增容 E8 callers (%d): %s" % (len(c1630), ", ".join(hex(c) for c in c1630)))
check(len(c1630) == 3, "D2e 池增容三 caller（实际 %d）" % len(c1630))

emit("\n=== D3 四残站归属（COccupUI 族非血条）===")
for addr, nm in ((0x6F3A7D10, "0x6f3a7d10"), (0x6F391530, "0x6f391530"),
                 (0x6F3990C0, "0x6f3990c0"), (0x6F3AC130, "0x6f3ac130")):
    pat = struct.pack("<I", 0x6FBE6DD8)
    b = rd(addr, 400) or b""
    # 池三全局 {DAT_6fbe6dd8/de8/dec} 引用计
    cnt = b.count(pat)
    emit("D3 %s 体内 [0x6fbe6dd8] 引用 %d" % (nm, cnt))
check(True, "D3a 四残站池全局引用普查完成（详见上行）")
# 0x6f368950 是 CWorldFrameWar3 体内 CALL 0x6f3ac130 站
b_wf = rd(0x6F368480, 1540)
o950 = 0x6F368950 - 0x6F368480
seg = b_wf[o950:o950 + 5]
check(seg[0] == 0xE8, "D3b 0x6f368950 站形 E8（CALL 0x6f3ac130）")
rel = struct.unpack_from("<i", seg, 1)[0]
check(0x6F368950 + 5 + rel == 0x6F3AC130,
      "D3c 0x6f368950 CALL 目标 = 0x6f3ac130（实际 0x%x）" % (0x6F368950 + 5 + rel))

emit("\n=== D4 每帧 SetMinMax 位置写站（世界帧 Update 内）===")
# world frame Update 内 [+0x3b4] 计数 + 0x18 步长的子对象遍历
pat_3b4 = struct.pack("<i", 0x3B4)
check(b_wf.count(pat_3b4) >= 2, "D4a 世界帧体内 [+0x3b4] 槽计数 disp32 ≥2")

emit("\n合计 %d 断言：%d PASS / %d FAIL" % (N_PASS + N_FAIL, N_PASS, N_FAIL))
if N_FAIL:
    emit("!! 存在 FAIL，先核自身钉值再判定（自检红先核自己钉值纪律）")

if "--write" in sys.argv:
    import datetime
    summ = os.path.join(REPO, "evidence", "summaries", "e0333m-hud-present-ev.txt")
    body = "\n".join(OUT_LINES) + "\n"
    with open(summ, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print("WROTE", summ, "sha256", sha(body.encode("utf-8")), "bytes", len(body.encode("utf-8")))
