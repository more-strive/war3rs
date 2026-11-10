#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0012 Game.dll 渲染/窗口导入符号地址提取器 v1（2026-11-10）。

输入：REA search_procedures（literal 子串）批量原始输出 JSON。
用途：G1 设备链第二步——锚定 wgl/PixelFormat/DisplaySettings/CreateWindow/
GammaRamp/LoadLibrary/ijl 导入符号在 Ghidra 的地址，供后续 xref。
用法：python -I parse_e0012_symaddr.py <rea-output.json>
"""
import json
import sys


def normalized(result_entry):
    res = result_entry["result"]
    txt = res["content"][0]["text"]
    obj = json.loads(txt)
    return obj.get("normalized_result", obj)


def main(path):
    d = json.load(open(path, encoding="utf-8"))
    rows = []
    for r in d["results"]:
        if r["call"]["tool"] != "search_procedures":
            continue
        pat = r["call"]["args"]["pattern"]
        nr = normalized(r)
        if isinstance(nr, list):
            matches = nr
        else:
            matches = nr.get("matches") or nr.get("results") or []
        for m in matches:
            addr = m.get("address") or m.get("entry")
            name = m.get("name") or m.get("value")
            rows.append((pat, addr, name, m.get("kind") or m.get("classification") or ""))
    # 同一符号可能被多个 pattern 命中，按 (addr,name) 去重
    seen = {}
    for pat, addr, name, kind in rows:
        key = (addr, name)
        if key not in seen:
            seen[key] = (pat, addr, name, kind)
    print("命中 %d 符号（去重后）" % len(seen))
    print("%-16s %-28s %-10s %s" % ("address", "name", "kind", "pattern"))
    for (addr, name), (pat, _, _, kind) in sorted(seen.items(), key=lambda kv: kv[0][0] or ""):
        print("%-16s %-28s %-10s %s" % (addr, name, kind, pat))


if __name__ == "__main__":
    main(sys.argv[1])
