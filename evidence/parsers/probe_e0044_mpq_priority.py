#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0044 零桥探针：Storm!266/268/293 开档面 + 档案表插入序 + Game.dll 开档参数普查。

只做长度精确线性解码与字节事实断言，不做语义命名推断：
  * Storm!266(0x22820) 开档：4 参/ret 0x10、name 非空检查(0x57)、
    CreateFileA 常量、0x25c 档案对象、arg2 存 +0x118、flags 位路径、0x20af0 收尾
  * Storm!268(0x22d20) 查/建档：3 返回码 0/1/2、0x1f850 查表、
    嵌套分支 +0x118 与 +0x110=0xffffffff
  * Storm!293(0x22ae0) 重开：5 参/ret 0x14、mode 由全局 0x1504c44c 与
    档案链头 0x150494bc 派生、268→0xff 判定→21610 关闭→266 重开、错误 0x3ee
  * 0x20af0 档案链表插入：按有符号 [node+0x118] 降序，哨兵 0x150494b8，
    链头 [0x150494bc]；查档 0x1f850 自链头沿 +0x4 走
  * Game.dll 0x20e20 开档参数：War3/War3X(idx 0/1)、idx 2 为 NULL 槽（循环跳过）、
    War3XLocal(idx 3)、War3Patch(idx 8, flags 6)；(teen) 命中后 253 关闭，
    tx.mpq/t.mpq 经 293 以 idx 0x12/0x13、flags 6 重开；仅 idx 0 失败致命

明确不结论：flags 各位的名称、+0x118 在嵌套档案上的二次含义、0x1f850 内部
查找算法（只证链头/后继遍历）、MPQ 内容覆盖的实际读取结果。

输出：evidence/summaries/e0044-mpq-priority.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
import probe_e0038_storm_registry as p                   # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0044-mpq-priority.txt"

STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

OPEN_266 = 0x22820
LOOKUP_268 = 0x22D20
REOPEN_293 = 0x22AE0
ARCHIVE_PARSE = 0x20AF0
FIND_FILE = 0x1F850

LIST_HEAD = 0x150494BC
LIST_SENTINEL = 0x150494B8
GLOBAL_MODE = 0x1504C44C
LOCK = 0x1504C2FC
MPQ_MAGIC = 0x1A51504D

GAME_OPEN_GATE = 0x20E20
GAME_THUNK_266 = 0x1205F8
GAME_THUNK_267 = 0x120604
GAME_THUNK_253 = 0x1205E0
GAME_THUNK_293 = 0x12060A

TABLE_A = 0x6FB59000
TABLE_B = 0x6FB59008
TABLE_TEEN = 0x6FB59024
STR_WAR3 = 0x6F950AE8
STR_WAR3X = 0x6F950AF4
STR_WAR3XLOCAL = 0x6F950B00
STR_WAR3_LOW = 0x6F950B10
STR_TX = 0x6F950B58
STR_T = 0x6F950B50
STR_PATCH = 0x6F950BA4
STR_TEEN = 0x6F950BB4

IMPORT_CREATEFILE = 0x15041158
IMPORT_ENTER_CS = 0x15041120
IMPORT_LEAVE_CS = 0x15041124

lines = []
checks = [0, 0]


def emit(s=""):
    lines.append(s)
    print(s)


def check(cond, msg):
    checks[0] += 1
    if cond:
        checks[1] += 1
    else:
        emit("  !! 断言失败: %s" % msg)
        raise SystemExit(1)


def at(d, va, mnem, args=None):
    if va not in d:
        return False
    _raw, m, a = d[va]
    return m == mnem and (args is None or a == args)


def must(d, va, mnem, args=None):
    check(at(d, va, mnem, args), "0x%x 应为 %s %s" % (va, mnem, args or ""))
    return d[va][2]


def calls_in(d):
    return [int(a, 16) for _va, (_r, m, a) in sorted(d.items())
            if m == "call" and a.startswith("0x")]


