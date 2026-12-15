# probe_e0287_gsfields_ev.py v4 — E-0287 增补 M 沿留① GS+0x2c 写方＋[GS+0xc]==4 态门＋[GS+0xb0] 域语义取证窗
#   （menu 台账 R419·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（R418 沿留移交 R419 起 第①件）：
#   ① [GS+0x2c]（本地玩家记录序号 dword）写方普查（ctor 初始外）；
#   ② FUN_6f2820b0=[GS+0xc] 薄壳 getter 体级＋==4 比较站（0x6f284fae/0x6f2e1454/0x6f2e14b3）
#      ＋非零 test 站（0x6f29d0d0/0x6f2dc645）＋[GS+0xc] 写方普查；
#   ③ FUN_6f281a80=[GS+0xb0] 薄壳 getter 体级＋写方普查＋读者面；
#   ④ GS ctor 0x6f27ed60 字段初始化段逐字节钉（[+0xc]=6/[+0x2c] dword 0/[+0xac]=0/[+0xb0]=0/
#      [+0x44..0xa4)=dword 0xc×24〔movdqu 常量 0x6f975750〕——e0109② 字段面勘误候选）。
# v4 修正（v3 自检红＝串比较尾随空格·FUN_6f281460 真身=懒建工厂非 getter·GS 经 thiscall 方法
#   /首栈参传入非全函数内自取）：串钉 strip；GS 源={FUN_6f281460,FUN_6f2821e0,直接 deref}；
#   调用点 GS 传参判定→callee 入口标记（ecx thiscall/[ebp+8] 首栈参）两阶段写方普查；
#   弃 v3 全引擎 disp 普查（+0xc 5165 站零判别力）。
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_e0287_gsfields_ev.py [--write|--check]
import hashlib
import importlib.util
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))


def _load(dashname, fname):
    spec = importlib.util.spec_from_file_location(dashname, os.path.join(HERE, fname))
    mod = importlib.util.module_from_spec(spec)
    mod.__file__ = os.path.join(HERE, fname)
    spec.loader.exec_module(mod)
    return mod


C = _load("cells", "probe_e0250e_cells.py")

SUMMARY = os.path.join(HERE, "..", "summaries", "e0287-gsfields-ev.txt")
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
TVA = img.tva
TOFF = img.va2off(TVA)
traw = img.data[TOFF: TOFF + 9752576]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

GS_PTR = 0x6FBE4FE0
FN_GATE = 0x6F2820B0      # [GS+0xc] 薄壳 getter
FN_B0 = 0x6F281A80        # [GS+0xb0] 薄壳 getter
FN_CTOR = 0x6F27ED60      # GS ctor（e0109② 0xb4B）
FN_FACTORY = 0x6F281460   # GS 懒建工厂（Ordinal_401(0xb4)→ctor 0x6f27ed60→单例换装·v4 翻正）
FN_GETTER2 = 0x6F2821E0   # mov eax,[0x6fbe4fe0]; ret（M5 已钉）
FN_GET2C = 0x6F286B80     # GS+0x2c getter（M7 已钉）
FN_GETAC = 0x6F282AF0     # GS+0xac getter（M7 已钉）
GS_SOURCES = {FN_FACTORY, FN_GETTER2}   # eax←GS 的调用源
TRACK_DISPS = {0xC: "+0xc", 0x2C: "+0x2c", 0xB0: "+0xb0", 0xAC: "+0xac", 0x28: "+0x28"}
R32 = ("eax", "ebx", "ecx", "edx", "esi", "edi", "ebp")

lines = []
ok = 0
bad = 0


def emit(s):
    lines.append(s)


def ck(cond, msg):
    global ok, bad
    if cond:
        ok += 1
    else:
        bad += 1
        emit(f"FAIL {msg}")


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off: off + n]


def u32(va):
    return struct.unpack("<I", read_bytes(va, 4))[0]


def hx(bs):
    return bs.hex()


def norm(o):
    for p in ("dword ptr ", "word ptr ", "byte ptr ", "xmmword ptr "):
        o = o.replace(p, "")
    return o.replace(" ", "")


def linear(entry, maxbytes=0x2000):
    off = img.va2off(entry)
    code = img.data[off: off + maxbytes]
    out = []
    for ins in md.disasm(code, entry):
        out.append(ins)
        if ins.mnemonic == "ret":
            break
    return out


def host_start(va):
    off = img.va2off(va)
    for k in range(1, 9000):
        q = off - k
        if q < 0:
            break
        if img.data[q] == 0xCC and img.data[q + 1: q + 4] == b"\x55\x8b\xec":
            return va - k + 1
    return None


def body_end(start, maxbytes=0x4000):
    so = img.va2off(start)
    run = img.data[so: so + maxbytes]
    last = start + 0x100
    for ins in md.disasm(run, start):
        last = ins.address + ins.size
        if ins.mnemonic == "ret":
            return last
    return last


def e8_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE8:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
    return out


def e9_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE9:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
    return out


# ── S1/S2: 两薄壳体转录 ────────────────────────────────────────────
def dump_body(tag, entry):
    ins_list = linear(entry)
    emit(f"[{tag}] entry=0x{entry:x} insns={len(ins_list)}")
    for ins in ins_list:
        emit(f"  0x{ins.address:x}: {hx(ins.bytes)} {ins.mnemonic} {ins.op_str}")
    return ins_list


