# -*- coding: utf-8 -*-
r"""E-0313EV11 八族沿留续取证探针（零桥 capstone＋PE 直读＋在档 raw 消费＋本窗 job raw）。

任务面（W13 5a83510d 第 77 轮沿留移交＝EV10 §F 原样，六项三择一落档）：
① §H3 长尾 callee 精化选批（631−462＝169 站未覆盖——≥2 站 callee 37 体逐体写通核）；
② 352 窗未解直压站全量分类（capstone 双阶：阶1 复现 EV10 G5.2；阶2 逐站首控制流形分类＋
   尾跳 9 站 resolve 对合）；③ 0x6f7c–0x7d·0x81 域类身份细裁＝CEventTimerEvent（COL/TD join
   零桥定谳）＋三松散站同字节副本尾跳形；④ 三助手维持登记；⑤ s10 N 量纲维持；
⑥ EV8 §I 余项维持核（§H2＝E-0267 未决⑥现读／§H4／§I.5／§I.6）。

机械路线：EV8 job j xrefs 站清单逐站解码＋修正参槽配对复现→352 站逐站首控制流分类→
尾跳站与目标 resolve 容器对合（本窗 job raw）→长尾 37 体伪码目标参写通判定（EV10 G5.4 同式）→
0x6f7c/7d/81 域 COL 锚索引→治理虚表判定→TD+8 类名 join。

期望值全部为本窗机械测量锚（零桥实跑），不取自产品实现输出。
用法：
  python -I evidence/parsers/probe_e0313x_splatstrip_ev11_static.py          # 自检
  python -I evidence/parsers/probe_e0313x_splatstrip_ev11_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0313x_splatstrip_ev11_static.py --check  # 校验盘面摘要字节一致
"""
import hashlib
import json
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
import capstone
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3 = os.path.join("testdata", "WarcraftIIIFrozenThrone", "War3.exe")
SUMMARY_REL = os.path.join("evidence", "summaries", "e0313x-splatstrip-ev11-static.txt")
RAW_EV8_J = os.path.join("evidence", "raw", "out-20261211123027-e0313u-splatstrip-ev8-j-yvyx.json")
RAW_EV10 = os.path.join("evidence", "raw", "out-20261212102819-e0313w-splatstrip-ev10-a-jnhc.json")
RAW_EV11 = os.path.join("evidence", "raw", "out-20261212122906-e0313x-splatstrip-ev11-a-awc3.json")
DOC_E0267 = os.path.join("docs", "evidence", "e0267.md")

SHA_EV11 = "8a91202005727d0077d066823361f3c7781f6d9c9ff57541e652446b736d0143"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


# ---------------- G0 identity ----------------
emit("== G0 身份")
sha_game = sha256_file(GAME)
sha_war3 = sha256_file(WAR3)
emit(f"Game.dll sha256={sha_game}")
emit(f"War3.exe sha256={sha_war3}")
check("G0.1 Game.dll 基线哈希", sha_game == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")
check("G0.2 War3.exe 基线哈希", sha_war3 == "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2")

data = open(GAME, "rb").read()
pe_off = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, pe_off + 6)[0]
opt_size = struct.unpack_from("<H", data, pe_off + 20)[0]
image_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
sec_off = pe_off + 24 + opt_size
sections = []
for i in range(nsec):
    o = sec_off + 40 * i
    name = data[o : o + 8].rstrip(b"\0").decode()
    vsz, va, rsz, roff = struct.unpack_from("<IIII", data, o + 8)
    sections.append((name, va, vsz, roff, rsz))


def va2off(va):
    rva = va - image_base
    for _, sva, vsz, roff, rsz in sections:
        if sva <= rva < sva + max(vsz, rsz):
            return roff + (rva - sva) if rva - sva < rsz else None
    return None


def cstr(va, maxn=80):
    o = va2off(va)
    if o is None:
        return None
    e = data.find(b"\0", o, o + maxn)
    return data[o:e].decode("ascii", "replace")


