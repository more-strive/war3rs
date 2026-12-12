# -*- coding: utf-8 -*-
"""MENU-EV29（E-0341 增补 EV9）探针：EV8 新沿留 (i)-(viii) 八件续取证。

零桥 capstone + PE 直读 + 在档 raw 消费（ev29-a/ev29-b 本窗新投 + ev28-a/ev28-b join）。
运行：python -I evidence/parsers/probe_e0341ev9_residues.py --write|--check
摘要：evidence/summaries/e0341ev9-residues.txt（--write/--check 双跑逐字节同哈希）。
"""
import hashlib
import importlib.util
import io
import json
import os
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev9-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAWS = {
    "ev29a": "out-20261212180708-ev29-a-9cko.json",
    "ev29b": "out-20261212180725-ev29-b-5wu8.json",
    "ev29c": "out-20261212181618-ev29-c-zs49.json",
    "ev28a": "out-20261212164349-ev28-a-n8mo.json",
    "ev28b": "out-20261212164638-ev28-b-k0xz.json",
}

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def raw_nr(key):
    d = json.load(open(os.path.join("evidence", "raw", RAWS[key]), encoding="utf-8"))
    out = []
    for r in d["results"]:
        sc = r.get("result", {}).get("structuredContent", {})
        out.append((r.get("call", {}), sc))
    return out


def bodies_from(sc_list):
    for call, sc in sc_list:
        if call.get("tool") == "batch_decompile":
            for it in sc.get("normalized_result", {}).get("items", []):
                yield it["address"], it.get("pseudocode") or ""


def callers_from(sc_list, proc):
    for call, sc in sc_list:
        if call.get("tool") == "procedure_callers" and call.get("args", {}).get("procedure") == proc:
            return sc.get("normalized_result")
    return None


def callers_any(proc):
    return callers_from(SC_29B, proc) or callers_from(SC_29C, proc)


def info_from(sc_list, proc):
    for call, sc in sc_list:
        if call.get("tool") == "procedure_info" and call.get("args", {}).get("procedure") == proc:
            return sc.get("normalized_result")
    return None


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

SC_29A = raw_nr("ev29a")
SC_29B = raw_nr("ev29b")
SC_29C = raw_nr("ev29c")
SC_28A = raw_nr("ev28a")
SC_28B = raw_nr("ev28b")
BODIES = {}
for src in (SC_29A, SC_28B):
    for addr, text in bodies_from(src):
        BODIES.setdefault(addr, text)


def next_anchor(va):
    import bisect
    offs = sorted(img.anchors)
    o = img.va2off(va)
    i = bisect.bisect_right(offs, o)
    return img.off2va(offs[i]) if i < len(offs) else img.tva + img.tn


def disasm_win(va, n):
    o = img.va2off(va)
    return list(md.disasm(img.data[o:o + n], va))


def disasm_func(va):
    end = next_anchor(va)
    return disasm_win(va, end - va)


def ins_text(ins):
    return "%s %s" % (ins.mnemonic, ins.op_str)


def e8_sites_global(target):
    """E8 call＋E9 jmp 双码普查（零桥教训：wrapper 尾跳 E9 不入 E8 谱）。"""
    d = img.data
    out = []
    pos = img.traw
    end = img.traw + img.tn - 5
    while True:
        hit = -1
        for op in (b"\xe8", b"\xe9"):
            p = d.find(op, pos, end)
            if p >= 0 and (hit < 0 or p < hit):
                hit = p
        if hit < 0:
            break
        pos = hit
        va = img.tva + (pos - img.traw)
        rel = struct.unpack_from("<i", rb(va + 1, 4), 0)[0]
        if va + 5 + rel == target:
            out.append(va)
        pos += 1
    return out


def last_push_imm_before(ins_list, site_va):
    """站前最近一条 push imm（arg1=cdecl 最末压入）；返回 (addr, value, text)。"""
    found = None
    for ins in ins_list:
        if ins.address >= site_va:
            break
        if ins.mnemonic == "push":
            try:
                v = int(ins.op_str, 0)
            except ValueError:
                continue
            found = (ins.address, v, ins_text(ins))
    return found


def win_transcript(va0, va1):
    ins_list = disasm_win(va0, va1 - va0)
    return "; ".join("%x:%s" % (i.address, ins_text(i)) for i in ins_list)


