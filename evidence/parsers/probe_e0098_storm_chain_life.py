#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0098 零桥探针：Storm 档案链生命周期与嵌套挂载段。

收口 E-0048 未决①-⑤ 与 E-0044 未决②③：Storm.dll 本地线性解码（不切共享桥）。
  * 对象族定名（RTTI 名串直读）：SFile::Storm::ARCHIVEREC(0x25cB 档案链节点)
    × FILEREC(0x20600 池文件节点)——+0x114/+0x150/+0x154 字段双语义=两类对象
  * 266(0x22820) 基准开档体：+0x110/+0x114=flags 位布尔、+0x130=archive_pos、
    +0x134=GetFileSize、+0x138=0x1050 头缓冲、+0x258=0、0x20af0 入链
  * 268(0x22d20) 文件开档体三出口：本地盘 CreateFileA / flags bit2 流式句柄 /
    MPQ 命中 FILEREC 挂载（父卷 +0x114、父 block 表项 +0x118、文件密钥
    (offset-[vol+0x130]+HashString(basename,3))^real（0x20000 门控，E-0007
    同源）、扇区数、扇区表 0xff00 门控、+0x150=1 流式标签、回调对）
  * 293(0x22ae0) 重开体：mode 派生三则、268→0x21610→0x1f030→266、嵌套档路径
    （0x1ff00 拒收 0x3ee；ARCHIVEREC +0x14c=父 FILEREC、+0x130=[block+0]、
    +0x134=real+offset、共享卷句柄）
  * 0x23070 别名开档（内部函数）：ARCHIVEREC +0x150=源档指针（0x1f850 volume
    间接源）、+0x154=自身名内联串（0x1f850 前缀源）、共享源句柄、链插入降序
  * 0x20110 FILEREC 读函数：+0x150/+0x154=流式顺序读标签/字节累加器
    （ADD [esi+0x154],reg 三处——E-0034 解码器缺 01 组，本探针本地兜底解码）
  * 0x221e0 ±1 计数器（E-0048「add(2n-1)@0x22207」精确化=lea eax,[eax*2-1]
    @0x221fe + add [ecx+0x258],eax @0x22205）；0x22220=[0x1504c44c] setter
  * 0x20600 池（FILEREC 尺寸 arg+0x158、清零序、0x20520 入表）；0x21610 关闭
    （+0x144 引用计数 dec 至 0 → 0x1e600+0x2be40）；0x205c0 关闭广播
    （[node+0x24]==档 → [node+0x1c]=flag，列表头 [0x150494c8]）
  * 0x23240 五参转发 0x23260（尾转发形状）

明确不结论：0x2b830 flags 位语义（8/0）、[0x1505771c] .bss 全局写方（流式使
能标记源）、0x7de0 体（+0x148 列表辅助）、回调对 setter 与全部消费方、0x23070
与 0x22a90 的序号归属（导出表无指向，按内部函数登记）。