def dump(pe, d, title):
    slots = p.slot_labels(pe)
    emit("### %s" % title)
    for va in sorted(d):
        raw, m, a = d[va]
        note = ""
        if a.startswith("[0x") and a.endswith("]") and ", " not in a:
            note = slots.get(int(a[3:-1], 16), "")
        elif m in ("call", "jmp") and a.startswith("0x") and ", " not in a:
            t = int(a, 16)
            note = slots.get(t, "RVA 0x%x" % t)
        emit("  %06x  %-20s %-38s%s" % (va, raw, (m + " " + a).strip(),
                                        ("  ; " + note) if note else ""))
    emit()


def main():
    storm_path = CORPUS / "Storm.dll"
    game_path = CORPUS / "Game.dll"
    storm = Pe(storm_path)
    game = Pe(game_path)
    emit("# E-0044 Storm 开档面 266/268/293 + 档案表插入序 + Game.dll 参数普查（零桥）")
    emit("# probe_e0044_mpq_priority.py v1，确定性重生成，无时间戳。")
    emit()

    emit("## 身份")
    for pe, path, sha, name in ((storm, storm_path, STORM_SHA, "Storm.dll"),
                                (game, game_path, GAME_SHA, "Game.dll")):
        got = hashlib.sha256(pe.data).hexdigest()
        emit("  %s sha256=%s %dB image_base=0x%x" % (name, got, len(pe.data), pe.image_base))
        check(got == sha, "%s sha256 与基准一致" % name)
    emit()

    sv, sa, ss = storm.text_span()
    sblob = storm.data[sa:sa + ss]
    gv, ga, gs = game.text_span()
    gblob = game.data[ga:ga + gs]

    emit("## Storm 导出锚（序号→RVA，仅序号导出）")
    exp = storm.exports()["table"]
    for ordinal, rva in ((266, OPEN_266), (268, LOOKUP_268), (293, REOPEN_293)):
        got_rva, nm = exp[ordinal]
        emit("  #%d RVA=0x%x name=%r" % (ordinal, got_rva, nm))
        check(got_rva == rva and nm is None, "#%d 序号/RVA 固定" % ordinal)
    emit()

    d266 = p.cfg(sblob, sv, OPEN_266, LOOKUP_268)
    d268 = p.cfg(sblob, sv, LOOKUP_268, 0x23070)
    d293 = p.cfg(sblob, sv, REOPEN_293, LOOKUP_268)
    check(not any(x[1] == "??" for x in d266.values()), "266 无未解码字节")
    check(not any(x[1] == "??" for x in d268.values()), "268 无未解码字节")
    check(not any(x[1] == "??" for x in d293.values()), "293 无未解码字节")

    emit("## Storm!266 开档（0x22820..0x22880 入口段断言）")
    check(at(d266, 0x2287B, "ret", "0x10"), "266 ret 0x10")
    rets = [a for _v, (_r, m, a) in d266.items() if m == "ret"]
    check(rets and all(x == "0x10" for x in rets), "266 所有 ret 立即数 0x10")
    must(d266, 0x22840, "mov", "esi, [ebp+0x8]")
    must(d266, 0x22851, "movsx", "eax, byte [esi]")
    must(d266, 0x22856, "neg", "ecx")
    must(d266, 0x22858, "sbb", "ecx, ecx")
    must(d266, 0x2285E, "and", "ecx, eax")
    must(d266, 0x22864, "push", "0x57")
    must(d266, 0x22866, "call", "0x1d770")
    must(d266, 0x2286B, "xor", "eax, eax")
    emit("  # name==NULL 或 *name==0 → SetLastError(0x57) → 返回 0。")
    check(0x1D770 in calls_in(d266), "266 调 0x1d770(错误记录桩)")
    must(d266, 0x229E0, "mov", "eax, [ebp+0xc]")
    must(d266, 0x229E3, "mov", "[esi+0x118], eax")
    emit("  # arg2 存 [archive+0x118]（插入序键，见 0x20af0）。")
    must(d266, 0x229C1, "mov", "[esi+0x10c], eax")
    must(d266, 0x229D5, "sbb", "eax, eax")
    must(d266, 0x229D7, "and", "eax, 0x3")
    must(d266, 0x229DA, "mov", "[esi+0x110], eax")
    must(d266, 0x229ED, "mov", "[esi+0x110], 0x3")
    must(d266, 0x229F9, "movzx", "eax, byte ebx")
    must(d266, 0x229FC, "shr", "eax, 1")
    must(d266, 0x22A01, "mov", "[esi+0x110], eax")
    must(d266, 0x22A18, "and", "eax, 0x1")
    must(d266, 0x22A1D, "mov", "[esi+0x114], eax")
    must(d266, 0x22A0E, "mov", "eax, ebx")
    must(d266, 0x22A10, "shr", "eax, 0x2")
    must(d266, 0x22925, "test", "bl, 0x1")
    must(d266, 0x22928, "je", "0x22955")
    must(d266, 0x2292E, "push", "0xf")
    emit("  # flags bit0=1 且查找结果==0 → 0xf 失败返回。")
    must(d266, 0x2295F, "push", "0x80000000")
    must(d266, 0x2295D, "push", "0x1")
    must(d266, 0x22959, "push", "0x3")
    must(d266, 0x2296B, "call", "[0x15041158]")
    emit("  # CreateFileA(name, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, 0)。")
    must(d266, 0x22977, "cmp", "eax, 0xff")
    must(d266, 0x22985, "push", "0x25c")
    must(d266, 0x229BB, "mov", "eax, [ebp-0x10c]")
    must(d266, 0x229A6, "push", "0x104")
    must(d266, 0x22A61, "call", "0x20af0")
    must(d266, 0x22A6B, "mov", "esi, eax")
    emit("  # 066 返回 0x20af0 的结果（成功 1 / 头解析失败 0）。")
    dump(storm, {k: d266[k] for k in sorted(d266) if k <= 0x22930}, "266 入口段（0x22820..0x22930）")

    emit("## Storm!268 查/建档（0x22d20..0x2306a）")
    check(at(d268, 0x23066, "ret", "0x10"), "268 ret 0x10")
    rets = [a for _v, (_r, m, a) in d268.items() if m == "ret"]
    check(rets and all(x == "0x10" for x in rets), "268 所有 ret 0x10")
    for va, mnem, args in (
            (0x22D34, "mov", "esi, [ebp+0x14]"),
            (0x22D41, "mov", "edi, [ebp+0xc]"),
            (0x22D52, "movsx", "eax, byte [edi]"),
            (0x22D5D, "push", "0x57"),
            (0x22D7D, "call", "[0x15041120]"),
            (0x22DB6, "call", "0x1f850"),
            (0x22DC3, "cmp", "eax, 0x2"),
            (0x22DE3, "call", "[0x15041158]"),
            (0x22E09, "mov", "ecx, 0x150494cc"),
            (0x22E0E, "call", "0x20600"),
            (0x22E35, "call", "0x3a810"),
            (0x22E46, "mov", "[esi+0x110], ebx"),
            (0x22E51, "mov", "[esi+0x144], 0x1"),
            (0x22E5B, "mov", "[esi+0x14c], 0x0"),
            (0x22E65, "mov", "[eax], esi"),
            (0x22F59, "push", "0x122e"),
            (0x22F81, "call", "0x20600"),
            (0x22FD2, "mov", "[esi+0x110], 0xffffffff"),
            (0x22FDC, "mov", "[esi+0x118], ebx"),
            (0x23002, "mov", "ebx, 0x1"),
            (0x23024, "inc", "[eax+0x148]")):
        must(d268, va, mnem, args)
    check(d268[0x22DF9][2] == "ebx, 0x2" and d268[0x22E4C][2] == "ebx, 0x2",
          "268 两处成功码 2")
    check(d268[0x22E6C][1] == "xor" and d268[0x22E6C][2] == "ebx, ebx", "268 失败码 0")
    emit("  # 返回码：0 失败 / 2 文件或对象已就绪 / 1 新建嵌套档案。")
    emit("  # 嵌套分支置 [archive+0x110]=0xffffffff、[archive+0x118]=查表结果。")
    check(0x1F850 in calls_in(d268) and 0x20600 in calls_in(d268), "268 调 1f850/20600")

    emit("## Storm!293 重开（0x22ae0..0x22d1b）")
    check(at(d293, 0x22D1B, "ret", "0x14"), "293 ret 0x14")
    rets = [a for _v, (_r, m, a) in d293.items() if m == "ret"]
    check(rets and all(x == "0x14" for x in rets), "293 所有 ret 0x14")
    for va, mnem, args in (
            (0x22AF3, "mov", "ecx, [0x1504c44c]"),
            (0x22AFB, "test", "cl, 0x1"),
            (0x22B07, "cmovne", "eax, edx"),
            (0x22B14, "test", "cl, 0x2"),
            (0x22B19, "or", "eax, 0x2"),
            (0x22B1C, "mov", "edx, [0x150494bc]"),
            (0x22B22, "test", "edx, edx"),
            (0x22B26, "jne", "0x22b2f"),
            (0x22B28, "test", "ecx, ecx"),
            (0x22B2C, "or", "eax, 0x1"),
            (0x22B3B, "call", "0x22d20"),
            (0x22B40, "test", "eax, eax"),
            (0x22B62, "mov", "esi, [ebp-0x110]"),
            (0x22B68, "cmp", "[esi+0x110], 0xff"),
            (0x22B72, "call", "0x21610"),
            (0x22B93, "test", "al, 0x2"),
            (0x22B97, "or", "edx, 0x2"),
            (0x22BA0, "test", "ecx, ecx"),
            (0x22BAA, "or", "edx, 0x1"),
            (0x22BB6, "call", "0x1f030"),
            (0x22BC3, "call", "0x22820"),
            (0x22BE1, "test", "[eax+0xc], 0x1ff00"),
            (0x22BE8, "jcc32", "0x22cee"),
            (0x22BF7, "push", "0x25c"),
            (0x22C22, "call", "0x3a6c0"),
            (0x22C34, "push", "0x15043788"),
            (0x22C5F, "and", "eax, 0x1"),
            (0x22C75, "mov", "[ebx+0x118], eax"),
            (0x22CC6, "call", "0x20af0"),
            (0x22CD8, "mov", "eax, 0x1"),
            (0x22CF9, "call", "0x1d770"),
            (0x22D0C, "xor", "eax, eax"),
            (0x22D1B, "ret", "0x14")):
        must(d293, va, mnem, args)
    check(d293[0x22CF4][2] == "0x3ee", "293 冲突错误码 0x3ee")
    emit("  # 293 重开参数序：266(name=edi, arg2=[ebp+0x10], arg3=[ebp+0x14], out=[ebp+0x18])。")
    for va, mnem, args in ((0x22BBB, "push", "ebx"),
                           (0x22BBC, "push", "[ebp+0x14]"),
                           (0x22BBF, "push", "[ebp+0x10]"),
                           (0x22BC2, "push", "edi"),
                           (0x22BC3, "call", "0x22820")):
        must(d293, va, mnem, args)
    check(0x21610 in calls_in(d293) and 0x22820 in calls_in(d293), "293 调 21610/22820")
    dump(storm, d293, "293 全量（0x22ae0..0x22d1b）")

    emit("## Storm!0x20af0 档案链表插入（按 [node+0x118] 降序）")
    dins = p.cfg(sblob, sv, ARCHIVE_PARSE, 0x20EA0)
    check(not any(x[1] == "??" for x in dins.values()), "0x20af0 无未解码字节")
    check(at(dins, 0x20BF1, "ret", "0x8"), "0x20af0 ret 0x8")
    for va, mnem, args in (
            (0x20D7A, "mov", "edi, [0x150494bc]"),
            (0x20D80, "test", "edi, edi"),
            (0x20D84, "mov", "eax, [esi+0x118]"),
            (0x20D90, "cmp", "[edi+0x118], eax"),
            (0x20D96, "jle", "0x20da5"),
            (0x20D98, "mov", "edi, [edi+0x4]"),
            (0x20DA5, "mov", "edx, [esi]"),
            (0x20DD4, "test", "edi, edi"),
            (0x20DD6, "mov", "edx, 0x150494b8"),
            (0x20DDB, "cmovne", "edx, edi"),
            (0x20DDE, "mov", "ecx, [edx]"),
            (0x20DE0, "mov", "[esi], ecx"),
            (0x20DE2, "mov", "eax, [ecx+0x4]"),
            (0x20DE5, "mov", "[esi+0x4], eax"),
            (0x20DE8, "mov", "[ecx+0x4], esi"),
            (0x20DEB, "mov", "[edx], esi"),
            (0x20E6F, "mov", "eax, 0x1"),
            (0x20E96, "xor", "eax, eax")):
        must(dins, va, mnem, args)
    emit("  # 自 [0x150494bc] 起，边 [edi+0x118] <= 新键 即停；在哨兵 0x150494b8")
    emit("  # 或该节点之后做双向链拼接，故链表按键值降序，等键新节点排在旧节点之前。")
    emit("  # 成功返回 1，头解析/插入失败返回 0。")
    for va, mnem in ((0x20B59, "call"), (0x20B62, "cmp"), (0x20B9A, "cmp"), (0x20BF1, "ret")):
        check(va in dins and dins[va][1] == mnem, "0x20af0 关键点 0x%x" % va)
    check(dins[0x20B9A][2].endswith("0x1a51504d"), "MPQ 头魔数 0x1a51504d")
    emit("  # 头部读取 0x1000 字节并校验 'MPQ\\x1a'，失败走 0x1e480 + 0x8510006c。")
    dump(storm, {k: dins[k] for k in sorted(dins) if 0x20d7a <= k <= 0x20deb},
         "0x20af0 插入段（0x20d7a..0x20deb）")

    emit("## Storm!0x1f850 查档起点")
    dfind = p.cfg(sblob, sv, FIND_FILE, 0x1FA60)
    for va, mnem, args in (
            (0x1F89B, "mov", "esi, [0x150494bc]"),
            (0x1F8C8, "cmp", "[esi+0x258], 0x0"),
            (0x1F8DB, "mov", "eax, [esi+0x150]"),
            (0x1F99E, "mov", "esi, [esi+0x4]")):
        must(dfind, va, mnem, args)
    emit("  # 查找自链头 0x150494bc 起、沿 [node+4] 依次尝试，故键值降序=查找优先序。")
    emit()

    emit("## Game.dll 0x20e20 开档参数普查")
    dgate = p.cfg(gblob, gv, GAME_OPEN_GATE, 0x20F62)
    check(not any(x[1] == "??" for x in dgate.values()), "0x20e20 无未解码字节")
    for va, mnem, args in (
            (0x20E2E, "push", "0x6f950b80"),
            (0x20E33, "push", "0x6f950b94"),
            (0x20E38, "call", "0x12061c"),
            (0x20E3D, "test", "eax, eax"),
            (0x20E3F, "je", "0x20e47"),
            (0x20E41, "cmp", "[ebp-0x4], ebx"),
            (0x20E44, "setne", "ebx"),
            (0x20E47, "mov", "ecx, ebx"),
            (0x20E49, "call", "0x21080"),
            (0x20E4E, "cmp", "[ebp-0x4], 0x0"),
            (0x20E53, "je", "0x20e6a"),
            (0x20E55, "mov", "ecx, 0x4"),
            (0x20E5A, "call", "0x475b0"),
            (0x20E5F, "cmp", "byte [eax], 0x0"),
            (0x20E62, "je", "0x20e6a"),
            (0x20E64, "push", "eax"),
            (0x20E65, "call", "0x120616"),
            (0x20E70, "mov", "ecx, [esi*4+0x6fb59000]"),
            (0x20E77, "test", "ecx, ecx"),
            (0x20E79, "je", "0x20e98"),
            (0x20E83, "push", "0x2"),
            (0x20E85, "push", "esi"),
            (0x20E86, "push", "ecx"),
            (0x20E87, "call", "0x1205f8"),
            (0x20E90, "test", "esi, esi"),
            (0x20E92, "jcc32", "0x20f51"),
            (0x20EA0, "mov", "ecx, [esi*4+0x6fb59008]"),
            (0x20EA7, "test", "ecx, ecx"),
            (0x20EA9, "je", "0x20ebf"),
            (0x20EB3, "push", "0x2"),
            (0x20EB5, "lea", "eax, [esi+0x2]"),
            (0x20EBA, "call", "0x1205f8"),
            (0x20ECA, "push", "0x6"),
            (0x20ECC, "push", "0x8"),
            (0x20ECE, "push", "0x6f950ba4"),
            (0x20ED3, "call", "0x1205f8"),
            (0x20EE3, "push", "0x6f950bb4"),
            (0x20EE8, "call", "0x120604"),
            (0x20EF5, "call", "0x1205e0"),
            (0x20F14, "push", "0x6"),
            (0x20F16, "lea", "eax, [esi+0x12]"),
            (0x20F1A, "push", "ecx"),
            (0x20F1B, "push", "0x0"),
            (0x20F1D, "call", "0x12060a"),
            (0x20F42, "call", "0x21140"),
            (0x20F47, "mov", "eax, 0x1"),
            (0x20F51, "mov", "ecx, 0x3"),
            (0x20F56, "call", "0x277c0")):
        must(dgate, va, mnem, args)
    emit("  # #266(name, idx, flags, &slot)：第一表 idx=0/1、flags=2；")
    emit("  # 两循环均先 test ecx,ecx; je 跳过 NULL 槽，故第二表 idx=2 不调 #266，")
    emit("  # 实际开 idx=3=War3XLocal.mpq（flags=2）；War3Patch idx=8、flags=6。")
    emit("  # #267(\"(teen)\",&out) 命中 → #253(out) 关闭 → 循环 idx 0x12/0x13、flags=6 走 #293。")
    emit("  # 仅第一档 idx=0 的 #266 返回 0 才致命（0x277c0(3)），其余失败静默。")
    site_counts = {}
    for c in calls_in(dgate):
        site_counts[c] = site_counts.get(c, 0) + 1
    check(site_counts.get(GAME_THUNK_266) == 3, "Game 0x20e20 内 #266 调用点 3 处（循环各 1 + Patch 1）")
    check(site_counts.get(GAME_THUNK_293) == 1, "Game 0x20e20 内 #293 调用 1 处")
    check(site_counts.get(GAME_THUNK_267) == 1 and site_counts.get(GAME_THUNK_253) == 1,
          "Game 0x20e20 内 #267/#253 各 1 处")
    # 仅 idx=0 失败致命：判断点在第一档循环
    must(dgate, 0x20E8C, "test", "eax, eax")
    must(dgate, 0x20E8E, "jne", "0x20e98")
    check(p.cstr(game, 0x6F950B80) == "Allow Local Files", "0x6f950b80 文本")
    check(p.cstr(game, 0x6F950B94) == "Warcraft III", "0x6f950b94 文本")
    emit("  # 前段实参流（字节级）：#423(\"Warcraft III\",\"Allow Local Files\",0,&[ebp-4])")
    emit("  # → test eax / cmp [ebp-4],ebx / setne bl → ecx=bl → 0x21080（bool 经 ECX 传入）；")
    emit("  # 再 cmp [ebp-4],0 → 命中才 mov ecx,4 → 0x475b0（-datadir 槽 4）→ 非空 → #270。")
    emit()

    emit("## Game.dll 0x21080 / 0x475b0 桩（REA 伪码缺参，以字节定实参）")
    dset = p.cfg(gblob, gv, 0x21080, 0x210A0)
    for va, mnem, args in (
            (0x21080, "mov", "[0x6fbb7ff8], ecx"),
            (0x21086, "call", "0x497d0"),
            (0x2108B, "mov", "eax, [0x6fbb7ff8]"),
            (0x21090, "neg", "eax"),
            (0x21092, "sbb", "eax, eax"),
            (0x21094, "and", "eax, 0x3"),
            (0x21097, "push", "eax"),
            (0x21098, "call", "0x1205ec"),
            (0x2109D, "ret", "")):
        must(dset, va, mnem, args)
    dcopy = p.cfg(gblob, gv, 0x475B0, 0x475C6)
    for va, mnem, args in (
            (0x475B0, "push", "0x104"),
            (0x475B5, "push", "0x6fbb8328"),
            (0x475BA, "push", "ecx"),
            (0x475BB, "call", "0x1206ee"),
            (0x475C0, "mov", "eax, 0x6fbb8328"),
            (0x475C5, "ret", "")):
        must(dcopy, va, mnem, args)
    emit("  # 0x21080: DAT_6fbb7ff8=ECX; 0x497d0(); Storm#263(-(DAT!=0)&3)。")
    emit("  # 0x475b0: 压栈 0x104、&DAT_6fbb8328、ECX(=选项号 4) → Storm#474；返回 &DAT_6fbb8328。")
    emit()

    emit("## Game.dll 开档表内容（VA + 字符串）")
    gbase = game.image_base
    def rd32(va):
        return struct.unpack_from("<I", game.data, game.off(va - gbase))[0]
    def cstr(va):
        return p.cstr(game, va)
    rows = [
        (TABLE_A + 0, STR_WAR3, "War3.mpq"),
        (TABLE_A + 4, STR_WAR3X, "War3X.mpq"),
        (TABLE_B + 0, 0, None),
        (TABLE_B + 4, STR_WAR3XLOCAL, "War3XLocal.mpq"),
        (TABLE_TEEN + 4, STR_T, "t.mpq"),
        (TABLE_TEEN + 8, STR_TX, "tx.mpq"),
    ]
    for cell, sva, text in rows:
        got = rd32(cell)
        emit("  [0x%x] = 0x%x %r" % (cell, got, cstr(got) if got else None))
        check(got == sva, "[0x%x] 指向 0x%x" % (cell, sva))
        if sva:
            check(cstr(got) == text, "0x%x 文本为 %r" % (got, text))
    for i, sva in enumerate((0x6FBB7FE0, 0x6FBB7FE4, 0x6FBB7FE8, 0x6FBB7FEC)):
        cell = 0x6FB59030 + 4 * i
        got = rd32(cell)
        emit("  [0x%x] = 0x%x（槽缓冲指针）" % (cell, got))
        check(got == sva, "[0x%x] 槽缓冲 0x%x" % (cell, sva))
    check(cstr(STR_PATCH) == "War3Patch.mpq", "War3Patch 文本")
    check(cstr(STR_TEEN) == "(teen)", "(teen) 文本")
    emit("  # 勘误：开档表第二档 0x6fb59008 的 idx2 槽为 NULL，本闸只开")
    emit("  # War3XLocal.mpq(idx3)；War3_low/_med 等指针存在于 0x6fb59010.. 但本闸不读。")
    emit()

    emit("## 覆盖方向（由上述字节事实直接得出，不外推）")
    emit("  1. 266 把 arg2 存 [archive+0x118]；Game.dll 传 idx=0/1/3/8")
    emit("     （idx2 为 NULL 槽被循环跳过），293 重开传 idx=0x12/0x13（arg3）。")
    emit("  2. 0x20af0 按有符号 [node+0x118] 降序插入；查档 0x1f850 自链头顺序尝试。")
    emit("  3. 故 (teen) 命中时：tx.mpq(0x13) → t.mpq(0x12) → War3Patch.mpq(8) →")
    emit("     War3XLocal(3) → War3X(1) → War3(0)。")
    emit("  4. (teen) 未命中时：War3Patch.mpq(8) 先于三个已开基础档。")
    emit("  5. 等键新档案排在旧档案之前（cmp 用 jle 停，新节点插在旧节点前）。")
    emit()

    emit("## 未闭合")
    emit("  1. flags 各位（1/2/4）的语义命名未证；仅记录取值与分支。")
    emit("  2. 293 嵌套分支 [archive+0x118] 的二次含义（266 侧为序键，268/293 嵌套侧")
    emit("     由查表 0x1f850 出参写入）未统一，须单独取证。")
    emit("  3. 0x1f850 内部查找/路径拼接算法（前缀 +0x154、+0x258 状态）未逐支解。")
    emit("  4. MPQ 内容实际读取时的覆盖结果未运行验证；本探针只证表序与调用参数。")
    emit()
    emit("# 断言 %d/%d 通过" % (checks[1], checks[0]))
    check(checks[1] == checks[0], "全部断言通过")

    text = "\n".join(lines) + "\n"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print("已写: %s" % OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
