# -*- coding: utf-8 -*-
"""E-0231 CNetData 记录分配宿主班·机械复核探针（2026-11-15 取证班·v 轮）。

输入：evidence/raw/out-*e0231v-*.json。
断言面：记录分配链终谳——per-slot 惰性 getter 6f2ff190（0x23c8+Data.h
源路径断言+[env+0x10][slot*4] 写）/槽 8 构建 6f30fb20（caller=boot 主运行
段尾 6f30e540）。双跑同哈希循 E-0150。
"""
import json
import glob
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0231-record-alloc.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    graphs = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231v-*.json"))):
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
                if j.get("operation") == "batch_decompile" and isinstance(nr, dict):
                    for it in nr.get("items", []):
                        if it.get("status") == "ok":
                            bodies[it.get("address")] = it.get("pseudocode") or ""
                elif j.get("operation") == "get_call_graph" and isinstance(nr, dict):
                    graphs[j["parameters"]["address"]] = nr["graph"]["0"][0].get("calls")

    pc = bodies.get("0x6f2ff190", "")
    check("fV:190-alloc-23c8-datah", "Ordinal_401(0x23c8" in pc and "Data.h" in pc
          and "0x74,0)" in pc.replace(" ", ""),
          "尺寸 0x23c8+Data.h 源路径/行 0x74 断言串")
    check("fV:190-slot-store", "(iVar1 + 0x10) + in_ECX * 4" in pc,
          "[env+0x10][slot*4]=记录（am..an 对合）")
    check("fV:190-ctor-call", "FUN_6f3011e0" in pc, "失败零记录/成功就地构造")
    check("fV:190-zero-callers", graphs.get("0x6f2ff190") == [],
          "经 36B thunk 间接（am..an 解码形）")

    pc = bodies.get("0x6f30fb20", "")
    check("fV:fb20-alloc-23c8", "Ordinal_401(0x23c8" in pc and "Data.h" in pc)
    check("fV:fb20-slot8-store", "*(int *)(iVar1 + 0x10) + 8" in pc,
          "槽 8 固定位（=本机槽 override 键族 [8,3,1,0]）")
    flat = pc.replace(" ", "").replace("\r", "").replace("\n", "")
    check("fV:fb20-null-on-fail", "+8)=0;" in flat, "分配失败槽位置零")
    check("fV:fb20-caller-boot", graphs.get("0x6f30fb20") == ["0x6f30e540"],
          "caller=boot 主运行段尾（E-0219 对合）")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
