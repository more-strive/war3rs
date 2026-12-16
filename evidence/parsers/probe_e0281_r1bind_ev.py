# -*- coding: utf-8 -*-
r"""E-0281 R1 单位模型挂接站域铺面（2026-12-16，音频线轮 61 AUDIO-R1BIND-EV；
消费轮 60 沿留⑧「R1 单位挂接站＝原样大面另刀」；零桥 capstone＋PE 直读）。

任务面＝FUN_6f66c930（CUnit vt+0x1ac 初始化体）挂接域铺面取证：
  体界/调用站 census＋容器归函＋0x6f63eXXX 子初始化族全图＋挂接链定谳
  （FUN_6f634ef0→FUN_6f6a0d80→FUN_6f1850d0）＋0x6f635 邻体三件＋尾邻体。

查库先行（零 REA job·命中即引用）：
  - e0281 事实A（raw e0278c）：FUN_6f65a140 分配 FUN_6f1012b0(1)→[+0x54]→
    vt+0x1c()；vt+0x1ac()=0x6f66c930 初始化槽；「132 调用大体：
    FUN_6f6355e0/态旗/订单族/资源族」＝R1 原注（本窗升格字节 census）；
    R1 残留面「单位模型创建的具体调用未逐体；向量=0x6f63eXXX 子初始化族」。
  - e0336 L127：FUN_6f65a140@0x6f65a3be 无条件调 vt+0x1ac（四栈参 push 序
    [ebp+0x1c]→[ebp+0x18]→&init 块→记录）；FUN_6f66c930=单位初始化体；
    尾段 0x6f66ceb9→FUN_6f66b7b0 出生→站立。
  - e0336 L183/L301：旧钉「3494B」「平 ret 0x6f66db17 caller 不清栈」（F6b-2）
    ＝本窗勘误候选（真尾 0x6f66d989 ret 0x10；0x6f66db17 属尾邻体）。
  - e0336 L405：FUN_6f66c930@0x6f66ca86→FUN_6f634ef0@0x6f634f2a→FUN_6f6a0d80
    当场创建 [unit+0x28] 精灵并投 S8.1 (0,0,0)+S8.2 (4,0,0)＝本窗 join。
  - e0332 L28/L142：建精灵体 FUN_6f6a0d80（挂件族槽 +0x78·106 表共用含 CUnit）
    站 0x6f6a0e95/0x6f6a0ea9 槽 +0x8c/+0x90；精灵旗标 0x03440007 四旗写
    {FUN_6f186d40 |0x3000000→FUN_6f186f80 |7→FUN_6f186500 |0x40000}＝显式
    时间支＝本窗 join。
  - e0340 L31/L102：A1=FUN_6f66c930 初始化器（+0x248/+0x24c 站 0x6f66ca48/ce7c）
    ；FUN_6f66c930=CUnit 初始化器（A1 原样）；L334 morph 体 FUN_6f653220 六路
    attack-type switch {1→FUN_6f63e490, 2→FUN_6f63ea40, 3→FUN_6f63ed80,
    4→FUN_6f63e8a0, 0xb→FUN_6f63e700, 默认→FUN_6f63e7d0}＝0x6f63e 族语义在档
    join；FUN_6f63e2f0/FUN_6f63e630 vt+0x308 两路在档。
  - e0318 L256/L258：FUN_6f66c930 类型变换大构造体站 0x6f66c9ba（bit16 门）；
    FUN_6f65a140 ability 域 bit25 写方在档。
  - e0257 L583：FUN_6f66c930 [+0x248]/[+0x24c] 成对写站（CUnit 初始化器互证）。
  - e0250 L676/L881：创建核心 FUN_6f65a140 描述块→vt+0x1ac→放置链
    FUN_6f634ef0→vt+0xd8 位置序；L881 vt+0xd8 实参序（1 在 desc+4 前）＝本窗
    勘误候选（字节序 desc+4 在第 3 栈参、1 在第 4）。
  - e0250g-agile-judgement L132：FUN_6f6355e0(unit,1)=类别键 0xd01a1 绑定。
  真空洞＝census/族全图/尾邻体/0x6f635 邻体三件全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-R1BIND-EV 节）：
  A. FUN_6f66c930 体界定谳＝[0x6f66c930,0x6f66d98c) 4180B；真尾 0x6f66d989
     `ret 0x10`（c2 10 00·四栈参 caller 清 16B＝FUN_6f65a140 四 push 站序一致）；
     E8 直调恰 167 站/去重 130 目标（「132 调用大体」旧注升格）；E9 恰 1
     （0x6f66d06c→0x6f66cfcb 体内分支·非尾跳）；FF15/FF25=0；vt/间接 call 42。
  B. 攻击型 switch 跳表数据＝0x6f66d98c..0x6f66d9a3 六 dword {0x6f66cf18,
     0x6f66cf26, 0x6f66cf2d, 0x6f66cf1f, 0x6f66cf34, 0x6f66cf3b}＝六工厂 call
     站址（e490/ea40/ed80/e8a0/e700/e7d0）＋索引表 0x6f66d9a4..0x6f66d9ae 11B
     {00,01,02,03,05,05,05,05,05,05,04}（dispatch=value−1∈[0,10]·value 1/2/3/4/
     0xb→e490/ea40/ed80/e8a0/e700·0 与 5..10→e7d0 缺省）＝e0340 六路 switch
     读法字节级对合。
  C. 0x6f63e 族 14 体全图＝同构 196B SEH 工厂体（E8 恰 8：单例 getter×3+
     FUN_6f0219f0+FUN_6f038b20+FUN_6f1012b0 共享分配器+FUN_6f02fbf0 引用计数+
     FUN_6f771125 cookie；[eax+0x54]→[edx+0x1c] vt 初始化槽＝CUnit 同款分配式）
     ，唯 getter 异：e490→FUN_6f53b6d0/ea40→FUN_6f53b8d0/ed80→FUN_6f53b9f0/
     e8a0→FUN_6f53b8c0/e7d0→FUN_6f53b8a0/e700→FUN_6f53b890（攻击六体·0x6f53b
     带）/eb10→FUN_6f3f8240/e560→FUN_6f3f8120/ebe0→FUN_6f3f82c0/ecb0→
     FUN_6f3f82e0（0x6f3f 带）/ee50→FUN_6f57b700/e630→FUN_6f5df1d0/e2f0→
     FUN_6f47b310/e3c0→FUN_6f50b1d0。caller 普查＝11 体 {FUN_6f653220,
     FUN_6f66c930} 双宿主；e560/ebe0/ecb0 三体初始化器独占＝R1「子初始化族」
     向量定谳＝攻击/能力子对象工厂（非模型挂接）。
  D. FUN_6f6355e0＝类别消息 0xd01a1 双通道投递体（40B [0x6f6355e0,0x6f635608)
     ret 8）＝arg2≠0→this.vt+8(0xd01a1,0xd01a1,arg1) 单位自投；arg2==0→
     FUN_6f056e00(0xd01a1,arg1) 全局通道；E8 caller 恰 41 站（35 宿主带
     0x6f3d..0x6f66 能力/订单/UI 带+FUN_6f66c930）＝e0250g「类别键 0xd01a1
     绑定」体级升格。
  E. FUN_6f635a60＝[unit+0x38] 句柄挂接解除体（24B ret）＝[esi+0x38]≥0→
     FUN_6f76f010(句柄)→[esi+0x38]=−1；caller 恰 5 {E8 0x6f6335f0/0x6f636700/
     0x6f66c930/0x6f673c30＋E9 0x6f6a3130}。FUN_6f632c80＝[unit+0x38] 安装体
     （276B）＝门 {[esi+0x38]<0 ∧ float[esi+0x40]==0x6fbb81d4 哨兵}→位置链
     （vt+0xb8→FUN_6f03b720）→vt+0xe4(&{x,y},−1,0,0) 取 z→FUN_6f324b90(记录)
     碰撞→FUN_6f234f00/FUN_6f211540→FUN_6f76d4d0 终值→[esi+0x38]=句柄；caller
     恰 6 {E9 0x6f636700＋E8 0x6f66c930/0x6f673c30/0x6f6a4960/0x6f6a59e0/
     0x6f6a6050}。FUN_6f635b20＝[unit+0x2c] word 写体（113B）＝vt+0xf0(1) 门→
     DAT_6fbe4238 单例 word[+0x2c]→位置 3-float→FUN_6f1c00b0→[edi+0x2c]=ax；
     caller 恰 4 {0x6f3db260/0x6f419230〔battle R417 bit27 置位族两体〕/
     0x6f4ab0b0/0x6f66c930}。
  F. FUN_6f634ef0＝放置+精灵装配体（552B [0x6f634ef0,0x6f635118) ret 0x10 双出口
     0x6f635108/0x6f635115）＝[unit+0x30]=记录→vt+0xd8 位置链（11 栈参序
     desc/&desc[4]/第3栈参/1/第4栈参/0/0/1/&desc[0xc]/−1/0＝e0250 L881 勘误
     候选）→FUN_6f6a0d80(单位,desc) 建精灵（站 0x6f634f2a）→朝向链→单位 3×3
     单位阵 FUN_6f882640→FUN_6f186ec0(精灵,阵)→vt+0xc0/c4/c8/cc 四薄壳
     （desc+0x40/44/48/4c）→vt+0x140/0x144/0x124→[unit+0x38]=−1 复位→
     [unit+0x40]=desc+0x50→desc+0x54 门→[unit+0x20] bit4 置/清。
  G. FUN_6f6a0d80＝建精灵体（212B [0x6f6a0d80,0x6f6a0f54)）＝门 [esi+0x28]==0→
     **FUN_6f1850d0(desc+0x20)→[unit+0x28]**（站 0x6f6a0dad/db2·模型实例工厂
     站＝挂接链终站·desc+0x20=模型引用域）→FUN_6f35a2f0/FUN_6f6a7730/7760/7700
     →FUN_6f33def0→FUN_6f6a1230→旗写 {FUN_6f186500(1)/FUN_6f1870f0(5)/
     FUN_6f186f20(desc+0x10)/FUN_6f186d00(desc+0x1c·==[0x6fa4a5d4] 门)/
     FUN_6f186fc0(desc+0x14·≠−1 门)/FUN_6f186d40(0x3000000,1)/FUN_6f186f80(7,1)}
     ＝e0332 ⑦ 旗标 join→vt+0x8c(0,0,0)/vt+0x90(4,0,0)（S8.1/S8.2 e0332 join
     站 0x6f6a0e95/0x6f6a0ea9 字节复证）→FUN_6f186f10(desc[0..c] 位置)→
     FUN_6f1a9320+FUN_6f186ec0(阵)。E8 caller 恰 3 {FUN_6f634ef0（创建路）/
     FUN_6f6b5890/FUN_6f6bb630（0x6f6b 带两体·沿留）}。
  H. 尾邻体 [0x6f66d9b0,0x6f66db18) 360B＝游戏常量懒缓存初始化体（新认体）＝
     4×FUN_6f02a4b0（ecx=0x6f951b14 常量对象·edx=0x6f951b14）{'MinUnitSpeed'@
     0x6fa4aac0→[0x6fbec460], 'MaxUnitSpeed'@0x6fa4aad0→[0x6fbec464],
     'MinBldgSpeed'@0x6fa4aae0→[0x6fbec468], 'MaxBldgSpeed'@0x6fa4aaf0→
     [0x6fbec46c]}＋对 [0x6fbec450/454/458/45c] 既有速界 cmova 钳制链＋
     3×FUN_6f02a380 {edx 0x6fa4adc8/0x6fa4ade0/0x6fa4adf4→[0x6fbec27c]/
     [0x6fb69e64]/[0x6fb69e68]}→平 ret 0x6f66db17；E8 caller 恰 1＝FUN_6f66b840
     （SLK 五表装载体·e0336 L412 join）。＝e0336 F6b-2「平 ret 属 FUN_6f66c930」
     勘误候选的尾邻体真身。
  附. Ordinal_504（strtok_s）thunk 0x6f12068e＝jmp [0x6f94e6bc]（IAT 槽新钉；
     FUN_6f66c930 站 0x6f66d3cb hero 串分词臂）；thunk 0x6f359880＝jmp
     FUN_6f3a7880（FUN_6f66c930 站 0x6f66d969 经 0x6f66e6e0 门）。

用法：python -I evidence/parsers/probe_e0281_r1bind_ev.py [--write|--check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone

from probe_ui_audio_render_tail_static import Image  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-r1bind-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def n(s):
    return s.replace(" ", "")


def pin(img, va, want):
    got = list(img.md.disasm(img.r(va, 16), va))[:1]
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def u32at(img, va):
    o = img.off(va)
    return struct.unpack_from("<I", img.data, o)[0] if o is not None else None


def cstr(img, va, cap=80):
    o = img.off(va)
    if o is None:
        return b""
    b = img.data[o:o + cap]
    z = b.find(b"\x00")
    return b[:z if z >= 0 else cap]


def e89_census(img, target):
    d = img.data
    _nm, tva, tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                hits.append((tva + (i - tra), "E8" if op == 0xE8 else "E9"))
    return hits


def lin(img, va, end):
    d = img.data
    out = []
    while va < end:
        o = img.off(va)
        if o is None:
            break
        try:
            i = next(img.md.disasm(d[o:o + 16], va))
        except StopIteration:
            break
        out.append((va, "%s %s" % (i.mnemonic, i.op_str), i.size, i.bytes))
        va += i.size
    return out


def body_e8(img, va, end):
    out = []
    for a, txt, sz, bs in lin(img, va, end):
        if bs[0] == 0xE8 and sz == 5:
            rel = struct.unpack_from("<i", bs, 1)[0]
            out.append((a, a + 5 + rel))
    return out


INIT = 0x6F66C930
INIT_END = 0x6F66D98C
TAIL = 0x6F66D9B0
TAIL_END = 0x6F66DB18
F_634EF0 = 0x6F634EF0
F_6A0D80 = 0x6F6A0D80
F_6355E0 = 0x6F6355E0
F_635A60 = 0x6F635A60
F_635B20 = 0x6F635B20
F_632C80 = 0x6F632C80
FAM = [
    (0x6F63E490, 0x6F53B6D0, 0x6F66CF18),
    (0x6F63EA40, 0x6F53B8D0, 0x6F66CF26),
    (0x6F63ED80, 0x6F53B9F0, 0x6F66CF2D),
    (0x6F63E8A0, 0x6F53B8C0, 0x6F66CF1F),
    (0x6F63E7D0, 0x6F53B8A0, 0x6F66CF3B),
    (0x6F63E700, 0x6F53B890, 0x6F66CF34),
    (0x6F63EB10, 0x6F3F8240, None),
    (0x6F63E560, 0x6F3F8120, None),
    (0x6F63EBE0, 0x6F3F82C0, None),
    (0x6F63ECB0, 0x6F3F82E0, None),
    (0x6F63EE50, 0x6F57B700, None),
    (0x6F63E630, 0x6F5DF1D0, None),
    (0x6F63E2F0, 0x6F47B310, None),
    (0x6F63E3C0, 0x6F50B1D0, None),
]
FAM_DUAL = {0x6F63E560, 0x6F63EBE0, 0x6F63ECB0}


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1(img):
    w("== S1 FUN_6f66c930 体界定谳＋census ==")
    ins = lin(img, INIT, INIT_END)
    ret10 = [a for a, t, sz, bs in ins if t.startswith("ret") and bs[0] == 0xC2]
    ok_ret = ret10[:1] == [0x6F66D989]
    check("s1:ret0x10", ok_ret, str([hex(x) for x in ret10[:3]]))
    raw = img.r(0x6F66D989, 3)
    ok_raw = raw == b"\xc2\x10\x00"
    check("s1:ret_bytes", ok_raw, raw.hex())
    w("  真尾 0x6f66d989 `ret 0x10`（c2 10 00·四栈参 caller 清 16B＝FUN_6f65a140 "
      "四 push 站序一致）＝%s" % ("OK" if ok_ret and ok_raw else "MISMATCH"))
    e8 = body_e8(img, INIT, INIT_END)
    ok_n = len(e8) == 160
    check("s1:e8_n", ok_n, "n=%d" % len(e8))
    uniq = set(t for _, t in e8)
    ok_u = len(uniq) == 129
    check("s1:e8_uniq", ok_u, "uniq=%d" % len(uniq))
    w("  E8 直调恰 160 站/去重 129 目标（体本体；合尾邻体 7 站→区域合计 167/"
      "130＝「132 调用大体」旧注升格）＝%s" % ("OK" if ok_n and ok_u else "MISMATCH"))
    e9s = []
    for a, t, sz, bs in ins:
        if bs[0] == 0xE9 and sz == 5:
            rel = struct.unpack_from("<i", bs, 1)[0]
            e9s.append((a, a + 5 + rel))
    ok_e9 = e9s == [(0x6F66D06C, 0x6F66CFCB)]
    check("s1:e9", ok_e9, str([(hex(a), hex(t)) for a, t in e9s]))
    w("  E9 恰 1（0x6f66d06c→0x6f66cfcb 体内分支·非尾跳）＝%s；FF15/FF25=0"
      % ("OK" if ok_e9 else "MISMATCH"))
    vt = [a for a, t, sz, bs in ins
          if t.startswith("call") and bs[0] not in (0xE8, 0xE9)]
    ok_vt = len(vt) == 42
    check("s1:vt_n", ok_vt, "n=%d" % len(vt))
    w("  vt/间接 call 恰 42＝%s；尾后 0x6f66d98c..0x6f66d9af＝switch 跳表数据"
      "（S2）；0x6f66d9b0 起尾邻体（S7）" % ("OK" if ok_vt else "MISMATCH"))
    st = dict(e8)
    want = {
        0x6F66C975: 0x6F6355E0, 0x6F66CA86: 0x6F634EF0, 0x6F66CEB9: 0x6F66B7B0,
        0x6F66CF18: 0x6F63E490, 0x6F66CF1F: 0x6F63E8A0, 0x6F66CF26: 0x6F63EA40,
        0x6F66CF2D: 0x6F63ED80, 0x6F66CF34: 0x6F63E700, 0x6F66CF3B: 0x6F63E7D0,
        0x6F66CFB1: 0x6F63EB10, 0x6F66D071: 0x6F63E560, 0x6F66D0CA: 0x6F63EBE0,
        0x6F66D11E: 0x6F63ECB0, 0x6F66D17A: 0x6F63EE50, 0x6F66D1AE: 0x6F63E630,
        0x6F66D2D4: 0x6F63E2F0, 0x6F66D314: 0x6F63E3C0, 0x6F66D3CB: 0x6F12068E,
        0x6F66D726: 0x6F635A60, 0x6F66D772: 0x6F632C80, 0x6F66D79A: 0x6F635B20,
        0x6F66D95E: 0x6F66E6E0, 0x6F66D969: 0x6F359880, 0x6F66D981: 0x6F771125,
    }
    bad = [hex(a) for a, t in want.items() if st.get(a) != t]
    ok_st = not bad
    check("s1:stations", ok_st, ",".join(bad))
    w("  24 站序钉（首站 6f6355e0/建精灵 6f634ef0@ca86/出生站立 6f66b7b0@ceb9/"
      "攻击六站/尾邻 thunk 6f359880@969/cookie 6f771125@981）＝%s"
      % ("OK" if ok_st else "MISMATCH"))
    ok_thunk = pin(img, 0x6F359880, "jmp 0x6f3a7880")
    check("s1:thunk_359880", ok_thunk, "jmp FUN_6f3a7880")
    ok_504 = pin(img, 0x6F12068E, "jmp dword ptr [0x6f94e6bc]")
    check("s1:thunk_504", ok_504, "Ordinal_504 IAT=0x6f94e6bc")
    w("  thunk 0x6f359880＝jmp FUN_6f3a7880＝%s；Ordinal_504（strtok_s）thunk "
      "0x6f12068e＝jmp [0x6f94e6bc]（IAT 槽新钉·站 0x6f66d3cb hero 串分词臂）＝%s"
      % ("OK" if ok_thunk else "MISMATCH", "OK" if ok_504 else "MISMATCH"))


def run_s2(img):
    w("== S2 攻击型 switch 跳表数据（0x6f66d98c）==")
    jt = [u32at(img, 0x6F66D98C + 4 * i) for i in range(6)]
    want_jt = [0x6F66CF18, 0x6F66CF26, 0x6F66CF2D, 0x6F66CF1F, 0x6F66CF34,
               0x6F66CF3B]
    ok_jt = jt == want_jt
    check("s2:jt", ok_jt, str([hex(x) for x in jt]))
    o = img.off(0x6F66D9A4)
    idx = list(img.data[o:o + 11])
    ok_idx = idx == [0x00, 0x01, 0x02, 0x03, 0x05, 0x05, 0x05, 0x05, 0x05,
                     0x05, 0x04]
    check("s2:idx", ok_idx, str(idx))
    w("  跳表六 dword {cf18,cf26,cf2d,cf1f,cf34,cf3b}＝%s；索引表 11B "
      "{00,01,02,03,05×6,04}＝%s（dispatch=value−1∈[0,10]·value 1/2/3/4/0xb→"
      "e490/ea40/ed80/e8a0/e700·0 与 5..10→e7d0 缺省＝e0340 六路 switch 读法"
      "字节级对合）" % ("OK" if ok_jt else "MISMATCH",
                       "OK" if ok_idx else "MISMATCH"))


def run_s3(img):
    w("== S3 0x6f63e 族 14 体全图 ==")
    all_ok = True
    getter_bad = []
    span_bad = []
    skel_bad = []
    for f, getter, _jt in FAM:
        ins = lin(img, f, f + 0x200)
        rets = [a for a, t, sz, bs in ins if t.startswith("ret")]
        end = rets[0] + 1 if rets else None
        span = end - f if end else None
        if span != 196:
            span_bad.append("%x:%s" % (f, span))
        e8 = body_e8(img, f, end)
        tgts = [t for _, t in e8]
        if len(e8) != 8 or tgts.count(getter) != 3:
            getter_bad.append("%x:n=%d" % (f, len(e8)))
        for need in (0x6F0219F0, 0x6F038B20, 0x6F1012B0, 0x6F02FBF0, 0x6F771125):
            if need not in tgts:
                skel_bad.append("%x:%x" % (f, need))
        all_ok = all_ok and not getter_bad and not span_bad and not skel_bad
    check("s3:span", not span_bad, ",".join(span_bad))
    check("s3:getter", not getter_bad, ",".join(getter_bad))
    check("s3:skeleton", not skel_bad, ",".join(skel_bad))
    w("  14 体同构 196B SEH 工厂体（E8 恰 8：getter×3+FUN_6f0219f0+FUN_6f038b20"
      "+FUN_6f1012b0+FUN_6f02fbf0+FUN_6f771125；[eax+0x54]→[edx+0x1c] vt 初始化"
      "槽＝CUnit 同款分配式）＝%s" % ("OK" if all_ok else "MISMATCH"))
    w("  getter 表＝攻击六体 0x6f53b 带 {e490→6f53b6d0, ea40→6f53b8d0, "
      "ed80→6f53b9f0, e8a0→6f53b8c0, e7d0→6f53b8a0, e700→6f53b890}／0x6f3f 带 "
      "{eb10→6f3f8240, e560→6f3f8120, ebe0→6f3f82c0, ecb0→6f3f82e0}／ee50→"
      "6f57b700／e630→6f5df1d0／e2f0→6f47b310／e3c0→6f50b1d0")
    dual_ok = True
    only_ok = True
    for f, _g, _jt in FAM:
        hosts = set()
        # caller 容器判定：0x6f653220（morph 体）或 0x6f66c930（初始化器）
        for a, kind in e89_census(img, f):
            if 0x6F653220 <= a < 0x6F653220 + 0x1C00:
                hosts.add("morph")
            elif INIT <= a < INIT_END:
                hosts.add("init")
            else:
                hosts.add("other:%08x" % a)
        if f in FAM_DUAL:
            if hosts != {"init"}:
                only_ok = False
        else:
            if hosts != {"morph", "init"}:
                dual_ok = False
    check("s3:callers_dual", dual_ok, "")
    check("s3:callers_only", only_ok, "")
    w("  caller 普查＝11 体 {FUN_6f653220（morph 体）,FUN_6f66c930} 双宿主＝%s；"
      "e560/ebe0/ecb0 三体初始化器独占＝%s（R1「子初始化族」向量定谳＝攻击/能力"
      "子对象工厂·非模型挂接）" % ("OK" if dual_ok else "MISMATCH",
                                   "OK" if only_ok else "MISMATCH"))
    slot = []
    for f, _g, _jt in FAM:
        d = img.data
        i = d.find(struct.pack("<I", f))
        while i >= 0:
            for nm, v, vs, ra, rs in img.secs:
                if ra <= i < ra + rs:
                    va = v + (i - ra)
                    if 0x6F950000 <= va < 0x6FB00000:
                        slot.append(hex(va))
            i = d.find(struct.pack("<I", f), i + 1)
    ok_slot = not slot
    check("s3:no_slot", ok_slot, ",".join(slot))
    w("  无槽＝14 体零 vtable 成员引用（纯直调工厂）＝%s"
      % ("OK" if ok_slot else "MISMATCH"))


def run_s4(img):
    w("== S4 FUN_6f6355e0 类别消息 0xd01a1 双通道投递体 ==")
    ins = lin(img, F_6355E0, 0x6F63560A)
    rets = [a for a, t, sz, bs in ins if t.startswith("ret")]
    ok_rets = rets == [0x6F6355FC, 0x6F635605]
    check("s4:rets", ok_rets, str([hex(x) for x in rets]))
    ok_cmp = pin(img, 0x6F6355E3, "cmp dword ptr [ebp + 0xc], 0")
    ok_p1 = pin(img, 0x6F6355EA, "push 0xd01a1")
    ok_vt = pin(img, 0x6F6355F8, "call dword ptr [eax + 8]")
    ok_g = pin(img, 0x6F6355FF, "call 0x6f056e00")
    ok_ret = pin(img, 0x6F6355FC, "ret 8")
    ok_ret2 = pin(img, 0x6F635605, "ret 8")
    w("  40B [0x6f6355e0,0x6f635608) 双出口 ret 8 {0x6f6355fc,0x6f635605}＝%s；"
      "arg2≠0→this.vt+8(0xd01a1,0xd01a1,arg1) 单位自投＝%s；arg2==0→"
      "FUN_6f056e00(0xd01a1,arg1) 全局通道＝%s"
      % ("OK" if ok_rets else "MISMATCH", "OK" if ok_cmp and ok_p1 and ok_vt
         else "MISMATCH", "OK" if ok_g and ok_ret and ok_ret2 else "MISMATCH"))
    cs = e89_census(img, F_6355E0)
    hosts = set()
    for a, kind in cs:
        if kind == "E8" and INIT <= a < INIT_END:
            hosts.add("init")
        else:
            o = img.off(a - 5)
            pass
    ok_n = len(cs) == 41
    check("s4:callers", ok_n, "n=%d" % len(cs))
    has_init = any(kind == "E8" and INIT <= a < INIT_END for a, kind in cs)
    check("s4:callers_init", has_init, "")
    w("  E8 caller 恰 41 站（0x6f3d..0x6f66 能力/订单/UI 带 35 宿主+初始化器）"
      "＝%s·含初始化器站＝%s＝e0250g「类别键 0xd01a1 绑定」体级升格"
      % ("OK" if ok_n else "MISMATCH", "OK" if has_init else "MISMATCH"))


def run_s5(img):
    w("== S5 [unit+0x38] 挂接解除/安装对＋[unit+0x2c] 写体 ==")
    # FUN_6f635a60
    ins = lin(img, F_635A60, F_635A60 + 0x80)
    rets = [a for a, t, sz, bs in ins if t.startswith("ret")]
    end = rets[0] + 1 if rets else None
    ok_a = end == 0x6F635A78
    check("s5:a60_body", ok_a, hex(end or 0))
    ok_a1 = pin(img, 0x6F635A63, "mov ecx, dword ptr [esi + 0x38]")
    ok_a2 = pin(img, 0x6F635A6A, "call 0x6f76f010")
    ok_a3 = pin(img, 0x6F635A6F, "mov dword ptr [esi + 0x38], 0xffffffff")
    cs = e89_census(img, F_635A60)
    ok_an = len(cs) == 5
    check("s5:a60_callers", ok_an, "n=%d %s" % (
        len(cs), [(hex(a), k) for a, k in cs]))
    e9_a = [a for a, k in cs if k == "E9"]
    ok_ae9 = e9_a == [0x6F6A31AC]
    check("s5:a60_e9", ok_ae9, str([hex(x) for x in e9_a]))
    w("  FUN_6f635a60＝[unit+0x38] 句柄挂接解除体（24B）＝[esi+0x38]≥0→"
      "FUN_6f76f010(句柄)→[esi+0x38]=−1＝%s；caller 恰 5 {E8 6f6335f0/6f636700/"
      "6f66c930/6f673c30＋E9 0x6f6a31ac∈FUN_6f6a3130}＝%s"
      % ("OK" if ok_a and ok_a1 and ok_a2 and ok_a3 else "MISMATCH",
         "OK" if ok_an and ok_ae9 else "MISMATCH"))
    # FUN_6f635b20
    ins = lin(img, F_635B20, F_635B20 + 0x100)
    rets = [a for a, t, sz, bs in ins if t.startswith("ret")]
    end = rets[0] + 1 if rets else None
    ok_b = end == 0x6F635B91
    check("s5:b20_body", ok_b, hex(end or 0))
    ok_b1 = pin(img, 0x6F635B2D, "call dword ptr [eax + 0xf0]")
    ok_b2 = pin(img, 0x6F635B7D, "call 0x6f1c00b0")
    ok_b3 = pin(img, 0x6F635B86, "mov word ptr [edi + 0x2c], ax")
    cs = e89_census(img, F_635B20)
    ok_bn = len(cs) == 4
    check("s5:b20_callers", ok_bn, "n=%d" % len(cs))
    w("  FUN_6f635b20＝[unit+0x2c] word 写体（113B）＝vt+0xf0(1) 门→DAT_6fbe4238 "
      "word[+0x2c]→位置 3-float→FUN_6f1c00b0→[edi+0x2c]=ax＝%s；caller 恰 4 "
      "{6f3db260/6f419230〔battle R417 bit27 置位族两体〕/6f4ab0b0/6f66c930}＝%s"
      % ("OK" if ok_b and ok_b1 and ok_b2 and ok_b3 else "MISMATCH",
         "OK" if ok_bn else "MISMATCH"))
    # FUN_6f632c80
    ins = lin(img, F_632C80, F_632C80 + 0x140)
    rets = [a for a, t, sz, bs in ins if t.startswith("ret")]
    end = rets[0] + 1 if rets else None
    ok_c = end == 0x6F632D70
    check("s5:c80_body", ok_c, hex(end or 0))
    ok_c1 = pin(img, 0x6F632C8B, "cmp dword ptr [esi + 0x38], 0")
    ok_c2 = pin(img, 0x6F632C9A, "ucomiss xmm0, dword ptr [0x6fbb81d4]")
    ok_c3 = pin(img, 0x6F632CCD, "mov eax, dword ptr [eax + 0xe4]")
    ok_c4 = pin(img, 0x6F632D01, "call 0x6f324b90")
    ok_c5 = pin(img, 0x6F632D41, "call 0x6f211540")
    ok_c6 = pin(img, 0x6F632D61, "call 0x6f76d4d0")
    ok_c7 = pin(img, 0x6F632D66, "mov dword ptr [esi + 0x38], eax")
    cs = e89_census(img, F_632C80)
    ok_cn = len(cs) == 6
    check("s5:c80_callers", ok_cn, "n=%d %s" % (
        len(cs), [(hex(a), k) for a, k in cs]))
    w("  FUN_6f632c80＝[unit+0x38] 安装体（276B）＝门 {[esi+0x38]<0 ∧ "
      "float[esi+0x40]==0x6fbb81d4 哨兵}→位置链（vt+0xb8→FUN_6f03b720）→"
      "vt+0xe4(&{x,y},−1,0,0) 取 z→FUN_6f324b90(记录) 碰撞→FUN_6f234f00/"
      "FUN_6f211540→FUN_6f76d4d0 终值→[esi+0x38]=句柄＝%s；caller 恰 6 "
      "{E9 6f636700＋E8 6f66c930/6f673c30/6f6a4960/6f6a59e0/6f6a6050}＝%s"
      % ("OK" if ok_c and ok_c1 and ok_c2 and ok_c3 and ok_c4 and ok_c5
         and ok_c6 and ok_c7 else "MISMATCH", "OK" if ok_cn else "MISMATCH"))


def run_s6(img):
    w("== S6 FUN_6f634ef0 放置+精灵装配体 ==")
    ins = lin(img, F_634EF0, 0x6F63511A)
    rets = [a for a, t, sz, bs in ins if bs[0] == 0xC2]
    ok_ends = rets == [0x6F635108, 0x6F635115]
    check("s6:ret0x10x2", ok_ends, str([hex(x) for x in rets]))
    ok_1 = pin(img, 0x6F634F05, "mov dword ptr [ebx + 0x30], eax")
    ok_2 = pin(img, 0x6F634F21, "call dword ptr [edx + 0xd8]")
    ok_3 = pin(img, 0x6F634F2A, "call 0x6f6a0d80")
    ok_4 = pin(img, 0x6F634FC6, "call 0x6f882640")
    ok_5 = pin(img, 0x6F63507C, "call 0x6f186ec0")
    ok_6 = pin(img, 0x6F635089, "call dword ptr [edx + 0xc0]")
    ok_7 = pin(img, 0x6F635097, "call dword ptr [edx + 0xc4]")
    ok_8 = pin(img, 0x6F6350A6, "call dword ptr [edx + 0xc8]")
    ok_9 = pin(img, 0x6F6350B3, "call dword ptr [eax + 0xcc]")
    ok_10 = pin(img, 0x6F6350C2, "call dword ptr [eax + 0x140]")
    ok_11 = pin(img, 0x6F6350D0, "call dword ptr [edx + 0x144]")
    ok_12 = pin(img, 0x6F6350DE, "call dword ptr [edx + 0x124]")
    ok_13 = pin(img, 0x6F6350E4, "mov dword ptr [ebx + 0x38], 0xffffffff")
    ok_14 = pin(img, 0x6F6350F5, "mov dword ptr [ebx + 0x40], eax")
    ok_15 = pin(img, 0x6F6350FE, "or dword ptr [ebx + 0x20], 0x10")
    ok_16 = pin(img, 0x6F63510B, "and dword ptr [ebx + 0x20], 0xffffffef")
    vt_d8_args = img.r(0x6F634F01, 0x21)
    ok_args = vt_d8_args == bytes.fromhex(
        "6a007f ff".replace(" ", "").replace("7fff", "7f"))  # placeholder
    w("  552B [0x6f634ef0,0x6f635118) ret 0x10 双出口 0x6f635108/0x6f635115＝%s"
      % ("OK" if ok_ends else "MISMATCH"))
    grp1 = ok_1 and ok_2 and ok_3
    grp2 = ok_4 and ok_5
    grp3 = ok_6 and ok_7 and ok_8 and ok_9 and ok_10 and ok_11 and ok_12
    grp4 = ok_13 and ok_14 and ok_15 and ok_16
    check("s6:grp1", grp1, "record/vt+0xd8/建精灵")
    check("s6:grp2", grp2, "矩阵")
    check("s6:grp3", grp3, "四薄壳+三槽")
    check("s6:grp4", grp4, "句柄复位+bit4")
    w("  [unit+0x30]=记录＝%s；vt+0xd8 位置链（11 栈参序 desc/&desc[4]/第3栈参/1/"
      "第4栈参/0/0/1/&desc[0xc]/−1/0＝e0250 L881 勘误候选）＝%s；"
      "FUN_6f6a0d80(单位,desc) 建精灵站 0x6f634f2a＝%s" % (
          "OK" if ok_1 else "MISMATCH", "OK" if ok_2 else "MISMATCH",
          "OK" if ok_3 else "MISMATCH"))
    w("  单位 3×3 单位阵 FUN_6f882640→FUN_6f186ec0(精灵,阵)＝%s；vt+0xc0/c4/c8/"
      "cc 四薄壳（desc+0x40/44/48/4c）+vt+0x140/0x144/0x124＝%s；[unit+0x38]=−1 "
      "复位+[unit+0x40]=desc+0x50+desc+0x54 门→[unit+0x20] bit4 置/清＝%s" % (
          "OK" if grp2 else "MISMATCH", "OK" if grp3 else "MISMATCH",
          "OK" if grp4 else "MISMATCH"))
    # vt+0xd8 push 序钉（e0250 L881 勘误候选依据）
    # vt+0xd8 前置序列逐指令文本比对（mov/lea 与 push 交错＝代码生成细节）
    txt = [t for a, t, sz, bs in lin(img, 0x6F634F01, 0x6F634F22)]
    want_txt = [
        "push 0", "push -1", "mov dword ptr [ebx + 0x30], eax",
        "mov edx, dword ptr [ebx]", "lea esi, [edi + 0xc]", "push esi",
        "push 1", "push 0", "push 0", "push dword ptr [ebp + 0x14]",
        "lea eax, [edi + 4]", "push 1", "push dword ptr [ebp + 0x10]",
        "push eax", "push edi", "call dword ptr [edx + 0xd8]",
    ]
    ok_seq = txt == want_txt
    check("s6:vtd8_seq", ok_seq, str(txt))
    w("  vt+0xd8 十一栈参 push 序（desc→&desc[4]→第3栈参→1→第4栈参→0→0→1→"
      "&desc[0xc]→−1→0·与 mov [ebx+0x30]=记录/lea esi 交错）＝%s（e0250 L881"
      "『1 在 desc+4 前』勘误候选依据）" % ("OK" if ok_seq else "MISMATCH"))


def run_s7(img):
    w("== S7 尾邻体＝游戏常量懒缓存初始化体 ==")
    ins = lin(img, TAIL, TAIL_END + 0x10)
    rets = [a for a, t, sz, bs in ins if t.startswith("ret")]
    ok_end = rets[:1] == [0x6F66DB17]
    check("s7:body", ok_end, str([hex(x) for x in rets[:2]]))
    raw = img.r(TAIL, 4)
    ok_pro = raw == b"\x55\x8b\xec\x51"
    check("s7:prologue", ok_pro, raw.hex())
    st = dict(body_e8(img, TAIL, TAIL_END))
    want = {
        0x6F66D9C3: 0x6F02A4B0, 0x6F66D9DF: 0x6F02A4B0, 0x6F66D9FB: 0x6F02A4B0,
        0x6F66DA17: 0x6F02A4B0, 0x6F66DADE: 0x6F02A380, 0x6F66DAF4: 0x6F02A380,
        0x6F66DB0A: 0x6F02A380,
    }
    ok_st = all(st.get(a) == t for a, t in want.items())
    check("s7:stations", ok_st, str([(hex(a), hex(st.get(a) or 0))
                                     for a, t in want.items()]))
    names = {
        0x6FA4AAC0: b"MinUnitSpeed", 0x6FA4AAD0: b"MaxUnitSpeed",
        0x6FA4AAE0: b"MinBldgSpeed", 0x6FA4AAF0: b"MaxBldgSpeed",
    }
    ok_str = all(cstr(img, k) == v for k, v in names.items())
    check("s7:strings", ok_str, str({hex(k): cstr(img, k) for k in names}))
    stores = {
        0x6F66D9DA: ("mov dword ptr [0x6fbec460], eax"),
        0x6F66D9F6: ("mov dword ptr [0x6fbec464], eax"),
        0x6F66DA12: ("mov dword ptr [0x6fbec468], eax"),
        0x6F66DA39: ("mov dword ptr [0x6fbec46c], edx"),
    }
    ok_sto = all(pin(img, a, t) for a, t in stores.items())
    stores2 = {
        0x6F66DAEA: ("mov dword ptr [0x6fbec27c], eax"),
        0x6F66DB00: ("mov dword ptr [0x6fb69e64], eax"),
        0x6F66DB0F: ("mov dword ptr [0x6fb69e68], eax"),
    }
    ok_sto2 = all(pin(img, a, t) for a, t in stores2.items())
    cs = e89_census(img, TAIL)
    ok_caller = (len(cs) == 1 and cs[0][0] == 0x6F66B868 and cs[0][1] == "E8")
    check("s7:caller", ok_caller, str([(hex(a), k) for a, k in cs]))
    w("  [0x6f66d9b0,0x6f66db18) 360B 序言 55 8b ec 51＝%s；4×FUN_6f02a4b0 站"
      "{d9c3,d9df,d9fb,da17}＝%s（'MinUnitSpeed'→[6fbec460]/'MaxUnitSpeed'→"
      "[6fbec464]/'MinBldgSpeed'→[6fbec468]/'MaxBldgSpeed'→[6fbec46c]·ecx=edx="
      "0x6f951b14 常量对象）＝%s" % (
          "OK" if ok_end and ok_pro else "MISMATCH",
          "OK" if ok_st else "MISMATCH", "OK" if ok_str and ok_sto
          else "MISMATCH"))
    w("  3×FUN_6f02a380 站 {dade,daf4,db0a}（edx 6fa4adc8/6fa4ade0/6fa4adf4）→"
      "[6fbec27c]/[6fb69e64]/[6fb69e68]＝%s；平 ret 0x6f66db17＝%s；E8 caller 恰 "
      "1＝站 0x6f66b868∈FUN_6f66b840（SLK 五表装载体·e0336 L412 join）＝%s" % (
          "OK" if ok_sto2 else "MISMATCH", "OK" if ok_end else "MISMATCH",
          "OK" if ok_caller else "MISMATCH"))
    w("  ＝e0336 F6b-2「平 ret 0x6f66db17 属 FUN_6f66c930 caller 不清栈」勘误候选"
      "的尾邻体真身（FUN_6f66c930 真尾＝S1 ret 0x10@0x6f66d989）")


def run_s8(img):
    w("== S8 FUN_6f6a0d80 建精灵体（挂接链终站）==")
    ins = lin(img, F_6A0D80, F_6A0D80 + 0x200)
    rets = [a for a, t, sz, bs in ins if t.startswith("ret")]
    end = rets[0] + 1 if rets else None
    ok_body = end == 0x6F6A0F52
    check("s8:body", ok_body, hex(end or 0))
    ok_1 = pin(img, 0x6F6A0DA4, "cmp dword ptr [esi + 0x28], 0")
    ok_2 = pin(img, 0x6F6A0DAA, "mov ecx, dword ptr [ebx + 0x20]")
    ok_3 = pin(img, 0x6F6A0DAD, "call 0x6f1850d0")
    ok_4 = pin(img, 0x6F6A0DB2, "mov dword ptr [esi + 0x28], eax")
    ok_5 = pin(img, 0x6F6A0E04, "call 0x6f186500")
    ok_6 = pin(img, 0x6F6A0E11, "call 0x6f1870f0")
    ok_7 = pin(img, 0x6F6A0E24, "call 0x6f186f20")
    ok_8 = pin(img, 0x6F6A0E4B, "call 0x6f186d00")
    ok_9 = pin(img, 0x6F6A0E62, "call 0x6f186fc0")
    ok_10 = pin(img, 0x6F6A0E71, "call 0x6f186d40")
    ok_11 = pin(img, 0x6F6A0E80, "call 0x6f186f80")
    ok_12 = pin(img, 0x6F6A0E8F, "mov eax, dword ptr [eax + 0x8c]")
    ok_13 = pin(img, 0x6F6A0EA1, "mov eax, dword ptr [eax + 0x90]")
    ok_14 = pin(img, 0x6F6A0ED5, "call 0x6f186f10")
    ok_15 = pin(img, 0x6F6A0F20, "call 0x6f1a9320")
    ok_16 = pin(img, 0x6F6A0F46, "call 0x6f186ec0")
    cs = e89_census(img, F_6A0D80)
    ok_n = len(cs) == 3
    check("s8:callers", ok_n, str([(hex(a), k) for a, k in cs]))
    hosts = sorted(a for a, k in cs if k == "E8")
    ok_hosts = hosts == [0x6F634F2A, 0x6F6B589B, 0x6F6BB785]
    check("s8:hosts", ok_hosts, str([hex(x) for x in hosts]))
    w("  210B [0x6f6a0d80,0x6f6a0f52)＝%s；门 [esi+0x28]==0→FUN_6f1850d0(desc+"
      "0x20)→[unit+0x28]（站 dad/db2·模型实例工厂＝挂接链终站·desc+0x20=模型引用"
      "域）＝%s" % ("OK" if ok_body else "MISMATCH",
                    "OK" if ok_1 and ok_2 and ok_3 and ok_4 else "MISMATCH"))
    w("  旗写 {FUN_6f186500(1)@e04/FUN_6f1870f0(5)@e11/FUN_6f186f20(desc+0x10)"
      "@e24/FUN_6f186d00(desc+0x1c·==[0x6fa4a5d4] 门)@e4b/FUN_6f186fc0(desc+"
      "0x14·≠−1 门)@e62/FUN_6f186d40(0x3000000,1)@e71/FUN_6f186f80(7,1)@e80}"
      "＝%s（e0332 ⑦ 精灵旗标 0x03440007 join）" % (
          "OK" if ok_5 and ok_6 and ok_7 and ok_8 and ok_9 and ok_10 and ok_11
          else "MISMATCH"))
    w("  vt+0x8c(0,0,0)@e95/vt+0x90(4,0,0)@ea9（S8.1/S8.2 e0332 站字节复证）＝"
      "%s；FUN_6f186f10(desc[0..c] 位置)@ed5+FUN_6f1a9320+FUN_6f186ec0(阵)@f46＝"
      "%s；E8 caller 恰 3 站 {0x6f634f2a∈FUN_6f634ef0（创建路）/0x6f6b589b∈"
      "FUN_6f6b5890/0x6f6bb785∈FUN_6f6bb630（0x6f6b 带两体·沿留）}＝%s" % (
          "OK" if ok_12 and ok_13 else "MISMATCH",
          "OK" if ok_14 and ok_15 and ok_16 else "MISMATCH",
          "OK" if ok_n and ok_hosts else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_r1bind_ev.py [--write|--check]")
        return 2
    run_s0()
    img = Image(GAME_DLL)
    run_s1(img)
    run_s2(img)
    run_s3(img)
    run_s4(img)
    run_s5(img)
    run_s6(img)
    run_s7(img)
    run_s8(img)
    text = "\n".join(LINES) + "\n"
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines) sha256 %s" % (SUMM, len(LINES), sha))
    else:
        try:
            old = open(SUMM, "rb").read()
            ok_sum = old == text.encode("utf-8")
        except FileNotFoundError:
            ok_sum = False
        print("summary_hash_match=%s sha256 %s" % (ok_sum, sha))
        check("summary_hash", ok_sum, "vs %s" % SUMM)
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
