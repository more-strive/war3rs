# -*- coding: utf-8 -*-
"""E-0341EV5 EV4 新沿留 (k)-(q) 七件续取证探针（2026-12-12；E-0341 增补 EV5，菜单台账 R212）。

用法：
  python -I evidence/parsers/probe_e0341ev5_residues.py          # 打印并自检
  python -I evidence/parsers/probe_e0341ev5_residues.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0341ev5_residues.py --check  # 校验盘面字节一致

面（零桥 PE32 直读＋capstone 机械解码；期望值全部来自在库 raw 与 e0341/e0325 在档事实，
不取自产品实现输出；零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读、
零 unicorn/执行台）：
  G0 本窗 4 份 raw subject 哈希全钉（=Game.dll 基准）。
  S1 勘误裁定（EV4 事实20 班中勘误候选）：REA read_bytes raw 与零桥 PE 直读双通道
     @0x6f85c62d 实字节 == `89 BE 30 01 00 00`（mov [esi+0x130],edx）＝档文 `89 91`
     ModRM 转录勘正成立（VA/disp32/单写语义不变）。
  S2 锚(k) FUN_6f85b740 尾段三站语义对拍（xor edx,edx→mov ecx,esi→call 0x6f85c620
     ＝state 终值 0 机械钉）；==9/==10 特支段与 [esi+0x248] word 清站（e0340 join）。
  S3 锚(n) H→C 0x1C body 0x6f866e20（14B＋E8→0x6f04e1d0 u32 序列化原语，e0325 增补一
     join）与 0x17 body 0x6f866cf0（4B 空体）全字节钉＋0x6f866e30 孪生体登记。
  S4 锚(m) 三读者 imm32 站全 .text 普查零命中（配 REA callers 空＝负结论双通道）＋
     函数头与尾调对拍＋三尾调发送体 `68 f7 00 00 00`+`68 <op>` 两站钉
     （0x6f856b70→0x24/0x6f8569b0→0x25/0x6f855bb0→0x1f）。
  S5 锚(l) FUN_6f85bfc0 自支/他支写站双钉（+0x244=1/0）＋FUN_6f864980 [sess+0x170]
     截止装载体语义对拍＋FUN_6f852110 [sess+0x2b8] 单飞门＋FUN_6f862510 imm32 站。
  S6 锚(o) vtable 布局裁定：COL 0x6facf61c/0x6facf724 五 dword 全读（offset==0 两枚
     ＝各自完整对象 offset0 主表定位器）＋TD 名走链（0x6fbb7444/0x6fbb74a0）＋
     组件表 0x6fa678d8 18 槽 slot13 钉＋dword 序号↔组件表槽号换算＋前段回读。
  S7 锚(q) DAT_6fbf1608/0x6fbf1640/0x6fbf162c disp32 全普查（配 REA xrefs 双通道）＋
     0x6f86e6f9 A1 读站与前置 MOV ECX,0x6fbf162c→CALL 0x6f157840 互斥锁对象钉＋
     0x1d 体站 0x6f871c3d 字节钉＋ctor FUN_6f86c6e0 vtable 写站 imm 解码（Game 类
     vtable 新钉＋vtable-4 COL→TD 名走链）＋ctor [+0x1d0] TExtra 写站。
  S8 FUN_6f85c620 全形对拍（[sess+0x200] 写站＋读门 CMP/JLE 序列＋尾 4B）。
raw（evidence/raw/，4 份）：
  out-20261212130435-ev25-a-bodies-v3k3.json
  out-20261212130440-ev25-b-vtable-u6uu.json
  out-20261212130440-ev25-c-tables-80ld.json
  out-20261212130840-ev25-d-followups-dris.json
"""
import hashlib
import importlib.util
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
_spec = importlib.util.spec_from_file_location("cells", _spec_path)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev5-residues.txt")

