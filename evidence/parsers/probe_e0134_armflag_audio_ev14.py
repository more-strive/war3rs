# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV14：SPL/FPT 臂支旗 [ebp-0x44] 行级触发条件零桥转录（2026-12-15，纯取证窗）。

消费面：audio 台账轮 35（AUDIO-W15）沿留移交最前件「臂支旗 [ebp-0x44] 行级触发条件
（FUN_6f76e630 门 else 臂）＝E-0134④ 域按需」＋e0279 消费注记十六「FPT 使能门
FUN_6f76e7d0 真体未证＝显式输入」空洞。

零桥 capstone 真字节（不启动任何进程、零 REA job、零视觉判读）：
  S0 身份三哈希（Game.dll/War3.exe/Storm.dll 与 E-0058 基准同值门）。
  S1 FUN_6f7646d0（SPL/FPT 共用装载体）头段站级＝旗写段 [0x6f7646d0,0x6f7647c9)：
     旗源调用 0x6f76472e、else 臂旗=1 @0x6f764750、旗=0 臂 @0x6f764760、FPT 门
     0x6f76476b（E8 恰 1 站）、门关退出尾 0x6f764aa9 mov eax,1、旗槽全域普查。
  S2 三蹦床＋两真体：FUN_6f76e630（13B→FUN_6f72df50）、FUN_6f76e7d0（13B→FUN_6f72e520）、
     FUN_6f76e5d0（5B jmp 0x6f766910 thunk 悬案销案）；FUN_6f72df50 全形 59 条
     [0x6f72df50,0x6f72e01a)、FUN_6f72e520 全形 24 条 [0x6f72e520,0x6f72e555)。
  S3 域邻接下游两查询体：FUN_6f72e430 全形 45 条、FUN_6f72e560 全形 46 条。
  S4 caller 普查（find_calls 对齐 E8）：e630 16 站／e7d0 恰 1／df50 恰 1／e520 恰 1／
     e5d0 恰 2＋E-0327/E-0250g 在档站 join。
  S5 高度解码常量：[0x6fa59548]=6144.0、0x45800000=4096.0、矩阵行 {1,0,0,0}、符号掩码。
  S6 行级触发条件定谳一行（机械摘自 S1–S5，不在探针内重推导）。

用法：python -I evidence/parsers/probe_e0134_armflag_audio_ev14.py [--write|--check]
退出码 0=全过。双跑同哈希：摘要无时间戳/无环境值。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone  # noqa: F401  (Image 依赖)
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone  # noqa: F401

from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-armflag-audio-ev14.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

ARM = 0x6F7646D0          # SPL/FPT 共用装载体（E-0134④）
TRAMP_E630 = 0x6F76E630   # 旗源蹦床→FUN_6f72df50
TRAMP_E7D0 = 0x6F76E7D0   # FPT 门蹦床→FUN_6f72e520
THUNK_E5D0 = 0x6F76E5D0   # 5B jmp 0x6f766910
BODY_DF50 = 0x6F72DF50    # 旗源真体（可行走覆载查询）
BODY_E520 = 0x6F72E520    # FPT 门真体
Q_E430 = 0x6F72E430       # 记录查询（层 0、阈 0 调用方）
Q_E560 = 0x6F72E560       # FPT 层查询（+0x124 返回）
SINGLETON = 0x6F771060    # 地形单例（E-0333 在档 join）
CELLIDX = 0x6F7231A0      # 格索引

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("[RED] %s  %s" % (name, detail))


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


def n(s):
    """capstone op_str 归一（去空格，防「'+ 0x254' 形」坑）。"""
    return s.replace(" ", "")


def pin(img_, site, mnem, ops):
    ins = img_.dis(site, 1)
    if not ins:
        check("pin:%08x" % site, False, "undecodable")
        return ""
    i = ins[0]
    ok = i.mnemonic == mnem and n(i.op_str) == n(ops)
    check("pin:%08x" % site, ok, "%s %s" % (i.mnemonic, i.op_str))
    return "%s %s" % (i.mnemonic, i.op_str)


img = Image(DLL)


# ---------------------------------------------------------------- S0 身份
def s0_identity():
    check("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w("S0 身份：Game.dll sha256=%s／War3.exe %s…5e0f2／Storm.dll %s…e63eb（三哈希门全过＝"
      "E-0058 基准同一二进制连续性）。" % (DIGEST, WAR3_EXE_SHA[:16], STORM_SHA[:16]))
    w("")


