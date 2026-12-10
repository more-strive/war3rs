#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0294_station_band.py — E-0294 增补（FONT-EV）·SS 装载带三体（tab 填充体）＋站记录新字段＋建站方候选探针 v1（2026-12-10 FONT-EV 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
四面（E-0294 未决③「站记录 0x6cB 全字段布局＋建站方」推进）：
  ① FUN_6f2c1740 站取器全体（17B：imul eax,[ebp+8],0x6c; add eax,[ecx+0x1a4]；ret 4）
  ② SS tab 尾派发三填充体逐体（e0126② 未展开项闭合＋e0294③ 建站方候选负结论）：
    FUN_6f2b5d60＝tab0(Overview) 填充体：站+0x44→int[4] 数值列（锦标赛列 3 走 FUN_6f1c3330→FUN_6f23e570）、
    逐列领先者配色（金 0x6fb69428 / 白 0x6fb69420；锦标赛支 0x6fb69430/0x6fb69434——e0294① 三色族扩为六枚）、
    config 键 'ScoreScreenLarge'/'ScoreScreenNormal'、MasterFont 解析→SetFont→SetScale(frame+0xb4)→SetColor→
    SetNumber→vt+0xd4 显（首 vt+0xd0 隐）。
    FUN_6f2b6350＝tab1 填充体：站+0x50→int[5] 顺序列（SetNumber 直推）、esi 步 4 界 0x14、配色金/白。
    FUN_6f2b6020＝tab3 填充体：站+0x68→int[6]（列 2↔索引 5 置换映射 cmove esi==2→5）、列 2＝FUN_6f1205d4
    (buf,0x400,'%d/%d\\n',[+0x68][5],[+0x68][2]) 产串→FUN_6f0aa130 SetText，余列 SetNumber、配色金/白。
  ③ CTextFrame 写站体裁决：FUN_6f0aa130=SetText(char*)（strlen 入口→+0x1e4 容量/+0x1e8 缓冲→脏位
    +0x224/22c/230/+0x23c→FUN_6f0bd630(+0xb4,1)）；FUN_6f0aa0e0=SetNumber(int)（"%d"→SetText 包装）。
    → 三体列值全为数值语义（+0x44/+0x50/+0x68 均 int 数组；e0294③ 站记录消费面 {+0,+0x10,+0x2c,+0x5c} 扩充）。
  ④ 建站方候选沿留（负结论：三体皆消费方非建站方；候选清单登记）：
    FUN_6f2e67f0（CScoreScreen.cpp 行 0x5f6/0x678 两次 0x1dc 分配＋站取器调用＋FUN_6f0a9560 CTextFrame 创建＋
    宿主表 +0x20c/+0x23c/+0x248 三读）；FUN_6f2b7160（this+0x184/0x188/0x198 计数带写方）。
边界规则同 probe_e0336d；站断言=字节级钉值；双跑同 sha256。
用法：python -I probe_e0294_station_band.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0294-station-band.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

OUT, COUNT = [], [0, 0]
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


data = open(GAME, "rb").read()
check(hashlib.sha256(data).hexdigest() == GAME_SHA, "Game.dll sha256 == %s" % GAME_SHA)

e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
IMAGEBASE = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
SECS = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((name, IMAGEBASE + va, vsize, raw, rsize))
TEXT = [s for s in SECS if s[0] == ".text"][0]
_, T_VA, T_VSIZE, T_RAW, T_RSIZE = TEXT
T_N = min(T_VSIZE, T_RSIZE)
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def off(va):
    for name, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def bytes_at(va, n):
    o = off(va)
    return None if o is None else data[o:o + n]


def func_end(entry_va, max_bytes=0x20000):
    pos = off(entry_va)
    if pos is None:
        return None
    limit = min(pos + max_bytes, T_RAW + T_N)
    while pos < limit:
        if data[pos] == 0xCC:
            return T_VA + (pos - T_RAW)
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            return T_VA + (pos - T_RAW)
        pos += ins.size
    return T_VA + (pos - T_RAW)