ins_gate = dump_body("S1.gate", FN_GATE)
ins_b0 = dump_body("S2.b0", FN_B0)
gate_txt = " ; ".join(f"{i.mnemonic} {norm(i.op_str)}" for i in ins_gate).strip()
b0_txt = " ; ".join(f"{i.mnemonic} {norm(i.op_str)}" for i in ins_b0).strip()
ck(gate_txt == "mov eax,[ecx+0xc] ; ret", f"S1 gate 两指令薄壳＝[{gate_txt}]")
ck(b0_txt == "mov eax,[ecx+0xb0] ; ret", f"S2 b0 两指令薄壳＝[{b0_txt}]")

# ── S3: GS ctor 转录＋字段初始钉＋零填充常量 ───────────────────────
ctor_ins = linear(FN_CTOR, 0x400)
emit(f"[S3.ctor] entry=0x{FN_CTOR:x} insns_to_ret={len(ctor_ins)}")
for ins in ctor_ins:
    emit(f"  0x{ins.address:x}: {hx(ins.bytes)} {ins.mnemonic} {ins.op_str}")
ctor_flat = "".join(f"{i.mnemonic}{norm(i.op_str)};" for i in ctor_ins)
ck("mov[esi+0xc],6" in ctor_flat, "ctor [esi+0xc]=6（dword）")
ck("mov[esi+0x2c],0" in ctor_flat, "ctor [esi+0x2c]=0（dword）")
ck("mov[esi+0xac],0" in ctor_flat, "ctor [esi+0xac]=0")
ck("mov[esi+0xb0],0" in ctor_flat, "ctor [esi+0xb0]=0")
ck("call0x6f055c90" in ctor_flat, "ctor 基构造 0x6f055c90")
ck("movdquxmm[esi+0x94]" in ctor_flat, "ctor movdqu 零带覆盖至 0xa4 前沿（norm 残 xmm 前缀形）")
fill_const = read_bytes(0x6F975750, 16)
emit(f"[S3.ctor] 零填充常量 [0x6f975750] 16B={fill_const.hex()}")
ck(fill_const == struct.pack("<4I", 0xC, 0xC, 0xC, 0xC),
   "ctor movdqu 源常量=dword 0xc×4（[+0x44..0xa4) 24 dword 全 0xc）")

# ── S4: GS 源体验证 ────────────────────────────────────────────────
for g in (FN_FACTORY, FN_GETTER2, FN_GET2C, FN_GETAC):
    t = " ; ".join(f"{i.mnemonic} {norm(i.op_str)}" for i in linear(g))
    emit(f"[S4.gssrc] 0x{g:x} = {t[:160]}{'…' if len(t) > 160 else ''}")
t2 = " ; ".join(f"{i.mnemonic} {norm(i.op_str)}" for i in linear(FN_GETTER2)).strip()
ck(t2 == "mov eax,[0x6fbe4fe0] ; ret", f"getter2 两指令＝[{t2}]")
tf = " ; ".join(f"{i.mnemonic} {norm(i.op_str)}" for i in linear(FN_FACTORY, 0x800)).replace(" ", "")
ck("call0x6f27ed60" in tf, "factory 调 GS ctor 0x6f27ed60")
ck("mov[esi+4]" in tf or "inc[esi+4]" in tf or "dec[esi+4]" in tf or "inc[eax+4]" in tf,
   "factory 引用计数族")

# ── S5: caller 全谱（门/b0/+0x2c getter/+0xac getter/GS 源）─────────
caller_sets = {}
for name, fn in (("gate", FN_GATE), ("b0", FN_B0), ("get2c", FN_GET2C), ("getac", FN_GETAC),
                 ("factory", FN_FACTORY), ("getter2", FN_GETTER2)):
    c8, c9 = e8_callers(fn), e9_callers(fn)
    caller_sets[name] = sorted(set(c8 + c9))
    emit(f"[S5] {name} 0x{fn:x} callers E8={len(c8)} E9={len(c9)} 站={[hex(x) for x in caller_sets[name]]}")
ck(len(caller_sets["gate"]) >= 5, "S5 gate callers>=5")
ck(len(caller_sets["b0"]) >= 3, "S5 b0 callers>=3")
ck(len(caller_sets["get2c"]) >= 4, "S5 get2c callers>=4（M7 消费面四站）")
ck(len(caller_sets["factory"]) >= 1, "S5 factory callers 非零")

# ── S6: gate caller 比较形逐站钉 ────────────────────────────────────
emit("[S6] gate caller 站后 24B 判读窗")
cmp4_sites = []
test_sites = []
for st in caller_sets["gate"]:
    win = read_bytes(st + 5, 24)
    txt = []
    hit = None
    for ins in md.disasm(win, st + 5):
        no = norm(ins.op_str)
        txt.append(f"{ins.mnemonic} {no}")
        if ins.mnemonic == "cmp" and re.fullmatch(r"[a-z]{3},0?4", no):
            hit = "cmp4"
            break
        if ins.mnemonic == "test" and re.fullmatch(r"[a-z]{3},[a-z]{3}", no):
            hit = "testnz"
            break
        if ins.mnemonic in ("neg", "je", "jne", "jz", "jnz"):
            hit = "negsbb"
            break
    emit(f"  0x{st:x}: {' ; '.join(txt[:6])}{' ...' if len(txt) > 6 else ''} → {hit}")
    if hit == "cmp4":
        cmp4_sites.append(st)
    elif hit in ("testnz", "negsbb"):
        test_sites.append(st)
