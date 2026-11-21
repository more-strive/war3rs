# probe_e0301_render4.py -- parse E-0301 Job A raw (four render-step bodies)
# Deterministic: per-body verdict + anchors; exit 1 on any missing body.
# run: python -I probe_e0301_render4.py <raw.json>
import hashlib
import json
import sys

RAW = sys.argv[1] if len(sys.argv) > 1 else (
    "../raw/out-20261120130242-e0301a-render4-b1b7.json"
)

STEPS = ["0x6f137540", "0x6f1374c0", "0x6f137790", "0x6f137460"]

with open(RAW, "rb") as f:
    blob = f.read()
doc = json.loads(blob)
print(f"file_sha256={hashlib.sha256(blob).hexdigest()}")

pseudo = {}
callees = {}
info = {}
ops = {}
for i, r in enumerate(doc.get("results", [])):
    res = r.get("result", {})
    if res.get("isError"):
        ops[f"call{i}"] = "ERROR"
        continue
    for c in res.get("content", []):
        try:
            j = json.loads(c.get("text", ""))
        except Exception:
            continue
        op = j.get("operation")
        proc = (j.get("parameters") or {}).get("procedure", "?")
        nr = j.get("normalized_result")
        ops[f"call{i}"] = f"{op}:{proc}"
        if op == "procedure_pseudo_code" and isinstance(nr, str):
            pseudo[proc.lower()] = nr
        elif op == "procedure_callees" and isinstance(nr, list):
            callees[proc.lower()] = nr
        elif op == "procedure_info" and isinstance(nr, dict):
            info[proc.lower()] = nr

print(f"results={len(doc.get('results', []))} ops={len(ops)}")
fails = 0
for addr in STEPS:
    k = addr.lower()
    body = pseudo.get(k)
    cl = callees.get(k)
    inf = info.get(k)
    if not body:
        print(f"step {addr}: MISSING-PSEUDO")
        fails += 1
        continue
    lines = body.count("\r\n") + 1
    print(f"step {addr}: OK lines={lines} chars={len(body)}")
    if inf:
        keep = {kk: vv for kk, vv in inf.items() if not isinstance(vv, (dict, list))}
        print(f"    info={keep}")
    if cl:
        print(f"    callees={cl}")
    for pat in ("glBind", "glColor", "glEnable", "glDisable", "Texture", "texture",
                "Color", "Material", "material", "Light", "light", "memcpy",
                "0x104", "0x108", "0x11c", "0x2c", "0xb0"):
        n = body.count(pat)
        if n:
            print(f"    anchor {pat!r} x{n}")

sys.exit(1 if fails else 0)
