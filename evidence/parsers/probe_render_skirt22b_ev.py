# -*- coding: utf-8 -*-
"""RENDER-SKIRT22-EV 续棒探针（render worldrender 台账 R181）：R179 沿留①闭合＝邻体独占 callee 三体
own-body 拼刀＝FUN_6f6e92b0（371B·62 条·CRegion 构造体）＋FUN_6f6fd8d0（24B·9 条·CRegion 名字拷贝体）
＋FUN_6f6fd950（38B·11 条·CRegion +0xdc/+0xe0 双字段 setter）＋二级死码定谳（静态面）。

来源注记：探针与摘要＝RENDER-SKIRT22-EV 续棒窗（sess_4630041d）死窗完成稿留盘件（2026-12-18 06:51 写成·
未落库），RENDER-SKIRT24-EV 接替窗 `--check` 复跑同哈希（sha256 3c0bf9ef…·11/11 PASS）核验后消化落库；
该稿基点停在 R179（自标 R180／增补四十六·带算术「十体→十三体」·沿留仍列 R179 沿留②）＝R180 已被
RENDER-SKIRT23-EV 续棒三占号并闭合该面 ⇒ 仅陈旧基点簿记行改写（头注轮号／死码带算术改机器断言／
[J] 沿留块）；证据断言 D1–D6／X1–X3 与 SEQ 钉值表零改动。

用法：
  python -I evidence/parsers/probe_render_skirt22b_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt22b_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt22b_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝三体 own-body 转录全库零登记；在库命中＝E-0252 批 c raw 的 FUN_6f6e92b0 Ghidra 伪码
〔引用不重证·D1b 逐字段对拍〕＋E-0234 h raw caller 关系＋写站 census 行四件；R179 增补四十五 E2＝站级
引用）。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期
探针、零视觉判读；只读盘面 Game.dll 与在库 raw/摘要。

定谳预览：
  ① FUN_6f6e92b0＝[0x6f6e92b0,0x6f6e9423) 371B·62 条·裸 ret·SEH 帧＋cookie＝thiscall (ecx=this)·
     eax=this＝**CRegion 构造体**：[this]=虚表 0x6fa57f18（COL 0x6facb6b4·类型描述符名
     '.?AVCRegion@@'＝类名坐实）→22 域清零／[+0xb4]=−1／[+0xe4]=−1／[+0xa8]=1→Storm!501(&this+4,
     空串,0x7fffffff)（名字 char[0x80]）→byte [+0xe8]=0→FUN_6f703460(edx=0xc,栈=3)→[+0x14c]。
  ② FUN_6f6fd8d0＝[0x6f6fd8d0,0x6f6fd8e8) 24B·9 条·ret 4＝Storm!501(this+4,源串,0x80)＝名字拷贝体。
  ③ FUN_6f6fd950＝[0x6f6fd950,0x6f6fd976) 38B·11 条·ret 8＝键比较门→[+0xe0]=值→[+0xdc]=键→
     call FUN_6f6ffbf0＝双字段 setter。
  ④ 三体唯一静态引用＝死码邻体 0x6f6ee2f0（增补四十五 D）各一站＝二级死码定谳（静态面）＝死码带
     十七体 2862B→二十体 3295B（基＝增补四十六 D2）。
  ⑤ 钉值表由机器解码生成（零手抄）；在库伪码写站表↔asm 写站表机械对拍；三体以指令级小解释器
     数值执行对拍（纯 python·零 unicorn/执行台）。
"""
import hashlib
import json
import re
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt22b-ev.txt")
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




def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def extent_from(va):
    """自真体起线性解码到首个 int3＝(右界开区间, 指令数)（入口无 int3 填充的体用此·勿用 host_extent）。"""
    n = 0
    a = va
    while rb(a, 1) != b"\xcc":
        x = next(md.disasm(rb(a, 16), a, 1), None)
        if x is None:
            break
        n += 1
        a += x.size
    return a, n