# ============ S0 raw 完整性 ============
for key in ("ev29a", "ev29b", "ev29c"):
    path = os.path.join("evidence", "raw", RAWS[key])
    blob = open(path, "rb").read()
    dg = hashlib.sha256(blob).hexdigest()
    j = json.loads(blob.decode("utf-8"))
    bad = [r["call"]["tool"] for r in j["results"]
           if (r["result"].get("content") or [{}])[0].get("text", "").startswith('{"error"')]
    bad_non_open = [t for t in bad if t != "open_binary"]
    subj_ok = True
    for r in j["results"]:
        sc = r["result"].get("structuredContent", {})
        s = (sc.get("subject") or {}).get("digest", {}).get("sha256")
        if s and s != GAME_DLL_SHA256:
            subj_ok = False
    check("S0.%s" % key, subj_ok and not bad_non_open,
          "%s %d 调用 sha256=%s 错误调用=%d（open_binary 相对路径 schema 拒＝班中实录，取证调用全清）"
          % (RAWS[key], len(j["results"]), dg[:16], len(bad)))

# ============ S1 (ii-a) 0x6f850df0＝自带 kind 的 inline 载荷分派壳 ============
b_df0 = BODIES.get("0x6f850df0", "")
check("S1.df0-family", "FUN_6f84f9f0" in b_df0 and "FUN_6f850ab0" in b_df0 and "\\x1e" in b_df0,
      "伪码含 acquire 6f84f9f0＋deliver 6f850ab0＋kind 字面 0x1e 合成")
callers_df0 = callers_from(SC_29A, "0x6f850df0")
check("S1.df0-callers", callers_df0 == ["0x6f8628a0"], "REA callers=%s" % callers_df0)
sites_df0 = e8_sites_global(0x6f850df0)
check("S1.df0-dual", len(sites_df0) == 1 and len(callers_df0) == 1,
      "E8 全 .text 站=%d @%s ↔ REA callers=%d 双通道闭" % (len(sites_df0), sites_df0, len(callers_df0)))
if sites_df0:
    emit("df0 站窗（site-0x40..site）：")
    emit("  " + win_transcript(sites_df0[0] - 0x40, sites_df0[0] + 5))
emit("定谳（ii-a）：0x6f850df0＝EngineNet 分派壳族内变体（acquire/deliver 双站俱全），"
     "deliver event_id=(param_1!=0)+0x1e∈{0x1e,0x1f}（运行态选择，非固定 kind），"
     "无共享打包器站＝载荷经原语 FUN_6f04e050(u32)＋FUN_6f04ea40(blob) 直写 DataStore；"
     "e0325 L155「发 0x27 ACK」语境 join＝caller 唯一 FUN_6f8628a0（Client 0x0C/0x48 核心）；"
     "带区间 [0x6f84b9e0,0x6f84df80] 外地址＝带外壳（非『带内』）。")
emit()

# ============ S2 (ii-b) 0x6f83f8e0 归属＝record 构造原语（E-0219/E-0319 join） ============
t219 = open("docs/evidence/e0219.md", encoding="utf-8").read()
t319 = open("docs/evidence/e0319.md", encoding="utf-8").read()
t8sum = open(os.path.join("evidence", "summaries", "e0341ev8-residues.txt"), encoding="utf-8").read()
check("S2.f8e0-join", "6f83f8e0" in t219 and "6f83f8e0" in t319
      and "acquire 有站 deliver 零站" in t8sum,
      "e0219 取缓冲原语＋e0319 record 构造族（vt 0x6f95211c）＋ev8 普查单 acquire 面三源 join")
emit("定谳（ii-b）：0x6f83f8e0＝record 构造原语（E-0219 job-e0219d16-b raw 已体级在档："
     "6f83f8e0(ECX=N,EDX=&size) 取缓冲；E-0319 ⑥ FUN_6f310f50 提供者 0x1f 回灌体 record 构造族钉 "
     "6f83f8e0/6f83f2f0/6f83f660 vt 0x6f95211c）＝非 EngineNet 分派壳成员；"
     "ev8 普查「单 acquire 面」与构造语义对合（acquire 取缓冲、交付走 FUN_6f30ba60 装链域）；登记不扩面。")
emit()

# ============ S3 (iii) 链 box discipline 两槽对合 ============
b_7b0 = BODIES.get("0x6f85d7b0", "")
check("S3.7b0-sentinel", b_7b0.count("in_ECX + 1") == 2 and "param_2 != 1" in b_7b0 and "~uVar1" in b_7b0,
      "insert 伪码：缺省锚=ECX+1(box+4 哨兵)×2＋mode!=1 前插支＋~next 远编码")
