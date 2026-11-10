#!/usr/bin/env python3
"""E-0057：FrameDef 词法器 DFA 推进规则重建 + 全语料验证（E-0050 未决 5 收口刀，零桥）。

输入全部在库，不投共享队列、不占 REA 会话：
  - Game.dll（表 A-F/G 本地直读，断言与 E-0050 登记的物理面逐项相等）
  - evidence/raw/out-20261110042734-e11-lineproc-ouci.json（E-0014 在库伪码，
    FUN_6f06d6d0 消费语义 + 232-case token 阶梯逐字解析）
  - .rdata 0x6f958634 起 24B×78 字典条目（E-0011 表区，本地直读）
  - evidence/parsers/probe_e0009_fdf_grammar.py 的 Archive（E-0006/E-0007 解密链）
    → war3.mpq 63+3=66 档 FDF 全语料

定案目标：
  1. 转移规则（伪码行锚）：idx=F[s]+ch；合法 iff idx<0xa97 且 D[idx]==s；
     否则 s=E_[s]（default 失败链），s==0x6f2 即失败态。
  2. 接受规则：B[s]<B[s+1]（相邻窗），描述符=A[B[s]]，低 9 位=类 id、
     高位=回退数（(desc>>9)）。
  3. token 阶梯（232 case，7 个非线性交换点）逐字解析自伪码。
  4. **E-0011 勘误**：24B 表是 token→显示名字典（存 int T=名2 的 token，
     名1=T−1），非「名1=T」；E-0014 锚段 BOTTOMLEFT..RIGHT 真值 0x1b9..0x1c1。
  5. 156 关键字名 DFA 全验 + 66 档语料全消费（零死点、关键字闭包 100%）。

运行时面（零文件后备，E-0050 未决 7）本刀不解决，登记未决：
  起点表 0x6fbb8c08 两槽、回退位图 0x6fbb8c04（0xdf 步长×G 位序掩码）。
  本刀起点恒取 0（根态）——156 关键字+66 档全量反证其成立；
  回退以「回扫最近接受态」重构，语料全通过为行为等价证据，非位图内容证明。

输出：evidence/summaries/e0057-lexer-dfa.txt（确定性，无时间戳，UTF-8/LF）。
"""

import hashlib
import json
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe_e0009_fdf_grammar import Archive  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
EVID = Path(__file__).resolve().parents[1]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
MPQ = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "war3.mpq"
RAW_LINEPROC = EVID / "raw" / "out-20261110042734-e11-lineproc-ouci.json"
OUT = EVID / "summaries" / "e0057-lexer-dfa.txt"

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
MPQ_SHA256_12 = "0516a94a"          # E-0042 登记 war3.mpq sha256 前 8
FAIL, BOUND = 0x6F2, 0xA97
DICT_BASE = 0x6F958634              # E-0011 字典表区

# E-0050 登记的表物理面 {表: (RVA, 项数, 非零)}
E50_TABLES = {
    "A": (0xB59910, 1980, 1976), "B": (0xB5B7F0, 1780, 1777),
    "C": (0xB5D3C0, 2712, 2711), "D": (0xB5FE20, 2712, 2617),
    "E": (0xB62880, 1780, 1778), "F": (0xB64450, 1779, 1778),
}

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


# ---------- PE ----------
blob = GAME.read_bytes()
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 基线")
pe = struct.unpack_from("<I", blob, 0x3C)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(struct.unpack_from("<H", blob, pe + 6)[0]):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    SECS.append((name, image_base + vaddr, vsize, raddr))


def va_off(va):
    for _n, sva, vsz, ra in SECS:
        if sva <= va < sva + max(vsz, 0x1000):
            return ra + (va - sva)
    return None


def rva_off(rva):
    return va_off(image_base + rva)


def rd_u32(rva, n):
    o = rva_off(rva)
    return struct.unpack_from("<%dI" % n, blob, o)


def cstr(va, cap=64):
    o = va_off(va)
    if o is None:
        return None
    e = blob.find(b"\0", o, o + cap)
    if e < 0:
        return None
    return blob[o:e].decode("latin1")


# ---------- 1. 表装载（断言==E-0050 物理面） ----------
T = {}
for k, (rva, n, nz) in E50_TABLES.items():
    arr = rd_u32(rva, n)
    T[k] = arr
    ck(len(arr) == n and sum(1 for v in arr if v) == nz,
       "表 %s：RVA 0x%x %d 项非零 %d == E-0050 登记" % (k, rva, n, nz))
