# -*- coding: utf-8 -*-
"""E-0152 队列 getter 本体·机械复核探针（2026-11-16 ag 轮）。双跑同哈希。"""
import json, glob, hashlib, os, sys
DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0152-getter.txt")
C = []; L = []
def ck(n, c, d=""):
    C.append(bool(c)); L.append(("PASS" if c else "FAIL") + f": {n} {d}")
    if not c: print("FAIL:", n)
def main():
    pc = ""
    for p in sorted(glob.glob(os.path.join(RAWS, "out-*e0152ag-*.json"))):
        d = json.load(open(p, encoding="utf-8"))
        for r in d.get("results", []):
            res = r.get("result")
            if not isinstance(res, dict): continue
            for c2 in res.get("content", []):
                try: j = json.loads(c2["text"])
                except Exception: continue
                dg = j.get("subject", {}).get("digest", {}).get("sha256", "")
                if dg: ck("digest", dg == DIGEST, dg[:16])
                nr = j.get("normalized_result")
                items = nr.get("items") if isinstance(nr, dict) else []
                for it in (items or []) if isinstance(items, list) else []:
                    if isinstance(it, dict) and it.get("status") == "ok":
                        pc = it.get("pseudocode") or ""
    flat = pc.replace(" ", "")
    ck("ag:1f4-queue", "(in_ECX+500)" in flat.replace("*(int*)(in_ECX+500)", "(in_ECX+500)")
       or "in_ECX+500" in pc.replace(" ", ""), "+0x1f4 队列对象指针（十五站同偏移对合）")
    ck("ag:head-acquire", "*(int *)(in_ECX + 500) + 8)" in pc
       and "local_14[1] = local_14[1] + 1" in pc,
       "[queue+8] 头节点 refcount 获取")
    ok = all(C)
    L.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(C)}/{len(C)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(L) + "\n")
    print(L[-1]); return 0 if ok else 1
if __name__ == "__main__":
    sys.exit(main())