# ---------- 钉值表（机器解码生成·零手抄） ----------
SEQ_A_ctor = [
    (0x6F6E92B0, ("push", "ebp")),
    (0x6F6E92B1, ("mov", "ebp, esp")),
    (0x6F6E92B3, ("push", "-1")),
    (0x6F6E92B5, ("push", "0x6f9312ee")),
    (0x6F6E92BA, ("mov", "eax, dword ptr fs:[0]")),
    (0x6F6E92C0, ("push", "eax")),
    (0x6F6E92C1, ("push", "ecx")),
    (0x6F6E92C2, ("push", "esi")),
    (0x6F6E92C3, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0x6F6E92C8, ("xor", "eax, ebp")),
    (0x6F6E92CA, ("push", "eax")),
    (0x6F6E92CB, ("lea", "eax, [ebp - 0xc]")),
    (0x6F6E92CE, ("mov", "dword ptr fs:[0], eax")),
    (0x6F6E92D4, ("mov", "esi, ecx")),
    (0x6F6E92D6, ("mov", "dword ptr [ebp - 0x10], esi")),
    (0x6F6E92D9, ("mov", "dword ptr [esi], 0x6fa57f18")),
    (0x6F6E92DF, ("mov", "dword ptr [esi + 0x84], 0")),
    (0x6F6E92E9, ("mov", "dword ptr [esi + 0x88], 0")),
    (0x6F6E92F3, ("mov", "dword ptr [esi + 0x8c], 0")),
    (0x6F6E92FD, ("mov", "dword ptr [esi + 0x90], 0")),
    (0x6F6E9307, ("mov", "dword ptr [esi + 0x98], 0")),
    (0x6F6E9311, ("mov", "dword ptr [esi + 0x9c], 0")),
    (0x6F6E931B, ("mov", "dword ptr [esi + 0xa0], 0")),
    (0x6F6E9325, ("mov", "dword ptr [esi + 0xa4], 0")),
    (0x6F6E932F, ("mov", "dword ptr [esi + 0xbc], 0")),
    (0x6F6E9339, ("lea", "eax, [esi + 4]")),
    (0x6F6E933C, ("mov", "dword ptr [esi + 0xc0], 0")),
    (0x6F6E9346, ("mov", "dword ptr [esi + 0xc4], 0")),
    (0x6F6E9350, ("mov", "dword ptr [esi + 0xc8], 0")),
    (0x6F6E935A, ("mov", "dword ptr [esi + 0xcc], 0")),
    (0x6F6E9364, ("mov", "dword ptr [esi + 0xd0], 0")),
    (0x6F6E936E, ("mov", "dword ptr [esi + 0xd4], 0")),
    (0x6F6E9378, ("mov", "dword ptr [esi + 0xd8], 0")),
    (0x6F6E9382, ("mov", "dword ptr [esi + 0x14c], 0")),
    (0x6F6E938C, ("push", "0x7fffffff")),
    (0x6F6E9391, ("push", "0x6f950d90")),
    (0x6F6E9396, ("mov", "dword ptr [esi + 0xb8], 0")),
    (0x6F6E93A0, ("mov", "dword ptr [esi + 0xb4], 0xffffffff")),
    (0x6F6E93AA, ("mov", "dword ptr [esi + 0xb0], 0")),
    (0x6F6E93B4, ("mov", "dword ptr [esi + 0x94], 0")),
    (0x6F6E93BE, ("mov", "dword ptr [esi + 0xa8], 1")),
    (0x6F6E93C8, ("mov", "dword ptr [esi + 0xdc], 0")),
    (0x6F6E93D2, ("mov", "dword ptr [esi + 0xe4], 0xffffffff")),
    (0x6F6E93DC, ("mov", "dword ptr [esi + 0xe0], 0")),
    (0x6F6E93E6, ("push", "eax")),
    (0x6F6E93E7, ("mov", "dword ptr [ebp - 4], 0")),
    (0x6F6E93EE, ("mov", "byte ptr [esi + 0xe8], 0")),
    (0x6F6E93F5, ("call", "0x6f120634")),
    (0x6F6E93FA, ("push", "3")),
    (0x6F6E93FC, ("mov", "edx, 0xc")),
    (0x6F6E9401, ("lea", "ecx, [ebp - 0x10]")),
    (0x6F6E9404, ("call", "0x6f703460")),
    (0x6F6E9409, ("mov", "eax, dword ptr [eax]")),
    (0x6F6E940B, ("mov", "dword ptr [esi + 0x14c], eax")),
    (0x6F6E9411, ("mov", "eax, esi")),
    (0x6F6E9413, ("mov", "ecx, dword ptr [ebp - 0xc]")),
    (0x6F6E9416, ("mov", "dword ptr fs:[0], ecx")),
    (0x6F6E941D, ("pop", "ecx")),
    (0x6F6E941E, ("pop", "esi")),
    (0x6F6E941F, ("mov", "esp, ebp")),
    (0x6F6E9421, ("pop", "ebp")),
    (0x6F6E9422, ("ret", "")),
]
SEQ_B_namecopy = [
    (0x6F6FD8D0, ("push", "ebp")),
    (0x6F6FD8D1, ("mov", "ebp, esp")),
    (0x6F6FD8D3, ("push", "0x80")),
    (0x6F6FD8D8, ("push", "dword ptr [ebp + 8]")),
    (0x6F6FD8DB, ("lea", "eax, [ecx + 4]")),
    (0x6F6FD8DE, ("push", "eax")),
    (0x6F6FD8DF, ("call", "0x6f120634")),
    (0x6F6FD8E4, ("pop", "ebp")),
    (0x6F6FD8E5, ("ret", "4")),
]
SEQ_C_setter = [
    (0x6F6FD950, ("push", "ebp")),
    (0x6F6FD951, ("mov", "ebp, esp")),
    (0x6F6FD953, ("mov", "edx, dword ptr [ebp + 8]")),
    (0x6F6FD956, ("cmp", "edx, dword ptr [ecx + 0xdc]")),
    (0x6F6FD95C, ("je", "0x6f6fd972")),
    (0x6F6FD95E, ("mov", "eax, dword ptr [ebp + 0xc]")),
    (0x6F6FD961, ("mov", "dword ptr [ecx + 0xe0], eax")),
    (0x6F6FD967, ("mov", "dword ptr [ecx + 0xdc], edx")),
    (0x6F6FD96D, ("call", "0x6f6ffbf0")),
    (0x6F6FD972, ("pop", "ebp")),
    (0x6F6FD973, ("ret", "8")),
]
##### dead_parent SEQ (R179 D 复验用)
SEQ_DEAD_PARENT = [
    (0x6F6EE2F0, ("push", "ebp")),
    (0x6F6EE2F1, ("mov", "ebp, esp")),
    (0x6F6EE2F3, ("push", "-1")),
    (0x6F6EE2F5, ("push", "0x6f9316d1")),
    (0x6F6EE2FA, ("mov", "eax, dword ptr fs:[0]")),
    (0x6F6EE300, ("push", "eax")),
    (0x6F6EE301, ("sub", "esp, 8")),
    (0x6F6EE304, ("push", "esi")),
    (0x6F6EE305, ("push", "edi")),
    (0x6F6EE306, ("mov", "eax, dword ptr [0x6fb6a774]")),
    (0x6F6EE30B, ("xor", "eax, ebp")),
    (0x6F6EE30D, ("push", "eax")),
    (0x6F6EE30E, ("lea", "eax, [ebp - 0xc]")),
    (0x6F6EE311, ("mov", "dword ptr fs:[0], eax")),
    (0x6F6EE317, ("mov", "edi, ecx")),
    (0x6F6EE319, ("push", "0")),
    (0x6F6EE31B, ("push", "0x478")),
    (0x6F6EE320, ("push", "0x6fa57ff8")),
    (0x6F6EE325, ("push", "0x150")),
    (0x6F6EE32A, ("call", "0x6f120628")),
    (0x6F6EE32F, ("mov", "dword ptr [ebp - 0x10], eax")),
    (0x6F6EE332, ("mov", "dword ptr [ebp - 0x14], eax")),
    (0x6F6EE335, ("mov", "dword ptr [ebp - 4], 0")),
    (0x6F6EE33C, ("test", "eax, eax")),
    (0x6F6EE33E, ("je", "0x6f6ee34b")),
    (0x6F6EE340, ("mov", "ecx, eax")),
    (0x6F6EE342, ("call", "0x6f6e92b0")),
    (0x6F6EE347, ("mov", "esi, eax")),
    (0x6F6EE349, ("jmp", "0x6f6ee34d")),
    (0x6F6EE34B, ("xor", "esi, esi")),
    (0x6F6EE34D, ("movdqu", "xmm0, xmmword ptr [edi + 0x84]")),
    (0x6F6EE355, ("mov", "ecx, esi")),
    (0x6F6EE357, ("mov", "dword ptr [ebp - 4], 0xffffffff")),
    (0x6F6EE35E, ("movdqu", "xmmword ptr [esi + 0x84], xmm0")),
    (0x6F6EE366, ("mov", "eax, dword ptr [edi + 0x94]")),
    (0x6F6EE36C, ("mov", "dword ptr [esi + 0x94], eax")),
    (0x6F6EE372, ("lea", "eax, [edi + 4]")),
    (0x6F6EE375, ("push", "eax")),
    (0x6F6EE376, ("call", "0x6f6fd8d0")),
    (0x6F6EE37B, ("push", "dword ptr [ebp + 8]")),
    (0x6F6EE37E, ("mov", "eax, dword ptr [edi + 0xac]")),
    (0x6F6EE384, ("mov", "ecx, esi")),
    (0x6F6EE386, ("mov", "dword ptr [esi + 0xac], eax")),
    (0x6F6EE38C, ("push", "dword ptr [edi + 0xdc]")),
    (0x6F6EE392, ("call", "0x6f6fd950")),
    (0x6F6EE397, ("mov", "eax, dword ptr [edi + 0x14c]")),
    (0x6F6EE39D, ("mov", "dword ptr [esi + 0x14c], eax")),
    (0x6F6EE3A3, ("mov", "eax, esi")),
    (0x6F6EE3A5, ("mov", "ecx, dword ptr [ebp - 0xc]")),
    (0x6F6EE3A8, ("mov", "dword ptr fs:[0], ecx")),
    (0x6F6EE3AF, ("pop", "ecx")),
    (0x6F6EE3B0, ("pop", "edi")),
    (0x6F6EE3B1, ("pop", "esi")),
    (0x6F6EE3B2, ("mov", "esp, ebp")),
    (0x6F6EE3B4, ("pop", "ebp")),
    (0x6F6EE3B5, ("ret", "4")),
]

