#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0048 零桥探针：Storm!0x1f850 内部路径匹配算法逐支解 + 288/289 查询序号 + 匹配原语族。

编号让面：拟号 E-0047 时渲染窗已在待办行预告 E-0047（FUN_6f0eb9b0 行变换刀），
按让面惯例顺延 E-0048。

只做长度精确线性/CFG 解码与字节事实断言，不做语义命名推断。
（decode_one 对 83 imm8 一律渲染为无符号十六进制；实际 83 /r ib 的立即数
符号扩展——凡 cmp ...,0xff 实为 cmp ...,0xFFFFFFFF。本摘要手解区一律注明。）

证据契约（写码前已立，收口 E-0044 未决③，兼收未决②的查表侧）：
  * 0x1f850 签名：usercall(ECX=起始档案节点, EDX=待查名,
    栈参 +8=flags / +0xc=&archive out / +0x10=&blockentry out / +0x14=&path out 0x104),
    ret 0x10，三出口返回 0/1/2
  * 链遍历：头 [0x150494bc]、沿 [node+4]、ECX 前缀跳过、+0x258(有符号)>0 跳过、
    推进用有符号 <=0 终止
  * 匹配本体：+0x154 非零则前缀拼接(内联串+\+名, 0x104 上限)；
    flags&3 且 volume->+0x114==0 时走 0x1f030 本地盘回退(ret 2)；
    否则 0x20940 MPQ hash 探查(ret 1)；
  * 0x20940：HASH(0)定索引、HASH(1)对 entry+0、HASH(2)对 entry+4、
    free=FFFFFFFF/deleted=FFFFFFFE、locale(word@+8)/platform(byte@+0xa) 严格→宽限两级
  * 0x1fa60：0x7FED7FED/0xEEEEEEEE、toupper 折叠、crypt 表 [0x1504c458]、
    无 '/'→'\\' 折叠（负证据）
  * 0x1f030：flags&2 gamedir+basename、flags&1 gamedir+相对名（'::\\'/'\\\\'/首'\\'除外）、
    GetFileAttributes 归一=存在且非目录、out=_fullpath 规范化、ret 0x4
  * 出参契约：ret2→*out3=规范化本地路径；ret1→*out1=volume、*out2=block 表项；ret0→全零
  * 调用方三点：268@0x22db6（5 push、ret0/2/1 分支落点、bit2 流分支字节）、
    Storm!288@0x222c0、Storm!289@0x22326（均 NULL 出参）

明确不结论：+0x150 立即数(1/2)与指针写入并存的 tagged 语义、+0x154 指针式写入
（0x2015d）与 0x1f850 内联串读法的矛盾、+0x114/+0x258 各写方的业务含义、
268 在 ret0/1/2 之后的全部分支体、运行期覆盖行为。
字段写方一律记 RVA+原始字节，不命名。

