#!/usr/bin/env python3
"""E-0072：输入链收尾（零桥本地线）。

E-0068 未决的最后四体：
  ① FUN_6f152070 字符插入器（edx=缓冲对象/ecx=字符码）；
  ② FUN_6f14d190 TAB 焦点链（134 指令）；
  ③ FUN_6f14b050 焦点查询门（10 指令）；
  ④ FUN_6f149a20 type-0xa 使能门。

零桥纪律：解码链 = E-0049 并集 + E-0056 SSE + E-0061 裸 0F（import 生效）；
decode_function 复用 E-0054 模块。输出确定性摘要，无时间戳。
"""

import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
import probe_e0056_render_tail as _e56  # noqa: E402  (SSE 补丁)
import probe_e0061_msg_dispatch as _e61  # noqa: E406/F401  (裸 0F 兜底)
from probe_e0056_render_tail import IMAGE_BASE  # noqa: E402
from probe_e0054_inherits_delegates import decode_function  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0072-input-tail.txt"

FUNCS = [
    ("① FUN_6f152070 字符插入器", 0x6F152070),
    ("② FUN_6f14d190 TAB 焦点链", 0x6F14D190),
    ("③ FUN_6f14b050 焦点查询门", 0x6F14B050),
    ("④ FUN_6f149a20 type-0xa 使能门", 0x6F149A20),
]


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    raw = DLL.read_bytes()
    pe = Pe(DLL)
    assert pe.image_base == IMAGE_BASE
    tva = IMAGE_BASE + pe.text_span()[0]
    blob = pe.data[pe.text_span()[1]:pe.text_span()[1] + pe.text_span()[2]]
    slot_names = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            slot_names[slot] = ("%s!%s" % (dll.split('.')[0], k)
                                if kind == "name" else "%s!#%s" % (dll, k))

    lines = []
    def emit(s=""):
        lines.append(s)

    emit("# E-0072 输入链收尾（probe_e0072_input_tail.py 确定性重生成）")
    emit("# 身份：Game.dll 长度=%d sha256=%s" % (len(raw), hashlib.sha256(raw).hexdigest()))
    emit("# 解码链：E-0049 并集 + E-0056 SSE + E-0061 裸 0F（import 生效）")
    emit()

    for name, a in FUNCS:
        f = decode_function(blob, tva, a)
        emit("## %s" % name)
        emit()
        emit("### 0x%08x（span 0x%x..0x%x = %dB，%d 指令，%d ret）" % (
            a, f["lo"], f["hi"], f["span"], len(f["instrs"]), len(f["rets"])))
        for _, why in f["undecodable"]:
            emit("  [未解码] %s" % why)
        for va in sorted(f["instrs"]):
            n, hx, mnem, args = f["instrs"][va]
            ann = ""
            if args.startswith("[0x") and args.endswith("]"):
                v = int(args[3:-1], 16)
                ann = "  ; %s" % slot_names[v] if v in slot_names else ""
            elif args.startswith("0x") and mnem in ("call", "jmp"):
                v = int(args, 16)
                ann = "  ; %s" % slot_names[v] if v in slot_names else ""
            emit("  %08x  %-24s %-8s %s%s" % (va, hx, mnem, args, ann))
        if f["cc_pad"]:
            emit("  ; ret 后 CC 填充=函数尾证据")
        emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("written:", OUT, len(lines), "lines")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