# ---------------------------------------------------------------- S1 装载体旗写段
def s1_loader():
    w("S1 SPL/FPT 共用装载体 FUN_6f7646d0 头段（旗写段 [0x6f7646d0,0x6f7647c9)，E-0134④ 域；"
      "站级钉自线性解码，全部真字节）：")
    pin(img, 0x6F7646D0, "push", "ebp")
    pin(img, 0x6F7646EF, "mov", "edi,edx")            # EDX→{x,y,z} 三浮点位 struct
    pin(img, 0x6F7646FB, "mov", "esi,ecx")            # ECX=名串（查询键）
    pin(img, 0x6F7646F8, "lea", "edx,[ebp - 0x7c]")   # 出参槽预置（先于调用）
    pin(img, 0x6F764704, "mov", "ecx,edi")            # thiscall this={x,y,z}
    pin(img, 0x6F764706, "mov", "eax,dword ptr [edi + 8]")   # struct.z 预读
    pin(img, 0x6F76472B, "mov", "dword ptr [ebp - 0x48],eax")
    pin(img, 0x6F76472E, "call", "0x6f76e630")        # 旗源调用站
    pin(img, 0x6F764733, "test", "eax,eax")
    pin(img, 0x6F764735, "je", "0x6f76475c")
    pin(img, 0x6F764737, "movss", "xmm0,dword ptr [ebp - 0x7c]")  # 高度出参读回
    pin(img, 0x6F76473C, "comiss", "xmm0,dword ptr [edi + 8]")    # 高度 vs struct.z
    pin(img, 0x6F764740, "jbe", "0x6f76475c")
    pin(img, 0x6F76474A, "mov", "eax,dword ptr [ebp - 0x94]")
    pin(img, 0x6F764750, "mov", "dword ptr [ebp - 0x44],1")       # else 臂旗=1 写站
    pin(img, 0x6F764757, "mov", "dword ptr [ebp - 0x48],eax")     # 高度→四角 Z 源
    pin(img, 0x6F76475A, "jmp", "0x6f764783")
    pin(img, 0x6F76475C, "cmp", "dword ptr [ebp + 0xc],0")        # param_2（FPT 旗）
    pin(img, 0x6F764760, "mov", "dword ptr [ebp - 0x44],0")       # 旗=0 写站
    pin(img, 0x6F764767, "je", "0x6f764778")
    pin(img, 0x6F76476B, "call", "0x6f76e7d0")        # FPT 门（E8 恰 1 站＝S4）
    pin(img, 0x6F764770, "test", "eax,eax")
    pin(img, 0x6F764772, "je", "0x6f764aa9")          # 门关→退出尾（mov eax,1）
    pin(img, 0x6F764778, "mov", "ecx,dword ptr [ebp - 0x4c]")
    pin(img, 0x6F76477E, "call", "0x6f1859d0")        # 旗=0 臂比例因子（E-0134④ 原文 join）
    pin(img, 0x6F764783, "push", "esi")
    pin(img, 0x6F764784, "mov", "ecx,0x6fbee0d4")
    pin(img, 0x6F764789, "call", "0x6f76a410")        # 查询#1（EV13 join）
    pin(img, 0x6F7647A5, "cmp", "dword ptr [esi + 0x3c],0")
    pin(img, 0x6F7647BF, "cmp", "dword ptr [ebp - 0x44],0")       # 臂支旗门（EV13 join）
    pin(img, 0x6F7647C3, "je", "0x6f764803")
    pin(img, 0x6F7647C9, "call", "0x6f1206e2")        # #506 空检（EV13 thunk 走链 join）
    pin(img, 0x6F764809, "mov", "ecx,dword ptr [esi + 0x28]")
    pin(img, 0x6F76480C, "call", "0x6f76e5d0")        # thunk 站（→0x6f766910）
    w("  出口尾两形：+0x3c 未就绪尾 [0x6f7647ab,0x6f7647bd) xor eax,eax＝返 0；门关/正常尾 "
      "[0x6f764aa9,0x6f764ac0) mov eax,1＝返 1——FPT 门关＝零送达但返 1（与 e0279 增补⑪"
      "「+0x3c 门 0 返 0」两出口分立）。")
    pin(img, 0x6F7647AB, "pop", "edi")
    pin(img, 0x6F7647AC, "xor", "eax,eax")
    pin(img, 0x6F7647BC, "ret", "8")
    pin(img, 0x6F764AA9, "mov", "ecx,dword ptr [ebp - 4]")
    pin(img, 0x6F764AAC, "mov", "eax,1")
    pin(img, 0x6F764AB5, "call", "0x6f771125")        # E-0020 公共尾组 join
    pin(img, 0x6F764ABD, "ret", "8")
    # 旗槽全域普查（整函数线性）
    sites = []
    cur = ARM
    while cur < 0x6F764AC0:
        ins = img.dis(cur, 1)
        if not ins:
            break
        i = ins[0]
        s = "%s %s" % (i.mnemonic, i.op_str)
        if "[ebp - 0x44]" in s:
            sites.append((i.address, s))
        cur += i.size
    int_sites = [(hex(a), s) for a, s in sites if s.split()[0] != "movss"]
    ss_sites = [hex(a) for a, s in sites if s.split()[0] == "movss"]
    check("s1:flag-int-sites",
          int_sites == [("0x6f764750", "mov dword ptr [ebp - 0x44], 1"),
                        ("0x6f764760", "mov dword ptr [ebp - 0x44], 0"),
                        ("0x6f7647bf", "cmp dword ptr [ebp - 0x44], 0")], str(int_sites))
    check("s1:flag-ss-reuse-start", ss_sites[:1] == ["0x6f7648e6"], str(ss_sites[:2]))
    w("  旗槽 [ebp-0x44] 全域普查：整数形恰 3 站 {0x6f764750 写 1／0x6f764760 写 0／0x6f7647bf "
      "读门}；movss 浮点复用 %d 站起于 0x6f7648e6（矩阵段草稿）＝旗生命周期止于 0x6f7647bf 门"
      "（EV13 单站读法全域唯一性闭）。" % len(ss_sites))
    w("")


