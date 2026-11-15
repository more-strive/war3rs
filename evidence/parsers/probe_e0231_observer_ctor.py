# -*- coding: utf-8 -*-
"""E-0231 中间跳安装站班·机械复核探针（2026-11-15 取证班·o..r 轮）。

输入：evidence/raw/out-*e0231{o,p,q,r}-*.json 四份。
断言面：CNetObserver 构造/析构全图谱四定谳——
  1 vt=0x6f987010 恰两引用站（ctor/dtor）
  2 ctor 6f3020b0：桶域（+0x30=0x40 计数/+0x34 eh_vector 64 元）
  3 dtor 6f303ea0：CallbackObserver RTTI 串+64 桶逐行释放环
  4 全构造 6f302160：唯一 caller 链+零 Ghidra caller+全字段清单
    **无 +0xc/+0x18 成员写**（§8 勘正读法修正：域归 CNetData 行）
双跑同哈希纪律循 E-0150。
"""
import json
import glob
import hashlib
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0231-observer-ctor.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    calls = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231[o-r]*.json"))):
        tag = os.path.basename(path).split("-")[2]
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
                    check(f"{tag}:digest", dg == DIGEST, dg[:16])
                calls[(tag, j.get("operation"))] = j.get("normalized_result")

    # 1 vt 两引用站。
    xr = calls.get(("e0231o", "xrefs"))
    check("f1:vt-two-refs", xr == ["0x6f3020de", "0x6f303ecd"], str(xr))
    nm = calls.get(("e0231o", "address_name"))
    check("f1:vt-name", nm == "CNetObserver::vftable", str(nm))

    # 2/3/4 体。
    bodies = {}
    for tag in ("e0231q", "e0231r"):
        nr = calls.get((tag, "batch_decompile"))
        if isinstance(nr, dict):
            for it in nr.get("items", []):
                if it.get("status") == "ok":
                    bodies[it.get("address")] = it.get("pseudocode") or ""
    pc = bodies.get("0x6f3020b0", "")
    check("f2:ctor-vt-store", "*in_ECX = CNetObserver::vftable" in pc)
    check("f2:ctor-bucket-count", "in_ECX[0xc] = 0x40" in pc, "+0x30=64 桶（§8 对合）")
    check("f2:ctor-bucket-array", "FUN_6f771ab4(in_ECX + 0xd,4,0x40" in pc, "+0x34 桶数组 eh_vector")
    pc = bodies.get("0x6f303ea0", "")
    check("f3:dtor-rtti", "6fb8c2fc" in pc and "CallbackObserver" in pc)
    check("f3:dtor-64-loop", "iVar4 = 0x40" in pc and "FUN_6f04d1f0" in pc)
    pc = bodies.get("0x6f302160", "")
    check("f4:full-ctor-chain", "FUN_6f3020b0" in pc and "0x134" in pc and "0x300" in pc)
    check("f4:no-0xc-0x18-writes", "+ 0xc)" not in pc.replace("+ 0xcc", "") and
          "+ 0x18)" not in pc, "全构造无 +0xc/+0x18 成员写（勘正证据）")
    # backward：6f302160 零 caller。
    nr = calls.get(("e0231r", "get_call_graph"))
    check("f4:full-ctor-zero-callers",
          isinstance(nr, dict) and nr["graph"]["0"][0].get("calls") == [],
          "间接构造（零桥扫描候选）")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