RAWS = {
    "a": "out-20261212130435-ev25-a-bodies-v3k3.json",
    "b": "out-20261212130440-ev25-b-vtable-u6uu.json",
    "c": "out-20261212130440-ev25-c-tables-80ld.json",
    "d": "out-20261212130840-ev25-d-followups-dris.json",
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
md.detail = False


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def hexs(b):
    return " ".join(f"{c:02x}" for c in b)


def insns_at(va, n):
    out = []
    for ins in md.disasm(rb(va, n), va):
        out.append((ins.mnemonic, ins.op_str, ins.size, ins.address))
    return out


def imm32_sites(dword_va, lo, hi):
    pat = struct.pack("<I", dword_va)
    d = img.data[img.traw:img.traw + img.tn]
    base = img.tva
    out = []
    i = d.find(pat)
    while i >= 0:
        va = base + i
        if lo <= va < hi:
            out.append(va)
        i = d.find(pat, i + 1)
    return out


def e8_caller_census(target_va):
    """全 .text 内 E8 rel32 解码目标==target_va 的站普查（E8 字节粗扫＋rel 解码）。"""
    pat = struct.pack("<I", target_va)
    d = img.data[img.traw:img.traw + img.tn]
    base = img.tva
    out = []
    i = d.find(b"\xe8")
    n = len(d)
    while i >= 0 and i + 5 <= n:
        if struct.unpack_from("<i", d, i + 1)[0] + base + i + 5 == target_va:
            out.append(base + i)
        i = d.find(b"\xe8", i + 1)
    return out


def raw_read_hex(key, call_idx):
    d = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    r = d["results"][call_idx]
    return r["result"]["structuredContent"]["normalized_result"]["bytes_hex"].replace(" ", "")


# ---------------- G0 raw subject 哈希 ----------------
emit("== G0 raw subject 哈希钉（4 份）")
for key in ("a", "b", "c", "d"):
    d = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    digs = set()
    for r in d["results"]:
        sc = r["result"].get("structuredContent", {})
        subj = sc.get("subject") or {}
        dg = (subj.get("digest") or {}).get("sha256")
        if dg:
            digs.add(dg)
    check(f"G0.{key}-subject", digs == {GAME_DLL_SHA256}, f"{RAWS[key]} subject={sorted(digs)[:1]}")

# ---------------- S1 勘误裁定 ----------------
emit("")
emit("== S1 勘误裁定：@0x6f85c62d 实字节（EV4 事实20 档文 89 91 勘正候选）")
rea_hex = raw_read_hex("a", 10)
rea_window = bytes.fromhex(rea_hex)
o1 = 0x6F85C62D - 0x6F85C620
rea_station = rea_window[o1:o1 + 6]
check("S1.rea-bytes", hexs(rea_station) == "89 be 30 01 00 00", f"REA read_bytes @0x6f85c62d={hexs(rea_station)}")
zbridge = rb(0x6F85C62D, 6)
check("S1.zbridge-bytes", hexs(zbridge) == "89 be 30 01 00 00", f"零桥 PE 直读 @0x6f85c62d={hexs(zbridge)}")
ins = list(md.disasm(zbridge, 0x6F85C62D))
check("S1.decode", len(ins) == 1 and ins[0].mnemonic == "mov"
      and ins[0].op_str == "dword ptr [esi + 0x130], edi",
      f"capstone={ins[0].mnemonic} {ins[0].op_str}（ModRM=BE＝mov [esi+0x130],edi；档文 89 91＝mov [ecx+0x130],edx＝基址与源 reg 双字段转录误）")
check("S1.fullo-form", rea_window[:13].hex() == "53568bf1578bfa8b9e30010000",
      f"前置 13B（push ebx/esi·mov esi,ecx·push edi·mov edi,edx·mov ebx,[esi+0x130]）={rea_window[:13].hex()}")

# ---------------- S2 (k) 拆除体尾段 ----------------
emit("")
emit("== S2 锚(k) FUN_6f85b740 尾段 state 终值与特支段")
tail = insns_at(0x6F85B8CD, 10)
ok = (len(tail) >= 3 and tail[0][0] == "xor" and tail[0][1] == "edx, edx"
      and tail[1][0] == "mov" and tail[1][1] == "ecx, esi"
      and tail[2][0] == "call" and tail[2][1] == "0x6f85c620")
check("S2.tail-call-state0", ok, "; ".join(f"{m} {o}" for m, o, _, _ in tail[:3])
      + "＝state 终值 0 机械钉（EV4 沿留值闭）")
spec = insns_at(0x6F85B863, 0x1c)
ok9 = (any(m == "cmp" and o == "eax, 9" for m, o, _, _ in spec)
       and any(m == "cmp" and o == "eax, 0xa" for m, o, _, _ in spec)
       and any(m == "call" and o == "0x6f850a30" for m, o, _, _ in spec))
check("S2.state9-10-branch", ok9, "; ".join(f"{m} {o}" for m, o, _, _ in spec)
      + "（==9∨==10→CALL 0x6f850a30＝provider 事件 0x28 特支）")
w248 = list(md.disasm(rb(0x6F85B7A8, 7), 0x6F85B7A8))
check("S2.word248-clear", len(w248) == 1 and w248[0].mnemonic == "mov"
      and w248[0].op_str == "word ptr [esi + 0x248], ax",
      f"capstone={w248[0].mnemonic} {w248[0].op_str}（e0340 [esi+0x248] 写站同体 join）")
gate148 = list(md.disasm(rb(0x6F85B755, 7), 0x6F85B755))
check("S2.gate148", len(gate148) == 1 and gate148[0].op_str == "dword ptr [esi + 0x148], 0",
      f"capstone={gate148[0].mnemonic} {gate148[0].op_str}（[sess+0x148] rec 在场总门）")

# ---------------- S3 (n) 两发送体 ----------------
emit("")
emit("== S3 锚(n) H→C 0x1C/0x17 发送体载荷字段级")
b_1c = rb(0x6F866E20, 16)
check("S3.body-1c-bytes", hexs(b_1c) == "56 ff 32 8b f1 e8 a6 73 7e ff 8b c6 5e c3 cc cc",
      f"0x6f866e20[16]={hexs(b_1c)}")
i_1c = list(md.disasm(b_1c[:14], 0x6F866E20))
ok = (len(i_1c) == 7 and i_1c[1].mnemonic == "push" and i_1c[1].op_str == "dword ptr [edx]"
      and i_1c[3].mnemonic == "call" and i_1c[3].op_str == "0x6f04e1d0")
check("S3.body-1c-semantics", ok,
      "单 u32 载荷：push [edx]→call 0x6f04e1d0（u32 序列化原语，e0325 增补一 join）")
b_17 = rb(0x6F866CF0, 4)
check("S3.body-17-bytes", hexs(b_17) == "8b c1 c3 cc", f"0x6f866cf0[4]={hexs(b_17)}（零载荷空体 mov eax,ecx;ret＋cc 填充）")
b_twin = rb(0x6F866E30, 16)
check("S3.twin-1c30", hexs(b_twin) == "56 ff 32 8b f1 e8 96 73 7e ff 8b c6 5e c3 cc cc",
      f"0x6f866e30[16]={hexs(b_twin)}（同形孪生体登记）")

# ---------------- S4 (m) 三读者 ----------------
emit("")
emit("== S4 锚(m) vt18/20/21 三读者零直调普查＋尾调发送体")
tva_lo, tva_hi = img.tva, img.tva + img.tn
for va, name in ((0x6F8644E0, "vt18"), (0x6F8643F0, "vt20"), (0x6F85A400, "vt21")):
    hits = e8_caller_census(va)
    check(f"S4.nodirect-{name}", hits == [],
          f"{name} 0x{va:08x} 全 .text E8 rel32 直调普查={len(hits)}（配 REA callers 空＝纯虚表槽双通道）")
    head = list(md.disasm(rb(va, 12), va))
    body40 = insns_at(va, 0x40)
    ok = (head[0].mnemonic == "push" and head[0].op_str == "ebp"
          and head[1].mnemonic == "mov" and head[1].op_str == "ebp, esp"
          and any(x[0] == "mov" and "[ecx + 4]" in x[1] for x in body40))
    check(f"S4.head-{name}", ok,
          f"{name} 头={' '.join(f'{x.mnemonic} {x.op_str}' for x in head[:3])}＋key=[this+4] 读站（prologue 形各异）")

i_vt18 = insns_at(0x6F8644E0, 0x90)
ok = any(m == "call" and o == "0x6f856b70" for m, o, _, _ in i_vt18)
gate = [f"{m} {o}" for m, o, _, _ in i_vt18 if (m == "cmp" and ("0xc" in o or "0x244" in o))]
check("S4.vt18-tail", ok, f"vt18 尾调 0x6f856b70；walk 门段={gate[:4]}")
i_vt20 = insns_at(0x6F8643F0, 0xa0)
ok = (any(m == "call" and o == "0x6f1bdec0" for m, o, _, _ in i_vt20)
      and any(m == "call" and o == "0x6f8569b0" for m, o, _, _ in i_vt20))
check("S4.vt20-tails", ok, "vt20 双尾调 0x6f1bdec0+0x6f8569b0")
i_vt21 = insns_at(0x6F85A400, 0x90)
ok = any(m == "call" and o == "0x6f855bb0" for m, o, _, _ in i_vt21)
check("S4.vt21-tail", ok, "vt21 尾调 0x6f855bb0")

for va, op, name in ((0x6F856B70, 0x24, "vt18-send"), (0x6F8569B0, 0x25, "vt20-send"),
                     (0x6F855BB0, 0x1F, "vt21-send")):
    code = rb(va, 0x120)
    f7 = code.find(bytes.fromhex("68f7000000"))
    opb = code.find(bytes([0x6A, op]))
    check(f"S4.sender-{name}", f7 >= 0 and opb > f7 and opb - f7 < 0x30,
          f"0x{va:08x} 帧头站@体+0x{f7:x}(push 0xf7 imm32)+op 站@体+0x{opb:x}(push 0x{op:x} imm8＝"
          f"op<0x80 走 6A 形，EV4 班中同坑；两站间=FUN_6f04dfa0 帧头 call)＋尾 FUN_6f1648e0 下发（伪码 join）")

# ---------------- S5 (l) 翻转链 ----------------
emit("")
emit("== S5 锚(l) +0x244 翻转体与延迟装载体")
fb = rb(0x6F85BFC0, 32)
check("S5.flip-head", fb[:17].hex() == "558bec51538a5d0856578bf98bf28975fc"
      and fb[17:23].hex() == "8b8748010000" and fb[23:29].hex() == "3898b4000000",
      f"0x6f85bfc0[32]={fb.hex()}（cmp byte [eax+0xb4],bl＝rec slot 门）")
w1 = list(md.disasm(rb(0x6F85BFE5, 10), 0x6F85BFE5))
check("S5.self-write-1", w1[0].mnemonic == "mov" and w1[0].op_str == "dword ptr [edi + 0x244], 1",
      f"自支写站@0x6f85bfe5={w1[0].mnemonic} {w1[0].op_str}")
w0 = list(md.disasm(rb(0x6F85C08C, 10), 0x6F85C08C))
check("S5.other-write-0", w0[0].mnemonic == "mov" and w0[0].op_str == "dword ptr [edi + 0x244], 0",
      f"他支写站@0x6f85c08c={w0[0].mnemonic} {w0[0].op_str}")
dl = insns_at(0x6F864980, 0x1e)
ok = (any(m == "call" and o == "0x6f154d30" for m, o, _, _ in dl)
      and any(m == "add" and o == "eax, esi" for m, o, _, _ in dl)
      and any(m == "mov" and "[edi + 0x170]" in o for m, o, _, _ in dl))
check("S5.deadline-body", ok,
      "FUN_6f864980＝[sess+0x170]=GetTickCount 缓存毫秒源(0x6f154d30)+in_EDX（==0→1），cmove eax,ecx 形"
      + "（EV2 ③ +0x170 截止族 join；0xbb8/0x2710 两档＝翻转体 he 支实参）")
b_2b8 = rb(0x6F852110, 0x30)
check("S5.singlefly", b_2b8[:3].hex() == "568bf1" and "83beb802000000" in b_2b8.hex(),
      f"FUN_6f852110 体={b_2b8.hex()}（push esi·mov esi,ecx＋cmp dword [esi+0x2b8],0 单飞门，伪码 join）")
c62510 = e8_caller_census(0x6F862510)
check("S5.62510-e8-sites", len(c62510) >= 2,
      f"FUN_6f862510 E8 rel32 直调站={[hex(v) for v in c62510]}"
      + "（配 REA callers ['0x6f8601c0','0x6f861ce0'] 双通道）")

# ---------------- S6 (o) vtable 布局裁定 ----------------
emit("")
emit("== S6 锚(o) 0x6fa678b4 段三表布局与 COL/TD 走链")


def read_col(col_va):
    sig, off_, cd, ptd, pchd = struct.unpack("<IIIII", rb(col_va, 20))
    return {"sig": sig, "offset": off_, "cdOffset": cd, "pTD": ptd, "pCHD": pchd}


def td_name(td_va):
    n = rb(td_va + 8, 64)
    return n.split(b"\x00")[0].decode("ascii", "replace")


col61c = read_col(0x6FACF61C)
col724 = read_col(0x6FACF724)
check("S6.col61c", col61c == {"sig": 0, "offset": 0, "cdOffset": 0, "pTD": 0x6FBB7444, "pCHD": 0x6FACF630},
      f"COL 0x6facf61c={col61c}（offset==0＝完整对象 offset0 主表定位器）")
check("S6.col724", col724 == {"sig": 0, "offset": 0, "cdOffset": 0, "pTD": 0x6FBB74A0, "pCHD": 0x6FACF738},
      f"COL 0x6facf724={col724}（offset==0 同形＝独立对象主表，非同对象副表）")
n1 = td_name(col61c["pTD"])
n2 = td_name(col724["pTD"])
check("S6.td-netclient", n1 == ".?AUNetClient@Net@@", f"TD(0x6fbb7444) 名={n1!r}（EV3 事实12 join）")
check("S6.td-second", n2.startswith(".?AV"), f"TD(0x6fbb74a0) 名={n2!r}（0x6fa678d0 单槽表对象类）")
slot13 = struct.unpack("<I", rb(0x6FA6790C, 4))[0]
check("S6.comp-slot13", slot13 == 0x6F864A50, f"[0x6fa6790c]=0x{slot13:08x}＝组件表 0x6fa678d8+0x34 slot13（EV3 事实12 钉）")
comp_base = 0x6FA678D8
map12 = {12: 3, 19: 10, 23: 14, 24: 15, 25: 16, 26: 17}
ok = all(struct.unpack("<I", rb(0x6FA678B4 + 4 * d, 4))[0]
         == struct.unpack("<I", rb(comp_base + 4 * s, 4))[0] for d, s in map12.items())
check("S6.slot-remap", ok,
      "dword 序号↔组件表槽号换算对合：" + " ".join(f"dword{d}=slot{s}" for d, s in sorted(map12.items()))
      + "（EV2 ⑦/EV4 事实20 在档 slot 号≥9 者按 dword 序混记坐实）")
seg6 = [struct.unpack("<I", rb(0x6FA678B4 + 4 * i, 4))[0] for i in range(6)]
check("S6.seg6", seg6[0] == 0x6F859523 and all(0x6F860000 <= v <= 0x6F88FFFF for v in seg6[1:]),
      f"0x6fa678b4..0x6fa678c8 六 dword={', '.join(f'0x{v:08x}' for v in seg6)}"
      + "（前表尾段六 dword＋0x6f859523 奇地址＝非 vtable 基）")
prev = [struct.unpack("<I", rb(0x6FA67840 + 4 * i, 4))[0] for i in range(0x74 // 4)]
i58 = (0x6FA67858 - 0x6FA67840) // 4
check("S6.session-base", 0x6F850000 <= prev[i58] < 0x6F880000,
      f"0x6fa67840 窗[29]=0x{prev[i58]:08x}（0x6fa67858 会话表基锚 EV2 事实⑧ join＝值域 .text 函数 VA；前段 0x6fa678a0..0x6fa678b4 五 dword=0x6f8854xx/0x6f8856xx 簇）")

# ---------------- S7 (q) 两表 ----------------
emit("")
emit("== S7 锚(q) DAT_6fbf1608/0x6fbf1640 对象域归属")
c1608 = imm32_sites(0x6FBF1608, tva_lo, tva_hi)
c1640 = imm32_sites(0x6FBF1640, tva_lo, tva_hi)
c162c = imm32_sites(0x6FBF162C, tva_lo, tva_hi)
check("S7.census-1608", len(c1608) == 1 and c1608[0] == 0x6F871C3F,
      f"0x6fbf1608 全 .text imm32 站={len(c1608)} {[hex(v) for v in c1608]}"
      + "（disp32 站=0x6f871c3f＝REA xrefs 指令起 0x6f871c3d+2 对拍）")
check("S7.census-1640", len(c1640) >= 18,
      f"0x6fbf1640 全 .text imm32 站={len(c1640)}（REA xrefs 18 站对拍）")
check("S7.census-162c", len(c162c) >= 2,
      f"0x6fbf162c 全 .text imm32 站={len(c162c)}（表互斥锁对象，Router 域 40+ 站密布）")
z = list(md.disasm(rb(0x6F86E6F9, 6), 0x6F86E6F9))
check("S7.a1-station", len(z) == 1 and z[0].mnemonic == "mov" and z[0].op_str == "esi, dword ptr [0x6fbf1640]",
      f"0x6f86e6f9∈FUN_6f86e6d9={z[0].mnemonic} {z[0].op_str}（A1 形读站＝walk 起点）")
lock = list(md.disasm(rb(0x6F86E604, 10), 0x6F86E604))
ok = (lock[0].mnemonic == "mov" and lock[0].op_str == "ecx, 0x6fbf162c"
      and lock[1].mnemonic == "call" and lock[1].op_str == "0x6f157840")
check("S7.lock-pair", ok, f"前置锁对@0x6f86e604={lock[0].mnemonic} {lock[0].op_str}; {lock[1].mnemonic} {lock[1].op_str}"
      + "（0x6fbf162c→CALL 0x6f157840 互斥 lock，会话表 0x6fbf1458 同原语 join）")
b1d = rb(0x6F871C3D, 6)
check("S7.1d-station", b1d.hex() in ("8b1d0816bf6f", "a10816bf6f", "8b350816bf6f", "8b3d0816bf6f"),
      f"0x6f871c3d={b1d.hex()}（FUN_6f871bc0 链头读站）")
ctor = insns_at(0x6F86C6E0, 0x60)
vt_game = None
for m, o, _, _ in ctor:
    if m == "mov" and o.startswith("dword ptr [edi], 0x6f"):
        vt_game = int(o.rsplit(", ", 1)[1], 16)
        break
check("S7.ctor-vtable", vt_game is not None and 0x6FA00000 <= vt_game <= 0x6FBFFFFF,
      f"ctor 首窗={'; '.join(f'{m} {o}' for m, o, _, _ in ctor[:5])}; Game::vftable={vt_game:#x}"
      + "（PDB 名 Net::NetRouter::Game::vftable＝0x200 对象类身份）")
if vt_game is not None:
    gcol_va = struct.unpack("<I", rb(vt_game - 4, 4))[0]
    gcol = read_col(gcol_va)
    gn = td_name(gcol["pTD"])
    check("S7.game-td", gn.startswith(".?AUGame"),
          f"Game vtable 0x{vt_game:08x} 前置 COL=[0x{vt_game - 4:08x}]=0x{gcol_va:08x}→pTD 名={gn!r}")
else:
    check("S7.game-td", False, "ctor vtable 站未定位")
ctor_win = insns_at(0x6F86C6E0, 0x180)
te = [f"0x{a:08x}:{o}" for m, o, _, a in ctor_win if m == "mov" and "[edi + 0x1d0]" in o]
check("S7.textra-init", len(te) == 1, f"ctor [+0x1d0]=TExtraInstanceRecycler<Net::SyncEvent>::vftable 写站 {te}")

# ---------------- S8 单写者全形 ----------------
emit("")
emit("== S8 FUN_6f85c620 全形对拍")
w200 = list(md.disasm(rb(0x6F85C65D, 6), 0x6F85C65D))
check("S8.write200", w200[0].mnemonic == "mov" and w200[0].op_str == "dword ptr [esi + 0x200], eax",
      f"[sess+0x200] 写站@0x6f85c65d={w200[0].mnemonic} {w200[0].op_str}")
gate2 = insns_at(0x6F85C643, 0x1c)
ok = (any(m == "cmp" and o == "ebx, edi" for m, o, _, _ in gate2)
      and any(m == "jle" for m, o, _, _ in gate2)
      and any(m == "cmp" and o == "ebx, 7" for m, o, _, _ in gate2)
      and any(m == "jge" for m, o, _, _ in gate2)
      and any(m == "call" and o == "0x6f154d30" for m, o, _, _ in gate2))
check("S8.gates", ok, "旧>新 泵门（cmp ebx,edi/jle）＋旧<7∧新>=7 [0x200] 门（cmp ebx,7/jge）＋CALL 0x6f154d30")
tailb = rb(0x6F85C663, 4)
check("S8.tail", hexs(tailb) == "5f 5e 5b c3", f"尾 4B={hexs(tailb)}（pop edi/pop esi/pop ebx/ret）")

# ---------------- 汇总 ----------------
emit("")
npass = sum(1 for _, ok_, _ in CHECKS if ok_)
emit(f"== 汇总 {npass}/{len(CHECKS)} PASS")
for name, ok_, det in CHECKS:
    if not ok_:
        emit(f"  FAIL {name}  {det}")

body = "\n".join(EMIT_LINES) + "\n"
if "--write" in sys.argv:
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(body)
    print(f"written {SUMMARY_REL} {len(body.encode('utf-8'))}B")
if "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == body.encode("utf-8")
    dig = hashlib.sha256(body.encode()).hexdigest()
    print(f"check {'SAME' if same else 'DIFF'} sha256={dig}")
    sys.exit(0 if same else 1)
else:
    print(body, end="")
nfail = len(CHECKS) - npass
sys.exit(0 if nfail == 0 else 1)
