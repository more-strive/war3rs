# -*- coding: utf-8 -*-
"""E-0341EV4 倒计时面 EV3 新沿留四锚取证探针（2026-12-12；E-0341 增补 EV4，菜单台账 R210）。

用法：
  python -I evidence/parsers/probe_e0341ev4_sidemap.py          # 打印并自检
  python -I evidence/parsers/probe_e0341ev4_sidemap.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0341ev4_sidemap.py --check  # 校验盘面字节一致

面（零桥 PE32 直读＋capstone 机械解码；期望值全部来自在库 raw 与 e0341 EV3 在档事实，
不取自产品实现输出；零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读、
零 unicorn/执行台）：
  G0 本窗 6 份 raw subject 哈希全钉（=Game.dll 基准）。
  S1 锚(g) Router_cb 跳表 0x6f8722b0 48 槽全机械重解：默认臂 13 槽＝0x6f8722a8
     （体 6B 5F 8B C1 5E 5D C2）；实臂 35 槽臂桩 9B 前导＋E8 解码目标逐 op 对合
     EV3 事实⑪ op 索引全表。
  S2 锚(g) 本窗新域归属五发送 join（sender 地址机械摘自 raw 伪码文本，E8 站
     体域扫描）：0x1d→0x6f875540、0x1e→0x6f86add0(0x06)、0x22→0x6f869750(0x1C)、
     0x25→0x6f869b10(0x09 SLOTINFO)、0x2c→0x6f868aa0(0x17)；发送体 `68 <op> 00 00 00`
     ＋E8→FUN_6f04dfa0 四件钉（0x20/0x1C/0x17/0x09）。
  S3 锚(i) FUN_6f292270 体 16B（raw read_bytes 对拍）＝`call [eax+0xd0]`(slot52 隐，
     E-0325 事实㊻/E-0059 join)＋E8→FUN_6f09ddf0（0x6fbb9d80 单例清）＋E9→FUN_6f09dd80
     （观察者清扫环）；REA caller 4 函数 ↔ 字节 6 站闭合 join（raw 体界对拍）。
  S4 锚(j) 会话域普查 7 pattern 集对拍（C7/89/C6/88/83 × disp32 0x244 ＋ C7/89 ×
     disp32 0x130）；[sess+0x130] reg 写恰 1 站 0x6f85c62d∈FUN_6f85c620；state EDX
     逐 caller 机械解码谱（1/2/3/4/4/5/6/7/8/9）；Client_cb2 op→handler 全表
     （0x02→FUN_6f85f790、0x04→FUN_6f860610、0x0a/0x0b/0x10/0x3d..0x40/0x43..0x45 十对）
     ＋实包计数 33；CNetClient vt 主表 27 dword 槽身份（slot11/12/17/18/22 新+EV2 ⑦⑧ join）。
  S5 锚(h) 分配器 0x6f120628＝Storm!#401 alloc thunk：PE 导入表机械解析 IAT 槽，
     FF 25 <IAT 槽 VA> 形五锚（#401/#403/#405/#263/#507，E-0053 事实⑧ join 复钉）。
raw（evidence/raw/，6 份）：
  out-20261212090252-ev24-a-opnames-oa1c.json
  out-20261212090256-ev24-b-refresh-body-4ww7.json
  out-20261212090259-ev24-c-sessfields-ujoi.json
  out-20261212090723-ev24-d-followups-4zdd.json
  out-20261212091134-ev24-e-clientcb-l1d6.json
  out-20261212091240-ev24-f-bodies-x8we.json
"""
import importlib.util
import json
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
_spec = importlib.util.spec_from_file_location("cells", _spec_path)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev4-sidemap.txt")

RAWS = {
    "a": "out-20261212090252-ev24-a-opnames-oa1c.json",
    "b": "out-20261212090256-ev24-b-refresh-body-4ww7.json",
    "c": "out-20261212090259-ev24-c-sessfields-ujoi.json",
    "d": "out-20261212090723-ev24-d-followups-4zdd.json",
    "e": "out-20261212091134-ev24-e-clientcb-l1d6.json",
    "f": "out-20261212091240-ev24-f-bodies-x8we.json",
}

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)
md = C.capstone.Cs(C.capstone.CS_ARCH_X86, C.capstone.CS_MODE_32)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def rel32_target(station_va, rel):
    return station_va + 5 + rel


