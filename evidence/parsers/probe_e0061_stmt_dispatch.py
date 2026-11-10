#!/usr/bin/env python3
"""E-0061：FDF 语句派发层定案——处理器 TS 哈希表全链（构造/唯一插入点/6 记录静态表/分发器）。

前情（查库结论）：
  - E-0014 未决「处理器注册函数族（token→处理器挂接）」/ E-0019 未决「DAT_6fbb8a98
    处理器表插入不经对象直址、注册点未枚举」/ E-0050 未决③ / E-0053 未决③④
    ——本刀全部收口；DFA 表内部语义（C/D/E/F 与接受位矩阵构造侧）归 lexer_dfa 在途窗。

零桥本地线（桥 job 仅取已定义函数伪码，见 job-e57a + 4 个 --calls raw）：
  1. CRT 初始化桩 0x6f0027e0（5 指令）＝表对象 0x6fbb8a7c 构造 + atexit 析构。
  2. 唯一插入点＝FUN_6f067d10 注册循环：静态表 0x6f956690 ×6 条 {token,处理器}，
     GetOrAdd→node+0=key、node+0x18=处理器（与 E-0014「处理器在表项+0x18」吻合）。
  3. 分发器 FUN_6f0655a0（E-0014 raw 复读）：key=ECX=词法器原始 token（调用点
     0x6f06ae89 mov ecx,eax 实证）；未命中/空处理器返 0＝解析终止。
  4. 6 语句处理器语义（按函数体非按表名）＋ 0x6fbb8c04=DFA 接受位矩阵（勘误
     E-0053 事实⑨的「写侧候选」——实为读侧）＋ 0x6fbb8984=帧型注册表对象
     （buckets@+0x2c=DAT_6fbb89b0、mask@+0x34=DAT_6fbb89b8，E-0053 兜底表身份闭合）。

输出：evidence/summaries/e0061-stmt-dispatch.txt（确定性，无时间戳）。
用法：python -I evidence/parsers/probe_e0061_stmt_dispatch.py
"""

import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
sys.path.insert(0, str(Path(__file__).resolve().parent))

import probe_e0051_inherits_apply as p51  # noqa: E402  (Probe 基建 + p49 解码器并集)
import probe_e0046_boot_outer as p49  # noqa: E402

OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0061-stmt-dispatch.txt"

STATIC_TABLE = 0x6F956690
REC_COUNT = 6
KEYWORD_TABLE = 0x6F958634


def decode_at(p, va, count, stop_ret=True):
    out = []
    cur = va - p.pe.image_base - p.vaddr
    for _ in range(count):
        a = p.pe.image_base + p.vaddr + cur
        n, mnem, args = p49.decode_one46(p.blob, cur, a)
        out.append((a, p.blob[cur:cur + n].hex(" "), mnem, args))
        cur += n
        if stop_ret and mnem == "ret":
            break
    return out