# ---------- D1 FUN_6f6e92b0 own-body＝CRegion 构造体 ----------
VT = 0x6FA57F18
e8a, e9a, imma = scan_xrefs(0x6F6E92B0)
sA = ins_map(0x6F6E92B0, 0x173)
col = u32(VT - 4)
td = u32(col + 12)
def imm_txt(v):
    """capstone 立即数渲染：0..9 十进制·其余 0x 形。"""
    return str(v) if v <= 9 else "%#x" % v


EXP_IMM = [
    (0x6F6E92D9, 0x00, 0x6FA57F18), (0x6F6E92DF, 0x84, 0), (0x6F6E92E9, 0x88, 0),
    (0x6F6E92F3, 0x8C, 0), (0x6F6E92FD, 0x90, 0), (0x6F6E9307, 0x98, 0), (0x6F6E9311, 0x9C, 0),
    (0x6F6E931B, 0xA0, 0), (0x6F6E9325, 0xA4, 0), (0x6F6E932F, 0xBC, 0), (0x6F6E933C, 0xC0, 0),
    (0x6F6E9346, 0xC4, 0), (0x6F6E9350, 0xC8, 0), (0x6F6E935A, 0xCC, 0), (0x6F6E9364, 0xD0, 0),
    (0x6F6E936E, 0xD4, 0), (0x6F6E9378, 0xD8, 0), (0x6F6E9382, 0x14C, 0), (0x6F6E9396, 0xB8, 0),
    (0x6F6E93A0, 0xB4, 0xFFFFFFFF), (0x6F6E93AA, 0xB0, 0), (0x6F6E93B4, 0x94, 0),
    (0x6F6E93BE, 0xA8, 1), (0x6F6E93C8, 0xDC, 0), (0x6F6E93D2, 0xE4, 0xFFFFFFFF), (0x6F6E93DC, 0xE0, 0),
]
asm_imm = [(a, o) for a, (m, o) in SEQ_A_ctor
           if m == "mov" and o.startswith("dword ptr [esi") and not o.endswith(", eax")]
exp_imm_ops = [(a, ("mov", "dword ptr [esi], 0x6fa57f18") if off == 0
                else ("mov", "dword ptr [esi + %#x], %s" % (off, imm_txt(val))))
           for a, off, val in EXP_IMM]
ok1 = (len(SEQ_A_ctor) == 62 and all(sA.get(a) == e for a, e in SEQ_A_ctor)
       and SEQ_A_ctor[-1] == (0x6F6E9422, ("ret", "")) and pad(0x6F6E9423) == 13
       and rb(0x6F6E9430, 6) == b"\x55\x8b\xec\x6a\xff\x68"
       and rb(0x6F6E92B0, 10) == b"\x55\x8b\xec\x6a\xff\x68\xee\x12\x93\x6f"
       and all(sA.get(a) == e for a, e in exp_imm_ops) and len(asm_imm) == 26
       and sA.get(0x6F6E93EE) == ("mov", "byte ptr [esi + 0xe8], 0")
       and sA.get(0x6F6E938C) == ("push", "0x7fffffff") and sA.get(0x6F6E9391) == ("push", "0x6f950d90")
       and sA.get(0x6F6E9339) == ("lea", "eax, [esi + 4]") and sA.get(0x6F6E93E6) == ("push", "eax")
       and sA.get(0x6F6E93F5) == ("call", "0x6f120634") and thunk_ordinal(0x6F120634) == 501
       and sA.get(0x6F6E93FA) == ("push", "3") and sA.get(0x6F6E93FC) == ("mov", "edx, 0xc")
       and sA.get(0x6F6E9401) == ("lea", "ecx, [ebp - 0x10]") and sA.get(0x6F6E9404) == ("call", "0x6f703460")
       and sA.get(0x6F6E9409) == ("mov", "eax, dword ptr [eax]")
       and sA.get(0x6F6E940B) == ("mov", "dword ptr [esi + 0x14c], eax")
       and sA.get(0x6F6E9411) == ("mov", "eax, esi") and rb(0x6F9312EE, 12) == bytes.fromhex("8b5424088d420c8b4af433c8")
       and col == 0x6FACB6B4 and u32(col) == 0 and u32(col + 4) == 0 and u32(col + 8) == 0
       and td == 0x6FBB36E0 and rb(td + 8, 14) == b".?AVCRegion@@\x00"
       and u32(VT) == 0x6F6EE6D0 and u32(VT + 4) == 0x6F6EBC10 and u32(VT + 8) == 1
       and cstr(0x6F950D90) == b"" and u32(0x6FB6A558 + 0xC * 4) == 0x8080FF and rb(0x6FA54518 + 3, 1) == b"\xff"
       and e8a == [0x6F6EE342] and e9a == [] and imma == [])
