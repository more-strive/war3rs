# -*- coding: utf-8 -*-
"""E-0234 状态域三中继体班·机械复核探针（2026-11-15 取证班·u 轮）。

输入：evidence/raw/out-*e0234u-*.json。
断言面：三定谳——ea2d0=NoFog 偏好读取体（与 efd0 同构）/ea4d0=glDepthMask
+影子 0x574/eb3c0=位差异比较原语（ea2a0 双取位）。双跑同哈希循 E-0150。
"""
import json
import glob
import hashlib
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0234-relays.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0234u-*.json"))):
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
                for it in (j.get("normalized_result") or {}).get("items", []) or []:
                    if it.get("status") == "ok":
                        bodies[it.get("address")] = it.get("pseudocode") or ""

    pc = bodies.get("0x6f0ea2d0", "")
    check("fR:ea2d0-nofog-twin",
          'Ordinal_423("Warcraft III","Gfx NoFog",0,&DAT_6fbc5ddc)' in pc
          and "DAT_6fbc5dd8 = 1" in pc,
          "与 efd0 同构（一次性旗 6fbc5dd8/值 6fbc5ddc）")
    pc = bodies.get("0x6f0ea4d0", "")
    check("fR:ea4d0-depthmask", "glDepthMask(param_1)" in pc and "0x574" in pc,
          "位3 真身=DepthMask+影子 [+0x574]")
    check("fR:ea4d0-returns-prev", "return iVar1" in pc, "返先前影子值")
    pc = bodies.get("0x6f0eb3c0", "")
    check("fR:eb3c0-bit-cmp", "FUN_6f0ea2a0" in pc and pc.count("FUN_6f0ea2a0") == 2
          and "!= iVar2" in pc,
          "ea2a0 双取位（隐寄存器换字：一次暂存/一次影备——Ghidra 隐参损失注记）")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
