# probe/parse v1  2026-11-10  E-0008 屏幕枚举表与 CGlueMgr vtable 槽值提取
# 输入: evidence/raw/out-20261110040159-e8-screenenum-sigh.json (sha256 e93a0b75301c6043847e72b4efcc1563c35157e2a0dec123077a3409fb00384b)
# 目标: Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
# 用法: python -I parse_e8_screenenum.py <out.json> <输出摘要路径>
# 作用: 从 REA job 原始输出定点提取 read_bytes hex 与 xrefs，解码为 u32 表与 ASCII 视图。
# 仅读取输入 JSON，不改任何其他文件。
import json
import sys


def u32s(hexstr):
    b = bytes.fromhex(hexstr)
    return [int.from_bytes(b[i:i + 4], "little") for i in range(0, len(b), 4)]


def view_u32(addr, words):
    lines = []
    for i, w in enumerate(words):
        a = addr + i * 4
        tag = ""
        if 0x6f000000 <= w < 0x70000000:
            tag = "  ; ptr?"
        lines.append("  0x%08x: 0x%08x%s" % (a, w, tag))
    return lines


def view_ascii(addr, hexstr):
    b = bytes.fromhex(hexstr)
    out = []
    for i in range(0, len(b), 16):
        chunk = b[i:i + 16]
        txt = "".join(chr(c) if 32 <= c < 127 else "." for c in chunk)
        out.append("  0x%08x: %-47s |%s|" % (addr + i, " ".join("%02x" % c for c in chunk), txt))
    return out


def main():
    src, dst = sys.argv[1], sys.argv[2]
    doc = json.load(open(src, encoding="utf-8"))
    calls = {}
    for r in doc["results"]:
        c = r["call"]
        key = (c["tool"], c["args"].get("address"))
        calls[key] = r
    out = []
    out.append("E-0008 解析摘要（parse_e8_screenenum.py v1）")
    out.append("源: %s" % src)
    out.append("")

    def rb(addr):
        r = calls[("read_bytes", addr)]
        inner = json.loads(r["result"]["content"][0]["text"])
        nr = inner["normalized_result"]
        assert nr["returned_bytes"] == nr["requested_bytes"], "short read @%s" % addr
        return nr["bytes_hex"], inner["evidence_id"]

    # 1) 真 vtable 0x6f97c3f8（E-0004b 定案），42 槽
    hx, ev = rb("0x6f97c3f8")
    words = u32s(hx)
    out.append("== CGlueMgr 真主 vtable @0x6f97c3f8（%d 槽，ev %s）==" % (len(words), ev[:19]))
    out += view_u32(0x6f97c3f8, words)
    out.append("")

    # 2) 副 vtable 0x6f97c4e0
    hx, ev = rb("0x6f97c4e0")
    words = u32s(hx)
    out.append("== 副 vtable @0x6f97c4e0（%d 槽，ev %s）==" % (len(words), ev[:19]))
    out += view_u32(0x6f97c4e0, words)
    out.append("")

    # 3) GlueScreen 引用/描述符表 0x6f97b980
    hx, ev = rb("0x6f97b980")
    words = u32s(hx)
    out.append("== GlueScreen 引用表 @0x6f97b980（%d u32，ev %s）==" % (len(words), ev[:19]))
    out += view_u32(0x6f97b980, words)
    out.append("")

    # 4) 常量 0x6f950d90
    hx, ev = rb("0x6f950d90")
    words = u32s(hx)
    out.append("== 引用对常量 A @0x6f950d90（ev %s）==" % ev[:19])
    out += view_u32(0x6f950d90, words)
    out.append("-- 同区域 ASCII --")
    out += view_ascii(0x6f950d90, hx)
    out.append("")

    # 5) 0x6f97c110（常量 B 与 "GlueScreenLoop" 头部）
    hx, ev = rb("0x6f97c110")
    out.append("== 常量 B/字符串区 @0x6f97c110（ev %s）==" % ev[:19])
    out += view_ascii(0x6f97c110, hx)
    out.append("")

    # 6) xrefs 0x6f97b980
    r = calls[("xrefs", "0x6f97b980")]
    inner = json.loads(r["result"]["content"][0]["text"])
    out.append("== xrefs 0x6f97b980（引用表消费方）== ev %s" % inner["evidence_id"][:19])
    out.append("  %s" % inner["normalized_result"])
    out.append("")

    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    print("written %s (%d lines)" % (dst, len(out)))


if __name__ == "__main__":
    main()