# ---------------------------------------------------------------- S2 蹦床＋真体
def s2_bodies():
    w("S2 三蹦床＋两真体（真字节站级；体界 int3 填充规则沿 probe_e0250e_bodies）：")
    w("  FUN_6f76e630（13B [0x6f76e630,0x6f76e63f)）＝旗源蹦床：edx（高度出参）push 穿透、"
      "ecx thiscall→栈参转换（[ebp+8]={x,y,z}／[ebp+0xc]=出参）。")
    pin(img, 0x6F76E630, "push", "edx")
    pin(img, 0x6F76E631, "push", "ecx")
    pin(img, 0x6F76E632, "call", "0x6f771060")        # 地形单例（E-0333 L808 join）
    pin(img, 0x6F76E637, "mov", "ecx,eax")
    pin(img, 0x6F76E639, "call", "0x6f72df50")
    pin(img, 0x6F76E63E, "ret", "")
    check("s2:e630-end", img.r(0x6F76E63F, 2).hex() == "cc33", img.r(0x6F76E63F, 2).hex())
    w("  FUN_6f76e7d0（13B [0x6f76e7d0,0x6f76e7de)）＝FPT 门蹦床：仅 push ecx（edx 不穿透＝"
      "真体只产布尔无出参）。")
    pin(img, 0x6F76E7D0, "push", "ecx")
    pin(img, 0x6F76E7D1, "call", "0x6f771060")
    pin(img, 0x6F76E7D8, "call", "0x6f72e520")
    pin(img, 0x6F76E7DD, "ret", "")
    check("s2:e7d0-end", img.r(0x6F76E7DE, 4).hex() == "cccc568b", img.r(0x6F76E7DE, 4).hex())
    w("  FUN_6f76e5d0（5B [0x6f76e5d0,0x6f76e5d5)）＝jmp 0x6f766910 尾跳 thunk——装载体 callees "
      "列「0x6f76e5d0 悬案」销案＝非独立门体（E-0134④「FUN_6f76e630/e7d0 门」读法收窄为两门＋"
      " thunk 别名）。")
    check("s2:e5d0-opcode", img.r(THUNK_E5D0, 1) == b"\xe9", img.r(THUNK_E5D0, 1).hex())
    pin(img, THUNK_E5D0, "jmp", "0x6f766910")
    w("")
    w("  FUN_6f72df50（旗源真体，59 条 [0x6f72df50,0x6f72e01a)，ret 8 后 cc×4＋次序言 55 8b @"
      "0x6f72e020）＝thiscall(terrain)＋栈参({x,y,z},出参)：")
    pin(img, 0x6F72DF53, "mov", "eax,dword ptr [ebp + 8]")
    pin(img, 0x6F72DF59, "movss", "xmm1,dword ptr [eax]")          # x
    pin(img, 0x6F72DF5D, "comiss", "xmm1,dword ptr [esi + 0xc8]")
    pin(img, 0x6F72DF64, "jbe", "0x6f72e015")                       # x ≤ x下界→0
    pin(img, 0x6F72DF6A, "movss", "xmm0,dword ptr [esi + 0xd0]")
    pin(img, 0x6F72DF72, "comiss", "xmm0,xmm1")
    pin(img, 0x6F72DF75, "jbe", "0x6f72e015")                       # x上界 ≤ x→0
    pin(img, 0x6F72DF7B, "movss", "xmm1,dword ptr [eax + 4]")      # y
    pin(img, 0x6F72DF80, "comiss", "xmm1,dword ptr [esi + 0xc4]")
    pin(img, 0x6F72DF87, "jbe", "0x6f72e015")
    pin(img, 0x6F72DF8D, "movss", "xmm0,dword ptr [esi + 0xcc]")
    pin(img, 0x6F72DF95, "comiss", "xmm0,xmm1")
    pin(img, 0x6F72DF98, "jbe", "0x6f72e015")                       # 四门＝开区间内含
    pin(img, 0x6F72DF9C, "call", "0x6f7231a0")                      # 格索引（栈参 pos）
    pin(img, 0x6F72DFA8, "sub", "ecx,eax")                          # ×7
    pin(img, 0x6F72DFAA, "mov", "eax,dword ptr [esi + 0xe4]")       # 记录带基
    pin(img, 0x6F72DFBA, "lea", "edi,[eax + ecx*4]")                # =基+28·idx（0x1C/格）
    pin(img, 0x6F72DFB1, "mov", "dword ptr [esp],0")                # arg3 槽覆写 0
    pin(img, 0x6F72DFC0, "call", "0x6f72e430")                      # (rec,层0,阈0)
    pin(img, 0x6F72DFC5, "test", "eax,eax")
    pin(img, 0x6F72DFC7, "je", "0x6f72e00d")                        # 未过→返 0
    pin(img, 0x6F72DFC9, "mov", "ecx,dword ptr [ebp + 0xc]")        # 出参（可空）
    pin(img, 0x6F72DFCE, "je", "0x6f72e002")                        # 空出参跳写
    pin(img, 0x6F72DFD0, "mov", "eax,dword ptr [edi + 4]")          # rec+4 打包高度
    pin(img, 0x6F72DFD3, "shr", "eax,9")
    pin(img, 0x6F72DFD6, "and", "eax,0x7ffe00")                     # 位 [23:9] 15 位
    pin(img, 0x6F72DFDB, "or", "eax,0x45800000")                    # 浮点位装配（4096 基）
    pin(img, 0x6F72DFE8, "mov", "eax,dword ptr [esi + 0x310]")
    pin(img, 0x6F72DFEE, "subss", "xmm0,dword ptr [0x6fa59548]")    # −6144.0
    pin(img, 0x6F72DFF6, "addss", "xmm0,dword ptr [eax + 0x108]")   # +层0 Z 偏移
    pin(img, 0x6F72DFFE, "movss", "dword ptr [ecx],xmm0")           # 高度出参写
    pin(img, 0x6F72E003, "mov", "eax,1")                            # 命中＝eax 恒 1
    pin(img, 0x6F72E00A, "ret", "8")
    pin(img, 0x6F72E00E, "xor", "eax,eax")                          # 记录未过返 0
    pin(img, 0x6F72E012, "ret", "8")
    pin(img, 0x6F72E015, "xor", "eax,eax")                          # 界外返 0
    pin(img, 0x6F72E019, "ret", "8")
    check("s2:df50-end", img.r(0x6F72E01A, 8).hex() == "0800cccccccc558b",
          img.r(0x6F72E01A, 8).hex())
    w("")
    w("  FUN_6f72e520（FPT 门真体，24 条 [0x6f72e520,0x6f72e555)，ret 4 后 cc×7）＝"
      "thiscall(terrain)＋栈参({x,y,z})：")
    pin(img, 0x6F72E524, "push", "dword ptr [ebp + 8]")
    pin(img, 0x6F72E529, "call", "0x6f7231a0")                      # 同格索引体
    pin(img, 0x6F72E530, "cmp", "edx,-1")                           # −1 早退
    pin(img, 0x6F72E533, "jne", "0x6f72e53c")
    pin(img, 0x6F72E535, "xor", "eax,eax")
    pin(img, 0x6F72E539, "ret", "4")
    pin(img, 0x6F72E53C, "mov", "ecx,dword ptr [esi + 0xb4]")
    pin(img, 0x6F72E544, "lea", "ecx,[ecx + 1]")
    pin(img, 0x6F72E547, "div", "ecx")                              # 商 eax／余 edx
    pin(img, 0x6F72E54B, "push", "eax")                             # 栈参=商
    pin(img, 0x6F72E54C, "push", "edx")                             # edx=余
    pin(img, 0x6F72E54D, "call", "0x6f72e560")
    pin(img, 0x6F72E554, "ret", "4")                                # eax 透传
    check("s2:e520-end", img.r(0x6F72E555, 8).hex() == "0400cccccccccccc",
          img.r(0x6F72E555, 8).hex())
    w("")


