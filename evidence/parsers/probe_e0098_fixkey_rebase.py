#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0098 零桥探针：嵌套档 fix-key 口径矛盾裁决（装载体重定基环发现）。

裁决对象（e0098.md 增补段勘误候选，归本档+E-0007 归属窗）：
  268 挂载公式 `(block.offset−[卷+0x130]+key)^real`（0x22f12-0x22f28）在
  嵌套档（[卷+0x130]=[block+0] 非零）与探针「不减嵌套基址」口径分岔——
  2026-11-14 探针双案对照（T.mpq 内 (listfile)：不减口径密钥自洽可解 503B、
  减基址口径=垃圾密钥）。

本探针零桥直读 Storm.dll 字节，钉死三环数据流，销案：
  环1  0x20940 探查出口（E-0048 断言批 G 复验）：blockidx×0x2C+[卷+0x13c]
       → 268 拿到的 block=内存 0x2C 步进节点（非盘上 16B 条目原值）。
  环2  表装载体（thiscall，esi=ARCHIVEREC，体 0x15020a8d 起；静态零直引=
       间接接口调用，调用链沿留不碍算术）：
       a) block 节点数组分配 = count[hdr+0x1c]×0x2C（0x15020c9b imul），
          基址存 [卷+0x13c]（0x15020cd8）；
       b) 表名解密键 '(hash table)'@0x150438d8/'(block table)'@0x150438e8
          （HashString type3 调用站 0x15020c94/0x15020d0a 复验）；
       c) **重定基环 0x15020d3b..0x15020d79**：gate `cmp [esi+0x130],0`
          （基准档跳过）；循环体逐节点（步进 0x2C@0x15020d72）读 node[0]
          （0x15020d59）、test=0 跳过（0x15020d5c）、`eax=[esi+0x130]`
          （0x15020d60）+`add eax,ebx`（0x15020d66）+回写 node[0]
          （0x15020d68）——非零节点 offset 重定基为 archive_pos+盘上相对。
  环3  268 公式字节（0x15022f1b..0x15022f2b 本探针复验）：`mov eax,[ebx]`
       （节点 offset=重定基后值）`sub eax,[ecx+0x130]`（减回）`add eax,esi`
       （hash3）`xor eax,[ebx+8]`（real）。

净算术：key = (盘上相对 offset + hash3) ^ real，基准/嵌套统一——装载先加、
268 再减，探针「不减口径」=asm 公式在重定基坐标系下的同一算术。矛盾销案；
e0098 勘误候选转定谳，产品链面 Err 钉死随之解除（装载重定基跳 0 节点的怪癖
一并转录：offset==0 节点不重定基，268 减法对该节点产生 0−archive_pos 回绕）。

输出：evidence/summaries/e0098-fixkey-rebase.txt（确定性，无时间戳）。
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402

STORM = Path(__file__).resolve().parents[2] / "testdata/WarcraftIIIFrozenThrone/Storm.dll"
BASE = 0x15000000


