#!/usr/bin/env python3
"""E-0051：INHERITS 施加分发表全 33 槽函数体定界 + 施加语义摘要（零桥）。

E-0050 未决 1 收口刀。job-e50b 批量反编译 33 槽：10 得伪码、23 procedure
未解析（job-e50d 复核 23/23 not_in_procedure）。本探针按 E-0050 指明的
补齐路径——「先用字节级解码定界（E-0049 解码器并集）」——对全部 33 槽
（含已得伪码的 10 槽，统一口径）本地解码，并机械提取施加语义：

  - 守卫对（src==0 / dst==src）
  - 父槽调用（call 目标 ∈ 33 槽集）/ 尾跳父槽（jmp 目标 ∈ 33 槽集）
  - 属性拷贝集（mov reg,[esi+X] → mov [edi+Y],reg 指令对）
  - 串成员拷贝（call 0x6f0512e0 前的 push [edi+X] 实参形状）
  - 其他直接调用（按调用形状聚合，不做行业命名）

零桥纪律：不投共享队列；解码器复用 E-0049 并集（probe_e0046_boot_outer
.decode_one46 → parse_e0035_gamemain → parse_e0034_war3load 回退），
本探针不改动共用文件。

输出：evidence/summaries/e0051-inherits23-bodies.txt（确定性，无时间戳）。
"""

import hashlib
import json
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
import probe_e0046_boot_outer as e46  # noqa: E402  (decode_one46 / Undecodable46)
import parse_e0035_gamemain as base  # noqa: E402  (Undecodable / REGS)
import parse_e0034_war3load as o34  # noqa: E402  (Undecodable)

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
RAW_E50D = Path(__file__).resolve().parents[1] / "raw" / (
    "out-20261110100119-e50d-unresolved-resolve-9zk1.json")
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0054-inherits-delegates.txt"

IMAGE_BASE = 0x6F000000  # E-0050/E-0035 登记；运行时按 PE 头断言
TYPE_TABLE_VA = 0x6F956EE8       # E-0016/E-0030：33 项 {char* 名, 工厂} + 终哨
TYPE_TABLE_END_VA = 0x6F956FF0   # 终哨 {NULL, 0x189}
DISPATCH_TABLE_VA = 0x6FB66028   # E-0027/E-0050：33 槽施加函数 + 终哨 0x1bf
DISPATCH_SENTINEL_VA = 0x6FB660AC
INSTR_LIMIT = 600
FOLLOW_JMP_LIMIT = 8

# e50b 23 失败槽（E-0050 未决 1）；e50d 16B 前缀互证对象。
E50B_FAIL = {
    0x6F0812F0, 0x6F0829F0, 0x6F084280, 0x6F084520, 0x6F084BF0,
    0x6F085FC0, 0x6F086550, 0x6F0879C0, 0x6F088050, 0x6F089210,
    0x6F08A380, 0x6F08A890, 0x6F08B3D0, 0x6F08BB30, 0x6F08C540,
    0x6F08CA00, 0x6F08D2E0, 0x6F08D4A0, 0x6F08D610, 0x6F08D790,
    0x6F08DF20, 0x6F08E090, 0x6F08E5C0,
}

RE_MOV_LD = re.compile(r"^mov (\w+), \[esi\+0x([0-9a-f]+)\]$")
RE_MOV_ST = re.compile(r"^mov \[edi\+0x([0-9a-f]+)\], (\w+)$")
RE_LEA_EDI = re.compile(r"^lea \w+, \[edi\+0x([0-9a-f]+)\]$")
RE_PUSH = re.compile(r"^push (\w+)$")


def load_e50d_prefixes():
    d = json.loads(RAW_E50D.read_text(encoding="utf-8"))
    out, cur = {}, None
    for r in d["results"][1:]:
        j = json.loads(r["result"]["content"][0]["text"])
        nr = j.get("normalized_result", j)
        if r["call"]["tool"] == "resolve_containing_procedure":
            cur = int(nr["query_address"], 16)
            assert nr["reason"] == "not_in_procedure", (cur, nr)
        elif r["call"]["tool"] == "read_bytes" and cur is not None:
            assert nr["complete"] and nr["returned_bytes"] == 16, nr
            out[cur] = bytes.fromhex(nr["bytes_hex"])
            cur = None
    assert len(out) == 23, len(out)
    return out