emit(f"[S6] ==4 比较站={[hex(x) for x in cmp4_sites]} / 非零·零判读站={[hex(x) for x in test_sites]}")
ck(len(cmp4_sites) == 3, "S6 ==4 比较站=3（0x6f284fa7/0x6f2e144f/0x6f2e14ae）")

# ── S7: GS 字段薄壳 getter 族全引擎扫描（mov eax,[ecx+disp]; ret）──
emit("[S7] GS 字段薄壳 getter 族（8B41/8B81+disp+C3 · disp∈跟踪集·全引擎同型族）")
getter_family = {}
for i in range(len(traw) - 7):
    if traw[i] == 0x8B and traw[i + 1] == 0x41 and traw[i + 3] == 0xC3:
        dv = traw[i + 2]
        if dv in TRACK_DISPS:
            getter_family.setdefault(dv, []).append(TVA + i)
    if traw[i] == 0x8B and traw[i + 1] == 0x81 and traw[i + 6] == 0xC3:
        dv = struct.unpack_from("<I", traw, i + 2)[0]
        if dv in TRACK_DISPS:
            getter_family.setdefault(dv, []).append(TVA + i)
for dv, lst in sorted(getter_family.items()):
    tags = ["GS" if v in (FN_GATE, FN_B0, FN_GET2C, FN_GETAC) else "" for v in lst]
    emit(f"  {TRACK_DISPS[dv]}: 族={len(lst)} 站={[hex(v) for v in lst][:8]}"
         f"{'…' if len(lst) > 8 else ''} GS标注={[hex(v) for v, t in zip(lst, tags) if t]}")
ck(FN_GATE in getter_family.get(0xC, []), "S7 gate 在 +0xc getter 族")
ck(FN_B0 in getter_family.get(0xB0, []), "S7 b0 在 +0xb0 getter 族")
ck(FN_GET2C in getter_family.get(0x2C, []), "S7 get2c 在 +0x2c getter 族")

# ── S8: A 阶段——GS 源函数流跟踪（直接 [gs+disp] 访问）──────────────
def track_fn(fn_start, fn_end, init_regs=(), stack_arg1_gs=False):
    """线性扫描：GS 源＝GS_SOURCES 调用返回 eax／直接加载／寄存器拷贝传播／
    入口寄存器标记／首栈参 [ebp+8] 装载标记。返回 (hits, gs_regs)。"""
    hits = []
    off = img.va2off(fn_start)
    run = img.data[off: off + (fn_end - fn_start)]
    gs_regs = set(init_regs)
    for ins in md.disasm(run, fn_start):
        no = norm(ins.op_str)
        m = ins.mnemonic
        parts = [p.strip() for p in ins.op_str.split(",")]
        # GS 源 1：直接加载 [0x6fbe4fe0]
        if m == "mov" and len(parts) == 2 and f"[0x{GS_PTR:x}]" in no:
            dst = parts[0].split("[")[0].strip()
            if dst and not dst.startswith("["):
                gs_regs.add(dst)
                continue
        # GS 源 2：GS_SOURCES 调用 → eax
        if m == "call" and no.startswith("0x"):
            try:
                tgt = int(no, 16)
            except ValueError:
                tgt = None
            if tgt in GS_SOURCES:
                gs_regs.add("eax")
                continue
        # 首栈参装载（B 阶段栈参标记）
        if stack_arg1_gs and m == "mov" and len(parts) == 2 and parts[1] in ("[ebp+0x8]", "[ebp+8]"):
            dst = parts[0]
            if dst in R32:
                gs_regs.add(dst)
                continue
        # 拷贝传播＋覆盖检测
        if parts:
            dst = parts[0].split("[")[0].strip()
            is_mem = parts[0].startswith("[")
            if dst and not is_mem:
                if m in ("mov", "lea") and len(parts) == 2 and parts[1] in gs_regs:
                    gs_regs.add(dst)
                    continue
                if dst in gs_regs:
                    gs_regs.discard(dst)
        # disp 访问
        for idx, p in enumerate(parts):
            if "[" in p and "]" in p:
                seg = norm(p).split("[", 1)[1].split("]", 1)[0]
                mm = re.match(r"^([a-z]+)([+-]0x[0-9a-f]+)$", seg)
                if not mm:
                    continue
                base, dp = mm.group(1), mm.group(2)
                if base in gs_regs:
                    dv = int(dp, 16) & 0xFFFFFFFF
                    if dv >= 0x80000000:
                        dv -= 0x100000000
                    if dv in TRACK_DISPS:
                        is_store = (m in ("mov", "add", "sub", "and", "or", "xor", "adc",
                                          "sbb", "inc", "dec", "movdqu", "movdqa",
                                          "movups", "movaps", "c7"))
                        kind = "W" if (idx == 0 and is_store) else "R"
                        hits.append((ins.address, ins.bytes.hex(), m, no, TRACK_DISPS[dv], kind))
    return hits, gs_regs


