# -*- coding: utf-8 -*-
"""E-0231 Agile/Ipse 调度器身份班·机械复核探针（2026-11-16 取证班·aa..ab 轮）。

输入：evidence/raw/out-*e0231{aa,ab}-*.json。
断言面：调度器子系统身份=Agile/Ipse 引擎对象系统（三源文件/RTTI 锚）。
双跑同哈希循 E-0150。
"""
import json
import glob
import os
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0231-agile-sched.txt")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0231a[ab]-*.json"))):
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
                if j.get("operation") == "batch_decompile":
                    items = nr.get("items") if isinstance(nr, dict) else []
                    for it in (items or []) if isinstance(items, list) else []:
                        if isinstance(it, dict) and it.get("status") == "ok":
                            bodies[it.get("address")] = it.get("pseudocode") or ""
                elif j.get("operation") == "resolve_containing_procedure" and isinstance(nr, dict):
                    q = nr.get("query_address")
                    if q == "0x6f036d64" or q == "0x6f032581":
                        check(f"AA:{q[-4:]}-unproc", nr.get("found") is False,
                              "未定义区写站（asm 內联/冷体）")

    # 域槽 setter=Ipse thread 调度器。
    pc = bodies.get("0x6f0337f0", "")
    check("fAB:ipse-alloc", "Ordinal_401(0x978" in pc and "ipse_thread.h" in pc
          and "0x219" in pc, "0x978B+Ipse/ipse_thread.h@0x219 源锚")
    check("fAB:ipse-swap", "DAT_6fbc5fb0 = uVar2" in pc and "FUN_6f105930" in pc,
          "构造→换装→旧体释放")
    check("fAB:ipse-ctor", "FUN_6f103d60" in pc)

    # Agile 遍历（类型 RTTI 族）。
    pc = bodies.get("0x6f035f30", "")
    check("fAB:agile-types", "AGILE_TYPE_RELATIONSHIP" in pc
          and "AGILE_TYPE_DESCENDANTS" in pc and "AGILE_TYPE_DATA" in pc,
          "E-0215 agi+/lga+ agile 类层级同域")
    check("fAB:agile-ordinal", "Ordinal_40" in pc, "Ordinal 族面（4 处）")

    # Agile 管理器 ctor。
    pc = bodies.get("0x6f02fb10", "")
    check("fAB:mgr-ctor", 'Ordinal_401(0x8c,"Agile.cpp",0x5a' in pc, "0x8cB+Agile.cpp@0x5a")
    check("fAB:mgr-install", "DAT_6fbb82bc = FUN_6f02cf00" in pc, "mgr 槽装")
    check("fAB:agent-generator", "CAgentGenerator::vftable" in pc,
          "一次性生成器 vftable 直名")
    check("fAB:mgr-fields", "+ 4) = in_ECX" in pc.replace("(DAT_6fbb82bc + 4)", "+ 4")
          or "DAT_6fbb82bc + 4" in pc, "[mgr+4]=this")

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