输出：evidence/summaries/e0098-storm-chain-life.txt（确定性，无时间戳）。
"""

import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe  # noqa: E402
from parse_e0034_war3load import decode_one, Undecodable  # noqa: E402
import probe_e0038_storm_registry as p  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
OUT = Path(__file__).resolve().parents[1] / "summaries" / "e0098-storm-chain-life.txt"

STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

OPEN_266 = 0x22820
REOPEN_293 = 0x22AE0
OPEN_FILE_268 = 0x22D20
ALIAS_0x23070 = 0x23070
READ_FILE_0x20110 = 0x20110
REF_0x221E0 = 0x221E0
MODE_SETTER_0x22220 = 0x22220
POOL_0x20600 = 0x20600
CLOSE_0x21610 = 0x21610
BROADCAST_0x205C0 = 0x205C0
FWD_0x23240 = 0x23240
CHAIN_INSERT = 0x20AF0

LOCK_CS = 0x1504C2FC
IAT_ENTER = 0x15041120
IAT_LEAVE = 0x15041124
IAT_CREATEFILE = 0x15041158
IAT_SETFILEPOINTER = 0x150411B4
IAT_GETFILESIZE = 0x1504115C
IAT_UNKNOWN1ARG = 0x150411D0
CHAIN_HEAD = 0x150494BC
CHAIN_SENTINEL = 0x150494B8
FILELIST_HEAD = 0x150494C8
FILEPOOL_HEAD = 0x150494CC
FILELIST_SENTINEL = 0x150494D0
GLOBAL_MODE = 0x1504C44C
CB_FN = 0x1504C2F4
CB_ARG = 0x1504C2F8
MODE_SETTER_ADDR = 0x22220  # 0x1504c44c 写点指令所在 VA
STREAM_GLOBAL = 0x1505771C
NAME_ARCHIVEREC = 0x1504B5BC
NAME_FILEREC = 0x1504B5FC
NAME_SFILECPP = 0x15043788
NAME_DELETE = 0x15041BA4
STR_COLONSLASH = 0x150437B0
ALLOC_HELPER = 0x2B830
FREE_HELPER = 0x2BE40
HASHSTRING = 0x1FA60
STRRCHR = 0x3A610
SSRCOPY_501 = 0x3A6C0
STRHELPER_3A810 = 0x3A810
DESTRUCTOR_1E600 = 0x1E600
LIST_HELPER_7DE0 = 0x7DE0
LIST_INSERT_20520 = 0x20520
SETLASTERROR_465 = 0x1D770
ASSERT_57 = 0x1D770
GS_COOKIE = 0x3EEE8
READ_SECTOR_20080 = 0x20080
READ_MAIN_1FBE0 = 0x1FBE0
MEMCPY_3F200 = 0x3F200
CRYPT_INIT_1FAE0 = 0x1FAE0
CRYPT_TABLE = 0x1504C458
FIND_1F850 = 0x1F850
LOCAL_1F030 = 0x1F030

CHECKS = []


def check(cond, msg):
    ok = bool(cond)
    CHECKS.append((ok, msg))
    return ok


def decode_ext(blob, i, va):
    """decode_one + 本地兜底：01 /r(ADD r/m32,r32)、29 /r(SUB r/m32,r32)、
    83 /3(SBB 已由上游支持则不重复)。不偷上游已解形态：原样成功即原样返回。"""
    try:
        return decode_one(blob, i, va)
    except Undecodable:
        pass
    op = blob[i]
    if op in (0x01, 0x29):
        modrm = blob[i + 1]
        mod = modrm >> 6
        reg = (modrm >> 3) & 7
        rm = modrm & 7
        names = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]
        mnem = "add" if op == 0x01 else "sub"
        if mod == 1 and rm != 4:
            disp = blob[i + 2]
            d = disp - 256 if disp >= 0x80 else disp
            arg = "%s, %s" % ("[esi%+#x]" % d if rm == 6 else "[?+?]", names[reg])
            return 3, mnem, arg
        if mod == 2 and rm != 4:
            import struct
            d = struct.unpack("<i", blob[i + 2:i + 6])[0]
            arg = "[esi%+#x], %s" % (d, names[reg])
            return 6, mnem, arg
    raise Undecodable("opcode %#x 无本地兜底" % op)


def linear(blob, tv, start, end, limit=600):
    out = []
    va = start
    while va < end and len(out) < limit:
        i = va - tv
        try:
            n, m, a = decode_ext(blob, i, va)
        except Undecodable as e:
            out.append((va, "<%s>" % e, blob[i:i + 8].hex(" ")))
            va += 1
            continue
        out.append((va, m, a))
        va += n
    return out


def raw_at(pe, rva, n):
    off = pe.off(rva)  # linear 解码口径为 RVA（text_span 基）
    return pe.data[off:off + n].hex(" ")


def bytes_at(pe, rva, n):
    off = pe.off(rva)
    return pe.data[off:off + n]


def cstr(pe, va, cap=64):
    try:
        off = pe.off(va - pe.image_base)
        e = pe.data.index(b"\0", off)
        return pe.data[off:e][:cap]
    except (ValueError, TypeError):
        return None


def find_seq(seq, mnem, arg_prefix=""):
    hits = []
    for va, m, a in seq:
        if m == mnem and (not arg_prefix or str(a).startswith(arg_prefix)):
            hits.append(va)
    return hits


def main():
    storm = Pe(CORPUS / "Storm.dll")
    tv, raddr, rsize = storm.text_span()
    blob = storm.data[raddr:raddr + rsize]

    lines = []

    def emit(s=""):
        lines.append(s)
        print(s)

    emit("# E-0098 附件：Storm 档案链生命周期与嵌套挂载段本地字节事实")
    emit("# （probe_e0098_storm_chain_life.py；零桥，不切共享桥目标）")
    emit("# Storm.dll sha256=%s（%dB）image_base=0x%08x"
         % (hashlib.sha256(storm.data).hexdigest(), len(storm.data), storm.image_base))
    emit("# 口径：线性解码（decode_one + 本地 01/29 兜底）+ 字节断言；不含业务语义命名推断。")
    emit("# 解码器扩展纪律：01/29 /r 组收在本探针 decode_ext 内，不改共用文件；")
    emit("#   上游已解形态原样透传（不偷已解形态，E-0048 惯例）。")
    emit()
    check(hashlib.sha256(storm.data).hexdigest() == STORM_SHA, "Storm.dll sha256 匹配基准")

    # ---------- 0. RTTI/名串与全局布局 ----------
    emit("## 0. 对象族定名与全局布局")
    s = cstr(storm, NAME_ARCHIVEREC)
    check(s == b".?AUARCHIVEREC@SFile@Storm@@", "0x1504b5bc RTTI 名=ARCHIVEREC(SFile::Storm)")
    emit("  ARCHIVEREC 名串 0x1504b5bc = %s" % s.decode("latin1"))
    s2 = cstr(storm, NAME_FILEREC)
    check(s2 == b".?AUFILEREC@@", "0x1504b5fc RTTI 名=FILEREC")
    emit("  FILEREC 名串 0x1504b5fc = %s" % s2.decode("latin1"))
    check(cstr(storm, NAME_SFILECPP) == b"SFile.cpp", "0x15043788 = 'SFile.cpp'（调试分配源名）")
    check(cstr(storm, NAME_DELETE) == b"delete", "0x15041ba4 = 'delete'（调试释放源名）")
    check(cstr(storm, STR_COLONSLASH) == b":\\", "0x150437b0 = ':\\'（本地盘绝对形 1f030 用）")
    emit("  调试分配 0x2b830 实参形状=(flags,size,name,line)：266 头缓冲 (0,0x1050,'SFile.cpp',0x20)、"
         "293 嵌套/0x23070 ARCHIVEREC (8,0x25c,'…ARCHIVEREC…',-2)、0x20600 FILEREC (arg|8, arg+0x158,'…FILEREC…',-2)")
    emit("  链头 [0x150494bc]、哨兵 0x150494b8（0x20af0/0x23070 降序插入）；"
         "文件列表头 [0x150494c8]（0x205c0 遍历）；文件池/列表 0x150494cc（0x20600）；哨兵 0x150494d0（0x21610）")
    try:
        storm.off(STREAM_GLOBAL - storm.image_base)
        in_bss = False
    except ValueError:
        in_bss = True
    check(in_bss, "[0x1505771c] 落 .data 未初始化尾（.bss）=运行期全局，二进制无初值")
    emit("  [0x1505771c] = .bss 运行期全局（268 挂载 +0x14c 使能标记源；写方未决）")
    emit()

    # ---------- 1. 0x221e0 ±1 计数器与 0x22220 模式 setter ----------
    emit("## 1. +0x258 开关计数器（0x221e0）与模式 setter（0x22220）")
    seq = linear(blob, tv, 0x221E0, 0x2221A)
    for va, m, a in seq:
        emit("  %06x  %-8s %s" % (va, m, a))
    check(raw_at(storm, 0x22205, 6) == "01 81 58 02 00 00",
          "0x22205: add [ecx+0x258],eax（E-0048 记 0x22207 为指令中段，精确起点 0x22205）")
    check(find_seq(seq, "lea", "eax, [eax*2+0xffffffff]") == [0x221FE],
          "0x221fe: lea eax,[eax*2-1]（E-0048 的 add(2n-1) 实为 ±1 生成）")
    check(find_seq(seq, "sete", "eax") == [0x221FB], "0x221fb: sete eax（arg2==0 → +1 否则 -1）")
    check(find_seq(seq, "call", "[0x15041120]") == [0x221E8] and find_seq(seq, "call", "[0x15041124]") == [0x2220B],
          "EnterCS/LeaveCS 对包裹（0x1504c2fc 锁）")
    check(find_seq(seq, "ret", "0x8") == [0x22217], "ret 0x8")
    seq2 = linear(blob, tv, 0x22220, 0x22234)
    check(find_seq(seq2, "mov", "[0x1504c44c], eax") == [0x22226],
          "0x22226: [0x1504c44c] = arg1（模式全局 setter，ret 0x4 恒 1）")
    emit()

    # ---------- 2. 266 基准开档体 ----------
    emit("## 2. Storm!266（0x22820）基准开档体字段写序")
    seq = linear(blob, tv, OPEN_266, REOPEN_293)
    check(0x22A01 in find_seq(seq, "mov", "[esi+0x110], eax"), "0x22a01: [+0x110]=(flags>>1)&1（bit1 布尔）")
    check(find_seq(seq, "mov", "[esi+0x114], eax") == [0x22A1D], "0x22a1d: [+0x114]=(flags>>2)&1（bit2 布尔）")
    check(find_seq(seq, "mov", "[esi+0x130], 0x0") == [0x22A36], "0x22a36: [+0x130]=0（基准档 archive_pos）")
    check(find_seq(seq, "mov", "[esi+0x134], eax") == [0x22A4E], "0x22a4e: [+0x134]=GetFileSize 结果")
    check(find_seq(seq, "mov", "[esi+0x138], eax") == [0x22A30], "0x22a30: [+0x138]=0x1050 头缓冲")
    check(find_seq(seq, "mov", "[esi+0x258], 0x0") == [0x22A57], "0x22a57: [+0x258]=0（E-0048 未决④清零点①）")
    check(find_seq(seq, "call", hex(CHAIN_INSERT)) == [0x22A61], "0x22a61: call 0x20af0 链插入")
    check(0x22A40 in find_seq(seq, "call", "[0x1504115c]"),
          "0x22a40: call [0x1504115c]=GetFileSize(handle,0)")
    emit("  字段写序：+0x110/-+0x114 flags 布尔 → 0x1050 头缓冲 → +0x130=0 → GetFileSize→+0x134 → "
         "+0x258=0 → 0x20af0 入链 → LeaveCS → /GS 尾")
    emit()

    # ---------- 3. 268 文件开档体 ----------
    emit("## 3. Storm!268（0x22d20）文件开档三出口")
    seq = linear(blob, tv, OPEN_FILE_268, ALIAS_0x23070)
    check(find_seq(seq, "call", hex(FIND_1F850)) == [0x22DB6], "0x22db6: call 0x1f850（ECX=arg1,EDX=名，栈 flags/三出参）")
    check(find_seq(seq, "call", hex(CRYPT_INIT_1FAE0)) == [0x22D91], "0x22d91: crypt 表懒初始化（[0x1504c458]==0 门）")
    # 本地盘分支
    check(0x22DE3 in find_seq(seq, "call", "[0x15041158]"), "0x22de3: CreateFileA(本地盘规范化路径, GENERIC_READ,…)")
    # ret1 无 bit2：本地盘 OS 文件 FILEREC
    check(0x22E51 in find_seq(seq, "mov", "[esi+0x144], 0x1"), "0x22e51: 本地盘 FILEREC [+0x144]=1")
    check(find_seq(seq, "mov", "[esi+0x14c], 0x0") == [0x22E5B], "0x22e5b: 本地盘 FILEREC [+0x14c]=0")
    check(find_seq(seq, "call", hex(STRHELPER_3A810)) == [0x22E35], "0x22e35: 0x3a810(路径,'SFile.cpp',0x11f4)→+0x10c")
    # ret1 bit2：流式句柄
    check(0x22EB9 in find_seq(seq, "call", "[0x150411b4]"), "0x22eb9: SetFilePointer(句柄, [block+0], 0, 0) 流式定位")
    check(0x22EC6 in find_seq(seq, "call", hex(SETLASTERROR_465)), "0x22ec6: 流式 CreateFileA 失败 SetLastError(2)")
    # ret1 !bit2：MPQ 命中挂载
    check(find_seq(seq, "call", hex(STRRCHR)) == [0x22ED6, 0x22EE6],
          "0x22ed6/0x22ee6: strrchr(':')→strrchr('\\\\') 取 basename")
    check(find_seq(seq, "call", hex(HASHSTRING)) == [0x22EF9], "0x22ef9: HashString(basename, type=3) 文件密钥种子")
    check(raw_at(storm, 0x22F12, 7) == "f7 43 0c 00 00 02 00",
          "0x22f12: test [block+0xc],0x20000（密钥调整门控，E-0007 FLAG_FIX_KEY 同源）")
    key_seq = [v for v, m, a in seq if 0x22F1B <= v <= 0x22F28]
    check(len(key_seq) == 5, "0x22f1b..0x22f28 五条=密钥公式 (block.offset-[vol+0x130]+hash)^block.real")
    check(find_seq(seq, "div", "ecx") == [0x22F46], "0x22f46: div ecx（扇区数=(real-1+sector)/sector）")
    check(raw_at(storm, 0x22F48, 7) == "f7 43 0c 00 ff 00 00",
          "0x22f48: test [block+0xc],0xff00（压缩族→扇区偏移表 4*(n+1)）")
    check(find_seq(seq, "mov", "[esi+0x114], eax") == [0x22F9F], "0x22f9f: FILEREC [+0x114]=父卷（0x1f850 *argB）")
    check(find_seq(seq, "mov", "[esi+0x11c], eax") == [0x22FB0], "0x22fb0: [+0x11c]=文件密钥")
    check(find_seq(seq, "mov", "[esi+0x128], eax") == [0x22FC1], "0x22fc1: [+0x128]=扇区数")
    check(find_seq(seq, "mov", "[esi+0x110], 0xffffffff") == [0x22FD2], "0x22fd2: [+0x110]=-1")
    check(find_seq(seq, "mov", "[esi+0x118], ebx") == [0x22FDC], "0x22fdc: [+0x118]=父 block 表项（E-0044 未决②闭合）")
    check(find_seq(seq, "mov", "[esi+0x12c], eax") == [0x22FE2], "0x22fe2: [+0x12c]=扇区偏移表（或 0）")
    check(find_seq(seq, "mov", "[esi+0x138], eax") == [0x22FED], "0x22fed: [+0x138]=0x1000 缓冲")
    check(0x22FF5 in find_seq(seq, "mov", "[esi+0x144], 0x1"), "0x22ff5: [+0x144]=1")
    check(raw_at(storm, 0x22FFF, 3) == "39 43 18", "0x22fff: cmp [block+0x18],0（内存块表扩展字段门）")
    check(raw_at(storm, 0x23007, 7) == "0f 45 05 1c 77 05 15",
          "0x23007: cmovne eax,[0x1505771c]（.bss 全局→+0x14c）")
    check(find_seq(seq, "mov", "[esi+0x14c], eax") == [0x2300E], "0x2300e: [+0x14c]=[0x1505771c] 或 0")
    check(raw_at(storm, 0x2301A, 10) == "c7 86 50 01 00 00 01 00 00 00",
          "0x2301a: [+0x150]=1（E-0048 未决① imm 写=流式标签非指针）")
    check(find_seq(seq, "inc", "[eax+0x148]") == [0x23024], "0x23024: inc [父卷+0x148]（挂载引用计数）")
    # 回调对
    check(0x23037 in find_seq(seq, "call", "[0x15041124]"), "0x23037: LeaveCS")
    check(find_seq(seq, "mov", "ecx, [0x1504c2f4]") == [0x23041], "0x23041: ecx=[0x1504c2f4] 回调函数指针")
    check(find_seq(seq, "push", "[0x1504c2f8]") == [0x2304B], "0x2304b: push [0x1504c2f8]=cookie")
    check(find_seq(seq, "call", "ecx") == [0x23052], "0x23052: call ecx（stdcall(name,cookie)，ebx!=0 才达）")
    emit("  出口合流 0x23032：LeaveCS → 回调（仅 ebx!=0 成功路径）→ /GS 尾 ret 0x10")
    emit()

    # ---------- 4. 293 重开体 ----------
    emit("## 4. Storm!293（0x22ae0）重开与嵌套档路径")
    seq = linear(blob, tv, REOPEN_293, OPEN_FILE_268)
    check(0x22B19 in find_seq(seq, "or", "eax, 0x2") and 0x22B2C in find_seq(seq, "or", "eax, 0x1"),
          "mode 派生：bit0→1 / bit1→2 / 链空∧全局0→或 1（0x22b19/0x22b2c）")
    check(find_seq(seq, "call", hex(OPEN_FILE_268)) == [0x22B3B], "0x22b3b: call 268(name,mode,&node)")
    check(find_seq(seq, "cmp", "[esi+0x110], 0xff") == [0x22B68], "0x22b68: [node+0x110]==INVALID（流式句柄形态）")
    check(0x22B72 in find_seq(seq, "call", hex(CLOSE_0x21610)), "0x22b72: call 0x21610 关旧节点")
    check(find_seq(seq, "call", hex(LOCAL_1F030)) == [0x22BB6], "0x22bb6: call 0x1f030 本地盘存在性")
    check(find_seq(seq, "call", hex(OPEN_266)) == [0x22BC3], "0x22bc3: call 266 重开（name,key,flags,out）")
    check(find_seq(seq, "call", hex(SETLASTERROR_465)) == [0x22CF9], "0x22cf9: SetLastError(0x3ee)（0x1ff00 拒收）")
    check(find_seq(seq, "mov", "[ebx+0x10c], eax") == [0x22C3F], "0x22c3f: 嵌套档 [+0x10c]=[卷+0x10c] 共享父卷句柄")
    check(find_seq(seq, "mov", "[ebx+0x110], eax") == [0x22C53], "0x22c53: [+0x110]=[卷+0x110] 继承")
    check(find_seq(seq, "mov", "[ebx+0x114], eax") == [0x22C6C], "0x22c6c: [+0x114]=(arg4>>2)&1 flags bit2 布尔")
    check(find_seq(seq, "mov", "[ebx+0x118], eax") == [0x22C75], "0x22c75: [+0x118]=arg3 插入键")
    check(find_seq(seq, "mov", "[ebx+0x148], 0x1") == [0x22C7B], "0x22c7b: [+0x148]=1")
    check(find_seq(seq, "mov", "[ebx+0x14c], esi") == [0x22C85], "0x22c85: [+0x14c]=父 FILEREC")
    check(find_seq(seq, "mov", "[ebx+0x258], 0x0") == [0x22C62], "0x22c62: [+0x258]=0（E-0048 未决④清零点②）")
    check(find_seq(seq, "mov", "[ebx+0x130], eax") == [0x22CAF], "0x22caf: [+0x130]=[block+0]（嵌套 archive_pos）")
    check(find_seq(seq, "mov", "[ebx+0x134], esi") == [0x22CC0], "0x22cc0: [+0x134]=[block+8]+[block+0]（嵌套档大小）")
    check(find_seq(seq, "call", hex(CHAIN_INSERT)) == [0x22CC6], "0x22cc6: 0x20af0 入链")
    check(find_seq(seq, "mov", "eax, 0x1") == [0x22CD8], "0x22cd8: 恒返 1")
    emit()

    # ---------- 5. 0x23070 别名开档 ----------
    emit("## 5. 0x23070 别名开档（ARCHIVEREC 别名节点）")
    seq = linear(blob, tv, ALIAS_0x23070, 0x231F6)
    check(find_seq(seq, "push", "0x25c") == [0x230EE], "0x230ee: alloc 0x25c（ARCHIVEREC）")
    check(find_seq(seq, "mov", "[edi+0x10c], eax") == [0x23127], "0x23127: [+0x10c]=[源+0x10c] 共享源句柄")
    check(find_seq(seq, "mov", "[edi+0x118], eax") == [0x23138], "0x23138: [+0x118]=arg3 键")
    check(raw_at(storm, 0x23145, 6) == "89 b7 50 01 00 00",
          "0x23145: mov [edi+0x150],esi（E-0048 未决① 指针写=源档案指针）")
    check(find_seq(seq, "lea", "eax, [edi+0x154]") == [0x2313E], "0x2313e: lea eax,[edi+0x154]（自身名内联串位）")
    check(find_seq(seq, "mov", "[edi+0x258], 0x0") == [0x2314B], "0x2314b: [+0x258]=0（E-0048 未决④清零点③）")
    check(0x23155 in find_seq(seq, "call", hex(SSRCOPY_501)), "0x23155: #501(&+0x154, arg2 名, 0x7fffffff)")
    check(find_seq(seq, "mov", "[edi+0x148], 0x1") == [0x2315A], "0x2315a: [+0x148]=1")
    check(find_seq(seq, "inc", "[esi+0x148]") == [0x23164], "0x23164: inc [源+0x148]")
    check(find_seq(seq, "mov", "esi, [0x150494bc]") == [0x2316A], "0x2316a: 自链头降序查找插入位（同 0x20af0 口径）")
    check(find_seq(seq, "mov", "eax, 0x1") == [0x231EC], "0x231ec: 恒返 1")
    emit()

    # ---------- 6. FILEREC 读函数 0x20110 ----------
    emit("## 6. FILEREC 读函数（0x20110..0x203ba）：+0x150/+0x154 流式标签")
    seq = linear(blob, tv, READ_FILE_0x20110, 0x203BD)
    check(find_seq(seq, "cmp", "[esi+0x14c], 0x0")[:1] == [0x2013E], "0x2013e: 标签写全部由 [+0x14c]!=0 门控")
    tag1 = find_seq(seq, "mov", "[esi+0x150], 0x1")
    check(tag1 == [0x201A5, 0x202B2, 0x20345], "0x201a5/0x202b2/0x20345: [+0x150]=1（非顺序检测；[+0x154]==offset 则跳过）")
    check(find_seq(seq, "mov", "[esi+0x150], 0x2") == [0x20163],
          "0x20163: [+0x150]=2（offset==0 起始流标签；E-0048 未决① imm 写点）")
    check(find_seq(seq, "mov", "[esi+0x154], edi") == [0x2015D],
          "0x2015d: [+0x154]=0（edi==0 分支内；E-0048 未决② 指针式写=清零）")
    adds = find_seq(seq, "add", "[esi+0x154], edx") + find_seq(seq, "add", "[esi+0x154], ecx")
    check(sorted(adds) == [0x20221, 0x202FC, 0x203A6],
          "0x20221/0x202fc/0x203a6: add [+0x154],reg（顺序读字节累加；E-0048 三点全中）")
    check(raw_at(storm, 0x202FC, 6) == "01 96 54 01 00 00" and raw_at(storm, 0x203A6, 6) == "01 8e 54 01 00 00",
          "ADD r/m32,r32 原始字节（01 /r；E-0034 解码器缺口，本探针兜底解码）")
    lhd = find_seq(seq, "call", hex(LIST_HELPER_7DE0))
    check(len(lhd) == 4 and 0x20158 in lhd,
          "0x7de0(&+0x148, mode 1/2) 调用 4 处（%s；列表辅助，体未解=边界）" % [hex(v) for v in lhd])
    check(find_seq(seq, "call", hex(READ_MAIN_1FBE0)) == [0x202CC], "0x202cc: call 0x1fbe0（E-0006 读主链）")
    check(find_seq(seq, "call", hex(READ_SECTOR_20080)) == [0x201B8, 0x20353], "0x20080 扇区对齐辅助两处")
    check(find_seq(seq, "call", hex(MEMCPY_3F200)) == [0x201F0, 0x2036C], "0x3f200 拷贝两处")
    emit("  语义（字节序直读）：FILEREC 上 +0x150∈{0,1,2} 流式状态、+0x154=顺序读累计字节；"
         "+0x14c!=0 才参与。offset==0 → 状态 2 并清累计；[+0x154]!=offset → 状态 1（非顺序）；"
         "状态 2 读完成 → 累计+=本次读长。与 ARCHIVEREC +0x150/+0x154（指针/名串）为不同对象族。")
    emit()

    # ---------- 7. 池/关闭/广播/转发 ----------
    emit("## 7. 0x20600 池 × 0x21610 关闭 × 0x205c0 广播 × 0x23240 转发")
    seq = linear(blob, tv, POOL_0x20600, 0x20686)
    check(find_seq(seq, "add", "eax, 0x158") == [0x20618], "0x20618: FILEREC 尺寸=arg+0x158")
    check(find_seq(seq, "mov", "[esi+0x114], 0x0") == [0x2064A],
          "0x2064a: 池初始化 [+0x114]=0（E-0048 未决③清零点；E-0048 记 0x20645 为指令中段）")
    check(find_seq(seq, "mov", "[esi+0x110], 0xffffffff") == [0x20640], "0x20640: [+0x110]=-1")
    check(find_seq(seq, "call", hex(LIST_INSERT_20520)) == [0x20679], "0x20679: 0x20520 入文件列表")
    seq = linear(blob, tv, CLOSE_0x21610, 0x21690)
    check(find_seq(seq, "mov", "edx, 0x150494d0") == [0x21623], "0x21623: 哨兵 0x150494d0（NULL 兜底链头）")
    check(find_seq(seq, "dec", "[esi+0x144]") == [0x21660], "0x21660: [+0x144] 引用计数递减")
    check(find_seq(seq, "call", hex(DESTRUCTOR_1E600)) == [0x2166A], "0x2166a: 计数 0 → 0x1e600 析构")
    seq = linear(blob, tv, BROADCAST_0x205C0, 0x205FD)
    check(find_seq(seq, "cmp", "[eax+0x24], esi") == [0x205E0], "0x205e0: [node+0x24]==目标档")
    check(find_seq(seq, "mov", "[eax+0x1c], edi") == [0x205E5], "0x205e5: [node+0x1c]=flag（关闭广播写点）")
    check(find_seq(seq, "mov", "eax, [0x150494c8]") == [0x205D5], "0x205d5: 遍历文件列表头 [0x150494c8]")
    seq = linear(blob, tv, FWD_0x23240, 0x23260)
    fwd = find_seq(seq, "call", "0x23260")
    check(fwd == [0x23256] and find_seq(seq, "ret", "0x14") == [0x2325C],
          "0x23240: 五参 push 全转发 0x23260，ret 0x14")
    emit()

    # ---------- 汇总 ----------
    failed = [m for ok, m in CHECKS if not ok]
    emit("# 断言 %d/%d 通过" % (len(CHECKS) - len(failed), len(CHECKS)))
    if failed:
        emit("# 失败项：")
        for m in failed:
            emit("#   - %s" % m)
    emit()
    emit("## 结论映射（E-0048 未决①-⑤ / E-0044 未决②③）")
    emit("  ① +0x150 imm(1/2) 与指针写并存 → 两对象族：FILEREC 流式标签（268 挂载=1、读函数=2/1）")
    emit("     vs ARCHIVEREC 源档指针（0x23070 唯一写方）。同偏移异类型，无交叠写。")
    emit("  ② +0x154 指针式写 vs add 三处 → FILEREC=顺序读字节累加器（ADD [esi+0x154],reg，")
    emit("     E-0034 解码器缺 01 组致误读）；ARCHIVEREC=自身名内联串（0x23070 #501 初始拷贝）。")
    emit("  ③ +0x114 清零与三 store → 0x2064a=FILEREC 池清零；0x22a1d(266)/0x22c6c(293嵌套)=")
    emit("     ARCHIVEREC flags bit2 布尔；0x22f9f(268 挂载)=FILEREC 父卷指针。三 store 两族分布。")
    emit("  ④ +0x258 清零三点与 add → 0x22a57/0x22c62/0x2314b=建档清零；add=0x221e0 ±1 开关计数")
    emit("     （arg2==0→+1），0x1f850 jg 跳过正计数节点=排除开关。")
    emit("  ⑤ 回调对 → [0x1504c2f4]=stdcall 函数指针、[0x1504c2f8]=cookie；268 出口合流 0x23032，")
    emit("     LeaveCS 后 ebx!=0（成功）才调（0x23041..0x23052）。setter 与全部消费方仍开。")
    emit("  E-0044 未决②：+0x118=ARCHIVEREC 插入键（266/293/0x23070）vs FILEREC 父 block 表项（268）。")
    emit()
    emit("## 未决（新增/沿承）")
    emit("  [0x1505771c] .bss 全局写方（流式使能标记源）；0x7de0 体（+0x148 列表辅助 mode 1/2）；")
    emit("  0x2b830 flags 位语义（8 vs 0；ARCHIVEREC +0x14c 基准档/别名档初始化依赖堆行为）；")
    emit("  回调对 setter/消费方普查；0x23070 与 0x22a90 的序号归属（导出表无指向，按内部函数）；")
    emit("  FILEREC 池 +0x158 头部字段的逐槽语义（+0x24=属主档、+0x1c=广播标志已证，其余未证）。")

    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("断言 %d/%d 通过；摘要 %s" % (len(CHECKS) - len(failed), len(CHECKS), OUT))
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
