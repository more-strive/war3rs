#!/usr/bin/env python3
"""E-0216 呈现环锚点带解析探针（主菜单预览包·呈现环取证班）。

用法: python -I probe_e0216.py <raw-out.json> [槽选]
解析 rea-job.mjs 输出的 content[].text JSON（procedure_pseudo_code/callers/info/xrefs），
按调用序打印可读正文，供摘要转录与档册引用。仅 ASCII 输出（GBK 控制台安全）。
"""
import json
import sys


def load(path):
    with open(path, "r", encoding="utf-8") as f:
        return json.load(f)


def payload_of(result):
    """REA 结果 -> 顶层载荷 dict（structuredContent 优先，content[].text 兜底）。"""
    if not isinstance(result, dict):
        return None
    sc = result.get("structuredContent")
    if isinstance(sc, dict) and ("normalized_result" in sc or "items" in sc):
        return sc
    content = result.get("content") or []
    for c in content:
        if c.get("type") == "text" and c.get("text"):
            try:
                return json.loads(c["text"])
            except json.JSONDecodeError:
                continue
    return None


def normalized(payload):
    """顶层载荷 -> normalized_result（str 直返 / dict 直返 / None）。"""
    if payload is None:
        return None
    nr = payload.get("normalized_result")
    if isinstance(nr, str):
        try:
            return json.loads(nr)
        except json.JSONDecodeError:
            return nr
    return nr


def main():
    raw = load(sys.argv[1])
    only = sys.argv[2] if len(sys.argv) > 2 else None
    for i, r in enumerate(raw.get("results", [])):
        call = r.get("call", {})
        tool = call.get("tool", "?")
        args = call.get("args", {})
        key = args.get("procedure") or args.get("address") or ""
        tag = f"{i:02d} {tool} {key}"
        if only and only not in tag:
            continue
        res = r.get("result")
        if isinstance(res, dict) and res.get("isError"):
            print(f"== {tag} == [isError]")
            err = (res.get("error") or {}).get("message", "")
            print(str(err)[:200])
            print()
            continue
        p = payload_of(res)
        if p is None:
            print(f"== {tag} == [payload 解析失败]")
            continue
        nr = normalized(p)
        print(f"== {tag} ==")
        if tool == "batch_decompile" and isinstance(nr, dict):
            for it in nr.get("items", []):
                proc = (it.get("procedure") or {}).get("address", "?")
                status = it.get("status", "?")
                code = it.get("pseudocode") or ""
                print(f"---- {proc} [{status}] ----")
                print(code[:20000])
        elif isinstance(nr, str):
            print(nr[:24000])
        else:
            print(json.dumps(nr if nr is not None else p, ensure_ascii=True)[:6000])
        print()


if __name__ == "__main__":
    main()
