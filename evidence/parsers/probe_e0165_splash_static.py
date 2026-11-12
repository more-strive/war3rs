# probe_e0165_splash_static.py v1 — E-0165 B1 零桥静态面：
#   CGameSaveSplashDialog RTTI 正向链 / vtable 59+9 双表与 QuickReplay 基线差分 /
#   构造带字节（ctor 0x6f380940）/ 次表槽2 adjustor thunk 解码 / 槽55 名锚 /
#   对局内 UI 名→工厂注册表（39 项）/ 分配包装 0x6f348310 / 两个 23B 数组删除小体 /
#   GameSaveSplashDialog.fdf 语料（war3.mpq + War3Patch.mpq 双档同哈希）/
#   CLoading 槽55 13 顺序绑定 ↔ Loading.fdf 子树序对表（勘误 E-0124「×11」）。
# 前置复用：probe_e0042_uidref.Mpq（E-0006 双表解密）；RTTI 约定=E-0031/E-0084 vt-4 链。
# 用法: python -X utf8 probe_e0165_splash_static.py <安装根目录> <输出摘要.txt>
import hashlib
import json
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_MPQ_SHA256 = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c"  # E-0006/E-0042 基准档
SPLASH_FDF_SHA256_12 = "bfc61dd205cf"  # E-0007/E-0130 已登档前 12 位（869B）

PATH = os.path.join(sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone", "Game.dll")
OUT = sys.argv[2] if len(sys.argv) > 2 else r"evidence\summaries\e0165-splash-static.txt"

blob = open(PATH, "rb").read()
sha = hashlib.sha256(blob).hexdigest()
assert sha == GAME_DLL_SHA256, "Game.dll sha256 mismatch"

pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, image_base + vaddr, vsize, raddr, rsize))


def where(v):
    for name, sva, vsz, ra, rs in secs:
        if sva <= v < sva + max(vsz, rs):
            return name
    return "?"


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            return blob[ra + (va - sva): ra + (va - sva) + n]
    return None


def find_all(val, sections=None):
    pat = struct.pack("<I", val)
    out = []
    for name, sva, vsz, ra, rs in secs:
        if sections and name not in sections:
            continue
        data = blob[ra:ra + rs]
        start = 0
        while True:
            i = data.find(pat, start)
            if i < 0:
                break
            out.append((sva + i, name))
            start = i + 1
    return out


def cstr(va, maxlen=80):
    b = read(va, maxlen)
    if b is None:
        return None
    s = b.split(b"\0")[0]
    if s and all(32 <= c < 127 for c in s) and len(s) > 2:
        return s.decode()
    return None


def vtable_slots(vt, cap=130):
    vals = []
    b = read(vt, 4 * cap)
    for i in range(cap):
        f = struct.unpack_from("<I", b, i * 4)[0]
        if where(f) != ".text":
            break
        vals.append(f)
    return vals


L = []
A = L.append
CK = {"pass": 0, "fail": 0}


