import json, sys

d = json.load(open(sys.argv[1], encoding="utf-8"))
limit = int(sys.argv[2]) if len(sys.argv) > 2 else 6000
for r in d.get("results", []):
    call = r.get("call") or {}
    res = r.get("result") or {}
    sc = res.get("structuredContent") or {}
    nr = sc.get("normalized_result")
    print("=== %s %s" % (call.get("tool"), json.dumps(call.get("args"), ensure_ascii=False)))
    if nr is None:
        txt = "\n".join(c.get("text", "") for c in res.get("content", []))
        print(txt[:limit])
    else:
        print(json.dumps(nr, ensure_ascii=False, indent=1)[:limit])
    print()
