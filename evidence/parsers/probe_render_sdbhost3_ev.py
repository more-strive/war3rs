# -*- coding: utf-8 -*-
"""RENDER-SDBHOST3-EV 探针（render worldrender 线·R201 沿留①「本刀新增按需」末棒闭合＝wrapper
直接调用域八件）：第三 getter 姊妹体 FUN_6f6ca920 68B/21（kind 0x13→四名分类·三通道零死码候选）
＋薄壳三件 FUN_6f6cf0f0 32B/10＋FUN_6f6d1c60 38B/12＋FUN_6f6d0d30 38B/12（stride 0x6c 列柄对拆
直调 cf0b0/d1c20/d0cd0·各 dw17 vt 槽引用）＋FUN_6f6cf110 两带 id 解析列值体 218B/80（纯 vt 槽
进入·dw8）＋FUN_6f6d1720 int 键 memo 容器 233B/77（[this+0x1dc/0x1f8/0x200]·d4fa0 桶插入·
d16c0 路径拼装载荷）＋FUN_6f6d1d80 99B/45＋FUN_6f6d0e60 88B/42（变体 float/串值取·cc370 缺省链
＋0x6fbb81d4 全局零浮点槽·ce7d0 行柄＋d1c20/d0cd0 站）＝caller 谱五站宿主全归属＋R201 上棒宿主
extent 精化笔（FUN_6f6cf0f0「250B」实为两体无缝邻接）。

用法：
  python -I evidence/parsers/probe_render_sdbhost3_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost3_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost3_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝八地址两形全库检索：七件仅 R201 增补六十七 extent/站级点名在档＋FUN_6f6cf110
零在档〔2 命中均 R201 自引〕＝own-body 体级零在档＝空洞成立。零 REA job〔零桥 capstone PE
直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读、
零 unicorn/执行台；只读盘面 Game.dll。）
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost3-ev.txt")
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
    return data[o:o + n] if o is not None else b""


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


def census(target):
    e8h, e9h, dwh = [], [], []
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if va0 + i + 5 + rel == target:
                    (e8h if op == 0xE8 else e9h).append(va0 + i)
        for i in range(n - 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                dwh.append(va0 + i)
    return e8h, e9h, dwh


def walk_reaches(start, station):
    for x in md.disasm(rb(start, station - start + 16), start):
        if x.mnemonic == "int3" or x.mnemonic == "(bad)":
            return None
        if x.address == station:
            end = x.address + x.size
            for y in md.disasm(rb(x.address, 0x800), x.address):
                if y.mnemonic == "int3" or y.mnemonic == "(bad)":
                    break
                end = y.address + y.size
            return end
    return None


def host_of(station):
    back_lo = station - 0x800
    back = rb(back_lo, 0x800)
    best = None
    for i in range(2, len(back)):
        if back[i - 2] == 0xCC and back[i - 1] == 0xCC and back[i] != 0xCC:
            cand = back_lo + i
            if cand <= station:
                best = cand
    if best is None:
        return None
    end = walk_reaches(best, station)
    return (best, end, end is not None and best <= station < end)


# ---------- S1 八体 extent＋真界 ----------
emit("")
emit("[S1] 八体 extent＋真界（零桥 PE 直读·机器读）")
BODIES = {
    "ca920": (0x6F6CA920, 0x6F6CA964, 21),
    "cf0f0": (0x6F6CF0F0, 0x6F6CF110, 10),
    "cf110": (0x6F6CF110, 0x6F6CF1EA, 80),
    "d1720": (0x6F6D1720, 0x6F6D1809, 77),
    "d1c60": (0x6F6D1C60, 0x6F6D1C86, 12),
    "d1d80": (0x6F6D1D80, 0x6F6D1DE3, 45),
    "d0d30": (0x6F6D0D30, 0x6F6D0D56, 12),
    "d0e60": (0x6F6D0E60, 0x6F6D0EB8, 42),
}
for tag, (va, end, n_expect) in BODIES.items():
    seq = decode_win(va, end)
    last = seq[-1]
    tail_ok = last[2].startswith("ret") and last[0] + len(bytes.fromhex(last[1])) == end
    nxt = rb(end, 3)
    seamless = tag == "cf0f0" and nxt == b"\x55\x8b\xec"
    check(f"S1.{tag}.extent", len(seq) == n_expect and
          rb(va, 3) == b"\x55\x8b\xec" and tail_ok and (nxt[0] == 0xCC or seamless),
          f"[{hex(va)},{hex(end)}) {end-va}B/{len(seq)}·尾 ret {last[3]} @ {last[0]:#x}"
          f"·后邻{'垫 cc 起' if nxt[0] == 0xCC else '零垫直落无缝邻接（D2 精化笔）'}＝真界闭")

# ---------- D1 FUN_6f6ca920＝kind 0x13 第三 getter（死码候选） ----------
emit("")
emit("[D1] FUN_6f6ca920 own-body＝vt slot5 kind 0x13 取串→四名分类（第三 getter 姊妹体·死码候选）")
seq1 = dis_dump(*BODIES["ca920"][:2], "D1")
check("D1a.insn_count", len(seq1) == 21,
      f"{len(seq1)} 条指令（单出口 ret 4 @0x6f6ca961）·与 ca8d0 同构·kind 0x13")
bad1 = pins(0x6F6CA920, 0x6F6CA964, {
    0x6F6CA941: ("push", "0x13"),                             # kind 0x13（第三 kind）
    0x6F6CA943: ("push", "dword ptr [ebp + 8]"),
    0x6F6CA946: ("call", "dword ptr [eax + 0x14]"),           # vt slot5
    0x6F6CA94F: ("call", "0x6f6e7fa0"),                       # 四名分类器（R201 ② join）
    0x6F6CA961: ("ret", "4"),
})
check("D1b.pins", not bad1, "关键站钉值全符（5 站）" if not bad1 else "漂移站 " + hl(bad1))
e8_1, e9_1, dw_1 = census(0x6F6CA920)
check("D1c.dead", not e8_1 and not e9_1 and not dw_1,
      "E8 0＋E9 0＋全节 dword 0＝三通道零引用＝**死码候选（带界·getter 族 kind 谱 {0x11 活/"
      "0x12 活/0x13 本体死}＝模板实例死活并存第六批形）**·运行期判别归他机沿留")

# ---------- D2 FUN_6f6cf0f0＋FUN_6f6cf110＝薄壳＋两带 id 解析（无缝邻接精化笔） ----------
emit("")
emit("[D2] FUN_6f6cf0f0 32B 薄壳＋FUN_6f6cf110 218B 两带 id 解析体（R201 宿主 extent 精化笔）")
seq2 = dis_dump(*BODIES["cf0f0"][:2], "D2a")
check("D2a.thunk", len(seq2) == 10,
      f"{len(seq2)} 条指令（单出口 ret 8 @0x6f6cf10d）·裸 ebp 帧（零 cookie）·无缝邻接后体 "
      "0x6f6cf110（零垫直落）")
bad2 = pins(0x6F6CF0F0, 0x6F6CF110, {
    0x6F6CF0F3: ("imul", "edx, dword ptr [ebp + 0xc], 0x6c"),  # stride 0x6c 列柄
    0x6F6CF0F7: ("mov", "eax, dword ptr [ecx + 0x190]"),       # 列柄对象
    0x6F6CF0FD: ("push", "dword ptr [eax + edx + 4]"),         # 柄②
    0x6F6CF101: ("push", "dword ptr [eax + edx]"),             # 柄①
    0x6F6CF104: ("push", "dword ptr [ebp + 8]"),               # id
    0x6F6CF107: ("call", "0x6f6cf0b0"),                        # 单元格读（R201 ① join）
    0x6F6CF10D: ("ret", "8"),
})
check("D2b.thunk_pins", not bad2, "关键站钉值全符（7 站）" if not bad2 else "漂移站 " + hl(bad2))
seq3 = dis_dump(*BODIES["cf110"][:2], "D2c")
check("D2c.insn_count", len(seq3) == 80,
      f"{len(seq3)} 条指令（双出口 ret 8 @0x6f6cf1b3 带查命中臂/0x6f6cf1e7 漏斗臂）·"
      "cookie 帧·thiscall (ecx=edx=this, [ebp+8]=id 4CC, [ebp+0xc]=列号)")
bad3 = pins(0x6F6CF110, 0x6F6CF1EA, {
    0x6F6CF120: ("mov", "eax, dword ptr [ebp + 0xc]"),         # 列号
    0x6F6CF12A: ("cmp", "dword ptr [edx + 0x1cc], 0"),         # 两带门=[this+0x1cc]
    0x6F6CF141: ("call", "0x6f6c8d00"),                        # id→4CC 串（e0229 join）
    0x6F6CF14B: ("lea", "esi, [edx + 0x1d4]"),                 # 带表基=[this+0x1d4]
    0x6F6CF151: ("cmp", "dword ptr [esi - 4], 0"),             # 带源门 {[this+0x1d0]/[this+0x1d8]}
    0x6F6CF164: ("add", "eax, dword ptr [edx + 0x190]"),       # 列柄=列号*0x6c+8+[this+0x190]
    0x6F6CF16F: ("call", "0x6f6c9ec0"),                        # 带键查（增补五十六 B join）
    0x6F6CF17D: ("call", "0x6f6cd480"),                        # id 查（增补五十六 C join）
    0x6F6CF18C: ("cmovne", "edi, eax"),                        # id 重绑定
    0x6F6CF19E: ("call", "0x6f6cf0f0"),                        # 薄壳漏斗（D2a）
    0x6F6CF1B3: ("ret", "8"),
    0x6F6CF1D2: ("call", "0x6f6cdc60"),                        # 命中取值（增补五十六 D 后邻同构体既档点名）
    0x6F6CF1E7: ("ret", "8"),
})
check("D2d.pins", not bad3, "关键站钉值全符（13 站）" if not bad3 else "漂移站 " + hl(bad3))
e8_3, e9_3, dw_3 = census(0x6F6CF110)
check("D2e.caller", not e8_3 and not e9_3 and len(dw_3) == 8
      and all(0x6FA52000 <= x < 0x6FA5A000 for x in dw_3),
      f"E8 0＋E9 0＋dword 恰 8 全落 0x6fa52xxx vt 区＝**纯 vt 槽进入体（增补七「纯 vtable 进入」"
      f"分型族·{hl(dw_3[:4])}…）**· FUN_6f6cf0f0 caller 谱＝E8 恰 1 站 0x6f6cf19e（本体漏斗站）"
      "＋dword 17 全落 vt 区＝**薄壳同为 vt 槽成员（17 表共享·增补五十六「八 vt 共享族」扩认）**"
      "＝**R201 上棒「FUN_6f6cf0f0 250B」宿主 extent 精化＝两体无缝邻接 {薄壳 32B＋解析体 218B}"
      "（station 0x6f6cf107 实属薄壳·历史节不回改·本棒正引）**")

# ---------- D3 FUN_6f6d1720＝int 键 memo 容器＋d16c0 路径拼装 ----------
emit("")
emit("[D3] FUN_6f6d1720 own-body＝int 键 memo 容器 get-or-create＋d16c0 路径拼装载荷")
seq4 = dis_dump(*BODIES["d1720"][:2], "D3")
check("D3a.insn_count", len(seq4) == 77,
      f"{len(seq4)} 条指令（单出口 ret 4 @0x6f6d1806 命中/登记汇流）·cookie 帧·thiscall "
      "(ecx=ebx=this, [ebp+8]=int 键)")
bad4 = pins(0x6F6D1720, 0x6F6D1809, {
    0x6F6D173B: ("mov", "eax, dword ptr [ebx + 0x200]"),       # 掩码=[this+0x200]
    0x6F6D1741: ("cmp", "eax, -1"),                            # 未建门
    0x6F6D1748: ("lea", "ecx, [eax + eax*2]"),
    0x6F6D174B: ("mov", "eax, dword ptr [ebx + 0x1f8]"),       # 桶表=[this+0x1f8]
    0x6F6D1760: ("cmp", "dword ptr [eax], esi"),               # 节点[+0]==键
    0x6F6D1764: ("cmp", "dword ptr [eax + 0x14], esi"),        # 节点[+0x14]==键（int 直存）
    0x6F6D1782: ("call", "0x6f6d4fa0"),                        # 桶插入（R198 族谱既档）
    0x6F6D1789: ("mov", "ecx, ebx"),
    0x6F6D178B: ("push", "0x104"),
    0x6F6D1798: ("mov", "dword ptr [edi], esi"),               # 节点[+0]=键
    0x6F6D179A: ("mov", "dword ptr [edi + 0x14], esi"),        # 节点[+0x14]=键
    0x6F6D179D: ("call", "0x6f6d16c0"),                        # d16c0 路径拼装（R201 ①站 join）
    0x6F6D17AE: ("call", "0x6f6fe6d0"),                        # 值解析（e0340 既档带 join）
    0x6F6D17D6: ("call", "0x6f6fe930"),                        # 值展开（既档带）
    0x6F6D17DD: ("call", "0x6f04f1a0"),                        # 引用计数尾（既档 join）
    0x6F6D17E8: ("mov", "dword ptr [edi + 0x18], ecx"),        # 载荷对 [节点+0x18/+0x1c]
    0x6F6D1806: ("ret", "4"),
})
check("D3b.pins", not bad4, "关键站钉值全符（17 站）" if not bad4 else "漂移站 " + hl(bad4))
e8_4, e9_4, dw_4 = census(0x6F6D1720)
h4 = host_of(0x6F6E5C06)
check("D3c.caller", e8_4 == [0x6F6E5C06] and not e9_4 and not dw_4 and h4[2]
      and h4[0] == 0x6F6E5C00 and h4[1] == 0x6F6E5C1D,
      "E8 直调恰 1 站 0x6f6e5c06＋E9 0＋dword 0＝唯一 caller·宿主 FUN_6f6e5c00 "
      "[0x6f6e5c00,0x6f6e5c1d) 29B（零在档新登记·own-body 沿留）＝**int 键 memo 容器 "
      "[this+0x1dc 容器/0x1f8 桶表/0x200 掩码] get-or-create（桶节点 {+0 键·+0x14 键域·"
      "+0x18/+0x1c 载荷对}＝R199 caa50/cab20 名域 [this+0x1a4] 的 int 键姊妹容器）＋miss 路 "
      "d16c0(列号=键) 拼路径→6fe6d0 值解析→载荷登记**")

# ---------- D4 FUN_6f6d1c60＋FUN_6f6d1d80＝薄壳＋变体 float 值取 ----------
emit("")
emit("[D4] FUN_6f6d1c60 38B 薄壳＋FUN_6f6d1d80 99B 变体 float 值取（cc370 缺省链＋0x6fbb81d4）")
seq5 = dis_dump(*BODIES["d1c60"][:2], "D4a")
check("D4a.thunk", len(seq5) == 12,
      f"{len(seq5)} 条指令（单出口 ret 0xc @0x6f6d1c83）·裸 ebp 帧·stride 0x6c 列柄对拆→d1c20")
bad5 = pins(0x6F6D1C60, 0x6F6D1C86, {
    0x6F6D1C63: ("imul", "edx, dword ptr [ebp + 0x10], 0x6c"),
    0x6F6D1C67: ("mov", "eax, dword ptr [ecx + 0x190]"),
    0x6F6D1C7A: ("call", "0x6f6d1c20"),                        # out-ptr 装载（R201 ② join）
    0x6F6D1C7F: ("mov", "eax, dword ptr [ebp + 8]"),           # 返目标
    0x6F6D1C83: ("ret", "0xc"),
})
check("D4b.thunk_pins", not bad5, "关键站钉值全符（5 站）" if not bad5 else "漂移站 " + hl(bad5))
seq6 = dis_dump(*BODIES["d1d80"][:2], "D4c")
check("D4c.insn_count", len(seq6) == 45,
      f"{len(seq6)} 条指令（双出口 ret 0x10 @0x6f6d1daf 缺省臂/0x6f6d1de0 装载臂）·"
      "thiscall (ecx=ebx=this, [ebp+8]=out, [ebp+0xc]=条目键, [ebp+0x10]=列号, [ebp+0x14]=Y)")
bad6 = pins(0x6F6D1D80, 0x6F6D1DE3, {
    0x6F6D1D8E: ("cmp", "edi, -1"),                            # 列号==-1 门
    0x6F6D1D94: ("call", "0x6f6cc370"),                        # 列号→id 反查（e0340 域 join）
    0x6F6D1DA3: ("mov", "ecx, dword ptr [0x6fbb81d4]"),        # 全局零浮点槽（R539 FloatMini 值槽既档）
    0x6F6D1DAB: ("mov", "dword ptr [eax], ecx"),               # out:=缺省
    0x6F6D1DAF: ("ret", "0x10"),
    0x6F6D1DB6: ("call", "0x6f6ce7d0"),                        # 行柄解析（e0229e 既档 join）
    0x6F6D1DC8: ("call", "0x6f6d1c20"),                        # out-ptr 装载（R201 ②站）
    0x6F6D1DCF: ("call", "0x6f17bc50"),                        # 释放（6f17 族既档形）
    0x6F6D1DDC: ("mov", "dword ptr [eax], ecx"),               # out:=值
    0x6F6D1DE0: ("ret", "0x10"),
})
check("D4d.pins", not bad6, "关键站钉值全符（10 站）" if not bad6 else "漂移站 " + hl(bad6))
e8_6, e9_6, dw_6 = census(0x6F6D1C60)
e8_7, e9_7, dw_7 = census(0x6F6D1D80)
h7 = host_of(0x6F6D1D28)
h8 = host_of(0x6F6D1E7C)
check("D4e.caller", e8_6 == [0x6F6D1D28] and not e9_6 and len(dw_6) == 17
      and all(0x6FA52000 <= x < 0x6FA5A000 for x in dw_6)
      and e8_7 == [0x6F6D1E7C] and not e9_7 and len(dw_7) == 17
      and all(0x6FA52000 <= x < 0x6FA5A000 for x in dw_7)
      and h7[2] and h7[0] == 0x6F6D1C90 and h7[1] == 0x6F6D1D7E
      and h8[2] and h8[0] == 0x6F6D1DF0 and h8[1] == 0x6F6D1EB2,
      "d1c60＝E8 恰 1 站 0x6f6d1d28＋dw 17 全落 vt 区（vt 槽成员）·宿主 FUN_6f6d1c90 "
      "[0x6f6d1c90,0x6f6d1d7e) 236B/89 双出口 ret 0xc（零在档新登记）／d1d80＝E8 恰 1 站 "
      "0x6f6d1e7c＋dw 17 vt 槽·宿主 FUN_6f6d1df0 [0x6f6d1df0,0x6f6d1eb2) 194B（零在档新登记·"
      "vtable 0x6fa5304c 槽 4 既档域邻接）＝**变体 float 值取全形（列号==-1→cc370 反查→仍 -1→"
      "out:=dword [0x6fbb81d4] 全局零浮点槽〔R539 FloatMini 值槽既档 join〕／else→ce7d0 行柄→"
      "d1c20 out-ptr 装载→17bc50 释放→out:=值）**")

# ---------- D5 FUN_6f6d0d30＋FUN_6f6d0e60＝薄壳＋变体串值取 ----------
emit("")
emit("[D5] FUN_6f6d0d30 38B 薄壳＋FUN_6f6d0e60 88B 变体串值取")
seq8 = dis_dump(*BODIES["d0d30"][:2], "D5a")
check("D5a.thunk", len(seq8) == 12,
      f"{len(seq8)} 条指令（单出口 ret 0x10 @0x6f6d0d53）·裸 ebp 帧·五参直透→d0cd0")
bad8 = pins(0x6F6D0D30, 0x6F6D0D56, {
    0x6F6D0D33: ("imul", "edx, dword ptr [ebp + 0xc], 0x6c"),
    0x6F6D0D4D: ("call", "0x6f6d0cd0"),                        # 读出包装（R201 ② join）
    0x6F6D0D53: ("ret", "0x10"),
})
check("D5b.thunk_pins", not bad8, "关键站钉值全符（3 站）" if not bad8 else "漂移站 " + hl(bad8))
seq9 = dis_dump(*BODIES["d0e60"][:2], "D5c")
check("D5c.insn_count", len(seq9) == 42,
      f"{len(seq9)} 条指令（双出口 ret 0x14 @0x6f6d0e86 零臂/0x6f6d0eb5 读出臂）·"
      "thiscall (ecx=ebx=this, [ebp+8]=out, [ebp+0xc]=条目键, [ebp+0x10]/+0x14=参, "
      "[ebp+0x18]=列号)")
bad9 = pins(0x6F6D0E60, 0x6F6D0EB8, {
    0x6F6D0E6E: ("cmp", "esi, -1"),                            # 列号==-1 门
    0x6F6D0E74: ("call", "0x6f6cc370"),                        # 列号→id 反查
    0x6F6D0E82: ("xor", "eax, eax"),                           # 缺省→0
    0x6F6D0E86: ("ret", "0x14"),
    0x6F6D0E8D: ("call", "0x6f6ce7d0"),                        # 行柄解析
    0x6F6D0EA1: ("call", "0x6f6d0cd0"),                        # 读出包装（R201 ②站）
    0x6F6D0EAA: ("call", "0x6f17bc50"),                        # 释放
    0x6F6D0EB5: ("ret", "0x14"),
})
check("D5d.pins", not bad9, "关键站钉值全符（8 站）" if not bad9 else "漂移站 " + hl(bad9))
e8_9, e9_9, dw_9 = census(0x6F6D0D30)
e8_a, e9_a, dw_a = census(0x6F6D0E60)
h9 = host_of(0x6F6D0DFA)
ha = host_of(0x6F6D0F4F)
check("D5e.caller", e8_9 == [0x6F6D0DFA] and not e9_9 and len(dw_9) == 17
      and all(0x6FA52000 <= x < 0x6FA5A000 for x in dw_9)
      and e8_a == [0x6F6D0F4F] and not e9_a and len(dw_a) == 17
      and all(0x6FA52000 <= x < 0x6FA5A000 for x in dw_a)
      and h9[2] and h9[0] == 0x6F6D0D60 and h9[1] == 0x6F6D0E53
      and ha[2] and ha[0] == 0x6F6D0EC0 and ha[1] == 0x6F6D0F9B,
      "d0d30＝E8 恰 1 站 0x6f6d0dfa＋dw 17 vt 槽·宿主 FUN_6f6d0d60 [0x6f6d0d60,0x6f6d0e53) "
      "243B（零在档新登记）／d0e60＝E8 恰 1 站 0x6f6d0f4f＋dw 17 vt 槽·宿主 FUN_6f6d0ec0 "
      "[0x6f6d0ec0,0x6f6d0f9b) 219B（零在档新登记·vtable 0x6fa5304c 槽 1 既档域邻接）＝"
      "**变体串值取全形（列号缺省链同形→ce7d0 行柄→d0cd0 读出〔WESTRING 展开〕→17bc50 释放→"
      "返串/0）**＝d1d80/d0e60 float/串双值取对合同构（缺省臂 out 形差：float 走 [0x6fbb81d4] "
      "槽·串返 0）")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R201 沿留①「caller 宿主 own-body 按需」核心域＝本棒闭合：getter 族第三 kind 0x13 体"
      "（死码候选·kind 谱 {0x11/0x12 活·0x13 死}）＋薄壳三件（cf0f0/d1c60/d0d30·stride 0x6c "
      "列柄对拆·直调 cf0b0/d1c20/d0cd0）＋两带 id 解析体 cf110（纯 vt 槽进入·增补五十六既档链 "
      "c9ec0/cd480/cdc60 全站 join）＋int 键 memo 容器 d1720（[this+0x1dc/0x1f8/0x200]·d4fa0 "
      "桶插入·d16c0 路径拼装载荷·桶节点 {+0 键/+0x14 键域/+0x18·+0x1c 载荷对}）＋变体 float/串"
      "值取对 d1d80/d0e60（cc370 缺省链＋0x6fbb81d4 全局零浮点槽〔R539 既档〕＋ce7d0 行柄＋"
      "R201 ②站装载/读出）＝caller 五站宿主全归属（FUN_6f6e5c00 29B/FUN_6f6d1c90 236B/"
      "FUN_6f6d1df0 194B/FUN_6f6d0d60 243B/FUN_6f6d0ec0 219B 五件零在档新登记）＝**wrapper 直接"
      "调用域全图闭合（cf0b0/d1c20/d0cd0 三 wrapper 的上游供给链＋ca8d0 值② 的第三 kind 邻体）**")
emit("  勘正/补钉三笔＝①R201 上棒「FUN_6f6cf0f0 [..0x6f6cf1ea) 250B」宿主 extent 精化＝两体无缝"
      "邻接 {32B 薄壳＋218B 解析体}（station 0x6f6cf107 实属薄壳·历史节不回改·本棒正引）②vt 槽"
      "成员扩认＝cf0f0/d1c60/d0d30/d1d80/d0e60 各 dw 17 全落 0x6fa52xxx vt 区＋cf110 dw 8＝多 DB "
      "类共享 vt 槽族（增补五十六「八 vt 共享族」扩认·17 表）③ca920 死码候选＝getter kind 谱 "
      "{0x11/0x12 活·0x13 死}（模板实例死活并存第六批形）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R201 增补六十七（七体 own-body·五站宿主 extent·第三 getter 姊妹体 extent）＋"
     "R200 增补六十六（vt slot5 分发体形·无缝邻接形注记）＋增补五十六（FUN_6f6c9ec0 带键查/"
     "FUN_6f6cd480 id 查/FUN_6f6cdc00 命中取值 own-body·**FUN_6f6cdc60 后邻同构体既档点名**/"
     "八 vt 共享族）＋e0340（FUN_6f6fe6d0 枢纽/FUN_6f6cc370/FUN_6f6ce7d0 行柄/vtable 槽域）＋"
     "e0229e（FUN_6f6ce7d0）＋R539 BATTLE-CARRY7（0x6fbb81d4 FloatMini 值槽）＋R198（FUN_6f6d4fa0 "
     "桶插入族谱）＋6f17 族（FUN_6f04f1a0 引用计数/FUN_6f17bc50 释放）＋FUN_6f6fe930 既档带＝零重证")
emit("  沿留移交（第 204 轮起·按需域窗）＝①cabe0 谱内十二件宿主 own-body（FUN_6f6c7600/"
     "FUN_6f6cb570/FUN_6f6cd880/FUN_6f6cfc00/FUN_6f6cfc90/FUN_6f6d18d0/FUN_6f6d69d0/FUN_6f71d460/"
     "FUN_6f6d73d020/FUN_6f73dfa0/FUN_6f742f20/FUN_6f7521b0·R201 既档 extent）＋FUN_6f6e7fa0 消费"
     "拓扑②R202 新增按需①②④承原样（0x6f6d5220 余两站宿主/0x6f6d65a5 宿主/死码链 callee 域窗）"
     "＋R202 沿留②③⑤⑥⑦承原样③cb7e0/ca920 两死码候选运行期判别归运行期他机＝R194 沿留①②③④/"
     "R192/R193/R191/R190/E-0229/R197 +0xb7 承原样＝**R201 沿留①就此闭合**·本棒落库即收班不自任"
     "接续〔落库即补位制·本会话续棒 2/2 满＝调度换新窗〕＝调度检索锚：本刀按提交哈希（本提交）或"
     "台账 R203 节「R201 沿留①就此闭合」句核落库＝提交后收班")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  "
     f"FAIL {sum(1 for _, ok in CHECKS if not ok)}")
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
