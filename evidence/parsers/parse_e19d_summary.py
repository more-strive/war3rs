# probe/parse v1  2026-11-10  E-0019 CLayer 基类+INI 解析器伪代码与键名常量导出
# 输入: evidence/raw/out-20261110044355-e19a-base-ini2-o6hk.json (sha256 713483d0688023d3a985dbcccce8a4e562840a2f53a084d4530d08f7883bdcd3)
#       evidence/raw/out-20261110044449-e19b-inikeys-6aya.json (sha256 8078f428e6ef6679ddb65b300615d319a170777b06be04e43657447b75e9a038)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I parse_e19d_summary.py <e19a.json> <e19b.json> <输出摘要>
import json
import sys


def main():
    srcs, dst = sys.argv[1:3], sys.argv[3]
    out = ["E-0019 伪代码与常量导出（parse_e19d_summary.py v1）",
           "源: %s + %s" % tuple(srcs), ""]
    d = json.load(open(srcs[0], encoding="utf-8"))
    for r in d["results"]:
        c = r["call"]
        if c["tool"] != "procedure_pseudo_code":
            continue
        inner = json.loads(r["result"]["content"][0]["text"])
        out.append("== %s == ev %s" % (c["args"]["procedure"], inner["evidence_id"]))
        out.append(inner["normalized_result"])
        out.append("")
    d2 = json.load(open(srcs[1], encoding="utf-8"))
    for r in d2["results"]:
        c = r["call"]
        if c["tool"] != "read_bytes":
            continue
        nr = json.loads(r["result"]["content"][0]["text"])["normalized_result"]
        b = bytes.fromhex(nr["bytes_hex"])
        s = b.split(b"\0")[0].decode("ascii", "replace")
        out.append("== const %s == %r" % (c["args"]["address"], s))
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
    print("written %s" % dst)


if __name__ == "__main__":
    main()
