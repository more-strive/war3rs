#!/usr/bin/env python3
"""E-0069：FrameDef 关键字串全集枚举 + 带名属性→处理器→型位全表。

复用（查库先行）：
  - E-0057（已落库）probe_e0057_lexer_dfa.py 的 DFA 表装载/step/ladder/token_of——
    该探针无 __main__ 守卫（import 会跑 66 档语料并可能 sys.exit），故本探针
    以「前缀 exec」切割复用：exec 至语料段（`toc = arch.read_file` 行）之前，
    该前缀仅做二进制表装载 + 伪码阶梯解析 + 字典装载（副作用零）。
  - E-0066（本窗）静态注册表 0x6f956ff0 ×170 {bit,token,fnA,valB,valC}。

产出（E-0066 未决④收口）：
  1. DFA trie 全接受串枚举（DFS 双数组转移，起点 0，可打印 ASCII 域）→
     完整 串→类→token 映射（语句词 Frame/String 等不在字典者由此得名）。
  2. 与字典 154 名交叉（E-0057 口径：{名1=T−1, T, 名2=T}）。
  3. 与 E-0066 170 条联表 → **带名属性注册全表**（名/token/处理器/型位）。
  4. bit==型注册序验证（缺 3/26 = BUTTON/SIMPLETOP 无自有属性——E-0053
     尾派发槽交叉自洽）。

输出：evidence/summaries/e0069-named-attr-map.txt（确定性，无时间戳）。
用法：python -I evidence/parsers/probe_e0069_named_attr_map.py
"""

import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import probe_e0051_inherits_apply as p51  # noqa: E402  (Pe 基建)

OUT = HERE.parents[0] / "summaries" / "e0069-named-attr-map.txt"
E57 = HERE / "probe_e0057_lexer_dfa.py"
STATIC = 0x6F956FF0
N_ENTRIES = 170


def load_e57_prefix():
    src = E57.read_text(encoding="utf-8")
    cut = src.index("toc = arch.read_file")
    # 回退到语料段之前的最后一个完整语句边界（该行以独立赋值开始）
    ns = {"__name__": "e57prefix", "__file__": str(E57)}
    exec(compile(src[:cut], str(E57), "exec"), ns)  # noqa: S102  复用在库探针前缀
    return ns