check("D1.fun6f6e92b0", ok1,
      "FUN_6f6e92b0 extent＝[0x6f6e92b0,0x6f6e9423) 371B·62 条·裸 ret @0x6f6e9422·前 14 int3·尾 13 int3→"
      "FUN_6f6e9430＝55 8b ec＋SEH 帧（push -1／push SEH 处理器短桩 0x6f9312ee〔帧定位形 8b542408…〕／fs:[0] 摘挂）＋cookie "
      "0x6fb6a774·[ebp-4] EH 态＝thiscall (ecx=this)·零栈参·eax=this＝**CRegion 构造体**："
      "[this]=0x6fa57f18 虚表（COL 0x6facb6b4·sig 0·类型描述符 0x6fbb36e0 名 '.?AVCRegion@@'＝**类名坐实**"
      "·增补四十五 D「类名候选」就此定谳·vt 槽 2＝slot0 0x6f6ee6d0／slot1 0x6f6ebc10 空 ret）→22 域清零"
      "＋[+0xb4]=−1／[+0xe4]=−1／[+0xa8]=1→Storm!501(&this+4, 空串 0x6f950d90, 0x7fffffff)（名字成员"
      " char[0x80]＝+4..+0x83·ret 0xc）→byte [+0xe8]=0→FUN_6f703460(ecx=&[ebp-0x10], edx=0xc, 栈=3)"
      "（取色体·E-0252/E-0268 既档·ret 4）→[+0x14c]=*出参（静态表＝DAT_6fb6a558[12]=0x8080ff·"
      "α=DAT_6fa54518[3]=0xff）＝caller E8 恰 1＝0x6f6ee342∈邻体 0x6f6ee2f0")

# ---------- D1b 在库 raw 伪码 ↔ asm 写站表逐字段对拍 ----------
RAW_C = os.path.join(REPO, "evidence", "raw", "out-20261117044003-e0252-c-followups-t5u3.json")


def raw_items(path):
    doc = json.loads(open(path, "rb").read().decode("utf-8"))
    out = []

    def walk(o):
        if isinstance(o, dict):
            if (isinstance(o.get("address"), str) and ("pseudocode" in o or "calls" in o)) \
                    or (isinstance(o.get("parameters"), dict) and isinstance(o.get("normalized_result"), list)):
                out.append(o)
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)
        elif isinstance(o, str) and len(o) > 200 and o.lstrip()[:1] in "{[":
            try:
                walk(json.loads(o))
            except Exception:
                pass

    walk(doc)
    return out


item = [x for x in raw_items(RAW_C) if x.get("address", "").lower() == "0x6f6e92b0" and "pseudocode" in x][0]
pc = item["pseudocode"].replace("\r\n", "\n")
p_field = sorted((int(m.group(1), 16) * 4, int(m.group(2), 0) & 0xFFFFFFFF)
                 for m in re.finditer(r"in_ECX\[(0x[0-9a-f]+)\] = (-?0x[0-9a-f]+|\d+);", pc))
a_field = sorted((off, val) for a, off, val in EXP_IMM if off != 0)
p_byte = re.findall(r"\*\(undefined1 \*\)\(in_ECX \+ (0x[0-9a-f]+)\) = (\d+);", pc)
ok1b = (item.get("status") == "ok" and len(p_field) == 25 and p_field == a_field
        and "*in_ECX = CRegion::vftable;" in pc and p_byte == [("0x3a", "0")]
        and "Ordinal_501(in_ECX + 1,&DAT_6f950d90,0x7fffffff,uVar1);" in pc
        and "FUN_6f703460(3);" in pc and "in_ECX[0x53] = *puVar2;" in pc)
check("D1b.raw_pseudo_join", ok1b,
      "在库 raw 伪码对拍＝E-0252 批 c raw（out-20261117044003-e0252-c-followups-t5u3.json·items[3]·"
      "status ok·2026-11-17 batch_decompile 既有结果＝引用不重证）：伪码 25 条 in_ECX[idx] 字面写站"
      "（offset×4·值）与 asm 25 条字段立即数写站**全等**＋虚表写 '*in_ECX = CRegion::vftable'（asm 第 26 条）"
      "＋byte 站 "
      "[+0xe8]=0＋Storm!501(&this+4,空串,0x7fffffff)＋FUN_6f703460(3)→[+0x14c]＝Ghidra 类符号"
      "CRegion 与本刀 RTTI 直读同源互证")

# ---------- D2 FUN_6f6fd8d0 own-body＝CRegion 名字拷贝体 ----------
e8b, e9b, immb = scan_xrefs(0x6F6FD8D0)
sB = ins_map(0x6F6FD8D0, 0x18)
ok2 = (len(SEQ_B_namecopy) == 9 and all(sB.get(a) == e for a, e in SEQ_B_namecopy)
       and SEQ_B_namecopy[-1] == (0x6F6FD8E5, ("ret", "4")) and pad(0x6F6FD8E8) == 8
       and rb(0x6F6FD8F0, 9) == b"\x55\x8b\xec\x8b\x91\xa8\x00\x00\x00"
       and SEQ_B_namecopy[2] == (0x6F6FD8D3, ("push", "0x80"))
       and SEQ_B_namecopy[3] == (0x6F6FD8D8, ("push", "dword ptr [ebp + 8]"))
       and SEQ_B_namecopy[4] == (0x6F6FD8DB, ("lea", "eax, [ecx + 4]"))
       and e8b == [0x6F6EE376] and e9b == [] and immb == [])
check("D2.fun6f6fd8d0", ok2,
      "FUN_6f6fd8d0 extent＝[0x6f6fd8d0,0x6f6fd8e8) 24B·9 条·55 8b ec·ret 4 @0x6f6fd8e5·前 10 int3·尾 8 int3→"
      "FUN_6f6fd8f0（55 8b ec 8b 91 a8 00 00 00 邻体·不取）＝thiscall (ecx=this, 栈=源串指针)→"
      "push 0x80／push 源串／lea eax,[ecx+4]→call Storm!501(桩 0x6f120634·ret 0xc)＝**CRegion 名字拷贝体"
      "（上限 0x80 字节·与 D1 名字成员 char[0x80] 同域）**＝caller E8 恰 1＝0x6f6ee376∈邻体 0x6f6ee2f0")

# ---------- D3 FUN_6f6fd950 own-body＝CRegion +0xdc/+0xe0 双字段 setter ----------
e8c, e9c, immc = scan_xrefs(0x6F6FD950)
sC = ins_map(0x6F6FD950, 0x26)
e8n, e9n, immn = scan_xrefs(0x6F6FFBF0)
ok3 = (len(SEQ_C_setter) == 11 and all(sC.get(a) == e for a, e in SEQ_C_setter)
       and SEQ_C_setter[-1] == (0x6F6FD973, ("ret", "8")) and pad(0x6F6FD976) == 10
       and rb(0x6F6FD980, 8) == b"\x55\x8b\xec\x83\xec\x34\xf3\x0f"
       and SEQ_C_setter[3] == (0x6F6FD956, ("cmp", "edx, dword ptr [ecx + 0xdc]"))
       and SEQ_C_setter[6] == (0x6F6FD961, ("mov", "dword ptr [ecx + 0xe0], eax"))
       and SEQ_C_setter[7] == (0x6F6FD967, ("mov", "dword ptr [ecx + 0xdc], edx"))
       and SEQ_C_setter[8] == (0x6F6FD96D, ("call", "0x6f6ffbf0"))
       and e8c == [0x6F6EE392] and e9c == [] and immc == []
       and e8n == [0x6F6FD96D] and e9n == [0x6F6F2F72] and immn == [])
