# probe_e0140_layout_bridge.py v1 — E-0140 S2 前置·CLayoutFrame 求值族桥侧摘要（零桥：raw 结构化提取）
# 输入：e139a（CFramePointRelative 四槽）/e139b（CLayoutFrame 九槽）/e139c（求值链发现 callers+装配体）/
#       e139e（求解体+清锚点+CFrame 槽4/8+失效环 xrefs）四份 raw（前缀 e139=号位让号注记见 e0116.md 尾认领块）。
# 输出：自足摘要——逐调用 normalized_result 全文 + 伪码关键行索引（提取规则沿 probe_e0134_s1_bridge v1）。
# 用法: python -X utf8 probe_e0140_layout_bridge.py <raw_a.json> <raw_b.json> <raw_c.json> <raw_e.json> <输出摘要.txt>
import json
import re
import sys

KEY_RE = re.compile(r'"[A-Za-z][^"\n]{2,}"|FUN_[0-9a-f]{8}|Ordinal_\d+|0x6f[0-9a-f]{6}|DAT_[0-9a-fA-F]{8}|PTR_LOOP_[0-9a-fA-F]{8}|CFramePoint|CLayoutFrame')


def load_bodies(path):
    d = json.load(open(path, encoding="utf-8"))
    out = []

    def walk(o):
        if isinstance(o, dict):
            yield o
            for v in o.values():
                yield from walk(v)
        elif isinstance(o, list):
            for v in o:
                yield from walk(v)

    for node in walk(d):
        if not isinstance(node, dict) or "parameters" not in node:
            continue
        tool = node.get("operation", "")
        proc = node["parameters"].get("procedure", "")
        addr = node["parameters"].get("address", "")
        nr = node.get("normalized_result")
        if isinstance(nr, str) and nr.strip():
            out.append((proc or addr, tool, nr))
        elif nr is not None:
            out.append((proc or addr, tool, json.dumps(nr, ensure_ascii=False, sort_keys=True, indent=1)))
    return out


def keylines(text, limit=300):
    seen = []
    for line in text.splitlines():
        s = line.strip()
        if not s:
            continue
        if KEY_RE.search(s):
            seen.append(s[:200])
    return seen[:limit]


def main(out_txt, *raws):
    lines = []
    lines.append("# E-0140 S2 前置·CLayoutFrame 求值族桥侧摘要（probe_e0140_layout_bridge.py v1；raw 结构化提取零桥）")
    for r in raws:
        lines.append("# 源 raw: %s" % r)
    lines.append("")
    tags = ["e139a", "e139b", "e139c", "e139e"]
    for i, path in enumerate(raws):
        tag = tags[i] if i < len(tags) else "raw%d" % i
        bodies = load_bodies(path)
        lines.append("== %s（%d 调用非空）==" % (tag, len(bodies)))
        for proc, tool, text in bodies:
            head = text.strip().splitlines()[0][:100] if text.strip() else ""
            lines.append("-- %s %s（首行 %s）--" % (proc or "-", tool, head))
            if tool == "procedure_pseudo_code":
                lines.append(text.strip())
                lines.append("[关键行索引]")
                for kl in keylines(text):
                    lines.append("  | " + kl)
            else:
                lines.append(text.strip())
            lines.append("")
    text_out = "\n".join(lines)
    with open(out_txt, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text_out)
    print("written:", out_txt, "lines:", len(text_out.splitlines()))


if __name__ == "__main__":
    main(sys.argv[-1], *sys.argv[1:-1])