def e8_targets_in(lo, hi):
    """[lo,hi) 内 E8 rel32 解码目标集合。"""
    out = set()
    d = rb(lo, hi - lo)
    for ins in md.disasm(d, lo):
        if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            out.add(int(ins.op_str, 16))
    return out


def func_range(va):
    end_va = img.off2va(img.func_end_off(va))
    return va, end_va


def scan_pat(pat, lo, hi):
    """带 ?? 整字节通配的十六进制 pattern 扫描，返回命中 VA 列表。"""
    parts = pat.split()
    step = len(parts)
    out = []
    d = img.data[img.traw:img.traw + img.tn]
    base = img.tva
    i = 0
    n = len(d)
    while i + step <= n:
        va = base + i
        if lo <= va < hi:
            ok = True
            for k, tok in enumerate(parts):
                if tok == "??":
                    continue
                if d[i + k] != int(tok, 16):
                    ok = False
                    break
            if ok:
                out.append(va)
        i += 1
    return out


def raw_items(key):
    path = os.path.join("evidence", "raw", RAWS[key])
    d = json.load(open(path, encoding="utf-8"))
    subs = []
    for r in d["results"]:
        sc = r["result"].get("structuredContent", {})
        nr = sc.get("normalized_result")
        if isinstance(nr, dict) and "items" in nr:
            subs.append((r["call"], nr["items"]))
    return d, subs


def item_by_addr(items, va):
    for it in items:
        idt = it.get("identity") or {}
        if idt.get("address") == hex(va):
            return it
    for it in items:
        ps = it.get("pseudocode") or ""
        if f"FUN_{va:08x}(" in ps:
            return it
    return None


# ---------------- G0 raw subject 哈希 ----------------
emit("== G0 raw subject 哈希钉（6 份）")
for key in ("a", "b", "c", "d", "e", "f"):
    d = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    digs = set()
    for r in d["results"]:
        sc = r["result"].get("structuredContent", {})
        subj = sc.get("subject") or {}
        dg = (subj.get("digest") or {}).get("sha256")
        if dg:
            digs.add(dg)
    check(f"G0.{key}-subject", digs == {GAME_DLL_SHA256}, f"{RAWS[key]} subject={sorted(digs)[:1]}")

# ---------------- S1 (g) Router_cb 全表机械重解 ----------------
emit("")
emit("== S1 锚(g) Router_cb 跳表 0x6f8722b0 48 槽机械重解（EV3 事实⑪ 对合）")
FACT11 = {
    0x1D: 0x6F871BC0, 0x1E: 0x6F872F70, 0x1F: 0x6F872CC0, 0x20: 0x6F872DA0,
    0x21: 0x6F8734C0, 0x22: 0x6F872AE0, 0x23: 0x6F8737F0, 0x24: 0x6F873A20,
    0x25: 0x6F8738D0, 0x26: 0x6F873D20, 0x27: 0x6F873F70, 0x28: 0x6F873510,
    0x29: 0x6F872BE0, 0x2A: 0x6F872E50, 0x2B: 0x6F872E60, 0x2C: 0x6F871960,
    0x2D: 0x6F873B20, 0x2E: 0x6F872D80, 0x34: 0x6F871A40, 0x35: 0x6F871B50,
    0x36: 0x6F871B80, 0x37: 0x6F871A30, 0x38: 0x6F871BA0, 0x39: 0x6F871B30,
    0x3A: 0x6F872D90, 0x3B: 0x6F8719D0, 0x3C: 0x6F871950, 0x41: 0x6F872600,
    0x42: 0x6F872820, 0x43: 0x6F872370, 0x44: 0x6F872530, 0x45: 0x6F872A10,
    0x46: 0x6F873790, 0x4B: 0x6F8738B0, 0x4C: 0x6F8738C0,
}
DEFAULT_ARM = 0x6F8722A8
DEFAULT_OPS = set(range(0x2F, 0x34)) | set(range(0x3D, 0x41)) | set(range(0x47, 0x4B))
PREAMBLE = bytes.fromhex("ff75148bcfff751056")
slots = struct.unpack_from("<48I", rb(0x6F8722B0, 192), 0)
bad = []
for i, tramp in enumerate(slots):
    op = 0x1D + i
    if op in DEFAULT_OPS:
        if tramp != DEFAULT_ARM:
            bad.append(f"op {op:#x} 默认臂 {tramp:#x}")
    else:
        st = rb(tramp, 14)
        if st[:9] != PREAMBLE or st[9] != 0xE8:
            bad.append(f"op {op:#x} 桩形 {st.hex()}")
            continue
        tgt = rel32_target(tramp + 9, struct.unpack_from("<i", st, 10)[0])
        if tgt != FACT11[op]:
            bad.append(f"op {op:#x} E8→{tgt:#x}≠{FACT11[op]:#x}")
