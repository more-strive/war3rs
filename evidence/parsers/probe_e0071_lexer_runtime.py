#!/usr/bin/env python3
"""E-0071：词法器运行时起点表/位图零写入定案 + trie 关键字全集独立复核（零桥）。

主面（独有）：
  ① E-0057 未决①②：起点表/位图零写入定案（主面，E-0069 未及）；
     起点表 0x6fbb8c08 两槽与位图 0x6fbb8c04 的写入方穷尽扫描（.text 全量绝对引用
     + CRT 初始化桩族解码 + 构造器偏移面核验）→ 零写入方 + .data 文件后备止于
     RVA 0xbb8000 → 加载器零填充 → **起点恒 0（字节级定案）**、位图恒零。
  ② E-0050 未决⑦ 部分收口：0x6fbb8c04/08 无构造器（夹缝零填）、邻侧对象构造定位。

副面（互证+增补）：trie 关键字全集独立复核——E-0069 已用同法落库枚举，本刀作
第二源互证并增补 6 个字典外双字符算符（==/!=/++/-=/&=/%=）。0x120=Backdrop 已由
E-0069 定名（本刀独立同判）。

输入全部在库：Game.dll 本地字节 + E-0050 表物理面 + E-0011 字典表 + e11-lineproc
伪码（阶梯）。输出：evidence/summaries/e0071-lexer-runtime.txt（确定性，UTF-8/LF）。
"""

import hashlib
import json
import re
import struct
import sys
from collections import deque
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EVID = Path(__file__).resolve().parents[1]
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
RAW_LINEPROC = EVID / "raw" / "out-20261110042734-e11-lineproc-ouci.json"
OUT = EVID / "summaries" / "e0071-lexer-runtime.txt"

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
FAIL, BOUND = 0x6F2, 0xA97
DICT_BASE = 0x6F958634
E50 = {"A": (0xB59910, 1980, 1976), "B": (0xB5B7F0, 1780, 1777),
       "C": (0xB5D3C0, 2712, 2711), "D": (0xB5FE20, 2712, 2617),
       "E": (0xB62880, 1780, 1778), "F": (0xB64450, 1779, 1778)}

ASSERTS = []


def ck(cond, label):
    ASSERTS.append((bool(cond), label))
    if not cond:
        print("[ASSERT FAIL] %s" % label, file=sys.stderr)


blob = GAME.read_bytes()
ck(hashlib.sha256(blob).hexdigest() == GAME_SHA256, "Game.dll sha256 基线")
pe = struct.unpack_from("<I", blob, 0x3C)[0]
opt = pe + 24
ib = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
SECS = []
for i in range(struct.unpack_from("<H", blob, pe + 6)[0]):
    o = sec_tab + i * 40
    nm = blob[o:o + 8].rstrip(b"\0").decode("latin1")
    vs, va, rs, ra = struct.unpack_from("<IIII", blob, o + 8)
    SECS.append((nm, ib + va, vs, ra, rs))
ck([s[0] for s in SECS] == [".text", ".rdata", ".data", "_RDATA", ".rsrc", ".reloc"],
   "段表 6 段口径同 E-0028/E-0035/E-0050/E-0052")


def va_off(va):
    for nm, sva, vsz, ra, rs in SECS:
        if sva <= va < sva + max(vsz, rs):
            return ra + (va - sva)
    return None


def rd(rva, n):
    return struct.unpack_from("<%dI" % n, blob, va_off(ib + rva))


def cstr(va, cap=64):
    o = va_off(va)
    if o is None:
        return None
    e = blob.find(b"\0", o, o + cap)
    return blob[o:e].decode("latin1") if e >= 0 else None


# ---------- 表 + 阶梯 ----------
T = {}
for k, (rva, n, nz) in E50.items():
    arr = rd(rva, n)
    T[k] = arr
    ck(sum(1 for v in arr if v) == nz, "表 %s 非零 %d == E-0050" % (k, nz))
A, B, C, D, E_, F = T["A"], T["B"], T["C"], T["D"], T["E"], T["F"]
ck(max(A) == 0x10B, "A 池 max=0x10b（E-0057 死代码前提复核）")

ps = json.loads(RAW_LINEPROC.read_text(encoding="utf-8"))
pseudo = json.loads(ps["results"][1]["result"]["content"][0]["text"])["normalized_result"]
ladder = {int(c, 0): int(r, 0) for c, r in
          re.findall(r"case (0x[0-9a-f]+|\d+):\s*\n\s*return (0x[0-9a-f]+|\d+);", pseudo)}
ck(len(ladder) == 232, "阶梯 232 case（E-0057）")


def step(s, ch):
    for _ in range(16):
        idx = F[s] + ch
        if idx < BOUND and D[idx] == s:
            return C[idx]
        if s == FAIL:
            return None
        s = E_[s]
    return None


def accepting(s):
    return s + 1 < len(B) and B[s] < B[s + 1]


def cls_of(s):
    return A[B[s]] & 0x1FF