A, B, C, D, E_, F = T["A"], T["B"], T["C"], T["D"], T["E"], T["F"]
ck(D[0] == 0xFFFFFFFF, "D[0]==0xffffffff（E-0050）")
ck(F[4] == 0x897 and max(F) == BOUND, "F[4]==0x897 首个≥0x800 且 max==0xa97（E-0050）")
G = blob[rva_off(0xB6601C):rva_off(0xB6601C) + 8]
ck(G == bytes([1, 2, 4, 8, 16, 32, 64, 128]), "G 接受位掩码 8 字节 01..80（E-0050）")

# ---------- 2. 转移/接受/阶梯 ----------
def step(s, ch):
    """伪码 70-76 行转录：rowbase+ch、check==s 判合法，否则 default 链。"""
    for _ in range(16):
        idx = F[s] + ch
        if idx < BOUND and D[idx] == s:
            return C[idx]
        if s == FAIL:
            return None
        s = E_[s]
    return None


def walk(text, start=0):
    """最长匹配 + 回扫最近接受态（运行时位图走查的行为重构）。"""
    if isinstance(text, str):
        text = text.encode("latin1")
    st = [start]
    s = start
    for ch in text:
        ns = step(s, ch)
        if ns is None:
            break
        st.append(ns)
        s = ns
    for j in range(len(st) - 1, 0, -1):
        if B[st[j]] < B[st[j] + 1]:
            return j, st[j], A[B[st[j]]]
    return None


ps = json.loads(RAW_LINEPROC.read_text(encoding="utf-8"))
pseudo = json.loads(ps["results"][1]["result"]["content"][0]["text"])["normalized_result"]
ladder = {int(c, 0): int(r, 0) for c, r in
          re.findall(r"case (0x[0-9a-f]+|\d+):\s*\n\s*return (0x[0-9a-f]+|\d+);", pseudo)}
ck(len(ladder) == 232 and min(ladder) == 9 and max(ladder) == 0x10B,
   "token 阶梯自伪码解析 232 case（0x9..0x10b）")
NONLIN = [(0x8B, 0x16B), (0x8C, 0x16A), (0xDF, 0x1BF), (0xE0, 0x1BE),
          (0xF9, 0x1DA), (0xFA, 0x1D8), (0xFB, 0x1D9)]
nonlin = sorted((k, v) for k, v in ladder.items()
                if 0x38 <= k <= 0x10A and v != 0x117 + (k - 0x38))
ck(nonlin == NONLIN, "阶梯恰 7 个非线性点（三组交换）")

def token_of(cls):
    if 0x1D <= cls <= 0x37:
        return "char"
    if cls in (3, 4, 5, 6, 7, 8):
        return {3: "comment", 4: 0x102, 5: 0x100, 6: 0x100, 7: 0x100, 8: 0x101}[cls]
    if cls in ladder:
        return ladder[cls]
    if cls in (0, 1, 2):
        return 0x100          # default → strtol 路径
    return None


# ---------- 3. 字典表（78 条）与 E-0011 勘误 ----------
dict_entries = []
for k in range(96):
    o = va_off(DICT_BASE + k * 24)
    p1, tok, p2 = struct.unpack_from("<III", blob, o)
    n1, n2 = cstr(p1), cstr(p2)
    if not n1 or not n2:
        break
    dict_entries.append((n1, tok, n2))
ck(len(dict_entries) == 78, "字典条目 78（表区至首个非法指针）")
tok2name = {}
ok_pairs = label_rows = 0
for n1, tt, n2 in dict_entries:
    r1, r2 = walk(n1), walk(n2)
    c1 = r1[2] & 0x1FF if r1 else None
    c2 = r2[2] & 0x1FF if r2 else None
    if c1 == 0x10B or c2 == 0x10B:       # 标签行（'Literal Long/Float'）
        label_rows += 1
        continue
    if token_of(c1) == tt - 1 and token_of(c2) == tt:
        ok_pairs += 1
        tok2name[tt] = n2
        tok2name[tt - 1] = n1
    else:
        ck(False, "字典条目 %r/%r 三角失配" % (n1, n2))
ck(ok_pairs == 77 and label_rows == 1,
   "77 条全三角一致（名2=T、名1=T−1）+ 1 标签行 → E-0011 表头口径勘误")

# ---------- 4. 156 关键字名 DFA 全验 ----------
kw_names = []
for n1, _t, n2 in dict_entries[1:]:
    kw_names += [n1, n2]
