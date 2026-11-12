#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0172_loadflag.py v1 — E-0172 F-LOADFLAG 装载序静态残项（取证窗乙，2026-11-12）。

B1 Allow Local Files→本地目录覆盖规则接线（Storm#263 setter + mode 全局 0x1504c44c
   读写普查 + 288/267/279/255/293 派生序 + Game.dll 闸/镜像/JASS 强制括号）
B2 med/low 0x26/0x27 返回来源（FUN_6f794870→FUN_6f7bc810 尾部两值化→FUN_6f155ab0
   四返回路径）

零桥：Storm.dll 与 Game.dll 直接读字节（复用 E-0033 Pe / E-0034 decode_one，只读
import）；Game.dll 函数体以本刀 2 份 REA raw（共享热桥，目标未切）互证，探针从 raw
content[].text 提取伪码摘录入摘要（自足），并逐份断言 subject sha256。
共用解码器缺口（FF 组 push m32、0B/09 or、85 test）以本探针局部扩展补齐（长度精确，
不改共用文件）。

用法: python -I probe_e0172_loadflag.py <repo根> <输出摘要.txt>
输出: 摘要 + [PASS] 断言计数（exit 0/1）；双跑同哈希。
"""
import hashlib
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_e0033_imports import Pe                    # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable, modrm_len  # noqa: E402

REPO = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
    REPO, "evidence", "summaries", "e0172-loadflag.txt")
CORPUS = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
RAW_A = os.path.join(REPO, "evidence", "raw",
                     "out-20261112030722-e0172a-loadflag-qjn1.json")
RAW_B = os.path.join(REPO, "evidence", "raw",
                     "out-20261112031215-e0172b-loadflag2-kqrh.json")

MODE_G = 0x1504c44c          # Storm mode 全局（BSS）
CHAIN_HEAD = 0x150494bc      # 档案链头（E-0044）

L = []
A = L.append
CK = {"p": 0, "f": 0}


def ck(cond, label):
    CK["p" if cond else "f"] += 1
    if not cond:
        A("!! FAIL: %s" % label)
    return cond


def sha(b):
    return hashlib.sha256(b).hexdigest()


# ── 载入与哈希门 ──
storm = Pe(os.path.join(CORPUS, "Storm.dll"))
game = Pe(os.path.join(CORPUS, "Game.dll"))
ck(sha(storm.data) == STORM_SHA, "S0 Storm.dll sha256")
ck(sha(game.data) == GAME_SHA, "S0 Game.dll sha256")
A("A. 目标：Storm.dll sha256 %s / Game.dll sha256 %s（均与 E-0044/E-0048/E-0132 同档）"
  % (STORM_SHA[:16] + "…", GAME_SHA[:16] + "…"))


# ── 局部解码扩展（长度精确；先试共用 decode_one，缺口本地补）──
def dec1(data, off, va):
    try:
        return decode_one(data, off, va)
    except Undecodable:
        b = data
        op = b[off]
        if op == 0xFF:                      # FF /0..7（inc/call/jmp/push m32）
            n, mod, rm = modrm_len(b, off + 1)[:3]
            return 1 + n, "ffgrp", "/%d" % ((b[off + 1] >> 3) & 7)
        if op in (0x0B, 0x09):              # or r32,r/m32 / or r/m32,r32
            n, mod, rm = modrm_len(b, off + 1)[:3]
            return 1 + n, "or", "r/rm"
        if op == 0x85:                      # test r/m32,r32
            n, mod, rm = modrm_len(b, off + 1)[:3]
            return 1 + n, "test", "rm,r"
        raise


def s_off(rva):
    return storm.off(rva)


def g_off(va):
    return game.off(va - 0x6F000000)


def s_walk(start_rva, stop_rva=None, limit=80):
    out = []
    rva = start_rva
    for _ in range(limit):
        if stop_rva is not None and rva >= stop_rva:
            break
        try:
            n, m, a = dec1(storm.data, s_off(rva), 0x150000000 + rva)
        except Exception:
            out.append((rva, storm.data[s_off(rva):s_off(rva) + 8].hex(" "), "UNDEC", ""))
            return out
        out.append((rva, storm.data[s_off(rva):s_off(rva) + n].hex(" "), m, a))
        if m == "ret":
            break
        rva += n
    return out


def g_walk(start_va, stop_va=None, limit=80):
    out = []
    va = start_va
    for _ in range(limit):
        if stop_va is not None and va >= stop_va:
            break
        try:
            n, m, a = dec1(game.data, g_off(va), va)
        except Exception:
            out.append((va, game.data[g_off(va):g_off(va) + 8].hex(" "), "UNDEC", ""))
            return out
        out.append((va, game.data[g_off(va):g_off(va) + n].hex(" "), m, a))
        if m == "ret":
            break
        va += n
    return out


def fmt(insns):
    return "\n".join("  %08x  %-20s %s %s" % (va, b, m, a) for va, b, m, a in insns)


# ── raw 提取 ──
def raw_items(path):
    d = json.load(open(path, encoding="utf-8"))
    out = []
    for r in d["results"]:
        tool = r["call"]["tool"]
        sel = r["call"].get("args", {}).get("procedure") or \
            r["call"].get("args", {}).get("address")
        t = json.loads([c["text"] for c in r["result"]["content"]
                        if c.get("type") == "text"][0])
        ck(t.get("subject", {}).get("digest", {}).get("sha256") == GAME_SHA,
           "raw subject sha256 %s/%s" % (os.path.basename(path), sel))
        out.append((tool, str(sel), t.get("normalized_result")))
    return out


RA = raw_items(RAW_A)
RB = raw_items(RAW_B)
ck(len(RA) == 11 and len(RB) == 7, "raw 调用数 11+7")


def pc(sel, bag=RA + RB):
    for tool, s, nr in bag:
        if tool == "procedure_pseudo_code" and s == sel:
            return nr
    return None


# ════════ B1：Storm 侧 ════════
A("")
A("B1. Storm 侧：#263 = mode 全局 0x1504c44c 的 stdcall setter（E-0044 未决⑥ 收口）")
sexp = storm.exports()
ck(sexp["base"] == 101 and sexp["nfunc"] == 814, "S1 导出表 Base=101/nfunc=814")
ORD_RVA = {}
for o in (255, 263, 267, 279, 288, 293):
    rva = sexp["table"][o][0]
    ORD_RVA[o] = rva
    A("  Ordinal_%d = RVA 0x%x（%s）" % (o, rva, sexp["table"][o][1] or "纯序号无名"))
ck(ORD_RVA == {255: 0x216D0, 263: 0x22220, 267: 0x22A90,
               279: 0x22660, 288: 0x22250, 293: 0x22AE0},
   "S1 序号→RVA 六元组")

body263 = storm.data[s_off(0x22220):s_off(0x22220) + 0x14]
ck(body263.hex(" ") ==
   "55 8b ec 8b 45 08 a3 4c c4 04 15 b8 01 00 00 00 5d c2 04 00",
   "S2 #263 体 20 字节（mov eax,[ebp+8]; mov [0x1504c44c],eax; mov eax,1; ret 4）")
A("  #263 体：arg1 整参直写 mode 全局 0x1504c44c，恒返 1，stdcall ret 4。BSS 初值：")
try:
    storm.off(MODE_G - 0x15000000)
    A("  0x1504c44c 有文件后备（意外）")
    ck(False, "S2 mode 全局应无文件后备")
except ValueError as e:
    A("  0x1504c44c 落 .data 未初始化尾部（%s）→ 磁盘无字节、运行清零，"
      "首调 #263 前 mode=0" % e)
    ck(True, "S2 mode 全局 BSS")

# 0x1504c44c 全档引用普查（唯一写方定案）
A("")
A("C. mode 全局 0x1504c44c 读写普查（全文件 disp32 扫描 + 所属导出定界）")
pat = struct.pack("<I", MODE_G)
hits = []
i = 0
while True:
    j = storm.data.find(pat, i)
    if j < 0:
        break
    hits.append(j)
    i = j + 1
inv = sorted((rva, o) for o, (rva, n) in sexp["table"].items() if rva)


def owner_ord(rva):
    prev = None
    for r, o in inv:
        if r <= rva:
            prev = o
        else:
            break
    return prev


def owner_fn(rva):
    fn = None
    for r, o in inv:
        if r <= rva:
            fn = r
        else:
            break
    return fn


rows = []
for h in hits:
    va = None
    for name, vaddr, span, raddr, rsize in storm.sections:
        if raddr <= h < raddr + rsize:
            va = 0x15000000 + vaddr + (h - raddr)
            break
    site_rva = va - 0x15000000
    fn = owner_fn(site_rva)
    insn = None
    cur = fn
    for _ in range(900):
        try:
            n, m, a = dec1(storm.data, s_off(cur), 0x15000000 + cur)
        except Exception:
            break
        if cur <= site_rva - 1 and cur + n >= site_rva + 4:
            insn = (cur, m, a)
            break
        cur += n
    rows.append((site_rva, owner_ord(site_rva), insn))
expect = [
    (0x2174F, 255, "mov eax, [0x1504c44c]"),
    (0x22227, 263, "mov [0x1504c44c], eax"),
    (0x22254, 288, "mov eax, [0x1504c44c]"),
    (0x22665, 279, "mov ecx, [0x1504c44c]"),
    (0x22A95, 267, "mov ecx, [0x1504c44c]"),
    (0x22AF5, 293, "mov ecx, [0x1504c44c]"),
    (0x22B83, 293, "mov eax, [0x1504c44c]"),
]
for (site, o, insn), (esite, eo, etxt) in zip(rows, expect):
    got = ("%s %s" % (insn[1], insn[2])) if insn else "?"
    A("  0x%05x  Ordinal_%-3d  %s" % (site, o, got))
    ck(site == esite and o == eo, "C 站点/所属 %s" % hex(esite))
    ck(got == etxt, "C 站点指令 %s" % hex(esite))
ck(len(rows) == 7, "C 引用站恰 7 处（全 .text，无数据引用）")
writes = [r for r in rows if r[2] and r[2][2].startswith("[0x1504c44c")]
ck(len(writes) == 1 and writes[0][2][0] == 0x22226 and owner_ord(0x22226) == 263,
   "C 唯一写方 = #263（指令@0x22226 mov [0x1504c44c],eax）")

# 288 派生序全解
A("")
A("D. Storm 查询/开档入口的 mode 派生序（flags bit0=相对路 / bit1=basename 路，E-0048）")
ins288 = s_walk(0x22250, 0x22297)
A("  #288（存在性查询）头 0x22250..：")
A(fmt(ins288[:13]))
t288 = [(m, a) for _, _, m, a in ins288]
ck(("mov", "eax, [0x1504c44c]") in t288[:4], "D288 读 mode")
ck(("test", "al, 0x1") in t288 and ("cmovne", "esi, ecx") in t288,
   "D288 bit0→esi（mov ecx,1 预置 + cmovne）")
ck(("test", "al, 0x2") in t288 and ("or", "esi, 0x2") in t288,
   "D288 bit1→esi|=2")
ck(("mov", "ecx, [0x150494bc]") in t288, "D288 读档案链头")
ck(("or", "esi, 0x1") in t288, "D288 链头<=0 且 mode==0 强置 bit0（兜底）")
ck(("cmp", "byte [edi], 0x0") in t288 and ("push", "0x57") in t288,
   "D288 空名 SetLastError(0x57)（与 266 同族，E-0044）")

for o, head in ((267, 0x22A90), (279, 0x22660)):
    ins = s_walk(head, head + 0x20)
    A("  #%d 头 0x%x..：" % (o, head))
    A(fmt(ins[:8]))
    t = [(m, a) for _, _, m, a in ins]
    ck(("mov", "ecx, [0x1504c44c]") in t[:4], "D%d 读 mode" % o)
    ck(("test", "cl, 0x1") in t and ("cmovne", "eax, edx") in t,
       "D%d bit0→eax（xor eax,eax; mov edx,1 预置）" % o)
    ck(("test", "cl, 0x2") in t, "D%d bit1 测试在头段" % o)

ins255 = s_walk(0x2174E, 0x2174E + 0x14)
A("  #255 0x2174e..（读 mode 后与形参按位或再测位）：")
A(fmt(ins255[:6]))
t255 = [(m, a) for _, _, m, a in ins255]
ck(t255[0] == ("mov", "eax, [0x1504c44c]"), "D255 读 mode")
ck(t255[1] == ("or", "r/rm"), "D255 or eax,[ebp+0x10]（opcode 0b，局部扩展解）")

ins293a = s_walk(0x22AE0, 0x22B11)
A("  #293（重开）头 0x22ae0..（站点①）：")
A(fmt(ins293a))
t293a = [(m, a) for _, _, m, a in ins293a]
ck(("mov", "ecx, [0x1504c44c]") in t293a[:8], "D293① 读 mode")
ck(("test", "cl, 0x1") in t293a and ("cmovne", "eax, edx") in t293a,
   "D293① bit0 派生同族")
ck(storm.data[s_off(0x22B82):s_off(0x22B82) + 5].hex(" ") == "a1 4c c4 04 15",
   "D293② 0x22b82 mov eax,[0x1504c44c]（关旧后重算 mode 再 0x22820 重开，E-0044）")

# ════════ B1：Game.dll 侧 ════════
A("")
A("E. Game.dll 闸与镜像：注册表开关 → FUN_6f021080 → Storm#263")
pre = game.data[g_off(0x6F020E20):g_off(0x6F020E20) + 24]
ck(pre.hex(" ") ==
   "55 8b ec 83 ec 0c 8d 45 fc 53 50 33 db 53 68 80 0b 95 6f 68 94 0b 95 6f",
   "E 闸前段压参序（&out/0/\"Allow Local Files\"/\"Warcraft III\"）")
s_ALF = game.data[g_off(0x6F950B80):g_off(0x6F950B80) + 17]
s_W3 = game.data[g_off(0x6F950B94):g_off(0x6F950B94) + 13]
ck(s_ALF.rstrip(b"\0") == b"Allow Local Files", "E 串 0x6f950b80")
ck(s_W3.rstrip(b"\0") == b"Warcraft III", "E 串 0x6f950b94")
post = game.data[g_off(0x6F020E3D):g_off(0x6F020E3D) + 0x11]
ck(post.hex(" ") ==
   "85 c0 74 06 39 5d fc 0f 95 c3 8b cb e8 32 02 00 00",
   "E test/cmp [ebp-4],ebx/setne/mov ecx,ebx/call 0x6f021080（读值非 0 布尔化）")

ins1080 = g_walk(0x6F021080)
A("  FUN_6f021080 全解（0x6f021080，12 字节 + 尾）：")
A(fmt(ins1080))
t1080 = [(m, a) for _, _, m, a in ins1080]
ck(t1080[0] == ("mov", "[0x6fbb7ff8], ecx"), "E1080 镜像存 ECX")
ck(t1080[1][0] == "call" and t1080[1][1] == "0x6f0497d0", "E1080 调 0x6f0497d0")
ck(t1080[2] == ("mov", "eax, [0x6fbb7ff8]"), "E1080 回读镜像")
ck(t1080[3][0] == "neg" and t1080[4][0] == "sbb" and
   t1080[5] == ("and", "eax, 0x3"), "E1080 neg/sbb/and3 → (flag!=0)?3:0")
ck(t1080[6][0] == "push" and t1080[7][1] == "0x6f1205ec" and t1080[8][0] == "ret",
   "E1080 push mode → 调 #263 thunk → ret")

ck(game.data[g_off(0x6F020E10):g_off(0x6F020E10) + 5].hex(" ") ==
   "a1 f8 7f bb 6f" and game.data[g_off(0x6F020E10) + 5] == 0xC3,
   "E FUN_6f020e10 = mov eax,[0x6fbb7ff8]; ret（getter）")
ck(game.data[g_off(0x6F0497D0):g_off(0x6F0497D0) + 6].hex(" ") ==
   "89 0d f4 85 bb 6f" and game.data[g_off(0x6F0497D0) + 6] == 0xC3,
   "E FUN_6f0497d0 = mov [0x6fbb85f4],ecx; ret（第二镜像 setter）")

# IAT/序号映射（经 thunk disp32 解析，不猜槽位）
iat = {}
for dll, items in game.imports():
    if "Storm" in dll:
        for kind, val, slot in items:
            if kind == "ord":
                iat[slot] = val


def thunk_ord(va):
    b = game.data[g_off(va):g_off(va) + 6]
    if b[0] != 0xFF or b[1] != 0x25:
        return None
    tgt = struct.unpack_from("<I", b, 2)[0]
    return tgt, iat.get(tgt)


THUNKS = {0x6F12061C: 423, 0x6F1205EC: 263, 0x6F1205F8: 266, 0x6F120610: 268,
          0x6F1205DA: 252, 0x6F1205E0: 253, 0x6F120622: 465, 0x6F120634: 501,
          0x6F120646: 425, 0x6F12071E: 265, 0x6F120724: 269, 0x6F1205CE: 403,
          0x6F120628: 401, 0x6F1205D4: 578, 0x6F120682: 509, 0x6F1206E2: 506,
          0x6F12075A: 569}
A("  thunk→序号映射（jmp [IAT] 解析）：")
for t, o in sorted(THUNKS.items()):
    r = thunk_ord(t)
    A("    0x%x → jmp[0x%x] → Ordinal_%d %s" % (t, r[0], r[1],
                                                "" if r[1] == o else "!!预期 %d" % o))
    ck(r[1] == o, "E thunk %s → Ordinal_%d" % (hex(t), o))
ck(thunk_ord(0x6F1205EC) == (0x6F94E5B4, 263), "E #263 IAT 槽 0x6f94e5b4")
ck(255 not in iat.values(), "E 序号 255 不在 Game.dll 导入面（Storm 内部/他消费者）")

# 全 .text 普查（Game.dll）
def g_text():
    for name, vaddr, span, raddr, rsize in game.sections:
        if name == ".text":
            return vaddr, raddr, rsize
    raise ValueError


tv, tr, tsz = g_text()
tb = game.data[tr:tr + tsz]


def g_disp_hits(va32):
    patb = struct.pack("<I", va32)
    out = []
    j = 0
    while True:
        k = tb.find(patb, j)
        if k < 0:
            break
        out.append(0x6F000000 + tv + k)
        j = k + 1
    return out


def g_callers(target):
    out = []
    for k in range(len(tb) - 5):
        if tb[k] == 0xE8:
            rel = struct.unpack_from("<i", tb, k + 1)[0]
            va = 0x6F000000 + tv + k
            if va + 5 + rel == target:
                out.append(va)
    return out


A("  Game.dll .text 普查：")
h7ff8 = g_disp_hits(0x6FBB7FF8)
h85f4 = g_disp_hits(0x6FBB85F4)
ck(sorted(h7ff8) == [0x6F020E11, 0x6F021082, 0x6F02108C],
   "E 0x6fbb7ff8 disp32 模式位置恰 3 处（getter@+1/存@+2/回读@+1）")
ck(sorted(h85f4) == [0x6F048B81, 0x6F0497D2],
   "E 0x6fbb85f4 disp32 模式位置恰 2 处（getter 0x6f048b80 @+1 / setter 0x6f0497d0 @+2）")
A("  第二镜像 0x6fbb85f4 读方 FUN_6f048b80 = mov eax,[0x6fbb85f4]; ret——"
  "零 E8 调用方、零数据引用（静态无活消费者）：")
ck(game.data[g_off(0x6F048B80):g_off(0x6F048B80) + 5].hex(" ") ==
   "a1 f4 85 bb 6f" and game.data[g_off(0x6F048B80) + 5] == 0xC3,
   "E FUN_6f048b80 getter 字节")
ck(g_callers(0x6F048B80) == [], "E getter 0x6f048b80 无 E8 调用方")
ck(struct.pack("<I", 0x6F048B80) not in game.data, "E getter 地址无数据引用")

A("  FUN_6f048b40（E-0138 未决①「重开前中间体」本体，caller=0x6f021185 ∈ "
  "FUN_6f021140 质量三态）：")
ck(g_callers(0x6F048B40) == [0x6F021185], "E FUN_6f048b40 唯一 caller 0x6f021185")
insb40 = g_walk(0x6F048B40, 0x6F048B74)
A(fmt(insb40))
tb40 = [(m, a) for _, _, m, a in insb40]
ck(tb40[0] == ("mov", "ecx, 0x6fbb8434") and tb40[1][1] == "0x6f1577e0",
   "E b40 进锁 0x6f1577e0(对象 0x6fbb8434)")
ck(any(m == "call" and a == "0x6f04ad20" for m, a in tb40),
   "E b40 调 0x6f04ad20(对象 0x6fbb844c, 0)")
ck(tb40[-1][0] == "jmp" and tb40[-1][1] == "0x6f158440",
   "E b40 尾跳 0x6f158440（解锁族，0x6f158460 同族）")
A("  （清零 0x6fbb84d8/0x6fbb84dc 两全局；0x6f04ad20 语义未开，沿留）")
ck(g_callers(0x6F1205EC) == [0x6F021098], "E #263 thunk 调用点恰 1（0x6f021098）")
ck(sorted(g_callers(0x6F021080)) == [0x6F020E49, 0x6F1FBBB4, 0x6F1FBBCB],
   "E FUN_6f021080 调用点 3（闸 1 + JASS 括号 2）")
ck(g_callers(0x6F020E10) == [0x6F1FBBA8], "E getter 调用点恰 1")
ck(g_callers(0x6F794870) == [0x6F2CE45D], "E FUN_6f794870 调用点恰 1（E-0132 同）")

# ════════ B1：JASS 强制括号 ════════
A("")
A("F. JASS native 强制括号：StartMeleeAI/StartCampaignAI → FUN_6f1fbb70")
reg = game.data[g_off(0x6F1EF3DD):g_off(0x6F1EF3DD) + 0x28]
ck(reg[:20].hex(" ") ==
   "68 d8 7d 96 6f ba 78 fa 96 6f b9 50 81 1f 6f e8 1f 43 5f 00",
   "F 注册① push '(Hplayer;S)V'; mov edx,'StartMeleeAI'; mov ecx,0x6f1f8150")
ck(reg[20:40].hex(" ") ==
   "68 d8 7d 96 6f ba 88 fa 96 6f b9 00 81 1f 6f e8 0b 43 5f 00",
   "F 注册② push '(Hplayer;S)V'; mov edx,'StartCampaignAI'; mov ecx,0x6f1f8100")
for va, s in ((0x6F967DD8, "(Hplayer;S)V"), (0x6F96FA78, "StartMeleeAI"),
              (0x6F96FA88, "StartCampaignAI")):
    o = g_off(va)
    e = game.data.index(b"\0", o)
    ck(game.data[o:e].decode("latin1") == s, "F 串 %s@%s" % (s, hex(va)))

ins1f = g_walk(0x6F1FBBA8, 0x6F1FBBD0)
A("  FUN_6f1fbb70 强制段 0x6f1fbba8..0x6f1fbbd0：")
A(fmt(ins1f))
seq1f = [(m, a) for _, _, m, a in ins1f]
ck(seq1f[0][0] == "call" and seq1f[0][1] == "0x6f020e10", "F 读旧值")
ck(seq1f[1] == ("mov", "ecx, 0x1") and seq1f[2] == ("mov", "esi, eax"),
   "F ECX=1 强制开 + 旧值存 ESI")
ck(seq1f[3][0] == "call" and seq1f[3][1] == "0x6f021080", "F 施加强制")
ck(any(m == "call" and a == "0x6f895040" for m, a in seq1f), "F 包裹操作 0x6f895040")
ck(seq1f[-2] == ("mov", "ecx, esi") and seq1f[-1][0] == "call"
   and seq1f[-1][1] == "0x6f021080", "F 还原旧值")
ck(game.data[g_off(0x6F1F8167):g_off(0x6F1F8167) + 2].hex(" ") == "6a 01",
   "F StartMeleeAI(0x6f1f8150) 包装 push 1")
ck(game.data[g_off(0x6F1F8117):g_off(0x6F1F8117) + 2].hex(" ") == "6a 00",
   "F StartCampaignAI(0x6f1f8100) 包装 push 0")
A("  FUN_6f895040（REA raw 伪码）：FUN_6f1c3330(ECX) 查对象；门 "
  "( [+0x2d8] & [+0x2d4] ) != 0xffffffff → FUN_6f044150()!=0 → FUN_6f8a0b00(EDX)。"
  "（AI 脚本装载执行体，深链未开）")
ck(pc("0x6f895040") is not None, "F raw 含 0x6f895040 伪码")

# ════════ B2：0x26/0x27 返回来源 ════════
A("")
A("G. B2 med/low 0x26/0x27 返回来源定案（FUN_6f2ce350→FUN_6f794870→FUN_6f7bc810→FUN_6f155ab0）")
A("  G1 FUN_6f794870（E-0132 记返回 5/0x26/0x27）：raw 伪码——ECX=id；id==0→5；"
  "FUN_6f157840(0) 锁；桶表 0x6fbee678+12*(id&1) 走查 node[+0xc]==id，miss→解锁返 5；"
  "命中→返回值直通 FUN_6f7bc810。")
ck("FUN_6f7bc810" in (pc("0x6f794870") or ""), "G1 伪码含直通调用")
c1 = game.data[g_off(0x6F7948EC)]
rel1 = struct.unpack_from("<i", game.data, g_off(0x6F7948EC) + 1)[0]
ck(c1 == 0xE8 and 0x6F7948EC + 5 + rel1 == 0x6F7BC810,
   "G1 0x6f7948ec call 0x6f7bc810")
ck(game.data[g_off(0x6F7948F1):g_off(0x6F7948F1) + 2].hex(" ") == "8b f0",
   "G1 MOV ESI,EAX")
ck(game.data[g_off(0x6F794911):g_off(0x6F794911) + 2].hex(" ") == "8b c6",
   "G1 MOV EAX,ESI（返回值直通）")

A("  G2 FUN_6f7bc810 = Patch 段写入 + Prepatch 处理委托 + bnupdate 启动器调用"
  "（E-0132「void/eax 残留不可归因」由此勘误：返回值系显式两值化计算）。")
ck(game.data[g_off(0x6F7BC85F):g_off(0x6F7BC85F) + 5].hex(" ") ==
   "b8 05 00 00 00", "G2 +0x5c==0 旁路 EAX 预置 5")
jzb = game.data[g_off(0x6F7BC864):g_off(0x6F7BC864) + 6]
ck(jzb[0] == 0x0F and jzb[1] == 0x84 and
   0x6F7BC864 + 6 + struct.unpack_from("<i", jzb, 2)[0] == 0x6F7BCA08,
   "G2 JZ 长形 → 0x6f7bca08 出口段（EAX 保持 5）")
ck(game.data[g_off(0x6F7BC9FD):g_off(0x6F7BC9FD) + 11].hex(" ") ==
   "48 f7 d8 5e 1b c0 f7 d8 83 c0 26",
   "G2 尾部 DEC/NEG/POP ESI/SBB(1b c0)/NEG/ADD 0x26 序")
ck(game.data[g_off(0x6F7BCA05):g_off(0x6F7BCA05) + 3].hex(" ") == "83 c0 26",
   "G2 ADD EAX,0x26")
A("     两值化语义：r=FUN_6f155ab0() 返回；DEC r-1→NEG（CF=0 iff r==1）→"
  "SBB EAX,EAX/NEG→(r!=1)?1:0→+0x26 ⇒ **r==1→0x26；r!=1→0x27**"
  "（与 +0x5c==0 旁路 5 合成三返回值 5/0x26/0x27）")

A("  G3 FUN_6f155ab0 = Prepatch.lst 处理器 + bnupdate.exe 启动器（四返回路径，字节定案）：")
A("     ret 0  = 路径表 ECX==NULL（Ordinal_465(0x57) 后 xor eax,eax @0x6f155ad7）")
A("     ret 1  = 命令串空（0x6f155e84 cmp/jz→0x6f155f03）或全部 CreateProcessA 成功"
  "（mov eax,1 @0x6f155f05）→ **0x26 源**")
A("     ret 2  = 某 CreateProcessA 失败（call edi 后 0x6f155ee1 test/jz→0x6f155f3a，"
  "mov eax,2）")
A("     ret 4  = #266 开档失败（0x6f155b55 test/jz→0x6f155f24）或补丁级别 0<v<5"
  "（Ordinal_251 查询、Ordinal_252 关档，同落 f24，mov eax,4）")
ck(game.data[g_off(0x6F155AD7):g_off(0x6F155AD7) + 2].hex(" ") == "33 c0",
   "G3 xor eax,eax（ret 0）")
ck(game.data[g_off(0x6F155F05):g_off(0x6F155F05) + 5].hex(" ") == "b8 01 00 00 00",
   "G3 mov eax,1（ret 1 → 0x26 源）")
ck(game.data[g_off(0x6F155F26):g_off(0x6F155F26) + 5].hex(" ") == "b8 04 00 00 00",
   "G3 mov eax,4（ret 4）")
ck(game.data[g_off(0x6F155F3D):g_off(0x6F155F3D) + 5].hex(" ") == "b8 02 00 00 00",
   "G3 mov eax,2（ret 2）")
ck(game.data[g_off(0x6F155B55):g_off(0x6F155B55) + 2].hex(" ") == "85 c0",
   "G3 #266 调用后 TEST EAX,EAX")
jzB = game.data[g_off(0x6F155B57):g_off(0x6F155B57) + 6]
ck(jzB[0] == 0x0F and jzB[1] == 0x84 and
   0x6F155B57 + 6 + struct.unpack_from("<i", jzB, 2)[0] == 0x6F155F24,
   "G3 #266 失败 JZ→0x6f155f24（ret 4 块）")
ck(game.data[g_off(0x6F155EE1):g_off(0x6F155EE1) + 4].hex(" ") == "85 c0 74 55"
   and 0x6F155EE3 + 2 + 0x55 == 0x6F155F3A,
   "G3 CreateProcessA(call edi) 失败 JZ→0x6f155f3a（ret 2 块）")
A("     体（raw 伪码）：路径表逐项 #266(path,0,0,&h) 开档 → Ordinal_251 查级别，"
  "0<v<5 即已打补丁→Ordinal_252 关档 ret 4 → Ordinal_268(h,\"Prepatch.lst\") → "
  "逐行 \"delete \"/\"extract \"/\"execute \" 命令（DeleteFileA / CreateFileA+"
  "WriteFile / 命令串累积）→ 命令串（无 execute 项时补 \"%s\\bnupdate.exe\"）逐项 "
  "CreateProcessA（失败→ret 2）→ 全成→ret 1。")
ck("Prepatch.lst" in (pc("0x6f155ab0") or ""), "G3 伪码含 Prepatch.lst")
ck("bnupdate" in (pc("0x6f155ab0") or ""), "G3 伪码含 bnupdate.exe")
A("  G4 消费面（E-0132 沿引）：FUN_6f2ce350 对 5/0x26/0x27——0x26→FUN_6f057820 退场"
  "（=薄尾调 FUN_6f057830，raw 证），其余→FUN_6f090b00(0x200)。"
  "**0x26/0x27 非 Storm 序号、非质量档查询**（Storm 序号域 101..914，38/39 不在域内；"
  "质量档三态已由 E-0138 落 FUN_6f021140）——实为 bnupdate 启动成败两值。")
ck(pc("0x6f057820") is not None and "FUN_6f057830" in pc("0x6f057820"),
   "G4 0x26 消费方薄壳")

# ── raw 伪码摘录（自足）──
A("")
A("H. raw 伪码摘录（共享热桥 2 job 18 调用；subject 全部 Game.dll e04d1716…）")
for sel, title in (("0x6f794870", "FUN_6f794870"), ("0x6f7bc810", "FUN_6f7bc810"),
                   ("0x6f1fbb70", "FUN_6f1fbb70"), ("0x6f0497d0", "FUN_6f0497d0")):
    t = pc(sel)
    A("  ---- %s（%s）----" % (title, sel))
    for ln in (t or "").splitlines():
        if ln.strip():
            A("  " + ln.rstrip())

# ── 收尾 ──
A("")
A("I. 结论")
A("  B1 闭合：Allow Local Files（Ordinal_423 双跳注册表读，E-0038/E-0017）读值非 0 →")
A("     FUN_6f021080(bool) → 镜像 DAT_6fbb7ff8（getter FUN_6f020e10 仅 JASS 括号消费）")
A("     + 第二镜像 DAT_6fbb85f4（唯一读方 getter 0x6f048b80 静态零引用=无活消费者）")
A("     + Storm#263(3/0) → [0x1504c44c]=mode（BSS，唯一写方 #263）。读方 = 288(存在")
A("     查询)/267((teen) 探测)/279(开文件)/255(mode|=arg)/293(重开×2)——全以 bit0/bit1")
A("     派生 flags；288 链头空且 mode==0 强置 bit0 兜底；flags&3 即 E-0048/E-0093 本地")
A("     盘门（bit0 相对路/bit1 basename 路，0x1f850→0x1f030→GetFileAttributesA 命中")
A("     即 ret2 覆盖档链）。Game.dll 侧 JASS native StartMeleeAI/StartCampaignAI 经")
A("     FUN_6f1fbb70 无视注册表强制 mode=3 装载 AI 脚本（FUN_6f895040）后还原——闸")
A("     0x20e20 单写方 + 本条括号双写方。附带：FUN_6f048b40（E-0138 未决①）体=进锁")
A("     0x6f1577e0+0x6f04ad20(0x6fbb844c,0)+清 0x6fbb84d8/dc+尾跳解锁 0x6f158440，")
A("     唯一 caller 0x6f021185∈FUN_6f021140 质量三态。")
A("  B2 定案：0x26/0x27 = FUN_6f7bc810 尾部对 FUN_6f155ab0（Prepatch.lst+bnupdate.exe")
A("     启动器）返回值的两值化：全成(1)→0x26→FUN_6f057820 退场让更新器换档；任一")
A("     失败(0/2/4)→0x27→FUN_6f090b00(0x200)；会话空(+0x5c==0)→5 同弹窗；未命中→5。")
A("     E-0132「FUN_6f7bc810 为 void、eax 残留不可归因」就此收口。")
A("")
A("J. 适用范围与未决")
A("  适用：静态字节/伪码面（Storm.dll f8f519cf…/Game.dll e04d1716…）。")
A("  未决：① FUN_6f895040 深链（FUN_6f1c3330/FUN_6f044150/FUN_6f8a0b00 的 AI 脚本")
A("     装载语义）；② Ordinal_251 补丁级别查询语义（Storm 侧体）与 0x6f04ad20 语义；")
A("     ③ 255/267/279 的 Game.dll 外消费者（War3.exe/Updater/WorldEdit 面）；④ 运行")
A("     期 mode 实际取值与本地盘覆盖实放（静态不结论）；⑤ FUN_6f155ab0 内 Ordinal_401")
A("     分配器 tag \"W32\\OsBattleNet.cpp\" 行号族归属（PDB 锚，非本刀）；⑥ getter")
A("     0x6f048b80 的间接引用可能性（静态零证据，负结论不外推运行期）。")
A("")
A("K. 断言 %d 过 / %d 败" % (CK["p"], CK["f"]))
A("（探针 probe_e0172_loadflag.py v1；双跑同哈希由摘要 sha256 承载）")

text = "\n".join(L) + "\n"
open(OUT, "w", encoding="utf-8", newline="\n").write(text)
print("wrote %s (%d lines)" % (OUT, len(L)))
print("summary sha256 %s" % sha(text.encode("utf-8")))
print("PASS %d FAIL %d" % (CK["p"], CK["f"]))
sys.exit(0 if CK["f"] == 0 else 1)
