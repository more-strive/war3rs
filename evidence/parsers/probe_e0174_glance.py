# probe_e0174_glance.py v2 — 速览 e0174 四 raw 的调用结果（isError/空判定 + 关键行抽取）
# 用法: python -I probe_e0174_glance.py <raw.json> [keyword]
# 仅读打印，不写文件；正式提取见 probe_e0174_g1res.py。
# raw 结构：results[].call / results[].result.content[].text（text 内为 JSON，含 normalized_result）。
import json, sys

def body_of(r):
    res = r.get("result") or {}
    out = []
    for c in res.get("content", []):
        t = c.get("text", "")
        try:
            pj = json.loads(t)
            nr = pj.get("normalized_result")
            out.append(json.dumps(nr, ensure_ascii=False) if nr is not None else t)
        except Exception:
            out.append(t)
    return "\n".join(out)

def main():
    path = sys.argv[1]
    kw = sys.argv[2] if len(sys.argv) > 2 else None
    j = json.load(open(path, encoding="utf-8"))
    for r in j.get("results", []):
        call = r.get("call", {})
        tool = call.get("tool")
        args = call.get("args", {})
        body = body_of(r)
        res = r.get("result") or {}
        err = res.get("isError", False)
        print("== %s %s isError=%s len=%d" % (tool, json.dumps(args, ensure_ascii=False), err, len(body)))
        if kw:
            for line in body.splitlines():
                if kw.lower() in line.lower():
                    print("   ", line[:240])
        else:
            print(body[:1200])
        print()

if __name__ == "__main__":
    main()
