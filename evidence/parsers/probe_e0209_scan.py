# probe_e0209_scan.py v1 — E-0209 对局 HUD 帧族零桥静态面（第一层：机械扫描）
#   对局内 UI 名→工厂注册表 39 项（E-0165 已录全表，本探针复算互证）逐项：
#     ① 分配包装字节解码（Ordinal_401 首参=对象大小 / PDB 源路径锚 / call rel32 目标集）
#     ② ctor 头字节解码（基构造目标 / vtable 双写 disp / 零域写）
#     ③ RTTI 正向链（vt-4=COL→TD→类型名串，E-0031/E-0084 vt-4 约定；主/次表 off 区分）
#     ④ vtable 槽数与已知共享槽值分类（槽3=0x6f0ac020 族共享分发器等，E-0070/E-0165/E-0178）
#     ⑤ 包装/ctor 的 E8 直接调用方全扫（预期：包装 callers=[] 仅注册表间接 / ctor callers=1）
#   byte 级直读，零桥；确定性输出（无时间戳），python -I 双跑同哈希。
#   槽55/ctor 全体名锚与槽3 case 表归第二层（probe_e0209_cases.py，消费 REA procedure_info/
#   batch_decompile extents），FDF 对档归 probe_e0209_fdf.py。
# 前置复用：E-0165 探针的 PE 读取/RTTI/槽表机械法（probe_e0165_splash_static.py 同源）。
# 用法: python -I probe_e0209_scan.py <安装根目录> <输出摘要.txt>
import hashlib
import os
import struct
import sys

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
PATH = os.path.join(sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone", "Game.dll")
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "evidence", "summaries", "e0209-hud-static.txt")

# 已知共享锚（引用既有 E-ID，不重证——仅作分类标记与本探针自校验）
REG_LO = 0x6FB69720           # E-0165 注册表头
FN_NAME_LOOKUP = 0x6F09EF40   # E-0163/E-0070 名字哈希查找原语
S3_SHARED = 0x6F0AC020        # E-0070/E-0102/E-0165 CDialog 族共享槽3 分发器
S27_SHARED = 0x6F0AC050       # 槽27 族共享（E-0165）
S57_EMPTY = 0x6F0AC000        # 槽57 族默认空体（E-0165/E-0070）
S58_EMPTY = 0x6F0AC010        # 槽58 族默认空体
CFRAME_BASE_CTOR = 0x6F0A0B80  # E-0017/E-0167 CFrame 基构造
CDIALOG_BASE_CTOR = 0x6F0ABDC0  # E-0165/E-0164 CDialog 基构造
FACTORY_BUILD = 0x6F0909C0    # E-0059/E-0167 按名建帧（工厂链就绪门）
# 既有 E-ID 的已知锚（互证断言用）
KNOWN = {
    "GameSaveSplashDialog": dict(factory=0x6F348310, ctor=0x6F380940, vt_main=0x6F9903E8, size=0x170),   # E-0165
    "GameResultDialog":     dict(vt_main=0x6F990C08, ctor=0x6F380910),                                   # E-0177/E-0165
    "EscMenuMainPanel":     dict(factory=0x6F347E90, size=0x240),                                        # E-0167 事实④
    "EscMenuOptionsPanel":  dict(factory=0x6F348420),                                                    # E-0165 表
    "EscMenuSaveGamePanel": dict(factory=0x6F3489A0),                                                    # E-0165 表
}

blob = open(PATH, "rb").read()
sha = hashlib.sha256(blob).hexdigest()
assert sha == GAME_DLL_SHA256, "Game.dll sha256 mismatch: %s" % sha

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
TEXT = [s for s in secs if s[0] == ".text"][0]


def where(v):
    for name, sva, vsz, ra, rs in secs:
        if sva <= v < sva + max(vsz, rs):
            return name
    return "?"


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            lim = max(vsz, rs)
            n = min(n, sva + lim - va)
            return blob[ra + (va - sva): ra + (va - sva) + n]
    return None


def u32(b, i):
    return struct.unpack_from("<I", b, i)[0]


def s32(b, i):
    return struct.unpack_from("<i", b, i)[0]


def cstr(va, maxlen=160):
    b = read(va, maxlen)
    if b is None:
        return None
    s = b.split(b"\0")[0]
    if s and all(32 <= c < 127 for c in s) and len(s) > 3:
        return s.decode()
    return None


