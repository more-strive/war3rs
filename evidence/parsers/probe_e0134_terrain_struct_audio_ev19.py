# -*- coding: utf-8 -*-
"""E-0134④ 域 AUDIO-EV19：terrain 结构域逐域＋层表 deref 形＋写站谱取证（2026-12-15，音频线轮 42）。

消费面：audio 台账轮 42①（R36/R39/R40/R41 原样接转＝terrain 结构域语义逐域＋0x6f7231a0
取整恒等式全形＝地形域按需件）。

零桥 capstone 真字节（零 REA job、零进程、零视觉判读、零 crates）：
  S1 FUN_6f72e430 全形（使能门 dword 形/记录旗位 1 置位续勘正/层表 deref 形/层 Z−基面高>阈）。
  S2 FUN_6f72e560 全形（arg 序 {col,row}/+0xf0 dword 界 jae/+0xf4 16B 步长表首 dword fourCC/+0x124）。
  S3 FUN_6f72e520 全形（div 引擎宽＝商 row/余 col；FUN_6f7231a0 调用站）。
  S4 df50 +0x310 deref 形第三站（层 0 Z 偏移）。
  S5 层表释放体 FUN_6f721930（层循环界=[+0x30c]/步长 0x17c 二次钉/层记录 +0x140/+0x144/尾组三零）。
  S6 ctor FUN_6f70be00 结构域零值初始化带（+0xc4..+0xd0/+0xdc..+0xe4/+0xf0/+0xf4）。
  S7 单例 getter FUN_6f771060（DAT_6fbee158/Ordinal_401 0x22f0/ctor 站）。
  S8 w3e 装载体 FUN_6f733490（+0xb4/+0xb8 实写站/数组分配 FUN_6f73c260/+0xf0 钳制/28B 记录写侧/尾三调）。
  S9 原点反解体 FUN_6f729920（首/末记录读/movdqu +0xc4 四值写/41 条体界勘正钉）。
  S10 常量族读数（98304/6144/0.0078125/0.5/65536＝EV16 S1 join）。
  S11 写站普查（[0x6f720000,0x6f742000) 线性：+0x30c/+0x310 仅零值写站·非穷尽宣称）。

用法：python -I evidence/parsers/probe_e0134_terrain_struct_audio_ev19.py [--write|--check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone  # noqa: F401
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone  # noqa: F401

from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0134-terrain-struct-audio-ev19.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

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
    return s.replace(" ", "")


img = Image(DLL)


def body_pins(lo, hi, title, pins, end_int3=None):
    """自入口线性解码 [lo,hi)，按地址核对钉表；end_int3 处字节须为 0xCC。"""
    table = {}
    for ins in img.md.disasm(img.r(lo, hi - lo), lo):
        table[ins.address] = ins
    w("%s [%08x,%08x)（%d 条线性）：" % (title, lo, hi, len(table)))
    for site, mnem, ops in pins:
        ins = table.get(site)
        ok = ins is not None and ins.mnemonic == mnem and n(ins.op_str) == n(ops)
        check("pin:%08x" % site, ok,
              "%s %s" % (ins.mnemonic, ins.op_str) if ins else "not-in-body")
    if end_int3 is not None:
        o = img.off(end_int3)
        check("int3:%08x" % end_int3, img.data[o] == 0xCC, hex(img.data[o]))


# ---------------------------------------------------------------- S0 身份
def s0_identity():
    check("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w("S0 身份：Game.dll sha256=%s／War3.exe %s…5e0f2／Storm.dll %s…e63eb（三哈希门全过）。"
      % (DIGEST, WAR3_EXE_SHA[:16], STORM_SHA[:16]))
    w("")


# ---------------------------------------------------------------- S1 e430
def s1_e430():
    body_pins(0x6F72E430, 0x6F72E4B4, "S1 FUN_6f72e430 层门真体", [
        (0x6F72E437, "cmp", "dword ptr [edi + 0x30c], 0"),      # 使能门＝dword 形（层数）
        (0x6F72E43E, "jne", "0x6f72e449"),
        (0x6F72E440, "xor", "eax, eax"),                        # 门关（层数=0）返 0 臂
        (0x6F72E44D, "test", "byte ptr [esi + 0xc], 0x10"),     # 记录旗位 0x10
        (0x6F72E451, "jne", "0x6f72e45d"),                      # 位 1 置位才续（勘正 EV14③「位 0 才续」）
        (0x6F72E45D, "push", "7"),
        (0x6F72E45F, "push", "esi"),
        (0x6F72E460, "call", "0x6f727a80"),                     # thiscall(terrain)+栈参{rec,7}（e0300 L2942 join）
        (0x6F72E465, "mov", "eax, dword ptr [esi + 4]"),        # rec+4 高度位场
        (0x6F72E468, "imul", "ecx, dword ptr [ebp + 0xc], 0x17c"),  # 层 idx·0x17c
        (0x6F72E46F, "shr", "eax, 9"),
        (0x6F72E472, "and", "eax, 0x7ffe00"),
        (0x6F72E477, "or", "eax, 0x45800000"),
        (0x6F72E484, "mov", "eax, dword ptr [edi + 0x310]"),    # 层表基指针（deref 第一拍）
        (0x6F72E48A, "subss", "xmm0, dword ptr [0x6fa59548]"),  # −6144.0
        (0x6F72E492, "fstp", "dword ptr [ebp - 4]"),            # 基面高＝FUN_6f727a80 st(0) 出口
        (0x6F72E497, "addss", "xmm0, dword ptr [eax + ecx + 0x108]"),  # [[+0x310]+idx·0x17c+0x108]
        (0x6F72E4A2, "subss", "xmm0, dword ptr [ebp - 4]"),     # 层 Z−基面高
        (0x6F72E4A7, "comiss", "xmm0, dword ptr [ebp + 0x10]"),  # vs 阈 arg3
        (0x6F72E4AB, "seta", "al"),                             # 差>阈→1
        (0x6F72E4B1, "ret", "0xc"),
    ], end_int3=0x6F72E4B4)
    w("  定谳：使能门＝cmp dword [terrain+0x30c],0（0→返 0）＝**+0x30c dword 形**；记录旗 rec+0xc "
      "byte 0x10 **位 1 置位才续**（test/jne 取存在支＝勘正 EV14③「位 0 才续」）；层表 deref 形＝"
      "mov eax,[terrain+0x310]→addss xmm0,[eax+idx·0x17c+0x108]＝**[[terrain+0x310]+idx·0x17c+0x108]**"
      "（勘正 EV14③ 简写脱 deref 括号·EV14② [[+0x310]+0x108] 同形 join）；判据＝FUN_6f727a80(rec,7) "
      "x87 基面高（fstp [ebp-4]）与 15 位高度解码−6144.0+层 Z 相减后 comiss 阈 seta＝"
      "**层 Z−基面高>阈→1**（EV14③「层 Z>阈」精化＝被比较量是差值）。")
    w("")


# ---------------------------------------------------------------- S2 e560
def s2_e560():
    body_pins(0x6F72E560, 0x6F72E5DE, "S2 FUN_6f72e560 FPT 真值真体", [
        (0x6F72E56B, "cmp", "ebx, dword ptr [esi + 0xb4]"),     # arg1=col(余) vs 宽−1
        (0x6F72E571, "ja", "0x6f72e5d5"),
        (0x6F72E576, "cmp", "edi, dword ptr [esi + 0xb8]"),     # arg2=row(商) vs 高−1
        (0x6F72E580, "call", "0x6f72e0f0"),                     # rec+0xc 位 2 门（EV16 全形 join）
        (0x6F72E589, "mov", "eax, dword ptr [esi + 0xb4]"),
        (0x6F72E58F, "inc", "eax"),                             # idx'=(宽−1+1)·row+col
        (0x6F72E590, "imul", "eax, edi"),
        (0x6F72E5A4, "movsx", "ecx, byte ptr [eax + ecx*4 + 8]"),  # rec'+8 byte
        (0x6F72E5A9, "and", "ecx, 0xf"),                        # 低 nibble
        (0x6F72E5AC, "cmp", "ecx, dword ptr [esi + 0xf0]"),     # dword 界
        (0x6F72E5B2, "jae", "0x6f72e5d5"),                      # nibble≥[+0xf0]→拒
        (0x6F72E5B4, "shl", "ecx, 4"),                          # 步长 16B
        (0x6F72E5B7, "add", "ecx, dword ptr [esi + 0xf4]"),     # 表基
        (0x6F72E5BD, "mov", "ecx, dword ptr [ecx]"),            # 首 dword＝fourCC
        (0x6F72E5BF, "call", "0x6f7274a0"),                     # AGILE_TYPE_DATA 查询（EV16 全形 join）
        (0x6F72E5C8, "mov", "eax, dword ptr [eax + 0x124]"),    # FPT 门真值
        (0x6F72E5DB, "ret", "8"),
    ], end_int3=0x6F72E5DE)
    w("  定谳：arg 序＝[ebp+8]=col(余)/[ebp+0xc]=row(商)（界门 {+0xb4,+0xb8} ja 站 0x6f72e56b/76）；"
      "rec'+8 **movsx byte** 低 nibble vs [+0xf0] **dword compare jae**＝nibble≥[+0xf0] 拒；"
      "[+0xf4]＝**16B 步长表基指针**（shl 4），条目首 dword＝fourCC→FUN_6f7274a0→[obj+0x124]"
      "（EV16③④ join 全对合）。")
    w("")


# ---------------------------------------------------------------- S3 e520
def s3_e520():
    body_pins(0x6F72E520, 0x6F72E558, "S3 FUN_6f72e520 商/余分解真体", [
        (0x6F72E524, "push", "dword ptr [ebp + 8]"),            # &{x,y}
        (0x6F72E529, "call", "0x6f7231a0"),                     # 格索引（e0250 L58 join）
        (0x6F72E530, "cmp", "edx, -1"),                         # 域外早退返 0
        (0x6F72E53C, "mov", "ecx, dword ptr [esi + 0xb4]"),
        (0x6F72E544, "lea", "ecx, [ecx + 1]"),                  # 除数＝引擎宽
        (0x6F72E547, "div", "ecx"),                             # eax=商(row)/edx=余(col)
        (0x6F72E54B, "push", "eax"),                            # push 商
        (0x6F72E54C, "push", "edx"),                            # push 余
        (0x6F72E54D, "call", "0x6f72e560"),                     # [ebp+8]=余(col)/[ebp+0xc]=商(row)
        (0x6F72E554, "ret", "4"),
    ], end_int3=0x6F72E557)
    w("  定谳：div（edx:eax=idx／除数=[+0xb4]+1）→eax=商=row(y)／edx=余=col(x)（EV16① join）；"
      "调用序 push 商再 push 余＝e560 [ebp+8]=余 col/[ebp+0xc]=商 row（EV14③「edx=余,栈=商」"
      "措辞精化＝栈序与寄存器起源分立）。")
    w("")


# ---------------------------------------------------------------- S4 df50 deref 形
def s4_df50():
    body_pins(0x6F72DF50, 0x6F72E01A, "S4 FUN_6f72df50 +0x310 deref 第三站", [
        (0x6F72DFE8, "mov", "eax, dword ptr [esi + 0x310]"),
        (0x6F72DFF6, "addss", "xmm0, dword ptr [eax + 0x108]"),  # 层 0 Z 偏移（idx=0）
    ], end_int3=None)
    w("  定谳：df50 旗源真体同 deref 形＝[[terrain+0x310]+0x108]（EV14② 站级字节复核＝三消费站"
      " e430/df50/e560 全 deref 形一致）。")
    w("")


# ---------------------------------------------------------------- S5 层表释放体
def s5_layerfree():
    body_pins(0x6F721930, 0x6F7219DE, "S5 FUN_6f721930 层表释放体", [
        (0x6F721950, "mov", "eax, dword ptr [ebx + 0x310]"),    # 层表基（逐层 edi+=0x17c）
        (0x6F72195A, "cmp", "dword ptr [eax + 0x140], esi"),    # 层记录 +0x140=元素计数
        (0x6F721962, "mov", "eax, dword ptr [eax + 0x144]"),    # +0x144=元素指针表
        (0x6F72196F, "call", "0x6f04f1a0"),                     # 逐元素释放
        (0x6F72199D, "add", "edi, 0x17c"),                      # 层记录步长 0x17c 二次钉
        (0x6F7219A6, "cmp", "ecx, dword ptr [ebx + 0x30c]"),    # 层循环界＝[+0x30c]
        (0x6F7219AF, "lea", "ecx, [ebx + 0x308]"),
        (0x6F7219B5, "call", "0x6f70ea80"),
        (0x6F7219BB, "mov", "dword ptr [ebx + 0x308], 0"),
        (0x6F7219C5, "mov", "dword ptr [ebx + 0x30c], 0"),      # 尾组三零
        (0x6F7219CF, "mov", "dword ptr [ebx + 0x310], 0"),
        (0x6F7219DD, "ret", ""),
    ], end_int3=0x6F7219DE)
    w("  定谳：**+0x30c＝层数（layer count，层循环界）＋+0x310＝层表基指针**（层 idx 寻址 "
      "[[+0x310]+idx·0x17c]）；层记录域＝+0x108 Z 偏移/+0x140 元素计数/+0x144 元素指针表"
      "（FUN_6f04f1a0 逐元素释放）；+0x308 与层表同组重置（FUN_6f70ea80 体＝沿留）。"
      "使能门语义精化＝层数≠0（e0300 L2697「水层存在」对合）。")
    w("")


# ---------------------------------------------------------------- S6 ctor 零值带
def s6_ctor():
    body_pins(0x6F70BE00, 0x6F70C300, "S6 FUN_6f70be00 terrain ctor 零值初始化带", [
        (0x6F70BF12, "mov", "dword ptr [ebx + 0xc4], 0"),
        (0x6F70BF1C, "mov", "dword ptr [ebx + 0xc8], 0"),
        (0x6F70BF26, "mov", "dword ptr [ebx + 0xcc], 0"),
        (0x6F70BF30, "mov", "dword ptr [ebx + 0xd0], 0"),
        (0x6F70BF3A, "mov", "dword ptr [ebx + 0xdc], 0"),
        (0x6F70BF44, "mov", "dword ptr [ebx + 0xe0], 0"),
        (0x6F70BF4E, "mov", "dword ptr [ebx + 0xe4], 0"),
        (0x6F70BF6C, "mov", "dword ptr [ebx + 0xf0], 0"),
        (0x6F70BF76, "mov", "dword ptr [ebx + 0xf4], 0"),
    ], end_int3=None)
    w("  定谳：ctor 结构域零值初始化全带＝+0xc4/+0xc8/+0xcc/+0xd0（原点四值）＋+0xdc/+0xe0/+0xe4"
      "（角记录数组对象）＋**+0xf0（站 0x6f70bf6c）/+0xf4（站 0x6f70bf76）零值**——变体上限/表"
      "惰填充。")
    w("")


# ---------------------------------------------------------------- S7 getter
def s7_getter():
    body_pins(0x6F771060, 0x6F7710E0, "S7 FUN_6f771060 单例 getter", [
        (0x6F771083, "mov", "eax, dword ptr [0x6fbee158]"),     # DAT_6fbee158（e0250 L59 join）
        (0x6F771094, "push", "0x22f0"),                         # Ordinal_401 尺寸
        (0x6F771099, "call", "0x6f120628"),
        (0x6F7710AE, "call", "0x6f70be00"),                     # ctor 站
        (0x6F7710B3, "mov", "dword ptr [0x6fbee158], eax"),
    ], end_int3=None)
    w("  定谳：惰性构造链＝DAT_6fbee158 门→Ordinal_401(0x22f0, tag [0x6f952094])→**ctor "
      "FUN_6f70be00**→回存（E-0250 L59「惰性构造 Ordinal_401(0x22f0)」实站钉）。")
    w("")


# ---------------------------------------------------------------- S8 w3e 装载体
def s8_loader():
    body_pins(0x6F733490, 0x6F7336B0, "S8 FUN_6f733490 w3e 角记录装载体", [
        (0x6F7334CE, "lea", "eax, [edx - 1]"),
        (0x6F7334D1, "mov", "dword ptr [esi + 0xb4], eax"),     # +0xb4=w−1 实写站
        (0x6F7334D7, "lea", "eax, [ecx - 1]"),
        (0x6F7334DA, "mov", "dword ptr [esi + 0xb8], eax"),     # +0xb8=h−1 实写站
        (0x6F7334E0, "cmp", "ebx, 0xb"),                        # ver≥0xb 两 f32
        (0x6F733501, "imul", "ecx, edx"),                       # w·h
        (0x6F733508, "lea", "ecx, [esi + 0xdc]"),
        (0x6F73350E, "call", "0x6f73c260"),                     # 数组分配体 this=terrain+0xdc
        (0x6F73362F, "movsx", "eax, cl"),
        (0x6F733632, "and", "eax, 0xf"),
        (0x6F733635, "cmp", "eax, dword ptr [esi + 0xf0]"),
        (0x6F73363B, "jb", "0x6f733643"),
        (0x6F73363D, "and", "cl, 0xf0"),                        # nibble≥上限→清 nibble
        (0x6F733640, "mov", "byte ptr [ebp - 0x30], cl"),
        (0x6F733643, "mov", "ecx, dword ptr [esi + 0xe4]"),     # 记录基
        (0x6F733658, "lea", "edx, [ebx*8]"),
        (0x6F73365F, "sub", "edx, ebx"),                        # idx·7
        (0x6F733664, "movdqu", "xmmword ptr [ecx + edx*4], xmm0"),       # 记录 +0 16B
        (0x6F73366E, "movq", "qword ptr [ecx + edx*4 + 0x10], xmm0"),    # +0x10 8B
        (0x6F733677, "mov", "dword ptr [ecx + edx*4 + 0x18], eax"),      # +0x18 4B＝28B 记录
        (0x6F733686, "call", "0x6f729920"),                     # 原点反解
        (0x6F733695, "call", "0x6f73cd30"),
        (0x6F73369C, "call", "0x6f7299e0"),
        (0x6F7336AC, "ret", "8"),
    ], end_int3=0x6F7336AF)
    w("  定谳：**+0xb4=w−1（站 0x6f7334d1）/+0xb8=h−1（站 0x6f7334da）实写站**（E-0250 L58/"
      "E-0212 join）；数组分配＝FUN_6f73c260(this=terrain+0xdc, w·h)（数组对象 +0xdc 容量/"
      "+0xe0 计数/+0xe4 基指针——FUN_6f729920 以 [+0xe0]=计数 [+0xe4]=基 读＝e0300 L2910 "
      "「三域分配」读法精化）；**+0xf0 装载钳制形＝nibble≥[+0xf0]→and cl,0xf0 清 nibble**"
      "（站 0x6f733635..40）；28B 记录写侧＝16B(movdqu)+8B(movq)+4B(mov) 三段（stride 0x1c "
      "写侧二次钉）；尾三调 FUN_6f729920/6f73cd30/6f7299e0。")
    w("")


# ---------------------------------------------------------------- S9 原点反解体
def s9_origin():
    body_pins(0x6F729920, 0x6F7299D8, "S9 FUN_6f729920 原点四值反解体", [
        (0x6F729929, "movss", "xmm1, dword ptr [0x6fa59554]"),  # −98304.0
        (0x6F729931, "mov", "eax, dword ptr [esi + 0xe0]"),     # 计数
        (0x6F729937, "mov", "ecx, dword ptr [esi + 0xe4]"),     # 基指针
        (0x6F72994C, "mov", "ecx, dword ptr [ecx]"),            # 首记录 [base+0]
        (0x6F729997, "movss", "dword ptr [ebp - 0x20], xmm0"),
        (0x6F7299C6, "movdqu", "xmm0, xmmword ptr [ebp - 0x20]"),
        (0x6F7299CB, "movdqu", "xmmword ptr [esi + 0xc4], xmm0"),  # 四值一次性写
        (0x6F7299D7, "ret", ""),
    ], end_int3=0x6F7299D8)
    w("  定谳：首记录 [base+0]（站 0x6f72994c）与末记录 [base+(计数−1)·28]（站 0x6f729946 "
      "[ecx+edx*4-0x1c]）位装配 (d>>9)&0x7fc000|0x47800000（x）／d&0x7fc000|0x47800000（y）"
      "−98304.0→**movdqu [terrain+0xc4],xmm0 一次性四值写（站 0x6f7299cb）＝+0xc4=y_min/"
      "+0xc8=x_min/+0xcc=y_max/+0xd0=x_max 原点四值序**（e0250 L58 消费序 col用x−[+0xc8]/"
      "row用y−[+0xc4] 对合）。体界 [0x6f729920,0x6f7299d8) 41 条 int3 实钉＝**e0300 L2910 "
      "「184 条」勘正候选（体界按 int3 实钉 41 条）**。")
    w("")


# ---------------------------------------------------------------- S10 常量族
def s10_consts():
    for va, expect in ((0x6FA59554, 98304.0), (0x6FA59548, 6144.0), (0x6F952108, 0.0078125),
                       (0x6F950D88, 0.5), (0x6FA59550, 65536.0)):
        got = struct.unpack_from("<f", img.data, img.off(va))[0]
        check("const:%08x" % va, got == expect, "%s" % got)
    w("S10 常量族：[0x6fa59554]=98304.0（原点基）／[0x6fa59548]=6144.0（高度解码减项）／"
      "[0x6f952108]=0.0078125（1/128）／[0x6f950d88]=0.5／[0x6fa59550]=65536.0（取整恒等式"
      "位技巧）＝EV16 S1 join 全对合。")
    w("")


# ---------------------------------------------------------------- S11 写站普查
def s11_census():
    disps = (0x30c, 0x310)
    lo, hi = 0x6F720000, 0x6F742000
    o = img.off(lo)
    hits = []
    for ins in img.md.disasm(img.data[o:o + (hi - lo)], lo):
        if ins.mnemonic == "mov" and ins.op_str.startswith("dword ptr ["):
            for d in disps:
                if ("+ 0x%x]" % d) in ins.op_str or ("+0x%x]" % d) in ins.op_str:
                    hits.append((ins.address, d, ins.op_str))
                    break
    expect = [(0x6F7219C5, 0x30c), (0x6F7219CF, 0x310)]
    got = [(a, d) for a, d, _ in hits]
    check("census:30c/310-hits", got == expect, str([(hex(a), hex(d)) for a, d in got]))
    w("S11 写站普查（[0x6f720000,0x6f742000) 线性·非穷尽宣称＝线性扫可能漏）：+0x30c/+0x310 "
      "写站仅 2 处＝0x6f7219c5/0x6f7219cf（层表释放体尾组**零值写**）＝**非零写站本域未捕获**"
      "（层表构建方沿留，候选域＝SetTerrainType 深链/变体注册/registry settings；五候选函数 "
      "6f76f790/6f727510/6f727550/6f7281d0/6f7299e0 对齐窗普查全零命中）。+0xdc/+0xe0/+0xe4 "
      "零值写站另两组＝0x6f72115e/68/72（FUN_6f720e20 域）与 0x6f7292d6/e6/f0（FUN_6f729260 "
      "域·地形复位带）。")
    w("")


# ---------------------------------------------------------------- S12 join 叙事
def s12_join():
    w("S12 join（在库零重证）：")
    w("  FUN_6f7231a0 取整恒等式全形＝**在库闭合确认零重证**（e0250g-agile-asm.txt L1355..1422 "
      "66 条体全形已在档＋EV16 S1 常量钉＋e0250 L58 公式）＝体尾返回值＝[表+4+idx·28+4]&0x3ffff "
      "（站 0x6f72327e..8a）tile id 侧注。")
    w("  FUN_6f727a80＝e0300 L2942 真体（div w→FUN_6f7279d0(col,row,rec,mask) ret 0x10）＋"
      "e0298 L343 RET 0x8 调用约定＋e0300 L2934 mask=7 两调用方＝本窗 S1 站 0x6f72e45d..60 "
      "调用形对合（thiscall(terrain)＋栈参 {rec,7}）＝零重证。")
    w("  FUN_6f7274a0＝EV16 L108 全形（TAllocatorHashTable<AGILE_TYPE_DATA,HASHKEY_4CC,64>·"
      "e0239 join）＝本窗 S2 站级调用形对合＝零重证。")
    w("  域归属：本节＝terrain 结构域逐域（E-0250 地形单例域对合登记·音频线 R42① 消费）；"
      "e430/e560/e520 三体＝E-0134④ FPT/臂支旗消费链上游＝音频域消费接口；层表/角记录/"
      "变体表域＝地形域（E-0212/E-0250/E-0300/E-0314 域）·深内业（FUN_6f7279d0 三加成逐式/"
      "FUN_6f73c260 全形/FUN_6f7299e0/FUN_6f73cd30）各域沿留原样；运行期归 TR-HARNESS。")
    w("")
    w("适用范围：静态真字节（零桥 capstone 自入口线性解码＋单站核对）；+0xf0/+0xf4 非零值填充"
      "写方、层表构建方（+0x30c 非零写站）、+0x308 域语义（FUN_6f70ea80 体）＝沿留未决；运行期"
      "归 TR-HARNESS。零 REA job、零新 raw、零 War3.exe 启动/attach、零运行期探针、零 unicorn/"
      "执行台、零视觉判读、零 crates/。")


def build():
    del LINES[:]
    del CHECKS[:]
    s0_identity()
    s1_e430()
    s2_e560()
    s3_e520()
    s4_df50()
    s5_layerfree()
    s6_ctor()
    s7_getter()
    s8_loader()
    s9_origin()
    s10_consts()
    s11_census()
    s12_join()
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
