#!/usr/bin/env python3
"""E-0052：帧工厂族两层体系定案——注册表工厂(IFDFile.cpp) × 断言簇包装(FrameDef.cpp)
的三层逐对映射（E-0050 未决 2 / E-0019 未决收口刀，零桥）。

输入全部在库，不投共享队列、不占 REA 会话：
  - evidence/raw/out-20261110095928-e50c-factories-e57j.json（E-0050 投递，34/34 工厂伪码）
  - evidence/summaries/e0015-frametype-registry.txt（E-0015 主表 33 型注册序）
  - evidence/summaries/e0015-framedef-handlers/（E-0016 断言簇 93 函数伪码全文）
  - evidence/summaries/e0002-rtti-all-classes.txt（E-0002 RTTI 普查，互证用）
  - testdata Game.dll（仅本地字节读取：构造函数前段的 vtable 立即数 → RTTI 链）

做法：
  1. e50c 34 伪码逐个提取：Ordinal_401(尺寸,"IFDFile.cpp",行) + 构造目标 + 字面判别实参；
     断言行序 0x155..0x1b5 与注册序同步步进 3（IFDFile.cpp 源序==表注册序）。
  2. 断言簇 93 体本地重推导分配包装（行/尺寸/构造）：E-0019 登记的 23 行逐行相等，
  另发现 2 行未登记同形真包装（行 72/99）→ 勘误 23→25。
  3. 25 个构造族入口（0x6f0a2xxx-0x6f0bbxxx，E-0051 刀面之外）本地字节扫描：
     前 0x100B 内全部 dword 对准 .rdata/.data 者作 vtable 候选，按
     dword(vt-4)→COL(sig==0)→COL+12→TypeDescriptor(+8 名字 .?A*) 正向链验证；
     名字与 E-0002 普查互证。**不解释函数体语义，只登记链验证过的事实。**

输出：evidence/summaries/e0052-factory-mapping.txt（确定性，无时间戳，UTF-8/LF）。
"""

import hashlib
import json
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe_e0046_boot_outer import decode_one46, Undecodable46  # noqa: E402
import parse_e0035_gamemain as base  # noqa: E402
import parse_e0034_war3load as o34  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
EVID = Path(__file__).resolve().parents[1]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = EVID / "summaries" / "e0052-factory-mapping.txt"

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
E50C = EVID / "raw" / "out-20261110095928-e50c-factories-e57j.json"
REGISTRY = EVID / "summaries" / "e0015-frametype-registry.txt"
CLUSTER_IDX = EVID / "summaries" / "e0015-framedef-handlers" / "decompile-index.json"
CLUSTER_ROOT = EVID / "summaries" / "e0015-framedef-handlers"
RTTI_CENSUS = EVID / "summaries" / "e0002-rtti-all-classes.txt"

DEFAULT_FACTORY = 0x6F073BC0          # E-0015 默认槽 0x6f956ff8
# E-0019 登记的 23 分配包装期望表（行:尺寸→构造；e0018-fdf-pipeline.txt §一）
EXPECT_WRAPPERS = [
    (48, 0x1E4, 0x6F0AAAC0), (51, 0x1DC, 0x6F0A4700), (57, 0x1EC, 0x6F0AC180),
    (63, 0x1FC, 0x6F0AAE90), (66, 0x180, 0x6F0A3C20), (69, 0x210, 0x6F0AB630),
    (75, 0x250, 0x6F0AC870), (78, 0x204, 0x6F0ACDF0), (81, 0x1C4, 0x6F0AA500),
    (84, 0x1B0, 0x6F0A2C20), (87, 0x1B4, 0x6F0A71B0), (93, 0x178, 0x6F0A3DE0),
    (102, 0x210, 0x6F0B2DC0), (105, 0x1F8, 0x6F0B37D0), (108, 0x224, 0x6F0B4350),
    (111, 0x234, 0x6F0B56E0), (114, 0x1FC, 0x6F0B24E0), (117, 0x8FC, 0x6F0B6A00),
    (121, 0x124, 0x6F0B8C00), (124, 0x15C, 0x6F0BA4D0), (127, 0x168, 0x6F0BB2A0),
    (130, 0x170, 0x6F0BBD20), (133, 0x138, 0x6F0BBFA0),
]

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


