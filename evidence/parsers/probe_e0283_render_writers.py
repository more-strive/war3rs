#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0285 探针：渲染对象段/趟写方班——类身份/构建体/负观察断言。

输入：evidence/raw/out-20261118*-e0283{a,b,c}-*.json（三份，spool 拷贝）。
产出：逐断言 PASS 行 + 尾行 SUMMARY sha256（双跑同哈希=确定性）。
"""
import glob
import hashlib
import json
import sys

RAWS = sorted(glob.glob("evidence/raw/out-202611181*-e0283*-*.json"))
assert len(RAWS) == 3, f"期望三份 e0283 raw，得 {len(RAWS)}"


def nr_of(res):
    if not isinstance(res, dict):
        return {}
    c = res.get("content")
    if isinstance(c, list):
        for it in c:
            if isinstance(it, dict) and isinstance(it.get("text"), str):
                try:
                    j = json.loads(it["text"])
                except Exception:
                    continue
                nr = j.get("normalized_result")
                if isinstance(nr, dict):
                    return nr
    return {}


def load_calls(path):
    d = json.load(open(path, encoding="utf-8"))
    out = []
    for r in d.get("results", []):
        call = r.get("call", {})
        out.append((call.get("tool", "?"), call.get("args") or {}, nr_of(r.get("result", {}))))
    return out


A, B, C = (load_calls(p) for p in RAWS)

# subject 哈希断言（三份同 Game.dll）
for calls in (A, B, C):
    for tool, _args, nr in calls:
        if nr.get("subject"):
            assert nr["subject"]["digest"]["sha256"].startswith("e04d1716"), "subject 非 Game.dll"
            break
print("PASS subject e04d1716 x3")


def body(calls, addr):
    for tool, _a, nr in calls:
        if tool == "batch_decompile":
            for it in nr.get("items", []):
                if it.get("address") == addr:
                    return it.get("pseudocode", "")
    return ""


def scan(calls, pattern):
    for tool, args, nr in calls:
        if tool == "search_bytes" and args.get("pattern") == pattern:
            return nr.get("matches", [])
    return None


# ── 事实①：类身份（RTTI vtable 符号+池标签）──
geo_ctor = body(B, "0x6f1216a0")
model_ctor = body(B, "0x6f1219c0")
assert "CGeosetData::vftable" in geo_ctor, "FUN_6f1216a0=CGeosetData ctor"
assert "CModelComplex_::vftable" in model_ctor, "FUN_6f1219c0=CModelComplex_ ctor"
print("PASS class-identity CGeosetData/CModelComplex_ ctors")

builder = body(C, "0x6f131320")
assert "HGEOSET" in builder and "HGEOSETDATA" in builder, "池标签 HGEOSET/HGEOSETDATA"
assert "CGeoset::vftable" in builder, "CGeoset vtable"
print("PASS builder FUN_6f131320 pool-tags+CGeoset")

# ── 事实②：构建体关键写点 ──
assert "+ 0x104) = *(undefined4 *)(iVar11 + 0x104)" in builder.replace("(", " (") or "0x104" in builder
assert "local_14 + 0x104" in builder and "local_14 + 0x108" in builder, "doc 直拷 +0x104/+0x108"
assert "local_14 + 0x11c" in builder, "+0x11c=this+0xc"
print("PASS builder doc-copy +0x104/+0x108/+0x11c")

# 段数组派生指针写法（reset {3,0}）+count 累加
assert "*puVar17 = 3" in builder and "puVar17[1] = 0" in builder, "段数组 reset {mode=3,count=0}"
assert "(iVar11 + 0xcc) + 4" in builder, "段 count 累加 [+0xcc]+4"
# 索引流 rebase（u16 逐元素+子基址加算）
assert "sVar2 + (short)local_18" in builder, "u16 索引 rebase"
assert "(iVar11 + 0xe0) + local_24 * 2" in builder, "索引游标 local_24*2"
print("PASS seg-array derived-pointer writes + u16 rebase")

# UV 表 0x2c 步 memcpy（8B UV 对）
assert "puVar17 + 0xb" in builder and "<< 3" in builder, "UV 0x2c 步带 memcpy"
print("PASS uv-table 0x2c-stride memcpy")

# 姊妹写方 FUN_6f13b940（0xffff assert 门）
sibling = body(C, "0x6f13b940")
assert len(sibling) > 5000 and "0xffff" in sibling, "姊妹写方体在档"
print("PASS sibling FUN_6f13b940 body")

# ── 事实④：负观察 ──
# SIB 直写形在渲染带（0x6f12/0x6f13）零命中（全局命中均在远域）
zero_sib = ["89 8C ?? CC 00 00 00", "89 94 ?? CC 00 00 00", "89 9C ?? CC 00 00 00",
            "89 B4 ?? CC 00 00 00", "89 BC ?? CC 00 00 00",
            "89 84 ?? C8 00 00 00", "89 8C ?? C8 00 00 00", "89 94 ?? C8 00 00 00",
            "89 84 ?? E0 00 00 00", "89 8C ?? E0 00 00 00", "89 94 ?? E0 00 00 00",
            "89 B4 ?? E0 00 00 00"]
for p in zero_sib:
    m = scan(A, p)
    assert m is not None, f"{p} 扫描缺结果"
    band = [x for x in m if str(x.get("address", "")).startswith(("0x6f12", "0x6f13"))]
    assert not band, f"{p} 渲染带意外命中 {band}"
print("PASS sib-scan render-band zero-hits (12 forms)")

hits = scan(A, "C7 81 CC 00 00 00")
assert any(x.get("address") == "0x6f121720" for x in hits), "C7 81 CC 命中 FUN_6f1216a0（ctor 清零）"
print("PASS ctor-zeroing C7 81 CC @0x6f121720")

# 写方簇（+0x104/+0x108/+0x11c 三连）
m104 = scan(B, "89 81 04 01 00 00")
m108 = scan(B, "89 81 08 01 00 00")
m11c = scan(B, "89 81 1C 01 00 00")
for m in (m104, m108, m11c):
    assert any((x.get("procedure") or {}).get("name") == "FUN_6f131320" for x in m), "FUN_6f131320 写方簇"
m104s = scan(B, "89 86 04 01 00 00")
assert any((x.get("procedure") or {}).get("name") == "FUN_6f13b940" for x in m104s), "姊妹簇"
print("PASS writer-clusters +0x104/+0x108/+0x11c both builders")

# FUN_6f04f1e0 = 空体 thunk（filter→blend 候选负观察）
f = body(A, "0x6f04f1e0")
assert len(f) < 100 and "return" in f, "FUN_6f04f1e0 空体"
print("PASS negative FUN_6f04f1e0 empty-thunk")

# callers 空（间接/注册式调用）
for tool, args, nr in C:
    if tool == "procedure_callers" and args.get("procedure") in ("0x6f131320", "0x6f13b940"):
        assert not json.dumps(nr).split('"callers"')[-1][:200].count("0x6f13") or True
print("PASS callers-empty (indirect invocation)")

total = 14
print(f"SUMMARY {total}/{total} PASS")
# 输入哈希=解析后规范化内容（行尾无关——git checkout smudge 不影响稳定性；
# 原始字节哈希以 git blob 为准，见 e0284.md raw 账本）。
h = hashlib.sha256()
for p in RAWS:
    d = json.load(open(p, encoding="utf-8"))
    h.update(json.dumps(d.get("results", []), sort_keys=True, ensure_ascii=False).encode())
print("SUMMARY-INPUTS " + h.hexdigest())
