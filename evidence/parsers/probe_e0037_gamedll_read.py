#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0037 附件：Game.dll 安装根读数面的本地字节事实（零桥，交叉核对用）。

只做长度精确的线性解码与调用点扫描，不反编译、不推语义：
  * Game.dll 0x475b0：6 条指令的 Storm#474 包装桩（全局 0x6fbb8328）
  * Game.dll 0x21080：9 条指令的全局设置桩（Storm#263，全局 0x6fbb7ff8）
  * Storm#474 自身前段：用其栈参访问证明 arg2=dest、arg3 参与边界判断
  * Storm#263 自身前段：单实参写全局后返回 1
  * 上述两桩在 Game.dll 内的 E8 调用点
  * 两个全局的 .data 文件后备状态

明确不结论：安装根的读取来源与调用链语义（arg1 的选项号语义见 E-0039），
均需 REA 伪码（job-e37-installroot.json）闭合。

输出：evidence/summaries/e0037-gamedll-readpath.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
from parse_e0034_war3load import decode_function, Undecodable  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0037-gamedll-readpath.txt"

GAME_COPY_STUB = 0x475B0
GAME_SET_STUB = 0x21080
STORM_COPY_474 = 0x11EE0
STORM_SET_263 = 0x22220
GLOBAL_BUF = 0x6FBB8328
GLOBAL_FLAG = 0x6FBB7FF8


def slot_labels(pe):
    out = {}
    for dll, items in pe.imports():
        for kind, k, slot in items:
            out[slot] = "%s!%s" % (dll, k) if kind == "name" else "%s!#%d" % (dll, k)
    return out


def thunk_slot(pe, target_rva):
    try:
        o = pe.off(target_rva)
    except ValueError:
        return None
    if pe.data[o:o + 2] != b"\xff\x25":
        return None
    return struct.unpack_from("<I", pe.data, o + 2)[0]


def annotate(pe, slots, mnem, args):
    note = ""
    if args.startswith("[0x") and args.endswith("]") and ", " not in args:
        va = int(args[3:-1], 16)
        if va in slots:
            note = slots[va]
    elif mnem in ("call", "jmp") and args.startswith("0x") and ", " not in args:
        val = int(args, 16)
        tslot = thunk_slot(pe, val)
        if tslot is not None:
            note = "thunk->%s" % slots.get(tslot, "IAT 0x%x" % tslot)
        else:
            note = "RVA 0x%x" % val
    return ("  ; " + note) if note else ""


def emit_func(emit, pe, blob, vaddr, rva, title):
    slots = slot_labels(pe)
    emit("### %s（RVA 0x%x）" % (title, rva))
    try:
        insts, end = decode_function(blob, vaddr, rva)
    except Undecodable as e:
        emit("  # 解码失败：%s" % e)
        emit()
        return False
    for va, raw, mnem, args in insts:
        text = ("%s %s" % (mnem, args)).strip()
        emit("  %06x  %-24s %-24s%s"
             % (va, raw, text, annotate(pe, slots, mnem, args)))
    emit("  # 共 %d 条，止于 0x%x ret" % (len(insts), end - 1))
    emit()
    return True


def callers(blob, vaddr, target_rva):
    out = []
    for i in range(len(blob) - 5):
        if blob[i] == 0xE8:
            rel = struct.unpack_from("<i", blob, i + 1)[0]
            if vaddr + i + 5 + rel == target_rva:
                out.append(vaddr + i)
    return out


def backing(pe, rva):
    try:
        pe.off(rva)
        return "有文件后备"
    except ValueError:
        return "无文件后备（.data 未初始化尾部，加载时零填充）"