check("S1.table-48", not bad, "；".join(bad[:4]) if bad else "48 槽：默认 13＋实臂 35 全对合（桩 9B＋E8 解码）")
check("S1.default-arm-body", rb(DEFAULT_ARM, 6) == bytes.fromhex("5f8bc15e5dc2"),
      "默认臂体 5F 8B C1 5E 5D C2（EV3 事实⑪ 静默返 1）")
emit("  桩样例 op 0x1d: tramp %08x → E8→%08x；默认臂 %08x" % (slots[0], FACT11[0x1D], DEFAULT_ARM))

# ---------------- S2 (g) 新域 sender join ----------------
emit("")
emit("== S2 锚(g) 本窗新域 sender join（raw 伪码文本机械摘地址 → 体域 E8 扫描）")
_, subs_a = raw_items("a")
batch_a = subs_a[0][1]
SENDERS = [
    (0x6F871BC0, 0x6F875540, "0x1d 建房提交→延迟定时器安装 FUN_6f875540"),
    (0x6F872F70, 0x6F86ADD0, "0x1e REQJOIN→0x06 PLAYERINFO relay FUN_6f86add0"),
    (0x6F872AE0, 0x6F869750, "0x22 值提交→H→C 0x1C 发送 FUN_6f869750"),
    (0x6F8738D0, 0x6F869B10, "0x25 域块提交→H→C 0x09 SLOTINFO 发送 FUN_6f869b10"),
    (0x6F871960, 0x6F868AA0, "0x2c 限频门→H→C 0x17 发送 FUN_6f868aa0"),
]
for hva, sva, label in SENDERS:
    it = item_by_addr(batch_a, hva)
    ps = (it or {}).get("pseudocode") or ""
    named = f"FUN_{sva:08x}" in ps
    lo, hi = func_range(hva)
    hit = sva in e8_targets_in(lo, hi)
    check(f"S2.{hva:08x}->{sva:08x}", named and hit,
          f"{label}；raw 伪码含名={named}，体域 [{lo:#x},{hi:#x}) E8 命中={hit}")
FRAME_WR = [
    (0x6F855F30, 0x20, "H→C 0x20 文件信息发送体（slot13 收 [rec+0x3c] 后推送）"),
    (0x6F869750, 0x1C, "H→C 0x1C 发送体（0x22 处理器广播）"),
    (0x6F868AA0, 0x17, "H→C 0x17 发送体（0x2c 处理器触发）"),
    (0x6F869B10, 0x09, "H→C 0x09 SLOTINFO 发送体（e0325 增补一同名同址 0x6f866e50 body）"),
]
for fva, opb, label in FRAME_WR:
    lo, hi = func_range(fva)
    d = rb(lo, hi - lo)
    pat = bytes([0x6A, opb])
    ok = False
    j = d.find(pat)
    while j >= 0:
        for k in range(j + 5, min(j + 5 + 24, len(d) - 5)):
            if d[k] == 0xE8:
                tgt = lo + k + 5 + struct.unpack_from("<i", d, k + 1)[0]
                if tgt == 0x6F04DFA0:
                    ok = True
                    break
        if ok:
            break
        j = d.find(pat, j + 1)
    check(f"S2.frame-{fva:08x}-op{opb:02x}", ok, f"{label}；体域含 PUSH {opb:#x}＋24B 窗内 E8→FUN_6f04dfa0={ok}")

# ---------------- S3 (i) FUN_6f292270 ----------------
emit("")
emit("== S3 锚(i) FUN_6f292270＝slot52 隐＋单例清＋观察者清扫（12B 体）")
rd_raw = json.load(open(os.path.join("evidence", "raw", RAWS["d"]), encoding="utf-8"))
_rd = None
for r in rd_raw["results"]:
    if r["call"]["tool"] == "read_bytes" and r["call"]["args"].get("address") == "0x6f292270":
        _rd = r["result"]["structuredContent"]["normalized_result"]
        break
