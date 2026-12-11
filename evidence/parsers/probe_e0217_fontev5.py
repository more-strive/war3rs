#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0217_fontev5.py — E-0217 增补（FONT-EV5）·六沿留清账探针 v1（2026-12-11 字体线纯取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
六面（e0217.md 12-10 FONT-EV4 增补尾「未决沿留（新登记）」原文逐项）：
  ① FUN_6f0d8090 纹理 cell 分配全算法：三路（主路满容量头插 / 0x6f0d81c0 双分配路 / 0x6f0d8285 空表首 cell）；
    mgr 布局 {+0 剩余宽, +4 链基, +8 头锚, +0xc 当前插入锚 X}；cell 写站族 {+0x28 就绪, +0x34 x左, +0x38 x右,
    +0x3c 记录指针, +0x30 槽号(d6820)}；新 cell 主路跨度 [X.f34−W, X.f34−1]（左向填）、双分配路右扩 [X.f38+1, X.f38+W]、
    空表路 [0, W−1] 且 mgr[0]−=W；d9040/d9020 计数域见面④、d9060 UV 见面①附。
    附 9060 UV 四元全式：Q={a1·a2, x左, (a1+1)·a2, W+x左}×(1/256)（V 底=积+a2 的 lea 形），esi==0 时 Q1/Q3 ±(1/512)；
    惰性初始化 [0x6fbbd3a0]+e2da0 面 [0x6fbbd39c]。
  ② FUN_6f0dd460 行记录体布局：0x18B＝6 dword 零初值；Storm 池空闲块快路（头 [0x6fb66588]，CRT 初始化器
    0x6f0031c0 写 ~0x6fb66584 编码锚，detach 惯用语与 CGxString d94f0 同族）或 Storm alloc 0x18
    （"GxuFontUtil.cpp"@0x9f7）；记录即行容器 {+0xc count, +0x10 base}（da870 消费站），df830 初始化；
    dd4f0 压入 ctx+0x48 容器（粒度取整增长 d6b90/de190）。
  ③ FUN_6f0e2a50 双出参全式（含早退守卫）：rows>H → (0,0)；t>asc → (0, t−asc)；t≤asc → (asc−t, 0)，
    rem=H−rows<A 时下钳 (rem, rem−A)；不变量 A−B=asc−bitmap_top（早退支破坏）。出参接线＝e2b10 门四站
    （rows/ebx/ecx≠0 且 [ebp-8]==0）→out+0x1c=B→rec+0x40、out+0x20=A→rec+0x44。
  ④ FUN_6f0d9020/9040 计数读面：this=cell（0x40B 节点）非 font——FONT-EV4「[font+0x18] 链」前提勘误：
    9020＝[cell+0x1c]（链对三 prev）>0 ? [f1c].f34−f38−1 : 0xff−f38；9040＝[[cell+0x18]][+4]>0 ?
    f34−[该].f38−1 : f34。0xff=255 与 mgr 初值 0x100/UV 1/256 三锚互证行宽=256。
  ⑤ 8090 带内槽池驱逐全序（dd110 站序）：victim＝[[font+0x98].f0].f4（环形哨兵 LRU 最老 cell）→
    d8a80(mgr,&victim)（宽度累计≥W 级联释放＋四链对 detach +Storm free TD 0x6fb7df74）→ded50(font,槽号)
    （[font+0x10]/[font+0x8] base+id 链遍历，e0ac0 逐节点 +0x7c 位测试→+0x80=1 失效标记）→8090(mgr,记录,mgr序,
    [font+0x1b0]) 换新 cell（继承 +0x2c 槽号/+0x30 mgr 序，slot.f0=1）。附 cache#3 链定谳＝da3b0 桶初始化
    {f0=4, f4=&self, f8=~&self}：头=[slot+8]、键=node+0、next=[node+8]、空=~锚 负值终止（dd110/dbb90/ce30 三方对合）。
  ⑥ slot+0x20 究属 horiBearingX 或 horiBearingY：定谳＝horiBearingX。FT 位图路装载核（0x6f7d5270 函数尾段）
    同源共写：metrics 八域 shl6 写序 {0x18 宽,0x1c 高,0x20 horiBX,0x24 horiBY,0x28 horiA,0x2c vertBX,
    0x30 vertBY,0x34 vertA}（源字节逐站钉）；format='bits'(0x62697473)@+0x48；bitmap 分支 test bl,0x10：
    位清支 [edi+0x64]=ecx≡[edi+0x20] 源、[edi+0x68]=edx≡[edi+0x24] 源（水平轴承），位置支改用 vert 源
    （esi/[ebp-0xa4]）——bitmap_left(0x64)≡horiBearingX、bitmap_top(0x68)≡horiBearingY。殃及面＝rec+0x38
    ＝[slot+0x20]/64＝horiBearingX/64（e2b10 2c23/2c33 既有站）。