def decode_function(blob, text_va, entry_va):
    """从 entry 线性解码；条件分支目标入队、无条件 jmp 跟随（有限跳）；
    每条线性流终止于 ret / undecodable / 上限。"""
    instrs = {}
    calls, branches, rets = [], [], []
    visited_heads = set()
    undecodable = []
    work = [entry_va]
    follows = 0
    while work:
        head = work.pop()
        if head in visited_heads:
            continue
        visited_heads.add(head)
        i, count = head - text_va, 0
        while count < INSTR_LIMIT:
            if i < 0 or i >= len(blob):
                undecodable.append((head, "节外 0x%x" % (text_va + i)))
                break
            va = text_va + i
            try:
                n, mnem, args = e46.decode_one46(blob, i, va)
            except (e46.Undecodable46, base.Undecodable, o34.Undecodable) as e:
                undecodable.append((head, "Undecodable@0x%x: %s" % (va, e)))
                break
            if va in instrs:
                break  # 汇合点
            instrs[va] = (n, blob[i:i + n].hex(" "), mnem, args)
            count += 1
            if mnem == "ret":
                rets.append(va)
                break
            if mnem == "call" and args.startswith("0x"):
                calls.append((va, int(args, 16)))
            if mnem == "jmp":
                if args in base.REGS or args.startswith(("[", "dword")):
                    break
                tgt = int(args, 16)
                branches.append((va, "jmp", tgt))
                if 0 <= tgt - text_va < len(blob) and follows < FOLLOW_JMP_LIMIT:
                    follows += 1
                    work.append(tgt)
                break
            if (mnem.startswith("j") and mnem != "jmp") or mnem == "jcc32":
                tgt = int(args, 16)
                branches.append((va, mnem, tgt))
                if 0 <= tgt - text_va < len(blob):
                    work.append(tgt)
            i += n
    lo = min(instrs)
    hi = max(va + rec[0] for va, rec in instrs.items())
    after = blob[hi - text_va:hi - text_va + 1] if hi - text_va < len(blob) else b""
    return {
        "entry": entry_va, "lo": lo, "hi": hi, "span": hi - lo,
        "instrs": instrs, "calls": calls, "branches": branches,
        "rets": rets, "undecodable": undecodable,
        "cc_pad": bool(after) and after[0] == 0xCC,
    }