# ---------- PE 装载（rtti_vtable.py 同构，路径改本仓） ----------
blob = GAME.read_bytes()
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 基线")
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
ck([s[0] for s in SECS] == [".text", ".rdata", ".data", "_RDATA", ".rsrc", ".reloc"],
   "段表 6 段与 E-0028/E-0035/E-0050 口径一致")


def where(va):
    for name, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return name
    return None


def va_off(va):
    for name, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return ra + (va - sva)
    return None


def read(va, n):
    o = va_off(va)
    return blob[o:o + n] if o is not None else b""


def cstr(va, cap=200):
    o = va_off(va)
    if o is None:
        return None
    end = blob.find(b"\0", o, o + cap)
    return blob[o:end if end >= 0 else o + cap].decode("latin1", "replace")


# ---------- 1. 注册表主表（E-0015 摘要解析） ----------
registry = []  # (slot, name, factory_va)
for ln in REGISTRY.read_text(encoding="utf-8").splitlines():
    m = re.match(r"^(0x6f[0-9a-f]{6})\t(\S+)\s+(0x6f[0-9a-f]{6})\s*$", ln)
    if m:
        registry.append((len(registry), m.group(2), int(m.group(3), 16)))
ck(len(registry) == 33, "E-0015 主表解析 33 型（摘要表头「32 条」系旧口径，E-0030 已正 33）")
reg_by_factory = {f: (s, n) for s, n, f in registry}

# ---------- 2. e50c 34 工厂伪码提取 ----------
d = json.loads(E50C.read_text(encoding="utf-8"))
txt = d["results"][-1]["result"]["content"][0]["text"]
items = json.loads(txt)["normalized_result"]["items"]
ck(len(items) == 34 and all(i.get("status") == "ok" for i in items), "e50c 34/34 ok")

factories = {}  # va -> dict
for it in items:
    ps = it["pseudocode"] or ""
    va = int(it["address"], 16)
    m = re.search(r'Ordinal_401\((0x[0-9a-f]+|\d+),"([^"]+)",(0x[0-9a-f]+|\d+),', ps)
    alloc = None
    if m:
        size = int(m.group(1), 0)
        line = int(m.group(3), 0)
        alloc = (size, m.group(2), line)
    calls = []
    for cm in re.finditer(r'(FUN_[0-9a-f]+)\(([^)]*)\)', ps):
        tgt = int(cm.group(1)[4:], 16)
        if tgt != va:  # 自引用=SEH unwinder 形态，非调用
            calls.append((tgt, cm.group(2).strip()))
    factories[va] = {"pseudocode": ps, "alloc": alloc, "calls": calls}

ck(set(factories) == {f for _, _, f in registry} | {DEFAULT_FACTORY},
   "e50c 地址集 == 33 注册工厂 ∪ 默认工厂")

# IFDFile.cpp 行序 == 注册序（步进 3）
rows = []
for s, name, f in registry:
    fa = factories[f]
    rows.append((s, name, f, fa["alloc"], fa["calls"]))
lines_seq = [r[3][2] for r in rows if r[3]]
ck(all(r[3] and r[3][1] == "IFDFile.cpp" for r in rows),
   "33 型工厂分配断言全部落在 IFDFile.cpp")
ck(len(set(lines_seq)) == 33 and sorted(lines_seq) == list(range(0x155, 0x155 + 3 * 33, 3)),
   "IFDFile.cpp 行号集合=={0x155..0x1b5 步进 3} 恰 33 值（一型一行）")
inv = [(rows[i][1], rows[i][3][2], rows[i + 1][1], rows[i + 1][3][2])
       for i in range(len(rows) - 1) if rows[i][3][2] > rows[i + 1][3][2]]