# ---------------------------------------------------------------- S3 下游两查询体
def s3_queries():
    w("S3 域邻接下游两查询体（真体内部仅一步；深内业归地形域沿留，本窗只钉返回臂）：")
    w("  FUN_6f72e430（45 条 [0x6f72e430,0x6f72e4b2)，ret 0xc）＝thiscall(terrain)＋栈参"
      "(rec,层 idx,阈)——df50 调用形 (rec,0,0)：")
    pin(img, 0x6F72E437, "cmp", "dword ptr [edi + 0x30c],0")        # 使能门
    pin(img, 0x6F72E43E, "jne", "0x6f72e449")
    pin(img, 0x6F72E440, "xor", "eax,eax")
    pin(img, 0x6F72E446, "ret", "0xc")
    pin(img, 0x6F72E44D, "test", "byte ptr [esi + 0xc],0x10")       # rec+0xc 位 0x10
    pin(img, 0x6F72E451, "jne", "0x6f72e45d")                       # 位 1 才续
    pin(img, 0x6F72E45D, "push", "7")
    pin(img, 0x6F72E460, "call", "0x6f727a80")
    pin(img, 0x6F72E465, "mov", "eax,dword ptr [esi + 4]")          # rec+4 同解码
    pin(img, 0x6F72E46F, "shr", "eax,9")
    pin(img, 0x6F72E472, "and", "eax,0x7ffe00")
    pin(img, 0x6F72E477, "or", "eax,0x45800000")
    pin(img, 0x6F72E468, "imul", "ecx,dword ptr [ebp + 0xc],0x17c")  # 层表步长 0x17c
    pin(img, 0x6F72E48A, "subss", "xmm0,dword ptr [0x6fa59548]")
    pin(img, 0x6F72E497, "addss", "xmm0,dword ptr [eax + ecx + 0x108]")
    pin(img, 0x6F72E4A7, "comiss", "xmm0,dword ptr [ebp + 0x10]")   # 层 Z vs 阈
    pin(img, 0x6F72E4AB, "seta", "al")                              # >阈→1
    pin(img, 0x6F72E4B1, "ret", "0xc")
    check("s3:e430-end", img.r(0x6F72E4B2, 8).hex() == "0c00cccccccccccc",
          img.r(0x6F72E4B2, 8).hex())
    w("  FUN_6f72e560（46 条 [0x6f72e560,0x6f72e5dc)，ret 8）＝thiscall(terrain)＋edx=余＋栈参"
      "(商)——e520 调用形：")
    pin(img, 0x6F72E56B, "cmp", "ebx,dword ptr [esi + 0xb4]")
    pin(img, 0x6F72E571, "ja", "0x6f72e5d5")
    pin(img, 0x6F72E576, "cmp", "edi,dword ptr [esi + 0xb8]")
    pin(img, 0x6F72E57C, "ja", "0x6f72e5d5")
    pin(img, 0x6F72E580, "call", "0x6f72e0f0")                      # 非零→0
    pin(img, 0x6F72E587, "jne", "0x6f72e5d5")
    pin(img, 0x6F72E58F, "inc", "eax")
    pin(img, 0x6F72E590, "imul", "eax,edi")                         # idx'=(N+1)·商+余
    pin(img, 0x6F72E593, "add", "eax,ebx")
    pin(img, 0x6F72E5A4, "movsx", "ecx,byte ptr [eax + ecx*4 + 8]") # rec'+8 byte
    pin(img, 0x6F72E5A9, "and", "ecx,0xf")                          # 低 nibble
    pin(img, 0x6F72E5AC, "cmp", "ecx,dword ptr [esi + 0xf0]")
    pin(img, 0x6F72E5B2, "jae", "0x6f72e5d5")                       # nibble≥计数→0
    pin(img, 0x6F72E5B7, "add", "ecx,dword ptr [esi + 0xf4]")       # 16B 表
    pin(img, 0x6F72E5BD, "mov", "ecx,dword ptr [ecx]")
    pin(img, 0x6F72E5BF, "call", "0x6f7274a0")
    pin(img, 0x6F72E5C4, "test", "eax,eax")
    pin(img, 0x6F72E5C6, "je", "0x6f72e5d5")
    pin(img, 0x6F72E5C8, "mov", "eax,dword ptr [eax + 0x124]")      # 返回 [obj+0x124]
    pin(img, 0x6F72E5D2, "ret", "8")
    pin(img, 0x6F72E5DB, "ret", "8")
    check("s3:e560-end", img.r(0x6F72E5DC, 4).hex() == "0800cccc",
          img.r(0x6F72E5DC, 4).hex())
    w("")