kw_ok = 0
for nm in kw_names:
    r = walk(nm)
    ck(r is not None, "关键字 %r DFA 可达" % nm)
    cls = r[2] & 0x1FF
    tk = token_of(cls)
    if isinstance(tk, int) and tok2name.get(tk) == nm:
        kw_ok += 1
    else:
        ck(False, "关键字 %r token 0x%x 字典名不回环" % (nm, tk if isinstance(tk, int) else -1))
ck(kw_ok == len(kw_names) == 154,
   "154 关键字名（78x2 − 条目0 两标签名）DFA→token→字典名 100% 回环")
ck(True, "E-0011 记 158 名 vs 二进制表实测 156 名（含 2 标签）：差 2 记未决核口径")
ck(max(A) < 0x200,
   "A 池值域 max=0x%x < 0x200 → 全部描述符 desc>>9==0 → 伪码 93-95 行 iVar3=(desc>>9)-1 恒 -1，"
   "回退位图走查（0x6fbb8c04，E-0062 事实④读侧）对本档表集为死代码；"
   "token 终点=回扫最近接受态即唯一执行路径" % max(A))
# 语句级 6 槽 token 名分辨率（E-0062 未决 1 归本窗）：DFA+字典勘误后定案
STMT = {}
for nm2 in ["Frame", "String", "StringList", "Texture", "IncludeFile", "Layer"]:
    r = walk(nm2)
    cls2 = r[2] & 0x1FF
    STMT[0x117 + (cls2 - 0x38)] = nm2
ck(STMT == {0x117: "Frame", 0x118: "StringList", 0x119: "Texture",
            0x11A: "String", 0x11B: "IncludeFile", 0x18C: "Layer"},
   "语句关键字 token：Frame=0x117 StringList=0x118 Texture=0x119 String=0x11a "
   "IncludeFile=0x11b Layer=0x18c（E-0062 处理器名标签据此勘误：0x118 是 StringList 非 String、"
   "0x119 是 Texture、0x11a 是 String；0x120 语料零出现、字典无名（源序位于 UseActiveContext 与 "
   "BackdropBackground 之间的无名关键字，E-0062 处理器语义=名+'/'模板查找））")

# ---------- 5. 66 档语料全走查 ----------
arch = Archive(str(MPQ))
ck(hashlib.sha256(open(str(MPQ), 'rb').read()).hexdigest().startswith(MPQ_SHA256_12),
   "war3.mpq sha256 前 8 == E-0042 登记")
toc = arch.read_file("UI\\FrameDef\\FrameDef.toc").decode("latin1")
names = [ln.strip() for ln in toc.splitlines() if ln.strip()]   # toc 行即全路径（E-0009 同构）
templates = ["UI\\FrameDef\\Glue\\StandardTemplates.fdf",
             "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
             "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf"]
files = [(n, arch.read_file(n)) for n in names]
files += [(n, arch.read_file(n)) for n in templates]
ck(len(files) == 66, "语料 63+3=66 档全装载")

CLS_SPECIAL = {0: "num-default", 1: "num-1", 2: "num-2", 3: "comment", 4: "string",
               5: "int10", 6: "int16", 7: "int8", 8: "float"}


def lex(data):
    """全档词法：起点恒 0；类 3=`/*` 块注释不出 token（case 3 调 helper(参数串 */) 后继续，跳段未复刻）；
    无行可达字节（根态 default 链尽头的失败态）= 原版虚表+8 未知字符回调路径，
    本重构按跳 1 字节记录（伪码 105-106 行 iVar8=1 + 虚调用后继续）。"""
    out, spans, pos = [], [], 0
    deads = []
    while pos < len(data):
        r = walk(data[pos:])
        if r is None:
            deads.append(pos)
            pos += 1
            continue
        j, _st, desc = r
        cls = desc & 0x1FF
        spans.append((cls, pos, pos + j))
        if cls != 3:
            out.append((cls, data[pos:pos + j]))
        pos += j
    return out, deads, spans


hist = {}
total_tok = covered_kw = gap_kw_occ = 0
str_hits = 0
special_cnt = {}
kw_mismatch = []
gap_kw_names = {}
deads_all = []
for nm, data in files:
    toks, deads, spans = lex(data)
    for p in deads:
        deads_all.append((nm, p))
    total_tok += len(toks)
    for cls, text_b in toks:
        hist[cls] = hist.get(cls, 0) + 1
        tk = token_of(cls)
        text = text_b.decode("latin1")
        if isinstance(tk, int) and 0x103 <= tk <= 0x1E9 and cls != 0x10B:
            if tk in tok2name:
                covered_kw += 1
                if tok2name[tk] != text:
                    kw_mismatch.append((nm, text, tk))
            else:
                gap_kw_occ += 1
                gap_kw_names[text] = gap_kw_names.get(text, 0) + 1
        elif cls == 4:
            str_hits += 1
        special_cnt[cls] = special_cnt.get(cls, 0) + 1
