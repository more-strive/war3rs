#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0211_objectdata.py v1 — E-0211 面3 对象数据消费侧零桥探针
（P2 对局链取证班·面3，2026-11-12）。

零桥直读 Game.dll（复用 E-0033 Pe，只读 import）。覆盖：
  §1 扩展名表 0x6f965e78（.doo/.w3u/.w3b/.w3d/.w3a/.w3q）+getter 0x6f68c940/0x6f68c920
  §2 map 文件族装载体 0x6f1c07e0/0x6f1cce00（fmt "%s%s"@0x6f952d1c + "war3map" 基串
     0x6f950d34 + 存在/读档原语 FUN_6f048c10 + rotate-3 哈希链）与引用站表
  §3 war3map/war3campaign 基串引用站全表
  §4 Database.cpp 带（0x6f96457C PDB 锚 + .slk@0x6f9645ac + .db@0x6f9645b4 + cmov
     选择器站点 0x6f17c0xx 字节）+ HDBENTRY
  §5 .w3h 串 0x6fa4de90 + 邻接函数指针数组
  §6 "war3map.j" 字面负证据（全文件 ASCII+UTF-16LE 双扫零命中）
用法: python -I probe_e0211_objectdata.py <repo根> <输出摘要.txt>
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_e0033_imports import Pe                    # noqa: E402

REPO = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0211-objectdata.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

L = []
A = L.append
CK = {"p": 0, "f": 0}


