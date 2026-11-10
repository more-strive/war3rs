# parse_storm_exports.py v1 — Storm.dll 导出序号表定点提取（E-0006）
# 输入: evidence/raw/out-20261110031302-e6-exports-7ayu.json（inspect_native_exports 完整档）
# 输出: evidence/summaries/e0006-storm-ordinals.txt
# 用法: python -X utf8 parse_storm_exports.py <out.json> <out.txt>
import json
import sys

TARGETS = [253, 266, 267, 270, 289, 293, 423, 503, 507]


def main(out_path, txt_path):
    d = json.load(open(out_path, encoding="utf-8"))
    t = json.loads(
        [c["text"] for c in d["results"][0]["result"]["content"] if c.get("text")][0]
    )
    nr = t["normalized_result"]
    art = nr["artifact"]
    ed = nr["export_directory"]
    ex = nr["exports"]
    cov = nr["coverage"]
    lines = []
    lines.append(f"# Storm.dll 导出序号表（E-0006 附件）")
    lines.append(
        f"# 目标 sha256 {art['sha256']}（{art['bytes']}B，与登记哈希核对）；"
        f"arch {nr['architecture']}/{nr['bits']}bit"
    )
    lines.append(
        f"# 导出目录 RVA {ed['rva']} size {ed['size']}；dll_name={ed['dll_name']} "
        f"ordinal_base={ed['ordinal_base']}；表覆盖 {cov['status']}"
        f"（examined {cov['examined_entries']} / exports {cov['exports']}）"
    )
    lines.append(f"# 导出总数 {len(ex)}；其中具名 {sum(1 for e in ex if e['name'])}"
                 f"（其余纯序号导出）")
    m = {e["ordinal"]: e["address"] for e in ex}
    vas = sorted(int(e["address"], 16) for e in ex)
    lines.append(f"# 地址区间 {vas[0]:#x}..{vas[-1]:#x} ⇒ ImageBase=0x15000000")
    lines.append("")
    lines.append("## 目标序号 → 入口 VA")
    for o in TARGETS:
        lines.append(f"Ordinal_{o} = {m.get(o)}")
    lines.append("")
    lines.append("## 具名导出（54 个，供后续识别参照）")
    for e in ex:
        if e["name"]:
            lines.append(f"{e['ordinal']}\t{e['address']}\t{e['name']}")
    open(txt_path, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print(f"wrote {txt_path}: {len(lines)} lines")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
