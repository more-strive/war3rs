# -*- coding: utf-8 -*-
"""E-0231 Ipse ctor 族名班·机械复核探针（2026-11-16 取证班·ac 轮）。

输入：evidence/raw/out-*e0231ac-*.json。
断言面：五具名分派队列（族 1-4 身份终局）+NIpse/NTempest 命名空间族。
双跑同哈希循 E-0150。
"""
import json
import glob
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0231-family-names.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    pc = ""
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231ac-*.json"))):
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
                        pc = it.get("pseudocode") or ""

    # 五具名队列（族 1-4+PrMaps 优化器）。
    check("fAC:q1-relation", '"Ipse/Relation Dispatch/Queue"' in pc
          and '"Ipse/Relation Dispatch/Signals"' in pc, "族1=Relation Dispatch")
    check("fAC:q2-relation-l", '"Ipse/Relation Dispatch/Queue (l)"' in pc, "族2=Relation (l)")
    check("fAC:q3-behavior", '"Ipse/Behavior Dispatch/Queue"' in pc, "族3=Behavior Dispatch")
    check("fAC:q4-behavior-l", '"Ipse/Behavior Dispatch/Queue (l)"' in pc,
          "族4=Behavior (l)——与 24 位句柄实体通知身份互证")
    check("fAC:q5-prmaps", '"Ipse/PrMaps Optimizer/Queue"' in pc, "第五=PrMaps 优化器（独立）")
    check("fAC:queue-ctor-pair", "FUN_6f1033f0" in pc and "FUN_6f103320" in pc
          and "FUN_6f1034c0" in pc, "三构造原语分族")
    check("fAC:static-base", "&DAT_6fbb8268" in pc, "队列上下文基（静态）")

    # NIpse/NTempest 命名空间族。
    for nm in ("NIpse::CPoQuery::vftable", "NIpse::CRlAgentDef::vftable",
               "NIpse::CPrClusterGroup::vftable",
               "NTempest::CLinkedList<NIpse::CRlAgent>::vftable",
               "NTempest::CLinkedList<NIpse::CRlAgentDef>::vftable"):
        check(f"fAC:{nm.split(':')[1][:10]}", nm in pc, nm[:40])

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