def ck(cond, label):
    CK["pass" if cond else "fail"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


A("# E-0165 B1/B2 零桥静态面（probe_e0165_splash_static.py v1）")
A("Game.dll sha256=%s（逐字节复算 match）" % sha)
A("")

# ── ① RTTI 正向链 ──
A("== ① CGameSaveSplashDialog RTTI 正向链（字符串→TD→COL→vtable，E-0031/E-0084 vt-4 约定） ==")
name_pat = b".?AVCGameSaveSplashDialog@@\x00"
hits = []
for name, sva, vsz, ra, rs in secs:
    data = blob[ra:ra + rs]
    i = data.find(name_pat)
    while i >= 0:
        hits.append(sva + i)
        i = data.find(name_pat, i + 1)
ck(len(hits) == 1 and where(hits[0]) == ".data", "类型名串唯一且在 .data")
name_va = hits[0]
TD = name_va - 8
A("类型名串 @ %08x [%s] -> TD(TypeDescriptor) @ %08x（+8 内联名，E-0084 约定）" % (name_va, where(name_va), TD))
A("TD 头 8B（vfptr+spare）: %s" % read(TD, 8).hex(" "))

cols = []
for a, s in find_all(TD):
    col = a - 12
    if where(col) in (".rdata", ".data"):
        sig, off_, cdoff, ptd = struct.unpack("<4I", read(col, 16))
        if ptd == TD and sig == 0:
            cols.append((col, off_))
ck(len(cols) == 2, "恰两个有效 COL（off=0 主 + off=0xb4 次）")
col_main = [c for c in cols if c[1] == 0][0][0]
col_second = [c for c in cols if c[1] == 0xB4][0][0]
A("COL 主 @ %08x（off=0）/ COL 次 @ %08x（off=0xb4——+0xb4=dword[0x2d] 次表挂点，E-0118 全族化实证同构）" % (col_main, col_second))

vts = []
for a, s in find_all(col_main):
    vt = a + 4
    vals = vtable_slots(vt)
    if len(vals) >= 9:
        vts.append((vt, vals))
ck(len(vts) == 1, "主表唯一")
VT = vts[0][0]
SLOTS = vts[0][1]
ck(len(SLOTS) == 59, "主表 59 槽（E-0118 分层：对话框 59）")
A("主 vtable @ %08x [%s] 槽数=%d（59 槽 CDialog 族，与 E-0118 HelpDialog/ClanInvite/ScheduledGame/QuickReplay 对 同层）" % (VT, where(VT), len(SLOTS)))

vt2s = []
for a, s in find_all(col_second):
    vt = a + 4
    vals = vtable_slots(vt)
    vt2s.append((vt, vals))
ck(len(vt2s) == 1 and len(vt2s[0][1]) == 9, "次表唯一且 9 槽")
VT2, SLOTS2 = vt2s[0]
A("次 vtable @ %08x [%s] 槽数=%d（off=0xb4 9 槽接口表）" % (VT2, where(VT2), len(SLOTS2)))
A("")

# ── ② 与 CQuickReplayDialog 族基线差分 ──
A("== ② vtable 与 CQuickReplayDialog（0x6f983a60，E-0064 59 槽族）差分 ==")
QR = vtable_slots(0x6f983A60)
ck(len(QR) == 59, "QuickReplay 基线 59 槽")
diffs = [(i, SLOTS[i], QR[i]) for i in range(59) if SLOTS[i] != QR[i]]
ck([d[0] for d in diffs] == [1, 55], "主表差分恰槽1(析构)+槽55(FDF 装载)")
for i, s, q in diffs:
    A("  slot%-2d CGameSaveSplash=%08x  QuickReplay=%08x" % (i, s, q))
A("  （槽3=0x6f0ac020/槽27=0x6f0ac050/槽57·58=0x6f0ac000·0x6f0ac010 等全族共享——E-0070 QuickReplay 对覆写面同构）")
QR2 = vtable_slots(0x6F983B50)
diffs2 = [(i, SLOTS2[i], QR2[i]) for i in range(9) if SLOTS2[i] != QR2[i]]
ck([d[0] for d in diffs2] == [2], "次表差分恰槽2")
for i, s, q in diffs2:
    A("  次slot%d CGameSaveSplash=%08x  QuickReplay=%08x" % (i, s, q))
# 次表槽2 = adjustor thunk 解码
b2 = read(SLOTS2[2], 12)
ck(b2[:6] == bytes.fromhex("81e9b4000000"), "次槽2 = sub ecx,0xb4 adjustor thunk")
rel = struct.unpack_from("<i", b2, 6 + 1)[0]
target = SLOTS2[2] + 6 + 5 + rel
ck(b2[6] == 0xE9, "thunk 尾 = jmp rel32")
ck(target == SLOTS[1], "thunk 目标=主表槽1（析构）——次表槽2=+0xb4 子对象析构 adjustor")
qr2b = read(QR2[2], 12)
qr2t = QR2[2] + 11 + struct.unpack_from("<i", qr2b, 7)[0]
ck(qr2b[:6] == bytes.fromhex("81e9b4000000") and qr2t == QR[1], "QuickReplay 次槽2 同构（sub ecx,0xb4; jmp→其槽1）")
A("  次表槽2 语义：`sub ecx,0xb4; jmp 主析构`（多基 this 调整 thunk）；QuickReplay 对同构")
A("")

# ── ③ 构造带字节 ──
A("== ③ 构造带（ctor FUN_6f380940，0x6f380956/0x6f380962 双 vtable 写点） ==")
ctor = read(0x6F380940, 0x30)
ck(ctor[:4] == bytes.fromhex("558bec56"), "ctor 头 push ebp;mov ebp,esp;push esi")
ck(ctor[0x0F] == 0xE8, "call rel32 @+0x0f")
base_call_target = 0x6F380940 + 0x0F + 5 + struct.unpack_from("<i", ctor, 0x10)[0]
ck(base_call_target == 0x6F0ABDC0, "基构造调用→FUN_6f0abdc0（CDialog 基构造，E-0083 锚）")
ck(ctor[0x14:0x16] == bytes.fromhex("c706"), "mov [esi],imm32 形")
ck(struct.unpack_from("<I", ctor, 0x16)[0] == VT, "mov [esi],主表")
ck(bytes.fromhex("c786b4000000") == ctor[0x1C:0x22], "mov [esi+0xb4],次表 形")
ck(struct.unpack_from("<I", ctor, 0x22)[0] == VT2, "mov [esi+0xb4],次表")
ck(ctor[0x26:0x30] == bytes.fromhex("c7866c01000000000000"), "mov dword [esi+0x16c],0")
A("ctor 0x6f380940（0x30B 级薄体）: 基构造 FUN_6f0abdc0(p1,p2,p3) → *this=主表 → this[0x2d]=次表 → this+0x16c=0 → ret 0xc（3 实参）")
A("同带邻居：0x6f380910=CGameResultDialog ctor（写 0x6f990c08，E-0083 vtable 锚）——同编译单元；名串带 0x6f990e00 'ResultRestartButton'/'GameResultQuitButton'/'GameSaveSplashText' 相邻")
A("唯一 E8 直接调用方=0x6f348368（FUN_6f348310 内，见⑤）")
A("")

# ── ④ 槽55 名锚 ──
A("== ④ 槽55 FUN_6f395a50 头部字节（名锚） ==")
s55 = read(0x6F395A50, 0x20)
ck(s55[:3] == bytes.fromhex("568bf1"), "push esi; mov esi,ecx")
ck(s55[3:5] == bytes.fromhex("33d2"), "xor edx,edx（第2 实参 0）")
ck(s55[5] == 0xB9, "mov ecx,imm32 形")
name_va2 = struct.unpack_from("<I", s55, 6)[0]
ck(cstr(name_va2) == "GameSaveSplashText", "mov ecx,'GameSaveSplashText'（0x6f990e2c）")
ck(s55[0x0A] == 0xE8, "call rel32 @+0x0a")
t55 = 0x6F395A50 + 0x0A + 5 + struct.unpack_from("<i", s55, 0x0B)[0]
ck(t55 == 0x6F09EF40, "call FUN_6f09ef40（E-0070 槽55 助手/E-0163 名字哈希查找原语）")
ck(s55[0x0F:0x17] == bytes.fromhex("33c989866c010000"), "xor ecx,ecx; mov [esi+0x16c],eax（结果存 ctor 清零字段）")
A("槽55 体=单次按名查找 'GameSaveSplashText' → this+0x16c；返回非空（伪码 8 行，e0165a raw）")
A("")

# ── ⑤ 对局内 UI 名→工厂注册表 ──
A("== ⑤ 对局内 UI 名→工厂注册表（.data 0x6fb69720..0x6fb698f4，39 项 stride 0xc {名,工厂,0}） ==")
lo = 0x6FB69720
entries = []
va = lo
while True:
    b = read(va, 12)
    if b is None:
        break
    n0, f0, z0 = struct.unpack("<3I", b)
    s = cstr(n0) if 0x6F950000 <= n0 < 0x6FB00000 else None
    if not s or not (0x6F000000 <= f0 < 0x70000000) or z0 != 0:
        break
    entries.append((va, s, f0))
    va += 0xC
ck(len(entries) == 39, "注册表 39 项")
ck(entries[7] == (0x6FB69774, "GameSaveSplashDialog", 0x6F348310), "第[7]项=GameSaveSplashDialog→FUN_6f348310")
for va, s, f in entries:
    A("  %08x { %-30s %08x }" % (va, s, f))
A("表 .text 引用：0x6f34a2f6（表头）/0x6f34a315（tbl+0xf0）——均在 FUN_6f349fa0（CGameUI ctor，6120B）体内（e0165d raw）")
A("")

# ── ⑥ 分配包装 FUN_6f348310 ──
A("== ⑥ 分配包装 FUN_6f348310（133B，e0165c raw） ==")
w = read(0x6F348310, 0x90)
pdb = None
# PDB 串锚：在体内找 push imm32 指向含 'CGameSaveSplashDialog.h' 的串
i = 0
while i < len(w) - 5:
    if w[i] == 0x68:
        v = struct.unpack_from("<I", w, i + 1)[0]
        s = cstr(v, 200)
        if s and "CGameSaveSplashDialog.h" in s:
            pdb = (0x6F348310 + i, v, s)
            break
    i += 1
ck(pdb is not None, "PDB 串锚在场")
A("PDB 锚 @%08x -> %08x %r" % pdb)
ck(w.find(bytes.fromhex("68700100" "00")) >= 0, "push 0x170（Ordinal_401 首参 368B 对象）")
# ctor call
j = w.find(bytes.fromhex("e8"))
found_ctor = False
while j >= 0:
    t = 0x6F348310 + j + 5 + struct.unpack_from("<i", w, j + 1)[0]
    if t == 0x6F380940:
        found_ctor = True
        break
    j = w.find(bytes.fromhex("e8"), j + 1)
ck(found_ctor, "体内 call 0x6f380940（ctor）")
ck(w.find(struct.pack("<I", 11000)) >= 0, "ctor 第3 实参=11000 立即数（push 0x2af8）")
A("FUN_6f348310 = Ordinal_401(0x170,'…source\\\\ui\\\\CGameSaveSplashDialog.h',0x1b,0,cookie) → FUN_6f380940(ecx,edx,11000)；callers=[]（仅经注册表间接调用）")
A("")

# ── ⑦ 两个 23B 数组删除小体（e0165b 两失败选择器的零桥字节定案） ──
A("== ⑦ CLoadingPlayerSlot 数组删除小体对（0x6f2a9780/0x6f2a9de0，23B） ==")
t1 = read(0x6F2A9780, 23)
t2 = read(0x6F2A9DE0, 23)
ck(t1[:0x12] == t2[:0x12] and t1[0x16:] == t2[0x16:], "两体除 call rel32（+0x12..0x15）外字节全等")
ck(t1[:0x12].hex() == "8b410885c0740f6a006afe68489db86f50e8", "体形: mov eax,[ecx+8]; test; jz; push 0; push -2; push 0x6fb89d48(.PAVCLoadingPlayerSlot@@); push eax; call")
ck(t1[0x11] == 0xE8 and t2[0x11] == 0xE8, "call rel32 @+0x11")
c1 = 0x6F2A9780 + 0x16 + struct.unpack_from("<i", t1, 0x12)[0]
c2 = 0x6F2A9DE0 + 0x16 + struct.unpack_from("<i", t2, 0x12)[0]
ck(c1 == c2 == 0x6F1205CE, "call 目标同=0x6f1205ce（tagged-delete 原语带，E-0149 0x6f120xxx 同带）")
A("语义：if([ecx+8]) 释放(数组, tag '.PAVCLoadingPlayerSlot@@', 0xfffffffe)；持有者对象 +8=数组指针（vector deleting dtor 形）")
A("（REA 投递两址均 invalid_request「no loaded source mapping」——Ghidra 未建函数；零桥字节直读定案，e0165b raw 留档）")
A("")

# ── ⑧ GameSaveSplashDialog.fdf 语料 ──
A("== ⑧ GameSaveSplashDialog.fdf 语料（E-0007 哈希 bfc61dd205cf 双档复核） ==")
fdf_name = r"UI\FrameDef\UI\GameSaveSplashDialog.fdf"
root = os.path.dirname(PATH)
for arc in ("war3.mpq", "War3Patch.mpq"):
    m = Mpq(os.path.join(root, arc))
    data = m.read(fdf_name)
    h = hashlib.sha256(data).hexdigest()
    ck(h.startswith(SPLASH_FDF_SHA256_12) and len(data) == 869, "%s 内 %s 869B 哈希一致" % (arc, fdf_name))
    A("%s: %s len=%d sha256=%s" % (arc, fdf_name, len(data), h[:16]))
fdf = Mpq(os.path.join(root, "War3Patch.mpq")).read(fdf_name).decode("ascii", "replace")
ck('Frame "DIALOG" "GameSaveSplashDialog"' in fdf, "顶层 DIALOG 帧声明")
ck('Frame "BACKDROP" "GameSaveSplashBackdrop"' in fdf, "子帧 BACKDROP GameSaveSplashBackdrop（DialogBackdrop 属性同名绑定）")
ck('Frame "TEXT" "GameSaveSplashText"' in fdf and 'Text "SAVING_GAME"' in fdf, "子帧 TEXT GameSaveSplashText + 字面串 SAVING_GAME")
ck('Width   0.192' in fdf and 'Height  0.096' in fdf, "尺寸 0.192x0.096（小飞屏）")
ck('EscMenuBackground' in fdf and 'EscMenuBorder' in fdf, "背景复用 EscMenu 模板族")
A("帧树：DIALOG GameSaveSplashDialog(0.192x0.096) { BACKDROP GameSaveSplashBackdrop（EscMenuBackground/Border 贴图）+ TEXT GameSaveSplashText（SAVING_GAME 居中）}")
A("结论：存档飞屏=写盘期间的无交互等待小屏（无按钮帧——「OK/Cancel 路径」在共享 CDialog 槽3 机制层，见 e0165a raw 0x6f0ac020/0x6f0abfc0/0x6f0abf80）")
A("")

# ── ⑨ CLoading 槽55 13 顺序绑定 ↔ Loading.fdf 子树对表 ──
A("== ⑨ CLoading 槽55 FUN_6f2bd430 顺序绑定数复核（raw e64a 伪码机械计数；勘误 E-0124「×11」） ==")
raw_path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "raw", "out-20261110134412-e64a-overrides-nrdw.json")
raw = json.load(open(raw_path, encoding="utf-8"))
body = None
for r in raw["results"]:
    if "6f2bd430" in str(r["call"].get("args", {}).get("procedure", "")).lower():
        obj = json.loads(r["result"]) if isinstance(r["result"], str) else r["result"]
        body = obj["structuredContent"]["normalized_result"]
