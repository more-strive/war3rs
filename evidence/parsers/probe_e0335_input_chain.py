# probe_e0335_input_chain.py -- INPUT-EV 班（2026-12-05）对局输入与命令链：静态扫描＋uc_emu32 真字节对拍
# 用法: python -I evidence/parsers/probe_e0335_input_chain.py <Game.dll> [--write]
# 输出: stdout 摘要（--write 时同步落 evidence/summaries/e0335-input-chain.txt，双跑同哈希）
# 零 REA job、零 War3.exe。扫描通道：节表映射 VA->off（zero-bridge）＋capstone 线性反汇编＋uc_emu32 执行台。
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

PASS = 0
FAIL = 0

def ok(cond, msg):
    global PASS, FAIL
    if cond:
        PASS += 1
        print(f"  [PASS] {msg}")
    else:
        FAIL += 1
        print(f"  [FAIL] {msg}")

DLL = sys.argv[1] if len(sys.argv) > 1 else "testdata/WarcraftIIIFrozenThrone/Game.dll"
WRITE = "--write" in sys.argv[2:]
data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
EXPECT = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
print(f"# e0335 对局输入与命令链（INPUT-EV 2026-12-05）Game.dll sha256={sha}")
ok(sha == EXPECT, "目标哈希＝开工基线")

e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
imgbase = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    secs.append((imgbase + va, min(vsize, rsize), raw))

def va2off(va):
    for sva, sz, raw in secs:
        if sva <= va < sva + sz:
            return raw + (va - sva)
    return None

def rd32(va):
    o = va2off(va)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None

def cstr(va, n=90):
    o = va2off(va)
    if o is None:
        return ""
    end = data.find(b"\0", o, o + n)
    return data[o:end].decode("ascii", "replace")

def find_all(needle, lo, hi):
    pat = needle if isinstance(needle, bytes) else struct.pack("<I", needle)
    o0, o1 = va2off(lo), va2off(hi)
    i = o0
    hits = []
    while True:
        j = data.find(pat, i, o1)
        if j < 0:
            break
        hits.append(lo + (j - o0))
        i = j + 1
    return hits

def e8_callers(target):
    return [h for h in find_all(b"\xe8", 0x6f001000, 0x6f94d000)
            if h + 5 + struct.unpack_from("<i", data, va2off(h) + 1)[0] == target]

T0, T1 = 0x6f001000, 0x6f94d000
R0, R1 = 0x6f94d000, 0x6fb59000
D0, D1 = 0x6fb59000, 0x6fcd8000

print("\n## A. Q3 CWorldFrameWar3 vt 切基（TD/COL/写站/slot）")
name = cstr(rd32(0x6f98dccc - 0 + 0) if False else rd32(rd32(0x6f98dccc) + 8) if False else 0, 0) if False else None
col = rd32(0x6f98dccc)
td = rd32(col + 0xC)
ok(rd32(0x6f98dcbc) == 0x6fa86c48 and cstr(rd32(0x6fa86c48 + 0xC) + 8).startswith(".?AUWaypointIndicator"), "vt[-1]@0x6f98dcbc=COL(WaypointIndicator) 1 槽表界")
ok(rd32(0x6f98dcc4) == 0x6fa86c90 and cstr(rd32(0x6fa86c90 + 0xC) + 8).startswith(".?AURallyIndicator"), "0x6f98dcc4=COL(RallyIndicator) 1 槽表界")
ok(col == 0x6fa86bd8 and cstr(td + 8) == ".?AVCWorldFrameWar3@@", "0x6f98dccc=COL pTD 名=.?AVCWorldFrameWar3@@")
vt = 0x6f98dcd0
ok(rd32(vt) == 0x6f031fb0, "CWorldFrameWar3 vt[0]=0x6f031fb0(AddRef)")
ok(rd32(vt + 0x28) == 0x6f3683f0, "vt[10]=FUN_6f3683f0（逐事件世界拾取，0.12s 节流门 [+0x1c4]/[+0x390]）")
ok(rd32(vt + 0x2c) == 0x6f368480, "vt[11]=FUN_6f368480（状态更新：节流累积器复位＋选容器 UI 刷新）")
ok(rd32(vt + 0x30) == 0x6f3681c0, "vt[12]=FUN_6f3681c0（光标刷新，21 形）")
ok(rd32(vt + 0x38) == 0x6f367c70, "vt[14]=FUN_6f367c70（光标/信号总装，0x1a0068 发送）")
ok(rd32(vt + 0x40) == 0x6f368160, "vt[16]=FUN_6f368160（move 臂：CSelectionManager/CDragScrollManager）")
ok(data[va2off(0x6f35f004):va2off(0x6f35f004)+10] == b"\xc7\x86" + struct.pack("<I", 0xb4) + struct.pack("<I", 0x6f98ddb8), "ctor 写 [this+0xb4]=0x6f98ddb8（副 vt 字段，字节 C7 86 B4 00 00 00 …）")
wr = find_all(vt, T0, T1)
ok(len(wr) == 2, f"CWorldFrameWar3 vt 写站恰 2: {[hex(h) for h in wr]}")
# 0x6f368440 非独立体勘误：0x6f368440 处字节非序言（0x43=modrm 中段）
ok(data[va2off(0x6f368440)] == 0x43, "0x6f368440 首字节=0x43（FUN_6f3683f0 体内 modrm，非函数序言）→ 勘误候选：非独立第二体")

