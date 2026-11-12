# probe_e0209_cases.py v1 — E-0209 对局 HUD 帧族零桥静态面（第二层：名锚与槽3 case 面）
#   消费 evidence/raw/out-20261112083203-e0209-a-extents-iflx.json（job e0209-a：
#   39 ctor + 20 slot55 + 2 族共享槽3 分发器的 procedure_info extent）与
#   evidence/raw/out-20261112083246-e0209-b-s3-dispatchers-vigq.json（job e0209-b：
#   11 个槽3 分发器 batch_decompile 伪码）。
#   机械产出：
#     ① 每类 ctor 体（extent 内）按名建帧/按名查找锚（FUN_6f0909c0 / FUN_6f09ef40，
#        E-0167 事实④ / E-0163 定案的两个原语）→（名串, 存储字段）表
#     ② 每类 slot55 体（extent 内）FUN_6f09ef40 名锚 →（名串, 存储字段）表（E-0165 ④ 同法）
#     ③ 槽3 分类：族共享 0x6f0ac020 / 屏族通用转发 0x6f09b470 / simple 族共享 0x6f0bd920 /
#        Item73 族共享 0x6f296600 / 本类分发器→case 表（伪码全文收录+case→handler 机械表）
#   byte 级扫描 + raw 消费，零新桥调用；确定性输出，python -I 双跑同哈希。
# 用法: python -I probe_e0209_cases.py <安装根目录> <raw目录> <输出摘要.txt>
import hashlib
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_A = "out-20261112083203-e0209-a-extents-iflx.json"
RAW_B = "out-20261112083246-e0209-b-s3-dispatchers-vigq.json"
FN_NAME_LOOKUP = 0x6F09EF40   # E-0163/E-0070 名字哈希查找原语（slot55/装配）
FN_BUILD_BY_NAME = 0x6F0909C0  # E-0059/E-0167 按名建帧（工厂链就绪门）
S3_CDLG = 0x6F0AC020
S3_SCREEN_FWD = 0x6F09B470
S3_SIMPLE = 0x6F0BD920
S3_ITEM73 = 0x6F296600

PATH = os.path.join(sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone", "Game.dll")
RAWDIR = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "evidence", "raw")
OUT = sys.argv[3] if len(sys.argv) > 3 else os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "evidence", "summaries", "e0209-hud-cases.txt")

blob = open(PATH, "rb").read()
sha = hashlib.sha256(blob).hexdigest()
assert sha == GAME_DLL_SHA256, "Game.dll sha256 mismatch"


def u32(b, i):
    return struct.unpack_from("<I", b, i)[0]


def s32(b, i):
    return struct.unpack_from("<i", b, i)[0]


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


def rtti_of_vtable(vt):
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
    return dict(col=col, off=off_, td=ptd, name=nb.split(b"\0")[0].decode("latin1"))


# ── 复用第一层的注册表/包装/ctor 解码（同函数体拷贝，保证两层口径一致） ──
def decode_wrapper(va, span=0xA0):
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
    return pushes, calls


def decode_vtable_writes(va, span=0x140):
    b = read(va, span) or b""
    writes = []
    i = 0
    while i < len(b) - 10:
        if b[i] == 0xC3 or b[i] == 0xC2 or (b[i] == 0xCC and b[i + 1] == 0xCC) or \
           (i > 0 and b[i] == 0x55 and b[i + 1] == 0x8B and b[i + 2] == 0xEC):
            break
        if b[i] == 0xC7:
            mod = b[i + 1]
            if mod in (0x06, 0x07, 0x03, 0x01):
                writes.append((0, u32(b, i + 2)))
                i += 6
                continue
            if mod == 0x05:
                writes.append((s32(b, i + 2), u32(b, i + 6)))
                i += 10
                continue
            if (mod & 0xF8) == 0x80:
                writes.append((s32(b, i + 2), u32(b, i + 6)))
                i += 10
                continue
            if (mod & 0xF8) == 0x40:
                writes.append((struct.unpack_from("<b", b, i + 2)[0], u32(b, i + 3)))
                i += 7
                continue
            if (mod & 0xF8) in (0x00, 0x08, 0x10, 0x18, 0x20, 0x28, 0x30, 0x38):
                disp = 0
                off = i + 2
                if (mod & 0x07) == 0x04:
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
    return writes


