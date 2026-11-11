# probe_e0124_firstscreen_bridge.py v1 — E-0124 G2 首屏契约·桥侧摘要（零桥：raw 结构化提取，不回桥）
# 输入：e124a（CModelCinematic 构造/名注册/入场）+ e124b（CSpriteFrame 构造/精灵层状态族）两份 raw。
# 输出：自足摘要——逐调用 normalized_result 全文 + 逐体关键行提取（字符串字面量/调用目标/常量），
#       消费窗不回读 raw、不重跑 REA（evidence/README.md 第 6 条）。
# 用法: python -X utf8 probe_e0124_firstscreen_bridge.py <raw_a.json> <raw_b.json> <输出摘要.txt>
import json
import re
import sys

PROC_ORDER_A = ["0x6f2a81b0", "0x6f324ad0", "0x6f2ee020"]
KEY_RE = re.compile(r'\"[A-Za-z][^\"\n]{2,}\"|FUN_[0-9a-f]{8}|Ordinal_\d+|0x6f[0-9a-f]{6}|DAT_[0-9a-f]{8}|[s_]{0,2}"[^"\n]*"')


def load_bodies(path):
    d = json.load(open(path, encoding="utf-8"))
    out = []  # (procedure, tool, text)
    def walk(o):
        if isinstance(o, dict):
            yield o
            for v in o.values(): yield from walk(v)
        elif isinstance(o, list):
            for v in o: yield from walk(v)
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
            # callers/callees 等结构化结果：JSON 序列化保真收录
            out.append((proc or addr, tool, json.dumps(nr, ensure_ascii=False, sort_keys=True, indent=1)))
    return out


def keylines(text, limit=400):
    """关键行提取：含字符串字面量/调用目标/常量池的行。"""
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
    lines.append("# E-0124 G2 首屏契约·桥侧摘要（probe_e0124_firstscreen_bridge.py v2；raw 结构化提取零桥）")
    for r in raws:
        lines.append("# 源 raw: %s" % r)
    lines.append("# 提取规则：normalized_result 非空即收录全文（伪码/callers/callees 表，结构化结果 JSON 序列化保真），伪码体另附关键行索引。")
    lines.append("")
    for i, path in enumerate(raws):
        tag = ["e124a", "e124b", "e124c", "e124d"][i] if i < 4 else "raw%d" % i
        bodies = load_bodies(path)
        lines.append("== %s（%d 调用非空）==" % (tag, len(bodies)))
        for proc, tool, text in bodies:
            head = text.strip().splitlines()[0][:120] if text.strip() else ""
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
    print("bodies:", sum(1 for _ in open(out_txt, encoding="utf-8")))


if __name__ == "__main__":
    main(sys.argv[-1], *sys.argv[1:-1])
