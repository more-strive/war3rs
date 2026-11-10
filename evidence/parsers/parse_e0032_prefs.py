#!/usr/bin/env python3
"""E-0032 提取器 v1：把 batch_decompile 原始输出里的伪码按地址落成文本摘要。

输入：`evidence/raw/out-*-e32-*.json`（REA raw，含 content[].text 的 JSON）。
输出：`evidence/summaries/e0032-prefs-sites.txt`。

只做定点搬运，不做语义加工；结论由 docs/EVIDENCE.md 登记。
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load(path: Path):
    data = json.loads(path.read_text(encoding="utf-8"))
    for item in data.get("results", []):
        res = item.get("result") or {}
        if res.get("isError"):
            yield item.get("call"), None, "isError"
            continue
        texts = [c.get("text", "") for c in res.get("content", []) if c.get("type") == "text"]
        payload = None
        for t in texts:
            try:
                payload = json.loads(t)
                break
            except json.JSONDecodeError:
                continue
        if payload is None:
            yield item.get("call"), None, "no-json"
            continue
        yield item.get("call"), payload.get("normalized_result"), "ok"


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: parse_e0032_prefs.py <raw-out.json> <summary.txt>")
        return 2
    raw = ROOT / sys.argv[1] if not Path(sys.argv[1]).is_absolute() else Path(sys.argv[1])
    out = ROOT / sys.argv[2] if not Path(sys.argv[2]).is_absolute() else Path(sys.argv[2])
    lines = [f"来源 raw：{raw.name}", ""]
    for call, nr, status in load(raw):
        tool = (call or {}).get("tool")
        args = (call or {}).get("args", {})
        lines.append(f"== {tool} {json.dumps(args, ensure_ascii=False)} -> {status}")
        if status != "ok":
            lines.append("(未取得结果)")
            lines.append("")
            continue
        if isinstance(nr, str):
            lines.append(nr.replace("\r\n", "\n").strip("\n") or "(空)")
        elif isinstance(nr, list):
            lines.append(json.dumps(nr, ensure_ascii=False))
        elif isinstance(nr, dict) and "items" in nr:
            for it in nr["items"]:
                proc = it.get("procedure") or {}
                lines.append(
                    f"-- {it.get('address')} -> {proc.get('name')} {proc.get('status')} "
                    f"[{it.get('status')}]"
                )
                body = it.get("pseudocode")
                if body:
                    lines.append(body.replace("\r\n", "\n").strip("\n"))
                else:
                    lines.append("(无伪码)")
                lines.append("")
        elif isinstance(nr, dict):
            for k, v in nr.items():
                lines.append(f"{k}: {json.dumps(v, ensure_ascii=False)}")
        lines.append("")
    out.write_text("\n".join(lines), encoding="utf-8")
    print(f"written {out} ({len(lines)} lines)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
