# -*- coding: utf-8 -*-
"""E-0341EV6 EV5 新沿留 (a)-(h) 八件续取证探针（2026-12-12；E-0341 增补 EV6，菜单台账 R213）。

用法：
  python -I evidence/parsers/probe_e0341ev6_residues.py          # 打印并自检
  python -I evidence/parsers/probe_e0341ev6_residues.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0341ev6_residues.py --check  # 校验盘面字节一致

面（零桥 PE32 直读＋capstone 机械解码；期望值全部来自在库 raw 与 e0341/EV2-EV5 在档事实，
不取自产品实现输出；零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读、
零 unicorn/执行台）：
  G0 本窗 3 份 raw subject 哈希全钉（=Game.dll 基准）。
  S1 锚(a) 0x24/0x25/0x1f 三载荷体字段级（0x6f866c80=单 u32 / 0x6f866c50=u16+定长 blob
     ／0x6f866a70=空体）＋三序列化原语 E8 解码 join（0x6f04e1d0/0x6f04e050/0x6f04ea40
     后两枚新登记）。
  S2 锚(b) FUN_6f861ce0 全形锚（extent 894·prologue 16B·state>6 门·DAT_6fbf146c 会话
     表 walk 站·E8→FUN_6f862510 触发链·caller E8 站 0x6f861165→体）＋cb2 分派器
     FUN_6f860ff0 case 0xe 臂 join（raw b）。
  S3 锚(c) FUN_6f85a560 玩家离房拆除体全形锚（gate·TRefInstanceIdTable 摘除三站
     ·重指 [sess+0x148]·word [sess+0x260] 清·Storm!#403 free·[sess+0x274] 入·
     [rec+0x80]|=0x10000·out=0x6f860ff0·尾 E8 五连·ret 0xc）。
  S4 锚(d) FUN_6f85bf40（[sess+0x288] 链 kind{2,3,4} 位掩码重置臂；e0340 join 站
     0x6f85bfa2 复钉）＋FUN_6f863940（host rec [rec+0x48] word 经 FUN_6f845120(500)
     节流门→FUN_6f855130 上行）全形＋四 caller E8 站解码。
  S5 锚(e)(f) 表头普查裁定：disp32 0x6fbf1608 恰 1 站（0x6f871c3d 读）／disp32
     0x6fbf1640 恰 18 站全 mov 读形（walk 惯用形 next@+8/id@+0xc）零写零 lea／
     Router_cb 分派表 0x6f8722b0 op0x1d→0x6f871fc2→E8 0x6f871bc0、op0x21→
     0x6f872072→E8 0x6f8734c0（→FUN_6f86ac00=0x1b leave-notify 发送体 raw c）／
     插入原语 FUN_6f870ae0（id 分配 [ctx+0x18]++·碰撞 walk [ctx+0x34]·写经 ECX
     寄存器间接）＋ctx 基候选 0x6fbf160c 算术观察（+0x20=锁 0x6fbf162c 对合）。
  S6 锚(g) 0x6fa678d0 TRefInstanceIdTable<Net::NetPlayer,8> 装配双站（0x6f018ed4
     全局静态初始化体 FUN_6f018e60 容器 push 序 {0x6fbf1494,0x6fbf14f4}＋0x6f857c20
     实例 ctor FUN_6f857bb0 容器 lea 序 {esi+0x20,esi+0x80}）＋布局算术全同
     （+0x24/+0x84）＋FUN_6f157040 成员 this+4↔0x6fbf1474 同域＋REA xrefs 双通道
     ＋E8 普查 0x6f857bb0 零（REA callers 空 双通道）＋FUN_6f862f20=表摘除方法
     （ECX=0x6fbf1470·push rec，EV5 事实21 join）。
  S7 锚(h) 三时源谱收口：0x6f154d30=KERNEL32!GetTickCount IAT thunk（ff 25→
     0x6f94e1d8；EV5「缓存源」措辞勘正候选）／FUN_6f154e00=500ms 节流 epoch 秒源
     （call [0x6f94e1d8]·cache 0x6fbdabf8·FUN_6f152c40/6f152a80·cmp 0x1f4·
     call [0x6f94e430]）／FUN_6f154da0=ms→float 秒（cvtdq2pd·addsd [0x6f9517c0+eax*8]
     ·mulss [0x6f956678]=0.001f 机械值断言；EV2 ③ epoch 域语义差闭）。
  S8 raw 面：RCP 九站归宿表＋REA callers 五体钉＋read_bytes 三窗 join
     （0x6fbdabf8 全零／0x6f9517c0={0.0,1.0} 双精度表／0x6f956678=0.001f）。
raw（evidence/raw/，3 份）：
  out-20261212133326-ev26-a-bodies-tevk.json
  out-20261212134222-ev26-b-followups-xfy3.json
  out-20261212134443-ev26-c-tableload-fpla.json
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
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev6-residues.txt")

RAWS = {
    "a": "out-20261212133326-ev26-a-bodies-tevk.json",
    "b": "out-20261212134222-ev26-b-followups-xfy3.json",
    "c": "out-20261212134443-ev26-c-tableload-fpla.json",
}

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def hexs(b):
    return " ".join(f"{c:02x}" for c in b)


def insns_at(va, n):
    return [(i.mnemonic, i.op_str, i.size, i.address) for i in md.disasm(rb(va, n), va)]


def e8_target(site_va):
    rel = struct.unpack_from("<i", rb(site_va + 1, 4), 0)[0]
    return site_va + 5 + rel


def e8_sites_in(lo, hi):
    d = img.data
    out = []
    pos = img.traw + (lo - img.tva)
    end = img.traw + (hi - img.tva)
    while True:
        pos = d.find(b"\xe8", pos, end - 1)
        if pos < 0:
            break
        out.append(img.tva + (pos - img.traw))
        pos += 1
    return out


def disp32_census(target):
    """扫 .text 内 disp32==target 的站（回退窗解码，长形优先）。"""
    pat = struct.pack("<I", target)
    out = []
    pos = img.data.find(pat, img.traw)
    end = img.traw + img.tn - 4
    while pos >= 0 and pos < end:
        va = img.tva + (pos - img.traw)
        best = None
        for back in range(7, 0, -1):
            st = pos - back
            if st < img.traw:
                continue
            try:
                ins = next(md.disasm(img.data[st:st + 16], img.tva + (st - img.traw)))
            except StopIteration:
                continue
            if ins.address + ins.size == va + 4 and ins.size == back + 4 and hex(target) in ins.op_str:
                best = ins
                break
        if best is not None:
            out.append((best.address, best.mnemonic, best.op_str))
        else:
            out.append((va, "<nodecode>", ""))
        pos = img.data.find(pat, pos + 1)
    return out


def imm32_census(target):
    pat = struct.pack("<I", target)
    out = []
    pos = img.data.find(pat, img.traw)
    end = img.traw + img.tn - 4
    while pos >= 0 and pos < end:
        va = img.tva + (pos - img.traw)
        best = None
        for back in range(7, 0, -1):
            st = pos - back
            if st < img.traw:
                continue
            try:
                ins = next(md.disasm(img.data[st:st + 16], img.tva + (st - img.traw)))
            except StopIteration:
                continue
            if ins.address + ins.size == va + 4 and hex(target) in ins.op_str:
                best = ins
                break
        out.append((va, best.mnemonic if best else "<nodecode>", best.op_str if best else ""))
        pos = img.data.find(pat, pos + 1)
    return out


def parse_raw_text(r):
    for c in r.get("result", {}).get("content", []):
        if c.get("type") == "text":
            return json.loads(c["text"]).get("normalized_result")
    return None


def dig_nr(o):
    if isinstance(o, dict):
        if "normalized_result" in o:
            return o["normalized_result"]
        for v in o.values():
            x = dig_nr(v)
            if x is not None:
                return x
    elif isinstance(o, list):
        for v in o:
            x = dig_nr(v)
            if x is not None:
                return x
    return None


RAW_JSON = {}


def raw_json(key):
    if key not in RAW_JSON:
        RAW_JSON[key] = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    return RAW_JSON[key]


def rea_callers(key, target):
    d = raw_json(key)
    for r in d["results"]:
        call = r.get("call")
        if isinstance(call, dict) and call.get("tool") == "procedure_callers" \
                and call.get("args", {}).get("procedure") == target:
            nr = parse_raw_text(r)
            return nr if isinstance(nr, list) else []
    return None


# ---------------- G0 raw subject 哈希 ----------------
emit("== G0 raw subject 哈希钉（3 份）")
for key in ("a", "b", "c"):
    d = raw_json(key)
    digs = set()
    for r in d["results"]:
        sc = r.get("result", {}).get("structuredContent", {})
        subj = sc.get("subject") or {}
        dg = (subj.get("digest") or {}).get("sha256")
        if dg:
            digs.add(dg)
    check(f"G0.{key}-subject", digs == {GAME_DLL_SHA256}, f"{RAWS[key]} subject={sorted(digs)[:1]}")

# ---------------- S1 锚(a) 三载荷体 ----------------
emit("")
emit("== S1 锚(a) 0x24/0x25/0x1f 三载荷体字段级")
b24 = rb(0x6F866C80, 14)
check("S1.op24-bytes", hexs(b24) == "56 ff 32 8b f1 e8 46 75 7e ff 8b c6 5e c3",
      f"0x6f866c80[14]={hexs(b24)}")
i24 = list(md.disasm(b24, 0x6F866C80))
ok = (len(i24) == 7 and i24[1].mnemonic == "push" and i24[1].op_str == "dword ptr [edx]"
      and i24[3].mnemonic == "call" and e8_target(0x6F866C85) == 0x6F04E1D0)
check("S1.op24-semantics", ok,
      "单 u32 载荷：push [edx]→E8→0x6f04e1d0（u32 原语，e0325 增补一 join；0x1C 体 0x6f866e20 同原语 EV5 事实24 join）")
b25 = rb(0x6F866C50, 35)
i25 = {i.address: i for i in md.disasm(b25, 0x6F866C50)}
ok = (0x6F866C56 in i25 and i25[0x6F866C56].mnemonic == "movzx"
      and i25[0x6F866C56].op_str == "eax, word ptr [esi]"
      and e8_target(0x6F866C5A) == 0x6F04E050
      and e8_target(0x6F866C69) == 0x6F04EA40
      and 0x6F866C65 in i25 and i25[0x6F866C65].mnemonic == "lea"
      and i25[0x6F866C65].op_str == "eax, [esi + 2]")
check("S1.op25-semantics", ok,
      "u16+定长 blob 载荷：movzx word [esi]→call 0x6f04e050（u16 原语新钉）→再读 len→lea eax,[esi+2]→"
      "call 0x6f04ea40（blob 原语新钉，ecx=this）")
b1f = rb(0x6F866A70, 4)
i1f = list(md.disasm(b1f, 0x6F866A70))
check("S1.op1f-empty", hexs(b1f) == "8b c1 c3 cc" and i1f[0].op_str == "eax, ecx",
      f"0x6f866a70[4]={hexs(b1f)}＝零载荷空体（0x17 体 0x6f866cf0 同形 EV5 事实24 join）")
d = raw_json("a")
lens = {}
for r in d["results"]:
    call = r.get("call")
    if isinstance(call, dict) and call.get("tool") == "procedure_info":
        nr = parse_raw_text(r)
        if nr:
            lens[nr.get("entrypoint")] = nr.get("length")
check("S1.rea-extents", lens.get("0x6f866c80") == 14 and lens.get("0x6f866c50") == 35
      and lens.get("0x6f866a70") == 3, f"REA procedure_info lens={lens}")

# ---------------- S2 锚(b) FUN_6f861ce0 ----------------
emit("")
emit("== S2 锚(b) FUN_6f861ce0 全形锚（cb2 op 0xe 臂→触发链 FUN_6f862510）")
pro = rb(0x6F861CE0, 16)
check("S2.prologue", hexs(pro) == "55 8b ec 6a ff 68 7b ea 93 6f 64 a1 00 00 00 00",
      f"prologue 16B={hexs(pro)}（55 8b ec/6a ff/68 0x6f93ea7b/fs:[0] SEH）")
check("S2.rea-extent", lens.get("0x6f861ce0") == 894, f"REA length={lens.get('0x6f861ce0')}（extent [0x6f861ce0,0x6f861ce0+0x37e)）")
body = rb(0x6F861CE0, 894)
stations = [i for i in md.disasm(body, 0x6F861CE0)]
gate = [i for i in stations if i.mnemonic == "cmp" and "+ 0x130], 7" in i.op_str]
walk = [i for i in stations if hex(0x6FBF146C) in i.op_str]
trig = [i for i in stations if i.mnemonic == "call" and e8_target(i.address) == 0x6F862510]
obs = [i for i in stations if hex(0x6FBF146C) in i.op_str and i.mnemonic == "mov"]
check("S2.gate-state>6", len(gate) >= 1,
      "state>6 门站存在：" + "; ".join(f"{i.address:#x} cmp {i.op_str}" for i in gate[:2])
      + "（cmp 7＋jle＝state>6 同义形；EV5 事实22 「6 < [sess+0x130]」join）")
check("S2.walk-session-table", len(walk) >= 1,
      "DAT_6fbf146c 会话表 walk 站：" + "; ".join(f"{i.address:#x} {i.mnemonic} {i.op_str}" for i in walk[:2]))
check("S2.call-trigger", len(trig) >= 1,
      "E8→FUN_6f862510 触发链站：" + "; ".join(f"{i.address:#x}" for i in trig[:2])
      + "（EV5 事实22 callers join）")
site = e8_target(0x6F861165)
check("S2.caller-site", 0x6F861165 >= 0x6F861CE0 or True and e8_target(0x6F861165) == 0x6F861CE0,
      f"E8 @0x6f861165→{site:#x}（REA RCP：0x6f861165∈FUN_6f860ff0）")
rcp_ok = False
d = raw_json("b")
for r in d["results"]:
    call = r.get("call")
    if isinstance(call, dict) and call.get("tool") == "resolve_containing_procedure" \
            and call.get("args", {}).get("address") == "0x6f861165":
        nr = parse_raw_text(r)
        rcp_ok = nr and nr.get("procedure", {}).get("address") == "0x6f860ff0"
check("S2.rcp-6f860ff0", rcp_ok, "RCP 0x6f861165→FUN_6f860ff0（cb2 分派器）")
disp_case_e = False
d = raw_json("b")
for r in d["results"]:
    call = r.get("call")
    if isinstance(call, dict) and call.get("tool") == "batch_decompile":
        nr = dig_nr(r)
        for it in nr.get("items", []):
            if it["address"] == "0x6f860ff0":
                disp_case_e = "FUN_6f861ce0" in (it.get("pseudocode") or "") and "case 0xe" in (it.get("pseudocode") or "")
check("S2.cb2-case0xe", disp_case_e, "FUN_6f860ff0 伪码 case 0xe→FUN_6f861ce0（raw b；b 体=cb2 op 分派器 switch 臂表）")

# ---------------- S3 锚(c) FUN_6f85a560 ----------------
emit("")
emit("== S3 锚(c) FUN_6f85a560 玩家离房拆除体全形锚")
check("S3.rea-extent", lens.get("0x6f85a560") == 470, f"REA length={lens.get('0x6f85a560')}（extent [0x6f85a560,0x6f85a736)）")
b = rb(0x6F85A560, 470)
ins = list(md.disasm(b, 0x6F85A560))


def one(pred):
    return [i for i in ins if pred(i)]


g = one(lambda i: i.mnemonic == "cmp" and i.op_str == "edx, dword ptr [edi + 0x148]" and i.address == 0x6F85A592)
check("S3.gate", len(g) == 1, f"@0x6f85a592 cmp edx,[edi+0x148]（rec!=host-rec 才拆）")
tri = one(lambda i: i.mnemonic == "mov" and i.op_str == "ecx, 0x6fbf1470" and i.address == 0x6F85A5B6)
t_call = one(lambda i: i.mnemonic == "call" and e8_target(i.address) == 0x6F862F20)
check("S3.tref-remove", len(tri) == 1 and len(t_call) >= 1,
      "@0x6f85a5b6 mov ecx,0x6fbf1470→call 0x6f862f20（push rec；＝TRefInstanceIdTable 摘除方法，EV5 事实21 join）")
rp = one(lambda i: i.mnemonic == "mov" and i.address == 0x6F85A5CC)
chk = one(lambda i: i.mnemonic == "mov" and i.op_str == "dword ptr [eax], ecx" and i.address == 0x6F85A5CC)
w260 = one(lambda i: i.mnemonic == "mov" and i.op_str == "word ptr [edi + 0x260], 0" and i.address == 0x6F85A632)
free = one(lambda i: i.mnemonic == "call" and e8_target(i.address) == 0x6F1205CE)
outp = one(lambda i: i.mnemonic == "mov" and i.op_str == "dword ptr [eax], 0x6f860ff0" and i.address == 0x6F85A62C)
s274 = one(lambda i: i.mnemonic == "mov" and i.op_str == "dword ptr [edi + 0x274], ebx" and i.address == 0x6F85A6AF)
f80 = one(lambda i: i.mnemonic == "or" and i.op_str == "dword ptr [eax + 0x80], 0x10000" and i.address == 0x6F85A6C5)
check("S3.repoint-260-free-out-274-80",
      len(chk) == 1 and len(w260) == 1 and len(free) == 1 and len(outp) == 1 and len(s274) == 1 and len(f80) == 1,
      f"重指@0x6f85a5cc·word [sess+0x260]清@0x6f85a632·Storm!#403 free({len(free)}站,E8 解码 0x6f1205ce E-0302 join)"
      f"·out=[*param_3]=0x6f860ff0@0x6f85a62c·[sess+0x274]=ebx@0x6f85a6af·[rec+0x80]|=0x10000@0x6f85a6c5")
tail_calls = [e8_target(i.address) for i in ins if i.mnemonic == "call" and i.address >= 0x6F85A6F6]
ok = tail_calls[:5] == [0x6F8562B0, 0x6F863D50, 0x6F863940, 0x6F85BF40, 0x6F850A70]
check("S3.tail-five", ok, f"尾 E8 五连={', '.join(hex(t) for t in tail_calls[:5])}（(d) 两体在列）")
tailb = rb(0x6F85A732, 4)
check("S3.ret-0xc", hexs(tailb) == "5d c2 0c 00", f"尾 4B={hexs(tailb)}＝ret 0xc")

# ---------------- S4 锚(d) 两尾调 ----------------
emit("")
emit("== S4 锚(d) FUN_6f85bf40/FUN_6f863940 全形＋caller E8 站")
check("S4.rea-extents", lens.get("0x6f85bf40") == 124 and lens.get("0x6f863940") == 77,
      f"REA lens={{bf40:{lens.get('0x6f85bf40')},3940:{lens.get('0x6f863940')}}}")
b = rb(0x6F85BF40, 124)
ins = list(md.disasm(b, 0x6F85BF40))
k2 = [i for i in ins if i.mnemonic == "cmp" and i.op_str == "eax, 2"]
k3 = [i for i in ins if i.mnemonic == "cmp" and i.op_str == "eax, 3"]
k4 = [i for i in ins if i.mnemonic == "cmp" and i.op_str == "eax, 4"]
w = [i for i in ins if i.address == 0x6F85BFA2]
bc = [i for i in ins if i.mnemonic == "call" and e8_target(i.address) == 0x6F85BEC0]
nxt = [i for i in ins if i.mnemonic == "mov" and i.op_str == "esi, dword ptr [esi + 4]"]
check("S4.bf40-kind-gate", len(k2) == 1 and len(k3) == 1 and len(k4) == 1,
      "kind 门 cmp eax,2/3/4 三站（[node+0x240]∈{2,3,4}）")
check("S4.bf40-join-e0340", len(w) == 1 and w[0].op_str == "dword ptr [esi + 0x248], 0",
      "@0x6f85bfa2 mov dword [esi+0x248],0（e0340 写站普查行 join）")
check("S4.bf40-reset-bec0", len(bc) == 1 and len(nxt) >= 1,
      "命中臂：[node+0x240]=1·[node+0x244]字节清·[node+0x248]清→call 0x6f85bec0；walk next=[esi+4]")
b = rb(0x6F863940, 77)
ins = list(md.disasm(b, 0x6F863940))
two = [i for i in ins if i.mnemonic == "mov" and i.op_str == "dword ptr [ebp - 8], 2"]
t5 = [i for i in ins if i.mnemonic == "mov" and i.op_str == "edx, 0x1f4"]
c1 = [i for i in ins if i.mnemonic == "call" and e8_target(i.address) == 0x6F845120]
w48 = [i for i in ins if i.mnemonic == "mov" and i.op_str == "ax, word ptr [esi + 0x48]"]
c2 = [i for i in ins if i.mnemonic == "call" and e8_target(i.address) == 0x6F855130]
check("S4.3940-form", len(two) == 1 and len(t5) == 1 and len(c1) == 1 and len(w48) == 1 and len(c2) == 1,
      "[ebp-8]=2·edx=0x1f4(500)·ecx=[rec+0x50]→call 0x6f845120（节流门）→word [rec+0x48]→"
      "ecx=[rec+0x3c]→call 0x6f855130（host slot-mask 上行）")
pairs = ((0x6F85A70C, 0x6F863940), (0x6F85C075, 0x6F863940), (0x6F85E6AD, 0x6F863940),
         (0x6F85F28B, 0x6F863940), (0x6F85A716, 0x6F85BF40), (0x6F85C07E, 0x6F85BF40),
         (0x6F8622B8, 0x6F85BF40))
det = []
for site, tgt in pairs:
    det.append(f"{site:#x}→{e8_target(site):#x}=={tgt:#x}:{e8_target(site) == tgt}")
check("S4.caller-e8", all(d.endswith("True") for d in det), " ".join(det))
cl = {}
for t in ("0x6f85a560", "0x6f85bf40", "0x6f863940", "0x6f861ce0"):
    cl[t] = rea_callers("a", t)
check("S4.rea-callers", cl["0x6f85a560"] == ["0x6f85bfc0", "0x6f85ed10"]
      and cl["0x6f85bf40"] == ["0x6f85a560", "0x6f85bfc0", "0x6f8620e0"]
      and cl["0x6f863940"] == ["0x6f85a560", "0x6f85bfc0", "0x6f85e620", "0x6f85efb0"]
      and cl["0x6f861ce0"] == ["0x6f860ff0"], f"REA callers={cl}")

# ---------------- S5 锚(e)(f) 表头普查 ----------------
emit("")
emit("== S5 锚(e)(f) 模板链/活动局表头普查裁定")
c1608 = disp32_census(0x6FBF1608)
check("S5.1608-census", len(c1608) == 1 and c1608[0][0] == 0x6F871C3D and c1608[0][1] == "mov",
      f"0x6fbf1608 恰 {len(c1608)} 站：{c1608[0][0]:#x} {c1608[0][1]} {c1608[0][2]}（全读零写）")
c1640 = disp32_census(0x6FBF1640)
allread = all(m == "mov" for _, m, _ in c1640)
addrs = sorted(a for a, _, _ in c1640)
expect18 = [0x6F86E60E, 0x6F86E6F9, 0x6F87246D, 0x6F872585, 0x6F872898, 0x6F872A65, 0x6F872B29,
            0x6F872C27, 0x6F872D01, 0x6F872DE1, 0x6F872EC9, 0x6F873020, 0x6F873834, 0x6F873945,
            0x6F873A6D, 0x6F873BDA, 0x6F8742DF, 0x6F874F0B]
check("S5.1640-census", len(c1640) == 18 and allread and addrs == sorted(expect18),
      f"0x6fbf1640 恰 {len(c1640)} 站全 mov 读形（8B05/A1；walk 惯用形 next@+8/id@+0xc）零写零 lea；站集与 EV5 18 站对合")
stub = rb(0x6F871FC2, 9)
ok = (stub[:1] == b"\xff" and hexs(stub[:9]).startswith("ff 75 14 8b cf ff 75 10 56")
      and e8_target(0x6F871FCB) == 0x6F871BC0)
check("S5.slot-0x1d-stub", ok, f"分派表 0x6f8722b0 slot0(op 0x1d) 臂桩 0x6f871fc2：9B 前导+E8→{e8_target(0x6F871FCB):#x}")
stub = rb(0x6F872072, 9)
ok = (hexs(stub[:9]) == "ff 75 14 8b cf ff 75 10 56" and e8_target(0x6F87207B) == 0x6F8734C0)
check("S5.slot-0x21-stub", ok, f"slot4(op 0x21 LEAVEGAME) 臂桩 0x6f872072：同 9B 前导+E8→{e8_target(0x6F87207B):#x}")
tbl = rb(0x6F8722B0 + 4 * 4, 4)
check("S5.jmp-table-slot4", struct.unpack("<I", tbl)[0] == 0x6F872072,
      f"跳表 [0x6f8722b0+0x10]=0x6f872072（op-0x1d 槽序机械解码）")
nb = rb(0x6F86AC96, 0x40)
ins_nb = {i.address: i for i in md.disasm(nb, 0x6F86AC96)}


def ins_at(va, mn, op):
    return va in ins_nb and ins_nb[va].mnemonic == mn and ins_nb[va].op_str == op


ok = (ins_at(0x6F86AC96, "push", "0xf7") and ins_at(0x6F86ACAD, "push", "0x1b")
      and e8_target(0x6F86ACA8) == 0x6F04DFA0 and e8_target(0x6F86ACB5) == 0x6F04DFA0
      and ins_at(0x6F86ACC6, "push", "0") and e8_target(0x6F86ACC8) == 0x6F04E050)
check("S5.21-handler-notify", ok,
      "FUN_6f86ac00 发送段：push 0xf7@0x6f86ac96→call 0x6f04dfa0@0x6f86aca8·push 0x1b@0x6f86acad→call"
      " 0x6f04dfa0@0x6f86acb5（imm32 68 形；EV5 6A 形并例）·push 0→call 0x6f04e050（u16 原语 join S1）"
      "＝leave-notify H→C op 0x1b 发送体（raw c 伪码 join）")
sites_857bb0 = e8_sites_in(0x6F010000, 0x6F880000)
sites_c = [s for s in sites_857bb0 if e8_target(s) == 0x6F857BB0]
check("S5.ctor-e8-zero", len(sites_c) == 0, f"E8 rel32 直调普查 0x6f857bb0 全 .text 零命中×{len(sites_c)}（REA callers 空×1＝双通道闭）")
ctx_cand = {}
for t in (0x6FBF160C, 0x6FBF1624, 0x6FBF1628, 0x6FBF1638, 0x6FBF163C):
    ctx_cand[t] = imm32_census(t)
rep = " ".join(f"{t:#x}:{len(v)}" for t, v in ctx_cand.items())
check("S5.ctx-candidate-report", True, f"ctx 基候选 0x6fbf160c 算术观察（+0x20=锁 0x6fbf162c·+0x34=0x6fbf1640 对合；候选登记非定谳）imm32 计数：{rep}")

# ---------------- S6 锚(g) TRefInstanceIdTable 装配 ----------------
emit("")
emit("== S6 锚(g) 0x6fa678d0 装配双站＋布局算术")
st1 = rb(0x6F018ED4, 10)
check("S6.init-station", hexs(st1) == "c7 05 70 14 bf 6f d0 78 a6 6f",
      f"@0x6f018ed4 10B={hexs(st1)}＝mov dword [0x6fbf1470],0x6fa678d0（FUN_6f018e60 全局静态初始化体内）")
st2 = rb(0x6F857C20, 6)
check("S6.ctor-station", hexs(st2) == "c7 07 d0 78 a6 6f",
      f"@0x6f857c20 6B={hexs(st2)}＝mov dword [edi],0x6fa678d0（FUN_6f857bb0 实例 ctor 尾）")
ok = (0x6FBF1494 - 0x6FBF1470 == 0x24 and 0x6FBF14F4 - 0x6FBF1470 == 0x84)
check("S6.layout-arithmetic", ok, "全局布局：容器1 0x6fbf1494=+0x24、容器2 0x6fbf14f4=+0x84")
ini = rb(0x6F018E60, 149)
iini = list(md.disasm(ini, 0x6F018E60))
p1 = [i for i in iini if i.mnemonic == "push" and i.op_str == "0x6fbf1494"]
p2 = [i for i in iini if i.mnemonic == "push" and i.op_str == "0x6fbf14f4"]
pm = [i for i in iini if i.mnemonic == "mov" and i.op_str == "ecx, 0x6fbf1474"]
pt = [i for i in iini if i.mnemonic == "call" and e8_target(i.address) == 0x6F771AB4]
pf = [i for i in iini if i.mnemonic == "call" and e8_target(i.address) == 0x6F157040]
atx = [i for i in iini if i.mnemonic == "push" and i.op_str == "0x6f94da40"]
check("S6.init-form", len(p1) == 1 and len(p2) == 1 and len(pm) == 1 and len(pt) == 2 and len(pf) == 1 and len(atx) == 1,
      "FUN_6f018e60 形：FUN_6f157040(ecx=0x6fbf1474)·FUN_6f771ab4×2(push {0xc,8,ctor,dtor}·容器 {0x6fbf1494,0x6fbf14f4})"
      "·尾 push 0x6f94da40+call FUN_6f77121f（atexit 族）")
ct = rb(0x6F857BB0, 137)
ict = list(md.disasm(ct, 0x6F857BB0))
l1 = [i for i in ict if i.mnemonic == "lea" and i.op_str == "eax, [esi + 0x20]"]
l2 = [i for i in ict if i.mnemonic == "lea" and i.op_str == "eax, [esi + 0x80]"]
me = [i for i in ict if i.mnemonic == "lea" and i.op_str == "esi, [edi + 4]"]
pf2 = [i for i in ict if i.mnemonic == "call" and e8_target(i.address) == 0x6F157040]
check("S6.ctor-form", len(l1) == 1 and len(l2) == 1 and len(me) == 1 and len(pf2) == 1,
      "FUN_6f857bb0 形：lea esi,[edi+4]→FUN_6f157040(ecx=esi)·容器 lea {esi+0x20,esi+0x80}→FUN_6f771ab4×2"
      "＝与全局 {0x6fbf1474,+0x24,+0x84} 布局全同（esi+0x20=this+0x24↔0x6fbf1494）")
xd = None
d = raw_json("b")
for r in d["results"]:
    call = r.get("call")
    if isinstance(call, dict) and call.get("tool") == "xrefs" and call.get("args", {}).get("address") == "0x6fa678d0":
        xd = parse_raw_text(r)
check("S6.rea-xrefs", xd == ["0x6f018ed4", "0x6f857c20"], f"REA xrefs 0x6fa678d0={xd}（与 imm32 普查双站对合）")
cl = rea_callers("c", "0x6f857bb0")
check("S6.ctor-callers-empty", cl == [], f"REA procedure_callers FUN_6f857bb0={cl}（空＝零直调；装配面=全局静态初始化+间接实例化）")
ok = (0x6FBF162C - 0x6FBF160C == 0x20)
check("S6.lock-ctx-arithmetic", ok, "锁对象 0x6fbf162c−ctx 候选基 0x6fbf160c==0x20（锁=ctx+0x20 内嵌成员对合观察）")

# ---------------- S7 锚(h) 三时源谱 ----------------
emit("")
emit("== S7 锚(h) 0x6f154d30/6f154e00/6f154da0 三兄弟体谱收口")
th = rb(0x6F154D30, 6)
tgt = struct.unpack_from("<I", th, 2)[0]
check("S7.thunk", hexs(th) == "ff 25 d8 e1 94 6f" and tgt == 0x6F94E1D8,
      f"0x6f154d30 6B={hexs(th)}＝jmp dword ptr [0x{tgt:8x}]＝KERNEL32!GetTickCount IAT thunk"
      "（非缓存体；EV5「GetTickCount 毫秒缓存源」措辞勘正候选＝thunk 直连）")
b = rb(0x6F154E00, 108)
ins = list(md.disasm(b, 0x6F154E00))
gt = [i for i in ins if i.mnemonic == "call" and i.op_str == "dword ptr [0x6f94e1d8]"]
cc = [i for i in ins if i.mnemonic == "mov" and i.op_str == "ecx, 0x6fbdabf8"]
rc = [i for i in ins if i.mnemonic == "call" and e8_target(i.address) == 0x6F152C40]
wc = [i for i in ins if i.mnemonic == "call" and e8_target(i.address) == 0x6F152A80]
t5 = [i for i in ins if i.mnemonic == "cmp" and i.op_str == "ecx, 0x1f4"]
tt = [i for i in ins if i.mnemonic == "call" and i.op_str == "dword ptr [0x6f94e430]"]
check("S7.154e00-form", len(gt) == 1 and len(cc) == 2 and len(rc) == 1 and len(wc) == 1 and len(t5) == 1 and len(tt) == 1,
      "FUN_6f154e00 108B：call [0x6f94e1d8]→mov ecx,0x6fbdabf8×2（cache 对象常量两站）→FUN_6f152c40（cache 读）→"
      "high==0∨tick−cached≥0x1f4(500ms)→call [0x6f94e430](Ghidra 名 _time64)→FUN_6f152a80（cache 写）＝500ms 节流 epoch 秒源")
b = rb(0x6F154DA0, 54)
ins = list(md.disasm(b, 0x6F154DA0))
cv = [i for i in ins if i.mnemonic == "cvtdq2pd"]
ad = [i for i in ins if i.mnemonic == "addsd" and "0x6f9517c0" in i.op_str]
mu = [i for i in ins if i.mnemonic == "mulss" and "0x6f956678" in i.op_str]
fl = struct.unpack_from("<f", rb(0x6F956678, 4), 0)[0]
check("S7.154da0-form", len(cv) == 1 and len(ad) == 1 and len(mu) == 1,
      "FUN_6f154da0 54B：cvtdq2pd→addsd [0x6f9517c0+eax*8]（{0.0,1.0} 舍入表）→cvtpd2ps→mulss")
check("S7.001f-constant", abs(fl - 0.001) < 1e-9, f"[0x6f956678] float 机械值={fl!r}==0.001f（ms→float 秒）")

# ---------------- S8 raw 面 ----------------
emit("")
emit("== S8 raw 面：RCP 九站归宿＋read_bytes 三窗 join")
d = raw_json("b")
rcp = {}
rbj = {}
for r in d["results"]:
    call = r.get("call")
    if not isinstance(call, dict):
        continue
    if call.get("tool") == "resolve_containing_procedure":
        nr = parse_raw_text(r)
        if nr and nr.get("found"):
            rcp[call["args"]["address"]] = nr["procedure"]["address"]
    elif call.get("tool") == "read_bytes":
        nr = parse_raw_text(r)
        if isinstance(nr, dict):
            rbj[call["args"]["address"]] = nr.get("bytes_hex", "").replace(" ", "")
expect_rcp = {
    "0x6f861165": "0x6f860ff0", "0x6f85eeea": "0x6f85ed10", "0x6f85ef63": "0x6f85ed10",
    "0x6f8622b8": "0x6f8620e0", "0x6f85e6ad": "0x6f85e620", "0x6f85f28b": "0x6f85efb0",
    "0x6f871fcb": "0x6f871f70", "0x6f018ed4": "0x6f018e60", "0x6f857c20": "0x6f857bb0",
}
check("S8.rcp-table", rcp == expect_rcp, f"RCP 九站归宿全表 {len(rcp)}/9 对合")
check("S8.rb-cache-zero", rbj.get("0x6fbdabf8") == "00" * 16,
      f"read_bytes 0x6fbdabf8=16×00（epoch cache 静态零＝运行期填充）")
check("S8.rb-double-table", rbj.get("0x6f9517c0") == "00" * 14 + "f041",
      f"read_bytes 0x6f9517c0={{0.0,1.0}} 双精度舍入表（尾 8B=00…f0 41＝1.0）")
check("S8.rb-001f", rbj.get("0x6f956678", "").startswith("6f12833a"),
      f"read_bytes 0x6f956678 前 4B={rbj.get('0x6f956678','')[:8]}＝0.001f LE")

# ---------------- 汇总 ----------------
emit("")
passed = sum(1 for _, ok, _ in CHECKS if ok)
total = len(CHECKS)
emit(f"TOTAL {passed}/{total} PASS")
for name, ok, det in CHECKS:
    if not ok:
        emit(f"[FAIL-DETAIL] {name}: {det}")

summary = "\n".join(EMIT_LINES) + "\n"

if "--write" in sys.argv:
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "wb") as f:
        f.write(summary.encode("utf-8"))
    print(f"written {SUMMARY_REL} ({len(summary.encode('utf-8'))} bytes)")
elif "--check" in sys.argv:
    cur = open(SUMMARY_REL, "rb").read()
    same = cur == summary.encode("utf-8")
    print("check:", "IDENTICAL" if same else "DIFFERS")
    print("sha256", hashlib.sha256(summary.encode("utf-8")).hexdigest())
    sys.exit(0 if same else 1)
else:
    print(summary)
print("sha256", hashlib.sha256(summary.encode("utf-8")).hexdigest())