check("D3.fun6f6fd950", ok3,
      "FUN_6f6fd950 extent＝[0x6f6fd950,0x6f6fd976) 38B·11 条·55 8b ec·ret 8 @0x6f6fd973·前 5 int3·尾 10 int3＝"
      "thiscall (ecx=this, 栈=键, 值)→edx=键→cmp edx,[this+0xdc]→相等直返（零调用）／不等→"
      "[this+0xe0]=值→[this+0xdc]=键→call FUN_6f6ffbf0(ecx=this)＝**CRegion +0xdc/+0xe0 双字段 setter"
      "（键比较门·变更后调应用体）**＝caller E8 恰 1＝0x6f6ee392∈邻体 0x6f6ee2f0；应用体 FUN_6f6ffbf0 "
      "caller＝E8 恰 1（本站）＋E9 恰 1＝0x6f6f2f72∈FUN_6f6f2f60 尾跳（非独占）")

# ---------- D4 邻体 0x6f6ee2f0 三站 ABI 复验（增补四十五 D 互证） ----------
sP = ins_map(0x6F6EE2F0, 0xC8)
ok4 = (len(SEQ_DEAD_PARENT) == 56 and all(sP.get(a) == e for a, e in SEQ_DEAD_PARENT)
       and SEQ_DEAD_PARENT[-1] == (0x6F6EE3B5, ("ret", "4")) and pad(0x6F6EE3B8) == 8
       and sP.get(0x6F6EE340) == ("mov", "ecx, eax") and sP.get(0x6F6EE347) == ("mov", "esi, eax")
       and sP.get(0x6F6EE355) == ("mov", "ecx, esi") and sP.get(0x6F6EE372) == ("lea", "eax, [edi + 4]")
       and sP.get(0x6F6EE375) == ("push", "eax") and sP.get(0x6F6EE37B) == ("push", "dword ptr [ebp + 8]")
       and sP.get(0x6F6EE384) == ("mov", "ecx, esi") and sP.get(0x6F6EE38C) == ("push", "dword ptr [edi + 0xdc]")
       and sP.get(0x6F6EE34D) == ("movdqu", "xmm0, xmmword ptr [edi + 0x84]")
       and sP.get(0x6F6EE35E) == ("movdqu", "xmmword ptr [esi + 0x84], xmm0")
       and sP.get(0x6F6EE39D) == ("mov", "dword ptr [esi + 0x14c], eax")
       and sP.get(0x6F6EE319) == ("push", "0") and sP.get(0x6F6EE31B) == ("push", "0x478")
       and sP.get(0x6F6EE320) == ("push", "0x6fa57ff8") and sP.get(0x6F6EE325) == ("push", "0x150")
       and sP.get(0x6F6EE32A) == ("call", "0x6f120628") and thunk_ordinal(0x6F120628) == 401
       and cstr(0x6FA57FF8).endswith(b"Source\\WorldEdit/CRegion.cpp"))
check("D4.parent_abi", ok4,
      "邻体 0x6f6ee2f0（增补四十五 D·CRegion 堆复制体）[0x6f6ee2f0,0x6f6ee3b8) 200B·56 条·ret 4 复验＝"
      "三站 ABI 对合：①mov ecx,eax→call ctor（零栈参·eax=this 回存 esi）②mov ecx,esi／lea eax,[edi+4]／"
      "push eax→call 名字拷贝体（1 栈参＝ret 4 对合）③push [ebp+8]／push [edi+0xdc]／mov ecx,esi→call "
      "setter（2 栈参＝ret 8 对合·callee [ebp+8]=源键·[ebp+0xc]=外参）＋分配点复验＝Storm!401(0x150,"
      "'…/WorldEdit/CRegion.cpp',0x478,0)＝**三体即 CRegion 构造／名字拷贝／键值 setter·对象 0x150 字节**")

# ---------- D5 二级死码定谳（静态面） ----------
DEAD3 = [(0x6F6E92B0, 14, 0x6F6EE342), (0x6F6FD8D0, 10, 0x6F6EE376), (0x6F6FD950, 5, 0x6F6EE392)]
ok5 = True
for t, want_pad, site in DEAD3:
    c = census(t)
    ok5 = ok5 and c["pad"] == want_pad and c["pad"] >= 2 and c["e8"] == [site] \
        and not (c["e9"] or c["push"] or c["lit"] or c["lit8"] or c["lit10"] or c["dw"]) \
        and host_extent(site)[0] == 0x6F6EE2F0
cp = census(0x6F6EE2F0)
ok5 = ok5 and cp["pad"] == 1 and not (cp["e8"] or cp["e9"] or cp["push"] or cp["lit"] or cp["lit8"]
                                       or cp["lit10"] or cp["dw"]) and rb(0x6F6EE2EF, 1) == b"\xcc"
# 死码带算术（机器断言·基＝增补四十五 E3 十体 1173B＋增补四十六 D2 +1689B＝十七体 2862B）
EXT3 = (0x6F6E9423 - 0x6F6E92B0, 0x6F6FD8E8 - 0x6F6FD8D0, 0x6F6FD976 - 0x6F6FD950)
BAND_B0, BAND_N0 = 1173 + 1689, 10 + 7
SUM3, N3 = sum(EXT3), len(DEAD3)
ok5 = ok5 and EXT3 == (371, 24, 38) and SUM3 == 433 and BAND_B0 == 2862 and BAND_N0 == 17 \
    and BAND_B0 + SUM3 == 3295 and BAND_N0 + N3 == 20
