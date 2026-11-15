# -*- coding: utf-8 -*-
"""E-0231 定时器族身份班·机械复核探针（2026-11-16 取证班·x..y 轮）。

输入：evidence/raw/out-*e0231{x,y}-*.json 两份。
断言面：族身份首批四定谳——订阅原语=容器模板 vt 槽2 委派/四 walker=薄中继/
族4=平铺 id 位集分发器/源 refcount 包装。双跑同哈希循 E-0150。
"""
import json
import glob
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0231-family-identity.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231[x-y]*.json"))):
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
                for it in (items if isinstance(items, list) else []) or []:
                    if isinstance(it, dict) and it.get("status") == "ok":
                        bodies[it.get("address")] = it.get("pseudocode") or ""

    # 订阅原语=容器模板。
    pc = bodies.get("0x6f0437e0", "")
    check("fX:sub-default-src", "in_ECX[2]" in pc and "param_3[1] = param_3[1] + 1" in pc,
          "缺省源=this[2]（refcount++）")
    check("fX:sub-vt2-delegate", "(**(code **)(*in_ECX + 8))" in pc,
          "vt 槽2 委派订阅（5+1 实参）")
    check("fX:sub-refcount-wrap", "FUN_6f037ca0" in pc)

    # 四步驱动+walker 薄中继。
    pc = bodies.get("0x6f02efc0", "")
    check("fX:gate-38", "DAT_6fbb82bc + 0x38" in pc)
    check("fX:four-walkers", all(f"FUN_6f03{x}" in pc for x in
          ("25c0", "2600", "25e0", "2620")))
    relay = {"0x6f0325c0": "FUN_6f036e70", "0x6f032600": "FUN_6f036fb0",
             "0x6f0325e0": "FUN_6f036f10", "0x6f032620": "FUN_6f037050"}
    for a, tgt in relay.items():
        pc = bodies.get(a, "")
        check(f"Y:relay-{a[-4:]}", tgt in pc and len(pc.splitlines()) <= 10)

    # 族4=平铺 id 位集分发器。
    pc = bodies.get("0x6f0fa680", "")
    check("fY:f4-bitset-table", "in_ECX + 0x98" in pc and "in_ECX + 0xa8" in pc,
          "位掩码表+组数")
    check("fY:f4-flat-id", "local_8 << 5" in pc and "FUN_6f0fa7b0" in pc,
          "平铺 id=组×32+位")
    check("fY:f4-overflow-clear", "0x7fffffff <" in pc and "in_ECX + 0xb4) = 0" in pc,
          "溢出哨清")

    # 源 refcount 包装。
    pc = bodies.get("0x6f037ca0", "")
    check("fY:src-wrap-vt7", "+ 0x1c" in pc and "FUN_6f02fbf0" in pc,
          "vt 槽7 有效性查+refcount 交换")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
