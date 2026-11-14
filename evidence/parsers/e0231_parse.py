# e0231_parse.py v2 — E-0231 世界运行链摘要生成器（2026-11-14 取证班）
# v2：补 procedure_pseudo_code 形态收录（normalized_result 直为伪码串，键=call args.procedure）
# 输入：evidence/raw/ 下 e0231a..e0231h 八件 raw（subject 钉 Game.dll e04d1716…）
# 复用：e2219h（FUN_6f30ff00 体，E-0219 在库）、e0212i（FUN_6f1c5bb0 体，E-0212 在库）
# 输出：stdout = evidence/summaries/e0231-worldrun.txt 的「体清单」节（地址/长度/首行）
# 用法：python -I evidence/parsers/e0231_parse.py > out.txt（双跑同哈希即自洽）
import glob
import hashlib
import json
import os
import sys

RAW = os.path.join(os.path.dirname(__file__), "..", "raw")
E0231 = sorted(glob.glob(os.path.join(RAW, "out-*-e0231?-*.json")))
REUSE = [os.path.join(RAW, "out-20261112152312-e2219h-fill2-xzwk.json"),
         os.path.join(RAW, "out-20261112083545-e0212i-chainup-0a5k.json")]

want = set("""6f1cd100 6f1c3200 6f266ae0 6f3599f0 6f1bbf60 6f30f6e0 6f76f860 6f7e3200
6f2698b0 6f269860 6f1c3230 6f76e2d0 6f76e8d0 6f76e670 6f76f7c0 6f35c420
6f026190 6f02fcf0 6f0210a0 6f35a220 6f357ec0 6f3558e0 6f366e10 6f39d7b0
6f34ebd0 6f89d040 6f33a340 6f30d610 6f186d60 6f0308b0 6f1b8ab0 6f356480
6f1c1f20 6f2831b0 6f2847f0 6f632370 6f632260 6f76ee40 6f76eee0 6f68b6d0
6f2877b0 6f2877c0 6f1cd600 6f1cd500 6f1c2330 6f1c3360 6f05fca0 6f05fd10
6f05b080 6f05fc10 6f05fcd0 6f05ee90 6f05dce0 6f05de80 6f060500 6f155870
6f1552e0 6f155300 6f158940 6f1648a0 6f30d640 6f30e540 6f155850 6f155860""".split())
# 在库复用体（本 raw 集内直收；其余外档体=在库引用不重抽：
#   6f05f710/6f05fb10→e0176e/e0206reg3（E-0176/E-0206）；6f0603b0→e164b（E-0164）；
#   6f76e960→e0212g、6f2848d0→e0212j、6f1c60a0→e0212i、6f2856d0→p0-e0212-tail3（E-0212）；
#   6f30ade0→e0219d16-a、6f3098d0→e2219e（E-0219））
want |= {"6f30ff00", "6f1c5bb0"}

bodies = {}
for path in E0231 + REUSE:
    d = json.load(open(path, encoding="utf-8"))
    for res in d.get("results", []):
        r = res.get("result", {})
        cands = []
        for item in (r.get("content") or []):
            t = item.get("text") if isinstance(item, dict) else None
            if isinstance(t, str) and t.lstrip().startswith("{"):
                try:
                    cands.append(json.loads(t))
                except Exception:
                    pass
        if r.get("structuredContent"):
            cands.append(r["structuredContent"])
        # procedure_pseudo_code 形态：normalized_result（structuredContent 或 content text JSON 内）
        # 直为伪码文本，键取投递实参 procedure
        proc = res["call"].get("args", {}).get("procedure", "")
        nrt = None
        nr = r.get("structuredContent") or {}
        if isinstance(nr, dict) and isinstance(nr.get("normalized_result"), str):
            nrt = nr["normalized_result"]
        elif proc:
            for item in (r.get("content") or []):
                t = item.get("text") if isinstance(item, dict) else None
                if isinstance(t, str) and t.lstrip().startswith("{"):
                    try:
                        v = json.loads(t).get("normalized_result")
                        if isinstance(v, str):
                            nrt = v
                            break
                    except Exception:
                        pass
        if isinstance(nrt, str) and nrt.strip() and proc:
            key = proc.lower().replace("0x", "")
            if key in want and (key not in bodies or len(nrt) > len(bodies[key])):
                bodies[key] = nrt
        for j in cands:
            stack = [j]
            while stack:
                o = stack.pop()
                if isinstance(o, dict):
                    pc = o.get("pseudocode")
                    ent = o.get("address")
                    if isinstance(pc, str) and pc and isinstance(ent, str):
                        key = ent.lower().replace("0x", "")
                        if key in want and (key not in bodies or len(pc) > len(bodies[key])):
                            bodies[key] = pc
                    stack.extend(o.values())
                elif isinstance(o, list):
                    stack.extend(o)

lines = []
for k in sorted(want):
    pc = bodies.get(k)
    if pc is None:
        lines.append(f"{k} MISSING")
        continue
    first = next((ln.strip() for ln in pc.splitlines()
                  if ln.strip() and not ln.strip().startswith("/*") and "WARNING" not in ln), "")
    lines.append(f"{k} len={len(pc)} | {first[:88]}")

out = "\n".join(lines) + "\n"
sys.stdout.write(out)
sys.stderr.write(hashlib.sha256(out.encode()).hexdigest() + "\n")