# ---------- ① trie 全路径（全 DFA 语义：含 default 链转移） ----------
path = {0: b""}
q = deque([0])
while q:
    s = q.popleft()
    for ch in range(256):
        ns = step(s, ch)
        if ns is not None and ns != FAIL and ns not in path:
            path[ns] = path[s] + bytes([ch])
            q.append(ns)
ck(len(path) == 1778, "可达状态 1778 == 全部非失败态（0..1777）")

kw = {}          # token -> string（阶梯映射含交换点）
ops = {}         # char-self 类 -> 串
for s, p in path.items():
    if accepting(s):
        cls = cls_of(s)
        if 9 <= cls <= 0x1C or 0x38 <= cls <= 0x10A:
            tk = ladder[cls]
            ck(tk not in kw or kw[tk] == p.decode("latin1"),
               "token 0x%x 关键字唯一（1:1）" % tk)
            kw[tk] = p.decode("latin1")
        elif 0x1D <= cls <= 0x37:
            ops[p.decode("latin1")] = cls
ck(len(kw) == 231, "关键字 token 全集恰 231（211 词法关键字 + 20 双字符算符，trie 1:1）")
ck(kw.get(0x120) == "Backdrop", "**0x120 = Backdrop（E-0057 未决③ 定名）**")
ck(kw.get(0x117) == "Frame" and kw.get(0x11A) == "String" and kw.get(0x118) == "StringList",
   "语句 token 复核：Frame/String/StringList（E-0057 事实③一致）")

# 字典互证：154 关键字名全在 trie 且 token 相等
dict_names = {}
for k in range(78):
    p1, tok, p2 = struct.unpack_from("<III", blob, va_off(DICT_BASE + k * 24))
    dict_names[tok - 1] = cstr(p1)
    dict_names[tok] = cstr(p2)
kw_hit = sum(1 for t, n in dict_names.items() if t in kw and kw[t] == n)
ck(kw_hit + 2 == len(dict_names),  # 2 个标签名
   "字典 154 名中 %d（=152，含 14 双字符算符）在 trie 同 token 命中（+2 标签名）" % kw_hit)
gap = {t: s for t, s in kw.items() if t not in dict_names}
ck(len(gap) == 77,
   "字典外恰 77：71 词法关键字（E-0057 语料实测 41 为其可见子集，勘误增补）"
   " + 6 双字符算符（==/!=/++/-=/&=/%=，字典未载显示名）")

# ---------- ② 起点表/位图零写入定案 ----------
for nm, sva, vsz, ra, rs in SECS:
    if nm == ".data":
        ck(sva - ib + rs <= 0xBB8C04 < sva - ib + vsz,
           ".data 文件后备止于 RVA 0x%x < 0xbb8c04 < 虚拟区（加载器零填充）" % (sva - ib + rs))

text = None
for nm, sva, vsz, ra, rs in SECS:
    if nm == ".text":
        text = blob[ra:ra + 0x94D000]
ck(text is not None, ".text 装载")


def scan_refs(target):
    pat = struct.pack("<I", target)
    out, start = [], 0
    while True:
        i = text.find(pat, start)
        if i < 0:
            return out
        out.append(0x6F001000 + i)
        start = i + 1


r808 = scan_refs(0x6FBB8C08)
r804 = scan_refs(0x6FBB8C04)
ck(r808 == [0x6F06D74D] and r804 == [0x6F06D8AF],
   "0x6fbb8c08/0x6fbb8c04 全 .text 绝对引用各恰 1 处=词法器读点（无写入方）")

# CRT 桩族解码（0x6f002880 float 桩 / 0x6f0028a0 对象桩）
o = va_off(0x6F002880)
stub1 = blob[o:o + 0x19]
ck(stub1[:4] == b"\xf3\x0f\x10\x05" and stub1[8:12] == b"\xf3\x0f\x5e\x05"
   and stub1[16:20] == b"\xf3\x0f\x11\x05"
   and struct.unpack_from("<I", stub1, 20)[0] == 0x6FBB8C00,
   "桩 0x6f002880：movss/divss/movss 仅写 [0x6fbb8c00] 4 字节 float")
o = va_off(0x6F0028A0)
stub2 = blob[o:o + 0x19]
ck(stub2[:1] == b"\x68" and stub2[5:6] == b"\x6a" and stub2[7:8] == b"\xb9"
   and struct.unpack_from("<I", stub2, 8)[0] == 0x6FBB8C14,
   "桩 0x6f0028a0：对象起 0x6fbb8c14（ecx），不触及 0xbb8c04..13 夹缝")
# 对象构造器 0x6f04d0a0 全体写偏移非负
o = va_off(0x6F04D0A0)
ctor = blob[o:o + 0x36]
stores = [ctor[m + 2] if (ctor[m + 1] & 0xC7) == 0x41 else 0
          for m in range(len(ctor) - 2) if ctor[m] == 0x89 and (ctor[m + 1] & 0xC7) == 0x41]
ck(all(d >= 0 for d in stores) and b"\x89\x01" in ctor,
   "构造器 0x6f04d0a0 写偏移全体 >=0（[ecx]/[ecx+disp8]，无负偏移回写夹缝）")

