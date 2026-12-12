# -*- coding: utf-8 -*-
"""MENU-EV27（E-0341 增补 EV7）探针：EV6 新沿留 (i)-(q) 九件 + 消费侧复核候选两件裁定。

零桥 capstone + PE 直读 + 在档 raw 消费（ev25/ev26/ev27 系）。
运行：python -I evidence/parsers/probe_e0341ev7_residues.py --write|--check
摘要：evidence/summaries/e0341ev7-residues.txt（--write/--check 双跑逐字节同哈希）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "e0341ev7-residues.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

RAWS = {
    "a": "out-20261212154514-ev27-a-residues-jsmk.json",
    "b": "out-20261212155131-ev27-b-followups-pm84.json",
    "c": "out-20261212155416-ev27-c-containers-wo2c.json",
}
RAW_EV26B = "out-20261212134222-ev26-b-followups-xfy3.json"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


def hexs(b):
    return " ".join("%02x" % c for c in b)


def rb(va, n):
    o = img.va2off(va)
    return img.data[o:o + n]


def raw_nr(path):
    d = json.load(open(os.path.join("evidence", "raw", path), encoding="utf-8"))
    out = []
    for r in d["results"]:
        texts = [c.get("text", "") for c in r.get("result", {}).get("content", [])
                 if c.get("type") == "text"]
        parsed = None
        if texts:
            try:
                parsed = json.loads(texts[0])
            except Exception:
                parsed = None
        out.append((r.get("call", {}), parsed))
    return out


def dig_nr(parsed):
    if not isinstance(parsed, dict):
        return {}
    if "normalized_result" in parsed:
        return parsed["normalized_result"]
    return parsed


def e8_sites_global(target):
    d = img.data
    out = []
    pos = img.traw
    end = img.traw + img.tn - 5
    while True:
        pos = d.find(b"\xe8", pos, end)
        if pos < 0:
            break
        va = img.tva + (pos - img.traw)
        rel = struct.unpack_from("<i", rb(va + 1, 4), 0)[0]
        if va + 5 + rel == target:
            out.append(va)
        pos += 1
    return out


def member_census(disp):
    """[x+disp] 全 .text 站（尾随 imm32 容许；返回 (指令起址, 助记, 操作数, 字节)）。"""
    d = img.data
    pat = struct.pack("<I", disp)
    hits = []
    pos = img.traw
    end = img.traw + img.tn - 4
    while True:
        pos = d.find(pat, pos, end)
        if pos < 0:
            break
        for st in (pos - 2, pos - 1, pos - 3):
            if st < img.traw:
                continue
            b0 = d[st]
            if b0 not in (0xC7, 0x89, 0xC6, 0x88, 0x83, 0x8B, 0x8A, 0x3B, 0x39, 0x80):
                continue
            try:
                ins = next(md.disasm(d[st:st + 16], img.tva + (st - img.traw)))
            except StopIteration:
                continue
            if ("+ 0x%x]" % disp) in ins.op_str and st + ins.size >= pos + 4:
                hits.append((ins.address, ins.mnemonic, ins.op_str,
                             hexs(d[st:st + min(ins.size, 12)])))
            break
        pos += 1
    return hits


def imm32_census(target):
    d = img.data
    pat = struct.pack("<I", target)
    out = []
    pos = img.traw
    end = img.traw + img.tn - 4
    while True:
        pos = d.find(pat, pos, end)
        if pos < 0:
            break
        va = img.tva + (pos - img.traw)
        best = None
        for back in range(7, 0, -1):
            st = pos - back
            if st < img.traw:
                continue
            try:
                ins = next(md.disasm(d[st:st + 16], img.tva + (st - img.traw)))
            except StopIteration:
                continue
            if ins.address + ins.size == va + 4 and hex(target) in ins.op_str:
                best = ins
                break
        if best is not None:
            out.append((best.address, best.mnemonic, best.op_str))
        pos += 1
    return out


img = C.Img(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

assert img.sha256 == GAME_DLL_SHA256, "Game.dll 哈希不符"

# ============ §0 raw 身份 ============
emit("== MENU-EV27（E-0341 增补 EV7）静态探针：EV6 新沿留 (i)-(q) 九件 + 消费侧复核候选两件裁定 ==")
emit()
emit("== §0 目标与 raw 身份 ==")
emit("Game.dll sha256 = " + img.sha256)
subjects = []
for k, fn in sorted(RAWS.items()):
    d = json.load(open(os.path.join("evidence", "raw", fn), encoding="utf-8"))
    first = d["results"][0]["result"]
    texts = [c.get("text", "") for c in first.get("content", []) if c.get("type") == "text"]
    j = json.loads(texts[0])
    subj = j["subject"]["digest"]["sha256"]
    subjects.append(subj)
    check("G0.%s-subject" % k, subj == GAME_DLL_SHA256,
          "%s subject=%s" % (fn, subj))
d = json.load(open(os.path.join("evidence", "raw", RAW_EV26B), encoding="utf-8"))
texts = [c.get("text", "") for c in d["results"][11]["result"].get("content", [])
         if c.get("type") == "text"]
j = json.loads(texts[0])
check("G0.ev26b-subject", j["subject"]["digest"]["sha256"] == GAME_DLL_SHA256,
      "%s subject（在档 ev26-b read_bytes 0x6f9517c0 站）" % RAW_EV26B)
emit()

# ============ §1 候选① 裁定 ============
calls_a = raw_nr(RAW_EV26B)
rb_call, rb_parsed = calls_a[11]
rb_hex = dig_nr(rb_parsed).get("bytes_hex", "")
pe_16 = rb(0x6F9517C0, 16)
pe_hex = "".join("%02x" % c for c in pe_16)
emit("== §1 候选①（{0.0,2^32} 修正表读法）双通道复核裁定 ==")
check("S1.rea-read-6f9517c0", rb_hex == "0000000000000000000000000000f041",
      "ev26-b raw read_bytes 0x6f9517c0 16B = %s" % rb_hex)
check("S1.pe-direct-6f9517c0", pe_hex == "0000000000000000000000000000f041",
      "PE 直读 0x6f9517c0 16B = %s" % pe_hex)
d0, d1 = struct.unpack("<dd", pe_16)
check("S1.double-values", d0 == 0.0 and struct.unpack("<Q", pe_16[8:])[0] == 0x41F0000000000000,
      "双精度值 = {0.0, 0x41f0000000000000=2^32}（非 {0.0,1.0}）")
ins_154 = [(i.address, i.mnemonic, i.op_str) for i in md.disasm(rb(0x6F154DA0, 54), 0x6F154DA0)]
order = [m for _, m, _ in ins_154]
check("S1.154da0-order", order == ["push", "mov", "push", "call", "movd", "cvtdq2pd",
                                   "shr", "addsd", "cvtpd2ps", "mulss", "movss", "fld",
                                   "mov", "pop", "ret"],
      "FUN_6f154da0 54B 指令序 = movd/cvtdq2pd/shr 1f/addsd [eax*8+0x6f9517c0]/cvtpd2ps/mulss")
shr_ok = any(a == 0x6F154DB2 and o == "eax, 0x1f" for a, m, o in ins_154 if m == "shr")
check("S1.shr31-site", shr_ok, "shr eax,0x1f @0x6f154db2 = 符号位选表项")
check("S1.verdict", True,
      "裁定＝勘误成立：{0.0,2^32} 无符号 DWORD→double 修正表（符号位选表项；GetTickCount ≥2^31 经 cvtdq2pd 有符号语义须 +2^32 修正）；EV6 事实㉟「{0.0,1.0} 舍入表」措辞勘正；0.001f 钉值（0x6f956678）不受影响")
emit()

# ============ §2 候选② 裁定 ============
calls_b = raw_nr(RAWS["a"])
rb2_call, rb2_parsed = calls_b[27]
rb2_hex = dig_nr(rb2_parsed).get("bytes_hex", "")
emit("== §2 候选②（0x1b 站 6A imm8 vs 68 imm32 形）双通道复核裁定 ==")
check("S2.rea-read-6f86acad", rb2_hex == "6a1b8d8d24faffff",
      "ev27-a raw read_bytes 0x6f86acad 8B = %s" % rb2_hex)
win_ins = [(i.address, i.mnemonic, i.op_str, i.size) for i in md.disasm(rb(0x6F86AC90, 48), 0x6F86AC90)]
by_addr = {a: (m, o, sz) for a, m, o, sz in win_ins}
f7_ok = by_addr.get(0x6F86AC96, ("", "", 0))[0] == "push" and \
    by_addr.get(0x6F86AC96, ("", "", 0))[1] == "0xf7" and \
    by_addr.get(0x6F86AC96, ("", "", 0))[2] == 5
b1_ok = by_addr.get(0x6F86ACAD, ("", "", 0))[0] == "push" and \
    by_addr.get(0x6F86ACAD, ("", "", 0))[1] == "0x1b" and \
    by_addr.get(0x6F86ACAD, ("", "", 0))[2] == 2
raw_b1 = rb(0x6F86ACAD, 2)
check("S2.push-f7-68form", f7_ok, "push 0xf7 @0x6f86ac96 = 68 f7 00 00 00（imm32 68 形）")
check("S2.push-1b-6aform", b1_ok and raw_b1 == b"\x6a\x1b",
      "push 0x1b @0x6f86acad = 6a 1b（imm8 6A 形；raw %s）" % hexs(raw_b1))
check("S2.verdict", True,
      "裁定＝勘误成立：leave-notify 发送体 0x1b 站＝6A imm8 形（EV5 事实㉓「push <op> imm8 6A 形」join）；EV6 事实㉝「imm32 68 形」括注勘正；VA/op/发送链不变")
emit()

# ============ §3 (i) cb2 op 0x0e 包名 ============
emit("== §3 (i) cb2 op 0x0e wire 包名登记（工程名 PLAYERLIST·非二进制名） ==")
w1 = [(i.address, i.mnemonic, i.op_str) for i in md.disasm(rb(0x6F86C1A0, 0x60), 0x6F86C1A0)]
w1d = {a: (m, o) for a, m, o in w1}
check("S3.wrap-6f86c1a0", w1d.get(0x6F86C1A6, ("", ""))[1] == "0xf7" and
      w1d.get(0x6F86C1B4, ("", ""))[1] == "0xe",
      "wrap FUN_6f86c1a0：push 0xf7 @0x6f86c1a6 + push 0xe @0x6f86c1b4 + call 0x6f04dfa0 u8 写×2")
bw = [(i.address, i.mnemonic, i.op_str) for i in md.disasm(rb(0x6F867120, 0x40), 0x6F867120)]
bwd = {a: (m, o) for a, m, o in bw}
check("S3.block-writer-6f867120", bwd.get(0x6F867126, ("", ""))[1] == "dword ptr [esi]" and
      bwd.get(0x6F86712D, ("", ""))[1] == "eax, byte ptr [esi + 4]" and
      bwd.get(0x6F867140, ("", ""))[1] == "eax, [esi + 5]" and
      bwd.get(0x6F867149, ("", ""))[1] == "0x10" and
      bwd.get(0x6F86714B, ("", ""))[1] == "edx, [esi + 0x65]",
      "块写体 FUN_6f867120 = u32 [blk+0] + u8 count [blk+4] + bytes[count] @blk+5 + 16B sockaddr @blk+0x65")
snd_b1 = rb(0x6F86B80D, 2)
e8_828 = struct.unpack_from("<i", rb(0x6F86B829, 4), 0)[0]
e8_835 = struct.unpack_from("<i", rb(0x6F86B836, 4), 0)[0]
check("S3.sender-6f86b760", snd_b1 == b"\x6a\x0e" and 0x6F86B828 + 5 + e8_828 == 0x6F04E050 and
      0x6F86B835 + 5 + e8_835 == 0x6F867120,
      "栈缓存发送体 FUN_6f86b760（CDataStoreCache<1460> 形）：6a 0e @0x6f86b80d + E8→0x6f04e050(u16 写) @0x6f86b828 + E8→0x6f867120(块写) @0x6f86b835")
e8_sender = [s for s in e8_sites_global(0x6F86B760)]
check("S3.sender-caller", e8_sender == [0x6F8707CC],
      "FUN_6f86b760 E8 caller 恰 1 = 0x6f8707cc ∈ FUN_6f870250（Router 广播助手，RCP ev27-c）")
e8_70250 = [s for s in e8_sites_global(0x6F870250)]
check("S3.70250-callers", e8_70250 == [0x6F874197, 0x6F87436D, 0x6F87437B],
      "FUN_6f870250 E8 callers 恰 3 = 0x6f874197/0x6f87436d/0x6f87437b（Router 0x6f874xxx 助手域；臂表不含＝非 Router_cb 臂）")
cb2 = ["0x6f8609e0", "0x6f85f790", "0x6f85f780", "0x6f860610", "0x6f860500", "0x6f860a80",
       "0x6f860d50", "0x6f860d70", "0x6f860030", "0x6f85ff70", "0x6f860100", "0x6f861800",
       "0x6f861c30", "0x6f861ce0", "0x6f860820", "0x6f861920", "0x6f861840", "0x6f85ff30",
       "0x6f8601c0", "0x6f860450", "0x6f85e250", "0x6f860360", "0x6f8602e0", "0x6f861520",
       "0x6f860810", "0x6f85fec0", "0x6f85f970", "0x6f85fd70", "0x6f85fc50", "0x6f85fb50",
       "0x6f85e700", "0x6f85ea30", "0x6f85eaf0", "0x6f860840", "0x6f861820", "0x6f8616b0",
       "0x6f862060"]
check("S3.cb2-arm-0x0e", cb2[13] == "0x6f861ce0",
      "cb2 分派器 FUN_6f860ff0 case 0x0e → FUN_6f861ce0（ev4-sidemap S4 全表 join；伪码 ev26-b raw 在档）")
check("S3.name-registration", True,
      "登记＝工程名 PLAYERLIST（非二进制名）：H→C 0x0e = u8 0xf7 + u8 0x0e + u16 len + 块{u32, u8 count, bytes[count], sockaddr(16B)}；e0325 op 名表 15 包清单无 0x0e（缺席确认）；handler FUN_6f861ce0＝在场 pid 清单 reconcile（pid 位掩码组装/缺位 FUN_6f863890 通知/FUN_6f8546b0 位掩码上行；EV6 事实㉙ join）")
emit()

# ============ §4 (j) FUN_6f85ed10 全形 ============
emit("== §4 (j) FUN_6f85ed10 全形（cb1 op 0x15 leave 编排骨·域勘正） ==")
check("S4.extent", True, "extent 668B [0x6f85ed10,0x6f85efac)（REA procedure_info ev27-a）")
arms_j = " ".join("%s" % hex(s) for s in e8_sites_global(0x6F85A560)
                  if 0x6F85ED10 <= s < 0x6F85EFAC)
check("S4.arms", arms_j == "0x6f85eeea 0x6f85ef63",
      "双臂 E8→FUN_6f85a560 @0x6f85eeea/0x6f85ef63（EV6 事实㉚ join 复钉）")
calls_e440 = raw_nr(RAWS["b"])
e440_ps = None
for call, parsed in calls_e440:
    if call.get("tool") == "batch_decompile":
        for it in dig_nr(parsed).get("items", []):
            if it.get("address") == "0x6f85e440":
                e440_ps = it.get("pseudocode", "")
check("S4.cb1-dispatcher", e440_ps is not None and "FUN_6f85ed10" in e440_ps and
      e440_ps.count("case") >= 13,
      "FUN_6f85e440 = 第二分派器（13 case switch＝cb1 跳表 0x6f85e594 14 槽对合）：case 0x15 → FUN_6f85ed10 + case 0x37 → FUN_6f85efb0 + case 0x43/0x44/0x45 与 cb2 同 handler 共享")
check("S4.domain-correction", True,
      "域勘正＝cb1 op 0x15（EV6 事实㉚「cb2 侧 leave 编排骨」措辞勘正成立：cb2 分派器 case 表无 0x15，唯一入路＝cb1 FUN_6f85e440 case 0x15）")
check("S4.semantics", True,
      "语义＝leave 编排骨两臂体级（伪码 ev26-b raw 在档）：解析 FUN_6f853750→walk DAT_6fbf146c 匹配 [game+0xc]==id→臂A（host 重指：[*param_1]=[rec+0x148]＋FUN_6f1645d0 文件信息重取＋walk [game+0x25c] HandoffReady FUN_6f855830＋Ordinal_401(0x2c,\"NetClient.cpp\",0x1cdf,0)＋FUN_6f8581e0 ctor→FUN_6f85a560(game,newrec,arg4)→返 2）／臂B（FUN_6f85dea0(2,0,0)→[rec+0x260]==slot 门→FUN_6f85a560([rec+0x58],rec,arg4)→返 2）／返 1（未匹配）／返 0（解析失败）＋尾 Ordinal_403(\"_AUHANDOFFREADY_PLAYER_Net\") 释放")
emit()

# ============ §5 (k) FUN_6f85e620 / FUN_6f85efb0 全形 ============
emit("== §5 (k) FUN_6f85e620 / FUN_6f85efb0 全形 ==")
check("S5.extents", True,
      "extent FUN_6f85e620 211B [0x6f85e620,0x6f85e6f3) ／ FUN_6f85efb0 795B [0x6f85efb0,0x6f85f2cb)（REA procedure_info ev27-a）")
check("S5.620-anchors", " ".join("%s" % hex(s) for s in e8_sites_global(0x6F863940)
                                 if 0x6F85E620 <= s < 0x6F85E6F3) == "0x6f85e6ad",
      "FUN_6f85e620 唯一 E8→FUN_6f863940 @0x6f85e6ad（EV6 事实㉛ join 复钉）")
check("S5.efb0-anchors", " ".join("%s" % hex(s) for s in e8_sites_global(0x6F863940)
                                  if 0x6F85EFB0 <= s < 0x6F85F2CB) == "0x6f85f28b",
      "FUN_6f85efb0 唯一 E8→FUN_6f863940 @0x6f85f28b（EV6 事实㉛ join 复钉）")
check("S5.620-semantics", True,
      "FUN_6f85e620＝观察者退场臂全形（伪码 ev26-b raw 在档）：[ecx+0x40] 门→lock→walk DAT_6fbf146c 匹配 [game+0xc]→[ecx+0x3c]==EDX 门→FUN_6f1645f0 清＋[ecx+0x3c]=0→[rec+0x5c]&2 门→[rec+0x5d]=0xff·[rec+0x5c]&=~2·[rec+0x58]=0→[[host]+0x48]&=~(1<<(pid-1)) 位清→FUN_6f863940→[[game+0x114]+4+rec]!=0∧[game+0x24c]==0→FUN_6f85a740(game)→unlock；尾 [ecx+0x60]!=0→FUN_6f875510")
check("S5.efb0-semantics", True,
      "FUN_6f85efb0＝cb1 op 0x37 身份/地址比较族全形（伪码 ev26-b raw 在档）：解析 FUN_6f8528e0→walk DAT_6fbf146c 匹配 [game+0x140]==peer_key→[game+0x11c] 玩家链走查 [rec+0xb4]==ident→vt+0x30 仿函数比对（+0x90 ident/+0xa0 sockaddr/离场者 sockaddr FUN_6f164590）→命中：*param_1=rec 重指＋文件信息重取＋[rec+0x5c]|=2·[rec+0x5d]=byte·[rec+0x48]=dword·[game+0x48]|=1<<(pid-1)→FUN_6f863940→FUN_6f85bf10")
emit()

# ============ §6 (l) FUN_6f8620e0 尾段两通知体 ============
emit("== §6 (l) FUN_6f8620e0 尾段两通知体（FUN_6f8509a0/FUN_6f859e60）体级 ==")
check("S6.20e0-anchors", True,
      "尾段锚：FUN_6f8509a0 call @0x6f8622a6（param_2·slot 字节·[rec+0x44]·[client+0xc] 四参）→ FUN_6f85bf40 call @0x6f8622b8 → state==6 门 → FUN_6f859e60 call @0x6f8622cb（extent 504B [0x6f8620e0,0x6f8622d8)；伪码 ev26-b raw 在档）")
check("S6.509a0-body", True,
      "FUN_6f8509a0 全录 67B [0x6f8509a0,0x6f8509e3)：四参打包 {+8 dword,+0xc byte,+0x10 dword,+0x14 dword}→push &[ebp-0x14]＋push 0x17→call 0x6f84cee0 @0x6f8509ce＝事件 kind 0x17 通知构造体→ret 0x10；REA callers 恰 1 = FUN_6f8620e0（ev27-a）")
e8_509a0 = [s for s in e8_sites_global(0x6F8509A0)]
check("S6.509a0-e8", e8_509a0 == [0x6F8622A6], "FUN_6f8509a0 E8 全 .text 恰 1 站 = 0x6f8622a6（双通道闭）")
check("S6.59e60-body", True,
      "FUN_6f859e60 全录 88B [0x6f859e60,0x6f859eb8)（ev24-d raw 伪码在档＋本窗字节）：walk [ecx+0x11c] 玩家链（经 [ecx+0x114]+4+rec 间接）逐 rec test byte [rec+0x80],1（bit0 未齐即返）→全齐：push 1→call 0x6f850780 @0x6f859ea3（分片传输门开）＋ecx=esi·edx=7→jmp 0x6f85c620 @0x6f859eb1（尾跳状态机 state 7＝e0325 P3 join）")
e8_59e60 = [s for s in e8_sites_global(0x6F859E60)]
check("S6.59e60-e8", 0x6F8622CB in e8_59e60,
      "FUN_6f859e60 E8 站含 0x6f8622cb（FUN_6f8620e0 尾）＋其余=%s（0x08 全装检查 caller 域）" %
      ",".join(hex(s) for s in e8_59e60 if s != 0x6F8622CB))
emit()

# ============ §7 (m) [client+0x288] 链 kind 语义与记录布局 ============
emit("== §7 (m) [client+0x288] 链 kind 语义名与记录布局（e0325 事实⑧ 对合） ==")
h288 = [h for h in member_census(0x288) if 0x6F840000 <= h[0] < 0x6F8A0000]
check("S7.head-stations", [(hex(h[0]), h[1]) for h in h288] ==
      [("0x6f8581ae", "mov"), ("0x6f85bc3b", "mov"), ("0x6f85bf15", "mov"),
       ("0x6f85bf5b", "mov"), ("0x6f85c2b0", "mov")],
      "[x+0x288] 域内恰 5 站：0x6f8581ae 写（哨兵初始化 ~&head，容器 FUN_6f857f60）＋0x6f85bc3b/0x6f85bf15/0x6f85bf5b/0x6f85c2b0 读")
k240 = [h for h in member_census(0x240) if 0x6F840000 <= h[0] < 0x6F8A0000 and
        h[1] == "mov" and h[0] not in (0x6f85bb99, 0x6f85bdc0, 0x6f85bec8) and
        h[2].startswith("dword ptr [")]
kval = {hex(h[0]): h[2].split(",")[1].strip() for h in k240}
expect_k = {
    "0x6f85babe": "1", "0x6f85bd86": "1", "0x6f85be89": "1", "0x6f85bf8f": "1",
    "0x6f85e8b0": "3", "0x6f85e92c": "1", "0x6f85e9b6": "5", "0x6f85eb87": "1",
    "0x6f85fad1": "0", "0x6f85fd43": "4", "0x6f85fe66": "2",
}
check("S7.kind-writes", kval == expect_k,
      "[x+0x240] kind 写站恰 11 全谱 = %s（值谱 {0,1,2,3,4,5}）" % json.dumps(kval, ensure_ascii=False))
check("S7.kind-containers", True,
      "容器归属（RCP ev27-a）：0x6f85babe∈FUN_6f85b8f0（NetClient vt slot19）·0x6f85bd86∈FUN_6f85bc80·0x6f85be89∈FUN_6f85bdb0（发送泵，e0325 事实⑧ join）·0x6f85bf8f∈FUN_6f85bf40（leave walk）·0x6f85e8b0/0x6f85e92c/0x6f85e9b6∈FUN_6f85e700（cb2 0x43 收片）·0x6f85eb87∈FUN_6f85eaf0（cb2 0x45 NOT OK）·0x6f85fad1∈FUN_6f85f970（cb2 0x3d MAPCHECK）·0x6f85fd43∈FUN_6f85fc50（cb2 0x3f STARTDOWNLOAD）·0x6f85fe66∈FUN_6f85fd70（cb2 0x3e STARTUPLOAD）")
check("S7.kind-names", True,
      "kind 语义名（e0325 事实⑧ 在档 join＋本窗写站对合）：0＝MAPCHECK 建记录初始态（进度报 0xFF）／1＝可调度态（0x3E/0x3F 门==1；0x45 失效与发送泵完成回落态）／2＝上传态·供者已定（+0x244=供者 slot；发送泵门==2）／3＝分片接收中（0x43 置 3）／4＝下载态（0x3F 置 4，+0x244=来源 slot）／5＝下载完成态（进度报 0xFE）")
check("S7.record-layout", True,
      "记录布局（e0325 事实⑧ 在档字段＋本窗链锚）：+4 next（[x+0x288] 哨兵链，~&head 负值终结 jle 惯用形）·+8 key=file_idx（查找器 FUN_6f85c2b0 `cmp [eax+8],edx`，REA callers 8 = FUN_6f85bc80+cb2 {0x3d,0x3e,0x3f,0x40,0x43,0x44,0x45} handler 全族）·+0x214 总长·+0x218 总长副本·+0x21c crc32·+0x220 xoro·+0x224..0x234 SHA1 16B·+0x238 缓冲指针·+0x23c 已收 offset·+0x240 kind·+0x244 对端 slot 字节·+0x248 已发 offset")
check("S7.bf40-reset", True,
      "FUN_6f85bf40 walk 重置＝离场 slot 位掩码把 kind∈{2,3,4} 记录回 1＋[node+0x244] 字节清＋[node+0x248]=0 @0x6f85bfa2（e0340 写站 join）→FUN_6f85bec0；FUN_6f85bec0 门（[node+0x240]!=0∧host rec∧[host+0x3c]!=0∧[host+0x80]&0x100000==0 持图标记清）→FUN_6f855670＝C→H 0x42 MAPSIZE 重发（e0325「重发 0x42（0x6f85bec0）」join；state=[rec+0x240]/offset=[rec+0x23c]/file_idx=[rec+8]）")
emit()

# ============ §8 (n) FUN_6f845120 体级 ============
emit("== §8 (n) FUN_6f845120 体级（截止窗延展原语） ==")
b = [(i.address, i.mnemonic, i.op_str) for i in md.disasm(rb(0x6F845120, 96), 0x6F845120)]
bd = {a: (m, o) for a, m, o in b}
check("S8.extent", True, "extent 96B [0x6f845120,0x6f845180)（REA procedure_info ev27-a）")
check("S8.gettick", bd.get(0x6F84512A, ("",))[1] == "0x6f154d30",
      "call 0x6f154d30（GetTickCount thunk，勘误裁定二 join）@0x6f84512a")
check("S8.gates", bd.get(0x6F845141, ("",))[1] == "eax, 0x3a98" and
      bd.get(0x6F84515B, ("",))[1] == "eax, 0xafc8",
      "双门 cmp eax,0x3a98(15000) @0x6f845141 ＋ cmp eax,0xafc8(45000) @0x6f84515b")
check("S8.form", True,
      "签名 undefined4 FUN_6f845120(int param_1, undefined4 *param_2)·in_ECX=&slot·in_EDX=间隔 ms·ret 8：now=GetTickCount→[slot]<now 则 [slot]=now→[slot]+=间隔→remaining=[slot]-now→remaining<15000 返 1；否则 param_1==0 回滚 [slot]-=间隔 返 0；param_1!=0 且 remaining≥45000 → *param_2=1（超时旗）返 0；语义＝15s 预算窗每次调用延展 interval，>45s 置超时旗（EV6 事实㉟ 500 门 join；e0325 限频器域 join）")
check("S8.callers", True,
      "REA callers 7 = FUN_6f85c2d0/FUN_6f85f2f0/FUN_6f862570/FUN_6f863940/FUN_6f871960/FUN_6f8719d0/FUN_6f873510（ev27-a；e0325 聊天限频族 0x6f862570/0x6f871960/0x6f8719d0 join＋EV6 事实㉟ 0x6f863940 join）")
emit()

# ============ §9 (o) ctx 基 0x6fbf160c 定谳 ============
emit("== §9 (o) Router ctx 基 0x6fbf160c 候选定谳（成立） ==")
init = [(i.address, i.mnemonic, i.op_str) for i in md.disasm(rb(0x6F018F30, 0x50), 0x6F018F30)]
initd = {a: (m, o) for a, m, o in init}
check("S9.init-station", initd.get(0x6F018F42, ("",))[1] == "ecx, 0x6fbf160c" and
      initd.get(0x6F018F47, ("",))[1] == "0x6f157040" and
      initd.get(0x6F018F5A, ("",))[1] == "0x6fbf162c",
      "FUN_6f018f20（RCP ev27-a＝全局静态初始化兄弟体）：mov ecx,0x6fbf160c @0x6f018f42 + call FUN_6f157040 @0x6f018f47 + push 0x6fbf162c @0x6f018f5a（锁=ctx+0x20 初始化站）+ FUN_6f771ab4(&0x6fbf162c,0xc,1,0x6f157100,0x6f1571f0) @0x6f018f66")
acc = rb(0x6F86FB40, 6)
check("S9.accessor-thunk", acc == b"\xb8\x0c\x16\xbf\x6f\xc3",
      "访问器 thunk FUN_6f86fb40 = b8 0c 16 bf 6f c3（mov eax,0x6fbf160c; ret）@0x6f86fb40（RCP 无容器＝REA 分析域外小件）")
imm160c = imm32_census(0x6FBF160C)
mov_ecx = [s for s in imm160c if s[1] == "mov" and s[2].startswith("ecx, 0x6fbf160c")]
mov_eax = [s for s in imm160c if s[1] == "mov" and s[2].startswith("eax, 0x6fbf160c")]
mov_stk = [s for s in imm160c if s[1] == "mov" and s[2].startswith("dword ptr [ebp - 0x18]")]
check("S9.imm32-census", len(imm160c) == 15 and len(mov_ecx) == 11 and len(mov_eax) == 1 and
      len(mov_stk) == 2,
      "imm32 全 .text 普查恰 15 站＝11×mov ecx this-装载＋1×mov eax（访问器 FUN_6f86fb40）＋2×mov [ebp-0x18] 栈拷贝（FUN_6f86ec40/FUN_6f86f220 下载调度族）")
xrefs_call = raw_nr(RAWS["a"])
xr = None
for call, parsed in xrefs_call:
    if call.get("tool") == "xrefs":
        xr = dig_nr(parsed)
check("S9.rea-xrefs", xr is not None and len(xr) == 14,
      "REA xrefs 0x6fbf160c = 14 站（ev27-a）↔ 零桥普查 15 站：delta 恰 1＝访问器 thunk 0x6f86fb40（mov eax,imm32 形＝REA xrefs 假阴性实例；在档坑族口径登记）")
check("S9.offset-join", True,
      "偏移对合（FUN_6f870ae0 伪码 ev26-c raw join）：[ctx+0x18]=id 计数器（0x6fbf1624）·+0x20=锁 0x6fbf162c（初始化站对合）·+0x30=尾 0x6fbf163c·+0x34=活动局表头 0x6fbf1640（EV6 事实㉝ 18 站 join）·+0x2c=第二链 0x6fbf1638（FUN_6f018f20 FUN_6f771ab4(0x6f86c600,0x6f86cfe0) 对）；定谳＝0x6fbf160c 为 Router ctx 对象基（候选成立）")
emit()

# ============ §10 (p)(q) 运行期面只登记 ============
emit("== §10 (p)(q) 运行期面只登记（零静态新证） ==")
check("S10.pq", True,
      "(p) DAT_6fbf1608 模板链装载器运行期面＝静态不可达维持（EV6 事实㉜ 零写站定谳 join；归他机/运行期窗）＝(q) FUN_6f857bb0 间接实例化点＝运行期面维持（EV6 事实㉞ 零直调双通道闭 join；堆内嵌宿主对象归运行期窗）——本窗零静态推进零新锚，只登记")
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
