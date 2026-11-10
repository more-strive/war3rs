#!/usr/bin/env python3
"""E-0075：运行时构造区对象普查——CRT 桩全景 + 构造族 + RTTI 定名 + E-0050 六 RVA 归类（零桥）。

E-0050 未决⑦ 收口刀（E-0071 未决①③ 延续）：
  1. CRT 初始化桩带（0x6f002700..0x6f002b00）全景：每桩 {对象, push 序, 构造器, 析构注册}；
  2. 构造器分族：FUN_6f061xxx 哈希族 / FUN_6f04d0a0 桶夹紧族（E-0071 已解）/ 特殊族；
  3. 桩内 vtable 存储直读 RTTI 类名（沿 E-0052 正向链方法）；
  4. E-0050 六 RVA（0x6fbb8a7c/8a98/8aa0/8c04/8c08/9094）归类：对象基/成员/零填无写入方；
  5. 0x6fbb8c00 float 桩常量与消费方（E-0071 未决③）。

输出：evidence/summaries/e0075-runtime-objects.txt（确定性，无时间戳，UTF-8/LF）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe_e0046_boot_outer import decode_one46, Undecodable46  # noqa: E402
import parse_e0035_gamemain as base  # noqa: E402
import parse_e0034_war3load as o34  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0075-runtime-objects.txt"
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
ATEXIT = 0x6F77121F  # 析构注册助手（每桩 ctor 后紧跟）

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


blob = GAME.read_bytes()
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 基线")
pe = struct.unpack_from("<I", blob, 0x3C)[0]
opt = pe + 24
ib = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(struct.unpack_from("<H", blob, pe + 6)[0]):
    o = sec_tab + i * 40
    nm = blob[o:o + 8].rstrip(b"\0").decode("latin1")
    vs, va, rs, ra = struct.unpack_from("<IIII", blob, o + 8)
    SECS.append((nm, ib + va, vs, ra, rs))
ck([s[0] for s in SECS] == [".text", ".rdata", ".data", "_RDATA", ".rsrc", ".reloc"], "段表 6 段")


def va_off(va):
    for nm, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return ra + (va - sva)
    return None


def where(va):
    for nm, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return nm
    return None


def cstr(va, cap=96):
    o = va_off(va)
    if o is None:
        return None
    e = blob.find(b"\0", o, o + cap)
    return blob[o:e].decode("latin1") if e >= 0 else None


def rtti_name_for_vtable(vt):
    colp = struct.unpack("<I", blob[va_off(vt - 4):va_off(vt)])[0]
    if where(colp) not in (".rdata", ".data"):
        return None
    col = blob[va_off(colp):va_off(colp) + 16]
    sig, _o, _c, ptd = struct.unpack("<IIII", col)
    if sig != 0 or where(ptd) not in (".rdata", ".data"):
        return None
    nm = cstr(ptd + 8)
    return nm if nm and nm.startswith(".?A") else None


# ---------- 1. CRT 桩带全景 ----------
def parse_stub(start_off, base_va):
    body = blob[start_off:blob.find(b"\xcc", start_off)]
    i = 0
    pushes, calls, vstores, ecxs = [], [], [], []
    while i < len(body):
        b = body[i]
        if b == 0x68 and i + 5 <= len(body):
            pushes.append(struct.unpack_from("<I", body, i + 1)[0]); i += 5; continue
        if b == 0x6A:
            pushes.append(body[i+1] if body[i+1] < 0x80 else body[i+1] - 0x100); i += 2; continue
        if b == 0xB9 and i + 5 <= len(body):
            ecxs.append(struct.unpack_from("<I", body, i + 1)[0]); i += 5; continue
        if b == 0xE8 and i + 5 <= len(body):
            rel = struct.unpack_from("<i", body, i + 1)[0]
            calls.append(base_va + i + 5 + rel); i += 5; continue
        if b == 0xC7 and i + 10 <= len(body) and body[i + 1] == 0x05:
            vstores.append((struct.unpack_from("<I", body, i + 2)[0],
                            struct.unpack_from("<I", body, i + 6)[0])); i += 10; continue
        if b in (0x53,):  # push ebx 偶见
            pushes.append("ebx"); i += 1; continue
        i += 1
    return pushes, calls, vstores, ecxs


# B9 锚定：带内每个 mov ecx,imm32(0x6fbb8xxx..9xxx) 反扫 CC 界得桩首、正扫得桩尾
band_lo, band_hi = 0x6F002700, 0x6F002B00
o_lo, o_hi = va_off(band_lo), va_off(band_hi)
stubs = []
starts = set()
pos = o_lo
while pos < o_hi - 5:
    if blob[pos] == 0xB9:
        tgt = struct.unpack_from("<I", blob, pos + 1)[0]
        if 0x6FBB8000 <= tgt <= 0x6FBC0000:
            st0 = pos
            while blob[st0 - 1] != 0xCC:
                st0 -= 1
            starts.add(st0)
    pos += 1
for st0 in sorted(starts):
    base_va = band_lo + (st0 - o_lo)
    pushes, calls, vstores, ecxs = parse_stub(st0, base_va)
    if ecxs and calls:
        stubs.append((base_va, ecxs, pushes, calls, vstores))
ck(len(stubs) >= 18, "CRT 桩带解析得 ≥18 桩（实测 %d）" % len(stubs))

# atexit 形状核验：每桩 calls[-1]==ATEXIT
ck(all(ATEXIT in s[3] for s in stubs),
   "每桩含 0x6f77121f atexit 注册（多构造桩为 ctor/atexit 交替）")

# ---------- 2. 构造器分族 ----------
CTOR_FAMILIES = {0x6F04D0A0: "桶夹紧哈希（E-0071：max(4,a1)/max(1,a2)，[ecx]+0..0x10）"}
fams = {}
for base_va, ecxs, pushes, calls, vstores in stubs:
    ctors = [c for c in calls if c != ATEXIT]
    for c in ctors:
        fams.setdefault(c, []).append((base_va, ecxs[0] if ecxs else None))
hash_ctor_ids = sorted(c for c in fams if 0x6F061000 <= c <= 0x6F062000)
ck(len(hash_ctor_ids) >= 7, "FUN_6f061xxx 哈希构造族 ≥7 员（实测 %d）" % len(hash_ctor_ids))

# 代表构造体逐体（FUN_6f0618e0 与 E-0062 的 FUN_6f061c30 同带）：本地线性解码至 ret
def decode_fn(va, max_ins=80):
    i = va_off(va)
    out = []
    cnt = 0
    while cnt < max_ins:
        try:
            n, mnem, args = decode_one46(blob, i, va + (i - va_off(va)))
        except (Undecodable46, base.Undecodable, o34.Undecodable):
            return out, "undecodable"
        out.append((mnem, args))
        i += n
        cnt += 1
        if mnem in ("ret",):
            return out, "ok"
    return out, "limit"


# ---------- 3. RTTI 定名 ----------
rtti = {}
for base_va, ecxs, pushes, calls, vstores in stubs:
    for tgt, val in vstores:
        if where(val) in (".rdata", ".data") and val % 4 == 0:
            nm = rtti_name_for_vtable(val)
            if nm:
                rtti[tgt] = (val, nm)
ck(len(rtti) >= 4, "桩内 vtable 存储得 ≥4 个 RTTI 类名（实测 %d）" % len(rtti))

# ---------- 4. E-0050 六 RVA 归类 ----------
# 全 .text 绝对引用分类（读/写不定，仅位置）；六址各自引用集
text_off = None
for nm, sva, vsz, ra, rs in SECS:
    if nm == ".text":
        text_off = ra
text = blob[text_off:text_off + 0x94D000]


def scan_refs(t):
    pat = struct.pack("<I", t)
    out, s = [], 0
    while True:
        i = text.find(pat, s)
        if i < 0:
            return out
        out.append(0x6F001000 + i)
        s = i + 1


six = {}
for rva in (0x6FBB8A7C, 0x6FBB8A98, 0x6FBB8AA0, 0x6FBB8C04, 0x6FBB8C08, 0x6FBB9094):
    refs = scan_refs(rva)
    six[rva] = refs
# 期望（已证事实汇编）：
ck(six[0x6FBB8C08] == [0x6F06D74D] and six[0x6FBB8C04] == [0x6F06D8AF],
   "8c08/8c04 各恰 1 读点==E-0071 零写入定案（复核）")
ck(len(six[0x6FBB8A7C]) >= 4, "8a7c 引用≥4（E-0062 构造桩+插入链+析构族在案）")
ck(len(six[0x6FBB9094]) >= 2, "9094 引用≥2（E-0019 注册初始化/走查族读侧）")

# .data 边界：六址全部在零填充区？
for nm, sva, vsz, ra, rs in SECS:
    if nm == ".data":
        ck(sva - ib + rs <= 0xBB8A7C,
           ".data 文件后备止于 0x%x < 0xbb8a7c（六址全在加载器零填充区）" % (sva - ib + rs))

# ---------- 5. float 桩消费方（E-0071 未决③） ----------
r8c0 = scan_refs(0x6FBB8C00)
CONST1, CONST2 = 0x6F950D8C, 0x6FB59908
f1 = struct.unpack("<f", blob[va_off(CONST1):va_off(CONST1) + 4])[0]
f2 = struct.unpack("<f", blob[va_off(CONST2):va_off(CONST2) + 4])[0]
ck(len(r8c0) == 1, "0x6fbb8c00 引用恰 1 处=桩写点（无读方 → 死值）")
ck(abs(f1 - 1.0) < 1e-6 and abs(f2 - 6.2831855) < 1e-4,
   "float 桩常量 1.0f/2πf → [0x6fbb8c00]=1/(2π)=0.15915494f 弧度换算常量")

# ---------- 输出 ----------
L = []
W = L.append
W("# E-0075 运行时构造区对象普查：CRT 桩全景 + 构造族 + RTTI + E-0050 六 RVA 归类")
W("# probe_e0075_runtime_objects.py 确定性重生成（无时间戳；UTF-8/LF）")
W("# 身份：Game.dll sha256=%s" % GAME_SHA256)
W("# 输入：本地字节（零桥）；方法延续 E-0071/E-0052（桩解码/RTTI 正向链）")
W("")
W("# 断言：%d/%d 通过" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS)))
W("")
W("## 一、CRT 初始化桩全景（0x6f002700..0x6f002b00，%d 桩）" % len(stubs))
W("")
W("形状：`push 构造实参…; mov ecx,对象; call 构造器; push 析构handler; call 0x6f77121f(atexit)`。")
W("")
W("| 桩 | 对象 | 实参 | 构造器 | vtable/RTTI |")
W("|---|---|---|---|---|")
for base_va, ecxs, pushes, calls, vstores in stubs:
    ctors = [hex(c) for c in calls if c != ATEXIT]
    args = ",".join(hex(p) if isinstance(p, int) and p > 255 else str(p) for p in pushes[:-1])
    vt = " ".join("%s←%s" % (hex(t), rtti.get(t, ("", hex(v)))[1] if t in rtti else hex(v))
                  for t, v in vstores)
    W("| 0x%x | %s | %s | %s | %s |" %
      (base_va, ",".join(hex(e) for e in ecxs), args, ",".join(ctors), vt))
W("")
W("## 二、构造器分族")
W("")
W("- **FUN_6f04d0a0 桶夹紧哈希族**（E-0071 已解体）：实例 %s" %
  " ".join("%s(%s)" % (hex(o), hex(b)) for b, o in fams.get(0x6F04D0A0, [])))
W("- **FUN_6f061xxx 哈希族**（%d 员）：E-0062 的 FUN_6f061c30（0x6fbb8a7c 空表构造）同族；" % len(hash_ctor_ids))
for c in hash_ctor_ids:
    insts = fams[c]
    W("  - %s ← %s" % (hex(c), " ".join(hex(o) for _b, o in insts)))
W("- 其余：FUN_6f077a90（0x6fbb9050/9078 双对象）、FUN_6f08f770（0x6fbb9d4c）。")
W("")
W("## 三、E-0050 六 RVA 归类（E-0050 未决⑦ 收口）")
W("")
W("| RVA | 引用数 | 归类 |")
W("|---|---|---|")
CLASSIF = {
    0x6FBB8A7C: "对象基（处理器哈希表；构造桩 0x6f0027e0/FUN_6f061c30，插入链 E-0062）",
    0x6FBB8A98: "对象成员（+0x1c，E-0014/E-0050 读侧=分发器 0x6f0655b8；写侧=运行时插入）",
    0x6FBB8AA0: "对象成员（+0x24，读侧 0x6f0655a3；同族）",
    0x6FBB8C04: "**零填夹缝**（E-0071：接受位图，死代码）",
    0x6FBB8C08: "**零填夹缝**（E-0071：起点表两槽恒 0）",
    0x6FBB9094: "零填全局（帧型哈希表头；无绝对写入方，节点由 FUN_6f07f6a0 注册链写入——E-0019）",
}
for rva in (0x6FBB8A7C, 0x6FBB8A98, 0x6FBB8AA0, 0x6FBB8C04, 0x6FBB8C08, 0x6FBB9094):
    W("| 0x%x | %d | %s |" % (rva, len(six[rva]), CLASSIF[rva]))
W("")
W("六址全部位于 `.data` 文件后备（止 RVA 0x%x）之后的加载器零填充区——运行时区全部" % (0xBB8000,))
W("初值为零；对象状态仅经 CRT 桩构造器与注册链写入。")
W("")
W("## 四、float 桩死值（E-0071 未决③闭合）")
W("")
W("桩 0x6f002880：`[0x6fbb8c00] = [0x6f950d8c] / [0x6fb59908] = %.1ff / %.7ff(2π) = %.8ff(1/2π)`；" % (f1, f2, f1 / f2))
W("全 `.text` 绝对引用恰 1 处=写点自身 → **绝对寻址无读方**（值=1/2π 弧度换算常量；计算寻址读方未扫，存疑登记）。")
W("")
W("## 未决")
W("")
W("1. FUN_6f061xxx 哈希族逐体成员布局（桶/掩码偏移面）与 0x6fbb8a98/8aa0 的插入器身份")
W("   （E-0014 未决「处理器注册写侧」残余；沿 E-0062 的 0x6fbb8a7c 插入链同法可闭）。")
W("2. 0x6fbb8994/8a1c/8a44/89bc/89f4/8aa4/9cfc/9d24/9cd4/9cac/9d4c 等其余对象身份与消费面")
W("   （部分属 glue/网络域，非 FDF 链；按需再取）。")
W("3. FUN_6f077a90/FUN_6f08f770 两特殊构造器体。")
W("4. 0x6fbb8be8 四桩同形重复构造（同实参 0x100,0x20、同构造器 0x6f04d0a0，字节同形）——")
W("   疑模板/内联静态跨编译单元的初始化重复（链并地址、保留各 TU 桩），语义未证。")
L = [ln.rstrip() for ln in L]
OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
print("asserts %d/%d -> %s" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS), OUT))
print("stubs %d rtti %d hash-family %d" % (len(stubs), len(rtti), len(hash_ctor_ids)))
if not all(ok for ok, _ in ASSERTS):
    sys.exit(1)
