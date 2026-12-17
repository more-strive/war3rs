# -*- coding: utf-8 -*-
"""RENDER-SKIRT22-EV 探针（render worldrender 台账 R178）：R177 沿留②（＝R176 沿留①）闭合＝
FUN_6f703240 own-body（42B·fopen 包装体＝失败支走 WESTRING_ERROR_CANTOPEN 错误对话框链）
＋FUN_6f748350 own-body（47B·CliffModel 条目内存计量体＝报表 Cliff/Cliff cache 两行共同
叶供给）＋callee 链 own-body（FUN_6f702890 错误报告体／FUN_6f7028e0 错误对话框体／
FUN_6f701610 双参格式化体／FUN_6f749960 CliffGeoset 实例计量体＋两叶）＋caller 谱归属。

用法：
  python -I evidence/parsers/probe_render_skirt22_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt22_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt22_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝两体 own-body 分析面全库零在档〔R176 增补四十二＝站级引用〕＝空洞＝本刀
补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  ① FUN_6f703240＝[0x6f703240,0x6f70326a) 42B·18 条·裸 ret @0x6f703269·尾 6 int3→
     FUN_6f703270＝fastcall (ecx=文件名, edx=模式)→Storm/CRT fopen IAT [0x6f94e43c]
     (文件名,模式)→FILE*；NULL 支→call FUN_6f702890(ecx='%s: %s', edx=
     'WESTRING_ERROR_CANTOPEN', 栈=文件名)→仍返 0＝**fopen 包装体（开档失败弹错误
     对话框·非致命·调用方判空支为活码）**＝caller E8 恰 5 五宿主（'wb' ×4＋R176 报表
     路由体 'a' ×1）。
  ② FUN_6f702890＝[0x6f702890,0x6f7028d5) 69B·24 条·ret 4＝WESTRING_ERROR 通用错误
     报告体：FUN_6f701610(fmt, arg2, 栈: arg1, buf 0x104, 0x104)→FUN_6f7028e0(buf, 0, 0)；
     FUN_6f7028e0＝[0x6f7028e0,0x6f702994) 180B·58 条·ret 4＝错误对话框体：Storm!501
     拷入 0x800 缓冲→FUN_6f7002c0 WESTRING 展开→FUN_6f704c00 文本规范→caption 0 支
     FUN_6f700320('WESTRING_ERROR',cap,0x3c,0)／非 0 支拷入→hwnd 选择子 0→
     FUN_6f14d670(2)→FUN_6f70a4c0 桩（E9→FUN_6f14d980 MessageBoxA）＝模态对话框。
  ③ FUN_6f748350＝[0x6f748350,0x6f74837f) 47B·22 条·裸 ret @0x6f74837e·尾 1 int3→
     FUN_6f748380＝**CliffModel 条目内存计量体**：0x24（条目自身）＋Σ FUN_6f749960(节点)
     （节点链表头 entry+0x18／首节点 [entry+0x1c]／next [节点+4]·哨兵 ~ptr 负值即
     test/jle 跳过）＝caller E8 恰 2＝FUN_6f730a70 块内 0x24 步数组环 [ebp-8]→报表
     'Cliff' 行＋FUN_6f748310 全局链 node+0x18→报表 'Cliff cache' 行。
  ④ FUN_6f749960＝[0x6f749960,0x6f7499b2) 82B·35 条·裸 ret＝CliffGeoset 实例计量体：
     12×(顶点数[+0x30]+0xc+[+0x40]+法线数[+0x50])＋8×UV 流数[+0x60]＋Σ纹理槽
     FUN_6f7499d0(0x18+8×[槽+0xc])＋Σ绘制组 FUN_6f7499c0(0x18+2×[组+0xc])。
  ⑤ 两体＋callee 链逐句钉值表由机器解码生成（零手抄）；ABI 与计量公式以指令级小解释器
     数值执行对拍（纯 python·零 unicorn/执行台）。
  ⑥ 静态引用普查（R157/R177 十通道配方）＝fopen 包装体宿主三体＋报告体宿主三体全静态引用零
     ＝死码定谳（静态面）；存活候选链 FUN_6f705af0←FUN_6f7032a0（七宿主）。
  ⑥ 静态引用普查（R157/R177 十通道配方）＝fopen 包装体宿主三体＋报告体宿主三体全静态引用零
     ＝死码定谳（静态面）；存活候选链 FUN_6f705af0←FUN_6f7032a0（七宿主）。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt22-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


def pad(va):
    """va 起连续 int3 (0xCC) 字节数。"""
    k = 0
    while rb(va + k, 1) == b"\xcc":
        k += 1
    return k


def cstr(va):
    return rb(va, 96).split(b"\x00")[0]


def iat_name(slot):
    """IAT 槽绑定前 dword＝Hint/Name RVA（按名导入）或 0x8000xxxx（按序数导入→None）。"""
    v = struct.unpack_from("<I", rb(slot, 4), 0)[0]
    if v & 0x80000000:
        return None
    return rb(base + v + 2, 64).split(b"\x00")[0]


def thunk_ordinal(va):
    """`jmp dword ptr [slot]` 桩→槽 dword 低 16 位序数（非序数导入返回 None）。"""
    x = next(md.disasm(rb(va, 8), va))
    if x.mnemonic != "jmp" or "dword ptr [" not in x.op_str:
        return None
    v = struct.unpack_from("<I", rb(int(x.op_str.split("[")[1].rstrip("]"), 16), 4), 0)[0]
    return v & 0xFFFF if v & 0x80000000 else None


sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]


def scan_xrefs(target):
    """E8/E9 rel32＋imm32 三通道全 .text 扫描。"""
    e8 = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE8
          and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target]
    e9 = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE9
          and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == target]
    imm = [sva + i for i in range(len(raw_text) - 4)
           if struct.unpack_from("<I", raw_text, i)[0] == target]
    return e8, e9, imm


def host_extent(site):
    """cc 边界起点→线性解码到 cc 填充带（jmp 不断流·合法早退 ret 非界）。"""
    q = site - sva
    while q > 0 and raw_text[q - 1] != 0xCC:
        q -= 1
    start = sva + q
    ins = {}
    order = []
    va = start
    while va - sva < len(raw_text) and raw_text[va - sva] != 0xCC:
        x = next(md.disasm(rb(va, 16), va, 1), None)
        if x is None:
            break
        ins[x.address] = (x.mnemonic, x.op_str)
        order.append(x.address)
        va += x.size
    return start, va, ins, order


def fmt_sites(lst):
    return "[" + "/".join("%#x" % x for x in lst) + "]"

# ---------- 钉值表（机器解码生成·零手抄） ----------
SEQ_A_fopen_wrap = [
    (0x6F703240, ("push", "esi")),
    (0x6F703241, ("push", "edi")),
    (0x6F703242, ("mov", "edi, ecx")),
    (0x6F703244, ("push", "edx")),
    (0x6F703245, ("push", "edi")),
    (0x6F703246, ("call", "dword ptr [0x6f94e43c]")),
    (0x6F70324C, ("mov", "esi, eax")),
    (0x6F70324E, ("add", "esp, 8")),
    (0x6F703251, ("test", "esi, esi")),
    (0x6F703253, ("jne", "0x6f703267")),
    (0x6F703255, ("push", "edi")),
    (0x6F703256, ("mov", "edx, 0x6fa52ca8")),
    (0x6F70325B, ("mov", "ecx, 0x6f956938")),
    (0x6F703260, ("call", "0x6f702890")),
    (0x6F703265, ("mov", "eax, esi")),
    (0x6F703267, ("pop", "edi")),
    (0x6F703268, ("pop", "esi")),
    (0x6F703269, ("ret", "")),
]
SEQ_B_entry_meter = [
    (0x6F748350, ("push", "ebx")),
    (0x6F748351, ("push", "esi")),
    (0x6F748352, ("mov", "esi, dword ptr [ecx + 0x1c]")),
    (0x6F748355, ("lea", "ebx, [ecx + 0x18]")),
    (0x6F748358, ("push", "edi")),
    (0x6F748359, ("mov", "edi, 0x24")),
    (0x6F74835E, ("test", "esi, esi")),
    (0x6F748360, ("jle", "0x6f748379")),
    (0x6F748362, ("mov", "ecx, esi")),
    (0x6F748364, ("call", "0x6f749960")),
    (0x6F748369, ("add", "edi, eax")),
    (0x6F74836B, ("mov", "ecx, ebx")),
    (0x6F74836D, ("test", "esi, esi")),
    (0x6F74836F, ("cmovne", "ecx, esi")),
    (0x6F748372, ("mov", "esi, dword ptr [ecx + 4]")),
    (0x6F748375, ("test", "esi, esi")),
    (0x6F748377, ("jg", "0x6f748362")),
    (0x6F748379, ("mov", "eax, edi")),
    (0x6F74837B, ("pop", "edi")),
    (0x6F74837C, ("pop", "esi")),
    (0x6F74837D, ("pop", "ebx")),
    (0x6F74837E, ("ret", "")),
]
SEQ_C_err_report = [
    (0x6F702890, ("push", "ebp")),
    (0x6F702891, ("mov", "ebp, esp")),
    (0x6F702893, ("sub", "esp, 0x108")),
    (0x6F702899, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0x6F70289E, ("xor", "eax, ebp")),
    (0x6F7028A0, ("mov", "dword ptr [ebp - 4], eax")),
    (0x6F7028A3, ("mov", "eax, dword ptr [ebp + 8]")),
    (0x6F7028A6, ("push", "esi")),
    (0x6F7028A7, ("push", "0x104")),
    (0x6F7028AC, ("lea", "esi, [ebp - 0x108]")),
    (0x6F7028B2, ("push", "esi")),
    (0x6F7028B3, ("push", "eax")),
    (0x6F7028B4, ("call", "0x6f701610")),
    (0x6F7028B9, ("push", "0")),
    (0x6F7028BB, ("xor", "edx, edx")),
    (0x6F7028BD, ("mov", "ecx, esi")),
    (0x6F7028BF, ("call", "0x6f7028e0")),
    (0x6F7028C4, ("mov", "ecx, dword ptr [ebp - 4]")),
    (0x6F7028C7, ("xor", "ecx, ebp")),
    (0x6F7028C9, ("pop", "esi")),
    (0x6F7028CA, ("call", "0x6f771125")),
    (0x6F7028CF, ("mov", "esp, ebp")),
    (0x6F7028D1, ("pop", "ebp")),
    (0x6F7028D2, ("ret", "4")),
]
SEQ_D_geoset_meter = [
    (0x6F749960, ("push", "esi")),
    (0x6F749961, ("push", "edi")),
    (0x6F749962, ("mov", "edi, ecx")),
    (0x6F749964, ("mov", "edx, dword ptr [edi + 0x50]")),
    (0x6F749967, ("add", "edx, dword ptr [edi + 0x40]")),
    (0x6F74996A, ("mov", "eax, dword ptr [edi + 0x30]")),
    (0x6F74996D, ("mov", "esi, dword ptr [edi + 0xc]")),
    (0x6F749970, ("add", "eax, 0xc")),
    (0x6F749973, ("add", "eax, edx")),
    (0x6F749975, ("lea", "edx, [eax + eax*2]")),
    (0x6F749978, ("mov", "eax, dword ptr [edi + 0x60]")),
    (0x6F74997B, ("shl", "eax, 3")),
    (0x6F74997E, ("lea", "edx, [eax + edx*4]")),
    (0x6F749981, ("test", "esi, esi")),
    (0x6F749983, ("je", "0x6f749995")),
    (0x6F749985, ("mov", "ecx, dword ptr [edi + 0x10]")),
    (0x6F749988, ("call", "0x6f7499d0")),
    (0x6F74998D, ("add", "edx, eax")),
    (0x6F74998F, ("add", "ecx, 0x18")),
    (0x6F749992, ("dec", "esi")),
    (0x6F749993, ("jne", "0x6f749988")),
    (0x6F749995, ("mov", "esi, dword ptr [edi + 0x70]")),
    (0x6F749998, ("test", "esi, esi")),
    (0x6F74999A, ("je", "0x6f7499ad")),
    (0x6F74999C, ("mov", "ecx, dword ptr [edi + 0x74]")),
    (0x6F74999F, ("nop", "")),
    (0x6F7499A0, ("call", "0x6f7499c0")),
    (0x6F7499A5, ("add", "edx, eax")),
    (0x6F7499A7, ("add", "ecx, 0x18")),
    (0x6F7499AA, ("dec", "esi")),
    (0x6F7499AB, ("jne", "0x6f7499a0")),
    (0x6F7499AD, ("pop", "edi")),
    (0x6F7499AE, ("mov", "eax, edx")),
    (0x6F7499B0, ("pop", "esi")),
    (0x6F7499B1, ("ret", "")),
]
SEQ_E1_leaf8 = [
    (0x6F7499D0, ("mov", "eax, dword ptr [ecx + 0xc]")),
    (0x6F7499D3, ("lea", "eax, [eax*8 + 0x18]")),
    (0x6F7499DA, ("ret", "")),
]
SEQ_E2_leaf2 = [
    (0x6F7499C0, ("mov", "eax, dword ptr [ecx + 0xc]")),
    (0x6F7499C3, ("lea", "eax, [eax*2 + 0x18]")),
    (0x6F7499CA, ("ret", "")),
]
SEQ_F_msgbox_thunk = [
    (0x6F70A4C0, ("push", "ebp")),
    (0x6F70A4C1, ("mov", "ebp, esp")),
    (0x6F70A4C3, ("pop", "ebp")),
    (0x6F70A4C4, ("jmp", "0x6f14d980")),
]
SEQ_G1_host_savefile = [
    (0x6F705AF0, ("push", "esi")),
    (0x6F705AF1, ("mov", "eax, edx")),
    (0x6F705AF3, ("mov", "edx, 0x6f962e4c")),
    (0x6F705AF8, ("push", "edi")),
    (0x6F705AF9, ("mov", "edi, ecx")),
    (0x6F705AFB, ("mov", "ecx, eax")),
    (0x6F705AFD, ("call", "0x6f703240")),
    (0x6F705B02, ("mov", "esi, eax")),
    (0x6F705B04, ("test", "esi, esi")),
    (0x6F705B06, ("jne", "0x6f705b0b")),
    (0x6F705B08, ("pop", "edi")),
    (0x6F705B09, ("pop", "esi")),
    (0x6F705B0A, ("ret", "")),
    (0x6F705B0B, ("mov", "edx, esi")),
    (0x6F705B0D, ("mov", "ecx, edi")),
    (0x6F705B0F, ("call", "0x6f705b30")),
    (0x6F705B14, ("push", "esi")),
    (0x6F705B15, ("call", "dword ptr [0x6f94e440]")),
    (0x6F705B1B, ("add", "esp, 4")),
    (0x6F705B1E, ("mov", "eax, 1")),
    (0x6F705B23, ("pop", "edi")),
    (0x6F705B24, ("pop", "esi")),
    (0x6F705B25, ("ret", "")),
]
SEQ_G2_host_extract = [
    (0x6F702C50, ("push", "ebp")),
    (0x6F702C51, ("mov", "ebp, esp")),
    (0x6F702C53, ("sub", "esp, 8")),
    (0x6F702C56, ("push", "esi")),
    (0x6F702C57, ("push", "0")),
    (0x6F702C59, ("push", "1")),
    (0x6F702C5B, ("lea", "eax, [ebp - 8]")),
    (0x6F702C5E, ("mov", "dword ptr [ebp - 4], 0")),
    (0x6F702C65, ("push", "eax")),
    (0x6F702C66, ("lea", "eax, [ebp - 4]")),
    (0x6F702C69, ("mov", "dword ptr [ebp - 8], 0")),
    (0x6F702C70, ("push", "eax")),
    (0x6F702C71, ("push", "ecx")),
    (0x6F702C72, ("mov", "esi, edx")),
    (0x6F702C74, ("call", "0x6f12069a")),
    (0x6F702C79, ("test", "eax, eax")),
    (0x6F702C7B, ("je", "0x6f702c97")),
    (0x6F702C7D, ("mov", "edx, 0x6f962e4c")),
    (0x6F702C82, ("mov", "ecx, esi")),
    (0x6F702C84, ("call", "0x6f703240")),
    (0x6F702C89, ("mov", "esi, eax")),
    (0x6F702C8B, ("test", "esi, esi")),
    (0x6F702C8D, ("jne", "0x6f702c9e")),
    (0x6F702C8F, ("push", "dword ptr [ebp - 4]")),
    (0x6F702C92, ("call", "0x6f1206a6")),
    (0x6F702C97, ("xor", "eax, eax")),
    (0x6F702C99, ("pop", "esi")),
    (0x6F702C9A, ("mov", "esp, ebp")),
    (0x6F702C9C, ("pop", "ebp")),
    (0x6F702C9D, ("ret", "")),
    (0x6F702C9E, ("push", "esi")),
    (0x6F702C9F, ("push", "1")),
    (0x6F702CA1, ("push", "dword ptr [ebp - 8]")),
    (0x6F702CA4, ("push", "dword ptr [ebp - 4]")),
    (0x6F702CA7, ("call", "dword ptr [0x6f94e438]")),
    (0x6F702CAD, ("push", "esi")),
    (0x6F702CAE, ("call", "dword ptr [0x6f94e440]")),
    (0x6F702CB4, ("add", "esp, 0x14")),
    (0x6F702CB7, ("push", "dword ptr [ebp - 4]")),
    (0x6F702CBA, ("call", "0x6f1206a6")),
    (0x6F702CBF, ("mov", "eax, 1")),
    (0x6F702CC4, ("pop", "esi")),
    (0x6F702CC5, ("mov", "esp, ebp")),
    (0x6F702CC7, ("pop", "ebp")),
    (0x6F702CC8, ("ret", "")),
]
SEQ_S1_err_dialog = [
    (0x6F7028E0, ("push", "ebp")),
    (0x6F7028E1, ("mov", "ebp, esp")),
    (0x6F7028E3, ("sub", "esp, 0x840")),
    (0x6F7028E9, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0x6F7028EE, ("xor", "eax, ebp")),
    (0x6F7028F0, ("mov", "dword ptr [ebp - 4], eax")),
    (0x6F7028F3, ("push", "esi")),
    (0x6F7028F4, ("mov", "esi, dword ptr [ebp + 8]")),
    (0x6F7028F7, ("lea", "eax, [ebp - 0x840]")),
    (0x6F7028FD, ("push", "edi")),
    (0x6F7028FE, ("push", "0x800")),
    (0x6F702903, ("push", "ecx")),
    (0x6F702904, ("push", "eax")),
    (0x6F702905, ("mov", "edi, edx")),
    (0x6F702907, ("call", "0x6f120634")),
    (0x6F70290C, ("mov", "edx, 0x800")),
    (0x6F702911, ("lea", "ecx, [ebp - 0x840]")),
    (0x6F702917, ("call", "0x6f7002c0")),
    (0x6F70291C, ("lea", "edx, [ebp - 0x840]")),
    (0x6F702922, ("push", "0x800")),
    (0x6F702927, ("mov", "ecx, edx")),
    (0x6F702929, ("call", "0x6f704c00")),
    (0x6F70292E, ("test", "edi, edi")),
    (0x6F702930, ("jne", "0x6f702944")),
    (0x6F702932, ("push", "edi")),
    (0x6F702933, ("push", "0x3c")),
    (0x6F702935, ("lea", "edx, [ebp - 0x40]")),
    (0x6F702938, ("mov", "ecx, 0x6fa574a0")),
    (0x6F70293D, ("call", "0x6f700320")),
    (0x6F702942, ("jmp", "0x6f702960")),
    (0x6F702944, ("push", "0x7fffffff")),
    (0x6F702949, ("push", "edi")),
    (0x6F70294A, ("lea", "eax, [ebp - 0x40]")),
    (0x6F70294D, ("push", "eax")),
    (0x6F70294E, ("call", "0x6f120634")),
    (0x6F702953, ("mov", "edx, 0x3c")),
    (0x6F702958, ("lea", "ecx, [ebp - 0x40]")),
    (0x6F70295B, ("call", "0x6f7002c0")),
    (0x6F702960, ("test", "esi, esi")),
    (0x6F702962, ("jne", "0x6f70296e")),
    (0x6F702964, ("lea", "ecx, [esi + 2]")),
    (0x6F702967, ("call", "0x6f14d670")),
    (0x6F70296C, ("mov", "esi, eax")),
    (0x6F70296E, ("lea", "eax, [ebp - 0x40]")),
    (0x6F702971, ("xor", "edx, edx")),
    (0x6F702973, ("push", "eax")),
    (0x6F702974, ("lea", "eax, [ebp - 0x840]")),
    (0x6F70297A, ("mov", "ecx, esi")),
    (0x6F70297C, ("push", "eax")),
    (0x6F70297D, ("call", "0x6f70a4c0")),
    (0x6F702982, ("mov", "ecx, dword ptr [ebp - 4]")),
    (0x6F702985, ("pop", "edi")),
    (0x6F702986, ("xor", "ecx, ebp")),
    (0x6F702988, ("pop", "esi")),
    (0x6F702989, ("call", "0x6f771125")),
    (0x6F70298E, ("mov", "esp, ebp")),
    (0x6F702990, ("pop", "ebp")),
    (0x6F702991, ("ret", "4")),
]
SEQ_S2_fmt2 = [
    (0x6F701610, ("push", "ebp")),
    (0x6F701611, ("mov", "ebp, esp")),
    (0x6F701613, ("sub", "esp, 0x20c")),
    (0x6F701619, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0x6F70161E, ("xor", "eax, ebp")),
    (0x6F701620, ("mov", "dword ptr [ebp - 4], eax")),
    (0x6F701623, ("push", "ebx")),
    (0x6F701624, ("push", "esi")),
    (0x6F701625, ("mov", "esi, dword ptr [ebp + 8]")),
    (0x6F701628, ("lea", "eax, [ebp - 0x20c]")),
    (0x6F70162E, ("push", "edi")),
    (0x6F70162F, ("mov", "edi, dword ptr [ebp + 0xc]")),
    (0x6F701632, ("mov", "ebx, ecx")),
    (0x6F701634, ("push", "0x7fffffff")),
    (0x6F701639, ("push", "edx")),
    (0x6F70163A, ("push", "eax")),
    (0x6F70163B, ("call", "0x6f120634")),
    (0x6F701640, ("push", "0x7fffffff")),
    (0x6F701645, ("push", "esi")),
    (0x6F701646, ("lea", "eax, [ebp - 0x108]")),
    (0x6F70164C, ("push", "eax")),
    (0x6F70164D, ("call", "0x6f120634")),
    (0x6F701652, ("mov", "edx, 0x104")),
    (0x6F701657, ("lea", "ecx, [ebp - 0x20c]")),
    (0x6F70165D, ("call", "0x6f7002c0")),
    (0x6F701662, ("mov", "edx, 0x104")),
    (0x6F701667, ("lea", "ecx, [ebp - 0x108]")),
    (0x6F70166D, ("call", "0x6f7002c0")),
    (0x6F701672, ("lea", "eax, [ebp - 0x108]")),
    (0x6F701678, ("push", "eax")),
    (0x6F701679, ("lea", "eax, [ebp - 0x20c]")),
    (0x6F70167F, ("push", "eax")),
    (0x6F701680, ("push", "ebx")),
    (0x6F701681, ("push", "dword ptr [ebp + 0x10]")),
    (0x6F701684, ("push", "edi")),
    (0x6F701685, ("call", "0x6f1205d4")),
    (0x6F70168A, ("mov", "ecx, dword ptr [ebp - 4]")),
    (0x6F70168D, ("add", "esp, 0x14")),
    (0x6F701690, ("xor", "ecx, ebp")),
    (0x6F701692, ("pop", "edi")),
    (0x6F701693, ("pop", "esi")),
    (0x6F701694, ("pop", "ebx")),
    (0x6F701695, ("call", "0x6f771125")),
    (0x6F70169A, ("mov", "esp, ebp")),
    (0x6F70169C, ("pop", "ebp")),
    (0x6F70169D, ("ret", "0xc")),
]

# ---------- D1 FUN_6f703240 own-body ----------
e8a, e9a, imma = scan_xrefs(0x6F703240)
sA = ins_map(0x6F703240, 0x2A)
ok1 = (len(SEQ_A_fopen_wrap) == 18 and all(sA.get(a) == e for a, e in SEQ_A_fopen_wrap)
       and SEQ_A_fopen_wrap[-1] == (0x6F703269, ("ret", "")) and pad(0x6F70326A) == 6
       and rb(0x6F703270, 4) == b"\x56\x57\x8b\xf1"
       and iat_name(0x6F94E43C) == b"fopen"
       and cstr(0x6FA52CA8) == b"WESTRING_ERROR_CANTOPEN" and cstr(0x6F956938) == b"%s: %s"
       and e8a == [0x6F6E2F5E, 0x6F70257A, 0x6F702C84, 0x6F705AFD, 0x6F73A471]
       and e9a == [] and imma == [])
check("D1.fun6f703240", ok1,
      "FUN_6f703240 extent＝[0x6f703240,0x6f70326a) 42B·18 条·裸 ret @0x6f703269·尾 6 int3→"
      "FUN_6f703270（56 57 8b f1 邻接）＝fastcall (ecx=文件名, edx=模式)→push 模式/push 文件名→"
      "call IAT [0x6f94e43c]（Hint/Name 直读＝'fopen'·e0122b 摘要既档名 join）→add esp,8（cdecl"
      " 调用方清栈）→esi=FILE*→NULL 支 push 文件名/mov edx,0x6fa52ca8 'WESTRING_ERROR_CANTOPEN'"
      "（新钉串）/mov ecx,0x6f956938 '%s: %s'（新钉串）→call FUN_6f702890（ret 4 清文件名栈参）"
      "→mov eax,esi（＝0）→成功支直落 eax=esi→pop edi/esi/ret＝**fopen 包装体（开档失败弹 "
      "WESTRING_ERROR_CANTOPEN 错误对话框后仍返 NULL＝非致命·调用方判空支为活码）**＝caller "
      f"E8 恰 5＝{fmt_sites(e8a)}＝E9/imm32 零")

# ---------- D2 错误对话框链 own-body（报告体→对话框体→双参格式化体＋MessageBox 桩） ----------
e8c, e9c, immc = scan_xrefs(0x6F702890)
sC = ins_map(0x6F702890, 0x45)
ok2a = (len(SEQ_C_err_report) == 24 and all(sC.get(a) == e for a, e in SEQ_C_err_report)
        and SEQ_C_err_report[-1] == (0x6F7028D2, ("ret", "4")) and pad(0x6F7028D5) == 11
        and rb(0x6F7028E0, 3) == b"\x55\x8b\xec"
        and e8c == [0x6F6D7676, 0x6F6DA98B, 0x6F6F5CDC, 0x6F7031A8, 0x6F703260, 0x6F70463E, 0x6F704711]
        and e9c == [] and immc == [])
check("D2a.fun6f702890", ok2a,
      "FUN_6f702890 extent＝[0x6f702890,0x6f7028d5) 69B·24 条·ret 4 @0x6f7028d2·尾 11 int3→"
      "FUN_6f7028e0 邻接＝55 8b ec＋sub esp,0x108＋cookie 0x6fb6a774 SEH 形＝fastcall "
      "(ecx=格式串, edx=实参 2, 栈=实参 1)→push 实参 1/push 0x104/push 局部缓冲 [ebp-0x108]→"
      "call FUN_6f701610（ret 0xc）→push 0/xor edx,edx/mov ecx,缓冲→call FUN_6f7028e0（ret 4）"
      "→cookie 校验 FUN_6f771125（__security_check_cookie 既档）→ret 4＝**WESTRING_ERROR 通用"
      "错误报告体**＝caller E8 恰 7＝E9/imm32 零（D2d 站表）")

sS1 = ins_map(0x6F7028E0, 0xB4)
sS2 = ins_map(0x6F701610, 0x90)
sF = ins_map(0x6F70A4C0, 9)
e8d, e9d, immd = scan_xrefs(0x6F7028E0)
e8f, e9f, immf = scan_xrefs(0x6F701610)
e8t, e9t, immt = scan_xrefs(0x6F70A4C0)
ok2b = (len(SEQ_S1_err_dialog) == 58 and all(sS1.get(a) == e for a, e in SEQ_S1_err_dialog)
        and pad(0x6F702994) == 12 and rb(0x6F7029A0, 3) == b"\x55\x8b\xec"
        and len(SEQ_S2_fmt2) == 46 and all(sS2.get(a) == e for a, e in SEQ_S2_fmt2)
        and pad(0x6F7016A0) == 0 and rb(0x6F7016A0, 3) == b"\x55\x8b\xec"
        and len(SEQ_F_msgbox_thunk) == 4 and all(sF.get(a) == e for a, e in SEQ_F_msgbox_thunk)
        and pad(0x6F70A4C9) == 7
        and cstr(0x6FA574A0) == b"WESTRING_ERROR"
        and thunk_ordinal(0x6F120634) == 501 and thunk_ordinal(0x6F1205D4) == 578
        and e8d == [0x6F6E7892, 0x6F6E7AA7, 0x6F6FE369, 0x6F701ACC, 0x6F7028BF, 0x6F702F7F,
                    0x6F702FFE, 0x6F703F94, 0x6F72F424, 0x6F7333A6] and e9d == [] and immd == []
        and e8f == [0x6F7028B4, 0x6F7029C4] and e9f == [] and immf == []
        and e8t == [0x6F70088A, 0x6F700954, 0x6F70297D] and e9t == [] and immt == [])
check("D2b.dialog_chain", ok2b,
      "FUN_6f7028e0 extent＝[0x6f7028e0,0x6f702994) 180B·58 条·ret 4 @0x6f702991·尾 12 int3＝"
      "55 8b ec＋sub esp,0x840＋cookie＝fastcall (ecx=文本, edx=caption, 栈=hwnd 选择子)＝Storm!"
      "Ordinal_501 拷贝桩 0x6f120634 (文本→[ebp-0x840],0x800)→FUN_6f7002c0 WESTRING 展开体"
      "（e0321/e0264 既档）(缓冲,0x800)→FUN_6f704c00 文本规范体(缓冲,缓冲,0x800)·ret 4→caption "
      "双支：0→FUN_6f700320 键名转串体（e0281 既档·ret 8）(ecx=0x6fa574a0 'WESTRING_ERROR'·"
      "新钉串, edx=[ebp-0x40], 0x3c, 0)／非 0→Storm!501 拷入＋FUN_6f7002c0 (0x3c)→选择子 0 支 "
      "lea ecx,[esi+2]→FUN_6f14d670 三态 hwnd 取值器（e0138/e0146 既档＝2→GetForegroundWindow）"
      "→xor edx,edx→push caption/push 文本→FUN_6f70a4c0 桩 [0x6f70a4c0,0x6f70a4c9) 9B·4 条"
      "（push ebp/mov ebp,esp/pop ebp/jmp 0x6f14d980＝E9 桩→FUN_6f14d980 MessageBoxA 包装体"
      "·e0138/e0228 既档）·尾 7 int3＝**模态错误对话框体（非致命·返 4 清选择子栈参）**；"
      "FUN_6f701610 extent＝[0x6f701610,0x6f7016a0) 144B·46 条·ret 0xc @0x6f70169d·零 int3 "
      "直落邻体序言（无缝打包形）＝55 8b ec＋sub esp,0x20c＋cookie＝fastcall (ecx=格式串, "
      "edx=实参 2, 栈: 实参 1, 出参缓冲, 容量)＝Storm!501(局部 2,实参 2,0x7fffffff)→Storm!501"
      "(局部 1,实参 1,0x7fffffff)→FUN_6f7002c0×2 (局部,0x104)＝两实参 WESTRING 展开→Storm!"
      "Ordinal_578 格式化桩 0x6f1205d4 (e0294 既档·cdecl)(出参,容量,格式串,局部 2,局部 1)→"
      "add esp,0x14→cookie→ret 0xc＝**双参 WESTRING 展开格式化体**＝caller E8 恰 2（报告体 "
      "0x6f7028b4＋FUN_6f7029c4）；caller 谱＝FUN_6f7028e0 E8 恰 10（站级·对话框族）/"
      "FUN_6f70a4c0 E8 恰 3＝E9/imm32 零")

# ---------- D2d 报告体 caller 站表（7 站×(格式串, 实参 2 键)） ----------
ERR_KEYS = {
    0x6FA52CC0: b"%s '%s'",
    0x6F96703C: b"%s (%s)",
    0x6F956938: b"%s: %s",
    0x6FA52CA8: b"WESTRING_ERROR_CANTOPEN",
    0x6FA521F8: b"WESTRING_ERROR_PARAMWITHBADTYPE",
    0x6FA5728C: b"WESTRING_ERROR_CANTSAVE",
    0x6FA57694: b"WESTRING_ERROR_CANTEXECUTE",
}
REPORT_SITES = [
    (0x6F6D7676, 0x6F6D7600, 0x6F6D79AD, 265, 0x6FA52CC0, 0x6FA52CA8),
    (0x6F6DA98B, 0x6F6DA700, 0x6F6DAAF7, 280, 0x6F96703C, 0x6FA521F8),
    (0x6F6F5CDC, 0x6F6F5C40, 0x6F6F5CF2, 59, 0x6F956938, 0x6FA52CA8),
    (0x6F7031A8, 0x6F703020, 0x6F70323C, 156, 0x6FA52CC0, 0x6FA5728C),
    (0x6F703260, 0x6F703240, 0x6F70326A, 18, 0x6F956938, 0x6FA52CA8),
    (0x6F70463E, 0x6F7045A0, 0x6F704668, 60, 0x6FA52CC0, 0x6FA57694),
    (0x6F704711, 0x6F7046B0, 0x6F704728, 40, 0x6FA52CC0, 0x6FA52CA8),
]
tbl_ok = True
for site, hs, he, hn, fmtv, keyv in REPORT_SITES:
    st, en, himp, horder = host_extent(site)
    k = horder.index(site) if site in horder else -1
    edx_sites = [x for x in horder[:k] if himp[x] == ("mov", "edx, %#x" % keyv)]
    ecx_sites = [x for x in horder[:k] if himp[x] == ("mov", "ecx, %#x" % fmtv)]
    tbl_ok = tbl_ok and st == hs and en == he and len(horder) == hn and k >= 6 \
        and himp.get(site) == ("call", "0x6f702890") \
        and horder[k - 1] == site - 5 and ecx_sites and ecx_sites[-1] == site - 5 \
        and edx_sites and edx_sites[-1] in horder[k - 3:k - 1] \
        and all(himp[x][0] == "push" for x in horder[horder.index(edx_sites[-1]) + 1:k - 1])
keys_ok = all(cstr(k) == v for k, v in ERR_KEYS.items())
check("D2d.report_sites7", tbl_ok and keys_ok,
      "FUN_6f702890 caller E8 恰 7 七宿主（站形恒＝mov edx,键→（可插一条栈参 push）→mov ecx,格式串"
      "（紧邻 call）→call）＝0x6f6d7676∈FUN_6f6d7600（[0x6f6d7600,0x6f6d79ad) 941B·265 条·无序言形 "
      "mov eax,[ecx+0x50] 起）格式串 %s '%s'（键 CANTOPEN·栈参＝路径表 0x6fa50dfc[idx×4] 首项 "
      "UI\\SoundInfo\\UnitAckSounds·7 项 SoundInfo 族）/0x6f6da98b∈FUN_6f6da700（1015B·280 条·"
      "SEH 形）格式串 %s (%s)（PARAMWITHBADTYPE）/0x6f6f5cdc∈FUN_6f6f5c40（178B·59 条）格式串 "
      "%s: %s（CANTOPEN）/0x6f7031a8∈FUN_6f703020（540B·156 条·ret 4）格式串 %s '%s'"
      "（CANTSAVE）/0x6f703260∈FUN_6f703240（本刀 D1）格式串 %s: %s（CANTOPEN）/"
      "0x6f70463e∈FUN_6f7045a0（200B·60 条）格式串 %s '%s'（CANTEXECUTE）/0x6f704711∈"
      "FUN_6f7046b0（120B·40 条）格式串 %s '%s'（CANTOPEN）＝四错误键三格式串"
      "（宿主归属＝cc 边界＋线性解码指令边界命中〔站落合法早退 ret 之后＝区间包含〕）")

# ---------- D3 fopen 包装体 caller 谱 5 站五宿主 ----------
H1 = (0x6F6E2EB0, 0x6F6E31AD, 219)
H3 = (0x6F73A460, 0x6F73A542, 84)
sG1 = ins_map(0x6F705AF0, 0x36)
sG2 = ins_map(0x6F702C50, 0x79)
h1s, h1e, h1i, h1o = host_extent(0x6F6E2F5E)
h3s, h3e, h3i, h3o = host_extent(0x6F73A471)
sR = ins_map(0x6F702560, 0x65)
SITE_PINS = [
    (0x6F6E2F5E, h1i, [(0x6F6E2F53, ("mov", "edx, 0x6f962e4c")),
                        (0x6F6E2F58, ("lea", "ecx, [ebp - 0x108]")),
                        (0x6F6E2F63, ("mov", "edi, eax")), (0x6F6E2F6B, ("test", "edi, edi")),
                        (0x6F6E2F6D, ("jne", "0x6f6e2f81")),
                        (0x6F6E2F34, ("push", "0x6fa522ec")),
                        (0x6F6E2F87, ("push", "0x6fa522f4")),
                        (0x6F6E2F8C, ("call", "dword ptr [0x6f94e438]"))]),
    (0x6F70257A, sR, [(0x6F702571, ("mov", "ecx, dword ptr [ebp + 8]")),
                       (0x6F702574, ("mov", "edx, 0x6f98db20")),
                       (0x6F70257F, ("mov", "edi, eax")), (0x6F702581, ("test", "edi, edi")),
                       (0x6F702583, ("je", "0x6f70259c"))]),
    (0x6F702C84, sG2, [(0x6F702C7D, ("mov", "edx, 0x6f962e4c")), (0x6F702C82, ("mov", "ecx, esi"))]),
    (0x6F705AFD, sG1, [(0x6F705AF3, ("mov", "edx, 0x6f962e4c"))]),
    (0x6F73A471, h3i, [(0x6F73A469, ("mov", "edx, 0x6f962e4c")),
                        (0x6F73A46E, ("mov", "ecx, dword ptr [ebp + 8]")),
                        (0x6F73A476, ("mov", "dword ptr [ebp + 8], eax")),
                        (0x6F73A479, ("test", "eax, eax")), (0x6F73A47B, ("jne", "0x6f73a484")),
                        (0x6F73A511, ("call", "dword ptr [0x6f94e438]")),
                        (0x6F73A518, ("call", "dword ptr [0x6f94e440]")),
                        (0x6F73A52F, ("call", "0x6f1205ce"))]),
]
site_ok = True
for site, mp, pins in SITE_PINS:
    site_ok = site_ok and mp.get(site) == ("call", "0x6f703240") \
        and all(mp.get(a) == e for a, e in pins)
ok3 = (site_ok and (h1s, h1e, len(h1o)) == H1 and (h3s, h3e, len(h3o)) == H3
       and len(SEQ_G1_host_savefile) == 23 and all(sG1.get(a) == e for a, e in SEQ_G1_host_savefile)
       and pad(0x6F705B26) == 10
       and len(SEQ_G2_host_extract) == 45 and all(sG2.get(a) == e for a, e in SEQ_G2_host_extract)
       and pad(0x6F702CC9) == 7
       and cstr(0x6F962E4C) == b"wb" and cstr(0x6F98DB20) == b"a" and cstr(0x6FA522EC) == b".wts"
       and rb(0x6FA522F4, 4) == b"\xef\xbb\xbf\x00"
       and iat_name(0x6F94E438) == b"fwrite" and iat_name(0x6F94E440) == b"fclose"
       and thunk_ordinal(0x6F12069A) == 279 and thunk_ordinal(0x6F1206A6) == 280
       and thunk_ordinal(0x6F1206E2) == 506 and thunk_ordinal(0x6F1205CE) == 403)
check("D3.fopen_callers5", ok3,
      "FUN_6f703240 caller E8 恰 5 五宿主＝模式串四站 'wb' 0x6f962e4c（新钉）＋R176 报表路由体 "
      "'a'：①0x6f6e2f5e∈FUN_6f6e2eb0（[0x6f6e2eb0,0x6f6e31ad) 765B·219 条·ret 4×3·cookie "
      "SEH）＝去扩展名（'.' 先于反斜杠截断）＋Storm!506 测长＋'.wts' 0x6fa522ec 拼接→fopen "
      "'wb'→fwrite 3 字节＝UTF-8 BOM EF BB BF（0x6fa522f4）＋qsort＝.wts 文件导出体（站级）"
      "②0x6f70257a∈"
      "FUN_6f702560（R176 既钉·mode 2 文件追加 'a'）③0x6f702c84∈FUN_6f702c50（[0x6f702c50,"
      "0x6f702cc9) 121B·45 条·裸 ret×2·own-body 本刀逐句）＝Storm!279(name,&buf,&len,1,0) "
      "非零→fopen(path,'wb')→fwrite(buf,len,1,f)→fclose→Storm!280(buf)→1／fopen 失败→Storm!"
      "280→0／279 返 0→直返 0＝MPQ 内文件落盘导出体 ④0x6f705afd∈FUN_6f705af0（[0x6f705af0,"
      "0x6f705b26) 54B·23 条·无序言形 push esi 起·裸 ret×2·own-body 本刀逐句）＝(ecx=对象,"
      " edx=路径)→fopen 'wb'→FUN_6f705b30(对象,FILE*)→fclose→1／失败返 0＝对象落盘包装体"
      "（e0212 L50 FUN_6f7032a0 变体 callee join＝CDataStore 存盘）⑤0x6f73a471∈FUN_6f73a460"
      "（[0x6f73a460,0x6f73a542) 226B·84 条·ret 4×2）＝位数组 [this+0x240]→字节化（bit&1→"
      "0xff）→fwrite(count,1,f)→fclose→Storm!403 释放→1（站级）＝五宿主判空形恒 test+je/jne"
      "（活码·D1 失败支返 0）＝E9/imm32 零")

# ---------- D4 FUN_6f748350 own-body＋caller 谱 2 站 ----------
e8b, e9b, immb = scan_xrefs(0x6F748350)
sB = ins_map(0x6F748350, 0x2F)
sA70 = ins_map(0x6F730AD8, 0x40)
INNER = [
    (0x6F730AD8, ("cmp", "dword ptr [edi + 0x58], 0")),
    (0x6F730ADC, ("mov", "dword ptr [ebp - 0x24], 0")),
    (0x6F730AE3, ("jbe", "0x6f730b18")),
    (0x6F730AE5, ("xor", "ebx, ebx")),
    (0x6F730AE7, ("jmp", "0x6f730af0")),
    (0x6F730AE9, ("lea", "esp, [esp]")),
    (0x6F730AF0, ("mov", "ecx, dword ptr [edi + 0x5c]")),
    (0x6F730AF3, ("add", "ecx, ebx")),
    (0x6F730AF5, ("call", "0x6f748350")),
    (0x6F730AFA, ("mov", "edi, dword ptr [esi + 0x104]")),
    (0x6F730B00, ("add", "ebx, 0x24")),
    (0x6F730B03, ("mov", "ecx, dword ptr [ebp - 0x24]")),
    (0x6F730B06, ("add", "edi, dword ptr [ebp - 0xc]")),
    (0x6F730B09, ("inc", "ecx")),
    (0x6F730B0A, ("add", "dword ptr [ebp - 8], eax")),
    (0x6F730B0D, ("mov", "dword ptr [ebp - 0x24], ecx")),
    (0x6F730B10, ("cmp", "ecx, dword ptr [edi + 0x58]")),
    (0x6F730B13, ("jb", "0x6f730af0")),
]
sL = ins_map(0x6F748310, 0x39)
ok4 = (len(SEQ_B_entry_meter) == 22 and all(sB.get(a) == e for a, e in SEQ_B_entry_meter)
       and SEQ_B_entry_meter[-1] == (0x6F74837E, ("ret", "")) and pad(0x6F74837F) == 1
       and rb(0x6F748380, 8) == b"\x55\x8b\xec\x56\x8b\x71\x1c\x57"
       and e8b == [0x6F730AF5, 0x6F748328] and e9b == [] and immb == []
       and all(sA70.get(a) == e for a, e in INNER)
       and sL.get(0x6F748325) == ("lea", "ecx, [esi + 0x18]")
       and sL.get(0x6F748328) == ("call", "0x6f748350")
       and sL.get(0x6F74832D) == ("add", "edi, eax"))
check("D4.fun6f748350", ok4,
      "FUN_6f748350 extent＝[0x6f748350,0x6f74837f) 47B·22 条·裸 ret @0x6f74837e·尾 1 int3→"
      "FUN_6f748380（55 8b ec 56 8b 71 1c 57＝e0300 主体 L1618/337 既档「组纹理替换体」邻接）"
      "＝fastcall (ecx=条目)→esi=[条目+0x1c]（节点链表首节点）→ebx=&[条目+0x18]（链表头）→edi="
      "0x24（条目自身 24 字节）→test/jle 跳过（哨兵 ~ptr 负值）→环 mov ecx,esi→call FUN_6f749960"
      "（CliffGeoset 实例计量）→edi+=eax→cmovne ecx,esi（内联 Next(p)=(p?p:头)->next 取址形·"
      "环内 esi 恒正＝恒走 esi 支）→esi=[节点+4]（next）→test/jg 回环→eax=edi→pop×3/ret＝"
      "**CliffModel 条目内存计量体＝0x24＋Σ FUN_6f749960(链表节点)**＝caller E8 恰 2＝"
      "0x6f730af5∈FUN_6f730a70 块内环（[块+0x58] 计数×[块+0x5c] 基·stride 0x24·累加 "
      "[ebp-8]·R174 D2②内环站对合）＋0x6f748328∈FUN_6f748310（lea ecx,[esi+0x18]·R176 A①"
      "复验）＝E9/imm32 零")

# ---------- D5 FUN_6f749960＋两叶 own-body ----------
sD = ins_map(0x6F749960, 0x52)
sE1 = ins_map(0x6F7499D0, 0xB)
sE2 = ins_map(0x6F7499C0, 0xB)
e8m, e9m, immm = scan_xrefs(0x6F749960)
e8p, e9p, immp = scan_xrefs(0x6F7499D0)
e8q, e9q, immq = scan_xrefs(0x6F7499C0)
ok5 = (len(SEQ_D_geoset_meter) == 35 and all(sD.get(a) == e for a, e in SEQ_D_geoset_meter)
       and SEQ_D_geoset_meter[-1] == (0x6F7499B1, ("ret", "")) and pad(0x6F7499B2) == 14
       and rb(0x6F7499C0, 3) == b"\x8b\x41\x0c"
       and len(SEQ_E2_leaf2) == 3 and all(sE2.get(a) == e for a, e in SEQ_E2_leaf2) and pad(0x6F7499CB) == 5
       and len(SEQ_E1_leaf8) == 3 and all(sE1.get(a) == e for a, e in SEQ_E1_leaf8) and pad(0x6F7499DB) == 5
       and e8m == [0x6F748364] and e9m == [] and immm == []
       and e8p == [0x6F749988] and e9p == [] and immp == []
       and e8q == [0x6F7499A0] and e9q == [] and immq == [])
check("D5.fun6f749960", ok5,
      "FUN_6f749960 extent＝[0x6f749960,0x6f7499b2) 82B·35 条·裸 ret @0x6f7499b1·尾 14 int3→"
      "FUN_6f7499c0＝fastcall (ecx=节点)→12×([节点+0x30]＋0xc＋[节点+0x40]＋[节点+0x50])"
      "（lea ×3 后 ×4）＋8×[节点+0x60]（shl 3）→环 A：纹理槽数 [节点+0xc]×基 [节点+0x10]·"
      "stride 0x18→call FUN_6f7499d0（0x18＋8×[槽+0xc]）→环 B：绘制组数 [节点+0x70]×基 "
      "[节点+0x74]·stride 0x18→call FUN_6f7499c0（0x18＋2×[组+0xc]）＝**CliffGeoset 实例内存"
      "计量体**（e0300 主体 L1618-1622 节点布局逐字段对合：+0x30 顶点数/+0x40 计数/+0x50 "
      "法线数各 12 字节·+0x60 UV 流数 8 字节·纹理槽表·绘制组表 count×2 索引字节）＝caller "
      "E8 恰 1＝0x6f748364∈FUN_6f748350；叶 FUN_6f7499d0 [0x6f7499d0,0x6f7499db) 11B·3 条·"
      "尾 5 int3·caller E8 恰 1＝0x6f749988；叶 FUN_6f7499c0 [0x6f7499c0,0x6f7499cb) 11B·3 条·"
      "尾 5 int3·caller E8 恰 1＝0x6f7499a0＝E9/imm32 零")

# ---------- D6 报表行 join＋哨兵初始化站＋源文件路径串 ----------
CLIFF_ST = [
    (0x6F731139, ("mov", "ebx, dword ptr [ebp - 8]")),
    (0x6F7311C8, ("push", "esi")), (0x6F7311C9, ("push", "ebx")),
    (0x6F7311CA, ("mov", "ebx, dword ptr [ebp + 8]")),
    (0x6F7311CD, ("mov", "edx, 0x6fa58ce4")), (0x6F7311D2, ("mov", "ecx, ebx")),
    (0x6F7311D4, ("call", "0x6f7436d0")),
    (0x6F731142, ("call", "0x6f748310")),
    (0x6F73114F, ("mov", "dword ptr [ebp - 0x4c], eax")),
    (0x6F731297, ("push", "esi")), (0x6F731298, ("push", "dword ptr [ebp - 0x4c]")),
    (0x6F73129B, ("mov", "edx, 0x6fa58de8")), (0x6F7312A0, ("mov", "ecx, ebx")),
    (0x6F7312A2, ("call", "0x6f7436d0")),
]
# ebx 定义链：0x6f731139 之后到 Cliff 站 push ebx 之前零写 ebx
h70s, h70e, h70i, h70o = host_extent(0x6F730AF5)
WRITES = ("mov", "lea", "add", "sub", "xor", "pop", "inc", "dec", "and", "or", "cmovne")
ebx_writers = [a for a in h70o if 0x6F731139 < a < 0x6F7311C9
               and h70i[a][0] in WRITES and h70i[a][1].split(",")[0].strip() == "ebx"]
sK = ins_map(0x6F7319A9, 0x40)
e8s1, e9s1, imms1 = scan_xrefs(0x6FA58970)
e8s2, e9s2, imms2 = scan_xrefs(0x6FA58A20)
ok6 = (all(h70i.get(a) == e for a, e in CLIFF_ST) and ebx_writers == []
       and cstr(0x6FA58CE4) == b"    Cliff       " and cstr(0x6FA58DE8) == b"Cliff cache     "
       and sK.get(0x6F7319AF) == ("lea", "ecx, [esi + 0x18]")
       and sK.get(0x6F7319D6) == ("mov", "dword ptr [ecx], ecx")
       and sK.get(0x6F7319D8) == ("not", "ecx")
       and sK.get(0x6F7319E2) == ("mov", "dword ptr [esi + 0x1c], ecx")
       and cstr(0x6FA58970).endswith(b"Source\\WorldEdit/CTerrainCliff.cpp")
       and cstr(0x6FA58A20).endswith(b"Source\\WorldEdit/CTerrainCliffDoodads.cpp")
       and imms1 == [0x6F714155, 0x6F71A921, 0x6F7280D7] and e8s1 == [] and e9s1 == []
       and [rb(x, 1) for x in (0x6F714154, 0x6F71A920, 0x6F7280D6)] == [b"\x68"] * 3
       and imms2 == [0x6F7124B1, 0x6F7124E4, 0x6F7366FB] and e8s2 == [] and e9s2 == []
       and [rb(x, 1) for x in (0x6F7124B0, 0x6F7124E3, 0x6F7366FA)] == [b"\x68"] * 3)
check("D6.row_join", ok6,
      "报表行 join（FUN_6f730a70 站级机械核）＝ebx=[ebp-8] 唯一定义站 0x6f731139（至 Cliff 站前"
      "零写 ebx）→站 0x6f7311d4：push esi/push ebx/mov edx,0x6fa58ce4（'    Cliff       '）/call "
      "FUN_6f7436d0 指标站＝**[ebp-8]（块内 0x24 步数组 FUN_6f748350 累加）＝报表 Cliff 行值源**"
      "；call FUN_6f748310 @0x6f731142→mov [ebp-0x4c],eax @0x6f73114f→站 0x6f7312a2：push "
      "[ebp-0x4c]/mov edx,0x6fa58de8（'Cliff cache     '）＝**[ebp-0x4c]（全局链 node+0x18 "
      "FUN_6f748350 累加）＝报表 Cliff cache 行值源**＝FUN_6f748350＝两行共同叶供给体；"
      "哨兵初始化站（FUN_6f731960 0x24 步条目分配器·e0300 L134 F 既档）＝lea ecx,[esi+0x18]/"
      "mov [ecx],ecx/not ecx/mov [esi+0x1c],ecx＝新条目链表头 prev=&头·next=~&头（负值哨兵）"
      "＝D4 test/jle·test/jg 有符判读的来源；源文件路径串 '…War3\\Source\\WorldEdit/"
      "CTerrainCliff.cpp' 0x6fa58970（imm32 站 3＝0x6f714154/0x6f71a920/0x6f7280d6）与 "
      "'…/CTerrainCliffDoodads.cpp' 0x6fa58a20（imm32 站 3＝0x6f7124b0/0x6f7124e3/0x6f7366fa）"
      "＝断言/日志宏引用面·与报表格式串同簇 0x6fa588a8..0x6fa58dfc＝cliff 域源文件身份线索"
      "（线索级·未直接证明计量体所在编译单元）")

# ---------- D7 静态引用普查（R157/R177 十通道配方·站级·一层/二层） ----------
def find_all(buf, pat):
    out = []
    i = buf.find(pat)
    while i != -1:
        out.append(i)
        i = buf.find(pat, i + 1)
    return out


def census(target):
    """通道 0 前置填充／1 E8／2 E9／3 push-imm32／4 .rdata+.data+_RDATA dword／
    8 全文件 literal（剔 E8/E9/push 目标场）／10 RVA 形 literal（二进制级 5/6/7/9＝R177 全局既钉）。"""
    e8, e9, imm = scan_xrefs(target)
    push = [x - 1 for x in imm if x - 1 >= sva and raw_text[x - 1 - sva] == 0x68]
    fields = {x + 1 for x in e8} | {x + 1 for x in e9} | {x + 1 for x in push}
    lit = [sva + x for x in imm if sva + x not in fields]
    lit8 = [i for i in find_all(data, struct.pack("<I", target)) if not (sva <= i < sva + ssize)]
    lit10 = find_all(data, struct.pack("<I", target - base))
    dw = []
    for nm, va0, vsz, so, ss in secs:
        if nm in (".rdata", ".data", "_RDATA"):
            dw += ["%s+%#x" % (nm, va0 + i) for i in find_all(data[so:so + ss], struct.pack("<I", target))]
    k = 0
    while k < 16 and rb(target - k - 1, 1) == b"\xcc":
        k += 1
    return {"e8": e8, "e9": e9, "push": push, "lit": lit, "lit8": lit8, "lit10": lit10, "dw": dw, "pad": k}


DEAD = [
    (0x6F6E2EB0, 12, ".wts 文件导出体 765B"),
    (0x6F702C50, 15, "MPQ 文件落盘导出体 121B"),
    (0x6F73A460, 11, "位数组落盘体 226B"),
    (0x6F703020, 8, "报告宿主（CANTSAVE）540B"),
    (0x6F7045A0, 11, "报告宿主（CANTEXECUTE）200B"),
    (0x6F7046B0, 11, "报告宿主（CANTOPEN）120B"),
]
dead_ok = True
for t, want_pad, _ in DEAD:
    c = census(t)
    dead_ok = dead_ok and c["pad"] == want_pad and c["pad"] >= 2 \
        and not (c["e8"] or c["e9"] or c["push"] or c["lit"] or c["lit8"] or c["lit10"] or c["dw"])
c70 = census(0x6F705AF0)
c32 = census(0x6F7032A0)
cb30 = census(0x6F705B30)
c1020 = census(0x6F6F1020)
c3b2 = census(host_extent(0x6F73A3FF)[0])
live_ok = (c70["e8"] == [0x6F703376, 0x6F73A3FF] and host_extent(0x6F703376)[0] == 0x6F7032A0
           and c32["e8"] == [0x6F6E2E9A, 0x6F6EC677, 0x6F6F100D, 0x6F6F19E7, 0x6F6FE127, 0x6F73A281, 0x6F75B852]
           and cb30["e8"] == [0x6F6F12C1, 0x6F705B0F] and c1020["e8"] == [0x6F6F1299]
           and host_extent(0x6F6F1299)[0] == 0x6F6F1020
           and c3b2["pad"] == 1 and not (c3b2["e8"] or c3b2["e9"] or c3b2["push"] or c3b2["dw"]))
check("D7.static_census", dead_ok and live_ok,
      "静态引用普查（通道 0/1/2/3/4/8/10 逐体·二进制级 5/6/7/9＝R177 增补四十三 D② 同哈希全局既钉复用）"
      "＝**六体全静态引用零＝死码定谳（静态面）**：fopen 包装体宿主三体 FUN_6f6e2eb0（.wts 导出）/"
      "FUN_6f702c50（MPQ 落盘）/FUN_6f73a460（位数组落盘）＋报告体宿主三体 FUN_6f703020（CANTSAVE）/"
      "FUN_6f7045a0（CANTEXECUTE）/FUN_6f7046b0（CANTOPEN）〔入口前填充 12/15/11/8/11/11 int3＝无顺落·"
      "与 R177 死码带九体零重叠＝带外扩展六体〕；存活候选链＝FUN_6f705af0（对象落盘包装）E8 恰 2＝"
      "0x6f703376∈FUN_6f7032a0（E8 恰 7 七宿主）＋0x6f73a3ff∈cc 边界 0x6f73a3b2（零引用·前置填充 1"
      "＝起点未定不计入定谳）；序列化体 FUN_6f705b30 E8 恰 2＝FUN_6f705af0＋0x6f6f12c1∈FUN_6f6f1020"
      "（仅自递归站 0x6f6f1299·零外部引用）＝**fopen 包装体失败支对话框的静态可达面收窄＝FUN_6f705af0 "
      "存盘链（经 FUN_6f7032a0 七宿主）＋R176 路由体 mode 2 余站**（静态面推断·运行期未证·声明性盲区同"
      " R177：运行期算术合成地址不属静态通道）")

import re

# ---------- X 指令级小解释器数值执行对拍（纯 python·步数上限护栏·零 unicorn/执行台） ----------
M32 = 0xFFFFFFFF
REGS = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")
SENTINEL = 0xDEAD0000
STACK_TOP = 0x30008000
FN, MODE, FMT, ARG2, ARG1, TEXT = 0x20000000, 0x20000100, 0x20000200, 0x20000300, 0x20000400, 0x20000500
CAP, OBJ, PATH, NAME = 0x20000600, 0x20000700, 0x20000800, 0x20000900
OUT, SIZE = 0x20000A00, 0x104


class Emu:
    """只实现本刀钉值表用到的指令形；code/nxt 由已与盘面字节全等核过的钉值表合并而成。"""

    def __init__(self, tables, stubs):
        self.code = {}
        self.nxt = {}
        self.entries = set()
        for seq in tables:
            self.entries.add(seq[0][0])
            for k, (a, ins) in enumerate(seq):
                self.code[a] = ins
                self.nxt[a] = seq[k + 1][0] if k + 1 < len(seq) else None
        self.stubs = stubs
        self.regs = {r: 0 for r in REGS}
        self.mem = {}
        self.flags = {"zf": False, "sf": False, "of": False}
        self.calls = []
        self.steps = 0

    def rd(self, a):
        return self.mem.get(a & M32, 0)

    def wr(self, a, v):
        self.mem[a & M32] = v & M32

    def push(self, v):
        self.regs["esp"] = (self.regs["esp"] - 4) & M32
        self.wr(self.regs["esp"], v)

    def pop(self):
        v = self.rd(self.regs["esp"])
        self.regs["esp"] = (self.regs["esp"] + 4) & M32
        return v

    def mem_addr(self, s):
        base = index = None
        scale = 1
        disp = 0
        for tok in re.sub(r"\s+", "", s).replace("-", "+-").split("+"):
            tok = tok.strip()
            if not tok:
                continue
            if "*" in tok:
                r, sc = tok.split("*")
                index = r.strip()
                scale = int(sc)
            elif tok in REGS:
                base = tok
            else:
                disp += int(tok, 0)
        a = disp
        if base:
            a += self.regs[base]
        if index:
            a += self.regs[index] * scale
        return a & M32

    def val(self, tok):
        tok = tok.strip()
        if tok in REGS:
            return self.regs[tok]
        if tok.startswith("dword ptr ["):
            return self.rd(self.mem_addr(tok[11:-1]))
        return int(tok, 0) & M32

    def dst(self, tok):
        tok = tok.strip()
        if tok in REGS:
            return ("r", tok)
        return ("m", self.mem_addr(tok[11:-1]))

    def setf(self, res):
        res &= M32
        self.flags["zf"] = res == 0
        self.flags["sf"] = bool(res >> 31)
        self.flags["of"] = False

    def store(self, d, v):
        if d[0] == "r":
            self.regs[d[1]] = v & M32
        else:
            self.wr(d[1], v)

    def run(self, entry, max_steps=200000):
        pc = entry
        while pc != SENTINEL:
            self.steps += 1
            if self.steps > max_steps:
                raise RuntimeError("step cap")
            mn, ops = self.code[pc]
            a = [t.strip() for t in ops.split(", ")] if ops else []
            naddr = self.nxt[pc]
            if mn == "push":
                self.push(self.val(ops))
            elif mn == "pop":
                self.regs[ops] = self.pop()
            elif mn == "mov":
                self.store(self.dst(a[0]), self.val(a[1]))
            elif mn == "lea":
                self.regs[a[0]] = self.mem_addr(a[1][1:-1])
            elif mn in ("add", "sub", "xor", "and", "cmp", "test"):
                x, y = self.val(a[0]), self.val(a[1])
                r = {"add": x + y, "sub": x - y, "xor": x ^ y, "and": x & y,
                     "cmp": x - y, "test": x & y}[mn]
                self.setf(r)
                if mn not in ("cmp", "test"):
                    self.store(self.dst(a[0]), r)
            elif mn in ("dec", "inc"):
                r = self.val(ops) + (-1 if mn == "dec" else 1)
                self.setf(r)
                self.regs[ops] = r & M32
            elif mn == "shl":
                self.regs[a[0]] = (self.val(a[0]) << (self.val(a[1]) & 31)) & M32
            elif mn == "nop":
                pass
            elif mn == "cmovne":
                if not self.flags["zf"]:
                    self.regs[a[0]] = self.val(a[1])
            elif mn == "jmp":
                naddr = self.val(ops)
            elif mn in ("jne", "je", "jle", "jg"):
                f = self.flags
                taken = {"jne": not f["zf"], "je": f["zf"],
                         "jle": f["zf"] or (f["sf"] != f["of"]),
                         "jg": (not f["zf"]) and (f["sf"] == f["of"])}[mn]
                if taken:
                    naddr = self.val(ops)
            elif mn == "call":
                if ops.startswith("0x"):
                    key = ("fn", int(ops, 0))
                else:
                    key = ("iat", self.mem_addr(ops[11:-1]))
                self.calls.append((key[1], self.regs["ecx"], self.regs["edx"]))
                self.push(naddr)
                naddr = key[1] if key[1] in self.entries else self.stubs[key](self)
            elif mn.startswith("ret"):
                naddr = self.pop()
                if ops:
                    self.regs["esp"] = (self.regs["esp"] + int(ops, 0)) & M32
            else:
                raise RuntimeError("unsupported " + mn)
            pc = naddr
        return self.regs["eax"]


def stub_rec(rec, name, ret, clean, argc=0, action=None):
    """桩：记 (名, ecx, edx, 栈参表)，弹返回址＋清 clean 字节，写 eax。"""
    def fn(e):
        esp = e.regs["esp"]
        ret_addr = e.rd(esp)
        args = [e.rd(esp + 4 + 4 * k) for k in range(argc)]
        rec.append((name, e.regs["ecx"], e.regs["edx"], args))
        if action is not None:
            action(e, args)
        if callable(ret):
            rv = ret(e, args)
        elif ret == "arg0":
            rv = args[0]
        else:
            rv = ret
        e.regs["esp"] = (esp + 4 + clean) & M32
        e.regs["eax"] = rv & M32
        return ret_addr
    return fn


def start(tables, stubs, ecx=0, edx=0, pushes=()):
    e = Emu(tables, stubs)
    e.regs["esp"] = STACK_TOP
    for v in reversed(pushes):
        e.push(v)
    e.push(SENTINEL)   # 返回址压在栈参之上＝真 call 入口形
    e.regs["ecx"] = ecx
    e.regs["edx"] = edx
    return e


def names(rec):
    return [r[0] for r in rec]


# X1/X2 计量公式对拍
def meter_model(n):
    v = (n["m30"] + 0xC + n["m50"] + n["m40"]) * 12 + n["m60"] * 8
    for c in n["A"]:
        v += 0x18 + 8 * c
    for c in n["B"]:
        v += 0x18 + 2 * c
    return v & M32


def load_node(e, base, n):
    e.wr(base + 0x0C, len(n["A"]))
    e.wr(base + 0x10, base + 0x1000)
    for k, c in enumerate(n["A"]):
        e.wr(base + 0x1000 + k * 0x18 + 0x0C, c)
    e.wr(base + 0x30, n["m30"] & M32)
    e.wr(base + 0x40, n["m40"] & M32)
    e.wr(base + 0x50, n["m50"] & M32)
    e.wr(base + 0x60, n["m60"] & M32)
    e.wr(base + 0x70, len(n["B"]))
    e.wr(base + 0x74, base + 0x2000)
    for k, c in enumerate(n["B"]):
        e.wr(base + 0x2000 + k * 0x18 + 0x0C, c & M32)


NODES = [
    ({"m30": 0, "m40": 0, "m50": 0, "m60": 0, "A": [], "B": []}, 0x90),
    ({"m30": 0, "m40": 0, "m50": 0, "m60": 0, "A": [0, 5, 1000], "B": []}, 8256),
    ({"m30": 10, "m40": 0, "m50": 0, "m60": 3, "A": [], "B": [7, 9]}, 368),
    ({"m30": 12345, "m40": 678, "m50": 91011, "m60": 1213, "A": [1, 2, 3, 4], "B": [50000]}, None),
    ({"m30": 0x0FFFFFFF, "m40": 0x0FFFFFFF, "m50": 0x0FFFFFFF, "m60": 0x20000000,
      "A": [0xFFFFFFFF], "B": [0x7FFFFFFF]}, None),
]
x1_ok = True
x1_rows = []
for k, (n, lit) in enumerate(NODES):
    e = start([SEQ_D_geoset_meter, SEQ_E1_leaf8, SEQ_E2_leaf2], {}, ecx=0x21000000 + k * 0x10000)
    load_node(e, 0x21000000 + k * 0x10000, n)
    got = e.run(0x6F749960)
    want = meter_model(n)
    good = got == want and (lit is None or got == lit) and e.regs["esp"] == STACK_TOP
    x1_ok = x1_ok and good
    x1_rows.append(f"v{k+1}={got:#x}")
check("X1.meter_formula", x1_ok,
      "FUN_6f749960 计量公式指令级执行对拍 5 向量全等＝12×([+0x30]+0xc+[+0x40]+[+0x50])＋"
      f"8×[+0x60]＋Σ(0x18＋8×c)＋Σ(0x18＋2×c)（mod 2^32·零计数 je 跳过·{' '.join(x1_rows)}·"
      "前三向量字面期望 0x90/8256/368 双锁）＝esp 守恒")

ENTRY, N1, N2, N3 = 0x22000000, 0x22010000, 0x22020000, 0x22030000
CHAIN = [
    ({"m30": 3, "m40": 4, "m50": 5, "m60": 6, "A": [1], "B": [2]},
     {"m30": 30, "m40": 40, "m50": 50, "m60": 60, "A": [], "B": [7, 8]},
     {"m30": 0, "m40": 0, "m50": 0, "m60": 1, "A": [9], "B": []}),
    ({"m30": 7, "m40": 0, "m50": 0, "m60": 0, "A": [], "B": []},
     {"m30": 0, "m40": 0, "m50": 0, "m60": 0, "A": [3, 4], "B": []}),
]
x2_ok = True
x2_rows = []


c3, c2 = CHAIN


def entry_case(label, first, nodes, addrs, terminator, want_nodes):
    global x2_ok
    e = start([SEQ_B_entry_meter, SEQ_D_geoset_meter, SEQ_E1_leaf8, SEQ_E2_leaf2], {}, ecx=ENTRY)
    e.wr(ENTRY + 0x1C, first & M32)
    for a, n in zip(addrs, nodes):
        load_node(e, a, n)
    for k in range(len(addrs) - 1):
        e.wr(addrs[k] + 4, addrs[k + 1])
    if addrs:
        e.wr(addrs[-1] + 4, terminator & M32)
    got = e.run(0x6F748350)
    want = (0x24 + sum(meter_model(n) for n in want_nodes)) & M32
    trace = [c[1] for c in e.calls if c[0] == 0x6F749960]
    good = got == want and trace == addrs and e.regs["esp"] == STACK_TOP
    x2_ok = x2_ok and good
    x2_rows.append(f"{label}={got:#x}" + ("·calls " + "/".join("%#x" % t for t in trace) if trace else "·零调用"))


for label, first, nodes, addrs, term in (
        ("哨兵~&头", (~((ENTRY + 0x18) & M32)) & M32, [], [], 0),
        ("NULL", 0, [], [], 0),
        ("负值-1", 0xFFFFFFFF, [], [], 0),
        ("三节点NULL尾", N1, c3, [N1, N2, N3], 0),
        ("两节点负哨兵尾", N1, c2, [N1, N2], ~0x12345678)):
    entry_case(label, first, nodes, addrs, term, nodes)
check("X2.entry_formula", x2_ok,
      "FUN_6f748350 条目计量指令级执行对拍 5 向量全等＝0x24＋Σ FUN_6f749960(节点)（首节点 "
      "负值哨兵 ~&头／NULL／-1 三例＝0x24 零调用；三节点 NULL 尾／两节点负哨兵尾＝链序调用"
      f"（{'｜'.join(x2_rows)}）·cmovne 环内恒走 esi 支）＝esp 守恒")

# X3 fopen 包装体
FILE = 0x11111110
rec3 = []


def stubs3(fresult):
    return {
        ("iat", 0x6F94E43C): stub_rec(rec3, "fopen", fresult, 0, argc=2),
        ("fn", 0x6F702890): stub_rec(rec3, "report", 0, 4, argc=1)}


e = start([SEQ_A_fopen_wrap], stubs3(FILE), ecx=FN, edx=MODE)
got = e.run(0x6F703240)
ok_succ = got == FILE and rec3 == [("fopen", FN, MODE, [FN, MODE])] and e.regs["esp"] == STACK_TOP
rec3 = []
e = start([SEQ_A_fopen_wrap], stubs3(0), ecx=FN, edx=MODE)
got = e.run(0x6F703240)
ok_fail = got == 0 and rec3 == [("fopen", FN, MODE, [FN, MODE]),
                                ("report", 0x6F956938, 0x6FA52CA8, [FN])] and e.regs["esp"] == STACK_TOP
check("X3.fopen_wrapper", ok_succ and ok_fail,
      "FUN_6f703240 指令级执行对拍 2 向量＝成功：fopen(栈参 [文件名,模式])→eax=FILE*·零报告·"
      "esp 守恒／失败：fopen 后 call 报告体 (ecx=0x6f956938 '%s: %s', edx=0x6fa52ca8 "
      "'WESTRING_ERROR_CANTOPEN', 栈参 [文件名])·报告体 ret 4 清栈→eax=0·esp 守恒＝"
      "**失败支返 NULL＝调用方判空支活码**")

# X4 报告体
rec4 = []
e = start([SEQ_C_err_report], {
    ("fn", 0x6F701610): stub_rec(rec4, "fmt2", 0, 0xC, argc=3),
    ("fn", 0x6F7028E0): stub_rec(rec4, "dialog", 0, 4, argc=1),
    ("fn", 0x6F771125): stub_rec(rec4, "cookie", 0, 0)}, ecx=FMT, edx=ARG2, pushes=(ARG1,))
got = e.run(0x6F702890)
buf = rec4[0][3][1]
ok4x = (got == 0 and names(rec4) == ["fmt2", "dialog", "cookie"]
        and rec4[0][:3] == ("fmt2", FMT, ARG2) and rec4[0][3][0] == ARG1 and rec4[0][3][2] == 0x104
        and rec4[1] == ("dialog", buf, 0, [0]) and e.regs["esp"] == STACK_TOP)
check("X4.report", ok4x,
      "FUN_6f702890 指令级执行对拍＝入栈实参 1→FUN_6f701610(ecx=格式串, edx=实参 2, 栈 [实参 1,"
      " 局部缓冲, 0x104])（ret 0xc 清栈）→FUN_6f7028e0(ecx=同一缓冲, edx=0, 栈 [0])（ret 4）→"
      "cookie→ret 4 清自身体 1 栈参＝esp 回到哨兵位")

# X5 对话框体
def run_dialog(cap, sel):
    rec = []
    e = start([SEQ_S1_err_dialog], {
        ("fn", 0x6F120634): stub_rec(rec, "501", "arg0", 0xC, argc=3),
        ("fn", 0x6F7002C0): stub_rec(rec, "expand", 0, 0),
        ("fn", 0x6F704C00): stub_rec(rec, "normalize", 0, 4, argc=1),
        ("fn", 0x6F700320): stub_rec(rec, "lookup", 0, 8, argc=2),
        ("fn", 0x6F14D670): stub_rec(rec, "hwnd", lambda em, a: 0x7777 if em.regs["ecx"] == 2 else 0x8888, 0),
        ("fn", 0x6F70A4C0): stub_rec(rec, "msgbox", 0, 8, argc=2),
        ("fn", 0x6F771125): stub_rec(rec, "cookie", 0, 0)}, ecx=TEXT, edx=cap, pushes=(sel,))
    got = e.run(0x6F7028E0)
    return rec, got, e.regs["esp"]


rec, got, sp = run_dialog(0, 0)
textbuf = rec[0][3][0]
capbuf = rec[3][2]
ok5a = (names(rec) == ["501", "expand", "normalize", "lookup", "hwnd", "msgbox", "cookie"]
        and rec[0][1] == TEXT and rec[0][3] == [textbuf, TEXT, 0x800]
        and rec[1] == ("expand", textbuf, 0x800, [])
        and rec[2] == ("normalize", textbuf, textbuf, [0x800])
        and rec[3][0:2] == ("lookup", 0x6FA574A0) and rec[3][3] == [0x3C, 0] and capbuf == textbuf + 0x800
        and rec[4][0:2] == ("hwnd", 2) and rec[5] == ("msgbox", 0x7777, 0, [textbuf, capbuf])
        and got == 0 and sp == STACK_TOP)
rec, got, sp = run_dialog(CAP, 9)
ok5b = (names(rec) == ["501", "expand", "normalize", "501", "expand", "msgbox", "cookie"]
        and rec[3][3] == [rec[4][1], CAP, 0x7FFFFFFF] and rec[4] == ("expand", rec[4][1], 0x3C, [])
        and rec[5] == ("msgbox", 9, 0, [rec[0][3][0], rec[3][3][0]]) and got == 0 and sp == STACK_TOP)
check("X5.dialog", ok5a and ok5b,
      "FUN_6f7028e0 指令级执行对拍 2 向量＝caption 0·选择子 0：501(文本→缓冲,0x800)→展开→"
      "规范(缓冲,缓冲,0x800)→FUN_6f700320(ecx=0x6fa574a0 'WESTRING_ERROR', edx=caption 缓冲, "
      "栈 [0x3c,0])（ret 8）→hwnd 取值器(ecx=2)→桩(ecx=前台窗, edx=0, 栈 [文本缓冲, caption "
      "缓冲])（ret 8）·caption 缓冲＝文本缓冲+0x800；caption 非 0·选择子 9：501(caption 缓冲,"
      "caption,0x7fffffff)→展开(0x3c)→零 lookup→桩(ecx=9 选择子直用, edx=0)＝ret 4 清选择子栈参")

# X6 双参格式化体
rec6 = []
e = start([SEQ_S2_fmt2], {
    ("fn", 0x6F120634): stub_rec(rec6, "501", "arg0", 0xC, argc=3),
    ("fn", 0x6F7002C0): stub_rec(rec6, "expand", 0, 0),
    ("fn", 0x6F1205D4): stub_rec(rec6, "578", 0, 0, argc=5),
    ("fn", 0x6F771125): stub_rec(rec6, "cookie", 0, 0)}, ecx=FMT, edx=ARG2, pushes=(ARG1, OUT, SIZE))
got = e.run(0x6F701610)
b2 = rec6[0][3][0]
b1 = rec6[1][3][0]
ok6x = (names(rec6) == ["501", "501", "expand", "expand", "578", "cookie"]
        and rec6[0][:3] == ("501", FMT, ARG2) and rec6[0][3] == [b2, ARG2, 0x7FFFFFFF]
        and rec6[1][3] == [b1, ARG1, 0x7FFFFFFF] and b2 + 0x104 == b1
        and rec6[2] == ("expand", b2, 0x104, []) and rec6[3] == ("expand", b1, 0x104, [])
        and rec6[4][3] == [OUT, SIZE, FMT, b2, b1] and got == 0 and e.regs["esp"] == STACK_TOP)
check("X6.fmt2", ok6x,
      "FUN_6f701610 指令级执行对拍（调用序 501×2→展开×2→578）＝501(局部 2,实参 2,"
      "0x7fffffff)→501(局部 1,实参 1,0x7fffffff)→展开(局部 2,0x104)→展开(局部 1,0x104)→"
      "Storm!578(cdecl)(栈 [出参,容量,"
      "格式串,局部 2,局部 1])→add esp,0x14→cookie→ret 0xc 清 3 栈参＝esp 回到哨兵位·局部 1＝"
      "局部 2+0x104")

# X7/X8 两小宿主
rec7 = []
e = start([SEQ_G1_host_savefile], {
    ("fn", 0x6F703240): stub_rec(rec7, "fopen", FILE, 0),
    ("fn", 0x6F705B30): stub_rec(rec7, "serialize", 0, 0),
    ("iat", 0x6F94E440): stub_rec(rec7, "fclose", 0, 0, argc=1)}, ecx=OBJ, edx=PATH)
got = e.run(0x6F705AF0)
ok7a = (got == 1 and names(rec7) == ["fopen", "serialize", "fclose"]
        and rec7[0][:3] == ("fopen", PATH, 0x6F962E4C) and rec7[1][1:3] == (OBJ, FILE)
        and rec7[2][3] == [FILE] and e.regs["esp"] == STACK_TOP)
rec7 = []
e = start([SEQ_G1_host_savefile], {
    ("fn", 0x6F703240): stub_rec(rec7, "fopen", 0, 0),
    ("fn", 0x6F705B30): stub_rec(rec7, "serialize", 0, 0),
    ("iat", 0x6F94E440): stub_rec(rec7, "fclose", 0, 0, argc=1)}, ecx=OBJ, edx=PATH)
got = e.run(0x6F705AF0)
ok7b = got == 0 and names(rec7) == ["fopen"] and e.regs["esp"] == STACK_TOP
check("X7.host_savefile", ok7a and ok7b,
      "FUN_6f705af0 指令级执行对拍 2 向量＝成功：fopen(路径,'wb')→FUN_6f705b30(对象,FILE*)→"
      "fclose(FILE*)（cdecl add esp,4）→eax=1／fopen 失败：直返 0 零后续调用＝esp 守恒")

BUF, LEN = 0x23000000, 0x4567


def run_extract(r279, fresult):
    rec = []

    def act(em, a):
        em.wr(a[1], BUF)
        em.wr(a[2], LEN)

    e = start([SEQ_G2_host_extract], {
        ("fn", 0x6F12069A): stub_rec(rec, "279", r279, 0x14, argc=5, action=act),
        ("fn", 0x6F703240): stub_rec(rec, "fopen", fresult, 0),
        ("fn", 0x6F1206A6): stub_rec(rec, "280", 0, 4, argc=1),
        ("iat", 0x6F94E438): stub_rec(rec, "fwrite", 0, 0, argc=4),
        ("iat", 0x6F94E440): stub_rec(rec, "fclose", 0, 0, argc=1)}, ecx=NAME, edx=PATH)
    got = e.run(0x6F702C50)
    return rec, got, e.regs["esp"] == STACK_TOP, e


rec, got, bal, em = run_extract(0, 0)
PB, PL = rec[0][3][1], rec[0][3][2]
ok8a = (got == 0 and names(rec) == ["279"] and bal and rec[0][1] == NAME and rec[0][2] == PATH
        and rec[0][3] == [NAME, PB, PL, 1, 0] and em.rd(PB) == BUF and em.rd(PL) == LEN)
rec, got, bal, em = run_extract(1, FILE)
ok8b = (got == 1 and bal and names(rec) == ["279", "fopen", "fwrite", "fclose", "280"]
        and rec[1][:3] == ("fopen", PATH, 0x6F962E4C) and rec[2][3] == [BUF, LEN, 1, FILE]
        and rec[3][3] == [FILE] and rec[4][3] == [BUF])
rec, got, bal, em = run_extract(1, 0)
ok8c = got == 0 and bal and names(rec) == ["279", "fopen", "280"] and rec[2][3] == [BUF]
check("X8.host_extract", ok8a and ok8b and ok8c,
      "FUN_6f702c50 指令级执行对拍 3 向量＝Storm!279(栈 [name,&buf,&len,1,0])（ret 0x14 清 5 栈参）"
      "返 0→直返 0／返非零→fopen(路径,'wb')→fwrite(buf,len,1,f)→fclose(f)→Storm!280(buf)"
      "（ret 4）→eax=1／fopen 失败→Storm!280(buf)→eax=0＝esp 守恒")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  fopen IAT [0x6f94e43c]＝e0122b 摘要既档名；fwrite/fclose IAT＝R176 增补四十二 B② 既钉复验")
emit("  Storm!501/578 桩（0x6f120634/0x6f1205d4）＝e0026/e0032/e0294 既档序号（槽 dword 直读复验）")
emit("  Storm!279/280/506/403 桩＝e0212/e0058/e0294/e0010 既档序号（槽 dword 直读复验）")
emit("  FUN_6f7002c0 WESTRING 展开体＝E-0321/e0264 既档；FUN_6f700320 键名转串体＝e0281 既档")
emit("  FUN_6f14d670 三态 hwnd 取值器/FUN_6f14d980 MessageBoxA 包装体＝e0138/e0146/e0228 既档")
emit("  FUN_6f771125＝__security_check_cookie 既档（e0020/e0099）")
emit("  Storm!578/403 桩序数（0x6f1205d4/0x6f1205ce）＝R177 增补四十三 B③ 导入描述符表走查互证")
emit("  memset 桩 0x6f7716ba＝R177 既钉（FUN_6f73a460 站 0x6f73a4d4 join）")
emit("  R177 死码带九体（WEUTimer 族七＋FUN_6f702450＋FUN_6f6ee1f0）与本刀 D7 六体零重叠＝带外扩展")
emit("  R177 沿留②「R176 沿留①两体另窗面·以其落库为准」＝本刀即该面（R178）")
emit("  CliffModel 条目 0x24 字节（块+0x58 计数/块+0x5c 数组·分配体 FUN_6f731960）＋CliffGeoset")
emit("  节点布局 {+0 prev,+4 next,+0xc 纹理槽数,+0x10 纹理槽表 0x18 步,+0x30 顶点数,+0x34 原始位置,")
emit("  +0x44 工作位置,+0x50 法线数,+0x54 法线,+0x64 UV 流,+0x70 绘制组数,+0x74 绘制组 0x18 步}")
emit("  ＝e0300 主体 L1614-1622 既档（R174 D2②内环站/R176 A①站对合·引用不重证）")
emit("  FUN_6f702560＝R176 增补四十二 B② 既钉（本刀 D3 站级复验·mode 2 'a' 站）")
emit("  FUN_6f748310＝R176 增补四十二 A① 既钉（本刀 D4 站级复验·lea ecx,[esi+0x18] 站）")
emit("  盲区声明＝对话框族宿主 FUN_6f6d7600/6f6da700/6f6f5c40/6f703020/6f7045a0/6f7046b0 与")
emit("    FUN_6f6e2eb0/6f73a460、文本规范体 FUN_6f704c00（跳表体）own-body＝站级·沿留按需；")
emit("    [0x6fbedf60/64/68] 全局链对象属未初始化数据段＝盘面零字节·维持 R176 读法不另裁定；")
emit("    D7 普查止于二层（FUN_6f7032a0 七宿主以上不追）")
emit("  沿留（第 179 轮起）＝①FUN_6f6ee1f0 own-body 逐句（R177 死码带成员·按需）②Storm!264 Storm 侧")
emit("  语义（Storm 域窗）③FUN_6f0e3830＝增补九 I1 待桥维持④增补九 I 清单其余项原样⑤本刀新增按需＝")
emit("  对话框族宿主 FUN_6f6d7600/6f6da700/6f6f5c40 own-body＋文本规范体 FUN_6f704c00（跳表体）own-body")
emit("  ＋存活候选链三层起（FUN_6f7032a0 七宿主可达性）／R176 沿留①（本刀两体）就此闭合")


# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