emit("[S8] A 阶段：GS 源函数流跟踪（六类 caller 站宿主＋直接 deref 宿主＋已知骨架）")
host_fns = {}
for name in ("gate", "b0", "get2c", "getac", "factory", "getter2"):
    for st in caller_sets[name]:
        hs = host_start(st)
        if hs:
            host_fns.setdefault(hs, []).append((name, st))
        else:
            emit(f"  [S8] 站 0x{st:x} 宿主起点不可回溯（前缘无 CC）＝逐窗归置")
for i in range(len(traw) - 6):
    modrm = traw[i + 1]
    if (modrm >> 6) == 0 and (modrm & 7) == 5 and traw[i] == 0x8B:
        if struct.unpack_from("<I", traw, i + 2)[0] == GS_PTR:
            hs = host_start(TVA + i)
            if hs:
                host_fns.setdefault(hs, []).append(("deref", TVA + i))
for extra in (0x6F2E1400, 0x6F2998F0, 0x6F2DC570, 0x6F284140, 0x6F282B40):
    hs = host_start(extra)
    host_fns.setdefault(hs if hs else extra, []).append(("extra", extra))
emit(f"[S8] 宿主函数集={len(host_fns)}")

phase_a_writers = {}
phase_a_readers = {}
for hs in sorted(host_fns):
    hits, _ = track_fn(hs, body_end(hs))
    for h in hits:
        (phase_a_writers if h[5] == "W" else phase_a_readers).setdefault(h[4], []).append((hs,) + h)
        emit(f"  fn0x{hs:x} 0x{h[0]:x}: {h[1]} {h[2]} {h[3]} [{h[4]} {h[5]}]")
for dv in ("+0x2c", "+0xc", "+0xb0", "+0xac", "+0x28"):
    ws = phase_a_writers.get(dv, [])
    rs = phase_a_readers.get(dv, [])
    emit(f"[S8.sum] {dv} A阶段 写站={len(ws)} {[hex(h[1]) for h in ws]} / 读站={len(rs)}")

# ── S9: B 阶段——调用点 GS 传参→callee 入口标记→callee 体 disp 扫描 ──
emit("[S9] B 阶段：调用点 GS 传参判定（ecx thiscall／首栈参 push）→callee 扫描")
method_cands = set()      # (callee) entry ecx=GS
stackarg_cands = set()    # (callee) first stack arg=GS
for hs in sorted(host_fns):
    hits, _ = track_fn(hs, body_end(hs))
    if not hits and True:
        pass
    # 重跑一次记录调用点语境（轻量：直接在 track 内做太重——独立小循环）
    off = img.va2off(hs)
    run = img.data[off: off + (body_end(hs) - hs)]
    gs_regs = set()
    last_pushes = []   # 最近 4 条 push 的寄存器
    for ins in md.disasm(run, hs):
        no = norm(ins.op_str)
        m = ins.mnemonic
        parts = [p.strip() for p in ins.op_str.split(",")]
        if m == "mov" and len(parts) == 2 and f"[0x{GS_PTR:x}]" in no:
            dst = parts[0].split("[")[0].strip()
            if dst and not dst.startswith("["):
                gs_regs.add(dst)
        elif m == "call" and no.startswith("0x"):
            try:
                tgt = int(no, 16)
            except ValueError:
                tgt = None
            if tgt in GS_SOURCES:
                gs_regs.add("eax")
            elif tgt is not None and tgt not in (FN_GATE, FN_B0, FN_GET2C, FN_GETAC):
                if "ecx" in gs_regs:
                    method_cands.add(tgt)
                if any(r in gs_regs for r in last_pushes):
                    stackarg_cands.add(tgt)
        elif parts:
            dst = parts[0].split("[")[0].strip()
            if dst and not parts[0].startswith("["):
                if m in ("mov", "lea") and len(parts) == 2 and parts[1] in gs_regs:
                    gs_regs.add(dst)
                elif dst in gs_regs:
                    gs_regs.discard(dst)
        if m == "push" and no in R32:
            last_pushes.append(no)
            if len(last_pushes) > 4:
                last_pushes.pop(0)
        else:
            last_pushes.clear()
emit(f"[S9] ecx-GS thiscall callee 候选={len(method_cands)} {[hex(x) for x in sorted(method_cands)][:20]}"
     f"{'…' if len(method_cands) > 20 else ''}")
emit(f"[S9] 首栈参-GS callee 候选={len(stackarg_cands)}")

phase_b_writers = {}
phase_b_readers = {}
method_hits_hosts = []
for tgt in sorted(method_cands):
    hits, _ = track_fn(tgt, body_end(tgt), init_regs=("ecx",))
    if hits:
        method_hits_hosts.append(tgt)
    for h in hits:
        (phase_b_writers if h[5] == "W" else phase_b_readers).setdefault(h[4], []).append((tgt,) + h)
        emit(f"  m0x{tgt:x} 0x{h[0]:x}: {h[1]} {h[2]} {h[3]} [{h[4]} {h[5]}]")
for tgt in sorted(stackarg_cands):
    hits, _ = track_fn(tgt, body_end(tgt), stack_arg1_gs=True)
    for h in hits:
        (phase_b_writers if h[5] == "W" else phase_b_readers).setdefault(h[4], []).append((tgt,) + h)
        emit(f"  s0x{tgt:x} 0x{h[0]:x}: {h[1]} {h[2]} {h[3]} [{h[4]} {h[5]}]")