def semantics(f, slot_set):
    """从解码清单机械提取施加语义——**只认自有段指令**（va ≥ 入口）。
    回卷块（va < 入口，由分支目标拉入）不参与父槽/拷贝/助手归因，
    只作为委派目标记录，防跨函数污染（BUTTON 案实证）。"""
    entry = f["entry"]
    seq = [va for va in sorted(f["instrs"]) if va >= entry]
    copy_pairs = []           # (src_off, dst_off) 标量属性拷贝
    str_members = []          # call 0x6f0512e0 形状的串成员拷贝 dst 偏移
    helpers = {}              # 非槽直接调用 → 次数
    parent = None             # call 目标 ∈ 33 槽（先父后自有拷贝）
    delegates = []            # 委派控制转移 (mnem, 目标, 目标∈槽集)
    last_ld = None
    last_pushes = []
    last_lea_edi = None
    for va in seq:
        n, hx, mnem, args = f["instrs"][va]
        m = RE_MOV_LD.match("%s %s" % (mnem, args))
        if m:
            last_ld = (m.group(1), int(m.group(2), 16))
        m = RE_MOV_ST.match("%s %s" % (mnem, args))
        if m and last_ld and m.group(2) == last_ld[0]:
            copy_pairs.append((last_ld[1], int(m.group(1), 16)))
            last_ld = None
        m = RE_LEA_EDI.match("%s %s" % (mnem, args))
        if m:
            last_lea_edi = int(m.group(1), 16)
        m = RE_PUSH.match("%s %s" % (mnem, args))
        if m:
            last_pushes.append(m.group(1))
        if mnem == "call" and args.startswith("0x"):
            tgt = int(args, 16)
            if tgt in slot_set:
                parent = tgt
            elif tgt == 0x6F0512E0:
                str_members.append((va, last_pushes[-1] if last_pushes else None,
                                    last_lea_edi))
                last_pushes = []
            else:
                helpers[tgt] = helpers.get(tgt, 0) + 1
        if mnem == "jmp" and args.startswith("0x"):
            tgt = int(args, 16)
            delegates.append((mnem, tgt, tgt in slot_set))
        elif (mnem.startswith("j") and mnem != "jmp" and args.startswith("0x")
              and int(args, 16) in slot_set):
            delegates.append((mnem, int(args, 16), True))
    guards = []
    for va in seq:
        if va >= entry + 0x20:
            break
        mnem, args = f["instrs"][va][2], f["instrs"][va][3]
        if mnem in ("test", "cmp") and args.replace(" ", "") in (
                "edx, edx", "esi, esi", "ecx, edx", "edi, esi", "edi, edi"):
            guards.append("%s %s" % (mnem, args))
    own_hi = max(va + f["instrs"][va][0] for va in seq) if seq else entry
    # 委派只认「流出 own 段」的转移（target < entry 或 > own_hi）；
    # 段内 jmp（循环回边/跳步）不是委派（EDITBOX/SIMPLEFRAME 案实证）。
    delegates = [(m, t, s) for (m, t, s) in delegates
                 if t < entry or t > own_hi]
    return {
        "copy_pairs": copy_pairs, "str_members": str_members,
        "helpers": helpers, "parent": parent, "delegates": delegates,
        "guards": guards, "own_hi": own_hi,
        "shared_blocks": sorted(va for va in f["instrs"] if va < entry),
        "shared_hi": (max(f["instrs"][va][0] + va for va in f["instrs"]
                          if va < entry) if any(va < entry for va in f["instrs"]) else None),
    }


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    raw = DLL.read_bytes()
    pe = Pe(DLL)
    assert pe.image_base == IMAGE_BASE, hex(pe.image_base)
    tva_rva, tra, trs = pe.text_span()
    tva = IMAGE_BASE + tva_rva
    blob = pe.data[tra:tra + trs]

    def u32va(va):
        off = pe.off(va - IMAGE_BASE)
        return struct.unpack_from("<I", pe.data, off)[0]

    def cstrva(va):
        off = pe.off(va - IMAGE_BASE)
        e = pe.data.index(b"\0", off)
        return pe.data[off:e].decode("latin1")

    # 33 型名（注册序）+ 施加分发表 33 槽，两表槽序互证
    names, factories = [], []
    for k in range(33):
        nva, fva = u32va(TYPE_TABLE_VA + 8 * k), u32va(TYPE_TABLE_VA + 8 * k + 4)
        names.append(cstrva(nva))
        factories.append(fva)
    assert u32va(TYPE_TABLE_END_VA) == 0 and u32va(TYPE_TABLE_END_VA + 4) == 0x189
    slots = [u32va(DISPATCH_TABLE_VA + 4 * k) for k in range(33)]
    assert u32va(DISPATCH_SENTINEL_VA) == 0x1BF, hex(u32va(DISPATCH_SENTINEL_VA))
    assert all(tva <= s < tva + len(blob) for s in slots)
    slot_set = set(slots)

    # e50d 16B 前缀互证（23 失败槽）+ .text 覆盖
    prefixes = load_e50d_prefixes()
    asserts = 25  # 1 哈希 + 1 槽序哨 + 23 前缀（汇总行用）
    for a in sorted(E50B_FAIL):
        off = a - tva
        assert 0 <= off and off + 16 <= len(blob), hex(a)
        assert blob[off:off + 16] == prefixes[a], ("e50d 前缀不符", hex(a))

    lines = []
    def emit(s=""):
        lines.append(s)

    emit("# E-0054 INHERITS 施加链委派边增补 + 33 槽摘要（probe_e0054_inherits_delegates.py 确定性重生成）")
    emit("# 身份：Game.dll 长度=%d sha256=%s" % (len(raw), hashlib.sha256(raw).hexdigest()))
    emit("# .text va=0x%x ra=0x%x rsize=0x%x；解码器=E-0049 并集（e46→e35→e34）" % (tva, tra, trs))
    emit("# 输入：分发表 0x%x 33 槽（哨 0x1bf 断言过）+ 主表 0x%x 33 型名（终哨断言过）" % (
        DISPATCH_TABLE_VA, TYPE_TABLE_VA))
    emit("# 语义提取规则（机械，无行业命名）：")
    emit("#   守卫=入口 0x20B 内 test/cmp {edx/esi, ecx/edi} 对；父槽=call/jmp 目标∈33槽；")
    emit("#   属性拷贝=mov reg,[esi+X]→mov [edi+Y],reg 指令对；串成员=call 0x6f0512e0 形状")
    emit("# 断言（探针内置，任一失配即中止）：image_base、主表终哨 {NULL,0x189}、分发表哨 0x1bf、")
    emit("#   33 槽全落 .text、e50d 23 前缀逐字节、e50d 23 复核 reason=not_in_procedure——全过")
    emit("# 交叉验证（e51a job，共享桥 Ghidra 12.1.4）：0x6f0812f0=PUSH ESI、0x6f08d610=TEST EDX,EDX、")
    emit("#   0x6f08df4d=JMP 0x6f08dcd0——三地址助记符与本地解码器一致；e50b 10 伪码形态互证（TEXT 偏移面 ⊇ 标量对）")
    emit("# 口径：标量拷贝偏移=「mov reg,[esi+X]→mov [edi+Y],reg 指令对」机械提取，是拷贝集**下界**；")
    emit("#   0x6f1205ce/0x6f120688（未命名，疑 CRT 块拷贝族）另行搬运的范围不在标量对内，见各槽清单")
    emit()

    funcs = [decode_function(blob, tva, s) for s in slots]
    sems = [semantics(f, slot_set) for f in funcs]
    addr2name = {slots[k]: names[k] for k in range(33)}

    # 槽序总表
    emit("## 全 33 槽总表（槽序=注册序；own=自有段=入口起连续指令；委派=自有段流出的槽目标跳转；拷贝=自有段标量槽对）")
    emit()
    emit("| # | 型名 | 施加器 VA | e50b | own 段 | 父槽 call | 委派 | 标量拷贝偏移 | 串成员 | 其他调用 | CC |")
    emit("|---|---|---|---|---|---|---|---|---|---|---|")
    for k in range(33):
        f, s = funcs[k], sems[k]
        copies = sorted({p[0] for p in s["copy_pairs"]})
        cstr = ",".join("+0x%x" % c for c in copies) if copies else "—"
        pstr = addr2name.get(s["parent"], "—") if s["parent"] else "—"
        dstr = ",".join("%s→%s" % (m, addr2name[t] if in_slot else "0x%08x" % t)
                        for m, t, in_slot in s["delegates"]) or "—"
        hstr = ",".join("0x%x×%d" % (h, c) for h, c in sorted(s["helpers"].items())) or "—"
        emit("| %d | %s | 0x%08x | %s | 0x%x..0x%x | %s | %s | %s | %d | %s | %s |" % (
            k, names[k], slots[k], "FAIL" if slots[k] in E50B_FAIL else "ok",
            slots[k], s["own_hi"], pstr, dstr, cstr, len(s["str_members"]), hstr,
            "Y" if f["cc_pad"] else "n"))
    emit()

    # 父链图
    emit("## 施加器父链（call=先父后自有拷贝；守卫跳=非空且非自才委派；尾跳=自有拷贝后再委派）")
    emit()
    for k in range(33):
        s = sems[k]
        edges = []
        if s["parent"]:
            edges.append("call→%s" % addr2name[s["parent"]])
        for m, t, in_slot in s["delegates"]:
            edges.append("%s→%s" % (m, addr2name[t] if in_slot else "0x%08x(共享块)" % t))
        emit("- %-2d %-22s %s" % (k, names[k], " ".join(edges) if edges else "（无父槽/委派——根或独立）"))
    emit()

    # 共享尾块注记（回卷区，未参与归因）
    for k in range(33):
        if sems[k]["shared_blocks"]:
            emit("## 注：槽 %d %s（0x%08x）拉入回卷块 0x%08x..0x%08x（指令清单标「共享块」，不参与语义归因）" % (
                k, names[k], slots[k], sems[k]["shared_blocks"][0],
                sems[k]["shared_hi"]))
    emit()

    # 23 失败槽完整清单（e50b 伪码覆盖的 10 槽不重复列）
    emit("## 23 未定义过程完整指令清单（e50d 前缀互证过）")
    emit()
    for k in range(33):
        if slots[k] not in E50B_FAIL:
            continue
        f = funcs[k]
        emit("### 槽 %d %s FUN_%08x（span 0x%x..0x%x = %dB，%d 指令，%d ret）" % (
            k, names[k], f["entry"], f["lo"], f["hi"], f["span"],
            len(f["instrs"]), len(f["rets"])))
        if f["undecodable"]:
            for _, why in f["undecodable"]:
                emit("  [未解码] %s" % why)
        for va in sorted(f["instrs"]):
            n, hx, mnem, args = f["instrs"][va]
            mark = "" if va >= f["entry"] else "  ; 共享块"
            emit("  %08x  %-24s %-8s %s%s" % (va, hx, mnem, args, mark))
        if f["cc_pad"]:
            emit("  ; ret 后 CC 填充=函数尾证据")
        emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("written:", OUT, len(lines), "lines")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