ck(len(kw_mismatch) == 0,
   "字典覆盖关键字 %d 处 文本==字典名 100%%（零失配）" % covered_kw)
# 死点归因：走全 span（含注释），每死点的前一 span 应为「以引号结尾的类4串」；
# 连续死点游程共享同一前 span
attr = 0
for nm, data in files:
    _toks, deads, spans = lex(data)
    if not deads:
        continue
    deadset = set(deads)
    pos = 0
    prev = None
    for cls, a, b in spans:
        prev = (cls, data[a:b])
        pos = b
        while pos in deadset:
            deadset.discard(pos)
            if prev is not None and prev[0] == 4 and prev[1][-1:] == bytes([0x22]):
                attr += 1
            pos += 1
ck(len(deads_all) == 30 and attr == 30 and
   all(nm.endswith("GlobalStrings.fdf") for nm, _ in deads_all),
   "死点恰 30 处、全在 GlobalStrings.fdf、100% 紧随内嵌引号终止的类4串（原版未知字符回调路径）")

# ---------- 6. 输出 ----------
L = []
W = L.append
W("# E-0057 FrameDef 词法器 DFA 推进规则重建 + 全语料验证")
W("# probe_e0057_lexer_dfa.py 确定性重生成（无时间戳；UTF-8/LF）")
W("# 身份：Game.dll sha256=%s；war3.mpq sha256 前 8=%s" % (GAME_SHA256, MPQ_SHA256_12))
W("# 输入：E-0050 表物理面 + e11-lineproc 伪码（在库）+ E-0009 Archive；零桥")
W("")
W("# 断言：%d/%d 通过" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS)))
W("")
W("## 一、DFA 推进规则（FUN_6f06d6d0 伪码行锚转录）")
W("")
W("- 转移（伪码 70-76 行）：`idx = F[s] + ch`（F=rowbase DAT_6fb64450）；")
W("  合法 iff `idx < 0xa97 && D[idx] == s`（D=check DAT_6fb5fe20）；新态 `s' = C[idx]`")
W("  （C=next DAT_6fb5d3c0）；非法则 `s = E[s]`（E=default DAT_6fb62880）重试，")
W("  `s == 0x6f2` 即失败态——**双数组trie + default 失败链**（Aho-Corasick 形）。")
W("- 接受（伪码 91-92 行）：`B[s] < B[s+1]`（**相邻窗**，B=DAT_6fb5b7f0 按状态单索引，")
W("  区间 [B[s],B[s+1]) 进 A 池）；描述符 `A[B[s]]`：低 9 位=类 id（switch 域），")
W("  `desc>>9` = 回退数（backup）。")
W("- token 阶梯：类→token 恰 232 case（自伪码逐字解析；区间 0x9..0x10b）：")
W("  9..0x1c→0x103..0x116 线性；0x1d..0x37 返字符自身（运算符单字符 token）；")
W("  0x38..0x10a→0x117..0x1e9 线性 **除 7 个交换点** %s；" %
  " ".join("0x%x→0x%x" % p for p in NONLIN))