# ---------------------------------------------------------------- S4 caller 普查
def s4_callers():
    w("S4 caller 普查（find_calls 指令对齐 E8，capstone 复核 size=5；.text 全节）：")
    census = {
        TRAMP_E630: None, TRAMP_E7D0: None, BODY_DF50: None,
        BODY_E520: None, THUNK_E5D0: None,
    }
    for t in census:
        census[t] = img.find_calls(t)
    check("s4:e7d0-exact1", census[TRAMP_E7D0] == [0x6F76476B], str(census[TRAMP_E7D0]))
    check("s4:df50-exact1", census[BODY_DF50] == [0x6F76E639], str(census[BODY_DF50]))
    check("s4:e520-exact1", census[BODY_E520] == [0x6F76E7D8], str(census[BODY_E520]))
    check("s4:e5d0-exact2", census[THUNK_E5D0] == [0x6F7631EF, 0x6F76480C],
          str(census[THUNK_E5D0]))
    e630 = census[TRAMP_E630]
    check("s4:e630-count16", len(e630) == 16, str(len(e630)))
    check("s4:e630-loader-site", 0x6F76472E in e630, "loader 站在列")
    check("s4:e630-locz-join", 0x6F6320FD in e630, "E-0327 GetLocationZ 站 join")
    check("s4:e630-e0250g-join", 0x6F650227 in e630, "e0250g 上覆物站 join")
    w("  FUN_6f76e630＝16 站：%s——音频装载体 0x6f76472e∈FUN_6f7646d0 ＋ 地形/拾取域 15 站"
      "（0x6f6320fd∈FUN_6f6320b0＝E-0327 GetLocationZ；0x6f650227∈FUN_6f650050＝e0250g "
      "上覆物修正；0x6f366764＝E-0333 拾取 bVar14 组合域；0x6f67d290 宿主 ×10 等）。"
      % " ".join(hex(a) for a in e630))
    w("  FUN_6f76e7d0＝恰 1 站 0x6f76476b∈FUN_6f7646d0＝FPT 门消费者全引擎唯一＝音频域专属。")
    w("  FUN_6f72df50／FUN_6f72e520＝各恰 1 站（0x6f76e639／0x6f76e7d8）＝全经蹦床间接。")
    w("  FUN_6f76e5d0＝恰 2 站 {0x6f7631ef∈FUN_6f762ef0（Splats 解析器）,0x6f76480c∈"
      "FUN_6f7646d0（装载体）}。")
    w("")