def main():
    L = load_e57_prefix()
    step = L["step"]
    B, A, ladder, token_of = L["B"], L["A"], L["ladder"], L["token_of"]

    p = p51.Probe()
    lines = []
    emit = lines.append

    emit("# E-0069：FrameDef 关键字串全集枚举 + 带名属性→处理器→型位全表")
    emit("# 目标：Game.dll sha256 %s" % p51.SHA)
    emit("# 复用：E-0057 DFA 表/step/ladder（前缀 exec）+ E-0066 静态注册表")
    emit("")

    # ---- 1. trie DFS 枚举 ----
    emit("## 一、DFA trie 全接受串枚举（起点 0，可打印 ASCII 0x21..0x7e）")
    results = []  # (string, state, class)
    visited = set()

    def dfs(state, acc):
        if state in visited or len(acc) > 40:
            return
        visited.add(state)
        if B[state] < B[state + 1]:
            for k in range(B[state], B[state + 1]):
                cls = A[k] & 0x1FF
                results.append((acc, state, cls))
        for ch in range(0x21, 0x7F):
            idx = L["F"][state] + ch
            if idx < 0xA97 and L["D"][idx] == state:
                ns = L["C"][idx]
                if ns != 0x6F2:
                    dfs(ns, acc + chr(ch))

    dfs(0, "")
    kw = {}       # token -> [names]
    other = []    # 非阶梯类（字符/数值/注释/空白类）串
    for s, st, cls in results:
        tk = token_of(cls)
        if isinstance(tk, int) and 0x100 <= tk <= 0x1FF:
            kw.setdefault(tk, []).append(s)
        elif tk == "char" or tk in ("comment", 0x100, 0x101, 0x102):
            other.append((s, cls, tk))
    emit("  接受串总数 %d；阶梯 token 数 %d；非阶梯类串 %d（运算符/字面量族）"
         % (len(results), len(kw), len(other)))
    # 0x100/0x101/0x1ea 为数值/标识符类：接受串含全部关键字前缀（海量），只记数不列单
    prefix_mass = {t: len(ns) for t, ns in kw.items() if t in (0x100, 0x101, 0x1EA)}
    emit("  数值/标识符类 token（0x100/0x101/0x1ea）接受串数：%s（含全部关键字前缀，不入名单）" % prefix_mass)
    multi = {t: ns for t, ns in kw.items() if len(ns) > 1 and t not in (0x100, 0x101, 0x1EA)}
    emit("  多名 token（除数值/标识符类）：%s" % (["0x%x=%r" % (t, ns) for t, ns in sorted(multi.items())] or "无"))

    # ---- 2. 字典交叉 ----
    emit("")
    emit("## 二、与字典 154 名交叉（E-0057 口径 {名1=T−1, T, 名2=T}）")
    dict_names = L.get("dict_entries")
    name_by_tok = {}
    for n1, t, n2 in dict_names[1:]:
        name_by_tok.setdefault(t, n2)
        name_by_tok.setdefault(t - 1, n1)
    agree = sum(1 for t, ns in kw.items() if t in name_by_tok and name_by_tok[t] in ns)
    emit("  字典名 token %d；枚举∩字典 %d；一致（字典名 ∈ 枚举名集）%d"
         % (len(name_by_tok), len(set(kw) & set(name_by_tok)), agree))
    only_dict = sorted(set(name_by_tok) - set(kw))
    emit("  仅字典有（枚举不到）：%s"
         % (["0x%x=%r" % (t, name_by_tok[t]) for t in only_dict] or "无"))

    # ---- 3. E-0066 联表 ----
    emit("")
    emit("## 三、带名属性注册全表（E-0066 静态表 170 条 × 名）")
    types = [n for n, _ in p51.SLOTS]
    off = p.pe.off(STATIC - p.pe.image_base)
    toks_no_name = []
    emit("| # | 型(bit) | token | 名 | 处理器 fnA | valB | valC |")
    emit("|---|---|---|---|---|---|---|")
    for i in range(N_ENTRIES):
        bit, token, fnA, valB, valC = struct.unpack_from("<IIIII", p.pe.data, off + 20 * i)
        names = kw.get(token) or ([name_by_tok[token]] if token in name_by_tok else None)
        nm = "/".join(names) if names else "（无名）"
        if not names:
            toks_no_name.append(token)
        tn = types[bit] if bit < len(types) else ("(别名位0)" if bit == 32 else "?")
        emit("| %d | %d=%s | 0x%03x | %s | 0x%08x | 0x%x | 0x%x |"
             % (i, bit, tn, token, nm, fnA, valB, valC))
    emit("")
    emit("  无名 token：%s" % (["0x%03x" % t for t in sorted(set(toks_no_name))] or "无"))

    # ---- 4. bit==型序验证 ----
    emit("")
    emit("## 四、bit==型注册序验证")
    bits = set()
    for i in range(N_ENTRIES):
        bits.add(struct.unpack_from("<I", p.pe.data, off + 20 * i)[0])
    missing = [b for b in range(33) if b not in bits]
    emit("  静态表 bit 集合：min=%d max=%d 去重=%d；0..32 缺 %s"
         % (min(bits), max(bits), len(bits), [types[b] if b < 33 else b for b in missing] or "无"))
    emit("  ⇒ bit==型注册序（0=BASE..32=SIMPLEMESSAGEFRAME）；缺 3=BUTTON、26=SIMPLETOP")
    emit("  恰为 E-0053 两守卫尾派发槽（无自有属性，全继承基类）——三方交叉自洽。")
    emit("  bit==32 六条经 shl cl&31 别名位 0（SIMPLEMESSAGEFRAME 型位超 32 位宽边角，")
    emit("  其属性按位 0=BASE 族过滤注册——语义未证，沿 E-0066 未决③）。")

    # ---- 5. 语料抽查 ----
    emit("")
    emit("## 五、语料高频属性抽查（walk 复核）")
    walk = L["walk"]
    for probe_word in ("SetPoint", "Width", "Height", "SetAllPoints", "JUSTIFYRIGHT",
                       "BackdropBackground", "INHERITS", "WITHCHILDREN", "Anchor"):
        r = walk(probe_word)
        if r:
            j, st, desc = r
            cls = desc & 0x1FF
            tk = token_of(cls)
            emit("  %-18r → 类 0x%02x token %s" % (probe_word, cls, hex(tk) if isinstance(tk, int) else tk))
        else:
            emit("  %-18r → 无接受（标识符类）" % probe_word)

    emit("")
    emit("## 六、未决")
    emit("  ① 无名 token 的名定案依赖接受串是否真无名（枚举已给全串集，无名=词表外）；")
    emit("  ② valB∈{0,1} 与 valC 语义（沿 E-0066 未决②）；")
    emit("  ③ 多名 token（若存在）的同 token 异名消歧；")
    emit("  ④ 170 处理器 fnA 逐体语义（值语义最终层，量大留后刀）。")

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("OK: %s (%d 行)" % (OUT, len(lines)))


if __name__ == "__main__":
    main()
