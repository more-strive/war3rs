#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""REA search_strings 输出提取器 v1（2026-11-10）。

输入：rea-job spool out-*.json（一批 search_strings 调用）。
输出：每个 pattern 的 (address, value) 行，人类可读。
用法：python -I parse_rea_strings.py <out.json>
"""
import json
import sys


def main(path):
    d = json.load(open(path, encoding="utf-8"))
    for r in d["results"]:
        call = r["call"]
        res = r["result"]
        txt = res["content"][0]["text"]
        ev = json.loads(txt)
        rows = ev.get("normalized_result", ev)
        pat = call["args"].get("pattern")
        print(f"=== pattern: {pat!r}  count: {len(rows)}")
        if isinstance(rows, dict):
            rows = rows.get("results", [])
        for row in rows:
            addr = row.get("address")
            val = row.get("value") or row.get("provider_value") or ""
            print(f"  {addr} {val!r}")


if __name__ == "__main__":
    main(sys.argv[1])
