# -*- coding: utf-8 -*-
"""E-0231 收尾小批·机械复核探针（2026-11-15 取证班·w 轮）。

输入：evidence/raw/out-*e0231w-*.json。
断言面：五体定谳（env 表 getter/元素 dtor 双内嵌类/位提取真身/光矩阵变换/
光暂存 flush）。双跑同哈希循 E-0150。
"""
import json
import glob
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0231-tail-bodies.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231w-*.json"))):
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

    pc = bodies.get("0x6f04efb0", "")
    check("fW:env-getter", "FUN_6f158a30" in pc and "iVar1 + in_ECX * 4" in pc,
          "全局管理器 [mgr+slot*4] 表")
    pc = bodies.get("0x6f303fb0", "")
    check("fW:elem-dtor-gameresult", "6fb8c38c" in pc and "GAMERESULT" in pc, "+0x2fc 内嵌 Net::GAMERESULT")
    check("fW:elem-dtor-suspendplayer", "6fb8a938" in pc and "SUSPENDPLAYER" in pc,
          "+0x2e8 内嵌 Net::SUSPENDPLAYER")
    check("fW:elem-dtor-chain", "FUN_6f311d30" in pc and "FUN_6f303ea0" in pc
          and "FUN_6f304060" in pc, "尾段+基 dtor 链")
    pc = bodies.get("0x6f0ea2a0", "")
    check("fW:bit-extract", "1 << (param_1 & 0x1f) & ~in_EDX & in_ECX" in pc,
          "staged-set∧shadow-clear 位测试（eb3c0 双调=隐寄存器换位）")
    pc = bodies.get("0x6f1aa2b0", "")
    check("fW:light-matrix", pc.count("param_1[") >= 6 and "in_EDX[1]" in pc,
          "3×4 矩阵×向量（光位眼空间变换）")
    pc = bodies.get("0x6f0f0f30", "")
    check("fW:light-flush", "0x80000000" in pc and "param_1[6]" in pc,
          "光暂存 flush 助手（符号翻转三组）")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
