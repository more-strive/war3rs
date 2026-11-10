#!/usr/bin/env python3
"""E-0066：FDF 属性派发机制定案——每型 0x430 行结构 + 170 条静态注册表 + 属性环全解。

前情（查库结论）：
  - E-0062 未决③「6 处理器块内属性逐名处理」——本刀收口其机制层；
  - E-0016「终哨 {0,0x189}@0x6f956ff0」与 E-0019/E-0030「0x189 语义」未决——本刀勘误闭合：
    0x6f956ff0 不是类型注册表终哨，是**属性静态注册表首条**；
  - E-0027「+0x48 位掩码」类型相容判据在此获得第二消费点（建表过滤位）。

事实链（零桥本地 + 2 个 --calls raw）：
  1. Frame 语句处理器（FUN_6f07c2b0，e57a raw）尾段：expect '{' → 从
     `DAT_6fbb898c + 4 + 类型id×0x430` 拷 0x101 dword（=count+4×64 数组）→
     `while(token && FUN_6f0785b0(...))` 属性环。
  2. FUN_6f0785b0（job-29a6 raw 伪码）：token==0x7d('}') 退出；每型哈希查
     （行+0x424 桶/+0x42c 掩码）→ 全局兜底表 DAT_6fbb906c/9074 → 节点+0x18
     处理器(param_2,frame,param_5)；未命中报 "token \\"%s\\" invalid for given
     frame type!" 返 0 终止。
  3. FUN_6f07ac70 = 每型行惰性初始化器（E-0019「默认槽消费方」身份修正）：
     行+0==0 则走静态表 **0x6f956ff0 ×170 条 ×0x14B** `{bit,token,fnA,valB,valC}`，
     以帧 +0x48 相容掩码 `test (1<<(bit&31))` 过滤，命中者 GetOrAdd 进行内哈希
     （fnA→node+0x18）并append四并行数组（token→+0x8 / valC→+0x108 /
     valB→+0x208 / 0→+0x308，各 64 槽，count@+0x4 上限 0x40）。
  4. 表首条 {bit=0, token=0x189, fn=0x6f073bc0(默认工厂)}。
  5. 全局兜底表 0x6fbb906c/9074 仅读侧 xref（FUN_6f0785b0 内）——填充经对象
     间接未定位（未决）。

输出：evidence/summaries/e0066-attr-dispatch.txt（确定性，无时间戳）。
用法：python -I evidence/parsers/probe_e0066_attr_dispatch.py
"""

import json
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.path.insert(0, str(Path(__file__).resolve().parent))

import probe_e0051_inherits_apply as p51  # noqa: E402
import probe_e0046_boot_outer as p49  # noqa: E402

OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0066-attr-dispatch.txt"
RAW_29A6 = Path(__file__).resolve().parents[1] / "raw" / "out-20261110133032-job-29a6.json"
STATIC = 0x6F956FF0
N_ENTRIES = 170


