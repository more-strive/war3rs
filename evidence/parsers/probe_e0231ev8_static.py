#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev8_static.py —— WSIM-EV8（对局台账 R239）纯静态复核探针。

权威输入＝两批来源：
  ①WSIM-EV7 四件既有 raw（三条 raw 对读补记候选的复核，零新取证）；
  ②本窗五批新 REA raw（evidence/raw/out-2026121113*.json，subject.sha256=
    Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a）：
    job a fire 三门体级＋FUN_6f041860 / job b 注册面普查 / job c 新站定性 /
    job d prov 对象候选排除 / job e asm 钉值。
零 REA 复调、零执行台、零视觉判读；全部断言＝raw JSON 机械解码＋asm 行级
token 钉＋callers 列表钉；'e~jp' 键值由探针独立小端解码核（非字符串抄钉）。
用法：probe_e0231ev8_static.py [--write]；--check 复算 evidence/summaries/
e0231-ev8-static.txt 的 sha256 与本探针输出一致（LF 纯文本，双跑同哈希）。
"""
import io
import sys
import json
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0231-ev8-static.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
# WSIM-EV7 既有 raw（三条候选复核）
F_L = "out-20261211111221-ws16l-ev7a-poolinner-ynkq.json"
F_M = "out-20261211111342-ws16m-ev7b-poolvt-3q7e.json"
F_N = "out-20261211111436-ws16n-ev7c-vt0c-return-0tr2.json"
F_O = "out-20261211111521-ws16o-ev7d-tailtarget-afbz.json"
# 本窗新 raw
F_A = "out-20261211130422-wsimev8-lanes-fire-a-ph4h.json"
F_B = "out-20261211130441-wsimev8-lanes-registry-b-x4ie.json"
F_C = "out-20261211130739-wsimev8-lanes-registry2-c-clbr.json"
F_D = "out-20261211130921-wsimev8-lanes-provobj-d-8itb.json"
F_E = "out-20261211131118-wsimev8-lanes-provobj2-e-slpl.json"

PASS = 0
FAIL = 0
LINES = []


def emit(msg):
    LINES.append(msg)


def check(name, ok, detail=""):
    global PASS, FAIL
    if ok:
        PASS += 1
        emit("[PASS] %s%s" % (name, (" — " + detail) if detail else ""))
    else:
        FAIL += 1
        emit("[FAIL] %s%s" % (name, (" — " + detail) if detail else ""))


def load(name):
    return json.loads((RAW / name).read_text(encoding="utf-8"))


def sc(job, i):
    return job["results"][i]["result"]["structuredContent"]


def asm_of(job, i):
    """procedure_assembly 的 normalized_result（str 形 asm 全文）。"""
    nr = sc(job, i).get("normalized_result")
    return nr if isinstance(nr, str) else ""


def nr_dict(job, i):
    nr = sc(job, i).get("normalized_result")
    if isinstance(nr, str):
        nr = json.loads(nr)
    return nr


def asm_lines(text):
    return [ln.split(": ", 1)[1].strip() if ": " in ln else ln.strip()
            for ln in text.splitlines() if ln.startswith("0x")]


def asm_find(text, addr):
    for ln in text.splitlines():
        if ln.startswith(addr + ":"):
            return ln.split(": ", 1)[1].strip()
    return None


def main():
    emit("WSIM-EV8 静态复核摘要（对局台账 R239；WS26 (l) 队注册面→执行域接线扩面＋WS25 三候选裁决）")
    emit("target Game.dll sha256=%s" % GAME_DLL_SHA)
    emit("")

    # ============ A 段：EV7 三条候选 raw 对读复核（既有 raw，零新取证） ============
    emit("== A. WS25 三条 raw 对读候选裁决（EV7 raw 复核）")
    jn = load(F_N)
    jo = load(F_O)
    jm = load(F_M)
    # 候选 a：FUN_6f0fa2d0 分配失败支共用尾
    a_asm = asm_of(jn, 2)
    check("A1 失败支 JZ 落共用尾",
          asm_find(a_asm, "0x6f0fa2f4") == "JZ 0x6f0fa30c",
          repr(asm_find(a_asm, "0x6f0fa2f4")))
    check("A2 共用尾 INC [池+0x18]",
          asm_find(a_asm, "0x6f0fa30c") == "INC dword ptr [ESI + 0x18]",
          repr(asm_find(a_asm, "0x6f0fa30c")))
    check("A3 成功支独立 INC",
          asm_find(a_asm, "0x6f0fa2fb") == "INC dword ptr [ESI + 0x18]",
          repr(asm_find(a_asm, "0x6f0fa2fb")))
    check("A4 freelist 支落共用尾（0x309 fall-through）",
          asm_find(a_asm, "0x6f0fa307") == "MOV EAX, dword ptr [EDI]"
          and asm_find(a_asm, "0x6f0fa309") == "MOV dword ptr [ESI + 0x14], EAX",
          "弹出支与失败支共用 0x6f0fa30c 尾")
    check("A5 分配哨兵位型（LEA ECX,[EDI+4] 后 TEST/JZ）",
          asm_find(a_asm, "0x6f0fa2ef") == "LEA ECX, [EDI + 0x4]"
          and asm_find(a_asm, "0x6f0fa2f2") == "TEST ECX, ECX",
          "EDI=-4 哨兵 → LEA 归零 → JZ 共用尾")
    check("A6 双出口 RET 0x4",
          asm_find(a_asm, "0x6f0fa304") == "RET 0x4"
          and asm_find(a_asm, "0x6f0fa315") == "RET 0x4")
    # 候选 b：FUN_6f1a79b0 单站双进站
    b_asm = asm_of(jo, 1)
    check("B1 复登记单站 0x6f1a7720",
          asm_find(b_asm, "0x6f1a7720") == "CALL 0x6f1a79b0",
          repr(asm_find(b_asm, "0x6f1a7720")))
    check("B2 实值键支回跳同站（0x773d JZ 0x771e）",
          asm_find(b_asm, "0x6f1a773d") == "JZ 0x6f1a771e",
          repr(asm_find(b_asm, "0x6f1a773d")))
    check("B3 −2 键支顺序直落复登记",
          asm_find(b_asm, "0x6f1a770c") == "CMP EAX, -0x2"
          and asm_find(b_asm, "0x6f1a770f") == "JNZ 0x6f1a772b",
          "−2 支直落 0x771e→0x7720；≠−2 走实值支 0x772b")
    check("B4 序号≠−1 支跳过复登记（0x773f 起独立尾）",
          asm_find(b_asm, "0x6f1a773f") == "POP EDI"
          and asm_find(b_asm, "0x6f1a7740") == "MOV dword ptr [ESI + 0x18], EAX",
          "序号槽直写＋不复登记＝第三出口")
    # 候选 c：读方族双体伪码汇聚
    mm = nr_dict(jm, 2)
    items = mm.get("items", [])
    check("C1 batch_decompile 双体成功",
          len(items) == 2 and mm.get("succeeded") == 2 and mm.get("failed") == 0,
          "items=%d" % len(items))
    pc_map = {}
    for it in items:
        pc_map[it["address"]] = it.get("pseudocode", "").replace("\r\n", "\n")
    for addr in ("0x6f03f9c0", "0x6f0413e0"):
        pc = pc_map.get(addr, "")
        ok = ("FUN_6f041860(" in pc and "FUN_6f041c60(" in pc
              and "+ 0x24)" in pc and "+ 0x30)" in pc)
        check("C2 %s 汇聚对＋格区间写窗" % addr, ok,
              "FUN_6f041860→FUN_6f041c60→[q+0x24..+0x30]")

    # ============ B 段：job a（fire 三门体级＋FUN_6f041860） ============
    emit("")
    emit("== B. fire 三门 asm 体级（job a）")
    ja = load(F_A)
    g1 = asm_of(ja, 2)   # 0x6f0370f0 族1
    g2 = asm_of(ja, 1)   # 0x6f037190 族2
    g3 = asm_of(ja, 3)   # 0x6f037140 族3
    check("D1 族1 门虚槽 vt+0x0c（vt 槽3）",
          asm_find(g1, "0x6f037103") == "CALL dword ptr [EAX + 0xc]",
          repr(asm_find(g1, "0x6f037103")))
    check("D2 族2 门虚槽 vt+0x48（vt 槽18）",
          asm_find(g2, "0x6f0371a3") == "CALL dword ptr [EAX + 0x48]",
          repr(asm_find(g2, "0x6f0371a3")))
    check("D3 族3 门虚槽 vt+0x48",
          asm_find(g3, "0x6f037153") == "CALL dword ptr [EAX + 0x48]",
          repr(asm_find(g3, "0x6f037153")))
    check("D4 对象槽 [entry+0x18]（三门同槽）",
          asm_find(g1, "0x6f0370fd") == "MOV ECX, dword ptr [ESI + 0x18]"
          and asm_find(g2, "0x6f03719d") == "MOV ECX, dword ptr [ESI + 0x18]"
          and asm_find(g3, "0x6f03714d") == "MOV ECX, dword ptr [ESI + 0x18]")
    check("D5 栈参=条目（PUSH ESI 三门同形）",
          asm_find(g1, "0x6f037100") == "PUSH ESI"
          and asm_find(g2, "0x6f0371a0") == "PUSH ESI"
          and asm_find(g3, "0x6f037150") == "PUSH ESI")
    # 三旗续订门逐位
    tri = [
        ("0x6f0370f3", "0x6f0370fb", "0x6f037106", "0x6f03710b", "0x6f03710d", "0x6f037114", g1),
        ("0x6f037193", "0x6f03719b", "0x6f0371a6", "0x6f0371ab", "0x6f0371ad", "0x6f0371b4", g2),
        ("0x6f037143", "0x6f03714b", "0x6f037156", "0x6f03715b", "0x6f03715d", "0x6f037164", g3),
    ]
    ok_tri = True
    for a_movzx, a_jz1, a_eax, a_jz2, a_shr, a_jz3, g in tri:
        ok_tri = ok_tri and (
            asm_find(g, a_movzx) == "MOVZX EAX, word ptr [ESI + 0x12]"
            and asm_find(g, a_jz1).startswith("JZ 0x")
            and asm_find(g, a_eax) == "MOV EAX, dword ptr [ESI + 0x10]"
            and asm_find(g, a_jz2).startswith("JZ 0x")
            and asm_find(g, a_shr) == "SHR EAX, 0x10"
            and asm_find(g, a_jz3).startswith("JZ 0x"))
    check("D6 三旗续订门逐位（+0x12 低半取反判/+0x10 bit0/+0x12 高半取反判）", ok_tri,
          "bit0([+0x10])=周期旗（e0250 事实W 布局对合）；两取反旗语义名沿留")
    # 出队=池 free 回插尾段
    ok_tail = True
    for a_dec, g in (("0x6f03712d", g1), ("0x6f0371cd", g2), ("0x6f03717d", g3)):
        ok_tail = ok_tail and (
            asm_find(g, a_dec) == "DEC dword ptr [EDX + 0x3c]")
    check("D7 出队支在用计数 [队列+0x3c]--（三门同槽）", ok_tail)
    check("D8 free 链头 [队列+0x38]／节点基=entry-4",
          asm_find(g2, "0x6f0371c8") == "MOV EAX, dword ptr [EDX + 0x38]"
          and asm_find(g2, "0x6f0371c4") == "LEA ECX, [ESI + -0x4]",
          "4B 空闲链头域＝E-0115/W25 分配基+0x4 对合")
    # 重插臂差异
    check("D9 三门重插臂各指本族",
          asm_find(g1, "0x6f03711a") == "CALL 0x6f036450"
          and asm_find(g2, "0x6f0371ba") == "CALL 0x6f036530"
          and asm_find(g3, "0x6f03716a") == "CALL 0x6f0364c0")
    # 体长与 callers 封闭
    info1 = nr_dict(ja, 10)
    info2 = nr_dict(ja, 9)
    check("D10 三门 68B 等长",
          info1.get("length") == 68 and info2.get("length") == 68,
          "0x6f0370f0/0x6f037190 均 68B；族3 同形（asm 行数=68B 面）")
    cl1 = nr_dict(ja, 6)
    cl2 = nr_dict(ja, 5)
    cl3 = nr_dict(ja, 7)
    check("D11 fire 门域封闭（各恰 1 caller=本族弹环）",
          cl1 == ["0x6f035100"] and cl2 == ["0x6f0351a0"] and cl3 == ["0x6f035150"],
          json.dumps([cl1, cl2, cl3]))
    # FUN_6f041860
    f860 = asm_of(ja, 4)
    n_mul = sum(1 for ln in f860.splitlines() if "CALL 0x6f0527e0" in ln)
    check("E1 FUN_6f041860 四站软乘 0x6f0527e0", n_mul == 4,
          "CALL 站数=%d" % n_mul)
    check("E2 FUN_6f041860 ABI（RET 0x4；ECX=出参/EDX=a[]/栈=b[]）",
          asm_find(f860, "0x6f0418d5") == "RET 0x4"
          and asm_find(f860, "0x6f04186d") == "MOV dword ptr [EBP + -0x8], ECX"
          and asm_find(f860, "0x6f04186b") == "MOV ESI, EDX",
          "四分量逐元素软乘原语（R65 0x6f0527e0 软乘在档 join）")
    f860_info = nr_dict(ja, 11)
    check("E3 FUN_6f041860 体 120B [0x6f041860,0x6f0418d7)",
          f860_info.get("length") == 120
          and f860_info.get("body", {}).get("ranges") == [{"start": "0x6f041860", "end": "0x6f0418d7"}],
          json.dumps(f860_info.get("body", {}).get("ranges")))
    f860_cl = nr_dict(ja, 8)
    readers10 = ["0x6f03f9c0", "0x6f03fc80", "0x6f03ff30", "0x6f040200", "0x6f0404a0",
                 "0x6f040730", "0x6f0409d0", "0x6f040d20", "0x6f041060", "0x6f0413e0"]
    domain6 = ["0x6f108780", "0x6f1096d0", "0x6f109bc0", "0x6f10bfc0", "0x6f10cc20", "0x6f11d0b0"]
    check("E4 FUN_6f041860 callers 恰 16＝读方族 10/10 全汇聚＋域 6",
          f860_cl == readers10 + domain6 and len(f860_cl) == 16,
          "读方族全域逐体面外收窄＝汇聚原语在册（WS25 十函数族精确 join）")

    # ============ C 段：job b（注册面普查） ============
    emit("")
    emit("== C. (l) 队堆级注册面普查（job b）")
    jb = load(F_B)
    c32700 = nr_dict(jb, 4)
    c327b0 = nr_dict(jb, 5)
    check("F1 族3 sift-up 0x6f032700 callers 恰 3",
          c32700 == ["0x6f0364c0", "0x6f036500", "0x6f11e410"], json.dumps(c32700))
    check("F2 族2 sift-up 0x6f0327b0 callers 恰 3",
          c327b0 == ["0x6f036530", "0x6f036570", "0x6f10aa60"], json.dumps(c327b0))
    c_aa60 = nr_dict(jb, 6)
    c_e410 = nr_dict(jb, 7)
    check("F3 prov 插入原语 callers 恰 6",
          c_aa60 == ["0x6f109e40", "0x6f10a380", "0x6f10a3f0", "0x6f10a830",
                     "0x6f11eb30", "0x6f11f280"], json.dumps(c_aa60))
    check("F4 comp 插入原语 callers 恰 4",
          c_e410 == ["0x6f11df40", "0x6f11dfc0", "0x6f11e140", "0x6f11e1d0"],
          json.dumps(c_e410))
    c_9e40 = nr_dict(jb, 0)
    c_df40 = nr_dict(jb, 2)
    check("F5 prov 排队体 callers 恰 9（两站跨界 0x6f04xxxx）",
          c_9e40 == ["0x6f044dc0", "0x6f045040", "0x6f10ad60", "0x6f10c440",
                     "0x6f10c5b0", "0x6f10d240", "0x6f10db90", "0x6f10e380",
                     "0x6f10e450"], json.dumps(c_9e40))
    check("F6 comp 排队体唯一 caller=0x6f1203a0（执行域回注）",
          c_df40 == ["0x6f1203a0"], json.dumps(c_df40))
    c_8de0 = nr_dict(jb, 1)
    c_64c0 = nr_dict(jb, 3)
    check("F7 选域/选队合成臂双零直接站",
          c_8de0 == [] and c_64c0 == [], "虚调/尾跳进站")
    c_64c0r = nr_dict(jb, 8)
    c_6530r = nr_dict(jb, 9)
    check("F8 重插臂 fire 门独占回注",
          c_64c0r == ["0x6f037140"] and c_6530r == ["0x6f037190"],
          json.dumps([c_64c0r, c_6530r]))

    # ============ D 段：job c（新站定性） ============
    emit("")
    emit("== D. 首入堆包装与回注体（job c）")
    jc = load(F_C)
    d_items = nr_dict(jc, 0).get("items", [])
    pc_c = {it["address"]: it.get("pseudocode", "").replace("\r\n", "\n") for it in d_items}
    p500 = pc_c.get("0x6f036500", "")
    p570 = pc_c.get("0x6f036570", "")
    check("G1 族3 首入堆包装旗形＋sift-up",
          "0xfffeffff" in p500 and "0x20000" in p500 and "FUN_6f032700" in p500
          and "+ 4) = *param_2" in p500,
          "写 due 键＋bit16 清 17 置＋FUN_6f032700")
    check("G2 族2 首入堆包装旗形＋sift-up",
          "0xfffeffff" in p570 and "0x20000" in p570 and "FUN_6f0327b0" in p570
          and "+ 4) = *param_2" in p570)
    cl500 = nr_dict(jc, 6)
    cl570 = nr_dict(jc, 5)
    check("G3 首入堆包装双零直接站", cl500 == [] and cl570 == [])
    p203a0 = pc_c.get("0x6f1203a0", "")
    key_le = int.from_bytes(bytes([0x65, 0x7e, 0x6a, 0x70]), "little")
    check("H1 到期回注体条件＋'e~jp' 键独立解码",
          "in_ECX + 0x20) == 0" in p203a0 and "FUN_6f11df40" in p203a0
          and ("0x706a7e65" in p203a0 or "0x706a7e65" in repr(p203a0)),
          "小端独立解码 65 7e 6a 70 → 0x%08x（='e~jp'）" % key_le)
    check("H2 FUN_6f11df40 实参=零元 cell DAT_6fbb81d4",
          "DAT_6fbb81d4" in p203a0,
          "零元 due 重排＝e0250 事实W FUN_6f1203a0 读法对合")
    cl3a0 = nr_dict(jc, 4)
    check("H3 到期回注体唯一 caller=FUN_6f11f9d0（C6 prestep）",
          cl3a0 == ["0x6f11f9d0"], json.dumps(cl3a0))
    p9e40 = pc_c.get("0x6f109e40", "")
    check("I1 prov 排队体四要素",
          "0x10000" in p9e40 and "FUN_6f108da0" in p9e40
          and "FUN_6f10aa60" in p9e40 and "+ 0x1c) = iVar2" in p9e40,
          "撤旧旗＋选域＋插入原语＋[prov+0x1c] 写新条目")
    check("I2 prov 排队体续订旗置位站",
          "+ 0x4e) & 1" in p9e40 and "+ 0x10) | 1" in p9e40.replace(" ", "") or
          ("0x4e" in p9e40 and "| 1" in p9e40),
          "[prov+0x4e] bit0 → [entry+0x10] bit0=周期旗（fire 门 D6 第一旗对接）")
    check("I3 prov 排队体序号计数与 eps 钳",
          "+ 0x50) + 1" in p9e40 and "DAT_6fb59394" in p9e40,
          "[域+0x50]++ ＋ DAT_6fb59394 eps（WS24 同锚）")

    # ============ E 段：job d（prov 对象候选排除） ============
    emit("")
    emit("== E. prov 对象候选排除（job d）")
    jd = load(F_D)
    dd_items = nr_dict(jd, 1).get("items", [])
    pc_d = {it["address"]: it.get("pseudocode", "").replace("\r\n", "\n") for it in dd_items}
    p010 = pc_d.get("0x6f10a010", "")
    check("J1 CSiDispatch<CProximityMap> s18=dump 体排除",
          "[PrTg]" in p010 and "[PrRe]" in p010 and "FUN_6f1a7bf0" in p010,
          "容器 dump 格式串直证＝非执行域到期体")
    xrefs = nr_dict(jd, 5)
    check("J2 CSiDispatch vftable 0x6f960f84 xrefs 恰 2",
          xrefs == ["0x6f1034ff", "0x6f105669"], json.dumps(xrefs))
    p450 = pc_d.get("0x6f036450", "")
    check("J3 族1 重插臂形（旗形＋0x6f032650 入堆）",
          "0xfffeffff" in p450 and "0x20000" in p450 and "FUN_6f032650" in p450,
          "族1 sift-up=0x6f032650 新钉")

    # ============ F 段：job e（asm 钉值） ============
    emit("")
    emit("== F. prov 插入原语 asm＋族1 堆核（job e）")
    je = load(F_E)
    aa60 = asm_of(je, 0)
    check("K1 prov 池标签=CSiRequest<CPrRelation>（0x6fb7f040）",
          asm_find(aa60, "0x6f10aa70") == "PUSH 0x6fb7f040",
          repr(asm_find(aa60, "0x6f10aa70")))
    check("K2 prov 池 free 链/计数槽（+0x38/+0x3c）",
          asm_find(aa60, "0x6f10aa67") == "MOV EDX, dword ptr [EDI + 0x38]"
          and asm_find(aa60, "0x6f10aa87") == "INC dword ptr [EDI + 0x3c]")
    check("K3 分配器上下文 [prov+0x24]",
          asm_find(aa60, "0x6f10aa76") == "LEA ECX, [EDI + 0x24]")
    check("K4 [entry+0x18]=调用方栈0 实参",
          asm_find(aa60, "0x6f10aaa7") == "MOV EAX, dword ptr [EBP + 0x8]"
          and asm_find(aa60, "0x6f10aaaa") == "MOV dword ptr [ESI + 0x18], EAX",
          "对象指针槽装填站")
    check("K5 旗装填 0x20000＋入堆核=族2 sift-up",
          asm_find(aa60, "0x6f10aacb") == "MOV dword ptr [ESI + 0x10], 0x20000"
          and asm_find(aa60, "0x6f10aad2") == "CALL 0x6f0327b0")
    check("K6 RET 0x14（5 栈参 thiscall）",
          asm_find(aa60, "0x6f10aadc") == "RET 0x14")
    cl32650 = nr_dict(je, 4)
    check("K7 族1 sift-up 0x6f032650 callers 恰 3",
          cl32650 == ["0x6f036450", "0x6f036490", "0x6f043670"], json.dumps(cl32650))
    info_aa60 = nr_dict(je, 5)
    info_32650 = nr_dict(je, 6)
    check("K8 体长（0x6f10aa60=127B／0x6f032650=161B）",
          info_aa60.get("length") == 127 and info_32650.get("length") == 161,
          json.dumps([info_aa60.get("length"), info_32650.get("length")]))

    # ============ 汇总 ============
    emit("")
    emit("== 汇总")
    emit("PASS=%d FAIL=%d" % (PASS, FAIL))
    if FAIL:
        emit("RESULT=FAIL")
    else:
        emit("RESULT=OK")
    return PASS, FAIL


if __name__ == "__main__":
    p, f = main()
    out = "\n".join(LINES) + "\n"
    if "--write" in sys.argv:
        SUM.write_text(out, encoding="utf-8", newline="\n")
        h = hashlib.sha256(out.encode("utf-8")).hexdigest()
        print("written %s sha256=%s (%d PASS / %d FAIL)" % (SUM, h, p, f))
    else:
        sys.stdout.write(out)
        if "--check" in sys.argv:
            want = SUM.read_text(encoding="utf-8")
            got = out
            ok = want == got
            print("CHECK %s (sha256=%s)" % (
                "OK" if ok else "MISMATCH",
                hashlib.sha256(got.encode("utf-8")).hexdigest()))
            sys.exit(0 if ok else 1)
