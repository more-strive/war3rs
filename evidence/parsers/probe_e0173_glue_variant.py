#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0173_glue_variant.py v1 — E-0173 F-VARIANT GLUE 变体注册消费路径探针（取证窗丙，2026-11-12）

输入（全部在库）：
  evidence/raw/out-20261112030533-e0173a-glue-variant-7krc.json   (16 调用)
  evidence/raw/out-20261112031022-e0173b-resolve-bhiz.json        (12 调用)
  evidence/raw/out-20261112031239-e0173c-registrar-lb5j.json      (10 调用)
  evidence/raw/out-20261112031630-e0173d-tail-53xu.json           ( 4 调用)
  evidence/raw/out-20261112031732-e0173e-nodereg-htw3.json        ( 2 调用)
  testdata/WarcraftIIIFrozenThrone/Game.dll（本地双源字节复核，只读）

输出：evidence/summaries/e0173-glue-variant.txt（自足摘要；无时间戳，双跑同哈希）
断言基线见输出尾部计数。目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
"""
import hashlib
import json
import os
import sys

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    ("a", "evidence/raw/out-20261112030533-e0173a-glue-variant-7krc.json"),
    ("b", "evidence/raw/out-20261112031022-e0173b-resolve-bhiz.json"),
    ("c", "evidence/raw/out-20261112031239-e0173c-registrar-lb5j.json"),
    ("d", "evidence/raw/out-20261112031630-e0173d-tail-53xu.json"),
    ("e", "evidence/raw/out-20261112031732-e0173e-nodereg-htw3.json"),
]

RESULTS = []   # (idx, ok, label)
LINES = []     # summary lines


def check(label, ok, note=""):
    RESULTS.append((len(RESULTS) + 1, bool(ok), label))
    return bool(ok)


def emit(s=""):
    LINES.append(s)


def load_calls(path):
    """读取 raw JSON → [(op, params, normalized_result)]，逐份断言 subject 哈希。"""
    with open(path, "rb") as f:
        blob = f.read()
    doc = json.loads(blob.decode("utf-8"))
    texts = []

    def rec(o):
        if isinstance(o, dict):
            tv = o.get("text")
            if isinstance(tv, str) and tv.lstrip().startswith("{"):
                try:
                    j = json.loads(tv)
                except ValueError:
                    j = None
                if isinstance(j, dict) and "operation" in j:
                    texts.append(j)
            for v in o.values():
                rec(v)
        elif isinstance(o, list):
            for v in o:
                rec(v)

    rec(doc)
    sha = hashlib.sha256(blob).hexdigest()
    return texts, sha


def idx_calls(calls):
    m = {}
    for j in calls:
        op = j.get("operation")
        prm = j.get("parameters") or {}
        key = (op, json.dumps(prm, sort_keys=True, ensure_ascii=False))
        m[key] = j.get("normalized_result")
    return m


def va_to_file(pe_bytes, va):
    """最小 PE 映射：VA(0x6f000000 基) → 文件偏移。"""
    e_lfanew = int.from_bytes(pe_bytes[0x3C:0x40], "little")
    nsec = int.from_bytes(pe_bytes[e_lfanew + 6:e_lfanew + 8], "little")
    opt_size = int.from_bytes(pe_bytes[e_lfanew + 20:e_lfanew + 22], "little")
    sec0 = e_lfanew + 24 + opt_size
    image_base = int.from_bytes(pe_bytes[e_lfanew + 24 + 28:e_lfanew + 24 + 32], "little")
    rva = va - image_base
    for i in range(nsec):
        s = sec0 + i * 40
        vsize = int.from_bytes(pe_bytes[s + 8:s + 12], "little")
        vaddr = int.from_bytes(pe_bytes[s + 12:s + 16], "little")
        rsize = int.from_bytes(pe_bytes[s + 16:s + 20], "little")
        raw = int.from_bytes(pe_bytes[s + 20:s + 24], "little")
        if vaddr <= rva < vaddr + max(vsize, rsize):
            off = raw + (rva - vaddr)
            if off < len(pe_bytes):
                return off
    return None


def main():
    calls_by_tag = {}
    sha_by_tag = {}
    for tag, rel in RAWS:
        path = os.path.join(REPO, rel)
        calls, sha = load_calls(path)
        calls_by_tag[tag] = calls
        sha_by_tag[tag] = sha
        subj_ok = all(
            ((j.get("subject") or {}).get("digest") or {}).get("sha256") == TARGET_SHA
            for j in calls
        )
        check("raw[%s] subject 逐份钉 Game.dll 目标哈希（%d 调用）" % (tag, len(calls)), subj_ok and len(calls) > 0)

    A = idx_calls(calls_by_tag["a"])
    B = idx_calls(calls_by_tag["b"])
    C = idx_calls(calls_by_tag["c"])
    D = idx_calls(calls_by_tag["d"])
    E = idx_calls(calls_by_tag["e"])

    def g(M, op, prm):
        return M.get((op, json.dumps(prm, sort_keys=True, ensure_ascii=False)))

    # ── 事实① 静态派生表 0x6f9517e8 唯一读方=FUN_6f0280e0@0x6f028260，字节级 ──
    xr = g(A, "xrefs", {"address": "0x6f9517e8"})
    check("xrefs(0x6f9517e8) 唯一引用 0x6f028260", xr == ["0x6f028260"])
    rc = g(B, "resolve_containing_procedure", {"address": "0x6f028260"})
    proc = ((rc or {}).get("procedure") or {})
    check("0x6f028260 宿主=FUN_6f0280e0", proc.get("address") == "0x6f0280e0" and proc.get("name") == "FUN_6f0280e0")
    rb = g(D, "read_bytes", {"address": "0x6f028250", "length": 64})
    hx = (rb or {}).get("bytes_hex", "")
    b = bytes.fromhex(hx)
    # 0x6f028250+9=0x6f028259: 6A 00 | +0xB: BA 07000000 | +0x10: B9 E817956F | +0x15: E8 46E90300
    ok_seq = (
        b[9:11] == b"\x6a\x00"
        and b[11:16] == b"\xba\x07\x00\x00\x00"
        and b[16:21] == b"\xb9\xe8\x17\x95\x6f"
        and b[21] == 0xE8
    )
    rel32 = int.from_bytes(b[22:26], "little", signed=True)
    call_target = 0x6F028265 + 5 + rel32
    check("装载点指令序列 push 0; mov edx,7; mov ecx,0x6f9517e8; call → 0x6f066bb0", ok_seq and call_target == 0x6F066BB0)
    # 本地双源复核
    with open(GAME_DLL, "rb") as f:
        pe = f.read()
    off = va_to_file(pe, 0x6F028250)
    ok_local = off is not None and pe[off + 9:off + 26] == b[9:26]
    check("本地 Game.dll 直读同字节（双源一致，文件偏移 0x%X）" % (off or 0), ok_local)

    pc0280 = g(B, "procedure_pseudo_code", {"procedure": "0x6f0280e0"})
    ok_order = (
        "FUN_6f066bb0" in pc0280
        and "FUN_6f090b70" in pc0280
        and pc0280.index("FUN_6f066bb0") < pc0280.index("FUN_6f090b70")
        and 'Ordinal_542("FramedefErrors.log"' in pc0280
        and '"Engine.cpp"' in pc0280
    )
    check("FUN_6f0280e0 序：FUN_6f066bb0 → FramedefErrors.log → FUN_6f090b70（Engine.cpp 带）", ok_order)
    cl0280 = g(B, "procedure_callers", {"procedure": "0x6f0280e0"})
    check("FUN_6f0280e0 静态 callers 空（boot 带间接入口）", cl0280 == [])

    # ── 事实② 注册器双胎 FUN_6f066bb0（活）/FUN_6f066ac0（死）逐指令 ──
    pcac0 = g(C, "procedure_pseudo_code", {"procedure": "0x6f066ac0"})
    pcbb0 = g(C, "procedure_pseudo_code", {"procedure": "0x6f066bb0"})
    aac0 = g(C, "procedure_assembly", {"procedure": "0x6f066ac0"})
    abb0 = g(C, "procedure_assembly", {"procedure": "0x6f066bb0"})
    ok_body = (
        "FUN_6f07a930" in pcbb0 and "FUN_6f078c70" in pcbb0 and "FUN_6f07f6a0" in pcbb0
        and "FUN_6f069490" in pcbb0 and "FUN_6f078cc0" in pcbb0
        and 'already exists!' in pcbb0 and 'no handlers provided!' in pcbb0
    )
    check("注册器体：先 FUN_6f07a930 → 逐记录 FUN_6f078c70(基名)/FUN_6f07f6a0(派生名) → 查重 → FUN_6f069490 建节点", ok_body)
    ok_ins_bb0 = (
        "0x6fbb8994" in abb0 and "0x6fbb89b0" in abb0 and "0x6fbb89b8" in abb0
        and "MOV dword ptr [ESI + 0x1c], EAX" in abb0
        and "MOV dword ptr [ESI + 0x18], EAX" in abb0
        and "MOV dword ptr [ESI + 0x24], EAX" in abb0
        and "MOV dword ptr [ESI + 0x20], EAX" not in abb0
    )
    ok_ins_ac0 = (
        "MOV dword ptr [ESI + 0x20], EAX" in aac0
        and "MOV dword ptr [ESI + 0x1c], EAX" not in aac0
    )
    check("FUN_6f066bb0（活）写 node+0x18/+0x1c/+0x24，不写 +0x20", ok_ins_bb0)
    check("FUN_6f066ac0（死胎）唯一差异：record[2]→node+0x20 而非 +0x1c", ok_ins_ac0)
    clbb0 = g(C, "procedure_callers", {"procedure": "0x6f066bb0"})
    clac0 = g(C, "procedure_callers", {"procedure": "0x6f066ac0"})
    check("FUN_6f066bb0 callers=[FUN_6f0280e0]；FUN_6f066ac0 callers=[]（死代码）", clbb0 == ["0x6f0280e0"] and clac0 == [])

    # ── 事实③ 派发体 FUN_6f07a990 汇编级 ──
    asm = g(B, "procedure_assembly", {"procedure": "0x6f07a990"})
    pc990 = g(A, "procedure_pseudo_code", {"procedure": "0x6f07a990"})
    ok_asm = (
        asm.count("CMP ESI, 0x21") == 2
        and "CMP dword ptr [EDI], EBX" in asm
        and "CMP EAX, dword ptr [EDI + 0x18]" in asm
        and "MOV ECX, ESI" in asm and "CALL 0x6f078a00" in asm
        and "MOV ECX, dword ptr [EDI + 0x1c]" in asm
        and "MOV dword ptr [EDX + 0x100], ECX" in asm
        and "MOV EAX, dword ptr [EDI + 0x20]" in asm
        and "MOV dword ptr [EDX + 0x12c], EAX" in asm
        and "TEST AL, 0x2" in asm and "TEST EAX, 0x8000000" in asm
        and "PUSH 0x6f957f74" in asm and "PUSH 0x6f957fa4" in asm
        and "MOV dword ptr [EDX + 0x48], EAX" not in asm  # +0x48 只读不写
    )
    check("FUN_6f07a990：主表 33 槽两轮走查/派生兜底/位 0x2→+0x100←node+0x1c/位 0x8000000→+0x12c←node+0x20/双错误串", ok_asm)
    cl990 = g(A, "procedure_callers", {"procedure": "0x6f07a990"})
    check(
        "FUN_6f07a990 callers 恰四：FUN_6f07c2b0(Frame 语句)/FUN_6f06e990(BASE 施加)/FUN_6f071410(克隆)/FUN_6f070bb0(施加族)",
        sorted(cl990) == ["0x6f06e990", "0x6f070bb0", "0x6f071410", "0x6f07c2b0"],
    )
    pc78a = g(B, "procedure_pseudo_code", {"procedure": "0x6f078a00"})
    check("FUN_6f078a00=按主表槽 idx 调静态工厂 PTR_FUN_6f956eec[idx*2]", "PTR_FUN_6f956eec" in pc78a and "in_ECX * 2" in pc78a)

    # ── 事实④ 注册初始化器 FUN_6f07a930 仅走主表（E-0019 raw 复读互证）+ 三调用方 ──
    cl930 = g(A, "procedure_callers", {"procedure": "0x6f07a930"})
    check(
        "FUN_6f07a930 callers 三：FUN_6f066590(文件集装载)/FUN_6f066ac0(死)/FUN_6f066bb0(活)",
        sorted(cl930) == ["0x6f066590", "0x6f066ac0", "0x6f066bb0"],
    )
    path_e17 = os.path.join(REPO, "evidence/raw/out-20261110044251-e17-reginit-zbmf.json")
    e17, _ = load_calls(path_e17)
    pc930 = None
    for j in e17:
        if j.get("operation") == "procedure_pseudo_code":
            pc930 = j.get("normalized_result")
    ok930 = pc930 is not None and "0x107" in pc930 and "0x6f9517e8" not in pc930 and "PTR_DAT_6f956ee8" in pc930
    check("FUN_6f07a930 体（E-0019 raw 复读）：0..0x107=33 槽仅主表，零派生表引用", ok930)
    pc590 = g(C, "procedure_pseudo_code", {"procedure": "0x6f066590"})
    ok590 = (
        pc590.index("FUN_6f07a930") < pc590.index("FUN_6f066980") and "DAT_6fbb8acc = 1" in pc590
    )
    cl590 = g(C, "procedure_callers", {"procedure": "0x6f066590"})
    check("FUN_6f066590=文件集装载（FUN_6f07a930 先于逐文件 FUN_6f066980；DAT_6fbb8acc=1）；callers=[FUN_6f090b70]", ok590 and cl590 == ["0x6f090b70"])
    pc6980 = g(A, "procedure_pseudo_code", {"procedure": "0x6f066980"})
    ok6980 = (
        pc6980.index("FUN_6f067d10") < pc6980.index("FUN_6f06ada0")
        and "FUN_6f07fdb0" in pc6980 and "FUN_6f07fcd0" in pc6980
    )
    check("FUN_6f066980=逐文件编排：FUN_6f067d10(注册循环) 先于 FUN_6f06ada0(解析主体)", ok6980)
    clc250 = g(A, "procedure_callers", {"procedure": "0x6f06c250"})
    check("FUN_6f06c250(0x21 预备 33×0x430 行) 唯一 caller=FUN_6f067d10", clc250 == ["0x6f067d10"])
    pcc250 = g(A, "procedure_pseudo_code", {"procedure": "0x6f06c250"})
    check("FUN_6f06c250 体：0x430 步行 + TAllocatorHashTable<FRAMETOKENHANDLERDESC> vtable", "0x430" in pcc250 and "FRAMETOKENHANDLERDESC" in pcc250)

    # ── 事实⑤ Frame 语句链与名字接线 ──
    pcc2b0 = g(A, "procedure_pseudo_code", {"procedure": "0x6f07c2b0"})
    okc2b0 = (
        pcc2b0.index("Ordinal_590") < pcc2b0.index("FUN_6f07a990") < pcc2b0.index("FUN_6f07ac70")
        and "FUN_6f0739d0" in pcc2b0 and "FUN_6f07b0e0" in pcc2b0 and "FUN_6f07aae0" in pcc2b0
        and "DAT_6fbb898c + 4 + puVar2[0xb] * 0x430" in pcc2b0
        and "FUN_6f071cf0" in pcc2b0
    )
    check("FUN_6f07c2b0：intern→FUN_6f07a990→FUN_6f07ac70→名查/建(FUN_6f0739d0/FUN_6f07b0e0)→挂树→WITHCHILDREN(FUN_6f07aae0)→0x430 属性行", okc2b0)
    pcfee = g(A, "procedure_pseudo_code", {"procedure": "0x6f09fee0"})
    okfee = "FUN_6f09fa70" in pcfee and "*puVar1 = param_1" in pcfee
    clfee = g(A, "procedure_callers", {"procedure": "0x6f09fee0"})
    check("FUN_6f09fee0=裸插入（GetOrAdd+键回填）但 callers 空（E-0166 未决⑤候选作废）", okfee and clfee == [])
    pcee70 = g(C, "procedure_pseudo_code", {"procedure": "0x6f09ee70"})
    okee70 = "FUN_6f09f000(1,&local_20c)" in pcee70 and "+ 0x18) = in_EDX" in pcee70 and "duplicate frame" in pcee70
    cl930 = g(D, "procedure_callers", {"procedure": "0x6f09ee70"})
    check("FUN_6f09ee70=步进器建入侧（建入门 1、node+0x18=EDX 帧、重复告警）；callers=[FUN_6f0a1380]", okee70 and cl930 == ["0x6f0a1380"])
    pc1380 = g(E, "procedure_pseudo_code", {"procedure": "0x6f0a1380"})
    ok1380 = (
        '"CFrame.cpp",0x264' in pc1380 and '"CFrame.cpp",0x265' in pc1380
        and "FUN_6f09ee70" in pc1380 and "0x160" in pc1380 and "0x164" in pc1380
    )
    cl1380 = g(E, "procedure_callers", {"procedure": "0x6f0a1380"})
    check("FUN_6f0a1380=CFrame::SetName（CFrame.cpp:0x264/0x265、+0x160 名/+0x164 帧、调 FUN_6f09ee70）；callers=[FUN_6f095a50 走查器]", ok1380 and cl1380 == ["0x6f095a50"])
    cl9f000 = g(A, "procedure_callers", {"procedure": "0x6f09f000"})
    check("FUN_6f09f000 callers={FUN_6f09ee70 建入, FUN_6f09ef40 纯查}（两层拓扑读侧 E-0166 维持）", sorted(cl9f000) == ["0x6f09ee70", "0x6f09ef40"])

    # ── 事实⑥ 类型名表 DAT_6fbb9094 四读者带定界 ──
    xr2 = g(D, "xrefs", {"address": "0x6fbb9094"})
    ok9094 = sorted(xr2) == ["0x6f078cd3", "0x6f078d22", "0x6f07a94b", "0x6f07f6bd"]
    in_78cc0 = 0x6F078CC0 <= 0x6F078CD3 < 0x6F078D10
    in_78d10 = 0x6F078D10 <= 0x6F078D22 < 0x6F07A930
    check("DAT_6fbb9094 四引用：0x6f078cd3∈FUN_6f078cc0(名→哈希)/0x6f078d22∈FUN_6f078d10(哈希→名)/0x6f07a94b∈FUN_6f07a930/0x6f07f6bd∈FUN_6f07f6a0", ok9094 and in_78cc0 and in_78d10)

    # ── 事实⑦ 克隆/施加族第四调用方 ──
    pc1410 = g(C, "procedure_pseudo_code", {"procedure": "0x6f071410"})
    ok1410 = "FUN_6f07a990(0)" in pc1410 and "FUN_6f0739d0" in pc1410 and "FUN_6f072430" in pc1410 and "FUN_6f071cf0" in pc1410
    check("FUN_6f071410=克隆链（名查定义→FUN_6f07a990→FUN_6f072430→挂树）", ok1410)
    pcbb02 = g(D, "procedure_pseudo_code", {"procedure": "0x6f070bb0"})
    check("FUN_6f070bb0(施加族)含 FUN_6f07a990 调用（克隆子帧同派发）", "FUN_6f07a990" in pcbb02)
    pcf6a0 = g(A, "procedure_pseudo_code", {"procedure": "0x6f07f6a0"})
    okf6a0 = "DAT_6fbb9094" in pcf6a0 and "puVar3[7] = in_EDX" in pcf6a0 and "Ordinal_507" in pcf6a0
    check("FUN_6f07f6a0=名注册（DAT_6fbb9094 节点 {哈希,·,·,工厂=node[7],intern 名=node[8]}）", okf6a0)
    pc8c70 = g(A, "procedure_pseudo_code", {"procedure": "0x6f078c70"})
    ok8c70 = "Ordinal_508" in pc8c70 and "PTR_FUN_6f956eec" in pc8c70 and "0x21" in pc8c70
    check("FUN_6f078c70=按名走静态主表取工厂（Ordinal_508 比对，33 槽）", ok8c70)

    # ── 汇总 ──
    npass = sum(1 for _, ok, _ in RESULTS if ok)
    emit("E-0173 摘要：F-VARIANT GLUE 变体注册消费路径（取证窗丙，2026-11-12）")
    emit("目标: Game.dll sha256 " + TARGET_SHA)
    emit("raw: " + "; ".join("%s=%s sha256 %s" % (t, RAWS[i][1].split("/")[-1], sha_by_tag[t]) for i, t in enumerate(["a", "b", "c", "d", "e"])))
    emit("断言: %d/%d PASS" % (npass, len(RESULTS)))
    emit()
    emit("== 事实① 静态派生表唯一读方=装载链头 FUN_6f0280e0，boot 期一次性注册 ==")
    emit("xrefs(0x6f9517e8) 全库唯一=0x6f028260 ∈ FUN_6f0280e0（Engine.cpp 装载带，静态 callers 空）。")
    emit("装载点指令（REA read_bytes + 本地 Game.dll 双源同字节，文件偏移 0x%X）：" % (off or 0))
    emit("  0x6f028259: 6A 00            push 0                    ; 错误槽=默认 0x6fb598f4")
    emit("  0x6f02825b: BA 07 00 00 00   mov edx,7                ; 记录数=7")
    emit("  0x6f028260: B9 E8 17 95 6F   mov ecx,0x6f9517e8       ; 静态派生表（E-0030 七行）")
    emit("  0x6f028265: E8 46 E9 03 00   call FUN_6f066bb0        ; 注册器（活胎）")
    emit("FUN_6f0280e0 序：…FUN_6f0e3390 → FUN_6f066bb0(派生注册) → Ordinal_542(\"FramedefErrors.log\") → FUN_6f090b70(FrameDef.toc 全量解析) → …FUN_6f09a430(输入面)…——**派生表在 FDF 解析之前注册**（装载期，非控件创建期）。")
    emit()
    emit("== 事实② 注册器=FUN_6f066bb0（活，boot 唯一 caller=FUN_6f0280e0）；FUN_6f066ac0=死双胎 ==")
    emit("两体逐指令等长同构，唯一差异一行：")
    emit("  FUN_6f066bb0 @0x6f066c3f: MOV dword ptr [ESI+0x1c],EAX   ; record[2]→node+0x1c（活通道）")
    emit("  FUN_6f066ac0 @0x6f066b55: MOV dword ptr [ESI+0x20],EAX   ; record[2]→node+0x20（死通道）")
    emit("FUN_6f066ac0 callers=[]（零静态调用方）。注册器体（汇编+伪码双档）：")
    emit("  首调 FUN_6f07a930（主表 33 型幂等注册）；")
    emit("  逐记录（0x10 步长 {派生名,基名,工厂,0}）：FUN_6f078c70(基名)→静态主表 33 槽 Ordinal_508 比对取**基型工厂**；")
    emit("  FUN_6f07f6a0(派生名,基型工厂)→类型名表 DAT_6fbb9094 建节点 {node[0]=名哈希,node[7]=基型工厂,node[8]=intern 名}——**7 派生名也入类型名表，指向基型工厂**；")
    emit("  查重走运行时派生表（DAT_6fbb89b0/89b8，重复告警 \"Warning, handler for frame type \\\"%s\\\" already exists!\"@0x6f9569d8）；")
    emit("  未命中 GetOrAdd：MOV ECX,0x6fbb8994; CALL FUN_6f069490——**运行时派生表=TSHashTable 对象 0x6fbb8994（+0x1c=桶 0x6fbb89b0/+0x24=掩码 0x6fbb89b8，E-0161 同构；注册表对象 0x6fbb8984 的成员，E-0062 事实⑤维持）**；")
    emit("  节点回填：node[0]=派生名哈希；node+0x18=FUN_6f078cc0(基名)=**基名哈希**；node+0x1c=record[2]=**派生（Glue）工厂**；node+0x24=record[3]=0。")
    emit()
    emit("== 事实③ 派发体 FUN_6f07a990（E-0053 事实⑥骨架+本刀汇编终裁）四调用方 ==")
    emit("callers 恰四：FUN_6f07c2b0（Frame 语句 0x117 薄包装链）/FUN_6f06e990（BASE 施加·子帧克隆）/FUN_6f071410（第二克隆链）/FUN_6f070bb0（施加族）。")
    emit("ECX=查询名哈希（调用侧 Ordinal_590 intern）。三轮走查：")
    emit("  ① 主表 33 槽：Ordinal_590(静态名)==ECX ∧ 工厂非空 → MOV ECX,ESI; CALL FUN_6f078a00 → **静态主表工厂 PTR_FUN_6f956eec[idx*2] 建 IFD**；")
    emit("  ② 派生兜底：桶走查 node[0]==ECX → 第二轮主表走查 Ordinal_590(静态名)==node+0x18（基名哈希）→ FUN_6f078a00(基型 idx) → **基型工厂建 IFD（类型 id=基型）**；")
    emit("    后处理（读创建体 +0x48 位域，只读不写）：TEST AL,0x2 命中 → [IFD+0x100]=node+0x1c（**派生 Glue 工厂装入 IFD+0x100**）；")
    emit("    否则 TEST EAX,0x8000000 命中 → [IFD+0x12c]=node+0x20（boot 注册器不写 +0x20 → 该通道经活注册器恒 0；+0x20 写入只存在于死胎 FUN_6f066ac0）；")
    emit("  ③ 基名不在主表 → 错误串 0x6f957fa4（无引号变体）；两轮全 miss → 0x6f957f74 \"(%s//%d) Error, unrecognized frametype \\\"%s\\\"!\"（E-0053 在档）。")
    emit()
    emit("== 事实④ 时机分层：boot 一次注册 / 逐装载会话主表幂等重建 / 派生表不重建 ==")
    emit("FUN_6f07a930 callers 三：FUN_6f066590（文件集装载头，caller=FUN_6f090b70）+两注册器（首调幂等）。FUN_6f066590：FUN_6f07a930 先于逐文件 FUN_6f066980，置 DAT_6fbb8acc=1；FUN_6f066980：FUN_6f067d10（语句表+FUN_6f06c250(0x21) 预备 33×0x430 行——TAllocatorHashTable<FRAMETOKENHANDLERDESC,HASHKEY_NONE,256> 每型一表）先于 FUN_6f06ada0 解析主体。**派生表注册只在 FUN_6f0280e0 一次，逐文件装载不重走**。")
    emit()
    emit("== 事实⑤ GLUE 变体帧名解析落链（「按基名派生建帧」定案） ==")
    emit("Frame 语句 FUN_6f07c2b0：Ordinal_590(类型名) → FUN_6f07a990（GLUE 名主表 miss→派生兜底）→ 基型工厂建 IFD（类型 id=基型 → 属性派发 0x430 行/INHERITS APPLY 树全走基型谱系）→ 位 0x2 基型把 Glue 工厂装 IFD+0x100（运行时建帧工厂换装——E-0065 ⑦ factory(\"GLUEBUTTON\")=None 之解：GLUE 工厂不在 WRAPPERS 层，走 IFD+0x100）→ FUN_6f07ac70(默认) → 名查 FUN_6f0739d0/miss 建 FUN_6f07b0e0 → 挂树 FUN_6f071cf0/FUN_6f067e00 → WITHCHILDREN FUN_6f07aae0 → 属性循环按 puVar2[0xb](=+0x2c 类型 id) 取 DAT_6fbb898c+4+id*0x430 行。")
    emit()
    emit("== 事实⑥ 与查名两层的接线（E-0163/E-0166 拓扑收口） ==")
    emit("四张名/哈希表分工定案：① DAT_6fbb9094 类型名表（33+7 条；读=FUN_6f078cc0 名→哈希/FUN_6f078d10 哈希→名/注册查重两处）；② 0x6fbb8994 运行时派生表（7 条）；③ FUN_6f0739d0 帧定义名表（FUN_6f07c2b0 建入）；④ 步进器 DAT_6fbb9ea4（E-0163）。")
    emit("**步进器建入端收口（E-0166 未决⑤）**：FUN_6f09fee0（裸插入）callers 空——非建入端；真建入端=装配走查器 FUN_6f095a50（E-0168 事实④）→ FUN_6f0a1380=**CFrame::SetName**（CFrame.cpp:0x264 释放旧 intern 名/+0x160 存新名；0x265 intern；调 FUN_6f09ee70（EDX=帧）→ FUN_6f09f000(1=建入门) → node+0x18=帧指针；重复名告警 \"Warning, trying to add duplicate frame \\\"%s\\\" in context %d!\"；+0x164=帧）。FUN_6f09c700 登记表（DAT_6fbb9dc0/9dc8，槽55 公共头）=定义→屏持有者绑定，另表维持（E-0070/E-0163）。")
    emit()
    emit("== 互证 ==")
    emit("E-0030（派生表七行数据面/工厂区 0x6f025e00-0x6f026110——record[2] 即其工厂字段）、E-0019（FUN_6f07a930 仅主表 33 槽复读互证）、E-0053 事实⑥（派发骨架+错误串+克隆链）、E-0062 事实①②⑤（FUN_6f067d10 尾 push 0x21 预备/Frame 语句链/对象身份 0x6fbb8984+0x2c/0x34）、E-0052（33 工厂=IFD 层/类型 id 线索；未决② IFD→包装桥=IFD+0x100 消费面，本刀定位不解）、E-0108 事实⑤（派生工厂体=Ordinal_401(\"Glue/<类>.h\")+ctor）、E-0065 ⑦（factory(\"GLUEBUTTON\")=None 之解）、E-0163/E-0166（两层拓扑读侧/查名寄存器流）、E-0168 事实④（走查器 FUN_6f095a50=SetName 上游）、E-0161（TSHashTable +0x1c/+0x24 同构）。")
    emit()
    emit("== 适用范围 ==")
    emit("静态语义面（boot 注册/装载编排/派发/名字接线）。不含：IFD+0x100 的运行时消费点（E-0052 未决② 桥接层）、IFD 构造带 0x6f06f/0x6f08（E-0051 刀面）、运行时逐帧行为。")
    emit()
    emit("== 未决 ==")
    emit("① IFD+0x48 位 0x2/位 0x8000000 的逐型取值表未枚举（IFD ctor 带 0x6f06f/0x6f08 归 E-0051 刀面）——7 变体经 +0x100/+0x12c 两通道的逐型分派未定，但活注册器只写 +0x1c 通道为字节级事实；")
    emit("② IFD+0x100 消费点（基型→Glue 运行时工厂换装的读取侧）=E-0052 未决② 桥接调用链，本刀仅定位语义（Glue 工厂装入），未取证读取点；")
    emit("③ 死胎 FUN_6f066ac0 的 +0x20 通道设计意图（位 0x8000000 型变体数据）无静态调用方，是否有间接引用未证；")
    emit("④ FUN_6f09ef60（SetName 首调，疑取当前帧上下文）体未取证；")
    emit("⑤ FUN_6f069490（派生表 GetOrAdd）内层体与 FUN_6f078cc0/FUN_6f078d10 两小体全文（本刀仅引用带定界）。")
    emit()
    for idx, ok, label in RESULTS:
        emit("%s %d %s" % ("PASS" if ok else "FAIL", idx, label))
    out = os.path.join(REPO, "evidence", "summaries", "e0173-glue-variant.txt")
    with open(out, "wb") as f:
        f.write(("\n".join(LINES) + "\n").encode("utf-8"))
    print("%d/%d PASS -> %s" % (npass, len(RESULTS), out))
    return 0 if npass == len(RESULTS) else 1


if __name__ == "__main__":
    sys.exit(main())