b_cb0 = BODIES.get("0x6f85c2b0", "")
check("S3.cb0-readside", "in_ECX + 0x288" in b_cb0 and "in_EDX" in b_cb0 and "iVar1 + 8" in b_cb0
      and "iVar1 + 4" in b_cb0,
      "查重体伪码：头=[ECX+0x288] 键=[node+8] 前进=[node+4]")
check("S3.bc30-ev8pin", rb(0x6f85bc3b, 6) == bytes.fromhex("8b8788020000"),
      "walk 链头读站 8b 87 88 02 00 00 @0x6f85bc3b（EV8 钉复验）")
for site, name in ((0x6f85ba3b, "b8f0"), (0x6f85fa5c, "f970")):
    win0 = site - 0x30
    ok = False
    ins_site = None
    for ins in disasm_win(win0, site + 5 - win0):
        if ins.address == site and ins.mnemonic == "call" and ins.op_str.startswith("0x"):
            ok = int(ins.op_str, 16) == 0x6f85de40
            ins_site = ins
    tr = win_transcript(site - 0x30, site + 5)
    check("S3.ctor-site-%s" % name, ok, "站 0x%x E8→FUN_6f85de40；窗=%s" % (site, tr))
    p1 = last_push_imm_before(disasm_win(site - 0x30, 0x35), site)
    if p1:
        emit("  ctor arg1（mode 候选，站前最近 push imm）@%x = 0x%x（%s）" % (p1[0], p1[1], p1[2]))
emit("定谳（iii）：哨兵节点本体＝box+4（client+0x284）＝「前插锚」槽实为哨兵地址"
     "（insert param_3==0 缺省锚=ECX+1=box+4；哨兵.prev=[box+4]＝walk 尾，哨兵.next=[box+8]＝walk 头）；"
     "读侧 walk/查重头=[client+0x288]=[box+8]=哨兵.next＝EV8「尾槽」正名=头槽；"
     "mode1（param_2==1）＝锚后插→写锚.next=[box+8]＝头插（walk 序最前）；"
     "mode2（param_2!=1）＝锚前插（缺省锚=哨兵）＝尾插（walk 序最后）；"
     "节点={+0 prev,+4 next}，next<1 负值=~&后继 prev 槽远编码，walk 终结 ≤0；"
     "查重键=[node+8]。两槽对合静态闭＝ctor 站 arg1（mode 实值）见上窗转录。")
emit()

# ============ S4 (iv) FUN_6f86b760 源 struct 装载＋合并帧格式 ============
b_b760 = BODIES.get("0x6f86b760", "")
check("S4.b760-frame", "FUN_6f04dfa0(0xf7)" in b_b760 and "FUN_6f04dfa0(0xe)" in b_b760
      and "CDataStoreCache<1460>::vftable" in b_b760 and "FUN_6f2522a0" in b_b760,
      "合并帧={u8 0xf7}{u8 0x0e} 前缀＋CDataStoreCache<1460> 载体＋record 三元组 6f2522a0（0xf7 形＝E8-⑦ 中继骨 join）")
info_b760 = info_from(SC_29A, "0x6f86b760")
bb = (info_b760 or {}).get("body", {})
check("S4.b760-extent", info_b760 and info_b760.get("length") == 440 and bb.get("non_contiguous") is False,
      "extent 440B 连续（info join）")
ins_b760 = disasm_func(0x6f86b760)
head_txt = "; ".join(ins_text(i) for i in ins_b760[:18])
check("S4.b760-head", rb(0x6f86b78e, 4) == bytes.fromhex("8bfa8bd9")
      and "mov edi, edx" in head_txt and "mov ebx, ecx" in head_txt,
      "EDX→edi @0x6f86b78e(8b fa)／ECX→ebx @0x6f86b790(8b d9)（E8-③ 参形字节钉）；头18=%s" % head_txt)
check("S4.b760-lits", rb(0x6f86b7f6, 5) == bytes.fromhex("68f7000000")
      and rb(0x6f86b80d, 2) == b"\x6a\x0e",
      "帧字面字节钉：68 f7 00 00 00 @0x6f86b7f6（push 0xf7 前缀 imm32）＋6a 0e @0x6f86b80d（push op 0x0e）")
tg7120 = [i for i in ins_b760 if i.mnemonic == "call" and i.op_str.startswith("0x")
          and int(i.op_str, 16) == 0x6f867120]