ck(body is not None, "e64a raw 内 FUN_6f2bd430 伪码在档")
n_calls = body.count("FUN_6f09ef40()")
ck(n_calls == 13, "FUN_6f09ef40 调用数=13（E-0124 记「×11」为计数笔误——勘误候选）")
stores = [int(h, 16) if h.startswith("0x") else int(h) for h in
          re.findall(r"in_ECX \+ (0x1[0-9a-f]{2}|\d{3})\) = ", body)]
fields = [0x188 + 4 * i for i in range(13)]
band = sorted(set(s for s in stores if 0x188 <= s <= 0x1B8))
ck(band == fields, "绑定落点恰 +0x188..+0x1b8 步 4 共 13 字段（含 +400 十进制形；+0x1e4/+0x1ec/+0x1f0/+500 为门/时长/计时段落不在带内）")
# Loading.fdf 子树序（E-0124 摘要已登档树）——从语料直接重取：'Loading' 顶层块内的
# 直接子帧+孙帧（不含顶层 Loading 自身与末尾顶层 LoadingPlayerSlot 及其子树）
lf = Mpq(os.path.join(root, "war3.mpq")).read(r"UI\FrameDef\Glue\Loading.fdf").decode("ascii", "replace")
decls = []
for m in re.finditer(r'Frame\s+"([A-Z]+)"\s+"(\w+)"', lf):
    decls.append((m.group(2), m.start()))
