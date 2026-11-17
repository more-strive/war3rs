#!/usr/bin/env python3
# e0268 一轮提取器：从 e0268 a..e raw 中按函数地址提取伪码与 callers 摘要。
# 用法: python -I evidence/parsers/e0268-extract.py <raw.json> [地址过滤,逗号分隔]
# 版本: v1（2026-11-17，ev-groundpass-camera-e0268 窗）
import json
import sys

def main():
    path = sys.argv[1]
    want = set(sys.argv[2].split(",")) if len(sys.argv) > 2 else None
    with open(path, "r", encoding="utf-8") as fh:
        doc = json.load(fh)
    results = doc.get("results", [])
    for entry in results:
        call = entry.get("call", {})
        tool = call.get("tool", "?")
        texts = []
        for c in (entry.get("result", {}) or {}).get("content", []):
            t = c.get("text", "")
            if not t:
                continue
            try:
                texts.append(json.loads(t))
            except Exception:
                texts.append({"raw_text": t})
        for obj in texts:
            nr = obj.get("normalized_result") or obj
            if tool == "batch_decompile":
                for item in (nr.get("results") or nr.get("items") or []):
                    sel = item.get("selector") or item.get("address")
                    ok = item.get("status") or item.get("result")
                    if want and str(sel).lower() not in want:
                        continue
                    body = item.get("pseudocode") or item.get("pseudo_code") or ""
                    err = item.get("error") or item.get("failure")
                    print(f"===== batch {sel} status={ok} err={err}")
                    if body:
                        print(body[:200000])
                    else:
                        print("  (no pseudocode)")
            elif tool in ("procedure_assembly", "resolve_containing_procedure"):
                print(f"===== {tool} {call.get('args', {})}: {json.dumps(nr, ensure_ascii=False)[:20000]}")
            elif tool == "procedure_callers":
                if not isinstance(nr, dict):
                    print(f"===== callers (list) {call.get('args', {}).get('procedure')}: {json.dumps(nr, ensure_ascii=False)[:1500]}")
                    continue
                proc = nr.get("procedure") or call.get("args", {}).get("procedure")
                callers = nr.get("callers") or []
                print(f"===== callers {proc}: {[c.get('address') if isinstance(c, dict) else c for c in callers]}")
            elif tool == "xrefs":
                if not isinstance(nr, dict):
                    print(f"===== xrefs (list) {call.get('args', {}).get('address')}: {json.dumps(nr, ensure_ascii=False)[:1500]}")
                    continue
                addr = nr.get("address") or call.get("args", {}).get("address")
                refs = nr.get("references") or []
                print(f"===== xrefs {addr}: {refs if len(str(refs))<2000 else str(refs)[:2000]+'...'}")

if __name__ == "__main__":
    main()
