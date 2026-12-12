#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279l 主探针（AUDIO-EV13 纯取证窗 2026-12-12，音频台账轮 34）：写方缺省支（SUCK/NULL 节点）
同名交互取证（消费注记十五③ 沿留句收口＝与增补㉑ V6–V10 读侧同名族对偶的写侧面）。
  S0 身份（三哈希门）；
  S1 写方 FUN_6f762ef0 缺省支站级转录（零桥 capstone）：双门触发（FUN_6f765610 惰建门 test/je 与
     FUN_6f17bd90 行开门 test/je 汇流 0x6f7632e7）＋暂存拷贝 #501("SUCK"@0x6fa5a900→[ebp-0x20])/
     #501("NULL"@0x6fa5a8f8→[ebp-0x1b])＋CSplatKeys::vftable [ebp-0x50]←0x6fa5a8d0＋五清零站＋
     hash=#590(被查名 ebx)＋GetOrAdd thiscall ECX=0x6fbee0d4 栈 (hash,0,0)（0x6f76336b＝EV9 直调站
     join）＋[节点+8]:=hash＋intern 尾（[节点+0x1c] 异指针才 #403(stpl.h 0xad7) 释放旧＋#507
     (stpl.h 0xad8) strdup 被查名＝被查名 intern）＋*in_EDX:=节点＋四域 0（+0x2c movss 0.0f）＋
     +0x3c=0＋双 ext #501 拷贝＋返 0（xor eax,eax）；成功段对合站（GetOrCreate 0x6f76326e 栈名=
     [ebp-0x120]＝同被查名／+0x2c movss／+0x3c／双 ext／返 1 mov eax,1）＝双支同名同 hash 同
     intern、异内容；
  S2 调用侧 FUN_6f7646d0：查询站#1 0x6f764789→miss→parser#1 0x6f76479d（ecx=[ebp-0x54] 被查名/
     edx=&[ebp-0x40]）→+0x3c 门#1 0x6f7647a5（0＝不就绪 xor eax,eax ret 8 静默退场）；臂支旗门
     0x6f7647bf→#506(ext1=节点+0x30) 空检（空即退）→#501 拷贝→查询站#2 0x6f7647e7（名＝Water
     标签暂存 [ebp-0xc]）→miss→parser#2 0x6f7647fb（ecx＝Water 标签作名）→+0x3c 门#2 0x6f764803
     →几何→"NULL" 门 0x6f764a92（cmp [esi+0x35],0x4c4c554e）→0x6f764aa4 call FUN_6f33b210；
     E8 普查＝parser 恰 2 站/查询恰 2 站/GetOrAdd 恰 3 站（EV9 join）＋FUN_6f769730＝GetOrCreate
     变体二（栈参 (hash,名,p2,p3) ret 0x10、ECX host 穿透）＝第三处同形 intern 尾；
  S3 thunk ordinal 机械走链（导入表 OriginalFirstThunk→IAT）：{5ce:#403,628:#401,634:#501,682:#509,
     688:#507,68e:#504,694:#590,6e2:#506}＝EV12 GOC_PINS 0x6f120688 归属定谳＝#507 strdup；字符串/
     虚表带（CSplatKeys vt 0x6fa5a8d0 COL 0x6facc184、宿主 vt 0x6fa5a8e0 {vt0=0x6f767b80,
     vt4=0x6f767db0＝工厂 EV9/⑰④ join}、"SplatData"/"INIT"/"NULL"/"SUCK"/"BirthTime"/"PauseTime"
     邻接带）；
  S4 语料普查（SplatData.slk War3x 生效档＝EV10 同源重钉）：Water 列 26 值域/计数/零空值；
     SUCK 三列全零＝不可达；Water="NULL"×2（FWR0/FWR1）＝Water 标签递归路径语料值域可达面；
     24 W* 标签＋INIT 本身即行名＝标签→行自 join；Name∩{SUCK,NULL}＝∅（exact+fold）；
  S5 模型：EV9 Sim 忠实转录（HASH 参数化）＋write_default_miss 缺省支算子＋write_loaded 成功段
     算子＋arm_acquire 调用侧转录；正确性门 G1＝fnv 下 V6–V10 全量复现（e0279i 摘要逐值）；
     G2＝storm590 真值哈希 join（TRUE/REM/TRUNC 向量族全过＝E-0221 增补②）；D1 负缓存（缺省节点
     注册被查名下、二问不再解析）／D2 实 ROW 后到挤位（V8 同构·缺省支版）／D3 双名缺省非单例
     （ZZZZ+N0000 真值同桶 &3=2）／D4 碰撞双门稳健（哈希门先行拒）／D5 Water 标签递归构造域
     （ext1="SUCK" 作名→D("SUCK") 注册、门#2 静默；臂旗关不触发对照）／D6 Water="NULL" 语料
     值域可达实例（FWR0→D("NULL") 注册）。
钉值纪律：期望值机械摘自在档钉（e0279i/e0279j/E-0221 增补② 真值向量族/E-0293①）与本窗班前字节
实读；零 REA job、零新 raw、零 unicorn、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates/。
用法：python -I probe_e0279l_audio_ev13.py [--write]
摘要：evidence/summaries/e0279l-audio-ev13.txt（--write；自检全过才写；无时间戳/无环境值，双跑同
sha256）。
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
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
from parse_e0033_imports import Pe  # noqa: E402
from probe_e0130_mpq_effective import Arch  # noqa: E402
from probe_e0279b_sndx_deathchain import slk_rows, unq  # noqa: E402


def storm590(s):
    """str 入口包装（EV11 storm590_B 收 bytes；D 族向量用真值哈希）。"""
    return storm590_B(s.encode("latin-1"))
from probe_audio_ev11_storm590 import (  # noqa: E402
    storm590_B, TRUE_VECTORS, REM_VECTORS, TRUNC_VECTORS)
import e0279c_static_common as S  # noqa: E402
from collections import Counter  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279l-audio-ev13.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

PARSER = 0x6F762EF0      # 写方 FUN_6f762ef0（Splats\SplatData 解析；E-0293①）
ARM = 0x6F7646D0         # SPL/FPT 臂（E-0134④ 域）
QUERY = 0x6F76A410       # 查询体（EV9 QUERY_PINS）
GET_OR_ADD = 0x6F7682D0  # GetOrAdd（EV9：每调必建新节点头插）
GOC = 0x6F769790         # GetOrCreate（EV9 同组）
GOC2 = 0x6F769730        # GetOrCreate 变体二（本窗定性）
PARSER_END = 0x6F76341A  # ret @0x6f763419 后 int3（体界）
THUNKS = (0x6F1205CE, 0x6F120628, 0x6F120634, 0x6F120682,
          0x6F120688, 0x6F12068E, 0x6F120694, 0x6F1206E2)
THUNK_ORD = {"0x6f1205ce": "#403", "0x6f120628": "#401", "0x6f120634": "#501",
             "0x6f120682": "#509", "0x6f120688": "#507", "0x6f12068e": "#504",
             "0x6f120694": "#590", "0x6f1206e2": "#506"}

# S1 写方站钉（线性自入口解码；地址＝本窗班前 scratch 线性扫描实读，EV9 0x6f76336b join）
PARSER_PINS = [
    (0x6F762EF0, "push", "ebp"),
    (0x6F762F1E, "mov", "[ebp-0x118],edx"),        # in_EDX（出参缓冲）溢出
    (0x6F762F24, "mov", "ebx,ecx"),                # 被查名（thiscall ECX）→ebx
    (0x6F762F2C, "call", "0x6f765610"),            # 宿主惰建门
    (0x6F762F39, "test", "edi,edi"),
    (0x6F762F3B, "je", "0x6f7632e7"),              # 门 1 失败→缺省支
    (0x6F762F43, "mov", "edx,ebx"),                # 行开门 edx=被查名
    (0x6F762F45, "call", "0x6f17bd90"),
    (0x6F762F4A, "test", "eax,eax"),
    (0x6F762F4C, "je", "0x6f7632e7"),              # 门 2 失败→缺省支（汇流）
    (0x6F763267, "mov", "[ebp-4],3"),              # 成功段 SEH 态 3
    (0x6F76326E, "call", "0x6f769790"),            # 成功段 GetOrCreate（E8 普查站）
    (0x6F763278, "mov", "eax,[ebp-0x118]"),
    (0x6F763280, "mov", "[eax],esi"),              # *in_EDX:=节点（成功段）
    (0x6F763291, "movss", "xmm0,[ebp-0x64]"),
    (0x6F763296, "movss", "[esi+0x2c],xmm0"),      # 成功段 +0x2c 浮点装填
    (0x6F76329E, "mov", "[esi+0x3c],eax"),         # 成功段 +0x3c
    (0x6F7632A9, "call", "0x6f120634"),            # 成功段 ext1 #501
    (0x6F7632B8, "call", "0x6f120634"),            # 成功段 ext2 #501
    (0x6F7632CE, "mov", "[ebp-0x90],0x6f95d6dc"),  # CHandleObject::vftable
    (0x6F7632D8, "call", "0x6f760640"),            # 清理 wrapper（T3 hook 同站）
    (0x6F7632DD, "mov", "eax,1"),                  # 成功返 1
    (0x6F7632E2, "jmp", "0x6f7633fe"),
    (0x6F7632E7, "xorps", "xmm0,xmm0"),            # 缺省支头（双门汇流点）
    (0x6F7632EA, "mov", "[ebp-0x34],0"),
    (0x6F7632F1, "movdqu", "[ebp-0x44],xmm0"),
    (0x6F7632F6, "mov", "[ebp-4],0"),              # SEH 态 0
    (0x6F7632FD, "mov", "[ebp-0x4c],0"),
    (0x6F763304, "push", "5"),
    (0x6F763306, "push", "0x6fa5a900"),            # "SUCK" 字面址
    (0x6F76330B, "lea", "eax,[ebp-0x20]"),         # ext1 暂存 local_24
    (0x6F76330E, "mov", "[ebp-4],1"),              # SEH 态 1
    (0x6F763312, "push", "eax"),
    (0x6F763313, "mov", "[ebp-0x50],0x6fa5a8d0"),  # CSplatKeys::vftable（E-0293 RTTI join）
    (0x6F76331A, "mov", "[ebp-0x30],0"),           # 四域清零站 1
    (0x6F763321, "mov", "[ebp-0x2c],0"),           # 2
    (0x6F763328, "mov", "[ebp-0x28],0"),           # 3
    (0x6F76332F, "mov", "[ebp-0x24],0"),           # 4（+0x2c 源）
    (0x6F763336, "mov", "[ebp-0x14],0"),           # +0x3c 源
    (0x6F76333D, "call", "0x6f120634"),            # #501("SUCK"→[ebp-0x20])
    (0x6F763342, "push", "5"),
    (0x6F763344, "push", "0x6fa5a8f8"),            # "NULL" 字面址
    (0x6F763349, "lea", "eax,[ebp-0x1b]"),         # ext2 暂存 local_1f
    (0x6F76334D, "call", "0x6f120634"),            # #501("NULL"→[ebp-0x1b])
    (0x6F763352, "push", "ebx"),                   # 被查名→#590
    (0x6F763353, "mov", "[ebp-4],2"),              # SEH 态 2
    (0x6F76335A, "call", "0x6f120694"),            # #590(被查名)＝hash
    (0x6F76335F, "push", "0"),
    (0x6F763361, "mov", "esi,eax"),                # esi=hash
    (0x6F763363, "mov", "ecx,0x6fbee0d4"),         # 注册表宿主 imm32
    (0x6F763368, "push", "0"),
    (0x6F76336A, "push", "esi"),
    (0x6F76336B, "call", "0x6f7682d0"),            # GetOrAdd(hash,0,0)（EV9 直调站 join）
    (0x6F763370, "mov", "edi,eax"),
    (0x6F763372, "mov", "[edi+8],esi"),            # [节点+8]:=hash
    (0x6F763375, "mov", "eax,[edi+0x1c]"),
    (0x6F763378, "cmp", "eax,ebx"),                # intern 比对＝被查名指针
    (0x6F76337A, "je", "0x6f7633a5"),
    (0x6F76337C, "test", "eax,eax"),
    (0x6F76337E, "je", "0x6f763392"),
    (0x6F763380, "push", "0"),
    (0x6F763382, "push", "0xad7"),                 # stpl.h 行 0xad7（释放旧）
    (0x6F763387, "push", "0x6f9518fc"),            # stpl.h 串址
    (0x6F76338C, "push", "eax"),                   # 旧 intern
    (0x6F76338D, "call", "0x6f1205ce"),            # #403
    (0x6F763392, "push", "0xad8"),                 # stpl.h 行 0xad8（strdup 新）
    (0x6F763397, "push", "0x6f9518fc"),
    (0x6F76339C, "push", "ebx"),                   # 被查名
    (0x6F76339D, "call", "0x6f120688"),            # #507 strdup
    (0x6F7633A2, "mov", "[edi+0x1c],eax"),         # intern 名＝被查名
    (0x6F7633A5, "mov", "eax,[ebp-0x118]"),
    (0x6F7633AD, "mov", "[eax],edi"),              # *in_EDX:=节点（缺省支）
    (0x6F7633AF, "mov", "eax,[ebp-0x30]"),
    (0x6F7633B2, "mov", "[edi+0x20],eax"),         # 四域 0 装填 1
    (0x6F7633B5, "mov", "eax,[ebp-0x2c]"),
    (0x6F7633B8, "mov", "[edi+0x24],eax"),         # 2
    (0x6F7633BB, "mov", "eax,[ebp-0x28]"),
    (0x6F7633BE, "mov", "[edi+0x28],eax"),         # 3
    (0x6F7633C1, "movss", "xmm0,[ebp-0x24]"),
    (0x6F7633C6, "movss", "[edi+0x2c],xmm0"),      # 4（+0x2c＝0.0f movss）
    (0x6F7633CB, "mov", "eax,[ebp-0x14]"),
    (0x6F7633CE, "mov", "[edi+0x3c],eax"),         # +0x3c=0（不就绪）
    (0x6F7633D1, "lea", "eax,[ebp-0x20]"),
    (0x6F7633D4, "push", "eax"),
    (0x6F7633D5, "lea", "eax,[edi+0x30]"),
    (0x6F7633D8, "push", "eax"),
    (0x6F7633D9, "call", "0x6f120634"),            # ext1←"SUCK" 暂存
    (0x6F7633DE, "push", "5"),
    (0x6F7633E0, "lea", "eax,[ebp-0x1b]"),
    (0x6F7633E3, "push", "eax"),
    (0x6F7633E4, "lea", "eax,[edi+0x35]"),
    (0x6F7633E7, "push", "eax"),
    (0x6F7633E8, "call", "0x6f120634"),            # ext2←"NULL" 暂存
    (0x6F7633ED, "lea", "ecx,[ebp-0x48]"),
    (0x6F7633F0, "mov", "[ebp-0x50],0x6f95d6dc"),  # CHandleObject::vftable
    (0x6F7633F7, "call", "0x6f760640"),
    (0x6F7633FC, "xor", "eax,eax"),                # 缺省支返 0
    (0x6F7633FE, "mov", "ecx,[ebp-0xc]"),          # SEH 尾
    (0x6F763419, "ret", None),
]

# S2 调用侧站钉（线性自 0x6f7646d0 解码；span 覆盖 0x6f764aa4）
ARM_PINS = [
    (0x6F764789, "call", "0x6f76a410"),            # 查询#1（E8 普查站 1）
    (0x6F76478E, "mov", "esi,eax"),
    (0x6F764790, "mov", "[ebp-0x40],esi"),         # 节点缓冲（＝parser 出参缓冲）
    (0x6F764793, "test", "esi,esi"),
    (0x6F764795, "jne", "0x6f7647a5"),             # 命中→跳过解析
    (0x6F764797, "mov", "ecx,[ebp-0x54]"),         # parser#1 ecx=被查名
    (0x6F76479A, "lea", "edx,[ebp-0x40]"),         # parser#1 edx=&节点缓冲
    (0x6F76479D, "call", "0x6f762ef0"),            # parser#1（E8 普查站 1）
    (0x6F7647A2, "mov", "esi,[ebp-0x40]"),         # esi=解析产物节点
    (0x6F7647A5, "cmp", "[esi+0x3c],0"),           # 就绪门#1
    (0x6F7647A9, "jne", "0x6f7647bf"),
    (0x6F7647AC, "xor", "eax,eax"),                # 不就绪→返 0 静默退场
    (0x6F7647BC, "ret", "8"),
    (0x6F7647BF, "cmp", "[ebp-0x44],0"),           # 臂支旗门（FUN_6f76e630 门 else 臂置位）
    (0x6F7647C3, "je", "0x6f764803"),              # 旗关→跳过 Water 递归
    (0x6F7647C5, "add", "esi,0x30"),               # esi=ext1（Water 侧）地址
    (0x6F7647C9, "call", "0x6f1206e2"),            # #506(ext1) 空检
    (0x6F7647CE, "test", "eax,eax"),
    (0x6F7647D0, "je", "0x6f7647ab"),              # 空 ext1→静默退场
    (0x6F7647D2, "push", "5"),
    (0x6F7647D4, "push", "esi"),
    (0x6F7647D5, "lea", "eax,[ebp-0xc]"),          # Water 标签暂存
    (0x6F7647D9, "call", "0x6f120634"),            # #501(暂存,ext1,5)
    (0x6F7647DE, "lea", "eax,[ebp-0xc]"),
    (0x6F7647E1, "mov", "ecx,0x6fbee0d4"),
    (0x6F7647E6, "push", "eax"),
    (0x6F7647E7, "call", "0x6f76a410"),            # 查询#2＝Water 标签作名（E8 普查站 2）
    (0x6F7647F1, "test", "esi,esi"),
    (0x6F7647F3, "jne", "0x6f764803"),
    (0x6F7647F5, "lea", "edx,[ebp-0x40]"),
    (0x6F7647F8, "lea", "ecx,[ebp-0xc]"),          # parser#2 ecx=Water 标签名
    (0x6F7647FB, "call", "0x6f762ef0"),            # parser#2（E8 普查站 2）
    (0x6F764803, "cmp", "[esi+0x3c],0"),           # 就绪门#2
    (0x6F764807, "je", "0x6f7647ab"),
    (0x6F764A92, "cmp", "[esi+0x35],0x4c4c554e"),  # "NULL" 门
    (0x6F764AA4, "call", "0x6f33b210"),            # 音频送达（增补⑪ join）
]

# S2 附：FUN_6f769730＝GetOrCreate 变体二（栈参 (hash,名,p2,p3)；ECX host 穿透＝体内零 ECX 写）
GOC2_PINS = [
    (0x6F769734, "mov", "esi,[ebp+8]"),            # esi=hash
    (0x6F769738, "push", "[ebp+0x14]"),            # p3
    (0x6F76973B, "push", "[ebp+0x10]"),            # p2
    (0x6F76973E, "push", "esi"),                   # hash
    (0x6F76973F, "call", "0x6f7682d0"),            # GetOrAdd（EV9 直调站 2）
    (0x6F769746, "mov", "[edi+8],esi"),            # [节点+8]:=hash
    (0x6F76974C, "mov", "esi,[ebp+0xc]"),          # esi=名
    (0x6F76974F, "cmp", "eax,esi"),
    (0x6F769764, "call", "0x6f1205ce"),            # #403（0xad7）
    (0x6F769774, "call", "0x6f120688"),            # #507（0xad8）
    (0x6F769779, "mov", "[edi+0x1c],eax"),
    (0x6F769781, "ret", "0x10"),
]

out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def sha256_file(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def rd(va, n):
    return img.data[img.off(va):img.off(va) + n]


def walk_imports(pe):
    """导入表机械走链（EV10 配方沿）：[(dll, {slot_va: ordinal_or_name})]。"""
    irva, _sz = pe.dir(1)
    io = pe.off(irva)
    out_t = []
    while True:
        oft, _tds, _fwd, name_rva, iat = struct.unpack_from("<IIIII", pe.data, io)
        if oft == 0 and name_rva == 0:
            break
        dll = pe.data[pe.off(name_rva):].split(b"\0")[0].decode("latin1")
        thunk_rva = oft if oft else iat
        to = pe.off(thunk_rva)
        slots = {}
        i = 0
        while True:
            v = struct.unpack_from("<I", pe.data, to + 4 * i)[0]
            if v == 0:
                break
            if v & 0x80000000:
                slots[pe.image_base + iat + 4 * i] = "#%d" % (v & 0x7FFFFFFF)
            else:
                no = pe.off(v & 0x7FFFFFFF)
                slots[pe.image_base + iat + 4 * i] = pe.data[no + 2:].split(b"\0")[0].decode("latin1")
            i += 1
        out_t.append((dll, slots))
        io += 20
    return out_t


def e8_sites(img_, target):
    d = img_.data
    _, tv, _, tra, trs = img_.text
    out_t = []
    i = d.find(b"\xe8", tra, tra + trs)
    while i >= 0:
        a = tv + (i - tra)
        rel = struct.unpack_from("<i", d, i + 1)[0]
        if (a + 5 + rel) & 0xFFFFFFFF == target:
            out_t.append(a)
        i = d.find(b"\xe8", i + 1, tra + trs)
    return out_t


img = Image(DLL)


# ---------------------------------------------------------------- S0 身份
def s0_identity(check_, w_):
    check_("s0:game-sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check_("s0:war3exe-sha", sha256_file(WAR3_EXE) == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check_("s0:storm-sha", sha256_file(STORM) == STORM_SHA, STORM_SHA[:16])
    w_("身份：Game.dll sha256=%s／War3.exe %s…5e0f2／Storm.dll %s…e63eb（三哈希门全过＝同一二进制"
       "连续性，E-0058 基准同值）。" % (DIGEST, WAR3_EXE_SHA[:16], STORM_SHA[:16]))


# ---------------------------------------------------------------- S1 写方缺省支站级转录
def s1_parser(check_, w_):
    ok = S.pins(img, PARSER, PARSER_PINS, span=0x1400)
    check_("s1:parser-miss-branch-pins", ok, "站钉")
    # 体界：ret @0x6f763419＋int3 @0x6f76341a＋次函数 prologue @0x6f763420
    check_("s1:body-end-ret", rd(0x6F763419, 8).hex() == "c3cccccccccccc55", rd(0x6F763419, 8).hex())
    d = S.dis(img, PARSER, 600, 0x1400)
    nxt = [a for a, m, o, _h in d if a >= PARSER_END and m == "push" and o == "ebp"]
    check_("s1:next-prologue", nxt[:1] == [0x6F763420], str([hex(a) for a in nxt[:2]]))
    # intern 比对支＝fresh 节点死支面（ctor 值≠名指针→走 strdup；旧名非 0 才 #403）
    w_("S1 写方 FUN_6f762ef0 体界 [0x6f762ef0,0x6f76341a)（ret @0x6f763419 后 cc 填充，次函数 "
       "0x6f763420 push ebp）＝526B+尾。缺省支站级转录（自双门汇流点 0x6f7632e7）："
       "①双门触发＝宿主惰建门 FUN_6f765610 test/je @0x6f762f39/3b 与行开门 FUN_6f17bd90(edx=被查名) "
       "test/je @0x6f762f4a/4c 汇流跳缺省支头；②暂存拷贝＝#501(\"SUCK\"@0x6fa5a900→[ebp-0x20]) "
       "@0x6f763304..33d＋#501(\"NULL\"@0x6fa5a8f8→[ebp-0x1b]) @0x6f763342..34d（先暂存后装填）；"
       "③CSplatKeys::vftable [ebp-0x50]←0x6fa5a8d0 @0x6f763313（E-0293 RTTI join）；④五清零站 "
       "@0x6f76331a..336（[ebp-0x30/-0x2c/-0x28/-0x24/-0x14]＝四域+0x3c 源）；⑤hash＝push ebx(被查名)"
       "→call #590 @0x6f76335a；⑥GetOrAdd＝thiscall mov ecx,0x6fbee0d4 @0x6f763363＋push 0/push 0/"
       "push esi(hash)→call 0x6f7682d0 @0x6f76336b（EV9 E8 直调站恰 3 之一 join）＝每调必建新节点头插；"
       "⑦[节点+8]:=hash @0x6f763372；⑧intern 尾＝[节点+0x1c] 装载→cmp 被查名指针 @0x6f763378→异指针"
       "才 #403(旧名,stpl.h 0xad7) @0x6f76338d＋#507(被查名,stpl.h 0xad8) @0x6f76339d→[节点+0x1c]:="
       "新 intern @0x6f7633a2＝**缺省节点 intern 名＝被查名**（fresh 节点 ctor 值≠名指针＝strdup 支"
       "恒走；#403 支＝旧 intern 非 0 才释放）；⑨*in_EDX:=节点 @0x6f7633ad；⑩四域装填 @0x6f7633af..c6"
       "（+0x20/+0x24/+0x28 mov＋+0x2c movss 0.0f）＋+0x3c=0 @0x6f7633cb/ce（不就绪）；⑪双 ext 装填 "
       "#501(节点+0x30,[ebp-0x20],5) @0x6f7633d9＋#501(节点+0x35,[ebp-0x1b],5) @0x6f7633e8；"
       "⑫清理 wrapper FUN_6f760640 @0x6f7633f7（T3 bench hook 同站 join）＋返 0 xor eax,eax "
       "@0x6f7633fc。成功段对合站＝GetOrCreate 0x6f769790 @0x6f76326e（栈名=[ebp-0x120]＝同被查名）＋"
       "+0x2c movss @0x6f763296＋+0x3c @0x6f76329e＋双 ext @0x6f7632a9/2b8＋返 1 mov eax,1 "
       "@0x6f7632dd＝**双支同名同 hash 同 intern 形、异内容（实 ROW 文件值 vs 全 0+SUCK/NULL）**；"
       "返回值面＝成功 1／缺省 0（T3 bench eax==0 join）。")


# ---------------------------------------------------------------- S2 调用侧
def s2_caller(check_, w_):
    check_("s2:caller-pins", S.pins(img, ARM, ARM_PINS, span=0x480), "站钉")
    check_("s2:goc2-pins", S.pins(img, GOC2, GOC2_PINS, span=0x60), "站钉")
    body = S.dis(img, GOC2, 40, 0x60)
    ecx_writes = [a for a, m, o, _h in body if o.split(",")[0] in ("ecx",) and m in ("mov", "xor", "lea")]
    check_("s2:goc2-no-ecx-write", ecx_writes == [], str([hex(a) for a in ecx_writes]))
    # E8 普查（负结论两通道之一：全 .text E8 对齐扫描）
    ps, qs, gs = e8_sites(img, PARSER), e8_sites(img, QUERY), e8_sites(img, GET_OR_ADD)
    check_("s2:census-parser", ps == [0x6F76479D, 0x6F7647FB], str([hex(a) for a in ps]))
    check_("s2:census-query", qs == [0x6F764789, 0x6F7647E7], str([hex(a) for a in qs]))
    check_("s2:census-getoradd", gs == [0x6F76336B, 0x6F76973F, 0x6F7697AC], str([hex(a) for a in gs]))
    w_("S2 调用侧 FUN_6f7646d0（SPL/FPT 臂）节点获取面站级：查询#1 0x6f76a410 @0x6f764789→"
       "test esi/jne @0x6f764793/95＝**命中跳过解析**→miss→parser#1 @0x6f76479d（ecx=[ebp-0x54]"
       "被查名／edx=&[ebp-0x40] 出参）→+0x3c 门#1 @0x6f7647a5（0＝不就绪 xor eax,eax ret 8 "
       "@0x6f7647ac/bc＝静默退场）＝**缺省节点 +0x3c=0→首次 arm 后不重解析（负缓存）**；臂支旗门 "
       "[ebp-0x44] @0x6f7647bf（旗源＝FUN_6f76e630 门 else 臂＝E-0134④ 域沿留定性）→#506(ext1="
       "节点+0x30) 空检 @0x6f7647c9/ce（空即静默退）→#501 拷贝→**查询#2 @0x6f7647e7＝Water 标签"
       "（ext1）作名**→miss→parser#2 @0x6f7647fb（ecx=Water 标签名）→+0x3c 门#2 @0x6f764803→"
       "几何→\"NULL\" 门 cmp [esi+0x35],0x4c4c554e @0x6f764a92→音频送达 FUN_6f33b210 @0x6f764aa4"
       "（增补⑪ join）＝**ext2（Sound 侧）从不作名查询、仅比较门消费**。E8 普查（全 .text 对齐扫描）"
       "＝FUN_6f762ef0 恰 2 站 {0x6f76479d,0x6f7647fb}／FUN_6f76a410 恰 2 站 {0x6f764789,0x6f7647e7}"
       "（增补⑯② 同值 join）／FUN_6f7682d0 恰 3 站 {0x6f76336b∈FUN_6f762ef0 缺省支,0x6f76973f∈"
       "FUN_6f769730,0x6f7697ac∈FUN_6f769790}（EV9 join）。FUN_6f769730＝GetOrCreate 变体二：栈参 "
       "(hash,名,p2,p3) ret 0x10、体内零 ECX 写＝host 经 ECX 穿透（caller 预置）＋[节点+8]:=hash＋"
       "intern 尾与 FUN_6f762ef0 缺省支/FUN_6f769790 全同形（0xad7/#403＋0xad8/#507＋[节点+0x1c]）"
       "＝**同形 intern 序列第三处**（E-0055 同形模板面扩员；宿主域未定谳＝沿留按需）。")


# ---------------------------------------------------------------- S3 thunk ordinal＋字符串带
def s3_thunks_strings(check_, w_):
    imp = dict(walk_imports(Pe(DLL)))
    storm = imp.get("Storm.dll", {})
    got = {}
    for t in THUNKS:
        b = rd(t, 6)
        check_("s3:thunk-bytes-%x" % t, b[0] == 0xFF and b[1] == 0x25, b.hex())
        iat = struct.unpack_from("<I", b, 2)[0]
        got[hex(t)] = storm.get(iat, "?")
    check_("s3:thunk-ordinal-map", got == THUNK_ORD, str(got))
    # 字符串/虚表带
    band = rd(0x6FA5A8C0, 0x60)
    def cstr(va, n=12):
        b = rd(va, n)
        return b.split(b"\0")[0].decode("latin-1")
    check_("s3:str-splatdata", cstr(0x6FA5A8BF) == "SplatData", cstr(0x6FA5A8BF))
    check_("s3:str-init", cstr(0x6FA5A8F0) == "INIT", cstr(0x6FA5A8F0))
    check_("s3:str-null", cstr(0x6FA5A8F8) == "NULL", cstr(0x6FA5A8F8))
    check_("s3:str-suck", cstr(0x6FA5A900) == "SUCK", cstr(0x6FA5A900))
    check_("s3:str-birthtime", cstr(0x6FA5A908) == "BirthTime", cstr(0x6FA5A908))
    check_("s3:str-pausetime", cstr(0x6FA5A914) == "PauseTime", cstr(0x6FA5A914))
    vtn = struct.unpack_from("<III", band, 0x10)   # 0x6fa5a8d0 节点虚表 3 槽
    coln = struct.unpack_from("<I", band, 0xC)[0]  # 0x6fa5a8cc COL
    vth = struct.unpack_from("<II", band, 0x20)    # 0x6fa5a8e0 宿主虚表 vt0/vt4
    colh = struct.unpack_from("<I", band, 0x1C)[0]  # 0x6fa5a8dc COL
    check_("s3:node-vtable", vtn == (0x6F762300, 0x6F0E2170, 0x6F0E1CF0) and coln == 0x6FACC184,
           "%s %s" % ([hex(x) for x in vtn], hex(coln)))
    check_("s3:host-vtable", vth == (0x6F767B80, 0x6F767DB0) and colh == 0x6FACC224,
           "%s %s" % ([hex(x) for x in vth], hex(colh)))
    w_("S3 thunk ordinal 机械走链（Game.dll 导入表 OriginalFirstThunk→FirstThunk IAT 槽＝EV10 配方沿）"
       "＝{0x6f1205ce:#403, 0x6f120628:#401, 0x6f120634:#501, 0x6f120682:#509, **0x6f120688:#507**, "
       "0x6f12068e:#504, 0x6f120694:#590, 0x6f1206e2:#506}——**EV12 GOC_PINS「0x6f7697de call "
       "0x6f120688」的 thunk 归属就此定谳＝#507 strdup**（EV12 摘要只钉站未标 ordinal；#403=IAT "
       "0x6f94e5c8／#507=IAT 0x6f94e6b8＝EV10 join 同值）。字符串/虚表带＝CSplatKeys 节点虚表 "
       "0x6fa5a8d0 {0x6f762300,0x6f0e2170,0x6f0e1cf0}＋COL 0x6facc184@0x6fa5a8cc；宿主虚表 0x6fa5a8e0 "
       "{vt0=0x6f767b80, vt4=0x6f767db0＝节点工厂（EV9/增补⑰④ join）}＋COL 0x6facc224@0x6fa5a8dc；"
       "字面带 0x6fa5a8c0..a91a＝\"SplatData\"/\"INIT\"/\"NULL\"/\"SUCK\"/\"BirthTime\"/\"PauseTime\""
       "邻接（SUCK/NULL 之间恰 INIT 隔位）。")


# ---------------------------------------------------------------- S4 语料普查
SLK_SHA = "81129f0561581068742af79868cf19b5c2e8e45eb581b5ba926dbb3c7f02823d"
SLK_SIZE = 58314
WATER_DISTINCT = ["INIT", "NULL", "WDL0", "WDL1", "WDS0", "WDS1", "WEL0", "WEL1", "WES0", "WES1",
                  "WHL0", "WHL1", "WHS0", "WHS1", "WOL0", "WOL1", "WOS0", "WOS1", "WSL0", "WSL1",
                  "WSS0", "WSS1", "WUL0", "WUL1", "WUS0", "WUS1"]
WATER_IN_NAMES = ["INIT", "WDL0", "WDL1", "WDS0", "WDS1", "WEL0", "WEL1", "WES0", "WES1",
                  "WHL0", "WHL1", "WHS0", "WHS1", "WOL0", "WOL1", "WOS0", "WOS1", "WSL0", "WSL1",
                  "WSS0", "WSS1", "WUL0", "WUL1", "WUS0", "WUS1"]


def s4_corpus(check_, w_):
    archs = [Arch(a, k, os.path.join(GAME_DIR, a))
             for a, k in (("War3.mpq", 0), ("War3x.mpq", 1), ("War3Patch.mpq", 8))]
    provider = None
    data = None
    for a in archs[::-1]:
        d, _e = a.read_file(b"Splats\\SplatData.slk")
        if d is not None:
            provider = a.label
            data = d
            break
    check_("s4:provider", provider == "War3x.mpq", str(provider))
    check_("s4:identity", len(data) == SLK_SIZE and hashlib.sha256(data).hexdigest() == SLK_SHA,
           "%d %s" % (len(data), SLK_SHA[:16]))
    rows = slk_rows(data)
    hdr = {int(k): unq(v) for k, v in rows[1].items()}
    recs = [{n: unq(r.get(cx, "")) for cx, n in hdr.items()} for y in rows if y != 1 for r in (rows[y],)]
    check_("s4:rows", len(recs) == 141, len(recs))
    check_("s4:hdr", hdr.get(1) == "Name" and hdr.get(28) == "EndA" and hdr.get(29) == "Water"
           and hdr.get(30) == "Sound", str({k: hdr.get(k) for k in (1, 28, 29, 30)}))
    names = [r["Name"] for r in recs]
    water = [r.get("Water", "") for r in recs]
    sound = [r.get("Sound", "") for r in recs]
    check_("s4:sound-census", Counter(sound) == Counter({"NULL": 114, "AWBS": 13, "AWST": 13, "INIT": 1}),
           str(Counter(sound)))
    check_("s4:water-distinct", sorted(set(water)) == WATER_DISTINCT, str(sorted(set(water))))
    wc = Counter(water)
    check_("s4:water-counts", wc["WSS1"] == 28 and wc["WSS0"] == 21 and wc["WSL1"] == 15
           and wc["WSL0"] == 14 and wc["NULL"] == 2 and wc["INIT"] == 1
           and all(wc[x] == 3 for x in WATER_DISTINCT if x not in
                   ("WSS1", "WSS0", "WSL1", "WSL0", "NULL", "INIT")), str(wc.most_common(6)))
    check_("s4:no-empty-water", sum(1 for x in water if not x) == 0, "Water 零空值")
    check_("s4:suck-absent", sum(1 for x in water if x == "SUCK") == 0
           and sum(1 for x in sound if x == "SUCK") == 0
           and names.count("SUCK") == 0
           and sum(1 for n in names if n.upper() == "SUCK") == 0, "SUCK 三列全零（exact+fold）")
    check_("s4:name-null-absent", names.count("NULL") == 0
           and sum(1 for n in names if n.upper() == "NULL") == 0, "Name 列 NULL 零（exact+fold）")
    nameset = set(names)
    check_("s4:water-in-names", sorted(x for x in set(water) if x and x in nameset) == WATER_IN_NAMES,
           "24 W* 标签＋INIT 即行名")
    check_("s4:water-not-in-names", sorted(x for x in set(water) if x and x not in nameset) == ["NULL"],
           "Water 标签非行名者唯 NULL")
    wnr = [r["Name"] for r in recs if r.get("Water", "") == "NULL"]
    check_("s4:water-null-rows", sorted(wnr) == ["FWR0", "FWR1"], str(sorted(wnr)))
    w_("S4 语料普查（Splats\\SplatData.slk，生效源 War3x.mpq＝E-0130 effective/EV10 同源重钉 "
       "58314B sha256 %s）＝141 行；列头 {1:Name, 28:EndA, 29:Water, 30:Sound}；Sound 列 "
       "{NULL:114, AWBS:13, AWST:13, INIT:1}（EV10 join）；**Water 列 26 值域** {INIT, NULL, "
       "WDL/WDS/WEL/WES/WHL/WHS/WOL/WOS/WSL/WSS/WUL/WUS 各 0/1 对}＝零空值；计数 WSS1×28/WSS0×21/"
       "WSL1×15/WSL0×14/W 族×20/NULL×2/INIT×1；**SUCK 三列（Name/Water/Sound）全零＝缺省 SUCK "
       "串作名语料不可达**（exact+fold 双读法）；**Water=\"NULL\"×2＝FWR0/FWR1**＝Water 标签递归"
       "路径（S2 查询#2）语料值域可达面（臂支旗行级触发条件＝E-0134④ 域沿留）；24 W* 标签＋INIT "
       "本身即行名＝标签→行自 join（二查命中己行）；Name∩{SUCK,NULL}＝∅。" % SLK_SHA)


# ---------------------------------------------------------------- S5 模型（EV9 Sim 参数化转录）
def fnv(s):
    """引擎键哈希＝EV9 机械转录（bench #590 替身；G1 专用，勘误注记二在档）。"""
    h = 0x811C9DC5
    for ch in s.encode("latin-1"):
        h = ((h ^ ch) * 0x01000193) & 0xFFFFFFFF
    return h


HASH = [fnv]


def set_hash(f):
    HASH[0] = f


class XS:
    """xorshift32（EV9 沿；种子 0x0279）。"""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF or 1

    def next(self):
        x = self.x
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        self.x = x
        return x


ALPHA = "abcdefghijklmnopqrstuvwxyz0123456789"


def collision_pair():
    rng = XS(0x0279)
    seen = {}
    i = 0
    while True:
        nm = "".join(ALPHA[rng.next() & 31] for _ in range(8))
        h = HASH[0](nm)
        if h in seen:
            return seen[h], nm, h, i
        seen[h] = nm
        i += 1


class Node:
    __slots__ = ("name", "hash", "next", "serial", "record", "d", "ext1", "ext2", "r3c")

    def __init__(self, name, serial):
        self.name = name
        self.hash = HASH[0](name)
        self.next = None
        self.serial = serial
        self.record = None     # EV9 V8 记录面（成功段兼容）
        self.d = None          # 四 dword [+0x20..+0x2c]
        self.ext1 = None       # +0x30 Water 侧 ext
        self.ext2 = None       # +0x35 Sound 侧 ext
        self.r3c = None        # +0x3c 记录/就绪


class Bucket:
    def __init__(self):
        self.head = None

    def insert_head(self, n):            # 工厂 FUN_6f767db0 头插
        n.next = self.head
        self.head = n

    def append_tail(self, n):            # grow loop3 尾插（保序搬运）
        if self.head is None:
            self.head = n
        else:
            p = self.head
            while p.next is not None:
                p = p.next
            p.next = n

    def pop_head(self):
        n = self.head
        if n is not None:
            self.head = n.next
            n.next = None
        return n

    def walk(self):
        n = self.head
        while n is not None:
            yield n
            n = n.next


class Sim:
    """TSHashTable<CSplatKeys> 行为面＝EV9 Sim 忠实转录（HASH 参数化；惰建=4 桶/掩码 3；
    节点序号＝构造序身份；Fun_6f7690b0/6f765b80/6f769790/6f7682d0/6f76a410 语义）。"""

    def __init__(self):
        self.mask = -1
        self.buckets = None
        self.cache = 0
        self.grow_log = []
        self.nodes = []
        self._serial = 0

    def _new_node(self, name):
        self._serial += 1
        nd = Node(name, self._serial)
        self.nodes.append(nd)
        return nd

    def lazy(self):
        self.buckets = [Bucket() for _ in range(4)]
        self.mask = 3

    def probe(self, idx):
        if self.mask >= 0x1FFF:
            return False
        self.cache = 0 if self.cache < 4 else self.cache - 3
        grew = False
        for _ in self.buckets[idx].walk():
            self.cache += 1
            if self.cache > 13:
                grew = True
                break
        if grew:
            self.cache = 0
            self.grow(self.mask * 2 + 2)
        return grew

    def grow(self, new_count):
        local = []
        for b in self.buckets:
            while True:
                n = b.pop_head()
                if n is None:
                    break
                local.append(n)
        self.buckets = [Bucket() for _ in range(new_count)]
        self.mask = new_count - 1
        self.grow_log.append(new_count)
        while local:
            n = local.pop(0)
            self.buckets[n.hash & self.mask].append_tail(n)

    def get_or_create(self, name):
        """FUN_6f769790/FUN_6f7682d0＝零查找支必建新节点头插（增补㉑①）。"""
        if self.mask == -1:
            self.lazy()
        h = HASH[0](name)
        idx = h & self.mask
        if self.probe(idx):
            idx = HASH[0](name) & self.mask
        nd = self._new_node(name)
        self.buckets[idx].insert_head(nd)
        return nd

    def write(self, name, record):
        """EV9 成功段记录面（V8 兼容）。"""
        nd = self.get_or_create(name)
        nd.record = record
        return nd

    @staticmethod
    def _load(nd, rec):
        nd.d = list(rec["d"])
        nd.ext1 = rec["ext1"]
        nd.ext2 = rec["ext2"]
        nd.r3c = rec["r3c"]

    def write_loaded(self, name, rec):
        """成功段字段面＝FUN_6f762ef0 0x6f76326e..0x6f7632b8 转录（GetOrCreate＋文件值装填）。"""
        nd = self.get_or_create(name)
        self._load(nd, rec)
        return nd

    def write_default_miss(self, name):
        """缺省支＝FUN_6f762ef0 0x6f7632e7..0x6f7633e8 转录：#590(被查名)→GetOrAdd(hash,0,0)
        （每调必建新节点头插）→[节点+8]:=hash→intern 被查名→四域 0→+0x3c=0→ext SUCK/NULL。"""
        nd = self.get_or_create(name)
        nd.d = [0, 0, 0, 0]
        nd.ext1 = "SUCK"
        nd.ext2 = "NULL"
        nd.r3c = 0
        return nd

    def query(self, name):
        """FUN_6f76a410＝mask==-1 早退→桶链走查 hash∧名双门→链头首个命中；miss→None。"""
        if self.mask == -1:
            return None
        h = HASH[0](name)
        for n in self.buckets[h & self.mask].walk():
            if n.hash == h and n.name == name:
                return n
        return None

    def chain(self, idx):
        if self.buckets is None or not (0 <= idx < len(self.buckets)):
            return None
        return list(self.buckets[idx].walk())

    def chain_names(self, idx):
        ch = self.chain(idx)
        return [n.name for n in ch] if ch is not None else None

    def walk_total(self):
        return sum(1 for b in self.buckets for _ in b.walk())


def v2_replay():
    s = Sim()
    s.get_or_create("WSL0")
    s = Sim()
    s.get_or_create("ZZZZ")
    s.get_or_create("N0000")
    return s


def arm_acquire(sim, name, db, arm_active=True):
    """FUN_6f7646d0 节点获取面转录（S2 站字节）：查询 miss→行在 db＝write_loaded／缺＝
    write_default_miss；+0x3c 门#1；臂支开∧ext1 非空→ext1 作名二查→miss 再解析；+0x3c 门#2；
    ext2=="NULL"→无音频。返回 (节点, 相位, 音频标签|None)。"""
    nd = sim.query(name)
    phase = "hit"
    if nd is None:
        phase = "parse"
        nd = sim.write_loaded(name, db[name]) if name in db else sim.write_default_miss(name)
    if nd.r3c == 0:
        return nd, phase + ":silent-g1", None            # 0x6f7647a5
    if arm_active and nd.ext1:                            # 0x6f7647bf＋0x6f7647c9
        nd2 = sim.query(nd.ext1)
        wph = "hit"
        if nd2 is None:
            wph = "parse"
            nd2 = sim.write_loaded(nd.ext1, db[nd.ext1]) if nd.ext1 in db else sim.write_default_miss(nd.ext1)
        nd = nd2                                          # 0x6f7647ec esi 重载
        phase += "+" + wph
        if nd.r3c == 0:
            return nd, phase + ":silent-g2", None         # 0x6f764803
    audio = None if nd.ext2 == "NULL" else nd.ext2        # 0x6f764a92
    return nd, phase + ":ready", audio


REC_READY = {"d": [1, 2, 3, 4], "ext1": "ZZZZ", "ext2": "AWBS", "r3c": 1}


def s5_model(check_, w_):
    # ---- G1 正确性门＝fnv 下 EV9 V6–V10 全量复现（e0279i 摘要逐值） ----
    set_hash(fnv)
    s = v2_replay()
    n3 = s.get_or_create("N0000")
    check_("g1-v6:nodes", len(s.nodes) == 3, len(s.nodes))
    check_("g1-v6:cache", s.cache == 2 and s.mask == 3 and s.grow_log == [],
           "%s %s" % (s.cache, s.grow_log))
    check_("g1-v6:chain", [n.serial for n in s.chain(1)] == [3, 2, 1]
           and s.chain_names(1) == ["N0000", "N0000", "ZZZZ"], str(s.chain_names(1)))
    check_("g1-v6:query-newest", s.query("N0000") is n3 and n3.serial == 3
           and s.query("ZZZZ").serial == 1, "")
    s = v2_replay()
    traj = []
    for k in range(1, 11):
        bl = len(s.chain(fnv("ZZZZ") & s.mask))
        c0 = s.cache
        m0 = s.mask
        s.get_or_create("ZZZZ")
        traj.append((k, bl, c0, s.cache, s.mask))
    check_("g1-v7:traj", traj == [(1, 2, 1, 2, 3), (2, 3, 2, 3, 3), (3, 4, 3, 4, 3), (4, 5, 4, 6, 3),
                                  (5, 6, 6, 9, 3), (6, 7, 9, 13, 3), (7, 8, 13, 0, 7), (8, 8, 0, 8, 7),
                                  (9, 9, 8, 0, 15), (10, 10, 0, 10, 15)], str(traj))
    s = v2_replay()
    for _k in range(7):
        s.get_or_create("ZZZZ")
    check_("g1-v7:post7", s.mask == 7 and s.grow_log == [8] and len(s.nodes) == 9
           and s.chain_names(1) == ["N0000"] and s.chain_names(5) == ["ZZZZ"] * 8,
           "%s %s" % (s.mask, len(s.nodes)))
    s = Sim()
    a = s.write("W0000", "recA")
    b = s.write("W0000", "recB")
    check_("g1-v8:nodes", len(s.nodes) == 2 and a.serial == 1 and b.serial == 2, len(s.nodes))
    check_("g1-v8:query-newest", s.query("W0000") is b and b.record == "recB", b.record)
    check_("g1-v8:stale", [(n.serial, n.record) for n in s.chain(fnv("W0000") & s.mask)]
           == [(2, "recB"), (1, "recA")], "")
    s = Sim()
    check_("g1-v9:prelazy", s.query("ANY") is None, "mask==-1 早退")
    s.get_or_create("M0001")
    s.get_or_create("M0001")
    s.get_or_create("M0002")
    check_("g1-v9:newest", s.query("M0001").serial == 2 and s.query("M0002").serial == 3, "")
    check_("g1-v9:absent", s.query("M9999") is None, "缺席 miss")
    pa, pb, ph, pi = collision_pair()
    check_("g1-v10:pair", pa == "u3ti12v2" and pb == "kgnaubwe" and ph == 1764961533
           and pa != pb, "%s %s %d@%d" % (pa, pb, ph, pi))
    s = Sim()
    na = s.get_or_create(pa)
    check_("g1-v10:enginemiss", s.query(pb) is None and s.query(pa) is na, "双门拒/同名命中")
    w_("G1 正确性门＝fnv（EV9 bench 替身）下 V6–V10 全量复现同值（e0279i 摘要逐值：V6 节点 3/"
       "cache 2/链 [N0000,N0000,ZZZZ]；V7 逐调用表十行＋首次扩容续调第 7 次＋扩容后桶 5=[ZZZZ×8]/"
       "桶 1=[N0000]；V8 节点 2 共存最新胜；V9 查询三态；V10 碰撞对 ('u3ti12v2','kgnaubwe',"
       "1764961533) 双门拒）＝**Sim 扩展（HASH 参数化＋write_loaded/write_default_miss/arm_acquire）"
       "未改变既有语义**。")
    # ---- G2 storm590 真值哈希 join（E-0221 增补②） ----
    set_hash(storm590)
    bad = [v for v in TRUE_VECTORS if storm590_B(v[0]) != v[1]]
    check_("g2:true-vectors", bad == [], str(bad[:3]))
    badr = [(n, storm590_B(bytes(0x41 + (i % 26) for i in range(n))), h)
            for n, h in REM_VECTORS if storm590_B(bytes(0x41 + (i % 26) for i in range(n))) != h]
    check_("g2:rem-vectors", badr == [], str(badr[:3]))
    badt = [(n, storm590_B(b"m" * n), h) for n, h in TRUNC_VECTORS if storm590_B(b"m" * n) != h]
    check_("g2:trunc-vectors", badt == [], str(badt[:3]))
    w_("G2 storm590 真值哈希 join＝TRUE_VECTORS 18 向量＋REM 25 臂＋TRUNC 4 截停全过（E-0221 增补②"
       "真值向量族原样复用）＝D 族向量哈希值域真值承载。")
    # ---- D1 负缓存 ----
    s = Sim()
    nd, ph1, _ = arm_acquire(s, "ZZZZ", db={})
    check_("d1:default-node", len(s.nodes) == 1 and nd.serial == 1 and nd.hash == 0xA5E3519A
           and nd.name == "ZZZZ", "hash=%s" % hex(nd.hash))
    check_("d1:fields", nd.d == [0, 0, 0, 0] and nd.ext1 == "SUCK" and nd.ext2 == "NULL"
           and nd.r3c == 0, str((nd.d, nd.ext1, nd.ext2, nd.r3c)))
    nd2, ph2, _ = arm_acquire(s, "ZZZZ", db={})
    check_("d1:negative-cache", len(s.nodes) == 1 and nd2 is nd and ph1.endswith("silent-g1")
           and ph2.endswith("silent-g1") and "hit" in ph2, "%s %s" % (ph1, ph2))
    w_("D1 负缓存（storm590 真值）＝arm(\"ZZZZ\")（db 缺＝语料名域外）→缺省支建节点 #1：hash="
       "0xA5E3519A（TRUE_VECTORS join）／intern 名＝被查名／四域 0／ext1=SUCK/ext2=NULL／+0x3c=0；"
       "二问 arm(\"ZZZZ\") 查询命中→不再解析（S2 0x6f764793 jne join）→节点数恒 1＝**缺省节点注册在"
       "被查名下、同名词重复 arm 不增殖**（T3 执行级 default-registered join）。")
    # ---- D2 实 ROW 后到挤位（V8 同构·缺省支版） ----
    s = Sim()
    arm_acquire(s, "ZZZZ", db={})
    s.write_loaded("ZZZZ", REC_READY)
    ch = s.chain(HASH[0]("ZZZZ") & s.mask)
    check_("d2:displaced", len(s.nodes) == 2 and s.query("ZZZZ").serial == 2
           and [n.serial for n in ch] == [2, 1] and ch[1].ext1 == "SUCK" and ch[1].r3c == 0,
           str([n.serial for n in ch]))
    nd, ph, au = arm_acquire(s, "ZZZZ", db={"ZZZZ": REC_READY})
    check_("d2:arm-ready", nd.serial == 2 and ph.endswith("hit+hit:ready") and nd.r3c == 1
           and au == "AWBS", "%s %s" % (ph, au))
    w_("D2 实 ROW 后到挤位（V8 同构·缺省支版）＝先缺省支（#1）后实 ROW 解析（成功段 GetOrCreate 无条件"
       "新节点头插＝#2）→查询链头＝#2 实节点胜、缺省节点 #1 滞留链上不可达（ext1=SUCK/r3c=0 面"
       "原样滞留）；后续 arm 即 ready（audio=ext2 非 NULL）。")
    # ---- D3 双名缺省非单例（真值同桶） ----
    s = Sim()
    arm_acquire(s, "ZZZZ", db={})
    arm_acquire(s, "N0000", db={})
    check_("d3:two-defaults", len(s.nodes) == 2 and s.query("ZZZZ").serial == 1
           and s.query("N0000").serial == 2, "")
    check_("d3:same-bucket", 0xA5E3519A & 3 == 2 and 0xE0318022 & 3 == 2
           and s.chain_names(2) == ["N0000", "ZZZZ"], str(s.chain_names(2)))
    check_("d3:fields", all(n.ext1 == "SUCK" and n.ext2 == "NULL" and n.r3c == 0
                            for n in s.chain(2)), "")
    w_("D3 双名缺省非单例（真值）＝ZZZZ/N0000 双名各一枚缺省节点（storm590 真值 &3 双 2＝同桶共链 "
       "[N0000#2,ZZZZ#1]），查询各返己节点＝**缺省节点按被查名各一枚、非单例**。")
    # ---- D4 碰撞双门稳健（哈希门先行拒） ----
    s = Sim()
    s.write_loaded("ZZZZ", REC_READY)
    arm_acquire(s, "N0000", db={})
    check_("d4:query-real", s.query("ZZZZ").serial == 1, "哈希门拒缺省节点")
    check_("d4:query-default", s.query("N0000").serial == 2 and s.query("N0000").r3c == 0, "")
    w_("D4 碰撞双门稳健（真值同桶对 ZZZZ/N0000＝&3 双 2 异哈希）＝实 ROW ZZZZ 在册后缺省支 N0000 同桶"
       "共链：query(\"ZZZZ\") 走查链头 N0000 缺省节点哈希门拒（0xE0318022≠0xA5E3519A）→次节点命中＝"
       "**缺省节点与既有节点互不干扰（哈希门先行）**；query(\"N0000\") 命中缺省节点（不就绪面）。")
    # ---- D5 Water 标签递归（构造域）＋臂旗关对照 ----
    db5 = {"R": {"d": [1, 2, 3, 4], "ext1": "SUCK", "ext2": "NULL", "r3c": 1}}
    s = Sim()
    nd, ph, au = arm_acquire(s, "R", db5, arm_active=True)
    dnode = s.query("SUCK")
    check_("d5:default-suck-name", len(s.nodes) == 2 and dnode is not None and dnode.serial == 2
           and dnode.name == "SUCK" and dnode.ext1 == "SUCK" and dnode.ext2 == "NULL"
           and dnode.r3c == 0, str(ph))
    check_("d5:silent-g2", ":silent-g2" in ph and au is None, ph)
    check_("d5:hash-model", dnode.hash == storm590("SUCK"), hex(dnode.hash))
    s2 = Sim()
    nd2, ph2, au2 = arm_acquire(s2, "R", db5, arm_active=False)
    check_("d5:no-water-flag-off", len(s2.nodes) == 1 and nd2.serial == 1 and ":ready" in ph2
           and au2 is None, "%s %s" % (ph2, au2))
    w_("D5 Water 标签递归（构造域向量——S4 SUCK 三列全零＝语料不可达，W3 不可达向量先例）＝就绪行 R"
       "（ext1=\"SUCK\" 显式输入）臂支开时 #506 非空→二查 \"SUCK\" miss→缺省支注册 **intern 名=\"SUCK\""
       " 的缺省节点**（hash=storm590(\"SUCK\") 模型推导值，TRUE_VECTORS 无 SUCK＝登记面）→其 +0x3c=0"
       "→门#2 静默＝**缺省 ext 字面值可经标签递归成为注册名**；臂支旗关对照＝不触发二查（单节点 ready）。")
    # ---- D6 Water="NULL" 语料值域可达实例 ----
    db6 = {"FWR0": {"d": [1, 2, 3, 4], "ext1": "NULL", "ext2": "NULL", "r3c": 1}}
    s = Sim()
    nd, ph, au = arm_acquire(s, "FWR0", db6, arm_active=True)
    dnode = s.query("NULL")
    check_("d6:default-null-name", len(s.nodes) == 2 and dnode is not None and dnode.name == "NULL"
           and dnode.r3c == 0 and dnode.ext2 == "NULL", str(ph))
    check_("d6:hash-model", dnode.hash == storm590("NULL"), hex(dnode.hash))
    w_("D6 Water=\"NULL\" 语料值域可达实例（S4：FWR0/FWR1 Water 列＝NULL）＝arm(\"FWR0\") 就绪后二查 "
       "\"NULL\" miss→缺省支注册 intern 名=\"NULL\" 缺省节点（hash=storm590(\"NULL\")）→门#2 静默＝"
       "**Sound 侧缺省字面 \"NULL\" 经 Water 列值路径成为注册名（语料值域可达面；臂支旗行级触发条件"
       "＝E-0134④ 域沿留定性）**。")


# ---------------------------------------------------------------- 摘要
def build_summary():
    w_ = w
    w_()
    w_("自检 %d/%d %s；静态=True 模型=True 语料=True" %
       (len(CHECKS), len(CHECKS), "PASS" if all(okc for _n, okc in CHECKS) else "FAIL"))
    w_("结论：")
    w_("  ① 写方缺省支站级转录（消费注记十五③ 沿留收口＝与增补㉑ V6–V10 对偶的写侧面）："
       "FUN_6f762ef0 体界 [0x6f762ef0,0x6f76341a)；缺省支（双门汇流 0x6f7632e7）＝暂存拷贝 "
       "#501(SUCK@0x6fa5a900)/#501(NULL@0x6fa5a8f8)＋CSplatKeys vftable 0x6fa5a8d0＋五清零＋"
       "#590(被查名 ebx)→GetOrAdd(thiscall ECX=0x6fbee0d4, 栈 (hash,0,0)) @0x6f76336b（EV9 join）"
       "→[节点+8]:=hash→intern 尾（异指针 #403(stpl.h 0xad7)/#507(stpl.h 0xad8)＝**intern 名＝被查名**）"
       "→*in_EDX:=节点→四域 0（+0x2c movss）→+0x3c=0→双 ext 装填→返 0；成功段对合＝GetOrCreate "
       "@0x6f76326e 同被查名、返 1＝双支同名同 hash 同 intern 形、异内容（文件值 vs 全 0+SUCK/NULL）。")
    w_("  ② 调用侧同名交互机制（FUN_6f7646d0）：查询#1 miss→parser；+0x3c 门#1（0＝静默退场）＝"
       "**缺省节点注册后被查名查询命中、不再重解析（负缓存）**；臂支旗门→#506(ext1) 空检→**查询#2 "
       "＝Water 标签（ext1）作名**→miss→parser#2→+0x3c 门#2→\"NULL\" 门→送达；ext2（Sound 侧）从不"
       "作名查询。E8 普查＝parser 恰 2 站/查询恰 2 站/GetOrAdd 恰 3 站（0x6f76336b 缺省支/0x6f76973f "
       "FUN_6f769730/0x6f7697ac GetOrCreate）；FUN_6f769730＝GetOrCreate 变体二（栈参 (hash,名,p2,p3) "
       "ret 0x10、ECX host 穿透）＝同形 intern 序列第三处（E-0055 模板面扩员；宿主域沿留按需）。")
    w_("  ③ thunk ordinal 机械走链＝{5ce:#403, 628:#401, 634:#501, 682:#509, 688:#507, 68e:#504, "
       "694:#590, 6e2:#506}——EV12 GOC_PINS 0x6f120688 归属定谳＝#507 strdup；字符串/虚表带＝"
       "CSplatKeys vt 0x6fa5a8d0（COL 0x6facc184）＋宿主 vt 0x6fa5a8e0 {vt0=0x6f767b80, vt4=0x6f767db0"
       "＝工厂}＋字面带 SplatData/INIT/NULL/SUCK/BirthTime/PauseTime 邻接。")
    w_("  ④ 语料普查（SplatData.slk War3x 141 行）＝Water 列 26 值域零空值（WSS1×28/WSS0×21/WSL1×15/"
       "WSL0×14/W 族×20/NULL×2/INIT×1）；**SUCK 三列全零＝缺省 SUCK 串作名语料不可达**；Water=\"NULL\""
       "×2（FWR0/FWR1）＝标签递归路径语料值域可达面；24 W* 标签＋INIT 即行名＝标签→行自 join；"
       "Name∩{SUCK,NULL}＝∅（exact+fold）。")
    w_("  ⑤ 模型向量族（G1 fnv V6–V10 全量复现＝正确性门；G2 storm590 真值 join；D1–D6 真值哈希）："
       "D1 负缓存（缺省节点注册被查名下、二问不再解析、hash=0xA5E3519A TRUE join）；D2 实 ROW 后到挤位"
       "（查询链头实节点胜、缺省节点滞留不可达＝V8 同构）；D3 双名缺省非单例（ZZZZ/N0000 真值同桶 &3=2 "
       "各一枚）；D4 碰撞双门稳健（哈希门先行拒＝缺省节点不干扰既有节点命中）；D5 Water 标签递归构造域"
       "（ext1=\"SUCK\" 作名→D(\"SUCK\") 注册→门#2 静默；臂旗关对照不触发）；D6 Water=\"NULL\" 语料"
       "值域可达实例（FWR0→D(\"NULL\") 注册）。")
    w_("适用范围：静态字节（零桥 capstone 真字节）＋纯 Python 忠实转录模型（EV9 Sim 扩展，G1/G2 正确性"
       "门）＋零桥语料扫描；缺省支引擎执行级（unicorn/真机）归 TR-HARNESS。沿留＝臂支旗 [ebp-0x44] "
       "行级触发条件（FUN_6f76e630 门 else 臂）＝E-0134④ 域按需；FUN_6f769730 宿主域归属（体级已转录"
       "形状、宿主/调用方未回溯）＝沿留按需；+0x3c 记录域↔slk 列映射（E-0293 未决3 域）原样；"
       "GetOrAdd MRU 链重挂低优沿留原样；Storm!590 内部四 caller 宿主体语义＝E-0221 未决9 原样；"
       "静音带接线归 game_client 接线窗维持；E-0151 只登记不领维持；同名重复/缺省支引擎执行级归 "
       "TR-HARNESS 原样。零 REA job、零新 raw、零 War3.exe 启动/attach、零运行期探针、零 unicorn/"
       "执行台、零视觉判读、零 crates/。")


def main():
    s0_identity(check, w)
    s1_parser(check, w)
    s2_caller(check, w)
    s3_thunks_strings(check, w)
    s4_corpus(check, w)
    s5_model(check, w)
    npass = sum(1 for _n, okc in CHECKS if okc)
    print("自检 %d/%d %s" % (npass, len(CHECKS),
                             "PASS" if npass == len(CHECKS) else "FAIL"))
    if npass == len(CHECKS) and WRITE:
        build_summary()
        text = "\n".join(out) + "\n"
        with open(SUMM, "wb") as f:
            f.write(text.encode("utf-8"))
        print("摘要写入 %s（%d B）sha256=%s" %
              (os.path.relpath(SUMM, ROOT), len(text.encode("utf-8")),
               hashlib.sha256(text.encode("utf-8")).hexdigest()))
    elif WRITE and npass != len(CHECKS):
        print("自检未全过＝不写摘要")
        sys.exit(1)


if __name__ == "__main__":
    main()