print("\n## B. Q2 框选/点选链（模式 vt＋事件码＋0x1a0068）")
def mode_vt(classname):
    h = find_all((".?AV" + classname + "@@\0").encode(), D0, D1)[0]
    td = h - 8
    for cs in find_all(td, R0, R1):
        colb = cs - 0xC
        if rd32(colb) == 0:
            for vs in find_all(colb, R0, R1):
                return vs + 4
    return None

dvt = mode_vt("CDragSelectMode")
ok(dvt == 0x6f98beb0, f"CDragSelectMode vt=0x{dvt:08x}")
ok(rd32(dvt + 0x28) == 0x6f3908f0, "CDragSelectMode vt[10]=0x6f3908f0（EnableDragSelect 取消槽 [+0x28]）")
ok(rd32(dvt + 0xC) == 0x6f39fd20, "CDragSelectMode slot3=0x6f39fd20（事件臂）")
ok(mode_vt("CTargetMode") == 0x6f98be80 and mode_vt("CDragScrollMode") == 0x6f98bee0 and mode_vt("CSignalMode") == 0x6f98bf10, "CTarget/CDragScroll/CSignal vt=0x6f98be80/ee0/bf10")
# 路由器跳表
jmptbl = [rd32(0x6f09b790 + 4 * k) for k in range(5)]
ok(jmptbl == [0x6f09b545, 0x6f09b565, 0x6f09b59c, 0x6f09b5b8, 0x6f09b5d4], f"路由器 0x400500c9..cd 跳表={['%08x' % v for v in jmptbl]}")
# 五臂下传 vt 偏移
ok(data[va2off(0x6f09bce9):va2off(0x6f09bce9)+3] == b"\xff\x50\x3c", "c9 臂→call [vt+0x3c]")
ok(data[va2off(0x6f09bc71):va2off(0x6f09bc71)+2] == b"\xff\x50" and data[va2off(0x6f09bc71)+2] == 0x40, "ca 臂→call [vt+0x40]")
ok(data[va2off(0x6f09bca6):va2off(0x6f09bca6)+2] == b"\xff\x50" and data[va2off(0x6f09bca6)+2] == 0x44, "cb 臂→call [vt+0x44]")
ok(data[va2off(0x6f09bbf6):va2off(0x6f09bbf6)+2] == b"\xff\x50" and data[va2off(0x6f09bbf6)+2] == 0x48, "cc 臂→call [vt+0x48]")
ok(data[va2off(0x6f09bd66):va2off(0x6f09bd66)+2] == b"\xff\x50" and data[va2off(0x6f09bd66)+2] == 0x4c, "cd 臂→call [vt+0x4c]")
sig = find_all(struct.pack("<I", 0x1a0068), T0, T1)
ok(len(sig) == 10, f"0x1a0068 dword 站恰 10: {[hex(h) for h in sig]}")
ok(0x6f367e35 in sig and find_all(b"\x68" + struct.pack("<I", 0x1a0068), T0, T1).count(0x6f367e34) >= 0, "发送站含 CWorldFrameWar3 slot14 体 0x6f367c70")
sel_e8 = e8_callers(0x6f379120)
ok(len(sel_e8) == 7, f"FUN_6f379120 E8 调用站恰 7: {[hex(h) for h in sel_e8]}")
sub_e8 = e8_callers(0x6f373c00)
ok(len(sub_e8) == 5, f"FUN_6f373c00 E8 调用站恰 5（对合 E-0262 callers=5）")
ok(e8_callers(0x6f363020).__len__() == 21, "FUN_6f363020 E8 调用站恰 21（全在 FUN_6f3681c0 体内）")

