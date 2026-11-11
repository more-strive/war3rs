#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0102 F-EVT-SRC 残刀——每屏事件号全表 + 0x40090064 全库普查 + fire 链定案。

输入（全部在库 raw，零新桥亦可复跑）：
  E-0064 e64a/e64b（102 屏覆写体）、E-0070 e70a/e70b（非 57 槽族+助手族）、
  E-0059 e59a×2/e59b（61+ 体）、E-0101 e101a/b/c（绑定原语三体）、
  本刀 e102a（6 补证体+33 归属）、e102b（30 fire 含函数体）、e102c（键函数四体）、
  e102d（fire 下游三体）、e102e（6f056340 调用方+info）、e102f（6f056300 调用方+双体）。
断言：目标哈希、24 屏槽55/槽3 体齐全（Title 槽3 除外，登记未投）、
      注册助手家族体验、全部注册事件号 ⊆ 该屏槽3 case、
      普查位点 33(.text)+2(.data)、归属 30 函数、fire 链结构
      （6f056300→6f056340 唯一调用边、6f056300 零直接调用方、桶走查体三形态）。
输出：evidence/summaries/e0102-screen-events.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import struct
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
OUT = SUM / "e0102-screen-events.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAW_OLD = [
    "out-20261110134412-e64a-overrides-nrdw.json",
    "out-20261110134420-e64b-overrides-4ljg.json",
    "out-20261110135411-e70a-family-elv6.json",
    "out-20261110135412-e70b-helpers-7x1o.json",
    "out-20261110131106-e59a-gluefaces-yop8.json",
    "out-20261110131144-e59a-slots-ge93.json",
    "out-20261110131153-e59b-slots-7wd4.json",
    "out-20261111050458-e101a-eventsrc-mgft.json",
    "out-20261111050544-e101b-bind-yjbp.json",
    "out-20261111050722-e101c-slot2-1jdo.json",
]
RAW_NEW = [
    "out-20261111062243-e102a-eventtable-rgqn.json",
    "out-20261111062446-e102b-fire-fn-y48k.json",
    "out-20261111063238-e102c-keyfns-ccvn.json",
    "out-20261111063337-e102d-firedeep-5gfa.json",
    "out-20261111063531-e102e-fire-callers.json",
    "out-20261111063551-e102f-fire-entry.json",
]
checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def sha256(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def body_map(files):
    """地址 -> (伪码, status)；normalized_result 兼容 items 表与纯串两形态。"""
    m = {}
    subj = {}
    for f in files:
        d = json.loads((RAW / f).read_text(encoding="utf-8"))
        for r in d["results"]:
            try:
                inner = json.loads(r["result"]["content"][0]["text"])
            except Exception:
                continue
            s = inner.get("subject", {}).get("digest", {}).get("sha256")
            if s:
                subj[f] = s
            nr = inner.get("normalized_result")
            if isinstance(nr, dict) and nr.get("items"):
                for it in nr["items"]:
                    if it.get("pseudocode"):
                        m.setdefault(it["address"], (it["pseudocode"], it["status"]))
            elif isinstance(nr, str) and nr.strip():
                m.setdefault(r["call"]["args"].get("procedure"), (nr, "ok"))
            elif isinstance(nr, list):
                pass
    return m, subj


def pe():
    data = GAME.read_bytes()
    pe_off = int.from_bytes(data[0x3C:0x40], "little")
    nsec = int.from_bytes(data[pe_off + 6:pe_off + 8], "little")
    opt = int.from_bytes(data[pe_off + 20:pe_off + 22], "little")
    base = int.from_bytes(data[pe_off + 52:pe_off + 56], "little")
    secs = []
    for i in range(nsec):
        o = pe_off + 24 + opt + i * 40
        name = data[o:o + 8].rstrip(b"\x00").decode()
        vsz, va, rsz, roff = [int.from_bytes(data[o + 8 + k * 4:o + 12 + k * 4], "little") for k in range(4)]
        secs.append((name, va, max(vsz, rsz), roff))

    def va2off(va):
        rva = va - base
        for _n, v, sz, ro in secs:
            if v <= rva < v + sz:
                return ro + (rva - v)
        raise ValueError(hex(va))

    return data, base, secs, va2off


def vt_line():
    """E-0064 摘要屏表解析：idx, name, class, vtable VA, 槽数。"""
    out = []
    pat = re.compile(r"\s*(\d+) (\S+)\s+(\S+)\s+vtable (0x[0-9a-f]+)（(\d+) 槽")
    for line in (SUM / "e0064-screen-vtables.txt").read_text(encoding="utf-8").splitlines():
        m = pat.match(line)
        if m:
            out.append((int(m.group(1)), m.group(2), m.group(3), int(m.group(4), 16), int(m.group(5))))
    return out


HELPERS = ["6f2922d0", "6f2c3590", "6f2c3680", "6f2c36c0", "6f2c3700", "6f2c3740",
           "6f2c3780", "6f2c37c0", "6f2c3800", "6f2c3840", "6f2c38c0", "6f2c3900", "6f2c3940"]
reg_re = re.compile(r'FUN_(?:' + "|".join(HELPERS) + r')\("([^"]+)"\s*,\s*(0x[0-9a-f]+|\d+)\s*[,)]')
case_re = re.compile(r"case (0x[0-9a-f]+|\d+):")


def classify_sites(data, va2off, secs, base, names):
    """0x40090064 全库位点 → (VA, 段, 指令形态, e8 目标)。"""
    pat = (0x40090064).to_bytes(4, "little")
    hits, i = [], 0
    while True:
        j = data.find(pat, i)
        if j < 0:
            break
        hits.append(j)
        i = j + 1
    rows = []
    for h in hits:
        sec = None
        rva = None
        for n, v, sz, ro in secs:
            if ro <= h < ro + sz:
                sec, rva = n, v + (h - ro)
                break
        va = base + rva if rva is not None else None
        if sec != ".text":
            rows.append((va, sec, "data-ref", None, None))
            continue
        o = va2off(va)
        prev = data[o - 1]
        shape = None
        if prev == 0x68:
            shape = "push-imm32"
        elif prev in (0xB8, 0xB9, 0xBA, 0xBB, 0xBE, 0xBF):
            shape = "mov-r," + {0xB8: "eax", 0xB9: "ecx", 0xBA: "edx", 0xBB: "ebx", 0xBE: "esi", 0xBF: "edi"}[prev]
        elif data[o - 3:o - 1] == b"\xc7\x45":
            shape = "mov-[ebp+d8],imm32"
        elif data[o - 2:o - 1] == b"\x85":
            shape = "mov-[ebp+d32],imm32"
        else:
            shape = "other(" + data[o - 2:o].hex() + ")"
        tgt = None
        if shape in ("push-imm32",) or shape.startswith("mov-r,"):
            for k in range(o + 4, o + 24):
                if data[k] == 0xE8:
                    rel = struct.unpack("<i", data[k + 1:k + 5])[0]
                    cand = va + (k - o) + 5 + rel
                    if 0x6F001000 <= cand < 0x6F94E000:
                        tgt = cand
                    break
        rows.append((va, sec, shape, tgt, names.get(hex(tgt)) if tgt else None))
    return rows


def main():
    data, base, secs, va2off = pe()
    ck("game-sha", sha256(GAME) == GAME_SHA)

    corpus, subj = body_map(RAW_OLD + RAW_NEW)
    for f in RAW_OLD + RAW_NEW:
        ck("subject:" + f, subj.get(f) == GAME_SHA, str(subj.get(f))[:20])
    ck("corpus-nonempty", len(corpus) > 250, str(len(corpus)))

    screens = vt_line()
    ck("screens-24", len(screens) == 24, str(len(screens)))

    # ---- 每屏抽取 ----
    table = []
    total_regs = 0
    miss_all = {}
    for idx, name, cls, vtva, nslot in screens:
        o3 = va2off(vtva + 3 * 4)
        o55 = va2off(vtva + 55 * 4)
        s3 = int.from_bytes(data[o3:o3 + 4], "little")
        s55 = int.from_bytes(data[o55:o55 + 4], "little")
        b55 = corpus.get(hex(s55))
        b3 = corpus.get(hex(s3))
        ck("s55-body:%s" % name, b55 is not None and b55[1] == "ok", hex(s55))
        regs = []
        if b55:
            t = b55[0]
            regs = [(m.group(1), int(m.group(2), 0), hex(s55)) for m in reg_re.finditer(t)]
            for m2 in re.finditer(r"FUN_(6f0bf020|6f0ac5f0|6f0bf290)\(([^)]*)\)", t):
                regs.append(("<direct:%s>" % m2.group(1), m2.group(2).strip(), hex(s55)))
        cases = []
        if b3:
            cases = sorted({int(m.group(1), 0) for m in case_re.finditer(b3[0])})
        if name == "Title":
            ck("s3-body:%s-未投记录" % name, b3 is None, hex(s3))
        else:
            ck("s3-body:%s" % name, b3 is not None and b3[1] == "ok", hex(s3))
        evs = set()
        for cname, cval, _src in regs:
            if cname.startswith("<direct:"):
                mm = re.match(r"^(0x[0-9a-f]+|\d+)", cval)
                if mm:
                    evs.add(int(mm.group(1), 0))
            else:
                evs.add(cval)
        miss = sorted(e for e in evs if cases and e not in cases)
        if miss:
            miss_all[name] = miss
        total_regs += len(regs)
        table.append((idx, name, cls, hex(s3), hex(s55), regs, cases, evs, miss, b3 is not None))
    ck("regs-subset-cases", not miss_all, str(miss_all))
    ck("regs-total", total_regs >= 60, str(total_regs))

    # Title 槽55 = return 1 空壳（E-0064 纯代码屏复核）
    b = corpus.get("0x6f0a1960")
    ck("title-s55-stub", b is not None and "return 1;" in b[0] and "FUN_6f2922d0" not in b[0])

    # 助手家族体验：族成员体必须收敛到 FUN_6f0bf020 注册原语
    fam_needed = ["0x6f2922d0", "0x6f2c3590", "0x6f2c3680", "0x6f2c36c0", "0x6f2c3700",
                  "0x6f2c3740", "0x6f2c3780", "0x6f2c37c0", "0x6f2c3800", "0x6f2c3840",
                  "0x6f2c38c0", "0x6f2c3900", "0x6f2c3940"]
    fam_rows = []
    for a in fam_needed:
        bb = corpus.get(a)
        ck("helper-body:" + a, bb is not None and bb[1] == "ok")
        if bb:
            t = bb[0]
            has = [x for x in ("FUN_6f09ef40", "FUN_6f7c0920", "FUN_6f0bf020") if x in t]
            fam_rows.append((a, has))
            if a == "0x6f2c3590":
                ck("helper-shape:B:" + a, "FUN_6f09ef40" in has and "FUN_6f0bf020" in has and "FUN_6f7c0920" not in has)
            else:
                ck("helper-shape:A:" + a, len(has) == 3)

    # 直接原语体：类别键定案
    prim = {}
    for a in ("0x6f0bf020", "0x6f0ac5f0", "0x6f0bf290"):
        bb = corpus.get(a)
        ck("prim-body:" + a, bb is not None and bb[1] == "ok")
        if bb:
            keys = sorted(set(re.findall(r"0x[0-9a-f]{8}", bb[0])))
            prim[a] = (keys, "FUN_6f056e00" in bb[0], "+ 8))(" in bb[0].replace(" ", ""))
    ck("prim-bf020-key", prim.get("0x6f0bf020", ([],))[0] == ["0x40090064"], str(prim.get("0x6f0bf020")))
    ck("prim-ac5f0-key", prim.get("0x6f0ac5f0", ([],))[0] == ["0x400c0064"], str(prim.get("0x6f0ac5f0")))
    ck("prim-bf290-key", prim.get("0x6f0bf290", ([],))[0] == ["0x4009006b"], str(prim.get("0x6f0bf290")))

    # TeamSetup 子装载器：全局对象 10 对注册
    ts = corpus.get("0x6f29a860")
    ck("teamsetup-subloader", ts is not None and ts[1] == "ok")
    ts_pairs = re.findall(r"\(\*\*\(code \*\*\)\(\*piVar1 \+ 8\)\)\((0x[0-9a-f]+|\d+),(0x[0-9a-f]+|\d+)\)",
                          ts[0]) if ts else []
    ck("teamsetup-pairs-10", len(ts_pairs) == 10, str(len(ts_pairs)))
    ts_getter = corpus.get("0x6f2821e0")
    ck("ts-getter-global", ts_getter is not None and "DAT_6fbe4fe0" in ts_getter[0])

    # ---- 0x40090064 普查 ----
    names = {}
    for a, (t, _s) in sorted(corpus.items()):
        m = re.match(r".*?(FUN_[0-9a-f]+|Ordinal_\d+)", t, re.S)
        if m:
            names[a] = m.group(1)
    rows = classify_sites(data, va2off, secs, base, names)
    text_rows = [r for r in rows if r[1] == ".text"]
    data_rows = [r for r in rows if r[1] != ".text"]
    ck("sites-text-33", len(text_rows) == 33, str(len(text_rows)))
    ck("sites-data-2", len(data_rows) == 2, str(len(data_rows)))

    # 归属：e102a 的 resolve_containing_procedure 结果
    d_a = json.loads((RAW / RAW_NEW[0]).read_text(encoding="utf-8"))
    proc_of = {}
    for r in d_a["results"][1:]:
        inner = json.loads(r["result"]["content"][0]["text"])
        nr = inner["normalized_result"]
        proc_of[nr["query_address"]] = (nr["procedure"]["address"], nr["procedure"]["name"], nr["found"])
    ck("resolve-33", len(proc_of) == 33 and all(v[2] for v in proc_of.values()))
    uniq = sorted({v[0] for v in proc_of.values()})
    ck("resolve-uniq-30", len(uniq) == 30, str(len(uniq)))

    def mech(va, shape, tgt, tname, fname):
        # 机制归类（依据：e8 目标 + 形态 + 体内字面渲染）
        if fname in ("FUN_6f0bf020", "FUN_6f0bf3f0", "FUN_6f0bf4b0"):
            return "注册/注销原语体内(负路径 push→FUN_6f056e00)"
        if tname == "FUN_6f056e00":
            return "注销直接调用"
        if tname == "FUN_6f0bf020":
            return "注册原语调用(首参=键,语义未决)"
        if tname == "FUN_6f0566d0":
            return "观察者哈希查询"
        if shape.startswith("mov-r,ecx") and tname == "FUN_6f30fa20":
            return "注销链 thunk(→FUN_6f3130a0→FUN_6f056e00)"
        if (shape.startswith("mov-r,ecx") or shape.startswith("mov-r,edx")) and tname == "FUN_6f30eda0":
            return "注册链 thunk(→FUN_6f311ae0→[x+0x10]对象槽2)"
        return "体内字面/结构形态:" + shape

    # ---- fire 链 ----
    d_f = json.loads((RAW / RAW_NEW[5]).read_text(encoding="utf-8"))
    inner = json.loads(d_f["results"][0]["result"]["content"][0]["text"])
    callers300 = inner["normalized_result"]
    ck("fire-6f056300-zero-direct-caller", callers300 == [], str(callers300))
    bodies = {}
    items = json.loads(d_f["results"][1]["result"]["content"][0]["text"])["normalized_result"]["items"]
    for it in items:
        bodies[it["address"]] = it.get("pseudocode") or ""
    b300 = bodies.get("0x6f056300", "")
    b340 = bodies.get("0x6f056340", "")
    ck("fire-300-calls-340", "FUN_6f056340" in b300)
    ck("fire-300-refcount-guard", "in_ECX[2] != 0" in b300 and "in_ECX[1] = in_ECX[1] + 1" in b300)
    ck("fire-340-bucket", "in_ECX[1] - 1 & (uint)param_1" in b340.replace("*", "*") or
       ("(uint)*(ushort *)(in_ECX + 2)" in b340))
    ck("fire-340-payload", "param_2 + 8) = pppppuVar7[3]" in b340)
    ck("fire-340-slot3", "[3])(param_2)" in b340)
    d_e = json.loads((RAW / RAW_NEW[4]).read_text(encoding="utf-8"))
    callers340 = json.loads(d_e["results"][0]["result"]["content"][0]["text"])["normalized_result"]
    ck("fire-340-unique-caller", callers340 == ["0x6f056300"], str(callers340))

    # fire 下游双链
    d_d = json.loads((RAW / RAW_NEW[3]).read_text(encoding="utf-8"))
    for it in json.loads(d_d["results"][0]["result"]["content"][0]["text"])["normalized_result"]["items"]:
        if it["address"] == "0x6f3130a0":
            ck("chain-6f3130a0-unreg", "FUN_6f056e00" in (it.get("pseudocode") or ""))
        if it["address"] == "0x6f311ae0":
            ck("chain-6f311ae0-slot2", "+8))()" in (it.get("pseudocode") or "").replace(" ", ""))
        if it["address"] == "0x6f04efb0":
            ck("chain-04efb0-table", "FUN_6f158a30" in (it.get("pseudocode") or ""))

    # ---- 摘要 ----
    L = []
    L.append("E-0102 每屏事件号表 + 0x40090064 全库普查 + fire 链定案")
    L.append("探针: evidence/parsers/probe_e0102_eventtable.py（确定性，双跑同哈希）")
    L.append("目标: Game.dll sha256 %s" % GAME_SHA)
    L.append("raw: %d 在库档（E-0064/E-0070/E-0059/E-0101 复用 10 + 本刀新增 6）" % (len(RAW_OLD) + len(RAW_NEW)))
    for f in RAW_NEW:
        L.append("  新增 %s sha256 %s" % (f, sha256(RAW / f)))
    L.append("")
    L.append("== A. 24 屏槽3/槽55 活档值与体状态 ==")
    for idx, name, cls, s3, s55, regs, cases, evs, miss, _has3 in table:
        L.append("  %2d %-26s %-28s s3=%s s55=%s regs=%d cases=%d%s"
                 % (idx, name, cls, s3, s55, len(regs), len(cases),
                    (" MISS=" + str(miss)) if miss else ""))
    L.append("")
    L.append("== B. 每屏事件号表（槽55 FDF 通道注册对；direct=体内直接原语调用）==")
    for idx, name, cls, s3, s55, regs, cases, evs, miss, _has3 in table:
        if not regs:
            continue
        L.append("  [%2d] %s (s55=%s)" % (idx, name, s55))
        for cname, cval, _src in regs:
            L.append("      %-28s = %s" % (cname, cval))
    L.append("")
    L.append("== B2. 循环注册体（ScoreScreen s55=0x6f2bed30）==")
    b_ss = corpus["0x6f2bed30"][0]
    for m in re.finditer(r'Ordinal_578\(local_\d+,0x40,"(\w+)",', b_ss):
        L.append("  fmt: %s" % m.group(1))
    for m in re.finditer(r"FUN_(6f0bf020|6f0ac5f0|6f0bf290)\(([^)]*)\)", b_ss):
        L.append("  reg: FUN_%s(%s)  [%s通道]" % (m.group(1), m.group(2),
                 {"6f0bf020": "0x40090064", "6f0ac5f0": "0x400c0064", "6f0bf290": "0x4009006b"}[m.group(1)]))
    for m in re.finditer(r"\} while \((\w+) < (\d+)\)", b_ss):
        L.append("  loop bound: %s < %s" % (m.group(1), m.group(2)))
    L.append("")
    L.append("== B3. TeamSetup 子装载器（s55=0x6f2910c0 → FUN_6f29a860 → 全局对象 DAT_6fbe4fe0）==")
    L.append("  FUN_6f29a860 体内 vt+8 对（10 对，arg1=事件,arg2=序号,语义未决）:")
    for p in ts_pairs:
        L.append("      vt+8(%s,%s)" % p)
    L.append("")
    L.append("== C. 槽3 case 全集 ==")
    for idx, name, cls, s3, s55, regs, cases, evs, miss, has3 in table:
        tag = str(cases) if cases else ("（体在档,无switch case）" if has3 else "（体未投）")
        L.append("  [%2d] %-26s s3=%s cases=%s" % (idx, name, s3, tag))
    L.append("")
    L.append("== D. 注册助手家族（13 成员体验；全部收敛到 FUN_6f0bf020(事件,屏,1)）==")
    for a, has in fam_rows:
        L.append("  %s: %s" % (a, "+".join(x.replace("FUN_", "") for x in has)))
    L.append("  变体注记: 0x6f2c3590=查+注册无集加挂；0x6f2c3840=三参(名,事件,使能态)")
    L.append("")
    L.append("== D2. 注册原语与类别键家族 ==")
    for a, (keys, unreg, slot2) in sorted(prim.items()):
        L.append("  %s: 键=%s 注销分支=%s 槽2调用=%s" % (a, keys, unreg, slot2))
    L.append("  类别键家族: 0x40090064(控件标准,E-0101) 0x400c0064(0x6f0ac5f0,ScoreScreen列/10)")
    L.append("             0x4009006b(0x6f0bf290,TeamColorMenu) 0x400a00c8(0x6f0b29d0 内第二查)")
    L.append("             0x40060064/0x400500c8(Title ctor 对,E-0015 沿引)")
    L.append("")
    L.append("== E. 0x40090064 全库普查（立即数 33 .text + 2 .data；归属 30 函数）==")
    L.append("  -- .text 位点逐条（VA | 含函数 | 形态 | e8目标 | 机制）--")
    for va, sec, shape, tgt, tname in text_rows:
        pa, pn, _f = proc_of[hex(va)]
        L.append("  %-12s %-12s %-22s tgt=%-12s %-14s %s"
                 % (hex(va), pn, shape, hex(tgt) if tgt else "-",
                    (mech(hex(va), shape, tgt, tname, pn) if tgt else ""),
                    ""))
    for va, sec, shape, tgt, tname in data_rows:
        L.append("  %-12s %-6s data-ref%s" % (hex(va), sec, ("（FUN_6f0be3a0 写 DAT_6fb6642c）" if hex(va) == "0x6fb6642c" else "")))
    L.append("  -- 机制计数 --")
    mc = Counter()
    for va, sec, shape, tgt, tname in text_rows:
        _pa, pn, _f = proc_of[hex(va)]
        k = mech(hex(va), shape, tgt, tname, pn)
        mc[k.split("(")[0]] += 1
    for k, n in sorted(mc.items()):
        L.append("    %-40s x%d" % (k, n))
    L.append("")
    L.append("== F. fire 链定案（E-0101 未决①口径收口）==")
    L.append("  ① 0x40090064 普查=注册/注销/查询/配置面：无一处为 fire 触发点本身。")
    L.append("  ② fire 公共入口=CControl 槽4（vt+0x10）=FUN_6f056300：引用计数守卫")
    L.append("    （in_ECX[2] 门 + in_ECX[1] ++/-- + 归零虚调 vt[0]），零直接调用方=纯虚槽入口。")
    L.append("  ③ FUN_6f056300 → FUN_6f056340（唯一调用边）：桶走查（桶表+4、掩码字节、")
    L.append("    (掩码-1)&键 定桶）→ node[1]==键 命中 → 事件结构+8=node[3] 载荷 →")
    L.append("    node[2]->vt[3]（槽3）调用——E-0101 事实③体级复核。")
    L.append("  ④ 注销链 FUN_6f30fa20→FUN_6f3130a0→FUN_6f056e00；")
    L.append("    注册链 FUN_6f30eda0→FUN_6f311ae0→[x+0x10]对象槽2（键经 ecx 传参）。")
    L.append("  ⑤ 鼠标点击→激活→虚调槽4 的具体调用点=虚调用位（无直接调用方可枚举），")
    L.append("    沿 E-0101 未决⑥ 留下一刀（探针沿: FUN_6f149710 命中解析器/激活 FUN_6f09cfd0）。")
    L.append("")
    L.append("== G. 未决 ==")
    L.append("  ① FUN_6f0b26f0 等 3 处 FUN_6f0bf020(0x40090064,屏,1) 键首参形态语义未定案；")
    L.append("  ② Title 槽3（0x6f2d30c0）体未投（Title=纯代码屏，ctor 双事件对 E-0015 在案）；")
    L.append("  ③ TeamSetup vt+8(事件,序号) 对的目标对象 DAT_6fbe4fe0 槽2 语义未逐句；")
    L.append("  ④ BNChatroom 槽3 11 case 的非 FDF 通道来源未展开；")
    L.append("  ⑤ ScoreScreen 4Column/5Column 双循环的第二循环界逐句核对；")
    L.append("  ⑥ .data 位点 0x6fb68f1c 的读写方未归属。")
    L.append("")
    L.append("== 断言 %d/%d PASS ==" % (sum(1 for c in checks if c[0]), len(checks)))
    for ok, name, det in checks:
        if not ok:
            L.append("  FAIL %s (%s)" % (name, det))
    txt = "\n".join(L) + "\n"
    OUT.write_bytes(txt.encode("utf-8"))
    print("checks %d/%d" % (sum(1 for c in checks if c[0]), len(checks)))
    bad = [c for c in checks if not c[0]]
    for ok, name, det in bad:
        print("FAIL", name, det)
    print("out:", OUT, sha256(OUT)[:16])
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