# 注册序与源码行序的倒挂对（事实登记，非错误）
# 判别实参 == 注册槽位 id（类型 id 线索贯穿注册表→IFD 构造→INHERITS 分发表三表）
disc_ok = all(len(r[4]) == 1 and re.fullmatch(r"0x[0-9a-f]+|[0-9]+", r[4][0][1])
              and int(r[4][0][1], 0) == r[0] for r in rows)
ck(disc_ok, "33 工厂构造目标的字面实参逐一等于注册槽位 id（0..32）")

# 构造目标带分布（只登记事实不解码：0x6f08 带=E-0051 刀面，不越界）
ctor_targets = [c[0] for r in rows for c in r[4]]
ck(all(0x6F06F000 <= t < 0x6F08E670 for t in ctor_targets),
   "33 工厂构造目标全落 0x6f06f..0x6f08e670（IFD 构造带），无一落入断言簇 0x6f08e670-0x6f090e00")

# ---------- 3. 断言簇 93 体重推导 23 分配包装 ----------
idx = json.loads(CLUSTER_IDX.read_text(encoding="utf-8"))
ck(len(idx["functions"]) == 93, "断言簇 93 函数索引")
wrappers = []  # (addr, line, size, ctor)
for fe in idx["functions"]:
    body = (CLUSTER_ROOT / fe["relative_path"]).read_text(encoding="utf-8", errors="replace")
    m = re.search(r'Ordinal_401\((0x[0-9a-f]+|\d+),"FrameDef\.cpp",(0x[0-9a-f]+|\d+),', body)
    if not m:
        continue
    cm = re.search(r'(FUN_[0-9a-f]{8})\((?:[^)]*)\);', body[m.end():])
    wrappers.append((int(fe["address"], 16), int(m.group(2), 0), int(m.group(1), 0),
                     int(cm.group(1)[4:], 16) if cm else None))
wrappers.sort(key=lambda w: w[1])
got = [(w[1], w[2], w[3]) for w in wrappers]
ck(all(e in got for e in EXPECT_WRAPPERS),
   "E-0019 登记的 23 包装(行,尺寸,构造) 全部被重推导覆盖且逐行相等")
extras = [g for g in got if g not in EXPECT_WRAPPERS]
ck(extras == [(72, 0x1F4, 0x6F0B12E0), (99, 0x16C, 0x6F0ABDC0)],
   "恰 2 行为 E-0019 未登记的真分配包装（行 72/99，同形复核过）→ E-0019 计数勘误 23→25")
ck(len(wrappers) == 25, "断言簇重推导得 25 分配包装（E-0019 勘误后）")
ck(all(w[3] is not None for w in wrappers), "25 包装全部解析出构造目标")

# ---------- 4. 构造族入口本地 vtable→RTTI 正向链 ----------
def rtti_name_for_vtable(vt):
    """dword(vt-4)=COL → sig==0；COL+12=TD；TD+8 名字 .?A*。通过才返回名字。"""
    colp = struct.unpack("<I", read(vt - 4, 4))[0]
    if where(colp) not in (".rdata", ".data"):
        return None
    col = read(colp, 16)
    if len(col) < 16:
        return None
    sig, _off, _cd, ptd = struct.unpack("<IIII", col)
    if sig != 0 or where(ptd) not in (".rdata", ".data"):
        return None
    name = cstr(ptd + 8)
    if not name or not name.startswith(".?A"):
        return None
    return name


def vtables_in_ctor(va, span=0x100):
    """构造入口前 span 字节内全部 dword 作 vtable 候选，链验证收集。
    覆盖『基类构造后存派生 vtable』的多继承形态（顺序=字节序，首个=主基）。"""
    o = va_off(va)
    found = []
    if o is None:
        return found
    for q in range(o, min(o + span, len(blob) - 4)):
        val = struct.unpack_from("<I", blob, q)[0]
        if where(val) in (".rdata", ".data") and val % 4 == 0:
            nm = rtti_name_for_vtable(val)
            if nm:
                found.append((val, nm))
    # 去重保序
    seen, uniq = set(), []
    for v, n in found:
        if v not in seen:
            seen.add(v)
            uniq.append((v, n))
    return uniq


