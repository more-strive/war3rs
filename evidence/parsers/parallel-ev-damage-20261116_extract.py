# -*- coding: utf-8 -*-
# parallel-ev-damage-20261116 窗解析脚本（E-0240）
# 用法: python -I parallel-ev-damage-20261116_extract.py <raw-out.json> <out-summary.txt> [--bodies]
# 从 rea-job.mjs 落盘 raw（results[].result.structuredContent 或 content[].text 内 JSON）
# 提取 batch_decompile 各地址伪码全文与 procedure_callees 被调清单。
# 版本: v2（2026-11-16，修 content[].text 双层解包）

import json, sys, io

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

def unpack(mcp_result):
    """MCP result -> 语义 JSON（优先 structuredContent，回落 content[].text 解析）。"""
    if not isinstance(mcp_result, dict):
        return None
    sc = mcp_result.get("structuredContent")
    if isinstance(sc, dict) and sc:
        return sc
    for c in mcp_result.get("content") or []:
        if isinstance(c, dict) and c.get("type") == "text":
            try:
                j = json.loads(c["text"])
            except Exception:
                continue
            # text 内可能是 {"result": {...}} 包装
            if isinstance(j, dict) and isinstance(j.get("result"), dict):
                return j["result"]
            return j
    return mcp_result

def main():
    raw_path, out_path = sys.argv[1], sys.argv[2]
    want_bodies = "--bodies" in sys.argv[3:]
    d = json.load(open(raw_path, encoding="utf-8"))
    results = d["results"]
    lines = ["raw: %s" % raw_path, ""]
    for r in results:
        call = r.get("call", {})
        tool = call.get("tool")
        res = unpack(r.get("result") or {})
        if not isinstance(res, dict):
            lines += ["=" * 78, "TOOL %s UNPARSEABLE" % tool, ""]
            continue
        nr = res.get("normalized_result")
        lines += ["=" * 78,
                  "TOOL %s args=%s evidence_id=%s" % (
                      tool, json.dumps(call.get("args", {}), ensure_ascii=False),
                      res.get("evidence_id")),
                  ""]
        if tool == "batch_decompile":
            items = (nr or {}).get("items") if isinstance(nr, dict) else None
            if items is None:
                lines.append("NO-ITEMS: %s" % json.dumps(nr, ensure_ascii=False)[:800])
            for it in items or []:
                proc = it.get("procedure") or {}
                lines.append("-" * 78)
                lines.append("## %s  status=%s entry=%s" % (
                    it.get("address"), it.get("status"), proc.get("address")))
                pc = it.get("pseudocode")
                if pc:
                    t = pc.replace("\r\n", "\n").rstrip()
                    lines.append(t if want_bodies else t[:600] + ("\n…[截断，全文见 raw]" if len(t) > 600 else ""))
                if it.get("error"):
                    lines.append("ERROR: %s" % json.dumps(it["error"], ensure_ascii=False)[:300])
        elif tool in ("procedure_callees", "procedure_callers"):
            lines.append("callees: %s" % json.dumps(nr, ensure_ascii=False))
        elif tool == "procedure_assembly":
            t = (nr or "").replace("\r\n", "\n").rstrip()
            lines.append(t if want_bodies else t[:800])
        elif tool == "read_bytes":
            lines.append("read_bytes: %s" % json.dumps(nr, ensure_ascii=False))
        elif tool == "procedure_pseudo_code":
            pc = (nr or {}).get("pseudocode") if isinstance(nr, dict) else None
            t = (pc or "").replace("\r\n", "\n").rstrip()
            lines.append(t if want_bodies else t[:600])
        else:
            lines.append(json.dumps(nr if nr is not None else res, ensure_ascii=False)[:1200])
        lines.append("")
    open(out_path, "w", encoding="utf-8").write("\n".join(lines))
    print("wrote %s lines=%d" % (out_path, len(lines)))

if __name__ == "__main__":
    main()