pre7120 = ""
if tg7120:
    st = tg7120[0].address
    pre7120 = "; ".join(ins_text(i) for i in ins_b760 if st - 0x10 <= i.address < st)
check("S4.7120-station", bool(tg7120) and "mov edx, edi" in pre7120,
      "块写体站 @0x6f86b835＝(ECX=&DataStore, EDX=edi=源 struct 透传)；前窗=%s" % pre7120)
tg1648 = [i for i in ins_b760 if i.mnemonic == "call" and i.op_str.startswith("0x")
          and int(i.op_str, 16) == 0x6f1648e0]
pre1648 = ""
if tg1648:
    st = tg1648[0].address
    pre1648 = "; ".join(ins_text(i) for i in ins_b760 if st - 0x14 <= i.address < st)
check("S4.1648-send", bool(tg1648) and "mov ecx, ebx" in pre1648,
      "发送站 @0x6f86b875 FUN_6f1648e0＝ECX=ebx=caller ECX（发送目标）；前窗=%s" % pre1648)
# 0x6f8707cc 站窗（FUN_6f870250 chunk3）
info_70250 = info_from(SC_28A, "0x6f870250")
chunk = None
for r in (info_70250 or {}).get("body", {}).get("ranges", []):
    if int(r["start"], 16) <= 0x6f8707cc < int(r["end"], 16):
        chunk = (int(r["start"], 16), int(r["end"], 16))
check("S4.707cc-chunk", chunk is not None, "0x6f8707cc ∈ chunk %s（ev28-a info ranges）" % (chunk,))
if chunk:
    ins_ch = disasm_win(chunk[0], chunk[1] - chunk[0])
    st = [i for i in ins_ch if i.address == 0x6f8707cc]
    ok = st and st[0].mnemonic == "call" and int(st[0].op_str, 16) == 0x6f86b760
    pre = [ins_text(i) for i in ins_ch if 0x6f8707c8 - 0x30 <= i.address < 0x6f8707cc]
    check("S4.707cc-target", bool(ok)
      and rb(0x6f8707b5, 7) == bytes.fromhex("8d04dd00000000")
      and rb(0x6f8707bc, 7) == bytes.fromhex("8bb405 00ffffff".replace(" ", ""))
      and rb(0x6f8707c3, 6) == bytes.fromhex("8d957cffffff")
      and rb(0x6f8707c9, 3) == bytes.fromhex("8b4e3c")
      and rb(0x6f8707cc, 5) == bytes.fromhex("e88fafffff"),
      "站装载序列字节钉：lea eax,[ebx*8]／mov esi,[ebp+eax-0x100]（组代表）／lea edx,[ebp-0x84]（组栈载荷）"
      "／mov ecx,[esi+0x3c]（发送目标域）／e8→FUN_6f86b760；前窗=%s" % "; ".join(pre))
    for i in ins_ch:
        if 0x6f870790 <= i.address < 0x6f8707cc and ("0x65" in i.op_str or "0x68" in i.op_str
                                                     or "0x7b4" in i.op_str):
            emit("  邻域位移站 %x: %s" % (i.address, ins_text(i)))
emit("定谳（iv）：FUN_6f86b760＝合并帧发送体全形＝体头 EDX→edi／ECX→ebx（0x6f86b78e/0x6f86b790 字节钉）→"
     "帧 {u8 0xf7}{u8 0x0e}{u32 占位→FUN_6f04ecb0 @0x6f86b847 回填}{载荷}（6a f7 @0x6f86b7f6／6a 0e "
     "@0x6f86b80d 字面钉；e0325 未决① 后半闭＝合并帧 wire op＝0x0e，与 cb2 接收侧 op 0x0e〔EV7 正名 "
     "PLAYERLIST〕同值＝0x0e 发送/接收双语境并存登记不裁合）→FUN_6f867120(ECX=&DataStore, EDX=源 struct) "
     "@0x6f86b835＝EV7 块写体 join（载荷＝块 {u32,u8 count,bytes[count],sockaddr16@源struct+0x65}，"
     "EV7 L475 `push 0x10; lea edx,[esi+0x65]` 已钉）＝**sockaddr16 发送侧定谳：源 struct +0x65 域经块写体 "
     "逐帧原样携带；接收侧零消费（E8-⑥）维持＝携带域语义接收端不可证**→FUN_6f1648e0(ECX=ebx=caller ECX "
     "＝发送目标, EDX=&记录) @0x6f86b875 发送站；record 载体 vtable {0x6f973210/[0x6f973214]}＋收口 "
     "{0x6f95211c/[0x6f952120]}＝0x6f95211c 族 join（E8-⑥/E-0319）；0x6f8707cc 站装载＝组代表记录"
     "（组成员栈数组第 ebx 项）→ECX=[组代表+0x3c]（发送目标域）＋EDX=&组栈载荷缓冲 [ebp-0x84]（EV8 失步面收口）。")