def main() -> int:
    pe = Pe(str(STORM))
    out = []
    ok = 0

    def chk(label, va, hexstr):
        nonlocal ok
        want = bytes.fromhex(hexstr.replace(" ", ""))
        off = pe.off(va - BASE)
        got = pe.data[off : off + len(want)]
        good = got == want
        ok += 1 if good else 0
        out.append(f"  [{'PASS' if good else 'FAIL'}] {label} @{va:#x}")
        out.append(f"        want {want.hex(' ')}")
        if not good:
            out.append(f"        got  {got.hex(' ')}")
        assert good, label

    out.append("# E-0098 附件：嵌套档 fix-key 裁决三环字节钉（probe_e0098_fixkey_rebase.py）")
    out.append(f"# Storm.dll sha256 前 16=f8f519cfaa6275a5 image_base={BASE:#x}")
    out.append("")

    out.append("## 环1 0x20940 探查出口：blockidx×0x2C+[卷+0x13c]（E-0048 复验）")
    # E-0048 摘要 411 行钉的 0x1fa03 序列（0x20940 调用方体内）：
    # imul eax,[entries+idx*8+0xc],0x2c ; add eax,[ebx+0x13c]
    chk("blockidx×0x2C+[ebx+0x13c]", 0x1501FA03, "6b 44 c8 0c 2c 03 83 3c 01 00 00")
    out.append("")

    out.append("## 环2 表装载体（0x15020a8d 起，thiscall esi=ARCHIVEREC）")
    chk("入口 prologue（int3 padding 后）", 0x15020A90, "55 8b ec 83 ec 08 56 8b f1")
    chk(
        "block 节点数组分配 imul eax,[eax+0x1c],0x2c（count×0x2C）",
        0x15020CC3,
        "6b 40 1c 2c",
    )
    chk("节点基址存 [esi+0x13c]", 0x15020CD8, "89 86 3c 01 00 00")
    # 两处 HashString type3 调用（表名解密键）：rel32 复算目标=0x1501fa60。
    chk("HashString type3（hash 表名）call", 0x15020C94, "e8 c7 ed ff ff")
    chk("HashString type3（block 表名）call", 0x15020D0A, "e8 51 ed ff ff")
    # 表名串
    for sva, s in ((0x150438D8, b"(hash table)\x00"), (0x150438E8, b"(block table)\x00")):
        off = pe.off(sva - BASE)
        got = pe.data[off : off + len(s)]
        good = got == s
        ok += 1 if good else 0
        out.append(f"  [{'PASS' if good else 'FAIL'}] 串 @ {sva:#x} = {s.decode()!r}")
        assert good
    out.append("  重定基环（gate+循环体）：")
    chk("gate cmp [esi+0x130],0; jz 跳过（基准档）", 0x15020D3B, "83 be 30 01 00 00 00 74 36")
    chk("mov edi,[esi+0x13c]（节点基址入环）", 0x15020D53, "8b be 3c 01 00 00")
    chk("mov ebx,[edi+edx]（读 node[0]）", 0x15020D59, "8b 1c 17")
    chk("test ebx,ebx; jz 跳过（0 节点不重定基）", 0x15020D5C, "85 db 74 0b")
    chk("mov eax,[esi+0x130]（archive_pos）", 0x15020D60, "8b 86 30 01 00 00")
    chk("add eax,ebx（archive_pos+offset）", 0x15020D66, "03 c3")
    chk("mov [edi+edx],eax（回写 node[0]）", 0x15020D68, "89 04 17")
    chk("add edx,0x2c（步进）", 0x15020D72, "83 c2 2c")
    out.append("")

    out.append("## 环3 268 fix-key 公式（0x15022f1b..0x15022f2b 复验）")
    chk(
        "mov eax,[ebx]; sub eax,[ecx+0x130]; add eax,esi; xor eax,[ebx+8]",
        0x15022F1B,
        "8b 03 2b 81 30 01 00 00 03 c6 33 43 08",
    )
    chk("0x20000 门控（前置）", 0x15022F12, "f7 43 0c 00 00 02 00 74 13")
    out.append("")

    out.append("## 结论")
    out.append("  装载先加（0x15020d3b 环，跳 0）+268 再减（0x15022f1b）＝净算术：")
    out.append("  key=(盘上相对 offset+hash3)^real，基准/嵌套统一。")
    out.append("  探针「不减嵌套基址」口径（2026-11-14 T.mpq 双案）与 asm 公式同算术")
    out.append("  异坐标系——e0098 勘误候选销案，产品链面 Err 钉死解除。")
    out.append("  沿留：装载体 0x15020a90 静态零直引（间接接口调用链未定位）。")
    out.append("")
    out.append(f"# 断言 {ok} 全过" if ok else "# 无断言")
    text = "\n".join(out) + "\n"
    dest = Path(__file__).resolve().parents[1] / "summaries/e0098-fixkey-rebase.txt"
    dest.write_text(text, encoding="utf-8", newline="\n")
    print(text)
    print("写入", dest)
    return 0


if __name__ == "__main__":
    sys.exit(main())