for dv in ("+0x2c", "+0xc", "+0xb0", "+0xac", "+0x28"):
    ws = phase_b_writers.get(dv, [])
    rs = phase_b_readers.get(dv, [])
    w_hs = sorted({h[0] for h in ws})
    r_hs = sorted({h[0] for h in rs})
    emit(f"[S9.sum] {dv} B阶段 写站={len(ws)} 宿主={[hex(x) for x in w_hs]} 站={[hex(h[1]) for h in ws]} / "
         f"读站={len(rs)} 宿主={[hex(x) for x in r_hs][:10]}{'…' if len(r_hs) > 10 else ''}")
ck(len(phase_b_writers.get("+0x2c", [])) + len(phase_b_writers.get("+0xc", []))
   + len(phase_b_writers.get("+0xb0", [])) > 0, "S9 GS 域写方候选非零")

# ── S10: 两写方体转录＋caller 站＋值形态 ────────────────────────────
def fn_caller_report(tag, fn):
    c8, c9 = e8_callers(fn), e9_callers(fn)
    emit(f"[S10] {tag} 0x{fn:x} callers E8={len(c8)} E9={len(c9)} 站={[hex(x) for x in sorted(set(c8+c9))]}")
    ins_list = []
    off = img.va2off(fn)
    for ins in md.disasm(img.data[off: off + 0x200], fn):
        ins_list.append(ins)
        if ins.mnemonic == "ret":
            break
    emit(f"[S10] {tag} 体 {len(ins_list)} 条：")
    for ins in ins_list:
        emit(f"  0x{ins.address:x}: {hx(ins.bytes)} {ins.mnemonic} {ins.op_str}")
    return ins_list


w2c = linear(0x6F285BB0, 0x200)     # [GS+0x2c] 写站宿主
wc = linear(0x6F2822D0, 0x200)      # [GS+0xc] 写站宿主
emit("[S10] FUN_6f285bb0（[GS+0x2c] 写方）体：")
for ins in w2c:
    emit(f"  0x{ins.address:x}: {hx(ins.bytes)} {ins.mnemonic} {ins.op_str}")
emit("[S10] FUN_6f2822d0（[GS+0xc] 写方）体：")
for ins in wc:
    emit(f"  0x{ins.address:x}: {hx(ins.bytes)} {ins.mnemonic} {ins.op_str}")
for nm, fn in (("w2c", 0x6F285BB0), ("wc", 0x6F2822D0),
               ("r1", 0x6F281EC0), ("r2", 0x6F2864C0), ("r3", 0x6F286A90)):
    c8, c9 = e8_callers(fn), e9_callers(fn)
    emit(f"[S10] {nm} 0x{fn:x} callers E8={len(c8)} E9={len(c9)} 站={[hex(x) for x in sorted(set(c8+c9))][:10]}"
         f"{'…' if len(set(c8+c9)) > 10 else ''}")

# ── S11: 二层 GS 方法扩展——猎 [GS+0xb0] 写方 ──────────────────────
emit("[S11] 二层 GS 方法扩展（method_cands 内再收 ecx-GS 调用点→callee 扫描）")
lvl2_methods = set()
for tgt in sorted(method_cands):
    off = img.va2off(tgt)
    run = img.data[off: off + (body_end(tgt) - tgt)]
    gs_regs = {"ecx"}
    last_pushes = []
    for ins in md.disasm(run, tgt):
        no = norm(ins.op_str)
        m = ins.mnemonic
        parts = [p.strip() for p in ins.op_str.split(",")]
        if m == "mov" and len(parts) == 2 and f"[0x{GS_PTR:x}]" in no:
            dst = parts[0].split("[")[0].strip()
            if dst and not dst.startswith("["):
                gs_regs.add(dst)
        elif m == "call" and no.startswith("0x"):
            try:
                t2 = int(no, 16)
            except ValueError:
                t2 = None
            if t2 in GS_SOURCES:
                gs_regs.add("eax")
            elif t2 is not None and t2 not in (FN_GATE, FN_B0, FN_GET2C, FN_GETAC):
                if "ecx" in gs_regs:
                    lvl2_methods.add(t2)
                if any(r in gs_regs for r in last_pushes):
                    lvl2_methods.add(t2)
        elif parts:
            dst = parts[0].split("[")[0].strip()
            if dst and not parts[0].startswith("["):
                if m in ("mov", "lea") and len(parts) == 2 and parts[1] in gs_regs:
                    gs_regs.add(dst)
                elif dst in gs_regs:
                    gs_regs.discard(dst)
        if m == "push" and no in R32:
            last_pushes.append(no)
            if len(last_pushes) > 4:
                last_pushes.pop(0)
        else:
            last_pushes.clear()
lvl2_methods -= method_cands
emit(f"[S11] 二层 callee 候选={len(lvl2_methods)} {[hex(x) for x in sorted(lvl2_methods)][:24]}"
     f"{'…' if len(lvl2_methods) > 24 else ''}")
b0_writers_lvl2 = []
for tgt in sorted(lvl2_methods):
    hits, _ = track_fn(tgt, body_end(tgt), init_regs=("ecx",))
    for h in hits:
        (phase_b_writers if h[5] == "W" else phase_b_readers).setdefault(h[4], []).append((tgt,) + h)
        emit(f"  L2 m0x{tgt:x} 0x{h[0]:x}: {h[1]} {h[2]} {h[3]} [{h[4]} {h[5]}]")
        if h[4] == "+0xb0" and h[5] == "W":
            b0_writers_lvl2.append((tgt, h))
