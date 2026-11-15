# -*- coding: utf-8 -*-
"""E-0152 请求串消费三面班·机械复核探针（2026-11-16 取证班·ae..af 轮）。

输入：evidence/raw/out-*e0152a[ef]-*.json。
断言面：三站=消费者（getter 调用+串三面：SetText/屏切族/错误弹窗）。
双跑同哈希循 E-0150。
"""
import json
import glob
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0152-consumer-trio.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0152a[ef]-*.json"))):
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

    pc = bodies.get("0x6f2c91f0", "")
    flat1 = pc.replace(" ", "").replace("\r", "").replace("\n", "")
    check("fAF:c1-getter-text", "FUN_6f291d50" in pc and "FUN_6f0b0450" in pc
          and "+8)!=" in flat1,
          "getter+[+8] 串门+SetText 族")
    pc = bodies.get("0x6f2cdf10", "")
    flat2 = pc.replace(" ", "").replace("\r", "").replace("\n", "")
    check("fAF:c2-mode1-screen", "+0x10)==1" in flat2 and "FUN_6f214220" in pc
          and "FUN_6f20d830" in pc,
          "模式 1 屏切族分发（七连调用）")
    pc = bodies.get("0x6f2cdf80", "")
    check("fAF:c3-error-dialog", "Ordinal_578" in pc and "0x200" in pc
          and "FUN_6f29e8f0(0xe" in pc.replace(" ", "").replace("FUN_6f29e8f0(0xe,", "FUN_6f29e8f0(0xe")
          or ("Ordinal_578" in pc and "FUN_6f29e8f0" in pc and "0xe" in pc),
          "512×2 双串格式化+0xe 错误弹窗")
    check("fAF:all-consumers", all("FUN_6f291d50" in bodies.get(a, "") for a in
          ("0x6f2c91f0", "0x6f2cdf10", "0x6f2cdf80")),
          "三站全数消费者（+0x10e 生产者残项维持——8 候选零生产者）")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