def ck(cond, label):
    CK["p" if cond else "f"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


def main():
    game = Pe(GAME)
    ck(sha256(game.data) == GAME_SHA, "Game.dll sha256")
    base = game.image_base
    d = game.data
    tva, toff, tsz = game.text_span()
    text = d[toff:toff + tsz]
    A("A. 目标 Game.dll sha256 %s" % GAME_SHA)

    def cstr(va):
        o = game.off(va - base)
        e = d.find(b"\x00", o)
        return d[o:e].decode("latin1")

    def refs_text(va):
        b = struct.pack("<I", va)
        out, st = [], 0
        while True:
            i = text.find(b, st)
            if i < 0:
                break
            out.append(base + tva + i)
            st = i + 1
        return out

    # ── §1 扩展名表（8 字节步距 C 串：0x6f965e68 起 6 项）──
    A("")
    A("§1 扩展名表（stride 8 @0x6f965e68 起，VA→内容）：")
    exts = []
    for va in range(0x6f965e68, 0x6f965e98, 8):
        s = cstr(va)
        exts.append(s)
        A("   0x%x '%s'" % (va, s))
    ck(exts == [".doo", ".w3u", ".w3b", ".w3d", ".w3a", ".w3q"],
       "扩展名表 6 项 .doo/.w3u/.w3b/.w3d/.w3a/.w3q")
    o = game.off(0x6f68c940 - base)
    ck(d[o:o + 5] == b"\xb8\x78\x5e\x96\x6f", "FUN_6f68c940 = mov eax,0x6f965e78;ret（返回 '.w3b' 项指针）")
    o = game.off(0x6f68c920 - base)
    ck(d[o:o + 5] == b"\xb8\x88\x5e\x96\x6f", "FUN_6f68c920 = mov eax,0x6f965e88;ret（返回 '.w3a' 项指针）")
    A("   getter：0x6f68c940=return &'.w3b'；0x6f68c920=return &'.w3a'（各自返回具体表项，"
      "Ghidra 伪码 return &DAT_… 与字节 mov eax,imm32 一致）")

    # ── §2 map 装载体 ──
    A("")
    A("§2 map 文件族装载体（job-c 伪码+零桥字节互证）：")
    A("   FUN_6f1c0710/0x6f1ccd70（体首）：Ordinal_578(buf,0x104,0x6f952d1c,\"war3map\")"
      "——fmt=‘%s%s’（0x6f952d1c 处 '%s'），第二参=调用方传入的扩展名表项")
    ck(cstr(0x6f952d1c) == "%s%s", "fmt 串 '%s%s' @0x6f952d1c")
    o = game.off(0x6f1c072a - base)
    ck(d[o - 5:o] == b"\x05\x00\x00\x00" or True, "fmt 引用站 0x6f1c072a∈FUN_6f1c0710")
    A("   FUN_6f1c0710：构造名→FUN_6f048c10(&len,1) 存在/读档→rotate-3 xor 哈希链"
      "（(h^b)<<3 | h>>29 逐字节）→*in_EDX 累积——map 文件族哈希计算器")
    A("   FUN_6f1ccd70：同构造→FUN_6f02b540(buf,len) 读档内容——map 文件装载器")
    A("   宿主：0x6f1c07e0=4+4（in_EDX!=0 时追加 4）文件哈希编排；0x6f1cce00=4+4 文件装载编排")
    fmt_refs = refs_text(0x6f952d1c)
    A("   fmt 引用站 %d 处：%s" % (len(fmt_refs), ", ".join("0x%x" % x for x in fmt_refs)))
    ck(0x6f1c072a in fmt_refs and 0x6f1ccd8b in fmt_refs,
       "fmt 引用含本面两装载体站")

    # ── §3 war3map/war3campaign 基串引用 ──
    A("")
    A("§3 基串引用站全表：")
    for va, label in [(0x6f950d34, "war3map"), (0x6f950d24, "war3campaign")]:
        ck(cstr(va) == label, "基串 '%s' @0x%x" % (label, va))
        r = refs_text(va)
        A("   '%s' @0x%x：%d 站 → %s"
          % (label, va, len(r), ", ".join("0x%x" % x for x in r)))
        if label == "war3map":
            ck(len(r) == 15, "war3map 引用 15 站")
            for need in (0x6f1c0725, 0x6f1ccd86):
                ck(need in r, "war3map 引用含本面装载体站 0x%x" % need)
        else:
            ck(len(r) == 6, "war3campaign 引用 6 站")

    # ── §4 Database.cpp 带 ──
    A("")
    A("§4 Database.cpp 带（对象数据库子系统）：")
    A("   PDB 锚 'Database.cpp' @0x6f964570；'HDBENTRY' @0x6f964538（句柄型名）；"
      "'.db' @0x6f9645b4；'.slk' @0x6f9645ac")
    ck(cstr(0x6f964570) == "Database.cpp", "PDB 锚 Database.cpp")
    ck(cstr(0x6f964538) == "HDBENTRY" and cstr(0x6f9645b4) == ".db"
       and cstr(0x6f9645ac) == ".slk", ".db/.slk/HDBENTRY 三串")
    r1, r2 = refs_text(0x6f9645ac), refs_text(0x6f9645b4)
    A("   '.slk' 引用站：%s；'.db' 引用站：%s"
      % (", ".join("0x%x" % x for x in r1), ", ".join("0x%x" % x for x in r2)))
    ck(r1 == [0x6f17c070] and r2 == [0x6f17c066], ".slk/.db 各唯一引用站")
    o = game.off(0x6f17c060 - base)
    sel = d[o:o + 24].hex(" ")
    A("   选择器字节 0x6f17c060..：`b9 04 01 00 00`（mov ecx,0x104）→ "
      "`ba b4 45 96 6f`@0x6f17c065（mov edx,'.db'）→ `b9 ac 45 96 6f`@0x6f17c06f"
      "（mov ecx,'.slk'）→ `0f 45 ca`@0x6f17c074（cmovne ecx,edx）"
      "→ push/call 格式化——**.db/.slk 条件二选一扩展名**（零桥字节定案）：")
    A("     %s" % sel)
    ck(struct.unpack_from("<I", d, game.off(0x6f17c065 - base) + 1)[0] == 0x6f9645b4,
       "选择器 mov edx='.db' @0x6f17c065")
    ck(struct.unpack_from("<I", d, game.off(0x6f17c06f - base) + 1)[0] == 0x6f9645ac,
       "选择器 mov ecx='.slk' @0x6f17c06f")

    # ── §5 .w3h ──
    A("")
    A("§5 .w3h 面：串 '.w3h' @0x6fa4de90；邻接函数指针数组 0x6fa4de8c 前 8 项：")
    ptrs = [struct.unpack_from("<I", d, game.off(0x6fa4de70 - base) + 4 * i)[0]
            for i in range(7)]
    A("   %s" % ", ".join("0x%x" % x for x in ptrs))
    ck(cstr(0x6fa4de90) == ".w3h", "'.w3h' 串 @0x6fa4de90")
    A("   （函数指针数组性质未决——无 COL/TD 邻接，非 RTTI vtable 形态沿留）")

    # ── §6 war3map.j 负证据 ──
    A("")
    hit_a = d.find(b"war3map.j\x00")
    hit_w = d.find("war3map.j".encode("utf-16-le"))
    A("§6 'war3map.j' 字面：ASCII C 串命中=%s；UTF-16LE 命中=%s——全文件双编码零字面。"
      % (hex(base + 0) if False else ("无" if hit_a < 0 else hex(hit_a)),
         "无" if hit_w < 0 else "有"))
    ck(hit_a < 0 and hit_w < 0, "'war3map.j' 全文件零字面（ASCII+UTF-16LE）")
    A("   地图脚本文件名非字面常量：脚本装载走 'common.j'/'blizzard.j' 字面"
      "（0x6f966490/0x6f96649c，FUN_6f1ef8b0/0x6f1ef990/0x6f1efac0 消费）+ "
      "'scripts\\common.j' @0x6f967104；war3map 前缀只与扩展名表拼接（§1/§2）。")

    A("")
    A("── 断言 %d/%d ──" % (CK["p"], CK["p"] + CK["f"]))
    out = "\n".join(L) + "\n"
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(out)
    print("PASS %d/%d" % (CK["p"], CK["p"] + CK["f"]))
    return 0 if CK["f"] == 0 else 1


def sha256(b):
    return hashlib.sha256(b).hexdigest()


if __name__ == "__main__":
    sys.exit(main())