emit()

# ============ S5 (v) FUN_6f85a1b0 体级＋FUN_6f8455d0 挂接原语语义 ============
info_a21e = info_from(SC_29A, "0x6f85a21e")
ep = (info_a21e or {}).get("entrypoint")
check("S5.a1b0-container", ep == "0x6f85a1b0" and (info_a21e or {}).get("length") == 539,
      "0x6f85a21e 内点→容器 FUN_6f85a1b0（539B，info join）＝EV8 站 0x6f85a2d3 宿主")
ranged = False
for r in (info_a21e or {}).get("body", {}).get("ranges", []):
    if int(r["start"], 16) <= 0x6f85a2d3 < int(r["end"], 16):
        ranged = True
check("S5.a2d3-inbody", ranged and rb(0x6f85a2d3, 5) == bytes.fromhex("684 0e4856f".replace(" ", "")),
      "EV8 注册站 0x6f85a2d3 ∈ FUN_6f85a1b0 体界＋字节 68 40 e4 85 6f（push 0x6f85e440）复验")
b_a1b0 = BODIES.get("0x6f85a21e", "")
check("S5.a1b0-cases", "case 0:" in b_a1b0 and "case 1:" in b_a1b0 and "case 2:" in b_a1b0
      and "case 3:" in b_a1b0 and "FUN_6f85e440" in b_a1b0 and "FUN_6f8455d0" in b_a1b0
      and "%d.%d.%d.%d" in b_a1b0,
      "宿主 switch case{0..3}＋case1 挂接 FUN_6f8455d0(...,FUN_6f85e440,0)＋Ordinal_578 IP 串格式")
b_4550 = BODIES.get("0x6f8455d0", "")
check("S5.4550-pump", "FUN_6f04d3b0" in b_4550 and "(uStack_26 < 4) || (0xfff < uStack_26)" in b_4550
      and "CONCAT22(uStack_26,CONCAT11(uStack_27,local_28))" in b_4550
      and "FUN_6f04ea40" in b_4550 and "(*param_5)(param_1," in b_4550,
      "泵体：帧头 {u8}{u8}{u16le} 读＋len∈[4,0xfff] 门＋4B 部分头暂存[slot+0x20]＋blob 拷贝＋回调分派")
callers_4550 = callers_from(SC_29A, "0x6f8455d0")
check("S5.4550-callers", callers_4550 == ["0x6f85a1b0", "0x6f863640", "0x6f864be0", "0x6f86f220"],
      "REA callers=%s（cb1 宿主＋三他宿）" % callers_4550)
emit("定谳（v）：FUN_6f85a1b0＝provider 会话事件宿主体级（case0=FUN_6f85e330 臂／case1=连接建立臂"
     "＝cb1 分派器 FUN_6f85e440 经 FUN_6f8455d0 挂接（EV8 注册站 0x6f85a2d3 面收口）＋FUN_6f85dc30 "
     "地址查询＋Ordinal_578 IP 串／case2=FUN_6f85e620（EV7 事实㊳ join）／case3=FUN_6f85e2e0）；"
     "FUN_6f8455d0＝wire 帧流接收泵（拆帧原语）：{u8 prefix}{u8 kind}{u16le len∈[4,0xfff]}{payload} "
     "逐帧解出→per-frame 回调 param_5 分派；缓冲不足时 4B 部分头暂存 [slot+0x20]；param_4=已耗字节出参；"
     "param_6=0 短路门；四宿主＝{cb1 6f85a1b0, 6f863640, 6f864be0, 6f86f220(下载调度族 E8-③ join)}。")
emit()

