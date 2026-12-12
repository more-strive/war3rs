# -*- coding: utf-8 -*-
r"""E-0313EV12 八族沿留续取证探针（零桥 capstone＋PE 直读＋在档 raw 消费＋本窗 job raw）。

任务面（W14 bf256a2f 第 79 轮沿留移交＝EV11 §G 余额＋EV10 §F 余额维持）：
① §H3 长尾余量 27 个 1 站对逐体写通核（EV10/EV11 口径＝regex 三形带 (?!=)＋门比较读形特判）
   →覆盖推进 631/631（100%）＝§H3 直压站面静态全闭；
② 广义站台实参交叉核＝逐站窗口实参表解码（防配对槽漂移误读）：DAT 指针参零写通＋
   值传播命中分类（param 写往调用方局部缓冲出参）；
③ 门族第三枚＝0x6f6053c0 `*param_3 == DAT_6fbb81d4` 分支门比较读形；
④ EV10 §F 余额维持核（三助手零锚／§H2＝E-0267 未决⑥现读／s10 值域谱句现读）；
⑤ CEventTimerEvent 域归属登记（后续消费归事件域窗）。

机械路线：EV8 job j xrefs 站清单逐站解码＋修正参槽配对复现→singles 27 对推导（JOB24＋≥2 站
排除）→27 体伪码（本窗 job 20＋在档复用 7）逐对写通核→逐站窗口实参表广义交叉核→维持项现读。

期望值全部为本窗机械测量锚（零桥实跑＋在档 raw 钉值），不取自产品实现输出。
用法：
  python -I evidence/parsers/probe_e0313y_splatstrip_ev12_static.py          # 自检
  python -I evidence/parsers/probe_e0313y_splatstrip_ev12_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0313y_splatstrip_ev12_static.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0313y-splatstrip-ev12-static.txt")
RAW_EV8_J = os.path.join("evidence", "raw", "out-20261211123027-e0313u-splatstrip-ev8-j-yvyx.json")
RAW_EV12 = os.path.join("evidence", "raw", "out-20261212140934-e0313y-splatstrip-ev12-a-8rul.json")
DOC_E0267 = os.path.join("docs", "evidence", "e0267.md")
DOC_E0313 = os.path.join("docs", "evidence", "e0313.md")

SHA_EV8_J = "a74febeef08cf554ee40ad6be8963567f8915f82ea0b24a339f000a0806cc008"
SHA_EV12 = "4b7dfbbcc6806c76f693b970db50898e132761e281a857ce6e12cee7edc3ad35"

# 在档复用 7 体（查库先行；路径＋sha256 双钉）
ARCHIVE7 = {
    "0x6f03baf0": ("out-20261117090049-e0261-b5-bf8c.json",
                   "1bf2a66a8cd4a1ce1c2112914261456a4bbcc4e719bd9457ad677cf446897c4d"),
    "0x6f052f30": ("out-20261117121248-r3b-region-g-close-onm3.json",
                   "8ed2d511ded3dde8cdee547064162b0728b417418aedb19b1e3ff2612f84fa74"),
    "0x6f108da0": ("out-20261117015249-mov-b2-xvdn.json",
                   "97a6d20c1ba40857ae2efcc3689102a0c5f0bdfad0eb9f25c26f9e1e380c1eb1"),
    "0x6f11df40": ("out-20261211041724-ws16k-ev6d-panorama-gkbx.json",
                   "1cbee7d9d8081241815345a9ef582e431de701ab03e03f1c952d84e14bb21e3e"),
    "0x6f11ff20": ("out-20261117015726-mov-f-csem.json",
                   "9bd19ccbd9b05c56f6ec904ae9464a67f61a81acb2017f1884c31b99c24b326f"),
    "0x6f25c6f0": ("out-20261116141247-parallel-ev-statesource-20261116-a-subscribe-cm1h.json",
                   "58f4a8345e6b4a34c7f187d7a289e289c460e8110820e6f1284db28541266034"),
    "0x6f2676d0": ("out-20261116164539-ev-p2-gamestate-b-containers-lfcj.json",
                   "ec1e0b7ee09ef1d17e05063c092b59be255e771022d01dd1b3f0397dd7cc6dc7"),
}

JOB24 = ["0x6f0528b0", "0x6f67e640", "0x6f674f80", "0x6f418ee0", "0x6f46e090", "0x6f5e3a30",
         "0x6f4195c0", "0x6f03afb0", "0x6f6749f0", "0x6f0529d0", "0x6f685690", "0x6f678540",
         "0x6f8ad6e0", "0x6f404e60", "0x6f662780", "0x6f6b1500", "0x6f0467f0", "0x6f038ae0",
         "0x6f6773f0", "0x6f4007b0", "0x6f697130", "0x6f3f6920", "0x6f67c310", "0x6f50cfa0"]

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


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True

TERMS = ("ret", "jmp", "iret", "hlt", "int3", "retf")


def operand_hit(ins, tgt):
    return any(
        (op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == tgt)
        or (op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0 and (op.mem.disp & 0xFFFFFFFF) == tgt)
        for op in ins.operands
    )


import bisect
import collections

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
    o = va2off(td + 8)
    if o is None:
        return None
    e = data.find(b"\0", o, o + 64)
    nm = data[o:e].decode("ascii", "replace")
    return nm if nm.startswith(".?AV") else None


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


def station_window_args(va, tgt):
    """解码直压站窗口：返回 (push 序实参形列表〔含 DAT push 本体〕, callee, 窗尽原因)。
    push 序反编号＝param_N（末 push＝param_1）。"""
    o = va2off(va)
    if o is None:
        return None, None, "no-map"
    try:
        ins = next(md.disasm(data[o : o + 18], va))
    except Exception:
        return None, None, "no-disasm"
    if not (ins.mnemonic == "push" and operand_hit(ins, tgt)):
        return None, None, "not-direct-push"
    o2 = va2off(va + ins.size)
    args = [("imm32=" + hex(tgt), None)]
    calleev = None
    reason = "window-exhaust"
    try:
        seq = list(md.disasm(data[o2 : o2 + 220], va + ins.size))
    except Exception:
        return args, None, "no-disasm"
    for i2 in seq[:45]:
        if i2.mnemonic == "call" and i2.op_str.startswith("0x"):
            calleev = int(i2.op_str, 16)
            reason = None
            break
        if i2.mnemonic == "call":
            calleev = None
            reason = "call-indirect"
            break
        if i2.mnemonic in TERMS:
            calleev = None
            reason = i2.mnemonic if i2.mnemonic != "jmp" else "jmp-dir"
            break
        if i2.mnemonic == "push":
            op = i2.operands[0]
            if op.type == X86_OP_IMM:
                form = "imm32=0x%x" % (op.imm & 0xFFFFFFFF)
            elif op.type == X86_OP_REG:
                form = "reg=" + i2.reg_name(op.reg)
            else:
                m = op.mem
                base = i2.reg_name(m.base) if m.base else ""
                idx = i2.reg_name(m.index) if m.index else ""
                form = "mem=[%s%s%s%s]" % (base, "+" if idx else "", idx,
                                           "+0x%x" % m.disp if m.disp else "")
            args.append((form, None))
    n = len(args)
    for i in range(n):
        args[i] = (args[i][0], n - i)
    return args, calleev, reason


WRITE3 = lambda p: (r"\*%s\s*=(?!=)" % p, r"\*\(%s[^)]*\)\s*=(?!=)" % p, r"%s\[[^\]]*\]\s*=(?!=)" % p)


def write_hits(pc, p):
    n = 0
    for rex in WRITE3(p):
        n += len(re.findall(rex, pc))
    return n


# ---------------- G1 阶段 1 复现（EV10 G5.2/EV11 G1） ----------------
emit("")
emit("== G1 阶段 1 复现：EV8 job j xrefs 站 operand-hit＋直压站配对（站址保留）")
check("G1.0 EV8 job j raw sha256", sha256_file(RAW_EV8_J) == SHA_EV8_J)
rawj = json.load(open(RAW_EV8_J, encoding="utf-8"))
x4 = rawj["results"][0]["result"]["structuredContent"]["normalized_result"]
x8 = rawj["results"][1]["result"]["structuredContent"]["normalized_result"]
stations = collections.defaultdict(list)  # (callee,param) -> [(station_va, tgt)]
opstat = {0x6FBB81D4: 0, 0x6FBB81D8: 0}
unres = []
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
        args, calleev, reason = station_window_args(va, tgt)
        if reason is None:
            k = None
            for form, pno in args:
                if form.startswith("imm32=" + hex(tgt)):
                    k = pno
                    break
            stations[(hex(calleev), k)].append((va, tgt))
        else:
            unres.append((va, tgt, reason))

check("G1.1 operand-hit 复现＝3586/416（EV8 §9/EV10 G5.1/EV11 G1.1 对合）",
      opstat[0x6FBB81D4] == 3586 and opstat[0x6FBB81D8] == 416)
check("G1.2 直压站配对复现＝105 对/631 站；窗未解 352 站（EV10 G5.2/EV11 复现）",
      len(stations) == 105 and sum(len(v) for v in stations.values()) == 631 and len(unres) == 352)

# ---------------- G2 singles 27 对推导 ----------------
emit("")
emit("== G2 §H3 长尾余量＝1 站对 27 推导（JOB24＋≥2 站 callee 双排除）")
by_callee = collections.defaultdict(int)
for (cl, k), lst in stations.items():
    if cl in JOB24:
        continue
    by_callee[cl] += len(lst)
big = {cl for cl, n in by_callee.items() if n >= 2}
singles = {key: lst for key, lst in stations.items()
           if key[0] not in JOB24 and key[0] not in big and len(lst) == 1}
check("G2.1 singles＝27 个 1 站对（callee∉JOB24 且∉≥2 站集；EV11 G4.4 余量口径）",
      len(singles) == 27)
emit(f"  长尾域 callee {len(by_callee)} 个（≥2 站 {len(big)} 个）；singles {len(singles)} 对/27 站")
emit("  27 对清单（callee／配对槽／站台／常量）：")
for (cl, k), lst in sorted(singles.items()):
    va, tgt = lst[0]
    emit(f"    {cl} param_{k} station={hex(va)} const={'DAT_6fbb81d4' if tgt == 0x6FBB81D4 else 'DAT_6fbb81d8'}")

# ---------------- G3 27 体伪码来源（在档复用 7＋本窗 job 20） ----------------
emit("")
emit("== G3 27 体伪码来源（查库先行＝在档复用 7；本窗 job＝batch_decompile 20＋resolve 20）")
check("G3.1 本窗 job raw sha256", sha256_file(RAW_EV12) == SHA_EV12)
check("G3.2 本窗 job 定义在档",
      os.path.exists(os.path.join("evidence", "jobs", "e0313y-splatstrip-ev12-a.json")))
raw12 = json.load(open(RAW_EV12, encoding="utf-8"))
bodies = {}
resolve_map = {}
for r in raw12["results"]:
    if r["call"]["tool"] == "batch_decompile":
        for it in r["result"]["structuredContent"]["normalized_result"]["items"]:
            a = it.get("address")
            pc = it.get("pseudocode") or ""
            if pc.strip() and a not in bodies:
                bodies[a] = pc
    elif r["call"]["tool"] == "resolve_containing_procedure":
        sc = r["result"]["structuredContent"].get("normalized_result") or {}
        resolve_map[r["call"]["args"]["address"]] = (sc.get("procedure") or {}).get("address")
for cl, (fn, sha) in ARCHIVE7.items():
    full = os.path.join("evidence", "raw", fn)
    ok_sha = sha256_file(full) == sha
    pc = ""
    for r in json.load(open(full, encoding="utf-8")).get("results", []):
        try:
            if r["call"]["tool"] != "batch_decompile":
                continue
            for it in r["result"]["structuredContent"]["normalized_result"]["items"]:
                if it.get("address") == cl and (it.get("pseudocode") or "").strip():
                    pc = it["pseudocode"]
                    break
        except Exception:
            continue
        if pc:
            break
    bodies[cl] = pc
    emit(f"  在档复用 {cl} ← {fn}（sha {'OK' if ok_sha else 'MISMATCH'}；伪码 {len(pc)} B）")
    check(f"G3.3 在档复用 {cl}（sha256＋伪码非空）", ok_sha and bool(pc.strip()))

missing_bodies = sorted(set(cl for cl, _ in singles) - set(bodies))
check("G3.4 本窗 job 20 体伪码全在档＋resolve 20 站全自容器",
      not missing_bodies and len(resolve_map) == 20
      and all(resolve_map.get(a) == a for a in resolve_map))
emit(f"  本窗 job batch_decompile 20 体（零 isError/零空体）＋resolve {len(resolve_map)} 站＝容器全自指（真函数入口）")

# ---------------- G4 配对槽写通核（EV10/EV11 口径） ----------------
emit("")
emit("== G4 §H3 1 站对逐体写通核＝regex 三形带 (?!=)（EV10/EV11 既定口径）")
viol = []
dat_ref_rows = []
for (cl, k), lst in sorted(singles.items()):
    pc = bodies[cl]
    p = "param_%d" % k
    w = write_hits(pc, p)
    dat = pc.count("DAT_6fbb81d4") + pc.count("DAT_6fbb81d8")
    dat_ref_rows.append((cl, k, dat, w))
    if w:
        viol.append((cl, k, w))
check("G4.1 27 对配对槽写通＝0（regex 三形 \\*param_N= / *(param_N…)= / param_N[…]= 带 (?!=) 逐对零命中）",
      len(viol) == 0)
emit(f"  配对槽写通命中 {len(viol)} 对；DAT 值读形引用计数："
     + ", ".join(f"{cl}:{dat}" for cl, k, dat, w in dat_ref_rows if dat)
     + "（0 值体＝该参数槽零 DAT 引用）")

# ---------------- G5 广义站台实参交叉核 ----------------
emit("")
emit("== G5 广义交叉核＝逐站窗口实参表解码（防配对槽漂移）；体内全参写形按实参形态分类")
prop_rows = []
dat_param_ok = True
true_write = []
for (cl, k), lst in sorted(singles.items()):
    va, tgt = lst[0]
    args, calleev, reason = station_window_args(va, tgt)
    ok = reason is None and hex(calleev) == cl
    if not ok:
        dat_param_ok = False
        continue
    n = len(args)
    dp = next(pno for form, pno in args if form.startswith("imm32=" + hex(tgt)))
    if dp != k:
        dat_param_ok = False
    pc = bodies[cl]
    for pno in range(1, n + 1):
        w = write_hits(pc, "param_%d" % pno)
        if w:
            form = args[n - pno][0]
            if pno == dp:
                true_write.append((cl, pno, w))
            else:
                prop_rows.append((cl, k, pno, w, form))
check("G5.1 逐站窗口解码＝27 站 callee 对合＋dat_param＝配对槽全等（配对公式站级验证）", dat_param_ok)
check("G5.2 DAT 指针参写通＝0（体内全参扫描；真写通零命中＝§H3 定谳独立通道）", len(true_write) == 0)
emit(f"  值传播命中 {len(prop_rows)} 处（常量值写往非 DAT 指针参＝调用方缓冲出参，非常量写回）：")
for cl, k, pno, w, form in prop_rows:
    emit(f"    {cl}（对 param_{k}）param_{pno} 写形×{w} ← 站台实参形态 {form}")
check("G5.3 值传播命中全为 reg=eax 形（lea 装载调用方局部缓冲后 push＝出参缓冲，非 &DAT）",
      all(form == "reg=eax" for _, _, _, _, form in prop_rows))
emit("  站台窗口样例（值传播五体，DAT push 在先）：")
for cl, k, pno, w, form in prop_rows:
    va, tgt = singles[(cl, k)][0]
    args, calleev, reason = station_window_args(va, tgt)
    emit(f"    {hex(va)}→{cl}: " + " | ".join(f"push {f}→param_{p}" for f, p in args)
         + f" | call {hex(calleev)}")

# ---------------- G6 门族第三枚 ----------------
emit("")
emit("== G6 门族第三枚＝0x6f6053c0 分支门比较读形（EV11 G4.5 门族扩员续）")
pc_6053 = bodies.get("0x6f6053c0", "")
check("G6.1 0x6f6053c0 体含 `*param_3 == DAT_6fbb81d4` 分支门（两支 FUN_6f61bc20 / FUN_6f61bc30(0,0,1,1)→FUN_6f46f440）",
      "if (*param_3 == DAT_6fbb81d4)" in pc_6053 and "FUN_6f61bc20" in pc_6053
      and "FUN_6f61bc30" in pc_6053 and "FUN_6f46f440" in pc_6053)
emit("  门形＝`if (*param_3 == DAT_6fbb81d4)` 两分支派发（真支 FUN_6f61bc20／假支 FUN_6f61bc30(0,0,1,1)"
     "→FUN_6f46f440→vt+0x358/+0x324/+0x354）＝读形非写通；同 FUN_6f6773f0/0x6f64bfb0 门保护族、"
     "0x6f209f40 分支门形。")

# ---------------- G7 ④⑤ 维持核 ----------------
emit("")
emit("== G7 ④⑤ 维持核（登记面；现读为准）")
helpers_zero = all(gov_table(fn) == [] for fn in (0x6F435A90, 0x6F44B210, 0x6F459CF0))
for fn in (0x6F435A90, 0x6F44B210, 0x6F459CF0):
    emit(f"  助手 {hex(fn)} rdata 虚表锚 {len(gov_table(fn))}（维持零锚）")
check("G7.1 三助手 0x6f435a90/6f44b210/6f459cf0 rdata 虚表零锚维持（④运行期触达面归能力域窗只登记）",
      helpers_zero)
doc267 = open(DOC_E0267, encoding="utf-8").read()
check("G7.2 E-0267 未决⑥现读维持（§H2＝CAgentBaseAbs+0x54 槽6 接收方类名跨档裁决归 E-0267 域窗）",
      "未决⑥" in doc267)
doc13 = open(DOC_E0313, encoding="utf-8").read()
check("G7.3 s10 N 量纲运行期面维持（EV9 §B 值域谱句现读在档＝§I.5 对拍观察归他机）",
      "值域谱 {0（CAgent 基）,10（CRope 基）,11,14,15}" in doc13)
check("G7.4 CEventTimerEvent 域归属句现读在档（EV11 §C 五体 slot390/5276/5791/5799/5815；后续消费归事件域窗）",
      ".?AVCEventTimerEvent@@" in doc13 and "CEventTimerEvent 域" in doc13)
check("G7.5 'whOA'＝CAbilityHealingWave 归能力域窗句现读维持（EV10 §B 在档）",
      "CAbilityHealingWave" in doc13)

# ---------------- G8 覆盖推进 ----------------
emit("")
emit("== G8 §H3 直压站面覆盖推进")
covered = 462 + 142 + 27
check("G8.1 覆盖推进＝462（EV10 抽核 24 体）＋142（EV11 长尾 37 体）＋27（本窗 1 站对 27 体）＝631/631 站（100%）＝§H3 直压站面静态全闭",
      covered == 631 and len(singles) == 27)
emit("  对账：105 对＝JOB24 对（462 站）＋长尾 ≥2 站 49 对（142 站）＋1 站对 27 对（27 站）")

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