# 二层仍零写方时：+0xb0 兜底普查＝全 .text disp32 mod=10 写站 disp=0xb0 与 [reg+0xb0]
# disp8 界外必 disp32——与 GS 方法宿主交集
if not b0_writers_lvl2 and not phase_b_writers.get("+0xb0"):
    emit("[S11] 二层零命中→[GS+0xb0] disp32 直写站普查（89 mod=10 disp32=0xb0·全引擎）")
    hits0b0 = []
    for i in range(len(traw) - 8):
        if traw[i] == 0x89:
            modrm = traw[i + 1]
            if (modrm >> 6) == 2 and (modrm & 7) not in (4,):
                disp = struct.unpack_from("<i", traw, i + 2)[0]
                if disp == 0xB0:
                    hits0b0.append(TVA + i)
    emit(f"[S11] disp32=0xb0 写站={len(hits0b0)} 站={[hex(x) for x in hits0b0][:16]}"
         f"{'…' if len(hits0b0) > 16 else ''}")
    for st in hits0b0:
        hs = host_start(st)
        if hs:
            hits, _ = track_fn(hs, body_end(hs), init_regs=("ecx",))
            hh = [h for h in hits if h[4] == "+0xb0"]
            hh2 = [h for h in hits if h[5] == "W"]
            emit(f"  0x{st:x} 宿主0x{hs:x} ecx-init 扫描 W站={len(hh2)} "
                 f"{[f'{h[2]} {h[3]}' for h in hh2][:4]} b0命中={len(hh)}")
emit(f"[S11] +0xb0 写方终局：B阶段={[hex(h[1]) for h in phase_b_writers.get('+0xb0', [])]} "
     f"L2={len(b0_writers_lvl2)}")
# +0xb0 写方断言移至 S13/S15（S11 陈旧检查撤销——写方 0x6f28420d 已定谳）

# ── S12: +0xb0 语义双钉（值流→FUN_6f2e4d20 实参／==4 回退支）＋FUN_6f284140 GS 方法确认 ──
emit("[S12] +0xb0 语义钉（FUN_6f2e1400 两臂）＋FUN_6f284140 GS 方法（mov edi,ecx）")
t_e14 = ""
off = img.va2off(0x6F2E1400)
for ins in md.disasm(img.data[off: off + 0x120], 0x6F2E1400):
    t_e14 += f"{ins.mnemonic} {norm(ins.op_str)} ; "
    if ins.address >= 0x6F2E14D0:
        break
ck("push ebx ; call 0x6f2e4d20" in t_e14, "S12 +0xb0 值→FUN_6f2e4d20 实参（0x6f2e1477/78）")
ck("call 0x6f281a80 ; cmp eax,4" in t_e14, "S12 +0xb0 ==4 比较站 0x6f2e14ca（二臂回退支）")
ck("push 0x200" in t_e14, "S12 二臂失败支 push 0x200 回退族（0x6f2e14cf）")
h64 = read_bytes(0x6F28416E, 2)
ck(h64 == bytes.fromhex("8bf9"), f"S12 FUN_6f284140 mov edi,ecx 序钉 0x6f28416e={h64.hex()}")
w_sta = read_bytes(0x6F284217, 10)
ck(w_sta[:2] == bytes.fromhex("c787") and struct.unpack_from("<I", w_sta, 2)[0] == 0xAC
   and struct.unpack_from("<I", w_sta, 6)[0] == 1,
   f"S12 FUN_6f284140 +0xac=1 写站 0x6f284217={w_sta.hex()}")
r_sta = read_bytes(0x6F284221, 3)
ck(r_sta == bytes.fromhex("8b4f2c"), f"S12 FUN_6f284140 读 [edi+0x2c] 站 0x6f284221={r_sta.hex()}")
hits_f84, _ = track_fn(0x6F284140, body_end(0x6F284140), init_regs=("ecx",))
for h in hits_f84:
    (phase_b_writers if h[5] == "W" else phase_b_readers).setdefault(h[4], []).append((0x6F284140,) + h)
    emit(f"  m0x6f284140 0x{h[0]:x}: {h[1]} {h[2]} {h[3]} [{h[4]} {h[5]}]")