def store_after(b, p, va_base):
    """call 之后向前 16B 窗口找第一条 [reg+disp] <- eax 形存储（mov [esi+disp32],eax 等），
    返回 disp 描述串；找不到记 "?"（中间隔 test/jz 等门指令属常态）。"""
    n = len(b)
    if p >= n:
        return "?"
    if b[p] == 0x89:
        mod = b[p + 1]
        if mod == 0x86:
            return "[esi+0x%x]" % u32(b, p + 2)
        if mod == 0x87:
            return "[edi+0x%x]" % u32(b, p + 2)
        if mod == 0x46:
            return "[esi+0x%x]" % struct.unpack_from("<B", b, p + 2)[0]
        if mod == 0x47:
            return "[edi+0x%x]" % struct.unpack_from("<B", b, p + 2)[0]
        if mod == 0x06:
            return "[esi]"
        if mod == 0x07:
            return "[edi]"
        if mod == 0x85:
            return "[ebp+0x%x]" % u32(b, p + 2)
    if b[p] == 0xA3:
        return "[0x%x]" % u32(b, p + 1)
    q = p
    while q < min(p + 16, n - 6):
        if b[q] == 0x89 and b[q + 1] in (0x86, 0x87, 0x85):
            disp = u32(b, q + 2)
            return ("[esi+0x%x]" if b[q + 1] == 0x86 else "[edi+0x%x]" if b[q + 1] == 0x87 else "[ebp+0x%x]") % disp
        if b[q] == 0x89 and b[q + 1] in (0x46, 0x47, 0x45):
            disp = struct.unpack_from("<B", b, q + 2)[0]
            return ("[esi+0x%x]" if b[q + 1] == 0x46 else "[edi+0x%x]" if b[q + 1] == 0x47 else "[ebp+0x%x]") % disp
        q += 1
    return "?"


def scan_name_anchors(va, length, targets):
    """extent 内扫描 (b9/ba imm32; 可选填充; e8→targets) 名锚 + call 后存储字段。"""
    b = read(va, length) or b""
    out = []
    i = 0
    n = len(b)
    while i < n - 8:
        if b[i] in (0xB9, 0xBA) and where(u32(b, i + 1)) in (".rdata", ".data"):
            v = u32(b, i + 1)
            j = i + 5
            hit = None
            while j < min(i + 16, n - 5):
                if b[j] == 0xE8:
                    t = va + j + 5 + s32(b, j + 1)
                    if t in targets:
                        hit = (j, t)
                        break
                    break  # 首条 E8 非目标即止（防跨指令误配）
                j += 1
            if hit:
                j, t = hit
                nm = cstr(v)
                out.append((targets[t], nm, store_after(b, j + 5, va)))
            i += 1
            continue
        i += 1
    return out


# ── raw 消费 ──
extents = {}
raw_a = json_load = __import__("json").load(open(os.path.join(RAWDIR, RAW_A), encoding="utf-8"))
for r in raw_a["results"]:
    obj = r.get("result")
    if not obj:
        continue
    nr = obj["structuredContent"]["normalized_result"]
    extents[int(nr["entrypoint"], 16)] = (nr["name"], nr["length"], nr["basicblock_count"])
assert len(extents) == 61, "raw a extents=%d" % len(extents)

raw_b = __import__("json").load(open(os.path.join(RAWDIR, RAW_B), encoding="utf-8"))
nrb = raw_b["results"][0]["result"]["structuredContent"]["normalized_result"]
assert nrb["succeeded"] == 11 and nrb["failed"] == 0, "raw b batch_decompile 未全成"
pseudo = {}
for it in nrb["items"]:
    pseudo[int(it["address"], 16)] = it["pseudocode"].replace("\r\n", "\n")

# ── 注册表复算 + 逐类第二层 ──
REG_LO = 0x6FB69720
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
assert len(entries) == 39, "注册表复算 %d" % len(entries)

L = []
A = L.append
CK = {"pass": 0, "fail": 0}