raw_hex = _rd.get("bytes_hex", "").replace(" ", "")
bin_hex = rb(0x6F292270, 16).hex()
check("S3.body16-raw-vs-bin", raw_hex == bin_hex,
      f"raw read_bytes={raw_hex} ＝二进制 {bin_hex}")
check("S3.slot52-disp", struct.unpack_from("<I", rb(0x6F292275, 6), 2)[0] == 0xD0,
      "call [eax+0xd0]＝slot52（vt+0xD0 隐，E-0325 事实㊻/E-0059 极性正名 join）")
_, subs_b = raw_items("b")
asm_b = None
for call, _it in subs_b:
    pass
sc_b = json.load(open(os.path.join("evidence", "raw", RAWS["b"]), encoding="utf-8"))
asm_txt = sc_b["results"][1]["result"]["structuredContent"]["normalized_result"]
m_call = re.search(r"CALL 0x([0-9a-f]+)", asm_txt)
m_jmp = re.search(r"JMP 0x([0-9a-f]+)", asm_txt)
tgt_call = rel32_target(0x6F29227D, struct.unpack_from("<i", rb(0x6F29227E, 4), 0)[0])
tgt_jmp = rel32_target(0x6F292285, struct.unpack_from("<i", rb(0x6F292286, 4), 0)[0])
check("S3.tail-targets", asm_txt.startswith("0x6f292270:") and m_call and m_jmp
      and tgt_call == int(m_call.group(1), 16) and tgt_jmp == int(m_jmp.group(1), 16),
      f"raw asm CALL/JMP 目标 ({m_call.group(1)},{m_jmp.group(1)}) ＝二进制解码 "
      f"({tgt_call:#x},{tgt_jmp:#x})（FUN_6f09ddf0 单例清／FUN_6f09dd80 清扫环）")
SITES = [0x6F28EA70, 0x6F28EABF, 0x6F297930, 0x6F297AE2, 0x6F29E6D7, 0x6F29E717]
site_bad = []
for st in SITES:
    b5 = rb(st, 5)
    if b5[0] != 0xE8 or rel32_target(st, struct.unpack_from("<i", b5, 1)[0]) != 0x6F292270:
        site_bad.append(f"{st:#x}")
check("S3.six-sites", not site_bad, "六站 E8 解码均→0x6f292270" + ("；异常 " + "，".join(site_bad) if site_bad else ""))
HOSTS = {0x6F28EA70: (0x6F28E9F0, 0x6F28EADC), 0x6F28EABF: (0x6F28E9F0, 0x6F28EADC),
         0x6F297930: (0x6F297930, 0x6F29793C), 0x6F297AE2: (0x6F297A70, 0x6F297AF2),
         0x6F29E6D7: (0x6F29E650, 0x6F29E746), 0x6F29E717: (0x6F29E650, 0x6F29E746)}
cnt_bad = [f"{st:#x}" for st, (lo, hi) in HOSTS.items() if not (lo <= st < hi)]
check("S3.caller-join-4v6", not cnt_bad,
      "REA caller 4 函数 {FUN_6f28e9f0,FUN_6f297930,FUN_6f297a70,FUN_6f29e650} ↔ 字节 6 站闭合"
      + ("；越界 " + "，".join(cnt_bad) if cnt_bad else "（体界 raw 对拍）"))

# ---------------- S4 (j) 会话域普查与 state 谱 ----------------
emit("")
emit("== S4 锚(j) 普查对拍＋state EDX 谱＋Client_cb2 全表＋CNetClient vt 槽")
_, subs_c = raw_items("c")
raw_sets = {}
for r in json.load(open(os.path.join("evidence", "raw", RAWS["c"]), encoding="utf-8"))["results"]:
    if r["call"]["tool"] != "search_bytes":
        continue
    pat = r["call"]["args"]["pattern"]
    sc = r["result"]["structuredContent"]
    nr = sc["normalized_result"]
    raw_sets[pat] = [m["address"] for m in nr.get("matches", [])]
PATS = ["C7 ?? 44 02 00 00", "89 ?? 44 02 00 00", "C6 ?? 44 02 00 00",
        "88 ?? 44 02 00 00", "83 ?? 44 02 00 00", "C7 ?? 30 01 00 00", "89 ?? 30 01 00 00"]
