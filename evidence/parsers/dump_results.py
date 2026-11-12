#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""通用 raw 结果提取：把 REA out-*.json 的每个 call 结果落到文本文件。

用法: python dump_results.py <raw1.json> [raw2.json ...] [--outdir DIR]
默认输出目录: evidence/parsers/_dump/<raw名去扩展>/
每个结果文件名: <tool去前缀>_<procedure或address或n序号>.txt
normalized_result 是字符串时原样落盘，非字符串时 JSON 序列化落盘。
"""

import json
import sys
from pathlib import Path


def main() -> None:
    argv = sys.argv[1:]
    outdir = None
    if "--outdir" in argv:
        i = argv.index("--outdir")
        outdir = argv[i + 1]
        del argv[i : i + 2]
    for fn in argv:
        stem = Path(fn).stem
        d = Path(outdir) if outdir else Path(__file__).resolve().parent / "_dump" / stem
        d.mkdir(parents=True, exist_ok=True)
        data = json.loads(Path(fn).read_text(encoding="utf-8"))
        for idx, r in enumerate(data.get("results", [])):
            res = r.get("result") or {}
            content = res.get("content") or []
            text = "\n".join(c.get("text", "") for c in content) if content else json.dumps(res, ensure_ascii=False)
            try:
                obj = json.loads(text)
                nr = obj.get("normalized_result")
                text = nr if isinstance(nr, str) else json.dumps(nr, ensure_ascii=False)
            except Exception:
                pass
            call = r.get("call", {})
            tool = call.get("tool", f"call{idx}").replace("procedure_", "")
            key = call.get("args", {}).get("procedure") or call.get("args", {}).get("address") or f"n{idx}"
            name = f"{tool}_{key}.txt".replace("0x", "")
            (d / name).write_text(text, encoding="utf-8")
            print(f"{name}\t{len(text)}")


if __name__ == "__main__":
    main()