def main():
    p = p51.Probe()
    lines = []
    emit = lines.append

    emit("# E-0061：FDF 语句派发层定案——处理器 TS 哈希表全链")
    emit("# 目标：Game.dll sha256 %s" % p51.SHA)
    emit("# 解码器：E-0034(含 E-0044 增补) → E-0035 → E-0049 并集（复用 probe_e0051.Probe）")
    emit("")

    # ---- 1. CRT 初始化桩 ----
    emit("## 一、CRT 初始化桩（0x6f0027e0，Ghidra not_in_procedure，本地定界）")
    ins = decode_at(p, 0x6F0027E0, 5)
    for a, hx, m, args in ins:
        emit("  %08x  %-18s %-5s %s" % (a, hx, m, args))
    assert ins[0][2] == "mov" and ins[0][3].endswith("0x6fbb8a7c")
    assert ins[1][2] == "call" and ins[1][3] == "0x6f061c30"
    assert ins[2][2] == "push" and ins[2][3] == "0x6f943310"
    emit("  ⇒ 表对象=0x6fbb8a7c；FUN_6f061c30=构造（空表 12 桶，job-1s7t raw 伪码）；")
    emit("  ⇒ FUN_6f943310=析构（atexit 注册，E-0027 已知）。")
    emit("")

    # ---- 2. 注册循环 + 静态表 ----
    emit("## 二、唯一插入点：FUN_6f067d10 注册循环")
    ins = decode_at(p, 0x6F067D10, 22)
    for a, hx, m, args in ins:
        emit("  %08x  %-24s %-5s %s" % (a, hx, m, args))
    movs = [x for x in ins if x[2] == "mov" and "[esi+0x6f9566" in x[3]]
    assert movs and len(movs) == 2
    assert any(x[2] == "call" and x[3] == "0x6f069350" for x in ins)
    assert any(x[2] == "cmp" and x[3].endswith("0x30") for x in ins), "循环上界 0x30"
    emit("  ⇒ 静态表 0x6f956690 起 6 条 8B 记录 {token, 处理器}；逐条 GetOrAdd(key)：")
    emit("     node+0=key、node+0x18=处理器（E-0014「处理器在表项+0x18」代码级闭合）。")
    emit("     尾段 push 0x21; ecx=0x6fbb8984; call 0x6f06c250 —— 帧型注册表对象预备 33 槽。")
    emit("")

    emit("### 静态表全量（0x6f956690 ×6，档内直读）")
    off = p.pe.off(STATIC_TABLE - p.pe.image_base)
    emit("| # | key(token) | 处理器 | 体语义（按伪码，job-e57a/fvjo raw） |")
    emit("|---|---|---|---|")
    sem = {
        0x117: "Frame 语句（薄包装 0x6f060e30 → FUN_6f07c2b0：Ordinal_590 intern 类型名 → FUN_6f07a990 帧型工厂派发（0x6f956ee8 33 槽+派生表兜底，E-0053）→ FUN_6f07ac70 默认工厂 → 继续块体）",
        0x118: "String 语句（直体 0x6f060bd0：FUN_6f07f860('{') 读块至 '}'；\"Error, string \\\"%s\\\" has no value!\"；Ordinal_507 strdup(stpl.h:0xac3)；FUN_6f06b030 按名查串模板（E-0027））",
        0x119: "StringList 语句（0x6f060e50 → FUN_6f07c990：读 0x102 串字面量链，名长 >0x3e 报错）",
        0x11A: "Texture 语句（0x6f060e60 → FUN_6f07b770，同形）",
        0x11B: "IncludeFile 语句（直体 0x6f060e80：FUN_6f06af70 查重 → FUN_6f06a360 → 递归 FUN_6f06ada0 解析被含档 + STRINGHASHNODE 256 桶表）",
        0x120: "String 变体/模板路径（0x6f060e70 → FUN_6f07b2c0：名+0x2f('/') 拼接 → FUN_6f07dca0 查找）",
    }
    for i in range(REC_COUNT):
        k, v = struct.unpack_from("<II", p.pe.data, off + 8 * i)
        emit("| %d | 0x%03x | 0x%08x | %s |" % (i, k, v, sem.get(k, "?")))
    tail = p.pe.data[off + 48:off + 64]
    assert struct.unpack_from("<I", tail, 4)[0] == 0x6F031FB0, "表尾邻接锚（CGlueMgr vtable 槽0 值 0x6f031fb0）"
    emit("")
    emit("  表尾邻接（+0x30 起）：0x6fa6d4b4 / 0x6f031fb0 / 0x6f0652f0 —— 第二值=E-0008 CGlueMgr 主 vtable 槽 0（锚定表界 6×8B）。")
    emit("")

    # ---- 3. 分发器与调用点 ----
    emit("## 三、分发器与解析主循环调用点")
    emit("  FUN_6f0655a0（E-0014 raw out-…e11-lineproc 复读）：")
    emit("    key=in_ECX；buckets=[DAT_6fbb8a98]（对象+0x1c）、mask=DAT_6fbb8aa0（对象+0x24）；")
    emit("    桶链 0xc 步长（+8 首节点、+4 next）；node+0==key 命中 → node+0x18 处理器(param_2,param_3)；")
    emit("    空处理器或未命中 → return 0（解析终止，E-0014 已知）。")
    ins = decode_at(p, 0x6F06AE75, 11, stop_ret=False)
    for a, hx, m, args in ins:
        emit("  %08x  %-24s %-5s %s" % (a, hx, m, args))
    assert any(m == "call" and args == "0x6f0655a0" for _, _, m, args in ins)
    assert any(m == "mov" and args == "ecx, eax" for _, _, m, args in ins)
    emit("  ⇒ 派发键=词法器 FUN_6f06d6d0 的原始返回 token（mov ecx,eax）；")
    emit("  ⇒ reader 上下文初始化常量 0x6f9567d8（首 4 指针 0x6f06d440/0x6f06d400/0x6f06d470/0x6f06d3e0+0x6f066480）。")
    emit("")

    # ---- 4. 勘误与对象身份 ----
    emit("## 四、勘误 E-0053 事实⑨ + 对象身份闭合")
    emit("  0x6f06d8ad（FUN_6f06d6d0 词法器内）imul esi,eax,0xdf; add esi,0x6fbb8c04 ——")
    emit("  伪码行 `(&DAT_6fb6601c)[t&7] & (&DAT_6fbb8c04)[(t>>3)+state*0xdf]`（E-0014 raw 643 行体第 115 行）")
    emit("  ⇒ **0x6fbb8c04=DFA 接受位矩阵（每态一行 0xdf=223B=1778 token 位图，与表 G 掩码 0x6fb6601c 配套）——读侧**；")
    emit("    E-0053「写侧候选」记载作废；矩阵构造侧归 DFA 表面（lexer_dfa 在途窗）。")
    emit("  0x6f06d74a ⇒ 0x6fbb8c08=初始态选择表（[prev==换行 + 续行标志] 索引）——读侧。")
    emit("  0x6fbb8984+0x2c==0x6fbb89b0（桶数组）、+0x34==0x6fbb89b8（掩码）——E-0053 FUN_6f07a990")
    emit("  兜底表两全局即本对象成员：**0x6fbb8984=帧型注册表对象**（本刀以 0x21=33 预备）。")
    emit("")

    # ---- 5. 关键字表复读 ----
    emit("## 五、关键字表复读（0x6f958634，名↔token 行内指派张力）")
    emit("  直接档内读（24B 条目 {名1*, token, 名2*}，token 每行 +3）：")
    kw_off = p.pe.off(KEYWORD_TABLE - p.pe.image_base)
    for i in range(10):
        n1, tok, n2 = struct.unpack_from("<III", p.pe.data, kw_off + 24 * i)
        emit("    0x%03x  %-24r %-24r" % (tok, p.rstr(n1), p.rstr(n2)))
    emit("  张力（如实登记，token 名定案归 lexer_dfa 窗的 DFA 接受表提取）：")
    emit("    表内 StringList=0x119、Texture=0x11a 与注册键一致；但 IncludeFile=0x11c、UseActiveContext=0x120")
    emit("    而注册键 0x120 的处理器体=IncludeFile 形（递归解析）——行内名↔token 指派疑存在行间错位；")
    emit("    `Frame`/`String`/`Layer` 名不在关键字表（全 79 行检索）——语句头如何获得 0x117/0x118/0x11b token 未证。")
    emit("")

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("OK: %s (%d 行)" % (OUT, len(lines)))


if __name__ == "__main__":
    main()