def vtable_slots(vt, cap=160):
    vals = []
    b = read(vt, 4 * cap) or b""
    for i in range(len(b) // 4):
        f = u32(b, i * 4)
        if where(f) != ".text":
            break
        vals.append(f)
    return vals


def e8_callers(target):
    """全 .text 扫 call rel32 直接调用方。"""
    out = []
    _, sva, _, ra, rs = TEXT
    data = blob[ra:ra + rs]
    i = 0
    n = len(data)
    while i < n - 5:
        if data[i] == 0xE8:
            t = sva + i + 5 + s32(data, i + 1)
            if t == target:
                out.append(sva + i)
            i += 1
        else:
            i += 1
    return out


def decode_wrapper(va, span=0xA0):
    """分配包装字节解码：push imm32 集合 + call rel32 目标集合。"""
    w = read(va, span) or b""
    pushes, calls = [], []
    i = 0
    while i < len(w) - 5:
        op = w[i]
        if op == 0x68:
            pushes.append((i, u32(w, i + 1)))
            i += 5
            continue
        if op == 0xE8:
            calls.append((i, va + i + 5 + s32(w, i + 1)))
            i += 5
            continue
        i += 1
    return pushes, calls, w


def decode_vtable_writes(va, span=0x140):
    """ctor 体 vtable imm32 写解码（mov [r+disp],imm32 形态）。
    终止：ret（C3/C2 imm16）、双 CC 填充、下一函数 prologue（55 8B EC）。"""
    b = read(va, span) or b""
    writes = []
    i = 0
    stop = None
    while i < len(b) - 10:
        if b[i] == 0xC3 or b[i] == 0xC2 or (b[i] == 0xCC and b[i + 1] == 0xCC) or \
           (i > 0 and b[i] == 0x55 and b[i + 1] == 0x8B and b[i + 2] == 0xEC):
            stop = i
            break
        if b[i] == 0xC7:
            mod = b[i + 1]
            if mod in (0x06, 0x07, 0x03, 0x01):
                # mov [esi/edi/ebx/ecx],imm32 —— 6B 无 disp 形
                writes.append((0, u32(b, i + 2)))
                i += 6
                continue
            if mod == 0x05:
                # mov [disp32],imm32 —— 10B 形
                writes.append((s32(b, i + 2), u32(b, i + 6)))
                i += 10
                continue
            if (mod & 0xF8) == 0x80:
                disp = s32(b, i + 2)
                writes.append((disp, u32(b, i + 6)))
                i += 10
                continue
            if (mod & 0xF8) == 0x40:
                disp = struct.unpack_from("<b", b, i + 2)[0]
                writes.append((disp, u32(b, i + 3)))
                i += 7
                continue
            if (mod & 0xF8) in (0x00, 0x08, 0x10, 0x18, 0x20, 0x28, 0x30, 0x38):
                disp = 0
                off = i + 2
                if (mod & 0x07) == 0x04:  # SIB
                    sib = b[off]
                    if (sib & 0x07) == 0x05:
                        disp = s32(b, off + 1)
                        off += 5
                    else:
                        off += 1
                elif (mod & 0x07) == 0x05:
                    disp = s32(b, off)
                    off += 4
                writes.append((disp, u32(b, off)))
                i = off + 4
                continue
        i += 1
    return writes, stop


def rtti_of_vtable(vt):
    """vt-4=COL 链（E-0031/E-0084）：COL{sig=0,off,cd,TD}→TD+8 内联名。"""
    c = read(vt - 4, 4)
    if c is None:
        return None
    col = u32(c, 0)
    cb = read(col, 16)
    if cb is None:
        return None
    sig, off_, cdoff, ptd = struct.unpack_from("<4I", cb, 0)
    if sig != 0 or where(ptd) not in (".rdata", ".data"):
        return None
    nb = read(ptd + 8, 96)
    if nb is None or not nb.startswith(b".?A"):
        return None
    name = nb.split(b"\0")[0].decode("latin1")
    return dict(col=col, off=off_, td=ptd, name=name)


L = []
A = L.append
CK = {"pass": 0, "fail": 0}


def ck(cond, label):
    CK["pass" if cond else "fail"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


A("# E-0209 对局 HUD 帧族零桥静态面·第一层（probe_e0209_scan.py v1）")
A("# 注册表 39 项=E-0165 全表复算互证；包装/ctor/RTTI/槽值=本刀 byte 级新扫。")
A("# Game.dll sha256=%s（逐字节复算 match）" % sha)
A("# 共享锚引用：槽3族共享=0x6f0ac020（E-0070/E-0102/E-0165）/CFrame基构=0x6f0a0b80（E-0017）")
A("#   /CDialog基构=0x6f0abdc0（E-0164/E-0165）/按名建帧=0x6f0909c0（E-0059/E-0167）")
A("")

# ── 注册表复算 ──
A("== ⓪ 注册表 39 项复算（E-0165 §⑤ 互证） ==")
entries = []
va = REG_LO
while True:
    b = read(va, 12)
    if b is None:
        break
    n0, f0, z0 = struct.unpack("<3I", b)
    s = cstr(n0) if 0x6F800000 <= n0 < 0x6FB00000 else None
    if not s or not (0x6F000000 <= f0 < 0x70000000) or z0 != 0:
        break
    entries.append((va, s, f0))
    va += 0xC
ck(len(entries) == 39, "注册表 39 项（复算=%d）" % len(entries))
names = [s for _, s, _ in entries]
ck(names[7] == "GameSaveSplashDialog" and entries[7][2] == 0x6F348310, "第[7]项 GameSaveSplashDialog→0x6f348310（E-0165）")
A("")

results = []
A("== ①-④ 逐项面（包装/ctor/RTTI/槽表） ==")
for idx, (rva, name, factory) in enumerate(entries):
    A("-- [%d] %s  注册表项@%08x" % (idx, name, rva))
    rec = dict(idx=idx, name=name, reg=rva, factory=factory)
    # ① 包装解码
    pushes, calls, w = decode_wrapper(factory)
    size = None
    pdb = None
    alloc_off = None
    for off, target in calls:
        tb = read(target, 6)
        if tb and tb[0] == 0xFF and tb[1] == 0x25:
            alloc_off = off
            rec["alloc_thunk"] = target
            break
    pre = [(o, v) for o, v in pushes if alloc_off is None or o < alloc_off]
    for o, v in pre:
        if 0 < v < 0x8000:
            size = v
    for o, v in pre:
        s = cstr(v)
        if s and (".h" in s[-12:] or ".cpp" in s[-12:]) and "\\" in s:
            pdb = (factory + o, v, s)
    rec["size"] = size
    rec["pdb"] = pdb
    # ctor = 分配 thunk 之后第一个 .text call（alloc→mov ecx,eax→call ctor 序）
    ctor = None
    for off, target in calls:
        if alloc_off is not None and off <= alloc_off:
            continue
        if where(target) == ".text":
            ctor = target
            break
    rec["ctor"] = ctor
    rec["calls"] = [(o, t) for o, t in calls]
    A("  包装 %08x: 对象大小=%s PDB=%s calls=%s" % (
        factory,
        ("0x%X(%d)" % (size, size)) if size else "?",
        ("'%s'" % pdb[2]) if pdb else "?",
        " ".join("%08x@+%02x" % (t, o) for o, t in calls)))
    # ② ctor 解码（线性扫描到 ret 为止）
    if ctor:
        wr, stop = decode_vtable_writes(ctor)
        vts = []
        for disp, v in wr:
            if where(v) == ".rdata":
                vts.append((disp, v))
        rec["vt_writes"] = vts
        b0 = read(ctor, 0x60) or b""
        base_call = None
        j = b0.find(b"\xe8")
        if 0 <= j and j + 5 <= len(b0):
            base_call = ctor + j + 5 + s32(b0, j + 1)
        rec["base_ctor"] = base_call
        bl = "0x%08x" % base_call if base_call else "?"
        tag = ""
        if base_call == CDIALOG_BASE_CTOR:
            tag = "〔CDialog 基构，E-0165/E-0164〕"
        elif base_call == CFRAME_BASE_CTOR:
            tag = "〔CFrame 基构，E-0017〕"
        A("  ctor %08x: 基构造=%s%s vt写=%s" % (
            ctor, bl, tag,
            "; ".join("+0x%x<-%08x" % (d if d >= 0 else d + (1 << 32), v) for d, v in vts)))
        cc = e8_callers(ctor)
        rec["ctor_callers"] = cc
        A("  ctor E8 callers=%s" % (" ".join("%08x" % c for c in cc) if cc else "[]"))
    # ③ RTTI（从 vt 写出的表反查 COL/TD）
    rtti = []
    seen_vt = set()
    for disp, vt in (rec.get("vt_writes") or []):
        if vt in seen_vt:
            continue
        seen_vt.add(vt)
        r = rtti_of_vtable(vt)
        slots = vtable_slots(vt)
        rtti.append(dict(vt=vt, disp=disp, slots=len(slots), rtti=r))
    rec["tables"] = rtti
    for t in rtti:
        rn = t["rtti"]["name"] if t["rtti"] else None
        col = t["rtti"]["col"] if t["rtti"] else None
        td = t["rtti"]["td"] if t["rtti"] else None
        A("  vtable %08x disp=+0x%x 槽数=%d COL=%s off=%s TD=%s 名=%s" % (
            t["vt"], t["disp"], t["slots"],
            ("%08x" % col) if col else "无",
            ("%d" % t["rtti"]["off"]) if t["rtti"] else "?",
            ("%08x" % td) if td else "?",
            rn or "-"))
    # ④ 已知槽值
    if rtti:
        main = rtti[0]
        slots = vtable_slots(main["vt"])
        rec["slots_full"] = slots
        marks = []
        def mark(i, val, shared, label):
            marks.append("slot%d=%08x%s" % (i, slots[i], "〔%s〕" % label if slots[i] == shared else ""))
        for i, val, shared, label in (
            (3, slots[3] if len(slots) > 3 else None, S3_SHARED, "族共享分发器"),
            (27, slots[27] if len(slots) > 27 else None, S27_SHARED, "族共享"),
            (57, slots[57] if len(slots) > 57 else None, S57_EMPTY, "族默认空体"),
            (58, slots[58] if len(slots) > 58 else None, S58_EMPTY, "族默认空体"),
        ):
            if val is not None:
                mark(i, val, shared, label)
        if len(slots) > 55:
            rec["slot55"] = slots[55]
            marks.append("slot55=%08x" % slots[55])
        if len(slots) > 1:
            marks.append("slot1(析构)=%08x" % slots[1])
        A("  槽值: %s" % "; ".join(marks))
        rec["s3_shared"] = (len(slots) > 3 and slots[3] == S3_SHARED)
    # callers of wrapper
    wc = e8_callers(factory)
    rec["factory_callers"] = wc
    A("  包装 E8 callers=%s%s" % (" ".join("%08x" % c for c in wc) if wc else "[]",
       "（仅注册表间接调用）" if not wc else ""))
    # 互证断言
    k = KNOWN.get(name)
    if k:
        if "factory" in k:
            ck(factory == k["factory"], "%s 包装=%08x（E-ID 锚 %08x）" % (name, factory, k["factory"]))
        if "ctor" in k and ctor:
            ck(ctor == k["ctor"], "%s ctor=%08x（E-ID 锚 %08x）" % (name, ctor, k["ctor"]))
        if "vt_main" in k and rtti:
            ck(rtti[0]["vt"] == k["vt_main"], "%s 主表=%08x（E-ID 锚 %08x）" % (name, rtti[0]["vt"], k["vt_main"]))
        if "size" in k and size:
            ck(size == k["size"], "%s 对象大小=0x%x（E-ID 锚 0x%x）" % (name, size, k["size"]))
    A("")
    results.append(rec)

# ── 汇总表 ──
A("== ⑤ 汇总（39 项一览：名→包装/大小/ctor/主表/槽3/slot55） ==")
for r in results:
    tb = (r.get("tables") or [{}])[0]
    A("  %-34s wrap=%08x size=%-7s ctor=%08x vt=%08x n=%-3d s3=%08x%s s55=%s" % (
        r["name"], r["factory"],
        ("0x%X" % r["size"]) if r.get("size") else "?",
        r.get("ctor") or 0,
        tb.get("vt", 0),
        tb.get("slots", 0),
        (r.get("slots_full") or [0] * 4)[3] if len(r.get("slots_full") or []) > 3 else 0,
        "（族共享）" if r.get("s3_shared") else "",
        ("%08x" % r["slot55"]) if r.get("slot55") else "-"))
A("")
A("== 断言合计: pass=%d fail=%d ==" % (CK["pass"], CK["fail"]))

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L) + "\n")
print("written %s (%d lines, pass=%d fail=%d)" % (OUT, len(L), CK["pass"], CK["fail"]))
