#!/usr/bin/env python3
"""E-0068：消息分发被调簇逐体（零桥本地线）。

E-0061 未决收口：七体（hwnd 解析器/WM_CHAR 双处理器/ESC 处理器/TAB 焦点链/
三态查询/第二泵预滤）+ 两张跳表（0x6f14e4a4 VK_RETURN 15 路、0x6f0ea24c
BlizPlay 28 路）逐路展开。

零桥纪律：解码器链 = E-0049 并集 + E-0056 SSE（import 生效）+ E-0061 裸 0F
兜底（import 生效）；decode_function 复用 E-0054 模块。输出确定性摘要。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
import probe_e0046_boot_outer as e46  # noqa: E402
import probe_e0056_render_tail as _e56  # noqa: E402  (SSE 补丁)
import probe_e0061_msg_dispatch as _e61  # noqa: E402  (裸 0F 兜底)
from probe_e0056_render_tail import IMAGE_BASE  # noqa: E402
from probe_e0054_inherits_delegates import decode_function  # noqa: E402

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0068-dispatch-callees.txt"

FUNCS = [
    ("FUN_6f149710 hwnd→窗口对象解析器", 0x6F149710),
    ("FUN_6f14af70 WM_CHAR type-4 处理器", 0x6F14AF70),
    ("FUN_6f14afa0 WM_CHAR type-0xa 处理器", 0x6F14AFA0),
    ("FUN_6f14b7c0 ESC 处理器", 0x6F14B7C0),
    ("FUN_6f14d190 TAB 焦点链", 0x6F14D190),
    ("FUN_6f14d8b0 三态查询", 0x6F14D8B0),
    ("FUN_6f14db00 第二泵引擎预滤", 0x6F14DB00),
]

JT1_VA, JT1_IDX_VA, JT1_N = 0x6F14E4A4, 0x6F14E4AC, 15  # E-0061：VK_RETURN 路表
JT2_VA, JT2_IDX_VA, JT2_N = 0x6F0EA24C, 0x6F0EA260, 28  # E-0061：BlizPlay msg 表

WM = {
    0x01: "WM_CREATE", 0x02: "WM_DESTROY", 0x03: "WM_MOVE", 0x05: "WM_SIZE",
    0x06: "WM_ACTIVATE", 0x07: "WM_SETFOCUS", 0x08: "WM_KILLFOCUS",
    0x0A: "WM_ENABLE", 0x0F: "WM_PAINT", 0x10: "WM_CLOSE", 0x12: "WM_QUIT",
    0x14: "WM_ERASEBKGND", 0x18: "WM_SHOWWINDOW", 0x1A: "WM_SETTINGCHANGE",
    0x1B: "WM_DEVMODECHANGE", 0x1C: "WM_ACTIVATEAPP", 0x1D: "WM_FONTCHANGE",
    0x1E: "WM_TIMECHANGE", 0x1F: "WM_CANCELMODE", 0x20: "WM_SETCURSOR",
    0x21: "WM_MOUSEACTIVATE", 0x22: "WM_CHILDACTIVATE",
    0x46: "WM_ENTERIDLE", 0x81: "WM_NCCREATE", 0x83: "WM_NCACTIVATE",
    0x85: "WM_NCPAINT", 0x86: "WM_NCACTIVATE?", 0x87: "WM_NCHITTEST 区",
}


def emit_func(lines, blob, tva, entry, slot_names):
    f = decode_function(blob, tva, entry)
    lines.append("### %s（span 0x%x..0x%x = %dB，%d 指令，%d ret）" % (
        hex(entry), f["lo"], f["hi"], f["span"], len(f["instrs"]), len(f["rets"])))
    for _, why in f["undecodable"]:
        lines.append("  [未解码] %s" % why)
    for va in sorted(f["instrs"]):
        n, hx, mnem, args = f["instrs"][va]
        ann = ""
        if args.startswith("[0x") and args.endswith("]"):
            v = int(args[3:-1], 16)
            ann = "  ; %s" % slot_names[v] if v in slot_names else ""
        elif args.startswith("0x") and mnem in ("call", "jmp"):
            v = int(args, 16)
            ann = "  ; %s" % slot_names[v] if v in slot_names else ""
        lines.append("  %08x  %-24s %-8s %s%s" % (va, hx, mnem, args, ann))
    if f["cc_pad"]:
        lines.append("  ; ret 后 CC 填充=函数尾证据")
    lines.append("")
    return f


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    raw = DLL.read_bytes()
    pe = Pe(DLL)
    assert pe.image_base == IMAGE_BASE
    tva_rva, tra, trs = pe.text_span()
    tva = IMAGE_BASE + tva_rva
    blob = pe.data[tra:tra + trs]
    slot_names = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            slot_names[slot] = ("%s!%s" % (dll.split('.')[0], k)
                                if kind == "name" else "%s!#%s" % (dll, k))

    def u32va(va):
        return struct.unpack_from("<I", pe.data, pe.off(va - IMAGE_BASE))[0]

    lines = []
    def emit(s=""):
        lines.append(s)

    emit("# E-0068 消息分发被调簇逐体（probe_e0068_dispatch_callees.py 确定性重生成）")
    emit("# 身份：Game.dll 长度=%d sha256=%s" % (len(raw), hashlib.sha256(raw).hexdigest()))
    emit("# 解码链：E-0049 并集 + E-0056 SSE + E-0061 裸 0F（import 生效）；跳表按 E-0061 登记参数")
    emit()

    for name, a in FUNCS:
        emit("## %s" % name)
        emit()
        emit_func(lines, blob, tva, a, slot_names)

    # 跳表一：VK_RETURN 15 路（索引字节表 → 跳表槽）
    emit("## 跳表 0x%08x（VK_RETURN 分支，%d 路；索引字节表 0x%08x）" % (JT1_VA, JT1_N, JT1_IDX_VA))
    emit()
    emit("| idx | 字节 | 表槽 | 目标 | 头 4 指令 |")
    emit("|---|---|---|---|---|")
    for i in range(JT1_N):
        b = blob[JT1_IDX_VA - tva + i]
        tgt = u32va(JT1_VA + b * 4)
        f = decode_function(blob, tva, tgt)
        head = "; ".join(f["instrs"][va][2] for va in sorted(f["instrs"])[:4])
        emit("| %d | 0x%02x | +0x%x | 0x%08x | %s |" % (i, b, b * 4, tgt, head))
    emit()

    # 跳表二：BlizPlay 28 路（msg-1 索引）
    emit("## 跳表 0x%08x（BlizPlay wndproc msg≤0x100，%d 路；索引字节表 0x%08x）" % (JT2_VA, JT2_N, JT2_IDX_VA))
    emit()
    emit("| msg | 公开对照 | 字节 | 目标 | 头 4 指令 |")
    emit("|---|---|---|---|---|")
    for i in range(JT2_N):
        b = blob[JT2_IDX_VA - tva + i]
        tgt = u32va(JT2_VA + b * 4)
        f = decode_function(blob, tva, tgt)
        head = "; ".join(f["instrs"][va][2] for va in sorted(f["instrs"])[:4])
        emit("| 0x%02x | %s | 0x%02x | 0x%08x | %s |" % (
            i + 1, WM.get(i + 1, "—"), b, tgt, head))
    emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("written:", OUT, len(lines), "lines")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