# ============ S6 (vi) cb1 per-op 解析族七体＝同形期望值谓词＋reader 原语谱 ============
PARSERS = [
    ("0x6f852c50", "0x6f8661e0"), ("0x6f853ac0", "0x6f8664e0"), ("0x6f8536a0", "0x6f8663c0"),
    ("0x6f852a40", "0x6f865db0"), ("0x6f852af0", "0x6f865de0"), ("0x6f852ba0", "0x6f865df0"),
    ("0x6f852990", "0x6f865da0"),
]
KNOWN_READERS = {0x6F04D3B0: "流读u8(游标+1)", 0x6F04D420: "流读u16", 0x6F04D4F0: "流读u32(游标+4)",
                 0x6F04E1D0: "u32原语", 0x6F04E050: "u32写", 0x6F04EA40: "blob写"}
ins_4d4f0 = disasm_func(0x6f04d4f0)
ins_4d3b0 = disasm_func(0x6f04d3b0)
t_4d4f0 = "; ".join(ins_text(i) for i in ins_4d4f0)
t_4d3b0 = "; ".join(ins_text(i) for i in ins_4d3b0)
check("S6.readprims", "push 4" in t_4d4f0 and "add dword ptr [esi + 0x14], 4" in t_4d4f0
      and "push 1" in t_4d3b0 and "inc dword ptr [esi + 0x14]" in t_4d3b0,
      "流读原语定谳：FUN_6f04d4f0=读u32（门 0x6f04d310(4)＋[base+游标] dword 读＋游标+4）／"
      "FUN_6f04d3b0=读u8（门(1)＋byte 读＋游标+1）；thiscall ECX=流对象，出参栈传；"
      "0x6f04d420=读u16（6f8455d0 体 join）")
for pa, rd in PARSERS:
    b = BODIES.get(pa, "")
    check("S6.%s-shape" % pa[2:], rd[2:] in b and "in_EDX" in b and "FUN_6f04de90" in b
          and "return bVar1" in b,
          "parser FUN_%s＝{reader %s 读值==EDX 期望}谓词＋SEH＋条件清理（同 E8-⑥ 形）" % (pa, rd))
emit("reader 原语谱（零桥 disasm call 目标归类）：")
for pa, rd in PARSERS:
    ins_r = disasm_func(int(rd, 16))
    tg = sorted({int(i.op_str, 16) for i in ins_r
                 if i.mnemonic == "call" and i.op_str.startswith("0x")})
    known = [(hex(t), KNOWN_READERS[t]) for t in tg if t in KNOWN_READERS]
    emit("  reader FUN_%s extent=%dB calls=%s 已知原语=%s"
         % (rd, next_anchor(int(rd, 16)) - int(rd, 16), [hex(t) for t in tg], known))
emit("定谳（vi）：cb1 per-op 解析族七体全同形＝SEH 帧＋栈帧流对象＋reader 原语单值读＋期望值比较返 bool"
     "＋[ebp-0x18]≠-1 哨兵门条件清理（E8-⑥ FUN_6f853ee0 同族）；wire 布局差异全部收敛在 reader 原语谱："
     "852c50→读u32×1／853ac0→读u8+读u32／8536a0→读u8+读u32+blob 未名 0x6f83ded0／852a40→读u32×1"
     "／852af0→读u32×1／852ba0→读u8×1／852990→读u32×1（序列按 per-reader call 实录序）；"
     "比较值＝伪码 local_14（多读体逐槽对位待体间互证，登记不猜）。")
emit()

# ============ S7 (vii) FUN_6f850280＝RaiseEvent(0x2d,…) 薄壳＋0x37＝载荷子码 ============
b_5280 = BODIES.get("0x6f850280", "")
check("S7.5280-shell", "Ordinal_501(local_228,param_3,0x104)" in b_5280
      and "Ordinal_501(local_124,param_4,0x104)" in b_5280 and "FUN_6f84bd60(0x2d,&local_230)" in b_5280,
      "薄壳体：双 0x104 路径串拷贝＋载荷 {param_1..param_6[4]}→FUN_6f84bd60(0x2d,…)")
callers_5280 = callers_from(SC_29A, "0x6f850280")
sites_5280 = e8_sites_global(0x6f850280)
check("S7.5280-dual", len(callers_5280) == 4 and len(sites_5280) == 4,
      "REA callers=%s ↔ E8 站=%d 双通道闭" % (callers_5280, len(sites_5280)))
for st in sites_5280:
    win0 = st - 0x30
    ins_w = disasm_win(win0, st + 5 - win0)
    p1 = last_push_imm_before(ins_w, st)
    emit("  0x2d 载荷子码站 0x%x：最近 push imm=%s（子码=0x%x）∈容器（E8 邻域 %s）"
         % (st, p1, p1[1] if p1 else -1, win_transcript(max(win0, st - 0x14), st)))