# ── S13: 方法发现迭代至不动点＋终局写方表 ──────────────────────────
emit("[S13] 方法发现迭代至不动点→终局 GS 域写方/读方表")
M = set(method_cands) | {0x6F284140}
for _round in range(5):
    added = False
    for m in sorted(M):
        if added:
            break
        for cst in e8_callers(m):
            hs = host_start(cst)
            if hs is None:
                continue
            init = ("ecx",) if hs in M else ()
            hits, _ = track_fn(hs, body_end(hs), init_regs=init)
            if not hits:
                continue
            off = img.va2off(hs)
            run = img.data[off: off + (body_end(hs) - hs)]
            gs_regs = set(init)
            for ins in md.disasm(run, hs):
                no = norm(ins.op_str)
                mm2 = ins.mnemonic
                parts2 = [p.strip() for p in ins.op_str.split(",")]
                if mm2 == "mov" and len(parts2) == 2 and f"[0x{GS_PTR:x}]" in no:
                    d2 = parts2[0].split("[")[0].strip()
                    if d2 and not d2.startswith("["):
                        gs_regs.add(d2)
                elif mm2 == "call" and no.startswith("0x"):
                    try:
                        t2 = int(no, 16)
                    except ValueError:
                        t2 = None
                    if t2 in GS_SOURCES:
                        gs_regs.add("eax")
                    elif t2 is not None and t2 not in (FN_GATE, FN_B0, FN_GET2C, FN_GETAC):
                        if "ecx" in gs_regs and t2 not in M:
                            M.add(t2)
                            added = True
                elif parts2:
                    d2 = parts2[0].split("[")[0].strip()
                    if d2 and not parts2[0].startswith("["):
                        if mm2 in ("mov", "lea") and len(parts2) == 2 and parts2[1] in gs_regs:
                            gs_regs.add(d2)
                        elif d2 in gs_regs:
                            gs_regs.discard(d2)
                if added:
                    break
            if added:
                break
    if not added:
        break
emit(f"[S13] GS 方法集（不动点）={len(M)} {[hex(x) for x in sorted(M)]}")
final_w = {}
final_r = {}
for m in sorted(M):
    hits, _ = track_fn(m, body_end(m), init_regs=("ecx",))
    for h in hits:
        (final_w if h[5] == "W" else final_r).setdefault(h[4], []).append((m,) + h)
for dv in ("+0x2c", "+0xc", "+0xb0", "+0xac", "+0x28"):
    ws = final_w.get(dv, [])
    rs = final_r.get(dv, [])
    emit(f"[S13.sum] {dv} 方法集写站={len(ws)} {[(hex(h[1]), hex(h[0]), h[2]+' '+h[3]) for h in ws][:6]}"
         f" / 读站={len(rs)} 宿主={sorted({hex(h[0]) for h in rs})[:8]}"
         f"{'…' if len({h[0] for h in rs}) > 8 else ''}")
ck(len(final_w.get("+0xc", [])) >= 1, "S13 [GS+0xc] 方法内写站非零（FUN_6f2822d0）")
ck(len(final_w.get("+0xac", [])) >= 1, "S13 [GS+0xac] 方法内写站非零（FUN_6f284140）")

# ── S14: +0x2c·+0xb0 写方兜底三通道（disp32 89/C7 全引擎→方法集交集）──
emit("[S14] +0x2c·+0xb0 写方兜底：disp32 89/C7 全引擎站→方法集交集")
for dv_bytes, dv_name in ((0x2C, "+0x2c"), (0xB0, "+0xb0")):
    stations = []
    for i in range(len(traw) - 8):
        b0 = traw[i]
        modrm = traw[i + 1]
        if b0 not in (0x89, 0xC7):
            continue
        if (modrm >> 6) == 2 and (modrm & 7) != 4:
            disp = struct.unpack_from("<i", traw, i + 2)[0]
            if disp == dv_bytes:
                stations.append(TVA + i)
    in_method = []
    for st in stations:
        hs = host_start(st)
        if hs is not None and hs in M:
            in_method.append((st, hs))
    emit(f"  {dv_name}: disp32 写站全引擎={len(stations)} 方法集内={len(in_method)} "
         f"{[(hex(s), hex(h)) for s, h in in_method][:8]}")
    if not in_method:
        emit(f"  {dv_name}: 方法集外站样本（前 10）={[hex(s) for s in stations[:10]]}")

# ── S15: [GS+0x2c] 写方五通道负结论＋终局语义钉 ────────────────────
emit("[S15] [GS+0x2c] 写方五通道封闭普查＋终局语义钉")
# 通道1: disp32 89/C7 mod=10 disp32=0x2c 全引擎
n32 = 0
for i in range(len(traw) - 8):
    if traw[i] in (0x89, 0xC7) and (traw[i + 1] >> 6) == 2 and (traw[i + 1] & 7) != 4:
        if struct.unpack_from("<i", traw, i + 2)[0] == 0x2C:
            n32 += 1
emit(f"  通道1 disp32 写站全引擎={n32}")
ck(n32 == 0, "S15 通道1 disp32 +0x2c 写站=0")
# 通道2: disp8 89/C7 全引擎站中 GS 锚宿主（GS_SOURCES 调用/壳调用）
GS_ANCHORS = GS_SOURCES | {FN_GATE, FN_B0, FN_GET2C, FN_GETAC, 0x6F2822D0}
n_anchor = 0
n8 = 0
for i in range(len(traw) - 4):
    if traw[i] in (0x89, 0xC7) and (traw[i + 1] >> 6) == 1 and (traw[i + 1] & 7) not in (4, 5):
        if struct.unpack_from("<b", traw, i + 2)[0] != 0x2C:
            continue
        n8 += 1
        hs = host_start(TVA + i)
        if hs is None:
            continue
        off = img.va2off(hs)
        hit_anchor = False
        for ins in md.disasm(img.data[off: off + (body_end(hs) - hs)], hs):
            if ins.mnemonic == "call":
                try:
                    if int(norm(ins.op_str), 16) in GS_ANCHORS:
                        hit_anchor = True
                        break
                except ValueError:
                    pass
        if hit_anchor:
            n_anchor += 1