def stn(site, expect_bytes, note):
    b = bytes_at(site, len(expect_bytes) // 2)
    check(b == bytes.fromhex(expect_bytes), "%s @0x%08x = %s" % (note, site, expect_bytes))


def op(site, mnem, frag, note):
    ins = next(iter(MD.disasm(data[off(site):off(site) + 16], site)), None)
    ok = ins is not None and ins.mnemonic == mnem and frag in ins.op_str
    check(ok, "%s @0x%08x: %s %s" % (note, site, mnem, frag))


def e8_sites(target):
    seg = data[T_RAW:T_RAW + T_N]
    out = []
    i = seg.find(b"\xe8")
    while i >= 0:
        if i + 5 <= T_N:
            site = T_VA + i
            if site + 5 + struct.unpack_from("<i", seg, i + 1)[0] == target:
                out.append(site)
        i = seg.find(b"\xe8", i + 1)
    return out


def read_dword(va):
    return struct.unpack("<I", bytes_at(va, 4))[0]


def cstr(va, maxlen=120):
    o = off(va)
    end = data.find(b"\0", o, o + maxlen)
    return data[o:end].decode("ascii", "replace")


def fsize(entry):
    return func_end(entry) - entry


say("=" * 96)
say("E-0294 增补（FONT-EV 2026-12-10）SS 装载带三体（tab 填充体）＋站记录新字段＋建站方候选 探针摘要")
say("对象: Game.dll sha256 %s" % GAME_SHA)
say("=" * 96)

say("")
say("## 面① FUN_6f2c1740 站取器全体（17B）")
check(fsize(0x6F2C1740) == 17, "FUN_6f2c1740 体长 = 17B（实测 %d）" % fsize(0x6F2C1740))
stn(0x6F2C1743, "6b45086c", "imul eax, [ebp+8], 0x6c（站记录步长 0x6cB）")
stn(0x6F2C1747, "0381a4010000", "add eax, [ecx+0x1a4]（站带基 = *(this+0x1a4)）")
stn(0x6F2C174E, "c20400", "ret 4")

say("")
say("## 面② SS tab 尾派发四体（e0126⑨ {0:5d60,1:6350,2:52a0,3:6020}）")
res = {
    "tab0_FUN_6f2b5d60": e8_sites(0x6F2B5D60),
    "tab1_FUN_6f2b6350": e8_sites(0x6F2B6350),
    "tab3_FUN_6f2b6020": e8_sites(0x6F2B6020),
    "tab2_FUN_6f2b52a0": e8_sites(0x6F2B52A0),
}
for k, v in res.items():
    check(len(v) >= 1, "%s E8 站 %s" % (k, [hex(s) for s in v]))
check(res["tab0_FUN_6f2b5d60"] == [0x6F2E81BB] and res["tab1_FUN_6f2b6350"] == [0x6F2E81D4]
      and res["tab3_FUN_6f2b6020"] == [0x6F2E8206],
      "tab0/tab1/tab3 唯一站 = tab 体 FUN_6f2e7ed0 尾派发（0x6f2e81bb/81d4/8206，e0126⑨ 对合）")
check(0x6F2E81ED in res["tab2_FUN_6f2b52a0"] and 0x6F2EFFE9 in res["tab2_FUN_6f2b52a0"],
      "tab2(安装环 52a0) 双站 = 尾派发 0x6f2e81ed + 站体 FUN_6f2efb20 0x6f2effe9（e0294② 对合）")

say("")
say("### ②-a FUN_6f2b5d60 ＝ tab0(Overview) 填充体（4 数值列＋锦标赛列 3）")
say("体长 %d B" % fsize(0x6F2B5D60))
op(0x6F2B5D8C, "mov", "[0x6fbe4238]", "全局上下文 DAT_6fbe4238（e0126⑨ 对合）")
op(0x6F2B5D94, "mov", "[eax + 0x3d8]", "锦标赛旗 = [DAT_6fbe4238+0x3d8]")
stn(0x6F2B5DB2, "6a04", "max 追踪 int[4] 分配（FUN_6f0e5c60(&local,4)）")
op(0x6F2B5DBE, "call", "0x6f0e5c60", "向量分配核")
op(0x6F2B5DE3, "call", "0x6f2c1740", "站取器（LOOP1 每站）")
op(0x6F2B5DFF, "call", "0x6f1c3330", "锦标赛列 3 值源（列 esi==3 && 旗非零）")
op(0x6F2B5E0A, "call", "0x6f23e570", "锦标赛值加工")
op(0x6F2B5E17, "mov", "[eax + 0x44]", "站+0x44 解引 = int[4] 列值数组（站记录新字段）")
op(0x6F2B5E1A, "mov", "[eax + esi*4]", "列值 = 数组[esi]")
say("LOOP2（逐站逐列）:")
op(0x6F2B5E68, "mov", "[ecx + edx*4 + 8]", "宿主表 [this+0x1b0]+id*0xc+8（e0294② 帧槽带对合）")
op(0x6F2B5E71, "call", "[edx + 0xd0]", "vt+0xd0 隐（首站全隐，E-0177 极性对合）")
op(0x6F2B5E96, "mov", "[eax + esi*4]", "帧 = 槽[esi]（4 列帧）")
stn(0x6F2B5EA9, "c745ec01000000", "锦标赛路标记 [ebp-0x14] = 1")
stn(0x6F2B5ECB, "c745ec00000000", "常规路标记 [ebp-0x14] = 0")
say("领先者判定: 列值 == max[esi] && 列值 != 0")
op(0x6F2B5EDB, "cmp", "edi, eax", "列值 vs max[esi]")
stn(0x6F2B5EE9, "ba445f986f", "config 键 'ScoreScreenLarge'（领先者支）")
stn(0x6F2B5F50, "bae45d986f", "config 键 'ScoreScreenNormal'（非领先支）")
check(cstr(0x6F985F44) == "ScoreScreenLarge", "键串 0x6f985f44 = 'ScoreScreenLarge'")
check(cstr(0x6F985DE4) == "ScoreScreenNormal", "键串 0x6f985de4 = 'ScoreScreenNormal'")
stn(0x6F2B5F02, "b96c75976f", "MasterFont 字面 0x6f97756c（e0294② ×8 族）")
op(0x6F2B5F0C, "call", "0x6f324ad0", "字体名解析")
op(0x6F2B5F15, "call", "0x6f09ce60", "SetFont")
op(0x6F2B5F33, "lea", "[ecx + 0xb4]", "缩放目标 = 帧+0xb4 子对象")
op(0x6F2B5F39, "call", "0x6f0bd7c0", "SetScale")
say("配色站（e0294① 三色族扩为六枚——本站四枚）:")
stn(0x6F2B5F3E, "b83094b66f", "锦标赛领先支色指针 = 0x6fb69430")
stn(0x6F2B5F43, "b92894b66f", "锦标赛支备选 = 0x6fb69428（金）")
stn(0x6F2B5FA5, "b83494b66f", "常规领先支色指针 = 0x6fb69434")
stn(0x6F2B5FAA, "b92094b66f", "常规支备选 = 0x6fb69420（白）")
stn(0x6F2B5FAF, "837dec00", "cmove 选择门: cmp [ebp-0x14], 0（非锦标赛列）")
stn(0x6F2B5FB3, "0f44c1", "cmove eax, ecx（[ebp-0x14]==0 → ecx 支）")
op(0x6F2B5FBA, "call", "0x6f0aa210", "SetColor（单 dword 打包 FontColor setter，e0294① 对合）")
op(0x6F2B5FC5, "call", "0x6f0aa0e0", "SetNumber（列值 int）")
op(0x6F2B5FCE, "call", "[eax + 0xd4]", "vt+0xd4 显")
stn(0x6F2B6002, "68dce3b76f", "向量断言串 = 0x6fb7e3dc")
op(0x6F2B6008, "call", "0x6f1205ce", "向量断言回收")

say("")
say("### ②-b FUN_6f2b6350 ＝ tab1 填充体（5 数值列，esi 步 4 界 0x14）")
say("体长 %d B" % fsize(0x6F2B6350))
stn(0x6F2B6391, "6a05", "max 追踪 int[5] 分配")
op(0x6F2B63DD, "mov", "[edi + 0x50]", "站+0x50 解引 = int[5] 列值数组（站记录新字段，顺序映射）")
op(0x6F2B642B, "mov", "[eax + 0x10]", "max 界 5 列（+0/+4/+8/+0xc/+0x10 顺序无置换）")
op(0x6F2B648D, "mov", "[eax + ecx*4 + 8]", "宿主表 [this+0x1b0]+id*0xc+8")
op(0x6F2B6497, "mov", "[esi + eax]", "帧 = 槽[esi/4]（esi 为字节偏移 0..0x14）")
stn(0x6F2B64ED, "682894b66f", "领先者支色 = 0x6fb69428（金）")
stn(0x6F2B6543, "682094b66f", "非领先支色 = 0x6fb69420（白）")
op(0x6F2B654A, "call", "0x6f0aa210", "SetColor")
op(0x6F2B6553, "call", "[eax + 0xd4]", "vt+0xd4 显")
op(0x6F2B6561, "push", "[esi + eax]", "列值 int 直推（SetNumber 形）")
op(0x6F2B6564, "call", "0x6f0aa0e0", "SetNumber")
stn(0x6F2B656C, "83c604", "esi += 4（字节步）")
stn(0x6F2B6572, "83fe14", "5 列界（esi < 0x14）")

say("")
say("### ②-c FUN_6f2b6020 ＝ tab3 填充体（5 列：4 数值＋列 2='%d/%d\\n' 双值格式）")
say("体长 %d B" % fsize(0x6F2B6020))
stn(0x6F2B6073, "6a05", "max 追踪 int[5] 分配")
op(0x6F2B60D0, "mov", "[edi + 0x68]", "站+0x68 解引 = int[6] 列值数组（站记录新字段）")
say("max 环源偏移 {+0,+4,+0x14,+0xc,+0x10}（列 2 ↔ 索引 5 置换）:")
op(0x6F2B60D3, "mov", "[ecx]", "col0 源 = 数组[0]")
op(0x6F2B60E5, "mov", "[eax + 4]", "col1 源 = 数组[1]")
op(0x6F2B60FB, "mov", "[eax + 0x14]", "col2 源 = 数组[5]（置换站）")
op(0x6F2B6111, "mov", "[eax + 0xc]", "col3 源 = 数组[3]")
op(0x6F2B612D, "mov", "[eax + 0x10]", "col4 源 = 数组[4]")
stn(0x6F2B61A6, "b805000000", "esi==2 → 索引置换为 5")
stn(0x6F2B61AB, "0f44c8", "cmove ecx, 5（列 2 领先判定用索引 5）")
say("列 2 ＝ '%d/%d\\n' 双值格式产串:")
stn(0x6F2B62A7, "68585f986f", "格式串 = 0x6f985f58")
check(cstr(0x6F985F58) == "%d/%d\n", "0x6f985f58 = '%%d/%%d\\n'")
op(0x6F2B629B, "push", "[eax + 8]", "格式实参 b = 数组[2]")
op(0x6F2B629E, "push", "[eax + 0x14]", "格式实参 a = 数组[5]")
op(0x6F2B62B2, "call", "0x6f1205d4", "_snprintf(buf[0x400], 0x400, '%%d/%%d\\n', a, b)")
op(0x6F2B62C3, "call", "0x6f0aa130", "SetText（列 2 组合文本）")
op(0x6F2B62CF, "call", "0x6f0aa0e0", "SetNumber（余列数值）")
stn(0x6F2B621D, "682894b66f", "领先者支色 = 0x6fb69428（金）")
stn(0x6F2B6281, "682094b66f", "非领先支色 = 0x6fb69420（白）")
op(0x6F2B6288, "call", "0x6f0aa210", "SetColor")
op(0x6F2B62D8, "call", "[eax + 0xd4]", "vt+0xd4 显")

say("")
say("## 面③ CTextFrame 写站体裁决")
say("")
say("### ③-a FUN_6f0aa130 ＝ SetText(char*)（strlen 入口；+0x1e4 容量/+0x1e8 缓冲）")
op(0x6F0AA13F, "push", "edi", "arg 串推栈")
op(0x6F0AA140, "call", "0x6f1206e2", "strlen（第二参=char* 语义裁决）")
op(0x6F0AA145, "cmp", "[esi + 0x1e8], 0", "缓冲门 = frame+0x1e8")
op(0x6F0AA150, "cmp", "[esi + 0x1e4]", "长度 vs frame+0x1e4 容量")
op(0x6F0AA15C, "call", "0x6f0a94b0", "旗 0（原地写路）")
op(0x6F0AA170, "call", "0x6f120634", "memcpy(缓冲, 串, len+1)")
stn(0x6F0AA180, "6821020000", "扩容断言行号 0x221")
check(cstr(0x6F95B188) == "CTextFrame.cpp", "扩容断言文件 = CTextFrame.cpp")
op(0x6F0AA18B, "call", "0x6f120688", "重分配")
op(0x6F0AA1AC, "mov", "[esi + 0x22c], 1", "脏位 frame+0x22c")
op(0x6F0AA1B6, "mov", "[esi + 0x230], 1", "脏位 frame+0x230")
op(0x6F0AA1C0, "mov", "[esi + 0x224], 1", "脏位 frame+0x224")
op(0x6F0AA1CA, "call", "0x6f0a9490", "后处理 0x100")
op(0x6F0AA1F2, "mov", "[esi + 0x1ec]", "frame+0x1ec = 缓冲")
op(0x6F0AA1F8, "call", "0x6f0bd630", "frame+0xb4 子对象置位（实参 1）")
op(0x6F0AA1FD, "mov", "[esi + 0x23c]", 1 if False else "1", "脏位 frame+0x23c") if False else None
stn(0x6F0AA1FE, "c7863c02000001000000", "脏位 frame+0x23c = 1")
stn(0x6F0AA20B, "c20400", "ret 4")

say("")
say("### ③-b FUN_6f0aa0e0 ＝ SetNumber(int)（'%d' 产串→SetText 包装）")
op(0x6F0AA0F5, "call", "0x6f0a94b0", "旗 1")
stn(0x6F0AA100, "68b02f956f", "格式串 = 0x6f952fb0（'%d'，e0126/e0294 对合）")
check(cstr(0x6F952FB0) == "%d", "0x6f952fb0 = '%%d'")
op(0x6F0AA108, "call", "0x6f1205d4", "_snprintf(buf[0x20], 0x20, '%d', arg)")
op(0x6F0AA116, "call", "0x6f0aa130", "SetText")
stn(0x6F0AA129, "c20400", "ret 4")
say("裁决: 三体列值全为数值语义——+0x44 int[4] / +0x50 int[5] / +0x68 int[6]；SetText 仅列 2 组合文本")

say("")
say("## 面④ 配色族原始 dword（e0294① 三枚扩为六枚；字节序按 E-0275④⑤ R<<24|G<<16|B<<8|A）")
for va in (0x6FB69420, 0x6FB69424, 0x6FB69428, 0x6FB6942C, 0x6FB69430, 0x6FB69434):
    d = read_dword(va)
    r, g, b2, a = (d >> 24) & 255, (d >> 16) & 255, (d >> 8) & 255, d & 255
    say("  0x%08x = 0x%08x  R%d G%d B%d A%d" % (va, d, r, g, b2, a))
check(read_dword(0x6FB69420) == 0xFFFFFFFF, "0x6fb69420 = 0xffffffff（白，e0294① 对合）")
check(read_dword(0x6FB69424) == 0xFFEECC48, "0x6fb69424 = 0xffeecc48（暖白，e0294① 对合）")
check(read_dword(0x6FB69428) == 0xFFFFDB47, "0x6fb69428 = 0xffffdb47（金，e0294 勘正候选 R255 G255 B219 A71 确认）")
check(read_dword(0x6FB6942C) == 0xFF000000, "0x6fb6942c = 0xff000000（新成员）")
check(read_dword(0x6FB69430) == 0xFF00FF00, "0x6fb69430 = 0xff00ff00（锦标赛领先支，新成员）")
check(read_dword(0x6FB69434) == 0xFF009600, "0x6fb69434 = 0xff009600（锦标赛常规支，新成员）")

say("")
say("## 面④-b 建站方候选沿留（负结论＋候选清单）")
say("")
say("负结论: FUN_6f2b5d60/6f2b6350/6f2b6020 三体皆为列值消费方（读 +0x44/+0x50/+0x68，写帧不写站）——"
     "e0294③『建站方未取——SS 装载带 FUN_6f2b5d60/6f2b6350/6f2b6020 同族未开』候选排除。")
say("站记录字段扩充（消费面实证）: {+0 描述符 id, +0x10 序号, +0x2c 色门, +0x44→int[4], +0x50→int[5],"
    " +0x5c 帧指针[5], +0x68→int[6]}（0x6cB 带）")
say("建站方候选（+0x1a4 带写站/计数带写站普查，CC 锚点函数界）:")
op(0x6F2E681D, "call", "0x6f2c1740", "候选 A: FUN_6f2e67f0（CScoreScreen.cpp）站取器调用")
stn(0x6F2E6890, "68dc010000", "0x1dc 分配#1 尺寸压栈（行 0x5f6）")
stn(0x6F2E6D73, "68dc010000", "0x1dc 分配#2 尺寸压栈（行 0x678）")
op(0x6F2E6895, "call", "0x6f120628", "0x1dc 分配#1（CScoreScreen.cpp:0x5f6）")
check(cstr(0x6F985D20).endswith("Glue/CScoreScreen.cpp"),
      "分配断言文件 0x6f985d20 = 'D:\\\\BuildServer\\\\...\\\\Glue/CScoreScreen.cpp'")
op(0x6F2E6D78, "call", "0x6f120628", "0x1dc 分配#2（CScoreScreen.cpp:0x678）")
op(0x6F2E6E45, "call", "0x6f0a9560", "CTextFrame 创建包装（E-0052 对合）")
op(0x6F2E6D50, "mov", "[edi + 0x23c]", "宿主表读 = this+0x23c（e0294② 宿主表对合）")
op(0x6F2E6851, "mov", "[edi + 0x20c]", "宿主表读 = this+0x20c")
op(0x6F2E6CD4, "mov", "[edi + 0x248]", "宿主表读 = this+0x248")
op(0x6F2B726D, "mov", "[esi + 0x184]", "候选 B: FUN_6f2b7160 站计数写 this+0x184")
op(0x6F2B727F, "mov", "[esi + 0x188]", "候选 B: this+0x188 写")
op(0x6F2B72C7, "mov", "[esi + 0x198]", "候选 B: this+0x198 写")
say("沿留: 候选逐体闭合（写 +0x44/+0x50/+0x68 的直接写方）归下窗『查库→投证→登记』循环。")

say("")
say("## 汇总")
say("断言 %d / 失败 %d" % (COUNT[0], COUNT[1]))
say("")

text = "\n".join(OUT) + "\n"
if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)
    print("written:", SUMMARY)
print("checks: %d pass, %d fail" % (COUNT[0], COUNT[1]))
print("sha256(summary):", hashlib.sha256(text.encode("utf-8")).hexdigest())
if COUNT[1]:
    sys.exit(1)
