# probe/parse v1  2026-11-10  E-0008b 消费方反编译导出
# 输入: evidence/raw/out-20261110041435-e8b-consumer-b5yu.json (sha256 0e6e725d53f4726222166c812ef019d0964dd3169912849e12a859ff0768906b)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I parse_e8b_consumer.py <out.json> <输出摘要路径>
# 作用: 导出 FUN_6f2e6520/FUN_6f031fb0/FUN_6f056af0 伪代码全文与 0x6f97c130 区 ASCII。
import json
import sys


def main():
    src, dst = sys.argv[1], sys.argv[2]
    doc = json.load(open(src, encoding="utf-8"))
    out = ["E-0008b 解析摘要（parse_e8b_consumer.py v1）", "源: %s" % src, ""]
    for r in doc["results"]:
        c = r["call"]
        if c["tool"] == "open_binary":
            continue
        inner = json.loads(r["result"]["content"][0]["text"])
        nr = inner["normalized_result"]
        out.append("== %s %s == ev %s" % (c["tool"], json.dumps(c["args"]), inner["evidence_id"]))
        if c["tool"] == "resolve_containing_procedure":
            p = nr["procedure"]
            out.append("  entry %s %s body %s..%s (%dB)" % (
                p["address"], p["name"], p["body"]["ranges"][0]["start"],
                p["body"]["ranges"][0]["end"], p["body"]["total_bytes"]))
        elif c["tool"] == "read_bytes":
            b = bytes.fromhex(nr["bytes_hex"])
            base = int(c["args"]["address"], 16)
            i = 0
            while i < len(b):
                j = b.find(b"\0", i)
                if j < 0:
                    j = len(b) - 1
                s = b[i:j]
                if s:
                    out.append("  0x%08x: %r" % (base + i, s.decode("ascii", "replace")))
                i = j + 1
        else:
            out.append(nr if isinstance(nr, str) else json.dumps(nr))
        out.append("")
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    print("written %s" % dst)


if __name__ == "__main__":
    main()