check("D5.dead_second_level", ok5,
      "二级死码定谳（静态面·通道 0 前置填充／1 E8／2 E9／3 push-imm32／4 .rdata+.data+_RDATA dword／8 全文件 "
      "literal／10 RVA 形 literal 逐体·二进制级 5/6/7/9＝增补四十三 D② 同哈希全局既钉复用）＝三体各自"
      "唯一静态引用＝邻体 0x6f6ee2f0 内一站（E8 恰 1·余六通道全零·入口前填充 14/10/5 int3＝无顺落）"
      "＋邻体本身体七通道全零复验（单 int3 对齐填充＝增补四十五 A 粘连勘正同形）⇒ **caller 死码且无其他"
      f"静态引用＝三体二级死码定谳**＝调试报表残留死码带并入三体 {SUM3}B（{EXT3[0]}+{EXT3[1]}+{EXT3[2]}）"
      f"⇒ 十七体 {BAND_B0}B→二十体 {BAND_B0 + SUM3}B（站级算术·基＝增补四十六 D2 十七体）")

# ---------- D6 下游站级（取色体／应用体／虚表槽头／在库 census 行） ----------
def in_body(start, site):
    """站归容＝自真体起线性解码到 int3（指令起点判 cc·不吃指令内 0xcc 位移字节）的指令边界包含。"""
    a = start
    while rb(a, 1) != b"\xcc":
        if a == site:
            return True
        if a > site:
            return False
        x = next(md.disasm(rb(a, 16), a, 1), None)
        if x is None:
            return False
        a += x.size
    return False


cc_boundary_start = host_extent(0x6F6E9404)[0]
sG = ins_map(0x6F703460, 0x1E)
sN = ins_map(0x6F6FFBF0, 0x85)
sS0 = ins_map(0x6F6EE6D0, 0x60)
e8g, e9g, immg = scan_xrefs(0x6F703460)
e8f, e9f, immf = scan_xrefs(0x6F6F2F60)
hFs, hFe, hFi, hFo = host_extent(0x6F6F2F72)
RAW_H = os.path.join(REPO, "evidence", "raw", "out-20261115043331-e0234h-mgr-writers-g7jy.json")
hi = [x for x in raw_items(RAW_H) if x.get("address", "").lower() in ("0x6f6fd950", "0x6f6ffbf0") and "calls" in x]
h_calls = {x["address"].lower(): x["calls"] for x in hi}
SUM_LINES = [
    ("e0223ev85-linkpool.txt", "W 0x6f6e92f3 func=0x6f6e92b0 fp=0x90,0x94,0xc4 TEX!"),
    ("e0250i-pathev-asm.txt", "6f6e9311: mov    dword ptr [esi + 0x9c], 0"),
    ("e0313g-fhdrv-ev2-static.txt", "0x6f6e93aa  mov imm32 imm=0x0  [heur 0x6f6e92b0]"),
]
sum_ok = all(any(needle in ln for ln in open(os.path.join(REPO, "evidence", "summaries", fn), "rb")
                 .read().decode("utf-8", "replace").split("\n")) for fn, needle in SUM_LINES)
RAW_A = os.path.join(REPO, "evidence", "raw", "out-20261117043358-e0252-a-tilechain-m2jr.json")
g_callers = sorted({c.lower() for x in raw_items(RAW_A)
                    if isinstance(x.get("parameters"), dict) and isinstance(x.get("normalized_result"), list)
                    and x["parameters"].get("procedure", "").lower() == "0x6f703460"
                    for c in x["normalized_result"] if isinstance(c, str)})
raw74 = open(os.path.join(REPO, "evidence", "raw", "out-20261118104056-e0274g-segwriters-n4pw.json"), "rb").read()
raw83 = open(os.path.join(REPO, "evidence", "raw", "out-20261118152931-e0283a-writers-99vt.json"), "rb").read()
ok6 = (all(sG.get(a) == e for a, e in [
            (0x6F703460, ("push", "ebp")), (0x6F703463, ("mov", "eax, dword ptr [edx*4 + 0x6fb6a558]")),
            (0x6F70346A, ("mov", "dword ptr [ecx], eax")), (0x6F70346C, ("mov", "eax, dword ptr [ebp + 8]")),
            (0x6F70346F, ("mov", "al, byte ptr [eax + 0x6fa54518]")), (0x6F703475, ("mov", "byte ptr [ecx + 3], al")),
            (0x6F703478, ("mov", "eax, ecx")), (0x6F70347B, ("ret", "4"))]) and pad(0x6F70347E) == 2
        and e8g == [0x6F6E9404, 0x6F703439, 0x6F71401A, 0x6F725213, 0x6F725C45, 0x6F75C985] and e9g == []
        and extent_from(0x6F6FFBF0) == (0x6F6FFC75, 46) and sN.get(0x6F6FFC74) == ("ret", "")
        and all(sN.get(a) == e for a, e in [
            (0x6F6FFBF7, ("mov", "esi, ecx")), (0x6F6FFBF9, ("call", "0x6f6ecc30")),
            (0x6F6FFBFE, ("cmp", "dword ptr [esi + 0xdc], 0")), (0x6F6FFC07, ("cmp", "dword ptr [esi + 0xe0], 0")),
            (0x6F6FFC10, ("mov", "ecx, dword ptr [esi + 0x94]")), (0x6F6FFC19, ("call", "0x6f727fd0"))])
        and (hFs, hFe, len(hFo)) == (0x6F6F2F60, 0x6F6F2F77, 9)
        and e8f == [0x6F6EE05A, 0x6F6F3026, 0x6F6FD942] and e9f == [] and immf == []
        and sS0.get(0x6F6EE6D3) == ("mov", "eax, dword ptr [ecx + 0x90]")
        and sS0.get(0x6F6EE6D9) == ("mov", "edx, dword ptr [ecx + 0x8c]")
        and sS0.get(0x6F6EE6DF) == ("sub", "eax, dword ptr [ecx + 0x88]")
        and sS0.get(0x6F6EE6E5) == ("sub", "edx, dword ptr [ecx + 0x84]") and rb(0x6F6EBC10, 1) == b"\xc3"
        and h_calls == {"0x6f6fd950": ["0x6f6ee2f0"], "0x6f6ffbf0": ["0x6f6f2f60", "0x6f6fd950"]} and sum_ok
        and len(g_callers) == len(e8g) == 6
        and all(in_body(int(c, 16), s) for c, s in zip(g_callers, e8g))
        and re.search(rb'"address":\s*"0x6f6fd961"', raw74) is not None
        and re.search(rb'"address":\s*"0x6f6e9350"', raw83) is not None
        and cc_boundary_start == 0x6F6E935D and in_body(0x6F6E92B0, 0x6F6E9404))