TVA, TVSZ, TROFF, TRSZ = [t for t in sections if t[0] == ".text"][0][1:]
code = data[TROFF : TROFF + TRSZ]
textva = image_base + TVA
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True
md2 = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

TERMS = ("ret", "jmp", "iret", "hlt", "int3", "retf")

_rd = [t for t in sections if t[0] == ".rdata"][0]
_blob = data[_rd[3] : _rd[3] + _rd[4]]
_rbase = image_base + _rd[1]
_rtop = _rbase + _rd[4]


def _col_name(col):
    if not (_rbase <= col < _rtop):
        return None
    co = col - _rbase
    if co + 0x10 > len(_blob):
        return None
    if struct.unpack_from("<I", _blob, co)[0] != 0:
        return None
    td = struct.unpack_from("<I", _blob, co + 0xC)[0]
    if not (0x6F000000 <= td < 0x6FC00000):
        return None
    nm = cstr(td + 8, 64)
    return nm if nm and nm.startswith(".?AV") else None


import bisect

VT_BASES = []
for _i in range(1, len(_blob) // 4):
    _q = _rbase + _i * 4
    _col = struct.unpack_from("<I", _blob, (_i - 1) * 4)[0]
    if not (_rbase <= _col < _rtop):
        continue
    _nm = _col_name(_col)
    if _nm:
        VT_BASES.append((_q, _nm))
VT_BASES.sort()
_VB = [b for b, _ in VT_BASES]


def gov_table(fn_addr):
    tb = struct.pack("<I", fn_addr)
    out = []
    p = _blob.find(tb)
    while p != -1:
        h = _rbase + p
        i = bisect.bisect_right(_VB, h) - 1
        if i >= 0:
            base, nm = VT_BASES[i]
            out.append((h, base, (h - base) // 4, nm))
        p = _blob.find(tb, p + 1)
    return out


def operand_hit(ins, tgt):
    return any(
        (op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == tgt)
        or (op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0 and (op.mem.disp & 0xFFFFFFFF) == tgt)
        for op in ins.operands
    )


import collections

# ---------------- G1 阶段 1 复现（EV10 G5.2） ----------------
emit("")
emit("== G1 阶段 1 复现：EV8 job j xrefs 站 operand-hit＋直压站配对")
rawj = json.load(open(RAW_EV8_J, encoding="utf-8"))
x4 = rawj["results"][0]["result"]["structuredContent"]["normalized_result"]
x8 = rawj["results"][1]["result"]["structuredContent"]["normalized_result"]
pairs = collections.Counter()
opstat = {0x6FBB81D4: 0, 0x6FBB81D8: 0}
push_total = 0
stations_unres = []
for idx, tgt in ((0, 0x6FBB81D4), (1, 0x6FBB81D8)):
    for s in (x4 if idx == 0 else x8):
        va = int(s, 16)
        o = va2off(va)
        if o is None:
            continue
        try:
            ins = next(md.disasm(data[o : o + 18], va))
        except Exception:
            continue
        if not operand_hit(ins, tgt):
            continue
        opstat[tgt] += 1
        if ins.mnemonic != "push":
            continue
        push_total += 1
        o2 = va2off(va + ins.size)
        calleev = None
        npush = 0
        reason = "window-exhaust"
        extra = None
        try:
            seq = list(md.disasm(data[o2 : o2 + 220], va + ins.size))
        except Exception:
            seq = []
            reason = "no-disasm"
        for i2 in seq[:45]:
            if i2.mnemonic == "call" and i2.op_str.startswith("0x"):
                calleev = int(i2.op_str, 16)
                reason = None
                break
            if i2.mnemonic == "call":
                calleev = None
                reason = "call-indirect"
                extra = i2.op_str
                break
            if i2.mnemonic in TERMS:
                calleev = None
                if i2.mnemonic == "jmp":
                    try:
                        t = int(i2.op_str, 16)
                        reason = "jmp-forward" if t > i2.address else "jmp-backward"
                        extra = t
                    except ValueError:
                        reason = "jmp-indirect"
                        extra = i2.op_str
                else:
                    reason = i2.mnemonic
                break
            if i2.mnemonic == "push":
                npush += 1
        if reason is None:
            pairs[(hex(calleev), npush + 1)] += 1
        else:
            stations_unres.append((va, tgt, reason, extra))

check("G1.1 operand-hit 复现＝3586/416（EV8 §9/EV10 G5.1 对合）",
      opstat[0x6FBB81D4] == 3586 and opstat[0x6FBB81D8] == 416)
check("G1.2 直压站→修正参槽配对复现＝105 对/631 站；窗未解 352 站（EV10 G5.2 复现）",
      len(pairs) == 105 and sum(pairs.values()) == 631 and len(stations_unres) == 352)
emit(f"  直压站 {push_total}；配对 {len(pairs)} 对覆盖 {sum(pairs.values())} 站；窗未解 {len(stations_unres)}")

# ---------------- G2 阶段 2：352 站全量分类 ----------------
emit("")
emit("== G2 阶段 2：352 窗未解站逐站首控制流分类（capstone 双阶）")
by_reason = collections.Counter(r for _, _, r, _ in stations_unres)
emit(f"  分类谱: {dict(by_reason)}")
check("G2.1 352 站全量分类＝间呼 343＋jmp 前向 8＋jmp 回边 1（零窗尽/零反汇编失败/零 jmp 间接）",
      by_reason.get("call-indirect") == 343 and by_reason.get("jmp-forward") == 8
      and by_reason.get("jmp-backward") == 1
      and by_reason.get("window-exhaust", 0) == 0 and by_reason.get("no-disasm", 0) == 0
      and by_reason.get("jmp-indirect", 0) == 0 and by_reason.get("ret", 0) == 0)
forms = collections.Counter(ex for _, _, r, ex in stations_unres if r == "call-indirect")
emit(f"  间呼 343 站形谱 {len(forms)} 形（前 8）: {[(k, v) for k, v in forms.most_common(8)]}")
check("G2.2 间呼 343 站全为 call [reg(±disp)] 形（32 形；零 call reg 寄存器直接形）",
      len(forms) == 32 and all(k.startswith("dword ptr [") for k in forms))
jmp_stations = [(va, ex, r) for va, _, r, ex in stations_unres if r in ("jmp-forward", "jmp-backward")]
jmp_targets = sorted(set(ex for _, ex, r in jmp_stations if r == "jmp-forward"))
emit(f"  尾跳候选站 {len(jmp_stations)}（前向 8＋回边 1）；前向唯一目标 {len(jmp_targets)}: {[hex(t) for t in jmp_targets]}")
check("G2.3 jmp 前向 8 站 6 唯一目标＋回边 1 站（站址钉；回边站 0x6f10cdd4→回跳目标 0x6f10cd83）",
      len(jmp_targets) == 6 and set(hex(va) for va, _, r in jmp_stations if r == "jmp-forward")
      == {"0x6f3ed250", "0x6f403b17", "0x6f41cd7d", "0x6f41cd82", "0x6f52f802", "0x6f5ab771",
          "0x6f8ade99", "0x6f8adea1"} and [hex(va) for va, _, r in jmp_stations if r == "jmp-backward"] == ["0x6f10cdd4"]
      and [hex(ex) for va, ex, r in jmp_stations if r == "jmp-backward"] == ["0x6f10cd83"])

# ---------------- G3 尾跳 9 站容器对合（本窗 job raw resolve） ----------------
emit("")
emit("== G3 尾跳 9 站＋6 目标 resolve 容器对合（本窗 job raw）")
raw11 = json.load(open(RAW_EV11, encoding="utf-8"))
resolve_map = {}
for r in raw11["results"]:
    if r["call"]["tool"] == "resolve_containing_procedure":
        sc = r["result"]["structuredContent"].get("normalized_result") or {}
        resolve_map[r["call"]["args"]["address"]] = (sc.get("procedure") or {}).get("address")
emit("  resolve 对合: " + json.dumps({k: resolve_map.get(k) for k in sorted(resolve_map)}))
pair_ok = True
for va, ex, r in jmp_stations:
    cs = resolve_map.get(hex(va))
    ct = resolve_map.get(hex(ex))
    ok = cs is not None and cs == ct
    emit(f"  站 {hex(va)}（{r}）→容器 {cs}；目标 {hex(ex)}→容器 {ct}；{'同体' if ok else '跨体'}")
    pair_ok = pair_ok and ok
check("G3.1 尾跳 9 站容器＝跳转目标容器（jmp 前向＝本体内前向分支站；jmp 回边＝本体内回边站）＝非跨体消费闭合",
      pair_ok)

# ---------------- G4 长尾批写通核（本窗 job raw 42 体伪码） ----------------
emit("")
emit("== G4 §H3 长尾 callee 逐体写通核（≥2 站 callee 37＋tail 目标 6－在档 1＝42 体）")
bodies = {}
for r in raw11["results"]:
    if r["call"]["tool"] == "batch_decompile":
        for it in r["result"]["structuredContent"]["normalized_result"]["items"]:
            bodies[it.get("address")] = it.get("pseudocode") or ""

# 在档复用：EV8 job g 0x6f6b1660（查库先行，零重复取证）
rawg = json.load(open(os.path.join("evidence", "raw", "out-20261211120650-e0313u-splatstrip-ev8-g-6ia6.json"), encoding="utf-8"))
for r in rawg["results"]:
    if r["call"]["tool"] == "batch_decompile":
        for it in r["result"]["structuredContent"]["normalized_result"]["items"]:
            if it.get("address") == "0x6f6b1660":
                bodies["0x6f6b1660"] = it.get("pseudocode") or ""

by_callee = {}
JOB24 = ["0x6f0528b0", "0x6f67e640", "0x6f674f80", "0x6f418ee0", "0x6f46e090", "0x6f5e3a30",
         "0x6f4195c0", "0x6f03afb0", "0x6f6749f0", "0x6f0529d0", "0x6f685690", "0x6f678540",
         "0x6f8ad6e0", "0x6f404e60", "0x6f662780", "0x6f6b1500", "0x6f0467f0", "0x6f038ae0",
         "0x6f6773f0", "0x6f4007b0", "0x6f697130", "0x6f3f6920", "0x6f67c310", "0x6f50cfa0"]
for (cl, k), n in pairs.items():
    if cl in JOB24:  # 长尾口径＝EV10 抽核集（JOB24）之外的对
        continue
    by_callee.setdefault(cl, []).append((k, n))
big = sorted(((cl, sum(n for _, n in v), v) for cl, v in by_callee.items() if sum(n for _, n in v) >= 2),
             key=lambda x: -x[1])
big_callees = [cl for cl, _, _ in big]
covered_big = sum(s for _, s, _ in big)
missing = [a for a in big_callees if a not in bodies or not bodies[a]]
emit(f"  长尾 callee ≥2 站 {len(big_callees)} 个覆盖 {covered_big} 站；伪码在档（本窗 42＋在档 0x6f6b1660）缺失={missing}")
check("G4.1 长尾 ≥2 站 callee 37 体＋tail 6 目标伪码全部在档", not missing)

viol = []
write_free = []
for cl, s, slots in big:
    pc = bodies.get(cl, "")
    for k, n in slots:
        p = "param_%d" % k
        # 写形三 regex 带 (?!=) 负向断言：排除 `==` 比较读形误报（EV10 G5.4 特判同坑的本窗记法精化）
        w = (len(re.findall(r"\*%s\s*=(?!=)" % p, pc))
             + len(re.findall(r"\*\(%s[^)]*\)\s*=(?!=)" % p, pc))
             + len(re.findall(r"%s\[[^\]]*\]\s*=(?!=)" % p, pc)))
        if w:
            viol.append((cl, k, n))
    if not any(cl == v[0] and k in [s2 for s2, _ in slots] for v in viol):
        write_free.append((cl, s))
emit(f"  长尾 37 体目标参写通命中 {len(viol)} 对: {[(c, 'param%d' % k, n) for c, k, n in viol]}")
emit(f"  长尾零写通 callee {len(write_free)} 个")
pc_1660 = bodies.get("0x6f6b1660", "")
w_1660 = (len(re.findall(r"\*param_2\s*=(?!=)", pc_1660)) + len(re.findall(r"\*\(param_2[^)]*\)\s*=(?!=)", pc_1660))
          + len(re.findall(r"param_2\[[^\]]*\]\s*=(?!=)", pc_1660)))
emit(f"  在档 0x6f6b1660 param_2 写通站 {w_1660}（EV8 §C：param_2＝缩放系数实参形）")
check("G4.2 长尾 37 体目标参写通＝0（逐体 param_N 写形三 regex〔(?!=) 修正〕零命中）", len(viol) == 0)
check("G4.3 在档 0x6f6b1660 param_2 写通＝0（查库复用 EV8 job g）", w_1660 == 0)

covered_new = covered_big
total_covered = 462 + covered_new
singles = {(cl, k): n for (cl, k), n in pairs.items() if cl not in JOB24 and cl not in big_callees}
emit(f"  §H3 覆盖推进：462（EV10 抽核 24 体）＋{covered_new}（本窗长尾 ≥2 站 callee 37 体＝142 站，含在档 0x6f6b1660 4 站）＝{total_covered}/631 站（{(100*total_covered//631)}%）；余量 {631-total_covered} 站＝{len(singles)} 个 1 站对沿留")
check("G4.4 覆盖推进＝604/631 站（95%）；余量 27 站＝27 个 1 站对沿留", total_covered == 604 and len(singles) == 27)

# 门比较体正面句（regex 修正前两处命中＝门比较读形误报的正面证据）
pc_209 = bodies.get("0x6f209f40", "")
pc_64b = bodies.get("0x6f64bfb0", "")
check("G4.5 门比较体两枚正面句在位（0x6f209f40 `*param_6 == DAT_6fbb81d4`／0x6f64bfb0 `*param_1 == DAT_6fbb81d4`→FUN_6f66e050 同 FUN_6f6773f0 门族）",
      "*param_6 == DAT_6fbb81d4" in pc_209 and "*param_1 == DAT_6fbb81d4" in pc_64b and "FUN_6f66e050" in pc_64b)
emit("  0x6f6773f0 同族门体＋2：*param_N == DAT_6fbb81d4→FUN_6f66e050+return（门保护早退）＝非写通，读形")
emit("  tail 6 目标＝本体内分支站（G3 同体定谳）；push 消费语义归站所属体自身＝无需跨体写通核")

# ---------------- G5 ③ 0x6f7c–0x7d·0x81 域类身份 ----------------
emit("")
emit("== G5 ③ 0x6f7c–0x7d·0x81 域类身份细裁（COL/TD join 零桥）")
DOM5 = [0x6F7C7010, 0x6F7D1740, 0x6F7D7780, 0x6F7D7960, 0x6F7D7AF0]
DOM5_EXPECT = [(0x6FA5DEF8, 390), (0x6FA62B50, 5276), (0x6FA6335C, 5791), (0x6FA6337C, 5799), (0x6FA633BC, 5815)]
ok5 = True
for fn, (vh, slot) in zip(DOM5, DOM5_EXPECT):
    g = gov_table(fn)
    hit = any(h == vh and s == slot and n == ".?AVCEventTimerEvent@@" for h, b, s, n in g)
    emit(f"  {hex(fn)} rdata 虚表锚 {[(hex(h), hex(b), s, n) for h, b, s, n in g]}")
    ok5 = ok5 and hit
check("G5.1 五体 0x6f7c7010/6f7d1740/6f7d7780/6f7d7960/6f7d7af0＝CEventTimerEvent 虚表 slot390/5276/5791/5799/5815（COL/TD join 定谳；域归属＝CEventTimerEvent 类）",
      ok5)
loose = [0x6F7C7437, 0x6F7D4D17, 0x6F816CD6]
loose_empty = all(gov_table(fn) == [] for fn in loose)
o1 = va2off(0x6F7C7437)
o2 = va2off(0x6F7D4D17)
same_bytes = data[o1 : o1 + 16] == data[o2 : o2 + 16]
emit(f"  松散站 head 0x6f7c7437={data[o1:o1+16].hex()}／0x6f7d4d17={data[o2:o2+16].hex()}；同字节副本={same_bytes}")
emit(f"  松散站 0x6f816cd6 head={data[va2off(0x6F816CD6):va2off(0x6F816CD6)+16].hex()}")
check("G5.2 三松散站 rdata 虚表零锚＋0x6f7c7437/0x6f7d4d17 同字节副本（8b 46 28 85 c0 74 08…ff e0 jmp eax 尾跳形）＝Ghidra 函数边界盲区登记",
      loose_empty and same_bytes and data[o1 : o1 + 15].hex() == "8b462885c074088bd78bce5f5effe0")

# ---------------- G6 ④⑤⑥ 维持核 ----------------
emit("")
emit("== G6 ④⑤⑥ 维持核（登记面；现读为准）")
doc267 = open(DOC_E0267, encoding="utf-8").read()
check("G6.1 E-0267 未决⑥现读维持（§H2＝CAgentBaseAbs+0x54 槽6 接收方类名跨档裁决归 E-0267 域窗）",
      "未决⑥" in doc267)
for fn in (0x6F435A90, 0x6F44B210, 0x6F459CF0):
    g = gov_table(fn)
    emit(f"  助手 {hex(fn)} rdata 虚表锚 {len(g)}（维持零锚）")
check("G6.2 三助手 0x6f435a90/6f44b210/6f459cf0 rdata 虚表零锚维持（④运行期触达面归能力域窗只登记）",
      all(gov_table(fn) == [] for fn in (0x6F435A90, 0x6F44B210, 0x6F459CF0)))
doc13 = open(os.path.join("docs", "evidence", "e0313.md"), encoding="utf-8").read()
check("G6.3 s10 N 量纲运行期面维持（EV9 §B 值域谱句现读在档＝§I.5 对拍观察归他机）",
      "值域谱 {0（CAgent 基）,10（CRope 基）,11,14,15}" in doc13)

# ---------------- G7 REA raw 身份 ----------------
emit("")
emit("== G7 REA raw 身份钉")
check("G7.1 本窗 job raw sha256", sha256_file(RAW_EV11) == SHA_EV11)
check("G7.2 本窗 job 定义在档", os.path.exists(os.path.join("evidence", "jobs", "e0313x-splatstrip-ev11-a.json")))

# ---------------- 汇总 ----------------
fails = [n for n, ok in CHECKS if not ok]
emit("")
emit(f"== 汇总：{len(CHECKS) - len(fails)}/{len(CHECKS)} PASS，{len(fails)} FAIL")
if fails:
    for n in fails:
        emit(f"  FAIL: {n}")
summary = "\n".join(EMIT_LINES) + "\n"

if "--write" in sys.argv:
    if fails:
        print(f"REFUSE --write: {len(fails)} FAIL")
        sys.exit(1)
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(summary)
    print(f"WRITE OK {SUMMARY_REL} bytes={len(summary.encode('utf-8'))} sha256={hashlib.sha256(summary.encode('utf-8')).hexdigest()}")
elif "--check" in sys.argv:
    disk = open(SUMMARY_REL, "rb").read().decode("utf-8")
    if disk == summary:
        print(f"CHECK OK sha256={hashlib.sha256(summary.encode('utf-8')).hexdigest()}")
    else:
        print("CHECK MISMATCH")
        sys.exit(1)
else:
    print(summary)
    sys.exit(1 if fails else 0)