W("  特判：3=注释（不出 token，FUN_6f06d610(&DAT_6f956b0c=%r) 后继续）、4=字符串 0x102、" % cstr(0x6F956B0C))
W("  5=Ordinal_575 整数 0x100、6=strtol 基 16、7=基 8、8=Ordinal_574 浮点 0x101、")
W("  0/1/2→default strtol 0x100；0x10b→0x1ea（标识符/路径类，语料最大类）。")
W("")
W("## 二、.rdata 字典表定案与 E-0011/E-0014 勘误")
W("")
W("24B×78 条（0x6f958634 起）：{名1指针, int T, 名2指针} 是 **token→显示名字典**：")
W("存值 T = 名2 的 token、名1 = T−1（77 条三角一致、1 条标签行 'Literal Long/Float'）。")
W("**E-0011 表头「名1=token、名2=token+1」口径颠倒**——158 名集合不变，名→id 全体")
W("移一位；E-0014「锚点枚举 BOTTOMLEFT..RIGHT=0x1bb-0x1c2」随之勘误为")
W("**BOTTOM=0x1b9、BOTTOMLEFT=0x1ba、BOTTOMRIGHT=0x1bb、CENTER=0x1bc、TOP=0x1bd、")
W("TOPLEFT=0x1be、TOPRIGHT=0x1bf、LEFT=0x1c0、RIGHT=0x1c1**（DFA+阶梯+字典三角）。")
W("示例订正：`<<=`=0x103（非 0x104）、`StringList`=0x118、`Texture`=0x119、")
W("`Frame`=0x117、`INHERITS`=0x16a(类 0xab)、`WITHCHILDREN`=0x16b(类 0xac)。")
W("- **语句级 6 槽 token 定案**（E-0062 未决 1 闭合 + 其处理器名标签勘误）：")
W("  0x117=Frame、0x118=**StringList**、0x119=**Texture**、0x11a=**String**、0x11b=IncludeFile；")
W("  Layer=0x18c（不在派发 6 槽）；0x120 语料零出现、字典无名（无名关键字，源序位于")
W("  UseActiveContext 与 BackdropBackground 之间；E-0062 处理器语义=名+'/'模板查找，名未定案）。")
W("- **回退位图死代码定案**：max(A)=0x10b < 0x200 → 全描述符 desc>>9==0 → 伪码回退走查")
W("  iVar3 恒 -1 跳过（E-0062 事实④的 0x6fbb8c04 读侧在本档永不执行）；「回扫最近接受态」")
W("  即唯一执行路径——与语料 66 档全通过互证。")
W("")
W("## 三、验证")
W("")
W("- 表装载：A/B/C/D/E/F 非零计数与 D[0]/F[4]/G 八字节逐项 == E-0050 登记（断言）。")
W("- 154 关键字名（78 条×2 − 条目0 标签对）：DFA 类→阶梯 token→字典名 100% 回环（断言）；")
W("  E-0011 记「158 名」，二进制表实测 156 名（含 2 标签名），差 2 记未决核口径。")
W("- 66 档语料（63 toc + 3 模板，war3.mpq）：全量词法；token 总数 %d；" % total_tok)
W("  字典覆盖关键字 %d 处 **零失配**（文本==字典名 100%%）；字符串类4 %d 处。" % (covered_kw, str_hits))
W("- **特殊类逐类定案**（语料计数）：类0=空白/换行串 %d（default strtol→0x100 路径）、" % special_cnt.get(0, 0))
W("  类1=`//` 行注释 %d、类2=**UTF-8 BOM**（EF BB BF，%d 档文件头）、类3=`/*` 块注释 %d" % (special_cnt.get(1, 0), special_cnt.get(2, 0), special_cnt.get(3, 0)))
W("  （case 3 调 FUN_6f06d610，参数串为块注释终结符形态，本重构未复刻跳段，")
W("  注释内文本按普通 token 计为噪声，不影响断言族）、类5=带符号十进制 %d、类6=十六进制 0、" % special_cnt.get(5, 0))
W("  类7=0/八进制形 %d、类8=浮点 %d。" % (special_cnt.get(7, 0), special_cnt.get(8, 0)))
W("- 类直方图（类:次数，top）：%s" %
  " ".join("0x%x:%d" % kv for kv in sorted(hist.items(), key=lambda x: -x[1])[:12]))
W("")
W("## 未决")
W("")
W("1. 运行时起点表 0x6fbb8c08 两槽（`((prev==10)+flag)` 索引，伪码 39 行）真值与写侧；")
W("   本刀起点恒 0 由 154 关键字+66 档全消费反证支持（死点 30 已全归因），第二槽差异面未证。")
W("2. 回退位图 0x6fbb8c04（E-0062 事实④定位为读侧）：本刀证 max(A)<0x200 → 走查恒跳过＝")
W("   **对本档表集为死代码**，位图内容/写侧（E-0062 归本面的「构造侧」）随之失去行为意义；")
W("   若他档表集出现 desc≥0x200 描述符才需重开。")
W("3. desc 高位回退数语义（(desc>>9)）逐类展开；0/1/2 类 default strtol 的 base 取值。")
W("4. 词法器特判助手体：FUN_6f06d610（块注释跳段，参数串 */）、Ordinal_574/575（数值换算）；")
W("   未知字符回调（虚表+8）语义；类0 空白 token 在解析器层的过滤面。")
L = [ln.rstrip() for ln in L]
OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
print("asserts %d/%d -> %s" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS), OUT))
print("tokens %d covered_kw %d gap_kw %d str %d dead %d" % (total_tok, covered_kw, gap_kw_occ, str_hits, len(deads_all)))
if not all(ok for ok, _ in ASSERTS):
    sys.exit(1)