check("D6.downstream_stations", ok6,
      "下游站级：取色体 FUN_6f703460 [0x6f703460,0x6f70347e) 30B·10 条·ret 4（出参 {dword=DAT_6fb6a558[edx],"
      " byte+3=DAT_6fa54518[栈参]}·caller E8 恰 6 六宿主＝与 E-0252 a raw procedure_callers 六宿主同表"
      "〔含存续宿主·非死码·站归容＝自六宿主真体起线性解码包含六站〕；cc 边界回扫在构造体内撞 "
      "[esi+0xcc] 位移字节＝假起点 0x6f6e935d（机器实证·站归容改线性包含）；应用体 FUN_6f6ffbf0 "
      "[0x6f6ffbf0,0x6f6ffc75) 133B·46 条·裸 ret＝call FUN_6f6ecc30→门 [+0xdc]≠0∧[+0xe0]=0→"
      "ecx=[this+0x94]→call FUN_6f727fd0(…,1)…（own-body 沿留）；尾跳桩 FUN_6f6f2f60 "
      "[0x6f6f2f60,0x6f6f2f77) 23B·9 条（E9→应用体·caller E8 恰 3＝0x6f6ee05a/0x6f6f3026/0x6f6fd942）"
      "＝应用体非独占·不入死码带；vt slot0 0x6f6ee6d0 体头＝读 [+0x90]−[+0x88]／[+0x8c]−[+0x84] "
      "矩形宽高域（own-body 沿留）·slot1 0x6f6ebc10＝裸 ret；在库 join＝E-0234 h raw procedure_callers"
      "（0x6f6fd950←0x6f6ee2f0／0x6f6ffbf0←0x6f6f2f60+0x6f6fd950 同值）＋写站 census 行四件"
      "（E-0223 R85 链池 0x6f6e92f3／E-0250 i 路径 0x6f6e9311／E-0313 g 零值写站 0x6f6e93aa／"
      "E-0274 g·E-0283 a raw 站行 0x6f6fd961·0x6f6e9350）站址全等")

import re

# ---------- X 指令级小解释器数值执行对拍（纯 python·步数上限护栏·零 unicorn/执行台） ----------
M32 = 0xFFFFFFFF
REGS = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")
SENTINEL = 0xDEAD0000
STACK_TOP = 0x30008000
OBJ, SRC, KEY, VAL = 0x21000000, 0x22000000, 0x22001000, 0x22002000
POISON = 0xCD


def norm(tok):
    """fs:[N] 段前缀操作数＝映射到线性地址 N（本刀 FS:[0]→地址 0＝独立于对象/栈址）。"""
    return tok.replace("fs:[", "[")


class Emu:
    """只实现本刀钉值表用到的指令形（字节寻址内存·byte/dword 两宽度）；code/nxt 由已与盘面字节
    全等核过的钉值表合并而成。"""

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

    def rb(self, a):
        return self.mem.get(a & M32, 0)

    def rd(self, a):
        a &= M32
        m = self.mem
        return m.get(a, 0) | m.get(a + 1, 0) << 8 | m.get(a + 2, 0) << 16 | m.get(a + 3, 0) << 24

    def wrb(self, a, v):
        self.mem[a & M32] = v & 0xFF

    def wr(self, a, v):
        a &= M32
        for k in range(4):
            self.mem[a + k] = (v >> (8 * k)) & 0xFF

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
        tok = norm(tok).strip()
        if tok in REGS:
            return self.regs[tok]
        if tok.startswith("dword ptr ["):
            return self.rd(self.mem_addr(tok[11:-1]))
        if tok.startswith("byte ptr ["):
            return self.rb(self.mem_addr(tok[10:-1]))
        return int(tok, 0) & M32

    def dst(self, tok):
        tok = norm(tok).strip()
        if tok in REGS:
            return ("r", tok, 4)
        if tok.startswith("byte ptr ["):
            return ("m", self.mem_addr(tok[10:-1]), 1)
        return ("m", self.mem_addr(tok[11:-1]), 4)

    def setf(self, res):
        res &= M32
        self.flags["zf"] = res == 0
        self.flags["sf"] = bool(res >> 31)
        self.flags["of"] = False

    def store(self, d, v):
        if d[0] == "r":
            self.regs[d[1]] = v & M32
        elif d[2] == 1:
            self.wrb(d[1], v)
        else:
            self.wr(d[1], v)

    def run(self, entry, max_steps=200000):
        pc = entry
        while pc != SENTINEL:
            self.steps += 1
            if self.steps > max_steps:
                raise RuntimeError("step cap")
            mn, ops = self.code[pc]
            ops = norm(ops)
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


def poison(e, base, n):
    for k in range(n):
        e.wrb(base + k, POISON)

# ---------- X 指令级小解释器执行对拍 ----------
OBJ_SIZE = 0x150
FIELD_OFFS = sorted({off for a, off, val in EXP_IMM if off != 0})
ZERO_OFFS = sorted({off for a, off, val in EXP_IMM if off != 0 and val == 0 and off != 0x14C})  # 终态清零域（0x14c 终态＝色值）
FS0 = 0  # fs:[0] 段前缀操作数映射到的线性地址（对象/栈址之外）


def s501(e, args):
    """Storm!501(dst, src, size) 桩＝有界拷贝至 NUL。"""
    dst, src, size = args
    for k in range(size):
        b = e.rb(src + k)
        e.wrb(dst + k, b)
        if b == 0:
            break
    return dst


def s_color(e, args):
    """FUN_6f703460 桩＝出参写 {dword=0x8080ff, byte+3=0xff}（静态表值）。"""
    e.wr(e.regs["ecx"], 0x8080FF)
    e.wrb(e.regs["ecx"] + 3, 0xFF)
    return e.regs["ecx"]


rec1 = []
e = start([SEQ_A_ctor], {("fn", 0x6F120634): stub_rec(rec1, "501", "arg0", 0xC, argc=3, action=s501),
                         ("fn", 0x6F703460): stub_rec(rec1, "color", s_color, 4, argc=1)}, ecx=OBJ)
poison(e, OBJ, OBJ_SIZE)
got = e.run(0x6F6E92B0)
touched = {k for k in range(OBJ_SIZE) if e.rb(OBJ + k) != POISON}
want_touched = {0, 1, 2, 3, 4, 0xE8} | {off + j for off in FIELD_OFFS for j in range(4)}
untouched = sorted(k for k in range(OBJ_SIZE) if k not in touched)


def ranges(vals):
    out = []
    for v in vals:
        if out and out[-1][1] == v - 1:
            out[-1][1] = v
        else:
            out.append([v, v])
    return "/".join("%#x..%#x" % (a, b) if a != b else "%#x" % a for a, b in out)