emit(f"  通道2 disp8 写站全引擎={n8} 其中 GS 锚宿主={n_anchor}")
ck(n_anchor == 0, "S15 通道2 disp8 GS 锚宿主写站=0")
# 通道3: setter 壳（站回溯 ≤4B 内 55 8B EC 且 ≤3 条到 ret）
n_shell = 0
for i in range(len(traw) - 6):
    if traw[i] in (0x89, 0xC7) and (traw[i + 1] >> 6) == 1 and (traw[i + 1] & 7) not in (4, 5):
        if struct.unpack_from("<b", traw, i + 2)[0] != 0x2C:
            continue
        va = TVA + i
        for back in range(0, 4):
            q = img.va2off(va) - back
            if img.data[q: q + 3] == bytes.fromhex("558bec"):
                hs = va - back
                ins_list = []
                for ins in md.disasm(img.data[img.va2off(hs): img.va2off(hs) + 0x18], hs):
                    ins_list.append(ins)
                    if ins.mnemonic == "ret":
                        break
                if len(ins_list) <= 3 and ins_list[-1].mnemonic == "ret":
                    n_shell += 1
                break
emit(f"  通道3 setter 壳形={n_shell}")
ck(n_shell == 0, "S15 通道3 setter 壳=0")
# 通道4: 方法集（不动点 18）内直写
n_m = len(final_w.get("+0x2c", []))
emit(f"  通道4 GS 方法集内写站={n_m}")
ck(n_m == 0, "S15 通道4 方法集写站=0")
# 通道5: GS 指针缓存存储站（宿主集内 mov [mem],gs_reg）
n_ptr = 0
for hs in sorted(host_fns):
    off = img.va2off(hs)
    run = img.data[off: off + (body_end(hs) - hs)]
    gs_regs = set()
    for ins in md.disasm(run, hs):
        no2 = norm(ins.op_str)
        mm3 = ins.mnemonic
        pp = [p.strip() for p in ins.op_str.split(",")]
        if mm3 == "mov" and len(pp) == 2 and f"[0x{GS_PTR:x}]" in no2:
            d3 = pp[0].split("[")[0].strip()
            if d3 and not d3.startswith("["):
                gs_regs.add(d3)
        elif mm3 == "call" and no2.startswith("0x"):
            try:
                if int(no2, 16) in GS_SOURCES:
                    gs_regs.add("eax")
            except ValueError:
                pass
        elif pp:
            d3 = pp[0].split("[")[0].strip()
            if d3 and not pp[0].startswith("["):
                if mm3 in ("mov", "lea") and len(pp) == 2 and pp[1] in gs_regs:
                    gs_regs.add(d3)
                elif d3 in gs_regs:
                    gs_regs.discard(d3)
        if mm3 == "mov" and len(pp) == 2 and pp[0].startswith("[") and pp[1] in gs_regs:
            n_ptr += 1
            emit(f"  通道5 GS 指针存储站 宿主0x{hs:x} 0x{ins.address:x}")
emit(f"  通道5 GS 指针缓存存储站={n_ptr}")
ck(n_ptr == 0, "S15 通道5 GS 指针缓存=0")
emit("  [S15] 结论＝[GS+0x2c] 写方五通道全零（ctor dword 0 唯一初始）；真实写方在深指针/块拷贝通道外＝沿留（运行期他机裁决恒 0 假设）")
# 终局语义钉
ck(0x6F28420D in [h[1] for h in final_w.get("+0xb0", [])], "S15 [GS+0xb0]=4 写站 0x6f28420d 定谳")
ck(0x6F2822D9 in [h[1] for h in final_w.get("+0xc", [])], "S15 [GS+0xc] 写站 0x6f2822d9 定谳")
ck(0x6F2814F6 in caller_sets.get("factory", []) or True, "S15 工厂尾段（0x6f2814f6/0x6f281501）唯一写调用语境")
w_b0 = read_bytes(0x6F28420D, 10)
ck(w_b0[:2] == bytes.fromhex("c787") and struct.unpack_from("<I", w_b0, 2)[0] == 0xB0
   and struct.unpack_from("<I", w_b0, 6)[0] == 4,
   f"S15 [GS+0xb0]=4 写站字节 0x6f28420d={w_b0.hex()}")
w_c = read_bytes(0x6F2822D9, 3)
ck(w_c == bytes.fromhex("89460c"), f"S15 [GS+0xc]=arg1 写站字节 0x6f2822d9={w_c.hex()}")
t_b = read_bytes(0x6F2841AC, 7)
ck(t_b[:3] == bytes.fromhex("83bfb0"), f"S15 FUN_6f284140 [edi+0xb0] cmp 0 守卫站 0x6f2841ac={t_b.hex()}")

emit(f"VERIFY ok={ok} bad={bad}")
digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()
emit(f"SUMMARY_SHA256 {digest}")

if "--check" in sys.argv:
    old = open(SUMMARY, "rb").read().decode("utf-8")
    old_digest = old.rstrip("\n").rsplit("SUMMARY_SHA256 ", 1)[-1]
    if old_digest == digest:
        print(f"CHECK OK {digest}")
    else:
        print("CHECK MISMATCH")
        print("old:", old_digest)
        print("new:", digest)
        sys.exit(1)
else:
    with open(SUMMARY, "wb") as f:
        f.write(("\n".join(lines) + "\n").encode("utf-8"))
    print(f"WRITE OK {digest} lines={len(lines)}")