census = set(RTTI_CENSUS.read_text(encoding="utf-8").splitlines())
ctor_info = {}
for _addr, line, size, ctor in wrappers:
    info = vtables_in_ctor(ctor)
    ctor_info[ctor] = info
    ck(len(info) >= 1, "构造 0x%x（FrameDef.cpp:%d）链验证得 vtable" % (ctor, line))
    for _v, nm in info:
        ck(nm in census, "RTTI 名 %s 在 E-0002 普查命中" % nm)

# 构造入口 0x100B 线性解码健康检查（旁证，非结论依赖）：SSE 前缀族为已知边界，
# 记录不判失败；其余障碍才算失败。vtable 扫描不依赖解码。
health = []
for _addr, line, _size, ctor in wrappers:
    i0 = va_off(ctor)
    i, status = i0, "ok"
    try:
        while i - i0 < 0x100:
            va = ctor + (i - i0)
            n, mnem, _args = decode_one46(blob, i, va)
            i += n
            if mnem == "ret":
                break
    except (Undecodable46, base.Undecodable, o34.Undecodable) as e:
        va = ctor + (i - i0)
        op = blob[i]
        sse = op in (0xF3, 0x66, 0xF2) and blob[i + 1] == 0x0F
        status = "sse@+0x%x(op %02x %02x)" % (i - i0, op, blob[i + 1]) if sse \
            else "undecodable@+0x%x op %02x" % (i - i0, op)
        if not sse:
            ck(False, "构造 0x%x 遇非 SSE 解码障碍: %s" % (ctor, e))
    health.append((ctor, line, status))
ck(any(h[2] == "ok" for h in health), "健康检查非全障碍（解码器基本可用）")

# 25 包装首命中 vtable 的类名 ↔ 注册表类型名 命名层双射（Frame 后缀容忍）
def cls_to_type(nm):
    body = nm[len(".?AV"):-2]  # .?AVName@@ -> Name
    return body[1:] if body.startswith("C") else body  # 剥 C++ 类前缀 C

primary = {}
for _addr, line, size, ctor in wrappers:
    primary[line] = cls_to_type(ctor_info[ctor][0][1])
types = {n for _s, n, _f in registry}
pairs = []
for line, cls in sorted(primary.items()):
    lo = cls.lower()
    hit = next((t for t in types if lo == t.lower() or lo == t.lower() + "frame"), None)
    pairs.append((line, cls, hit))
matched = [t for _l, _c, t in pairs if t]
ck(len(matched) == 25 and len(set(matched)) == 25,
   "25 包装主 vtable 类名与注册表 25 型命名层一一对应（Frame 后缀容忍、无剩余无主类）")
unmatched_types = sorted(types - set(matched))
ck(unmatched_types == ["BASE", "CONTROL", "EDITBOX", "FRAME", "HIGHLIGHT",
                       "SIMPLEMESSAGEFRAME", "TEXT", "TEXTBUTTON"],
   "无包装对应的恰 8 型：BASE/CONTROL/EDITBOX/FRAME/HIGHLIGHT/SIMPLEMESSAGEFRAME/TEXT/TEXTBUTTON")

