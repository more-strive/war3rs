"""E-0256 取证窗伪码导出器（自足 dump，供索引检索；消费窗不回读 raw）。

用法：python -I dump_e0256.py <tag> <raw1> [<raw2> ...]
  例：python -I dump_e0256.py a ../../raw/out-20261117063642-e0256-a-prodnatives-w8g0.json

产物：
  evidence/parsers/_dump/e0256-<tag>/<addr>.c   每地址伪码（按地址命名）
  evidence/parsers/_dump/e0256-<tag>/INDEX.txt  地址/状态/字节数/sha256 前 16 与原文摘要（确定性排序）

纪律：只读 raw 的 normalized_result.items（content[].text 内 JSON），不整份入上下文。
版本：2026-11-17 ev-p2-prodline（E-0256）。
"""
import hashlib
import json
import os
import sys

ROOT = r"D:\code\GameCode\war3rs"


def load_items(path):
    d = json.load(open(path, encoding="utf-8"))
    for res in d.get("results", []):
        for c in res["result"].get("content", []):
            txt = c.get("text", "")
            if not txt.strip().startswith("{"):
                continue
            j = json.loads(txt)
            nr = j.get("normalized_result", {})
            if isinstance(nr, list):
                continue
            for it in nr.get("items", []):
                yield it


def main(argv):
    tag = argv[1]
    raws = argv[2:]
    outdir = os.path.join(ROOT, "evidence", "parsers", "_dump", "e0256-" + tag)
    os.makedirs(outdir, exist_ok=True)
    seen = {}
    for rp in raws:
        for it in load_items(rp):
            addr = it.get("address")
            body = it.get("pseudocode") or ""
            status = it.get("status")
            key = addr
            if key in seen and len(seen[key][1]) >= len(body):
                continue
            seen[key] = (status, body)
    lines = ["tag=%s raws=%d addrs=%d" % (tag, len(raws), len(seen)), ""]
    for addr in sorted(seen):
        status, body = seen[addr]
        name = addr.replace("0x", "6f_") if False else "0x%08x" % int(addr, 16)
        path = os.path.join(outdir, name + ".c")
        open(path, "w", encoding="utf-8", newline="\n").write(body)
        h = hashlib.sha256(body.encode("utf-8")).hexdigest()[:16]
        lines.append("%s status=%s bytes=%d sha16=%s" % (addr, status, len(body), h))
    text = "\n".join(lines) + "\n"
    open(os.path.join(outdir, "INDEX.txt"), "w", encoding="utf-8", newline="\n").write(text)
    print("addrs=%d digest=%s" % (len(seen), hashlib.sha256(text.encode("utf-8")).hexdigest()))
    for l in lines[:60]:
        print(l)


if __name__ == "__main__":
    main(sys.argv)