ck(decls[0][0] == "Loading", "首顶层声明=Loading")
cut = [i for i, (n, _) in enumerate(decls) if n == "LoadingPlayerSlot"][0]
ck(cut == 14, "LoadingPlayerSlot 为第二顶层声明（索引 14=1 顶层+13 子树帧后）")
subtree = [n for n, _ in decls[1:cut]]
ck(len(subtree) == 13, "Loading.fdf 'Loading' 子树（顶层块内、除顶层帧自身与 LoadingPlayerSlot 子树）帧数=13")
mapping = list(zip(fields, subtree))
for f, n in mapping:
    A("  +0x%03x <- %s" % (f, n))
ck(subtree == ["LoadingBackground", "LoadingBar", "LoadingBarText", "LoadingCustomPanel",
               "LoadingTitleText", "LoadingSubtitleText", "LoadingText", "LoadingMeleePanel",
               "MinimapImage", "LoadingMeleeMapName", "LoadingMeleeGameTypeLabel",
               "LoadingMeleeGameTypeValue", "LoadingMeleePlayerContainer"],
   "13 绑定字段 ↔ Loading.fdf 声明序子树逐一成立")
A("顶层 FRAME 'LoadingPlayerSlot'（独立顶层帧）不入顺序绑定——由 FUN_6f2eb0a0 玩家槽数组带按名消费（e0165a raw）")
A("")
A("== 断言合计: pass=%d fail=%d ==" % (CK["pass"], CK["fail"]))

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L) + "\n")
print("written %s (%d lines, pass=%d fail=%d)" % (OUT, len(L), CK["pass"], CK["fail"]))