# ---------- 5. 输出 ----------
L = []
A = L.append
A("# E-0052 帧工厂族两层体系：注册表工厂 × 断言簇包装 × 构造族 RTTI 三层映射")
A("# probe_e0052_factory_mapping.py 确定性重生成（无时间戳；UTF-8/LF）")
A("# 身份：Game.dll sha256=%s" % hashlib.sha256(blob).hexdigest())
A("# 输入：e50c raw（34/34）+ E-0015 主表 + E-0016 断言簇 93 体 + E-0002 RTTI 普查；零桥")
A("")
A("# 断言：%d/%d 通过" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS)))
A("")
A("## 一、注册表工厂层（IFDFile.cpp；33 型注册序）")
A("")
A("形态：`Ordinal_401(size,\"IFDFile.cpp\",line,...)` 分配 → 调构造（Ghidra 丢 thiscall")
A("ECX 实参；括号内字面=可见判别实参）。行号集合=={0x155..0x1b5 步进 3} 恰 33 值")
A("（一型一行）；注册序与源码行序倒挂对（注册序在前者行号大于后者）：")
for a, la, b, lb in inv:
    A("  %s(%d) > %s(%d)" % (a, la, b, lb))
A("")
A("| 槽 | 类型 | 工厂 | IFD 尺寸 | IFDFile.cpp 行 | 构造目标(判别实参) |")
A("|---|---|---|---|---|---|")
for s, name, f, alloc, calls in rows:
    cs = "; ".join("FUN_%x(%s)" % (t, a) for t, a in calls) or "—"
    A("| %d | %s | 0x%x | 0x%x | %d | %s |" % (s, name, f, alloc[0], alloc[2], cs))
A("")
A("默认工厂 0x%x（默认槽 0x6f956ff8）伪码（e50c 原文转录）：" % DEFAULT_FACTORY)
A("")
for ln in factories[DEFAULT_FACTORY]["pseudocode"].splitlines():
    A("    " + ln)
A("")
A("## 二、断言簇分配包装层（FrameDef.cpp；重推导 25 个，E-0019 登记表勘误 23→25）")
A("")
A("E-0019「23 个分配包装」为少计：本刀在 E-0016 的 93 体语料重推导得 **25**，")
A("E-0019 表逐行被覆盖，另有两行同形真包装未登记——行 72（0x1f4→FUN_6f0b12e0）")
A("与行 99（0x16c→FUN_6f0abdc0，包装 0x6f08ef00，伪码逐行复核同形）。")
A("")
A("| 包装 | FrameDef.cpp 行 | 尺寸 | 构造目标 | 备注 |")
A("|---|---|---|---|---|")
E19 = {e[0] for e in EXPECT_WRAPPERS}
for addr, line, size, ctor in wrappers:
    note = "" if line in E19 else "**E-0019 勘误新增**"
    A("| 0x%x | %d | 0x%x | 0x%x | %s |" % (addr, line, size, ctor, note))
A("")
A("行号序列 48..133 步进 3 但有缺口（54/60/90 无分配体）——缺口行为非分配语句，未取证。")
A("")
A("## 三、构造族 → vtable → RTTI 类名（本地字节链验证，非语义解释）")
A("")
A("扫描构造入口前 0x100B 的 dword 候选，按 dword(vt-4)→COL(sig==0)→TD(+8 .?A*) 验证；")
A("多命中=多继承/多基构造形态，按字节序登记（首个=主基嫌疑，未证）。")
A("")
A("| 构造 | FrameDef.cpp 行 | 对象尺寸 | vtable | RTTI 类名 |")
A("|---|---|---|---|---|")
for addr, line, size, ctor in wrappers:
    for v, nm in ctor_info[ctor]:
        A("| 0x%x | %d | 0x%x | 0x%x | %s |" % (ctor, line, size, v, nm))
A("")
A("构造入口 0x100B 线性解码健康检查（旁证；E-0049 并集不含 SSE，f3/66/f2+0f 前缀族")
A("按已知边界记录不判失败）：")
for ctor, line, status in health:
    A("  0x%x（行 %d）: %s" % (ctor, line, status))
