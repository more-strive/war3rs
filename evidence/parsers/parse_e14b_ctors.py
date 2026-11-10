# probe/parse v1  2026-11-10  E-0014 启动三屏构造函数伪代码导出
# 输入: evidence/raw/out-20261110043614-e14a-ctors-p4k2.json (sha256 62cc22d8fb3a8c8b49ade06b03ac87c936227367461aa330eb75a8016d6d11b7)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I parse_e14b_ctors.py <out.json> <输出摘要>
# 作用: 导出 CTitle/CLoading/CMainMenu 构造伪代码全文与判读注记。
import json
import sys

LABELS = {1: "CTitle 构造 FUN_6f2a8ca0（0x168B 对象）",
          2: "CLoading 构造 FUN_6f2a7ac0（0x1f8B 对象）",
          3: "CMainMenu 构造 FUN_6f2a7e20（0x704B 对象）"}


def main():
    src, dst = sys.argv[1], sys.argv[2]
    doc = json.load(open(src, encoding="utf-8"))
    out = ["E-0014 启动三屏构造函数（parse_e14b_ctors.py v1）", "源: %s" % src, "",
           "通用模式（三屏一致）: FUN_6f0a0b80(this,0,0)=基类构造; "
           "*this 与 this[0x2d](+0xb4) 双 vtable（与 E-0004b 副表位置吻合）;", ""]
    for i, label in LABELS.items():
        r = doc["results"][i]
        inner = json.loads(r["result"]["content"][0]["text"])
        out.append("== %s == ev %s" % (label, inner["evidence_id"]))
        out.append(inner["normalized_result"])
        out.append("")
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    print("written %s" % dst)


if __name__ == "__main__":
    main()