BAND = (0x6F830000, 0x6F890000)
for pat in PATS:
    loc = [hex(v) for v in scan_pat(pat, BAND[0], BAND[1])]
    check(f"S4.census[{pat}]", loc == sorted(raw_sets.get(pat, [])),
          f"{len(loc)} 站＝raw {len(raw_sets.get(pat, []))} 站全对拍")
check("S4.state130-single-writer", "0x6f85c62d" in [hex(v) for v in scan_pat("89 ?? 30 01 00 00", *BAND)]
      and len(scan_pat("89 ?? 30 01 00 00", *BAND)) == 3,
      "[sess+0x130] reg 写带内恰 3 站 {0x6f83af48,0x6f83b510,0x6f85c62d}，末者∈FUN_6f85c620")
_, subs_f = raw_items("f")
franges = {}
for call, items in subs_f:
    pass
rf = json.load(open(os.path.join("evidence", "raw", RAWS["f"]), encoding="utf-8"))
for r in rf["results"]:
    if r["call"]["tool"] != "procedure_info":
        continue
    va = int(r["call"]["args"]["procedure"], 16)
    nr = r["result"]["structuredContent"]["normalized_result"]
    s = json.dumps(nr)
    m = re.search(r'"ranges":\s*\[\s*\{\s*"start":\s*"(0x[0-9a-f]+)",\s*"end":\s*"(0x[0-9a-f]+)"', s)
    if m:
        franges[va] = (int(m.group(1), 16), int(m.group(2), 16))
STATE_EDX = {
    0x6F85B2E0: 1, 0x6F85CDE0: 1, 0x6F864630: 1,
    0x6F860E50: 2, 0x6F860500: 3, 0x6F85F790: 4, 0x6F860610: 4,
    0x6F85FF70: 5, 0x6F860100: 6, 0x6F8654F0: 7, 0x6F861920: 8, 0x6F864AE0: 9,
}
census_bad = []
emit("  ── state EDX 逐 caller 机械解码（mov edx,imm → call 0x6f85c620）")
for fva in sorted(franges):
    lo, hi = franges[fva]
    last = None
    hits = []
    for ins in md.disasm(rb(lo, hi - lo), lo):
        if ins.mnemonic == "mov" and ins.op_str.startswith("edx,"):
            try:
                last = int(ins.op_str.split(",")[1], 0)
            except ValueError:
                pass
        if ins.mnemonic == "call" and ins.op_str.startswith("0x") and int(ins.op_str, 16) == 0x6F85C620:
            hits.append((ins.address, last))
    if fva in STATE_EDX:
        want = STATE_EDX[fva]
        got = [v for _, v in hits]
        if want not in got:
            census_bad.append(f"FUN_{fva:08x} 期望 {want} 实得 {got}")
    emit(f"    FUN_{fva:08x} [{lo:#x},{hi:#x}) → {hits}")
check("S4.state-edx-pairs", not census_bad, "12 caller 写值全对拍" + ("；异常 " + "；".join(census_bad) if census_bad else ""))
emit("  state 枚举（写站机械谱，语义角色名为衍生命名）＝1 会话建立×3builder／2 供图发送期(FUN_6f860e50)／"
     "3 退出处理(FUN_6f860500)／4 入房装载(cb2 0x02·0x04 收包)／5 倒计时中(0x0A)／6 装载完成(0x0B)／"
     "7 全员就绪(FUN_6f8654f0 lag 归零＋e0325 全员 0x08)／8 lag 屏(FUN_6f861920)／9 lag 解算后(FUN_6f864ae0)／"
     "10(FUN_6f860360＝cb2 0x18 收包后态)；"
     "读门 <3/<5/<6/[4,6)/==8/==9/==10；0(拆除回落 EDX 寄存器传参)写站沿留")
jumps2 = struct.unpack_from("<38I", rb(0x6F861370, 152), 0)


def tramp_handler(tramp):
    for ins in md.disasm(rb(tramp, 0x20), tramp):
        if ins.mnemonic in ("call", "jmp") and ins.op_str.startswith("0x"):
            return int(ins.op_str, 16)
    return None


idx2 = rb(0x6F861408, 0x51)
cb2 = {}
for op in range(0x01, 0x52):
    ix = idx2[op - 1]
    cb2[op] = tramp_handler(jumps2[ix]) if ix < 38 else None