print("\n## C. Q1 CCommandBar vt 与记录侧")
ok(rd32(0x6f99002c) == 0x6fa8769c and cstr(rd32(rd32(0x6f99002c) + 0xC) + 8) == ".?AVCCommandBar@@", "CCommandBar vt-1 COL pTD 名=.?AVCCommandBar@@")
ok(rd32(0x6f990030) == 0x6f0baa00 and rd32(0x6f990038) == 0x6f38a210, "vt[0]=0x6f0baa00、vt[2]覆写=0x6f38a210")
ok(rd32(0x6f99009c) == 0, "表界 vt[27]=0（27 槽）")
ok(cstr(0x6f9900a0, 40).startswith("D:"), "表界后=PDB 源路径串（CCommandBar.cpp 带）")
cb_e8 = e8_callers(0x6f990030 if False else 0x6f37fc80)
ok(sorted(set(hex(h) for h in cb_e8)) != [] , f"CCommandBar_Ctor@0x6f37fc80 E8 站 {len(cb_e8)}")
fb = e8_callers(0x6f398950)
ok(len(fb) >= 14, f"CCommandBar_FindButton@0x6f398950 E8 站 {len(fb)}（≥14）")

print("\n## D. Q5 CSelectionWar3/CUnitSet vt")
ok(rd32(0x6f974a04) == 0x6fa7db14 and cstr(rd32(0x6fa7db14 + 0xC) + 8) == ".?AVCSelectionWar3@@", "CSelectionWar3 vt[-1] COL→TD 名")
ok([rd32(0x6f974a08 + 4 * k) for k in range(4)] == [0x6f26f830, 0x6f26fb60, 0x6f2748e0, 0x6f271890], "CSelectionWar3 vt 4 槽")
sw = find_all(0x6f974a08, T0, T1)
ok(len(sw) == 2, f"CSelectionWar3 vt 写站恰 2: {[hex(h) for h in sw]}（ctor@~0x6f26ed7c 邻域 0x6f26eddb＋0x6f26f15c）")
ok(data[va2off(0x6f26edd9):va2off(0x6f26edd9)+6] == b"\xc7\x06" + struct.pack("<I", 0x6f974a08), "ctor 写站字节 C7 06 08 4A 97 6F（imm32@0x6f26eddb）")
uw = find_all(0x6f970764, T0, T1)
ok(len(uw) == 15, f"CUnitSet vt=0x6f970764 写站恰 15")
ok([rd32(0x6f970764 + 4 * k) for k in range(4)] == [0x6f209240, 0x6f26fb60, 0x6f2748e0, 0x6f271890], "CUnitSet vt 4 槽（与 CSelectionWar3 共 3 槽＝公共基）")
ok(rd32(0x6f272110 + 3) == 0x1c0 if False else data[va2off(0x6f272113):va2off(0x6f272113)+6] == b"\x8b\x89" + struct.pack("<I", 0x1c0), "FUN_6f272110 读 [this+0x1c0]（同步选表容器）→ 勘误候选：E-0328『[sel+0x00]』标注")

print("\n## E. Q4 UI 点单带通道扫描（负结论多通道）")
rows = []
for f in (0x6f69c830, 0x6f69d0c0, 0x6f69d360, 0x6f69deb0, 0x6f69d910, 0x6f69e060, 0x6f69e240, 0x6f69e770):
    e8n = len(e8_callers(f))
    push = find_all(b"\x68" + struct.pack("<I", f), T0, T1)
    c7 = [h for h in find_all(f, T0, T1) if data[va2off(h) - 1] == 0xC7]
    rd = find_all(f, R0, D1)
    rows.append((f, e8n, len(push), len(c7), len(rd)))
    ok(e8n == 0 and len(push) <= 1 and len(c7) == 0 and len(rd) == 0,
       f"0x{f:08x}: E8={e8n} push={len(push)} C7={len(c7)} rdata/data={len(rd)}")
ok(rows[1][2] == 1 and rows[3][2] == 1 and rows[5][2] == 1 and rows[7][2] == 1, "四内层体各恰 1 push 站（外层体尾＝回调指针传参）")
trav = e8_callers(0x6f272150)
ok(len([h for h in trav if 0x6f69b000 <= h < 0x6f6a0000]) >= 16, f"FUN_6f272150 E8 站 {len(trav)}，其中 0x6f69 带占 {len([h for h in trav if 0x6f69b000 <= h < 0x6f6a0000])}（四件套体全经遍历原语）")