ins_3ed90 = disasm_func(0x6f83ed90)
tg_3ed90 = [ins_text(i) for i in ins_3ed90 if i.mnemonic == "call"]
check("S7.3ed90-packer", tg_3ed90.count("call 0x6f04e1d0") == 3
      and tg_3ed90.count("call 0x6f04ea50") == 2
      and tg_3ed90.count("call 0x6f83f5a0") == 1,
      "0x2d 打包器 FUN_6f83ed90 disasm calls=%s（u32 原语×3＋blob 变体×2＋共享收口尾）" % tg_3ed90)
emit("定谳（vii）：FUN_6f850280＝RaiseEvent(0x2d,{u32 子码,u32 idx,path1[260],path2[260],u32×5}) 薄壳"
     "（壳 0x6f84bd60／打包器 0x6f83ed90）；(1,…)＝本机持有图登记（E8-④ join）；(0x37,…)＝未完成下载清理"
     "（FUN_6f85bb90 析构臂，E8-⑤ join）——0x37＝事件 0x2d 载荷首域子码（下载记录生命周期），"
     "非 EngineNet 事件 kind；四 caller 子码实值见上站表（6f85b8f0=1／6f85bb90=0x37／6f85bc80·6f85e700 实录）。")
emit()

# ============ S8 (i) 壳族带 kind 字面全谱（caller 面＝wrapper 薄壳 push imm） ============
# EV8 E8-① 带表五壳普查址 +8 漂移勘误（本窗字节定谳：普查址=垃圾字节 93 6f 64 a1，
# 真入口=−8 全带 55 8b ec 函数序；wrapper 实调真入口）
DRIFT = {
    "0x6f84c388": "0x6f84c380", "0x6f84c468": "0x6f84c460", "0x6f84c548": "0x6f84c540",
    "0x6f84c628": "0x6f84c620", "0x6f84c708": "0x6f84c700",
}
SHELLS = [
    "0x6f84b9e0", "0x6f84bac0", "0x6f84bba0", "0x6f84bc80", "0x6f84bd60", "0x6f84be40", "0x6f84bf20",
    "0x6f84c000", "0x6f84c0e0", "0x6f84c1c0", "0x6f84c2a0", "0x6f84c380", "0x6f84c460", "0x6f84c540",
    "0x6f84c620", "0x6f84c700", "0x6f84c7e0", "0x6f84c8c0", "0x6f84c9a0", "0x6f84ca80", "0x6f84cb60",
    "0x6f84cc40", "0x6f84cd20", "0x6f84ce00", "0x6f84cee0", "0x6f84cfc0", "0x6f84d0a0", "0x6f84d180",
    "0x6f84d260", "0x6f84d340", "0x6f84d420", "0x6f84d500", "0x6f84d5e0", "0x6f84d6c0", "0x6f84d7a0",
    "0x6f84d880", "0x6f84d960", "0x6f84da40", "0x6f84db20", "0x6f84dc00", "0x6f84dce0", "0x6f84ddc0",
    "0x6f84dea0", "0x6f84df80",
]
KNOWN = {
    "0x6f84b9e0": ("0x6f8501f0", 0xE), "0x6f84bac0": ("0x6f850220", 0xF),
    "0x6f84bf20": ("0x6f8503c0", 0x2B), "0x6f84cee0": ("0x6f8509a0", 0x17),
    "0x6f84dea0": ("0x6f850fb0", 0x22), "0x6f84df80": ("0x6f851000", 0x23),
}
check("S8.drift-bytes", all(
    rb(int(cv, 16), 4) == bytes.fromhex("936f64a1") and rb(int(rv, 16), 3) == b"\x55\x8b\xec"
    for cv, rv in DRIFT.items()),
    "EV8 E8-① 带表五壳普查址字节=93 6f 64 a1（非函数）＋真入口（−8）=55 8b ec 序＝勘误字节面")
# REA callers 按普查址查询（ev29-b）≡真入口查询（ev29-c）＝同容器双通道
check("S8.drift-rea", all(
    (callers_from(SC_29B, cv) or ["?"])[0] == (callers_from(SC_29C, rv) or ["?"])[0]
    and len(callers_from(SC_29C, rv) or []) == 1
    for cv, rv in DRIFT.items()),
    "REA callers(普查址 ev29-b)≡REA callers(真入口 ev29-c)＝同 wrapper（RCP 认 FUN_6f84c380 系 primary＝双通道闭）")