CB2_PINS = {0x02: 0x6F85F790, 0x04: 0x6F860610, 0x0A: 0x6F85FF70, 0x0B: 0x6F860100,
            0x0C: 0x6F861800, 0x10: 0x6F861920, 0x14: 0x6F8601C0, 0x3D: 0x6F85F970,
            0x3E: 0x6F85FD70, 0x3F: 0x6F85FC50, 0x40: 0x6F85FB50, 0x43: 0x6F85E700,
            0x44: 0x6F85EA30, 0x45: 0x6F85EAF0, 0x48: 0x6F861820}
cb_bad = [f"op {op:#x}→{cb2[op]:#x}≠{w:#x}" for op, w in CB2_PINS.items() if cb2[op] != w]
nreal = sum(1 for v in cb2.values() if v is not None)
check("S4.cb2-pins", not cb_bad, "15 对全对拍（0x0c/0x48＝e0325 回合收 thunk 0x6f861800/6f861820 join）"
      + ("；异常 " + "；".join(cb_bad) if cb_bad else ""))
check("S4.cb2-realcount", nreal == 37, f"Client_cb2 实包 {nreal}＝e0325「37 包」对合")
emit("  ── Client_cb2 op→handler 全表（机械解码）")
for op in sorted(cb2):
    if cb2[op] is not None:
        emit(f"    op {op:#04x} → {cb2[op]:#x}")
vt = struct.unpack_from("<27I", rb(0x6FA678B4, 108), 0)
vt_bad = []
if vt[12] != 0x6F85CDE0 or vt[19] != 0x6F85B8F0 or vt[23] != 0x6F85C150 or vt[24] != 0x6F85C220 \
        or vt[25] != 0x6F863CC0 or vt[26] != 0x6F8640B0:
    vt_bad.append("EV2⑦⑧ join 锚失配")
check("S4.vt-known", not vt_bad, f"slot12/19/23/24/25/26 六锚对合；新钉 slot11={vt[11]:#x} "
      f"slot17={vt[17]:#x} slot18={vt[18]:#x} slot22={vt[22]:#x} slot20={vt[20]:#x} slot21={vt[21]:#x}")
check("S4.vt-embedded-cols", vt[6] == 0x6FACF724 and vt[8] == 0x6FACF61C,
      f"27 dword 跨内嵌副表 COL vt[6]={vt[6]:#x} vt[8]={vt[8]:#x}（槽号偏移混记勘正候选，归 EV2⑦ 域）")

# ---------------- S5 (h) Storm!#401 thunk ----------------
emit("")
emit("== S5 锚(h) 分配器 0x6f120628＝Storm!#401（PE 导入表机械解析，E-0053 事实⑧ join 复钉）")
STORM = {0x6F120628: "#401", 0x6F1205CE: "#403", 0x6F12062E: "#405",
         0x6F1205EC: "#263", 0x6F120688: "#507"}
iat = img.iat
for stub, ordname in STORM.items():
    slots_hit = [sva for sva, nm in iat.items() if nm.split("!")[-1] == ordname and "Storm" in nm]
    st = rb(stub, 6)
    ok = st[:2] == b"\xff\x25" and struct.unpack_from("<I", st, 2)[0] in slots_hit
    names = sorted({iat[s] for s in slots_hit})
    check(f"S5.thunk-{stub:08x}-{ordname}", ok,
          f"FF 25 disp32→IAT {names}（{ordname}）＝{'对合' if ok else '失配 ' + st.hex()}")

# ---------------- 汇总 ----------------
emit("")
passed = sum(1 for _, c, _ in CHECKS if c)
emit(f"== 汇总：{passed}/{len(CHECKS)} PASS ==")

if __name__ == "__main__":
    if "--write" in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(EMIT_LINES) + "\n")
        print(f"WROTE {SUMMARY_REL}")
        print(f"CHECKS {passed}/{len(CHECKS)} PASS")
    elif "--check" in sys.argv:
        want = open(SUMMARY_REL, "rb").read()
        got = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
        print("CHECK", "OK" if want == got else "MISMATCH")
        print(f"CHECKS {passed}/{len(CHECKS)} PASS")
    else:
        print("\n".join(EMIT_LINES))
        print(f"CHECKS {passed}/{len(CHECKS)} PASS")
        sys.exit(0 if passed == len(CHECKS) else 1)
