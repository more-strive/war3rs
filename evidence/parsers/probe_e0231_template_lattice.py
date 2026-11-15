# -*- coding: utf-8 -*-
"""E-0231 队列构造原语模板格架班·机械复核探针（2026-11-16 取证班·ad2 轮）。

输入：evidence/raw/out-*e0231ad2-*.json。
断言面：CSiDispatch<T,long> 三实例（CPrRelation/CPrBehavior/CProximityMap）
+CPriorityQ<CSiRequest<T>*> 内嵌+队列双 vt 布局。双跑同哈希循 E-0150。
"""
import json
import glob
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0231-template-lattice.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231ad2-*.json"))):
        d = json.load(open(path, encoding="utf-8"))
        for r in d.get("results", []):
            res = r.get("result")
            if not isinstance(res, dict):
                continue
            for c in res.get("content", []):
                try:
                    j = json.loads(c["text"])
                except Exception:
                    continue
                dg = j.get("subject", {}).get("digest", {}).get("sha256", "")
                if dg:
                    check("digest", dg == DIGEST, dg[:16])
                nr = j.get("normalized_result")
                items = nr.get("items") if isinstance(nr, dict) else []
                for it in (items or []) if isinstance(items, list) else []:
                    if isinstance(it, dict) and it.get("status") == "ok":
                        bodies[it.get("address")] = it.get("pseudocode") or ""

    lattice = {
        "0x6f1033f0": ("CPrRelation", "FUN_6f102860", "FUN_6f032d80"),
        "0x6f103320": ("CPrBehavior", "FUN_6f102800", "FUN_6f032cf0"),
        "0x6f1034c0": ("CProximityMap", "FUN_6f1028c0", "FUN_6f032e10"),
    }
    for addr, (pr, walker, pop) in lattice.items():
        pc = bodies.get(addr, "")
        flat = pc.replace("\r", "").replace("\n", "")
        check(f"AD2:{addr[-4:]}-si-dispatch",
              f"NIpse::CSiDispatch<NIpse::{pr},long>::vftable" in pc.replace(" ", "").replace("\n", "")
              or f"CSiDispatch<NIpse::{pr}" in pc, f"CSiDispatch<{pr},long>")
        check(f"AD2:{addr[-4:]}-priority-q", "CPriorityQ" in pc and "CSiRequest" in pc,
              "内嵌优先队列 CSiRequest<T>*")
        check(f"AD2:{addr[-4:]}-pair-bodies", walker in pc and pop in pc, "族对步进体接线")
        check(f"AD2:{addr[-4:]}-alloc-24", "FUN_6f04d0a0(0x24,param_4)" in flat, "0x24 分配")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
