#!/usr/bin/env python3
"""E-0061：引擎消息分发链（零桥本地线）。

E-0056 新开未决 + E-0018 遗留未决的收口刀：
  ① FUN_6f14e350 分发器体（泵 0x6f148960 的 thiscall 转发目标）+ 被调面归类；
  ② DispatchMessageA@0x6f1533e3 第二泵宿主（扩大回扫 0x600 + SSE 解码器重攻）；
  ③ FUN_6f0ea020 BlizPlay wndproc 体（消息号 switch 全表化，WinUser 公开值对照）。

零桥纪律：SSE 解码扩展经 import probe_e0056_render_tail 生效（进程内补丁，
不改共用文件）；decode_function 复用 E-0054 模块。输出确定性摘要，无时间戳。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
import probe_e0046_boot_outer as e46  # noqa: E402
import probe_e0056_render_tail as _e56  # noqa: E402  (import 即启用 SSE 补丁)
from probe_e0056_render_tail import IMAGE_BASE  # noqa: E402
from probe_e0054_inherits_delegates import decode_function  # noqa: E402

# ── 本刀扩展：裸 0F 双字节 SSE/MMX 形态（E-0056 表只收带前缀版）──
# 原并集优先（不偷已解形态），抛错后才按自持键集兜底；命名「0F_op2」诚实标签，
# 长度=2+modrm 恒准。键集含 0x5B（cvtdq2ps 家族裸形态，第二泵宿主卡点）。
import parse_e0034_war3load as _o34
_orig56 = _e56.decode_one56
BARE_SSE = {0x10, 0x11, 0x28, 0x29, 0x2A, 0x2C, 0x2D, 0x5A, 0x5B, 0x58,
            0x59, 0x5C, 0x5D, 0x5E, 0x5F, 0xD6, 0xEF, 0x12, 0x13, 0x16, 0x17}


def decode_one61(b, i, va):
    try:
        return _orig56(b, i, va)
    except (e46.Undecodable46, Exception):
        if not (b[i] == 0x0F and i + 1 < len(b) and b[i + 1] in BARE_SSE):
            raise
        n, mod, rm, _reg = _o34.modrm_len(b, i + 2)
        return 2 + n, "0F_%02x" % b[i + 1], "(sse/mmx modrm)"


e46.decode_one46 = decode_one61

CORPUS = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone"
DLL = CORPUS / "Game.dll"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0061-msg-dispatch.txt"

DISPATCHER = 0x6F14E350
PUMP2_SITE = 0x6F1533E3       # DispatchMessageA 调用点
PUMP2_SCAN_BACK = 0x600
BLIZPLAY_WNDPROC = 0x6F0EA020

# WinUser 公开消息值（仅作比对期望，非本档结论来源）
WM = {
    0x0001: "WM_CREATE", 0x0002: "WM_DESTROY", 0x0003: "WM_MOVE", 0x0005: "WM_SIZE",
    0x0006: "WM_ACTIVATE", 0x0007: "WM_SETFOCUS", 0x0008: "WM_KILLFOCUS",
    0x000A: "WM_ENABLE", 0x000F: "WM_PAINT", 0x0010: "WM_CLOSE", 0x0012: "WM_QUIT",
    0x0013: "WM_QUERYENDSESSION", 0x0014: "WM_ERASEBKGND", 0x0015: "WM_SYSCOLORCHANGE",
    0x0016: "WM_ENDSESSION", 0x001C: "WM_ACTIVATEAPP", 0x001D: "WM_FONTCHANGE",
    0x001E: "WM_TIMECHANGE", 0x001F: "WM_CANCELMODE", 0x0020: "WM_SETCURSOR",
    0x0021: "WM_MOUSEACTIVATE", 0x0022: "WM_CHILDACTIVATE", 0x0023: "WM_QUEUESYNC",
    0x0024: "WM_GETMINMAXINFO", 0x0084: "WM_NCHITTEST",
    0x0100: "WM_KEYDOWN", 0x0101: "WM_KEYUP", 0x0102: "WM_CHAR", 0x0103: "WM_DEADCHAR",
    0x0104: "WM_SYSKEYDOWN", 0x0105: "WM_SYSKEYUP", 0x0106: "WM_SYSCHAR",
    0x0110: "WM_INITDIALOG", 0x0111: "WM_COMMAND", 0x0112: "WM_SYSCOMMAND",
    0x0113: "WM_TIMER", 0x0114: "WM_HSCROLL", 0x0115: "WM_VSCROLL",
    0x0200: "WM_MOUSEMOVE", 0x0201: "WM_LBUTTONDOWN", 0x0202: "WM_LBUTTONUP",
    0x0203: "WM_LBUTTONDBLCLK", 0x0204: "WM_RBUTTONDOWN", 0x0205: "WM_RBUTTONUP",
    0x0206: "WM_RBUTTONDBLCLK", 0x0207: "WM_MBUTTONDOWN", 0x0208: "WM_MBUTTONUP",
    0x0209: "WM_MBUTTONDBLCLK", 0x020A: "WM_MOUSEWHEEL", 0x0210: "WM_PARENTNOTIFY",
    0x0214: "WM_SIZING", 0x0216: "WM_MOVING", 0x0218: "WM_POWERBROADCAST",
    0x0219: "WM_DEVICECHANGE",
    0xF140: "SC_SCREENSAVE( wParam )", 0xF170: "SC_MONITORPOWER( wParam )",
}


def emit_func(lines, note, blob, tva, entry, slot_names, max_lines=400):
    f = decode_function(blob, tva, entry)
    lines.append("### %s FUN_%08x（span 0x%x..0x%x = %dB，%d 指令，%d ret）" % (
        note, entry, f["lo"], f["hi"], f["span"], len(f["instrs"]), len(f["rets"])))
    for _, why in f["undecodable"]:
        lines.append("  [未解码] %s" % why)
    for va in sorted(f["instrs"])[:max_lines]:
        n, hx, mnem, args = f["instrs"][va]
        ann = ""
        if args.startswith("[0x") and args.endswith("]"):
            v = int(args[3:-1], 16)
            ann = "  ; %s" % slot_names[v] if v in slot_names else ""
        elif args.startswith("0x") and mnem in ("call", "jmp"):
            v = int(args, 16)
            ann = "  ; %s" % slot_names[v] if v in slot_names else ""
        if mnem == "cmp" and args.split(",")[-1].strip().startswith("0x"):
            imm = args.split(",")[-1].strip()
            try:
                v = int(imm, 16)
                ann = "  ; %s" % WM[v] if v in WM else ann
            except ValueError:
                pass
        lines.append("  %08x  %-24s %-8s %s%s" % (va, hx, mnem, args, ann))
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
    lines = []
    def emit(s=""):
        lines.append(s)

    emit("# E-0061 引擎消息分发链（probe_e0061_msg_dispatch.py 确定性重生成）")
    emit("# 身份：Game.dll 长度=%d sha256=%s" % (len(raw), hashlib.sha256(raw).hexdigest()))
    emit("# 解码器=E-0049 并集 + E-0056 SSE 扩展（import 生效）；WinUser 消息值仅作公开比对")
    emit()

    # ① 分发器体
    emit("## ① FUN_6f14e350 分发器（泵 0x6f148960 thiscall 转发目标）")
    emit()
    f = emit_func(lines, "①", blob, tva, DISPATCHER, slot_names)
    from collections import Counter
    cnt = Counter(t for _, t in f["calls"])
    emit("被调面：%s" % (", ".join("0x%x×%d" % (t, c)
          for t, c in sorted(cnt.items())) or "—"))
    # 被调逐个看头部形状
    for tgt in sorted({t for _, t in f["calls"]}):
        cf = decode_function(blob, tva, tgt)
        head = [cf["instrs"][va][2] + " " + cf["instrs"][va][3]
                for va in sorted(cf["instrs"])[:4]]
        emit("- 0x%08x（%d 指令）头部：%s" % (tgt, len(cf["instrs"]), " ; ".join(head)))
    emit()

    # ② 第二泵宿主：扩大回扫 + ret 边界候选
    emit("## ② 第二泵宿主重攻（DispatchMessageA@0x%08x，回扫 0x%x）" % (PUMP2_SITE, PUMP2_SCAN_BACK))
    emit()
    site_off = PUMP2_SITE - tva
    cands = []
    i = site_off - 1
    lo = site_off - PUMP2_SCAN_BACK
    while i >= lo:
        if blob[i:i + 3] == b"\x55\x8b\xec":
            cands.append((tva + i, "55 8b ec"))
        if blob[i] == 0xC3:
            cands.append((tva + i + 1, "ret 边界 C3"))
        if blob[i] == 0xC2:  # ret imm16——E-0056 的 C3-only 扫描漏点（本刀补）
            cands.append((tva + i + 3, "ret 边界 C2"))
        if blob[i] == 0xCC and blob[i + 1] != 0xCC and i + 1 < site_off:
            cands.append((tva + i + 1, "CC 填充后"))
        i -= 1
    ok_host = None
    for cand, why in sorted(cands, reverse=True):
        ok, why2 = e46.verify_covers(blob, tva, cand, PUMP2_SITE, limit=2000)
        emit("- 候选 0x%08x（%s）→ %s" % (cand, why, why2))
        if ok and not ok_host:
            ok_host = cand
    if ok_host:
        emit()
        emit_func(lines, "②宿主", blob, tva, ok_host, slot_names)
    else:
        emit()
        emit("（全部候选验证失败——宿主定界仍未决，疑非标准入口/复杂前导）")
    emit()

    # ③ BlizPlay wndproc
    emit("## ③ FUN_6f0ea020 BlizPlay wndproc（E-0018 未决）")
    emit()
    f3 = emit_func(lines, "③", blob, tva, BLIZPLAY_WNDPROC, slot_names)
    # 提取 cmp imm 对照消息号
    msgs = []
    for va in sorted(f3["instrs"]):
        mnem, args = f3["instrs"][va][2], f3["instrs"][va][3]
        if mnem == "cmp" and "," in args:
            imm = args.split(",")[-1].strip()
            try:
                v = int(imm, 16)
                if v in WM:
                    msgs.append((va, v, WM[v]))
            except ValueError:
                pass
    emit("消息号命中（公开 WinUser 对照）：%s" % (
        ", ".join("0x%08x→%s" % (v, n) for _, v, n in msgs) or "—"))
    emit()

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("written:", OUT, len(lines), "lines")
    print("sha256:", hashlib.sha256(OUT.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