def ck(cond, label):
    CK["pass" if cond else "fail"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


A("# E-0209 对局 HUD 帧族零桥静态面·第二层（probe_e0209_cases.py v1）")
A("# Game.dll sha256=%s；raw a=%s；raw b=%s（11 体全成）" % (sha, RAW_A, RAW_B))
A("# 名锚原语引用：FUN_6f0909c0=按名建帧（E-0059/E-0167 事实④）、FUN_6f09ef40=名字哈希查找（E-0163/E-0070）。")
A("")

S3_LABEL = {
    S3_CDLG: "族共享 0x6f0ac020（CDialog 槽3 分发器，E-0070/E-0102/E-0165：evt+8==0x40120064→FUN_6f0abfc0 / ==0x40120065→FUN_6f0abf80）",
    S3_SCREEN_FWD: "屏族通用 0x6f09b470（转发 this+0x20 对象 vt+0xc=其槽3；E-0118「SubPanel=通用」/E-0094 CGlueMgr 槽3 基线同构；Ghidra jumptable 警告见 raw b）",
    S3_SIMPLE: "simple 族共享 0x6f0bd920（19 类同值；布局矩形事件施加：this[0x11..0x14]=evt[0..3]→+0x44..+0x50（E-0140 CLayoutFrame 矩形域）+vt[0] 虚调+FUN_6f0bc8d0(1) 失效）",
    S3_ITEM73: "Item73 族共享 0x6f296600（可见位测 FUN_6f0be360(1)〔E-0163 谓词〕∧evt==3→宿主 vt+0x4c=槽19 虚调）",
}
OWN_DISPATCH = {
    0x6F39F9B0: "AllianceSlot", 0x6F39FBA0: "ChatDialog", 0x6F39FCA0: "CinematicPanel",
    0x6F39FD80: "EscMenuMainPanel", 0x6F39FEB0: "EscMenuOptionsPanel", 0x6F39FFE0: "EscMenuSaveGamePanel",
    0x6F3A01B0: "GameResultDialog", 0x6F3A02B0: "LogDialog", 0x6F3A05A0: "QuestDialog",
    0x6F3A0880: "ScriptDialog", 0x6F3A0A90: "TimerDialog", 0x6F3C1270: "Multiboard",
}

case_rows = []
for idx, (rva, name, factory) in enumerate(entries):
    pushes, calls = decode_wrapper(factory)
    alloc_off = None
    for off, target in calls:
        tb = read(target, 6)
        if tb and tb[0] == 0xFF and tb[1] == 0x25:
            alloc_off = off
            break
    ctor = None
    for off, target in calls:
        if alloc_off is not None and off <= alloc_off:
            continue
        if where(target) == ".text":
            ctor = target
            break
    vts = [(d, v) for d, v in decode_vtable_writes(ctor) if where(v) == ".rdata"]
    main_vt = vts[0][1] if vts else None
    slots = vtable_slots(main_vt) if main_vt else []
    s3 = slots[3] if len(slots) > 3 else None
    s55 = slots[55] if len(slots) > 55 else None
    A("== [%d] %s ==" % (idx, name))
    # ctor 名锚
    elen = extents.get(ctor, (None, None, None))[1]
    anchors_c = scan_name_anchors(ctor, elen or 0x80, {FN_BUILD_BY_NAME: "build", FN_NAME_LOOKUP: "lookup"})
    if anchors_c:
        for kind, nm, st in anchors_c:
            A("  ctor %08x(%dB) %s: %r -> %s" % (ctor, elen or -1, kind, nm, st))
    else:
        A("  ctor %08x(%dB): 无按名建帧/查找锚（%s）" % (ctor, elen if elen else -1,
          "名字装配在别处（slot55/运行时）" if s55 else "绑定机制见 case/FDF 对档面"))
    # slot55 名锚
    if s55:
        elen55 = extents.get(s55, (None, None, None))[1]
        anchors55 = scan_name_anchors(s55, elen55 or 0x80, {FN_NAME_LOOKUP: "lookup"})
        if anchors55:
            for kind, nm, st in anchors55:
                A("  slot55 %08x(%dB): %r -> %s" % (s55, elen55 or -1, nm, st))
        else:
            A("  slot55 %08x(%dB): 无 FUN_6f09ef40 锚" % (s55, elen55 or -1))
    # 槽3 面
    if s3 is None:
        A("  槽3: 主表槽数=%d 无槽3（27 槽族）——槽3 值=0x%08x（%s）" % (
            len(slots), slots[3] if len(slots) > 3 else 0, "见 simple 族共享行"))
    if s3 in S3_LABEL:
        A("  槽3: %s" % S3_LABEL[s3])
        case_rows.append((name, hex(s3), "族共享" if s3 != S3_SIMPLE or True else "", ""))
    elif s3 in OWN_DISPATCH:
        A("  槽3: 本类分发器 %08x" % s3)
        if s3 in pseudo:
            body = pseudo[s3]
            cases = re.findall(r"case (0x[0-9a-fA-F]+|\d+):", body)
            gates = re.findall(r"== (0x[0-9a-fA-F]{5,})", body)
            handlers = re.findall(r"FUN_([0-9a-f]{8})\(", body)
            if cases:
                A("    case 集（switch 形，机械）: %s" % ", ".join(sorted(set(cases))))
            if gates:
                A("    门控事件码（== 比较形，机械）: %s" % ", ".join(sorted(set(gates))))
            if not cases and not gates:
                A("    单事件门（evt==0 形）")
            A("    被调 FUN 集: %s" % ", ".join(sorted(set(handlers))))
            A("    ---- 伪码全文（raw b %s） ----" % hex(s3))
            for ln in body.split("\n"):
                if ln.strip():
                    A("    " + ln.strip())
            A("    ----")
            case_rows.append((name, hex(s3), "本类", ",".join(sorted(set(cases))) if cases else "-"))
        else:
            A("    （本分发器未投 decompile——见 E-0167/E-0177 既有档）" if name in (
                "EscMenuMainPanel", "EscMenuOptionsPanel", "EscMenuSaveGamePanel", "GameResultDialog") else
              "    !! 未在 raw b 中")
    else:
        A("  槽3: %08x（本刀新值，未归类——如实登记）" % (s3 or 0))
    A("")

A("== ⑥ 槽3 归类汇总 ==")
for nm, s3v, kind, cases in case_rows:
    A("  %-34s s3=%s %s case=%s" % (nm, s3v, kind, cases if cases else "-"))
A("")
A("== 断言合计: pass=%d fail=%d ==" % (CK["pass"], CK["fail"]))

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(L) + "\n")
print("written %s (%d lines, pass=%d fail=%d)" % (OUT, len(L), CK["pass"], CK["fail"]))