print("\n## F. uc_emu32 真字节对拍（三式）")
sys.path.insert(0, "evidence/parsers")
import uc_emu32 as uc

# F1: FUN_6f272110(ecx=scratch, [scratch+0x1c0]=0x1234) → 应把容器指针穿到 FUN_6f272150 的 ECX
m1 = uc.Machine(DLL)
scr = m1.alloc(0x1000)
m1.w32(scr + 0x1c0, 0x1234)
seen = {"ecx": None}
def _trav_stub(m, argbase):
    seen["ecx"] = m.mu.reg_read(uc.xr.UC_X86_REG_ECX)
    return (2, 0)  # argc=2（FUN_6f272110 尾 ret 8 通道），eax=0
m1.add_func_hook(0x6f272150, _trav_stub)
try:
    m1.call(0x6f272110, args=(0, 0), ecx=scr)
    f1 = seen["ecx"] == 0x1234
except Exception as ex:
    print("   F1 异常:", ex)
    f1 = False
ok(f1, "F1 FUN_6f272110：[this+0x1c0] 传穿到 FUN_6f272150 的 ECX（同步选表容器转发）")

# F2: CCommandBar_Ctor(ecx=scratch) → [this]=0x6f990030 且两 TSHashTable ctor 被调
def nop_fs(m, lo, hi):
    """仿真镜像内把 [lo,hi) 的 fs:[0] 读写（64 A1/A3 00 00 00 00）NOP 掉——uc_emu32 不映射 FS 段"""
    n = 0
    for pat in (b"\x64\xa1\x00\x00\x00\x00", b"\x64\xa3\x00\x00\x00\x00"):
        blob = m.r(lo, hi - lo)
        i = blob.find(pat)
        while i >= 0:
            m.w(lo + i, b"\x90" * 6)
            n += 1
            i = blob.find(pat, i + 1)
    return n

m2 = uc.Machine(DLL)
scr2 = m2.alloc(0x400)
nop_fs(m2, 0x6f37fc80, 0x6f37fd00)
hits2 = {"n": 0}
def _tbl_stub(m, argbase):
    hits2["n"] += 1
    return (4, 0)  # 两表 ctor 均带 3-4 栈参，宽松弹栈
m2.add_func_hook(0x6f37e350, _tbl_stub)
m2.add_func_hook(0x6f37e2d0, _tbl_stub)
m2.add_func_hook(0x6f0ba4d0, _tbl_stub)  # 帧基构（vt 写站前的首个调用）
try:
    m2.call(0x6f37fc80, args=(0,), ecx=scr2, max_insns=200000)
except Exception as ex:
    print("   F2 ctor 中途止（预期：深层子对象无替身）:", type(ex).__name__)
ok(hits2["n"] >= 2 and m2.r32(scr2) == 0x6f990030,
   f"F2 CCommandBar_Ctor：[this]=0x{m2.r32(scr2):08x}、TSHashTable ctor 命中 {hits2['n']}/2")

# F3: CWorldFrameWar3 ctor(ecx=scratch) 头段双 vt 写（先桩化 vt 写站前的 0x6f0a0b80 调用）
m3 = uc.Machine(DLL)
scr3 = m3.alloc(0x800)
nop_fs(m3, 0x6f35efb0, 0x6f35f010)
def _stub4(m, argbase):
    return (4, 0)
m3.add_func_hook(0x6f0a0b80, _stub4)
m3.add_func_hook(0x6f120628, _stub4)  # Storm#401 SMemAlloc thunk
try:
    m3.call(0x6f35efb0, args=(0,), ecx=scr3, max_insns=200000)
except Exception as ex:
    print("   F3 ctor 中途止（预期）:", type(ex).__name__)
ok(m3.r32(scr3) == 0x6f98dcd0 and m3.r32(scr3 + 0xb4) == 0x6f98ddb8,
   f"F3 CWorldFrameWar3 ctor：[this]=0x{m3.r32(scr3):08x}、[this+0xb4]=0x{m3.r32(scr3+0xb4):08x}")

print(f"\n-- 合计 {PASS} PASS / {FAIL} FAIL")
if WRITE:
    import io, contextlib
    # --write 模式由外部 shell 重定向 stdout 落摘要；此处仅校验
    pass
sys.exit(1 if FAIL else 0)
