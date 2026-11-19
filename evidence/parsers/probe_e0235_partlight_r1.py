# -*- coding: utf-8 -*-
"""w40 R1 批判读探针：e235bb/bc/bd 三 raw 的 normalized_result 关键字段提取。

零桥（只读 spool 复制进 raw 的 JSON）；双跑须同 sha256。
用法：python -I probe_e0235_partlight_r1.py <raw.json>...
"""
import hashlib
import json
import sys


def die(msg):
    sys.stderr.write("FAIL: %s\n" % msg)
    raise SystemExit(1)


def load(path):
    with open(path, "rb") as fh:
        data = fh.read()
    obj = json.loads(data.decode("utf-8"))
    return obj, hashlib.sha256(data).hexdigest()


def results_of(doc):
    # rea-job.mjs 输出：顶层 results[]（每调用一项）或 content[].text JSON。
    if isinstance(doc, list):
        return doc
    if "results" in doc and isinstance(doc["results"], list):
        return doc["results"]
    if "content" in doc and isinstance(doc["content"], list):
        out = []
        for item in doc["content"]:
            if isinstance(item, dict) and "text" in item:
                try:
                    out.append(json.loads(item["text"]))
                except (ValueError, TypeError):
                    out.append({"unparsed_text": str(item["text"])[:200]})
        return out
    die("unknown result envelope: keys=%r" % (sorted(doc.keys()) if isinstance(doc, dict) else type(doc),))


def norm(res):
    if not isinstance(res, dict):
        return None
    if "normalized_result" in res:
        return res["normalized_result"]
    r = res.get("result")
    if isinstance(r, dict):
        sc = r.get("structuredContent")
        if isinstance(sc, dict) and "normalized_result" in sc:
            return sc["normalized_result"]
        if "normalized_result" in r:
            return r["normalized_result"]
    return res


def main():
    if len(sys.argv) < 2:
        die("usage: probe <raw.json>...")
    for path in sys.argv[1:]:
        doc, sha = load(path)
        print("=== %s sha256=%s" % (path.split("\\")[-1].split("/")[-1], sha[:16] + "…"))
        for idx, res in enumerate(results_of(doc)):
            if not isinstance(res, dict):
                continue
            sc = res.get("result", {}).get("structuredContent", {})
            call = res.get("call", {})
            op = sc.get("operation") or call.get("tool")
            params = sc.get("parameters") or call.get("args") or {}
            n = sc.get("normalized_result")
            print("[%d] op=%s params=%s" % (idx, op, json.dumps(params, ensure_ascii=False)[:160]))
            if isinstance(n, list):
                print("    refs[%d]=%s" % (len(n), [str(e) for e in n[:16]]))
            elif isinstance(n, dict):
                for k in sorted(n.keys()):
                    v = n[k]
                    if isinstance(v, str) and len(v) > 200:
                        print("    %s: <str len=%d> head=%r" % (k, len(v), v[:160]))
                    elif isinstance(v, (list, dict)):
                        print("    %s: <%s len=%d> %s" % (k, type(v).__name__, len(v), json.dumps(v, ensure_ascii=False)[:200]))
                    else:
                        print("    %s: %s" % (k, v))
            else:
                print("    nr=%r" % (n,))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