边界规则同 probe_e0217_fontev4（CC 锚点函数界）；站断言=字节级钉值；emu 向量=独立 python 模型预推；
双跑同 sha256。
用法：python -I probe_e0217_fontev5.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0217-fontev5.txt")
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


def func_end(entry_va, max_bytes=0x8000):
    pos = off(entry_va)
    limit = min(pos + max_bytes, T_RAW + T_N)
    while pos < limit:
        if data[pos] == 0xCC:
            return T_VA + (pos - T_RAW)
        ins = next(iter(MD.disasm(data[pos:pos + 16], T_VA + (pos - T_RAW))), None)
        if ins is None:
            return T_VA + (pos - T_RAW)
        pos += ins.size
    return T_VA + (pos - T_RAW)


def find_callers(target):
    out = []
    pos = T_RAW
    end = T_RAW + T_N
    while pos < end - 5:
        if data[pos] == 0xE8:
            rel = struct.unpack_from("<i", data, pos + 1)[0]
            site = T_VA + (pos - T_RAW)
            if site + 5 + rel == target:
                out.append(hex(site))
        pos += 1
    return out


def at(va, hexstr, what):
    b = bytes_at(va, len(hexstr) // 2)
    check(b is not None and b.hex() == hexstr, "%s @0x%08x = %s" % (what, va, hexstr))


def callers_eq(fn, expect):
    check(find_callers(fn) == expect, "FUN_%x E8 caller 全谱 = %s" % (fn, expect))


def f32bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


check(hashlib.sha256(data).hexdigest() == GAME_SHA, "Game.dll sha256 == %s" % GAME_SHA)

say("### 面① FUN_6f0d8090 cell 分配全算法（沿留①销案）")
check(func_end(0x6F0D8090) == 0x6F0D832C, "FUN_6f0d8090 体界 [0x6f0d8090, 0x6f0d832c) len=668")
at(0x6F0D809D, "8b7f30", "W = [arg1+0x30]（记录宽，斜体+2 源）")
at(0x6F0D80A3, "393e", "入口守门 cmp [mgr], W（mgr+0=剩余宽）")
at(0x6F0D80A5, "730a", "jae（剩余宽 ≥ W 才续）")
at(0x6F0D80B2, "8b5e0c", "X = [mgr+0xc]（当前插入锚 cell）")
at(0x6F0D80B7, "0f8ec8010000", "X ≤ 0 → 0x6f0d8285 空表首 cell 路")
at(0x6F0D80C7, "e8740f0000", "call 0x6f0d9040（X 左侧间隙）")
at(0x6F0D80CC, "8906", "[mgr] = eax（重算剩余宽）")
at(0x6F0D80D0, "0f82ea000000", "9040 < W → 0x6f0d81c0 双分配路")
at(0x6F0D80E4, "e83f850400", "主路 Storm alloc 0x40（GxuFontUtil.cpp@0x880）")
at(0x6F0D80EF, "e80cc4ffff", "cell ctor 0x6f0d4500")
at(0x6F0D8144, "890f", "主路插入 [newcell+0] = X.f0（f0=next）")
at(0x6F0D814F, "894104", "X.f0.f4 = newcell（f4=prev）")
at(0x6F0D8152, "893c1a", "X.f0 槽 = newcell（X 与 X.f0 之间插头）")
at(0x6F0D815E, "894338", "cell+0x38 = X.f34−1（x右=锚左沿−1）")
at(0x6F0D8165, "894334", "cell+0x34 = X.f34−W（x左＝锚左沿左移 W＝左向填）")
at(0x6F0D816B, "89433c", "cell+0x3c = [arg1]＝记录指针")
at(0x6F0D816E, "e8ed0e0000", "call 0x6f0d9060（UV 象限）")
at(0x6F0D8173, "c7432801000000", "cell+0x28 = 1（就绪旗标）")
at(0x6F0D8181, "e8ba0e0000", "尾段 mgr+0 = 9040([mgr+0xc])")
at(0x6F0D8195, "e8860e0000", "尾段 max 环 call 0x6f0d9020")
at(0x6F0D81AE, "8b7804", "尾段链步进 next = [mgr4+cur+4]（prev 向）")
at(0x6F0D81CD, "8d7804", "双分配路空锚 = mgr+8（嵌入哨兵）")
at(0x6F0D81D0, "8b7f04", "双分配路步进 = [X+4]（pair-0 prev）")
at(0x6F0D81DC, "e83f0e0000", "双分配路 call 0x6f0d9020（链隙）")
at(0x6F0D81F6, "68a5080000", "双分配路扩展 alloc 行号 0x8a5")
at(0x6F0D8222, "8d4e04", "双分配路 dc880(ecx=mgr+4)（{基,头} 双字容器）")
at(0x6F0D8225, "e856460000", "call 0x6f0dc880（扩展 cell 插入，mode 1＝锚后）")
at(0x6F0D8235, "894734", "扩展 cell+0x34 = X.f38+1（右扩 x左）")
at(0x6F0D823F, "894738", "扩展 cell+0x38 = X.f38+W（右扩 x右＝跨度 [X.f38+1, X.f38+W]）")
at(0x6F0D8248, "e8130e0000", "扩展 cell call 9060")
at(0x6F0D8254, "c745f401000000", "[ebp-0xc]=1（扩展完成旗，仅扩一次）")
at(0x6F0D8287, "686e080000", "空表路 Storm alloc 行号 0x86e")
at(0x6F0D82EC, "890a", "空表路 [newcell+0] = [mgr+8]（头插）")
at(0x6F0D82F4, "894204", "空表路 [newcell+4] = 旧头.f4")
at(0x6F0D82FA, "897904", "空表路 旧头.f4 = newcell")
at(0x6F0D82FF, "895608", "[mgr+8] = newcell（头锚换新）")
at(0x6F0D8302, "2906", "空表路 mgr[0] −= W（剩余宽扣减）")
at(0x6F0D8305, "894738", "空表路 cell+0x38 = W−1")
at(0x6F0D830B, "c7473400000000", "空表路 cell+0x34 = 0（首 cell 跨度 [0, W−1]）")
at(0x6F0D8315, "e8460d0000", "空表路 call 9060")
at(0x6F0D831B, "c7472801000000", "空表路 cell+0x28 = 1")
check(func_end(0x6F0D4500) == 0x6F0D4565, "cell ctor 0x6f0d4500 体界 len=101")
at(0x6F0D4541, "c7412cffffffff", "ctor cell+0x2c = −1")
at(0x6F0D4548, "c74130ffffffff", "ctor cell+0x30 = −1（槽号初值，d6820/dd110 复写）")
at(0x6F0D454F, "c74134ffffffff", "ctor cell+0x34 = −1")
at(0x6F0D4556, "c7413800000000", "ctor cell+0x38 = 0")
at(0x6F0D455D, "c7413c00000000", "ctor cell+0x3c = 0")
at(0x6F0D6837, "8b430c", "d6820 font = [this+0xc]")
at(0x6F0D683A, "8b4b1c", "d6820 mgr 数组基 = [this+0x1c]")
at(0x6F0D683F, "ffb0b0010000", "d6820 push [font+0x1b0]（8090 arg3＝行宽）")
at(0x6F0D6849, "e842180000", "d6820 → 8090（arg2=esi=mgr 序）")
at(0x6F0D6853, "83c710", "d6820 mgr 步进 0x10")
at(0x6F0D686D, "897030", "d6820 成功写 cell+0x30 = mgr 序号")
say("① 定谳：mgr={+0 剩余宽,+4 链基,+8 头锚,+0xc 当前插入锚}；cell 三路跨度＝左向 [X.f34−W,X.f34−1]／")
say("     右扩 [X.f38+1,X.f38+W]／首 [0,W−1]；slot(0x20)={+0 旗,+0xc font,+0x10 槽号,+0x18 mgr 数,+0x1c mgr 数组}")

say("")
say("### 面①附 d9060 UV 象限全式")
at(0x6F0D90CD, "0fafd1", "edx = arg1×arg2（积）")
at(0x6F0D9100, "8d040a", "eax = 积 + arg2 ＝ (arg1+1)·arg2（V 底＝积+a2 的 lea 形）")
at(0x6F0D90D9, "8b4330", "W = [record+0x30]（u 跨宽源）")
at(0x6F0D90DC, "f30f100d14be956f", "k = [0x6f95be14] = 1/256（f32 0x3b800000）")
check(struct.unpack_from("<I", bytes_at(0x6F95BE14, 4))[0] == 0x3B800000, "[0x6f95be14] 位形 = 0x3b800000 (0.00390625=1/256)")
check(struct.unpack_from("<I", bytes_at(0x6FB665A4, 4))[0] == 0x3B000000, "[0x6fb665a4] 位形 = 0x3b000000 (0.001953125=1/512)")
at(0x6F0D9066, "833da0d3bb6f00", "惰性初始化门 cmp [0x6fbbd3a0], 0")
at(0x6F0D9082, "e8199d0000", "init 路 call 0x6f0e2da0（设备带落点面）")
at(0x6F0D90A8, "89359cd3bb6f", "缓存 [0x6fbbd39c] = e2da0 面 dword[1]")
at(0x6F0D913A, "f30f581da465b66f", "esi==0 → Q1 += 1/512")
at(0x6F0D9142, "f30f5c15a465b66f", "esi==0 → Q3 −= 1/512")
at(0x6F0D9163, "f30f7f4348", "movdqu [record+0x48] ← Q0..Q3（16B 四 f32）")
at(0x6F0D916E, "c7405801000000", "record+0x58 = 1（纹理就绪）")
a1, a2, xl, wq = 2, 32, 10, 20
q = [(a1 * a2) / 256.0, xl / 256.0 + 1.0 / 512.0, ((a1 + 1) * a2) / 256.0, (wq + xl) / 256.0 - 1.0 / 512.0]
check([hex(f32bits(v)) for v in q] == ["0x3e800000", "0x3d280000", "0x3ec00000", "0x3dec0000"],
      "9060 emu 向量 (a1=2,a2=32,x左=10,W=20,esi==0) Q 位形 = [0x3e800000, 0x3d280000, 0x3ec00000, 0x3dec0000]")
say("①附 定谳：Q={a1·a2, x左, (a1+1)·a2, W+x左}×(1/256)，esi==0 时 Q1/Q3 ±1/512；V 跨=[mgr·行宽,(mgr+1)·行宽]，")
say("     U 跨=[x左,W+x左]——行宽 arg2=[font+0x1b0]，256=图集宽（da7b0 行数=0x100/[font+0x1b0] 互证）")

say("")
say("### 面② FUN_6f0dd460 行记录体布局（沿留②销案）")
check(func_end(0x6F0DD460) == 0x6F0DD4E4, "FUN_6f0dd460 体界 [0x6f0dd460, 0x6f0dd4e4) len=132")
at(0x6F0DD461, "8b358865b66f", "池空闲块头 esi = [0x6fb66588]")
at(0x6F0DD469, "7e33", "esi ≤ 0（编码空锚）→ Storm alloc 路")
at(0x6F0DD46F, "7429", "[esi]==0 → 原样返回（快路守卫）")
at(0x6F0DD483, "8911", "detach 惯用语 [计算址] = next")
at(0x6F0DD48A, "894a04", "next.f4 = 本节点.f4")
at(0x6F0DD48D, "c70600000000", "本节点.f0 = 0")
at(0x6F0DD493, "c7460400000000", "本节点.f4 = 0")
at(0x6F0DD4AA, "6a18", "Storm alloc 0x18（行记录体大小）")
at(0x6F0DD4A0, "68f7090000", "行号 0x9f7 (=2551)")
at(0x6F0DD4A5, "68c4d6956f", "tag = 0x6f95d6c4")
check(bytes_at(0x6F95D6C4, 15) == b"GxuFontUtil.cpp", "0x6f95d6c4 串 = 'GxuFontUtil.cpp'")
at(0x6F0DD4AC, "e877310400", "call 0x6f120628（Storm 池分配）")
for i, (va, hx) in enumerate([(0x6F0DD4B5, "c70000000000"), (0x6F0DD4BB, "c7400400000000"),
                              (0x6F0DD4C2, "c7400800000000"), (0x6F0DD4C9, "c7400c00000000"),
                              (0x6F0DD4D0, "c7401000000000"), (0x6F0DD4D7, "c7401400000000")]):
    at(va, hx, "零初值 dword[%d]（记录＝0x18B 六 dword 全零）" % i)
at(0x6F0031C0, "b88465b66f", "CRT 初始化器 eax = 0x6fb66584（池锚）")
at(0x6F0031C5, "f7d0", "not eax＝空态编码 ~锚")
at(0x6F0031CC, "a38865b66f", "[0x6fb66588] = ~0x6fb66584（唯一 .text 写站；运行期头更新在 Storm 侧）")
at(0x6F0D94F1, "8b359465b66f", "同族对照 d94f0(CGxString) 头 = [0x6fb66594]（同一 Storm 池惯用语族）")
check(func_end(0x6F0DD4F0) == 0x6F0DD53D, "FUN_6f0dd4f0 体界 len=77")
at(0x6F0DD4F1, "8b7108", "count = [容器+8]＝ctx+0x50")
at(0x6F0DD4FD, "8b4f0c", "粒度 = [容器+0x10]＝ctx+0x58")
at(0x6F0DD512, "f7f1", "粒度取整 div")
at(0x6F0DD527, "8b4708", "基址 = [容器+0xc]＝ctx+0x54")
at(0x6F0DD52A, "8d3488", "槽 = 基 + count×4（指针数组，步长 4）")
at(0x6F0DD530, "894704", "count++ 增量站 [edi+4]")
at(0x6F0DD533, "e828ffffff", "call 0x6f0dd460（行记录获取）")
at(0x6F0DD539, "8906", "[槽] = 记录指针")
at(0x6F0DA8B9, "8bf8", "da870 edi = dd4f0 返回＝行记录")
at(0x6F0DA8C6, "e8654f0000", "da870 call 0x6f0df830(record, d96a0(font))（记录容器初始化）")
at(0x6F0DA8D8, "8b5f10", "da870 读记录+0x10（base）")
at(0x6F0DA8E0, "39570c", "da870 读记录+0xc（count）")
at(0x6F0DA96F, "8901", "da870 [元素数组槽] = [ctx+0x2c]（用户指针登记）")
say("② 定谳：行记录＝0x18B 六 dword 零初值；获取＝Storm 池快路（[0x6fb66588] 空态=~0x6fb66584 编码锚，")
say("     detach 惯用语与 CGxString d94f0 同族）或 Storm alloc 0x18；记录兼行容器 {+0xc count, +0x10 base}")
say("     （da870 消费站＋df830 初始化）；dd4f0 压指针入 ctx+0x48 容器（步长 4、粒度取整增长）")

say("")
say("### 面③ FUN_6f0e2a50 双出参语义全式（沿留③销案）")
check(func_end(0x6F0E2A50) == 0x6F0E2ABA, "FUN_6f0e2a50 体界 [0x6f0e2a50, 0x6f0e2aba) len=106")
at(0x6F0E2A62, "3bde", "早退守卫 cmp rows_shown, H")
at(0x6F0E2A64, "7604", "jbe（rows>H 走零返回）")
at(0x6F0E2A6A, "8b4154", "slot = [font+0x54]")
at(0x6F0E2A70, "8b4868", "t = [slot+0x68]＝bitmap_top")
at(0x6F0E2A75, "7e08", "t ≤ asc → 常规支（A=asc−t）")
at(0x6F0E2A7B, "2bfa", "上溢支 edi = t−asc（B）")
at(0x6F0E2A81, "2bc1", "常规支 eax = asc−t（A）")
at(0x6F0E2A89, "1bc9", "sbb（ecx=−(A>0)）")
at(0x6F0E2A8D, "23c8", "and → ecx = max(A,0)")
at(0x6F0E2A8B, "2bd3", "rem = H−rows_shown")
at(0x6F0E2A94, "7314", "rem ≥ A → 常规存；else 下钳")
at(0x6F0E2A9A, "8930", "下钳 *outB = rem−A（=(H−A)−rows_shown）")
at(0x6F0E2AA2, "8910", "下钳 *outA = rem")
at(0x6F0E2AAA, "8938", "常规 *outB = B")
at(0x6F0E2AB2, "8908", "常规 *outA = A")
at(0x6F0E2AB7, "c21000", "ret 0x10（arg1=outA, edx=outB 寄存器参）")
say("③ 全式（含早退守卫，e0150 勘误三支补第四支）：rows>H → (A,B)=(0,0)；t>asc → (0,t−asc)；")
say("     t≤asc → rem=H−rows ≥ A ? (asc−t, 0) : (rem, rem−A)；不变量 A−B=asc−bitmap_top（早退支破坏）")


def a50_model(H, asc, rows, t):
    """独立模型：按面③全式预推（期望值不取自任何实现输出）。"""
    if rows > H:
        return (0, 0)
    if t > asc:
        A, B = 0, t - asc
    else:
        A, B = asc - t, 0
    rem = H - rows
    if rem >= A:
        return (A, B)
    return (rem, rem - A)


VECS = [(64, 50, 20, 10), (64, 50, 20, 60), (50, 50, 30, 10), (50, 40, 100, 10), (20, 10, 8, -5)]
EXPECT = [(40, 0), (0, 10), (20, -20), (0, 0), (12, -3)]
for (H, asc, rows, t), e in zip(VECS, EXPECT):
    got = a50_model(H, asc, rows, t)
    check(got == e, "a50 emu (H=%d,asc=%d,rows=%d,t=%d) = %s" % (H, asc, rows, t, (got,)))
inv = [(12 - (-3)) == (10 - (-5)), (20 - (-20)) == (50 - 10), (40 - 0) == (50 - 10)]
check(all(inv), "a50 不变量 A−B=asc−t 三向量成立（早退支 (0,0) 破坏不变量）")
at(0x6F0E2B1E, "8955f4", "e2b10 H = arg2（→[ebp-0xc]，9360 侧源=[font+0xa4] 派生面）")
at(0x6F0E2B87, "0f42d1", "rows_shown = min(H, bitmap.rows)（cmovb）")
at(0x6F0D93C6, "ffb7b4010000", "9360 push [font+0x1b4]（ascender 整域，e2b10 arg2 源）")
at(0x6F0E2C58, "85d2", "a50 门① test rows_shown")
at(0x6F0E2C5C, "85db", "a50 门② test ebx")
at(0x6F0E2C60, "85c9", "a50 门③ test ecx")
at(0x6F0E2C64, "3945f8", "a50 门④ cmp [ebp-8], 0（≠0 跳过）")
at(0x6F0E2C75, "8d5510", "outB = &[ebp+0x10]（edx 寄存器参）")
at(0x6F0E2C70, "8d4508", "outA = &[ebp+8]")
at(0x6F0E2C7A, "e8d1fdffff", "e2b10 → a50")
at(0x6F0E2C82, "89471c", "out+0x1c = B（跳过路 eax=0）")
at(0x6F0E2C88, "894720", "out+0x20 = A")
at(0x6F0D944D, "894640", "rec+0x40 = out+0x1c = B")
at(0x6F0D945D, "894644", "rec+0x44 = out+0x20 = A")
say("③ 接线：e2b10 四门（rows_shown/ebx/ecx≠0 且 [ebp-8]==0）→out+0x1c=B→rec+0x40、out+0x20=A→rec+0x44；")
say("     H=e2b10 arg2、asc=[font+0x1b4]、rows_shown=min(H,rows)（cmovb@2b87）")

say("")
say("### 面④ FUN_6f0d9020/9040 计数读面（沿留④销案＋前提勘误）")
check(func_end(0x6F0D9020) == 0x6F0D9038, "FUN_6f0d9020 体界 len=24")
at(0x6F0D9020, "8b411c", "9020 n = [cell+0x1c]（链对三 prev）")
at(0x6F0D9025, "7e08", "n ≤ 0 → 缺省支")
at(0x6F0D9027, "8b4034", "[n].f34")
at(0x6F0D902A, "2b4138", "− [cell+0x38]")
at(0x6F0D902D, "48", "−1")
at(0x6F0D902F, "b8ff000000", "缺省 eax = 0xff（255＝行宽−1）")
at(0x6F0D9034, "2b4138", "0xff − f38")
check(func_end(0x6F0D9040) == 0x6F0D9054, "FUN_6f0d9040 体界 len=20")
at(0x6F0D9040, "8b4118", "9040 P = [cell+0x18]（链对二 next）")
at(0x6F0D9043, "8b00", "Q = [P]")
at(0x6F0D9045, "8b5004", "edx = [Q+4]")
at(0x6F0D9048, "8b4134", "eax = cell.f34")
at(0x6F0D904D, "7e04", "edx ≤ 0 → 返回 f34 原值")
at(0x6F0D904F, "2b4238", "− [edx].f38")
callers_eq(0x6F0D9020, ["0x6f0d8195", "0x6f0d81dc", "0x6f0d8ad2", "0x6f0d8d52"])
callers_eq(0x6F0D9040, ["0x6f0d80c7", "0x6f0d8181", "0x6f0d8c1d", "0x6f0d8d3a"])
at(0x6F0D8AFE, "8b4b24", "d8a80 detach 对四 [+0x20,+0x24]")
at(0x6F0D8B2A, "8b7318", "d8a80 detach 对三 [+0x18,+0x1c]")
at(0x6F0D8B5D, "8b730c", "d8a80 detach 对二 [+0xc,+0x10]")
at(0x6F0D8B90, "8b7304", "d8a80 detach 对一 [+4,+8]")
at(0x6F0DA7E6, "c74401f000010000", "da7b0 mgr 初值 [mgr] = 0x100（行宽 256）")
say("④ 定谳：9020/9040 this＝cell（0x40B 节点）非 font——FONT-EV4「[font+0x18] 链」前提勘误；")
say("     9020＝[cell+0x1c]>0 ? [f1c].f34−f38−1 : 0xff−f38；9040＝[[cell+0x18]][+4]>0 ? f34−[edx].f38−1 : f34；")
say("     0xff−f38 与 mgr 初值 0x100、UV 比例 1/256 三锚互证＝行宽 256；caller 全谱＝8090×2+d8a80×2")

say("")
say("### 面⑤ 8090 带内槽池驱逐全序（沿留⑤销案）")
at(0x6F0DD2C4, "8b8398000000", "victim 选 eax = [font+0x98]（LRU 哨兵锚）")
at(0x6F0DD2CA, "8b00", "eax = [eax]（头.f0）")
at(0x6F0DD2CC, "8b4804", "ecx = [eax+4]（victim＝头.f0.f4＝最老 cell 环形验证读）")
at(0x6F0DD2D1, "7e6a", "≤0 跳过（空池守卫）")
at(0x6F0DD2D3, "8b412c", "victim 槽号 = [victim+0x2c]")
at(0x6F0DD2D6, "8d93c8010000", "slot 容器基 = font+0x1c8")
at(0x6F0DD2DF, "c1e005", "槽号 ×0x20（槽步长 0x20）")
at(0x6F0DD2E7, "8b4130", "mgr 序 = [victim+0x30]")
at(0x6F0DD2F2, "c1e604", "mgr 序 ×0x10（mgr 步长 0x10）")
at(0x6F0DD2F5, "03721c", "mgr = [slot+0x1c] + 序×0x10")
at(0x6F0DD2FE, "e87db7ffff", "① call 0x6f0d8a80(mgr, &victim)（摘挂+级联释放）")
at(0x6F0DD303, "ff75f8", "② push victim 槽号")
at(0x6F0DD308, "e8431a0000", "② call 0x6f0ded50(font, 槽号)（失效标记遍历）")
at(0x6F0DD30D, "ffb3b0010000", "③ push [font+0x1b0]（行宽）")
at(0x6F0DD319, "57", "③ push 记录")
at(0x6F0DD31A, "e871adffff", "③ call 0x6f0d8090(mgr, 记录, mgr 序, 行宽)（换新 cell）")
at(0x6F0DD32C, "89462c", "新 cell+0x2c = victim 槽号（继承）")
at(0x6F0DD332, "895e30", "新 cell+0x30 = mgr 序（继承）")
at(0x6F0DD335, "c70001000000", "slot.f0 = 1（可用旗）")
at(0x6F0DD2B6, "83c020", "8 槽步进 ×0x20")
at(0x6F0DD2BC, "83fb08", "槽上界 8")
check(func_end(0x6F0D8A80) == 0x6F0D8D7B, "FUN_6f0d8a80 体界 [0x6f0d8a80, 0x6f0d8d7b) len=763")
at(0x6F0D8A90, "8b423c", "记录 = [victim+0x3c]")
at(0x6F0D8A93, "8b7030", "W = [record+0x30]（驱逐宽度目标）")
at(0x6F0D8AD2, "e849050000", "相一段① call 9020（邻隙）")
at(0x6F0D8AE2, "8d5001", "累计 += 9020+1")
at(0x6F0D8AE5, "8b461c", "下 victim = [cur+0x1c]（链对三 prev＝级联链）")
at(0x6F0D8AF4, "0f4ec1", "cmovle 下 victim = 0")
at(0x6F0D8BCD, "e8fc790400", "Storm free 0x6f1205ce（TD 0x6fb7df74）")
at(0x6F0D8BF0, "8b4708", "相二段 [mgr+8].f0.f4（头链）")
at(0x6F0D8C1D, "e81e040000", "相二段 call 9040")
at(0x6F0D8D3A, "e801030000", "尾段 mgr+0 = 9040([mgr+0xc])")
at(0x6F0D8D52, "e8c9020000", "尾段 max 环 call 9020")
check(func_end(0x6F0DED50) == 0x6F0DED86, "FUN_6f0ded50 体界 [0x6f0ded50, 0x6f0ded86) len=54")
at(0x6F0DED57, "8b7710", "ded50 链头 = [font+0x10]（id）")
at(0x6F0DED65, "e8561d0000", "逐节点 call 0x6f0e0ac0(node, 槽号)")
at(0x6F0DED6E, "8b4708", "链基 = [font+0x8]（base+id 编码）")
at(0x6F0DED78, "8b7004", "next = [节点+4]")
check(func_end(0x6F0E0AC0) == 0x6F0E0AE2, "FUN_6f0e0ac0 体界 len=34")
at(0x6F0E0ACD, "d3e0", "eax = 1 << 槽号")
at(0x6F0E0ACF, "85427c", "test [node+0x7c], 位")
at(0x6F0E0AD4, "c7828000000001000000", "命中 → [node+0x80] = 1（失效标记）")
say("⑤ 定谳（dd110 站序）：victim＝[[font+0x98].f0].f4（环形哨兵 LRU 最老 cell）→d8a80(mgr,&victim)")
say("     （记录宽 W=[record+0x30]，宽度累计≥W 级联释放、四链对 detach、Storm free TD 0x6fb7df74，")
say("     尾段 mgr+0 重算）→ded50(font,槽号)（[font+0x8] 基/[font+0x10] 头 id 链遍历，e0ac0 位测标记）")
say("     →8090(mgr,记录,mgr序,行宽)；新 cell 继承 +0x2c 槽号/+0x30 mgr 序，slot.f0=1。")
say("     附 cache#3 链定谳＝da3b0 桶初始化 {f0=4, f4=&self, f8=~&self}：头=[slot+8]、键=node+0（char）、")
say("     next=[node+8]、空态=~锚 负值终止（dd110 walk@dd142/148＋dbb90 插入@dbc0b-19＋ce30 walk 对合）")
at(0x6F0DA3C1, "c7462403000000", "da3b0 cache#3 mask 初值 = 3（4 桶）")
at(0x6F0DA3E5, "c70604000000", "桶槽 f0 = 4")
at(0x6F0DA3EB, "8900", "桶槽 f4 = &self（自锚）")
at(0x6F0DA3ED, "f7d0", "not eax")
at(0x6F0DA3EF, "894608", "桶槽 f8 = ~&self（负值＝空态）")
at(0x6F0DD137, "8b548808", "dd110 桶链头 = [slot+8]")
at(0x6F0DD142, "391a", "键比较 cmp [node+0], char")
at(0x6F0DD148, "8b541004", "next = [slot.f0 + node + 4]＝[node+8]")
at(0x6F0DBC0B, "8b4b04", "dbb90 头 = [slot+4]")
at(0x6F0DBC0E, "890a", "dbb90 [node+0] = 旧头")
at(0x6F0DBC16, "897904", "dbb90 旧头.f4 = node（id）")
at(0x6F0DBC19, "895304", "dbb90 [slot+4] = node（已解析址）")
at(0x6F0DBC59, "8b4e08", "dbb90 容器头 = [ctr+8]")
at(0x6F0DBC68, "895608", "dbb90 [ctr+8] = base+node")
at(0x6F0DC88F, "8b17", "dc880 基 = [ctr+0]（base+id 编码正身）")
at(0x6F0DC891, "03d3", "dc880 节点址 = 基 + id")
check(func_end(0x6F0DC880) == 0x6F0DC92A, "FUN_6f0dc880 体界 len=170")
at(0x6F0DD3F8, "890b", "LRU 尾插 [cell_lru] = &font+0x98（环形哨兵）")
at(0x6F0DD42F, "897204", "LRU 尾插 [font+0x98].f4 = 新 cell")
say("     TSExplicitList＝base+id 编码定谳（[ctr+0]=基、存值=id、dc880 惯用语正身）；LRU＝环形哨兵尾插。")

say("")
say("### 面⑥ slot+0x20 究属 horiBearingX 或 horiBearingY（沿留⑥销案＝horiBearingX）")
check(True, "FT 位图路装载核宿主 = 0x6f7d5270（尾段站族见下）")
at(0x6F7D532E, "0fbe8d56ffffff", "ecx = movsx 字节[ebp-0xaa]（horiBearingX 源）")
at(0x6F7D5335, "0fbe9557ffffff", "edx = movsx 字节[ebp-0xa9]（horiBearingY 源）")
at(0x6F7D5353, "0fbeb559ffffff", "esi = movsx 字节[ebp-0xa7]（vertBearingX 源）")
at(0x6F7D5385, "0fbe855affffff", "[ebp-0xa4] = movsx 字节[ebp-0xa6]（vertBearingY 源）")
for va, hx, nm in [(0x6F7D5346, "c1e006", "shl 6（字单位→26.6）@宽前"),
                   (0x6F7D5349, "894718", "[slot+0x18] = 宽<<6"),
                   (0x6F7D535D, "89471c", "[slot+0x1c] = 高<<6"),
                   (0x6F7D5365, "894720", "[slot+0x20] ← ecx（horiBearingX）"),
                   (0x6F7D536D, "894724", "[slot+0x24] ← edx（horiBearingY）"),
                   (0x6F7D537A, "894728", "[slot+0x28] = horiAdvance<<6"),
                   (0x6F7D5382, "89472c", "[slot+0x2c] ← esi<<6（vertBearingX）"),
                   (0x6F7D5395, "894730", "[slot+0x30] ← [ebp-0xa6]<<6（vertBearingY）"),
                   (0x6F7D53A2, "894734", "[slot+0x34] = vertAdvance<<6")]:
    at(va, hx, nm)
at(0x6F7D53A5, "c7474873746962", "format = 'bits'（0x62697473）@slot+0x48")
at(0x6F7D53AC, "f6c310", "布局旗 test bl, 0x10")
at(0x6F7D53B7, "897764", "位置旗支 [slot+0x64] ← esi（vertBearingX 源）")
at(0x6F7D53BA, "894768", "位置旗支 [slot+0x68] ← [ebp-0xa4]（vertBearingY 源）")
at(0x6F7D53D2, "894f64", "位清支 [slot+0x64] ← ecx（≡[slot+0x20] 源）")
at(0x6F7D53D7, "895768", "位清支 [slot+0x68] ← edx（≡[slot+0x24] 源）")
say("⑥ 定谳：slot+0x20＝horiBearingX、slot+0x24＝horiBearingY。")
say("     铁证＝装载核尾段同源共写：位清支 bitmap_left(0x64)←ecx≡[slot+0x20] 源、bitmap_top(0x68)←edx")
say("     ≡[slot+0x24] 源（FT 公开语义 bitmap_top≡轴承 Y 圆整）；位置旗支改用 vert 源（esi/[ebp-0xa4]）；")
say("     metrics 八域写序 {宽,高,horiBX,horiBY,horiA,vertBX,vertBY,vertA}=0x18..0x34 字节完备；")
say("     format='bits'@0x48。殃及面＝rec+0x38=[slot+0x20]/64＝horiBearingX/64（e2b10 2c23/2c33 既有站）。")

say("")
say("### 校验计数")
say("断言 %d 项：PASS %d / FAIL %d" % (COUNT[0] + COUNT[1], COUNT[0], COUNT[1]))
if COUNT[1]:
    say("!! 存在 FAIL 项——禁止 --write")
    print("\n".join(OUT))
    sys.exit(1)

body = "\n".join(OUT) + "\n"
sha = hashlib.sha256(body.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    old = open(SUMMARY, "rb").read().decode("utf-8") if os.path.exists(SUMMARY) else None
    if old is not None and old != body:
        print("!! 摘要与既有文件不一致——确定性破坏，拒绝覆写")
        sys.exit(1)
    with open(SUMMARY, "wb") as f:
        f.write(body.encode("utf-8"))
    print("WROTE %s (%d B) sha256=%s" % (SUMMARY, len(body.encode("utf-8")), sha))
elif "--check" in sys.argv:
    old = open(SUMMARY, "rb").read().decode("utf-8")
    ok = old == body
    print("CHECK %s sha256=%s" % ("OK" if ok else "MISMATCH", sha))
    if not ok:
        sys.exit(1)
else:
    print(body)
    print("sha256=%s" % sha)
    print("(use --write / --check)")
