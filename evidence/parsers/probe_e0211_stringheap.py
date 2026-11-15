# -*- coding: utf-8 -*-
"""E-0211 增补R 串堆族探针（probe_e0211_stringheap.py）v1

输入：evidence/raw/out-20261115114229-e0211r-string-heap-dzw1.json（六体）
+ 在库 e0211n-a（FUN_6f050660 ctor/6f050d30 拼接驱动）与 hudbd-a（6f051310 拷贝）。
输出：evidence/summaries/e0211r-stringheap.txt（确定性，双跑同哈希）。
断言：拼接核栈缓冲常量/intern 查建对/节点布局（cstr@+0x1c·refcount@+4）/
引用赋值与释放序/CStringManager 单例与 PDB 锚——失败即非零退出。
控制台打印一律 ASCII（GBK 纪律）。
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW_R = os.path.normpath(os.path.join(HERE, "..", "raw", "out-20261115114229-e0211r-string-heap-dzw1.json"))
RAW_N = os.path.normpath(os.path.join(HERE, "..", "raw", "out-20261114115210-e0211n-a-binops-5yiu.json"))
SUMM = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0211r-stringheap.txt"))
SUBJECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

PASS = []
FAIL = []


def check(name, cond):
    (PASS if cond else FAIL).append(name)


def load_bodies(path, wanted):
    """单发按 args.procedure、批式按 items[].address 提取伪码；空白折叠。"""
    d = json.load(open(path, encoding="utf-8"))
    bodies = {}
    for r in d["results"]:
        a = (r.get("call") or {}).get("args") or {}
        try:
            j = json.loads(r["result"]["content"][0]["text"])
        except Exception:
            continue
        nr = j.get("normalized_result")
        if isinstance(nr, str):
            # 单发 procedure_pseudo_code：normalized_result 即伪码串。
            key = a.get("procedure")
            if key in wanted and len(nr) > len(bodies.get(key, "")):
                bodies[key] = nr
            continue
        if not isinstance(nr, dict):
            continue
        for it in nr.get("items", []):
            key = it.get("address") or a.get("procedure")
            if key in wanted:
                pc = it.get("pseudocode") or ""
                if len(pc) > len(bodies.get(key, "")):
                    bodies[key] = pc
    return {k: " ".join(v.replace("\r\n", "\n").split()) for k, v in bodies.items()}


def main():
    r6 = load_bodies(RAW_R, {"0x6f051130", "0x6f0510b0", "0x6f0516f0",
                             "0x6f0512e0", "0x6f050a40", "0x6f051620"})
    n2 = load_bodies(RAW_N, {"0x6f050660", "0x6f050d30"})
    check("r-batch six bodies present", len(r6) == 6)
    check("n-batch ctor+driver present", len(n2) == 2)

    cc = r6.get("0x6f051130", "")
    check("concat stack buffer 0x1001 (4100B local)",
          "local_1018 [4100]" in cc and "0x1001" in cc)
    check("concat first copy bounded (Ordinal_501 0x1001)",
          "Ordinal_501(local_1018,param_2,0x1001" in cc)
    check("concat append unbounded (Ordinal_503 0x7fffffff)",
          "Ordinal_503(local_1018,param_3,0x7fffffff" in cc)
    check("concat result interned via copy 6f051310",
          "FUN_6f051310(local_1018)" in cc)
    check("concat temp is RCString", "RCString::vftable" in cc)

    intern = r6.get("0x6f0510b0", "")
    check("intern null -> empty singleton vtable 6fb5984c",
          "PTR_vftable_6fb5984c" in intern)
    check("intern lookup 6f052100 / create 6f051f70",
          "FUN_6f052100" in intern and "FUN_6f051f70" in intern)

    acc = r6.get("0x6f0516f0", "")
    check("accessor = node+0x1c cstr (this+8 node)",
          "+ 8) != 0" in acc and "+ 0x1c" in acc)

    assign = r6.get("0x6f0512e0", "")
    check("ref-assign: src node refcount@+4 increment +1",
          "(param_1 + 8) != 0" in assign and "8) + 4" in assign
          and "*piVar1 = *piVar1 + 1" in assign)
    check("ref-assign: release old via node vt+8 then take src",
          "(**(code **)(**(int **)(in_ECX + 8) + 8))()" in assign)

    rel = r6.get("0x6f050a40", "")
    check("release: RCString vftable -> 6f0515a0 -> node vt+8 -> TRefCnt",
          "FUN_6f0515a0" in rel and "TRefCnt::vftable" in rel)

    mgr = r6.get("0x6f051620", "")
    check("CStringManager singleton DAT_6fbb8748 lazy ctor",
          "DAT_6fbb8748" in mgr and "CStringManager::vftable" in mgr)
    check("PDB anchor RCString.cpp@0x22 size 0x28",
          '"RCString.cpp"' in mgr and "0x22" in mgr and "0x28" in mgr)

    drv = n2.get("0x6f050d30", "")
    check("driver null-lhs -> copy rhs (6f051310)",
          "FUN_6f051310(iVar2)" in drv)
    check("driver both-nonnull -> 6f051130 concat",
          "FUN_6f051130(local_1c,iVar1,iVar2)" in drv)
    check("driver assigns result via 6f0512e0",
          "FUN_6f0512e0(uVar3)" in drv)

    ctor = n2.get("0x6f050660", "")
    check("ctor: vftable + null node + assign",
          "RCString::vftable" in ctor and "in_ECX[2] = 0" in ctor)

    L = []
    A = L.append
    A("E-0211 R string-heap family (probe v1, double-run deterministic)")
    A("subject sha256=%s" % SUBJECT_SHA)
    A("")
    A("RCString model: wrapper {vftable, node@+8}; node {refcount@+4, ..., cstr@+0x1c}")
    A("concat 6f050d30: lhs-null -> copy rhs; rhs-null -> no-op (keep lhs);")
    A("  both -> 6f051130: 4100B stack buf (copy cap 0x1001 + UNBOUNDED append,")
    A("  engine relies on short strings - UB beyond 4100, product must not replicate)")
    A("  -> intern via 6f051310 copy (intern add 6f0510b0: hash 6f052100 / create 6f051f70)")
    A("intern table == literal string table (FUN_6f7eda90 id*0x10 + base, same table)")
    A("empty singleton: node==0 / PTR_vftable_6fb5984c; accessor returns 0")
    A("manager: CStringManager singleton DAT_6fbb8748, 0x28B, RCString.cpp@0x22 (PDB)")
    A("remaining bodies (not taken): 6f0515a0 decrement, 6f052100 hash, 6f051f70 create,")
    A("  6f0504f0 manager ctor - internals not observable via VM semantics")
    A("")
    A("asserts: PASS %d / FAIL %d" % (len(PASS), len(FAIL)))
    if FAIL:
        A("FAILED:")
        for f in FAIL:
            A("  - %s" % f)
    text_out = "\n".join(L) + "\n"
    open(SUMM, "w", encoding="utf-8", newline="\n").write(text_out)
    print("PASS %d FAIL %d sha256=%s" % (
        len(PASS), len(FAIL), hashlib.sha256(text_out.encode("utf-8")).hexdigest()))
    return 1 if FAIL else 0


if __name__ == "__main__":
    sys.exit(main())