# ---------------------------------------------------------------- S5 常量
def s5_consts():
    v = struct.unpack_from("<f", img.r(0x6FA59548, 4))[0]
    check("s5:height-const", img.r(0x6FA59548, 4).hex() == "0000c045" and v == 6144.0,
          repr(v))
    row = [struct.unpack_from("<f", img.r(0x6F95AC20 + 4 * i, 4))[0] for i in range(4)]
    check("s5:matrix-row", row == [1.0, 0.0, 0.0, 0.0], str(row))
    check("s5:sign-mask", img.r(0x6F95A590, 16) == bytes([0x00, 0x00, 0x00, 0x80]) * 4,
          img.r(0x6F95A590, 16).hex())
    f4096 = struct.unpack("<f", struct.pack("<I", 0x45800000))[0]
    check("s5:base-4096", f4096 == 4096.0, repr(f4096))
    w("S5 高度解码常量：[0x6fa59548]=6144.0（0000c045）；0x45800000=4096.0；矩阵行 "
      "[0x6f95ac20]={1.0,0,0,0}；符号掩码 [0x6f95a590]={−0.0×4}＝obj+0x2c 比例取负"
      "（E-0134④ fVar8=−scale join）。")
    w("")


# ---------------------------------------------------------------- S6 定谳
def s6_verdict():
    w("S6 行级触发条件定谳（机械摘自 S1–S5 站级；摘要不含探针外推导）：")
    w("  ① 臂支旗 [ebp-0x44]=1 ⟺ FUN_6f76e630({x,y,z}) 返非零 ∧ 高度出参 [ebp-0x7c] > "
      "struct.z（comiss+jbe @0x6f76473c/40；≤ 含 NaN/无序→旗 0）；旗=0 臂＝SPL 走 "
      "FUN_6f1859d0 比例因子、FPT（param_2≠0）另须 FUN_6f76e7d0≠0 否则门关退出＝零送达返 1。")
    w("  ② FUN_6f76e630 真体 FUN_6f72df50 返 1 ⟺ x∈(terrain+0xc8,terrain+0xd0) ∧ "
      "y∈(terrain+0xc4,terrain+0xcc)（开区间四门）∧ 格记录 [terrain+0xe4+28·idx] 经 "
      "FUN_6f72e430(rec,层0,阈0) 三关（terrain+0x30c≠0 使能 ∧ rec+0xc 位 0x10 可行走 ∧ "
      "层0 Z>阈0）；高度出参＝((rec+4>>9)&0x7ffe00|0x45800000) 浮点 −6144.0 ＋ "
      "[[terrain+0x310]+0x108]＝[−2048,+2048) 域层 0 偏移合成。")
    w("  ③ FUN_6f76e7d0 真体 FUN_6f72e520＝格索引 −1→返 0；否则商/余分解（除数 "
      "terrain+0xb4+1）→FUN_6f72e560：商/余界门→0x6f72e0f0 非零拒→rec'+8 byte 低 nibble"
      "<[terrain+0xf0]→[terrain+0xf4] 16B 表→0x6f7274a0→返回 [obj+0x124]＝FPT 门真值。")
    w("  ④ 装载体高度消费＝[ebp-0x48]→四角 Z（0x6f764823 eax→0x6f764856/61/76/87e 四存站）；"
      "旗门 je 直跳 +0x3c 门#2 @0x6f764803＝EV13 臂序 join。")
    w("  域归属：FUN_6f7646d0/6f76e7d0/e5d0 thunk 站＝音频域（E-0134④）；FUN_6f76e630 其余 "
      "15 站与 FUN_6f72df50/6f72e430/6f72e560 真体深内业＝地形/拾取域（E-0327/E-0250/E-0333 "
      "沿留原样，本窗只钉返回臂与调用形）。")
    w("")
    w("适用范围：静态真字节（零桥 capstone 线性解码）＋返回臂语义；地形域真体深内业"
      "（0x6f727a80/0x6f72e0f0/0x6f7274a0/格索引 0x6f7231a0 内部、terrain 结构域语义）"
      "沿留原样；运行期行为归 TR-HARNESS。零 REA job、零新 raw、零 War3.exe 启动/attach、"
      "零运行期探针、零 unicorn/执行台、零视觉判读、零 crates/。")


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_loader()
    s2_bodies()
    s3_queries()
    s4_callers()
    s5_consts()
    s6_verdict()
    return "\n".join(LINES) + "\n"


def main():
    text = build()
    red = [c for c in CHECKS if not c[1]]
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    elif os.path.exists(SUMM):
        with open(SUMM, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        if hashlib.sha256(old.encode("utf-8")).hexdigest() != digest:
            print("[RED] summary-hash-drift")
            red.append(("summary-hash", False, digest))
    print("checks=%d pass=%d red=%d" % (len(CHECKS), len(CHECKS) - len(red), len(red)))
    print("summary-sha256=%s" % digest)
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