okx1 = (got == OBJ and e.regs["esp"] == STACK_TOP and e.rd(FS0) == 0
        and e.rd(OBJ) == VT and e.rb(OBJ + 4) == 0 and e.rb(OBJ + 0xE8) == 0
        and all(e.rd(OBJ + off) == 0 for off in ZERO_OFFS)
        and e.rd(OBJ + 0xB4) == 0xFFFFFFFF and e.rd(OBJ + 0xE4) == 0xFFFFFFFF
        and e.rd(OBJ + 0xA8) == 1 and e.rd(OBJ + 0x14C) == 0xFF8080FF
        and touched == want_touched and names(rec1) == ["501", "color"]
        and rec1[0][3] == [OBJ + 4, 0x6F950D90, 0x7FFFFFFF] and rec1[1][2] == 0xC and rec1[1][3] == [3]
        and e.rd(rec1[1][1]) == 0xFF8080FF and rec1[1][1] == STACK_TOP - 0x18)
check("X1.ctor_exec", okx1,
      "CRegion 构造体指令级执行对拍＝0x150 字节对象毒化（0xCD）后执行：虚表/21 域终态清零〔第 22 个清零域 "
      "+0x14c 终态＝色值〕/−1×2/1/byte 0/"
      "色值 0xff8080ff 全等·**构造体写站覆盖面**＝vt 4B＋名字首字节（空串）＋25 字段×4B＋byte 0xe8；"
      f"未触字节＝{ranges(untouched)}（名字缓冲 +5..+0x83／+0xac..+0xaf／+0xe9..+0x14b＝构造体不初始化）；"
      "SEH 帧摘挂后 fs:[0] 复原·eax=this·esp 回哨兵位；取色调用 ecx=&[ebp-0x10]（=栈顶−0x18）·edx=0xc·"
      "栈参 3·出参 dword 即 [+0x14c]")

SRC_BYTES = b"CRegion#7\x00"
rec2 = []
e = start([SEQ_B_namecopy], {("fn", 0x6F120634): stub_rec(rec2, "501", "arg0", 0xC, argc=3, action=s501)},
          ecx=OBJ, pushes=(SRC,))
for k, b in enumerate(SRC_BYTES):
    e.wrb(SRC + k, b)
poison(e, OBJ + 4, 0x80)
e.run(0x6F6FD8D0)
copied = bytes(e.rb(OBJ + 4 + k) for k in range(len(SRC_BYTES)))
okx2 = (rec2[0][3] == [OBJ + 4, SRC, 0x80] and copied == SRC_BYTES
        and all(e.rb(OBJ + 4 + k) == POISON for k in range(len(SRC_BYTES), 0x80))
        and e.regs["esp"] == STACK_TOP)
check("X2.namecopy_exec", okx2,
      "名字拷贝体指令级执行对拍＝Storm!501(栈参 [this+4, 源串, 0x80])·拷入至 NUL 止（其后毒化字节未动）"
      "·ret 4 清 1 栈参·esp 回哨兵位")


def run_setter(cur_key, key, val):
    rec = []
    e = start([SEQ_C_setter], {("fn", 0x6F6FFBF0): stub_rec(rec, "apply", 0, 0)}, ecx=OBJ, pushes=(key, val))
    e.wr(OBJ + 0xDC, cur_key)
    e.wr(OBJ + 0xE0, 0x11111111)
    e.run(0x6F6FD950)
    return rec, e


rec, e = run_setter(KEY, KEY, VAL)
okx3a = rec == [] and e.rd(OBJ + 0xDC) == KEY and e.rd(OBJ + 0xE0) == 0x11111111 and e.regs["esp"] == STACK_TOP
rec, e = run_setter(0x22222222, KEY, VAL)
okx3b = (rec == [("apply", OBJ, KEY, [])] and e.rd(OBJ + 0xDC) == KEY and e.rd(OBJ + 0xE0) == VAL
         and e.regs["esp"] == STACK_TOP)
check("X3.setter_exec", okx3a and okx3b,
      "setter 指令级执行对拍 2 向量＝键相等：零调用·双字段原值保持／键不等：[+0xe0]=值→[+0xdc]=键→"
      "call 应用体 (ecx=this)·ret 8 清 2 栈参·esp 回哨兵位")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f6e92b0 Ghidra 伪码＝E-0252 批 c raw（out-20261117044003-e0252-c-followups-t5u3.json）既档")
emit("    ＝引用不重证（D1b 逐字段对拍·类符号 CRegion 与 RTTI 直读同源互证）")
emit("  caller 关系＝E-0234 h raw procedure_callers（0x6f6fd950←0x6f6ee2f0／0x6f6ffbf0←0x6f6f2f60+0x6f6fd950）")
emit("  FUN_6f703460＝E-0252/E-0268/E-0134 既档取色体（caller E8 恰 6 与 E-0252 a raw 同值·存续非死码）")
emit("  邻体 0x6f6ee2f0＝增补四十五 D（CRegion 堆复制体）＝本刀 D4 三站 ABI 复验；类名候选→定谳")
emit(f"  死码带＝增补四十三 D 九体＋增补四十五 A/E 二体粘连勘正（十体 1173B）＋增补四十六 D2 七体（十七体 {BAND_B0}B）")
emit(f"    →并入本刀三体 {SUM3}B＝二十体 {BAND_B0 + SUM3}B")
emit("  Storm!501/401 桩序数＝增补四十三 B③/C2 既钉复验（槽 dword 直读）")
emit("  盲区声明＝取色表 DAT_6fb6a558 属 .data 可写区·静态初值≠运行期值；vt slot0 0x6f6ee6d0（跳表 8 臂）")
emit("    与应用体 FUN_6f6ffbf0 own-body＝站级·沿留按需；死码为静态面裁定·运行期算术合成地址不在通道内")
emit("  来源＝SKIRT22 续棒窗死窗完成稿留盘件·SKIRT24 接替窗 --check 复跑同哈希后消化·仅陈旧基点簿记行改写")
emit("  沿留（第 182 轮起）＝①CUndoable 族带外构造站 11 处宿主可达性（按需·非本带）②vtA slot3/slot5")
emit("    （0x6f6efdb0／0x6f6f16b0）与 CUndoableGroup slot3/slot5 own-body（按需）③R178 沿留①②（对话框族宿主／")
emit("    文本规范体 own-body·存活候选链三层起）④CRegion vt slot0 0x6f6ee6d0 own-body⑤应用体 FUN_6f6ffbf0 own-body")
emit("    ＋尾跳桩 FUN_6f6f2f60 三宿主可达性⑥Storm!264 Storm 侧语义（Storm 域窗）⑦FUN_6f0e3830＝增补九 I1")
emit("    待桥维持⑧增补九 I 清单其余项原样＝R179 沿留①（本刀三体）就此闭合")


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