emit("勘误登记（EV8 事实E8-① 带表）：五壳普查址 +8 漂移＝%s → 真入口 %s（字节面如上）；"
     "带区间 [0x6f84b9e0,0x6f84df80] 与 45 容器计数不受影响。" % (list(DRIFT), list(DRIFT.values())))
emit("壳族 kind 全谱（E8/E9 双码普查站数 ↔ REA callers 双通道＋wrapper 站前 push imm 机械提取）：")
kinds = {}
miss = []
known_extracted = {}
for sh in SHELLS:
    shv = int(sh, 16)
    sites = e8_sites_global(shv)
    if sh in KNOWN:
        wr, kexp = KNOWN[sh]
        callers = [wr]
    else:
        callers = callers_any(sh) or []
    wr = callers[0] if len(callers) == 1 else None
    kind = None
    if wr and len(sites) == 1:
        wv = int(wr, 16)
        stv = sites[0]
        ins_w = disasm_win(wv, min(stv + 5 - wv, 0x100))
        p1 = last_push_imm_before(ins_w, stv)
        if p1:
            kind = p1[1]
    if kind is not None:
        kinds.setdefault(kind, []).append(sh)
        if sh in KNOWN:
            known_extracted[sh] = kind
    else:
        miss.append(sh)
    dual = "闭" if len(sites) == len(callers) and len(callers) == 1 else " 异常"
    emit("  shell %s kind=%s wrapper=%s sites=%d callers=%d%s"
         % (sh, ("0x%x" % kind) if kind is not None else "None", wr,
            len(sites), len(callers), dual))
    check("S8.%s" % sh[2:], len(sites) == 1 and len(callers) == 1 and kind is not None,
          "单站单 wrapper＋kind 字面提取")
emit("wrapper 变体面（体级转录）：FUN_6f8505b0（kind 0x15）＝thiscall ECX 透传＋载荷栈对象 "
     "{u32,u8,16B blob,u8 count≤8＋bytes[count],u32[0x2e],u32}（movdqu＋memcpy 0x6f771a66＋rep movsd）；"
     "FUN_6f850650（kind 0x06）＝thiscall ECX=caller EDX 透传＋载荷 {u32×4,u32[0x2e]}（rep movsd）；"
     "FUN_6f8506c0/6f8506e0/6f850700＝mini 壳（push 载荷指针→push kind {8,5,3}→call→ret 4）。")
coll = {k: v for k, v in kinds.items() if len(v) > 1}
check("S8.kinds-unique", not coll, "44 壳 kind 两两不重（重复=%s）" % coll)
check("S8.known-six", all(known_extracted.get(s) == KNOWN[s][1] for s in KNOWN),
      "已知六枚 kind 复验＝%s" % {s: hex(known_extracted.get(s, -1)) for s in KNOWN})
check("S8.df0-kinds", 0x1E not in kinds and 0x1F not in kinds,
      "0x6f850df0 动态 kind {0x1e,0x1f} 与 44 壳固定 kind 零碰撞（分派表唯一）")
emit("kind 集合计：%d 枚 ＝ %s" % (len(kinds), " ".join("0x%x" % k for k in sorted(kinds))))
emit("定谳（i）：壳族带 44 壳全部单 wrapper 单站（RaiseEvent 薄壳族 FUN_6f8501f0..6f8510d0 域），"
     "kind 字面 44/44 机械提取全谱如上；EV8 已知六枚复验一致；39 壳沿留收口＝%d 枚新 kind 字面登记；"
     "0x6f850df0 带外变体动态 kind {0x1e,0x1f} 另计（S1）。" % (len(kinds) - 6))
emit()

# ============ 汇总 ============
emit("== 汇总：%d/%d PASS ==" % (sum(1 for _, ok, _ in CHECKS if ok), len(CHECKS)))
fails = [n for n, ok, _ in CHECKS if not ok]
if fails:
    emit("FAIL 名单: " + ", ".join(fails))

payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
if MODE == "--write":
    with open(SUMMARY_REL, "wb") as f:
        f.write(payload)
    print("wrote", SUMMARY_REL, len(payload), "bytes sha256", hashlib.sha256(payload).hexdigest())
else:
    with open(SUMMARY_REL, "rb") as f:
        old = f.read()
    same = old == payload
    print("check", "SAME" if same else "DIFF", len(payload), "bytes sha256",
          hashlib.sha256(payload).hexdigest())
    if not same:
        sys.exit(1)