输出：evidence/summaries/e0048-storm-path-match.txt（确定性，无时间戳）。
"""

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe                       # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable  # noqa: E402
import probe_e0038_storm_registry as p                   # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0048-storm-path-match.txt"

STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

FIND_1F850 = 0x1F850
END_1F850 = 0x1FA60
LOCALCHK = 0x1F030        # 本地盘存在性检查（ret 2 源）
PATHPREP = 0x1F2F0        # gamedir 相对路径合成 + _fullpath
HASHFN = 0x1FA60          # MPQ HashString
HASHLKUP = 0x20940        # MPQ hash 表探查
END_HASHLKUP = 0x20A20
QUERY_288 = 0x22250
QUERY_289 = 0x222E0
CALL_268 = 0x22DB6        # 268(0x22d20) 内唯一调用点

LIST_HEAD = 0x150494BC
SENTINEL = 0x150494B8
GLOBAL_MODE = 0x1504C44C   # E-0044 已立名
CRYPT_TABLE = 0x1504C458   # crypt/hash 表基址全局
LOCALE_W = 0x1504C2F0      # 缺省 locale (word)
PLATFORM_B = 0x1504C2F2    # 缺省 platform (byte)
CB_FN = 0x1504C2F4         # 回调函数指针槽
CB_ARG = 0x1504C2F8        # 回调第二参槽
GAMEDIR = 0x1504C330       # exe 目录缓存（懒初始化）

STR_BACKSLASH = 0x150437A4   # "\\"
STR_FMT_SS = 0x150437A8      # "%s%s"
STR_COLON_BS = 0x150437B0    # ":\\"
STR_BS_BS = 0x150437B4       # "\\\\"

# 手解区原始字节（decode_one 不覆盖/含符号扩展语义，先断言字节再呈现固定解码）
RAW = {
    # 0x20940 循环体（66 前缀 + 83 符号扩展区），0x209A6..0x20A14
    "hashloop": (
        (0x209A6, 0x20A14),
        "66 8b 75 08 8d 9b 00 00 00 00 8b 55 f8 39 10 8b 55 fc 75 39 "
        "8b 55 f4 39 50 04 8b 55 fc 75 2e 83 78 0c fe 74 28 0f b7 50 08 "
        "66 3b d6 75 05 38 58 0a 74 3b 66 85 d2 74 05 66 3b d6 75 0d "
        "8a 40 0a 84 c0 74 04 3a c3 75 02 8b f9 8b 55 fc 41 23 4d f0 "
        "3b 4d ec 74 0d 8b c1 c1 e0 04 03 c2 83 78 0c ff 75 a7 8b c7 "
        "5f 5e 5b 8b e5 5d c2 08 00",
    ),
    # 0x20940 成功出口（严格命中：返回当前探查索引）
    "hashhit": ((0x20A14, 0x20A1F),
                "5f 5e 8b c1 5b 8b e5 5d c2 08 00"),
    # 0x1f850 imul 行（blockidx*0x2c）
    "imulblk": ((0x1FA03, 0x1FA0E),
                "6b 44 c8 0c 2c 03 83 3c 01 00 00"),
    # 0x1f850 bit2 门与 0x1FF00 检测
    "flag2chk": ((0x1FA1C, 0x1FA2A),
                 "f6 45 08 04 74 08 f7 c1 00 ff 01 00 75 eb"),
    # 0x1f030 属性归一化（shr4/not/and1 = 存在且非目录）
    "attrnorm": ((0x1F0A9, 0x1F0B8),
                 "57 push edi ff 15 c4 11 04 15 call [GetFileAttributesA] "
                 "c1 e8 04 shr eax,4 f7 d0 not eax 83 e0 01 and eax,1"),
}

lines = []
CHECKS = [0, 0]


def check(cond, msg):
    ok = bool(cond)
    CHECKS[0] += 1
    if ok:
        CHECKS[1] += 1
    else:
        lines.append("!! FAIL: %s" % msg)
    return ok


def emit(s=""):
    lines.append(s)
    print(s)


def cfgp(blob, sv, base, start, end, limit=700):
    return p.cfg(blob, sv, base + start, base + end, limit=limit)


def show(d, base, rng=None, raw=False):
    for va in sorted(d):
        r = va - base
        if rng and not (rng[0] <= r < rng[1]):
            continue
        rr, m, a = d[va]
        emit("%06x  %-26s %s %s" % (r, rr if raw else "", m, a))


def raw_at(pe, rva, n):
    o = pe.off(rva)
    return pe.data[o:o + n]


def hexs(b):
    return " ".join("%02x" % x for x in b)


def main():
    storm = Pe(CORPUS / "Storm.dll")
    sha = hashlib.sha256(storm.data).hexdigest()
    emit("# E-0048 Storm!0x1f850 内部路径匹配算法逐支解（零桥）")
    emit("# probe_e0048_storm_path_match.py v1，确定性重生成，无时间戳。")
    emit("")
    emit("## 身份")
    emit("  Storm.dll sha256=%s %dB" % (sha, len(storm.data)))
    check(sha == STORM_SHA, "Storm.dll sha256 不符")
    emit("  image_base=0x%x sections=%s" % (
        storm.image_base,
        ", ".join("%s@rva0x%x+0x%x(raw0x%x)" % (n, v, s, r)
                  for n, v, s, r, _ in storm.sections)))
    name, vaddr, span, raddr, rsize = storm.sections[0]
    check(name == ".text", "第 0 节非 .text")
    blob = storm.data[raddr:raddr + rsize]
    sv = storm.image_base + vaddr
    B = storm.image_base
    emit("  83 /r ib 立即数为符号扩展：摘要中 cmp ...,0xff 一律按 0xFFFFFFFF 读。")
    emit("")

    # ---------- 导出锚 ----------
    emit("## 导出锚（序号→RVA）")
    rva_dd, _sz = storm.dir(0)
    o = storm.off(rva_dd)
    flags_, tdate_, maj_, minv_, name_rva, base_ord, nfunc, nname, afunc, aname, aord = \
        struct.unpack_from("<IIHHIIIIIII", storm.data, o)
    check(base_ord == 101 and nfunc == 814, "导出表形状漂移 base=%d nfunc=%d" % (base_ord, nfunc))
    funcs = [struct.unpack_from("<I", storm.data, storm.off(afunc) + 4 * i)[0]
             for i in range(nfunc)]
    want = {0x22250: None, 0x222E0: None, 0x1F850: None, 0x20940: None,
            0x1FA60: None, 0x1F030: None, 0x1F2F0: None, 0x1FAE0: None,
            0x20600: None, 0x20AF0: None, 0x3A610: None, 0x3A6C0: None,
            0x3AC60: None, 0x1D770: None, 0x2B830: None, 0x3A810: None,
            0x22D20: None, 0x22820: None, 0x22AE0: None}
    for i, frva in enumerate(funcs):
        if frva in want and want[frva] is None:
            want[frva] = base_ord + i
    order = [(0x22250, 288), (0x222E0, 289), (0x22D20, 268), (0x22820, 266),
             (0x22AE0, 293), (0x3A610, 570), (0x3A6C0, 501), (0x3AC60, 503),
             (0x1D770, 465), (0x2B830, 401), (0x3A810, 507)]
    for rva, exp in order:
        check(want[rva] == exp, "RVA 0x%x 序号 %s != %s" % (rva, want[rva], exp))
        emit("  #%d  RVA=0x%05X" % (want[rva], rva))
    emit("  内部函数（无序号导出）：0x1f850 / 0x20940 / 0x1fa60 / 0x1f030 / 0x1f2f0 /"
         " 0x1fae0 / 0x20600 / 0x20af0")
    emit("")

    # ---------- 0x1f850 全 CFG ----------
    emit("## 0x1f850 全 CFG（0x1f850..0x1fa57，164 块）")
    d1 = cfgp(blob, sv, B, FIND_1F850, END_1F850)
    show(d1, B)
    emit("")

    # 序言与出口断言
    check(d1[B + 0x1F850][1] == "push" and d1[B + 0x1F851][1] == "mov",
          "0x1f850 序言形态漂移")
    check(d1[B + 0x1F853][2] == "imm32 0x220", "0x1f850 栈帧非 0x220")
    for ret_va in (0x1F9C4, 0x1F9F8, 0x1FA57):
        check(d1[B + ret_va][1] == "ret" and d1[B + ret_va][2] == "0x10",
              "0x%x 出口非 ret 0x10" % ret_va)
    emit("### 断言批 A：签名/出口")
    emit("  usercall：ECX=起始档案节点（0=链头起）、EDX=待查名；")
    emit("  栈参 +8=flags、+0xc=&archive 出、+0x10=&blockentry 出、+0x14=&path 出(0x104)。")
    emit("  三出口 ret 0x10：0x1f9c4(ret2 前)、0x1f9f8(ret2)、0x1fa57(ret1)；")
    emit("  ret0 经 0x1f9b4 xor eax,eax。返回值：0=未命中、1=MPQ 命中、2=本地盘命中。")
    emit("")

    # 链遍历
    emit("### 断言批 B：链遍历")
    check(d1[B + 0x1F89B][2] == "esi, [0x150494bc]", "链头装载漂移")
    check("cmovle" in d1[B + 0x1F8B2][1], "头 NULL 卫非 cmovle")
    check(raw_at(storm, 0x1F8BE, 2) == b"\x0f\x85", "0x1f8be 非 jne(0f 85)")
    check(d1[B + 0x1F8CF][1].startswith("j"), "0x1f8cf 非条件跳")
    check(raw_at(storm, 0x1F8CF, 2) == b"\x0f\x8f", "+0x258 门非 jg")
    check(raw_at(storm, 0x1F99E, 1) == b"\x8b" and
          d1[B + 0x1F99E][2] == "esi, [esi+0x4]", "推进非 [node+4]")
    check(raw_at(storm, 0x1F9A3, 2) == b"\x7e\x06", "终止非 jle")
    check(d1[B + 0x1F8D5][2] == "ebx, esi" and "cmovne" in d1[B + 0x1F8E3][1],
          "+0x150 间接形态漂移")
    emit("  头 [0x150494bc]，cmovle 有符号卫（≤0 当 NULL）。")
    emit("  ECX 实参一次性读入 [ebp-0x220]；循环头 0x1f8b8：ECX!=0 时沿链")
    emit("  跳过到 esi==ECX 的节点为止（cmp/jne 推进），即「自指定档案起查」。")
    emit("  0x1f8c8 cmp [esi+0x258],0 / 0f 8f(jg)：节点 +0x258 有符号 >0 → 整节点跳过。")
    emit("  0x1f8d5 ebx=esi；esi->+0x150 非零则 ebx=esi->+0x150（volume 间接）。")
    emit("  推进 0x1f99e esi=[esi+4]，0x1f9a3 jle（有符号 ≤0）终止。")
    emit("")

    # +0x154 拼接
    emit("### 断言批 C：+0x154 前缀拼接（内联串）")
    check(raw_at(storm, 0x1F8EC, 7) == b"\x80\xbe\x54\x01\x00\x00\x00",
          "+0x154 byte 测试漂移")
    check(d1[B + 0x1F8F3][1] == "lea" and d1[B + 0x1F8F3][2] == "eax, [esi+0x154]",
          "+0x154 非内联 lea")
    concat_calls = [v for v in (0x1F908, 0x1F920, 0x1F933)
                    if d1[B + v][1] == "call" and d1[B + v][2] == "0x1503a6c0"]
    check(len(concat_calls) == 3, "0x3a6c0 拼接调用非 3 次")
    check(storm.cstr(0x437A4) == "\\", "0x437a4 常量非 \\")
    check(d1[B + 0x1F91A][2] == "0x150437a4", "拼接分隔符非 0x437a4")
    for v in (0x1F8FB, 0x1F90D, 0x1F925):
        check(d1[B + v][2] == "0x104", "0x%x 拼接上限非 0x104" % v)
    emit("  esi->+0x154 首字节非 0 才拼接：SStrCopy(#501) 三连——")
    emit("  local[-0x108]=&node->+0x154（内联串头）；尾接 0x437a4=\"\\\"；再接 EDX 名。")
    emit("  三次调用上限均 0x104；#501 返回已拷长度（0x1f918/0x1f930 add edi,eax 推进）。")
    emit("  拼接结果 edi=&local[-0x108]；无前缀时 edi=EDX 原名（0x1f8e6 mov edi,edx）。")
    emit("")

    # 0x1f030 调用门 + 本地盘分支
    emit("### 断言批 D：本地盘回退门（ret 2 源）")
    check(raw_at(storm, 0x1F941, 3) == b"\xf6\xc1\x03", "flags&3 门漂移")
    check(d1[B + 0x1F94A][2].startswith("[ebx+0x114]"), "+0x114 门漂移")
    check(d1[B + 0x1F95E][2] == "0x1501f030", "0x1f030 调用漂移")
    check(d1[B + 0x1F9C7][2] == "eax, [ebp-0x218]", "ret2 argD 取参漂移")
    check(d1[B + 0x1F9DE][2] == "0x1503a6c0", "ret2 out 拷贝漂移")
    check(raw_at(storm, 0x1F9E5, 5) == b"\xb8\x02\x00\x00\x00", "ret2 返回值漂移")
    emit("  门序：cl=flags 低字节；flags&3==0 → 跳过；ebx(volume) 非空且")
    emit("  [ebx+0x114]!=0 → 跳过；否则 0x1f030(ecx=edi 路径, edx=flags, 栈=local[-0x20c])。")
    emit("  非零返回 → *argD=local（#501 拷贝, 0x104）→ return 2（0x1f9e5 eax=2）。")
    emit("")

    # 0x1f030 本体
    emit("## 0x1f030 本地盘存在性检查（0x1f030..0x1f0bc）")
    d2 = cfgp(blob, sv, B, LOCALCHK, FIND_1F850)
    show(d2, B)
    check(d2[B + 0x1F0BC][1] == "ret" and d2[B + 0x1F0BC][2] == "0x4",
          "0x1f030 非 ret 0x4")
    check(storm.cstr(0x437B0) == ":\\", "0x437b0 常量漂移")
    check(storm.cstr(0x437B4) == "\\\\", "0x437b4 常量漂移")
    labels = p.slot_labels(storm)
    for slot, expect in ((0x150412BC, "MSVCR120.dll!strstr"),
                         (0x150411C4, "KERNEL32.dll!GetFileAttributesA")):
        check(labels.get(slot) == expect, "槽 %x = %s != %s" % (slot, labels.get(slot), expect))
    emit("")
    emit("### 断言批 E：0x1f030 语义")
    emit("  usercall(ecx=待检路径, edx=flags, 栈+8=出参 0x104)，ret 0x4。")
    emit("  flags&3==0 → 直接 return 0（不做本地检查）。")
    emit("  flags&2：0x1f2f0(路径, 出参, mode=1)——gamedir+basename（strrchr '\\' 之后）。")
    emit("  flags&1：路径首字节=='\\\\' 或 strstr(\":\\\\\") 或 strstr(\"\\\\\\\\\") 命中 →")
    emit("    原样 #501 拷贝；否则 0x1f2f0(mode=0)——gamedir+整相对名。")
    emit("  两条合成路之后都 GetFileAttributesA(出参) 归一化：")
    emit("    shr 4 / not / and 1 ≡ 存在且非目录（属性 0x10=目录 → 0）。")
    emit("  返回 1=本地盘命中（出参=规范化路径），0=未命中。")
    emit("")

    # 0x1f2f0 本体
    emit("## 0x1f2f0 gamedir 相对路径合成（0x1f2f0..0x1f3a5）")
    d3 = cfgp(blob, sv, B, PATHPREP, LOCALCHK)
    show(d3, B)
    check(storm.cstr(0x437A8) == "%s%s", "0x437a8 格式串漂移")
    for slot, expect in ((0x15041144, "KERNEL32.dll!GetModuleHandleA"),
                         (0x15041140, "KERNEL32.dll!GetModuleFileNameA"),
                         (0x15041414, "USER32.dll!wsprintfA"),
                         (0x1504128C, "MSVCR120.dll!_fullpath")):
        check(labels.get(slot) == expect, "槽 %x = %s != %s" % (slot, labels.get(slot), expect))
    emit("")
    emit("### 断言批 F：0x1f2f0 语义")
    emit("  usercall(ecx=名, edx=出参, 栈+8=mode)，ret 0x4。")
    emit("  懒初始化 [0x1504c330]：GetModuleHandleA(NULL)→GetModuleFileNameA(..,0x104)")
    emit("  → strrchr(#570,'\\\\') 截文件名 → #503 追加 \"\\\"（0x437a4）。")
    emit("  mode!=0：先 strrchr(名,'\\\\') 取 basename（esi=分隔符后）。")
    emit("  wsprintfA(local[-0x108], \"%s%s\", gamedir, 名)；再 _fullpath(出参, local, 0x104)")
    emit("  ——出参是规范化绝对路径，不截断于 gamedir 之外。")
    emit("")

    # 0x20940 本体
    emit("## 0x20940 MPQ hash 表探查（0x20940..0x20a1e）")
    d4 = cfgp(blob, sv, B, HASHLKUP, END_HASHLKUP)
    show(d4, B)
    emit("")
    emit("### 手解循环体（decode_one 不覆盖 66 前缀；83 imm8 按符号扩展读）")
    (lo, hi), expect = RAW["hashloop"]
    got = hexs(raw_at(storm, lo, hi - lo))
    check(got == expect, "0x20940 循环体字节漂移")
    emit("  %06x: %s" % (lo, expect))
    (lo, hi), expect = RAW["hashhit"]
    got = hexs(raw_at(storm, lo, hi - lo))
    check(got == expect, "0x20940 命中出口字节漂移")
    emit("  %06x: %s   ; pop edi/esi, mov eax,ecx(索引), pop ebx, leave, ret 8" % (lo, expect))
    emit("")
    emit("### 断言批 G：0x20940 语义")
    for h, t in ((0x20951, 0x0), (0x2095F, 0x1), (0x2096E, 0x2)):
        check(d1[B + h][1] == "call" if h in d1 else d4[B + h][1] == "call",
              "hash 调用序漂移 @0x%x" % h)
    check(d4[B + 0x2094D][2] == "edx, edx", "type0 装载漂移")
    check(d4[B + 0x20956][2] == "edx, 0x1", "type1 装载漂移")
    check(d4[B + 0x20964][2] == "edx, 0x2", "type2 装载漂移")
    check(d4[B + 0x20973][2] == "ecx, [ebx+0x138]", "hash 表头漂移")
    check(d4[B + 0x20985][2] == "eax, [ecx+0x18]", "表容量字段漂移")
    check(d4[B + 0x20979][2] == "edx, [ebx+0x140]", "入口数组基址漂移")
    check(d4[B + 0x20998][2] == "eax, 0x4", "入口步进非 <<4(16B)")
    check(raw_at(storm, 0x20990, 3) == b"\x83\xcf\xff",
          "miss 种子 or edi,0xff(符号扩展=0xFFFFFFFF) 漂移")
    emit("  usercall(ecx=archive, edx=名, 栈+8=locale word, +0xc=platform byte)，ret 8。")
    emit("  三路 0x1fa60：type0→探查索引（&容量-1）、type1→对 entry+0、type2→对 entry+4。")
    emit("  表：hdr=[arch+0x138]，容量=[hdr+0x18]（2 的幂，dec 得掩码）；")
    emit("  入口数组=[arch+0x140]，步进 16B（=4 dword，与 0x1f850 idx*2*8 等价）。")
    emit("  探查环：entry+0xC==0xFFFFFFFF(83 imm8 符号扩展, 摘要写 0xff) → 空 → 退出；")
    emit("  命中序（严格）：entry+0==hash1 且 entry+4==hash2 且")
    emit("    word[entry+8]==locale 且 byte[entry+0xa]==platform → 0x20a14 返回当前索引。")
    emit("  宽限链：locale 不匹配时若 entry locale==0 或 ==locale，且")
    emit("    entry platform==0 或 ==platform → edi=ecx（候选，后被者覆盖前者）；")
    emit("  entry+0xC==0xFFFFFFFE（0xfe 符号扩展）=删除槽，继续探查不参与匹配。")
    emit("  环满（回到起点索引 [ebp-0x14]）或遇空槽 → 返回 edi：")
    emit("  0xFFFFFFFF=未命中（种子 or edi,0xff 符号扩展），或最后一个宽限候选索引。")
    emit("  调用点 0x1f850 以 cmp ecx,0xff（同符号扩展=比 0xFFFFFFFF）判定未命中。")
    emit("")

    # 0x1fa60
    emit("## 0x1fa60 MPQ HashString（0x1fa60..0x1fac1）")
    d5 = cfgp(blob, sv, B, HASHFN, 0x1FAE0)
    show(d5, B)
    check(d5[B + 0x1FA6C][2] == "esi, 0x7fed7fed", "种子1漂移")
    check(d5[B + 0x1FA71][2] == "ebx, 0xeeeeeeee", "种子2漂移")
    check(d5[B + 0x1FAA5][2] == "esi, [eax+ecx*4]" and
          d5[B + 0x1FA9B][2] == "eax, [0x1504c458]", "crypt 表引用漂移")
    check(d5[B + 0x1FAA0][2] == "ecx, 0x8", "type<<8 漂移")
    check(labels.get(0x15041294) == "MSVCR120.dll!toupper", "toupper 槽漂移")
    loop = [d5[B + v] for v in range(0x1FA80, 0x1FAB8) if B + v in d5]
    seps = [v for v, (_r, m, a) in zip(range(0x1FA80, 0x1FAB8), loop)
            if (", 0x5c" in a or ", 0x2f" in a)]
    check(not seps, "0x1fa60 循环体出现分隔符处理 %s" % ["%x" % v for v in seps])
    emit("")
    emit("### 断言批 H：HashString")
    emit("  usercall(ecx=串, edx=type)→eax。种子 0x7FED7FED/0xEEEEEEEE；")
    emit("  逐字符 MSVCR120!toupper 折叠后查 crypt 表 [0x1504c458][(type<<8)|upper]。")
    emit("  负证据：循环体（0x1fa80..0x1fab7）无 '/'(0x2f)/'\\\\'(0x5c) 折处理——")
    emit("  匹配折叠仅大小写；分隔符归一不发生在此层（调用方须先统一为 '\\\\'）。")
    emit("  表惰性初始化：各入口 cmp [0x1504c458],0 / mov ecx,0x100001 / call 0x1fae0。")
    emit("")

    # 0x1f850 命中后块表定位
    emit("### 断言批 I：ret1 路径（MPQ 命中→block 表项）")
    (lo, hi), expect = RAW["imulblk"]
    got = hexs(raw_at(storm, lo, hi - lo))
    check(got == expect, "imul 行字节漂移")
    emit("  %06x: %s   ; imul eax,[entries+idx*8+0xc],0x2c ; add eax,[ebx+0x13c]"
         % (lo, "6b 44 c8 0c 2c 03 83 3c 01 00 00"))
    (lo, hi), expect = RAW["flag2chk"]
    got = hexs(raw_at(storm, lo, hi - lo))
    check(got == expect, "bit2 门字节漂移")
    emit("  %06x: %s   ; test byte[ebp+8],4 ; je ; test ecx,0x1ff00 ; jne" % (lo, expect))
    check(d1[B + 0x1FA0E][2] == "ecx, [eax+0xc]", "block flags 读取漂移")
    check(raw_at(storm, 0x1FA13, 2) == b"\x78\x07", "bit31 卫非 js")
    check(d1[B + 0x1FA15][2] == "0x3ee", "错误码非 0x3ee")
    check(d1[B + 0x1FA2A][2] == "ecx, [ebp-0x214]" and
          d1[B + 0x1FA36][2] == "ecx, [ebp-0x21c]", "ret1 出参寄存漂移")
    check(d1[B + 0x1FA45][2] == "eax, 0x1", "ret1 返回值漂移")
    emit("  0x1f9fb：entries=[ebx+0x140]；handle(=0x20940 返回索引)×2 再 ×8 寻址")
    emit("  = 索引×16 步进；entry+0xC(=blockidx) ×0x2C(=44B block 表项) + [ebx+0x13c]")
    emit("  = block 表项指针。entry->+0xC(flags)：bit31 置位跳过全部检查；")
    emit("  否则 flags 实参 bit2 置位且 blockflags&0x1FF00 非零 → SetLastError(0x3ee)")
    emit("  → return 0。通过则 *argB=ebx(volume)、*argC=block 表项 → return 1。")
    emit("")

    # ret0 路径
    emit("### 断言批 J：ret0 路径")
    check(d1[B + 0x1F9AB][2] == "0x2" and d1[B + 0x1F9AD][2] == "0x1501d770",
          "SetLastError 调用漂移")
    check(d1[B + 0x1FA15][2] == "0x3ee" and d1[B + 0x1FA1A][1] == "jmp" and
          d1[B + 0x1FA1A][2] == "0x1501f9ad", "0x3ee 路径汇入漂移")
    check(raw_at(storm, 0x1F9B4, 2) == b"\x33\xc0", "ret0 返回值漂移")
    emit("  未命中（链空/环尽）→ push 2 → #465 SetLastError(2) → return 0；")
    emit("  blockflags 拒收 → push 0x3ee → 同出口 → return 0。出参保持入栈前置零。")
    emit("")

    # 调用方三点
    emit("## 调用方三点")
    d268 = cfgp(blob, sv, B, 0x22D20, 0x23070)
    emit("### Storm!268(0x22d20) 调用点 0x22db6")
    for va in sorted(d268):
        r = va - B
        if 0x22D83 <= r <= 0x22DD5:
            rr, m, a = d268[va]
            emit("%06x  %-20s %s %s" % (r, rr, m, a))
    check(d268[B + 0x22D96][2] == "ecx, [ebp+0x8]", "268 ECX 实参漂移")
    check(d268[B + 0x22DA7][1] == "mov" and d268[B + 0x22DA7][2] == "edx, edi",
          "268 EDX 实参漂移")
    check(d268[B + 0x22DB3][2] == "[ebp+0x10]", "268 flags 透传漂移")
    check(d268[B + 0x22DB6][2] == "0x1501f850", "268 调用目标漂移")
    check(raw_at(storm, 0x22DBD, 2) == b"\x0f\x84" and
          d268[B + 0x22DBD][2] == "0x15023032", "ret0 分支落点漂移")
    check(raw_at(storm, 0x22DC6, 2) == b"\x0f\x85" and
          d268[B + 0x22DC6][2] == "0x15022e73", "非2 分支落点漂移")
    emit("  实参：ECX=[ebp+0x8]（268 第一参）、EDX=edi=[ebp+0xc]（268 名）、")
    emit("  flags=[ebp+0x10]（268 第三参透传）、出参 &[-0x110]/&[-0x10c]/&[-0x108]。")
    emit("  共 5 push（含 ebx），callee ret 0x10 只清 16B——第 5 槽残迹由 ebp 帧吸收。")
    emit("  分支：eax==0 → 0x23032（LeaveCS/回调/ret ebx）；eax!=2 → 0x22e73；")
    emit("  eax==2 → 落 0x22dcc：CreateFileA(&[-0x108](规范化路径), GENERIC_READ,")
    emit("  FILE_SHARE_READ, NULL, OPEN_EXISTING, 0x8000000, NULL)。")
    emit("  0x22e73（eax==1，MPQ 命中）：flags&4 → CreateFileA(archive->obj+8) 重开")
    emit("  父档案文件 + SetFilePointer(句柄, [blockentry+0](数据偏移), 0, 0)，*a4=句柄，")
    emit("  返回（句柄!=INVALID）；flags&4==0 → 0x22ed0 strrchr(':')/'\\\\' 取 basename →")
    emit("  hash(basename,type=3) → 0x22efe 起（嵌套挂载段，属 268 收口刀，本条不展开）。")
    emit("")

    emit("### Storm!288(0x22250) 存在性查询（ret 0x4）")
    d288 = cfgp(blob, sv, B, QUERY_288, 0x222E0)
    show(d288, B)
    check(d288[B + 0x22253][2] == "eax, [0x1504c44c]", "288 模式全局漂移")
    check(d288[B + 0x2226D][2] == "ecx, [0x150494bc]", "288 链头漂移")
    check(d288[B + 0x222C0][2] == "0x1501f850", "288 调用漂移")
    check(d288[B + 0x222BE][2] == "ecx, ecx", "288 ECX=0 漂移")
    emit("  flags 派生：esi=[0x1504c44c] bit0/bit1；链头 [0x150494bc]<=0 且模式==0 →")
    emit("  强置 bit0（无档案时仍允许本地盘回退）。名空 → #465(0x57) → ret 0。")
    emit("  调用：ECX=0（自链头）、EDX=名、出参三 NULL、flags=esi → ret eax。")
    emit("")

    emit("### Storm!289(0x222e0) 查询变体（ret 0xc）")
    d289 = cfgp(blob, sv, B, QUERY_289, 0x22350)
    show(d289, B)
    check(d289[B + 0x22318][2] == "ecx, [ebp+0x8]", "289 ECX 实参漂移")
    check(d289[B + 0x22323][2] == "[ebp+0x10]", "289 flags 透传漂移")
    check(d289[B + 0x22326][2] == "0x1501f850", "289 调用漂移")
    emit("  参 (a1=起始档案, a2=名, a3=flags)：ECX=a1、EDX=a2、出参三 NULL、flags=a3。")
    emit("")

    # 全局面
    emit("## 全局面与字段写方观察（记 RVA+字节，不命名语义）")
    emit("  [0x1504c2f0](word 缺省 locale) 读：0x1f978(0x1f850)、0x22642(movzx+ret getter)；")
    emit("  写：0x238c8 66 a3 = mov [..], ax（0x238c0 区 setter）。")
    emit("  [0x1504c2f2](byte 缺省 platform) 读：0x1f96b；写：0x238d7 a2 = mov [..], al。")
    emit("  [0x1504c2f4]/[0x1504c2f8] 写：0x23695 区 8b 45 08 / a3 / 8b 45 0c / a3 /")
    emit("  5d c2 08 00（双槽 setter）；读：268 出口 0x23041..0x23052（call ecx(edi,slot)。")
    emit("  0x1f850 消费序：push byte[0x1504c2f2] 先、push word[0x1504c2f0] 后 →")
    emit("  栈槽 +8=locale word、+0xc=platform byte。")
    emit("")
    emit("  字段写方（raw）：")
    emit("    +0x154：0x2015d 89 be = mov [esi+0x154],edi；0x20221/0x202fc/0x203a6")
    emit("      01 /r = add dword [reg+0x154]。与 0x1f850 的内联串读法矛盾 → 未决。")
    emit("    +0x150：imm 写 0x20163 c7 86 ..02 / 0x2301c c7 86 ..01；指针写 0x23147")
    emit("      89 b7。tagged-union 疑似 → 未决。")
    emit("    +0x114：0x20645 c7 86 14 01 00 00 00000000（清零，池初始化段）；")
    emit("      0x22a1f/0x22c6e/0x22fa1 89 /r = mov [reg+0x114],eax。")
    emit("    +0x258：0x22a57/0x22c62/0x2314b c7 = mov [reg+0x258],0（清零）；")
    emit("      0x22207 01 81 = add [ecx+0x258],eax（eax=lea eax,[eax*2-1]，0x22202）。")
    emit("")

    # 未决
    emit("## 未决")
    emit("  1. +0x150 立即数(1/2)与指针写并存——tagged union 语义与各分支归属未证。")
    emit("  2. +0x154 的指针式写入（0x2015d）/add 三处与 0x1f850 内联串读法矛盾，")
    emit("     是否两种对象布局共用偏移未证。")
    emit("  3. +0x114/+0x258 各写方的业务含义（何时置何值）未逐点证。")
    emit("  4. 268 在 ret0/1/2 三分支之后的全部分支体（0x22df0..0x22e73、0x22efe 起）")
    emit("     属 268 收口刀（E-0044 后续），本条只到分支入口字节。")
    emit("  5. 0x1504c2f4/f8 回调对的调用约定与全部消费方未普查。")
    emit("  6. crypt 表构造 0x1fae0（ecx=0x100001）内部未解（E-0006 已转录算法，")
    emit("     本条不重复）。")
    emit("")

    emit("# 断言 %d/%d 通过" % (CHECKS[1], CHECKS[0]))
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print("written:", OUT)
    return 0 if CHECKS[1] == CHECKS[0] else 1


if __name__ == "__main__":
    sys.exit(main())