A("")
A("## 四、两层体系结论（仅登记可核事实）")
A("")
A("1. 注册表工厂层创建 **IFD（帧定义）对象**（IFDFile.cpp，尺寸 0x50-0x220），构造目标")
A("   在 0x6f06f-0x6f08e 带；断言簇包装层创建 **运行时帧对象**（FrameDef.cpp，尺寸")
A("   0x124-0x8fc），构造目标在 0x6f0a2-0x6f0bb 带——两层构造带不相交，e50c 伪码中")
A("   33 工厂无一调用 0x6f08e670-0x6f090e00 断言簇地址（可直接由本表核验）。")
A("2. 分配包装实为 **25 个**（E-0019 勘误 23→25，行 72/99 补登）。")
A("3. IFDFile.cpp 行号集合=={0x155..0x1b5 步进 3}（一型一行）；注册序与源码行序在")
A("   %d 处相邻倒挂（见一节），注册表不是按源码行序机械生成的。" % len(inv))
A("4. **类型 id 线索贯穿三表**：33 工厂传给 IFD 构造的字面实参逐一等于注册槽位 id")
A("   （0..32，断言核过）——注册表（E-0015 主表）、IFD 构造实参、INHERITS 施加")
A("   分发表（E-0026/E-0050 槽序=注册序）共用同一 id 空间。")
A("5. 默认工厂 0x6f073bc0：调 FUN_6f07f950/FUN_6f07f860(0x2c) 后比较 in_ECX==0x189——")
A("   0x189 正是 E-0015 终哨槽值；命中则把返回对象写 [param_2+0x28]，恒返 0xff。")
A("   （Ghidra 丢失寄存器实参，语义解释留未决；字节事实以伪码为准。）")
A("6. **25 包装主 vtable 类名 ↔ 注册表 25 型命名层一一对应**（剥 C 前缀 + Frame 后缀")
A("   容忍；类侧零剩余无主，型侧恰余 8 型）：")
A("")
A("| FrameDef.cpp 行 | RTTI 类 | 注册类型 | 对象尺寸 |")
A("|---|---|---|---|")
size_by_line = {line: size for _a, line, size, _c in wrappers}
for line, cls, hit in pairs:
    A("| %d | C%s | %s | 0x%x |" % (line, cls, hit, size_by_line[line]))
A("")
A("   无包装对应的 8 型：%s。" % ", ".join(unmatched_types))
A("   E-0019 未决「行 117 尺寸 0x8fc 离群对象身份」就此闭合：**CSimpleTop**。")
A("7. 构造前段次级 vtable 命中（内嵌成员对象，字节序非首命中）：CheckBox 行 57 含")
A("   CheckBoxChangeEvent+TRefCnt；行 75 含 ListBoxItemDoubleClick/SelectedEvent；")
A("   行 102 含 MenuSelectionChangedEvent；行 114 含 ListButtonValueChangedEvent。")
A("")
A("## 未决")
A("")
A("1. IFD 构造目标函数体（0x6f06f/0x6f08 带）语义——多址落 E-0051 刀面带内，让路不越界；")
A("   IFD 对象的 vtable/虚方法（疑含「按定义实例化运行时帧」的桥）未取证。")
A("2. 33 型（IFD 层）↔ 25 包装（运行时层）的类型对齐是**命名层双射**（第四节 6），")
A("   桥接调用链（IFD 虚方法→包装）未取证，不得据此宣称运行时创建路径闭合。")
A("3. 无包装 8 型（BASE/CONTROL/EDITBOX/FRAME/HIGHLIGHT/SIMPLEMESSAGEFRAME/TEXT/")
A("   TEXTBUTTON）的运行时对象创建路径未证——RTTI 普查在档的 CTextFrame/CEditBox/")
A("   CTextButtonFrame/CFrame/CSimpleMessageFrameLine 等类不在 25 包装构造目标内。")
A("4. 默认工厂 FUN_6f07f950/FUN_6f07f860 两助手体；0x189 比较的完整语义。")
A("5. FrameDef.cpp 行 54/60/90（步进缺口）所在语句非分配体，未取证。")
A("6. 每构造多 vtable 命中的存储偏移未提取；「首命中=主基」是登记假设未证。")
L = [ln.rstrip() for ln in L]
OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
print("asserts %d/%d -> %s" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS), OUT))
if not all(ok for ok, _ in ASSERTS):
    sys.exit(1)
