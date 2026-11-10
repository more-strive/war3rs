# probe/parse v1  2026-11-10  E-0016 CFrame 基类构造 + INI 装载器 + CBattleNetGateways
# 输入: evidence/raw/out-20261110043938-e16a-base-ini-h2ff.json (sha256 f429786133dec55aa1ffd5bab3933b29894510a7dc0d19cb37ac513b1932b1b8)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I parse_e16b_base_ini.py <out.json> <输出摘要>
# 作用: 导出 FUN_6f0a0b80(CFrame 基类构造)/FUN_6f2f0810(INI 装载薄包装)/
#       FUN_6f2f08a0(CBattleNetGateways 注册表装载器) 伪代码全文与判读注记。
import json
import sys

LABELS = {1: "CFrame 基类构造 FUN_6f0a0b80（E-0015 未决闭合）",
          2: "INI 装载薄包装 FUN_6f2f0810（bnserver-WAR3.ini/realms.ini 入口）",
          3: "CBattleNetGateways 注册表装载器 FUN_6f2f08a0"}


def main():
    src, dst = sys.argv[1], sys.argv[2]
    doc = json.load(open(src, encoding="utf-8"))
    out = ["E-0016 CFrame 基类/INI 装载/BattleNetGateways（parse_e16b_base_ini.py v1）",
           "源: %s" % src, ""]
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
