# probe/parse v1  2026-11-10  E-0026 装载源/PROFILE 系统/键查找伪代码导出
# 输入: evidence/raw/out-20261110061047-e26a-loadsrc-4biz.json (sha256 ea9bf4859b6e68cf782c84d03a2a598907433c058fa6f859eb0d09dfc664cbb5)
#       evidence/raw/out-20261110061121-e26b-src2-qexh.json (sha256 见登记；文件名 out-20261110061121-e26b-src2-qexh.json)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I parse_e26c_loadsrc.py <e26a.json> <e26b.json> <输出摘要>
import json
import sys


def main():
    srcs, dst = sys.argv[1:3], sys.argv[3]
    out = ["E-0026 装载源/PROFILE 系统伪代码（parse_e26c_loadsrc.py v1）",
           "源: %s + %s" % tuple(srcs), ""]
    for src in srcs:
        doc = json.load(open(src, encoding="utf-8"))
        for r in doc["results"]:
            c = r["call"]
            if c["tool"] != "procedure_pseudo_code":
                continue
            inner = json.loads(r["result"]["content"][0]["text"])
            out.append("== %s == ev %s" % (c["args"]["procedure"], inner["evidence_id"]))
            out.append(inner["normalized_result"])
            out.append("")
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
    print("written %s" % dst)


if __name__ == "__main__":
    main()