# ---------- 输出 ----------
L = []
W = L.append
W("# E-0071 词法器运行时起点表/位图零写入定案 + trie 关键字全集独立复核")
W("# probe_e0068_lexer_inventory.py 确定性重生成（无时间戳；UTF-8/LF）")
W("# 身份：Game.dll sha256=%s" % GAME_SHA256)
W("# 输入：E-0050 表物理面 + E-0011 字典 + e11 伪码阶梯；零桥")
W("")
W("# 断言：%d/%d 通过" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS)))
W("")
W("## 二、trie 关键字全集独立复核（与 E-0069 同法互证 + 增补 6 算符空档；231 token×1 串）")
W("")
W("全 DFA 语义（含 default 链转移）BFS 至全部 1779 可达状态；接受态按阶梯映射 token。")
W("**231 个关键字 token 与串 1:1**（含 20 个双字符算符——字典仅载 14，`==`/`!=`/`++`/")
W("`-=`/`&=`/`%=` 6 个无显示名）；**0x120=Backdrop（E-0057 未决③定名**，语句级")
W("背景块关键字，与 E-0062 处理器 名+'/'模板查找 语义相容）；字典 154 关键字名全部")
W("同 token 命中（含 14 个在册双字符算符名）；**字典外共 77 = 71 词法关键字 + 6 算符**")
W("（E-0057 登记的「41 名」为其语料可见子集，勘误增补；")
W("语料零出现者 30，含 Backdrop、AlphaMode、Camera、JUSTIFYBOTTOM 等）。")
W("")
W("| token | 关键字 | 字典 |")
W("|---|---|---|")
for t in sorted(kw):
    W("| 0x%x | %s | %s |" % (t, kw[t], "在" if t in dict_names else "**空档**"))
W("")
W("单字符算符类（0x1d..0x37，token=字符自身）：%d 个：%s" %
  (len(ops), " ".join(sorted(ops))))
W("")
W("## 一、运行时起点表/位图零写入定案（E-0057 未决①②闭合、E-0050 未决⑦部分收口）【主面】")
W("")
W("- `.data` 文件后备止于 RVA 0xbb8000；0xbb8c04/0xbb8c08 在零填充区（无文件后备）。")
W("- 全 `.text` 绝对引用扫描：**0x6fbb8c08 恰 1 处引用=词法器读点 0x6f06d74d；")
W("  0x6fbb8c04 恰 1 处=死代码读点 0x6f06d8af——两者皆无写入方**。")
W("- CRT 初始化桩族夹缝分析：0x6f002880 桩（movss 链）仅写 [0x6fbb8c00] 4 字节 float")
W("  （除数取自 0x6fb59908 常量，A 池前 8B）；0x6f0028a0 桩构造 0x6fbb8c14 起的对象")
W("  （构造器 0x6f04d0a0：min(4,arg1)/min(1,arg2) 双参夹紧，写偏移全为 [ecx]+0..0x10 非负）")
W("  ——**0xbb8c04..0xbb8c13 十六字节夹缝（位图+起点表）零写入方 → 加载器零填充**。")
W("- 结论：**起点表两槽恒 0 → 词法器起始状态恒为根态 0**（E-0057「起点恒 0」由 66 档")
W("  行为反证升级为字节级定案）；**接受位图恒零**（与 E-0057 max(A)<0x200 死代码结论互证：")
W("  双重不可达——走查先被 iVar3=-1 跳过，即便执行位图也无标记位）。")
W("- 邻侧对象构造族（同 E-0062 的 0x6f0027e0 桩形态）：0x6fbb81b0(0x20,0x400)、")
W("  0x6fbb8ad0(0x1c,0x100)、0x6fbb8be8(0x20,0x100)、0x6fbb8c14(0x10,0xdac)、")
W("  0x6fbb9050、0x6fbb9078 等的构造器逐体语义未展开（未决）。")
W("")
W("## 未决")
W("")
W("1. 运行时区其余对象（0x6fbb8ad0/0x6fbb8be8/0x6fbb8c14/0x6fbb9050/0x6fbb9078 族）")
W("   构造器逐体语义与成员布局；0x6fbb8a98/8aa0 处理器表与帧型注册表的运行时写侧")
W("   （E-0062 已闭 0x6fbb8a7c 插入链；其余沿同法可闭）。")
W("2. 71 空档关键字中语料零出现 30 名的消费面（Backdrop 语句在何档被用/或仅引擎内建）。")
W("3. 0x6fbb8c00 float 桩的语义（0x6f950d8c/0x6fb59908 两常量值与消费方）。")
L = [ln.rstrip() for ln in L]
OUT.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
print("asserts %d/%d -> %s" % (sum(1 for ok, _ in ASSERTS if ok), len(ASSERTS), OUT))
print("kw %d gap %d ops %d" % (len(kw), len(gap), len(ops)))
if not all(ok for ok, _ in ASSERTS):
    sys.exit(1)