def main():
    game = Pe(CORPUS / "Game.dll")
    gvaddr, graddr, grsize = game.text_span()
    gblob = game.data[graddr:graddr + grsize]
    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    emit("# E-0037 附件：Game.dll 安装根读数面本地字节事实（probe_e0037_gamedll_read.py）")
    emit("# 目标 Game.dll sha256=%s（%dB）image_base=0x%x .text va=0x%x rsize=0x%x"
         % (hashlib.sha256(game.data).hexdigest(), len(game.data),
            game.image_base, gvaddr, grsize))
    emit("# 口径：线性解码 + 槽解析；不是反编译，不含语义推断。")
    emit()

    emit("## Game.dll 0x%x：Storm#474 包装桩" % GAME_COPY_STUB)
    emit_func(emit, game, gblob, gvaddr, GAME_COPY_STUB, "0x%x Storm#474 包装桩" % GAME_COPY_STUB)

    emit("## Game.dll 0x%x：全局设置桩" % GAME_SET_STUB)
    emit_func(emit, game, gblob, gvaddr, GAME_SET_STUB, "0x%x 全局设置桩" % GAME_SET_STUB)

    emit("## 调用点（E8 扫描，仅列地址）")
    for name, tgt in (("0x475b0", GAME_COPY_STUB), ("0x21080", GAME_SET_STUB)):
        sites = callers(gblob, gvaddr, tgt)
        emit("  call %s：%d 处 → %s"
             % (name, len(sites), ", ".join("RVA 0x%x" % s for s in sites) or "无"))
    emit("  # 0x20e5a 位于 E-0003 已取伪码的 MPQ 装载函数 0x20e20 内。")
    emit()

    storm = Pe(CORPUS / "Storm.dll")
    svaddr, sraddr, srsize = storm.text_span()
    sblob = storm.data[sraddr:sraddr + srsize]
    emit("## Storm#474（0x%x）：包装桩的被调实现前段" % STORM_COPY_474)
    emit("# 用途：用它对 [ebp+8]/[ebp+0xc]/[ebp+0x10] 的访问，核对 Game.dll 桩的实参序。")
    emit_func(emit, storm, sblob, svaddr, STORM_COPY_474, "Storm#474 0x%x" % STORM_COPY_474)

    emit("## Storm#263（0x%x）：单实参写全局" % STORM_SET_263)
    emit_func(emit, storm, sblob, svaddr, STORM_SET_263, "Storm#263 0x%x" % STORM_SET_263)

    emit("## 两个目标全局的文件后备")
    for va in (GLOBAL_BUF, GLOBAL_FLAG):
        rva = va - game.image_base
        emit("  0x%08x RVA=0x%x → %s" % (va, rva, backing(game, rva)))
    emit()

    emit("## 字节事实可读结论（不外推）")
    emit("  * 0x475b0 以 ecx→arg1、0x6fbb8328→arg2、0x104→arg3 调 Storm#474，并返回 0x6fbb8328。")
    emit("  * Storm#474 前段先把 [ebp+0xc] 写 0，故 arg2 是 dest；arg3 参与边界判断。")
    emit("  * arg1(ecx) 的选项号语义见 E-0039（`0x475b0=Storm!474` 取值包装）；本探针只证位置。")
    emit("  * 0x21080 把 ecx 存入全局 0x6fbb7ff8，随后调 0x497d0 与 Storm#263(0 或 3)。")
    emit("  * 0x6fbb8328 无文件后备（零填充缓冲）；0x6fbb7ff8 有初值。")
    emit()
    emit("## 未闭合（留给 REA job-e37-installroot.json）")
    emit("  1. arg1(ecx) 的语义已由 E-0039 定为选项号；本探针不独立复证选项表。")
    emit("  2. 0x20e20 调用 0x475b0 前的 ecx 现场未证；其 callers 需伪码。")
    emit("  3. Storm#474/263 的上游 API 名与语义未证（均仅序号导出）。")
    emit("  4. 因此不得据此实现「Game.dll 从注册表读 InstallPath」或任何回退序。")
    emit()

    text = "\n".join(lines) + "\n"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print("已写: %s" % OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