def main():
    p = p51.Probe()
    lines = []
    emit = lines.append

    emit("# E-0066：FDF 属性派发机制定案——每型行结构 + 170 条静态注册表 + 属性环")
    emit("# 目标：Game.dll sha256 %s" % p51.SHA)
    emit("# 解码器：E-0034(含 E-0044 增补) → E-0035 → E-0049 并集（复用 probe_e0051.Probe）")
    emit("")

    # ---- 1. 属性环核心（raw 伪码全文摘录）----
    emit("## 一、属性环核心 FUN_6f0785b0（job-29a6 raw 伪码全文）")
    j = json.loads(RAW_29A6.read_text(encoding="utf-8"))
    for r in j["results"]:
        if r["call"]["tool"] == "procedure_pseudo_code":
            d = json.loads([c for c in r["result"]["content"] if c.get("text")][0]["text"])
            nr = d["normalized_result"]
            pc = nr if isinstance(nr, str) else nr.get("pseudocode", "")
            for ln in pc.splitlines():
                if ln.strip():
                    emit("    | " + ln.strip())
            break
    emit("")
    emit("  解读：token=='}'(0x7d) 退出；每型表行= DAT_6fbb898c + frame类型id(+0x2c)*0x430；")
    emit("  行+0x424 桶数组 / +0x42c 掩码（0xc 步长链，node+0==token 命中）；")
    emit("  未命中 → 全局兜底 DAT_6fbb906c(桶)/DAT_6fbb9074(掩码)；命中 → FUN_6f078700 前置检查")
    emit("  → node[6](+0x18) 处理器(param_2, frame, param_5)；双未命中 → 错误串")
    emit("  \"(%s//%d) Error, token \\\"%s\\\" invalid for given frame type!\" 返 0 终止块。")
    emit("")

    # ---- 2. 惰性初始化器（本地反汇编关键段断言）----
    emit("## 二、每型行惰性初始化器 FUN_6f07ac70（本地反汇编，关键锚断言）")
    cur = 0x6F07AC70 - p.pe.image_base - p.vaddr
    ins = []
    for _ in range(80):
        a = p.pe.image_base + p.vaddr + cur
        n, mnem, args = p49.decode_one46(p.blob, cur, a)
        ins.append((a, mnem, args))
        cur += n
        if mnem == "ret":
            break
    txt = ["%08x %-6s %s" % (a, m, args) for a, m, args in ins]
    for ln in txt:
        emit("  " + ln)
    joined = "\n".join(txt)
    for anchor in ("imul   edx, ecx, 0x430", "add    edx, [0x6fbb898c]",
                   "mov    edi, 0x6f956ffc", "mov    [ebp-0x8], 0xaa",
                   "add    edi, 0x14", "mov    [eax+0x18], ecx",
                   "mov    [edx], 0x1"):
        assert anchor in joined, "锚缺失: " + anchor
    emit("")
    emit("  解读：edi 起于 0x6f956ffc（=静态表 0x6f956ff0 + 0xc，字段以 edi±偏移读）；")
    emit("  计数 0xaa=170 条、步进 0x14=20B；[ebp+8]=帧 +0x48 相容掩码，")
    emit("  `test mask, 1<<(bit&31)` 过滤（bit>31 经 shl cl 截断别名）；命中 → FUN_6f07b040")
    emit("  GetOrAdd(token)：node+0=token、node+0x18=条目+8(fnA)；append 四并行数组：")
    emit("  token→行+0x8、条目+0x10(valC)→行+0x108、条目+0xc(valB)→行+0x208、0→行+0x308；")
    emit("  count@行+0x4 上限 0x40=64；建毕行+0=1。")
    emit("")

    # ---- 3. 每型行布局 ----
    emit("## 三、每型行布局（0x430B，运行时区 DAT_6fbb898c 指向的数组）")
    emit("| 偏移 | 尺寸 | 内容 |")
    emit("|---|---|---|")
    emit("| +0x000 | 4 | 已建标志 |")
    emit("| +0x004 | 4 | 计数（≤64） |")
    emit("| +0x008 | 0x100 | 数组1：token[64] |")
    emit("| +0x108 | 0x100 | 数组2：条目+0x10 值[64] |")
    emit("| +0x208 | 0x100 | 数组3：条目+0xc 值[64] |")
    emit("| +0x308 | 0x100 | 数组4：恒 0[64] |")
    emit("| +0x408 | 0x1c | 哈希表头（桶+0x424@、掩码+0x42c@） |")
    emit("| +0x424 | 4 | 桶数组指针 |")
    emit("| +0x428 | 4 | — |")
    emit("| +0x42c | 4 | 掩码 |")
    emit("")
    emit("  Frame 语句处理器（e57a raw FUN_6f07c2b0 尾段）拷贝 +4..+0x408 恰 0x101 dword")
    emit("  = count+数组1..4 的栈副本（消费方未证，未决）。")
    emit("")

    # ---- 4. 静态表全量 ----
    emit("## 四、静态注册表全量（0x6f956ff0 ×170 ×0x14B，档内直读）")
    emit("  条目 {bit, token, fnA(+8→node+0x18), valB(+0xc→数组3), valC(+0x10→数组2)}")
    off = p.pe.off(STATIC - p.pe.image_base)
    entries = []
    for i in range(N_ENTRIES):
        entries.append(struct.unpack_from("<IIIII", p.pe.data, off + 20 * i))
    n_bit31 = sum(1 for e in entries if e[0] <= 31)
    n_bit32 = sum(1 for e in entries if e[0] == 32)
    n_fn_text = sum(1 for e in entries if e[2] == 0 or p.is_text(e[2]))
    assert n_fn_text == N_ENTRIES, "fnA 越界条目存在"
    assert n_bit31 + n_bit32 == N_ENTRIES, "bit>32 条目存在"
    emit("  健全性：fnA 全部为 .text 地址或 0（170/170）；bit≤31 者 %d 条、bit==32 者 %d 条（shl cl&31 别名位 0）。"
         % (n_bit31, n_bit32))
    emit("")
    emit("| # | bit | token | fnA | valB | valC |")
    emit("|---|---|---|---|---|---|")
    for i, (bit, token, fnA, valB, valC) in enumerate(entries):
        emit("| %d | %d | 0x%03x | 0x%08x | 0x%x | 0x%x |" % (i, bit, token, fnA, valB, valC))
    emit("")
    emit("  **勘误 E-0016/E-0019/E-0030**：0x6f956ff0 非类型注册表「终哨 {0,0x189}」——")
    emit("  它是本表首条 {bit=0, token=0x189, fnA=0x6f073bc0(=默认工厂)}；")
    emit("  E-0016 类型注册表实际止于 0x6f956fe8（33 槽），本表紧随其后；")
    emit("  「0x189 语义」「默认槽」两未决由此闭合（0x189=一属性 token，默认工厂兼任其处理器）。")
    emit("  fnA 去重统计见下：")
    fns = {}
    for _, _, fnA, _, _ in entries:
        fns[fnA] = fns.get(fnA, 0) + 1
    for fn, cnt in sorted(fns.items(), key=lambda kv: -kv[1])[:20]:
        emit("    0x%08x ×%d" % (fn, cnt))
    emit("")

    emit("## 五、未决")
    emit("  ① 全局兜底表 DAT_6fbb906c/9074 填充方（仅读侧 xref，经对象间接——疑同族 GetOrAdd 对象，基址未定位）；")
    emit("  ② 数组2/3 的消费方与语义（valB 值域 {0,1}、valC 多为 0）；")
    emit("  ③ bit>31 条目（6 条，SIMPLE 族 fnA）的别名注册语义（shl cl&31→位 0）；")
    emit("  ④ token↔属性名终局对应（关键词表 79 行 158 名 vs 本表 164 个去重 token——")
    emit("     依赖 E-0057(lexer DFA) 的 token 指派勘误与标识符 token 机制）；")
    emit("  ⑤ FUN_6f078700（命中后前置检查）与 FUN_6f07b040（GetOrAdd）体。")

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("OK: %s (%d 行)" % (OUT, len(lines)))


if __name__ == "__main__":
    main()
